// One Dollar Computer — https://onedollarcomputer.com
// Examples & docs: https://odc.rs

use odc::*;

// Count switch presses and show the count in binary on four LEDs.
// After 15 it wraps back to 0.
fn show(value: u8, pins: [u8; 4]) {
    let mut v = value;
    for p in pins {
        if v & 1 == 1 {
            pin_set(p);
        } else {
            pin_clear(p);
        }
        v >>= 1;
    }
}

fn main() {
    let pins = [0u8, 1, 2, 3];
    for p in pins {
        pin_output(p);
    }
    let switch = 5u8;
    pin_input(switch);

    let mut count: u8 = 0;
    show(count, pins);

    let mut was_pressed = false;
    loop {
        let pressed = !pin_read(switch);
        if pressed && !was_pressed {
            count = (count + 1) & 0x0F;
            show(count, pins);
            delay(30); // a little debounce
        }
        was_pressed = pressed;
        delay(10);
    }
}
