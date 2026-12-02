// name: My Wallpaper
//
// Copy this file to a new name ending in .wgsl (e.g. sunset.wgsl), edit it,
// then choose "Reload Shaders" from the Driftwall menu.
//
// Available: u.resolution, u.mouse (0..1), u.time, u.scale,
//            hash(vec2f), noise(vec2f), fbm(vec2f)

fn wallpaper(frag: vec2f) -> vec3f {
    let uv = frag / u.resolution;
    let wave = 0.5 + 0.5 * sin(uv.x * 6.0 + u.time);
    return mix(vec3f(0.1, 0.1, 0.3), vec3f(0.9, 0.4, 0.6), uv.y * wave);
}
