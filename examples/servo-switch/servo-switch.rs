// One Dollar Computer — https://onedollarcomputer.com
// Examples & docs: https://odc.rs

use odc::*;
use odc::servo::*;

// A switch aims the servo: pressed, it points to 180; released, it
// returns to 0. The servo is only told to move when the target
// actually changes.
fn main() {
    let switch = 5u8;
    pin_input(switch);

    let mut s = Servo::attach(6);
    let mut target: u8 = 0;
    s.write(target);

    loop {
        let want: u8 = if !pin_read(switch) { 180 } else { 0 };
        if want != target {
            target = want;
            s.write(target);
        }
        delay(20);
    }
}
