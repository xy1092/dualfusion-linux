import {s, t, ui} from '../state.js'
import {orb, jewels} from '../widgets/dual-orb.js'
import {row, btn, icon, title, profile, auto, poll, hide, levels, pill, segment, select, toggle, mic} from '../widgets/ui.js'
import {plot, effects, curves} from '../widgets/curves.js'
import {label, sides, override, gyro, gain, band, route, bind, layer, hybrid, rule, hist, chordOutput, sources} from '../panels.js'

export function bento() {
  const side=ui.side
  const horizon=`<nav class="horizon panel">${orb('mini','expand')}${jewels()}${profile()}${auto()}${poll()}${hide()}
    ${btn('expand',icon('grid')+t('矩阵','Matrix')+icon('down',12),ui.expanded?'on':'')}</nav>`
  if (!ui.expanded) return horizon
  return `${horizon}<div class="bento">
    <section class="panel stack">${row(orb('medium','pulse'),hide(),pill('edge','0DF2'))}${poll()}${levels()}</section>
    <section class="panel stack">${title('triggers',label('triggers'),sides(true))}
      ${plot('triggers',side)}${segment(side+'effect',effects)}${override()}</section>
    <section class="panel stack">${title('sticks',label('sticks'),sides(false))}
      ${plot('sticks',side)}${row(btn('dead',`<i class="ring" style="--pct:${s[side+'dead']}%"></i>${s[side+'dead']}%`,'',t('死区','Deadzone')),
        select(side+'curve',curves,t('曲线','Curve')))}${gyro()}</section>
    <section class="panel stack dsp">${title('audio','PipeWire 4ch',toggle('a2h','A2H'))}
      ${plot('audio')}${gain()}${row(band(),route(),mic())}</section>
    <section class="panel stack bindings">${title('mapping',label('mapping'),layer())}
      <div class="bindgrid">${bind(5)}${hybrid(5)}${bind(21)}${bind(23)}${bind(24)}${bind(22)}</div>
      <div class="telemetry"><div class="stack">${rule()}${chordOutput(0,sources[s.pairA0??8]+' + '+sources[s.pairB0??9])}</div>${hist()}</div>
    </section>
  </div>`
}
