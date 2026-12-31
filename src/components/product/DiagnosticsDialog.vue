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

import AppButton from '@/components/AppButton.vue'
import GlassDialog from '@/components/ui/GlassDialog.vue'
import { useToast } from '@/composables/useToast'
import { useI18n } from '@/i18n'
import { getDiagnostics, isDesktopRuntime } from '@/services/desktop'
import type { Diagnostics } from '@/types/desktop'
import { describeError } from '@/utils/error'

const props = defineProps<{ open: boolean }>()
const emit = defineEmits<{ (event: 'update:open', value: boolean): void }>()

const { show } = useToast()
const { t } = useI18n()

const data = ref<Diagnostics | null>(null)
const loading = ref(false)
const copied = ref(false)
let copiedTimer: number | undefined

const content = computed(() => {
  if (!data.value) {
    return loading.value ? t('diagnostics.loading') : t('diagnostics.none')
  }
  const log = data.value.logTail.trim() || t('diagnostics.noLog')
  const summary =
    data.value.version === 'preview' ? t('diagnostics.previewSummary') : data.value.summary
  return `${summary}\n\n----- ${t('diagnostics.logsHeading')} -----\n${log}`
})

watch(
  () => props.open,
  (open) => {
    if (open) void refresh()
  },
)

async function refresh(): Promise<void> {
  loading.value = true
  copied.value = false
  try {
    if (!isDesktopRuntime()) {
      data.value = {
        version: 'preview',
        platform: 'browser',
        generatedAt: new Date().toISOString(),
        summary: t('diagnostics.previewSummary'),
        logTail: '',
      }
      return
    }
    data.value = await getDiagnostics()
  } catch (cause) {
    show(t('diagnostics.loadFailed', { error: describeError(cause) }), 'danger')
  } finally {
    loading.value = false
  }
}

async function copyAll(): Promise<void> {
  const text = content.value
  try {
    if (navigator.clipboard?.writeText) {
      await navigator.clipboard.writeText(text)
    } else {
      fallbackCopy(text)
    }
    copied.value = true
    if (copiedTimer) window.clearTimeout(copiedTimer)
    copiedTimer = window.setTimeout(() => {
      copied.value = false
    }, 1800)
  } catch (cause) {
    show(t('diagnostics.copyFailed', { error: describeError(cause) }), 'danger')
  }
}

/** 剪贴板 API 不可用时退回 execCommand */
function fallbackCopy(text: string): void {
  const area = document.createElement('textarea')
  area.value = text
  area.style.position = 'fixed'
  area.style.opacity = '0'
  document.body.appendChild(area)
  area.select()
  document.execCommand('copy')
  document.body.removeChild(area)
}
</script>

<template>
  <GlassDialog
    :open="open"
    :title="t('diagnostics.title')"
    :subtitle="t('diagnostics.subtitle')"
    icon="🩺"
    wide
    @update:open="emit('update:open', $event)"
  >
    <div class="diag">
      <div class="diag__bar">
        <span class="diag__meta">
          {{ data ? `v${data.version} · ${data.platform}` : t('diagnostics.reading') }}
        </span>
        <button type="button" class="diag__copy" :disabled="loading" @click="copyAll">
          {{ copied ? t('diagnostics.copied') : t('diagnostics.copyAll') }}
        </button>
      </div>
      <pre class="diag__text">{{ content }}</pre>
    </div>

    <template #footer>
      <AppButton variant="secondary" block @click="emit('update:open', false)">{{
        t('common.close')
      }}</AppButton>
    </template>
  </GlassDialog>
</template>

<style scoped>
.diag {
  display: flex;
  flex-direction: column;
  gap: var(--hc-space-3);
}

.diag__bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--hc-space-3);
  font-size: 11px;
  color: #8d94bd;
}

.diag__copy {
  padding: 5px 12px;
  font-size: 11px;
  font-weight: 600;
  color: #c4b5fd;
  background: rgba(124, 92, 255, 0.18);
  border: 1px solid rgba(167, 139, 250, 0.4);
  border-radius: var(--hc-radius-pill);
  transition:
    color var(--hc-duration-fast) var(--hc-ease),
    background var(--hc-duration-fast) var(--hc-ease);
}

.diag__copy:hover:not(:disabled) {
  color: #fff;
  background: rgba(124, 92, 255, 0.3);
}

.diag__copy:disabled {
  opacity: 0.5;
  cursor: default;
}

.diag__text {
  max-height: 46vh;
  margin: 0;
  padding: var(--hc-space-3);
  overflow: auto;
  font-family: ui-monospace, 'Cascadia Code', Consolas, monospace;
  font-size: 11px;
  line-height: 1.65;
  color: #c7cdf0;
  white-space: pre-wrap;
  word-break: break-word;
  background: rgba(255, 255, 255, 0.04);
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: 14px;
}
</style>
