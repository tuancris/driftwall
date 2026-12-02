# Writing your own wallpaper

A Driftwall wallpaper is one small [WGSL](https://www.w3.org/TR/WGSL/) file that
defines a single function:

```wgsl
fn wallpaper(frag: vec2f) -> vec3f
```

It is called once per pixel, every frame. `frag` is the pixel position with
`(0, 0)` at the **bottom-left** (like GLSL and Shadertoy). Return an RGB color
in `0..1`.

## Quick start

1. Click the Driftwall icon in the menu bar (macOS) or system tray (Windows) and
   choose **Open Shader Folder…**
   - macOS: `~/Library/Application Support/Driftwall/shaders/`
   - Windows: `%APPDATA%\Driftwall\shaders\`
2. Copy `template.wgsl.example` to a new file ending in `.wgsl`, e.g. `sunset.wgsl`.
3. Edit it, then choose **Reload Shaders**. It shows up at the bottom of the menu.

If the shader has an error, Driftwall logs it and keeps the previous wallpaper,
so you can't break your desktop. Run Driftwall from a terminal to see the
error message:

```bash
# macOS
/Applications/Driftwall.app/Contents/MacOS/driftwall
```

## What you can use

| Name | Type | Meaning |
|------|------|---------|
| `u.resolution` | `vec2f` | Render size in pixels |
| `u.mouse` | `vec2f` | Cursor position, `0..1`, bottom-left origin, smoothed |
| `u.time` | `f32` | Seconds since start (stops while paused) |
| `u.scale` | `f32` | Render pixels per logical point. Multiply pixel sizes by it so details look the same on every screen |
| `hash(p)` | `vec2f -> f32` | Pseudo-random number in `0..1` |
| `noise(p)` | `vec2f -> f32` | Smooth value noise in `0..1` |
| `fbm(p)` | `vec2f -> f32` | 5 octaves of `noise`, good for clouds and smoke |

These come from [`prelude.wgsl`](../crates/driftwall-core/shaders/prelude.wgsl),
which is prepended to every wallpaper.

## Display name

Put a `// name:` comment on the **first line** to set the name shown in the menu:

```wgsl
// name: Sunset Waves
```

Without it, the file name is used.

## Example

```wgsl
// name: Sunset Waves

fn wallpaper(frag: vec2f) -> vec3f {
    let uv = frag / u.resolution;
    let wave = 0.5 + 0.5 * sin(uv.x * 6.0 + u.time);
    let glow = 0.3 / (1.0 + 40.0 * distance(uv, u.mouse));
    return mix(vec3f(0.1, 0.1, 0.3), vec3f(0.9, 0.4, 0.6), uv.y * wave) + glow;
}
```

## Porting from GLSL / Shadertoy

| GLSL | WGSL |
|------|------|
| `vec2`, `vec3`, `vec4` | `vec2f`, `vec3f`, `vec4f` |
| `float x = 1.0;` | `let x = 1.0;` (constant) or `var x = 1.0;` (mutable) |
| `iResolution.xy` | `u.resolution` |
| `iTime` | `u.time` |
| `iMouse.xy / iResolution.xy` | `u.mouse` |
| `fragCoord` | `frag` |
| `mod(a, b)` | `a - b * floor(a / b)` (WGSL `%` differs for negative numbers) |
| `for (int i = 0; i < 5; i++)` | `for (var i = 0; i < 5; i++)` |

**Licensing:** most shaders on Shadertoy are CC BY-NC-SA by default, which is not
compatible with Driftwall's MIT license. Use them for learning, but only submit
shaders you wrote yourself.

## Keeping it light

A wallpaper runs all day, so keep it cheap:

- Avoid long loops. A handful of `fbm` calls is fine; hundreds are not.
- Driftwall renders at one pixel per logical point by default (half resolution
  on Retina), so you rarely need anti-aliasing tricks.
- Test at 60 FPS and check Activity Monitor / Task Manager.

## Contributing a built-in wallpaper

1. Add `your-shader.wgsl` to `crates/driftwall-core/shaders/`.
2. Register it in `builtins()` in `crates/driftwall-core/src/library.rs`.
3. Run `cargo test`. Every built-in is parsed and validated, so a typo fails the test.
4. Open a pull request with a screenshot.
