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

export type ToastTone = 'ok' | 'warn' | 'danger' | 'info'

export interface ToastItem {
  id: number
  tone: ToastTone
  message: string
}

const items = ref<ToastItem[]>([])
let sequence = 0

function remove(id: number): void {
  items.value = items.value.filter((item) => item.id !== id)
}

function show(message: string, tone: ToastTone = 'ok', duration = 3200): void {
  const id = ++sequence
  items.value.push({ id, tone, message })
  window.setTimeout(() => remove(id), duration)
}

export function useToast() {
  return { items, show, remove }
}
