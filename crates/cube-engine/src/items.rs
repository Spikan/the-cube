//! 8 bespoke physical Relics designed for THE CUBE (`480×270` crisp 10×10 icons).

use crate::font::{fill_rect, put_px, stroke_rect};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ItemId {
    RimeHeart,
    QuicksilverGlaze,
    IroncladRime,
    BellClapper,
    GlacierCore,
    /// Reserved for Zone 2+ (Clockwork Keep): intentionally excluded from Zone 1 pedestals.
    MirrorShades,
    GildedFrost,
    SpireKeystone,
    RefractionLens,
}

impl ItemId {
    pub const ALL: [ItemId; 9] = [
        ItemId::RimeHeart,
        ItemId::QuicksilverGlaze,
        ItemId::IroncladRime,
        ItemId::BellClapper,
        ItemId::GlacierCore,
        ItemId::MirrorShades,
        ItemId::GildedFrost,
        ItemId::SpireKeystone,
        ItemId::RefractionLens,
    ];

    pub fn name(self) -> &'static str {
        match self {
            ItemId::RimeHeart => "Rime Heart",
            ItemId::QuicksilverGlaze => "Quicksilver Glaze",
            ItemId::IroncladRime => "Ironclad Rime",
            ItemId::BellClapper => "Resonant Clapper",
            ItemId::GlacierCore => "Glacier Core",
            ItemId::MirrorShades => "Mirror Shades",
            ItemId::GildedFrost => "Gilded Frost",
            ItemId::SpireKeystone => "Spire Keystone",
            ItemId::RefractionLens => "Refraction Lens",
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            ItemId::RimeHeart => "+1 Max Frost Vessel & heal",
            ItemId::QuicksilverGlaze => "2x Air-Launch + faster slide",
            ItemId::IroncladRime => "+2 Frost Armor at Font",
            ItemId::BellClapper => "Bell/Wisp bounces pulse wave",
            ItemId::GlacierCore => "+1 Tackle & Launch dmg",
            ItemId::MirrorShades => "Slide-parry shots: 4 dmg & +1 Armor",
            ItemId::GildedFrost => "2x Gold from coffers & foes",
            ItemId::SpireKeystone => "Belfry Keystone: +1 dmg & speed",
            ItemId::RefractionLens => "Longer Aim arc · +1 Bank Shot dmg",
        }
    }

    pub fn color(self) -> u32 {
        match self {
            ItemId::RimeHeart => 0x62D8FF,
            ItemId::QuicksilverGlaze => 0x70FFDF,
            ItemId::IroncladRime => 0x94B8FF,
            ItemId::BellClapper => 0xFFE27A,
            ItemId::GlacierCore => 0x9DEFFF,
            ItemId::MirrorShades => 0xE2C8FF,
            ItemId::GildedFrost => 0xFFC947,
            ItemId::SpireKeystone => 0xFFF2A6,
            ItemId::RefractionLens => 0x7CF3FF,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Stats {
    pub max_hp: i32,
    pub bonus_damage: i32,
    pub skate_bonus: f32,
    pub launch_bonus: f32,
    pub base_armor: i32,
    pub bell_shockwave: bool,
    pub mirror_parry: bool,
    pub refraction_lens: bool,
    pub double_gold: bool,
}

impl Stats {
    pub fn from_items(items: &[ItemId]) -> Self {
        let mut s = Self {
            max_hp: 6,
            bonus_damage: 0,
            skate_bonus: 0.0,
            launch_bonus: 0.0,
            base_armor: 1,
            bell_shockwave: false,
            mirror_parry: false,
            refraction_lens: false,
            double_gold: false,
        };
        for &it in items {
            match it {
                ItemId::RimeHeart => s.max_hp += 1,
                ItemId::QuicksilverGlaze => {
                    s.skate_bonus += 0.55;
                    s.launch_bonus += 0.75;
                }
                ItemId::IroncladRime => s.base_armor += 2,
                ItemId::BellClapper => s.bell_shockwave = true,
                ItemId::GlacierCore => s.bonus_damage += 1,
                ItemId::MirrorShades => s.mirror_parry = true,
                ItemId::RefractionLens => s.refraction_lens = true,
                ItemId::GildedFrost => s.double_gold = true,
                ItemId::SpireKeystone => {
                    s.bonus_damage += 1;
                    s.skate_bonus += 0.35;
                    s.launch_bonus += 0.45;
                }
            }
        }
        s
    }
}

pub fn draw_item_icon(fb: &mut [u32], x: i32, y: i32, id: ItemId) {
    let col = id.color();
    let ink = 0x120A18;
    // Free-floating crisp dark-ink-outlined 12x12 pixel-art relics (no clunky square box!)
    match id {
        ItemId::RimeHeart => {
            // Faceted glowing crystal heart
            fill_rect(fb, x + 1, y + 1, 4, 2, ink);
            fill_rect(fb, x + 5, y + 1, 4, 2, ink);
            fill_rect(fb, x, y + 2, 10, 4, ink);
            fill_rect(fb, x + 1, y + 6, 8, 2, ink);
            fill_rect(fb, x + 3, y + 8, 4, 2, ink);
            fill_rect(fb, x + 2, y + 2, 2, 2, col);
            fill_rect(fb, x + 6, y + 2, 2, 2, col);
            fill_rect(fb, x + 1, y + 3, 8, 3, col);
            fill_rect(fb, x + 2, y + 6, 6, 1, 0x3596D9);
            fill_rect(fb, x + 4, y + 7, 2, 2, 0x266FA8);
            put_px(fb, x + 2, y + 2, 0xFFFFFF);
            put_px(fb, x + 3, y + 3, 0xE8FCFF);
        }
        ItemId::QuicksilverGlaze => {
            // Swept mercury wing-drop
            fill_rect(fb, x + 1, y + 5, 7, 4, ink);
            fill_rect(fb, x + 3, y + 1, 6, 6, ink);
            fill_rect(fb, x + 2, y + 6, 5, 2, 0x3AC2A6);
            fill_rect(fb, x + 3, y + 4, 5, 2, col);
            fill_rect(fb, x + 5, y + 2, 3, 2, 0xE8FCFF);
            put_px(fb, x + 6, y + 2, 0xFFFFFF);
        }
        ItemId::IroncladRime => {
            // Ornate gothic heater shield
            fill_rect(fb, x + 1, y + 1, 8, 6, ink);
            fill_rect(fb, x + 2, y + 7, 6, 2, ink);
            fill_rect(fb, x + 4, y + 9, 2, 1, ink);
            fill_rect(fb, x + 2, y + 2, 6, 4, col);
            fill_rect(fb, x + 3, y + 6, 4, 2, 0x5E7CC2);
            fill_rect(fb, x + 2, y + 2, 2, 4, 0xE8F4FF);
            put_px(fb, x + 4, y + 4, 0xFFFFFF);
        }
        ItemId::BellClapper => {
            // Ornate bronze Resonant Bell with gleaming clapper pearl
            fill_rect(fb, x + 3, y, 4, 2, ink);
            fill_rect(fb, x + 2, y + 2, 6, 4, ink);
            fill_rect(fb, x + 1, y + 6, 8, 3, ink);
            fill_rect(fb, x + 3, y + 8, 4, 2, ink);
            fill_rect(fb, x + 4, y + 1, 2, 1, 0xC49438);
            fill_rect(fb, x + 3, y + 2, 4, 4, col);
            fill_rect(fb, x + 2, y + 6, 6, 2, 0xD99626);
            fill_rect(fb, x + 3, y + 2, 1, 4, 0xFFF7B8);
            fill_rect(fb, x + 4, y + 8, 2, 1, 0x9DEFFF);
            put_px(fb, x + 4, y + 8, 0xFFFFFF);
        }
        ItemId::GlacierCore => {
            // Faceted crystal diamond core
            fill_rect(fb, x + 3, y, 4, 10, ink);
            fill_rect(fb, x + 1, y + 3, 8, 4, ink);
            fill_rect(fb, x + 4, y + 1, 2, 8, col);
            fill_rect(fb, x + 2, y + 4, 6, 2, col);
            fill_rect(fb, x + 4, y + 2, 1, 3, 0xFFFFFF);
        }
        ItemId::MirrorShades => {
            // Chromatic shades icon
            fill_rect(fb, x, y + 2, 10, 6, ink);
            fill_rect(fb, x + 1, y + 3, 8, 1, col);
            fill_rect(fb, x + 1, y + 4, 3, 3, 0x100A1C);
            fill_rect(fb, x + 6, y + 4, 3, 3, 0x100A1C);
            put_px(fb, x + 2, y + 4, 0xFFFFFF);
            put_px(fb, x + 7, y + 4, 0xFFFFFF);
        }
        ItemId::GildedFrost => {
            fill_rect(fb, x + 2, y + 1, 6, 8, ink);
            fill_rect(fb, x + 1, y + 2, 8, 6, ink);
            fill_rect(fb, x + 3, y + 2, 4, 6, col);
            fill_rect(fb, x + 2, y + 3, 6, 4, col);
            fill_rect(fb, x + 4, y + 3, 2, 4, 0xFFF7B8);
            put_px(fb, x + 3, y + 3, 0xFFFFFF);
        }
        ItemId::SpireKeystone => {
            // Crowned gothic Abbey Keystone with bright frost core
            fill_rect(fb, x + 3, y, 4, 10, ink);
            fill_rect(fb, x + 1, y + 2, 8, 5, ink);
            fill_rect(fb, x + 4, y + 1, 2, 8, col);
            fill_rect(fb, x + 2, y + 3, 6, 3, 0xE6B84C);
            fill_rect(fb, x + 4, y + 3, 2, 3, 0x9DEFFF);
            put_px(fb, x + 4, y + 3, 0xFFFFFF);
            put_px(fb, x + 2, y + 2, 0xFFF7B8);
            put_px(fb, x + 7, y + 2, 0xFFF7B8);
        }
        ItemId::RefractionLens => {
            // Crystalline cyan prism-lens with bent golden light ray
            fill_rect(fb, x + 3, y, 4, 10, ink);
            fill_rect(fb, x + 2, y + 2, 6, 6, ink);
            fill_rect(fb, x + 4, y + 1, 2, 8, col);
            fill_rect(fb, x + 3, y + 3, 4, 4, 0xB8F8FF);
            put_px(fb, x + 4, y + 3, 0xFFFFFF);
            // Refracted golden beam entering bottom-left and exiting top-right
            put_px(fb, x, y + 7, 0xFFD23F);
            put_px(fb, x + 1, y + 6, 0xFFF2A6);
            put_px(fb, x + 8, y + 3, 0xFFF2A6);
            put_px(fb, x + 9, y + 2, 0xFFD23F);
        }
    }
    let _ = stroke_rect;
}

/// Smooth 4-frame spinning embossed Abbey Gold coin ("Yellow Circle")!
pub fn draw_coin_icon(fb: &mut [u32], cx: i32, cy: i32, tick: u32) {
    let phase = (tick / 7) % 4;
    let ink = 0x1A1008;
    match phase {
        0 => {
            // Full face with rounded corners & stamped bell glint
            fill_rect(fb, cx - 3, cy - 5, 7, 11, ink);
            fill_rect(fb, cx - 4, cy - 4, 9, 9, ink);
            fill_rect(fb, cx - 2, cy - 4, 5, 9, 0xE6951E);
            fill_rect(fb, cx - 3, cy - 3, 7, 7, 0xFFC933);
            fill_rect(fb, cx - 2, cy - 3, 4, 6, 0xFFE26A);
            fill_rect(fb, cx - 1, cy - 2, 2, 4, 0xFFF7B8);
            put_px(fb, cx - 2, cy - 3, 0xFFFFFF);
            put_px(fb, cx, cy, 0xD97D16);
        }
        1 | 3 => {
            // 3/4 turn with bright gold rim bevel
            fill_rect(fb, cx - 2, cy - 5, 5, 11, ink);
            fill_rect(fb, cx - 3, cy - 4, 7, 9, ink);
            fill_rect(fb, cx - 1, cy - 4, 3, 9, 0xD97D16);
            fill_rect(fb, cx - 2, cy - 3, 5, 7, 0xFFC933);
            let hi_x = if phase == 1 { cx - 1 } else { cx };
            fill_rect(fb, hi_x, cy - 3, 2, 6, 0xFFF5A8);
            put_px(fb, hi_x, cy - 3, 0xFFFFFF);
        }
        _ => {
            // Thin vertical edge flash
            fill_rect(fb, cx - 1, cy - 5, 3, 11, ink);
            fill_rect(fb, cx, cy - 4, 1, 9, 0xFFE26A);
            fill_rect(fb, cx, cy - 3, 1, 4, 0xFFFFFF);
        }
    }
}
