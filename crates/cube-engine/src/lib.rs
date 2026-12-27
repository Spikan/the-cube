#![forbid(unsafe_code)]

pub mod art;
pub mod audio;
pub mod font;
pub mod wav;
pub mod ym2612;
pub mod game;
pub mod gfx;
pub mod items;
mod json;
pub mod ldtk;
pub mod png_sheet;
pub mod render;
pub mod rooms;
pub mod save;
pub mod sprites;
pub mod traits;
pub mod types;
pub mod world;

pub use audio::{ChiptuneEngine, MusicTrack, Sfx, BGM_MASTER_GAIN};
pub use font::{RENDER_SCALE, SCREEN_H, SCREEN_W, WORLD_H, WORLD_W};
pub use game::{CubeGame, GpuLight, MAX_GPU_LIGHTS};
pub use items::{ItemId, Stats};
pub use ldtk::{apply_ldtk_overrides, export_act1_ldtk};
pub use png_sheet::{SpriteBank, SpriteKey};
pub use rooms::{floor_biome, Biome, PedestalKind, RoomKind};
pub use save::MetaSave;
pub use traits::{btn, InputState};
pub use types::{InputDevice, Mode, Speaker, SpikeFace};
pub use world::{act_by_id, build_world, ActDef, DoorLink, DoorSide, WorldRoom, ACTS, ACT_1};

#[cfg(test)]
mod tests;
