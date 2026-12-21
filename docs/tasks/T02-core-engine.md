# Task T02: `dualfusion-core` — Remapping, Curves, Gyro/FlickStick, Touchpad Mouse, Radial FSM, Audio-to-Haptics DSP & Latency Telemetry

## Objective

Implement `crates/dualfusion-core`, the zero-OS-dependency, hard-real-time input/mapping/DSP core of DualFusion Linux. It takes `dualfusion_proto::RawFrame` (and optional stereo audio buffers for Audio-to-Haptics) and produces deterministic mapped outputs (`Xbox360Output`, `Ds4Output`, `VirtualDs5Output`, `KeyboardMouseDelta`, `RadialStateSnapshot`, `OutputState47`, `OpsLogEntry`) with zero heap allocations on the hot path.

## Owned Files

- `Cargo.toml` (add `crates/dualfusion-core` to workspace members)
- `crates/dualfusion-core/**`
- `docs/tasks/T02-report.md`

Do NOT modify `crates/dualfusion-proto` or `crates/dualfusion-ipc` unless a strictly additive field/method is required (document if so).

## Technical Requirements

You may consult `/tmp/dualfusion-ref/src/Mapping.cs`, `/tmp/dualfusion-ref/src/Profiles.cs`, `/tmp/dualfusion-ref/src/RadialSession.cs`, and `/tmp/dualfusion-ref/src/Telemetry.cs` for behavior parity and ergonomics, while designing clean idiomatic Rust.

### 1. Profile Store & Per-Game Matching (`profiles.rs`)
- `Profile`:
  - `id: String`, `name: String`, `is_global: bool`
  - Matchers: `steam_app_ids: Vec<u32>`, `niri_app_ids: Vec<String>`, `process_names: Vec<String>`, `foreground_only: bool`
  - Independent transport modes: `wired_mode: OutputMode`, `bt_mode: OutputMode` (defaults: `Direct` wired, `VirtualDs5` or `Direct` BT, configurable)
  - `rumble_percent: u8` (`0..=100`), `speaker_volume: i8` (`-1` auto, `0..=100`), `lightbar_mode: LightbarMode` (`Off | Blue | Emerald | Purple | Red | CustomRgb(u8, u8, u8) | BatteryGradient`)
  - `adaptive_triggers: AdaptiveTriggerProfile` (sync flag + left/right `AdaptiveTriggerEffect` + optional global override precedence)
  - `left_stick` / `right_stick`: `StickConfig` (circular deadzone `0.0..0.5`, outer deadzone, response curve exponent/preset `Linear | Precision | Dynamic | Aggressive | Custom(f32)`, invert X/Y, swap sticks)
  - `l2_trigger` / `r2_trigger`: `TriggerConfig` (deadzone, hair-trigger / rapid-trigger threshold)
  - `gyro`: `GyroConfig` (`Off | RightStick | Mouse | FlickStick`, sensitivity, activation mode `Always | HoldL2 | HoldR2 | HoldTouch | ToggleMute`, smoothing, deadzone, calibration bias `[f32; 3]`, Flick Stick snap time ms)
  - `touchpad`: `TouchpadConfig` (`Native | Mouse | DialScroll`, sensitivity `20..=250`%, inertia `0..=100`%, press anti-jitter `45ms`, tap-to-click, 2-finger right-click, 2-finger scroll, dial region `Full | Left | Right`, Wayland gesture hooks)
  - `keyboard_preset`: `KeyboardConfig` (left/right stick mode `Off | Wasd | Arrows | Mouse | Scroll | DialScroll`, button-to-key/mouse-button bindings, built-in `desktop_default()` preset)
  - `button_map`: base layer + combo layer (chord modifier) + hold layer (`hold_threshold_ms`, short-press fires on release when hold is bound) + turbo/rapid-fire rate
  - `audio_to_haptics`: `AudioToHapticsConfig` (`enabled`, `gain`, `lowpass_hz`, `highpass_hz`, `threshold`, `stereo_separation`)
- JSON persistence with atomic write (`profiles.json.tmp` -> backup `profiles.json.bak` -> rename) and deterministic profile resolution priority: foreground match > active resident match > global default.

### 2. Stick Curves, Gyro & Flick Stick (`axes.rs`, `gyro.rs`)
- Circular deadzone with smooth rescaling (no sudden jump at deadzone edge) and anti-deadzone support.
- Gyro bias calibration (stationary sample accumulator -> zero-drift offset), delta-time scaled mouse/right-stick output, and true **Flick Stick**:
  - Deflecting right stick past outer threshold snaps yaw by `atan2(rx, -ry)` smoothly over `flick_time_ms` (default 100ms), then tracks continuous rotational delta around the rim!
  - Combine seamlessly with gyro pitch/yaw.

### 3. Laptop-Grade Touchpad Mouse + Radial Dial Scroll (`touchpad.rs`)
- Tracks 2-finger DualSense `1920x1080` coordinates with finger ID continuity:
  - Single-finger relative cursor with `20%..250%` sensitivity and exponential velocity inertia on lift-off (stops immediately on re-touch, click, profile switch, or radial open).
  - `45ms` press anti-jitter lock (suppresses accidental cursor drift while physically clicking the touchpad).
  - Single-finger tap -> left click, two-finger tap -> right click, left/right press zones, two-finger vertical/horizontal high-res scroll.
  - **Radial Dial Scroll**: tracks angular delta around touch centroid (clockwise = scroll down, counter-clockwise = scroll up) on `Full | Left | Right` touchpad lock zone OR stick outer rim!

### 4. `PsChordGuard`, `MuteTapDetector` & `RadialSession` FSM (`radial.rs`)
- Exact ergonomics from `docs/PROTOCOL.md` and `/tmp/dualfusion-ref/src/RadialSession.cs`:
  - `PsChordGuard`: `90ms` reserve window when radial trigger uses `PS`, `20ms` clean tap replay when `PS` released alone, `suppress_until_release(mask)` so consumed chord/wheel buttons NEVER leak into the game on release.
  - `MuteTapDetector`: immediate press when radial trigger isn't `MuteHold`; short-tap release (`<360ms`) toggles mute without opening wheel; holding `>=420ms` opens the radial wheel cleanly without toggling mute.
  - `RadialSession`:
    - Open/close state machine, 7-position anchor (`TopLeft | TopCenter | TopRight | Center | BottomLeft | BottomCenter | BottomRight`).
    - Right stick 5-sector selection (`Xbox360`, `Direct`, `VirtualDs5`, `Keyboard`, `Ds4`) with hysteresis and deadzone; release confirms mode switch.
    - Left stick Y continuous slider for `Rumble | SpeakerVol | AudioToHapticsGain` with smooth velocity.
    - Face button actions: `R1` quick remap toggle, `Triangle` pause/resume, `Square` toggle hide-physical, `Cross` save profile for foreground game, `Circle` cancel/close.
    - Produces `RadialStateSnapshot` directly compatible with `dualfusion-ipc`.

### 5. Global Audio-to-Haptics Real-Time DSP (`a2h.rs`)
- Zero-alloc stateful stereo DSP filter taking `48kHz` stereo game audio frames (`&[[i16; 2]]`):
  - High-pass filter (`~25Hz` DC/sub-rumble block) + configurable 2nd-order Butterworth low-pass (`80..300Hz`, default `180Hz`)
  - Soft-knee noise gate (`threshold`), gain scaling, tanh soft-clipper (prevents voice-coil harsh clipping), stereo separation blend
  - Outputs stereo `i16` haptics frames ready to feed directly into `dualfusion_proto::bt_audio::decimate_512_to_32_haptics` (BT) or 4ch RL/RR USB audio!

### 6. Polling Latency Histogram & Ops Log Ring (`telemetry.rs`)
- Fixed-size microsecond inter-packet latency histogram (zero alloc, computes exact `hz`, `p50_us`, `p95_us`, `p99_us`, `max_us`, `jitter_us`, and bucket distribution for UI visualization).
- Fixed-capacity ring buffer for dual-column `OpsLogEntry` (only records when subscriber active & not paused/direct).

### 7. Unified Engine Pipeline (`engine.rs`)
- `FusionEngine::process_frame(raw: RawFrame, now_us: u64, ...) -> EngineStepOutput`
- Handles all 5 modes (`Direct`, `Xbox360`, `Ds4`, `Keyboard`, `VirtualDs5`), paused state, wired/BT mode auto-switching, `PsChordGuard`, `MuteTapDetector`, `RadialSession`, touchpad mouse, gyro/FlickStick, adaptive triggers, and telemetry updates — **zero heap allocations inside `process_frame`**.

## Verification Commands (All Must Pass)

```bash
nix develop -c cargo fmt --all -- --check
nix develop -c cargo clippy --workspace --all-targets -- -D warnings
nix develop -c cargo test --workspace
```

## Definition of Done
- Comprehensive unit tests covering: profile resolution & atomic save/load, stick curves/deadzones, Flick Stick 90°/180° snap + rim turn, touchpad inertia & 45ms anti-jitter & dial scroll, `PsChordGuard` 90ms window & no-leak suppression, `MuteTapDetector` short-tap vs hold, `RadialSession` 5-sector selection & slider & button actions, Audio-to-Haptics DSP frequency response (passes 80Hz sine, attenuates 4kHz sine, respects threshold), latency histogram percentiles, and full `FusionEngine` 5-mode pipeline.
- All verification commands exit `0` with zero warnings.
- Write concise report to `docs/tasks/T02-report.md`.
