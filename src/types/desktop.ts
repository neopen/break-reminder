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

export type NotificationType = 'desktop' | 'lock'

/** 界面主题；锁屏页始终使用深色 */
export type ThemeMode = 'dark' | 'light' | 'system'

/** 界面语言设置；system 跟随操作系统 */
export type LanguageSetting = 'system' | 'zh-CN' | 'en-US'

export interface TimeRange {
  start: string
  end: string
}

export interface CustomBreak {
  name: string
  start: string
  end: string
}

export interface DoNotDisturb {
  enabled: boolean
  lunchBreak: TimeRange
  customBreaks: CustomBreak[]
}

/** 与 Rust 侧 AppConfig 一一对应 */
export interface AppConfig {
  startTime: string
  endTime: string
  intervalMinutes: number
  lockMinutes: number
  forceLock: boolean
  systemLock: boolean
  soundEnabled: boolean
  notificationType: NotificationType
  /** 开机或休眠唤醒后自动开启提醒 */
  autoStartReminders: boolean
  /** 提醒前多少秒先发一条预告，0 表示关闭 */
  preNoticeSeconds: number
  /** 检测到全屏播放或会议时自动顺延提醒 */
  smartDnd: boolean
  /** 允许提醒的星期，0 = 周一 … 6 = 周日 */
  activeDays: number[]
  /** 递增休息：连续跳过提醒时逐步延长下一次休息时长 */
  progressiveBreak: boolean
  /** 界面主题 */
  theme: ThemeMode
  /** 界面语言 */
  language: LanguageSetting
  /** 提示音音量 0–100 */
  soundVolume: number
  /** 提示音渐入时长（毫秒） */
  soundFadeMs: number
  doNotDisturb: DoNotDisturb
  [key: string]: unknown
}

/** 与 Rust 侧 StatsSummary 一一对应 */
export interface StatsSummary {
  todayCount: number
  continuousDays: number
  weeklyRate: number
  weeklyCount: number
  weeklyTarget: number
  dailyTarget: number
}

/** 单日打卡记录，用于今日统计图与打卡日历 */
export interface DailyRecord {
  date: string
  count: number
}

/** 与 Rust 侧 SchedulerStatus 一一对应 */
export interface SchedulerStatus {
  running: boolean
  nextAt: string | null
  nextAtIso: string | null
  lockOpen: boolean
  /** 是否处于「今天不再提醒」状态 */
  paused: boolean
  pausedUntil: string | null
}

/** 调度器触发提醒时广播的事件 */
export interface ReminderEvent {
  mode: NotificationType
  soundEnabled: boolean
}

/** 提醒前的预告事件 */
export interface PreNoticeEvent {
  seconds: number
}

/** 因全屏/会议而顺延提醒的事件 */
export interface ReminderPostponedEvent {
  minutes: number
}

/** 与 Rust 侧 Diagnostics 一一对应 */
export interface Diagnostics {
  version: string
  platform: string
  generatedAt: string
  /** 版本、系统、配置与调度状态的文本摘要 */
  summary: string
  /** 最近约 200 行日志 */
  logTail: string
}

/** 与 Rust 侧 RuntimeStatus 一一对应 */ export interface RuntimeStatus {
  blocking: boolean
  hookInstalled: boolean
  platformSupported: boolean
  platform: string
}

/** 与 Rust 侧 LockConfig 一一对应 */
export interface LockConfig {
  durationSecs: number
  forceLock: boolean
}

/** 锁屏窗口通过 Tauri event 回传的音频自动播放结果 */
export interface AudioAutoplayPayload {
  ok: boolean
  detail: string
  playedCount: number
}
