# T30 — SteamOS Decky 插件全量中英双语（跟随 `app_settings.language`）

## 背景
`ui/steamos-decky/src/components/AppSettingsPanel.tsx` 里已有 `language` 设置项（`system` / `zh_cn` / `en`），但 Decky 插件各个组件里的 UI 文案目前都是硬编码英文，导致在 `language: "zh_cn"` 下仍然全英文显示。

## 目标
为 `ui/steamos-decky/src/` 接入简洁、零冗余、与 NixOS iNiR 插件风格一致的中英双语支持：
1. 新增轻量 `src/i18n.ts`：
   - 导出 `LangContext` / `useLang()`（返回 `t(zh: string, en: string): string` 与 `english: boolean`）。
   - 解析规则与 `DualFusionService.qml` 完全一致：
     - `language === "en"` → 英文
     - `language === "zh_cn"` → 简体中文
     - `language === "system"`（或未加载完成前）→ 检测 `navigator.language`（非 `zh` 开头才英文；默认中文优先或随浏览器中文环境显示中文）。
   - 在 `QuickAccess`（`src/index.tsx`）和 `DeckStudio`（`src/components/DeckStudio.tsx`）顶层订阅 `useSettings(snapshot?.state_revision)` 并通过 `<LangContext.Provider>` 向下提供，切语言后 QAM 与 Studio 立即同步刷新！
2. 覆盖 `ui/steamos-decky/src/` 下全部用户可见文案（含 `index.tsx`、`DeckStudio.tsx`、`DualOrbHeader.tsx`、`ModeSelector.tsx`、`Controls.tsx`、`AppSettingsPanel.tsx`、`TriggerPanel.tsx`、`AxesFeelPanel.tsx`、`BindingsPanel.tsx`、`HapticsAudioPanel.tsx`、`DiagnosticsModal.tsx`、`CurveGraph.tsx`、`NativeTriggerToggle.tsx`）：
   - 协议名保持简洁直观（`Direct` 标「原生直连」或「直连」，`Xbox`/`DS4`/`DS5` 保持通用名，`Keys` 标「键鼠」）。
   - 5 个工作台分组中文：`01 概览与方案`、`02 自适应扳机`、`03 摇杆与体感`、`04 映射与背键`、`05 蓝牙 4ch 与诊断`。
   - 底部手柄提示栏：`L1 / R1 切组`、`A 确认`、`B 返回快捷栏`、`X 硬件自检`、`Y 保存方案`。
   - 按钮、滑杆、下拉选项、确认弹窗、空态/离线提示、USB 1000Hz 状态文案（`⚡ 1000Hz 已开` / `⚡ 超频 1000Hz`）全部中英双语，注意中文文案紧凑不换行溢出！
   - 保留 `main.py` 与所有 RPC 字段名/值不变。
3. 扩展 `ui/steamos-decky/tests/check-preview.mjs`：
   - 同时验证 `zh_cn` 与 `en` 两种语言下的 QAM + 5 组 `DeckStudio` 卡片页：0 console/pageerror、0 溢出、标题按语言正确切换。

## 必须通过的验证命令
1. `cd ui/steamos-decky && npm run build && node tests/check-bundle.mjs && python3 -m unittest tests/test_bridge.py && node tests/check-preview.mjs`
2. `cd /home/xy/projects/dualfusion-linux && packaging/steamos/test-sandbox.sh && nix flake check`

完成后在 `docs/tasks/T30-report.md` 写简明摘要。
