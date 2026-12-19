<h1 align="center">AtomicBeacon-Hybrid</h1>
<p align="center">ESP32-C3 · Multiband 6 · USB & Wi-Fi</p>

<p align="center">
  <a href="https://github.com/Heavenly-King-523/AtomicBeacon-Hybrid/actions"><img alt="Build status" src="https://github.com/Heavenly-King-523/AtomicBeacon-Hybrid/actions/workflows/build.yml/badge.svg?branch=develop"></a>
  <a href="https://github.com/Heavenly-King-523/AtomicBeacon-Hybrid/releases"><img alt="Releases" src="https://img.shields.io/github/v/release/Heavenly-King-523/AtomicBeacon-Hybrid?include_prereleases"></a>
</p>

## 選擇語言 / Select your language

| 繁體中文 | English |
| :--- | :--- |
| [繁體中文版使用說明](locales/zh-TW/README.md) | [English edition guide](locales/en/README.md) |
| 繁體中文韌體與 USB 控制頁 | English firmware and USB controller |
| [韌體下載](https://github.com/Heavenly-King-523/AtomicBeacon-Hybrid/releases) | [Firmware downloads](https://github.com/Heavenly-King-523/AtomicBeacon-Hybrid/releases) |

## 專案導覽 / Project navigation

| Directory | 內容 / Contents |
| :--- | :--- |
| [firmware-rust/](firmware-rust) | 韌體與授時協定 / Firmware and protocols |
| [data/](data) | Web 控制介面 / Web interface |
| [locales/](locales) | 獨立語言版本 / Language editions |
| [docs/](docs) | 文件 / Documentation |
| [pcb/](pcb) | 電路板、製造檔案 / PCB designs & manufacturing |
| [pcb/diagrams/](pcb/diagrams) | **全部接線圖與 SVG** / All wiring & assembly diagrams |
| [enclosure/](enclosure) | 外殼 / Enclosure designs |
| [tools/](tools) · [scripts/](scripts) | 開發與發布工具 / Development & release tools |

[完整原始碼 / Complete source (main)](https://github.com/Heavenly-King-523/AtomicBeacon-Hybrid/tree/main) · [開發分支 / Development branch](https://github.com/Heavenly-King-523/AtomicBeacon-Hybrid/tree/develop) · [CHANGELOG](CHANGELOG.md) · [Actions](https://github.com/Heavenly-King-523/AtomicBeacon-Hybrid/actions)

> 自動編譯產物為待實機驗證的預發布版本。/ Generated images are development pre-releases pending hardware validation. Both language variants share the same protocol implementation.

## 快速入口 / Quick links

- [所有接線圖 / Wiring & assembly diagrams](pcb/diagrams/README.md)
- [極簡接法 / Minimal GPIO-direct design](pcb/minimal/README.md)
- [原作者 Option A、Option B / Upstream breadboard designs](pcb/breadboard/README.md)
- [快速入門 / Quick start](docs/guides/QUICKSTART.md) · [手錶相容性 / Watch compatibility](docs/guides/CASIO_GUIDE.md)
- [實測紀錄 / Validation records](docs/testing/VALIDATION.md) · [自動編譯 / Automated builds](docs/development/AUTO_RELEASE.md)

## Attribution / 原始專案

Unofficial derivative of [MultiBand6-ESP32-AtomicBeacon](https://github.com/thomaslr/MultiBand6-ESP32-AtomicBeacon) by Robert (Rob) Longbottom. Original copyright and applicable GPL-3.0 software and CERN-OHL-S-v2 hardware licenses remain in effect. See [attribution](ATTRIBUTION.md) and [licenses](LICENSES).
