# T25 — iNiR Keystone 双球药丸与中央罗盘

仅改动 `ui/inir-plugin/`（以下路径相对于此目录）和本报告。`plugin.json`、宿主入口及 daemon 协议不变。

- `Panel.qml:36,152,304,404`：单个常驻图层按药丸圆角区域接收输入，支持静息、快控、大舱、通知。仅大舱按需接收键盘；概览显示方案，六个抽屉共用可滚动工作区。
- `components/CompactBadge.qml:11`、`components/KeystonePeek.qml:8`：横竖双球、协议选择、音量跟随、震动、隐藏、Edge 和 A2H 控制。复用 `components/DualOrb.qml:11`、`components/Level.qml:17` 和 `components/Modes.js:22`，拖动滑杆或固定时不自动收起。
- `components/RadialOverlay.qml:93,198`：分离式电平条、五扇区罗盘、按键提示；中心和边缘共用焦点协议。`DualFusionService.qml:216`、`Panel.qml:72` 和 `components/StatusHud.qml:13` 协调模式、静音和方案通知，避免重复显示。
- `components/SettingsDrawer.qml:273`、`Panel.qml:51`：停靠位置与悬停开关保存在 Qt 配置目录的 `dualfusion-pill.ini`，不写入 AppSettings。
- `check-qml.sh:150,335,414`：用宽工作区填充检查替代旧抽屉宽度上限；保留原有 tab、日志、R1 检查，增加横竖尺寸、固定、模拟摇杆确认、通知回收与设置落盘检查。

## 验证

全量加载使用 headless Weston 内的 niri Wayland、Qt Quick 软件渲染和真实 Quickshell，仅替代宿主的 `GlobalStates`。两项均使用 `dualfusiond --mock`。以下摘录最终运行输出，末行为退出码和告警、错误计数。

```text
$ ui/inir-plugin/check-qml.sh --full-load
PASS manifest + passive overlay contract + int property guard
PASS Qt syntax: 18 QML files
DEBUG qml: hub 920 616 drawer 563
DEBUG qml: PASS hybrid + chord + split + swipe + gyro + Bow + opposite trigger + clear override
DEBUG qml: PASS Keystone hub + side and horizontal peeks + pin + compass commit + toast expiry + mic + profile
DEBUG qml: PASS full Panel.qml + six drawers + HUD + radial + grouped logs + compact + repeated R1 remap
PASS local pill settings
exit=0 warnings=0 errors=0

$ python3 ui/inir-plugin/check-ipc.py --mock
PASS v1: 13 operations + speaker_test, modes, topics, test kinds, NDJSON framing
DEBUG qml: PASS radial close + diagnostics teardown
DEBUG qml: PASS mic rebind + mock USB on/off + external edits + language + follow volume
DEBUG qml: PASS pending retry + failure notice
exit=0 warnings=0 errors=0
```

另用 Wayland 截图核对横竖快控和罗盘。未连接实体手柄，未在用户的 iNiR 会话中实测快捷键和鼠标拖动。
