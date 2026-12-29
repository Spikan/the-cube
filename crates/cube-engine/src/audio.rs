//! Hybrid audio engine for **THE CUBE — Act I: The Ashen Belfry**.
//! - **Music (BGM):** Streamed & looped MP3 tracks (`music/*.mp3`, Google Flow originals)
//!   played by `cube-app` (rodio) and `cube-web` (HTML5 Audio), keyed by `MusicTrack`.
//! - **SFX:** Real PCM `.wav` foley samples (`sfx/*.wav`) mixed with zero-latency
//!   16-bit Sega Genesis (YM2612) FM synth for pitch-scaled bells, UI clicks, and voice blips.

use crate::wav::{WavClip, WavMixer};
use crate::ym2612::{
    Ym2612, YmPatch, PATCH_BRONZE_BELL, PATCH_FM_BRASS, PATCH_GOTHIC_ORGAN, PATCH_SOFT_WOOD,
    PATCH_STEEL_PING, PATCH_WOOD_SMASH,
};

/// Master gain multiplier so the default 100% Music Vol slider sits comfortably under SFX.
/// Single source of truth shared by `cube-app` (rodio) and `cube-web` (HTML5 Audio).
pub const BGM_MASTER_GAIN: f32 = 0.29;

/// Act I streamed music tracks (mapped cleanly to `music/<slug>.mp3`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum MusicTrack {
    /// Title, Tutorial & R00 (`frost_causeway`).
    FrostCauseway = 0,
    /// R01 (`silent_narthex`), R02 (`belfry_shaft`), R04 (`bell_rope_nave`).
    AshenBelfry = 1,
    /// R03 (`cryo_sanctuary`), R06 (`kiln_threshold`), & R07 post-boss.
    CryoSanctuary = 2,
    /// R05 (`soot_cistern`) & R08 (`cooling_flue`).
    SootUndercroft = 3,
    /// R07 (`first_kiln` boss active).
    KilnWarden = 4,
    /// R09 (`high_spire_overlook`) & Victory.
    HighSpire = 5,
    /// Dedicated Mega Man 2–style Intro (`0:00–0:22`) -> Title Screen (`0:22+`).
    TitleIntro = 6,
}

impl MusicTrack {
    pub const ALL: [MusicTrack; 7] = [
        MusicTrack::FrostCauseway,
        MusicTrack::AshenBelfry,
        MusicTrack::CryoSanctuary,
        MusicTrack::SootUndercroft,
        MusicTrack::KilnWarden,
        MusicTrack::HighSpire,
        MusicTrack::TitleIntro,
    ];

    pub fn from_biome_and_boss(biome: u32, boss_mode: bool) -> Self {
        if boss_mode {
            return Self::KilnWarden;
        }
        match (biome.saturating_sub(1)) % 5 {
            0 => Self::FrostCauseway,
            1 => Self::AshenBelfry,
            2 | 3 => Self::SootUndercroft, // Reserve KilnWarden strictly for the active boss fight!
            _ => Self::HighSpire,
        }
    }

    #[inline]
    pub fn id(self) -> u8 {
        self as u8
    }

    #[inline]
    pub fn from_id(id: u8) -> Option<Self> {
        Self::ALL.get(id as usize).copied()
    }

    #[inline]
    pub fn slug(self) -> &'static str {
        match self {
            MusicTrack::FrostCauseway => "frost_causeway",
            MusicTrack::AshenBelfry => "ashen_belfry",
            MusicTrack::CryoSanctuary => "cryo_sanctuary",
            MusicTrack::SootUndercroft => "soot_undercroft",
            MusicTrack::KilnWarden => "kiln_warden",
            MusicTrack::HighSpire => "high_spire",
            MusicTrack::TitleIntro => "title_intro",
        }
    }

    #[inline]
    pub fn filename(self) -> &'static str {
        match self {
            MusicTrack::FrostCauseway => "frost_causeway.mp3",
            MusicTrack::AshenBelfry => "ashen_belfry.mp3",
            MusicTrack::CryoSanctuary => "cryo_sanctuary.mp3",
            MusicTrack::SootUndercroft => "soot_undercroft.mp3",
            MusicTrack::KilnWarden => "kiln_warden.mp3",
            MusicTrack::HighSpire => "high_spire.mp3",
            MusicTrack::TitleIntro => "title_intro.mp3",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum Sfx {
    Jump = 0,
    Skate = 1,
    Deflect = 2,
    Kill = 3,
    Dash = 4,
    ItemGet = 5,
    Pickup = 6,
    Hurt = 7,
    Death = 8,
    BossWin = 9,
    Land = 10,
    UiMove = 11,
    UiConfirm = 12,
    UiCancel = 13,
    Bounce = 14,
    Shatter = 15,
    SpikesOut = 16,
    VoiceMid = 17,
    VoiceUp = 18,
    Graze = 19,
    Bank = 20,
    Prism = 21,
}

pub const SFX_COUNT: usize = 22;

impl Sfx {
    pub fn from_id(id: u8) -> Option<Self> {
        match id {
            0 => Some(Self::Jump),
            1 => Some(Self::Skate),
            2 => Some(Self::Deflect),
            3 => Some(Self::Kill),
            4 => Some(Self::Dash),
            5 => Some(Self::ItemGet),
            6 => Some(Self::Pickup),
            7 => Some(Self::Hurt),
            8 => Some(Self::Death),
            9 => Some(Self::BossWin),
            10 => Some(Self::Land),
            11 => Some(Self::UiMove),
            12 => Some(Self::UiConfirm),
            13 => Some(Self::UiCancel),
            14 => Some(Self::Bounce),
            15 => Some(Self::Shatter),
            16 => Some(Self::SpikesOut),
            17 => Some(Self::VoiceMid),
            18 => Some(Self::VoiceUp),
            19 => Some(Self::Graze),
            20 => Some(Self::Bank),
            21 => Some(Self::Prism),
            _ => None,
        }
    }

    /// Optional PCM `.wav` foley override filename under `sfx/` (shared by `cube-app` & `cube-web`).
    /// Single source of truth so adding/renaming a WAV never drifts between desktop and web.
    #[inline]
    pub fn filename(self) -> Option<&'static str> {
        match self {
            Self::Jump => Some("jump.wav"),
            Self::Land => Some("land.wav"),
            Self::Skate => Some("skate.wav"),
            Self::Dash => Some("dash.wav"),
            Self::Deflect => Some("deflect.wav"),
            Self::SpikesOut => Some("spikes.wav"),
            Self::Kill => Some("kill.wav"),
            Self::Shatter => Some("shatter.wav"),
            Self::Hurt => Some("hurt.wav"),
            Self::Death => Some("death.wav"),
            _ => None,
        }
    }
}

#[derive(Clone, Copy)]
struct SeqEvent {
    patch: YmPatch,
    start_hz: f32,
    end_hz: f32,
    sweep: f32,
    gate_dur: f32,
    vol: f32,
    pan: i8,
    delay_frames: u16,
}

pub struct ChiptuneEngine {
    ym: Ym2612,
    wav: WavMixer,
    wav_slots: [Option<usize>; SFX_COUNT],
    current_track: MusicTrack,
    seq_queue: Vec<SeqEvent>,
    pub music_enabled: bool,
    pub music_volume: f32,
    pub sfx_volume: f32,
    pub stereo_warm: bool,
    pub sample_rate: u32,
    amb_rng: u32,
    amb_phase: f32,
    amb_lp_l: f32,
    amb_lp_r: f32,
    amb_gain: f32,
    amb_drip_cd: u32,
}

impl ChiptuneEngine {
    pub fn new(sample_rate: u32) -> Self {
        let sr = sample_rate.max(8000);
        Self {
            ym: Ym2612::new(sr),
            wav: WavMixer::new(),
            wav_slots: [None; SFX_COUNT],
            current_track: MusicTrack::FrostCauseway,
            seq_queue: Vec::with_capacity(16),
            music_enabled: true,
            music_volume: 1.0,
            sfx_volume: 1.0,
            stereo_warm: true,
            sample_rate: sr,
            amb_rng: 0xC0BE_5EED,
            amb_phase: 0.0,
            amb_lp_l: 0.0,
            amb_lp_r: 0.0,
            amb_gain: 0.0,
            amb_drip_cd: 90,
        }
    }

    pub fn set_sample_rate(&mut self, sr: u32) {
        let s = sr.max(8000);
        self.sample_rate = s;
        self.ym.set_sample_rate(s);
    }

    /// Load a custom 16-bit PCM `.wav` override for any SFX event (falls back to YM2612 if unset).
    pub fn load_sfx_wav(&mut self, kind: Sfx, bytes: &[u8]) -> bool {
        let Some(clip) = WavClip::from_bytes(bytes) else {
            return false;
        };
        let slot = &mut self.wav_slots[kind as usize];
        if let Some(id) = *slot {
            self.wav.replace_clip(id, clip);
        } else {
            *slot = Some(self.wav.add_clip(clip));
        }
        true
    }

    #[inline]
    fn midi_hz(note: i32) -> f32 {
        440.0 * 2.0f32.powf((note - 69) as f32 / 12.0)
    }

    pub fn trigger(&mut self, kind: Sfx) {
        self.trigger_param(kind, 0);
    }

    pub fn trigger_bounce(&mut self, combo: u8) {
        self.trigger_param(Sfx::Bounce, combo);
    }

    /// Pitch-ascending crystalline glass chime for 45° Ice Prism reflections.
    pub fn trigger_prism_bank(&mut self, chain: u8) {
        self.trigger_param(Sfx::Prism, chain);
    }

    pub fn trigger_voice(&mut self, rising: bool) {
        self.trigger_param(if rising { Sfx::VoiceUp } else { Sfx::VoiceMid }, 0);
    }

    /// Character-specific YM2612 dialogue voice blips for Cube, Ashton, Merchant & Carved Steles.
    pub fn trigger_speaker_voice(&mut self, speaker: crate::types::Speaker, rising: bool, seed: usize) {
        // Subtle deterministic ±4% per-character inflection so dialogue feels conversational.
        const JITTER: [f32; 5] = [0.96, 1.0, 1.03, 0.98, 1.04];
        let j = JITTER[seed % JITTER.len()];
        match speaker {
            crate::types::Speaker::Cube => {
                if rising {
                    self.ym.play_sfx(PATCH_SOFT_WOOD, 370.0 * j, 515.0 * j, 16.0, 0.052, 0.16, 0, 0.0, 40.0, 0.2);
                } else {
                    self.ym.play_sfx(PATCH_SOFT_WOOD, 345.0 * j, 375.0 * j, 18.0, 0.028, 0.14, 0, 0.0, 40.0, 0.2);
                }
            }
            crate::types::Speaker::Ashton => {
                // Low, dry, tired deadpan baritone sag
                self.ym.play_sfx(PATCH_FM_BRASS, 174.0 * j, 152.0 * j, 14.0, 0.030, 0.13, 0, 0.0, 44.0, 0.18);
            }
            crate::types::Speaker::Merchant => {
                // Warm, hollow mystical abbey chime-organ murmur
                self.ym.play_sfx(PATCH_GOTHIC_ORGAN, 255.0 * j, 272.0 * j, 10.0, 0.038, 0.13, 0, 0.0, 40.0, 0.20);
            }
            crate::types::Speaker::PurpleJustin => {
                // Detached, soft low-register hoodie-drifter murmur
                self.ym.play_sfx(PATCH_SOFT_WOOD, 212.0 * j, 198.0 * j, 12.0, 0.034, 0.12, 0, 0.0, 46.0, 0.18);
            }
            crate::types::Speaker::Tablet => {
                // Soft solemn stone-etch tick on carved abbey steles
                self.ym.play_sfx(PATCH_WOOD_SMASH, 148.0 * j, 88.0 * j, 22.0, 0.018, 0.085, 0, 0.05, 52.0, 0.16);
            }
        }
    }

    /// Signature 3-note lone-wanderer whistle motif played when Ashton appears (Proto Man vibe!).
    pub fn play_ashton_whistle(&mut self) {
        for &(midi, dur, delay) in &[(76, 0.16, 0u16), (71, 0.18, 11), (69, 0.34, 24)] {
            let hz = Self::midi_hz(midi);
            self.seq_queue.push(SeqEvent {
                patch: PATCH_SOFT_WOOD,
                start_hz: hz * 0.985,
                end_hz: hz,
                sweep: 18.0,
                gate_dur: dur,
                vol: 0.24,
                pan: 0,
                delay_frames: delay,
            });
        }
    }

    fn trigger_param(&mut self, kind: Sfx, param: u8) {
        if let Some(clip) = self.wav_slots[kind as usize] {
            let vol = match kind {
                Sfx::Bounce => 0.85,
                Sfx::Pickup => 0.72,
                Sfx::Land => 0.55,
                Sfx::Skate => 0.52,
                Sfx::UiMove | Sfx::UiConfirm | Sfx::UiCancel => 0.60,
                _ => 0.82,
            };
            self.wav.play(clip, self.sample_rate, vol);
            return;
        }

        match kind {
            Sfx::Jump => {
                self.ym.play_sfx(PATCH_SOFT_WOOD, 195.0, 390.0, 14.0, 0.08, 0.34, 0, 0.08, 45.0, 0.25);
            }
            Sfx::Land => {
                self.ym.play_sfx(PATCH_WOOD_SMASH, 118.0, 52.0, 18.0, 0.055, 0.30, 0, 0.14, 48.0, 0.20);
            }
            Sfx::Skate => {
                self.ym.play_sfx(PATCH_SOFT_WOOD, 460.0, 260.0, 10.0, 0.065, 0.20, 0, 0.22, 34.0, 0.32);
            }
            Sfx::Dash => {
                self.ym.play_sfx(PATCH_FM_BRASS, 220.0, 82.0, 14.0, 0.11, 0.34, 0, 0.26, 22.0, 0.26);
            }
            Sfx::Deflect => {
                self.ym.play_sfx(PATCH_STEEL_PING, 540.0, 380.0, 16.0, 0.14, 0.36, 0, 0.16, 36.0, 0.28);
            }
            Sfx::SpikesOut => {
                // Soft crystalline pop (gentle fallback if spikes.wav isn't loaded)
                self.ym.play_sfx(PATCH_SOFT_WOOD, 330.0, 520.0, 18.0, 0.045, 0.20, 0, 0.02, 55.0, 0.24);
            }
            Sfx::Kill => {
                self.ym.play_sfx(PATCH_WOOD_SMASH, 150.0, 48.0, 14.0, 0.14, 0.40, 0, 0.26, 20.0, 0.20);
            }
            Sfx::Shatter => {
                self.ym.play_sfx(PATCH_WOOD_SMASH, 175.0, 52.0, 13.0, 0.16, 0.38, 0, 0.32, 22.0, 0.24);
            }
            Sfx::Hurt => {
                self.ym.play_sfx(PATCH_FM_BRASS, 165.0, 62.0, 14.0, 0.16, 0.40, 0, 0.20, 22.0, 0.20);
            }
            Sfx::Pickup => {
                self.seq_queue.push(SeqEvent {
                    patch: PATCH_SOFT_WOOD,
                    start_hz: Self::midi_hz(69),
                    end_hz: Self::midi_hz(69),
                    sweep: 0.0,
                    gate_dur: 0.055,
                    vol: 0.22,
                    pan: 0,
                    delay_frames: 0,
                });
                self.seq_queue.push(SeqEvent {
                    patch: PATCH_SOFT_WOOD,
                    start_hz: Self::midi_hz(74),
                    end_hz: Self::midi_hz(74),
                    sweep: 0.0,
                    gate_dur: 0.09,
                    vol: 0.22,
                    pan: 0,
                    delay_frames: 3,
                });
            }
            Sfx::UiMove => {
                self.ym.play_sfx(PATCH_SOFT_WOOD, 440.0, 520.0, 24.0, 0.03, 0.18, 0, 0.0, 40.0, 0.2);
            }
            Sfx::UiConfirm => {
                self.seq_queue.push(SeqEvent {
                    patch: PATCH_SOFT_WOOD,
                    start_hz: Self::midi_hz(69),
                    end_hz: Self::midi_hz(69),
                    sweep: 0.0,
                    gate_dur: 0.07,
                    vol: 0.24,
                    pan: 0,
                    delay_frames: 0,
                });
                self.seq_queue.push(SeqEvent {
                    patch: PATCH_SOFT_WOOD,
                    start_hz: Self::midi_hz(76),
                    end_hz: Self::midi_hz(76),
                    sweep: 0.0,
                    gate_dur: 0.14,
                    vol: 0.26,
                    pan: 0,
                    delay_frames: 3,
                });
            }
            Sfx::UiCancel => {
                self.ym.play_sfx(PATCH_SOFT_WOOD, 392.0, 294.0, 14.0, 0.09, 0.24, 0, 0.0, 40.0, 0.2);
            }
            Sfx::VoiceMid => {
                self.ym.play_sfx(PATCH_SOFT_WOOD, 330.0, 355.0, 18.0, 0.03, 0.14, 0, 0.0, 40.0, 0.2);
            }
            Sfx::VoiceUp => {
                self.ym.play_sfx(PATCH_SOFT_WOOD, 370.0, 510.0, 16.0, 0.055, 0.17, 0, 0.0, 40.0, 0.2);
            }
            Sfx::Bounce => {
                // Dedicated single-voice Tarnished Bell + escalating harmonic sparkle on higher combos!
                let notes = [57, 60, 62, 65, 67, 69, 72, 74, 77, 79, 81, 84];
                let idx = (param as usize).min(notes.len() - 1);
                let n = notes[idx];
                let hz = Self::midi_hz(n);
                self.ym.play_bell(PATCH_BRONZE_BELL, hz, 0.42, 0.38, 0);
                // Layer warm, stereo-panned crystalline harmonics as the chain climbs!
                if param >= 3 {
                    let pan = if (param % 2) == 0 { 1 } else { -1 };
                    let fifth_hz = Self::midi_hz(n + 7);
                    self.seq_queue.push(SeqEvent {
                        patch: PATCH_SOFT_WOOD,
                        start_hz: fifth_hz,
                        end_hz: fifth_hz * 1.005,
                        sweep: 4.0,
                        gate_dur: 0.14,
                        vol: 0.14,
                        pan,
                        delay_frames: 2,
                    });
                }
                if param >= 6 {
                    let pan = if (param % 2) == 0 { -1 } else { 1 };
                    let oct_hz = Self::midi_hz((n + 12).min(96));
                    self.seq_queue.push(SeqEvent {
                        patch: PATCH_SOFT_WOOD,
                        start_hz: oct_hz,
                        end_hz: oct_hz,
                        sweep: 0.0,
                        gate_dur: 0.16,
                        vol: 0.13,
                        pan,
                        delay_frames: 4,
                    });
                }
                if param >= 10 {
                    // Euphoric S/SS/SSS shimmering upper sparkle triad tail!
                    let spark_hz = Self::midi_hz((n + 14).min(98));
                    self.seq_queue.push(SeqEvent {
                        patch: PATCH_FM_BRASS,
                        start_hz: spark_hz,
                        end_hz: spark_hz,
                        sweep: 0.0,
                        gate_dur: 0.18,
                        vol: 0.10,
                        pan: 0,
                        delay_frames: 6,
                    });
                }
            }
            Sfx::ItemGet => {
                let notes = [74, 78, 81];
                for (i, &n) in notes.iter().enumerate() {
                    self.seq_queue.push(SeqEvent {
                        patch: PATCH_SOFT_WOOD,
                        start_hz: Self::midi_hz(n),
                        end_hz: Self::midi_hz(n),
                        sweep: 0.0,
                        gate_dur: if i == 2 { 0.16 } else { 0.08 },
                        vol: 0.21,
                        pan: 0,
                        delay_frames: (i as u16) * 4,
                    });
                }
            }
            Sfx::BossWin => {
                let notes = [50, 57, 62, 66, 69, 74, 78, 81];
                for (i, &n) in notes.iter().enumerate() {
                    self.seq_queue.push(SeqEvent {
                        patch: if i < 4 { PATCH_FM_BRASS } else { PATCH_BRONZE_BELL },
                        start_hz: Self::midi_hz(n),
                        end_hz: Self::midi_hz(n),
                        sweep: 0.0,
                        gate_dur: 0.50,
                        vol: 0.28,
                        pan: if i % 2 == 0 { -1 } else { 1 },
                        delay_frames: (i as u16) * 6,
                    });
                }
            }
            Sfx::Death => {
                let notes = [62, 58, 55, 50, 45, 38];
                for (i, &n) in notes.iter().enumerate() {
                    self.seq_queue.push(SeqEvent {
                        patch: PATCH_GOTHIC_ORGAN,
                        start_hz: Self::midi_hz(n),
                        end_hz: Self::midi_hz(n),
                        sweep: 0.0,
                        gate_dur: 0.35,
                        vol: 0.28 * (1.0 - i as f32 * 0.08),
                        pan: 0,
                        delay_frames: (i as u16) * 7,
                    });
                }
                self.ym.play_sfx(PATCH_WOOD_SMASH, 110.0, 40.0, 9.0, 0.24, 0.34, 0, 0.25, 14.0, 0.16);
            }
            Sfx::Graze => {
                // Soft, crisp steam-sizzle when fire melts outer ice (never shrill!).
                self.ym.play_sfx(PATCH_STEEL_PING, 1180.0, 1580.0, 22.0, 0.04, 0.16, 0, 0.06, 52.0, 0.24);
                self.ym.play_sfx(PATCH_SOFT_WOOD, 680.0, 960.0, 16.0, 0.032, 0.11, 0, 0.10, 42.0, 0.20);
            }
            Sfx::Bank => {
                // Tight, chunky Genesis FM impact thud for ground/wall/ceiling bounces (dry, low resonance!)
                self.ym.play_sfx(PATCH_WOOD_SMASH, 168.0, 48.0, 26.0, 0.055, 0.42, 0, 0.14, 46.0, 0.18);
                self.ym.play_sfx(PATCH_FM_BRASS, 195.0, 92.0, 24.0, 0.030, 0.18, 0, 0.0, 48.0, 0.16);
            }
            Sfx::Prism => {
                // Warm mid-register glass reflection chime (full octave lower, zero shrill overtone!)
                const SCALE: [u8; 8] = [60, 62, 64, 67, 69, 71, 72, 74];
                let midi = SCALE[(param as usize).min(SCALE.len() - 1)];
                let hz = Self::midi_hz(midi as i32);
                self.ym.play_sfx(PATCH_SOFT_WOOD, hz, hz * 1.03, 10.0, 0.11, 0.28, 0, 0.02, 36.0, 0.22);
                self.ym.play_sfx(PATCH_STEEL_PING, hz, hz * 1.01, 6.0, 0.10, 0.18, 0, 0.02, 36.0, 0.22);
            }
        }
    }

    /// Soft, low, distance-attenuated furnace vent puff (no harsh high frequencies).
    pub fn trigger_vent_puff(&mut self, proximity: f32) {
        let vol = 0.11 * proximity.clamp(0.0, 1.0);
        self.ym.play_sfx(PATCH_WOOD_SMASH, 96.0, 52.0, 14.0, 0.07, vol, 0, 0.18, 28.0, 0.16);
    }

    /// Warm, subtle low-volume tactile blip when 360° Aim Preview snaps onto a new target.
    pub fn trigger_aim_tick(&mut self) {
        self.ym.play_sfx(PATCH_SOFT_WOOD, 340.0, 440.0, 18.0, 0.018, 0.085, 0, 0.0, 48.0, 0.16);
    }

    /// Velvety downward frost-inhale / time-slow hum when entering 360° Bullet-Time Aim-Freeze.
    pub fn trigger_aim_enter(&mut self) {
        self.ym.play_sfx(PATCH_SOFT_WOOD, 320.0, 155.0, 14.0, 0.09, 0.14, 0, 0.04, 30.0, 0.18);
    }

    /// Heavy metallic halberd blade-whoosh + deep cathedral sub-boom for Belfry Keeper cleaves.
    pub fn trigger_boss_cleave(&mut self) {
        self.ym.play_sfx(PATCH_FM_BRASS, 260.0, 74.0, 16.0, 0.16, 0.38, 0, 0.24, 24.0, 0.26);
        self.ym.play_sfx(PATCH_WOOD_SMASH, 130.0, 42.0, 18.0, 0.14, 0.42, 0, 0.20, 26.0, 0.20);
    }

    /// Crushing low sub-thud for Kiln Brute ground-pounds and Belfry Keeper leap-slams.
    pub fn trigger_heavy_slam(&mut self, is_boss: bool) {
        let vol = if is_boss { 0.48 } else { 0.38 };
        self.ym.play_sfx(PATCH_WOOD_SMASH, 118.0, 34.0, 20.0, 0.16, vol, 0, 0.28, 22.0, 0.20);
        if is_boss {
            self.ym.play_sfx(PATCH_FM_BRASS, 96.0, 46.0, 14.0, 0.18, 0.28, 0, 0.08, 20.0, 0.22);
        }
    }

    /// Crisp metallic tower-shield CLANG when dashing into a Shield Acolyte's front guard.
    pub fn trigger_shield_clang(&mut self) {
        self.ym.play_sfx(PATCH_STEEL_PING, 460.0, 390.0, 14.0, 0.11, 0.30, 0, 0.12, 42.0, 0.26);
        self.ym.play_sfx(PATCH_WOOD_SMASH, 220.0, 96.0, 22.0, 0.045, 0.24, 0, 0.06, 48.0, 0.18);
    }

    /// Punchy ascending Genesis FM chord stinger when climbing Style rank tiers (C->B->A->S->SS->SSS).
    pub fn trigger_style_rank_up(&mut self, tier: u8) {
        let base_midi: i32 = match tier {
            1 => 57, // B
            2 => 60, // A
            3 => 62, // S
            4 => 64, // SS
            _ => 67, // SSS
        };
        let high = tier >= 3;
        for &(off, delay, vol) in &[(0, 0u16, 0.18f32), (7, 2, 0.19), (12, 5, 0.21)] {
            let hz = Self::midi_hz(base_midi + off);
            self.seq_queue.push(SeqEvent {
                patch: if high && off == 12 { PATCH_FM_BRASS } else { PATCH_SOFT_WOOD },
                start_hz: hz,
                end_hz: hz * 1.008,
                sweep: 5.0,
                gate_dur: if off == 12 { 0.18 } else { 0.10 },
                vol,
                pan: if off == 7 { -1 } else if off == 12 { 1 } else { 0 },
                delay_frames: delay,
            });
        }
    }

    /// Shimmering 3-note crystalline icy sanctuary chord when resting at a Cryo Font.
    pub fn trigger_font_rest(&mut self) {
        for &(midi, delay, dur) in &[(60, 0u16, 0.14f32), (64, 4, 0.16), (67, 8, 0.28), (72, 12, 0.34)] {
            let hz = Self::midi_hz(midi);
            self.seq_queue.push(SeqEvent {
                patch: PATCH_SOFT_WOOD,
                start_hz: hz,
                end_hz: hz,
                sweep: 0.0,
                gate_dur: dur,
                vol: 0.22,
                pan: if delay % 8 == 0 { -1 } else { 1 },
                delay_frames: delay,
            });
        }
    }

    pub fn reset_music(&mut self) {
        self.seq_queue.clear();
    }

    pub fn step_frame_stereo(&mut self, playing_music: bool, boss_mode: bool) -> Vec<i16> {
        self.step_frame_stereo_floor(playing_music, boss_mode, 1)
    }

    pub fn step_frame_stereo_floor(
        &mut self,
        playing_music: bool,
        boss_mode: bool,
        floor: u32,
    ) -> Vec<i16> {
        let track = MusicTrack::from_biome_and_boss(floor, boss_mode);
        self.step_frame_stereo_track(playing_music, track)
    }

    pub fn step_frame_stereo_track(
        &mut self,
        playing_music: bool,
        track: MusicTrack,
    ) -> Vec<i16> {
        self.current_track = track;

        let mut i = 0;
        while i < self.seq_queue.len() {
            if self.seq_queue[i].delay_frames == 0 {
                let ev = self.seq_queue.swap_remove(i);
                self.ym.play_sfx(
                    ev.patch,
                    ev.start_hz,
                    ev.end_hz,
                    ev.sweep,
                    ev.gate_dur,
                    ev.vol,
                    ev.pan,
                    0.0,
                    30.0,
                    0.2,
                );
            } else {
                self.seq_queue[i].delay_frames -= 1;
                i += 1;
            }
        }

        let frames = (self.sample_rate as usize) / 60;
        let mut mix = self.ym.render_stereo_f32(frames.max(64), self.stereo_warm);
        self.wav.mix_into_f32(&mut mix);

        // Subtle zero-dependency room-tone ambience (wind, cistern drips, abbey air, furnace rumble)
        let target_amb = if playing_music && self.music_enabled && self.music_volume > 0.0 {
            self.music_volume.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let (lp_coeff, base_gain) = match track {
            MusicTrack::FrostCauseway | MusicTrack::HighSpire => (0.045f32, 0.024f32), // Cold alpine wind
            MusicTrack::SootUndercroft => (0.032, 0.016),                              // Damp cistern air
            MusicTrack::KilnWarden => (0.018, 0.028),                                  // Low furnace rumble
            _ => (0.022, 0.010),                                                       // Quiet vaulted abbey
        };
        let sr = self.sample_rate.max(8000) as f32;
        if target_amb > 0.0 && track == MusicTrack::SootUndercroft {
            if self.amb_drip_cd == 0 {
                let pan = if (self.amb_rng & 1) == 0 { -1 } else { 1 };
                let hz = 1020.0 + ((self.amb_rng >> 8) % 340) as f32;
                self.ym.play_sfx(PATCH_SOFT_WOOD, hz, hz * 0.72, -180.0, 0.045, 0.032 * target_amb, pan, 0.0, 22.0, 0.1);
                self.amb_drip_cd = 150 + (self.amb_rng % 160);
            } else {
                self.amb_drip_cd -= 1;
            }
        }
        if target_amb > 0.001 || self.amb_gain > 0.0005 {
            let n_pairs = mix.len() / 2;
            for i in 0..n_pairs {
                // Smooth fade in/out across pauses & room changes (zero click)
                self.amb_gain += (target_amb - self.amb_gain) * 0.002;
                self.amb_rng = self.amb_rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let n1 = (self.amb_rng as i32 as f32) / (i32::MAX as f32);
                self.amb_rng = self.amb_rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let n2 = (self.amb_rng as i32 as f32) / (i32::MAX as f32);
                self.amb_lp_l += (n1 - self.amb_lp_l) * lp_coeff;
                self.amb_lp_r += (n2 - self.amb_lp_r) * lp_coeff;
                self.amb_phase = (self.amb_phase + 1.0 / sr) % 1000.0;
                let swell = 0.62 + 0.38 * (self.amb_phase * 0.75).sin();
                let rumble = if track == MusicTrack::KilnWarden {
                    (self.amb_phase * std::f32::consts::TAU * 52.0).sin() * 0.35
                } else {
                    0.0
                };
                let g = base_gain * self.amb_gain * swell;
                mix[i * 2] += (self.amb_lp_l + rumble) * g;
                mix[i * 2 + 1] += (self.amb_lp_r + rumble) * g;
            }
        }

        let sv = self.sfx_volume.clamp(0.0, 1.0);
        // Single master tanh() soft-limiter prevents double-tanh distortion and WAV-end step clicks!
        mix.into_iter()
            .map(|s| ((s.tanh() * 0.90) * sv * 32767.0).clamp(-32767.0, 32767.0) as i16)
            .collect()
    }

    #[inline]
    pub fn current_track(&self) -> MusicTrack {
        self.current_track
    }
}
