# Building from source

## Requirements

- [Rust](https://rustup.rs) (stable)
- **macOS:** Xcode Command Line Tools (`xcode-select --install`)
- **Windows:** the MSVC toolchain (installed by rustup together with
  "Visual Studio Build Tools") and, for the installer, [NSIS 3](https://nsis.sourceforge.io)
  (`winget install NSIS.NSIS`)

## Run in development

```bash
cargo run                 # debug build
RUST_LOG=debug cargo run  # verbose logs
cargo test                # validates every built-in shader
```

Stop it with **Quit Driftwall** in the menu bar / tray menu, or `Ctrl+C` in the terminal.

## Build the installers

| Platform | Command | Output in `dist/` |
|----------|---------|-------------------|
| macOS | `./scripts/build-macos.sh` | `Driftwall.app`, `Driftwall-<version>-macos-universal.dmg` |
| macOS (this Mac's CPU only, faster) | `./scripts/build-macos.sh --native` | `Driftwall-<version>-macos-arm64.dmg` |
| Windows | `powershell -ExecutionPolicy Bypass -File scripts\build-windows.ps1` | `Driftwall-<version>-windows-x64-setup.exe`, `…-portable.zip` |

`dist/` and `target/` are in `.gitignore`: build output is never committed.

> **NSIS on macOS:** if `makensis` crashes with `std::bad_alloc`, set a UTF-8
> locale first: `export LANG=en_US.UTF-8`.

## Icons

`assets/icon/driftwall.png` (1024×1024) is the master. After changing it, run
`./scripts/make-icons.sh` on a Mac to regenerate `driftwall.icns` and `driftwall.ico`.

## Code signing

Without signing, macOS Gatekeeper and Windows SmartScreen warn on first launch.

- **macOS:** with an Apple Developer account, set `MACOS_SIGN_IDENTITY` (and
  optionally `MACOS_NOTARY_PROFILE`) before running `build-macos.sh`. See the
  comments at the top of the script.
- **Windows:** sign the setup `.exe` with `signtool` and a code-signing certificate.

## Project layout

```
crates/
  driftwall-core/      Platform-independent: wgpu renderer + shader library
    shaders/           Built-in wallpapers (.wgsl) and the shared prelude
    tests/             Validates every shader with naga
  driftwall/           The app: event loop, tray menu, config
    src/platform/      OS-specific code: macos.rs, windows.rs
packaging/
  macos/Info.plist     App bundle metadata
  windows/installer.nsi  NSIS installer script
scripts/               build-macos.sh, build-windows.ps1, make-icons.sh
assets/icon/           App icon (png master, icns, ico)
docs/                  Documentation and README images
.github/workflows/     CI (every push) and Release (every tag)
```

One codebase serves both systems. Code that differs per OS lives only in
`crates/driftwall/src/platform/` and is selected at compile time with
`#[cfg(target_os = "...")]`. Everything else is shared.
