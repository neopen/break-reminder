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

import mocapJson from '../../../assets/mocap/routine.json'

// 动作数据：CMU Graphics Lab Motion Capture Database
// 早操流程：42_01 伸展 / 141_16 挥手 / 14_20 扩胸 / 02_06 弯腰 /
// 144_11 侧弓步 / 14_06 开合跳、深蹲、原地跑 / 36_02 转身
// 九段统一归一化并交叉淡化拼接

type MocapData = { fps: number; joints: string[]; frames: number[][] }
type Pose = { d: string; hx: number; hy: number }

const data = mocapJson as MocapData
const jointIndex = new Map(data.joints.map((name, index) => [name, index]))

/** 骨骼连接关系：CMU 骨架子集 */
const BONES: readonly (readonly [string, string])[] = [
  ['Hips', 'Spine'],
  ['Spine', 'Spine1'],
  ['Spine1', 'Neck'],
  ['Neck', 'Head'],
  ['Spine1', 'LeftShoulder'],
  ['LeftShoulder', 'LeftArm'],
  ['LeftArm', 'LeftForeArm'],
  ['LeftForeArm', 'LeftHand'],
  ['Spine1', 'RightShoulder'],
  ['RightShoulder', 'RightArm'],
  ['RightArm', 'RightForeArm'],
  ['RightForeArm', 'RightHand'],
  ['Hips', 'LeftUpLeg'],
  ['LeftUpLeg', 'LeftLeg'],
  ['LeftLeg', 'LeftFoot'],
  ['Hips', 'RightUpLeg'],
  ['RightUpLeg', 'RightLeg'],
  ['RightLeg', 'RightFoot'],
]

const left = ref<Pose>({ d: '', hx: 0, hy: 0 })
const right = ref<Pose>({ d: '', hx: 0, hy: 0 })

const reduceMotion =
  typeof window !== 'undefined' && window.matchMedia('(prefers-reduced-motion: reduce)').matches

const FRAME_COUNT = data.frames.length
// 数据已在转换阶段做过首尾交叉淡化，直接顺序循环
const LOOP_SECONDS = FRAME_COUNT / data.fps
// 左右错开约 1/5 个循环
const PHASE_OFFSET = LOOP_SECONDS * 0.2

let raf = 0
let start = 0

function joint(name: string): number {
  return jointIndex.get(name) ?? 0
}

function buildPose(seconds: number): Pose {
  const pos = ((seconds % LOOP_SECONDS) + LOOP_SECONDS) % LOOP_SECONDS
  const framePos = pos * data.fps
  const i0 = Math.floor(framePos) % FRAME_COUNT
  const i1 = (i0 + 1) % FRAME_COUNT
  const f = framePos - Math.floor(framePos)
  const a = data.frames[i0]
  const b = data.frames[i1]

  const px = (name: string): number => {
    const offset = joint(name) * 2
    return a[offset] + (b[offset] - a[offset]) * f
  }
  const py = (name: string): number => {
    const offset = joint(name) * 2 + 1
    return a[offset] + (b[offset] - a[offset]) * f
  }

  const parts: string[] = []
  for (const [from, to] of BONES) {
    parts.push(
      `M${px(from).toFixed(1)} ${py(from).toFixed(1)}L${px(to).toFixed(1)} ${py(to).toFixed(1)}`,
    )
  }
  return { d: parts.join(''), hx: px('Head'), hy: py('Head') }
}

function render(seconds: number): void {
  left.value = buildPose(seconds)
  right.value = buildPose(seconds + PHASE_OFFSET)
}

function frame(now: number): void {
  render((now - start) / 1000)
  raf = requestAnimationFrame(frame)
}

onMounted(() => {
  if (reduceMotion) {
    render(LOOP_SECONDS * 0.35)
    return
  }

  start = performance.now()
  raf = requestAnimationFrame(frame)
})

onBeforeUnmount(() => {
  if (raf) cancelAnimationFrame(raf)
  raf = 0
})
</script>

<template>
  <div class="lock-backdrop lock-backdrop--left" aria-hidden="true">
    <div class="lock-mocap">
      <svg
        class="lock-mocap__svg"
        viewBox="5 260 390 420"
        preserveAspectRatio="xMidYMid meet"
        aria-hidden="true"
      >
        <path class="mocap-bones" :d="left.d" />
        <circle class="mocap-head" :cx="left.hx" :cy="left.hy" r="13" />
      </svg>
    </div>
  </div>
  <div class="lock-backdrop lock-backdrop--right" aria-hidden="true">
    <div class="lock-mocap">
      <svg
        class="lock-mocap__svg"
        viewBox="5 260 390 420"
        preserveAspectRatio="xMidYMid meet"
        aria-hidden="true"
      >
        <path class="mocap-bones" :d="right.d" />
        <circle class="mocap-head" :cx="right.hx" :cy="right.hy" r="13" />
      </svg>
    </div>
  </div>
</template>
