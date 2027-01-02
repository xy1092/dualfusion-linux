# DualFlux · Debian / Ubuntu 安装指南

适用于 **Ubuntu 24.04 LTS+**、**Debian 13 (Trixie)+**、**Linux Mint 22+**、**Pop!_OS 24.04+** 等基于 Debian/APT 的 `x86_64` 桌面发行版，支持 **Wayland 与 X11**（GNOME、KDE Plasma、Hyprland、Sway、Niri、XFCE 等）。

包含组件：
- **`dualfluxd` / `dualfluxctl`**：纯 Rust 硬实时核心守护进程（`<10 MiB` 内存）与命令行工具
- **`dualflux-desktop` + `dualflux-flyout`**：纯 Rust 系统托盘（待机 `~4.2 MiB`）+ 原生 GTK 4 Nothing OS 3.0 主控浮窗 + 760px 纯透明克制矿彩 5 扇区轮盘 HUD
- **`dualflux-overlay`**：独立无焦点游戏叠加层（Wayland / X11）
- **`dualflux-priv-helper`**：最小权限提权助手（支持虚拟模式下动态隐藏实体手柄防双输入与运行时切换 1000 Hz）
- **udev 权限规则 + WirePlumber 规则**：自动授权 DualSense / Edge / `uhid` / `uinput`，并防止插手柄抢占桌面默认扬声器/麦克风

---

## 1. 一行自动安装（推荐）

打开终端，以**普通桌面用户**运行（脚本会自动从 GitHub Releases 下载最新原生 `.deb` 包、校验 SHA256、调用 `apt` 解析运行时依赖，并自动启用用户级守护进程与系统托盘）：

```bash
curl -fsSL https://raw.githubusercontent.com/xy1092/dualflux/main/packaging/debian/install.sh | bash
```

### 可选参数

- **同时安装普通 DualSense 有线 1000 Hz 超频 DKMS 内核模块**（推荐有线玩家）：
  ```bash
  curl -fsSL https://raw.githubusercontent.com/xy1092/dualflux/main/packaging/debian/install.sh | bash -s -- --with-dkms
  ```
- **使用镜像前缀加速下载**：
  ```bash
  curl -fsSL https://raw.githubusercontent.com/xy1092/dualflux/main/packaging/debian/install.sh | bash -s -- --mirror https://gh-proxy.example/
  ```
- **安装指定版本**（例如 `v0.3.0`）：
  ```bash
  curl -fsSL https://raw.githubusercontent.com/xy1092/dualflux/main/packaging/debian/install.sh | bash -s -- --version v0.3.0
  ```
- **先演练不改系统（Dry-Run）**：
  ```bash
  curl -fsSL https://raw.githubusercontent.com/xy1092/dualflux/main/packaging/debian/install.sh | bash -s -- --dry-run
  ```

---

## 2. 手动下载 `.deb` 离线安装

1. 前往 [GitHub Releases](https://github.com/xy1092/dualflux/releases) 下载：
   - 主程序包：`dualflux-ubuntu-debian-amd64.deb`（及校验文件 `.sha256`）
   - （可选）1000 Hz 超频模块：`dualflux-usb-oc-dkms-all.deb`
2. 校验并通过 `apt` 安装（自动补全 `libgtk-4-1`、`libpipewire`、`libopus0`、`libgtk4-layer-shell0` 等依赖）：
   ```bash
   sha256sum -c dualflux-ubuntu-debian-amd64.deb.sha256
   sudo apt update
   sudo apt install ./dualflux-ubuntu-debian-amd64.deb
   # 可选：安装 1000 Hz 有线超频 DKMS 模块
   sudo apt install ./dualflux-usb-oc-dkms-all.deb
   ```
3. 启用用户级后台服务并刷新 WirePlumber 音频规则：
   ```bash
   systemctl --user daemon-reload
   systemctl --user enable --now dualfluxd.service dualflux-desktop.service
   systemctl --user try-restart wireplumber.service
   ```

---

## 3. 桌面环境与使用提示

- **系统托盘（GNOME 用户注意）**：Ubuntu 默认已内置 AppIndicator 托盘扩展；原生 Debian GNOME 用户如未看到顶栏托盘图标，请安装并启用 `gnome-shell-extension-appindicator`，或直接从应用菜单打开 **DualFlux**。
- **Wayland 贴边浮窗与游戏轮盘**：
  - 安装 `.deb` 时 `apt` 会自动推荐安装 `libgtk4-layer-shell0`。在 KDE Plasma / Hyprland / Sway / Niri 等支持 `wlr-layer-shell` 的合成器下，浮窗支持贴边停靠、长按手柄静音键可直接在游戏画面上方透明呼出 760px 轮盘。
  - 在原生 GNOME（Mutter）或 X11 下会自动平滑降级为标准无边框浮窗，全部调校功能均可正常使用。
- **验证 1000 Hz 回报率**：插上 USB 线后在终端运行：
  ```bash
  dualfluxctl bench
  ```
- **无需手柄直接体验界面（模拟模式）**：
  ```bash
  dualfluxd --mock --socket "$XDG_RUNTIME_DIR/dualflux-demo.sock" &
  dualflux-flyout --socket "$XDG_RUNTIME_DIR/dualflux-demo.sock"
  ```

---

## 4. 升级与彻底卸载

- **升级到最新版**：直接重新运行第 1 节的一行安装命令即可平滑覆盖升级。
- **一行卸载**：
  ```bash
  curl -fsSL https://raw.githubusercontent.com/xy1092/dualflux/main/packaging/debian/install.sh | bash -s -- --uninstall
  ```
  或手动执行：
  ```bash
  systemctl --user disable --now dualflux-desktop.service dualflux-overlay.service dualfluxd.service
  sudo apt remove dualflux dualflux-usb-oc-dkms
  ```
