//! World metadata for **THE CUBE**.
//! All room tiles, doors & entity placements (enemies, bells, urns, levers, barriers, shrines,
//! Ashton, torches) are loaded directly from **`levels/world.ldtk`** — the single source of truth!

use crate::ldtk::apply_ldtk_overrides;
use crate::rooms::{Pedestal, RoomKind, RoomTile};
use crate::types::RuneTablet;

/// Embedded single source of truth for world tiles, doors & entities (shared by desktop, web & tests!).
pub const WORLD_LDTK: &str = include_str!("../../../levels/world.ldtk");

/// Metadata descriptor for a playable Act, pairing its LDtk world file with its dialogue JSON.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActDef {
    pub id: u8,
    pub slug: &'static str,
    pub title: &'static str,
    pub ldtk_path: &'static str,
    pub dialogue_path: &'static str,
    pub embedded_ldtk: &'static str,
    pub embedded_dialogue: &'static str,
}

pub const ACT_1: ActDef = ActDef {
    id: 1,
    slug: "world",
    title: "The Ashen Belfry",
    ldtk_path: "levels/world.ldtk",
    dialogue_path: "dialogue/world.json",
    embedded_ldtk: WORLD_LDTK,
    embedded_dialogue: crate::game::dialogue::WORLD_DIALOGUE_JSON,
};

pub const ACTS: &[ActDef] = &[ACT_1];

#[inline]
pub fn act_by_id(id: u8) -> Option<&'static ActDef> {
    ACTS.iter().find(|a| a.id == id)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DoorSide {
    Left,
    Right,
    Up,
    Down,
}

impl DoorSide {
    pub fn opposite(self) -> Self {
        match self {
            DoorSide::Left => DoorSide::Right,
            DoorSide::Right => DoorSide::Left,
            DoorSide::Up => DoorSide::Down,
            DoorSide::Down => DoorSide::Up,
        }
    }

    pub fn dir(self) -> (i32, i32) {
        match self {
            DoorSide::Left => (-1, 0),
            DoorSide::Right => (1, 0),
            DoorSide::Up => (0, -1),
            DoorSide::Down => (0, 1),
        }
    }
}

/// Explicit room-to-room doorway link supporting multiple exits per wall and
/// arbitrary multi-cell room footprints without relying on `(gx, gy)` lookup.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DoorLink {
    pub side: DoorSide,
    /// Starting tile row for Left/Right doors (spans `pos..pos+5`),
    /// or starting tile column for Up/Down doors (spans `pos..pos+4`).
    pub pos: usize,
    pub target_room: usize,
    pub spawn_x: f32,
    pub spawn_y: f32,
    /// Optional gate flag: door stays sealed while `(gates_open & (1 << flag_id)) == 0`.
    pub gate_flag: Option<u8>,
}

#[derive(Debug, Clone)]
pub struct WorldRoom {
    pub id: usize,
    /// Stable identifier (independent of vector index) for dialogue, saves, and triggers.
    pub key: &'static str,
    pub name: &'static str,
    pub biome: u32,
    /// Pixel position in LDtk's `"worldLayout": "Free"` canvas (single source of truth for map layout).
    pub world_x: i32,
    pub world_y: i32,
    pub w: usize,
    pub h: usize,
    pub kind: RoomKind,
    pub tiles: Vec<RoomTile>,
    pub doors: Vec<DoorLink>,
    pub levers: Vec<crate::types::GateLever>,
    pub cleared: bool,
    pub visited: bool,
    pub spawns: Vec<crate::rooms::EnemySpawn>,
    pub bumpers: Vec<crate::types::Bumper>,
    pub vents: Vec<crate::types::KilnVent>,
    pub barriers: Vec<crate::types::RimeBarrier>,
    pub tablets: Vec<RuneTablet>,
    pub pedestals: Vec<Pedestal>,
    pub urns: Vec<crate::rooms::Urn>,
    pub shrine: Option<(f32, f32)>,
    pub merchant: Option<(f32, f32)>,
    pub justin: Option<(f32, f32)>,
    pub ashton: Option<(f32, f32)>,
    pub pit_respawn: Option<(f32, f32)>,
    pub coins: Vec<(f32, f32)>,
    pub torches: Vec<(i32, i32)>,
    pub boss_id: Option<u8>,
    pub boss_name: &'static str,
}

impl WorldRoom {
    pub fn default_door_pos(&self, side: DoorSide) -> usize {
        match side {
            DoorSide::Left | DoorSide::Right => self.h - 6,
            DoorSide::Up | DoorSide::Down => self.w / 2 - 2,
        }
    }

    pub fn entry_spawn(&self, side: DoorSide, pos: usize) -> (f32, f32) {
        match side {
            DoorSide::Left => (32.0, (pos + 4) as f32 * 16.0),
            DoorSide::Right => ((self.w as f32 * 16.0) - 32.0, (pos + 4) as f32 * 16.0),
            DoorSide::Up => ((pos + 2) as f32 * 16.0, 46.0),
            DoorSide::Down => ((pos + 2) as f32 * 16.0, (self.h - 2) as f32 * 16.0 - 12.0),
        }
    }

    pub fn has_door(&self, side: DoorSide) -> bool {
        self.doors.iter().any(|d| d.side == side)
    }
}

fn blank_room(
    id: usize,
    key: &'static str,
    name: &'static str,
    biome: u32,
    tx: i32,
    ty: i32,
    w: usize,
    h: usize,
    kind: RoomKind,
) -> WorldRoom {
    WorldRoom {
        id,
        key,
        name,
        biome,
        world_x: tx * 16,
        world_y: ty * 16,
        w,
        h,
        kind,
        tiles: vec![RoomTile::Air; w * h],
        doors: Vec::new(),
        levers: Vec::new(),
        cleared: matches!(kind, RoomKind::Start | RoomKind::Shop | RoomKind::Treasure),
        visited: id == 0,
        spawns: Vec::new(),
        bumpers: Vec::new(),
        vents: Vec::new(),
        barriers: Vec::new(),
        tablets: Vec::new(),
        pedestals: Vec::new(),
        urns: Vec::new(),
        shrine: None,
        merchant: None,
        justin: None,
        ashton: None,
        pit_respawn: None,
        coins: Vec::new(),
        torches: Vec::new(),
        boss_id: None,
        boss_name: "",
    }
}

pub fn build_world() -> Vec<WorldRoom> {
    let mut rooms = vec![
        blank_room(0, "glacier_run", "GLACIER DESCENT", 1, 0, 18, 120, 35, RoomKind::Start),
        blank_room(1, "grand_belfry", "THE GRAND BELFRY", 2, 122, 13, 110, 40, RoomKind::Start),
        blank_room(2, "skybridge_gallery", "SKYBRIDGE GALLERY", 5, 234, 2, 100, 28, RoomKind::Combat),
        blank_room(3, "ashen_undercroft", "ASHEN UNDERCROFT", 4, 234, 32, 100, 28, RoomKind::Combat),
        blank_room(4, "first_kiln", "THE SUNKEN CHANCEL", 4, 218, 62, 80, 26, RoomKind::Boss),
        blank_room(5, "cooling_flue", "COOLING CHIMNEY", 3, 122, 55, 94, 37, RoomKind::Combat),
        blank_room(6, "justins_nook", "JUSTIN'S PERCH", 2, 336, 2, 64, 24, RoomKind::Treasure),
        blank_room(7, "high_spire_overlook", "HIGH SPIRE OVERLOOK", 5, 260, -20, 60, 20, RoomKind::Treasure),
    ];

    // Doors, room tiles, coordinates, and entities are loaded directly from
    // `levels/world.ldtk` by `apply_ldtk_overrides` below — single source of truth!

    // Tablet placement anchors only — all inscription & Cube text lives in `dialogue/world.json`.
    const TABLET_DEFS: &[(&str, f32, f32, u8)] = &[
        ("glacier_run", 1680.0, 528.0, 0),
        ("grand_belfry", 240.0, 608.0, 1),
        ("skybridge_gallery", 896.0, 320.0, 2),
        ("ashen_undercroft", 624.0, 400.0, 3),
        ("high_spire_overlook", 336.0, 256.0, 4),
    ];

    const BOSS_DEFS: &[(&str, u8, &str)] = &[("first_kiln", 0, "THE BELFRY KEEPER")];

    for &(rkey, x, y, flag_bit) in TABLET_DEFS {
        if let Some(r) = rooms.iter_mut().find(|r| r.key == rkey) {
            r.tablets.push(RuneTablet {
                x,
                y,
                flag_bit,
                inscription: "",
                cube_lines: Vec::new(),
            });
        }
    }
    for &(rkey, boss_id, boss_name) in BOSS_DEFS {
        if let Some(r) = rooms.iter_mut().find(|r| r.key == rkey) {
            r.cleared = false;
            r.boss_id = Some(boss_id);
            r.boss_name = boss_name;
        }
    }

    apply_ldtk_overrides(&mut rooms, WORLD_LDTK)
        .expect("embedded levels/world.ldtk must be valid LDtk 1.5.3 JSON");

    rooms
}
