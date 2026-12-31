/*
 * Copyright 2026 neopen (余一叶知秋尽)
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *     `https://www.apache.org/licenses/LICENSE-2.0`
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */

use std::sync::atomic::Ordering;

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

use crate::i18n::{current_lang, tr, Lang};
use crate::scheduler;
use crate::state::AppState;

fn tray_tooltip(lang: Lang) -> &'static str {
    tr(lang, "Breakly - 拒绝久坐", "Breakly - Sit less")
}

/// 创建托盘图标。左键打开主窗口，右键弹出菜单。
pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let menu = build_menu(app)?;
    let lang = current_lang(app);

    let mut builder = TrayIconBuilder::with_id("main-tray")
        .tooltip(tray_tooltip(lang))
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(move |tray, event| {
            let TrayIconEvent::Click {
                button,
                button_state,
                ..
            } = event
            else {
                return;
            };

            if !matches!(button_state, MouseButtonState::Up) {
                return;
            }

            // 左键：打开主窗口；右键交给系统弹出菜单。
            if matches!(button, MouseButton::Left) {
                show_main_window(tray.app_handle());
            }
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }

    builder.build(app)?;
    Ok(())
}

/// 调度状态变化后刷新托盘菜单，让「下次提醒」时间保持最新。
pub fn refresh_menu(app: &AppHandle) {
    let Some(tray) = app.tray_by_id("main-tray") else {
        return;
    };
    let lang = current_lang(app);
    let _ = tray.set_tooltip(Some(tray_tooltip(lang)));
    match build_menu(app) {
        Ok(menu) => {
            let _ = tray.set_menu(Some(menu));
        }
        Err(error) => eprintln!("[tray] 刷新托盘菜单失败: {error}"),
    }
}

fn build_menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let lang = current_lang(app);
    let (running, next_at) = {
        let state = app.state::<AppState>();
        (
            state.scheduler.running.load(Ordering::SeqCst),
            state.scheduler.next_at.lock().ok().and_then(|slot| *slot),
        )
    };

    let next_label = match next_at {
        Some(value) => match lang {
            Lang::ZhCn => format!("下次提醒 {}", value.format("%H:%M")),
            Lang::EnUs => format!("Next reminder {}", value.format("%H:%M")),
        },
        None => tr(lang, "下次提醒 --:--", "Next reminder --:--").to_string(),
    };

    let next_item = MenuItem::with_id(app, "next-info", next_label, false, None::<&str>)?;
    let show_item = MenuItem::with_id(
        app,
        "show",
        tr(lang, "显示主窗口", "Show main window"),
        true,
        None::<&str>,
    )?;
    let start_item = MenuItem::with_id(
        app,
        "start",
        tr(lang, "开始提醒", "Start reminders"),
        !running,
        None::<&str>,
    )?;
    let stop_item = MenuItem::with_id(
        app,
        "stop",
        tr(lang, "停止提醒", "Stop reminders"),
        running,
        None::<&str>,
    )?;
    let pause_item = MenuItem::with_id(
        app,
        "pause-30",
        tr(lang, "暂停 30 分钟", "Pause 30 min"),
        running,
        None::<&str>,
    )?;
    let pause_today_item = MenuItem::with_id(
        app,
        "pause-today",
        tr(lang, "今天不再提醒", "Pause today"),
        running,
        None::<&str>,
    )?;
    let skip_item = MenuItem::with_id(
        app,
        "skip",
        tr(lang, "跳过本次", "Skip"),
        running,
        None::<&str>,
    )?;
    let rest_item = MenuItem::with_id(
        app,
        "rest-now",
        tr(lang, "立即休息", "Break now"),
        true,
        None::<&str>,
    )?;
    let quit_item = MenuItem::with_id(
        app,
        "quit",
        tr(lang, "退出应用", "Quit"),
        true,
        None::<&str>,
    )?;

    let snooze_menu = Submenu::with_id(app, "snooze", tr(lang, "稍后提醒", "Snooze"), running)?;
    for minutes in [5, 10, 15, 30] {
        let label = match lang {
            Lang::ZhCn => format!("{minutes} 分钟后提醒"),
            Lang::EnUs => format!("Remind me in {minutes} min"),
        };
        let item = MenuItem::with_id(app, format!("snooze-{minutes}"), label, true, None::<&str>)?;
        snooze_menu.append(&item)?;
    }

    let separator_one = PredefinedMenuItem::separator(app)?;
    let separator_two = PredefinedMenuItem::separator(app)?;
    let separator_three = PredefinedMenuItem::separator(app)?;

    Menu::with_items(
        app,
        &[
            &next_item,
            &separator_one,
            &show_item,
            &separator_two,
            &start_item,
            &stop_item,
            &pause_item,
            &pause_today_item,
            &snooze_menu,
            &skip_item,
            &rest_item,
            &separator_three,
            &quit_item,
        ],
    )
}

/// 处理托盘菜单项事件。菜单通过右键弹出，因此使用应用级菜单事件。
pub fn handle_menu_event(app: &AppHandle, id: &str) {
    // 锁屏提醒期间禁用托盘菜单的全部操作，避免用户强制关闭。
    if app.get_webview_window("lock").is_some() {
        return;
    }

    match id {
        "show" => show_main_window(app),
        "start" => {
            if let Err(error) = scheduler::start(app) {
                eprintln!("[tray] 启动提醒失败: {error}");
            }
        }
        "stop" => scheduler::stop(app),
        "pause-30" => {
            // 暂停 = 在剩余时间上顺延，与「稍后提醒」（从现在起重新计时）不同。
            if let Err(error) = scheduler::pause_for(app, 30) {
                eprintln!("[tray] 暂停提醒失败: {error}");
            }
        }
        "pause-today" => {
            if let Err(error) = scheduler::pause_today(app) {
                eprintln!("[tray] 暂停今日提醒失败: {error}");
            }
        }
        "skip" => {
            if let Err(error) = scheduler::skip(app) {
                eprintln!("[tray] 跳过提醒失败: {error}");
            }
        }
        "rest-now" => {
            if let Err(error) = scheduler::rest_now(app) {
                eprintln!("[tray] 立即休息失败: {error}");
            }
        }
        id if id.starts_with("snooze-") => {
            let minutes = id.trim_start_matches("snooze-").parse::<u32>().unwrap_or(5);
            if let Err(error) = scheduler::snooze(app, minutes) {
                eprintln!("[tray] 稍后提醒失败: {error}");
            }
        }
        "quit" => {
            app.state::<AppState>()
                .quitting
                .store(true, Ordering::SeqCst);
            app.exit(0);
        }
        _ => {}
    }
}

fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}
