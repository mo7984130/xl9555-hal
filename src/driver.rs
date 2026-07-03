use core::slice;

use embedded_hal::{
    digital::PinState,
    i2c::{I2c, SevenBitAddress},
};

use crate::{
    error::Xl9555Error,
    types::{
        Direction, PinId,
        Port::{Port0, Port1},
    },
};

pub struct Xl9555<I2c: embedded_hal::i2c::I2c> {
    i2c: I2c,
    address: SevenBitAddress,
    output_vals: [u8; 2],
    direction_vals: [u8; 2],
}

impl<I2c: embedded_hal::i2c::I2c> Xl9555<I2c> {
    pub fn new(i2c: I2c, a3: bool, a2: bool, a1: bool) -> Result<Self, I2c::Error> {
        let address_u8 = 0b0100_0000 | ((a3 as u8) << 4) | ((a2 as u8) << 2) | ((a1 as u8) << 1);

        let mut this = Self {
            i2c,
            address: SevenBitAddress::from(address_u8),
            output_vals: [0; 2],
            direction_vals: [0; 2],
        };

        this.i2c.write_read(
            this.address,
            &Port0.output_reg().addr_arr(),
            slice::from_mut(&mut this.output_vals[Port0.index()]),
        )?;
        this.i2c.write_read(
            this.address,
            &Port1.output_reg().addr_arr(),
            slice::from_mut(&mut this.output_vals[Port1.index()]),
        )?;

        this.i2c.write_read(
            this.address,
            &Port0.config_reg().addr_arr(),
            slice::from_mut(&mut this.direction_vals[Port0.index()]),
        )?;
        this.i2c.write_read(
            this.address,
            &Port1.config_reg().addr_arr(),
            slice::from_mut(&mut this.direction_vals[Port1.index()]),
        )?;

        Ok(this)
    }

    pub fn release(self) -> I2c {
        self.i2c
    }
}

impl<I> Xl9555<I>
where
    I: I2c,
{
    pub(crate) fn set_direction(
        &mut self,
        pin: PinId,
        direction: Direction,
    ) -> Result<(), Xl9555Error<I::Error>> {
        let reg_val = &mut self.direction_vals[pin.port().index()];
        let mask = pin.mask();

        match direction {
            Direction::Input => *reg_val |= mask,
            Direction::Output => *reg_val &= !mask,
        }

        self.i2c
            .write(self.address, &[pin.port().config_reg().addr(), *reg_val])
            .map_err(Xl9555Error)
    }

    pub(crate) fn get_direction(&self, pin: PinId) -> Result<Direction, Xl9555Error<I::Error>> {
        if self.direction_vals[pin.port().index()] & pin.mask() != 0 {
            Ok(Direction::Input)
        } else {
            Ok(Direction::Output)
        }
    }

    pub(crate) fn set_level(
        &mut self,
        pin: PinId,
        level: PinState,
    ) -> Result<(), Xl9555Error<I::Error>> {
        let reg = &mut self.output_vals[pin.port().index()];

        match level {
            PinState::High => *reg |= pin.mask(),
            PinState::Low => *reg &= !pin.mask(),
        }

        self.i2c
            .write(self.address, &[pin.port().output_reg().addr(), *reg])
            .map_err(Xl9555Error)
    }

    pub(crate) fn get_level(&mut self, pin: PinId) -> Result<PinState, Xl9555Error<I::Error>> {
        let mut reg_val = [0; 1];
        self.i2c.write_read(
            self.address,
            &pin.port().input_reg().addr_arr(),
            &mut reg_val,
        )?;
        if reg_val[0] & pin.mask() != 0 {
            Ok(PinState::High)
        } else {
            Ok(PinState::Low)
        }
    }

    pub(crate) fn get_set_level(&self, pin: PinId) -> Result<PinState, Xl9555Error<I::Error>> {
        if self.output_vals[pin.port().index()] & pin.mask() != 0 {
            Ok(PinState::High)
        } else {
            Ok(PinState::Low)
        }
    }

    #[allow(dead_code)]
    pub(crate) fn toggle(&mut self, pin: PinId) -> Result<(), Xl9555Error<I::Error>> {
        match self.output_vals[pin.port().index()] & pin.mask() {
            0 => self.set_level(pin, PinState::High),
            _ => self.set_level(pin, PinState::Low),
        }
    }
}
