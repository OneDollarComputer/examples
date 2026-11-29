// One Dollar Computer — https://onedollarcomputer.com
// Examples & docs: https://odc.rs

use odc::*;

// An alarm strobe: three sharp flashes in sync on two outputs at
// once — the onboard LED and an external LED on pin 0 — then a
// quiet second to breathe.
fn strobe() {
    for _ in 0..3 {
        led_on();
        pin_set(0);
        delay(70);
        led_off();
        pin_clear(0);
        delay(70);
    }
}

fn main() {
    pin_output(0);

    loop {
        strobe();
        delay(900);
    }
}
