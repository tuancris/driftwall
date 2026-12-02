//! Minimal wgpu renderer: one full-screen triangle, one fragment shader.

use crate::library::{compose, Wallpaper};

/// Uniform block shared with `prelude.wgsl`. Keep the layout in sync.
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Uniforms {
    resolution: [f32; 2],
    mouse: [f32; 2],
    time: f32,
    scale: f32,
    _pad: [f32; 2],
}

/// Per-frame values supplied by the app.
#[derive(Debug, Clone, Copy)]
pub struct FrameInput {
    /// Seconds since the wallpaper started (pauses are excluded).
    pub time: f32,
    /// Cursor position normalised to `0..1`, origin at the bottom-left.
    pub mouse: [f32; 2],
}

/// GPU objects shared by every monitor.
pub struct Gpu {
    pub adapter: wgpu::Adapter,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
}

impl Gpu {
    pub fn create_instance() -> wgpu::Instance {
        wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::PRIMARY,
            ..Default::default()
        })
    }

    /// Picks a low-power adapter that can present to `surface`.
    ///
    /// Wallpapers are cheap shaders, so the integrated GPU is preferred to keep
    /// laptops cool and save battery.
    pub fn new(instance: &wgpu::Instance, surface: &wgpu::Surface<'_>) -> Result<Self, String> {
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            compatible_surface: Some(surface),
            force_fallback_adapter: false,
        }))
        .ok_or("no compatible GPU adapter found")?;

        log::info!("GPU: {:?}", adapter.get_info());

        let (device, queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: Some("driftwall"),
                required_features: wgpu::Features::empty(),
                required_limits:
                    wgpu::Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits()),
                memory_hints: wgpu::MemoryHints::MemoryUsage,
            },
            None,
        ))
        .map_err(|e| e.to_string())?;

        Ok(Self {
            adapter,
            device,
            queue,
        })
    }
}

/// A presentable surface (one per monitor) plus the pipeline drawing into it.
pub struct WallpaperSurface {
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    pipeline: Option<wgpu::RenderPipeline>,
    layout: wgpu::PipelineLayout,
    uniforms: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    /// Ratio of shader pixels to window pixels (≤ 1 renders at lower resolution).
    render_scale: f32,
}

impl WallpaperSurface {
    /// `width`/`height` are the window size in physical pixels.
    pub fn new(
        gpu: &Gpu,
        surface: wgpu::Surface<'static>,
        width: u32,
        height: u32,
        render_scale: f32,
    ) -> Self {
        let caps = surface.get_capabilities(&gpu.adapter);
        // Shaders are authored for a non-sRGB target (like WebGL / Shadertoy).
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| !f.is_srgb())
            .unwrap_or(caps.formats[0]);
        let present_mode = if caps.present_modes.contains(&wgpu::PresentMode::Fifo) {
            wgpu::PresentMode::Fifo
        } else {
            caps.present_modes[0]
        };
        let alpha_mode = caps.alpha_modes[0];

        let render_scale = render_scale.clamp(0.1, 1.0);
        let (w, h) = scaled(width, height, render_scale);
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: w,
            height: h,
            present_mode,
            alpha_mode,
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&gpu.device, &config);

        let bgl = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("uniforms"),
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
        let layout = gpu
            .device
            .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("wallpaper"),
                bind_group_layouts: &[&bgl],
                push_constant_ranges: &[],
            });
        let uniforms = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("uniforms"),
            size: std::mem::size_of::<Uniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind_group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("uniforms"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniforms.as_entire_binding(),
            }],
        });

        Self {
            surface,
            config,
            pipeline: None,
            layout,
            uniforms,
            bind_group,
            render_scale,
        }
    }

    /// Compiles `wallpaper` and makes it the active pipeline.
    ///
    /// On a shader error the previous pipeline is kept and the error message is
    /// returned, so a broken user shader never crashes the app.
    pub fn set_wallpaper(&mut self, gpu: &Gpu, wallpaper: &Wallpaper) -> Result<(), String> {
        let device = &gpu.device;
        device.push_error_scope(wgpu::ErrorFilter::Validation);

        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some(&wallpaper.id),
            source: wgpu::ShaderSource::Wgsl(compose(wallpaper).into()),
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(&wallpaper.id),
            layout: Some(&self.layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: self.config.format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        if let Some(err) = pollster::block_on(device.pop_error_scope()) {
            return Err(format!(
                "shader '{}' failed to compile:\n{err}",
                wallpaper.name
            ));
        }
        self.pipeline = Some(pipeline);
        Ok(())
    }

    /// Call when the window size (physical pixels) changes.
    pub fn resize(&mut self, gpu: &Gpu, width: u32, height: u32) {
        let (w, h) = scaled(width, height, self.render_scale);
        if (w, h) == (self.config.width, self.config.height) {
            return;
        }
        self.config.width = w;
        self.config.height = h;
        self.surface.configure(&gpu.device, &self.config);
    }

    /// Renders and presents one frame.
    pub fn render(&mut self, gpu: &Gpu, input: FrameInput, window_scale_factor: f32) {
        let Some(pipeline) = &self.pipeline else {
            return;
        };

        let frame = match self.surface.get_current_texture() {
            Ok(frame) => frame,
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                self.surface.configure(&gpu.device, &self.config);
                return;
            }
            Err(e) => {
                log::warn!("skipping frame: {e}");
                return;
            }
        };

        let uniforms = Uniforms {
            resolution: [self.config.width as f32, self.config.height as f32],
            mouse: input.mouse,
            time: input.time,
            // Shader pixels per logical point; lets shaders size details consistently.
            scale: (window_scale_factor * self.render_scale).max(0.1),
            _pad: [0.0; 2],
        };
        gpu.queue
            .write_buffer(&self.uniforms, 0, bytemuck::bytes_of(&uniforms));

        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("wallpaper"),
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
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &self.bind_group, &[]);
            pass.draw(0..3, 0..1);
        }
        gpu.queue.submit([encoder.finish()]);
        frame.present();
    }
}

fn scaled(width: u32, height: u32, scale: f32) -> (u32, u32) {
    (
        ((width as f32 * scale).round() as u32).max(1),
        ((height as f32 * scale).round() as u32).max(1),
    )
}
