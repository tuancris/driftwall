// name: Nebula
// Domain-warped gas clouds drifting through deep space.

fn wallpaper(frag: vec2f) -> vec3f {
    let r = u.resolution;
    let t = u.time * 0.03;
    let m = u.mouse;
    let uv = frag / r;
    let ar = r.x / r.y;
    let p = vec2f(uv.x * ar, uv.y) * 2.5 + (m - 0.5) * 0.3;

    let q = vec2f(fbm(p + vec2f(0.0, t)), fbm(p + vec2f(5.2, 1.3 - t)));
    let w = vec2f(
        fbm(p + 4.0 * q + vec2f(1.7, 9.2) + t),
        fbm(p + 4.0 * q + vec2f(8.3, 2.8) - t)
    );
    let f = fbm(p + 4.0 * w);

    var col = mix(vec3f(0.02, 0.01, 0.06), vec3f(0.35, 0.1, 0.55), clamp(f * f * 2.0, 0.0, 1.0));
    col = mix(col, vec3f(0.1, 0.45, 0.7), clamp(length(q) * 0.6, 0.0, 1.0) * 0.5);
    col = mix(col, vec3f(1.0, 0.55, 0.4), clamp(w.x * w.x * 0.8, 0.0, 1.0) * f);
    col *= f * 1.6;

    let s = hash(floor(frag / (3.0 * u.scale)));
    if (s > 0.996) {
        col += vec3f(0.8, 0.85, 1.0) * (0.6 + 0.4 * sin(u.time * 1.5 + s * 100.0));
    }
    return col;
}
