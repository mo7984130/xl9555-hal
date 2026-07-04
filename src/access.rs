use embedded_hal::digital::PinState;

use crate::{
    pin::Pin,
    types::{Direction, PinId},
};

pub trait DriverAccess {
    type Error: embedded_hal::digital::Error;

    fn set_direction(&self, pin: PinId, direction: Direction) -> Result<(), Self::Error>;
    fn get_direction(&self, pin: PinId) -> Result<Direction, Self::Error>;

    fn set_output(&self, pin: PinId) -> Result<(), Self::Error> {
        self.set_direction(pin, Direction::Output)
    }
    fn set_input(&self, pin: PinId) -> Result<(), Self::Error> {
        self.set_direction(pin, Direction::Input)
    }

    fn set_level(&self, pin: PinId, level: PinState) -> Result<(), Self::Error>;
    fn get_level(&self, pin: PinId) -> Result<PinState, Self::Error>;
    fn get_set_level(&self, pin: PinId) -> Result<PinState, Self::Error>;

    fn set_high(&self, pin: PinId) -> Result<(), Self::Error> {
        self.set_level(pin, PinState::High)
    }
    fn set_low(&self, pin: PinId) -> Result<(), Self::Error> {
        self.set_level(pin, PinState::Low)
    }

    fn toggle(&self, pin: PinId) -> Result<(), Self::Error> {
        let level = self.get_level(pin)?;
        self.set_level(pin, !level)
    }

    fn pin(&self, pin: PinId) -> Pin<'_, Self>
    where
        Self: Sized,
    {
        Pin { access: self, pin }
    }
}
