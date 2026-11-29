# Binary counter

Four LEDs count from 0 to 15 in binary and start over. This is how
computers themselves count — each LED is one bit.

**Wiring:** one LED (with series resistor) on each of pins 0, 1, 2
and 3, each returning to a ground pin (pin 11 or pin 17). Pin 0 is
the 1s place, pin 1 the 2s, pin 2 the 4s, pin 3 the 8s.

**What to observe:** 0 (all off), 1, 2, 3 (two lit) … up to 15 (all
lit). `show` peels off one bit at a time with `& 1` and `>>= 1`.
