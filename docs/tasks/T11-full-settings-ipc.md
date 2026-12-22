# T11 — Full Profile Editing, App Global Settings, System Health & OpsLog Backend

## Goal
Expose the complete DualFusion feature set (already implemented in `dualfusion-core`) and add software-level global settings (`AppSettings`), full profile editing/management, live gyro calibration, Linux system health checks, diagnostic report generation, and persistent OpsLog retrieval over the existing `dualfusiond` Unix socket IPC and `dualfusionctl` CLI — while preserving **100% backwards compatibility** with all existing `dualfusion-ipc` `v1` requests/responses and **zero heap allocations on the RT input/haptics hot path**.

Reference upstream DualFusion (`/tmp/dualfusion-ref`) for behavior and edge cases where helpful (`src/Profiles.cs`, `winui/General.cs`, `winui/Appearance.cs`, `winui/DebugReport.cs`).

## Scope & Owned Files
- `crates/dualfusion-core/src/radial.rs` (expand `RadialTrigger` with `TouchOptions` and `L1R1Options`)
- `crates/dualfusion-core/src/profiles.rs` (add `AppSettings`, `SurfaceStyle`, `AccentPreset`, `UiScale`, `AppLanguage` + atomic `settings.json` load/save, and helper `Profile::reset_parameters()`)
- `crates/dualfusion-core/src/lib.rs` (re-export `AppSettings` and related enums)
- `crates/dualfusion-core/src/engine.rs` (support `RadialTrigger::TouchOptions` and `RadialTrigger::L1R1Options`, plus `AppSettings` radial/auto-switch hooks if needed)
- `crates/dualfusion-daemon/src/control.rs` (load/save `AppSettings`, keep ring buffer of recent `OpsLogEntry`s, implement all new `Extra` IPC ops, respect `auto_switch`, `allow_bt_mic`, `bt_audio_headset`, `radial_trigger`, `radial_anchor`, `slider_target`, add `system_health` & `get_diagnostics_report`, live gyro calibration trigger)
- `crates/dualfusion-daemon/src/worker.rs` (if needed to apply gyro bias calibration or forward updated `AppSettings` radial overrides without RT allocations)
- `crates/dualfusion-daemon/src/main.rs` (pass config dir to `Control` for `settings.json` load/save)
- `crates/dualfusion-cli/src/main.rs` (add CLI subcommands for `settings`, `profile show/delete/reset/desktop-preset`, `diag-report`, `ops-log`)
- Tests across `crates/dualfusion-core`, `crates/dualfusion-daemon`, `crates/dualfusion-cli`

**DO NOT touch**: `ui/*`, `/etc/nixos/*`, `packaging/*`, `nix/*`, or existing `dualfusion-ipc` v1 wire contract (keep `crates/dualfusion-ipc` tests 100% intact and passing; add new daemon commands via `control.rs`'s `Extra` enum as the codebase already does for `profile_list`, `poll_info`, `audio_route`, etc.).

## Detailed Requirements

### 1. Expand `RadialTrigger` (`dualfusion-core/src/radial.rs` & `engine.rs`)
Add upstream triggers to `RadialTrigger`:
- `Disabled`
- `MuteHold` (default, 420ms hold)
- `PsOptions` (`PS | OPTIONS`)
- `PsCreate` (`PS | CREATE`)
- `TouchOptions` (`TOUCHPAD | OPTIONS`)
- `L1R1Options` (`L1 | R1 | OPTIONS`)

Ensure `TouchOptions` and `L1R1Options` fire immediately when all chord buttons are simultaneously pressed and suppress those chord buttons until release (no repeat trigger while held, zero allocations). Add unit tests in `dualfusion-core`.

### 2. Software Global Settings (`AppSettings` in `dualfusion-core/src/profiles.rs`)
Add `AppSettings` (`#[serde(default)]`) with atomic `load(dir)` / `save(dir)` to `<dir>/settings.json` (same atomic temp+rename pattern as `ProfileStore`):
```rust
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SurfaceStyle {
    #[default]
    Solid,
    Frosted,
    Ultra,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccentPreset {
    #[default]
    Champagne,
    Aurora,
    Cobalt,
    Orchid,
    Emerald,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UiScale {
    Compact,
    #[default]
    Standard,
    Comfortable,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppLanguage {
    #[default]
    ZhCn,
    En,
    System,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub auto_switch: bool,          // default: true
    pub hud_enabled: bool,          // default: true
    pub hud_anchor: ScreenAnchor,   // default: ScreenAnchor::BottomCenter
    pub radial_anchor: ScreenAnchor,// default: ScreenAnchor::Center
    pub radial_trigger: RadialTrigger, // default: RadialTrigger::MuteHold
    pub slider_target: SliderTarget,// default: SliderTarget::Rumble
    pub allow_bt_mic: bool,         // default: true
    pub bt_audio_headset: bool,     // default: false
    pub compact_mode: bool,         // default: false
    pub surface_style: SurfaceStyle,// default: SurfaceStyle::Solid
    pub accent_preset: AccentPreset,// default: AccentPreset::Champagne
    pub ui_scale: UiScale,          // default: UiScale::Standard
    pub language: AppLanguage,      // default: AppLanguage::ZhCn
}
```
Also add `Profile::reset_parameters(&mut self)` which resets all input/feel/output parameters to `Profile::default()` while preserving `id`, `name`, `is_global`, `steam_app_ids`, `niri_app_ids`, `process_names`, `foreground_only`.

### 3. Extended Daemon IPC Operations (`crates/dualfusion-daemon/src/control.rs`)
Add the following ops to `Extra` (all returning `{"id": id, "status": "ok", "data": ...}` or standard `error`):

1. `get_app_settings` -> returns `AppSettings` JSON.
2. `set_app_settings { patch: Value }` (accepts partial JSON object merged onto current `AppSettings`, validates via deserialization into `AppSettings`, saves `settings.json`, and immediately applies runtime side effects):
   - Updates `self.settings`
   - Applies `radial_trigger`, `radial_anchor`, `slider_target` to the active profile / engine immediately (so changing radial trigger or anchor in Software Settings takes effect live!)
   - Applies `bt_audio_headset` via `self.audio.set_route(headset)`
   - Applies `auto_switch`: if disabled, stops auto-switching on foreground changes
   - Returns updated `AppSettings` in `data`.
3. `reset_app_settings` -> resets `AppSettings::default()`, saves, applies side effects, returns updated `AppSettings`.
4. `profile_list` (existing, keep compatible! Ensure each item in `data` has at least `id`, `name`, `is_global`, `wired_mode`, `bt_mode`, `foreground_only`, `steam_app_ids`, `niri_app_ids`, `process_names`).
5. `profile_get { id: Option<String> }` -> if `id` is `None`, returns the currently active/editing full `dualfusion_core::Profile` JSON; otherwise looks up by `id`.
6. `profile_patch { id: Option<String>, patch: Value }` -> loads target profile (defaults to active editing profile if `id` is `None`), performs a deep-merge of JSON object `patch` onto the serialized `Profile` JSON (preserving `id` and `is_global` immutability), deserializes back into `Profile`, runs full store validation, persists `profiles.json`, hot-applies to worker if active, and returns the updated full `Profile` JSON.
   - Note: deep-merge should merge nested JSON objects (`left_stick`, `right_stick`, `l2_trigger`, `r2_trigger`, `gyro`, `touchpad`, `button_map`, `keyboard_preset`, `adaptive_triggers`, `audio_to_haptics`), while replacing arrays, primitives, and tagged enums (like `curve`, `lightbar_mode`, `adaptive_triggers.left`/`right`) cleanly. Handle `lightbar_mode` and `curve` serde enums cleanly!
7. `profile_select { id: String }` -> selects an existing profile as the active/editing profile and hot-applies it to the worker, returning the full `Profile`.
8. `profile_delete { id: String }` -> deletes a non-global profile (error if `is_global` or not found). If it was active, falls back to global profile. Persists `profiles.json`.
9. `profile_apply_desktop_preset { id: Option<String> }` -> applies `KeyboardConfig::desktop_default()` + sets `touchpad.mode = TouchpadMode::Mouse`, `touchpad.tap_to_click = true`, `touchpad.two_finger_scroll = true` to the profile, persists & hot-applies, returns updated full `Profile`.
10. `profile_clear_keyboard_preset { id: Option<String> }` -> clears `keyboard_preset` (`KeyboardConfig::default()`), persists & hot-applies, returns updated full `Profile`.
11. `profile_reset { id: Option<String> }` -> calls `reset_parameters()`, persists & hot-applies, returns updated full `Profile`.
12. `calibrate_gyro { reset: Option<bool> }` -> if `reset == Some(true)`, zeros `profile.gyro.bias`; otherwise samples current raw gyro reading (or averages recent stationary samples captured in `Control`) to update `profile.gyro.bias`, persists & hot-applies, and returns `{ "bias": [x, y, z] }`.
13. `get_system_health` -> inspects Linux runtime health (without spawning slow subprocesses or failing on missing files):
    - `uhid_accessible: bool` (checks `/dev/uhid` read/write metadata/access)
    - `uinput_accessible: bool` (checks `/dev/uinput` read/write access)
    - `hidraw_count: usize` (count of `/dev/hidraw*`)
    - `acl_helper_present: bool` (checks `/run/wrappers/bin/dualfusion-acl-helper` or `PATH`)
    - `pipewire_online: bool` (`self.bus.audio.online` or `true` in mock)
    - `usb_sink_ready: bool` (`self.bus.audio.usb_available`)
    - `jspoll_ready: bool` (`usbhid.jspoll == 1`)
    - `config_dir: String`
    - `version: String` (`env!("CARGO_PKG_VERSION")`)
14. `get_ops_log { limit: Option<usize> }` & `clear_ops_log` -> maintain a bounded `VecDeque<OpsLogEntry>` (cap 200) in `Control` populated whenever `self.logs.send(log)` fires (and also record significant control actions like mode switches, pause/resume, hide physical, profile switch, trigger preset changes so the OpsLog is genuinely informative even when no controller is streaming!), returning the array of entries in `get_ops_log`.
15. `get_diagnostics_report` -> generates a clean, privacy-safe plain-text multi-line diagnostics summary containing version, kernel/OS, `system_health`, `poll_info`, `bt_debug`, `app_settings`, active profile summary, health warnings, and last 20 ops log entries, returned as `{"report": "..."}`.

### 4. CLI Support (`crates/dualfusion-cli/src/main.rs`)
Add concise subcommands:
- `dualfusionctl settings show` / `dualfusionctl settings reset`
- `dualfusionctl profile list` / `dualfusionctl profile show [id]` / `dualfusionctl profile select <id>` / `dualfusionctl profile delete <id>` / `dualfusionctl profile reset [id]` / `dualfusionctl profile desktop-preset [id]`
- `dualfusionctl health`
- `dualfusionctl diag-report`
- `dualfusionctl ops-log [--clear]`

## Verification Commands
Run ALL of the following and ensure 100% pass:
```bash
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
Plus an E2E test (in `crates/dualfusion-daemon` tests) verifying `get_app_settings` -> `set_app_settings` -> persistence reload, `profile_get` -> `profile_patch` (sticks, rapid_trigger, gyro, touchpad, lightbar, button_map, keyboard_preset) -> `profile_apply_desktop_preset` -> `profile_reset` -> `profile_delete`, `get_system_health`, `get_ops_log`/`clear_ops_log`, and `get_diagnostics_report`.

Write a short summary report to `docs/tasks/T11-report.md` when done.
