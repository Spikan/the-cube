//! Menu state machine, dialogue typewriter, and mouse hover/scroll/click handlers.

use crate::audio::Sfx;
use crate::types::{InputDevice, Mode, Speaker};
use super::CubeGame;


pub(super) struct MenuFrameInput {
    pub up_edge: bool,
    pub down_edge: bool,
    pub left_edge: bool,
    pub right_edge: bool,
    pub jump_edge: bool,
    pub slide_edge: bool,
    pub pause_edge: bool,
    pub map_edge: bool,
    pub escape_edge: bool,
    pub m_confirm: bool,
    pub menu_ok: bool,
    pub menu_back: bool,
}

impl CubeGame {
    pub fn mouse_scroll(&mut self, dy: i8) {
        if dy != 0 {
            self.world.input.input_device = InputDevice::KeyboardMouse;
            self.world.menu.pending_wheel = if dy < 0 { -1 } else { 1 };
        }
    }

    /// Hover menu items at `480×270` logical canvas coordinates.
    pub fn mouse_menu_move(&mut self, sx: f32, sy: f32) {
        match self.world.mode {
            Mode::Title if self.world.menu.show_controls && self.world.menu.rebind_supported && self.world.menu.rebind_action.is_none() => {
                if (106.0..=374.0).contains(&sx) {
                    for i in 0..6u8 {
                        let y = 78.0 + i as f32 * 22.0;
                        if sy >= y - 5.0 && sy <= y + 14.0 {
                            if self.world.menu.controls_cursor != i {
                                self.world.menu.controls_cursor = i;
                                self.audio.trigger(Sfx::UiMove);
                            }
                            break;
                        }
                    }
                }
            }
            Mode::Title if self.world.menu.show_settings => {
                self.hover_settings(sx, sy);
            }
            Mode::Title if !self.world.menu.show_controls => {
                if (42.0..=182.0).contains(&sx) {
                    let item_count = if self.meta.has_save { 5u8 } else { 4u8 };
                    for i in 0..item_count {
                        let y = 136.0 + i as f32 * 17.0;
                        if sy >= y - 4.0 && sy <= y + 11.0 {
                            if self.world.menu.title_cursor != i {
                                self.world.menu.title_cursor = i;
                                self.audio.trigger(Sfx::UiMove);
                            }
                            break;
                        }
                    }
                }
            }
            Mode::ConfirmOverwrite => {
                if (128.0..=352.0).contains(&sx) {
                    for i in 0..2u8 {
                        let y = 128.0 + i as f32 * 18.0;
                        if sy >= y - 4.0 && sy <= y + 12.0 {
                            if self.world.menu.overwrite_cursor != i {
                                self.world.menu.overwrite_cursor = i;
                                self.audio.trigger(Sfx::UiMove);
                            }
                            break;
                        }
                    }
                }
            }
            Mode::PauseMenu if self.world.menu.show_controls && self.world.menu.rebind_supported && self.world.menu.rebind_action.is_none() => {
                if (106.0..=374.0).contains(&sx) {
                    for i in 0..6u8 {
                        let y = 78.0 + i as f32 * 22.0;
                        if sy >= y - 5.0 && sy <= y + 14.0 {
                            if self.world.menu.controls_cursor != i {
                                self.world.menu.controls_cursor = i;
                                self.audio.trigger(Sfx::UiMove);
                            }
                            break;
                        }
                    }
                }
            }
            Mode::PauseMenu if self.world.menu.show_settings => {
                self.hover_settings(sx, sy);
            }
            Mode::PauseMenu if !self.world.menu.show_controls => {
                if (134.0..=346.0).contains(&sx) {
                    for i in 0..6u8 {
                        let y = 84.0 + i as f32 * 17.0;
                        if sy >= y - 3.0 && sy <= y + 11.0 {
                            if self.world.menu.pause_cursor != i {
                                self.world.menu.pause_cursor = i;
                                self.audio.trigger(Sfx::UiMove);
                            }
                            break;
                        }
                    }
                }
            }
            _ => {}
        }
    }

    /// Click menu items at `480×270` logical coordinates (`right_click` acts as Back/Cancel).
    pub fn mouse_menu_click(&mut self, sx: f32, sy: f32, right_click: bool) {
        self.world.input.input_device = InputDevice::KeyboardMouse;
        if right_click {
            self.world.menu.pending_menu_cancel = true;
            return;
        }
        match self.world.mode {
            Mode::Title => {
                if self.world.menu.show_controls {
                    if self.world.menu.rebind_supported && self.world.menu.rebind_action.is_none() && (106.0..=374.0).contains(&sx) {
                        for i in 0..6u8 {
                            let y = 78.0 + i as f32 * 22.0;
                            if sy >= y - 5.0 && sy <= y + 14.0 {
                                self.world.menu.controls_cursor = i;
                                self.world.menu.pending_menu_confirm = true;
                                return;
                            }
                        }
                    } else {
                        self.world.menu.pending_menu_cancel = true;
                    }
                } else if self.world.menu.show_settings {
                    self.click_settings(sx, sy);
                } else if (42.0..=182.0).contains(&sx) {
                    let item_count = if self.meta.has_save { 5u8 } else { 4u8 };
                    for i in 0..item_count {
                        let y = 136.0 + i as f32 * 17.0;
                        if sy >= y - 4.0 && sy <= y + 11.0 {
                            self.world.menu.title_cursor = i;
                            self.world.menu.pending_menu_confirm = true;
                            break;
                        }
                    }
                }
            }
            Mode::ConfirmOverwrite => {
                if (128.0..=352.0).contains(&sx) {
                    for i in 0..2u8 {
                        let y = 128.0 + i as f32 * 18.0;
                        if sy >= y - 4.0 && sy <= y + 12.0 {
                            self.world.menu.overwrite_cursor = i;
                            self.world.menu.pending_menu_confirm = true;
                            break;
                        }
                    }
                }
            }
            Mode::PauseMenu => {
                if self.world.menu.show_controls {
                    if self.world.menu.rebind_supported && self.world.menu.rebind_action.is_none() && (106.0..=374.0).contains(&sx) {
                        for i in 0..6u8 {
                            let y = 78.0 + i as f32 * 22.0;
                            if sy >= y - 5.0 && sy <= y + 14.0 {
                                self.world.menu.controls_cursor = i;
                                self.world.menu.pending_menu_confirm = true;
                                return;
                            }
                        }
                    } else {
                        self.world.menu.pending_menu_cancel = true;
                    }
                } else if self.world.menu.show_settings {
                    self.click_settings(sx, sy);
                } else if (134.0..=346.0).contains(&sx) {
                    for i in 0..6u8 {
                        let y = 84.0 + i as f32 * 17.0;
                        if sy >= y - 3.0 && sy <= y + 11.0 {
                            self.world.menu.pause_cursor = i;
                            self.world.menu.pending_menu_confirm = true;
                            break;
                        }
                    }
                }
            }
            Mode::Intro | Mode::StatsView | Mode::Paused | Mode::Dead | Mode::Won => {
                self.world.menu.pending_menu_confirm = true;
            }
            Mode::Playing => {}
        }
    }


    pub(super) fn step_active_dialogue(
        &mut self,
        jump_edge: bool,
        pause_edge: bool,
        slide_edge: bool,
    ) -> Option<Vec<i16>> {
        if let Some(ref mut dlg) = self.world.dialogue {
            self.world.tick = self.world.tick.wrapping_add(1);
            let cur_speaker = dlg.current_speaker();
            let is_stele_page = cur_speaker == Speaker::Tablet && dlg.page_idx == 0;
            let full_len = dlg.current_text().chars().count();
            if dlg.char_idx < full_len {
                dlg.char_tick += 1;
                if dlg.char_tick >= 2 {
                    dlg.char_tick = 0;
                    if let Some(ch) = dlg.current_text().chars().nth(dlg.char_idx) {
                        if cur_speaker == Speaker::Cube && ch == '?' {
                            self.audio.trigger_speaker_voice(cur_speaker, true, dlg.char_idx);
                        } else if is_stele_page {
                            if ch.is_alphanumeric() && dlg.char_idx % 3 == 0 {
                                self.audio.trigger_speaker_voice(Speaker::Tablet, false, dlg.char_idx);
                            }
                        } else if ch.is_alphanumeric() && dlg.char_idx % 2 == 0 {
                            self.audio.trigger_speaker_voice(cur_speaker, false, dlg.char_idx);
                        }
                    }
                    dlg.char_idx += 1;
                }
            }
            if jump_edge || pause_edge || slide_edge {
                if !dlg.is_page_done() {
                    dlg.char_idx = full_len;
                    self.audio.trigger(Sfx::UiMove);
                } else if dlg.page_idx + 1 < dlg.pages.len() {
                    dlg.page_idx += 1;
                    dlg.char_idx = 0;
                    self.audio.trigger(Sfx::UiConfirm);
                } else {
                    let vanish_ashton = self
                        .world
                        .dialogue
                        .as_ref()
                        .map(|d| d.vanish_ashton_on_close)
                        .unwrap_or(false);
                    self.world.dialogue = None;
                    // Dramatic exit: after Ashton's R00 & R06 cameos, he vanishes in ash & red-scarf embers!
                    let cur = self.world.cur_room;
                    let rkey = self.world.rooms[cur].key;
                    if vanish_ashton && (rkey == "frost_causeway" || rkey == "kiln_threshold") {
                        if let Some((ax, ay)) = self.world.rooms[cur].ashton.take() {
                            self.world.fx.shockwaves.push((ax, ay - 14.0, 14, 0xFF5A6E));
                            self.spawn_burst(ax, ay - 14.0, 0x6E6478, 16);
                            self.spawn_burst(ax, ay - 18.0, 0xFF4458, 10);
                            self.world.fx.shake = 4;
                            self.audio.trigger(Sfx::Dash);
                        } else {
                            self.audio.trigger(Sfx::UiConfirm);
                        }
                    } else {
                        self.audio.trigger(Sfx::UiConfirm);
                    }
                }
            }
            let track = self.current_music_track();
            self.update_particles();
            return Some(self.audio.step_frame_stereo_track(true, track));
        }
        None
    }

    pub(super) fn step_menu_mode(&mut self, inp: MenuFrameInput) -> Option<Vec<i16>> {
        let MenuFrameInput {
            up_edge,
            down_edge,
            left_edge,
            right_edge,
            jump_edge,
            slide_edge,
            pause_edge,
            map_edge,
            escape_edge,
            m_confirm,
            menu_ok,
            menu_back,
        } = inp;
        match self.world.mode {
            Mode::Intro => {
                self.world.tick = self.world.tick.wrapping_add(1);
                let t = self.world.menu.intro_tick.saturating_add(1);
                self.world.menu.intro_tick = t;
                // Resonant belfry bell toll during Cut 4 (Tarnished Bells close-up)
                if t == 540 {
                    self.audio.trigger_bounce(1);
                }
                // Cut 5 (Summit Reveal): whoosh drop -> crisp icy slam -> sunglasses glint chime!
                if t == 730 {
                    self.audio.trigger(Sfx::Dash);
                } else if t == 742 {
                    self.audio.trigger(Sfx::Shatter);
                    self.audio.trigger(Sfx::Land);
                    self.world.fx.shake = 9;
                } else if t == 762 {
                    self.audio.trigger(Sfx::Prism);
                }
                if self.world.fx.shake > 0 {
                    self.world.fx.shake -= 1;
                }
                let skip = (jump_edge || slide_edge || pause_edge || escape_edge || m_confirm) && t > 18;
                if skip || t >= 1356 {
                    self.world.mode = Mode::Title;
                    self.world.fx.fade_alpha = 200;
                    self.world.fx.fade_dir = -1;
                    self.world.menu.intro_tick = 0;
                    if skip {
                        self.audio.trigger(Sfx::UiConfirm);
                    }
                }
                let track = self.current_music_track();
                return Some(self.audio.step_frame_stereo_track(true, track));
            }
            Mode::Title => {
                self.world.tick = self.world.tick.wrapping_add(1);
                if self.world.menu.show_controls {
                    self.step_controls_menu(up_edge, down_edge, menu_ok, menu_back);
                    let track = self.current_music_track();
                    return Some(self.audio.step_frame_stereo_track(true, track));
                }
                if self.world.menu.show_settings {
                    self.step_settings_menu(up_edge, down_edge, left_edge, right_edge, menu_ok, menu_back);
                    let track = self.current_music_track();
                    return Some(self.audio.step_frame_stereo_track(true, track));
                }
                let item_count = if self.meta.has_save { 5u8 } else { 4u8 };
                if self.world.menu.title_cursor >= item_count {
                    self.world.menu.title_cursor = 0;
                }
                if up_edge {
                    self.world.menu.title_cursor =
                        (self.world.menu.title_cursor + item_count - 1) % item_count;
                    self.audio.trigger(Sfx::UiMove);
                } else if down_edge {
                    self.world.menu.title_cursor = (self.world.menu.title_cursor + 1) % item_count;
                    self.audio.trigger(Sfx::UiMove);
                } else if menu_ok && self.world.fx.fade_dir == 0 {
                    let choice = if self.meta.has_save {
                        self.world.menu.title_cursor
                    } else {
                        self.world.menu.title_cursor + 1
                    };
                    match choice {
                        0 => {
                            self.world.menu.pending_continue = true;
                            self.world.fx.fade_dir = 1;
                            self.audio.trigger(Sfx::UiConfirm);
                        }
                        1 => {
                            if self.meta.has_save {
                                self.world.mode = Mode::ConfirmOverwrite;
                                self.world.menu.overwrite_cursor = 1;
                                self.audio.trigger(Sfx::UiConfirm);
                            } else {
                                self.world.menu.pending_start_new = true;
                                self.world.fx.fade_dir = 1;
                                self.audio.trigger(Sfx::UiConfirm);
                            }
                        }
                        2 => {
                            self.world.menu.show_settings = true;
                            self.world.menu.settings_cursor = 0;
                            self.audio.trigger(Sfx::UiConfirm);
                        }
                        3 => {
                            self.world.menu.show_controls = true;
                            self.audio.trigger(Sfx::UiConfirm);
                        }
                        _ => {
                            self.should_quit = true;
                            self.audio.trigger(Sfx::UiCancel);
                        }
                    }
                }
                let track = self.current_music_track();
                return Some(self.audio.step_frame_stereo_track(true, track));
            }
            Mode::ConfirmOverwrite => {
                self.world.tick = self.world.tick.wrapping_add(1);
                if self.world.fx.fade_dir > 0 {
                    // Fade-out to New Game is committed — ignore late back/nav presses so cancel can't race it.
                } else if up_edge || down_edge {
                    self.world.menu.overwrite_cursor ^= 1;
                    self.audio.trigger(Sfx::UiMove);
                } else if menu_back {
                    self.world.menu.pending_start_new = false;
                    self.world.mode = Mode::Title;
                    self.audio.trigger(Sfx::UiCancel);
                } else if menu_ok {
                    if self.world.menu.overwrite_cursor == 0 {
                        self.world.menu.pending_start_new = true;
                        self.world.fx.fade_dir = 1;
                        self.audio.trigger(Sfx::UiConfirm);
                    } else {
                        self.world.menu.pending_start_new = false;
                        self.world.mode = Mode::Title;
                        self.audio.trigger(Sfx::UiCancel);
                    }
                }
                let track = self.current_music_track();
                return Some(self.audio.step_frame_stereo_track(true, track));
            }
            Mode::PauseMenu => {
                self.world.tick = self.world.tick.wrapping_add(1);
                if self.world.menu.show_controls {
                    self.step_controls_menu(up_edge, down_edge, menu_ok, menu_back);
                    let track = self.current_music_track();
                    return Some(self.audio.step_frame_stereo_track(false, track));
                }
                if self.world.menu.show_settings {
                    self.step_settings_menu(up_edge, down_edge, left_edge, right_edge, menu_ok, menu_back);
                    let track = self.current_music_track();
                    return Some(self.audio.step_frame_stereo_track(false, track));
                }
                const N: u8 = 6;
                if self.world.menu.pause_cursor >= N {
                    self.world.menu.pause_cursor = 0;
                }
                if menu_back {
                    self.world.mode = Mode::Playing;
                    self.audio.trigger(Sfx::UiCancel);
                } else if map_edge {
                    self.world.mode = Mode::Paused;
                    self.audio.trigger(Sfx::UiConfirm);
                } else if up_edge {
                    self.world.menu.pause_cursor = (self.world.menu.pause_cursor + N - 1) % N;
                    self.audio.trigger(Sfx::UiMove);
                } else if down_edge {
                    self.world.menu.pause_cursor = (self.world.menu.pause_cursor + 1) % N;
                    self.audio.trigger(Sfx::UiMove);
                } else if menu_ok {
                    match self.world.menu.pause_cursor {
                        0 => {
                            self.world.mode = Mode::Playing;
                            self.audio.trigger(Sfx::UiConfirm);
                        }
                        1 => {
                            self.world.mode = Mode::Paused;
                            self.audio.trigger(Sfx::UiConfirm);
                        }
                        2 => {
                            self.world.mode = Mode::StatsView;
                            self.audio.trigger(Sfx::UiConfirm);
                        }
                        3 => {
                            self.world.menu.show_settings = true;
                            self.world.menu.settings_cursor = 0;
                            self.audio.trigger(Sfx::UiConfirm);
                        }
                        4 => {
                            self.world.menu.show_controls = true;
                            self.audio.trigger(Sfx::UiConfirm);
                        }
                        _ => {
                            if self.meta.has_save {
                                self.sync_save();
                            }
                            self.world.mode = Mode::Title;
                            self.world.menu.title_cursor = 0;
                            self.audio.trigger(Sfx::UiConfirm);
                        }
                    }
                }
                let track = self.current_music_track();
                return Some(self.audio.step_frame_stereo_track(false, track));
            }
            Mode::StatsView => {
                self.world.tick = self.world.tick.wrapping_add(1);
                if menu_back || menu_ok {
                    self.world.mode = Mode::PauseMenu;
                    self.audio.trigger(Sfx::UiCancel);
                } else if map_edge {
                    self.world.mode = Mode::Paused;
                    self.audio.trigger(Sfx::UiConfirm);
                }
                let track = self.current_music_track();
                return Some(self.audio.step_frame_stereo_track(false, track));
            }
            Mode::Paused => {
                self.world.tick = self.world.tick.wrapping_add(1);
                if map_edge {
                    self.world.mode = Mode::Playing;
                    self.audio.trigger(Sfx::UiCancel);
                } else if menu_back || menu_ok {
                    self.world.mode = Mode::PauseMenu;
                    self.audio.trigger(Sfx::UiCancel);
                }
                let track = self.current_music_track();
                return Some(self.audio.step_frame_stereo_track(false, track));
            }
            Mode::Dead => {
                self.world.tick = self.world.tick.wrapping_add(1);
                self.update_particles();
                if menu_ok {
                    let sh = self.world.progress.shrine_room;
                    let (sx, sy) = Self::shrine_spawn_in(&self.world.rooms, sh);
                    self.world.mode = Mode::Playing;
                    self.world.player.hp = self.world.progress.stats.max_hp;
                    self.world.player.soul_hp = self.world.progress.stats.base_armor.min(6);
                    self.world.player.hurt_timer = 45;
                    self.world.player.visual_angle = 0.0;
                    self.world.player.ang_vel = 0.0;
                    self.world.player.skating = false;
                    self.world.player.slide_cd = 0;
                    self.world.player.is_heavy_launch = false;
                    self.world.player.enemy_hit_cd = 0;
                    self.world.player.wall_hit_cd = 0;
                    self.world.player.parry_timer = 0;
                    self.world.player.aim_lock_pt = None;
                    self.world.player.aim_ticks = 0;
                    self.world.player.jump_buf = 0;
                    self.world.player.coyote = 0;
                    self.world.player.spikes_out = false;
                    self.world.player.skid_timer = 0;
                    self.world.player.squash = 0.0;
                    self.world.fx.hitstop = 0;
                    self.world.fx.fade_alpha = 220;
                    self.world.fx.fade_dir = -1;
                    self.reset_regular_enemies_on_rest();
                    self.enter_room(sh, sx, sy, None);
                    self.audio.trigger(Sfx::UiConfirm);
                }
                let track = self.current_music_track();
                return Some(self.audio.step_frame_stereo_track(false, track));
            }
            Mode::Won => {
                self.world.tick = self.world.tick.wrapping_add(1);
                self.update_particles();
                if self.world.fx.fade_dir > 0 {
                    // Fade-out to New Game already in flight — prevent returning to Playing before wipe fires.
                } else if up_edge {
                    self.world.menu.pending_start_new = true;
                    self.world.fx.fade_dir = 1;
                    self.audio.trigger(Sfx::UiConfirm);
                } else if menu_ok {
                    self.world.mode = Mode::Playing;
                    self.audio.trigger(Sfx::UiConfirm);
                }
                return Some(
                    self.audio
                        .step_frame_stereo_track(true, crate::audio::MusicTrack::HighSpire),
                );
            }
            Mode::Playing => {
                if escape_edge && self.world.player.aiming {
                    self.world.player.aiming = false;
                    self.world.player.aim_ticks = 0;
                    self.world.player.aim_lock_pt = None;
                    self.world.player.dash_buf = 0;
                    self.audio.trigger(Sfx::UiCancel);
                    return None;
                }
                if pause_edge || escape_edge {
                    self.world.player.aiming = false;
                    self.world.player.aim_ticks = 0;
                    self.world.player.aim_lock_pt = None;
                    self.world.mode = Mode::PauseMenu;
                    self.world.menu.pause_cursor = 0;
                    self.audio.trigger(Sfx::UiConfirm);
                    let track = self.current_music_track();
                    return Some(self.audio.step_frame_stereo_track(false, track));
                }
                if map_edge {
                    self.world.player.aiming = false;
                    self.world.player.aim_ticks = 0;
                    self.world.player.aim_lock_pt = None;
                    self.world.mode = Mode::Paused;
                    self.audio.trigger(Sfx::UiConfirm);
                    let track = self.current_music_track();
                    return Some(self.audio.step_frame_stereo_track(false, track));
                }
            }
        }
        None
    }

    pub fn finish_rebind(&mut self, action: u8, label: String) {
        if let Some(slot) = self.world.menu.key_bind_labels.get_mut(action as usize) {
            *slot = label;
        }
        self.world.menu.rebind_action = None;
        self.audio.trigger(Sfx::UiConfirm);
    }

    pub fn cancel_rebind(&mut self) {
        self.world.menu.rebind_action = None;
        self.audio.trigger(Sfx::UiCancel);
    }

    fn step_controls_menu(
        &mut self,
        up_edge: bool,
        down_edge: bool,
        menu_ok: bool,
        menu_back: bool,
    ) {
        if self.world.menu.rebind_action.is_some() {
            if menu_back {
                self.cancel_rebind();
            }
            return;
        }
        if !self.world.menu.rebind_supported {
            if menu_back || menu_ok {
                self.world.menu.show_controls = false;
                self.audio.trigger(Sfx::UiCancel);
            }
            return;
        }
        const N: u8 = 6;
        if self.world.menu.controls_cursor >= N {
            self.world.menu.controls_cursor = 0;
        }
        if menu_back {
            self.world.menu.show_controls = false;
            self.audio.trigger(Sfx::UiCancel);
        } else if up_edge {
            self.world.menu.controls_cursor = (self.world.menu.controls_cursor + N - 1) % N;
            self.audio.trigger(Sfx::UiMove);
        } else if down_edge {
            self.world.menu.controls_cursor = (self.world.menu.controls_cursor + 1) % N;
            self.audio.trigger(Sfx::UiMove);
        } else if menu_ok {
            match self.world.menu.controls_cursor {
                0..=3 => {
                    self.world.menu.rebind_action = Some(self.world.menu.controls_cursor);
                    self.audio.trigger(Sfx::UiConfirm);
                }
                4 => {
                    self.world.menu.pending_reset_controls = true;
                    self.audio.trigger(Sfx::UiConfirm);
                }
                _ => {
                    self.world.menu.show_controls = false;
                    self.audio.trigger(Sfx::UiCancel);
                }
            }
        }
    }

    fn hover_settings(&mut self, sx: f32, sy: f32) {
        if (114.0..=366.0).contains(&sx) {
            for i in 0..9u8 {
                let y = 66.0 + i as f32 * 16.0;
                if sy >= y - 4.0 && sy <= y + 11.0 {
                    if self.world.menu.settings_cursor != i {
                        self.world.menu.settings_cursor = i;
                        self.audio.trigger(Sfx::UiMove);
                    }
                    break;
                }
            }
        }
    }

    fn click_settings(&mut self, sx: f32, sy: f32) {
        if (114.0..=366.0).contains(&sx) {
            for i in 0..9u8 {
                let y = 66.0 + i as f32 * 16.0;
                if sy >= y - 4.0 && sy <= y + 11.0 {
                    self.world.menu.settings_cursor = i;
                    // Direct click-to-set on the 10-segment slider bars (x = 248..316, width 68px).
                    if (i == 0 || i == 1) && (244.0..=320.0).contains(&sx) {
                        let step = if sx < 248.0 {
                            0u8
                        } else {
                            ((sx - 246.0) / 7.0).floor().clamp(0.0, 10.0) as u8
                        };
                        if i == 0 {
                            self.audio.music_volume = step as f32 / 10.0;
                            self.audio.music_enabled = step > 0;
                            self.meta.music_vol = step;
                        } else {
                            self.audio.sfx_volume = step as f32 / 10.0;
                            self.meta.sfx_vol = step;
                        }
                        self.meta_dirty = true;
                        self.audio.trigger(Sfx::UiMove);
                    } else {
                        self.world.menu.pending_menu_confirm = true;
                    }
                    return;
                }
            }
        } else {
            self.world.menu.pending_menu_cancel = true;
        }
    }

    fn step_settings_menu(
        &mut self,
        up_edge: bool,
        down_edge: bool,
        left_edge: bool,
        right_edge: bool,
        menu_ok: bool,
        menu_back: bool,
    ) {
        const N: u8 = 9;
        let adjust_step = |cur_f: f32, delta: i32| -> (f32, u8) {
            let cur_i = ((cur_f * 10.0).round() as i32).clamp(0, 10);
            let next_i = (cur_i + delta).clamp(0, 10) as u8;
            (next_i as f32 / 10.0, next_i)
        };
        if menu_back {
            self.world.menu.show_settings = false;
            self.audio.trigger(Sfx::UiCancel);
        } else if up_edge {
            self.world.menu.settings_cursor = (self.world.menu.settings_cursor + N - 1) % N;
            self.audio.trigger(Sfx::UiMove);
        } else if down_edge {
            self.world.menu.settings_cursor = (self.world.menu.settings_cursor + 1) % N;
            self.audio.trigger(Sfx::UiMove);
        } else if left_edge || right_edge {
            let delta = if right_edge { 1 } else { -1 };
            match self.world.menu.settings_cursor {
                0 => {
                    let eff = if self.audio.music_enabled { self.audio.music_volume } else { 0.0 };
                    let (v, s) = adjust_step(eff, delta);
                    self.audio.music_volume = v;
                    self.audio.music_enabled = s > 0;
                    self.meta.music_vol = s;
                    self.meta_dirty = true;
                    self.audio.trigger(Sfx::UiMove);
                }
                1 => {
                    let (v, s) = adjust_step(self.audio.sfx_volume, delta);
                    self.audio.sfx_volume = v;
                    self.meta.sfx_vol = s;
                    self.meta_dirty = true;
                    self.audio.trigger(Sfx::UiMove);
                }
                2 => {
                    self.toggle_named_opt("opt:no_shake");
                    self.audio.trigger(Sfx::UiMove);
                }
                3 => {
                    self.toggle_named_opt("opt:hide_timer");
                    self.audio.trigger(Sfx::UiMove);
                }
                4 => {
                    self.toggle_named_opt("opt:scanlines");
                    self.audio.trigger(Sfx::UiMove);
                }
                5 => {
                    self.toggle_named_opt("opt:show_fps");
                    self.audio.trigger(Sfx::UiMove);
                }
                6 => {
                    self.toggle_named_opt("opt:hold_spikes");
                    self.audio.trigger(Sfx::UiMove);
                }
                7 => {
                    self.toggle_named_opt("opt:no_gpu_fx");
                    self.audio.trigger(Sfx::UiMove);
                }
                _ => {}
            }
        } else if menu_ok {
            match self.world.menu.settings_cursor {
                0 => {
                    let eff = if self.audio.music_enabled {
                        self.audio.music_volume
                    } else {
                        0.0
                    };
                    let cur_i = ((eff * 10.0).round() as i32).clamp(0, 10);
                    let next_i = ((cur_i + 1) % 11) as u8;
                    self.audio.music_volume = next_i as f32 / 10.0;
                    self.audio.music_enabled = next_i > 0;
                    self.meta.music_vol = next_i;
                    self.meta_dirty = true;
                    self.audio.trigger(Sfx::UiMove);
                }
                1 => {
                    let cur_i = ((self.audio.sfx_volume * 10.0).round() as i32).clamp(0, 10);
                    let next_i = ((cur_i + 1) % 11) as u8;
                    self.audio.sfx_volume = next_i as f32 / 10.0;
                    self.meta.sfx_vol = next_i;
                    self.meta_dirty = true;
                    self.audio.trigger(Sfx::UiMove);
                }
                2 => {
                    self.toggle_named_opt("opt:no_shake");
                    self.audio.trigger(Sfx::UiMove);
                }
                3 => {
                    self.toggle_named_opt("opt:hide_timer");
                    self.audio.trigger(Sfx::UiMove);
                }
                4 => {
                    self.toggle_named_opt("opt:scanlines");
                    self.audio.trigger(Sfx::UiMove);
                }
                5 => {
                    self.toggle_named_opt("opt:show_fps");
                    self.audio.trigger(Sfx::UiMove);
                }
                6 => {
                    self.toggle_named_opt("opt:hold_spikes");
                    self.audio.trigger(Sfx::UiMove);
                }
                7 => {
                    self.toggle_named_opt("opt:no_gpu_fx");
                    self.audio.trigger(Sfx::UiMove);
                }
                _ => {
                    self.world.menu.show_settings = false;
                    self.audio.trigger(Sfx::UiCancel);
                }
            }
        }
    }
}
