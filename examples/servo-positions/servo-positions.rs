// One Dollar Computer — https://onedollarcomputer.com
// Examples & docs: https://odc.rs

use odc::*;
use odc::servo::*;

// A servo steps through a row of angles and starts over. Each
// write() moves to the angle and holds the signal for about half a
// second, so the extra delay is just breathing room.
fn main() {
    let mut s = Servo::attach(6);
    let angles = [0u8, 45, 90, 135, 180, 90];

    loop {
        for a in angles {
            s.write(a);
            delay(400);
        }
    }
}
