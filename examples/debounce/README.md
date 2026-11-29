# Debounce

A toggle switch again — but this time the press is *debounced* in
software, so one physical press always counts as exactly one.

**Wiring:** a switch or pushbutton between pin 5 and a ground pin
(pin 11 or pin 17); `pin_input` provides the pull-up.

**What to observe:** mechanical contacts rattle for a few
milliseconds, producing phantom presses. `stable_pressed` demands
four identical samples in a row (about 20 ms of calm) before it
trusts the reading. Compare with the plain toggle example: same
behavior on a good switch, far fewer surprises on a cheap one.
