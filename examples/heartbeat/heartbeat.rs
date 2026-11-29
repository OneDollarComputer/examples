// One Dollar Computer — https://onedollarcomputer.com
// Examples & docs: https://odc.rs

use odc::*;

// A heartbeat has two close beats and then a rest. One function per
// idea keeps the pattern readable.
fn thump() {
    led_on();
    delay(120);
    led_off();
    delay(120);
    led_on();
    delay(120);
    led_off();
}

fn main() {
    loop {
        thump();
        delay(760);
    }
}
