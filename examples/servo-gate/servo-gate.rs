// One Dollar Computer — https://onedollarcomputer.com
// Examples & docs: https://odc.rs

use odc::*;
use odc::servo::*;

// A little gate. Press the switch and the servo arm rises to open
// it; three seconds later it lowers again. One press, one visit —
// the gate will not reopen until the switch is released and
// pressed again.
fn main() {
    let switch = 5u8;
    pin_input(switch);

    let mut gate = Servo::attach(6);
    gate.write(0);

    loop {
        if !pin_read(switch) {
            gate.write(90);
            delay(3000);
            gate.write(0);
            while !pin_read(switch) {
                delay(10);
            }
        }
        delay(10);
    }
}
