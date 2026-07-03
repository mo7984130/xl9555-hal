#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PinId {
    P0 = 0,
    P1,
    P2,
    P3,
    P4,
    P5,
    P6,
    P7,
    P8,
    P9,
    P10,
    P11,
    P12,
    P13,
    P14,
    P15,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Port {
    Port0,
    Port1,
}

pub enum Direction {
    Output,
    Input,
}

impl PinId {
    pub(crate) fn port(self) -> Port {
        if (self as u8) < 8 {
            Port::Port0
        } else {
            Port::Port1
        }
    }

    pub(crate) fn bit(self) -> u8 {
        (self as u8) & 0x07
    }

    pub(crate) fn mask(self) -> u8 {
        1 << self.bit()
    }
}
