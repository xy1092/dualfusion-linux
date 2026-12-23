import {s, ui, t, protocol, connect, monitor, notice, previewValue, change, pulse, save, speakerTest} from './state.js'
import {icon, btn, ib, levelText} from './widgets/ui.js'
import {drawAll, dragCurve} from './widgets/curves.js'
import {pull, callout} from './widgets/controller-svg.js'
import {backdrop} from './widgets/backdrop.js'
import {wheel, highlight} from './widgets/overlays.js'
import {wing} from './editions/wing.js'
import {anatomy, zones} from './editions/anatomy.js'
import {steamos, startSteamTelemetry} from './editions/steamos.js'
import {bento} from './editions/bento.js'
import {orbital,satellites,startOrbital} from './editions/orbital.js'
import {consoleRack,startRack,calibrate} from './editions/console.js'
import {arcDock,slots,startRange} from './editions/arc_dock.js'
import {palette,categories,paletteKey,runCommand,startPalette,updateMatrix} from './editions/palette_ide.js'
import {keystone,states,edges} from './editions/keystone_pill.js'
import {classic} from './editions/classic.js'
import {tabs, mappingPages} from './panels.js'
import {watchPad, navigate, controls} from './gamepad.js'

const editions={wing,anatomy,steamos,bento,orbital,console:consoleRack,arc_dock:arcDock,palette_ide:palette,keystone_pill:keystone,classic}
const $=selector=>document.querySelector(selector)
const stage=$('#stage')
const params=new URLSearchParams(location.search)
function option(key,choices,defaultValue=choices[0]) {
  const value=params.get(key)
  return choices.includes(value)?value:defaultValue
}
let aimed=s.mode
function route(edition,initial=false) {
  const steam=edition==='steamos'
  Object.assign(ui,{
    edition, expanded:initial && params.get('expanded')==='1',
    stage:initial?option('stage',['qam','studio']):'qam',
    tab:initial?(steam?option('tab',['0','1','2','3','4']):option('tab',tabs,'triggers')):steam?'0':'triggers',
    zone:initial?option('zone',zones):zones[0], classicTab:'', compact:false, closed:false,
    satellite:initial?option('satellite',satellites):'triggers', hardware:false, keymap:false,
    stickSide:'R', xray:true, slot:initial?option('slot',slots,'triggers'):'triggers',
    cat:initial?option('cat',categories):'all', q:initial?params.get('q')||'':'',
    result:0, focusQuery:edition==='palette_ide',
    pill:initial?option('pill',states):'rest', edge:initial?option('edge',edges):'top-right',
    hubtab:initial?+option('hubtab',['0','1','2','3','4']):0, pinned:false, toast:'preview',
    radial:initial && params.get('radial')==='1',
  })
  if (['arc_dock','palette_ide'].includes(edition)) ui.side='R'
  ui.rear=ui.zone==='paddles'
  if (ui.rear) ui.source=21
  $('#world').innerHTML=backdrop(edition)
  document.body.dataset.edition=edition
}
function locationSync() {
  const query=new URLSearchParams({edition:ui.edition})
  if (ui.edition==='steamos') query.set('stage',ui.stage)
  if (ui.edition==='anatomy') query.set('zone',ui.zone)
  if (['bento','wing'].includes(ui.edition)) query.set('expanded',Number(ui.expanded))
  if (ui.edition==='wing' || ui.stage==='studio') query.set('tab',ui.tab)
  if (ui.edition==='orbital') query.set('satellite',ui.satellite)
  if (ui.edition==='arc_dock') query.set('slot',ui.slot)
  if (ui.edition==='palette_ide') {
    query.set('cat',ui.cat)
    if (ui.q) query.set('q',ui.q)
  }
  if (ui.edition==='keystone_pill') {
    for (const key of ['pill','edge','hubtab']) query.set(key,ui[key])
  }
  if (ui.radial) query.set('radial','1')
  if (ui.en) query.set('lang','en')
  if (location.search!=='?'+query) history.replaceState(null,'','?'+query)
}
function chrome() {
  const labels=[t('双翼','Wing'),t('解剖','Anatomy'),'SteamOS',t('天际','Horizon'),
    t('星环','Orbital'),t('母带','Rack'),t('试射场','Range'),t('命令台','IDE'),t('灵动药丸','Pill'),t('原版','Classic')]
  const titles=['NixOS · iNiR',t('直觉点选','Point & tune'),'QAM + 1280 × 800','Niri · Bento',
    t('同心星环','Orbital movement'),t('母带推子台','Mastering console'),t('战术底坞','Arc dock'),
    t('键盘命令台','Command palette'),'Keystone · DualOrb','Classic 422 px']
  const switcher=Object.keys(editions).map((name,i)=>btn('edition:'+name,
    (i<9?`<b>${'ABCDEFGHI'[i]}</b>`:'')+labels[i],ui.edition===name?'on':'',titles[i])).join('')
  const picker=(key,choices,value)=>`<select data-bind="${key}" aria-label="${key}" ${ui.live?'disabled':''}>
    ${choices.map(([v,text])=>`<option value="${v}" ${v===value?'selected':''}>${text}</option>`).join('')}</select>`
  return `<div class="wordmark"><i></i>DualFusion</div><nav>${switcher}</nav>
    <div class="simulation">
      <span id="pad" title="WebGamepad" class="${ui.pad?'ready':''}">${icon('pad',19)}</span>
      ${btn('connect','<i class="dot"></i>'+(ui.live?'Live IPC':t('沙盒模拟','Sandbox')),
        (ui.online?'ready ':'')+(ui.live?'on':''),t('连接真守护进程 · Live IPC','Switch Sandbox / Live IPC'),'id="source"')}
      ${picker('link',[['usb',s.fast?'USB 1000 Hz':'USB 250 Hz'],['bt','BT 0x36'],['',t('未连接','Offline')]],s.link)}
      ${picker('model',[[0,'DualSense'],[1,'DualSense Edge']],s.model)}
      ${ib('wheel','radial',t('游戏轮盘 · Space','Wheel · Space'),ui.radial)}
      ${btn('lang',ui.en?'中文':'EN','',t('语言','Language'))}
    </div>`
}

function fit() {
  const main=$('main')
  const [width,height]=({wing:[ui.expanded?1080:500,690],anatomy:[1112,682],
    bento:[1152,704],orbital:[1120,700],console:[1180,660],
    arc_dock:[1280,800],palette_ide:[1160,650],keystone_pill:[1160,740],classic:[714,728],steamos:[1280,800]})[ui.edition]
  const scale=Math.min(1,main.clientWidth/width,main.clientHeight/height)
  main.style.setProperty('--scale',scale)
  stage.style.width=main.clientWidth/scale+'px'
  stage.style.height=main.clientHeight/scale+'px'
}
let lastMode=-1
function render() {
  const active=controls().indexOf(document.activeElement)
  const focus=document.activeElement
  const top=$('.drawer')?.scrollTop
  const opening=!$('.workspace')
  document.documentElement.lang=ui.en?'en':'zh-CN'
  $('#studio').innerHTML=chrome()
  const isPill=ui.edition==='keystone_pill'
  if (isPill) keystone(stage,locationSync)
  else stage.innerHTML=ui.closed?btn('close','DualFusion','reopen primary'):editions[ui.edition]()
  if (opening) $('.workspace')?.classList.add('reveal')
  $('#overlay').innerHTML=ui.radial?wheel():''
  if (ui.radial) highlight(aimed)
  if (top && $('.drawer')) $('.drawer').scrollTop=top
  if (active>=0 && !(isPill && (focus.isConnected || focus.closest('[inert]')))) {
    const next=controls()
    const same=next.find(el=>(focus.dataset.act && el.dataset.act===focus.dataset.act) ||
      (focus.dataset.bind && el.dataset.bind===focus.dataset.bind))
    const target=same || next[active] || next[0]
    if (same && focus.dataset.adjust) same.dataset.adjust=focus.dataset.adjust
    if (!isPill || same) target?.focus({preventScroll:true})
  }
  else if (focus.dataset.bind) $('#studio [data-bind="'+focus.dataset.bind+'"]')?.focus()
  if (!ui.closed && ui.edition==='palette_ide' && focus.id==='query') ui.focusQuery=true
  if (ui.edition==='anatomy') callout($('.part.active') || $('.part'))
  if (lastMode!==s.mode && lastMode>=0 && !matchMedia('(prefers-reduced-motion: reduce)').matches) {
    document.querySelectorAll('.gem strong').forEach(node=>node.animate([
      {transform:'translateY(55px) scale(.35)'},{transform:'translateY(0)'}],270))
    document.querySelectorAll('.front').forEach(node=>{
      node.classList.add('pulse')
      node.addEventListener('animationend',()=>node.classList.remove('pulse'),{once:true})
    })
  }
  lastMode=s.mode
  fit()
  drawAll()
  if (!ui.closed) {
    const start={orbital:startOrbital,console:startRack,arc_dock:startRange,steamos:startSteamTelemetry,palette_ide:startPalette}[ui.edition]
    start?.(stage.firstElementChild,locationSync)
  }
  locationSync()
}

function preview() {
  for (const node of stage.querySelectorAll('input[type=range]')) {
    node.value=s[node.dataset.bind]
    node.style.setProperty('--pct',100*(node.value-node.min)/(node.max-node.min)+'%')
  }
  for (const el of stage.querySelectorAll('[data-value]')) el.textContent=levelText(el.dataset.value,el.dataset.unit)
  for (const el of stage.querySelectorAll('.band')) el.textContent=s.high+' – '+s.low+' Hz'
  drawAll()
  if (['palette_ide','keystone_pill'].includes(ui.edition)) updateMatrix()
}
function commit(key,value) {
  if (key==='source') ui.source=value
  else if (key==='gyroMode') {
    s.gyro=value===2
    s.flick=value===3
    s.stickGyro=value===1
  }
  else if (key==='fast' && (s.link!=='usb' || s.busy)) notice(t('请连接 USB 并等待就绪','Connect USB and wait for readiness'))
  else {
    change(key,value)
    if (key==='mode' && ui.edition!=='keystone_pill') notice(protocol())
  }
  render()
}
function aim(i) {
  if (aimed===i) return
  aimed=i
  if (ui.radial) highlight(i)
}
function choose({zone,side,source}) {
  if (source!==undefined && source!=='') ui.source=+source
  if (side) ui.side=side
  if (zone==='paddles' && (ui.source<19 || ui.source>22)) ui.source=21
  if (zone==='buttons' && ![0,1,2,3,4,5,6,7,8,9,12,13].includes(ui.source)) ui.source=5
  if (ui.edition==='keystone_pill' && ui.hubtab===3 && mappingPages.includes(zone)) ui.mapping=zone
  ui.zone=zone
  ui.rear=zone==='paddles' || (ui.rear && (zone==='triggers' || (zone==='buttons' && [8,9].includes(ui.source))))
  render()
}
function back() {
  if (ui.radial) ui.radial=false
  else if (ui.edition==='keystone_pill') { ui.pill='rest'; ui.pinned=false }
  else if (ui.keymap) ui.keymap=false
  else if (ui.stage==='studio') ui.stage='qam'
  else if (ui.classicTab) ui.classicTab=''
  else if (ui.expanded) ui.expanded=false
  else ui.closed=!ui.closed
}
function action(command) {
  const [op,key,val]=command.split(':')
  switch (op) {
    case 'pill': ui.pill=key; ui.pinned=false; ui.toast='preview'; break
    case 'edge': ui.edge=key; break
    case 'kpin': ui.pinned=!ui.pinned; break
    case 'hubtab': ui.hubtab=+key; break
    case 'keymap': case 'xray': case 'hardware': ui[op]=!ui[op]; break
    case 'satellite': ui.satellite=key; break
    case 'slot': ui.slot=key; break
    case 'shift': ui.slot=slots[(slots.indexOf(ui.slot)+Number(key)+slots.length)%slots.length]; break
    case 'cat': ui.cat=key; ui.q=''; break
    case 'run': return runCommand(+key,action)
    case 'speaker': return speakerTest()
    case 'calibrate': return calibrate()
    case 'edition': route(key); break
    case 'toggle': return commit(key,!s[key])
    case 'set': return commit(key,typeof s[key]==='boolean'?Boolean(+val):+val)
    case 'ui':
      if (key==='rear') {
        ui.rear=Boolean(+val)
        return choose({zone:ui.rear?'paddles':'triggers'})
      }
      ui[key]=key==='mapping'?mappingPages[val]:['side','stickSide'].includes(key)?['L','R'][val]:+val
      break
    case 'zone': return choose({zone:key})
    case 'save': save(); break
    case 'pulse': case 'test': return pulse(op==='test')
    case 'auto': return commit('speaker',-1)
    case 'dead': {
      const field=(ui.edition==='orbital'?ui.stickSide:ui.side)+'dead'
      return commit(field,(s[field]+2)%46)
    }
    case 'drawer': ui.classicTab=key; break
    case 'compact': ui.compact=!ui.compact; break
    case 'close': ui.closed=!ui.closed; break
    case 'lang': ui.en=!ui.en; break
    case 'connect': return connect(render)
    case 'expand': ui.expanded=!ui.expanded; break
    case 'tab':
      if (ui.edition==='wing') ui.expanded=!ui.expanded || ui.tab!==key
      ui.tab=key
      break
    case 'inspect':
      if (ui.edition==='classic') ui.classicTab='diag'
      if (ui.edition==='wing') { ui.tab='diag'; ui.expanded=true }
      if (ui.edition==='steamos') return action('studio:4')
      if (ui.edition==='anatomy') return choose({zone:'audio'})
      break
    case 'studio': ui.stage='studio'; ui.tab=key; break
    case 'bump': ui.tab=String((+ui.tab+Number(key)+5)%5); break
    case 'confirm': return controls()[0]?.focus()
    case 'back': back(); break
    case 'wheel': aimed=s.mode; ui.radial=!ui.radial; break
    case 'compass':
      ui.radial=false
      if (ui.edition==='keystone_pill') { ui.pill='hub'; ui.hubtab=3 }
      else if (ui.edition==='wing') { ui.expanded=true; ui.tab='mapping' }
      else if (ui.edition==='steamos') { ui.stage='studio'; ui.tab='2' }
      break
    case 'choose': ui.radial=false; return commit('mode',+key)
    case 'next': return commit('mode',(s.mode+1)%5)
  }
  render()
}
let muteTimer,held=false
function hold() {
  clearTimeout(muteTimer)
  muteTimer=setTimeout(()=>{
    held=true
    if (!ui.radial) action('wheel')
  },440)
}
function release() {
  clearTimeout(muteTimer)
  if (held && ui.radial) action(aimed===s.mode?'wheel':'choose:'+aimed)
  held=false
}

document.addEventListener('click',event=>{
  const part=event.target.closest('.part')
  if (part) return choose(part.dataset)
  const el=event.target.closest('[data-act]')
  if (el) action(el.dataset.act)
})
document.addEventListener('pointerdown',event=>{
  if (event.button!==0) return
  const el=event.target
  if (ui.edition==='keystone_pill' && ui.pill==='hub' && !ui.pinned && !ui.radial &&
      !el.closest('.kpill,.kp-selector,#studio')) action('pill:rest')
  if (el.matches('canvas[data-plot]')) dragCurve(el,event,preview,render)
  if (el.closest('.part')) pull(el.closest('.part'),event,choose)
  if (el.closest('[data-act="toggle:muted"]')) hold()
})
document.addEventListener('pointerup',release)
document.addEventListener('pointercancel',release)
document.addEventListener('pointerover',event=>{
  const part=event.target.closest('.part')
  if (part) callout(part)
  const item=event.target.closest('[data-act^="choose:"]')
  if (item) aim(+item.dataset.act.split(':')[1])
})
document.addEventListener('input',event=>{
  const el=event.target
  if (el.type!=='range') return
  previewValue(el.dataset.bind,Number(el.value))
  preview()
})
document.addEventListener('change',event=>{
  const {value,dataset:{bind}}=event.target
  if (bind) commit(bind,bind==='link'?value:Number(value))
})
document.addEventListener('wheel',event=>{
  if (!event.deltaY || !event.target.closest('.front,.wheel,.kp-venn .back')) return
  event.preventDefault()
  const i=((ui.radial?aimed:s.mode)+Math.sign(event.deltaY)+5)%5
  if (ui.radial) aim(i)
  else commit('mode',i)
},{passive:false})

function press(key) {
  if (key===' ') return action('wheel')
  if (key==='Backspace'||key==='Escape') {
    if (document.activeElement.dataset.adjust==='true') {
      delete document.activeElement.dataset.adjust
      return
    }
    return action('back')
  }
  if (ui.radial) {
    if (key==='Enter') return action('choose:'+aimed)
    if (key.startsWith('Arrow')) aim((aimed+(['ArrowLeft','ArrowUp'].includes(key)?4:1))%5)
    return
  }
  if (ui.edition==='keystone_pill') {
    if (key==='Enter' && ui.pill==='peek' && !document.activeElement.closest('.kp-view')) return action('pill:hub')
    if (/^[1-5]$/.test(key)) return action('set:mode:'+(Number(key)-1))
    if (key==='m') return action('toggle:muted')
  }
  if (key==='Square') return action(ui.stage==='studio'?'pulse':ui.edition==='steamos'?'studio:0':'pulse')
  if (key==='Triangle') return action('save')
  if (key==='q'||key==='e') {
    if (ui.edition==='arc_dock') action('shift:'+(key==='q'?-1:1))
    else if (ui.stage==='studio') action('bump:'+(key==='q'?-1:1))
  } else navigate(key)
}
document.addEventListener('keydown',event=>{
  if (!ui.radial && ui.edition==='palette_ide' && paletteKey(event,action)) return
  if (event.ctrlKey || event.metaKey || event.altKey) return
  const key=event.key
  if (!ui.radial && event.target.closest?.('#studio') && ['Enter','ArrowLeft','ArrowRight','ArrowUp','ArrowDown'].includes(key)) return
  if (ui.edition==='keystone_pill' && !ui.radial && !event.target.matches?.('input,select') &&
      (/^[1-5m]$/.test(key) || (key==='Enter' && ui.pill==='peek' && !event.target.closest('.kp-view')))) {
    event.preventDefault()
    if (!event.repeat) press(key)
    return
  }
  if (key==='Enter' && !ui.radial && event.target.matches?.('button')) return
  if (key.startsWith('Arrow') || ['Enter','Backspace','Escape',' ','q','e'].includes(key)) {
    event.preventDefault()
    if (!event.repeat || key.startsWith('Arrow')) press(key)
  }
})
window.addEventListener('resize',fit)
ui.en=params.get('lang')==='en'
route(option('edition',Object.keys(editions)),true)
render()
watchPad(press,hold,release,aim)
monitor(render)
