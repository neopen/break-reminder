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

import mainShot from '@/assets/guide/main.jpg'
import settingsShot from '@/assets/guide/settings.jpg'
import AppButton from '@/components/AppButton.vue'
import GlassDialog from '@/components/ui/GlassDialog.vue'
import { DOCUMENTS } from '@/i18n/documents'
import { useI18n } from '@/i18n'

defineProps<{ open: boolean }>()
const emit = defineEmits<{ (event: 'update:open', value: boolean): void }>()

const { t, locale } = useI18n()
const guide = computed(() => DOCUMENTS[locale.value].guide)
const figures = { main: mainShot, settings: settingsShot } as const
</script>

<template>
  <GlassDialog
    :open="open"
    :title="t('guide.title')"
    :subtitle="t('guide.subtitle')"
    icon="📖"
    wide
    @update:open="emit('update:open', $event)"
  >
    <article class="guide">
      <section v-for="section in guide.sections" :key="section.title">
        <h3>{{ section.title }}</h3>
        <!-- 内容来自内置多语言文案，不包含用户输入 -->
        <div v-html="section.html" />
        <figure v-if="section.figure">
          <img :src="figures[section.figure]" :alt="section.figureAlt" />
          <figcaption>{{ section.figureCaption }}</figcaption>
        </figure>
      </section>
    </article>

    <template #footer>
      <AppButton variant="secondary" block @click="emit('update:open', false)">
        {{ t('guide.footer') }}
      </AppButton>
    </template>
  </GlassDialog>
</template>

<style scoped>
.guide {
  display: flex;
  flex-direction: column;
  gap: var(--hc-space-4);
  font-size: 12px;
  line-height: 1.75;
  color: #a9b0d4;
}

.guide :deep(strong) {
  color: #eef2ff;
  font-weight: 600;
}

.guide h3 {
  margin-bottom: 4px;
  font-size: 13px;
  font-weight: 600;
  color: #eef2ff;
}

.guide :deep(ol),
.guide :deep(ul) {
  margin: 0;
  padding-left: 18px;
}

.guide :deep(li) {
  margin-top: 2px;
}

.guide :deep(li::marker) {
  color: #8b7cff;
}

.guide :deep(code) {
  padding: 1px 5px;
  font-size: 11px;
  color: #e9d5ff;
  background: rgba(255, 255, 255, 0.06);
  border-radius: 4px;
}

.guide figure {
  margin: var(--hc-space-3) 0 0;
}

.guide img {
  display: block;
  width: 100%;
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: 10px;
}

.guide figcaption {
  margin-top: 6px;
  font-size: 11px;
  text-align: center;
  color: #8d94bd;
}

/* 浅色主题下弹窗为浅底，正文与标题需要换成深色，避免对比度不足 */
:root[data-theme='light'] .guide {
  color: #4b5563;
}

:root[data-theme='light'] .guide :deep(strong),
:root[data-theme='light'] .guide h3 {
  color: #1f2430;
}

:root[data-theme='light'] .guide :deep(code) {
  color: #6d28d9;
  background: rgba(31, 36, 48, 0.06);
}

:root[data-theme='light'] .guide figcaption {
  color: #6b7280;
}

:root[data-theme='light'] .guide img {
  border-color: rgba(31, 36, 48, 0.12);
}
</style>
