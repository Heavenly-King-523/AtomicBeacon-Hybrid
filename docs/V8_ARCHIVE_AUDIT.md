# v8 source archive audit

Archive: `source-hybrid-v8.zip` (local conversation attachment)  
Firmware version: `0.1.26-stability.8-hybrid`  
SHA-256: `44b43ae49955ce2550ca05764d002ff9a37d2362025951695ed7c3191cdb9b7f`  
Archive size: 6,076,152 bytes  
Files: 125  
Uncompressed data: 10,051,309 bytes  

## Initial validation

- Python `zipfile.testzip()`: passed, no corrupt entries detected.
- Contains `firmware-rust/beacon-firmware/src/usb.rs`.
- Contains upstream `LICENSE`, `LICENSES/GPL-3.0.txt`, and `LICENSES/CERN-OHL-S-v2.txt`.
- Basic automated scan of archive contents found no GitHub classic-token patterns, fine-grained PAT patterns, or PEM private-key banners.

**This scan is limited**. It is not proof that the project is free of credentials or private information. A final manual review remains necessary before publishing the full source publicly.

## Import and CI status

- Source archive **not yet committed** to GitHub.
- `tools/Import-v8.ps1` is available on `develop` for the one-time import from the Windows computer holding the ZIP.
- The CI workflow is configured to build after sources are imported, but has **not** been validated as passing.
- Browser-based BIN flashing remains untested on hardware.

Full source import should preserve upstream licenses and authorship notices.
