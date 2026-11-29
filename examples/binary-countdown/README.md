# Binary countdown

Four LEDs count down from 15 to 0 in binary; at zero, all four flash
three times — liftoff — and the countdown starts again.

**Wiring:** one LED (with series resistor) on each of pins 0, 1, 2
and 3, each returning to a ground pin (pin 11 or pin 17). Pin 0 is
the 1s place, pin 3 the 8s.

**What to observe:** the same `show` helper as the binary counter,
driven in reverse, plus a nested-loop celebration at zero.
