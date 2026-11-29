# Toggle switch

Each press flips the onboard LED: on, off, on, off — like a light
switch. Holding the switch down changes nothing.

**Wiring:** a switch or pushbutton between pin 5 and a ground pin
(pin 11 or pin 17); `pin_input` provides the pull-up.

**What to observe:** the program remembers the previous reading in
`was_pressed` and only acts when the reading *changes* from released
to pressed. That change is called an edge, and it is the difference
between a toggle and a flickering mess.
