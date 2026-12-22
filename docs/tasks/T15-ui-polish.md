# T15 — Visual & UX Polish Pass (iNiR Plugin)

## Goal
Fix 5 concrete visual & UX rough edges discovered during pixel-by-pixel visual screenshot inspection of all 15 views:

1. **Collapse Hero `DualOrb` + Poll Row when a drawer is open (`Panel.qml`)**:
   - Currently `DualOrb` (164px) + poll row (32px) stay visible even when `root.drawer !== ""`, pushing drawers down to `795px` total height and cramping the scroll viewport.
   - When `root.drawer !== ""`, hide `DualOrb` and the poll/hide row (keep them visible when `root.drawer === ""` for both Standard and Compact views!), and show a crisp single-line mini status strip (height ~26px, e.g. `DualSense → Xbox 360 · 95% · USB 1000 Hz ⚡`) or put the active protocol dot + name cleanly in the header.
   - Raise the drawer `Flickable` max height cap from `440` to `560` so drawers like `Axes`, `Diagnostics`, `Settings (Appearance/System/Debug)`, `Profiles`, and `Feel (Triggers)` show their full content cleanly with minimal or zero scrolling!

2. **Fix `StackLayout` height clipping & empty voids in `FeelDrawer.qml` and `SettingsDrawer.qml`**:
   - Visual inspection showed:
     - `FeelDrawer` Tab 3 (`自适应扳机`) clipped right through the middle of `"L2 / R2 同步"`.
     - `FeelDrawer` Tab 2 (`陀螺仪` when Off) had a huge empty dark void below `"陀螺仪输出"`.
     - `SettingsDrawer` Tab 1 (`外观`) clipped right below `"HUD 提示位置"`, cutting off all 7 HUD anchor pills!
   - **Root fix**: Do NOT use `StackLayout` for variable-height tab pages (QtQuick `StackLayout` takes max height of all tabs and doesn't always recompute cleanly when nested inside `Flickable` -> `Loader`). Replace `StackLayout` in BOTH `FeelDrawer.qml` and `SettingsDrawer.qml` with sibling `ColumnLayout`s controlled by `visible: root.tab === 0`, `visible: root.tab === 1`, etc. (inside the outer `ColumnLayout`), so the drawer's `implicitHeight` ALWAYS equals the exact height of the currently active tab — zero clipping and zero blank voids!
   - Also check `MappingDrawer.qml` for the same `StackLayout` issue if it uses one!

3. **Human-readable & deduplicated OpsLog entries (`SettingsDrawer.qml` Tab 3)**:
   - Currently `OpsLog` displays raw Rust Debug strings (`RawFrame { lx: 128, ly: 128, ... }` → `MappedOutput { gamepad: Some(Xbox360(...)) }`) and repeats identical idle frames every millisecond (`3276 ms, 3275 ms, 3274 ms`).
   - Add a clean JS formatter in `SettingsDrawer.qml` (without changing Rust's wire format or breaking `audio_telemetry` tests):
     - Collapse consecutive entries with identical `(raw_input, mapped_output)` into one row with a subtle `×N` count badge (keep newest timestamp).
     - Format `raw_input === "control"` as `"控制操作"` → localized Chinese action label (e.g. `mode updated` → `切换输出模式`, `pause` → `暂停/恢复映射`, `profile saved` → `保存配置方案`, `settings updated` → `更新软件设置`, etc., falling back cleanly to the original string).
     - Format `RawFrame { ... }` into concise readable telemetry (`L(lx,ly) R(rx,ry) L2/R2 · btn=0x...`) and `MappedOutput { ... }` into concise mode output (`Xbox360` / `DualShock 4` / `Virtual DS5` / `键鼠输出` + non-zero buttons/keys).

4. **Align A2H `lowpassLimit` default to `300` (`DualFusionService.qml`)**:
   - `dualfusion-core` validates `lowpass_hz` in `80..=300` Hz. Set `property int lowpassLimit: 300` (and reset to `300` on disconnect) so users never hit an avoidable validation error by sliding to max.

5. **Wire Radial `R1 改键` (`Quick remap requested`) to open Mapping Drawer (`DualFusionService.qml` + `Panel.qml`)**:
   - When `snapshot.health_warnings` contains `"Quick remap requested"` (and it wasn't present on the previous snapshot), emit `signal quickRemapRequested()` from `DualFusionService.qml` and handle it in `Panel.qml` by setting `root.open = true; root.drawer = "mapping"`.
   - Filter `"Quick remap requested"` out of the visible warning banner text in `Panel.qml` so it acts purely as an action trigger, not a scary warning!

## Verification Commands
```bash
./ui/inir-plugin/check-qml.sh
./ui/inir-plugin/check-qml.sh --full-load
python3 ui/inir-plugin/check-ipc.py --mock target/debug/dualfusiond
```
Write a concise report to `docs/tasks/T15-report.md`.
