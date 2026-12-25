# Two separate firmware editions / 繁體中文與英文獨立版本

Every relevant push to `develop` builds **two independent firmware images** from the same ESP32-C3 protocol core and source revision.

| Download | Traditional Chinese / 繁體中文 | English |
| --- | --- | --- |
| Full flash / 完整燒錄 | `stability-factory-zh-TW.bin` | `stability-factory-en.bin` |
| OTA update | `stability-ota-zh-TW.bin` | `stability-ota-en.bin` |
| USB browser controller | `USB-Control-zh-TW.html` | `USB-Control-en.html` |
| SHA256 checks | `SHA256SUMS-zh-TW.txt` | `SHA256SUMS-en.txt` |

Both language-specific binaries use the same encoding, RF modulation, API and USB command formats. The embedded Wi-Fi and Setup AP interfaces are generated with a **fixed language** at build time, without a language selector. The USB HTML files are generated in corresponding independent editions.

**技術限制：** 協定名稱、載波頻率、診斷用原始日誌與部分尚未建立翻譯對照的動態訊息可能維持技術原文。這並非兩種不同的授時協定實作，而是同一份程式碼分別編譯的介面版本。產出的 BIN 仍須實機測試，不能僅憑 GitHub Actions 成功就視為已驗證。


---

# Automatic cloud builds and GitHub Releases

## Normal `develop` push → automatic downloadable development release

When you push updated firmware sources, build settings, or this workflow to **develop**, GitHub Actions runs:

1. Core Rust tests and **two ESP32-C3 builds** (one per locale).
2. Conversion to locale-suffixed factory and OTA BINs.
3. SHA256 checksum creation and verification for **each** locale.
4. Upload to temporary **Actions Artifacts** (30-day retention).
5. **Automatic GitHub Pre-release**, tagged `dev-<12-character-commit-SHA>`, containing both language-specific sets of BIN files, USB HTML files, and SHA256 manifests.

**There is no need to manually create a tag for regular development builds.** Every qualifying successful push to `develop` creates its own reproducible pre-release.

Check your downloads on the [Releases page](https://github.com/Heavenly-King-523/ESP32-Multiband6-Time-Signal-Transmitter/releases) (the Releases page may show a **Pre-releases** category). The compile and publish jobs are separately visible in [Actions](https://github.com/Heavenly-King-523/ESP32-Multiband6-Time-Signal-Transmitter/actions).

An unchanged `develop` branch does not trigger new builds: a relevant new commit is needed. If the build fails, no new Release is published.

## Named version releases

For a deliberately named version, you can still create and push a unique `v...` tag. The workflow will rebuild that commit and attach the BIN files to a versioned Pre-release:

```powershell
cd E:\AtomicBeacon-Windows-Builder\AtomicBeacon-Hybrid-repo
git fetch origin
git switch develop
git pull --ff-only origin develop
git tag -a v0.1.26-stability.8-hybrid.1 -m "Hybrid test build"
git push origin v0.1.26-stability.8-hybrid.1
```

Avoid reusing an existing tag. Do not manually create the GitHub Release before this automated workflow, because it would conflict with the release job.

## Security and safety

- Build jobs use read-only repository permissions; only the publish job requests `contents: write`.
- Keep upstream GPL software and CERN-OHL-S hardware license notices intact.
- All automated releases are labeled **Pre-release**. Cloud compilation is not proof of RF output, USB compatibility or physical-device flashing success.
- Preserve the firmware BIN that actually synchronized the watch until a new build has been fully verified.
