// name: Synthwave Horizon
// Retro sun over an endless neon grid. The cursor steers the grid.

fn wallpaper(frag: vec2f) -> vec3f {
    let r = u.resolution;
    let t = u.time;
    let m = u.mouse;
    let uv = frag / r;
    let ar = r.x / r.y;
    let horizon = 0.38;

    // ---- Sky + sun ----
    let k = clamp((uv.y - horizon) / (1.0 - horizon), 0.0, 1.0);
    var sky = mix(vec3f(1.0, 0.4, 0.5), vec3f(0.06, 0.02, 0.15), sqrt(k));
    let sc = vec2f(0.5 * ar, horizon + 0.16);
    let d = length(vec2f(uv.x * ar, uv.y) - sc);
    var sun = 1.0 - smoothstep(0.155, 0.16, d);
    // Horizontal cuts that widen towards the horizon.
    let gap = 0.6 * clamp((sc.y - uv.y) / 0.16, 0.0, 1.0);
    sun *= step(gap, fract((uv.y - horizon) * 28.0 + t * 0.3));
    let sun_col = mix(vec3f(1.0, 0.85, 0.3), vec3f(1.0, 0.3, 0.55), clamp((sc.y + 0.16 - uv.y) / 0.32, 0.0, 1.0));
    sky = mix(sky, sun_col, sun);
    sky += vec3f(1.0, 0.4, 0.5) * 0.25 * exp(-d * 6.0);

    // ---- Grid floor (computed unconditionally: derivatives need uniform control flow) ----
    let depth = 0.3 / max(horizon - uv.y, 0.001);
    let x = (uv.x - 0.5) * ar * depth + (m.x - 0.5) * 2.0;
    let gz = fract(depth + t * 1.5);
    let gx = fract(x);
    let lx = 1.0 - smoothstep(0.0, fwidth(x) * 1.5, min(gx, 1.0 - gx));
    let lz = 1.0 - smoothstep(0.0, fwidth(depth) * 1.5, min(gz, 1.0 - gz));
    let fade = exp(-depth * 0.15);
    let ground = vec3f(0.04, 0.0, 0.08)
        + vec3f(1.0, 0.2, 0.8) * max(lx, lz) * fade
        + vec3f(0.6, 0.1, 0.5) * exp(-(horizon - uv.y) * 12.0) * 0.4;

    return select(ground, sky, uv.y > horizon);
}
