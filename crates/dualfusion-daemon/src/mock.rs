use crate::linux::hidraw::Identity;
use dualfusion_proto::{ControllerModel, RawFrame, Transport, buttons::*};
use serde::Deserialize;

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stick {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy)]
pub enum Injection {
    Button(u32, bool),
    Stick(Stick, u8, u8),
    Transport(Transport),
    Packet(u8),
    Radial(bool),
}

pub fn button(name: &str) -> Option<u32> {
    Some(match name {
        "mute" => MUTE,
        "ps" => PS,
        "options" => OPTIONS,
        "create" => CREATE,
        "touch" => TOUCH_CLICK,
        "cross" => CROSS,
        "circle" => CIRCLE,
        "square" => SQUARE,
        "triangle" => TRIANGLE,
        "l1" => L1,
        "l2" => L2,
        "l3" => L3,
        "r1" => R1,
        "r2" => R2,
        "r3" => R3,
        "up" => UP,
        "down" => DOWN,
        "left" => LEFT,
        "right" => RIGHT,
        "fn_l" => FN_L,
        "fn_r" => FN_R,
        "lb" => LB,
        "rb" => RB,
        _ => return None,
    })
}

pub struct Mock {
    pub id: Identity,
    pub raw: RawFrame,
    pub clock: u64,
}

impl Default for Mock {
    fn default() -> Self {
        Self {
            id: Identity {
                model: ControllerModel::DualSense,
                transport: Transport::Usb,
            },
            raw: RawFrame {
                lx: 128,
                ly: 128,
                rx: 128,
                ry: 128,
                accel: [0, 0, 8192],
                ..RawFrame::default()
            },
            clock: 0,
        }
    }
}
impl Mock {
    pub fn feed(&mut self, event: Injection) {
        match event {
            Injection::Button(bit, down) => {
                if down {
                    self.raw.buttons |= bit;
                } else {
                    self.raw.buttons &= !bit;
                }
                if bit == L2 {
                    self.raw.l2 = u8::from(down) * 255;
                }
                if bit == R2 {
                    self.raw.r2 = u8::from(down) * 255;
                }
            }
            Injection::Stick(Stick::Left, x, y) => {
                self.raw.lx = x;
                self.raw.ly = y;
            }
            Injection::Stick(Stick::Right, x, y) => {
                self.raw.rx = x;
                self.raw.ry = y;
            }
            Injection::Transport(t) => self.id.transport = t,
            Injection::Packet(_) | Injection::Radial(_) => {}
        }
    }
    pub fn period(&self) -> u64 {
        match self.id.transport {
            Transport::Usb => 1000,
            Transport::Bluetooth => 4000,
        }
    }
    pub fn tick(&mut self) -> RawFrame {
        self.clock += self.period();
        self.raw.sequence = self.raw.sequence.wrapping_add(1);
        self.raw.sensor_timestamp = (self.clock as u32).wrapping_mul(3);
        self.raw.battery.percent = 95 - ((self.clock / 5_000_000) % 90) as u8;
        self.raw
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mock_clock_transport_and_battery() {
        let mut m = Mock::default();
        assert_eq!(m.tick().sensor_timestamp, 3000);
        m.feed(Injection::Transport(Transport::Bluetooth));
        assert_eq!(m.tick().sensor_timestamp, 15000);
        m.clock = 4_999_000;
        assert_eq!(m.tick().battery.percent, 94);
    }
}
