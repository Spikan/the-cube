//! Pure-collision physics, Ice-Skate, 360 aim preview, Frost Spikes wall-cling, and doors.

use crate::audio::Sfx;
use crate::rooms::RoomTile;
use crate::types::{DamagePop, SpikeFace};
use crate::world::DoorSide;
use super::{
    CubeGame, CUBE_H, GRAVITY, HALF_W, MAX_FALL, SLIDE_FRAMES, SLIDE_SPD,
};

impl CubeGame {
    pub(super) fn compute_spike_face(&self, left: bool, right: bool, up: bool, down: bool) -> SpikeFace {
        if self.world.player.clinging_wall == -1 {
            return SpikeFace::Left;
        }
        if self.world.player.clinging_wall == 1 {
            return SpikeFace::Right;
        }
        if self.world.player.clinging_wall == 2 {
            return SpikeFace::Up;
        }
        let amag = (self.world.input.analog_x * self.world.input.analog_x
            + self.world.input.analog_y * self.world.input.analog_y)
            .sqrt();
        let (dx, dy) = if self.world.player.aiming {
            (self.world.player.aim_dx, self.world.player.aim_dy)
        } else if left || right || up || down || amag > 0.28 {
            Self::resolve_aim_dir(
                self.world.input.analog_x,
                self.world.input.analog_y,
                left,
                right,
                up,
                down,
                self.world.player.facing_right,
            )
        } else if self.world.player.slide_timer > 0
            && (self.world.player.vx.abs() > 0.6 || self.world.player.vy.abs() > 0.6)
        {
            (self.world.player.vx, self.world.player.vy)
        } else {
            (if self.world.player.facing_right { 1.0 } else { -1.0 }, 0.0)
        };
        if dy.abs() > dx.abs() * 1.05 {
            if dy < 0.0 {
                SpikeFace::Up
            } else {
                SpikeFace::Down
            }
        } else if dx >= 0.0 {
            SpikeFace::Right
        } else {
            SpikeFace::Left
        }
    }


    pub(super) fn fire_slide(&mut self, _heavy: bool, _left_now: bool, _right_now: bool) {
        if !self.world.player.on_ground && self.world.player.clinging_wall == 0 {
            self.world.player.air_launches_left = self.world.player.air_launches_left.saturating_sub(1);
        }
        self.world.player.clinging_wall = 0;
        self.world.player.wall_coyote = 0;
        self.world.player.jump_launched = false;
        self.world.player.is_heavy_launch = true;
        self.world.player.last_launch_banked = false;
        let boost = self.world.progress.stats.launch_bonus;
        let spd = SLIDE_SPD + boost;
        self.world.player.slide_timer = SLIDE_FRAMES;
        self.world.player.parry_timer = 8;
        self.world.player.slide_cd = 10;
        self.world.player.vx = self.world.player.aim_dx * spd;
        self.world.player.vy = self.world.player.aim_dy * spd;
        if self.world.player.on_ground && self.world.player.vy > 0.0 {
            self.world.player.vy = 0.0;
            self.world.player.vx = (if self.world.player.aim_dx >= 0.0 { 1.0 } else { -1.0 }) * spd;
        } else if self.world.player.on_ground && self.world.player.vy < -0.2 {
            self.world.player.on_ground = false;
            self.world.player.vy = self.world.player.vy.min(-2.4);
        }
        self.world.player.shade_glint = 12;
        self.world.player.squash = -0.35;
        self.world.fx.shake = self.world.fx.shake.max(2);
        self.world
            .fx.shockwaves
            .push((self.world.player.px, self.world.player.py - 12.0, 11, 0x9DEFFF));
        if self.world.player.vx > 0.2 {
            self.world.player.facing_right = true;
        } else if self.world.player.vx < -0.2 {
            self.world.player.facing_right = false;
        }
        self.spawn_dust(self.world.player.px, self.world.player.py, -self.world.player.vx.signum(), 4);
        // Reactive frost gust streaks pushing away from the Launch direction!
        let lspd = self.world.player.vx.hypot(self.world.player.vy).max(1.0);
        let gx = -self.world.player.vx / lspd;
        let gy = -self.world.player.vy / lspd;
        for i in 0..6i32 {
            let spread = (i as f32 - 2.5) * 0.45;
            self.world.fx.particles.push(crate::types::Particle {
                x: self.world.player.px + gx * 6.0 - gy * spread * 6.0,
                y: self.world.player.py - 12.0 + gy * 6.0 + gx * spread * 6.0,
                vx: gx * (2.2 + (i % 3) as f32 * 0.5) - gy * spread * 0.8,
                vy: gy * (2.2 + (i % 3) as f32 * 0.5) + gx * spread * 0.8,
                color: if i % 2 == 0 { 0xE8FCFF } else { 0x7CF3FF },
                life: 14,
                size: 1,
            });
        }
        self.audio.trigger(Sfx::Dash);
    }


    /// Shared solid-wall X sweep used by BOTH live `resolve_x` and `simulate_aim_preview`.
    /// Returns `Some((clamped_px, push_dir))` when colliding with a vertical solid wall,
    /// using pre-step Y on the leading vertical face and exempting slope support blocks.
    pub(super) fn find_solid_wall_x(
        &self,
        px: f32,
        py: f32,
        prev_y: f32,
        vx: f32,
        vy: f32,
    ) -> Option<(f32, f32)> {
        let y_top = if vy < 0.0 { prev_y } else { py };
        let y_bot = if vy > 0.0 { prev_y } else { py };
        let bot = ((y_bot - 2.0) / 16.0).floor() as i32;
        let top = (((y_top - CUBE_H + 2.0) / 16.0).floor() as i32).min(bot);
        if vx > 0.0 {
            let right = ((px + HALF_W) / 16.0).floor() as i32;
            for ty in top..=bot {
                if self.tile_at(right, ty) == RoomTile::Solid {
                    if ty == bot
                        && (matches!(self.tile_at(right - 1, ty), RoomTile::SlopeUpRight)
                            || matches!(self.tile_at(right, ty - 1), RoomTile::SlopeUpRight)
                            || matches!(
                                self.tile_at((px / 16.0).floor() as i32, ty),
                                RoomTile::SlopeUpRight
                            ))
                    {
                        continue;
                    }
                    return Some((right as f32 * 16.0 - HALF_W, -1.0));
                }
            }
        } else if vx < 0.0 {
            let left = ((px - HALF_W) / 16.0).floor() as i32;
            for ty in top..=bot {
                if self.tile_at(left, ty) == RoomTile::Solid {
                    if ty == bot
                        && (matches!(self.tile_at(left + 1, ty), RoomTile::SlopeUpLeft)
                            || matches!(self.tile_at(left, ty - 1), RoomTile::SlopeUpLeft)
                            || matches!(
                                self.tile_at((px / 16.0).floor() as i32, ty),
                                RoomTile::SlopeUpLeft
                            ))
                    {
                        continue;
                    }
                    return Some(((left + 1) as f32 * 16.0 + HALF_W, 1.0));
                }
            }
        }
        None
    }

    pub(super) fn resolve_x(&mut self, prev_y: f32, was_ground: bool) {
        let Some((clamped_x, push_dir)) = self.find_solid_wall_x(
            self.world.player.px,
            self.world.player.py,
            prev_y,
            self.world.player.vx,
            self.world.player.vy,
        ) else {
            return;
        };
        self.world.player.px = clamped_x;
        let wall_side = if push_dir < 0.0 { 1 } else { -1 };
        if self.world.player.spikes_out && !was_ground {
            self.stick_to_wall(wall_side);
        } else if !was_ground {
            // Default Wall-Slide: smooth, controlled frosty descent + generous Wall-Kick window!
            // Finish any current spin cleanly into the nearest 90° flat face parallel to the wall!
            let fresh_grab = self.world.player.wall_coyote == 0;
            self.world.player.vx = 0.0;
            self.world.player.slide_timer = 0;
            self.world.player.skating = false;
            self.world.player.last_wall = wall_side;
            self.world.player.wall_coyote = 8;
            if fresh_grab {
                self.world.player.squash = -0.18;
            }
            if self.world.player.vy > 1.65 {
                self.world.player.vy = 1.65;
            }
            if self.world.tick % 3 == 0 {
                let wx = self.world.player.px + wall_side as f32 * HALF_W;
                self.spawn_dust(wx, self.world.player.py - 10.0, -wall_side as f32 * 0.55, 1);
                if self.world.tick % 6 == 0 {
                    self.spawn_burst(wx, self.world.player.py - 14.0, 0xE6FCFF, 2);
                }
            }
        } else {
            self.world.player.vx = 0.0;
            self.world.player.slide_timer = 0;
            self.world.player.skating = false;
        }
    }

    pub(super) fn stick_to_wall(&mut self, wall: i8) {
        self.world.player.clinging_wall = wall;
        self.world.player.last_wall = wall;
        self.world.player.wall_coyote = 6;
        self.world.player.jump_launched = false;
        self.world.player.skating = false;
        self.world.player.spike_face = match wall {
            -1 => SpikeFace::Left,
            1 => SpikeFace::Right,
            _ => SpikeFace::Up,
        };
        self.world.player.vx = 0.0;
        self.world.player.vy = 0.0;
        self.world.player.slide_timer = 0;
        self.world.player.slide_cd = 0;
        self.world.player.air_launches_left = self.max_air_launches();
        self.world.player.shade_glint = 10;
        self.world.player.squash = -0.2;
        self.world.player.ang_vel = 0.0;
        self.spawn_burst(
            if wall == 2 {
                self.world.player.px
            } else {
                self.world.player.px + wall as f32 * HALF_W
            },
            if wall == 2 {
                self.world.player.py - CUBE_H
            } else {
                self.world.player.py - 12.0
            },
            0xB8F8FF,
            8,
        );
        self.audio.trigger(Sfx::Deflect);
    }

    /// Minimum launch speed imparted by a 45-degree Ice Prism so a single
    /// bank-shot effortlessly climbs 8-10 tiles (~180 px) without a second jump!
    const PRISM_SPD: f32 = 9.0;

    /// Pure 90-degree mirror reflection across a 45-degree Ice Prism (`/` or `\`),
    /// locked strictly to pure cardinal axes (0°/90°/180°/270°) so every Prism shot is 100% predictable!
    pub(crate) fn reflect_prism(slash: bool, vx: f32, vy: f32) -> (f32, f32) {
        // Snap incoming vector to its dominant cardinal axis first (eliminates unpredictable diagonal spray!)
        let (cx, cy) = if vx.abs() >= vy.abs() {
            (if vx >= 0.0 { 1.0 } else { -1.0 }, 0.0)
        } else {
            (0.0, if vy >= 0.0 { 1.0 } else { -1.0 })
        };
        let (rx, ry) = if slash { (-cy, -cx) } else { (cy, cx) };
        let spd = vx.hypot(vy).max(Self::PRISM_SPD);
        (rx * spd, ry * spd)
    }

    /// Snap the Cube cleanly to a prism's axis while keeping its 20x24 hitbox
    /// completely clear of any adjacent solid ceiling, floor, or wall tiles.
    fn clamp_prism_clearance(&self, tx: i32, ty: i32, px: f32, py: f32) -> (f32, f32) {
        let mut x = px;
        let mut y = py;
        if self.tile_at(tx, ty - 1) == RoomTile::Solid {
            y = y.max(ty as f32 * 16.0 + CUBE_H);
        }
        if self.tile_at(tx, ty + 1) == RoomTile::Solid {
            y = y.min((ty + 1) as f32 * 16.0);
        }
        if self.tile_at(tx - 1, ty) == RoomTile::Solid {
            x = x.max(tx as f32 * 16.0 + HALF_W);
        }
        if self.tile_at(tx + 1, ty) == RoomTile::Solid {
            x = x.min((tx + 1) as f32 * 16.0 - HALF_W);
        }
        (x, y)
    }

    /// Shared swept 45-degree Ice Prism detector used by BOTH live physics and `simulate_aim_preview`.
    /// Checks the Cube's swept center AND forgiving hitbox edges (`±9px` X, `±11px` Y) so grazing
    /// a Prism cleanly snaps you dead-center onto the linked cyan highway!
    pub(super) fn find_prism_hit(
        &self,
        px: f32,
        py: f32,
        vx: f32,
        vy: f32,
    ) -> Option<(i32, i32, RoomTile)> {
        let cy = py - 12.0;
        let mx = px - vx * 0.5;
        let my = cy - vy * 0.5;
        const OFFSETS: [(f32, f32); 5] = [
            (0.0, 0.0),
            (-9.0, 0.0),
            (9.0, 0.0),
            (0.0, -11.0),
            (0.0, 11.0),
        ];
        for (sx_p, sy_p) in [(mx, my), (px, cy)] {
            for (ox, oy) in OFFSETS {
                let tx = ((sx_p + ox) / 16.0).floor() as i32;
                let ty = ((sy_p + oy) / 16.0).floor() as i32;
                let t = self.tile_at(tx, ty);
                if matches!(t, RoomTile::PrismSlash | RoomTile::PrismBackslash) {
                    return Some((tx, ty, t));
                }
            }
        }
        None
    }

    /// Check if a sliding Cube hits a 45-degree Ice Prism tile (2-point sweep prevents
    /// high-speed tunneling at `PRISM_SPD = 9.0`!) and redirect cleanly at 90 degrees!
    pub(super) fn check_prism_reflect(&mut self) -> bool {
        let fast_enough = self.world.player.slide_timer > 0
            || self.world.player.skating
            || self.world.player.vx.hypot(self.world.player.vy) >= 5.0;
        if !fast_enough || self.world.player.prism_cd > 0 {
            return false;
        }
        let Some((tx, ty, t)) = self.find_prism_hit(
            self.world.player.px,
            self.world.player.py,
            self.world.player.vx,
            self.world.player.vy,
        ) else {
            return false;
        };
        let slash = t == RoomTile::PrismSlash;
        let (nvx, nvy) = Self::reflect_prism(slash, self.world.player.vx, self.world.player.vy);
        let p_cx = tx as f32 * 16.0 + 8.0;
        let p_cy = ty as f32 * 16.0 + 8.0;
        let (sx, sy) = self.clamp_prism_clearance(tx, ty, p_cx, p_cy + 12.0);
        self.world.player.px = sx;
        self.world.player.py = sy;
        self.world.player.vx = nvx;
        self.world.player.vy = nvy;
        if nvx > 0.2 {
            self.world.player.facing_right = true;
        } else if nvx < -0.2 {
            self.world.player.facing_right = false;
        }
        self.world.player.on_ground = false;
        self.world.player.jump_launched = false;
        self.world.player.slide_timer = SLIDE_FRAMES.max(60);
        self.world.player.slide_cd = 0;
        self.world.player.is_heavy_launch = true;
        self.world.player.last_launch_banked = true;
        self.world.player.air_launches_left = self.max_air_launches();
        self.world.player.prism_cd = 6;
        self.world.player.shade_glint = 12;
        self.world.player.squash = -0.32;
        let p_dir = if nvx >= 0.0 { 1.0 } else { -1.0 };
        self.apply_bounce_spin(p_dir, nvx, nvy);
        let chain = self.advance_chain();
        self.world.fx.hitstop = if chain >= 4 { 3 } else { 2 };
        self.world.fx.shake = (4 + (chain / 3)).min(6);
        self.world.fx.shockwaves.push((p_cx, p_cy, if chain >= 4 { 20 } else { 15 }, 0x9DEFFF));
        if chain >= 4 {
            self.world.fx.shockwaves.push((p_cx, p_cy, 12, 0xFFFFFF));
        }
        self.spawn_burst(p_cx, p_cy, 0xE8FCFF, if chain >= 4 { 16 } else { 12 });
        if chain >= 2 {
            self.world.fx.dmg_pops.push(DamagePop {
                x: p_cx,
                y: p_cy - 18.0,
                text: format!("CHAIN x{chain}"),
                color: if chain >= 4 { 0xFFF8D6 } else { 0xFFD23F },
                life: 48,
            });
        }
        self.audio.trigger_prism_bank(chain);
        true
    }

    /// Cash out a high air-chain (`bell_pitch_step >= 3`) on landing with a crisp pop & chime.
    fn cash_out_air_chain(&mut self) {
        let chain = self.world.player.bell_pitch_step;
        let bells = self.world.player.bells_in_chain;
        if chain > self.world.progress.max_chain {
            self.world.progress.max_chain = chain;
        }
        if chain >= 3 {
            let px = self.world.player.px;
            let py = self.world.player.py;
            let col = if chain >= 10 { 0xFFF8D6 } else { 0xFFD23F };
            if chain >= 10 {
                // Proud shades star-glint & stretch on huge cash-outs!
                self.world.player.shade_glint = 22;
                self.world.player.squash = 0.28;
            }
            self.world.fx.dmg_pops.push(DamagePop {
                x: px,
                y: py - 30.0,
                text: format!("CHAIN x{chain}!"),
                color: col,
                life: 58,
            });
            if bells >= 10 {
                self.world.fx.dmg_pops.push(DamagePop {
                    x: px,
                    y: py - 44.0,
                    text: format!("YOU REALLY BELLED! ({bells})"),
                    color: 0xFFD23F,
                    life: 84,
                });
            } else if chain >= 10 {
                const QUIPS: [&str; 5] = [
                    "Um, The Cube does not even know how The Cube did that.",
                    "Enemy gravity eliminated, yeah.",
                    "Tactical bell ready for launch, yeah.",
                    "Friendly Cube spy plane above.",
                    "Um, Ashton better have gotten that.",
                ];
                let line = QUIPS[(self.world.tick as usize) % QUIPS.len()];
                self.world.fx.dmg_pops.push(DamagePop {
                    x: px,
                    y: py - 44.0,
                    text: line.into(),
                    color: 0x9DEFFF,
                    life: 78,
                });
            }
            self.world.fx.shockwaves.push((px, py - 2.0, 14, col));
            self.spawn_burst(px, py - 4.0, col, if chain >= 10 { 14 } else { 8 });
            self.audio.trigger(Sfx::Pickup);
        }
        self.reset_chain();
    }

    /// Pure Ice Kicker launch calculation shared by live physics and `simulate_aim_preview`.
    pub(super) fn compute_ice_kicker(tile: RoomTile, vx: f32, fast: bool) -> Option<(f32, f32)> {
        if !fast {
            return None;
        }
        let dir = match tile {
            RoomTile::KickerRight | RoomTile::SlopeUpRight if vx > 2.0 => 1.0,
            RoomTile::KickerLeft | RoomTile::SlopeUpLeft if vx < -2.0 => -1.0,
            _ => return None,
        };
        let t = ((vx.abs() - 2.0) / 4.6).clamp(0.0, 1.0);
        let speed = vx.abs().max(4.6).min(7.5);
        let vy = -(5.4 + t * 2.8);
        Some((dir * speed, vy))
    }

    /// Shared slope/kicker launch probe: checks the Cube's lower body AND the top lip directly
    /// under its feet when riding off an adjacent `SlopeUpRight`/`SlopeUpLeft` (e.g. R04 `(26,21)->(27,21)`).
    /// Only triggers at the **lip/end** of an upward slope (never mid-climb when another slope continues ahead!).
    fn find_ice_kicker(&self, px: f32, py: f32, vx: f32, vy: f32, fast: bool) -> Option<(i32, f32, f32)> {
        let tx = (px / 16.0).floor() as i32;
        let ty = ((py - 4.0) / 16.0).floor() as i32;
        let tile = self.tile_at(tx, ty);
        if let Some((nvx, nvy)) = Self::compute_ice_kicker(tile, vx, fast) {
            let dir = if nvx >= 0.0 { 1 } else { -1 };
            let next_up = self.tile_at(tx + dir, ty - 1);
            let continues = matches!(
                (dir, next_up),
                (1, RoomTile::SlopeUpRight | RoomTile::KickerRight)
                    | (-1, RoomTile::SlopeUpLeft | RoomTile::KickerLeft)
            );
            if !continues {
                return Some((ty, nvx, nvy));
            }
        }
        if vy >= -0.2 && tile != RoomTile::Solid {
            let ty2 = ((py + 1.0) / 16.0).floor() as i32;
            let lip_y = ty2 as f32 * 16.0;
            if py >= lip_y - 2.0 && py <= lip_y + 2.0 {
                let tile2 = self.tile_at(tx, ty2);
                if let Some((nvx, nvy)) = Self::compute_ice_kicker(tile2, vx, fast) {
                    let dir = if nvx >= 0.0 { 1 } else { -1 };
                    let next_up = self.tile_at(tx + dir, ty2 - 1);
                    let continues = matches!(
                        (dir, next_up),
                        (1, RoomTile::SlopeUpRight | RoomTile::KickerRight)
                            | (-1, RoomTile::SlopeUpLeft | RoomTile::KickerLeft)
                    );
                    if !continues {
                        return Some((ty2, nvx, nvy));
                    }
                }
            }
        }
        None
    }

    /// One-way stone launch slope lip: zero `Hold Down` gimmick!
    /// Launches when you actively `Dash` (`slide_timer > 0`), press/buffer `Jump` (`jump_buf > 0`),
    /// or carry real downhill shred speed (`>= 5.5`, e.g. Glacier Run ski-jump!).
    pub(super) fn check_ice_kicker(&mut self) -> bool {
        if self.world.player.prism_cd > 0 {
            return false;
        }
        let fast = self.world.player.slide_timer > 0
            || self.world.player.jump_buf > 0
            || self.world.player.vx.abs() >= 5.5;
        let Some((ty, nvx, nvy)) = self.find_ice_kicker(
            self.world.player.px,
            self.world.player.py,
            self.world.player.vx,
            self.world.player.vy,
            fast,
        ) else {
            return false;
        };
        self.world.player.vx = nvx;
        self.world.player.vy = nvy;
        self.world.player.py = (ty as f32 * 16.0).min(self.world.player.py);
        self.world.player.on_ground = false;
        self.world.player.jump_launched = false;
        self.world.player.skating = true;
        // Arm slide_timer generously so Kicker ski-jumps soar cleanly into Bells & 45° Prisms!
        self.world.player.slide_timer = 22;
        self.world.player.slide_cd = 0;
        self.world.player.air_launches_left = self.max_air_launches();
        self.world.player.prism_cd = 8;
        self.world.player.shade_glint = 10;
        self.world.player.squash = 0.44;
        let k_dir = if nvx >= 0.0 { 1.0 } else { -1.0 };
        self.world.player.ang_vel = (k_dir * (0.14 + nvx.hypot(nvy) * 0.032)).clamp(-0.48, 0.48);
        self.world.fx.shake = self.world.fx.shake.max(2);
        self.world.fx.shockwaves.push((self.world.player.px, self.world.player.py - 6.0, 12, 0x70FFDF));
        self.spawn_burst(self.world.player.px, self.world.player.py - 4.0, 0x9DEFFF, 12);
        self.audio.trigger(Sfx::Jump);
        true
    }

    /// Shared wall ricochet velocity calculation for live physics and aim preview.
    pub(super) fn compute_wall_ricochet(dir: f32, vx: f32) -> f32 {
        dir * (vx.abs() * 0.94).max(4.4)
    }

    /// Shared floor bounce calculation — disabled so landing from any angle flows cleanly
    /// along the floor without random pinball pop-ups (Bells & Prisms own all bouncing!).
    pub(super) fn compute_floor_bounce(_vy: f32, _slide_timer: u8) -> Option<(f32, u8)> {
        None
    }

    /// Shared ceiling bounce calculation for live physics and aim preview.
    pub(super) fn compute_ceiling_bounce(vy: f32, slide_timer: u8) -> Option<(f32, u8)> {
        if slide_timer > 0 && vy < -1.8 {
            Some(((-vy * 0.78).max(2.6), slide_timer.max(12).min(20)))
        } else {
            None
        }
    }

    /// Shared per-frame slide drag & gravity step used by `simulate_aim_preview`.
    pub(super) fn step_slide_gravity(
        mut vx: f32,
        mut vy: f32,
        on_ground: bool,
        mut slide_timer: u8,
        skating: bool,
    ) -> (f32, f32, u8) {
        let was_sliding = slide_timer > 0;
        if slide_timer > 0 {
            slide_timer -= 1;
        }
        // Horizontal cardinal Prism laser rail: zero gravity until hitting the next Prism/wall/jump (up to 60f)!
        if slide_timer > 0 && vy.abs() < 0.05 && vx.abs() > 7.5 {
            return (vx, 0.0, slide_timer);
        }
        let grav = if was_sliding {
            if on_ground {
                vx *= 0.985;
            }
            if slide_timer > 0 {
                GRAVITY * 0.58
            } else {
                GRAVITY
            }
        } else {
            if on_ground {
                vx *= 0.68;
                if vx.abs() < 0.25 {
                    vx = 0.0;
                }
            } else {
                vx *= if skating { 0.988 } else { 0.92 };
            }
            if vy > 1.2 {
                GRAVITY * 1.14
            } else {
                GRAVITY
            }
        };
        if vy.abs() > 0.25 || !on_ground {
            vy = (vy + grav).min(MAX_FALL);
        }
        (vx, vy, slide_timer)
    }

    pub(super) fn ricochet_x(&mut self, dir: f32) {
        self.world.player.wall_hit_cd = 6;
        self.world.player.vx = Self::compute_wall_ricochet(dir, self.world.player.vx);
        self.world.player.facing_right = dir > 0.0;
        self.world.player.slide_timer = (self.world.player.slide_timer + 6).min(SLIDE_FRAMES);
        self.world.player.last_launch_banked = true;
        self.world.player.shade_glint = 10;
        self.world.player.squash = -0.34;
        self.apply_bounce_spin(dir, self.world.player.vx, self.world.player.vy);
        self.world.fx.hitstop = 2;
        self.world.fx.shake = 3;
        self.world.fx.shockwaves.push((
            self.world.player.px - dir * HALF_W,
            self.world.player.py - 12.0,
            10,
            0x9DEFFF,
        ));
        self.audio.trigger(Sfx::Bank);
        self.spawn_burst(
            self.world.player.px - dir * HALF_W,
            self.world.player.py - 12.0,
            0x9DEFFF,
            7,
        );
    }

    pub(super) fn resolve_aim_dir(
        analog_x: f32,
        analog_y: f32,
        left: bool,
        right: bool,
        up: bool,
        down: bool,
        facing_right: bool,
    ) -> (f32, f32) {
        let amag = (analog_x * analog_x + analog_y * analog_y).sqrt();
        if amag > 0.22 {
            return (analog_x / amag, analog_y / amag);
        }
        let mut dx: f32 = if right && !left {
            1.0
        } else if left && !right {
            -1.0
        } else {
            0.0
        };
        let dy: f32 = if up && !down {
            -1.0
        } else if down && !up {
            1.0
        } else {
            0.0
        };
        if dx == 0.0 && dy == 0.0 {
            dx = if facing_right { 1.0 } else { -1.0 };
        }
        let len = (dx * dx + dy * dy).sqrt().max(1.0);
        (dx / len, dy / len)
    }

    /// Exact 1-frame trajectory simulator in logical world units.
    pub fn simulate_aim_preview(&self) -> (Vec<(f32, f32, bool)>, Option<(f32, f32)>) {
        let mut pts = Vec::with_capacity(28);
        let mut bounce_pt = None;
        let spd = SLIDE_SPD + self.world.progress.stats.launch_bonus;
        let mut px = self.world.player.px;
        let mut py = self.world.player.py;
        let mut vx = self.world.player.aim_dx * spd;
        let mut vy = self.world.player.aim_dy * spd;
        let mut on_ground = self.world.player.on_ground;
        if on_ground && vy > 0.0 {
            vy = 0.0;
            vx = (if self.world.player.aim_dx >= 0.0 { 1.0 } else { -1.0 }) * spd;
        } else if on_ground && vy < -0.2 {
            on_ground = false;
            vy = vy.min(-2.4);
        }
        let mut bounced = false;
        let mut prism_bounces = 0u8;
        let mut sim_prism_cd = self.world.player.prism_cd;
        let mut sim_wall_cd = self.world.player.wall_hit_cd;
        let mut sim_enemy_cd = 0u8;
        let cur = self.world.cur_room;
        let bumpers = &self.world.rooms[cur].bumpers;
        let mut bell_cds: Vec<u8> = bumpers.iter().map(|b| b.hit_flash).collect();
        let mut sim_facing_right = self.world.player.facing_right;
        let barriers = &self.world.rooms[cur].barriers;
        let mut sim_slide_timer = SLIDE_FRAMES;
        let mut sim_skating = self.world.player.skating;

        let max_frames = if self.world.progress.stats.refraction_lens { 52u8 } else { 36u8 };
        for frame in 1..=max_frames {
            let (nvx, nvy, nst) =
                Self::step_slide_gravity(vx, vy, on_ground, sim_slide_timer, sim_skating);
            vx = nvx;
            vy = nvy;
            sim_slide_timer = nst;
            if vx > 0.1 {
                sim_facing_right = true;
            } else if vx < -0.1 {
                sim_facing_right = false;
            }

            px += vx;
            let prev_y = py;
            py += vy;
            sim_prism_cd = sim_prism_cd.saturating_sub(1);
            sim_wall_cd = sim_wall_cd.saturating_sub(1);
            sim_enemy_cd = sim_enemy_cd.saturating_sub(1);
            for cd in &mut bell_cds {
                *cd = cd.saturating_sub(1);
            }

            // Match live physics order using shared `find_prism_hit` & `find_ice_kicker` helpers!
            let prism_hit = if sim_prism_cd == 0 && prism_bounces < 2 && sim_slide_timer > 0 {
                self.find_prism_hit(px, py, vx, vy)
            } else {
                None
            };
            if let Some((p_tx, p_ty, pt)) = prism_hit {
                let (nvx, nvy) = Self::reflect_prism(pt == RoomTile::PrismSlash, vx, vy);
                let (sx, sy) = self.clamp_prism_clearance(
                    p_tx,
                    p_ty,
                    p_tx as f32 * 16.0 + 8.0,
                    p_ty as f32 * 16.0 + 20.0,
                );
                px = sx;
                py = sy;
                vx = nvx;
                vy = nvy;
                on_ground = false;
                sim_slide_timer = SLIDE_FRAMES.max(60);
                sim_prism_cd = 6;
                prism_bounces += 1;
                bounced = true;
                if bounce_pt.is_none() {
                    bounce_pt = Some((px, py - 12.0));
                }
                pts.push((px, py - 12.0, true));
                continue;
            }
            if sim_prism_cd == 0 {
                let fast = sim_skating || sim_slide_timer > 0 || vx.abs() >= 3.0;
                if let Some((k_ty, nvx, nvy)) = self.find_ice_kicker(px, py, vx, vy, fast) {
                    vx = nvx;
                    vy = nvy;
                    py = (k_ty as f32 * 16.0).min(py);
                    on_ground = false;
                    sim_skating = true;
                    sim_slide_timer = 22;
                    sim_prism_cd = 8;
                    bounced = true;
                    if bounce_pt.is_none() {
                        bounce_pt = Some((px, py - 6.0));
                    }
                    pts.push((px, py - 12.0, true));
                    continue;
                }
            }
            if !self.world.player.spikes_out {
                if let Some(bar) = barriers.iter().find(|bar| {
                    !bar.broken
                        && px + HALF_W > bar.x - bar.w * 0.5
                        && px - HALF_W < bar.x + bar.w * 0.5
                        && py > bar.y - bar.h
                        && (py - 22.0) < bar.y
                }) {
                    if !bounced {
                        let push = if px < bar.x { -1.0 } else { 1.0 };
                        px = if push < 0.0 {
                            bar.x - bar.w * 0.5 - HALF_W - 1.0
                        } else {
                            bar.x + bar.w * 0.5 + HALF_W + 1.0
                        };
                        vx = Self::compute_wall_ricochet(push, vx);
                        sim_facing_right = push > 0.0;
                        sim_slide_timer = (sim_slide_timer + 6).min(SLIDE_FRAMES);
                        bounced = true;
                        if bounce_pt.is_none() {
                            bounce_pt = Some((bar.x, py - 12.0));
                        }
                    } else {
                        break;
                    }
                }
            }
            if let Some((clamped_x, push_dir)) = self.find_solid_wall_x(px, py, prev_y, vx, vy) {
                px = clamped_x;
                if self.world.player.spikes_out && !on_ground {
                    if bounce_pt.is_none() {
                        bounce_pt = Some((px - push_dir * HALF_W, py - 12.0));
                    }
                    pts.push((px, py - 12.0, true));
                    break;
                } else {
                    // Plain walls stop cleanly into Wall-Slide (matches live physics 1:1!)
                    pts.push((px, py - 12.0, false));
                    break;
                }
            }

            on_ground = false;
            let l_tx = ((px - HALF_W + 2.0) / 16.0).floor() as i32;
            let r_tx = ((px + HALF_W - 2.0) / 16.0).floor() as i32;
            if vy >= 0.0 {
                let bot = (py / 16.0).floor() as i32;
                for tx in l_tx..=r_tx {
                    let t = self.tile_at(tx, bot);
                    let hit_plat = t == RoomTile::Platform && prev_y <= bot as f32 * 16.0 + 4.0;
                    if t == RoomTile::Solid || hit_plat {
                        py = bot as f32 * 16.0;
                        if let Some((bvy, bst)) = Self::compute_floor_bounce(vy, sim_slide_timer) {
                            vy = bvy;
                            sim_slide_timer = bst;
                            bounced = true;
                            if bounce_pt.is_none() {
                                bounce_pt = Some((px, py));
                            }
                        } else {
                            vy = 0.0;
                            on_ground = true;
                        }
                        break;
                    } else if t == RoomTile::Spike {
                        let spike_pogo = self.world.player.spikes_out
                            && self.world.player.spike_face == crate::types::SpikeFace::Down;
                        if sim_slide_timer > 0 || spike_pogo {
                            py = bot as f32 * 16.0;
                            vy = -6.2;
                            bounced = true;
                            if bounce_pt.is_none() {
                                bounce_pt = Some((px, py));
                            }
                            break;
                        } else if py >= bot as f32 * 16.0 + 7.0
                            && px + HALF_W - 4.0 >= tx as f32 * 16.0 + 3.0
                            && px - HALF_W + 4.0 <= (tx + 1) as f32 * 16.0 - 3.0
                        {
                            pts.push((px, py - 12.0, false));
                            return (pts, bounce_pt);
                        }
                    }
                }
            } else {
                let top = ((py - CUBE_H) / 16.0).floor() as i32;
                if (l_tx..=r_tx).any(|tx| self.tile_at(tx, top) == RoomTile::Solid) {
                    py = (top + 1) as f32 * 16.0 + CUBE_H;
                    if self.world.player.spikes_out {
                        if bounce_pt.is_none() {
                            bounce_pt = Some((px, py - CUBE_H));
                        }
                        pts.push((px, py - 12.0, true));
                        break;
                    } else if let Some((bvy, bst)) = Self::compute_ceiling_bounce(vy, sim_slide_timer) {
                        vy = bvy;
                        sim_slide_timer = bst;
                        bounced = true;
                        if bounce_pt.is_none() {
                            bounce_pt = Some((px, py - CUBE_H));
                        }
                    } else {
                        vy = 0.0;
                    }
                }
            }

            let cy = py - 12.0;
            if let Some((bi, b)) = bumpers
                .iter()
                .enumerate()
                .find(|(bi, b)| bell_cds[*bi] == 0 && (px - b.x).hypot(cy - b.y) < b.r + 11.0)
            {
                bell_cds[bi] = 12;
                let (nvx, nvy) = Self::compute_bell_bounce(vx, vy, sim_facing_right);
                vx = nvx;
                vy = nvy;
                if vx > 0.1 {
                    sim_facing_right = true;
                } else if vx < -0.1 {
                    sim_facing_right = false;
                }
                sim_slide_timer = 18;
                bounced = true;
                if bounce_pt.is_none() {
                    bounce_pt = Some((b.x, b.y));
                }
                pts.push((b.x, b.y, true));
                continue;
            }
            if sim_enemy_cd == 0 {
                let base_dmg = 2 + self.world.progress.stats.bonus_damage;
                let mut hit = None;
                for e in &self.world.enemies {
                    if !e.alive {
                        continue;
                    }
                    let (ehw, eh) = Self::enemy_hitbox(e.kind);
                    let ey_mid = if e.kind == crate::rooms::EnemyKind::CenserWisp {
                        e.y
                    } else {
                        e.y - eh * 0.5
                    };
                    if (px - e.x).abs() < HALF_W + ehw && (cy - ey_mid).abs() < 12.0 + eh * 0.5 {
                        let dx_foe = e.x - px;
                        let dy_foe = ey_mid - cy;
                        let spike_aligned = self.world.player.spikes_out
                            && match self.world.player.spike_face {
                                SpikeFace::Right => dx_foe >= -4.0,
                                SpikeFace::Left => dx_foe <= 4.0,
                                SpikeFace::Down => dy_foe >= -4.0,
                                SpikeFace::Up => dy_foe <= 4.0,
                            };
                        let b_dir = if px < e.x { -1.0 } else { 1.0 };
                        let from_above = vy > 0.2 && !on_ground && (py - 4.0) < ey_mid + 4.0;
                            let blocked_by_shield =
                                e.kind == crate::rooms::EnemyKind::ShieldAcolyte
                                    && ((px >= e.x) == e.facing_right)
                                    && !from_above
                                    && !spike_aligned;
                            let dmg = if blocked_by_shield {
                                0
                            } else if spike_aligned {
                                base_dmg + 2
                            } else {
                                base_dmg
                            };
                            let refreshes_air = e.kind == crate::rooms::EnemyKind::CenserWisp;
                            let will_kill = dmg > 0
                                && e.hp <= dmg
                                && e.kind != crate::rooms::EnemyKind::KilnWarden;
                            if let Some((nvx, nvy, st)) = Self::compute_enemy_bounce(
                                b_dir,
                                vx,
                                blocked_by_shield,
                                refreshes_air,
                                will_kill,
                            ) {
                                hit = Some((e.x, ey_mid, nvx, nvy, st));
                                break;
                            }
                        }
                    }
                    if let Some((ex, ey, nvx, nvy, st)) = hit {
                        vx = nvx;
                        vy = nvy;
                        sim_slide_timer = st;
                        sim_enemy_cd = 7;
                        bounced = true;
                        bounce_pt = Some((ex, ey));
                        pts.push((px, py - 12.0, true));
                        continue;
                    }
                }

            if frame % 2 == 0 {
                pts.push((px, py - 12.0, bounced));
            }
        }
        (pts, bounce_pt)
    }

    pub(crate) fn resolve_y(&mut self, prev_y: f32, drop_through: bool, was_ground: bool) {
        let left = ((self.world.player.px - HALF_W + 2.0) / 16.0).floor() as i32;
        let right = ((self.world.player.px + HALF_W - 2.0) / 16.0).floor() as i32;
        if self.world.player.vy >= 0.0 {
            let bot = (self.world.player.py / 16.0).floor() as i32;
            for tx in left..=right {
                let t = self.tile_at(tx, bot);
                let hit_plat =
                    t == RoomTile::Platform && !drop_through && prev_y <= bot as f32 * 16.0 + 4.0;
                if t == RoomTile::Solid || hit_plat {
                    let impact_vy = self.world.player.vy;
                    let was_air = !was_ground;
                    self.world.player.py = bot as f32 * 16.0;
                    if let Some((bvy, bst)) =
                        Self::compute_floor_bounce(self.world.player.vy, self.world.player.slide_timer)
                    {
                        self.world.player.vy = bvy;
                        self.world.player.jump_launched = false;
                        self.world.player.slide_timer = bst;
                        self.world.player.last_launch_banked = true;
                        self.world.player.air_launches_left = self.max_air_launches();
                        self.world.player.squash = -0.35;
                        let spin_dir = if self.world.player.vx >= 0.0 { 1.0 } else { -1.0 };
                        self.apply_bounce_spin(spin_dir, self.world.player.vx, self.world.player.vy);
                        self.world.fx.shake = self.world.fx.shake.max(2);
                        self.world.fx.shockwaves.push((self.world.player.px, self.world.player.py - 2.0, 11, 0x9DEFFF));
                        self.spawn_burst(self.world.player.px, self.world.player.py - 2.0, 0x9DEFFF, 6);
                        if self.world.fx.frost_marks.len() < 48 {
                            self.world.fx.frost_marks.push(crate::types::FrostMark {
                                x: self.world.player.px - 4.0,
                                y: self.world.player.py,
                                w: 8,
                                life: 120,
                                max_life: 120,
                            });
                        }
                        self.audio.trigger(Sfx::Bank);
                    } else {
                        self.world.player.vy = 0.0;
                        self.world.player.jump_launched = false;
                        self.world.player.on_ground = true;
                        self.world.player.last_launch_banked = false;
                        self.world.player.air_launches_left = self.max_air_launches();
                        self.cash_out_air_chain();
                        if was_air && impact_vy >= 2.2 {
                            let dust_n = if impact_vy > 5.0 { 6 } else { 3 };
                            self.spawn_dust(self.world.player.px, self.world.player.py, 0.0, dust_n);
                            self.world.player.squash =
                                self.world.player.squash.min(-(impact_vy * 0.045).clamp(0.10, 0.34));
                            if impact_vy > 6.5 {
                                self.world.fx.shake = self.world.fx.shake.max(2);
                                self.world.fx.shockwaves.push((
                                    self.world.player.px,
                                    self.world.player.py - 1.0,
                                    9,
                                    0xD8F8FF,
                                ));
                            }
                        }
                    }
                    break;
                } else if t == RoomTile::Spike {
                    let spike_pogo = self.world.player.spikes_out
                        && self.world.player.spike_face == SpikeFace::Down;
                    if self.world.player.slide_timer > 0 || spike_pogo {
                        // Generous full-tile pogo bounce so downward spike-pogo feels effortless!
                        self.world.player.py = bot as f32 * 16.0;
                        self.world.player.vy = -6.2;
                        self.world.player.jump_launched = false;
                        self.world.player.air_launches_left = self.max_air_launches();
                        self.audio.trigger(Sfx::Deflect);
                        self.spawn_burst(self.world.player.px, self.world.player.py - 2.0, 0x9DEFFF, 6);
                    } else if self.world.player.hurt_timer > 0 {
                        // Never tunnel through spikes into the solid floor beneath during i-frames!
                        self.world.player.py = bot as f32 * 16.0;
                        self.world.player.vy = 0.0;
                        self.world.player.on_ground = true;
                    } else {
                        // Modern forgiving spike damage hitbox: spikes are drawn at `y + 7..16`, so
                        // ignore the top 7px of empty air and inset horizontal edges by 3px!
                        let spike_tip_y = bot as f32 * 16.0 + 7.0;
                        let tx_l = tx as f32 * 16.0 + 3.0;
                        let tx_r = (tx + 1) as f32 * 16.0 - 3.0;
                        let px_l = self.world.player.px - (HALF_W - 4.0);
                        let px_r = self.world.player.px + (HALF_W - 4.0);
                        if self.world.player.py < spike_tip_y || px_r <= tx_l || px_l >= tx_r {
                            continue;
                        }
                        self.world.player.py = spike_tip_y;
                        self.world.player.vy = 0.0;
                        self.hurt_player_dmg(1);
                    }
                    break;
                }
            }
        } else {
            let top = ((self.world.player.py - CUBE_H) / 16.0).floor() as i32;
            let hit_l = self.tile_at(left, top) == RoomTile::Solid;
            let hit_r = self.tile_at(right, top) == RoomTile::Solid;
            // Celeste-style ceiling corner nudge: if barely clipping 1..=6px of a single corner, slip around it!
            let nudged = if hit_l && !hit_r && self.world.player.slide_timer == 0 && !self.world.player.spikes_out {
                let overlap = (left + 1) as f32 * 16.0 - (self.world.player.px - HALF_W + 2.0);
                if overlap > 0.0 && overlap <= 6.0 {
                    self.world.player.px += overlap + 0.5;
                    true
                } else {
                    false
                }
            } else if hit_r && !hit_l && self.world.player.slide_timer == 0 && !self.world.player.spikes_out {
                let overlap = (self.world.player.px + HALF_W - 2.0) - right as f32 * 16.0;
                if overlap > 0.0 && overlap <= 6.0 {
                    self.world.player.px -= overlap + 0.5;
                    true
                } else {
                    false
                }
            } else {
                false
            };
            if !nudged {
                for tx in left..=right {
                    if self.tile_at(tx, top) == RoomTile::Solid {
                        self.world.player.py = (top + 1) as f32 * 16.0 + CUBE_H;
                        if self.world.player.spikes_out {
                            self.stick_to_wall(2);
                        } else if let Some((bvy, bst)) = Self::compute_ceiling_bounce(
                            self.world.player.vy,
                            self.world.player.slide_timer,
                        ) {
                            self.world.player.vy = bvy;
                            self.world.player.slide_timer = bst;
                            self.world.player.last_launch_banked = true;
                            self.world.player.squash = -0.32;
                            let spin_dir = if self.world.player.vx >= 0.0 { -1.0 } else { 1.0 };
                            self.apply_bounce_spin(spin_dir, self.world.player.vx, self.world.player.vy);
                            self.world.player.shade_glint = 10;
                            self.world.fx.shake = self.world.fx.shake.max(2);
                            self.world.fx.shockwaves.push((
                                self.world.player.px,
                                self.world.player.py - CUBE_H + 2.0,
                                11,
                                0x9DEFFF,
                            ));
                            self.spawn_burst(
                                self.world.player.px,
                                self.world.player.py - CUBE_H + 2.0,
                                0x9DEFFF,
                                6,
                            );
                            self.audio.trigger(Sfx::Bank);
                        } else {
                            self.world.player.vy = 0.0;
                        }
                        break;
                    }
                }
            }
        }
    }

    /// Exact surface Y coordinate on a 45-degree skiable stone slope tile at world `px`.
    pub(super) fn slope_floor_y(tile: RoomTile, tx: i32, ty: i32, px: f32) -> Option<f32> {
        let u = (px - tx as f32 * 16.0).clamp(0.0, 16.0);
        match tile {
            RoomTile::SlopeUpRight | RoomTile::KickerRight => Some((ty + 1) as f32 * 16.0 - u),
            RoomTile::SlopeUpLeft | RoomTile::KickerLeft => Some(ty as f32 * 16.0 + u),
            _ => None,
        }
    }

    /// Returns true if the Cube is standing squarely on a one-way `Platform` (no `Solid` support).
    pub(super) fn is_standing_on_platform(&self) -> bool {
        if !self.world.player.on_ground {
            return false;
        }
        let left = ((self.world.player.px - HALF_W + 2.0) / 16.0).floor() as i32;
        let right = ((self.world.player.px + HALF_W - 2.0) / 16.0).floor() as i32;
        let bot = (self.world.player.py / 16.0).floor() as i32;
        let mut on_plat = false;
        for tx in left..=right {
            match self.tile_at(tx, bot) {
                RoomTile::Solid => return false,
                RoomTile::Platform => on_plat = true,
                _ => {}
            }
        }
        on_plat
    }

    /// Smoothly adheres The Cube to 45-degree stone slopes (`/` and `\`) and converts
    /// downhill intent or `Down` dive-pumping into silky momentum without fighting uphill climbs!
    pub(super) fn resolve_slope(
        &mut self,
        was_ground: bool,
        left_now: bool,
        right_now: bool,
        _down_now: bool,
    ) -> Option<RoomTile> {
        if self.world.player.vy < -0.5 || self.world.player.clinging_wall != 0 {
            return None;
        }
        let tx = (self.world.player.px / 16.0).floor() as i32;
        let ty_min = ((self.world.player.py - 14.0) / 16.0).floor() as i32;
        let ty_max = ((self.world.player.py + 12.0) / 16.0).floor() as i32;

        let mut best: Option<(RoomTile, f32, f32)> = None;
        for ty in ty_min..=ty_max {
            let t = self.tile_at(tx, ty);
            let Some(fy) = Self::slope_floor_y(t, tx, ty, self.world.player.px) else {
                continue;
            };
            let dist = (self.world.player.py - fy).abs();
            let hit = if was_ground {
                self.world.player.py >= fy - 12.0 && self.world.player.py <= fy + 14.0
            } else {
                self.world.player.py >= fy - 3.0 && self.world.player.py <= fy + 12.0
            };
            if hit && best.map_or(true, |b| dist < b.2) {
                best = Some((t, fy, dist));
            }
        }

        let Some((tile, fy, _)) = best else {
            return None;
        };
        self.world.player.py = fy;
        self.world.player.vy = 0.0;
        self.world.player.jump_launched = false;
        self.world.player.on_ground = true;
        self.world.player.last_launch_banked = false;
        self.world.player.air_launches_left = self.max_air_launches();
        self.cash_out_air_chain();

        let downhill_dir = match tile {
            RoomTile::SlopeUpLeft | RoomTile::KickerLeft => 1.0,
            RoomTile::SlopeUpRight | RoomTile::KickerRight => -1.0,
            _ => 0.0,
        };
        if downhill_dir != 0.0 {
            let moving_downhill =
                (downhill_dir > 0.0 && right_now && !left_now)
                    || (downhill_dir < 0.0 && left_now && !right_now);
            let moving_uphill =
                (downhill_dir > 0.0 && left_now && !right_now)
                    || (downhill_dir < 0.0 && right_now && !left_now);
            let walk_spd = super::WALK_SPD + self.world.progress.stats.skate_bonus * 0.45;

            if moving_downhill || self.world.player.vx * downhill_dir > 0.25 {
                // Smooth automatic downhill acceleration — zero `Hold Down` gimmick required!
                self.world.player.vx = (self.world.player.vx + downhill_dir * 0.42).clamp(-8.4, 8.4);
                if self.world.player.vx.abs() > 1.2 {
                    self.world.player.skating = true;
                }
            } else if moving_uphill {
                // Natural uphill physics: no artificial uphill turbo!
                // Running uphill settles gently below flat-ground run speed, and gravity bleeds excess speed.
                let uphill_dir = -downhill_dir;
                let uphill_cap = (walk_spd * 0.85).max(2.6);
                if self.world.player.vx.abs() > uphill_cap {
                    self.world.player.vx += downhill_dir * 0.09;
                    if self.world.player.vx.abs() < uphill_cap {
                        self.world.player.vx = uphill_dir * uphill_cap;
                    }
                } else {
                    self.world.player.vx =
                        (self.world.player.vx + uphill_dir * 0.14).clamp(-uphill_cap, uphill_cap);
                }
            } else if self.world.player.vx.abs() < 1.8 {
                // Stay calmly planted when standing idle on a slope instead of creeping backward!
                self.world.player.vx *= 0.6;
                if self.world.player.vx.abs() < 0.25 {
                    self.world.player.vx = 0.0;
                }
            }
            // Landing cleanly from mid-air onto a downslope triggers a speed surge!
            if !was_ground && self.world.player.vx * downhill_dir > 1.2 {
                self.world.player.vx =
                    (self.world.player.vx + downhill_dir * 1.45).clamp(-8.4, 8.4);
                self.world.player.skating = true;
                self.world.player.squash = -0.34;
                self.world.player.ang_vel = 0.0;
                self.world.player.shade_glint = 12;
                self.world.fx.shake = self.world.fx.shake.max(2);
                self.world
                    .fx
                    .shockwaves
                    .push((self.world.player.px, self.world.player.py - 4.0, 14, 0x9DEFFF));
                self.spawn_burst(self.world.player.px, self.world.player.py - 2.0, 0xE8FCFF, 10);
                self.audio.trigger_bounce(1);
            }
            if self.world.player.vx.abs() > 4.2 && self.world.tick % 4 == 0 {
                self.spawn_dust(
                    self.world.player.px,
                    self.world.player.py,
                    -self.world.player.vx.signum() * 0.7,
                    1,
                );
            }
        }
        Some(tile)
    }

    pub(super) fn update_closed_gates(&mut self) {
        let cur = self.world.cur_room;
        let rw = self.world.rooms[cur].w as f32 * 16.0;
        let boss_locked = self.room_boss_locked();
        let closed_doors: Vec<(DoorSide, usize)> = self.world.rooms[cur]
            .doors
            .iter()
            .filter(|d| self.is_door_link_closed(d) || boss_locked)
            .map(|d| (d.side, d.pos))
            .collect();

        for (side, pos) in closed_doors {
            match side {
                DoorSide::Left => {
                    let in_span = self.world.player.py >= pos as f32 * 16.0
                        && self.world.player.py <= (pos + 5) as f32 * 16.0;
                    if in_span && self.world.player.px < 20.0 + HALF_W {
                        self.world.player.px = 20.0 + HALF_W;
                        if self.world.player.slide_timer > 0 && self.world.player.vx < 0.0 {
                            self.ricochet_x(1.0);
                        } else {
                            self.world.player.vx = self.world.player.vx.max(0.0);
                            self.world.player.skating = false;
                        }
                    }
                }
                DoorSide::Right => {
                    let in_span = self.world.player.py >= pos as f32 * 16.0
                        && self.world.player.py <= (pos + 5) as f32 * 16.0;
                    if in_span && self.world.player.px > rw - 20.0 - HALF_W {
                        self.world.player.px = rw - 20.0 - HALF_W;
                        if self.world.player.slide_timer > 0 && self.world.player.vx > 0.0 {
                            self.ricochet_x(-1.0);
                        } else {
                            self.world.player.vx = self.world.player.vx.min(0.0);
                            self.world.player.skating = false;
                        }
                    }
                }
                DoorSide::Up => {
                    let in_span = self.world.player.px >= pos as f32 * 16.0 - 12.0
                        && self.world.player.px <= (pos + 4) as f32 * 16.0 + 12.0;
                    if in_span && self.world.player.py < 24.0 + CUBE_H {
                        self.world.player.py = 24.0 + CUBE_H;
                        if self.world.player.vy < 0.0 {
                            self.world.player.vy = if self.world.player.slide_timer > 0 {
                                -self.world.player.vy * 0.75
                            } else {
                                0.0
                            };
                            self.audio.trigger(Sfx::Deflect);
                        }
                    }
                }
                DoorSide::Down => {}
            }
        }
    }

    pub(super) fn check_doors(&mut self, down_now: bool) {
        let cur = self.world.cur_room;
        let r = &self.world.rooms[cur];
        let (rw, rh) = (r.w as f32 * 16.0, r.h as f32 * 16.0);
        let floor_y = rh - 32.0;
        let px = self.world.player.px;
        let py = self.world.player.py;

        let hit = r
            .doors
            .iter()
            .find(|d| {
                if self.is_door_link_closed(d) {
                    return false;
                }
                match d.side {
                    DoorSide::Left => {
                        px <= HALF_W + 2.0
                            && py >= d.pos as f32 * 16.0
                            && py <= (d.pos + 5) as f32 * 16.0
                    }
                    DoorSide::Right => {
                        px >= rw - HALF_W - 2.0
                            && py >= d.pos as f32 * 16.0
                            && py <= (d.pos + 5) as f32 * 16.0
                    }
                    DoorSide::Up => {
                        py <= CUBE_H + 6.0
                            && px >= d.pos as f32 * 16.0 - 12.0
                            && px <= (d.pos + 4) as f32 * 16.0 + 12.0
                    }
                    DoorSide::Down => {
                        px >= d.pos as f32 * 16.0 - 8.0
                            && px <= (d.pos + 4) as f32 * 16.0 + 8.0
                            && (py > floor_y + 4.0
                                || (down_now && self.world.player.vx.abs() < 2.2 && py >= floor_y - 2.0))
                    }
                }
            })
            .copied();

        if let Some(d) = hit {
            self.enter_room(d.target_room, d.spawn_x, d.spawn_y, Some(d.side.dir()));
        }
    }

    pub(super) fn has_ground_support(&self, x: f32, y: f32) -> bool {
        let tx = (x / 16.0).floor() as i32;
        let ty = (y / 16.0).floor() as i32;
        matches!(self.tile_at(tx, ty), RoomTile::Solid | RoomTile::Platform)
    }

}
