// Both surfaces can be mounted at once. Keep Steam's other dialogs untouched.
// Valve's SteamOS CSS targets button.<hash>.DialogButton (0,2,1) with min-width:160px,
// padding:10px 24px, box-sizing:content-box — match button.DialogButton explicitly to win cleanly.
export const styles = `
.df {
  --gold: #D4D8E2;
  --gold-ink: #12141A;
  --gold-soft: #d4d8e21a;
  --gold-mid: #d4d8e234;
  --gold-border: #d4d8e272;
  --panel-bg: rgba(21, 23, 29, 0.94);
  --card-bg: rgba(30, 33, 41, 0.92);
  --tile2: #282C37;
  --panel-blur: 20px;
  --drawer-font: 13.5px;
  --qam-font: 13px;
  --muted: #A6ACB9;
  --line: #353A47;
  --gap: 9px;
  background: #15171D;
  color: #ECEFF5;
  font-variant-numeric: tabular-nums;
  line-height: 1.32;
}
.df, .df *, .df button.DialogButton { box-sizing: border-box !important; }
.df small { display: block; color: var(--muted); font-size: .82em; overflow-wrap: anywhere; }
.df [role=alert] { color: #FFB180; }
.df button, .df button.DialogButton, .df button.DialogButton:enabled, .df button.DialogButton:disabled, .df .df-switch {
  width: 100%; min-width: 0 !important; max-width: 100%; min-height: 36px; margin: 0 !important; padding: 6px 10px;
  font: inherit; font-weight: 600; line-height: 1.3; white-space: normal;
  background: #1A1D25; border: 1px solid var(--line); border-radius: 12px;
  color: #ECEFF5; box-shadow: none; text-transform: none; letter-spacing: normal;
  transition: border-color .14s, background-color .14s, box-shadow .14s;
}
.df button:disabled, .df button.DialogButton:disabled { opacity: .44; }
.df button:not(:disabled):hover, .df button.DialogButton:enabled:hover { background: var(--tile2); color: #ECEFF5; }
/* Beat Valve's button.<hash>.DialogButton:enabled.gpfocus (white bg / dark ink)
   and [disabled].gpfocus (pure black bg) cleanly across all DualFusion buttons. */
.df button.DialogButton:not([aria-pressed=true]):enabled.gpfocus,
.df button.DialogButton:not([aria-pressed=true]):enabled:active,
.df button.DialogButton:not([aria-pressed=true]).gpfocus {
  background: #2C3140 !important;
  color: #ECEFF5 !important;
}
.df button.DialogButton[aria-pressed=true].gpfocus,
.df button.DialogButton[aria-pressed=true]:enabled.gpfocus,
.df button.DialogButton[aria-pressed=true]:enabled:active {
  color: #ECEFF5 !important;
}
.df button.DialogButton:disabled.gpfocus,
.df button.DialogButton[disabled].gpfocus {
  background: #1A1D25 !important;
  color: #ECEFF5 !important;
}
.df button.DialogButton.gpfocus small { color: #CBD2DF !important; }
.df button:focus, .df button.DialogButton.gpfocus, .df .gpfocus, .df button:focus-visible,
.df select:focus, .df select:focus-visible,
.df input:focus, .df input:focus-visible {
  outline: 2px solid #ECEFF5 !important; outline-offset: 1px;
  box-shadow: 0 0 0 3px var(--gold-mid) !important; z-index: 2;
}
.df [data-adjusting=true], .df .slider:has([data-adjusting=true]) {
  outline: 2px dashed var(--gold) !important; outline-offset: 3px;
  background: var(--gold-soft); border-radius: 10px;
  box-shadow: 0 0 0 5px var(--gold-mid);
}
.df button.df-primary, .df button.DialogButton.df-primary, .df button.DialogButton.df-primary:enabled,
.df button.df-primary.gpfocus, .df button.DialogButton.df-primary:enabled.gpfocus, .df button.DialogButton.df-primary:enabled:active,
.df button.df-active, .df button.DialogButton.df-active, .df button.DialogButton.df-active:enabled,
.df button.df-active.gpfocus, .df button.DialogButton.df-active:enabled.gpfocus, .df button.DialogButton.df-active:enabled:active {
  background: var(--gold) !important; color: var(--gold-ink) !important; border-color: var(--gold); font-weight: 700;
}
.df .df-switch, .df button.DialogButton.df-switch, .df button.DialogButton.df-switch:enabled {
  display: flex; justify-content: space-between; align-items: center; gap: 8px; text-align: left;
}
.df-switch span { flex: 1; min-width: 0; overflow-wrap: anywhere; }
.df-switch svg { flex: none; width: 16px; height: 16px; color: var(--gold); }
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
.df-choice { align-items: center; min-height: 36px; grid-template-columns: minmax(72px, 1fr) minmax(0, 1.55fr); gap: 8px; }
.df-choice > * { min-width: 0; overflow-wrap: anywhere; }
.df-slider { min-width: 0; align-self: stretch; width: 100%; }
.df-slider > div {
  margin: 0 !important; padding: 6px 9px !important; min-height: 0 !important; font-size: inherit;
  border-radius: 10px; background: #13161f88; border: 1px solid #ffffff0d;
}
.df-slider div:has(> .SliderControlPanelGroup),
.df-slider div:has(> div > .SliderControlPanelGroup),
.df-slider div:has(> div > div > .SliderControlPanelGroup),
.df-slider .SliderControlPanelGroup {
  min-width: 0 !important; max-width: 100% !important; width: 100% !important;
}
.df-header { display: grid; align-items: center; grid-template-columns: 48px 1fr; gap: 10px; }
.df-emblem-svg { width: 48px; height: 48px; display: block; }
.df-header-meta { min-width: 0; display: flex; flex-direction: column; gap: 4px; }
.df-header-title { display: flex; align-items: center; justify-content: space-between; gap: 6px; min-width: 0; }
.df-header-title strong { font: 700 12px monospace; letter-spacing: .06em; color: #ECEFF5; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.df-mode-tag {
  flex: none; display: inline-flex; align-items: center; gap: 4px;
  padding: 2px 7px; border-radius: 999px; border: 1px solid var(--line);
  background: #15171D; font: 700 10.5px monospace; white-space: nowrap;
}
.df-mode-tag i { display: block; width: 6px; height: 6px; border-radius: 50%; }
.df-charge { display: flex; align-items: center; justify-content: space-between; gap: 6px; color: var(--muted); font: 600 11px monospace; }
.df-link { color: #ECEFF5; font-size: 11px; }
.df-pills { display: flex; gap: 6px; grid-column: 1/-1; min-width: 0; padding-top: 2px; }
.df-pills span {
  flex: 1; min-width: 0;
  background: #15171D; border: 1px solid var(--line); padding: 4px 8px; border-radius: 999px; color: #B8BDCA;
  font: 600 10.5px monospace; white-space: nowrap; text-overflow: ellipsis; overflow: hidden;
}
.df-modes { grid-template-columns: repeat(2,minmax(0,1fr)); gap: 6px; }
.df .df-modes button, .df .df-modes button.DialogButton, .df .df-modes button.DialogButton:enabled {
  display: flex; flex-direction: row; align-items: center; justify-content: center;
  gap: 6px; padding: 7px 6px; font-size: 12.5px; min-height: 36px; white-space: nowrap;
}
.df-modes i { display: block; width: 8px; height: 8px; border-radius: 50%; flex: none; }
.df-qam-block { display: flex; flex-direction: column; gap: 5px; min-width: 0; }
.df-qam-head { display: flex; align-items: center; justify-content: space-between; gap: 6px; }
.df-qam-label { font-size: 11px; font-weight: 600; color: var(--muted); letter-spacing: .02em; }
.df-qam-val { font: 700 10px monospace; color: var(--gold); letter-spacing: .04em; }
.df-qam-triggers { display: grid; grid-template-columns: repeat(4,minmax(0,1fr)); gap: 4px; }
.df-qam-rumbles { display: grid; grid-template-columns: repeat(5,minmax(0,1fr)); gap: 4px; }
.df .df-qam-triggers button, .df .df-qam-triggers button.DialogButton, .df .df-qam-triggers button.DialogButton:enabled,
.df .df-qam-rumbles button, .df .df-qam-rumbles button.DialogButton, .df .df-qam-rumbles button.DialogButton:enabled {
  min-height: 29px; padding: 3px 2px; font-size: 11px; border-radius: 9px; white-space: nowrap;
}
.df-qam-lights, .df-accent-row { display: grid; grid-template-columns: repeat(6,minmax(0,1fr)); gap: 4px; }
.df-accent-row { grid-template-columns: repeat(5,minmax(0,1fr)); gap: 5px; }
.df .df-qam-lights button, .df .df-qam-lights button.DialogButton, .df .df-qam-lights button.DialogButton:enabled,
.df .df-accent-row button, .df .df-accent-row button.DialogButton, .df .df-accent-row button.DialogButton:enabled {
  display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 3px;
  min-height: 36px; padding: 3px 1px; font-size: 10px; border-radius: 9px; white-space: nowrap;
}
.df-qam-lights i, .df-accent-row i { display: block; width: 10px; height: 10px; border-radius: 50%; border: 1px solid #ffffff30; flex: none; }
.df .df-qam-lights button.df-light-active, .df .df-qam-lights button.DialogButton.df-light-active,
.df .df-accent-row button.df-light-active, .df .df-accent-row button.DialogButton.df-light-active {
  border-color: var(--gold); background: var(--gold-soft); color: #ECEFF5;
}

/* Unified right-edge SteamOS QAM sidebar (fills 800px Deck height cleanly with Option F bottom deck). */
.df-qam {
  --gap: 8px;
  display: flex; flex-direction: column; gap: 11px; font-size: var(--qam-font);
  padding: 10px 7px 12px; width: 100%; max-width: 360px; min-height: 100%; margin: 0 auto;
  overflow-x: hidden;
  background: var(--panel-bg);
  backdrop-filter: blur(var(--panel-blur)) saturate(1.18);
}
.df-qam-card {
  display: flex; flex-direction: column; gap: 10px; min-width: 0;
  padding: 12px 11px; border-radius: 16px;
  border: 1px solid var(--line); background: var(--card-bg);
}
.df-qam-card:first-child {
  background-image: radial-gradient(rgba(184, 189, 202, 0.20) 1px, transparent 1px);
  background-size: 11px 11px;
}
.df-qam-controls { gap: 12px; }
.df-qam-switches {
  display: flex; flex-direction: column; gap: 0;
  border-top: 1px solid #ffffff12; border-bottom: 1px solid #ffffff12;
  padding: 3px 0;
}
.df-qam-switches > * + * { border-top: 1px solid #ffffff0d; }
.df .df-qam-switches .df-switch, .df .df-qam-switches button.DialogButton.df-switch {
  min-height: 39px; padding: 7px 5px; border-radius: 8px;
  background: transparent; border: none;
}
.df .df-qam-switches .df-switch:not(:disabled):hover,
.df .df-qam-switches button.DialogButton.df-switch:enabled:hover { background: #ffffff10; }
.df-qam-entry { gap: 9px; }
.df-qam button.df-primary, .df-qam button.DialogButton.df-primary { min-height: 40px; font-size: 13px; border-radius: 12px; }
.df-qam-ftiles { display: grid; grid-template-columns: repeat(2,minmax(0,1fr)); gap: 7px; }
.df .df-qam-ftiles button.df-ftile, .df .df-qam-ftiles button.DialogButton.df-ftile, .df .df-qam-ftiles button.DialogButton.df-ftile:enabled {
  display: flex; flex-direction: row; align-items: center; gap: 7px;
  min-height: 40px; padding: 6px 8px 6px 7px; border-radius: 12px;
  background: #171A21; border: 1px solid var(--line); text-align: left;
}
.df .df-qam-ftiles button.df-ftile-on, .df .df-qam-ftiles button.DialogButton.df-ftile-on {
  background: var(--tile2); border-color: var(--gold-border);
}
.df-ftile-ic {
  flex: none; width: 24px; height: 24px; border-radius: 7px;
  background: #12141A; border: 1px solid var(--line); color: var(--muted);
  display: inline-flex; align-items: center; justify-content: center;
}
.df-ftile-on .df-ftile-ic { background: var(--gold); border-color: var(--gold); color: var(--gold-ink); }
.df-ftile-txt { flex: 1; min-width: 0; font-size: 11.5px; font-weight: 700; color: #ECEFF5; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.df-ftile small { flex: none; font: 700 9.5px monospace; color: var(--muted); }
.df-ftile-on small { color: var(--gold); }
.df-drawer-jumps { grid-template-columns: repeat(3,minmax(0,1fr)); gap: 5px; }
.df .df-drawer-jumps button, .df .df-drawer-jumps button.DialogButton, .df .df-drawer-jumps button.DialogButton:enabled {
  min-height: 34px; padding: 4px 2px; font-size: 12px; border-radius: 9px; white-space: nowrap;
}

/* Unified full-height edge-to-edge right-docked SteamOS drawer (exact continuation of QAM sidebar). */
.df-modal, .df-modal .ModalPosition_Content, .df-modal .DialogContent {
  width: 100vw !important; height: 100vh !important; max-width: none !important; max-height: none !important;
  padding: 0 !important; margin: 0 !important; background: transparent !important;
  box-shadow: none !important; border: none !important;
}
.df-modal .ModalPosition_TopBar, .df-modal .ModalPosition_Dismiss { display: none !important; }
.df-backdrop {
  position: fixed; inset: 0; width: 100%; height: 100%; box-sizing: border-box;
  display: flex; justify-content: flex-end; align-items: stretch;
  padding: 0;
  background: linear-gradient(90deg, #07090e0c 0%, #07090e44 46%, #07090e82 100%);
}
.df-drawer {
  flex: none; width: min(676px, 56vw); height: 100%;
  display: flex; flex-direction: column; gap: 11px;
  padding: 15px 18px 13px; border-radius: 0;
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
  padding-bottom: 10px; border-bottom: 1px solid var(--line);
}
.df-drawer-top .df-bumper {
  flex: none; width: auto; min-height: 30px; padding: 3px 9px;
  font: 700 11.5px monospace; color: var(--gold); border-color: var(--gold-border); background: var(--gold-soft);
}
.df-channel-strip {
  flex: 1; display: grid; grid-template-columns: repeat(4,minmax(0,1fr)); gap: 4px;
  padding: 3px; border-radius: 999px; background: #1E2129; border: 1px solid var(--line);
}
.df-channel-strip .df-ch {
  min-height: 28px; padding: 3px 2px; font-size: 12.5px;
  display: flex; align-items: center; justify-content: center;
  border-radius: 999px; background: transparent; border-color: transparent; color: var(--muted);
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
  display: flex; flex-direction: column; flex: 1 1 auto; gap: 11px;
  min-height: 0; overflow-y: auto; overflow-x: hidden; padding: 2px 2px 4px;
}
.df-cards { gap: 11px; align-items: stretch; }
.df-col { display: flex; flex-direction: column; min-width: 0; }
.df-col > section { flex: 1; }
.df-fill { flex: 1 1 auto; }
.df-drawer section {
  display: flex; flex-direction: column; gap: 9px; min-width: 0;
  padding: 14px 15px; justify-content: flex-start;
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
.df-quickbar { flex: none; padding: 12px 15px !important; gap: 9px !important; }
.df-stat-strip { display: grid; grid-template-columns: repeat(4,minmax(0,1fr)); gap: 8px; }
.df-stat-strip > div {
  display: flex; flex-direction: column; gap: 3px; padding: 8px 10px;
  border-radius: 10px; background: #13161fdd; border: 1px solid #ffffff0d;
}
.df-stat-strip span { font-size: 11.5px; color: var(--muted); }
.df-stat-strip b { font: 700 14px monospace; color: #F5F3F0; }
.df-padmap { padding: 12px 15px !important; gap: 8px !important; }
.df-padmap-locked { border-color: var(--gold) !important; box-shadow: 0 0 0 1px #ddb89844, 0 8px 24px #0005 !important; }
.df-padmap-top { display: flex; align-items: center; justify-content: space-between; gap: 10px; padding-bottom: 6px; border-bottom: 1px solid #ffffff0d; }
.df-padmap-top h2 { border: none; padding: 0; margin: 0; }
.df-padmap-top small { margin-top: 2px; font-size: 11.5px; }
.df .df-lock-btn, .df button.DialogButton.df-lock-btn {
  flex: none; width: auto !important; min-height: 32px !important; padding: 5px 11px !important; font-size: 12px !important; white-space: nowrap !important;
}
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
.df .df-test-row button, .df .df-test-row button.DialogButton, .df .df-test-row button.DialogButton:enabled {
  padding: 7px 6px; font-size: 12.5px; white-space: nowrap;
}
.df-metrics {
  display: flex; flex-direction: column; gap: 5px; padding: 10px 12px;
  border-radius: 10px; background: #13161fdd; border: 1px solid #ffffff0d; overflow-wrap: anywhere;
}
.df-drawer .df-deck {
  display: flex; flex-direction: column; padding: 13px 15px; gap: 9px;
}
.df-deck .df-choice { grid-template-columns: minmax(72px, auto) minmax(0,1fr); }
.df-params { display: flex; flex-direction: column; gap: 7px; font-size: 13px; }
.df-graph { display: flex; flex-direction: column; gap: 6px; }
.df-graph > div { display: flex; justify-content: space-between; align-items: center; gap: 6px; color: var(--muted); font-size: 12px; }
.df-graph b { color: var(--gold); font-size: 12.5px; }
.df-graph svg {
  display: block; width: 100%; height: 158px; border-radius: 12px;
  background-color: #12141A;
  background-image: radial-gradient(rgba(184, 189, 202, 0.22) 1px, transparent 1px);
  background-size: 12px 12px;
  border: 1px solid var(--line);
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
