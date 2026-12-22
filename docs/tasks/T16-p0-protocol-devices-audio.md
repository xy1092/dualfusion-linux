# T16 — P0 Protocol, Output Arbitration, Watchdog, Audio & Runtime 1000Hz Overclock

## Goal
Resolve ALL P0 and hardware/audio-layer findings (`H1`–`H12`, `H14`) identified in `docs/AUDIT-REPORT.md`, plus add a safe Linux runtime **1-click USB 1000Hz toggle** backend (`set_usb_polling`), keeping zero steady-state RT heap allocations and 100% passing workspace tests.

Read `docs/AUDIT-REPORT.md` sections `H1`–`H12`, `H14` carefully before coding!

## Scope & Owned Files (STRICT — parallel worker `df-sys` owns `crates/dualfusion-overlay`, `nix/`, `packaging/`, `.github/`)
- `crates/dualfusion-proto/src/**`
- `crates/dualfusion-daemon/src/devices.rs`
- `crates/dualfusion-daemon/src/worker.rs`
- `crates/dualfusion-daemon/src/bt_pacer.rs` & `crates/dualfusion-daemon/src/bt_pacer/**`
- `crates/dualfusion-daemon/src/opus_codec.rs`
- `crates/dualfusion-daemon/src/audio.rs`
- `crates/dualfusion-daemon/src/pipewire.c` & `crates/dualfusion-daemon/src/pipewire_bridge.rs` & `crates/dualfusion-daemon/src/pipewire_bridge/**`
- `crates/dualfusion-daemon/src/overclock.rs`
- `crates/dualfusion-daemon/src/linux/**`
- `crates/dualfusion-daemon/src/control.rs` (ONLY for exposing `effective_mode` degradation, `set_usb_polling` op, and `global_triggers` clear/report hooks needed by `devices.rs`/`worker.rs`; keep T17's engine/mapping/settings work separate)
- Tests in `crates/dualfusion-proto` and `crates/dualfusion-daemon`

**DO NOT touch**: `crates/dualfusion-overlay/*`, `nix/*`, `packaging/*`, `.github/*`, `ui/*`, `/etc/nixos/*`.

## Detailed Requirements

### 1. H1 — Frame-Loss / Stale-Input Watchdog & Test Expiration (`worker.rs`, `devices.rs`, `linux/uinput_out.rs`)
- Track `last_valid_frame_us: u64` in `worker.rs`.
- Whenever `poll`/read returns `None` (timeout, bad CRC, or `0xD4`-only mic packet) AND a physical device is open:
  1. Immediately check & apply pending pause resets (`paused` transition) and expired hardware tests (`TestKind`) even without a new valid input frame!
  2. If `now_us.saturating_sub(last_valid_frame_us) >= 250_000` (250ms stale threshold) while inputs/keys/buttons are held, emit a **one-shot neutral safety frame** (releasing all held gamepad buttons, centering sticks, zeroing triggers, releasing all held keyboard/mouse keys in `uinput_out.rs`) without allocating on the RT path!
- Add unit/mock tests proving held buttons/keys release and tests expire within timeout when valid frames stop arriving (while the fd stays open or sends only bad CRC / mic packets).

### 2. H2 + H3 + H4 + H7 + H14 — Unified 47B Output Field Ownership & Arbitration (`dualfusion-proto/src/output.rs`, `devices.rs`, `bt_pacer.rs`, `uinput_out.rs`)
- **H2 (Trigger & Lightbar Ownership)**:
  - Introduce explicit field ownership in `devices.rs` / `output.rs` (`OutputArbiter`):
    - Track latest game feedback state (from virtual DS5/DS4/Xbox360) AND latest local engine/profile state AND active test state independently.
    - Respect `override_native_triggers: bool` (in VirtualDs5 mode: when `false`, game-supplied triggers win and local mute/LED/battery updates MUST NOT overwrite triggers with `Off`; when `true` or in non-native modes or when a global trigger override/test is active, manual triggers win and game trigger bytes are masked out!).
    - Always update `last_state` / arbiter state after game feedback writes so subsequent local transitions cleanly reconcile without stale skips.
- **H3 (Enhanced Rumble Scaling & Merge Preservation)**:
  - In `dualfusion-proto/src/output.rs` (`from_game` / `merge` / `scale_rumble`) and `bt_pacer.rs`:
    - Handle BOTH classic rumble (`body[0] & 0x03`) AND enhanced/haptics-emulation rumble (`body[38] & 0x04`, `body[2]`/`body[3]`).
    - Scale motor intensities by `rumble_percent` for BOTH paths (and zero/suppress cleanly when `rumble_percent == 0` or when voice-coil PCM haptics is active).
    - Fix `merge` so merging a lightbar/LED packet with an enhanced-rumble packet NEVER drops the motor amplitude bytes!
- **H4 (Classic Rumble <-> PCM Voice-Coil Handoff Recovery)**:
  - Track `rumble_latched: bool` on both USB and BT paths: when classic/enhanced rumble stops (`0, 0`) while PCM haptics is active (or transitions to zero), emit the clean recovery/re-init flags so firmware returns to PCM voice-coil playback without locking out haptics.
- **H7 (Trigger Styles + Lightbar Release + Battery Fix)**:
  - Add `Bow` trigger style (`0x22` with `(start_zone, end_zone)` bitmap + `(force | (snap << 3))` matching upstream `Profiles.cs:129-139`) to `AdaptiveTriggerEffect` (keep existing `SlopeFeedback` working cleanly; also fix `Weapon` to support accurate `0x25` zone bitmap matching DualSense firmware!).
  - When `LightbarMode::Off` or switching back to `Direct`, support releasing lightbar ownership (`release_lightbar`) cleanly instead of permanently clamping black RGB.
  - Fix `BatteryState` decoding in `dualfusion-proto/src/input.rs`: full (`0x20`) -> `percent = 100, full = true`, unknown/error status nibble (`>= 0x3`) -> mark unavailable cleanly instead of producing bogus `5%`.
- **H14 (Live Xbox/DS4/DS5 Rumble Percentage Rescaling)**:
  - In `devices.rs` / `uinput_out.rs`, retain the last raw game motor values `(left, right)` so changing `rumble_percent` (e.g. dragging to `0%`) IMMEDIATELY re-emits the rescaled motor command to the physical controller even if the game hasn't sent a new FF packet!

### 3. H6 — Virtual Endpoint Retry & Honest `effective_mode` (`devices.rs`, `control.rs`)
- In `devices.rs`, do NOT cache failed virtual output creation as successfully configured. If creating `uhid` or `uinput` fails (e.g. before permissions are fixed), keep `virtual_failed = true` and leave the slot dirty/retryable so subsequent mode/profile/reconnect updates automatically retry without requiring a manual mode bounce.
- If the auxiliary keyboard/mouse `uinput` fails while the primary gamepad succeeds, do NOT tear down physical isolation or break the primary gamepad; report the specific auxiliary warning.
- Expose actual active `effective_mode` (e.g. falling back to `Direct` when virtual creation failed, rather than lying that `Xbox360` is active!).

### 4. H8 + H9 + H11 — BT Audio Latency Cap, DSP Polish, PipeWire Auto-Reconnect & Opus Degradation
- **H8**: Cap BT 4ch audio queue backlog to ~48ms (`4 * 512` frames = 2048 frames; when exceeded, drop oldest blocks to keep latest 2 blocks, matching upstream's ~43ms bound instead of 171ms!). Also add clean tail-hold ticks (`~32` ticks) so brief micro-silences don't thrash between `0x36` and `0x32`/`0x31`.
- **H9**: Add a 1st-order DC blocker + error-feedback quantization on the BT rear-channel haptics decimator (`dualfusion-proto/src/bt_audio.rs`), and add gentle `tanh` soft-limiting on BT speaker/headset PCM before Opus encoding so loud transients never hard-clip.
- **H11**:
  - In `pipewire_bridge.rs`, wrap the PipeWire thread in a clean **auto-reconnect backoff loop** (`500ms -> 2s -> 5s`) so restarting `pipewire.service` automatically restores the 4ch sink, mic source, and A2H tap!
  - In `bt_pacer.rs` / `devices.rs`, if `OpusEncoder` / `OpusDecoder` initialization fails, log a warning and degrade gracefully to **HID-only BT mode (`0x31`/`0x32`)** instead of failing the entire Bluetooth controller connection!

### 5. H12 — USB-over-BT Hot-Plug Preemption (`worker.rs`, `linux/hidraw.rs`)
- When currently connected over `Transport::Bluetooth`, periodically (e.g. every ~1s, zero-alloc on the hot report path or via lightweight poll tick) probe whether the same physical controller (or a USB DualSense/Edge) is now plugged in over USB; if found, seamlessly preempt and switch to USB!

### 6. Runtime 1-Click USB 1000Hz Toggle (`overclock.rs`, `control.rs`, `dualfusionctl`)
- Add `set_usb_polling { enabled: bool }` to `control.rs` `Extra` ops (and `dualfusionctl overclock on|off|status`).
- Implement a clean, safe `overclock::set_jspoll(enabled: bool)` helper:
  - First check if `/sys/module/usbhid/parameters/jspoll` is directly writable; if not (normal unprivileged user), invoke a dedicated minimal helper binary `dualfusion-poll-helper` (if found in `/run/wrappers/bin` or `PATH`) OR `pkexec` running a strict, validated `sh` command that ONLY writes `1` or `0` to `/sys/module/usbhid/parameters/jspoll` and rebinds ONLY verified Sony DualSense/Edge (`054c:0ce6` / `054c:0df2`) USB HID interfaces under `/sys/bus/usb/drivers/usbhid/{unbind,bind}` (NEVER arbitrary paths or shell injection!).
  - In `--mock` mode, toggle an in-memory mock `jspoll` state cleanly so UI & CLI E2E tests can verify it without root!
  - Also enrich `overclock::report` to return distinct `requested_boot_jspoll`, `active_module_jspoll`, `measured_hz`, and `can_toggle: bool` so UI never conflates boot params with active/measured Hz!

## Verification Commands
Run inside `nix develop --command ...`:
```bash
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
Ensure ALL new unit tests (H1 watchdog, H2 trigger arbitration, H3 enhanced rumble scaling/merge, H4 latch recovery, H6 failure retry, H7 Bow + Battery 0x20, H8 latency trim, H9 DC blocker/limiter, H11 BT Opus degradation, H14 live rumble rescale, mock `set_usb_polling`) pass with ZERO steady-state RT heap allocations!

Write a concise report to `docs/tasks/T16-report.md`.
