# DualFusion · SteamOS / Steam Deck / Bazzite 安装与卸载

适用于 x86_64 Steam Deck / SteamOS 3.x / Bazzite。安装器不写入 `/usr`，不关闭只读保护，不编辑引导配置，OTA 更新后保留用户数据与规则。**请以普通桌面用户（如 `deck`）运行脚本，不要用 `sudo` 运行整份脚本。**

## SteamOS 版本精简说明（删减了什么，以及为什么）

与面向通用桌面 Linux（Arch / NixOS / Ubuntu 等）的完整桌面端不同，**SteamOS（Decky 插件）版本做了刻意精简**，专注于补齐 **Steam Input 自身做不到的 DualSense 底层硬件能力**，避免与 SteamOS 生态重叠或冲突：

| 删减 / 精简项目 | 原因说明 |
| --- | --- |
| **隐藏 `Xbox 360`、`DualShock 4`、`桌面键鼠` 模式**<br>（QAM 仅保留 `原生直连` 与 `虚拟 DS5`） | SteamOS Gaming Mode 下游戏统一经由 **Steam Input** 管理，Steam 本身已内置完整的 Xbox / DS4 协议转换与键鼠布局；再叠加一层虚拟手柄极易导致双输入或键位冲突。保留「原生直连」+「虚拟 DS5（用于蓝牙 4ch 高清触觉、扳机覆写与 Edge 扩展）」最稳定。<br><sub>注：底层 `dualfusiond` 仍保留全部 5 种模式，Desktop Mode 如确有需要可用 `dualfusionctl mode` 切换。</sub> |
| **移除按键重映射、摇杆曲线 / 死区、陀螺仪 / Flick Stick、触控板鼠标页面** | 这些能力在 SteamOS 游戏控制器设置（Steam Input）中已有更深度的原生支持（含社区布局与按游戏动作集自动切换）。在 Decky 插件里重复实现会与 Steam Input 互相覆盖、增加排错成本。 |
| **移除 Xbox 冲击扳机（`0B13` 四马达）开关** | SteamOS 模式下不再主打虚拟 Xbox 输出，隐去该项可保持面板清爽、避免误解。 |
| **不打包 GTK 4 托盘浮窗（`dualfusion-desktop` / `dualfusion-flyout`）** | Gaming Mode 运行在 Gamescope 下，没有桌面系统托盘；由 **Decky QAM 侧边栏 + 4 页展开抽屉（概览 / 扳机 / 音频 / 检测）+ Gamescope 静音键轮盘** 接管，全部控件针对手柄方向键与 `L1/R1` 焦点导航优化（并内置「测试输入锁定」，长按 `○` 退出，避免测按键时界面乱跳）。 |
| **默认不修改只读根分区 `/usr`；1000 Hz 内核模块按需安装** | SteamOS 采用 A/B 只读根分区，强制改系统分区会在系统 OTA 更新后失效或引发异常。默认安装仅落盘至 `~/.local/`、`/etc/udev/rules.d/` 与 `/var/lib/dualfusion/`，OTA 后自动保留；普通 DualSense 有线 1000 Hz 超频提供免解锁根分区的独立安装脚本 `install-oc-kmod.sh` 按需启用。 |

**SteamOS 完整保留的核心能力**：自适应扳机全模式调校与覆写、PipeWire 原生蓝牙 4ch 高清触觉与无线音麦、Audio-to-Haptics (A2H) 实时音频转触觉、WirePlumber 防插手柄抢占声卡规则、灯条与静音橙灯控制、实时手柄硬件图示检测、隐藏实体手柄开关与有线 1000 Hz 超频支持。

---

## 方式一：一行命令自动下载安装（推荐）

在 Steam Deck 切换到 **Desktop Mode**，打开 Konsole 终端运行（自动从 [GitHub Releases](https://github.com/xy1092/dualfusion-linux/releases) 下载最新发行包、校验 SHA256、安装二进制 + systemd 用户服务 + Decky 插件 + 持久 udev 规则并启动）：

```bash
curl -fsSL https://raw.githubusercontent.com/xy1092/dualfusion-linux/main/packaging/steamos/bootstrap.sh | bash
```

> 常用参数（在 `bash` 后加 `-s --` 传入）：
> - 指定版本：`... | bash -s -- --version v0.1.0`
> - 国内镜像加速：`... | bash -s -- --mirror https://你的镜像前缀/`
> - 仅预览不写入：`... | bash -s -- --dry-run`
> - 暂不用 sudo：`... | bash -s -- --no-sudo`

## 方式二：手动下载发行包离线安装

前往 [GitHub Releases](https://github.com/xy1092/dualfusion-linux/releases) 下载 `dualfusion-steamos-x86_64.tar.gz`，切到桌面模式并在发行包所在目录打开终端：

```bash
tar -xzf dualfusion-steamos-x86_64.tar.gz
cd dualfusion-steamos-x86_64
sha256sum --check SHA256SUMS
./install-steamos.sh --dry-run
./install-steamos.sh
```

- 程序放入 `~/.local/bin/`，用户单元放入 `~/.config/systemd/user/`，自动执行 `systemctl --user daemon-reload` 和 `enable --now`。安装时请在已登录的图形桌面会话中操作。
- 仅安装、移除设备规则及重载 udev 时需要提权。没有配置 sudo 的用户可先用 `--no-sudo`，审核输出，再由管理员执行列出的 udev 命令。未授权时实体设备或虚拟输出可能不可用。无需为此解锁系统分区。
- 自动检测 `~/homebrew/plugins/`。用 `--with-decky` 强制放置 DualFusion 插件，或 `--without-decky` 跳过。只复制运行文件，不会安装 Decky Loader 本身；如果插件目录不可写，请由 Decky 管理员确认权限，不要递归改整个 homebrew 目录的所有者。
- `--no-systemd` 仅打印用户服务命令。**`--prefix DIR` 把 DIR 当作替代 HOME**，始终跳过实际的 systemd、sudo 和 udev 操作；重定向 HOME 也会进入此模式。`--dry-run` 只预览，不检查构建产物是否齐全。
- 安装后重新插拔 USB 或断开并重连蓝牙，重载 Decky 或重启 Steam。请保留解压目录，供更新或卸载时使用。

```bash
systemctl --user status dualfusiond.service dualfusion-overlay.service
~/.local/bin/dualfusionctl status
```

## 2. Gaming Mode 与桌面模式

在 Gaming Mode 的快速访问菜单（…）打开 Decky → DualFusion。左侧显示手柄电量，右侧选择输出协议。先试 Direct；出现双重输入时检查 Steam Input、虚拟模式及 Hide Physical 设置。通过 Diagnostics 查看轮询率、蓝牙计数及硬件测试。音频、触觉与自动配置能力以所安装的守护进程和设备为准。

轮盘是独立用户服务，不依赖 Decky。长按静音键打开，右摇杆选择，左摇杆调节，圆圈取消。`dualfusion-overlay --backend auto` 在游戏会话选择 Gamescope，在支持 layer-shell 的桌面选择 Wayland。切换会话后如果没有轮盘，请在该用户的图形会话内检查：

```bash
systemctl --user show-environment | grep -E '^(DISPLAY|WAYLAND_DISPLAY|GAMESCOPE_WAYLAND_DISPLAY|STEAM_GAMEPADUI)='
systemctl --user restart dualfusiond.service dualfusion-overlay.service
journalctl --user -u dualfusiond.service -u dualfusion-overlay.service -b -n 80
```

若游戏会话不启动 `graphical-session.target`，可在该会话图形环境就绪后运行 `systemctl --user start dualfusion-overlay.service`。不要把桌面会话的显示地址硬编码到用户单元。

## 3. 设备权限、恢复与 USB 频率

持久规则 `/etc/udev/rules.d/70-dualfusion.rules` 使用 `0660` 与 logind 的 `uaccess`，仅匹配 uhid、uinput 及 Sony 054c:0ce6 / 054c:0df2 的 USB、蓝牙 HID 父设备。虚拟输入权限允许当前本地座席用户模拟输入，只在信任该用户的机器上安装。不要改成全局可写。规则不会创建设备节点；检查 `ls -l /dev/uhid /dev/uinput`、`loginctl session-status` 和所选设备的 `getfacl`。设备不存在时，应先核对系统内核支持。

**Hide Physical 不保证 Steam Input 看不到实体手柄。** 在虚拟输出模式下，守护进程可尝试用 `EVIOCGRAB` 独占匹配的 evdev 事件节点。这不影响 hidraw。SteamOS 包不安装特权 ACL 助手，用户服务启用 `NoNewPrivileges`，普通用户通常不能更改 root 拥有的 hidraw ACL。即使 ACL 修改成功，也不能撤销已经打开的文件描述符。

若出现双输入，先切回 Direct 验证；需要虚拟输出时尝试在该游戏的控制器设置中禁用 Steam Input，退出游戏或 Steam、重新连接设备后再测。请勿放宽全局设备权限或给用户可写程序提权。

- 守护进程故障后服务自动重启；停止时先通知主进程，给 ACL 恢复进程留出处理管道 EOF 的机会。不要强删运行中的套接字。若控制器不可见，先切回 Direct、停止服务并重新连接设备，必要时重新登录。
- 可选 `dualfusion-acl-helper` **不随本包安装**。若需管理员代理动态隔离，只应使用受信任、管理员拥有且用户不可修改的实现，校验请求者是当前座席用户，按设备号在 sysfs 核验 Sony 型号及 hidraw 节点，仅允许撤销或恢复该用户原有授权，并在断连或异常退出后恢复。不要给插件、用户可写的二进制或任意路径的 setfacl 设置免密 sudo、setuid 或宽泛 capabilities。
- 可选 USB 1000 Hz 检查：直连数据线，运行 `~/.local/bin/dualfusionctl bench`，观察实际 Hz 和 p50/p99。约 1000 µs 的包间隔对应约 1000 Hz。普通 DualSense 和 Edge 的原生间隔可能不同。可只读检查 `cat /sys/module/usbhid/parameters/jspoll`（如果存在）；不要仅凭参数认定生效。本包不会写 sysfs、修改内核参数或绕过 Secure Boot。

## 4. 更新、OTA 与卸载

用户文件及持久 udev 规则旨在跨 OTA 保留。更新后重新核对规则、用户服务、Decky 兼容性及设备权限；若规则丢失，重新运行安装器。新版本可覆盖本安装器管理且未修改的文件；收据保存在 `~/.local/share/dualfusion-steamos/`。遇到同名旧文件或自定义内容时先人工备份核对。升级后重启两个用户服务并重新加载 Decky。

```bash
./uninstall-steamos.sh --dry-run
./uninstall-steamos.sh
```

卸载会先停用受管理的单元，按收据删除未修改的文件；不递归删除插件目录、不清除配置档。若手动安装了规则，使用 `--no-sudo` 输出的比对命令核实后移除并重载。重新连接手柄；现存的设备授权可能要重新登录或重启才完全消失。

## 5. 从源码制作发行包

在兼容目标 SteamOS 的 x86_64 构建环境中准备 `dualfusiond`、`dualfusionctl`、`dualfusion-overlay`，并确认目标具备所需的 glibc、图形及音频运行库。在仓库根目录：

```bash
cargo build --release --bin dualfusiond --bin dualfusionctl --bin dualfusion-overlay
npm --prefix ui/steamos-decky ci --ignore-scripts
npm --prefix ui/steamos-decky run build
packaging/steamos/build-release-tarball.sh
```

打包脚本使用 Bash、GNU coreutils、GNU tar、gzip 与 binutils 的 readelf，不自行编译。默认读取 `target/release/` 和 `ui/steamos-decky/`，支持 `--bin-dir DIR`、`--decky-dir DIR`、`--output FILE`。输出 `packaging/steamos/dist/dualfusion-steamos-x86_64.tar.gz`，含程序、插件、单元、规则、脚本、指南及校验清单。发行检查拒绝错误架构及依赖 Nix store 加载器或搜索路径的 ELF；不替代目标机 ABI 测试。运行时不需要源码、Rust、Node 或额外 Python 包。

开发者可运行 `packaging/steamos/test-sandbox.sh` 验证临时 HOME 的完整往返。测试专用 `--test-bundle` 跳过 ELF 检查并标记 TEST-ONLY，**不得发布**。
