//! Enemies, Kiln Warden boss AI, Tarnished Bells, Rime Barriers, urns, projectiles, and pickups.

use crate::audio::Sfx;
use crate::rooms::{EnemyKind, RoomTile, TILE};
use crate::types::{DamagePop, Mode, Pickup, PickupKind, Projectile, SpikeFace};
use super::{BannerExt, CubeGame, HALF_W};

impl CubeGame {
    pub(super) fn trigger_bell_clapper_aoe(&mut self, bx: f32, by: f32) {
        if !self.world.progress.stats.bell_shockwave {
            return;
        }
        self.world.fx.shockwaves.push((bx, by, 20, 0xFFE27A));
        let mut hits = Vec::new();
        for (ei, e) in self.world.enemies.iter().enumerate() {
            if e.alive && (e.x - bx).hypot((e.y - 12.0) - by) < 88.0 {
                hits.push((ei, e.x, e.y - 12.0));
            }
        }
        for (ei, ex, ey) in hits {
            self.damage_enemy(ei, 2, ex, ey);
        }
    }


    /// Predictable, momentum-preserving bell bounce shared by live physics and aim preview:
    /// - True straight drop (`|vx| < 0.35`): crisp vertical spring `(0.0, -7.8)`.
    /// - Any moving hit: one clean, cliff-free forward-and-up vault `(dir * 3.8..7.8, -6.9)`.
    pub(super) fn compute_bell_bounce(vx: f32, _vy: f32, facing_right: bool) -> (f32, f32) {
        if vx.abs() < 0.35 {
            return (0.0, -7.8);
        }
        let dir = if vx.abs() > 0.35 {
            vx.signum()
        } else if facing_right {
            1.0
        } else {
            -1.0
        };
        (dir * vx.abs().clamp(3.8, 7.8), -6.9)
    }

    /// Half-width and height of an enemy collision body, shared by live combat and aim preview.
    pub(super) fn enemy_hitbox(kind: EnemyKind) -> (f32, f32) {
        match kind {
            EnemyKind::KilnWarden => (19.0, 38.0),
            EnemyKind::KilnBrute => (14.0, 28.0),
            EnemyKind::ShieldAcolyte => (11.0, 24.0),
            EnemyKind::AshHusk => (10.0, 13.0),
            EnemyKind::CenserWisp => (10.0, 16.0),
        }
    }

    /// Shared enemy bounce response for live combat and `simulate_aim_preview`.
    /// Returns `Some((vx, vy, slide_timer))` on rebound, or `None` when cleaving through defeated fodder.
    pub(super) fn compute_enemy_bounce(
        bounced_dir: f32,
        vx: f32,
        blocked_by_shield: bool,
        refreshes_air: bool,
        will_kill: bool,
    ) -> Option<(f32, f32, u8)> {
        if blocked_by_shield {
            Some((bounced_dir * 4.4, -2.8, 10))
        } else if refreshes_air {
            Some((bounced_dir * 5.2, -4.6, 16))
        } else if will_kill && vx.abs() > 1.5 {
            None
        } else {
            Some((bounced_dir * 5.2, -3.6, 16))
        }
    }

    pub(super) fn update_bumpers(&mut self) {
        if self.world.player.aiming {
            return;
        }
        let cur = self.world.cur_room;
        let cy = self.world.player.py - 12.0;
        let mut hit = None;
        for b in &mut self.world.rooms[cur].bumpers {
            if b.hit_flash > 0 {
                b.hit_flash -= 1;
            }
            if b.sway_timer > 0 {
                b.sway_timer -= 1;
            }
            let dx = self.world.player.px - b.x;
            let dy = cy - b.y;
            let d = (dx * dx + dy * dy).sqrt();
            // Every touch rings a Tarnished Bell (like Sonic springs / Celeste bumpers — joyful & intuitive!).
            if d < b.r + 11.0 && b.hit_flash == 0 {
                b.hit_flash = 12;
                b.sway_timer = 72;
                hit = Some((b.x, b.y));
            }
        }
        if let Some((bx, by)) = hit {
            let was_vertical = self.world.player.vx.abs() < 0.35;
            let (nvx, nvy) = Self::compute_bell_bounce(
                self.world.player.vx,
                self.world.player.vy,
                self.world.player.facing_right,
            );
            if was_vertical {
                // Softly center vertical pogos over the bell so repeated hops never drift unpredictably.
                self.world.player.px = self.world.player.px * 0.55 + bx * 0.45;
            }
            self.world.player.vx = nvx;
            self.world.player.vy = nvy;
            self.world.player.on_ground = false;
            self.world.player.jump_launched = false;
            self.world.player.skating = true;
            self.world.player.slide_timer = 18;
            self.world.player.slide_cd = 0;
            self.world.player.is_heavy_launch = false;
            self.world.player.air_launches_left = self.max_air_launches();
            self.world.player.shade_glint = 12;
            self.world.player.squash = 0.34;
            let spin_dir = if nvx >= 0.0 { 1.0 } else { -1.0 };
            self.apply_bounce_spin(spin_dir, nvx, nvy);
            self.world.fx.hitstop = 2;
            self.world.fx.shake = 3;
            self.world.fx.shockwaves.push((bx, by, 15, 0xFFF2A6));
            self.spawn_burst(bx, by, 0x9DEFFF, 10);
            let pitch = self.world.player.bell_pitch_step.min(11);
            let combo = self.advance_chain();
            self.world.player.bells_in_chain = self.world.player.bells_in_chain.saturating_add(1).min(99);
            if combo >= 2 {
                self.world.fx.dmg_pops.push(DamagePop {
                    x: bx,
                    y: by - 20.0,
                    text: format!("BELL COMBO x{combo}"),
                    color: if combo >= 10 { 0xFFD23F } else { 0x9DEFFF },
                    life: 44,
                });
            }
            self.audio.trigger_bounce(pitch);
            self.trigger_bell_clapper_aoe(bx, by);
            // Every Bell ring clears nearby hostile bullets in a resonant 140px sanctuary pocket!
            let before_p = self.world.projectiles.len();
            self.world.projectiles.retain(|p| {
                p.friendly || (p.x - bx).hypot(p.y - by) > 140.0
            });
            if self.world.projectiles.len() < before_p {
                self.world.fx.shockwaves.push((bx, by, 24, 0x9DEFFF));
            }
            // Ringing a cathedral Bell while the Belfry Keeper telegraphs interrupts him for a 2x punish window!
            let mut stunned_boss = None;
            for e in &mut self.world.enemies {
                if e.alive && e.kind == EnemyKind::KilnWarden && e.telegraph && e.stagger == 0 {
                    e.stagger = 120;
                    e.timer = 0;
                    e.telegraph = false;
                    e.boss_intent = 0;
                    e.hurt_flash = 10;
                    stunned_boss = Some((e.x, e.y));
                }
            }
            if let Some((ex, ey)) = stunned_boss {
                self.world.fx.hitstop = self.world.fx.hitstop.max(6);
                self.world.fx.shake = self.world.fx.shake.max(8);
                self.world.fx.shockwaves.push((ex, ey - 20.0, 28, 0x7CF3FF));
                self.world.fx.dmg_pops.push(DamagePop {
                    x: ex,
                    y: ey - 46.0,
                    text: "BELL STAGGER x2!".to_string(),
                    color: 0x7CF3FF,
                    life: 54,
                });
                self.spawn_burst(ex, ey - 20.0, 0x7CF3FF, 14);
                self.audio.trigger(Sfx::Deflect);
                // Reward ringing a cathedral Bell during telegraph by clearing ALL active hostile fireballs!
                self.world.projectiles.retain(|p| p.friendly);
            }
        }
    }

    pub(super) fn update_rime_barriers(&mut self) {
        let cur = self.world.cur_room;
        let cy = self.world.player.py - 12.0;
        let mut shattered = Vec::new();
        let mut bumped = Vec::new();
        for b in &mut self.world.rooms[cur].barriers {
            if b.broken {
                continue;
            }
            if b.shake > 0 {
                b.shake -= 1;
            }
            let left = b.x - b.w * 0.5;
            let right = b.x + b.w * 0.5;
            let top = b.y - b.h;
            let overlap_x = self.world.player.px + HALF_W > left && self.world.player.px - HALF_W < right;
            let overlap_y = self.world.player.py > top && cy - 10.0 < b.y;
            let spike_reach = self.world.player.spikes_out
                && self.world.player.px + HALF_W + 10.0 > left
                && self.world.player.px - HALF_W - 10.0 < right
                && overlap_y;
            if spike_reach {
                b.broken = true;
                shattered.push((b.id, b.x, b.y - b.h * 0.5));
            } else if overlap_x && overlap_y {
                b.shake = 10;
                let push = if self.world.player.px < b.x { -1.0 } else { 1.0 };
                self.world.player.px = if push < 0.0 {
                    left - HALF_W - 1.0
                } else {
                    right + HALF_W + 1.0
                };
                if self.world.player.slide_timer > 0 {
                    bumped.push(push);
                } else {
                    self.world.player.vx = 0.0;
                    self.world.player.skating = false;
                }
            }
        }
        for (bid, bx, by) in shattered {
            if let Some(m) = 1u32.checked_shl(bid as u32) {
                self.world.progress.broken_crystals_mask |= m;
            }
            self.meta.mark_barrier_broken(bid);
            self.world.fx.hitstop = 5;
            self.world.fx.shake = 7;
            self.world.fx.shockwaves.push((bx, by, 18, 0xA8F8FF));
            self.spawn_burst(bx, by, 0x7CF3FF, 20);
            self.spawn_burst(bx, by, 0xFFFFFF, 10);
            self.audio.trigger(Sfx::Shatter);
            self.sync_save();
        }
        for push in bumped {
            self.ricochet_x(push);
            self.audio.trigger(Sfx::Deflect);
        }
    }

    pub(super) fn update_urns_and_levers(&mut self) {
        if self.world.player.slide_timer == 0 {
            return;
        }
        let cur = self.world.cur_room;
        let px = self.world.player.px;
        let py = self.world.player.py;

        let mut broken_urns = Vec::new();
        for u in &mut self.world.rooms[cur].urns {
            if !u.broken && (px - u.x).abs() < HALF_W + 10.0 && (py - u.y).abs() < 24.0 {
                u.broken = true;
                broken_urns.push((u.x, u.y));
            }
        }
        let coin_mult = if self.world.progress.stats.double_gold { 4 } else { 2 };
        const URN_QUIPS: [&str; 5] = [
            "BOOM MIC?",
            "CAMERA?",
            "NICE PROP!",
            "CATERING?",
            "STUNT POT?",
        ];
        for (ux, uy) in broken_urns {
            self.spawn_burst(ux, uy - 8.0, 0xC99A49, 10);
            self.audio.trigger(Sfx::Shatter);
            let h = (ux as u32).wrapping_mul(31) ^ self.world.tick;
            if h % 3 == 0 {
                let quip = URN_QUIPS[(h as usize / 3) % URN_QUIPS.len()];
                self.world.fx.dmg_pops.push(DamagePop {
                    x: ux,
                    y: uy - 24.0,
                    text: quip.into(),
                    color: 0x9DEFFF,
                    life: 62,
                });
            }
            for k in 0..coin_mult {
                let spread = k as f32 - (coin_mult as f32 - 1.0) * 0.5;
                self.world.pickups.push(Pickup {
                    kind: PickupKind::Coin,
                    x: ux,
                    y: uy - 10.0,
                    vx: spread * 1.85,
                    vy: -4.2,
                    life: 540,
                    floating: false,
                    pickup_delay: 20,
                });
            }
        }

        let hit_lever = self.world.rooms[cur]
            .levers
            .iter()
            .find(|lv| {
                let is_open = 1u8
                    .checked_shl(lv.flag_id as u32)
                    .map(|m| (self.world.progress.gates_open & m) != 0)
                    .unwrap_or(true);
                !is_open
                    && (px - lv.x).abs() < HALF_W + 12.0
                    && (py - lv.y).abs() < 28.0
            })
            .map(|lv| lv.flag_id);
        if let Some(fid) = hit_lever {
            self.pull_gate_lever(fid);
        }
    }


    pub(super) fn update_enemies(&mut self) {
        let r = &self.world.rooms[self.world.cur_room];
        let (rw, rh) = (r.w as i32, r.h as i32);
        let room_w = (rw * TILE) as f32;
        let floor_y = (rh - 2) as f32 * 16.0;
        let px = self.world.player.px;
        let py = self.world.player.py;
        // Invincible & offensive while dashing (`slide_timer > 0`) OR skating/sliding fast off slopes/kickers (never while aiming!).
        let sliding = !self.world.player.aiming
            && (self.world.player.slide_timer > 0
                || (self.world.player.skating && self.world.player.vx.abs() >= 3.6));
        let base_dmg = (if self.world.player.slide_timer > 0 && self.world.player.is_heavy_launch {
            2
        } else {
            1
        }) + self.world.progress.stats.bonus_damage;

        let mut wall_turn = vec![false; self.world.enemies.len()];
        for (ei, e) in self.world.enemies.iter().enumerate() {
            if !e.alive || matches!(e.kind, EnemyKind::CenserWisp | EnemyKind::KilnWarden) {
                continue;
            }
            let dir = if e.vx >= 0.0 { 1.0 } else { -1.0 };
            let ahead_x = e.x + dir * 13.0;
            let wall_hit = self.tile_at(
                (ahead_x / 16.0).floor() as i32,
                ((e.y - 8.0) / 16.0).floor() as i32,
            ) == RoomTile::Solid;
            let ledge_drop = !self.has_ground_support(ahead_x, e.y + 2.0);
            wall_turn[ei] = wall_hit || ledge_drop || ahead_x < 28.0 || ahead_x > room_w - 28.0;
        }

        let mut shots = Vec::new();
        let mut hit_event = None;
        let mut hurt_player = false;
        let mut slam_fx = None;

        for (ei, e) in self.world.enemies.iter_mut().enumerate() {
            if !e.alive {
                continue;
            }
            if e.hurt_flash > 0 {
                e.hurt_flash -= 1;
            }
            let is_staggered = if e.stagger > 0 {
                e.stagger -= 1;
                if e.kind == EnemyKind::KilnWarden && (e.y < floor_y || e.vy < 0.0) {
                    e.vy = (e.vy + 0.27).min(6.0);
                    e.y += e.vy;
                    if e.y >= floor_y {
                        e.y = floor_y;
                        e.vy = 0.0;
                        e.vx *= 0.2;
                    }
                }
                true
            } else {
                false
            };
            if !is_staggered {
            e.timer = e.timer.wrapping_add(1);
            e.telegraph = false;

            match e.kind {
                EnemyKind::AshHusk => {
                    if e.vx.abs() < 0.2 {
                        e.vx = if e.facing_right { 0.72 } else { -0.72 };
                    }
                    if wall_turn[ei] {
                        e.vx = -e.vx;
                    }
                    e.facing_right = e.vx >= 0.0;
                    e.x = (e.x + e.vx).clamp(26.0, room_w - 26.0);
                }
                EnemyKind::CenserWisp => {
                    let dx = px - e.x;
                    let dy = (py - 18.0) - e.y;
                    let d = (dx * dx + dy * dy).sqrt().max(1.0);
                    if d < 185.0 {
                        e.x = (e.x + (dx / d) * 0.42).clamp(28.0, room_w - 28.0);
                        e.y = (e.y + (dy / d) * 0.32).clamp(38.0, floor_y - 18.0);
                    } else {
                        e.x = (e.x + (e.timer as f32 * 0.04).cos() * 0.35)
                            .clamp(28.0, room_w - 28.0);
                    }
                    // Slow, geometric 4-way diagonal ember cross for bullet-time weaving!
                    let cyc = e.timer % 136;
                    e.telegraph = (86..114).contains(&cyc);
                    if cyc == 114 && d < 260.0 {
                        for k in 0..4 {
                            let a = std::f32::consts::FRAC_PI_4 + k as f32 * std::f32::consts::FRAC_PI_2;
                            shots.push(Projectile {
                                x: e.x,
                                y: e.y,
                                vx: a.cos() * 1.35,
                                vy: a.sin() * 1.35,
                                damage: 1,
                                size: 5,
                                color: 0xFF9F43,
                                friendly: false,
                                life: 175,
                                grazed: false,
                            });
                        }
                    }
                }
                EnemyKind::ShieldAcolyte => {
                    if e.timer % 52 == 0 {
                        e.facing_right = px >= e.x;
                    }
                    let cyc = e.timer % 124;
                    e.telegraph = (72..98).contains(&cyc);
                    if cyc == 98 {
                        let dir = if e.facing_right { 1.0 } else { -1.0 };
                        shots.push(Projectile {
                            x: e.x + dir * 11.0,
                            y: e.y - 14.0,
                            vx: dir * 1.9,
                            vy: 0.0,
                            damage: 1,
                            size: 6,
                            color: 0xFF9F43,
                            friendly: false,
                            life: 165,
                            grazed: false,
                        });
                    }
                }
                EnemyKind::KilnBrute => {
                    let cyc = e.timer % 136;
                    e.telegraph = (76..110).contains(&cyc);
                    if cyc < 76 {
                        if e.vx.abs() < 0.15 {
                            e.vx = if px >= e.x { 0.42 } else { -0.42 };
                        }
                        if wall_turn[ei] {
                            e.vx = -e.vx;
                        }
                        e.facing_right = e.vx >= 0.0;
                        e.x = (e.x + e.vx).clamp(32.0, room_w - 32.0);
                    } else if cyc == 76 {
                        e.facing_right = px >= e.x;
                    } else if cyc == 110 {
                        e.slam_timer = 24;
                        slam_fx = Some((e.x, e.y));
                        for dir in [-1.0f32, 1.0f32] {
                            shots.push(Projectile {
                                x: e.x + dir * 14.0,
                                y: e.y - 6.0,
                                vx: dir * 2.0,
                                vy: 0.0,
                                damage: 1,
                                size: 7,
                                color: 0xFF6B2B,
                                friendly: false,
                                life: 150,
                                grazed: false,
                            });
                        }
                    }
                    if e.slam_timer > 0 {
                        e.slam_timer -= 1;
                    }
                }
                EnemyKind::KilnWarden => {
                    let enrage = e.hp <= e.max_hp / 2;
                    let period = if enrage { 164 } else { 196 };
                    let cyc = e.timer % period;
                    let swing_at = if enrage { 46 } else { 56 };
                    let jump_at = if enrage { 114 } else { 136 };
                    let bloom_at = if enrage { 148 } else { 176 };
                    let radial_cycle = (e.timer / period) % 2 == 1;

                    if e.swing_timer > 0 {
                        e.swing_timer -= 1;
                        // Heavy forward lunge that decelerates cleanly into the follow-through
                        let dir = if e.facing_right { 1.0 } else { -1.0 };
                        let lunge = if e.swing_timer > 10 {
                            if enrage { 4.2 } else { 3.4 }
                        } else {
                            e.vx.abs() * 0.72
                        };
                        e.vx = dir * lunge;
                        // Wide melee halberd cleave hitbox during active swing frames (14..=6)
                        if (6..=14).contains(&e.swing_timer) && self.world.player.hurt_timer == 0 && !sliding {
                            let reach_x = e.x + dir * 40.0;
                            let reach_y = e.y - 24.0;
                            if (px - reach_x).abs() < 34.0 && ((py - 12.0) - reach_y).abs() < 26.0 {
                                hurt_player = true;
                            }
                        }
                        e.telegraph = false;
                        e.boss_intent = 0;
                    } else {
                        e.facing_right = px >= e.x;
                        e.boss_intent = if (swing_at - 34..swing_at).contains(&cyc) {
                            2 // Halberd Dash-Cleave telegraph ("RING!" to stagger!)
                        } else if (jump_at - 34..jump_at).contains(&cyc) {
                            1 // Leaping Overhead Slam telegraph
                        } else if radial_cycle && (bloom_at - 24..bloom_at).contains(&cyc) {
                            3 // Punctuated Cathedral Bloom telegraph
                        } else {
                            0
                        };
                        e.telegraph = e.boss_intent != 0;
                    }

                    if e.slam_timer > 0 {
                        e.slam_timer -= 1;
                    }
                    if e.y < floor_y || e.vy < 0.0 {
                        e.vy = (e.vy + 0.28).min(6.2);
                        e.y += e.vy;
                        if e.y >= floor_y {
                            e.y = floor_y;
                            e.vy = 0.0;
                            e.vx *= 0.2;
                            e.slam_timer = 14;
                            slam_fx = Some((e.x, floor_y));
                            // Punchy ground shockwave pair + clean upward ember arc
                            let spd = if enrage { 2.75 } else { 2.2 };
                            for dir in [-1.0f32, 1.0f32] {
                                shots.push(Projectile {
                                    x: e.x + dir * 20.0,
                                    y: floor_y - 6.0,
                                    vx: dir * spd,
                                    vy: 0.0,
                                    damage: 1,
                                    size: 7,
                                    color: if enrage { 0xFFD23F } else { 0xFF6B2B },
                                    friendly: false,
                                    life: 165,
                                    grazed: false,
                                });
                            }
                            let arc_n = if enrage { 5usize } else { 3usize };
                            for k in 0..arc_n {
                                let frac = k as f32 / (arc_n - 1) as f32;
                                let a = -std::f32::consts::PI * (0.20 + 0.60 * frac);
                                shots.push(Projectile {
                                    x: e.x,
                                    y: floor_y - 18.0,
                                    vx: a.cos() * if enrage { 2.1 } else { 1.8 },
                                    vy: a.sin() * if enrage { 2.1 } else { 1.8 },
                                    damage: 1,
                                    size: 5,
                                    color: 0xFF9F43,
                                    friendly: false,
                                    life: 160,
                                    grazed: false,
                                });
                            }
                        }
                    } else if e.swing_timer == 0 && !e.telegraph {
                        // Stalk deliberately toward The Cube between big swings
                        let step = if px >= e.x {
                            if enrage { 1.05 } else { 0.80 }
                        } else if enrage {
                            -1.05
                        } else {
                            -0.80
                        };
                        e.vx = step;
                    } else if e.swing_timer == 0 {
                        e.vx *= 0.78;
                    }

                    e.x = (e.x + e.vx).clamp(44.0, room_w - 44.0);

                    if cyc == swing_at && e.y >= floor_y {
                        // Unleash massive horizontal halberd cleave!
                        e.swing_timer = 20;
                        let dir = if e.facing_right { 1.0 } else { -1.0 };
                        let fan_half = if enrage { 2i32 } else { 1i32 };
                        let base_ang = if dir > 0.0 { 0.0 } else { std::f32::consts::PI };
                        for step_i in -fan_half..=fan_half {
                            let off = step_i as f32 * 0.24;
                            let spd = if enrage { 2.55 } else { 2.15 };
                            shots.push(Projectile {
                                x: e.x + dir * 28.0,
                                y: e.y - 24.0,
                                vx: (base_ang + off).cos() * spd,
                                vy: (base_ang + off).sin() * spd,
                                damage: 1,
                                size: 6,
                                color: if step_i == 0 { 0xFFF2A6 } else { 0xFF7B29 },
                                friendly: false,
                                life: 135,
                                grazed: false,
                            });
                        }
                        self.audio.trigger_boss_cleave();
                        self.world.fx.shake = self.world.fx.shake.max(6);
                    } else if cyc == jump_at && e.y >= floor_y {
                        e.vy = -6.0;
                        e.vx = (if px < e.x { -1.0 } else { 1.0 })
                            * if enrage { 2.6 } else { 2.05 };
                    } else if radial_cycle && cyc == bloom_at && e.y >= floor_y {
                        // Crisp single cathedral ember bloom (10-way P1, 14-way P2)
                        let n = if enrage { 14usize } else { 10usize };
                        let spd = if enrage { 2.15 } else { 1.85 };
                        for k in 0..n {
                            let a = k as f32 * (std::f32::consts::TAU / n as f32);
                            shots.push(Projectile {
                                x: e.x,
                                y: e.y - 24.0,
                                vx: a.cos() * spd,
                                vy: a.sin() * spd,
                                damage: 1,
                                size: 6,
                                color: 0xFFD23F,
                                friendly: false,
                                life: 195,
                                grazed: false,
                            });
                        }
                        self.audio.trigger_vent_puff(0.85);
                    }
                }
            }
            }

            let (ehw, eh) = Self::enemy_hitbox(e.kind);
            let ey_mid = if e.kind == EnemyKind::CenserWisp {
                e.y
            } else {
                e.y - eh * 0.5
            };
            if (px - e.x).abs() < HALF_W + ehw && ((py - 12.0) - ey_mid).abs() < 12.0 + eh * 0.5 {
                let dx_foe = e.x - px;
                let dy_foe = ey_mid - (py - 12.0);
                let spike_aligned = self.world.player.spikes_out
                    && match self.world.player.spike_face {
                        SpikeFace::Right => dx_foe >= -4.0,
                        SpikeFace::Left => dx_foe <= 4.0,
                        SpikeFace::Down => dy_foe >= -4.0,
                        SpikeFace::Up => dy_foe <= 4.0,
                    };
                let from_above = self.world.player.vy > 0.2
                    && !self.world.player.on_ground
                    && (py - 4.0) < ey_mid + 4.0;
                if !self.world.player.aiming && (sliding || spike_aligned || from_above) {
                    if self.world.player.enemy_hit_cd == 0 {
                        let b_dir = if px < e.x { -1.0 } else { 1.0 };
                        let is_stomp = from_above && !sliding && !spike_aligned;
                        let blocked_by_shield = e.kind == EnemyKind::ShieldAcolyte
                            && ((px >= e.x) == e.facing_right)
                            && !from_above
                            && !spike_aligned;
                        let dmg = if blocked_by_shield {
                            0
                        } else if spike_aligned {
                            base_dmg + 2
                        } else if is_stomp {
                            1
                        } else {
                            base_dmg
                        };
                        let refreshes_air = e.kind == EnemyKind::CenserWisp || is_stomp;
                        hit_event = Some((ei, e.x, ey_mid, dmg, b_dir, refreshes_air, is_stomp));
                    }
                } else if !is_staggered {
                    hurt_player = true;
                }
            }
        }
        self.world.projectiles.extend(shots);

        if let Some((sx, sy)) = slam_fx {
            let is_boss = self.world.enemies.iter().any(|e| e.alive && e.kind == EnemyKind::KilnWarden);
            self.world.fx.shake = self.world.fx.shake.max(if is_boss { 8 } else { 5 });
            self.world.fx.shockwaves.push((sx, sy - 3.0, 12, 0xFF8838));
            self.audio.trigger_heavy_slam(is_boss);
        }

        if let Some((ei, ex, ey, dmg, bounced_dir, refreshes_air, is_stomp)) = hit_event {
            self.world.player.enemy_hit_cd = 7;
            if dmg > 0 || refreshes_air {
                // Every clean hit turns enemies into Ori-style momentum extenders!
                self.world.player.air_launches_left = self.max_air_launches();
                self.world.player.slide_cd = 0;
            }
            if dmg == 0 {
                self.audio.trigger_shield_clang();
            }
            if is_stomp {
                // Stomping from above keeps your horizontal momentum, bounces you up cleanly,
                // kicks a tumble spin, and advances the Flow State chain!
                let dir = if self.world.player.vx.abs() > 0.3 {
                    self.world.player.vx.signum()
                } else {
                    -bounced_dir
                };
                self.world.player.vy = if self.world.input.prev_a { -7.1 } else { -5.8 };
                self.world.player.jump_launched = false;
                self.world.player.on_ground = false;
                self.world.player.slide_timer = 10;
                self.world.player.squash = 0.34;
                let spd = self.world.player.vx.hypot(self.world.player.vy);
                self.world.player.ang_vel = (dir * (0.16 + spd * 0.036)).clamp(-0.48, 0.48);
                self.advance_chain();
            } else {
                let will_kill = dmg > 0
                    && self
                        .world
                        .enemies
                        .get(ei)
                        .map(|e| e.hp <= dmg && e.kind != EnemyKind::KilnWarden)
                        .unwrap_or(false);
                if let Some((nvx, nvy, st)) = Self::compute_enemy_bounce(
                    bounced_dir,
                    self.world.player.vx,
                    dmg == 0,
                    refreshes_air,
                    will_kill,
                ) {
                    self.world.player.vx = nvx;
                    self.world.player.vy = nvy;
                    self.world.player.jump_launched = false;
                    self.world.player.slide_timer = st;
                } else {
                    // Cleave straight through defeated fodder instead of bouncing backward!
                    self.world.player.slide_timer = self.world.player.slide_timer.max(8);
                }
            }
            if dmg == 0 {
                self.world.player.shade_glint = 8;
                self.world.fx.hitstop = 3;
                self.world.fx.shake = 3;
                if let Some(e) = self.world.enemies.get_mut(ei) {
                    e.stagger = 10;
                }
                self.spawn_burst(ex + bounced_dir * 8.0, ey, 0xFFE27A, 8);
                self.audio.trigger(Sfx::Deflect);
            } else {
                self.world.player.shade_glint = 12;
                self.world.fx.hitstop = 4;
                self.world.fx.shake = 5;
                let is_bank_shot = self.world.progress.stats.refraction_lens
                    && self.world.player.last_launch_banked
                    && dmg > 0;
                let final_dmg = if is_bank_shot { dmg + 1 } else { dmg };
                self.damage_enemy(ei, final_dmg, ex, ey);
                if is_bank_shot {
                    self.advance_chain();
                    self.world.fx.dmg_pops.push(DamagePop {
                        x: ex,
                        y: ey - 28.0,
                        text: "BANK SHOT!".into(),
                        color: 0xFFD23F,
                        life: 48,
                    });
                }
                if refreshes_air && !is_stomp {
                    self.trigger_bell_clapper_aoe(ex, ey);
                }
            }
        } else if hurt_player {
            self.hurt_player_dmg(1);
        }
    }

    pub(super) fn damage_enemy(&mut self, ei: usize, dmg: i32, ex: f32, ey: f32) {
        let mut killed = false;
        let mut is_boss = false;
        let mut entered_p2 = false;
        let mut dead_kind = EnemyKind::AshHusk;
        let mut shown_dmg = dmg;
        if let Some(e) = self.world.enemies.get_mut(ei) {
            if !e.alive {
                return;
            }
            is_boss = e.kind == EnemyKind::KilnWarden;
            dead_kind = e.kind;
            let eff_dmg = if is_boss && e.stagger > 0 { dmg * 2 } else { dmg };
            shown_dmg = eff_dmg;
            let prev_hp = e.hp;
            e.hp -= eff_dmg;
            e.hurt_flash = 6;
            if is_boss && prev_hp > e.max_hp / 2 && e.hp <= e.max_hp / 2 && e.hp > 0 {
                entered_p2 = true;
            }
            if is_boss {
                if entered_p2 {
                    e.stagger = e.stagger.max(24);
                    e.timer = 0;
                } else if e.stagger > 0 {
                    // Cap punish window to ~3 juicy 2x hits per Bell-stagger (no 1-cycle pinball melt!).
                    e.stagger = e.stagger.saturating_sub(42);
                }
            } else {
                e.stagger = 10;
            }
            if e.hp <= 0 {
                e.alive = false;
                killed = true;
            }
        }
        if entered_p2 {
            self.world.fx.shake = 10;
            self.world.fx.hitstop = 8;
            self.world.fx.shockwaves.push((ex, ey - 16.0, 28, 0xFFD23F));
            self.spawn_burst(ex, ey - 16.0, 0xFF8838, 26);
            self.world.fx.dmg_pops.push(DamagePop {
                x: ex,
                y: ey - 40.0,
                text: "PHASE II".to_string(),
                color: 0xFFD23F,
                life: 52,
            });
            self.audio.trigger(Sfx::Shatter);
            self.audio.trigger_heavy_slam(true);
            self.world.fx.banner.push_or_replace(
                "PHASE II".into(),
                "The Belfry Keeper turned up the heat!".into(),
                0xFFD23F,
                105,
            );
        }
        self.world.fx.dmg_pops.push(DamagePop {
            x: ex,
            y: ey - 18.0,
            text: format!("{shown_dmg}"),
            color: if shown_dmg >= 4 { 0xFFD23F } else { 0x9DEFFF },
            life: 24,
        });
        if killed {
            self.world.fx.shake = if is_boss { 10 } else { 5 };
            self.world.fx.hitstop = if is_boss { 7 } else { 4 };
            self.world.fx.shockwaves.push((
                ex,
                ey,
                if is_boss { 22 } else { 14 },
                if is_boss { 0xFFF2A6 } else { 0x7CF3FF },
            ));
            let secondary_col = match dead_kind {
                EnemyKind::KilnBrute | EnemyKind::KilnWarden => 0xFF9B42,
                EnemyKind::CenserWisp => 0xC8A8FF,
                EnemyKind::AshHusk | EnemyKind::ShieldAcolyte => 0xE8FCFF,
            };
            self.spawn_burst(ex, ey, 0x7CF3FF, if is_boss { 28 } else { 12 });
            self.spawn_burst(ex, ey - 4.0, secondary_col, if is_boss { 18 } else { 7 });
            self.audio.trigger(Sfx::Kill);
            let base_gold = match dead_kind {
                EnemyKind::AshHusk | EnemyKind::CenserWisp => 2,
                EnemyKind::ShieldAcolyte => 4,
                EnemyKind::KilnBrute => 6,
                EnemyKind::KilnWarden => 10,
            };
            let drops = if self.world.progress.stats.double_gold {
                base_gold * 2
            } else {
                base_gold
            };
            for k in 0..drops {
                self.world.pickups.push(Pickup {
                    kind: PickupKind::Coin,
                    x: ex,
                    y: ey,
                    vx: (k as f32 - (drops as f32 * 0.5)) * 0.7,
                    vy: -2.6,
                    life: 540,
                    floating: false,
                    pickup_delay: 20,
                });
            }
            if !is_boss
                && self.world.player.hp < self.world.progress.stats.max_hp
                && (dead_kind == EnemyKind::KilnBrute
                    || (self.world.tick + self.world.progress.gold) % 4 == 0)
            {
                self.world.pickups.push(Pickup {
                    kind: PickupKind::Heart,
                    x: ex,
                    y: ey - 4.0,
                    vx: 0.0,
                    vy: -3.2,
                    life: 540,
                    floating: false,
                    pickup_delay: 20,
                });
            }
        } else {
            self.world.fx.hitstop = self.world.fx.hitstop.max(2);
            let hit_col = if shown_dmg >= 3 { 0xFFD23F } else { 0xFFFFFF };
            self.spawn_burst(ex, ey, hit_col, 7);
            self.spawn_burst(ex, ey, 0x7CF3FF, 3);
            self.audio.trigger(Sfx::Hurt);
        }
    }

    pub(super) fn update_projectiles(&mut self) {
        let mut keep = Vec::with_capacity(self.world.projectiles.len());
        let mut hurt = false;
        let mut hits = Vec::new();
        let px = self.world.player.px;
        let py = self.world.player.py - 12.0;
        // Bullet-hell rule: no free Dash/Skate bullet extinguishing!
        // Only MirrorShades grants a tight 8-frame startup parry window (`parry_timer > 0`).
        let parry_window = !self.world.player.aiming
            && self.world.progress.stats.mirror_parry
            && self.world.player.parry_timer > 0;
        for mut pr in std::mem::take(&mut self.world.projectiles) {
            if pr.life == 0 {
                continue;
            }
            pr.life -= 1;
            pr.x += pr.vx;
            pr.y += pr.vy;
            if self.tile_at((pr.x / 16.0).floor() as i32, (pr.y / 16.0).floor() as i32)
                == RoomTile::Solid
            {
                continue;
            }
            if pr.friendly {
                let mut hit = false;
                for (ei, e) in self.world.enemies.iter().enumerate() {
                    if !e.alive {
                        continue;
                    }
                    let eh = match e.kind {
                        EnemyKind::KilnWarden => 38.0,
                        EnemyKind::KilnBrute => 28.0,
                        EnemyKind::ShieldAcolyte => 24.0,
                        EnemyKind::AshHusk => 13.0,
                        EnemyKind::CenserWisp => 16.0,
                    };
                    let ey_mid = if e.kind == EnemyKind::CenserWisp {
                        e.y
                    } else {
                        e.y - eh * 0.5
                    };
                    if (pr.x - e.x).abs() < 18.0 && (pr.y - ey_mid).abs() < eh * 0.5 + 10.0 {
                        hits.push((ei, pr.damage, e.x, ey_mid));
                        hit = true;
                        break;
                    }
                }
                if !hit {
                    keep.push(pr);
                }
            } else if parry_window && (pr.x - px).abs() < 13.0 && (pr.y - py).abs() < 13.0 {
                pr.friendly = true;
                pr.vx = -pr.vx * 1.75;
                pr.vy = -pr.vy * 1.75;
                pr.damage = 4;
                pr.life = pr.life.max(120);
                pr.color = 0xE2C8FF;
                self.world.player.soul_hp = (self.world.player.soul_hp + 1).min(6);
                self.world.player.shade_glint = 12;
                self.audio.trigger(Sfx::Deflect);
                self.spawn_burst(pr.x, pr.y, 0x9DEFFF, 6);
                keep.push(pr);
            } else if (pr.x - px).abs() < 6.0 && (pr.y - py).abs() < 8.0 {
                hurt = true;
            } else {
                // Real-time melt-and-refreeze bullet tunnel!
                // Sweeps 3 sub-samples along relative motion so fast dashes carve one continuous slash,
                // stored in The Cube's rotated body-local space so notches spin with his corners!
                let rel_vx = pr.vx - self.world.player.vx;
                let rel_vy = pr.vy - self.world.player.vy;
                let rel_spd = rel_vx.hypot(rel_vy);
                let ang = self.world.player.visual_angle;
                let (sin_a, cos_a) = ang.sin_cos();
                let steps: &[f32] = if rel_spd > 2.5 {
                    &[0.75, 0.38, 0.0]
                } else {
                    &[0.0]
                };
                let mut touched_any = false;
                for &t in steps {
                    let sx = pr.x - rel_vx * t;
                    let sy = pr.y - rel_vy * t;
                    let gx = sx - px;
                    let gy = sy - py;
                    if gx.abs() < 12.5 && gy.abs() < 13.5 && !((gx.abs() < 6.0) && (gy.abs() < 8.0)) {
                        touched_any = true;
                        let carve_r = (pr.size as f32 * 0.68).clamp(3.2, 4.6);
                        // Rotate into unrotated Cube body-local coordinates (`-visual_angle`)
                        let lx = (gx * cos_a + gy * sin_a).clamp(-10.0, 10.0);
                        let ly = (-gx * sin_a + gy * cos_a).clamp(-11.0, 11.0);
                        let far_enough = self
                            .world
                            .player
                            .melt_carves
                            .last()
                            .map(|m| (m.lx - lx).hypot(m.ly - ly) >= 1.5)
                            .unwrap_or(true);
                        if far_enough || !pr.grazed {
                            if self.world.player.melt_carves.len() >= 16 {
                                self.world.player.melt_carves.remove(0);
                            }
                            self.world.player.melt_carves.push(crate::types::MeltCarve {
                                lx,
                                ly,
                                r: carve_r,
                                max_r: carve_r,
                                life: 44,
                                max_life: 44,
                            });
                            self.spawn_burst(sx, sy, 0xFFFFFF, 1);
                        }
                    }
                }
                if touched_any && !pr.grazed {
                    pr.grazed = true;
                    self.advance_chain();
                    // Modest reward: shave 5f (~0.08s) off Dash cooldown without granting free stalls.
                    self.world.player.slide_cd = self.world.player.slide_cd.saturating_sub(5);
                    self.world.player.shade_glint = self.world.player.shade_glint.max(8);
                    self.spawn_burst(pr.x, pr.y, 0xFFFFFF, 3);
                    self.spawn_burst(pr.x, pr.y, 0x7CF3FF, 4);
                    self.audio.trigger(Sfx::Graze);
                    if self.world.player.bell_pitch_step >= 2 {
                        self.world.fx.dmg_pops.push(DamagePop {
                            x: px,
                            y: py - 24.0,
                            text: "GRAZE!".into(),
                            color: 0x9DEFFF,
                            life: 36,
                        });
                    }
                }
                keep.push(pr);
            }
        }
        self.world.projectiles = keep;
        for (ei, dmg, ex, ey) in hits {
            self.damage_enemy(ei, dmg, ex, ey);
        }
        if hurt {
            self.hurt_player_dmg(1);
        }
    }

    pub(super) fn update_pickups(&mut self) {
        let px = self.world.player.px;
        let py = self.world.player.py - 12.0;
        let max_y = self.world.rooms[self.world.cur_room].h as f32 * 16.0;
        let mut gold = 0;
        let mut healed = 0;
        let mut keep = Vec::with_capacity(self.world.pickups.len());
        let mut collected_fx = Vec::new();
        for mut pk in std::mem::take(&mut self.world.pickups) {
            if pk.floating {
                // Fixed sightline guide coins float in place along jump arcs & stay collectable!
                if (pk.x - px).abs() < 16.0 && (pk.y - py).abs() < 20.0 {
                    gold += 1;
                    collected_fx.push((pk.x, pk.y));
                } else {
                    keep.push(pk);
                }
                continue;
            }
            if pk.life == 0 {
                continue;
            }
            pk.life -= 1;
            pk.pickup_delay = pk.pickup_delay.saturating_sub(1);
            let dx = px - pk.x;
            let dy = py - pk.y;
            let d = (dx * dx + dy * dy).sqrt();
            // Let freshly popped coins arc visibly out of boxes/enemies for ~0.33s before magnetizing!
            let can_collect = pk.pickup_delay == 0;
            if can_collect && d < 58.0 && d > 1.0 {
                pk.vx += (dx / d) * 0.48;
                pk.vy += (dy / d) * 0.48;
            } else {
                pk.vy = (pk.vy + 0.28).min(5.2);
                pk.vx *= 0.96;
            }
            // Horizontal solid-wall collision so coins never embed into masonry
            let cur_ty = ((pk.y - 2.0) / 16.0).floor() as i32;
            let next_x = pk.x + pk.vx;
            let next_tx = (next_x / 16.0).floor() as i32;
            if self.tile_at(next_tx, cur_ty) == RoomTile::Solid {
                pk.vx = -pk.vx * 0.5;
            } else {
                pk.x = next_x;
            }
            // Vertical landing on solid floors & one-way platforms strictly from above
            let prev_y = pk.y;
            pk.y += pk.vy;
            if pk.vy >= 0.0 {
                let tx = (pk.x / 16.0).floor() as i32;
                let ty = (pk.y / 16.0).floor() as i32;
                let t = self.tile_at(tx, ty);
                let from_above = prev_y <= ty as f32 * 16.0 + 4.0;
                if from_above && (t == RoomTile::Solid || t == RoomTile::Platform) {
                    pk.y = ty as f32 * 16.0;
                    if pk.vy.abs() > 1.2 {
                        pk.vy = -pk.vy * 0.45;
                    } else {
                        pk.vy = 0.0;
                    }
                }
            }
            if pk.y > max_y {
                continue;
            }
            if can_collect && (pk.x - px).abs() < 14.0 && (pk.y - py).abs() < 18.0 {
                match pk.kind {
                    PickupKind::Coin => gold += 1,
                    PickupKind::Heart => healed += 1,
                }
            } else {
                keep.push(pk);
            }
        }
        self.world.pickups = keep;
        for (fx, fy) in collected_fx {
            self.spawn_burst(fx, fy, 0xFFD23F, 4);
        }
        if gold > 0 {
            self.world.progress.gold += gold;
            self.audio.trigger(Sfx::Pickup);
        }
        if healed > 0 {
            self.world.player.hp = (self.world.player.hp + healed).min(self.world.progress.stats.max_hp);
            self.audio.trigger(Sfx::ItemGet);
            self.spawn_burst(px, py, 0xFF5A8A, 8);
        }
    }

    pub(super) fn hurt_player_dmg(&mut self, dmg: i32) {
        if self.world.player.hurt_timer > 0 || self.world.mode != Mode::Playing {
            return;
        }
        self.world.player.hurt_timer = 48;
        self.world.player.clinging_wall = 0;
        self.world.player.wall_coyote = 0;
        self.world.player.jump_launched = false;
        self.world.player.vy = -3.8;
        self.world.player.aiming = false;
        self.world.player.aim_lock_pt = None;
        self.world.player.slide_timer = 0;
        self.world.player.skating = false;
        self.reset_chain();
        self.world.fx.shake = 6;
        if self.world.player.soul_hp > 0 {
            self.world.player.soul_hp -= 1;
            self.audio.trigger(Sfx::Deflect);
            self.spawn_burst(self.world.player.px, self.world.player.py - 12.0, 0x5CEBFF, 10);
            return;
        }
        self.world.player.hp -= dmg;
        if self.world.player.hp <= 0 {
            self.world.player.hp = 0;
            self.world.player.vx = 0.0;
            self.world.player.vy = 0.0;
            self.world.player.slide_timer = 0;
            self.world.progress.deaths = self.world.progress.deaths.saturating_add(1);
            self.sync_save();
            self.world.mode = Mode::Dead;
            self.audio.trigger(Sfx::Death);
            self.spawn_burst(self.world.player.px, self.world.player.py - 12.0, 0x7CF3FF, 24);
        } else {
            self.audio.trigger(Sfx::Hurt);
            self.spawn_burst(self.world.player.px, self.world.player.py - 12.0, 0xFF7B7B, 8);
        }
    }

    /// Uncle Semtex (swappable Gadget #1):
    /// Throw along active aim vector (or facing lob) -> banks off 45° Prisms -> sticks to walls,
    /// Bells, or enemies -> blinks & beeps -> detonates for 3 AoE dmg + rings Bells + **Option C
    /// safe zero-damage mini-hop/momentum boost** -> zips smoothly back to The Cube!
    /// Shared unit throw direction for both live Uncle Semtex throw and amber arc preview.
    pub(crate) fn semtex_aim_dir(&self) -> (f32, f32) {
        let len = self.world.player.aim_dx.hypot(self.world.player.aim_dy);
        if len > 0.2 {
            (self.world.player.aim_dx / len, self.world.player.aim_dy / len)
        } else if self.world.player.facing_right {
            (0.92, -0.39)
        } else {
            (-0.92, -0.39)
        }
    }

    /// Pure shared parabolic preview for Uncle Semtex (matches live gravity `0.18`, speed `7.2`, and Prism bounces!).
    /// Returns sampled `(world_x, world_y, hit_surface)`.
    pub(crate) fn simulate_semtex_preview(&self) -> Vec<(f32, f32, bool)> {
        let (dx, dy) = self.semtex_aim_dir();
        let spd = 7.2f32;
        let mut x = self.world.player.px + dx * 10.0;
        let mut y = (self.world.player.py - 12.0) + dy * 10.0;
        let mut vx = dx * spd;
        let mut vy = dy * spd;
        let mut prism_cd = 0u8;
        let mut pts = Vec::with_capacity(28);
        let cur = self.world.cur_room;
        for f in 1..=52 {
            if prism_cd > 0 {
                prism_cd -= 1;
            }
            vy = (vy + 0.18).min(8.5);
            let nx = x + vx;
            let ny = y + vy;
            if prism_cd == 0 {
                if let Some((_ptx, _pty, tile)) = self.find_prism_hit(nx, ny, vx, vy) {
                    let slash = tile == crate::rooms::RoomTile::PrismSlash;
                    let (rvx, rvy) = Self::reflect_prism(slash, vx, vy);
                    vx = rvx;
                    vy = rvy;
                    prism_cd = 6;
                }
            }
            x += vx;
            y += vy;
            let hit_enemy = self.world.enemies.iter().any(|e| {
                e.alive && (x - e.x).abs() < 15.0 && (y - (e.y - 12.0)).abs() < 16.0
            });
            let hit_bell = self.world.rooms[cur].bumpers.iter().any(|b| {
                (x - b.x).hypot(y - b.y) < 18.0
            });
            let tx = (x / 16.0).floor() as i32;
            let ty = (y / 16.0).floor() as i32;
            let hit_solid = self.tile_at(tx, ty) == crate::rooms::RoomTile::Solid;
            if hit_enemy || hit_bell || hit_solid {
                pts.push((x, y, true));
                break;
            }
            if f % 2 == 0 {
                pts.push((x, y, false));
            }
        }
        pts
    }

    pub(super) fn throw_semtex(&mut self) {
        use crate::types::{GadgetKind, SemtexPhase, SemtexState};
        if self.world.player.gadget != GadgetKind::UncleSemtex
            || self.world.player.semtex.is_some()
            || self.world.player.gadget_cd > 0
        {
            return;
        }
        let (dx, dy) = self.semtex_aim_dir();
        let spd = 7.2;
        let ox = self.world.player.px + dx * 10.0;
        let oy = (self.world.player.py - 12.0) + dy * 10.0;
        self.world.player.semtex = Some(SemtexState {
            phase: SemtexPhase::Flying,
            x: ox,
            y: oy,
            vx: dx * spd,
            vy: dy * spd,
            fuse: 70,
            prism_cd: 0,
            stick_off_x: 0.0,
            stick_off_y: 0.0,
        });
        self.audio.trigger(Sfx::Dash);
        self.spawn_burst(ox, oy, 0xFF8A44, 5);
    }

    pub(super) fn update_semtex(&mut self) {
        use crate::types::SemtexPhase;

        if self.world.player.gadget_cd > 0 {
            self.world.player.gadget_cd -= 1;
        }

        let Some(mut st) = self.world.player.semtex else {
            return;
        };

        let mut detonate = false;
        let mut bell_ring: Option<usize> = None;

        match st.phase {
            SemtexPhase::Flying => {
                if st.prism_cd > 0 {
                    st.prism_cd -= 1;
                }
                st.vy = (st.vy + 0.18).min(8.5);
                let nx = st.x + st.vx;
                let ny = st.y + st.vy;

                // 45° Prism reflection (shares pure physics helpers!)
                if st.prism_cd == 0 {
                    if let Some((_ptx, _pty, tile)) = self.find_prism_hit(nx, ny, st.vx, st.vy) {
                        let slash = tile == crate::rooms::RoomTile::PrismSlash;
                        let (rvx, rvy) = Self::reflect_prism(slash, st.vx, st.vy);
                        st.vx = rvx;
                        st.vy = rvy;
                        st.prism_cd = 6;
                        self.audio.trigger(Sfx::Prism);
                        self.spawn_burst(nx, ny, 0x7CF3FF, 6);
                    }
                }

                st.x += st.vx;
                st.y += st.vy;

                // Stick to alive enemies (rides them!)
                let mut stuck_enemy = None;
                for (i, e) in self.world.enemies.iter().enumerate() {
                    if !e.alive {
                        continue;
                    }
                    let ec_y = e.y - 12.0;
                    if (st.x - e.x).abs() < 15.0 && (st.y - ec_y).abs() < 16.0 {
                        stuck_enemy = Some((i, st.x - e.x, st.y - ec_y));
                        break;
                    }
                }

                if let Some((ei, ox, oy)) = stuck_enemy {
                    st.phase = SemtexPhase::StuckEnemy(ei);
                    st.vx = 0.0;
                    st.vy = 0.0;
                    st.stick_off_x = ox;
                    st.stick_off_y = oy;
                    self.audio.trigger(Sfx::UiMove);
                    self.spawn_burst(st.x, st.y, 0xFF5A52, 4);
                } else {
                    // Stick to Tarnished Bell (rings it on contact!)
                    let room_bumpers = &self.world.rooms[self.world.cur_room].bumpers;
                    for (bi, bm) in room_bumpers.iter().enumerate() {
                        if (st.x - bm.x).hypot(st.y - bm.y) < bm.r + 6.0 {
                            st.phase = SemtexPhase::StuckWall;
                            st.vx = 0.0;
                            st.vy = 0.0;
                            bell_ring = Some(bi);
                            break;
                        }
                    }

                    // Stick to solid tile wall / floor / ceiling
                    if matches!(st.phase, SemtexPhase::Flying) {
                        let tx = (st.x / 16.0).floor() as i32;
                        let ty = (st.y / 16.0).floor() as i32;
                        let r = &self.world.rooms[self.world.cur_room];
                        let out_of_bounds =
                            st.x < 8.0 || st.y < 8.0 || st.x > r.w as f32 * 16.0 - 8.0 || st.y > r.h as f32 * 16.0 - 8.0;
                        let is_solid = if tx >= 0 && ty >= 0 && (tx as usize) < r.w && (ty as usize) < r.h {
                            matches!(
                                r.tiles[ty as usize * r.w + tx as usize],
                                crate::rooms::RoomTile::Solid | crate::rooms::RoomTile::Platform
                            )
                        } else {
                            true
                        };
                        if out_of_bounds || is_solid {
                            st.phase = SemtexPhase::StuckWall;
                            st.vx = 0.0;
                            st.vy = 0.0;
                            self.audio.trigger(Sfx::UiMove);
                            self.spawn_burst(st.x, st.y, 0xFF8A44, 4);
                        }
                    }
                }
            }
            SemtexPhase::StuckWall => {
                if st.fuse > 0 {
                    st.fuse -= 1;
                    if matches!(st.fuse, 56 | 38 | 22 | 10) {
                        self.audio.trigger(Sfx::UiMove);
                    }
                }
                if st.fuse == 0 {
                    detonate = true;
                }
            }
            SemtexPhase::StuckEnemy(ei) => {
                if let Some(e) = self.world.enemies.get(ei) {
                    if e.alive {
                        st.x = e.x + st.stick_off_x;
                        st.y = (e.y - 12.0) + st.stick_off_y;
                    } else {
                        st.phase = SemtexPhase::StuckWall;
                    }
                } else {
                    st.phase = SemtexPhase::StuckWall;
                }
                if st.fuse > 0 {
                    st.fuse -= 1;
                    if matches!(st.fuse, 56 | 38 | 22 | 10) {
                        self.audio.trigger(Sfx::UiMove);
                    }
                }
                if st.fuse == 0 {
                    detonate = true;
                }
            }
            SemtexPhase::Returning => {
                let tx = self.world.player.px;
                let ty = self.world.player.py - 12.0;
                let dx = tx - st.x;
                let dy = ty - st.y;
                let dist = dx.hypot(dy);
                if dist <= 12.0 {
                    self.world.player.semtex = None;
                    self.world.player.gadget_cd = 28;
                    self.audio.trigger(Sfx::Pickup);
                    return;
                }
                let pull = 9.5f32.min(dist);
                st.x += dx / dist * pull;
                st.y += dy / dist * pull;
            }
        }

        if let Some(bi) = bell_ring {
            if let Some(bm) = self.world.rooms[self.world.cur_room].bumpers.get_mut(bi) {
                bm.hit_flash = 10;
                bm.sway_timer = 72;
            }
            self.audio.trigger(Sfx::Bounce);
            self.spawn_burst(st.x, st.y, 0xFFD866, 8);
        }

        if detonate {
            let bx = st.x;
            let by = st.y;

            // AoE enemy damage (3 dmg within 56px)
            let mut hits = Vec::new();
            for (ei, e) in self.world.enemies.iter().enumerate() {
                if !e.alive {
                    continue;
                }
                let d = (e.x - bx).hypot((e.y - 12.0) - by);
                if d <= 56.0 {
                    hits.push((ei, e.x, e.y));
                }
            }
            for (ei, ex, ey) in hits {
                self.damage_enemy(ei, 3, ex, ey);
            }

            // Ring nearby Tarnished Bells!
            for bm in &mut self.world.rooms[self.world.cur_room].bumpers {
                if (bm.x - bx).hypot(bm.y - by) <= 52.0 {
                    bm.hit_flash = 10;
                    bm.sway_timer = 72;
                }
            }

            // Option C: Safe zero-damage mini-hop / momentum boost if The Cube is close!
            let pcx = self.world.player.px;
            let pcy = self.world.player.py - 12.0;
            let pdx = pcx - bx;
            let pdy = pcy - by;
            let pdist = pdx.hypot(pdy);
            if pdist <= 58.0 {
                let falloff = (1.0 - pdist / 64.0).max(0.35);
                let nx = if pdist > 1.0 { pdx / pdist } else { 0.0 };
                let ny = if pdist > 1.0 { pdy / pdist } else { -1.0 };
                // Gentle vertical hop (~0.78x regular jump) — never breaks room gates!
                if ny < 0.25 || !self.world.player.on_ground {
                    let lift = -5.4 * falloff.max(0.72);
                    if self.world.player.vy > lift {
                        self.world.player.vy = lift;
                    }
                    self.world.player.on_ground = false;
                }
                // Snappy horizontal momentum nudge capped cleanly
                let push = (self.world.player.vx + nx * 3.6 * falloff).clamp(-6.8, 6.8);
                self.world.player.vx = push;
                self.world.player.air_launches_left = self.world.player.air_launches_left.max(1);
                self.world.player.squash = 0.78;
            }

            // Juicy explosion FX
            self.world.fx.shake = self.world.fx.shake.max(10);
            self.world.fx.shockwaves.push((bx, by, 0, 0xFF9B42));
            self.audio.trigger(Sfx::Shatter);
            self.spawn_burst(bx, by, 0xFF7B3B, 18);
            self.spawn_burst(bx, by, 0xFFE17A, 12);

            st.phase = SemtexPhase::Returning;
            st.vx = 0.0;
            st.vy = 0.0;
        }

        self.world.player.semtex = Some(st);
    }

}
