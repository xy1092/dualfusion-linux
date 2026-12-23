# T23: Linux-Native Xbox Series X|S (`045e:0b13`) 4-Motor Impulse Triggers via `/dev/uhid`

## Goal
Eliminate the "Windows-only Xbox Impulse Triggers" gap on Linux — **without any third-party out-of-tree kernel module or root daemon**!

When `OutputMode::Xbox360` is selected and `profile.xbox_impulse_triggers` is `true` (default `true`! Users can toggle it off to fall back to classic `uinput` Xbox 360 `045e:028e` if an older game specifically hardcodes `028e`), create a virtual **Xbox Series X|S Wireless Controller (`BUS_BLUETOOTH = 0x05`, `VID = 0x045E`, `PID = 0x0B13`, version `0x050F`, name `"Xbox Wireless Controller"`)** over `/dev/uhid`:
1. Mainline Linux kernel `hid-microsoft` (`HID_BLUETOOTH_DEVICE(0x045e, 0x0b13), MS_QUIRK_FF`) binds automatically, exposing a standard `evdev` gamepad with `FF_RUMBLE` (translating legacy 2-motor rumble into HID Output Report `0x03` with `enable = 0x03`).
2. SDL2, SDL3 (`SDL_hidapi_xboxone.c`), Steam Input, and Proton (`winebus.sys` -> `Windows.Gaming.Input.Gamepad.Vibration`) open `/dev/hidraw` directly and send **9-byte Output Report `0x03`** carrying **all 4 independent motor channels**: `Left Trigger (0..100)`, `Right Trigger (0..100)`, `Strong Left Grip (0..100)`, `Weak Right Grip (0..100)`, plus `duration_10ms`, `delay_10ms`, `loop_count`!
3. `dualfusiond` parses `UHID_OUTPUT` Report `0x03`, evaluates the 4 timed motor channels cleanly, feeds `(strong, weak)` into `OutputArbiter`'s rumble pipeline, and translates `(lt, rt)` (scaled by `profile.xbox_impulse_strength: u8`, `0..=100`, default `100`) into DualSense L2/R2 high-frequency `AdaptiveTriggerEffect::Vibration` (`0x26`) pulses — matching upstream `AkiR1n/DualFusion` (`VirtualOutputs.cs:BuildImpulseTriggerPair`)!

Keep code direct, clean, and free of bloated defensive scaffolding.

---

## Verified Hardware Protocol Specification

Reference files already fetched locally on `/tmp` if needed: `/tmp/xbxs.md`, `/tmp/SDL_hidapi_xboxone.c`, `/tmp/hid-microsoft.c`.

### 1. Official 283-Byte HID Report Descriptor (`0005:045E:0B13`)
Use `BUS_BLUETOOTH` (`0x0005`, NOT `BUS_USB` `0x0003` — `hid-microsoft` and SDL2/3 match `045e:0b13` on Bluetooth!), `vendor = 0x045e`, `product = 0x0b13`, `version = 0x050f`, `phys = b"dualfusion/xbox"`, `uniq = b"df:04:5e:0b:13:02"`, and the exact 283-byte descriptor:
```rust
const XBOX_SERIES_BT_DESC: [u8; 283] = [
    0x05, 0x01, 0x09, 0x05, 0xa1, 0x01, 0x85, 0x01, 0x09, 0x01, 0xa1, 0x00, 0x09, 0x30, 0x09, 0x31,
    0x15, 0x00, 0x27, 0xff, 0xff, 0x00, 0x00, 0x95, 0x02, 0x75, 0x10, 0x81, 0x02, 0xc0, 0x09, 0x01,
    0xa1, 0x00, 0x09, 0x32, 0x09, 0x35, 0x15, 0x00, 0x27, 0xff, 0xff, 0x00, 0x00, 0x95, 0x02, 0x75,
    0x10, 0x81, 0x02, 0xc0, 0x05, 0x02, 0x09, 0xc5, 0x15, 0x00, 0x26, 0xff, 0x03, 0x95, 0x01, 0x75,
    0x0a, 0x81, 0x02, 0x15, 0x00, 0x25, 0x00, 0x75, 0x06, 0x95, 0x01, 0x81, 0x03, 0x05, 0x02, 0x09,
    0xc4, 0x15, 0x00, 0x26, 0xff, 0x03, 0x95, 0x01, 0x75, 0x0a, 0x81, 0x02, 0x15, 0x00, 0x25, 0x00,
    0x75, 0x06, 0x95, 0x01, 0x81, 0x03, 0x05, 0x01, 0x09, 0x39, 0x15, 0x01, 0x25, 0x08, 0x35, 0x00,
    0x46, 0x3b, 0x01, 0x66, 0x14, 0x00, 0x75, 0x04, 0x95, 0x01, 0x81, 0x42, 0x75, 0x04, 0x95, 0x01,
    0x15, 0x00, 0x25, 0x00, 0x35, 0x00, 0x45, 0x00, 0x65, 0x00, 0x81, 0x03, 0x05, 0x09, 0x19, 0x01,
    0x29, 0x0f, 0x15, 0x00, 0x25, 0x01, 0x75, 0x01, 0x95, 0x0f, 0x81, 0x02, 0x15, 0x00, 0x25, 0x00,
    0x75, 0x01, 0x95, 0x01, 0x81, 0x03, 0x05, 0x0c, 0x0a, 0xb2, 0x00, 0x15, 0x00, 0x25, 0x01, 0x95,
    0x01, 0x75, 0x01, 0x81, 0x02, 0x15, 0x00, 0x25, 0x00, 0x75, 0x07, 0x95, 0x01, 0x81, 0x03, 0x05,
    0x0f, 0x09, 0x21, 0x85, 0x03, 0xa1, 0x02, 0x09, 0x97, 0x15, 0x00, 0x25, 0x01, 0x75, 0x04, 0x95,
    0x01, 0x91, 0x02, 0x15, 0x00, 0x25, 0x00, 0x75, 0x04, 0x95, 0x01, 0x91, 0x03, 0x09, 0x70, 0x15,
    0x00, 0x25, 0x64, 0x75, 0x08, 0x95, 0x04, 0x91, 0x02, 0x09, 0x50, 0x66, 0x01, 0x10, 0x55, 0x0e,
    0x15, 0x00, 0x26, 0xff, 0x00, 0x75, 0x08, 0x95, 0x01, 0x91, 0x02, 0x09, 0xa7, 0x15, 0x00, 0x26,
    0xff, 0x00, 0x75, 0x08, 0x95, 0x01, 0x91, 0x02, 0x65, 0x00, 0x55, 0x00, 0x09, 0x7c, 0x15, 0x00,
    0x26, 0xff, 0x00, 0x75, 0x08, 0x95, 0x01, 0x91, 0x02, 0xc0, 0xc0,
];
```

### 2. Input Report `0x01` Packing (`17 bytes` from `Xbox360Output`)
**Pay special attention to Y-axis sign & Hat 1..8 encoding!**
In our `Xbox360Output`, `ly` and `ry` have **up = positive (`+32767`)** (see `uinput_out.rs:178,181`), whereas HID Generic Desktop `Y` / `Rz` (`0..=65535`, center `0x8000`) has **down = positive**:
- `report[0] = 0x01`
- `lx_u16 = (i32::from(x.lx) + 32768).clamp(0, 65535) as u16` -> `report[1..3]` LE
- `ly_u16 = (i32::from(x.ly.saturating_neg()) + 32768).clamp(0, 65535) as u16` -> `report[3..5]` LE
- `rx_u16 = (i32::from(x.rx) + 32768).clamp(0, 65535) as u16` -> `report[5..7]` LE
- `ry_u16 = (i32::from(x.ry.saturating_neg()) + 32768).clamp(0, 65535) as u16` -> `report[7..9]` LE
- `lt_u16 = ((u32::from(x.lt) * 1023 + 127) / 255) as u16` -> `report[9..11]` LE
- `rt_u16 = ((u32::from(x.rt) * 1023 + 127) / 255) as u16` -> `report[11..13]` LE
- `report[13]` (Hat `1..=8`, `0` = centered, from `x.buttons & 0x0F` where `1=Up, 2=Down, 4=Left, 8=Right`):
  - `1 (U) => 1`, `9 (U+R) => 2`, `8 (R) => 3`, `10 (D+R) => 4`, `2 (D) => 5`, `6 (D+L) => 6`, `4 (L) => 7`, `5 (U+L) => 8`, `_ => 0`
- `report[14..16]` (`u16` LE 15-button bitmask matching `SDL_hidapi_xboxone.c:button_map_15`):
  - `x.buttons & 0x1000` (A) -> `0x0001`
  - `x.buttons & 0x2000` (B) -> `0x0002`
  - `x.buttons & 0x4000` (X) -> `0x0008`
  - `x.buttons & 0x8000` (Y) -> `0x0010`
  - `x.buttons & 0x0100` (LB) -> `0x0040`
  - `x.buttons & 0x0200` (RB) -> `0x0080`
  - `x.buttons & 0x0020` (Back) -> `0x0400`
  - `x.buttons & 0x0010` (Start) -> `0x0800`
  - `x.buttons & 0x0400` (Guide) -> `0x1000`
  - `x.buttons & 0x0040` (LS) -> `0x2000`
  - `x.buttons & 0x0080` (RS) -> `0x4000`
- `report[16] = 0` (Share button bit `0x01`).

### 3. Output Report `0x03` Parsing & Timed 4-Channel Motor Envelope
When `UHID_OUTPUT` (or `UHID_SET_REPORT` — reply `SET_REPLY` status `0` on `SET_REPORT` and `EIO` on `GET_REPORT` since `045e:0b13` descriptor defines no Feature reports) arrives with `data.len() >= 9 && data[0] == 0x03`:
- `enable = data[1] & 0x0F`
- Update ONLY channels whose bit is set in `enable`:
  - `0x08` -> `left_trigger` (`data[2].min(100)`)
  - `0x04` -> `right_trigger` (`data[3].min(100)`)
  - `0x02` -> `strong_left` (`data[4].min(100)`)
  - `0x01` -> `weak_right` (`data[5].min(100)`)
- Timing envelope per channel (`duration_10ms = data[6]`, `delay_10ms = data[7]`, `repeat = data[8]`, evaluated at `now_us: u64`):
  - If `level == 0 || duration_10ms == 0` -> channel inactive (`0`).
  - `on_us = u64::from(duration_10ms) * 10_000`, `off_us = u64::from(delay_10ms) * 10_000`, `period = on_us + off_us`.
  - `cycles = if repeat >= 0xE0 { 0 } else { u64::from(repeat) + 1 }`.
  - `total_us = if cycles == 0 { 10_000_000 } else { (cycles * period - off_us).min(10_000_000) }`.
  - If `elapsed >= total_us` -> expire channel to `0`; if `off_us > 0 && (elapsed % period) >= on_us` -> `0`; else `level`.
- Translating evaluated `[lt, rt, strong, weak]` (`0..=100` each) + `impulse_strength: u8` (`0..=100`) into `OutputState47` game feedback:
  - Main motors: `state.rumble(((u16::from(weak) * 255 + 50) / 100) as u8, ((u16::from(strong) * 255 + 50) / 100) as u8)` (note `OutputState47::rumble(right_weak, left_strong)` parameter order — check `proto/src/output.rs`!).
  - Impulse Triggers (`lt`, `rt`):
    - Scale: `let l = u16::from(lt) * u16::from(impulse_strength.min(100)) / 100;` (same for `r`).
    - Conversion function `impulse_effect(lvl: u16) -> Option<AdaptiveTriggerEffect>`:
      - If `lvl <= 2` -> `None` (no active game impulse on this side; `OutputArbiter` releases previously game-owned trigger via `transition()` or lets manual profile trigger apply!).
      - Else -> `Some(AdaptiveTriggerEffect::Vibration { start_pos: 0, amplitude: (((12 + lvl * 88 / 100) * 8 + 50) / 100).clamp(1, 8) as u8, frequency_hz: (16 + lvl * 24 / 100).clamp(16, 40) as u8 })`.

### 4. Profile, Arbiter, Udev & UI Integration
1. **Profile (`crates/dualfusion-core/src/profiles.rs`)**:
   - Add `#[serde(default = "default_true")] pub xbox_impulse_triggers: bool` (default `true`) and `#[serde(default = "default_hundred")] pub xbox_impulse_strength: u8` (default `100`) to `Profile` (and include `xbox_impulse_strength` in `LiveParams` so adjusting strength live doesn't recreate the virtual device!).
   - Include `xbox_impulse_triggers` in `EndpointConfig` (`devices.rs`) so toggling `xbox_impulse_triggers` seamlessly switches `OutputMode::Xbox360` between `/dev/uhid` Xbox Series X|S (`045e:0b13`) and classic `/dev/uinput` Xbox 360 (`045e:028e`) (and if `/dev/uhid` fails while `/dev/uinput` works, fall back cleanly!).
2. **`OutputArbiter` & `worker.rs`**:
   - In `worker.rs:322`: when `mode == OutputMode::Xbox360 && p.xbox_impulse_triggers`, let game impulse triggers work when `!p.override_native_triggers && self.engine.global_triggers.is_none()` (specifically: if the user's manual profile trigger on a side is `Off`, or `!p.override_native_triggers`, active Xbox impulse triggers drive L2/R2; if manual profile trigger is non-`Off` and `override_native_triggers` is `false`, game impulse overrides when active or manual trigger applies when `override_native_triggers` is `true` — keep `manual_triggers: (mode != OutputMode::VirtualDs5 && !(mode == OutputMode::Xbox360 && p.xbox_impulse_triggers)) || p.override_native_triggers || self.engine.global_triggers.is_some()` so Xbox Impulse Triggers behave identically to Virtual DS5 native triggers!).
3. **Udev `uaccess` Grant for Virtual Xbox `hidraw` (`nix/nixos-module.nix` & `packaging/steamos/70-dualfusion.rules`)**:
   - **CRITICAL**: SDL2/SDL3/Proton open `/dev/hidrawN` as the unprivileged desktop user to send Output Report `0x03`!
   - In `packaging/steamos/70-dualfusion.rules`: add
     `SUBSYSTEM=="hidraw", KERNELS=="0005:045E:0B13.*", MODE="0660", TAG+="uaccess"`
   - In `nix/nixos-module.nix`: BEFORE `ATTRS{phys}=="dualfusion/*", GOTO="dualfusion_end"`, add
     `KERNELS=="0005:045E:0B13.*", GROUP:="dualfusion", MODE:="0660", TAG+="uaccess"`
     (Note: `hidraw.rs` checks `vid == SONY_VID (0x054c)`, so `dualfusiond` will never mistake `045e:0b13` for a physical Sony DualSense!)
4. **CLI & Frontends (`crates/dualfusion-cli`, `ui/inir-plugin/components/FeelDrawer.qml`, `ui/steamos-decky/src/components/AxesFeelPanel.tsx`)**:
   - CLI: `dualfusionctl xbox-impulse <on|off> [--strength 0..100]`.
   - iNiR (`FeelDrawer.qml`): Add clean toggle **"Xbox 冲击扳机 (Series 0B13 四马达)"** + strength slider (`0–100%`) when enabled.
   - SteamOS Decky (`AxesFeelPanel.tsx` + `bridge.ts`): Add `ToggleField` **"Xbox Impulse Triggers (Series X|S)"** + `SliderField` **"Impulse trigger strength"**.

---

## Verification Gate
1. Unit tests in `uhid_out.rs` / `devices.rs` verifying:
   - `XBOX_SERIES_BT_DESC` is 283 bytes;
   - `Xbox360Output` packs 17-byte Input Report `0x01` accurately (including Y-axis inversion check: `ly = +32767` (up) -> `0`, `ly = -32768` (down) -> `65535`, neutral `0` -> `32768`, Hat `1..=8` & `0` centered, and all 11 buttons);
   - 9-byte Output Report `0x03` selective `enable` mask (`0x03` `hid-microsoft` `FF_RUMBLE` updates grip motors without wiping active trigger rumble; `0x0F` SDL packet updates all 4 motors; timed `duration/delay/repeat` expires cleanly; `lt/rt` converts to `AdaptiveTriggerEffect::Vibration` scaled by `xbox_impulse_strength` and releases cleanly via `OutputArbiter::transition`).
2. `cargo fmt --all -- --check`
3. `cargo clippy --workspace --all-targets -- -D warnings`
4. `cargo test --workspace`
5. `./ui/inir-plugin/check-qml.sh`, `./ui/inir-plugin/check-qml.sh --full-load`, and `python3 ./ui/inir-plugin/check-ipc.py --mock`
6. `python3 -m unittest discover -s ui/steamos-decky/tests -v` and `npm --prefix ui/steamos-decky run typecheck && npm --prefix ui/steamos-decky run build && npm --prefix ui/steamos-decky test`
7. `shellcheck packaging/steamos/*.sh && ./packaging/steamos/test-sandbox.sh`
8. Write concise summary to `docs/tasks/T23-report.md`.
