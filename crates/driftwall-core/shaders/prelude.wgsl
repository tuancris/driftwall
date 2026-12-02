// Driftwall shader prelude. Prepended to every wallpaper.
// A wallpaper only needs to define: fn wallpaper(frag: vec2f) -> vec3f

struct Uniforms {
    resolution: vec2f, // render size in pixels
    mouse: vec2f,      // cursor, 0..1, origin bottom-left
    time: f32,         // seconds
    scale: f32,        // pixels per logical point (2.0 on Retina at full quality)
    _pad: vec2f,
};

// Sent as push constants: no per-frame buffer uploads, so no staging memory.
var<push_constant> u: Uniforms;

// Full-screen triangle, no vertex buffer needed.
@vertex
fn vs_main(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    let x = f32((i << 1u) & 2u);
    let y = f32(i & 2u);
    return vec4f(x * 2.0 - 1.0, y * 2.0 - 1.0, 0.0, 1.0);
}

fn hash(p: vec2f) -> f32 {
    return fract(sin(dot(p, vec2f(127.1, 311.7))) * 43758.5453);
}

fn noise(p: vec2f) -> f32 {
    let i = floor(p);
    var f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(hash(i), hash(i + vec2f(1.0, 0.0)), f.x),
        mix(hash(i + vec2f(0.0, 1.0)), hash(i + vec2f(1.0, 1.0)), f.x),
        f.y
    );
}

fn fbm(p_in: vec2f) -> f32 {
    var p = p_in;
    var v = 0.0;
    var a = 0.5;
    for (var i = 0; i < 5; i++) {
        v += a * noise(p);
        p *= 2.0;
        a *= 0.5;
    }
    return v;
}

@fragment
fn fs_main(@builtin(position) pos: vec4f) -> @location(0) vec4f {
    // Flip so that (0,0) is bottom-left, like GLSL / Shadertoy.
    let frag = vec2f(pos.x, u.resolution.y - pos.y);
    return vec4f(wallpaper(frag), 1.0);
}
