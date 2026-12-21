# DualFusion Linux — Parallel Execution Roadmap

All milestones are designed for the **Architect (Antigravity) + Coder (`pi` on `magpie/group/gpt6.3astra`)** workflow.

## Phase 1: Foundation, Protocol & Core Engine (Zero-Hardware Testable)
- **T01 — Workspace, Nix Flake DevShell, `dualfusion-proto`, `dualfusion-ipc`**
  - Cargo workspace, `flake.nix` (`devShells`, formatting, checks), full DualSense USB/BT HID codec + CRC32 + adaptive trigger encoders + 512->480 DSP helpers + versioned IPC schema + comprehensive unit tests.
- **T02 — `dualfusion-core` Engine**
  - Profiles (wired & BT independent mode memory, per-game matching), button remapping + combo/hold layers, stick deadzone & response curves, Gyro + Flick Stick, laptop-grade touchpad mouse (inertia, 45ms press guard, tap/2-finger click, dial scroll), `PsChordGuard`, `MuteTapDetector`, `RadialSession` FSM, Audio-to-Haptics DSP, microsecond polling latency histogram + full deterministic test suite.

## Phase 2: Linux Native Daemon (`dualfusiond`) & CLI
- **T03 — Physical HID, Virtual Outputs (`uinput` + `uhid`), HidHide ACL, Mock Mode & CLI**
  - `hidraw` USB/BT reader & writer, `uinput` Xbox360 / DS4 / Keyboard+Mouse emitters, `uhid` Virtual DualSense/Edge with lossless `0x02` feedback passthrough, `EVIOCGRAB` + dynamic `hidraw` ACL isolation with crash-safe restore, `--mock` synthetic controller mode, Unix Socket IPC server, `dualfusionctl` CLI.
- **T04 — PipeWire 4ch Haptics/Audio Bridge, BT Pacer (`0x32`/`0x36`/`0xD4`) & Monitors**
  - PipeWire native 4ch virtual Sink + virtual Mic Source + Audio-to-Haptics tap + `<1ms` hardware/system mute sync; RT `timerfd` `10.667ms` BT pacer with `libopus` CELT-only encoding & `0xD4` decoding; Niri IPC `event-stream` & Steam `AppId` foreground monitors; USB 1000Hz polling inspector/helper.

## Phase 3: Dual Flagship Frontends (Can Run in Parallel After T03!)
- **T05 — NixOS Flagship: iNiR Native Plugin (`ui/inir-plugin/`)**
  - Quickshell/QML component plugin (`plugin.json` + `Panel.qml` + `DualOrb.qml` + `RadialOverlay.qml` + `DiagnosticsView.qml` + `ProfileEditor.qml`) with GPU iris/aperture animations, curved 5-mode hover arc, `wlr-layer-shell` Overlay non-focusable radial wheel, and live socket bridge.
- **T06 — Universal & SteamOS Overlay (`crates/dualfusion-overlay/`)**
  - Fast Rust GPU/Skia renderer for the 5-sector radial wheel + compact status HUD with dual backends: X11 **`GAMESCOPE_EXTERNAL_OVERLAY`** (SteamOS Gaming Mode, testable locally under NixOS `gamescope`!) and Wayland **`wlr-layer-shell`** (KDE/GNOME/Hyprland).
- **T07 — SteamOS Flagship: Decky Loader Plugin (`ui/steamos-decky/`)**
  - React/TypeScript QAM sidebar plugin + Python Unix-socket bridge to `dualfusiond` + per-Steam-`AppId` quick-bind + BT 4ch haptics & Audio-to-Haptics controls + diagnostics view.

## Phase 4: Packaging, NixOS Module, SteamOS Installer & Real-Hardware Polish
- **T08 — NixOS Flake Packaging (`nix/`) & `nixos-lab` Verification**
  - `nix/package.nix`, `nix/nixos-module.nix` (`services.dualfusion`), `nix/hm-module.nix` (iNiR plugin + user service + Niri rules), validated with `nix flake check` and isolated `pi-lab` testing.
- **T09 — SteamOS Zero-RootFS-Mutation Packaging (`packaging/steamos/`)**
  - Self-contained install/uninstall scripts, persistent `/etc/udev/rules.d/70-dualfusion.rules`, systemd user service, Decky bundle packaging, sandboxed install verification & `shellcheck`.
- **T10 — Real DualSense Hardware Calibration & End-to-End Tuning**
  - Live hardware validation with the user's DualSense (USB 1000Hz, BT `0x31`/`0x32`/`0x36`/`0xD4`, adaptive triggers, mute LED `<1ms` sync, Steam/Proton game testing, nested Gamescope overlay verification).
