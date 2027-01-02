# DualSense / DualSense Edge Protocol & Visual Specification

Clean-room technical specification for `dualflux-proto`, `dualflux-core`, and UI frontends (referencing MIT-licensed `__KEEP_AKIR1N_DUALFLUX_REF__` and Linux `hid-playstation` kernel driver).

## 1. USB & Bluetooth Identifiers

| Device | VID | PID | Native USB Poll |
| :--- | :--- | :--- | :--- |
| Sony DualSense | `0x054C` | `0x0CE6` | 4ms (250Hz) — overridable to 1ms (1000Hz) |
| Sony DualSense Edge | `0x054C` | `0x0DF2` | 1ms (1000Hz) native |
| Virtual Xbox Series X\|S (`uhid`, bus `0005`, version `050F`) | `0x045E` | `0x0B13` | - |
| Virtual Xbox 360 (`uinput`) | `0x045E` | `0x028E` | - |
| Virtual DualShock 4 v2 (`uhid`) | `0x054C` | `0x09CC` | - |

## 2. CRC32-IEEE (Bluetooth Reports)

Standard IEEE 802.3 CRC32 (polynomial `0xEDB88320`, init `0xFFFFFFFF`, final XOR `0xFFFFFFFF`) prepended with a 1-byte HID transaction header seed:
- **BT Input report (`0x31`) verification seed**: `0xA1`
- **BT Output report (`0x31` / `0x32` / `0x33` / `0x36`) seed**: `0xA2`
- **BT Feature report seed**: `0xA3`
- Stored as **4-byte little-endian** at the end of the logical report payload.

## 3. Input Reports

### 3.1 USB Full Input Report (`0x01`, 64 bytes)
- `buf[0] == 0x01`
- Payload offset `base = 1`:
  - `base + 0..3`: `LX, LY, RX, RY` (`u8`, `0..255`, center `128`)
  - `base + 4..5`: `L2, R2` analog (`u8`, `0..255`)
  - `base + 6`: sequence counter (`u8`)
  - `base + 7`: D-pad low nibble (`0..7` = N, NE, E, SE, S, SW, W, NW; `8` = neutral), bits 4..7 = Square, Cross, Circle, Triangle
  - `base + 8`: L1, R1, L2_btn, R2_btn, Create, Options, L3, R3
  - `base + 9`: bit 0 = PS, bit 1 = Touchpad click, bit 2 = Mute, bits 4..7 = Edge FnL/FnR/LB/RB
  - `base + 15..20`: Gyro `X, Y, Z` (`i16` LE)
  - `base + 21..26`: Accel `X, Y, Z` (`i16` LE)
  - `base + 27..30`: Sensor timestamp (`u32` LE, `0.333μs` ticks)
  - `base + 32..35`: Touch point 0 (`id_and_active = byte0`, active when `(byte0 & 0x80) == 0`; `x = ((byte2 & 0x0F) << 8) | byte1` in `0..1919`; `y = (byte3 << 4) | (byte2 >> 4)` in `0..1079`)
  - `base + 36..39`: Touch point 1 (same packing)
  - `base + 52`: Battery byte (`level = low nibble 0..10` -> `min(100, level * 10 + 5)`, `status = high nibble`: `0x0` discharging, `0x1` charging, `0x2` full)

### 3.2 Bluetooth Input Reports (`0x01` Basic vs `0x31` Full)
- **Triggering Full `0x31` Mode**: Read Feature Report `0x05` (calibration) once after connecting over Bluetooth; DualSense switches from 10-byte `0x01` basic reports to 78-byte `0x31` full reports.
- **Bluetooth `0x31` (78 bytes)**: `buf[0] == 0x31`, `buf[1]` = seq/tag, common body starts at `base = 2` (same layout as USB `base = 1`, followed by 4-byte CRC32 at `74..78`).
- **Bluetooth `0x01` Basic Guard**: Do NOT interpret rolling counter bytes as Mute button on 10-byte basic reports!

### 3.3 Bluetooth Wireless Microphone Uplink (`0xD4`)
- When BT mic duplex is enabled (`0xFF` mux state), DualSense delivers subpackets tagged `0xD4` containing Opus 48kHz mono 10ms frames (480 samples). Decode with `libopus` (`48000 Hz`, 1ch) and write into the PipeWire virtual mic source.

## 4. Output Reports (State, Adaptive Triggers, LEDs)

### 4.1 47-Byte Common State Body (`body[0..47]`)
- `body[0]` (`valid_flag0`):
  - `0x01`: compatible vibration (enable rumble motors)
  - `0x02`: haptics select (classic rumble emulation)
  - `0x04`: right trigger motor effect
  - `0x08`: left trigger motor effect
  - `0x10..0x80`: audio volume/routing flags (cleared when BT voice-coil pacer owns audio routing!)
- `body[1]` (`valid_flag1`):
  - `0x01`: mic mute LED (`body[8]`: `0` off, `1` solid orange, `2` pulse)
  - `0x02`: power save control (`body[9]`, bit `0x10` mutes mic DSP — clear when BT mic duplex active)
  - `0x04`: lightbar RGB (`body[44]=R, body[45]=G, body[46]=B`)
  - `0x08`: release/off lightbar
  - `0x10`: player indicator LEDs (`body[43]`)
  - `0x40`: power reduction control (`body[36] = 0x00` to avoid firmware dimming triggers during BT audio)
- `body[2]`: right (high-freq) rumble motor (`0..255`)
- `body[3]`: left (low-freq) rumble motor (`0..255`)
- `body[10..21]` (11 bytes): Right adaptive trigger effect block
- `body[21..32]` (11 bytes): Left adaptive trigger effect block

### 4.2 USB `0x02` Output (48 bytes)
- `out[0] = 0x02`, `out[1..48] = body[0..47]`.

### 4.3 Bluetooth `0x31` Output (78 bytes)
- `out[0] = 0x31`
- `out[1] = (seq << 4)` (4-bit monotonic sequence shared across `0x31`/`0x32`/`0x33`/`0x36`!)
- `out[2] = 0x10` (HID output tag)
- `out[3..50] = body[0..47]`
- `out[74..78] = crc32(0xA2, out[0..74])`

### 4.4 Adaptive Trigger Effect Blocks (11 bytes)
Supported modes (first byte `mode`, remaining 10 bytes params):
- `Off` (`0x05`)
- `Continuous / Feedback` (`0x01`: `start_pos`, `force`)
- `Section / Weapon` (`0x02`: `start_pos`, `end_pos`, `force`)
- `Vibration / Machine` (`0x06`: `frequency_hz`, `amplitude`, `start_pos`)
- `Multi-Position Feedback` (`0x21`: 10-zone strength bitfield)
- `Slope Feedback` (`0x22`)
- `Multi-Position Vibration` (`0x26`)

### 4.5 Virtual Xbox Series X|S (Bluetooth identity, not Sony BT framing)

- Input `01` (17 bytes): four LE u16 axes (down-positive Y), two LE 10-bit triggers in u16 slots, hat (0 neutral, 1–8 clockwise), LE button mask and Share byte.
- Output `03` (9 bytes): enable mask, LT, RT, strong, weak, on time, gap, repeats. Bits 3..0 replace only the selected motors. Levels saturate at 100; zero duration or level stops a channel. Times are in 10 ms units; repeats ≥ `E0` run until the 10 s safety limit, which also caps finite commands.
- LT/RT use full-travel `MultiVibration` (`0x26`, 16–40 Hz) above scaled level 2. Grip rumble follows the normal rumble slider. Expired channels relinquish trigger ownership independently.

## 5. Bluetooth Full-Feature Pacer (`0x32` HD Haptics & `0x36` Opus Audio)

Single-owner real-time loop running every **`10.6667 ms`** (`512 / 48000 s`) via Linux `timerfd` (`CLOCK_MONOTONIC`):

1. **Clock Ratio & Resampling**:
   - Input from PipeWire 4ch sink: `512` stereo frames @ `48 kHz` per tick (`FL/FR` = speaker/headset, `RL/RR` = haptics).
   - **Haptics Path (3 kHz voice-coil)**: Run 2nd-order Butterworth LPF (`fc = 1150 Hz @ 48 kHz`) on `RL/RR` (or Audio-to-Haptics DSP output), decimate 16:1 -> `32` stereo `i8` frames (`64 bytes`).
   - **Audio Path (Opus 48 kHz stereo)**: Resample `512 -> 480` frames (`10.0 ms @ 48 kHz`), encode with `libopus` (`OPUS_APPLICATION_AUDIO`, `160000 bps` CBR, `VBR=0`, `complexity=5`, `FORCE_MODE = CELT_ONLY`) -> exact `200`-byte frame.
2. **Dynamic Packet Selection**:
   - **Audio volume == 0% or silent**: emit **`0x32`** (142 bytes logical, CRC32 over `0..138`) — HD voice-coil haptics + coalesced 47-byte state (`~13.3 KB/s`).
   - **Audio streaming active**: emit **`0x36`** (398 bytes logical, CRC32 over `0..394`) — Opus 200-byte audio + 64-byte HD haptics + coalesced state.
   - **Idle / state-only**: emit **`0x31`** (78 bytes).
   - Note: Linux BlueZ/hidraw sends exact logical report lengths (no Windows 547-byte padding required unless descriptor mandates it — verify dynamically against HID report descriptor length!).
3. **Coalesced State Mailbox**:
   - Multiple `0x02` game output reports arriving inside one `10.667ms` tick are merged losslessly into `pending_body47` so trigger/LED updates are never dropped.

## 6. Visual Design Tokens (Shared Across iNiR, Decky, and Gamescope Overlay)

- **Input Orb**:
  - DualSense: Cobalt Blue `#2563EB` (highlight `#60A5FA`)
  - DualSense Edge: Orchid Purple `#9333EA` (highlight `#C084FC`)
- **Output Orb & 5-Sector Radial Wheel**:
  - `xbox360`: Emerald `#10B981`, glyph `A`
  - `direct`: Aurora Cyan `#38BDF8` (hollow ring + center dot), glyph `◎`
  - `virtual_ds5`: Indigo `#6366F1`, glyph `△`
  - `keyboard`: Warm Amber `#F59E0B`, glyph `K`
  - `ds4`: Coral Rose `#F43F5E`, glyph `○`
- **Paused / Disconnected**: Slate Gray `#64748B`, orbs split diagonally (`±6px`) when paused; hollow outline rings when waiting for controller.
- **Radial Wheel Ergonomics**:
  - Default trigger: long-press Mute (`>=420ms`); short-tap Mute (`<360ms`) toggles mic mute without opening wheel.
  - Optional chord triggers: `PS + Options`, `PS + Create` guarded by `PsChordGuard` (`90ms` reserve window, suppresses consumed buttons through full physical release).
  - Left stick Y: live slider (Rumble / Speaker Vol / Audio-to-Haptics gain).
  - Right stick: 5-sector slice selection with radial pop-out + inner direction arc; release to confirm.
  - Right face buttons: `R1` quick remap, `△` pause/resume, `□` toggle Hide Physical, `×` save profile for foreground game, `○` cancel/close.
