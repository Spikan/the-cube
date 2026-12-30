//! THE CUBE — Act I: The Ashen Belfry simulation core.
//! Pure-collision physics & movement with ZERO legacy wizard code:
//! - Automatic slope momentum + hold `Down` to dive-pump (*Tiny Wings*-style) and glide!
//! - Unified **Frame-1 360° Aim / Launch** (`DASH / SLIDE`: 1-frame flick fires immediately; hold `>= 3f`
//!   for full freeze Bullet-Time aim with slow-mo world, `2 dmg`, bank shots, 1 mid-air launch refreshed
//!   by ground, wall-cling, Tarnished Bells, floor bounces, and Censer Wisps!)
//! - Hold `SPIKES` (`C / Q / Right-Click / L1 / L2`): single-face triangular **Frost Spikes** (`SpikeFace`)
//!   that cling to sheer walls/ceilings, shatter Iron-Rime Barriers, and pierce shields (`+2 dmg`).

mod combat;
pub(crate) mod dialogue;
mod menus;
mod physics;
mod player;
mod persistence;

use crate::audio::{ChiptuneEngine, Sfx};
use crate::font::{RENDER_SCALE, SCREEN_H, SCREEN_W, WORLD_H, WORLD_W};
use crate::gfx::bake_vignette_lut;
use crate::items::{ItemId, Stats};
use crate::png_sheet::SpriteBank;
use crate::rooms::{EnemyKind, RoomKind, RoomTile, TILE};
use crate::save::MetaSave;
use crate::traits::{btn, InputState};
use crate::types::{Enemy, InputDevice, Mode, Particle, Speaker, Transition, WorldState};
use crate::world::DoorSide;

pub(super) const GRAVITY: f32 = 0.36;
pub(super) const MAX_FALL: f32 = 7.4;
pub(super) const JUMP_VEL: f32 = -6.9;
pub(super) const WALK_SPD: f32 = 3.75; // Unified crisp base run speed (no hidden slow/fast mode split)
pub(super) const SKATE_SPD: f32 = 3.75; // Momentum above 3.75 coasts naturally from slopes/dashes/bells
pub(super) const SLIDE_SPD: f32 = 6.4;
pub(super) const SLIDE_FRAMES: u8 = 26;
pub(super) const HALF_W: f32 = 10.0;
pub(super) const CUBE_H: f32 = 24.0;

pub const MAX_GPU_LIGHTS: usize = 48;

/// Screen-space 2D point light emitted by `cube-engine` for dynamic GPU lighting shaders.
#[derive(Debug, Clone, Copy, Default)]
pub struct GpuLight {
    /// Normalized screen UV `(0.0..1.0)` in `480×270`.
    pub x: f32,
    pub y: f32,
    /// Falloff radius in logical pixels.
    pub radius: f32,
    /// Light strength (`0.0..2.0`).
    pub intensity: f32,
    /// RGB color (`0.0..1.0`).
    pub r: f32,
    pub g: f32,
    pub b: f32,
}

pub struct CubeGame {
    pub world: WorldState,
    pub dialogue_bank: dialogue::DialogueBank,
    pub audio: ChiptuneEngine,
    pub sprites: SpriteBank,
    pub meta: MetaSave,
    pub meta_dirty: bool,
    pub should_quit: bool,
    pub fps_display: u16,
    pub fb: Vec<u32>,
    pub(crate) prev_room_fb: Vec<u32>,
    pub(crate) cur_room_fb: Vec<u32>,
    pub(crate) vignette_lut: Vec<u8>,
    pub(crate) transition: Option<Transition>,
    pub(crate) custom_ldtk: Option<String>,
    #[cfg(debug_assertions)]
    pub debug_overlay: bool,
}

impl CubeGame {
    pub fn new(sample_rate: u32, _seed: u64) -> Self {
        let mut g = Self {
            world: Self::init_world(Mode::Title),
            dialogue_bank: dialogue::DialogueBank::from_json(crate::world::ACT_1.embedded_dialogue)
                .expect("embedded dialogue/world.json must be valid JSON"),
            audio: ChiptuneEngine::new(sample_rate),
            sprites: SpriteBank::new(),
            meta: MetaSave::default(),
            meta_dirty: false,
            should_quit: false,
            fps_display: 60,
            fb: vec![0; SCREEN_W * SCREEN_H],
            prev_room_fb: vec![0; SCREEN_W * SCREEN_H],
            cur_room_fb: vec![0; SCREEN_W * SCREEN_H],
            vignette_lut: bake_vignette_lut(162),
            transition: None,
            custom_ldtk: None,
            #[cfg(debug_assertions)]
            debug_overlay: false,
        };
        g.enter_room(0, 74.0, 240.0, None);
        g
    }

    /// Player center X in high-res `960×540` canvas pixels (for 1:1 desktop/web mouse aiming!).
    pub fn screen_shake_enabled(&self) -> bool {
        !self.meta.named_flags.contains("opt:no_shake")
    }

    pub fn show_timer_enabled(&self) -> bool {
        !self.meta.named_flags.contains("opt:hide_timer")
    }

    pub fn scanlines_enabled(&self) -> bool {
        self.meta.named_flags.contains("opt:scanlines")
    }

    pub fn show_fps_enabled(&self) -> bool {
        self.meta.named_flags.contains("opt:show_fps")
    }

    /// Frost Spikes defaults to Toggle; players can opt into Hold mode in Settings.
    pub fn hold_spikes_enabled(&self) -> bool {
        self.meta.named_flags.contains("opt:hold_spikes")
    }

    /// GPU post-processing shaders (bloom, heat shimmer, chroma) default to ON.
    pub fn gpu_fx_enabled(&self) -> bool {
        !self.meta.named_flags.contains("opt:no_gpu_fx")
    }

    pub(super) fn toggle_named_opt(&mut self, key: &str) {
        if !self.meta.named_flags.remove(key) {
            self.meta.named_flags.insert(key.to_string());
        }
        self.meta_dirty = true;
    }

    pub fn player_screen_x(&self) -> f32 {
        (self.world.player.px - self.world.cam_x) * RENDER_SCALE
    }

    /// Player center Y in high-res `960×540` canvas pixels.
    pub fn player_screen_y(&self) -> f32 {
        (self.world.player.py - 12.0 - self.world.cam_y) * RENDER_SCALE
    }

    pub fn set_analog_aim(&mut self, ax: f32, ay: f32) {
        let mag = (ax * ax + ay * ay).sqrt();
        if mag > 0.22 {
            self.world.input.analog_x = ax / mag;
            self.world.input.analog_y = ay / mag;
        } else {
            self.world.input.analog_x = 0.0;
            self.world.input.analog_y = 0.0;
        }
    }

    pub fn set_input_device(&mut self, device: InputDevice) {
        self.world.input.input_device = device;
        if device != InputDevice::KeyboardMouse {
            self.world.input.mouse_visible = false;
        }
    }

    pub fn set_mouse_pos(&mut self, sx: f32, sy: f32, visible: bool) {
        self.world.input.mouse_x = sx.clamp(0.0, (SCREEN_W - 1) as f32);
        self.world.input.mouse_y = sy.clamp(0.0, (SCREEN_H - 1) as f32);
        self.world.input.mouse_visible = visible;
    }

    /// Queue a menu scroll wheel tick (`dy < 0` moves up, `dy > 0` moves down).

    pub(crate) fn room_boss_locked(&self) -> bool {
        let r = &self.world.rooms[self.world.cur_room];
        r.kind == RoomKind::Boss && !r.cleared
    }

    pub(crate) fn is_door_link_closed(&self, door: &crate::world::DoorLink) -> bool {
        door.gate_flag
            .map(|flag_id| {
                1u8.checked_shl(flag_id as u32)
                    .map(|m| (self.world.progress.gates_open & m) == 0)
                    .unwrap_or(false)
            })
            .unwrap_or(false)
    }

    pub(crate) fn is_door_gated_closed(&self, room_idx: usize, side: DoorSide) -> bool {
        self.world.rooms[room_idx]
            .doors
            .iter()
            .any(|d| d.side == side && self.is_door_link_closed(d))
    }

    /// Look up a room's runtime index by its stable `WorldRoom::key`.
    pub fn room_by_key(&self, key: &str) -> Option<usize> {
        self.world.rooms.iter().position(|r| r.key == key)
    }

    pub(super) fn tile_at(&self, tx: i32, ty: i32) -> RoomTile {
        let r = &self.world.rooms[self.world.cur_room];
        if ty >= r.h as i32 {
            return RoomTile::Air;
        }
        if tx < 0 || ty < 0 || tx >= r.w as i32 {
            return RoomTile::Solid;
        }
        r.tiles[ty as usize * r.w + tx as usize]
    }

    pub(super) fn update_camera(&mut self) {
        let r = &self.world.rooms[self.world.cur_room];
        let max_cx = (r.w as f32 * TILE as f32 - WORLD_W).max(0.0);
        let max_cy = (r.h as f32 * TILE as f32 - WORLD_H).max(0.0);
        let (lead_x, lead_y) = if self.world.player.aiming {
            // Generous lookahead along the Bullet-Time Aim vector so landing islands & upper Bells stay framed!
            (
                (self.world.player.aim_dx * 84.0).clamp(-92.0, 92.0),
                (self.world.player.aim_dy * 44.0).clamp(-48.0, 48.0),
            )
        } else {
            let facing_bias = if self.world.player.facing_right { 12.0 } else { -12.0 };
            (
                (self.world.player.vx * 11.0 + facing_bias).clamp(-56.0, 56.0),
                (self.world.player.vy * 4.0).clamp(-20.0, 26.0),
            )
        };
        let target_x = (self.world.player.px + lead_x - WORLD_W * 0.5).clamp(0.0, max_cx);
        let target_y = (self.world.player.py + lead_y - WORLD_H * 0.56).clamp(0.0, max_cy);
        let lerp = if self.world.player.aiming { 0.20 } else { 0.16 };
        self.world.cam_x += (target_x - self.world.cam_x) * lerp;
        self.world.cam_y += (target_y - self.world.cam_y) * lerp;
        self.world.cam_x = self.world.cam_x.clamp(0.0, max_cx);
        self.world.cam_y = self.world.cam_y.clamp(0.0, max_cy);
    }

    pub fn enter_room(
        &mut self,
        room_idx: usize,
        sx: f32,
        sy: f32,
        trans_dir: Option<(i32, i32)>,
    ) {
        if let Some((dx, dy)) = trans_dir {
            self.render_room_into_prev();
            self.transition = Some(Transition { dx, dy, frame: 0 });
        }
        self.world.cur_room = room_idx;
        self.world.player.px = sx;
        self.world.player.py = sy;
        self.world.fx.room_grace = 14;
        self.world.projectiles.clear();
        self.world.pickups.clear();
        self.world.fx.afterimages.clear();
        self.world.fx.shockwaves.clear();
        self.world.fx.frost_marks.clear();
        self.world.fx.dmg_pops.clear();
        self.world.fx.particles.clear();
        self.world.enemies.clear();
        self.world.player.clinging_wall = 0;
        self.world.player.wall_coyote = 0;
        self.world.player.last_wall = 0;
        self.world.player.dash_buf = 0;
        self.world.player.jump_launched = false;
        self.world.player.prism_cd = 0;
        self.world.player.aiming = false;
        self.world.player.aim_lock_pt = None;
        self.reset_chain();
        self.world.player.ang_vel = 0.0;
        self.world.player.last_launch_banked = false;
        self.world.player.melt_carves.clear();
        self.world.player.semtex = None;
        self.world.player.semtex_aiming = false;
        self.world.player.gadget_cd = 0;
        self.world.player.air_launches_left = self.max_air_launches();
        {
            let r = &self.world.rooms[room_idx];
            let max_cx = (r.w as f32 * TILE as f32 - WORLD_W).max(0.0);
            let max_cy = (r.h as f32 * TILE as f32 - WORLD_H).max(0.0);
            self.world.cam_x = (sx - WORLD_W * 0.5).clamp(0.0, max_cx);
            self.world.cam_y = (sy - WORLD_H * 0.56).clamp(0.0, max_cy);
        }

        // Spawn floating sightline coins directly from `levels/world.ldtk` (`Coin` entities).
        let coins = self.world.rooms[room_idx].coins.clone();
        for (cx, cy) in coins {
            self.world.pickups.push(crate::types::Pickup {
                kind: crate::types::PickupKind::Coin,
                x: cx,
                y: cy,
                vx: 0.0,
                vy: 0.0,
                life: 36_000,
                floating: true,
                pickup_delay: 0,
            });
        }

        let room = &mut self.world.rooms[room_idx];
        room.visited = true;
        for v in &mut room.vents {
            v.timer = v.phase % v.interval.max(60);
            v.burst_cd = 0;
        }
        // Unify Biome 3 (Soot Cisterns) & Biome 4 (Kiln Furnace) into one cohesive 5-room lower
        // zone title card ("SUNKEN UNDERCROFT") while keeping their distinct visual palettes!
        let (card_biome, b_bit) = match room.biome {
            3 | 4 => (3u32, 1u8 << 2),
            b => (b, 1u8 << ((b.saturating_sub(1)) % 5)),
        };
        if self.world.mode == Mode::Playing && (self.world.progress.biomes_discovered & b_bit) == 0 {
            self.world.progress.biomes_discovered |= b_bit;
            self.world.fx.biome_card = Some((card_biome, 165));
            self.world.fx.room_toast = 0;
        } else {
            self.world.fx.room_toast = if room.id == 0 { 0 } else { 90 };
        }

        let boss_done = room
            .boss_id
            .map(|bid| (self.world.progress.bosses_defeated & (1u8 << bid)) != 0)
            .unwrap_or(false);
        let is_boss_live = room.kind == RoomKind::Boss && !boss_done;
        if is_boss_live {
            room.cleared = false;
            // 390f (6.50s) + 12f room transition = 402f (6.70s), synced to the main drop of `kiln_warden.mp3`!
            self.world.fx.boss_drop_timer = 390;
            self.world.fx.boss_bar_trail = 30.0;
            self.world.fx.room_toast = 0;
            self.world.fx.biome_card = None;
            // Start camera on The Cube so the intro smoothly pans across the chancel to The Belfry Keeper!
            let max_cx = (room.w as f32 * TILE as f32 - WORLD_W).max(0.0);
            self.world.cam_x = (self.world.player.px - WORLD_W * 0.5).clamp(0.0, max_cx);
        } else {
            self.world.fx.boss_drop_timer = 0;
        }

        let ashton_arrival = room.ashton;
        if !room.cleared {
            for (ei, sp) in room.spawns.iter().enumerate() {
                let hp = match sp.kind {
                    EnemyKind::AshHusk => 2,
                    EnemyKind::CenserWisp => 2,
                    EnemyKind::ShieldAcolyte => 4,
                    EnemyKind::KilnBrute => 7,
                    EnemyKind::KilnWarden => 30,
                };
                self.world.enemies.push(Enemy {
                    kind: sp.kind,
                    x: sp.x,
                    y: sp.y,
                    vx: if ei % 2 == 0 { -0.65 } else { 0.65 },
                    vy: 0.0,
                    hp,
                    max_hp: hp,
                    alive: true,
                    facing_right: sx >= sp.x,
                    timer: (ei as u16 * 29) % 70,
                    telegraph: false,
                    boss_intent: 0,
            swing_timer: 0,
            slam_timer: 0,
                    hurt_flash: 0,
                    stagger: 0,
                });
            }
        }
        if let Some((ax, ay)) = ashton_arrival {
            self.audio.play_ashton_whistle();
            self.spawn_burst(ax, ay - 14.0, 0xFF4458, 10);
            self.spawn_burst(ax, ay - 10.0, 0x6E6478, 8);
        }
    }

    pub fn grant_item(&mut self, item: ItemId) {
        if self.world.progress.items.contains(&item) {
            return;
        }
        self.world.progress.items.push(item);
        let prev_max = self.world.progress.stats.max_hp;
        self.world.progress.stats = Stats::from_items(&self.world.progress.items);
        if item == ItemId::RimeHeart {
            self.world.player.hp = self.world.progress.stats.max_hp;
            self.unlock_power("rime_shell");
        } else if item == ItemId::QuicksilverGlaze {
            self.unlock_power("double_launch");
            self.world.player.air_launches_left = self.max_air_launches();
        } else if item == ItemId::IroncladRime {
            self.world.player.soul_hp = (self.world.player.soul_hp + 2).min(6);
        } else if self.world.progress.stats.max_hp > prev_max {
            self.world.player.hp =
                (self.world.player.hp + (self.world.progress.stats.max_hp - prev_max)).min(self.world.progress.stats.max_hp);
        }
        if item == ItemId::SpireKeystone {
            self.meta.wins = self.meta.wins.saturating_add(1);
            self.world.mode = Mode::Won;
            self.audio.trigger(Sfx::BossWin);
        } else {
            self.audio.trigger(Sfx::ItemGet);
            self.world
                .fx.banner
                .push_or_replace(item.name().into(), item.desc().into(), item.color(), 165);
        }
        self.spawn_burst(self.world.player.px, self.world.player.py - 12.0, item.color(), 22);
        self.sync_save();
    }

    pub(super) fn reset_regular_enemies_on_rest(&mut self) {
        for r in &mut self.world.rooms {
            if !matches!(
                r.kind,
                RoomKind::Boss | RoomKind::Start | RoomKind::Shop | RoomKind::Treasure
            ) {
                r.cleared = false;
            }
        }
    }


    /// Select the active Genesis music track from room state, Cryo Font sanctuary presence, and boss state.
    pub fn current_music_track(&self) -> crate::audio::MusicTrack {
        use crate::audio::MusicTrack;
        if matches!(
            self.world.mode,
            Mode::Intro | Mode::Title | Mode::ConfirmOverwrite
        ) {
            return MusicTrack::TitleIntro;
        }
        let room = &self.world.rooms[self.world.cur_room];
        if self.room_boss_locked() || self.world.fx.boss_drop_timer > 0 {
            return MusicTrack::KilnWarden;
        }
        if room.shrine.is_some() || (room.kind == RoomKind::Boss && room.cleared) {
            return MusicTrack::CryoSanctuary;
        }
        MusicTrack::from_biome_and_boss(room.biome, false)
    }

    #[inline]
    pub fn music_volume(&self) -> f32 {
        let base = self.audio.music_volume.clamp(0.0, 1.0);
        if (self.world.player.aiming || self.world.player.semtex_aiming) && self.world.mode == Mode::Playing {
            base * 0.48
        } else {
            base
        }
    }

    #[inline]
    pub fn sfx_volume(&self) -> f32 {
        self.audio.sfx_volume.clamp(0.0, 1.0)
    }

    /// Ambient furnace heat-haze intensity (`0.0..=1.0`) for optional GPU post-processing shaders.
    #[inline]
    pub fn shader_heat(&self) -> f32 {
        if self.world.mode != Mode::Playing {
            return 0.0;
        }
        let room = &self.world.rooms[self.world.cur_room];
        if room.kind == RoomKind::Boss && !room.cleared {
            0.95
        } else if room.biome == 4 {
            0.65
        } else if room.biome == 3 && room.key == "soot_cistern" {
            0.25
        } else {
            0.0
        }
    }

    /// Hit-impact chromatic aberration intensity (`0.0..=1.0`) driven by heavy shake/hitstop.
    #[inline]
    pub fn shader_chroma(&self) -> f32 {
        if self.world.mode != Mode::Playing || !self.screen_shake_enabled() {
            return 0.0;
        }
        let sh = (self.world.fx.shake as f32 / 10.0).clamp(0.0, 1.0);
        let hs = if self.world.fx.hitstop >= 3 { 0.45 } else { 0.0 };
        sh.max(hs)
    }

    /// Bullet-Time Aim frost lens intensity (`0.0..=1.0`) for optional GPU shader focus tint.
    #[inline]
    pub fn shader_aim_dim(&self) -> f32 {
        if self.world.mode == Mode::Playing
            && (self.world.player.aiming || self.world.player.semtex_aiming)
            && self.world.player.aim_ticks >= 3
        {
            1.0
        } else {
            0.0
        }
    }

    /// Ambient twilight base light color `(r, g, b)` for dynamic 2D GPU lighting.
    /// Keeps real world lighting running during dialogue so the abbey never pops/flashes;
    /// returns `[1.0, 1.0, 1.0]` only in full-screen menus/title/map.
    pub fn gpu_ambient_color(&self) -> [f32; 3] {
        if self.world.mode != Mode::Playing {
            return [1.0, 1.0, 1.0];
        }
        let room = &self.world.rooms[self.world.cur_room];
        if room.key == "ember_gauntlet" {
            return [0.56, 0.44, 0.46]; // Keep pit-edge stone pillars readable over chasm
        }
        match room.biome {
            1 => [0.58, 0.66, 0.80], // Frost Causeway: moonlit winter outdoor twilight
            2 => [0.44, 0.41, 0.58], // Ashen Belfry: moody plum cathedral shadows
            3 => [0.45, 0.50, 0.62], // Sunken Undercroft: deep damp cisterns
            4 => [0.50, 0.38, 0.40], // Sunken Chancel / Boss / Kiln Bridge: smoldering soot
            _ => [0.56, 0.62, 0.80], // High Spire Overlook: starlit altitude
        }
    }

    /// Normalized top Y (`0.0..=1.0`) of the active dialogue panel for GPU shader HUD protection
    /// (`0.0` when no dialogue is open) so dialogue stays crisp while world lighting stays untouched.
    #[inline]
    pub fn gpu_dialogue_box_y(&self) -> f32 {
        if self.world.mode == Mode::Playing && self.world.dialogue.is_some() {
            let player_screen_y = self.world.player.py - self.world.cam_y;
            let by = if player_screen_y > 160.0 { 44.0 } else { 212.0 };
            by / 270.0
        } else {
            0.0
        }
    }

    /// Collect up to `MAX_GPU_LIGHTS` on-screen dynamic 2D point lights (The Cube, torches,
    /// Cryo Fonts, Bells, flying fireballs, boss furnace core, and shockwaves).
    pub fn collect_gpu_lights(&self, out: &mut Vec<GpuLight>) {
        out.clear();
        if self.world.mode != Mode::Playing {
            return;
        }
        let cam_x = self.world.cam_x;
        let cam_y = self.world.cam_y;
        let tick = self.world.tick as f32;
        let mut push_world = |wx: f32, wy: f32, radius: f32, intensity: f32, r: f32, g: f32, b: f32| {
            if out.len() >= MAX_GPU_LIGHTS {
                return;
            }
            let sx = wx - cam_x;
            let sy = wy - cam_y;
            if sx < -radius || sx > WORLD_W + radius || sy < -radius || sy > WORLD_H + radius {
                return;
            }
            out.push(GpuLight {
                x: sx / WORLD_W,
                y: sy / WORLD_H,
                radius,
                intensity,
                r,
                g,
                b,
            });
        };

        // 1. The Cube: cool crystalline cyan aura (flares brighter on dash/launch/high chain!)
        let p = &self.world.player;
        let spd = p.vx.hypot(p.vy);
        let boost = if p.slide_timer > 0 || spd > 4.5 || p.bell_pitch_step >= 3 {
            1.28
        } else {
            1.0
        };
        push_world(
            p.px,
            p.py - 12.0,
            108.0 * boost,
            0.95 * boost,
            0.34,
            0.88,
            1.0,
        );

        let room = &self.world.rooms[self.world.cur_room];

        // 2. Cryo Font sanctuary pool
        if let Some((sx, sy)) = room.shrine {
            let pulse = 1.0 + (tick * 0.08).sin() * 0.08;
            push_world(sx, sy - 16.0, 152.0 * pulse, 1.20, 0.28, 0.88, 1.0);
        }

        // 3. Boss & fiery enemies (Belfry Keeper furnace core + Censer Wisps)
        for e in &self.world.enemies {
            if !e.alive {
                continue;
            }
            match e.kind {
                EnemyKind::KilnWarden => {
                    let pulse = if e.telegraph { 1.35 } else { 1.0 + (tick * 0.12).sin() * 0.1 };
                    push_world(e.x, e.y - 22.0, 155.0 * pulse, 1.18 * pulse, 1.0, 0.44, 0.14);
                }
                EnemyKind::CenserWisp => {
                    push_world(e.x, e.y, 76.0, 0.72, 1.0, 0.56, 0.20);
                }
                EnemyKind::KilnBrute => {
                    push_world(e.x, e.y - 14.0, 68.0, 0.55, 1.0, 0.42, 0.14);
                }
                _ => {}
            }
        }

        // 4. Wall Torches (flickering warm amber pools!)
        for (i, &(tx, ty)) in room.torches.iter().enumerate() {
            let flick = 1.0 + (tick * 0.17 + i as f32 * 2.3).sin() * 0.09
                + (tick * 0.31 + i as f32 * 1.1).cos() * 0.05;
            push_world(tx as f32, ty as f32 - 4.0, 118.0 * flick, 1.05 * flick, 1.0, 0.60, 0.22);
        }

        // 5. Tarnished Bells (subtle brass gleam, blazing gold flash when rung!)
        for b in &room.bumpers {
            if b.hit_flash > 0 {
                push_world(b.x, b.y, 138.0, 1.35, 1.0, 0.84, 0.38);
            } else {
                push_world(b.x, b.y, 56.0, 0.42, 1.0, 0.78, 0.36);
            }
        }

        // 6. Active Shockwaves (Bell rings, Prism banks, Boss slams)
        for &(swx, swy, life, col) in &self.world.fx.shockwaves {
            let r = ((col >> 16) & 0xFF) as f32 / 255.0;
            let g = ((col >> 8) & 0xFF) as f32 / 255.0;
            let b = (col & 0xFF) as f32 / 255.0;
            let a = (life as f32 / 24.0).clamp(0.2, 1.0);
            push_world(swx, swy, 95.0, 0.95 * a, r, g, b);
        }

        // 7. Flying Projectiles (fireballs paint moving orange firelight across the cathedral!)
        for pr in &self.world.projectiles {
            if pr.friendly {
                push_world(pr.x, pr.y, 68.0, 0.85, 0.72, 0.65, 1.0);
            } else {
                push_world(pr.x, pr.y, 70.0, 0.90, 1.0, 0.48, 0.14);
            }
        }
    }

    pub(super) fn advance_chain(&mut self) -> u8 {
        let prev = self.world.player.bell_pitch_step;
        self.world.player.bell_pitch_step = prev.saturating_add(1).min(99);
        let next = self.world.player.bell_pitch_step;
        if next > self.world.progress.max_chain {
            self.world.progress.max_chain = next;
        }
        // Trigger ascending Genesis FM rank-up stinger on Style tier thresholds!
        let tier = match next {
            4 if prev < 4 => Some(1),  // B
            7 if prev < 7 => Some(2),  // A
            10 if prev < 10 => Some(3), // S
            15 if prev < 15 => Some(4), // SS
            20 if prev < 20 => Some(5), // SSS
            _ => None,
        };
        if let Some(t) = tier {
            self.audio.trigger_style_rank_up(t);
        }
        next
    }

    pub(super) fn reset_chain(&mut self) {
        self.world.player.bell_pitch_step = 0;
        self.world.player.bells_in_chain = 0;
    }

    pub(super) fn apply_bounce_spin(&mut self, dir: f32, vx: f32, vy: f32) {
        self.world.player.ang_vel = (dir * (0.16 + vx.hypot(vy) * 0.038)).clamp(-0.52, 0.52);
    }

    pub(super) fn update_kiln_vents(&mut self) {
        let cur = self.world.cur_room;
        let mut fired = Vec::new();
        let mut sparks = Vec::new();
        for v in &mut self.world.rooms[cur].vents {
            if v.burst_cd > 0 {
                v.burst_cd -= 1;
            }
            v.timer = v.timer.saturating_add(1);
            let interval = v.interval.max(60);
            let heat = v.timer as f32 / interval as f32;
            if heat >= 0.65 && (v.timer % if heat >= 0.85 { 5 } else { 10 }) == 0 {
                sparks.push((v.x, v.y, v.dir, heat >= 0.85));
            }
            if v.timer >= interval {
                v.timer = 0;
                v.burst_cd = 16;
                fired.push((v.x, v.y, v.dir));
            }
        }
        for (vx, vy, dir, hot) in sparks {
            let (nx, ny) = match dir {
                0 => (-1.0, 0.0),
                1 => (1.0, 0.0),
                3 => (0.0, -1.0),
                _ => (0.0, 1.0),
            };
            self.world.fx.particles.push(Particle {
                x: vx + nx * 6.0,
                y: vy + ny * 6.0,
                vx: nx * 0.6 + if hot { ((self.world.tick % 3) as f32 - 1.0) * 0.35 } else { 0.0 },
                vy: ny * 0.6 - 0.35,
                color: if hot { 0xFFF2A6 } else { 0xFF7B29 },
                life: 16,
                size: 1,
            });
        }
        for (vx, vy, dir) in fired {
            let base_ang = match dir {
                0 => std::f32::consts::PI,
                1 => 0.0,
                3 => -std::f32::consts::FRAC_PI_2,
                _ => std::f32::consts::FRAC_PI_2,
            };
            // Crisp 5-way overheating vent fan aimed away from the masonry wall.
            for k in -2i32..=2 {
                let ang = base_ang + (k as f32) * 0.30;
                let spd = 2.05;
                self.world.projectiles.push(crate::types::Projectile {
                    x: vx + ang.cos() * 6.0,
                    y: vy + ang.sin() * 6.0,
                    vx: ang.cos() * spd,
                    vy: ang.sin() * spd,
                    color: if k == 0 { 0xFFF2A6 } else { 0xFF7B29 },
                    life: 160,
                    friendly: false,
                    damage: 1,
                    size: 5,
                    grazed: false,
                });
            }
            self.world.fx.shockwaves.push((vx, vy, 14, 0xFF9F43));
            self.spawn_burst(vx, vy, 0xFF7B29, 6);
            // Keep vents subtle: silent off-screen, no shrill high-pitched `Sfx::Graze` screech!
            let dist = (vx - self.world.player.px).hypot(vy - (self.world.player.py - 12.0));
            if dist < 240.0 {
                self.audio.trigger_vent_puff((1.0 - dist / 240.0).clamp(0.15, 1.0));
            }
        }
    }

    pub fn step_frame(
        &mut self,
        input: InputState,
        slide_held: bool,
        spikes_held: bool,
    ) -> Vec<i16> {

        if self.world.fx.fade_dir != 0 {
            self.world.fx.fade_alpha =
                (self.world.fx.fade_alpha + self.world.fx.fade_dir as i32 * 16).clamp(0, 256);
            if self.world.fx.fade_dir > 0 && self.world.fx.fade_alpha >= 256 {
                if self.world.menu.pending_start_new {
                    self.world.menu.pending_start_new = false;
                    let prev_wins = self.meta.wins;
                    let preserved_opts: std::collections::BTreeSet<String> = self
                        .meta
                        .named_flags
                        .iter()
                        .filter(|f| f.starts_with("opt:"))
                        .cloned()
                        .collect();
                    self.meta = MetaSave {
                        wins: prev_wins,
                        named_flags: preserved_opts,
                        ..MetaSave::default()
                    };
                    self.meta_dirty = true;
                    self.restart(0, true);
                    if let Some(glacier) = self.room_by_key("glacier_run") {
                        self.enter_room(glacier, 64.0, 128.0, None);
                    }
                    self.world.menu.pending_r00_intro = true;
                    self.world.fx.fade_alpha = 256;
                    self.world.fx.fade_dir = -1;
                    self.sync_save();
                } else if self.world.menu.pending_continue {
                    self.world.menu.pending_continue = false;
                    self.continue_from_save();
                } else {
                    self.world.fx.fade_dir = -1;
                }
            } else if self.world.fx.fade_dir < 0 && self.world.fx.fade_alpha <= 0 {
                self.world.fx.fade_dir = 0;
            }
        }

        if let Some(ref mut tr) = self.transition {
            tr.frame += 1;
            if tr.frame >= crate::render::TRANS_FRAMES {
                self.transition = None;
            }
            let track = self.current_music_track();
            return self.audio.step_frame_stereo_track(true, track);
        }

        let b = input.buttons;
        let jump_now = (b & btn::JUMP) != 0;
        let slide_btn = (b & btn::SLIDE) != 0;
        let up_now = (b & btn::UP) != 0;
        let down_now = (b & btn::DOWN) != 0;
        let left_now = (b & btn::LEFT) != 0;
        let right_now = (b & btn::RIGHT) != 0;
        let pause_now = (b & btn::PAUSE) != 0;
        let map_now = (b & btn::MAP) != 0;
        let cancel_now = (b & btn::CANCEL) != 0;
        let escape_now = (b & btn::ESCAPE) != 0;
        let slide_now = slide_held || slide_btn;

        let jump_edge = jump_now && !self.world.input.prev_a;
        let slide_edge = slide_now && !self.world.input.prev_b;
        let spikes_edge = spikes_held && !self.world.input.prev_c;
        let gadget_now = (input.buttons & btn::GADGET) != 0;
        let gadget_edge = gadget_now && !self.world.input.prev_gadget;
        self.world.input.prev_gadget = gadget_now;
        let up_edge = up_now && !self.world.input.prev_up;
        let down_edge = down_now && !self.world.input.prev_down;
        let left_edge = left_now && !self.world.input.prev_left;
        let right_edge = right_now && !self.world.input.prev_right;
        let pause_edge = pause_now && !self.world.input.prev_start;
        let map_edge = map_now && !self.world.input.prev_map;
        let cancel_edge = cancel_now && !self.world.input.prev_cancel;
        let escape_edge = escape_now && !self.world.input.prev_escape;

        self.world.input.prev_a = jump_now;
        self.world.input.prev_b = slide_now;
        self.world.input.prev_c = spikes_held;
        self.world.input.prev_up = up_now;
        self.world.input.prev_down = down_now;
        self.world.input.prev_left = left_now;
        self.world.input.prev_right = right_now;
        self.world.input.prev_start = pause_now;
        self.world.input.prev_map = map_now;
        self.world.input.prev_cancel = cancel_now;
        self.world.input.prev_escape = escape_now;

        // Active dialogue box
        if let Some(audio) = self.step_active_dialogue(jump_edge, pause_edge, slide_edge) {
            return audio;
        }

        // Menus
        let wheel = self.world.menu.pending_wheel;
        self.world.menu.pending_wheel = 0;
        let m_confirm = self.world.menu.pending_menu_confirm;
        self.world.menu.pending_menu_confirm = false;
        let m_cancel = self.world.menu.pending_menu_cancel;
        self.world.menu.pending_menu_cancel = false;
        let up_edge = up_edge || wheel < 0;
        let down_edge = down_edge || wheel > 0;
        let menu_ok = jump_edge || pause_edge || m_confirm;
        let menu_back = slide_edge || cancel_edge || escape_edge || m_cancel;

        if let Some(audio) = self.step_menu_mode(menus::MenuFrameInput {
            up_edge,
            down_edge,
            left_edge,
            right_edge,
            jump_edge,
            slide_edge,
            pause_edge,
            map_edge,
            escape_edge,
            m_confirm,
            menu_ok,
            menu_back,
        }) {
            return audio;
        }

        // --- Playing Tick ---
        self.world.tick = self.world.tick.wrapping_add(1);
        self.world.run_ticks = self.world.run_ticks.wrapping_add(1);
        if !self.world.player.aiming {
            self.world.fx.room_grace = self.world.fx.room_grace.saturating_sub(1);
            self.world.player.wall_hit_cd = self.world.player.wall_hit_cd.saturating_sub(1);
        }
        self.world.fx.room_toast = self.world.fx.room_toast.saturating_sub(1);
        self.world.player.shade_glint = self.world.player.shade_glint.saturating_sub(1);
        self.world.player.dash_buf = self.world.player.dash_buf.saturating_sub(1);
        self.world.player.skid_timer = self.world.player.skid_timer.saturating_sub(1);
        self.world.player.melt_carves.retain_mut(|mc| {
            if mc.life <= 1 {
                false
            } else {
                mc.life -= 1;
                let t = mc.life as f32 / mc.max_life as f32;
                mc.r = mc.max_r * t.sqrt();
                true
            }
        });
        // Rising cold vapor trail while any bullet-graze notch is actively refreezing!
        if self.world.tick % 3 == 0 {
            if let Some(mc) = self.world.player.melt_carves.last().copied() {
                let (sin_a, cos_a) = self.world.player.visual_angle.sin_cos();
                let rx = mc.lx * cos_a - mc.ly * sin_a;
                let ry = mc.lx * sin_a + mc.ly * cos_a;
                self.world.fx.particles.push(crate::types::Particle {
                    x: self.world.player.px + rx,
                    y: self.world.player.py - 12.0 + ry,
                    vx: (self.world.tick as f32 * 0.7).sin() * 0.25,
                    vy: -0.45,
                    color: if self.world.tick % 6 == 0 { 0xFFFFFF } else { 0xD8F8FF },
                    life: 16,
                    size: 1,
                });
            }
        }
        // Crisp fading frost skid marks along ground/slopes when skating or moving fast!
        if self.world.player.on_ground && self.world.player.vx.abs() > 2.4 && self.world.tick % 2 == 0 {
            if self.world.fx.frost_marks.len() >= 48 {
                self.world.fx.frost_marks.remove(0);
            }
            self.world.fx.frost_marks.push(crate::types::FrostMark {
                x: self.world.player.px - 2.0,
                y: self.world.player.py,
                w: if self.world.player.vx.abs() > 4.5 { 5 } else { 3 },
                life: 95,
                max_life: 95,
            });
        }
        self.world.fx.frost_marks.retain_mut(|fm| {
            if fm.life <= 1 {
                false
            } else {
                fm.life -= 1;
                true
            }
        });
        self.world.player.squash *= 0.80;
        if self.world.fx.shake > 0 {
            self.world.fx.shake -= 1;
        }
        if let Some((_, _, _, ref mut f)) = self.world.fx.banner {
            if *f > 1 {
                *f -= 1;
            } else {
                self.world.fx.banner = None;
            }
        }
        if let Some((_, ref mut f)) = self.world.fx.biome_card {
            if *f > 1 {
                *f -= 1;
            } else {
                self.world.fx.biome_card = None;
            }
        }
        if self.step_r00_intro_cutscene() {
            self.update_particles();
            let track = self.current_music_track();
            return self.audio.step_frame_stereo_track(true, track);
        }
        if self.world.fx.hitstop > 0 {
            if jump_edge {
                self.world.player.jump_buf = 8;
            }
            if slide_edge && !cancel_edge {
                self.world.player.dash_buf = 8;
            }
            self.world.fx.hitstop -= 1;
            self.update_particles();
            let track = self.current_music_track();
            return self.audio.step_frame_stereo_track(true, track);
        }

        // Boss 1 (`The Belfry Keeper`) choreographed intro synced to the 6.70s lead-up of `kiln_warden.mp3`!
        if self.world.fx.boss_drop_timer > 0 {
            // Allow repeat-attempt quick skip with Pause/Start
            if pause_edge && (self.world.progress.seen_flags & (1 << 11)) != 0 {
                self.world.fx.boss_drop_timer = 1;
            }
            self.world.fx.boss_drop_timer -= 1;
            let t = self.world.fx.boss_drop_timer;
            let floor_y = (self.world.rooms[self.world.cur_room].h as i32 - 2) as f32 * 16.0;
            let max_cx = (self.world.rooms[self.world.cur_room].w as f32 * TILE as f32 - WORLD_W).max(0.0);
            if let Some(boss) = self.world.enemies.iter().find(|e| e.kind == EnemyKind::KilnWarden) {
                let bx = boss.x;
                let target_cx = if t > 48 {
                    // Pan onto The Belfry Keeper in front of the chancel grate
                    (bx - WORLD_W * 0.5).clamp(0.0, max_cx)
                } else {
                    // Glide back toward The Cube right before the main riff drops!
                    ((self.world.player.px * 0.65 + bx * 0.35) - WORLD_W * 0.5).clamp(0.0, max_cx)
                };
                let ease = if t > 310 { 0.055 } else { 0.11 };
                self.world.cam_x += (target_cx - self.world.cam_x) * ease;
                if t == 290 {
                    // Beat 1: First bronze bell toll + furnace core stirs
                    self.world.fx.shake = 4;
                    self.world.fx.shockwaves.push((bx, floor_y - 24.0, 22, 0xFFD23F));
                    self.spawn_burst(bx, floor_y - 24.0, 0xFF9F43, 12);
                    self.audio.trigger_bounce(0);
                } else if t == 210 {
                    // Beat 2: Second resonant toll + portcullis seals behind The Cube
                    self.world.fx.shake = 6;
                    self.world.fx.shockwaves.push((bx, floor_y - 24.0, 26, 0xFF8838));
                    self.spawn_burst(bx, floor_y - 16.0, 0xFFD23F, 16);
                    self.audio.trigger_bounce(1);
                } else if t == 120 {
                    // Beat 3: Massive bronze fist slam while title card is up!
                    self.world.fx.shake = 9;
                    self.world.fx.shockwaves.push((bx, floor_y - 4.0, 28, 0xFF6B2B));
                    self.world.fx.shockwaves.push((bx, floor_y - 4.0, 16, 0xFFD23F));
                    self.spawn_burst(bx, floor_y - 2.0, 0xFFB07A, 22);
                    self.audio.trigger(Sfx::Shatter);
                } else if t == 0 {
                    // Exact 6.70s musical drop: impact flash + battle begins!
                    self.world.fx.shake = 7;
                    self.world.fx.shockwaves.push((bx, floor_y - 20.0, 20, 0xFFE680));
                    self.world.progress.seen_flags |= 1 << 11;
                }
            }
            self.update_particles();
            return self
                .audio
                .step_frame_stereo_track(true, crate::audio::MusicTrack::KilnWarden);
        }

        if !self.world.player.aiming {
            if self.world.player.slide_cd > 0 {
                self.world.player.slide_cd -= 1;
                if self.world.player.slide_cd == 0 {
                    self.world.player.shade_glint = self.world.player.shade_glint.max(6);
                }
            }
        }
        if self.world.player.on_ground {
            self.world.player.coyote = 7;
            self.world.player.wall_coyote = 0;
            self.world.player.air_launches_left = self.max_air_launches();
        } else if self.world.player.clinging_wall != 0 {
            self.world.player.wall_coyote = 6;
            self.world.player.last_wall = self.world.player.clinging_wall;
            self.world.player.air_launches_left = self.max_air_launches();
        } else {
            if self.world.player.coyote > 0 {
                self.world.player.coyote -= 1;
            }
            if self.world.player.wall_coyote > 0 {
                self.world.player.wall_coyote -= 1;
            }
        }
        let block_down_drop = self.is_door_gated_closed(self.world.cur_room, DoorSide::Down);
        let on_plat = self.is_standing_on_platform();
        let down_jump_drop = on_plat && down_now && jump_edge && !block_down_drop;
        let calm_down_drop = on_plat
            && down_edge
            && !self.world.player.skating
            && self.world.player.vx.abs() < 1.2
            && self.world.player.slide_timer == 0
            && !block_down_drop;
        let drop_through = !self.world.player.aiming && (down_jump_drop || calm_down_drop);
        if drop_through {
            // Instant crisp platform drop (clears the 4px snap band without catching a held Down dive!).
            self.world.player.py += 5.0;
            self.world.player.vy = self.world.player.vy.max(1.2);
            self.world.player.on_ground = false;
            self.world.player.coyote = 0;
            self.world.player.jump_buf = 0;
        } else if jump_edge {
            self.world.player.jump_buf = 8;
        } else if self.world.player.jump_buf > 0 {
            self.world.player.jump_buf -= 1;
        }

        if self.world.player.on_ground && down_now && self.world.player.visual_angle.abs() > 0.1 {
            self.world.progress.seen_flags |= 1 << 12;
        }

        self.step_slick_mode(left_now, right_now, down_now);

        // --- SINGLE-FACE TRIANGULAR FROST SPIKES ---
        self.step_spikes_and_aim(
            spikes_held,
            spikes_edge,
            slide_edge,
            slide_now,
            cancel_edge,
            left_now,
            right_now,
            up_now,
            down_now,
        );

        let slow_step = !(self.world.player.aiming || self.world.player.semtex_aiming) || (self.world.tick % 4) == 0;
        if slow_step {
            self.world.player.enemy_hit_cd = self.world.player.enemy_hit_cd.saturating_sub(1);
            self.world.player.prism_cd = self.world.player.prism_cd.saturating_sub(1);
            self.world.player.parry_timer = self.world.player.parry_timer.saturating_sub(1);
            if self.world.player.hurt_timer > 0 {
                self.world.player.hurt_timer -= 1;
            }
        }

        self.step_horizontal_and_jump(
            left_now,
            right_now,
            left_edge,
            right_edge,
            down_now,
            jump_now,
            slow_step,
        );

        // --- Move + Collisions ---
        if slow_step && self.world.player.clinging_wall == 0 {
            let was_ground = self.world.player.on_ground;
            let fall_v = self.world.player.vy;
            let prev_x = self.world.player.px;
            let prev_y = self.world.player.py;
            let max_disp = self.world.player.vx.abs().max(self.world.player.vy.abs());
            // Check 45-degree Ice Prisms & Ice Kickers at full step for exact parity with `simulate_aim_preview`.
            self.world.player.px += self.world.player.vx;
            self.world.player.py += self.world.player.vy;
            self.world.player.on_ground = false;
            if !self.check_prism_reflect() && !self.check_ice_kicker() {
                // Safety-net sub-stepping above `12px/frame` so extreme future boosts can never tunnel
                // through `16px` solid tiles while keeping current Aim-Launches (`6.4..9.25`) exact with preview.
                let sub_steps = if max_disp > 12.0 {
                    (max_disp / 6.0).ceil().clamp(2.0, 6.0) as u32
                } else {
                    1
                };
                if sub_steps > 1 {
                    self.world.player.px = prev_x;
                    self.world.player.py = prev_y;
                }
                let inv = 1.0 / sub_steps as f32;
                let mut slope_tile = None;
                for _ in 0..sub_steps {
                    if self.world.player.aiming || self.world.player.clinging_wall != 0 {
                        break;
                    }
                    let step_prev_y = if sub_steps > 1 {
                        self.world.player.py
                    } else {
                        prev_y
                    };
                    let step_was_ground = was_ground || self.world.player.on_ground;
                    let pre_vx = self.world.player.vx;
                    let pre_vy = self.world.player.vy;
                    if sub_steps > 1 {
                        self.world.player.px += self.world.player.vx * inv;
                        self.world.player.py += self.world.player.vy * inv;
                        self.world.player.on_ground = false;
                    }
                    self.resolve_x(step_prev_y, step_was_ground);
                    self.resolve_y(step_prev_y, drop_through, step_was_ground);
                    slope_tile = self.resolve_slope(step_was_ground, left_now, right_now, down_now);
                    if self.world.mode != Mode::Playing
                        || self.world.player.clinging_wall != 0
                        || self.world.player.vx * pre_vx < 0.0
                        || self.world.player.vy * pre_vy < 0.0
                    {
                        break;
                    }
                }
                let target_angle = match slope_tile {
                    Some(RoomTile::SlopeUpLeft) => std::f32::consts::FRAC_PI_4,
                    Some(RoomTile::SlopeUpRight) => -std::f32::consts::FRAC_PI_4,
                    _ if !self.world.player.on_ground && self.world.player.vx.abs() > 2.8 => {
                        let dir = self.world.player.vx.signum();
                        ((self.world.player.vy / 10.0) * dir * 0.24).clamp(-0.24, 0.24)
                    }
                    _ => 0.0,
                };
                let wall_sliding = !self.world.player.on_ground
                    && self.world.player.clinging_wall == 0
                    && self.world.player.wall_coyote > 0;
                if wall_sliding {
                    // Finish current spin into the nearest 90° flat face parallel to the wall
                    // (even sideways or upside-down!) so The Cube slaps flush against the wall!
                    self.world.player.ang_vel = 0.0;
                    let q = std::f32::consts::FRAC_PI_2;
                    let snapped = (self.world.player.visual_angle / q).round() * q;
                    let diff = snapped - self.world.player.visual_angle;
                    self.world.player.visual_angle += diff * 0.48;
                    if diff.abs() < 0.03 {
                        self.world.player.visual_angle = snapped;
                    }
                } else if !self.world.player.on_ground
                    && self.world.player.clinging_wall == 0
                    && self.world.player.ang_vel.abs() > 0.015
                {
                    self.world.player.visual_angle += self.world.player.ang_vel;
                    self.world.player.ang_vel *= 0.968;
                    if self.world.player.ang_vel.abs() <= 0.015 {
                        self.world.player.ang_vel = 0.0;
                    }
                } else {
                    self.world.player.ang_vel = 0.0;
                    // Wrap via shortest angular delta so multi-turn tumbles settle upright smoothly!
                    let two_pi = std::f32::consts::TAU;
                    let mut diff = (target_angle - self.world.player.visual_angle) % two_pi;
                    if diff > std::f32::consts::PI {
                        diff -= two_pi;
                    } else if diff < -std::f32::consts::PI {
                        diff += two_pi;
                    }
                    self.world.player.visual_angle += diff * 0.24;
                    if diff.abs() < 0.02 && target_angle == 0.0 {
                        self.world.player.visual_angle = 0.0;
                    }
                }
            }
            if !was_ground && self.world.player.on_ground && fall_v > 2.2 {
                self.audio.trigger(Sfx::Land);
                if fall_v > 5.0 {
                    let px = self.world.player.px;
                    let py = self.world.player.py;
                    self.world.player.squash = self.world.player.squash.min(-0.36);
                    self.world.fx.shake = self.world.fx.shake.max(2);
                    self.spawn_dust(px - 5.0, py, -1.25, 4);
                    self.spawn_dust(px + 5.0, py, 1.25, 4);
                }
            }
        }

        if !self.world.player.aiming {
            self.update_closed_gates();
            self.update_bumpers();
            self.update_rime_barriers();
            self.update_urns_and_levers();
        }
        self.update_camera();

        if !self.room_boss_locked() && self.world.fx.room_grace == 0 {
            self.check_doors(down_now);
        }

        let room_bottom = (self.world.rooms[self.world.cur_room].h as f32) * 16.0;
        if self.world.player.py > room_bottom + 16.0 {
            self.handle_pit_fall();
        }

        // Allow UP interactions while standing or running/auto-skating on the ground (never mid-air/knockback!)
        if up_edge
            && self.world.player.on_ground
            && !self.world.player.aiming
            && self.world.player.slide_timer == 0
            && self.world.player.hurt_timer == 0
            && self.world.player.vy.abs() < 0.25
        {
            if self.world.player.skating {
                self.world.player.skating = false;
                self.world.player.vx *= 0.25;
            }
            self.try_interact();
        }

        if slow_step {
            let had_alive_enemies = self.world.enemies.iter().any(|e| e.alive);
            self.update_enemies();
            if had_alive_enemies && self.world.enemies.iter().all(|e| !e.alive) {
                let mut cleared = Vec::new();
                self.world.projectiles.retain(|p| {
                    if p.friendly {
                        true
                    } else {
                        cleared.push((p.x, p.y));
                        false
                    }
                });
                for (px, py) in cleared {
                    self.spawn_burst(px, py, 0x9DEFFF, 4);
                }
            }
            self.update_kiln_vents();
            self.update_projectiles();
        }
        // Hold-to-aim 360° slow-mo for Uncle Semtex (release to throw, Cancel/Esc to abort!)
        if gadget_edge
            && self.world.player.gadget == crate::types::GadgetKind::UncleSemtex
            && self.world.player.semtex.is_none()
            && self.world.player.gadget_cd == 0
            && !self.world.player.aiming
        {
            self.world.player.semtex_aiming = true;
            self.world.player.aim_ticks = 0;
            self.audio.trigger_aim_enter();
            let (ax, ay) = Self::resolve_aim_dir(
                self.world.input.analog_x,
                self.world.input.analog_y,
                left_now,
                right_now,
                up_now,
                down_now,
                self.world.player.facing_right,
            );
            if ax.hypot(ay) > 0.2 {
                self.world.player.aim_dx = ax;
                self.world.player.aim_dy = ay;
            } else {
                self.world.player.aim_dx = if self.world.player.facing_right { 0.92 } else { -0.92 };
                self.world.player.aim_dy = -0.39;
            }
        } else if self.world.player.semtex_aiming {
            self.world.player.aim_ticks = self.world.player.aim_ticks.saturating_add(1);
            let (ax, ay) = Self::resolve_aim_dir(
                self.world.input.analog_x,
                self.world.input.analog_y,
                left_now,
                right_now,
                up_now,
                down_now,
                self.world.player.facing_right,
            );
            if ax.hypot(ay) > 0.2 {
                self.world.player.aim_dx = ax;
                self.world.player.aim_dy = ay;
                if ax > 0.1 {
                    self.world.player.facing_right = true;
                } else if ax < -0.1 {
                    self.world.player.facing_right = false;
                }
            }
            if cancel_edge || escape_edge {
                self.world.player.semtex_aiming = false;
                self.world.player.aim_ticks = 0;
            } else if !gadget_now {
                self.world.player.semtex_aiming = false;
                self.world.player.aim_ticks = 0;
                self.throw_semtex();
            }
        }
        if slow_step {
            self.update_semtex();
        }
        if let Some(boss) = self.world.enemies.iter().find(|e| e.alive && e.kind == EnemyKind::KilnWarden) {
            let hp = boss.hp.max(0) as f32;
            if self.world.fx.boss_bar_trail < hp {
                self.world.fx.boss_bar_trail = hp;
            } else {
                self.world.fx.boss_bar_trail += (hp - self.world.fx.boss_bar_trail) * 0.06;
            }
        }
        self.update_pickups();
        self.update_particles();
        // Gentle idle frosty breath puff in snowy outdoor rooms (`R00` / `R09`).
        let r_id = self.world.rooms[self.world.cur_room].id;
        if (r_id == 0 || r_id == 9)
            && self.world.player.on_ground
            && self.world.player.vx.abs() < 0.2
            && !self.world.player.aiming
            && self.world.tick % 135 == 0
        {
            let dir = if self.world.player.facing_right { 1.0 } else { -1.0 };
            self.world.fx.particles.push(Particle {
                x: self.world.player.px + dir * 10.0,
                y: self.world.player.py - 10.0,
                vx: dir * 0.45,
                vy: -0.25,
                color: 0xD8F8FF,
                life: 24,
                size: 1,
            });
        }
        self.world.fx.dmg_pops.retain_mut(|d| {
            d.y -= 0.45;
            if d.life > 1 {
                d.life -= 1;
                true
            } else {
                false
            }
        });
        self.check_room_clear_and_boss_unlock();

        let track = self.current_music_track();
        self.audio.step_frame_stereo_track(true, track)
    }


    fn check_room_clear_and_boss_unlock(&mut self) {
        if self.world.mode != Mode::Playing {
            return;
        }
        let cur = self.world.cur_room;
        if self.world.rooms[cur].cleared || !self.world.enemies.iter().all(|e| !e.alive) {
            return;
        }
        self.world.rooms[cur].cleared = true;
        if let Some(bid) = self.world.rooms[cur].boss_id {
            self.world.progress.bosses_defeated |= 1u8 << bid;
            if bid == 0 && !self.world.progress.spikes_unlocked {
                self.world.progress.spikes_unlocked = true;
                self.world.progress.gates_open |= 1u8 << 1; // Unlock the Cooling Flue exits!
                self.world.fx.banner.push_or_replace(
                    "Frost Spikes Unlocked".into(),
                    "Cooling Flue Open · Hold C / Right-Click: Wall Cling".into(),
                    0x7CF3FF,
                    215,
                );
                self.audio.trigger(Sfx::BossWin);
                let lines = self.dialogue_event(
                    "spikes_unlocked",
                    &[
                        "Whoa... pointy frost triangles? Coming right out of The Cube's side?",
                        "Hold C to stick to sheer walls and smash frozen iron, uh yeah?",
                    ],
                );
                self.start_dialogue(Speaker::Cube, lines);
            }
            self.sync_save();
        } else {
            self.audio.trigger(Sfx::ItemGet);
        }
    }


    fn handle_pit_fall(&mut self) {
        let _ = self.world.rooms[self.world.cur_room].key;
        // Always charge 1 point of damage on a sheer pit fall (even during brief prior i-frames).
        self.world.player.hurt_timer = 0;
        self.hurt_player_dmg(1);
        if self.world.mode == Mode::Dead {
            return;
        }
        self.world.player.vx = 0.0;
        self.world.player.vy = 0.0;
        self.world.player.slide_timer = 0;
        self.world.player.aiming = false;
        self.world.player.aim_lock_pt = None;
        self.world.player.skating = false;
        self.world.player.clinging_wall = 0;
        self.world.player.wall_coyote = 0;
        self.world.player.last_wall = 0;
        self.world.player.dash_buf = 0;
        self.world.player.jump_launched = false;
        self.world.player.prism_cd = 0;
        self.world.player.slide_cd = 0;
        self.world.player.enemy_hit_cd = 0;
        self.world.player.wall_hit_cd = 0;
        self.world.player.is_heavy_launch = false;
        self.world.player.visual_angle = 0.0;
        self.world.player.squash = 0.45;
        self.world.player.shade_glint = 12;
        self.reset_chain();
        self.world.player.ang_vel = 0.0;
        self.world.player.last_launch_banked = false;
        self.world.player.melt_carves.clear();
        self.world.player.semtex = None;
        self.world.player.semtex_aiming = false;
        self.world.player.gadget_cd = 0;
        self.world.player.on_ground = true;
        self.world.player.air_launches_left = self.max_air_launches();
        self.world.player.hurt_timer = 60;
        let mid_shrine = self.world.rooms[self.world.cur_room]
            .shrine
            .filter(|(shx, _)| self.world.player.px >= *shx - 24.0);
        if let Some((rx, ry)) = mid_shrine.or(self.world.rooms[self.world.cur_room].pit_respawn) {
            self.world.player.px = rx;
            self.world.player.py = ry;
            self.world.fx.fade_alpha = 180;
            self.world.fx.fade_dir = -1;
            self.spawn_dust(rx, ry, 0.0, 6);
        } else {
            let sh = self.world.progress.shrine_room;
            let (sx, sy) = Self::shrine_spawn_in(&self.world.rooms, sh);
            self.world.fx.fade_alpha = 200;
            self.world.fx.fade_dir = -1;
            self.enter_room(sh, sx, sy, None);
        }
    }

    pub(super) fn spawn_dust(&mut self, x: f32, y: f32, dir: f32, count: usize) {
        let biome = self.world.rooms.get(self.world.cur_room).map(|r| r.biome).unwrap_or(1);
        let (c_hi, c_lo) = match biome {
            1 | 5 => (0xE8FAFF, 0x9ADFFF), // Frost Threshold / High Spire: crisp snow & ice
            2 => (0xE6DDE8, 0x9B90A8),     // Ashen Belfry: drifting pale abbey ash
            3 => (0xB8CCDB, 0x5E7285),     // Sunken Undercroft: damp slate mist
            4 => (0xFF9F5A, 0x78565C),     // First Kiln: soot with glowing ember flecks
            _ => (0xD8F8FF, 0x62B8D4),
        };
        for i in 0..count {
            let spread = if dir == 0.0 {
                if i % 2 == 0 {
                    -1.0
                } else {
                    1.0
                }
            } else {
                dir
            };
            self.world.fx.particles.push(Particle {
                x: x + spread * 3.0,
                y: y - 1.5,
                vx: spread * (0.55 + i as f32 * 0.25),
                vy: -0.6 - (i as f32 % 3.0) * 0.25,
                color: if i % 2 == 0 { c_hi } else { c_lo },
                life: 10 + i as u16 * 2,
                size: 3,
            });
        }
    }

    pub(super) fn spawn_burst(&mut self, x: f32, y: f32, color: u32, count: usize) {
        for i in 0..count {
            let ang =
                (i as f32 / count as f32) * std::f32::consts::TAU + self.world.tick as f32 * 0.2;
            let spd = 1.0 + ((i * 5 + self.world.tick as usize) % 5) as f32 * 0.55;
            self.world.fx.particles.push(Particle {
                x,
                y,
                vx: ang.cos() * spd,
                vy: ang.sin() * spd - 0.8,
                color,
                life: 14 + (i as u16 % 12),
                size: if i % 3 == 0 { 3 } else { 2 },
            });
        }
    }

    pub(super) fn update_particles(&mut self) {
        let mut keep = Vec::with_capacity(self.world.fx.particles.len());
        for mut pt in std::mem::take(&mut self.world.fx.particles) {
            pt.x += pt.vx;
            pt.y += pt.vy;
            pt.vy += 0.14;
            if pt.life > 1 {
                pt.life -= 1;
                keep.push(pt);
            }
        }
        self.world.fx.particles = keep;
        self.world
            .fx
            .afterimages
            .retain_mut(|a| if a.2 > 1 { a.2 -= 1; true } else { false });
        self.world
            .fx
            .shockwaves
            .retain_mut(|s| if s.2 > 1 { s.2 -= 1; true } else { false });
    }

    #[cfg(debug_assertions)]
    pub fn debug_cycle_room(&mut self, delta: isize) {
        let len = self.world.rooms.len() as isize;
        if len == 0 {
            return;
        }
        let next = (self.world.cur_room as isize + delta).rem_euclid(len) as usize;
        let (sx, sy) = self.world.rooms[next]
            .shrine
            .unwrap_or(((self.world.rooms[next].w as f32) * 8.0, (self.world.rooms[next].h as f32) * 8.0));
        self.world.mode = Mode::Playing;
        self.world.dialogue = None;
        self.world.fx.fade_alpha = 0;
        self.world.fx.fade_dir = 0;
        self.enter_room(next, sx, sy, None);
    }

    #[cfg(debug_assertions)]
    pub fn debug_toggle_spikes(&mut self) {
        self.world.progress.spikes_unlocked = !self.world.progress.spikes_unlocked;
        let state = if self.world.progress.spikes_unlocked { "ON" } else { "OFF" };
        self.world.fx.banner = Some((
            "DEBUG: Frost Spikes".into(),
            format!("Unlocked: {state}"),
            0x7CF3FF,
            80,
        ));
    }

    #[cfg(debug_assertions)]
    pub fn debug_toggle_semtex(&mut self) {
        use crate::types::GadgetKind;
        self.world.player.gadget = if self.world.player.gadget == GadgetKind::UncleSemtex {
            GadgetKind::None
        } else {
            GadgetKind::UncleSemtex
        };
        self.world.player.semtex = None;
        self.world.player.semtex_aiming = false;
        self.world.player.gadget_cd = 0;
        let state = if self.world.player.gadget == GadgetKind::UncleSemtex {
            "EQUIPPED (F to throw!)"
        } else {
            "UNEQUIPPED"
        };
        self.world.fx.banner = Some((
            "DEBUG: Uncle Semtex".into(),
            state.into(),
            0xFF9B42,
            110,
        ));
    }

    #[cfg(debug_assertions)]
    pub fn debug_toggle_overlay(&mut self) {
        self.debug_overlay = !self.debug_overlay;
    }

    /// Lightweight code-only test/debug sandbox helper for agents (never pollutes `levels/world.ldtk`).
    #[cfg(any(test, debug_assertions))]
    pub fn enter_debug_sandbox(&mut self) {
        self.restart(0, true);
        self.world.fx.fade_alpha = 0;
        self.world.fx.fade_dir = 0;
        self.world.fx.biome_card = None;
        self.world.fx.room_toast = 0;
        self.world.dialogue = None;
        self.world.menu.pending_r00_intro = false;
        self.world.progress.seen_flags = u64::MAX;
        self.world.enemies.clear();
        self.world.projectiles.clear();
        self.world.player.px = 240.0;
        self.world.player.py = 240.0;
        self.world.player.vx = 0.0;
        self.world.player.vy = 0.0;
        self.world.player.on_ground = true;
    }

    /// Spawn a projectile into the active room (test/debug sandbox helper).
    #[cfg(any(test, debug_assertions))]
    pub fn debug_spawn_projectile(&mut self, x: f32, y: f32, vx: f32, vy: f32, color: u32, size: i32) {
        self.world.projectiles.push(crate::types::Projectile {
            x,
            y,
            vx,
            vy,
            color,
            friendly: false,
            damage: 1,
            size,
            life: 180,
            grazed: false,
        });
    }

    /// Spawn an enemy into the active room (test/debug sandbox helper).
    #[cfg(any(test, debug_assertions))]
    pub fn debug_spawn_enemy(&mut self, kind: EnemyKind, x: f32, y: f32) {
        let hp = match kind {
            EnemyKind::KilnWarden => 26,
            EnemyKind::KilnBrute => 6,
            EnemyKind::ShieldAcolyte => 4,
            EnemyKind::CenserWisp => 2,
            EnemyKind::AshHusk => 2,
        };
        self.world.enemies.push(Enemy {
            kind,
            x,
            y,
            vx: 0.0,
            vy: 0.0,
            hp,
            max_hp: hp,
            facing_right: true,
            alive: true,
            hurt_flash: 0,
            stagger: 0,
            timer: 0,
            telegraph: false,
            boss_intent: 0,
            swing_timer: 0,
            slam_timer: 0,
        });
    }
}

pub(super) trait BannerExt {
    fn push_or_replace(&mut self, t1: String, t2: String, col: u32, frames: u16);
}
impl BannerExt for Option<(String, String, u32, u16)> {
    fn push_or_replace(&mut self, t1: String, t2: String, col: u32, frames: u16) {
        *self = Some((t1, t2, col, frames));
    }
}
