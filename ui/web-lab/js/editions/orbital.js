import {s,ui,t,modes,protocol,model} from '../state.js'
import {btn,icon,ib,row,cols,select,profile,auto,poll,hide,mic,levels,pill,segment,transport} from '../widgets/ui.js'
import {orb,glyph} from '../widgets/dual-orb.js'
import {plot,effects,curves} from '../widgets/curves.js'
import {label,sides,band,bind,mapping,layer,override} from '../panels.js'

export const satellites=['triggers','sticks','audio','mapping']
const tau=2*Math.PI
function movement() {
  const ticks=Array.from({length:121},(_,i)=>{
    const size=i%10===0?12:i%5===0?8:4
    return `<path transform="rotate(${i*2.25-135})" d="M0 -136v${size}" opacity="${size/12}"/>`
  })
  const gems=modes.map((m,i)=>btn('set:mode:'+i,glyph(i),'sat-gem',protocol(i),
    `style="--j:var(--m${i})" aria-pressed="${s.mode===i}"`)).join('')
  return `<div class="movement">
    <div class="serial"><small>DUALFUSION　 /　 E</small><h2>${model()}</h2><code>${transport()}</code></div>
    <div class="calibre">
      <svg viewBox="-170 -170 340 340" class="bezel" fill="none" stroke="currentColor">
        <circle r="147" opacity=".4"/><circle r="142" opacity=".45"/><circle r="116" opacity=".15"/>
        <g class="ticks">${ticks.join('')}</g>
        <path stroke-width="3" d="M137 -24a26 26 0 1 1 0 48"/>
      </svg>
      <canvas class="harmonic" width="680" height="680"></canvas>
      ${orb('large','hardware')}${gems}
    </div>
    <div class="engage"><small>${t('输出协议','ENGAGED')}</small>
      <b style="color:var(--m${s.mode})">${protocol()}</b>
      ${ui.hardware?row(poll(false),hide(),pill('edge','0DF2')):
        btn('hardware',icon('settings')+t('硬件联动','Link controls'))}
    </div>
  </div>`
}

export function orbital() {
  const {side,stickSide}=ui
  function pod(key,body,extra) {
    return `<section data-pod="${key}" class="pod stack ${key===ui.satellite?'engaged':''}">
      ${row(btn('satellite:'+key,icon(key)+label(key),'pod-title'),extra)}
      ${body}</section>`
  }
  const left=pod('triggers',plot('triggers',side)+segment(side+'effect',effects)+
    row(override(),ib('test','diag',t('测试扳机','Test triggers'))),sides(true))
  const right=pod('sticks',plot('sticks',stickSide)+
    row(btn('dead',`<i class="ring" style="--pct:${s[stickSide+'dead']}%"></i>${s[stickSide+'dead']}%`,'',t('死区','Deadzone')),
      select(stickSide+'curve',curves,t('曲线','Curve')))+row(pill('flick','Flick Stick'),pill('gyro',t('鼠标体感','Gyro mouse'))),sides(false))
  const audio=pod('audio',plot('audio')+levels()+row(band(),mic()),pill('a2h','A2H'))
  const map=pod('mapping',row(profile(),auto())+layer()+cols(bind(21,'L'),bind(22,'R'))+
    row(pill('split',t('分区点击','Split click')),pill('swipes',t('四向滑动','Swipes')))+
    btn('keymap',icon('mapping')+t('展开完整键表','Full key map'),'primary'),pill('edge','0DF2'))
  return `<div class="orbital">
    <svg class="leaders" viewBox="0 0 1080 660" fill="none" stroke="#ddb89866">
      <path d="M310 150 Q375 150 429 226 M770 162 Q701 162 651 226 M310 498 Q375 498 429 434 M770 510 Q701 510 651 434"/>
    </svg>
    ${left}${right}${audio}${map}${movement()}
    ${ui.keymap?`<div class="map-shade"><section class="panel stack" role="dialog" aria-modal="true">
      ${row('<h3>'+label('mapping')+'</h3>',ib('keymap','close',t('关闭','Close')))}${mapping()}</section></div>`:''}
  </div>`
}

// A damped rotor keeps angular momentum even if another detent is selected mid-flight.
let position,velocity=0
export function startOrbital(root,syncURL) {
  if (ui.keymap) {
    const shade=root.querySelector('.map-shade')
    for (const child of root.children) child.inert=child!==shade
    if (!shade.contains(document.activeElement)) shade.querySelector('button').focus()
  }
  const dial=root.querySelector('.calibre')
  const gems=dial.querySelectorAll('.sat-gem')
  const ticks=dial.querySelector('.ticks')
  const ctx=dial.querySelector('canvas').getContext('2d')
  ctx.setTransform(2,0,0,2,340,340)
  position ??= s.mode
  const target=s.mode+5*Math.round((position-s.mode)/5)
  const reduced=matchMedia('(prefers-reduced-motion: reduce)').matches
  let last=performance.now()
  root.querySelectorAll('.pod').forEach(pod=>pod.onpointerdown=()=>{
    ui.satellite=pod.dataset.pod
    root.querySelector('.engaged')?.classList.remove('engaged')
    pod.classList.add('engaged')
    syncURL()
  })
  function frame(now) {
    if (!root.isConnected) return
    const dt=Math.min(.03,(now-last)/1000)
    last=now
    velocity+=((target-position)*170-19*velocity)*dt
    position=reduced?target:position+velocity*dt
    ticks.setAttribute('transform','rotate('+(-position*72)+')')
    gems.forEach((el,i)=>{
      const a=(i-position)*tau/5
      el.style.transform=`translate(${147*Math.cos(a)}px,${147*Math.sin(a)}px)`
    })
    ctx.clearRect(-170,-170,340,340)
    const phase=s.paused||!s.link||reduced?0:now*.003
    const strength=s.a2h && s.link && !s.paused?Math.min(12,s.gain*5)*(1-s.threshold/100):0
    for(let j=0;j<3;j++) {
      ctx.beginPath()
      for(let i=0;i<=400;i++) {
        const a=tau*i/400
        const amp=Math.sin(a*9+phase+j)*Math.cos(a*3-phase*.4)
        const r=84+5*j+strength*amp+Math.sin(a*Math.round(s.low/6)-phase*2)*strength*.45
        ctx.lineTo(-17+Math.cos(a)*r,-9+Math.sin(a)*r)
      }
      ctx.strokeStyle=['#ddb89855','#ddb898a0','#ddb89844'][j]
      ctx.stroke()
    }
    requestAnimationFrame(frame)
  }
  frame(last)
}
