# T02 — DualFusion core engine

## Delivered

- Registered `crates/dualfusion-core` in `Cargo.toml` and updated `Cargo.lock`. No changes to the protocol or IPC crates. `allocation-counter` is test-only.
- `src/profiles.rs`: atomic JSON save, backup recovery and ordered foreground → resident → global selection. USB and Bluetooth keep independent modes.
- `src/{axes,mapping,gyro,touchpad,radial}.rs`: stick and trigger shaping, layered remaps, keyboard/mouse, calibrated gyro and Flick Stick, touch gestures and inertia, PS/mute timing and radial controls.
- `src/{engine,a2h,telemetry}.rs`: five-mode input pipeline, stereo Audio-to-Haptics filtering, rolling latency statistics and bounded operations log.

## Integration notes

Paths below are relative to `crates/dualfusion-core/`. Feed monotonic microseconds and the physical transport to `FusionEngine::process_frame` (`src/engine.rs:304`). The step borrows the IPC radial snapshot; do not clone it on the HID thread. Hand off fixed-size log frames and call `OpsFrame::to_ipc` (`src/telemetry.rs:108`) on the control thread. Quick-remap/save requests and gesture hooks are returned to the caller, not executed by this crate. Audio runs separately via `AudioToHaptics::process` (`src/a2h.rs:50`).

## Verification

```sh
export CARGO_HOME="$PWD/target/cargo-home"
nix develop -c cargo fmt --all -- --check
nix develop -c cargo clippy --workspace --all-targets -- -D warnings
nix develop -c cargo test --workspace
```

All commands exited 0. No Rust/Clippy warnings; Nix reported the uncommitted Git tree. **70 workspace tests passed, 0 failed, 0 ignored**. Core: 37 passed (`audio_telemetry` 6, `controls` 10, `engine` 9, `gestures` 12).

`tests/engine.rs:290-328` measured zero heap allocations and zero allocated bytes in the exercised input, logging, menu, latency snapshot and DSP paths after initialization. Hardware-free simulation only; physical device I/O, compositor execution, PipeWire routing and real-time scheduling were not tested.
