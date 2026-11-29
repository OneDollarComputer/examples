// One Dollar Computer — https://onedollarcomputer.com
// Examples & docs: https://odc.rs

use odc::*;

// A metronome in 4/4 time. An external LED on pin 0 ticks every
// beat; the onboard LED flashes on the first beat of each bar so
// you can feel where the bar starts.
fn main() {
    let beat_pin = 0u8;
    pin_output(beat_pin);
    pin_output(LED);

    loop {
        for beat in 0..4 {
            if beat == 0 {
                pin_set(LED);
            }
            pin_set(beat_pin);
            delay(120);
            pin_clear(beat_pin);
            pin_clear(LED);
            delay(380);
        }
    }
}
