# DualFusion Linux

**用一只 DualSense 或 DualSense Edge，在 Linux 游戏、桌面和 Steam Deck 之间切换。**

**Use a DualSense or DualSense Edge across Linux games, the desktop and Steam Deck.**

[中文](#zh) · [English](#en) · [Quickstart](#quickstart) · [NixOS](docs/NIXOS-INSTALL.md) · [SteamOS](docs/STEAMOS-INSTALL.md) · [MIT](LICENSE)

<a id="zh"></a>
## 中文

原生支持手柄的游戏可以直接读实体设备；只认 Xbox 的游戏可以切到虚拟 Xbox 360；回到桌面则能用触控板当鼠标。USB 和蓝牙分别记住输出模式，不需要安装树外内核驱动。

- **五种输出**：直连、Xbox 360、DualShock 4、键鼠、虚拟 DualSense。按游戏保存配置，调整按键映射、摇杆曲线、陀螺仪、Flick Stick 和触控板手势。
- **触觉与诊断**：调节震动、音频转触觉和自适应扳机，查看电量、实际轮询率、包间隔分位数及蓝牙计数。包间隔不是端到端输入延迟。
- **NixOS + Niri + iNiR**：Quickshell 双圆面板显示输入设备和输出协议。长按静音键打开无焦点轮盘，右摇杆选择，松开确认。见 [NixOS 与 Home Manager 指南](docs/NIXOS-INSTALL.md)。
- **SteamOS**：Decky 快速访问菜单负责设置和测试；独立轮盘面向 Gaming Mode 的 Gamescope 和桌面的 Wayland。用户目录安装，只有持久 udev 规则需要管理员权限。见 [SteamOS 安装指南](docs/STEAMOS-INSTALL.md)。

**开发状态**：守护进程、CLI、iNiR 和 Decky 已用模拟手柄验证。PipeWire 四声道触觉、蓝牙扬声器与麦克风、独立 Overlay 和 NixOS 模块的可用性取决于所选版本。请先核对[路线图](docs/ROADMAP.md)与下方验证记录；模拟测试不代表真机兼容性。

<a id="en"></a>
## English

Use **Direct** when a game understands your controller, **Xbox 360** for XInput titles, or **Keyboard & Mouse** for the desktop. Virtual **DualShock 4** and **DualSense** complete the five modes. Profiles remember USB and Bluetooth choices separately.

- **Input:** remapping, stick curves, gyro and Flick Stick, touch gestures and inertial scrolling. Linux handles virtual devices through `uinput` and `uhid`; no out-of-tree kernel driver is required.
- **Feedback:** tune rumble, adaptive triggers and audio-to-haptics. Inspect battery, polling rate, Bluetooth counters and report intervals. These intervals do not measure end-to-end input lag.
- **[NixOS + Niri + iNiR](docs/NIXOS-INSTALL.md):** the Quickshell panel pairs an input orb with an output selector. Hold Mute for the non-focusable wheel, point the right stick and release to confirm.
- **[SteamOS](docs/STEAMOS-INSTALL.md):** configure profiles and run diagnostics from Decky's Quick Access Menu. The separate overlay targets Gamescope in Gaming Mode and Wayland on the desktop. Installation keeps the OS image read-only.

**Status:** the daemon, CLI and both plugins have been exercised with a mock controller. Check the selected revision for PipeWire four-channel haptics, Bluetooth speaker/mic support, the standalone overlay and NixOS modules. Mock tests do not establish hardware or game compatibility.

## 架构 · Architecture

```text
DualSense / Edge ── USB / Bluetooth ──► dualfusiond ──► Direct / uinput / uhid
                                             │
                                   Unix socket · NDJSON v1
                                             │
                         ┌───────────┬───────┴────────┬────────────┐
                   dualfusionctl   iNiR QML       Decky QAM     Overlay
```

配置选择、输入映射和轮盘状态由守护进程管理。前端共享 `$XDG_RUNTIME_DIR/dualfusion.sock`，可以单独使用，不必同时运行。

The Rust daemon owns profiles, input mapping and wheel state. Clients share one per-user socket. The CLI works without a graphical frontend; use one wheel renderer per session.

<a id="quickstart"></a>
## 快速试用 · Quickstart

**无需手柄 · No controller required.** 在仓库根目录构建，随后用两个终端运行。Use the Nix dev shell for the build. The private demo socket keeps this session separate from your regular daemon.

```bash
nix develop -c cargo build --bin dualfusiond --bin dualfusionctl
```

**终端 A · Terminal A** — 保持运行，结束时按 Ctrl+C。Leave running; stop with Ctrl+C.

```bash
target/debug/dualfusiond --mock --socket "$XDG_RUNTIME_DIR/dualfusion-demo.sock"
```

**终端 B · Terminal B** — 同一用户、同一仓库。Same user and checkout.

```bash
demo() { target/debug/dualfusionctl --socket "$XDG_RUNTIME_DIR/dualfusion-demo.sock" "$@"; }
demo status
demo mode xbox360 usb
demo mock transport bluetooth
demo mode virtual-ds5 bluetooth
demo mock radial open
demo mock radial close
demo status
```

CLI 用 `virtual-ds5`，IPC 用 `virtual_ds5`。若要让插件连接模拟手柄，先停止常规实例，再不带 `--socket` 启动 `dualfusiond --mock`。

The CLI spells the mode `virtual-ds5`; the wire name is `virtual_ds5`. To test a plugin, stop the regular instance and run `dualfusiond --mock` on the default socket instead.

**已安装并连接实体手柄 · Installed daemon with hardware** — 以下命令会更改当前配置。These commands change the active profile.

```bash
dualfusionctl status
dualfusionctl mode xbox360
dualfusionctl rumble 70
dualfusionctl profile save-fg "My Game"
```

需要恢复直连时运行 `dualfusionctl mode direct`。Run this command to give the game direct access to the controller again.

## 测试与参考 · Tests & references

```bash
nix develop -c cargo test --workspace
python3 -m unittest discover -s ui/steamos-decky/tests -v
python3 ui/inir-plugin/check-ipc.py --mock target/debug/dualfusiond
```

最后一项需要 Quickshell 和上面构建的守护进程。The last check requires Quickshell and the debug daemon built above.

- [架构 / Architecture](ARCHITECTURE.md) · [协议 / Protocol](docs/PROTOCOL.md) · [路线图 / Roadmap](docs/ROADMAP.md)
- [Daemon & CLI](docs/tasks/T03-report.md) · [iNiR](docs/tasks/T05-report.md) · [Decky](docs/tasks/T07-report.md) · [SteamOS packaging](docs/tasks/T09-report.md)

感谢 [AkiR1n/DualFusion](https://github.com/AkiR1n/DualFusion) 的原始工作。Thanks to the upstream project for the design and protocol references. Original Linux code is [MIT licensed](LICENSE); see [third-party notices](THIRD-PARTY.txt).
