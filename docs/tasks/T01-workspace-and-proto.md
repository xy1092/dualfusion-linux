# Task T01: Workspace Bootstrap, Nix Flake DevShell, `dualfusion-proto` & `dualfusion-ipc`

## Objective

Bootstrap the `/home/xy/projects/dualfusion-linux` Rust workspace and Nix Flake development shell, and implement the first two foundation crates with 100% deterministic unit test coverage:
1. `crates/dualfusion-proto`: Complete DualSense / DualSense Edge USB & Bluetooth HID codec, CRC32-IEEE, adaptive trigger encoders, `0x02 -> 0x31` passthrough body preparation, `0x32` / `0x36` BT haptics/audio packet builders, `0xD4` mic subpacket parser, and 2nd-order Butterworth LPF (`fc = 1150Hz @ 48kHz`) + 512→480 linear/cubic resampler helpers.
2. `crates/dualfusion-ipc`: Versioned NDJSON Unix-socket IPC request/response/event types matching `ARCHITECTURE.md` section 4, with round-trip serialization tests.

## Owned Files

- `flake.nix` (devShell with Rust toolchain `rustc`, `cargo`, `clippy`, `rustfmt`, `pkg-config`, `clang`, `pipewire`, `libopus`, `udev`, `libxkbcommon`, `wayland`, `nodejs`, `pnpm`, `nixfmt`; initial `packages.default` placeholder or workspace build)
- `Cargo.toml` (workspace manifest, Rust 2021/2024 edition supported by nixpkgs rustc)
- `.gitignore`
- `crates/dualfusion-proto/**`
- `crates/dualfusion-ipc/**`
- `docs/tasks/T01-report.md` (concise completion summary)

Do NOT modify `AGENTS.md`, `ARCHITECTURE.md`, `docs/PROTOCOL.md`, or `docs/ROADMAP.md`.

## Technical Requirements

### 1. Nix Flake (`flake.nix`)
- Follow nixpkgs `github:NixOS/nixpkgs/nixos-unstable` or local flake registry / pinned `nixos-26.11` (note: check what nixpkgs is cached locally or use `nixos-26.11` matching `/etc/nixos/flake.nix` so `nix develop` is instant and hits the local nix store!).
- Verify `nix develop -c cargo --version` works cleanly.

### 2. `crates/dualfusion-proto`
Read `docs/PROTOCOL.md` (and you may also consult `/tmp/dualfusion-ref/src/Devices.cs` and `/tmp/dualfusion-ref/src/BluetoothPacer.cs` for exact byte offsets and edge cases). Implement:
- `ControllerModel` (`DualSense`, `DualSenseEdge`), `Transport` (`Usb`, `Bluetooth`), USB VID/PID constants.
- `crc32_bt(seed: u8, data: &[u8]) -> u32` with table-driven fast IEEE CRC32 (`0xEDB88320`) and test vectors for `0xA1`, `0xA2`, `0xA3`.
- `RawFrame` (zero-alloc `Copy` struct): sticks `u8`, analog triggers `u8`, button bitmask (`u32`, including DualSense Edge FnL/FnR/LB/RB, PS, TouchClick, Mute), gyro `[i16; 3]`, accel `[i16; 3]`, sensor timestamp `u32`, 2 `TouchPoint` (`active`, `id`, `x`, `y`), `BatteryState` (`percent`, `charging`, `full`), `is_basic_bt: bool`.
- `parse_usb_input(&[u8]) -> Result<RawFrame, ProtoError>` (`0x01`, 64B) and `parse_bt_input(&[u8]) -> Result<RawFrame, ProtoError>` (`0x31` 78B with optional CRC check, plus `0x01` 10B basic report guard that NEVER sets Mute bit from rolling counter!).
- `AdaptiveTriggerEffect` enum (`Off`, `Feedback`, `Weapon`, `Vibration`, `MultiFeedback`, `SlopeFeedback`, `MultiVibration`, `Raw([u8; 11])`) with `encode(&self, out: &mut [u8; 11])`.
- `OutputState47`: builder for the 47-byte common body (rumble, adaptive triggers, RGB lightbar, player LEDs, mic mute LED), plus:
  - `prepare_bt_passthrough_body47(...)` (matching DualFusion's `PreparePassthroughBody47` semantics: rumble scaling, clearing classic rumble when `voice_coil_active && motors==(0,0)`, clearing `0xF0` audio bits, setting `body[1] |= 0x40; body[36] = 0x00`, preserving mic DSP bit when `preserve_mic`).
  - `prepare_usb_passthrough_body47(...)` (rumble scaling, optional trigger/lightbar/rumble/mic-led overrides).
- `write_usb_output_02(&OutputState47, &mut [u8; 48])` and `write_bt_output_31(seq: u8, &OutputState47, &mut [u8; 78])`.
- `bt_audio` module:
  - `BiquadLpf` (2nd-order Butterworth `fc = 1150 Hz @ 48 kHz`), `decimate_512_to_32_haptics(stereo_512: &[[i16; 2]; 512], lpf_l: &mut BiquadLpf, lpf_r: &mut BiquadLpf, out: &mut [u8; 64])`.
  - `resample_512_to_480_stereo(in_512: &[[i16; 2]; 512], out_480: &mut [[i16; 2]; 480])`.
  - `write_bt_report_32(...)` (142B logical + CRC32) and `write_bt_report_36(...)` (398B logical + CRC32) matching DualSense BT audio/haptics framing in `/tmp/dualfusion-ref/src/BluetoothPacer.cs`.
  - `extract_bt_mic_d4_subpacket(bt_in: &[u8]) -> Option<&[u8]>` for `0xD4` uplink packets.
- Zero heap allocations in all hot-path parse/encode functions.

### 3. `crates/dualfusion-ipc`
Implement strongly-typed `serde` structs/enums for the `v1` NDJSON protocol in `ARCHITECTURE.md` section 4:
- `OutputMode` (`Direct`, `Xbox360`, `Ds4`, `Keyboard`, `VirtualDs5`)
- `IpcRequest`, `IpcEnvelope`, `IpcResponse`, `IpcEvent`
- `DaemonStateSnapshot`, `RadialStateSnapshot`, `TelemetrySnapshot`, `BtDebugSnapshot`, `OpsLogEntry`, `ProfileDto`, `AdaptiveTriggerDto`, `AudioToHapticsConfig`, `PollingStats`, `ForegroundAppInfo`
- Helper framing functions (`encode_line`, `decode_line`) with strict size limits (`<= 1 MiB`) and serde round-trip tests covering every variant.

## Verification Commands (All Must Pass)

```bash
nix develop -c cargo fmt --all -- --check
nix develop -c cargo clippy --workspace --all-targets -- -D warnings
nix develop -c cargo test --workspace
```

## Definition of Done
- Git repo initialized in `/home/xy/projects/dualfusion-linux` (do not commit broken code; clean `git status` or clean initial commit is fine).
- All verification commands exit `0` with zero warnings.
- Write a concise report to `docs/tasks/T01-report.md` listing created files, test count, and any design notes.
