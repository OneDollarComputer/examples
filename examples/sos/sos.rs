// One Dollar Computer — https://onedollarcomputer.com
// Examples & docs: https://odc.rs

use odc::*;

// Morse code for SOS: three dots, three dashes, three dots.
fn dot() {
    led_on();
    delay(150);
    led_off();
    delay(150);
}

fn dash() {
    led_on();
    delay(450);
    led_off();
    delay(150);
}

fn letter_gap() {
    delay(300);
}

fn main() {
    loop {
        // S
        dot();
        dot();
        dot();
        letter_gap();
        // O
        dash();
        dash();
        dash();
        letter_gap();
        // S
        dot();
        dot();
        dot();
        // Long pause before the message repeats.
        delay(1200);
    }
}
