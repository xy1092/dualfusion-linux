# T14 — Sync SteamOS Decky Loader Plugin with T11 Full Settings, Feel, Axes & Profiles

## Goal
Upgrade the SteamOS Decky Loader QAM plugin (`ui/steamos-decky/`) so Steam Deck Gaming Mode users also get full access to the T11 backend capabilities (gamepad-friendly QAM sections & modals):
1. `main.py`: expose T11 IPC ops (`get_app_settings`, `set_app_settings`, `reset_app_settings`, `profile_get`, `profile_patch`, `profile_select`, `profile_delete`, `profile_apply_desktop_preset`, `profile_reset`, `calibrate_gyro`, `get_system_health`, `get_ops_log`, `clear_ops_log`, `get_diagnostics_report`, `set_audio_route`).
2. `src/bridge.ts`: typed TypeScript wrappers for all new Python RPC methods.
3. `src/components/`:
   - `AxesFeelPanel.tsx` (new): Quick QAM section for Stick curve preset & deadzone, Rapid Trigger toggle, Gyro mode (`Off / RightStick / Mouse / FlickStick`) + activation + 1-click calibrate, Touchpad mode (`Native / Mouse / DialScroll`), Lightbar color (`Off / Blue / Emerald / Purple / Red / BatteryGradient`), and 1-click Desktop KB/Mouse preset!
   - `AppSettingsPanel.tsx` (new): Quick QAM section for `auto_switch`, `hud_enabled`, `radial_trigger` (6 options), `radial_anchor` (7 options), `slider_target` (`rumble / speaker_vol / a2h_gain`), `bt_audio_headset` (Speaker vs 3.5mm Headset), `allow_bt_mic`, plus Profile switcher/delete/reset!
   - Upgrade `TriggerPanel.tsx`: add Scope (`profile / global`), L2/R2 sync toggle, and SlopeFeedback / Vibration / Weapon / Feedback parameter controls.
   - Upgrade `DiagnosticsModal.tsx`: show `system_health` checks (`uhid`, `uinput`, `hidraw`, `usbhid.jspoll=1`, `PipeWire`, `acl-helper`), live OpsLog entries, and a button to fetch/view the privacy-safe diagnostics report.
4. `src/index.tsx`: integrate `AxesFeelPanel` and `AppSettingsPanel` cleanly into the Decky QAM layout (keeping gamepad D-pad/stick focus navigation smooth and readable at 800p Steam Deck width).
5. `tests/test_bridge.py`: expand Python unit/mock-socket tests to cover the new RPC methods (including `profile_id` parameter forwarding so top-level numeric `id` is never shadowed).

## Scope & Owned Files
- `ui/steamos-decky/main.py`
- `ui/steamos-decky/src/**`
- `ui/steamos-decky/tests/**`
- `docs/tasks/T14-report.md`

**DO NOT touch**: `crates/*`, `ui/inir-plugin/*`, `/etc/nixos/*`, `packaging/*`.

## Important Wire Protocol Notes
Inspect `crates/dualfusion-daemon/src/control.rs` (`enum Extra`):
- Profile ops use `profile_id` (NEVER `id`):
  - `profile_get`: optional `profile_id`
  - `profile_patch`: optional `profile_id`, required `patch` object
  - `profile_select`: required `profile_id`
  - `profile_delete`: required `profile_id`
  - `profile_apply_desktop_preset`: optional `profile_id`
  - `profile_clear_keyboard_preset`: optional `profile_id`
  - `profile_reset`: optional `profile_id`
- App settings ops: `get_app_settings`, `set_app_settings { patch }`, `reset_app_settings`.
- Other ops: `calibrate_gyro { reset }`, `get_system_health`, `get_ops_log { limit }`, `clear_ops_log`, `get_diagnostics_report`, `audio_route { headset }`.
- Keep stdlib-only Python in `main.py` (ZERO third-party pip packages — must run on immutable SteamOS Python!).

## Verification Commands
Run inside `ui/steamos-decky/` (use `nix develop` if `npm`/`node` isn't on default PATH):
```bash
python3 -m unittest discover -s ui/steamos-decky/tests -v
cd ui/steamos-decky && npx tsc --noEmit && npm run build && node tests/check-bundle.mjs
```
Write a concise report to `docs/tasks/T14-report.md`.
