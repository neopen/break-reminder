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

//! 后端界面语言解析与简短文案映射。
//!
//! 托盘、系统通知、窗口标题与诊断信息在 Rust 侧生成，需要与前端语言设置保持一致。

use std::sync::OnceLock;

use tauri::{AppHandle, Manager};

use crate::config::{AppConfig, LanguageSetting};
use crate::state::AppState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    ZhCn,
    EnUs,
}

impl Lang {
    pub fn parse(tag: &str) -> Self {
        if tag.trim().to_ascii_lowercase().starts_with("zh") {
            Self::ZhCn
        } else {
            Self::EnUs
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::ZhCn => "zh-CN",
            Self::EnUs => "en-US",
        }
    }
}

/// 按当前语言返回对应文案。
pub fn tr(lang: Lang, zh: &'static str, en: &'static str) -> &'static str {
    match lang {
        Lang::ZhCn => zh,
        Lang::EnUs => en,
    }
}

pub fn resolve_setting(setting: &LanguageSetting) -> Lang {
    match setting {
        LanguageSetting::System => system_lang(),
        LanguageSetting::ZhCn => Lang::ZhCn,
        LanguageSetting::EnUs => Lang::EnUs,
    }
}

pub fn resolve_config(config: &AppConfig) -> Lang {
    resolve_setting(&config.language)
}

pub fn current_lang(app: &AppHandle) -> Lang {
    let state = app.state::<AppState>();
    let setting = state
        .config
        .lock()
        .map(|config| config.language.clone())
        .unwrap_or_default();
    resolve_setting(&setting)
}

pub fn main_window_title(lang: Lang) -> &'static str {
    tr(lang, "别坐了 · Breakly", "Breakly")
}

pub fn lock_window_title(lang: Lang) -> &'static str {
    tr(lang, "健康提醒", "Break Time")
}

/// 语言切换后同步主窗口与锁屏窗口标题。
pub fn sync_window_titles(app: &AppHandle) {
    let lang = current_lang(app);

    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_title(main_window_title(lang));
    }

    let lock_title = lock_window_title(lang);
    for (label, window) in app.webview_windows() {
        if crate::lock::is_lock_label(&label) {
            let _ = window.set_title(lock_title);
        }
    }
}

fn system_lang() -> Lang {
    static CACHE: OnceLock<Lang> = OnceLock::new();
    *CACHE.get_or_init(detect_system_lang)
}

#[cfg(target_os = "windows")]
fn detect_system_lang() -> Lang {
    use windows_sys::Win32::Globalization::GetUserDefaultLocaleName;

    let mut buffer = [0u16; 85];
    let length = unsafe { GetUserDefaultLocaleName(buffer.as_mut_ptr(), buffer.len() as i32) };
    if length > 1 {
        let tag = String::from_utf16_lossy(&buffer[..(length as usize - 1)]);
        return Lang::parse(&tag);
    }
    env_lang().unwrap_or(Lang::EnUs)
}

#[cfg(target_os = "macos")]
fn detect_system_lang() -> Lang {
    if let Ok(output) = std::process::Command::new("defaults")
        .args(["read", "-g", "AppleLocale"])
        .output()
    {
        if output.status.success() {
            let tag = String::from_utf8_lossy(&output.stdout);
            if !tag.trim().is_empty() {
                return Lang::parse(&tag);
            }
        }
    }
    env_lang().unwrap_or(Lang::EnUs)
}

#[cfg(all(unix, not(target_os = "macos")))]
fn detect_system_lang() -> Lang {
    env_lang().unwrap_or(Lang::EnUs)
}

#[cfg(not(any(windows, unix)))]
fn detect_system_lang() -> Lang {
    Lang::EnUs
}

fn env_lang() -> Option<Lang> {
    for key in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(value) = std::env::var(key) {
            if !value.trim().is_empty() {
                return Some(Lang::parse(&value));
            }
        }
    }
    None
}
