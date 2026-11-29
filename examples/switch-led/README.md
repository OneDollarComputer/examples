# Switch LED

Your first input: hold a switch down and the onboard LED lights;
let go and it goes out.

**Wiring:** a switch or pushbutton between pin 5 and a ground pin
(pin 11 or pin 17). Nothing else — `pin_input` turns on the pin's
pull-up, so no resistor is needed.

**What to observe:** with a pull-up input, the pin reads *high* when
the switch is open and *low* when it is pressed. That is why the code
tests `!pin_read(switch)` for "pressed". Note the switch is external:
the computer's own button (pin 13) is only for entering the
bootloader and is never a program input.
