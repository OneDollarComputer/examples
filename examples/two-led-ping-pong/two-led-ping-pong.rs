// One Dollar Computer — https://onedollarcomputer.com
// Examples & docs: https://odc.rs

use odc::*;

// Two LEDs take turns: the onboard LED (pin 19) and an external LED on
// pin 0. Exactly one of them is on at any moment.
fn main() {
    pin_output(LED);
    pin_output(0);

    loop {
        pin_set(LED);
        pin_clear(0);
        delay(400);
        pin_clear(LED);
        pin_set(0);
        delay(400);
    }
}
