import {s, ui, t, protocol, modes} from '../state.js'
import {glyph} from './dual-orb.js'
import {btn} from './ui.js'

function polar(i,r) {
  const a=i*Math.PI*2/5
  return [200+r*Math.sin(a),200-r*Math.cos(a)]
}

function miniBadge(mode) {
  const battery=s.link && s.battery!=null?s.battery:0
  const tint=s.paused?'#64748B':s.model?'#C084FC':'#60A5FA'
  return `<span class="kp-badge compass-orb" aria-hidden="true" style="--tint:${tint};--j:var(--m${mode})">
    <svg viewBox="0 0 40 40" fill="none" stroke-linecap="round" stroke-width="2">
      <g transform="rotate(135 20 20)">
        <circle cx="20" cy="20" r="18" pathLength="100" stroke="#464b57" stroke-dasharray="75 100"/>
        <circle cx="20" cy="20" r="18" pathLength="100" stroke="currentColor" stroke-dasharray="${battery*.75} 100"/>
      </g>
    </svg><span class="gem g${mode}"><strong>${glyph(mode)}</strong></span></span>`
}

export function wheel() {
  const items=modes.map((mode,i)=>{
    const sector=`M${polar(i-.48,187)} A187 187 0 0 1 ${polar(i+.48,187)}
      L${polar(i+.48,96)} A96 96 0 0 0 ${polar(i-.48,96)}Z`
    return `<path data-act="choose:${i}" d="${sector}" style="--j:var(--m${i})"/>`
  })
  const short=[t('Xbox','Xbox'),t('直连','Direct'),'DS5',t('键鼠','Keys'),'DS4']
  const actions=[
    ['R1',t('映射','Bindings'),'compass:mapping',false],
    ['△',s.paused?t('继续转发','Resume'):t('暂停 / 继续','Pause / Resume'),'toggle:paused',s.paused],
    ['□',s.hide?t('已隐藏物理','Physical hidden'):t('隐藏物理','Hide physical'),'toggle:hide',s.hide],
    ['×',t('保存配置','Save profile'),'save',false],
    ['○',t('关闭','Close'),'wheel',false],
  ]
  return `<div class="veil" data-act="wheel"><div class="compass-hud">
    <div class="compass-rumble">
      <small>${t('震动','Rumble')}</small>
      <div class="compass-bar"><i style="--pct:${s.rumble}%"></i></div>
      <code>${s.rumble}%</code>
    </div>
    <div class="wheel">
      <svg viewBox="0 0 400 400">
        <circle cx="200" cy="200" r="193" fill="none" stroke="#ddb89833" stroke-width="1"/>
        ${items.join('')}
      </svg>
      ${modes.map((mode,i)=>{
        const [x,y]=polar(i,142)
        return `<div class="sector-wrap" data-sector="${i}" style="left:${x}px;top:${y}px;--j:var(--m${i})">
          ${btn('choose:'+i,glyph(i),'sector',protocol(i))}
          <span>${short[i]}</span>
        </div>`
      }).join('')}
      <div class="hub">
        ${miniBadge(s.mode)}
        <h2></h2>
        <small>${t('右摇杆选择 · 松开确认','R-Stick · Release')}</small>
      </div>
    </div>
    <div class="compass-actions">
      ${actions.map(([cap,label,act,on])=>btn(act,`<b>${cap}</b><span>${label}</span>`,on?'on':'')).join('')}
    </div>
  </div></div>`
}

export function highlight(i) {
  document.querySelectorAll('.wheel [data-act]').forEach(el=>el.classList.toggle('lit', el.dataset.act==='choose:'+i))
  document.querySelectorAll('.wheel .sector-wrap').forEach(el=>el.classList.toggle('lit', Number(el.dataset.sector)===i))
  const name=document.querySelector('.hub h2')
  if (name) {
    name.textContent=protocol(i)
    name.style.color='var(--m'+i+')'
  }
  const syncBadge=badge=>{
    if (!badge) return
    badge.style.setProperty('--j','var(--m'+i+')')
    const gem=badge.querySelector('.gem')
    if (gem) {
      gem.className='gem g'+i
      gem.innerHTML='<strong>'+glyph(i)+'</strong>'
    }
  }
  syncBadge(document.querySelector('.hub .compass-orb'))
  if (ui.edition==='keystone_pill') {
    const surface=document.querySelector('.kpill')
    if (surface) {
      surface.classList.add('compass-link')
      surface.style.setProperty('--j','var(--m'+i+')')
      syncBadge(surface.querySelector('.kp-rest .kp-badge'))
    }
  }
}
