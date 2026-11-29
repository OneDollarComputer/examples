// One Dollar Computer — https://onedollarcomputer.com
// Examples & docs: https://odc.rs

use odc::*;

// A reaction game. Wait for the LED… when it lights, press the
// switch as fast as you can. The LED then blinks back your reaction
// time: one blink per 100 ms. Press too early and you get five
// angry blinks instead.
fn main() {
    let switch = 5u8;
    pin_input(switch);

    let mut wait_ms: u32 = 1500;
    loop {
        led_off();
        // The wait: watch for a jump start the whole time.
        let mut waited: u32 = 0;
        let mut fault = false;
        while waited < wait_ms {
            if !pin_read(switch) {
                fault = true;
                break;
            }
            delay(10);
            waited += 10;
        }

        if fault {
            for _ in 0..5 {
                led_on();
                delay(80);
                led_off();
                delay(80);
            }
        } else {
            led_on();
            // Measure the reaction in 10 ms steps, up to 2 seconds.
            let mut reaction: u32 = 0;
            while pin_read(switch) && reaction < 2000 {
                delay(10);
                reaction += 10;
            }
            led_off();
            // Report the score after a short pause.
            delay(400);
            let blinks = reaction / 100;
            let mut i = 0;
            while i < blinks {
                led_on();
                delay(150);
                led_off();
                delay(150);
                i += 1;
            }
        }

        // A different wait next round keeps you honest.
        wait_ms += 700;
        if wait_ms > 4000 {
            wait_ms = 1200;
        }
        delay(1000);
    }
}
