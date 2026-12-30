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

import { invoke } from '@tauri-apps/api/core'

import type {
  AppConfig,
  DailyRecord,
  Diagnostics,
  LockConfig,
  RuntimeStatus,
  SchedulerStatus,
  StatsSummary,
} from '@/types/desktop'

/** 是否运行在 Tauri 容器内（浏览器预览时为 false） */
export function isDesktopRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
}

export function getRuntimeStatus(): Promise<RuntimeStatus> {
  return invoke<RuntimeStatus>('get_runtime_status')
}

export function getConfig(): Promise<AppConfig> {
  return invoke<AppConfig>('get_config')
}

export function saveConfig(config: AppConfig): Promise<AppConfig> {
  return invoke<AppConfig>('save_config', { config })
}

export function getStats(): Promise<StatsSummary> {
  return invoke<StatsSummary>('get_stats')
}

/** 最近两年的每日打卡记录 */
export function getDailyRecords(): Promise<DailyRecord[]> {
  return invoke<DailyRecord[]>('get_daily_records')
}

export function resetTodayStats(): Promise<StatsSummary> {
  return invoke<StatsSummary>('reset_today_stats')
}

export function getSchedulerStatus(): Promise<SchedulerStatus> {
  return invoke<SchedulerStatus>('get_scheduler_status')
}

/** 版本、系统、配置摘要与日志尾部，用于一键复制诊断信息 */
export function getDiagnostics(): Promise<Diagnostics> {
  return invoke<Diagnostics>('get_diagnostics')
}

export function startReminders(): Promise<void> {
  return invoke<void>('start_reminders')
}

export function stopReminders(): Promise<void> {
  return invoke<void>('stop_reminders')
}

export function snoozeReminder(minutes: number): Promise<void> {
  return invoke<void>('snooze_reminder', { minutes })
}

export function skipReminder(): Promise<void> {
  return invoke<void>('skip_reminder')
}

/** 今天不再提醒，直到次日零点 */
export function pauseTodayReminder(): Promise<void> {
  return invoke<void>('pause_today_reminder')
}

export function completeLock(): Promise<void> {
  return invoke<void>('complete_lock')
}

export function getLockConfig(): Promise<LockConfig> {
  return invoke<LockConfig>('get_lock_config')
}

export function setKeyboardBlocking(enabled: boolean): Promise<void> {
  return invoke<void>('set_keyboard_blocking', { enabled })
}

export function openLockWindow(durationSecs: number, forceLock = false): Promise<void> {
  return invoke<void>('open_lock_window', { durationSecs, forceLock })
}

export function closeLockWindow(): Promise<void> {
  return invoke<void>('close_lock_window')
}

export function openMainWindow(): Promise<void> {
  return invoke<void>('open_main_window')
}

export function getAutostartEnabled(): Promise<boolean> {
  return invoke<boolean>('get_autostart_enabled')
}

export function setAutostartEnabled(enabled: boolean): Promise<boolean> {
  return invoke<boolean>('set_autostart_enabled', { enabled })
}

export function quitApp(): Promise<void> {
  return invoke<void>('quit_app')
}
