# DualFlux · Arch Linux / CachyOS / EndeavourOS 打包指南

本目录提供两份标准 Arch `PKGBUILD`（可直接用于本地 `makepkg -si` 或提交至 AUR）：

1. **`dualflux/`**：安装守护进程 `dualfluxd`、命令行 `dualfluxctl`、游戏内轮盘 `dualflux-overlay`、纯 Rust 系统托盘 `dualflux-desktop`、原生 GTK 4 浮窗 `dualflux-flyout`、提权隔离助手 `dualflux-priv-helper`、udev 权限规则、WirePlumber 防手柄抢占声卡规则、systemd 单元、桌面启动器与图标。
2. **`dualflux-usb-oc-dkms/`**：安装 `dualflux_usb_oc` 的 **DKMS 内核模块**（开机自动加载并默认开启 1000 Hz，后续 Arch 每次 `pacman -Syu` 升级内核会自动重编）。

> 完整图文与桌面环境适配说明见 [docs/ARCH-INSTALL.md](../../docs/ARCH-INSTALL.md)。

## 本地构建与安装

```bash
# 1. 安装 DualFlux 主包与桌面端
cd packaging/arch/dualflux
makepkg -si

# 2. （推荐，普通 DualSense 有线 1000 Hz 必备）安装 DKMS 超频模块
cd ../dualflux-usb-oc-dkms
makepkg -si
```

## 启用服务

```bash
sudo systemctl enable --now dualflux-priv.socket
systemctl --user enable --now dualfluxd.service dualflux-overlay.service dualflux-desktop.service
systemctl --user try-restart wireplumber.service
```

- 桌面托盘默认以 `--minimized` 静默驻留在系统托盘（兼容 KDE Plasma、GNOME AppIndicator、Waybar/Hyprland/Sway/Niri、XFCE）。
- 左键托盘图标显示/隐藏主控台，右键一键切换输出模式、扳机预设、A2H、1000 Hz 超频与脉冲自检。
- 若同时使用 Steam 大屏 + Decky Loader，可将 `/usr/share/dualflux/decky` 链接到 `~/homebrew/plugins/DualFlux`。
