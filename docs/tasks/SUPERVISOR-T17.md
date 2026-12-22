# FAIL — T17 独立验收

基于 `294fcbb` 的工作树。C = `crates/dualfusion-core/src`，D = `crates/dualfusion-daemon/src`，Q = `ui/inir-plugin`。以下为源码调用链判定，非实机复现。

- **H13｜明确要求静音却返回假成功。** 当前麦已静音、新麦未静音时，发送指向新麦的 `set_mic_mute(muted=true)`。因请求值等于旧值，daemon 将写入改成只读，读到新麦未静音仍返回 OK。选择目标应使用 `mute_target`；显式写入应按目标读回值确认，不能靠旧值推测意图。见 D/`control.rs:991-1005,1291-1294,1408-1412,1511`、D/`pipewire.c:214-221`。现有选择器也需配合：Q/`components/FeelDrawer.qml:220`、`ui/steamos-decky/src/components/HapticsAudioPanel.tsx:75-77`。
- **S1｜编辑 A 的扳机，实际覆盖 B。** 自动切换后编辑方案仍是 A、运行方案是 B。iNiR 从 A 读取左右扳机，修改一侧时连另一侧一起发送；`set_triggers(scope=profile)` 却持久化到 B，随后无 ID 的 `profile_get` 又读回 A。应按编辑 ID 定向提交整对效果。见 D/`control.rs:828-837,1355,1429-1438`、Q/`components/FeelDrawer.qml:12-22,61-66`、Q/`DualFusionService.qml:284-289`。
- **I1 / P1｜轻碰模拟扳机能误发快捷键。** 给 L2 配短按快捷键和长按动作，默认曲线下输入从 0 到 1 再松开就会建立按压记录，释放时以 255 回放 45 ms，绕过快捷键的 128 门槛。组合键也把任何非零扳机当作按下。仅对长按和组合识别使用数字门槛，保留普通模拟量。见 C/`engine.rs:132-140`、C/`mapping.rs:149-167,194-212,228-245`；对照 `/tmp/dualfusion-ref/src/Mapping.cs:555-558,602-615`。
- **S4｜前台 Steam 游戏可漏掉 Niri 绑定。** 同 PID 匹配 Steam 时，`current()` 用 Steam 身份替换 Niri 身份。只绑 Niri app ID 且设为仅前台的方案既匹配不到焦点，又被排除在常驻候选之外，即使窗口正在前台也不生效。应保留同一窗口的两个匹配标识。见 D/`monitors.rs:410-433`、D/`control.rs:253-260,393-428`。
- **U4｜R1 已计数，但 iNiR 不再打开改键页。** 序号仅在主动查询中返回，订阅的 state 不含它；iNiR 仍只监听已移除的警告文本。首次按下也不会触发打开操作。需让前端消费序号，连接时建立基线。见 D/`control.rs:437-441,665-669,1127-1130,1363-1364`、Q/`DualFusionService.qml:57-60,95-103`、Q/`Panel.qml:50-53`。

**只读验证：** 已有测试二进制中选取不写盘的 engine、controls、audio_telemetry 和 daemon 用例，共 **50 项通过**；范围内 `rustfmt --check`、`git diff --check` 通过。未重新编译，未运行写盘型 mock E2E、真实 PipeWire、桌面或手柄测试。
