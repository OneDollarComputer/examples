// One Dollar Computer — https://onedollarcomputer.com
// Examples & docs: https://odc.rs

use odc::*;

// A rhythm stored as data: a list of durations in milliseconds.
// The player alternates the LED on and off, staying for each
// duration in the list, then starts the list over.
fn main() {
    let pattern = [100u32, 100, 100, 100, 100, 300, 300, 300, 100, 300];

    loop {
        let mut on = true;
        for step in pattern {
            if on {
                led_on();
            } else {
                led_off();
            }
            delay(step);
            on = !on;
        }
        led_off();
        delay(600);
    }
}
