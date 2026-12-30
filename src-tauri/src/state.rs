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

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64};
use std::sync::Mutex;

use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use tokio::sync::oneshot;

use crate::config::AppConfig;
use crate::stats::Stats;

/// 锁屏窗口的运行参数，锁屏页通过命令读取。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LockConfig {
    pub duration_secs: u64,
    pub force_lock: bool,
}

impl Default for LockConfig {
    fn default() -> Self {
        Self {
            duration_secs: 60,
            force_lock: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockOutcome {
    Completed,
    Snoozed(u32),
    /// 用户主动点击「跳过本次」，计入递增休息。
    SkipRequested,
    /// 被动取消：窗口销毁、系统锁屏、停止提醒等，不计入递增休息。
    Cancelled,
}

#[derive(Default)]
pub struct SchedulerState {
    pub running: AtomicBool,
    pub generation: AtomicU64,
    pub next_at: Mutex<Option<DateTime<Local>>>,
    pub lock_tx: Mutex<Option<oneshot::Sender<LockOutcome>>>,
    /// 智能免打扰累计顺延的秒数，真正触发一次提醒后清零。
    pub deferred_seconds: AtomicU64,
    /// 连续跳过的休息次数，用于递增休息。
    pub skip_streak: AtomicU32,
    /// 「暂停 N 分钟」窗口的结束时刻，窗口内重复点击不叠加顺延。
    pub pause_hold_until: Mutex<Option<DateTime<Local>>>,
    /// 是否由用户手动启动：手动启动不受工作时段自动停止约束。
    pub manual_override: AtomicBool,
}

#[derive(Default)]
pub struct AppState {
    pub config: Mutex<AppConfig>,
    pub stats: Mutex<Stats>,
    pub scheduler: SchedulerState,
    pub lock_config: Mutex<LockConfig>,
    /// 每次打开/关闭锁屏窗口递增，用于终止旧的置顶巡检线程。
    pub lock_generation: AtomicU64,
    /// 暂停提醒到指定时刻（「今天不再提醒」），到期后由监视循环恢复。
    pub paused_until: Mutex<Option<DateTime<Local>>>,
    pub quitting: AtomicBool,
}
