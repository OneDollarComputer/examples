// One Dollar Computer — https://onedollarcomputer.com
// Examples & docs: https://odc.rs

use odc::*;

// Like the chaser, but the dot bounces: up the row and back down,
// never jumping. The return trip walks the middle pins in reverse.
fn main() {
    let pins = [0u8, 1, 2, 3, 4];
    for p in pins {
        pin_output(p);
    }

    loop {
        for i in 0..5 {
            pin_set(pins[i]);
            delay(110);
            pin_clear(pins[i]);
        }
        for i in (1..4).rev() {
            pin_set(pins[i]);
            delay(110);
            pin_clear(pins[i]);
        }
    }
}
