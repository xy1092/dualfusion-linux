# DualFusion Linux 彻底独立评估任务（只读审查）

你现在担任**严苛的独立架构与产品评审专家**（不是作者），请对 `/home/xy/projects/dualfusion-linux` 进行一次全面、客观、不留情面的深度代码级评估，并与原版 Windows 项目 `/tmp/dualfusion-ref`（`AkiR1n/DualFusion`）逐模块对照。

## 纪律要求
- **只读审查**：**不要修改任何项目代码**（不要改 `crates/`、`ui/`、`nix/`、`packaging/` 等）。只将最终评估报告写入 `docs/AUDIT-REPORT.md`（中文）。
- **直接独立完成**：不要调用 `subagent` 工具，不要访问 `/etc/nixos`。
- **拿代码说话**：每一条结论（缺失项、超越项、Bug/不足）都必须引用具体文件路径与行号（同时对照 `/tmp/dualfusion-ref` 和本仓库），禁止空泛夸赞或主观猜测。
- 你可以运行只读检查命令（如 `git log`、`rg`、`wc` 等），但重点在于**读真实源码**并找出肉眼可见的逻辑缺口、协议细节差异、死代码、未打通的链路、边界 Bug 与体验隐患。

## 必须逐项核查的 6 个维度

1. **HID / 蓝牙满血协议层**（`crates/dualfusion-proto` + `crates/dualfusion-daemon/src/{bt_pacer.rs,opus_codec.rs,pipewire.c,pipewire_bridge.rs,devices.rs,linux/*}` vs `/tmp/dualfusion-ref/src/{Devices.cs,BluetoothPacer.cs,OpusEncoder.cs,AudioGuard.cs,VirtualOutputs.cs}`）
   - 蓝牙 `0x31`/`0x32`/`0x33`/`0x36`/`0xD4`、CRC32、音频/触觉复用、`0x05` 特性激活、耳机 vs 扬声器 DSP 初始化、蓝牙无线麦、USB 4ch 音频转触觉、虚拟 DS4/DS5/Edge/Xbox360/键鼠输出与震动/扳机回传、实体手柄隔离（EVIOCGRAB + ACL helper）是否存在协议偏差、竞态或实机风险？
   - **特别核查**：原版 DualSense Edge（`OutputMode.DSE`、Fn 键/背键/板载配置）、Xbox Impulse Triggers（`XboxImpulseTriggers`）、虚拟 DS5 的原生自适应扳机透传（`OverrideNativeTriggers`）我们是否完整支持或存在缺口？

2. **输入引擎与功能完整度**（`crates/dualfusion-core/src/*` vs `/tmp/dualfusion-ref/src/{Engine.cs,Mapping.cs,Profiles.cs,RadialSession.cs,KeyboardOutput.cs}`）
   - 逐项对比：`ButtonMap`（常规/组合/长按/Turbo） vs 原版 **HybridKeys（手柄模式下按键混绑键盘快捷键）**、**Two-Key Chords（双键同时组合）**、**Touchpad 4-Way Swipes（触控板四向滑动绑定手柄/快捷键）**、**Touchpad Left/Right Split Click（触控板左右分半点击）**、**GuideMethod**、**Gyro 触发模式（Hold/Suppress/Toggle/Always + 左/右半触控板触摸）**、**Adaptive Trigger 样式（Bow 弓箭模式等）**、**Profile 导出/导入 JSON**、**WhileRunning 多后台游戏保持**等。
   - 核查哪些是 `dualfusion-core` 已经写了但 `daemon`/UI 没接通的，哪些是根本没写的！

3. **守护进程、IPC 与多前端联动**（`crates/dualfusion-daemon/src/{control.rs,worker.rs,ipc_server.rs,monitors.rs,overclock.rs}` + `crates/dualfusion-overlay`）
   - 检查 `control.rs` ↔ `worker.rs` ↔ `engine.rs` ↔ `audio.rs` 之间有没有「假接通 / 半接通」的参数（例如：改了某设置但 worker 没真的生效、重启丢失、`lightbar_mode` 有没有真正发给物理手柄、蓝牙麦克风 `allow_bt_mic` 是否真正生效、`slider_target` 改完是否同步等）！
   - 检查 SteamOS `dualfusion-overlay` 是否同步支持了 `AppSettings`（如 `hud_enabled`/`hud_anchor`/`radial_anchor`）。

4. **UI / UX 对比（iNiR 插件 + SteamOS Decky 插件 vs 原版 WinUI）**
   - 逐项检查 `ui/inir-plugin/` 与 `ui/steamos-decky/`：
     - 交互流畅度、功能遗漏、状态同步 Bug（比如 `editing_profile_id` vs `active_profile_id`、方案重命名、键盘模式绑定自定义按键完整度、语言切换 `appSettings.language` 是否真的生效还是摆设等！）
     - Decky 插件与 iNiR 插件的功能差距。

5. **打包、NixOS 与 SteamOS 工程质量**（`flake.nix`, `nix/*`, `packaging/steamos/*`, `.github/workflows/*`）
   - 权限边界、只读 rootfs 安全性、升级/回滚/卸载健壮性、CI 覆盖盲区。

6. **比原版做得更好的地方（客观总结）**
   - 架构解耦、零堆分配 RT 引擎、原生 PipeWire 4ch 虚拟设备、无内核补丁/无驱动签名的 USB 1000Hz、最小权限 ACL 隔离、双生态（NixOS/Wayland + SteamOS/Gamescope）原生支持等。

## 输出格式（写入 `docs/AUDIT-REPORT.md`）
请用清晰、紧凑、高信息密度的结构输出：
1. **总体评分与一句话定论**（分模块给出真实完成度评估）
2. **一、对比原版缺少的功能与未闭环项**（严格分 **P0 核心缺口 / P1 进阶功能缺失 / P2 体验细节 / 非必要项（Linux 原生替代）**，注明代码位置）
3. **二、比原版做得更好的地方**（列出真正有含金量的架构与体验优势）
4. **三、代码隐患、半接通链路与潜在 Bug（硬核排雷）**（每条必须给 `file:line` + 触发路径 + 影响）
5. **四、未验证硬件边界与实机风险**
6. **五、最值得优先处理的改进清单（按投入产出比排序）**
