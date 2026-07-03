use core::cell::RefCell;

use critical_section::with;
use embedded_hal::i2c::I2c;

use crate::{access::DriverAccess, driver::Xl9555, error::Xl9555Error};

impl<I> DriverAccess for critical_section::Mutex<RefCell<Xl9555<I>>>
where
    I: I2c,
{
    type Error = Xl9555Error<I::Error>;

    fn set_direction(
        &self,
        pin: crate::types::PinId,
        direction: crate::types::Direction,
    ) -> Result<(), Self::Error> {
        with(|cs| self.borrow(cs).borrow_mut().set_direction(pin, direction))
    }

    fn get_direction(
        &self,
        pin: crate::types::PinId,
    ) -> Result<crate::types::Direction, Self::Error> {
        with(|cs| self.borrow(cs).borrow().get_direction(pin))
    }

    fn set_level(
        &self,
        pin: crate::types::PinId,
        level: embedded_hal::digital::PinState,
    ) -> Result<(), Self::Error> {
        with(|cs| self.borrow(cs).borrow_mut().set_level(pin, level))
    }

    fn get_level(
        &self,
        pin: crate::types::PinId,
    ) -> Result<embedded_hal::digital::PinState, Self::Error> {
        with(|cs| self.borrow(cs).borrow_mut().get_level(pin))
    }

    fn get_set_level(
        &self,
        pin: crate::types::PinId,
    ) -> Result<embedded_hal::digital::PinState, Self::Error> {
        with(|cs| self.borrow(cs).borrow().get_set_level(pin))
    }
}
