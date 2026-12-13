# Automatically publish firmware builds to GitHub Releases

## What happens automatically

1. Every relevant push to `develop` or `main` runs the ESP32-C3 firmware build and Rust tests.
2. A successful build uploads `stability-factory.bin`, `stability-ota.bin`, and `SHA256SUMS.txt` to the GitHub Actions Artifacts section (30-day retention).
3. If you push a version tag beginning with `v`, **that same workflow rebuilds the exact tagged commit** and publishes the three files to a GitHub **Pre-release**, *but only after the tests and build succeed*. Checksums are verified in the release job.

A normal source push does **not** publish a Release or advertise it as a hardware-verified stable version.

## One-time release procedure from Windows PowerShell

The repository's full source lives on the `develop` branch. After committing and pushing the next source changes, create a unique tag on the validated commit:

```powershell
cd E:\AtomicBeacon-Windows-Builder\AtomicBeacon-Hybrid-repo
git fetch origin
git switch develop
git pull --ff-only origin develop

# Example only. Choose a NEW version tag for each release.
git tag -a v0.1.26-stability.8-hybrid.1 -m "AtomicBeacon-Hybrid v0.1.26 stability.8 CI build 1"
git push origin v0.1.26-stability.8-hybrid.1
```

Alternatively: GitHub → Releases → Draft a new release → Choose a tag → Create a new tag with Target `develop`, then publish. The tag push triggers the workflow; the workflow will create the Pre-release if one does not already exist. **Prefer the Git command method above** so the automation creates the Release, avoiding duplicate-release conflicts.

See the [Actions page](https://github.com/Heavenly-King-523/AtomicBeacon-Hybrid/actions) for the new run. If successful, files become available at the [Releases page](https://github.com/Heavenly-King-523/AtomicBeacon-Hybrid/releases).

## Safety and limitations

- Do not reuse an existing tag: release tags should be immutable.
- This CI checks building and checksum integrity, **not** physical flash or signal generation.
- Factory images may erase existing flash content; back up your known-working firmware before hardware testing.
- The `publish-release` job alone has `contents: write` permission; the compile job is read-only.
- Repository Settings → Actions → General → Workflow permissions may need to permit writing via `GITHUB_TOKEN` for releases (the job explicitly requests `contents: write`).
- Preserve upstream GPL and hardware CERN-OHL licensing and attribution with every release.
