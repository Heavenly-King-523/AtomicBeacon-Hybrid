# AtomicBeacon-Hybrid｜ESP32-C3 Multiband 6 電波授時發射器

**[繁體中文完整介紹](README.zh-TW.md) | English**

ESP32-C3 Multiband 6 time-signal transmitter with USB and Wi-Fi control.  
基於 ESP32-C3 SuperMini 的六局電波授時發射器，支援 **USB 有線控制、Wi-Fi 網頁控制與不連接外部 Wi-Fi 的獨立 USB 操作**。

> **Repository status / 專案狀態：** The tested v0.1.26-stability.8-hybrid source and recent work are on **[develop](https://github.com/Heavenly-King-523/AtomicBeacon-Hybrid/tree/develop)**. The default `main` branch currently provides the project introduction and reviewed baseline, **not the complete firmware source**.  
> 已匯入的完整韌體原始碼放在 **develop 分支**；目前首頁預設的 main 分支並未包含完整原始碼。

## 中文簡介

本專案延伸自 **[Robert（Rob）Longbottom 的 MultiBand6-ESP32-AtomicBeacon](https://github.com/thomaslr/MultiBand6-ESP32-AtomicBeacon)**。主要研究在 ESP32-C3 上產生 BPC、JJY40、JJY60、WWVB、MSF 與 DCF77 授時訊號，並整合 USB 和 Wi-Fi 控制，解決台灣地區電波錶不易接收到遠距授時訊號的問題。

**主要特色：** 瀏覽器 USB Web Serial 控制、電腦時間同步、Wi-Fi / Setup AP 管理、診斷紀錄、每日排程、WWVB 實驗性弱載波模式，以及中英文操作介面。

實機測試使用 **Casio GW-BX5600-1A1**、ESP32-C3 SuperMini、電阻與手繞空心線圈，已分別觀察到六局協定成功對時，包含 **Home City 設為 TPE（台北）時的 JJY40 成功對時**。個別成功案例不代表已測得長期成功率。

**[閱讀繁體中文完整說明 →](README.zh-TW.md)**

## English introduction

AtomicBeacon-Hybrid is an experimental derivative of **[MultiBand6-ESP32-AtomicBeacon](https://github.com/thomaslr/MultiBand6-ESP32-AtomicBeacon)** by **Robert (Rob) Longbottom**. It combines ESP32-C3 long-wave time-signal generation with native USB Serial/JTAG (Web Serial) control, optional Wi-Fi administration, diagnostic logs, scheduling, and experimental WWVB reduced-carrier modulation.

Supported protocols: **BPC 68.5 kHz, JJY 40/60 kHz, WWVB 60 kHz, MSF 60 kHz, and DCF77 77.5 kHz.**

A breadboard ESP32-C3 SuperMini, series resistor, and hand-wound air-core coil have been used with a **Casio GW-BX5600-1A1**. The project owner reports individual successful watch-synchronization tests for all six protocols, including **JJY40 with the watch Home City set to Taipei (TPE)**.

This is **experimental firmware**. Browser-based factory flashing and each new cloud-generated image have **not** been independently validated on physical hardware. Preserve your known-working backup.

## Links / 重要連結

- **[Complete source / 完整原始碼（develop）](https://github.com/Heavenly-King-523/AtomicBeacon-Hybrid/tree/develop)**
- **[繁體中文詳細文件 / Traditional Chinese guide](README.zh-TW.md)**
- **[Releases / 韌體測試版下載](https://github.com/Heavenly-King-523/AtomicBeacon-Hybrid/releases)**
- **[GitHub Actions / 雲端編譯](https://github.com/Heavenly-King-523/AtomicBeacon-Hybrid/actions)**
- **[Real-watch validation / 實機驗證紀錄](https://github.com/Heavenly-King-523/AtomicBeacon-Hybrid/blob/develop/docs/VALIDATION.md)**
- **[Upstream / 原作者專案](https://github.com/thomaslr/MultiBand6-ESP32-AtomicBeacon)**

## Attribution and licenses / 著作權及授權

This project is **not** an official upstream release. Original copyright and attribution remain with Rob Longbottom and other upstream contributors. Applicable software and hardware content is subject to the original **GPL-3.0** and **CERN-OHL-S-v2** licenses respectively. See the complete notices on the [develop branch](https://github.com/Heavenly-King-523/AtomicBeacon-Hybrid/tree/develop/LICENSES).

本專案是非官方實驗性衍生版本，保留原作者與貢獻者的著作權及原始授權資訊。自動編譯成功不等同於完成硬體實測或保證授時成功率。
