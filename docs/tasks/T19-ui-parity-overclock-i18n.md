# T19 — Dual-Frontend UI Parity (iNiR + SteamOS Decky): Runtime 1000Hz Toggle, H13/U1–U6 Fixes, HybridKeys/Chords/Swipes/Split-Click, Bow/OverrideTriggers, JSON Import/Export & Zh/En Language

## Engineering Principle (CRITICAL)
**Keep it direct, clean, and idiomatic — follow `/tmp/dualfusion-ref` directly instead of over-defensive boilerplate!** Keep every view crisp, uncluttered, and faithful to the matte-charcoal DualFusion design.

Read `docs/AUDIT-REPORT.md` sections `H13`, `U1`–`U6`, and `docs/tasks/T16-report.md` + `docs/tasks/T17-report.md` for exact wire ops!

## Split Across Two Parallel Agents (ZERO File Overlap)
- **T19-A (`df-inir`)** owns ONLY `ui/inir-plugin/**` and `docs/tasks/T19A-report.md`.
- **T19-B (`df-decky`)** owns ONLY `ui/steamos-decky/**` and `docs/tasks/T19B-report.md`.

---

## T19-A — iNiR Plugin (`ui/inir-plugin/**`)

### Strict Qt6 / Quickshell Rules
- ALL `font.pixelSize` and `border.width` values MUST be integers.
- Keep `pragma ComponentBehavior: Bound`, `IpcHandler { target: "dualfusion" }`, and all passive overlay contracts (`RadialOverlay.qml`, `StatusHud.qml`) intact.
- Keep `./ui/inir-plugin/check-qml.sh`, `./ui/inir-plugin/check-qml.sh --full-load`, and `python3 ui/inir-plugin/check-ipc.py --mock target/debug/dualfusiond` 100% green with 0 warnings/errors.

### Concrete Requirements
1. **Runtime One-Click USB 1000Hz ⚡ Toggle (`DualFusionService.qml`, `Panel.qml`, `DiagnosticsDrawer.qml`, `SettingsDrawer.qml`)**:
   - Wire `setUsbPolling(enabled)` -> sends `set_usb_polling { enabled }` and refreshes `poll_info` & `systemHealth` (handles `pending` state cleanly with a short poll until finished, surfaces `toggle_error` in `notice`).
   - Show honest **requested boot / live module / measured Hz** readouts (never conflating boot param with active or measured Hz!).
   - Place a sleek **1000Hz ⚡ 一键切换** button right on the Main Card poll row (when `pollInfo?.can_toggle` or in mock mode, click to toggle `1000 Hz ⚡` ↔ `默认 250 Hz`!) AND in `SettingsDrawer` System tab + `DiagnosticsDrawer`.
2. **Fix H13 (Safe Mic Mute Target Switch)** (`DualFusionService.qml`, `FeelDrawer.qml`):
   - Switching mic target MUST send `mute_target { target }` (NEVER `set_mic_mute` with the old target's `muted` flag!), then refresh state so the UI reflects the new mic's real mute state.
3. **Fix U1 + U2 + U4 + U5 + U6**:
   - **U1**: Pass explicit `profile.id` on EVERY `patchProfile(...)` in `MappingDrawer.qml` and `AxesDrawer.qml` (never omit `profile_id`!). Add an inline **方案重命名** input in `ProfilesDrawer.qml` + display `active_profile_id` vs `editing_profile_id` cleanly.
   - **U2**: Poll/track `state_revision` (from `get_control_meta` or `get_state`) so external edits refresh `editingProfile`/`appSettings` automatically. In `FeelDrawer.qml`, preserve `MultiFeedback`/`MultiVibration`/`Raw` in `asWire()` (never downgrade them to `Off` when editing the other trigger!). Add a **清除全局覆写** (`clear_global_triggers`) button when `service.globalTriggers` is active!
   - **U4**: Use monotonic `quick_remap_seq` (via `get_state` / `get_control_meta`) to open `MappingDrawer` on EVERY `R1 改键` press (works repeatedly, never relies on sticky warning text!).
   - **U5**:
     - Fix `AxesDrawer.qml` anti-deadzone curve preview to match `StickConfig::apply()`'s exact 5% ramp (`boost = anti * Math.min(1, t * 20)`).
     - Wire real **Zh/En language toggle** (`appSettings.language`: `"zh_cn"` / `"en"` / `"system"`) via a tiny `L.t(zh, en)` helper in `Modes.js` (or `DualFusionService.qml`) used across `Panel.qml` header/nav/footer, `SettingsDrawer.qml`, `RadialOverlay.qml`, and `StatusHud.qml`, plus expose the Language selector (`简体中文 / English / 跟随系统`) in `SettingsDrawer` General tab!
   - **U6**: Display real mirrored/follow speaker volume cleanly and never clobber `speaker === -1` with `0` when radial opens!
4. **Expose T17 Wave-2 Features in iNiR Drawers**:
   - **`MappingDrawer.qml`**:
     - Support **HybridKeys** (in Gamepad tab, each row can optionally bind a keyboard/mouse shortcut on the active layer alongside or instead of gamepad remap, using `KeyAction` `{ key, modifiers }` / `{ Mouse }`).
     - Add **双键组合 (Chords)** compact section (up to 6 pairs: Key A + Key B -> Target gamepad button or shortcut, add/delete).
     - Add **Guide 键策略 (`guide_method`: 自动 / 原生 / 禁用)** selector and **触控板左右分半点击 (`touch_split_click`)** toggle (showing `触板左按` / `触板右按` rows when enabled).
   - **`FeelDrawer.qml`**:
     - **触控板 Tab**: Wire **四向划动绑定 (`swipe_targets`: 上/下/左/右)** selector (不输出 / 常用手柄键或快捷键) + `touch_split_click` toggle!
     - **陀螺仪 Tab**: Add `trigger_mode` (`按住 / 按住暂停 / 切换 / 常开`) and `触控板左半 / 右半` activation options!
     - **自适应扳机 Tab**: Add **弓箭 (`Bow`)** preset, **覆盖原生扳机 (`override_native_triggers`)** toggle, and **清除全局覆写** button!
   - **`ProfilesDrawer.qml`**:
     - Add **导出配置 JSON** (`profile_export` -> copy via `wl-copy` + preview notice) and **从剪贴板导入 JSON** (`wl-paste` -> `profile_import { json, target_profile_id }` preserving bindings or importing cleanly)!

---

## T19-B — SteamOS Decky Plugin (`ui/steamos-decky/**`)

### Concrete Requirements
1. **`main.py` & `src/bridge.ts`**:
   - Add RPC bindings for `mute_target`, `set_usb_polling`, `poll_info`, `clear_global_triggers`, `get_control_meta`, `profile_export`, `profile_import`.
   - Keep `main.py` stdlib-only and expand `tests/test_bridge.py` to test all new RPCs.
2. **Fix H13 / U2 / U3 / U5 / U6 in Decky UI**:
   - **H13**: In `HapticsAudioPanel.tsx`, switching mic target calls `api.muteTarget(target)` (NEVER `set_mic_mute` with stale muted boolean!).
   - **U2**: In `TriggerPanel.tsx`, replace the broken "Game Passthrough switches to Direct" button with the real `override_native_triggers` toggle + `clear_global_triggers` button + `Bow` style! Sync `TriggerPanel` whenever `active_profile_id` or `state_revision` changes!
   - **U3**: In `AppSettingsPanel.tsx`, add **HUD Anchor (`hud_anchor`)** dropdown alongside `hud_enabled` and `radial_anchor`, plus **Language (`language`)** selector!
   - **U5**: In `DiagnosticsModal.tsx`, subscribe to `ops_log` (or show honest control+input log label) and add a **Runtime USB 1000Hz ⚡ Toggle** button (showing boot / module / measured Hz cleanly via `poll_info` & `set_usb_polling`)!
   - **U6**: Flush pending debounced slider updates on unmount instead of dropping them cleanly; keep `speaker_volume === -1` ("Auto") accurately represented.
   - **AxesFeelPanel.tsx**: Add `touch_split_click`, `guide_method`, `gyro.trigger_mode`, and `override_native_triggers` controls cleanly!

## Verification Commands
- For T19-A (`df-inir`):
  ```bash
  ./ui/inir-plugin/check-qml.sh
  ./ui/inir-plugin/check-qml.sh --full-load
  python3 ui/inir-plugin/check-ipc.py --mock target/debug/dualfusiond
  ```
- For T19-B (`df-decky`):
  ```bash
  python3 -m unittest discover -s ui/steamos-decky/tests -v
  nix develop --command bash -c 'cd ui/steamos-decky && npx tsc --noEmit && npm run build && node tests/check-bundle.mjs'
  ```
