import {s,ui,t,protocol,modes,model,esc,hz,notice} from '../state.js'
import {orb} from '../widgets/dual-orb.js'
import {btn,ib,icon,select,row,segment,profile,poll,hide,pill,toggle,levelText,mic,mute} from '../widgets/ui.js'
import {effects,response,pullTravel,triggerWall} from '../widgets/curves.js'
import {sides,layer,bind,route,chordOutput,sources} from '../panels.js'
import {input} from '../gamepad.js'

function pipeline() {
  const parts=[
    ['01','Physical HID',model()+' · '+hz()+' Hz'],
    ['02','DSP',t('曲线 · 和弦 · A2H','Curves · Chords · A2H')],
    ['03','47B OutputArbiter',(s.edge?'0DF2':protocol())+' · PipeWire 4ch'],
  ]
  return `<div class="pipeline ${ui.xray?'exploded':''} ${s.paused||!s.link?'silent':''}">
    <svg viewBox="0 0 1140 96" fill="none">
      <path id="signal" d="M40 59 H310 C365 59 362 40 415 40 H706 C757 40 750 60 820 60 H1100" stroke="#ddb89866"/>
      ${Array.from({length:18},(_,i)=>`<circle r="${i%3?1.5:3}" fill="#DDB898">
        <animateMotion dur="3s" begin="-${i/6}s" repeatCount="indefinite"><mpath href="#signal"/></animateMotion></circle>`).join('')}
    </svg>
    ${parts.map(([no,name,note])=>`<div class="plane"><i></i><i></i><i></i>
      <span>${no}</span><div><b>${name}</b><small>${note}</small></div></div>`).join('')}
  </div>`
}

function fader(key,label,max=100,min=0,unit='%',step=1) {
  return `<label class="fader">${label}
    <span class="railway"><i></i>
      <input type="range" aria-label="${label}" data-bind="${key}" min="${min}" max="${max}" step="${step}" value="${s[key]}">
      <em class="vu"></em></span>
    <b data-value="${key}" data-unit="${unit}">${levelText(key,unit)}</b></label>`
}

export function consoleRack() {
  const side=ui.side
  const channel=(n,name,body)=>`<section class="strip stack">
    <div class="channel"><code>0${n}</code><b>${name}</b></div>${body}</section>`
  const memory=link=>protocol(link===s.link?s.mode:s[link+'Mode']>=0?s[link+'Mode']:s.mode)
  const outputs=modes.map((m,i)=>btn('set:mode:'+i,`<i class="dot" style="color:var(--m${i})"></i>${protocol(i)}
    <span></span>`,s.mode===i?'on':'')).join('')
  const pull=key=>`<div class="pull" data-pull="${key}" title="${t('向下拖动测试阻力','Pull down to test')}">
    <code>${key}2</code><div><i></i><em></em><b></b></div><small>0%</small></div>`
  const gyro=s.flick?3:s.gyro?2:s.stickGyro?1:0
  const foreground=ui.live?s.foreground:'Cyberpunk 2077'
  return `<div class="rack panel">
    <div class="bridge">${orb('mini','xray')}${profile()}<small>${esc(foreground||model())}</small>
      ${ib('toggle:paused',s.paused?'play':'pause',t('暂停','Pause'),s.paused)}
      ${poll()}${hide()}${pill('edge','0DF2')}
      ${btn('xray',icon('grid')+(ui.xray?t('机架','Rack'):t('分层透视','X-Ray')),'on')}
    </div>
    ${pipeline()}
    <div class="channels">
      ${channel(1,t('协议与隔离','Protocol / Isolation'),
        `<div class="latches">${outputs}</div>`+
        select('guide',['Auto','Native','Off'],'Guide')+
        `<div class="memory"><code>USB</code>${memory('usb')}<code>BT</code>${memory('bt')}</div>`)}
      ${channel(2,t('自适应扳机','Adaptive triggers'),
        row(sides(true),pill('sync',icon('sync')+'Link'))+
        select(side+'effect',effects,t('效果','FX'))+
        `<div class="faders">${fader(side+'start','Start',90)}${fader(side+'force','Force')}${fader(side+'snap','Snap')}
          ${pull('L')}${pull('R')}</div>`+
        toggle('override',t('覆盖原生','Override native'))+
        btn('test',icon('diag')+t('脉冲自检','Pulse test'),'primary'))}
      ${channel(3,t('摇杆与体感','Sticks / Gyro'),
        `<div class="faders">${fader('Ldead','L DZ',45)}${fader('Rdead','R DZ',45)}
        ${fader(ui.stickSide+'power',ui.stickSide+' EXP',2.8,1,'×',.05)}</div>
        <canvas class="scope" width="384" height="156"></canvas>`+
        select('gyroMode',['Off','Right stick','Mouse','Flick Stick'],'Gyro',gyro)+
        row(sides(false),btn('calibrate',t('校准','Calibrate'))))}
      ${channel(4,t('触觉与音频','Haptics / 4ch'),
        `<div class="faders">${fader('rumble','RMB')}${fader('speaker','VOL',100,-1)}
          ${fader('gain','Gain',4,0,'×',.05)}${fader('low','LPF',300,Math.max(ui.live?80:60,s.high+1),'',1)}</div>`+
        row(pill('a2h','A2H'),'<code>BT 0x36</code>')+route()+row(mic(),mute()))}
      ${channel(5,t('分层与背键','Layers / Paddles'),layer()+
        [21,22,19,20,23,24].map(i=>bind(i)).join('')+
        chordOutput(ui.chord,sources[s['pairA'+ui.chord]??8]+' + '+sources[s['pairB'+ui.chord]??9])+
        row(pill('split',t('分区','Split')),pill('swipes',t('四向滑动','4 swipes'))))}
    </div>
  </div>`
}

export function calibrate() {
  input.zeroX=input.x
  input.zeroY=input.y
  notice(t('已重置摇杆中心','Stick center reset'))
}

export function startRack(root) {
  const scope=root.querySelector('.scope')
  const ctx=scope.getContext('2d')
  const faders=[...root.querySelectorAll('.railway')].map(el=>({
    bar:el.querySelector('em'),range:el.querySelector('input'),peak:0,
  }))
  const pulls=[...root.querySelectorAll('.pull')].map(el=>{
    const track=el.querySelector('div'), side=el.dataset.pull
    const thumb=track.querySelector('b')
    const value=el.querySelector('small')
    let drag=null, broken=false
    function update(amount) {
      const {start,end,breaks}=triggerWall(side)
      const travel=pullTravel(amount,side)
      if (amount>=end && breaks && !broken) {
        thumb.animate([{filter:'brightness(2.5)'},{filter:'none'}],300)
      }
      broken=amount>=end
      track.style.setProperty('--start',start*100+'%')
      track.style.setProperty('--end',end*100+'%')
      track.style.setProperty('--travel',travel*100+'%')
      track.classList.toggle('loading',breaks && amount>=start && !broken)
      value.textContent=Math.round(travel*100)+'%'
      el.dataset.break=String(broken && breaks)
    }
    track.onpointerdown=e=>{
      track.setPointerCapture(e.pointerId)
      const box=track.getBoundingClientRect()
      track.onpointermove=event=>{
        drag=Math.max(0,Math.min(1,(event.clientY-box.top)/box.height))
        update(drag)
      }
      track.onpointermove(e)
    }
    track.onlostpointercapture=()=>{
      drag=null
      track.onpointermove=null
    }
    return ()=>update(drag??input[side])
  })
  let cursor=null
  scope.onpointermove=e=>{
    const box=scope.getBoundingClientRect()
    cursor=[(e.clientX-box.left)/box.width*2-1,(e.clientY-box.top)/box.height*2-1]
  }
  scope.onpointerleave=()=>cursor=null
  function frame(now) {
    if (!root.isConnected) return
    for(const [i,f] of faders.entries()) {
      const {range,bar}=f
      const fraction=(range.value-range.min)/(range.max-range.min)
      const level=s.paused||!s.link?0:fraction*(.76+.15*Math.sin(now*.005+i)+.08*Math.sin(now*.013+i*3))
      f.peak=Math.max(f.peak-.004,level)
      bar.style.setProperty('--level',level*100+'%')
      bar.style.setProperty('--peak',f.peak*100+'%')
    }
    pulls.forEach(move=>move())
    const [x,y]=cursor??[input.x-input.zeroX,input.y-input.zeroY]
    const distance=Math.hypot(x,y)
    const r=response(distance,ui.stickSide)/(distance||1)
    ctx.clearRect(0,0,384,156)
    ctx.strokeStyle='#62697a'
    ctx.beginPath()
    ctx.moveTo(192,0); ctx.lineTo(192,156)
    ctx.moveTo(0,78); ctx.lineTo(384,78)
    ctx.stroke()
    for (const radius of [70,70*s[ui.stickSide+'dead']/100]) {
      ctx.beginPath()
      ctx.arc(192,78,radius,0,Math.PI*2)
      ctx.stroke()
    }
    ctx.fillStyle='#DDB898'
    ctx.beginPath()
    ctx.arc(192+x*r*70,78+y*r*70,7,0,Math.PI*2)
    ctx.fill()
    requestAnimationFrame(frame)
  }
  frame(performance.now())
}
