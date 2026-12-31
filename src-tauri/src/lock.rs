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
use std::time::Duration;

use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

use crate::i18n::{current_lang, lock_window_title, tr};
use crate::keyboard;
use crate::state::{AppState, LockConfig};

/// 锁屏窗口的标签：主屏为 `lock`，其余屏幕为 `lock-<序号>`。
pub(crate) fn is_lock_label(label: &str) -> bool {
    label == "lock" || label.starts_with("lock-")
}

/// 打开全屏置顶的提醒窗口（每个显示器一个），并同步启用键盘拦截。
pub fn open(app: &AppHandle, duration_secs: u64, force_lock: bool) -> Result<(), String> {
    let state = app.state::<AppState>();

    {
        let mut config = state.lock_config.lock().map_err(|_| {
            let lang = current_lang(app);
            tr(
                lang,
                "锁屏配置状态已损坏",
                "Break configuration state is corrupted",
            )
            .to_string()
        })?;
        *config = LockConfig {
            duration_secs,
            force_lock,
        };
    }

    let generation = state.lock_generation.fetch_add(1, Ordering::SeqCst) + 1;

    // 清理可能残留的旧窗口，避免重复触发时叠加。
    destroy_windows(app);
    create_windows(app)?;

    // 拦截失败时仍正常显示锁屏，不向用户暴露权限或兼容性提示。
    keyboard::start();

    // 每 2 秒重新断言置顶与焦点，防止被其他窗口抢占。
    let handle = app.clone();
    std::thread::spawn(move || {
        let iterations = (duration_secs.min(1800) / 2).saturating_add(15);
        for _ in 0..iterations {
            std::thread::sleep(Duration::from_secs(2));

            let state = handle.state::<AppState>();
            if state.lock_generation.load(Ordering::SeqCst) != generation {
                break;
            }

            let labels: Vec<String> = handle
                .webview_windows()
                .into_keys()
                .filter(|label| is_lock_label(label))
                .collect();
            if labels.is_empty() {
                break;
            }

            for label in labels {
                let Some(window) = handle.get_webview_window(&label) else {
                    continue;
                };
                let _ = window.set_always_on_top(true);
                // 只让主屏窗口持续抢焦点，避免多屏互相抢占。
                if label == "lock" {
                    let _ = window.set_focus();
                }
            }
        }
    });

    // 兜底关闭：即使渲染进程计时被节流或关闭请求失败，也保证按时结束。
    let close_handle = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(duration_secs.saturating_add(5)));

        let state = close_handle.state::<AppState>();
        if state.lock_generation.load(Ordering::SeqCst) != generation {
            return;
        }

        crate::scheduler::resolve_lock(&close_handle, crate::state::LockOutcome::Completed);
    });

    Ok(())
}

/// 在每个显示器上创建覆盖全屏的提醒窗口，仅主屏获得焦点。
fn create_windows(app: &AppHandle) -> Result<(), String> {
    let lang = current_lang(app);
    let title = lock_window_title(lang);
    let monitors = app.available_monitors().unwrap_or_default();

    // 拿不到显示器信息时退化为单窗口全屏。
    if monitors.is_empty() {
        let window = WebviewWindowBuilder::new(app, "lock", WebviewUrl::App("lock.html".into()))
            .title(title)
            .fullscreen(true)
            .always_on_top(true)
            .decorations(false)
            .skip_taskbar(true)
            .resizable(false)
            .focused(true)
            .visible(true)
            .background_color(tauri::window::Color(26, 26, 46, 255))
            .build()
            .map_err(|error| match lang {
                crate::i18n::Lang::ZhCn => format!("创建锁屏窗口失败: {error}"),
                crate::i18n::Lang::EnUs => format!("Failed to create break window: {error}"),
            })?;

        let _ = window.show();
        let _ = window.set_focus();
        return Ok(());
    }

    // 找出主显示器：优先匹配系统主屏，匹配不到就用第一块屏。
    let primary_monitor = app.primary_monitor().ok().flatten();
    let primary_key = primary_monitor
        .as_ref()
        .map(|monitor| (*monitor.position(), *monitor.size()));
    let primary_index = monitors
        .iter()
        .position(|monitor| {
            primary_key.is_some_and(|key| key == (*monitor.position(), *monitor.size()))
        })
        .unwrap_or(0);

    for (index, monitor) in monitors.iter().enumerate() {
        let is_primary = index == primary_index;
        let label = if is_primary {
            "lock".to_string()
        } else {
            format!("lock-{index}")
        };

        let position = monitor.position();
        let size = monitor.size();

        let window = WebviewWindowBuilder::new(app, label, WebviewUrl::App("lock.html".into()))
            .title(title)
            .always_on_top(true)
            .decorations(false)
            .skip_taskbar(true)
            .resizable(false)
            .visible(false)
            .background_color(tauri::window::Color(26, 26, 46, 255))
            .build()
            .map_err(|error| match lang {
                crate::i18n::Lang::ZhCn => format!("创建锁屏窗口失败: {error}"),
                crate::i18n::Lang::EnUs => format!("Failed to create break window: {error}"),
            })?;

        // 先把窗口挪到目标显示器，再进入全屏。
        // 直接用显示器尺寸铺满会受系统非客户区边框影响，导致屏幕边缘漏出一道背景色。
        let _ = window.set_position(tauri::PhysicalPosition::new(position.x, position.y));
        let _ = window.set_size(tauri::PhysicalSize::new(size.width, size.height));
        let _ = window.show();
        let _ = window.set_fullscreen(true);

        if is_primary {
            let _ = window.set_focus();
        }
    }

    Ok(())
}

/// 关闭全部锁屏窗口并停止键盘拦截。
pub fn close(app: &AppHandle) {
    keyboard::stop();

    let state = app.state::<AppState>();
    state.lock_generation.fetch_add(1, Ordering::SeqCst);

    destroy_windows(app);
}

fn destroy_windows(app: &AppHandle) {
    let labels: Vec<String> = app
        .webview_windows()
        .into_keys()
        .filter(|label| is_lock_label(label))
        .collect();

    for label in labels {
        let Some(window) = app.get_webview_window(&label) else {
            continue;
        };
        if let Err(error) = window.destroy() {
            eprintln!("[lock] 销毁 {label} 失败: {error}，尝试 close");
            let _ = window.close();
        }
    }
}
