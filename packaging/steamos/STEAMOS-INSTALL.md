# DualFusion · SteamOS x86_64 安装与卸载

在桌面模式用普通用户操作，不要用 sudo 运行安装器。无需解锁只读根分区；可选 1000 Hz 超频模块通过独立脚本 `install-oc-kmod.sh` 按需安装。只从可信来源获取脚本、压缩包和同名的 `.sha256`。同源摘要可检查传输完整性，不能代替发布者签名。

## SteamOS 版本精简说明（删减内容与原因）

相比桌面 Linux 完整版，SteamOS（Decky 插件）刻意删减了与 **Steam Input** 重叠的功能，专注补齐 Steam Input 缺失的 DualSense 底层硬件能力：

- **隐藏 `Xbox 360`、`DualShock 4`、`桌面键鼠` 与 Xbox 冲击扳机入口**（QAM 仅保留 `原生直连` 与 `虚拟 DS5`）：Steam Input 已内置协议转换与键鼠布局，叠用虚拟手柄易产生双输入冲突（底层 `dualfusiond` 仍保留全部 5 模式，桌面模式可用 `dualfusionctl` 切换）。
- **移除按键映射、摇杆曲线/死区、陀螺仪/Flick Stick、触控板鼠标配置页**：避免与 Steam 游戏控制器配置器重复打架。
- **不包含 GTK 4 桌面托盘浮窗**：Gaming Mode 在 Gamescope 下由 Decky QAM 侧边栏 + 4 页手柄焦点调校抽屉 + 静音键轮盘接管。
- **保留全部底层独占能力**：自适应扳机、蓝牙 4ch 高清触觉与无线音麦、A2H 音频转触觉、防抢占声卡规则、灯条/静音橙灯、硬件检测（含测试输入锁定）、隐藏实体手柄与可选 1000 Hz 超频。

## 安装与更新

将发布的 `bootstrap.sh`、压缩包和外部摘要放在同一目录：

```bash
bash bootstrap.sh --archive dualfusion-steamos-x86_64.tar.gz --dry-run
bash bootstrap.sh --archive dualfusion-steamos-x86_64.tar.gz
```

也可用 `bash bootstrap.sh --version TAG` 下载指定版本。两种模式默认都要求外部摘要；只有显式 `--allow-unverified` 才允许缺失，错误摘要仍会中止。解压后还会检查包内 `SHA256SUMS`。手动安装请先运行 `sha256sum -c dualfusion-steamos-x86_64.tar.gz.sha256`，解压后在包内运行 `sha256sum -c SHA256SUMS && ./install-steamos.sh`。

程序在 `~/.local/bin`，用户单元在 `~/.config/systemd/user`，WirePlumber 音频优先级规则在 `~/.config/wireplumber/wireplumber.conf.d/51-dualfusion-dualsense-audio.conf`（防止插入 DualSense 时抢占默认扬声器/麦克风，同时保留 USB 高清触觉与手柄扬声器路由）。安装器按收据保护已修改文件，先暂存再逐文件原子替换。升级会重启已运行的用户服务；请重新连接手柄并重载 Decky。系统更新后请复查设备权限、服务和 Decky 兼容性。

- 默认检测 `~/homebrew/plugins`；可指定 `--with-decky` 或 `--without-decky`。本包不安装 Decky Loader。
- 默认用 sudo 安装 `/etc/udev/rules.d/70-dualfusion.rules`、`/var/lib/dualfusion/bin/dualfusion-priv-helper` 和 `/etc/systemd/system/dualfusion-priv.socket`、`dualfusion-priv@.service`，重载规则并启用套接字。助手由系统按连接启动，不需关闭 SteamOS 只读保护。用户守护进程不提权。
- `--no-sudo` 只打印系统操作，手动安装所需副本在 `~/.local/share/dualfusion-steamos/scripts/`。只在核对来源与摘要后执行管理员命令。
- `--no-systemd` 只打印用户服务命令；`--prefix DIR` 使用替代 HOME，跳过所有实际系统和会话操作。

## 设备权限与双重输入

规则通过 logind 的 `uaccess` 请求本地活动用户访问 uhid、uinput 和匹配 Sony 手柄的 hidraw。虚拟输入权限允许模拟输入，仅在可信设备上安装。规则不创建设备节点，也不授予设备所有权。

虚拟输出下，Hide Physical 独占 evdev 节点，并经 `/run/dualfusion/priv.sock` 临时限制当前用户对实体 hidraw 的访问。若发现其他进程已打开 hidraw，会重新绑定该手柄的 HID 驱动，旧连接会失效。切回 Direct 或守护进程退出时释放租约。若显示“部分隐藏”，或其他进程的描述符在 /proc 中不可见，仍可能双输入。

若出现双输入，先切回 Direct 验证；需要虚拟输出时尝试在该游戏的控制器设置中禁用 Steam Input，退出游戏或 Steam、重新连接设备后再测。请勿放宽全局设备权限或给用户可写程序提权。

## 诊断与卸载

在 Gaming Mode 中通过 Decky → DualFusion 查看状态。轮盘是独立服务，长按静音键打开；若切换会话后不显示，请在图形会话检查显示环境和日志：

```bash
systemctl --user status dualfusiond.service dualfusion-overlay.service
journalctl --user -u dualfusiond.service -u dualfusion-overlay.service -b -n 80
ls -l /dev/uhid /dev/uinput
~/.local/bin/dualfusionctl status
~/.local/bin/dualfusionctl bench
```

用实测轮询率判断 USB 表现。普通 DualSense（`054c:0ce6`）有线 1000 Hz 依赖可选内核模块 `dualfusion_usb_oc.ko`，安装到可写的 `/var/lib/dualfusion/kmod/<kernel>/` 并由 `dualfusion-oc-kmod.service` 按当前内核版本自动加载，**无需解锁 SteamOS 只读根分区**。系统若有当前内核头文件，安装器会自动编译加载；升级 SteamOS 内核后可重新运行 `~/.local/share/dualfusion-steamos/scripts/install-oc-kmod.sh`（支持 `--kdir` 指定解压后的 `linux-neptune-*-headers` 目录或 `--prebuilt` 指定预编译 `.ko`）。`dualfusionctl overclock on|off` 经同一套接字切换模块参数与 `usbhid.jspoll` 并重绑定已连接的 Sony HID 接口。助手不可用时检查 `systemctl status dualfusion-priv.socket`。

```bash
~/.local/share/dualfusion-steamos/scripts/uninstall-steamos.sh --dry-run
~/.local/share/dualfusion-steamos/scripts/uninstall-steamos.sh
```

卸载保留配置档和用户修改过的文件。如果保留了自定义服务而程序已移除，请手动停用或修改该单元。卸载器停用套接字并按收据删除系统文件。若使用 `--no-sudo`，按输出核对并手动清理。最后重新连接设备并重载 Decky。
