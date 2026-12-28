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

@media (max-width: 860px) {
  .df-app { grid-template-columns: 184px minmax(0, 1fr); }
  .df-grid { grid-template-columns: 1fr; }
  .df-grid-5 { grid-template-columns: repeat(3, minmax(0, 1fr)); }
  .df-remap-grid { grid-template-columns: repeat(2, minmax(0, 1fr)); }
  .df-padmap-body { grid-template-columns: 1fr; }
}
`;
