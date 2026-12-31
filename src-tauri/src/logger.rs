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

//! 轻量滚动日志：写入应用日志目录，超过上限后轮转一份备份。

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use chrono::Local;
use tauri::{AppHandle, Manager};

/// 单个日志文件的最大体积，超过后轮转为 `breakly.1.log`。
const MAX_LOG_BYTES: u64 = 512 * 1024;
const LOG_FILE_NAME: &str = "breakly.log";
const LOG_BACKUP_NAME: &str = "breakly.1.log";

static LOG_FILE: Mutex<Option<PathBuf>> = Mutex::new(None);

/// 初始化日志文件路径；无法获取日志目录时静默降级为空日志。
pub fn init(app: &AppHandle) {
    let Ok(dir) = app.path().app_log_dir() else {
        return;
    };
    if fs::create_dir_all(&dir).is_err() {
        return;
    }

    if let Ok(mut slot) = LOG_FILE.lock() {
        *slot = Some(dir.join(LOG_FILE_NAME));
    }
    let lang = crate::i18n::resolve_setting(&crate::config::LanguageSetting::System);
    let message = match lang {
        crate::i18n::Lang::ZhCn => format!("应用启动 v{}", app.package_info().version),
        crate::i18n::Lang::EnUs => format!("App started v{}", app.package_info().version),
    };
    log("info", &message);
}

/// 追加一条日志；`level` 使用 info / warn / error。
pub fn log(level: &str, message: &str) {
    let Ok(slot) = LOG_FILE.lock() else {
        return;
    };
    let Some(path) = slot.as_ref() else {
        return;
    };

    rotate_if_needed(path);

    let line = format!(
        "[{}] [{}] {}\n",
        Local::now().format("%Y-%m-%d %H:%M:%S"),
        level,
        message
    );
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = file.write_all(line.as_bytes());
    }
}

/// 读取日志末尾若干行，用于诊断信息展示。
pub fn tail(max_lines: usize) -> String {
    let Ok(slot) = LOG_FILE.lock() else {
        return String::new();
    };
    let Some(path) = slot.as_ref() else {
        return String::new();
    };
    let Ok(content) = fs::read_to_string(path) else {
        return String::new();
    };

    let lines: Vec<&str> = content.lines().collect();
    let start = lines.len().saturating_sub(max_lines);
    lines[start..].join("\n")
}

fn rotate_if_needed(path: &Path) {
    let too_large = fs::metadata(path)
        .map(|meta| meta.len() > MAX_LOG_BYTES)
        .unwrap_or(false);
    if !too_large {
        return;
    }

    let backup = path.with_file_name(LOG_BACKUP_NAME);
    let _ = fs::remove_file(&backup);
    let _ = fs::rename(path, backup);
}
