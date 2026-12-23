import {s, ui, t, protocol, connect, monitor, notice, previewValue, change, pulse, save} from './state.js'
import {icon, btn, ib, levelText} from './widgets/ui.js'
import {drawAll, dragCurve} from './widgets/curves.js'
import {pull, callout} from './widgets/controller-svg.js'
import {backdrop} from './widgets/backdrop.js'
import {wheel, highlight} from './widgets/overlays.js'
import {wing} from './editions/wing.js'
import {anatomy, zones} from './editions/anatomy.js'
import {steamos} from './editions/steamos.js'
import {bento} from './editions/bento.js'
import {classic} from './editions/classic.js'
import {tabs, mappingPages} from './panels.js'
import {watchPad, navigate, controls} from './gamepad.js'

const editions={wing,anatomy,steamos,bento,classic}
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
    radial:initial && params.get('radial')==='1',
  })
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
  if (ui.radial) query.set('radial','1')
  if (ui.en) query.set('lang','en')
  if (location.search!=='?'+query) history.replaceState(null,'','?'+query)
}
function chrome() {
  const labels=[t('双翼展开舱','Dual wing'),t('手柄解剖台','Anatomy'),'SteamOS',t('天际栏','Horizon'),t('原版 422','Classic 422')]
  const titles=['NixOS · iNiR',t('直觉点选','Point & tune'),'QAM + 1280 × 800','Niri · Bento',t('对照基线','Baseline')]
  const switcher=Object.keys(editions).map((name,i)=>btn('edition:'+name,
    (i<4?`<b>${'ABCD'[i]}</b>`:'')+labels[i],ui.edition===name?'on':'',titles[i])).join('')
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
    bento:[1152,704],classic:[714,728],steamos:[1280,800]})[ui.edition]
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
  stage.innerHTML=ui.closed?btn('close','DualFusion','reopen primary'):editions[ui.edition]()
  if (opening) $('.workspace')?.classList.add('reveal')
  $('#overlay').innerHTML=ui.radial?wheel():''
  if (ui.radial) highlight(aimed)
  if (top && $('.drawer')) $('.drawer').scrollTop=top
  if (active>=0) {
    const next=controls()
    const same=next.find(el=>(focus.dataset.act && el.dataset.act===focus.dataset.act) ||
      (focus.dataset.bind && el.dataset.bind===focus.dataset.bind))
    const target=same || next[active] || next[0]
    if (same && focus.dataset.adjust) same.dataset.adjust=focus.dataset.adjust
    target?.focus({preventScroll:true})
  }
  else if (focus.dataset.bind) $('#studio [data-bind="'+focus.dataset.bind+'"]')?.focus()
  if (ui.edition==='anatomy') callout($('.part.active') || $('.part'))
  if (lastMode!==s.mode && lastMode>=0 && !matchMedia('(prefers-reduced-motion: reduce)').matches) {
    document.querySelectorAll('.gem strong').forEach(node=>node.animate([
      {transform:'translateY(55px) scale(.35)'},{transform:'translateY(0)'}],270))
    document.querySelectorAll('.front').forEach(node=>node.classList.add('pulse'))
  }
  lastMode=s.mode
  fit()
  drawAll()
  locationSync()
}

function preview() {
  for (const node of stage.querySelectorAll('input')) {
    node.value=s[node.dataset.bind]
    node.style.setProperty('--pct',100*(node.value-node.min)/(node.max-node.min)+'%')
  }
  for (const el of stage.querySelectorAll('[data-value]')) el.textContent=levelText(el.dataset.value,el.dataset.unit)
  for (const el of stage.querySelectorAll('.band')) el.textContent=s.high+' – '+s.low+' Hz'
  drawAll()
}
function commit(key,value) {
  if (key==='source') ui.source=value
  else if (key==='link' && !ui.live) { s.link=value; if (value==='usb') s.fast=true }
  else if (key==='fast' && (s.link!=='usb' || s.busy)) notice(t('请连接 USB 并等待就绪','Connect USB and wait for readiness'))
  else {
    change(key,value)
    if (key==='mode') notice(protocol())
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
  ui.zone=zone
  ui.rear=zone==='paddles' || (ui.rear && (zone==='triggers' || (zone==='buttons' && [8,9].includes(ui.source))))
  render()
}
function back() {
  if (ui.radial) ui.radial=false
  else if (ui.stage==='studio') ui.stage='qam'
  else if (ui.classicTab) ui.classicTab=''
  else if (ui.expanded) ui.expanded=false
  else ui.closed=!ui.closed
}
function action(action) {
  const [op,key,val]=action.split(':')
  switch (op) {
    case 'edition': route(key); break
    case 'toggle': return commit(key,!s[key])
    case 'set': return commit(key,typeof s[key]==='boolean'?Boolean(+val):+val)
    case 'ui':
      if (key==='rear') {
        ui.rear=Boolean(+val)
        return choose({zone:ui.rear?'paddles':'triggers'})
      }
      ui[key]=key==='mapping'?mappingPages[val]:key==='side'?['L','R'][val]:+val
      break
    case 'zone': return choose({zone:key})
    case 'save': save(); break
    case 'pulse': case 'test': return pulse(op==='test')
    case 'auto': return commit('speaker',-1)
    case 'dead': return commit(ui.side+'dead',(s[ui.side+'dead']+2)%46)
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
  if (el.matches('canvas')) dragCurve(el,event,preview,render)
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
  if (!event.deltaY || !event.target.closest('.front,.wheel')) return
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
  if (key==='Square') return action(ui.stage==='studio'?'pulse':ui.edition==='steamos'?'studio:0':'pulse')
  if (key==='Triangle') return action('save')
  if (key==='q'||key==='e') {
    if (ui.stage==='studio') action('bump:'+(key==='q'?-1:1))
  } else navigate(key)
}
document.addEventListener('keydown',event=>{
  if (event.ctrlKey || event.metaKey || event.altKey) return
  const key=event.key
  if (!ui.radial && event.target.closest?.('#studio') && ['Enter','ArrowLeft','ArrowRight','ArrowUp','ArrowDown'].includes(key)) return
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
