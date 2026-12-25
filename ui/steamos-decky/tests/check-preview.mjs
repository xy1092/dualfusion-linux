// End-to-end smoke test. Never attach to an existing daemon or preview.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { existsSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath } from "node:url";

const folder = mkdtempSync(join(tmpdir(), "deck-cards-"));
const socket = join(folder, "test.sock");
const children = [];
const errors = [];
function start(command, args, options) {
  const child = spawn(command, args, options);
  children.push(child);
  return child;
}
async function until(check, label) {
  for (let i = 0; i < 150; i++) {
    if (errors.length) throw new Error(errors.join("\n"));
    if (await check()) return;
    await sleep(50);
  }
  throw new Error("Timeout: " + label);
}

try {
  start(process.argv[2] || "dualfusiond", ["--mock", "--socket", socket], {
    env: { ...process.env, XDG_RUNTIME_DIR: folder, XDG_CONFIG_HOME: folder, XDG_STATE_HOME: folder },
    stdio: ["ignore", "ignore", "inherit"],
  });
  await until(() => existsSync(socket), "mock socket");
  const server = start("python3", [fileURLToPath(new URL("live-preview.py", import.meta.url)),
    "--socket", socket, "--port", "0"], { stdio: ["ignore", "pipe", "inherit"] });
  let url;
  server.stdout.on("data", data => { url = String(data).split(" ")[0]; });
  await until(() => url, "preview");
  console.log(url);

  const chrome = start("google-chrome", ["--headless=new", "--remote-debugging-pipe",
    "--no-first-run", "--disable-background-networking", "--user-data-dir=" + join(folder, "chrome")],
    { stdio: ["ignore", "ignore", "ignore", "pipe", "pipe"] });
  let seq = 0, sessionId, buffer = "";
  const pending = new Map();
  chrome.stdio[4].setEncoding("utf8").on("data", chunk => {
    const frames = (buffer + chunk).split("\0");
    buffer = frames.pop();
    for (const frame of frames) {
      const { id, method, params, result, error } = JSON.parse(frame);
      if (id) {
        pending.get(id)?.({ result, error });
        pending.delete(id);
      } else if (method === "Runtime.exceptionThrown" || method === "Runtime.consoleAPICalled" ||
                 (method === "Log.entryAdded" && ["error", "warning"].includes(params.entry.level))) {
        errors.push(frame);
      }
    }
  });
  async function call(method, params = {}) {
    const id = ++seq;
    const response = new Promise(resolve => pending.set(id, resolve));
    chrome.stdio[3].write(JSON.stringify({ id, sessionId, method, params }) + "\0");
    const timer = setTimeout(() => pending.get(id)?.({ error: "Timeout: " + method }), 12000);
    const { result, error } = await response;
    clearTimeout(timer);
    assert.ifError(error);
    return result;
  }
  async function js(expression) {
    const { result, exceptionDetails } = await call("Runtime.evaluate",
      { expression, returnByValue: true, awaitPromise: true });
    assert.ok(!exceptionDetails, result.description);
    return result.value;
  }
  const wait = expression => until(() => js(expression), expression);
  const click = selector => js('document.querySelector("' + selector + '").click()');
  const key = key => call("Input.dispatchKeyEvent", { type: "keyDown", key });
  const pad = async button => {
    await js("window.pressed = " + button);
    await sleep(100);
    await js("window.pressed = -1");
    await sleep(70);
  };
  console.log((await call("Browser.getVersion")).product, "--headless=new");
  const { targetId } = await call("Target.createTarget", { url: "about:blank" });
  ({ sessionId } = await call("Target.attachToTarget", { targetId, flatten: true }));
  for (const domain of ["Page", "Runtime", "Log"]) await call(domain + ".enable");
  await call("Emulation.setDeviceMetricsOverride", { width: 1280, height: 800, deviceScaleFactor: 1, mobile: false });
  await call("Page.navigate", { url });
  await wait("document.querySelector('.df-tiles')?.innerText.includes('模拟')");
  await js("navigator.getGamepads = () => [{buttons:Array.from({length:16},(_,i)=>({pressed:i===window.pressed}))}]");

  async function check(name, selector) {
    await wait('document.querySelector("' + selector + '") !== null');
    await sleep(250);
    const layout = await js('(' + function () {
      const root = document.querySelector(".df-drawer") || document.querySelector("#qam");
      const issues = [];
      for (const el of [document.documentElement, root, ...root.querySelectorAll("*")]) {
        if (!el.clientWidth || el.matches("input, select, svg *")) continue;
        const r = el.getBoundingClientRect();
        const dx = el.scrollWidth - el.clientWidth, dy = el.scrollHeight - el.clientHeight;
        if (r.right > innerWidth + 1 || r.bottom > innerHeight + 1 || r.left < -1 || r.top < -1 || dx > 1 || dy > 1)
          issues.push([el.tagName, el.className, dx, dy, el.textContent.slice(0, 50)]);
      }
      return {
        issues,
        title: root.querySelector(".df-ch.df-active")?.textContent ?? "QAM",
        cards: root.querySelectorAll("main section").length,
        width: root.offsetWidth,
      };
    } + ')()');
    if (process.env.SCREENSHOTS) writeFileSync(join(process.env.SCREENSHOTS, name + ".png"),
      Buffer.from((await call("Page.captureScreenshot")).data, "base64"));
    console.log(name, layout);
    assert.equal(layout.width, name === "qam" ? 360 : 676);
    assert.ok(name === "qam" || layout.cards >= 2);
    assert.equal(layout.issues.length, 0);
  }
  await check("qam", ".df-qam .df-primary");
  await click(".df-qam .df-primary");
  await check("01", "main .df-modes");
  // Test Software Interface & Appearance Settings live CSS variable sync.
  await click(".df-ui-settings-btn");
  await check("01-ui", ".df-accent-row button");
  await click(".df-accent-row button:nth-child(2)");
  await wait("getComputedStyle(document.querySelector('.df-drawer')).getPropertyValue('--gold').trim().toLowerCase() === '#4ce0c6'");
  await click(".df-accent-row button:nth-child(1)");
  await wait("getComputedStyle(document.querySelector('.df-drawer')).getPropertyValue('--gold').trim().toLowerCase() === '#ddb898'");
  await click("main section:first-child button:first-of-type");
  await wait("!!document.querySelector('.df-ui-settings-btn')");
  // Test strict 2D spatial movement: pressing Right from Left card jumps across into Right card.
  const movedRight = await js(`(() => {
    const first = document.querySelector(".df-drawer main section:first-child button:not(:disabled), .df-drawer main section:first-child select");
    first?.focus();
    const before = first?.closest("section");
    window.dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowRight", bubbles: true, cancelable: true }));
    return document.activeElement?.closest("section") !== before;
  })()`);
  assert.ok(movedRight, "ArrowRight should move freely from left card to right card");
  // Test explicit × adjust mode on select/slider: × enters, ○ exits without closing drawer.
  await js(`document.querySelector(".df-drawer main select")?.focus()`);
  await pad(0);
  await wait("document.activeElement?.getAttribute('data-adjusting') === 'true'");
  await pad(1);
  await wait("!document.activeElement?.hasAttribute('data-adjusting') && !!document.querySelector('.df-drawer')");
  // Strict L1 / R1 drawer switching across all 4 SteamOS drawers.
  await pad(5);
  await check("02", ".df-graph svg path[stroke=white]");
  await key("e");
  await check("03", "main h2");
  await pad(5);
  await check("04", ".df-padmap svg");
  // Test Input Test Lock: pressing R1/L1/Circle/D-pad must NOT leave 04 检测 or close drawer.
  await click(".df-lock-btn");
  await wait("document.querySelector('.df-drawer')?.getAttribute('data-test-lock') === 'true'");
  await pad(5);
  await pad(4);
  await pad(1);
  await pad(13);
  await sleep(120);
  const stillLocked = await js("document.querySelector('.df-drawer')?.getAttribute('data-test-lock') === 'true' && document.querySelector('.df-ch.df-active')?.textContent === '检测'");
  assert.ok(stillLocked, "Input Test Lock must swallow R1/L1/Circle/D-pad without switching tabs or closing drawer");
  // Holding Circle (button 1) for 1.3s exits Input Test Lock WITHOUT closing the drawer.
  await js("window.pressed = 1");
  await wait("document.querySelector('.df-drawer') && !document.querySelector('.df-drawer').hasAttribute('data-test-lock')");
  await js("window.pressed = -1");
  await sleep(120);
  assert.ok(await js("!!document.querySelector('.df-drawer')"), "Holding Circle to exit lock must keep drawer open");
  await pad(4);
  await wait("document.querySelector('.df-ch.df-active')?.textContent === '音频'");
  // B closes drawer back to QAM.
  await pad(1);
  await wait("!document.querySelector('.df-drawer') && document.querySelector('.df-tiles')?.innerText.includes('模拟')");
  assert.deepEqual(errors, []);
  console.log("PASS SteamOS slim QAM + 4-drawer studio + live ControllerMap + Input Test Lock + hold-Circle exit");
} finally {
  for (const child of children.reverse()) {
    if (child.exitCode !== null || child.signalCode) continue;
    child.kill();
    await once(child, "exit");
  }
  rmSync(folder, { recursive: true, force: true });
}
