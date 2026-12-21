# T03 — Linux daemon and CLI

## Delivered

- Registered `crates/dualfusion-daemon` (`dualfusiond`) and `crates/dualfusion-cli` (`dualfusionctl`) in the workspace and updated `Cargo.lock`. No changes to the IPC, core or protocol crates.
- Daemon `src/worker.rs:141` runs the engine on the input thread and publishes fixed-size samples through a bounded queue. `src/linux/` implements sysfs/hidraw discovery and reconnect, BT feature activation, uinput keyboard/mouse and Xbox rumble, UHID DS4/DS5/Edge reports and feedback, EVIOCGRAB, optional ACL isolation and best-effort FIFO/RTKit.
- `src/ipc_server.rs:179` serves bounded v1 NDJSON streams with per-client topics and rates. Additional operations: `profile_list`, `speaker_test`, and mock-only `mock_button`, `mock_stick`, `mock_transport`, `mock_radial`, `mock_bt`. Mock profiles stay in memory. See `dualfusionctl --help` for commands.

## Verification

```sh
export CARGO_HOME="$PWD/target/cargo-home"
export DUALFUSION_TEST_ACL=1  # optional disposable-file getfacl/setfacl test
nix develop -c cargo fmt --all -- --check
nix develop -c cargo clippy --workspace --all-targets -- -D warnings
nix develop -c cargo test --workspace
```

All exited 0; no Rust/Clippy warnings. Nix noted the uncommitted Git tree. **85 passed, 0 failed, 0 ignored** across the workspace. T03: 15 (10 daemon, 1 CLI, 4 integration).

- `crates/dualfusion-daemon/tests/mock_e2e.rs:178` runs the real daemon and CLI: all five modes, controls, long Mute → wheel → stick release, USB/BT, subscriptions, profiles and shutdown. Other tests cover throttling, oversize records, half-close, live/stale sockets and SIGINT/SIGTERM cleanup. A separate smoke run verified `status` (mock USB, 1000 Hz), `watch radial`, `bench` and socket removal.
- `src/worker.rs:317` measured zero allocations in simulated report processing including ring overflow. `src/linux/hidhide.rs:189` verified named ACL restoration on Drop and pipe EOF using a disposable file, not a controller.

## Boundaries

Physical hotplug, grabs, device-node ACL permissions, RT scheduling, force feedback and Steam/Proton/SDL acceptance remain unverified. ACL isolation requires permission to change an existing named grant; otherwise the daemon reports degraded isolation. The EOF restorer must survive the daemon. Physical speaker streaming and foreground discovery await T04's `AudioBridge` / `ForegroundMonitor` adapters (`src/traits.rs:4,19`).

Report references: [Linux hid-playstation](https://github.com/torvalds/linux/blob/master/drivers/hid/hid-playstation.c) and [hid-tools Sony USB report sizes](https://github.com/bentiss/hid-tools/blob/master/hidtools/device/sony_gamepad.py).
