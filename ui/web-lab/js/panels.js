import {s, ui, t, esc, stats, model, names} from './state.js'
import {btn, row, cols, title, toggle, pill, segment, select, profile, auto, saveButton,
  poll, hide, mic, mute, slider, ms, transport, icon} from './widgets/ui.js'
import {plot, curves, effects} from './widgets/curves.js'

export const tabs = ['mapping','sticks','triggers','audio','profiles','diag']
export const label = key => ({
  mapping:t('映射与背键','Bindings'), sticks:t('摇杆与曲线','Stick curves'), triggers:t('扳机阻尼','Adaptive triggers'),
  audio:t('触觉与蓝牙 4ch','Haptics & BT'), profiles:t('游戏方案','Game profiles'), diag:t('硬件诊断','Diagnostics'),
  touchpad:t('触控板','Touchpad'), buttons:t('按键映射','Buttons'), paddles:t('背键与 Fn','Paddles & Fn'),
  settings:t('全局设置','Settings'),
})[key]
export function sides(trigger) {
  const key=!trigger && ['orbital','console'].includes(ui.edition)?'stickSide':'side'
  return segment(key,trigger?['L2','R2']:['L','R'],Number(ui[key]==='R'),'ui:'+key)
}
export const sideName = (side,trigger) => trigger?side+'2':side==='L'?t('左摇杆','Left stick'):t('右摇杆','Right stick')
export const test = () => btn('test',icon('diag')+t('测试扳机脉冲','Test trigger pulse'),'primary')
export const override = () => toggle('override',t('覆盖原生扳机','Override native'))
export const sync = () => pill('sync',icon('sync')+'L2 / R2 '+t('同步','Sync'))
export const gyro = () => row(pill('flick','Flick Stick'),pill('gyro',t('鼠标体感','Gyro mouse')))
export const edge = () => toggle('edge',t('伪装为 DualSense Edge','Emulate DualSense Edge')+' · 054c:0df2')

export function axis(kind,side,wide=false) {
  const trigger=kind==='triggers'
  const key=side+(trigger?'effect':'curve')
  const choice=trigger?effects:curves
  const picker=wide?segment(key,choice):select(key,choice,trigger?t('效果','Effect'):t('曲线','Curve'))
  const info=trigger?['0x05','0x01','0x25','0x22','0x06'][s[key]]:'XY'
  const head=title(trigger?'triggers':'sticks',sideName(side,trigger),'<code>'+info+'</code>')
  return head+picker+plot(kind,side)+(trigger?
    slider(side+'start',t('阻力起点','Start'),0,90)+slider(side+'force',t('力度','Force'))+
    cols(slider(side+'hair','Hair',0,50),slider(side+'rapid','Rapid',0,50)):
    slider(side+'dead',t('死区','Deadzone'),0,45)+slider(side+'anti',t('反死区','Anti-deadzone'),0,45)+
    slider(side+'power',t('自定义指数','Custom exponent'),.25,3,'×',.01))
}
export function axes(kind,single=false) {
  const trigger=kind==='triggers'
  const body=single?row(sides(trigger),trigger?sync():gyro())+axis(kind,ui.side,true):
    cols(axis(kind,'L'),axis(kind,'R'))
  return body+row(...(trigger?[override(),single?'':sync(),test()]:
    [toggle('swap',t('交换左右摇杆','Swap sticks')),single?'':gyro()]))
}

export const sources = ['↑','→','↓','←','□','×','○','△','L1','R1','L2','R2','Create','Options','L3','R3','PS',
  'Touch','Mute','Fn L','Fn R','Paddle L','Paddle R','Touch L','Touch R']
const targets = () => [t('直通','Default'),t('禁用','Off'),...sources]
const shortcuts = () => [t('无','None'),'Space','Enter','Esc','Shift','W','A','S','D','Tab','Alt+Tab','Ctrl+C','Ctrl+V','Super+D','Mouse L','Mouse R']
export const layer = () => segment('layer',[t('常规','Normal'),t('组合','Combo'),t('长按','Hold')],ui.layer,'ui:layer')
const slot = () => ui.layer+'_'+ui.source
export const bind = (i=ui.source,name=sources[i]) => select('bind'+ui.layer+'_'+i,targets(),name)
export const hybrid = (source=ui.source) => select('key'+ui.layer+'_'+source,shortcuts(),'HybridKey')
export function buttons() {
  return layer()+cols(
    select('source',sources,t('来源','Source'),ui.source)+bind(ui.source,t('目标','Target'))+hybrid(),
    select('modifier',sources,t('组合键','Modifier'))+select('turbo'+slot(),['Off','8','12','18','25'],'Turbo Hz')+
    select('keyHold'+slot(),['250 ms','400 ms','600 ms'],t('长按','Hold'),s['keyHold'+slot()]??1))
}
export function chordOutput(i,label) {
  return select('pairOut'+i,[t('未绑定','Unbound'),...sources,...shortcuts().slice(1)],label)
}
export function chords() {
  return title('mapping',t('双键和弦','Chords'))+segment('chord',[1,2,3,4,5,6],ui.chord,'ui:chord')+
    cols(select('pairA'+ui.chord,sources,'A',s['pairA'+ui.chord]??8),
      select('pairB'+ui.chord,sources,'B',s['pairB'+ui.chord]??9))+
    chordOutput(ui.chord,t('和弦输出','Action'))
}
export function paddles() {
  return edge()+layer()+cols(bind(19)+bind(21),bind(20)+bind(22))+
    title('paddles',t('原生来源','Native input'))+cols(select('source',sources,t('来源','Source'),ui.source),bind(ui.source,t('目标','Target')))
}
export function touchpad() {
  return segment('touch',[t('原生','Native'),t('鼠标触控','Mouse'),t('旋钮滚轮','Dial')])+
    `<div class="split"><span>L</span><code>x = 960</code><span>R</span></div>`+
    cols(bind(23),bind(24))+title('touchpad',t('四向滑动','Swipes'))+
    cols(...[['↑','↓'],['←','→']].map((pair,i)=>pair.map((arrow,j)=>
      select('swipe'+(i*2+j),[...shortcuts(),...sources],arrow)).join('')))
}
export const mappingPages = ['buttons','paddles','touchpad']
export function mapping(deck=false) {
  const pages=deck?mappingPages.slice(0,2):mappingPages
  const page=pages.includes(ui.mapping)?ui.mapping:pages[0]
  return segment('mapping',pages.map(label),pages.indexOf(page),'ui:mapping')+panel(page)
}
export const route = () => segment('headset',[t('扬声器','Speaker'),t('耳机','Headset')],Number(s.headset))
export const band = () => `<code class="band">${s.high} – ${s.low} Hz</code>`
export const gain = () => cols(slider('gain',t('增益','Gain'),0,4,'×',.05),slider('threshold',t('阈值','Threshold')))
export function audio() {
  return row(toggle('a2h','PipeWire 4ch · A2H'),band())+plot('audio')+
    cols(slider('high',t('高通','High-pass'),0,Math.min(79,s.low-1),' Hz'),
      slider('low',t('低通','Low-pass'),Math.max(80,s.high+1),300,' Hz'))+gain()+
    row('<b>BT 0x36 · Opus</b>',route())+row(t('静音目标','Mute target'),mic(),mute())
}
export const rule = () => select('rule',['Steam · 1091500','Niri · kitty','Niri · Steam'],t('前台规则','Match'))
export function profiles() {
  return row(profile(),auto())+names().map((name,i)=>btn('set:profile:'+i,
    icon('profiles')+esc(name)+(s.profile===i?icon('check'):''),s.profile===i?'on item':'item')).join('')+
    rule()+saveButton()
}
export function hist() {
  const values=stats()
  return `<div class="hist">${values.map((v,i)=>`<div><code>p${[50,95,99][i]}</code>
    <i style="--pct:${v?85*v/Math.max(...values):0}%"></i><code>${ms(v)}</code></div>`).join('')}</div>`
}
export function diag() {
  return row('<b>'+model()+'</b>','<code>'+transport()+'</code>')+row(poll(false),hide())+
    title('diag',t('轮询间隔','Polling interval'))+hist()+
    row(btn('pulse',icon('rumble')+t('震动测试','Rumble test')),test())
}
export function panel(key,single=false) {
  if (key==='triggers'||key==='sticks') return axes(key,single)
  return {mapping,buttons:()=>buttons()+chords(),paddles,touchpad,audio,profiles,diag,
    settings:()=>toggle('auto',t('自动切换方案','Auto-switch profile'))+edge()+row(mic(),mute())}[key]()
}
