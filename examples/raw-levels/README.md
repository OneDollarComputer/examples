# Raw levels

The same blink, driven with the *electrical* API: `pin_high` and
`pin_low` set the pin's actual voltage instead of its logical
meaning.

**Wiring:** an LED (with series resistor) on pin 0 returning to a
ground pin (pin 11 or pin 17).

**What to observe:** on an ordinary pin, logical and electrical
agree, so this looks just like the first blink. The difference
matters on the onboard LED (pin 19), which is wired so that "on" is
electrically low — that is why the LED has `pin_set` / `pin_clear`
(and `led_on` / `led_off`): they keep your code logical. Reach for
`pin_high` / `pin_low` only when the electrical level itself is the
point.
