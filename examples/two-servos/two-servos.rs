// One Dollar Computer — https://onedollarcomputer.com
// Examples & docs: https://odc.rs

use odc::*;
use odc::servo::*;

// Two servos in mirror motion: when one is at 0 the other is at
// 180, then they trade places. Mounted face to face, they flap like
// a pair of wings.
fn main() {
    let mut a = Servo::attach(6);
    let mut b = Servo::attach(7);

    loop {
        a.write(0);
        b.write(180);
        delay(300);
        a.write(180);
        b.write(0);
        delay(300);
    }
}
