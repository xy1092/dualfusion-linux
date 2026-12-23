import {s, ui, t} from '../state.js'
import {orb, jewels} from '../widgets/dual-orb.js'
import {profile, auto, ib, row, hide, poll, levels, mic, mute, toggle, title, saveButton} from '../widgets/ui.js'
import {tabs, label, panel} from '../panels.js'

export function header(classic=false) {
  return `<div class="quickhead">${profile()}${auto()}<span class="spacer"></span>
    ${ib('compact','compact',t('紧凑模式','Compact'),ui.compact)}
    ${ib('toggle:paused',s.paused?'play':'pause',t('暂停 / 继续','Pause / resume'),s.paused)}
    ${classic?ib('wheel','radial',t('轮盘','Wheel')):''}
    ${ib('close','close',t('关闭','Close'))}</div>`
}
export function footer() {
  return `<footer><small><i class="dot"></i> ${ui.live?'Live IPC':t('沙盒模拟','Sandbox')}</small>
    ${saveButton()} ${ib('wheel','radial',t('游戏轮盘','Wheel'))}</footer>`
}
export function wing() {
  const open = ui.expanded
  const rail=tabs.map(key=>ib('tab:'+key,key,label(key),open&&ui.tab===key)).join('')
  return `<div class="wing ${open?'expanded':''} ${ui.compact?'compact':''}">
    <nav class="rail panel">${rail}</nav>
    ${open?`<section class="workspace panel stack">
      ${title(ui.tab,label(ui.tab),ib('expand','right',t('收起','Collapse')))}
      <div class="workbody stack">${panel(ui.tab)}</div>
    </section>`:''}
    <section class="quick panel stack">${header()}
      ${orb()}${jewels()}${row(poll(),hide())}
      ${ui.compact?'':`<hr>${levels()}${row(mic(),mute(),toggle('a2h',t('音频转触觉','Audio haptics')))}${footer()}`}
    </section></div>`
}
