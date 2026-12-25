# T27b — iNiR 原生直连提示

以下路径相对于 `ui/inir-plugin/`。

- `components/DirectHint.qml:8,44`：按有效模式显示单行提示，快照缺失时按直连处理。点击「切至虚拟 DS5」复用 `service.mode("virtual_ds5")`，模式切换后提示不占布局空间。
- `components/FeelDrawer.qml:203`、`components/AxesDrawer.qml:132`、`components/MappingDrawer.qml:82`：分别说明灯条与手动扳机可直接生效，以及哪些手感、曲线和映射功能需要虚拟模式。
- `components/Pill.qml:16`：改用按钮自己的 ToolTip，消除悬停后退出时 Qt 共享提示框的赋值警告。

## 验证

在无头 Weston + 嵌套 niri 下用 Quickshell 和 `dualfusiond --mock` 验证。`check-qml.sh:117,442,456` 检查提示显隐、单行布局、切页几何及英文按钮实际切换到 DS5。`check-qml.sh:131,383,402` 注入 1000 Hz、`oc_module_loaded: true` 的开关样本，横竖快控文字均未截断；无需修改 `components/KeystonePeek.qml:63`。未验证实体 USB 手柄或内核模块。

```text
$ ui/inir-plugin/check-qml.sh --full-load
PASS Qt syntax: 19 QML files
DEBUG qml: PASS USB ⚡ 1000Hz 已开 fits 109 px
DEBUG qml: PASS USB ⚡ 超频 1000Hz fits 116 px
DEBUG qml: PASS Direct hints + tab geometry + Switch to DS5
DEBUG qml: PASS full Panel.qml + six drawers + HUD + radial + grouped logs + compact + repeated R1 remap
PASS local pill settings
exit=0 warnings=0 errors=0

$ python3 ui/inir-plugin/check-ipc.py --mock
PASS v1: 13 operations + speaker_test, modes, topics, test kinds, NDJSON framing
DEBUG qml: PASS radial close + diagnostics teardown
DEBUG qml: PASS mic rebind + mock USB on/off + external edits + language + follow volume
DEBUG qml: PASS pending retry + failure notice
exit=0 warnings=0 errors=0
```
