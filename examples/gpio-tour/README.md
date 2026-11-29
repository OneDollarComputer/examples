# GPIO tour

Meet every usable GPIO pin on the computer: an LED on each one lights
in turn, then all of them light together.

**Wiring:** LEDs (with series resistors) on pins 0–9, 14 and 15,
each returning to a ground pin (pin 11 or pin 17). Use as many as you
have — the tour works with a subset too.

**What to observe:** the pin list is deliberate. Pins 10, 11, 17 and
18 are power and ground, pin 16 is not connected, pin 13 is the
bootloader button and pin 19 is the onboard LED — none of them belong
in a GPIO tour. See the
[GPIO reference](https://odc.rs/docs/gpio-reference.md) for the full
pin map.
