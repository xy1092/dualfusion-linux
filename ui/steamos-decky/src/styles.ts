// Both surfaces can be mounted at once. Keep Steam's other dialogs untouched.
export const styles = `
.df {
  --gold: #DDB898;
  --muted: #B4B9C6;
  --gap: .6em;
  background: #16181D;
  color: #F5F3F0;
  font-variant-numeric: tabular-nums;
  line-height: 1.28;
}
.df, .df * { box-sizing: border-box; }
.df small { display: block; color: var(--muted); font-size: .86em; overflow-wrap: anywhere; }
.df [role=alert] { color: #FFB180; }
.df button, .df .df-switch {
  width: 100%; min-width: 0; min-height: 2.45em; margin: 0; padding: .42em .65em;
  font: inherit; font-weight: 550; line-height: 1.18; white-space: normal;
  background: #222630; border: 1px solid #353A46; border-radius: .6em;
  color: inherit; box-shadow: none; text-transform: none; letter-spacing: normal;
}
.df button:disabled { opacity: .47; }
.df button:not(:disabled):hover { filter: brightness(1.18); }
.df button:focus, .df .gpfocus, .df button:focus-visible {
  outline: .15em solid #FFF0DC; outline-offset: 1px; z-index: 1;
}
.df .df-primary { background: var(--gold); color: #16181D; font-weight: 700; }
.df .df-switch { display: flex; justify-content: space-between; align-items: center; gap: .5em; text-align: left; }
.df-switch i {
  display: block; flex: none; width: 1.8em; padding: .16em; border-radius: 2em; background: #4A505E;
}
.df-switch i::after {
  content: ""; display: block; height: .78em; width: .78em; border-radius: 100%; background: white;
}
.df-switch i[aria-checked=true] { background: var(--gold); }
.df-switch i[aria-checked=true]::after { margin-left: auto; background: #16181D; }
.df-grid, .df-choice, .df-deck, .df-modes {
  display: grid; grid-template-columns: repeat(2,minmax(0,1fr)); gap: var(--gap);
}
.df-choice { align-items: center; min-height: 2.45em; grid-template-columns: 2fr 3fr; }
.df-choice > * { min-width: 0; overflow-wrap: anywhere; }
.df-slider { min-width: 0; align-self: stretch; }
.df-slider > div { margin: 0; padding: .25em .15em; min-height: 2.5em; font-size: inherit; }
.df-header { display: grid; align-items: center; grid-template-columns: 31% 1fr; gap: var(--gap); }
.df-header svg { width: 100%; }
.df-link { color: var(--gold); margin-top: .25em; }
.df-pills { display: flex; gap: .55em; grid-column: 1/-1; }
.df-pills span {
  background: #292D38; padding: .35em .65em; border-radius: 2em; color: #D5D7E0;
  font-size: .9em; white-space: nowrap; text-overflow: ellipsis; overflow: hidden;
}
.df-pills span:first-child { flex: none; max-width: 50%; }
.df-modes { grid-template-columns: repeat(5,minmax(0,1fr)); gap: .4em; }
.df-modes button { padding: .45em 0; }
.df-modes button span { display: block; font-weight: 800; font-size: 1.3em; }
.df-qam {
  --gap: 8px;
  display: flex; flex-direction: column; gap: var(--gap); font-size: 14px;
  padding: 10px; border-radius: 14px; width: 100%; max-width: 360px; margin: auto;
}
.df-qam .df-grid > :last-child { grid-column: 1/-1; }
.df-qam .df-grid { font-size: 13px; }
.df-qam > small { text-align: center; }
.df-qam .df-primary { min-height: 3em; }
.df-modal {
  width: 100vw !important; height: 100vh !important; max-width: none !important; max-height: none !important;
  padding: 0 !important; margin: 0 !important; background: #15171E !important;
}
.df-studio {
  position: fixed; inset: 0; width: 100vw; height: 100vh; background: #15171E;
  display: grid; grid-template-rows: auto minmax(0,1fr) auto; gap: .8em;
  padding: 1em 1.4em; font-size: clamp(14px,min(1.32vw,2.15vh),38px);
}
.df-studio nav, .df-studio footer { display: flex; align-items: stretch; gap: .4em; }
.df-studio nav button { width: auto; flex: auto; padding: .65em .55em; font-size: .92em; }
.df-studio nav .df-active { color: var(--gold); background: #342E2C; border-color: var(--gold); }
.df-studio main {
  display: grid; gap: .8em; grid-template-rows: minmax(min-content,1fr) auto;
  min-height: 0; overflow-y: auto; padding: .2em;
}
.df-studio .df-cards { gap: 1em; }
.df-studio section {
  min-width: 0; display: flex; flex-direction: column; gap: var(--gap);
  padding: 1em 1.25em; background: #1B1E26; border-radius: 1em; border: 1px solid #2F333F;
}
.df-studio h2, .df-studio h4 { margin: 0; color: var(--gold); }
.df-studio h2 { display: flex; align-items: center; justify-content: space-between; font-size: 1.32em; }
.df-studio h2 small { font-size: .65em; font-weight: normal; }
.df-studio .df-header { font-size: 1.25em; margin-bottom: .4em; }
.df-studio .df-deck {
  display: grid; grid-template-columns: 1fr 1.2fr 1.45fr 1.6fr; padding: .8em; font-size: .92em;
}
.df-studio .df-gyro { grid-template-columns: repeat(3,minmax(0,1fr)); }
.df-deck .df-choice { grid-template-columns: auto 1fr; }
.df-params { font-size: .92em; }
.df-params > :only-child, .df-params > :last-child:nth-child(odd) { grid-column: 1/-1; }
.df-graph { background: #16181D; padding: .65em 1em; border-radius: .7em; }
.df-graph div { display: flex; justify-content: space-between; color: var(--muted); font-size: .9em; }
.df-graph b { color: var(--gold); }
.df-graph svg { display: block; height: 18vh; }
.df-studio footer button { color: var(--gold); background: transparent; border: none; }
`;
