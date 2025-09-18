## A quick proof of concept SBUS2 Telemetry example
- Working on esp32s3 (waveshare esp32 s3 zero) with Futuba R7208SB

## Wiring
I used UART1 with rx on pin 1 and tx on pin 2. The sbus rx line is connected to rx (pin 1) and a 1Kohm resistor connects rx to tx (pin 2 to pin 1).

## Todo
 - Current the strict timing mean there isn't time to do much else. Need to explore options (async, interupts, using second core, etc) for freeing up the main loop.
 - update to esp-hal v1 once released
