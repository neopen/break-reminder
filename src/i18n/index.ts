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

import { ref } from 'vue'

import type { LanguageSetting } from '@/types/desktop'

import { enUS } from './locales/en-US'
import { zhCN, type MessageKey } from './locales/zh-CN'

export type Locale = 'zh-CN' | 'en-US'
export type { MessageKey }

/** 缓存当前生效语言，锁屏窗口启动时可在读取配置前先使用上次的语言 */
export const LOCALE_STORAGE_KEY = 'breakly:locale'

const CATALOGS: Record<Locale, Record<MessageKey, string>> = {
  'zh-CN': zhCN,
  'en-US': enUS,
}

const PLACEHOLDER = /\{(\w+)\}/g

function isLocale(value: unknown): value is Locale {
  return value === 'zh-CN' || value === 'en-US'
}

function readCachedLocale(): Locale | null {
  try {
    const value = window.localStorage.getItem(LOCALE_STORAGE_KEY)
    return isLocale(value) ? value : null
  } catch {
    return null
  }
}

function persistLocale(value: Locale): void {
  try {
    window.localStorage.setItem(LOCALE_STORAGE_KEY, value)
  } catch {
    // 存储不可用时仅本次会话生效。
  }
}

/** 跟随系统语言：中文系统使用简体中文，其余使用英文 */
export function detectSystemLocale(): Locale {
  if (typeof navigator !== 'undefined') {
    const preferred = navigator.languages?.[0] || navigator.language || ''
    if (preferred) return /^zh(?:[-_]|$)/i.test(preferred) ? 'zh-CN' : 'en-US'
  }
  return 'zh-CN'
}

export const locale = ref<Locale>(readCachedLocale() ?? detectSystemLocale())

function applyDocumentLocale(value: Locale): void {
  if (typeof document !== 'undefined') {
    document.documentElement.lang = value
  }
}

applyDocumentLocale(locale.value)

export function resolveLocale(setting: LanguageSetting): Locale {
  if (setting === 'zh-CN' || setting === 'en-US') return setting
  return detectSystemLocale()
}

/** 应用设置中的语言选项，并缓存生效语言供锁屏窗口即时读取 */
export function applyLanguageSetting(setting: LanguageSetting): Locale {
  const next = resolveLocale(setting)
  locale.value = next
  applyDocumentLocale(next)
  persistLocale(next)
  return next
}

/** 翻译指定文案；未传插值参数时直接返回模板 */
export function t(key: MessageKey, params?: Record<string, string | number>): string {
  const template = CATALOGS[locale.value][key] ?? zhCN[key]
  if (!params) return template
  return template.replace(PLACEHOLDER, (match, name: string) =>
    Object.prototype.hasOwnProperty.call(params, name) ? String(params[name]) : match,
  )
}

export const WEEKDAY_KEYS_MON_FIRST: readonly MessageKey[] = [
  'common.weekday.mon',
  'common.weekday.tue',
  'common.weekday.wed',
  'common.weekday.thu',
  'common.weekday.fri',
  'common.weekday.sat',
  'common.weekday.sun',
]

export const WEEKDAY_KEYS_SUN_FIRST: readonly MessageKey[] = [
  'common.weekday.sun',
  'common.weekday.mon',
  'common.weekday.tue',
  'common.weekday.wed',
  'common.weekday.thu',
  'common.weekday.fri',
  'common.weekday.sat',
]

export function useI18n() {
  return {
    locale,
    t,
    resolveLocale,
    applyLanguageSetting,
    detectSystemLocale,
  }
}
