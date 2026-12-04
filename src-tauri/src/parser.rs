//! 本地中文时间解析（无 AI 时的兜底方案，同时也用于输入时的即时预览）
//!
//! 支持：3分钟后 / 半小时后 / 明天下午3点半 / 12月5日 10:00 / 下周三 晚上8点 /
//!      每天9点 / 每周一 / 每月5号 / 工作日 等

use chrono::{DateTime, Datelike, Duration, Local, Months, NaiveDate, TimeZone, Timelike};
use regex::Regex;
use std::sync::OnceLock;

use crate::models::{ParsedDraft, RepeatRule};

macro_rules! lazy_re {
    ($name:ident, $pat:expr) => {
        fn $name() -> &'static Regex {
            static R: OnceLock<Regex> = OnceLock::new();
            R.get_or_init(|| Regex::new($pat).expect("bad regex"))
        }
    };
}

lazy_re!(
    re_iso_date,
    r"(20\d{2})\s*[-/年]\s*(\d{1,2})\s*[-/月]\s*(\d{1,2})\s*[日号]?"
);
lazy_re!(re_md_date, r"(\d{1,2})\s*月\s*(\d{1,2})\s*[日号]");
lazy_re!(re_day_word, r"(大后天|后天|明天|明日|今天|今日)");
lazy_re!(
    re_weekday,
    r"(下下|下|本|这|这个)?\s*(?:周|星期|礼拜)\s*([一二三四五六日天1-7])"
);
lazy_re!(re_clock_colon, r"(\d{1,2})\s*[:：]\s*(\d{2})");
lazy_re!(
    re_clock_dian,
    r"(\d{1,2}|[一二两三四五六七八九十]+)\s*[点時时]\s*(?:半|一刻|(\d{1,2})\s*分?)?"
);
lazy_re!(re_period, r"(凌晨|早上|早晨|上午|中午|下午|傍晚|晚上|夜里|夜间)");
lazy_re!(
    re_relative,
    r"(\d+|[一二两三四五六七八九十]+|半)\s*个?\s*(秒钟?|分钟?|分|小时|钟头|天|日|周|星期|月)\s*(?:之后|以后|后|内|之内)"
);
lazy_re!(
    re_relative_half,
    r"(\d+|[一二两三四五六七八九十]+)\s*个\s*半\s*(?:小时|钟头)\s*(?:之后|以后|后|内|之内)"
);
lazy_re!(re_repeat_daily, r"(每天|每日|天天)");
lazy_re!(re_repeat_weekdays, r"(每个?工作日|工作日|周一至周五|周一到周五)");
lazy_re!(re_repeat_monthly, r"每\s*个?\s*月\s*(\d{1,2})\s*[日号]");
lazy_re!(
    re_repeat_weekly,
    r"每\s*个?\s*(?:周|星期|礼拜)\s*([一二三四五六日天1-7])"
);

/// 把命中的字节区间替换成等长空格（不改变索引，避免多次替换失效）
fn blank(s: &mut String, r: std::ops::Range<usize>) {
    if r.start >= r.end || r.end > s.len() {
        return;
    }
    let n = r.end - r.start;
    s.replace_range(r, &" ".repeat(n));
}

fn norm(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        let c = match ch {
            '０'..='９' => char::from_u32(ch as u32 - 0xFF10 + 0x30).unwrap_or(ch),
            '：' => ':',
            '　' => ' ',
            _ => ch,
        };
        out.push(c);
    }
    out
}

fn cn_num(s: &str) -> Option<u32> {
    match s {
        "一" => Some(1),
        "二" | "两" => Some(2),
        "三" => Some(3),
        "四" => Some(4),
        "五" => Some(5),
        "六" => Some(6),
        "七" => Some(7),
        "八" => Some(8),
        "九" => Some(9),
        "十" => Some(10),
        _ => {
            if s.len() == 2 && s.ends_with('十') {
                cn_num(&s[..1]).map(|n| n * 10)
            } else if let Some(idx) = s.find('十') {
                let (a, b) = s.split_at(idx);
                let b = &b[3..];
                let tens = if a.is_empty() { 1 } else { cn_num(a)? };
                let ones = if b.is_empty() { 0 } else { cn_num(b)? };
                if ones >= 10 {
                    return None;
                }
                Some(tens * 10 + ones)
            } else {
                None
            }
        }
    }
}

fn num(s: &str) -> Option<u32> {
    if s.chars().all(|c| c.is_ascii_digit()) {
        s.parse().ok()
    } else {
        cn_num(s)
    }
}

fn weekday_num(s: &str) -> Option<u32> {
    match s {
        "一" | "1" => Some(1),
        "二" | "2" => Some(2),
        "三" | "3" => Some(3),
        "四" | "4" => Some(4),
        "五" | "5" => Some(5),
        "六" | "6" => Some(6),
        "日" | "天" | "七" | "7" => Some(7),
        _ => None,
    }
}

fn period_default_hour(p: &str) -> u32 {
    match p {
        "凌晨" => 5,
        "早上" | "早晨" => 8,
        "上午" => 9,
        "中午" => 12,
        "下午" => 15,
        "傍晚" => 18,
        "晚上" => 20,
        _ => 21,
    }
}

fn apply_period(hour: u32, p: &str) -> u32 {
    match p {
        "凌晨" => {
            if hour >= 12 {
                hour - 12
            } else {
                hour
            }
        }
        "早上" | "早晨" | "上午" => {
            if hour >= 13 {
                hour - 12
            } else {
                hour
            }
        }
        "中午" => {
            if hour <= 3 {
                hour + 12
            } else {
                hour
            }
        }
        "下午" | "傍晚" => {
            if hour < 12 {
                hour + 12
            } else {
                hour
            }
        }
        "晚上" | "夜里" | "夜间" => {
            if hour == 12 {
                0
            } else if hour < 12 {
                hour + 12
            } else {
                hour
            }
        }
        _ => hour,
    }
}

fn days_in_month(y: i32, m: u32) -> u32 {
    let (ny, nm) = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
    NaiveDate::from_ymd_opt(ny, nm, 1)
        .and_then(|d| d.pred_opt())
        .map(|d| d.day())
        .unwrap_or(28)
}

/// 每月 N 号：本月未到则本月，否则下月
fn monthly_date(from: NaiveDate, day: u32) -> NaiveDate {
    let mk = |y: i32, m: u32| NaiveDate::from_ymd_opt(y, m, day.min(days_in_month(y, m)));
    if let Some(c) = mk(from.year(), from.month()) {
        if c >= from {
            return c;
        }
    }
    let (ny, nm) = if from.month() == 12 {
        (from.year() + 1, 1)
    } else {
        (from.year(), from.month() + 1)
    };
    mk(ny, nm).unwrap_or(from)
}

/// 下（本）周几对应的日期，周一为一周起点
fn weekday_date(from: NaiveDate, target: u32, week_offset: i64) -> NaiveDate {
    let cur = from.weekday().num_days_from_monday() as i64 + 1;
    if week_offset != 0 {
        let monday = from - Duration::days(cur - 1);
        monday + Duration::days(week_offset * 7 + (target as i64 - 1))
    } else {
        let delta = (target as i64 - cur + 7) % 7;
        from + Duration::days(delta)
    }
}

/// 清理标题：去掉时间残渣与常见口头前缀
fn clean_title(raw: &str) -> String {
    let mut s = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    for p in [
        "提醒我", "提醒一下", "提醒", "记得", "帮我", "麻烦", "我要", "我想", "需要",
    ] {
        while let Some(rest) = s.strip_prefix(p) {
            s = rest.trim_start().to_string();
        }
    }
    let s = s.trim_matches(|c: char| {
        c.is_whitespace()
            || "，。、,.!?！？;；:：~～-—_()（）【】[]".contains(c)
    });
    if s.is_empty() {
        "提醒".to_string()
    } else {
        s.chars().take(60).collect()
    }
}

pub fn parse_local(input: &str, now: DateTime<Local>) -> ParsedDraft {
    let text0 = norm(input.trim());
    if text0.is_empty() {
        return ParsedDraft::fail("请输入要提醒的内容", "local");
    }
    let mut text = text0.clone();

    let mut repeat = RepeatRule::None;
    let mut year: Option<i32> = None;
    let mut month: Option<u32> = None;
    let mut day: Option<u32> = None;
    let mut day_offset: Option<i64> = None;
    let mut weekday_target: Option<(u32, i64)> = None;
    let mut hour: Option<u32> = None;
    let mut minute: u32 = 0;
    let mut has_time = false;
    let mut period: Option<String> = None;
    let mut rel_secs: Option<i64> = None;
    let mut rel_months: Option<u32> = None;

    // 1. 相对时间：3分钟后 / 半小时后 / 1个半小时后
    // 「N 个半小时」要在通用规则之前拦掉，否则会被当成「半小时」并留下「N个」在标题里
    if let Some(c) = re_relative_half().captures(&text) {
        let whole = c.get(0).unwrap().range();
        let n = num(c.get(1).unwrap().as_str()).unwrap_or(0);
        if n > 0 {
            rel_secs = Some(n as i64 * 3600 + 1800);
            has_time = true;
            blank(&mut text, whole);
        }
    }
    let rel_hit = if rel_secs.is_some() {
        None
    } else {
        re_relative().captures(&text).and_then(|c| {
        let whole = c.get(0).unwrap().range();
        let n_raw = c.get(1).unwrap().as_str().to_string();
        let unit = c.get(2).unwrap().as_str().to_string();
        Some((whole, n_raw, unit))
        })
    };
    if let Some((whole, n_raw, unit)) = rel_hit {
        let n = if n_raw == "半" {
            0.5
        } else {
            num(&n_raw).unwrap_or(0) as f64
        };
        if n > 0.0 {
            let secs = match unit.as_str() {
                "秒" | "秒钟" => Some(n),
                "分" | "分钟" => Some(n * 60.0),
                "小时" | "钟头" => Some(n * 3600.0),
                "天" | "日" => Some(n * 86400.0),
                "周" | "星期" => Some(n * 7.0 * 86400.0),
                _ => None,
            };
            if let Some(s) = secs {
                rel_secs = Some(s as i64);
                has_time = true;
                blank(&mut text, whole);
            } else if unit == "月" {
                rel_months = Some(if n < 1.0 { 1 } else { n as u32 });
                has_time = true;
                blank(&mut text, whole);
            }
        }
    }

    // 2. 重复规则（先处理，避免被日期正则抢走）
    let monthly_hit = re_repeat_monthly()
        .captures(&text)
        .map(|c| (c.get(0).unwrap().range(), num(c.get(1).unwrap().as_str())));
    if let Some((whole, d)) = monthly_hit {
        day = d;
        repeat = RepeatRule::Monthly;
        blank(&mut text, whole);
    }
    if repeat == RepeatRule::None {
        if let Some(r) = re_repeat_daily().find(&text).map(|m| m.range()) {
            repeat = RepeatRule::Daily;
            blank(&mut text, r);
        }
    }
    if repeat == RepeatRule::None {
        if let Some(r) = re_repeat_weekdays().find(&text).map(|m| m.range()) {
            repeat = RepeatRule::Weekdays;
            blank(&mut text, r);
        }
    }

    // 3. 每周X（必须在普通「周X」之前吃掉，否则标题里会残留「每」）
    if repeat == RepeatRule::None {
        let weekly_hit = re_repeat_weekly().captures(&text).and_then(|c| {
            let whole = c.get(0).unwrap().range();
            weekday_num(c.get(1).unwrap().as_str()).map(|w| (whole, w))
        });
        if let Some((whole, w)) = weekly_hit {
            weekday_target = Some((w, 0));
            repeat = RepeatRule::Weekly;
            blank(&mut text, whole);
        }
    }

    // 4. 星期（"下周三" / "周五"）
    if weekday_target.is_none() {
        let wd_hit = re_weekday().captures(&text).and_then(|c| {
            let whole = c.get(0).unwrap().range();
            let pre = c.get(1).map(|m| m.as_str().to_string()).unwrap_or_default();
            weekday_num(c.get(2).unwrap().as_str()).map(|w| (whole, w, pre))
        });
        if let Some((whole, w, pre)) = wd_hit {
            let off = match pre.as_str() {
                "下" => 1,
                "下下" => 2,
                _ => 0,
            };
            weekday_target = Some((w, off));
            blank(&mut text, whole);
        }
    }

    // 5. 绝对日期
    let iso_hit = re_iso_date().captures(&text).map(|c| {
        (
            c.get(0).unwrap().range(),
            c.get(1).unwrap().as_str().parse::<i32>().ok(),
            c.get(2).unwrap().as_str().parse::<u32>().ok(),
            c.get(3).unwrap().as_str().parse::<u32>().ok(),
        )
    });
    if let Some((whole, y, mo, d)) = iso_hit {
        year = y;
        month = mo;
        day = d;
        blank(&mut text, whole);
    } else if month.is_none() {
        let md_hit = re_md_date().captures(&text).map(|c| {
            (
                c.get(0).unwrap().range(),
                c.get(1).unwrap().as_str().parse::<u32>().ok(),
                c.get(2).unwrap().as_str().parse::<u32>().ok(),
            )
        });
        if let Some((whole, mo, d)) = md_hit {
            month = mo;
            day = d;
            blank(&mut text, whole);
        }
    }
    let dayword_hit = re_day_word()
        .find(&text)
        .map(|m| (m.range(), m.as_str().to_string()));
    if let Some((whole, w)) = dayword_hit {
        day_offset = Some(match w.as_str() {
            "今天" | "今日" => 0,
            "明天" | "明日" => 1,
            "后天" => 2,
            _ => 3,
        });
        blank(&mut text, whole);
    }

    // 6. 时间点
    let colon_hit = re_clock_colon().captures(&text).map(|c| {
        (
            c.get(0).unwrap().range(),
            c.get(1).unwrap().as_str().parse::<u32>().ok(),
            c.get(2).unwrap().as_str().parse::<u32>().ok(),
        )
    });
    if let Some((whole, h, m)) = colon_hit {
        hour = h;
        minute = m.unwrap_or(0);
        has_time = true;
        blank(&mut text, whole);
    } else {
        let dian_hit = re_clock_dian().captures(&text).map(|c| {
            let full = c.get(0).unwrap().as_str().to_string();
            let h = num(c.get(1).unwrap().as_str());
            let m = c
                .get(2)
                .and_then(|m| m.as_str().parse::<u32>().ok())
                .unwrap_or(0);
            (c.get(0).unwrap().range(), full, h, m)
        });
        if let Some((whole, full, h, m)) = dian_hit {
            hour = h;
            minute = if full.contains('半') {
                30
            } else if full.contains("一刻") {
                15
            } else {
                m
            };
            has_time = true;
            blank(&mut text, whole);
        }
    }
    let period_hit = re_period()
        .find(&text)
        .map(|m| (m.range(), m.as_str().to_string()));
    if let Some((whole, p)) = period_hit {
        period = Some(p);
        has_time = true;
        blank(&mut text, whole);
    }

    let has_date = year.is_some()
        || month.is_some()
        || day_offset.is_some()
        || weekday_target.is_some()
        || (repeat == RepeatRule::Monthly && day.is_some());

    if !has_time && !has_date && rel_secs.is_none() && rel_months.is_none() {
        return ParsedDraft::fail("没听出时间，试试「明天下午3点交周报」", "local");
    }

    // 6. 组合成具体时刻
    let now_date = now.date_naive();
    let mut target: Option<DateTime<Local>> = None;

    if let Some(secs) = rel_secs {
        target = Some(now + Duration::seconds(secs));
    } else if let Some(m) = rel_months {
        target = now.checked_add_months(Months::new(m));
    }

    if target.is_none() {
        let base_date: NaiveDate = if let (Some(mo), Some(d)) = (month, day) {
            let y = year.unwrap_or(now_date.year());
            let mut dt = NaiveDate::from_ymd_opt(y, mo, d);
            if dt.is_none() {
                return ParsedDraft::fail("日期不合法", "local");
            }
            if year.is_none() {
                if let Some(dd) = dt {
                    if dd < now_date {
                        dt = NaiveDate::from_ymd_opt(y + 1, mo, d);
                    }
                }
            }
            match dt {
                Some(dd) => dd,
                None => return ParsedDraft::fail("日期不合法", "local"),
            }
        } else if repeat == RepeatRule::Monthly && day.is_some() {
            monthly_date(now_date, day.unwrap())
        } else if let Some(o) = day_offset {
            now_date + Duration::days(o)
        } else if let Some((w, off)) = weekday_target {
            weekday_date(now_date, w, off)
        } else {
            now_date
        };

        let h = match (hour, period.as_deref()) {
            (Some(h), Some(p)) => apply_period(h, p),
            (Some(h), None) => {
                // 无时段词时："3点" 若在下午之后说，按下午理解；
                // 但 0 点必须保持 0 点（否则会变成中午 12 点）
                if h >= 1 && h <= 7 && now.hour() >= 12 {
                    h + 12
                } else {
                    h
                }
            }
            (None, Some(p)) => period_default_hour(p),
            (None, None) => 9,
        };
        let h = if h == 24 { 0 } else { h };
        if h > 23 {
            return ParsedDraft::fail("时间超过了 24 点，检查一下", "local");
        }

        if let Some(naive) = base_date.and_hms_opt(h, minute.min(59), 0) {
            target = Local.from_local_datetime(&naive).single();
        }
    }

    let mut target = match target {
        Some(t) => t,
        None => return ParsedDraft::fail("时间计算失败", "local"),
    };

    // 7. 修正与重复规则
    if repeat == RepeatRule::Weekdays {
        let wd = target.weekday().num_days_from_monday(); // 0=Mon
        if wd >= 5 {
            let add = if wd == 5 { 2 } else { 1 };
            target += Duration::days(add);
        }
    }

    if target <= now {
        match repeat {
            RepeatRule::Daily => target += Duration::days(1),
            RepeatRule::Weekdays => {
                target += Duration::days(1);
                while target.weekday().num_days_from_monday() >= 5 {
                    target += Duration::days(1);
                }
            }
            RepeatRule::Weekly => target += Duration::days(7),
            RepeatRule::Monthly => {
                if let Some(t) = target.checked_add_months(Months::new(1)) {
                    target = t;
                }
            }
            RepeatRule::None => {
                if day_offset == Some(0) {
                    // 明确说了「今天」但时间已过：不顺延，交给下面统一报错
                } else if day_offset.is_some() {
                    // 明天 / 后天，理论上不会过期
                } else if weekday_target.is_some() {
                    // 「周五」说的是本周，已过就指下周五
                    target += Duration::days(7);
                } else {
                    target += Duration::days(1);
                }
            }
        }
    }

    if target <= now {
        return ParsedDraft::fail("这个时间已经过去了", "local");
    }

    let title = clean_title(&text);
    ParsedDraft {
        ok: true,
        title,
        remind_at: Some(target),
        repeat,
        source: "local".into(),
        message: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn now() -> DateTime<Local> {
        Local.with_ymd_and_hms(2026, 12, 2, 19, 30, 0).unwrap() // 周三 19:30
    }

    #[test]
    fn relative_minutes() {
        let r = parse_local("10分钟后给我倒水", now());
        assert!(r.ok);
        assert_eq!(r.title, "给我倒水");
        assert_eq!(r.remind_at.unwrap(), now() + Duration::minutes(10));
    }

    #[test]
    fn tomorrow_afternoon() {
        let r = parse_local("明天下午3点半 跟产品对齐需求", now());
        assert!(r.ok);
        assert_eq!(r.title, "跟产品对齐需求");
        let t = r.remind_at.unwrap();
        assert_eq!(t.hour(), 15);
        assert_eq!(t.minute(), 30);
        assert_eq!(t.day(), 3);
    }

    #[test]
    fn daily_repeat() {
        let r = parse_local("每天早上9点 站会", now());
        assert!(r.ok);
        assert_eq!(r.repeat, RepeatRule::Daily);
        assert_eq!(r.title, "站会");
        assert_eq!(r.remind_at.unwrap().hour(), 9);
    }

    #[test]
    fn weekday_only() {
        let r = parse_local("周五 10:00 提交周报", now());
        assert!(r.ok);
        let t = r.remind_at.unwrap();
        assert_eq!(t.day(), 4); // 12/4 是周五
        assert_eq!(t.hour(), 10);
    }

    #[test]
    fn zero_hour_stays_midnight() {
        // 曾经因为「下午说 3 点按 15 点算」的启发式，把 0 点误算成中午 12 点
        let r = parse_local("0点 测试", now());
        assert!(r.ok);
        assert_eq!(r.remind_at.unwrap().hour(), 0);
    }

    #[test]
    fn rejects_hour_above_24() {
        // 曾经会静默 25-24=1，变成次日凌晨 1 点
        assert!(!parse_local("25点 测试", now()).ok);
        assert!(!parse_local("明天 25:00 测试", now()).ok);
    }

    #[test]
    fn one_and_half_hours() {
        // 「1个半小时」曾被当成「半小时」，标题还残留「1个」
        let r = parse_local("1个半小时后 测试", now());
        assert!(r.ok);
        assert_eq!(r.remind_at.unwrap(), now() + Duration::seconds(5400));
        assert_eq!(r.title, "测试");
    }

    #[test]
    fn weekday_already_passed_rolls_to_next_week() {
        // 周三 19:30 说「周一」→ 指下周一，而不是报错
        let r = parse_local("周一 测试", now());
        assert!(r.ok, "本周已过的周几应顺延到下周");
        assert_eq!(r.remind_at.unwrap().weekday(), chrono::Weekday::Mon);
        assert!(r.remind_at.unwrap() > now());
    }

    #[test]
    fn explicit_today_that_passed_fails() {
        // 明确说「今天」但时间已过 → 报错，而不是悄悄挪到明天
        assert!(!parse_local("今天上午9点 测试", now()).ok);
    }

    #[test]
    fn no_time() {
        let r = parse_local("把设计稿发我", now());
        assert!(!r.ok);
    }

    #[test]
    fn month_day() {
        let r = parse_local("12月20号 上午10点 复盘会", now());
        assert!(r.ok);
        let t = r.remind_at.unwrap();
        assert_eq!(t.day(), 20);
        assert_eq!(t.hour(), 10);
    }

    #[test]
    fn weekly_repeat_keeps_title_clean() {
        let r = parse_local("每周五 18:00 写周报", now());
        assert!(r.ok);
        assert_eq!(r.repeat, RepeatRule::Weekly);
        assert_eq!(r.title, "写周报");
        let t = r.remind_at.unwrap();
        assert_eq!(t.weekday(), chrono::Weekday::Fri);
        assert_eq!(t.hour(), 18);
    }

    #[test]
    fn monthly_repeat() {
        let r = parse_local("每月5号 交房租", now());
        assert!(r.ok);
        assert_eq!(r.repeat, RepeatRule::Monthly);
        assert_eq!(r.title, "交房租");
        assert_eq!(r.remind_at.unwrap().day(), 5);
    }

    #[test]
    fn half_hour() {
        let r = parse_local("半小时后 喝水", now());
        assert!(r.ok);
        assert_eq!(r.remind_at.unwrap(), now() + Duration::minutes(30));
    }

    #[test]
    fn next_week_explicit() {
        // 现在是周三 12/2，下周三应为 12/9
        let r = parse_local("下周三 下午2点 评审", now());
        assert!(r.ok);
        assert_eq!(r.remind_at.unwrap().day(), 9);
        assert_eq!(r.remind_at.unwrap().hour(), 14);
    }
}

