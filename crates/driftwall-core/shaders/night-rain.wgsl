// name: Night Rain
// Layered rain over a blurry city with the occasional lightning flash.
// The cursor tilts the rain like wind.

fn wallpaper(frag: vec2f) -> vec3f {
    let r = u.resolution;
    let t = u.time;
    let m = u.mouse;
    let uv = frag / r;
    let ar = r.x / r.y;

    var col = mix(vec3f(0.08, 0.1, 0.16), vec3f(0.01, 0.015, 0.03), uv.y);

    // Blurry city lights.
    for (var k = 0; k < 6; k++) {
        let fk = f32(k);
        let lp = vec2f(hash(vec2f(fk, 1.0)) * ar, hash(vec2f(fk, 2.0)) * 0.25);
        col += vec3f(1.0, 0.6, 0.3) * 0.012 / (length(vec2f(uv.x * ar, uv.y) - lp) + 0.02) * 0.3;
    }

    // Rain layers, far to near.
    for (var i = 0; i < 4; i++) {
        let fi = f32(i);
        let sc = 30.0 + fi * 25.0;
        var p = vec2f(uv.x * ar, uv.y);
        p.x += p.y * (m.x - 0.5) * 0.6;
        let cx = floor(p.x * sc);
        let h = hash(vec2f(cx, fi));
        let y = fract(p.y * (1.5 + fi * 0.5) + t * (1.2 + fi * 0.4 + h * 0.5) + h * 10.0);
        let fx = fract(p.x * sc) - 0.5;
        let drop = (1.0 - smoothstep(0.0, 0.08, abs(fx)))
            * smoothstep(0.0, 0.02, y)
            * (1.0 - smoothstep(0.0, 0.12, y))
            * step(0.4, h);
        col += vec3f(0.6, 0.7, 0.9) * drop * (0.15 + 0.12 * fi);
    }

    // Lightning.
    let flash = step(0.985, hash(vec2f(floor(t * 6.0), 3.0))) * exp(-fract(t * 6.0) * 3.0);
    col += vec3f(0.6, 0.65, 0.8) * flash * uv.y;
    return col;
}
