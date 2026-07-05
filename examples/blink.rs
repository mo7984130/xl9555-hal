//! XL9555 GPIO Expander Example – LED Blink & Button Input
//!
//! This example demonstrates how to use the XL9555 driver with
//! embedded-hal I2C.  It blinks an LED on P0 and reads a button on P1.
//!
//! ## Wiring
//! - XL9555 SDA -> I2C SDA
//! - XL9555 SCL -> I2C SCL
//! - XL9555 A0/A1/A2 -> GND (address 0x20)
//! - XL9555 P0 -> LED (with series resistor)
//! - XL9555 P1 -> Button (to GND, external pull-up)
//!
//! ## Build
//! ```ignore
//! cargo build --example blink
//! ```

use embedded_hal::delay::DelayNs;
use embedded_hal::digital::{PinState, StatefulOutputPin};
use embedded_hal::i2c::I2c;

use xl9555_hal::access::DriverHandler;
use xl9555_hal::impls::Xl9555Shared;
use xl9555_hal::types::PinId;

const ADDR_A3: bool = false;
const ADDR_A2: bool = false;
const ADDR_A1: bool = false;

fn run<I2C, D>(i2c: I2C, mut delay: D) -> Result<(), ()>
where
    I2C: I2c,
    D: DelayNs,
{
    let expander = Xl9555Shared::new(i2c, ADDR_A3, ADDR_A2, ADDR_A1).map_err(|_| ())?;

    let mut led = expander
        .output(PinId::P0, PinState::Low)
        .map_err(|_| ())?;

    let mut button = expander
        .input(PinId::P1)
        .map_err(|_| ())?;

    loop {
        led.toggle().map_err(|_| ())?;

        if button.is_low().map_err(|_| ())? {
            delay.delay_ms(100);
        } else {
            delay.delay_ms(500);
        }
    }
}

fn main() {
    // Provide your platform-specific I2C and delay implementations:
    //   let i2c  = ...;
    //   let delay = ...;
    //   run(i2c, delay).unwrap();
    //
    // See your MCU HAL documentation for initialization details.
    // Example (ESP32-C3 with esp-hal):
    //   let peripherals = esp_hal::init(esp_hal::Config::default());
    //   let i2c = esp_hal::i2c::I2c::new(
    //       peripherals.I2C0,
    //       esp_hal::i2c::Config::default(),
    //   );
    //   let delay = esp_hal::delay::Delay::new();
    //   run(i2c, delay).unwrap();
}
