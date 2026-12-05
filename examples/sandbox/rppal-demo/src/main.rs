use std::error::Error;
use std::thread;
use std::time::Duration;

use rppal::gpio::Gpio;

const LED_PIN: u8 = 23; // BCM numbering, physical pin 16

fn main() -> Result<(), Box<dyn Error>> {
    let gpio = Gpio::new()?; // fails on anything that is not a Raspberry Pi
    let mut led = gpio.get(LED_PIN)?.into_output();
    let button = gpio.get(24)?.into_input_pullup();

    for _ in 0..5 {
        led.toggle();
        thread::sleep(Duration::from_millis(500));
    }
    println!("button pressed: {}", button.is_low()); // pulled up, so pressed reads low
    Ok(())
}
