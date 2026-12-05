#![no_std] // no operating system: no heap, no files, no println

use embedded_hal::delay::DelayNs;
use embedded_hal::digital::{OutputPin, StatefulOutputPin};

/// A driver written against embedded-hal traits works on any chip whose HAL implements them.
pub struct Blinker<P, D> {
    led: P,
    delay: D,
}

impl<P: StatefulOutputPin, D: DelayNs> Blinker<P, D> {
    pub fn new(led: P, delay: D) -> Self {
        Blinker { led, delay }
    }

    pub fn blink(&mut self, times: u32, ms: u32) -> Result<(), P::Error> {
        for _ in 0..times {
            self.led.toggle()?;
            self.delay.delay_ms(ms);
        }
        self.led.set_low()
    }
}

/// The same driver on a real chip: an nRF52840, with pin P0.13 as the LED.
pub fn blink_nrf52840(p: nrf52840_hal::pac::Peripherals, core: nrf52840_hal::pac::CorePeripherals) {
    use nrf52840_hal::gpio::{Level, p0};
    let port0 = p0::Parts::new(p.P0);
    let led = port0.p0_13.into_push_pull_output(Level::High);
    let delay = nrf52840_hal::Delay::new(core.SYST);
    let mut blinker = Blinker::new(led, delay);
    let _ = blinker.blink(6, 250);
}

#[allow(dead_code)]
fn assert_output<P: OutputPin>(_: &P) {} // OutputPin is the trait behind set_high and set_low
