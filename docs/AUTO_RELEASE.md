# Automatic cloud builds and GitHub Releases

## Normal `develop` push → automatic downloadable development release

When you push updated firmware sources, build settings, or this workflow to **develop**, GitHub Actions runs:

1. Core Rust tests and an ESP32-C3 build.
2. Conversion to `stability-factory.bin` and `stability-ota.bin`.
3. SHA256 checksum creation and verification.
4. Upload to temporary **Actions Artifacts** (30-day retention).
5. **Automatic GitHub Pre-release**, tagged `dev-<12-character-commit-SHA>`, with both BIN files and `SHA256SUMS.txt`.

**There is no need to manually create a tag for regular development builds.** Every qualifying successful push to `develop` creates its own reproducible pre-release.

Check your downloads on the [Releases page](https://github.com/Heavenly-King-523/AtomicBeacon-Hybrid/releases) (the Releases page may show a **Pre-releases** category). The compile and publish jobs are separately visible in [Actions](https://github.com/Heavenly-King-523/AtomicBeacon-Hybrid/actions).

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
