# Hardware verification record — 2026-12-13

**Test hardware:** ESP32-C3 SuperMini, breadboard, 220 Ω series resistor (power rating not recorded), hand-wound air-core coil (0.3 mm enamelled wire, approximately 40 mm diameter, 20 turns). **Receiving watch:** Casio GW-BX5600-1A1.

**Connection:** Testing and transmission control via USB Serial/JTAG. The board was not connected to an external Wi-Fi network; an ESP32 Setup AP may still be active.

| Home City | Station | Mode | Result |
| --- | --- | --- | --- |
| LON | MSF (60 kHz) | Precision 1-bit PWM | PASS |
| LON | DCF77 (77.5 kHz) | Precision 1-bit PWM | PASS |
| DEN | WWVB (60 kHz) | Precision 1-bit PWM | PASS |
| DEN | WWVB (60 kHz) | Experimental weak carrier, 8-bit PWM | PASS |
| BJS | BPC (68.5 kHz) | Precision 1-bit PWM | PASS |
| SEL | JJY 40 kHz | Precision 1-bit PWM | PASS |
| SEL | JJY 60 kHz | Precision 1-bit PWM | PASS |
| TPE | JJY 40 kHz | Precision 1-bit PWM | PASS |

**USB checks:** Standalone USB device control, host time synchronization, configuration, transmission start/stop and diagnostic logs reported successful.

**Not yet verified:** integrated browser-based BIN flashing; oscilloscope-measured RF carrier output; long-term repeatability; cross-watch compatibility.

**Interpretation:** PASS means at least one successful real-watch synchronization in the reported setup. It does not establish a numerical success probability or mean transmission range.

**Circuit diagrams:** [Traditional Chinese](../../pcb/diagrams/hand-wound-coil-zh-TW.svg) · [English](../../pcb/diagrams/hand-wound-coil-en.svg). GPIO 1 is the firmware carrier output; the series path to GND is inferred from the photo and requires physical pin verification.
