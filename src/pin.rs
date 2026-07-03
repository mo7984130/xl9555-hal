use embedded_hal::digital::{ErrorType, InputPin, OutputPin, PinState, StatefulOutputPin};

use crate::{access::DriverAccess, types::PinId};

pub struct Pin<'a, A: DriverAccess> {
    access: &'a A,
    pin: PinId,
}

impl<'a, A: DriverAccess> Pin<'a, A> {
    pub fn new(access: &'a A, pin: PinId) -> Self {
        Self { access, pin }
    }
}

impl<'a, A: DriverAccess> ErrorType for Pin<'a, A> {
    type Error = A::Error;
}

impl<'a, A: DriverAccess> InputPin for Pin<'a, A> {
    fn is_high(&mut self) -> Result<bool, Self::Error> {
        Ok(self.access.get_level(self.pin)? == PinState::High)
    }

    fn is_low(&mut self) -> Result<bool, Self::Error> {
        Ok(self.access.get_level(self.pin)? == PinState::Low)
    }
}

impl<'a, A: DriverAccess> OutputPin for Pin<'a, A> {
    fn set_low(&mut self) -> Result<(), Self::Error> {
        self.access.set_low(self.pin)
    }

    fn set_high(&mut self) -> Result<(), Self::Error> {
        self.access.set_high(self.pin)
    }
}

impl<'a, A: DriverAccess> StatefulOutputPin for Pin<'a, A> {
    fn is_set_high(&mut self) -> Result<bool, Self::Error> {
        let ret = match self.access.get_set_level(self.pin)? {
            PinState::High => true,
            PinState::Low => false,
        };
        Ok(ret)
    }

    fn is_set_low(&mut self) -> Result<bool, Self::Error> {
        let ret = match self.access.get_set_level(self.pin)? {
            PinState::High => false,
            PinState::Low => true,
        };
        Ok(ret)
    }
}
