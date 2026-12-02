<p align="center">
  <img src="assets/icon/driftwall.png" width="128" alt="Driftwall icon">
</p>

<h1 align="center">Driftwall</h1>

<p align="center">
  <b>Live wallpapers for macOS and Windows that cost almost nothing to run.</b><br>
  Every wallpaper is a ~1 KB GPU shader, not a video. Sharp at any resolution, reacts to your mouse, written in Rust.
</p>

<p align="center">
  <a href="https://github.com/tuancris/driftwall/releases/latest"><img src="https://img.shields.io/github/v/release/tuancris/driftwall?label=download" alt="Download"></a>
  <a href="https://github.com/tuancris/driftwall/actions/workflows/ci.yml"><img src="https://github.com/tuancris/driftwall/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <img src="https://img.shields.io/badge/platform-macOS%20%7C%20Windows-blue" alt="Platforms">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-green" alt="MIT license"></a>
</p>

<p align="center">
  <img src="docs/images/demo.gif" alt="Driftwall running on a real macOS desktop, cycling through the six built-in wallpapers">
</p>
<p align="center"><sub>Recorded live on a macOS desktop (M4, 60 FPS). <a href="docs/images/demo.mp4">Watch the full-quality MP4</a>.</sub></p>

<p align="center">
  <img src="docs/images/preview.jpg" alt="The six built-in wallpapers: Aurora, Night Rain, Fireflies, Liquid Gradient, Nebula, Synthwave Horizon">
</p>

---

## Why

Video wallpapers are heavy: a 4K loop is hundreds of megabytes and decoding it
all day costs CPU, GPU and battery. Driftwall draws each frame with a tiny
shader instead.

| | Driftwall |
|---|---|
| Download size | **6.6 MB** `.dmg` (universal: Apple Silicon + Intel) |
| Memory | **~95 MB** (about 50 MB of it is the fixed cost of the macOS GPU driver) |
| CPU | **~2–3.5 %** at 30 FPS |
| Wallpaper size | **0.7–1.6 KB** each |

<sub>Measured on a MacBook with an Apple M4, 1920×1080, Aurora wallpaper, Activity Monitor "Memory" column. Any app that draws with Metal pays the ~50 MB driver cost, even for an empty frame. Your numbers will vary.</sub>

## Features

- **6 built-in wallpapers**: Aurora, Night Rain, Fireflies, Liquid Gradient, Nebula, Synthwave Horizon
- **Lives under your desktop icons**: desktop icons and windows work as usual
- **Every monitor**, including hot-plugging
- **Battery friendly**: stops drawing while the wallpaper is hidden or covered by a full-screen app, and prefers the integrated GPU
- **Frame-rate cap**: 15 / 30 / 60 FPS
- **Write your own** in WGSL and reload without restarting. See [Writing shaders](docs/WRITING_SHADERS.md)
- **Menu bar / tray app**: no Dock icon, no window, no account, no telemetry

## Install

Download the latest version from **[Releases](https://github.com/tuancris/driftwall/releases/latest)**.

### macOS 11+

1. Open `Driftwall-x.y.z-macos-universal.dmg` and drag **Driftwall** into **Applications**.
2. The app is not notarized yet, so the first launch is blocked. Either
   - open **System Settings → Privacy & Security** and click **Open Anyway**, or
   - run `xattr -dr com.apple.quarantine /Applications/Driftwall.app`
3. Driftwall appears in the menu bar.

### Windows 10 / 11

Run `Driftwall-x.y.z-windows-x64-setup.exe` (no admin rights needed). If
SmartScreen appears, click **More info → Run anyway**. A portable `.zip` is also
available.

## Usage

Click the Driftwall icon in the menu bar (macOS) or system tray (Windows):

| Menu item | What it does |
|---|---|
| *wallpaper names* | Switch wallpaper |
| Pause | Freeze the animation (0 % GPU) |
| Frame Rate | 15 / 30 / 60 FPS |
| Open Shader Folder… | Where your own `.wgsl` files go |
| Reload Shaders | Pick up new or edited shaders |
| Quit Driftwall | Exit and restore the normal wallpaper |

Settings are saved in `~/Library/Application Support/Driftwall/config.toml`
(macOS) or `%APPDATA%\Driftwall\config.toml` (Windows). Set
`render_scale = 1.0` there for full Retina resolution (default `0` = auto,
one shader pixel per point).

## Make your own wallpaper

```wgsl
// name: Sunset Waves

fn wallpaper(frag: vec2f) -> vec3f {
    let uv = frag / u.resolution;
    let wave = 0.5 + 0.5 * sin(uv.x * 6.0 + u.time);
    return mix(vec3f(0.1, 0.1, 0.3), vec3f(0.9, 0.4, 0.6), uv.y * wave);
}
```

Save it as `sunset.wgsl` in the shader folder and choose **Reload Shaders**.
The full guide, including a GLSL/Shadertoy cheat sheet, is in
[docs/WRITING_SHADERS.md](docs/WRITING_SHADERS.md).

## How it works

- **Rendering:** [wgpu](https://wgpu.rs) draws one full-screen triangle per monitor
  (Metal on macOS, DirectX 12 / Vulkan on Windows).
- **macOS:** a borderless window at the desktop window level, which sits above
  the system wallpaper and below Finder's icons. It joins every Space and
  ignores the mouse.
- **Windows:** the window is placed inside Explorer's `WorkerW` layer behind
  the desktop icons (the same technique other live-wallpaper apps use), with
  support for the new Windows 11 24H2 layout.

## Build from source

```bash
git clone https://github.com/tuancris/driftwall.git
cd driftwall
cargo run
```

Installers: `./scripts/build-macos.sh` (`.dmg`) or `scripts\build-windows.ps1`
(`setup.exe`). Details in [docs/BUILDING.md](docs/BUILDING.md).

## Roadmap

- [ ] Launch at login (macOS)
- [ ] Video and image wallpapers (drag and drop)
- [ ] Per-monitor wallpaper selection
- [ ] Pause on battery / Low Power Mode
- [ ] Audio-reactive wallpapers
- [ ] Linux (Wayland layer-shell)
- [ ] Community wallpaper gallery

Ideas and votes welcome in [Issues](https://github.com/tuancris/driftwall/issues).

## Contributing

Bug reports, wallpapers and pull requests are welcome. See
[CONTRIBUTING.md](CONTRIBUTING.md). New wallpapers are the easiest way to help.

## License

[MIT](LICENSE). All built-in wallpapers are original work under the same license.
