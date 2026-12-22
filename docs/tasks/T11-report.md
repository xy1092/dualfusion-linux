# T11 — Full settings IPC

Implemented and verified in the repository's offline Nix development shell.

- **Core:** Atomic settings and profile saves with backup recovery, parameter reset preserving identity and app bindings, and immediate Touch+Options / L1+R1+Options chords. Live radial changes keep the wheel open without allocating on the input path (`crates/dualfusion-core/src/profiles.rs:61`, `crates/dualfusion-core/src/engine.rs:276`, `crates/dualfusion-core/tests/engine.rs:39`).
- **Daemon:** Settings control foreground switching, headset routing, BT mic permission and radial overrides. The shared mic gate respects permission independently of system mute (`crates/dualfusion-daemon/src/audio.rs:143`). Overrides apply to the worker copy, leaving stored profile bindings intact. Full profile patches merge objects and replace arrays and tagged enums; gyro calibration uses the latest full raw report or explicitly resets bias (`crates/dualfusion-daemon/src/control.rs:218`, `crates/dualfusion-daemon/src/control.rs:953`).
- **Diagnostics:** Linux health checks run without subprocesses. OpsLog retains the latest 200 entries in memory, including control actions without subscribers. Reports summarize the last 20 and redact paths, profile identity and input frames (`crates/dualfusion-daemon/src/control.rs:847`).

## Compatibility and verification

The v1 envelope reserves numeric `id` (`crates/dualfusion-ipc/src/lib.rs:90`). Use e.g. `{"id":1,"op":"profile_get","profile_id":"global"}`; omit `profile_id` to edit the active profile. `profile_list` retains `profiles` alongside `data`. No changes to `dualfusion-ipc` or its tests. CLI dispatch: `crates/dualfusion-cli/src/main.rs:129`.

The real-socket mock E2E (`crates/dualfusion-daemon/tests/mock_e2e.rs:379`) checks live wheel changes, settings and profile edits across daemon restarts, validation, presets, reset/deletion, health, logs and report privacy. With an explicit `XDG_CONFIG_HOME`, mock files live under `dualfusion-mock/` separately from physical profiles; otherwise mock state stays in memory.

```text
cargo fmt --check  → exit 0
cargo clippy --workspace --all-targets -- -D warnings  → exit 0
cargo test --workspace  → exit 0
120 passed; 0 failed; 0 ignored; 0 filtered out
```

Results aggregate all workspace test binaries and doctests. Physical controller, Bluetooth audio and SteamOS hardware behavior were not tested.
