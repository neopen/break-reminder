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

import { computed } from 'vue'

import AppButton from '@/components/AppButton.vue'
import GlassDialog from '@/components/ui/GlassDialog.vue'
import { useToast } from '@/composables/useToast'
import { useI18n } from '@/i18n'
import { DOCUMENTS } from '@/i18n/documents'
import { describeError } from '@/utils/error'
import { openExternalLink } from '@/utils/openExternal'

defineProps<{ open: boolean }>()
const emit = defineEmits<{ (event: 'update:open', value: boolean): void }>()

const { show } = useToast()
const { t, locale } = useI18n()

/** 产品官网地址，与 App.vue、tauri.conf.json 中保持一致。 */
const OFFICIAL_SITE = 'https://breakly.helpoke.com'

/** 分享文案：只包含产品介绍与官网链接，不含任何本机数据。 */
const shareLines = computed(() =>
  DOCUMENTS[locale.value].share.lines.map((line) => line.replace('{site}', OFFICIAL_SITE)),
)
const shareText = computed(() => shareLines.value.join('\n'))

function fallbackCopy(text: string): void {
  const area = document.createElement('textarea')
  area.value = text
  area.setAttribute('readonly', '')
  area.style.position = 'fixed'
  area.style.opacity = '0'
  document.body.appendChild(area)
  area.select()
  document.execCommand('copy')
  document.body.removeChild(area)
}

async function copyShareText(): Promise<void> {
  try {
    if (navigator.clipboard?.writeText) {
      await navigator.clipboard.writeText(shareText.value)
    } else {
      fallbackCopy(shareText.value)
    }
    show(t('share.copied'), 'ok')
  } catch (cause) {
    show(t('share.copyFailed', { error: describeError(cause) }), 'danger')
  }
}

async function openSite(): Promise<void> {
  try {
    await openExternalLink(OFFICIAL_SITE)
  } catch (cause) {
    show(t('share.openFailed', { error: describeError(cause) }), 'danger')
  }
}
</script>

<template>
  <GlassDialog
    :open="open"
    :title="t('share.title')"
    :subtitle="t('share.subtitle')"
    icon="🎁"
    wide
    @update:open="emit('update:open', $event)"
  >
    <div class="share">
      <!-- 内容来自内置多语言文案，不包含用户输入 -->
      <p class="share__lead" v-html="t('share.lead')" />

      <div class="share__preview">
        <p v-for="(line, index) in shareLines" :key="index" class="share__line">{{ line }}</p>
      </div>

      <p class="share__hint">
        {{ t('share.hintBefore')
        }}<button type="button" class="share__link" @click="openSite">
          {{ t('share.openSite') }}
        </button>
        {{ t('share.hintAfter') }}
      </p>
    </div>

    <template #footer>
      <AppButton block @click="copyShareText">{{ t('share.copy') }}</AppButton>
    </template>
  </GlassDialog>
</template>

<style scoped>
.share {
  display: flex;
  flex-direction: column;
  gap: var(--hc-space-4);
  font-size: 12px;
  line-height: 1.75;
  color: #a9b0d4;
}

.share__lead {
  color: #c7cdf0;
}

.share :deep(strong) {
  color: #eef2ff;
  font-weight: 600;
}

.share__preview {
  padding: var(--hc-space-3) var(--hc-space-4);
  background: rgba(255, 255, 255, 0.045);
  border: 1px solid rgba(255, 255, 255, 0.09);
  border-radius: 12px;
}

.share__line {
  margin: 0;
  font-size: 12px;
  line-height: 1.8;
  color: #d7dcf5;
  word-break: break-all;
}

.share__line + .share__line {
  margin-top: 4px;
}

.share__hint {
  font-size: 11px;
  color: #8d94bd;
}

.share__link {
  padding: 0;
  font-size: inherit;
  color: #c4b5fd;
  background: none;
  border: none;
  text-decoration: underline;
  text-underline-offset: 2px;
}

.share__link:hover {
  color: #e9d5ff;
}

/* 浅色主题下弹窗为浅底，正文需要换成深色，避免对比度不足 */
:root[data-theme='light'] .share {
  color: #4b5563;
}

:root[data-theme='light'] .share__lead {
  color: #374151;
}

:root[data-theme='light'] .share :deep(strong) {
  color: #1f2430;
}

:root[data-theme='light'] .share__preview {
  background: rgba(31, 36, 48, 0.04);
  border-color: rgba(31, 36, 48, 0.1);
}

:root[data-theme='light'] .share__line {
  color: #1f2430;
}

:root[data-theme='light'] .share__hint {
  color: #6b7280;
}

:root[data-theme='light'] .share__link {
  color: #6d28d9;
}
</style>
