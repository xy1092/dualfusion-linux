# NixOS · DualFusion、Niri 与 iNiR

本指南按 [T08 模块契约](tasks/T08-nix-packaging.md) 编写，适用于已有 NixOS Flakes、Home Manager 和图形会话的用户。**先检查选定版本的输出**：若缺少下列模块或包，该版本还不能使用这套声明式配置。可先按 [README 的模拟模式](../README.md#quickstart) 试用，不要把开发环境当成已发布的系统模块。

```bash
nix flake show github:xy1092/dualfusion-linux
nix eval --json github:xy1092/dualfusion-linux#homeManagerModules --apply builtins.attrNames
```

需要 `nixosModules.default`、`homeManagerModules.default` 和 `packages.x86_64-linux.default`。如果 `nix flake show` 将 Home Manager 输出显示为 `unknown`，用第二条命令确认是否包含 `default`。正式使用时以自己配置仓库的锁文件为准。

## 1. 接入已有 flake

下面展示完整接线。已有配置请**合并**输入和模块，不要覆盖原有主机定义。示例假定主机名为 `gaming`，现有普通用户为 `alice`，系统及用户配置分别位于 `./configuration.nix`、`./home.nix`。替换为你的名称与路径，沿用现有 nixpkgs 和 Home Manager 分支；若已加载 Home Manager 的 NixOS 模块，不要重复导入。

```nix
{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    home-manager = {
      url = "github:nix-community/home-manager";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    dualfusion-linux = {
      url = "github:xy1092/dualfusion-linux";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { nixpkgs, home-manager, dualfusion-linux, ... }:
    let
      system = "x86_64-linux";
      user = "alice";
      package = dualfusion-linux.packages.${system}.default;
    in {
      nixosConfigurations.gaming = nixpkgs.lib.nixosSystem {
        inherit system;
        modules = [
          ./configuration.nix
          dualfusion-linux.nixosModules.default
          home-manager.nixosModules.home-manager
          {
            services.dualfusion = {
              enable = true;
              inherit package;
              users = [ user ];
              enableUsb1000Hz = true;
              enableHidHideAcl = true;
              enableRtkit = true;
            };

            home-manager.users.${user} = {
              imports = [
                ./home.nix
                dualfusion-linux.homeManagerModules.default
              ];
              programs.dualfusion = {
                enable = true;
                inherit package;
                enableInirPlugin = true;
                enableOverlay = false;
                extraArgs = [ ];
              };
            };
          }
        ];
      };
    };
}
```

两层模块职责不同：

- **系统层 `services.dualfusion`** 负责设备权限、用户组、内核参数及 RTKit。T08 的系统包默认是 `pkgs.dualfusion`；这里两层都显式指定同一个 flake 包，避免依赖未配置的 nixpkgs overlay。
- **用户层 `programs.dualfusion`** 管理 `dualfusiond.service`、桌面插件及可选独立轮盘。会话服务以当前用户运行，在 PipeWire 和图形会话之后启动，失败时重启。不要再以 root 启动另一个 daemon。
- **包选择**：
  - `daemon`：纯无图形底层服务、CLI 与受限 ACL 助手（**零 Wayland/X11/GTK/Qt/Node 依赖**）；
  - `desktop`：纯 Rust 系统托盘（`dualfusion-desktop`）+ 原生 GTK 4 浮窗（`dualfusion-flyout`），适用于 KDE / GNOME / Hyprland / Sway / Niri 等任意桌面；
  - `inir-plugin`：Niri + iNiR 原生 Quickshell/QML 插件；
  - `overlay`：独立无焦点 5 扇区游戏轮盘；
  - `steamos-decky`：Steam 大屏 Decky 插件；
  - `default` / `dualfusion`：组合包。若两层都只选 `daemon`，请同时关闭用户模块的 `enableInirPlugin` 与 `enableOverlay`。

## 2. 先构建，再激活

在**自己的系统配置仓库**中执行，替换主机名。先查看锁文件与构建结果，再按平时的流程激活。Home Manager 已随 NixOS 集成，不需要单独运行 `home-manager switch`。

```bash
nix flake lock
nix build --no-link .#nixosConfigurations.gaming.config.system.build.toplevel
```

激活后，新增用户组需注销并重新登录；内核启动参数变化需重启。重新连接手柄，在该用户的图形会话中检查：

```bash
id -nG
systemctl --user status dualfusiond.service
journalctl --user -u dualfusiond.service -b -n 80
test -S "$XDG_RUNTIME_DIR/dualfusion.sock" && echo "DualFusion socket ready"
dualfusionctl status
```

需要先验证 UI 而没有手柄时，将 `programs.dualfusion.extraArgs` 临时设为 `[ "--mock" ]`，重新激活并确认服务参数。结束后恢复 `[ ]`。不要让两个实例争用同一个套接字。

## 3. Niri 与 iNiR：只选一个轮盘

Niri 是合成器，iNiR 是单独安装的 Quickshell 桌面。启用插件并不会安装或替换桌面。默认 `enableInirPlugin = true`，此时 `enableOverlay` 默认关闭；若不使用 iNiR，可在上面的用户模块中改为：

```nix
{
  programs.dualfusion.enableInirPlugin = false;
  programs.dualfusion.enableOverlay = true;
}
```

使用 iNiR 时，T08 通过 `xdg.dataFile."inir/plugins/dualfusion".source` 发布包内的 `share/dualfusion/inir-plugin`。Home Manager 的 `linkDualFusionInirPlugin` 激活步骤在 `linkGeneration` 后运行，且仅在 iNiR 的 `modules` 目录已存在时创建发现链接。默认布局是：

```text
~/.config/quickshell/inir/modules/dualfusion
  → ~/.local/share/inir/plugins/dualfusion
  → <package>/share/dualfusion/inir-plugin
```

```bash
ls -ld "$HOME/.config/quickshell/inir/modules/dualfusion"
test -f "$HOME/.local/share/inir/plugins/dualfusion/plugin.json"
systemctl --user show-environment | grep -E '^(NIRI_SOCKET|WAYLAND_DISPLAY)='
```

如果先激活了 Home Manager、后安装 iNiR，请在目录创建后再次激活，按桌面的方式重载插件。遇到同名目录先核实来源，不要直接删除。插件通过 Unix 套接字读取状态；应用自动匹配还取决于守护进程版本能否接收 Niri 的前台事件。独立轮盘模式则检查 `systemctl --user status dualfusion-overlay.service`。

## 4. USB 1000 Hz：测量而不是假定

`services.dualfusion.enableUsb1000Hz` 默认开启，按 T08 添加 `usbhid.jspoll=1`。这是对 USB HID 游戏控制器的轮询请求，不是固件升级，也不改变蓝牙速率。它可能影响其他 USB 游戏控制器；是否生效取决于内核、驱动、端点和设备。普通 DualSense 常见为 4 ms，Edge 可原生达到 1 ms，见[协议表](PROTOCOL.md)。

用数据线直连，确认 `status` 的传输为 USB。重启后检查实际启动参数及报告间隔：

```bash
tr ' ' '\n' < /proc/cmdline | grep '^usbhid.jspoll='
if test -r /sys/module/usbhid/parameters/jspoll; then
  cat /sys/module/usbhid/parameters/jspoll
fi
dualfusionctl status
dualfusionctl bench
```

对比 p50 与 p99：约 1000 µs 的包间隔对应约 1000 Hz，4000 µs 对应约 250 Hz。它们不是按键到屏幕的延迟。若没有改善，检查线材、USB 集线器及内核支持。回退时将选项设为 `false`，重新构建、激活并重启；另行配置的同名参数也需检查。无需关闭 Secure Boot 或写入 sysfs。

## 5. 物理设备隔离（Linux HidHide）

`services.dualfusion.users` 会将列出的用户加入 `dualfusion`、`uinput` 和 `input` 组。**只列可信用户**：输入组可能读取其他设备事件，虚拟输入权限允许注入键鼠事件。`enableRtkit` 默认启用 `security.rtkit.enable`，并加载 `uhid`、`uinput`、`hid_playstation`；RTKit 不保证获得实时调度。

`enableHidHideAcl` 默认启用。T08 为 Sony `054c:0ce6` 与 `054c:0df2` 的 hidraw 节点以及 `/dev/uhid`、`/dev/uinput` 设置 `dualfusion` 组和 `0660` 权限。隔离有两层：

1. `EVIOCGRAB` 独占物理 evdev 输入；它本身不能阻止 Steam 或 Proton 直接打开 hidraw。
2. 受限 ACL 助手在虚拟与直连模式间切换设备访问权。只能针对已核验的手柄节点和调用用户操作，并恢复先前授权。仅删除命名用户 ACL 不一定消除组权限，也不会收回已打开的文件描述符。

若出现双重输入，先退出游戏，检查 `dualfusionctl status` 的健康告警和 Steam Input 设置。启用系统层 ACL 支持并不意味着所有模式都自动隐藏手柄。用 `udevadm info --attribute-walk --name=/dev/hidrawN` 核实节点，替换 `N` 后用 `getfacl /dev/hidrawN` 比较切换前后授权。不要给所有 hidraw 设备全局写权限，也不要为通用 `setfacl` 配置免密 sudo。

```bash
ls -l /dev/uhid /dev/uinput
dualfusionctl mode xbox360
dualfusionctl hide on
dualfusionctl status
```

**恢复实体输入**：先执行以下命令，再重新启动游戏。若服务离线，先检查用户日志、重启服务并重试；必要时重新插拔手柄。希望长期关闭 ACL 管理时，先恢复 Direct，再将 `enableHidHideAcl` 设为 `false` 并重新激活，随后确认虚拟设备权限仍符合需求。

```bash
dualfusionctl hide off
dualfusionctl mode direct
dualfusionctl status
```

更多细节：[系统架构](../ARCHITECTURE.md) · [iNiR 插件约定](INIR-PLUGIN-SPEC.md) · [T08 接口与验收条件](tasks/T08-nix-packaging.md)
