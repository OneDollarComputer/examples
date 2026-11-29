# Metronome

A steady 4/4 beat at about 120 beats per minute: an external LED
ticks every beat, and the onboard LED accents the first beat of
each bar.

**Wiring:** an LED (with series resistor) on pin 0 returning to a
ground pin (pin 11 or pin 17). The accent LED is the onboard one
(pin 19).

**What to observe:** each beat is 120 ms of light plus 380 ms of
dark — the *period* is what sets the tempo, not the flash. Change
the two delays so they add up to 1000 and the metronome slows to
60 beats per minute.
