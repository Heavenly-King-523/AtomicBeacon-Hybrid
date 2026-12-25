<h1 align="center">ESP32 Multiband 6 Time Signal Transmitter</h1>
<p align="center">ESP32-C3 六局電波授時發射器 · Radio-controlled watch and clock synchronization · USB & Wi-Fi</p>
<p align="center">JJY40 · JJY60 · BPC · WWVB · DCF77 · MSF</p>
<p align="center">Formerly AtomicBeacon-Hybrid / 原專案名稱</p>

<p align="center">
  <a href="https://github.com/Heavenly-King-523/ESP32-Multiband6-Time-Signal-Transmitter/actions"><img alt="Build status" src="https://github.com/Heavenly-King-523/ESP32-Multiband6-Time-Signal-Transmitter/actions/workflows/build.yml/badge.svg?branch=main"></a>
  <a href="https://github.com/Heavenly-King-523/ESP32-Multiband6-Time-Signal-Transmitter/releases"><img alt="Releases" src="https://img.shields.io/github/v/tag/Heavenly-King-523/ESP32-Multiband6-Time-Signal-Transmitter?sort=date&amp;filter=v%2A&amp;label=release"></a>
</p>

## 擴充授時協定 / Extended time codes

BSF (Taiwan draft), HBG (historical), JG2AS (format A), OMA, RBU, RTZ and ALS162 (basic PM) are experimental; hardware validation pending. 七種新增協定尚未實機驗證；詳見 [協定規格與限制 / Profiles and limitations](docs/EXTENDED_PROTOCOLS.md)。

## 選擇語言 / Select your language

| 繁體中文 | English |
| :--- | :--- |
| [繁體中文版使用說明](locales/zh-TW/README.md) | [English edition guide](locales/en/README.md) |
| 繁體中文韌體與 USB 控制頁 | English firmware and USB controller |
| [韌體下載](https://github.com/Heavenly-King-523/ESP32-Multiband6-Time-Signal-Transmitter/releases) | [Firmware downloads](https://github.com/Heavenly-King-523/ESP32-Multiband6-Time-Signal-Transmitter/releases) |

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

[完整原始碼 / Complete source (main)](https://github.com/Heavenly-King-523/ESP32-Multiband6-Time-Signal-Transmitter/tree/main) · [開發分支 / Development branch](https://github.com/Heavenly-King-523/ESP32-Multiband6-Time-Signal-Transmitter/tree/develop) · [CHANGELOG](CHANGELOG.md) · [Actions](https://github.com/Heavenly-King-523/ESP32-Multiband6-Time-Signal-Transmitter/actions)

> 自動編譯產物為待實機驗證的預發布版本。/ Generated images are development pre-releases pending hardware validation. Both language variants share the same protocol implementation.

## 上游整合 / Upstream integration

Hybrid 0.1.27-stability.9-hybrid integrates upstream v0.1.27: up to six daily schedules, native time or fixed GMT/UTC offset (15-minute steps), protocol DST handling, overlap detection and legacy config migration. Manual Carousel and WWVB 8-bit remain available over both USB and Wi-Fi.

整合原作者 v0.1.27：最多六組獨立排程、原生時間或每 15 分鐘一格的自訂 GMT、授時協定夏令時間處理、重疊提醒及舊設定遷移。保留 USB 離線控制、WWVB 8-bit 弱載波、手動循環發射。每日排程以原生標準時差或自訂固定時差計算；原生模式訊號仍遵循電波站的夏令時間規則。自訂時間可能改變手錶的世界時間；重疊的排程當天跳過。PCB、接線和硬體維持原設計。

## 快速入口 / Quick links

- [所有接線圖 / Wiring & assembly diagrams](pcb/diagrams/README.md)
- [極簡接法 / Minimal GPIO-direct design](pcb/minimal/README.md)
- [原作者 Option A、Option B / Upstream breadboard designs](pcb/breadboard/README.md)
- [快速入門 / Quick start](docs/guides/QUICKSTART.md) · [手錶相容性 / Watch compatibility](docs/guides/CASIO_GUIDE.md)
- [實測紀錄 / Validation records](docs/testing/VALIDATION.md) · [自動編譯 / Automated builds](docs/development/AUTO_RELEASE.md)

## Attribution / 原始專案

Unofficial derivative of [MultiBand6-ESP32-AtomicBeacon](https://github.com/thomaslr/MultiBand6-ESP32-AtomicBeacon) by Robert (Rob) Longbottom. Original copyright and applicable GPL-3.0 software and CERN-OHL-S-v2 hardware licenses remain in effect. See [attribution](ATTRIBUTION.md) and [licenses](LICENSES).

