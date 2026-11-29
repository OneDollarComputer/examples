// One Dollar Computer — https://onedollarcomputer.com
// Examples & docs: https://odc.rs

use odc::*;

// A tour of the computer's usable GPIO pins: light each one in turn,
// then light them all at once. The list skips the power, ground,
// not-connected and special pins on purpose.
fn main() {
    let pins = [0u8, 1, 2, 3, 4, 5, 6, 7, 8, 9, 14, 15];
    for p in pins {
        pin_output(p);
    }

    loop {
        for p in pins {
            pin_set(p);
            delay(300);
            pin_clear(p);
        }
        // Finale: everything on, then everything off.
        for p in pins {
            pin_set(p);
        }
        delay(800);
        for p in pins {
            pin_clear(p);
        }
        delay(800);
    }
}
