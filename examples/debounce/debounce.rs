// One Dollar Computer — https://onedollarcomputer.com
// Examples & docs: https://odc.rs

use odc::*;

// Real switch contacts bounce: one press can look like several.
// stable_pressed samples the pin until the same level shows up
// several times in a row, and only then believes it.
fn stable_pressed(pin: u8) -> bool {
    let mut stable = 0;
    let mut last = pin_read(pin);
    while stable < 4 {
        delay(5);
        let now = pin_read(pin);
        if now == last {
            stable += 1;
        } else {
            last = now;
            stable = 0;
        }
    }
    !last // pull-up input: pressed pulls the pin low
}

fn main() {
    let switch = 5u8;
    pin_input(switch);

    let mut on = false;
    loop {
        if stable_pressed(switch) {
            on = !on;
            if on {
                led_on();
            } else {
                led_off();
            }
            // Wait for a real release before the next press counts.
            while !pin_read(switch) {
                delay(5);
            }
            delay(20);
        }
        delay(5);
    }
}
