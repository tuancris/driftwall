//! Renders the built-in wallpapers off-screen and writes raw RGBA frames to
//! stdout, one wallpaper after another with a short crossfade. Used by
//! `scripts/make-demo.sh` to produce the README animation; pipe into ffmpeg:
//!
//! ```sh
//! cargo run --release -p driftwall-core --example render-demo -- \
//!     --width 1280 --height 720 --fps 30 --seconds 4 \
//!   | ffmpeg -f rawvideo -pix_fmt rgba -s 1280x720 -r 30 -i - demo.mp4
//! ```
//!
//! `--list` prints `start_seconds<TAB>name` for each wallpaper instead, so the
//! script can add captions.

use driftwall_core::library::{builtins, compose};
use std::io::Write;

/// Must match `Uniforms` in `shaders/prelude.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Uniforms {
    resolution: [f32; 2],
    mouse: [f32; 2],
    time: f32,
    scale: f32,
    _pad: [f32; 2],
}

struct Args {
    width: u32,
    height: u32,
    fps: u32,
    seconds: f32,
    fade: f32,
    scale: f32,
    list: bool,
}

fn parse_args() -> Args {
    let mut a = Args {
        width: 1280,
        height: 720,
        fps: 30,
        seconds: 4.0,
        fade: 0.6,
        scale: 1.0,
        list: false,
    };
    let mut it = std::env::args().skip(1);
    while let Some(flag) = it.next() {
        let mut val = || it.next().unwrap_or_else(|| panic!("{flag} needs a value"));
        match flag.as_str() {
            "--width" => a.width = val().parse().unwrap(),
            "--height" => a.height = val().parse().unwrap(),
            "--fps" => a.fps = val().parse().unwrap(),
            "--seconds" => a.seconds = val().parse().unwrap(),
            "--fade" => a.fade = val().parse().unwrap(),
            "--scale" => a.scale = val().parse().unwrap(),
            "--list" => a.list = true,
            other => panic!("unknown argument {other}"),
        }
    }
    a
}

fn main() {
    let args = parse_args();
    let wallpapers = builtins();

    if args.list {
        for (i, w) in wallpapers.iter().enumerate() {
            println!("{}\t{}", i as f32 * args.seconds, w.name);
        }
        return;
    }

    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
        backends: wgpu::Backends::PRIMARY,
        ..Default::default()
    });
    let adapter = pollster::block_on(instance.request_adapter(&Default::default()))
        .expect("no GPU adapter");
    let (device, queue) =
        pollster::block_on(adapter.request_device(&Default::default(), None)).unwrap();

    // Same non-sRGB target as the app, so colours match the real desktop.
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let (w, h) = (args.width, args.height);
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = target.create_view(&Default::default());
    let padded_row = (w * 4).div_ceil(256) * 256;
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: (padded_row * h) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: std::mem::size_of::<Uniforms>() as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: None,
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }],
    });
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &bgl,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: uniforms.as_entire_binding(),
        }],
    });
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: None,
        bind_group_layouts: &[&bgl],
        push_constant_ranges: &[],
    });
    let pipelines: Vec<_> = wallpapers
        .iter()
        .map(|wp| {
            let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(&wp.id),
                source: wgpu::ShaderSource::Wgsl(compose(wp).into()),
            });
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(&wp.id),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some("vs_main"),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some("fs_main"),
                    targets: &[Some(format.into())],
                    compilation_options: Default::default(),
                }),
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                multiview: None,
                cache: None,
            })
        })
        .collect();

    // Renders one wallpaper at local time `t` and returns tightly packed RGBA.
    let render = |idx: usize, t: f32, mouse: [f32; 2]| -> Vec<u8> {
        let u = Uniforms {
            resolution: [w as f32, h as f32],
            mouse,
            // Start a few seconds in so every effect is already "warmed up".
            time: t + 8.0,
            scale: args.scale,
            _pad: [0.0; 2],
        };
        queue.write_buffer(&uniforms, 0, bytemuck::bytes_of(&u));
        let mut enc = device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&pipelines[idx]);
            pass.set_bind_group(0, &bind_group, &[]);
            pass.draw(0..3, 0..1);
        }
        enc.copy_texture_to_buffer(
            target.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &readback,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_row),
                    rows_per_image: Some(h),
                },
            },
            target.size(),
        );
        queue.submit([enc.finish()]);

        let slice = readback.slice(..);
        slice.map_async(wgpu::MapMode::Read, |r| r.unwrap());
        device.poll(wgpu::Maintain::Wait);
        let data = slice.get_mapped_range();
        let mut out = Vec::with_capacity((w * h * 4) as usize);
        for row in data.chunks(padded_row as usize) {
            out.extend_from_slice(&row[..(w * 4) as usize]);
        }
        drop(data);
        readback.unmap();
        for px in out.chunks_mut(4) {
            px[3] = 255;
        }
        out
    };

    let per = (args.seconds * args.fps as f32).round() as usize;
    let fade = (args.fade * args.fps as f32).round() as usize;
    let mut stdout = std::io::stdout().lock();
    for (i, wp) in wallpapers.iter().enumerate() {
        eprintln!("rendering {}", wp.name);
        for f in 0..per {
            let t = f as f32 / args.fps as f32;
            // A slow figure-eight "cursor" so mouse-reactive wallpapers react.
            let g = i as f32 * args.seconds + t;
            let mouse = [0.5 + 0.3 * (g * 0.9).sin(), 0.5 + 0.2 * (g * 1.8).sin()];
            let mut frame = render(i, t, mouse);
            // Crossfade into the next wallpaper (wrapping, so the loop is seamless).
            if f + fade >= per {
                let next = (i + 1) % wallpapers.len();
                let k = (f + fade - per + 1) as f32 / (fade + 1) as f32;
                let k = k * k * (3.0 - 2.0 * k);
                let t_next = t - args.seconds;
                let other = render(next, t_next, mouse);
                for (a, b) in frame.iter_mut().zip(other) {
                    *a = (*a as f32 * (1.0 - k) + b as f32 * k).round() as u8;
                }
            }
            stdout.write_all(&frame).unwrap();
        }
    }
}
