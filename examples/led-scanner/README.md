# LED scanner

A single dot of light sweeps up a row of five LEDs and back down
again, bouncing at the ends instead of jumping.

**Wiring:** one LED (with series resistor) on each of pins 0, 1, 2, 3
and 4, each returning to a ground pin (pin 11 or pin 17).

**What to observe:** the motion is smooth because the end pins are
not repeated on the way back — the return loop covers only the middle
pins, in reverse order (`.rev()`).
