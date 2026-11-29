// One Dollar Computer — https://onedollarcomputer.com
// Examples & docs: https://odc.rs

use odc::*;

// Show a value in binary on four LEDs: pin 0 is the 1s place, pin 1
// the 2s, pin 2 the 4s, pin 3 the 8s.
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

    let mut n: u8 = 0;
    loop {
        show(n, pins);
        delay(600);
        n = (n + 1) & 0x0F;
    }
}
