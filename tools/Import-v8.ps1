#requires -Version 5.1
<#
.SYNOPSIS
Imports the checked, locally saved AtomicBeacon v8 ZIP into the develop branch.
.DESCRIPTION
This script MUST run on the user's Windows computer with Git installed and GitHub write access.
It never flashes firmware and never overwrites the main branch.
#>
[CmdletBinding()]
param(
  [string]$SourceZip = 'E:\AtomicBeacon-Windows-Builder\燒錄用\source.zip',
  [string]$RepositoryDirectory = 'E:\AtomicBeacon-Windows-Builder\AtomicBeacon-Hybrid-repo',
  [switch]$SkipPush
)
$ErrorActionPreference = 'Stop'
$repoUrl = 'https://github.com/Heavenly-King-523/ESP32-Multiband6-Time-Signal-Transmitter.git'
function RunGit {
  & git @args
  if ($LASTEXITCODE -ne 0) { throw "git command failed: $($args -join ' ')" }
}
if (-not (Get-Command git -ErrorAction SilentlyContinue)) { throw 'Git for Windows is required: https://git-scm.com/downloads/win' }
if (-not (Test-Path -LiteralPath $SourceZip)) {
  $candidate = Join-Path (Split-Path -Parent $SourceZip) 'source-hybrid-v8.zip'
  if (Test-Path -LiteralPath $candidate) { $SourceZip = $candidate }
  else { throw "ZIP not found: $SourceZip" }
}
Add-Type -AssemblyName System.IO.Compression.FileSystem
$zipCheck = [IO.Compression.ZipFile]::OpenRead($SourceZip)
try {
  $entry = $zipCheck.Entries | Where-Object FullName -eq 'firmware-rust/beacon-firmware/Cargo.toml' | Select-Object -First 1
  if (-not $entry) { throw 'This ZIP is not a complete AtomicBeacon firmware source archive.' }
  $reader = [IO.StreamReader]::new($entry.Open())
  try { $manifest = $reader.ReadToEnd() } finally { $reader.Dispose() }
  if ($manifest -notmatch '0\.1\.26-stability\.8-hybrid') {
    throw "Unexpected firmware version in $SourceZip. Expected 0.1.26-stability.8-hybrid."
  }
  $entryNames = @($zipCheck.Entries | ForEach-Object FullName)
  foreach ($need in @('LICENSE','LICENSES/GPL-3.0.txt','LICENSES/CERN-OHL-S-v2.txt','firmware-rust/beacon-firmware/src/usb.rs')) {
    if ($entryNames -notcontains $need) { throw "Missing expected archive path: $need" }
  }
} finally { $zipCheck.Dispose() }
$parent = Split-Path -Parent $RepositoryDirectory
New-Item -ItemType Directory -Path $parent -Force | Out-Null
if (-not (Test-Path (Join-Path $RepositoryDirectory '.git'))) {
  if (Test-Path $RepositoryDirectory) {
    if ((Get-ChildItem $RepositoryDirectory -Force | Measure-Object).Count -gt 0) {
      throw "Target directory exists and is not a Git checkout: $RepositoryDirectory"
    }
  }
  RunGit clone $repoUrl $RepositoryDirectory
}
Push-Location $RepositoryDirectory
$tempDir = Join-Path $env:TEMP ('atomicbeacon-v8-import-' + [guid]::NewGuid().ToString('N'))
try {
  RunGit fetch origin
  RunGit switch develop
  RunGit pull --ff-only origin develop
  if (@(git status --porcelain).Count -gt 0) { throw 'Repository has uncommitted changes; inspect them first.' }
  New-Item -ItemType Directory -Path $tempDir -Force | Out-Null
  Expand-Archive -LiteralPath $SourceZip -DestinationPath $tempDir -Force
  $files = @(Get-ChildItem -LiteralPath $tempDir -Recurse -File)
  $forbidden = @($files | Where-Object {
    $_.Name -match '(^secrets\.rs$|^\.env$|\.pem$|\.key$|^id_rsa$|^id_ed25519$)' -or
    $_.FullName -match '\\(target|output|logs|\.git)\\'
  })
  if ($forbidden.Count -gt 0) {
    Write-Host 'Potentially sensitive or generated files detected:' -ForegroundColor Red
    $forbidden | ForEach-Object { Write-Host $_.FullName }
    throw 'Import aborted for inspection.'
  }
  $suspicious = @($files | Where-Object { $_.Extension -in @('.rs','.toml','.env','.txt','.md','.yml','.yaml','.js','.html') } | Where-Object {
    $text = [IO.File]::ReadAllText($_.FullName)
    $text -match '(ghp_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,}|-----BEGIN .*PRIVATE KEY-----)'
  })
  if ($suspicious.Count -gt 0) {
    $suspicious | ForEach-Object { Write-Host "Possible credential in $($_.FullName)" -ForegroundColor Red }
    throw 'Possible credential or private key found; manual review required.'
  }
  # Keep this repository's curated README / CI workflow / ignore rules and prior project docs.
  $keep = @('README.md','.gitignore','.github/workflows/build.yml')
  foreach ($file in $files) {
    $rel = $file.FullName.Substring($tempDir.Length).TrimStart('\').Replace('\','/')
    if ($rel -eq 'README.md') { $rel = 'UPSTREAM_README.md' }
    elseif ($rel -in $keep) { continue }
    if ($rel -match '(^|/)\.\.(/|$)' -or $rel.StartsWith('/')) { throw "Invalid path: $rel" }
    $destination = Join-Path $RepositoryDirectory ($rel.Replace('/','\'))
    New-Item -ItemType Directory -Path (Split-Path -Parent $destination) -Force | Out-Null
    Copy-Item -LiteralPath $file.FullName -Destination $destination -Force
  }
  RunGit add --all
  Write-Host 'Files staged:' -ForegroundColor Cyan
  & git diff --cached --stat
  if ($LASTEXITCODE -ne 0) { throw 'Cannot inspect staged changes.' }
  Write-Host ''
  Write-Host 'IMPORTANT: Check Git staged changes for personal data or secrets before publishing.'
  $confirm = Read-Host 'Type IMPORT to commit the complete source on develop'
  if ($confirm -cne 'IMPORT') { throw 'Cancelled before commit.' }
  RunGit commit -m 'Import verified v0.1.26-stability.8-hybrid source (upstream licenses preserved)'
  if ($SkipPush) {
    Write-Host 'Local commit ready. Skipped push as requested.' -ForegroundColor Yellow
  } else {
    RunGit push origin develop
    Write-Host 'Done: https://github.com/Heavenly-King-523/ESP32-Multiband6-Time-Signal-Transmitter/tree/develop' -ForegroundColor Green
  }
} finally {
  Pop-Location
  if (Test-Path $tempDir) { Remove-Item -LiteralPath $tempDir -Recurse -Force }
}
