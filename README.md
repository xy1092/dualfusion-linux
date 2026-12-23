# DualFusion Linux

**面向 Linux（NixOS + SteamOS）的 DualSense / DualSense Edge 多协议融合助手**  
零第三方内核驱动（`uhid` / `uinput`）· PipeWire 原生四声道蓝牙高清触觉与 Opus 无线音麦 · 实时音频转触觉 DSP · iNiR 烤漆双圆与无焦点轮盘 · SteamOS Decky + Gamescope 覆盖层

**DualSense & DualSense Edge multi-protocol companion for Linux (NixOS & SteamOS)**  
Driverless `uhid` / `uinput` · Native PipeWire 4ch BT haptics & Opus audio/mic · Real-time Audio-to-Haptics DSP · iNiR dual-orb & non-focusable radial wheel · SteamOS Decky + Gamescope overlay

[中文](#zh) · [English](#en) · [SteamOS 安装](#steamos-install) · [NixOS 安装](#nixos-install) · [快速试用](#quickstart) · [MIT](LICENSE)

---

<a id="zh"></a>
## 中文简介

原生支持手柄的游戏可以直接读实体设备；只认 Xbox 的游戏一键切到虚拟 Xbox；回到桌面则能用触控板当笔记本级鼠标。USB 与蓝牙各自记忆输出模式，**零树外内核驱动**，核心守护进程与交互前端彻底分层解耦。

- **五种输出模式**：原生直连（`direct`）、Xbox（`xbox360`）、DualShock 4（`ds4`）、桌面键鼠（`keyboard`）、虚拟 DualSense / 蓝牙全功能（`virtual_ds5`）。
- **Xbox 冲击扳机**：默认模拟 Xbox Series X|S（`045e:0b13`）。支持四马达的游戏可独立驱动 L2、R2 和左右握把。`dualfusionctl xbox-impulse on --strength 70` 调节扳机强度；旧游戏只认 Xbox 360 时用 `dualfusionctl xbox-impulse off` 切回 `045e:028e`。
- **硬实时零分配核心 (`dualfusiond`)**：Rust 单守护进程（实测常驻 `<10 MB` 内存，热路径 0 堆分配），支持按键组合/长按/连发层、摇杆死区与曲线、Rapid Trigger、陀螺仪 + **Flick Stick**、触控板惯性/45ms 防抖/环绕转盘滚轮、微秒级包间隔直方图，以及 **Niri `event-stream` / Steam `AppId` 零轮询自动切配置**。
- **PipeWire 原生蓝牙高清触觉与音频**：纯用户态创建 `DualSense Wireless (4ch Haptics + Audio)` 四声道虚拟声卡与无线麦，通过 `10.667ms` `timerfd` + `libopus` CELT-only 驱动 `0x32`/`0x33` 音圈触觉、`0x36` 无线扬声器/耳机与 `0xD4` 无线麦；内置全局 **Audio-to-Haptics 实时 DSP**，让不支持触觉的老游戏也能享受声学振感。
- **NixOS + Niri + iNiR**：原生 Quickshell/QML 插件（烤漆双圆主控、光圈动效、弧形 5 档轨、`WlrLayer.Overlay` 真无焦点 5 扇区轮盘）+ 按需拆包的 Flake（`packages.daemon` 纯底层零图形依赖）+ 最小权限 `dualfusion-acl-helper`。
- **SteamOS（Steam Deck / SteamOS 3.x / Bazzite）**：Decky Loader 快速访问菜单（QAM）+ 独立 `dualfusion-overlay`（Gaming Mode 走 `GAMESCOPE_EXTERNAL_OVERLAY`，Desktop Mode 走 Wayland `wlr-layer-shell`）。**不改只读根分区 `/usr`，OTA 更新后保留。**

<a id="en"></a>
## English Overview

Use **Direct** for native DualSense titles, **Xbox** for XInput games (Series X|S with Impulse Triggers by default, Xbox 360 fallback), **DualShock 4** for legacy PlayStation prompts, **Keyboard & Mouse** for the couch/desktop, or **Virtual DualSense** for wired remapping with `0x02` trigger passthrough and driverless Bluetooth 4ch HD haptics (`0x32`/`0x33`) + Opus speaker/mic (`0x36`/`0xD4`) bridged natively to **PipeWire**.

- **Strict Core / UI Split**: A headless zero-GC Rust daemon (`dualfusiond`) owns HID, `uhid`/`uinput`, `EVIOCGRAB`/ACL isolation, PipeWire 4ch audio/haptics, Audio-to-Haptics DSP, and Niri/Steam foreground monitors over `$XDG_RUNTIME_DIR/dualfusion.sock` (NDJSON `v1`).
- **Two Flagship Frontends**: Native **iNiR (Quickshell/QML)** plugin for NixOS + Niri, plus **Decky Loader** QAM plugin & standalone **`dualfusion-overlay`** (`GAMESCOPE_EXTERNAL_OVERLAY` in SteamOS Gaming Mode, `wlr-layer-shell` on Wayland desktops).

---

## 架构 · Architecture

```text
DualSense / Edge ── USB / Bluetooth ──► dualfusiond ──► Direct / uinput / uhid + PipeWire 4ch
                                             │
                                   Unix socket · NDJSON v1
                                             │
                         ┌───────────┬───────┴────────┬────────────┐
                   dualfusionctl   iNiR QML       Decky QAM     dualfusion-overlay
                   (CLI / Headless) (NixOS/Niri)  (SteamOS QAM) (Gamescope / Wayland)
```

---

<a id="steamos-install"></a>
## SteamOS 安装 · Installing on SteamOS

> 完整细节、权限模型与故障排查见 **[docs/STEAMOS-INSTALL.md](docs/STEAMOS-INSTALL.md)**。  
> 不写入 `/usr`、不解锁只读根分区、不装内核模块；仅安装持久 udev 规则 `/etc/udev/rules.d/70-dualfusion.rules` 时请求一次提权。**请以普通桌面用户（如 `deck`）运行，勿用 `sudo` 执行整份脚本。**

### 方式一：一行命令自动安装（最简单，推荐）

在 Steam Deck 切换到 **Desktop Mode**，打开 Konsole 终端粘贴运行（自动下载最新 GitHub Release、校验 SHA256、安装二进制 + systemd 用户服务 + Decky 插件 + 持久 udev 规则并启动）：

```bash
curl -fsSL https://raw.githubusercontent.com/xy1092/dualfusion-linux/main/packaging/steamos/bootstrap.sh | bash
```

> 常用参数（在 `bash` 后加 `-s --` 传入）：
> - 指定版本：`... | bash -s -- --version v0.1.0`
> - 国内镜像加速：`... | bash -s -- --mirror https://你的镜像前缀/`
> - 仅预览不写入：`... | bash -s -- --dry-run`
> - 暂不用 sudo：`... | bash -s -- --no-sudo`
>
> 卸载也是一条命令：`~/.local/share/dualfusion-steamos/scripts/uninstall-steamos.sh`

### 方式二：手动下载发行包离线安装（Desktop Mode）

1. 在 Steam Deck 切换到 **Desktop Mode**，打开终端进入发行包所在目录并校验解压：
   ```bash
   tar -xzf dualfusion-steamos-x86_64.tar.gz
   cd dualfusion-steamos-x86_64
   sha256sum --check SHA256SUMS
   ```
2. 预览并安装（自动将程序装至 `~/.local/bin/`、用户服务装至 `~/.config/systemd/user/`、检测到 Decky 时自动安装插件至 `~/homebrew/plugins/DualFusion/`）：
   ```bash
   ./install-steamos.sh --dry-run
   ./install-steamos.sh
   ```
   > 常用选项：`--with-decky` / `--without-decky` 控制 Decky 插件；`--no-sudo` 跳过自动写 udev 并打印手动命令；`--no-systemd` 仅打印服务启用命令。
3. 验证服务并切回 Gaming Mode：
   ```bash
   systemctl --user status dualfusiond.service dualfusion-overlay.service
   ~/.local/bin/dualfusionctl status
   ```
   重新插拔/重连 DualSense 并重启 Steam（或重载 Decky）。在 **Gaming Mode** 按 `…`（QAM）打开 **Decky → DualFusion**，游戏中**长按手柄静音键**即可通过 `GAMESCOPE_EXTERNAL_OVERLAY` 呼出无焦点 5 扇区轮盘。

### 方式三：从源码打包 SteamOS 发行包

在兼容目标 SteamOS ABI 的 x86_64 Linux 环境（非 Nix store 动态链接器）构建二进制与 Decky 前端后打包：

```bash
cargo build --release --bin dualfusiond --bin dualfusionctl --bin dualfusion-overlay
npm --prefix ui/steamos-decky ci --ignore-scripts
npm --prefix ui/steamos-decky run build
packaging/steamos/build-release-tarball.sh
# 产物：packaging/steamos/dist/dualfusion-steamos-x86_64.tar.gz
```

### 卸载（SteamOS）

```bash
./uninstall-steamos.sh --dry-run
./uninstall-steamos.sh
```

---

<a id="nixos-install"></a>
## NixOS 安装 · Installing on NixOS

> 完整说明与纯底层无图形部署见 **[docs/NIXOS-INSTALL.md](docs/NIXOS-INSTALL.md)**。  
> Flake 按方案 A 暴露 6 个独立输出：`packages.daemon`（**零 Wayland/X11/Qt/Node 闭包**）、`packages.overlay`、`packages.inir-plugin`、`packages.steamos-decky`、`packages.dualfusion` 与 `packages.default`。

在你的 `/etc/nixos/flake.nix` 中加入输入并启用系统与 Home Manager 模块：

```nix
{
  inputs.dualfusion-linux = {
    url = "github:xy1092/dualfusion-linux";
    inputs.nixpkgs.follows = "nixpkgs";
  };

  outputs = { nixpkgs, home-manager, dualfusion-linux, ... }: {
    nixosConfigurations.nixos = nixpkgs.lib.nixosSystem {
      system = "x86_64-linux";
      modules = [
        dualfusion-linux.nixosModules.default
        {
          services.dualfusion = {
            enable = true;
            package = dualfusion-linux.packages.x86_64-linux.default; # 纯底层可换 .daemon
            users = [ "xy" ];
            enableUsb1000Hz = true;
            enableHidHideAcl = true;
            enableRtkit = true;
          };
        }
        home-manager.nixosModules.home-manager
        {
          home-manager.users.xy = {
            imports = [ dualfusion-linux.homeManagerModules.default ];
            programs.dualfusion = {
              enable = true;
              package = dualfusion-linux.packages.x86_64-linux.default;
              enableInirPlugin = true;  # 链接至 ~/.config/quickshell/inir/modules/dualfusion
              enableOverlay = false;    # 非 iNiR 桌面可设为 true 启用独立轮盘
            };
          };
        }
      ];
    };
  };
}
```

若使用 Niri + iNiR，可在 `keybindings.kdl` 中绑定快捷呼出面板：
```kdl
Mod+D hotkey-overlay-title="DualFusion 手柄融合主控" { spawn "inir" "dualfusion" "toggle"; }
```
执行 `nixos-rebuild switch`（或 `nh os switch`）后重启/重登一次以应用 `dualfusion` 用户组与 `usbhid.jspoll=1`。

---

<a id="quickstart"></a>
## 快速试用（无需手柄）· Quickstart (No Controller Required)

```bash
nix develop -c cargo build --bin dualfusiond --bin dualfusionctl --bin dualfusion-overlay
```

**终端 A**：启动模拟手柄守护进程
```bash
target/debug/dualfusiond --mock --socket "$XDG_RUNTIME_DIR/dualfusion-demo.sock"
```

**终端 B**：测试多协议切换、轮盘与离屏渲染快照
```bash
demo() { target/debug/dualfusionctl --socket "$XDG_RUNTIME_DIR/dualfusion-demo.sock" "$@"; }
demo status
demo mode xbox360 usb
demo mock transport bluetooth
demo mode virtual-ds5 bluetooth
demo mock radial open
demo mock radial close
target/debug/dualfusion-overlay --snapshot /tmp/dualfusion-radial.png --demo-sector xbox360
```

---

## 验证与文档 · Verification & Docs

```bash
nix flake check
nix develop -c cargo test --workspace
python3 -m unittest discover -s ui/steamos-decky/tests -v
npm --prefix ui/steamos-decky run typecheck && npm --prefix ui/steamos-decky run build && npm --prefix ui/steamos-decky test
ui/inir-plugin/check-qml.sh
packaging/steamos/test-sandbox.sh
```

- **设计文档**：[架构 ARCHITECTURE.md](ARCHITECTURE.md) · [协议 PROTOCOL.md](docs/PROTOCOL.md) · [路线图 ROADMAP.md](docs/ROADMAP.md)
- **安装指南**：[NixOS 指南](docs/NIXOS-INSTALL.md) · [SteamOS 指南](docs/STEAMOS-INSTALL.md)
- **阶段验收报告**：[T01](docs/tasks/T01-report.md) · [T02](docs/tasks/T02-report.md) · [T03](docs/tasks/T03-report.md) · [T04](docs/tasks/T04-report.md) · [T05](docs/tasks/T05-report.md) · [T06](docs/tasks/T06-report.md) · [T07](docs/tasks/T07-report.md) · [T08](docs/tasks/T08-report.md) · [T09](docs/tasks/T09-report.md)

感谢 [AkiR1n/DualFusion](https://github.com/AkiR1n/DualFusion) 的原始创意与协议参考。本项目基于 [MIT License](LICENSE) 开源；第三方许可说明见 [THIRD-PARTY.txt](THIRD-PARTY.txt)。
