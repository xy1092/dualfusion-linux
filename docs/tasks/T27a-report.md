# T27a — DualSense hardware output and USB polling

Daemon paths below are relative to `crates/dualfusion-daemon/src/`.

- **Audio:** USB and BT share the DSP route encoder (`audio.rs:88`, `bt_pacer.rs:247`). USB writes a dedicated report on attach and route changes, independent of latched feedback; the speaker test temporarily floors volume at 25% (`devices.rs:219`, `pipewire_bridge.rs:349`). The selected four-channel sink is unmuted and set to unity once per node (`pipewire.c:258`). Haptics use 90 Hz at amplitude 28000; speaker stays at 440 Hz (`bt_pacer.rs:117`).
- **Physical feedback:** RGB enables lightbar setup and exits the startup animation (`crates/dualfusion-proto/src/output.rs:176,254`). Direct applies requested RGB and trigger effects, releases inactive overrides, and leaves native controls alone otherwise. Mute LED follows the audio state after frame selection, including virtual modes (`worker.rs:307,362`).
- **xHCI:** `packaging/kmod/dualfusion_usb_oc.c:10,29,73,111,129,155` limits changes to standard Sony `054c:0ce6` HID interrupt endpoints. On attach, load or toggle, it quiesces usbhid, temporarily claims the interface, sets the interval (1 or 4 ms), reselects the current alternate setting and restores the driver. This follows the [Linux USB transfer and ownership requirements](https://github.com/torvalds/linux/blob/v6.18/drivers/usb/core/message.c#L1488-L1525). Edge and USB Audio are excluded from the module.
- **Control:** `nix/nixos-module.nix:9,96` builds and loads the module with either polling option. `packaging/helper/dualfusion-priv-helper.c:71` and `overclock.rs:19,98,178,205` support either parameter, update both when present, retain Sony HID rebind and expose `oc_module_loaded`. Legacy active keys prefer the module setting; `measured_hz` remains independent.

## Verification

Final repository-root runs (Cargo via `nix develop -c`):

| Command | Result |
| --- | --- |
| `cargo fmt --check` | PASS |
| `cargo clippy --workspace --all-targets -- -D warnings` | PASS, no compiler or Clippy warnings |
| `cargo test --workspace` | PASS: 179 passed, 0 failed, 0 ignored |
| `nix flake check` | PASS, including NixOS module evaluation; only dirty-tree and unknown `homeManagerModules` warnings |

- The flake evaluates the system derivation without building it (`flake.nix:60`). Separately built the configured `boot.extraModulePackages` derivation with `nix build --no-link`; `modinfo` confirmed `lib/modules/6.18.66/extra/dualfusion_usb_oc.ko`, GPL, matching vermagic and the overclock parameter. Evaluated all boot/runtime option combinations: both off omits the module; runtime-only loads it disabled; boot on loads it enabled.
- Ran the opt-in `isolated_server_restart_restores_all_streams` with a private PipeWire server. PASS: a muted four-channel null sink at 0.125 became unmuted at 1.0; a subsequent manual change survived stream recreation (`pipewire_bridge/tests.rs:243–292`). RTKit and D-Bus were unavailable in the sandbox.
- No module insertion, host activation or physical controller tests. Actual xHCI report rate, live rebind, audible output, haptics, triggers and LEDs remain unverified on hardware.
