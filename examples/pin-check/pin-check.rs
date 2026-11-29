// One Dollar Computer — https://onedollarcomputer.com
// Examples & docs: https://odc.rs

use odc::*;

// Walk every pin number on the computer and ask each one what it
// is. A short blink means "usable GPIO"; a long blink means the pin
// has another job (power, ground, not connected, or a special role).
// After pin 19 there is a long pause, then the walk starts again.
fn main() {
    loop {
        let mut pin: u8 = 0;
        while pin < 20 {
            if pin_is_gpio(pin) {
                led_on();
                delay(120);
                led_off();
            } else {
                led_on();
                delay(450);
                led_off();
            }
            delay(250);
            pin += 1;
        }
        delay(1500);
    }
}
