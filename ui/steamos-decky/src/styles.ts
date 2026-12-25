// Both surfaces can be mounted at once. Keep Steam's other dialogs untouched.
export const styles = `
.df {
  --gold: #DDB898;
  --gold-ink: #16181D;
  --gold-soft: #ddb8981c;
  --gold-mid: #ddb89836;
  --gold-border: #ddb89878;
  --panel-bg: linear-gradient(165deg, #1b202ce8, #11141cf0);
  --card-bg: #1e222ed4;
  --panel-blur: 22px;
  --drawer-font: 13.5px;
  --qam-font: 13.5px;
  --muted: #9BA3B4;
  --line: #ffffff14;
  --gap: 10px;
  background: #141720;
  color: #F5F3F0;
  font-variant-numeric: tabular-nums;
  line-height: 1.32;
}
.df, .df * { box-sizing: border-box; }
.df small { display: block; color: var(--muted); font-size: .84em; overflow-wrap: anywhere; }
.df [role=alert] { color: #FFB180; }
.df button, .df .df-switch {
  width: 100%; min-width: 0; min-height: 38px; margin: 0; padding: 7px 12px;
  font: inherit; font-weight: 550; line-height: 1.35; white-space: normal;
  background: #ffffff0c; border: 1px solid #ffffff1a; border-radius: 10px;
  color: inherit; box-shadow: none; text-transform: none; letter-spacing: normal;
  transition: border-color .14s, background-color .14s, box-shadow .14s;
}
.df button:disabled { opacity: .44; }
.df button:not(:disabled):hover { background: #ffffff16; }
.df button:focus, .df .gpfocus, .df button:focus-visible,
.df select:focus, .df select:focus-visible,
.df input:focus, .df input:focus-visible {
  outline: 2px solid #FFF0DC; outline-offset: 2px;
  box-shadow: 0 0 0 4px var(--gold-mid); z-index: 2;
}
.df [data-adjusting=true], .df .slider:has([data-adjusting=true]) {
  outline: 2px dashed var(--gold) !important; outline-offset: 3px;
  background: var(--gold-soft); border-radius: 10px;
  box-shadow: 0 0 0 5px var(--gold-mid);
}
.df button.df-primary, .df button.df-active {
  background: var(--gold); color: var(--gold-ink); border-color: var(--gold); font-weight: 700;
}
.df .df-switch { display: flex; justify-content: space-between; align-items: center; gap: 9px; text-align: left; }
.df-switch span { flex: 1; min-width: 0; overflow-wrap: anywhere; }
.df-switch svg { flex: none; width: 17px; height: 17px; color: var(--gold); }
.df-switch small { white-space: pre-line; margin-top: 2px; font-size: .78em; }
.df-switch i {
  display: block; flex: none; width: 32px; padding: 2.5px; border-radius: 99px; background: #4A505E;
}
.df-switch i::after {
  content: ""; display: block; height: 13px; width: 13px; border-radius: 100%; background: white;
}
.df-switch i[aria-checked=true] { background: var(--gold); }
.df-switch i[aria-checked=true]::after { margin-left: auto; background: var(--gold-ink); }
.df-grid, .df-choice, .df-deck, .df-modes, .df-drawer-jumps {
  display: grid; grid-template-columns: repeat(2,minmax(0,1fr)); gap: var(--gap);
}
.df-choice { align-items: center; min-height: 38px; grid-template-columns: minmax(74px, 1fr) minmax(0, 1.55fr); gap: 8px; }
.df-choice > * { min-width: 0; overflow-wrap: anywhere; }
.df-slider { min-width: 0; align-self: stretch; }
.df-slider > div { margin: 0; padding: 4px 2px; min-height: 36px; font-size: inherit; }
.df-header { display: grid; align-items: center; grid-template-columns: 31% 1fr; gap: var(--gap); }
.df-header svg { width: 100%; }
.df-charge { color: var(--muted); font-size: .9em; margin-top: 2px; }
.df-link { color: var(--gold); margin-top: 2px; }
.df-pills { display: flex; gap: 7px; grid-column: 1/-1; }
.df-pills span {
  background: #ffffff10; padding: 4px 10px; border-radius: 99px; color: #D5D7E0;
  font-size: .86em; white-space: nowrap; text-overflow: ellipsis; overflow: hidden;
}
.df-pills span:first-child { flex: none; max-width: 50%; }
.df-modes { grid-template-columns: repeat(2,minmax(0,1fr)); gap: 8px; }
.df-modes button {
  display: flex; flex-direction: row; align-items: center; justify-content: center;
  gap: 7px; padding: 8px 8px; font-size: 13.5px; min-height: 40px;
}
.df-modes i { display: block; width: 8px; height: 8px; border-radius: 50%; flex: none; }
.df-qam-block { display: flex; flex-direction: column; gap: 6px; }
.df-qam-label { font-size: 11.5px; color: var(--muted); letter-spacing: .02em; }
.df-qam-triggers { display: grid; grid-template-columns: repeat(4,minmax(0,1fr)); gap: 5px; }
.df-qam-triggers button { min-height: 34px; padding: 4px 2px; font-size: 12.5px; border-radius: 9px; }
.df-qam-lights, .df-accent-row { display: grid; grid-template-columns: repeat(6,minmax(0,1fr)); gap: 5px; }
.df-accent-row { grid-template-columns: repeat(5,minmax(0,1fr)); }
.df-qam-lights button, .df-accent-row button {
  display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 4px;
  min-height: 44px; padding: 5px 2px; font-size: 11px; border-radius: 9px;
}
.df-qam-lights i, .df-accent-row i { display: block; width: 12px; height: 12px; border-radius: 50%; border: 1px solid #ffffff30; }
.df-qam-lights button.df-light-active, .df-accent-row button.df-light-active { border-color: var(--gold); background: var(--gold-soft); color: #FFF0DC; }

/* Unified full-height right-edge SteamOS sidebar (360px) -> smoothly widens into 676px drawer. */
.df-qam {
  --gap: 10px;
  display: flex; flex-direction: column; gap: 11px; font-size: var(--qam-font);
  padding: 14px 14px; width: 100%; max-width: 360px; min-height: 100%; margin: auto;
  background: var(--panel-bg);
  backdrop-filter: blur(var(--panel-blur)) saturate(1.18);
}
.df-qam-card {
  display: flex; flex-direction: column; gap: 11px;
  padding: 13px 13px; border-radius: 14px;
  border: 1px solid var(--line); background: var(--card-bg);
}
.df-qam-switches { display: flex; flex-direction: column; gap: 8px; }
.df-qam-switches .df-switch { min-height: 44px; padding: 8px 11px; border-radius: 11px; background: #151923d9; }
.df-qam-entry { gap: 8px; }
.df-qam button.df-primary { min-height: 44px; font-size: 14.5px; }
.df-drawer-jumps { grid-template-columns: repeat(3,minmax(0,1fr)); gap: 7px; }
.df-drawer-jumps button { min-height: 36px; padding: 5px 2px; font-size: 13px; border-radius: 10px; }

/* Unified full-height edge-to-edge right-docked SteamOS drawer (exact continuation of QAM sidebar). */
.df-modal {
  width: 100vw !important; height: 100vh !important; max-width: none !important; max-height: none !important;
  padding: 0 !important; margin: 0 !important; background: transparent !important;
}
.df-backdrop {
  position: fixed; inset: 0; width: 100%; height: 100%; box-sizing: border-box;
  display: flex; justify-content: flex-end; align-items: stretch;
  padding: 0;
  background: linear-gradient(90deg, #07090e0c 0%, #07090e44 46%, #07090e82 100%);
}
.df-drawer {
  flex: none; width: min(676px, 54vw); height: 100%;
  display: flex; flex-direction: column; gap: 12px;
  padding: 16px 20px 14px; border-radius: 0;
  font-size: var(--drawer-font);
  background: var(--panel-bg);
  border-left: 1px solid #ffffff22;
  box-shadow: -20px 0 56px #00000090;
  backdrop-filter: blur(var(--panel-blur)) saturate(1.2);
  animation: df-expand-in .16s cubic-bezier(.22,1,.36,1);
}
@keyframes df-expand-in { from { transform: translateX(24px); opacity: .82; } }
.df-drawer-top {
  display: flex; align-items: center; gap: 6px;
  padding-bottom: 11px; border-bottom: 1px solid var(--line);
}
.df-drawer-top .df-bumper {
  flex: none; width: auto; min-height: 30px; padding: 3px 9px;
  font: 700 11.5px monospace; color: var(--gold); border-color: var(--gold-border); background: var(--gold-soft);
}
.df-channel-strip { flex: 1; display: grid; grid-template-columns: repeat(4,minmax(0,1fr)); gap: 5px; }
.df-channel-strip .df-ch {
  min-height: 32px; padding: 4px 2px; font-size: 13px;
  display: flex; align-items: center; justify-content: center;
  border-radius: 8px; background: #ffffff0a; border-color: #ffffff12;
}
.df-status-chip {
  flex: none; display: flex; align-items: center; gap: 5px;
  padding: 5px 10px; border-radius: 99px;
  background: #ffffff0c; border: 1px solid var(--line); font-size: 11.5px; white-space: nowrap;
}
.df-status-chip i { display: block; width: 7px; height: 7px; border-radius: 50%; }
.df-status-chip small { display: inline; font-size: 11px; }
.df-direct-note {
  font-size: 12.5px; color: var(--gold); background: var(--gold-soft);
  border: 1px solid var(--gold-border); border-radius: 9px; padding: 7px 11px;
}
.df-drawer main {
  display: flex; flex-direction: column; flex: 1 1 auto; gap: 12px;
  min-height: 0; overflow-y: auto; overflow-x: hidden; padding: 2px 2px 4px;
}
.df-cards { gap: 12px; align-items: stretch; }
.df-fill { flex: 1 1 auto; }
.df-drawer section {
  display: flex; flex-direction: column; gap: 10px; min-width: 0;
  padding: 15px 16px; justify-content: flex-start;
  border-radius: 14px; border: 1px solid var(--line);
  background: var(--card-bg);
  transition: border-color .16s, box-shadow .16s;
}
.df-drawer section:is(:hover,:focus-within) { border-color: var(--gold-border); box-shadow: 0 4px 16px #0003; }
.df-drawer h2, .df-drawer h4 { margin: 0 0 2px; color: var(--gold); letter-spacing: .01em; }
.df-drawer h2 {
  display: flex; align-items: center; justify-content: space-between;
  font-size: 14.5px; padding-bottom: 7px; border-bottom: 1px solid #ffffff0d;
}
.df-drawer h2 small { font-size: 12px; font-weight: normal; }
.df-drawer h4 { font-size: 13px; margin-top: 4px; }
.df-drawer .df-diagnostics { font-size: 13px; gap: 9px; }
.df-quickbar { flex: none; padding: 12px 16px !important; gap: 9px !important; }
.df-stat-strip { display: grid; grid-template-columns: repeat(4,minmax(0,1fr)); gap: 8px; }
.df-stat-strip > div {
  display: flex; flex-direction: column; gap: 3px; padding: 8px 10px;
  border-radius: 10px; background: #13161fdd; border: 1px solid #ffffff0d;
}
.df-stat-strip span { font-size: 11.5px; color: var(--muted); }
.df-stat-strip b { font: 700 14px monospace; color: #F5F3F0; }
.df-padmap { padding: 12px 16px !important; gap: 8px !important; }
.df-padmap-locked { border-color: var(--gold) !important; box-shadow: 0 0 0 1px #ddb89844, 0 8px 24px #0005 !important; }
.df-padmap-top { display: flex; align-items: center; justify-content: space-between; gap: 10px; padding-bottom: 6px; border-bottom: 1px solid #ffffff0d; }
.df-padmap-top h2 { border: none; padding: 0; margin: 0; }
.df-padmap-top small { margin-top: 2px; font-size: 11.5px; }
.df-lock-btn { flex: none; width: auto !important; min-height: 32px !important; padding: 5px 11px !important; font-size: 12px !important; white-space: nowrap !important; }
.df-lock-bar { height: 4px; border-radius: 99px; background: #ffffff14; overflow: hidden; }
.df-lock-fill { height: 100%; background: var(--gold); transition: width 40ms linear; }
.df-lock-hint { color: var(--gold); font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.df-padmap-body { display: grid; grid-template-columns: 1fr 188px; align-items: center; gap: 16px; }
.df-padmap svg { display: block; width: 100%; max-width: 392px; height: auto; margin: 0 auto; }
.df-padmap-readout {
  display: flex; flex-direction: column; gap: 6px;
  padding: 10px 12px; border-radius: 10px; background: #13161fdd; border: 1px solid #ffffff0d;
  font: 12px monospace; color: var(--muted);
}
.df-padmap-readout > div { display: flex; justify-content: space-between; gap: 8px; }
.df-padmap-readout b { color: var(--gold); font-weight: 600; }
.df-test-row { display: grid; grid-template-columns: repeat(3,minmax(0,1fr)); gap: 8px; }
.df-test-row button { padding: 7px 6px; font-size: 12.5px; }
.df-metrics {
  display: flex; flex-direction: column; gap: 5px; padding: 10px 12px;
  border-radius: 10px; background: #13161fdd; border: 1px solid #ffffff0d; overflow-wrap: anywhere;
}
.df-drawer .df-deck {
  display: grid; grid-template-columns: repeat(2,minmax(0,1fr)); padding: 14px 16px; gap: 10px;
}
.df-deck .df-choice { grid-template-columns: minmax(72px, auto) minmax(0,1fr); }
.df-params { font-size: 13px; }
.df-params > :last-child:nth-child(odd) { grid-column: 1/-1; }
.df-graph { display: flex; flex-direction: column; gap: 6px; }
.df-graph > div { display: flex; justify-content: space-between; align-items: center; gap: 6px; color: var(--muted); font-size: 12px; }
.df-graph b { color: var(--gold); font-size: 12.5px; }
.df-graph svg {
  display: block; width: 100%; height: 158px; border-radius: 10px;
  background: linear-gradient(#ffffff0c 1px,transparent 1px),linear-gradient(90deg,#ffffff0c 1px,transparent 1px),#11141ce8;
  background-size: 10% 25%;
  border: 1px solid #ffffff10;
}
.df-drawer footer {
  display: flex; align-items: center; justify-content: space-between; gap: 4px; flex-wrap: nowrap;
  padding: 7px 11px; border-radius: 10px;
  background: #0d1017e8; border: 1px solid #ffffff10; font-size: 12px;
}
.df-drawer footer button {
  color: var(--gold); background: transparent; border: none; width: auto;
  min-height: 26px; padding: 2px 6px; white-space: nowrap;
}
.df-hint-chip { color: var(--muted); white-space: nowrap; }
`;
