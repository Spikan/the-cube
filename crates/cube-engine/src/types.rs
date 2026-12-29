//! Core simulation state types for THE CUBE — Act 1: The Ashen Belfry.
//! Low-skill-floor Quick-Tap Ice Tackle + Hold 360° Aimed Launch + Single-Side Triangular Frost Spikes.

use crate::items::{ItemId, Stats};
use crate::rooms::EnemyKind;
use crate::world::WorldRoom;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Intro,
    Title,
    ConfirmOverwrite,
    Playing,
    PauseMenu,
    StatsView,
    Paused, // World Map
    Dead,
    Won,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InputDevice {
    #[default]
    KeyboardMouse,
    Xbox,
    PlayStation,
    Touch,
}

impl InputDevice {
    pub fn from_id(id: u8) -> Self {
        match id {
            1 => Self::Xbox,
            2 => Self::PlayStation,
            3 => Self::Touch,
            _ => Self::KeyboardMouse,
        }
    }

    pub fn up(self) -> &'static str {
        match self {
            Self::KeyboardMouse => "Up",
            Self::Xbox | Self::PlayStation => "D-Up",
            Self::Touch => "Up",
        }
    }

    pub fn nav_vertical(self) -> &'static str {
        match self {
            Self::KeyboardMouse => "Up/Down/Wheel",
            Self::Xbox | Self::PlayStation => "D-Pad",
            Self::Touch => "Up/Down",
        }
    }

    pub fn jump(self) -> &'static str {
        match self {
            Self::KeyboardMouse => "Z",
            Self::Xbox => "A",
            Self::PlayStation => "X",
            Self::Touch => "Jump",
        }
    }

    pub fn jump_wide(self) -> &'static str {
        match self {
            Self::KeyboardMouse => "Z / Space",
            Self::Xbox => "A",
            Self::PlayStation => "X",
            Self::Touch => "Jump",
        }
    }

    pub fn is_gamepad(self) -> bool {
        matches!(self, Self::Xbox | Self::PlayStation)
    }

    pub fn dash(self) -> &'static str {
        match self {
            Self::KeyboardMouse => "X",
            Self::Xbox => "X",
            Self::PlayStation => "Square",
            Self::Touch => "Dash",
        }
    }

    pub fn back(self) -> &'static str {
        match self {
            Self::KeyboardMouse => "Esc",
            Self::Xbox => "B",
            Self::PlayStation => "Circle",
            Self::Touch => "Back",
        }
    }

    pub fn confirm(self) -> &'static str {
        match self {
            Self::KeyboardMouse => "Z",
            Self::Xbox => "A",
            Self::PlayStation => "X",
            Self::Touch => "Tap",
        }
    }

    pub fn confirm_pair(self) -> &'static str {
        match self {
            Self::KeyboardMouse => "Enter/Z",
            Self::Xbox => "Menu/A",
            Self::PlayStation => "Opt/X",
            Self::Touch => "Jump",
        }
    }

    pub fn map(self) -> &'static str {
        match self {
            Self::KeyboardMouse => "Tab",
            Self::Xbox => "View",
            Self::PlayStation => "Share",
            Self::Touch => "Map",
        }
    }

    pub fn pause(self) -> &'static str {
        match self {
            Self::KeyboardMouse => "Enter",
            Self::Xbox => "Menu",
            Self::PlayStation => "Options",
            Self::Touch => "Menu",
        }
    }

    pub fn spikes(self) -> &'static str {
        match self {
            Self::KeyboardMouse => "C",
            Self::Xbox => "LB",
            Self::PlayStation => "L1",
            Self::Touch => "Spikes",
        }
    }

    pub fn skate_dirs(self) -> &'static str {
        match self {
            Self::KeyboardMouse => "L/R",
            Self::Xbox | Self::PlayStation => "Stick",
            Self::Touch => "Pad",
        }
    }

    pub fn tutorial_tap_chip(self) -> &'static str {
        match self {
            Self::KeyboardMouse | Self::Xbox => "TAP X",
            Self::PlayStation => "TAP SQ",
            Self::Touch => "SWIPE",
        }
    }

    pub fn tutorial_hold_chip(self) -> &'static str {
        match self {
            Self::KeyboardMouse | Self::Xbox => "HOLD X",
            Self::PlayStation => "HOLD SQ",
            Self::Touch => "HOLD",
        }
    }

    pub fn tutorial_skate_chip(self) -> &'static str {
        match self {
            Self::KeyboardMouse => "DOWN",
            Self::Xbox => "D-DOWN",
            Self::PlayStation => "D-DOWN",
            Self::Touch => "DOWN",
        }
    }

    pub fn tutorial_tap_hint(self) -> &'static str {
        match self {
            Self::KeyboardMouse => "Quick tap X or Left-Click to dash through enemies.",
            Self::Xbox => "Quick tap the left face button or RT to dash.",
            Self::PlayStation => "Quick tap the left face button or R2 to dash.",
            Self::Touch => "Swipe quickly on screen to dash through enemies.",
        }
    }

    pub fn tutorial_hold_hint(self) -> &'static str {
        match self {
            Self::KeyboardMouse => "Hold X or Left-Click to slow time, aim, and release.",
            Self::Xbox => "Hold the left face button or RT to aim & launch.",
            Self::PlayStation => "Hold the left face button or R2 to aim & launch.",
            Self::Touch => "Drag on screen to slow time, aim, and release.",
        }
    }

    pub fn tutorial_skate_hint(self) -> &'static str {
        match self {
            Self::KeyboardMouse => "Slopes accelerate you automatically — hold Down to dive faster.",
            Self::Xbox => "Slopes accelerate you automatically — hold Down to dive faster.",
            Self::PlayStation => "Slopes accelerate you automatically — hold Down to dive faster.",
            Self::Touch => "Slopes accelerate you automatically — hold Down to dive faster.",
        }
    }

    pub fn tutorial_begin_prompt(self) -> &'static str {
        match self {
            Self::KeyboardMouse => "Z / Enter / Click to begin",
            Self::Xbox => "A / Menu to begin",
            Self::PlayStation => "X / Options to begin",
            Self::Touch => "Tap Jump to begin",
        }
    }
}

/// Equipped swappable Gadget slot (`RB` / `R1` / `Right-Click` / `F`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GadgetKind {
    #[default]
    None,
    UncleSemtex,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SemtexPhase {
    Flying,
    StuckWall,
    StuckEnemy(usize),
    Returning,
}

#[derive(Debug, Clone, Copy)]
pub struct SemtexState {
    pub phase: SemtexPhase,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub fuse: u16,
    pub prism_cd: u8,
    pub stick_off_x: f32,
    pub stick_off_y: f32,
}

/// Which single cardinal face of The Cube deploys triangular Frost Spikes!
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpikeFace {
    Left,
    Right,
    Up,
    Down,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Speaker {
    Cube,
    Ashton,
    Merchant,
    PurpleJustin,
    Tablet,
}

#[derive(Debug, Clone)]
pub struct Dialogue {
    pub speaker: Speaker,
    pub page_speakers: Vec<Speaker>,
    pub pages: Vec<String>,
    pub page_idx: usize,
    pub char_idx: usize,
    pub char_tick: u8,
    pub vanish_ashton_on_close: bool,
}

impl Dialogue {
    pub fn current_text(&self) -> &str {
        self.pages.get(self.page_idx).map(|s| s.as_str()).unwrap_or("")
    }

    pub fn current_speaker(&self) -> Speaker {
        self.page_speakers
            .get(self.page_idx)
            .copied()
            .unwrap_or(self.speaker)
    }

    pub fn is_page_done(&self) -> bool {
        self.char_idx >= self.current_text().chars().count()
    }
}

/// Hanging gothic Tarnished Bell — rings on impact, bounces cleanly & refreshes mid-air launch!
#[derive(Debug, Clone)]
pub struct Bumper {
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub hit_flash: u8,
    /// Decaying visual pendulum sway timer (`72 -> 0`) triggered when rung.
    pub sway_timer: u8,
}

/// Overheating wall/ceiling furnace vent (`Flue` in LDtk) that builds heat diegetically
/// and erupts with a readable 5-way ember fan for Bullet-Time Aim & melt-and-refreeze grazing.
#[derive(Debug, Clone, Copy)]
pub struct KilnVent {
    pub x: f32,
    pub y: f32,
    /// `0 = Left`, `1 = Right`, `2 = Down`, `3 = Up`.
    pub dir: u8,
    pub interval: u16,
    pub phase: u16,
    pub timer: u16,
    pub burst_cd: u8,
}

/// Heavy dark Iron-Rime Barrier — shattered only by slamming with active Frost Spikes (no text numbers!).
#[derive(Debug, Clone)]
pub struct RimeBarrier {
    pub id: u8,
    pub x: f32,
    pub y: f32, // bottom edge
    pub w: f32,
    pub h: f32,
    pub broken: bool,
    pub shake: u8,
}

/// Brass Shortcut Lever — hit with Tackle or Launch to permanently open a looping Iron Portcullis!
#[derive(Debug, Clone)]
pub struct GateLever {
    pub x: f32,
    pub y: f32, // bottom edge
    pub flag_id: u8,
}

#[derive(Debug, Clone)]
pub struct RuneTablet {
    pub x: f32,
    pub y: f32,
    pub flag_bit: u8,
    pub inscription: &'static str,
    pub cube_lines: Vec<&'static str>,
}

#[derive(Debug, Clone)]
pub struct Enemy {
    pub kind: EnemyKind,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub hp: i32,
    pub max_hp: i32,
    pub alive: bool,
    pub facing_right: bool,
    pub timer: u16,
    pub telegraph: bool,
    /// Boss telegraph intent: `0` = none, `1` = leap-slam, `2` = halberd-cleave, `3` = radial-bloom.
    pub boss_intent: u8,
    /// Active melee swing animation frames (`> 0` renders halberd cleave pose + slash arc!).
    pub swing_timer: u8,
    /// Brief ground-slam impact hold frames (`> 0` renders leap-slam impact frame 3!).
    pub slam_timer: u8,
    pub hurt_flash: u8,
    pub stagger: u8,
}

#[derive(Debug, Clone)]
pub struct Projectile {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub damage: i32,
    pub size: i32,
    pub color: u32,
    pub friendly: bool,
    pub life: u16,
    pub grazed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickupKind {
    Coin,
    Heart,
}

#[derive(Debug, Clone)]
pub struct Pickup {
    pub kind: PickupKind,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: u16,
    pub floating: bool,
    pub pickup_delay: u8,
}

#[derive(Debug, Clone)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub color: u32,
    pub life: u16,
    pub size: i32,
}

#[derive(Debug, Clone)]
pub struct DamagePop {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub color: u32,
    pub life: u8,
}

#[derive(Debug, Clone, Copy)]
pub struct MeltCarve {
    /// Local offset relative to The Cube's center `(px, py - 12.0)`.
    pub lx: f32,
    pub ly: f32,
    pub r: f32,
    pub max_r: f32,
    pub life: u8,
    pub max_life: u8,
}

#[derive(Debug, Clone)]
pub struct Transition {
    pub dx: i32,
    pub dy: i32,
    pub frame: u8,
}

/// Player position, movement, combat, sliding & frost-spike runtime state.
#[derive(Debug, Clone)]
pub struct PlayerState {
    pub px: f32,
    pub py: f32,
    pub vx: f32,
    pub vy: f32,
    pub facing_right: bool,
    pub on_ground: bool,
    pub coyote: u8,
    pub jump_buf: u8,
    pub dash_buf: u8,
    pub wall_coyote: u8,
    pub last_wall: i8,
    pub jump_launched: bool,
    pub hurt_timer: u8,
    pub hp: i32,
    pub soul_hp: i32,
    pub spikes_out: bool,
    /// Animated spike extension (`0.0` retracted -> `1.22` overshoot -> `1.0` extended).
    pub spike_anim: f32,
    pub spike_face: SpikeFace,
    pub clinging_wall: i8, // -1=left wall, 1=right wall, 2=ceiling, 0=free
    // --- Hold-to-Slick Glide + Quick-Tap Dash + Hold 360° Aimed Launch (Ice Cube Power) ---
    pub skating: bool,
    pub skid_timer: u8,
    pub slide_timer: u8,       // >0 while launching (armored collision body!)
    pub parry_timer: u8,       // >0 during first 8 frames of Dash/Launch (MirrorShades reflect window)
    pub is_heavy_launch: bool, // true = aimed 360° launch (2 dmg)
    pub slide_cd: u8,
    pub aiming: bool,
    pub aim_dx: f32,
    pub aim_dy: f32,
    pub aim_ticks: u16,
    /// Last Aim-Preview bounce/lock point so the subtle lock-on tick fires once per new target.
    pub aim_lock_pt: Option<(i32, i32)>,
    pub air_launches_left: u8, // 1 per ground/wall touch; refreshed by Tarnished Bells & Censer Wisps!
    pub bell_pitch_step: u8,   // Active Style/Flow chain count (0..=99 across Bells/Prisms/Stomps/Grazes)
    pub bells_in_chain: u8,    // Tarnished Bells rung in the current air chain (10+ triggers post-combo popup!)
    pub squash: f32,
    pub visual_angle: f32,
    /// Visual-only tumble spin rate (radians/frame) imparted by Bell, Prism, and stone bounces.
    pub ang_vel: f32,
    pub shade_glint: u8,
    pub enemy_hit_cd: u8,
    pub wall_hit_cd: u8,
    pub prism_cd: u8,
    /// True if the current active launch has bounced off a stone wall, floor, ceiling, or Prism.
    pub last_launch_banked: bool,
    /// Real-time bullet-graze notches carved out of The Cube's outer ice shell while refreezing.
    pub melt_carves: Vec<MeltCarve>,
    /// Dedicated swappable Gadget slot (`Uncle Semtex`, `Tom-E`, etc.).
    pub gadget: GadgetKind,
    pub gadget_cd: u8,
    pub semtex_aiming: bool,
    pub semtex: Option<SemtexState>,
}

/// Persistent world progression flags, inventory & run stats.
#[derive(Debug, Clone)]
pub struct ProgressState {
    pub shrine_room: usize,
    pub shop_bought: u8,
    pub gates_open: u8,
    pub broken_crystals_mask: u32,
    pub spikes_unlocked: bool,
    pub powers: std::collections::BTreeSet<String>,
    pub bosses_defeated: u8,
    pub seen_flags: u64,
    pub ashton_seen: u8,
    pub biomes_discovered: u8,
    pub deaths: u32,
    pub gold: u32,
    /// Highest Style/Flow air-chain achieved during the current run.
    pub max_chain: u8,
    pub items: Vec<ItemId>,
    pub stats: Stats,
}

/// Menu cursors, overlays & deferred menu actions.
#[derive(Debug, Clone)]
pub struct MenuState {
    pub title_cursor: u8,
    pub pause_cursor: u8,
    pub overwrite_cursor: u8,
    pub show_controls: bool,
    pub controls_cursor: u8,
    pub rebind_action: Option<u8>,
    pub pending_reset_controls: bool,
    pub rebind_supported: bool,
    pub key_bind_labels: [String; 4],
    pub show_settings: bool,
    pub settings_cursor: u8,
    pub intro_tick: u16,
    pub tutorial_tick: u16,
    pub pending_wheel: i8, // -1 = up, +1 = down (consumed by menu navigation)
    pub pending_menu_confirm: bool,
    pub pending_menu_cancel: bool,
    pub pending_start_new: bool,
    pub pending_r00_intro: bool,
    pub r00_intro_stage: u8,
    pub r00_ashton_y: f32,
    pub pending_continue: bool,
}

/// Edge-detection input cache, analog stick & mouse cursor state.
#[derive(Debug, Clone)]
pub struct InputTracker {
    pub prev_a: bool,
    pub prev_b: bool,
    pub prev_c: bool,
    pub prev_gadget: bool,
    pub prev_up: bool,
    pub prev_down: bool,
    pub prev_left: bool,
    pub prev_right: bool,
    pub prev_start: bool,
    pub prev_map: bool,
    pub prev_cancel: bool,
    pub prev_escape: bool,
    pub input_device: InputDevice,
    pub analog_x: f32,
    pub analog_y: f32,
    pub mouse_x: f32,
    pub mouse_y: f32,
    pub mouse_visible: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct FrostMark {
    pub x: f32,
    pub y: f32,
    pub w: i32,
    pub life: u8,
    pub max_life: u8,
}

/// Screen transitions, juice timers & transient VFX pools.
#[derive(Debug, Clone)]
pub struct FxState {
    pub particles: Vec<Particle>,
    pub dmg_pops: Vec<DamagePop>,
    pub afterimages: Vec<(f32, f32, u8, u32)>,
    pub shockwaves: Vec<(f32, f32, u8, u32)>,
    pub frost_marks: Vec<FrostMark>,
    pub banner: Option<(String, String, u32, u16)>,
    pub biome_card: Option<(u32, u16)>,
    pub room_toast: u16,
    pub hitstop: u8,
    pub shake: u8,
    pub fade_alpha: i32,
    pub fade_dir: i8,
    pub boss_drop_timer: u16,
    pub boss_bar_trail: f32,
    pub room_grace: u8,
}

#[derive(Debug, Clone)]
pub struct WorldState {
    pub mode: Mode,
    pub tick: u32,
    pub run_ticks: u32,
    pub rooms: Vec<WorldRoom>,
    pub cur_room: usize,
    pub cam_x: f32,
    pub cam_y: f32,
    pub dialogue: Option<Dialogue>,
    pub enemies: Vec<Enemy>,
    pub projectiles: Vec<Projectile>,
    pub pickups: Vec<Pickup>,
    pub player: PlayerState,
    pub progress: ProgressState,
    pub menu: MenuState,
    pub input: InputTracker,
    pub fx: FxState,
}
