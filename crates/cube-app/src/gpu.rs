//! `wgpu` GPU shader presenter for THE CUBE (`480×270` crisp `Nearest` pixel-art base +
//! true 3-pass separable Gaussian bloom on half-res `240×135` `Linear` ping-pong targets,
//! twilight filmic contrast, furnace heat shimmer, hit chroma, Bullet-Time frost lens,
//! aspect-preserving 16:9 letterbox, and tear-free `AutoVsync`).

use cube_engine::{GpuLight, MAX_GPU_LIGHTS};
use std::sync::Arc;
use winit::dpi::PhysicalSize;
use winit::window::Window;

const WGSL_BLOOM: &str = r#"
struct BlurParams {
    dir: vec2<f32>,
    tex_size: vec2<f32>,
};

@group(0) @binding(0) var u_src: texture_2d<f32>;
@group(0) @binding(1) var u_samp: sampler;
@group(0) @binding(2) var<uniform> p: BlurParams;

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) idx: u32) -> VsOut {
    var verts = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 3.0, -1.0),
        vec2<f32>(-1.0,  3.0),
    );
    var out: VsOut;
    let xy = verts[idx];
    out.pos = vec4<f32>(xy, 0.0, 1.0);
    out.uv = vec2<f32>(xy.x * 0.5 + 0.5, 0.5 - xy.y * 0.5);
    return out;
}

@fragment
fn fs_extract(in: VsOut) -> @location(0) vec4<f32> {
    let c = textureSample(u_src, u_samp, in.uv).rgb;
    let mx = max(c.r, max(c.g, c.b));
    let mn = min(c.r, min(c.g, c.b));
    let sat = mx - mn;
    // Extract saturated bright cyan ice, torches, fireballs, stained glass & furnace vents
    // while keeping dark stone and pure white HUD text un-bloomed.
    let bright = smoothstep(0.38, 0.90, mx);
    let colored = smoothstep(0.16, 0.48, sat);
    return vec4<f32>(c * (bright * colored), 1.0);
}

@fragment
fn fs_blur(in: VsOut) -> @location(0) vec4<f32> {
    let step_uv = p.dir / p.tex_size;
    // Smooth 9-tap separable Gaussian (with hardware linear filtering -> silky 17-tap kernel!).
    var sum = textureSample(u_src, u_samp, in.uv).rgb * 0.227027;
    sum += textureSample(u_src, u_samp, clamp(in.uv + step_uv * 1.3846, vec2<f32>(0.0), vec2<f32>(1.0))).rgb * 0.194595;
    sum += textureSample(u_src, u_samp, clamp(in.uv - step_uv * 1.3846, vec2<f32>(0.0), vec2<f32>(1.0))).rgb * 0.194595;
    sum += textureSample(u_src, u_samp, clamp(in.uv + step_uv * 3.2308, vec2<f32>(0.0), vec2<f32>(1.0))).rgb * 0.121622;
    sum += textureSample(u_src, u_samp, clamp(in.uv - step_uv * 3.2308, vec2<f32>(0.0), vec2<f32>(1.0))).rgb * 0.121622;
    sum += textureSample(u_src, u_samp, clamp(in.uv + step_uv * 5.1500, vec2<f32>(0.0), vec2<f32>(1.0))).rgb * 0.070270;
    sum += textureSample(u_src, u_samp, clamp(in.uv - step_uv * 5.1500, vec2<f32>(0.0), vec2<f32>(1.0))).rgb * 0.070270;
    return vec4<f32>(sum, 1.0);
}
"#;

const WGSL_COMPOSITE: &str = r#"
struct LightEntry {
    pos_rad: vec4<f32>,   // (uv.x, uv.y, radius_px, intensity)
    col_pad: vec4<f32>,   // (r, g, b, 0)
};

struct Uniforms {
    tex_size: vec2<f32>,
    time: f32,
    heat: f32,
    chroma: f32,
    aim_dim: f32,
    fx_on: f32,
    light_count: f32,
    ambient: vec4<f32>,
    lights: array<LightEntry, 48>,
};

@group(0) @binding(0) var u_tex: texture_2d<f32>;
@group(0) @binding(1) var u_nearest: sampler;
@group(0) @binding(2) var u_bloom: texture_2d<f32>;
@group(0) @binding(3) var u_linear: sampler;
@group(0) @binding(4) var<uniform> u: Uniforms;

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

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    var uv = in.uv;
    if (u.fx_on < 0.5) {
        return vec4<f32>(textureSample(u_tex, u_nearest, uv).rgb, 1.0);
    }

    // Gentle rising furnace heat-haze shimmer in fiery zones (masked away from HUD & toned down so pixel rows stay clean).
    let heat_mask = smoothstep(0.22, 0.72, uv.y) * smoothstep(0.98, 0.88, uv.y);
    if (u.heat > 0.01) {
        let w1 = sin(uv.y * 24.0 - u.time * 3.4 + uv.x * 6.0);
        let w2 = cos(uv.y * 44.0 - u.time * 5.2 - uv.x * 9.0) * 0.30;
        uv.x = clamp(uv.x + (w1 + w2) * 0.00075 * u.heat * heat_mask, 0.0, 1.0);
    }

    // Punchy hit-impact radial chromatic aberration on boss slams, Bell staggers & heavy hits.
    var base: vec3<f32>;
    if (u.chroma > 0.02) {
        let dir = (uv - vec2<f32>(0.5, 0.5)) * (0.012 * u.chroma);
        let r = textureSample(u_tex, u_nearest, clamp(uv + dir, vec2<f32>(0.0), vec2<f32>(1.0))).r;
        let g = textureSample(u_tex, u_nearest, uv).g;
        let b = textureSample(u_tex, u_nearest, clamp(uv - dir, vec2<f32>(0.0), vec2<f32>(1.0))).b;
        base = vec3<f32>(r, g, b);
    } else {
        base = textureSample(u_tex, u_nearest, uv).rgb;
    }

    let bloom = textureSample(u_bloom, u_linear, uv).rgb * (0.78 + u.heat * 0.22);

    // Dynamic 2D point-light accumulation (circular in 480×270 pixel space!).
    // Smoothly feather top-left/top-right HUD corners (zero hard rectangular seam!)
    // and protect ONLY the exact dialogue box when dialogue is open (`u.ambient.w > 0.01`).
    let tl_hud = (1.0 - smoothstep(0.18, 0.27, in.uv.x)) * (1.0 - smoothstep(0.08, 0.16, in.uv.y));
    let tr_hud = smoothstep(0.81, 0.87, in.uv.x) * (1.0 - smoothstep(0.12, 0.21, in.uv.y));
    var hud_keep = max(tl_hud, tr_hud);
    let dlg_y = u.ambient.w;
    if (dlg_y > 0.01) {
        if (in.uv.x >= 0.056 && in.uv.x <= 0.944 && in.uv.y >= dlg_y && in.uv.y <= dlg_y + 0.182) {
            hud_keep = 1.0;
        }
    }
    var light_acc = u.ambient.rgb;
    var air_scatter = vec3<f32>(0.0);
    let n_lights = min(u32(u.light_count + 0.5), 48u);
    for (var i: u32 = 0u; i < n_lights; i = i + 1u) {
        let l = u.lights[i];
        let delta = (uv - l.pos_rad.xy) * u.tex_size;
        let dist = length(delta);
        let rad = max(l.pos_rad.z, 1.0);
        if (dist < rad) {
            let t = 1.0 - dist / rad;
            let atten = t * t * l.pos_rad.w;
            let lc = l.col_pad.rgb * atten;
            light_acc += lc;
            air_scatter += lc * 0.045;
        }
    }
    // Preserve emissive self-lit colors (Cube, fireballs, torches) while shading stone & walls!
    let mx = max(base.r, max(base.g, base.b));
    let mn = min(base.r, min(base.g, base.b));
    let self_lit = smoothstep(0.52, 0.92, mx) * smoothstep(0.18, 0.50, mx - mn);
    let eff_light = mix(min(light_acc, vec3<f32>(1.65)), max(light_acc, vec3<f32>(1.0)), self_lit);
    let lit = mix(base * eff_light + air_scatter, base, hud_keep);

    // Rich twilight filmic contrast & subtle saturation lift.
    var col = pow(max(lit, vec3<f32>(0.0)), vec3<f32>(1.04));
    let lum = dot(col, vec3<f32>(0.299, 0.587, 0.114));
    col = mix(vec3<f32>(lum), col, 1.08);
    // Screen-style soft bloom blend: velvety continuous glow with zero sprite duplication!
    col = vec3<f32>(1.0) - (vec3<f32>(1.0) - clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)))
        * (vec3<f32>(1.0) - clamp(bloom, vec3<f32>(0.0), vec3<f32>(0.78)));

    // Atmospheric edge vignette + Bullet-Time icy focus lens.
    let r_edge = smoothstep(0.34, 0.94, length(in.uv - vec2<f32>(0.5, 0.5)));
    col *= mix(1.0, 0.86, r_edge);
    if (u.aim_dim > 0.01) {
        let frost = col * vec3<f32>(0.76, 0.98, 1.22) + vec3<f32>(0.0, 0.03, 0.07);
        col = mix(col, frost, r_edge * 0.65 * u.aim_dim);
    }
    return vec4<f32>(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
"#;

#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct BlurParams {
    dir: [f32; 2],
    tex_size: [f32; 2],
}

#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct LightEntry {
    pos_rad: [f32; 4],
    col_pad: [f32; 4],
}

#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct Uniforms {
    tex_size: [f32; 2],
    time: f32,
    heat: f32,
    chroma: f32,
    aim_dim: f32,
    fx_on: f32,
    light_count: f32,
    ambient: [f32; 4],
    lights: [LightEntry; MAX_GPU_LIGHTS],
}

pub struct GpuPresenter {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    extract_pipeline: wgpu::RenderPipeline,
    blur_pipeline: wgpu::RenderPipeline,
    composite_pipeline: wgpu::RenderPipeline,
    extract_bg: wgpu::BindGroup,
    blur_h_bg: wgpu::BindGroup,
    blur_v_bg: wgpu::BindGroup,
    composite_bg: wgpu::BindGroup,
    texture: wgpu::Texture,
    bloom_a_view: wgpu::TextureView,
    bloom_b_view: wgpu::TextureView,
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

        // Half-res (240×135) ping-pong textures for silky separable Gaussian bloom.
        let bw = (tex_w / 2).max(1);
        let bh = (tex_h / 2).max(1);
        let mk_bloom_tex = |label: &str| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d {
                    width: bw,
                    height: bh,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING
                    | wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            })
        };
        let bloom_a = mk_bloom_tex("cube-bloom-a");
        let bloom_b = mk_bloom_tex("cube-bloom-b");
        let bloom_a_view = bloom_a.create_view(&wgpu::TextureViewDescriptor::default());
        let bloom_b_view = bloom_b.create_view(&wgpu::TextureViewDescriptor::default());

        let nearest_samp = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("cube-nearest-sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            mipmap_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });
        let linear_samp = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("cube-linear-sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        let mk_blur_buf = |label: &str, dir: [f32; 2]| {
            let p = BlurParams {
                dir,
                tex_size: [bw as f32, bh as f32],
            };
            let buf = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: std::mem::size_of::<BlurParams>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            queue.write_buffer(&buf, 0, bytemuck::bytes_of(&p));
            buf
        };
        let blur_h_buf = mk_blur_buf("cube-blur-h", [1.0, 0.0]);
        let blur_v_buf = mk_blur_buf("cube-blur-v", [0.0, 1.0]);

        let uniforms = Uniforms {
            tex_size: [tex_w as f32, tex_h as f32],
            time: 0.0,
            heat: 0.0,
            chroma: 0.0,
            aim_dim: 0.0,
            fx_on: 1.0,
            light_count: 0.0,
            ambient: [1.0, 1.0, 1.0, 1.0],
            lights: [LightEntry {
                pos_rad: [0.0; 4],
                col_pad: [0.0; 4],
            }; MAX_GPU_LIGHTS],
        };
        let uniform_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("cube-uniforms"),
            size: std::mem::size_of::<Uniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&uniform_buf, 0, bytemuck::bytes_of(&uniforms));

        let bloom_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("cube-bloom-bgl"),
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
        let mk_bloom_bg = |label: &str, view: &wgpu::TextureView, buf: &wgpu::Buffer| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some(label),
                layout: &bloom_bgl,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&linear_samp),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: buf.as_entire_binding(),
                    },
                ],
            })
        };
        let extract_bg = mk_bloom_bg("cube-extract-bg", &tex_view, &blur_h_buf);
        let blur_h_bg = mk_bloom_bg("cube-blur-h-bg", &bloom_a_view, &blur_h_buf);
        let blur_v_bg = mk_bloom_bg("cube-blur-v-bg", &bloom_b_view, &blur_v_buf);

        let bloom_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("cube-bloom-shader"),
            source: wgpu::ShaderSource::Wgsl(WGSL_BLOOM.into()),
        });
        let bloom_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("cube-bloom-pl"),
            bind_group_layouts: &[&bloom_bgl],
            push_constant_ranges: &[],
        });
        let mk_bloom_pipe = |label: &str, fs_entry: &str| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&bloom_pl),
                vertex: wgpu::VertexState {
                    module: &bloom_shader,
                    entry_point: Some("vs_main"),
                    buffers: &[],
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &bloom_shader,
                    entry_point: Some(fs_entry),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: wgpu::TextureFormat::Rgba8Unorm,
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
            })
        };
        let extract_pipeline = mk_bloom_pipe("cube-extract-pipe", "fs_extract");
        let blur_pipeline = mk_bloom_pipe("cube-blur-pipe", "fs_blur");

        let comp_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("cube-comp-bgl"),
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
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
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
        let composite_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("cube-comp-bg"),
            layout: &comp_bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&tex_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&nearest_samp),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&bloom_a_view),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(&linear_samp),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: uniform_buf.as_entire_binding(),
                },
            ],
        });

        let comp_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("cube-comp-shader"),
            source: wgpu::ShaderSource::Wgsl(WGSL_COMPOSITE.into()),
        });
        let comp_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("cube-comp-pl"),
            bind_group_layouts: &[&comp_bgl],
            push_constant_ranges: &[],
        });
        let composite_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("cube-comp-pipe"),
            layout: Some(&comp_pl),
            vertex: wgpu::VertexState {
                module: &comp_shader,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &comp_shader,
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
            "GPU Presenter: {} ({:?}, {:?}, AutoVsync, Separable Gaussian Bloom)",
            adapter.get_info().name,
            adapter.get_info().backend,
            format
        );

        Self {
            surface,
            device,
            queue,
            config,
            extract_pipeline,
            blur_pipeline,
            composite_pipeline,
            extract_bg,
            blur_h_bg,
            blur_v_bg,
            composite_bg,
            texture,
            bloom_a_view,
            bloom_b_view,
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

    #[allow(clippy::too_many_arguments)]
    pub fn present(
        &mut self,
        fb: &[u32],
        time_sec: f32,
        heat: f32,
        chroma: f32,
        aim_dim: f32,
        ambient: [f32; 3],
        dialogue_y: f32,
        lights: &[GpuLight],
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
        let n_lights = lights.len().min(MAX_GPU_LIGHTS);
        let mut packed = [LightEntry {
            pos_rad: [0.0; 4],
            col_pad: [0.0; 4],
        }; MAX_GPU_LIGHTS];
        for (i, l) in lights.iter().take(n_lights).enumerate() {
            packed[i] = LightEntry {
                pos_rad: [l.x, l.y, l.radius, l.intensity],
                col_pad: [l.r, l.g, l.b, 0.0],
            };
        }
        let uniforms = Uniforms {
            tex_size: [self.tex_w as f32, self.tex_h as f32],
            time: time_sec,
            heat,
            chroma,
            aim_dim,
            fx_on: if fx_on { 1.0 } else { 0.0 },
            light_count: n_lights as f32,
            ambient: [ambient[0], ambient[1], ambient[2], dialogue_y],
            lights: packed,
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

        if fx_on {
            // Pass 1: Extract emissive pixels into half-res bloom_a (240×135)
            {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("cube-bloom-extract"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &self.bloom_a_view,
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
                pass.set_pipeline(&self.extract_pipeline);
                pass.set_bind_group(0, &self.extract_bg, &[]);
                pass.draw(0..3, 0..1);
            }
            // Pass 2: Horizontal Gaussian blur (bloom_a -> bloom_b)
            {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("cube-bloom-blur-h"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &self.bloom_b_view,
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
                pass.set_pipeline(&self.blur_pipeline);
                pass.set_bind_group(0, &self.blur_h_bg, &[]);
                pass.draw(0..3, 0..1);
            }
            // Pass 3: Vertical Gaussian blur (bloom_b -> bloom_a)
            {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("cube-bloom-blur-v"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &self.bloom_a_view,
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
                pass.set_pipeline(&self.blur_pipeline);
                pass.set_bind_group(0, &self.blur_v_bg, &[]);
                pass.draw(0..3, 0..1);
            }
        }

        // Pass 4: Composite crisp 480×270 pixel art + silky linear bloom + heat/chroma onto 16:9 viewport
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
            pass.set_pipeline(&self.composite_pipeline);
            pass.set_bind_group(0, &self.composite_bg, &[]);
            pass.draw(0..3, 0..1);
        }
        self.queue.submit(std::iter::once(encoder.finish()));
        output.present();
    }
}
