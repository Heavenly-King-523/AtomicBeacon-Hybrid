# Import the tested v8 firmware into GitHub

> Historical record / 歷史紀錄：This describes the original import preparation. The full source has since been imported. Do not rerun the historical import over the current organized tree.

## One-time import from the existing Windows source ZIP

The prepared helper is [tools/Import-v8.ps1](../../tools/Import-v8.ps1).

Requirements: **Git for Windows**, Windows PowerShell 5.1+, and GitHub permission to push to this repository.

The default ZIP location is:

`E:\AtomicBeacon-Windows-Builder\燒錄用\source.zip`

The script **checks that the archive reports v0.1.26-stability.8-hybrid**, verifies both GPL and CERN-OHL-S license texts are present, performs a basic secret scan, preserves the repository's README, .gitignore, and CI workflow, originally placed the upstream README in `UPSTREAM_README.md` (now archived here as [UPSTREAM_README.md](UPSTREAM_README.md)), and commits changes to **develop only**.

Run in PowerShell:

```powershell
$scriptUrl = 'https://raw.githubusercontent.com/Heavenly-King-523/ESP32-Multiband6-Time-Signal-Transmitter/develop/tools/Import-v8.ps1'
$scriptPath = Join-Path $env:TEMP 'Import-v8.ps1'
Invoke-WebRequest -Uri $scriptUrl -OutFile $scriptPath
powershell.exe -NoProfile -ExecutionPolicy Bypass -File $scriptPath
```

The script first clones or updates a working copy under:

`E:\AtomicBeacon-Windows-Builder\AtomicBeacon-Hybrid-repo`

Review the staged change summary and type **IMPORT** to commit. GitHub may prompt for login/authorization when pushing.

If the ZIP is stored elsewhere, supply `-SourceZip "E:\custom\source-hybrid-v8.zip"`.

**Do not place private Wi-Fi credentials or API tokens into a public GitHub repository.** The scan is only a precaution and does not replace manual review.

## After import

The GitHub workflow `.github/workflows/build.yml` runs core Rust tests and ESP32-C3 firmware builds on a push that touches `firmware-rust/**`. Check the [Actions tab](https://github.com/Heavenly-King-523/ESP32-Multiband6-Time-Signal-Transmitter/actions) for status. Do not treat a build artifact as hardware-validated without testing on an ESP32-C3.

Do not merge `develop` into `main` until the source import, licenses, reproducible build, and required hardware behavior are reviewed.
