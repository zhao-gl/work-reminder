mod ai;
mod commands;
mod models;
mod parser;
mod scheduler;
mod store;

use std::sync::atomic::Ordering;

use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, Wry, WindowEvent};
use tauri_plugin_autostart::ManagerExt as AutostartExt;
use tauri_plugin_global_shortcut::{
    Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState,
};

use store::AppState;

/// 托盘菜单里需要回写的控件
pub struct TrayHandles {
    pub autostart: CheckMenuItem<Wry>,
}

/// 托盘菜单被点击
fn handle_menu(app: &AppHandle, id: &str) {
    match id {
        "open" => show_panel(app),
        "list" => {
            show_panel(app);
            let _ = app.emit("navigate", "list");
        }
        "settings" => {
            show_panel(app);
            let _ = app.emit("navigate", "settings");
        }
        "autostart" => {
            // 以插件真实状态为准，不依赖勾选项的自动翻转
            let current = app.autolaunch().is_enabled().unwrap_or(false);
            let next = !current;
            let done = if next {
                app.autolaunch().enable()
            } else {
                app.autolaunch().disable()
            };
            if let Err(e) = done {
                eprintln!("[warn] 切换开机自启失败: {e}");
            }
            let actual = app.autolaunch().is_enabled().unwrap_or(current);
            if let Some(h) = app.try_state::<TrayHandles>() {
                let _ = h.autostart.set_checked(actual);
            }
            let _ = app.emit("autostart-changed", actual);
        }
        "quit" => app.exit(0),
        _ => {}
    }
}

fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let autostart_on = app.autolaunch().is_enabled().unwrap_or(false);

    let open = MenuItem::with_id(app, "open", "打开面板", true, Some("Alt+Space"))?;
    let list = MenuItem::with_id(app, "list", "待办提醒", true, None::<&str>)?;
    let settings = MenuItem::with_id(app, "settings", "设置", true, None::<&str>)?;
    let autostart = CheckMenuItem::with_id(
        app,
        "autostart",
        "开机自启",
        true,
        autostart_on,
        None::<&str>,
    )?;
    let quit = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
    let sep1 = PredefinedMenuItem::separator(app)?;
    let sep2 = PredefinedMenuItem::separator(app)?;

    let menu = Menu::with_items(
        app,
        &[&open, &list, &settings, &sep1, &autostart, &sep2, &quit],
    )?;

    app.manage(TrayHandles {
        autostart: autostart.clone(),
    });

    TrayIconBuilder::with_id("main")
        .icon(
            app.default_window_icon()
                .cloned()
                .expect("缺少默认图标"),
        )
        .tooltip("工作提醒 · Alt+Space")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| handle_menu(app, event.id().as_ref()))
        .on_tray_icon_event(|tray, event| {
            // 左键直接呼出面板，右键出菜单
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_panel(tray.app_handle());
            }
        })
        .build(app)?;

    Ok(())
}

/// 按当前尺寸把面板居中到所在显示器（高度会随视图变化）
fn center_panel(win: &tauri::WebviewWindow) {
    let Ok(Some(monitor)) = win.current_monitor() else {
        return;
    };
    let scale = monitor.scale_factor();
    let screen = monitor.size().to_logical::<f64>(scale);
    let origin = monitor.position().to_logical::<f64>(scale);
    let Ok(size) = win.outer_size() else { return };
    let size = size.to_logical::<f64>(scale);

    let x = origin.x + (screen.width - size.width) / 2.0;
    // 略高于正中，符合「视线先看中间偏上」的阅读习惯
    let y = origin.y + (screen.height - size.height) / 2.0 - 48.0;
    let _ = win.set_position(tauri::LogicalPosition::new(x, y.max(origin.y)));
}

fn show_panel(app: &AppHandle) {
    // 面板出现时按「是否有待处理提醒」重新校准，避免标志位残留
    if let Some(state) = app.try_state::<AppState>() {
        let pending = !state.alerts.lock().unwrap().is_empty();
        state.alerting.store(pending, Ordering::SeqCst);
    }
    if let Some(w) = app.get_webview_window("main") {
        center_panel(&w);
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_always_on_top(true);
        let _ = w.set_focus();
    }
    let _ = app.emit("panel-opened", ());
}

fn toggle_panel(app: &AppHandle) {
    let Some(w) = app.get_webview_window("main") else {
        return;
    };
    let visible = w.is_visible().unwrap_or(false);
    let focused = w.is_focused().unwrap_or(false);
    if visible && focused {
        let _ = w.hide();
    } else {
        show_panel(app);
    }
}

fn letter_code(c: char) -> Option<Code> {
    Some(match c.to_ascii_uppercase() {
        'A' => Code::KeyA,
        'B' => Code::KeyB,
        'C' => Code::KeyC,
        'D' => Code::KeyD,
        'E' => Code::KeyE,
        'F' => Code::KeyF,
        'G' => Code::KeyG,
        'H' => Code::KeyH,
        'I' => Code::KeyI,
        'J' => Code::KeyJ,
        'K' => Code::KeyK,
        'L' => Code::KeyL,
        'M' => Code::KeyM,
        'N' => Code::KeyN,
        'O' => Code::KeyO,
        'P' => Code::KeyP,
        'Q' => Code::KeyQ,
        'R' => Code::KeyR,
        'S' => Code::KeyS,
        'T' => Code::KeyT,
        'U' => Code::KeyU,
        'V' => Code::KeyV,
        'W' => Code::KeyW,
        'X' => Code::KeyX,
        'Y' => Code::KeyY,
        'Z' => Code::KeyZ,
        _ => return None,
    })
}

fn key_code(s: &str) -> Option<Code> {
    let low = s.to_ascii_lowercase();
    if let Some(c) = low.chars().next() {
        if low.chars().count() == 1 {
            if c.is_ascii_alphabetic() {
                return letter_code(c);
            }
            if c.is_ascii_digit() {
                return Some(match c {
                    '0' => Code::Digit0,
                    '1' => Code::Digit1,
                    '2' => Code::Digit2,
                    '3' => Code::Digit3,
                    '4' => Code::Digit4,
                    '5' => Code::Digit5,
                    '6' => Code::Digit6,
                    '7' => Code::Digit7,
                    '8' => Code::Digit8,
                    _ => Code::Digit9,
                });
            }
        }
    }
    Some(match low.as_str() {
        "space" => Code::Space,
        "enter" | "return" => Code::Enter,
        "tab" => Code::Tab,
        "escape" | "esc" => Code::Escape,
        "backquote" | "`" => Code::Backquote,
        "f1" => Code::F1,
        "f2" => Code::F2,
        "f3" => Code::F3,
        "f4" => Code::F4,
        "f5" => Code::F5,
        "f6" => Code::F6,
        "f7" => Code::F7,
        "f8" => Code::F8,
        "f9" => Code::F9,
        "f10" => Code::F10,
        "f11" => Code::F11,
        "f12" => Code::F12,
        _ => return None,
    })
}

/// 解析 "Alt+Space" / "Ctrl+Shift+K" 这类字符串
fn parse_shortcut(s: &str) -> Option<Shortcut> {
    let mut mods = Modifiers::empty();
    let mut code: Option<Code> = None;
    for part in s.split('+').map(str::trim).filter(|p| !p.is_empty()) {
        match part.to_ascii_lowercase().as_str() {
            "alt" | "option" => mods |= Modifiers::ALT,
            "ctrl" | "control" => mods |= Modifiers::CONTROL,
            "shift" => mods |= Modifiers::SHIFT,
            "win" | "super" | "meta" | "cmd" | "command" => mods |= Modifiers::SUPER,
            _ => code = key_code(part),
        }
    }
    code.map(|c| Shortcut::new(if mods.is_empty() { None } else { Some(mods) }, c))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // 单实例必须最先注册：重复启动时唤起已有窗口，避免抢热键和并发写数据文件
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            show_panel(app);
        }))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--silent"]),
        ))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        toggle_panel(app);
                    }
                })
                .build(),
        )
        .setup(|app| {
            let handle = app.handle().clone();
            let state = AppState::load(&handle);
            let shortcut_text = state.settings.lock().unwrap().shortcut.clone();
            app.manage(state);

            // 注册全局快捷键，失败则退回 Alt+Space；仍失败就直接把窗口亮出来
            let target = parse_shortcut(&shortcut_text)
                .or_else(|| parse_shortcut("Alt+Space"))
                .expect("快捷键配置无效");
            let mut registered = app.global_shortcut().register(target).is_ok();
            if !registered {
                eprintln!("[warn] 注册快捷键 {shortcut_text} 失败，尝试 Alt+Space");
                if let Some(fallback) = parse_shortcut("Alt+Space") {
                    registered = app.global_shortcut().register(fallback).is_ok();
                }
            }
            if let Some(st) = app.try_state::<AppState>() {
                st.shortcut_ok.store(registered, Ordering::SeqCst);
            }

            // 失焦自动隐藏（有提醒弹窗时保持显示）
            if let Some(win) = app.get_webview_window("main") {
                let h = app.handle().clone();
                win.on_window_event(move |event| {
                    if let WindowEvent::Focused(false) = event {
                        let keep = h
                            .try_state::<AppState>()
                            .map(|s| s.alerting.load(Ordering::SeqCst))
                            .unwrap_or(false);
                        if !keep {
                            if let Some(w) = h.get_webview_window("main") {
                                let _ = w.hide();
                            }
                        }
                    }
                });
            }

            scheduler::spawn(app.handle().clone());

            if let Err(e) = setup_tray(app.handle()) {
                eprintln!("[warn] 托盘图标创建失败: {e}");
            }

            // 热键没注册成功时，至少让用户能看到窗口，而不是一个看不见的进程
            if !registered {
                let h = app.handle().clone();
                tauri::async_runtime::spawn(async move {
                    tokio::time::sleep(std::time::Duration::from_millis(600)).await;
                    show_panel(&h);
                });
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::parse_draft,
            commands::create_reminder,
            commands::update_reminder,
            commands::list_reminders,
            commands::list_completed,
            commands::restore_reminder,
            commands::clear_completed,
            commands::complete_reminder,
            commands::delete_reminder,
            commands::snooze_reminder,
            commands::dismiss_alert,
            commands::get_active_alerts,
            commands::get_settings,
            commands::save_settings,
            commands::get_data_dir,
            commands::get_status,
            commands::set_autostart,
            commands::set_panel_height,
            commands::hide_window,
            commands::quit_app,
        ])
        .run(tauri::generate_context!())
        .expect("启动 Tauri 应用失败");
}
