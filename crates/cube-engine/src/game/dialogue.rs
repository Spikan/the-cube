//! Declarative Ashton & Cube *Prank'd* scripts, steles, shrines, merchant, and levers.
//! Keyed by stable `WorldRoom::key` and backed by `dialogue/world.json`!

use std::collections::BTreeMap;

use crate::audio::Sfx;
use crate::json::JsonValue;
use crate::rooms::PedestalKind;
use crate::types::{DamagePop, Dialogue, Speaker};
use super::{BannerExt, CubeGame};

/// Embedded single source of truth for world dialogue (`dialogue/world.json`).
pub const WORLD_DIALOGUE_JSON: &str = include_str!("../../../../dialogue/world.json");

#[derive(Debug, Clone)]
pub struct TabletOverride {
    pub room_key: String,
    pub flag_bit: u8,
    pub inscription: String,
    pub cube_lines: Vec<String>,
    pub ashton_line: Option<String>,
}

#[derive(Debug, Clone)]
pub struct AshtonSceneOwned {
    pub room_key: Option<String>,
    pub flag_bit: Option<u8>,
    pub cond: String,
    pub lines: Vec<(Speaker, String)>,
}

#[derive(Debug, Clone, Default)]
pub struct DialogueBank {
    pub events: BTreeMap<String, Vec<String>>,
    pub scripted_events: BTreeMap<String, Vec<(Speaker, String)>>,
    pub tablets: Vec<TabletOverride>,
    pub ashton_scenes: Vec<AshtonSceneOwned>,
}

impl DialogueBank {
    pub fn from_json(json: &str) -> Result<Self, String> {
        let root = JsonValue::parse(json)?;
        let mut bank = Self::default();

        if let Some(JsonValue::Object(events_obj)) = root.get("events") {
            for (k, v) in events_obj {
                if let Some(arr) = v.as_array() {
                    let lines: Vec<String> = arr
                        .iter()
                        .filter_map(|it| it.as_str().map(|s| s.to_string()))
                        .collect();
                    if !lines.is_empty() {
                        bank.events.insert(k.clone(), lines);
                    }
                }
            }
        }

        if let Some(tabs) = root.get("tablets").and_then(|v| v.as_array()) {
            for (idx, t) in tabs.iter().enumerate() {
                let Some(room_key) = t.get("room_key").and_then(|v| v.as_str()) else {
                    return Err(format!("dialogue tablet #{idx} missing required \"room_key\""));
                };
                let flag_bit = t.get("flag_bit").and_then(|v| v.as_i32()).unwrap_or(0).max(0) as u8;
                let inscription = t
                    .get("inscription")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let cube_lines = t
                    .get("cube_lines")
                    .and_then(|v| v.as_array())
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|it| it.as_str().map(|s| s.to_string()))
                            .collect()
                    })
                    .unwrap_or_default();
                let ashton_line = t
                    .get("ashton_line")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string());
                bank.tablets.push(TabletOverride {
                    room_key: room_key.to_string(),
                    flag_bit,
                    inscription,
                    cube_lines,
                    ashton_line,
                });
            }
        }

        if let Some(scenes) = root.get("ashton_scenes").and_then(|v| v.as_array()) {
            for sc in scenes {
                let room_key = sc
                    .get("room_key")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string());
                let flag_bit = sc
                    .get("flag_bit")
                    .and_then(|v| v.as_i32())
                    .map(|n| n.max(0) as u8);
                let cond = sc
                    .get("cond")
                    .and_then(|v| v.as_str())
                    .unwrap_or("always")
                    .to_string();
                let mut lines = Vec::new();
                if let Some(arr) = sc.get("lines").and_then(|v| v.as_array()) {
                    for pair in arr {
                        if let Some(p) = pair.as_array() {
                            if p.len() >= 2 {
                                if let (Some(spk), Some(txt)) = (p[0].as_str(), p[1].as_str()) {
                                    let speaker = match spk {
                                        "ashton" => Speaker::Ashton,
                                        "tablet" => Speaker::Tablet,
                                        "merchant" => Speaker::Merchant,
                                        "justin" => Speaker::PurpleJustin,
                                        _ => Speaker::Cube,
                                    };
                                    lines.push((speaker, txt.to_string()));
                                }
                            }
                        }
                    }
                }
                if !lines.is_empty() {
                    bank.ashton_scenes.push(AshtonSceneOwned {
                        room_key,
                        flag_bit,
                        cond,
                        lines,
                    });
                }
            }
        }

        if let Some(JsonValue::Object(se_obj)) = root.get("scripted_events") {
            for (k, v) in se_obj {
                if let Some(arr) = v.as_array() {
                    let mut lines = Vec::new();
                    for pair in arr {
                        if let Some(p) = pair.as_array() {
                            if p.len() >= 2 {
                                if let (Some(spk), Some(txt)) = (p[0].as_str(), p[1].as_str()) {
                                    let speaker = match spk {
                                        "ashton" => Speaker::Ashton,
                                        "tablet" => Speaker::Tablet,
                                        "merchant" => Speaker::Merchant,
                                        "justin" => Speaker::PurpleJustin,
                                        _ => Speaker::Cube,
                                    };
                                    lines.push((speaker, txt.to_string()));
                                }
                            }
                        }
                    }
                    if !lines.is_empty() {
                        bank.scripted_events.insert(k.clone(), lines);
                    }
                }
            }
        }

        Ok(bank)
    }

    pub fn entry_count(&self) -> usize {
        self.events.len()
            + self.scripted_events.len()
            + self.tablets.len()
            + self.ashton_scenes.len()
    }
}

/// Bit in `seen_flags: u64` marking that the player has seen Ashton's `R00` intro + radio handoff.
pub const SEEN_R00_INTRO: u64 = 1u64 << 16;
/// Bit in `seen_flags: u64` marking that the player has met the Merchant Pilgrim in `R01`.
pub const SEEN_MERCHANT_INTRO: u64 = 1u64 << 17;
/// Bit in `seen_flags: u64` marking that the player found Purple Justin in `R16` (`justins_nook`).
pub const SEEN_JUSTIN_R16: u64 = 1u64 << 18;

impl CubeGame {
    /// Proto Man–style drop-in: when the player reaches the `R00` exit door for the first time,
    /// Ashton drops down from the open sky in front of the doorway, physically pushes The Cube
    /// back slightly, delivers his *Prank'd* warning & radio handoff, and vanishes when done.
    /// Returns `true` while the drop/push cutscene is actively animating (pauses normal input).
    /// Trigger the one-time early Merchant Pilgrim cameo in `R01` (`silent_narthex`) when
    /// The Cube walks up to his lantern-cart — introduces "Yellow Circles" & teases Clockwork Keep!
    /// Legacy auto-trigger (no longer called so Quinn stays strictly opt-in and never interrupts flow).
    #[allow(dead_code)]
    pub(super) fn check_r01_merchant_cameo(&mut self) {
        if self.world.dialogue.is_some()
            || (self.world.progress.seen_flags & SEEN_MERCHANT_INTRO) != 0
            || !self.world.player.on_ground
        {
            return;
        }
        let cur = self.world.cur_room;
        if self.world.rooms[cur].key != "silent_narthex" {
            return;
        }
        if let Some((mx, my)) = self.world.rooms[cur].merchant {
            if (self.world.player.px - mx).abs() < 34.0 && (self.world.player.py - my).abs() < 34.0 {
                self.world.progress.seen_flags |= SEEN_MERCHANT_INTRO;
                self.world.player.vx = 0.0;
                if let Some(lines) = self.dialogue_bank.scripted_events.get("r01_merchant_intro").cloned() {
                    let borrowed: Vec<(Speaker, &str)> =
                        lines.iter().map(|(s, t)| (*s, t.as_str())).collect();
                    self.start_scripted_dialogue(borrowed);
                } else {
                    self.start_scripted_dialogue(vec![
                        (Speaker::Merchant, "Easy there, frosty traveler! Name's Quinn—just packing my satchel."),
                        (Speaker::Cube, "Um, The Cube found these shiny yellow circles, uh yeah."),
                        (Speaker::Merchant, "Bring every yellow circle you find to Clockwork Keep—I'll trade you something great!"),
                    ]);
                }
                self.audio.trigger(Sfx::UiConfirm);
            }
        }
    }

    pub(super) fn step_r00_intro_cutscene(&mut self) -> bool {
        if self.world.dialogue.is_some()
            || self.world.mode != crate::types::Mode::Playing
            || self.world.fx.fade_alpha > 40
            || self.world.rooms[self.world.cur_room].key != "frost_causeway"
            || (self.world.progress.seen_flags & SEEN_R00_INTRO) != 0
            || !self.world.menu.pending_r00_intro
        {
            return false;
        }
        let cur = self.world.cur_room;
        let ax = 908.0;
        let ground_y = 240.0;
        let settle_cube = |p: &mut crate::types::PlayerState| {
            p.vx = 0.0;
            p.skating = false;
            p.slide_timer = 0;
            p.aiming = false;
            p.aim_ticks = 0;
            p.facing_right = p.px <= ax;
            // Smoothly settle rotation & squash back upright (`0.0`).
            let two_pi = std::f32::consts::TAU;
            let mut a = p.visual_angle % two_pi;
            if a > std::f32::consts::PI {
                a -= two_pi;
            } else if a < -std::f32::consts::PI {
                a += two_pi;
            }
            p.visual_angle = if a.abs() < 0.04 { 0.0 } else { a * 0.65 };
            if p.on_ground && p.squash.abs() > 0.01 {
                p.squash *= 0.7;
            } else if p.on_ground {
                p.squash = 0.0;
            }
            p.is_heavy_launch = false;
            p.facing_right = true;
            if p.py < ground_y {
                p.vy = (p.vy.max(0.0) + 0.42).min(6.5);
                p.py = (p.py + p.vy).min(ground_y);
                p.on_ground = p.py >= ground_y;
                if p.on_ground {
                    p.vy = 0.0;
                    p.squash = 0.22;
                }
            } else {
                p.py = ground_y;
                p.vy = 0.0;
                p.on_ground = true;
            }
        };
        match self.world.menu.r00_intro_stage {
            0 => {
                if self.world.player.px >= 840.0 {
                    self.world.menu.r00_intro_stage = 1;
                    self.world.menu.r00_ashton_y = -24.0;
                    settle_cube(&mut self.world.player);
                    self.world.rooms[cur].ashton = Some((ax, -24.0));
                    return true;
                }
                false
            }
            1 => {
                // Ashton drops straight down from the open sky with crimson scarf ember trail!
                let ny = (self.world.menu.r00_ashton_y + 11.0).min(ground_y);
                self.world.menu.r00_ashton_y = ny;
                self.world.rooms[cur].ashton = Some((ax, ny));
                self.spawn_burst(ax, ny - 14.0, 0xFF4458, 2);
                settle_cube(&mut self.world.player);
                if ny >= ground_y {
                    // Landing impact!
                    self.world.fx.shockwaves.push((ax, ground_y - 6.0, 18, 0xFF5A6E));
                    self.spawn_burst(ax, ground_y - 8.0, 0x6E6478, 14);
                    self.spawn_burst(ax, ground_y - 16.0, 0xFF4458, 8);
                    self.world.fx.shake = 5;
                    self.audio.trigger(Sfx::Land);
                    self.audio.play_ashton_whistle();
                    self.world.menu.r00_intro_stage = 2;
                }
                true
            }
            2 => {
                // Physically push The Cube back slightly across the causeway snow!
                self.world.rooms[cur].ashton = Some((ax, ground_y));
                settle_cube(&mut self.world.player);
                let target_px = 844.0;
                if self.world.player.px > target_px {
                    self.world.player.px = (self.world.player.px - 4.0).max(target_px);
                    self.spawn_dust(self.world.player.px, self.world.player.py, 1.0, 2);
                    return true;
                }
                // Pushback complete — let landing ash/scarf particles & shockwave finish cleanly!
                self.world.menu.r00_intro_stage = 3;
                self.world.menu.r00_ashton_y = 0.0; // reuse as short settle counter (max ~0.65s)
                true
            }
            3 => {
                self.world.rooms[cur].ashton = Some((ax, ground_y));
                settle_cube(&mut self.world.player);
                self.world.menu.r00_ashton_y += 1.0;
                if (self.world.player.py < ground_y
                    || self.world.player.visual_angle.abs() > 0.02
                    || !self.world.fx.particles.is_empty()
                    || !self.world.fx.shockwaves.is_empty())
                    && self.world.menu.r00_ashton_y < 40.0
                {
                    return true;
                }
                self.world.player.visual_angle = 0.0;
                self.world.player.squash = 0.0;
                self.world.menu.pending_r00_intro = false;
                self.world.menu.r00_intro_stage = 0;
                self.world.fx.shake = 0;
                self.world.progress.seen_flags |= SEEN_R00_INTRO;
                if let Some(lines) = self.dialogue_bank.scripted_events.get("r00_ashton_intro").cloned() {
                    let borrowed: Vec<(Speaker, &str)> = lines.iter().map(|(s, t)| (*s, t.as_str())).collect();
                    self.start_scripted_dialogue(borrowed);
                    if let Some(d) = self.world.dialogue.as_mut() {
                        d.vanish_ashton_on_close = true;
                    }
                }
                true
            }
            _ => false,
        }
    }

    /// Load world dialogue scripts from `dialogue/world.json`.
    pub fn load_dialogue_json(&mut self, json: &str) -> Result<usize, String> {
        let bank = DialogueBank::from_json(json)?;
        let count = bank.entry_count();
        self.dialogue_bank = bank;
        Ok(count)
    }

    pub(super) fn dialogue_event(&self, key: &str, fallback: &[&str]) -> Vec<String> {
        if let Some(lines) = self.dialogue_bank.events.get(key) {
            if !lines.is_empty() {
                return lines.clone();
            }
        }
        fallback.iter().map(|s| (*s).to_string()).collect()
    }

    pub(super) fn start_dialogue(&mut self, speaker: Speaker, pages: Vec<String>) {
        self.world.dialogue = Some(Dialogue {
            speaker,
            page_speakers: Vec::new(),
            pages,
            page_idx: 0,
            char_idx: 0,
            char_tick: 0,
            vanish_ashton_on_close: false,
        });
    }

    pub(super) fn start_scripted_dialogue(&mut self, lines: Vec<(Speaker, &str)>) {
        let first_speaker = lines.first().map(|l| l.0).unwrap_or(Speaker::Cube);
        let page_speakers = lines.iter().map(|l| l.0).collect();
        let pages = lines.into_iter().map(|l| l.1.to_string()).collect();
        self.world.dialogue = Some(Dialogue {
            speaker: first_speaker,
            page_speakers,
            pages,
            page_idx: 0,
            char_idx: 0,
            char_tick: 0,
            vanish_ashton_on_close: false,
        });
    }

    fn select_ashton_scene_owned(&self, room_key: &str) -> Option<&AshtonSceneOwned> {
        let seen = self.world.progress.ashton_seen;
        let visited_cnt = self.world.rooms.iter().filter(|r| r.visited).count();
        self.dialogue_bank.ashton_scenes.iter().find(|sc| {
            if let Some(ref rk) = sc.room_key {
                if rk != room_key {
                    return false;
                }
            }
            if let Some(bit) = sc.flag_bit {
                if 1u8.checked_shl(bit as u32).map(|m| (seen & m) != 0).unwrap_or(false) {
                    return false;
                }
            }
            let cond = sc.cond.as_str();
            if cond == "always" {
                true
            } else if cond == "boss_defeated" {
                self.world.progress.bosses_defeated > 0
            } else if cond == "spikes_unlocked" {
                self.world.progress.spikes_unlocked
            } else if let Some(rest) = cond.strip_prefix("has_deaths:") {
                self.world.progress.deaths >= rest.parse::<u32>().unwrap_or(1)
            } else if let Some(rest) = cond.strip_prefix("visited_at_least:") {
                visited_cnt >= rest.parse::<usize>().unwrap_or(1)
            } else if let Some(rest) = cond.strip_prefix("visited_any:") {
                let keys: Vec<&str> = rest.split(',').collect();
                self.world
                    .rooms
                    .iter()
                    .any(|r| r.visited && keys.contains(&r.key))
            } else {
                false
            }
        })
    }

    pub(super) fn try_interact(&mut self) {
        let cur = self.world.cur_room;
        // Far-east Return Teleporter in ember_gauntlet warps straight back to the entrance!
        if self.world.rooms[cur].key == "ember_gauntlet"
            && (self.world.player.px - 1480.0).abs() < 28.0
            && (self.world.player.py - 224.0).abs() < 42.0
        {
            self.world.player.px = 112.0;
            self.world.player.py = 240.0;
            self.world.player.vx = 0.0;
            self.world.player.vy = 0.0;
            self.world.player.skating = false;
            self.world.player.slide_timer = 0;
            self.world.player.on_ground = true;
            self.world.fx.fade_alpha = 200;
            self.world.fx.fade_dir = -1;
            self.world.fx.shockwaves.push((112.0, 228.0, 18, 0x7CF3FF));
            self.spawn_burst(112.0, 228.0, 0x9DEFFF, 16);
            self.audio.trigger(Sfx::UiConfirm);
            return;
        }
        if let Some((sx, sy)) = self.world.rooms[cur].shrine {
            if (self.world.player.px - sx).abs() < 30.0 && (self.world.player.py - sy).abs() < 36.0 {
                self.world.progress.shrine_room = cur;
                self.world.player.hp = self.world.progress.stats.max_hp;
                self.world.player.soul_hp = self
                    .world
                    .player
                    .soul_hp
                    .max(self.world.progress.stats.base_armor)
                    .min(6);
                self.reset_regular_enemies_on_rest();
                self.sync_save();
                self.world.fx.banner.push_or_replace(
                    "Frost Restored".into(),
                    "Vessel Full · Sanctuary Bound".into(),
                    0x7CF3FF,
                    115,
                );
                self.world.player.shade_glint = 12;
                self.world.fx.shockwaves.push((sx, sy - 20.0, 26, 0x7CF3FF));
                self.spawn_burst(sx, sy - 18.0, 0x9DEFFF, 20);
                self.audio.trigger_font_rest();
                return;
            }
        }
        if let Some(fid) = self.world.rooms[cur]
            .levers
            .iter()
            .find(|lv| {
                (self.world.progress.gates_open & (1u8 << lv.flag_id)) == 0
                    && (self.world.player.px - lv.x).abs() < 26.0
                    && (self.world.player.py - lv.y).abs() < 34.0
            })
            .map(|lv| lv.flag_id)
        {
            self.pull_gate_lever(fid);
            return;
        }
        let tab_data = self.world.rooms[cur]
            .tablets
            .iter()
            .find(|t| (self.world.player.px - t.x).abs() < 28.0 && (self.world.player.py - t.y).abs() < 34.0)
            .map(|t| (t.flag_bit, t.inscription, t.cube_lines.clone()));
        if let Some((fbit, inscr, c_lines)) = tab_data {
            self.world.progress.seen_flags |= 1u64 << (fbit.min(10));
            let room_key = self.world.rooms[cur].key;
            let mut pages = Vec::with_capacity(1 + c_lines.len());
            if let Some(ov) = self
                .dialogue_bank
                .tablets
                .iter()
                .find(|t| t.room_key == room_key && t.flag_bit == fbit)
                .cloned()
            {
                let mut script: Vec<(Speaker, &str)> = Vec::with_capacity(2 + ov.cube_lines.len());
                script.push((Speaker::Tablet, ov.inscription.as_str()));
                for line in &ov.cube_lines {
                    script.push((Speaker::Cube, line.as_str()));
                }
                if let Some(ref al) = ov.ashton_line {
                    script.push((Speaker::Ashton, al.as_str()));
                }
                self.start_scripted_dialogue(script);
            } else {
                pages.push(inscr.to_string());
                for line in c_lines {
                    pages.push(line.to_string());
                }
                self.start_dialogue(Speaker::Tablet, pages);
            }
            self.audio.trigger(Sfx::UiConfirm);
            return;
        }
        if let Some((ax, ay)) = self.world.rooms[cur].ashton {
            if (self.world.player.px - ax).abs() < 30.0 && (self.world.player.py - ay).abs() < 34.0 {
                let room_key = self.world.rooms[cur].key;
                if let Some(sc) = self.select_ashton_scene_owned(room_key).cloned() {
                    if let Some(bit) = sc.flag_bit {
                        if let Some(mask) = 1u8.checked_shl(bit as u32) {
                            self.world.progress.ashton_seen |= mask;
                        }
                    }
                    let borrowed: Vec<(Speaker, &str)> =
                        sc.lines.iter().map(|(s, t)| (*s, t.as_str())).collect();
                    self.start_scripted_dialogue(borrowed);
                    if let Some(d) = self.world.dialogue.as_mut() {
                        d.vanish_ashton_on_close = true;
                    }
                } else {
                    self.start_scripted_dialogue(vec![
                        (Speaker::Cube, "Still hanging out, Ashton? The Cube can wait for the finale, uh yeah."),
                        (Speaker::Ashton, "Leave."),
                    ]);
                }
                self.audio.trigger(Sfx::UiConfirm);
                return;
            }
        }
        if let Some((mx, my)) = self.world.rooms[cur].merchant {
            if (self.world.player.px - mx).abs() < 30.0 && (self.world.player.py - my).abs() < 34.0 {
                if (self.world.progress.seen_flags & SEEN_MERCHANT_INTRO) == 0 {
                    self.world.progress.seen_flags |= SEEN_MERCHANT_INTRO;
                    if let Some(lines) = self.dialogue_bank.scripted_events.get("r01_merchant_intro").cloned() {
                        let borrowed: Vec<(Speaker, &str)> =
                            lines.iter().map(|(s, t)| (*s, t.as_str())).collect();
                        self.start_scripted_dialogue(borrowed);
                    } else {
                        self.start_scripted_dialogue(vec![
                            (Speaker::Merchant, "Easy there, frosty traveler! Name's Quinn—just packing my satchel."),
                            (Speaker::Cube, "Um, The Cube found these shiny yellow circles, uh yeah."),
                            (Speaker::Merchant, "Bring every yellow circle you find to Clockwork Keep—I'll trade you something great!"),
                        ]);
                    }
                } else {
                    self.start_scripted_dialogue(vec![
                        (Speaker::Merchant, "Keep gathering those shiny yellow circles, friend! My stall will be open for you in Clockwork Keep."),
                        (Speaker::Cube, "Ooh, The Cube is totally gonna win the giant plushie, uh yeah."),
                    ]);
                }
                self.audio.trigger(Sfx::UiConfirm);
                return;
            }
        }
        if let Some((jx, jy)) = self.world.rooms[cur].justin {
            if (self.world.player.px - jx).abs() < 32.0 && (self.world.player.py - jy).abs() < 44.0 {
                if (self.world.progress.seen_flags & SEEN_JUSTIN_R16) == 0 {
                    self.world.progress.seen_flags |= SEEN_JUSTIN_R16;
                    self.world.progress.gold = self.world.progress.gold.saturating_add(150);
                    self.world.fx.dmg_pops.push(DamagePop {
                        x: jx,
                        y: jy - 36.0,
                        text: "+150g".to_string(),
                        color: 0xFFD23F,
                        life: 48,
                    });
                    self.spawn_burst(jx, jy - 18.0, 0xC792FF, 18);
                    self.audio.trigger(Sfx::ItemGet);
                    if let Some(lines) = self.dialogue_bank.scripted_events.get("justin_r16_intro").cloned() {
                        let borrowed: Vec<(Speaker, &str)> =
                            lines.iter().map(|(s, t)| (*s, t.as_str())).collect();
                        self.start_scripted_dialogue(borrowed);
                    } else {
                        self.start_scripted_dialogue(vec![
                            (Speaker::PurpleJustin, "Oh. Hey. Didn't think anybody actually climbed up here."),
                            (Speaker::Cube, "Um, hi! The Cube almost fell off like twelve times, uh yeah. Why are you up in the rafters?"),
                            (Speaker::PurpleJustin, "Quiet. Good view of the ash. Nobody asks you to fix anything up here."),
                            (Speaker::PurpleJustin, "Here. Take these yellow circles. I don't need 'em anymore."),
                        ]);
                    }
                } else {
                    self.start_scripted_dialogue(vec![
                        (Speaker::PurpleJustin, "Still up here. Still just vibing."),
                        (Speaker::Cube, "Oh cool, The Cube respects a good roof nap, yeah."),
                    ]);
                }
                self.audio.trigger(Sfx::UiConfirm);
                return;
            }
        }
        let mut claimed = None;
        for (i, p) in self.world.rooms[cur].pedestals.iter().enumerate() {
            if !p.taken
                && (self.world.player.px - p.x).abs() < 24.0
                && (self.world.player.py - p.y).abs() < 34.0
            {
                if p.price == 0 || self.world.progress.gold >= p.price {
                    claimed = Some((i, p.kind, p.price, p.shop_bit));
                    break;
                } else {
                    self.world.fx.dmg_pops.push(DamagePop {
                        x: p.x,
                        y: p.y - 36.0,
                        text: format!("{}G", p.price),
                        color: 0xFF6B6B,
                        life: 32,
                    });
                    self.audio.trigger(Sfx::UiCancel);
                }
            }
        }
        if let Some((idx, kind, cost, sbit)) = claimed {
            self.world.progress.gold = self.world.progress.gold.saturating_sub(cost);
            if sbit.is_some() || cost == 0 {
                self.world.rooms[cur].pedestals[idx].taken = true;
            }
            if let Some(sb) = sbit {
                self.world.progress.shop_bought |= 1u8 << sb;
            }
            match kind {
                PedestalKind::Relic(it) => self.grant_item(it),
                PedestalKind::SoulOrb => {
                    self.world.player.soul_hp = (self.world.player.soul_hp + 2).min(6);
                    self.spawn_burst(self.world.player.px, self.world.player.py - 12.0, 0x5CEBFF, 12);
                    self.audio.trigger(Sfx::ItemGet);
                    self.sync_save();
                }
            }
        }
    }

    pub(super) fn pull_gate_lever(&mut self, flag_id: u8) {
        let Some(mask) = 1u8.checked_shl(flag_id as u32) else {
            return;
        };
        if (self.world.progress.gates_open & mask) != 0 {
            return;
        }
        self.world.progress.gates_open |= mask;
        self.world.fx.shake = 7;
        self.world.fx.hitstop = 4;
        self.world
            .fx
            .shockwaves
            .push((self.world.player.px, self.world.player.py - 12.0, 16, 0x57E37A));
        self.spawn_burst(self.world.player.px, self.world.player.py - 14.0, 0xFFE27A, 16);
        self.world.fx.banner.push_or_replace(
            "Shortcut Unlocked".into(),
            "Iron Portcullis Raised".into(),
            0x57E37A,
            135,
        );
        self.audio.trigger(Sfx::Deflect);
        self.sync_save();
    }
}
