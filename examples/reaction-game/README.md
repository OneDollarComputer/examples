# Reaction game

Wait for the onboard LED to light, then hit the switch as fast as
you can. The LED grades you in public: one blink per 100 ms of
reaction time. Jump the start and you get five angry blinks.

**Wiring:** a switch or pushbutton between pin 5 and a ground pin
(pin 11 or pin 17); `pin_input` provides the pull-up. The LED is the
onboard one (pin 19).

**What to observe:** the wait changes every round so you cannot
memorize it. A fast human scores 2–3 blinks; see if you can beat
your own best. Timing here is just counting `delay(10)` steps —
that is all a stopwatch is.
