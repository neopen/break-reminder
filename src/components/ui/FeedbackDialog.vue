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

import { useToast } from '@/composables/useToast'
import { useI18n } from '@/i18n'
import { describeError } from '@/utils/error'
import { openExternalLink } from '@/utils/openExternal'

const props = defineProps<{ open: boolean }>()
const emit = defineEmits<{ (event: 'update:open', value: boolean): void }>()

const { show } = useToast()
const { t } = useI18n()

const FEEDBACK_EMAIL = 'neopen.dev@gmail.com'
const FEEDBACK_ISSUES_URL = 'https://github.com/neopen/break-reminder/issues'

const mailtoUrl = computed(
  () => `mailto:${FEEDBACK_EMAIL}?subject=${encodeURIComponent(t('feedback.mailSubject'))}`,
)

const firstOptionRef = ref<HTMLButtonElement | null>(null)

function close(): void {
  emit('update:open', false)
}

async function openOption(url: string): Promise<void> {
  try {
    await openExternalLink(url)
  } catch (cause) {
    // 打开失败时保留弹框，方便用户改用另一种反馈方式
    show(t('feedback.openLinkError', { error: describeError(cause) }), 'danger')
    return
  }
  close()
}

function onKeydown(event: KeyboardEvent): void {
  if (event.key === 'Escape') close()
}

watch(
  () => props.open,
  async (open) => {
    if (!open) {
      window.removeEventListener('keydown', onKeydown)
      return
    }

    window.addEventListener('keydown', onKeydown)
    await nextTick()
    firstOptionRef.value?.focus()
  },
)

onBeforeUnmount(() => window.removeEventListener('keydown', onKeydown))
</script>

<template>
  <Teleport to="body">
    <div v-if="open" class="feedback-backdrop" @click.self="close">
      <div class="feedback" role="dialog" aria-modal="true" aria-labelledby="feedback-title">
        <button
          type="button"
          class="feedback__close"
          :aria-label="t('feedback.close')"
          @click="close"
        >
          ×
        </button>
        <h3 id="feedback-title" class="feedback__title">{{ t('feedback.title') }}</h3>
        <p class="feedback__hint">{{ t('feedback.hint') }}</p>

        <div class="feedback__options">
          <button
            ref="firstOptionRef"
            type="button"
            class="feedback__option"
            @click="openOption(mailtoUrl)"
          >
            <span class="feedback__icon" aria-hidden="true">✉️</span>
            <span class="feedback__body">
              <span class="feedback__option-title">{{ t('feedback.emailTitle') }}</span>
              <span class="feedback__option-desc">{{ FEEDBACK_EMAIL }}</span>
            </span>
          </button>

          <button type="button" class="feedback__option" @click="openOption(FEEDBACK_ISSUES_URL)">
            <span class="feedback__icon" aria-hidden="true">💬</span>
            <span class="feedback__body">
              <span class="feedback__option-title">{{ t('feedback.onlineTitle') }}</span>
              <span class="feedback__option-desc">{{ t('feedback.onlineDesc') }}</span>
            </span>
          </button>
        </div>
      </div>
    </div>
  </Teleport>
</template>

<style scoped>
.feedback-backdrop {
  position: fixed;
  inset: 0;
  z-index: 20000;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: var(--hc-space-5);
  background: rgba(15, 23, 42, 0.55);
  backdrop-filter: blur(6px);
}

.feedback {
  position: relative;
  width: min(380px, 100%);
  padding: var(--hc-space-6) var(--hc-space-5) var(--hc-space-5);
  color: #eef2ff;
  background: linear-gradient(160deg, rgba(29, 34, 64, 0.98), rgba(13, 16, 32, 0.98));
  border: 1px solid rgba(255, 255, 255, 0.1);
  border-radius: var(--hc-radius-lg);
  box-shadow: 0 40px 90px -30px rgba(0, 0, 0, 0.9);
  animation: feedback-in var(--hc-duration-normal) var(--hc-ease);
}

.feedback__close {
  position: absolute;
  top: var(--hc-space-3);
  right: var(--hc-space-3);
  width: 30px;
  height: 30px;
  font-size: 20px;
  line-height: 1;
  color: #8d94bd;
  background: none;
  border: none;
  border-radius: var(--hc-radius-pill);
  transition: color var(--hc-duration-fast) var(--hc-ease);
}

.feedback__close:hover {
  color: #fff;
}

.feedback__title {
  font-size: 20px;
  font-weight: 700;
  text-align: center;
}

.feedback__hint {
  margin-top: var(--hc-space-2);
  font-size: 13px;
  line-height: 1.7;
  color: #8d94bd;
  text-align: center;
}

.feedback__options {
  display: flex;
  flex-direction: column;
  gap: var(--hc-space-3);
  margin-top: var(--hc-space-5);
}

.feedback__option {
  display: flex;
  align-items: center;
  gap: var(--hc-space-3);
  width: 100%;
  padding: var(--hc-space-3) var(--hc-space-4);
  text-align: left;
  background: rgba(255, 255, 255, 0.05);
  border: 1px solid rgba(255, 255, 255, 0.09);
  border-radius: var(--hc-radius-md);
  transition:
    border-color var(--hc-duration-fast) var(--hc-ease),
    background var(--hc-duration-fast) var(--hc-ease);
}

.feedback__option:hover,
.feedback__option:focus-visible {
  background: rgba(255, 255, 255, 0.09);
  border-color: rgba(167, 139, 250, 0.6);
}

.feedback__option:focus-visible {
  outline: 2px solid #a78bfa;
  outline-offset: 1px;
}

.feedback__icon {
  flex: none;
  font-size: 22px;
  line-height: 1;
}

.feedback__body {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}

.feedback__option-title {
  font-size: 15px;
  font-weight: 600;
  color: #f4f6ff;
}

.feedback__option-desc {
  overflow: hidden;
  font-size: 12px;
  color: #8d94bd;
  text-overflow: ellipsis;
  white-space: nowrap;
}

@keyframes feedback-in {
  from {
    opacity: 0;
    transform: translateY(12px) scale(0.98);
  }
  to {
    opacity: 1;
    transform: translateY(0) scale(1);
  }
}
</style>
