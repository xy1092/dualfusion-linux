# DualFusion Linux — Master Architecture

> Native Linux re-architecture of DualFusion for **DualSense & DualSense Edge**, built as a first-class citizen for **NixOS (Niri + iNiR)** and **SteamOS (Gaming Mode + Desktop Mode)**.

## 1. Design Goals (10,000x Upgrade Over Windows)

1. **Zero Out-of-Tree Drivers**: Linux `uhid` (virtual DualSense/Edge, DS4 and Xbox Series X|S) + `uinput` (classic Xbox 360 / Keyboard+Mouse) + `EVIOCGRAB` & dynamic `hidraw` ACL ("Linux HidHide").
2. **Driverless Bluetooth Full Features**: Native **PipeWire** 4-channel virtual sink (`FL/FR` speaker/headset + `RL/RR` voice-coil haptics) + virtual mic source, driven by a hard-RT Rust `10.667ms` pacer emitting `0x32` (3kHz HD haptics), `0x36` (Opus 48kHz 160kbps CELT-only audio+haptics), and decoding `0xD4` wireless mic.
3. **Beyond-Original Differentiators**:
   - **Global Audio-to-Haptics DSP**: Tap any game's 2ch PipeWire audio stream and drive DualSense voice-coil haptics in real time (configurable crossover, gain, threshold, stereo separation).
   - **Sub-Millisecond Global Mute Sync (`<1ms`)**: PipeWire event-driven mute sync; bind the physical Mute button + orange LED to either the controller mic, system default mic, or a chosen app/source (Discord/OBS).
   - **Esports Gyro + Laptop-Grade Touchpad**: Flick Stick, trigger-gated gyro, inertial touchpad mouse, tap/2-finger click/scroll, radial dial scroll, and Wayland/Niri multi-finger gestures.
   - **True Microsecond Telemetry**: Real HID inter-packet latency histogram (p50/p95/p99/max) and USB 1000Hz polling verification without HVCI hacks.
   - **Zero-Polling Per-Game Switching**: Niri IPC `event-stream` (`WindowFocusChanged`) + Steam `AppId` process/env monitor.
4. **Decoupled Core + Dual Flagship Frontends**:
   - Single `<15MB` zero-GC Rust daemon (`dualfusiond`) serving Unix Socket JSON-RPC + NDJSON telemetry stream.
   - **NixOS Flagship**: Native **iNiR (`qs-rs`/QML)** plugin + Wayland `wlr-layer-shell` non-focusable Overlay radial wheel & Tactile Jewel dual-orb flyout with GPU shader iris/aperture animations.
   - **SteamOS Flagship**: **Decky Loader** QAM plugin (Gaming Mode) + **`GAMESCOPE_EXTERNAL_OVERLAY`** non-focusable in-game 5-sector radial wheel (shared Rust renderer that also runs as a universal Wayland `layer-shell` overlay on KDE/GNOME/Hyprland).

---

## 2. Monorepo Layout

```text
dualfusion-linux/
├── flake.nix                         # Nix Flake: packages, nixosModules, homeManagerModules, devShells, checks
├── Cargo.toml                        # Rust workspace
├── AGENTS.md                         # Engineering guardrails
├── ARCHITECTURE.md                   # This document
├── docs/
│   ├── PROTOCOL.md                   # DualSense USB/BT HID + CRC32 + 0x32/0x36/0xD4 + UI palette spec
│   ├── ROADMAP.md                    # Ordered milestones T01..T10
│   └── tasks/                        # Scoped task briefs for pi coder
├── crates/
│   ├── dualfusion-proto/             # Pure HID report parser/builder, CRC32, triggers, 512->480 DSP helpers
│   ├── dualfusion-core/              # Profiles, mapping, curves, gyro/FlickStick, touchpad, radial FSM, A2H DSP
│   ├── dualfusion-ipc/               # Versioned Unix Socket JSON-RPC + streaming event schema
│   ├── dualfusion-daemon/            # `dualfusiond`: hidraw, uhid, uinput, ACL hide, PipeWire, Opus BT pacer, monitors
│   ├── dualfusion-cli/               # `dualfusionctl`: CLI control, diagnostics, mock mode, latency bench
│   └── dualfusion-overlay/           # Standalone GPU/Skia non-focusable radial wheel + HUD (Gamescope X11 atom + Wayland layer-shell)
├── ui/
│   ├── inir-plugin/                  # NixOS iNiR (Quickshell/QML) plugin: dual-orb flyout, radial wheel, settings, tests
│   └── steamos-decky/                # SteamOS Decky Loader plugin (React/TS frontend + thin Python bridge to Unix socket)
├── nix/
│   ├── package.nix                   # Nix derivation for dualfusiond, dualfusionctl, dualfusion-overlay
│   ├── nixos-module.nix              # services.dualfusion (udev, uhid/uinput groups, rtkit, hid-bpf/poll, acl helper)
│   └── hm-module.nix                 # Home Manager module (systemd user service, iNiR plugin, Niri window/layer rules)
└── packaging/
    └── steamos/                      # Zero-rootfs-mutation SteamOS install/uninstall scripts, udev rules, systemd user unit
```

---

## 3. Core Architecture (`dualfusiond`)

### 3.1 Threading & Latency Model

| Thread / Task | Priority | Budget | Responsibility |
| :--- | :--- | :--- | :--- |
| `hid-input` | RT (`SCHED_FIFO` / RTKit) | `<250μs` | Blocking `poll()`/`read()` on physical `/dev/hidraw*` (USB 1000Hz or BT 250–500Hz), zero-alloc parse -> `dualfusion-core` pipeline -> emit to `uhid`/`uinput`, update atomic telemetry |
| `bt-pacer` | RT (`timerfd`, `10.667ms`) | `<500μs` | Single-owner BT output sequence (`0x31`/`0x32`/`0x36`), consumes lock-free SPSC rings from PipeWire 4ch sink & A2H DSP, runs 2nd-order Butterworth LPF (1150Hz) + 3kHz decimation + `libopus` CELT-only encode + `0xD4` mic decode |
| `pipewire-loop` | PipeWire RT data loop | callback | Hosts `DualSense Wireless (4ch Haptics + Audio)` virtual sink, `DualSense Wireless Mic` virtual source, Audio-to-Haptics capture tap, and `<1ms` system/controller mute observer |
| `control-tokio` | Normal async | non-RT | Unix Socket IPC server (`$XDG_RUNTIME_DIR/dualfusion.sock`), profile persistence, device hotplug (`udev`/netlink), Niri `event-stream` & Steam `AppId` foreground monitors, HidHide ACL transitions |

### 3.2 Five Output Modes (Per-Profile Wired & Bluetooth Remembered Separately)

1. **`direct` (Native Direct / 默认)**
   - Releases virtual devices and restores full user ACL on physical `hidraw`/`evdev`.
   - Zero-latency native game access; keeps passive read-only monitor (only when permitted & non-exclusive) for battery, mute LED sync, 4ch audio guard, and radial trigger.
2. **`xbox360` (Virtual Xbox, unchanged v1 mode name)**
   - Defaults to a Bluetooth Xbox Series X|S identity (`045e:0b13` via `uhid`) with four independent motors. The daemon translates trigger vibration to DualSense effects. Native trigger overrides follow Virtual DS5 policy.
   - Profile patch `xbox_impulse_strength` (0–100, default 100) rescales live. Set `xbox_impulse_triggers` to false for classic Xbox 360 (`045e:028e` via `uinput`), also used if UHID creation fails. Both paths share the XInput mapper and Guide settings.
3. **`ds4` (Virtual DualShock 4 via `uhid` or `uinput`)**
   - Emulates DS4 v2 (`0x054c:0x09cc`) with 6-axis gyro/accel + dual-finger touchpad coordinate scaling (`1920x1080 -> 1920x943`), suppressing touchpad contacts while touchpad-mouse is active.
4. **`keyboard` (Desktop Keyboard & Mouse via `uinput`)**
   - Full keyboard + relative mouse + smooth scroll (`REL_WHEEL_HI_RES`, `REL_HWHEEL_HI_RES`), one-click desktop preset, laptop-grade touchpad mouse with inertia, 45ms press anti-jitter, tap/2-finger click, radial dial scroll on stick/touchpad.
5. **`virtual_ds5` (Virtual DualSense / Bluetooth Full Features via `uhid`)**
   - Registers a genuine HID virtual DualSense (`0x054c:0x0ce6`, or Edge `0x054c:0x0df2`) via `/dev/uhid`. Profile `edge_persona` forces an Edge descriptor and firmware identity on a standard pad.
   - **Wired**: Full remapping + lossless `0x02` output report passthrough (adaptive triggers, RGB lightbar, classic rumble scaling, optional user overrides).
   - **Bluetooth**: Translates game `0x02` state into `0x31` + drives `0x32` (3kHz HD voice-coil haptics) / `0x36` (Opus 48kHz audio + haptics) / `0xD4` (duplex wireless mic) bridged seamlessly to PipeWire!

### 3.3 Linux "HidHide" (Anti-Double-Input Without USB Reset)

- **Layer 1 (`evdev`)**: `EVIOCGRAB` on physical DualSense `/dev/input/event*` nodes (gamepad, motion sensors, touchpad). Works unprivileged whenever the user owns the device.
- **Layer 2 (`hidraw`)**: Proton / Steam Input often read `/dev/hidraw*` directly.
  - The daemon passes its open physical Sony descriptor to a per-connection helper (NixOS capability wrapper or SteamOS system socket). It restricts the peer UID's named ACL, watches for uaccess changes, and restores the grant on socket EOF, including daemon death.
  - If another process already has the device open, the helper first rebinds the HID driver (not the transport), then returns the newly isolated fd. Otherwise no rebind is needed. Inaccessible process descriptors and a missing helper can limit isolation.

---

## 4. IPC Wire Contract (`dualfusion-ipc`)

Transport: Unix domain stream socket at `$XDG_RUNTIME_DIR/dualfusion.sock`, **NDJSON** (newline-delimited UTF-8 JSON, protocol version `v1`).

### 4.1 Client -> Daemon Requests

```json
{"id": 1, "op": "get_state"}
{"id": 2, "op": "subscribe", "topics": ["state", "radial", "telemetry", "bt_debug", "ops_log"], "telemetry_hz": 60}
{"id": 3, "op": "set_mode", "mode": "xbox360", "transport": "auto"}
{"id": 4, "op": "set_paused", "paused": true}
{"id": 5, "op": "set_hide_physical", "enabled": true}
{"id": 6, "op": "set_rumble", "percent": 80}
{"id": 7, "op": "set_speaker_volume", "percent": 70}
{"id": 8, "op": "set_mic_mute", "muted": true, "target": "controller"}
{"id": 9, "op": "set_audio_to_haptics", "enabled": true, "gain": 1.2, "lowpass_hz": 180, "threshold": 0.05}
{"id": 10, "op": "set_triggers", "scope": "profile", "sync": true, "left": {"mode": "feedback", "position": 3, "strength": 6}, "right": {"mode": "feedback", "position": 3, "strength": 6}}
{"id": 11, "op": "trigger_test", "kind": "haptics_both", "duration_ms": 600}
{"id": 12, "op": "profile_save_for_foreground", "name": "Ghost of Tsushima"}
{"id": 13, "op": "profile_upsert", "profile": { ... }}
{"id": 14, "op": "radial_action", "action": "close"}
```

### 4.2 Daemon -> Client Events

- **`state`**: Connected controller model (`none | dualsense | dualsense_edge`), transport (`usb | bluetooth`), battery (`percent`, `charging`, `full`), active/editing profile IDs, wired/BT remembered modes, effective mode, paused, hide-physical status, `edge_persona`, `isolation_degraded` (both default false), polling rate (`hz`, `p50_us`, `p99_us`), mute state, foreground app (`source: niri | steam | proc`, `app_id`, `title`, `pid`), audio-to-haptics state, health warnings.
- **`radial`**: Open/closed state, 7-position screen anchor, highlighted sector (`xbox360 | direct | virtual_ds5 | keyboard | ds4 | none`), right-stick angle/magnitude, left-stick slider target (`rumble | speaker_vol | a2h_gain`) & value, battery summary, quick-action hints.
- **`telemetry`**: Live sticks (`lx/ly/rx/ry`), triggers (`l2/r2`), button bitmask, 6-axis gyro/accel, 2-finger touchpad points, active adaptive trigger feedback, polling histogram buckets (only streamed when a diagnostic/test panel subscribes!).
- **`bt_debug`**: `packets_31`, `packets_32`, `packets_36`, `mic_packets`, `haptic_peak_pct`, `audio_peak_pct`, `mic_peak_pct`, `opus_version`, `write_errors`.
- **`ops_log`**: Dual-column raw input -> mapped output log frames (only streamed when log viewer is open).

---

## 5. Dual Flagship UI Architecture

### 5.1 Flagship A: NixOS + Niri + iNiR Plugin (`ui/inir-plugin/`)
- Follows the exact iNiR plugin structure (`plugin.json` + `Panel.qml` + subcomponents, matching `/etc/nixos/modules/home/inir/plugins/asus-hardware`).
- **Tactile Jewel Dual-Orb Flyout**:
  - Left orb (input): Cobalt Blue (DualSense) / Orchid Purple (Edge) with radial battery arc + percentage; click opens **Hardware Test & Latency Histogram** drawer.
  - Right orb (output): Protocol enamel color + pure-white glyph (`Xbox` Emerald `#10B981`, `DS4` Coral `#F43F5E`, `DS5` Indigo `#6366F1`, `Keyboard` Amber `#F59E0B`, `Direct` Aurora Cyan hollow ring + center dot `#38BDF8`).
  - GPU-accelerated QML ShaderEffect / `NumberAnimation` for **iris aperture morphing**, **dual-glyph vertical roll**, **rumble pulse ripple**, and **curved 5-mode hover arc** (scroll wheel or direct click).
- **Non-Focusable In-Game Radial Wheel**:
  - Dedicated `PanelWindow` on `WlrLayer.Overlay` with `WlrKeyboardFocus.None` and `exclusionMode: ExclusionMode.Ignore`.
  - Driven 100% by `dualfusiond`'s `radial` IPC stream — opens instantly on long-press Mute (or `PS+Options`), never steals focus from fullscreen Niri / XWayland / Gamescope windows!
- **Auto-Switching**: `dualfusiond` natively listens to `niri msg --json event-stream` for `WindowFocusChanged` (`app_id` + `title`).

### 5.2 Flagship B: SteamOS Gaming Mode & Desktop Mode
- **Decky Loader Plugin (`ui/steamos-decky/`)**:
  - Lightweight React/TypeScript QAM panel styled with Steam Deck UI primitives (`decky-frontend-lib` / `@decky/ui`).
  - Thin Python backend bridges Decky calls straight to `$XDG_RUNTIME_DIR/dualfusion.sock` (zero duplicate logic!).
  - Features: Tactile dual-orb header, 1-click 5-mode switcher, per-Steam-`AppId` profile bind, Bluetooth 4ch HD Haptics + Audio-to-Haptics live sliders, adaptive trigger presets, mute LED target, live polling/BT health diagnostics.
- **Gamescope External Overlay (`crates/dualfusion-overlay/`)**:
  - Renders the exact same **5-sector precision radial wheel + left-stick slider + right button cluster + battery bar** at 60–120fps using lightweight Rust rendering (`tiny-skia` / `wgpu`).
  - **SteamOS Gaming Mode backend**: Creates an X11 borderless transparent window on Gamescope's XWayland display and sets `GAMESCOPE_EXTERNAL_OVERLAY = 1` (and `GAMESCOPE_INPUT_COUNTER` / non-focusable flags) so Gamescope composites it directly above fullscreen games without stealing focus!
  - **Universal Linux Desktop fallback**: Same renderer on Wayland `wlr-layer-shell` (`Overlay`, no keyboard focus), so KDE (SteamOS Desktop Mode), GNOME, and Hyprland get the exact same in-game radial wheel even without iNiR.

---

## 6. Verification Strategy (Without SteamOS Hardware On Hand)

1. **Automated Unit & Protocol Tests**: Every byte of USB `0x01`/`0x02`, BT `0x31`/`0x32`/`0x36`/`0xD4`, CRC32, adaptive trigger encoding, 512→480 resampling, Audio-to-Haptics DSP, remapping, Flick Stick, touchpad inertia, `PsChordGuard`, and `RadialSession` tested in `cargo test`.
2. **Mock Hardware Mode (`dualfusiond --mock`)**: Synthetic DualSense device emitting realistic inputs, battery ticks, and simulated 1000Hz / BT metrics so iNiR plugin, Decky UI, and Gamescope Overlay can be tested end-to-end anytime.
3. **Local Gamescope Verification on NixOS**: The user's NixOS host already has `gamescope` installed (`/run/wrappers/bin/gamescope`), so we can **directly test `dualfusion-overlay`'s `GAMESCOPE_EXTERNAL_OVERLAY` rendering inside a nested `gamescope` window on NixOS**!
4. **Local Real DualSense Hardware Testing**: Validate USB 1000Hz, `uhid` virtual DS5, `uinput` Xbox360/DS4/Keyboard, `EVIOCGRAB` + `hidraw` ACL hide, PipeWire 4ch BT haptics (`0x32`/`0x36`), and `<1ms` mute LED sync directly on the user's DualSense.
5. **SteamOS Packaging Verification**: Validate Decky plugin TypeScript build (`pnpm build`), Python bridge syntax/unit tests, `shellcheck` on `packaging/steamos/*.sh`, and dry-run install into a temporary `HOME` sandbox.
