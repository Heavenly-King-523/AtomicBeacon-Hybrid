# AtomicBeacon-Hybrid｜ESP32-C3 六局電波授時發射器

> **獨立繁體中文版：** GitHub Actions 會從同一份已審查的授時核心編譯繁體中文專用韌體，內建繁體中文 Wi-Fi 與初始設定頁面；另提供繁體中文 USB 控制頁。程式日誌、協定識別碼與技術參數保留必要的原文。請下載檔名包含 **`zh-TW`** 的檔案，不要與英文版混用。

這是一個以 **ESP32-C3 SuperMini** 為核心的 Multiband 6 電波授時實驗專案，整合 **USB 有線控制、Wi-Fi 控制、無須加入外部 Wi-Fi 的離線操作，以及繁體中文／English 雙語介面**。

> **專案狀態：** 本專案是 [Robert（Rob）Longbottom 原作 MultiBand6-ESP32-AtomicBeacon](https://github.com/thomaslr/MultiBand6-ESP32-AtomicBeacon) 的實驗性衍生版本。完整原始碼目前存放於 **`develop`**，`main` 保留供後續審核後的穩定版本。雲端編譯成功不等於實機驗證通過。


## 繁體中文版下載檔案

在 [韌體發布頁](https://github.com/Heavenly-King-523/AtomicBeacon-Hybrid/releases) 選擇同一次版本的下列檔案：

- `stability-factory-zh-TW.bin`：首次完整燒錄用韌體。
- `stability-ota-zh-TW.bin`：符合更新條件時的 OTA 韌體。
- `USB-Control-zh-TW.html`：繁體中文 USB 控制頁。
- `SHA256SUMS-zh-TW.txt`：兩個 BIN 的完整性校驗碼。

**注意：** 這些是雲端自動產生的測試版本，不等於已經完成硬體燒錄或六局授時重新驗證。已經正常工作的韌體請先備份。

## 主要功能

| 功能 | 說明 |
| --- | --- |
| 主控晶片 | ESP32-C3 SuperMini |
| 六局訊號 | BPC 68.5 kHz、JJY40、JJY60、WWVB、MSF、DCF77 |
| USB 控制 | 使用晶片原生 USB Serial/JTAG 與瀏覽器 Web Serial；不需要加入外部 Wi-Fi |
| Wi-Fi 控制 | 一般 Wi-Fi 網頁、初始設定熱點（Setup AP）、NTP 同步 |
| **雙語介面** | **🌐 繁體中文／English**；依瀏覽器語言預設、可手動切換並記憶選擇 |
| 授時操作 | 選擇授時台、時間同步、每日排程、開始／停止、診斷日誌 |
| WWVB | 預設高精度 1-bit PWM；可啟用實驗性的 8-bit 弱載波模式 |
| 韌體更新 | OTA 更新及實驗性的瀏覽器 Factory BIN 燒錄（**後者尚未實機驗證**） |
| 雲端編譯 | GitHub Actions 產生 Factory、OTA BIN 與 SHA256，成功後發布測試版 |

## 語言切換方式

在 **Wi-Fi 控制頁**、**Setup AP 初始設定頁**，以及獨立的 **`USB-Control.html`**，找到 **🌐 Language / 語言** 選單，即可切換「繁體中文」與「English」，**不用重新連接 ESP32**。瀏覽器允許儲存時，會保留你的語言選擇；這個設定只存於瀏覽器，不會傳送到裝置或改動 Wi-Fi 設定。

主要選單、按鈕、說明與警示會翻譯；授時台代碼、頻率及原始除錯日誌維持原樣。第一版雙語化仍可能有部分動態訊息未翻譯。

**提醒：** Wi-Fi 網頁是編譯進 ESP32 的韌體資源，因此要在實體裝置看見新語言選單，必須燒錄從新版原始碼編譯的韌體；`USB-Control.html` 則可直接從 `develop` 下載測試。

## 實際授時測試

使用 **ESP32-C3 SuperMini、麵包板、串聯電阻、自繞空心線圈及 Casio GW-BX5600-1A1**，已實際記錄至少一次成功對時：

| 手錶城市設定 | 協定與模式 | 結果 |
| --- | --- | --- |
| LON（倫敦） | MSF 60 kHz、DCF77 77.5 kHz | 成功 |
| DEN（丹佛） | WWVB 60 kHz／高精度 1-bit PWM | 成功 |
| DEN（丹佛） | WWVB 60 kHz／實驗性 8-bit 弱載波 | 成功 |
| BJS（北京） | BPC 68.5 kHz | 成功 |
| SEL（首爾） | JJY40、JJY60 | 成功 |
| **TPE（台北）** | **JJY40 40 kHz** | **成功** |

這些是實機功能成功紀錄，**不代表已達成特定長期成功率，也不是儀器量測的電波強度證明**。USB 離線控制指的是 ESP32 未加入外部 Wi-Fi 網路；裝置本身仍可能開啟設定用 AP。參閱 [完整測試紀錄](https://github.com/Heavenly-King-523/AtomicBeacon-Hybrid/blob/develop/docs/VALIDATION.md)。

## 下載與使用

- [Releases 測試版下載](https://github.com/Heavenly-King-523/AtomicBeacon-Hybrid/releases)：自動發布，但未經每版實機驗證。
- [GitHub Actions 編譯紀錄](https://github.com/Heavenly-King-523/AtomicBeacon-Hybrid/actions)：可查看成功與失敗、下載暫存產物。
- [自動編譯與發布說明](https://github.com/Heavenly-King-523/AtomicBeacon-Hybrid/blob/develop/docs/AUTO_RELEASE.md)。
- Factory BIN 用於首次完整燒錄；OTA BIN 僅適用對應的 OTA 更新流程。**請勿將 OTA BIN 燒錄到 0x0。**
- 更換韌體前，請保留已知可以成功對時的備份。

## 專案結構

- [`develop` 開發分支](https://github.com/Heavenly-King-523/AtomicBeacon-Hybrid/tree/develop)
- [`firmware-rust/`](firmware-rust)：Rust 協定編碼、ESP-IDF 韌體、USB 控制。
- [`data/`](data)：內嵌 Wi-Fi 控制頁、Setup AP、PWA 資源。
- [`USB-Control.html`](https://github.com/Heavenly-King-523/AtomicBeacon-Hybrid/blob/develop/USB-Control.html)：獨立的 Web Serial USB 有線控制頁。
- [`pcb/`](pcb)、[`enclosure/`](enclosure)：電路板及外殼設計。
- [`docs/`](docs)：使用文件、授時實驗紀錄與專案開發文件。

語言切換只影響畫面顯示文字，不會更改授時協定代碼、API 欄位或電波輸出設定。

## 原作者及授權

本專案並非原作的官方更新。**Robert（Rob）Longbottom** 與原始貢獻者保有其韌體、網頁、授時協定及硬體設計的原創貢獻；Hybrid 改良與實驗測試另行記錄。請參閱 [ATTRIBUTION.md](https://github.com/Heavenly-King-523/AtomicBeacon-Hybrid/blob/develop/ATTRIBUTION.md)、[原始 README](https://github.com/Heavenly-King-523/AtomicBeacon-Hybrid/blob/develop/UPSTREAM_README.md)、`LICENSE` 與 `LICENSES/`，依適用範圍保留 **GPL-3.0 軟體授權**及 **CERN-OHL-S-v2 硬體授權**。

## 已知限制

瀏覽器直接燒錄 Factory BIN 尚未完成實體 ESP32-C3 測試。雲端編譯版本仍應逐版驗證，電波頻率與磁場強度亦未使用專業儀器量測。使用低頻發射功能時應留意所在地法規，避免不必要的大功率或長距離發射。
