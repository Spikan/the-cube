//! Crisp `480×270` 16-bit/32-bit Moody Twilight Gothic renderer for THE CUBE — Act I: The Ashen Belfry:
//! - True pixel-art twilight masonry, stained glass, warm lantern pools & Ashton cameo!
//! - Mixed-case dialogue box with Cube & Ashton portraits (word-wrapped, top-docked on floor)
//! - World Map & Corner Radar with **clear pulsing amber unexplored-exit stubs & room previews!**

use crate::art::{draw_biome_backdrop, draw_foreground_silhouettes, draw_room_tiles};
mod hud;
mod map;
mod menus;

#[cfg(debug_assertions)]
use crate::font::stroke_rect;
use crate::font::{
    draw_text_centered, draw_text_shadow, fill_rect, fill_rect_alpha, put_px, SCREEN_H, SCREEN_W,
};
use crate::game::CubeGame;
use crate::gfx::{
    apply_vignette_lut, draw_line, draw_ring, fill_circle, fill_circle_alpha, fill_ellipse_alpha,
    radial_glow,
};
use crate::items::draw_coin_icon;
use crate::png_sheet::SpriteKey;
use crate::rooms::{floor_biome, EnemyKind, PedestalKind, RoomKind, TILE};
use crate::sprites::{
    draw_ash_coffer, draw_ash_husk, draw_ashton, draw_censer_wisp, draw_cryo_font,
    draw_door_emblem, draw_gate_lever, draw_kiln_brute, draw_kiln_warden, draw_merchant,
    draw_pedestal, draw_rime_barrier, draw_rune_tablet, draw_shield_acolyte, draw_tarnished_bell,
};
use crate::types::Mode;
use crate::world::{DoorSide, WorldRoom};

pub const TRANS_FRAMES: u8 = 12;
const INK: u32 = 0x120A18;

#[inline]
fn bell_sway_px(sway_timer: u8) -> i32 {
    if sway_timer > 0 {
        let s = sway_timer as f32;
        ((s * 0.45).sin() * (s / 72.0) * 4.0).round() as i32
    } else {
        0
    }
}


impl CubeGame {
    pub fn live_completion_pct(&self) -> u32 {
        crate::save::compute_completion_pct(
            self.world.rooms.iter().filter(|r| r.visited).count(),
            self.world.rooms.len(),
            self.world.progress.bosses_defeated,
            self.world.progress.spikes_unlocked,
            self.world.progress.gates_open,
            self.world.progress.items.len(),
        )
    }

    pub(crate) fn render_room_into_prev(&mut self) {
        let mut buf = std::mem::take(&mut self.prev_room_fb);
        if buf.len() != SCREEN_W * SCREEN_H {
            buf.resize(SCREEN_W * SCREEN_H, 0);
        }
        self.render_room_to(&mut buf);
        self.prev_room_fb = buf;
    }

    /// Unified Tarnished Bell renderer used in both normal gameplay and the Aim-Freeze overlay.
    /// Uses a single physically damped bronze pendulum pivoted from the chain loop (smooth, weighty, zero jitter).
    fn draw_bell_entity(&self, fb: &mut [u32], b: &crate::types::Bumper, ox: i32, oy: i32) {
        let (base_x, bcy, br) = (b.x as i32 + ox, b.y as i32 + oy, b.r as i32);
        if self.sprites.has(SpriteKey::TarnishedBell) {
            // Single unified pendulum: gentle 1px breeze idle, quadratically damped heavy swing on hit!
            let (dx, ang) = if b.sway_timer > 0 {
                let norm = (b.sway_timer as f32 / 24.0).clamp(0.0, 1.0);
                let damp = norm * norm;
                let phase = (24.0 - b.sway_timer as f32) * 0.44;
                let pend = phase.sin() * damp;
                ((pend * 4.5).round() as i32, -pend * 0.22)
            } else {
                let breeze = ((self.world.tick as f32 * 0.032 + b.x * 0.06).sin() * 1.0).round() as i32;
                (breeze, 0.0)
            };
            let bcx = base_x + dx;
            let chain_top = bcy - 36;
            let chain_bot = bcy - 16;
            let chain_h = (chain_bot - chain_top).max(1);
            for ly in (chain_top..chain_bot).step_by(5) {
                let t = (ly - chain_top) as f32 / chain_h as f32;
                let lx = base_x + (dx as f32 * t).round() as i32;
                fill_rect(fb, lx - 1, ly, 2, 4, 0x4A465C);
            }
            let glow_c = if b.hit_flash > 0 { 0xFFF2A6 } else { 0x7CF3FF };
            radial_glow(fb, bcx, bcy, br + 15, glow_c, if b.hit_flash > 0 { 115 } else { 44 });
            self.sprites.blit_bottom_center_transformed(
                SpriteKey::TarnishedBell,
                fb,
                bcx,
                bcy + 17,
                false,
                b.hit_flash > 8,
                ang,
                1.0,
                1.0,
            );
            if b.hit_flash > 0 {
                draw_ring(
                    fb,
                    bcx,
                    bcy + 2,
                    br + 6 + (12 - b.hit_flash as i32) / 3,
                    1,
                    0xFFF2A6,
                    (b.hit_flash as u32 * 16).min(210),
                );
            }
        } else {
            let sway = bell_sway_px(b.sway_timer);
            draw_tarnished_bell(fb, base_x + sway, bcy, br, b.hit_flash, self.world.tick);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_world_door(
        &self,
        fb: &mut [u32],
        room: &WorldRoom,
        door: &crate::world::DoorLink,
        dest_kind: RoomKind,
        open: bool,
        gated_closed: bool,
        ox: i32,
        oy: i32,
    ) {
        let pulse = (self.world.tick / 12) % 2 == 0;
        let (frame_c, accent_c, glow_c) = match dest_kind {
            RoomKind::Boss => (0x6B1828, 0xFF4757, if pulse { 0xFF2E4C } else { 0xFF9F43 }),
            RoomKind::Treasure => (0x7D581B, 0xFFE26A, if pulse { 0xFFF7B8 } else { 0xFFB042 }),
            RoomKind::Shop => (0x5E3E6E, 0xFFB042, if pulse { 0xFFE27A } else { 0xFF9F43 }),
            _ => (0x3D355C, 0x7CF3FF, if pulse { 0xE6FCFF } else { 0x62C8E8 }),
        };
        let frame_hi = match dest_kind {
            RoomKind::Boss => 0xA83244,
            RoomKind::Treasure => 0xC49438,
            RoomKind::Shop => 0x8F6A9E,
            _ => 0x685F8C,
        };
        let truly_open = open && !gated_closed;

        match door.side {
            DoorSide::Left => {
                let y = door.pos as i32 * TILE + oy;
                // Carved gothic stone pilaster frame with voussoir blocks & keystone cap
                fill_rect(fb, ox, y - 6, 20, 74, INK);
                fill_rect(fb, ox, y - 4, 18, 70, frame_c);
                fill_rect(fb, ox + 16, y - 4, 2, 70, frame_hi);
                // Top lintel & bottom plinth flush with carved pilaster
                fill_rect(fb, ox, y - 6, 20, 5, INK);
                fill_rect(fb, ox, y - 5, 19, 3, frame_hi);
                fill_rect(fb, ox, y + 63, 20, 5, INK);
                fill_rect(fb, ox, y + 64, 19, 3, frame_hi);
                // Carved horizontal voussoir mortar lines along pilaster
                for vy in (y + 4..y + 60).step_by(12) {
                    fill_rect(fb, ox + 11, vy, 7, 1, INK);
                }
                if truly_open {
                    radial_glow(fb, ox + 10, y + 32, 26, accent_c, 36);
                    fill_rect(fb, ox, y + 1, 13, 62, 0x06030A);
                    fill_rect(fb, ox + 13, y + 1, 2, 62, accent_c);
                    fill_rect(fb, ox + 13, y + 1, 1, 62, glow_c);
                    // Stepped inner arch shadow inside doorway top
                    fill_rect(fb, ox + 9, y + 1, 4, 4, 0x1A1426);
                    fill_rect(fb, ox + 11, y + 5, 2, 4, 0x1A1426);
                    draw_text_shadow(fb, ox + 20, y + 26, "<", glow_c, 1);
                } else if gated_closed {
                    fill_rect(fb, ox + 2, y + 1, 14, 62, 0x09070F);
                    for by in (y + 5..y + 60).step_by(9) {
                        fill_rect(fb, ox + 2, by, 14, 3, 0x4E5368);
                        fill_rect(fb, ox + 2, by, 14, 1, 0x7A829C);
                    }
                    // Heavy riveted vertical lock bar + crimson seal lock
                    fill_rect(fb, ox + 12, y + 1, 4, 62, 0x6E758F);
                    fill_rect(fb, ox + 12, y + 1, 1, 62, 0x9BA3BD);
                    for ry in (y + 9..y + 58).step_by(12) {
                        put_px(fb, ox + 14, ry, INK);
                    }
                    fill_circle(fb, ox + 14, y + 32, 4, INK);
                    fill_circle(fb, ox + 14, y + 32, 3, 0xD94E4E);
                    put_px(fb, ox + 13, y + 31, 0xFF9E9E);
                } else {
                    fill_rect(fb, ox + 4, y + 1, 9, 62, accent_c);
                    fill_rect(fb, ox + 11, y + 1, 2, 62, glow_c);
                }
                if matches!(dest_kind, RoomKind::Boss | RoomKind::Treasure) {
                    draw_door_emblem(fb, ox + 22, y - 10, dest_kind, glow_c);
                }
            }
            DoorSide::Right => {
                let x = room.w as i32 * TILE - 20 + ox;
                let y = door.pos as i32 * TILE + oy;
                fill_rect(fb, x, y - 6, 20, 74, INK);
                fill_rect(fb, x + 2, y - 4, 18, 70, frame_c);
                fill_rect(fb, x + 2, y - 4, 2, 70, frame_hi);
                fill_rect(fb, x, y - 6, 20, 5, INK);
                fill_rect(fb, x + 1, y - 5, 19, 3, frame_hi);
                fill_rect(fb, x, y + 63, 20, 5, INK);
                fill_rect(fb, x + 1, y + 64, 19, 3, frame_hi);
                for vy in (y + 4..y + 60).step_by(12) {
                    fill_rect(fb, x + 2, vy, 7, 1, INK);
                }
                if truly_open {
                    radial_glow(fb, x + 10, y + 32, 26, accent_c, 36);
                    fill_rect(fb, x + 7, y + 1, 13, 62, 0x06030A);
                    fill_rect(fb, x + 5, y + 1, 2, 62, accent_c);
                    fill_rect(fb, x + 6, y + 1, 1, 62, glow_c);
                    fill_rect(fb, x + 7, y + 1, 4, 4, 0x1A1426);
                    fill_rect(fb, x + 7, y + 5, 2, 4, 0x1A1426);
                    draw_text_shadow(fb, x - 7, y + 26, ">", glow_c, 1);
                } else if gated_closed {
                    fill_rect(fb, x + 4, y + 1, 14, 62, 0x09070F);
                    for by in (y + 5..y + 60).step_by(9) {
                        fill_rect(fb, x + 4, by, 14, 3, 0x4E5368);
                        fill_rect(fb, x + 4, by, 14, 1, 0x7A829C);
                    }
                    fill_rect(fb, x + 4, y + 1, 4, 62, 0x6E758F);
                    fill_rect(fb, x + 7, y + 1, 1, 62, 0x9BA3BD);
                    for ry in (y + 9..y + 58).step_by(12) {
                        put_px(fb, x + 5, ry, INK);
                    }
                    fill_circle(fb, x + 6, y + 32, 4, INK);
                    fill_circle(fb, x + 6, y + 32, 3, 0xD94E4E);
                    put_px(fb, x + 5, y + 31, 0xFF9E9E);
                } else {
                    fill_rect(fb, x + 7, y + 1, 9, 62, accent_c);
                    fill_rect(fb, x + 7, y + 1, 2, 62, glow_c);
                }
                if matches!(dest_kind, RoomKind::Boss | RoomKind::Treasure) {
                    draw_door_emblem(fb, x - 2, y - 10, dest_kind, glow_c);
                }
            }
            DoorSide::Up => {
                let x = door.pos as i32 * TILE + ox;
                fill_rect(fb, x - 6, oy, 76, 28, INK);
                fill_rect(fb, x - 4, oy, 72, 26, frame_c);
                fill_rect(fb, x - 4, oy + 24, 72, 2, frame_hi);
                for vx in (x + 6..x + 62).step_by(14) {
                    fill_rect(fb, vx, oy + 19, 1, 7, INK);
                }
                if truly_open {
                    radial_glow(fb, x + 32, oy + 14, 26, accent_c, 32);
                    fill_rect(fb, x + 2, oy, 60, 21, 0x06030A);
                    fill_rect(fb, x - 2, oy + 21, 68, 2, accent_c);
                    draw_text_shadow(fb, x + 29, oy + 28, "^", glow_c, 1);
                } else if gated_closed {
                    fill_rect(fb, x + 2, oy + 2, 60, 21, 0x09070F);
                    for bx in (x + 6..x + 58).step_by(9) {
                        fill_rect(fb, bx, oy + 2, 3, 21, 0x6E758F);
                        fill_rect(fb, bx, oy + 2, 1, 21, 0x9BA3BD);
                    }
                    fill_rect(fb, x + 2, oy + 19, 60, 4, 0x4E5368);
                    fill_rect(fb, x + 2, oy + 19, 60, 1, 0x7A829C);
                    fill_circle(fb, x + 32, oy + 21, 4, INK);
                    fill_circle(fb, x + 32, oy + 21, 3, 0xD94E4E);
                    put_px(fb, x + 31, oy + 20, 0xFF9E9E);
                }
                if matches!(dest_kind, RoomKind::Treasure) {
                    draw_door_emblem(fb, x + 32, oy + 12, dest_kind, glow_c);
                }
            }
            DoorSide::Down => {
                let x = door.pos as i32 * TILE + ox;
                let y = (room.h as i32 - 2) * TILE + oy;
                fill_rect(fb, x - 4, y + 1, 72, 31, INK);
                fill_rect(fb, x - 2, y + 3, 68, 28, frame_c);
                fill_rect(fb, x + 2, y + 4, 60, 26, 0x06030A);
                for sx in (x + 9..x + 60).step_by(10) {
                    fill_rect(fb, sx, y + 5, 2, 24, 0x262038);
                    put_px(fb, sx, y + 5, 0x3D355C);
                }
                if truly_open {
                    fill_rect(fb, x + 2, y + 2, 60, 3, glow_c);
                    fill_rect(fb, x + 2, y + 2, 60, 1, 0xFFFFFF);
                    draw_text_shadow(fb, x + 29, y - 10, "v", glow_c, 1);
                } else if gated_closed {
                    fill_rect(fb, x - 2, y, 68, 6, INK);
                    fill_rect(fb, x, y + 1, 64, 4, 0x6E758F);
                    fill_rect(fb, x, y + 1, 64, 1, 0x9BA3BD);
                    fill_circle(fb, x + 32, y + 3, 4, INK);
                    fill_circle(fb, x + 32, y + 3, 3, 0xD94E4E);
                    put_px(fb, x + 31, y + 2, 0xFF9E9E);
                }
            }
        }
    }

    pub(crate) fn render_room_to(&self, fb: &mut [u32]) {
        let sx_off = if self.world.fx.shake > 0 && self.world.dialogue.is_none() && self.screen_shake_enabled() {
            ((self.world.tick as i32 * 7) % 5) - 2
        } else {
            0
        };
        let sy_off = if self.world.fx.shake > 0 && self.world.dialogue.is_none() && self.screen_shake_enabled() {
            ((self.world.tick as i32 * 13) % 5) - 2
        } else {
            0
        };
        let ox = sx_off - self.world.cam_x.round() as i32;
        let oy = sy_off - self.world.cam_y.round() as i32;
        let cur_idx = self.world.cur_room;
        let room = &self.world.rooms[cur_idx];
        let b_info = floor_biome(room.biome);

        draw_biome_backdrop(
            fb,
            room.id,
            b_info,
            room.kind,
            self.world.tick,
            self.world.cam_x,
            self.world.cam_y,
            sx_off,
            sy_off,
        );
        // Subtle "friendly spy plane" paper glider drifting across the moonlit sky in R00 / R09!
        if room.id == 0 || room.id == 9 {
            let cycle = (self.world.tick % 900) as i32;
            if cycle < 320 {
                let gx = -12 + cycle * 2;
                let gy = 34 + ((cycle as f32 * 0.06).sin() * 5.0).round() as i32;
                draw_line(fb, gx, gy, gx + 7, gy + 1, 1, 0xD8F8FF);
                draw_line(fb, gx + 2, gy - 2, gx + 5, gy, 1, 0x9DEFFF);
                put_px(fb, gx - 1, gy, 0x7CF3FF);
            }
        }

        for &(tx, ty) in &room.torches {
            let phase = tx as f32 * 0.13 + ty as f32 * 0.07;
            let wave = (self.world.tick as f32 * 0.24 + phase).sin() * 0.65
                + (self.world.tick as f32 * 0.61 + phase * 1.9).sin() * 0.35;
            let flick = (wave * 2.5).round() as i32;
            let warm_outer = if b_info.id == 0 || b_info.id >= 4 {
                0xFF9C42
            } else {
                b_info.mote_color
            };
            // Layered soft outer pool + bright inner core for natural candle flicker.
            radial_glow(
                fb,
                tx + ox,
                ty - 4 + oy,
                60 + flick * 3,
                warm_outer,
                34 + (flick.max(0) as u32 * 6),
            );
            radial_glow(
                fb,
                tx + ox,
                ty - 4 + oy,
                28 + flick * 2,
                0xFFD478,
                58 + (flick.max(0) as u32 * 9),
            );
            if self.sprites.has(SpriteKey::WallTorch) {
                let tf = ((self.world.tick as usize + tx.unsigned_abs() as usize * 3) / 7)
                    % self.sprites.frame_count(SpriteKey::WallTorch).max(1);
                self.sprites.blit_frame_bottom_center(SpriteKey::WallTorch, fb, tx + ox, ty + 11 + oy, tf, false, false);
            } else {
                fill_rect(fb, tx - 3 + ox, ty + 1 + oy, 6, 3, INK);
                fill_rect(fb, tx - 2 + ox, ty + 3 + oy, 4, 8, 0x3D2A24);
                let fx = tx + ox + ((wave * 0.8).round() as i32);
                fill_ellipse_alpha(fb, fx, ty - 3 + oy, 4, 5 + flick.max(0), b_info.mote_color, 250);
                fill_circle(fb, fx, ty - 2 + oy, 2, 0xFFF7B8);
                put_px(fb, fx, ty - 2 + oy, 0xFFFFFF);
            }
            // Occasional rising spark drifting upward from each torch sconce.
            let sp_t = (self.world.tick + (tx.unsigned_abs() * 7)) % 42;
            if sp_t < 24 {
                let sp_y = ty - 8 - (sp_t as i32 * 3) / 4;
                let sp_x = tx + ((self.world.tick as f32 * 0.14 + phase).sin() * 4.0).round() as i32;
                let sp_col = if sp_t < 10 { 0xFFF4B8 } else { warm_outer };
                put_px(fb, sp_x + ox, sp_y + oy, sp_col);
            }
        }

        // Biome-specific ambient weather particles.
        let t = self.world.tick;
        match b_info.id {
            0 => {
                // Frost Threshold: diagonal moonlit snowfall.
                for m in 0..28u32 {
                    let speed = 1 + (m % 2);
                    let my = ((t * speed + m * 29) % (SCREEN_H as u32 + 12)) as i32 - 6;
                    let drift = ((t as f32 * 0.045 + m as f32 * 1.3).sin() * 6.0) as i32;
                    let mx = (((m * 53 + 17) as i32 - (t as i32 * speed as i32) / 2 + drift)
                        .rem_euclid(SCREEN_W as i32 + 16))
                        - 8;
                    let col = if m % 3 == 0 { 0xEAF8FF } else { 0x9DEFFF };
                    if m % 5 == 0 {
                        fill_circle_alpha(fb, mx, my, 1, col, 130);
                        put_px(fb, mx, my, 0xFFFFFF);
                    } else {
                        put_px(fb, mx, my, col);
                    }
                }
            }
            3 => {
                // Keep R07 boss ambient embers sparse & subdued so bright fireballs pop; R11 draws its own abyss embers in art.rs.
                if room.id != 11 {
                    let count = if room.kind == RoomKind::Boss { 10u32 } else { 20u32 };
                    for m in 0..count {
                        let speed = 1 + (m % 2);
                        let my = SCREEN_H as i32 + 6 - (((t * speed + m * 31) % (SCREEN_H as u32 + 12)) as i32);
                        let sway = ((t as f32 * 0.08 + m as f32 * 1.7).sin() * 7.0) as i32;
                        let mx = ((m * 47 + 23) as i32 + sway).rem_euclid(SCREEN_W as i32 - 16) + 8;
                        let col = if room.kind == RoomKind::Boss { 0x6E2A22 } else if m % 3 == 0 { 0xFFE58A } else { 0xFF7B38 };
                        fill_circle_alpha(fb, mx, my, 1, col, if room.kind == RoomKind::Boss { 80 } else { 120 });
                        if room.kind != RoomKind::Boss {
                            put_px(fb, mx, my, if m % 2 == 0 { 0xFFF7D0 } else { 0xFFB35C });
                        }
                    }
                }
            }
            4 => {
                // High Spire Overlook: brisk wind-driven frost crystals.
                for m in 0..26u32 {
                    let speed = 2 + (m % 2);
                    let my = ((t * speed + m * 23) % (SCREEN_H as u32 + 10)) as i32 - 5;
                    let mx = (((m * 61 + 11) as i32 - (t as i32 * speed as i32))
                        .rem_euclid(SCREEN_W as i32 + 20))
                        - 10;
                    let col = if m % 2 == 0 { 0xD8F8FF } else { 0x86D4FF };
                    put_px(fb, mx, my, col);
                    if m % 3 == 0 {
                        put_px(fb, mx + 1, my - 1, 0x86D4FF);
                    }
                }
            }
            2 => {
                // Sunken Undercroft: slow descending soot & drifting cool damp motes.
                for m in 0..18u32 {
                    let my = ((t / 2 + m * 37) % (SCREEN_H as u32)) as i32;
                    let drift = ((t as f32 * 0.03 + m as f32 * 2.1).sin() * 10.0) as i32;
                    let mx = ((m * 43 + 19) as i32 + drift).rem_euclid(SCREEN_W as i32 - 24) + 12;
                    fill_circle_alpha(fb, mx, my, 1, b_info.mote_color, 85);
                    if m % 4 == 0 {
                        put_px(fb, mx, my, 0x9BB6C9);
                    }
                }
            }
            _ => {
                // Ashen Belfry: gently swirling ash flakes descending through twilight air.
                for m in 0..22u32 {
                    let my = ((t / 2 + m * 29 + (m % 3) * 11) % (SCREEN_H as u32 + 8)) as i32 - 4;
                    let sway = ((t as f32 * 0.045 + m as f32 * 1.4).sin() * 9.0) as i32;
                    let mx = ((m * 41 + room.biome * 19) as i32 + sway).rem_euclid(SCREEN_W as i32 - 24) + 12;
                    fill_circle_alpha(fb, mx, my, 1, b_info.mote_color, 105);
                    if m % 3 == 0 {
                        put_px(fb, mx, my, 0xE6DDE8);
                    }
                }
            }
        }

        let boss_lock = self.room_boss_locked();
        let down_gated = self.is_door_gated_closed(cur_idx, DoorSide::Down);
        draw_room_tiles(
            fb,
            room,
            b_info,
            self.world.cam_x,
            self.world.cam_y,
            sx_off,
            sy_off,
            !boss_lock && !down_gated,
            self.world.tick,
        );

        // Diegetic Prism alignment sightlines: draw subtle pulsing dashed cyan beams between
        // paired 45° Prisms sharing an unobstructed row or column so players immediately read bank highways!
        {
            let mut prisms: Vec<(usize, usize)> = Vec::new();
            for ty in 0..room.h {
                let row = ty * room.w;
                for tx in 0..room.w {
                    if matches!(
                        room.tiles[row + tx],
                        crate::rooms::RoomTile::PrismSlash | crate::rooms::RoomTile::PrismBackslash
                    ) {
                        prisms.push((tx, ty));
                    }
                }
            }
            let phase = (self.world.tick as i32 / 3) % 12;
            for i in 0..prisms.len() {
                let (x1, y1) = prisms[i];
                for &(x2, y2) in &prisms[i + 1..] {
                    if y1 == y2 && x2 > x1 + 1 {
                        let clear = (x1 + 1..x2)
                            .all(|tx| room.tiles[y1 * room.w + tx] != crate::rooms::RoomTile::Solid);
                        if clear {
                            let py = y1 as i32 * TILE + 8 + oy;
                            let px0 = x1 as i32 * TILE + 16 + ox;
                            let px1 = x2 as i32 * TILE + ox;
                            for sx in (px0..px1).step_by(2) {
                                if (sx + phase).rem_euclid(12) < 5 {
                                    fill_rect_alpha(fb, sx, py, 2, 1, 0x7CF3FF, 92);
                                }
                            }
                        }
                    } else if x1 == x2 && y2 > y1 + 1 {
                        let clear = (y1 + 1..y2)
                            .all(|ty| room.tiles[ty * room.w + x1] != crate::rooms::RoomTile::Solid);
                        if clear {
                            let px = x1 as i32 * TILE + 8 + ox;
                            let py0 = y1 as i32 * TILE + 16 + oy;
                            let py1 = y2 as i32 * TILE + oy;
                            for sy in (py0..py1).step_by(2) {
                                if (sy + phase).rem_euclid(12) < 5 {
                                    fill_rect_alpha(fb, px, sy, 1, 2, 0x7CF3FF, 92);
                                }
                            }
                        }
                    }
                }
            }
        }

        for door in &room.doors {
            let dest = &self.world.rooms[door.target_room];
            let dest_kind = dest.kind;
            let closed = self.is_door_link_closed(door);
            self.draw_world_door(fb, room, door, dest_kind, !boss_lock, closed, ox, oy);
            // Diegetic Cryo Font wayfinding: cool frost mist & pulsing Font diamond on doorways leading to a sanctuary!
            if !closed && !boss_lock && dest.shrine.is_some() {
                let (dx_base, dy_base) = match door.side {
                    DoorSide::Left => (ox + 18, door.pos as i32 * TILE + 32 + oy),
                    DoorSide::Right => (room.w as i32 * TILE - 18 + ox, door.pos as i32 * TILE + 32 + oy),
                    DoorSide::Up => (door.pos as i32 * TILE + 32 + ox, oy + 26),
                    DoorSide::Down => (door.pos as i32 * TILE + 32 + ox, (room.h as i32 - 2) * TILE - 10 + oy),
                };
                radial_glow(fb, dx_base, dy_base, 26, 0x62E8FF, 38);
                for k in 0..4i32 {
                    let drift = (self.world.tick as i32 + k * 11) % 28;
                    let sway = (((self.world.tick as f32 * 0.08) + k as f32 * 1.7).sin() * 8.0) as i32;
                    let (mx, my) = match door.side {
                        DoorSide::Left => (dx_base + drift, dy_base + sway),
                        DoorSide::Right => (dx_base - drift, dy_base + sway),
                        DoorSide::Up => (dx_base + sway, dy_base + drift),
                        DoorSide::Down => (dx_base + sway, dy_base - drift),
                    };
                    fill_circle_alpha(fb, mx, my, 2, 0x9DEFFF, 130);
                }
                let bob = ((self.world.tick as f32 * 0.1).sin() * 2.0) as i32;
                let ix = if door.side == DoorSide::Left { dx_base + 12 } else if door.side == DoorSide::Right { dx_base - 12 } else { dx_base };
                let iy = dy_base - 24 + bob;
                fill_circle(fb, ix, iy, 4, 0x162C42);
                fill_circle(fb, ix, iy, 3, 0x7CF3FF);
                put_px(fb, ix - 1, iy - 1, 0xFFFFFF);
            }
            if closed && self.world.dialogue.is_none() {
                let near_door = match door.side {
                    DoorSide::Right => {
                        self.world.player.px > room.w as f32 * 16.0 - 76.0
                            && (self.world.player.py - (door.pos + 4) as f32 * 16.0).abs() < 48.0
                    }
                    DoorSide::Left => {
                        self.world.player.px < 76.0
                            && (self.world.player.py - (door.pos + 4) as f32 * 16.0).abs() < 48.0
                    }
                    DoorSide::Up => {
                        self.world.player.py < 76.0
                            && (self.world.player.px - (door.pos + 3) as f32 * 16.0).abs() < 56.0
                    }
                    DoorSide::Down => {
                        self.world.player.py > room.h as f32 * 16.0 - 76.0
                            && (self.world.player.px - (door.pos + 3) as f32 * 16.0).abs() < 56.0
                    }
                };
                if near_door {
                    let has_local_lever = door
                        .gate_flag
                        .map(|fid| room.levers.iter().any(|lv| lv.flag_id == fid))
                        .unwrap_or(false);
                    let msg = if door.gate_flag == Some(1) {
                        "Defeat the Belfry Keeper"
                    } else if has_local_lever {
                        "Pull nearby Lever"
                    } else {
                        "Locked from other side"
                    };
                    let (lx, ly) = match door.side {
                        DoorSide::Right => (room.w as i32 * 16 - 78 + ox, door.pos as i32 * 16 - 12 + oy),
                        DoorSide::Left => (78 + ox, door.pos as i32 * 16 - 12 + oy),
                        DoorSide::Up => ((door.pos + 2) as i32 * 16 + ox, 32 + oy),
                        DoorSide::Down => ((door.pos + 2) as i32 * 16 + ox, room.h as i32 * 16 - 32 + oy),
                    };
                    draw_text_centered(fb, lx, ly, msg, 0xFF9E9E, 1);
                }
            }
        }

        let dev = self.world.input.input_device;
        if let Some((shx, shy)) = room.shrine {
            let (fx, fy) = (shx as i32 + ox, shy as i32 + oy);
            if self.sprites.has(SpriteKey::CryoFont) {
                let t = self.world.tick as f32;
                let glow_r = 44 + ((t * 0.05).sin() * 3.0) as i32;
                radial_glow(fb, fx, fy - 24, glow_r, 0x62D8FF, 54);
                fill_ellipse_alpha(fb, fx, fy - 1, 16, 3, 0x05030B, 140);
                let cf_frame = (self.world.tick as usize / 5) % self.sprites.frame_count(SpriteKey::CryoFont).max(1);
                self.sprites.blit_frame_bottom_center(SpriteKey::CryoFont, fb, fx, fy, cf_frame, false, false);
            } else {
                draw_cryo_font(fb, fx, fy, self.world.tick);
            }
            if (self.world.player.px - shx).abs() < 40.0
                && (self.world.player.py - shy).abs() < 46.0
                && self.world.dialogue.is_none()
            {
                let msg = format!("[{}] Rest", dev.up());
                draw_text_centered(fb, shx as i32 + ox, shy as i32 - 48 + oy, &msg, 0x9DEFFF, 1);
            }
        }
        if room.key == "ember_gauntlet" {
            let (tx, ty) = (1480 + ox, 224 + oy);
            let pulse = ((self.world.tick as f32 * 0.14).sin() * 4.0) as i32;
            radial_glow(fb, tx, ty - 14, 22 + pulse, 0x7CF3FF, 72);
            fill_rect(fb, tx - 8, ty - 2, 16, 2, 0x3D9AD1);
            draw_ring(fb, tx, ty - 14, 9 + (pulse / 2), 2, 0xE8FCFF, 230);
            fill_circle(fb, tx, ty - 14, 4, 0x7CF3FF);
            if (self.world.player.px - 1480.0).abs() < 28.0
                && (self.world.player.py - 224.0).abs() < 42.0
                && self.world.dialogue.is_none()
            {
                let msg = format!("[{}] Return", dev.up());
                draw_text_centered(fb, tx, ty - 38, &msg, 0x7CF3FF, 1);
            }
        }
        for v in &room.vents {
            let interval = v.interval.max(60) as f32;
            let heat = (v.timer as f32 / interval).clamp(0.0, 1.0);
            let jitter = if heat >= 0.80 && (self.world.tick % 2) == 0 {
                if (self.world.tick / 2) % 2 == 0 { 1 } else { -1 }
            } else {
                0
            };
            let vx = v.x as i32 + ox + jitter;
            let vy = v.y as i32 + oy;
            let core_col = if v.burst_cd > 8 || heat >= 0.88 {
                0xFFF2A6
            } else if heat >= 0.60 {
                0xFF7B29
            } else if heat >= 0.30 {
                0x8A281E
            } else {
                0x2A1A22
            };
            let glow_a = (heat * 95.0) as u8 + if v.burst_cd > 0 { 40 } else { 0 };
            if glow_a > 12 {
                radial_glow(fb, vx, vy, 12 + (heat * 10.0) as i32, core_col, glow_a.min(130) as u32);
            }
            // Bolted brass-rimmed iron boiler grate (`16×16`).
            fill_rect(fb, vx - 8, vy - 8, 16, 16, INK);
            fill_rect(fb, vx - 7, vy - 7, 14, 14, 0x3C313A);
            fill_rect(fb, vx - 6, vy - 6, 12, 12, 0x6F5135);
            fill_rect(fb, vx - 5, vy - 5, 10, 10, core_col);
            // Iron vent slats over the glowing furnace core.
            fill_rect(fb, vx - 5, vy - 2, 10, 1, 0x241A24);
            fill_rect(fb, vx - 5, vy + 1, 10, 1, 0x241A24);
            // Corner brass rivets.
            put_px(fb, vx - 6, vy - 6, 0xFFD27A);
            put_px(fb, vx + 5, vy - 6, 0xFFD27A);
            put_px(fb, vx - 6, vy + 5, 0xFFD27A);
            put_px(fb, vx + 5, vy + 5, 0xFFD27A);
        }
        for lv in &room.levers {
            let pulled = (self.world.progress.gates_open & (1u8 << lv.flag_id)) != 0;
            let (lx, ly) = (lv.x as i32 + ox, lv.y as i32 + oy);
            if self.sprites.has(SpriteKey::GateLever) {
                fill_ellipse_alpha(fb, lx, ly - 1, 10, 2, 0x05030B, 130);
                if pulled {
                    radial_glow(fb, lx + 7, ly - 18, 16, 0x57E37A, 60);
                }
                self.sprites.blit_frame_bottom_center(
                    SpriteKey::GateLever,
                    fb,
                    lx,
                    ly,
                    if pulled { 1 } else { 0 },
                    false,
                    false,
                );
            } else {
                draw_gate_lever(fb, lx, ly, pulled);
            }
            if !pulled
                && (self.world.player.px - lv.x).abs() < 34.0
                && (self.world.player.py - lv.y).abs() < 40.0
                && self.world.dialogue.is_none()
            {
                draw_text_centered(fb, lv.x as i32 + ox, lv.y as i32 - 36 + oy, "Hit Lever", 0xFFE27A, 1);
            }
        }
        for tab in &room.tablets {
            let near = (self.world.player.px - tab.x).abs() < 30.0
                && (self.world.player.py - tab.y).abs() < 40.0
                && self.world.dialogue.is_none();
            let (tx, ty) = (tab.x as i32 + ox, tab.y as i32 + oy);
            if self.sprites.has(SpriteKey::RuneTablet) {
                fill_ellipse_alpha(fb, tx, ty - 1, 11, 2, 0x06030A, 120);
                if near {
                    radial_glow(fb, tx, ty - 18, 26, 0x9DEFFF, 52);
                }
                self.sprites.blit_bottom_center(SpriteKey::RuneTablet, fb, tx, ty, false, false);
            } else {
                draw_rune_tablet(fb, tx, ty, near, self.world.tick);
            }
            if near {
                let msg = format!("[{}] Read", dev.up());
                draw_text_centered(fb, tab.x as i32 + ox, tab.y as i32 - 44 + oy, &msg, 0x9DEFFF, 1);
            }
        }
        if let Some((ax, ay)) = room.ashton {
            let ashton_frame = (self.world.tick as usize / 11) % self.sprites.frame_count(SpriteKey::Ashton).max(1);
            if !self.sprites.blit_frame_bottom_center(
                SpriteKey::Ashton,
                fb,
                ax as i32 + ox,
                ay as i32 + oy,
                ashton_frame,
                self.world.player.px <= ax,
                false,
            ) {
                draw_ashton(fb, ax as i32 + ox, ay as i32 + oy, self.world.player.px > ax, self.world.tick);
            }
            if (self.world.player.px - ax).abs() < 34.0
                && (self.world.player.py - ay).abs() < 42.0
                && self.world.dialogue.is_none()
            {
                let msg = format!("[{}] Ashton", dev.up());
                draw_text_centered(fb, ax as i32 + ox, ay as i32 - 36 + oy, &msg, 0xFF9EA8, 1);
            }
        }
        if let Some((mx, my)) = room.merchant {
            let (msx, msy) = (mx as i32 + ox, my as i32 + oy);
            // Subtle dark-arcane shadow wisps orbiting Quinn's hooded cloak (obsidian cores with violet/gold glints)
            radial_glow(fb, msx, msy - 18, 22, 0x3A1E6B, 36);
            for w in 0..7u32 {
                let t_w = (self.world.tick + w * 19) % 72;
                let wy = msy - 4 - (t_w as i32 * 36) / 72;
                let phase = self.world.tick as f32 * 0.045 + w as f32 * 1.15;
                let wx = msx + (phase.sin() * (8.0 + (w % 3) as f32 * 2.5)).round() as i32;
                let r = if t_w < 46 { 2 } else { 1 };
                fill_circle_alpha(fb, wx, wy, r + 1, 0x4E2B85, 88);
                fill_circle_alpha(fb, wx, wy, r, 0x080510, 215);
                if w % 3 == 0 && t_w < 36 {
                    put_px(fb, wx, wy, 0xFFE27A);
                }
            }
            let merch_frame = (self.world.tick as usize / 14) % self.sprites.frame_count(SpriteKey::Merchant).max(1);
            let quinn_flip = self.world.player.px < mx;
            if !self.sprites.blit_frame_bottom_center(
                SpriteKey::Merchant,
                fb,
                msx,
                msy,
                merch_frame,
                quinn_flip,
                false,
            ) {
                draw_merchant(fb, msx, msy, self.world.tick);
            }
            if (self.world.player.px - mx).abs() < 30.0
                && (self.world.player.py - my).abs() < 42.0
                && self.world.dialogue.is_none()
            {
                let has_shop_stock = room.pedestals.iter().any(|p| !p.taken && p.price > 0);
                let msg = format!("[{}] {}", dev.up(), if has_shop_stock { "Quinn's Shop" } else { "Quinn" });
                draw_text_centered(fb, mx as i32 + ox, my as i32 - 42 + oy, &msg, 0xFFE27A, 1);
            }
        }
        if let Some((jx, jy)) = room.justin {
            let (jsx, jsy) = (jx as i32 + ox, jy as i32 + oy);
            radial_glow(fb, jsx, jsy - 18, 22, 0x5B2D8E, 34);
            let j_frame = (self.world.tick as usize / 15) % self.sprites.frame_count(SpriteKey::PurpleJustin).max(1);
            let j_flip = self.world.player.px < jx;
            if !self.sprites.blit_frame_bottom_center(
                SpriteKey::PurpleJustin,
                fb,
                jsx,
                jsy,
                j_frame,
                j_flip,
                false,
            ) {
                draw_merchant(fb, jsx, jsy, self.world.tick);
            }
            if (self.world.player.px - jx).abs() < 32.0
                && (self.world.player.py - jy).abs() < 44.0
                && self.world.dialogue.is_none()
            {
                let msg = format!("[{}] Justin", dev.up());
                draw_text_centered(fb, jsx, jsy - 46, &msg, 0xC792FF, 1);
            }
        }

        if room.id == 1
            && (self.world.progress.seen_flags & (1 << 14)) == 0
            && self.world.player.px > 96.0
            && self.world.dialogue.is_none()
            && self.world.fx.biome_card.is_none()
        {
            if dev.is_gamepad() {
                hud::draw_glyph_row_centered(
                    fb,
                    240 + ox,
                    177 + oy,
                    &[
                        hud::GlyphPart::Text("Hold"),
                        hud::GlyphPart::Gap(3),
                        hud::GlyphPart::Btn(hud::FaceBtn::West, 0x7CF3FF),
                        hud::GlyphPart::Gap(3),
                        hud::GlyphPart::Text("Aim  >  Release Launch"),
                    ],
                    0xFFE27A,
                    self.world.tick,
                );
            } else {
                let msg = format!("Hold [{}] / L-Click: Aim  >  Release: Launch", dev.dash());
                draw_text_centered(fb, 240 + ox, 178 + oy, &msg, 0xFFE27A, 1);
            }
        }

        // Animated rising launch chevrons above every Ice Kicker so boost ramps read instantly!
        let k_bob = ((self.world.tick / 6) % 4) as i32;
        let k_col = if (self.world.tick / 10) % 2 == 0 { 0xFFD23F } else { 0x70FFDF };
        for ty in 0..room.h {
            for tx in 0..room.w {
                let tile = room.tiles[ty * room.w + tx];
                if !matches!(tile, crate::rooms::RoomTile::KickerRight | crate::rooms::RoomTile::KickerLeft) {
                    continue;
                }
                let dir = if tile == crate::rooms::RoomTile::KickerRight { 1 } else { -1 };
                let cx = tx as i32 * TILE + 8 + ox;
                let cy = ty as i32 * TILE - 4 - k_bob + oy;
                draw_line(fb, cx - dir * 3, cy + 2, cx + dir * 2, cy - 3, 1, k_col);
                put_px(fb, cx + dir * 2, cy - 2, 0xFFFFFF);
                put_px(fb, cx + dir * 1, cy - 3, 0xFFFFFF);
            }
        }

        for b in &room.bumpers {
            self.draw_bell_entity(fb, b, ox, oy);
        }
        for bar in &room.barriers {
            if !bar.broken {
                let bx = bar.x as i32 + ox;
                let by = bar.y as i32 + oy;
                if self.sprites.has(SpriteKey::RimeBarrier) {
                    let sx = if bar.shake > 0 { ((self.world.tick as i32 * 5) % 5) - 2 } else { 0 };
                    let pulse = (self.world.tick / 16) % 2 == 0;
                    radial_glow(fb, bx + sx, by - bar.h as i32 / 2, bar.h as i32 / 2 + 12, 0x5CEBFF, if pulse { 44 } else { 28 });
                    self.sprites.blit_bottom_center(SpriteKey::RimeBarrier, fb, bx + sx, by, false, bar.shake > 3);
                } else {
                    draw_rime_barrier(fb, bx, by, bar.w as i32, bar.h as i32, bar.shake, self.world.tick);
                }
                let dist_x = (self.world.player.px - bar.x).abs();
                let in_y = self.world.player.py > bar.y - bar.h - 24.0
                    && self.world.player.py < bar.y + 24.0;
                if dist_x < 78.0 && in_y && self.world.dialogue.is_none() {
                    let py_lbl = (bar.y - bar.h * 0.5).round() as i32 + oy - 22;
                    let side_x = if self.world.player.px < bar.x { bx - 44 } else { bx + 44 };
                    if self.world.progress.spikes_unlocked {
                        if dev.is_gamepad() {
                            hud::draw_glyph_row_centered(
                                fb,
                                side_x,
                                py_lbl,
                                &[
                                    hud::GlyphPart::Btn(hud::FaceBtn::North, 0xFFD23F),
                                    hud::GlyphPart::Gap(4),
                                    hud::GlyphPart::Text("Spikes"),
                                ],
                                0x9DEFFF,
                                self.world.tick,
                            );
                        } else {
                            let hint = format!("Hold {}: Break", dev.spikes());
                            draw_text_centered(fb, side_x, py_lbl, &hint, 0xFFD23F, 1);
                        }
                    } else {
                        draw_text_centered(fb, side_x, py_lbl, "Needs Frost Spikes", 0x9DEFFF, 1);
                    }
                }
            }
        }

        for u in &room.urns {
            if !u.broken {
                let (ux, uy) = (u.x as i32 + ox, u.y as i32 + oy);
                if self.sprites.has(SpriteKey::AshUrn) {
                    fill_ellipse_alpha(fb, ux, uy - 1, 8, 2, 0x05030B, 120);
                    self.sprites.blit_bottom_center(SpriteKey::AshUrn, fb, ux, uy, false, false);
                } else {
                    draw_ash_coffer(fb, ux, uy);
                }
            }
        }
        for p in &room.pedestals {
            if !p.taken {
                let (px_i, py_i) = (p.x as i32 + ox, p.y as i32 + oy);
                if self.sprites.has(SpriteKey::Pedestal) {
                    fill_ellipse_alpha(fb, px_i, py_i - 1, 12, 2, 0x06030A, 120);
                    self.sprites.blit_bottom_center(SpriteKey::Pedestal, fb, px_i, py_i, false, false);
                    let bob = ((self.world.tick as f32 * 0.1).sin() * 3.0) as i32;
                    let iy = py_i - 30 + bob;
                    let glow = match p.kind {
                        crate::PedestalKind::Relic(it) => it.color(),
                        crate::PedestalKind::SoulOrb => 0x5CEBFF,
                    };
                    radial_glow(fb, px_i, iy + 5, 22, glow, 78);
                    match p.kind {
                        crate::PedestalKind::Relic(it) => crate::items::draw_item_icon(fb, px_i - 5, iy, it),
                        crate::PedestalKind::SoulOrb => crate::sprites::draw_soul_orb_icon(fb, px_i - 5, iy),
                    }
                    if p.price > 0 {
                        let pcol = if self.world.progress.gold >= p.price { 0xE6C068 } else { 0xFF6B6B };
                        draw_text_centered(fb, px_i, py_i - 44, &format!("{}G", p.price), pcol, 1);
                    }
                } else {
                    draw_pedestal(fb, px_i, py_i, p.kind, p.price, self.world.progress.gold, self.world.tick);
                }
                if (self.world.player.px - p.x).abs() < 28.0
                    && (self.world.player.py - p.y).abs() < 46.0
                    && self.world.dialogue.is_none()
                {
                    let (label, desc, lcol) = match p.kind {
                        PedestalKind::Relic(it) => (it.name(), it.desc(), it.color()),
                        PedestalKind::SoulOrb => ("Frost Armor", "+1 Frost Armor shard", 0x5CEBFF),
                    };
                    draw_text_centered(fb, p.x as i32 + ox, p.y as i32 - 58 + oy, label, lcol, 1);
                    draw_text_centered(fb, p.x as i32 + ox, p.y as i32 - 48 + oy, desc, 0xC8D4E8, 1);
                    let pr = if p.price > 0 {
                        if self.world.progress.gold >= p.price {
                            format!("[{}] Buy", dev.up())
                        } else {
                            "Need Gold".to_string()
                        }
                    } else {
                        format!("[{}] Claim", dev.up())
                    };
                    draw_text_centered(fb, p.x as i32 + ox, p.y as i32 - 70 + oy, &pr, 0xFFF2A6, 1);
                }
            }
        }

        for &(ax, ay, life, col) in &self.world.fx.afterimages {
            fill_rect_alpha(fb, ax as i32 - 9 + ox, ay as i32 - 22 + oy, 18, 20, col, life as u32 * 17);
        }
        for pk in &self.world.pickups {
            let bob = if pk.floating {
                ((self.world.tick as f32 * 0.1 + pk.x * 0.08).sin() * 2.0).round() as i32
            } else {
                0
            };
            let x = pk.x as i32 + ox;
            let y = pk.y as i32 - 5 + oy + bob;
            match pk.kind {
                crate::types::PickupKind::Coin => {
                    radial_glow(fb, x, y, 8, 0xFFD23F, 44);
                    draw_coin_icon(fb, x, y, self.world.tick);
                }
                crate::types::PickupKind::Heart => {
                    radial_glow(fb, x, y, 10, 0xFF5A8A, 60);
                    crate::sprites::draw_heart_potion_icon(fb, x - 5, y - 5);
                }
            }
        }

        for e in &self.world.enemies {
            if !e.alive {
                continue;
            }
            let ex = e.x as i32 + ox;
            let ey = e.y as i32 + oy;
            let hurt = e.hurt_flash > 0;
            let sp_key = match e.kind {
                EnemyKind::AshHusk => SpriteKey::AshHusk,
                EnemyKind::CenserWisp => SpriteKey::CenserWisp,
                EnemyKind::ShieldAcolyte => SpriteKey::ShieldAcolyte,
                EnemyKind::KilnBrute => SpriteKey::KilnBrute,
                EnemyKind::KilnWarden => SpriteKey::KilnWarden,
            };
            // Always draw attack telegraphs even when PNG sprite overrides are loaded!
            match e.kind {
                EnemyKind::ShieldAcolyte if e.telegraph => {
                    let dir = if e.facing_right { 1 } else { -1 };
                    let mx = ex + dir * 11;
                    let my = ey - 14;
                    radial_glow(fb, mx, my, 10 + ((self.world.tick / 2) % 4) as i32, 0xFF9F43, 85);
                    if (self.world.tick / 3) % 2 == 0 {
                        for step in 1..=4i32 {
                            let sx = mx + dir * (step * 12);
                            let col = if step == 1 { 0xFFF2A6 } else { 0xFF9F43 };
                            fill_circle_alpha(fb, sx, my, 1, col, 210);
                        }
                    }
                }
                EnemyKind::KilnBrute if e.telegraph => {
                    let pulse_r = 16 + ((self.world.tick / 3) % 8) as i32;
                    draw_ring(fb, ex, ey - 2, pulse_r, 1, 0xFFD23F, 195);
                    let off = 18 + ((self.world.tick / 3) % 10) as i32;
                    let cy_s = ey - 6;
                    for dir in [-1i32, 1i32] {
                        let ax = ex + dir * off;
                        draw_line(fb, ax - dir * 4, cy_s - 3, ax, cy_s, 1, 0xFF6B2B);
                        draw_line(fb, ax - dir * 4, cy_s + 3, ax, cy_s, 1, 0xFF6B2B);
                    }
                }
                EnemyKind::KilnWarden if e.boss_intent == 1 => {
                    let pulse_r = 22 + ((self.world.tick / 3) % 8) as i32;
                    draw_ring(fb, ex, ey - 2, pulse_r, 1, 0xFFD23F, 190);
                    let cy_arr = ey - 46 - ((self.world.tick / 4) % 6) as i32;
                    draw_line(fb, ex - 6, cy_arr + 4, ex, cy_arr, 1, 0xFFF2A6);
                    draw_line(fb, ex + 6, cy_arr + 4, ex, cy_arr, 1, 0xFFF2A6);
                }
                EnemyKind::CenserWisp if e.telegraph => {
                    radial_glow(fb, ex, ey, 14 + ((self.world.tick / 2) % 4) as i32, 0xFF9F43, 95);
                    if (self.world.tick / 3) % 2 == 0 {
                        for k in 0..4 {
                            let a = std::f32::consts::FRAC_PI_4 + k as f32 * std::f32::consts::FRAC_PI_2;
                            for step in 1..=3i32 {
                                let dist = 10.0 + step as f32 * 9.0;
                                let sx = (ex as f32 + a.cos() * dist) as i32;
                                let sy = (ey as f32 + a.sin() * dist) as i32;
                                fill_circle_alpha(fb, sx, sy, 1, if step == 1 { 0xFFF2A6 } else { 0xFF9F43 }, 215);
                            }
                        }
                    }
                }
                EnemyKind::KilnWarden if e.boss_intent == 2 => {
                    // Forward melee Halberd Dash-Cleave telegraph lane!
                    let dir = if e.facing_right { 1 } else { -1 };
                    let pulse = (self.world.tick / 3) % 2 == 0;
                    let col = if pulse { 0xFFF2A6 } else { 0xFF7B29 };
                    let x0 = if dir > 0 { ex + 6 } else { ex - 68 };
                    fill_rect_alpha(fb, x0, ey - 38, 62, 26, col, if pulse { 54 } else { 28 });
                    draw_line(fb, ex + dir * 8, ey - 25, ex + dir * 68, ey - 25, 1, col);
                }
                EnemyKind::KilnWarden if e.boss_intent == 3 => {
                    let enrage = e.hp <= e.max_hp / 2;
                    let ox_s = ex as f32;
                    let oy_s = (ey - 24) as f32;
                    if (self.world.tick / 3) % 2 == 0 {
                        let n = if enrage { 14usize } else { 10usize };
                        for k in 0..n {
                            let a = k as f32 * (std::f32::consts::TAU / n as f32);
                            for step in 1..=5i32 {
                                let dist = 16.0 + step as f32 * 14.0;
                                let sx = (ox_s + a.cos() * dist) as i32;
                                let sy = (oy_s + a.sin() * dist) as i32;
                                fill_circle_alpha(fb, sx, sy, 1, 0xFFD23F, 205);
                            }
                        }
                    }
                }
                _ => {}
            }
            let t_anim = self.world.tick as f32 + e.x * 0.07;
            let (mut a_dx, mut a_dy, mut a_ang, mut a_sx, mut a_sy) =
                (0i32, 0i32, 0.0f32, 1.0f32, 1.0f32);
            let a_div: usize = match e.kind {
                EnemyKind::AshHusk => {
                    let moving = e.vx.abs() > 0.12;
                    let phase = (t_anim * 0.34).sin();
                    a_dy = if moving { -(phase.abs() * 2.0) as i32 } else { 0 };
                    a_ang = if moving { phase * 0.09 } else { 0.0 };
                    a_sx = 1.0 + phase * 0.05;
                    a_sy = 1.0 - phase * 0.05;
                    8
                }
                EnemyKind::CenserWisp => {
                    a_dy = ((t_anim * 0.11).sin() * 3.5).round() as i32;
                    a_ang = (t_anim * 0.08).cos() * 0.14;
                    10
                }
                EnemyKind::ShieldAcolyte => {
                    let moving = e.vx.abs() > 0.10;
                    let step = (t_anim * 0.24).sin();
                    a_dy = if moving { -(step.abs() * 1.6) as i32 } else { 0 };
                    if e.telegraph {
                        a_dx = if e.facing_right { 2 } else { -2 };
                        a_sx = 1.08;
                        a_sy = 0.93;
                    } else {
                        a_ang = if moving { step * 0.05 } else { 0.0 };
                    }
                    10
                }
                EnemyKind::KilnBrute => {
                    let moving = e.vx.abs() > 0.08;
                    let stomp = (t_anim * 0.18).sin();
                    if e.telegraph {
                        a_dx = if (self.world.tick / 2) % 2 == 0 { -1 } else { 1 };
                        a_sx = 1.10;
                        a_sy = 0.90;
                    } else if moving {
                        a_dy = -(stomp.abs() * 1.8) as i32;
                        a_ang = stomp * 0.06;
                    } else {
                        let b = (t_anim * 0.08).sin();
                        a_sx = 1.0 - b * 0.03;
                        a_sy = 1.0 + b * 0.03;
                    }
                    12
                }
                EnemyKind::KilnWarden => {
                    if e.stagger > 0 {
                        a_ang = (t_anim * 0.45).sin() * 0.10;
                        a_sx = 1.07;
                        a_sy = 0.92;
                    } else if e.vy.abs() > 0.6 {
                        a_sx = 0.92;
                        a_sy = 1.10;
                    } else if e.telegraph {
                        a_dx = if (self.world.tick / 2) % 2 == 0 { -1 } else { 1 };
                        a_sx = 1.08;
                        a_sy = 0.92;
                    }
                    10
                }
            };
            if hurt {
                a_sx *= 1.10;
                a_sy *= 0.88;
            }
            let drew_png = if e.kind == EnemyKind::KilnWarden
                && self.sprites.row_count(SpriteKey::KilnWarden) >= 6
            {
                // Full 6x4 (24-frame) animated master boss sprite sheet!
                // R0: IDLE | R1: WALK | R2: TELEGRAPH | R3: CLEAVE | R4: LEAP | R5: STAGGER
                let (b_row, b_col) = if e.stagger > 0 {
                    if e.stagger > 108 {
                        (5, 0) // Initial bell-hit recoil
                    } else {
                        const STAG_LOOP: [usize; 4] = [1, 2, 3, 2];
                        (5, STAG_LOOP[(self.world.tick as usize / 12) % 4])
                    }
                } else if e.swing_timer > 0 {
                    let col = if e.swing_timer > 15 {
                        0
                    } else if e.swing_timer > 8 {
                        1
                    } else if e.swing_timer > 3 {
                        2
                    } else {
                        3
                    };
                    (3, col)
                } else if e.slam_timer > 0 {
                    // Hold crashing ground-slam impact frame (R4 frame 3) briefly on landing!
                    (4, 3)
                } else if e.y < 222.0 || e.vy < 0.0 {
                    let col = if e.vy < -2.4 {
                        0
                    } else if e.vy <= 1.4 {
                        1
                    } else {
                        2
                    };
                    (4, col)
                } else if e.telegraph {
                    // Monotonic wind-up ramp 0 -> 1 -> 2 -> 3, then flicker 2 <-> 3 at peak charge
                    let enrage = e.hp <= e.max_hp / 2;
                    let period = if enrage { 164 } else { 196 };
                    let cyc = e.timer % period;
                    let start = match e.boss_intent {
                        2 => if enrage { 46 - 34 } else { 56 - 34 },
                        1 => if enrage { 114 - 34 } else { 136 - 34 },
                        _ => if enrage { 148 - 24 } else { 176 - 24 },
                    };
                    let elapsed = cyc.saturating_sub(start) as usize;
                    let col = if elapsed < 6 {
                        0
                    } else if elapsed < 12 {
                        1
                    } else if elapsed < 18 {
                        2
                    } else {
                        2 + ((self.world.tick as usize / 4) % 2)
                    };
                    (2, col)
                } else if e.vx.abs() > 0.15 {
                    (1, (self.world.tick as usize / 9) % 4)
                } else {
                    (0, (self.world.tick as usize / 10) % 4)
                };
                // Keep pixel art crisp (only slight hurt squash, no idle/state distortion!)
                let (bsx, bsy) = if hurt { (1.06, 0.94) } else { (1.0, 1.0) };
                self.sprites.blit_grid_bottom_center_transformed(
                    SpriteKey::KilnWarden,
                    fb,
                    ex + a_dx,
                    ey + a_dy,
                    b_col,
                    b_row,
                    !e.facing_right,
                    hurt,
                    0.0,
                    bsx,
                    bsy,
                )
            } else if e.kind == EnemyKind::ShieldAcolyte
                && self.sprites.row_count(SpriteKey::ShieldAcolyte) >= 2
            {
                // 2x4 Shield Acolyte sheet synced to exact `e.timer % 124` combat cycle!
                let cyc = e.timer % 124;
                let (s_row, s_col) = if (72..118).contains(&cyc) {
                    let col = if cyc < 84 {
                        0 // Brace knees
                    } else if cyc < 96 {
                        1 // Crouch behind shield
                    } else if cyc < 107 {
                        2 // Shield thrust + shot glint at cyc == 98!
                    } else {
                        3 // Recoil back to guard
                    };
                    (1, col)
                } else if e.vx.abs() > 0.08 {
                    (0, (self.world.tick as usize / 9) % 4)
                } else {
                    // Subtle guard shift while standing watch
                    (0, (self.world.tick as usize / 28) % 2)
                };
                let (ssx, ssy) = if hurt { (1.08, 0.92) } else { (1.0, 1.0) };
                self.sprites.blit_grid_bottom_center_transformed(
                    SpriteKey::ShieldAcolyte,
                    fb,
                    ex,
                    ey,
                    s_col,
                    s_row,
                    !e.facing_right,
                    hurt,
                    0.0,
                    ssx,
                    ssy,
                )
            } else if e.kind == EnemyKind::KilnBrute
                && self.sprites.row_count(SpriteKey::KilnBrute) >= 3
            {
                // 3x4 Kiln Brute sheet synced to exact `e.timer % 136` combat cycle!
                // 0..76: WALK | 76..110: OVERHEAT TELEGRAPH | 110..136: GROUND-POUND SLAM
                let cyc = e.timer % 136;
                let (k_row, k_col) = if (76..110).contains(&cyc) {
                    let el = cyc - 76;
                    let col = if el < 8 {
                        0
                    } else if el < 16 {
                        1
                    } else if el < 24 {
                        2
                    } else {
                        3 // Peak white-hot overheat right before slam!
                    };
                    (1, col)
                } else if cyc >= 110 {
                    let el = cyc - 110;
                    let col = if el < 3 {
                        0 // Downward swing
                    } else if el < 11 {
                        1 // Ground-pound spark impact!
                    } else if el < 19 {
                        2 // Heavy crouched follow-through
                    } else {
                        3 // Push back up to standing
                    };
                    (2, col)
                } else {
                    (0, (self.world.tick as usize / 10) % 4)
                };
                let (ksx, ksy) = if hurt { (1.08, 0.92) } else { (1.0, 1.0) };
                self.sprites.blit_grid_bottom_center_transformed(
                    SpriteKey::KilnBrute,
                    fb,
                    ex,
                    ey,
                    k_col,
                    k_row,
                    !e.facing_right,
                    hurt,
                    0.0,
                    ksx,
                    ksy,
                )
            } else {
                // Single-row strips (AshHusk 4f, CenserWisp 4f, etc.): crisp 1:1 pixels unless hurt/hovering
                let mut active_key = sp_key;
                if e.kind == EnemyKind::KilnWarden {
                    if e.stagger > 0 && self.sprites.has(SpriteKey::KilnWardenStagger) {
                        active_key = SpriteKey::KilnWardenStagger;
                    } else if e.swing_timer > 0 && self.sprites.has(SpriteKey::KilnWardenSwing) {
                        active_key = SpriteKey::KilnWardenSwing;
                    } else if (e.vy.abs() > 0.6 || e.y < 222.0) && self.sprites.has(SpriteKey::KilnWardenLeap) {
                        active_key = SpriteKey::KilnWardenLeap;
                    } else if e.telegraph && self.sprites.has(SpriteKey::KilnWardenTelegraph) {
                        active_key = SpriteKey::KilnWardenTelegraph;
                    }
                }
                let is_strip = self.sprites.frame_count(active_key) > 1;
                let sp_frame = (self.world.tick as usize / a_div) % self.sprites.frame_count(active_key).max(1);
                // CenserWisp `e.y` is its center (not bottom!), so offset bottom-center blit by +14px!
                let wisp_cy_off = if e.kind == EnemyKind::CenserWisp { 14 } else { 0 };
                let (ux, uy, uang, usx, usy) = if is_strip {
                    let dy_only = if e.kind == EnemyKind::CenserWisp { a_dy + wisp_cy_off } else { 0 };
                    let (hx, hy) = if hurt { (1.08, 0.92) } else { (1.0, 1.0) };
                    (0, dy_only, 0.0, hx, hy)
                } else {
                    (a_dx, a_dy + wisp_cy_off, a_ang, a_sx, a_sy)
                };
                self.sprites.blit_frame_bottom_center_transformed(
                    active_key,
                    fb,
                    ex + ux,
                    ey + uy,
                    sp_frame,
                    !e.facing_right,
                    hurt,
                    uang,
                    usx,
                    usy,
                )
            };
            if !drew_png {
                match e.kind {
                    EnemyKind::AshHusk => draw_ash_husk(fb, ex, ey, e.facing_right, hurt, self.world.tick),
                    EnemyKind::CenserWisp => draw_censer_wisp(fb, ex, ey, hurt, self.world.tick),
                    EnemyKind::ShieldAcolyte => {
                        draw_shield_acolyte(fb, ex, ey, e.facing_right, hurt, e.telegraph, self.world.tick);
                    }
                    EnemyKind::KilnBrute => {
                        draw_kiln_brute(fb, ex, ey, hurt, e.telegraph, self.world.tick);
                    }
                    EnemyKind::KilnWarden => {
                        draw_kiln_warden(fb, ex, ey, hurt, e.telegraph || e.stagger > 0, self.world.tick);
                    }
                }
            }
            // Blazing molten crescent slash arc fallback if custom swing PNG isn't loaded.
            if e.kind == EnemyKind::KilnWarden && e.swing_timer > 3 && !self.sprites.has(SpriteKey::KilnWardenSwing) {
                let dir = if e.facing_right { 1.0f32 } else { -1.0f32 };
                let prog = (20 - e.swing_timer) as f32 / 17.0;
                let a0 = -0.95 + prog * 0.45;
                let a1 = 0.85 - prog * 0.25;
                let arc_cx = ex as f32 + dir * 16.0;
                let arc_cy = (ey - 24) as f32;
                let alpha = ((e.swing_timer as u32) * 14).min(240);
                for s in 0..14 {
                    let frac = s as f32 / 13.0;
                    let ang = a0 + (a1 - a0) * frac;
                    let r_out = 46.0 - (frac - 0.5).abs() * 14.0;
                    let r_in = r_out - (8.0 * (e.swing_timer as f32 / 18.0));
                    let x_o = (arc_cx + dir * ang.cos() * r_out) as i32;
                    let y_o = (arc_cy + ang.sin() * r_out * 0.72) as i32;
                    let x_i = (arc_cx + dir * ang.cos() * r_in) as i32;
                    let y_i = (arc_cy + ang.sin() * r_in * 0.72) as i32;
                    fill_circle_alpha(fb, x_o, y_o, 2, 0xFFF2A6, alpha);
                    draw_line(fb, x_i, y_i, x_o, y_o, 2, 0xFF7B29);
                }
            }
            // Clear pulsing Bell-interrupt indicator while Belfry Keeper is telegraphing (works on both PNG and fallback!).
            if e.kind == EnemyKind::KilnWarden && e.telegraph && e.stagger == 0 {
                let pulse = (self.world.tick / 5) % 2 == 0;
                let rcol = if pulse { 0xFFF2A6 } else { 0x7CF3FF };
                draw_ring(fb, ex, ey - 26, 26 + ((self.world.tick / 3) % 4) as i32, 1, rcol, 160);
                draw_text_centered(fb, ex, ey - 60, "RING!", rcol, 1);
                for b in &room.bumpers {
                    let br = b.r as i32 + 5 + ((self.world.tick / 3) % 4) as i32;
                    let sway = bell_sway_px(b.sway_timer);
                    draw_ring(fb, b.x as i32 + ox + sway, b.y as i32 + oy, br, 1, rcol, 150);
                }
            }
            if e.kind != EnemyKind::KilnWarden && e.hp < e.max_hp {
                let bw = 16;
                let fw = ((e.hp.max(0) * bw) / e.max_hp.max(1)).min(bw);
                let bar_y = match e.kind {
                    EnemyKind::KilnBrute => ey - 36,
                    EnemyKind::ShieldAcolyte => ey - 33,
                    EnemyKind::CenserWisp => ey - 19,
                    _ => ey - 18,
                };
                fill_rect(fb, ex - 8, bar_y, bw, 3, INK);
                fill_rect(fb, ex - 7, bar_y + 1, (fw - 2).max(1), 1, 0xFF5A5A);
            }
        }

        for pr in &self.world.projectiles {
            let x = pr.x as i32 + ox;
            let y = pr.y as i32 + oy;
            let r = (pr.size / 2).max(2);
            draw_line(fb, x - (pr.vx * 1.9) as i32, y - (pr.vy * 1.9) as i32, x, y, 1, pr.color);
            radial_glow(fb, x, y, r + 6, pr.color, 64);
            fill_circle(fb, x, y, r + 1, INK);
            fill_circle(fb, x, y, r, pr.color);
            put_px(fb, x - 1, y - 1, 0xFFFFFF);
        }

        // Floating Uncle Semtex companion hovering behind The Cube's back shoulder when equipped & ready!
        if self.world.player.gadget == crate::types::GadgetKind::UncleSemtex
            && self.world.player.semtex.is_none()
            && self.world.mode == Mode::Playing
        {
            let back_dx = if self.world.player.facing_right { -14.0 } else { 14.0 };
            let bob = (self.world.tick as f32 * 0.11).sin() * 2.5;
            let cx = (self.world.player.px + back_dx) as i32 + ox;
            let cy = (self.world.player.py - 24.0 + bob) as i32 + oy;
            let aiming = self.world.player.semtex_aiming;
            radial_glow(fb, cx, cy - 2, if aiming { 14 } else { 9 }, 0xFF8A38, if aiming { 105 } else { 42 });
            let f_idx = if aiming && (self.world.tick / 6) % 2 == 0 {
                3
            } else {
                ((self.world.tick / 10) % 3) as usize
            };
            if !self.sprites.blit_frame_bottom_center(
                crate::png_sheet::SpriteKey::UncleSemtex,
                fb,
                cx,
                cy + 8,
                f_idx,
                !self.world.player.facing_right,
                false,
            ) {
                fill_circle(fb, cx, cy, 5, INK);
                fill_circle(fb, cx, cy, 4, 0x3C424E);
                put_px(fb, cx, cy - 5, if aiming { 0xFFD23F } else { 0xFF5A42 });
            }
        }

        // Amber dotted gravity parabola preview while holding Uncle Semtex aim!
        if self.world.player.semtex_aiming && self.world.mode == Mode::Playing {
            let pts = self.simulate_semtex_preview();
            for (i, &(wx, wy, hit)) in pts.iter().enumerate() {
                let px_s = wx as i32 + ox;
                let py_s = wy as i32 + oy;
                if hit {
                    let pulse = 5 + ((self.world.tick / 6) % 2) as i32;
                    draw_ring(fb, px_s, py_s, pulse, 1, 0xFF9B42, 235);
                    fill_circle(fb, px_s, py_s, 2, 0xFFE27A);
                } else {
                    let col = if i % 2 == 0 { 0xFF9B42 } else { 0xFFD27A };
                    fill_circle(fb, px_s, py_s, 1, col);
                }
            }
        }

        // Uncle Semtex (swappable Gadget #1)
        if let Some(st) = self.world.player.semtex {
            let sx = st.x as i32 + ox;
            let sy = st.y as i32 + oy;
            let stuck = matches!(
                st.phase,
                crate::types::SemtexPhase::StuckWall | crate::types::SemtexPhase::StuckEnemy(_)
            );
            let blink_on = if stuck {
                let period = if st.fuse < 18 {
                    4
                } else if st.fuse < 38 {
                    8
                } else {
                    14
                };
                (self.world.tick / period) % 2 == 0
            } else {
                (self.world.tick / 10) % 2 == 0
            };

            // Expanding fuse danger ring during final 24 frames!
            if stuck && st.fuse <= 24 {
                let prog = 1.0 - (st.fuse as f32 / 24.0);
                let rr = (10.0 + prog * 46.0) as i32;
                draw_ring(fb, sx, sy, rr, 1, 0xFF5A42, 180);
            }
            if blink_on {
                radial_glow(fb, sx, sy - 6, 10, 0xFF3E3E, 90);
            }
            let frame_idx = if blink_on { 3 } else { ((self.world.tick / 8) % 3) as usize };
            if !self.sprites.blit_frame_bottom_center(
                crate::png_sheet::SpriteKey::UncleSemtex,
                fb,
                sx,
                sy + 8,
                frame_idx,
                st.vx < -0.1,
                false,
            ) {
                // Crisp procedural sticky-grenade fallback
                fill_circle(fb, sx, sy, 6, INK);
                fill_circle(fb, sx, sy, 5, 0x3C424E);
                fill_rect(fb, sx - 2, sy - 7, 4, 3, 0x5C626E);
                put_px(fb, sx, sy - 7, if blink_on { 0xFF3B30 } else { 0x7A1C1C });
                put_px(fb, sx - 2, sy, 0xE8EEF2);
                put_px(fb, sx + 2, sy, 0xE8EEF2);
            }
        }

        if self.world.player.aiming && self.world.mode == Mode::Playing {
            let show_dim = self.world.player.aim_ticks >= 3;
            if show_dim {
                fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x06081A, 128);
            }
            // Steady pulsing bullet-time aura ring (no auto-fire timer — fire on release or cancel with Esc/Circle/B).
            let pulse = ((self.world.tick as f32 * 0.14).sin() * 2.0).round() as i32;
            if show_dim {
                draw_ring(
                    fb,
                    self.world.player.px as i32 + ox,
                    self.world.player.py as i32 - 12 + oy,
                    19 + pulse,
                    1,
                    0x7CF3FF,
                    195,
                );
            }
            for b in &room.bumpers {
                self.draw_bell_entity(fb, b, ox, oy);
            }
            let (pts, bounce_pt) = self.simulate_aim_preview();
            for (i, &(px, py, post)) in pts.iter().enumerate() {
                let col = if post { 0xFFD23F } else { 0x9DEFFF };
                let r = if i % 2 == 0 { 2 } else { 1 };
                fill_circle_alpha(fb, px as i32 + ox, py as i32 + oy, r, col, if post { 245 } else { 220 });
            }
            // Gold lock-on halo around any Tarnished Bell hit along the simulated arc (including bank shots!)
            for b in &room.bumpers {
                if pts
                    .iter()
                    .any(|&(px, py, _)| (px - b.x).abs() < 0.5 && (py - b.y).abs() < 0.5)
                {
                    let sway = bell_sway_px(b.sway_timer);
                    draw_ring(
                        fb,
                        b.x as i32 + ox + sway,
                        b.y as i32 + oy,
                        b.r as i32 + 4 + pulse.max(0),
                        1,
                        0xFFD23F,
                        235,
                    );
                }
            }
            if let Some((bx, by)) = bounce_pt {
                let marker_c = if self.world.player.spikes_out { 0xB8F8FF } else { 0xFFD23F };
                draw_ring(fb, bx as i32 + ox, by as i32 + oy, 7, 1, marker_c, 240);
                if self.world.player.spikes_out {
                    draw_line(fb, bx as i32 - 3 + ox, by as i32 - 3 + oy, bx as i32 + 3 + ox, by as i32 + 3 + oy, 1, 0xFFFFFF);
                    draw_line(fb, bx as i32 + 3 + ox, by as i32 - 3 + oy, bx as i32 - 3 + ox, by as i32 + 3 + oy, 1, 0xFFFFFF);
                }
            }
        }

        if self.world.mode != Mode::Dead {
            // Velocity-aligned momentum trail (matches exact slope angle & jump arc!)
            let spd = self.world.player.vx.hypot(self.world.player.vy);
            if spd > 3.8 && !self.world.player.aiming {
                let (ux, uy) = if self.world.player.on_ground && self.world.player.visual_angle.abs() > 0.05 {
                    let sign = self.world.player.vx.signum();
                    (-self.world.player.visual_angle.cos() * sign, -self.world.player.visual_angle.sin() * sign)
                } else {
                    (-self.world.player.vx / spd, -self.world.player.vy / spd)
                };
                let px_n = -uy;
                let py_n = ux;
                let cx = self.world.player.px + ox as f32;
                let cy = self.world.player.py - 12.0 + oy as f32;
                let trail_len = (spd * 1.4).min(11.0);
                let step = self.world.player.bell_pitch_step;
                let (core_col, edge_col) = if step >= 4 {
                    (0xFFF8D6, 0xFFB042)
                } else if step >= 2 {
                    (0xFFF2A6, 0xFFD23F)
                } else {
                    (0xE8FCFF, 0x9DEFFF)
                };
                for (i, off) in [-6.0f32, 0.0, 6.0].iter().enumerate() {
                    let phase = ((self.world.tick as i32 * 2 + i as i32 * 5) % 9) as f32;
                    let sx = cx + px_n * *off + ux * (11.0 + phase);
                    let sy = cy + py_n * *off + uy * (11.0 + phase);
                    let ex = sx + ux * trail_len;
                    let ey = sy + uy * trail_len;
                    draw_line(
                        fb,
                        sx.round() as i32,
                        sy.round() as i32,
                        ex.round() as i32,
                        ey.round() as i32,
                        1,
                        if i == 1 { core_col } else { edge_col },
                    );
                }
            }
            let hurt_blink = self.world.player.hurt_timer > 0 && (self.world.tick & 2) == 0;
            if self.sprites.has(SpriteKey::Cube) && self.world.player.on_ground {
                fill_ellipse_alpha(
                    fb,
                    self.world.player.px as i32 + ox,
                    self.world.player.py as i32 + oy - 1,
                    11,
                    2,
                    0x06040D,
                    150,
                );
            }
            let sq = self.world.player.squash.clamp(-0.45, 0.45);
            let scale_x = 1.0 - sq * 0.48;
            let scale_y = 1.0 + sq * 0.52;
            let cube_sx = self.world.player.px as i32 + ox;
            let cube_sy = self.world.player.py as i32 + oy;
            let has_carves = !self.world.player.melt_carves.is_empty();
            let mut bg_snap = [0u32; 34 * 34];
            let snap_x0 = cube_sx - 17;
            let snap_y0 = cube_sy - 29;
            if has_carves {
                for dy in 0..34i32 {
                    let sy = snap_y0 + dy;
                    if sy < 0 || sy >= SCREEN_H as i32 {
                        continue;
                    }
                    let row = sy as usize * SCREEN_W;
                    for dx in 0..34i32 {
                        let sx = snap_x0 + dx;
                        if sx >= 0 && sx < SCREEN_W as i32 {
                            bg_snap[(dy * 34 + dx) as usize] = fb[row + sx as usize];
                        }
                    }
                }
            }
            if self.sprites.has(SpriteKey::Cube) {
                // Draw animated Frost Spikes behind The Cube's custom PNG sprite (rotates 1:1 with visual_angle!)
                crate::sprites::draw_cube_spikes_overlay(
                    fb,
                    cube_sx,
                    cube_sy,
                    self.world.player.spike_anim,
                    self.world.player.slide_timer > 0 || self.world.player.aiming,
                    self.world.player.spike_face,
                    self.world.player.visual_angle,
                );
            }
            let cube_col = (self.world.tick as usize / 28) % self.sprites.frame_count(SpriteKey::Cube).max(1);
            let cube_row = if self.world.player.hp <= 2 && self.sprites.row_count(SpriteKey::Cube) >= 2 {
                1
            } else {
                0
            };
            // Diegetic skate-speed telegraph: bright cyan/white speed streaks & frost wake
            // whenever `skating` or `Dash` is active — makes launch-ready momentum unmistakable!
            if self.world.player.skating || self.world.player.slide_timer > 0 {
                let dir = if self.world.player.vx >= 0.0 { -1 } else { 1 };
                let phase = (self.world.tick % 6) as i32;
                let glow_r = if self.world.player.slide_timer > 0 { 16 } else { 12 };
                radial_glow(fb, cube_sx, cube_sy - 4, glow_r, 0x7CF3FF, 44);
                for (row_off, base_len, col) in [(2, 12, 0xE6FCFF), (6, 9, 0x7CF3FF), (11, 7, 0x9DEFFF)] {
                    let sx0 = cube_sx + dir * (9 + (phase / 2));
                    let sx1 = sx0 + dir * base_len;
                    let (a, b) = (sx0.min(sx1), sx0.max(sx1));
                    let sy = cube_sy - row_off;
                    fill_rect(fb, a, sy, (b - a).max(1), 1, col);
                }
            }
            // Unmistakable Wall-Slide tell: bright cyan/white frost scrape bar + rising ice pips
            // along the wall-contact edge whenever Wall-Kick is armed!
            if !self.world.player.on_ground
                && self.world.player.clinging_wall == 0
                && self.world.player.wall_coyote > 0
                && self.world.player.last_wall != 0
            {
                let wx = cube_sx + self.world.player.last_wall as i32 * 10;
                radial_glow(fb, wx, cube_sy - 11, 11, 0x9DEFFF, 72);
                fill_rect(fb, wx - 1, cube_sy - 20, 2, 18, 0x7CF3FF);
                let pip_off = ((self.world.tick / 2) % 6) as i32;
                fill_rect(fb, wx - 1, cube_sy - 6 - pip_off * 2, 2, 3, 0xFFFFFF);
                fill_rect(fb, wx - 1, cube_sy - 14 - (pip_off % 3) * 2, 2, 2, 0xE6FCFF);
            }
            if !self.sprites.blit_grid_bottom_center_transformed(
                SpriteKey::Cube,
                fb,
                cube_sx,
                cube_sy,
                cube_col,
                cube_row,
                !self.world.player.facing_right,
                hurt_blink,
                self.world.player.visual_angle,
                scale_x,
                scale_y,
            ) {
                crate::sprites::draw_the_cube_rotated(
                    fb,
                    cube_sx,
                    cube_sy,
                    self.world.player.facing_right,
                    self.world.player.on_ground,
                    self.world.player.skating,
                    self.world.player.slide_timer > 0 || self.world.player.aiming,
                    self.world.player.aiming,
                    self.world.player.spikes_out,
                    self.world.player.spike_face,
                    hurt_blink,
                    self.world.player.squash,
                    if self.world.player.aiming { 8 } else { self.world.player.shade_glint },
                    self.world.player.visual_angle,
                    self.world.tick,
                );
            }
            // Real-time melt-and-refreeze bullet-graze notches carved straight through The Cube's outer ice!
            if has_carves {
                let (sin_a, cos_a) = self.world.player.visual_angle.sin_cos();
                for mc in &self.world.player.melt_carves {
                    // Rotate notch from body-local space back to screen space (`+visual_angle`)
                    let rx = mc.lx * cos_a - mc.ly * sin_a;
                    let ry = mc.lx * sin_a + mc.ly * cos_a;
                    let cx_l = cube_sx as f32 + rx;
                    let cy_l = (cube_sy - 12) as f32 + ry;
                    let r = mc.r;
                    let r_outer = r + 0.85;
                    let hot = mc.max_life.saturating_sub(mc.life) < 6;
                    let rim_col = if hot {
                        0xFFFFFF
                    } else if (self.world.tick + mc.life as u32) % 4 == 0 {
                        0xE8FCFF
                    } else {
                        0x9DEFFF
                    };
                    for dy in 0..34i32 {
                        let sy = snap_y0 + dy;
                        if sy < 0 || sy >= SCREEN_H as i32 {
                            continue;
                        }
                        let row = sy as usize * SCREEN_W;
                        for dx in 0..34i32 {
                            let sx = snap_x0 + dx;
                            if sx < 0 || sx >= SCREEN_W as i32 {
                                continue;
                            }
                            let lx_from_ctr = (sx - cube_sx) as f32;
                            let ly_from_ctr = (sy - (cube_sy - 12)) as f32;
                            // Rotate back into Cube body-local space so sunglasses stay intact at every angle!
                            let bl_x = lx_from_ctr * cos_a + ly_from_ctr * sin_a;
                            let bl_y = -lx_from_ctr * sin_a + ly_from_ctr * cos_a;
                            if (-5.0..=3.0).contains(&bl_y) && bl_x.abs() <= 9.5 {
                                continue;
                            }
                            let cur_px = fb[row + sx as usize];
                            let bg_px = bg_snap[(dy * 34 + dx) as usize];
                            if cur_px == bg_px {
                                continue;
                            }
                            let dr = ((cur_px >> 16) & 0xFF) as i32 - ((bg_px >> 16) & 0xFF) as i32;
                            let dg = ((cur_px >> 8) & 0xFF) as i32 - ((bg_px >> 8) & 0xFF) as i32;
                            let db = (cur_px & 0xFF) as i32 - (bg_px & 0xFF) as i32;
                            let is_solid_ice = dr.abs() + dg.abs() + db.abs() > 42;
                            let d = (sx as f32 - cx_l).hypot(sy as f32 - cy_l);
                            if d <= r && is_solid_ice {
                                fb[row + sx as usize] = bg_px;
                            } else if d <= r_outer && is_solid_ice {
                                fb[row + sx as usize] = rim_col;
                            }
                        }
                    }
                }
            }
            // Subtle warm firelight rim on The Cube's edge facing any nearby ember (<42px) or torch (<48px)!
            let mut heat_dir: Option<(f32, f32)> = None;
            let p_cx = self.world.player.px;
            let p_cy = self.world.player.py - 12.0;
            for pr in &self.world.projectiles {
                if !pr.friendly && (pr.x - p_cx).hypot(pr.y - p_cy) < 42.0 {
                    heat_dir = Some((pr.x - p_cx, pr.y - p_cy));
                    break;
                }
            }
            if heat_dir.is_none() {
                for &(tx, ty) in &room.torches {
                    let (dx, dy) = (tx as f32 - p_cx, ty as f32 - p_cy);
                    if dx.hypot(dy) < 48.0 {
                        heat_dir = Some((dx, dy));
                        break;
                    }
                }
            }
            if let Some((hdx, hdy)) = heat_dir {
                if !hurt_blink {
                    if hdy.abs() > hdx.abs() * 1.15 {
                        let rim_y = if hdy < 0.0 { cube_sy - 23 } else { cube_sy - 1 };
                        fill_rect_alpha(fb, cube_sx - 8, rim_y, 16, 1, 0xFF9F43, 165);
                    } else {
                        let rim_x = if hdx >= 0.0 { cube_sx + 9 } else { cube_sx - 10 };
                        fill_rect_alpha(fb, rim_x, cube_sy - 20, 1, 17, 0xFF9F43, 155);
                    }
                }
            }
            // Crisp 4-point white star sparkle off The Cube's sunglasses on proud cash-outs (`shade_glint >= 14`).
            if self.world.player.shade_glint >= 14 && !hurt_blink {
                let gx = cube_sx + if self.world.player.facing_right { 6 } else { -6 };
                let gy = cube_sy - 15;
                put_px(fb, gx, gy, 0xFFFFFF);
                put_px(fb, gx - 1, gy, 0xE8FCFF);
                put_px(fb, gx + 1, gy, 0xE8FCFF);
                put_px(fb, gx, gy - 1, 0xE8FCFF);
                put_px(fb, gx, gy + 1, 0xE8FCFF);
            }
            // Diegetic recharging frost bar under The Cube while Dash is on cooldown (`slide_cd > 0`).
            if self.world.mode == Mode::Playing && self.world.player.slide_cd > 0 {
                let cd = self.world.player.slide_cd.min(24) as i32;
                let bw = 20;
                let filled = ((24 - cd) * bw) / 24;
                let bx = self.world.player.px as i32 + ox - bw / 2;
                let by = self.world.player.py as i32 + oy + 3;
                fill_rect(fb, bx - 1, by - 1, bw + 2, 4, 0x090612);
                let col = if filled >= bw - 2 { 0xE6FCFF } else { 0x5CEBFF };
                if filled > 0 {
                    fill_rect(fb, bx, by, filled, 2, col);
                }
            }
        }

        for pt in &self.world.fx.particles {
            let x = pt.x as i32 + ox;
            let y = pt.y as i32 + oy;
            if pt.size >= 3 {
                fill_circle_alpha(fb, x, y, pt.size / 2, pt.color, 220);
            } else {
                fill_rect(fb, x, y, pt.size, pt.size, pt.color);
            }
        }
        for &(swx, swy, life, col) in &self.world.fx.shockwaves {
            let r = (24 - life as i32).max(4) + 2;
            draw_ring(fb, swx as i32 + ox, swy as i32 + oy, r, 2, col, (life as u32 * 18).min(210));
        }
        // Fading crisp two-tone frost skid tracks (read cleanly on BOTH white snow & dark stone!)
        for fm in &self.world.fx.frost_marks {
            let alpha = ((fm.life as u32 * 225) / fm.max_life.max(1) as u32).min(225);
            let fx = fm.x.round() as i32 + ox;
            let fy = fm.y.round() as i32 + oy - 1;
            fill_rect_alpha(fb, fx, fy, fm.w, 1, 0xE8FCFF, alpha);
            fill_rect_alpha(fb, fx, fy + 1, fm.w, 1, 0x3EA6CC, (alpha * 4) / 5);
        }
        for d in &self.world.fx.dmg_pops {
            draw_text_centered(fb, d.x as i32 + ox, d.y as i32 + oy, &d.text, d.color, 1);
        }

        draw_foreground_silhouettes(fb, b_info, room.kind, self.world.cam_x, self.world.tick);
        let vig_col = if self.world.player.hp == 1 && self.world.mode == Mode::Playing {
            let p = ((self.world.tick as f32 * 0.11).sin() * 0.5 + 0.5) * 42.0;
            let r = (0x05 + p.round() as u32).min(0xFF);
            (r << 16) | 0x030B
        } else {
            0x05030B
        };
        apply_vignette_lut(fb, &self.vignette_lut, vig_col);
        #[cfg(debug_assertions)]
        if self.debug_overlay {
            let p = &self.world.player;
            let px = p.px as i32 + ox;
            let py = p.py as i32 + oy;
            stroke_rect(fb, px - 10, py - 24, 20, 24, 0x4DFF88);
            draw_line(
                fb,
                px,
                py - 12,
                px + (p.vx * 8.0) as i32,
                py - 12 + (p.vy * 8.0) as i32,
                1,
                0xFFE26A,
            );
            for e in &self.world.enemies {
                let ex = e.x as i32 + ox;
                let ey = e.y as i32 + oy;
                stroke_rect(fb, ex - 10, ey - 20, 20, 20, 0xFF4D6A);
            }
            for bar in &self.world.rooms[self.world.cur_room].barriers {
                if !bar.broken {
                    let bx = (bar.x - bar.w * 0.5) as i32 + ox;
                    let by = (bar.y - bar.h) as i32 + oy;
                    stroke_rect(fb, bx, by, bar.w as i32, bar.h as i32, 0x7CF3FF);
                }
            }
            let r = &self.world.rooms[self.world.cur_room];
            let hud = format!(
                "R{} {} ({:.0},{:.0}) V({:.1},{:.1}) {}",
                self.world.cur_room,
                r.key,
                p.px,
                p.py,
                p.vx,
                p.vy,
                if self.world.progress.spikes_unlocked { "SPK" } else { "---" }
            );
            fill_rect_alpha(fb, 4, 254, (hud.len() as i32 * 6) + 8, 12, 0x07040C, 210);
            draw_text_shadow(fb, 8, 256, &hud, 0x7CF3FF, 1);
        }
    }

    pub fn render(&mut self) {
        if self.world.mode == Mode::Intro {
            let mut i_fb = std::mem::take(&mut self.fb);
            if i_fb.len() != SCREEN_W * SCREEN_H {
                i_fb.resize(SCREEN_W * SCREEN_H, 0);
            }
            self.render_intro(&mut i_fb);
            if self.world.fx.fade_alpha > 0 {
                fill_rect_alpha(&mut i_fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x05030A, self.world.fx.fade_alpha as u32);
            }
            if self.scanlines_enabled() {
                Self::apply_scanlines(&mut i_fb);
            }
            self.fb = i_fb;
            return;
        }
        if matches!(self.world.mode, Mode::Title | Mode::ConfirmOverwrite) {
            let mut t_fb = std::mem::take(&mut self.fb);
            if t_fb.len() != SCREEN_W * SCREEN_H {
                t_fb.resize(SCREEN_W * SCREEN_H, 0);
            }
            self.render_title_screen(&mut t_fb);
            if self.world.fx.fade_alpha > 0 {
                fill_rect_alpha(&mut t_fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x05030A, self.world.fx.fade_alpha as u32);
            }
            if self.scanlines_enabled() {
                Self::apply_scanlines(&mut t_fb);
            }
            self.draw_mouse_cursor(&mut t_fb);
            self.fb = t_fb;
            return;
        }

        let mut cur_buf = std::mem::take(&mut self.cur_room_fb);
        if cur_buf.len() != SCREEN_W * SCREEN_H {
            cur_buf.resize(SCREEN_W * SCREEN_H, 0);
        }
        self.render_room_to(&mut cur_buf);

        if let Some(ref tr) = self.transition {
            let p = (tr.frame as f32) / (TRANS_FRAMES as f32);
            let ease = 1.0 - (1.0 - p) * (1.0 - p);
            let off_x = (tr.dx as f32 * SCREEN_W as f32 * ease) as i32;
            let off_y = (tr.dy as f32 * SCREEN_H as f32 * ease) as i32;
            for y in 0..SCREEN_H as i32 {
                for x in 0..SCREEN_W as i32 {
                    let dst = (y as usize) * SCREEN_W + (x as usize);
                    let px_old = x + off_x;
                    let py_old = y + off_y;
                    if (0..SCREEN_W as i32).contains(&px_old) && (0..SCREEN_H as i32).contains(&py_old) {
                        self.fb[dst] = self.prev_room_fb[(py_old as usize) * SCREEN_W + (px_old as usize)];
                    } else {
                        let px_new = (x + off_x - tr.dx * SCREEN_W as i32).clamp(0, SCREEN_W as i32 - 1);
                        let py_new = (y + off_y - tr.dy * SCREEN_H as i32).clamp(0, SCREEN_H as i32 - 1);
                        self.fb[dst] = cur_buf[(py_new as usize) * SCREEN_W + (px_new as usize)];
                    }
                }
            }
        } else {
            self.fb.copy_from_slice(&cur_buf);
        }
        self.cur_room_fb = cur_buf;

        if matches!(self.world.mode, Mode::Paused | Mode::PauseMenu | Mode::StatsView) {
            let mut copy = std::mem::take(&mut self.fb);
            match self.world.mode {
                Mode::Paused => self.render_pause_map(&mut copy),
                Mode::PauseMenu => self.render_pause_menu(&mut copy),
                Mode::StatsView => self.render_stats_view(&mut copy),
                _ => {}
            }
            if self.scanlines_enabled() {
                Self::apply_scanlines(&mut copy);
            }
            self.draw_mouse_cursor(&mut copy);
            self.fb = copy;
            return;
        }

        let mut fb_tmp = std::mem::take(&mut self.fb);
        self.render_gameplay_hud(&mut fb_tmp);
        let fb = &mut fb_tmp;
        if self.world.fx.fade_alpha > 0 {
            fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x05030A, self.world.fx.fade_alpha as u32);
        }
        if self.scanlines_enabled() {
            Self::apply_scanlines(fb);
        }
        Self::draw_mouse_cursor_raw(
            fb,
            self.world.input.input_device,
            self.world.input.mouse_visible,
            self.world.input.mouse_x,
            self.world.input.mouse_y,
            self.world.mode == Mode::Playing,
        );
        self.fb = fb_tmp;
    }

    fn apply_scanlines(fb: &mut [u32]) {
        for y in (1..SCREEN_H).step_by(2) {
            let row = y * SCREEN_W;
            for x in 0..SCREEN_W {
                let c = fb[row + x];
                let r = (((c >> 16) & 0xFF) * 13) >> 4;
                let g = (((c >> 8) & 0xFF) * 13) >> 4;
                let b = ((c & 0xFF) * 13) >> 4;
                fb[row + x] = (r << 16) | (g << 8) | b;
            }
        }
    }

}
