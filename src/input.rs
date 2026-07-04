use embedded_hal::digital::{ErrorType, InputPin, PinState};

use crate::{access::DriverAccess, types::PinId};

pub struct Input<'a, A: DriverAccess> {
    pub(crate) access: &'a A,
    pub(crate) pin: PinId,
}

impl<'a, A: DriverAccess> ErrorType for Input<'a, A> {
    type Error = A::Error;
}

impl<'a, A: DriverAccess> InputPin for Input<'a, A> {
    fn is_high(&mut self) -> Result<bool, Self::Error> {
        Ok(self.access.get_level(self.pin)? == PinState::High)
    }

    fn is_low(&mut self) -> Result<bool, Self::Error> {
        Ok(self.access.get_level(self.pin)? == PinState::Low)
    }
}

impl<'a, A: DriverAccess> Input<'a, A> {
    pub fn is_high(&mut self) -> Result<bool, A::Error> {
        <Self as embedded_hal::digital::InputPin>::is_high(self)
    }

    pub fn is_low(&mut self) -> Result<bool, A::Error> {
        <Self as embedded_hal::digital::InputPin>::is_low(self)
    }
}
