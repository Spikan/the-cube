//! Gameplay HUD (HP/armor/gold, LDtk corner radar, boss bar, banners, dialogue box,
//! Dead/Won overlays, and pixel-art mouse cursor).

use crate::font::{
    draw_gothic_header, draw_text_centered, draw_text_shadow, fill_rect, fill_rect_alpha, put_px,
    text_width, SCREEN_H, SCREEN_W,
};
use crate::game::CubeGame;
use crate::gfx::{fill_circle, radial_glow};
use crate::rooms::{floor_biome, EnemyKind, RoomKind, TILE};
use crate::sprites::{draw_ashton_portrait, draw_cube_portrait};
use crate::types::{InputDevice, Mode, Speaker};
use crate::world::DoorSide;

const INK: u32 = 0x120A18;

/// Cardinal side of a standard 4-button gamepad face diamond (rendered blank with the target flashing).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum FaceBtn {
    North, // Frost Spikes (top)
    South, // Jump / Confirm (bottom)
    West,  // Dash / Tackle / Aimed Launch (left)
    East,  // Back / Cancel (right)
}

/// Draw a 4-button blank diamond at center `(cx, cy)` flashing `active`.
/// - Compact (`large = false`): 14x14px (`spacing = 5, r = 2`), ideal for inline HUD/world prompts.
/// - Large (`large = true`): 22x22px (`spacing = 8, r = 3`), ideal for Controls & Tutorial cards.
pub(super) fn draw_face_glyph(
    fb: &mut [u32],
    cx: i32,
    cy: i32,
    active: FaceBtn,
    accent: u32,
    tick: u32,
    large: bool,
) {
    let spacing = if large { 8 } else { 5 };
    let r = if large { 3 } else { 2 };
    let flash = (tick / 8) % 2 == 0;
    let dim_accent = (((accent >> 16) & 0xFF) * 3 / 5) << 16
        | (((accent >> 8) & 0xFF) * 3 / 5) << 8
        | ((accent & 0xFF) * 3 / 5);
    let buttons = [
        (FaceBtn::North, cx, cy - spacing),
        (FaceBtn::West, cx - spacing, cy),
        (FaceBtn::East, cx + spacing, cy),
        (FaceBtn::South, cx, cy + spacing),
    ];
    for (btn_side, bx, by) in buttons {
        fill_circle(fb, bx, by, r + 1, INK);
        if btn_side == active {
            if flash {
                radial_glow(fb, bx, by, r + 5, accent, 92);
                fill_circle(fb, bx, by, r, accent);
                fill_circle(fb, bx, by, (r - 1).max(1), 0xFFFFFF);
            } else {
                radial_glow(fb, bx, by, r + 3, accent, 38);
                fill_circle(fb, bx, by, r, dim_accent);
                put_px(fb, bx - 1, by - 1, accent);
            }
        } else {
            fill_circle(fb, bx, by, r, 0x262038);
            put_px(fb, bx, by - r, 0x5A5275);
        }
    }
}

/// Center-aligned row of inline label chunks interleaved with compact flashing 4-button glyphs.
pub(super) fn draw_glyph_row_centered(
    fb: &mut [u32],
    cx: i32,
    cy: i32,
    parts: &[GlyphPart<'_>],
    color: u32,
    tick: u32,
) {
    let mut total_w = 0i32;
    for p in parts {
        total_w += match *p {
            GlyphPart::Text(s) => text_width(s, 1),
            GlyphPart::Btn(_, _) => 15,
            GlyphPart::Gap(w) => w,
        };
    }
    let mut x = cx - total_w / 2;
    for p in parts {
        match *p {
            GlyphPart::Text(s) => {
                draw_text_shadow(fb, x, cy, s, color, 1);
                x += text_width(s, 1);
            }
            GlyphPart::Btn(side, accent) => {
                draw_face_glyph(fb, x + 7, cy + 4, side, accent, tick, false);
                x += 15;
            }
            GlyphPart::Gap(w) => x += w,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum GlyphPart<'a> {
    Text(&'a str),
    Btn(FaceBtn, u32),
    Gap(i32),
}

fn draw_wrapped_typewriter(
    fb: &mut [u32],
    x: i32,
    y: i32,
    full_text: &str,
    shown_chars: usize,
    max_px_w: i32,
    col: u32,
) {
    let mut lines: Vec<String> = Vec::with_capacity(3);
    let mut cur = String::new();
    for word in full_text.split_whitespace() {
        if cur.is_empty() {
            cur.push_str(word);
        } else {
            let probe = format!("{cur} {word}");
            if text_width(&probe, 1) <= max_px_w {
                cur = probe;
            } else {
                lines.push(cur);
                cur = word.to_string();
            }
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }

    let mut rem = shown_chars;
    for (li, line) in lines.iter().take(2).enumerate() {
        if rem == 0 {
            break;
        }
        let n = line.chars().count();
        let take = rem.min(n);
        let slice: String = line.chars().take(take).collect();
        draw_text_shadow(fb, x, y + li as i32 * 11, &slice, col, 1);
        rem = rem.saturating_sub(n + 1);
    }
}

impl CubeGame {
    fn draw_boss_bar_bottom(fb: &mut [u32], name: &str, hp: i32, max_hp: i32, trail_hp: f32, tick: u32) {
        let bw = 260;
        let x0 = (SCREEN_W as i32 - bw) / 2;
        let y0 = SCREEN_H as i32 - 14;
        let enrage = hp <= max_hp / 2;
        let fill_w = ((hp.max(0) * bw) / max_hp.max(1)).min(bw);
        let trail_w = (((trail_hp.max(hp as f32) * bw as f32) / max_hp.max(1) as f32).round() as i32).min(bw);
        let frame_hi = if enrage && (tick / 8) % 2 == 0 { 0xFFD23F } else { 0xFFE26A };
        draw_gothic_header(fb, 240, y0 - 12, name, if enrage { 0xFFD23F } else { 0xFFF2C2 }, 1, 2);
        crate::gfx::draw_bevel_panel(fb, x0 - 4, y0 - 3, bw + 8, 12, 0x100816, 0x05030B, frame_hi, 0x7A4F22);
        fill_rect(fb, x0 - 1, y0, bw + 2, 6, 0x07040C);
        if trail_w > fill_w {
            fill_rect(fb, x0 + fill_w, y0, trail_w - fill_w, 6, 0xFFF2C2);
        }
        if fill_w > 0 {
            fill_rect(fb, x0, y0, fill_w, 6, if enrage { 0xFF3E4D } else { 0xC93845 });
            fill_rect(fb, x0, y0, fill_w, 2, if enrage { 0xFFD23F } else { 0xFFF2C2 });
            fill_rect(fb, x0, y0 + 5, fill_w, 1, 0x6E1B28);
        }
        fill_circle(fb, x0 - 5, y0 + 3, 3, frame_hi);
        fill_circle(fb, x0 + bw + 5, y0 + 3, 3, frame_hi);
    }


    pub(super) fn render_gameplay_hud(&self, fb: &mut [u32]) {
        let live_pct = self.live_completion_pct();
        let mut hx = 14;
        for i in 0..self.world.progress.stats.max_hp.min(10) {
            let filled = i < self.world.player.hp;
            // Faceted ice-crystal HP shard (sharp diamond with dark ink rim & bright specular glint)
            for row in -5i32..=5 {
                let hw = (5 - row.abs()).max(0);
                fill_rect(fb, hx - hw, 12 + row, hw * 2 + 1, 1, INK);
            }
            for row in -4i32..=4 {
                let hw = (4 - row.abs()).max(0);
                let base_c = if filled {
                    if row < 0 { 0x62D2FF } else { 0x2B82C9 }
                } else {
                    0x171826
                };
                fill_rect(fb, hx - hw, 12 + row, hw * 2 + 1, 1, base_c);
                if filled && row >= -3 && row <= -1 && hw >= 1 {
                    fill_rect(fb, hx - hw + 1, 12 + row, (hw).max(1), 1, 0xB8F4FF);
                }
            }
            if filled {
                put_px(fb, hx - 1, 10, 0xFFFFFF);
                put_px(fb, hx, 10, 0xE6FCFF);
            } else {
                put_px(fb, hx, 12, 0x2C2F47);
            }
            hx += 12;
        }
        for _ in 0..self.world.player.soul_hp.min(6) {
            // Gilded diamond Soul Armor shard
            for row in -5i32..=5 {
                let hw = (5 - row.abs()).max(0);
                fill_rect(fb, hx - hw, 12 + row, hw * 2 + 1, 1, INK);
            }
            for row in -4i32..=4 {
                let hw = (4 - row.abs()).max(0);
                fill_rect(fb, hx - hw, 12 + row, hw * 2 + 1, 1, if row < 0 { 0xFFE678 } else { 0xD99626 });
            }
            put_px(fb, hx - 1, 10, 0xFFFFFF);
            hx += 12;
        }

        // Live Abbey Gold ("Yellow Circles") counter right below HP pips!
        let mut hud_y = 22i32;
        fill_circle(fb, 13, hud_y + 3, 3, INK);
        fill_circle(fb, 13, hud_y + 3, 2, 0xFFD23F);
        put_px(fb, 12, hud_y + 2, 0xFFF7B8);
        let gold_lbl = format!("{}", self.world.progress.gold);
        draw_text_shadow(fb, 19, hud_y, &gold_lbl, 0xFFE27A, 1);

        if self.show_timer_enabled() {
            let secs = self.world.run_ticks / 60;
            let tx = 19 + text_width(&gold_lbl, 1) + 10;
            draw_text_shadow(
                fb,
                tx,
                hud_y,
                &format!("{:02}:{:02}", secs / 60, secs % 60),
                0x9CA6BD,
                1,
            );
        }
        hud_y += 10;
        if self.world.player.gadget == crate::types::GadgetKind::UncleSemtex {
            let ready = self.world.player.semtex.is_none() && self.world.player.gadget_cd == 0;
            let dot_col = if ready { 0xFF8A44 } else { 0x5C3A32 };
            fill_circle(fb, 13, hud_y + 3, 3, INK);
            fill_circle(fb, 13, hud_y + 3, 2, dot_col);
            if ready {
                put_px(fb, 13, hud_y + 1, 0xFF3B30);
            }
            let bind_lbl = if self.world.input.input_device.is_gamepad() {
                "RB:Bomb"
            } else {
                "F:Bomb"
            };
            draw_text_shadow(fb, 19, hud_y, bind_lbl, if ready { 0xFFD0A6 } else { 0x7A6674 }, 1);
            hud_y += 10;
        }
        if self.show_fps_enabled() {
            draw_text_shadow(
                fb,
                10,
                hud_y,
                &format!("{} FPS", self.fps_display),
                0x8CFFB0,
                1,
            );
        }

        let dev = self.world.input.input_device;
        if self.world.player.skating {
            draw_text_shadow(fb, 10, 44, "Slide", 0x9DEFFF, 1);
        } else if self.world.progress.spikes_unlocked {
            let scol = if self.world.player.spikes_out { 0xFFFFFF } else { 0x6E859E };
            if dev.is_gamepad() && !self.world.player.spikes_out {
                draw_face_glyph(fb, 16, 48, FaceBtn::North, 0xFFD23F, self.world.tick, false);
                draw_text_shadow(fb, 26, 44, "Spike", scol, 1);
            } else {
                let sp_lbl = if self.world.player.spikes_out {
                    "Spikes".to_string()
                } else {
                    format!("{}:Spike", dev.spikes())
                };
                draw_text_shadow(fb, 10, 44, &sp_lbl, scol, 1);
            }
        }

        // Flow State escalation: subtle screen-edge speedlines + compact right-side DMC-style Style Meter!
        let chain = self.world.player.bell_pitch_step;
        if chain >= 2
            && !self.world.player.aiming
            && self.world.mode == Mode::Playing
            && self.world.dialogue.is_none()
        {
            let line_col = if chain >= 10 { 0xFFF8D6 } else { 0xFFD23F };
            let speed_alpha: u32 = if chain >= 10 { 115 } else { 65 };
            for i in 0..4i32 {
                let y = 54 + ((self.world.tick as i32 * 7 + i * 53) % (SCREEN_H as i32 - 92));
                let len = 10 + ((i * 9 + self.world.tick as i32) % 12);
                fill_rect_alpha(fb, 0, y, len, 1, line_col, speed_alpha);
                fill_rect_alpha(fb, SCREEN_W as i32 - len, y + 11, len, 1, line_col, speed_alpha);
            }
            if self.world.fx.room_toast == 0 {
                let (rank, label, base_col, floor_c, ceil_c) = match chain {
                    2..=3 => ("C", "CHILL", 0x9DEFFF, 2u8, 4u8),
                    4..=6 => ("B", "BREEZY", 0x7CF3FF, 4, 7),
                    7..=9 => ("A", "ARCTIC", 0xFFE27A, 7, 10),
                    10..=14 => ("S", "SUBZERO", 0xFFD23F, 10, 15),
                    15..=19 => ("SS", "SHATTER", 0xFF9F43, 15, 20),
                    _ => ("SSS", "SUPER SICK!", 0xFFF8D6, 20, 30),
                };
                let pulse_on = chain >= 10 && (self.world.tick / 5) % 2 == 0;
                let col = if pulse_on { 0xFFFFFF } else { base_col };
                let bob = if (self.world.tick / 7) % 2 == 0 { 0 } else { -1 };
                let px = SCREEN_W as i32 - 90;
                let py = if self.room_boss_locked() { 10 } else { 48 };
                // Subtle translucent dark backing so the meter reads crisply without hiding the room.
                fill_rect_alpha(fb, px - 4, py - 2, 86, 34, 0x090612, 165);
                fill_rect_alpha(fb, px - 4, py - 2, 86, 1, col, 180);
                draw_text_shadow(fb, px, py + bob, rank, col, 2);
                draw_text_shadow(fb, px + 78 - (format!("x{chain}").len() as i32 * 6), py + 4, &format!("x{chain}"), 0xFFFFFF, 1);
                draw_text_shadow(fb, px, py + 19, label, base_col, 1);
                let prog = ((chain.saturating_sub(floor_c)) as i32 * 78
                    / (ceil_c.saturating_sub(floor_c)).max(1) as i32)
                    .clamp(4, 78);
                fill_rect(fb, px, py + 28, 78, 2, 0x1F1830);
                fill_rect(fb, px, py + 28, prog, 2, col);
            }
        }

        // Top-right corner radar driven by real LDtk world coords (hidden during boss fights to frame top Bell!)
        if !self.room_boss_locked() {
        let cur_r = &self.world.rooms[self.world.cur_room];
        let mm_x0 = SCREEN_W as i32 - 60;
        let mm_y0 = 8;
        let (mm_w, mm_h) = (52i32, 30i32);
        let cur_cx = cur_r.world_x as f32 + (cur_r.w as f32 * TILE as f32) * 0.5;
        let cur_cy = cur_r.world_y as f32 + (cur_r.h as f32 * TILE as f32) * 0.5;
        let mm_scale = 0.024f32;
        let pulse_exit = if (self.world.tick / 16) % 2 == 0 { 0xFFE27A } else { 0xFF8838 };
        crate::gfx::draw_bevel_panel(fb, mm_x0, mm_y0, mm_w, mm_h, 0x090612, 0x05030B, 0x6A6094, 0x2A2342);
        for (ri, r) in self.world.rooms.iter().enumerate() {
            if !r.visited {
                continue;
            }
            let x0 = mm_x0 + mm_w / 2 + ((r.world_x as f32 - cur_cx) * mm_scale).round() as i32;
            let y0 = mm_y0 + mm_h / 2 + ((r.world_y as f32 - cur_cy) * mm_scale).round() as i32;
            let rw = ((r.w as f32 * TILE as f32) * mm_scale).round().max(4.0) as i32;
            let rh = ((r.h as f32 * TILE as f32) * mm_scale).round().max(3.0) as i32;
            // Clip strictly inside the radar interior (1px inset from border)
            let cx0 = x0.max(mm_x0 + 1);
            let cy0 = y0.max(mm_y0 + 1);
            let cx1 = (x0 + rw).min(mm_x0 + mm_w - 1);
            let cy1 = (y0 + rh).min(mm_y0 + mm_h - 1);
            if cx1 <= cx0 || cy1 <= cy0 {
                continue;
            }
            let col = if ri == self.world.cur_room {
                0xFFFFFF
            } else if r.kind == RoomKind::Boss {
                0xFF5A5A
            } else if r.shrine.is_some() {
                0x57E37A
            } else if r.merchant.is_some() {
                0xFFB042
            } else if r.kind == RoomKind::Treasure {
                0xFFE26A
            } else {
                0x4FA8CC
            };
            fill_rect(fb, cx0, cy0, cx1 - cx0, cy1 - cy0, col);
            // Tiny amber/cyan exit dots for any door leading to an unvisited room
            for d in &r.doors {
                let dest = &self.world.rooms[d.target_room];
                if !dest.visited {
                    let dot_col = if dest.shrine.is_some() { 0x62E8FF } else { pulse_exit };
                    let (dx, dy) = match d.side {
                        DoorSide::Left => (cx0 - 1, (cy0 + cy1) / 2),
                        DoorSide::Right => (cx1, (cy0 + cy1) / 2),
                        DoorSide::Up => ((cx0 + cx1) / 2, cy0 - 1),
                        DoorSide::Down => ((cx0 + cx1) / 2, cy1),
                    };
                    if dx > mm_x0 && dx < mm_x0 + mm_w - 1 && dy > mm_y0 && dy < mm_y0 + mm_h - 1 {
                        put_px(fb, dx, dy, dot_col);
                    }
                }
            }
        }
        }

        // Cinematic Boss Intro letterbox + title card synced to the 6.70s lead-up of `kiln_warden.mp3`
        if self.world.fx.boss_drop_timer > 0 && self.world.mode == Mode::Playing {
            let t = self.world.fx.boss_drop_timer;
            let bar_h = if t > 366 {
                ((390 - t) as i32 * 22 / 24).clamp(1, 22)
            } else if t < 36 {
                (t as i32 * 22 / 36).clamp(1, 22)
            } else {
                22
            };
            fill_rect(fb, 0, 0, SCREEN_W as i32, bar_h, 0x05030B);
            fill_rect(fb, 0, SCREEN_H as i32 - bar_h, SCREEN_W as i32, bar_h, 0x05030B);
            fill_rect_alpha(fb, 0, bar_h, SCREEN_W as i32, 1, 0x8F4639, 180);
            fill_rect_alpha(fb, 0, SCREEN_H as i32 - bar_h - 1, SCREEN_W as i32, 1, 0x8F4639, 180);
            if (28..=178).contains(&t) {
                let alpha = if t > 160 {
                    ((178 - t) as u32 * 210 / 18).min(210)
                } else if t < 48 {
                    ((t - 28) as u32 * 210 / 20).min(210)
                } else {
                    210
                };
                fill_rect_alpha(fb, 0, 36, SCREEN_W as i32, 42, 0x0A050D, alpha);
                fill_rect_alpha(fb, 76, 40, 328, 1, 0xFFD23F, alpha);
                fill_rect_alpha(fb, 76, 74, 328, 1, 0x8F4639, alpha);
                if alpha >= 90 {
                    let room = &self.world.rooms[self.world.cur_room];
                    let title = if room.boss_name.is_empty() {
                        "THE BELFRY KEEPER"
                    } else {
                        room.boss_name
                    };
                    draw_gothic_header(fb, 240, 44, title, 0xFFD23F, 2, 3);
                    draw_text_centered(fb, 240, 64, "GUARDIAN OF THE BRIDGE SEAL", 0xFFB07A, 1);
                }
            }
            return;
        }

        if self.world.fx.boss_drop_timer == 0 && self.world.dialogue.is_none() && self.world.mode == Mode::Playing {
            let room = &self.world.rooms[self.world.cur_room];
            if let Some(boss) = self.world.enemies.iter().find(|e| e.alive && e.kind == EnemyKind::KilnWarden) {
                Self::draw_boss_bar_bottom(
                    fb,
                    room.boss_name,
                    boss.hp,
                    boss.max_hp,
                    self.world.fx.boss_bar_trail,
                    self.world.tick,
                );
            }
        }

        if !self.world.player.aiming {
        if self.world.fx.room_toast > 0 {
            let r = &self.world.rooms[self.world.cur_room];
            draw_gothic_header(fb, 240, 14, r.name, floor_biome(r.biome).mote_color, 1, 2);
        }
        if let Some((ref t1, ref t2, col, _)) = self.world.fx.banner {
            crate::gfx::draw_bevel_panel(fb, 96, 50, 288, 30, 0x0B0816, 0x05030B, col, 0x3D3554);
            draw_text_centered(fb, 240, 56, t1, col, 1);
            draw_text_centered(fb, 240, 68, t2, 0xECFCFF, 1);
        }
        if let Some((biome_id, frames_left)) = self.world.fx.biome_card {
            let elapsed = 165u16.saturating_sub(frames_left);
            let alpha = if elapsed < 24 {
                (elapsed as u32 * 225) / 24
            } else if frames_left < 36 {
                (frames_left as u32 * 225) / 36
            } else {
                225
            };
            let b = floor_biome(biome_id);
            let cy = 36;
            let bar_w = 244;
            let bar_x = (SCREEN_W as i32 - bar_w) / 2;
            fill_rect_alpha(fb, bar_x, cy - 16, bar_w, 34, 0x06040C, (alpha * 5) / 10);
            if alpha > 75 {
                fill_rect_alpha(fb, bar_x + 14, cy - 13, bar_w - 28, 1, b.mote_color, alpha / 2);
                draw_gothic_header(fb, 240, cy - 9, b.name, 0xF4F8FF, 1, 2);
                draw_text_centered(fb, 240, cy + 5, b.sub, b.mote_color, 1);
            }
        }
        }

        // Mixed-case Dialogue Box with Cube / Ashton / Stele formatting!
        if let Some(ref dlg) = self.world.dialogue {
            let player_screen_y = self.world.player.py - self.world.cam_y;
            let by = if player_screen_y > 160.0 { 44 } else { SCREEN_H as i32 - 58 };
            let cur_sp = dlg.current_speaker();
            let is_stele = cur_sp == Speaker::Tablet;
            let (hi_c, lo_c) = match cur_sp {
                Speaker::Ashton => (0xFF8C9E, 0x6E2738),
                Speaker::Tablet if is_stele => (0xC8B8E8, 0x4A4066),
                _ => (0x7CF3FF, 0x2A4F7A),
            };
            crate::gfx::draw_bevel_panel(fb, 28, by, 424, 48, 0x0B0816, 0x05030B, hi_c, lo_c);

            if is_stele {
                draw_text_shadow(fb, 44, by + 6, "Carved Stele", 0xC8B8E8, 1);
                draw_wrapped_typewriter(fb, 44, by + 19, dlg.current_text(), dlg.char_idx, 390, 0xDCE6F7);
            } else {
                let rising = dlg.current_text().contains('?');
                let (px, py) = (38, by + 10);
                match cur_sp {
                    Speaker::Ashton => {
                        if self.sprites.has(crate::png_sheet::SpriteKey::Ashton) {
                            fill_rect(fb, px, py, 28, 28, 0x100E1C);
                            fill_rect(fb, px + 1, py + 1, 26, 26, 0x261B2E);
                            self.sprites.blit_portrait_clipped(
                                crate::png_sheet::SpriteKey::Ashton,
                                fb,
                                px + 1,
                                py + 1,
                                26,
                                26,
                                false,
                                true,
                                0,
                            );
                        } else {
                            draw_ashton_portrait(fb, px, py);
                        }
                    }
                    Speaker::Merchant => {
                        if self.sprites.has(crate::png_sheet::SpriteKey::Merchant) {
                            fill_rect(fb, px, py, 28, 28, 0x120D1C);
                            fill_rect(fb, px + 1, py + 1, 26, 26, 0x291B38);
                            self.sprites.blit_portrait_clipped(
                                crate::png_sheet::SpriteKey::Merchant,
                                fb,
                                px + 1,
                                py + 1,
                                26,
                                26,
                                false,
                                true,
                                0,
                            );
                        } else {
                            draw_cube_portrait(fb, px, py, rising);
                        }
                    }
                    Speaker::PurpleJustin => {
                        fill_rect(fb, px, py, 28, 28, 0x180D29);
                        fill_rect(fb, px + 1, py + 1, 26, 26, 0x321A52);
                        if self.sprites.has(crate::png_sheet::SpriteKey::PurpleJustin) {
                            self.sprites.blit_portrait_clipped(
                                crate::png_sheet::SpriteKey::PurpleJustin,
                                fb,
                                px + 1,
                                py + 1,
                                26,
                                26,
                                false,
                                true,
                                0,
                            );
                        } else {
                            draw_cube_portrait(fb, px, py, rising);
                        }
                    }
                    _ => {
                        if self.sprites.has(crate::png_sheet::SpriteKey::Cube) {
                            fill_rect(fb, px, py, 28, 28, 0x101321);
                            fill_rect(fb, px + 1, py + 1, 26, 26, 0x1A2238);
                            self.sprites.blit_portrait_clipped(
                                crate::png_sheet::SpriteKey::Cube,
                                fb,
                                px + 1,
                                py + 1,
                                26,
                                26,
                                false,
                                false,
                                if rising { -1 } else { 0 },
                            );
                        } else {
                            draw_cube_portrait(fb, px, py, rising);
                        }
                    }
                }
                let (lbl, lcol) = match cur_sp {
                    Speaker::Ashton => ("Ashton", 0xFF8C9E),
                    Speaker::Merchant => ("Quinn", 0xFFE27A),
                    Speaker::PurpleJustin => ("Purple Justin", 0xC792FF),
                    _ => ("The Cube", 0x7CF3FF),
                };
                draw_text_shadow(fb, 74, by + 6, lbl, lcol, 1);
                draw_wrapped_typewriter(fb, 74, by + 19, dlg.current_text(), dlg.char_idx, 358, 0xFFF7E0);
            }
            if dlg.is_page_done() && (self.world.tick / 14) % 2 == 0 {
                if dev.is_gamepad() {
                    draw_face_glyph(fb, 412, by + 37, FaceBtn::South, 0xFFD23F, self.world.tick, false);
                    draw_text_shadow(fb, 424, by + 33, ">", 0xFFD23F, 1);
                } else {
                    let adv = format!("{} >", dev.confirm());
                    draw_text_shadow(fb, 396, by + 35, &adv, 0xFFD23F, 1);
                }
            }
        }

        match self.world.mode {
            Mode::Dead => {
                fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x08030B, 185);
                draw_gothic_header(fb, 240, 102, "MELTED", 0x9DEFFF, 2, 4);
                draw_text_centered(fb, 240, 128, "Classic Ashton prank.", 0xFFE26A, 1);
                if dev.is_gamepad() {
                    draw_glyph_row_centered(
                        fb,
                        240,
                        150,
                        &[
                            GlyphPart::Btn(FaceBtn::South, 0x7CF3FF),
                            GlyphPart::Gap(4),
                            GlyphPart::Text("Wake at Sanctuary"),
                        ],
                        0x9C94B8,
                        self.world.tick,
                    );
                } else {
                    let msg = format!("{}  Wake at Sanctuary", dev.confirm_pair());
                    draw_text_centered(fb, 240, 150, &msg, 0x9C94B8, 1);
                }
            }
            Mode::Won => {
                fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x06040D, 212);
                crate::gfx::draw_bevel_panel(fb, 76, 38, 328, 192, 0x0C0918, 0x05030B, 0x7CF3FF, 0x2A4F7A);
                draw_gothic_header(fb, 240, 52, "THE ASHEN BELFRY CLEARED", 0x9DEFFF, 1, 4);
                draw_text_centered(fb, 240, 68, "DEMO COMPLETE · CLOCKWORK KEEP AWAITS", 0xE8C89B, 1);
                crate::gfx::draw_filigree_divider(fb, 240, 80, 120, 0x7CF3FF);
                let secs = self.world.run_ticks / 60;
                draw_text_centered(
                    fb,
                    240,
                    92,
                    &format!("Time  {:02}:{:02}     Explored  {}%", secs / 60, secs % 60, live_pct),
                    0xFFF2A6,
                    1,
                );
                draw_text_centered(
                    fb,
                    240,
                    112,
                    &format!(
                        "Powers  {}/{}     Deaths  {}",
                        self.world.progress.items.len(),
                        crate::save::ACT1_RELIC_COUNT,
                        self.world.progress.deaths
                    ),
                    0xECFCFF,
                    1,
                );
                draw_text_centered(
                    fb,
                    240,
                    132,
                    &format!(
                        "Yellow Circles  {}     Best Chain  x{}",
                        self.world.progress.gold,
                        self.world.progress.max_chain
                    ),
                    0xFFD23F,
                    1,
                );
                let (rank, rcol) = if live_pct >= 90 && self.world.progress.deaths == 0 {
                    ("S", 0xFFF8D6)
                } else if live_pct >= 75 || self.world.progress.max_chain >= 6 {
                    ("A", 0xFFD23F)
                } else if live_pct >= 50 {
                    ("B", 0x9DEFFF)
                } else {
                    ("C", 0x8CFFB0)
                };
                draw_text_centered(fb, 240, 150, &format!("Run Rank:  {rank}"), rcol, 1);
                draw_text_centered(
                    fb,
                    240,
                    166,
                    "The Cube survived Ashton's kiln, uh yeah.",
                    0x7CF3FF,
                    1,
                );
                if dev.is_gamepad() {
                    draw_glyph_row_centered(
                        fb,
                        240,
                        188,
                        &[
                            GlyphPart::Btn(FaceBtn::South, 0x7CF3FF),
                            GlyphPart::Gap(4),
                            GlyphPart::Text("Keep Exploring"),
                            GlyphPart::Gap(14),
                            GlyphPart::Text(dev.up()),
                            GlyphPart::Gap(4),
                            GlyphPart::Text("New Run"),
                        ],
                        0xC8C0DE,
                        self.world.tick,
                    );
                } else {
                    let msg = format!("{}  Keep Exploring    {}  New Run", dev.confirm_pair(), dev.up());
                    draw_text_centered(fb, 240, 188, &msg, 0xC8C0DE, 1);
                }
            }
            _ => {}
        }

    }

    /// Crisp pixel-art mouse cursor: icy pointer in menus, notched cyan reticle in gameplay.
    pub(super) fn draw_mouse_cursor(&self, fb: &mut [u32]) {
        Self::draw_mouse_cursor_raw(
            fb,
            self.world.input.input_device,
            self.world.input.mouse_visible,
            self.world.input.mouse_x,
            self.world.input.mouse_y,
            self.world.mode == Mode::Playing,
        );
    }

    pub(super) fn draw_mouse_cursor_raw(
        fb: &mut [u32],
        device: InputDevice,
        visible: bool,
        mouse_x: f32,
        mouse_y: f32,
        is_playing: bool,
    ) {
        if device != InputDevice::KeyboardMouse || !visible {
            return;
        }
        let mx = mouse_x as i32;
        let my = mouse_y as i32;
        if is_playing {
            // Subtle notched aim crosshair with dark outline for readability on snow or dark stone
            for &(dx, dy) in &[(-1, 0), (1, 0), (0, -1), (0, 1)] {
                put_px(fb, mx + dx, my + dy, 0x07050E);
            }
            put_px(fb, mx, my, 0xFFFFFF);
            for d in 3..=6 {
                put_px(fb, mx - d, my, 0x7CF3FF);
                put_px(fb, mx + d, my, 0x7CF3FF);
                put_px(fb, mx, my - d, 0x7CF3FF);
                put_px(fb, mx, my + d, 0x7CF3FF);
                put_px(fb, mx - d, my - 1, 0x07050E);
                put_px(fb, mx + d, my + 1, 0x07050E);
                put_px(fb, mx - 1, my - d, 0x07050E);
                put_px(fb, mx + 1, my + d, 0x07050E);
            }
        } else {
            // Classic 9×11 gothic-ice pixel pointer arrow (hot-spot at top-left pixel)
            const ARROW: &[&str] = &[
                "o........",
                "oo.......",
                "oWo......",
                "oCWo.....",
                "oCCWo....",
                "oCCCWo...",
                "oCCCCWo..",
                "oCCCCCWo.",
                "oCCooooo.",
                "oCo......",
                "oo.......",
            ];
            for (ry, row) in ARROW.iter().enumerate() {
                for (rx, ch) in row.bytes().enumerate() {
                    let col = match ch {
                        b'o' => 0x090612,
                        b'W' => 0xECFCFF,
                        b'C' => 0x7CF3FF,
                        _ => continue,
                    };
                    put_px(fb, mx + rx as i32, my + ry as i32, col);
                }
            }
        }
    }

}
