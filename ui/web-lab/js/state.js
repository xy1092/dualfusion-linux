export const modes = [
  ['xbox360', 'Xbox', 'Xbox 360', 'Xbox 360'],
  ['direct', '直连', '原生直连', 'Direct'],
  ['virtual_ds5', 'DS5', '虚拟 DS5', 'Virtual DS5'],
  ['keyboard', '键鼠', '键盘鼠标', 'Keyboard'],
  ['ds4', 'DS4', 'DualShock 4', 'DualShock 4'],
]
export const t = (zh, en) => ui.en ? en : zh
export const esc = value => String(value).replaceAll('&','&amp;').replaceAll('<','&lt;')
  .replaceAll('>','&gt;').replaceAll('"','&quot;')
export const ui = {
  en: false, live: false, online: false, pad: false, compact: false, closed: false,
  side: 'L', rear: false, layer: 0, source: 5, chord: 0, classicTab: '', mapping: 'buttons',
}
const defaults = {
  mode: 1, rumble: 100, speaker: -1, edge: false, a2h: true, gain: 1.2, threshold: 8,
  high: 25, low: 180, sync: false, override: true, swap: false, gyro: true, flick: false,
  touch: 0, modifier: 8, rule: 0, split: true, swipes: true, guide: 0, stickGyro: false,
  xbox_impulse_triggers: true, xbox_impulse_strength: 100,
  red: 221, green: 184, blue: 152, light: true,
}
for (const side of ['L','R']) {
  Object.assign(defaults, {
    [side+'effect']: side === 'L' ? 2 : 3, [side+'force']: 72, [side+'start']: 22,
    [side+'snap']: 70, [side+'hair']: 12, [side+'rapid']: 6, [side+'curve']: side === 'L' ? 1 : 2,
    [side+'dead']: 8, [side+'anti']: 4, [side+'power']: 1.6,
  })
}
export let s = {
  ...defaults, profile: 0, link: 'usb', model: 0, battery: 86, paused: false, hide: true,
  fast: true, auto: true, system: false, muted: false, headset: false,
}
const presets = [{...defaults}, {...defaults, mode: 0, rumble: 85}, {...defaults, mode: 3, rumble: 40}]
let sandbox, profiles = [], serial = 0, generation = 0, pending = 0
export const names = () => ui.live ? profiles.map(p => p.name) :
  [t('全局默认','Global'), 'Cyberpunk 2077', t('桌面','Desktop')]
export const model = () => !s.link ? t('等待连接','Offline') : s.model ? 'DualSense Edge' : 'DualSense'
export const protocol = (i=s.mode) => i === 2 && (s.edge || s.model) ? t('虚拟 Edge','Virtual Edge') :
  modes[i][ui.en ? 3 : 2]
export const hz = () => !s.link ? '—' : ui.live ? s.poll.hz : s.link==='bt' ? 800 : s.fast ? 1000 : 250
export const stats = () => !s.link ? [0,0,0] : ui.live ?
  ['p50_us','p95_us','p99_us'].map(k=>s.poll[k]/1000) :
  s.link==='bt' ? [1.25,1.57,1.98] : s.fast ? [0.98,1.01,1.04] : [4,4.09,4.2]

let timer
export function notice(message) {
  const node = document.querySelector('#hud')
  node.textContent = message
  node.classList.add('show')
  clearTimeout(timer)
  timer = setTimeout(()=>node.classList.remove('show'), 2200)
}

async function rpc(op, args={}) {
  const response = await fetch('/api/rpc', {method:'POST', headers:{'Content-Type':'application/json'},
    body: JSON.stringify({id:++serial, op, ...args})})
  const msg = await response.json()
  if (!response.ok || msg.status === 'error') throw Error(msg.message || op)
  return msg.data
}

async function snapshot() {
  const [data, settings, list] = await Promise.all(['get_state','get_app_settings','profile_list'].map(op=>rpc(op)))
  const a = data.audio_to_haptics
  // T23 fields are profile-only. Don't patch an older daemon or the wrong editing profile.
  const impulse = ui.edition==='keystone_pill' && data.active_profile_id ?
    await rpc('profile_get',{profile_id:data.active_profile_id}) : null
  return {list, values:{
    impulseProfile: typeof impulse?.xbox_impulse_triggers==='boolean' &&
      Number.isInteger(impulse.xbox_impulse_strength) ? data.active_profile_id : null,
    xbox_impulse_triggers: impulse?.xbox_impulse_triggers ?? false,
    xbox_impulse_strength: impulse?.xbox_impulse_strength ?? 0,
    link: data.model==='none' ? '' : data.transport==='usb' ? 'usb' : 'bt',
    model: Number(data.model==='dualsense_edge'), battery: data.battery?.percent ?? null,
    poll: data.polling, fast: data.poll_info?.active_module_jspoll===1,
    busy: data.poll_info?.pending, pollError: data.poll_info?.toggle_error,
    profile: list.findIndex(p=>p.id===data.active_profile_id), foreground: data.foreground?.title,
    usbMode: modes.findIndex(m=>m[0]===data.wired_mode), btMode: modes.findIndex(m=>m[0]===data.bt_mode),
    mode: modes.findIndex(m=>m[0]===data.effective_mode), edge: data.edge_persona,
    hide: data.hide_physical, degraded: data.isolation_degraded, paused: data.paused,
    system: data.mute_target==='default_system_mic', muted: data.muted,
    rumble: data.rumble_percent, speaker: data.speaker_volume, auto: settings.auto_switch,
    headset: settings.bt_audio_headset, a2h: a.enabled, gain: a.gain,
    low: a.lowpass_hz, high: a.highpass_hz ?? 0, threshold: Math.round(a.threshold*100),
    stereo: a.stereo_separation,
  }}
}

export async function connect(render) {
  const id = ++generation
  if (ui.live) {
    s = sandbox
    ui.live = false
    render()
    return
  }
  try {
    const {list,values} = await snapshot()
    if (id !== generation) return
    sandbox = s
    profiles = list
    s = {...defaults,...values}
    ui.online = ui.live = true
    render()
    notice(t('Live IPC · 硬件与音频实时写入，曲线和映射仅预览','Live hardware & audio · curves and mappings are previews'))
  } catch (e) {
    notice(t('无法连接守护进程','Daemon unavailable')+' · '+e.message)
  }
}

export function monitor(render) {
  async function tick() {
    const id = generation
    try {
      if (!ui.live) {
        const {online} = await (await fetch('/api/ping')).json()
        if (!ui.live && ui.online !== online) {
          ui.online = online
          document.querySelector('#source')?.classList.toggle('ready', online)
        }
      } else if (!pending) {
        const {list,values} = await snapshot()
        if (id===generation && !pending && !document.querySelector(':active:is(input, select, canvas, .part)')) {
          if (values.pollError && s.pollError!==values.pollError) notice(values.pollError)
          const changed = JSON.stringify(profiles)!==JSON.stringify(list) ||
            Object.keys(values).some(k=>JSON.stringify(values[k])!==JSON.stringify(s[k]))
          profiles = list
          Object.assign(s, values)
          if (changed) render()
        }
      }
    } catch (e) {
      if (id===generation && ui.live) {
        connect(render)
        notice(t('连接中断，已恢复沙盒','Connection lost · sandbox restored'))
      }
    } finally { setTimeout(tick, ui.live ? 1200 : 4000) }
  }
  tick()
}

let queue = Promise.resolve()
function send(op, args, success) {
  const id = generation
  pending++
  queue = queue.then(async ()=>{
    if (id!==generation) return
    await rpc(op,args)
    if (success && id===generation) notice(success)
  }).catch(e=>notice(e.message)).finally(()=>pending--)
}
export function speakerTest() {
  const message=t('扬声器测试','Speaker test')
  if (ui.live) return send('speaker_test',{duration_ms:600},message)
  const context=new AudioContext()
  const tone=context.createOscillator(), gain=context.createGain()
  tone.connect(gain).connect(context.destination)
  tone.frequency.exponentialRampToValueAtTime(880,context.currentTime+.32)
  gain.gain.setValueAtTime(.045,context.currentTime)
  gain.gain.exponentialRampToValueAtTime(.0001,context.currentTime+.45)
  tone.onended=()=>context.close()
  tone.start()
  tone.stop(context.currentTime+.46)
  notice(message)
}

export function pulse(triggers=false) {
  const msg = t('自检脉冲','Test pulse')+' · '+(triggers?'L2 + R2':'L + R')
  if (ui.live) send('trigger_test',{kind:triggers?'triggers':'haptics_both', duration_ms:600},msg)
  else notice(msg)
  for (const el of document.querySelectorAll('.gem, .plot canvas')) {
    el.animate([{filter:'brightness(1)'},{filter:'brightness(1.8)'},{filter:'brightness(1)'}],320)
  }
}
export function save() {
  const message = t('已保存方案','Profile saved')
  if (ui.live) {
    if (!s.foreground) return notice(t('无前台应用','No foreground app'))
    return send('profile_save_for_foreground',{name:s.foreground},message)
  }
  const preset = {...defaults}
  for (const key in s) if (key in defaults || /^(bind|turbo|key|pair|swipe)/.test(key)) preset[key]=s[key]
  presets[1] = preset
  s.profile = 1
  notice(message+' · Cyberpunk 2077')
}

export function previewValue(key, value) {
  if (key.endsWith('power')) s[key[0]+'curve']=4
  s[key] = value
  if (key==='sync' && value) {
    for (const field of ['effect','force','start','snap','hair','rapid']) s['L'+field]=s['R'+field]=s[ui.side+field]
  }
  if (s.sync && /^[LR](effect|force|start|snap|hair|rapid)$/.test(key)) {
    s[(key[0]==='L'?'R':'L')+key.slice(1)] = value
  }
}

export function change(key, value) {
  if (!ui.live && key==='link') {
    if (s.link) s[s.link+'Mode']=s.mode
    s.mode=s[value+'Mode']??s.mode
    if (value==='usb') s.fast=true
  }
  previewValue(key,value)
  if (!ui.live) {
    if (key==='profile') {
      for (const name in s) if (/^(bind|turbo|key|pair|swipe)/.test(name)) delete s[name]
      Object.assign(s, presets[value])
      s.usbMode=s.btMode=s.mode
    }
    return
  }
  const target = s.system ? 'default_system_mic' : 'controller'
  switch (key) {
    case 'profile': return send('profile_select',{profile_id:profiles[value].id})
    case 'xbox_impulse_triggers': case 'xbox_impulse_strength':
      if (s.impulseProfile && s.impulseProfile===profiles[s.profile]?.id)
        send('profile_patch',{profile_id:s.impulseProfile,patch:{[key]:value}})
      return
    case 'edge': return send('profile_patch',{profile_id:profiles[s.profile]?.id,patch:{edge_persona:value}})
    case 'mode': return send('set_mode',{mode:modes[value][0],transport:'auto'})
    case 'paused': return send('set_paused',{paused:value})
    case 'fast': return send('set_usb_polling',{enabled:value})
    case 'hide': return send('set_hide_physical',{enabled:value})
    case 'rumble': return send('set_rumble',{percent:value})
    case 'speaker': return value<0 ?
      send('profile_patch',{profile_id:profiles[s.profile]?.id,patch:{speaker_volume:-1}}) :
      send('set_speaker_volume',{percent:value})
    case 'system': return send('mute_target',{target})
    case 'muted': return send('set_mic_mute',{muted:value,target})
    case 'headset': return send('set_app_settings',{patch:{bt_audio_headset:value}})
    case 'auto': return send('set_app_settings',{patch:{auto_switch:value}})
    case 'a2h': case 'low': case 'high': case 'gain': case 'threshold':
      return send('set_audio_to_haptics',{enabled:s.a2h, gain:s.gain, threshold:s.threshold/100,
        lowpass_hz:s.low, highpass_hz:s.high, stereo_separation:s.stereo})
    default: notice(t('本地设计预览','Local design preview'))
  }
}
