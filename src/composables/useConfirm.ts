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

import { ref } from 'vue'

import { t } from '@/i18n'

export interface ConfirmOptions {
  title: string
  message: string
  confirmText?: string
  cancelText?: string
  tone?: 'warn' | 'danger'
}

interface ConfirmState extends ConfirmOptions {
  confirmText: string
  cancelText: string
  tone: 'warn' | 'danger'
}

const state = ref<ConfirmState | null>(null)
let resolver: ((confirmed: boolean) => void) | null = null

function confirm(options: ConfirmOptions): Promise<boolean> {
  state.value = {
    ...options,
    confirmText: options.confirmText ?? t('common.confirm'),
    cancelText: options.cancelText ?? t('common.cancel'),
    tone: options.tone ?? 'warn',
  }

  return new Promise<boolean>((resolve) => {
    resolver = resolve
  })
}

function resolve(confirmed: boolean): void {
  resolver?.(confirmed)
  resolver = null
  state.value = null
}

export function useConfirm() {
  return { state, confirm, resolve }
}
