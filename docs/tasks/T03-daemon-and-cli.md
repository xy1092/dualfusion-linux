# Task T03: `dualfusion-daemon` (HID / `uinput` / `uhid` / HidHide ACL / Mock / IPC) & `dualfusion-cli`

## Objective

Implement the Linux native daemon (`crates/dualfusion-daemon`, binary `dualfusiond`) and CLI (`crates/dualfusion-cli`, binary `dualfusionctl`) covering:
1. Physical DualSense / DualSense Edge discovery & hotplug (`hidraw` + `sysfs` VID/PID/transport detection), zero-alloc RT input loop (`1000Hz` USB / `250-500Hz` BT), and BT full-report activation (Feature Report `0x05`).
2. Virtual outputs:
   - `uinput`: Virtual Xbox 360 (`0x045e:0x028e`), Virtual Keyboard + Relative Mouse + High-Res Scroll (`REL_WHEEL_HI_RES`, `REL_HWHEEL_HI_RES`).
   - `uhid`: Virtual DualShock 4 v2 (`0x054c:0x09cc`, 6-axis + dual-finger touchpad scaling `1920x1080 -> 1920x943`) and **Virtual DualSense / DualSense Edge (`0x054c:0x0ce6` / `0x054c:0x0df2`)** with complete HID report descriptor and lossless `0x02` output report feedback capture (rumble, adaptive triggers, RGB lightbar, player LEDs).
3. Linux "HidHide" anti-double-input:
   - Layer 1: `EVIOCGRAB` on physical DualSense `/dev/input/event*` nodes.
   - Layer 2: `hidraw` ACL isolation controller (`setfacl` via optional `dualfusion-acl-helper` / socket or direct ACL when permitted) with graceful fallback + guaranteed crash-safe restore on exit / SIGINT / SIGTERM.
4. `--mock` synthetic controller mode (for headless UI & integration testing without physical hardware): simulates a connected DualSense (switchable USB/BT), periodic battery updates, simulated 1000Hz/250Hz polling stats, and IPC-triggerable synthetic inputs / radial wheel open/close!
5. Multi-client Unix Socket NDJSON IPC server (`$XDG_RUNTIME_DIR/dualfusion.sock`) serving all `dualfusion-ipc` v1 operations + topic subscriptions (`state`, `radial`, `telemetry`, `bt_debug`, `ops_log`).
6. `dualfusionctl` CLI: `status`, `watch`, `mode <direct|xbox360|ds4|keyboard|virtual-ds5>`, `pause`, `resume`, `hide <on|off>`, `rumble <0-100>`, `mute <on|off>`, `a2h <on|off> [--gain ...]`, `test <haptics-left|haptics-right|haptics-both|speaker|trigger>`, `bench` (live latency histogram), `profile list|save-fg`, `mock <event>` (inject mock radial/button/stick events in `--mock` mode!).

## Owned Files

- `Cargo.toml` (add `crates/dualfusion-daemon`, `crates/dualfusion-cli`)
- `crates/dualfusion-daemon/**`
- `crates/dualfusion-cli/**`
- `docs/tasks/T03-report.md`

## Technical Requirements

1. **Linux Kernel Interfaces (`crates/dualfusion-daemon/src/linux/`)**:
   - `hidraw.rs`: Opens `/dev/hidraw*` non-blocking (`O_RDWR | O_NONBLOCK`), reads VID/PID/bus (`BUS_USB` vs `BUS_BLUETOOTH`) via `HIDIOCGRAWINFO` / sysfs, sends `HIDIOCGFEATURE(0x05)` to switch BT controllers to full `0x31` reports, writes `0x02`/`0x31` outputs.
   - `uinput_out.rs`: Clean safe Rust wrapper over `/dev/uinput` (`UI_DEV_SETUP`, `UI_ABS_SETUP`, `UI_DEV_CREATE`, `UI_DEV_DESTROY`) for Xbox 360 gamepad (`ABS_X/Y/RX/RY/Z/RZ/HAT0X/HAT0Y`, standard buttons + `BTN_MODE` + `FF_RUMBLE` force feedback readback!) and Keyboard+Mouse (`REL_X/Y/WHEEL/HWHEEL/WHEEL_HI_RES/HWHEEL_HI_RES`, `BTN_LEFT/RIGHT/MIDDLE/SIDE/EXTRA`, full `KEY_*` table).
   - `uhid_out.rs`: Safe Rust wrapper over `/dev/uhid` (`UHID_CREATE2`, `UHID_INPUT2`, `UHID_OUTPUT` callback channel, `UHID_GET_REPORT` -> `UHID_GET_REPORT_REPLY` for calibration `0x05`/firmware `0x20`/pairing `0x09` so Steam, Proton, SDL3, and Linux `hid-playstation` accept the virtual DualSense/DS4 as 100% genuine!).
   - `hidhide.rs`: `EVIOCGRAB` manager for all `/dev/input/event*` children of the physical controller's HID parent sysfs device + pluggable `HidrawAclController` trait (`SetfaclController`, `NoopAclController`), with RAII Drop guard + signal handler restore.
   - `rt.rs`: Best-effort RT priority helper (tries `sched_setscheduler` / `rtkit` D-Bus if available, logs info and falls back cleanly without failing unprivileged startup).
2. **IPC Server (`ipc_server.rs`)**:
   - Async `tokio` UnixListener at `$XDG_RUNTIME_DIR/dualfusion.sock` (or `--socket <path>`).
   - Removes stale socket on startup safely; handles concurrent clients (iNiR plugin + Decky plugin + Overlay + CLI simultaneously!).
   - Enforces max line length (`1 MiB`), per-client subscription filters (`telemetry_hz` throttling), and slow-client bounded channels (never blocks the RT input loop!).
3. **Mock Mode (`mock.rs`)**:
   - `dualfusiond --mock --socket /tmp/df-test.sock` runs completely unprivileged without `/dev/hidraw*`, `/dev/uinput`, or `/dev/uhid`.
   - Exposes `mock_*` IPC commands or CLI subcommands so integration tests and UI developers can drive sticks, open the radial wheel, switch modes, simulate BT packets, and inspect live telemetry!
4. **Extensibility Hook for T04**:
   - Define clean traits `AudioBridge` and `ForegroundMonitor` in `crates/dualfusion-daemon/src/traits.rs` with working default/noop implementations in T03 so T04 plugs in PipeWire + Opus BT Pacer + Niri/Steam monitors cleanly without rewriting the daemon core.

## Verification Commands (All Must Pass)

```bash
nix develop -c cargo fmt --all -- --check
nix develop -c cargo clippy --workspace --all-targets -- -D warnings
nix develop -c cargo test --workspace
```

Plus an automated end-to-end integration test inside `crates/dualfusion-daemon/tests/` that starts `dualfusiond --mock` on a temp Unix socket, connects with the IPC client, subscribes to `state`/`radial`/`telemetry`, switches through all 5 modes, toggles pause/hide/rumble/A2H, simulates long-press Mute to open the radial wheel and right-stick release to switch mode, and verifies clean shutdown!

## Definition of Done
- All verification commands exit `0` with zero warnings.
- `dualfusiond --mock` + `dualfusionctl status` verified end-to-end.
- Write concise report to `docs/tasks/T03-report.md`.
