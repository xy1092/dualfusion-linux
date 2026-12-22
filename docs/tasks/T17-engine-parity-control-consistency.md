# T17 — Input Engine Parity (HybridKeys / Chords / Swipes / Split Click) & Control-Plane Consistency

## Engineering Principle (CRITICAL)
**Keep it direct, clean, and idiomatic — follow `/tmp/dualfusion-ref` directly instead of over-defensive boilerplate!** Every feature should cleanly solve the exact user goal with minimal indirection and zero steady-state RT heap allocations.

Read `docs/AUDIT-REPORT.md` sections `H13`, `I1`–`I4`, `S1`–`S7`, `U4`, `U6`, and P1 Input Parity before coding.

## Scope & Owned Files
- `crates/dualfusion-core/src/**` (and `crates/dualfusion-core/tests/**`)
- `crates/dualfusion-daemon/src/control.rs`
- `crates/dualfusion-daemon/src/worker.rs`
- `crates/dualfusion-daemon/src/monitors.rs`
- `crates/dualfusion-daemon/src/pipewire.c` & `crates/dualfusion-daemon/src/pipewire_bridge.rs` (ONLY for `H13` real mic mute readback & `U6` real system sink volume follow / test tone!)
- `crates/dualfusion-cli/src/main.rs` (`profile export/import`)
- Tests in `crates/dualfusion-daemon/tests/mock_e2e.rs`

**DO NOT touch**: `crates/dualfusion-overlay/*`, `nix/*`, `packaging/*`, `.github/*`, `ui/*`, `/etc/nixos/*`.

## Part A — Real Bug Fixes from Audit (`H13`, `I1–I4`, `S1–S7`, `U4`, `U6`)

1. **H13 — Safe Mic Mute Target Switching (`control.rs`, `pipewire.c`, `pipewire_bridge.rs`)**:
   - `mute_target` op MUST bind to the new target and **read back** the new target's actual mute state (never push the old target's `muted` boolean onto the new mic!).
   - Return real success/error when `set_mic_mute` cannot find or mute the target node.
2. **I1 — Short-Press Hold Replay Window (`core/mapping.rs`)**:
   - Follow upstream `Mapping.cs:602-615`: when a button with a `hold` binding is released before `hold_threshold_ms`, replay its base/combo press for **45 ms** (`45_000 us`) instead of a single 1ms frame so polling games never drop quick taps!
3. **I2 — Mute & Touchpad Click Consumption (`core/engine.rs`, `core/gyro.rs`, `worker.rs`)**:
   - Only consume/strip `MUTE` when radial `MuteHold` is active OR no explicit `button_map` binding targets `MUTE`.
   - Gate `MuteTapDetector` by `!paused`, and do NOT trigger real mic mute when `GyroActivation::ToggleMute` or a `MUTE` remap owns the tap!
4. **I3 — Multi-Sample Gyro Calibration & Report-Rate-Independent Right Stick (`core/gyro.rs`, `core/engine.rs`, `control.rs`, `worker.rs`)**:
   - Fix right-stick gyro output to scale from **angular rate** (NOT multiplied by `dt`!), so 250Hz and 1000Hz produce identical deflection for the same angular speed! (Mouse mode still integrates `rate * dt`.)
   - For `calibrate_gyro { reset: false }`: use `GyroCalibration` in `worker.rs` (or `Control`) to accumulate stationary samples over ~500ms (or recent ring of N>=32 stationary samples) and compute the real average bias, rather than grabbing a single jittery frame! Keep mock mode working immediately with available samples.
5. **I4 & S5 & U4 — Clean Radial Actions, Preserved Bindings & Monotonic `quick_remap_seq` (`core/radial.rs`, `control.rs`, `worker.rs`)**:
   - Keep `quick_remap_seq: u64` in `Control` (exposed in `get_state` / `state` JSON via `extra` or snapshot helper — check `get_state` & `state` event without breaking `dualfusion-ipc` `v1` struct deserialization!) — actually, to avoid breaking `DaemonStateSnapshot` v1 tests, expose `quick_remap_seq: u64` in `get_state` / `get_control_meta` OR add `#[serde(default, skip_serializing_if = "Option::is_none")]` optional fields on `DaemonStateSnapshot` ONLY IF all `dualfusion-ipc` tests still pass! Check `crates/dualfusion-ipc/src/tests.rs` first; if adding optional fields with `#[serde(default, skip_serializing_if = "Option::is_none")]` breaks nothing, or even simpler: expose `quick_remap_seq` & `state_revision` in `get_state` and emit `OpsLog` / lightweight event or optional field! Pick the cleanest zero-breakage way so pressing R1 repeatedly ALWAYS increments `quick_remap_seq` and never sticks as a health warning!
   - When saving foreground profile from radial (`save_foreground`), if a profile already exists for that foreground app, **preserve** its existing `name`, `foreground_only`, and extra app bindings while updating its parameters cleanly (like upstream `WithParametersFrom`)!
6. **S1 + S2 + S3 + S6 + S7 — Clean Persistence & Zero-Disruption Live Parameter Updates (`control.rs`, `core/engine.rs`, `core/a2h.rs`)**:
   - **S1**: Make `set_mode`, `set_rumble`, `set_speaker_volume`, `set_audio_to_haptics`, `set_triggers(profile)` cleanly persist to `profiles.json` (just like upstream `DualFusion` auto-commits changes cleanly!), and track distinct `editing_profile_id` vs `active_profile_id` (`profile_select` selects editing/active explicitly, and `profile_patch` targets `profile_id` without accidentally contaminating another profile!).
   - **S3**: Do NOT flip `override_radial = true` unless the `set_app_settings` patch actually touches `radial_trigger`, `radial_anchor`, or `slider_target`! And immediately re-run `follow_focus` when `auto_switch` is toggled ON or profile bindings are edited!
   - **S4**: Track `running_order` (MRU) for `WhileRunning` resident profiles, and include open Niri background windows in `monitors.rs` `resident` list!
   - **S6**: Add a lightweight `Update::LiveParams` (rumble, speaker, A2H, triggers, lightbar) on `worker.rs` / `engine.rs` that updates active parameters IN PLACE **without calling `set_profile()`** — never closing the radial wheel, never clearing held buttons/turbo/gyro toggle, and never zeroing A2H filter state when only `gain` / `threshold` / `rumble_percent` changes!
   - **S7**: Run the exact same `validate_audio` & keycode validation in `ProfileStore::validate` / `ProfileUpsert` / `ProfilePatch` so stored values always match runtime values!
   - **U6**: When `speaker_volume == -1` ("Auto / Follow"), read or mirror the PipeWire default sink volume (falling back cleanly to 80% if unavailable) instead of silently showing 0% in radial; and allow `speaker_test` tone to play at a safe audible floor even if speaker volume is 0.

## Part B — Upstream P1 Input Engine Parity (Clean & Direct, Following `/tmp/dualfusion-ref`)

1. **HybridKeys (Gamepad + Keyboard Combo Shortcuts in Any Mode)** (`core/mapping.rs`, `core/engine.rs`, `devices.rs`):
   - Extend `ButtonBinding` with optional `hybrid_key: Option<KeyAction>` (and `combo_hybrid`, `hold_hybrid`), where `KeyAction` supports `{ key: u16, modifiers: u8 }` (Ctrl/Shift/Alt/Super bitmask) or `Mouse(MouseButton)`.
   - When a button has a hybrid keyboard/mouse action in Xbox360/DS4/VirtualDs5/Direct mode, emit the keyboard/mouse event through the auxiliary `uinput` device cleanly (zero RT allocs)!
2. **Two-Key Chords (up to 6 pairs)** (`core/mapping.rs`, `core/profiles.rs`, `core/engine.rs`):
   - Add `chords: Vec<ChordBinding>` (max 6, `#[serde(default)]` on `Profile`), where `ChordBinding { key_a: u8, key_b: u8, target_button: u32, target_key: Option<KeyAction> }`.
   - Follow upstream `Mapping.cs:558-577`: evaluate in order, consume `key_a` and `key_b` when pressed simultaneously, latch until released, emit either gamepad button or hybrid keyboard action!
3. **Touchpad 4-Way Swipes Wired to Real Output + Left/Right Split Click** (`core/touchpad.rs`, `core/mapping.rs`, `core/engine.rs`):
   - Add `swipe_targets: [SwipeAction; 4]` (Up/Down/Left/Right -> `None | Button(u32) | Key(KeyAction)`) to `TouchpadConfig` (`#[serde(default)]`), and wire `Touchpad`'s detected swipe gesture in `engine.rs` to emit a clean 45ms gamepad button pulse or keyboard shortcut pulse!
   - Add `touch_split_click: bool` (`#[serde(default)]`) to `Profile` / `TouchpadConfig`: when enabled, clicking touchpad with `x < 960` emits synthetic `TOUCH_LEFT` (bit 24) and `x >= 960` emits `TOUCH_RIGHT` (bit 25) (extend `BUTTONS` cleanly from 24 to 26 or map cleanly in `ButtonMap` with serde backwards compatibility for 24-element arrays!).
4. **GuideMethod & Expanded Gyro Activation** (`core/profiles.rs`, `core/gyro.rs`, `core/engine.rs`):
   - Add `guide_method: GuideMethod` (`Auto | Native | Disabled`, default `Auto`) to `Profile`.
   - Add `GyroTriggerMode` (`Hold | Suppress | Toggle | Always`) + `HoldTouchLeft` / `HoldTouchRight` to `GyroConfig` (`#[serde(default)]`).
5. **Full Profile JSON Export & Import (`profile_export`, `profile_import` + CLI)**:
   - Add `profile_export { profile_id: Option<String> }` -> returns `{ "json": "<pretty validated Profile JSON>" }`.
   - Add `profile_import { json: String, target_profile_id: Option<String> }` -> validates full `Profile` JSON, if `target_profile_id` is given preserves its id/bindings (`WithParametersFrom`), otherwise adds/updates profile safely, persists & hot-applies!
   - Add `dualfusionctl profile export [id]` and `dualfusionctl profile import <file>`.

## Verification Commands
Run inside `nix develop --command ...`:
```bash
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
python3 ui/inir-plugin/check-ipc.py --mock target/debug/dualfusiond
```
Write a concise report to `docs/tasks/T17-report.md`.
