import {s,ui,t,protocol,hz} from '../state.js'
import {btn,ib,icon,row,pill,toggle,slider,profile,poll,hide,levels,segment,title} from '../widgets/ui.js'
import {glyph,orb,jewels} from '../widgets/dual-orb.js'
import {controller,callout} from '../widgets/controller-svg.js'
import {panel,label,mapping} from '../panels.js'
import {packetMonitor,updateMatrix} from './palette_ide.js'

export const states=['tucked','rest','peek','hub','toast']
export const edges=['top-right','top','bottom','left','right']
const tabs=()=>[
  t('解剖总览','Anatomy'),t('扳机与 Xbox 冲击','Triggers & Xbox'),
  t('摇杆与体感','Sticks & gyro'),t('映射与背键','Bindings & paddles'),t('4ch 音频与 47B','4ch audio & 47B'),
]

// Non-interactive compact badge: the entire resting surface is one hit target.
function badge() {
  const battery=s.link && s.battery!=null?s.battery:0
  const tint=s.paused?'#64748B':s.model?'#C084FC':'#60A5FA'
  return `<span class="kp-badge" aria-hidden="true" style="--tint:${tint};--j:var(--m${s.mode})">
    <svg viewBox="0 0 40 40" fill="none" stroke-linecap="round" stroke-width="2">
      <g transform="rotate(135 20 20)">
        <circle cx="20" cy="20" r="18" pathLength="100" stroke="#464b57" stroke-dasharray="75 100"/>
        <circle cx="20" cy="20" r="18" pathLength="100" stroke="currentColor" stroke-dasharray="${battery*.75} 100"/>
      </g>
    </svg><span class="gem g${s.mode}"><strong>${glyph(s.mode)}</strong></span></span>`
}

function peek() {
  return `<div class="kp-hero">
      <div class="stack kp-meta">${profile()}${poll(false)}</div>
      <div class="kp-venn">${orb('','next')}</div>
      <div class="stack kp-corner">${hide()}${btn('pill:hub',t('展开大舱','Open hub')+' ↘','primary')}</div>
    </div>
    ${jewels()}
    <div class="kp-sliders">${levels()}</div>
    <div class="row kp-foot">${pill('edge','Edge · 0DF2')}${pill('a2h',t('A2H 触觉','A2H haptics'))}</div>`
}

function impulse() {
  const available=!ui.live || s.impulseProfile
  return `<fieldset class="kp-impulse" ${available?'':'disabled'}>
    ${toggle('xbox_impulse_triggers','Xbox Series · 0B13　'+t('冲击扳机','Impulse triggers'))}
    ${available?slider('xbox_impulse_strength',t('冲击强度','Impulse strength')):
      '<small>'+t('需要支持 T23 的守护进程','Requires a T23 daemon')+'</small>'}
  </fieldset>`
}

function overview(bindings) {
  const part=bindings?'mapping':ui.zone
  const face=segment('rear',[t('正面','Front'),t('背键','Rear')],Number(ui.rear),'ui:rear')
  const left=row(face,profile())+`<div class="blue">${controller(ui.zone)}</div>`+jewels()+row(poll(false),hide())
  const right=title(part,label(part),'<code>'+protocol()+'</code>')+(bindings?mapping():panel(part,true))
  return `<div class="stack">${left}</div><div class="stack">${right}</div>`
}

function hubBody() {
  switch (ui.hubtab) {
    case 0: return overview(false)
    case 1: return `<div class="stack kp-axes">${panel('triggers')+impulse()}</div>`
    case 2: return `<div class="stack kp-axes">${panel('sticks')}</div>`
    case 3: return overview(true)
    case 4: return `<div class="stack">${title('audio',label('audio'))+panel('audio')}</div>${packetMonitor()}`
  }
}

function hub() {
  return `<nav class="kp-tabs">${badge()}${tabs().map((name,i)=>
    btn('hubtab:'+i,'<b>0'+(i+1)+'</b>'+name,i===ui.hubtab?'on':'')).join('')}
    ${btn('kpin',ui.pinned?t('已固定','Pinned'):t('固定','Pin'),ui.pinned?'on':'')}
    ${ib('pill:rest','close',t('收起','Collapse'))}</nav>
    <div class="kp-body" data-tab="${ui.hubtab}">${hubBody()}</div>`
}

function selector(key,values,labels) {
  return `<div>${values.map((value,i)=>btn(key+':'+value,labels[i],ui[key]===value?'on':'')).join('')}</div>`
}

function controls() {
  return `<div>${states.map((value,i)=>btn('pill:'+value,
      (ui.en?['Tucked','Rest','Peek','Hub','Toast']:['贴边潜伏','静息双球','悬停快控','展开大舱','瞬态通知'])[i],
      ui.pill===value?'on':'')).join('')}${btn('wheel',t('罗盘 · Space','Compass · Space'),ui.radial?'on':'')}</div>`+
    selector('edge',edges,ui.en?['Top right','Top','Bottom','Left','Right']:['右上','顶中','底中','左中','右中'])
}

function toast() {
  const mic=ui.toast==='mic'
  const title=mic?(s.muted?t('麦克风静音','Mic muted'):t('麦克风开启','Mic on')):
    (ui.toast==='preview'?protocol(2):protocol())
  const sub=mic?t('麦克风','MIC'):hz()+' Hz'
  return `${badge()}<div class="kp-tmsg"><strong>${title}</strong><code>${sub}</code></div>
    <span class="kp-meter"><i></i><i></i><i></i><i></i><i></i></span>`
}

// Only shared data edits refresh widget markup. Hover, leave and dismissal
// change attributes on the same surface and its existing crossfade layers.
let leaveTimer,breathTimer,toastTimer
function mount(stage,sync) {
  stage.innerHTML=`<div class="keystone">
    <time class="kp-clock" datetime="11:31">11<span>:</span>31</time>
    <section class="kpill" tabindex="0" aria-label="DualFusion">
      ${states.map(name=>`<div class="kp-view kp-${name}" data-view="${name}" inert></div>`).join('')}
    </section>
    <nav class="kp-selector"></nav>
  </div>`
  const root=stage.firstElementChild
  const surface=root.querySelector('.kpill')
  const show=next=>{
    if (!root.isConnected) return
    ui.pill=next
    morph(root,sync)
    sync()
  }
  surface.onpointerenter=event=>{
    clearTimeout(leaveTimer)
    if (!['tucked','rest'].includes(ui.pill) || ui.radial || event.pointerType==='touch') return
    surface.dataset.returnTo=ui.pill
    surface.classList.add('breath')
    breathTimer=setTimeout(()=>show('peek'),90)
  }
  surface.onpointerleave=()=>{
    clearTimeout(breathTimer)
    surface.classList.remove('breath')
    if (ui.pill==='peek') leaveTimer=setTimeout(()=>show(surface.dataset.returnTo||'rest'),260)
  }
  surface.onfocus=surface.onclick=()=>{
    if (['tucked','rest'].includes(ui.pill) && !ui.radial) {
      surface.dataset.returnTo=ui.pill
      show('peek')
    }
  }
  surface.oncontextmenu=event=>{
    event.preventDefault()
    if (!ui.radial) document.querySelector('#studio [data-act="wheel"]')?.click()
  }
  return root
}

function morph(root,sync,restartToast=false) {
  if (root.dataset.pill===ui.pill && root.dataset.edge===ui.edge && !restartToast) return
  clearTimeout(breathTimer)
  clearTimeout(leaveTimer)
  clearTimeout(toastTimer)
  const surface=root.querySelector('.kpill')
  surface.classList.remove('breath')
  root.dataset.edge=ui.edge
  root.dataset.pill=surface.dataset.pill=ui.pill
  for (const view of surface.children) view.inert=view.dataset.view!==ui.pill
  for (const button of root.querySelectorAll('.kp-selector button')) {
    const [key,value]=button.dataset.act.split(':')
    button.classList.toggle('on',key==='wheel'?ui.radial:ui[key]===value)
  }
  if (ui.pill==='toast') toastTimer=setTimeout(()=>{
    if (!root.isConnected) return
    ui.pill=surface.dataset.returnTo==='tucked'?'tucked':'rest'
    morph(root,sync)
    sync()
  },2200)
}

export function keystone(stage,sync) {
  const root=stage.querySelector('.keystone') || mount(stage,sync)
  const surface=root.querySelector('.kpill')
  const prev=root.dataset
  const fromRadial=prev.radial==='true' && !ui.radial
  const changed=prev.live===String(ui.live) && (['tucked','rest','toast'].includes(ui.pill) || fromRadial) &&
      (prev.mode!==String(s.mode) || prev.muted!==String(s.muted))
  if (changed) {
    if (ui.pill==='tucked') surface.dataset.returnTo='tucked'
    ui.toast=prev.muted!==String(s.muted)?'mic':'mode'
    ui.pill='toast'
  }
  Object.assign(prev,{mode:s.mode,muted:s.muted,live:ui.live,radial:String(ui.radial)})
  if (!ui.radial) {
    surface.classList.remove('compass-link')
    surface.style.removeProperty('--j')
  }
  const refresh=(selector,markup)=>{
    const node=root.querySelector(selector)
    if (node.markup!==markup) {
      node.innerHTML=markup
      node.markup=markup
    }
  }
  refresh('.kp-selector',controls())
  refresh('.kp-tucked',`<span class="kp-lip" style="--j:var(--m${s.mode})"></span>`)
  refresh('.kp-rest',badge())
  if (!ui.radial) {
    // Re-sync badge markup if radial preview mutated DOM classes in place.
    const rest=root.querySelector('.kp-rest')
    rest.innerHTML=badge()
    rest.markup=rest.innerHTML
  }
  refresh('.kp-peek',peek())
  refresh('.kp-toast',toast())
  if (ui.pill==='hub') refresh('.kp-hub',hub())
  morph(root,sync,changed)
  if (ui.pill==='hub') {
    callout(root.querySelector('.part.active') || root.querySelector('.part'))
    updateMatrix()
  }
}
