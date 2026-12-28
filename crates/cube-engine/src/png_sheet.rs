//! Zero-dependency runtime RGBA sprite override bank (`assets/sprites/*.png`).
//! Drop PNGs exported from Aseprite (or any pixel art editor) into `assets/sprites/`
//! and press F5 in-game to hot-reload them live!

use crate::font::{put_px, SCREEN_H, SCREEN_W};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum SpriteKey {
    Cube = 0,
    Ashton = 1,
    Merchant = 2,
    KilnWarden = 3,
    AshHusk = 4,
    CenserWisp = 5,
    ShieldAcolyte = 6,
    KilnBrute = 7,
    KilnWardenTelegraph = 8,
    KilnWardenLeap = 9,
    KilnWardenStagger = 10,
    KilnWardenSwing = 11,
    TarnishedBell = 12,
    CryoFont = 13,
    RuneTablet = 14,
    RimeBarrier = 15,
    AshUrn = 16,
    GateLever = 17,
    Pedestal = 18,
    WallTorch = 19,
    TilesBelfry = 20,
    TilesSpecial = 21,
}

pub const SPRITE_KEY_COUNT: usize = 22;

#[derive(Clone)]
pub struct SpriteImage {
    pub w: usize,
    pub h: usize,
    pub frames: usize,
    pub rows: usize,
    pub frame_w: usize,
    pub frame_h: usize,
    /// `0xAARRGGBB`
    pub pixels: Vec<u32>,
}

#[derive(Clone)]
pub struct SpriteBank {
    slots: [Option<SpriteImage>; SPRITE_KEY_COUNT],
}

impl Default for SpriteBank {
    fn default() -> Self {
        Self::new()
    }
}

impl SpriteBank {
    pub fn new() -> Self {
        Self {
            slots: std::array::from_fn(|_| None),
        }
    }

    pub fn set_rgba(&mut self, key: SpriteKey, w: usize, h: usize, rgba: &[u8]) -> bool {
        self.set_strip_rgba(key, w, h, 1, rgba)
    }

    /// Load a horizontal multi-frame sprite strip (`frames >= 1`, `w` evenly divisible by `frames`).
    pub fn set_strip_rgba(
        &mut self,
        key: SpriteKey,
        w: usize,
        h: usize,
        frames: usize,
        rgba: &[u8],
    ) -> bool {
        self.set_grid_rgba(key, w, h, frames, 1, rgba)
    }

    /// Load a 2D sprite sheet grid (`cols` frames per row, `rows` animation rows).
    pub fn set_grid_rgba(
        &mut self,
        key: SpriteKey,
        w: usize,
        h: usize,
        cols: usize,
        rows: usize,
        rgba: &[u8],
    ) -> bool {
        let cols = cols.max(1);
        let rows = rows.max(1);
        let Some(px_count) = w.checked_mul(h) else {
            return false;
        };
        let Some(byte_len) = px_count.checked_mul(4) else {
            return false;
        };
        if w == 0 || h == 0 || w > 2048 || h > 2048 || w < cols || h < rows || rgba.len() < byte_len {
            return false;
        }
        let frame_w = w / cols;
        let frame_h = h / rows;
        let mut pixels = Vec::with_capacity(px_count);
        for i in 0..px_count {
            let o = i * 4;
            let a = rgba[o + 3] as u32;
            let r = rgba[o] as u32;
            let g = rgba[o + 1] as u32;
            let b = rgba[o + 2] as u32;
            pixels.push((a << 24) | (r << 16) | (g << 8) | b);
        }
        self.slots[key as usize] = Some(SpriteImage {
            w,
            h,
            frames: cols,
            rows,
            frame_w,
            frame_h,
            pixels,
        });
        true
    }

    pub fn has(&self, key: SpriteKey) -> bool {
        self.slots[key as usize].is_some()
    }

    pub fn frame_count(&self, key: SpriteKey) -> usize {
        self.slots[key as usize].as_ref().map(|s| s.frames).unwrap_or(0)
    }

    pub fn row_count(&self, key: SpriteKey) -> usize {
        self.slots[key as usize].as_ref().map(|s| s.rows).unwrap_or(0)
    }

    /// Blit a single `(col, row)` cell of a 2D sprite sheet anchored at top-left `(x0, y0)` (ideal for `16×16` tiles).
    #[allow(clippy::too_many_arguments)]
    pub fn blit_grid_top_left(
        &self,
        key: SpriteKey,
        fb: &mut [u32],
        x0: i32,
        y0: i32,
        col: usize,
        row: usize,
        flip_x: bool,
    ) -> bool {
        let Some(img) = &self.slots[key as usize] else {
            return false;
        };
        let fi = col % img.frames;
        let ri = row % img.rows;
        let fx0 = fi * img.frame_w;
        let fy0 = ri * img.frame_h;
        let fw = img.frame_w;
        let fh = img.frame_h;
        for py in 0..fh {
            let dy = y0 + py as i32;
            if dy < 0 || dy >= SCREEN_H as i32 {
                continue;
            }
            let src_row = (fy0 + py) * img.w;
            for px in 0..fw {
                let sx = fx0 + if flip_x { fw - 1 - px } else { px };
                let dx = x0 + px as i32;
                if dx < 0 || dx >= SCREEN_W as i32 {
                    continue;
                }
                let p = img.pixels[src_row + sx];
                if ((p >> 24) & 0xFF) >= 128 {
                    put_px(fb, dx, dy, p & 0x00FF_FFFF);
                }
            }
        }
        true
    }

    /// Blit a single `(col, row)` cell of a 2D sprite sheet anchored at bottom-center `(cx, by)`.
    #[allow(clippy::too_many_arguments)]
    pub fn blit_grid_bottom_center(
        &self,
        key: SpriteKey,
        fb: &mut [u32],
        cx: i32,
        by: i32,
        col: usize,
        row: usize,
        flip_x: bool,
        flash_white: bool,
    ) -> bool {
        let Some(img) = &self.slots[key as usize] else {
            return false;
        };
        let fi = col % img.frames;
        let ri = row % img.rows;
        let fx0 = fi * img.frame_w;
        let fy0 = ri * img.frame_h;
        let fw = img.frame_w;
        let fh = img.frame_h;
        let x0 = cx - (fw as i32) / 2;
        let y0 = by - fh as i32;
        for py in 0..fh {
            let dy = y0 + py as i32;
            if dy < 0 || dy >= SCREEN_H as i32 {
                continue;
            }
            let src_row = (fy0 + py) * img.w;
            for px in 0..fw {
                let sx = fx0 + if flip_x { fw - 1 - px } else { px };
                let dx = x0 + px as i32;
                if dx < 0 || dx >= SCREEN_W as i32 {
                    continue;
                }
                let p = img.pixels[src_row + sx];
                let a = (p >> 24) & 0xFF;
                if a >= 128 {
                    let col_px = if flash_white { 0xFFFFFF } else { p & 0x00FF_FFFF };
                    put_px(fb, dx, dy, col_px);
                }
            }
        }
        true
    }

    /// Blit a single frame of a custom PNG sprite anchored at bottom-center `(cx, by)`.
    #[allow(clippy::too_many_arguments)]
    pub fn blit_frame_bottom_center(
        &self,
        key: SpriteKey,
        fb: &mut [u32],
        cx: i32,
        by: i32,
        frame_idx: usize,
        flip_x: bool,
        flash_white: bool,
    ) -> bool {
        self.blit_grid_bottom_center(key, fb, cx, by, frame_idx, 0, flip_x, flash_white)
    }

    /// Blit frame 0 of a custom PNG sprite anchored at bottom-center `(cx, by)` with optional horizontal flip.
    pub fn blit_bottom_center(
        &self,
        key: SpriteKey,
        fb: &mut [u32],
        cx: i32,
        by: i32,
        flip_x: bool,
        flash_white: bool,
    ) -> bool {
        self.blit_frame_bottom_center(key, fb, cx, by, 0, flip_x, flash_white)
    }

    /// Blit frame 0 of a custom PNG sprite clipped neatly inside a dialogue portrait box `(x, y, box_w, box_h)`.
    #[allow(clippy::too_many_arguments)]
    pub fn blit_portrait_clipped(
        &self,
        key: SpriteKey,
        fb: &mut [u32],
        x: i32,
        y: i32,
        box_w: i32,
        box_h: i32,
        flip_x: bool,
        top_crop: bool,
        y_offset: i32,
    ) -> bool {
        let Some(img) = &self.slots[key as usize] else {
            return false;
        };
        let fw = img.frame_w;
        let x0 = x + (box_w - fw as i32) / 2;
        let y0 = if top_crop {
            y + 2 + y_offset
        } else {
            y + (box_h - img.h as i32) / 2 + y_offset
        };
        let min_x = x.max(0);
        let max_x = (x + box_w).min(SCREEN_W as i32);
        let min_y = y.max(0);
        let max_y = (y + box_h).min(SCREEN_H as i32);
        for py in 0..img.h {
            let dy = y0 + py as i32;
            if dy < min_y || dy >= max_y {
                continue;
            }
            for px in 0..fw {
                let dx = x0 + px as i32;
                if dx < min_x || dx >= max_x {
                    continue;
                }
                let sx = if flip_x { fw - 1 - px } else { px };
                let p = img.pixels[py * img.w + sx];
                if ((p >> 24) & 0xFF) >= 128 {
                    put_px(fb, dx, dy, p & 0x00FF_FFFF);
                }
            }
        }
        true
    }

    /// Blit a specific `(col, row)` cell of a 2D sprite sheet anchored at bottom-center `(cx, by)` with nearest-neighbor
    /// rotation, squash/stretch, and horizontal flip.
    #[allow(clippy::too_many_arguments)]
    pub fn blit_grid_bottom_center_transformed(
        &self,
        key: SpriteKey,
        fb: &mut [u32],
        cx: i32,
        by: i32,
        col: usize,
        row: usize,
        flip_x: bool,
        flash_white: bool,
        angle_rad: f32,
        scale_x: f32,
        scale_y: f32,
    ) -> bool {
        let Some(img) = &self.slots[key as usize] else {
            return false;
        };
        if angle_rad.abs() < 0.02
            && (scale_x - 1.0).abs() < 0.03
            && (scale_y - 1.0).abs() < 0.03
        {
            return self.blit_grid_bottom_center(key, fb, cx, by, col, row, flip_x, flash_white);
        }
        let fi = col % img.frames;
        let ri = row % img.rows;
        let fx0 = fi * img.frame_w;
        let fy0 = ri * img.frame_h;
        let fw = img.frame_w;
        let fh = img.frame_h;
        let sx_inv = 1.0 / scale_x.clamp(0.18, 2.5);
        let sy_inv = 1.0 / scale_y.clamp(0.18, 2.5);
        let cos_a = (-angle_rad).cos();
        let sin_a = (-angle_rad).sin();
        let pivot_y = (by as f32) - (fh as f32) * scale_y * 0.5;
        let bound = ((fw.max(fh) as f32) * scale_x.max(scale_y) * 0.9 + 4.0).ceil() as i32;
        let hw = fw as f32 * 0.5;
        let hh = fh as f32 * 0.5;

        for dy in (pivot_y as i32 - bound)..=(pivot_y as i32 + bound) {
            if dy < 0 || dy >= SCREEN_H as i32 {
                continue;
            }
            let ry = dy as f32 - pivot_y;
            for dx in (cx - bound)..=(cx + bound) {
                if dx < 0 || dx >= SCREEN_W as i32 {
                    continue;
                }
                let rx = dx as f32 - cx as f32;
                let ux = (rx * cos_a - ry * sin_a) * sx_inv + hw;
                let uy = (rx * sin_a + ry * cos_a) * sy_inv + hh;
                if ux < 0.0 || uy < 0.0 || ux >= fw as f32 || uy >= fh as f32 {
                    continue;
                }
                let mut ix = ux as usize;
                let iy = uy as usize;
                if flip_x {
                    ix = fw - 1 - ix;
                }
                let p = img.pixels[(fy0 + iy) * img.w + fx0 + ix];
                if ((p >> 24) & 0xFF) >= 128 {
                    let col_px = if flash_white { 0xFFFFFF } else { p & 0x00FF_FFFF };
                    put_px(fb, dx, dy, col_px);
                }
            }
        }
        true
    }

    /// Blit a specific frame of a custom PNG sprite anchored at bottom-center `(cx, by)` with nearest-neighbor
    /// rotation, squash/stretch, and horizontal flip.
    #[allow(clippy::too_many_arguments)]
    pub fn blit_frame_bottom_center_transformed(
        &self,
        key: SpriteKey,
        fb: &mut [u32],
        cx: i32,
        by: i32,
        frame_idx: usize,
        flip_x: bool,
        flash_white: bool,
        angle_rad: f32,
        scale_x: f32,
        scale_y: f32,
    ) -> bool {
        self.blit_grid_bottom_center_transformed(
            key,
            fb,
            cx,
            by,
            frame_idx,
            0,
            flip_x,
            flash_white,
            angle_rad,
            scale_x,
            scale_y,
        )
    }

    /// Blit frame 0 of a custom PNG sprite anchored at bottom-center `(cx, by)` with nearest-neighbor
    /// rotation (for 45-degree slope locking & mid-air spins), squash/stretch, and horizontal flip.
    #[allow(clippy::too_many_arguments)]
    pub fn blit_bottom_center_transformed(
        &self,
        key: SpriteKey,
        fb: &mut [u32],
        cx: i32,
        by: i32,
        flip_x: bool,
        flash_white: bool,
        angle_rad: f32,
        scale_x: f32,
        scale_y: f32,
    ) -> bool {
        self.blit_frame_bottom_center_transformed(
            key,
            fb,
            cx,
            by,
            0,
            flip_x,
            flash_white,
            angle_rad,
            scale_x,
            scale_y,
        )
    }
}
