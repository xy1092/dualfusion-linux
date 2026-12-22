# T17 — Input parity and control-plane consistency

Paths below use C = `crates/dualfusion-core/src`, D = `crates/dualfusion-daemon/src`.

- **Input:** 45 ms tap replay, hybrid keyboard/mouse layers including Direct, six ordered chords with source latching, swipe pulses and split-click sources. Legacy 24-slot arrays load into 26 slots. uinput sends modifiers before keys and releases them last (C/mapping.rs:6,137; C/touchpad.rs:74; C/engine.rs:117; D/worker.rs:505; D/linux/uinput_out.rs:200).
- **Guide, mute and gyro:** Auto/Native retain native Guide; Disabled removes it. Pause, mute bindings and ToggleMute no longer toggle the microphone unintentionally. Stick deflection uses angular rate, mouse displacement integrates time. Calibration averages a recent stationary window, requiring 32 full samples outside mock (C/engine.rs:429; C/gyro.rs:29,206; D/control.rs:443,1232).
- **Profiles:** Setters persist; live parameter changes preserve the input pipeline, open wheel and A2H history. Explicit selection sets editing and active IDs; automatic focus changes only the active ID. Omitted edit/export selectors use the editing ID. Background Niri windows participate in MRU selection. Binding changes and auto-switch enablement re-evaluate focus. Appearance-only settings do not enable radial overrides (D/control.rs:393,772,805; D/monitors.rs:495; C/a2h.rs:47).
- **Radial and IPC:** A separate bounded action queue and profile epochs prevent stale slider/confirm actions crossing profile switches. Foreground save uses the wheel's app and preview, preserving existing identity and bindings. Read `quick_remap_seq` and `state_revision` from `get_state` or `get_control_meta`; v1 event structs are unchanged (D/worker.rs:72; D/control.rs:437,947,1127,1363).
- **Transfer:** `dualfusionctl profile export [ID] > profile.json` and `dualfusionctl profile import profile.json`. IPC `profile_import.target_profile_id` retains target identity and bindings. Audio and key validation runs at the store boundary (D/control.rs:1132; C/profiles.rs:338,420; crates/dualfusion-cli/src/main.rs:138,222).
- **PipeWire:** Target binding reads the selected source without copying the previous mute value. Writes require observed Props or return an error. Auto volume follows the default sink with an 80% fallback; speaker tests use a temporary 25% minimum (D/pipewire.c:205,245; D/pipewire_bridge.rs:135; D/bt_pacer.rs:301).

## Verification

```text
nix develop --command cargo fmt --check  -> exit 0
nix develop --command cargo clippy --workspace --all-targets -- -D warnings  -> exit 0
nix develop --command cargo test --workspace  -> exit 0
nix develop --command python3 ui/inir-plugin/check-ipc.py --mock target/debug/dualfusiond  -> exit 0
Workspace: 163 passed; 0 failed; 0 ignored.
PASS v1: 13 operations + speaker_test, modes, topics, test kinds, NDJSON framing
 DEBUG qml: PASS radial close + diagnostics teardown
```

Mock restart, CLI round-trip, repeated R1 and live wheel tests passed (crates/dualfusion-daemon/tests/mock_e2e.rs:652,715). Allocation counters passed on exercised steady-state paths. Also ran the opt-in isolated PipeWire graph test: observed mute/unmute and missing-source rejection. No physical controller, real desktop sink, acoustic level, SteamOS or hardware latency verification. No UI source changes.
