export const styles = `
.df-app {
  --gold: #DDB898;
  --gold-ink: #16181D;
  --gold-soft: #ddb8981c;
  --gold-mid: #ddb89836;
  --gold-border: #ddb89878;
  --app-bg: linear-gradient(155deg, #161b26, #0f121a);
  --rail-bg: #10141ef2;
  --card-bg: #1b202cd6;
  --base-font: 13.5px;
  --muted: #9BA3B4;
  --line: #ffffff14;
  display: grid;
  grid-template-columns: 228px minmax(0, 1fr);
  width: 100%;
  height: 100vh;
  background: var(--app-bg);
  color: #F5F3F0;
  font-size: var(--base-font);
  font-variant-numeric: tabular-nums;
  line-height: 1.38;
  user-select: none;
}
.df-app, .df-app * { box-sizing: border-box; }

/* Left sidebar rail */
.df-rail {
  display: flex;
  flex-direction: column;
  gap: 14px;
  padding: 16px 13px;
  background: var(--rail-bg);
  border-right: 1px solid var(--line);
  min-height: 0;
}
.df-brand {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 2px 4px 10px;
  border-bottom: 1px solid var(--line);
}
.df-brand-title { font-size: 16px; font-weight: 700; letter-spacing: .01em; }
.df-brand-sub { font-size: 11px; color: var(--muted); }
.df-nav {
  display: flex;
  flex-direction: column;
  gap: 5px;
  flex: 1 1 auto;
  overflow-y: auto;
}
.df-nav button {
  display: flex;
  align-items: center;
  gap: 10px;
  width: 100%;
  padding: 9px 11px;
  border-radius: 10px;
  border: 1px solid transparent;
  background: transparent;
  color: #CDD3E0;
  font: inherit;
  font-weight: 550;
  text-align: left;
  cursor: pointer;
  transition: background .14s, border-color .14s, color .14s;
}
.df-nav button:hover { background: #ffffff0e; color: #FFF8EE; }
.df-nav button.df-nav-active {
  background: var(--gold-soft);
  border-color: var(--gold-border);
  color: var(--gold);
  font-weight: 650;
}
.df-nav button svg { width: 16px; height: 16px; flex: none; opacity: .9; }
.df-rail-footer {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding-top: 10px;
  border-top: 1px solid var(--line);
}
.df-rail-status {
  display: flex;
  flex-direction: column;
  gap: 3px;
  padding: 9px 10px;
  border-radius: 11px;
  background: #ffffff08;
  border: 1px solid var(--line);
  font-size: 12px;
}
.df-rail-status-top { display: flex; align-items: center; gap: 6px; font-weight: 600; }
.df-dot { display: inline-block; width: 8px; height: 8px; border-radius: 50%; flex: none; }
.df-rail-status small { color: var(--muted); font-size: 11px; }

/* Main workspace */
.df-workspace {
  display: flex;
  flex-direction: column;
  min-width: 0;
  min-height: 0;
}
.df-topbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 14px 22px 12px;
  border-bottom: 1px solid var(--line);
}
.df-topbar h1 { margin: 0; font-size: 17px; font-weight: 700; color: #FFF8EE; }
.df-topbar-right { display: flex; align-items: center; gap: 8px; }
.df-chip {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 5px 10px;
  border-radius: 99px;
  background: #ffffff0c;
  border: 1px solid var(--line);
  font-size: 12px;
  color: #DCE1EC;
}
.df-main {
  flex: 1 1 auto;
  overflow-y: auto;
  padding: 16px 22px 24px;
  display: flex;
  flex-direction: column;
  gap: 14px;
}
.df-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 14px; align-items: stretch; }
.df-grid-3 { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 10px; }
.df-grid-5 { display: grid; grid-template-columns: repeat(5, minmax(0, 1fr)); gap: 8px; }
.df-grid-6 { display: grid; grid-template-columns: repeat(6, minmax(0, 1fr)); gap: 6px; }
.df-card {
  display: flex;
  flex-direction: column;
  gap: 11px;
  min-width: 0;
  padding: 15px 16px;
  border-radius: 14px;
  border: 1px solid var(--line);
  background: var(--card-bg);
}
.df-card h2 {
  margin: 0;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  font-size: 14.5px;
  color: var(--gold);
  padding-bottom: 8px;
  border-bottom: 1px solid #ffffff0e;
}
.df-card h2 small { font-size: 11.5px; font-weight: 450; color: var(--muted); }
.df-card small, .df-muted { color: var(--muted); font-size: 12px; }
.df-alert { color: #FFB180; font-size: 12px; }

/* Buttons & switches */
.df-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  min-height: 36px;
  padding: 6px 12px;
  border-radius: 10px;
  border: 1px solid #ffffff1a;
  background: #ffffff0c;
  color: #F5F3F0;
  font: inherit;
  font-weight: 550;
  cursor: pointer;
  transition: background .14s, border-color .14s, transform .06s;
}
.df-btn:hover:not(:disabled) { background: #ffffff18; border-color: #ffffff2a; }
.df-btn:active:not(:disabled) { transform: translateY(1px); }
.df-btn:disabled { opacity: .42; cursor: not-allowed; }
.df-btn.df-primary {
  background: var(--gold);
  color: var(--gold-ink);
  border-color: var(--gold);
  font-weight: 700;
}
.df-btn.df-primary:hover:not(:disabled) { filter: brightness(1.06); }
.df-btn.df-danger { border-color: #ef444455; color: #fca5a5; }
.df-btn.df-danger:hover:not(:disabled) { background: #ef444422; }
.df-btn.df-active {
  background: var(--gold-soft);
  border-color: var(--gold);
  color: #FFF0DC;
}

.df-switch {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  width: 100%;
  min-height: 40px;
  padding: 7px 10px;
  border-radius: 10px;
  border: 1px solid #ffffff12;
  background: #131722b0;
  color: #F5F3F0;
  font: inherit;
  text-align: left;
  cursor: pointer;
  transition: background .14s, border-color .14s;
}
.df-switch:hover:not(:disabled) { background: #ffffff12; border-color: #ffffff24; }
.df-switch:disabled { opacity: .45; cursor: not-allowed; }
.df-switch-text { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 2px; }
.df-switch-text small { color: var(--muted); font-size: 11.5px; }
.df-toggle {
  position: relative;
  flex: none;
  width: 34px;
  height: 19px;
  border-radius: 99px;
  background: #464c5c;
  transition: background .14s;
}
.df-toggle::after {
  content: "";
  position: absolute;
  top: 2.5px;
  left: 2.5px;
  width: 14px;
  height: 14px;
  border-radius: 50%;
  background: #fff;
  transition: transform .14s;
}
.df-toggle[data-on=true] { background: var(--gold); }
.df-toggle[data-on=true]::after { transform: translateX(15px); background: var(--gold-ink); }

/* Choice & select */
.df-field {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  min-height: 36px;
}
.df-field > span { color: #D8DCE7; font-size: 13px; }
.df-select, .df-input {
  min-width: 150px;
  max-width: 240px;
  flex: 1;
  height: 34px;
  padding: 0 10px;
  border-radius: 9px;
  border: 1px solid #ffffff1e;
  background: #111520;
  color: #F5F3F0;
  font: inherit;
  outline: none;
}
.df-select:focus, .df-input:focus { border-color: var(--gold); box-shadow: 0 0 0 2px var(--gold-mid); }
.df-select option { background: #141822; color: #F5F3F0; }

/* Custom range slider */
.df-slider {
  display: flex;
  flex-direction: column;
  gap: 5px;
  padding: 7px 10px;
  border-radius: 10px;
  background: #131722a8;
  border: 1px solid #ffffff0f;
}
.df-slider-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  font-size: 12.5px;
}
.df-slider-head b { color: var(--gold); font-weight: 650; }
.df-slider input[type=range] {
  width: 100%;
  height: 5px;
  appearance: none;
  background: #2c3345;
  border-radius: 99px;
  outline: none;
  cursor: pointer;
}
.df-slider input[type=range]::-webkit-slider-thumb {
  appearance: none;
  width: 15px;
  height: 15px;
  border-radius: 50%;
  background: var(--gold);
  border: 2px solid #FFF8EE;
  box-shadow: 0 1px 4px #0008;
}

/* Header DualOrb */
.df-hero {
  display: grid;
  grid-template-columns: 112px minmax(0, 1fr) auto;
  align-items: center;
  gap: 16px;
}
.df-hero svg { width: 108px; height: auto; display: block; }
.df-hero-meta { display: flex; flex-direction: column; gap: 4px; min-width: 0; }
.df-hero-meta strong { font-size: 16px; }
.df-pills { display: flex; flex-wrap: wrap; gap: 6px; margin-top: 2px; }
.df-pills span {
  background: #ffffff10;
  padding: 3px 9px;
  border-radius: 99px;
  color: #D5D7E0;
  font-size: 11.5px;
}

/* Lightbar swatches */
.df-swatch-btn {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 4px;
  padding: 7px 4px;
  border-radius: 9px;
  border: 1px solid #ffffff16;
  background: #ffffff0a;
  color: #E2E6F0;
  font: inherit;
  font-size: 11.5px;
  cursor: pointer;
}
.df-swatch-btn:hover { background: #ffffff15; }
.df-swatch-btn.df-active { border-color: var(--gold); background: var(--gold-soft); color: #FFF0DC; }
.df-swatch-dot { width: 13px; height: 13px; border-radius: 50%; border: 1px solid #ffffff38; }

/* Curves & ControllerMap */
.df-graph { display: flex; flex-direction: column; gap: 6px; }
.df-graph > div { display: flex; justify-content: space-between; font-size: 12px; color: var(--muted); }
.df-graph b { color: var(--gold); }
.df-graph svg {
  display: block;
  width: 100%;
  height: 156px;
  border-radius: 10px;
  background: linear-gradient(#ffffff0c 1px, transparent 1px), linear-gradient(90deg, #ffffff0c 1px, transparent 1px), #11141ce8;
  background-size: 10% 25%;
  border: 1px solid #ffffff10;
}
.df-padmap-body { display: grid; grid-template-columns: minmax(0, 1fr) 210px; align-items: center; gap: 18px; }
.df-padmap-body svg { display: block; width: 100%; max-width: 460px; height: auto; margin: 0 auto; }
.df-readout {
  display: flex;
  flex-direction: column;
  gap: 7px;
  padding: 12px 13px;
  border-radius: 11px;
  background: #121620e0;
  border: 1px solid #ffffff10;
  font: 12.5px ui-monospace, monospace;
  color: var(--muted);
}
.df-readout > div { display: flex; justify-content: space-between; gap: 8px; }
.df-readout b { color: var(--gold); }

/* Stats & remap */
.df-stat-strip { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 9px; }
.df-stat-strip > div {
  display: flex;
  flex-direction: column;
  gap: 3px;
  padding: 9px 11px;
  border-radius: 10px;
  background: #121620e0;
  border: 1px solid #ffffff10;
}
.df-stat-strip span { font-size: 11.5px; color: var(--muted); }
.df-stat-strip b { font: 700 15px ui-monospace, monospace; color: #FFF8EE; }
.df-remap-grid { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 8px; }
.df-remap-cell {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 6px 9px;
  border-radius: 9px;
  background: #131722a8;
  border: 1px solid #ffffff0f;
}
.df-remap-cell span { font-weight: 600; font-size: 12.5px; min-width: 54px; }
.df-remap-cell select { min-width: 0; max-width: none; height: 30px; font-size: 12px; }
.df-codebox {
  margin: 0;
  padding: 10px 12px;
  border-radius: 10px;
  background: #0e1118;
  border: 1px solid #ffffff10;
  font: 11.5px/1.45 ui-monospace, monospace;
  color: #CED6E6;
  max-height: 220px;
  overflow: auto;
  user-select: text;
  white-space: pre-wrap;
  word-break: break-word;
}
.df-checks { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 7px; font-size: 12.5px; }

/* Offline splash */
.df-offline {
  margin: auto;
  max-width: 440px;
  text-align: center;
  align-items: center;
}

/* Toasts */
.df-toasts {
  position: fixed;
  right: 18px;
  bottom: 18px;
  display: flex;
  flex-direction: column;
  gap: 8px;
  z-index: 99;
  pointer-events: none;
}
.df-toast {
  padding: 9px 14px;
  border-radius: 10px;
  background: #191e2cf0;
  border: 1px solid var(--gold-border);
  color: #FFF8EE;
  font-size: 12.5px;
  box-shadow: 0 8px 24px #00000066;
}
.df-toast.df-toast-err { border-color: #ef444499; color: #fecaca; }

/* Win11 DualFusion Fluent 2 Compact Flyout (396 x 524 px) */
:root, html, body, .wf-root { color-scheme: dark; }
.wf-root {
  display: block !important;
  width: 100%;
  height: 100vh;
  background: #202022 !important;
  --card-bg: #29292B;
  --line: #ffffff12;
  --muted: #A1A1AA;
  overflow: hidden;
  border: 1px solid #ffffff16;
}
.wf-shell {
  position: relative;
  display: flex;
  flex-direction: column;
  width: 100%;
  height: 100%;
  padding: 12px 16px 10px;
  gap: 8px;
  overflow: hidden;
  background: #202022;
}
.wf-bloom {
  position: absolute;
  inset: 0 0 auto 0;
  height: 210px;
  background: radial-gradient(ellipse at 48% 36%, color-mix(in srgb, var(--mode-color, #4B8BF5) 13%, transparent), transparent 72%);
  pointer-events: none;
  transition: background .25s ease;
}
.wf-head {
  position: relative;
  z-index: 5;
  display: flex;
  align-items: center;
  justify-content: space-between;
  min-height: 32px;
  cursor: grab;
}
.wf-head:active { cursor: grabbing; }
.wf-profile-wrap { position: relative; }
.wf-profile-btn {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  padding: 4px 8px 4px 4px;
  border-radius: 8px;
  border: 1px solid transparent;
  background: transparent;
  color: #F4F4F5;
  font: inherit;
  cursor: pointer;
}
.wf-profile-btn:hover { background: #ffffff0c; }
.wf-swatch-dot { width: 10px; height: 10px; border-radius: 50%; flex: none; }
.wf-swatch-ring {
  width: 12px;
  height: 12px;
  border-radius: 50%;
  border: 2px solid;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex: none;
}
.wf-swatch-ring span { width: 4px; height: 4px; border-radius: 50%; }
.wf-profile-name { font-size: 13.5px; font-weight: 650; }
.wf-profile-auto { font-size: 12px; color: #A1A1AA; }
.wf-dropdown {
  position: absolute;
  top: 34px;
  left: 0;
  min-width: 176px;
  padding: 5px;
  border-radius: 10px;
  background: #2B2B2E;
  border: 1px solid #ffffff1c;
  box-shadow: 0 12px 30px #00000080;
  display: flex;
  flex-direction: column;
  gap: 2px;
  z-index: 20;
}
.wf-drop-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 7px 10px;
  border-radius: 7px;
  border: none;
  background: transparent;
  color: #F4F4F5;
  font: inherit;
  font-size: 12.5px;
  text-align: left;
  cursor: pointer;
}
.wf-drop-item:hover { background: #ffffff12; }
.wf-drop-active { color: var(--gold); font-weight: 650; }
.wf-drop-sep { height: 1px; background: #ffffff12; margin: 3px 4px; }

.wf-head-btns, .wf-mini-icons, .wf-foot-btns { display: flex; align-items: center; gap: 4px; }
.wf-iconbtn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 30px;
  height: 30px;
  border-radius: 7px;
  border: 1px solid transparent;
  background: transparent;
  color: #D4D4D8;
  cursor: pointer;
  transition: background .12s, color .12s, border-color .12s;
}
.wf-iconbtn svg { width: 15px; height: 15px; }
.wf-iconbtn:hover:not(:disabled) { background: #ffffff12; color: #FFFFFF; }
.wf-iconbtn:disabled { opacity: .4; cursor: not-allowed; }
.wf-iconbtn-on { background: #ffffff16; border-color: #ffffff1c; color: #FFFFFF; }
.wf-iconbtn-warn { background: #f59e0b24; border-color: #f59e0b66; color: #FBBF24; }

/* Hero Dual-Orb (dead-centered) + Right-Side Curved Protocol Rail */
.wf-hero {
  position: relative;
  z-index: 2;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 2px 0 0;
  min-height: 146px;
}
.wf-orb-stage {
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
}
.wf-rail {
  position: absolute;
  right: -4px;
  top: 50%;
  transform: translateY(-50%);
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 3px;
  width: 96px;
}
.wf-rail-btn {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  height: 26px;
  padding: 0 10px 0 7px;
  border-radius: 99px;
  border: none;
  background: transparent;
  color: #B4B4BC;
  font: inherit;
  font-size: 12px;
  font-weight: 500;
  cursor: pointer;
  transition: background .14s, color .14s, transform .12s;
}
.wf-rail-btn:hover:not(:disabled) { background: #ffffff10; color: #F4F4F5; transform: translateX(-2px); }
.wf-rail-btn:disabled { opacity: .4; cursor: not-allowed; }
.wf-rail-active { font-weight: 650; }
.wf-rail-dot { width: 11px; height: 11px; border-radius: 50%; flex: none; }
.wf-rail-ring {
  width: 11px;
  height: 11px;
  border-radius: 50%;
  border: 2px solid;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex: none;
}
.wf-rail-ring span { width: 3.5px; height: 3.5px; border-radius: 50%; }

/* Mode Readout & Telemetry Strip */
.wf-readout {
  position: relative;
  z-index: 2;
  display: flex;
  align-items: baseline;
  justify-content: center;
  gap: 7px;
  font-size: 15px;
  margin-top: -2px;
}
.wf-arrow { color: #71717A; font-size: 13px; }
.wf-telemetry {
  position: relative;
  z-index: 2;
  display: flex;
  align-items: center;
  justify-content: space-between;
  min-height: 28px;
  padding: 2px 0;
}
.wf-telemetry-center { justify-content: center; }
.wf-tele-left {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  font-size: 12.5px;
  color: #D4D4D8;
}
.wf-tele-dot { width: 6px; height: 6px; border-radius: 50%; }
.wf-bolt {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border: none;
  background: transparent;
  color: #71717A;
  padding: 3px 5px;
  border-radius: 6px;
  cursor: pointer;
  transition: color .14s, background .14s;
}
.wf-bolt:hover:not(:disabled) { background: #ffffff12; color: #FDE68A; }
.wf-bolt-on { color: var(--gold); filter: drop-shadow(0 0 5px var(--gold-border)); }
.wf-shield {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  height: 28px;
  padding: 0 11px;
  border-radius: 7px;
  border: 1px solid #ffffff1c;
  background: #2C2C2F;
  color: #D4D4D8;
  font: inherit;
  font-size: 12px;
  font-weight: 550;
  cursor: pointer;
  transition: background .14s, color .14s, border-color .14s;
}
.wf-shield:hover:not(:disabled) { background: #36363A; }
.wf-shield-on {
  background: var(--gold);
  border-color: var(--gold);
  color: #18181B;
  font-weight: 650;
}
.wf-shield-on:hover:not(:disabled) { filter: brightness(1.06); }

.wf-divider { height: 1px; background: #ffffff12; flex: none; }

/* Adaptive Controls */
.wf-controls {
  display: flex;
  flex-direction: column;
  gap: 11px;
  padding: 4px 0;
  flex: 1 1 auto;
  justify-content: center;
}
.wf-direct-status {
  display: flex;
  align-items: center;
  justify-content: space-between;
  min-height: 28px;
}
.wf-direct-ready { display: inline-flex; align-items: center; gap: 8px; font-size: 13px; color: #E4E4E7; }
.wf-ready-dot { width: 8px; height: 8px; border-radius: 50%; }
.wf-slider-row {
  display: flex;
  align-items: center;
  gap: 10px;
  min-height: 28px;
}
.wf-row-label { font-size: 13px; color: #E4E4E7; white-space: nowrap; }
.wf-range {
  flex: 1 1 auto;
  min-width: 0;
  -webkit-appearance: none;
  appearance: none;
  background: #3F3F46;
  height: 4px;
  border-radius: 99px;
  margin: 0;
  outline: none;
  cursor: pointer;
}
.wf-range::-webkit-slider-thumb {
  -webkit-appearance: none;
  appearance: none;
  width: 14px;
  height: 14px;
  border-radius: 50%;
  background: var(--gold);
  border: 2px solid #202022;
  box-shadow: 0 0 0 1px var(--gold-border);
  cursor: pointer;
}
.wf-row-val {
  min-width: 36px;
  text-align: right;
  font-size: 12.5px;
  font-weight: 600;
  color: #F4F4F5;
}
.wf-val-btn {
  min-width: 36px;
  padding: 2px 4px;
  border-radius: 6px;
  border: none;
  background: transparent;
  color: #F4F4F5;
  font: inherit;
  font-size: 12.5px;
  font-weight: 600;
  text-align: right;
  cursor: pointer;
}
.wf-val-btn:hover { background: #ffffff10; color: var(--gold); }
.wf-follow-pill {
  height: 26px;
  padding: 0 10px;
  border-radius: 6px;
  border: 1px solid #ffffff1a;
  background: #2C2C2F;
  color: #D4D4D8;
  font: inherit;
  font-size: 12px;
  font-weight: 550;
  cursor: pointer;
  white-space: nowrap;
}
.wf-follow-on {
  background: var(--gold);
  border-color: var(--gold);
  color: #18181B;
  font-weight: 650;
}
.wf-toggle-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  min-height: 28px;
}
.wf-toggle-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 8px;
}
.wf-toggle-chip {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
  min-height: 32px;
  padding: 0 10px;
  border-radius: 8px;
  background: #29292B;
  border: 1px solid #ffffff10;
  font-size: 12.5px;
  color: #E4E4E7;
}
/* Custom dark FluentSelect (replaces native GTK/WebKitGTK white <select> popups) */
.wf-select-wrap {
  position: relative;
  flex: 1 1 auto;
  min-width: 120px;
  max-width: 186px;
}
.wf-select-btn {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
  width: 100%;
  height: 32px;
  padding: 0 10px;
  border-radius: 8px;
  border: 1px solid #ffffff1c;
  background: #323236;
  color: #F4F4F5;
  font: inherit;
  font-size: 12.5px;
  text-align: left;
  cursor: pointer;
  transition: background .12s, border-color .12s;
}
.wf-select-btn:hover { background: #3A3A40; border-color: #ffffff2e; }
.wf-select-open { border-color: var(--gold); box-shadow: 0 0 0 2px var(--gold-mid); }
.wf-select-label { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.wf-select-menu {
  position: absolute;
  top: calc(100% + 4px);
  right: 0;
  min-width: 100%;
  max-height: 210px;
  overflow-y: auto;
  padding: 4px;
  border-radius: 9px;
  background: #2B2B2F;
  border: 1px solid #ffffff22;
  box-shadow: 0 10px 28px #00000099;
  display: flex;
  flex-direction: column;
  gap: 2px;
  z-index: 40;
  scrollbar-width: thin;
  scrollbar-color: #ffffff28 transparent;
}
.wf-select-up { top: auto; bottom: calc(100% + 4px); }
.wf-select-opt {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  width: 100%;
  padding: 6px 9px;
  border-radius: 6px;
  border: none;
  background: transparent;
  color: #F4F4F5;
  font: inherit;
  font-size: 12.5px;
  text-align: left;
  cursor: pointer;
  white-space: nowrap;
}
.wf-select-opt:hover { background: #ffffff14; }
.wf-select-opt-on { background: var(--gold-soft); color: var(--gold); font-weight: 650; }
.wf-select-check { font-size: 12px; color: var(--gold); }
.wf-switch {
  position: relative;
  width: 40px;
  height: 20px;
  border-radius: 99px;
  border: 1px solid #ffffff44;
  background: transparent;
  cursor: pointer;
  transition: background .15s, border-color .15s;
}
.wf-switch::after {
  content: "";
  position: absolute;
  top: 3px;
  left: 3px;
  width: 12px;
  height: 12px;
  border-radius: 50%;
  background: #D4D4D8;
  transition: transform .15s, background .15s;
}
.wf-switch-on { background: var(--gold); border-color: var(--gold); }
.wf-switch-on::after { transform: translateX(20px); background: #18181B; }

/* Entry Pills */
.wf-entries {
  display: grid;
  grid-template-columns: 1.15fr 1fr;
  gap: 8px;
}
.wf-entry {
  display: flex;
  align-items: center;
  gap: 7px;
  height: 36px;
  padding: 0 11px;
  border-radius: 8px;
  border: 1px solid #ffffff12;
  background: #29292B;
  color: #F4F4F5;
  font: inherit;
  font-size: 12.5px;
  font-weight: 550;
  cursor: pointer;
  transition: background .12s, border-color .12s;
}
.wf-entry:hover { background: #323236; border-color: #ffffff22; }
.wf-entry span:nth-child(2) { flex: 1 1 auto; text-align: left; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.wf-chev { color: #71717A; font-size: 15px; }

/* Footer */
.wf-foot {
  display: flex;
  align-items: center;
  justify-content: space-between;
  min-height: 30px;
}
.wf-sync {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  font-size: 12px;
  color: #A1A1AA;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.wf-sync-ok { color: #22C55E; font-weight: 700; }
.wf-sync-muted { color: #71717A; }

/* In-Place Subpages (matching dualfusion-settings.png!) */
.wf-subshell { padding: 12px 14px 10px; gap: 10px; }
.wf-subhead {
  display: flex;
  align-items: center;
  gap: 10px;
  cursor: grab;
}
.wf-subhead:active { cursor: grabbing; }
.wf-backbtn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 34px;
  height: 34px;
  border-radius: 8px;
  border: 1px solid #ffffff26;
  background: #29292B;
  color: #F4F4F5;
  cursor: pointer;
  flex: none;
}
.wf-backbtn:hover { background: #343438; border-color: var(--gold-border); color: var(--gold); }
.wf-subhead-titles { flex: 1 1 auto; min-width: 0; }
.wf-subhead-titles h1 { margin: 0; font-size: 15px; font-weight: 700; color: #F4F4F5; line-height: 1.25; }
.wf-subhead-titles small { display: block; font-size: 11.5px; color: #A1A1AA; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.wf-tabs {
  display: flex;
  align-items: center;
  gap: 16px;
  padding: 0 2px;
  border-bottom: 1px solid #ffffff10;
}
.wf-tab {
  position: relative;
  padding: 6px 2px 9px;
  border: none;
  background: transparent;
  color: #A1A1AA;
  font: inherit;
  font-size: 13px;
  font-weight: 500;
  cursor: pointer;
}
.wf-tab:hover { color: #F4F4F5; }
.wf-tab-on { color: #FFFFFF; font-weight: 650; }
.wf-tab-on::after {
  content: "";
  position: absolute;
  left: 50%;
  bottom: 0;
  width: 18px;
  height: 3px;
  transform: translateX(-50%);
  border-radius: 99px;
  background: var(--gold);
}
.wf-submain {
  flex: 1 1 auto;
  min-height: 0;
  overflow-y: auto;
  overflow-x: hidden;
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding-right: 4px;
  scrollbar-width: thin;
  scrollbar-color: #ffffff28 transparent;
}
.wf-submain::-webkit-scrollbar,
.df-codebox::-webkit-scrollbar { width: 5px; height: 5px; }
.wf-submain::-webkit-scrollbar-track,
.df-codebox::-webkit-scrollbar-track { background: transparent; }
.wf-submain::-webkit-scrollbar-thumb,
.df-codebox::-webkit-scrollbar-thumb { background: #ffffff26; border-radius: 99px; }
.wf-submain::-webkit-scrollbar-thumb:hover,
.df-codebox::-webkit-scrollbar-thumb:hover { background: #ffffff44; }

/* Dedicated Win11 Fluent 2 grouped settings rows & controls */
.wf-sec-label {
  font-size: 12px;
  font-weight: 600;
  color: #A1A1AA;
  padding: 2px 2px 0;
}
.wf-group {
  display: flex;
  flex-direction: column;
  gap: 9px;
  padding: 11px 12px;
  border-radius: 10px;
  background: var(--card-bg, #29292B);
  border: 1px solid #ffffff10;
}
.wf-srow {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  font-size: 12.5px;
  color: #E4E4E7;
  padding: 2px 0;
}
.wf-accent-grid { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 7px; }
.wf-accent-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  height: 34px;
  padding: 0 8px;
  border-radius: 8px;
  border: 1px solid #ffffff14;
  background: #323236;
  color: #E4E4E7;
  font: inherit;
  font-size: 12px;
  cursor: pointer;
}
.wf-accent-btn:hover { background: #3A3A3F; }
.wf-accent-on { border-color: var(--gold); background: var(--gold-soft); color: var(--gold); font-weight: 650; }
.wf-accent-swatch { width: 12px; height: 12px; border-radius: 50%; border: 1px solid #ffffff30; flex: none; }
.wf-metric-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 7px; }
.wf-metric {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 8px 10px;
  border-radius: 8px;
  background: #202022;
  border: 1px solid #ffffff0c;
}
.wf-metric small { font-size: 11px; color: #A1A1AA; }
.wf-metric b { font-size: 14px; color: var(--gold); }
.wf-btnrow { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 8px; }
.wf-btnrow3 { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 7px; }

/* Harmonize reusable subtab cards with Win11 warm charcoal surface (zero navy-blue clash) */
.wf-submain .df-grid,
.wf-submain .df-grid-3,
.wf-submain .df-checks,
.wf-submain .df-padmap-body { grid-template-columns: 1fr !important; }
.wf-submain .df-grid-5 { grid-template-columns: repeat(3, minmax(0, 1fr)) !important; }
.wf-submain .df-grid-6 { grid-template-columns: repeat(3, minmax(0, 1fr)) !important; }
.wf-submain .df-remap-grid { grid-template-columns: 1fr !important; }
.wf-submain .df-card { padding: 12px; border-radius: 10px; background: var(--card-bg, #29292B); border-color: #ffffff10; gap: 9px; }
.wf-submain .df-slider,
.wf-submain .df-switch,
.wf-submain .df-remap-cell,
.wf-submain .df-padmap-stats,
.wf-submain .df-curve-svg {
  background: #202022 !important;
  border-color: #ffffff10 !important;
}
.wf-submain .df-select {
  background: #323236 !important;
  border-color: #ffffff1c !important;
  color: #F4F4F5 !important;
  max-width: 184px;
  min-width: 124px;
  height: 32px;
}
.wf-submain .df-btn {
  background: #323236;
  border-color: #ffffff18;
  min-height: 32px;
  font-size: 12.5px;
}
.wf-submain .df-btn:hover:not(:disabled) { background: #3C3C42; }
.wf-submain .df-primary { background: var(--gold); border-color: var(--gold); color: var(--gold-ink); }
.wf-submain .df-codebox { background: #1A1A1C; border-color: #ffffff12; }
.wf-submain .df-field { flex-wrap: nowrap; gap: 8px; font-size: 12.5px; }
.wf-submain .df-curve-wrap { flex-direction: column; }

@media (max-width: 860px) {
  .df-app { grid-template-columns: 184px minmax(0, 1fr); }
  .df-grid { grid-template-columns: 1fr; }
  .df-grid-5 { grid-template-columns: repeat(3, minmax(0, 1fr)); }
  .df-remap-grid { grid-template-columns: repeat(2, minmax(0, 1fr)); }
  .df-padmap-body { grid-template-columns: 1fr; }
}
`;
