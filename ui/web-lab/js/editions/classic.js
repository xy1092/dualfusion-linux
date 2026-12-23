import {ui, s, t, model, protocol} from '../state.js'
import {orb, jewels} from '../widgets/dual-orb.js'
import {row, hide, poll, levels, mute, toggle, slider, btn, icon, ib, transport} from '../widgets/ui.js'
import {panel, label} from '../panels.js'
import {header} from './wing.js'

const pages = ['mapping','sticks','triggers','profiles','diag','settings']
export function classic() {
  const labels = [t('按键与键鼠映射','Button mapping'),t('摇杆曲线与扳机','Sticks & triggers'),
    t('高级手感与扳机','Feel & effects'),label('profiles'),t('硬件诊断与蓝牙','Diagnostics & BT'),label('settings')]
  const key=ui.classicTab
  const back = btn('drawer:',icon('left')+t('返回主面板','Back'),'on')
  const nav = pages.map((page,i)=>btn('drawer:'+page,icon(page)+labels[i]+icon('right',13))).join('')
  const compact=ui.compact && !key
  const drawer=key=== 'diag'?panel('diag')+panel('audio'):key?panel(key,true):''
  return `<div class="reference"><aside><code>CLASSIC / 422 PX</code><h2>${t('单列抽屉','Single drawer')}</h2>
    ${t('进入子页后，主控让位给参数。切换到方案 A，可在调校时保留右侧快捷操作。','Opening a page replaces the quick controls. Compare with A to tune without leaving them behind.')}</aside>
    <section class="panel stack classic">
    ${key?row(back,labels[pages.indexOf(key)]):header(true)}
    ${compact?row(model()+' → '+protocol(),transport()):
      '<div class="legacy">'+orb()+jewels('arc')+'</div>'+row(poll(),hide())+'<hr>'}
    ${key?`<div class="drawer stack">${drawer}</div>`:ui.compact?'':levels()+
      row(toggle('a2h',t('音频转触觉','Audio to haptics')+' (A2H)'),mute())+
      (s.a2h?slider('gain',t('触觉增益','Gain'),0,4,'×',.05):'')+`<nav>${nav}</nav>`}
    <footer>
      <small><i class="dot"></i> ${ui.live?'Live IPC':t('沙盒模拟','Sandbox')}</small>
      ${btn('save',t('存为方案','Save profile'))}
      ${ib('wheel','radial',t('游戏轮盘','Wheel'))}
      ${ib('drawer:diag','diag',label('diag'))}
      ${ib('drawer:settings','settings',label('settings'))}
    </footer></section></div>`
}
