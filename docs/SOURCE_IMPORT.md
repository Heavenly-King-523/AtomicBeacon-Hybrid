# First import of the v8 source tree

The repository was initialized with documentation only; the tested firmware sources must be imported from the original full project archive. **Do not simply commit a `source.zip` as the only source: GitHub Actions needs the extracted source tree.**

## Source selection

Use the saved archive `source-hybrid-v8.zip` corresponding to **v0.1.26-stability.8-hybrid**; verify the archive before upload. Keep your verified BIN files separately until the build reproduces them.

## Windows PowerShell (Git installed)

Run these commands in a new temporary directory, not in `E:\AtomicBeacon-Windows-Builder\燒錄用`:

```powershell
git clone https://github.com/Heavenly-King-523/AtomicBeacon-Hybrid.git
cd AtomicBeacon-Hybrid
git switch develop
Expand-Archive -LiteralPath "E:\path\to\source-hybrid-v8.zip" -DestinationPath . -Force
git status
```

Before pushing, **inspect** the extracted tree, and confirm the archive does not contain `secrets.rs`, `.env`, Wi-Fi credentials, access tokens, or private files. The upstream licensing documents must remain intact. Replace the upstream README with the project's README if the archive overwrites it, or merge the two with attribution retained.

```powershell
git add -A
git status --short
git commit -m "Import v0.1.26-stability.8-hybrid firmware sources"
git push -u origin develop
```

Avoid uploading your `target` folder, compiler caches, local `output` directory, or keys.

After the first source import, run the core encoder tests and configure CI, then open a Pull Request from `develop` to `main` for review. Only release BINs after a successful reproducible build and a verified image.
