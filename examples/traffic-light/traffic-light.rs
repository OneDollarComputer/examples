// One Dollar Computer — https://onedollarcomputer.com
// Examples & docs: https://odc.rs

use odc::*;

// A traffic light: pin 0 = red, pin 1 = yellow, pin 2 = green.
// Green rests longest, yellow warns, red stops, and red+yellow
// together means "get ready".
fn main() {
    let red = 0u8;
    let yellow = 1u8;
    let green = 2u8;

    pin_output(red);
    pin_output(yellow);
    pin_output(green);

    loop {
        // Go.
        pin_clear(red);
        pin_clear(yellow);
        pin_set(green);
        delay(3000);
        // Warning.
        pin_clear(green);
        pin_set(yellow);
        delay(800);
        // Stop.
        pin_clear(yellow);
        pin_set(red);
        delay(3000);
        // Get ready: red and yellow together.
        pin_set(yellow);
        delay(800);
    }
}
