# ESP32 Multiband 6 Time Signal Transmitter 快速入門 / Quick Start

| 繁體中文 | English |
| :--- | :--- |
| [繁體中文版完整使用說明](../../locales/zh-TW/README.md) | [English edition guide](../../locales/en/README.md) |
| [繁體中文韌體及 USB 控制頁](https://github.com/Heavenly-King-523/ESP32-Multiband6-Time-Signal-Transmitter/releases) | [English firmware and USB controller](https://github.com/Heavenly-King-523/ESP32-Multiband6-Time-Signal-Transmitter/releases) |

## 繁體中文

### 1. 準備硬體

- ESP32-C3 SuperMini、USB-C 資料線及支援 Web Serial 的電腦瀏覽器（例如 Chrome 或 Edge）。
- 極簡接法：請依照 [麵包板接線指南](../../pcb/minimal/BREADBOARD.md)，使用 GPIO 1 → **220 Ω 串聯電阻** → 3.5 mH 工字電感或自製線圈 → GND。不要省略電阻，並確認開發板腳位。GPIO 2 是開機設定腳位，不可用來接天線。
- 原作者的 Option A、Option B 與各 PCB 的接線圖請見 [接線圖總覽](../../pcb/diagrams/README.md)。極簡直驅電路的電流與感性負載瞬態尚未實測，重製前須確認電氣安全性。

### 2. 下載與燒錄

在本專案的 [Hybrid Releases](https://github.com/Heavenly-King-523/ESP32-Multiband6-Time-Signal-Transmitter/releases) 選擇同一發布版本中的：

- `stability-factory-zh-TW.bin`：首次完整燒錄。
- `USB-Control-zh-TW.html`：繁體中文 USB 控制頁。
- `SHA256SUMS-zh-TW.txt`：驗證 BIN 完整性。

若某個版本未附語言專用檔案，請選擇另一個具備完整配套檔案的發布版本，不要混用不同版本或語言。先備份已知可正常運作的韌體。

開啟下載的 USB 控制頁，使用其中的實驗性 Factory BIN 燒錄功能，或使用 [Espressif Web Flasher](https://espressif.github.io/esptool-js/)，將 Factory BIN 完整燒錄至 `0x0`。如需手動進入下載模式，按住 BOOT、按下再放開 RST，最後放開 BOOT。燒錄完成後重新啟動。**不可將 OTA BIN 燒到 `0x0`。**

> [!IMPORTANT]
> 自動編譯產物屬預發布測試版；整合式瀏覽器燒錄尚未實機驗證，雲端編譯成功不等於實體授時成功。

### 3. 控制與對時

- **USB：** 開啟同版本的 USB 控制頁，連接序列埠，使用主機時間同步裝置。無須加入外部 Wi-Fi；裝置自己的設定熱點仍可能開啟。
- **Wi-Fi（選用）：** 透過設定熱點設定 2.4 GHz Wi-Fi，使用網頁控制及 NTP 對時。
- 選擇手錶支援的授時電台與相符城市，開始發射後依手錶說明書啟動手動收訊。極簡接法請讓天線絕緣本體盡量貼近錶殼，避免裸露引腳接觸金屬。

參閱 [手錶相容性指南](CASIO_GUIDE.md) 與 [實測紀錄](../testing/VALIDATION.md)。成功紀錄並不保證所有韌體版本、硬體配置、手錶或距離都能成功。

---

## English

### 1. Prepare the hardware

- ESP32-C3 SuperMini, USB-C data cable, and a computer browser with Web Serial support (e.g. Chrome or Edge).
- For the minimal setup, follow the [breadboard guide](../../pcb/minimal/BREADBOARD.md): GPIO 1 → **220 Ω series resistor** → 3.5 mH drum inductor or hand-wound coil → GND. Do not omit the resistor; verify the board pin labels. GPIO 2 is a boot strapping pin, not the antenna output.
- For upstream Option A, Option B, and PCB wiring, see the [diagram index](../../pcb/diagrams/README.md). GPIO current and inductive switching transients have not been measured for the minimal direct-drive setup; verify electrical safety before reproducing it.

### 2. Download and flash

From this project's [Hybrid Releases](https://github.com/Heavenly-King-523/ESP32-Multiband6-Time-Signal-Transmitter/releases), select matching assets from the same release:

- `stability-factory-en.bin`: full factory flash.
- `USB-Control-en.html`: English USB controller.
- `SHA256SUMS-en.txt`: BIN integrity checks.

If a release does not contain the locale-specific assets, choose another release that contains the complete matching set. Do not mix releases or language editions. Back up known-working firmware first.

Open the downloaded USB controller and use its experimental factory flasher, or use the [Espressif Web Flasher](https://espressif.github.io/esptool-js/) to flash the factory BIN at `0x0`. If manual download mode is needed, hold BOOT, press and release RST, then release BOOT. Reboot after flashing. **Never flash an OTA BIN at `0x0`.**

> [!IMPORTANT]
> Automated images are development pre-releases. The integrated browser flasher has not been hardware-verified; a successful CI build does not establish physical watch synchronization.

### 3. Control and synchronize

- **USB:** Open the matching USB controller, connect to the serial port, and synchronize the device clock to host time. No external Wi-Fi network is required; the device's Setup AP may still be active.
- **Optional Wi-Fi:** Configure a 2.4 GHz network through the Setup AP for web control and NTP synchronization.
- Select a supported station and matching watch Home City, start broadcasting, and trigger manual reception according to the watch manual. For the minimal setup, place the insulated antenna body as close to the watch case as possible; keep exposed leads away from metal.

See the [watch compatibility guide](CASIO_GUIDE.md) and [validation records](../testing/VALIDATION.md). Individual successful tests do not guarantee every firmware version, hardware configuration, watch, or range.

---

[專案首頁 / Project home](../../README.md) · [編譯與發布 / Build and release](../development/AUTO_RELEASE.md)

AtomicBeacon-Hybrid is an unofficial experimental derivative of [Robert (Rob) Longbottom's MultiBand6-ESP32-AtomicBeacon](https://github.com/thomaslr/MultiBand6-ESP32-AtomicBeacon). See [attribution](../../ATTRIBUTION.md) and the [archived upstream README](../archive/UPSTREAM_README.md) for original project information and credit.
