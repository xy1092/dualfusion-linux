import {s, ui, t, model, esc, names} from '../state.js'
import {orb, jewels} from '../widgets/dual-orb.js'
import {row, cols, btn, pill, title, icon, levels, slider, select, toggle, transport, hidden, hide, poll, mic, mute} from '../widgets/ui.js'
import {sides, sync, override, test, gyro, mapping, profiles, diag, audio, edge, label, touchpad} from '../panels.js'
import {plot, effects, curves} from '../widgets/curves.js'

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
    ${btn('studio:1',icon('square',20)+t('打开全屏调校台 · 试射场','Open studio & firing range'),'primary launch')}
  </aside>`
}

function triggerArena() {
  const side=ui.side
  const available=!ui.live || s.impulseProfile
  return `<div class="deck-fused stack">
    <div class="deck-arena">
      <div class="deck-range-wrap">
        <canvas id="range" width="1920" height="792" aria-label="${t('移动准星，点击试射','Aim and click to fire')}"></canvas>
      </div>
      <section class="panel stack deck-curve">
        ${row(sides(true),sync())}
        <div class="trace">${plot('triggers',side)}<i></i></div>
        ${select(side+'effect',effects,t('阻力模式','Resistance'))}
      </section>
    </div>
    <section class="panel deck-controls">
      <div class="stack">
        ${slider(side+'start',t('阻力起点','Start'),0,90)}
        ${slider(side+'force',t('力度','Force'))}
        ${cols(slider(side+'hair','Hair',0,50),slider(side+'rapid','Rapid',0,50))}
      </div>
      <div class="stack">
        <fieldset class="deck-impulse" ${available?'':'disabled'}>
          ${toggle('xbox_impulse_triggers','Xbox Series · 0B13　'+t('冲击扳机','Impulse triggers'))}
          ${available?slider('xbox_impulse_strength',t('冲击强度','Impulse strength')):
            '<small>'+t('需要支持 T23 的守护进程','Requires a T23 daemon')+'</small>'}
        </fieldset>
        ${row(override(),test())}
      </div>
    </section>
  </div>`
}

function stickArena() {
  const side=ui.side
  return `<div class="deck-fused stack">
    <div class="deck-arena">
      <div class="deck-range-wrap">
        <canvas id="range" width="1920" height="792" aria-label="${t('移动准星，点击试射','Aim and click to fire')}"></canvas>
      </div>
      <section class="panel stack deck-curve">
        ${sides(false)}
        ${plot('sticks',side)}
        ${select(side+'curve',curves,t('响应曲线','Curve'))}
      </section>
    </div>
    <section class="panel deck-controls">
      <div class="stack">
        ${slider(side+'dead',t('死区','Deadzone'),0,45)}
        ${slider(side+'anti',t('反死区','Anti-deadzone'),0,45)}
        ${slider(side+'power',t('自定义指数','Custom exponent'),.25,3,'×',.01)}
      </div>
      <div class="stack">
        ${title('sticks',t('体感与辅助瞄准','Gyro & Flick aim'),'<code>'+side+' · '+curves[s[side+'curve']]+'</code>')}
        ${gyro()}
        ${toggle('swap',t('交换左右摇杆','Swap sticks'))}
        <small>${t('上方试射场实时响应当前曲线、死区与 Flick Stick 设定，无需切回游戏验证。','Live firing range above reflects curve, deadzone and Flick Stick in real time.')}</small>
      </div>
    </section>
  </div>`
}

function studio() {
  const index=+ui.tab
  const titles=[t('概览与方案','Overview'),t('扳机与试射场','Trigger range'),t('摇杆与试射场','Aim range'),
    label('mapping'),t('蓝牙 4ch 与诊断','BT & diagnostics')]
  const tabs=titles.map((name,i)=>btn('tab:'+i,`<code>0${i+1}</code> ${name}`,i===index?'on':'')).join('')
  const card=content=>`<section class="panel stack">${content}</section>`
  const pages=[
    ()=>card(orb()+jewels()+row(hide(),poll())+levels())+
      card(title('profiles',label('profiles'))+profiles()+btn('tab:1',icon('triggers',18)+t('进入实时试射场调校 →','Launch live firing range →'),'primary')),
    triggerArena,
    stickArena,
    ()=>card(mapping(true))+card(title('touchpad',label('touchpad'))+touchpad()+edge()),
    ()=>card(title('audio',label('audio'))+audio())+card(title('diag',label('diag'))+diag()+row(mic(),mute())),
  ]
  const fusedPage=index===1||index===2
  return `<div class="deck stack">
    <nav>${btn('bump:-1','L1')}${tabs}${btn('bump:1','R1')}</nav>
    <div class="${fusedPage?'deckfused':'deckcols'}">${pages[index]()}</div>
    <footer>${btn('confirm',icon('close')+t('确认 / 切换','Confirm'))}
      ${btn('back',icon('circle')+t('返回快捷栏','Quick menu'))}
      ${btn('pulse',icon('square')+t('硬件自检脉冲','Test pulse'))}
      ${btn('save',icon('triangle')+t('保存为当前游戏方案','Save for game'))}
      ${btn('wheel',icon('radial')+t('战术罗盘','Compass'))}</footer>
  </div>`
}
export function steamos() {
  return `<div class="screen">${ui.stage==='qam'?qam():studio()}</div>`
}
