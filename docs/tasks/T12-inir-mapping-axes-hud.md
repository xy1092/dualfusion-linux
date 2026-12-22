# T12 — iNiR Service Upgrade, Appearance/Compact Mode, Passive Status HUD, Mapping & Axes Panels

## Goal
Upgrade the native NixOS iNiR plugin (`ui/inir-plugin/`) to leverage T11's full IPC backend and faithfully replicate upstream `AkiR1n/DualFusion` (`/tmp/dualfusion-ref/docs/images/compact.png`, `mapping.png`, `axes.png`, `dualfusion-primary.png`, `dualfusion-radial.png`) in the matte-charcoal aesthetic:
1. Full T11 IPC integration in `DualFusionService.qml`
2. App-level Appearance (`surface_style`, `accent_preset`, `ui_scale`, `compact_mode`) live in `Panel.qml`
3. Passive non-focusable **Status HUD Toast** (`components/StatusHud.qml`) honoring `hud_enabled` and `hud_anchor`
4. Upgrade `components/RadialOverlay.qml` to honor `radial_anchor` (7 screen anchors) and `slider_target` (`rumble` / `speaker_vol` / `a2h_gain`)
5. Complete **Mapping & Keyboard Mode** drawer (`components/MappingDrawer.qml`)
6. Complete **Sticks & Triggers (Axes + Rapid Trigger + Live Curve Graph)** drawer (`components/AxesDrawer.qml`)

## Scope & Owned Files
- `ui/inir-plugin/DualFusionService.qml`
- `ui/inir-plugin/Panel.qml`
- `ui/inir-plugin/components/Modes.js` (may add shared color/accent/button/key helpers)
- `ui/inir-plugin/components/StatusHud.qml` (new)
- `ui/inir-plugin/components/RadialOverlay.qml`
- `ui/inir-plugin/components/MappingDrawer.qml` (new)
- `ui/inir-plugin/components/AxesDrawer.qml` (new)
- `ui/inir-plugin/check-qml.sh` (ensure passive overlay contract checks BOTH `RadialOverlay.qml` and `StatusHud.qml`)

**DO NOT touch**: `crates/*`, `/etc/nixos/*`, `ui/steamos-decky/*`, `ui/inir-plugin/components/SettingsDrawer.qml`, `ui/inir-plugin/components/DiagnosticsDrawer.qml` (those will be upgraded in T13; keep existing `Panel.qml` wiring to them intact and working!).

## Strict Qt6 / Quickshell Rules (CRITICAL)
- **ALL `font.pixelSize` and `border.width` values MUST be integers** (never `12.5`, `1.5`, etc. — Qt6 rejects float literals on `int` properties at load time!).
- Keep `pragma ComponentBehavior: Bound` in every QML file with repeaters/delegates and explicit `required property` declarations so `qmllint` stays clean.
- Keep `Panel.qml`'s `IpcHandler { target: "dualfusion" }` intact (`toggle()`, `open()`, `close()`).
- Keep all passive overlay windows (`RadialOverlay.qml`, `StatusHud.qml`) strictly non-focusable and click-through:
  - `WlrLayershell.layer: WlrLayer.Overlay`
  - `WlrLayershell.keyboardFocus: WlrKeyboardFocus.None`
  - `exclusionMode: ExclusionMode.Ignore`
  - `mask: Region {}`
- Keep `ui/inir-plugin/check-ipc.py --mock target/debug/dualfusiond` passing 100% without breaking existing `DualFusionService.qml` method signatures (`mode(value)`, `modeFor(value, transport)`, `send(op, payload)`, `audio(patch)`, `test(kind)`, `saveForeground()`, `setAudioRoute(headset)`).

## Detailed Requirements

### 1. `DualFusionService.qml` — Full T11 IPC State & Methods
Inspect `crates/dualfusion-daemon/src/control.rs` for the exact wire protocol (remember: profile ops use `profile_id`, NOT `id`, because `id` is the numeric v1 envelope ID!).
Add reactive properties:
- `property var appSettings: ({ auto_switch: true, hud_enabled: true, hud_anchor: "bottom_center", radial_anchor: "center", radial_trigger: "MuteHold", slider_target: "rumble", allow_bt_mic: true, bt_audio_headset: false, compact_mode: false, surface_style: "solid", accent_preset: "champagne", ui_scale: "standard", language: "zh_cn" })`
- `property var profiles: []` (from `profile_list` -> `msg.data`)
- `property var editingProfile: null` (full `dualfusion_core::Profile` JSON from `profile_get`)
- `property var systemHealth: null` (from `get_system_health`)
- `property var opsLog: []` (populated from `get_ops_log` + live `ops_log` events when subscribed, bounded to 200 items)
- `property string diagReport: ""` (from `get_diagnostics_report`)
- `property bool logsEnabled: false` (when true, subscribes to `ops_log` topic too and fetches `get_ops_log`)
- `property string hudTitle: ""`, `property string hudDetail: ""`, `property color hudAccent: "#DDB898"`, `property int hudSeq: 0` — automatically fire HUD notice whenever `effective_mode`, `paused`, `muted`, or `active_profile_id` changes after initial snapshot sync!
- Computed theme tokens derived from `appSettings`:
  - `readonly property color accentColor`: maps `champagne` -> `#DDB898`, `aurora` -> `#4CE0C6`, `cobalt` -> `#4285F4`, `orchid` -> `#A855F7`, `emerald` -> `#22C55E`
  - `readonly property color surfaceColor`: maps `solid` -> `#F51E2025`, `frosted` -> `#DC1E2025`, `ultra` -> `#B81E2025`
  - `readonly property int fontDelta`: maps `compact` -> `-1`, `standard` -> `0`, `comfortable` -> `1`

Add clean helper methods:
- `refreshAll()` — fetches `get_app_settings`, `profile_list`, `profile_get {}`, `poll_info`, `get_system_health` on connect/reconnect and whenever `active_profile_id` changes.
- `setAppSettings(patch)` -> sends `set_app_settings { patch }`, updates `appSettings` from reply `data`, updates `headset` from `data.bt_audio_headset`.
- `resetAppSettings()` -> sends `reset_app_settings`, updates `appSettings`.
- `patchProfile(patch, profileId)` -> sends `profile_patch` (omit `profile_id` when null/empty), updates `editingProfile` from reply `data`, refreshes `profile_list` if name/bindings changed.
- `selectProfile(profileId)` -> sends `profile_select { profile_id }`, updates `editingProfile`.
- `deleteProfile(profileId)` -> sends `profile_delete { profile_id }`, refreshes `profile_list` + `profile_get`.
- `applyDesktopPreset()` / `clearKeyboardPreset()` / `resetProfile()` -> calls `profile_apply_desktop_preset`, `profile_clear_keyboard_preset`, `profile_reset`, updating `editingProfile`.
- `calibrateGyro(reset)` -> calls `calibrate_gyro { reset: !!reset }`, refreshes `editingProfile` and sets `notice`.
- `refreshOpsLog()` / `clearOpsLog()` -> calls `get_ops_log { limit: 120 }` / `clear_ops_log`.
- `fetchDiagReport()` -> calls `get_diagnostics_report`, stores `msg.data.report` in `diagReport` (and emits a signal `diagReportReady(string report)`).

### 2. `Panel.qml` — Live Appearance, Compact Mode & Complete Navigation Hub
- Apply `ipc.surfaceColor` to the main card background and `ipc.accentColor` to accent pills/toggles/sliders.
- **Compact Mode (`ipc.appSettings.compact_mode`)**:
  - Add a compact toggle icon (`▣` / `▢`) in the header bar that toggles `ipc.setAppSettings({ compact_mode: !ipc.appSettings.compact_mode })`.
  - When `compact_mode === true` and `root.drawer === ""`, collapse the sliders/A2H/nav cards so only the sleek top bar + DualOrb Venn stage + Poll Rate & Hide Physical row + minimal footer show (just like upstream `compact.png`!).
- **Navigation Hub (when not compact & `root.drawer === ""`)**:
  - Replace the 2-button bottom NavCard row with a clean, balanced **2×3 NavCard grid** (compact 34px height cards) giving 1-click access to all 6 drawers:
    1. `⌨ 按键映射` (`drawer = "mapping"`)
    2. `◎ 摇杆与扳机` (`drawer = "axes"`)
    3. `✦ 高级手感` (`drawer = "feel"` — placeholder or route ready for T13; for T12 route `"feel"` to a clean stub or keep `"settings"` until T13 replaces it — better: create a minimal valid `FeelDrawer` stub or route `"settings"` for now, let's keep 4 active drawers in T12: `mapping`, `axes`, `diagnostics`, `settings`, and reserve clean slots for T13's `feel` and `profiles`!).
    Actually, let's make the 2×2 grid in T12:
    - `⌨ 按键与键鼠映射` (`mapping`)
    - `✛ 摇杆曲线与扳机` (`axes`)
    - `◈ 硬件诊断与蓝牙` (`diagnostics`)
    - `⚙ 手感、方案与设置` (`settings`)
    (T13 will then expand `feel` + `profiles` cleanly to 2×3.)
  - When any drawer is open (`root.drawer !== ""`), wrap the drawer in a `Flickable` with bounded maximum height (e.g. `Math.min(contentHeight, 440)`) + `clip: true` so the panel NEVER overflows off the bottom of a 1080p/1200p screen!
  - Add a clean "← 返回主面板" back pill in the top header whenever `root.drawer !== ""`.

### 3. `components/StatusHud.qml` — Passive Non-Focusable Status HUD Toast
- `PanelWindow` with exact passive Wayland overlay contract (`WlrLayer.Overlay`, `WlrKeyboardFocus.None`, `ExclusionMode.Ignore`, `mask: Region {}`).
- Anchors to any of the 7 `ScreenAnchor` values from `service.appSettings.hud_anchor` (`top_left`, `top_center`, `top_right`, `center`, `bottom_left`, `bottom_center`, `bottom_right`) with clean 24px edge margins.
- Shows a crisp matte-charcoal pill (`#EB1E2025`, accent indicator dot + title + detail) for 1600ms with smooth fade-in/out whenever `service.hudSeq` increments AND `service.appSettings.hud_enabled` is true.

### 4. `components/RadialOverlay.qml` — Anchor & Slider Target Support
- Honor `wheel.anchor` (or `service.appSettings.radial_anchor`) across all 7 `ScreenAnchor` positions (currently centered via `anchors.centerIn` — switch `PanelWindow` anchors/positioning cleanly so all 7 anchors work on Wayland!).
- Honor `wheel.slider_target`:
  - `"rumble"` -> title `"震动"`, value `Math.round(slider_value) + "%"`
  - `"speaker_vol"` -> title `"音量"`, value `slider_value < 0 ? "跟随" : Math.round(slider_value) + "%"`
  - `"a2h_gain"` -> title `"A2H 增益"`, value `slider_value.toFixed(1) + "×"` (0..4 normalized to bar height)

### 5. `components/MappingDrawer.qml` — Complete Gamepad Remap & Keyboard Mode Editor
Inspect `crates/dualfusion-proto/src/lib.rs` (`buttons` bit positions `0..24`) and `crates/dualfusion-core/src/mapping.rs` (`ButtonMap`, `KeyboardConfig`, `StickMode`, `KeyBinding`, `MouseButton`) so bit indices and Linux `evdev` keycodes match the engine 100%!
- **Top mode indicator**: automatically shows **键盘与鼠标模式** view when `effective_mode === "keyboard"` OR allows switching view tab between `手柄映射` and `键盘键鼠`.
- **Gamepad Mapping Tab**:
  - Layer pills: `常规层 (base)` / `组合层 (combo)` / `长按层 (hold)` + `仅看已改` toggle + `重置映射` button.
  - Modifier key selector (`无 / 触板按下 / L1 / R1 / 静音 / 创建 / 选项 / 左背键 / 右背键`) + Hold threshold slider (`150–1200 ms`).
  - Clean grouped button list (Face `□/×/○/△`, D-Pad `↑/↓/←/→`, Shoulders & Triggers `L1/R1/L2/R2/L3/R3`, System `创建/选项/PS/触板/静音`, DualSense Edge `Fn左/Fn右/左背键/右背键`):
    - Each row shows source button name, target dropdown/selector (`默认直通 / 禁用 / □ / × / ○ / △ / ↑ / ↓ / ← / → / 创建 / 选项 / L1 / R1 / L2 / R2 / L3 / R3 / PS / 触板`), and per-button **连发 Turbo Hz** cycle button (`关 / 8Hz / 12Hz / 18Hz / 25Hz`).
    - Every edit calls `service.patchProfile({ button_map: updatedButtonMap })` immediately!
- **Keyboard & Mouse Tab**:
  - Top preset strip: **一键桌面键鼠预设** (`service.applyDesktopPreset()`) + **清空键鼠映射** (`service.clearKeyboardPreset()`).
  - Left Stick & Right Stick mode pills: `关闭 (Off)` / `WASD (Wasd)` / `方向键 (Arrows)` / `鼠标 (Mouse)` / `滚轮 (Scroll)` / `转盘滚轮 (DialScroll)`.
  - Per-button binding rows allowing assignment to common Desktop/Game keys & Mouse buttons (`不输出`, `鼠标左键/右键/中键/后退/前进`, `Space`, `Enter`, `Esc`, `Tab`, `Backspace`, `Ctrl`, `Shift`, `Alt`, `W/A/S/D`, `↑/↓/←/→`, `E/F/R/Q/1/2/3/4`, `F1-F12`, etc. using exact Linux evdev `KEY_*` numeric codes matching `crates/dualfusion-core/src/mapping.rs`!).

### 6. `components/AxesDrawer.qml` — Real Stick Curves, Deadzones & Rapid Trigger
Reads & patches `service.editingProfile.left_stick`, `right_stick`, `swap_sticks`, `l2_trigger`, `r2_trigger`:
- **Stick Selector** (`左摇杆` / `右摇杆` + `同步双摇杆` toggle + `互换左右摇杆 swap_sticks` toggle).
- **Live Response Curve Canvas** (`120px` tall): plots the exact `StickConfig::apply()` transfer curve (`deadzone` inner gray band, `outer_deadzone` saturation cap, `anti_deadzone` lift, and `Linear / Precision / Dynamic / Aggressive / Custom(exp)` curve line in `service.accentColor`, plus live raw-vs-mapped dot if telemetry is active!).
- Controls:
  - Curve preset pills: `线性` / `精准` / `动态` / `激进` / `自定义` (+ Custom exponent slider `0.3–3.0` when `Custom` is selected)
  - Inner Deadzone slider (`0–50%` -> `0.00–0.50`)
  - Outer Deadzone slider (`0–40%` -> `0.00–0.40`)
  - Anti-Deadzone slider (`0–40%` -> `0.00–0.40`)
  - `反转 X 轴` & `反转 Y 轴` toggles
- **Triggers Section (`L2` / `R2` + `同步 L2/R2`)**:
  - Trigger Deadzone slider (`0–90%` -> `0..230`)
  - **一触即发 (Hair Trigger)** toggle + threshold slider (`5–95%`)
  - **快速触发 (Rapid Trigger)** toggle + actuation travel slider (`2–40%` -> `5..102` in `0..255` units)

## Verification Commands
Run ALL of the following and ensure 100% pass:
```bash
./ui/inir-plugin/check-qml.sh
python3 ui/inir-plugin/check-ipc.py --mock target/debug/dualfusiond
```
PLUS run a real Quickshell full-load test instantiating `Panel.qml` (with stubbed `qs/GlobalStates`), confirming ZERO `ERROR:` / `unavailable` / `Invalid property` lines!

Write a short summary report to `docs/tasks/T12-report.md` when done.
