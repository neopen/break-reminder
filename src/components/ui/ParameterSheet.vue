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

import { computed, nextTick, onBeforeUnmount, ref, watch } from 'vue'
import { storeToRefs } from 'pinia'

import AppButton from '@/components/AppButton.vue'
import DndEditor from '@/components/product/DndEditor.vue'
import DiagnosticsDialog from '@/components/product/DiagnosticsDialog.vue'
import FeedbackDialog from '@/components/ui/FeedbackDialog.vue'
import ToggleSwitch from '@/components/ui/ToggleSwitch.vue'
import { useConfirm } from '@/composables/useConfirm'
import { useI18n, WEEKDAY_KEYS_MON_FIRST, type MessageKey } from '@/i18n'
import { useAppStore } from '@/stores/app'
import type {
  AppConfig,
  DoNotDisturb,
  LanguageSetting,
  NotificationType,
  ThemeMode,
} from '@/types/desktop'
import type { ParameterKind } from '@/types/ui'

const props = defineProps<{ kind: ParameterKind | null }>()
const emit = defineEmits<{ (event: 'close'): void }>()

const store = useAppStore()
const { config, stats, autoLaunch, saving, saved } = storeToRefs(store)
const { confirm } = useConfirm()
const { t } = useI18n()

const feedbackOpen = ref(false)
const diagnosticsOpen = ref(false)

const META: Record<ParameterKind, { icon: string; titleKey: MessageKey; subtitleKey: MessageKey }> =
  {
    interval: {
      icon: '⏱',
      titleKey: 'sheet.meta.interval.title',
      subtitleKey: 'sheet.meta.interval.subtitle',
    },
    duration: {
      icon: '🧘',
      titleKey: 'sheet.meta.duration.title',
      subtitleKey: 'sheet.meta.duration.subtitle',
    },
    schedule: {
      icon: '🗓',
      titleKey: 'sheet.meta.schedule.title',
      subtitleKey: 'sheet.meta.schedule.subtitle',
    },
    mode: {
      icon: '🔔',
      titleKey: 'sheet.meta.mode.title',
      subtitleKey: 'sheet.meta.mode.subtitle',
    },
    sound: {
      icon: '🔊',
      titleKey: 'sheet.meta.sound.title',
      subtitleKey: 'sheet.meta.sound.subtitle',
    },
    dnd: { icon: '🌙', titleKey: 'sheet.meta.dnd.title', subtitleKey: 'sheet.meta.dnd.subtitle' },
    system: {
      icon: '⚙',
      titleKey: 'sheet.meta.system.title',
      subtitleKey: 'sheet.meta.system.subtitle',
    },
  }

const meta = computed(() => {
  const item = META[props.kind ?? 'interval']
  return { icon: item.icon, title: t(item.titleKey), subtitle: t(item.subtitleKey) }
})

const panelRef = ref<HTMLElement | null>(null)
const draftInterval = ref(config.value.intervalMinutes)
const draftVolume = ref(config.value.soundVolume)
const draftFade = ref(config.value.soundFadeMs)

const THEMES = computed<{ value: ThemeMode; label: string }[]>(() => [
  { value: 'dark', label: t('sheet.system.themeDark') },
  { value: 'light', label: t('sheet.system.themeLight') },
  { value: 'system', label: t('sheet.system.themeSystem') },
])

const LANGUAGE_OPTIONS = computed<{ value: LanguageSetting; label: string }[]>(() => [
  { value: 'system', label: t('sheet.language.system') },
  { value: 'zh-CN', label: '简体中文' },
  { value: 'en-US', label: 'English' },
])

const intervalFill = computed(() => `${((draftInterval.value - 10) / (300 - 10)) * 100}%`)

const INTERVAL_PRESETS = [20, 30, 40, 60, 90]
const DURATION_PRESETS = [1, 3, 5, 10, 15]
const PRE_NOTICE_PRESETS = computed(() => [
  { label: t('sheet.mode.preNoticeOff'), value: 0 },
  { label: t('sheet.mode.preNoticeSeconds', { seconds: 5 }), value: 5 },
  { label: t('sheet.mode.preNoticeSeconds', { seconds: 10 }), value: 10 },
  { label: t('sheet.mode.preNoticeSeconds', { seconds: 15 }), value: 15 },
  { label: t('sheet.mode.preNoticeSeconds', { seconds: 30 }), value: 30 },
])
const SCHEDULE_PRESETS = [
  { label: '08:00–18:00', start: '08:00', end: '18:00' },
  { label: '09:00–18:00', start: '09:00', end: '18:00' },
  { label: '09:00–21:00', start: '09:00', end: '21:00' },
]
/** 0 = 周一 … 6 = 周日，与 Rust 侧 activeDays 一致 */
const WEEKDAYS = computed(() =>
  WEEKDAY_KEYS_MON_FIRST.map((key, value) => ({ value, label: t(key) })),
)

watch(
  () => config.value.intervalMinutes,
  (value) => {
    draftInterval.value = value
  },
)

watch(
  () => config.value.soundVolume,
  (value) => {
    draftVolume.value = value
  },
)

watch(
  () => config.value.soundFadeMs,
  (value) => {
    draftFade.value = value
  },
)

const fadeLabel = computed(() =>
  draftFade.value === 0
    ? t('sheet.sound.fadeNone')
    : t('sheet.sound.fadeSeconds', { seconds: (draftFade.value / 1000).toFixed(1) }),
)

watch(
  () => props.kind,
  async (kind) => {
    if (!kind) {
      window.removeEventListener('keydown', onKeydown)
      return
    }

    draftInterval.value = config.value.intervalMinutes
    window.addEventListener('keydown', onKeydown)
    await nextTick()
    panelRef.value?.focus()
  },
)

onBeforeUnmount(() => window.removeEventListener('keydown', onKeydown))

function close(): void {
  emit('close')
}

function onKeydown(event: KeyboardEvent): void {
  if (event.key === 'Escape') close()
}

function onIntervalInput(event: Event): void {
  draftInterval.value = Number((event.target as HTMLInputElement).value)
}

function commitInterval(): void {
  const value = Math.min(300, Math.max(10, Math.round(draftInterval.value / 5) * 5))
  draftInterval.value = value
  if (value !== config.value.intervalMinutes) {
    void store.patchConfig({ intervalMinutes: value })
  }
}

function setIntervalPreset(value: number): void {
  draftInterval.value = value
  commitInterval()
}

function bumpLock(delta: number): void {
  const value = Math.min(30, Math.max(1, config.value.lockMinutes + delta))
  if (value !== config.value.lockMinutes) {
    void store.patchConfig({ lockMinutes: value })
  }
}

function onTime(field: 'startTime' | 'endTime', event: Event): void {
  const value = (event.target as HTMLInputElement).value
  if (!value) return
  void store.patchConfig({ [field]: value } as Partial<AppConfig>)
}

function applySchedule(start: string, end: string): void {
  void store.patchConfig({ startTime: start, endTime: end })
}

function toggleDay(day: number): void {
  const current = config.value.activeDays
  const next = current.includes(day)
    ? current.filter((item) => item !== day)
    : [...current, day].sort((a, b) => a - b)
  // 至少保留一天，避免所有星期都被关闭。
  if (next.length === 0) return
  void store.patchConfig({ activeDays: next })
}

function onToggle(
  field:
    | 'soundEnabled'
    | 'forceLock'
    | 'systemLock'
    | 'autoStartReminders'
    | 'smartDnd'
    | 'progressiveBreak',
  value: boolean,
): void {
  void store.patchConfig({ [field]: value } as Partial<AppConfig>)
}

function setPreNotice(value: number): void {
  if (value === config.value.preNoticeSeconds) return
  void store.patchConfig({ preNoticeSeconds: value })
}

function onVolumeInput(event: Event): void {
  draftVolume.value = Number((event.target as HTMLInputElement).value)
}

function commitVolume(): void {
  const value = Math.min(100, Math.max(0, Math.round(draftVolume.value / 5) * 5))
  draftVolume.value = value
  if (value !== config.value.soundVolume) {
    void store.patchConfig({ soundVolume: value })
  }
}

function onFadeInput(event: Event): void {
  draftFade.value = Number((event.target as HTMLInputElement).value)
}

function commitFade(): void {
  const value = Math.min(5000, Math.max(0, Math.round(draftFade.value / 500) * 500))
  draftFade.value = value
  if (value !== config.value.soundFadeMs) {
    void store.patchConfig({ soundFadeMs: value })
  }
}

function setTheme(value: ThemeMode): void {
  if (value === config.value.theme) return
  void store.patchConfig({ theme: value })
}

function setLanguage(value: LanguageSetting): void {
  if (value === config.value.language) return
  void store.patchConfig({ language: value })
}

function setMode(value: NotificationType): void {
  if (value === config.value.notificationType) return
  void store.patchConfig({ notificationType: value })
}

function onDnd(value: DoNotDisturb): void {
  void store.patchConfig({ doNotDisturb: value })
}

async function resetToday(): Promise<void> {
  const confirmed = await confirm({
    title: t('sheet.system.resetConfirmTitle'),
    message: t('sheet.system.resetConfirmMessage'),
    confirmText: t('sheet.system.resetConfirm'),
    cancelText: t('common.cancel'),
    tone: 'warn',
  })

  if (confirmed) {
    await store.resetToday()
  }
}
</script>

<template>
  <Teleport to="body">
    <Transition name="sheet">
      <div v-if="kind" class="sheet-backdrop" @click.self="close">
        <div
          ref="panelRef"
          class="sheet"
          role="dialog"
          aria-modal="true"
          aria-labelledby="parameter-title"
          tabindex="-1"
        >
          <header class="sheet__head">
            <span class="sheet__icon" aria-hidden="true">{{ meta.icon }}</span>
            <div class="sheet__heading">
              <h2 id="parameter-title" class="sheet__title">{{ meta.title }}</h2>
              <p class="sheet__subtitle">{{ meta.subtitle }}</p>
            </div>
            <span v-if="saving" class="sheet__state">{{ t('sheet.saving') }}</span>
            <span v-else-if="saved" class="sheet__state sheet__state--ok">{{
              t('sheet.saved')
            }}</span>
            <button
              type="button"
              class="sheet__close"
              :aria-label="t('common.close')"
              @click="close"
            >
              ✕
            </button>
          </header>

          <div class="sheet__body">
            <!-- 提醒间隔 -->
            <template v-if="kind === 'interval'">
              <div class="display">
                <strong>{{ draftInterval }}</strong>
                <span>{{ t('common.minutes') }}</span>
              </div>

              <input
                class="slider"
                type="range"
                min="10"
                max="300"
                step="5"
                :value="draftInterval"
                :style="{ '--fill': intervalFill }"
                :aria-label="t('sheet.interval.aria')"
                @input="onIntervalInput"
                @change="commitInterval"
              />

              <div class="preset-row">
                <button
                  v-for="preset in INTERVAL_PRESETS"
                  :key="preset"
                  type="button"
                  class="preset"
                  :class="{ 'preset--active': draftInterval === preset }"
                  @click="setIntervalPreset(preset)"
                >
                  {{ preset }}
                </button>
              </div>

              <p class="hint">{{ t('sheet.interval.hint') }}</p>
            </template>

            <!-- 休息时长 -->
            <template v-else-if="kind === 'duration'">
              <div class="stepper">
                <button
                  type="button"
                  :aria-label="t('sheet.duration.decrease')"
                  @click="bumpLock(-1)"
                >
                  −
                </button>
                <div class="display display--compact">
                  <strong>{{ config.lockMinutes }}</strong>
                  <span>{{ t('common.minutes') }}</span>
                </div>
                <button
                  type="button"
                  :aria-label="t('sheet.duration.increase')"
                  @click="bumpLock(1)"
                >
                  +
                </button>
              </div>

              <div class="preset-row">
                <button
                  v-for="preset in DURATION_PRESETS"
                  :key="preset"
                  type="button"
                  class="preset"
                  :class="{ 'preset--active': config.lockMinutes === preset }"
                  @click="bumpLock(preset - config.lockMinutes)"
                >
                  {{ preset }}
                </button>
              </div>

              <ToggleSwitch
                :model-value="config.forceLock"
                :label="t('sheet.duration.forceLock')"
                :description="t('sheet.duration.forceLockDesc')"
                @update:model-value="onToggle('forceLock', $event)"
              />

              <ToggleSwitch
                :model-value="config.progressiveBreak"
                :label="t('sheet.duration.progressive')"
                :description="t('sheet.duration.progressiveDesc')"
                @update:model-value="onToggle('progressiveBreak', $event)"
              />

              <p v-if="config.notificationType !== 'lock'" class="hint hint--warn">
                {{ t('sheet.duration.desktopWarn') }}
              </p>
            </template>

            <!-- 工作时段 -->
            <template v-else-if="kind === 'schedule'">
              <div class="time-row">
                <label class="time-field">
                  <span>{{ t('sheet.schedule.start') }}</span>
                  <input
                    type="time"
                    :value="config.startTime"
                    @change="onTime('startTime', $event)"
                  />
                </label>
                <span class="time-dash" aria-hidden="true">—</span>
                <label class="time-field">
                  <span>{{ t('sheet.schedule.end') }}</span>
                  <input type="time" :value="config.endTime" @change="onTime('endTime', $event)" />
                </label>
              </div>

              <div class="preset-row">
                <button
                  v-for="range in SCHEDULE_PRESETS"
                  :key="range.label"
                  type="button"
                  class="preset preset--wide"
                  :class="{
                    'preset--active':
                      config.startTime === range.start && config.endTime === range.end,
                  }"
                  @click="applySchedule(range.start, range.end)"
                >
                  {{ range.label }}
                </button>
              </div>

              <p class="hint">{{ t('sheet.schedule.hintCrossDay') }}</p>

              <p class="field-label">{{ t('sheet.schedule.activeDays') }}</p>
              <div class="weekday-row">
                <button
                  v-for="day in WEEKDAYS"
                  :key="day.value"
                  type="button"
                  class="weekday"
                  :class="{ 'weekday--active': config.activeDays.includes(day.value) }"
                  :aria-pressed="config.activeDays.includes(day.value)"
                  @click="toggleDay(day.value)"
                >
                  {{ day.label }}
                </button>
              </div>
              <p class="hint">{{ t('sheet.schedule.hintDays') }}</p>
              <p class="hint">{{ t('sheet.schedule.hintManual') }}</p>
            </template>

            <!-- 提醒方式 -->
            <template v-else-if="kind === 'mode'">
              <div class="mode-grid">
                <button
                  type="button"
                  class="mode-card"
                  :class="{ 'mode-card--active': config.notificationType === 'desktop' }"
                  @click="setMode('desktop')"
                >
                  <span class="mode-card__icon" aria-hidden="true">🔔</span>
                  <strong>{{ t('sheet.mode.desktopTitle') }}</strong>
                  <span>{{ t('sheet.mode.desktopDesc') }}</span>
                  <span
                    v-if="config.notificationType === 'desktop'"
                    class="mode-card__check"
                    aria-hidden="true"
                  >
                    ✓
                  </span>
                </button>

                <button
                  type="button"
                  class="mode-card"
                  :class="{ 'mode-card--active': config.notificationType === 'lock' }"
                  @click="setMode('lock')"
                >
                  <span class="mode-card__icon" aria-hidden="true">🔒</span>
                  <strong>{{ t('sheet.mode.lockTitle') }}</strong>
                  <span>{{ t('sheet.mode.lockDesc') }}</span>
                  <span
                    v-if="config.notificationType === 'lock'"
                    class="mode-card__check"
                    aria-hidden="true"
                  >
                    ✓
                  </span>
                </button>
              </div>

              <p class="hint">
                {{
                  config.notificationType === 'desktop'
                    ? t('sheet.mode.hintDesktop')
                    : t('sheet.mode.hintLock')
                }}
              </p>

              <p class="field-label">{{ t('sheet.mode.preNotice') }}</p>
              <div class="preset-row">
                <button
                  v-for="preset in PRE_NOTICE_PRESETS"
                  :key="preset.value"
                  type="button"
                  class="preset"
                  :class="{ 'preset--active': config.preNoticeSeconds === preset.value }"
                  @click="setPreNotice(preset.value)"
                >
                  {{ preset.label }}
                </button>
              </div>
              <p class="hint">{{ t('sheet.mode.preNoticeHint') }}</p>
            </template>

            <!-- 提示声音 -->
            <template v-else-if="kind === 'sound'">
              <div class="sound-card" :class="{ 'sound-card--on': config.soundEnabled }">
                <span class="sound-card__icon" aria-hidden="true">🔊</span>
                <div>
                  <strong>{{
                    config.soundEnabled ? t('sheet.sound.cardOn') : t('sheet.sound.cardOff')
                  }}</strong>
                  <span>{{ t('sheet.sound.cardDesc') }}</span>
                </div>
              </div>

              <ToggleSwitch
                :model-value="config.soundEnabled"
                :label="t('sheet.sound.toggle')"
                :description="t('sheet.sound.toggleDesc')"
                @update:model-value="onToggle('soundEnabled', $event)"
              />

              <p class="field-label">{{ t('sheet.sound.volume') }}</p>
              <div class="slider-row">
                <input
                  class="slider"
                  type="range"
                  min="0"
                  max="100"
                  step="5"
                  :value="draftVolume"
                  :style="{ '--fill': `${draftVolume}%` }"
                  :aria-label="t('sheet.sound.volume')"
                  @input="onVolumeInput"
                  @change="commitVolume"
                />
                <span class="slider-value">{{ draftVolume }}%</span>
              </div>

              <p class="field-label">{{ t('sheet.sound.fade') }}</p>
              <div class="slider-row">
                <input
                  class="slider"
                  type="range"
                  min="0"
                  max="5000"
                  step="500"
                  :value="draftFade"
                  :style="{ '--fill': `${draftFade / 50}%` }"
                  :aria-label="t('sheet.sound.fade')"
                  @input="onFadeInput"
                  @change="commitFade"
                />
                <span class="slider-value">{{ fadeLabel }}</span>
              </div>
              <p class="hint">{{ t('sheet.sound.hint') }}</p>

              <AppButton variant="ghost" block @click="store.previewSound()">{{
                t('sheet.sound.preview')
              }}</AppButton>
            </template>

            <!-- 免打扰 -->
            <template v-else-if="kind === 'dnd'">
              <DndEditor :model-value="config.doNotDisturb" @update:model-value="onDnd" />
              <p class="hint">{{ t('sheet.dnd.hint') }}</p>
            </template>

            <!-- 系统与统计 -->
            <template v-else-if="kind === 'system'">
              <ToggleSwitch
                :model-value="autoLaunch"
                :label="t('sheet.system.autoLaunch')"
                :description="t('sheet.system.autoLaunchDesc')"
                @update:model-value="store.toggleAutostart()"
              />

              <ToggleSwitch
                :model-value="config.autoStartReminders"
                :label="t('sheet.system.autoStart')"
                :description="t('sheet.system.autoStartDesc')"
                @update:model-value="onToggle('autoStartReminders', $event)"
              />

              <ToggleSwitch
                :model-value="config.systemLock"
                :label="t('sheet.system.systemLock')"
                :description="t('sheet.system.systemLockDesc')"
                @update:model-value="onToggle('systemLock', $event)"
              />

              <ToggleSwitch
                :model-value="config.smartDnd"
                :label="t('sheet.system.smartDnd')"
                :description="t('sheet.system.smartDndDesc')"
                @update:model-value="onToggle('smartDnd', $event)"
              />

              <p class="field-label">{{ t('sheet.system.theme') }}</p>
              <div class="preset-row">
                <button
                  v-for="theme in THEMES"
                  :key="theme.value"
                  type="button"
                  class="preset"
                  :class="{ 'preset--active': config.theme === theme.value }"
                  @click="setTheme(theme.value)"
                >
                  {{ theme.label }}
                </button>
              </div>
              <p class="hint">{{ t('sheet.system.themeHint') }}</p>

              <p class="field-label">{{ t('sheet.language.label') }}</p>
              <div class="preset-row">
                <button
                  v-for="option in LANGUAGE_OPTIONS"
                  :key="option.value"
                  type="button"
                  class="preset"
                  :class="{ 'preset--active': config.language === option.value }"
                  @click="setLanguage(option.value)"
                >
                  {{ option.label }}
                </button>
              </div>
              <p class="hint">{{ t('sheet.language.hint') }}</p>

              <div class="stat-grid">
                <div class="stat">
                  <strong
                    >{{ stats.todayCount }}<small>/{{ stats.dailyTarget }}</small></strong
                  >
                  <span>{{ t('sheet.system.statToday') }}</span>
                </div>
                <div class="stat">
                  <strong>{{ stats.continuousDays }}</strong>
                  <span>{{ t('sheet.system.statStreak') }}</span>
                </div>
                <div class="stat">
                  <strong>{{ stats.weeklyRate }}%</strong>
                  <span>{{ t('sheet.system.statWeek') }}</span>
                </div>
              </div>

              <AppButton variant="ghost" block @click="resetToday">{{
                t('sheet.system.resetToday')
              }}</AppButton>

              <p class="hint">{{ t('sheet.system.trayHint') }}</p>

              <p class="field-label">{{ t('sheet.system.help') }}</p>
              <div class="preset-row">
                <button type="button" class="preset preset--wide" @click="feedbackOpen = true">
                  {{ t('sheet.system.feedback') }}
                </button>
                <button type="button" class="preset preset--wide" @click="diagnosticsOpen = true">
                  {{ t('sheet.system.diagnostics') }}
                </button>
              </div>
            </template>
          </div>

          <footer class="sheet__foot">
            <AppButton variant="secondary" block @click="close">{{ t('common.done') }}</AppButton>
          </footer>
        </div>
      </div>
    </Transition>
  </Teleport>

  <FeedbackDialog v-model:open="feedbackOpen" />
  <DiagnosticsDialog v-model:open="diagnosticsOpen" />
</template>

<style scoped>
.sheet-backdrop {
  position: fixed;
  inset: 0;
  z-index: 20000;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: var(--hc-space-4);
  background: rgba(5, 8, 20, 0.66);
  backdrop-filter: blur(8px);
}

.sheet {
  width: min(440px, 100%);
  max-height: min(86vh, 640px);
  padding: var(--hc-space-5);
  overflow-y: auto;
  color: #eef2ff;
  background: linear-gradient(160deg, rgba(29, 34, 64, 0.98), rgba(13, 16, 32, 0.98));
  border: 1px solid rgba(255, 255, 255, 0.1);
  border-radius: 26px;
  box-shadow: 0 40px 90px -30px rgba(0, 0, 0, 0.9);
  outline: none;

  /* 让复用的 ToggleSwitch / DndEditor 跟随深色面板 */
  color-scheme: dark;
  --hc-color-text: #eef2ff;
  --hc-color-text-muted: #c7cdf0;
  --hc-color-text-faint: #8d94bd;
  --hc-color-surface: #171b32;
  --hc-color-surface-soft: rgba(255, 255, 255, 0.06);
  --hc-color-border: rgba(255, 255, 255, 0.12);
  --hc-color-brand-deep: #c4b5fd;
}

.sheet__head {
  display: flex;
  align-items: center;
  gap: var(--hc-space-3);
}

.sheet__icon {
  display: flex;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  width: 42px;
  height: 42px;
  font-size: 19px;
  background: linear-gradient(135deg, rgba(124, 92, 255, 0.32), rgba(56, 189, 248, 0.18));
  border: 1px solid rgba(167, 139, 250, 0.3);
  border-radius: 14px;
}

.sheet__heading {
  flex: 1;
  min-width: 0;
}

.sheet__title {
  font-size: 18px;
  font-weight: 700;
  letter-spacing: 0.01em;
}

.sheet__subtitle {
  margin-top: 2px;
  font-size: 12px;
  line-height: 1.5;
  color: #8d94bd;
}

.sheet__state {
  flex-shrink: 0;
  font-size: 11px;
  color: #8d94bd;
}

.sheet__state--ok {
  color: #6ee7b7;
}

.sheet__close {
  flex-shrink: 0;
  width: 30px;
  height: 30px;
  font-size: 13px;
  color: #8d94bd;
  background: rgba(255, 255, 255, 0.06);
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: 50%;
  transition:
    color var(--hc-duration-fast) var(--hc-ease),
    background var(--hc-duration-fast) var(--hc-ease);
}

.sheet__close:hover {
  color: #fff;
  background: rgba(255, 255, 255, 0.12);
}

.sheet__body {
  display: flex;
  flex-direction: column;
  gap: var(--hc-space-4);
  margin-top: var(--hc-space-5);
}

.sheet__foot {
  margin-top: var(--hc-space-5);
}

.display {
  display: flex;
  align-items: baseline;
  justify-content: center;
  gap: 8px;
}

.display strong {
  font-size: 56px;
  font-weight: 650;
  line-height: 1;
  font-variant-numeric: tabular-nums;
  letter-spacing: -0.03em;
  background: linear-gradient(180deg, #ffffff, #b9c1ff);
  -webkit-background-clip: text;
  background-clip: text;
  color: transparent;
}

.display span {
  font-size: 13px;
  color: #8d94bd;
}

.display--compact strong {
  font-size: 44px;
}

.slider {
  width: 100%;
  height: 6px;
  appearance: none;
  background: linear-gradient(
    90deg,
    #a78bfa 0%,
    #38bdf8 var(--fill),
    rgba(255, 255, 255, 0.1) var(--fill)
  );
  border-radius: 999px;
  outline: none;
}

.slider::-webkit-slider-thumb {
  width: 20px;
  height: 20px;
  appearance: none;
  background: #fff;
  border: 3px solid #8b7cff;
  border-radius: 50%;
  box-shadow: 0 0 14px rgba(139, 124, 255, 0.7);
  cursor: pointer;
}

.slider::-moz-range-thumb {
  width: 14px;
  height: 14px;
  background: #fff;
  border: 3px solid #8b7cff;
  border-radius: 50%;
  box-shadow: 0 0 14px rgba(139, 124, 255, 0.7);
  cursor: pointer;
}

.preset-row {
  display: flex;
  flex-wrap: wrap;
  gap: 7px;
}

.preset {
  flex: 1;
  min-width: 48px;
  padding: 7px 10px;
  font-size: 12px;
  font-weight: 600;
  color: #a9b0d4;
  background: rgba(255, 255, 255, 0.05);
  border: 1px solid rgba(255, 255, 255, 0.09);
  border-radius: var(--hc-radius-pill);
  font-variant-numeric: tabular-nums;
  transition:
    color var(--hc-duration-fast) var(--hc-ease),
    background var(--hc-duration-fast) var(--hc-ease),
    border-color var(--hc-duration-fast) var(--hc-ease);
}

.preset:hover {
  color: #fff;
  border-color: rgba(167, 139, 250, 0.5);
}

.preset--active {
  color: #fff;
  background: rgba(124, 92, 255, 0.24);
  border-color: rgba(167, 139, 250, 0.65);
}

.preset--wide {
  flex-basis: calc(50% - 4px);
}

.weekday-row {
  display: flex;
  gap: 6px;
}

.weekday {
  flex: 1;
  padding: 8px 0;
  font-size: 12px;
  font-weight: 600;
  color: #a9b0d4;
  background: rgba(255, 255, 255, 0.05);
  border: 1px solid rgba(255, 255, 255, 0.09);
  border-radius: 10px;
  transition:
    color var(--hc-duration-fast) var(--hc-ease),
    background var(--hc-duration-fast) var(--hc-ease),
    border-color var(--hc-duration-fast) var(--hc-ease);
}

.weekday:hover {
  color: #fff;
  border-color: rgba(167, 139, 250, 0.5);
}

.weekday--active {
  color: #fff;
  background: rgba(124, 92, 255, 0.24);
  border-color: rgba(167, 139, 250, 0.65);
}

.slider-row {
  display: flex;
  align-items: center;
  gap: var(--hc-space-3);
}

.slider-value {
  flex-shrink: 0;
  min-width: 48px;
  font-size: 12px;
  font-weight: 600;
  color: var(--hc-color-text-muted);
  text-align: right;
  font-variant-numeric: tabular-nums;
}

.stepper {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--hc-space-4);
  padding: 6px 10px;
  background: rgba(255, 255, 255, 0.04);
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: var(--hc-radius-md);
}

.stepper > button {
  width: 40px;
  height: 40px;
  font-size: 20px;
  color: #eef2ff;
  background: rgba(255, 255, 255, 0.07);
  border: 1px solid rgba(255, 255, 255, 0.1);
  border-radius: 50%;
  transition: background var(--hc-duration-fast) var(--hc-ease);
}

.stepper > button:hover {
  background: rgba(124, 92, 255, 0.28);
}

.time-row {
  display: flex;
  align-items: center;
  gap: var(--hc-space-2);
}

.time-field {
  display: flex;
  flex: 1;
  flex-direction: column;
  gap: 5px;
  font-size: 11px;
  color: #8d94bd;
}

.time-field input {
  padding: 9px 10px;
  font-size: 15px;
  color: #eef2ff;
  background: rgba(255, 255, 255, 0.05);
  border: 1px solid rgba(255, 255, 255, 0.1);
  border-radius: 12px;
  font-variant-numeric: tabular-nums;
}

.time-field input:focus {
  border-color: rgba(167, 139, 250, 0.6);
  outline: none;
}

.time-dash {
  padding-top: 16px;
  color: #8d94bd;
}

.mode-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: var(--hc-space-2);
}

.mode-card {
  position: relative;
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: var(--hc-space-3);
  text-align: left;
  background: rgba(255, 255, 255, 0.04);
  border: 1px solid rgba(255, 255, 255, 0.09);
  border-radius: 16px;
  transition:
    background var(--hc-duration-fast) var(--hc-ease),
    border-color var(--hc-duration-fast) var(--hc-ease);
}

.mode-card:hover {
  background: rgba(255, 255, 255, 0.07);
}

.mode-card--active {
  background: rgba(124, 92, 255, 0.16);
  border-color: rgba(167, 139, 250, 0.6);
}

.mode-card__icon {
  font-size: 20px;
  line-height: 1;
}

.mode-card strong {
  margin-top: 2px;
  font-size: 14px;
  color: #f4f6ff;
}

.mode-card > span:last-of-type {
  font-size: 11px;
  line-height: 1.5;
  color: #8d94bd;
}

.mode-card__check {
  position: absolute;
  top: 10px;
  right: 10px;
  display: flex;
  align-items: center;
  justify-content: center;
  width: 17px;
  height: 17px;
  font-size: 10px;
  color: #fff;
  background: linear-gradient(135deg, #8b7cff, #38bdf8);
  border-radius: 50%;
}

.sound-card {
  display: flex;
  align-items: center;
  gap: var(--hc-space-3);
  padding: var(--hc-space-4);
  background: rgba(255, 255, 255, 0.04);
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: var(--hc-radius-md);
  transition: border-color var(--hc-duration-normal) var(--hc-ease);
}

.sound-card--on {
  border-color: rgba(167, 139, 250, 0.45);
  box-shadow: inset 0 0 40px rgba(124, 92, 255, 0.12);
}

.sound-card__icon {
  font-size: 26px;
  line-height: 1;
}

.sound-card div {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.sound-card strong {
  font-size: 14px;
}

.sound-card div span {
  font-size: 11px;
  color: #8d94bd;
}

.stat-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: var(--hc-space-2);
  padding: var(--hc-space-3) 0;
  border-top: 1px solid rgba(255, 255, 255, 0.08);
  border-bottom: 1px solid rgba(255, 255, 255, 0.08);
}

.stat {
  text-align: center;
}

.stat strong {
  display: block;
  font-size: 22px;
  font-weight: 700;
  color: #f4f6ff;
  font-variant-numeric: tabular-nums;
}

.stat small {
  font-size: 11px;
  font-weight: 500;
  color: #8d94bd;
}

.stat span {
  display: block;
  margin-top: 2px;
  font-size: 10px;
  color: #8d94bd;
}

.hint {
  font-size: 11px;
  line-height: 1.6;
  color: #8d94bd;
}

.field-label {
  margin-top: 2px;
  font-size: 12px;
  font-weight: 600;
  color: #c7cdf0;
}

.hint--warn {
  color: #fbbf24;
}

/* 弹层过渡 */
.sheet-enter-active,
.sheet-leave-active {
  transition: opacity var(--hc-duration-normal) var(--hc-ease);
}

.sheet-enter-active .sheet,
.sheet-leave-active .sheet {
  transition:
    transform var(--hc-duration-normal) var(--hc-ease),
    opacity var(--hc-duration-normal) var(--hc-ease);
}

.sheet-enter-from,
.sheet-leave-to {
  opacity: 0;
}

.sheet-enter-from .sheet,
.sheet-leave-to .sheet {
  opacity: 0;
  transform: translateY(16px) scale(0.97);
}

@media (max-width: 480px) {
  .mode-grid {
    grid-template-columns: 1fr;
  }
}
</style>
