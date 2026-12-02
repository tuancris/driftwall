# Builds driftwall.exe and the installer into dist\. Run on Windows:
#
#   powershell -ExecutionPolicy Bypass -File scripts\build-windows.ps1
#
# Requirements: Rust (MSVC toolchain, from https://rustup.rs) and
# NSIS 3 (`winget install NSIS.NSIS`). Without NSIS only the portable .zip is made.
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")

$version = (Select-String -Path Cargo.toml -Pattern '^version = "(.*)"').Matches[0].Groups[1].Value
$target  = "x86_64-pc-windows-msvc"
$dist    = "dist"

Write-Host "==> Building Driftwall $version ($target)"
rustup target add $target | Out-Null
cargo build --release -p driftwall --target $target
if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }
$exe = "target\$target\release\driftwall.exe"

New-Item -ItemType Directory -Force -Path $dist | Out-Null

# Portable zip: just the exe and the licence.
$zip = "$dist\Driftwall-$version-windows-x64-portable.zip"
Compress-Archive -Force -Path $exe, LICENSE -DestinationPath $zip
Write-Host "==> $zip"

# Installer.
$makensis = Get-Command makensis -ErrorAction SilentlyContinue
if (-not $makensis) {
    $candidate = "${env:ProgramFiles(x86)}\NSIS\makensis.exe"
    if (Test-Path $candidate) { $makensis = Get-Item $candidate }
}
if (-not $makensis) {
    Write-Warning "NSIS not found, skipping the installer (winget install NSIS.NSIS)"
    exit 0
}
$setup = (Resolve-Path $dist).Path + "\Driftwall-$version-windows-x64-setup.exe"
$binary = (Resolve-Path $exe).Path
& $makensis.Source /V2 "/DVERSION=$version" "/DBINARY=$binary" "/DOUTFILE=$setup" packaging\windows\installer.nsi
if ($LASTEXITCODE -ne 0) { throw "makensis failed" }
Write-Host "==> $setup"
