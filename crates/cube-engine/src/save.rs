//! Persistent save data for THE CUBE (`cube3;` key=value format, backwards-compatible with `cube2`).

use crate::items::ItemId;

/// Number of relics actually placed in Act I (`QuicksilverGlaze`, `RimeHeart`, `SpireKeystone`).
pub const ACT1_RELIC_COUNT: usize = 3;

/// Shared Act I completion percentage formula used by both `MetaSave` and live HUD/Map.
pub fn compute_completion_pct(
    visited_rooms: usize,
    total_rooms: usize,
    bosses_defeated: u8,
    spikes_unlocked: bool,
    gates_open: u8,
    items_count: usize,
) -> u32 {
    let vis = (visited_rooms as f32 / total_rooms.max(1) as f32).min(1.0);
    let bos = if (bosses_defeated & 1) != 0 { 1.0 } else { 0.0 };
    let sp = if spikes_unlocked { 1.0 } else { 0.0 };
    let gt = ((gates_open & 0b11).count_ones() as f32 / 2.0).min(1.0);
    let itm = (items_count as f32 / ACT1_RELIC_COUNT as f32).min(1.0);
    ((vis * 45.0 + bos * 20.0 + sp * 15.0 + gt * 10.0 + itm * 10.0).min(100.0)).round() as u32
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetaSave {
    pub has_save: bool,
    pub shrine_room: u32,
    pub visited_mask: u32,
    pub taken_rooms_mask: u32,
    pub broken_crystals_mask: u32,
    pub gates_open: u8,
    pub shop_bought: u8,
    pub spikes_unlocked: bool,
    pub bosses_defeated: u8,
    pub items_mask: u32,
    pub gold: u32,
    pub deaths: u32,
    pub wins: u32,
    pub run_ticks: u32,
    pub biomes_discovered: u8,
    pub seen_flags: u64,
    pub ashton_seen: u8,
    /// Music volume step `0..=10` (default `10` = 100%).
    pub music_vol: u8,
    /// SFX volume step `0..=10` (default `10` = 100%).
    pub sfx_vol: u8,
    /// Extensible named flags for multi-act content beyond 8/32-bit masks (persisted in `cube3`).
    pub named_flags: std::collections::BTreeSet<String>,
}

impl Default for MetaSave {
    fn default() -> Self {
        Self {
            has_save: false,
            shrine_room: 0,
            visited_mask: 0,
            taken_rooms_mask: 0,
            broken_crystals_mask: 0,
            gates_open: 0,
            shop_bought: 0,
            spikes_unlocked: false,
            bosses_defeated: 0,
            items_mask: 0,
            gold: 0,
            deaths: 0,
            wins: 0,
            run_ticks: 0,
            biomes_discovered: 0,
            seen_flags: 0,
            ashton_seen: 0,
            music_vol: 10,
            sfx_vol: 10,
            named_flags: std::collections::BTreeSet::new(),
        }
    }
}

impl MetaSave {
    /// Encode as the extensible `cube3;` key=value format (legacy `cube2` remains readable in `decode`).
    pub fn encode(&self) -> String {
        self.encode_v3()
    }

    /// Extensible multi-act key=value save encoder (`cube3`) with unlimited named flags.
    pub fn encode_v3(&self) -> String {
        let flags = self.named_flags.iter().cloned().collect::<Vec<_>>().join("|");
        format!(
            "cube3;save={};shrine={};vis={};taken={};bar={};gates={};shop={};spikes={};boss={};items={};gold={};deaths={};wins={};ticks={};biomes={};seen={};ashton={};mvol={};svol={};flags={}",
            if self.has_save { 1 } else { 0 },
            self.shrine_room,
            self.visited_mask,
            self.taken_rooms_mask,
            self.broken_crystals_mask,
            self.gates_open,
            self.shop_bought,
            if self.spikes_unlocked { 1 } else { 0 },
            self.bosses_defeated,
            self.items_mask,
            self.gold,
            self.deaths,
            self.wins,
            self.run_ticks,
            self.biomes_discovered,
            self.seen_flags,
            self.ashton_seen,
            self.music_vol.min(10),
            self.sfx_vol.min(10),
            flags,
        )
    }

    pub fn decode(s: &str) -> Self {
        let trimmed = s.trim();
        if let Some(rest) = trimmed.strip_prefix("cube3;") {
            let mut m = Self::default();
            for kv in rest.split(';') {
                let Some((k, v)) = kv.split_once('=') else {
                    continue;
                };
                match k {
                    "save" => m.has_save = v == "1",
                    "shrine" => m.shrine_room = v.parse().unwrap_or(0),
                    "vis" => m.visited_mask = v.parse().unwrap_or(1),
                    "taken" => m.taken_rooms_mask = v.parse().unwrap_or(0),
                    "bar" => m.broken_crystals_mask = v.parse().unwrap_or(0),
                    "gates" => m.gates_open = v.parse().unwrap_or(0),
                    "shop" => m.shop_bought = v.parse().unwrap_or(0),
                    "spikes" => m.spikes_unlocked = v == "1",
                    "boss" => m.bosses_defeated = v.parse().unwrap_or(0),
                    "items" => m.items_mask = v.parse().unwrap_or(0),
                    "gold" => m.gold = v.parse().unwrap_or(0),
                    "deaths" => m.deaths = v.parse().unwrap_or(0),
                    "wins" => m.wins = v.parse().unwrap_or(0),
                    "ticks" => m.run_ticks = v.parse().unwrap_or(0),
                    "biomes" => m.biomes_discovered = v.parse().unwrap_or(0),
                    "seen" => m.seen_flags = v.parse().unwrap_or(0),
                    "ashton" => m.ashton_seen = v.parse().unwrap_or(0),
                    "mvol" => m.music_vol = v.parse::<u8>().unwrap_or(10).min(10),
                    "svol" => m.sfx_vol = v.parse::<u8>().unwrap_or(10).min(10),
                    "flags" if !v.is_empty() => {
                        for flag in v.split('|').filter(|f| !f.is_empty()) {
                            m.named_flags.insert(flag.to_string());
                        }
                    }
                    _ => {}
                }
            }
            return m;
        }
        let p: Vec<&str> = trimmed.split(',').collect();
        if p.first() == Some(&"cube2") && (p.len() == 17 || p.len() == 18) {
            return Self {
                has_save: p[1] == "1",
                shrine_room: p[2].parse().unwrap_or(0),
                visited_mask: p[3].parse().unwrap_or(1),
                taken_rooms_mask: p[4].parse().unwrap_or(0),
                broken_crystals_mask: p[5].parse().unwrap_or(0),
                gates_open: p[6].parse().unwrap_or(0),
                shop_bought: p[7].parse().unwrap_or(0),
                spikes_unlocked: p[8] == "1",
                bosses_defeated: p[9].parse().unwrap_or(0),
                items_mask: p[10].parse().unwrap_or(0),
                gold: p[11].parse().unwrap_or(0),
                deaths: p[12].parse().unwrap_or(0),
                wins: p[13].parse().unwrap_or(0),
                run_ticks: p[14].parse().unwrap_or(0),
                biomes_discovered: p[15].parse().unwrap_or(0),
                seen_flags: p[16].parse().unwrap_or(0),
                ashton_seen: p.get(17).and_then(|v| v.parse().ok()).unwrap_or(0),
                music_vol: 10,
                sfx_vol: 10,
                named_flags: std::collections::BTreeSet::new(),
            };
        }
        Self::default()
    }

    pub fn items_count(&self) -> u32 {
        self.items_mask.count_ones()
    }

    pub fn completion_pct(&self, total_rooms: usize) -> u32 {
        compute_completion_pct(
            self.visited_mask.count_ones() as usize,
            total_rooms,
            self.bosses_defeated,
            self.spikes_unlocked,
            self.gates_open,
            self.items_count() as usize,
        )
    }

    pub fn mark_item(&mut self, item: ItemId) {
        if let Some(idx) = ItemId::ALL.iter().position(|&x| x == item) {
            if let Some(bit) = 1u32.checked_shl(idx as u32) {
                self.items_mask |= bit;
            }
        }
    }

    pub fn items_vec(&self) -> Vec<ItemId> {
        ItemId::ALL
            .iter()
            .enumerate()
            .filter_map(|(i, &it)| {
                let bit = 1u32.checked_shl(i as u32)?;
                if (self.items_mask & bit) != 0 {
                    Some(it)
                } else {
                    None
                }
            })
            .collect()
    }

    // --- Key-based multi-act named flag helpers (no 8/32-bit index limits!) ---

    pub fn is_room_visited(&self, key: &str, legacy_idx: usize) -> bool {
        if self.named_flags.contains(&format!("vis:{key}")) {
            return true;
        }
        1u32.checked_shl(legacy_idx as u32)
            .map(|m| (self.visited_mask & m) != 0)
            .unwrap_or(false)
    }

    pub fn mark_room_visited(&mut self, key: &str) {
        self.named_flags.insert(format!("vis:{key}"));
    }

    pub fn is_room_taken(&self, key: &str, legacy_idx: usize) -> bool {
        if self.named_flags.contains(&format!("taken:{key}")) {
            return true;
        }
        1u32.checked_shl(legacy_idx as u32)
            .map(|m| (self.taken_rooms_mask & m) != 0)
            .unwrap_or(false)
    }

    pub fn mark_room_taken(&mut self, key: &str) {
        self.named_flags.insert(format!("taken:{key}"));
    }

    pub fn is_barrier_broken(&self, id: u8) -> bool {
        if self.named_flags.contains(&format!("bar:{id}")) {
            return true;
        }
        1u32.checked_shl(id as u32)
            .map(|m| (self.broken_crystals_mask & m) != 0)
            .unwrap_or(false)
    }

    pub fn mark_barrier_broken(&mut self, id: u8) {
        self.named_flags.insert(format!("bar:{id}"));
    }

    pub fn is_shop_bought(&self, bit: u8) -> bool {
        if self.named_flags.contains(&format!("shop:{bit}")) {
            return true;
        }
        1u8.checked_shl(bit as u32)
            .map(|m| (self.shop_bought & m) != 0)
            .unwrap_or(false)
    }

    pub fn mark_shop_bought(&mut self, bit: u8) {
        self.named_flags.insert(format!("shop:{bit}"));
    }

    pub fn is_boss_defeated(&self, id: u8) -> bool {
        if self.named_flags.contains(&format!("boss:{id}")) {
            return true;
        }
        1u8.checked_shl(id as u32)
            .map(|m| (self.bosses_defeated & m) != 0)
            .unwrap_or(false)
    }

    pub fn mark_boss_defeated(&mut self, id: u8) {
        self.named_flags.insert(format!("boss:{id}"));
    }

    pub fn is_gate_open(&self, flag_id: u8) -> bool {
        if self.named_flags.contains(&format!("gate:{flag_id}")) {
            return true;
        }
        1u8.checked_shl(flag_id as u32)
            .map(|m| (self.gates_open & m) != 0)
            .unwrap_or(false)
    }

    pub fn mark_gate_open(&mut self, flag_id: u8) {
        self.named_flags.insert(format!("gate:{flag_id}"));
    }
}
