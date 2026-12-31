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

import { onBeforeUnmount, onMounted, ref } from 'vue'

import wordList from '@/data/bubbleWords.json'
import { useI18n } from '@/i18n'

interface Word {
  en: string
  zh: string
}

type Side = 'left' | 'right'

interface Bubble {
  id: number
  word: Word
  hue: number
  size: number
  /** 水平位置占视口宽度的比例（0–1），对应固定的侧边泳道 */
  left: number
  /** 所在泳道的横向坐标（像素） */
  laneX: number
  side: Side
  /** 爆开位置距视口顶部的距离（像素） */
  popY: number
  /** 上浮时的水平漂移量（像素） */
  drift: number
  fontSize: number
  /** 上浮时长（秒） */
  duration: number
  phase: 'rising' | 'popped'
}

const WORDS: readonly Word[] = wordList
const { locale } = useI18n()

/**
 * 气泡与爆开释义按界面语言互换方向：
 * 中文环境漂浮英文单词、爆开显示中文释义；英文环境漂浮中文词、爆开显示对应英文。
 */
function bubbleText(word: Word): string {
  return locale.value === 'zh-CN' ? word.en : word.zh
}

function translationText(word: Word): string {
  return locale.value === 'zh-CN' ? word.zh : word.en
}

/** 屏幕上最多同时存在的上升气泡数量（已爆开的不计入） */
const MAX_ACTIVE_BUBBLES = 5
/** 气泡上浮时长（秒），放慢节奏避免晃眼 */
const MIN_RISE_SECS = 9
const MAX_RISE_SECS = 15
/** 爆开后翻译停留时长 */
const POP_HOLD_MS = 3000
/**
 * 左右两侧交替冒泡的间隔：每次只冒出一个，严格按左、右、左、右的顺序。
 * 上升中的气泡最多同时保持 5 个，爆开后的翻译不计入该限制。
 */
const SPAWN_INTERVAL_MS = 3000
/** 屏幕左右两侧的安全边距（像素） */
const EDGE_PX = 36
/** 锁屏卡片半宽（240）加上阴影与呼吸空间，气泡只在两侧出现 */
const CARD_HALF_PX = 268
/** 单个气泡与翻译标签所需的横向占位（像素） */
const LANE_FOOTPRINT_PX = 120

interface Layout {
  leftLanes: number[]
  rightLanes: number[]
  targetCount: number
  viewportWidth: number
}

function randomInt(min: number, max: number): number {
  return Math.floor(Math.random() * (max - min + 1)) + min
}

function randomBetween(min: number, max: number): number {
  return Math.random() * (max - min) + min
}

/** 在锁屏卡片左右两侧划分互不重叠的泳道，避免气泡互相重叠或被卡片遮挡 */
function buildLayout(): Layout {
  const width = typeof window !== 'undefined' ? window.innerWidth : 1440
  const leftEdge = width / 2 - CARD_HALF_PX
  const rightEdge = width / 2 + CARD_HALF_PX
  const leftWidth = Math.max(0, leftEdge - EDGE_PX)
  const rightWidth = Math.max(0, width - EDGE_PX - rightEdge)
  const leftCap = Math.floor(leftWidth / LANE_FOOTPRINT_PX)
  const rightCap = Math.floor(rightWidth / LANE_FOOTPRINT_PX)
  const totalCap = leftCap + rightCap

  // 屏幕过窄放不下两侧时退回全宽均分，保证 5 个上升气泡的泳道
  if (totalCap < MAX_ACTIVE_BUBBLES) {
    const count = MAX_ACTIVE_BUBBLES
    const lanes = Array.from({ length: count }, (_, index) => ((index + 0.5) / count) * width)
    return {
      viewportWidth: width,
      targetCount: count,
      leftLanes: lanes.filter((_, index) => index % 2 === 0),
      rightLanes: lanes.filter((_, index) => index % 2 === 1),
    }
  }

  const target = MAX_ACTIVE_BUBBLES
  let leftCount = Math.round(target * (leftCap / totalCap))
  leftCount = Math.min(leftCap, Math.max(target - rightCap, leftCount))
  if (leftCount === 0 && leftCap > 0 && target > 1) leftCount = 1
  let rightCount = target - leftCount
  if (rightCount > rightCap) {
    rightCount = rightCap
    leftCount = target - rightCount
  }

  const leftLanes: number[] = []
  for (let index = 0; index < leftCount; index += 1) {
    leftLanes.push(EDGE_PX + ((index + 0.5) / leftCount) * leftWidth)
  }
  const rightLanes: number[] = []
  for (let index = 0; index < rightCount; index += 1) {
    rightLanes.push(rightEdge + ((index + 0.5) / rightCount) * rightWidth)
  }

  return { leftLanes, rightLanes, targetCount: target, viewportWidth: width }
}

let seq = 0
let layout: Layout = buildLayout()
let nextSide: Side = 'left'
let spawnTimer: number | undefined
const timers = new Set<number>()
const bubbles = ref<Bubble[]>([])

function later(fn: () => void, ms: number): void {
  const id = window.setTimeout(() => {
    timers.delete(id)
    fn()
  }, ms)
  timers.add(id)
}

function hueDistance(a: number, b: number): number {
  const diff = Math.abs(a - b)
  return Math.min(diff, 360 - diff)
}

/** 随机生成一个与屏上其他气泡差异明显的色相 */
function pickHue(): number {
  const used = bubbles.value.map((bubble) => bubble.hue)
  for (let attempt = 0; attempt < 16; attempt += 1) {
    const hue = randomInt(0, 359)
    if (used.every((other) => hueDistance(hue, other) >= 28)) return hue
  }
  return randomInt(0, 359)
}

function pickWord(): Word {
  const active = new Set(bubbles.value.map((bubble) => bubble.word.en))
  const pool = WORDS.filter((word) => !active.has(word.en))
  return pool[randomInt(0, pool.length - 1)]
}

function createBubble(laneX: number, side: Side): Bubble {
  const word = pickWord()
  const duration = randomBetween(MIN_RISE_SECS, MAX_RISE_SECS)
  const chinese = locale.value === 'zh-CN'
  const text = chinese ? word.en : word.zh
  const length = text.length
  // 词越长气泡越大，短词保持小巧；上限与泳道宽度匹配，避免相邻重叠
  const baseSize = chinese ? 56 + length * 6 : 64 + length * 5
  const size = Math.min(104, Math.max(72, baseSize + randomInt(-2, 2)))
  // 中文单字宽度约等于字号，英文按平均字宽折算；同时限制字号与气泡内可用宽度，保证单行完整显示
  const unitsPerChar = chinese ? 0.62 : 1.05
  const maxFontSize = chinese ? 24 : 22
  const minFontSize = chinese ? 10 : 12

  return {
    id: (seq += 1),
    word,
    hue: pickHue(),
    size,
    left: laneX / layout.viewportWidth,
    laneX,
    side,
    popY: randomInt(84, 140),
    drift: randomBetween(-12, 12),
    fontSize: Math.max(
      minFontSize,
      Math.round(Math.min(size * 0.24, (size * 0.86) / (length * unitsPerChar), maxFontSize)),
    ),
    duration,
    phase: 'rising',
  }
}

function spawnBubble(laneX: number, side: Side): void {
  const bubble = createBubble(laneX, side)
  bubbles.value.push(bubble)
  later(() => popBubble(bubble.id), bubble.duration * 1000)
}

/**
 * 每隔固定间隔在左右两侧交替冒出一个气泡。
 * 只有真正生成气泡后才切换到另一侧，确保实际冒泡顺序严格保持左、右、左、右。
 */
function spawnTick(): void {
  const rising = bubbles.value.filter((bubble) => bubble.phase === 'rising')
  if (rising.length >= MAX_ACTIVE_BUBBLES) return

  const side = nextSide
  const lanes = side === 'left' ? layout.leftLanes : layout.rightLanes
  if (lanes.length === 0) return

  const occupied = new Set(rising.map((bubble) => bubble.laneX))
  const freeLane = lanes.find((laneX) => !occupied.has(laneX))
  if (freeLane === undefined) return

  spawnBubble(freeLane, side)
  nextSide = side === 'left' ? 'right' : 'left'
}

function popBubble(id: number): void {
  const bubble = bubbles.value.find((item) => item.id === id)
  if (!bubble) return
  bubble.phase = 'popped'
  later(() => removeBubble(id), POP_HOLD_MS)
}

function removeBubble(id: number): void {
  bubbles.value = bubbles.value.filter((item) => item.id !== id)
}

function floatStyle(bubble: Bubble): Record<string, string> {
  return {
    left: `${(bubble.left * 100).toFixed(2)}%`,
    width: `${bubble.size}px`,
    height: `${bubble.size}px`,
    marginLeft: `${-bubble.size / 2}px`,
    '--rise-duration': `${bubble.duration.toFixed(2)}s`,
    '--rest-y': `${bubble.popY + bubble.size / 2}px`,
    '--drift': `${bubble.drift}px`,
  }
}

function surfaceStyle(bubble: Bubble): Record<string, string> {
  const { hue } = bubble
  return {
    // 通透的皂泡质感：顶部高光、底部反光与极淡的主体色，透出背景
    background: [
      `radial-gradient(circle at 30% 24%, hsla(${hue}, 100%, 96%, 0.72) 0%,`,
      `hsla(${hue}, 95%, 84%, 0.28) 18%, transparent 42%),`,
      `radial-gradient(circle at 70% 80%, hsla(${hue}, 95%, 74%, 0.22), transparent 52%),`,
      `linear-gradient(155deg, hsla(${hue}, 90%, 72%, 0.16), hsla(${hue}, 85%, 52%, 0.07))`,
    ].join(' '),
    borderColor: `hsla(${hue}, 100%, 90%, 0.38)`,
    boxShadow: [
      `0 0 30px hsla(${hue}, 95%, 68%, 0.24)`,
      `0 0 64px hsla(${hue}, 90%, 60%, 0.12)`,
      `inset 0 2px 10px hsla(${hue}, 100%, 94%, 0.22)`,
      `inset 0 -10px 22px hsla(${hue}, 85%, 55%, 0.12)`,
    ].join(', '),
  }
}

function popStyle(bubble: Bubble): Record<string, string> {
  return {
    left: `${(bubble.left * 100).toFixed(2)}%`,
    top: `${bubble.popY}px`,
    '--burst-size': `${bubble.size}px`,
    '--hue': String(bubble.hue),
  }
}

function translationStyle(bubble: Bubble): Record<string, string> {
  const { hue } = bubble
  return {
    color: `hsl(${hue}, 100%, 96%)`,
    borderColor: `hsla(${hue}, 95%, 80%, 0.45)`,
    background: `linear-gradient(160deg, hsla(${hue}, 70%, 42%, 0.32), hsla(${hue}, 65%, 30%, 0.24))`,
    boxShadow: `0 0 22px hsla(${hue}, 90%, 62%, 0.28), inset 0 1px 8px hsla(${hue}, 100%, 92%, 0.18)`,
  }
}

onMounted(() => {
  layout = buildLayout()
  spawnTick()
  spawnTimer = window.setInterval(spawnTick, SPAWN_INTERVAL_MS)
})

onBeforeUnmount(() => {
  if (spawnTimer) window.clearInterval(spawnTimer)
  spawnTimer = undefined
  timers.forEach((id) => window.clearTimeout(id))
  timers.clear()
})
</script>

<template>
  <div class="lock-bubbles" aria-hidden="true">
    <template v-for="bubble in bubbles" :key="bubble.id">
      <div v-if="bubble.phase === 'rising'" class="bubble-float" :style="floatStyle(bubble)">
        <div class="bubble-rise">
          <div class="bubble" :style="surfaceStyle(bubble)">
            <span class="bubble__word" :style="{ fontSize: `${bubble.fontSize}px` }">
              {{ bubbleText(bubble.word) }}
            </span>
          </div>
        </div>
      </div>

      <div v-else class="bubble-pop" :style="popStyle(bubble)">
        <span class="bubble-burst" />
        <span
          class="bubble-translation"
          :class="{ 'bubble-translation--en': locale !== 'zh-CN' }"
          :style="translationStyle(bubble)"
        >
          {{ translationText(bubble.word) }}
        </span>
      </div>
    </template>
  </div>
</template>

<style scoped>
.lock-bubbles {
  position: fixed;
  inset: 0;
  z-index: 1;
  overflow: hidden;
  pointer-events: none;
}

.bubble-float {
  position: absolute;
  bottom: 0;
}

.bubble-rise {
  width: 100%;
  height: 100%;
  animation: bubble-rise var(--rise-duration) linear forwards;
  will-change: transform, opacity;
}

@keyframes bubble-rise {
  0% {
    opacity: 0;
    transform: translate3d(0, 0, 0);
  }

  7% {
    opacity: 1;
  }

  88% {
    opacity: 1;
  }

  100% {
    opacity: 0.9;
    transform: translate3d(var(--drift), calc(-100vh + var(--rest-y)), 0);
  }
}

.bubble {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: center;
  width: 100%;
  height: 100%;
  overflow: hidden;
  border: 1px solid;
  border-radius: 50%;
  backdrop-filter: blur(3px) saturate(120%);
  animation: bubble-sway 2.8s ease-in-out infinite alternate;
}

/* 左上角弧形高光，模拟皂泡薄膜反光 */
.bubble::before {
  position: absolute;
  top: 12%;
  left: 16%;
  width: 30%;
  height: 18%;
  content: '';
  background: radial-gradient(ellipse at center, rgba(255, 255, 255, 0.82), transparent 70%);
  border-radius: 50%;
  filter: blur(1.5px);
  transform: rotate(-28deg);
  pointer-events: none;
}

/* 右下角细小反光点与底部柔光 */
.bubble::after {
  position: absolute;
  right: 18%;
  bottom: 18%;
  width: 12%;
  height: 12%;
  content: '';
  background: radial-gradient(circle, rgba(255, 255, 255, 0.65), transparent 70%);
  border-radius: 50%;
  filter: blur(1px);
  pointer-events: none;
}

@keyframes bubble-sway {
  from {
    transform: translateX(-4px) rotate(-1.5deg);
  }

  to {
    transform: translateX(4px) rotate(1.5deg);
  }
}

.bubble__word {
  position: relative;
  z-index: 1;
  max-width: 88%;
  font-weight: 700;
  letter-spacing: 0.01em;
  color: rgba(255, 255, 255, 0.94);
  text-align: center;
  text-shadow:
    0 1px 6px rgba(8, 12, 30, 0.78),
    0 0 14px rgba(255, 255, 255, 0.28);
  white-space: nowrap;
  overflow-wrap: normal;
}

.bubble-pop {
  position: absolute;
  width: 0;
  height: 0;
  transform: translate(-50%, -50%);
}

.bubble-burst {
  position: absolute;
  top: 0;
  left: 0;
  width: var(--burst-size);
  height: var(--burst-size);
  border-radius: 50%;
  background: radial-gradient(
    circle,
    hsla(var(--hue), 100%, 90%, 0.85) 0%,
    hsla(var(--hue), 90%, 70%, 0.35) 42%,
    hsla(var(--hue), 90%, 70%, 0) 68%
  );
  border: 2px solid hsla(var(--hue), 100%, 86%, 0.75);
  transform: translate(-50%, -50%) scale(0.45);
  animation: bubble-burst 0.55s ease-out forwards;
}

@keyframes bubble-burst {
  0% {
    opacity: 0.95;
    transform: translate(-50%, -50%) scale(0.45);
  }

  100% {
    opacity: 0;
    transform: translate(-50%, -50%) scale(1.65);
  }
}

.bubble-translation {
  position: absolute;
  top: 0;
  left: 0;
  padding: 6px 14px;
  font-size: 14px;
  font-weight: 700;
  line-height: 1.3;
  white-space: nowrap;
  border: 1px solid;
  border-radius: 999px;
  backdrop-filter: blur(10px) saturate(130%);
  transform: translate(-50%, -50%);
  animation: bubble-translation 3s ease forwards;
}

/* 英文释义较长，略微缩小字号避免标签横向超出泳道 */
.bubble-translation--en {
  padding: 6px 12px;
  font-size: 13px;
}

@keyframes bubble-translation {
  0% {
    opacity: 0;
    transform: translate(-50%, -50%) scale(0.7);
  }

  10% {
    opacity: 1;
    transform: translate(-50%, -50%) scale(1.06);
  }

  18% {
    transform: translate(-50%, -50%) scale(1);
  }

  86% {
    opacity: 1;
    transform: translate(-50%, -50%) scale(1);
  }

  100% {
    opacity: 0;
    transform: translate(-50%, -62%) scale(0.96);
  }
}

@media (prefers-reduced-motion: reduce) {
  .bubble {
    animation: none;
  }
}
</style>
