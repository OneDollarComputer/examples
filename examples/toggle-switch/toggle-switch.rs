// One Dollar Computer — https://onedollarcomputer.com
// Examples & docs: https://odc.rs

use odc::*;

// Press the switch once and the LED turns on; press again and it
// turns off. The trick is edge detection: react to the moment the
// press starts, not to the whole time the switch is held.
fn main() {
    let switch = 5u8;
    pin_input(switch);

    let mut on = false;
    let mut was_pressed = false;

    loop {
        let pressed = !pin_read(switch);
        if pressed && !was_pressed {
            on = !on;
            if on {
                led_on();
            } else {
                led_off();
            }
            delay(30); // a little debounce
        }
        was_pressed = pressed;
        delay(10);
    }
}
