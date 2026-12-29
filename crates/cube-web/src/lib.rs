//! Zero-dependency WebAssembly bridge for THE CUBE (`480×270` pixel canvas, GitHub Pages / mobile).

use std::cell::RefCell;

use cube_engine::{
    CubeGame, GpuLight, InputDevice, InputState, MusicTrack, Sfx, SpriteKey, BGM_MASTER_GAIN,
    MAX_GPU_LIGHTS, SCREEN_H, SCREEN_W,
};

struct WebState {
    game: CubeGame,
    rgba: Vec<u8>,
    audio_l: Vec<f32>,
    audio_r: Vec<f32>,
    meta_buf: Vec<u8>,
    sfx_buf: Vec<u8>,
    sprite_buf: Vec<u8>,
    lights_tmp: Vec<GpuLight>,
    /// Packed `[ambient_r, ambient_g, ambient_b, count, (x, y, rad, int, r, g, b, 0) * 48]`
    light_f32: Vec<f32>,
}

thread_local! {
    static STATE: RefCell<Option<WebState>> = const { RefCell::new(None) };
}

fn fill_rgba(src: &[u32], dst: &mut [u8]) {
    for (i, &px) in src.iter().enumerate() {
        let o = i * 4;
        dst[o] = ((px >> 16) & 0xFF) as u8;
        dst[o + 1] = ((px >> 8) & 0xFF) as u8;
        dst[o + 2] = (px & 0xFF) as u8;
        dst[o + 3] = 255;
    }
}

fn fill_audio(stereo: &[i16], left: &mut Vec<f32>, right: &mut Vec<f32>) {
    let pairs = stereo.len() / 2;
    left.clear();
    right.clear();
    left.reserve(pairs);
    right.reserve(pairs);
    for i in 0..pairs {
        left.push(stereo[i * 2] as f32 / 32768.0);
        right.push(stereo[i * 2 + 1] as f32 / 32768.0);
    }
}

#[no_mangle]
pub extern "C" fn screen_w() -> u32 {
    SCREEN_W as u32
}

#[no_mangle]
pub extern "C" fn screen_h() -> u32 {
    SCREEN_H as u32
}

#[no_mangle]
pub extern "C" fn init(seed_lo: u32, seed_hi: u32, sample_rate: u32) {
    let seed = (seed_lo as u64) | ((seed_hi as u64) << 32);
    let mut game = CubeGame::new(sample_rate.max(8000), seed);
    game.world.mode = cube_engine::Mode::Title;
    game.render();
    let mut rgba = vec![0u8; SCREEN_W * SCREEN_H * 4];
    fill_rgba(&game.fb, &mut rgba);
    STATE.with(|s| {
        *s.borrow_mut() = Some(WebState {
            game,
            rgba,
            audio_l: Vec::with_capacity(1024),
            audio_r: Vec::with_capacity(1024),
            meta_buf: Vec::with_capacity(128),
            sfx_buf: Vec::new(),
            sprite_buf: Vec::new(),
            lights_tmp: Vec::with_capacity(MAX_GPU_LIGHTS),
            light_f32: vec![0.0; 4 + MAX_GPU_LIGHTS * 8],
        });
    });
}

#[no_mangle]
pub extern "C" fn restart(seed_lo: u32, seed_hi: u32) {
    let seed = (seed_lo as u64) | ((seed_hi as u64) << 32);
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            st.game.restart(seed, true);
            st.game.render();
            fill_rgba(&st.game.fb, &mut st.rgba);
        }
    });
}

#[no_mangle]
pub extern "C" fn player_screen_x() -> f32 {
    STATE.with(|s| {
        s.borrow()
            .as_ref()
            .map(|st| st.game.player_screen_x())
            .unwrap_or(240.0)
    })
}

#[no_mangle]
pub extern "C" fn player_screen_y() -> f32 {
    STATE.with(|s| {
        s.borrow()
            .as_ref()
            .map(|st| st.game.player_screen_y())
            .unwrap_or(135.0)
    })
}

#[no_mangle]
pub extern "C" fn set_aim(ax: f32, ay: f32) {
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            st.game.set_analog_aim(ax, ay);
        }
    });
}

#[no_mangle]
pub extern "C" fn set_sample_rate(sample_rate: u32) {
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            st.game.audio.set_sample_rate(sample_rate.max(8000));
        }
    });
}

#[no_mangle]
pub extern "C" fn set_input_device(id: u8) {
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            st.game.set_input_device(InputDevice::from_id(id));
        }
    });
}

#[no_mangle]
pub extern "C" fn set_mouse_pos(sx: f32, sy: f32, visible: u8) {
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            st.game.set_mouse_pos(sx, sy, visible != 0);
        }
    });
}

#[no_mangle]
pub extern "C" fn mouse_scroll(dy: i32) {
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            st.game.mouse_scroll(if dy < 0 { -1 } else if dy > 0 { 1 } else { 0 });
        }
    });
}

#[no_mangle]
pub extern "C" fn mouse_menu_move(sx: f32, sy: f32) {
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            st.game.mouse_menu_move(sx, sy);
        }
    });
}

#[no_mangle]
pub extern "C" fn mouse_menu_click(sx: f32, sy: f32, right_click: u8) {
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            st.game.mouse_menu_click(sx, sy, right_click != 0);
        }
    });
}

#[no_mangle]
pub extern "C" fn is_in_menu() -> u32 {
    STATE.with(|s| {
        s.borrow()
            .as_ref()
            .map(|st| if st.game.world.mode != cube_engine::Mode::Playing { 1 } else { 0 })
            .unwrap_or(0)
    })
}

#[no_mangle]
pub extern "C" fn shader_heat() -> f32 {
    STATE.with(|s| s.borrow().as_ref().map(|st| st.game.shader_heat()).unwrap_or(0.0))
}

#[no_mangle]
pub extern "C" fn shader_chroma() -> f32 {
    STATE.with(|s| s.borrow().as_ref().map(|st| st.game.shader_chroma()).unwrap_or(0.0))
}

#[no_mangle]
pub extern "C" fn shader_aim_dim() -> f32 {
    STATE.with(|s| s.borrow().as_ref().map(|st| st.game.shader_aim_dim()).unwrap_or(0.0))
}

#[no_mangle]
pub extern "C" fn gpu_dialogue_box_y() -> f32 {
    STATE.with(|s| s.borrow().as_ref().map(|st| st.game.gpu_dialogue_box_y()).unwrap_or(0.0))
}

#[no_mangle]
pub extern "C" fn is_gpu_fx_enabled() -> u32 {
    STATE.with(|s| {
        s.borrow()
            .as_ref()
            .map(|st| if st.game.gpu_fx_enabled() { 1 } else { 0 })
            .unwrap_or(1)
    })
}

#[no_mangle]
pub extern "C" fn set_gpu_fx_enabled(enabled: u8) {
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            if enabled != 0 {
                st.game.meta.named_flags.remove("opt:no_gpu_fx");
            } else {
                st.game.meta.named_flags.insert("opt:no_gpu_fx".to_string());
            }
            st.game.meta_dirty = true;
        }
    });
}

#[no_mangle]
pub extern "C" fn gpu_lights_update() -> u32 {
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            let amb = st.game.gpu_ambient_color();
            st.game.collect_gpu_lights(&mut st.lights_tmp);
            let n = st.lights_tmp.len().min(MAX_GPU_LIGHTS);
            st.light_f32[0] = amb[0];
            st.light_f32[1] = amb[1];
            st.light_f32[2] = amb[2];
            st.light_f32[3] = n as f32;
            for (i, l) in st.lights_tmp.iter().take(n).enumerate() {
                let o = 4 + i * 8;
                st.light_f32[o] = l.x;
                st.light_f32[o + 1] = l.y;
                st.light_f32[o + 2] = l.radius;
                st.light_f32[o + 3] = l.intensity;
                st.light_f32[o + 4] = l.r;
                st.light_f32[o + 5] = l.g;
                st.light_f32[o + 6] = l.b;
                st.light_f32[o + 7] = 0.0;
            }
            return n as u32;
        }
        0
    })
}

#[no_mangle]
pub extern "C" fn gpu_lights_ptr() -> *const f32 {
    STATE.with(|s| {
        s.borrow()
            .as_ref()
            .map(|st| st.light_f32.as_ptr())
            .unwrap_or(std::ptr::null())
    })
}

#[no_mangle]
pub extern "C" fn step(
    buttons_mask: u16,
    slide_held: u8,
    spikes_held: u8,
    _music_enabled: u8,
    stereo_warm: u8,
) {
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            // `audio.music_enabled` is owned by the engine (Settings menu / `set_music_enabled`).
            // Do NOT overwrite it every frame from the web topbar boolean.
            st.game.audio.stereo_warm = stereo_warm != 0;

            let stereo = st.game.step_frame(
                InputState {
                    buttons: buttons_mask,
                },
                slide_held != 0,
                spikes_held != 0,
            );

            fill_audio(&stereo, &mut st.audio_l, &mut st.audio_r);
            st.game.render();
            fill_rgba(&st.game.fb, &mut st.rgba);
        }
    });
}

#[no_mangle]
pub extern "C" fn set_music_enabled(enabled: u8) {
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            st.game.audio.music_enabled = enabled != 0;
        }
    });
}

#[no_mangle]
pub extern "C" fn should_quit() -> u32 {
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            if st.game.should_quit {
                st.game.should_quit = false;
                1
            } else {
                0
            }
        } else {
            0
        }
    })
}

const MAX_META_BYTES: usize = 16 * 1024;

#[no_mangle]
pub extern "C" fn meta_dirty() -> u32 {
    STATE.with(|s| {
        s.borrow()
            .as_ref()
            .map(|st| if st.game.meta_dirty { 1 } else { 0 })
            .unwrap_or(0)
    })
}

#[no_mangle]
pub extern "C" fn meta_dirty_clear() {
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            st.game.meta_dirty = false;
        }
    });
}

#[no_mangle]
pub extern "C" fn meta_export_prepare() -> u32 {
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            let enc = st.game.export_meta();
            if enc.len() > MAX_META_BYTES {
                return 0;
            }
            st.meta_buf.clear();
            st.meta_buf.extend_from_slice(enc.as_bytes());
            st.meta_buf.len() as u32
        } else {
            0
        }
    })
}

#[no_mangle]
pub extern "C" fn flush_save() -> u32 {
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            st.game.flush_save();
            if st.game.meta_dirty { 1 } else { 0 }
        } else {
            0
        }
    })
}

#[no_mangle]
pub extern "C" fn meta_buf_ptr() -> *const u8 {
    STATE.with(|s| {
        s.borrow()
            .as_ref()
            .map(|st| st.meta_buf.as_ptr())
            .unwrap_or(std::ptr::null())
    })
}

#[no_mangle]
pub extern "C" fn meta_import_prepare(len: u32) -> *mut u8 {
    if len == 0 || (len as usize) > MAX_META_BYTES {
        return std::ptr::null_mut();
    }
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            let n = len as usize;
            st.meta_buf.clear();
            st.meta_buf.resize(n, 0);
            st.meta_buf.as_mut_ptr()
        } else {
            std::ptr::null_mut()
        }
    })
}

#[no_mangle]
pub extern "C" fn meta_import_commit() {
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            if let Ok(text) = std::str::from_utf8(&st.meta_buf) {
                let s_owned = text.to_owned();
                st.game.load_meta(&s_owned);
                st.game.render();
                fill_rgba(&st.game.fb, &mut st.rgba);
            }
        }
    });
}

#[no_mangle]
pub extern "C" fn fb_ptr() -> *const u8 {
    STATE.with(|s| {
        s.borrow()
            .as_ref()
            .map(|st| st.rgba.as_ptr())
            .unwrap_or(std::ptr::null())
    })
}

#[no_mangle]
pub extern "C" fn fb_len() -> u32 {
    (SCREEN_W * SCREEN_H * 4) as u32
}

#[no_mangle]
pub extern "C" fn audio_l_ptr() -> *const f32 {
    STATE.with(|s| {
        s.borrow()
            .as_ref()
            .map(|st| st.audio_l.as_ptr())
            .unwrap_or(std::ptr::null())
    })
}

#[no_mangle]
pub extern "C" fn audio_r_ptr() -> *const f32 {
    STATE.with(|s| {
        s.borrow()
            .as_ref()
            .map(|st| st.audio_r.as_ptr())
            .unwrap_or(std::ptr::null())
    })
}

#[no_mangle]
pub extern "C" fn current_music_track_id() -> u8 {
    STATE.with(|s| {
        s.borrow()
            .as_ref()
            .map(|st| st.game.current_music_track().id())
            .unwrap_or(0)
    })
}

#[no_mangle]
pub extern "C" fn is_in_intro() -> u8 {
    STATE.with(|s| {
        s.borrow()
            .as_ref()
            .map(|st| if st.game.world.mode == cube_engine::Mode::Intro { 1 } else { 0 })
            .unwrap_or(0)
    })
}

#[no_mangle]
pub extern "C" fn current_intro_tick() -> u32 {
    STATE.with(|s| {
        s.borrow()
            .as_ref()
            .map(|st| st.game.world.menu.intro_tick as u32)
            .unwrap_or(0)
    })
}

#[no_mangle]
pub extern "C" fn set_fps_display(fps: u16) {
    STATE.with(|s| {
        if let Some(st) = s.borrow_mut().as_mut() {
            st.game.fps_display = fps;
        }
    });
}

#[no_mangle]
pub extern "C" fn is_spikes_unlocked() -> u8 {
    STATE.with(|s| {
        s.borrow()
            .as_ref()
            .map(|st| if st.game.world.progress.spikes_unlocked { 1 } else { 0 })
            .unwrap_or(0)
    })
}

#[no_mangle]
pub extern "C" fn is_gadget_unlocked() -> u8 {
    STATE.with(|s| {
        s.borrow()
            .as_ref()
            .map(|st| {
                if st.game.world.player.gadget != cube_engine::types::GadgetKind::None {
                    1
                } else {
                    0
                }
            })
            .unwrap_or(0)
    })
}

#[no_mangle]
pub extern "C" fn is_music_enabled() -> u8 {
    STATE.with(|s| {
        s.borrow()
            .as_ref()
            .map(|st| if st.game.audio.music_enabled { 1 } else { 0 })
            .unwrap_or(1)
    })
}

#[no_mangle]
pub extern "C" fn current_music_volume() -> f32 {
    STATE.with(|s| {
        s.borrow()
            .as_ref()
            .map(|st| st.game.music_volume())
            .unwrap_or(0.5)
    })
}

#[no_mangle]
pub extern "C" fn music_master_gain() -> f32 {
    BGM_MASTER_GAIN
}

#[no_mangle]
pub extern "C" fn music_track_count() -> u32 {
    MusicTrack::ALL.len() as u32
}

#[no_mangle]
pub extern "C" fn music_track_filename_ptr(id: u8) -> *const u8 {
    MusicTrack::from_id(id)
        .map(|t| t.filename().as_ptr())
        .unwrap_or(std::ptr::null())
}

#[no_mangle]
pub extern "C" fn music_track_filename_len(id: u8) -> u32 {
    MusicTrack::from_id(id)
        .map(|t| t.filename().len() as u32)
        .unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn sfx_filename_ptr(id: u8) -> *const u8 {
    Sfx::from_id(id)
        .and_then(|s| s.filename())
        .map(|f| f.as_ptr())
        .unwrap_or(std::ptr::null())
}

#[no_mangle]
pub extern "C" fn sfx_filename_len(id: u8) -> u32 {
    Sfx::from_id(id)
        .and_then(|s| s.filename())
        .map(|f| f.len() as u32)
        .unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn sfx_upload_prepare(len: u32) -> *mut u8 {
    const MAX_WAV_BYTES: usize = 2 * 1024 * 1024;
    if len == 0 || (len as usize) > MAX_WAV_BYTES {
        return std::ptr::null_mut();
    }
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            let n = len as usize;
            st.sfx_buf.clear();
            st.sfx_buf.resize(n, 0);
            st.sfx_buf.as_mut_ptr()
        } else {
            std::ptr::null_mut()
        }
    })
}

#[no_mangle]
pub extern "C" fn sfx_upload_commit(sfx_id: u8) -> u32 {
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            if let Some(kind) = Sfx::from_id(sfx_id) {
                let bytes = std::mem::take(&mut st.sfx_buf);
                return if st.game.audio.load_sfx_wav(kind, &bytes) { 1 } else { 0 };
            }
        }
        0
    })
}

#[no_mangle]
pub extern "C" fn sprite_upload_prepare(len: u32) -> *mut u8 {
    const MAX_SPRITE_BYTES: usize = 2048 * 2048 * 4;
    if len == 0 || (len as usize) > MAX_SPRITE_BYTES {
        return std::ptr::null_mut();
    }
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            let n = len as usize;
            st.sprite_buf.clear();
            st.sprite_buf.resize(n, 0);
            st.sprite_buf.as_mut_ptr()
        } else {
            std::ptr::null_mut()
        }
    })
}

#[no_mangle]
pub extern "C" fn sprite_upload_commit(slot: u8, w: u32, h: u32, cols: u32, rows: u32) -> u32 {
    let key = match slot {
        0 => SpriteKey::Cube,
        1 => SpriteKey::Ashton,
        2 => SpriteKey::Merchant,
        3 => SpriteKey::KilnWarden,
        4 => SpriteKey::AshHusk,
        5 => SpriteKey::CenserWisp,
        6 => SpriteKey::ShieldAcolyte,
        7 => SpriteKey::KilnBrute,
        8 => SpriteKey::KilnWardenTelegraph,
        9 => SpriteKey::KilnWardenLeap,
        10 => SpriteKey::KilnWardenStagger,
        11 => SpriteKey::KilnWardenSwing,
        12 => SpriteKey::TarnishedBell,
        13 => SpriteKey::CryoFont,
        14 => SpriteKey::RuneTablet,
        15 => SpriteKey::RimeBarrier,
        16 => SpriteKey::AshUrn,
        17 => SpriteKey::GateLever,
        18 => SpriteKey::Pedestal,
        19 => SpriteKey::WallTorch,
        20 => SpriteKey::UncleSemtex,
        21 => SpriteKey::PurpleJustin,
        _ => return 0,
    };
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            let bytes = std::mem::take(&mut st.sprite_buf);
            if st.game.sprites.set_grid_rgba(
                key,
                w as usize,
                h as usize,
                cols.max(1) as usize,
                rows.max(1) as usize,
                &bytes,
            ) {
                return 1;
            }
        }
        0
    })
}

#[no_mangle]
pub extern "C" fn debug_toggle_semtex() -> u8 {
    use cube_engine::types::GadgetKind;
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            let on = st.game.world.player.gadget != GadgetKind::UncleSemtex;
            st.game.world.player.gadget = if on {
                GadgetKind::UncleSemtex
            } else {
                GadgetKind::None
            };
            st.game.world.player.semtex = None;
            st.game.world.fx.banner = Some((
                if on { "DEBUG: UNCLE SEMTEX ON" } else { "DEBUG: UNCLE SEMTEX OFF" }.to_string(),
                if on { "Tap BOMB / F to throw" } else { "Gadget cleared" }.to_string(),
                if on { 0xFF9B42 } else { 0x9DEFFF },
                90,
            ));
            return if on { 1 } else { 0 };
        }
        0
    })
}

#[no_mangle]
pub extern "C" fn debug_toggle_spikes() -> u8 {
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            let on = !st.game.world.progress.spikes_unlocked;
            st.game.world.progress.spikes_unlocked = on;
            st.game.world.fx.banner = Some((
                if on { "DEBUG: FROST SPIKES ON" } else { "DEBUG: FROST SPIKES OFF" }.to_string(),
                "Mobile debug toggle".to_string(),
                if on { 0x57E37A } else { 0x9DEFFF },
                80,
            ));
            return if on { 1 } else { 0 };
        }
        0
    })
}

#[no_mangle]
pub extern "C" fn debug_cycle_room(delta: i32) -> i32 {
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            let len = st.game.world.rooms.len() as i32;
            if len == 0 {
                return -1;
            }
            let cur = st.game.world.cur_room as i32;
            let next = (cur + delta).rem_euclid(len) as usize;
            let (sx, sy) = st.game.world.rooms[next]
                .pit_respawn
                .or_else(|| {
                    st.game.world.rooms[next]
                        .doors
                        .first()
                        .map(|d| st.game.world.rooms[next].entry_spawn(d.side, d.pos))
                })
                .unwrap_or((
                    st.game.world.rooms[next].w as f32 * 8.0,
                    st.game.world.rooms[next].h as f32 * 8.0,
                ));
            st.game.enter_room(next, sx, sy, None);
            st.game.world.fx.fade_alpha = 0;
            st.game.world.fx.fade_dir = 0;
            return next as i32;
        }
        -1
    })
}

#[no_mangle]
pub extern "C" fn audio_len() -> u32 {
    STATE.with(|s| {
        s.borrow()
            .as_ref()
            .map(|st| st.audio_l.len() as u32)
            .unwrap_or(0)
    })
}
