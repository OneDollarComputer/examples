# Long press vs short press

Tap the switch and the LED answers with three quick blinks. Hold it
for about a second and the answer is a long, steady light. One
switch, two commands.

**Wiring:** a switch or pushbutton between pin 5 and a ground pin
(pin 11 or pin 17); `pin_input` provides the pull-up.

**What to observe:** while the switch is held, the program counts
10 ms steps into `held_ms`; the decision happens at release, by
comparing the count with the 800 ms threshold. Try changing the
threshold and feel where "long" begins.
