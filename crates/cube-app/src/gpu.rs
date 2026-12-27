//! `wgpu` GPU shader presenter for THE CUBE (`480×270` pixel-art texture -> native-resolution
//! 3-ring selective emissive bloom, twilight filmic contrast, furnace heat shimmer, hit chroma,
//! Bullet-Time frost focus lens, aspect-preserving 16:9 letterbox, and tear-free `AutoVsync`).

use std::sync::Arc;
use winit::dpi::PhysicalSize;
use winit::window::Window;

const WGSL_SHADER: &str = r#"
struct Uniforms {
    tex_size: vec2<f32>,
    time: f32,
    heat: f32,
    chroma: f32,
    aim_dim: f32,
    fx_on: f32,
    _pad: f32,
};

@group(0) @binding(0) var u_tex: texture_2d<f32>;
@group(0) @binding(1) var u_samp: sampler;
@group(0) @binding(2) var<uniform> u: Uniforms;

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) idx: u32) -> VsOut {
    var p = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 3.0, -1.0),
        vec2<f32>(-1.0,  3.0),
    );
    var out: VsOut;
    let xy = p[idx];
    out.pos = vec4<f32>(xy, 0.0, 1.0);
    out.uv = vec2<f32>(xy.x * 0.5 + 0.5, 0.5 - xy.y * 0.5);
    return out;
}

fn emissive(c: vec3<f32>) -> vec3<f32> {
    let mx = max(c.r, max(c.g, c.b));
    let mn = min(c.r, min(c.g, c.b));
    let sat = mx - mn;
    let bright = smoothstep(0.34, 0.88, mx);
    let colored = smoothstep(0.14, 0.44, sat);
    return c * (bright * colored);
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    var uv = in.uv;
    if (u.fx_on < 0.5) {
        return vec4<f32>(textureSample(u_tex, u_samp, uv).rgb, 1.0);
    }

    // Organic rising furnace heat-haze shimmer in fiery zones (masked away from HUD rows).
    let hud_mask = smoothstep(0.11, 0.22, uv.y) * smoothstep(0.96, 0.84, uv.y);
    if (u.heat > 0.01) {
        let w1 = sin(uv.y * 42.0 - u.time * 5.6 + uv.x * 9.0);
        let w2 = cos(uv.y * 78.0 - u.time * 8.4 - uv.x * 15.0) * 0.45;
        uv.x = clamp(uv.x + (w1 + w2) * 0.0026 * u.heat * hud_mask, 0.0, 1.0);
    }

    // Punchy hit-impact radial chromatic aberration on boss slams, Bell staggers & heavy hits.
    var base: vec3<f32>;
    if (u.chroma > 0.02) {
        let dir = (uv - vec2<f32>(0.5, 0.5)) * (0.0135 * u.chroma);
        let r = textureSample(u_tex, u_samp, clamp(uv + dir, vec2<f32>(0.0), vec2<f32>(1.0))).r;
        let g = textureSample(u_tex, u_samp, uv).g;
        let b = textureSample(u_tex, u_samp, clamp(uv - dir, vec2<f32>(0.0), vec2<f32>(1.0))).b;
        base = vec3<f32>(r, g, b);
    } else {
        base = textureSample(u_tex, u_samp, uv).rgb;
    }

    // 3-ring 24-tap wide atmospheric GPU bloom (3px tight core + 9px halo + 19px ambient spill).
    let px = vec2<f32>(1.0, 1.0) / u.tex_size;
    var d8 = array<vec2<f32>, 8>(
        vec2<f32>( 1.0,    0.0),
        vec2<f32>(-1.0,    0.0),
        vec2<f32>( 0.0,    1.0),
        vec2<f32>( 0.0,   -1.0),
        vec2<f32>( 0.707,  0.707),
        vec2<f32>(-0.707,  0.707),
        vec2<f32>( 0.707, -0.707),
        vec2<f32>(-0.707, -0.707),
    );
    var b_tight = vec3<f32>(0.0);
    var b_mid = vec3<f32>(0.0);
    var b_wide = vec3<f32>(0.0);
    for (var i: u32 = 0u; i < 8u; i = i + 1u) {
        let d = d8[i];
        let d_rot = vec2<f32>(d.x * 0.9239 - d.y * 0.3827, d.x * 0.3827 + d.y * 0.9239);
        b_tight += emissive(textureSample(u_tex, u_samp, clamp(uv + d     * px *  3.0, vec2<f32>(0.0), vec2<f32>(1.0))).rgb);
        b_mid   += emissive(textureSample(u_tex, u_samp, clamp(uv + d_rot * px *  9.0, vec2<f32>(0.0), vec2<f32>(1.0))).rgb);
        b_wide  += emissive(textureSample(u_tex, u_samp, clamp(uv + d     * px * 19.0, vec2<f32>(0.0), vec2<f32>(1.0))).rgb);
    }
    let bloom = (b_tight * 0.065 + b_mid * 0.055 + b_wide * 0.048) * (1.0 + u.heat * 0.25);

    // Rich twilight filmic contrast & subtle saturation lift.
    var col = pow(max(base, vec3<f32>(0.0)), vec3<f32>(1.06));
    let lum = dot(col, vec3<f32>(0.299, 0.587, 0.114));
    col = mix(vec3<f32>(lum), col, 1.12);
    // Screen-style soft bloom blend.
    col = vec3<f32>(1.0) - (vec3<f32>(1.0) - clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)))
        * (vec3<f32>(1.0) - clamp(bloom, vec3<f32>(0.0), vec3<f32>(0.85)));

    // Atmospheric edge vignette + Bullet-Time icy focus lens.
    let r_edge = smoothstep(0.32, 0.92, length(in.uv - vec2<f32>(0.5, 0.5)));
    col *= mix(1.0, 0.84, r_edge);
    if (u.aim_dim > 0.01) {
        let frost = col * vec3<f32>(0.76, 0.98, 1.22) + vec3<f32>(0.0, 0.03, 0.07);
        col = mix(col, frost, r_edge * 0.65 * u.aim_dim);
    }
    return vec4<f32>(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
"#;

#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct Uniforms {
    tex_size: [f32; 2],
    time: f32,
    heat: f32,
    chroma: f32,
    aim_dim: f32,
    fx_on: f32,
    _pad: f32,
}

pub struct GpuPresenter {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    pipeline: wgpu::RenderPipeline,
    bind_group: wgpu::BindGroup,
    texture: wgpu::Texture,
    uniform_buf: wgpu::Buffer,
    tex_w: u32,
    tex_h: u32,
    rgba_buf: Vec<u8>,
}

impl GpuPresenter {
    pub fn new(window: Arc<Window>, tex_w: u32, tex_h: u32) -> Self {
        let size = window.inner_size();
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::PRIMARY,
            ..Default::default()
        });
        let surface = instance
            .create_surface(window)
            .expect("Failed to create wgpu surface");
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
        }))
        .expect("Failed to find a compatible GPU adapter");

        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("cube-gpu-device"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::downlevel_webgl2_defaults(),
            memory_hints: wgpu::MemoryHints::Performance,
            trace: wgpu::Trace::Off,
        }))
        .expect("Failed to create wgpu device");

        let caps = surface.get_capabilities(&adapter);
        // Prefer non-sRGB surface format so WGSL gamma math matches WebGL2 1:1.
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| !f.is_srgb())
            .unwrap_or(caps.formats[0]);

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::AutoVsync,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);

        let tex_format = if format.is_srgb() {
            wgpu::TextureFormat::Rgba8UnormSrgb
        } else {
            wgpu::TextureFormat::Rgba8Unorm
        };
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("cube-fb-tex"),
            size: wgpu::Extent3d {
                width: tex_w,
                height: tex_h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: tex_format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let tex_view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("cube-nearest-sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            mipmap_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        let uniforms = Uniforms {
            tex_size: [tex_w as f32, tex_h as f32],
            time: 0.0,
            heat: 0.0,
            chroma: 0.0,
            aim_dim: 0.0,
            fx_on: 1.0,
            _pad: 0.0,
        };
        let uniform_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("cube-uniforms"),
            size: std::mem::size_of::<Uniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&uniform_buf, 0, bytemuck::bytes_of(&uniforms));

        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("cube-bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("cube-bg"),
            layout: &bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&tex_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: uniform_buf.as_entire_binding(),
                },
            ],
        });

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("cube-post-shader"),
            source: wgpu::ShaderSource::Wgsl(WGSL_SHADER.into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("cube-pipeline-layout"),
            bind_group_layouts: &[&bind_group_layout],
            push_constant_ranges: &[],
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("cube-post-pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        println!(
            "GPU Presenter: {} ({:?}, {:?}, AutoVsync)",
            adapter.get_info().name,
            adapter.get_info().backend,
            format
        );

        Self {
            surface,
            device,
            queue,
            config,
            pipeline,
            bind_group,
            texture,
            uniform_buf,
            tex_w,
            tex_h,
            rgba_buf: vec![255u8; (tex_w * tex_h * 4) as usize],
        }
    }

    pub fn resize(&mut self, new_size: PhysicalSize<u32>) {
        if new_size.width > 0 && new_size.height > 0 {
            self.config.width = new_size.width;
            self.config.height = new_size.height;
            self.surface.configure(&self.device, &self.config);
        }
    }

    /// Aspect-preserving 16:9 viewport rectangle `(vx, vy, vw, vh)` inside the physical window.
    pub fn viewport_rect(&self) -> (f32, f32, f32, f32) {
        let win_w = self.config.width.max(1) as f32;
        let win_h = self.config.height.max(1) as f32;
        let target_aspect = self.tex_w as f32 / self.tex_h as f32;
        let win_aspect = win_w / win_h;
        if win_aspect > target_aspect {
            let vh = win_h;
            let vw = (vh * target_aspect).round();
            let vx = ((win_w - vw) * 0.5).floor();
            (vx, 0.0, vw, vh)
        } else {
            let vw = win_w;
            let vh = (vw / target_aspect).round();
            let vy = ((win_h - vh) * 0.5).floor();
            (0.0, vy, vw, vh)
        }
    }

    /// Convert physical window cursor coordinates into logical `480×270` coordinates.
    pub fn window_to_logical(&self, wx: f32, wy: f32) -> (f32, f32) {
        let (vx, vy, vw, vh) = self.viewport_rect();
        let lx = ((wx - vx) / vw.max(1.0) * self.tex_w as f32).clamp(0.0, (self.tex_w - 1) as f32);
        let ly = ((wy - vy) / vh.max(1.0) * self.tex_h as f32).clamp(0.0, (self.tex_h - 1) as f32);
        (lx, ly)
    }

    pub fn present(
        &mut self,
        fb: &[u32],
        time_sec: f32,
        heat: f32,
        chroma: f32,
        aim_dim: f32,
        fx_on: bool,
    ) {
        for (i, &px) in fb.iter().enumerate() {
            let o = i * 4;
            if o + 3 < self.rgba_buf.len() {
                self.rgba_buf[o] = ((px >> 16) & 0xFF) as u8;
                self.rgba_buf[o + 1] = ((px >> 8) & 0xFF) as u8;
                self.rgba_buf[o + 2] = (px & 0xFF) as u8;
                self.rgba_buf[o + 3] = 255;
            }
        }
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &self.rgba_buf,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(self.tex_w * 4),
                rows_per_image: Some(self.tex_h),
            },
            wgpu::Extent3d {
                width: self.tex_w,
                height: self.tex_h,
                depth_or_array_layers: 1,
            },
        );
        let uniforms = Uniforms {
            tex_size: [self.tex_w as f32, self.tex_h as f32],
            time: time_sec,
            heat,
            chroma,
            aim_dim,
            fx_on: if fx_on { 1.0 } else { 0.0 },
            _pad: 0.0,
        };
        self.queue
            .write_buffer(&self.uniform_buf, 0, bytemuck::bytes_of(&uniforms));

        let output = match self.surface.get_current_texture() {
            Ok(frame) => frame,
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                self.surface.configure(&self.device, &self.config);
                return;
            }
            Err(_) => return,
        };
        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("cube-encoder"),
            });
        let (vx, vy, vw, vh) = self.viewport_rect();
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("cube-post-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.02,
                            g: 0.012,
                            b: 0.043,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_viewport(vx, vy, vw, vh, 0.0, 1.0);
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bind_group, &[]);
            pass.draw(0..3, 0..1);
        }
        self.queue.submit(std::iter::once(encoder.finish()));
        output.present();
    }
}
