// name: Liquid Gradient
// Slowly flowing colour field. The cursor stirs the paint.

fn wallpaper(frag: vec2f) -> vec3f {
    let r = u.resolution;
    let t = u.time;
    let m = u.mouse;
    let uv = frag / r;
    var p = (uv - 0.5) * vec2f(r.x / r.y, 1.0) * 2.0;
    p += (m - 0.5) * 0.8 * exp(-length(uv - m) * 2.0);

    var q = p;
    for (var i = 0; i < 5; i++) {
        let fi = f32(i);
        q += 0.35 * vec2f(sin(q.y * 1.4 + t * 0.25 + fi), cos(q.x * 1.3 - t * 0.2 + fi * 1.3));
    }
    var col = 0.5 + 0.5 * cos(6.2831 * (vec3f(0.0, 0.15, 0.35) + q.x * 0.15 + q.y * 0.1 + t * 0.03));
    col = pow(col, vec3f(1.3)) * vec3f(0.9, 0.8, 1.0);
    return col;
}
