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

import mainShot from '@/assets/guide/main.jpg'
import settingsShot from '@/assets/guide/settings.jpg'
import AppButton from '@/components/AppButton.vue'
import GlassDialog from '@/components/ui/GlassDialog.vue'

defineProps<{ open: boolean }>()
const emit = defineEmits<{ (event: 'update:open', value: boolean): void }>()
</script>

<template>
  <GlassDialog
    :open="open"
    title="使用说明"
    subtitle="别坐了 · 5 分钟上手"
    icon="📖"
    wide
    @update:open="emit('update:open', $event)"
  >
    <article class="guide">
      <section>
        <h3>1. 快速开始</h3>
        <ol>
          <li>打开应用后，主界面的圆环就是下次提醒的倒计时。</li>
          <li>点击圆环开始提醒，再次点击可以暂停。</li>
          <li>时间到后会按「提醒方式」弹出通知，或直接进入全屏休息。</li>
        </ol>
      </section>

      <section>
        <h3>2. 看懂主界面</h3>
        <ul>
          <li>圆环中间的<strong>数字</strong>：距离下次提醒还有多少分钟；下方显示具体时刻。</li>
          <li>右上角<strong>今日 / 连续</strong>：今天完成的活动次数、连续打卡天数。</li>
          <li>
            圆环下方按钮：<strong>稍后 5 / 10 / 30 分</strong
            >、<strong>跳过本次</strong>、<strong>今天不再提醒</strong>。
          </li>
        </ul>
        <figure>
          <img :src="mainShot" alt="主界面：圆环倒计时与快捷操作" />
          <figcaption>主界面：圆环显示剩余时间，下方是常用快捷操作。</figcaption>
        </figure>
      </section>

      <section>
        <h3>3. 调整提醒节奏</h3>
        <p>
          把鼠标移到圆环上，两侧会出现 6
          个参数卡片：<strong>提醒间隔、休息时长、工作时段、提醒方式、提示声音、免打扰</strong>。点开任意一张修改，保存后立即生效。
        </p>
      </section>

      <section>
        <h3>4. 休息提醒怎么用</h3>
        <ul>
          <li>「提醒方式」选择锁屏时，会全屏倒计时并演示起身动作。</li>
          <li>
            开启<strong>强制锁屏</strong>后，休息期间不能推迟或跳过；关闭后可点「稍后提醒」「跳过本次」。
          </li>
          <li>倒计时结束会自动记一次活动；提前关掉窗口不计入打卡。</li>
        </ul>
      </section>

      <section>
        <h3>5. 托盘与关闭窗口</h3>
        <ul>
          <li>
            点窗口关闭按钮只是<strong>隐藏到托盘</strong>，提醒继续运行；右键托盘图标可依次使用：显示主窗口、开始
            / 停止提醒、暂停 30 分钟、今天不再提醒、跳过本次、立即休息、稍后提醒、退出应用。
          </li>
          <li>
            <strong>暂停 30 分钟</strong>：保留当前剩余时间，整体顺延 30
            分钟；暂停期间重复点击不会叠加。
          </li>
          <li><strong>稍后提醒</strong>：从现在起重新计时，适合「这次先忙完」。</li>
        </ul>
      </section>

      <section>
        <h3>6. 系统与统计</h3>
        <p>
          点右上角齿轮进入「系统与统计」：开机启动（安装版生效）、自启动提醒、系统锁屏、智能免打扰、外观主题、今日数据与重置、功能反馈和诊断信息都在这里。
        </p>
        <figure>
          <img :src="settingsShot" alt="系统与统计面板" />
          <figcaption>「系统与统计」：开关类设置与今日数据集中在此。</figcaption>
        </figure>
      </section>

      <section>
        <h3>7. 常见问题</h3>
        <ul>
          <li>
            <strong>关掉窗口还会提醒吗？</strong
            >会，程序仍在托盘运行；要彻底停止请右键托盘图标选择「退出应用」。
          </li>
          <li>
            <strong>系统锁屏或合盖休眠会打断休息吗？</strong
            >不会，解锁后继续剩余时间，倒计时结束照常计入打卡。
          </li>
          <li>
            <strong>数据存在哪里？</strong
            >只保存在本机的应用数据目录（<code>config.json</code>、<code>stats.json</code>），不会上传云端，卸载即删除。
          </li>
          <li>
            <strong>想开机就自动提醒？</strong
            >在「系统与统计」中同时打开「开机启动」和「自启动提醒」。
          </li>
        </ul>
      </section>
    </article>

    <template #footer>
      <AppButton variant="secondary" block @click="emit('update:open', false)">
        开始使用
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

.guide strong {
  color: #eef2ff;
  font-weight: 600;
}

.guide h3 {
  margin-bottom: 4px;
  font-size: 13px;
  font-weight: 600;
  color: #eef2ff;
}

.guide ol,
.guide ul {
  margin: 0;
  padding-left: 18px;
}

.guide li {
  margin-top: 2px;
}

.guide li::marker {
  color: #8b7cff;
}

.guide code {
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

:root[data-theme='light'] .guide strong,
:root[data-theme='light'] .guide h3 {
  color: #1f2430;
}

:root[data-theme='light'] .guide code {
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
