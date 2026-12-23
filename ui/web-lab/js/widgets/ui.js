import {s, ui, t, esc, names, hz, stats} from '../state.js'

const paths = {
  sticks:'M10 14 6 18m6-6a5 5 0 1 0 0-10 5 5 0 0 0 0 10M3 21h18M5 17H3m16 0h2',
  curve:'M3 4v17h17M6 17C15 17 9 6 21 5',
  triggers:'M4 19v-7a7 7 0 0 1 7-7h6l3 5-3 3-5-1-3 7zM12 8h4',
  mapping:'M3 5h18v14H3zM6 9h1m4 0h1m4 0h1M6 12h1m4 0h1m4 0h1M8 15h8',
  audio:'M3 10v4m4-8v12m5-15v18m5-14v10m4-7v4',
  profiles:'M3 6h7l2 2h9v11H3zM3 11h18',
  diag:'M2 12h5l3-8 4 16 3-8h5',
  settings:'M3 7h4m4 0h10M3 17h10m4 0h4M7 5h4v4H7zM13 15h4v4h-4z',
  touchpad:'M2 5h20l-2 14H4zM12 8v2m0 4v2',
  paddles:'M5 3h4v11l-4 6H3zM19 3h-4v11l4 6h2z',
  pad:'M8 6h8q4 0 5 6l1 5q-1 4-5 0l-2-2H9l-2 2q-4 4-5 0l1-5q1-6 5-6M6 11h4M8 9v4m7-1h.2m2-2h.2',
  close:'M6 6l12 12M6 18 18 6', pause:'M8 5v14M16 5v14', play:'M7 4v16l12-8z',
  compact:'M4 10h6V4m10 10h-6v6M4 4l6 6m4 4 6 6',
  shield:'M12 2 4 5v6q0 7 8 11 8-4 8-11V5zM8 12l3 3 5-6',
  usb:'M12 21V3m-3 3 3-3 3 3M12 17l-6-5V9m6 5 6-5V7M5 8h2v2H5zM17 6h2v2h-2zM11 20h2v1h-2z',
  bt:'M6 6l12 11-6 5V2l6 5L6 18',
  speaker:'M3 9h4l6-5v16l-6-5H3zM16 9q3 3 0 6m3-9q6 6 0 12',
  mic:'M9 6a3 3 0 0 1 6 0v6a3 3 0 0 1-6 0zM5 11a7 7 0 0 0 14 0M12 18v3',
  muted:'M10 4q5-2 5 4v2M9 9v3q0 3 4 3M5 11a7 7 0 0 0 12 5M12 18v3M3 3l18 18',
  rumble:'M9 5h6v14H9zM5 7q-3 5 0 10M19 7q3 5 0 10',
  radial:'M12 2a10 10 0 1 1 0 20 10 10 0 1 1 0-20M12 8a4 4 0 1 1 0 8 4 4 0 1 1 0-8M3 9l5 2m8 0 5-2m-9-7v6m-2 8-4 4m8-4 4 4',
  down:'M6 9l6 6 6-6', right:'M9 6l6 6-6 6', left:'M15 6l-6 6 6 6',
  save:'M4 4h13l3 3v13H4zM8 4v6h8V4M8 20v-6h8v6',
  check:'M4 12l5 5L20 6', grid:'M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h7v7h-7z',
  sync:'M4 8h16l-4-4m4 12H4l4 4', square:'M5 5h14v14H5z',
  circle:'M12 4a8 8 0 1 1 0 16 8 8 0 1 1 0-16', triangle:'M12 4 3 19h18z',
  charge:'M14 2 4 14h7l-1 8 10-12h-7z', lang:'M2 5h12M8 2v3m4 0Q10 14 3 17M5 8l6 6m1 7 5-13 5 13m-8-4h6',
}
export function icon(name, size=17) {
  return `<svg class="icon" width="${size}" height="${size}" viewBox="0 0 24 24" fill="none"
    stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"
    aria-hidden="true"><path d="${paths[name] || paths.pad}"/></svg>`
}
export const btn = (act, body, cls='', title='', attrs='') =>
  `<button data-act="${act}" class="${cls}" ${title?`title="${esc(title)}" aria-label="${esc(title)}"`:''} ${attrs}>${body}</button>`
export const ib = (act, name, title, active=false) => btn(act, icon(name), 'ib'+(active?' on':''), title)
export const row = (...items) => `<div class="row">${items.join('')}</div>`
export const cols = (...items) => `<div class="cols">${items.map(item=>`<div class="stack">${item}</div>`).join('')}</div>`
export const title = (name, label, extra='') => `<div class="heading">${icon(name,19)}<h3>${label}</h3>${extra}</div>`
export const toggle = (key, label) => btn('toggle:'+key, label+`<i class="switch"></i>`,'toggle','',`aria-pressed="${!!s[key]}"`)
export const pill = (key, label) => btn('toggle:'+key, label, s[key]?'on':'')
export const segment = (key, labels, selected=s[key], action='set:'+key) =>
  `<div class="segment">${labels.map((label,i)=>btn(action+':'+i,label,selected===i?'on':'')).join('')}</div>`
export function select(key, options, label, current=s[key]??0) {
  return `<label class="pick">${label}<select aria-label="${esc(label)}" data-bind="${key}">${
    options.map((name,i)=>`<option value="${i}" ${i===current?'selected':''}>${esc(name)}</option>`).join('')
  }</select></label>`
}
export function profile() {
  return `<label class="profile"><i class="dot" style="color:var(--m${s.mode})"></i>${
    esc(names()[s.profile] || t('当前方案','Profile'))}${icon('down',13)}
    <select aria-label="${t('方案','Profile')}" data-bind="profile">${
    names().map((name,i)=>`<option value="${i}" ${i===s.profile?'selected':''}>${esc(name)}</option>`).join('')
    }</select></label>`
}
export const auto = () => btn('toggle:auto',s.auto?t('自动','Auto'):t('手动','Manual'),s.auto?'small':'small on')
export const saveButton = () => btn('save', icon('save')+t('存为游戏方案','Save for game'),'primary')
export const ms = val => val?val.toFixed(2)+' ms':'—'
export const transport = () => !s.link?t('未连接','Offline'):(s.link==='bt'?'BT 0x36':'USB')+' · '+hz()+' Hz'
export const poll = (full=true) => btn('toggle:fast',icon(s.link || 'usb',15)+(s.busy?t('重连中','Rebinding'):transport())+
  (full && s.link?`<small>p99 ${ms(stats()[2])}</small>`:''),'poll',t('切换 USB 1000 Hz','Toggle USB 1000 Hz'))
export const hidden = () => !s.hide?t('隐藏物理','Hide pad'):!s.link || s.mode===1?t('隐藏待命','Standby'):
  s.degraded?t('部分隐藏','Partial'):t('已隐藏','Hidden')
export const hide = () => btn('toggle:hide',icon('shield',16)+hidden(),s.hide?'primary':'')
export const mic = () => btn('toggle:system',icon('mic',15)+(s.system?t('系统麦','System mic'):t('手柄麦','Pad mic')))
export const mute = () => ib('toggle:muted',s.muted?'muted':'mic',t('静音 · 长按轮盘','Mute · hold for wheel'),s.muted)
export const levelText = (key, unit) => key==='speaker' && s[key]<0?'Auto':
  (unit==='×'?Number(s[key]).toFixed(2):s[key])+unit
export function slider(key, label, min=0, max=100, unit='%', step=1, extra='') {
  return `<div class="level"><label><span>${label}</span><b data-value="${key}" data-unit="${unit}">${levelText(key,unit)}</b>
    <input type="range" min="${min}" max="${max}" step="${step}" value="${s[key]}" data-bind="${key}"
     style="--pct:${100*(s[key]-min)/(max-min)}%"></label>${extra}</div>`
}
export function levels() {
  return slider('rumble',icon('rumble')+t('震动强度','Rumble'),0,100,'%',1,ib('pulse','diag',t('自检脉冲','Test pulse'))) +
    slider('speaker',icon('speaker')+t('扬声器','Speaker'),-1,100,'%',1,ib('auto','sync',t('跟随系统','Follow system'),s.speaker<0))
}
