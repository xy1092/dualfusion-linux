# DualFlux · 通用 Linux 发行版安装指南（Ubuntu / Fedora / Debian / openSUSE）

适用于非 Arch / NixOS / SteamOS 的主流 x86_64 Linux 桌面发行版，支持 **Wayland 与 X11**（KDE Plasma、GNOME、Hyprland、Sway、Niri、XFCE 等）。

---

## 0. Ubuntu 24.04+ / Debian 13+ / Linux Mint 22 / Pop!_OS 一键安装（推荐）

> 完整的 Debian / Ubuntu 专属安装、DKMS 1000 Hz、桌面托盘与卸载文档请参阅：**[docs/DEBIAN-UBUNTU-INSTALL.md](DEBIAN-UBUNTU-INSTALL.md)**。

本项目在 [GitHub Releases](https://github.com/xy1092/dualflux/releases) 提供原生 `.deb` 安装包（自动解析 `libgtk-4-1` / `libpipewire` / `libopus0` 等运行依赖，并自动配置 `udev` 规则、WirePlumber 防抢占声卡规则、最小权限提权助手与 systemd 服务）：

### 一行自动安装

```bash
curl -fsSL https://raw.githubusercontent.com/xy1092/dualflux/main/packaging/debian/install.sh | bash
```

- 同时安装普通 DualSense 有线 **1000 Hz 超频 DKMS 内核模块**：
  ```bash
  curl -fsSL https://raw.githubusercontent.com/xy1092/dualflux/main/packaging/debian/install.sh | bash -s -- --with-dkms
  ```
- 如需国内加速镜像：`... | bash -s -- --mirror https://gh-proxy.example/`
- 离线安装：从 Releases 下载 `dualflux-ubuntu-debian-amd64.deb`（及可选 `dualflux-usb-oc-dkms-all.deb`），然后运行：
  ```bash
  sudo apt update
  sudo apt install ./dualflux-ubuntu-debian-amd64.deb
  systemctl --user daemon-reload
  systemctl --user enable --now dualfluxd.service dualflux-desktop.service
  systemctl --user try-restart wireplumber.service
  ```
- 干净卸载：
  ```bash
  systemctl --user disable --now dualflux-desktop.service dualfluxd.service
  sudo apt remove dualflux dualflux-usb-oc-dkms
  ```

---

## 1. 其他发行版：下载源码或预编译发行包

- **GitHub Releases**：前往 [Releases 页面](https://github.com/xy1092/dualflux/releases) 下载最新源码包或预构建压缩包。
- **Git 克隆**：
  ```bash
  git clone https://github.com/xy1092/dualflux.git
  cd dualflux
  ```

---

## 2. 安装编译依赖

### Ubuntu 24.04+ / Debian 13+ / Pop!_OS

```bash
sudo apt-get update
sudo apt-get install -y \
  build-essential pkg-config clang curl git \
  libopus-dev libpipewire-0.3-dev libspa-0.2-dev libudev-dev \
  libgtk-4-dev libgtk4-layer-shell-dev
```

> 若系统仓库尚未提供 `libgtk4-layer-shell-dev`，可不装该包：`dualflux-flyout` 会在编译期自动回退为标准 GTK 4 窗口模式（仍支持全部功能与拖动定位）。

### Fedora 40+

```bash
sudo dnf install -y \
  gcc clang pkg-config git \
  opus-devel pipewire-devel systemd-devel \
  gtk4-devel gtk4-layer-shell-devel
```

### openSUSE Tumbleweed

```bash
sudo zypper install -y \
  gcc clang pkgconf git \
  libopus-devel pipewire-devel systemd-devel \
  gtk4-devel gtk4-layer-shell-devel
```

如未安装 Rust 工具链，请通过 [rustup](https://rustup.rs/) 安装最新 stable 版本。

---

## 3. 编译与安装

```bash
# 编译核心守护进程、CLI、游戏轮盘、纯 Rust 托盘与 GTK 4 浮窗
cargo build --release \
  --bin dualfluxd \
  --bin dualfluxctl \
  --bin dualflux-overlay \
  --bin dualflux-desktop \
  --bin dualflux-flyout

# 编译最小权限 ACL / 超频提权助手
cc -O2 -Wall -Wextra -Werror packaging/helper/dualflux-priv-helper.c \
  -o target/release/dualflux-priv-helper

# 安装到当前用户目录
install -Dm755 target/release/dualfluxd ~/.local/bin/dualfluxd
install -Dm755 target/release/dualfluxctl ~/.local/bin/dualfluxctl
install -Dm755 target/release/dualflux-overlay ~/.local/bin/dualflux-overlay
install -Dm755 target/release/dualflux-desktop ~/.local/bin/dualflux-desktop
install -Dm755 target/release/dualflux-flyout ~/.local/bin/dualflux-flyout

# 安装桌面图标与启动器
install -Dm644 packaging/desktop/dualflux-desktop.desktop ~/.local/share/applications/dualflux-desktop.desktop
install -Dm644 packaging/desktop/dualflux.svg ~/.local/share/icons/hicolor/scalable/apps/dualflux.svg
```

---

## 4. 配置设备权限、声卡防抢占与开机自启

```bash
# 1. udev 规则（授予本地会话用户访问 uhid / uinput / DualSense hidraw 的权限）
sudo install -Dm644 packaging/steamos/70-dualflux.rules /etc/udev/rules.d/70-dualflux.rules
sudo udevadm control --reload-rules && sudo udevadm trigger

# 2. WirePlumber 规则（防止插入 DualSense 自动切走系统默认音频输出）
install -Dm644 packaging/steamos/wireplumber/51-dualflux-dualsense-audio.conf \
  ~/.config/wireplumber/wireplumber.conf.d/51-dualflux-dualsense-audio.conf
systemctl --user try-restart wireplumber.service

# 3. （可选）特权助手，用于虚拟模式下动态隐藏实体手柄与切换 1000 Hz
sudo install -Dm755 target/release/dualflux-priv-helper /var/lib/dualflux/bin/dualflux-priv-helper
sudo install -Dm644 packaging/steamos/systemd-system/dualflux-priv.socket /etc/systemd/system/dualflux-priv.socket
sudo install -Dm644 packaging/steamos/systemd-system/dualflux-priv@.service /etc/systemd/system/dualflux-priv@.service
sudo systemctl daemon-reload
sudo systemctl enable --now dualflux-priv.socket

# 4. 用户级服务（守护进程 + 系统托盘 + 静音键轮盘）
install -Dm644 packaging/steamos/systemd/dualfluxd.service ~/.config/systemd/user/dualfluxd.service
install -Dm644 packaging/steamos/systemd/dualflux-overlay.service ~/.config/systemd/user/dualflux-overlay.service
install -Dm644 packaging/desktop/dualflux-desktop.service ~/.config/systemd/user/dualflux-desktop.service
systemctl --user daemon-reload
systemctl --user enable --now dualfluxd.service dualflux-desktop.service dualflux-overlay.service
```

---

## 5. 可选：普通 DualSense 有线 1000 Hz 超频

普通 DualSense（`054c:0ce6`）的 USB 描述符写死了 `bInterval = 6`（250 Hz），在 Linux xHCI 控制器下需加载本项目附带的轻量内核模块 `dualflux_usb_oc`（源码位于 `packaging/kmod/dualflux-usb-oc/`）：

```bash
cd packaging/kmod/dualflux-usb-oc
make
sudo insmod dualflux_usb_oc.ko
```

使用 `dualfluxctl bench` 可实时验证实测回报率（约 `1000 µs` / `~1000 Hz`）。DualSense Edge 与部分主控可仅通过内核参数 `usbhid.jspoll=1` 生效。

---

## 6. 无需手柄的模拟试用

```bash
# 终端 A：启动模拟手柄守护进程
dualfluxd --mock --socket "$XDG_RUNTIME_DIR/dualflux-demo.sock"

# 终端 B：弹出 GTK 4 主控浮窗体验全部界面
dualflux-flyout --socket "$XDG_RUNTIME_DIR/dualflux-demo.sock"
```
