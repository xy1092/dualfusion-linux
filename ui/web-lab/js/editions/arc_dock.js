import {s,ui,t,model,protocol} from '../state.js'
import {orb,jewels} from '../widgets/dual-orb.js'
import {row,cols,btn,profile,auto,icon,slider,select,toggle,poll,hide,levels} from '../widgets/ui.js'
import {sides,layer,bind,route,sync,override,gyro} from '../panels.js'
import {plot,effects,curves,response,triggerWall,pullTravel} from '../widgets/curves.js'
import {input} from '../gamepad.js'

export const slots=['protocol','triggers','sticks','mapping','audio']
const game={x:640,y:264,hits:0,shots:0,flash:-1000,hit:-1,trace:Array(110).fill(0),lastPad:0}

function deck() {
  const side=ui.side
  switch(ui.slot) {
    case 'protocol': return cols(
      `<h3>${model()}　→　${protocol()}</h3>`+jewels(),
      row(profile(),auto())+row(poll(),hide()))
    case 'triggers': return `<div class="wide-tune">
      <div class="trace">${plot('triggers',side)}<i></i></div>
      <div class="stack">${row(sides(true),sync())}${select(side+'effect',effects,t('阻力','Resistance'))}
      ${row(override(),btn('test',icon('diag')+t('脉冲','Pulse')))}</div></div>`
    case 'sticks': return `<div class="wide-tune">${plot('sticks',side)}
      <div class="stack">${row(sides(false),select(side+'curve',curves,t('响应','Curve')))}
      ${slider(side+'dead',t('死区','Deadzone'),0,45)}${gyro()}</div></div>`
    case 'mapping': return layer()+cols(row(bind(21),bind(22)),row(bind(23),bind(24)))
    case 'audio': return cols(levels(),route()+slider('gain','A2H · '+t('增益','Gain'),0,4,'×',.05))
  }
}

export function arcDock() {
  const names=[t('协议','Protocol'),t('扳机试射','Trigger'),t('准星曲线','Aim'),t('快绑','Bindings'),t('混音','Mix')]
  return `<div class="range-screen">
    <canvas id="range" width="1920" height="792" aria-label="${t('移动准星，点击试射','Aim and click to fire')}"></canvas>
    <div class="dock panel">
      <svg class="arch" viewBox="0 0 1220 28" fill="none"><path d="M14 27Q610 -19 1206 27" stroke="#DDB898" stroke-opacity=".65"/>
        <path d="M490 7Q610 2 730 7" stroke="#DDB898" stroke-width="3"/></svg>
      <section class="anchor stack">${orb('medium','slot:protocol')}${jewels()}${poll(false)}</section>
      <section class="live-deck">
        <nav>${btn('shift:-1','L1')}${slots.map((slot,i)=>btn('slot:'+slot,names[i],ui.slot===slot?'on':'')).join('')}${btn('shift:1','R1')}</nav>
        <div class="stack">${deck()}</div>
      </section>
      <section class="latches stack">${hide()}${toggle('edge','Edge · 0DF2')}${toggle('a2h','A2H')}
        ${btn('save',icon('triangle')+t('存为游戏方案','Save for game'),'primary')}</section>
    </div>
  </div>`
}

function scenery() {
  const layer=document.createElement('canvas')
  layer.width=1920; layer.height=792
  const c=layer.getContext('2d')
  c.scale(1.5,1.5)
  const sky=c.createLinearGradient(0,0,0,528)
  for(const [k,color] of [[0,'#101520'],[.49,'#384659'],[.52,'#212938'],[1,'#121620']]) sky.addColorStop(k,color)
  c.fillStyle=sky
  c.fillRect(0,0,1280,528)
  function poly(points,color,fill=false) {
    c.beginPath()
    for(const [x,y] of points) c.lineTo(x,y)
    if (fill) { c.fillStyle=color; c.fill() }
    else { c.strokeStyle=color; c.stroke() }
  }
  for(let i=-13;i<=13;i++) {
    poly([[640+7*i,274],[640+110*i,528]],'#a5b4cb30')
    poly([[640+7*i,235],[640+158*i,0]],'#a5b4cb1a')
  }
  for(let i=0;i<17;i++) {
    const y=274+5*1.27**i
    poly([[0,y],[1280,y]],'#a5b4cb27')
  }
  for(const mirror of [false,true]) {
    c.save()
    if (mirror) { c.translate(1280,0); c.scale(-1,1) }
    poly([[0,0],[431,190],[431,290],[0,465]],'#202937',true)
    for (let i=0;i<8;i++) {
      const k=.74**i, x=456*(1-k)
      c.fillStyle='#141b28'
      c.fillRect(x,203*(1-k),32*k,73+400*k)
      poly([[x,203*(1-k)],[x,287+154*k],[x+38*k,287+136*k]],'#8994ab77')
      c.fillStyle='#ddb898'
      c.fillRect(x+5,266-61*k,4,36*k)
    }
    poly([[0,417],[424,284],[424,287],[0,425]],'#d8b28f99',true)
    poly([[210,0],[505,183],[523,183],[266,0]],'#f2e1ca88',true)
    c.restore()
  }
  c.fillStyle='#111722'
  c.fillRect(424,183,432,107)
  c.strokeStyle='#697081'
  c.strokeRect(424,183,432,107)
  c.font='600 66px Inter'
  c.textAlign='center'
  c.fillStyle='#3d4552'
  c.fillText('07',640,259)
  return layer
}

export function startRange(root) {
  const canvas=root.querySelector('#range')
  if (!canvas) return
  const ctx=canvas.getContext('2d')
  const rail=root.querySelector('.trace i')
  const background=scenery()
  canvas.dataset.shots=game.shots
  canvas.dataset.hits=game.hits
  const gold='#DDB898'
  const clamp=(x,l,h)=>Math.min(h,Math.max(l,x))
  const reduced=matchMedia('(prefers-reduced-motion: reduce)').matches
  let mouse=null, last=performance.now(), flickAngle=null
  function target(i,now) {
    const time=reduced?0:now*.00075
    return [640+[-366,0,366][i]+(i===1?0:48*Math.sin(time+i)),
      [227,264,302][i]+(i===1?0:47*Math.cos(time*1.4+i)),[44,33,51][i]]
  }
  function aim(e) {
    const box=canvas.getBoundingClientRect()
    const x=(e.clientX-box.left)/box.width*2-1, y=(e.clientY-box.top)/box.height*2-1
    const radius=Math.max(Math.abs(x),Math.abs(y))
    const scale=response(radius,ui.side)/(radius||1)
    const flick=s.flick && radius>.8
    if (flick) {
      const angle=Math.round(Math.atan2(y,x)*8/Math.PI)*Math.PI/8
      game.x=640+Math.cos(angle)*580
      game.y=264+Math.sin(angle)*242
      return
    }
    game.x=640+x*scale*631
    game.y=264+y*scale*255
  }
  function shoot(now) {
    game.shots++
    game.flash=now
    game.hit=[0,1,2].findIndex(i=>{
      const [x,y,r]=target(i,now)
      return Math.hypot(game.x-x,game.y-y)<=r
    })
    if (game.hit!==-1) game.hits++
    canvas.dataset.shots=game.shots
    canvas.dataset.hits=game.hits
  }
  canvas.onpointermove=aim
  canvas.onpointerdown=e=>{
    if (e.button!==0) return
    aim(e)
    mouse={at:performance.now(),fired:false}
  }
  function circle(x,y,r,color,width=1) {
    ctx.beginPath()
    ctx.arc(x,y,r,0,Math.PI*2)
    ctx.strokeStyle=color
    ctx.lineWidth=width
    ctx.stroke()
  }
  function line(x,y,u,v,color,width=1) {
    ctx.beginPath(); ctx.moveTo(x,y); ctx.lineTo(u,v)
    ctx.strokeStyle=color; ctx.lineWidth=width; ctx.stroke()
  }
  function label(text,x,y,color='#bec7d7',size=13) {
    ctx.font='600 '+size+'px "DejaVu Sans Mono",monospace'
    ctx.fillStyle=color
    ctx.fillText(text,x,y)
  }
  function frame(now) {
    if (!canvas.isConnected) return
    const dt=clamp((now-last)/1000,0,.05)
    last=now
    const x=input.x-input.zeroX,y=input.y-input.zeroY,r=Math.hypot(x,y)
    const gain=response(r,ui.side)
    if (gain && !ui.radial) {
      const angle=Math.atan2(x,-y)
      if (s.flick && r>.8) {
        game.x+=Math.sin(angle-(flickAngle??0))*390
        flickAngle=angle
      } else game.x+=x/r*gain*dt*860
      game.y+=y/r*gain*dt*580
      game.x=clamp(game.x,8,1272)
      game.y=clamp(game.y,8,520)
    } else flickAngle=null
    const side=(ui.edition==='steamos'?ui.tab==='1':ui.slot==='triggers')?ui.side:'R'
    const wall=triggerWall(side)
    const threshold=!s[side+'effect'] ? .1 : wall.breaks ? wall.end : Math.max(.1,wall.start)
    let amount=input.R
    if (mouse) {
      const progress=(now-mouse.at)/(150+wall.force*95)
      amount=clamp(progress<1?progress:2-progress,0,1)
      if (!mouse.fired && progress>=threshold) {
        shoot(now)
        mouse.fired=true
      }
      if (progress>=2) mouse=null
    } else if (!ui.radial && input.R>=threshold && game.lastPad<threshold) shoot(now)
    game.lastPad=input.R
    const travel=pullTravel(amount,side)
    canvas.dataset.aim=[Math.round(game.x),Math.round(game.y)].join(',')
    canvas.dataset.travel=Math.round(travel*100)
    if (rail) rail.style.left=(travel*100)+'%'
    game.trace.push(travel)
    game.trace.shift()
    ctx.setTransform(1,0,0,1,0,0)
    ctx.drawImage(background,0,0)
    ctx.scale(1.5,1.5)
    const age=now-game.flash
    for (let i=0;i<3;i++) {
      const [cx,cy,radius]=target(i,now)
      const hit=age<380 && game.hit===i
      line(cx,85,cx,cy,'#0b1018',3)
      ctx.fillStyle=hit?'#ddb898':'#1b2029'
      circle(cx,cy,radius,gold,2)
      ctx.fill()
      for (let j=1;j<4;j++) circle(cx,cy,radius*j/4,hit?'#43372c':gold,j===1?5:1)
      label('0'+(i+1),cx-9,cy-radius-13,gold)
      if (hit) circle(cx,cy,radius+age*.2,'rgba(221,184,152,'+(1-age/380)+')',3)
    }
    label('07  /  '+t('动态试射场','MOTION RANGE'),36,44,gold,17)
    label(t('移动瞄准   点击 / R2 试射','MOVE TO AIM   CLICK / R2 TO FIRE'),36,70)
    label(t('命中','HITS')+'   '+game.hits+' / '+game.shots,1050,44,gold,18)
    label(curves[s[ui.side+'curve']]+'   DZ '+s[ui.side+'dead']+'%',1050,70)
    const a=game.x,b=game.y
    const gap=7+Math.max(0,1-age/280)*18
    circle(a,b,2,'white',2)
    for (const k of [-1,1]) {
      line(a+k*gap,b,a+k*(gap+13),b,'white',2)
      line(a,b+k*gap,a,b+k*(gap+13),'white',2)
    }
    if (age<380) label(game.hit===-1?t('脱靶','MISS'):t('命中','HIT')+'  /  0'+(game.hit+1),596,418,gold,16)
    label(side+'2  /  '+effects[s[side+'effect']]+'   '+Math.round(travel*100)+'%',40,462,gold)
    ctx.fillStyle='#ffffff26'; ctx.fillRect(40,479,248,6)
    ctx.fillStyle=gold; ctx.fillRect(40,479,248*travel,6)
    line(40+248*threshold,473,40+248*threshold,491,gold)
    label(t('扳机行程','TRAVEL')+'  /  '+Math.round(threshold*100)+'%',909,426)
    for (let i=0;i<=11;i++) line(909+i*30,442,909+i*30,491,'#ffffff18')
    line(909,486-45*threshold,1239,486-45*threshold,'#ddb89880')
    ctx.beginPath()
    game.trace.forEach((v,i)=>ctx.lineTo(909+3*i,486-45*v))
    ctx.strokeStyle=gold
    ctx.lineWidth=2
    ctx.stroke()
    requestAnimationFrame(frame)
  }
  frame(last)
}
