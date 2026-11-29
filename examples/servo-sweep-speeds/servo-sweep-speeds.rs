// One Dollar Computer — https://onedollarcomputer.com
// Examples & docs: https://odc.rs

use odc::*;
use odc::servo::*;

// Sweep up slowly, snap back fast. sweep() moves one degree per
// signal frame; its step_ms is extra waiting between degrees, so
// the same function gives any speed from stately to snappy.
fn main() {
    let mut s = Servo::attach(6);

    loop {
        s.sweep(0, 180, 30);
        s.sweep(180, 0, 0);
        delay(300);
    }
}
