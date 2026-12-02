// name: Aurora
// Northern lights over a starry sky. The cursor shifts the light bands.

fn wallpaper(frag: vec2f) -> vec3f {
    let r = u.resolution;
    let t = u.time;
    let m = u.mouse;
    let uv = frag / r;
    var p = uv;
    p.x *= r.x / r.y;

    var col = mix(vec3f(0.01, 0.02, 0.05), vec3f(0.02, 0.04, 0.12), uv.y);

    let s = hash(floor(frag / (2.0 * u.scale)));
    if (s > 0.997) {
        col += vec3f(0.9) * (0.5 + 0.5 * sin(t * 2.0 + s * 300.0));
    }

    for (var i = 0; i < 3; i++) {
        let fi = f32(i);
        let x = p.x + (m.x - 0.5) * 0.6;
        let y = 0.42 + 0.13 * fi + 0.18 * (fbm(vec2f(x * 1.2 + fi * 7.0, t * 0.08)) - 0.5);
        let d = uv.y - y;
        let rays = fbm(vec2f(x * 18.0 + fi * 5.0, t * 0.25));
        var a = exp(d * 45.0);
        if (d > 0.0) {
            a = exp(-d * (5.0 + fi * 2.0)) * (0.4 + rays);
        }
        let c = mix(vec3f(0.1, 1.0, 0.5), vec3f(0.6, 0.2, 1.0), clamp(d * 3.0 + fi * 0.3, 0.0, 1.0));
        col += c * a * (0.55 - fi * 0.12);
    }
    return col;
}
