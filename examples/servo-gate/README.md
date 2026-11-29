# Servo gate

Press the switch and a servo arm lifts a little gate (or barrier,
or drawbridge) to 90°; after three seconds it closes. A complete
tiny machine: sense, decide, act, wait.

**Wiring:** servo signal on pin 6, powered from pin 18 (+5 V) and
ground; a switch or pushbutton between pin 5 and a ground pin
(pin 11 or pin 17) — `pin_input` provides its pull-up. Tape a light
card arm to the servo horn to be the gate.

**What to observe:** after closing, the program waits for the
switch to be released before it will open again — without that
wait, a held switch would reopen the gate forever.
