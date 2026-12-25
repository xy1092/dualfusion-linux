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
const focusableSelector = "button:enabled:not([data-no-spatial]), input:enabled:not([data-no-spatial]), select:enabled:not([data-no-spatial])";

// Explicit adjust mode for sliders and dropdowns: × enters adjust mode, Left/Right edits, ×/○ exits.
let adjusting = null;
function setAdjusting(el) {
  if (adjusting && adjusting !== el) adjusting.removeAttribute("data-adjusting");
  adjusting = el;
  const banner = document.querySelector("#adjust-banner");
  if (adjusting) {
    adjusting.setAttribute("data-adjusting", "true");
    if (banner) banner.textContent = "调整中 · 左右改值 · × / ○ 退出";
  } else if (banner) {
    banner.textContent = "";
  }
}

function render() {
  root.render(h(React.Fragment, null,
    h("div", { id: "qam", inert: stack.length ? "" : undefined }, React.cloneElement(plugin.content)),
    stack.map(({ element, close }, index) =>
      h("div", { className: "layer", key: index, inert: index < stack.length - 1 ? "" : undefined },
        React.cloneElement(element, { closeModal: close })))));
}

function showModal(element, parent, options) {
  setAdjusting(null);
  const previous = document.activeElement;
  function close() {
    if (stack.at(-1)?.close !== close) return;
    setAdjusting(null);
    stack.pop();
    render();
    options?.fnOnClose?.();
    requestAnimationFrame(() => previous?.focus());
  }
  stack.push({ element, close });
  render();
  requestAnimationFrame(() => {
    const scope = active();
    const target = scope?.querySelector("main " + focusableSelector)
      || scope?.querySelector(".dialog " + focusableSelector)
      || scope?.querySelector(focusableSelector);
    target?.focus();
  });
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
    if (!onButtonDown && !onSecondaryButton && !onOptionsButton && !onCancel) return;
    function press(event) {
      if (stack.length !== 1) return;
      switch (event.detail.button) {
        case 1: return onCancel?.();
        case 2: return onSecondaryButton?.();
        case 3: return onOptionsButton?.();
        default: onButtonDown?.(event);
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

function visibleControls() {
  const scope = active();
  if (!scope) return [];
  const rootEl = scope.querySelector(".df-drawer main") || scope.querySelector(".dialog") || scope;
  return [...rootEl.querySelectorAll(focusableSelector)].filter(el => {
    if (el.closest("[data-no-spatial]")) return false;
    const r = el.getBoundingClientRect();
    return r.width > 0 && r.height > 0;
  });
}

// True 2D geometric spatial navigation: freely move focus Up/Down/Left/Right across cards & rows.
function spatialMove(dir) {
  const items = visibleControls();
  if (!items.length) return;
  const current = document.activeElement;
  if (!current || !items.includes(current)) {
    items[0].focus();
    items[0].scrollIntoView({ block: "nearest", inline: "nearest" });
    return;
  }
  const a = current.getBoundingClientRect();
  const acx = a.left + a.width / 2;
  const acy = a.top + a.height / 2;

  let best = null;
  let bestScore = Infinity;

  for (const el of items) {
    if (el === current) continue;
    const b = el.getBoundingClientRect();
    const bcx = b.left + b.width / 2;
    const bcy = b.top + b.height / 2;

    let primary = 0;
    let secondary = 0;
    let overlap = false;

    if (dir === "up") {
      if (b.bottom > a.top + 4 && bcy >= acy - 2) continue;
      primary = Math.max(0, a.top - b.bottom) + Math.max(0, acy - bcy) * 0.35;
      overlap = !(b.right < a.left + 2 || b.left > a.right - 2);
      secondary = overlap ? Math.abs(bcx - acx) * 0.45 : Math.abs(bcx - acx);
    } else if (dir === "down") {
      if (b.top < a.bottom - 4 && bcy <= acy + 2) continue;
      primary = Math.max(0, b.top - a.bottom) + Math.max(0, bcy - acy) * 0.35;
      overlap = !(b.right < a.left + 2 || b.left > a.right - 2);
      secondary = overlap ? Math.abs(bcx - acx) * 0.45 : Math.abs(bcx - acx);
    } else if (dir === "left") {
      if (b.right > a.left + 4 && bcx >= acx - 2) continue;
      primary = Math.max(0, a.left - b.right) + Math.max(0, acx - bcx) * 0.35;
      overlap = !(b.bottom < a.top + 2 || b.top > a.bottom - 2);
      secondary = overlap ? Math.abs(bcy - acy) * 0.45 : Math.abs(bcy - acy);
    } else if (dir === "right") {
      if (b.left < a.right - 4 && bcx <= acx + 2) continue;
      primary = Math.max(0, b.left - a.right) + Math.max(0, bcx - acx) * 0.35;
      overlap = !(b.bottom < a.top + 2 || b.top > a.bottom - 2);
      secondary = overlap ? Math.abs(bcy - acy) * 0.45 : Math.abs(bcy - acy);
    }

    const score = primary + secondary * 2.4 + (overlap ? 0 : 40);
    if (score < bestScore) {
      bestScore = score;
      best = el;
    }
  }

  if (best) {
    best.focus();
    best.scrollIntoView({ block: "nearest", inline: "nearest" });
  }
}

function adjustFocused(delta) {
  if (!adjusting || !adjusting.isConnected) {
    setAdjusting(null);
    return;
  }
  if (adjusting.matches("select")) {
    let next = adjusting.selectedIndex + delta;
    while (adjusting.options[next] && adjusting.options[next].disabled) next += delta;
    if (adjusting.options[next]) {
      adjusting.selectedIndex = next;
      adjusting.dispatchEvent(new Event("change", { bubbles: true }));
    }
  } else if (adjusting.matches("input[type=range]")) {
    const span = Number(adjusting.max) - Number(adjusting.min);
    const step = Number(adjusting.step) || 1;
    const jumps = span >= 50 ? Math.max(1, Math.round(span / 25 / step)) : 1;
    for (let k = 0; k < jumps; k++) delta > 0 ? adjusting.stepUp() : adjusting.stepDown();
    adjusting.dispatchEvent(new Event("input", { bubbles: true }));
    adjusting.dispatchEvent(new Event("change", { bubbles: true }));
  }
}

function press(button) {
  if (adjusting && !adjusting.isConnected) setAdjusting(null);
  const el = document.activeElement;

  // B / Circle: exit adjust mode first, then close top modal/drawer.
  if (button === 1) {
    if (adjusting) {
      setAdjusting(null);
      return;
    }
    if (stack.length > 1) return stack.at(-1).close();
    window.dispatchEvent(new CustomEvent("deckbutton", { detail: { button: 1 } }));
    return;
  }

  // A / Cross: confirm button, or toggle explicit adjust mode on slider / select.
  if (button === 0) {
    if (adjusting) {
      setAdjusting(null);
      return;
    }
    if (!el || !el.matches(focusableSelector)) {
      spatialMove("down");
      return;
    }
    if (el.matches("input[type=range], select")) {
      setAdjusting(el);
      return;
    }
    if (el.matches("button")) el.click();
    return;
  }

  // D-Pad / Left-Stick: edit value only when adjusting; otherwise pure 2D free movement.
  if (button >= 12 && button <= 15) {
    const dir = ["up", "down", "left", "right"][button - 12];
    if (adjusting) {
      if (dir === "left" || dir === "right") adjustFocused(dir === "left" ? -1 : 1);
      else if (adjusting.matches("select") && (dir === "up" || dir === "down")) adjustFocused(dir === "up" ? -1 : 1);
      return;
    }
    spatialMove(dir);
    return;
  }

  // L1 / R1 strictly switch drawers (and exit adjust mode cleanly).
  if (button === 4 || button === 5) setAdjusting(null);
  window.dispatchEvent(new CustomEvent("deckbutton", { detail: { button } }));
}

window.addEventListener("keydown", event => {
  if (event.defaultPrevented || event.ctrlKey || event.metaKey || event.altKey) return;
  const key = event.key.toLowerCase();
  const button = { escape: 1, enter: 0, " ": 0, x: 2, y: 3, q: 4, e: 5 }[key];
  if (button !== undefined && !event.repeat) {
    if (button === 0 && event.target.matches("select, input") && !adjusting) {
      event.preventDefault();
      press(0);
      return;
    }
    if (button === 1 && adjusting) {
      event.preventDefault();
      press(1);
      return;
    }
    if (button !== 0) {
      event.preventDefault();
      press(button);
      return;
    }
  }
  const arrow = { arrowup: 12, arrowdown: 13, arrowleft: 14, arrowright: 15 }[key];
  if (arrow !== undefined) {
    event.preventDefault();
    press(arrow);
  }
});

// Right stick drives the floating Side Protocol Wheel (clockwise from top).
const wheelOrder = ["xbox360", "direct", "virtual_ds5", "keyboard", "ds4"];
let wheelAimed = null;
function rightStickMode(rx, ry) {
  if (Math.hypot(rx, ry) < 0.58) return null;
  let angle = Math.atan2(ry, rx) + Math.PI / 2;
  if (angle < 0) angle += Math.PI * 2;
  const step = (Math.PI * 2) / wheelOrder.length;
  return wheelOrder[Math.floor((angle + step / 2) / step) % wheelOrder.length];
}

const held = new Map();
function tick(now = performance.now()) {
  const down = new Set();
  let rAim = null;
  for (const pad of navigator.getGamepads()) {
    if (!pad) continue;
    pad.buttons.forEach(({ pressed }, i) => {
      if (pressed) down.add(i);
    });
    const axes = pad.axes || [];
    if ((axes[1] ?? 0) < -0.55) down.add(12);
    if ((axes[1] ?? 0) > 0.55) down.add(13);
    if ((axes[0] ?? 0) < -0.55) down.add(14);
    if ((axes[0] ?? 0) > 0.55) down.add(15);
    if (stack.length === 1 && document.hasFocus()) {
      const m = rightStickMode(axes[2] ?? 0, axes[3] ?? 0);
      if (m) rAim = m;
    }
  }

  // Right-stick side protocol wheel: tilt to highlight, release to switch immediately!
  if (stack.length === 1 && document.hasFocus()) {
    if (rAim !== wheelAimed) {
      if (rAim) {
        wheelAimed = rAim;
        window.dispatchEvent(new CustomEvent("deckwheel", { detail: { mode: rAim, commit: false } }));
      } else if (wheelAimed) {
        const committed = wheelAimed;
        wheelAimed = null;
        window.dispatchEvent(new CustomEvent("deckwheel", { detail: { mode: committed, commit: true } }));
      }
    }
  } else if (wheelAimed) {
    wheelAimed = null;
    window.dispatchEvent(new CustomEvent("deckwheel", { detail: { mode: null, commit: false } }));
  }

  for (const btn of down) {
    const nextAt = held.get(btn);
    if (nextAt === undefined) {
      if (document.hasFocus()) press(btn);
      held.set(btn, btn >= 12 && btn <= 15 ? now + 300 : Infinity);
    } else if (now >= nextAt) {
      if (document.hasFocus()) press(btn);
      held.set(btn, now + 95);
    }
  }
  for (const btn of [...held.keys()]) {
    if (!down.has(btn)) held.delete(btn);
  }
  requestAnimationFrame(tick);
}
tick();
