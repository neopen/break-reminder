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

defineProps<{
  modelValue: boolean
  label?: string
  description?: string
  disabled?: boolean
}>()

const emit = defineEmits<{
  'update:modelValue': [value: boolean]
}>()

function onChange(event: Event): void {
  emit('update:modelValue', (event.target as HTMLInputElement).checked)
}
</script>

<template>
  <label class="toggle" :class="{ 'toggle--disabled': disabled }">
    <span class="toggle__text">
      <span v-if="label" class="toggle__label">{{ label }}</span>
      <span v-if="description" class="toggle__description">{{ description }}</span>
    </span>
    <span class="toggle__control">
      <input type="checkbox" :checked="modelValue" :disabled="disabled" @change="onChange" />
      <span class="toggle__track" aria-hidden="true">
        <span class="toggle__knob" />
      </span>
    </span>
  </label>
</template>

<style scoped>
.toggle {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--hc-space-3);
  font-size: 13px;
  cursor: pointer;
}

.toggle--disabled {
  opacity: 0.55;
  cursor: not-allowed;
}

.toggle__text {
  display: flex;
  flex-direction: column;
  gap: 1px;
  min-width: 0;
}

.toggle__label {
  font-weight: 500;
}

.toggle__description {
  font-size: 11px;
  line-height: 1.4;
  color: var(--hc-color-text-faint);
}

.toggle__control {
  position: relative;
  display: inline-flex;
  flex-shrink: 0;
}

.toggle__control input {
  position: absolute;
  opacity: 0;
  width: 0;
  height: 0;
}

.toggle__track {
  position: relative;
  width: 42px;
  height: 24px;
  border-radius: 999px;
  background: rgba(148, 163, 184, 0.4);
  transition: background var(--hc-duration-fast) var(--hc-ease);
}

.toggle__knob {
  position: absolute;
  top: 3px;
  left: 3px;
  width: 18px;
  height: 18px;
  border-radius: 50%;
  background: #fff;
  box-shadow: 0 1px 4px rgba(15, 23, 42, 0.25);
  transition: transform var(--hc-duration-fast) var(--hc-ease);
}

.toggle__control input:checked + .toggle__track {
  background: #7c6cff;
}

.toggle__control input:checked + .toggle__track .toggle__knob {
  transform: translateX(18px);
}

.toggle__control input:focus-visible + .toggle__track {
  outline: 2px solid var(--hc-color-brand);
  outline-offset: 2px;
}
</style>
