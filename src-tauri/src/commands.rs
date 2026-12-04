use std::sync::atomic::Ordering;

use chrono::{DateTime, Local};
use tauri::{AppHandle, Emitter, Manager, State};
use uuid::Uuid;

use crate::ai;
use crate::models::{ParsedDraft, Reminder, RepeatRule, Settings};
use crate::parser;
use crate::store::AppState;

#[tauri::command(rename_all = "snake_case")]
pub async fn parse_draft(
    state: State<'_, AppState>,
    text: String,
    use_ai: bool,
) -> Result<ParsedDraft, String> {
    let now = Local::now();
    let local = parser::parse_local(&text, now);
    if !use_ai {
        return Ok(local);
    }

    let cfg: Settings = {
        let g = state.settings.lock().unwrap();
        g.clone()
    };
    if !cfg.ai_ready() {
        return Ok(local);
    }

    match ai::parse_with_ai(&cfg, &text, now).await {
        Ok(draft) => {
            if !draft.ok && local.ok {
                // AI 没解析出来但本地规则可以，用本地的
                return Ok(local);
            }
            Ok(draft)
        }
        Err(e) => {
            let mut fallback = local;
            fallback.message = Some(format!("AI 解析不可用，已用本地规则（{e}）"));
            Ok(fallback)
        }
    }
}

#[tauri::command(rename_all = "snake_case")]
pub fn create_reminder(
    state: State<'_, AppState>,
    title: String,
    remind_at: String,
    repeat: Option<RepeatRule>,
    note: Option<String>,
) -> Result<Reminder, String> {
    let when = DateTime::parse_from_rfc3339(&remind_at)
        .map_err(|e| format!("时间格式错误: {e}"))?
        .with_timezone(&Local);

    let title = title.trim().to_string();
    if title.is_empty() {
        return Err("提醒内容不能为空".into());
    }

    let r = Reminder {
        id: Uuid::new_v4().to_string(),
        title,
        note: note.filter(|n| !n.trim().is_empty()),
        remind_at: when,
        created_at: Local::now(),
        repeat: repeat.unwrap_or(RepeatRule::None),
        done: false,
        fired_count: 0,
        last_fired_at: None,
        snooze_until: None,
        completed_at: None,
    };

    {
        let mut list = state.reminders.lock().unwrap();
        list.push(r.clone());
    }
    state.save_reminders()?;
    Ok(r)
}

#[tauri::command(rename_all = "snake_case")]
pub fn list_reminders(state: State<'_, AppState>) -> Vec<Reminder> {
    let list = state.reminders.lock().unwrap();
    let mut out: Vec<Reminder> = list.iter().filter(|r| !r.done).cloned().collect();
    out.sort_by_key(|r| r.trigger_at());
    out
}

/// 修改已有提醒的标题 / 时间 / 循环规则
#[tauri::command(rename_all = "snake_case")]
pub fn update_reminder(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    title: String,
    remind_at: String,
    repeat: RepeatRule,
) -> Result<Reminder, String> {
    let when = DateTime::parse_from_rfc3339(&remind_at)
        .map_err(|e| format!("时间格式错误: {e}"))?
        .with_timezone(&Local);

    let title = title.trim().to_string();
    if title.is_empty() {
        return Err("提醒内容不能为空".into());
    }

    let out = {
        let mut list = state.reminders.lock().unwrap();
        let Some(r) = list.iter_mut().find(|r| r.id == id) else {
            return Err("提醒不存在".into());
        };
        r.title = title;
        r.remind_at = when;
        r.repeat = repeat;
        // 时间或规则变了，之前那次触发记录就失效了
        r.fired_count = 0;
        r.last_fired_at = None;
        r.snooze_until = None;
        r.clone()
    };
    state.save_reminders()?;
    let _ = app.emit("data-changed", ());
    Ok(out)
}

#[tauri::command(rename_all = "snake_case")]
pub fn complete_reminder(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<(), String> {
    {
        let mut list = state.reminders.lock().unwrap();
        if let Some(r) = list.iter_mut().find(|r| r.id == id) {
            r.snooze_until = None;
            if r.repeat != RepeatRule::None {
                // 刚被调度器触发过：计划已经推进，这里只结束本次
                let just_fired = r
                    .last_fired_at
                    .map(|t| (Local::now() - t).num_seconds().abs() < 120)
                    .unwrap_or(false);
                if !just_fired {
                    if let Some(next) = crate::scheduler::next_occurrence(r.remind_at, r.repeat) {
                        r.remind_at = next;
                    }
                }
            } else {
                r.done = true;
                r.completed_at = Some(Local::now());
            }
        }
    }
    dismiss_alert_inner(&state, &id);
    state.save_reminders()?;
    let _ = app.emit("data-changed", ());
    Ok(())
}

/// 已完成视图：只取一次性提醒，按完成时间倒序
pub fn completed_items(list: &[Reminder], limit: usize) -> Vec<Reminder> {
    let mut out: Vec<Reminder> = list
        .iter()
        .filter(|r| r.done && r.repeat == RepeatRule::None)
        .cloned()
        .collect();
    out.sort_by(|a, b| {
        let ka = a.completed_at.unwrap_or(a.remind_at);
        let kb = b.completed_at.unwrap_or(b.remind_at);
        kb.cmp(&ka)
    });
    out.truncate(limit);
    out
}

/// 把已完成提醒放回待办：时间已过就推到 now + 5 分钟，避免一恢复就弹窗
pub fn revive(r: &mut Reminder, now: DateTime<Local>) {
    r.done = false;
    r.completed_at = None;
    r.fired_count = 0;
    r.last_fired_at = None;
    if r.remind_at <= now {
        r.remind_at = now + chrono::Duration::minutes(5);
    }
}

/// 已完成列表
#[tauri::command(rename_all = "snake_case")]
pub fn list_completed(state: State<'_, AppState>, limit: Option<usize>) -> Vec<Reminder> {
    let list = state.reminders.lock().unwrap();
    completed_items(&list, limit.unwrap_or(200))
}

/// 把已完成的提醒放回待办
#[tauri::command(rename_all = "snake_case")]
pub fn restore_reminder(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<Reminder, String> {
    let now = Local::now();
    let out = {
        let mut list = state.reminders.lock().unwrap();
        let Some(r) = list.iter_mut().find(|r| r.id == id) else {
            return Err("提醒不存在".into());
        };
        revive(r, now);
        r.clone()
    };
    state.save_reminders()?;
    let _ = app.emit("data-changed", ());
    Ok(out)
}

/// 清空已完成，返回清理条数
#[tauri::command(rename_all = "snake_case")]
pub fn clear_completed(app: AppHandle, state: State<'_, AppState>) -> Result<usize, String> {
    let removed = {
        let mut list = state.reminders.lock().unwrap();
        let before = list.len();
        list.retain(|r| !(r.done && r.repeat == RepeatRule::None));
        before - list.len()
    };
    state.save_reminders()?;
    let _ = app.emit("data-changed", ());
    Ok(removed)
}

#[tauri::command(rename_all = "snake_case")]
pub fn delete_reminder(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<(), String> {
    {
        let mut list = state.reminders.lock().unwrap();
        list.retain(|r| r.id != id);
        // 控制历史体积
        if list.len() > 500 {
            let cutoff = list.len() - 500;
            list.drain(0..cutoff);
        }
    }
    dismiss_alert_inner(&state, &id);
    state.save_reminders()?;
    let _ = app.emit("data-changed", ());
    Ok(())
}

#[tauri::command(rename_all = "snake_case")]
pub fn snooze_reminder(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    minutes: i64,
) -> Result<(), String> {
    let until = Local::now() + chrono::Duration::minutes(minutes.max(1));
    {
        let mut list = state.reminders.lock().unwrap();
        if let Some(r) = list.iter_mut().find(|r| r.id == id) {
            // 只动临时触发时间：重复提醒的下一次仍按原周期推算
            r.snooze_until = Some(until);
            r.done = false;
        }
    }
    dismiss_alert_inner(&state, &id);
    state.save_reminders()?;
    let _ = app.emit("data-changed", ());
    Ok(())
}

fn dismiss_alert_inner(state: &AppState, id: &str) {
    let mut alerts = state.alerts.lock().unwrap();
    alerts.retain(|r| r.id != id);
    if alerts.is_empty() {
        state.alerting.store(false, Ordering::SeqCst);
    }
}

#[tauri::command(rename_all = "snake_case")]
pub fn dismiss_alert(app: AppHandle, state: State<'_, AppState>, id: String) {
    dismiss_alert_inner(&state, &id);
    let _ = app.emit("data-changed", ());
}

#[tauri::command(rename_all = "snake_case")]
pub fn get_active_alerts(state: State<'_, AppState>) -> Vec<Reminder> {
    state.alerts.lock().unwrap().clone()
}

#[tauri::command(rename_all = "snake_case")]
pub fn get_settings(state: State<'_, AppState>) -> Settings {
    state.settings.lock().unwrap().clone()
}

#[tauri::command(rename_all = "snake_case")]
pub fn save_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: Settings,
) -> Result<(), String> {
    {
        let mut s = state.settings.lock().unwrap();
        *s = settings;
    }
    state.save_settings()?;
    let _ = app.emit("data-changed", ());
    Ok(())
}

#[tauri::command(rename_all = "snake_case")]
pub fn get_data_dir(state: State<'_, AppState>) -> String {
    state.dir.to_string_lossy().to_string()
}

#[derive(serde::Serialize)]
pub struct AppStatus {
    pub shortcut_ok: bool,
    pub shortcut: String,
    pub data_dir: String,
    pub autostart: bool,
    /// 应用版本，取自 Cargo.toml，跟安装包版本自动一致
    pub version: String,
}

#[tauri::command(rename_all = "snake_case")]
pub fn get_status(app: AppHandle, state: State<'_, AppState>) -> AppStatus {
    use tauri_plugin_autostart::ManagerExt;
    AppStatus {
        shortcut_ok: state.shortcut_ok.load(Ordering::SeqCst),
        shortcut: state.settings.lock().unwrap().shortcut.clone(),
        data_dir: state.dir.to_string_lossy().to_string(),
        autostart: app.autolaunch().is_enabled().unwrap_or(false),
        version: env!("CARGO_PKG_VERSION").to_string(),
    }
}

#[tauri::command(rename_all = "snake_case")]
pub fn set_autostart(app: AppHandle, enabled: bool) -> Result<bool, String> {
    use tauri_plugin_autostart::ManagerExt;
    let al = app.autolaunch();
    if enabled {
        al.enable().map_err(|e| format!("开启开机自启失败: {e}"))?;
    } else {
        al.disable().map_err(|e| format!("关闭开机自启失败: {e}"))?;
    }
    let actual = al.is_enabled().unwrap_or(enabled);

    // 同步托盘里的勾选状态
    if let Some(h) = app.try_state::<crate::TrayHandles>() {
        let _ = h.autostart.set_checked(actual);
    }
    Ok(actual)
}

#[tauri::command(rename_all = "snake_case")]
pub fn set_panel_height(app: AppHandle, height: f64) -> Result<(), String> {
    use tauri::{LogicalPosition, LogicalSize};

    let Some(win) = app.get_webview_window("main") else {
        return Ok(());
    };
    let h = height.clamp(300.0, 760.0);
    let scale = win.scale_factor().map_err(|e| e.to_string())?;

    // 可见时保持视觉中心不动：高度变化同步平移一半差值（隐藏时改由显示前居中处理）
    if win.is_visible().unwrap_or(false) {
        if let (Ok(size), Ok(pos)) = (win.outer_size(), win.outer_position()) {
            let old = size.to_logical::<f64>(scale).height;
            if (old - h).abs() > 0.5 {
                let p = pos.to_logical::<f64>(scale);
                let _ = win.set_position(LogicalPosition::new(p.x, p.y + (old - h) / 2.0));
            }
        }
    }
    win.set_size(LogicalSize::new(780.0, h))
        .map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn hide_window(app: AppHandle, state: State<'_, AppState>) {
    // 收起后解除「正在提醒」的锁定，下次失焦才能正常自动隐藏
    state.alerting.store(false, Ordering::SeqCst);
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.hide();
    }
}

#[tauri::command(rename_all = "snake_case")]
pub fn quit_app(app: AppHandle) {
    app.exit(0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn at(h: u32, m: u32) -> DateTime<Local> {
        Local.with_ymd_and_hms(2026, 12, 3, h, m, 0).unwrap()
    }

    fn mk(id: &str, done: bool, repeat: RepeatRule, remind: DateTime<Local>) -> Reminder {
        Reminder {
            id: id.into(),
            title: id.into(),
            note: None,
            remind_at: remind,
            created_at: remind,
            repeat,
            done,
            fired_count: 0,
            last_fired_at: None,
            snooze_until: None,
            completed_at: if done { Some(remind) } else { None },
        }
    }

    #[test]
    fn completed_only_contains_one_shot_and_sorts_desc() {
        let list = vec![
            mk("a", false, RepeatRule::None, at(9, 0)),          // 待办 → 排除
            mk("b", true, RepeatRule::None, at(8, 0)),           // 已完成，较早
            mk("c", true, RepeatRule::None, at(10, 0)),          // 已完成，较晚
            mk("d", true, RepeatRule::Daily, at(11, 0)),         // 重复任务不进历史
        ];
        let out = completed_items(&list, 10);
        assert_eq!(out.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), vec!["c", "b"]);
    }

    #[test]
    fn completed_respects_limit() {
        let list: Vec<Reminder> = (0..5)
            .map(|i| mk(&format!("r{i}"), true, RepeatRule::None, at(8 + i, 0)))
            .collect();
        assert_eq!(completed_items(&list, 2).len(), 2);
    }

    #[test]
    fn revive_pushes_overdue_to_five_minutes_later() {
        let now = at(12, 0);
        let mut r = mk("x", true, RepeatRule::None, at(9, 0));
        revive(&mut r, now);
        assert!(!r.done);
        assert!(r.completed_at.is_none());
        assert_eq!(r.remind_at, now + chrono::Duration::minutes(5));
    }

    #[test]
    fn revive_keeps_future_time() {
        let now = at(12, 0);
        let mut r = mk("y", true, RepeatRule::None, at(18, 0));
        revive(&mut r, now);
        assert!(!r.done);
        assert_eq!(r.remind_at, at(18, 0));
    }
}
