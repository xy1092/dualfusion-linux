# T13 — iNiR Feel (Lightbar / Triggers / Touchpad / Gyro), Profiles Manager, Software Settings & Live OpsLog

## Goal
Complete the remaining iNiR UI pages so the Linux companion achieves 100% feature parity (and Linux-native improvements) with upstream `AkiR1n/DualFusion` (`/tmp/dualfusion-ref/docs/images/triggers.png`, `dualfusion-settings.png`, `log.png`, `winui/Editor.cs`, `winui/General.cs`, `winui/Appearance.cs`, `winui/BtDebugView.cs`):
1. `components/FeelDrawer.qml` (new): Lightbar, Mic/BT Audio, Touchpad Mouse & Dial, Gyro & Flick Stick, Full Adaptive Triggers Editor
2. `components/ProfilesDrawer.qml` (new): Auto-switch toggle, Profile list/select/delete/reset, Foreground binding & AppID/Process chips
3. `components/SettingsDrawer.qml` (overhaul): True **软件全局设置** (4 tabs: 常规 / 外观与浮层 / 系统与硬件 / 调试与日志)
4. `components/DiagnosticsDrawer.qml` (upgrade): Real profile stick deadzones, BT peak meters (`haptic_peak_pct`, `audio_peak_pct`, `mic_peak_pct`, `opus_version`, `write_errors`), local touch mirror & accel toggles, 5 hardware self-tests
5. `Panel.qml` (update): Complete 2×3 navigation hub (`mapping`, `axes`, `feel`, `profiles`, `diagnostics`, `settings`), top bar titles for all 6 drawers, `ipc.logsEnabled` binding, `DualFusionService.qml` copy-to-clipboard helper (`wl-copy`) if needed, and update `check-qml.sh --full-load` to instantiate and exercise ALL 6 drawers cleanly!

## Scope & Owned Files
- `ui/inir-plugin/components/FeelDrawer.qml` (new)
- `ui/inir-plugin/components/ProfilesDrawer.qml` (new)
- `ui/inir-plugin/components/SettingsDrawer.qml`
- `ui/inir-plugin/components/DiagnosticsDrawer.qml`
- `ui/inir-plugin/Panel.qml`
- `ui/inir-plugin/DualFusionService.qml` (minor helpers if needed, e.g. clipboard copy or `logsEnabled` auto-refresh)
- `ui/inir-plugin/check-qml.sh` (extend `--full-load` to visit all 6 drawers)

**DO NOT touch**: `crates/*`, `/etc/nixos/*`, `ui/steamos-decky/*`.

## Strict Qt6 / Quickshell Rules (CRITICAL)
- **ALL `font.pixelSize` and `border.width` values MUST be integers** (enforced by `check-qml.sh`).
- Keep `pragma ComponentBehavior: Bound` and explicit `required property` on all delegates.
- Zero `qmllint` warnings (other than the exempted `qs` import / `PanelWindow` uncreatable-type).
- Every drawer must fit cleanly inside `Panel.qml`'s 386px inner width without horizontal clipping or overflow.
- Keep `IpcHandler { target: "dualfusion" }` and all existing `check-ipc.py --mock` checks 100% passing.

## Detailed Requirements

### 1. `components/FeelDrawer.qml` — 高级手感与扳机
Organized cleanly with 4 section tabs or compact collapsible/tabbed sub-pages (`灯效与音频`, `触控板`, `陀螺仪`, `自适应扳机`) so there's minimal scrolling and instant clarity:

- **Tab 0: 灯效与音频 (Lighting & Wireless Audio)**
  - **灯条颜色 (`lightbar_mode`)**: pills for `关闭 ("Off")`, `钴蓝 ("Blue")`, `翠绿 ("Emerald")`, `兰紫 ("Purple")`, `绯红 ("Red")`, `电量渐变 ("BatteryGradient")`, `自定义 ({"CustomRgb": [r,g,b]})` + RGB sliders (`0–255`) when CustomRgb is active.
  - **静音键目标 (`mute_target`)**: `手柄麦克风 ("controller")` vs `系统默认麦克风 ("default_system_mic")`.
  - **蓝牙音频路由**: `手柄扬声器 (false)` vs `3.5mm 耳机 (true)` (`service.setAppSettings({ bt_audio_headset: ... })` + `service.setAudioRoute(...)`), plus **允许蓝牙麦克风 (`allow_bt_mic`)** toggle.
  - **蓝牙独立默认模式 (`bt_mode`)**: 5 protocol pills calling `service.modeFor(key, "bluetooth")`.
  - **A2H 进阶参数**: `lowpass_hz` (`80–400 Hz`), `threshold` (`0.00–1.00`), `stereo_separation` (`0.0–1.0`).

- **Tab 1: 触控板 (Touchpad)** — patches `editingProfile.touchpad`:
  - Mode pills: `原生直通 ("Native")` / `触控板鼠标 ("Mouse")` / `转盘滚轮 ("DialScroll")`
  - When `Mouse` or `DialScroll`:
    - `sensitivity_percent`: `Level` slider (`20–250%`)
    - `inertia_percent`: `Level` slider (`0–100%`)
    - Toggle pills: `轻触左键 (tap_to_click)`, `双指右键 (two_finger_right_click)`, `双指滚轮 (two_finger_scroll)`, `四向手势 (gestures)`
  - When `DialScroll`:
    - `dial_region`: `整块 ("Full")` / `左区 ("Left")` / `右区 ("Right")`

- **Tab 2: 陀螺仪 (Gyro & Flick Stick)** — patches `editingProfile.gyro`:
  - Mode pills: `关闭 ("Off")` / `右摇杆 ("RightStick")` / `鼠标 ("Mouse")` / `Flick Stick ("FlickStick")`
  - When not `Off`:
    - Activation pills: `常开 ("Always")` / `按住 L2 ("HoldL2")` / `按住 R2 ("HoldR2")` / `触摸触控板 ("HoldTouch")` / `静音键切换 ("ToggleMute")`
    - `sensitivity`: `Level` slider (`0.1–5.0`, step `0.1`, unit `×`)
    - `smoothing_ms`: `Level` slider (`0–40`, step `1`, unit ` ms`)
    - `deadzone`: `Level` slider (`0–50`, step `1`, unit ``)
    - When `FlickStick`: `flick_time_ms` (`20–300 ms`) and `pixels_per_degree` (`0.2–6.0`)
    - Row with current bias readout + **静止校准** (`service.calibrateGyro(false)`) and **清除零偏** (`service.calibrateGyro(true)`) pills!

- **Tab 3: 自适应扳机 (Adaptive Triggers)** — uses `set_triggers` IPC op (`scope`, `sync`, `left`, `right`):
  - Scope pills: `当前方案 ("profile")` vs `全局覆写 ("global")`
  - `L2 / R2 同步` toggle (`sync`); when unsynced, selector for editing `L2` vs `R2`
  - Mode pills (matching `AdaptiveTriggerDto` wire tags):
    - `关闭`: `{ mode: "off" }`
    - `恒定阻力`: `{ mode: "feedback", position: 0..9, strength: 1..8 }`
    - `武器扳机`: `{ mode: "weapon", position: 2..7, end_position: pos+1..8, strength: 1..8 }`
    - `脉冲震动`: `{ mode: "vibration", position: 0..9, amplitude: 1..8, frequency_hz: 1..40 }`
    - `斜坡阻力`: `{ mode: "slope_feedback", position: 0..8, end_position: pos+1..9, strength: 1..8, end_strength: 1..8 }`
  - Clean sliders for the active mode's parameters (`起始位置`, `结束位置`, `力度/振幅`, `末端力度`, `频率 Hz`) + 1-click **测试扳机脉冲** (`service.test("triggers")`) button!

### 2. `components/ProfilesDrawer.qml` — 游戏方案管理
- Top bar: **自动按游戏切换** toggle (`service.appSettings.auto_switch` via `service.setAppSettings({ auto_switch: !cur })`) + **保存当前前台为方案** pill (`service.saveForeground()`).
- Current foreground app status line (`Niri / Steam / 进程` app_id & title).
- **方案列表 (`service.profiles`)**:
  - Each card shows profile `name` (`全局默认` for `is_global`), badges (`生效中` / `编辑中`), wired & BT mode summary, and bound app counts.
  - Clicking a card calls `service.selectProfile(p.id)` to switch editing/active profile.
  - Non-global profiles show a compact `删除` button (`service.deleteProfile(p.id)`).
- **当前方案属性区 (`service.editingProfile`)**:
  - For non-global profile: `仅前台窗口生效 (foreground_only)` toggle + list of bound `niri_app_ids`, `steam_app_ids`, `process_names` chips (with `×` to remove) + inline `TextField` + `添加 Niri AppID` / `添加进程名` buttons (patching via `service.patchProfile(...)`).
  - Action row: **恢复此方案默认参数** (`service.resetProfile()`).

### 3. `components/SettingsDrawer.qml` — 软件全局设置 (4 Tabs)
Replace the old temporary 5-tab settings drawer with the real DualFusion **软件设置** (4 tabs: `常规`, `外观`, `系统`, `调试`):

- **Tab 0: 常规 (General)**
  - `自动按游戏切换` (`auto_switch`) toggle
  - `状态切换 HUD 提示` (`hud_enabled`) toggle
  - `允许蓝牙无线麦克风` (`allow_bt_mic`) toggle
  - `呼出轮盘触发键` (`radial_trigger`) 6 pills (wrapped in 2 rows of 3):
    - `长按静音 ("MuteHold")`, `PS + 选项 ("PsOptions")`, `PS + 创建 ("PsCreate")`, `触板 + 选项 ("TouchOptions")`, `L1+R1+选项 ("L1R1Options")`, `关闭 ("Disabled")`
  - `轮盘左侧滑杆目标` (`slider_target`): `震动强度 ("rumble")`, `扬声器音量 ("speaker_vol")`, `A2H 增益 ("a2h_gain")`
  - Quick button: `打开 / 关闭轮盘`

- **Tab 1: 外观与浮层 (Appearance & Overlays)**
  - `紧凑主面板模式` (`compact_mode`) toggle
  - `卡片材质` (`surface_style`): `实底 ("solid")`, `磨砂 ("frosted")`, `极透 ("ultra")`
  - `主题强调色` (`accent_preset`): 5 color dot pills (`暖香槟 champagne`, `极光青 aurora`, `钴蓝 cobalt`, `兰紫 orchid`, `翠绿 emerald`)
  - `界面字号` (`ui_scale`): `紧凑 ("compact")`, `标准 ("standard")`, `舒适 ("comfortable")`
  - `轮盘停靠位置` (`radial_anchor`): 7 anchor pills (`中央`, `左上`, `顶中`, `右上`, `左下`, `底中`, `右下`)
  - `HUD 提示位置` (`hud_anchor`): 7 anchor pills (`底中`, `中央`, `左上`, `顶中`, `右上`, `左下`, `右下`)

- **Tab 2: 系统与硬件 (Linux System Health)**
  - Displays live rows from `service.systemHealth` with green `✓` / amber `!` status indicators:
    - `USB 1000Hz (usbhid.jspoll=1)`
    - `虚拟 DualSense/DS4 (/dev/uhid)`
    - `虚拟 Xbox/键鼠 (/dev/uinput)`
    - `物理 HID 设备 (/dev/hidraw*)` — shows `hidraw_count`
    - `最小权限隐藏助手 (dualfusion-acl-helper)`
    - `PipeWire 音频与触觉桥` (`pipewire_online` + `usb_sink_ready`)
    - `版本与协议` (`DualFusion Linux v<version> · IPC v1`)
  - `刷新硬件状态` pill (`service.refreshAll()`) + `恢复软件默认设置` pill (`service.resetAppSettings()`).

- **Tab 3: 调试与日志 (OpsLog & Diagnostics Report)**
  - Top actions: `刷新日志` (`service.refreshOpsLog()`), `清空` (`service.clearOpsLog()`), **一键复制诊断报告** (fetches `get_diagnostics_report` and copies via `Quickshell.execDetached(["sh", "-c", "printf '%s' \"$1\" | wl-copy", "_", report])` + sets `service.notice = "诊断报告已复制到剪贴板"`!).
  - Live scrollable **操作日志列表** showing `service.opsLog` (newest first, formatted `HH:MM:SS` or relative `ms`, tag `raw_input` → `mapped_output`), with empty-state hint `"暂无操作记录"`.
  - Collapsible/scrollable preview of `service.diagReport` when fetched.

### 4. `components/DiagnosticsDrawer.qml` — Upgrade
- Read left/right deadzone directly from `service.editingProfile?.left_stick?.deadzone` / `right_stick?.deadzone` (converting `0..0.5` -> `0..50` percent, fallback `8`) instead of requiring `deadzone` from SettingsDrawer.
- Move `mirrorTouch` and `showAccel` to internal toggle pills right inside `DiagnosticsDrawer.qml` (no longer passed from `SettingsDrawer`).
- Add **蓝牙全功能实时电平** bar/readouts when `stats` is available: `触觉 haptic_peak_pct%`, `音频 audio_peak_pct%`, `麦克风 mic_peak_pct%`, `Opus 版本`, `写入错误 write_errors`.
- Keep dual sticks, 2-finger touchpad canvas, L2/R2 bars, Gyro/Accel, 10-bin polling histogram, `p50/p95/p99/max`, USB 1000Hz banner, and 5 hardware self-tests (`左`, `右`, `双侧`, `扬声器`, `扳机脉冲`).

### 5. `Panel.qml` — 2×3 Complete Navigation Hub
- Update the main card's `GridLayout` (`columns: 2`, 6 cards):
  1. `⌨ 按键与键鼠映射` (`mapping`)
  2. `✛ 摇杆曲线与扳机` (`axes`)
  3. `✦ 高级手感与扳机` (`feel`)
  4. `▤ 游戏方案管理` (`profiles`)
  5. `◈ 硬件诊断与蓝牙` (`diagnostics`)
  6. `⚙ 软件全局设置` (`settings`)
- Update header subtitle to show the active drawer title cleanly for all 6 drawers.
- Bind `ipc.logsEnabled: root.open && root.drawer === "settings"`.
- Update `check-qml.sh --full-load` so it opens and validates ALL 6 drawers (`mapping`, `axes`, `feel`, `profiles`, `diagnostics`, `settings`), HUD, radial, and compact mode with zero QML errors!

## Verification Commands
```bash
./ui/inir-plugin/check-qml.sh
./ui/inir-plugin/check-qml.sh --full-load
python3 ui/inir-plugin/check-ipc.py --mock target/debug/dualfusiond
```
Write a concise report to `docs/tasks/T13-report.md`.
