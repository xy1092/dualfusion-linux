// Both surfaces can be mounted at once. Keep Steam's other dialogs untouched.
export const styles = `
.df {
  --gold: #DDB898;
  --muted: #B4B9C6;
  --line: #ffffff1a;
  --gap: .58em;
  background: #141720;
  color: #F5F3F0;
  font-variant-numeric: tabular-nums;
  line-height: 1.28;
}
.df, .df * { box-sizing: border-box; }
.df small { display: block; color: var(--muted); font-size: .85em; overflow-wrap: anywhere; }
.df [role=alert] { color: #FFB180; }
.df button, .df .df-switch {
  width: 100%; min-width: 0; min-height: 2.4em; margin: 0; padding: .44em .72em;
  font: inherit; font-weight: 550; line-height: 1.35; white-space: normal;
  background: #ffffff0e; border: 1px solid #ffffff20; border-radius: .65em;
  color: inherit; box-shadow: none; text-transform: none; letter-spacing: normal;
  transition: border-color .14s, background-color .14s, box-shadow .14s;
}
.df button:disabled { opacity: .45; }
.df button:not(:disabled):hover { background: #ffffff18; }
.df button:focus, .df .gpfocus, .df button:focus-visible,
.df select:focus, .df select:focus-visible,
.df input:focus, .df input:focus-visible {
  outline: 2.5px solid #FFF0DC; outline-offset: 2px;
  box-shadow: 0 0 0 5px #ddb89838; z-index: 2;
}
.df [data-adjusting=true], .df .slider:has([data-adjusting=true]) {
  outline: 2.5px dashed var(--gold) !important; outline-offset: 3px;
  background: #ddb8981c; border-radius: .65em;
  box-shadow: 0 0 0 6px #ddb89830;
}
.df button.df-primary, .df button.df-active {
  background: var(--gold); color: #16181D; border-color: var(--gold); font-weight: 700;
}
.df .df-switch { display: flex; justify-content: space-between; align-items: center; gap: .45em; text-align: left; }
.df-switch span { flex: 1; min-width: 0; overflow-wrap: anywhere; }
.df-switch svg { flex: none; width: 1.15em; height: 1.15em; color: var(--gold); }
.df-switch small { white-space: pre-line; margin-top: .22em; font-size: .78em; }
.df-switch i {
  display: block; flex: none; width: 2.05em; padding: .16em; border-radius: 2em; background: #4A505E;
}
.df-switch i::after {
  content: ""; display: block; height: .82em; width: .82em; border-radius: 100%; background: white;
}
.df-switch i[aria-checked=true] { background: var(--gold); }
.df-switch i[aria-checked=true]::after { margin-left: auto; background: #16181D; }
.df-grid, .df-choice, .df-deck, .df-modes, .df-drawer-jumps {
  display: grid; grid-template-columns: repeat(2,minmax(0,1fr)); gap: var(--gap);
}
.df-choice { align-items: center; min-height: 2.4em; grid-template-columns: 2fr 3fr; }
.df-choice > * { min-width: 0; overflow-wrap: anywhere; }
.df-slider { min-width: 0; align-self: stretch; }
.df-slider > div { margin: 0; padding: .24em .2em; min-height: 2.35em; font-size: inherit; }
.df-header { display: grid; align-items: center; grid-template-columns: 31% 1fr; gap: var(--gap); }
.df-header svg { width: 100%; }
.df-charge { color: var(--muted); font-size: .92em; margin-top: .18em; }
.df-link { color: var(--gold); margin-top: .18em; }
.df-pills { display: flex; gap: .5em; grid-column: 1/-1; }
.df-pills span {
  background: #ffffff12; padding: .35em .65em; border-radius: 2em; color: #D5D7E0;
  font-size: .88em; white-space: nowrap; text-overflow: ellipsis; overflow: hidden;
}
.df-pills span:first-child { flex: none; max-width: 50%; }
.df-modes { grid-template-columns: repeat(5,minmax(0,1fr)); gap: .4em; }
.df-modes button {
  display: flex; flex-direction: column; align-items: center; justify-content: center;
  gap: .3em; padding: .48em .1em; font-size: .86em;
}
.df-modes i { display: block; width: 10px; height: 10px; border-radius: 50%; }
.df-qam {
  --gap: 9px;
  display: flex; flex-direction: column; gap: var(--gap); font-size: 14px;
  padding: 16px 15px; width: 100%; max-width: 360px; margin: auto;
  background: linear-gradient(145deg,#252936,#11131a);
}
.df-tiles { gap: 9px; }
.df-tiles > :last-child { grid-column: 1/-1; }
.df-tiles > :not(:last-child) .df-switch, .df-tiles > .df-switch:not(:last-child) {
  display: grid; grid-template-columns: 1fr auto; padding: .72em .85em; border-radius: 15px; min-height: 82px;
  background-image: linear-gradient(155deg,#292e3a99,#1b1f2999);
}
.df-tiles svg { display: block; width: 22px; height: 22px; color: var(--gold); }
.df-tiles .df-switch span:not(:first-child) { grid-area: 2/1/3/-1; }
.df-tiles .df-switch i { justify-self: end; }
.df-tiles > div > button:only-child { height: 100%; }
.df-qam > small { text-align: center; }
.df-qam button.df-primary { min-height: 46px; font-size: 16px; }
.df-drawer-jumps { grid-template-columns: repeat(4,minmax(0,1fr)); gap: 6px; }
.df-drawer-jumps button { min-height: 36px; padding: .35em .2em; font-size: 13px; border-radius: 10px; }

/* Sliding right-anchored drawer stack (keeps live game visible on the left). */
.df-modal {
  width: 100vw !important; height: 100vh !important; max-width: none !important; max-height: none !important;
  padding: 0 !important; margin: 0 !important; background: transparent !important;
}
.df-backdrop {
  position: fixed; inset: 0; width: 100%; height: 100%;
  display: flex; justify-content: flex-end; align-items: stretch;
  background: linear-gradient(90deg, #07090e44 0%, #07090eb0 34%, #07090ed8 100%);
}
.df-scrim-left {
  flex: 1; min-width: 0; display: flex; align-items: center; justify-content: center; padding: 1.2em;
}
.df-side-wheel {
  display: flex; flex-direction: column; align-items: center; gap: .55em;
  padding: 1em 1.1em .85em; border-radius: 1.4em;
  background: #131620c8; border: 1px solid #ffffff22;
  backdrop-filter: blur(18px) saturate(1.25);
  box-shadow: 0 18px 48px #00000070;
  color: #F5F3F0; text-align: center;
}
.df-wheel-title { font-size: .88em; font-weight: 700; color: #DDB898; letter-spacing: .04em; }
.df-side-wheel svg { width: clamp(190px, 19vw, 240px); height: auto; display: block; }
.df-side-wheel .df-sector { cursor: pointer; transition: filter .14s; }
.df-side-wheel .df-sector:hover { filter: brightness(1.18); }
.df-side-wheel small { color: #B4B9C6; font-size: .78em; }
.df-drawer {
  flex: none; width: min(900px, 71vw); height: 100%;
  display: grid; grid-template-rows: auto auto minmax(0,1fr) auto; gap: .7em;
  padding: 1.05em 1.35em .85em;
  font-size: clamp(12px,min(1.18vw,1.9vh),24px);
  background: linear-gradient(160deg, #1b1f2af2, #11141cf7);
  border-left: 1px solid #ffffff26;
  box-shadow: -24px 0 64px #00000090;
  backdrop-filter: blur(22px) saturate(1.25);
  animation: df-slide-in .2s cubic-bezier(.22,1,.36,1);
}
@keyframes df-slide-in { from { transform: translateX(36px); opacity: .75; } }
.df-drawer-top {
  display: flex; align-items: center; gap: .55em;
  padding-bottom: .5em; border-bottom: 1px solid var(--line);
}
.df-drawer-top .df-bumper {
  width: auto; min-height: 2em; padding: .28em .72em;
  font: 700 .86em monospace; color: var(--gold); border-color: #ddb89855; background: #ddb89814;
}
.df-channel-strip { flex: 1; display: grid; grid-template-columns: repeat(5,minmax(0,1fr)); gap: .4em; }
.df-channel-strip .df-ch {
  min-height: 2.25em; padding: .35em .45em; font-size: .88em;
  display: flex; align-items: center; justify-content: center; gap: .38em;
  border-radius: .65em; background: #ffffff0a; border-color: #ffffff14;
}
.df-channel-strip .df-ch b { font: 700 .85em monospace; opacity: .75; }
.df-drawer-head {
  display: flex; align-items: center; justify-content: space-between; gap: .9em;
}
.df-drawer-title { min-width: 0; }
.df-drawer-head h1 { font-size: 1.45em; margin: 0; line-height: 1.25; display: flex; align-items: baseline; gap: .45em; }
.df-drawer-head h1 b { font: 700 .78em monospace; color: var(--gold); }
.df-status-chip {
  flex: none; display: flex; align-items: center; gap: .5em;
  padding: .4em .75em; border-radius: 999px;
  background: #ffffff0e; border: 1px solid var(--line); font-size: .86em;
}
.df-status-chip i { display: block; width: 8px; height: 8px; border-radius: 50%; }
.df-status-chip small { display: inline; font-size: .92em; }
.df-drawer main {
  display: grid; gap: .85em; grid-template-rows: minmax(min-content,1fr);
  min-height: 0; overflow-y: auto; overflow-x: hidden; padding: .3em .25em .4em;
}
.df-cards { gap: .9em; }
.df-drawer section {
  display: flex; flex-direction: column; gap: var(--gap); min-width: 0;
  padding: 1.05em 1.15em; justify-content: space-between;
  border-radius: 1.05em; border: 1px solid var(--line);
  background: linear-gradient(155deg,#252a36cc,#181c26cc);
  transition: border-color .16s, box-shadow .16s;
}
.df-drawer section:is(:hover,:focus-within) { border-color: #ddb89899; box-shadow: 0 6px 22px #0003; }
.df-drawer h2, .df-drawer h4 { margin: 0; color: var(--gold); }
.df-drawer h2 { display: flex; align-items: center; justify-content: space-between; font-size: 1.18em; }
.df-drawer h2 small { font-size: .68em; font-weight: normal; }
.df-drawer .df-diagnostics { font-size: .9em; gap: .42em; }
.df-diagnostics .df-grid:first-of-type { align-items: start; }
.df-metrics { overflow-wrap: anywhere; }
.df-drawer .df-deck {
  display: grid; grid-template-columns: repeat(2,minmax(0,1fr)); padding: .9em 1.05em; font-size: .92em;
}
.df-drawer .df-gyro { grid-template-columns: repeat(3,minmax(0,1fr)); }
.df-deck .df-choice { grid-template-columns: auto minmax(0,1fr); }
.df-params { font-size: .9em; }
.df-params > :last-child:nth-child(odd) { grid-column: 1/-1; }
.df-graph { display: flex; flex-direction: column; gap: .45em; flex: 1; min-height: 6.2em; }
.df-graph > div { display: flex; justify-content: space-between; align-items: center; gap: .5em; color: var(--muted); font-size: .88em; }
.df-graph b { color: var(--gold); }
.df-graph svg {
  flex: 1; min-height: 4.8em; height: 0; width: 100%; border-radius: .65em;
  background: linear-gradient(#ffffff0d 1px,transparent 1px),linear-gradient(90deg,#ffffff0d 1px,transparent 1px),#10131ae0;
  background-size: 10% 25%;
}
.df-drawer footer {
  display: flex; align-items: center; justify-content: space-between; gap: .45em; flex-wrap: nowrap;
  padding: .55em .85em; margin: 0 -.3em; border-radius: .75em;
  background: #0b0e14e0; border: 1px solid #ffffff12; font-size: .84em;
}
.df-drawer footer button {
  color: var(--gold); background: transparent; border: none; width: auto;
  min-height: 1.9em; padding: .2em .45em; white-space: nowrap;
}
.df-hint-chip { color: var(--muted); white-space: nowrap; }
`;
