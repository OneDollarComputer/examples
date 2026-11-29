// One Dollar Computer — https://onedollarcomputer.com
// Examples & docs: https://odc.rs

use odc::*;

// Show a value in binary on four LEDs (pin 0 = 1s, pin 3 = 8s).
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

    loop {
        // Count down from 15 to 0.
        let mut n: u8 = 15;
        loop {
            show(n, pins);
            delay(500);
            if n == 0 {
                break;
            }
            n -= 1;
        }
        // Liftoff: flash all four LEDs three times.
        for _ in 0..3 {
            for p in pins {
                pin_set(p);
            }
            delay(150);
            for p in pins {
                pin_clear(p);
            }
            delay(150);
        }
        delay(800);
    }
}
