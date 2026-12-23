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
    **{f"orbital&satellite={sat}": f".pod.engaged[data-pod={sat}]" for sat in
       ("triggers", "sticks", "audio", "mapping")},
    "console": ".rack",
    **{f"arc_dock&slot={slot}": ".dock" for slot in
       ("protocol", "triggers", "sticks", "mapping", "audio")},
    **{f"palette_ide&cat={cat}": ".matrix" for cat in
       ("all", "protocol", "triggers", "sticks", "mapping", "audio", "profiles", "system")},
    "palette_ide&q=bow": ".command",
    "keystone_pill&pill=tucked&edge=right": ".kpill[data-pill=tucked]",
    "keystone_pill&pill=rest&edge=top-right": ".kpill[data-pill=rest]",
    "keystone_pill&pill=peek&edge=top-right": ".kpill[data-pill=peek]",
    "keystone_pill&pill=peek&edge=left": ".kpill[data-pill=peek]",
    "keystone_pill&pill=rest&edge=top-right&radial=1": ".compass-hud",
    **{f"keystone_pill&pill=hub&edge=top-right&hubtab={n}": f'.kp-body[data-tab="{n}"]' for n in range(5)},
    "keystone_pill&pill=toast&edge=top": ".kpill[data-pill=toast]",
    "keystone_pill&pill=toast&edge=right": ".kpill[data-pill=toast]",
    "keystone_pill&pill=rest&edge=right": ".kpill[data-pill=rest]",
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
    '.orbital':[1080,660],'.calibre':[340,340],'.rack':[1140,620],'.range-screen':[1280,800],
    '.dock':[1220,244],'.ide':[1120,610],'.anatomy':[1080,650],'.horizon':[880,54],'.bento':[1120,600],'.classic':[422]}
  for (const [key,[w,h]] of Object.entries(sizes)) {
    const el=$(key)
    if (el && (el.offsetWidth!==w || (h && el.offsetHeight!==h))) errors.push(key+' size')
  }
  if ($('.qam') && $('.qam').scrollHeight!==800) errors.push('QAM scroll')
  if ($('.dock') && $('.dock').scrollHeight!==$('.dock').clientHeight) errors.push('dock scroll')
  if ($('.matrix') && $('.matrix').children.length!==47) errors.push('state length')
  if (document.querySelectorAll('#studio nav button').length!==10) errors.push('switcher')
  if (innerWidth>=1280 && $('#studio').offsetHeight!==52) errors.push('header wrapped')
  const surface=$('.kpill')
  if (surface) {
    const state=surface.dataset.pill, edge=surface.parentElement.dataset.edge
    const side=['left','right'].includes(edge)
    const [w,h]={tucked:side?[14,72]:[76,14],rest:side?[58,96]:[108,48],
      peek:side?[276,456]:[476,276],hub:[920,616],toast:side?[96,188]:[320,56]}[state]
    if (surface.offsetWidth!==w || surface.offsetHeight!==h) errors.push('pill size')
    const a=surface.getBoundingClientRect()
    for (const other of ['.kp-clock','.kp-selector']) {
      const b=$(other).getBoundingClientRect()
      if (a.left<b.right && a.right>b.left && a.top<b.bottom && a.bottom>b.top)
        errors.push('pill overlaps '+other)
    }
  }
  for (const c of document.querySelectorAll('canvas')) {
    if (c.closest('.kp-view[inert]') && !c.getClientRects().length) continue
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

    def keypress(key, modifiers=0, text=""):
        browser.call("Input.dispatchKeyEvent", type="keyDown", key=key, modifiers=modifiers, text=text)
        browser.call("Input.dispatchKeyEvent", type="keyUp", key=key, modifiers=modifiers)

    def wait(ms):
        browser.js(f"new Promise(r=>setTimeout(r,{ms}))")

    def packet():
        return browser.js("[...document.querySelectorAll('[data-byte]')].map(el=>parseInt(el.textContent,16))")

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
    check("[data-bind=Reffect]")
    check(".live-marker")
    click("toggle:xbox_impulse_triggers")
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
                              ("steamos",".qam"), ("bento",".bento"), ("orbital",".calibre"),
                              ("console",".rack"), ("arc_dock",".dock"), ("palette_ide",".matrix"),
                              ("keystone_pill",".kpill")):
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

    browser.call("Emulation.setEmulatedMedia", features=[dict(name="prefers-reduced-motion", value="no-preference")])
    browser.open(base + "/?edition=orbital")
    click("set:mode:2")
    assert browser.js("document.querySelector('.sat-gem[aria-pressed=true]').getBoundingClientRect().y > document.querySelector('.calibre').getBoundingClientRect().y+195")
    wait(950)
    check(".g2")
    assert browser.js("""(() => {
        const ring=document.querySelector('.calibre').getBoundingClientRect()
        const gem=document.querySelector('.sat-gem[aria-pressed=true]').getBoundingClientRect()
        return gem.x>ring.x+ring.width*.8 && Math.abs(gem.y+gem.height/2-ring.y-ring.height/2)<1
    })()""")
    click("hardware")
    check(".engage .poll")
    click("keymap")
    check(".map-shade")
    keypress("Escape")
    click("edition:console")
    click("xray")
    assert not browser.js("!!document.querySelector('.exploded')")
    drag('[data-bind=rumble]', 0, .28)
    assert int(browser.js("document.querySelector('[data-bind=rumble]').value")) < 40
    for side in ("L", "R"):
        x, y, height = browser.js(f"""(() => {{
          const b=document.querySelector('[data-pull={side}] div').getBoundingClientRect()
          return [b.x+b.width/2,b.y,b.height]
        }})()""")
        browser.call("Input.dispatchMouseEvent", type="mousePressed", x=x, y=y+height*.4, button="left", buttons=1)
        assert browser.js(f"document.querySelector('[data-pull={side}] div').classList.contains('loading')")
        browser.call("Input.dispatchMouseEvent", type="mouseMoved", x=x, y=y+height*.94, button="left", buttons=1)
        assert browser.js(f"document.querySelector('[data-pull={side}]').dataset.break") == "true"
        browser.call("Input.dispatchMouseEvent", type="mouseReleased", x=x, y=y+height*.94, button="left")
    print("PASS instruments: orbital detent, link, keymap, rack drag, Weapon and Bow breaks")

    click("edition:arc_dock")
    drag("#range", 0, 0)
    wait(330)
    assert browser.js("document.querySelector('#range').dataset.hits") == "1"
    pad(5)
    check(".dock [data-bind=Rdead]")
    browser.js("""(async () => {
        const pad={index:0,axes:[0,0,.8,0],buttons:Array.from({length:19},()=>({value:0,pressed:false}))}
        navigator.getGamepads=()=>[pad]
        const frame=()=>new Promise(r=>requestAnimationFrame(()=>r(true)))
        await frame()
        pad.buttons[7].value=1
        await frame()
        await frame()
        pad.buttons[7].value=0
        pad.axes[2]=0
        await frame()
    })()""")
    assert browser.js("document.querySelector('#range').dataset.shots") == "2"
    assert browser.js("document.querySelector('#range').dataset.aim") != "640,264"
    print("PASS range: mouse hit, bumper, simulated right-stick aim and R2 firing")

    click("edition:palette_ide")
    assert browser.js("document.activeElement.id") == "query"
    # Independent fixtures: crates/dualfusion-proto/src/tests/outputs.rs
    vectors = browser.js("""import('./js/widgets/output47.js').then(({triggerBlock:f})=>
      [[0],[1,3,0,7],[2,2,8,4],[3,2,6,6,5],[4,4,0,7,0,120],[2,1,8,4]].map(a=>Array.from(f(...a))))""")
    expected = [[5],[1,3,7],[0x25,4,1,4],[0x22,68,0,46],[6,120,7,4],[5]]
    assert vectors == [row+[0]*(11-len(row)) for row in expected]
    before=packet()
    assert len(before)==47 and before[:2]==[255,199] and before[44:]==[221,184,152]
    drag("[data-bind=green]", .3, 0)
    assert [i for i,(a,b) in enumerate(zip(before,packet())) if a!=b]==[45]
    click("toggle:muted")
    assert packet()[8:10]==[1,16]
    keypress("/")
    for ch in "1000":
        keypress(ch,text=ch)
    assert browser.js("document.querySelector('#query').value")=="1000"
    keypress("Escape")
    keypress("/")
    browser.call("Input.insertText", text="wpn")
    keypress("Enter")
    assert packet()[10]==0x25 and packet()[21]==0x25
    keypress("/")
    browser.call("Input.insertText", text="bow")
    keypress("Enter")
    assert packet()[10]==0x22
    keypress("3")
    keypress("e", 2)
    keypress("h", 2)
    click("cat:protocol")
    check(".g2")
    assert browser.js("document.querySelector('[data-act=\"toggle:edge\"]').ariaPressed") == "true"
    print("PASS palette: shortcuts, fuzzy search, 47 bytes, RGB and mic diffs, Rust trigger fixtures")
    for width in (1440, 1600):
        browser.call("Emulation.setDeviceMetricsOverride", width=width, height=900,
                     deviceScaleFactor=1, mobile=False)
        for _ in range(2):
            click("lang")
            check(".ide")
            assert browser.js("""new Set([...document.querySelectorAll('#studio nav button')]
              .map(el=>el.offsetTop)).size""") == 1
    print("PASS switcher: all ten tabs on one row at 1440 and 1600 in both languages")

    def move(selector):
        x, y = browser.js(f"""(() => {{
            const b=document.querySelector({json.dumps(selector)}).getBoundingClientRect()
            return [b.x+b.width/2,b.y+b.height/2]
        }})()""")
        browser.call("Input.dispatchMouseEvent", type="mouseMoved", x=x, y=y)

    for lang in ("zh", "en"):
        browser.open(f"{base}/?edition=keystone_pill&lang={lang}")
        check(".kpill[data-pill=tucked]")
        browser.js("window.original=document.querySelector('.kpill')")
        move(".kpill")
        wait(650)
        check(".kpill[data-pill=peek]")
        assert browser.js("original.offsetWidth>440")
        move(".kp-clock")
        wait(100)
        assert browser.js("original.dataset.pill==='peek'")
        move(".kpill")
        wait(300)
        check(".kpill[data-pill=peek]")
        drag('.kp-corner [data-act="pill:hub"]', 0, 0)
        wait(560)
        check(".kpill[data-pill=hub]")
        assert browser.js("original.offsetWidth>860")
        click("hubtab:1")
        click("toggle:xbox_impulse_triggers")
        drag("[data-bind=xbox_impulse_strength]", -.2, 0)
        assert browser.js("document.querySelector('[data-bind=xbox_impulse_strength]').value<50")
        click("hubtab:4")
        check(".matrix")
        click("toggle:muted")
        assert packet()[8:10]==[1,16]
        keypress("Escape")
        wait(430)
        check(".kpill[data-pill=rest]")
        assert browser.js("original===document.querySelector('.kpill') && original.offsetWidth<130")
        move(".kpill")
        wait(650)
        move(".kp-clock")
        wait(700)
        check(".kpill[data-pill=rest]")
        keypress("3")
        wait(420)
        check(".kpill[data-pill=toast]")
        assert browser.js("document.querySelector('.kp-toast').textContent.includes('DS5')")
        keypress("m")
        wait(2650)
        check(".kpill[data-pill=rest]")
        click("edge:left")
        wait(420)
        check(".kpill")
        click("pill:peek")
        wait(570)
        check(".kpill[data-pill=peek]")
        assert browser.js("document.querySelector('.kpill').offsetWidth===276 && document.querySelector('.kpill').offsetHeight===456")
        keypress("Enter")
        wait(560)
        check(".kpill[data-pill=hub]")
        click("kpin")
        drag(".kp-clock", 0, 0)
        check(".kpill[data-pill=hub]")
        click("kpin")
        drag(".kp-clock", 0, 0)
        wait(420)
        check(".kpill[data-pill=rest]")
        keypress(" ")
        check(".compass-hud")
        assert browser.js("document.querySelector('.kpill').classList.contains('compass-link')")
        keypress("ArrowRight")
        keypress("Enter")
        wait(420)
        check(".kpill[data-pill=toast]")
        assert browser.js("original===document.querySelector('.kpill')")
        print("PASS Keystone:", lang, "pointer hover/grace/leave, side-blade, compass-link, hub, impulse, 47B, Esc, toast, pin, outside")
    assert not browser.errors, browser.errors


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
