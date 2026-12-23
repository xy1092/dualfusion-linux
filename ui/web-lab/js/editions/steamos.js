import {s, ui, t, model, esc, names} from '../state.js'
import {orb, jewels} from '../widgets/dual-orb.js'
import {row, cols, btn, pill, title, icon, levels, slider, toggle, transport, hidden, hide, poll, mic, mute} from '../widgets/ui.js'
import {axis, sync, override, test, gyro, mapping, profiles, diag, audio, edge, label, touchpad} from '../panels.js'
import {response, pullTravel} from '../widgets/curves.js'
import {input} from '../gamepad.js'

function qam() {
  function tile(key,ic,text,sub) {
    return btn('toggle:'+key,icon(ic,22)+text+'<b>'+sub+'</b>',s[key]?'on':'')
  }
  const game=ui.live?esc(names()[s.profile]||model()):'Steam · Cyberpunk 2077'
  return `<aside class="qam stack">
    ${row(orb('medium'),`<div class="stack"><h3>${model()} · ${s.link && s.battery!=null?s.battery+'%':'—'}</h3><code>${transport()}</code></div>`)}
    ${btn('studio:0',icon('profiles')+game+'<small>'+(s.auto?t('自动匹配','Auto'):t('手动','Manual'))+'</small>','game-profile')}
    ${jewels()}
    <hr>${levels()}<hr>
    <div class="tiles">
      ${tile('hide','shield',t('隐藏物理','Isolation'),hidden())}
      ${tile('fast','usb','USB 1000 Hz',s.fast?t('开启','On'):t('关闭','Off'))}
      ${tile('edge','pad',t('伪装 Edge','Edge'),s.edge?'0DF2':'Off')}
      ${tile('a2h','audio',t('桌面触觉','Desktop'),s.a2h?'A2H':'Off')}
    </div>
    <div class="row qam-quick">
      ${pill('xbox_impulse_triggers',t('Xbox 冲击 · 0B13','Xbox · 0B13'))}
      ${btn('wheel',icon('radial',16)+t('罗盘 · Space','Compass'))}
    </div>
    ${btn('studio:0',icon('square',20)+t('打开全屏手柄调校台','Open fullscreen studio'),'primary launch')}
  </aside>`
}

function liveCurveCard(kind,side) {
  const trigger=kind==='triggers'
  return `<div class="stack deck-live-card" data-live="${kind}" data-side="${side}">
    ${axis(kind,side)}
    <div class="live-meter"><span>${trigger?t('实时扳机行程','Live trigger travel'):t('实时摇杆位置','Live stick input')}</span>
      <code data-reading="${kind}-${side}">0%</code></div>
  </div>`
}

function triggerDeck() {
  const available=!ui.live || s.impulseProfile
  return `<div class="deckaxes stack">
    ${cols(liveCurveCard('triggers','L'),liveCurveCard('triggers','R'))}
    <div class="deck-bar">
      <fieldset class="deck-impulse" ${available?'':'disabled'}>
        ${toggle('xbox_impulse_triggers','Xbox Series · 0B13　'+t('冲击扳机','Impulse triggers'))}
        ${available?slider('xbox_impulse_strength',t('冲击强度','Impulse strength')):
          '<small>'+t('需要支持 T23 的守护进程','Requires a T23 daemon')+'</small>'}
      </fieldset>
      <div class="row deck-bar-actions">${override()}${sync()}${test()}</div>
    </div>
  </div>`
}

function stickDeck() {
  return `<div class="deckaxes stack">
    ${cols(liveCurveCard('sticks','L'),liveCurveCard('sticks','R'))}
    <div class="row deck-stick-bar">
      ${toggle('swap',t('交换左右摇杆','Swap sticks'))}
      ${gyro()}
    </div>
  </div>`
}

function studio() {
  const index=+ui.tab
  const titles=[t('概览与方案','Overview'),t('自适应扳机','Adaptive triggers'),t('摇杆与体感','Sticks & gyro'),
    label('mapping'),t('蓝牙 4ch 与诊断','BT & diagnostics')]
  const tabs=titles.map((name,i)=>btn('tab:'+i,`<code>0${i+1}</code> ${name}`,i===index?'on':'')).join('')
  const card=content=>`<section class="panel stack">${content}</section>`
  const pages=[
    ()=>card(orb()+jewels()+row(hide(),poll())+levels())+
      card(title('profiles',label('profiles'))+profiles()+btn('tab:1',icon('triggers',18)+t('进入双栏扳机调校 →','Tune adaptive triggers →'),'primary')),
    triggerDeck,
    stickDeck,
    ()=>card(mapping(true))+card(title('touchpad',label('touchpad'))+touchpad()+edge()),
    ()=>card(title('audio',label('audio'))+audio())+card(title('diag',label('diag'))+diag()+row(mic(),mute())),
  ]
  const axesPage=index===1||index===2
  return `<div class="deck stack">
    <nav>${btn('bump:-1','L1')}${tabs}${btn('bump:1','R1')}</nav>
    <div class="${axesPage?'deckfused':'deckcols'}">${pages[index]()}</div>
    <footer>${btn('confirm',icon('close')+t('确认 / 切换','Confirm'))}
      ${btn('back',icon('circle')+t('返回快捷栏','Quick menu'))}
      ${btn('pulse',icon('square')+t('硬件自检脉冲','Test pulse'))}
      ${btn('save',icon('triangle')+t('保存为当前游戏方案','Save for game'))}
      ${btn('wheel',icon('radial')+t('战术罗盘','Compass'))}</footer>
  </div>`
}

export function startSteamTelemetry(root) {
  const cards=[...root.querySelectorAll('.deck-live-card')]
  if (!cards.length) return
  const hovered={L:null,R:null}
  for (const card of cards) {
    const side=card.dataset.side
    const plot=card.querySelector('.plot')
    if (!plot) continue
    plot.classList.add('live-plot')
    let marker=plot.querySelector('.live-marker')
    if (!marker) {
      marker=document.createElement('i')
      marker.className='live-marker'+(card.dataset.live==='sticks'?' stick-dot':'')
      plot.appendChild(marker)
    }
    plot.onpointermove=e=>{
      const box=plot.getBoundingClientRect()
      hovered[side]=Math.min(1,Math.max(0,(e.clientX-box.left-12)/Math.max(1,box.width-24)))
    }
    plot.onpointerleave=()=>{ hovered[side]=null }
  }
  const reduced=matchMedia('(prefers-reduced-motion: reduce)').matches
  function tick(now) {
    if (!root.isConnected) return
    const t0=reduced?0.36:now*0.0014
    for (const card of cards) {
      const kind=card.dataset.live, side=card.dataset.side
      const plot=card.querySelector('.plot')
      const marker=plot?.querySelector('.live-marker')
      const out=card.querySelector(`[data-reading="${kind}-${side}"]`)
      if (!plot || !marker || !out) continue
      const padRaw=kind==='triggers'?(side==='R'?input.R:0):Math.min(1,Math.hypot(input.x-input.zeroX,input.y-input.zeroY))
      const raw=hovered[side]??(padRaw>0.02?padRaw:0.18+0.64*(0.5+0.5*Math.sin(t0+(side==='R'?1.1:0))))
      const pct=Math.round(raw*100)
      out.textContent=pct+'%'
      const w=plot.clientWidth, h=plot.clientHeight
      if (kind==='triggers') {
        const travel=pullTravel(raw,side)
        marker.style.left=(12+travel*(w-24))+'px'
      } else {
        const y=response(raw,side)
        marker.style.left=(12+raw*(w-24))+'px'
        marker.style.top=(h-24-y*(h-38))+'px'
      }
    }
    if (!reduced) requestAnimationFrame(tick)
  }
  tick(performance.now())
}

export function steamos() {
  return `<div class="screen">${ui.stage==='qam'?qam():studio()}</div>`
}
