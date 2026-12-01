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

withDefaults(
  defineProps<{
    tone?: 'ok' | 'warn' | 'off' | 'danger'
    label: string
    pulse?: boolean
  }>(),
  {
    tone: 'off',
    pulse: false,
  },
)
</script>

<template>
  <span class="status-pill" :class="`status-pill--${tone}`">
    <span
      class="status-pill__dot"
      :class="{ 'status-pill__dot--pulse': pulse }"
      aria-hidden="true"
    />
    {{ label }}
  </span>
</template>

<style scoped>
.status-pill {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 4px 10px;
  border-radius: var(--hc-radius-pill);
  font-size: 12px;
  font-weight: 600;
  line-height: 1.4;
  white-space: nowrap;
}

.status-pill__dot {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: currentColor;
}

.status-pill__dot--pulse {
  animation: status-pulse 1.8s ease-in-out infinite;
}

@keyframes status-pulse {
  0%,
  100% {
    transform: scale(1);
    opacity: 1;
  }
  50% {
    transform: scale(1.6);
    opacity: 0.55;
  }
}

.status-pill--ok {
  color: #047857;
  background: rgba(16, 185, 129, 0.14);
}

.status-pill--warn {
  color: #b45309;
  background: rgba(245, 158, 11, 0.16);
}

.status-pill--off {
  color: var(--hc-color-text-muted);
  background: rgba(107, 114, 128, 0.12);
}

.status-pill--danger {
  color: #b91c1c;
  background: rgba(239, 68, 68, 0.14);
}
</style>
