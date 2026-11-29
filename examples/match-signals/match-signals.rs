// One Dollar Computer — https://onedollarcomputer.com
// Examples & docs: https://odc.rs

use odc::*;

// Four states, four signals. A match picks the behavior for the
// current state; the state advances every round. This is the shape
// of every state machine: a state, a table of behaviors, a step.
fn signal(state: u8) {
    match state {
        0 => {
            led_on();
            delay(600);
            led_off();
        }
        1 => {
            for _ in 0..2 {
                led_on();
                delay(150);
                led_off();
                delay(150);
            }
        }
        2 => {
            for _ in 0..3 {
                led_on();
                delay(150);
                led_off();
                delay(150);
            }
        }
        _ => {
            led_on();
            delay(150);
            led_off();
            delay(150);
            led_on();
            delay(600);
            led_off();
        }
    }
}

fn main() {
    let mut state: u8 = 0;
    loop {
        signal(state);
        delay(900);
        state += 1;
        if state > 3 {
            state = 0;
        }
    }
}
