use std::fs;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Mutex;

use tauri::{AppHandle, Manager};

use crate::models::{Reminder, Settings};

pub struct AppState {
    pub dir: PathBuf,
    pub reminders: Mutex<Vec<Reminder>>,
    pub settings: Mutex<Settings>,
    /// 当前正在展示的提醒（等待用户处理）
    pub alerts: Mutex<Vec<Reminder>>,
    /// 有提醒弹窗时禁止失焦隐藏
    pub alerting: AtomicBool,
    /// 全局热键是否注册成功（失败时前端会提示改快捷键）
    pub shortcut_ok: AtomicBool,
}

fn read_json<T: for<'de> serde::Deserialize<'de>>(path: &PathBuf) -> Option<T> {
    let text = fs::read_to_string(path).ok()?;
    match serde_json::from_str::<T>(&text) {
        Ok(v) => Some(v),
        Err(e) => {
            // 文件损坏时先改名备份，否则下一次保存会直接把它覆盖掉，数据就没了
            let bak = path.with_extension("json.bak");
            let _ = fs::rename(path, &bak);
            eprintln!(
                "[warn] {} 解析失败（{e}），已备份为 {}",
                path.display(),
                bak.display()
            );
            None
        }
    }
}

fn write_json<T: serde::Serialize>(path: &PathBuf, v: &T) -> Result<(), String> {
    let tmp = path.with_extension("json.tmp");
    let data = serde_json::to_string_pretty(v).map_err(|e| e.to_string())?;
    fs::write(&tmp, data).map_err(|e| format!("写入失败: {e}"))?;
    fs::rename(&tmp, path).map_err(|e| format!("保存失败: {e}"))?;
    Ok(())
}

impl AppState {
    pub fn load(app: &AppHandle) -> Self {
        let dir = app
            .path()
            .app_data_dir()
            .unwrap_or_else(|_| PathBuf::from("."));
        let _ = fs::create_dir_all(&dir);

        let reminders: Vec<Reminder> = read_json(&dir.join("reminders.json")).unwrap_or_default();
        let settings: Settings = read_json(&dir.join("settings.json")).unwrap_or_default();

        AppState {
            dir,
            reminders: Mutex::new(reminders),
            settings: Mutex::new(settings),
            alerts: Mutex::new(Vec::new()),
            alerting: AtomicBool::new(false),
            shortcut_ok: AtomicBool::new(true),
        }
    }

    pub fn save_reminders(&self) -> Result<(), String> {
        let list = self.reminders.lock().unwrap().clone();
        write_json(&self.dir.join("reminders.json"), &list)
    }

    pub fn save_settings(&self) -> Result<(), String> {
        let s = self.settings.lock().unwrap().clone();
        write_json(&self.dir.join("settings.json"), &s)
    }
}
