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

import { onMounted, ref } from 'vue'
import { storeToRefs } from 'pinia'

import BrandLogo from '@/components/BrandLogo.vue'
import AboutBar from '@/components/product/AboutBar.vue'
import MainOrb from '@/components/product/MainOrb.vue'
import ShareDialog from '@/components/product/ShareDialog.vue'
import StreakCalendarDialog from '@/components/product/StreakCalendarDialog.vue'
import TodayStatsDialog from '@/components/product/TodayStatsDialog.vue'
import StatusPill from '@/components/StatusPill.vue'
import ConfirmDialog from '@/components/ui/ConfirmDialog.vue'
import ParameterSheet from '@/components/ui/ParameterSheet.vue'
import ToastHost from '@/components/ui/ToastHost.vue'
import { useToast } from '@/composables/useToast'
import { useI18n } from '@/i18n'
import { useAppStore } from '@/stores/app'
import type { ParameterKind } from '@/types/ui'
import { describeError } from '@/utils/error'
import { openExternalLink } from '@/utils/openExternal'

/** 产品官网地址，与 package.json / tauri.conf.json 的 homepage 保持一致。 */
const OFFICIAL_SITE = 'https://breakly.helpoke.com'

/** 桌面版下载地址，指向 GitHub 最新稳定发布。 */
const DOWNLOAD_URL = 'https://github.com/neopen/break-reminder/releases/latest'

const store = useAppStore()
const { scheduler, stats, statusLabel } = storeToRefs(store)
const { show } = useToast()
const { t, locale } = useI18n()

const activeSheet = ref<ParameterKind | null>(null)
const todayStatsOpen = ref(false)
const streakOpen = ref(false)
const shareOpen = ref(false)

function openSheet(kind: ParameterKind): void {
  activeSheet.value = kind
}

/** 点击左上角图标进入官网。 */
async function openOfficialSite(): Promise<void> {
  try {
    await openExternalLink(OFFICIAL_SITE)
  } catch (cause) {
    show(t('app.openSiteError', { error: describeError(cause) }), 'danger')
  }
}

onMounted(() => {
  void store.init()
})
</script>

<template>
  <main class="app-shell">
    <div class="aurora" aria-hidden="true">
      <span class="aurora__blob aurora__blob--violet" />
      <span class="aurora__blob aurora__blob--blue" />
      <span class="aurora__blob aurora__blob--green" />
    </div>

    <div class="app-content">
      <header class="topbar">
        <div class="topbar__brand">
          <button
            type="button"
            class="topbar__logo"
            :title="t('app.siteTitle')"
            :aria-label="t('app.siteAria')"
            @click="openOfficialSite"
          >
            <BrandLogo />
          </button>
          <span class="topbar__name">
            {{ t('app.brandName') }}
            <span v-if="locale === 'zh-CN'" class="topbar__name-en">{{ t('app.brandEn') }}</span>
          </span>
          <StatusPill
            :tone="scheduler.running ? 'ok' : 'off'"
            :label="statusLabel"
            :pulse="scheduler.running"
          />
          <span v-if="!store.desktop" class="topbar__preview" :title="t('app.previewTitle')">
            {{ t('app.preview') }}
          </span>
        </div>

        <div class="topbar__meta">
          <button
            type="button"
            class="metric"
            :title="t('app.todayStatsTitle')"
            @click="todayStatsOpen = true"
          >
            <span>{{ t('app.today') }}</span>
            <strong
              >{{ stats.todayCount }}<small>/{{ stats.dailyTarget }}</small></strong
            >
          </button>
          <button
            type="button"
            class="metric"
            :title="t('app.streakTitle')"
            @click="streakOpen = true"
          >
            <span>{{ t('app.streak') }}</span>
            <strong
              >{{ stats.continuousDays }}<small>{{ t('common.daysShort') }}</small></strong
            >
          </button>
          <a
            v-if="!store.desktop"
            class="topbar__cta"
            :href="DOWNLOAD_URL"
            target="_blank"
            rel="noopener noreferrer"
            :title="t('app.downloadTitle')"
          >
            {{ t('app.downloadCta')
            }}<span class="topbar__cta-benefit">{{ t('app.downloadBenefit') }}</span>
          </a>
          <button
            type="button"
            class="share"
            :aria-label="t('app.shareAria')"
            :title="t('app.shareAria')"
            @click="shareOpen = true"
          >
            <svg
              viewBox="0 0 24 24"
              width="16"
              height="16"
              fill="none"
              stroke="currentColor"
              stroke-width="1.7"
              stroke-linecap="round"
              stroke-linejoin="round"
              aria-hidden="true"
            >
              <circle cx="18" cy="5" r="2.6" />
              <circle cx="6" cy="12" r="2.6" />
              <circle cx="18" cy="19" r="2.6" />
              <path d="M8.4 13.4l7.2 4.2M15.6 6.4L8.4 10.6" />
            </svg>
          </button>
          <button
            type="button"
            class="gear"
            :aria-label="t('app.systemAria')"
            :title="t('app.systemAria')"
            @click="openSheet('system')"
          >
            <svg
              viewBox="0 0 24 24"
              width="16"
              height="16"
              fill="none"
              stroke="currentColor"
              stroke-width="1.7"
              stroke-linecap="round"
              stroke-linejoin="round"
              aria-hidden="true"
            >
              <circle cx="12" cy="12" r="3.1" />
              <path
                d="M19.4 15a1.7 1.7 0 0 0 .34 1.87l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.7 1.7 0 0 0-1.87-.34 1.7 1.7 0 0 0-1 1.55V21a2 2 0 1 1-4 0v-.09a1.7 1.7 0 0 0-1.11-1.55 1.7 1.7 0 0 0-1.87.34l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.7 1.7 0 0 0 .34-1.87 1.7 1.7 0 0 0-1.55-1H3a2 2 0 1 1 0-4h.09a1.7 1.7 0 0 0 1.55-1.11 1.7 1.7 0 0 0-.34-1.87l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.7 1.7 0 0 0 1.87.34H9a1.7 1.7 0 0 0 1-1.55V3a2 2 0 1 1 4 0v.09a1.7 1.7 0 0 0 1 1.55 1.7 1.7 0 0 0 1.87-.34l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.7 1.7 0 0 0-.34 1.87V9a1.7 1.7 0 0 0 1.55 1H21a2 2 0 1 1 0 4h-.09a1.7 1.7 0 0 0-1.55 1Z"
              />
            </svg>
          </button>
        </div>
      </header>

      <MainOrb @open-settings="openSheet" />

      <AboutBar />
    </div>
  </main>

  <ParameterSheet :kind="activeSheet" @close="activeSheet = null" />
  <TodayStatsDialog v-model:open="todayStatsOpen" />
  <StreakCalendarDialog v-model:open="streakOpen" />
  <ShareDialog v-model:open="shareOpen" />
  <ConfirmDialog />
  <ToastHost />
</template>

<style scoped>
.app-shell {
  position: relative;
  width: 100%;
  min-height: 100vh;
  padding: 18px 20px 14px;
  overflow: hidden;
  color: #eef2ff;
  background: #0a0d1b;

  /* 主界面统一深色令牌，供页脚等子组件复用 */
  --hc-color-text: #eef2ff;
  --hc-color-text-muted: #c7cdf0;
  --hc-color-text-faint: #8d94bd;
  --hc-color-surface: #161a30;
  --hc-color-surface-soft: rgba(255, 255, 255, 0.06);
  --hc-color-border: rgba(255, 255, 255, 0.1);
  --hc-color-brand-deep: #c4b5fd;
}

.app-content {
  position: relative;
  z-index: 1;
  display: flex;
  flex-direction: column;
  gap: var(--hc-space-3);
  width: 100%;
  max-width: 600px;
  min-height: calc(100vh - 32px);
  margin: 0 auto;
}

/* ---------- 背景极光 ---------- */
.aurora {
  position: absolute;
  inset: 0;
  overflow: hidden;
  pointer-events: none;
  background:
    radial-gradient(circle at 50% 18%, rgba(124, 92, 255, 0.12), transparent 46%),
    radial-gradient(circle at 80% 100%, rgba(56, 189, 248, 0.08), transparent 42%),
    linear-gradient(160deg, #0b0e1f 0%, #080b16 55%, #0b0f1e 100%);
}

.aurora::after {
  content: '';
  position: absolute;
  inset: 0;
  background: radial-gradient(circle at 50% 50%, transparent 42%, rgba(2, 4, 10, 0.55) 100%);
}

.aurora__blob {
  position: absolute;
  border-radius: 50%;
  filter: blur(72px);
  opacity: 0.6;
  animation: aurora-drift 20s ease-in-out infinite alternate;
}

.aurora__blob--violet {
  top: -140px;
  left: -90px;
  width: 420px;
  height: 420px;
  background: radial-gradient(circle, rgba(124, 92, 255, 0.6), transparent 70%);
}

.aurora__blob--blue {
  top: 24%;
  right: -160px;
  width: 380px;
  height: 380px;
  background: radial-gradient(circle, rgba(56, 189, 248, 0.35), transparent 70%);
  animation-delay: -7s;
}

.aurora__blob--green {
  bottom: -180px;
  left: 16%;
  width: 440px;
  height: 440px;
  background: radial-gradient(circle, rgba(16, 185, 129, 0.2), transparent 70%);
  animation-delay: -13s;
}

@keyframes aurora-drift {
  0% {
    transform: translate3d(0, 0, 0) scale(1);
  }
  50% {
    transform: translate3d(18px, -22px, 0) scale(1.06);
  }
  100% {
    transform: translate3d(-14px, 16px, 0) scale(0.97);
  }
}

/* ---------- 顶部栏 ---------- */
.topbar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 8px var(--hc-space-3);
  padding: 2px 2px 0;
}

.topbar__brand {
  display: flex;
  flex: 1 1 auto;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px 8px;
  min-width: 0;
}

.topbar__logo {
  display: inline-flex;
  padding: 0;
  border: none;
  border-radius: 9px;
  background: none;
  cursor: pointer;
  transition: opacity 160ms ease;
}

.topbar__logo:hover {
  opacity: 0.82;
}

.topbar__logo:focus-visible {
  outline: 2px solid rgba(139, 124, 255, 0.85);
  outline-offset: 2px;
}

.topbar__name {
  display: flex;
  align-items: baseline;
  gap: 6px;
  font-size: 15px;
  font-weight: 700;
  letter-spacing: 0.06em;
  white-space: nowrap;
}

.topbar__name-en {
  font-size: 10px;
  font-weight: 600;
  letter-spacing: 0.14em;
  color: var(--hc-color-text-faint);
  text-transform: uppercase;
}

.topbar__preview {
  padding: 2px 7px;
  font-size: 9px;
  font-weight: 600;
  letter-spacing: 0.08em;
  color: #fbbf24;
  background: rgba(251, 191, 36, 0.12);
  border: 1px solid rgba(251, 191, 36, 0.24);
  border-radius: var(--hc-radius-pill);
}

.topbar :deep(.status-pill) {
  padding: 2px 8px;
  font-size: 10px;
  font-weight: 500;
}

.topbar :deep(.status-pill--ok) {
  color: #6ee7b7;
  background: rgba(16, 185, 129, 0.14);
}

.topbar :deep(.status-pill--off) {
  color: #a5b4fc;
  background: rgba(129, 140, 248, 0.14);
}

/* 英文文案较长时允许换行，避免顶栏元素相互重叠 */
.topbar__meta {
  display: flex;
  flex: 0 1 auto;
  flex-wrap: wrap;
  align-items: center;
  justify-content: flex-end;
  gap: 6px;
  max-width: 100%;
  margin-left: auto;
}

/* 官网首屏右上角主按钮：仅在浏览器（官网）模式显示 */
.topbar__cta {
  display: inline-flex;
  align-items: center;
  padding: 6px 12px;
  font-size: 11px;
  font-weight: 700;
  line-height: 1.2;
  letter-spacing: 0.02em;
  white-space: nowrap;
  color: #101426;
  text-decoration: none;
  background: linear-gradient(135deg, #a78bfa 0%, #38bdf8 100%);
  border-radius: var(--hc-radius-pill);
  box-shadow: 0 4px 14px rgba(124, 92, 255, 0.35);
  transition:
    transform var(--hc-duration-fast) var(--hc-ease),
    box-shadow var(--hc-duration-fast) var(--hc-ease);
}

.topbar__cta:hover {
  transform: translateY(-1px);
  box-shadow: 0 6px 18px rgba(124, 92, 255, 0.45);
}

.topbar__cta:focus-visible {
  outline: 2px solid rgba(167, 139, 250, 0.9);
  outline-offset: 2px;
}

.metric {
  display: flex;
  align-items: baseline;
  gap: 4px;
  padding: 4px 9px;
  font-size: 10px;
  color: var(--hc-color-text-faint);
  background: rgba(255, 255, 255, 0.045);
  border: 1px solid rgba(255, 255, 255, 0.07);
  border-radius: var(--hc-radius-pill);
  transition:
    background var(--hc-duration-fast) var(--hc-ease),
    border-color var(--hc-duration-fast) var(--hc-ease);
}

.metric:hover {
  background: rgba(255, 255, 255, 0.08);
  border-color: rgba(167, 139, 250, 0.4);
}

.metric strong {
  font-size: 12px;
  font-weight: 600;
  color: var(--hc-color-text);
  font-variant-numeric: tabular-nums;
}

.metric small {
  font-size: 9px;
  font-weight: 500;
  color: var(--hc-color-text-faint);
}

.gear,
.share {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 28px;
  height: 28px;
  margin-left: 2px;
  color: var(--hc-color-text-faint);
  background: rgba(255, 255, 255, 0.045);
  border: 1px solid rgba(255, 255, 255, 0.07);
  border-radius: 50%;
  transition:
    color var(--hc-duration-fast) var(--hc-ease),
    background var(--hc-duration-fast) var(--hc-ease),
    transform var(--hc-duration-normal) var(--hc-ease);
}

.gear:hover {
  color: #fff;
  background: rgba(255, 255, 255, 0.09);
  transform: rotate(45deg);
}

.share:hover {
  color: #fff;
  background: rgba(255, 255, 255, 0.09);
}

@media (max-width: 580px) {
  .app-shell {
    padding: 16px 16px 12px;
  }

  .topbar {
    flex-wrap: wrap;
  }

  .topbar__cta {
    padding: 5px 10px;
    font-size: 10px;
  }
}

/* 超窄屏只保留动词，避免挤压统计数字 */
@media (max-width: 420px) {
  .topbar__cta-benefit {
    display: none;
  }
}
</style>
