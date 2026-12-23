import {s, t, change, previewValue} from '../state.js'

export const effects = ['Off','Feedback','Weapon','Bow','Vibration']
export const curves = ['Linear','Precision','Dynamic','Aggressive','Custom']
export const exponent = side => [1,1.8,1,.55,s[side+'power']][s[side+'curve']]
const clamp = (v,lo=0,hi=1) => Math.min(hi,Math.max(lo,v))
export function plot(kind, side='') {
  const hint = kind==='audio'?t('拖动截止频率','Drag cutoff'):
    kind==='sticks'?t('拖动调整指数','Drag exponent'):t('拖动调整起点和力度','Drag start and force')
  return `<div class="plot"><canvas data-plot="${kind}" data-side="${side}" title="${hint}" aria-label="${hint}"></canvas></div>`
}

// The scope, the response graph and the firing range use the same transfer function.
export function response(x,side) {
  const dead=s[side+'dead']/100, anti=s[side+'anti']/100
  const u=clamp((x-dead)/(1-dead))
  const y=s[side+'curve']===2?u*u*(3-2*u):u**exponent(side)
  return u>0 ? anti+(1-anti)*y : 0
}
export function triggerWall(side) {
  const start=s[side+'start']/100
  const effect=s[side+'effect']
  const snap=s[side+'snap']/100
  const end=start+(1-start)*((effect===3 ? .48 : .34)+snap*.4)
  return {start,end,force:s[side+'force']/100,breaks:effect===2||effect===3}
}
export function pullTravel(value,side) {
  const {start,end,force,breaks}=triggerWall(side)
  if (!breaks || value<=start || value>=end) return value
  return start+(value-start)*(1-force*.78)
}

function draw(canvas) {
  const {plot:kind,side} = canvas.dataset
  const audio = kind==='audio', stick = kind==='sticks'
  const w = canvas.clientWidth, h = canvas.clientHeight
  const ratio = Math.max(2,devicePixelRatio)
  canvas.width = w*ratio
  canvas.height = h*ratio
  const ctx = canvas.getContext('2d')
  ctx.scale(ratio,ratio)
  const X = x=>12+x*(w-24), Y = y=>h-24-y*(h-38)
  function line(x,y,u,v,color='#ffffff17') {
    ctx.beginPath()
    ctx.moveTo(X(x),Y(y))
    ctx.lineTo(X(u),Y(v))
    ctx.strokeStyle=color
    ctx.stroke()
  }
  for(let i=0;i<=10;i++) line(i/10,0,i/10,1)
  for(let i=0;i<=4;i++) line(0,i/4,1,i/4)
  const start = s[side+'start']/100, force = s[side+'force']/100
  const dead = s[side+'dead']/100
  const {end}=triggerWall(side)
  const effect = s[side+'effect']
  function sample(x) {
    if (audio) {
      const f = 300*x
      const pass = 1/(1+Math.exp((s.high-f)/5))/(1+Math.exp((f-s.low)/9))
      return clamp(pass*(.5+s.gain/8)-s.threshold/100)
    }
    if (stick) return response(x,side)
    if (x<start) return 0
    const u = (x-start)/(1-start)
    return force*[0,1,x<end?1:.09,x<end?.15+.8*(x-start)/(end-start):.08,.6+.4*Math.sin(u*53)][effect]
  }
  if (stick) {
    ctx.setLineDash([3,4])
    line(0,0,1,1,'#ffffff50')
    ctx.setLineDash([])
    ctx.fillStyle='#ddb89818'
    ctx.fillRect(X(0),Y(1),X(dead)-12,Y(0)-Y(1))
  }
  if (audio) {
    for (let i=0;i<80;i++) {
      const x=i/80
      line(x,0,x,(.52+.34*Math.sin(i*43)+.12*Math.sin(i*7))*sample(x),'#ddb89844')
    }
  }
  const gold='#DDB898'
  const fill=ctx.createLinearGradient(0,Y(1),0,Y(0))
  fill.addColorStop(0,'#DDB89850')
  fill.addColorStop(1,'#DDB89806')
  ctx.beginPath()
  for (let i=0;i<=300;i++) ctx.lineTo(X(i/300),Y(sample(i/300)))
  ctx.strokeStyle=gold
  ctx.lineJoin='round'
  ctx.lineWidth=2
  ctx.stroke()
  ctx.lineTo(X(1),Y(0))
  ctx.lineTo(X(0),Y(0))
  ctx.fillStyle=fill
  ctx.fill()
  for (const x of audio?[s.high/300,s.low/300]:[stick?.5:start]) {
    const y = sample(x)
    ctx.beginPath()
    ctx.arc(X(x),Y(y),4.5,0,Math.PI*2)
    ctx.fillStyle='#191b22'
    ctx.fill()
    ctx.stroke()
  }
  ctx.fillStyle='#a9afbf'
  ctx.font='10px monospace'
  for (const [i,label] of (audio?['0','150','300 Hz']:['0','50','100%']).entries()) {
    ctx.textAlign=['left','center','right'][i]
    ctx.fillText(label,X(i/2),h-7)
  }
}

export function drawAll() {
  document.querySelectorAll('[data-plot]').forEach(draw)
}

export function dragCurve(canvas, event, preview, render) {
  const {plot, side} = canvas.dataset
  const box = canvas.getBoundingClientRect()
  const start = 300*(event.clientX-box.left)/box.width
  const high = Math.abs(start-s.high)<Math.abs(start-s.low)
  let key
  function move(e) {
    const x=clamp(((e.clientX-box.left)*canvas.clientWidth/box.width-12)/(canvas.clientWidth-24))
    const y=clamp(1-((e.clientY-box.top)*canvas.clientHeight/box.height-14)/(canvas.clientHeight-38))
    if (plot==='audio') {
      key=high?'high':'low'
      s[key]=high?clamp(Math.round(x*300),0,Math.min(79,s.low-1)):
        clamp(Math.round(x*300),Math.max(80,s.high+1),300)
    } else if (plot==='sticks') {
      const u=clamp((x-s[side+'dead']/100)/(1-s[side+'dead']/100),.02,.98)
      const anti=s[side+'anti']/100
      s[side+'curve']=4
      key=side+'power'
      s[key]=clamp(Math.round(100*Math.log(clamp((y-anti)/(1-anti),.01,1))/Math.log(u))/100,.25,3)
    } else {
      if (!s[side+'effect']) previewValue(side+'effect',1)
      previewValue(side+'start',Math.min(90,Math.round(x*100)))
      key=side+'force'
      previewValue(key,Math.round(y*100))
    }
    preview()
  }
  canvas.setPointerCapture(event.pointerId)
  canvas.onpointermove=move
  canvas.onlostpointercapture=()=>{
    canvas.onpointermove=null
    change(key,s[key])
    render()
  }
  move(event)
}
