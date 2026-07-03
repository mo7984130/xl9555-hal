# xl9555-hal

A Rust driver for the XL9555 16-bit I²C GPIO expander based on `embedded-hal` 1.0.

## Features

* `embedded-hal` 1.0 compatible
* Cached register implementation for efficient GPIO operations
* Per-pin API compatible with `embedded-hal::digital`
* Multiple shared access backends
* `no_std` support
* Zero-cost abstractions

---

## Current Status

### Driver

* [x] XL9555 driver
* [x] Register cache
* [x] GPIO direction control
* [x] GPIO output control
* [x] GPIO input reading

### Pin API

* [x] `OutputPin`
* [x] `InputPin`
* [x] `StatefulOutputPin`
* [x] `ErrorType`

### Shared Access

* [x] Direct driver (`&mut Xl9555`)
* [x] `critical_section::Mutex<RefCell<_>>`

Additional backends (such as Embassy) may be added in the future.

---

# Design

Instead of making `Pin` depend on a specific synchronization primitive, the library introduces a small abstraction:

```text
Pin
 │
 ▼
DriverAccess
 │
 ├── Xl9555<I>
 ├── critical_section::Mutex<RefCell<Xl9555<I>>>
 └── ...
```

As long as a type implements `DriverAccess`, it can be used to construct GPIO pins.

This keeps the GPIO API independent from the synchronization strategy.

---

# Example

```rust
use xl9555_hal::Xl9555;

// Initialize your I2C peripheral first...

let mut gpio = Xl9555::new(i2c, address);

// Configure pin
gpio.set_output(PinId::P00)?;
gpio.set_high(PinId::P00)?;
```

Using the high-level pin API:

```rust
let mut led = gpio.pin(PinId::P00);

led.set_high()?;
led.toggle()?;
```

---

# Shared Driver

The library supports sharing a single XL9555 instance safely.

Example using `critical_section`:

```rust
use critical_section::Mutex;
use core::cell::RefCell;

let gpio = Mutex::new(RefCell::new(gpio));

// Create pins from the shared driver
```

---

# Cargo Features

| Feature            | Description                                     |
| ------------------ | ----------------------------------------------- |
| `critical-section` | Enable `critical_section` shared access support |

Default features:

```toml
[features]
default = ["critical-section"]

critical-section = ["dep:critical-section"]
```

---

# MSRV

The crate follows the current stable Rust release compatible with `embedded-hal` 1.0.

---

# License

Licensed under either of

* MIT
* Apache-2.0

at your option.
