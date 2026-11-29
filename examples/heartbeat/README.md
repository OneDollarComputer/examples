# Heartbeat

The onboard LED beats like a heart: two short thumps close together,
then a pause.

**Wiring:** nothing to wire — the LED is built in (pin 19).

**What to observe:** thump-thump … thump-thump. The pattern lives in
its own function, `thump()`, so `main` reads like the rhythm itself.
This example also uses the `led_on()` / `led_off()` shortcuts.
