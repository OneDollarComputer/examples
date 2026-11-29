# LED chaser

Five external LEDs light one after another in a moving dot that wraps
around and starts again.

**Wiring:** one LED (with series resistor) on each of pins 0, 1, 2, 3
and 4, each returning to a ground pin (pin 11 or pin 17).

**What to observe:** the dot travels down the row and jumps back to
the start. The pins live in an array, and both loops simply walk the
array — add a pin to the list and the show gets longer.
