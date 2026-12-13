# AtomicBeacon-Hybrid

> **Independent English edition:** GitHub Actions builds English firmware from the same reviewed radio-protocol core. The firmware has a fixed-language Wi-Fi dashboard and Setup AP, and ships with an English USB web controller. Protocol IDs and diagnostic log identifiers remain technical strings. Download files ending in **`-en`**, and do not mix them with Traditional Chinese assets.

ESP32-C3 Multiband 6 time-signal transmitter with **USB control, Wi-Fi control, offline USB operation, and a dedicated English web interface**.

> **Status:** Experimental derivative of [Robert (Rob) Longbottom's MultiBand6-ESP32-AtomicBeacon](https://github.com/thomaslr/MultiBand6-ESP32-AtomicBeacon). Complete source is available on **`main`**; `develop` is used for development and testing. CI builds are not a substitute for real-hardware verification.


## English edition downloads

From the [Releases page](https://github.com/Heavenly-King-523/AtomicBeacon-Hybrid/releases), download matching files from one build:

- `stability-factory-en.bin`: full factory-flash firmware.
- `stability-ota-en.bin`: firmware for the supported OTA update path.
- `USB-Control-en.html`: independent English USB controller.
- `SHA256SUMS-en.txt`: checksum manifest for both BIN files.

**Important:** The cloud-built editions are pre-releases, not independently hardware-validated binaries. Preserve a backup of your known-working firmware.

## Key capabilities

| Feature | Details |
| --- | --- |
| Target MCU | ESP32-C3 SuperMini |
| Time-signal formats | BPC 68.5 kHz, JJY40, JJY60, WWVB, MSF, DCF77 |
| USB control | Native USB Serial/JTAG and Web Serial; no connection to an external Wi-Fi network required |
| Wi-Fi | Standard Wi-Fi control page, Setup AP, and NTP synchronization |
| Interface language | **English only**; Wi-Fi dashboard, Setup AP and independent USB controller |
| Controls | Station selection, timing, scheduling, start/stop, clock sync, device logs |
| WWVB | Default high-precision 1-bit PWM; optional experimental 8-bit reduced-carrier mode |
| Firmware update | OTA option and experimental browser-side factory BIN flasher; **factory flasher not hardware-verified** |
| Cloud builds | GitHub Actions produces factory BIN, OTA BIN, SHA256 checksums and development pre-releases |

## Using the independent English edition

This edition uses a fixed English interface; there is no language switch. Flash `stability-factory-en.bin` to get the English Wi-Fi dashboard and Setup AP screens. Open `USB-Control-en.html` from the matching release for English USB browser control.

Only interface presentation differs. Time-signal protocols, frequencies, USB command format and firmware control logic are shared across both editions. Raw protocol identifiers and technical device logs remain unchanged.

## Custom hardware and bill of materials

This is the project owner's actual breadboard prototype, distinct from the upstream LC resonant design.

| Component | Specification | Quantity |
| --- | --- | --- |
| Development board | ESP32-C3 SuperMini | 1 |
| Breadboard | Solderless | 1 |
| Series resistor | 220 Ω (power rating not recorded) | 1 |
| Air-core transmitting coil | 0.3 mm enamelled wire, approx. 40 mm diameter, 20 turns | 1 |
| USB-C cable | Power and USB control | 1 |
| Test watch | Casio GW-BX5600-1A1 | 1 |

![Custom transmitter circuit](hardware-circuit.svg)

The inferred wiring is GPIO 1 → 220 Ω → air-core coil → GND, based on the photo and firmware `PIN_ANTENNA = 1`. Pin labels are not fully legible in the photo; verify physical connections. Inductance has not been measured, and this diagram does not establish GPIO electrical safety or measured RF performance.

## Custom bench hardware and materials

This is the project owner's breadboard setup, distinct from the upstream PCB and LC resonant antenna design.

| Item | Specification | Qty |
| --- | --- | --- |
| MCU board | ESP32-C3 SuperMini | 1 |
| Breadboard | Solderless | 1 |
| Series resistor R1 | 220 Ω (power rating unconfirmed) | 1 |
| Air-core coil L1 | Approx. 40 mm diameter, 20 turns, 0.3 mm enamelled wire | 1 |
| USB-C cable | Power and USB control | 1 |
| Receiving watch | Casio GW-BX5600-1A1 | 1 |

![Custom bench wiring](hardware-wiring.svg)

Firmware defines GPIO 1 as the RF output. The illustrated GPIO 1 → 220 Ω → air-core coil → GND series circuit is inferred from the photograph and firmware; physical pin placement remains to be confirmed. Coil inductance, peak current and switching transients have not been measured. Direct GPIO drive is not electrically qualified; verify current limits and inductive-load protection before reproducing. Intended for low-power near-field experiments only.

## Verified watch synchronization

With a breadboard ESP32-C3 SuperMini, series resistor, hand-wound air-core coil and **Casio GW-BX5600-1A1**, the project owner reported at least one successful synchronization for:

| Watch Home City | Format / Mode | Result |
| --- | --- | --- |
| LON | MSF 60 kHz, DCF77 77.5 kHz | Passed |
| DEN | WWVB 60 kHz, precision 1-bit PWM | Passed |
| DEN | WWVB 60 kHz, experimental 8-bit reduced carrier | Passed |
| BJS | BPC 68.5 kHz | Passed |
| SEL | JJY 40 kHz, JJY 60 kHz | Passed |
| **TPE (Taipei)** | **JJY 40 kHz** | **Passed** |

All results are individual functional observations, **not** a statistical reliability guarantee or RF instrumentation measurement. USB-only control means the board did not join an external Wi-Fi network; its local Setup AP could still be active. See [hardware validation records](https://github.com/Heavenly-King-523/AtomicBeacon-Hybrid/blob/develop/docs/VALIDATION.md).

## Downloading firmware

- [Development pre-releases](https://github.com/Heavenly-King-523/AtomicBeacon-Hybrid/releases): automatic, **not** physical-device certified.
- [GitHub Actions](https://github.com/Heavenly-King-523/AtomicBeacon-Hybrid/actions): build logs and 30-day build artifacts.
- [Automatic build / release documentation](https://github.com/Heavenly-King-523/AtomicBeacon-Hybrid/blob/develop/docs/AUTO_RELEASE.md).
- Factory BIN images are for a full flash; OTA BINs are for the appropriate OTA update path. **Do not flash an OTA image at address 0x0.**
- Preserve a backup of your known-working ESP32-C3 firmware before replacing it.

## Development

- [`develop` source branch](https://github.com/Heavenly-King-523/AtomicBeacon-Hybrid/tree/develop)
- [`firmware-rust/`](firmware-rust): Rust core, protocol encoding, ESP-IDF firmware, USB support.
- [`data/`](data): embedded Wi-Fi control, Setup AP UI, PWA assets.
- [`USB-Control.html`](USB-Control.html): standalone Web Serial configuration and diagnostics.
- [`pcb/`](pcb), [`enclosure/`](enclosure): original-derived hardware and enclosure materials.
- [`docs/`](docs): test logs, multilingual guides, and installation notes.

The language edition changes **only display text**, not the underlying protocol identifiers or API payloads.

## Original author, license, and contributions

This is an independent experimental derivative of **Robert (Rob) Longbottom's original project**. Credit for the original firmware, web UI, time-signal implementations and hardware remains with the upstream contributors. The Hybrid development and ESP32-C3 bench verification are separately documented.

See [ATTRIBUTION.md](https://github.com/Heavenly-King-523/AtomicBeacon-Hybrid/blob/develop/ATTRIBUTION.md), [upstream README](https://github.com/Heavenly-King-523/AtomicBeacon-Hybrid/blob/develop/UPSTREAM_README.md), `LICENSE`, and `LICENSES/`. Retain GPL-3.0 software and CERN-OHL-S-v2 hardware licensing and copyright notices according to their scope. Contributions and bug reports are welcome through Issues and Pull Requests.

## Known limitations

Browser-based factory BIN flashing has not been verified on a physical board. Cloud-built images require device tests, and RF frequencies/field strengths have not been measured with laboratory instruments. Exercise caution around regional long-wave radio regulations and avoid high-power or long-range transmissions.
