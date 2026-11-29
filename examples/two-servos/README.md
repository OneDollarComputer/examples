# Two servos

Two servos move as mirror images: one at 0° while the other is at
180°, then they swap. Face to face, they look like flapping wings
or a tiny pair of arms waving in opposite phase.

**Wiring:** first servo's signal on pin 6, second servo's signal on
pin 7; power both from pin 18 (+5 V) and ground (pin 11 or pin 17),
as the servos' own documentation directs.

**What to observe:** each servo is its own `Servo` value with its
own pin — one servo per pin, and your loop stays in charge of the
choreography.
