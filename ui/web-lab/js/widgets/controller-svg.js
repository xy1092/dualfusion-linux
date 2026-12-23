import {s, ui} from '../state.js'
import {sources} from '../panels.js'

const shell = 'M280 104 C211 106 168 86 117 100 Q76 108 58 165 C27 249 9 366 44 383 C76 399 112 340 144 304 Q152 294 178 297 L382 297 Q408 294 416 304 C448 340 484 399 516 383 C551 366 533 249 502 165 Q484 108 443 100 C392 86 349 106 280 104Z'
const grip = 'M172 98 Q161 111 172 154 L186 199 Q191 215 169 231 L88 356 Q66 395 44 383 C9 366 27 249 58 165 Q76 108 117 100Z'
const mirror = 'translate(560 0) scale(-1 1)'
const face = [[399,180],[440,221],[481,180],[440,139]]
const dpad = [[120,148],[152,180],[120,212],[88,180]]
const ps = ['M-7-7H7V7H-7Z','M-6-6 6 6M6-6-6 6','M0-8a8 8 0 1 0 .1 0','M0-8 9 7H-9Z']
const point = (x,y)=>`translate(${x} ${y})`
const dots = (rows,cols,step) => Array.from({length:rows*cols},(_,i)=>
  `<circle cx="${i%cols*step}" cy="${Math.floor(i/cols)*step}" r="1.35" fill="#0e1016"/>`).join('')
const definitions = `<defs>
  <linearGradient id="body" x2=".3" y2="1">
    <stop stop-color="#89919e"/><stop offset=".14" stop-color="#515968"/>
    <stop offset=".72" stop-color="#333947"/><stop offset="1" stop-color="#232733"/>
  </linearGradient>
  <linearGradient id="base" x2="0" y2="1"><stop stop-color="#303644"/><stop offset="1" stop-color="#11141b"/></linearGradient>
  <radialGradient id="key" cx=".38" cy=".22" r=".8"><stop stop-color="#535968"/>
    <stop offset=".8" stop-color="#272c37"/><stop offset="1" stop-color="#131720"/></radialGradient>
  <pattern id="mesh" patternUnits="userSpaceOnUse" width="5" height="5">
    <path d="M0 1h1M3 4h1" stroke="#ffffff21"/></pattern>
</defs>`

export function controller(zone) {
  let selected
  function part(name, target, x,y, shape, source, side='') {
    const active = target===zone && !selected && (!side || side===ui.side) &&
      (!['buttons','paddles'].includes(target)||source===ui.source)
    if (active) selected=name
    return `<g role="button" tabindex="0" aria-label="${name}" class="part ${active?'active':''}" data-name="${name}"
      data-zone="${target}" data-x="${x}" data-y="${y}" data-source="${source??''}" data-side="${side}"
      transform="${point(x,y)}">${shape}</g>`
  }
  function half(right) {
    const side=right?'R':'L', x=right?441:119
    return part(side+'2','triggers',x,68,`<path class="key" d="M-32 22V-6Q-30-22 0-22T32-6V22Z"/>
        <text y="5">${side}2</text>`,right?11:10,side)+
      part(side+'1','buttons',x,93,`<rect class="key" x="-42" y="-12" width="84" height="25" rx="12"/>
        <text y="4">${side}1</text>`,right?9:8)+
      `<g transform="${right?mirror:''}"><path d="${grip}" fill="url(#body)" stroke="#929aa966"/>
      <path d="${grip}" fill="url(#mesh)"/><path d="M64 372 150 247" stroke="#dbe3ff3d"/></g>`
  }
  function stick(side,x) {
    return part(side+'X / '+side+'Y','sticks',x,259,`<circle class="key" r="47"/>
      <circle r="41" fill="#10121a" stroke="#525968"/>
      <g class="cap"><circle r="34" fill="url(#key)" stroke="#838997" stroke-width="1.4"/>
      <circle r="30" fill="none" stroke="#969da9" stroke-width="3" stroke-dasharray="1 2"/>
      <circle r="25" fill="url(#base)" stroke="#080a10"/></g>`,side==='L'?14:15,side)
  }
  function rearKeys(right) {
    const x=right?368:192, side=right?'R':'L'
    return part('Fn '+side,'paddles',x,151,
      `<rect class="key" x="-29" y="-14" width="58" height="28" rx="12"/><text y="5">Fn ${side}</text>`,right?20:19)+
      part('Paddle '+side,'paddles',x,226,`<path class="key" transform="rotate(${right?-25:25})"
        d="M-18-36Q0-54 18-36L23 32Q0 61-23 32Z"/><text y="5">${side}</text>`,right?22:21)
  }
  const back = `<path d="M235 119H325L338 282H222Z" fill="url(#mesh)" stroke="#ffffff20"/>
    <text x="280" y="184">EDGE</text><text x="280" y="206">0DF2</text>
    ${rearKeys(false)}${rearKeys(true)}`
  const front = `${part('Touch · x=960','touchpad',280,144,`<path class="key" d="M-103-37Q-111-35-107-20L-88 38Q-86 45-76 45H76Q86 45 88 38L107-20Q111-35 103-37Z"/>
      <path d="M-111-27-92 40Q-89 49-75 49H75Q89 49 92 40L111-27" fill="none" stroke="#7cadff" stroke-width="3"/>
      <path d="M0-29V36" stroke="#ffffff33" stroke-dasharray="3 4"/>
      <path d="M-95-31H95L75 38H-75Z" fill="url(#mesh)"/>`,17)}
    ${face.map(([x,y],i)=>part(sources[i+4],'buttons',x,y,`<circle class="key" r="18"/>
      <path fill="none" stroke="#dce1ef" stroke-width="1.7" d="${ps[i]}"/>`,i+4)).join('')}
    ${dpad.map(([x,y],i)=>part(sources[i],'buttons',x,y,`<g transform="rotate(${i*90})">
      <path class="key" d="M-13-11Q0-16 13-11V11L0 24-13 11Z"/><path d="M-5 3 0-3 5 3" fill="none" stroke="#abb2bf"/></g>`,i)).join('')}
    ${[158,402].map((x,i)=>part(sources[12+i],'buttons',x,125,
      '<rect class="key" x="-6" y="-12" width="12" height="24" rx="6"/>',12+i)).join('')}
    ${stick('L',204)}${stick('R',356)}
    ${part('4ch Voice Coils','audio',280,211,`<rect class="key" x="-30" y="-12" width="60" height="24" rx="10"/>
      <g transform="translate(-21 -6)">${dots(3,8,6)}</g>`)}
    ${part('PS','audio',280,247,'<circle class="key" r="14"/><text y="4">PS</text>',16)}
    ${part('Mic','audio',280,277,`<rect class="key" x="-16" y="-6" width="32" height="12" rx="6"/>
      <path d="M-8 0H8" stroke="${s.muted?'#DDB898':'#8991a1'}" stroke-width="3"/>`,18)}`
  return `<svg class="blueprint" viewBox="0 0 560 442">${definitions}
    <path d="${shell}" fill="url(#base)" stroke="#838997" stroke-width="1.5"/>
    ${half(false)}${half(true)}${ui.rear?back:front}
    <g class="leader"><path/><circle r="3"/><text/></g></svg>`
}

export function callout(part, value='') {
  if (!part) return
  const svg=part.ownerSVGElement
  const {name, x, y, zone}=part.dataset
  const left=+x<280, top=+y<201
  const endX=left?110:450, endY=top?27:411
  const startX=+x+(left?-12:12), startY=+y+(top?-12:12)
  const line=svg.querySelector('.leader')
  line.children[0].setAttribute('d',`M${startX} ${startY} L${endX} ${endY} H${left?14:546}`)
  line.children[1].setAttribute('cx',startX)
  line.children[1].setAttribute('cy',startY)
  const label=line.children[2]
  label.setAttribute('x',left?83:470)
  label.setAttribute('y',top?endY-8:endY+18)
  label.textContent=name+' '+(value || (zone==='triggers'?'0%':zone==='sticks'?'0, 0':''))
}

export function deflect(el,x,y) {
  const cap=el.querySelector('.cap')
  if (cap) cap.setAttribute('transform',point(10*x,10*y))
  else el.classList.toggle('pressed',y>.05)
  if (el.dataset.zone==='triggers') el.querySelector('path').setAttribute('transform',point(0,y*9))
  if ((cap || el.dataset.zone==='triggers') && el.matches(':hover,.active')) callout(el,cap?[x,y].map(n=>Math.round(n*100)).join(', '):Math.round(y*100)+'%')
}

export function pull(part,event,select) {
  const box=part.getBoundingClientRect()
  const move=e=>{
    const x=2*(e.clientX-box.left)/box.width-1, y=2*(e.clientY-box.top)/box.height-1
    const len=Math.max(1,Math.hypot(x,y))
    if (part.dataset.zone==='sticks') deflect(part,x/len,y/len)
    else deflect(part,0,part.dataset.zone==='triggers'?Math.min(1,Math.max(0,(y+1)/2)):1)
  }
  part.setPointerCapture(event.pointerId)
  part.onpointermove=move
  part.onlostpointercapture=()=>select(part.dataset)
  move(event)
}
