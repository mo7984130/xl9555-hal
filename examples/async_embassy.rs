//! XL9555 GPIO Expander – Async Edge Detection (Embassy)
//!
//! Demonstrates async pin monitoring using `DriverHandler::monitor()` and
//! the `Wait` trait on `Input`.
//!
//! ## Wiring
//! - XL9555 SDA -> I2C SDA (GPIO41)
//! - XL9555 SCL -> I2C SCL (GPIO42)
//! - XL9555 A0/A1/A2 -> GND (address 0x20)
//! - XL9555 P15 -> Button (to GND, external pull-up)
//! - XL9555 INT  -> MCU GPIO0 (falling edge trigger)
//!
//! ## Build
//! ```ignore
//! cargo build --example async_embassy --features async
//! ```

#![no_std]

use embassy_executor::Spawner;
use embassy_hal::gpio::{Input, InputConfig};
use embassy_hal::i2c;
use embassy_hal::i2c::I2c;
use embassy_time::Timer;
use static_cell::StaticCell;
use xl9555_hal::access::DriverHandler;
use xl9555_hal::impls::Xl9555Shared;
use xl9555_hal::types::PinId;

#[embassy_executor::task]
async fn xl9555_int_task(
    xl9555: &'static Xl9555Shared<I2c<'static, i2c::Blocking>>,
    int_pin: Input<'static>,
) {
    xl9555.monitor(int_pin).await
}

#[embassy_executor::task]
async fn key_task(
    mut key: xl9555_hal::input::Input<'static, Xl9555Shared<I2c<'static, i2c::Blocking>>>,
) {
    loop {
        key.wait_for_falling_edge().await.unwrap();
        // Platform-specific logging, e.g.:
        // defmt::info!("key pressed (falling edge)");
        Timer::after_millis(50).await; // debounce
    }
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p = embassy_hal::init(Default::default());

    let i2c = I2c::new(p.I2C0, i2c::master::Config::default())
        .with_sda(p.GPIO41)
        .with_scl(p.GPIO42);

    static XL9555: StaticCell<Xl9555Shared<I2c<'static, i2c::Blocking>>> = StaticCell::new();
    let xl9555 = XL9555.init(Xl9555Shared::new(i2c, false, false, false).unwrap());

    let key = xl9555.input(PinId::P15).unwrap();
    let int_pin = Input::new(p.GPIO0, InputConfig::default());

    spawner.spawn(xl9555_int_task(xl9555, int_pin)).unwrap();
    spawner.spawn(key_task(key)).unwrap();
}
