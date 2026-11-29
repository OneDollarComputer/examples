# Pattern player

The blink rhythm is not in the code — it is in a *list*. An array of
durations is played back, alternating the LED on and off, so editing
the music means editing the data.

**Wiring:** nothing to wire — the LED is built in (pin 19).

**What to observe:** the pattern goes short-short-short-long-long
like a little drum figure. Write your own list (keep it an even
number of entries so it ends with the LED off) and the same player
performs it.
