# T20 — Edge persona & physical isolation

- `dualfusionctl edge-persona on|off`, iNiR and Decky edit the profile flag (default off). Forced Edge uses the Edge PID, descriptor and synthetic firmware, not the physical DS5 identity. State exposes the active setting and degraded isolation. See `crates/dualfusion-daemon/src/linux/uhid_out.rs:403`, `crates/dualfusion-daemon/src/control.rs:717`.
- Isolation scans for existing holders, rebinds only the Sony HID driver when needed, and refreshes calibration, BT output and evdev grabs. The helper watches for ACL re-grants and restores on socket EOF. See `crates/dualfusion-daemon/src/linux/hidhide.rs:293`, `packaging/helper/dualfusion-priv-helper.c:197,274`.
- NixOS builds separate static ACL and polling entry points. SteamOS bundles the shared socket helper with transactional install, rollback and receipt-checked removal. See `nix/package.nix:93`, `packaging/steamos/install-steamos.sh:71`.

## Verification — 7/7 passed

1. Strict C build and tmpfs ACL tests: ACL-only command rejection, sorted insertion, re-clamp and EOF restoration. Static musl variants also compiled.
2. `cargo fmt --all -- --check` passed.
3. `cargo clippy --workspace --all-targets -- -D warnings` passed.
4. `cargo test --workspace`: 171 passed, 0 failed.
5. iNiR lint (16 QML files), full load on headless Weston → niri, and mock IPC passed. The task's `tests/` paths link to the original scripts.
6. Decky: 19 Python tests, typecheck, build and bundle test passed.
7. ShellCheck and 10 SteamOS sandbox checks passed, including failed activation rollback and edited-file preservation.

Not tested on physical USB/BT hardware or a live privileged installation. Inaccessible /proc entries or concurrent opens can escape the holder scan; the tests do not prove race-free Steam Input isolation.
