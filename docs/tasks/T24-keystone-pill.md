# T24: Edition I — Keystone DualOrb Morphing Pill (`ui/web-lab/js/editions/keystone_pill.js`)

## User Vision
> "这样能不能去仿照我的 pill 块设计一个，正常就是那个两个圆圈然后鼠标或者什么移动到那里的时候展开"

Modeled directly after the user's own `clavis` Quickshell **Keystone Pill** (`Modules/Keystone/Styles/Pill/Pill.qml`, `KeystoneSurface.qml`, `Common/KeystoneMotion.qml`, `Hub/HubContent.qml`), combined with DualFusion's matte-graphite + warm champagne `#DDB898` + Tactile Jewel DualOrb DNA!

---

## Exact Keystone Pill Physics & Geometry (Matched to `clavis`)
- **Detached Floating Capsule**: `8px–12px` edge margin (`detached: true`), `border-radius = min(min(w, h) / 2, 24px)`, soft deep drop shadow (`0 8px 28px rgba(0,0,0,0.52)`), smoked `1px` edge border (`rgba(255,255,255,0.12)`), matte-graphite frosted glass (`#181A21e8` + `backdrop-filter: blur(22px)`).
- **Exact Keystone Motion Curves**:
  - **Expand (`500ms`)**: subtle elastic overshoot (`cubic-bezier(0.22, 1.04, 0.36, 1)`)
  - **Shrink (`360ms`)**: smooth deceleration (`cubic-bezier(0.16, 0.68, 0.36, 1)`)
  - **Hover / Toast Morph (`360ms`)**: crisp (`cubic-bezier(0.2, 0, 0, 1)`)
- **4-Edge Anchoring Switcher** (just like `clavis` `PersonalizationConfig.keystonePosition`! So the user can test placing DualFusion's Pill on **Top-Right**, **Top-Center**, **Bottom-Center**, **Left-Center**, or **Right-Center** alongside a subtle simulated `clavis` top-center clock pill `11:31` so they can see how DualFusion's Pill harmonizes with their real desktop!):
  - Query param `?edition=keystone_pill&pill=rest|peek|hub|toast&edge=top-right|top|bottom|left|right&hubtab=0..4`
  - **Default state on first load**: `pill=rest`, `edge=top-right` (with a crisp subtle floating edge selector bar at bottom-left of the simulated desktop letting the user test all 4 states `静息双球 / 悬停快控 / 展开大舱 / 瞬态通知` AND all 5 anchor positions `右上 / 顶中 / 底中 / 左中 / 右中`, plus real live mouse hover!).

---

## The 4 Seamless Morphing States of ONE Single Surface (`.kpill`)
**CRITICAL**: Do NOT destroy and replace DOM nodes on hover/collapse! Morph ONE persistent `.kpill` container smoothly in `width`, `height`, `border-radius`, and opacity crossfade (`pointerenter` / `pointerleave` with a gentle `260ms` leave grace timer so the mouse never accidentally drops the capsule, plus click-outside to close Hub!).

### State 0 · `rest` (静息双圆药丸 — `108px × 48px`, `border-radius: 24px`)
- **PURE, ULTRA-CLEAN**: Inside the floating capsule sit **ONLY the signature overlapping DualOrb two circles** (left cobalt/orchid input orb with 270° live battery arc + right output jewel orb with cutout rim & active protocol glyph) — **zero text clutter**!
- Subtle micro-hover breath (`+12px` width, `+4px` height, warm champagne border glow) immediately before/as it blooms into `peek`!
- Note: When docked to `left` or `right` edge, the resting pill can rotate/stack gracefully (`54px × 96px` vertical pill, mirroring `clavis` `sideCompactLayout`)!

### State 1 · `peek` (鼠标移入自动展开 · 悬停快控胶囊 — `560px × 192px`, `border-radius: 24px`)
- Moving the mouse onto the two-circle pill (or clicking/focusing it) smoothly blooms the **same pill** into a spacious, zero-crowding **Hover Quick-Control Capsule**:
  - **Left Column (`146px`)**: Full-size overlapping **DualOrb Venn** (click/scroll to switch protocol with rolling glyph & ripple, battery `%`, `DualSense → Direct` caption).
  - **Center Column (`270px`)**:
    - 5-Jewel horizontal protocol strip (`Xbox` / `直连` / `DS5` / `键鼠` / `DS4`)
    - Two crisp sliders: `震动强度` + `扬声器 (Auto)`
    - Live status chips: `USB · 1000 Hz` (clickable overclock) + `● 全局默认 ▾` profile selector
  - **Right Column (`110px`)**:
    - Warm champagne **`隐藏手柄 / 已隐藏`** toggle pill
    - **`Edge · 0DF2`** quick toggle + **`A2H 触觉`** toggle
    - Prominent **`展开大舱 ↘`** button (or clicking anywhere on the expand footer / pressing `Enter`) to morph into State 2 (`hub`)!
- Moving the mouse away from the `peek` capsule (when not pinned) smoothly shrinks it back to the tiny `108×48` two-circle pill after `280ms`!

### State 2 · `hub` (点击展开 · Keystone 全功能大舱 — `920px × 580px`, `border-radius: 24px`)
- Directly inspired by `clavis` `HubContent.qml`:
  - **Top Hub Tab Bar (`62px` height)**: Mini DualOrb badge on left, 5 clean Keystone-style `TabBtn` pills (`01 解剖总览` · `02 扳机与Xbox冲击` · `03 摇杆与体感` · `04 映射与背键` · `05 4ch音频与47B`), plus `固定/收起` (`×`) button on right (`Esc` or click outside shrinks smoothly back to the `108×48` two-circle pill!).
  - **Spacious 2-Column Content Body (`~490px` height)** reusing our interactive widgets (`controller-svg.js`, `curves.js`, `panels.js`, `output47.js`), PLUS a live toggle for **Xbox Series 0B13 冲击扳机 + 强度滑杆** inside Tab 2 so T23 is showcased too!

### State 3 · `toast` (瞬态动作药丸 — `320px × 56px`, `border-radius: 28px`, mirroring `clavis` `audioRecordingWidth: 320, Height: 56`)
- Triggered when switching modes via hotkey / radial wheel / toggling mute while resting (and testable via the stage's `瞬态通知预览` button): the tiny two-circle pill briefly expands horizontally to `320×56`, showing the DualOrb on the left + `"虚拟 DS5 · 1000 Hz"` / `"麦克风已静音"` + champagne live activity bar on the right, then smoothly collapses back to the two circles!

---

## Studio Integration & Verification
1. Register `keystone_pill` in `ui/web-lab/js/main.js` as **Tab `I 灵动药丸` / `I Pill`** right alongside A–H + Classic in the top Studio Switcher Bar (ensure all 10 tabs stay cleanly on one single row at `1440px` and `1600px` in both Chinese and English!).
2. Keep `ui/web-lab/styles/instruments.css` (or add a clean section in it) defining `.kpill` morph transitions, 4-edge positioning, and simulated `clavis` top-center clock pill (`11 : 31`) on the desktop backdrop so the visual harmony is unmistakable!
3. Extend `ui/web-lab/verify_studio.py` to test:
   - `keystone_pill&pill=rest&edge=top-right`
   - `keystone_pill&pill=peek&edge=top-right`
   - `keystone_pill&pill=hub&edge=top-right&hubtab=0` and `hubtab=1`
   - `keystone_pill&pill=toast&edge=top`
   - `keystone_pill&pill=rest&edge=right` (vertical side pill!)
   - Interactive CDP pointer test: hover over `.kpill` in `rest` -> verify it morphs to `peek` (`width > 500`), click expand -> verify it morphs to `hub` (`width > 860`), press `Escape` -> verify it collapses back to `rest` (`width < 130`)!
   - Save screenshots to `/tmp/t24-final` (for both `zh` and `en`) and verify zero JS errors & zero overflow across ALL 10 editions!
4. Write concise summary to `docs/tasks/T24-report.md`.
