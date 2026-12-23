import {s, ui, modes, model, protocol, t} from '../state.js'
import {btn, icon} from './ui.js'

export const glyph = i => i===1?'<i class="direct"></i>':i===2?icon('triangle',40):
  i===4?icon('circle',40):i===0?'A':'K'
export function jewels(style='') {
  return `<div class="jewels ${style}">${modes.map((m,i)=>btn('set:mode:'+i,
    `<i class="dot"></i>${ui.en?['Xbox','Direct','DS5','Keys','DS4'][i]:m[1]}`,
    i===s.mode?'chosen':'',protocol(i),`style="--j:var(--m${i})"`)).join('')}</div>`
}

export function orb(size='', inspect='inspect') {
  const input = s.paused?'#64748B':s.model?'#9333EA':'#4285F4'
  const tint = s.paused?input:s.model?'#C084FC':'#60A5FA'
  const gauge = `<svg viewBox="0 0 104 104" fill="none" stroke-width="3.6" stroke-linecap="round">
    <g transform="rotate(111.6 52 52)">
      <circle cx="52" cy="52" r="49" pathLength="100" stroke="#393D47" stroke-dasharray="74 100"/>
      <circle cx="52" cy="52" r="49" pathLength="100" stroke="${tint}" stroke-dasharray="${s.link?s.battery*.74:0} 100"/>
    </g></svg>`
  const battery = s.link && s.battery!=null?s.battery+'%':'—'
  return `<div class="orb ${size} ${s.paused?'paused':''} ${s.link?'':'waiting'}" style="--input:${input};--tint:${tint};--j:${s.paused?input:'var(--m'+s.mode+')'}">
    <div class="venn">
      ${btn(inspect,gauge+`<i>${!s.link?'···':s.model?'E':''}</i><b>${battery}</b>`,'back',model()+' · '+battery)}
      ${btn('next',`<span class="gem g${s.mode}"><strong>${glyph(s.mode)}</strong></span>`,'front',t('单击或滚轮切换协议','Click or scroll to change protocol'))}
    </div>
    ${size?'':`<div class="caption">${model()}<span>→</span><em>${protocol()}</em></div>`}
  </div>`
}
