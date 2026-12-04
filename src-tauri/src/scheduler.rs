use std::sync::atomic::Ordering;
use std::time::Duration;

use chrono::{Datelike, Duration as ChronoDuration, Local, Months};
use tauri::{AppHandle, Emitter, Manager};

use crate::models::{Reminder, RepeatRule};
use crate::store::AppState;

/// 计算重复提醒的下一次触发时间
pub fn next_occurrence(from: chrono::DateTime<Local>, rule: RepeatRule) -> Option<chrono::DateTime<Local>> {
    match rule {
        RepeatRule::None => None,
        RepeatRule::Daily => Some(from + ChronoDuration::days(1)),
        RepeatRule::Weekly => Some(from + ChronoDuration::days(7)),
        RepeatRule::Monthly => from.checked_add_months(Months::new(1)),
        RepeatRule::Weekdays => {
            let mut next = from + ChronoDuration::days(1);
            while next.weekday().num_days_from_monday() >= 5 {
                next += ChronoDuration::days(1);
            }
            Some(next)
        }
    }
}

/// 弹系统通知（失败不影响主流程）
pub fn notify(app: &AppHandle, title: &str, body: &str) {
    use tauri_plugin_notification::NotificationExt;
    let _ = app
        .notification()
        .builder()
        .title(title)
        .body(body)
        .show();
}

/// 把面板拉到前台并广播提醒
pub fn fire(app: &AppHandle, reminder: &Reminder) {
    if let Some(state) = app.try_state::<AppState>() {
        let mut alerts = state.alerts.lock().unwrap();
        if !alerts.iter().any(|r| r.id == reminder.id) {
            alerts.push(reminder.clone());
        }
        state.alerting.store(true, Ordering::SeqCst);
    }

    notify(app, "⏰ 工作提醒", &reminder.title);

    if let Some(w) = app.get_webview_window("main") {
        // 面板高度会随视图变化，弹提醒前先按当前尺寸重新居中
        crate::center_panel(&w);
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_always_on_top(true);
        let _ = w.set_focus();
    }

    let _ = app.emit("reminder-fired", reminder);
    let _ = app.emit("data-changed", ());
}

/// 到点判定：稍后提醒的临时时间优先于原计划
pub fn should_fire(r: &Reminder, now: chrono::DateTime<Local>) -> bool {
    if r.done {
        return false;
    }
    if r.trigger_at() > now {
        return false;
    }
    // 本次已经响过、且没有新的「稍后提醒」→ 不再重复响。
    // 一次性提醒响过后仍留在待办等用户确认，靠这个判断避免每 2 秒弹一次；
    // 重复提醒响过后 remind_at 已推进到未来，last_fired_at < trigger_at，不会命中这里。
    if r.snooze_until.is_none()
        && r
            .last_fired_at
            .map(|t| t >= r.trigger_at())
            .unwrap_or(false)
    {
        return false;
    }
    true
}

/// 后台轮询：每 2 秒检查一次到期提醒
pub fn spawn(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let mut ticker = tokio::time::interval(Duration::from_secs(2));
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            ticker.tick().await;
            let Some(state) = app.try_state::<AppState>() else {
                continue;
            };
            let now = Local::now();
            let mut due: Vec<Reminder> = Vec::new();

            {
                let mut list = state.reminders.lock().unwrap();
                for r in list.iter_mut() {
                    // 稍后提醒的临时时间优先于原计划时间
                    if !should_fire(r, now) {
                        continue;
                    }
                    r.fired_count += 1;
                    r.last_fired_at = Some(now);
                    r.snooze_until = None;
                    if let Some(next) = next_occurrence(r.remind_at, r.repeat) {
                        let mut next = next;
                        // 应用长时间未运行时，跳过已过期的若干次
                        while next <= now {
                            match next_occurrence(next, r.repeat) {
                                Some(n) => next = n,
                                None => break,
                            }
                        }
                        r.remind_at = next;
                    }
                    // 一次性提醒不在这里标记 done：响过之后仍留在待办，
                    // 由用户点「完成」才进已完成（否则没做的事会自动变成已完成）
                    due.push(r.clone());
                }
            }

            if !due.is_empty() {
                let _ = state.save_reminders();
                for r in due {
                    fire(&app, &r);
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::RepeatRule;
    use chrono::TimeZone;

    fn mk(remind_at: chrono::DateTime<Local>, repeat: RepeatRule) -> Reminder {
        Reminder {
            id: "t".into(),
            title: "t".into(),
            note: None,
            remind_at,
            created_at: remind_at,
            repeat,
            done: false,
            fired_count: 0,
            last_fired_at: None,
            snooze_until: None,
            completed_at: None,
        }
    }

    #[test]
    fn snooze_defers_without_touching_schedule() {
        let now = Local.with_ymd_and_hms(2026, 12, 3, 9, 0, 0).unwrap();
        let mut r = mk(now + ChronoDuration::hours(3), RepeatRule::Daily);
        let original = r.remind_at;

        // 推迟 10 分钟：原计划时间必须保持不变
        r.snooze_until = Some(now + ChronoDuration::minutes(10));
        assert_eq!(r.remind_at, original);

        // 原计划还早、但已到推迟时间 → 应触发
        assert!(should_fire(&r, now + ChronoDuration::minutes(11)));
        // 未到推迟时间 → 不触发
        assert!(!should_fire(&r, now + ChronoDuration::minutes(5)));

        // 重复提醒的下一次仍从原计划推进，不漂移到 9:10
        let next = next_occurrence(r.remind_at, r.repeat).unwrap();
        assert_eq!(next, original + ChronoDuration::days(1));
    }

    #[test]
    fn one_shot_fires_once_then_waits_for_user() {
        let now = Local.with_ymd_and_hms(2026, 12, 3, 9, 0, 0).unwrap();
        let mut r = mk(now, RepeatRule::None);

        // 到点：应触发
        assert!(should_fire(&r, now));

        // 模拟调度器触发后的状态（不再标记 done）
        r.fired_count += 1;
        r.last_fired_at = Some(now);

        // 响过之后不应每 2 秒重复触发
        assert!(!should_fire(&r, now + ChronoDuration::seconds(2)));
        assert!(!should_fire(&r, now + ChronoDuration::hours(1)));

        // 仍在待办（未完成），只有用户确认才 done
        assert!(!r.done);

        // 用户点「5 分钟后」→ 到点后应再次触发
        r.snooze_until = Some(now + ChronoDuration::minutes(5));
        assert!(!should_fire(&r, now + ChronoDuration::minutes(4)));
        assert!(should_fire(&r, now + ChronoDuration::minutes(6)));
    }

    #[test]
    fn repeating_advances_instead_of_firing_again() {
        let now = Local.with_ymd_and_hms(2026, 12, 3, 9, 0, 0).unwrap();
        let mut r = mk(now, RepeatRule::Daily);
        assert!(should_fire(&r, now));

        r.last_fired_at = Some(now);
        r.remind_at = next_occurrence(r.remind_at, r.repeat).unwrap();
        assert!(!should_fire(&r, now + ChronoDuration::hours(1)));
        assert!(should_fire(&r, now + ChronoDuration::days(1)));
    }

    #[test]
    fn done_never_fires() {
        let now = Local.with_ymd_and_hms(2026, 12, 3, 9, 0, 0).unwrap();
        let mut r = mk(now - ChronoDuration::minutes(1), RepeatRule::None);
        assert!(should_fire(&r, now));
        r.done = true;
        assert!(!should_fire(&r, now));
    }
}
