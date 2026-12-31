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

use std::fs;
use std::path::{Path, PathBuf};

use serde::{de::DeserializeOwned, Serialize};
use tauri::{AppHandle, Manager};

use crate::config::AppConfig;
use crate::i18n::{current_lang, Lang};
use crate::stats::Stats;

pub struct StorePaths {
    pub config: PathBuf,
    pub stats: PathBuf,
}

pub fn init(app: &AppHandle) -> Result<StorePaths, String> {
    let lang = current_lang(app);
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|error| match lang {
            Lang::ZhCn => format!("获取应用数据目录失败: {error}"),
            Lang::EnUs => format!("Failed to locate app data directory: {error}"),
        })?
        .join("data");

    fs::create_dir_all(&dir).map_err(|error| match lang {
        Lang::ZhCn => format!("创建数据目录失败: {error}"),
        Lang::EnUs => format!("Failed to create data directory: {error}"),
    })?;

    Ok(StorePaths {
        config: dir.join("config.json"),
        stats: dir.join("stats.json"),
    })
}

/// 用户明确关闭开机启动的标记文件，存在时启动不再自动恢复自启项。
pub fn is_autostart_disabled(app: &AppHandle) -> bool {
    init(app)
        .map(|paths| paths.config.with_file_name("autostart-disabled").exists())
        .unwrap_or(false)
}

pub fn set_autostart_disabled(app: &AppHandle, disabled: bool) -> Result<(), String> {
    let lang = current_lang(app);
    let marker = init(app)?.config.with_file_name("autostart-disabled");
    if disabled {
        fs::write(&marker, b"1").map_err(|error| match lang {
            Lang::ZhCn => format!("写入开机启动标记失败: {error}"),
            Lang::EnUs => format!("Failed to write launch-at-login marker: {error}"),
        })
    } else if marker.exists() {
        fs::remove_file(&marker).map_err(|error| match lang {
            Lang::ZhCn => format!("清除开机启动标记失败: {error}"),
            Lang::EnUs => format!("Failed to clear launch-at-login marker: {error}"),
        })
    } else {
        Ok(())
    }
}

pub fn load_config(path: &Path) -> AppConfig {
    load_json::<AppConfig>(path).unwrap_or_default().normalize()
}

pub fn load_stats(path: &Path) -> Stats {
    load_json::<Stats>(path).unwrap_or_default()
}

pub fn save_config(path: &Path, config: &AppConfig, lang: Lang) -> Result<(), String> {
    save_json(path, config, lang)
}

pub fn save_stats(path: &Path, stats: &Stats, lang: Lang) -> Result<(), String> {
    save_json(path, stats, lang)
}

fn load_json<T: DeserializeOwned>(path: &Path) -> Option<T> {
    let content = fs::read_to_string(path).ok()?;
    match serde_json::from_str(&content) {
        Ok(value) => Some(value),
        Err(error) => {
            eprintln!("[store] 读取 {} 失败: {error}", path.display());
            None
        }
    }
}

fn save_json<T: Serialize>(path: &Path, value: &T, lang: Lang) -> Result<(), String> {
    let content = serde_json::to_vec_pretty(value).map_err(|error| error.to_string())?;
    let temp = path.with_extension("tmp");

    fs::write(&temp, content).map_err(|error| match lang {
        Lang::ZhCn => format!("写入临时文件失败: {error}"),
        Lang::EnUs => format!("Failed to write temporary file: {error}"),
    })?;

    if path.exists() {
        fs::remove_file(path).map_err(|error| match lang {
            Lang::ZhCn => format!("删除旧数据文件失败: {error}"),
            Lang::EnUs => format!("Failed to remove old data file: {error}"),
        })?;
    }

    fs::rename(&temp, path).map_err(|error| match lang {
        Lang::ZhCn => format!("替换数据文件失败: {error}"),
        Lang::EnUs => format!("Failed to replace data file: {error}"),
    })
}
