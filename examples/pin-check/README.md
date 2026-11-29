# Pin check

The computer inspects itself: it walks pins 0 to 19 and reports
each one with the onboard LED — a short blink for a usable GPIO, a
long blink for a pin with another job.

**Wiring:** nothing to wire — the LED is built in (pin 19).

**What to observe:** count along: pins 0–9 short, then the long
blinks of the power and ground pins (10, 11), a short for 12, and
so on through the second header. `pin_is_gpio` lets a program ask
before it drives, which is how generic code stays safe on any pin.
The full map is in the
[GPIO reference](https://odc.rs/docs/gpio-reference.md).
