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
  await call("Emulation.setDeviceMetricsOverride", { width: 396, height: 524, deviceScaleFactor: 1, mobile: false });
  await call("Page.navigate", { url });

  // Verify Win11-style Primary Flyout renders cleanly with zero overflow at 396x524.
  await wait("document.querySelector('.wf-readout')?.innerText.includes('DualSense')");
  const homeCheck = await js(`(() => {
    const shell = document.querySelector('.wf-shell');
    return {
      overflowX: shell ? shell.scrollWidth > shell.clientWidth + 2 : true,
      overflowY: shell ? shell.scrollHeight > shell.clientHeight + 2 : true,
      modes: document.querySelectorAll('.wf-rail-btn').length,
      readout: document.querySelector('.wf-readout')?.textContent,
    };
  })()`);
  console.log("flyout-home", homeCheck);
  assert.equal(homeCheck.overflowX, false, "Primary flyout horizontal overflow");
  assert.equal(homeCheck.overflowY, false, "Primary flyout vertical overflow");
  assert.equal(homeCheck.modes, 5, "Expected 5 protocol rail items");

  // Clicking the Dual-Orb steps to the next mode in arc order (direct -> virtual_ds5).
  await js(`document.querySelector('[data-orb-cycle]')?.click()`);
  await wait("document.querySelector('.wf-readout')?.innerText.includes('DS5')");
  // Scrolling mouse wheel up on the hero area steps back to Direct, scrolling down steps to DS5.
  await js(`document.querySelector('.wf-hero')?.dispatchEvent(new WheelEvent('wheel', { deltaY: -120, bubbles: true, cancelable: true }))`);
  await wait("document.querySelector('.wf-readout')?.innerText.includes('原生直连')");
  await js(`document.querySelector('[data-mode="xbox360"]')?.click()`);
  await wait("document.querySelector('.wf-readout')?.innerText.includes('Xbox')");
  const virtualCheck = await js(`(() => {
    const shell = document.querySelector('.wf-shell');
    return {
      overflowX: shell ? shell.scrollWidth > shell.clientWidth + 2 : true,
      overflowY: shell ? shell.scrollHeight > shell.clientHeight + 2 : true,
      hasShield: !!document.querySelector('.wf-shield'),
      hasFeel: !!document.querySelector('[data-open-page="feel"]'),
    };
  })()`);
  console.log("flyout-virtual", virtualCheck);
  assert.equal(virtualCheck.overflowX, false, "Virtual flyout horizontal overflow");
  assert.equal(virtualCheck.overflowY, false, "Virtual flyout vertical overflow");
  assert.equal(virtualCheck.hasShield, true, "Expected Hide Physical shield");
  assert.equal(virtualCheck.hasFeel, true, "Expected Triggers & Feel entry");

  // Verify all 4 in-place subpages open cleanly with zero horizontal overflow and navigate back.
  for (const page of ["controls", "feel", "test", "settings"]) {
    await js(`document.querySelector('[data-open-page="${page}"]')?.click()`);
    await wait("!!document.querySelector('.wf-subhead h1')");
    await sleep(160);
    const subCheck = await js(`(() => {
      const main = document.querySelector('.wf-submain');
      return {
        page: "${page}",
        title: document.querySelector('.wf-subhead h1')?.textContent,
        tabs: document.querySelectorAll('.wf-tab').length,
        overflowX: main ? main.scrollWidth > main.clientWidth + 2 : true,
      };
    })()`);
    console.log("flyout-subpage", subCheck);
    assert.ok(subCheck.tabs >= 2, `Expected tabs on ${page}`);
    assert.equal(subCheck.overflowX, false, `Horizontal overflow on ${page}`);
    if (page === "test") {
      assert.ok(await js("!!document.querySelector('.df-padmap-body svg')"), "ControllerMap SVG missing");
    }
    if (page === "settings") {
      await js(`document.querySelector('[data-subtab="appearance"]')?.click()`);
      await wait("!!document.querySelector('[data-accent=\"aurora\"]')");
      await js(`document.querySelector('[data-accent="aurora"]')?.click()`);
      await wait(`getComputedStyle(document.querySelector('.df-app')).getPropertyValue('--gold').trim().toLowerCase() === '#4ce0c6'`);
      await js(`document.querySelector('[data-accent="champagne"]')?.click()`);
      await wait(`getComputedStyle(document.querySelector('.df-app')).getPropertyValue('--gold').trim().toLowerCase() === '#ddb898'`);
    }
    await js(`document.querySelector('[data-back-home]')?.click()`);
    await wait("!!document.querySelector('.wf-orb-stage')");
  }

  assert.deepEqual(errors, []);
  console.log("PASS DualFusion Win11-style Flyout (Direct + Virtual + 4 in-place subpages, zero overflow)");
} finally {
  for (const child of children.reverse()) {
    if (child.exitCode !== null || child.signalCode) continue;
    child.kill();
    await once(child, "exit");
  }
  rmSync(folder, { recursive: true, force: true });
}
