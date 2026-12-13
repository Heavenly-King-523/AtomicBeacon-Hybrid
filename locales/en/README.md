# AtomicBeacon-Hybrid

> **Independent English edition:** GitHub Actions builds English firmware from the same reviewed radio-protocol core. The firmware has a fixed-language Wi-Fi dashboard and Setup AP, and ships with an English USB web controller. Protocol IDs and diagnostic log identifiers remain technical strings. Download files ending in **`-en`**, and do not mix them with Traditional Chinese assets.

ESP32-C3 Multiband 6 time-signal transmitter with **USB control, Wi-Fi control, offline USB operation, and a bilingual (English / Traditional Chinese) web interface**.

> **Status:** Experimental derivative of [Robert (Rob) Longbottom's MultiBand6-ESP32-AtomicBeacon](https://github.com/thomaslr/MultiBand6-ESP32-AtomicBeacon). Firmware source is on **`develop`**, while `main` is reserved for reviewed releases. CI builds are not a substitute for real-hardware verification.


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
| Interface language | **🌐 繁體中文 / English**; browser language detection, manual switch, and saved preference |
| Controls | Station selection, timing, scheduling, start/stop, clock sync, device logs |
| WWVB | Default high-precision 1-bit PWM; optional experimental 8-bit reduced-carrier mode |
| Firmware update | OTA option and experimental browser-side factory BIN flasher; **factory flasher not hardware-verified** |
| Cloud builds | GitHub Actions produces factory BIN, OTA BIN, SHA256 checksums and development pre-releases |

## Language switching / 語言切換

On the **Wi-Fi control page**, **Setup AP page**, or standalone **`USB-Control.html`**, use the **🌐 Language / 語言** selector to switch between **繁體中文** and **English** without reconnecting or resetting the device. The choice is stored locally in that browser (when browser storage is permitted); it is not sent to the transmitter or written to Wi-Fi configuration.

The interface translates common labels, buttons, warnings, and setup instructions. Technical station names, carrier frequencies, and raw diagnostic logs are intentionally preserved. Some dynamic messages may remain in their original language during this initial localization pass.

**Important:** The Wi-Fi interface is part of the compiled ESP32 firmware. The updated language selector appears on a physical device **only after flashing a firmware built from this updated source**. Opening the standalone `USB-Control.html` from the `develop` branch allows previewing that page immediately.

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

The language selection changes **only display text**, not the underlying protocol identifiers or API payloads.

## Original author, license, and contributions

This is an independent experimental derivative of **Robert (Rob) Longbottom's original project**. Credit for the original firmware, web UI, time-signal implementations and hardware remains with the upstream contributors. The Hybrid development and ESP32-C3 bench verification are separately documented.

See [ATTRIBUTION.md](https://github.com/Heavenly-King-523/AtomicBeacon-Hybrid/blob/develop/ATTRIBUTION.md), [upstream README](https://github.com/Heavenly-King-523/AtomicBeacon-Hybrid/blob/develop/UPSTREAM_README.md), `LICENSE`, and `LICENSES/`. Retain GPL-3.0 software and CERN-OHL-S-v2 hardware licensing and copyright notices according to their scope. Contributions and bug reports are welcome through Issues and Pull Requests.

## Known limitations

Browser-based factory BIN flashing has not been verified on a physical board. Cloud-built images require device tests, and RF frequencies/field strengths have not been measured with laboratory instruments. Exercise caution around regional long-wave radio regulations and avoid high-power or long-range transmissions.
