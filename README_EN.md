<div align="center">

# DualFlux

**Multi-protocol DualSense & DualSense Edge companion for Linux**  
*Arch Linux · SteamOS (Steam Deck) · NixOS · Generic Wayland / X11*

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Releases](https://img.shields.io/github/v/release/xy1092/dualflux?include_prereleases&label=Release)](https://github.com/xy1092/dualflux/releases)
[![Platform](https://img.shields.io/badge/Linux-Arch%20%7C%20SteamOS%20%7C%20NixOS%20%7C%20Wayland%2FX11-2DD4BF)](#download--installation)

[简体中文](README.md) · **English**

[Screenshots](#screenshots) · [Features](#key-features) · [Download & Install](#download--installation) · [Docs by OS](#documentation-by-os) · [Mock Quickstart](#try-without-a-controller)

</div>

---

## Screenshots

> **Ultra-lightweight Nothing OS 3.0 craft**: Pure-Rust system tray (`dualflux-desktop`, **`~4.2 MiB` RAM idle**) that spawns a native **GTK 4 + Cairo** `376×408` flyout on demand and reaps it on close — featuring a 24-tick machined emblem, 16×16 LED dot-matrix mode readout, `2×2` Cairo vector micro-tiles, and live Dark/Light Paper, surface style, and bilingual settings across KDE, GNOME, Hyprland, Sway, Niri, and XFCE. Also includes a **760px background-free transparent Muted Mineral Glass Radial HUD**, native Niri/iNiR edge capsule plugin, and SteamOS Decky QAM plugin.

<table>
  <tr>
    <td align="center"><img src="docs/assets/flyout-home.png" width="210" alt="Primary Flyout" /><br /><sub><b>Primary Flyout</b> · 24-Tick Dial / 1000Hz / 2×2 Vector Tiles</sub></td>
    <td align="center"><img src="docs/assets/flyout-feel.png" width="210" alt="Adaptive Triggers Curve" /><br /><sub><b>Adaptive Triggers</b> · Live L2/R2 Force Curve & Pulse Test</sub></td>
    <td align="center"><img src="docs/assets/flyout-controls.png" width="210" alt="Stick Curve & Remap" /><br /><sub><b>Controls & Axes</b> · Stick Curves / Deadzone / Gyro / Profiles</sub></td>
    <td align="center"><img src="docs/assets/flyout-test.png" width="210" alt="Live Hardware Test" /><br /><sub><b>Hardware Test</b> · Live Pad Map / Circularity % / Self-Test</sub></td>
  </tr>
</table>

<p align="center">
  <img src="docs/assets/radial-wheel-en.png" width="600" alt="760px Transparent Mineral Glass 5-Sector Radial HUD" /><br />
  <sub><b>760px Transparent Mineral Glass Radial HUD</b> · Floats directly over games with zero backdrop box, 5 muted mineral velvet hues & 360° stick-tracking arc (Generic Wayland GTK 4, Niri iNiR & Gamescope)</sub>
</p>

---

## Key Features

- **5 Seamless Output Protocols**: Native **Direct**, **Xbox** (Xbox Series X\|S `045e:0b13` 4-motor Impulse Triggers by default, Xbox 360 fallback), **DualShock 4**, **Desktop Keyboard & Mouse** (laptop-grade touchpad pointer + inertia scroll), and **Virtual DualSense** (wired remapping + full wireless features), with independent mode memory for USB vs. Bluetooth.
- **Full Adaptive Trigger Control**: Live resistance curve preview with independent L2/R2 or synced configuration across all DualSense hardware effects (`Feedback`, `Weapon`, `Bow`, `SlopeFeedback`, `Vibration`).
- **Native PipeWire 4ch Bluetooth HD Haptics & Audio**: Driverless userspace bridge for `0x32`/`0x33` voice-coil haptics, `0x36` wireless speaker/headset, and `0xD4` wireless mic; built-in real-time **Audio-to-Haptics (A2H)** DSP + WirePlumber rule to stop DualSense from hijacking your default desktop audio sink.
- **Hard-Real-Time Zero-Alloc Core (`dualfluxd`)**: Resident Rust daemon (`<10 MiB` RAM, zero hot-path allocations) with button chords/hold/turbo layers, stick response curves & deadzones, Rapid Trigger, Gyro + Flick Stick, and zero-polling Steam / Niri auto-profile switching.
- **Wired 1000 Hz Overclock & Hide Physical Controller**: Optional `dualflux-usb-oc` kernel module (Arch DKMS / NixOS) and least-privilege `dualflux-priv-helper` for standard DualSense 1000 Hz polling and virtual-mode physical pad isolation.

---

## Download & Installation

Choose your distribution below (detailed setup, desktop integration, permissions, and uninstall steps are organized by OS in `docs/`):

| Distribution | Recommended Frontend | Download / Entry Point | Full Guide |
| --- | --- | --- | --- |
| **Arch Linux / CachyOS / EndeavourOS** | GTK 4 Flyout + Tray + Overlay | Repo `packaging/arch/` `PKGBUILD` (`makepkg -si`) + `dualflux-usb-oc-dkms` | **[Arch Guide →](docs/ARCH-INSTALL.md)** |
| **SteamOS / Steam Deck / Bazzite** | Decky QAM + Gamescope Overlay | [GitHub Releases](https://github.com/xy1092/dualflux/releases) tarball or one-line installer below | **[SteamOS Guide →](docs/STEAMOS-INSTALL.md)** |
| **NixOS (Flake / Home Manager)** | iNiR QML Plugin or GTK 4 Flyout | Flake input `github:xy1092/dualflux` | **[NixOS Guide →](docs/NIXOS-INSTALL.md)** |
| **Ubuntu 24.04+ / Debian 13+ / Mint 22 / Pop!_OS** | GTK 4 Flyout + Tray + Transparent Radial | Native `.deb` release package or one-line installer (`--with-dkms` for 1000 Hz) | **[Ubuntu/Debian Guide →](docs/DEBIAN-UBUNTU-INSTALL.md)** |
| **Fedora / openSUSE / Other Linux** | GTK 4 Flyout + Tray + Transparent Radial | [GitHub Releases](https://github.com/xy1092/dualflux/releases) `dualflux-x86_64.tar.gz` or build from source | **[Generic Linux Guide →](docs/LINUX-GENERIC.md)** |

### Quick Download Commands by OS

<details>
<summary><b>SteamOS / Steam Deck (One-Line Auto Installer)</b></summary>

Switch to **Desktop Mode** and run in Konsole (downloads the latest GitHub Release, verifies SHA256, installs binaries, systemd user units, Decky plugin, and persistent udev rules without unlocking the read-only rootfs):

```bash
curl -fsSL https://raw.githubusercontent.com/xy1092/dualflux/main/packaging/steamos/bootstrap.sh | bash
```

For offline installation, download `dualflux-steamos-x86_64.tar.gz` from [GitHub Releases](https://github.com/xy1092/dualflux/releases).

> **Note on SteamOS Streamlining**: To stay in harmony with **Steam Input** and keep the read-only rootfs OTA-safe, the SteamOS Decky frontend intentionally omits features that overlap with Steam Input (button remapping, stick curves/deadzones, gyro/Flick Stick, touchpad mouse, and Xbox/DS4/Keyboard output toggles — keeping only `Direct` & `Virtual DS5` in QAM) as well as the GTK 4 desktop tray. It focuses strictly on hardware capabilities Steam Input lacks: Adaptive Triggers, PipeWire 4ch BT HD Haptics & audio, A2H DSP, non-hijack audio rules, 1000 Hz overclocking, and live hardware testing. Full breakdown: [docs/STEAMOS-INSTALL.md](docs/STEAMOS-INSTALL.md#steamos-版本精简说明删减了什么以及为什么).

</details>

<details>
<summary><b>Arch Linux / CachyOS / EndeavourOS (PKGBUILD)</b></summary>

```bash
git clone https://github.com/xy1092/dualflux.git
cd dualflux/packaging/arch/dualflux && makepkg -si
# (Recommended) Install the 1000 Hz USB overclock DKMS module for standard DualSense
cd ../dualflux-usb-oc-dkms && makepkg -si
```

Service activation and desktop tray notes: [docs/ARCH-INSTALL.md](docs/ARCH-INSTALL.md).

</details>

<details>
<summary><b>NixOS (Flake)</b></summary>

Add the flake input (pick `.packages.x86_64-linux.desktop`, `.inir-plugin`, `.daemon`, or `.default`):

```nix
inputs.dualflux = {
  url = "github:xy1092/dualflux";
  inputs.nixpkgs.follows = "nixpkgs";
};
```

Full NixOS and Home Manager module setup: [docs/NIXOS-INSTALL.md](docs/NIXOS-INSTALL.md).

</details>

<details>
<summary><b>Ubuntu 24.04+ / Debian 13+ / Linux Mint 22 (Native <code>.deb</code> One-Line Installer)</b></summary>

Downloads the latest `dualflux-ubuntu-debian-amd64.deb` from GitHub Releases, verifies SHA256, installs via `apt` with automatic runtime dependency resolution, and enables the user daemon & tray services:

```bash
curl -fsSL https://raw.githubusercontent.com/xy1092/dualflux/main/packaging/debian/install.sh | bash
```

To also install the optional **1000 Hz USB overclock DKMS module** for standard DualSense:

```bash
curl -fsSL https://raw.githubusercontent.com/xy1092/dualflux/main/packaging/debian/install.sh | bash -s -- --with-dkms
```

Offline install: download `dualflux-ubuntu-debian-amd64.deb` from [GitHub Releases](https://github.com/xy1092/dualflux/releases) and run `sudo apt install ./dualflux-ubuntu-debian-amd64.deb` (uninstall: `sudo apt remove dualflux`). Full guide: [docs/DEBIAN-UBUNTU-INSTALL.md](docs/DEBIAN-UBUNTU-INSTALL.md).

</details>

<details>
<summary><b>Fedora / openSUSE / Other Linux (Prebuilt Tarball or Build from Source)</b></summary>

Download `dualflux-x86_64.tar.gz` from [GitHub Releases](https://github.com/xy1092/dualflux/releases) (includes daemon, CLI, GTK 4 flyout & transparent radial HUD, system tray, and systemd/udev/WirePlumber rules), or compile from source:

```bash
git clone https://github.com/xy1092/dualflux.git
cd dualflux
cargo build --release --bin dualfluxd --bin dualfluxctl --bin dualflux-overlay --bin dualflux-desktop --bin dualflux-flyout
```

Distro build dependencies, udev/WirePlumber rules, and optional 1000 Hz module: [docs/LINUX-GENERIC.md](docs/LINUX-GENERIC.md).

</details>

---

## Architecture

```text
DualSense / Edge ── USB / Bluetooth ──► dualfluxd ──► Direct / uinput / uhid + PipeWire 4ch
                                             │
                                   Unix socket · NDJSON v1
                                             │
        ┌────────────────┬───────────────────┼──────────────────┬──────────────────┐
  dualfluxctl   dualflux-desktop    iNiR QML Plugin    Decky QAM Plugin   dualflux-overlay
  (CLI / Script)  + dualflux-flyout   (NixOS / Niri)     (SteamOS QAM)      (Gamescope / Wayland)
                  (Universal GTK 4)
```

---

## Documentation by OS

- **Install & Usage**: [Arch Linux](docs/ARCH-INSTALL.md) · [Debian / Ubuntu](docs/DEBIAN-UBUNTU-INSTALL.md) · [SteamOS / Steam Deck](docs/STEAMOS-INSTALL.md) · [NixOS / iNiR](docs/NIXOS-INSTALL.md) · [Other Linux (Fedora / openSUSE)](docs/LINUX-GENERIC.md)
- **Design & Protocol**: [ARCHITECTURE.md](ARCHITECTURE.md) · [IPC Protocol (PROTOCOL.md)](docs/PROTOCOL.md) · [ROADMAP.md](docs/ROADMAP.md)

---

<a id="try-without-a-controller"></a>
## Try Without a Controller (Mock Mode)

```bash
# Terminal A: start the daemon with a simulated DualSense
cargo run --bin dualfluxd -- --mock --socket "$XDG_RUNTIME_DIR/dualflux-demo.sock"

# Terminal B: launch the native GTK 4 flyout against the mock daemon
cargo run --bin dualflux-flyout -- --socket "$XDG_RUNTIME_DIR/dualflux-demo.sock"
```

---

## Acknowledgements, References & License

DualFlux builds upon and gratefully acknowledges the following open-source projects and references (each retaining its own license):

- **[AkiR1n/DualFusion](https://github.com/AkiR1n/DualFusion)** (MIT): Original inspiration, protocol notes, Bluetooth `0x32`/`0x33`/`0x36`/`0xD4` HD haptics/audio insights, and radial menu UX reference.
- **[Linux `hid-playstation`](https://github.com/torvalds/linux/blob/master/drivers/hid/hid-playstation.c)** (GPL-2.0-or-later): Sony DualSense / DualSense Edge HID report reference and Linux input semantics.
- **[PipeWire](https://gitlab.freedesktop.org/pipewire/pipewire)** (MIT) & **[Opus (`libopus`)](https://github.com/xiph/opus)** (BSD-3-Clause): Native 4-channel Linux audio graph and wireless Bluetooth audio codec.
- **[GTK 4](https://gitlab.gnome.org/GNOME/gtk)** & **[gtk4-layer-shell](https://github.com/wmww/gtk4-layer-shell)**: Lightweight native desktop flyout and Wayland non-focusable overlay wheel.
- **[snowarch/iNiR](https://github.com/snowarch/iNiR)** & **[Quickshell](https://git.outfoxxed.me/outfoxxed/quickshell)**: Native NixOS / Niri floating capsule and QML plugin host.
- **[SteamDeckHomebrew/decky-loader](https://github.com/SteamDeckHomebrew/decky-loader)** (GPL-2.0 / LGPL-2.1): SteamOS Gaming Mode QAM plugin host and `@decky/api` / `@decky/ui`.
- **[GNU Unifont](https://unifoundry.com/unifont/)**: 16×16 LED dot-matrix glyph reference for mode readouts.

Licensed under the [MIT License](LICENSE). Full third-party notices and license texts are listed in [THIRD-PARTY.txt](THIRD-PARTY.txt).
