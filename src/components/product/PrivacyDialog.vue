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
const policy = computed(() => DOCUMENTS[locale.value].privacy)

const CONTACT_EMAIL = 'neopen.dev@gmail.com'

async function openContact(): Promise<void> {
  try {
    await openExternalLink(`mailto:${CONTACT_EMAIL}`)
  } catch (cause) {
    show(t('privacy.openMailFailed', { error: describeError(cause) }), 'danger')
  }
}
</script>

<template>
  <GlassDialog
    :open="open"
    :title="t('privacy.title')"
    :subtitle="t('privacy.subtitle')"
    icon="🔐"
    wide
    @update:open="emit('update:open', $event)"
  >
    <article class="policy">
      <!-- 内容来自内置多语言文案，不包含用户输入 -->
      <p class="policy__lead" v-html="policy.lead" />

      <section v-for="section in policy.sections" :key="section.title">
        <h3>{{ section.title }}</h3>
        <div v-html="section.html" />
      </section>

      <section>
        <h3>{{ policy.contactTitle }}</h3>
        <p>
          {{ policy.contactBefore
          }}<button type="button" class="policy__link" @click="openContact">
            {{ CONTACT_EMAIL }}
          </button>
          {{ policy.contactAfter }}
        </p>
      </section>

      <p class="policy__date">{{ policy.dateLine }}</p>
    </article>

    <template #footer>
      <AppButton variant="secondary" block @click="emit('update:open', false)">
        {{ t('privacy.acknowledge') }}
      </AppButton>
    </template>
  </GlassDialog>
</template>

<style scoped>
.policy {
  display: flex;
  flex-direction: column;
  gap: var(--hc-space-4);
  font-size: 12px;
  line-height: 1.75;
  color: #a9b0d4;
}

.policy__lead {
  padding-bottom: var(--hc-space-3);
  border-bottom: 1px solid rgba(255, 255, 255, 0.08);
  color: #c7cdf0;
}

.policy :deep(strong) {
  color: #eef2ff;
  font-weight: 600;
}

.policy h3 {
  margin-bottom: 4px;
  font-size: 13px;
  font-weight: 600;
  color: #eef2ff;
}

.policy :deep(p + p) {
  margin-top: 6px;
}

.policy :deep(ul) {
  margin: 4px 0 0;
  padding-left: 18px;
}

.policy :deep(li) {
  margin-top: 2px;
}

.policy :deep(li::marker) {
  color: #8b7cff;
}

.policy__link {
  padding: 0;
  font-size: inherit;
  color: #c4b5fd;
  background: none;
  border: none;
  text-decoration: underline;
  text-underline-offset: 2px;
}

.policy__link:hover {
  color: #e9d5ff;
}

.policy :deep(code) {
  padding: 1px 5px;
  font-size: 11px;
  color: #c4b5fd;
  background: rgba(124, 92, 255, 0.14);
  border-radius: 5px;
}

.policy__date {
  padding-top: var(--hc-space-3);
  border-top: 1px solid rgba(255, 255, 255, 0.08);
  font-size: 11px;
  color: #8d94bd;
}
</style>
