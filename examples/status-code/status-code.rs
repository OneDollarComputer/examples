// One Dollar Computer — https://onedollarcomputer.com
// Examples & docs: https://odc.rs

use odc::*;

// Blink a number by counting flashes. Machines that cannot talk use
// blink codes to report status; here the code is "2, then 5".
fn blink_count(n: u8) {
    let mut i = 0;
    while i < n {
        led_on();
        delay(180);
        led_off();
        delay(180);
        i += 1;
    }
}

fn main() {
    loop {
        blink_count(2);
        delay(700);
        blink_count(5);
        delay(1600);
    }
}
