# Task T04: PipeWire 4ch Audio/Haptics Bridge, RT Bluetooth Pacer (`0x32`/`0x36`/`0xD4`), Monitors & USB 1000Hz Helper

## Objective

Complete `crates/dualfusion-daemon` by replacing the T03 noop hooks with production Linux native implementations:
1. **PipeWire Audio & Haptics Bridge (`pipewire_bridge.rs`)**:
   - Creates native PipeWire virtual nodes (using `pipewire` crate or clean PipeWire/libpipewire C-FFI + graceful fallback if PipeWire daemon is unavailable in headless CI):
     - `DualSense Wireless (4ch Haptics + Audio)` virtual 4-channel Sink (`FL, FR, RL, RR` @ `48 kHz`, `f32`/`s16`): feeds `FL/FR` into the lock-free audio SPSC ring and `RL/RR` into the lock-free haptics SPSC ring.
     - `DualSense Wireless Mic` virtual mono Source (`48 kHz`): receives decoded `0xD4` Opus frames from the BT pacer.
     - Optional **Audio-to-Haptics Capture Tap**: taps default sink monitor (2ch) and runs `dualfusion_core::a2h::AudioToHapticsDsp` into the haptics ring whenever `audio_to_haptics.enabled == true` (works for both BT `0x32`/`0x36` and USB 4ch!).
   - **`<1ms` Hardware/System Mute Sync**: subscribes to PipeWire mute state changes and supports binding the DualSense Mute button + orange LED to `ControllerMic | DefaultSystemMic | NamedTarget(String)`.
2. **Hard Real-Time `10.667ms` Bluetooth Pacer (`bt_pacer.rs`)**:
   - Single-owner RT thread paced by Linux `timerfd_create(CLOCK_MONOTONIC, ...)` at exact `512 / 48000 s` (`10_666_667 ns`) with RTKit best-effort `SCHED_FIFO`.
   - Links native `libopus` (`pkg-config opus`, dynamically/cleanly bound via thin safe FFI wrapper in `opus_codec.rs`: `48000 Hz`, 2ch, `160_000 bps` CBR, `VBR=0`, `complexity=5`, `OPUS_SET_FORCE_MODE(CELT_ONLY)` -> 200-byte frames; mono decoder for `0xD4` uplink).
   - Consumes lock-free SPSC rings (`RingFrames = 8192`) + coalesced `OutputState47` mailbox (`0x02` game output passthrough).
   - Dynamically emits:
     - `0x36` (398B) when speaker/headset audio active and volume > 0%
     - `0x32` (142B) when haptics active (or volume == 0% implicit downgrade)
     - `0x31` (78B) for state-only updates
   - Built-in direct wire test generators (`haptics_left`, `haptics_right`, `haptics_both`, `speaker_tone`, `trigger_pulse`) bypassing game audio so hardware testing works immediately.
   - Updates lock-free `BtDebugSnapshot` telemetry counters.
3. **Zero-Polling Foreground Monitors (`monitors.rs`)**:
   - **Niri Monitor**: Spawns/connects to `NIRI_SOCKET` Unix socket (same JSON protocol as `niri msg --json event-stream`, zero subprocess polling!) and handles `WindowFocusChanged` / `WindowsChanged` -> emits `ForegroundAppInfo { source: Niri, app_id, title, pid }`.
   - **Steam / Proton Monitor**: Watches `/proc` / `SteamAppId` / `STEAM_COMPAT_APP_ID` / `reaper SteamLaunch AppId=...` cleanly (event-debounced, low overhead) -> emits `ForegroundAppInfo { source: Steam, app_id: "steam:<id>", ... }`.
   - **Fallback Desktop Monitor**: Active process heuristic when neither Niri nor Steam is present.
4. **USB 1000Hz Polling Inspector & Helper (`overclock.rs`)**:
   - Inspects DualSense USB device `bInterval` via sysfs (`/sys/bus/usb/devices/.../ep_*/bInterval`), kernel cmdline (`usbhid.jspoll`), and live measured `PollingStats` (`hz`, `p50_us`, `p99_us`).
   - Exposes accurate status + actionable Linux/NixOS/SteamOS guidance (and optional HID-BPF / sysfs status) in `DaemonStateSnapshot`.

## Owned Files

- `Cargo.toml` / `crates/dualfusion-daemon/**`
- `crates/dualfusion-cli/**` (add `bt-debug`, `a2h`, `mute-target`, `poll-info` subcommands if needed)
- `flake.nix` (add any needed build inputs like `libopus`, `pipewire`, `clang` for bindgen if not already present)
- `docs/tasks/T04-report.md`

## Verification Commands (All Must Pass)

```bash
nix develop -c cargo fmt --all -- --check
nix develop -c cargo clippy --workspace --all-targets -- -D warnings
nix develop -c cargo test --workspace
```

Unit & integration tests MUST verify:
- Real `libopus` 48kHz stereo 10ms CELT-only encode -> 200-byte packet -> decode round-trip!
- Real `libopus` 48kHz mono `0xD4` decode round-trip!
- `BtPacer` state machine over a mock HID writer: verify `0x31` vs `0x32` vs `0x36` selection, implicit volume==0 downgrade to `0x32`, monotonic 4-bit sequence counter, valid CRC32 on every emitted packet, coalesced `0x02` trigger preservation, and built-in test tone/haptics generators!
- Niri event-stream JSON parser & Steam `AppId` cmdline/environ parser tests!
- `dualfusiond --mock` integration tests remain 100% green.

## Definition of Done
- All verification commands exit `0` with zero warnings.
- Write concise report to `docs/tasks/T04-report.md`.
