# Servo sweep speeds

The servo climbs from 0° to 180° slowly, then snaps back to 0° as
fast as it can, over and over.

**Wiring:** the servo's signal wire on pin 6; power the servo from
pin 18 (+5 V) and ground (pin 11 or pin 17), as the servo's own
documentation directs.

**What to observe:** the only difference between the two trips is
`step_ms` — extra milliseconds per degree. 30 ms per degree makes
the climb take seconds; 0 makes the return a snap. Speed is data,
not different code.
