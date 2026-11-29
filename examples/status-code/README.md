# Status code

The onboard LED reports a two-part blink code: two flashes, a pause,
five flashes, a long pause — forever. Counting flashes is how simple
machines announce a status when they have no screen.

**Wiring:** nothing to wire — the LED is built in (pin 19).

**What to observe:** you can read the code by counting. `blink_count`
takes the number as a parameter, so changing the message is changing
two numbers in `main`.
