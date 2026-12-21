# iNiR Plugin Convention Reference (Local Copy)

Matches the host's `snowarch/iNiR` (`qs-rs` / Quickshell QML) component plugin contract without accessing `/etc/nixos`.

## `plugin.json` Contract
```json
{
  "id": "dualfusion",
  "kind": "component",
  "name": "DualFusion 手柄融合",
  "summary": "DualSense / Edge 多协议融合、烤漆双圆主控、蓝牙 4ch 高清触觉与游戏内无焦点轮盘",
  "icon": "sports_esports",
  "version": "0.1.0",
  "author": "xy",
  "license": "MIT",
  "provides": "modules/dualfusion",
  "parts": {
    "panel": "Panel.qml"
  },
  "families": [],
  "permissions": [
    "process"
  ]
}
```

## QML Imports & Patterns Used by iNiR Plugins
```qml
pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import qs
import qs.services
import qs.modules.common
import qs.modules.common.widgets
```

- Root component: `Scope { id: root; property bool open: false; property bool alive: false; property var screen: null; function show(): void { ... } function hide(): void { ... } }`
- Overlay window (`PanelWindow`):
  - `screen: root.screen ?? GlobalStates.focusedScreen`
  - For non-focusable in-game radial overlay:
    - `WlrLayershell.layer: WlrLayer.Overlay`
    - `WlrLayershell.keyboardFocus: WlrKeyboardFocus.None`
    - `WlrLayershell.namespace: "inir:dualfusion-radial"`
    - `exclusionMode: ExclusionMode.Ignore`
    - `mask: Region {}` (click-through!)
  - For the dual-orb flyout card:
    - `WlrLayershell.layer: WlrLayer.Overlay`
    - `WlrLayershell.keyboardFocus: WlrKeyboardFocus.OnDemand`
    - `WlrLayershell.namespace: "inir:dualfusion-panel"`
- IPC Transport:
  - Prefer `Quickshell.Io.Socket` connecting directly to `Quickshell.env("XDG_RUNTIME_DIR") + "/dualfusion.sock"` with `SplitParser` for zero-subprocess NDJSON streaming (`v1` contract in `crates/dualfusion-ipc/src/lib.rs`), plus automatic exponential-backoff reconnect `Timer`!
