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

import { createApp, watch } from 'vue'

import { locale, t } from './i18n'
import LockView from './views/LockView.vue'
import './styles/tokens.css'
import './styles/lock.css'

/** 同步锁屏页标题与 Vue 挂载前的启动画面文案 */
function syncLockTexts(): void {
  document.title = t('lock.documentTitle')
  const eyebrow = document.querySelector<HTMLElement>('#lock-boot-eyebrow')
  const title = document.querySelector<HTMLElement>('#lock-boot-title')
  const hint = document.querySelector<HTMLElement>('#lock-boot-hint')
  if (eyebrow) eyebrow.textContent = t('lock.bootEyebrow')
  if (title) title.textContent = t('lock.bootTitle')
  if (hint) hint.textContent = t('lock.bootHint')
}

watch(locale, syncLockTexts, { immediate: true })
createApp(LockView).mount('#lock-app')
