# T19-A — iNiR UI parity

范围：仅 `ui/inir-plugin/`（下列 UI 路径相对此目录）。沿用现有 v1 和 daemon 扩展，不修改后端。保留 `dualfusion` IPC 入口和无焦点、点击穿透的轮盘与 HUD。

## 实现与边界

- USB：`DualFusionService.qml:117`、`DualFusionService.qml:124` 处理请求锁、pending 短轮询、健康刷新和错误提示。`components/UsbPolling.qml:20` 分开显示启动请求、当前模块值、实测或模拟报告率；按钮文字指下一目标，不承诺实测速率。主卡、系统和诊断复用同一控件（`Panel.qml:273`, `components/SettingsDrawer.qml:325`, `components/DiagnosticsDrawer.qml:200`）。
- 安全与同步：`DualFusionService.qml:140` 仅绑定并读回麦克风；`DualFusionService.qml:376` 以连接首帧为基线，按序号打开改键，按 revision 刷新方案、设置和全局扳机。`DualFusionService.qml:23` 分离轮盘实时音量与持久化跟随值 `-1`。`components/AxesDrawer.qml:57` 使用核心的 5% 渐入。
- 映射：`DualFusionService.qml:143` 要求方案 ID。`components/MappingDrawer.qml:14`、`components/MappingDrawer.qml:48`、`components/MappingDrawer.qml:110` 支持分层键鼠快捷键、最多六组双键组合、Guide 策略和分半点击。手柄目标和快捷键可同时保存；当前核心优先输出快捷键，不同时发两种事件（`crates/dualfusion-core/src/mapping.rs:149-156`）。
- 手感：`components/FeelDrawer.qml:43`、`components/FeelDrawer.qml:397` 提供四向滑动和陀螺仪触发条件。`components/FeelDrawer.qml:50` 保留 MultiFeedback、MultiVibration、Raw；弓箭预设在方案内写 Bow，全局使用 v1 Raw。`components/FeelDrawer.qml:469` 提供原生覆盖与清除全局覆写。
- 方案：`components/ProfilesDrawer.qml:92`、`components/ProfilesDrawer.qml:145` 区分生效与编辑方案，支持重命名、导出预览、确认导入。通过 wl-copy 标准输入、wl-paste 标准输出传递 JSON，按目标方案 ID 导入参数，保留名称和应用绑定（`DualFusionService.qml:187`；`crates/dualfusion-core/src/profiles.rs:338-348`）。
- 语言：`DualFusionService.qml:62`、`components/SettingsDrawer.qml:235` 支持简体中文、English 和跟随系统。覆盖主面板、设置、轮盘和 HUD；不承诺所有其他抽屉的完整英译。

## 验证

使用已有 `target/debug/dualfusiond --mock`。全加载在独立 headless Weston → niri Wayland 会话中运行，`QT_QUICK_BACKEND=software`；只替代宿主 GlobalStates。检查环境使用 generic Qt 平台主题，避免依赖宿主 KDE 配色。最终输出：

```text
$ ./ui/inir-plugin/check-qml.sh
PASS manifest + passive overlay contract + int property guard
PASS Qt syntax: 16 QML files
exit=0, warnings=0, errors=0

$ ./ui/inir-plugin/check-qml.sh --full-load
PASS manifest + passive overlay contract + int property guard
PASS Qt syntax: 16 QML files
DEBUG qml: PASS hybrid + chord + split + swipe + gyro + Bow + opposite trigger + clear override
DEBUG qml: PASS full Panel.qml + six drawers + HUD + radial + grouped logs + compact + repeated R1 remap
exit=0, warnings=0, errors=0

$ python3 ui/inir-plugin/check-ipc.py --mock target/debug/dualfusiond
PASS v1: 13 operations + speaker_test, modes, topics, test kinds, NDJSON framing
DEBUG qml: PASS radial close + diagnostics teardown
DEBUG qml: PASS mic rebind + mock USB on/off + external edits + language + follow volume
DEBUG qml: PASS pending retry + failure notice
exit=0, warnings=0, errors=0
```

另用隔离 Wayland 剪贴板和临时 QML 驱动完成真实复制、修改目标方案、粘贴回读：`DEBUG qml: PASS wl-copy -> wl-paste, preserved name and bindings 已导入参数，保留方案名称与绑定`。 `git diff --check -- ui/inir-plugin` 退出码 0。

R1 使用 mock 按下、释放再按下；外部编辑来自独立 IPC 客户端。mock 的 USB 切换为内存操作，pending 与失败提示使用注入状态验证。未验证物理 USB 重绑定、真实报告率、PipeWire 麦克风或实体扳机效果。
