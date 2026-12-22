# T16 — Protocol, devices, audio and runtime USB polling

Paths below are relative to `crates/dualfusion-daemon/src/` unless qualified.

- **H1, H6, H12:** Idle polls service pause/test deadlines and a one-shot 250 ms neutral release. Failed primary endpoints retry and report Direct; auxiliary failures preserve the primary and isolation. A separate probe opens and verifies USB before replacing BT (`worker.rs:241,345,511,532`, `linux/uinput_out.rs:194`, `devices.rs:197`, `control.rs:539`, `linux/hidraw.rs:98`).
- **H2–H4, H7, H14:** The arbiter retains raw game fields independently of manual effects and tests, scales both motor families live and restores PCM. Lightbar Off yields ownership. Native DS5 triggers win unless `override_native_triggers`, global override or test applies. `get_state.global_triggers` reports the override; `clear_global_triggers` releases it (`devices.rs:59,352,460`, `worker.rs:292`, `control.rs:1038`).
- **Protocol compatibility:** Bow uses 0x22, Weapon 0x25 and the slope ramp uses multi-zone 0x21. Full battery is 100%; unknown status is unavailable. Bow round-trips through profile serde and uses Raw in the unchanged v1 trigger DTO (`crates/dualfusion-proto/src/output.rs:56,97,233`, `input.rs:122` in that crate, `crates/dualfusion-core/src/profiles.rs:154,229`, `control.rs:199`).
- **H5, H10:** Verify the ACL change, recheck access to the pinned inode and warn on partial isolation, including no ACL. Mic permission gates the source; duplex gates gain and disambiguates the D4 stick pose (`linux/hidhide.rs:150`, `linux/hidraw.rs:191`, `pipewire.c`, `bt_pacer.rs`).
- **H8, H9, H11:** Above four queued blocks, retain the latest two. Added 32-tick holds, DC blocking, error feedback and speaker soft limiting. Opus init failure retains HID/rear haptics. PipeWire retries after 500 ms, 2 s, then 5 s (`audio.rs:19`, `bt_pacer.rs:24,157`, `crates/dualfusion-proto/src/bt_audio.rs:30`, `pipewire_bridge.rs:49`).
- **USB:** `dualfusionctl overclock on|off|status` uses `set_usb_polling {enabled: bool}` / `poll_info`. Real changes run outside the IPC executor; check `pending` and `toggle_error`. Boot request, live module value, measured Hz and toggle capability are separate. Mock state is memory-only (`overclock.rs:95,167,191`, `control.rs:1020`, `crates/dualfusion-cli/src/main.rs:41`, `crates/dualfusion-daemon/tests/mock_e2e.rs:618`).

## Verification

```text
nix develop --command cargo fmt --check  -> exit 0
nix develop --command cargo clippy --workspace --all-targets -- -D warnings  -> exit 0
nix develop --command cargo test --workspace  -> exit 0
Workspace test summaries: 140 passed; 0 failed; 0 ignored.
```

Rust allocation-counter assertions passed for the exercised steady-state paths. Mock CLI/socket tests and a temporary sysfs fixture covered toggling and Sony HID filtering. Separately enabled the disposable ACL restore test (`linux/hidhide.rs:222`) and restarted an isolated PipeWire server (`pipewire_bridge/tests.rs:186`): sink, mic and monitor reappeared. The sandbox lacked RTKit/D-Bus; this was a graph recovery test, not a latency measurement.

**Not verified on hardware:** physical USB/BT switching, firmware effects and PCM handoff, physical grabs/ACL, privileged helpers, real sysfs writes/rebind or achieved 1 kHz. The module parameter is system-wide; only verified Sony HID interfaces are rebound. Existing open hidraw descriptors cannot be revoked by ACL. No host settings or services were changed.
