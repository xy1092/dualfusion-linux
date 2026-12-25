# T27a: Real-Hardware 4-Point Driver & True xHCI 1000Hz Kernel Module

## Goal
Fix every real-hardware finding discovered during live Sony DualSense (`054c:0ce6`) testing on NixOS 26.11 (Linux 6.18.66 xHCI + PipeWire):

1. **USB Speaker + HD Voice-Coil DSP Routing & PipeWire 100% Unity Gain**
2. **Lightbar RGB (`lightbar_setup = 0x02`) & Manual Adaptive Triggers Working in `Direct` Mode**
3. **100% Consistent Physical Mute Orange LED Sync Across All Modes**
4. **True xHCI 1000Hz Overclock Kernel Module (`dualfusion_usb_oc`) Wired into NixOS & `dualfusion-poll-helper`**

## Owned Files (and Boundaries)
- **ONLY edit files inside**: `crates/`, `packaging/helper/`, `packaging/kmod/` (new), `nix/`, and write report to `docs/tasks/T27a-report.md`.
- **DO NOT touch** `ui/inir-plugin/`, `ui/steamos-decky/`, or `/etc/nixos/`.
- Keep code clean, direct, and non-defensive (follow repository conventions and zero compiler/clippy warnings).

---

## Detailed Requirements

### 1. USB Audio + Voice-Coil DSP Routing + PipeWire Unity Volume + 90Hz Haptics Test
**Root causes confirmed on live hardware:**
- On Bluetooth, `bt_pacer.rs::Route::state()` sends the DualSense audio/haptics DSP routing packet (`b[0]=0xf0`, `b[1]=0xc3`, `b[4/5]=vol`, `b[6]=mic_vol`, `b[7]=0x39` internal speaker / `0x08` headset, `b[8]=muted`, `b[9]=muted<<4`, `b[36]=0`, `b[37]=2`, `b[38]=2`). On USB, nothing ever sent this packet, so DualSense kept its built-in speaker muted/routed to the empty headphone jack and its USB voice-coil DSP powered down! (Sending this exact 48-byte `0x02` packet to `/dev/hidraw9` immediately brought BOTH USB built-in speaker 440Hz tone AND full-power USB HD voice-coil haptics to life!)
- PipeWire defaults a newly attached DualSense USB 4ch audio sink to `0.40` (cubic `0.40^3 = 6.4%` amplitude!), crushing both `FL/FR` speaker and `RL/RR` HD haptics.
- `Tone::sample()` in `bt_pacer.rs` uses `190.0 Hz` for haptics tests, which feels buzzy/light compared to DualSense's voice-coil resonant sweet spot (`90.0 Hz`).

**Implementation:**
- Make a shared helper (e.g. `OutputState47::audio_route(volume: u8, headset: bool, duplex_mic: bool, muted: bool)` in `dualfusion-proto/src/output.rs`, or shared struct in `dualfusion-daemon`) producing the exact DSP audio route fields (`b[0]=0xf0, b[1]=0xc3, b[4/5]=..., b[6]=..., b[7]=0x39|0x08, b[8]=muted, b[9]=muted<<4, b[36]=0, b[37]=2, b[38]=2`), used by BOTH `bt_pacer.rs` AND USB `devices.rs`!
- In `devices.rs` (when `physical.id.transport == Transport::Usb`):
  - Track the last-applied USB audio route (`volume`, `headset`, `muted`) and send the USB `0x02` audio route report on attach AND whenever `audio.volume`, `audio.headset`, or `audio.muted` changes (and during speaker test ensure `volume >= 25` just like BT does!).
  - Do NOT overwrite active triggers/lightbar/rumble — either send the dedicated route update packet cleanly or merge cleanly with `OutputArbiter` so `last_state` / `rumble_latched` / `transition()` stay rock-solid.
- In `crates/dualfusion-daemon/src/pipewire.c`:
  - When the DualSense USB 4ch sink node is discovered/bound for `dualfusion.usb`, set its PipeWire node `SPA_PROP_mute = false` and `SPA_PROP_channelVolumes = {1.0f, 1.0f, 1.0f, 1.0f}` (unity gain, once per node attach — do NOT spam every tick!) so PipeWire's default `0.40` never crushes DualSense speaker & HD haptics! (DualFusion already scales `FL/FR` by `speaker_volume` and `RL/RR` by `rumble_percent` in software.)
- In `crates/dualfusion-daemon/src/bt_pacer.rs` (`Tone::sample()`):
  - Change haptics test frequency from `190.0` to **`90.0`** Hz and amplitude from `24000.0` to **`28000.0`** (keep speaker test at `440.0 Hz`).

### 2. Lightbar RGB (`lightbar_setup = 0x02`) & Direct-Mode Lightbar + Manual Triggers
**Root causes confirmed on live hardware:**
- `OutputState47::lightbar(rgb)` in `crates/dualfusion-proto/src/output.rs` only set `self.0[1] = (self.0[1] & !8) | 4` and `self.0[44..47]`, omitting `self.0[38] |= 2` (`LIGHTBAR_SETUP_CONTROL_ENABLE`) and `self.0[41] = 2` (`DS_OUTPUT_LIGHTBAR_SETUP_LIGHT_OUT`), which Sony DualSense firmware needs to exit its default blue fade/pulse animation so custom RGB takes effect!
- `worker.rs::reconcile()` gated lightbar and manual triggers behind `if !self.paused && mode != OutputMode::Direct`, so changing Lightbar Color or Manual Adaptive Triggers in USB `Direct` mode had zero effect!

**Implementation:**
- In `crates/dualfusion-proto/src/output.rs`:
  - Update `OutputState47::lightbar(&mut self, rgb: [u8; 3])` to also set `self.0[38] |= 2; self.0[41] = 2;`.
  - Check `OutputState47::merge()` (line 250 already copies `(38, 2, 41..43)` — verify it preserves `lightbar_setup` cleanly!).
  - Update any unit tests in `dualfusion-proto` or `dualfusion-daemon` asserting exact lightbar bytes.
- In `crates/dualfusion-daemon/src/worker.rs::reconcile()`:
  - When `!self.paused`:
    - If `mode != OutputMode::Direct`: keep existing behavior (applying `state` or profile triggers + lightbar).
    - If `mode == OutputMode::Direct`:
      - If `p.lightbar_mode != LightbarMode::Off` (and not `BatteryGradient` at `0%`), apply `local.state.lightbar(p.lightbar_mode.rgb(self.last.battery.percent))`! (When `LightbarMode::Off`, leave lightbar released so native games/Steam control it.)
      - If `p.override_native_triggers || self.engine.global_triggers.is_some()` or either `left`/`right` trigger effect is non-`Off`, apply `local.state.left_trigger(left).right_trigger(right)` and ensure `local.manual_triggers = true`!
- **3. Orange Mute LED Consistency (`worker.rs::reconcile()`)**:
  - Move `local.state.mic_led(if bus.audio.muted.load(Ordering::Acquire) { MicLed::Solid } else { MicLed::Off })` **AFTER** `if let Some(state) = state { local.state = state; }` so `mic_led` is NEVER clobbered by `step.state` in virtual modes!

### 4. True xHCI 1000Hz Overclock Kernel Module (`dualfusion_usb_oc`)
**Root cause confirmed on live Linux 6.18.66 xHCI hardware:**
- Standard DualSense (`054c:0ce6`) runs USB 2.0 High-Speed (`speed=480`) with `bInterval=6` (`4000 us` = 250 Hz). On modern xHCI controllers, `usbhid.jspoll=1` is completely ignored — measured polling stays stuck at 250 Hz!

**Implementation:**
- Create `packaging/kmod/dualfusion_usb_oc.c` and `packaging/kmod/Makefile` (clean, minimal GPL-2.0 Linux 6.x out-of-tree kernel module):
  - Targets ONLY Sony DualSense `054c:0ce6` interfaces where `bInterfaceClass == USB_CLASS_HID` and endpoints where `usb_endpoint_xfer_int(&ep->desc)`. (Never touches DualSense Edge `054c:0df2` or USB Audio interfaces.)
  - Writable sysfs module parameter `/sys/module/dualfusion_usb_oc/parameters/overclock` (`bool`, default `true`, mode `0644`):
    - `overclock = 1`: High-Speed (`speed >= USB_SPEED_HIGH`) -> `bInterval = 4` (`1000 us` = 1000 Hz); Full-Speed -> `bInterval = 1` (`1 ms`).
    - `overclock = 0`: High-Speed -> `bInterval = 6` (`4000 us` = 250 Hz); Full-Speed -> `bInterval = 4` (`4 ms`).
  - Uses ONLY stable public Linux USB core APIs:
    - `usb_register_notify` (`USB_DEVICE_ADD`): patches `ep->desc.bInterval` on all altsettings of the HID interface (`USB_CLASS_HID`) when a DualSense is plugged in.
    - `usb_for_each_dev` in `module_init` AND inside `param_set_overclock` (custom `kernel_param_ops`): under `usb_lock_device(udev)` / `usb_unlock_device(udev)`, patches `ep->desc.bInterval` on the HID interface AND calls `usb_set_interface(udev, iface_num, cur_alt)` so `xhci-hcd` immediately drops and re-adds the endpoint ring with the new hardware polling interval (no physical unplug required!).
    - Clean `usb_unregister_notify` on `module_exit`.
- Wire `dualfusion_usb_oc` into `nix/nixos-module.nix` (and `nix/package.nix` if helpful):
  - Build the kernel module derivation using `config.boot.kernelPackages.kernel.dev` (`make -C ${kernel.dev}/lib/modules/${kernel.modDirVersion}/build M=$(pwd) modules`, install to `$out/lib/modules/${kernel.modDirVersion}/extra/dualfusion_usb_oc.ko`).
  - Add to `boot.extraModulePackages` and `boot.kernelModules = [ ... "dualfusion_usb_oc" ]` whenever `cfg.enableUsb1000Hz || cfg.enableRuntimeOverclockHelper`.
  - Set `boot.extraModprobeConfig = "options dualfusion_usb_oc overclock=${if cfg.enableUsb1000Hz then "1" else "0"}\n";`.
- Update `packaging/helper/dualfusion-priv-helper.c` (`set_poll`) and `crates/dualfusion-daemon/src/overclock.rs`:
  - Define `#define OC_PARAM "/sys/module/dualfusion_usb_oc/parameters/overclock"`.
  - In `set_poll(value)`: if `OC_PARAM` exists, write `"1"` or `"0"` to `OC_PARAM` AND still write `JSPOLL` if present AND rebind Sony `usbhid` interfaces cleanly! If `OC_PARAM` does not exist (e.g. SteamOS), keep existing `JSPOLL` path unchanged!
  - In `overclock.rs`:
    - `active()` checks `OC_PARAM` first (`"Y"` / `"1"` -> `1`, `"N"` / `"0"` -> `0`), falling back to `JSPOLL`.
    - `can_toggle` / `command()` works when EITHER `OC_PARAM` or `JSPOLL` is present.
    - Report `oc_module_loaded: bool` in `poll_info` JSON (while keeping all existing JSON keys like `active_module_jspoll`, `can_toggle`, `bInterval`, `measured_hz` 100% backwards-compatible for QML/Decky/tests!).
    - Update `guidance()` so on xHCI 250 Hz without `dualfusion_usb_oc`, it clearly mentions the `dualfusion_usb_oc` module (and doesn't falsely imply `usbhid.jspoll=1` alone fixes xHCI!).

## Verification Commands (MUST ALL PASS)
Run inside `/home/xy/projects/dualfusion-linux`:
1. `cargo fmt --check`
2. `cargo clippy --workspace --all-targets -- -D warnings`
3. `cargo test --workspace`
4. `nix flake check` (MUST build the new kernel module evaluation / nixos-module check cleanly with zero errors!)

Write a concise summary of all changes and exact test results to `docs/tasks/T27a-report.md`.
