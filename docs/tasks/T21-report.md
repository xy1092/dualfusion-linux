# T21 · DualFusion Web Design Studio

运行 `python3 ui/web-lab/server.py`，打开 http://127.0.0.1:18450/ 。默认只操作沙盒，切换布局保留状态。使用方法和 Live 写入范围见 `ui/web-lab/README.md:11–33`。

## 五种对照

| 布局 | 交互与比较重点 | 实现（相对 `ui/web-lab/`） |
| --- | --- | --- |
| A 双翼 | 396 px 快捷翼固定在右侧，左轨展开 584 px 工作区，双侧曲线与主控并存。 | `js/editions/wing.js:17` |
| B 解剖台 | 1080 × 650 工作台，正背面 SVG 命中区、拖动、遥测引线与上下文检查器。 | `js/editions/anatomy.js:8`、`js/widgets/controller-svg.js:25` |
| C SteamOS | 1280 × 800 逻辑屏幕；360 × 800 零滚动 QAM 切换到全屏五页调校。 | `js/editions/steamos.js:48`、`js/gamepad.js:53` |
| D 天际栏 | 880 × 54 常驻栏展开 1120 × 600 矩阵，五组控制同时可用。 | `js/editions/bento.js:7` |
| Classic | 422 px 右侧单列、悬停协议区和六个替换式抽屉；内页可纵向滚动。 | `js/editions/classic.js:8` |

## 架构与边界

- 无打包器。`js/main.js:67–104` 负责逻辑画布与渲染；`js/state.js:79–119,163–204` 分离沙盒、实时快照与写入。`server.py:20–95` 仅监听回环地址，按操作白名单桥接 Unix socket，不改 Rust、QML 或 IPC 协议。
- 对照 `ui/inir-plugin/Panel.qml:176,319`、`components/DualOrb.qml:82` 和 `components/Modes.js:4–11`，在 `styles/tokens.css:1–18` 和 `js/widgets/dual-orb.js:12` 重建石墨底、香槟色、协议宝石、重叠双球、电量弧及直连环点。交互图由 `js/widgets/curves.js:93` 重绘。
- Live 可实际写入硬件快捷项、A2H、音频路由等。曲线、映射、触控和规则编辑属于设计预览，不将实验草稿写入真实方案。未用实体手柄、真实 Steam Deck、Niri 会话或真实音频链路验收。

## 验证

`python3 -m py_compile ui/web-lab/server.py ui/web-lab/verify_studio.py` 和各 JS 模块 `node --check` 通过。

`verify_studio.py:17–31,122–161,182–303,322–333`：23 条路由分别在中文 1440 × 900、英文 1280 × 800 下检查。未发现未捕获的 JS 异常、加载失败、意外水平溢出或 QAM 纵向滚动。另用 CDP 指针事件拖动三类曲线和手柄部件，测试长按轮盘、模拟 Gamepad、跨布局同步、抽屉、Edge + BT 长标签。检查截图时发现并修复了长方案名在天际栏换行过多的问题。

```text
$ python3 ui/web-lab/verify_studio.py
PASS HTTP: 18 assets, ping, RPC (mock=False)
Chrome/158.0.8127.107 --headless=new
Views: 46/46
PASS interactions: shared state, drag, sync, navigation, gamepad, radial, drawers, Edge/BT

$ python3 ui/web-lab/verify_studio.py --mock dualfusiond
PASS HTTP: 18 assets, ping, RPC (mock=True)
Chrome/158.0.8127.107 --headless=new
Views: 46/46
PASS interactions: shared state, drag, sync, navigation, gamepad, radial, drawers, Edge/BT, mock Live IPC
```

第二轮使用独立临时 XDG 目录中的 `dualfusiond --mock`，从浏览器修改协议与 A2H 后经 `get_state` 回读确认，再切回沙盒。两种验证均使用临时端口，不操作当前桌面守护进程。
