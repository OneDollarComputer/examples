# Servo switch

Hold the switch and the servo swings to 180°; let go and it returns
to 0°. Input and motion in one small program.

**Wiring:** servo signal on pin 6, powered from pin 18 (+5 V) and
ground; a switch or pushbutton between pin 5 and a ground pin
(pin 11 or pin 17) — `pin_input` provides its pull-up.

**What to observe:** the program tracks the *current* target and
only calls `write` when the switch asks for a different one, so the
servo is not re-commanded fifty times a second. Remembering what
you last asked for is a pattern you will use everywhere.
