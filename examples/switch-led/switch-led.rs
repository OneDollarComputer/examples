// One Dollar Computer — https://onedollarcomputer.com
// Examples & docs: https://odc.rs

use odc::*;

// A switch on pin 5 controls the onboard LED: pressed, LED on;
// released, LED off. The input uses its pull-up, so the switch only
// needs to connect the pin to ground when pressed — a pressed switch
// reads low.
fn main() {
    let switch = 5u8;
    pin_input(switch);

    loop {
        if !pin_read(switch) {
            led_on();
        } else {
            led_off();
        }
        delay(10);
    }
}
