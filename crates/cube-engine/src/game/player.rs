//! Player horizontal movement, automatic slope momentum, Down dive-pump, wavedash,
//! jump/wall-kick, Frost Spikes, and 360° bullet-time aimed launch.

use crate::audio::Sfx;
use super::{CubeGame, GRAVITY, JUMP_VEL, MAX_FALL, SKATE_SPD, WALK_SPD};

impl CubeGame {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn step_horizontal_and_jump(
        &mut self,
        left_now: bool,
        right_now: bool,
        left_edge: bool,
        right_edge: bool,
        _down_now: bool,
        jump_now: bool,
        _slow_step: bool,
    ) {
        // Normal movement uses one crisp, modern run curve (`WALK_SPD`) with no accidental
        // double-tap bursts and no unprompted skate glow/audio. True `skating` boost/glow is
        // reserved for player-earned momentum (Dash/Wavedash, Slopes, Kickers, Prisms, Bells).
        let _ = (left_edge, right_edge);

        // --- Horizontal Movement (Always Responsive + Smooth Slope/Dash Momentum!) ---
        let spike_drag = if self.world.player.spikes_out
            && self.world.player.on_ground
            && self.world.player.slide_timer == 0
        {
            0.78
        } else {
            1.0
        };
        let walk_spd = (WALK_SPD + self.world.progress.stats.skate_bonus * 0.45) * spike_drag;
        let skate_spd = (SKATE_SPD + self.world.progress.stats.skate_bonus) * spike_drag;
        let target_spd = if self.world.player.skating {
            skate_spd
        } else {
            walk_spd
        };

        if self.world.player.clinging_wall != 0 && !self.world.player.aiming && self.world.player.slide_timer == 0 {
            self.world.player.vx = 0.0;
            self.world.player.vy = 0.0;
            self.world.player.skating = false;
        } else if self.world.player.aiming || self.world.player.semtex_aiming {
            // Freeze The Cube completely while aiming (world/enemies stay in slow-mo).
            self.world.player.vx = 0.0;
            self.world.player.vy = 0.0;
        } else if self.world.player.slide_timer > 0 {
            self.world.player.slide_timer -= 1;
            if self.world.player.slide_timer == 0 {
                self.world.player.is_heavy_launch = false;
            }
            if self.world.tick % 2 == 0 {
                let acol = if self.world.player.is_heavy_launch {
                    0x9DEFFF
                } else {
                    0x4CE3FF
                };
                self.world
                    .fx.afterimages
                    .push((self.world.player.px, self.world.player.py, 8, acol));
            }
            if self.world.player.on_ground {
                let opposing =
                    (self.world.player.vx > 0.5 && left_now) || (self.world.player.vx < -0.5 && right_now);
                if opposing {
                    self.world.player.vx *= 0.78;
                    if self.world.tick % 3 == 0 {
                        self.spawn_dust(self.world.player.px, self.world.player.py, self.world.player.vx.signum(), 1);
                    }
                    if self.world.player.vx.abs() < 2.2 {
                        self.world.player.slide_timer = 0;
                    }
                } else {
                    self.world.player.vx *= 0.985;
                    // Flowing out of a grounded Dash preserves momentum automatically!
                    if self.world.player.slide_timer == 0
                        && ((right_now && self.world.player.vx > 1.5)
                            || (left_now && self.world.player.vx < -1.5))
                    {
                        self.world.player.skating = true;
                    }
                }
            } else {
                // Crisp mid-air steering after Bell bounces, ramp launches, and air-dashes!
                // (Only pure horizontal Prism laser rails stay locked on-axis.)
                let on_prism_rail = self.world.player.vy.abs() < 0.05 && self.world.player.vx.abs() > 7.5;
                if !on_prism_rail {
                    if right_now && !left_now {
                        self.world.player.facing_right = true;
                        if self.world.player.vx < 0.0 {
                            self.world.player.vx = (self.world.player.vx + 0.42).min(walk_spd);
                        } else if self.world.player.vx < walk_spd {
                            self.world.player.vx = (self.world.player.vx + 0.34).min(walk_spd);
                        }
                    } else if left_now && !right_now {
                        self.world.player.facing_right = false;
                        if self.world.player.vx > 0.0 {
                            self.world.player.vx = (self.world.player.vx - 0.42).max(-walk_spd);
                        } else if self.world.player.vx > -walk_spd {
                            self.world.player.vx = (self.world.player.vx - 0.34).max(-walk_spd);
                        }
                    }
                }
            }
        } else if right_now && !left_now {
            self.world.player.facing_right = true;
            if !self.world.player.on_ground && self.world.player.skating {
                // Crisp mid-air steering while preserving high ramp/kicker/wavedash speed!
                if self.world.player.vx < 0.0 {
                    let brake = if self.world.player.vx < -walk_spd { 0.38 } else { 0.58 };
                    self.world.player.vx = (self.world.player.vx + brake).min(walk_spd);
                } else if self.world.player.vx < walk_spd {
                    self.world.player.vx = (self.world.player.vx + 0.36).min(walk_spd);
                } else {
                    self.world.player.vx = (self.world.player.vx + 0.03).min(self.world.player.vx.max(walk_spd));
                }
            } else {
                // Crisp icy acceleration curve (reaches top speed in ~5 frames, snappy turnaround!)
                let accel = if self.world.player.vx < -walk_spd {
                    1.05
                } else if self.world.player.vx < 0.0 {
                    0.95
                } else if self.world.player.on_ground {
                    0.62
                } else {
                    0.46
                };
                if self.world.player.on_ground && self.world.player.vx < -3.5 {
                    self.world.player.skid_timer = 6;
                    self.spawn_dust(self.world.player.px - 6.0, self.world.player.py, -1.4, 3);
                }
                if self.world.player.vx < target_spd {
                    self.world.player.vx = (self.world.player.vx + accel).min(target_spd);
                } else if self.world.player.on_ground {
                    // Smooth momentum coast coming off slopes, kickers, or dashes!
                    self.world.player.vx = (self.world.player.vx * 0.982).max(target_spd);
                } else {
                    self.world.player.vx = (self.world.player.vx - accel).max(target_spd);
                }
            }
            if self.world.player.skating && self.world.player.on_ground && self.world.tick % 5 == 0 {
                self.spawn_dust(self.world.player.px - 6.0, self.world.player.py, -0.7, 1);
            }
        } else if left_now && !right_now {
            self.world.player.facing_right = false;
            if !self.world.player.on_ground && self.world.player.skating {
                if self.world.player.vx > 0.0 {
                    let brake = if self.world.player.vx > walk_spd { 0.38 } else { 0.58 };
                    self.world.player.vx = (self.world.player.vx - brake).max(-walk_spd);
                } else if self.world.player.vx > -walk_spd {
                    self.world.player.vx = (self.world.player.vx - 0.36).max(-walk_spd);
                } else {
                    self.world.player.vx = (self.world.player.vx - 0.03).max(self.world.player.vx.min(-walk_spd));
                }
            } else {
                let accel = if self.world.player.vx > walk_spd {
                    1.05
                } else if self.world.player.vx > 0.0 {
                    0.95
                } else if self.world.player.on_ground {
                    0.62
                } else {
                    0.46
                };
                if self.world.player.on_ground && self.world.player.vx > 3.5 {
                    self.world.player.skid_timer = 6;
                    self.spawn_dust(self.world.player.px + 6.0, self.world.player.py, 1.4, 3);
                }
                if self.world.player.vx > -target_spd {
                    self.world.player.vx = (self.world.player.vx - accel).max(-target_spd);
                } else if self.world.player.on_ground {
                    self.world.player.vx = (self.world.player.vx * 0.982).min(-target_spd);
                } else {
                    self.world.player.vx = (self.world.player.vx + accel).min(-target_spd);
                }
            }
            if self.world.player.skating && self.world.player.on_ground && self.world.tick % 5 == 0 {
                self.spawn_dust(self.world.player.px + 6.0, self.world.player.py, 0.7, 1);
            }
        } else if self.world.player.on_ground {
            if self.world.player.skating && self.world.player.vx.abs() > 0.4 {
                // Gentle coast bleed when briefly releasing direction at speed so slopes & ramps stay buttery!
                self.world.player.vx *= 0.96;
            } else {
                self.world.player.vx *= if self.world.player.skid_timer > 0 { 0.76 } else { 0.68 };
                if self.world.player.vx.abs() < 0.25 {
                    self.world.player.vx = 0.0;
                }
            }
        } else {
            // Mid-air momentum decays gently on skate jumps (matching step_slide_gravity) and stops cleanly on walk hops!
            self.world.player.vx *= if self.world.player.skating {
                0.988
            } else {
                0.92
            };
        }

        // --- Jump / Skate Momentum Long-Jump / Wall-Kick (with Wall-Coyote & Ceiling Drop) ---
        let active_wall = if self.world.player.clinging_wall != 0 {
            self.world.player.clinging_wall
        } else if self.world.player.wall_coyote > 0 {
            self.world.player.last_wall
        } else {
            0
        };
        if self.world.player.jump_buf > 0 && (self.world.player.coyote > 0 || active_wall != 0) {
            // Check stone launch ramps BEFORE consuming `jump_buf` for a flat ground jump!
            if self.world.player.coyote > 0 && self.check_ice_kicker() {
                self.world.player.jump_buf = 0;
                self.world.player.coyote = 0;
                self.world.player.aiming = false;
                self.world.player.aim_lock_pt = None;
                return;
            }
            self.world.progress.seen_flags |= 1 << 13;
            // Pressing Jump while grounded in Bullet-Time Aim fires a wavedash!
            if self.world.player.aiming && self.world.player.coyote > 0 {
                self.world.player.aiming = false;
                self.fire_slide(true, left_now, right_now);
            }
            self.world.player.aiming = false;
            self.world.player.aim_lock_pt = None;
            self.world.player.jump_buf = 0;
            if self.world.player.coyote == 0 && active_wall == 2 {
                // Jumping off a ceiling cling drops cleanly instead of bonking straight upward!
                self.world.player.clinging_wall = 0;
                self.world.player.wall_coyote = 0;
                self.world.player.vy = 0.8;
                self.world.player.jump_launched = false;
                self.audio.trigger(Sfx::UiCancel);
            } else {
                if self.world.player.coyote == 0 && active_wall == -1 {
                    self.world.player.vx = walk_spd + 1.45;
                    self.world.player.facing_right = true;
                    self.world.player.slide_cd = 0;
                    self.world.player.air_launches_left = self.max_air_launches();
                } else if self.world.player.coyote == 0 && active_wall == 1 {
                    self.world.player.vx = -(walk_spd + 1.45);
                    self.world.player.facing_right = false;
                    self.world.player.slide_cd = 0;
                    self.world.player.air_launches_left = self.max_air_launches();
                }
                if self.world.player.skating && self.world.player.on_ground && self.world.player.vx.abs() > 3.2 && self.world.tick % 3 == 0 {
                    self.spawn_dust(
                        self.world.player.px,
                        self.world.player.py,
                        -self.world.player.vx.signum() * 0.85,
                        2,
                    );
                }
                self.world.player.clinging_wall = 0;
                self.world.player.wall_coyote = 0;
                self.world.player.vy = JUMP_VEL;
                self.world.player.jump_launched = true;
                self.world.player.on_ground = false;
                self.world.player.coyote = 0;

                if self.world.player.slide_timer > 0 {
                    self.world.player.slide_timer = 0;
                    // Ice Wavedash: jumping out of a grounded slide preserves speed up to SLIDE_SPD!
                    if self.world.player.vx.abs() > 2.8 {
                        self.world.player.skating = true;
                    }
                    self.world.player.vx =
                        self.world.player.vx.clamp(-super::SLIDE_SPD, super::SLIDE_SPD);
                }
                self.world.player.squash = 0.34;
                self.audio.trigger(Sfx::Jump);
                let jx = self.world.player.px;
                let jy = self.world.player.py;
                if self.world.player.skating {
                    self.spawn_dust(jx, jy, -self.world.player.vx.signum() * 1.1, 6);
                    self.spawn_burst(jx, jy - 4.0, 0x9DEFFF, 5);
                } else {
                    self.spawn_dust(jx - 4.0, jy, -0.75, 2);
                    self.spawn_dust(jx + 4.0, jy, 0.75, 2);
                }
            }
        }
        if !jump_now && self.world.player.jump_launched && self.world.player.vy < -2.2 {
            self.world.player.vy *= 0.68;
        }
        if self.world.player.clinging_wall != 0 {
            self.world.player.vy = 0.0;
            if self.world.tick % 10 == 0 {
                let wx = self.world.player.px + self.world.player.clinging_wall as f32 * 10.0;
                self.spawn_burst(wx, self.world.player.py - 11.0, 0x9DEFFF, 2);
            }
        } else if !self.world.player.aiming
            && (self.world.player.slide_timer == 0
                || self.world.player.vy.abs() > 0.25
                || !self.world.player.on_ground)
        {
            // Clean platformer gravity (no accidental mid-air Down fast-fall trap on mobile thumbsticks!)
            let grav_mult = if self.world.player.slide_timer > 0 {
                0.58
            } else if self.world.player.vy.abs() < 1.1 && jump_now {
                0.55
            } else if self.world.player.vy > 1.2 {
                1.14
            } else {
                1.0
            };
            let max_fall = MAX_FALL;
            let zero_grav_rail = self.world.player.slide_timer > 0
                && self.world.player.vy.abs() < 0.05
                && self.world.player.vx.abs() > 7.5;
            if zero_grav_rail {
                self.world.player.vy = 0.0;
            } else {
                self.world.player.vy = (self.world.player.vy + GRAVITY * grav_mult).min(max_fall);
            }
        }

    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn step_spikes_and_aim(
        &mut self,
        spikes_held: bool,
        spikes_edge: bool,
        slide_edge: bool,
        slide_now: bool,
        cancel_edge: bool,
        left_now: bool,
        right_now: bool,
        up_now: bool,
        down_now: bool,
    ) {
        let was_spikes = self.world.player.spikes_out;
        if !self.world.progress.spikes_unlocked {
            self.world.player.spikes_out = false;
        } else if self.hold_spikes_enabled() {
            self.world.player.spikes_out = spikes_held;
        } else if spikes_edge {
            self.world.player.spikes_out = !self.world.player.spikes_out;
        }
        if !self.world.player.spikes_out {
            self.world.player.clinging_wall = 0;
        } else {
            self.world.player.spike_face =
                self.compute_spike_face(left_now, right_now, up_now, down_now);
        }
        if self.world.player.spikes_out && !was_spikes {
            self.world.player.shade_glint = 10;
            self.world.player.spike_anim = 0.08;
            self.spawn_burst(self.world.player.px, self.world.player.py - 12.0, 0xB8F8FF, 8);
            self.audio.trigger(Sfx::SpikesOut);
        } else if !self.world.player.spikes_out && was_spikes {
            self.audio.trigger(Sfx::UiCancel);
        }
        // Smooth punchy spike deploy (with slight overshoot!) & retract animation
        if self.world.player.spikes_out {
            let a = self.world.player.spike_anim;
            if a < 1.0 {
                // Fast snap-out with overshoot up to 1.22, then settle to 1.0
                self.world.player.spike_anim = (a + 0.24).min(1.0);
            }
        } else if self.world.player.spike_anim > 0.0 {
            self.world.player.spike_anim = (self.world.player.spike_anim - 0.22).max(0.0);
        }

        // --- UNIFIED FRAME-1 360° AIM / LAUNCH (no Quick Tackle split!) ---
        if slide_edge && !self.world.player.aiming && !cancel_edge {
            self.world.player.dash_buf = 8;
        }
        if cancel_edge {
            self.world.player.dash_buf = 0;
        }
        let can_start_slide = self.world.player.on_ground
            || self.world.player.clinging_wall != 0
            || self.world.player.air_launches_left > 0;

        if self.world.player.dash_buf > 0
            && self.world.player.slide_cd == 0
            && !self.world.player.aiming
            && can_start_slide
        {
            self.world.player.dash_buf = 0;
            let (ax, ay) = Self::resolve_aim_dir(
                self.world.input.analog_x,
                self.world.input.analog_y,
                left_now,
                right_now,
                up_now,
                down_now,
                self.world.player.facing_right,
            );
            self.world.player.aim_dx = ax;
            self.world.player.aim_dy = ay;
            if self.has_power("aim_launch") {
                // Frame-1 instant Bullet-Time Aim freeze (0ms panic-save)!
                self.world.player.aiming = true;
                self.world.player.aim_ticks = 0;
                self.audio.trigger_aim_enter();
                self.world.player.slide_timer = 0;
                self.world.player.parry_timer = 0;
                self.world.player.is_heavy_launch = false;
                self.world.player.vx = 0.0;
                self.world.player.vy = 0.0;
                self.world.player.squash = -0.22;
                self.world.player.shade_glint = 6;
                if !slide_now {
                    // 1-frame tap/flick fires the real 360° Launch immediately with no screen flash!
                    self.world.player.aiming = false;
                    self.fire_slide(true, left_now, right_now);
                }
            } else {
                self.fire_slide(true, left_now, right_now);
            }
        } else if self.world.player.aiming {
            if cancel_edge {
                self.world.player.aiming = false;
                self.world.player.aim_ticks = 0;
                self.world.player.aim_lock_pt = None;
                // Brief cooldown on mid-air cancel prevents infinite SLIDE -> CANCEL gravity-reset stalls.
                if !self.world.player.on_ground && self.world.player.clinging_wall == 0 {
                    self.world.player.slide_cd = self.world.player.slide_cd.max(12);
                }
                self.audio.trigger(Sfx::UiCancel);
            } else {
                self.world.player.aim_ticks = self.world.player.aim_ticks.saturating_add(1);
                if self.world.player.aim_ticks == 3 {
                    // Anti-strobe: only chime when actually holding into Bullet-Time Aim!
                    self.audio.trigger(Sfx::UiMove);
                } else if self.world.player.aim_ticks == 6 {
                    // Mark Aim tutorial seen ONLY once the player actually holds into Bullet-Time Aim!
                    self.world.progress.seen_flags |= 1 << 14;
                }
                if slide_now {
                    let (ax, ay) = Self::resolve_aim_dir(
                        self.world.input.analog_x,
                        self.world.input.analog_y,
                        left_now,
                        right_now,
                        up_now,
                        down_now,
                        self.world.player.facing_right,
                    );
                    self.world.player.aim_dx = ax;
                    self.world.player.aim_dy = ay;
                    if ax > 0.1 {
                        self.world.player.facing_right = true;
                    } else if ax < -0.1 {
                        self.world.player.facing_right = false;
                    }
                    if self.world.player.aim_ticks >= 3 {
                        let (_, lock) = self.simulate_aim_preview();
                        let lock_i = lock.map(|(x, y)| (x.round() as i32, y.round() as i32));
                        if let Some((lx, ly)) = lock_i {
                            let moved_enough = match self.world.player.aim_lock_pt {
                                None => true,
                                Some((px_l, py_l)) => (lx - px_l).abs() + (ly - py_l).abs() >= 28,
                            };
                            if moved_enough {
                                self.audio.trigger_aim_tick();
                                self.world.player.aim_lock_pt = Some((lx, ly));
                            }
                        } else {
                            self.world.player.aim_lock_pt = None;
                        }
                    }
                }
                if !slide_now {
                    self.world.player.aiming = false;
                    self.world.player.aim_lock_pt = None;
                    self.fire_slide(true, left_now, right_now);
                }
            }
        }

        if self.world.player.spikes_out {
            self.world.player.spike_face =
                self.compute_spike_face(left_now, right_now, up_now, down_now);
        }
    }


    pub(super) fn step_slick_mode(&mut self, left_now: bool, right_now: bool, down_now: bool) {
        if self.world.player.clinging_wall != 0 || self.world.player.aiming {
            self.world.player.skating = false;
            return;
        }
        let holding_dir = left_now || right_now;
        if self.world.player.on_ground && self.world.player.skating {
            let still_fast = self.world.player.vx.abs() > super::WALK_SPD + 0.35;
            // Preserve the player's run/skate state while actively pivoting left <-> right!
            if !down_now && !still_fast && !holding_dir && self.world.player.slide_timer == 0 {
                self.world.player.skating = false;
            }
        } else if !self.world.player.on_ground
            && self.world.player.skating
            && self.world.player.slide_timer == 0
            && self.world.player.vx.abs() < super::WALK_SPD * 0.65
        {
            // Once aerial speed drops back under walking pace, restore full crisp aerial control!
            self.world.player.skating = false;
        }
    }
}
