// One Dollar Computer — https://onedollarcomputer.com
// Examples & docs: https://odc.rs

use odc::*;

// One switch, two meanings. A short press gets three quick blinks; a
// long press (held for 800 ms or more) gets a steady two-second
// light. The program times the press by counting while it is held.
fn main() {
    let switch = 5u8;
    pin_input(switch);

    loop {
        if !pin_read(switch) {
            let mut held_ms: u32 = 0;
            while !pin_read(switch) {
                delay(10);
                held_ms += 10;
            }
            if held_ms >= 800 {
                led_on();
                delay(2000);
                led_off();
            } else {
                for _ in 0..3 {
                    led_on();
                    delay(120);
                    led_off();
                    delay(120);
                }
            }
        }
        delay(10);
    }
}
