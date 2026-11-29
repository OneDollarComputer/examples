// One Dollar Computer — https://onedollarcomputer.com
// Examples & docs: https://odc.rs

use odc::*;

// pin_set / pin_clear are logical. Their cousins pin_high / pin_low
// speak in raw electrical levels: high means the pin is driven to
// the supply voltage, low means ground. On an ordinary output pin
// they blink an LED just the same.
fn main() {
    let pin = 0u8;
    pin_output(pin);

    loop {
        pin_high(pin);
        delay(300);
        pin_low(pin);
        delay(300);
    }
}
