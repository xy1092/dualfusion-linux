<div align="center">

# DualFlux

**面向 Linux 的 DualSense / DualSense Edge 多协议融合助手**  
*Multi-protocol DualSense & DualSense Edge companion for Linux (Arch · SteamOS · NixOS · Generic Wayland/X11)*

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Releases](https://img.shields.io/github/v/release/xy1092/dualflux?include_prereleases&label=Release)](https://github.com/xy1092/dualflux/releases)
[![Platform](https://img.shields.io/badge/Linux-Arch%20%7C%20SteamOS%20%7C%20NixOS%20%7C%20Wayland%2FX11-2DD4BF)](#下载与安装)

**简体中文** · [English](README_EN.md)

[界面预览](#界面预览) · [核心特性](#核心特性) · [下载与安装](#下载与安装) · [系统文档](#按系统文档) · [快速试用](#无需手柄试用)

</div>

---

## 界面预览

> **极轻架构 · Nothing OS 3.0 精工界面**：纯 Rust 系统托盘待机仅 **`~4.2 MiB` 内存**，按需弹出原生 **GTK 4 + Cairo** `376×408` 主控浮窗（关闭即回收进程），配备 24 刻度机械徽章、16×16 LED 点阵模式标、`2×2` Cairo 矢量微砖及深色/浅色纸白/材质/双语实时切换，兼容 KDE / GNOME / Hyprland / Sway / Niri / XFCE；另附 **760px 纯透明克制矿彩无焦点 5 扇区轮盘**、Niri iNiR 悬浮胶囊插件与 SteamOS Decky 插件。

<table>
  <tr>
    <td align="center"><img src="docs/assets/flyout-home.png" width="210" alt="主控浮窗" /><br /><sub><b>主控面板</b> · 24 刻度表盘 / 1000Hz / 2×2 矢量微砖</sub></td>
    <td align="center"><img src="docs/assets/flyout-feel.png" width="210" alt="自适应扳机曲线" /><br /><sub><b>自适应扳机</b> · L2/R2 独立阻力曲线与脉冲测试</sub></td>
    <td align="center"><img src="docs/assets/flyout-controls.png" width="210" alt="摇杆曲线与按键配置" /><br /><sub><b>摇杆与映射</b> · 响应曲线 / 死区 / 陀螺仪 / 方案</sub></td>
    <td align="center"><img src="docs/assets/flyout-test.png" width="210" alt="实时硬件检测" /><br /><sub><b>硬件检测</b> · 实时手柄图示 / 圆度误差 / 脉冲自检</sub></td>
  </tr>
</table>

<p align="center">
  <img src="docs/assets/radial-wheel.png" width="600" alt="760px 纯透明克制矿彩无焦点 5 扇区轮盘" /><br />
  <sub><b>760px 纯透明无焦点 5 扇区轮盘</b> · 无矩形底框悬浮于游戏之上，五色低饱和矿彩丝绒渐变 + 360° 摇杆追踪弧（支持通用 Wayland GTK 4、Niri iNiR 与 Gamescope）</sub>
</p>

---

## 核心特性

- **五种协议无缝切换**：原生直连（`Direct`）、Xbox（默认 Series X\|S `045e:0b13` 四马达冲击扳机，可退回 Xbox 360）、DualShock 4、桌面键鼠（触控板鼠标 + 惯性滚动）、虚拟 DualSense（有线映射 + 蓝牙全功能），USB 与蓝牙各自记忆模式。
- **自适应扳机实时调校**：支持 `Feedback` / `Weapon` / `Bow` / `SlopeFeedback` / `Vibration` 全部硬件参数、L2/R2 同步或独立配置与实时阻力曲线预览。
- **PipeWire 原生 4ch 蓝牙高清触觉与音频**：纯用户态驱动蓝牙 `0x32`/`0x33` 音圈触觉、`0x36` 无线扬声器/耳机与 `0xD4` 无线麦；内置全局 **Audio-to-Haptics (A2H)** 实时音频转触觉 DSP，并附带 WirePlumber 规则防止插手柄抢占系统声卡。
- **硬实时零分配核心 (`dualfluxd`)**：Rust 常驻守护进程（`<10 MiB` 内存，热路径 0 堆分配），支持按键映射/组合键/连发、摇杆死区与曲线、Rapid Trigger、陀螺仪 + Flick Stick、Steam / Niri 自动切换游戏方案。
- **有线 1000 Hz 超频与实体手柄隐藏**：提供 `dualflux-usb-oc`（DKMS / NixOS 内核模块）与最小权限 `dualflux-priv-helper`，支持普通 DualSense 有线 1000 Hz 与虚拟模式下隐藏实体手柄防双输入。

---

## 下载与安装

请根据你的 Linux 发行版选择对应入口（详细步骤、权限模型、桌面适配与卸载均已按系统拆分至 `docs/`）：

| 适用系统 | 推荐前端 | 下载 / 快捷入口 | 完整文档 |
| --- | --- | --- | --- |
| **Arch Linux / CachyOS / EndeavourOS** | GTK 4 浮窗 + 托盘 + 游戏轮盘 | 仓库 `packaging/arch/` `PKGBUILD` (`makepkg -si`) + `dualflux-usb-oc-dkms` | **[Arch 安装指南 →](docs/ARCH-INSTALL.md)** |
| **SteamOS / Steam Deck / Bazzite** | Decky QAM + Gamescope 轮盘 | [GitHub Releases](https://github.com/xy1092/dualflux/releases) 发行包或下方一行命令 | **[SteamOS 安装指南 →](docs/STEAMOS-INSTALL.md)** |
| **NixOS (Flake / Home Manager)** | iNiR QML 插件或 GTK 4 浮窗 | Flake 输入 `github:xy1092/dualflux` | **[NixOS 安装指南 →](docs/NIXOS-INSTALL.md)** |
| **Ubuntu 24.04+ / Debian 13+ / Mint 22 / Pop!_OS** | GTK 4 浮窗 + 托盘 + 透明矿彩轮盘 | 原生 `.deb` 发行包或一行自动安装（支持 `--with-dkms` 1000Hz） | **[Ubuntu/Debian 指南 →](docs/DEBIAN-UBUNTU-INSTALL.md)** |
| **Fedora / openSUSE / 其他 Linux** | GTK 4 浮窗 + 托盘 + 透明矿彩轮盘 | [GitHub Releases](https://github.com/xy1092/dualflux/releases) `dualflux-x86_64.tar.gz` 或源码编译 | **[通用 Linux 指南 →](docs/LINUX-GENERIC.md)** |

### 各系统快速下载命令

<details>
<summary><b>SteamOS / Steam Deck（一行自动下载安装）</b></summary>

切换到 **Desktop Mode**，在终端运行（自动从 GitHub Releases 下载最新版、校验 SHA256 并配置 Decky 插件与 systemd 服务，不解锁只读分区）：

```bash
curl -fsSL https://raw.githubusercontent.com/xy1092/dualflux/main/packaging/steamos/bootstrap.sh | bash
```

离线安装可前往 [GitHub Releases](https://github.com/xy1092/dualflux/releases) 手动下载 `dualflux-steamos-x86_64.tar.gz`。

> **SteamOS 专属精简说明**：为了避免与 **Steam Input** 冲突并保持只读根分区 OTA 安全，SteamOS Decky 版特意精简了与 Steam Input 重叠的按键映射 / 摇杆曲线 / 陀螺仪 / Xbox·DS4·键鼠切换，专注提供自适应扳机、蓝牙 4ch 高清触觉与音频、A2H、防抢占声卡、1000 Hz 超频与硬件检测。完整删减清单与原因见 [docs/STEAMOS-INSTALL.md](docs/STEAMOS-INSTALL.md#steamos-版本精简说明删减了什么以及为什么)。

</details>

<details>
<summary><b>Arch Linux / CachyOS / EndeavourOS（PKGBUILD 构建）</b></summary>

```bash
git clone https://github.com/xy1092/dualflux.git
cd dualflux/packaging/arch/dualflux && makepkg -si
# （推荐）安装普通 DualSense 1000 Hz 超频 DKMS 模块
cd ../dualflux-usb-oc-dkms && makepkg -si
```

服务启用与桌面托盘说明见 [docs/ARCH-INSTALL.md](docs/ARCH-INSTALL.md)。

</details>

<details>
<summary><b>NixOS（Flake 接入）</b></summary>

在 `flake.nix` 中添加输入（按需选用 `.packages.x86_64-linux.desktop`、`.inir-plugin`、`.daemon` 或 `.default`）：

```nix
inputs.dualflux = {
  url = "github:xy1092/dualflux";
  inputs.nixpkgs.follows = "nixpkgs";
};
```

完整 NixOS 与 Home Manager 模块配置见 [docs/NIXOS-INSTALL.md](docs/NIXOS-INSTALL.md)。

</details>

<details>
<summary><b>Ubuntu 24.04+ / Debian 13+ / Mint 22（原生 <code>.deb</code> 一行自动安装）</b></summary>

自动从 GitHub Releases 下载最新 `dualflux-ubuntu-debian-amd64.deb`、校验 SHA256、通过 `apt` 解析依赖安装并自动启动守护进程与托盘：

```bash
curl -fsSL https://raw.githubusercontent.com/xy1092/dualflux/main/packaging/debian/install.sh | bash
```

如需同时安装普通 DualSense 有线 **1000 Hz 超频 DKMS 内核模块**，附加 `--with-dkms`：

```bash
curl -fsSL https://raw.githubusercontent.com/xy1092/dualflux/main/packaging/debian/install.sh | bash -s -- --with-dkms
```

也可直接从 [GitHub Releases](https://github.com/xy1092/dualflux/releases) 下载 `.deb` 手动安装：`sudo apt install ./dualflux-ubuntu-debian-amd64.deb`（卸载：`sudo apt remove dualflux`）。完整说明见 [docs/DEBIAN-UBUNTU-INSTALL.md](docs/DEBIAN-UBUNTU-INSTALL.md)。

</details>

<details>
<summary><b>Fedora / openSUSE / 其他 Linux（预编译包或源码编译）</b></summary>

可直接在 [GitHub Releases](https://github.com/xy1092/dualflux/releases) 下载预编译的 `dualflux-x86_64.tar.gz`（含守护进程、CLI、GTK 4 主控浮窗与透明轮盘、托盘与 systemd/udev/WirePlumber 规则），或自行编译：

```bash
git clone https://github.com/xy1092/dualflux.git
cd dualflux
cargo build --release --bin dualfluxd --bin dualfluxctl --bin dualflux-overlay --bin dualflux-desktop --bin dualflux-flyout
```

各发行版依赖包列表、udev 权限规则与 1000 Hz 模块说明见 [docs/LINUX-GENERIC.md](docs/LINUX-GENERIC.md)。

</details>

---

## 架构概览

```text
DualSense / Edge ── USB / Bluetooth ──► dualfluxd ──► Direct / uinput / uhid + PipeWire 4ch
                                             │
                                   Unix socket · NDJSON v1
                                             │
        ┌────────────────┬───────────────────┼──────────────────┬──────────────────┐
  dualfluxctl   dualflux-desktop    iNiR QML 插件      Decky QAM 插件     dualflux-overlay
  (CLI / 脚本)    + dualflux-flyout   (NixOS / Niri)    (SteamOS 大屏)     (Gamescope / Wayland)
                  (通用 GTK 4 浮窗)
```

---

## 按系统文档

- **安装与使用**：[Arch Linux](docs/ARCH-INSTALL.md) · [Debian / Ubuntu](docs/DEBIAN-UBUNTU-INSTALL.md) · [SteamOS / Steam Deck](docs/STEAMOS-INSTALL.md) · [NixOS / iNiR](docs/NIXOS-INSTALL.md) · [其他 Linux (Fedora/openSUSE)](docs/LINUX-GENERIC.md)
- **技术与设计**：[系统架构 ARCHITECTURE.md](ARCHITECTURE.md) · [IPC 协议 PROTOCOL.md](docs/PROTOCOL.md) · [路线图 ROADMAP.md](docs/ROADMAP.md)

---

<a id="无需手柄试用"></a>
## 无需手柄试用（模拟模式）

```bash
# 终端 A：启动模拟手柄守护进程
cargo run --bin dualfluxd -- --mock --socket "$XDG_RUNTIME_DIR/dualflux-demo.sock"

# 终端 B：直接弹出 GTK 4 浮窗体验全部界面
cargo run --bin dualflux-flyout -- --socket "$XDG_RUNTIME_DIR/dualflux-demo.sock"
```

---

## 致谢、参考与许可

本项目在协议研究、系统集成与多端交互上参考或依托了以下优秀开源项目（均保持其原有开源许可）：

- **[AkiR1n/DualFusion](https://github.com/AkiR1n/DualFusion)**（MIT）：原始创意、多协议融合思路、蓝牙 `0x32`/`0x33`/`0x36`/`0xD4` 高清触觉音频笔记与轮盘交互参考。
- **[Linux `hid-playstation`](https://github.com/torvalds/linux/blob/master/drivers/hid/hid-playstation.c)**（GPL-2.0-or-later）：Sony DualSense / DualSense Edge 官方 HID 报告结构与 Linux 输入行为参考。
- **[PipeWire](https://gitlab.freedesktop.org/pipewire/pipewire)**（MIT）& **[Opus (`libopus`)](https://github.com/xiph/opus)**（BSD-3-Clause）：Linux 原生 4ch 音频路由图与蓝牙无线音频编解码。
- **[GTK 4](https://gitlab.gnome.org/GNOME/gtk)** & **[gtk4-layer-shell](https://github.com/wmww/gtk4-layer-shell)**：轻量桌面浮窗与 Wayland 无焦点叠加轮盘支持。
- **[snowarch/iNiR](https://github.com/snowarch/iNiR)** & **[Quickshell](https://git.outfoxxed.me/outfoxxed/quickshell)**：NixOS / Niri 原生悬浮胶囊与 QML 插件宿主。
- **[SteamDeckHomebrew/decky-loader](https://github.com/SteamDeckHomebrew/decky-loader)**（GPL-2.0 / LGPL-2.1）：SteamOS Gaming Mode QAM 插件宿主与前端组件库。
- **[GNU Unifont](https://unifoundry.com/unifont/)**：主控 16×16 LED 点阵中文模式字形参考。

本项目基于 [MIT License](LICENSE) 开源，完整第三方许可声明见 [THIRD-PARTY.txt](THIRD-PARTY.txt)。
