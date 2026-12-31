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

use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_autostart::ManagerExt as AutostartManagerExt;

use crate::config::AppConfig;
use crate::i18n::{current_lang, resolve_config, tr, Lang};
use crate::keyboard;
use crate::lock;
use crate::scheduler::{self, SchedulerStatus};
use crate::state::{AppState, LockConfig, LockOutcome};
use crate::stats::StatsSummary;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeStatus {
    pub blocking: bool,
    pub hook_installed: bool,
    pub platform_supported: bool,
    pub platform: String,
}

#[tauri::command]
pub fn get_runtime_status() -> RuntimeStatus {
    RuntimeStatus {
        blocking: keyboard::is_blocking(),
        hook_installed: keyboard::is_installed(),
        platform_supported: keyboard::is_supported(),
        platform: std::env::consts::OS.to_string(),
    }
}

#[tauri::command]
pub fn get_config(state: State<'_, AppState>) -> AppConfig {
    state
        .config
        .lock()
        .map(|config| config.clone())
        .unwrap_or_default()
}

#[tauri::command]
pub fn save_config(app: AppHandle, config: AppConfig) -> Result<AppConfig, String> {
    scheduler::apply_config(&app, config)
}

#[tauri::command]
pub fn get_stats(app: AppHandle) -> StatsSummary {
    scheduler::refresh_stats(&app)
}

#[tauri::command]
pub fn reset_today_stats(app: AppHandle) -> StatsSummary {
    scheduler::reset_today(&app)
}

#[tauri::command]
pub fn get_daily_records(app: AppHandle) -> Vec<crate::stats::DailyRecord> {
    scheduler::daily_records(&app)
}

#[tauri::command]
pub fn get_scheduler_status(app: AppHandle) -> SchedulerStatus {
    scheduler::status(&app)
}

/// 诊断信息：版本、系统、配置摘要与日志尾部，供用户一键复制反馈。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Diagnostics {
    pub version: String,
    pub platform: String,
    pub generated_at: String,
    pub summary: String,
    pub log_tail: String,
}

#[tauri::command]
pub fn get_diagnostics(app: AppHandle) -> Diagnostics {
    let info = app.package_info();
    let state = app.state::<AppState>();
    let config = state
        .config
        .lock()
        .map(|config| config.clone())
        .unwrap_or_default();
    let status = scheduler::status(&app);
    let stats = scheduler::refresh_stats(&app);
    let lang = resolve_config(&config);

    let mode = match config.notification_type {
        crate::config::NotificationType::Desktop => tr(lang, "桌面通知", "Desktop notification"),
        crate::config::NotificationType::Lock => tr(lang, "锁屏", "Lock screen"),
    };
    let next = status.next_at.clone().unwrap_or_else(|| "--".to_string());
    let paused = if status.paused {
        match lang {
            Lang::ZhCn => format!(
                "是（{} 恢复）",
                status.paused_until.clone().unwrap_or_default()
            ),
            Lang::EnUs => format!(
                "Yes (resumes at {})",
                status.paused_until.clone().unwrap_or_default()
            ),
        }
    } else {
        tr(lang, "否", "No").to_string()
    };
    let generated_at = now_text();
    let scheduler_state = if status.running {
        tr(lang, "运行中", "Running")
    } else {
        tr(lang, "未运行", "Stopped")
    };

    let summary = match lang {
        Lang::ZhCn => format!(
            "Breakly v{}（{} {}）\n\
             生成时间：{}\n\
             工作时段：{}–{}（{}）\n\
             提醒间隔：{} 分钟｜休息时长：{} 分钟｜递增休息：{}\n\
             提醒方式：{}｜强制锁屏：{}｜系统锁屏：{}\n\
             声音提示：{}｜提醒前预告：{} 秒｜智能免打扰：{}\n\
             调度状态：{}｜下次提醒：{}｜今天不再提醒：{}\n\
             今日活动：{}/{}｜连续打卡：{} 天｜本周完成：{}%",
            info.version,
            std::env::consts::OS,
            std::env::consts::ARCH,
            generated_at,
            config.start_time,
            config.end_time,
            weekday_label(&config.active_days, lang),
            config.interval_minutes,
            config.lock_minutes,
            on_off(config.progressive_break, lang),
            mode,
            on_off(config.force_lock, lang),
            on_off(config.system_lock, lang),
            on_off(config.sound_enabled, lang),
            config.pre_notice_seconds,
            on_off(config.smart_dnd, lang),
            scheduler_state,
            next,
            paused,
            stats.today_count,
            stats.daily_target,
            stats.continuous_days,
            stats.weekly_rate,
        ),
        Lang::EnUs => format!(
            "Breakly v{} ({} {})\n\
             Generated: {}\n\
             Work hours: {}–{} ({})\n\
             Interval: {} min | Break length: {} min | Progressive breaks: {}\n\
             Reminder mode: {} | Force lock: {} | System lock: {}\n\
             Alert sound: {} | Pre-notice: {} s | Smart DND: {}\n\
             Scheduler: {} | Next reminder: {} | Paused today: {}\n\
             Today: {}/{} | Streak: {} days | This week: {}%",
            info.version,
            std::env::consts::OS,
            std::env::consts::ARCH,
            generated_at,
            config.start_time,
            config.end_time,
            weekday_label(&config.active_days, lang),
            config.interval_minutes,
            config.lock_minutes,
            on_off(config.progressive_break, lang),
            mode,
            on_off(config.force_lock, lang),
            on_off(config.system_lock, lang),
            on_off(config.sound_enabled, lang),
            config.pre_notice_seconds,
            on_off(config.smart_dnd, lang),
            scheduler_state,
            next,
            paused,
            stats.today_count,
            stats.daily_target,
            stats.continuous_days,
            stats.weekly_rate,
        ),
    };

    Diagnostics {
        version: info.version.to_string(),
        platform: format!("{} {}", std::env::consts::OS, std::env::consts::ARCH),
        generated_at: generated_at.clone(),
        summary,
        log_tail: crate::logger::tail(200),
    }
}

fn now_text() -> String {
    let now = chrono::Local::now();
    now.format("%Y-%m-%d %H:%M:%S").to_string()
}

fn on_off(value: bool, lang: Lang) -> &'static str {
    match (value, lang) {
        (true, Lang::ZhCn) => "开",
        (false, Lang::ZhCn) => "关",
        (true, Lang::EnUs) => "On",
        (false, Lang::EnUs) => "Off",
    }
}

fn weekday_label(days: &[u8], lang: Lang) -> String {
    const ZH_NAMES: [&str; 7] = ["周一", "周二", "周三", "周四", "周五", "周六", "周日"];
    const EN_NAMES: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

    if days.len() >= 7 {
        return tr(lang, "每天", "Every day").to_string();
    }
    let names = match lang {
        Lang::ZhCn => &ZH_NAMES,
        Lang::EnUs => &EN_NAMES,
    };
    let separator = tr(lang, "、", ", ");
    days.iter()
        .filter_map(|day| names.get(*day as usize).copied())
        .collect::<Vec<_>>()
        .join(separator)
}

#[tauri::command]
pub fn start_reminders(app: AppHandle) -> Result<(), String> {
    scheduler::start(&app)
}

#[tauri::command]
pub fn stop_reminders(app: AppHandle) {
    scheduler::stop(&app);
}

#[tauri::command]
pub fn snooze_reminder(app: AppHandle, minutes: u32) -> Result<(), String> {
    scheduler::snooze(&app, minutes)
}

#[tauri::command]
pub fn skip_reminder(app: AppHandle) -> Result<(), String> {
    scheduler::skip(&app)
}

#[tauri::command]
pub fn pause_today_reminder(app: AppHandle) -> Result<(), String> {
    scheduler::pause_today(&app)
}

#[tauri::command]
pub fn complete_lock(app: AppHandle) -> Result<(), String> {
    scheduler::resolve_lock(&app, LockOutcome::Completed);
    Ok(())
}

#[tauri::command]
pub fn get_lock_config(state: State<'_, AppState>) -> LockConfig {
    state
        .lock_config
        .lock()
        .map(|config| config.clone())
        .unwrap_or_default()
}

#[tauri::command]
pub fn set_keyboard_blocking(enabled: bool) -> Result<(), String> {
    if enabled {
        keyboard::start();
    } else {
        keyboard::stop();
    }
    Ok(())
}

#[tauri::command]
pub fn open_lock_window(
    app: AppHandle,
    duration_secs: Option<u64>,
    force_lock: Option<bool>,
) -> Result<(), String> {
    let duration = duration_secs.unwrap_or(60).clamp(5, 3600);
    lock::open(&app, duration, force_lock.unwrap_or(false))
}

#[tauri::command]
pub async fn close_lock_window(app: AppHandle) -> Result<(), String> {
    // 异步命令先返回 IPC 响应，再销毁窗口，避免在窗口自身的调用里等待。
    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        scheduler::resolve_lock(&handle, LockOutcome::Cancelled);
    });
    Ok(())
}

#[tauri::command]
pub fn open_main_window(app: AppHandle) -> Result<(), String> {
    let Some(window) = app.get_webview_window("main") else {
        let lang = current_lang(&app);
        return Err(tr(lang, "主窗口不存在", "Main window does not exist").to_string());
    };

    window.show().map_err(|error| error.to_string())?;
    let _ = window.unminimize();
    window.set_focus().map_err(|error| error.to_string())
}

#[tauri::command]
pub fn get_autostart_enabled(app: AppHandle) -> bool {
    app.autolaunch().is_enabled().unwrap_or(false)
}

/// 设置开机自启，并同步记录用户的明确选择，避免下次启动被默认开启逻辑覆盖。
#[tauri::command]
pub fn set_autostart_enabled(app: AppHandle, enabled: bool) -> Result<bool, String> {
    let manager = app.autolaunch();
    if enabled {
        manager.enable().map_err(|error| error.to_string())?;
    } else {
        manager.disable().map_err(|error| error.to_string())?;
    }
    crate::store::set_autostart_disabled(&app, !enabled)?;
    Ok(manager.is_enabled().unwrap_or(enabled))
}

#[tauri::command]
pub fn quit_app(app: AppHandle) {
    app.state::<AppState>()
        .quitting
        .store(true, Ordering::SeqCst);
    app.exit(0);
}
