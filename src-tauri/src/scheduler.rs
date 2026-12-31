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
use std::time::Duration as StdDuration;

use chrono::{DateTime, Duration, Local, TimeZone};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_notification::NotificationExt;

use crate::config::{AppConfig, NotificationType};
use crate::i18n::{current_lang, resolve_config, tr, Lang};
use crate::lock;
use crate::state::{AppState, LockOutcome};
use crate::stats::Stats;
use crate::store;

const MAX_SLEEP_MS: i64 = 5 * 60 * 1000;
/// 实际经过时间明显超过计划睡眠时间，视为系统休眠/挂起过。
const RESUME_GAP_MS: i64 = 30 * 1000;
/// 休眠/锁屏检测轮询间隔；即使提醒未运行也能感知唤醒。
const RESUME_WATCH_INTERVAL: StdDuration = StdDuration::from_secs(2);
/// 检测到全屏/会议时每次顺延的时长。
const DEFER_STEP_SECS: u64 = 5 * 60;
/// 单次提醒最多累计顺延的时长，超过后照常提醒。
const MAX_DEFER_SECS: u64 = 30 * 60;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SchedulerStatus {
    pub running: bool,
    pub next_at: Option<String>,
    pub next_at_iso: Option<String>,
    pub lock_open: bool,
    /// 是否处于「今天不再提醒」状态
    pub paused: bool,
    pub paused_until: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReminderEvent {
    pub mode: String,
    pub sound_enabled: bool,
}

/// 提醒前的预告事件，前端用于弹出轻提示。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreNoticeEvent {
    pub seconds: u32,
}

/// 因全屏/会议而顺延提醒的事件。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReminderPostponedEvent {
    pub minutes: u32,
}

pub fn status(app: &AppHandle) -> SchedulerStatus {
    let state = app.state::<AppState>();
    let next = state.scheduler.next_at.lock().ok().and_then(|slot| *slot);
    let now = Local::now();
    let paused_until = state
        .paused_until
        .lock()
        .ok()
        .and_then(|slot| *slot)
        .filter(|until| now < *until);

    SchedulerStatus {
        running: state.scheduler.running.load(Ordering::SeqCst),
        next_at: next
            .as_ref()
            .map(|value| value.format("%H:%M:%S").to_string()),
        next_at_iso: next.map(|value| value.to_rfc3339()),
        lock_open: app.get_webview_window("lock").is_some(),
        paused: paused_until.is_some(),
        paused_until: paused_until.map(|until| until.format("%H:%M").to_string()),
    }
}

pub fn emit_status(app: &AppHandle) {
    let _ = app.emit("scheduler-status", status(app));
    // 托盘菜单里的「下次提醒」时间跟随调度状态刷新。
    crate::tray::refresh_menu(app);
}

/// 用户手动启动提醒（主界面或托盘）：不受工作时段限制。
pub fn start(app: &AppHandle) -> Result<(), String> {
    start_inner(app, true)
}

/// 自动启动提醒（开机、进入工作时段、解锁）：仅在工作时段内生效。
pub(crate) fn start_auto(app: &AppHandle) -> Result<(), String> {
    start_inner(app, false)
}

fn start_inner(app: &AppHandle, manual: bool) -> Result<(), String> {
    let state = app.state::<AppState>();
    let lang = current_lang(app);
    let config = state
        .config
        .lock()
        .map_err(|_| tr(lang, "配置状态已损坏", "Configuration state is corrupted").to_string())?
        .clone();
    let now = Local::now();

    // 工作时段只约束自动启动；手动启动在任何时间都允许。
    if !manual && !config.is_within_work_window(now) {
        return Err(match lang {
            Lang::ZhCn => format!(
                "当前不在工作时段（{}–{}），提醒未启动",
                config.start_time, config.end_time
            ),
            Lang::EnUs => format!(
                "Outside work hours ({}–{}); reminders were not started",
                config.start_time, config.end_time
            ),
        });
    }

    state
        .scheduler
        .manual_override
        .store(manual, Ordering::SeqCst);

    // 手动启动提醒视为取消「今天不再提醒」。
    if let Ok(mut slot) = state.paused_until.lock() {
        *slot = None;
    }

    if state.scheduler.running.swap(true, Ordering::SeqCst) {
        emit_status(app);
        return Ok(());
    }

    let next = now + Duration::minutes(config.interval_minutes as i64);
    state.scheduler.deferred_seconds.store(0, Ordering::SeqCst);
    state.scheduler.skip_streak.store(0, Ordering::SeqCst);
    *state
        .scheduler
        .next_at
        .lock()
        .map_err(|_| tr(lang, "调度状态已损坏", "Scheduler state is corrupted").to_string())? =
        Some(next);

    let generation = state.scheduler.generation.fetch_add(1, Ordering::SeqCst) + 1;
    let start_message = match lang {
        Lang::ZhCn => format!("提醒已启动，下次 {}", next.format("%H:%M")),
        Lang::EnUs => format!("Reminders started, next at {}", next.format("%H:%M")),
    };
    crate::logger::log("info", &start_message);
    emit_status(app);
    spawn_loop(app.clone(), generation);
    Ok(())
}

pub fn stop(app: &AppHandle) {
    let state = app.state::<AppState>();
    state
        .scheduler
        .manual_override
        .store(false, Ordering::SeqCst);
    state.scheduler.running.store(false, Ordering::SeqCst);
    state.scheduler.generation.fetch_add(1, Ordering::SeqCst);
    state.scheduler.skip_streak.store(0, Ordering::SeqCst);

    if let Ok(mut slot) = state.scheduler.next_at.lock() {
        *slot = None;
    }
    state.scheduler.deferred_seconds.store(0, Ordering::SeqCst);
    if let Some(sender) = take_lock_sender(app) {
        let _ = sender.send(LockOutcome::Cancelled);
    }

    lock::close(app);
    let lang = current_lang(app);
    crate::logger::log("info", tr(lang, "提醒已停止", "Reminders stopped"));
    emit_status(app);
}

/// 今天不再提醒：停止倒计时，并阻止监视循环在本日内自动恢复。
pub fn pause_today(app: &AppHandle) -> Result<(), String> {
    let now = Local::now();
    let tomorrow = now
        .date_naive()
        .succ_opt()
        .and_then(|date| date.and_hms_opt(0, 0, 0))
        .and_then(|naive| Local.from_local_datetime(&naive).single())
        .unwrap_or_else(|| now + Duration::days(1));

    let lang = current_lang(app);
    app.state::<AppState>()
        .paused_until
        .lock()
        .map_err(|_| tr(lang, "暂停状态已损坏", "Pause state is corrupted").to_string())?
        .replace(tomorrow);

    stop(app);
    crate::logger::log(
        "info",
        tr(
            lang,
            "今天不再提醒，将在次日零点恢复",
            "Paused for today; resumes at midnight",
        ),
    );
    Ok(())
}

/// 当前提醒是否由用户手动启动（不受工作时段自动启停约束）。
fn is_manual(app: &AppHandle) -> bool {
    app.state::<AppState>()
        .scheduler
        .manual_override
        .load(Ordering::SeqCst)
}

/// 当前是否处于「今天不再提醒」状态；暂停到期后自动清除标记。
fn is_paused(app: &AppHandle, now: DateTime<Local>) -> bool {
    let state = app.state::<AppState>();
    let Ok(mut slot) = state.paused_until.lock() else {
        return false;
    };

    match *slot {
        Some(until) if now < until => true,
        Some(_) => {
            *slot = None;
            false
        }
        None => false,
    }
}

/// 清零递增休息的累计跳过次数；仅手动点击跳过会累加，其他被动错过场景需重置。
fn reset_skip_streak(app: &AppHandle) {
    app.state::<AppState>()
        .scheduler
        .skip_streak
        .store(0, Ordering::SeqCst);
}

/// 本次休息的实际时长；开启递增休息后，连续跳过会逐步延长 1–3 分钟。
fn break_duration_secs(app: &AppHandle, config: &AppConfig) -> u64 {
    let base = config.lock_minutes.clamp(1, 30);
    let extra = if config.progressive_break {
        app.state::<AppState>()
            .scheduler
            .skip_streak
            .load(Ordering::SeqCst)
            .min(3)
    } else {
        0
    };

    ((base + extra) as u64) * 60
}

pub fn apply_config(app: &AppHandle, config: AppConfig) -> Result<AppConfig, String> {
    let normalized = config.normalize();

    let lang = resolve_config(&normalized);
    let previous_interval = {
        let state = app.state::<AppState>();
        let mut slot = state.config.lock().map_err(|_| {
            tr(lang, "配置状态已损坏", "Configuration state is corrupted").to_string()
        })?;
        let previous = slot.interval_minutes;
        *slot = normalized.clone();
        previous
    };

    let paths = store::init(app)?;
    store::save_config(&paths.config, &normalized, lang)?;
    // 语言可能已变化，立即同步窗口标题；托盘菜单会在下方 emit_status 时刷新。
    crate::i18n::sync_window_titles(app);

    // 只有修改提醒间隔才重置倒计时；其他参数在下一轮触发时读取新配置。
    let state = app.state::<AppState>();
    if state.scheduler.running.load(Ordering::SeqCst) {
        if normalized.interval_minutes != previous_interval {
            let now = Local::now();
            if normalized.is_within_work_window(now) || is_manual(app) {
                schedule_next(app, &normalized, now);
            } else {
                stop(app);
            }
        } else {
            emit_status(app);
        }
    } else {
        emit_status(app);
    }

    Ok(normalized)
}

pub fn snooze(app: &AppHandle, minutes: u32) -> Result<(), String> {
    let minutes = minutes.clamp(1, 120);
    let lang = current_lang(app);
    let state = app.state::<AppState>();
    if !state.scheduler.running.load(Ordering::SeqCst) {
        return Err(tr(lang, "提醒尚未启动", "Reminders are not running").to_string());
    }
    clear_pause_hold(app);

    if app.get_webview_window("lock").is_some() {
        let force = state
            .lock_config
            .lock()
            .map(|config| config.force_lock)
            .unwrap_or(false);
        if force {
            return Err(tr(
                lang,
                "强制锁屏期间无法稍后提醒",
                "Cannot snooze during a forced break",
            )
            .to_string());
        }

        if let Some(sender) = take_lock_sender(app) {
            let _ = sender.send(LockOutcome::Snoozed(minutes));
        }
        lock::close(app);
        return Ok(());
    }

    set_next(app, Local::now() + Duration::minutes(minutes as i64));
    Ok(())
}

/// 在现有倒计时基础上顺延，用于托盘「暂停 N 分钟」：
/// 暂停期间剩余时间保持不变，恢复后从暂停前的余量继续倒数。
/// 暂停窗口内重复点击不叠加，始终只按一次顺延。
pub fn pause_for(app: &AppHandle, minutes: u32) -> Result<(), String> {
    let minutes = minutes.clamp(1, 120);
    let lang = current_lang(app);
    let state = app.state::<AppState>();
    if !state.scheduler.running.load(Ordering::SeqCst) {
        return Err(tr(lang, "提醒尚未启动", "Reminders are not running").to_string());
    }
    if app.get_webview_window("lock").is_some() {
        return Ok(());
    }

    let now = Local::now();
    {
        let mut hold =
            state.scheduler.pause_hold_until.lock().map_err(|_| {
                tr(lang, "调度状态已损坏", "Scheduler state is corrupted").to_string()
            })?;
        if let Some(until) = *hold {
            if now < until {
                return Ok(());
            }
        }
        *hold = Some(now + Duration::minutes(minutes as i64));
    }

    let current = state
        .scheduler
        .next_at
        .lock()
        .ok()
        .and_then(|slot| *slot)
        .unwrap_or(now);
    set_next(app, current.max(now) + Duration::minutes(minutes as i64));
    Ok(())
}

/// 清除「暂停 N 分钟」窗口，避免旧的暂停窗口影响后续操作。
fn clear_pause_hold(app: &AppHandle) {
    let state = app.state::<AppState>();
    let _ = state
        .scheduler
        .pause_hold_until
        .lock()
        .map(|mut hold| *hold = None);
}

pub fn skip(app: &AppHandle) -> Result<(), String> {
    let lang = current_lang(app);
    let state = app.state::<AppState>();
    if !state.scheduler.running.load(Ordering::SeqCst) {
        return Err(tr(lang, "提醒尚未启动", "Reminders are not running").to_string());
    }
    clear_pause_hold(app);

    if app.get_webview_window("lock").is_some() {
        let force = state
            .lock_config
            .lock()
            .map(|config| config.force_lock)
            .unwrap_or(false);
        if force {
            return Err(tr(
                lang,
                "强制锁屏期间无法跳过",
                "Cannot skip during a forced break",
            )
            .to_string());
        }

        if let Some(sender) = take_lock_sender(app) {
            let _ = sender.send(LockOutcome::SkipRequested);
        }
        lock::close(app);
        return Ok(());
    }

    let config = state
        .config
        .lock()
        .map_err(|_| tr(lang, "配置状态已损坏", "Configuration state is corrupted").to_string())?
        .clone();
    state.scheduler.skip_streak.fetch_add(1, Ordering::SeqCst);
    schedule_next(app, &config, Local::now());
    Ok(())
}

pub fn resolve_lock(app: &AppHandle, outcome: LockOutcome) {
    if let Some(sender) = take_lock_sender(app) {
        let _ = sender.send(outcome);
    }
    lock::close(app);
    emit_status(app);
}

/// 立即开始一次休息，不等待下一个提醒周期。
pub fn rest_now(app: &AppHandle) -> Result<(), String> {
    if app.get_webview_window("lock").is_some() {
        let lang = current_lang(app);
        return Err(tr(lang, "休息提醒已经打开了", "A break is already open").to_string());
    }

    let config = current_config(app);
    let duration_secs = config.lock_minutes.clamp(1, 30).saturating_mul(60) as u64;
    let running = app
        .state::<AppState>()
        .scheduler
        .running
        .load(Ordering::SeqCst);

    // 先把下一轮计划推到休息结束之后，避免休息期间再次触发提醒。
    if running {
        set_next(
            app,
            Local::now()
                + Duration::seconds(duration_secs as i64)
                + Duration::minutes(config.interval_minutes as i64),
        );
    }

    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        let outcome = run_lock(&handle, duration_secs, config.force_lock).await;
        let still_running = handle
            .state::<AppState>()
            .scheduler
            .running
            .load(Ordering::SeqCst);

        match outcome {
            LockOutcome::Completed => {
                handle
                    .state::<AppState>()
                    .scheduler
                    .skip_streak
                    .store(0, Ordering::SeqCst);
                record_activity(&handle);
                if config.system_lock {
                    lock_system();
                }
            }
            LockOutcome::Snoozed(minutes) => {
                if still_running {
                    set_next(
                        &handle,
                        Local::now() + Duration::minutes(minutes.clamp(1, 120) as i64),
                    );
                }
            }
            LockOutcome::SkipRequested => {
                handle
                    .state::<AppState>()
                    .scheduler
                    .skip_streak
                    .fetch_add(1, Ordering::SeqCst);
                if still_running {
                    schedule_next(&handle, &config, Local::now());
                }
            }
            LockOutcome::Cancelled => {
                if still_running {
                    schedule_next(&handle, &config, Local::now());
                }
            }
        }
    });

    Ok(())
}

pub fn on_lock_destroyed(app: &AppHandle) {
    if let Some(sender) = take_lock_sender(app) {
        let _ = sender.send(LockOutcome::Cancelled);
    }
}

pub fn record_activity(app: &AppHandle) {
    let state = app.state::<AppState>();
    let (summary, snapshot) = {
        let Ok(mut stats) = state.stats.lock() else {
            return;
        };
        let now = Local::now();
        stats.rollover(now);
        stats.record_activity(now);
        (stats.summary(now), stats.clone())
    };

    save_stats(app, &snapshot);
    let _ = app.emit("stats-updated", summary);
    emit_status(app);
}

pub fn refresh_stats(app: &AppHandle) -> crate::stats::StatsSummary {
    let state = app.state::<AppState>();
    let (summary, changed, snapshot) = {
        let Ok(mut stats) = state.stats.lock() else {
            let now = Local::now();
            return Stats::default().summary(now);
        };
        let now = Local::now();
        let mut changed = stats.rollover(now);
        changed |= stats.fix_streak(now);
        (stats.summary(now), changed, stats.clone())
    };

    if changed {
        save_stats(app, &snapshot);
    }
    summary
}

pub fn daily_records(app: &AppHandle) -> Vec<crate::stats::DailyRecord> {
    let state = app.state::<AppState>();
    let Ok(stats) = state.stats.lock() else {
        return Vec::new();
    };
    stats.recent_daily_records(Local::now(), 730)
}

pub fn reset_today(app: &AppHandle) -> crate::stats::StatsSummary {
    let state = app.state::<AppState>();
    let (summary, snapshot) = {
        let Ok(mut stats) = state.stats.lock() else {
            let now = Local::now();
            return Stats::default().summary(now);
        };
        let now = Local::now();
        stats.reset_today(now);
        (stats.summary(now), stats.clone())
    };

    save_stats(app, &snapshot);
    let _ = app.emit("stats-updated", summary.clone());
    summary
}

/// 监听系统休眠与锁屏：唤醒/解锁后重新开始计时；若开启自启动提醒则自动恢复运行。
///
/// 注意：即使提醒未运行也要持续跟踪锁屏状态。合盖前若在工作时段外，提醒会被停止；
/// 开盖唤醒时系统往往还停留在锁屏界面，此时只有真正解锁的那一刻才能判断是否需要自动启动。
pub fn spawn_resume_watcher(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let mut last_tick = Local::now();
        let mut system_locked = is_system_locked();
        let mut lock_known = true;
        let mut in_work_window = current_config(&app).is_within_work_window(last_tick);

        loop {
            tokio::time::sleep(RESUME_WATCH_INTERVAL).await;
            let now = Local::now();
            let gap = (now - last_tick).num_milliseconds();
            last_tick = now;

            // 休眠唤醒：先把锁屏状态同步好。若唤醒时仍在锁屏，交给下面的解锁分支处理。
            if gap > RESUME_GAP_MS {
                system_locked = is_system_locked();
                lock_known = true;
                handle_resume(&app, system_locked);
                in_work_window = current_config(&app).is_within_work_window(now);
                continue;
            }

            let config = current_config(&app);
            let running = app
                .state::<AppState>()
                .scheduler
                .running
                .load(Ordering::SeqCst);
            let within = config.is_within_work_window(now);

            // 「今天不再提醒」期间停止计时，也不自动恢复；到期后自动清除标记。
            if is_paused(&app, now) {
                if running {
                    stop(&app);
                }
                lock_known = false;
                continue;
            }

            // 离开工作时段后自动停止提醒，避免显示跨天的大倒计时；
            // 用户手动启动的提醒不受工作时段限制，继续运行。
            if !within && !(running && is_manual(&app)) {
                if running {
                    stop(&app);
                }
                lock_known = false;
                in_work_window = false;
                continue;
            }

            // 提醒未运行且未开启自启动时，无需检测锁屏，减少无谓开销。
            if !running && !config.auto_start_reminders {
                lock_known = false;
                in_work_window = true;
                continue;
            }

            let locked_now = is_system_locked();

            // 进入工作时段且提醒未运行、当前已解锁时，自动开始倒计时。
            if !in_work_window {
                in_work_window = within;
                if !locked_now && !running && within && config.auto_start_reminders {
                    if let Err(error) = start_auto(&app) {
                        eprintln!("[scheduler] 进入工作时段后自动启动提醒失败: {error}");
                    }
                }
            }

            // 始终跟踪锁屏状态，尤其是提醒未运行时，否则解锁后无法自动启动。
            if !lock_known {
                lock_known = true;
                system_locked = locked_now;
                continue;
            }
            if locked_now == system_locked {
                continue;
            }
            system_locked = locked_now;

            // 系统锁屏不干预应用内提醒：弹窗与倒计时保持运行，
            // 只有倒计时自然结束才记录打卡并释放窗口。
            if locked_now {
                continue;
            }

            // 应用内提醒仍在倒计时时，不覆盖进行中的计划，
            // 由本次休息结束后自行安排下一轮。
            if app.get_webview_window("lock").is_some() {
                continue;
            }

            let running = app
                .state::<AppState>()
                .scheduler
                .running
                .load(Ordering::SeqCst);
            if running {
                restart_interval(&app, &config, now);
            } else if within && config.auto_start_reminders {
                // 解锁后提醒未运行（例如休眠期间停止或此前未启动）时，自动开始倒计时。
                if let Err(error) = start_auto(&app) {
                    eprintln!("[scheduler] 解锁后自动启动提醒失败: {error}");
                }
            }
        }
    });
}

fn handle_resume(app: &AppHandle, locked: bool) {
    // 锁屏期间不重新计时，等解锁时由监视循环统一恢复。
    if locked {
        return;
    }

    // 应用内提醒仍在倒计时时保持原计划，结束后再安排下一轮。
    if app.get_webview_window("lock").is_some() {
        return;
    }

    let config = current_config(app);
    let running = app
        .state::<AppState>()
        .scheduler
        .running
        .load(Ordering::SeqCst);
    let now = Local::now();

    // 暂停期间不自动恢复提醒。
    if is_paused(app, now) {
        return;
    }

    // 非工作时段不自动启动提醒；若正在运行且非手动启动则直接停止。
    if !config.is_within_work_window(now) && !is_manual(app) {
        if running {
            stop(app);
        }
        return;
    }

    if running {
        // 休眠时间不计入提醒间隔，从唤醒时刻重新计时。
        restart_interval(app, &config, now);
    } else if config.is_within_work_window(now) && config.auto_start_reminders {
        if let Err(error) = start_auto(app) {
            eprintln!("[scheduler] 休眠唤醒后自动启动提醒失败: {error}");
        }
    }
}

/// 从当前时刻重新开始一个完整间隔。
fn restart_interval(app: &AppHandle, config: &AppConfig, from: DateTime<Local>) {
    clear_pause_hold(app);
    set_next(
        app,
        from + Duration::minutes(config.interval_minutes as i64),
    );
}

fn current_config(app: &AppHandle) -> AppConfig {
    app.state::<AppState>()
        .config
        .lock()
        .map(|config| config.clone())
        .unwrap_or_default()
}

fn spawn_loop(app: AppHandle, generation: u64) {
    tauri::async_runtime::spawn(async move {
        run_loop(app, generation).await;
    });
}

async fn run_loop(app: AppHandle, generation: u64) {
    // 记录已经预告过的目标时间，避免同一个提醒重复预告。
    let mut pre_notified_for: Option<DateTime<Local>> = None;

    loop {
        let (running, current, next) = {
            let state = app.state::<AppState>();
            (
                state.scheduler.running.load(Ordering::SeqCst),
                state.scheduler.generation.load(Ordering::SeqCst),
                state.scheduler.next_at.lock().ok().and_then(|slot| *slot),
            )
        };

        if !running || current != generation {
            break;
        }
        let Some(next) = next else {
            break;
        };

        let config = current_config(&app);
        let pre_seconds = config.pre_notice_seconds.min(60) as i64;
        let pre_at = if pre_seconds > 0 {
            Some(next - Duration::seconds(pre_seconds))
        } else {
            None
        };

        let sleep_started = Local::now();
        // 有预告时先睡到预告时刻，正式提醒由下一轮循环处理。
        let sleep_target = match pre_at {
            Some(at) if pre_notified_for != Some(next) && sleep_started < at => at,
            _ => next,
        };
        let wait_ms = (sleep_target - sleep_started)
            .num_milliseconds()
            .clamp(0, MAX_SLEEP_MS);
        tokio::time::sleep(StdDuration::from_millis((wait_ms + 50) as u64)).await;
        let woke_at = Local::now();

        let (running, current, latest_next) = {
            let state = app.state::<AppState>();
            (
                state.scheduler.running.load(Ordering::SeqCst),
                state.scheduler.generation.load(Ordering::SeqCst),
                state.scheduler.next_at.lock().ok().and_then(|slot| *slot),
            )
        };
        if !running || current != generation {
            break;
        }

        // 休眠期间计时暂停：唤醒后不补发提醒，直接重新开始一个完整间隔。
        if (woke_at - sleep_started).num_milliseconds() > wait_ms + RESUME_GAP_MS {
            let config = current_config(&app);
            if config.is_within_work_window(woke_at) || is_manual(&app) {
                restart_interval(&app, &config, woke_at);
            } else {
                stop(&app);
                break;
            }
            continue;
        }

        // 稍后提醒、跳过或唤醒重置会改写下次时间，避免按旧计划误触发。
        if latest_next != Some(next) {
            continue;
        }

        // 提醒前的预告：只发一次，且仅在提醒仍然有效时发出。
        if let Some(at) = pre_at {
            if pre_notified_for != Some(next) && woke_at >= at && woke_at < next {
                pre_notified_for = Some(next);
                let cfg = current_config(&app);
                if !is_system_locked()
                    && !cfg.do_not_disturb.is_active(woke_at.time())
                    && (cfg.is_within_work_window(woke_at) || is_manual(&app))
                {
                    let seconds = (next - woke_at).num_seconds().clamp(1, 60) as u32;
                    let lang = resolve_config(&cfg);
                    let title = tr(lang, "⏰ 马上就该休息啦", "⏰ Break coming up");
                    let body = match lang {
                        Lang::ZhCn => {
                            format!("{seconds} 秒后开始休息，先保存一下手上的工作吧。")
                        }
                        Lang::EnUs => {
                            format!("Break starts in {seconds}s — save what you are working on.")
                        }
                    };
                    if let Err(error) = app.notification().builder().title(title).body(body).show()
                    {
                        eprintln!("[scheduler] 发送预告通知失败: {error}");
                    }
                    let _ = app.emit("reminder-pre", PreNoticeEvent { seconds });
                }
                continue;
            }
        }

        if Local::now() < next {
            continue;
        }

        let config = current_config(&app);
        let now = Local::now();

        // 锁屏期间跳过本次提醒，不弹窗也不计入统计；被动错过不计入递增休息。
        if is_system_locked() {
            reset_skip_streak(&app);
            schedule_next(&app, &config, now);
            continue;
        }

        // 免打扰期间暂停计时：从免打扰结束时刻起重新开始一个完整间隔。
        // 免打扰期间错过的提醒不视为用户跳过，清除递增休息累计并重新计数。
        if config.do_not_disturb.is_active(now.time()) {
            reset_skip_streak(&app);
            match config.do_not_disturb.active_end_at(now.time()) {
                Some(end) => {
                    let mut resume = now.date_naive().and_time(end);
                    if resume <= now.naive_local() {
                        resume += Duration::days(1);
                    }
                    let wait = resume - now.naive_local();
                    set_next(
                        &app,
                        now + wait + Duration::minutes(config.interval_minutes as i64),
                    );
                }
                None => schedule_next(&app, &config, now),
            }
            continue;
        }

        if !config.is_within_work_window(now) && !is_manual(&app) {
            stop(&app);
            break;
        }

        // 智能免打扰：全屏播放、演示或会议中先把提醒顺延，累计不超过 30 分钟。
        if config.smart_dnd && is_busy_mode() {
            let state = app.state::<AppState>();
            let deferred = state.scheduler.deferred_seconds.load(Ordering::SeqCst);
            if deferred < MAX_DEFER_SECS {
                let extra = DEFER_STEP_SECS.min(MAX_DEFER_SECS - deferred);
                state
                    .scheduler
                    .deferred_seconds
                    .fetch_add(extra, Ordering::SeqCst);
                set_next(&app, now + Duration::seconds(extra as i64));
                let _ = app.emit(
                    "reminder-postponed",
                    ReminderPostponedEvent {
                        minutes: (extra / 60).max(1) as u32,
                    },
                );
                continue;
            }
        }
        // 真正触发提醒后，顺延额度重新计算。
        app.state::<AppState>()
            .scheduler
            .deferred_seconds
            .store(0, Ordering::SeqCst);

        match config.notification_type {
            NotificationType::Desktop => {
                record_activity(&app);
                let lang = resolve_config(&config);
                let title = tr(lang, "🧘 该活动啦！", "🧘 Time to move!");
                let body = tr(
                    lang,
                    "站起来走走，伸个懒腰，活动一下筋骨吧！",
                    "Stand up, walk around, and stretch your body!",
                );
                if let Err(error) = app.notification().builder().title(title).body(body).show() {
                    eprintln!("[scheduler] 发送桌面通知失败: {error}");
                }
                let _ = app.emit(
                    "reminder-due",
                    ReminderEvent {
                        mode: "desktop".to_string(),
                        sound_enabled: config.sound_enabled,
                    },
                );
                schedule_next(&app, &config, Local::now());
            }
            NotificationType::Lock => {
                let duration = break_duration_secs(&app, &config);
                let outcome = run_lock(&app, duration, config.force_lock).await;

                match outcome {
                    LockOutcome::Completed => {
                        // 完成一次休息后，递增休息的累计跳过清零。
                        app.state::<AppState>()
                            .scheduler
                            .skip_streak
                            .store(0, Ordering::SeqCst);
                        record_activity(&app);
                        let lang = resolve_config(&config);
                        crate::logger::log("info", tr(lang, "完成一次休息", "Break completed"));
                        if config.system_lock {
                            lock_system();
                        }
                        schedule_next(&app, &config, Local::now());
                    }
                    LockOutcome::Snoozed(minutes) => {
                        let lang = resolve_config(&config);
                        let message = match lang {
                            Lang::ZhCn => format!("稍后 {minutes} 分钟提醒"),
                            Lang::EnUs => format!("Reminder snoozed for {minutes} min"),
                        };
                        crate::logger::log("info", &message);
                        set_next(
                            &app,
                            Local::now() + Duration::minutes(minutes.clamp(1, 120) as i64),
                        );
                    }
                    LockOutcome::SkipRequested => {
                        app.state::<AppState>()
                            .scheduler
                            .skip_streak
                            .fetch_add(1, Ordering::SeqCst);
                        let lang = resolve_config(&config);
                        crate::logger::log("info", tr(lang, "跳过本次休息", "Break skipped"));
                        schedule_next(&app, &config, Local::now());
                    }
                    LockOutcome::Cancelled => {
                        // 休眠唤醒、系统锁屏、窗口销毁等被动中断：重新计时，但
                        // 不计入递增休息，避免非用户主动跳过也延长下次休息。
                        let running = app
                            .state::<AppState>()
                            .scheduler
                            .running
                            .load(Ordering::SeqCst);
                        if running {
                            schedule_next(&app, &config, Local::now());
                        } else {
                            break;
                        }
                    }
                }
            }
        }
    }
}

async fn run_lock(app: &AppHandle, duration_secs: u64, force_lock: bool) -> LockOutcome {
    let (sender, receiver) = tokio::sync::oneshot::channel();

    // 先清理旧窗口再登记回执通道：销毁旧窗口会触发 on_lock_destroyed，
    // 若此时通道已登记，会被误判为本次休息已被取消。
    if let Err(error) = lock::open(app, duration_secs, force_lock) {
        eprintln!("[scheduler] 打开锁屏失败: {error}");
        let _ = take_lock_sender(app);
        return LockOutcome::Cancelled;
    }
    store_lock_sender(app, sender);

    let result = tokio::time::timeout(StdDuration::from_secs(duration_secs + 5), receiver).await;
    let outcome = match result {
        Ok(Ok(value)) => value,
        _ => LockOutcome::Completed,
    };

    lock::close(app);
    outcome
}

/// 当前 Windows 工作站是否已锁屏。
/// 输入桌面被安全桌面占用时无法打开；再叠加 WTS 会话锁屏标志，避免个别场景漏判。
#[cfg(target_os = "windows")]
fn is_system_locked() -> bool {
    use windows_sys::Win32::System::StationsAndDesktops::{
        CloseDesktop, OpenInputDesktop, DESKTOP_READOBJECTS, DESKTOP_SWITCHDESKTOP,
    };

    let desktop_locked = unsafe {
        let desktop = OpenInputDesktop(0, 0, DESKTOP_READOBJECTS | DESKTOP_SWITCHDESKTOP);
        if desktop.is_null() {
            true
        } else {
            let _ = CloseDesktop(desktop);
            false
        }
    };

    desktop_locked || session_locked()
}

/// 读取 WTS 会话信息中的锁屏标志（WTSINFOEX 的 SessionFlags 最低位为 0 表示已锁屏）。
#[cfg(target_os = "windows")]
fn session_locked() -> bool {
    use windows_sys::Win32::System::RemoteDesktop::{
        WTSFreeMemory, WTSQuerySessionInformationW, WTSSessionInfoEx, WTSINFOEXW,
        WTS_CURRENT_SESSION,
    };

    unsafe {
        let mut buffer: *mut u16 = std::ptr::null_mut();
        let mut bytes: u32 = 0;
        let ok = WTSQuerySessionInformationW(
            std::ptr::null_mut(),
            WTS_CURRENT_SESSION,
            WTSSessionInfoEx,
            &mut buffer,
            &mut bytes,
        );
        if ok == 0 || buffer.is_null() {
            return false;
        }

        let info = &*(buffer as *const WTSINFOEXW);
        let locked = info.Level == 1 && (info.Data.WTSInfoExLevel1.SessionFlags & 1) == 0;
        WTSFreeMemory(buffer as _);
        locked
    }
}

/// macOS：读取 CoreGraphics 会话字典中的 CGSSessionScreenIsLocked 标志。
#[cfg(target_os = "macos")]
fn is_system_locked() -> bool {
    use core_foundation::base::TCFType;
    use core_foundation::string::CFString;

    type CfRef = *const std::ffi::c_void;

    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGSessionCopyCurrentDictionary() -> CfRef;
    }

    extern "C" {
        fn CFDictionaryGetValue(dict: CfRef, key: CfRef) -> CfRef;
        fn CFBooleanGetValue(value: CfRef) -> u8;
        fn CFRelease(value: CfRef);
    }

    unsafe {
        let dict = CGSessionCopyCurrentDictionary();
        if dict.is_null() {
            return false;
        }

        let key = CFString::new("CGSSessionScreenIsLocked");
        let key_ref = key.as_concrete_TypeRef() as CfRef;
        let value = CFDictionaryGetValue(dict, key_ref);
        let locked = !value.is_null() && CFBooleanGetValue(value) != 0;
        CFRelease(dict);
        locked
    }
}

/// Linux：通过 loginctl 查询当前会话的 LockedHint，查询失败时按未锁屏处理。
#[cfg(target_os = "linux")]
fn is_system_locked() -> bool {
    let output = std::process::Command::new("loginctl")
        .args(["show-session", "auto", "--property=LockedHint", "--value"])
        .output();

    match output {
        Ok(output) if output.status.success() => {
            String::from_utf8_lossy(&output.stdout).trim() == "yes"
        }
        _ => false,
    }
}

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
fn is_system_locked() -> bool {
    false
}

/// 当前是否处于全屏应用、演示、会议或摄像头/麦克风占用等不方便打扰的状态。
/// 通知状态查询覆盖全屏播放、投屏演示与专注模式；能力访问记录用于识别
/// 语音/视频会议这类不会改变通知状态的场景。
#[cfg(target_os = "windows")]
fn is_busy_mode() -> bool {
    use windows_sys::Win32::UI::Shell::{
        SHQueryUserNotificationState, QUERY_USER_NOTIFICATION_STATE, QUNS_BUSY,
        QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN,
    };

    let mut state: QUERY_USER_NOTIFICATION_STATE = 0;
    let result = unsafe { SHQueryUserNotificationState(&mut state) };
    let notification_busy = result >= 0
        && matches!(
            state,
            QUNS_BUSY | QUNS_RUNNING_D3D_FULL_SCREEN | QUNS_PRESENTATION_MODE
        );

    notification_busy || capability_in_use("microphone") || capability_in_use("webcam")
}

/// 读取 Windows「隐私和安全性 → 麦克风/摄像头」的使用记录，判断是否有应用正在占用。
/// 设备被占用时 `LastUsedTimeStart` 有值且 `LastUsedTimeStop` 为 0。
#[cfg(target_os = "windows")]
fn capability_in_use(category: &str) -> bool {
    use windows_sys::Win32::Foundation::{ERROR_NO_MORE_ITEMS, ERROR_SUCCESS};
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegEnumKeyExW, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER,
        KEY_READ,
    };

    const CONSENT_STORE: &str =
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore";
    /// FILETIME 从 1601 年起以 100 纳秒计数，换算成 Unix 秒的偏移。
    const FILETIME_UNIX_OFFSET_SECS: u64 = 11_644_473_600;
    /// 超过这个时长的「占用」视为崩溃或关机残留的陈旧记录。
    const STALE_AFTER_SECS: u64 = 12 * 60 * 60;

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    unsafe fn read_qword(key: HKEY, name: &str) -> Option<u64> {
        let name = wide(name);
        let mut value = 0u64;
        let mut size = std::mem::size_of::<u64>() as u32;
        let mut kind = 0u32;
        let status = RegQueryValueExW(
            key,
            name.as_ptr(),
            std::ptr::null(),
            &mut kind,
            &mut value as *mut u64 as *mut u8,
            &mut size,
        );
        (status == ERROR_SUCCESS && size as usize >= std::mem::size_of::<u64>()).then_some(value)
    }

    /// 该键是否记录了一次仍在进行的设备占用。
    unsafe fn in_use(key: HKEY) -> bool {
        let (Some(start), Some(stop)) = (
            read_qword(key, "LastUsedTimeStart"),
            read_qword(key, "LastUsedTimeStop"),
        ) else {
            return false;
        };
        if start == 0 || stop != 0 {
            return false;
        }

        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|elapsed| elapsed.as_secs())
            .unwrap_or(0);
        let started_at = (start / 10_000_000).saturating_sub(FILETIME_UNIX_OFFSET_SECS);
        started_at + STALE_AFTER_SECS >= now
    }

    /// 递归遍历 `ConsentStore\<category>` 下的应用记录。
    unsafe fn scan(key: HKEY, depth: u32) -> bool {
        if in_use(key) {
            return true;
        }
        if depth == 0 {
            return false;
        }

        let mut index = 0u32;
        loop {
            // 注册表键名上限为 255 个字符，256 个 u16 足够容纳并以空字符结尾。
            let mut name = [0u16; 256];
            let mut length = name.len() as u32;
            let status = RegEnumKeyExW(
                key,
                index,
                name.as_mut_ptr(),
                &mut length,
                std::ptr::null(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            );
            if status == ERROR_NO_MORE_ITEMS {
                return false;
            }
            index += 1;
            if status != ERROR_SUCCESS {
                continue;
            }

            let mut child: HKEY = std::ptr::null_mut();
            if RegOpenKeyExW(key, name.as_ptr(), 0, KEY_READ, &mut child) == ERROR_SUCCESS {
                let found = scan(child, depth - 1);
                RegCloseKey(child);
                if found {
                    return true;
                }
            }
        }
    }

    let path = wide(&format!(r"{CONSENT_STORE}\{category}"));
    let mut root: HKEY = std::ptr::null_mut();
    unsafe {
        if RegOpenKeyExW(HKEY_CURRENT_USER, path.as_ptr(), 0, KEY_READ, &mut root) != ERROR_SUCCESS
        {
            return false;
        }
        let active = scan(root, 3);
        RegCloseKey(root);
        active
    }
}

/// macOS：麦克风或摄像头任一被占用即视为会议中。
#[cfg(target_os = "macos")]
fn is_busy_mode() -> bool {
    microphone_in_use() || camera_in_use()
}

/// macOS：是否有进程正在采集麦克风。
/// 优先使用进程级 `kAudioProcessPropertyIsRunningInput`（macOS 14+），
/// 旧系统回退到「具备输入声道的设备正在运行」判断。
#[cfg(target_os = "macos")]
fn microphone_in_use() -> bool {
    use std::ffi::c_void;

    #[repr(C)]
    struct PropertyAddress {
        selector: u32,
        scope: u32,
        element: u32,
    }

    #[link(name = "CoreAudio", kind = "framework")]
    extern "C" {
        fn AudioObjectGetPropertyDataSize(
            object: u32,
            address: *const PropertyAddress,
            qualifier_size: u32,
            qualifier: *const c_void,
            size: *mut u32,
        ) -> i32;
        fn AudioObjectGetPropertyData(
            object: u32,
            address: *const PropertyAddress,
            qualifier_size: u32,
            qualifier: *const c_void,
            size: *mut u32,
            data: *mut c_void,
        ) -> i32;
    }

    const SYSTEM_OBJECT: u32 = 1;
    const DEVICES: u32 = u32::from_be_bytes(*b"dev#");
    const PROCESS_LIST: u32 = u32::from_be_bytes(*b"prs#");
    const PROCESS_RUNNING_INPUT: u32 = u32::from_be_bytes(*b"piri");
    const STREAM_CONFIGURATION: u32 = u32::from_be_bytes(*b"slay");
    const RUNNING_SOMEWHERE: u32 = u32::from_be_bytes(*b"gone");
    const SCOPE_GLOBAL: u32 = u32::from_be_bytes(*b"glob");
    const SCOPE_INPUT: u32 = u32::from_be_bytes(*b"inpt");
    const ELEMENT_MAIN: u32 = 0;

    fn property_size(object: u32, selector: u32, scope: u32) -> Option<u32> {
        let address = PropertyAddress {
            selector,
            scope,
            element: ELEMENT_MAIN,
        };
        let mut size = 0u32;
        let status = unsafe {
            AudioObjectGetPropertyDataSize(object, &address, 0, std::ptr::null(), &mut size)
        };
        (status == 0 && size >= std::mem::size_of::<u32>() as u32).then_some(size)
    }

    fn object_list(object: u32, selector: u32, scope: u32) -> Option<Vec<u32>> {
        let size = property_size(object, selector, scope)?;
        let mut values = vec![0u32; size as usize / 4];
        let address = PropertyAddress {
            selector,
            scope,
            element: ELEMENT_MAIN,
        };
        let mut written = size;
        let status = unsafe {
            AudioObjectGetPropertyData(
                object,
                &address,
                0,
                std::ptr::null(),
                &mut written,
                values.as_mut_ptr() as *mut c_void,
            )
        };
        (status == 0).then_some(values)
    }

    fn u32_property(object: u32, selector: u32) -> Option<u32> {
        let address = PropertyAddress {
            selector,
            scope: SCOPE_GLOBAL,
            element: ELEMENT_MAIN,
        };
        let mut value = 0u32;
        let mut size = std::mem::size_of::<u32>() as u32;
        let status = unsafe {
            AudioObjectGetPropertyData(
                object,
                &address,
                0,
                std::ptr::null(),
                &mut size,
                &mut value as *mut u32 as *mut c_void,
            )
        };
        (status == 0).then_some(value)
    }

    /// 设备输入声道总数，0 表示纯输出设备。
    fn input_channels(device: u32) -> u32 {
        let Some(size) = property_size(device, STREAM_CONFIGURATION, SCOPE_INPUT) else {
            return 0;
        };
        let mut buffers = vec![0u8; size as usize];
        let address = PropertyAddress {
            selector: STREAM_CONFIGURATION,
            scope: SCOPE_INPUT,
            element: ELEMENT_MAIN,
        };
        let mut written = size;
        let status = unsafe {
            AudioObjectGetPropertyData(
                device,
                &address,
                0,
                std::ptr::null(),
                &mut written,
                buffers.as_mut_ptr() as *mut c_void,
            )
        };
        if status != 0 {
            return 0;
        }

        let count = u32::from_ne_bytes(buffers[0..4].try_into().unwrap_or([0; 4])) as usize;
        // AudioBufferList：4 字节缓冲区数量，随后每项 AudioBuffer 为
        // { mNumberChannels: u32, mDataByteSize: u32, mData: *mut c_void }。
        let stride: usize = if cfg!(target_pointer_width = "64") {
            16
        } else {
            12
        };
        let mut channels = 0u32;
        for index in 0..count {
            let offset = 4 + index * stride;
            if offset + 4 > buffers.len() {
                break;
            }
            channels +=
                u32::from_ne_bytes(buffers[offset..offset + 4].try_into().unwrap_or([0; 4]));
        }
        channels
    }

    // 进程级判断能区分「输入占用」与「输出播放」，避免蓝牙耳机放音乐被误判为开麦。
    if let Some(processes) = object_list(SYSTEM_OBJECT, PROCESS_LIST, SCOPE_GLOBAL) {
        let mut supported = false;
        for process in processes {
            match u32_property(process, PROCESS_RUNNING_INPUT) {
                Some(1) => return true,
                Some(_) => supported = true,
                None => {}
            }
        }
        if supported {
            return false;
        }
        // 进程属性在旧系统上不可用，继续走设备级回退。
    }

    let Some(devices) = object_list(SYSTEM_OBJECT, DEVICES, SCOPE_GLOBAL) else {
        return false;
    };
    devices.into_iter().any(|device| {
        input_channels(device) > 0 && u32_property(device, RUNNING_SOMEWHERE) == Some(1)
    })
}

/// macOS：任一摄像头被某个进程使用时视为摄像头占用。
/// 通过 CoreMediaIO 查询 `kCMIODevicePropertyDeviceIsRunningSomewhere`，
/// 并用流的媒体类型过滤掉音频设备，避免播放声音被误判为开摄像头。
#[cfg(target_os = "macos")]
fn camera_in_use() -> bool {
    use std::ffi::c_void;

    #[repr(C)]
    struct PropertyAddress {
        selector: u32,
        scope: u32,
        element: u32,
    }

    #[link(name = "CoreMediaIO", kind = "framework")]
    extern "C" {
        fn CMIOObjectGetPropertyDataSize(
            object: u32,
            address: *const PropertyAddress,
            qualifier_size: u32,
            qualifier: *const c_void,
            size: *mut u32,
        ) -> i32;
        fn CMIOObjectGetPropertyData(
            object: u32,
            address: *const PropertyAddress,
            qualifier_size: u32,
            qualifier: *const c_void,
            data_size: u32,
            size: *mut u32,
            data: *mut c_void,
        ) -> i32;
    }

    #[link(name = "CoreMedia", kind = "framework")]
    extern "C" {
        fn CMFormatDescriptionGetMediaType(description: *const c_void) -> u32;
    }

    const SYSTEM_OBJECT: u32 = 1;
    const DEVICES: u32 = u32::from_be_bytes(*b"dev#");
    const STREAMS: u32 = u32::from_be_bytes(*b"stm#");
    const FORMAT_DESCRIPTION: u32 = u32::from_be_bytes(*b"pft ");
    const RUNNING_SOMEWHERE: u32 = u32::from_be_bytes(*b"gone");
    const VIDEO_MEDIA_TYPE: u32 = u32::from_be_bytes(*b"vide");
    const SCOPE_GLOBAL: u32 = u32::from_be_bytes(*b"glob");
    const ELEMENT_MAIN: u32 = 0;

    fn property_size(object: u32, selector: u32) -> Option<u32> {
        let address = PropertyAddress {
            selector,
            scope: SCOPE_GLOBAL,
            element: ELEMENT_MAIN,
        };
        let mut size = 0u32;
        let status = unsafe {
            CMIOObjectGetPropertyDataSize(object, &address, 0, std::ptr::null(), &mut size)
        };
        (status == 0 && size >= std::mem::size_of::<u32>() as u32).then_some(size)
    }

    fn object_list(object: u32, selector: u32) -> Option<Vec<u32>> {
        let size = property_size(object, selector)?;
        let data_size = size;
        let mut values = vec![0u32; data_size as usize / 4];
        let address = PropertyAddress {
            selector,
            scope: SCOPE_GLOBAL,
            element: ELEMENT_MAIN,
        };
        let mut written = data_size;
        let status = unsafe {
            CMIOObjectGetPropertyData(
                object,
                &address,
                0,
                std::ptr::null(),
                data_size,
                &mut written,
                values.as_mut_ptr() as *mut c_void,
            )
        };
        (status == 0).then_some(values)
    }

    fn running_somewhere(object: u32) -> bool {
        let address = PropertyAddress {
            selector: RUNNING_SOMEWHERE,
            scope: SCOPE_GLOBAL,
            element: ELEMENT_MAIN,
        };
        let mut running = 0u32;
        let mut size = std::mem::size_of::<u32>() as u32;
        let status = unsafe {
            CMIOObjectGetPropertyData(
                object,
                &address,
                0,
                std::ptr::null(),
                size,
                &mut size,
                &mut running as *mut u32 as *mut c_void,
            )
        };
        status == 0 && running != 0
    }

    /// 流的媒体类型，读取失败返回 None。
    fn media_type(stream: u32) -> Option<u32> {
        let address = PropertyAddress {
            selector: FORMAT_DESCRIPTION,
            scope: SCOPE_GLOBAL,
            element: ELEMENT_MAIN,
        };
        let mut description: *mut c_void = std::ptr::null_mut();
        let mut size = std::mem::size_of::<*mut c_void>() as u32;
        let status = unsafe {
            CMIOObjectGetPropertyData(
                stream,
                &address,
                0,
                std::ptr::null(),
                size,
                &mut size,
                &mut description as *mut *mut c_void as *mut c_void,
            )
        };
        if status != 0 || description.is_null() {
            return None;
        }
        Some(unsafe { CMFormatDescriptionGetMediaType(description) })
    }

    let Some(devices) = object_list(SYSTEM_OBJECT, DEVICES) else {
        return false;
    };
    devices.into_iter().any(|device| {
        let has_video_stream = object_list(device, STREAMS)
            .unwrap_or_default()
            .into_iter()
            .any(|stream| media_type(stream) == Some(VIDEO_MEDIA_TYPE));
        has_video_stream && running_somewhere(device)
    })
}

/// Linux：麦克风或摄像头任一被占用即视为会议中。
#[cfg(target_os = "linux")]
fn is_busy_mode() -> bool {
    microphone_in_use() || camera_in_use()
}

/// Linux：优先查询 PulseAudio/PipeWire 的录制流；不可用时回退到 ALSA 状态。
#[cfg(target_os = "linux")]
fn microphone_in_use() -> bool {
    if let Ok(output) = std::process::Command::new("pactl")
        .args(["list", "short", "source-outputs"])
        .output()
    {
        if output.status.success() {
            // pactl 可用时以录制流记录为准，避免 ALSA 被音频服务常驻占用导致误判。
            return String::from_utf8_lossy(&output.stdout)
                .lines()
                .any(|line| !line.trim().is_empty());
        }
    }

    let Ok(cards) = std::fs::read_dir("/proc/asound") else {
        return false;
    };
    for card in cards.flatten() {
        let Ok(pcms) = std::fs::read_dir(card.path()) else {
            continue;
        };
        for pcm in pcms.flatten() {
            let name = pcm.file_name();
            let name = name.to_string_lossy();
            // pcm0c 这类名称中末尾的 c 表示录音设备。
            if !name.starts_with("pcm") || !name.ends_with('c') {
                continue;
            }
            let Ok(substreams) = std::fs::read_dir(pcm.path()) else {
                continue;
            };
            for substream in substreams.flatten() {
                let Ok(status) = std::fs::read_to_string(substream.path().join("status")) else {
                    continue;
                };
                if status.lines().any(|line| line.trim() == "state: RUNNING") {
                    return true;
                }
            }
        }
    }
    false
}

/// Linux：任一进程持有 /dev/video* 即视为摄像头被占用。
#[cfg(target_os = "linux")]
fn camera_in_use() -> bool {
    let Ok(processes) = std::fs::read_dir("/proc") else {
        return false;
    };
    for process in processes.flatten() {
        if process
            .file_name()
            .to_string_lossy()
            .parse::<u32>()
            .is_err()
        {
            continue;
        }
        let Ok(fds) = std::fs::read_dir(process.path().join("fd")) else {
            continue;
        };
        for fd in fds.flatten() {
            if let Ok(target) = std::fs::read_link(fd.path()) {
                if target.to_string_lossy().starts_with("/dev/video") {
                    return true;
                }
            }
        }
    }
    false
}

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
fn is_busy_mode() -> bool {
    false
}

fn schedule_next(app: &AppHandle, config: &AppConfig, from: DateTime<Local>) {
    set_next(
        app,
        from + Duration::minutes(config.interval_minutes as i64),
    );
}

fn set_next(app: &AppHandle, next: DateTime<Local>) {
    let state = app.state::<AppState>();
    if let Ok(mut slot) = state.scheduler.next_at.lock() {
        *slot = Some(next);
    }
    emit_status(app);
}

fn take_lock_sender(app: &AppHandle) -> Option<tokio::sync::oneshot::Sender<LockOutcome>> {
    let state = app.state::<AppState>();
    let mut slot = state.scheduler.lock_tx.lock().ok()?;
    slot.take()
}

fn store_lock_sender(app: &AppHandle, sender: tokio::sync::oneshot::Sender<LockOutcome>) {
    let state = app.state::<AppState>();
    let mut slot = match state.scheduler.lock_tx.lock() {
        Ok(slot) => slot,
        Err(_) => return,
    };
    *slot = Some(sender);
}

fn save_stats(app: &AppHandle, stats: &Stats) {
    let lang = current_lang(app);
    match store::init(app) {
        Ok(paths) => {
            if let Err(error) = store::save_stats(&paths.stats, stats, lang) {
                eprintln!("[scheduler] 保存统计失败: {error}");
            }
        }
        Err(error) => eprintln!("[scheduler] 初始化存储失败: {error}"),
    }
}

fn lock_system() {
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("rundll32.exe")
            .args(["user32.dll,LockWorkStation"])
            .status();
    }

    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("pmset")
            .args(["displaysleepnow"])
            .status();
    }

    #[cfg(target_os = "linux")]
    {
        let _ = std::process::Command::new("gnome-screensaver-command")
            .arg("-l")
            .status();
    }
}
