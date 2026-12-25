# T29 — SteamOS Decky 生产插件重构为 `S1 · 原生卡片盒` + 本机真实产物联调器

## 背景与参考
用户已从 5 套 SteamOS 设计方案中选定 **`S1 · 原生卡片盒 (Deck Cards)`**（参考 `/home/xy/projects/dualfusion-ui-lab/ui/web-lab/js/editions/steamos_cards.js` 与 `ui/web-lab/styles/instruments.css` 中 `/* S1 · roomy controller-first cards */` 段落的视觉比例、色值、卡片层次与左轨焦点风格）。

本次将 `S1 · 原生卡片盒` 正式落地到生产 Decky 插件 `/home/xy/projects/dualfusion-linux/ui/steamos-decky/`，同时提供一个轻量级的**本机真产物联调预览器**（`ui/steamos-decky/tests/live-preview.py`），直接加载编译后的真实 `dist/index.js` + 真实 `main.py` 后端直连本机 `dualfusiond`（方便用户在 NixOS 上零虚拟机实测真实 Decky 插件与真 DualSense）。

## 范围与改动要求

### 1. Decky 生产插件 UI 升级为 `S1 · 原生卡片盒`（`ui/steamos-decky/src/`）
保留 `main.py`、`bridge.ts`、`plugin.json`、`rollup.config.mjs` 的所有 RPC 契约与现有功能不减损，重点升级：
- **QAM (`src/index.tsx` + `src/styles.ts` + `src/components/Controls.tsx`)**：
  - 360px 卡片栈风格（黑曜石深色渐变 `#252936` → `#11131a`、香槟金 `#DDB898`、圆角卡片）。
  - 顶部 `DualOrbHeader` 英雄卡（型号、电量、轮询率、当前游戏/方案胶囊）。
  - 5 协议色珠行（`ModeSelector.tsx`）+ 震动/扬声器滑杆。
  - 2×2 卡片磁贴开关（隐藏物理 / USB 1000Hz / 伪装 Edge 0DF2 / 桌面 A2H + Xbox 0B13 冲击扳机），其中 `UsbPolling` 开关保持状态优先、准确展示 `oc_module_loaded` / `active_module_jspoll` 与实测 Hz。
  - 底部醒目香槟金主按钮 `Open Card Studio` + `Save Foreground Profile` + 长按静音键轮盘提示。
- **全屏卡片工作台 (`src/components/DeckStudio.tsx` + `src/styles.ts` + `src/components/CurveGraph.tsx`)**：
  - 1280×800（自适应缩放）**左纵轨 + 右卡片工作区 + 底手柄提示栏**（完整 S1 架构）：
    - **左侧纵轨**（约 `248px` / `clamp(210px, 19.5vw, 268px)`，`#1c202a`，右分隔线）：顶部纵向居中 `DualOrb` 身份信息（型号/连接/电量/Hz）；中间 5 个大号 SteamOS 焦点导航项（`01 Overview & Profiles`、`02 Adaptive Triggers`、`03 Sticks & Gyro`、`04 Bindings & Paddles`、`05 BT 4ch & Diagnostics`），选中项为香槟金实心底 `#DDB898` + 深墨色文字；底部 `Close Studio` 快捷按钮。
    - **右侧卡片工作区**（顶部微光渐变 `radial-gradient(ellipse at top right, #2e3545, transparent 75%)`）：
      - 顶部栏显示当前分类大标题 + `L1 / R1` 切组提示。
      - 所有卡片采用 S1 大圆角卡片语言（`linear-gradient(155deg, #292e3a, #1b1f29)`、细描边 `#ffffff18`，`:hover` / `:focus-within` 亮起香槟金描边与柔和阴影）。
      - `02 Adaptive Triggers` 与 `03 Sticks & Gyro`：并排 `L2 | R2` 和 `L | R` 卡片，`CurveGraph.tsx` 升级为 S1 细网格深底 + 香槟金曲线 + 淡填充 + 实时移动光点/游标（数据来自 `api.axes`），下方工具条卡片包含 Xbox `0B13` 冲击扳机、覆盖原生、同步、脉冲测试 / 交换摇杆与陀螺仪。
      - `01` / `04` / `05` 均采用清爽的双卡布局，零拥挤、不裁切。
    - **底部提示栏**（`#0e1016` 深色底条）：`L1 / R1 Switch Group`、`A Select`、`B Back to QAM`、`X Test Pulse`、`Y Save Profile`。
  - 完整手柄与键盘导航：`GamepadButton.BUMPER_LEFT/RIGHT`、`Q/E`、方向键、`onCancel`、`onSecondaryButton`、`onOptionsButton`。
  - 保持 `Direct` 模式下不隐藏灯条/扳机，在相应需要虚拟模式的区域提供清晰轻量提示（不增加冗余）。

### 2. 本机真实产物联调器（`ui/steamos-decky/tests/live-preview.py`）
- 仅使用 Python 标准库，默认监听 `127.0.0.1:18451`（支持 `--port` 与 `--socket`）。
- 加载**真实编译出来的 `ui/steamos-decky/dist/index.js`**，并引入 `ui/steamos-decky/main.py` 的真实 `Plugin` 类将 `@decky/api` 的 `callable(...)` 调用转发给本机真实 `dualfusiond`（或自定义 socket）！
- 前端页面内提供极简 `@decky/api` 与 `@decky/ui` 运行时垫片（使用本地 `node_modules/react` + `node_modules/react-dom` 提供的 UMD/ESM 或最小兼容挂载，**零外部 CDN**），模拟 1280×800 SteamOS Gaming Mode 画面 + 右侧 360px QAM 抽屉 + 全屏 `DeckStudio` 弹窗，并支持浏览器 WebGamepad（`L1/R1`、`B`、`X`、`Y`），让用户拿真实 DualSense 直接点真实 Decky 生产插件！
- 确认 `packaging/steamos/build-release-tarball.sh` 和 `nix/package.nix` 不会把 `tests/` 打进发布包。

## 必须通过的验证命令
在 `/home/xy/projects/dualfusion-linux` 根目录运行：
1. `cd ui/steamos-decky && npm run build && node tests/check-bundle.mjs && python3 -m unittest tests/test_bridge.py`
2. 启动 `python3 ui/steamos-decky/tests/live-preview.py`（配合 `dualfusiond --mock` 临时 socket）并用 `google-chrome --headless=new` 验证：真实 `dist/index.js` 成功挂载、零 console/pageerror、QAM 与 5 个 `DeckStudio` 卡片页全部正常渲染且无溢出！
3. `packaging/steamos/test-sandbox.sh`
4. `nix flake check`

完成后将简明验证摘要写入 `docs/tasks/T29-report.md`。
