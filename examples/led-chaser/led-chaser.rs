// One Dollar Computer — https://onedollarcomputer.com
// Examples & docs: https://odc.rs

use odc::*;

// A row of five LEDs lights up one after another, like a sign chasing
// its own tail. The pin list is an array, so the row can grow.
fn main() {
    let pins = [0u8, 1, 2, 3, 4];
    for p in pins {
        pin_output(p);
    }

    loop {
        for p in pins {
            pin_set(p);
            delay(120);
            pin_clear(p);
        }
    }
}
