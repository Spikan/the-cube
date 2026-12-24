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
use crate::sprites::{draw_ash_husk, draw_ashton, draw_tarnished_bell, draw_the_cube};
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
                // Cut 4 (4s): Tarnished Bells close-up rising rapidly toward the summit!
                let pan_y = (240 - local) as f32 * 0.65;
                let b = floor_biome(2);
                draw_biome_backdrop(fb, 4, b, RoomKind::Combat, self.world.tick, local as f32 * 0.25, pan_y, 0, 0);
                let bell_y = (166 - local / 3).clamp(62, 166);
                draw_tarnished_bell(fb, 126, bell_y, 14, 0, self.world.tick);
                draw_tarnished_bell(fb, 354, bell_y + 14, 14, 0, self.world.tick + 19);
                draw_tarnished_bell(fb, 240, (bell_y - 26).max(46), 12, 0, self.world.tick + 9);
            }
            4 => {
                // Cut 5 (5s): Summit Reveal — moonlit parapet + The Cube slams right on 0:12.0!
                let pan_y = (120 - local).max(0) as f32 * 0.22;
                let b = floor_biome(1);
                draw_biome_backdrop(fb, 0, b, RoomKind::Start, self.world.tick, 0.0, pan_y, 0, 0);
                for m in 0..28u32 {
                    let speed = 1 + (m % 2);
                    let my = ((self.world.tick * speed + m * 29) % (SCREEN_H as u32 + 12)) as i32 - 6;
                    let mx = (((m * 59 + 13) as i32 - (self.world.tick as i32 * speed as i32) / 2)
                        .rem_euclid(SCREEN_W as i32 + 16))
                        - 8;
                    put_px(fb, mx, my, if m % 3 == 0 { 0xEAF8FF } else { 0x8CDFFF });
                }
                fill_rect(fb, 0, 198, SCREEN_W as i32, 72, 0x110B1A);
                fill_rect(fb, 0, 198, SCREEN_W as i32, 3, 0xE6F8FF);
                fill_rect(fb, 0, 201, SCREEN_W as i32, 2, 0x5C4D7D);
                let squash = if local < 14 {
                    -0.38 * (1.0 - local as f32 / 14.0)
                } else {
                    0.0
                };
                let glint = if local < 14 || (local / 22) % 2 == 0 { 10 } else { 0 };
                if local < 26 {
                    let r = 10 + local * 3;
                    draw_ring(fb, 240, 196, r, 1, 0x9DEFFF, (195 - local * 7).max(0) as u32);
                }
                draw_the_cube(
                    fb, 240, 198, true, true, false, false, false, false,
                    SpikeFace::Right, false, squash, glint, self.world.tick,
                );
            }
            _ => {
                // Cut 6 (5s): High Spire Overlook — Clockwork Keep silhouette, Cube & Ashton standoff!
                let pan_x = local as f32 * 0.25;
                let b = floor_biome(5);
                draw_biome_backdrop(fb, 9, b, RoomKind::Treasure, self.world.tick, pan_x, 0.0, 0, 0);
                fill_rect(fb, 0, 198, SCREEN_W as i32, 72, 0x110B1A);
                fill_rect(fb, 0, 198, SCREEN_W as i32, 3, 0xD8EAFF);
                fill_rect(fb, 0, 201, SCREEN_W as i32, 2, 0x4E4A75);
                draw_the_cube(
                    fb, 168, 198, true, true, false, false, false, false,
                    SpikeFace::Right, false, 0.0, if (local / 18) % 2 == 0 { 8 } else { 0 }, self.world.tick,
                );
                crate::sprites::draw_ashton(fb, 316, 198, false, self.world.tick);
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

    /// Short 9-second live-rendered 3-beat animated dash tutorial shown on New Game!
    #[allow(dead_code)]
    pub(super) fn render_dash_tutorial(&self, fb: &mut [u32]) {
        let t = self.world.menu.tutorial_tick as i32;
        let phase = (t / 180).clamp(0, 2);
        let f = t % 180; // frame within current 3-second beat

        // Twilight Belfry backdrop
        let b = floor_biome(2);
        draw_biome_backdrop(fb, 0, b, RoomKind::Start, self.world.tick, 0.0, 0.0, 0, 0);
        // Clean solid stone demo floor (y = 200..270)
        fill_rect(fb, 0, 200, SCREEN_W as i32, 70, 0x15121F);
        fill_rect(fb, 0, 200, SCREEN_W as i32, 3, b.stone_hi);
        fill_rect(fb, 0, 200, SCREEN_W as i32, 1, 0xA8C0E0);

        let dev = self.world.input.input_device;
        // Clean top header + step label (no heavy filigree clutter)
        let (title, hint, key_lbl, key_active) = match phase {
            0 => (
                "ICE TACKLE",
                dev.tutorial_tap_hint(),
                dev.tutorial_tap_chip(),
                (38..54).contains(&f),
            ),
            1 => (
                "AIMED LAUNCH",
                dev.tutorial_hold_hint(),
                dev.tutorial_hold_chip(),
                (26..92).contains(&f),
            ),
            _ => (
                "ICE-SKATE",
                dev.tutorial_skate_hint(),
                dev.tutorial_skate_chip(),
                (18..28).contains(&f) || (34..48).contains(&f),
            ),
        };

        fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, 54, 0x090711, 200);
        draw_text_centered(fb, 240, 12, title, 0xE6FCFF, 2);
        draw_text_centered(fb, 240, 34, hint, 0x9CB4CC, 1);

        // Animated miniature keycap chip OR flashing 4-button blank diamond (top-left of stage)
        let kx = 36;
        let ky = 68;
        if dev.is_gamepad() && phase < 2 {
            fill_rect(fb, kx, ky, 48, 30, 0x161224);
            stroke_rect(fb, kx, ky, 48, 30, if key_active { 0x9DEFFF } else { 0x4E4769 });
            draw_face_glyph(
                fb,
                kx + 24,
                ky + 15,
                FaceBtn::West,
                if key_active { 0x7CF3FF } else { 0x4F7D96 },
                self.world.tick,
                true,
            );
            draw_text_centered(
                fb,
                kx + 24,
                ky + 34,
                if phase == 0 { "TAP" } else { "HOLD" },
                if key_active { 0xFFFFFF } else { 0x9C94B8 },
                1,
            );
        } else {
            let kw = 58;
            fill_rect(fb, kx, ky + if key_active { 1 } else { 0 }, kw, 18, if key_active { 0x3A6E8C } else { 0x1D1A2B });
            stroke_rect(fb, kx, ky + if key_active { 1 } else { 0 }, kw, 18, if key_active { 0x9DEFFF } else { 0x4E4769 });
            draw_text_centered(fb, kx + kw / 2, ky + 5 + if key_active { 1 } else { 0 }, key_lbl, if key_active { 0xFFFFFF } else { 0x9C94B8 }, 1);
        }

        match phase {
            0 => {
                // Beat 1: Quick-Tap Ice Tackle smashing an Ash Husk!
                let (cx, sliding, husk_alive) = if f < 40 {
                    (130, false, true)
                } else if f < 78 {
                    let p = (f - 40) as f32 / 38.0;
                    (130 + (p * 170.0) as i32, true, p < 0.72)
                } else {
                    (300, false, false)
                };
                if husk_alive {
                    draw_ash_husk(fb, 260, 200, false, false, self.world.tick);
                } else if (68..96).contains(&f) {
                    let r = (f - 68) / 2 + 4;
                    draw_ring(fb, 260, 192, r, 2, 0x9DEFFF, 220 - ((f - 68) as u32 * 7));
                    draw_text_centered(fb, 260, 174 - (f - 68) / 3, "1", 0x9DEFFF, 1);
                }
                draw_the_cube(fb, cx, 200, true, true, false, sliding, false, false, SpikeFace::Right, false, if sliding { -0.22 } else { 0.0 }, if sliding { 8 } else { 0 }, self.world.tick);
            }
            1 => {
                // Beat 2: Hold to Bullet-Time Aim -> launch off ground -> ring Tarnished Bell!
                fill_rect(fb, 316, 138, 128, 7, 0x161224);
                fill_rect(fb, 318, 139, 124, 3, b.plat_top);
                let bell_flash = if (112..132).contains(&f) { 10 } else { 0 };
                draw_tarnished_bell(fb, 268, 108, 12, bell_flash, self.world.tick);

                if (26..92).contains(&f) {
                    fill_rect_alpha(fb, 0, 54, SCREEN_W as i32, 146, 0x06081A, 125);
                    draw_tarnished_bell(fb, 268, 108, 12, 0, self.world.tick);
                    // Sweeping dotted aim arc up toward the bell
                    for i in 1..=9i32 {
                        let u = i as f32 / 9.0;
                        let px = 128.0 + u * 136.0;
                        let py = 186.0 - u * 78.0 - (1.0 - (2.0 * u - 1.0).powi(2)) * 12.0;
                        fill_circle_alpha(fb, px as i32, py as i32, 2, 0x9DEFFF, 225);
                    }
                    draw_ring(fb, 268, 108, 16, 1, 0xFFD23F, 220);
                    draw_the_cube(fb, 128, 200, true, true, false, true, true, false, SpikeFace::Right, false, -0.25, 8, self.world.tick);
                } else if f < 26 {
                    draw_the_cube(fb, 128, 200, true, true, false, false, false, false, SpikeFace::Right, false, 0.0, 0, self.world.tick);
                } else if f < 118 {
                    let u = ((f - 92) as f32 / 26.0).clamp(0.0, 1.0);
                    let cx = 128 + (u * 138.0) as i32;
                    let cy = 200 - (u * 90.0) as i32;
                    draw_the_cube(fb, cx, cy, true, false, false, true, true, false, SpikeFace::Right, false, -0.2, 6, self.world.tick);
                } else {
                    let u = ((f - 118) as f32 / 34.0).clamp(0.0, 1.0);
                    let cx = 266 + (u * 102.0) as i32;
                    let cy = 110 + (u * 28.0) as i32;
                    draw_the_cube(fb, cx, cy, true, u >= 0.99, false, u < 0.7, true, false, SpikeFace::Right, false, 0.0, 0, self.world.tick);
                }
            }
            _ => {
                // Beat 3: Hold-to-Slick glide across a gap preserving momentum!
                fill_rect(fb, 200, 200, 96, 10, 0x0A0812);
                for sx in (206..290).step_by(8) {
                    fill_triangle(fb, sx, 209, sx + 6, 209, sx + 3, 200, 0x8F9BB3);
                }
                let (cx, cy, skating, on_g) = if f < 36 {
                    (92, 200, false, true)
                } else if f < 74 {
                    let p = (f - 36) as f32 / 38.0;
                    (92 + (p * 102.0) as i32, 200, true, true)
                } else if f < 130 {
                    let p = (f - 74) as f32 / 56.0;
                    let arc = (p * std::f32::consts::PI).sin() * 48.0;
                    (194 + (p * 156.0) as i32, 200 - arc as i32, true, false)
                } else {
                    (350 + ((f - 130).min(30)), 200, f < 156, true)
                };
                draw_the_cube(fb, cx, cy, true, on_g, skating, false, false, false, SpikeFace::Right, false, if !on_g { 0.14 } else { 0.0 }, 0, self.world.tick);
            }
        }

        // Bottom 3-dot progress bar + understated start prompt
        for i in 0..3 {
            let active = i == phase;
            fill_rect(fb, 214 + i * 20, 232, 12, 3, if active { 0x7CF3FF } else { 0x35314A });
        }
        if dev.is_gamepad() {
            draw_glyph_row_centered(
                fb,
                240,
                245,
                &[
                    GlyphPart::Btn(FaceBtn::South, 0x7CF3FF),
                    GlyphPart::Gap(4),
                    GlyphPart::Text("to begin"),
                ],
                0x9C94B8,
                self.world.tick,
            );
        } else {
            draw_text_centered(fb, 240, 246, self.world.input.input_device.tutorial_begin_prompt(), 0x9C94B8, 1);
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
                if !self.sprites.blit_bottom_center(SpriteKey::Ashton, fb, 382, 224, true, false) {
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
        radial_glow(fb, 112, 62 + logo_bob, 74 + pulse / 2, 0x5CEBFF, 28 + pulse.max(0) as u32);
        draw_gothic_header(fb, 114, 34 + logo_bob, "THE", 0x0A1024, 2, 6);
        draw_gothic_header(fb, 112, 32 + logo_bob, "THE", 0x9DEFFF, 2, 6);
        draw_gothic_header(fb, 115, 61 + logo_bob, "CUBE", 0x09142B, 4, 6);
        draw_gothic_header(fb, 112, 59 + logo_bob, "CUBE", 0x5CEBFF, 4, 6);
        draw_gothic_header(fb, 112, 57 + logo_bob, "CUBE", 0xFFFFFF, 4, 6);
        draw_filigree_divider(fb, 112, 98, 84, 0x7CF3FF);
        draw_text_centered(fb, 112, 108, "The Ashen Belfry", 0xE8C89B, 1);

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
                (132, "Dash / Tackle (1 dmg)", FaceBtn::West, 0x9DEFFF, sh_dash),
                (150, "Aimed Launch (2 dmg)", FaceBtn::West, 0x7CF3FF, sh_dash),
                (168, "Frost Spikes (1 side)", FaceBtn::North, 0xFFD23F, sh_spike),
                (186, "Back / Cancel Aim", FaceBtn::East, 0xFF8C9E, ""),
            ];
            for &(ry, label, btn_side, accent, extra) in rows {
                draw_text_shadow(fb, 58, ry, label, accent, 1);
                draw_face_glyph(fb, 232, ry + 4, btn_side, accent, self.world.tick, false);
                if ry == 132 {
                    draw_text_shadow(fb, 246, ry, &format!("Tap  /  {extra}"), 0xDCE6F7, 1);
                } else if ry == 150 {
                    draw_text_shadow(fb, 246, ry, &format!("Hold /  {extra}"), 0xDCE6F7, 1);
                } else if !extra.is_empty() {
                    draw_text_shadow(fb, 246, ry, &format!("Hold /  {extra}"), 0xDCE6F7, 1);
                }
            }
            draw_text_shadow(fb, 58, 202, meta_s, 0x9C94B8, 1);
            return;
        }
        let (move_s, jump_s, tackle_s, launch_s, spike_s, meta_s) = match dev {
            InputDevice::KeyboardMouse => (
                "Move / Slope Dive        Arrows (Hold Down)",
                "Jump / Long-Jump         Z / Space",
                "Dash / Tackle (1 dmg)    Tap X / L-Click",
                "Aimed Launch (2 dmg)     Hold X / L-Click (aim)",
                "Frost Spikes (1 side)    Hold C / R-Click",
                "Menus: Wheel / L-Click / R-Click   Map: Tab",
            ),
            InputDevice::Touch | InputDevice::Xbox | InputDevice::PlayStation => (
                "Move / Slope Dive        Floating Stick (Down: Dive)",
                "Jump / Long-Jump         Jump Button",
                "Dash / Tackle (1 dmg)    Tap DASH Button",
                "Aimed Launch (2 dmg)     Hold & Drag DASH (360)",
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

        let labels = [
            "Music Volume",
            "SFX Volume",
            "Screen Shake",
            "HUD Timer",
            "CRT Scanlines",
            "Show FPS",
            "Back",
        ];
        for (i, &lbl) in labels.iter().enumerate() {
            let sel = i as u8 == self.world.menu.settings_cursor;
            let y = 74 + i as i32 * 19;
            if sel {
                crate::gfx::draw_bevel_panel(fb, 116, y - 4, 248, 16, 0x172A46, 0x07040C, 0x7CF3FF, 0x2A4F7A);
            }
            if i == 6 {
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
            } else {
                let on = match i {
                    2 => shake_on,
                    3 => timer_on,
                    4 => scan_on,
                    _ => fps_on,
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
        draw_text_centered(fb, 240, 222, "Arrows / Click: Adjust   Esc / B: Back", 0x9C94B8, 1);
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
