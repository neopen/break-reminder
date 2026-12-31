## Breakly {{TAG}} | 别坐了

**强烈建议所有用户安装最新版。** Breakly 使用 Tauri 2 重写，安装包相比 Electron 旧版缩小约一个数量级，常驻内存与启动速度也明显改善。

### 体积对比

| 版本                       |                                安装包 |
| -------------------------- | ------------------------------------: |
| Electron 旧版 0.6.x        |                              约 97 MB |
| **Breakly（NSIS 安装版）** | **通常 3–10 MB，1.0.0 实测约 3.4 MB** |
| Breakly 便携版             |                              约 14 MB |

应用不再自带 Chromium，改用系统 WebView2（Windows 10/11 通常已内置）。

> **从 0.6.x 升级：** App ID 已从 `com.neopen.activebreakclock` 改为 `com.neopen.breakly`，旧版无法自动更新到 1.0，请下载安装包手动安装一次；后续版本支持应用内自动更新。

### 本次更新

- 新增：锁屏气泡单词漂浮，英文单词从屏幕两侧交替上浮，到顶部爆开后显示中文翻译；内置 850+ 个健康、运动、习惯与生活相关词条，颜色随机、大气泡配大单词
- 新增：主界面顶栏「分享给同事」，一键复制不含本机数据的邀请文案，可直接粘贴到微信、钉钉等聊天窗口
- 优化：工作时段只控制自动开启与自动停止提醒，非工作时段也可随时手动点击开始使用
- 优化：开机启动默认开启，并尊重用户在设置中的手动关闭
- 优化：「隐私承诺」「服务条款」「功能反馈」等文案中的「我们」统一调整为「我」或按语境精简省略
- 修复：免打扰时段内错过的提醒不再计入「递增休息」，仅用户手动点击「跳过本次」时才累计；停止或重新开始提醒时也会重置累计次数
- 修复：系统锁屏期间保持应用内休息倒计时，不提前关闭也不影响打卡记录
- 修复：解锁或休眠唤醒后不再重置进行中的休息；「暂停 30 分钟」在暂停窗口内不重复叠加
- 版本号升级至 1.4.0，1.3.x 用户可直接应用内自动更新

### 下载

| 平台                  | 文件                                            |
| --------------------- | ----------------------------------------------- |
| Windows x64（安装版） | `Breakly-<version>-windows-x64-setup.exe`       |
| Windows x64（免安装） | `Breakly-<version>-windows-x64-standalone.exe`  |
| macOS Universal       | `Breakly-<version>-darwin-universal.dmg`        |
| Linux x64             | `Breakly-<version>-linux-x64.AppImage` / `.deb` |

### 安装说明

- **Windows**：安装包未签名，SmartScreen 提示时选择「更多信息 → 仍要运行」。
- **macOS**：未签名/未公证，首次打开需在「系统设置 → 隐私与安全性」中允许，或右键 → 打开。
- **Linux**：AppImage 先 `chmod +x`；DEB 使用系统包管理器安装。
- 免安装版（standalone）无需安装，但不注册系统通知与自动更新；需要这些能力请使用 NSIS 安装版。

### 已知限制

- 全局键盘拦截目前仅 Windows 实现；macOS/Linux 暂未支持。
- `Ctrl+Alt+Del`、`Win+L` 属于系统安全序列，桌面应用无法拦截。
- 锁屏遮罩定位为习惯养成工具，不做对抗性安全隔离。

### 链接

- 官网：https://breakly.helpoke.com
- 文档：https://github.com/neopen/break-reminder/tree/main/docs
- 问题反馈：https://github.com/neopen/break-reminder/issues
