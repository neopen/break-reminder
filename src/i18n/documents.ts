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

import type { Locale } from './index'

export interface LegalSection {
  title: string
  /** 静态可信的富文本内容，仅来自本文件，不接收用户输入 */
  html: string
}

export interface LegalDocument {
  lead: string
  sections: LegalSection[]
  contactTitle: string
  contactBefore: string
  contactAfter: string
  dateLine: string
}

export interface GuideSection {
  title: string
  html: string
  figure?: 'main' | 'settings'
  figureAlt?: string
  figureCaption?: string
}

export interface GuideDocument {
  sections: GuideSection[]
}

export interface ShareDocument {
  lines: string[]
}

export interface DocumentSet {
  privacy: LegalDocument
  terms: LegalDocument
  guide: GuideDocument
  share: ShareDocument
}

const zhCN: DocumentSet = {
  privacy: {
    lead: '感谢使用 Breakly（别坐了）。本承诺说明应用在你使用过程中如何处理信息。核心原则很简单：<strong>你的设置和打卡数据只保存在本机，不会收集或上传。</strong>',
    sections: [
      {
        title: '1. 处理的信息',
        html: `<p>应用仅在本机处理以下数据，用于提供提醒与统计功能：</p>
          <ul>
            <li>提醒设置：提醒间隔、休息时长、工作时段、免打扰时段、提醒方式、声音开关等；</li>
            <li>活动统计：每日与每周的活动次数、连续打卡天数；</li>
            <li>系统偏好：开机启动、自启动提醒、系统锁屏等开关状态。</li>
          </ul>
          <p><strong>不收集</strong>姓名、账号、手机号、位置、通讯录、剪贴板、设备标识、使用行为分析或任何可识别个人身份的信息，也不包含广告或第三方统计 SDK。</p>`,
      },
      {
        title: '2. 数据存储与删除',
        html: '<p>上述数据保存在你电脑的本地应用数据目录（<code>config.json</code> 与 <code>stats.json</code>），不会同步到云端。卸载应用或手动清除应用数据后，相关记录即被删除。</p>',
      },
      {
        title: '3. 网络访问',
        html: `<p>应用仅在以下场景访问网络，且不会附带你的设置或打卡数据：</p>
          <ul>
            <li>检查更新：访问 GitHub Releases 获取版本信息；</li>
            <li>在线反馈、关于我、在线工具：通过系统默认浏览器打开对应网页；</li>
            <li>发送邮件：调用系统默认邮件客户端，邮件内容由你自行决定。</li>
          </ul>`,
      },
      {
        title: '4. 系统权限',
        html: `<ul>
            <li>通知：仅在桌面通知模式下请求，用于弹出休息提醒；</li>
            <li>开机启动：可在「系统与统计」中随时关闭；</li>
            <li>全局键盘拦截：仅在锁屏休息窗口期间启用，用于防止跳过强制休息；</li>
            <li>系统锁屏：仅在你开启「系统锁屏」后，于休息结束时调用系统锁屏。</li>
          </ul>
          <p>所有权限均只在对应功能启用时使用。</p>`,
      },
      {
        title: '5. 第三方服务',
        html: '<p>应用可能通过 GitHub 提供版本更新与问题反馈，通过系统通知服务展示提醒，通过系统邮件客户端发送反馈。这些服务由相应提供方运营，适用其各自的隐私政策。</p>',
      },
      {
        title: '6. 数据安全',
        html: '<p>数据保存在本机，应用不会建立云端账户。请妥善保护你的系统账户与设备安全；共享电脑上的本地数据可能被其他使用者看到。</p>',
      },
      {
        title: '7. 未成年人',
        html: '<p>本应用不面向未成年人单独收集个人信息，也不会主动收集任何个人身份信息。</p>',
      },
      {
        title: '8. 承诺更新',
        html: '<p>隐私承诺可能随功能更新而调整。重大变更会通过应用版本说明或在应用内提示。继续使用即表示你接受更新后的承诺。</p>',
      },
    ],
    contactTitle: '9. 联系我',
    contactBefore: '如对本承诺有任何疑问，可通过邮件 ',
    contactAfter: ' 或通过应用「系统与统计 → 帮助与反馈」中的「功能反馈」与我联系。',
    dateLine: '生效日期：2026-11-21',
  },
  terms: {
    lead: '使用 Breakly（别坐了）前，请阅读以下条款。下载、安装或继续使用本应用，即表示你已理解并同意这些约定。',
    sections: [
      {
        title: '1. 服务说明',
        html: '<p>Breakly 是一款运行在你本机的久坐提醒工具，按照你设置的间隔弹出休息提醒、记录活动统计。应用不提供云端账户，也不提供任何在线服务依赖。</p>',
      },
      {
        title: '2. 使用许可',
        html: '<p>授予你个人的、不可转让的、非排他的使用许可，可在你自己的设备上安装和使用本应用。应用源码以开源许可发布，源码的使用与分发以仓库中的开源许可协议为准。</p>',
      },
      {
        title: '3. 用户责任',
        html: `<ul>
            <li>请根据自身身体状况合理设置提醒间隔与休息时长；</li>
            <li>不得将本应用用于违反法律法规或侵害他人权益的用途；</li>
            <li>不得对应用进行反向工程以绕过强制休息等安全限制，法律法规另有规定的除外；</li>
            <li>请自行备份重要的本地数据，卸载或清除应用数据可能导致配置与统计丢失。</li>
          </ul>`,
      },
      {
        title: '4. 健康提示声明',
        html: '<p>应用中的提醒、动作演示与统计仅用于帮助养成活动习惯，<strong>不构成任何医疗建议、诊断或治疗方案</strong>。如有健康问题或身体不适，请及时咨询专业医生。</p>',
      },
      {
        title: '5. 免责与责任限制',
        html: '<p>应用按「现状」提供。我会尽力保证功能稳定，但不对因使用或无法使用本应用造成的间接损失承担责任，包括但不限于提醒未触发、系统休眠或第三方软件干扰导致的漏报。</p>',
      },
      {
        title: '6. 条款变更',
        html: '<p>服务条款可能随功能调整而更新。重大变更会通过应用版本说明或在应用内提示。更新后继续使用即视为接受新的条款。</p>',
      },
    ],
    contactTitle: '7. 联系我',
    contactBefore: '如对本条款有任何疑问，可通过邮件 ',
    contactAfter: ' 或通过应用「系统与统计 → 帮助与反馈」中的「功能反馈」与我联系。',
    dateLine: '生效日期：2026-11-30',
  },
  guide: {
    sections: [
      {
        title: '1. 快速开始',
        html: `<ol>
            <li>打开应用后，主界面的圆环就是下次提醒的倒计时。</li>
            <li>点击圆环开始提醒，再次点击可以暂停。</li>
            <li>时间到后会按「提醒方式」弹出通知，或直接进入全屏休息。</li>
          </ol>`,
      },
      {
        title: '2. 看懂主界面',
        html: `<ul>
            <li>圆环中间的<strong>数字</strong>：距离下次提醒还有多少分钟；下方显示具体时刻。</li>
            <li>右上角<strong>今日 / 连续</strong>：今天完成的活动次数、连续打卡天数。</li>
            <li>圆环下方按钮：<strong>稍后 5 / 10 / 30 分</strong>、<strong>跳过本次</strong>、<strong>今天不再提醒</strong>。</li>
          </ul>`,
        figure: 'main',
        figureAlt: '主界面：圆环倒计时与快捷操作',
        figureCaption: '主界面：圆环显示剩余时间，下方是常用快捷操作。',
      },
      {
        title: '3. 调整提醒节奏',
        html: '<p>把鼠标移到圆环上，两侧会出现 6 个参数卡片：<strong>提醒间隔、休息时长、工作时段、提醒方式、提示声音、免打扰</strong>。点开任意一张修改，保存后立即生效。</p>',
      },
      {
        title: '4. 休息提醒怎么用',
        html: `<ul>
            <li>「提醒方式」选择锁屏时，会全屏倒计时并演示起身动作。</li>
            <li>开启<strong>强制锁屏</strong>后，休息期间不能推迟或跳过；关闭后可点「稍后提醒」「跳过本次」。</li>
            <li>倒计时结束会自动记一次活动；提前关掉窗口不计入打卡。</li>
          </ul>`,
      },
      {
        title: '5. 托盘与关闭窗口',
        html: `<ul>
            <li>点窗口关闭按钮只是<strong>隐藏到托盘</strong>，提醒继续运行；右键托盘图标可依次使用：显示主窗口、开始 / 停止提醒、暂停 30 分钟、今天不再提醒、跳过本次、立即休息、稍后提醒、退出应用。</li>
            <li><strong>暂停 30 分钟</strong>：保留当前剩余时间，整体顺延 30 分钟；暂停期间重复点击不会叠加。</li>
            <li><strong>稍后提醒</strong>：从现在起重新计时，适合「这次先忙完」。</li>
          </ul>`,
      },
      {
        title: '6. 系统与统计',
        html: '<p>点右上角齿轮进入「系统与统计」：开机启动（安装版生效）、自启动提醒、系统锁屏、智能免打扰、外观主题、界面语言、今日数据与重置、功能反馈和诊断信息都在这里。</p>',
        figure: 'settings',
        figureAlt: '系统与统计面板',
        figureCaption: '「系统与统计」：开关类设置与今日数据集中在此。',
      },
      {
        title: '7. 常见问题',
        html: `<ul>
            <li><strong>关掉窗口还会提醒吗？</strong>会，程序仍在托盘运行；要彻底停止请右键托盘图标选择「退出应用」。</li>
            <li><strong>系统锁屏或合盖休眠会打断休息吗？</strong>不会，解锁后继续剩余时间，倒计时结束照常计入打卡。</li>
            <li><strong>数据存在哪里？</strong>只保存在本机的应用数据目录（<code>config.json</code>、<code>stats.json</code>），不会上传云端，卸载即删除。</li>
            <li><strong>想开机就自动提醒？</strong>在「系统与统计」中同时打开「开机启动」和「自启动提醒」。</li>
          </ul>`,
      },
    ],
  },
  share: {
    lines: [
      '推荐一个免费久坐提醒工具「别坐了」（Breakly）：到点提醒你起身活动，自动记录每天的休息次数和连续打卡天数。',
      'Windows、macOS、Linux 都能用，无需注册，数据只保存在本机。',
      '官网：{site}',
    ],
  },
}

const enUS: DocumentSet = {
  privacy: {
    lead: 'Thank you for using Breakly. This commitment explains how the app handles information while you use it. The core principle is simple: <strong>your settings and activity data stay on this device and are never collected or uploaded.</strong>',
    sections: [
      {
        title: '1. Information processed',
        html: `<p>The app processes the following data only on this device to provide reminders and statistics:</p>
          <ul>
            <li>Reminder settings: interval, break length, work hours, do-not-disturb periods, reminder mode, sound toggles, and more;</li>
            <li>Activity statistics: daily and weekly activity counts and streak days;</li>
            <li>System preferences: launch at login, auto-start reminders, system lock, and similar toggles.</li>
          </ul>
          <p><strong>No</strong> name, account, phone number, location, contacts, clipboard, device identifiers, usage analytics, or any personally identifiable information is collected. There are no ads or third-party analytics SDKs either.</p>`,
      },
      {
        title: '2. Data storage and deletion',
        html: '<p>This data is stored in the local app data directory on your computer (<code>config.json</code> and <code>stats.json</code>) and is never synced to the cloud. Uninstalling the app or manually clearing its data deletes these records.</p>',
      },
      {
        title: '3. Network access',
        html: `<p>The app accesses the network only in the following cases, and never includes your settings or activity data:</p>
          <ul>
            <li>Update checks: access GitHub Releases for version information;</li>
            <li>Online feedback, About me, Online tools: open the relevant page in your default browser;</li>
            <li>Sending email: open your default email client with content you choose.</li>
          </ul>`,
      },
      {
        title: '4. System permissions',
        html: `<ul>
            <li>Notifications: requested only in desktop notification mode to show break reminders;</li>
            <li>Launch at login: can be turned off at any time in System &amp; stats;</li>
            <li>Global keyboard blocking: enabled only while the lock-screen break window is open to prevent skipping a forced break;</li>
            <li>System lock: locks your computer when a break ends, only if you enable Lock system.</li>
          </ul>
          <p>Permissions are used only when their corresponding features are enabled.</p>`,
      },
      {
        title: '5. Third-party services',
        html: '<p>The app may use GitHub for version updates and issue feedback, system notification services to show reminders, and your system email client to send feedback. These services are operated by their respective providers under their own privacy policies.</p>',
      },
      {
        title: '6. Data security',
        html: '<p>Data stays on this device and the app does not create cloud accounts. Please keep your system account and device secure; local data on a shared computer may be visible to other users.</p>',
      },
      {
        title: '7. Minors',
        html: '<p>The app does not knowingly collect personal information from minors and does not actively collect any personally identifiable information.</p>',
      },
      {
        title: '8. Policy updates',
        html: '<p>This privacy commitment may change as features are updated. Significant changes will be noted in release notes or inside the app. Continuing to use the app means you accept the updated commitment.</p>',
      },
    ],
    contactTitle: '9. Contact me',
    contactBefore: 'If you have any questions about this commitment, email ',
    contactAfter: ' or use Feedback under System &amp; stats → Help &amp; feedback in the app.',
    dateLine: 'Effective date: November 21, 2026',
  },
  terms: {
    lead: 'Please read the following terms before using Breakly. By downloading, installing, or continuing to use the app, you confirm that you understand and agree to these terms.',
    sections: [
      {
        title: '1. Service description',
        html: '<p>Breakly is a sedentary reminder tool that runs on your device, showing break reminders at your chosen interval and recording activity statistics. The app provides no cloud account and does not depend on any online service.</p>',
      },
      {
        title: '2. License',
        html: '<p>You are granted a personal, non-transferable, non-exclusive license to install and use the app on your own devices. The source code is released under an open-source license; use and distribution of the source are governed by the license in the repository.</p>',
      },
      {
        title: '3. User responsibilities',
        html: `<ul>
            <li>Set the reminder interval and break length sensibly for your own health;</li>
            <li>Do not use the app for unlawful purposes or to infringe the rights of others;</li>
            <li>Do not reverse engineer the app to bypass safety limits such as forced breaks, except where law permits;</li>
            <li>Back up important local data yourself; uninstalling or clearing app data may lose your settings and statistics.</li>
          </ul>`,
      },
      {
        title: '4. Health disclaimer',
        html: '<p>Reminders, motion demonstrations, and statistics are intended only to help build an active habit and <strong>do not constitute medical advice, diagnosis, or treatment</strong>. If you have health concerns or discomfort, consult a qualified doctor promptly.</p>',
      },
      {
        title: '5. Disclaimer and limitation of liability',
        html: '<p>The app is provided “as is”. I will do my best to keep it reliable, but I am not liable for indirect losses caused by using or being unable to use the app, including missed reminders due to system sleep or third-party interference.</p>',
      },
      {
        title: '6. Changes to terms',
        html: '<p>These terms may be updated as features change. Significant changes will be noted in release notes or inside the app. Continuing to use the app after updates means you accept the new terms.</p>',
      },
    ],
    contactTitle: '7. Contact me',
    contactBefore: 'If you have any questions about these terms, email ',
    contactAfter: ' or use Feedback under System &amp; stats → Help &amp; feedback in the app.',
    dateLine: 'Effective date: November 30, 2026',
  },
  guide: {
    sections: [
      {
        title: '1. Quick start',
        html: `<ol>
            <li>When the app opens, the ring on the main screen counts down to your next reminder.</li>
            <li>Click the ring to start reminders; click again to stop.</li>
            <li>When time is up, the app shows a notification or enters a full-screen break based on the reminder mode.</li>
          </ol>`,
      },
      {
        title: '2. Main screen at a glance',
        html: `<ul>
            <li>The <strong>number</strong> in the ring: minutes until the next reminder; the exact time is shown below.</li>
            <li><strong>Today / Streak</strong> at the top right: activities completed today and consecutive check-in days.</li>
            <li>Buttons below the ring: <strong>Snooze 5 / 10 / 30m</strong>, <strong>Skip</strong>, and <strong>Pause today</strong>.</li>
          </ul>`,
        figure: 'main',
        figureAlt: 'Main screen: countdown ring and quick actions',
        figureCaption: 'Main screen: the ring shows remaining time, with quick actions below.',
      },
      {
        title: '3. Adjust your rhythm',
        html: '<p>Hover over the ring and six parameter cards appear on both sides: <strong>Interval, Break length, Work hours, Reminder mode, Alert sound, Do not disturb</strong>. Click any card to edit; changes take effect as soon as they are saved.</p>',
      },
      {
        title: '4. Using break reminders',
        html: `<ul>
            <li>When Reminder mode is set to lock screen, a full-screen countdown appears with motion demonstrations.</li>
            <li>With <strong>Force lock</strong> on, a break cannot be snoozed or skipped; turn it off to use Snooze and Skip.</li>
            <li>When the countdown ends, one activity is recorded; closing the window early does not count.</li>
          </ul>`,
      },
      {
        title: '5. Tray and closing the window',
        html: `<ul>
            <li>Clicking the window close button only <strong>hides it to the tray</strong> while reminders keep running. Right-click the tray icon for: Show main window, Start / Stop reminders, Pause 30 minutes, Pause today, Skip, Rest now, Snooze, and Quit.</li>
            <li><strong>Pause 30 minutes</strong> keeps the current remaining time and shifts everything by 30 minutes; repeated clicks during the pause do not stack.</li>
            <li><strong>Snooze</strong> restarts the countdown from now — handy when you need to finish something first.</li>
          </ul>`,
      },
      {
        title: '6. System & stats',
        html: '<p>Click the gear at the top right to open System &amp; stats: launch at login (installed builds), auto-start reminders, system lock, smart DND, theme, language, today’s data and reset, feedback, and diagnostics all live here.</p>',
        figure: 'settings',
        figureAlt: 'System & stats panel',
        figureCaption: 'System & stats: toggles and today’s data in one place.',
      },
      {
        title: '7. FAQ',
        html: `<ul>
            <li><strong>Will reminders continue after I close the window?</strong>Yes. The app keeps running in the tray; to stop it completely, right-click the tray icon and choose Quit.</li>
            <li><strong>Do system lock or sleep interrupt a break?</strong>No. After unlocking, the remaining time continues, and completing the countdown still counts as an activity.</li>
            <li><strong>Where is my data stored?</strong>Only in the local app data directory (<code>config.json</code>, <code>stats.json</code>). It is never uploaded, and uninstalling removes it.</li>
            <li><strong>Can reminders start automatically at login?</strong>Turn on both Launch at login and Auto-start reminders in System &amp; stats.</li>
          </ul>`,
      },
    ],
  },
  share: {
    lines: [
      'Try Breakly, a free break reminder that tells you when to stand up and move, and automatically tracks your daily breaks and streak.',
      'Available on Windows, macOS, and Linux. No sign-up, and your data stays on this device.',
      'Website: {site}',
    ],
  },
}

export const DOCUMENTS: Record<Locale, DocumentSet> = {
  'zh-CN': zhCN,
  'en-US': enUS,
}
