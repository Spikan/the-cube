//! Title screen, dash tutorial card, controls overlay, pause menu, and stats view.

use super::hud::{draw_face_glyph, draw_glyph_row_centered, FaceBtn, GlyphPart};
use crate::art::draw_biome_backdrop;
use crate::font::{
    draw_gothic_header, draw_text_centered, draw_text_shadow, fill_rect, fill_rect_alpha, put_px,
    stroke_rect, SCREEN_H, SCREEN_W,
};
use crate::game::CubeGame;
use crate::gfx::{
    apply_vignette_lut, draw_filigree_divider, draw_ring, fill_circle, fill_circle_alpha,
    fill_ellipse_alpha, fill_triangle, radial_glow,
};
use crate::items::draw_item_icon;
use crate::png_sheet::SpriteKey;
use crate::rooms::{floor_biome, RoomKind};
use crate::sprites::{draw_ashton, draw_tarnished_bell, draw_the_cube};
use crate::types::{InputDevice, Mode, SpikeFace};

impl CubeGame {
    /// Snappy 6-cut Mega Man 2–style intro synced directly to `title_intro.mp3` (`0:00–0:22`):
    /// - `0:00 - 0:02` (0..120):    The First Kiln depths
    /// - `0:02 - 0:04` (120..240):  Soot Undercroft rising ash
    /// - `0:04 - 0:08` (240..480):  Ashen Belfry vertical climb
    /// - `0:08 - 0:12` (480..720):  Tarnished Bells close-up
    /// - `0:12 - 0:17` (720..1020): Summit reveal & Cube slam on exact `0:12.0` drop!
    /// - `0:17 - 0:22` (1020..1320): High Spire Overlook + Ashton silhouette -> `0:22.0` Title drop!
    pub(super) fn render_intro(&self, fb: &mut [u32]) {
        let t = self.world.menu.intro_tick as i32;
        let (phase, local, beat_len) = if t < 120 {
            (0, t, 120)
        } else if t < 240 {
            (1, t - 120, 120)
        } else if t < 480 {
            (2, t - 240, 240)
        } else if t < 720 {
            (3, t - 480, 240)
        } else if t < 1020 {
            (4, t - 720, 300)
        } else {
            (5, t - 1020, 336)
        };
        match phase {
            0 => {
                // Cut 1 (2s): The First Kiln depths — crimson arch & rising embers
                let pan_y = (120 - local) as f32 * 0.55;
                let b = floor_biome(4);
                draw_biome_backdrop(fb, 7, b, RoomKind::Boss, self.world.tick, 0.0, pan_y, 0, 0);
                for m in 0..28u32 {
                    let speed = 1 + (m % 2);
                    let my = SCREEN_H as i32 + 6 - (((self.world.tick * speed + m * 29) % (SCREEN_H as u32 + 12)) as i32);
                    let mx = ((m * 53 + 17) as i32 + ((self.world.tick as f32 * 0.07 + m as f32).sin() * 6.0) as i32)
                        .rem_euclid(SCREEN_W as i32);
                    fill_circle_alpha(fb, mx, my, 1, 0xFF7B38, 130);
                    put_px(fb, mx, my, 0xFFE58A);
                }
            }
            1 => {
                // Cut 2 (2s): Soot Undercroft — fast horizontal pan through glowing ash
                let pan_x = local as f32 * 0.9;
                let b = floor_biome(3);
                draw_biome_backdrop(fb, 5, b, RoomKind::Combat, self.world.tick, pan_x, 0.0, 0, 0);
                for m in 0..22u32 {
                    let my = SCREEN_H as i32 + 6 - (((self.world.tick * 2 + m * 23) % (SCREEN_H as u32 + 12)) as i32);
                    let mx = ((m * 43 + 9) as i32).rem_euclid(SCREEN_W as i32);
                    put_px(fb, mx, my, 0xFFB07A);
                }
            }
            2 => {
                // Cut 3 (4s): Ashen Belfry vertical climb — lancet windows & godrays
                let pan_y = (240 - local) as f32 * 0.45;
                let b = floor_biome(2);
                draw_biome_backdrop(fb, 1, b, RoomKind::Combat, self.world.tick, 0.0, pan_y, 0, 0);
                for m in 0..20u32 {
                    let my = ((self.world.tick / 2 + m * 31) % SCREEN_H as u32) as i32;
                    let mx = ((m * 47 + 19) as i32 + ((self.world.tick as f32 * 0.04 + m as f32).sin() * 8.0) as i32)
                        .rem_euclid(SCREEN_W as i32);
                    fill_circle_alpha(fb, mx, my, 1, b.mote_color, 115);
                }
            }
            3 => {
                // Cut 4 (4s): Tarnished Bells hanging solidly from overhead iron beams (gentle horizontal pan)
                let pan_x = local as f32 * 0.28;
                let b = floor_biome(2);
                draw_biome_backdrop(fb, 4, b, RoomKind::Combat, self.world.tick, pan_x, 0.0, 0, 0);
                let b_shift = -(local / 14);
                let bells = [
                    (132 + b_shift, 128, 14, 0u8, 0u32),
                    (244 + b_shift, 102, 12, if (60..80).contains(&local) { (80 - local) as u8 / 2 } else { 0 }, 9u32),
                    (356 + b_shift, 140, 14, 0u8, 19u32),
                ];
                // Extend hanging chains cleanly all the way up into the top letterbox beam
                for &(bx, by, br, bflash, phase_off) in &bells {
                    let sway = (((self.world.tick + phase_off) as f32 * 0.035 + bx as f32 * 0.07).sin() * 1.8).round() as i32;
                    let chain_bot = by - br;
                    for ly in (24..chain_bot).step_by(5) {
                        let t_c = (ly - 24) as f32 / (chain_bot - 24).max(1) as f32;
                        let lx = bx + (sway as f32 * t_c).round() as i32;
                        fill_rect(fb, lx - 1, ly, 2, 4, 0x4A465C);
                    }
                    draw_tarnished_bell(fb, bx, by, br, bflash, self.world.tick + phase_off);
                }
            }
            4 => {
                // Cut 5 (5s): Summit Reveal — empty parapet -> fast sky drop -> icy slam + glint!
                let pan_y = (120 - local).max(0) as f32 * 0.18;
                let b = floor_biome(1);
                let shk = self.world.fx.shake as i32;
                let sx = if shk > 0 { ((self.world.tick as i32 * 7) % (shk * 2 + 1)) - shk } else { 0 };
                let sy = if shk > 0 { ((self.world.tick as i32 * 11) % (shk * 2 + 1)) - shk } else { 0 };
                draw_biome_backdrop(fb, 0, b, RoomKind::Start, self.world.tick, sx as f32, pan_y + sy as f32, 0, 0);
                for m in 0..28u32 {
                    let speed = 1 + (m % 2);
                    let my = ((self.world.tick * speed + m * 29) % (SCREEN_H as u32 + 12)) as i32 - 6;
                    let mx = (((m * 59 + 13) as i32 - (self.world.tick as i32 * speed as i32) / 2)
                        .rem_euclid(SCREEN_W as i32 + 16))
                        - 8;
                    put_px(fb, mx, my, if m % 3 == 0 { 0xEAF8FF } else { 0x8CDFFF });
                }
                let floor_y = 198 + sy;
                fill_rect(fb, 0, floor_y, SCREEN_W as i32, 72, 0x110B1A);
                fill_rect(fb, 0, floor_y, SCREEN_W as i32, 3, 0xE6F8FF);
                fill_rect(fb, 0, floor_y + 3, SCREEN_W as i32, 2, 0x5C4D7D);

                // Drop from sky (local 10..22), slam at local 22 (t == 742)
                if local >= 10 {
                    let drop_t = ((local - 10) as f32 / 12.0).clamp(0.0, 1.0);
                    let cube_y = if local < 22 {
                        (18.0 + drop_t * drop_t * (floor_y as f32 - 18.0)) as i32
                    } else {
                        floor_y
                    };
                    let cx = 240 + sx;
                    let since_slam = local - 22;
                    if local < 22 {
                        // Falling cyan speed streak
                        fill_rect_alpha(fb, cx - 8, (cube_y - 44).max(24), 16, 36, 0x7CF3FF, 95);
                    } else {
                        fill_ellipse_alpha(fb, cx, floor_y - 1, 13, 2, 0x06040D, 150);
                        if since_slam < 26 {
                            let r = 10 + since_slam * 3;
                            draw_ring(fb, cx, floor_y - 2, r, 1, 0x9DEFFF, (215 - since_slam * 8).max(0) as u32);
                            // Crisp snow/ice spray chips bursting outward
                            for k in 0..8i32 {
                                let dir = if k % 2 == 0 { -1 } else { 1 };
                                let spx = cx + dir * (6 + since_slam * (2 + k / 2));
                                let spy = floor_y - 3 - ((since_slam * (4 - k / 3)) - (since_slam * since_slam) / 4).max(0);
                                put_px(fb, spx, spy, if k % 3 == 0 { 0xFFFFFF } else { 0x9DEFFF });
                            }
                        }
                    }
                    let (scale_x, scale_y) = if local < 22 {
                        (0.84, 1.24)
                    } else if since_slam < 14 {
                        let k = 1.0 - since_slam as f32 / 14.0;
                        (1.0 + 0.30 * k, 1.0 - 0.28 * k)
                    } else {
                        (1.0, 1.0)
                    };
                    if !self.sprites.blit_bottom_center_transformed(
                        SpriteKey::Cube,
                        fb,
                        cx,
                        cube_y,
                        false,
                        since_slam == 0 || since_slam == 1,
                        0.0,
                        scale_x,
                        scale_y,
                    ) {
                        let squash = if local < 22 { 0.24 } else if since_slam < 14 { -0.34 * (1.0 - since_slam as f32 / 14.0) } else { 0.0 };
                        let glint = if (40..54).contains(&local) || (local / 22) % 2 == 0 { 10 } else { 0 };
                        draw_the_cube(
                            fb, cx, cube_y, true, true, false, false, false, false,
                            SpikeFace::Right, false, squash, glint, self.world.tick,
                        );
                    }
                    // Sunglasses sparkle flash synced with Sfx::Prism at local == 42 (t == 762)!
                    if (42..54).contains(&local) {
                        let arm = if (44..50).contains(&local) { 5 } else { 3 };
                        let gx = cx + 6;
                        let gy = cube_y - 12;
                        fill_rect(fb, gx - arm, gy, arm * 2 + 1, 1, 0xFFFFFF);
                        fill_rect(fb, gx, gy - arm, 1, arm * 2 + 1, 0xFFFFFF);
                        put_px(fb, gx, gy, 0x9DEFFF);
                    }
                }
            }
            _ => {
                // Cut 6 (5s): High Spire Overlook — Clockwork Keep silhouette, Cube & Ashton standoff!
                let pan_x = local as f32 * 0.25;
                let b = floor_biome(5);
                draw_biome_backdrop(fb, 9, b, RoomKind::Treasure, self.world.tick, pan_x, 0.0, 0, 0);
                fill_rect(fb, 0, 198, SCREEN_W as i32, 72, 0x110B1A);
                fill_rect(fb, 0, 198, SCREEN_W as i32, 3, 0xD8EAFF);
                fill_rect(fb, 0, 201, SCREEN_W as i32, 2, 0x4E4A75);
                if self.sprites.has(SpriteKey::Cube) {
                    fill_ellipse_alpha(fb, 168, 197, 12, 2, 0x06040D, 150);
                }
                if !self.sprites.blit_bottom_center(SpriteKey::Cube, fb, 168, 198, false, false) {
                    draw_the_cube(
                        fb, 168, 198, true, true, false, false, false, false,
                        SpikeFace::Right, false, 0.0, if (local / 18) % 2 == 0 { 8 } else { 0 }, self.world.tick,
                    );
                }
                if self.sprites.has(SpriteKey::Ashton) {
                    fill_ellipse_alpha(fb, 316, 197, 10, 2, 0x06040D, 140);
                }
                let ashton_frame = (self.world.tick as usize / 11) % self.sprites.frame_count(SpriteKey::Ashton).max(1);
                if !self.sprites.blit_frame_bottom_center(SpriteKey::Ashton, fb, 316, 198, ashton_frame, true, false) {
                    crate::sprites::draw_ashton(fb, 316, 198, false, self.world.tick);
                }
            }
        }
        // Crisp letterbox bars & dynamic caption band
        fill_rect(fb, 0, 0, SCREEN_W as i32, 24, 0x05030B);
        fill_rect(fb, 0, 218, SCREEN_W as i32, 52, 0x05030B);
        let caption = match phase {
            0 => "The Three Kilns have reignited.",
            1 => "Hot ash drifts skyward through the abbey...",
            2 => "No hero dared ascend the Ashen Belfry.",
            3 => "Except one...",
            4 => "...who thinks he is on a canceled prank show.",
            _ => "THE CUBE",
        };
        let col = match phase {
            4 => 0x9DEFFF,
            5 => 0xFFFFFF,
            _ => 0xE8C89B,
        };
        if phase == 5 {
            draw_gothic_header(fb, 240, 224, caption, col, 2, 2);
        } else {
            draw_text_centered(fb, 240, 232, caption, col, 1);
        }
        draw_text_centered(fb, 240, 252, "Press any button to skip", 0x5E5A78, 1);
        // Snappy 6-frame edge cuts (no sluggish black holds!)
        let edge_fade = if local < 6 {
            ((6 - local) * 34).min(255) as u32
        } else if local > beat_len - 6 {
            ((local - (beat_len - 6)) * 34).min(255) as u32
        } else {
            0
        };
        if edge_fade > 0 {
            fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x05030B, edge_fade);
        }
        apply_vignette_lut(fb, &self.vignette_lut, 0x05030B);
    }

    pub(super) fn render_title_screen(&self, fb: &mut [u32]) {
        // Bold 16-bit twilight sky with ordered checkerboard dither seams (Sonic Mania vibe!)
        crate::gfx::draw_banded_dither_sky(
            fb,
            &[0x090C1E, 0x10142D, 0x1A1B3F, 0x26214D, 0x382854, 0x4E3254],
            12,
        );
        for s in 0..54u32 {
            let sx = ((s * 97 + 23) % (SCREEN_W as u32 - 8)) as i32 + 4;
            let sy = ((s * 53 + 11) % 142) as i32 + 4;
            let blink = ((self.world.tick / 16 + s * 3) % 6) == 0;
            put_px(fb, sx, sy, if blink { 0xE6FCFF } else if s % 3 == 0 { 0x7CF3FF } else { 0x5E5485 });
        }
        let (mx, my) = (332, 84);
        radial_glow(fb, mx, my, 84, 0x5CEBFF, 36);
        radial_glow(fb, mx, my, 52, 0xB8F8FF, 52);
        fill_circle(fb, mx, my, 29, 0xE6FCFF);
        fill_circle(fb, mx - 8, my - 6, 6, 0xBFE8F5);
        fill_circle(fb, mx + 10, my + 7, 5, 0xB2DFEE);

        // Two-layer twilight mountain range behind the distant Belfry keep
        for x in 0..SCREEN_W as i32 {
            let xf = x as f32;
            let far_r = 166 + ((xf * 0.013 + 0.8).sin() * 18.0) as i32 + ((xf * 0.031).cos() * 7.0) as i32;
            fill_rect(fb, x, far_r, 1, SCREEN_H as i32 - far_r, 0x1D1936);
            let ridge = 190 + ((xf * 0.019).sin() * 13.0) as i32 + ((xf * 0.045).cos() * 5.0) as i32;
            fill_rect(fb, x, ridge, 1, SCREEN_H as i32 - ridge, 0x141024);
        }
        // Distant curtain wall & crenellations tying the castle towers together
        fill_rect(fb, 276, 178, 168, 50, 0x120D20);
        for bx in (278..442).step_by(10) {
            fill_rect(fb, bx, 173, 5, 5, 0x120D20);
        }
        for &(tx, th, w) in &[(266, 80, 20), (378, 138, 24), (426, 100, 28)] {
            fill_rect(fb, tx, 228 - th, w, th, 0x100B1C);
            fill_triangle(fb, tx - 3, 228 - th, tx + w + 3, 228 - th, tx + w / 2, 228 - th - 28, 0x100B1C);
            let wcol = if (self.world.tick / 24 + tx as u32) % 3 == 0 { 0xFFD23F } else { 0xD9531A };
            fill_rect(fb, tx + w / 2 - 2, 228 - th + 16, 4, 12, wcol);
            radial_glow(fb, tx + w / 2, 228 - th + 22, 16, 0xFF9F43, 38);
        }
        fill_rect(fb, 0, 224, SCREEN_W as i32, 46, 0x110B1A);
        fill_rect(fb, 0, 224, SCREEN_W as i32, 3, 0x5C4D7D);
        // Subtle drifting ground mist along causeway rim
        for m in 0..4i32 {
            let mxx = ((m * 130 + (self.world.tick as i32 / 5)) % (SCREEN_W as i32 + 100)) - 50;
            fill_ellipse_alpha(fb, mxx, 223, 58, 7, 0x4A5C88, 36);
        }
        for &fx in &[294, 412] {
            let fl = ((self.world.tick as f32 * 0.3 + fx as f32).sin() * 2.0) as i32;
            radial_glow(fb, fx, 206, 42 + fl * 2, 0xFF8838, 66);
            fill_rect(fb, fx - 6, 214, 12, 10, 0x2D233D);
            fill_ellipse_alpha(fb, fx, 209, 5, 6 + fl.max(0), 0xFF7B29, 250);
            fill_circle(fb, fx, 210, 3, 0xFFF7B8);
            fill_rect_alpha(fb, fx - 14, 224, 28, 2, 0xFF9F43, 110);
        }

                if self.sprites.has(SpriteKey::Cube) {
                    fill_ellipse_alpha(fb, 336, 223, 12, 2, 0x06040D, 150);
                }
                if !self.sprites.blit_bottom_center(SpriteKey::Cube, fb, 336, 224, false, false) {
                    draw_the_cube(fb, 336, 224, true, true, false, false, false, false, SpikeFace::Right, false, 0.0, if (self.world.tick / 35) % 4 == 0 { 8 } else { 0 }, self.world.tick);
                }
                if self.sprites.has(SpriteKey::Ashton) {
                    fill_ellipse_alpha(fb, 382, 223, 10, 2, 0x06040D, 140);
                }
                let ashton_frame = (self.world.tick as usize / 11) % self.sprites.frame_count(SpriteKey::Ashton).max(1);
                if !self.sprites.blit_frame_bottom_center(SpriteKey::Ashton, fb, 382, 224, ashton_frame, true, false) {
                    draw_ashton(fb, 382, 224, false, self.world.tick);
                }

        // Gentle diagonal twilight snowfall across the title scene.
        let t = self.world.tick;
        for m in 0..30u32 {
            let speed = 1 + (m % 2);
            let my = ((t * speed + m * 31) % (SCREEN_H as u32 + 12)) as i32 - 6;
            let drift = ((t as f32 * 0.04 + m as f32 * 1.5).sin() * 5.0) as i32;
            let mx = (((m * 59 + 13) as i32 - (t as i32 * speed as i32) / 2 + drift)
                .rem_euclid(SCREEN_W as i32 + 16))
                - 8;
            let col = if m % 3 == 0 { 0xEAF8FF } else { 0x8CDFFF };
            if m % 5 == 0 {
                fill_circle_alpha(fb, mx, my, 1, col, 130);
                put_px(fb, mx, my, 0xFFFFFF);
            } else {
                put_px(fb, mx, my, col);
            }
        }

        let logo_bob = ((self.world.tick as f32 * 0.045).sin() * 1.6).round() as i32;
        let pulse = ((self.world.tick as f32 * 0.06).sin() * 10.0).round() as i32;
        let lx = 112;
        let ly = 60 + logo_bob;
        radial_glow(fb, lx, ly + 2, 78 + pulse / 2, 0x5CEBFF, 32 + pulse.max(0) as u32);
        // Crisp gothic diamond ice-crystal crest framing THE CUBE wordmark
        for row in -22i32..=22 {
            let hw = ((44 - row.abs() * 2) * 14 / 10).max(0);
            fill_rect_alpha(fb, lx - hw, ly + row, hw * 2, 1, 0x0C1A33, 130);
            if hw > 2 {
                put_px(fb, lx - hw, ly + row, 0x4DAEE0);
                put_px(fb, lx + hw - 1, ly + row, 0x4DAEE0);
            }
        }
        // Subtle icy corner spark glint near upper-right edge of logo
        if (self.world.tick / 14) % 4 == 0 {
            let gx = lx + 64;
            let gy = ly - 10;
            fill_rect(fb, gx - 4, gy, 9, 1, 0xFFFFFF);
            fill_rect(fb, gx, gy - 4, 1, 9, 0xFFFFFF);
            put_px(fb, gx, gy, 0x9DEFFF);
        }
        draw_gothic_header(fb, lx + 2, 34 + logo_bob, "THE", 0x0A1024, 2, 6);
        draw_gothic_header(fb, lx, 32 + logo_bob, "THE", 0x9DEFFF, 2, 6);
        draw_gothic_header(fb, lx + 3, 61 + logo_bob, "CUBE", 0x09142B, 4, 6);
        draw_gothic_header(fb, lx, 59 + logo_bob, "CUBE", 0x3BA8E8, 4, 6);
        draw_gothic_header(fb, lx, 57 + logo_bob, "CUBE", 0x9DEFFF, 4, 6);
        draw_gothic_header(fb, lx, 55 + logo_bob, "CUBE", 0xFFFFFF, 4, 6);
        // Subtle crisp frost underline bevel across the base of the title crest
        draw_filigree_divider(fb, lx, 98, 88, 0x7CF3FF);
        draw_text_centered(fb, lx, 108, "The Ashen Belfry", 0xE8C89B, 1);

        let labels: &[&str] = if self.meta.has_save {
            &["Continue", "New Game", "Settings", "Controls", "Exit"]
        } else {
            &["Begin Journey", "Settings", "Controls", "Exit"]
        };
        let sel_border = if (self.world.tick / 18) % 2 == 0 {
            0x7CF3FF
        } else {
            0xC8F8FF
        };
        for (i, &lbl) in labels.iter().enumerate() {
            let sel = i as u8 == self.world.menu.title_cursor;
            let y = 136 + i as i32 * 17;
            if sel {
                crate::gfx::draw_bevel_panel(
                    fb,
                    42,
                    y - 3,
                    140,
                    14,
                    0x172A46,
                    0x07040C,
                    sel_border,
                    0x2A4F7A,
                );
                fill_circle(fb, 51, y + 4, 2, 0xFFFFFF);
            }
            draw_text_centered(fb, 112, y, lbl, if sel { 0xFFFFFF } else { 0x9C94B8 }, 1);
        }
        let dev = self.world.input.input_device;
        if self.meta.has_save {
            draw_text_centered(fb, 112, 244, &format!("Sanctuary Save · {}%", self.meta.completion_pct(self.world.rooms.len())), 0x7CF3FF, 1);
        } else if dev.is_gamepad() {
            draw_glyph_row_centered(
                fb,
                112,
                243,
                &[
                    GlyphPart::Text("D-Pad Select"),
                    GlyphPart::Gap(10),
                    GlyphPart::Btn(FaceBtn::South, 0x7CF3FF),
                    GlyphPart::Gap(3),
                    GlyphPart::Text("Begin"),
                ],
                0x9C94B8,
                self.world.tick,
            );
        } else {
            let msg = format!("{}: Select   {}: Begin", dev.nav_vertical(), dev.confirm_pair());
            draw_text_centered(fb, 112, 244, &msg, 0x9C94B8, 1);
        }

        if self.world.menu.show_controls {
            self.draw_controls_overlay(fb);
        }
        if self.world.menu.show_settings {
            self.draw_settings_overlay(fb);
        }

        if self.world.mode == Mode::ConfirmOverwrite {
            fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x05030B, 175);
            crate::gfx::draw_bevel_panel(fb, 128, 92, 224, 84, 0x0E0A19, 0x05030B, 0xFFD257, 0x5E4A59);
            draw_text_centered(fb, 240, 106, "Overwrite Sanctuary Save?", 0xFFD257, 1);
            for (i, lbl) in ["Yes, Begin Anew", "No, Keep Save"].iter().enumerate() {
                let sel = i as u8 == self.world.menu.overwrite_cursor;
                let y = 128 + i as i32 * 18;
                if sel {
                    crate::gfx::draw_bevel_panel(fb, 158, y - 3, 164, 14, 0x172A46, 0x07040C, 0x7CF3FF, 0x2A4F7A);
                }
                draw_text_centered(fb, 240, y, lbl, if sel { 0xFFFFFF } else { 0x9C94B8 }, 1);
            }
        }
        apply_vignette_lut(fb, &self.vignette_lut, 0x05030B);
    }

    fn draw_controls_overlay(&self, fb: &mut [u32]) {
        if self.world.menu.rebind_supported && !self.world.input.input_device.is_gamepad() {
            fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x05030B, 196);
            crate::gfx::draw_bevel_panel(fb, 102, 26, 276, 218, 0x0B0918, 0x05030B, 0x7CF3FF, 0x2A4F7A);
            draw_gothic_header(fb, 240, 38, "CONTROLS", 0x9DEFFF, 2, 3);
            draw_filigree_divider(fb, 240, 62, 100, 0x4E5A7A);

            let labels = [
                "Jump / Long-Jump",
                "Dash / Aimed Launch",
                "Frost Spikes",
                "World Map",
                "Reset Defaults",
                "Back",
            ];
            let waiting = self.world.menu.rebind_action;
            for (i, &lbl) in labels.iter().enumerate() {
                let sel = i as u8 == self.world.menu.controls_cursor;
                let y = 78 + i as i32 * 22;
                if sel {
                    let border = if waiting == Some(i as u8) { 0xFFD23F } else { 0x7CF3FF };
                    crate::gfx::draw_bevel_panel(fb, 116, y - 5, 248, 17, 0x172A46, 0x07040C, border, 0x2A4F7A);
                }
                if i >= 4 {
                    draw_text_centered(fb, 240, y, lbl, if sel { 0xFFFFFF } else { 0xB8C6DB }, 1);
                    continue;
                }
                draw_text_shadow(fb, 128, y, lbl, if sel { 0xFFFFFF } else { 0xB8C6DB }, 1);
                let is_wait = waiting == Some(i as u8);
                let (bg, border, txt, tcol) = if is_wait {
                    let pulse = (self.world.tick / 12) % 2 == 0;
                    (0x3D2E14, if pulse { 0xFFF2A6 } else { 0xFFD23F }, "KEY...", 0xFFF2A6)
                } else {
                    (0x164454, if sel { 0x9DEFFF } else { 0x5CEBFF }, self.world.menu.key_bind_labels[i].as_str(), 0xE6FCFF)
                };
                fill_rect(fb, 294, y - 2, 58, 11, bg);
                stroke_rect(fb, 294, y - 2, 58, 11, border);
                draw_text_centered(fb, 323, y, txt, tcol, 1);
            }
            let foot = if waiting.is_some() {
                "Press any key to bind   Esc: Cancel"
            } else {
                "Enter/Click: Rebind   Esc: Back"
            };
            draw_text_centered(fb, 240, 222, foot, 0x9C94B8, 1);
            return;
        }
        let dev = self.world.input.input_device;
        crate::gfx::draw_bevel_panel(fb, 34, 54, 412, 166, 0x0A0816, 0x05030B, 0x7CF3FF, 0x2A4F7A);
        draw_gothic_header(fb, 240, 68, "CONTROLS", 0x9DEFFF, 2, 3);
        if dev.is_gamepad() {
            let (sh_dash, sh_spike, meta_s) = if dev == InputDevice::PlayStation {
                ("R1 / R2", "L1 / L2", "Up: Interact   Share: Map   Options: Pause")
            } else {
                ("RB / RT", "LB / LT", "Up: Interact   View: Map    Menu: Pause")
            };
            draw_text_shadow(fb, 58, 96, "Move / Slope Dive", 0xECFCFF, 1);
            draw_text_shadow(fb, 224, 96, "D-Pad / Stick  (Down: Dive)", 0xECFCFF, 1);

            let rows: &[(i32, &str, FaceBtn, u32, &str)] = &[
                (114, "Jump / Long-Jump", FaceBtn::South, 0x7CF3FF, ""),
                (134, "360 Aim & Launch (2 dmg)", FaceBtn::West, 0x7CF3FF, sh_dash),
                (156, "Frost Spikes (1 side)", FaceBtn::North, 0xFFD23F, sh_spike),
                (178, "Back / Cancel Aim", FaceBtn::East, 0xFF8C9E, ""),
            ];
            for &(ry, label, btn_side, accent, extra) in rows {
                draw_text_shadow(fb, 58, ry, label, accent, 1);
                draw_face_glyph(fb, 232, ry + 4, btn_side, accent, self.world.tick, false);
                if ry == 134 {
                    draw_text_shadow(fb, 246, ry, &format!("Hold / {extra}"), 0xDCE6F7, 1);
                } else if ry == 156 {
                    let mode_word = if self.hold_spikes_enabled() { "Hold" } else { "Toggle" };
                    draw_text_shadow(fb, 246, ry, &format!("{mode_word} / {extra}"), 0xDCE6F7, 1);
                } else if !extra.is_empty() {
                    draw_text_shadow(fb, 246, ry, &format!("Hold / {extra}"), 0xDCE6F7, 1);
                }
            }
            draw_text_shadow(fb, 58, 202, meta_s, 0x9C94B8, 1);
            return;
        }
        let kb_spike = if self.hold_spikes_enabled() {
            "Frost Spikes (1 side)    Hold C / R-Click"
        } else {
            "Frost Spikes (1 side)    Toggle C / R-Click"
        };
        let (move_s, jump_s, tackle_s, launch_s, spike_s, meta_s) = match dev {
            InputDevice::KeyboardMouse => (
                "Move / Slope Dive        Arrows (Hold Down)",
                "Jump / Long-Jump         Z / Space",
                "360 Aim & Launch (2 dmg) Tap/Hold X or L-Click",
                "Cancel Aim-Freeze        Esc / L-Shift / Mid-Click",
                kb_spike,
                "Menus: Wheel / L-Click / R-Click   Map: Tab",
            ),
            InputDevice::Touch | InputDevice::Xbox | InputDevice::PlayStation => (
                "Move / Slope Dive        Floating Stick (Down: Dive)",
                "Jump / Long-Jump         Jump Button",
                "360 Aim & Launch (2 dmg) Hold & Drag DASH (360)",
                "Cancel Aim-Freeze        Back / Circle / B",
                "Frost Spikes (1 side)    Toggle SPIKE Button",
                "Interact: Up    Map: Map    Pause: Menu",
            ),
        };
        draw_text_shadow(fb, 58, 98, move_s, 0xECFCFF, 1);
        draw_text_shadow(fb, 58, 114, jump_s, 0xECFCFF, 1);
        draw_text_shadow(fb, 58, 130, tackle_s, 0x9DEFFF, 1);
        draw_text_shadow(fb, 58, 146, launch_s, 0x7CF3FF, 1);
        draw_text_shadow(fb, 58, 162, spike_s, 0xFFD23F, 1);
        draw_text_shadow(fb, 58, 180, meta_s, 0x9C94B8, 1);
    }

    pub(super) fn draw_settings_overlay(&self, fb: &mut [u32]) {
        fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x05030B, 190);
        crate::gfx::draw_bevel_panel(fb, 102, 26, 276, 218, 0x0B0918, 0x05030B, 0x7CF3FF, 0x2A4F7A);
        draw_gothic_header(fb, 240, 38, "SETTINGS", 0x9DEFFF, 2, 3);
        draw_filigree_divider(fb, 240, 62, 100, 0x4E5A7A);

        let m_step = if !self.audio.music_enabled {
            0
        } else {
            ((self.audio.music_volume * 10.0).round() as i32).clamp(0, 10)
        };
        let s_step = ((self.audio.sfx_volume * 10.0).round() as i32).clamp(0, 10);
        let shake_on = self.screen_shake_enabled();
        let timer_on = self.show_timer_enabled();
        let scan_on = self.scanlines_enabled();
        let fps_on = self.show_fps_enabled();
        let hold_spikes = self.hold_spikes_enabled();
        let gpu_fx_on = self.gpu_fx_enabled();

        let labels = [
            "Music Volume",
            "SFX Volume",
            "Screen Shake",
            "HUD Timer",
            "CRT Scanlines",
            "Show FPS",
            "Spikes Input",
            "GPU Shaders",
            "Back",
        ];
        for (i, &lbl) in labels.iter().enumerate() {
            let sel = i as u8 == self.world.menu.settings_cursor;
            let y = 66 + i as i32 * 16;
            if sel {
                crate::gfx::draw_bevel_panel(fb, 116, y - 4, 248, 14, 0x172A46, 0x07040C, 0x7CF3FF, 0x2A4F7A);
            }
            if i == 8 {
                draw_text_centered(fb, 240, y, lbl, if sel { 0xFFFFFF } else { 0xB8C6DB }, 1);
                continue;
            }
            draw_text_shadow(fb, 128, y, lbl, if sel { 0xFFFFFF } else { 0xB8C6DB }, 1);
            if i == 0 || i == 1 {
                let step = if i == 0 { m_step } else { s_step };
                // Segmented 10-pip pixel slider bar + right-aligned percentage.
                for seg in 0..10i32 {
                    let sx = 248 + seg * 7;
                    let on = seg < step;
                    let col = if on {
                        if sel { 0x9DEFFF } else { 0x5CEBFF }
                    } else {
                        0x212438
                    };
                    fill_rect(fb, sx, y, 5, 7, col);
                    if on {
                        fill_rect(fb, sx, y, 5, 1, 0xE6FCFF);
                    }
                }
                let pct = format!("{:>3}%", step * 10);
                draw_text_shadow(fb, 324, y, &pct, if sel { 0xFFF2A6 } else { 0x9C94B8 }, 1);
            } else if i == 6 {
                let (bg, border, txt, tcol) = if hold_spikes {
                    (0x3D2C14, 0xFFD23F, "HOLD", 0xFFF2A6)
                } else {
                    (0x164454, 0x7CF3FF, "TOGGLE", 0xE6FCFF)
                };
                fill_rect(fb, 298, y - 2, 52, 11, bg);
                stroke_rect(fb, 298, y - 2, 52, 11, border);
                draw_text_centered(fb, 324, y, txt, tcol, 1);
            } else {
                let on = match i {
                    2 => shake_on,
                    3 => timer_on,
                    4 => scan_on,
                    5 => fps_on,
                    _ => gpu_fx_on,
                };
                let (bg, border, txt, tcol) = if on {
                    (0x164454, 0x7CF3FF, "ON", 0xE6FCFF)
                } else {
                    (0x1B1829, 0x4E5368, "OFF", 0x8F94AD)
                };
                fill_rect(fb, 308, y - 2, 42, 11, bg);
                stroke_rect(fb, 308, y - 2, 42, 11, border);
                draw_text_centered(fb, 329, y, txt, tcol, 1);
            }
        }
        draw_text_centered(fb, 240, 226, "Arrows / Click: Adjust   Esc / B: Back", 0x9C94B8, 1);
    }

    pub(super) fn render_pause_menu(&self, fb: &mut [u32]) {
        fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x06040D, 208);
        if self.world.menu.show_controls {
            self.draw_controls_overlay(fb);
            let dev = self.world.input.input_device;
            if !self.world.menu.rebind_supported || dev.is_gamepad() {
                if dev.is_gamepad() {
                    draw_glyph_row_centered(
                        fb,
                        240,
                        226,
                        &[
                            GlyphPart::Btn(FaceBtn::East, 0xFF8C9E),
                            GlyphPart::Gap(4),
                            GlyphPart::Text("Back"),
                        ],
                        0x9C94B8,
                        self.world.tick,
                    );
                } else {
                    let back_hint = if dev == InputDevice::KeyboardMouse {
                        "Click / X / R-Click: Back".to_string()
                    } else {
                        format!("{}: Back", dev.back())
                    };
                    draw_text_centered(fb, 240, 224, &back_hint, 0x9C94B8, 1);
                }
            }
            return;
        }
        if self.world.menu.show_settings {
            self.draw_settings_overlay(fb);
            return;
        }
        crate::gfx::draw_bevel_panel(fb, 134, 30, 212, 210, 0x0B0918, 0x05030B, 0x7CF3FF, 0x2A4F7A);
        draw_gothic_header(fb, 240, 42, "PAUSED", 0x9DEFFF, 2, 3);
        let room = &self.world.rooms[self.world.cur_room];
        draw_text_centered(fb, 240, 64, room.name, 0x7CF3FF, 1);
        let items = [
            "Resume",
            "World Map",
            "Powers & Status",
            "Settings",
            "Controls",
            "Title Screen",
        ];
        for (i, &lbl) in items.iter().enumerate() {
            let sel = i as u8 == self.world.menu.pause_cursor;
            let y = 84 + i as i32 * 17;
            if sel {
                crate::gfx::draw_bevel_panel(fb, 148, y - 3, 184, 14, 0x172A46, 0x07040C, 0x7CF3FF, 0x2A4F7A);
            }
            draw_text_centered(fb, 240, y, lbl, if sel { 0xFFFFFF } else { 0xB8C6DB }, 1);
        }
        let dev = self.world.input.input_device;
        if dev.is_gamepad() {
            draw_glyph_row_centered(
                fb,
                240,
                215,
                &[
                    GlyphPart::Btn(FaceBtn::East, 0xFF8C9E),
                    GlyphPart::Gap(3),
                    GlyphPart::Text("Back"),
                    GlyphPart::Gap(9),
                    GlyphPart::Text(&format!("{} Map", dev.map())),
                    GlyphPart::Gap(9),
                    GlyphPart::Btn(FaceBtn::South, 0x7CF3FF),
                    GlyphPart::Gap(3),
                    GlyphPart::Text("OK"),
                ],
                0x9C94B8,
                self.world.tick,
            );
        } else {
            let footer = if dev == InputDevice::KeyboardMouse {
                "X/R-Click Back  Tab Map  Z Select".to_string()
            } else {
                format!("{} Back   {} Map   {} Confirm", dev.back(), dev.map(), dev.confirm())
            };
            draw_text_centered(fb, 240, 216, &footer, 0x9C94B8, 1);
        }
    }

    pub(super) fn render_stats_view(&self, fb: &mut [u32]) {
        fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x06040D, 232);
        crate::gfx::draw_bevel_panel(fb, 34, 22, 412, 226, 0x0B0918, 0x05030B, 0x7CF3FF, 0x2A4F7A);
        draw_gothic_header(fb, 240, 32, "STATUS", 0x9DEFFF, 1, 3);
        let secs = self.world.run_ticks / 60;
        draw_text_centered(
            fb,
            240,
            54,
            &format!(
                "HP {}/{}   Armor {}   Gates {}/2   {}:{:02}",
                self.world.player.hp, self.world.progress.stats.max_hp, self.world.player.soul_hp, (self.world.progress.gates_open & 0b11).count_ones(), secs / 60, secs % 60
            ),
            0xFFE26A,
            1,
        );
        if self.world.progress.items.is_empty() {
            draw_text_centered(fb, 240, 124, "No Ice Cube Powers yet.", 0x8F88A8, 1);
        } else {
            for (i, &it) in self.world.progress.items.iter().take(8).enumerate() {
                let y = 76 + i as i32 * 18;
                draw_item_icon(fb, 48, y - 1, it);
                draw_text_shadow(fb, 66, y, it.name(), it.color(), 1);
                draw_text_shadow(fb, 206, y, it.desc(), 0xC8D4E8, 1);
            }
        }
        let dev = self.world.input.input_device;
        if dev.is_gamepad() {
            draw_glyph_row_centered(
                fb,
                240,
                231,
                &[
                    GlyphPart::Btn(FaceBtn::East, 0xFF8C9E),
                    GlyphPart::Gap(4),
                    GlyphPart::Text("Back"),
                    GlyphPart::Gap(14),
                    GlyphPart::Text(&format!("{} Map", dev.map())),
                ],
                0x9C94B8,
                self.world.tick,
            );
        } else {
            let footer = if dev == InputDevice::KeyboardMouse {
                "X/R-Click Back   Tab Map".to_string()
            } else {
                format!("{}/{} Back   {} Map", dev.back(), dev.pause(), dev.map())
            };
            draw_text_centered(fb, 240, 232, &footer, 0x9C94B8, 1);
        }
    }
}
