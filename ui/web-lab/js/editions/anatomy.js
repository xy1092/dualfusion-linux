import {ui, t} from '../state.js'
import {orb, jewels} from '../widgets/dual-orb.js'
import {controller} from '../widgets/controller-svg.js'
import {profile, row, segment, pill, title, btn, icon, transport} from '../widgets/ui.js'
import {panel, label} from '../panels.js'

export const zones=['triggers','sticks','touchpad','buttons','paddles','audio']
export function anatomy() {
  return `<section class="anatomy panel">
    <div class="bench stack">${row(orb('mini'),jewels(),profile())}
      ${row(pill('edge',t('伪装 Edge','Edge')+' · 0DF2'),segment('rear',[t('正面解剖','Front'),t('背键与肩键','Rear & shoulders')],Number(ui.rear),'ui:rear'))}
      <div class="blue">${controller(ui.zone)}</div>
      <nav>${zones.map(z=>btn('zone:'+z,icon(z)+(z==='triggers'?t('扳机阻尼','Triggers'):label(z)),z===ui.zone?'on':'')).join('')}</nav>
    </div>
    <aside class="stack">${title(ui.zone,label(ui.zone),'<code>'+transport()+'</code>')}
      ${panel(ui.zone,true)}</aside>
  </section>`
}
