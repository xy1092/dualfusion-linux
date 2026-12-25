// Both surfaces can be mounted at once. Keep Steam's other dialogs untouched.
export const styles = `
.df {
  --gold: #DDB898;
  --muted: #9BA3B4;
  --line: #ffffff14;
  --gap: 9px;
  background: #141720;
  color: #F5F3F0;
  font-variant-numeric: tabular-nums;
  line-height: 1.3;
}
.df, .df * { box-sizing: border-box; }
.df small { display: block; color: var(--muted); font-size: .84em; overflow-wrap: anywhere; }
.df [role=alert] { color: #FFB180; }
.df button, .df .df-switch {
  width: 100%; min-width: 0; min-height: 36px; margin: 0; padding: 6px 11px;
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
  box-shadow: 0 0 0 4px #ddb89836; z-index: 2;
}
.df [data-adjusting=true], .df .slider:has([data-adjusting=true]) {
  outline: 2px dashed var(--gold) !important; outline-offset: 3px;
  background: #ddb8981c; border-radius: 10px;
  box-shadow: 0 0 0 5px #ddb8982e;
}
.df button.df-primary, .df button.df-active {
  background: var(--gold); color: #16181D; border-color: var(--gold); font-weight: 700;
}
.df .df-switch { display: flex; justify-content: space-between; align-items: center; gap: 8px; text-align: left; }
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
.df-switch i[aria-checked=true]::after { margin-left: auto; background: #16181D; }
.df-grid, .df-choice, .df-deck, .df-modes, .df-drawer-jumps {
  display: grid; grid-template-columns: repeat(2,minmax(0,1fr)); gap: var(--gap);
}
.df-choice { align-items: center; min-height: 36px; grid-template-columns: minmax(72px, 1fr) minmax(0, 1.55fr); gap: 8px; }
.df-choice > * { min-width: 0; overflow-wrap: anywhere; }
.df-slider { min-width: 0; align-self: stretch; }
.df-slider > div { margin: 0; padding: 3px 2px; min-height: 34px; font-size: inherit; }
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
.df-modes { grid-template-columns: repeat(2,minmax(0,1fr)); gap: 7px; }
.df-modes button {
  display: flex; flex-direction: row; align-items: center; justify-content: center;
  gap: 7px; padding: 7px 8px; font-size: 13px; min-height: 38px;
}
.df-modes i { display: block; width: 8px; height: 8px; border-radius: 50%; flex: none; }
.df-qam-block { display: flex; flex-direction: column; gap: 6px; }
.df-qam-label { font-size: 12px; color: var(--muted); letter-spacing: .02em; }
.df-qam-triggers { display: grid; grid-template-columns: repeat(4,minmax(0,1fr)); gap: 6px; }
.df-qam-triggers button { min-height: 34px; padding: 5px 2px; font-size: 12.5px; border-radius: 9px; }
.df-qam {
  --gap: 9px;
  display: flex; flex-direction: column; gap: var(--gap); font-size: 14px;
  padding: 16px 15px; width: 100%; max-width: 360px; margin: auto;
  background: linear-gradient(145deg,#252936,#11131a);
}
.df-tiles { gap: 9px; }
.df-tiles > :last-child { grid-column: 1/-1; }
.df-tiles > :not(:last-child) .df-switch, .df-tiles > .df-switch:not(:last-child) {
  display: grid; grid-template-columns: 1fr auto; padding: 10px 12px; border-radius: 14px; min-height: 82px;
  background-image: linear-gradient(155deg,#292e3a99,#1b1f2999);
}
.df-tiles svg { display: block; width: 21px; height: 21px; color: var(--gold); }
.df-tiles .df-switch span:not(:first-child) { grid-area: 2/1/3/-1; }
.df-tiles .df-switch i { justify-self: end; }
.df-tiles > div > button:only-child { height: 100%; }
.df-qam > small { text-align: center; }
.df-qam button.df-primary { min-height: 46px; font-size: 15.5px; }
.df-drawer-jumps { grid-template-columns: repeat(3,minmax(0,1fr)); gap: 6px; }
.df-drawer-jumps button { min-height: 36px; padding: 5px 2px; font-size: 13px; border-radius: 10px; }

/* Flush right-docked SteamOS drawer: zero gap on right edge, natural top-aligned card rhythm. */
.df-modal {
  width: 100vw !important; height: 100vh !important; max-width: none !important; max-height: none !important;
  padding: 0 !important; margin: 0 !important; background: transparent !important;
}
.df-backdrop {
  position: fixed; inset: 0; width: 100%; height: 100%; box-sizing: border-box;
  display: flex; justify-content: flex-end; align-items: center;
  padding: 16px 0 16px 16px;
  background: linear-gradient(90deg, #07090e08 0%, #07090e38 48%, #07090e78 100%);
}
.df-drawer {
  flex: none; width: min(676px, 54vw); height: fit-content; max-height: 100%;
  display: flex; flex-direction: column; gap: 10px;
  padding: 14px 18px 12px; border-radius: 20px 0 0 20px;
  font-size: 13px;
  background: linear-gradient(165deg, #191d28f7, #11141cfa);
  border: 1px solid #ffffff22; border-right: none;
  box-shadow: -20px 12px 56px #00000090;
  backdrop-filter: blur(22px) saturate(1.2);
  animation: df-slide-in .18s cubic-bezier(.22,1,.36,1);
}
@keyframes df-slide-in { from { transform: translateX(32px); opacity: .75; } }
.df-drawer-top {
  display: flex; align-items: center; gap: 6px;
  padding-bottom: 10px; border-bottom: 1px solid var(--line);
}
.df-drawer-top .df-bumper {
  flex: none; width: auto; min-height: 28px; padding: 3px 8px;
  font: 700 11.5px monospace; color: var(--gold); border-color: #ddb89855; background: #ddb89814;
}
.df-channel-strip { flex: 1; display: grid; grid-template-columns: repeat(4,minmax(0,1fr)); gap: 4px; }
.df-channel-strip .df-ch {
  min-height: 30px; padding: 4px 2px; font-size: 12.5px;
  display: flex; align-items: center; justify-content: center;
  border-radius: 8px; background: #ffffff0a; border-color: #ffffff12;
}
.df-status-chip {
  flex: none; display: flex; align-items: center; gap: 5px;
  padding: 4px 9px; border-radius: 99px;
  background: #ffffff0c; border: 1px solid var(--line); font-size: 11.5px; white-space: nowrap;
}
.df-status-chip i { display: block; width: 7px; height: 7px; border-radius: 50%; }
.df-status-chip small { display: inline; font-size: 11px; }
.df-direct-note {
  font-size: 12px; color: var(--gold); background: #ddb89812;
  border: 1px solid #ddb89830; border-radius: 9px; padding: 6px 10px;
}
.df-drawer main {
  display: flex; flex-direction: column; flex: 0 1 auto; gap: 10px;
  min-height: 0; overflow-y: auto; overflow-x: hidden; padding: 2px 2px 4px;
}
.df-cards { gap: 10px; align-items: stretch; }
.df-drawer section {
  display: flex; flex-direction: column; gap: 9px; min-width: 0;
  padding: 13px 14px; justify-content: flex-start;
  border-radius: 14px; border: 1px solid var(--line);
  background: #1d212cd9;
  transition: border-color .16s, box-shadow .16s;
}
.df-drawer section:is(:hover,:focus-within) { border-color: #ddb89880; box-shadow: 0 4px 16px #0003; }
.df-drawer h2, .df-drawer h4 { margin: 0 0 2px; color: var(--gold); letter-spacing: .01em; }
.df-drawer h2 {
  display: flex; align-items: center; justify-content: space-between;
  font-size: 14px; padding-bottom: 6px; border-bottom: 1px solid #ffffff0d;
}
.df-drawer h2 small { font-size: 11.5px; font-weight: normal; }
.df-drawer h4 { font-size: 13px; margin-top: 4px; }
.df-drawer .df-diagnostics { font-size: 12.5px; gap: 8px; }
.df-padmap { padding: 11px 14px !important; gap: 8px !important; }
.df-padmap-body { display: grid; grid-template-columns: 1fr 182px; align-items: center; gap: 14px; }
.df-padmap svg { display: block; width: 100%; max-width: 344px; height: auto; margin: 0 auto; }
.df-padmap-readout {
  display: flex; flex-direction: column; gap: 5px;
  padding: 9px 11px; border-radius: 10px; background: #13161fdd; border: 1px solid #ffffff0d;
  font: 11.5px monospace; color: var(--muted);
}
.df-padmap-readout > div { display: flex; justify-content: space-between; gap: 8px; }
.df-padmap-readout b { color: var(--gold); font-weight: 600; }
.df-test-row { display: grid; grid-template-columns: repeat(3,minmax(0,1fr)); gap: 6px; }
.df-test-row button { padding: 6px 4px; font-size: 12px; }
.df-metrics {
  display: flex; flex-direction: column; gap: 4px; padding: 9px 10px;
  border-radius: 10px; background: #13161fdd; border: 1px solid #ffffff0d; overflow-wrap: anywhere;
}
.df-drawer .df-deck {
  display: grid; grid-template-columns: repeat(2,minmax(0,1fr)); padding: 12px 14px; gap: 9px;
}
.df-drawer .df-gyro { grid-template-columns: repeat(2,minmax(0,1fr)); }
.df-deck .df-choice { grid-template-columns: minmax(68px, auto) minmax(0,1fr); }
.df-params { font-size: 12.5px; }
.df-params > :last-child:nth-child(odd) { grid-column: 1/-1; }
.df-graph { display: flex; flex-direction: column; gap: 5px; }
.df-graph > div { display: flex; justify-content: space-between; align-items: center; gap: 6px; color: var(--muted); font-size: 11.5px; }
.df-graph b { color: var(--gold); font-size: 12px; }
.df-graph svg {
  display: block; width: 100%; height: 142px; border-radius: 10px;
  background: linear-gradient(#ffffff0c 1px,transparent 1px),linear-gradient(90deg,#ffffff0c 1px,transparent 1px),#11141ce8;
  background-size: 10% 25%;
  border: 1px solid #ffffff10;
}
.df-drawer footer {
  display: flex; align-items: center; justify-content: space-between; gap: 4px; flex-wrap: nowrap;
  padding: 6px 10px; border-radius: 10px;
  background: #0d1017e8; border: 1px solid #ffffff10; font-size: 11.5px;
}
.df-drawer footer button {
  color: var(--gold); background: transparent; border: none; width: auto;
  min-height: 24px; padding: 2px 6px; white-space: nowrap;
}
.df-hint-chip { color: var(--muted); white-space: nowrap; }
`;
