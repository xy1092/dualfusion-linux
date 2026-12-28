// End-to-end smoke test for DualFusion Desktop Studio UI against mock dualfusiond.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { existsSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath } from "node:url";

const folder = mkdtempSync(join(tmpdir(), "df-desktop-test-"));
const socket = join(folder, "dualfusion.sock");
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

  const server = start("python3", [fileURLToPath(new URL("mock-server.py", import.meta.url)),
    "--socket", socket, "--port", "0"], { stdio: ["ignore", "pipe", "inherit"] });
  let url;
  server.stdout.on("data", data => { url = String(data).split(" ")[0]; });
  await until(() => url, "desktop preview server");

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
  const { targetId } = await call("Target.createTarget", { url: "about:blank" });
  ({ sessionId } = await call("Target.attachToTarget", { targetId, flatten: true }));
  for (const domain of ["Page", "Runtime", "Log"]) await call(domain + ".enable");
  await call("Emulation.setDeviceMetricsOverride", { width: 1080, height: 720, deviceScaleFactor: 1, mobile: false });
  await call("Page.navigate", { url });

  await wait("document.querySelector('.df-hero')?.innerText.includes('DualSense')");

  for (const tab of ["overview", "triggers", "audio", "axes", "remap", "diag"]) {
    await js(`document.querySelector('[data-tab="${tab}"]')?.click()`);
    await sleep(220);
    const check = await js(`(() => {
      const main = document.querySelector('.df-main');
      return {
        tab: "${tab}",
        title: document.querySelector('.df-topbar h1')?.textContent,
        cards: document.querySelectorAll('.df-main .df-card').length,
        overflowX: main ? main.scrollWidth > main.clientWidth + 2 : true,
      };
    })()`);
    console.log("desktop-tab", check);
    assert.ok(check.cards >= 1, `Expected cards on ${tab}`);
    assert.equal(check.overflowX, false, `Horizontal overflow on ${tab}`);
  }

  // Verify live theme accent switch on Diagnostics & Settings tab.
  await js(`document.querySelector('[data-accent="aurora"]')?.click()`);
  await wait(`getComputedStyle(document.querySelector('.df-app')).getPropertyValue('--gold').trim().toLowerCase() === '#4ce0c6'`);
  await js(`document.querySelector('[data-accent="champagne"]')?.click()`);
  await wait(`getComputedStyle(document.querySelector('.df-app')).getPropertyValue('--gold').trim().toLowerCase() === '#ddb898'`);

  // Verify live ControllerMap SVG is mounted on Diagnostics tab.
  assert.ok(await js("!!document.querySelector('.df-padmap-body svg')"), "ControllerMap SVG missing");
  assert.deepEqual(errors, []);
  console.log("PASS DualFusion Desktop Studio UI (6 tabs, live ControllerMap, live themes, zero overflow)");
} finally {
  for (const child of children.reverse()) {
    if (child.exitCode !== null || child.signalCode) continue;
    child.kill();
    await once(child, "exit");
  }
  rmSync(folder, { recursive: true, force: true });
}
