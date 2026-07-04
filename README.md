# xl9555-hal

[![crates.io](https://img.shields.io/crates/v/xl9555-hal.svg)](https://crates.io/crates/xl9555-hal)
[![docs.rs](https://img.shields.io/docsrs/xl9555-hal)](https://docs.rs/xl9555-hal)
[![license](https://img.shields.io/badge/license-MIT%2FApache--2.0-blue.svg)](https://github.com/mo7984130/xl9555-hal)

An `embedded-hal` 1.0 driver for the **XL9555** 16-bit I²C GPIO expander.

## Features

- `embedded-hal` 1.0 digital traits (`InputPin`, `OutputPin`, `StatefulOutputPin`)
- Register cache for efficient read-modify-write GPIO operations
- Low-level driver API (set/get direction, level, toggle)
- High-level pin API (`pin().into_output()`, `pin().into_input()`)
- Interrupt-safe shared access via `critical_section::Mutex<RefCell<_>>`
- `#![no_std]` compatible — no alloc required
- Extensible `DriverAccess` trait — easy to add new backends (Embassy, etc.)
- Up to 8 XL9555 devices per I²C bus (3 address pins)

## Driver Access

Instead of coupling pins to a specific synchronization primitive, the library introduces the `DriverAccess` trait:

```text
Pin
 │
 ▼
DriverAccess
 │
 ├── Xl9555<I>             (direct &mut access)
 ├── critical_section::Mutex<RefCell<Xl9555<I>>>  (shared access)
 └── ... (extensible)
```

Any type implementing `DriverAccess` can construct GPIO pins — the GPIO API
stays independent of the sharing strategy.

## Usage

Add to your `Cargo.toml`:

```toml
[dependencies]
xl9555-hal = "0.1"
```

### Low-level API

```rust
use xl9555_hal::{Xl9555, PinId};

// Address pins: A3=GND, A2=GND, A1=GND → 7-bit address 0x20
let mut gpio = Xl9555::new(i2c, false, false, false)?;

gpio.set_output(PinId::P00)?;
gpio.set_high(PinId::P00)?;

let level = gpio.get_level(PinId::P03)?;  // reads INPUT register
gpio.toggle(PinId::P00)?;
```

### High-level Pin API

```rust
use embedded_hal::digital::PinState;

let mut led = gpio.pin(PinId::P00).into_output(PinState::High)?;
led.set_low()?;
led.toggle()?;

let button = gpio.pin(PinId::P01).into_input()?;
if button.is_high()? { /* ... */ }
```

### Shared Access (interrupt-safe)

```rust
use critical_section::Mutex;
use core::cell::RefCell;

let shared = Mutex::new(RefCell::new(gpio));

// Use `shared` anywhere `DriverAccess` is expected
let mut led = shared.pin(PinId::P00).into_output(PinState::High)?;
```

## Cargo Features

| Feature            | Description                              | Default |
|--------------------|------------------------------------------|---------|
| `critical-section` | `DriverAccess` impl for `Mutex<RefCell>` | **yes** |

## Status

- [x] XL9555 driver with register cache
- [x] GPIO direction control (input / output)
- [x] GPIO output with `set_high`, `set_low`, `toggle`
- [x] GPIO input reading
- [x] `OutputPin` + `StatefulOutputPin`
- [x] `InputPin`
- [x] `ErrorType`
- [x] Direct `&mut Xl9555` access
- [x] `critical_section::Mutex<RefCell<_>>` access

## MSRV

Current stable Rust (compatible with `embedded-hal` 1.0).

## License

Licensed under either of

- [MIT](LICENSE-MIT)
- [Apache 2.0](LICENSE-Apache-2.0)

at your option.
