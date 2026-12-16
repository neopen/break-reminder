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

const EFFECTIVE_DATE = '2026-11-30'
const CONTACT_EMAIL = 'neopen.dev@gmail.com'

async function openContact(): Promise<void> {
  try {
    await openExternalLink(`mailto:${CONTACT_EMAIL}`)
  } catch (cause) {
    show(`打开邮件客户端失败：${describeError(cause)}`, 'danger')
  }
}
</script>

<template>
  <GlassDialog
    :open="open"
    title="服务条款"
    subtitle="Breakly · 别坐了"
    icon="📄"
    wide
    @update:open="emit('update:open', $event)"
  >
    <article class="terms">
      <p class="terms__lead">
        使用
        Breakly（别坐了）前，请阅读以下条款。下载、安装或继续使用本应用，即表示你已理解并同意这些约定。
      </p>

      <section>
        <h3>1. 服务说明</h3>
        <p>
          Breakly
          是一款运行在你本机的久坐提醒工具，按照你设置的间隔弹出休息提醒、记录活动统计。应用不提供云端账户，也不提供任何在线服务依赖。
        </p>
      </section>

      <section>
        <h3>2. 使用许可</h3>
        <p>
          我们授予你个人的、不可转让的、非排他的使用许可，可在你自己的设备上安装和使用本应用。应用源码以开源许可发布，源码的使用与分发以仓库中的开源许可协议为准。
        </p>
      </section>

      <section>
        <h3>3. 用户责任</h3>
        <ul>
          <li>请根据自身身体状况合理设置提醒间隔与休息时长；</li>
          <li>不得将本应用用于违反法律法规或侵害他人权益的用途；</li>
          <li>不得对应用进行反向工程以绕过强制休息等安全限制，法律法规另有规定的除外；</li>
          <li>请自行备份重要的本地数据，卸载或清除应用数据可能导致配置与统计丢失。</li>
        </ul>
      </section>

      <section>
        <h3>4. 健康提示声明</h3>
        <p>
          应用中的提醒、动作演示与统计仅用于帮助养成活动习惯，
          <strong>不构成任何医疗建议、诊断或治疗方案</strong
          >。如有健康问题或身体不适，请及时咨询专业医生。
        </p>
      </section>

      <section>
        <h3>5. 免责与责任限制</h3>
        <p>
          应用按「现状」提供。我们会尽力保证功能稳定，但不对因使用或无法使用本应用造成的间接损失承担责任，包括但不限于提醒未触发、系统休眠或第三方软件干扰导致的漏报。
        </p>
      </section>

      <section>
        <h3>6. 条款变更</h3>
        <p>
          服务条款可能随功能调整而更新。重大变更会通过应用版本说明或在应用内提示。更新后继续使用即视为接受新的条款。
        </p>
      </section>

      <section>
        <h3>7. 联系我们</h3>
        <p>
          如对本条款有任何疑问，可通过邮件
          <button type="button" class="terms__link" @click="openContact">
            {{ CONTACT_EMAIL }}
          </button>
          或通过应用「系统与统计 → 帮助与反馈」中的「功能反馈」与我们联系。
        </p>
      </section>

      <p class="terms__date">生效日期：{{ EFFECTIVE_DATE }}</p>
    </article>

    <template #footer>
      <AppButton variant="secondary" block @click="emit('update:open', false)">
        我知道了
      </AppButton>
    </template>
  </GlassDialog>
</template>

<style scoped>
.terms {
  display: flex;
  flex-direction: column;
  gap: var(--hc-space-4);
  font-size: 12px;
  line-height: 1.75;
  color: #a9b0d4;
}

.terms__lead {
  padding-bottom: var(--hc-space-3);
  border-bottom: 1px solid rgba(255, 255, 255, 0.08);
  color: #c7cdf0;
}

.terms strong {
  color: #eef2ff;
  font-weight: 600;
}

.terms h3 {
  margin-bottom: 4px;
  font-size: 13px;
  font-weight: 600;
  color: #eef2ff;
}

.terms p + p {
  margin-top: 6px;
}

.terms ul {
  margin: 4px 0 0;
  padding-left: 18px;
}

.terms li {
  margin-top: 2px;
}

.terms li::marker {
  color: #8b7cff;
}

.terms__link {
  padding: 0;
  font-size: inherit;
  color: #c4b5fd;
  background: none;
  border: none;
  text-decoration: underline;
  text-underline-offset: 2px;
}

.terms__link:hover {
  color: #e9d5ff;
}

.terms__date {
  padding-top: var(--hc-space-3);
  border-top: 1px solid rgba(255, 255, 255, 0.08);
  font-size: 11px;
  color: #8d94bd;
}
</style>
