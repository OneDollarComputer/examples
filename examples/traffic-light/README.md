# Traffic light

A full traffic-light cycle on three LEDs: green, yellow, red, then
red and yellow together before green again — the real sequence used
in many countries.

**Wiring:** red LED on pin 0, yellow LED on pin 1, green LED on
pin 2, each with its series resistor returning to a ground pin
(pin 11 or pin 17).

**What to observe:** naming the pins `red`, `yellow` and `green` in
the code makes the cycle read like the real thing. Timing is part of
the behavior: green and red rest for 3 seconds, the transitions get
0.8.
