# AtomicBeacon-Hybrid

ESP32-C3 Multiband 6 time-signal transmitter — an experimental, independently controlled USB + Wi-Fi variant of [Rob Longbottom's MultiBand6-ESP32-AtomicBeacon](https://github.com/thomaslr/MultiBand6-ESP32-AtomicBeacon).

> **Project status (2026-12-13):** Repository initialized. The full v0.1.26-stability.8-hybrid source import is being prepared; do not assume the current main branch contains flashable firmware.

## Why this variant?

- Native ESP32-C3 **USB Serial/JTAG** control using the browser **Web Serial API**. USB control does not require the board to join Wi-Fi.
- USB-side configuration, host-computer clock synchronization, broadcast control, and diagnostics.
- Optional Wi-Fi / Setup AP control and common diagnostic events.
- Optional WWVB 8-bit reduced-carrier experiment alongside the official precision 1-bit PWM default.
- Experimental browser-based factory-BIN flashing interface (**not yet hardware-verified**).
- Breadboard-compatible air-core transmission coil; no custom PCB is required for the tested setup.

## Verified hardware results

Using an ESP32-C3 SuperMini, a series resistor, a hand-wound air-core coil, and a Casio GW-BX5600-1A1, the project owner reported successful real-watch synchronization via **USB control with the board not connected to an external Wi-Fi network**:

| Watch Home City | Station | Result |
| --- | --- | --- |
| LON (London) | MSF, DCF77 | Passed |
| DEN (Denver) | WWVB, 1-bit precision PWM | Passed |
| DEN (Denver) | WWVB, experimental 8-bit weak-carrier PWM | Passed |
| BJS (Beijing) | BPC | Passed |
| SEL (Seoul) | JJY 40 kHz, JJY 60 kHz | Passed |
| TPE (Taipei) | JJY 40 kHz | Passed |

These are functional pass observations, **not** a statistically measured success rate or oscilloscope verification of carrier amplitude. A screen may show a local Setup AP even when the board is not joined to an external Wi-Fi network.

## Development workflow

- `main`: baseline / reviewed changes.
- `develop`: source integration and upcoming changes.
- Existing original project work and intellectual property are credited to **Robert Longbottom (@thomaslr)**.
- Firmware testing, fixes, and changes are documented before merging to `main`.

## Limitations

The integrated browser-based firmware flashing has **not** yet been tested on the physical ESP32-C3. Do not erase your known-working firmware without a recovery option. Full ESP-IDF builds, long-term reliability, and RF output measurements are separate validation steps.

## Licensing and attribution

This repository is a derivative of the original AtomicBeacon project. Preserve the original project's license terms, copyright notices, GPL-3.0-only software notices, and CERN-OHL-S-v2 hardware licensing as applicable. See the upstream project for original hardware schematics, build documentation, and terms. When the full source is imported, its original `LICENSE` and `LICENSES/` materials must accompany it.

## Upstream

Original project: https://github.com/thomaslr/MultiBand6-ESP32-AtomicBeacon
