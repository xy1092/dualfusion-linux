// Preview of the optional state body at report36[13..60], NOT a raw packet capture.
// Mirrors dualfusion-proto/src/output.rs and dualfusion-daemon/src/bt_pacer.rs::Route.
import {triggerWall} from './curves.js'
import {s} from '../state.js'

export const hex=n=>n.toString(16).toUpperCase().padStart(2,'0')
export function triggerBlock(mode,start,end,force,snap,frequency=20) {
  const block=new Uint8Array(11)
  block[0]=5
  if (mode===1) block.set([1,start,force])
  if (mode===4) block.set([6,frequency,force,start])
  if (mode===2 || mode===3) {
    if (start>=end || end>8 || (mode===2 && start<2)) return block
    const mask=(1<<start)|(1<<end)
    block.set([mode===2?0x25:0x22,mask&255,mask>>8,
      Math.min(7,force)|(mode===3?Math.min(7,snap)<<3:0)])
  }
  return block
}

function effect(side) {
  const {start,end,force}=triggerWall(side)
  const mode=s[side+'effect']
  const zone=Math.max(mode===2?2:0,Math.min(7,Math.round(start*9)))
  return triggerBlock(mode,zone,Math.max(zone+1,Math.round(end*8)),
    Math.round(7*force),Math.round(s[side+'snap']*.07))
}

export function output47() {
  const body=new Uint8Array(47)
  // Model a duplex-capable BT route. Auto volume uses a fixed reference, not a system query.
  const volume=s.speaker<0?70:s.speaker
  body[0]=0xf0
  body[1]=0xc3
  if (s.headset) {
    body[4]=127*volume/100
    body[7]=8
  } else {
    if (volume) body[5]=61+39*volume/100
    body[7]=0x39
  }
  body[6]=s.muted?0:64
  body[8]=Number(s.muted)
  body[9]=body[8]<<4
  body[37]=body[38]=2
  if (!s.paused) {
    body[0]|=3
    body[2]=body[3]=Math.floor(255*s.rumble/100)
    if (s.override) {
      body[0]|=12
      body.set(effect('R'),10)
      body.set(effect('L'),21)
    }
  }
  body[1]|=s.light?4:8
  if (s.light) body.set([s.red,s.green,s.blue],44)
  return body
}
