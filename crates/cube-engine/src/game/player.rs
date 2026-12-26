//! Launch-Only Slingshot Locomotion:
//! - Zero walking & zero standard jump: The Cube moves strictly via 360° Pull-Back Slingshot Launches,
//!   balanced icy floor glides, 45° slope momentum, Tarnished Bells, Prisms, Kickers, and Frost-Spike anchors!
//! - Pure ballistic mid-air trajectories (1:1 with `simulate_aim_preview`) + optional `Down` Fast-Fall Dive.
//! - Unlimited Ground/Wall Bullet-Time Aim + 2.5s (`MIDAIR_FOCUS_MAX`) Focus Window on earned mid-air redirects.

use crate::audio::Sfx;
use crate::types::InputDevice;
use super::{CubeGame, GRAVITY, MAX_FALL, MIDAIR_FOCUS_MAX, WALK_SPD};

impl CubeGame {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn step_horizontal_and_jump(
        &mut self,
        left_now: bool,
        right_now: bool,
        _left_edge: bool,
        _right_edge: bool,
        down_now: bool,
        _jump_now: bool,
        _slow_step: bool,
    ) {
        if self.world.player.clinging_wall != 0
            && !self.world.player.aiming
            && self.world.player.slide_timer == 0
        {
            self.world.player.vx = 0.0;
            self.world.player.vy = 0.0;
            self.world.player.skating = false;
        } else if self.world.player.aiming {
            // Instant Aim-Freeze brake & anchor (world/enemies crawl in slow-mo).
            if self.world.player.on_ground && self.world.player.vx.abs() > 2.4 {
                self.spawn_dust(
                    self.world.player.px,
                    self.world.player.py,
                    self.world.player.vx.signum() * 0.8,
                    3,
                );
            }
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
                    .fx
                    .afterimages
                    .push((self.world.player.px, self.world.player.py, 8, acol));
            }
            if self.world.player.on_ground {
                // Frost Spikes act as an active hockey-stop edge brake on stone!
                if self.world.player.spikes_out {
                    if self.world.player.vx.abs() > 2.0 && self.world.tick % 3 == 0 {
                        self.spawn_dust(
                            self.world.player.px,
                            self.world.player.py,
                            self.world.player.vx.signum(),
                            2,
                        );
                    }
                    self.world.player.vx *= 0.80;
                    if self.world.player.vx.abs() < 1.6 {
                        self.world.player.slide_timer = 0;
                    }
                } else {
                    let glide = if down_now { 0.992 } else { 0.985 };
                    self.world.player.vx *= glide;
                    if self.world.player.vx.abs() > 2.0 {
                        self.world.player.skating = true;
                    }
                }
            }
        } else if self.world.player.on_ground {
            // Balanced Ice Glide on flat stone (carries momentum smoothly into Slopes & Kickers!),
            // with crisp Frost-Spike hockey brake when spikes are deployed.
            if self.world.player.spikes_out {
                if self.world.player.vx.abs() > 1.8 && self.world.tick % 3 == 0 {
                    self.spawn_dust(
                        self.world.player.px,
                        self.world.player.py,
                        self.world.player.vx.signum(),
                        2,
                    );
                    if self.world.fx.frost_marks.len() < 48 {
                        self.world.fx.frost_marks.push(crate::types::FrostMark {
                            x: self.world.player.px - 4.0,
                            y: self.world.player.py,
                            w: 8,
                            life: 90,
                            max_life: 90,
                        });
                    }
                }
                self.world.player.vx *= 0.72;
            } else {
                let slick_bonus = (self.world.progress.stats.skate_bonus * 0.015).min(0.018);
                let coast = if down_now {
                    0.985
                } else {
                    (0.955 + slick_bonus).min(0.978)
                };
                self.world.player.vx *= coast;
                if self.world.player.vx.abs() > 3.0 && self.world.tick % 5 == 0 {
                    self.spawn_dust(
                        self.world.player.px - self.world.player.vx.signum() * 6.0,
                        self.world.player.py,
                        -self.world.player.vx.signum() * 0.7,
                        1,
                    );
                }
            }
            if self.world.player.vx.abs() < 0.18 {
                self.world.player.vx = 0.0;
                self.world.player.skating = false;
            }
        } else {
            // Pure Ballistic Mid-Air Trajectory: zero Left/Right steering drift so live flight
            // matches `simulate_aim_preview` 1:1!
            let _ = (left_now, right_now);
            self.world.player.vx *= 0.988;
        }

        if self.world.player.clinging_wall != 0 {
            self.world.player.vy = 0.0;
        } else if !self.world.player.aiming
            && (self.world.player.slide_timer == 0
                || self.world.player.vy.abs() > 0.25
                || !self.world.player.on_ground)
        {
            // Optional Fast-Fall Dive (Hold Down): drop early onto platforms or dive-pump 45° slopes!
            let diving = down_now
                && !self.world.player.on_ground
                && self.world.player.vy > -1.2
                && self.world.player.prism_cd == 0;
            let grav_mult = if self.world.player.slide_timer > 0 {
                0.58
            } else if diving {
                1.95
            } else if self.world.player.vy > 1.2 {
                1.14
            } else {
                1.0
            };
            let max_fall = if diving { MAX_FALL * 1.25 } else { MAX_FALL };
            let zero_grav_rail = self.world.player.slide_timer > 8
                && self.world.player.vy.abs() < 0.05
                && self.world.player.vx.abs() > 7.5;
            if zero_grav_rail {
                self.world.player.vy = 0.0;
            } else {
                self.world.player.vy = (self.world.player.vy + GRAVITY * grav_mult).min(max_fall);
            }
        }
    }

    /// Compute slingshot `(aim_dx, aim_dy, aim_power, cancel_zone)` across Mouse drag, Analog Stick, and Keyboard.
    fn update_slingshot_aim(
        &mut self,
        left_now: bool,
        right_now: bool,
        up_now: bool,
        down_now: bool,
    ) {
        let direct = self.direct_aim_enabled();
        let use_mouse_drag = self.world.input.input_device == InputDevice::KeyboardMouse
            && self.world.input.mouse_visible
            && self.world.input.drag_anchor.is_some();

        if let Some((ax_0, ay_0)) = self.world.input.drag_anchor.filter(|_| use_mouse_drag) {
            let (raw_dx, raw_dy) = if direct {
                let cx = self.world.player.px - self.world.cam_x;
                let cy = self.world.player.py - 12.0 - self.world.cam_y;
                (self.world.input.mouse_x - cx, self.world.input.mouse_y - cy)
            } else {
                // Click-Anywhere Relative Pull-Back Slingshot: pull opposite to launch direction!
                (ax_0 - self.world.input.mouse_x, ay_0 - self.world.input.mouse_y)
            };
            let dist = raw_dx.hypot(raw_dy);
            if dist > 6.5 {
                self.world.input.drag_left_anchor = true;
            }
            if dist < 5.0 {
                // Inside center anchor deadzone: returning here cancels cleanly on release!
                self.world.player.aim_cancel_zone = true;
                self.world.player.aim_power = 0.0;
            } else {
                self.world.player.aim_cancel_zone = false;
                self.world.player.aim_dx = raw_dx / dist;
                self.world.player.aim_dy = raw_dy / dist;
                self.world.player.aim_power = ((dist - 5.0) / 48.0).clamp(0.0, 1.0);
            }
        } else if self.world.input.analog_mag > 0.01
            || (self.world.input.analog_x.abs() > 0.01 || self.world.input.analog_y.abs() > 0.01)
        {
            self.world.player.aim_cancel_zone = false;
            // On Gamepad, pull Left Stick backward like a physical slingshot unless Direct Aim is enabled!
            let sign = if self.world.input.input_device.is_gamepad() && !direct {
                -1.0
            } else {
                1.0
            };
            self.world.player.aim_dx = self.world.input.analog_x * sign;
            self.world.player.aim_dy = self.world.input.analog_y * sign;
            self.world.player.aim_power = if self.world.input.analog_mag > 0.0 {
                self.world.input.analog_mag.clamp(0.0, 1.0)
            } else {
                1.0
            };
        } else {
            // Digital D-pad / Keyboard fallback: direction keys aim, hold duration ramps power smoothly!
            self.world.player.aim_cancel_zone = false;
            let (dx, dy) = Self::resolve_aim_dir(
                0.0,
                0.0,
                left_now,
                right_now,
                up_now,
                down_now,
                self.world.player.facing_right,
            );
            self.world.player.aim_dx = dx;
            self.world.player.aim_dy = dy;
            self.world.player.aim_power = if self.world.player.aim_ticks == 0 {
                1.0
            } else {
                (0.25 + self.world.player.aim_ticks as f32 / 14.0).clamp(0.25, 1.0)
            };
        }

        if self.world.player.aim_dx > 0.1 {
            self.world.player.facing_right = true;
        } else if self.world.player.aim_dx < -0.1 {
            self.world.player.facing_right = false;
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
            self.spawn_burst(self.world.player.px, self.world.player.py - 12.0, 0xB8F8FF, 8);
            self.audio.trigger(Sfx::SpikesOut);
        } else if !self.world.player.spikes_out && was_spikes {
            self.audio.trigger(Sfx::UiCancel);
        }

        // --- SLINGSHOT AIM & LAUNCH ---
        if slide_edge && !self.world.player.aiming && !cancel_edge {
            self.world.player.dash_buf = 8;
        }
        if cancel_edge {
            self.world.player.dash_buf = 0;
        }
        let grounded_ready = self.world.player.on_ground
            || self.world.player.coyote > 0
            || self.world.player.clinging_wall != 0
            || self.world.player.wall_coyote > 0;
        let can_start_slide = grounded_ready || self.world.player.air_launches_left > 0;

        if self.world.player.dash_buf > 0
            && self.world.player.slide_cd == 0
            && !self.world.player.aiming
            && can_start_slide
        {
            self.world.player.dash_buf = 0;
            if self.world.input.input_device == InputDevice::KeyboardMouse
                && self.world.input.mouse_visible
            {
                self.world.input.drag_anchor =
                    Some((self.world.input.mouse_x, self.world.input.mouse_y));
                self.world.input.drag_left_anchor = false;
            } else {
                self.world.input.drag_anchor = None;
                self.world.input.drag_left_anchor = false;
            }
            self.world.player.aim_ticks = 0;
            self.update_slingshot_aim(left_now, right_now, up_now, down_now);

            if self.has_power("aim_launch") {
                self.world.player.aiming = true;
                self.world.player.slide_timer = 0;
                self.world.player.parry_timer = 0;
                self.world.player.is_heavy_launch = false;
                self.world.player.vx = 0.0;
                self.world.player.vy = 0.0;
                self.world.player.squash = -0.22;
                self.world.player.shade_glint = 6;
                if !slide_now {
                    self.world.player.aiming = false;
                    self.world.input.drag_anchor = None;
                    if !self.world.player.aim_cancel_zone {
                        self.fire_slide(true, left_now, right_now);
                    }
                }
            } else {
                self.fire_slide(true, left_now, right_now);
            }
        } else if self.world.player.aiming {
            let abort_midair = !self.world.player.on_ground && self.world.player.clinging_wall == 0;
            if cancel_edge {
                self.world.player.aiming = false;
                self.world.player.aim_ticks = 0;
                self.world.player.aim_lock_pt = None;
                self.world.player.aim_cancel_zone = false;
                self.world.input.drag_anchor = None;
                if abort_midair {
                    self.world.player.slide_cd = self.world.player.slide_cd.max(12);
                }
                self.audio.trigger(Sfx::UiCancel);
            } else {
                self.world.player.aim_ticks = self.world.player.aim_ticks.saturating_add(1);
                if self.world.player.aim_ticks == 3 {
                    self.audio.trigger(Sfx::UiMove);
                } else if self.world.player.aim_ticks == 6 {
                    self.world.progress.seen_flags |= 1 << 14;
                }
                if slide_now {
                    self.update_slingshot_aim(left_now, right_now, up_now, down_now);
                    if self.world.player.aim_ticks >= 2 && !self.world.player.aim_cancel_zone {
                        let (_, lock) = self.simulate_aim_preview();
                        let lock_i = lock.map(|(x, y)| (x.round() as i32, y.round() as i32));
                        if lock_i.is_some() && lock_i != self.world.player.aim_lock_pt {
                            self.audio.trigger_aim_tick();
                        }
                        self.world.player.aim_lock_pt = lock_i;
                    }
                }

                // 2.5s (`MIDAIR_FOCUS_MAX`) Mid-Air Focus limit (Grounded & Wall-Cling aim are unlimited!)
                let focus_expired = abort_midair && self.world.player.aim_ticks >= MIDAIR_FOCUS_MAX;
                if !slide_now || focus_expired {
                    self.world.player.aiming = false;
                    self.world.player.aim_lock_pt = None;
                    self.world.input.drag_anchor = None;
                    if self.world.player.aim_cancel_zone {
                        self.world.player.aim_cancel_zone = false;
                        if abort_midair {
                            self.world.player.slide_cd = self.world.player.slide_cd.max(12);
                        }
                        if self.world.input.drag_left_anchor || focus_expired {
                            self.audio.trigger(Sfx::UiCancel);
                        }
                    } else {
                        self.fire_slide(true, left_now, right_now);
                    }
                }
            }
        }

        if self.world.player.spikes_out {
            self.world.player.spike_face =
                self.compute_spike_face(left_now, right_now, up_now, down_now);
        }
    }

    pub(super) fn step_slick_mode(&mut self, _left_now: bool, _right_now: bool, down_now: bool) {
        if self.world.player.clinging_wall != 0 || self.world.player.aiming {
            self.world.player.skating = false;
            return;
        }
        if self.world.player.on_ground && self.world.player.skating {
            let still_fast = self.world.player.vx.abs() > WALK_SPD * 0.55;
            if !down_now && !still_fast && self.world.player.slide_timer == 0 {
                self.world.player.skating = false;
            }
        }
    }
}
