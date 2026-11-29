# Blink

The classic first program: the onboard LED blinks on and off, half a
second each way, forever.

**Wiring:** nothing to wire — the LED is built in (pin 19).

**What to observe:** a steady one-second blink. `pin_set` turns the LED
on and `pin_clear` turns it off; the API keeps the LED logical, so you
never think about how it is wired electrically.

Next steps: change the two `delay(500)` values and recompile to change
the rhythm.
