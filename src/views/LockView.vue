<script setup lang="ts">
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

import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { getCurrentWindow } from '@tauri-apps/api/window'

import alertAudioUrl from '../../assets/audio/alert.wav'

import LockBackdrop from '@/components/product/LockBackdrop.vue'
import LockBubbles from '@/components/product/LockBubbles.vue'
import ConfirmDialog from '@/components/ui/ConfirmDialog.vue'
import { useConfirm } from '@/composables/useConfirm'
import { useI18n } from '@/i18n'
import {
  closeLockWindow,
  completeLock,
  getConfig,
  getLockConfig,
  isDesktopRuntime,
  skipReminder,
  snoozeReminder,
} from '@/services/desktop'
import type { LockConfig } from '@/types/desktop'

const lockConfig = ref<LockConfig>({ durationSecs: 60, forceLock: false })
const soundEnabled = ref(true)
const remaining = ref(60)
const total = ref(60)
const finished = ref(false)
// 多显示器时只有主屏窗口（label = lock）负责交互与播放声音。
const isPrimary = ref(isPrimaryLockWindow())

const { confirm } = useConfirm()
const { t, applyLanguageSetting } = useI18n()

const LOCK_DEADLINE_KEY = 'breakly:lock-deadline'
const LOCK_TOTAL_KEY = 'breakly:lock-total'

// 音量与渐入时长由设置页控制，默认值与历史行为保持一致。
const targetVolume = ref(0.7)
const fadeMs = ref(2000)

let tickTimer: number | undefined
let toneTimer: number | undefined
let deadlineTimer: number | undefined
let fadeTimer: number | undefined
let audio: HTMLAudioElement | null = null

const circumference = 2 * Math.PI * 120
const elapsedRatio = computed(() =>
  total.value > 0 ? (total.value - remaining.value) / total.value : 0,
)
const dashOffset = computed(() => circumference * (1 - elapsedRatio.value))
const timeText = computed(() => {
  const minutes = Math.floor(remaining.value / 60)
  const seconds = remaining.value % 60
  return `${pad(minutes)}:${pad(seconds)}`
})
const primaryLabel = computed(() =>
  lockConfig.value.forceLock
    ? t('lock.primaryForced', { seconds: remaining.value })
    : t('lock.primaryMoving', { seconds: remaining.value }),
)

function pad(value: number): string {
  return String(value).padStart(2, '0')
}

/** 主屏窗口的标签固定为 lock，其余副屏为 lock-*。 */
function isPrimaryLockWindow(): boolean {
  if (!isDesktopRuntime()) return true
  try {
    return getCurrentWindow().label === 'lock'
  } catch {
    return true
  }
}

function stopTimers(): void {
  if (tickTimer) window.clearInterval(tickTimer)
  if (toneTimer) window.clearInterval(toneTimer)
  if (deadlineTimer) window.clearTimeout(deadlineTimer)
  if (fadeTimer) window.clearInterval(fadeTimer)
  tickTimer = undefined
  toneTimer = undefined
  deadlineTimer = undefined
  fadeTimer = undefined
}

/** 通过 sessionStorage 记录倒计时截止时刻，页面意外重载后可以接着走。 */
function persistDeadline(secs: number): void {
  try {
    window.sessionStorage.setItem(LOCK_DEADLINE_KEY, String(Date.now() + secs * 1000))
    window.sessionStorage.setItem(LOCK_TOTAL_KEY, String(secs))
  } catch {
    // 存储不可用时退化为仅内存计时。
  }
}

function restoreCountdown(): boolean {
  try {
    const deadline = Number(window.sessionStorage.getItem(LOCK_DEADLINE_KEY))
    const storedTotal = Number(window.sessionStorage.getItem(LOCK_TOTAL_KEY))
    if (!Number.isFinite(deadline) || deadline <= Date.now()) return false

    const left = Math.ceil((deadline - Date.now()) / 1000)
    if (left <= 0) return false
    if (Number.isFinite(storedTotal) && storedTotal > 0) total.value = storedTotal
    remaining.value = Math.min(left, total.value)
    return true
  } catch {
    return false
  }
}

function clearDeadline(): void {
  try {
    window.sessionStorage.removeItem(LOCK_DEADLINE_KEY)
    window.sessionStorage.removeItem(LOCK_TOTAL_KEY)
  } catch {
    // 忽略存储异常。
  }
}

/** 锁屏期间禁用右键菜单与刷新快捷键，避免页面重载导致倒计时被重置。 */
function blockContextMenu(event: MouseEvent): void {
  event.preventDefault()
}

function blockRefreshShortcut(event: KeyboardEvent): void {
  const key = event.key.toLowerCase()
  const withModifier = event.ctrlKey || event.metaKey
  if (key === 'f5' || (withModifier && key === 'r')) {
    event.preventDefault()
    event.stopPropagation()
  }
}

async function playTone(): Promise<void> {
  if (!audio) return
  try {
    audio.currentTime = 0
    await audio.play()
  } catch {
    // 自动播放被系统策略拦截时静默处理，不影响倒计时。
  }
}

/** 提示音按设置的音量与渐入时长由轻到响，避免突然大声吓到人。 */
function startToneLoop(): void {
  audio = new Audio(alertAudioUrl)
  audio.preload = 'auto'

  const duration = Math.max(0, fadeMs.value)
  if (duration === 0) {
    audio.volume = targetVolume.value
  } else {
    audio.volume = 0
    const startedAt = Date.now()
    fadeTimer = window.setInterval(() => {
      if (!audio) return
      const progress = Math.min(1, (Date.now() - startedAt) / duration)
      audio.volume = targetVolume.value * progress
      if (progress >= 1 && fadeTimer) {
        window.clearInterval(fadeTimer)
        fadeTimer = undefined
      }
    }, 50)
  }

  void playTone()
  toneTimer = window.setInterval(() => {
    void playTone()
  }, 3000)
}

async function complete(): Promise<void> {
  if (finished.value) return
  finished.value = true
  stopTimers()
  clearDeadline()
  audio?.pause()

  // 副屏只负责展示，由主屏统一结束本次休息。
  if (!isPrimary.value) return

  try {
    await completeLock()
  } catch {
    await closeLockWindow().catch(() => undefined)
  }
}

async function earlyEnd(): Promise<void> {
  if (!isPrimary.value || lockConfig.value.forceLock) return

  const confirmed = await confirm({
    title: t('lock.confirmEarlyTitle'),
    message: t('lock.confirmEarlyMessage'),
    confirmText: t('lock.confirmEarlyConfirm'),
    cancelText: t('lock.confirmEarlyCancel'),
    tone: 'warn',
  })
  if (!confirmed) return

  finished.value = true
  stopTimers()
  clearDeadline()
  audio?.pause()
  await closeLockWindow().catch(() => undefined)
}

async function snooze(): Promise<void> {
  if (!isPrimary.value || lockConfig.value.forceLock) return

  finished.value = true
  stopTimers()
  clearDeadline()
  audio?.pause()

  try {
    await snoozeReminder(5)
  } catch {
    await closeLockWindow().catch(() => undefined)
  }
}

async function skip(): Promise<void> {
  if (!isPrimary.value || lockConfig.value.forceLock) return

  const confirmed = await confirm({
    title: t('lock.confirmSkipTitle'),
    message: t('lock.confirmSkipMessage'),
    confirmText: t('lock.confirmSkipConfirm'),
    cancelText: t('lock.confirmSkipCancel'),
    tone: 'warn',
  })
  if (!confirmed) return

  finished.value = true
  stopTimers()
  clearDeadline()
  audio?.pause()

  try {
    await skipReminder()
  } catch {
    await closeLockWindow().catch(() => undefined)
  }
}

onMounted(async () => {
  window.addEventListener('contextmenu', blockContextMenu)
  window.addEventListener('keydown', blockRefreshShortcut, true)

  if (isDesktopRuntime()) {
    try {
      lockConfig.value = await getLockConfig()
    } catch (cause) {
      console.warn('[lock] 读取锁屏配置失败', cause)
    }
    try {
      const config = await getConfig()
      applyLanguageSetting(config.language)
      soundEnabled.value = config.soundEnabled
      targetVolume.value = Math.min(1, Math.max(0, config.soundVolume / 100))
      fadeMs.value = config.soundFadeMs
    } catch (cause) {
      console.warn('[lock] 读取提醒设置失败', cause)
    }
  }

  total.value = Math.max(1, lockConfig.value.durationSecs)
  if (!restoreCountdown()) {
    remaining.value = total.value
    persistDeadline(total.value)
  }

  // 只有主屏播放声音，避免多显示器时声音叠加。
  if (soundEnabled.value && isPrimary.value) {
    startToneLoop()
  }

  tickTimer = window.setInterval(() => {
    remaining.value = Math.max(0, remaining.value - 1)
    if (remaining.value === 0) {
      void complete()
    }
  }, 1000)

  deadlineTimer = window.setTimeout(() => {
    void complete()
  }, remaining.value * 1000)
})

onBeforeUnmount(() => {
  window.removeEventListener('contextmenu', blockContextMenu)
  window.removeEventListener('keydown', blockRefreshShortcut, true)
  stopTimers()
  audio?.pause()
  audio = null
})
</script>

<template>
  <div class="lock-screen">
    <LockBackdrop />
    <div class="lock-glow lock-glow--one" />
    <div class="lock-glow lock-glow--two" />
    <LockBubbles />

    <section class="lock-card">
      <div class="lock-emoji" aria-hidden="true">🧘</div>
      <p class="lock-eyebrow">
        {{ lockConfig.forceLock ? t('lock.forcedEyebrow') : t('lock.normalEyebrow') }}
      </p>
      <h1 class="lock-title">{{ t('lock.title') }}</h1>
      <p class="lock-subtitle">{{ t('lock.subtitleLine1') }}<br />{{ t('lock.subtitleLine2') }}</p>

      <div class="ring">
        <svg class="ring__svg" viewBox="0 0 280 280" role="img" :aria-label="t('lock.ringAria')">
          <circle class="ring__track" cx="140" cy="140" r="120" />
          <circle
            class="ring__progress"
            cx="140"
            cy="140"
            r="120"
            :stroke-dasharray="circumference"
            :stroke-dashoffset="dashOffset"
          />
        </svg>
        <div class="ring__center">
          <span class="ring__time">{{ timeText }}</span>
          <span class="ring__label">{{ t('lock.countdown') }}</span>
        </div>
      </div>

      <template v-if="isPrimary">
        <button
          type="button"
          class="lock-primary"
          :class="{ 'lock-primary--disabled': lockConfig.forceLock }"
          :disabled="lockConfig.forceLock"
          @click="earlyEnd"
        >
          {{ primaryLabel }}
        </button>

        <div v-if="!lockConfig.forceLock" class="lock-secondary">
          <button type="button" @click="snooze">{{ t('lock.snooze') }}</button>
          <button type="button" @click="skip">{{ t('lock.skip') }}</button>
        </div>
      </template>

      <div class="lock-suggestions">
        <span><i aria-hidden="true">🚶</i>{{ t('lock.suggestWalk') }}</span>
        <span><i aria-hidden="true">💧</i>{{ t('lock.suggestWater') }}</span>
        <span><i aria-hidden="true">👀</i>{{ t('lock.suggestDistance') }}</span>
      </div>

      <p class="lock-hint">
        {{
          !isPrimary
            ? t('lock.hintSecondary')
            : lockConfig.forceLock
              ? t('lock.hintForced')
              : t('lock.hintNormal')
        }}
      </p>
    </section>

    <ConfirmDialog />
  </div>
</template>
