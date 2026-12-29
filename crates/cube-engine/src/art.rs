//! Cohesive 16-bit/32-bit Moody Twilight Gothic pixel-art environments (`480×270`):
//! *Blasphemous* / *Castlevania: Symphony of the Night* slate-blue, plum stone, warm amber
//! lantern pools, lancet stained-glass windows, and hand-shaded running-bond pixel masonry.

use crate::font::{fill_rect, fill_rect_alpha, put_px, SCREEN_H, SCREEN_W};
use crate::gfx::{
    draw_godray, draw_ring, fill_circle, fill_circle_alpha, fill_ellipse_alpha, fill_triangle,
    radial_glow,
};
use crate::rooms::{Biome, RoomKind, RoomTile, TILE};
use crate::world::WorldRoom;

#[inline]
fn tile_hash(x: i32, y: i32, seed: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(374_761_393)
        ^ (y as u32).wrapping_mul(668_265_263)
        ^ seed.wrapping_mul(2_246_822_519);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^ (h >> 16)
}

#[inline]
fn tint(col: u32, delta: i32) -> u32 {
    let r = (((col >> 16) & 0xFF) as i32 + delta).clamp(0, 255) as u32;
    let g = (((col >> 8) & 0xFF) as i32 + delta).clamp(0, 255) as u32;
    let b = ((col & 0xFF) as i32 + delta).clamp(0, 255) as u32;
    (r << 16) | (g << 8) | b
}

/// Draw a pointed gothic lancet arch window silhouette on the pixel grid.
fn draw_lancet(fb: &mut [u32], cx: i32, top_y: i32, hw: i32, h: i32, col: u32, alpha: u32) {
    let arch_h = hw + hw / 2;
    for row in 0..h {
        let py = top_y + row;
        if !(0..SCREEN_H as i32).contains(&py) {
            continue;
        }
        let span = if row < arch_h {
            let t = row as f32 / arch_h.max(1) as f32;
            (hw as f32 * t.sqrt()).round() as i32
        } else {
            hw
        };
        if alpha >= 256 {
            fill_rect(fb, cx - span, py, span * 2, 1, col);
        } else {
            fill_rect_alpha(fb, cx - span, py, span * 2, 1, col, alpha);
        }
    }
}

/// Draw a swaying tattered gothic banner hanging from `top_y`.
fn draw_banner(fb: &mut [u32], cx: i32, top_y: i32, h: i32, col: u32, trim: u32, tick: u32, seed: u32) {
    fill_rect(fb, cx - 10, top_y - 2, 20, 3, 0x4A455C);
    fill_rect(fb, cx - 11, top_y - 3, 2, 5, 0x8F8466);
    fill_rect(fb, cx + 9, top_y - 3, 2, 5, 0x8F8466);
    for r in 0..h {
        let sway = (((tick as f32 * 0.035 + seed as f32 * 1.9 + r as f32 * 0.08).sin()) * (r as f32 / 34.0))
            .round() as i32;
        let hw = if r < h - 10 { 7 } else { ((h - r) * 7 / 10).max(1) };
        let py = top_y + r;
        fill_rect_alpha(fb, cx - hw + sway, py, hw * 2, 1, col, 210);
        if r < h - 10 {
            put_px(fb, cx - hw + sway, py, trim);
            put_px(fb, cx + hw - 1 + sway, py, trim);
        }
        if r == h / 3 || r == h / 3 + 1 {
            fill_rect_alpha(fb, cx - 3 + sway, py, 6, 1, trim, 175);
        }
    }
}

/// Draw a glowing circular rose window with leaded spokes.
fn draw_rose_window(fb: &mut [u32], cx: i32, cy: i32, r: i32, frame_c: u32, glass_c: u32, hi_c: u32) {
    radial_glow(fb, cx, cy, r + 32, glass_c, 48);
    fill_circle(fb, cx, cy, r + 3, frame_c);
    fill_circle_alpha(fb, cx, cy, r, glass_c, 195);
    fill_circle_alpha(fb, cx, cy, r - 6, hi_c, 140);
    // Leaded stone cross & diagonal spokes
    fill_rect(fb, cx - 1, cy - r, 2, r * 2, frame_c);
    fill_rect(fb, cx - r, cy - 1, r * 2, 2, frame_c);
    for d in -r + 4..=r - 4 {
        let p = (d as f32 * 0.707).round() as i32;
        put_px(fb, cx + p, cy + p, frame_c);
        put_px(fb, cx + p, cy - p, frame_c);
    }
    draw_ring(fb, cx, cy, r, 2, frame_c, 255);
    draw_ring(fb, cx, cy, r / 2, 2, frame_c, 235);
    fill_circle(fb, cx, cy, 4, hi_c);
}

/// Rich twilight gothic parallax backdrop for each of Act I's 5 zones (`480×270`).
#[allow(clippy::too_many_arguments)]
pub fn draw_biome_backdrop(
    fb: &mut [u32],
    room_id: usize,
    b: Biome,
    kind: RoomKind,
    tick: u32,
    cam_x: f32,
    cam_y: f32,
    sx_off: i32,
    sy_off: i32,
) {
    let par = -((cam_x * 0.18).round() as i32) + sx_off;
    let par_far = -((cam_x * 0.08).round() as i32) + sx_off;
    let par_y = -((cam_y * 0.12).round() as i32) + sy_off;

    // 1. Bold 16-bit banded twilight sky with ordered checkerboard dither transitions
    let sky_bands: &[u32] = match (kind, b.id) {
        (RoomKind::Boss, _) => &[0x260D1C, 0x361322, 0x4A1A26, 0x5E2429, 0x6E322C],
        (_, 0) => &[0x0B152C, 0x101E3B, 0x17294C, 0x20355E, 0x2C4570], // Frost Threshold
        (_, 1) => &[0x141026, 0x1D1635, 0x281D46, 0x342454, 0x432C5E], // Ashen Belfry (plum twilight)
        (_, 2) => &[0x0E141E, 0x141C29, 0x1A2535, 0x223042, 0x2B3B4E], // Sunken Undercroft
        (_, 3) => &[0x200E16, 0x2E121B, 0x3E1820, 0x502023, 0x622B24], // The First Kiln
        _ => &[0x0C132D, 0x121C3F, 0x192552, 0x223065, 0x2E3F76],      // High Spire Overlook
    };
    crate::gfx::draw_banded_dither_sky(fb, sky_bands, 10);

    // 2. Hand-shaded subtle background ashlar masonry courses (interior zones; R13 is an open-air chasm overlook)
    if matches!(b.id, 1..=3) && room_id != 13 {
        let brick_hi = match b.id {
            1 => 0x2F2747,
            2 => 0x242D3B,
            _ => 0x3D1F26,
        };
        for row in 1..16i32 {
            let y = (row * 16 + par_y).rem_euclid(SCREEN_H as i32);
            fill_rect_alpha(fb, 0, y, SCREEN_W as i32, 1, 0x090712, 42);
            let x_shift = if row % 2 == 0 { 0 } else { 16 };
            for col_x in (0..SCREEN_W as i32 + 32).step_by(32) {
                let x = col_x + x_shift + (par_far % 32) - 16;
                fill_rect_alpha(fb, x, y, 1, 16, 0x090712, 36);
                let h = tile_hash(col_x / 32 - par_far.div_euclid(32), row, b.id as u32 + 9);
                if h % 4 == 0 {
                    fill_rect_alpha(fb, x + 2, y + 2, 28, 12, brick_hi, 46);
                    fill_rect_alpha(fb, x + 2, y + 2, 28, 1, tint(brick_hi, 16), 38);
                }
            }
        }
    }

    // 3. Zone-specific 16-bit twilight gothic architecture
    match b.id {
        0 => {
            // Frost Threshold: glowing winter moon, layered snowy peaks & crumbling spires
            let mx = 354 + par_far;
            radial_glow(fb, mx, 72 + sy_off, 74, 0x7CE3FF, 42);
            fill_circle(fb, mx, 72 + sy_off, 23, 0xEAF8FF);
            fill_circle(fb, mx - 6, 67 + sy_off, 5, 0xC4DFED);
            fill_circle(fb, mx + 8, 79 + sy_off, 4, 0xC4DFED);
            // Distant cathedral belfry silhouettes behind the moonlit ridge for immediate abbey framing
            for &(sx_b, sh_b, sw_b) in &[(118, 86, 26), (354, 62, 22)] {
                let sx = sx_b + par_far;
                fill_rect_alpha(fb, sx - sw_b / 2, 168 - sh_b + sy_off, sw_b, sh_b + 30, 0x16223B, 215);
                fill_triangle(
                    fb,
                    sx - sw_b / 2 - 2,
                    168 - sh_b + sy_off,
                    sx + sw_b / 2 + 2,
                    168 - sh_b + sy_off,
                    sx,
                    168 - sh_b - 28 + sy_off,
                    0x16223B,
                );
                // Tiny moonlit lancet slit on the distant abbey tower
                draw_lancet(fb, sx, 168 - sh_b + 14 + sy_off, 3, 18, 0x7CE3FF, 95);
            }
            // Layered twilight snowy mountain silhouettes (far haze + deep foreground ridge)
            for x in 0..SCREEN_W as i32 {
                let xf = (x - par_far) as f32;
                let h_far = 148 + ((xf * 0.015).sin() * 22.0) as i32 + ((xf * 0.037).cos() * 8.0) as i32;
                fill_rect(fb, x, h_far + sy_off, 1, SCREEN_H as i32 - h_far, 0x1A2540);
                let h_near = 178 + ((xf * 0.023 + 1.2).sin() * 14.0) as i32 + ((xf * 0.052).cos() * 5.0) as i32;
                fill_rect(fb, x, h_near + sy_off, 1, SCREEN_H as i32 - h_near, 0x0F1526);
                put_px(fb, x, h_near + sy_off, 0x3D567A);
            }
            // Distant snow-dusted alpine pine silhouettes along the winter ridge (`R15` & `R00`)
            for i in 0..9i32 {
                let px_t = ((i * 64 + par_far / 2 + 12) % (SCREEN_W as i32 + 64)) - 24;
                let h_pine = 28 + ((i * 19) % 22);
                let base_y = 208 + sy_off;
                for tier in 0..3i32 {
                    let tw = 12 - tier * 3;
                    let ty = base_y - h_pine / 2 - tier * 8;
                    for row in 0..10i32 {
                        let hw = (row * tw) / 10;
                        fill_rect_alpha(fb, px_t - hw, ty + row, hw * 2 + 1, 1, 0x101A2E, 175);
                        if row == 1 || row == 2 {
                            fill_rect_alpha(fb, px_t - hw, ty + row, (hw + 1).min(4), 1, 0x89B8D8, 95);
                        }
                    }
                }
                fill_rect_alpha(fb, px_t - 1, base_y - h_pine / 2 + 9, 3, h_pine / 2 + 6, 0x0C1322, 185);
            }
            // Soft drifting alpine twilight mist band separating far mountains from ruined piers
            for m in 0..5i32 {
                let mx = ((m * 116 + (tick as i32 / 5)) % (SCREEN_W as i32 + 120)) - 60;
                fill_ellipse_alpha(fb, mx, 194 + sy_off, 72, 13, 0x52759E, 36);
            }
            for &bx in &[96, 256, 412] {
                let x = bx + par;
                fill_rect_alpha(fb, x - 14, 118 + sy_off, 28, 122, 0x12182B, 225);
                fill_rect_alpha(fb, x - 16, 116 + sy_off, 32, 3, 0x4E6A8F, 190);
                // Carved gothic niche recess & snow cap along ruined stone pier
                draw_lancet(fb, x, 132 + sy_off, 6, 28, 0x0B101F, 195);
                fill_rect_alpha(fb, x - 16, 115 + sy_off, 32, 2, 0xD8F2FF, 165);
            }
            for s in 0..32u32 {
                let sx = ((s * 67 + 13 + (tick / 2)) % (SCREEN_W as u32)) as i32;
                let sy = ((s * 43 + tick) % (SCREEN_H as u32 - 24)) as i32 + 8;
                let sway = ((tick as f32 * 0.04 + s as f32).sin() * 4.0) as i32;
                put_px(fb, sx + sway, sy, if s % 3 == 0 { 0xFFFFFF } else { 0xB8F0FF });
            }
        }
        1 => {
            // The Ashen Belfry: distinct per-room gothic interiors!
            if kind == RoomKind::Shop {
                // Cozy Candle Nook: warm timber alcove, apothecary shelves & draped cloth
                radial_glow(fb, 256 + par_far, 152 + sy_off, 145, 0xFF9F43, 40);
                // Timber wainscot backing behind merchant & pedestals
                for sx in (152..410).step_by(32) {
                    fill_rect_alpha(fb, sx + par, 128 + sy_off, 28, 112, 0x261A28, 220);
                    fill_rect_alpha(fb, sx + par, 128 + sy_off, 28, 2, 0x5C4050, 210);
                }
                // Apothecary wall shelves with tiny glowing vials
                for &(sh_y, seed) in &[(138, 1u32), (168, 2u32)] {
                    fill_rect(fb, 184 + par, sh_y + sy_off, 200, 3, 0x4A313D);
                    for i in 0..7i32 {
                        let bx = 196 + i * 26 + par;
                        let h = tile_hash(i, sh_y, seed);
                        let vcol = match h % 4 {
                            0 => 0x7CF3FF,
                            1 => 0xFFB042,
                            2 => 0xC47AFF,
                            _ => 0x72E89B,
                        };
                        fill_rect(fb, bx, sh_y - 8 + sy_off, 5, 8, 0x1A1320);
                        fill_rect_alpha(fb, bx + 1, sh_y - 5 + sy_off, 3, 4, vcol, 215);
                    }
                }
                draw_banner(fb, 108 + par, 78 + sy_off, 68, 0x5A2338, 0xC99E52, tick, 4);
            } else if room_id == 12 {
                // R12 The Bell Foundry: massive half-cast cracked bronze bells over a frozen quenching pool!
                for &sx in &[112, 240, 368] {
                    let x = sx + par;
                    draw_lancet(fb, x, 16 + sy_off, 18, 52, 0x120F21, 240);
                    draw_lancet(fb, x, 20 + sy_off, 14, 46, 0x3D628F, 180);
                    draw_godray(fb, x, 64 + sy_off, 18, 58, 164, 24, 0x9CD8FF, 34);
                }
                // Heavy iron foundry gantry beam + vertical hoist chains
                fill_rect_alpha(fb, 0, 34 + sy_off, SCREEN_W as i32, 7, 0x241B30, 225);
                fill_rect_alpha(fb, 0, 34 + sy_off, SCREEN_W as i32, 1, 0x5B4E73, 175);
                fill_rect_alpha(fb, 0, 41 + sy_off, SCREEN_W as i32, 1, 0x130E1C, 190);
                // Stepped parabolic pixel-art silhouettes for massive half-cast cracked bronze bells
                for &(bx_base, by_base, scale) in &[(116, 118, 22), (244, 102, 28), (374, 124, 20)] {
                    let bx = bx_base + par_far;
                    let by = by_base + sy_off;
                    for link in (41..(by - scale - 6).max(41)).step_by(7) {
                        fill_rect(fb, bx - 1, link, 3, 4, if (link / 7) % 2 == 0 { 0x5A5170 } else { 0x2A2238 });
                    }
                    // Crown yoke + bolted iron head-stock
                    fill_rect_alpha(fb, bx - scale / 2, by - scale - 6, scale, 5, 0x3A2E38, 235);
                    fill_rect_alpha(fb, bx - scale / 2, by - scale - 6, scale, 1, 0x6E5B66, 180);
                    // Parabolic flared bronze bell body (row-by-row curved profile!)
                    let bell_h = (scale * 3) / 2 + 8;
                    for row in 0..bell_h {
                        let t = row as f32 / bell_h as f32;
                        let hw = if t < 0.22 {
                            // Rounded shoulder crown
                            let u = t / 0.22;
                            ((scale as f32 * 0.42) + (scale as f32 * 0.46) * u.sqrt()).round() as i32
                        } else if t < 0.78 {
                            // Graceful concave waist flaring outward
                            let u = (t - 0.22) / 0.56;
                            ((scale as f32 * 0.88) + (scale as f32 * 0.28) * (u * u)).round() as i32
                        } else {
                            // Thick sound-bow lip flare
                            let u = (t - 0.78) / 0.22;
                            ((scale as f32 * 1.16) + (scale as f32 * 0.24) * u).round() as i32
                        };
                        let py = by - scale - 1 + row;
                        let body_col = if t > 0.86 { 0x3E3240 } else if t > 0.76 { 0x322838 } else { 0x281F30 };
                        fill_rect_alpha(fb, bx - hw, py, hw * 2, 1, body_col, 145);
                        // Atmospheric specular bronze highlight along left curve
                        if hw > 6 {
                            let hi_w = (hw / 4).clamp(2, 5);
                            fill_rect_alpha(fb, bx - hw + 2, py, hi_w, 1, 0x5B4D5C, 65);
                        }
                        // Dark rim shading on right edge
                        fill_rect_alpha(fb, bx + hw - 2, py, 2, 1, 0x1A1322, 125);
                        // Ornamental foundry mold bands
                        if row == bell_h / 3 || row == (bell_h * 3) / 4 {
                            fill_rect_alpha(fb, bx - hw + 1, py, hw * 2 - 2, 1, 0x4E3F4A, 78);
                        }
                    }
                    // Jagged casting crack cutting through the bronze skirt
                    for c_i in 0..4i32 {
                        fill_rect_alpha(fb, bx + 4 + c_i * 2, by - 4 + c_i * 6, 2, 6, 0x160F1C, 225);
                    }
                    // Dormant clapper bulb hanging below the lip
                    let lip_y = by - scale - 1 + bell_h;
                    fill_rect_alpha(fb, bx - 1, lip_y, 2, 6, 0x2A202B, 220);
                    fill_circle(fb, bx, lip_y + 7, 4, 0x2B202E);
                    put_px(fb, bx - 1, lip_y + 6, 0x6E5B66);
                }
                // Frozen quenching pool glint & drifting steam wisps along lower foundry floor
                fill_rect_alpha(fb, 0, 214 + sy_off, SCREEN_W as i32, 24, 0x1E334D, 115);
                for r in 0..5i32 {
                    let rx = ((r * 104 + par) % (SCREEN_W as i32 + 60)) - 20;
                    fill_rect_alpha(fb, rx, 220 + (r % 3) * 5 + sy_off, 42, 2, 0x7CCEF5, 72);
                    // Rising cold steam wisp off quenched iron
                    let sx = rx + 20 + ((tick as f32 * 0.03 + r as f32 * 1.4).sin() * 6.0).round() as i32;
                    let sy = 212 + sy_off - (((tick / 3 + r as u32 * 17) % 28) as i32);
                    fill_ellipse_alpha(fb, sx, sy, 8, 3, 0xA8D8F0, 30);
                }
                for m in 0..16u32 {
                    let mx = ((m * 79 + 17 + (tick / 5)) % SCREEN_W as u32) as i32;
                    let my = ((m * 53 + (tick / 4)) % (SCREEN_H as u32 - 32)) as i32 + 12;
                    put_px(fb, mx, my, if m % 3 == 0 { 0xB8ECFF } else { 0x8F7868 });
                }
            } else {
                // Midground gothic vaulted stone colonnade & fluted ribs framing every Belfry chamber
                // (drawn *behind* the hero stained-glass windows & banners so nothing slices across glass!)
                let col_off = -(cam_x * 0.28).round() as i32 + sx_off;
                for i in -1..=4i32 {
                    let cx = i * 152 + 8 + (col_off.rem_euclid(152));
                    fill_rect_alpha(fb, cx - 7, 18 + sy_off, 14, SCREEN_H as i32, 0x140E21, 165);
                    fill_rect_alpha(fb, cx - 5, 18 + sy_off, 2, SCREEN_H as i32, 0x342B4F, 120);
                    fill_rect_alpha(fb, cx + 5, 18 + sy_off, 2, SCREEN_H as i32, 0x0C0814, 155);
                    // Carved gothic capital & corbel arch springer near top
                    fill_rect_alpha(fb, cx - 10, 32 + sy_off, 20, 4, 0x221A36, 185);
                    fill_rect_alpha(fb, cx - 10, 32 + sy_off, 20, 1, 0x4B3F6E, 140);
                    fill_rect_alpha(fb, cx - 13, 24 + sy_off, 26, 4, 0x1A1329, 175);
                }
                // Upper ribbed vaulting cornice tying the colonnade together
                fill_rect_alpha(fb, 0, 20 + sy_off, SCREEN_W as i32, 6, 0x120D1F, 180);
                fill_rect_alpha(fb, 0, 26 + sy_off, SCREEN_W as i32, 1, 0x392E54, 120);
                // Alternate 3 unmistakable gothic silhouettes across Belfry rooms
                let variant = match room_id {
                    3 | 10 => 1, // Rose-window Sanctuary (`cryo_sanctuary`) & Prism Cloister
                    2 | 4 => 2,  // Twin Tall Lancets & Chain Truss (`belfry_shaft` / `bell_rope_nave`)
                    _ => 0,      // Classic Triple-Lancet Narthex (`silent_narthex`)
                };
                match variant {
                    1 => {
                        // Massive central rose window + narrow flanking lancets
                        let (glass_c, hi_c, ray_c) = if room_id == 10 {
                            (0x2F789E, 0x8CF0FF, 0x9CF4FF) // R10 Prism Cloister: icy crystalline cyan stained glass
                        } else {
                            (0x3E5A99, 0x82B6F5, 0xB8D4F8)
                        };
                        draw_rose_window(fb, 240 + par, 92 + sy_off, 36, 0x151126, glass_c, hi_c);
                        draw_godray(fb, 240 + par, 128 + sy_off, 38, 86, 118, 44, ray_c, 42);
                        for &wx in &[84, 396] {
                            let x = wx + par;
                            draw_lancet(fb, x, 64 + sy_off, 14, 86, 0x120F21, 256);
                            draw_lancet(fb, x, 69 + sy_off, 10, 78, glass_c, 175);
                            fill_rect(fb, x - 1, 68 + sy_off, 2, 78, 0x151126);
                            if room_id == 10 {
                                // Diamond-paned leaded lattice mullions + prismatic shards
                                for dy in (80..140).step_by(14) {
                                    fill_rect_alpha(fb, x - 9, dy + sy_off, 18, 1, 0x151126, 210);
                                    put_px(fb, x - 4, dy - 6 + sy_off, hi_c);
                                    put_px(fb, x + 4, dy - 6 + sy_off, hi_c);
                                }
                                draw_godray(fb, x, 136 + sy_off, 14, 38, 96, 20, ray_c, 30);
                            }
                        }
                        draw_banner(fb, 148 + par_far, 36 + sy_off, 48, 0x3D234D, 0x8F7CA8, tick, room_id as u32);
                        draw_banner(fb, 332 + par_far, 36 + sy_off, 48, 0x3D234D, 0x8F7CA8, tick, room_id as u32 + 3);
                    }
                    2 => {
                        // Asymmetric twin tall lancets + hanging plum banners & iron chain trusses
                        for &wx in &[128, 352] {
                            let x = wx + par;
                            radial_glow(fb, x, 92 + sy_off, 58, 0x627AC2, 38);
                            draw_lancet(fb, x, 40 + sy_off, 24, 116, 0x120F21, 256);
                            draw_lancet(fb, x, 45 + sy_off, 20, 106, 0x3B4F82, 185);
                            draw_lancet(fb, x, 50 + sy_off, 15, 96, 0x5C7CC2, 130);
                            fill_rect(fb, x - 1, 45 + sy_off, 2, 108, 0x151126);
                            fill_rect(fb, x - 20, 96 + sy_off, 40, 2, 0x151126);
                            draw_ring(fb, x, 70 + sy_off, 10, 2, 0x151126, 240);
                            draw_godray(fb, x, 132 + sy_off, 24, 58, 126, 30, 0xA8C6F0, 36);
                        }
                        // Full-height wrought-iron chain truss + flanking bell ropes for true vertical belfry depth!
                        let cx = 240 + par_far;
                        let chain_scroll = (par_y + sy_off).rem_euclid(8);
                        for link in (0..SCREEN_H as i32).step_by(8) {
                            fill_rect(
                                fb,
                                cx - 1,
                                link + chain_scroll - 4,
                                2,
                                5,
                                if (link / 8) % 2 == 0 { 0x4A4461 } else { 0x221C33 },
                            );
                        }
                        if room_id == 4 {
                            // Landmark: grand stained-glass rose window + overhead timber pulley beam & braided bell ropes!
                            draw_rose_window(fb, 240 + par, 84 + sy_off, 30, 0x151126, 0x4A5E9E, 0x9CD0FF);
                            draw_godray(fb, 240 + par, 114 + sy_off, 30, 74, 126, 40, 0xB8D8F8, 34);
                            fill_rect_alpha(fb, 0, 26 + sy_off, SCREEN_W as i32, 6, 0x2A1F2B, 220);
                            fill_rect_alpha(fb, 0, 26 + sy_off, SCREEN_W as i32, 1, 0x574352, 170);
                            for &(rx_base, len) in &[(92, 178), (172, 152), (308, 164), (388, 184)] {
                                let x = rx_base + par_far;
                                let sway = ((tick as f32 * 0.025 + rx_base as f32 * 0.03).sin() * 2.5).round() as i32;
                                // Timber pulley wheel
                                fill_circle(fb, x, 31 + sy_off, 5, 0x3A2936);
                                fill_circle(fb, x, 31 + sy_off, 2, 0x8C7355);
                                // Braided hemp rope + brass counterweight
                                fill_rect_alpha(fb, x + sway, 34 + sy_off, 2, len, 0x6E5A49, 165);
                                fill_rect_alpha(fb, x - 2 + sway, 34 + len + sy_off, 6, 9, 0x7A6240, 195);
                            }
                        }
                        if room_id == 2 {
                            for &rx in &[188, 292] {
                                let x = rx + par_far;
                                let sway = ((tick as f32 * 0.03 + rx as f32 * 0.02).sin() * 2.0).round() as i32;
                                fill_rect_alpha(fb, x + sway, 0, 2, SCREEN_H as i32, 0x3A2E47, 135);
                            }
                            // Landmark: colossal dormant cracked cathedral bell swaying behind the shaft!
                            let bsway = ((tick as f32 * 0.014).sin() * 4.0).round() as i32;
                            let bx = 240 + par_far + bsway;
                            let by = 112 + sy_off;
                            radial_glow(fb, bx, by, 72, 0x4A5F99, 28);
                            // Crown hanger + heavy arched bronze silhouette
                            fill_rect_alpha(fb, bx - 10, by - 44, 20, 10, 0x1E1A2E, 235);
                            fill_circle(fb, bx, by - 16, 26, 0x181526);
                            fill_rect_alpha(fb, bx - 30, by - 18, 60, 28, 0x181526, 240);
                            fill_rect_alpha(fb, bx - 38, by + 8, 76, 12, 0x181526, 245);
                            fill_rect_alpha(fb, bx - 42, by + 18, 84, 6, 0x26213B, 240);
                            // Rim highlight & dormant crack across the bell skirt
                            fill_rect_alpha(fb, bx - 36, by + 8, 3, 12, 0x5E72A8, 130);
                            fill_rect_alpha(fb, bx - 22, by - 22, 2, 26, 0x5E72A8, 95);
                            fill_rect_alpha(fb, bx + 10, by - 6, 2, 10, 0x0B0812, 235);
                            fill_rect_alpha(fb, bx + 12, by + 2, 2, 10, 0x0B0812, 235);
                            fill_rect_alpha(fb, bx + 14, by + 10, 2, 10, 0x0B0812, 235);
                            // Heavy clapper hanging quiet underneath
                            fill_circle(fb, bx + bsway / 2, by + 28, 7, 0x120E1D);
                        }
                        draw_banner(fb, 60 + par_far, 36 + sy_off, 78, 0x4A2236, 0xA88856, tick, room_id as u32 + 1);
                        draw_banner(fb, 420 + par_far, 36 + sy_off, 78, 0x4A2236, 0xA88856, tick, room_id as u32 + 5);
                    }
                    _ => {
                        // Classic Triple-Lancet Narthex with twin distant bells
                        for &wx in &[88, 240, 392] {
                            let x = wx + par;
                            radial_glow(fb, x, 92 + sy_off, 62, 0x627AC2, 42);
                            draw_lancet(fb, x, 46 + sy_off, 22, 108, 0x120F21, 256);
                            draw_lancet(fb, x, 51 + sy_off, 18, 99, 0x3B4F82, 185);
                            draw_lancet(fb, x, 56 + sy_off, 13, 90, 0x5C7CC2, 135);
                            fill_rect(fb, x - 1, 50 + sy_off, 2, 100, 0x151126);
                            fill_rect(fb, x - 18, 98 + sy_off, 36, 2, 0x151126);
                            draw_ring(fb, x, 73 + sy_off, 9, 2, 0x151126, 240);
                            draw_godray(fb, x, 130 + sy_off, 26, 62, 128, 34, 0xA8C6F0, 40);
                        }
                        for &bx in &[164, 316] {
                            let x = bx + par_far;
                            fill_rect_alpha(fb, x - 1, 24 + sy_off, 2, 34, 0x181326, 225);
                            fill_circle(fb, x, 66 + sy_off, 12, 0x181326);
                            fill_rect_alpha(fb, x - 15, 70 + sy_off, 30, 8, 0x181326, 230);
                        }
                        draw_banner(fb, 34 + par_far, 36 + sy_off, 64, 0x3D234D, 0x9C88B2, tick, room_id as u32 + 2);
                        draw_banner(fb, 446 + par_far, 36 + sy_off, 64, 0x3D234D, 0x9C88B2, tick, room_id as u32 + 6);
                    }
                }
            }
        }
        2 => {
            // Sunken Undercroft: alternating vaulted aqueduct piers & iron-chain cage rooms
            let cage_style = room_id % 2 == 1;
            for &ax in &[72, 192, 312, 432] {
                let x = ax + par;
                // Distant receding aqueduct arch layer for extra cavern depth
                fill_rect_alpha(fb, x + 46, 56 + sy_off, 14, 168, 0x111722, 115);
                fill_rect_alpha(fb, x - 22, 44 + sy_off, 12, 180, 0x131924, 195);
                fill_rect_alpha(fb, x + 10, 44 + sy_off, 12, 180, 0x131924, 195);
                // Rim highlights along wet inner stone piers
                fill_rect_alpha(fb, x - 11, 44 + sy_off, 1, 180, 0x2F4157, 130);
                fill_rect_alpha(fb, x + 10, 44 + sy_off, 1, 180, 0x2F4157, 130);
                draw_lancet(fb, x, 46 + sy_off, 18, 120, 0x0E131C, 160);
                if cage_style {
                    let cx = x + 28;
                    for link in (34..136).step_by(8) {
                        fill_rect(fb, cx, link + sy_off, 2, 5, if (link / 8) % 2 == 0 { 0x5A667A } else { 0x2B3340 });
                    }
                    // Hanging iron lantern-cage silhouette
                    fill_rect_alpha(fb, cx - 5, 136 + sy_off, 12, 2, 0x2A3240, 220);
                    fill_rect_alpha(fb, cx - 4, 138 + sy_off, 2, 14, 0x2A3240, 200);
                    fill_rect_alpha(fb, cx + 4, 138 + sy_off, 2, 14, 0x2A3240, 200);
                    fill_rect_alpha(fb, cx - 5, 152 + sy_off, 12, 2, 0x2A3240, 220);
                } else {
                    // Subtle weeping damp aqueduct streak inside arch
                    let sx = x + ((room_id as i32 * 5) % 9) - 4;
                    fill_rect_alpha(fb, sx, 68 + sy_off, 2, 130, 0x3D5670, 52);
                }
            }
            for m in 0..5i32 {
                let mx = ((m * 112 + (tick as i32 / 4)) % (SCREEN_W as i32 + 120)) - 60;
                fill_ellipse_alpha(fb, mx, 234 + sy_off, 68, 12, 0x2A3647, 68);
            }
            if room_id == 5 {
                // Cistern stone aqueduct drips + warming furnace-approach ash motes
                for d in 0..8u32 {
                    let dx = (72 + (d as i32) * 54 + par) % SCREEN_W as i32;
                    let dy = ((tick * 2 + d * 41) % (SCREEN_H as u32 - 36)) as i32 + 24;
                    fill_rect_alpha(fb, dx, dy, 1, 5, 0x6AA8CC, 130);
                }
                for e in 0..14u32 {
                    let ex = ((e * 83 + 11 + (tick / 4)) % SCREEN_W as u32) as i32;
                    let ey = SCREEN_H as i32 - 8 - (((tick / 2 + e * 43) % (SCREEN_H as u32 - 16)) as i32);
                    let sway = ((tick as f32 * 0.03 + e as f32 * 1.1).sin() * 3.0).round() as i32;
                    put_px(fb, ex + sway, ey, if e % 4 == 0 { 0xFF9F5A } else { 0x6E5D70 });
                }
            }
            if room_id == 8 {
                // Giant vertical frosted copper cooling pipes + riveted collars scrolling with vertical climb in R08!
                let collar_off = (par_y + sy_off).rem_euclid(48);
                for &px_base in &[104, 208, 312, 416] {
                    let px = px_base + par_far;
                    fill_rect_alpha(fb, px - 7, 0, 14, SCREEN_H as i32, 0x1D2D3B, 175);
                    fill_rect_alpha(fb, px - 5, 0, 3, SCREEN_H as i32, 0x4D7A94, 130);
                    fill_rect_alpha(fb, px + 4, 0, 2, SCREEN_H as i32, 0x0E151E, 180);
                    for cy in (0..SCREEN_H as i32).step_by(48) {
                        fill_rect_alpha(fb, px - 9, cy + collar_off, 18, 5, 0x355166, 200);
                    }
                }
                let beam_off = (par_y + sy_off).rem_euclid(64);
                for by in (0..SCREEN_H as i32).step_by(64) {
                    fill_rect_alpha(fb, 0, by + beam_off, SCREEN_W as i32, 4, 0x0F1520, 120);
                }
            }
        }
        3 => {
            if room_id == 13 {
                // R13 The Kiln Bridge: open gothic viewing gallery overlooking the distant First Kiln & Clockwork Keep!
                let pulse = (((tick as f32 * 0.05).sin() * 0.5 + 0.5) * 18.0).round() as u32;
                // Warm furnace-chasm glow rising from the abyss below
                for row in 0..92i32 {
                    let py = SCREEN_H as i32 - 1 - row;
                    let a = ((92 - row) as u32 * (92 + pulse)) / 92;
                    let col = if row < 20 { 0xD95B1E } else if row < 48 { 0x8F2E1A } else { 0x45151A };
                    fill_rect_alpha(fb, 0, py, SCREEN_W as i32, 1, col, a.min(132));
                }
                // Distant First Kiln + Clockwork Keep brass citadel across the chasm (warm atmospheric haze!)
                let fx = 312 + par_far;
                radial_glow(fb, fx, 148 + sy_off, 118, 0xFF7B29, 52 + pulse / 2);
                // Three towering iron kiln smokestacks with flared rims & stepped buttresses (hazy crimson-charcoal)
                for &(ox, top_y, w) in &[(-48, 56, 14), (-12, 34, 18), (34, 48, 16)] {
                    fill_rect_alpha(fb, fx + ox, top_y + sy_off, w, 220, 0x381920, 215);
                    fill_rect_alpha(fb, fx + ox, top_y + sy_off, 2, 220, 0x5C2C2E, 145);
                    fill_rect_alpha(fb, fx + ox - 2, top_y + sy_off, w + 4, 4, 0x592A2C, 220);
                    fill_rect_alpha(fb, fx + ox - 1, top_y + 18 + sy_off, w + 2, 2, 0x592A2C, 195);
                    // Rising kiln smoke plume
                    for p in 0..4i32 {
                        let px = fx + ox + w / 2 + ((tick as i32 / 6 + p * 7) % 14) - 4;
                        let py = top_y - 6 - p * 9 + sy_off;
                        fill_ellipse_alpha(fb, px, py, 9 + p * 3, 5, 0x4A252C, 72);
                    }
                }
                // Stepped gothic foundry keep silhouette (softer haze value so foreground tiles pop in front!)
                fill_rect_alpha(fb, fx - 64, 114 + sy_off, 132, 156, 0x33161C, 225);
                fill_rect_alpha(fb, fx - 72, 140 + sy_off, 148, 130, 0x33161C, 220);
                fill_rect_alpha(fb, fx - 64, 114 + sy_off, 132, 2, 0x6B3632, 175);
                fill_rect_alpha(fb, fx - 72, 140 + sy_off, 148, 2, 0x6B3632, 165);
                // Glowing lancet furnace vents on the distant First Kiln (receded into atmospheric haze)
                for &gx in &[-44, -20, 4, 28, 48] {
                    draw_lancet(fb, fx + gx + 3, 130 + sy_off, 4, 22, 0xC86B2C, 165);
                    fill_rect_alpha(fb, fx + gx + 1, 138 + sy_off, 5, 11, 0xF0C06A, 135);
                }
                // Interlocking slowly-turning Clockwork Keep brass gears with real spokes & hubs!
                let draw_kiln_gear = |fb: &mut [u32], gx: i32, gy: i32, r: i32, teeth: i32, phase: f32, col: u32| {
                    draw_ring(fb, gx, gy, r, 2, col, 120);
                    draw_ring(fb, gx, gy, (r - 3).max(4), 1, tint(col, -20), 95);
                    fill_circle_alpha(fb, gx, gy, (r / 4).max(3), col, 125);
                    // 4 rotating spokes
                    for s in 0..4 {
                        let a = phase + s as f32 * std::f32::consts::FRAC_PI_2;
                        for d in 3..r {
                            let sx = gx + (a.cos() * d as f32).round() as i32;
                            let sy = gy + (a.sin() * d as f32).round() as i32;
                            fill_rect_alpha(fb, sx, sy, 2, 2, col, 105);
                        }
                    }
                    for t in 0..teeth {
                        let a = phase + t as f32 * std::f32::consts::TAU / teeth as f32;
                        let tx = gx + (a.cos() * (r + 3) as f32).round() as i32;
                        let ty = gy + (a.sin() * (r + 3) as f32).round() as i32;
                        fill_rect_alpha(fb, tx - 1, ty - 1, 3, 3, col, 120);
                    }
                };
                let gphase = tick as f32 * 0.009;
                draw_kiln_gear(fb, fx - 68, 126 + sy_off, 20, 12, gphase, 0x7A5634);
                draw_kiln_gear(fb, fx - 40, 102 + sy_off, 13, 10, -gphase * 1.4, 0x8E643C);
                draw_kiln_gear(fb, fx + 62, 116 + sy_off, 16, 10, -gphase * 1.1, 0x6A4B2E);
                // Broken stone bridge span with jagged fractured end, arched piers & dangling iron chain
                let bx = 136 + par_far;
                let bridge_end = bx + 76;
                fill_rect_alpha(fb, 0, 178 + sy_off, bridge_end.max(0), 10, 0x2E161D, 232);
                fill_rect_alpha(fb, 0, 178 + sy_off, bridge_end.max(0), 2, 0x7A443A, 195);
                // Jagged broken masonry teeth at the snapped bridge tip
                fill_rect_alpha(fb, bridge_end, 179 + sy_off, 12, 4, 0x2E161D, 225);
                fill_rect_alpha(fb, bridge_end + 4, 183 + sy_off, 6, 4, 0x2E161D, 215);
                for link in (185..228).step_by(6) {
                    let sway = ((tick as f32 * 0.03 + link as f32 * 0.08).sin() * 2.0).round() as i32;
                    fill_rect_alpha(fb, bridge_end + 8 + sway, link + sy_off, 2, 4, 0x5E3632, 185);
                }
                for &px_p in &[(bx - 22).max(16), bx + 34] {
                    fill_rect_alpha(fb, px_p, 188 + sy_off, 16, 84, 0x261218, 230);
                    fill_rect_alpha(fb, px_p, 188 + sy_off, 2, 84, 0x522929, 150);
                }
                // Panoramic foreground-parallax gothic viewing columns with capitals framing the First Kiln vista
                for &cx in &[42, 178, 468] {
                    let x = cx + par;
                    fill_rect_alpha(fb, x - 11, 24 + sy_off, 22, 246, 0x1A0B11, 215);
                    fill_rect_alpha(fb, x + 9, 24 + sy_off, 2, 246, 0x5C2C2E, 160);
                    fill_rect_alpha(fb, x - 15, 32 + sy_off, 30, 6, 0x241017, 225);
                    fill_rect_alpha(fb, x - 15, 32 + sy_off, 30, 1, 0x6B3632, 170);
                }
                // Slow rising amber ash motes from the First Kiln chasm
                for e in 0..24u32 {
                    let ex = ((e * 71 + 17 + (tick / 4)) % SCREEN_W as u32) as i32;
                    let ey = SCREEN_H as i32 - 6 - (((tick / 2 + e * 33) % (SCREEN_H as u32 - 14)) as i32);
                    let sway = ((tick as f32 * 0.03 + e as f32 * 1.3).sin() * 4.0).round() as i32;
                    put_px(fb, ex + sway, ey, if e % 3 == 0 { 0xFFD27A } else { 0xFF7B3B });
                }
                return;
            }
            if room_id == 11 {
                // R11 Ember Gauntlet (`biome: 4` -> `b.id == 3`): distant dark foundry piers + rising abyss glow!
                for &ax in &[64, 200, 336, 472] {
                    let x = ax + par;
                    fill_rect_alpha(fb, x - 18, 0, 14, SCREEN_H as i32, 0x160C10, 180);
                    fill_rect_alpha(fb, x - 4, 0, 2, SCREEN_H as i32, 0x2C171B, 140);
                }
                let pulse = (((tick as f32 * 0.06).sin() * 0.5 + 0.5) * 16.0).round() as i32;
                for row in 0..56i32 {
                    let py = SCREEN_H as i32 - 1 - row;
                    let a = ((56 - row) as u32 * (64 + pulse.max(0) as u32)) / 56;
                    let col = if row < 12 { 0xB83D18 } else if row < 30 { 0x7A2416 } else { 0x3D1214 };
                    fill_rect_alpha(fb, 0, py, SCREEN_W as i32, 1, col, a.min(104));
                }
                for e in 0..22u32 {
                    let ex = ((e * 73 + 19 + (tick / 3)) % SCREEN_W as u32) as i32;
                    let ey = SCREEN_H as i32 - 6 - (((tick + e * 37) % (SCREEN_H as u32 - 12)) as i32);
                    let sway = ((tick as f32 * 0.04 + e as f32 * 1.4).sin() * 4.0).round() as i32;
                    put_px(fb, ex + sway, ey, if e % 3 == 0 { 0xFFD27A } else { 0xFF7B3B });
                }
                return;
            }
            // The First Kiln: cooled charred-crimson grate so bright orange projectiles pop cleanly
            let kx = 240 + par_far;
            let pulse = (((tick as f32 * 0.08).sin() * 0.5 + 0.5) * 12.0).round() as u32;
            radial_glow(fb, kx, 168 + sy_off, 128, 0x5E1B1E, 36 + pulse);
            draw_lancet(fb, kx, 84 + sy_off, 58, 152, 0x0A0508, 250);
            draw_lancet(fb, kx, 88 + sy_off, 53, 146, 0x1A080C, 240);
            // Deep soot-crimson firebox clipped cleanly to the lancet span
            let arch_h = 52 + 26;
            for row in 0..144i32 {
                let py = 90 + row + sy_off;
                if !(0..SCREEN_H as i32).contains(&py) {
                    continue;
                }
                let span = if row < arch_h {
                    let t = row as f32 / arch_h as f32;
                    (50.0 * t.sqrt()).round() as i32
                } else {
                    50
                };
                let ember_col = if row > 112 { 0x4A181A } else if row > 72 { 0x361115 } else { 0x260C12 };
                let alpha = 68 + (row as u32 / 4).min(48);
                fill_rect_alpha(fb, kx - span, py, span * 2, 1, ember_col, alpha);
                // Vertical wrought-iron grate bars strictly inside arch curve
                for gx in (kx - 36..=kx + 36).step_by(12) {
                    if gx >= kx - span + 2 && gx <= kx + span - 5 {
                        fill_rect(fb, gx, py, 3, 1, 0x12080B);
                        put_px(fb, gx + 3, py, 0x34171A);
                    }
                }
                if row == 42 || row == 60 || row == 78 || row == 96 || row == 114 || row == 132 {
                    fill_rect(fb, kx - span, py, span * 2, 3, 0x0E0609);
                }
            }
            // Subtle dim ember bed at bottom of grate + sparse rising soot embers
            fill_rect_alpha(fb, kx - 48, 224 + sy_off, 96, 8, 0x6E241C, 65 + pulse);
            for e in 0..10u32 {
                let ex = kx - 42 + ((e * 19 + (tick / 5)) % 84) as i32;
                let ey = 222 + sy_off - (((tick / 2 + e * 29) % 120) as i32);
                if (0..SCREEN_H as i32).contains(&ey) {
                    put_px(fb, ex, ey, if e % 3 == 0 { 0xFF8C42 } else { 0x8F3A2C });
                }
            }
            // Flanking heavy hanging furnace chains anchored from ceiling down to iron brackets
            for &cx_off in &[-82, 82] {
                let cx = kx + cx_off;
                for link in (0..226).step_by(8) {
                    fill_rect(fb, cx - 1, link + sy_off, 3, 5, if (link / 8) % 2 == 0 { 0x4E3336 } else { 0x241317 });
                }
            }
            // Colossal flanking riveted blast-furnace pillars framing the Kiln grate
            for &px_off in &[-132, 132] {
                let px = kx + px_off;
                fill_rect_alpha(fb, px - 12, 0, 24, SCREEN_H as i32, 0x170A0E, 200);
                fill_rect_alpha(fb, px - 12, 0, 2, SCREEN_H as i32, 0x4A2124, 135);
                fill_rect_alpha(fb, px + 10, 0, 2, SCREEN_H as i32, 0x0C0508, 185);
                for by in (24..SCREEN_H as i32).step_by(40) {
                    fill_rect_alpha(fb, px - 14, by + sy_off, 28, 5, 0x2B1418, 210);
                    fill_rect_alpha(fb, px - 14, by + sy_off, 28, 1, 0x5C2C2E, 145);
                }
            }
        }
        _ => {
            // High Spire Overlook: starlit velvet sky, cloud bank & distant Clockwork Keep
            for s in 0..48u32 {
                let sx = ((s * 89 + 19) % (SCREEN_W as u32 - 12)) as i32 + 6;
                let sy = ((s * 47 + 7) % 146) as i32 + 6;
                put_px(fb, sx, sy, if (tick / 18 + s) % 5 == 0 { 0xFFFFFF } else { 0x9EADE6 });
            }
            let sx = 286 + par_far;
            radial_glow(fb, sx, 92 + sy_off, 78, 0x7CE3FF, 38);
            // Grounded distant Clockwork Keep extending cleanly behind the overlook rim.
            fill_rect_alpha(fb, sx - 26, 54 + sy_off, 52, 220, 0x14172E, 235);
            fill_triangle(fb, sx - 28, 54 + sy_off, sx + 28, 54 + sy_off, sx, 20 + sy_off, 0x14172E);
            fill_rect_alpha(fb, sx - 26, 54 + sy_off, 3, 220, 0x242C52, 180);
            fill_rect(fb, sx - 3, 76 + sy_off, 6, 16, 0xFFB84D);
            radial_glow(fb, sx, 84 + sy_off, 22, 0xFFB84D, 48);
            // Distant secondary spire buttress for stronger gothic silhouette.
            fill_rect_alpha(fb, sx + 26, 124 + sy_off, 22, 150, 0x111326, 225);
            fill_triangle(fb, sx + 24, 124 + sy_off, sx + 50, 124 + sy_off, sx + 37, 94 + sy_off, 0x111326);
            fill_rect(fb, sx + 35, 138 + sy_off, 4, 9, 0xE6A140);
            // Slow-turning Clockwork Keep brass gear silhouettes teasing Zone 2!
            let draw_bg_gear = |fb: &mut [u32], gx: i32, gy: i32, r: i32, teeth: i32, phase: f32, col: u32| {
                draw_ring(fb, gx, gy, r, 2, col, 175);
                draw_ring(fb, gx, gy, (r / 2).max(3), 1, col, 150);
                for t in 0..teeth {
                    let a = phase + t as f32 * std::f32::consts::TAU / teeth as f32;
                    let tx = gx + (a.cos() * (r + 3) as f32).round() as i32;
                    let ty = gy + (a.sin() * (r + 3) as f32).round() as i32;
                    fill_rect_alpha(fb, tx - 1, ty - 1, 3, 3, col, 175);
                }
            };
            let gphase = tick as f32 * 0.008;
            draw_bg_gear(fb, sx - 36, 108 + sy_off, 14, 10, gphase, 0x7A5E36);
            draw_bg_gear(fb, sx - 16, 124 + sy_off, 9, 8, -gphase * 1.25, 0x624B2C);
            // Gentle high-altitude drifting snow crystals above the cloud line
            for s in 0..18u32 {
                let fx = ((s * 67 + 13) % SCREEN_W as u32) as i32;
                let fy = ((tick / 3 + s * 31) % (SCREEN_H as u32 - 36)) as i32;
                let sway = ((tick as f32 * 0.025 + s as f32 * 1.3).sin() * 4.0).round() as i32;
                put_px(fb, fx + sway, fy, if s % 3 == 0 { 0xFFFFFF } else { 0xB8E8FF });
            }
            for c in 0..6i32 {
                let cx = ((c * 96 + (tick as i32 / 3)) % (SCREEN_W as i32 + 120)) - 60;
                fill_ellipse_alpha(fb, cx, 218 + sy_off, 74, 16, 0x323A66, 82);
            }
        }
    }
}

/// Hand-shaded running-bond pixel masonry tiles (`16×16`) with rich twilight bevels & zone trim.
#[allow(clippy::too_many_arguments)]
pub fn draw_room_tiles(
    fb: &mut [u32],
    room: &WorldRoom,
    b: Biome,
    cam_x: f32,
    cam_y: f32,
    sx_off: i32,
    sy_off: i32,
    down_open: bool,
    tick: u32,
) {
    let rw = room.w as i32;
    let rh = room.h as i32;
    let cam_xi = cam_x.round() as i32;
    let cam_yi = cam_y.round() as i32;
    let at = |tx: i32, ty: i32| -> RoomTile {
        if tx < 0 || ty < 0 || tx >= rw || ty >= rh {
            RoomTile::Solid
        } else {
            room.tiles[ty as usize * room.w + tx as usize]
        }
    };

    let tx0 = (cam_xi / TILE - 1).max(0);
    let tx1 = ((cam_xi + SCREEN_W as i32) / TILE + 1).min(rw - 1);
    let ty0 = (cam_yi / TILE - 1).max(0);
    let ty1 = ((cam_yi + SCREEN_H as i32) / TILE + 1).min(rh - 1);

    for ty in ty0..=ty1 {
        for tx in tx0..=tx1 {
            let t = room.tiles[ty as usize * room.w + tx as usize];
            let x = tx * TILE - cam_xi + sx_off;
            let y = ty * TILE - cam_yi + sy_off;
            match t {
                RoomTile::Solid => {
                    let h = tile_hash(tx, ty, b.id as u32 + 13);
                    let jitter = ((h % 9) as i32) - 4;
                    let top_air = at(tx, ty - 1) == RoomTile::Air;
                    let bot_air = at(tx, ty + 1) == RoomTile::Air;
                    let left_air = at(tx - 1, ty) == RoomTile::Air;
                    let right_air = at(tx + 1, ty) == RoomTile::Air;
                    let is_exposed = top_air || bot_air || left_air || right_air;

                    // Seamless running-bond abbey stonework: exposed tiles stay crisp with clear dark ink
                    // rims on air-facing sides so ledges/walls pop off parallax backgrounds.
                    let depth_dim = if is_exposed { 0 } else { -12 };
                    let base = tint(b.stone_dark, jitter - 4 + depth_dim);
                    let face = tint(b.stone_mid, jitter - 5 + depth_dim);
                    let mortar = tint(b.stone_edge, -10 + depth_dim / 2);
                    let hi_edge = tint(b.stone_hi, if is_exposed { -18 } else { -42 });

                    fill_rect(fb, x, y, TILE, TILE, face);
                    // Horizontal course mortar lines (top of row & mid-tile course) + subtle drop shadow
                    fill_rect(fb, x, y, TILE, 1, mortar);
                    fill_rect(fb, x, y + 8, TILE, 1, mortar);
                    // Staggered running-bond vertical joints spanning seamlessly across tile boundaries
                    let v1 = if (tx + ty) % 2 == 0 { 7 } else { 11 };
                    let v2 = if (tx + ty) % 2 == 0 { 13 } else { 3 };
                    fill_rect(fb, x + v1, y + 1, 1, 7, mortar);
                    fill_rect(fb, x + v2, y + 9, 1, 7, mortar);
                    // Alternating stone block value variation for rich hand-chiseled texture
                    fill_rect(fb, x, y + 1, v1, 7, base);
                    fill_rect(fb, x + v2 + 1, y + 9, (TILE - v2 - 1).max(0), 7, base);
                    // Crisp top-of-course bevel highlights & underside course shadows
                    if is_exposed || h % 3 == 0 {
                        fill_rect(fb, x + v1 + 1, y + 1, (TILE - v1 - 2).max(0), 1, hi_edge);
                        fill_rect(fb, x + 1, y + 9, (v2 - 1).max(0), 1, tint(hi_edge, -8));
                        fill_rect(fb, x + 1, y + 7, (v1 - 1).max(0), 1, tint(base, -12));
                        fill_rect(fb, x + v2 + 1, y + 15, (TILE - v2 - 2).max(0), 1, tint(base, -12));
                    }
                    // Subtle weathered stone cracks, pitting & chiseled specks
                    if h % 7 == 0 {
                        put_px(fb, x + 4, y + 4, mortar);
                        put_px(fb, x + 5, y + 5, mortar);
                        put_px(fb, x + 5, y + 6, tint(hi_edge, -12));
                    } else if h % 11 == 0 {
                        put_px(fb, x + 10, y + 12, mortar);
                        put_px(fb, x + 11, y + 12, tint(base, -10));
                        put_px(fb, x + 3, y + 11, tint(hi_edge, -16));
                    }
                    if b.id == 3 && h % 9 == 0 && !is_exposed {
                        // Subtle deep-kiln ember hairline fissure inside furnace stone
                        let ec = if (tick / 14 + h) % 2 == 0 { 0x8F331E } else { 0x5E2018 };
                        put_px(fb, x + 6, y + 4, ec);
                        put_px(fb, x + 7, y + 5, ec);
                    }

                    // Exposed wall edges: crisp dark ink outer rim + beveled inner highlight
                    if left_air {
                        fill_rect(fb, x, y, 1, TILE, 0x120A18);
                        fill_rect(fb, x + 1, y, 1, TILE, b.stone_edge);
                        fill_rect(fb, x + 2, y, 1, TILE, tint(b.stone_hi, -8));
                    }
                    if right_air {
                        fill_rect(fb, x + TILE - 1, y, 1, TILE, 0x120A18);
                        fill_rect(fb, x + TILE - 2, y, 1, TILE, b.stone_edge);
                        fill_rect(fb, x + TILE - 3, y, 1, TILE, tint(b.stone_hi, -14));
                    }

                    // Exposed ceiling underside: crisp dark ink bevel + icicles / occasional hanging chain
                    if bot_air {
                        fill_rect(fb, x, y + TILE - 1, TILE, 1, 0x120A18);
                        fill_rect(fb, x, y + TILE - 2, TILE, 1, b.stone_edge);
                        if ty < rh - 3 {
                            if h % 5 == 0 {
                                let len = 4 + (h % 5) as i32;
                                let dcol = match b.id {
                                    0 | 4 => 0x8ED8F8,
                                    1 => 0x5C7899,
                                    3 => 0x6E322C,
                                    _ => b.stone_mid,
                                };
                                fill_rect(fb, x + 5, y + TILE, 4, 2, dcol);
                                fill_rect(fb, x + 6, y + TILE + 2, 2, (len - 2).max(1), tint(dcol, 14));
                                put_px(fb, x + 6, y + TILE + len, tint(dcol, 42));
                            } else if h % 13 == 0 && matches!(b.id, 1..=3) {
                                let clen = 10 + ((h >> 4) % 10) as i32;
                                let sway = ((tick as f32 * 0.03 + tx as f32).sin() * 1.0).round() as i32;
                                for link in (0..clen).step_by(4) {
                                    fill_rect(
                                        fb,
                                        x + 7 + (if link > 4 { sway } else { 0 }),
                                        y + TILE + link,
                                        2,
                                        2,
                                        if (link / 4) % 2 == 0 { 0x4E536B } else { 0x242636 },
                                    );
                                }
                            }
                        }
                    }

                    // Exposed floor cap: beveled overhanging stone lip + biome surface dressing
                    if top_air {
                        fill_rect(fb, x, y, TILE, 3, b.stone_hi);
                        fill_rect(fb, x, y, TILE, 1, tint(b.stone_hi, 38));
                        fill_rect(fb, x, y + 3, TILE, 1, mortar);
                        fill_rect(fb, x, y + 4, TILE, 1, tint(base, -10));
                        // Carved capstone segment seam matching masonry below
                        put_px(fb, x + v1, y + 1, mortar);
                        put_px(fb, x + v1, y + 2, mortar);
                        if left_air {
                            put_px(fb, x, y, 0x120A18);
                            put_px(fb, x + 1, y, tint(b.stone_hi, 52));
                        }
                        if right_air {
                            put_px(fb, x + TILE - 1, y, 0x120A18);
                            put_px(fb, x + TILE - 2, y, tint(b.stone_hi, 52));
                        }
                        if b.id == 0 || b.id == 4 {
                            fill_rect(fb, x, y, TILE, 2, 0xE6F8FF);
                            fill_rect(fb, x, y, TILE, 1, 0xFFFFFF);
                            if h % 2 == 0 {
                                fill_rect(fb, x + 2, y + 2, 6, 2, 0xB8DDF0);
                                fill_rect(fb, x + 3, y + 4, 3, 1, 0x8AC4E0);
                                put_px(fb, x + 4, y + 5, 0x73B2D4);
                            } else if h % 3 == 0 {
                                fill_rect(fb, x + 9, y + 2, 5, 2, 0xB8DDF0);
                                put_px(fb, x + 11, y + 4, 0x8AC4E0);
                            }
                            if h % 9 == 0 {
                                fill_rect(fb, x + 4, y - 1, 6, 1, 0xE6F8FF);
                                put_px(fb, x + 6, y - 2, 0xFFFFFF);
                            }
                        } else if b.id == 1 {
                            if h % 3 == 0 {
                                fill_rect(fb, x + 2, y, 8, 2, 0x4E8778);
                                fill_rect(fb, x + 3, y, 5, 1, 0x6AA894);
                                put_px(fb, x + 3, y + 2, 0x355E54);
                                put_px(fb, x + 7, y + 2, 0x355E54);
                                if h % 6 == 0 {
                                    put_px(fb, x + 4, y + 3, 0x2B4A42);
                                }
                            }
                            if h % 17 == 0 && !left_air && !right_air {
                                fill_rect(fb, x + 7, y - 4, 2, 4, 0xD8CCB8);
                                let fl = if (tick / 6 + h) % 2 == 0 { 0xFFD23F } else { 0xFF9F43 };
                                put_px(fb, x + 7, y - 5, fl);
                                put_px(fb, x + 8, y - 6, 0xFFF8D6);
                                radial_glow(fb, x + 8, y - 5, 9, 0xFF9F43, 38);
                            } else if h % 11 == 0 && !left_air && !right_air {
                                fill_rect(fb, x + 5, y - 2, 3, 2, base);
                                put_px(fb, x + 6, y - 2, b.stone_hi);
                            }
                        } else if b.id == 2 && h % 5 == 0 {
                            fill_rect(fb, x + 3, y, 8, 1, 0x6AA8CC);
                            put_px(fb, x + 5, y + 1, 0x4B7E9E);
                            put_px(fb, x + 6, y + 2, 0x355A73);
                        } else if b.id == 3 {
                            if h % 4 == 0 {
                                fill_rect(fb, x + 3, y, 6, 1, 0xFF8838);
                                put_px(fb, x + 4, y, 0xFFD27A);
                            }
                            if h % 13 == 0 && !left_air && !right_air {
                                let glow = if (tick / 10 + h) % 2 == 0 { 0xFF8838 } else { 0xB83D18 };
                                fill_rect(fb, x + 6, y - 1, 3, 1, glow);
                            }
                        }
                    }
                }
                RoomTile::Platform => {
                    let is_exit_grate = down_open
                        && ty == rh - 2
                        && room.doors.iter().any(|d| {
                            d.side == crate::world::DoorSide::Down
                                && tx >= d.pos as i32
                                && tx <= d.pos as i32 + 3
                        });
                    if is_exit_grate {
                        let pulse = if (tick / 10) % 2 == 0 { 0x9DEFFF } else { 0x42C8E8 };
                        fill_rect(fb, x, y, TILE, 6, 0x162936);
                        fill_rect(fb, x + 2, y + 1, TILE - 4, 3, pulse);
                        fill_rect(fb, x + 4, y + 2, 2, 2, 0xFFFFFF);
                    } else {
                        let left_plat = at(tx - 1, ty) == RoomTile::Platform;
                        let right_plat = at(tx + 1, ty) == RoomTile::Platform;
                        let left_solid = at(tx - 1, ty) == RoomTile::Solid;
                        let right_solid = at(tx + 1, ty) == RoomTile::Solid;
                        fill_rect(fb, x, y, TILE, 7, b.stone_edge);
                        fill_rect(fb, x + 1, y + 1, TILE - 2, 3, b.plat_top);
                        fill_rect(fb, x + 1, y + 1, TILE - 2, 1, tint(b.plat_top, 38));
                        if b.id == 0 || b.id == 4 {
                            fill_rect(fb, x + 1, y, TILE - 2, 1, 0xE6F8FF);
                        }
                        fill_rect(fb, x + 1, y + 4, TILE - 2, 2, b.plat_bot);
                        // Iron corner rivets on outer end-caps so beams feel bolted & handcrafted
                        if !left_plat {
                            fill_rect(fb, x, y, 2, 8, tint(b.stone_edge, 14));
                            put_px(fb, x + 1, y + 2, 0xB8C0D0);
                            if !left_solid {
                                // Subtle diagonal knee-brace underneath left end
                                fill_rect(fb, x + 3, y + 7, 3, 2, b.stone_edge);
                                fill_rect(fb, x + 2, y + 9, 2, 2, b.stone_edge);
                            }
                        }
                        if !right_plat {
                            fill_rect(fb, x + TILE - 2, y, 2, 8, tint(b.stone_edge, 14));
                            put_px(fb, x + TILE - 2, y + 2, 0xB8C0D0);
                            if !right_solid {
                                // Subtle diagonal knee-brace underneath right end
                                fill_rect(fb, x + TILE - 6, y + 7, 3, 2, b.stone_edge);
                                fill_rect(fb, x + TILE - 4, y + 9, 2, 2, b.stone_edge);
                            }
                        }
                        if left_plat && right_plat && tx % 2 == 0 {
                            // Subtle vertical plank join / iron bolt along span
                            fill_rect(fb, x + 7, y + 1, 1, 5, b.stone_edge);
                            put_px(fb, x + 2, y + 2, tint(b.plat_top, 52));
                        }
                        // Faint upward iron suspension chains on Undercroft & Kiln platforms
                        if (b.id == 2 || b.id == 3) && (!left_plat || !right_plat) && ty > 3 {
                            let start_y = (2 * TILE - cam_yi + sy_off).max(0);
                            if !left_plat {
                                let cx = x + 4;
                                for cy in (start_y..y).step_by(6) {
                                    fill_rect_alpha(fb, cx, cy, 1, 3, 0x7A8499, 78);
                                }
                            }
                            if !right_plat {
                                let cx = x + TILE - 5;
                                for cy in (start_y..y).step_by(6) {
                                    fill_rect_alpha(fb, cx, cy, 1, 3, 0x7A8499, 78);
                                }
                            }
                        }
                    }
                }
                RoomTile::Spike => {
                    // Riveted forged-iron base plate + twin beveled steel blades with crimson glints
                    fill_rect(fb, x, y + 12, TILE, 4, 0x120A18);
                    fill_rect(fb, x + 1, y + 13, TILE - 2, 2, 0x3D3E4D);
                    fill_rect(fb, x + 1, y + 13, TILE - 2, 1, 0x62677A);
                    put_px(fb, x + 2, y + 14, 0x99A3BA);
                    put_px(fb, x + 7, y + 14, 0x99A3BA);
                    put_px(fb, x + 8, y + 14, 0x99A3BA);
                    put_px(fb, x + 13, y + 14, 0x99A3BA);
                    for i in 0..2i32 {
                        let bx = x + i * 8;
                        for r in 0..10i32 {
                            let w = (r * 6) / 9 + 1;
                            let ox = (7 - w) / 2;
                            let sy = y + 3 + r;
                            // Dark ink outline clamped strictly inside [x, x + TILE - 1]
                            if bx + ox - 1 >= x {
                                put_px(fb, bx + ox - 1, sy, 0x120A18);
                            }
                            if bx + ox + w < x + TILE {
                                put_px(fb, bx + ox + w, sy, 0x120A18);
                            }
                            let mid_c = if r < 2 { 0xFF5A5A } else if r < 5 { 0xB8C2D6 } else { 0x7A8499 };
                            let hi_c = if r < 2 { 0xFFF2B8 } else { 0xEAF2FF };
                            let sh_c = if r < 2 { 0xC42B3E } else { 0x454A5E };
                            fill_rect(fb, bx + ox, sy, w, 1, mid_c);
                            put_px(fb, bx + ox, sy, hi_c);
                            if w >= 2 {
                                put_px(fb, bx + ox + w - 1, sy, sh_c);
                            }
                        }
                        put_px(fb, bx + 3, y + 2, 0xFFF2B8);
                    }
                }
                RoomTile::PrismSlash | RoomTile::PrismBackslash => {
                    let slash = t == RoomTile::PrismSlash;
                    let cx = x + TILE / 2;
                    let cy = y + TILE / 2;
                    let pulse = ((tick / 12) % 2) as i32;
                    let glint_k = ((tick / 5) % 16) as i32;
                    radial_glow(fb, cx, cy, 13 + pulse, 0x7CF3FF, 46);
                    // Faceted cyan crystalline 45-degree mirror wedge with crisp dark ink backing
                    if slash {
                        fill_triangle(fb, x, y + TILE - 1, x + TILE - 1, y + TILE - 1, x + TILE - 1, y, 0x0E1A2B);
                        fill_triangle(fb, x + 2, y + TILE - 2, x + TILE - 2, y + TILE - 2, x + TILE - 2, y + 2, 0x1D5C85);
                        fill_triangle(fb, x + 5, y + TILE - 3, x + TILE - 3, y + TILE - 3, x + TILE - 3, y + 5, 0x3BA2D9);
                        fill_triangle(fb, x + 10, y + TILE - 3, x + TILE - 3, y + TILE - 3, x + TILE - 3, y + 10, 0x7ADDF5);
                        // Crisp dark frame on bottom/right edges
                        fill_rect(fb, x, y + TILE - 1, TILE, 1, 0x120A18);
                        fill_rect(fb, x + TILE - 1, y, 1, TILE, 0x120A18);
                        for k in 0..TILE {
                            put_px(fb, x + k, y + TILE - 1 - k, if (k - glint_k).abs() <= 1 { 0xFFFFFF } else { 0xD8FAFF });
                            if k + 1 < TILE && k < TILE - 1 {
                                put_px(fb, x + k + 1, y + TILE - 1 - k, 0x8BEBFF);
                            }
                        }
                    } else {
                        fill_triangle(fb, x, y, x, y + TILE - 1, x + TILE - 1, y + TILE - 1, 0x0E1A2B);
                        fill_triangle(fb, x + 1, y + 2, x + 1, y + TILE - 2, x + TILE - 3, y + TILE - 2, 0x1D5C85);
                        fill_triangle(fb, x + 2, y + 5, x + 2, y + TILE - 3, x + TILE - 6, y + TILE - 3, 0x3BA2D9);
                        fill_triangle(fb, x + 2, y + 10, x + 2, y + TILE - 3, x + TILE - 10, y + TILE - 3, 0x7ADDF5);
                        fill_rect(fb, x, y + TILE - 1, TILE, 1, 0x120A18);
                        fill_rect(fb, x, y, 1, TILE, 0x120A18);
                        for k in 0..TILE {
                            put_px(fb, x + k, y + k, if (k - glint_k).abs() <= 1 { 0xFFFFFF } else { 0xD8FAFF });
                            if k > 0 {
                                put_px(fb, x + k - 1, y + k, 0x8BEBFF);
                            }
                        }
                    }
                }
                RoomTile::KickerRight | RoomTile::KickerLeft => {
                    let right = t == RoomTile::KickerRight;
                    let hi = if (tick / 10) % 2 == 0 { 0xFFF2A6 } else { 0xFFB042 };
                    radial_glow(fb, x + TILE / 2, y + TILE / 2, 13, 0xFFB042, 34);
                    // Timber trestle ramp + X-brace struts + rivets + warm brass-capped ski lip
                    if right {
                        fill_triangle(fb, x, y + TILE - 1, x + TILE - 1, y + TILE - 1, x + TILE - 1, y, 0x1E110A);
                        fill_triangle(fb, x + 2, y + TILE - 2, x + TILE - 2, y + TILE - 2, x + TILE - 2, y + 2, 0x59341D);
                        // Recessed dark truss pocket inside ramp
                        fill_triangle(fb, x + 5, y + TILE - 3, x + TILE - 4, y + TILE - 3, x + TILE - 4, y + 6, 0x2B180E);
                        // Timber support post & cross-strut
                        fill_rect(fb, x + TILE - 3, y + 2, 2, TILE - 2, 0x4A2B18);
                        fill_rect(fb, x + TILE - 1, y, 1, TILE, 0x120A18);
                        fill_rect(fb, x + 8, y + 9, 2, TILE - 9, 0x6E4225);
                        fill_rect(fb, x, y + TILE - 2, TILE, 1, 0x7A4B2A);
                        fill_rect(fb, x, y + TILE - 1, TILE, 1, 0x120A18);
                        put_px(fb, x + 13, y + 14, 0xB89B74);
                        put_px(fb, x + 8, y + 14, 0xB89B74);
                        for k in 0..TILE {
                            let ry = y + TILE - 1 - k;
                            put_px(fb, x + k, ry, hi);
                            if ry + 1 < y + TILE {
                                put_px(fb, x + k, ry + 1, 0xE6A82E);
                            }
                            if ry + 2 < y + TILE {
                                put_px(fb, x + k, ry + 2, 0x8F561A);
                            }
                        }
                        // Animated upward-right boost arrow chevron floating just above the ramp
                        let ax = x + 3;
                        let ay = y + 2 - ((tick / 12) % 2) as i32;
                        put_px(fb, ax, ay, hi);
                        put_px(fb, ax + 1, ay, hi);
                        put_px(fb, ax + 2, ay, hi);
                        put_px(fb, ax + 2, ay + 1, hi);
                        put_px(fb, ax + 2, ay + 2, hi);
                    } else {
                        fill_triangle(fb, x, y, x, y + TILE - 1, x + TILE - 1, y + TILE - 1, 0x1E110A);
                        fill_triangle(fb, x + 1, y + 2, x + 1, y + TILE - 2, x + TILE - 3, y + TILE - 2, 0x59341D);
                        fill_triangle(fb, x + 3, y + 6, x + 3, y + TILE - 3, x + TILE - 6, y + TILE - 3, 0x2B180E);
                        fill_rect(fb, x + 1, y + 2, 2, TILE - 2, 0x4A2B18);
                        fill_rect(fb, x, y, 1, TILE, 0x120A18);
                        fill_rect(fb, x + 6, y + 9, 2, TILE - 9, 0x6E4225);
                        fill_rect(fb, x, y + TILE - 2, TILE, 1, 0x7A4B2A);
                        fill_rect(fb, x, y + TILE - 1, TILE, 1, 0x120A18);
                        put_px(fb, x + 2, y + 14, 0xB89B74);
                        put_px(fb, x + 7, y + 14, 0xB89B74);
                        for k in 0..TILE {
                            let ry = y + k;
                            put_px(fb, x + k, ry, hi);
                            if ry + 1 < y + TILE {
                                put_px(fb, x + k, ry + 1, 0xE6A82E);
                            }
                            if ry + 2 < y + TILE {
                                put_px(fb, x + k, ry + 2, 0x8F561A);
                            }
                        }
                        let ax = x + 10;
                        let ay = y + 2 - ((tick / 12) % 2) as i32;
                        put_px(fb, ax, ay, hi);
                        put_px(fb, ax + 1, ay, hi);
                        put_px(fb, ax + 2, ay, hi);
                        put_px(fb, ax, ay + 1, hi);
                        put_px(fb, ax, ay + 2, hi);
                    }
                }
                RoomTile::SlopeUpRight | RoomTile::SlopeUpLeft => {
                    // Textured chiseled running-bond stone wedge blended seamlessly with adjacent Solid caps.
                    let up_right = t == RoomTile::SlopeUpRight;
                    let rim_hi = if b.id == 0 || b.id == 4 {
                        0xFFFFFF
                    } else {
                        tint(b.stone_hi, 38)
                    };
                    let rim_mid = if b.id == 0 || b.id == 4 {
                        0xC8E8FA
                    } else {
                        b.stone_hi
                    };
                    let h = tile_hash(tx, ty, b.id as u32 + 37);
                    let mortar = tint(b.stone_edge, -10);
                    let (base, face) = (tint(b.stone_dark, -4), tint(b.stone_mid, -5));
                    for row in 0..TILE {
                        let start_x = if up_right { TILE - 1 - row } else { 0 };
                        let end_x = if up_right { TILE - 1 } else { row };
                        let row_col = if row < 8 { face } else { base };
                        for cx in start_x..=end_x {
                            let d = if up_right { cx - start_x } else { end_x - cx };
                            let mx = if up_right { cx } else { TILE - 1 - cx };
                            let col = if d == 0 {
                                rim_hi
                            } else if d == 1 {
                                rim_mid
                            } else if d == 2 {
                                b.stone_edge
                            } else if row == 8 || (row > 8 && mx == 7) || (row < 8 && mx == 11) {
                                mortar
                            } else if d == 3 {
                                tint(b.stone_hi, -22)
                            } else if (h + cx as u32 + row as u32) % 9 == 0 {
                                tint(row_col, -6)
                            } else {
                                row_col
                            };
                            put_px(fb, x + cx, y + row, col);
                        }
                    }
                    // Moss tufts on Ashen Belfry slopes
                    if b.id == 1 && h % 2 == 0 {
                        for k in (4..12).step_by(3) {
                            let mx = if up_right { x + k } else { x + TILE - 1 - k };
                            let my = y + TILE - 1 - k;
                            put_px(fb, mx, my, 0x6AA894);
                            put_px(fb, mx, my + 1, 0x355E54);
                        }
                    }
                }
                RoomTile::Air => {}
            }
        }
    }
}

/// Parallax foreground atmospheric depth layer: subtle drifting hanging chain silhouettes,
/// soft bottom-edge depth mist (hidden on boss arenas so HP bar stays crisp), and twilight motes.
pub fn draw_foreground_silhouettes(fb: &mut [u32], b: Biome, kind: RoomKind, cam_x: f32, tick: u32) {
    let fg_par = -((cam_x * 1.28).round() as i32);
    // Subtle dark corner framing only at extreme left/right viewport edges (never over center playfield or minimap!)
    if matches!(b.id, 1..=3) {
        fill_rect_alpha(fb, 0, 0, 8, SCREEN_H as i32, b.pillar_color, 44);
        fill_rect_alpha(fb, SCREEN_W as i32 - 8, 0, 8, SCREEN_H as i32, b.pillar_color, 44);
        // Subtle short hanging chain silhouettes near upper ceiling only (away from top-right minimap)
        let ch_x = (fg_par + 140).rem_euclid(340) + 16;
        if ch_x < SCREEN_W as i32 - 96 {
            for link in (0..32).step_by(6) {
                fill_rect_alpha(fb, ch_x, link, 2, 4, b.pillar_color, 52);
            }
        }
    }
    // Gentle atmospheric bottom-edge depth mist band (suppressed in Boss rooms for crisp HP bar & floor)
    if kind != RoomKind::Boss {
        fill_rect_alpha(fb, 0, SCREEN_H as i32 - 14, SCREEN_W as i32, 14, b.pillar_color, 34);
    }
    for i in 0..6u32 {
        let bx = ((i * 97 + 23) as i32 + fg_par / 2).rem_euclid(SCREEN_W as i32 + 30) - 15;
        let by = SCREEN_H as i32 - 14 - (((tick + i * 41) % (SCREEN_H as u32 - 28)) as i32);
        let sway = ((tick as f32 * 0.04 + i as f32 * 1.7).sin() * 6.0) as i32;
        fill_circle_alpha(fb, bx + sway, by, 2 + (i % 2) as i32, b.mote_color, 36);
    }
}
