use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};

/// 重复规则
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RepeatRule {
    None,
    Daily,
    Weekdays,
    Weekly,
    Monthly,
}

impl Default for RepeatRule {
    fn default() -> Self {
        RepeatRule::None
    }
}

/// 一条提醒
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reminder {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub note: Option<String>,
    pub remind_at: DateTime<Local>,
    pub created_at: DateTime<Local>,
    #[serde(default)]
    pub repeat: RepeatRule,
    /// 已完成 / 已取消
    #[serde(default)]
    pub done: bool,
    /// 已触发次数（用于「稍后提醒」不影响原计划时统计）
    #[serde(default)]
    pub fired_count: u32,
    /// 上一次触发时刻，用于判断「完成」时调度器是否已经推进过计划
    #[serde(default)]
    pub last_fired_at: Option<DateTime<Local>>,
    /// 「稍后提醒」的临时触发时间。不改动 remind_at，避免重复提醒的周期被带偏
    #[serde(default)]
    pub snooze_until: Option<DateTime<Local>>,
    /// 一次性提醒的完成时间，用于「已完成」列表展示与排序
    #[serde(default)]
    pub completed_at: Option<DateTime<Local>>,
}

impl Reminder {
    /// 真正生效的触发时间
    pub fn trigger_at(&self) -> DateTime<Local> {
        self.snooze_until.unwrap_or(self.remind_at)
    }
}

/// AI / 本地解析产出的草稿
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedDraft {
    pub ok: bool,
    pub title: String,
    pub remind_at: Option<DateTime<Local>>,
    pub repeat: RepeatRule,
    /// "ai" | "local"
    pub source: String,
    pub message: Option<String>,
}

impl ParsedDraft {
    pub fn fail(msg: impl Into<String>, source: &str) -> Self {
        ParsedDraft {
            ok: false,
            title: String::new(),
            remind_at: None,
            repeat: RepeatRule::None,
            source: source.to_string(),
            message: Some(msg.into()),
        }
    }
}

/// 应用设置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    /// OpenAI 兼容接口地址，例如 https://api.openai.com/v1
    pub base_url: String,
    pub api_key: String,
    pub model: String,
    /// 是否启用 AI 解析
    pub use_ai: bool,
    /// 呼出快捷键，如 "Alt+Space"（重启后生效）
    #[serde(default = "default_shortcut")]
    pub shortcut: String,
    /// 提醒音
    #[serde(default = "default_true")]
    pub sound: bool,
}

fn default_shortcut() -> String {
    "Alt+Space".to_string()
}
fn default_true() -> bool {
    true
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            base_url: "https://api.openai.com/v1".to_string(),
            api_key: String::new(),
            model: "gpt-4o-mini".to_string(),
            use_ai: true,
            shortcut: default_shortcut(),
            sound: true,
        }
    }
}

impl Settings {
    pub fn ai_ready(&self) -> bool {
        self.use_ai && !self.base_url.trim().is_empty() && !self.model.trim().is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 前端传来的字符串必须和后端枚举一一对应（create / update 都依赖这个契约）
    #[test]
    fn repeat_rule_matches_frontend_strings() {
        let cases = [
            ("none", RepeatRule::None),
            ("daily", RepeatRule::Daily),
            ("weekdays", RepeatRule::Weekdays),
            ("weekly", RepeatRule::Weekly),
            ("monthly", RepeatRule::Monthly),
        ];
        for (text, rule) in cases {
            let json = format!("\"{text}\"");
            assert_eq!(serde_json::from_str::<RepeatRule>(&json).unwrap(), rule);
            assert_eq!(serde_json::to_string(&rule).unwrap(), json);
        }
    }
}
