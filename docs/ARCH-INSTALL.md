# DualFusion · Arch Linux / CachyOS / EndeavourOS 安装指南

适用于 **Arch Linux、CachyOS、EndeavourOS、Manjaro** 及其他 Arch 系发行版，兼容 **KDE Plasma、GNOME、Hyprland、Sway、Niri、XFCE**（Wayland & X11）。

桌面端采用**纯 Rust 系统托盘 (`dualfusion-desktop`，待机约 `4.2 MiB` 内存) + 原生 GTK 4 / Cairo 状态浮窗 (`dualfusion-flyout`)**，点击托盘按需弹出、关闭即回收进程。

---

## 1. 下载源码与构建安装

仓库内的 `packaging/arch/` 提供了两份标准 `PKGBUILD`：

- `packaging/arch/dualfusion`：主程序套件（守护进程 `dualfusiond`、CLI `dualfusionctl`、游戏轮盘 `dualfusion-overlay`、托盘与 GTK 4 浮窗 `dualfusion-desktop` / `dualfusion-flyout`、特权助手 `dualfusion-priv-helper`、udev 规则、WirePlumber 防抢占声卡规则、systemd 服务与 Decky 插件）。
- `packaging/arch/dualfusion-usb-oc-dkms`：可选 **1000 Hz USB 超频 DKMS 内核模块**（普通 DualSense 有线 1000 Hz 推荐安装；系统升级内核后 DKMS 自动重编）。

```bash
# 下载源码
git clone https://github.com/xy1092/dualfusion-linux.git
cd dualfusion-linux

# 1. 构建并安装主包（自动拉取 gtk4、gtk4-layer-shell、libpipewire、opus 等依赖）
cd packaging/arch/dualfusion
makepkg -si

# 2. （推荐）安装 1000 Hz USB 超频 DKMS 模块
# 需要已安装当前内核对应的 headers（如 linux-headers / linux-zen-headers / linux-cachyos-headers）
cd ../dualfusion-usb-oc-dkms
makepkg -si
```

> 若仅需从本地当前提交构建（不拉取远程 tag 压缩包），可直接使用源码根目录编译，参见 [通用 Linux 构建指南](LINUX-GENERIC.md)。

---

## 2. 启用服务与权限

安装完成后启用特权隔离套接字与用户服务：

```bash
# 系统级提权套接字（用于动态隐藏实体手柄 ACL 与运行时 1000 Hz 切换）
sudo systemctl enable --now dualfusion-priv.socket

# 用户级守护进程、托盘浮窗与游戏内轮盘
systemctl --user enable --now dualfusiond.service dualfusion-desktop.service dualfusion-overlay.service

# 重新加载 WirePlumber，防止插入 DualSense 时自动抢占系统默认音频输出
systemctl --user try-restart wireplumber.service
```

完成后**重新插拔 USB 或重连蓝牙**即可使用：

```bash
dualfusionctl status
```

---

## 3. 桌面环境适配说明

| 桌面环境 | 系统托盘 | 浮窗定位 |
| --- | --- | --- |
| **KDE Plasma 6 / 5** | 原生 SNI 托盘开箱即用 | 自动锚定托盘位置或右下角 |
| **Hyprland / Sway / Niri** | Waybar / Ironbar / iNiR 托盘 | `gtk4-layer-shell` 无边框贴边浮窗，可在「软件设置」自选 7 个停靠方位 |
| **GNOME** | 需安装 `AppIndicator and KStatusNotifierItem Support` 扩展 | 点击托盘呼出；顶部栏可拖动 |
| **XFCE / X11** | 原生系统托盘 | 无边框悬浮窗口，顶部栏可拖动 |

- **左键托盘图标**：弹出 / 收起 `396×524` 主控浮窗（支持双圆点击/滚轮切模式、实时摇杆与扳机阻力曲线、硬件图示检测、隐藏实体手柄）。
- **右键托盘图标**：快捷切换输出模式、扳机预设、A2H 桌面触觉、1000 Hz 超频与脉冲自检。
- **Steam 大屏模式 + Decky Loader**：如需在 Steam Big Picture 中使用 QAM 侧边栏，可将已安装的 Decky 插件软链过去：
  ```bash
  mkdir -p ~/homebrew/plugins
  ln -sfn /usr/share/dualfusion/decky ~/homebrew/plugins/DualFusion
  ```

---

## 4. 卸载

```bash
systemctl --user disable --now dualfusion-desktop.service dualfusion-overlay.service dualfusiond.service
sudo systemctl disable --now dualfusion-priv.socket
sudo pacman -Rns dualfusion dualfusion-usb-oc-dkms
```
