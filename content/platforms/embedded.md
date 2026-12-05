---
title: Embedded Rust
section: platforms
order: 50
roadmap: [Embedded and Systems, embedded-hal, rppal, nrf-hal]
summary: no_std, embedded-hal traits for portable drivers, a chip HAL (nrf-hal), and Raspberry Pi GPIO with rppal.
---

On microcontrollers there is no operating system, so code is `#![no_std]`: no heap by default, no files, no threads. **embedded-hal** defines traits for pins, delays, I2C, SPI and serial, so a driver written against the traits works on any chip. Each chip family has a HAL crate that implements them, such as **nrf-hal** for Nordic nRF52 chips. On a Raspberry Pi, which runs Linux, **rppal** gives direct access to GPIO, I2C, SPI and PWM.

## Cheat sheet

| You want to | Write or run |
|---|---|
| Add a target | `rustup target add thumbv7em-none-eabihf` (Cortex-M4F and M7F, such as the nRF52840) |
| Build for it | `cargo build --target thumbv7em-none-eabihf`, or set it in `.cargo/config.toml` |
| Flash and run | `cargo install probe-rs-tools`, then `cargo run` with probe-rs as the runner |
| No standard library | `#![no_std]`, plus `#![no_main]` and `#[entry]` from `cortex-m-rt` in the binary |
| A panic handler | `panic-halt` or `panic-probe` |
| Logging over the debug probe | `defmt` with `defmt-rtt` |
| A pin as output | `OutputPin::set_high()`, `set_low()`; `StatefulOutputPin::toggle()` |
| A delay | `DelayNs::delay_ms(250)` |
| Async embedded | the `embassy` framework |
| Raspberry Pi GPIO | `Gpio::new()?.get(23)?.into_output()` (rppal) |
| Cross-compile for a Pi | `cross build --target aarch64-unknown-linux-gnu` |

## A portable driver and an nRF52840

This library is compiled for `thumbv7em-none-eabihf` by the checker. The `Blinker` driver depends only on embedded-hal traits; the last function wires it to a real nRF52840 pin with nrf-hal.

{{example embedded_blink}}

## Raspberry Pi GPIO with rppal

Compiled by the checker; running it needs a Raspberry Pi.

{{example rppal_gpio}}

## Coming from Ruby or JavaScript

- It is the space of Arduino or MicroPython and Johnny-Five, with Rust's guarantees: the HAL's types make it a compile error to, for example, use a pin configured as input as an output.

## Common errors

**"can't find crate for `std`".** A dependency needs the standard library. Use crates marked `no_std`, or their `default-features = false` variants.

**"`#[panic_handler]` function required, but not found".** Add a panic crate such as `panic-halt` to the binary.

**Linker errors about memory regions.** The binary needs a `memory.x` linker script describing the chip's flash and RAM, usually from the board's template.

## Under the hood

Peripherals are memory-mapped registers. PAC crates (peripheral access crates) are generated from the vendor's SVD files and give typed register access; HAL crates build safe pin and bus types on top and implement embedded-hal. Pin modes are encoded in types, so configuration mistakes are caught at compile time.

## Links

- [The Embedded Rust Book](https://docs.rust-embedded.org/book/), [embedded-hal](https://docs.rs/embedded-hal/1.0.0/embedded_hal/), [nrf-hal](https://github.com/nrf-rs/nrf-hal), [rppal](https://docs.rs/rppal/0.22.1/rppal/)
