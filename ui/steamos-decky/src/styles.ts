// Both surfaces can be mounted at once. Keep Steam's other dialogs untouched.
export const styles = `
.df {
  --gold: #DDB898;
  --ink: #15171e;
  --muted: #bac1cf;
  --line: #ffffff18;
  --gap: .65em;
  color: #f5f3f0;
  font-variant-numeric: tabular-nums;
  line-height: 1.5;
}
.df, .df * { box-sizing: border-box; }
.df small { display: block; color: var(--muted); font-size: .86em; overflow-wrap: anywhere; }
.df [role=alert] { color: #ffb180; }
.df button, .df .df-switch {
  width: 100%; min-width: 0; min-height: 2.65em; margin: 0; padding: .45em .7em;
  font: inherit; font-weight: 550; line-height: 1.45; white-space: normal;
  background: #ffffff09; border: 1px solid var(--line); border-radius: .8em;
  color: inherit; box-shadow: none; text-transform: none; letter-spacing: normal;
}
.df button:disabled { opacity: .55; }
.df button:not(:disabled):hover { background-color: #ffffff16; border-color: var(--gold); }
.df :is(button,select,input):focus, .df .gpfocus {
  outline: .16em solid var(--gold); outline-offset: 2px; z-index: 1;
}
.df button.df-primary, .df nav button.df-active {
  background: var(--gold); color: var(--ink); font-weight: 700;
}
.df button.df-primary:not(:disabled):hover, .df nav button.df-active:hover { background: #edcbad; }
.df .df-switch { display: flex; justify-content: space-between; align-items: center; gap: .45em; text-align: left; }
.df-switch svg { display: none; }
.df-switch small { font-size: .8em; font-weight: normal; margin-top: .3em; white-space: pre-line; }
.df-switch i {
  display: block; flex: none; width: 1.9em; padding: .18em; border-radius: 2em; background: #545b69;
}
.df-switch i::after {
  content: ""; display: block; height: .76em; width: .76em; border-radius: 100%; background: white;
}
.df-switch i[aria-checked=true] { background: var(--gold); }
.df-switch i[aria-checked=true]::after { margin-left: auto; background: var(--ink); }
.df-grid, .df-choice, .df-deck, .df-modes {
  display: grid; grid-template-columns: repeat(2,minmax(0,1fr)); gap: var(--gap);
}
.df-choice { align-items: center; min-height: 2.5em; grid-template-columns: 2fr 3fr; }
.df-choice > *, .df-grid > * { min-width: 0; overflow-wrap: anywhere; }
.df-slider { min-width: 0; align-self: stretch; }
.df-slider > div { margin: 0; padding: .25em .15em; min-height: 2.5em; font-size: inherit; }
.df-header { display: grid; align-items: center; grid-template-columns: 41% 1fr; gap: .7em; }
.df-header svg { width: 100%; }
.df-header strong { font-size: 1.15em; }
.df-link { color: var(--gold); margin-top: .25em; }
.df-charge { margin-top: .3em; color: var(--muted); }
.df-pills { display: flex; gap: .5em; grid-column: 1/-1; min-width: 0; justify-content: center; }
.df-pills span {
  background: #11131a78; padding: .4em .7em; border-radius: 2em; color: #d5d7e0;
  font-size: .9em; white-space: nowrap; text-overflow: ellipsis; overflow: hidden;
}
.df-modes { grid-template-columns: repeat(5,minmax(0,1fr)); gap: .32em; }
.df-modes button {
  display: flex; gap: .32em; justify-content: center; align-items: center; border-radius: 2em; padding: .4em 0;
}
.df-modes i { flex: none; width: .65em; height: .65em; border-radius: 100%; }
.df-qam {
  display: flex; flex-direction: column; gap: 10px; font-size: 14px;
  padding: 18px; width: 100%; max-width: 360px; margin: auto;
  background: linear-gradient(145deg,#252936,#11131a);
}
.df-qam .df-header {
  padding: 1.1em .9em; min-height: 148px; border: 1px solid var(--line); border-radius: 22px;
  background: radial-gradient(ellipse at 20%,#426dab66,transparent 78%),#303644;
}
.df-qam .df-modes { font-size: 12px; }
.df-qam .df-modes button { min-height: 40px; }
.df-tiles { gap: 10px; }
.df-tiles > :last-child { grid-column: 1/-1; }
.df-tiles > :not(:last-child) .df-switch, .df-tiles > .df-switch:not(:last-child) {
  display: grid; grid-template-columns: 1fr auto; padding: .8em .9em; border-radius: 17px; min-height: 88px;
  background-image: linear-gradient(155deg,#292e3a99,#1b1f2999);
}
.df-tiles svg { display: block; width: 23px; height: 23px; color: var(--gold); }
.df-tiles .df-switch span:not(:first-child) { grid-area: 2/1/3/-1; }
.df-tiles .df-switch i { justify-self: end; }
.df-tiles > div > button:only-child { height: 100%; }
.df-qam > small { text-align: center; }
.df-qam button.df-primary { min-height: 54px; font-size: 17px; }
.df-modal {
  width: 100vw !important; height: 100vh !important; max-width: none !important; max-height: none !important;
  padding: 0 !important; margin: 0 !important; background: #12151d !important;
}
.df-studio {
  position: fixed; inset: 0; width: 100vw; height: 100vh; background: #12151d;
  display: grid; grid-template-columns: clamp(210px,19.5vw,268px) minmax(0,1fr);
  grid-template-rows: minmax(0,1fr) 4.25em; font-size: clamp(12px,min(1.25vw,2vh),30px);
}
.df-studio aside, .df-studio nav, .df-work, .df-studio section {
  display: flex; flex-direction: column; gap: var(--gap); min-width: 0;
}
.df-studio aside {
  padding: 1.6em 1em; background: #1c202a; border-right: 1px solid var(--line);
  overflow-y: auto; font-size: min(1em,16px);
}
.df-studio .df-rail-nav { flex: auto; display: flex; flex-direction: column; min-height: 0; }
.df-studio .df-footer-wrap { display: contents; }
.df-studio .df-header { display: flex; flex-direction: column; text-align: center; gap: .4em; }
.df-studio .df-header svg { width: 7.8em; }
.df-studio .df-pills { display: none; }
.df-studio nav { flex: auto; justify-content: center; gap: .75em; }
.df-studio nav button {
  display: flex; align-items: center; gap: .65em; min-height: 4em; text-align: left; padding: .65em;
}
.df-studio nav b { font: 600 .85em monospace; opacity: .75; }
.df-work {
  padding: 1.8em; gap: 1.35em; background: radial-gradient(ellipse at top right,#2e3545,transparent 75%);
}
.df-heading, .df-graph > div { display: flex; justify-content: space-between; align-items: center; gap: .6em; }
.df-heading h1 { font-size: 1.875em; margin: 0; line-height: 1.5; }
.df-heading > div { white-space: nowrap; }
.df-heading button { font: 600 .9em monospace; color: var(--gold); min-height: 2.2em; width: auto; }
.df-studio main {
  display: grid; flex: 1; gap: 1.1em; grid-template-rows: minmax(min-content,1fr);
  min-height: 0; overflow: auto; margin: -.6em; padding: .6em;
}
.df-cards { gap: 1.1em; }
.df-studio section {
  padding: 1.45em; justify-content: space-between; border-radius: 1.25em; border: 1px solid var(--line);
  background: linear-gradient(155deg,#292e3a,#1b1f29); transition: border-color .2s,box-shadow .2s;
}
.df-studio section:is(:hover,:focus-within) { border-color: var(--gold); box-shadow: 0 8px 28px #0003; }
.df-studio h2, .df-studio h4 { margin: 0; color: var(--gold); }
.df-studio h2 { display: flex; align-items: center; justify-content: space-between; font-size: 1.32em; }
.df-studio h2 small { font-size: .65em; font-weight: normal; }
.df-studio .df-diagnostics { font-size: .92em; gap: .45em; }
.df-diagnostics .df-grid:first-of-type { align-items: start; }
.df-metrics { overflow-wrap: anywhere; }
.df-studio .df-deck {
  display: grid; grid-template-columns: 1fr 1.2fr 1.45fr 1.6fr; padding: 1.05em; font-size: .92em;
}
.df-studio .df-gyro { grid-template-columns: repeat(3,minmax(0,1fr)); }
.df-deck .df-choice { grid-template-columns: auto minmax(0,1fr); }
.df-params { font-size: .92em; }
.df-params > :last-child:nth-child(odd) { grid-column: 1/-1; }
.df-graph { display: flex; flex-direction: column; gap: .6em; flex: 1; min-height: 7em; }
.df-graph div { color: var(--muted); font-size: .9em; }
.df-graph b { color: var(--gold); }
.df-graph svg {
  flex: 1; min-height: 5em; height: 0; width: 100%; border-radius: .7em;
  background: linear-gradient(#ffffff0d 1px,transparent 1px),linear-gradient(90deg,#ffffff0d 1px,transparent 1px),#10131ae0;
  background-size: 10% 25%;
}
.df-studio footer {
  grid-column: 1/-1; display: flex; align-items: center; justify-content: space-between;
  padding: 0 2.5em; background: #0e1016;
}
.df-studio footer button { color: var(--gold); background: transparent; border: none; width: auto; }
`;
