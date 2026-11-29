// One Dollar Computer — https://onedollarcomputer.com
// Examples & docs: https://odc.rs

use odc::*;

// The first program: blink the onboard LED (pin 19) once per second.
fn main() {
    pin_output(LED);

    loop {
        pin_set(LED);
        delay(500);
        pin_clear(LED);
        delay(500);
    }
}
