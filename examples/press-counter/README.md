# Press counter

Every press of the switch adds one to a counter, and the count is
always on display in binary on four LEDs.

**Wiring:** LEDs (with series resistors) on pins 0, 1, 2 and 3
returning to a ground pin; a switch or pushbutton between pin 5 and
a ground pin (pin 11 or pin 17).

**What to observe:** press and the display steps 1, 2, 3 … in binary
(pin 0 is the 1s place). It combines the binary counter's `show`
with the toggle switch's edge detection — most programs are built
from pieces like these.
