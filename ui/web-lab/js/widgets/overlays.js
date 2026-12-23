import {s, t, protocol, modes} from '../state.js'
import {glyph} from './dual-orb.js'
import {btn} from './ui.js'

function polar(i,r) {
  const a=i*Math.PI*2/5
  return [200+r*Math.sin(a),200-r*Math.cos(a)]
}
export function wheel() {
  const items=modes.map((mode,i)=>{
    const sector=`M${polar(i-.48,187)} A187 187 0 0 1 ${polar(i+.48,187)}
      L${polar(i+.48,96)} A96 96 0 0 0 ${polar(i-.48,96)}Z`
    return `<path data-act="choose:${i}" d="${sector}" style="--j:var(--m${i})"/>`
  })
  return `<div class="veil" data-act="wheel"><div class="wheel">
    <svg viewBox="0 0 400 400">${items.join('')}</svg>
    ${modes.map((mode,i)=>{
      const [x,y]=polar(i,139)
      return btn('choose:'+i,glyph(i),'sector',protocol(i),`style="left:${x}px;top:${y}px;--j:var(--m${i})"`)
    }).join('')}
    <div class="hub"><small>DUALFUSION</small><h2></h2><code>${t('震动','Rumble')} · ${s.rumble}%</code></div>
  </div></div>`
}
export function highlight(i) {
  document.querySelectorAll('.wheel [data-act]').forEach(el=>el.classList.toggle('lit', el.dataset.act==='choose:'+i))
  const name=document.querySelector('.hub h2')
  name.textContent=protocol(i)
  name.style.color='var(--m'+i+')'
}
