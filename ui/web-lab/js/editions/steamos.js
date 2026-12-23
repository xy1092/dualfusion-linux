import {s, ui, t, model, esc, names} from '../state.js'
import {orb, jewels} from '../widgets/dual-orb.js'
import {row, btn, title, icon, levels, transport, hidden, hide, poll, mic, mute} from '../widgets/ui.js'
import {axes, mapping, profiles, diag, audio, edge, label, touchpad} from '../panels.js'

function qam() {
  function tile(key,ic,text,sub) {
    return btn('toggle:'+key,icon(ic,23)+text+'<b>'+sub+'</b>',s[key]?'on':'')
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
    ${btn('studio:0',icon('square',20)+t('打开全屏手柄调校舱','Open fullscreen studio'),'primary launch')}
  </aside>`
}

function studio() {
  const index=+ui.tab
  const titles=[t('概览与方案','Overview'),t('自适应扳机','Triggers'),t('摇杆与体感','Sticks & gyro'),
    label('mapping'),t('蓝牙 4ch 与诊断','BT & diagnostics')]
  const tabs=titles.map((name,i)=>btn('tab:'+i,`<code>0${i+1}</code> ${name}`,i===index?'on':'')).join('')
  const card=content=>`<section class="panel stack">${content}</section>`
  const pages=[
    ()=>card(orb()+jewels()+row(hide(),poll())+levels())+card(title('profiles',label('profiles'))+profiles()),
    ()=>axes('triggers'),()=>axes('sticks'),
    ()=>card(mapping(true))+card(title('touchpad',label('touchpad'))+touchpad()+edge()),
    ()=>card(title('audio',label('audio'))+audio())+card(title('diag',label('diag'))+diag()+row(mic(),mute())),
  ]
  const axesPage=index===1||index===2
  return `<div class="deck stack">
    <nav>${btn('bump:-1','L1')}${tabs}${btn('bump:1','R1')}</nav>
    <div class="${axesPage?'deckaxes stack':'deckcols'}">${pages[index]()}</div>
    <footer>${btn('confirm',icon('close')+t('确认 / 切换','Confirm'))}
      ${btn('back',icon('circle')+t('返回快捷栏','Quick menu'))}
      ${btn('pulse',icon('square')+t('硬件自检脉冲','Test pulse'))}
      ${btn('save',icon('triangle')+t('保存为当前游戏方案','Save for game'))}</footer>
  </div>`
}
export function steamos() {
  return `<div class="screen">${ui.stage==='qam'?qam():studio()}</div>`
}
