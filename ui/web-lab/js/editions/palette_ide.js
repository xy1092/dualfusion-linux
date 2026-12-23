import {s,ui,t,esc,modes,protocol,names,hz} from '../state.js'
import {btn,icon,row,cols,profile,auto,poll,hide,toggle,mute,levels,slider} from '../widgets/ui.js'
import {jewels,orb} from '../widgets/dual-orb.js'
import {effects,curves,drawAll} from '../widgets/curves.js'
import {hist,panel,label} from '../panels.js'
import {output47,hex} from '../widgets/output47.js'

export const categories=['all','protocol','triggers','sticks','mapping','audio','profiles','system']
const title=key=>({all:t('全局总览','Overview'),protocol:t('协议与隔离','Protocol'),
  system:t('硬件与灯光','Hardware')})[key]||label(key)
const categoryIcon=key=>({all:'grid',protocol:'pad',system:'diag'})[key]||key
function catalog() {
  return [
    ...modes.map((m,i)=>['protocol',protocol(i),'set:mode:'+i,m[0]+' '+m[3]]),
    ['protocol',t('隐藏物理手柄','Hide physical pad'),'toggle:hide','hide isolation'],
    ['protocol',t('伪装 Edge','Emulate Edge')+' · 0DF2','toggle:edge','edge'],
    ['system','USB · 1000 Hz','toggle:fast','1000 polling'],
    ...effects.map((name,i)=>['triggers',ui.side+'2 · '+name,'set:'+ui.side+'effect:'+i,
      [t('关闭','Off'),t('反馈','Feedback'),t('武器','Weapon')+' 0x25',t('弓弦','Bow')+' 0x22',t('震动','Vibration')][i]]),
    ['triggers',t('同步扳机','Link triggers'),'toggle:sync','sync'],
    ['sticks','Flick Stick','toggle:flick','flick 甩枪'],
    ['sticks',t('鼠标体感','Gyro mouse'),'toggle:gyro','gyro'],
    ...curves.map((name,i)=>['sticks',ui.side+' · '+name,'set:'+ui.side+'curve:'+i,'curve 摇杆']),
    ['all',t('震动强度','Rumble level'),'cat:all','rumble intensity'],
    ['all',t('扬声器音量','Speaker volume'),'cat:all','speaker volume'],
    ['sticks',t('摇杆死区和反死区','Deadzone / anti-deadzone'),'cat:sticks','deadzone'],
    ['triggers',t('扳机力度与起点','Trigger force and start'),'cat:triggers','force travel snap'],
    ['audio',t('频带与增益','Passband and gain'),'cat:audio','lowpass highpass gain'],
    ['audio',t('音频转触觉','Audio haptics')+' · A2H','toggle:a2h','a2h dsp'],
    ['audio',t('切换耳机','Switch headset'),'toggle:headset','headset opus'],
    ['audio',t('麦克风静音','Mute mic'),'toggle:muted','mic led'],
    ['system',t('灯条','Lightbar')+' · RGB','toggle:light','lightbar'],
    ['system',t('暂停输出','Pause output'),'toggle:paused','pause'],
    ['mapping',label('mapping'),'cat:mapping','chords bind paddle 和弦'],
    ['profiles',label('profiles'),'cat:profiles','profile'],
  ]
}

function score(text,query) {
  const full=text.toLowerCase()
  if (full.includes(query)) return full.indexOf(query)
  let i=0
  for(const ch of query) {
    i=full.indexOf(ch,i)+1
    if (!i) return Infinity
  }
  return 100+i
}
function matches() {
  const query=ui.q.trim().toLowerCase()
  return catalog().map(([cat,name,action,aliases])=>({cat,name,action,rank:score(name+' '+aliases,query)}))
    .filter(item=>Number.isFinite(item.rank)).sort((a,b)=>a.rank-b.rank).slice(0,7)
}
function tree() {
  const chords=Array.from({length:6},(_,i)=>s['pairOut'+i]).filter(Boolean).length
  const badges=['47 B',protocol(),effects[s[ui.side+'effect']],curves[s[ui.side+'curve']],
    chords+' '+t('和弦','chords'),s.a2h?'A2H ON':'A2H OFF',names()[s.profile]||'—',hz()+' Hz']
  return categories.map((cat,i)=>btn('cat:'+cat,icon(categoryIcon(cat))+
    `<span>${title(cat)}<small>${esc(badges[i])}</small></span>`,ui.cat===cat?'on':'')).join('')
}
function parameters() {
  if (ui.q.trim()) {
    const results=matches()
    ui.result=Math.min(ui.result,Math.max(0,results.length-1))
    return `<h3>${t('执行命令','Run command')}</h3>`+(results.length?results.map((item,i)=>
      btn('run:'+i,icon(categoryIcon(item.cat))+item.name+'<small>'+title(item.cat)+'</small><kbd>Enter</kbd>',
        'command '+(ui.result===i?'on':''))).join(''):`<p>${t('没有匹配项 · Esc 清空','No matches · Esc to clear')}</p>`)
  }
  const rgb=cols(slider('red','R',0,255,''),slider('green','G',0,255,''))+slider('blue','B',0,255,'')
  const light=row(toggle('light',t('灯条','Lightbar')+' · RGB'),mute())
  switch(ui.cat) {
    case 'all': return row(profile(),auto(),hide())+jewels()+levels()+light+
      cols(slider('red','R',0,255,''),slider('green','G',0,255,''),slider('blue','B',0,255,''))
    case 'protocol': return orb()+jewels()+row(poll(),hide())+toggle('edge','DualSense Edge · 0DF2')
    case 'system': return row(poll(),hide(),toggle('paused',t('暂停','Pause')))+light+rgb+hist()
    default: return panel(ui.cat,true)
  }
}

export function packetMonitor() {
  const cells=Array.from({length:47},(_,i)=>`<button data-byte="${i}"></button>`).join('')
  return `<aside class="monitor stack">
    ${row(orb('medium','cat:system'),`<div><h3>OutputState47</h3><code>0x36 / ${t('编码预览','Preview')}</code></div>`)}
    <div class="matrix">${cells}</div>
    <code class="bitfield"></code>
    <div class="packet-stats"></div>${hist()}
    ${row(btn('pulse',t('震动','Rumble')),btn('test',t('扳机','Trigger')),btn('speaker',t('扬声器','Speaker')))}
  </aside>`
}

export function palette() {
  return `<div class="ide panel">
    <div class="prompt">${icon('mapping',21)}<kbd>Mod D</kbd>
      <input id="query" type="search" autocomplete="off" spellcheck="false" value="${esc(ui.q)}"
        placeholder="${t('搜索命令或参数','Search commands or parameters')} · 1000 / bow / edge / flick / a2h">
      <kbd>1–5</kbd>${t('协议','Mode')}<kbd>Ctrl H</kbd>${t('隐藏','Hide')}<kbd>Ctrl E</kbd>Edge<kbd>/</kbd>
    </div>
    <nav class="tree">${tree()}</nav>
    <section class="stream stack">${parameters()}</section>
    ${packetMonitor()}
  </div>`
}

const byteName=i=>{
  if (i>=10 && i<=20) return 'R2 +'+(i-10)
  if (i>=21 && i<=31) return 'L2 +'+(i-21)
  return ({0:'FLAGS A',1:'FLAGS B',2:'RMB R',3:'RMB L',4:'JACK',5:'SPK',6:'MIC',7:'ROUTE',
    8:'MIC LED',9:'MUTE',36:'POWER',37:'AUDIO',38:'FLAGS C',43:'PLAYER',44:'RED',45:'GREEN',46:'BLUE'})[i]||'DATA'
}
let previous, selected=10
export function updateMatrix() {
  const matrix=document.querySelector('.matrix')
  if (!matrix) return
  const body=output47()
  const cells=matrix.children
  function inspect(i) {
    cells[selected].classList.remove('pin')
    selected=i
    cells[i].classList.add('pin')
    document.querySelector('.bitfield').textContent=`[${i}] ${byteName(i)}  0x${hex(body[i])}  ${body[i].toString(2).padStart(8,'0')}`
  }
  body.forEach((byte,i)=>{
    const el=cells[i]
    el.textContent=hex(byte)
    el.title=`OutputState47[${i}]  /  0x36 +${i+13}`
    el.classList.toggle('nonzero',byte!==0)
    if (previous && previous[i]!==byte) {
      el.animate([{background:'#DDB898',color:'#1C1814'},{background:'#ddb89844',color:'#DDB898'}],780)
    }
    el.onclick=()=>inspect(i)
    el.onpointerenter=()=>inspect(i)
  })
  inspect(selected)
  previous=body
  document.querySelector('.packet-stats').innerHTML=[
    ['L / R',hex(body[3])+' · '+hex(body[2])],['L2 / R2','0x'+hex(body[21])+' · 0x'+hex(body[10])],
    ['Mic LED',hex(body[8])],['RGB','#'+Array.from(body.slice(44),hex).join('')],
  ].map(([k,v])=>`<span>${k}<code>${v}</code></span>`).join('')
}

export function startPalette(root,syncURL) {
  const field=root.querySelector('#query')
  const stream=root.querySelector('.stream')
  field.oninput=()=>{
    ui.q=field.value
    ui.result=0
    stream.innerHTML=parameters()
    drawAll()
    syncURL()
  }
  if (ui.focusQuery) {
    field.focus({preventScroll:true})
    if (field.value) field.setSelectionRange(field.value.length,field.value.length)
    ui.focusQuery=false
  }
  updateMatrix()
}

export function runCommand(index,action) {
  const item=matches()[index]
  if (!item) return
  ui.q=''
  ui.cat=item.cat
  ui.focusQuery=true
  action(item.action)
}

export function paletteKey(e,action) {
  const field=document.querySelector('#query')
  if (!field) return false
  if (e.isComposing && e.target===field) return true
  const key=e.key.toLowerCase()
  if (key==='/' || ((e.metaKey||e.ctrlKey) && key==='d')) {
    field.focus()
    field.select()
  } else if (e.ctrlKey && (key==='h'||key==='e')) {
    action('toggle:'+(key==='h'?'hide':'edge'))
  } else if (/^[1-5]$/.test(key) && (!ui.q || e.target!==field) && !e.ctrlKey && !e.metaKey) {
    // Disambiguate the single-key Xbox shortcut from a typed "1000" search.
    if (key==='1' && e.target===field) {
      setTimeout(()=>{
        if (field.isConnected && document.activeElement===field && field.value==='1') {
          ui.q=''
          action('set:mode:0')
        }
      },350)
      return true
    }
    action('set:mode:'+(Number(key)-1))
  } else if (e.target===field) {
    if (key==='escape') {
      if (ui.q) action('cat:'+ui.cat)
      else document.querySelector('.tree .on').focus()
    }
    else if (key==='enter' && ui.q) runCommand(ui.result,action)
    else if (key==='arrowup'||key==='arrowdown') {
      const dir=key==='arrowup'?-1:1
      if (ui.q) {
        const n=matches().length
        if (n) ui.result=(ui.result+dir+n)%n
        document.querySelector('.stream').innerHTML=parameters()
      } else document.querySelector('.tree .on').focus()
    } else return true
  } else return false
  e.preventDefault()
  return true
}
