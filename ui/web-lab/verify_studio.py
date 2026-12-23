"""Stdlib-only HTTP, Chrome DevTools pipe and optional isolated daemon checks."""
import argparse
import base64
from contextlib import contextmanager, ExitStack
import json
import os
from pathlib import Path
import select
import subprocess
import sys
import tempfile
import time
from urllib.error import HTTPError
from urllib.request import urlopen, Request

ROOT = Path(__file__).resolve().parent
VIEWS = {
    "wing&expanded=0": ".quick",
    **{f"wing&expanded=1&tab={tab}": ".workspace" for tab in
       ("triggers", "sticks", "mapping", "profiles", "audio", "diag")},
    **{f"anatomy&zone={zone}": ".blueprint" for zone in
       ("triggers", "sticks", "buttons", "paddles", "audio", "touchpad")},
    "steamos&stage=qam": ".qam",
    **{f"steamos&stage=studio&tab={n}": ".deck" for n in range(5)},
    "bento&expanded=0": ".horizon",
    "bento&expanded=1": ".bento",
    "classic": ".classic",
    "wing&radial=1": ".wheel",
}


@contextmanager
def process(args, env, log):
    proc = subprocess.Popen(args, env=env, stdout=subprocess.PIPE, stderr=log, text=True)
    try:
        yield proc
    finally:
        proc.terminate()
        proc.wait(timeout=5)


class Chrome:
    def __init__(self, folder, log):
        self.seq = 0
        self.errors = []
        self.buffer = b""
        self.session = None
        read, self.write = os.pipe()
        self.read, write = os.pipe()
        dup = os.POSIX_SPAWN_DUP2
        args = ["google-chrome", "--headless=new", "--remote-debugging-pipe",
                "--disable-back-forward-cache", "--renderer-process-limit=2",
                "--disable-background-networking", "--no-first-run", "--no-default-browser-check",
                f"--user-data-dir={folder}/chrome", "about:blank"]
        self.pid = os.posix_spawnp(args[0], args, os.environ,
                                   file_actions=[(dup, log.fileno(), 2), (dup, read, 3), (dup, write, 4)])
        os.close(read)
        os.close(write)

    def __enter__(self):
        return self

    def __exit__(self, *_):
        os.close(self.write)
        os.close(self.read)
        os.waitpid(self.pid, 0)

    def call(self, method, **params):
        self.seq += 1
        msg = dict(id=self.seq, method=method, params=params)
        if self.session:
            msg["sessionId"] = self.session
        os.write(self.write, json.dumps(msg).encode() + b"\0")
        while True:
            while b"\0" not in self.buffer:
                if not select.select([self.read], [], [], 12)[0]:
                    raise TimeoutError(method)
                chunk = os.read(self.read, 65536)
                if not chunk:
                    raise RuntimeError("Chrome exited")
                self.buffer += chunk
            raw, self.buffer = self.buffer.split(b"\0", 1)
            msg = json.loads(raw)
            if msg.get("id") == self.seq:
                if "error" in msg:
                    raise RuntimeError(msg["error"])
                return msg["result"]
            event, p = msg.get("method"), msg.get("params", {})
            if event == "Runtime.exceptionThrown":
                self.errors.append(p["exceptionDetails"].get("exception", {}).get("description", str(p)))
            if event == "Log.entryAdded" and p["entry"]["level"] == "error":
                self.errors.append(p["entry"]["text"])
            if event == "Network.loadingFailed":
                self.errors.append(p["errorText"])
            if event == "Network.responseReceived" and p["response"]["status"] >= 400:
                self.errors.append(p["response"]["url"])

    def start(self):
        print(self.call("Browser.getVersion")["product"], "--headless=new")
        target = self.call("Target.createTarget", url="about:blank")["targetId"]
        self.session = self.call("Target.attachToTarget", targetId=target, flatten=True)["sessionId"]
        for feature in ("Page", "Runtime", "Network", "Log"):
            self.call(feature + ".enable")
        self.call("Emulation.setEmulatedMedia", features=[dict(name="prefers-reduced-motion", value="reduce")])

    def js(self, expression):
        response = self.call("Runtime.evaluate", expression=expression, returnByValue=True, awaitPromise=True)
        if "exceptionDetails" in response:
            raise RuntimeError(response["result"].get("description", response))
        return response["result"].get("value")

    def open(self, url):
        self.call("Page.navigate", url=url)
        for _ in range(160):
            if self.js("document.readyState==='complete' && !!document.querySelector('#stage')"):
                self.js("document.fonts.ready.then(()=>new Promise(r=>requestAnimationFrame(()=>r(true))))")
                return
            time.sleep(.025)
        raise TimeoutError(url)


CHECK = r"""
(selector => {
  const errors = [], $ = q=>document.querySelector(q)
  if (!$(selector)) return ['missing '+selector]
  const root=document.documentElement
  if (root.scrollWidth>innerWidth || root.scrollHeight>innerHeight) errors.push('page scroll')
  const stage=$('main').getBoundingClientRect()
  for (const el of document.querySelectorAll('#studio, #studio *, #stage *, #overlay .wheel')) {
    if (!(el instanceof HTMLElement) || !el.clientWidth || !el.clientHeight) continue
    const id=el.className || el.dataset.act || el.tagName
    const rect=el.getBoundingClientRect()
    // Classic intentionally has one scrollable subpage; its content must still fit horizontally.
    const drawerContent=el.parentElement.closest('.drawer')
    if (rect.left < -1 || rect.right>innerWidth+1 || (!drawerContent &&
        (rect.bottom>innerHeight+1 || (el.closest('#stage') && rect.top<stage.top-1)))) errors.push(id+' outside viewport')
    if (el.matches('.horizon > *, .quickhead > *, .screen > *, .bento > *')) {
      const parent=el.parentElement.getBoundingClientRect()
      if (rect.left<parent.left-1 || rect.right>parent.right+1 ||
          rect.top<parent.top-1 || rect.bottom>parent.bottom+1) errors.push(id+' outside parent')
    }
    if (el.scrollWidth>el.clientWidth+1) errors.push(id+' width '+el.scrollWidth+'/'+el.clientWidth)
    if (el.scrollHeight>el.clientHeight+1 && !el.matches('.drawer,.back,.venn,.orb,.front,.gem'))
      errors.push(id+' height '+el.scrollHeight+'/'+el.clientHeight)
    if (el.matches('button, .pick, h3, .profile, code') && getComputedStyle(el).textOverflow==='ellipsis')
      errors.push(id+' ellipsis')
  }
  const sizes={'.qam':[360,800],'.deck':[1280,800],'.quick':[396],'.workspace':[584],
    '.anatomy':[1080,650],'.horizon':[880,54],'.bento':[1120,600],'.classic':[422]}
  for (const [key,[w,h]] of Object.entries(sizes)) {
    const el=$(key)
    if (el && (el.offsetWidth!==w || (h && el.offsetHeight!==h))) errors.push(key+' size')
  }
  if ($('.qam') && $('.qam').scrollHeight!==800) errors.push('QAM scroll')
  for (const c of document.querySelectorAll('canvas')) {
    if (c.clientHeight<48 || !c.getContext('2d').getImageData(0,0,c.width,c.height).data.some(Boolean))
      errors.push('empty plot '+c.dataset.plot)
  }
  return errors
})
"""


def http(base, mock):
    with urlopen(base + "/api/ping", timeout=4) as response:
        assert json.load(response)["online"] is mock
    assets = [p for p in ROOT.rglob("*") if p.suffix in (".html", ".js", ".css")]
    for path in assets:
        with urlopen(base + "/" + str(path.relative_to(ROOT))) as response:
            assert response.status == 200 and response.read() == path.read_bytes(), path
    request = Request(base + "/api/rpc", b'{"op":"get_state","id":5}',
                      {"Content-Type": "application/json"})
    try:
        with urlopen(request) as response:
            msg = json.load(response)
            assert mock and msg["id"] == 5 and msg["status"] == "state"
    except HTTPError as e:
        assert not mock and e.code == 503
    print(f"PASS HTTP: {len(assets)} assets, ping, RPC (mock={mock})")


def interactions(browser, base, mock):
    browser.open(base + "/?edition=wing")
    def click(action):
        browser.js(f"""document.querySelector('[data-act="{action}"]').click()""")

    def check(selector):
        errors = browser.js(f"{CHECK}('{selector}')") + browser.errors
        assert not errors, (selector, errors)

    def drag(selector, dx, dy):
        x, y, width, height = browser.js(f"""(() => {{
            const b=document.querySelector({json.dumps(selector)}).getBoundingClientRect()
            return [b.x+b.width/2,b.y+b.height/2,b.width,b.height]
        }})()""")
        for kind in ("mousePressed", "mouseMoved", "mouseReleased"):
            if kind == "mouseMoved":
                x, y = x + width*dx, y + height*dy
            browser.call("Input.dispatchMouseEvent", type=kind, x=x, y=y, button="left",
                         buttons=int(kind != "mouseReleased"), clickCount=1)

    def pad(index):
        browser.js(f"""(async () => {{
          const frame=()=>new Promise(r=>requestAnimationFrame(()=>r(true)))
          const buttons=Array.from({{length:19}},()=>({{pressed:false,value:0}}))
          navigator.getGamepads=()=>[{{index:0,axes:[0,0,0,0],buttons}}]
          buttons[{index}].pressed=true
          await frame()
          buttons[{index}].pressed=false
          await frame()
        }})()""")

    # Use a real held pointer, then release over the same sector.
    x, y = browser.js("""(() => {
        const b=document.querySelector('[data-act="toggle:muted"]').getBoundingClientRect()
        return [b.x+b.width/2,b.y+b.height/2]
    })()""")
    browser.call("Input.dispatchMouseEvent", type="mousePressed", x=x, y=y, button="left", buttons=1)
    browser.js("new Promise(r=>setTimeout(r,520))")
    check(".wheel")
    browser.call("Input.dispatchMouseEvent", type="mouseReleased", x=x, y=y, button="left", buttons=0)
    assert not browser.js("!!document.querySelector('.wheel')")
    click("tab:sticks")
    check(".workspace")
    drag("canvas[data-plot=sticks]", .12, -.24)
    assert browser.js("document.querySelector('[data-bind=Lcurve]').value") == "4"
    click("tab:audio")
    drag("canvas[data-plot=audio]", .32, 0)
    assert int(browser.js("document.querySelector('[data-bind=low]').value")) > 210
    click("set:mode:3")
    click("edition:anatomy")
    check(".g3")
    drag(".part[data-source='15']", .25, -.12)
    check("[data-bind=Rdead]")
    drag(".part[data-name=R2]", 0, .28)
    check('[data-bind=Rforce]')
    drag("canvas[data-plot=triggers]", -.15, .2)
    assert int(browser.js("document.querySelector('[data-bind=Rforce]').value")) < 40
    click("toggle:sync")
    click("set:Reffect:4")
    click("edition:steamos")
    click("studio:0")
    click("tab:1")
    check("[data-bind=Leffect]")
    assert browser.js("document.querySelector('[data-bind=Leffect]').value") == "4"
    for key, selector in [("e", "[data-bind=Lcurve]"), ("Escape", ".qam"), (" ", ".wheel"), ("Enter", ".qam")]:
        browser.js(f"document.body.dispatchEvent(new KeyboardEvent('keydown',{{bubbles:true,key:{key!r}}}))")
        check(selector)
    pad(2)
    check(".deck")
    pad(5)
    check("[data-bind=Lforce]")
    pad(1)
    check(".qam")
    pad(13)
    assert browser.js("document.activeElement.closest('.qam')!==null")
    click("edition:classic")
    for key in ("mapping", "sticks", "triggers", "profiles", "diag", "settings"):
        click("drawer:"+key)
        check(".drawer")
        click("drawer:")
    click("lang")
    click("save")
    for key, value in (("model", 1), ("link", "bt")):
        browser.js(f"""(() => {{
          const el=document.querySelector('[data-bind={key}]')
          el.value='{value}'
          el.dispatchEvent(new Event('change',{{bubbles:true}}))
        }})()""")
    for edition, selector in (("classic",".classic"), ("wing",".quick"), ("anatomy",".bench"),
                              ("steamos",".qam"), ("bento",".bento")):
        click("edition:"+edition)
        if edition=="bento":
            click("expand")
        check(selector)
    click("edition:classic")
    if mock:
        click("connect")
        for _ in range(80):
            if browser.js("document.querySelector('#source').textContent.includes('Live')"):
                break
            time.sleep(.05)
        else:
            raise RuntimeError(browser.js("document.querySelector('#hud').textContent"))
        mode, a2h = browser.js("""(async () => {
          const status=()=>fetch('/api/rpc',{method:'POST',headers:{'Content-Type':'application/json'},
            body:JSON.stringify({op:'get_state'})}).then(r=>r.json()).then(m=>m.data)
          const before=await status()
          const mode=before.effective_mode==='xbox360'?1:0
          document.querySelector('[data-act="set:mode:'+mode+'"]').click()
          document.querySelector('[data-act="toggle:a2h"]').click()
          for(let i=0;i<40;i++) {
            const current=await status()
            if (current.audio_to_haptics.enabled!==before.audio_to_haptics.enabled)
              return [current.effective_mode===['xbox360','direct'][mode],true]
            await new Promise(r=>setTimeout(r,50))
          }
          return [false,false]
        })()""")
        assert mode and a2h, "mock mode / A2H write failed"
        click("connect")
        check(".g3")
    print("PASS interactions: shared state, drag, sync, navigation, gamepad, radial, drawers, Edge/BT" + (", mock Live IPC" if mock else ""))


def verify(args, folder, log):
    with ExitStack() as stack:
        env = dict(os.environ, **{k:folder for k in
                   ("XDG_RUNTIME_DIR", "XDG_CONFIG_HOME", "XDG_STATE_HOME", "HOME")})
        if args.mock:
            stack.enter_context(process([args.mock, "--mock"], env, log))
            for _ in range(100):
                if Path(folder, "dualfusion.sock").exists():
                    break
                time.sleep(.03)
        server = stack.enter_context(process([sys.executable, str(ROOT/"server.py"), "--port", "0"], env, log))
        base = server.stdout.readline().strip()
        http(base, bool(args.mock))
        browser = stack.enter_context(Chrome(folder, log))
        browser.start()
        failures = total = 0
        for lang, width, height in [("zh", 1440, 900), ("en", 1280, 800)]:
            browser.call("Emulation.setDeviceMetricsOverride", width=width, height=height,
                         deviceScaleFactor=1, mobile=False)
            for view, selector in VIEWS.items():
                total += 1
                browser.errors.clear()
                browser.open(f"{base}/?edition={view}&lang={lang}")
                errors = browser.js(f"{CHECK}('{selector}')") + browser.errors
                failures += bool(errors)
                print("FAIL" if errors else "PASS", lang, view, "; ".join(errors))
                if args.shots:
                    args.shots.mkdir(parents=True, exist_ok=True)
                    png = browser.call("Page.captureScreenshot", format="png")["data"]
                    (args.shots / f"{lang}-{view}.png").write_bytes(base64.b64decode(png))
        print(f"Views: {total-failures}/{total}")
        interactions(browser, base, args.mock)
        if failures:
            raise SystemExit(1)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--shots", type=Path)
    parser.add_argument("--mock", metavar="DAEMON", help="run isolated dualfusiond --mock")
    with tempfile.TemporaryDirectory() as tmp, tempfile.TemporaryFile() as log:
        try:
            verify(parser.parse_args(), tmp, log)
        except Exception:
            log.seek(0)
            print(log.read().decode(errors="replace")[-1000:], file=sys.stderr)
            raise
