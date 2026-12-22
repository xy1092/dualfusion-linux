# FAIL — 最终验收 8.3/10

审查基线：`29f079c` + 当前 T19 工作树。沿用 `docs/AUDIT-REPORT.md:9-19` 的顺序和权重：HID、音频、虚拟设备、输入、控制面、UI、交付分别为 **9 / 8 / 8 / 9 / 8 / 8 / 8**，加权由 5.95 升至 **8.3**。分数评价完成度，不抵消下列功能缺陷。

路径：Q = `ui/inir-plugin`，K = `ui/steamos-decky/src`，C = `crates/dualfusion-core/src`，D = `crates/dualfusion-daemon/src`。

## 退回修正

- **I3 / S1 / U1 · 校准写错方案。** 自动切换后编辑 A、运行 B，iNiR 显示 A 的零偏；点击校准或清除却持久化到 B，再读回 A 并提示成功。校准请求应带所显示的方案 ID。Q/`components/FeelDrawer.qml:12-15,450-453`、Q/`DualFusionService.qml:151,315-317`、D/`control.rs:887-894,1282-1299`。
- **I2 · 键鼠页的静音键和触板键可保存但不会发出。** 在 Keyboard 模式关闭轮盘快捷键，仅给静音键绑定 Space，短按仍切麦；触板 Mouse 模式下仅给触板按键绑定 Enter，仍走鼠标点击。消费判定只查 button_map 和 chords，未查 keyboard_preset，按键在到达 KeyboardMapper 前已清除。Q/`components/MappingDrawer.qml:37-40,270-278`、C/`profiles.rs:364-369`、C/`engine.rs:150-154,181-185,226-228,428-459`。
- **U2 · Decky 丢弃未应用的扳机编辑。** 选择 Bow 后打开“覆盖原生扳机”，该开关立即写入并触发 revision 刷新。新 profile 对象会清空整个草稿，即使扳机未变。用当前 TSX 和内存 React 桩复现：`Off → Bow → Off`。只在方案或对应效果实际改变时重置草稿。K/`components/NativeTriggerToggle.tsx:6-8`、K/`index.tsx:38-49`、K/`components/TriggerPanel.tsx:129-144`。
- **U2 / U3 · Decky 设置页不跟随外部修改。** 保持该页可见，从 iNiR 修改 HUD、语言或蓝牙麦权限，Decky 仍显示旧值。设置只在挂载、重新可见或自身保存后读取，未接入已轮询的 revision。K/`components/AppSettingsPanel.tsx:21-35`、K/`index.tsx:56-60,141-142`、K/`bridge.ts:207-231`。
- **分半点击 · Decky 默认配置开启后吞掉触板点击。** Virtual DS5 默认无左右映射；开关清除原生点击，未映射的左右位又在输出前丢弃。Decky 只有开关，没有绑定入口。应提供左右目标或在未绑定时保留原生点击。K/`components/AxesFeelPanel.tsx:60-69`、C/`engine.rs:171-180,211-225`、C/`profiles.rs:292-295`。
- **H5 / D1 · 隐藏请求被显示为已隔离。** Direct 下开启隐藏，daemon 明确不获取隔离，iNiR 仍显示“已隐藏”。ACL 助手健康项也只检查可执行性，禁用包装器后仍可命中包内普通程序。应区分请求、实际隔离和降级。Q/`Panel.qml:278-285`、D/`devices.rs:252-265`、D/`control.rs:1100-1109`、`nix/package.nix:277-285`。
- **H4 / H11 · USB 原生音圈不在仲裁观测范围。** USB 的 voice_active 只来自本进程输出的测试音或 A2H，游戏直送物理四声道的后声道不计入；同时收到非零游戏 FF 时不会按 PCM 活跃抑制。多手柄时还按首个匹配名称选 sink，未与 HID 设备关联。D/`pipewire_bridge.rs:288-294,325-369`、D/`pipewire.c:318-325,372-376`、D/`devices.rs:87-94,352-357`。未实测固件表现。

## 交付边界

- **1000 Hz**：两端按钮、pending、错误及启动/模块/实测值已接通，但标准 SteamOS 包不带授权助手，用户服务禁止提权；普通用户不能写 sysfs 时按钮不可用。不是缺 RPC，也不能宣称开箱即可切换。见 K/`components/DiagnosticsModal.tsx:54-89`、Q/`components/UsbPolling.qml:15-50`、D/`overclock.rs:54-87`、`packaging/steamos/systemd/dualfusiond.service:17`、`packaging/steamos/STEAMOS-INSTALL.md:42`。
- **发布前纳入 Git**：`git ls-files --others --exclude-standard ui` 仍列出 Q/`components/{BindingPicker,UsbPolling}.qml`、K/`components/NativeTriggerToggle.tsx`、K/`useSliderPatch.ts`。仅提交已跟踪文件将遗漏这些运行或编译依赖。

## 已核对与验证

- **H1–H14、I1–I4、S1–S7**：复核了超时释放、反馈仲裁、端点重试、电量与触发器编码、BT 尾音及降级、重连、USB 抢占、麦目标只读绑定、短按回放、焦点匹配、持久化和热更新。上述缺口以外，未发现需要重开的主路径问题。
- **U1–U6**：显式映射/轴 ID、重命名、R1 序号、独立 HUD 锚点、曲线渐入、中英切换、Auto 与零音量区分、滑杆卸载提交均有实现。iNiR 提供混合快捷键、组合、划动及 JSON 剪贴板；Decky 的 JSON 是 RPC，不是导入导出页面。两端均有 Bow、原生覆盖和清除全局覆写。
- **D1–D5**：核对了模块解耦、轮询助手路径与重绑、同盘暂存、重启、脚本收据、卸载警告、外部摘要默认拒绝降级、标签提交校验及 CI 门禁。见 `nix/nixos-module.nix:71-92`、`nix/package.nix:214-249,278-289`、`packaging/steamos/install-steamos.sh:68-130`、`uninstall-steamos.sh:31-39,60-61`、`bootstrap.sh:88-135`（后两者同目录）、`.github/workflows/release-steamos.yml:22-34`、`.github/workflows/ci.yml:59-63`。
- **独立只读验证**：现有 Rust 测试二进制选跑 **135 passed，0 failed**；Decky `tsc --noEmit`、已有 bundle 注册检查（39 RPC）、16 个 QML 语法及被动窗口/整数属性检查、rustfmt、ShellCheck、nixfmt、`git diff --check` 通过。未重建产物，未重跑会写盘的全量测试、QML full-load、mock E2E、Python socket 测试、安装沙箱或 flake check；未验证实机、真实桌面会话或远端 CI。
