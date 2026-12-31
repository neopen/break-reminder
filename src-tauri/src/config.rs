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

use chrono::{DateTime, Datelike, Duration, Local, NaiveDate, NaiveDateTime, NaiveTime};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

pub const DEFAULT_INTERVAL_MINUTES: u32 = 40;
pub const MIN_INTERVAL_MINUTES: u32 = 10;
pub const MAX_INTERVAL_MINUTES: u32 = 300;
pub const DEFAULT_LOCK_MINUTES: u32 = 5;
pub const MIN_LOCK_MINUTES: u32 = 1;
pub const MAX_LOCK_MINUTES: u32 = 30;
pub const DEFAULT_PRE_NOTICE_SECONDS: u32 = 10;
pub const MAX_PRE_NOTICE_SECONDS: u32 = 60;
pub const MAX_SOUND_FADE_MS: u32 = 5000;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum NotificationType {
    Desktop,
    #[default]
    Lock,
}

/// 界面主题；浅色与跟随系统在锁屏页仍保持深色。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
    System,
}

/// 界面语言；System 跟随操作系统语言。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum LanguageSetting {
    #[default]
    #[serde(rename = "system")]
    System,
    #[serde(rename = "zh-CN")]
    ZhCn,
    #[serde(rename = "en-US")]
    EnUs,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct TimeRange {
    pub start: String,
    pub end: String,
}

impl Default for TimeRange {
    fn default() -> Self {
        Self {
            start: "12:00".to_string(),
            end: "14:00".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct CustomBreak {
    pub name: String,
    pub start: String,
    pub end: String,
}

impl Default for CustomBreak {
    fn default() -> Self {
        Self {
            name: "新时段".to_string(),
            start: "14:00".to_string(),
            end: "15:00".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct DoNotDisturb {
    pub enabled: bool,
    pub lunch_break: TimeRange,
    pub custom_breaks: Vec<CustomBreak>,
}

impl Default for DoNotDisturb {
    fn default() -> Self {
        Self {
            enabled: true,
            lunch_break: TimeRange::default(),
            custom_breaks: Vec::new(),
        }
    }
}

impl DoNotDisturb {
    pub fn normalize(&mut self) {
        self.lunch_break.start = normalize_hhmm(&self.lunch_break.start, "12:00");
        self.lunch_break.end = normalize_hhmm(&self.lunch_break.end, "14:00");

        if !valid_lunch_range(&self.lunch_break) {
            self.lunch_break = TimeRange::default();
        }

        self.custom_breaks.truncate(5);
        for item in &mut self.custom_breaks {
            item.start = normalize_hhmm(&item.start, "14:00");
            item.end = normalize_hhmm(&item.end, "15:00");
            if item.name.trim().is_empty() {
                item.name = "时段".to_string();
            }
        }
    }

    pub fn is_active(&self, at: NaiveTime) -> bool {
        if !self.enabled {
            return false;
        }
        if range_contains(&self.lunch_break.start, &self.lunch_break.end, at) {
            return true;
        }
        self.custom_breaks
            .iter()
            .any(|item| range_contains(&item.start, &item.end, at))
    }

    /// 当前所在免打扰时段中最晚的结束时间；未处于免打扰时返回 None。
    pub fn active_end_at(&self, at: NaiveTime) -> Option<NaiveTime> {
        if !self.enabled {
            return None;
        }

        let mut latest_minutes: Option<i64> = None;
        let mut latest_end = None;
        let mut check = |start: &str, end: &str| {
            if !range_contains(start, end, at) {
                return;
            }
            let Some(end_at) = parse_hhmm(end) else {
                return;
            };
            // 跨零点时段按“剩余分钟数”比较，取最晚结束的那个时段。
            let minutes = (end_at - at).num_minutes().rem_euclid(24 * 60);
            let minutes = if minutes == 0 { 24 * 60 } else { minutes };
            if latest_minutes.map_or(true, |best| minutes > best) {
                latest_minutes = Some(minutes);
                latest_end = Some(end_at);
            }
        };

        check(&self.lunch_break.start, &self.lunch_break.end);
        for item in &self.custom_breaks {
            check(&item.start, &item.end);
        }
        latest_end
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppConfig {
    pub start_time: String,
    pub end_time: String,
    pub interval_minutes: u32,
    pub lock_minutes: u32,
    pub force_lock: bool,
    pub system_lock: bool,
    pub sound_enabled: bool,
    pub notification_type: NotificationType,
    /// 开机或休眠唤醒后自动开启提醒
    pub auto_start_reminders: bool,
    /// 提醒前多少秒先发一条预告，0 表示关闭
    pub pre_notice_seconds: u32,
    /// 检测到全屏播放或会议时自动顺延提醒
    pub smart_dnd: bool,
    /// 允许提醒的星期，0 = 周一 … 6 = 周日
    pub active_days: Vec<u8>,
    /// 递增休息：连续跳过提醒时逐步延长下一次休息时长
    pub progressive_break: bool,
    /// 界面主题
    pub theme: ThemeMode,
    /// 界面语言
    pub language: LanguageSetting,
    /// 提示音音量 0–100
    pub sound_volume: u8,
    /// 提示音渐入时长（毫秒），0 表示不渐入
    pub sound_fade_ms: u32,
    pub do_not_disturb: DoNotDisturb,
    /// 保留旧版本或未来版本新增的未知字段，避免保存时丢失。
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            start_time: "08:00".to_string(),
            end_time: "18:00".to_string(),
            interval_minutes: DEFAULT_INTERVAL_MINUTES,
            lock_minutes: DEFAULT_LOCK_MINUTES,
            force_lock: true,
            system_lock: false,
            sound_enabled: true,
            notification_type: NotificationType::Lock,
            auto_start_reminders: true,
            pre_notice_seconds: DEFAULT_PRE_NOTICE_SECONDS,
            smart_dnd: true,
            active_days: (0..5).collect(),
            progressive_break: true,
            theme: ThemeMode::System,
            language: LanguageSetting::System,
            sound_volume: 70,
            sound_fade_ms: 2000,
            do_not_disturb: DoNotDisturb::default(),
            extra: Map::new(),
        }
    }
}

impl AppConfig {
    pub fn normalize(mut self) -> Self {
        self.start_time = normalize_hhmm(&self.start_time, "08:00");
        self.end_time = normalize_hhmm(&self.end_time, "18:00");
        self.interval_minutes = normalize_interval(self.interval_minutes);
        self.lock_minutes = self.lock_minutes.clamp(MIN_LOCK_MINUTES, MAX_LOCK_MINUTES);
        self.pre_notice_seconds = self.pre_notice_seconds.min(MAX_PRE_NOTICE_SECONDS);
        self.sound_volume = self.sound_volume.min(100);
        self.sound_fade_ms = self.sound_fade_ms.min(MAX_SOUND_FADE_MS);
        self.do_not_disturb.normalize();

        // 星期过滤去重排序；全部取消时回退为每天提醒，避免永远不触发。
        self.active_days.retain(|day| *day < 7);
        self.active_days.sort_unstable();
        self.active_days.dedup();
        if self.active_days.is_empty() {
            self.active_days = (0..7).collect();
        }

        self
    }

    pub fn work_windows(&self, around: NaiveDateTime) -> Vec<WorkWindow> {
        let start_time = parse_hhmm(&self.start_time).unwrap_or_else(default_start_time);
        let end_time = parse_hhmm(&self.end_time).unwrap_or_else(default_end_time);
        let today = around.date();

        [today.pred_opt(), Some(today), today.succ_opt()]
            .into_iter()
            .flatten()
            .map(|date| {
                let start = date.and_time(start_time);
                let mut end = date.and_time(end_time);
                if end <= start {
                    end += Duration::days(1);
                }
                WorkWindow { start, end }
            })
            .collect()
    }

    pub fn is_within_work_window(&self, now: DateTime<Local>) -> bool {
        let current = now.naive_local();
        self.work_windows(current)
            .iter()
            // 跨天时段以开始时段的星期为准，例如周五 22:00–02:00 仍属于周五。
            .filter(|window| self.is_active_day(window.start.date()))
            .any(|window| current >= window.start && current <= window.end)
    }

    /// 指定日期是否在允许提醒的星期内。
    pub fn is_active_day(&self, date: NaiveDate) -> bool {
        self.active_days
            .contains(&(date.weekday().num_days_from_monday() as u8))
    }
}

#[derive(Debug, Clone)]
pub struct WorkWindow {
    pub start: NaiveDateTime,
    pub end: NaiveDateTime,
}

pub fn parse_hhmm(value: &str) -> Option<NaiveTime> {
    let trimmed = value.trim();
    NaiveTime::parse_from_str(trimmed, "%H:%M")
        .or_else(|_| NaiveTime::parse_from_str(trimmed, "%H:%M:%S"))
        .ok()
}

pub fn normalize_hhmm(value: &str, fallback: &str) -> String {
    parse_hhmm(value)
        .map(|time| time.format("%H:%M").to_string())
        .unwrap_or_else(|| fallback.to_string())
}

fn normalize_interval(value: u32) -> u32 {
    let clamped = value.clamp(MIN_INTERVAL_MINUTES, MAX_INTERVAL_MINUTES);
    let rounded = ((clamped as f64 / 5.0).round() as u32) * 5;
    rounded.clamp(MIN_INTERVAL_MINUTES, MAX_INTERVAL_MINUTES)
}

fn valid_lunch_range(range: &TimeRange) -> bool {
    let Some(start) = parse_hhmm(&range.start) else {
        return false;
    };
    let Some(end) = parse_hhmm(&range.end) else {
        return false;
    };
    if end <= start {
        return false;
    }
    let minutes = end.signed_duration_since(start).num_minutes();
    (10..=300).contains(&minutes)
}

fn range_contains(start: &str, end: &str, at: NaiveTime) -> bool {
    let Some(start) = parse_hhmm(start) else {
        return false;
    };
    let Some(end) = parse_hhmm(end) else {
        return false;
    };

    if start <= end {
        at >= start && at <= end
    } else {
        // 跨天时段，例如 22:00–02:00
        at >= start || at <= end
    }
}

fn default_start_time() -> NaiveTime {
    NaiveTime::from_hms_opt(8, 0, 0).expect("valid default start time")
}

fn default_end_time() -> NaiveTime {
    NaiveTime::from_hms_opt(18, 0, 0).expect("valid default end time")
}
