# Servo positions

A hobby servo visits six positions — 0°, 45°, 90°, 135°, 180° and
back to 90° — pauses at each, and repeats.

**Wiring:** the servo's signal wire on pin 6 (the proven servo
pin); power the servo from pin 18 (+5 V) and ground (pin 11 or
pin 17), as the servo's own documentation directs.

**What to observe:** `write` moves and *holds*: it keeps sending the
position signal for about half a second, which is what makes the
servo stay put instead of going limp. Angles are clamped to
0–180 by the library.
