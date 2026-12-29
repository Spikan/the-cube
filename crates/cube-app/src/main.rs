//! Native desktop runner for THE CUBE (`480×270` 16:9 pixel canvas presented via `wgpu` + `winit`
//! with 3-ring selective emissive bloom, twilight contrast, furnace heat shimmer, hit chroma,
//! tear-free `AutoVsync`, 60 Hz fixed accumulator, hybrid MP3 BGM + WAV/YM2612 SFX, and PS5/Xbox gamepad).

mod bindings;
mod dualsense;
mod gamepad;
mod gpu;
mod music;

use std::collections::{HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use bindings::{is_rebindable_key, key_label, KeyBindings, CONTROLS_FILE};
use cube_engine::{btn, CubeGame, GpuLight, InputDevice, InputState, SpriteKey, SCREEN_H, SCREEN_W};
use gamepad::GamepadManager;
use gpu::GpuPresenter;
use music::MusicPlayer;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Fullscreen, Window, WindowAttributes, WindowId};

const MAX_AUDIO_BUFFER_SAMPLES: usize = 16_384;
const AUDIO_SAMPLE_RATE: u32 = 48_000;
const SAVE_FILE: &str = "the_cube_save.txt";

struct StereoQueueSource {
    buffer: Arc<Mutex<VecDeque<i16>>>,
    local: VecDeque<i16>,
    sample_rate: u32,
    next_is_right: bool,
    prev_l: f32,
    prev_r: f32,
}

impl Iterator for StereoQueueSource {
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.local.is_empty() && !self.next_is_right {
            if let Ok(mut q) = self.buffer.try_lock() {
                let avail_pairs = (q.len() / 2).min(512);
                for _ in 0..avail_pairs * 2 {
                    if let Some(s) = q.pop_front() {
                        self.local.push_back(s);
                    }
                }
            }
        }
        let is_right = self.next_is_right;
        self.next_is_right = !is_right;
        if let Some(s) = self.local.pop_front() {
            let v = s as f32 / 32768.0;
            if is_right {
                self.prev_r = v;
            } else {
                self.prev_l = v;
            }
            Some(v)
        } else if is_right {
            self.prev_r *= 0.992;
            Some(self.prev_r)
        } else {
            self.prev_l *= 0.992;
            Some(self.prev_l)
        }
    }
}

impl rodio::Source for StereoQueueSource {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> u16 {
        2
    }
    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

struct AudioOutput {
    buffer: Arc<Mutex<VecDeque<i16>>>,
    sample_rate: u32,
}

impl AudioOutput {
    fn open(handle: Option<&rodio::OutputStreamHandle>) -> Self {
        let buffer = Arc::new(Mutex::new(VecDeque::from(vec![0i16; 6144])));
        let sample_rate = AUDIO_SAMPLE_RATE;
        if let Some(h) = handle {
            let src = StereoQueueSource {
                buffer: Arc::clone(&buffer),
                local: VecDeque::with_capacity(1024),
                sample_rate,
                next_is_right: false,
                prev_l: 0.0,
                prev_r: 0.0,
            };
            if let Err(e) = h.play_raw(src) {
                eprintln!("Audio warning: failed to attach SFX mixer to rodio stream ({e}).");
            } else {
                println!("Audio: unified rodio stream @ {sample_rate} Hz stereo (BGM + SFX/YM2612)");
            }
        }
        Self {
            buffer,
            sample_rate,
        }
    }

    fn push_stereo(&self, interleaved: &[i16]) {
        let Ok(mut q) = self.buffer.lock() else {
            return;
        };
        if q.len() + interleaved.len() > MAX_AUDIO_BUFFER_SAMPLES {
            let excess = ((q.len() + interleaved.len()) - MAX_AUDIO_BUFFER_SAMPLES + 1) & !1;
            for _ in 0..excess.min(q.len()) {
                q.pop_front();
            }
        }
        for &s in interleaved {
            q.push_back(s);
        }
    }
}

fn read_keyboard(keys: &HashSet<KeyCode>, binds: &KeyBindings) -> (u16, bool, bool) {
    let down = |k: KeyCode| keys.contains(&k);
    let mut m = 0u16;
    if down(KeyCode::ArrowLeft) || down(KeyCode::KeyA) {
        m |= btn::LEFT;
    }
    if down(KeyCode::ArrowRight) || down(KeyCode::KeyD) {
        m |= btn::RIGHT;
    }
    if down(KeyCode::ArrowUp) || down(KeyCode::KeyW) {
        m |= btn::UP;
    }
    if down(KeyCode::ArrowDown) || down(KeyCode::KeyS) {
        m |= btn::DOWN;
    }
    if down(binds.jump) || down(KeyCode::Space) {
        m |= btn::JUMP;
    }
    if down(binds.dash) || down(KeyCode::KeyJ) {
        m |= btn::SLIDE;
    }
    if down(KeyCode::Enter) {
        m |= btn::PAUSE;
    }
    if down(KeyCode::Escape) {
        m |= btn::ESCAPE;
    }
    if down(KeyCode::ShiftLeft) || down(KeyCode::KeyB) {
        m |= btn::CANCEL;
    }
    if down(binds.map) || down(KeyCode::KeyP) {
        m |= btn::MAP;
    }
    let slide = down(KeyCode::KeyK);
    let spikes = down(binds.spikes) || down(KeyCode::KeyQ) || down(KeyCode::KeyE) || down(KeyCode::KeyL);
    if down(KeyCode::KeyF) {
        m |= btn::GADGET;
    }
    (m, slide, spikes)
}

fn load_png_rgba(path: &std::path::Path) -> Option<(usize, usize, Vec<u8>)> {
    let file = std::fs::File::open(path).ok()?;
    let mut decoder = png::Decoder::new(file);
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    let raw = &buf[..info.buffer_size()];
    let (w, h) = (info.width as usize, info.height as usize);
    let rgba = match info.color_type {
        png::ColorType::Rgba => raw.to_vec(),
        png::ColorType::Rgb => {
            let mut out = Vec::with_capacity(w * h * 4);
            for ch in raw.chunks_exact(3) {
                out.extend_from_slice(&[ch[0], ch[1], ch[2], 255]);
            }
            out
        }
        png::ColorType::GrayscaleAlpha => {
            let mut out = Vec::with_capacity(w * h * 4);
            for ch in raw.chunks_exact(2) {
                out.extend_from_slice(&[ch[0], ch[0], ch[0], ch[1]]);
            }
            out
        }
        png::ColorType::Grayscale => {
            let mut out = Vec::with_capacity(w * h * 4);
            for &g in raw {
                out.extend_from_slice(&[g, g, g, 255]);
            }
            out
        }
        _ => return None,
    };
    Some((w, h, rgba))
}

fn resolve_asset_root() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            if dir.join("sfx").exists() || dir.join("levels").exists() {
                return dir.to_path_buf();
            }
            if let Some(parent) = dir.parent().and_then(|p| p.parent()) {
                if parent.join("sfx").exists() || parent.join("levels").exists() {
                    return parent.to_path_buf();
                }
            }
            return dir.to_path_buf();
        }
    }
    PathBuf::from(".")
}

fn load_external_assets(game: &mut CubeGame, root: &std::path::Path) -> (usize, usize, usize, usize) {
    let act = cube_engine::ACT_1;

    let mut rooms_loaded = 0usize;
    if let Ok(json) = std::fs::read_to_string(root.join(act.ldtk_path)) {
        if let Ok(n) = game.load_ldtk_json(&json) {
            rooms_loaded = n;
        }
    }

    let sprite_files: &[(&str, SpriteKey)] = &[
        ("cube", SpriteKey::Cube),
        ("ashton", SpriteKey::Ashton),
        ("merchant", SpriteKey::Merchant),
        ("kiln_warden", SpriteKey::KilnWarden),
        ("ash_husk", SpriteKey::AshHusk),
        ("censer_wisp", SpriteKey::CenserWisp),
        ("shield_acolyte", SpriteKey::ShieldAcolyte),
        ("kiln_brute", SpriteKey::KilnBrute),
        ("kiln_warden_telegraph", SpriteKey::KilnWardenTelegraph),
        ("kiln_warden_leap", SpriteKey::KilnWardenLeap),
        ("kiln_warden_stagger", SpriteKey::KilnWardenStagger),
        ("kiln_warden_swing", SpriteKey::KilnWardenSwing),
        ("bell", SpriteKey::TarnishedBell),
        ("cryo_font", SpriteKey::CryoFont),
        ("tablet", SpriteKey::RuneTablet),
        ("rime_barrier", SpriteKey::RimeBarrier),
        ("urn", SpriteKey::AshUrn),
        ("lever", SpriteKey::GateLever),
        ("pedestal", SpriteKey::Pedestal),
        ("torch", SpriteKey::WallTorch),
        ("uncle_semtex", SpriteKey::UncleSemtex),
        ("purple_justin", SpriteKey::PurpleJustin),
    ];
    let mut sprites_loaded = 0usize;
    for &(stem, key) in sprite_files {
        let grid_spec: Option<(&str, usize, usize)> = match key {
            SpriteKey::Cube => Some(("assets/sprites/cube_sheet.png", 4, 2)),
            SpriteKey::KilnWarden => Some(("assets/sprites/kiln_warden_sheet.png", 4, 6)),
            SpriteKey::ShieldAcolyte => Some(("assets/sprites/shield_acolyte_4f.png", 4, 1)),
            SpriteKey::KilnBrute => Some(("assets/sprites/kiln_brute_sheet.png", 4, 3)),
            SpriteKey::CryoFont => Some(("assets/sprites/cryo_font_8f.png", 8, 1)),
            SpriteKey::GateLever => Some(("assets/sprites/lever_2f.png", 2, 1)),
            _ => None,
        };
        if let Some((grid_path, cols, rows)) = grid_spec {
            if let Some((w, h, rgba)) = load_png_rgba(&root.join(grid_path)) {
                if game.sprites.set_grid_rgba(key, w, h, cols, rows, &rgba) {
                    sprites_loaded += 1;
                    continue;
                }
            }
        }
        let strip4 = root.join(format!("assets/sprites/{stem}_4f.png"));
        if let Some((w, h, rgba)) = load_png_rgba(&strip4) {
            if game.sprites.set_strip_rgba(key, w, h, 4, &rgba) {
                sprites_loaded += 1;
                continue;
            }
        }
        let single = root.join(format!("assets/sprites/{stem}.png"));
        if let Some((w, h, rgba)) = load_png_rgba(&single) {
            if game.sprites.set_rgba(key, w, h, &rgba) {
                sprites_loaded += 1;
            }
        }
    }

    let mut wavs_loaded = 0usize;
    for id in 0..cube_engine::audio::SFX_COUNT as u8 {
        if let Some(kind) = cube_engine::Sfx::from_id(id) {
            if let Some(name) = kind.filename() {
                if let Ok(bytes) = std::fs::read(root.join("sfx").join(name)) {
                    if game.audio.load_sfx_wav(kind, &bytes) {
                        wavs_loaded += 1;
                    }
                }
            }
        }
    }

    let mut dialogue_loaded = 0usize;
    if let Ok(json) = std::fs::read_to_string(root.join(act.dialogue_path)) {
        if let Ok(n) = game.load_dialogue_json(&json) {
            dialogue_loaded = n;
        }
    }

    (rooms_loaded, sprites_loaded, wavs_loaded, dialogue_loaded)
}

fn user_data_dir(fallback: &std::path::Path) -> PathBuf {
    #[cfg(target_os = "windows")]
    let base = std::env::var_os("APPDATA").map(|p| PathBuf::from(p).join("TheCube"));
    #[cfg(target_os = "macos")]
    let base = std::env::var_os("HOME")
        .map(|p| PathBuf::from(p).join("Library/Application Support/TheCube"));
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(|p| PathBuf::from(p).join("the-cube"))
        .or_else(|| {
            std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".local/share/the-cube"))
        });
    if let Some(dir) = base {
        if std::fs::create_dir_all(&dir).is_ok() {
            return dir;
        }
    }
    fallback.to_path_buf()
}

fn write_file_atomic(path: &std::path::Path, data: &str) {
    let tmp = path.with_extension("tmp");
    if std::fs::write(&tmp, data).is_ok() {
        if std::fs::rename(&tmp, path).is_err() {
            let _ = std::fs::write(path, data);
            let _ = std::fs::remove_file(&tmp);
        }
    }
}

struct CubeApp {
    seed: u64,
    save_path: PathBuf,
    controls_path: PathBuf,
    binds: KeyBindings,
    music: MusicPlayer,
    audio: AudioOutput,
    game: CubeGame,
    pads: GamepadManager,
    window: Option<Arc<Window>>,
    gpu: Option<GpuPresenter>,
    gpu_lights: Vec<GpuLight>,
    fullscreen: bool,
    focused: bool,
    muted: bool,
    keys_down: HashSet<KeyCode>,
    mouse_pos: Option<(f32, f32)>,
    mouse_left: bool,
    mouse_right: bool,
    mouse_middle: bool,
    mouse_aim_active: bool,
    start_instant: Instant,
    last_tick: Instant,
    acc: Duration,
    fps_timer: Instant,
    fps_frames: u16,
}

impl CubeApp {
    fn step_and_render(&mut self, event_loop: &ActiveEventLoop) {
        let now = Instant::now();
        let dt = now.saturating_duration_since(self.last_tick).min(Duration::from_millis(50));
        self.last_tick = now;
        self.acc += dt;

        let frame_dur = Duration::from_secs_f64(1.0 / 60.0);
        let mut stepped = false;
        while self.acc >= frame_dur {
            self.acc -= frame_dur;
            stepped = true;
            self.step_sim_tick();
            if self.game.should_quit {
                self.game.flush_save();
                if self.game.take_meta_dirty() {
                    write_file_atomic(&self.save_path, &self.game.export_meta());
                }
                event_loop.exit();
                return;
            }
        }

        if stepped {
            self.fps_frames = self.fps_frames.saturating_add(1);
            if self.fps_timer.elapsed() >= Duration::from_secs(1) {
                self.game.fps_display = self.fps_frames;
                self.fps_frames = 0;
                self.fps_timer = Instant::now();
            }
            self.game.render();
        }

        if let Some(ref mut gpu) = self.gpu {
            self.game.collect_gpu_lights(&mut self.gpu_lights);
            gpu.present(
                &self.game.fb,
                self.start_instant.elapsed().as_secs_f32(),
                self.game.shader_heat(),
                self.game.shader_chroma(),
                self.game.shader_aim_dim(),
                self.game.gpu_ambient_color(),
                self.game.gpu_dialogue_box_y(),
                &self.gpu_lights,
                self.game.gpu_fx_enabled(),
            );
        }
    }

    fn step_sim_tick(&mut self) {
        if self.game.world.menu.pending_reset_controls {
            self.game.world.menu.pending_reset_controls = false;
            self.binds = KeyBindings::default();
            self.binds.save(&self.controls_path);
            self.game.world.menu.key_bind_labels = self.binds.labels();
        }

        let in_menu = self.game.world.mode != cube_engine::Mode::Playing;
        let (kb_mask, kb_slide, kb_spikes) = if self.game.world.menu.rebind_action.is_some() {
            (0, false, false)
        } else {
            read_keyboard(&self.keys_down, &self.binds)
        };
        let pad = if self.focused {
            self.pads.poll()
        } else {
            gamepad::GamepadActions::default()
        };
        let (mut aim_x, mut aim_y) = (pad.aim_x, pad.aim_y);

        let kb_dir_or_action = (kb_mask & (btn::LEFT | btn::RIGHT | btn::UP | btn::DOWN | btn::SLIDE)) != 0
            || kb_slide
            || kb_spikes;
        if (aim_x * aim_x + aim_y * aim_y) >= 0.05 {
            self.mouse_aim_active = false;
        } else if kb_dir_or_action && !self.mouse_left && !self.mouse_right {
            self.mouse_aim_active = false;
        } else if self.mouse_aim_active || self.mouse_left || self.mouse_right {
            if let Some((mx, my)) = self.mouse_pos {
                let dx = mx - self.game.player_screen_x();
                let dy = my - self.game.player_screen_y();
                if dx * dx + dy * dy > 36.0 {
                    aim_x = dx;
                    aim_y = dy;
                }
            }
        }
        self.game.set_analog_aim(aim_x, aim_y);

        if pad.active {
            self.game.set_input_device(if pad.is_playstation {
                InputDevice::PlayStation
            } else {
                InputDevice::Xbox
            });
        } else if kb_mask != 0 || kb_slide || kb_spikes || self.mouse_left || self.mouse_right {
            self.game.set_input_device(InputDevice::KeyboardMouse);
        }

        let input = InputState {
            buttons: kb_mask
                | pad.buttons
                | if self.mouse_middle { btn::CANCEL } else { 0 },
        };
        let play_mouse_slide = !in_menu && self.mouse_left;
        let play_mouse_spikes = !in_menu && self.mouse_right;
        let stereo = self.game.step_frame(
            input,
            kb_slide || play_mouse_slide || pad.slide_held,
            kb_spikes || play_mouse_spikes || pad.spikes_held,
        );
        if !self.muted {
            self.audio.push_stereo(&stereo);
        }
        self.music.update(
            self.game.current_music_track(),
            self.game.world.mode == cube_engine::Mode::Intro,
            self.game.audio.music_enabled && !self.muted,
            self.game.music_volume(),
        );

        if self.game.take_meta_dirty() {
            write_file_atomic(&self.save_path, &self.game.export_meta());
        }
    }
}

impl ApplicationHandler for CubeApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attrs = WindowAttributes::default()
            .with_title("THE CUBE — The Ashen Belfry")
            .with_inner_size(LogicalSize::new((SCREEN_W * 2) as f64, (SCREEN_H * 2) as f64));
        let window = Arc::new(
            event_loop
                .create_window(attrs)
                .expect("Failed to open winit window"),
        );
        window.set_cursor_visible(false);
        let gpu = GpuPresenter::new(Arc::clone(&window), SCREEN_W as u32, SCREEN_H as u32);
        self.game.render();
        self.window = Some(window);
        self.gpu = Some(gpu);
        self.last_tick = Instant::now();
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                self.game.flush_save();
                if self.game.take_meta_dirty() {
                    write_file_atomic(&self.save_path, &self.game.export_meta());
                }
                event_loop.exit();
            }
            WindowEvent::Resized(new_size) => {
                if let Some(ref mut gpu) = self.gpu {
                    gpu.resize(new_size);
                }
            }
            WindowEvent::Focused(f) => {
                self.focused = f;
                if !f {
                    self.keys_down.clear();
                    self.mouse_left = false;
                    self.mouse_right = false;
                    self.mouse_middle = false;
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let PhysicalKey::Code(code) = event.physical_key else {
                    return;
                };
                if event.state == ElementState::Pressed {
                    let is_repeat = event.repeat;
                    self.keys_down.insert(code);
                    if !is_repeat {
                        if let Some(action) = self.game.world.menu.rebind_action {
                            if code == KeyCode::Escape {
                                self.game.cancel_rebind();
                            } else if is_rebindable_key(code) {
                                self.binds.set_action(action, code);
                                self.binds.save(&self.controls_path);
                                self.game.finish_rebind(action, key_label(code).to_string());
                            }
                            return;
                        }
                        let alt_down = self.keys_down.contains(&KeyCode::AltLeft)
                            || self.keys_down.contains(&KeyCode::AltRight);
                        if code == KeyCode::F11 || (alt_down && code == KeyCode::Enter) {
                            self.fullscreen = !self.fullscreen;
                            if let Some(ref win) = self.window {
                                win.set_fullscreen(if self.fullscreen {
                                    Some(Fullscreen::Borderless(None))
                                } else {
                                    None
                                });
                            }
                            return;
                        }
                        if code == KeyCode::KeyM {
                            self.game.audio.music_enabled = !self.game.audio.music_enabled;
                        } else if code == KeyCode::F6 {
                            self.game.audio.stereo_warm = !self.game.audio.stereo_warm;
                        } else if code == KeyCode::F9 {
                            self.muted = !self.muted;
                        }
                        #[cfg(debug_assertions)]
                        {
                            if code == KeyCode::F7 {
                                let shift = self.keys_down.contains(&KeyCode::ShiftLeft)
                                    || self.keys_down.contains(&KeyCode::ShiftRight);
                                self.game.debug_cycle_room(if shift { -1 } else { 1 });
                            } else if code == KeyCode::F8 {
                                self.game.debug_toggle_spikes();
                            } else if code == KeyCode::F9 {
                                self.game.debug_toggle_semtex();
                            } else if code == KeyCode::F10 {
                                self.game.debug_toggle_overlay();
                            }
                        }
                        let ctrl = self.keys_down.contains(&KeyCode::ControlLeft)
                            || self.keys_down.contains(&KeyCode::ControlRight);
                        let shift = self.keys_down.contains(&KeyCode::ShiftLeft)
                            || self.keys_down.contains(&KeyCode::ShiftRight);
                        if ctrl && shift && code == KeyCode::KeyR {
                            let ns = SystemTime::now()
                                .duration_since(UNIX_EPOCH)
                                .map(|d| d.as_nanos() as u64)
                                .unwrap_or(self.seed + 1);
                            self.game.restart(ns, true);
                        }
                    }
                } else {
                    self.keys_down.remove(&code);
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                if let Some(ref gpu) = self.gpu {
                    let (lx, ly) = gpu.window_to_logical(position.x as f32, position.y as f32);
                    let moved = self
                        .mouse_pos
                        .map(|(px, py)| (lx - px).abs() > 0.5 || (ly - py).abs() > 0.5)
                        .unwrap_or(true);
                    self.mouse_pos = Some((lx, ly));
                    if moved {
                        self.game.set_mouse_pos(lx, ly, true);
                        self.mouse_aim_active = true;
                        if self.game.world.mode != cube_engine::Mode::Playing {
                            self.game.mouse_menu_move(lx, ly);
                        }
                    }
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let pressed = state == ElementState::Pressed;
                match button {
                    MouseButton::Left => {
                        if pressed && !self.mouse_left {
                            if let Some((lx, ly)) = self.mouse_pos {
                                self.game.set_mouse_pos(lx, ly, true);
                                if self.game.world.mode != cube_engine::Mode::Playing {
                                    self.game.mouse_menu_click(lx, ly, false);
                                }
                            }
                        }
                        self.mouse_left = pressed;
                    }
                    MouseButton::Right => {
                        if pressed && !self.mouse_right {
                            if let Some((lx, ly)) = self.mouse_pos {
                                self.game.set_mouse_pos(lx, ly, true);
                                if self.game.world.mode != cube_engine::Mode::Playing {
                                    self.game.mouse_menu_click(lx, ly, true);
                                }
                            }
                        }
                        self.mouse_right = pressed;
                    }
                    MouseButton::Middle => {
                        self.mouse_middle = pressed;
                    }
                    _ => {}
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let sy = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / 24.0,
                };
                if sy.abs() > 0.01 {
                    self.game.mouse_scroll(if sy > 0.0 { -1 } else { 1 });
                }
            }
            WindowEvent::RedrawRequested => {
                self.step_and_render(event_loop);
                if let Some(ref win) = self.window {
                    win.request_redraw();
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(ref win) = self.window {
            win.request_redraw();
        }
    }
}

fn main() {
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0xA5B3_1987);

    println!("THE CUBE — The Ashen Belfry [480×270 GPU/wgpu] (seed {seed:016X})");
    println!("  Arrows/WASD/Stick    : Move (Hold Down on slopes/air to Dive-Pump & Glide!)");
    println!("  Z / Space / Cross    : Jump / Momentum Long-Jump / Wall-Kick");
    println!("  Tap/Hold X / L-Click : Unified 360 Bullet-Time Aimed Launch (2 dmg)");
    println!("  Esc / L-Shift / B    : Cancel Aim-Freeze");
    println!("  C / Right-Click      : Toggle Frost Spikes (Hold mode in Settings)");
    println!("  UP                   : Read Stele / Speak / Rest at Cryo Font / Claim Relic");
    println!("  Enter: Pause Menu    | Tab / P: World Map | F11: Fullscreen | M: Music");

    let asset_root = resolve_asset_root();
    let data_dir = user_data_dir(&asset_root);
    let save_path = data_dir.join(SAVE_FILE);
    let legacy_save_path = asset_root.join(SAVE_FILE);
    let music = MusicPlayer::open(&asset_root);
    let audio = AudioOutput::open(music.stream_handle());
    let mut game = CubeGame::new(audio.sample_rate, seed);
    let args: Vec<String> = std::env::args().collect();
    let skip_intro = args.iter().any(|a| a == "--skip-intro");
    let start_room_key = args
        .windows(2)
        .find(|w| w[0] == "--room")
        .map(|w| w[1].as_str());
    let start_x_override = args
        .windows(2)
        .find(|w| w[0] == "--x")
        .and_then(|w| w[1].parse::<f32>().ok())
        .filter(|v| v.is_finite());

    let (r_cnt, s_cnt, w_cnt, d_cnt) = load_external_assets(&mut game, &asset_root);
    println!(
        "Assets: {r_cnt} LDtk rooms, {s_cnt} PNG sprites, {w_cnt} WAV SFX, {d_cnt} dialogue entries, {} MP3 BGM tracks",
        cube_engine::MusicTrack::ALL.len()
    );
    if start_room_key.is_none() {
        if let Ok(saved) = std::fs::read_to_string(&save_path)
            .or_else(|_| std::fs::read_to_string(&legacy_save_path))
        {
            game.load_meta(&saved);
        }
    }

    let controls_path = data_dir.join(CONTROLS_FILE);
    let binds = if controls_path.exists() {
        KeyBindings::load(&controls_path)
    } else {
        KeyBindings::load(&asset_root.join(CONTROLS_FILE))
    };
    game.world.menu.rebind_supported = true;
    game.world.menu.key_bind_labels = binds.labels();

    game.world.mode = if let Some(key) = start_room_key {
        if let Some(idx) = game.room_by_key(key) {
            let (sx, sy) = game.world.rooms[idx]
                .pit_respawn
                .unwrap_or((80.0, (game.world.rooms[idx].h as f32 - 2.0) * 16.0));
            let px = start_x_override.unwrap_or(sx);
            game.enter_room(idx, px, sy, None);
            game.world.fx.fade_alpha = 0;
            game.world.fx.fade_dir = 0;
            if key == "frost_causeway" && start_x_override.is_some() {
                game.world.menu.pending_r00_intro = true;
            }
            cube_engine::Mode::Playing
        } else {
            eprintln!("Warning: unknown --room '{key}', starting normally.");
            cube_engine::Mode::Title
        }
    } else {
        let _ = skip_intro;
        cube_engine::Mode::Title
    };

    let event_loop = EventLoop::new().expect("Failed to create winit EventLoop");
    event_loop.set_control_flow(ControlFlow::Poll);
    let now = Instant::now();
    let mut app = CubeApp {
        seed,
        save_path,
        controls_path,
        binds,
        music,
        audio,
        game,
        pads: GamepadManager::new(),
        window: None,
        gpu: None,
        gpu_lights: Vec::with_capacity(cube_engine::MAX_GPU_LIGHTS),
        fullscreen: false,
        focused: true,
        muted: false,
        keys_down: HashSet::new(),
        mouse_pos: None,
        mouse_left: false,
        mouse_right: false,
        mouse_middle: false,
        mouse_aim_active: false,
        start_instant: now,
        last_tick: now,
        acc: Duration::ZERO,
        fps_timer: now,
        fps_frames: 0,
    };
    event_loop.run_app(&mut app).expect("EventLoop error");
}
