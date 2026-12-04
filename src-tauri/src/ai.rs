//! 通过 OpenAI 兼容接口把自然语言解析成结构化提醒

use chrono::{DateTime, Local, NaiveDateTime, TimeZone};
use serde::Deserialize;
use std::time::Duration;

use crate::models::{ParsedDraft, RepeatRule, Settings};

#[derive(Deserialize)]
struct AiPayload {
    title: Option<String>,
    remind_at: Option<String>,
    repeat: Option<String>,
    ok: Option<bool>,
    reason: Option<String>,
}

fn build_prompt(now: DateTime<Local>) -> String {
    let weekday = match chrono::Datelike::weekday(&now) {
        chrono::Weekday::Mon => "星期一",
        chrono::Weekday::Tue => "星期二",
        chrono::Weekday::Wed => "星期三",
        chrono::Weekday::Thu => "星期四",
        chrono::Weekday::Fri => "星期五",
        chrono::Weekday::Sat => "星期六",
        chrono::Weekday::Sun => "星期日",
    };
    format!(
        r#"你是一个中文工作提醒解析器。当前本地时间是 {now}（{weekday}），时区 {offset}。

把用户的一句话转换成一条提醒，只输出一个 JSON 对象，不要任何解释、不要 markdown 代码块。

JSON 字段：
- "ok": 布尔值，是否成功解析出未来的提醒时间
- "title": 字符串，提醒标题。去掉时间描述和"提醒我/记得"等口头语，只保留事情本身，20 字以内，动词开头更佳
- "remind_at": 字符串，ISO 8601 格式且带时区偏移，例如 "2026-12-03T15:00:00+08:00"
- "repeat": 字符串，只能是 "none" | "daily" | "weekdays" | "weekly" | "monthly"
- "reason": 字符串，仅当 ok 为 false 时用一句中文说明缺少什么，否则为空字符串

解析规则：
1. 没提到分钟时按 00 分；"3点半"=30 分；"一刻"=15 分
2. 下午 1-11 点 = +12 小时，晚上 7-11 点 = +12 小时，晚上 12 点 = 次日 00:00
3. 只给了时刻没给日期：取下一个该时刻，今天已过就顺延到明天
4. 只给了日期没给时刻：默认当天 09:00
5. "明天/后天/大后天/周五/下周三" 都要换算成具体日期
6. 有"每天/每日"→ daily，"工作日"→ weekdays，"每周X"→ weekly，"每月N号"→ monthly；
   此时 remind_at 填第一次触发时间
7. 用户完全没有提到具体时间点 → ok=false，reason 说明"没有指定提醒时间"
8. 解析出的时间必须晚于当前时间
9. title 不要包含任何时间词

示例输入："明天下午3点跟产品对齐需求"
示例输出：{{"ok":true,"title":"跟产品对齐需求","remind_at":"2026-12-03T15:00:00+08:00","repeat":"none","reason":""}}"#,
        now = now.format("%Y-%m-%dT%H:%M:%S"),
        weekday = weekday,
        offset = now.format("%:z"),
    )
}

fn normalize_endpoint(base: &str) -> String {
    let b = base.trim().trim_end_matches('/');
    if b.ends_with("/chat/completions") {
        b.to_string()
    } else {
        format!("{}/chat/completions", b)
    }
}

/// 宽松解析模型返回的时间：允许 RFC3339 / 本地无时区 / 仅有日期
fn parse_time(s: &str) -> Option<DateTime<Local>> {
    let s = s.trim();
    if let Ok(dt) = DateTime::parse_from_rfc3339(s) {
        return Some(dt.with_timezone(&Local));
    }
    let cleaned = s.trim_end_matches('Z').replace(' ', "T");
    for fmt in ["%Y-%m-%dT%H:%M:%S", "%Y-%m-%dT%H:%M"] {
        if let Ok(n) = NaiveDateTime::parse_from_str(&cleaned, fmt) {
            return Local.from_local_datetime(&n).single();
        }
    }
    if let Ok(d) = chrono::NaiveDate::parse_from_str(&cleaned, "%Y-%m-%d") {
        let n = d.and_hms_opt(9, 0, 0)?;
        return Local.from_local_datetime(&n).single();
    }
    None
}

fn parse_repeat(s: &str) -> RepeatRule {
    match s.trim().to_lowercase().as_str() {
        "daily" | "每天" => RepeatRule::Daily,
        "weekdays" | "工作日" => RepeatRule::Weekdays,
        "weekly" | "每周" => RepeatRule::Weekly,
        "monthly" | "每月" => RepeatRule::Monthly,
        _ => RepeatRule::None,
    }
}

fn extract_json(content: &str) -> Option<&str> {
    let start = content.find('{')?;
    let end = content.rfind('}')?;
    if end > start {
        Some(&content[start..=end])
    } else {
        None
    }
}

pub async fn parse_with_ai(
    cfg: &Settings,
    text: &str,
    now: DateTime<Local>,
) -> Result<ParsedDraft, String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|e| format!("HTTP 初始化失败: {e}"))?;

    let body = serde_json::json!({
        "model": cfg.model,
        "temperature": 0.0,
        "response_format": { "type": "json_object" },
        "messages": [
            { "role": "system", "content": build_prompt(now) },
            { "role": "user", "content": text }
        ]
    });

    let mut req = client
        .post(normalize_endpoint(&cfg.base_url))
        .header("Content-Type", "application/json")
        .json(&body);

    if !cfg.api_key.trim().is_empty() {
        req = req.header("Authorization", format!("Bearer {}", cfg.api_key.trim()));
    }

    let resp = req.send().await.map_err(|e| format!("请求失败: {e}"))?;
    let mut status = resp.status().as_u16();
    let mut raw = resp
        .text()
        .await
        .map_err(|e| format!("读取响应失败: {e}"))?;

    // 部分 OpenAI 兼容服务（如本地 Ollama）不认识 response_format，去掉后重试一次
    if status == 400 && raw.contains("response_format") {
        let mut fallback = body.clone();
        if let Some(obj) = fallback.as_object_mut() {
            obj.remove("response_format");
        }
        let mut retry = client
            .post(normalize_endpoint(&cfg.base_url))
            .header("Content-Type", "application/json")
            .json(&fallback);
        if !cfg.api_key.trim().is_empty() {
            retry = retry.header("Authorization", format!("Bearer {}", cfg.api_key.trim()));
        }
        let r2 = retry.send().await.map_err(|e| format!("重试失败: {e}"))?;
        status = r2.status().as_u16();
        raw = r2
            .text()
            .await
            .map_err(|e| format!("读取响应失败: {e}"))?;
    }

    if !(200..300).contains(&status) {
        let brief: String = raw.chars().take(180).collect();
        return Err(format!("接口返回 {} — {}", status, brief));
    }

    let v: serde_json::Value =
        serde_json::from_str(&raw).map_err(|e| format!("响应不是 JSON: {e}"))?;
    let content = v["choices"][0]["message"]["content"]
        .as_str()
        .ok_or_else(|| "响应缺少 choices[0].message.content".to_string())?;

    let json = extract_json(content).ok_or_else(|| "模型没有返回 JSON".to_string())?;
    let payload: AiPayload =
        serde_json::from_str(json).map_err(|e| format!("JSON 字段不匹配: {e}"))?;

    let ok = payload.ok.unwrap_or(true);
    let remind_at = payload.remind_at.as_deref().and_then(parse_time);

    if !ok || remind_at.is_none() {
        return Ok(ParsedDraft::fail(
            payload
                .reason
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "没听出时间".to_string()),
            "ai",
        ));
    }

    let title = payload
        .title
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| "提醒".to_string());

    Ok(ParsedDraft {
        ok: true,
        title,
        remind_at,
        repeat: payload
            .repeat
            .as_deref()
            .map(parse_repeat)
            .unwrap_or(RepeatRule::None),
        source: "ai".into(),
        message: None,
    })
}
