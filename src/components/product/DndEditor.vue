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

import { computed, ref, watch } from 'vue'

import ToggleSwitch from '@/components/ui/ToggleSwitch.vue'
import { useToast } from '@/composables/useToast'
import { useI18n, type MessageKey } from '@/i18n'
import type { CustomBreak, DoNotDisturb, TimeRange } from '@/types/desktop'

const props = defineProps<{
  modelValue: DoNotDisturb
}>()

const emit = defineEmits<{
  'update:modelValue': [value: DoNotDisturb]
}>()

const { show } = useToast()
const { t } = useI18n()

const lunchStart = ref(props.modelValue.lunchBreak.start)
const lunchEnd = ref(props.modelValue.lunchBreak.end)
const lunchError = ref<MessageKey | ''>('')
const lunchErrorText = computed(() => (lunchError.value ? t(lunchError.value) : ''))

watch(
  () => props.modelValue.lunchBreak,
  (range) => {
    lunchStart.value = range.start
    lunchEnd.value = range.end
    lunchError.value = ''
  },
  { deep: true },
)

function toMinutes(value: string): number | null {
  const [hours, minutes] = value.split(':').map(Number)
  if (!Number.isInteger(hours) || !Number.isInteger(minutes)) return null
  return hours * 60 + minutes
}

function validateLunch(range: TimeRange): MessageKey | '' {
  const start = toMinutes(range.start)
  const end = toMinutes(range.end)
  if (start === null || end === null) return 'dnd.errorIncomplete'
  if (end <= start) return 'dnd.errorOrder'
  const duration = end - start
  if (duration < 10 || duration > 300) return 'dnd.errorRange'
  return ''
}

function emitPatch(patch: Partial<DoNotDisturb>): void {
  emit('update:modelValue', {
    ...props.modelValue,
    ...patch,
    lunchBreak: patch.lunchBreak ? { ...patch.lunchBreak } : { ...props.modelValue.lunchBreak },
    customBreaks: (patch.customBreaks ?? props.modelValue.customBreaks).map((item) => ({
      ...item,
    })),
  })
}

function onEnabled(value: boolean): void {
  emitPatch({ enabled: value })
}

function onLunchChange(field: 'start' | 'end', event: Event): void {
  const value = (event.target as HTMLInputElement).value
  if (!value) return

  if (field === 'start') lunchStart.value = value
  else lunchEnd.value = value

  const range = { start: lunchStart.value, end: lunchEnd.value }
  const error = validateLunch(range)
  if (error) {
    lunchError.value = error
    return
  }

  lunchError.value = ''
  emitPatch({ lunchBreak: range })
}

function onBreakChange(index: number, field: keyof CustomBreak, event: Event): void {
  const value = (event.target as HTMLInputElement).value
  const next = props.modelValue.customBreaks.map((item, itemIndex) =>
    itemIndex === index ? { ...item, [field]: value } : { ...item },
  )
  emitPatch({ customBreaks: next })
}

/** 在 HH:mm 基础上顺延指定分钟数，跨过午夜时自动回绕 */
function shiftTime(value: string, minutes: number): string {
  const [hours, mins] = value.split(':').map(Number)
  if (!Number.isInteger(hours) || !Number.isInteger(mins)) return '14:00'

  const total = (hours * 60 + mins + minutes + 24 * 60) % (24 * 60)
  return `${String(Math.floor(total / 60)).padStart(2, '0')}:${String(total % 60).padStart(2, '0')}`
}

function addBreak(): void {
  if (props.modelValue.customBreaks.length >= 5) {
    show(t('dnd.maxReached'), 'warn')
    return
  }

  const last = props.modelValue.customBreaks.at(-1)
  const previousEnd = last?.end.trim() ?? ''
  const start = /^\d{1,2}:\d{2}$/.test(previousEnd) ? previousEnd : '14:00'

  emitPatch({
    customBreaks: [
      ...props.modelValue.customBreaks,
      { name: t('dnd.defaultName'), start, end: shiftTime(start, 60) },
    ],
  })
}

function removeBreak(index: number): void {
  emitPatch({
    customBreaks: props.modelValue.customBreaks.filter((_, itemIndex) => itemIndex !== index),
  })
}
</script>

<template>
  <div class="dnd">
    <ToggleSwitch
      :model-value="modelValue.enabled"
      :label="t('dnd.label')"
      :description="t('dnd.desc')"
      @update:model-value="onEnabled"
    />

    <template v-if="modelValue.enabled">
      <div class="dnd__row">
        <span class="dnd__label">{{ t('dnd.lunch') }}</span>
        <div class="dnd__times">
          <input type="time" :value="lunchStart" @change="onLunchChange('start', $event)" />
          <span>—</span>
          <input type="time" :value="lunchEnd" @change="onLunchChange('end', $event)" />
        </div>
      </div>
      <p class="dnd__hint">{{ t('dnd.lunchHint') }}</p>
      <p v-if="lunchErrorText" class="dnd__error">{{ lunchErrorText }}</p>

      <div class="dnd__header">
        <span class="dnd__label">{{ t('dnd.custom') }}</span>
        <button type="button" class="dnd__add" @click="addBreak">{{ t('dnd.add') }}</button>
      </div>
      <p class="dnd__hint">{{ t('dnd.customHint') }}</p>

      <p v-if="modelValue.customBreaks.length === 0" class="dnd__empty">
        {{ t('dnd.empty') }}
      </p>

      <div v-for="(item, index) in modelValue.customBreaks" :key="index" class="dnd__break">
        <input
          class="dnd__name"
          type="text"
          :placeholder="t('dnd.namePlaceholder')"
          :value="item.name"
          @change="onBreakChange(index, 'name', $event)"
        />
        <div class="dnd__times">
          <input type="time" :value="item.start" @change="onBreakChange(index, 'start', $event)" />
          <span>—</span>
          <input type="time" :value="item.end" @change="onBreakChange(index, 'end', $event)" />
        </div>
        <button
          type="button"
          class="dnd__remove"
          :title="t('dnd.remove')"
          @click="removeBreak(index)"
        >
          ✕
        </button>
      </div>
    </template>
  </div>
</template>

<style scoped>
.dnd {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 12px;
  background: var(--hc-color-surface-soft);
  border: 1px solid var(--hc-color-border);
  border-radius: 14px;
}

.dnd__row,
.dnd__header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.dnd__label {
  font-size: 13px;
  color: var(--hc-color-text);
}

.dnd__times {
  display: flex;
  align-items: center;
  gap: 6px;
  color: var(--hc-color-text-muted);
}

.dnd__times input {
  width: 94px;
  padding: 6px 7px;
  font-size: 12px;
  color: var(--hc-color-text);
  font-variant-numeric: tabular-nums;
  background: var(--hc-color-surface);
  border: 1px solid var(--hc-color-border);
  border-radius: 8px;
}

.dnd__hint,
.dnd__empty {
  font-size: 11px;
  line-height: 1.5;
  color: var(--hc-color-text-faint);
}

.dnd__error {
  font-size: 11px;
  line-height: 1.5;
  color: var(--hc-color-danger);
}

.dnd__add {
  padding: 5px 10px;
  font-size: 11px;
  font-weight: 600;
  color: var(--hc-color-brand-deep);
  background: rgba(124, 92, 255, 0.16);
  border: 1px solid rgba(167, 139, 250, 0.35);
  border-radius: var(--hc-radius-pill);
}

.dnd__break {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 6px;
  background: var(--hc-color-surface);
  border: 1px solid var(--hc-color-border);
  border-radius: 8px;
}

.dnd__name {
  flex: 1;
  min-width: 70px;
  padding: 6px;
  font-size: 12px;
  color: var(--hc-color-text);
  background: var(--hc-color-surface-soft);
  border: 1px solid var(--hc-color-border);
  border-radius: 8px;
}

.dnd__remove {
  flex-shrink: 0;
  width: 24px;
  height: 24px;
  color: var(--hc-color-danger);
  background: rgba(239, 68, 68, 0.1);
  border: none;
  border-radius: 50%;
  font-size: 11px;
}

@media (max-width: 520px) {
  .dnd__break {
    flex-wrap: wrap;
  }

  .dnd__name {
    flex-basis: 100%;
  }
}
</style>
