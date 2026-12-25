// Decky host only. The UI, hooks and callable names come from the production ESM.
const h = React.createElement;
const jsx = (type, props, key) => h(type, key == null ? props : { ...props, key });
window.SP_JSX = { jsx, jsxs: jsx, Fragment: React.Fragment };
window.SP_REACT = React;
window.SP_REACTDOM = ReactDOM;

function resize() {
  document.documentElement.style.setProperty("--scale", Math.min(innerWidth / 1280, innerHeight / 800));
}
resize();
window.addEventListener("resize", resize);

let timer;
function toast({ body }) {
  const el = document.querySelector("#toast");
  el.textContent = body;
  clearTimeout(timer);
  timer = setTimeout(() => el.textContent = "", 3000);
}

const callable = method => async (...args) => {
  const reply = await fetch("/rpc", {
    method: "POST", headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ method, args }),
  });
  if (!reply.ok) throw new Error(method + " · HTTP " + reply.status);
  return reply.json();
};
window.__DECKY_SECRET_INTERNALS_DO_NOT_USE_OR_YOU_WILL_BE_FIRED_deckyLoaderAPIInit = {
  connect: _version => ({ _version, callable, toaster: { toast } }),
};

const stack = [];
const root = ReactDOM.createRoot(document.querySelector("#root"));
const active = () => document.querySelector(".layer:not([inert]), #qam:not([inert])");
const controls = "button:enabled, input:enabled, select:enabled";

function render() {
  root.render(h(React.Fragment, null,
    h("div", { id: "qam", inert: stack.length ? "" : undefined }, React.cloneElement(plugin.content)),
    stack.map(({ element, close }, index) =>
      h("div", { className: "layer", key: index, inert: index < stack.length - 1 ? "" : undefined },
        React.cloneElement(element, { closeModal: close })))));
}

function showModal(element, parent, options) {
  const previous = document.activeElement;
  function close() {
    if (stack.at(-1)?.close !== close) return;
    stack.pop();
    render();
    options?.fnOnClose?.();
    requestAnimationFrame(() => previous?.focus());
  }
  stack.push({ element, close });
  render();
  requestAnimationFrame(() => active()?.querySelector(".df-active, .dialog button")?.focus());
}

function Dropdown({ menuLabel, selectedOption, strDefaultLabel, rgOptions, onChange }) {
  const index = rgOptions.findIndex(o => o.data === selectedOption);
  return h("select", { "aria-label": menuLabel, value: index, onChange: e => onChange(rgOptions[e.target.value]) },
    index < 0 && h("option", { value: -1, disabled: true }, strDefaultLabel),
    rgOptions.map(({ label }, i) => h("option", { key: i, value: i }, label)));
}

function SliderField({ label, min, max, step, value, showValue, valueSuffix, onChange }) {
  return h("div", { className: "slider" }, h("span", null, label),
    h("input", { "aria-label": label, type: "range", min, max, step, value,
      onChange: e => onChange(e.target.valueAsNumber) }),
    showValue && h("output", null, value + valueSuffix));
}

const Button = ({ className, style, onClick, disabled, children }) =>
  h("button", { className, style, onClick, disabled }, children);
const GamepadButton = { BUMPER_LEFT: 4, BUMPER_RIGHT: 5 };

function Focusable({ onButtonDown, onSecondaryButton, onOptionsButton, onCancel, ...props }) {
  React.useEffect(() => {
    function press(event) {
      if (stack.length !== 1) return;
      switch (event.detail.button) {
        case 1: return onCancel();
        case 2: return onSecondaryButton();
        case 3: return onOptionsButton();
        default: onButtonDown(event);
      }
    }
    window.addEventListener("deckbutton", press);
    return () => window.removeEventListener("deckbutton", press);
  });
  return h("div", props);
}

window.DFL = {
  GamepadButton, Router: {}, showModal, Dropdown, SliderField, Focusable,
  useQuickAccessVisible: () => !stack.length,
  DialogButton: Button, ButtonItem: Button, DialogHeader: "h2", DialogBody: "div",
  PanelSection: ({ children }) => children, PanelSectionRow: "div",
  ModalRoot: ({ className, children }) => h("div", { className: className || "dialog" }, children),
  ConfirmModal: ({ strTitle, strDescription, strOKButtonText, strCancelButtonText, onOK, closeModal }) =>
    h("div", { className: "dialog" }, h("h2", null, strTitle), h("p", null, strDescription),
      h("button", { onClick: closeModal }, strCancelButtonText),
      h("button", { onClick: () => { closeModal(); onOK(); } }, strOKButtonText)),
};

const { default: register } = await import("/dist/index.js");
const plugin = register();
render();

function move(delta) {
  const items = [...active().querySelectorAll(controls)];
  const pos = items.indexOf(document.activeElement);
  items[pos < 0 ? 0 : (pos + delta + items.length) % items.length]?.focus();
}

function press(button) {
  const el = document.activeElement;
  if (button === 1 && stack.length > 1) return stack.at(-1).close();
  if (button === 0) {
    if (!el.matches(controls)) return move(1);
    if (el.matches("button")) el.click();
    return;
  }
  if (button >= 12 && button <= 15) {
    const delta = button === 12 || button === 14 ? -1 : 1;
    if (button >= 14 && el.matches("select")) {
      const next = el.selectedIndex + delta;
      if (el.options[next] && !el.options[next].disabled) {
        el.selectedIndex = next;
        el.dispatchEvent(new Event("change", { bubbles: true }));
      }
    } else if (button >= 14 && el.matches("input")) {
      el.stepUp(delta);
      el.dispatchEvent(new Event("input", { bubbles: true }));
    } else if (!el.closest("nav") || el.dispatchEvent(new KeyboardEvent("keydown", {
      key: ["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight"][button - 12], bubbles: true, cancelable: true,
    }))) move(delta);
    return;
  }
  window.dispatchEvent(new CustomEvent("deckbutton", { detail: { button } }));
}

window.addEventListener("keydown", event => {
  if (event.defaultPrevented || event.ctrlKey || event.metaKey || event.altKey) return;
  const key = event.key.toLowerCase();
  const button = { escape: 1, x: 2, y: 3, q: 4, e: 5 }[key];
  if (button !== undefined && !event.repeat) press(button);
  if ((key === "arrowup" || key === "arrowdown") && !event.target.matches("select,input")) {
    event.preventDefault();
    move(key === "arrowup" ? -1 : 1);
  }
});

let held = new Set();
function tick() {
  const down = new Set();
  for (const pad of navigator.getGamepads()) {
    if (!pad) continue;
    pad.buttons.forEach(({ pressed }, i) => {
      if (pressed && !held.has(i) && !down.has(i) && document.hasFocus()) press(i);
      if (pressed) down.add(i);
    });
  }
  held = down;
  requestAnimationFrame(tick);
}
tick();
