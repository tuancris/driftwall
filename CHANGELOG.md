# Changelog

All notable changes are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.1.1] - 2026-12-02

### Changed

- Lower memory use (~145 MB → ~95 MB in Activity Monitor on a 1080p Mac):
  per-frame values are sent as push constants instead of a buffer upload
  every frame, and only one frame is kept in flight (two drawables instead
  of three).

## [0.1.0] - 2026-12-02

### Added

- Live shader wallpapers behind the desktop icons on macOS and Windows.
- Six built-in wallpapers: Aurora, Night Rain, Fireflies, Liquid Gradient,
  Nebula and Synthwave Horizon.
- Menu bar / tray menu: switch wallpaper, pause, 15/30/60 FPS cap, shader
  folder, reload.
- User shaders (`.wgsl`) with hot reload and a starter template.
- One window per monitor with hot-plug support.
- Stops rendering while hidden or covered by a full-screen app.
- macOS universal `.dmg` and Windows installer / portable zip.
