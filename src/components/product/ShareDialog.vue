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

import AppButton from '@/components/AppButton.vue'
import GlassDialog from '@/components/ui/GlassDialog.vue'
import { useToast } from '@/composables/useToast'
import { describeError } from '@/utils/error'
import { openExternalLink } from '@/utils/openExternal'

defineProps<{ open: boolean }>()
const emit = defineEmits<{ (event: 'update:open', value: boolean): void }>()

const { show } = useToast()

/** 产品官网地址，与 App.vue、tauri.conf.json 中保持一致。 */
const OFFICIAL_SITE = 'https://breakly.helpoke.com'

/** 分享文案：只包含产品介绍与官网链接，不含任何本机数据。 */
const SHARE_TEXT = [
  '推荐一个免费久坐提醒工具「别坐了」（Breakly）：到点提醒你起身活动，自动记录每天的休息次数和连续打卡天数。',
  'Windows、macOS、Linux 都能用，无需注册，数据只保存在本机。',
  `官网：${OFFICIAL_SITE}`,
].join('\n')

const shareLines = SHARE_TEXT.split('\n')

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
      await navigator.clipboard.writeText(SHARE_TEXT)
    } else {
      fallbackCopy(SHARE_TEXT)
    }
    show('已复制，粘贴给同事即可', 'ok')
  } catch (cause) {
    show(`复制失败：${describeError(cause)}`, 'danger')
  }
}

async function openSite(): Promise<void> {
  try {
    await openExternalLink(OFFICIAL_SITE)
  } catch (cause) {
    show(`打开链接失败：${describeError(cause)}`, 'danger')
  }
}
</script>

<template>
  <GlassDialog
    :open="open"
    title="分享给同事"
    subtitle="别坐了 · 一起少坐一会儿"
    icon="🎁"
    wide
    @update:open="emit('update:open', $event)"
  >
    <div class="share">
      <p class="share__lead">
        把下面这段话发给同事，对方打开链接就能下载。文案里不包含你的
        <strong>任何设置或打卡数据</strong>。
      </p>

      <div class="share__preview">
        <p v-for="(line, index) in shareLines" :key="index" class="share__line">{{ line }}</p>
      </div>

      <p class="share__hint">
        复制后可直接粘贴到微信、钉钉、飞书等任意聊天窗口，也可以
        <button type="button" class="share__link" @click="openSite">在浏览器中打开官网</button>
        。
      </p>
    </div>

    <template #footer>
      <AppButton block @click="copyShareText">复制分享文案</AppButton>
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

.share strong {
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

:root[data-theme='light'] .share strong {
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
