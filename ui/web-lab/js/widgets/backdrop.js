// Deterministic illustration for the two simulated desktops.
function landscape() {
  let seed = 711
  const rand = () => (seed=seed*16807%2147483647)/2147483647
  const repeat = (n,fn)=>Array.from({length:n},(_,i)=>fn(i)).join('')
  function ridge(y,color,slope,trees=false) {
    let noise=0
    const edge = repeat(321,i=>{
      noise=noise*.86+rand()*10-5
      const x=i*4, top=y+Math.sin(i/21)*36+Math.sin(i/9)*13+noise+slope*(x-640)
      const height=trees?rand()**3*62:0
      return `L${x} ${top|0} l2 -${height|0} 2 ${height|0}`
    })
    return `<path d="M0 800${edge}V800Z" fill="${color}"/>`
  }
  return `<svg class="landscape" viewBox="0 0 1280 800" preserveAspectRatio="xMidYMid slice">
    <defs>
      <linearGradient id="sky" x2="0" y2="1"><stop stop-color="#344962"/><stop offset=".48" stop-color="#c79279"/>
        <stop offset=".65" stop-color="#f5c891"/><stop offset="1" stop-color="#405367"/></linearGradient>
      <radialGradient id="sun"><stop stop-color="#ffc471" stop-opacity=".68"/><stop offset="1" stop-color="#ffc471" stop-opacity="0"/></radialGradient>
    </defs>
    <path fill="url(#sky)" d="M0 0H1280V800H0Z"/>
    <circle cx="492" cy="350" r="373" fill="url(#sun)"/><circle cx="492" cy="350" r="88" fill="#ffe4af"/>
    ${repeat(94,()=>`<path d="M${rand()*1280|0} ${rand()*370|0}h${rand()*340|0}l-90 3z" fill="#ffe7cf" opacity=".1"/>`)}
    ${ridge(383,'#9d7772',-.07)}${ridge(429,'#765f62',.12)}${ridge(472,'#554e5a',-.21)}
    ${ridge(502,'#383f51',.18,true)}
    <path d="M0 527H1280V800H0Z" fill="#758091"/>
    ${repeat(680,()=>`<path d="M${rand()*1280|0} ${527+rand()*273|0}h${rand()*84|0}" stroke="#ffe2b9" opacity=".23"/>`)}
    ${ridge(624,'#293144',-.28,true)}${ridge(700,'#171e2b',.32,true)}
    <g stroke="#161e2c" fill="#161e2c" stroke-width="5" transform="translate(176 367)">
      <path d="M0 240 28 0H82L110 240M12 112 94 31M15 31 95 112M5 200 98 117M8 116 102 200" fill="none"/>
      <path d="M-17 9H126V0H-17ZM8 0V-51H100V0M-7-51H114L53-72Z"/>
      <path d="M73-55V-140M67-125H82M61-106H86M18-60V-92" stroke-width="2"/>
      <path d="M14-39h80v23H14Z" fill="#deac73"/><path d="M37-42v34m31-34v34"/>
      <circle cx="73" cy="-141" r="3" stroke="none" fill="#fb9273"/>
    </g>
    ${ridge(793,'#101622',.34,true)}
    <g fill="none" stroke="#252332" stroke-width="2">${repeat(9,()=>`<path d="M${320+rand()*220|0} ${200+rand()*106|0}q6 0 9 5 2-5 10-7"/>`)}</g>
  </svg>`
}
const art=landscape()
const scene=`<div class="scene">${art}<div class="mission"><b>01</b> THE LOOKOUT <span>Reach the north ridge</span></div>
  <div class="compass">NW　 ·　 ·　 ·　 N　 ·　 ·　 ·　 NE</div></div>`
export function backdrop(edition) {
  if (['anatomy','arc_dock','palette_ide','console'].includes(edition)) return ''
  if (edition==='steamos') return scene
  if (edition==='keystone_pill') return art
  return `<div class="systembar"><b>niri　　 01　 02　 03</b><span>19:42　 /　 Fri, Nov 06</span><span>PipeWire　 ·　 84%　　 WLAN</span></div>
    <div class="tiling"><div class="terminal"><code>◦　◦　◦　　 kitty　 /　 ~/games</code>
      <pre><b>xy</b> @ graphite
────────────────────────
<b>OS</b>       NixOS
<b>Shell</b>    fish
<b>WM</b>       niri
<b>Audio</b>    PipeWire

<b>❯</b> systemctl --user
  <b>active</b>  dualfusiond
  <b>active</b>  wireplumber
  <b>active</b>  inir

<b>❯</b> ▌</pre></div>${scene}</div>`
}
