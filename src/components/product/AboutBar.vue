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

import { computed, onMounted, ref } from 'vue'

import { getVersion } from '@tauri-apps/api/app'
import { relaunch } from '@tauri-apps/plugin-process'
import { check, type Update } from '@tauri-apps/plugin-updater'

import GuideDialog from '@/components/product/GuideDialog.vue'
import PrivacyDialog from '@/components/product/PrivacyDialog.vue'
import TermsDialog from '@/components/product/TermsDialog.vue'
import { useToast } from '@/composables/useToast'
import { describeError } from '@/utils/error'
import { openExternalLink } from '@/utils/openExternal'

const { show } = useToast()

const version = ref('1.3.0')
const checking = ref(false)
const installing = ref(false)
const available = ref<{ version: string } | null>(null)
const privacyOpen = ref(false)
const termsOpen = ref(false)
const guideOpen = ref(false)

let pendingUpdate: Update | null = null

const installLabel = computed(() =>
  available.value ? `安装 v${available.value.version}` : '安装更新',
)

onMounted(async () => {
  try {
    version.value = await getVersion()
  } catch (cause) {
    console.warn('[about] 读取版本失败', cause)
  }
  // 启动时静默检查更新，有新版本时在「检查更新」右侧显示小红点。
  void checkForUpdates(true)
})

async function openLink(url: string): Promise<void> {
  try {
    await openExternalLink(url)
  } catch (cause) {
    show(`打开链接失败：${describeError(cause)}`, 'danger')
  }
}

async function checkForUpdates(silent = false): Promise<void> {
  if (checking.value) return

  checking.value = true
  try {
    pendingUpdate = await check()
    if (pendingUpdate) {
      available.value = { version: pendingUpdate.version }
      if (!silent) show(`发现新版本 v${pendingUpdate.version}`, 'info')
    } else {
      available.value = null
      if (!silent) show('当前已是最新版本', 'ok')
    }
  } catch (cause) {
    const detail = describeError(cause)
    if (/valid release JSON|not found|404/i.test(detail)) {
      available.value = null
      if (!silent) show('当前没有可用的发布版本', 'info')
    } else if (!silent) {
      show('检查更新失败：网络异常，稍后再试', 'danger')
    }
  } finally {
    checking.value = false
  }
}

async function installUpdate(): Promise<void> {
  if (!pendingUpdate) return

  installing.value = true
  try {
    await pendingUpdate.downloadAndInstall()
    await relaunch()
  } catch (cause) {
    show(`安装更新失败：${describeError(cause)}`, 'danger')
  } finally {
    installing.value = false
  }
}
</script>

<template>
  <footer class="about-bar">
    <span class="about-bar__brand">Breakly v{{ version }}</span>

    <div class="about-bar__center">
      <button type="button" class="about-bar__link" @click="openLink('https://helpenx.com/')">
        关于我们
      </button>
      <span class="about-bar__sep" aria-hidden="true">·</span>
      <button type="button" class="about-bar__link" @click="openLink('https://helpoke.com/')">
        在线工具
      </button>
      <span class="about-bar__sep" aria-hidden="true">·</span>
      <button type="button" class="about-bar__link" @click="privacyOpen = true">隐私承诺</button>
      <span class="about-bar__sep" aria-hidden="true">·</span>
      <button type="button" class="about-bar__link" @click="termsOpen = true">服务条款</button>
      <span class="about-bar__sep" aria-hidden="true">·</span>
      <button type="button" class="about-bar__link" @click="guideOpen = true">使用说明</button>
    </div>

    <div class="about-bar__right">
      <button
        v-if="available"
        type="button"
        class="about-bar__link about-bar__link--strong"
        :disabled="installing"
        @click="installUpdate"
      >
        {{ installing ? '安装中…' : installLabel }}
      </button>
      <button
        type="button"
        class="about-bar__link about-bar__update"
        :disabled="checking"
        @click="checkForUpdates()"
      >
        {{ checking ? '检查中…' : '检查更新' }}
        <span
          v-if="available && !checking"
          class="about-bar__dot"
          role="status"
          aria-label="有新版本"
        ></span>
      </button>
    </div>
  </footer>

  <PrivacyDialog v-model:open="privacyOpen" />
  <TermsDialog v-model:open="termsOpen" />
  <GuideDialog v-model:open="guideOpen" />
</template>

<style scoped>
.about-bar {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto minmax(0, 1fr);
  align-items: center;
  gap: 10px;
  padding: 0 var(--hc-space-1);
  font-size: 12px;
  color: var(--hc-color-text-faint);
}

.about-bar__brand {
  justify-self: start;
  font-weight: 600;
  color: var(--hc-color-text-muted);
  white-space: nowrap;
}

.about-bar__center,
.about-bar__right {
  display: flex;
  align-items: center;
  gap: 6px;
}

.about-bar__center {
  justify-self: center;
}

.about-bar__right {
  justify-self: end;
}

.about-bar__sep {
  opacity: 0.45;
}

.about-bar__link {
  padding: 0;
  font-size: 12px;
  color: var(--hc-color-text-muted);
  background: none;
  border: none;
  transition: color var(--hc-duration-fast) var(--hc-ease);
}

.about-bar__link:hover:not(:disabled) {
  color: var(--hc-color-brand);
  text-decoration: underline;
  text-underline-offset: 2px;
}

.about-bar__link:disabled {
  opacity: 0.55;
  cursor: default;
}

.about-bar__link--strong {
  font-weight: 600;
  color: var(--hc-color-brand-deep);
}

.about-bar__update {
  display: inline-flex;
  align-items: center;
  gap: 4px;
}

.about-bar__dot {
  width: 6px;
  height: 6px;
  background: #ef4444;
  border-radius: 50%;
  box-shadow: 0 0 0 2px rgba(239, 68, 68, 0.18);
  animation: about-dot-pulse 1.8s var(--hc-ease) infinite;
}

@keyframes about-dot-pulse {
  0%,
  100% {
    opacity: 1;
  }

  50% {
    opacity: 0.4;
  }
}

@media (max-width: 520px) {
  .about-bar {
    grid-template-columns: 1fr;
    justify-items: center;
    gap: 4px;
  }

  .about-bar__brand,
  .about-bar__center,
  .about-bar__right {
    justify-self: center;
  }
}
</style>
