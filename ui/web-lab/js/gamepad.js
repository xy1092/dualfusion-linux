import {ui} from './state.js'
import {deflect, callout} from './widgets/controller-svg.js'

const buttons = [5,6,4,7,8,9,10,11,12,13,14,15,0,2,3,1,16,17,18,19,20,21,22]
const keys = ['Enter','Escape','Square','Triangle','q','e',null,null,null,null,null,null,
  'ArrowUp','ArrowDown','ArrowLeft','ArrowRight']
export function controls() {
  return [...document.querySelectorAll('#stage :is(button,input,select,[tabindex="0"])')].filter(el=>!el.closest('[inert]') && el.getClientRects().length)
}
function adjust(el,step) {
  if (el.matches('select')) {
    el.selectedIndex=(el.selectedIndex+step+el.length)%el.length
  } else {
    if (step>0) el.stepUp()
    else el.stepDown()
    el.dispatchEvent(new Event('input',{bubbles:true}))
  }
  el.dispatchEvent(new Event('change',{bubbles:true}))
}
export function navigate(key) {
  const all=controls()
  const el=document.activeElement
  if (!all.includes(el)) return all[0]?.focus()
  const dx=Number(key==='ArrowRight')-Number(key==='ArrowLeft')
  const dy=Number(key==='ArrowDown')-Number(key==='ArrowUp')
  if (dx && el.matches('input,select') && el.dataset.adjust==='true') return adjust(el,dx)
  if (key==='Enter') {
    if (el.matches('input,select')) {
      el.dataset.adjust=String(el.dataset.adjust!=='true')
      return
    }
    return el.click ? el.click() : el.dispatchEvent(new MouseEvent('click',{bubbles:true}))
  }
  const rect=el.getBoundingClientRect()
  let best,score=Infinity
  for (const item of all) {
    const b=item.getBoundingClientRect()
    const x=b.x+b.width/2-rect.x-rect.width/2, y=b.y+b.height/2-rect.y-rect.height/2
    const forward=dx*x+dy*y
    const cross=Math.abs(dx*y-dy*x)
    const cost=forward+2*cross
    if (forward>3 && cost<score) {
      best=item
      score=cost
    }
  }
  if (best) {
    delete el.dataset.adjust
    best.focus()
  }
}

export const input={x:0,y:0,L:0,R:0,zeroX:0,zeroY:0}
export function watchPad(press,hold,release,aim) {
  let previous=[], lastPad
  function frame() {
    requestAnimationFrame(frame)
    const pad=Array.from(navigator.getGamepads?.() || []).find(Boolean)
    if (lastPad!==pad?.index) {
      ui.pad=!!pad
      document.querySelector('#pad')?.classList.toggle('ready',ui.pad)
      if (previous[18]) release()
      previous=[]
      lastPad=pad?.index
    }
    input.x=pad?.axes[2]??0
    input.y=pad?.axes[3]??0
    input.L=pad?.buttons[6]?.value??0
    input.R=pad?.buttons[7]?.value??0
    if (!pad) return
    const down=pad.buttons.map(b=>b.pressed)
    // The anatomy view is a test bench: button telemetry must not trigger UI actions.
    if (ui.radial || ui.edition==='steamos' || ui.edition==='arc_dock') {
      for (const [i,key] of keys.entries()) if (key && down[i] && !previous[i]) press(key)
    }
    if (down[18] && !previous[18]) hold()
    if (!down[18] && previous[18]) release()
    previous=down
    if (ui.radial) {
      const [x,y]=pad.axes
      if (Math.hypot(x,y)>.5) aim((Math.round(Math.atan2(x,-y)*5/(Math.PI*2))+5)%5)
    }
    if (ui.edition!=='anatomy' || ui.radial) return
    for (const part of document.querySelectorAll('.part:not(:active)')) {
      const {zone,side,source}=part.dataset
      if (zone==='sticks') {
        const i=side==='L'?0:2
        deflect(part,pad.axes[i]||0,pad.axes[i+1]||0)
      } else if (source!=='') {
        const value=pad.buttons[buttons.indexOf(+source)]?.value || 0
        deflect(part,0,value)
        if (value>.1) callout(part,Math.round(value*100)+'%')
      }
    }
  }
  frame()
}
