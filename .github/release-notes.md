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

- 作息策略：可自定义提醒日（默认周一至周五），新增「今天不再提醒」与「递增休息」
- 诊断与日志：内置滚动日志，「系统与统计」中可查看并一键复制诊断信息
- 主题与声音：支持深色 / 浅色 / 跟随系统主题，提示音音量与渐入时长可调并可试听
- 启动时静默检查更新，有新版本时「检查更新」右侧显示红点提醒
- 设置项归位：递增休息并入休息时长，提醒前预告并入提醒方式，功能反馈与诊断信息并入系统与统计
- 默认值调整：跟随系统主题、工作日起提醒；开机启动、智能免打扰、强制锁屏等安全选项默认开启
- 版本号升级至 1.3.0，1.2.0 用户可直接应用内自动更新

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
