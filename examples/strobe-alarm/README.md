# Strobe alarm

Three hard flashes, a pause, three more — the universal "pay
attention" light. Two outputs flash in perfect sync: the onboard
LED and an external LED.

**Wiring:** an LED (with series resistor) on pin 0 returning to a
ground pin (pin 11 or pin 17). The other light is the onboard LED
(pin 19).

**What to observe:** both lights are switched inside the same
function, so they can never drift apart. Short, bright and grouped
flashes read as an alarm in a way a steady blink never does.
