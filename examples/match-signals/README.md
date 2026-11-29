# Match signals

The LED cycles through four different signals — a long glow, two
blinks, three blinks, and a short-long pair — chosen by a `match` on
a state number.

**Wiring:** nothing to wire — the LED is built in (pin 19).

**What to observe:** `main` only keeps the state and advances it;
the `match` in `signal` is the table that says what each state
means. Adding a fifth signal is adding one arm to the match (and
raising the wrap limit).
