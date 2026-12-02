// name: Fireflies
// Glowing particles drifting over a dark meadow. They brighten near the cursor.

fn wallpaper(frag: vec2f) -> vec3f {
    let r = u.resolution;
    let t = u.time;
    let m = u.mouse;
    let uv = frag / r;
    let ar = r.x / r.y;
    let p = vec2f(uv.x * ar, uv.y);
    let mp = vec2f(m.x * ar, m.y);

    var col = mix(vec3f(0.02, 0.05, 0.04), vec3f(0.0, 0.01, 0.02), uv.y);
    col += vec3f(0.02, 0.06, 0.03) * (1.0 - smoothstep(0.0, 0.35, uv.y + 0.1 * fbm(vec2f(p.x * 3.0, 0.0))));

    for (var i = 0; i < 70; i++) {
        let fi = f32(i);
        var b = vec2f(hash(vec2f(fi, 1.0)) * ar, hash(vec2f(fi, 2.0)));
        b += vec2f(sin(t * 0.3 + fi * 1.7) * 0.08, sin(t * 0.23 + fi * 2.3) * 0.06);
        b.y = fract(b.y + t * 0.01 * hash(vec2f(fi, 4.0)));
        let d = length(p - b);
        let near = exp(-length(b - mp) * 6.0);
        let blink = 0.4 + 0.6 * pow(0.5 + 0.5 * sin(t * (1.0 + hash(vec2f(fi, 3.0)) * 2.0) + fi), 3.0);
        col += vec3f(1.0, 0.85, 0.35) * (0.0009 + 0.003 * near) / (d * d + 0.0004) * blink * 0.06;
    }
    return col;
}
