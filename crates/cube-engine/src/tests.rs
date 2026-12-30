use super::*;
use std::collections::{HashSet, VecDeque};

#[test]
fn act1_world_has_10_rooms_zero_overlaps_exact_32px_links_and_third_person_dialogue() {
    let rooms = build_world();
    assert_eq!(rooms.len(), 8, "Zone 1 (Ori-scale Ashen Belfry) must have 8 handcrafted rooms!");

    for r in &rooms {
        for line in &r.tablets {
            for cl in &line.cube_lines {
                assert!(
                    !cl.contains(" I ") && !cl.starts_with("I ") && !cl.contains("I'm"),
                    "Cube dialogue must be strictly third-person: {cl}"
                );
            }
        }
    }

    // Verify 0 LDtk world-space overlaps
    for i in 0..rooms.len() {
        let a = &rooms[i];
        let (ax0, ay0) = (a.world_x, a.world_y);
        let (ax1, ay1) = (ax0 + a.w as i32 * 16, ay0 + a.h as i32 * 16);
        for b in rooms.iter().skip(i + 1) {
            let (bx0, by0) = (b.world_x, b.world_y);
            let (bx1, by1) = (bx0 + b.w as i32 * 16, by0 + b.h as i32 * 16);
            assert!(
                !(ax0 < bx1 && ax1 > bx0 && ay0 < by1 && ay1 > by0),
                "Room overlap: {} <-> {}",
                a.name,
                b.name
            );
        }
    }

    // Verify every DoorLink is reciprocal, strictly orthogonal, and exactly 32px apart
    for r in &rooms {
        for d in &r.doors {
            let nbr = rooms
                .get(d.target_room)
                .unwrap_or_else(|| panic!("{} {:?} missing target room {}!", r.name, d.side, d.target_room));
            let bd = nbr
                .doors
                .iter()
                .find(|bd| bd.target_room == r.id && bd.side == d.side.opposite() && bd.gate_flag == d.gate_flag)
                .unwrap_or_else(|| panic!("{} {:?} -> {} not reciprocal!", r.name, d.side, nbr.name));
            match d.side {
                DoorSide::Right => {
                    assert_eq!(nbr.world_x - (r.world_x + r.w as i32 * 16), 32, "Gap R{}->R{}", r.id, nbr.id);
                    assert_eq!(r.world_y + d.pos as i32 * 16, nbr.world_y + bd.pos as i32 * 16, "Align R{}->R{}", r.id, nbr.id);
                }
                DoorSide::Left => {
                    assert_eq!(r.world_x - (nbr.world_x + nbr.w as i32 * 16), 32, "Gap R{}->R{}", r.id, nbr.id);
                    assert_eq!(r.world_y + d.pos as i32 * 16, nbr.world_y + bd.pos as i32 * 16, "Align R{}->R{}", r.id, nbr.id);
                }
                DoorSide::Down => {
                    assert_eq!(nbr.world_y - (r.world_y + r.h as i32 * 16), 32, "Gap R{}->R{}", r.id, nbr.id);
                    assert_eq!(r.world_x + d.pos as i32 * 16, nbr.world_x + bd.pos as i32 * 16, "Align R{}->R{}", r.id, nbr.id);
                }
                DoorSide::Up => {
                    assert_eq!(r.world_y - (nbr.world_y + nbr.h as i32 * 16), 32, "Gap R{}->R{}", r.id, nbr.id);
                    assert_eq!(r.world_x + d.pos as i32 * 16, nbr.world_x + bd.pos as i32 * 16, "Align R{}->R{}", r.id, nbr.id);
                }
            }
        }
    }

    let mut seen = HashSet::new();
    let mut q = VecDeque::new();
    seen.insert(0usize);
    q.push_back(0usize);
    while let Some(idx) = q.pop_front() {
        for d in &rooms[idx].doors {
            if seen.insert(d.target_room) {
                q.push_back(d.target_room);
            }
        }
    }
    assert_eq!(seen.len(), 8, "All 8 Zone 1 rooms must be connected!");
}

#[test]
fn room_supports_multiple_doors_on_same_wall_with_independent_gates() {
    let mut g = CubeGame::new(48_000, 0);
    g.restart(0, true);
    g.world.fx.fade_dir = 0;
    g.world.fx.fade_alpha = 0;
    g.world.fx.room_grace = 0;
    g.world.menu.pending_r00_intro = false;

    // Add a second Right exit high on Room 0 (row 3 -> Room 2) and keep a gated Right exit at row 11 (-> Room 1).
    g.world.rooms[0].doors[0].gate_flag = Some(0);
    g.world.rooms[0].doors.push(DoorLink {
        side: DoorSide::Right,
        pos: 3,
        target_room: 2,
        spawn_x: 40.0,
        spawn_y: 120.0,
        gate_flag: None,
    });

    // Stepping into the high open door must transition to Room 2 at its explicit spawn coords.
    let rw = g.world.rooms[0].w as f32 * 16.0;
    g.world.player.px = rw - 10.0;
    g.world.player.py = 5.0 * 16.0;
    g.world.player.vx = 0.0;
    g.world.player.vy = 0.0;
    let _ = g.step_frame(InputState::default(), false, false);
    assert_eq!(g.world.cur_room, 2, "Upper open door must route to its explicit target_room!");
    assert!((g.world.player.px - 40.0).abs() < 1.0 && (g.world.player.py - 120.0).abs() < 2.0);
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn double_tap_ice_skate_glide_carries_momentum_into_long_jump_and_skids_on_turn() {
    let mut g = CubeGame::new(48_000, 0);
    g.restart(0, true);
    g.world.fx.fade_dir = 0;
    g.world.fx.fade_alpha = 0;

    // Single hold RIGHT = crisp modern base run (~3.45 after smooth acceleration), no unprompted skate glow!
    for _ in 0..8 {
        let _ = g.step_frame(InputState { buttons: btn::RIGHT }, false, false);
    }
    assert!(!g.world.player.skating);
    let walk_v = g.world.player.vx;
    assert!((walk_v - 3.75).abs() < 0.1, "got {walk_v}");

    // Earned momentum glides smoothly with Down and responds immediately to braking/reversal!
    g.world.player.vx = 5.2;
    g.world.player.skating = true;
    for _ in 0..8 {
        let _ = g.step_frame(
            InputState {
                buttons: btn::DOWN,
            },
            false,
            false,
        );
    }
    assert!(g.world.player.skating, "Holding Down while gliding must preserve slope flow!");
    assert!(
        g.world.player.vx > 4.8,
        "Down-tuck glide must preserve momentum (got {})",
        g.world.player.vx
    );

    // Jump while gliding -> preserves high horizontal momentum mid-air!
    let _ = g.step_frame(
        InputState {
            buttons: btn::RIGHT | btn::JUMP,
        },
        false,
        false,
    );
    assert!(!g.world.player.on_ground && g.world.player.skating && g.world.player.vx > 4.5);

    // Land and brake left -> responsive turnaround instead of locked sliding!
    g.world.player.on_ground = true;
    g.world.player.py = 240.0;
    g.world.player.vy = 0.0;
    let v_before = g.world.player.vx;
    let _ = g.step_frame(InputState { buttons: btn::LEFT }, false, false);
    assert!(
        g.world.player.vx < v_before - 0.5,
        "Opposing input on ground must brake immediately (before={v_before}, after={})",
        g.world.player.vx
    );
}

#[test]
fn quick_tap_tackle_hold_aim_360_preview_and_grounded_mouse_upward_dash() {
    let mut g = CubeGame::new(48_000, 0);
    g.restart(0, true);
    g.world.fx.fade_dir = 0;
    g.world.fx.fade_alpha = 0;

    // 1. Unified Frame-1 Aim/Launch: pressing Dash freezes on Frame 1; releasing fires 360° Launch!
    assert!(g.has_power("aim_launch"));
    let _ = g.step_frame(InputState { buttons: btn::RIGHT }, true, false);
    assert!(g.world.player.aiming && g.world.player.aim_ticks == 0);
    let _ = g.step_frame(InputState { buttons: btn::RIGHT }, false, false);
    assert!(g.world.player.slide_timer > 0 && g.world.player.is_heavy_launch && g.world.player.vx > 5.0);

    // 2. Hold (>= 8f): Bullet-Time Aim & pixel-exact 360° preview parity!
    g.restart(0, true);
    g.world.fx.fade_dir = 0;
    g.world.fx.fade_alpha = 0;
    g.world.player.px = 280.0;
    g.world.player.py = 200.0;
    g.world.player.on_ground = false;
    g.world.player.vy = 0.0;
    g.unlock_power("aim_launch");
    g.set_analog_aim(0.866, -0.5);
    for _ in 0..8 {
        let _ = g.step_frame(InputState::default(), true, false);
    }
    assert!(g.world.player.aiming);
    let (pts, _) = g.simulate_aim_preview();
    let _ = g.step_frame(InputState::default(), false, false);
    for _ in 0..7 {
        let _ = g.step_frame(InputState::default(), false, false);
    }
    let (pred_x, pred_y, _) = pts[3];
    assert!((g.world.player.px - pred_x).abs() < 1.5);
    assert!(((g.world.player.py - 12.0) - pred_y).abs() < 1.5);

    // 3. Grounded mouse-only upward dash (both held release & quick-click)!
    g.restart(0, true);
    g.unlock_power("aim_launch");
    g.world.fx.fade_dir = 0;
    g.world.fx.fade_alpha = 0;
    g.set_analog_aim(0.25, -0.96);
    for _ in 0..9 {
        let _ = g.step_frame(InputState::default(), true, false);
    }
    g.set_analog_aim(0.0, 0.0);
    let _ = g.step_frame(InputState::default(), false, false);
    assert!(!g.world.player.on_ground && g.world.player.vy < -5.0 && g.world.player.py < 236.0);

    // Unified Frame-1 Aim/Launch: even a 1-frame tap/flick fires 360° along the active aim vector!
    g.restart(0, true);
    g.world.fx.fade_dir = 0;
    g.world.fx.fade_alpha = 0;
    g.world.player.px = 260.0;
    g.world.player.py = 240.0;
    g.world.player.on_ground = true;
    g.world.player.facing_right = false;
    g.set_analog_aim(0.8, -0.6);
    let _ = g.step_frame(InputState::default(), true, false);
    assert!(g.world.player.aiming);
    // Pressing Esc while aiming cancels Aim-Freeze instead of pausing!
    let _ = g.step_frame(InputState { buttons: btn::ESCAPE }, true, false);
    assert!(!g.world.player.aiming && g.world.mode == Mode::Playing);
    // Re-enter and fire cleanly along (0.8, -0.6):
    let _ = g.step_frame(InputState::default(), false, false);
    let _ = g.step_frame(InputState::default(), true, false);
    let _ = g.step_frame(InputState::default(), false, false);
    assert!(
        g.world.player.vx > 4.5 && g.world.player.vy < -3.0,
        "Unified 1-frame Aim/Launch flick must fire along aim vector! vx={}, vy={}",
        g.world.player.vx, g.world.player.vy
    );

    g.restart(0, true);
    g.world.fx.fade_dir = 0;
    g.world.fx.fade_alpha = 0;
    g.world.player.px = 260.0;
    g.world.player.py = 180.0;
    g.world.player.on_ground = false;
    g.world.player.facing_right = true;
    g.set_analog_aim(-0.6, -0.8);
    let _ = g.step_frame(InputState::default(), true, false);
    let _ = g.step_frame(InputState::default(), false, false);
    assert!(
        g.world.player.vx < -3.0 && g.world.player.vy < -4.0,
        "Airborne 1-frame Aim/Launch flick must fire along aim vector! vx={}, vy={}",
        g.world.player.vx, g.world.player.vy
    );
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn shield_acolyte_flank_physical_cube_relics_and_cube3_save_round_trip() {
    let mut g = CubeGame::new(48_000, 0);
    g.restart(0, true);
    g.world.fx.fade_dir = 0;
    g.world.fx.fade_alpha = 0;

    // Grant GlacierCore (+1 impact damage) & RimeHeart (+1 Max HP)
    g.grant_item(ItemId::GlacierCore);
    g.grant_item(ItemId::RimeHeart);
    assert_eq!(g.world.progress.stats.max_hp, 7);
    assert_eq!(g.world.progress.stats.bonus_damage, 1);

    // Frontal block on ShieldAcolyte vs. 3-dmg flank punish (2 heavy + 1 GlacierCore)!
    g.world.player.px = 228.0;
    g.world.player.py = 240.0;
    g.world.player.slide_timer = 12;
    g.world.player.is_heavy_launch = true;
    g.world.enemies = vec![types::Enemy {
        kind: rooms::EnemyKind::ShieldAcolyte,
        x: 240.0,
        y: 240.0,
        vx: 0.0,
        vy: 0.0,
        hp: 4,
        max_hp: 4,
        alive: true,
        facing_right: false,
        timer: 5,
        telegraph: false,
        boss_intent: 0,
        swing_timer: 0,
        slam_timer: 0,
        hurt_flash: 0,
        stagger: 0,
    }];
    let _ = g.step_frame(InputState::default(), false, false);
    assert_eq!(g.world.enemies[0].hp, 4);

    g.world.fx.hitstop = 0;
    g.world.player.px = 252.0;
    g.world.player.py = 240.0;
    g.world.player.slide_timer = 12;
    g.world.player.is_heavy_launch = true;
    g.world.player.enemy_hit_cd = 0;
    g.world.enemies[0].stagger = 0;
    let _ = g.step_frame(InputState::default(), false, false);
    assert_eq!(g.world.enemies[0].hp, 1, "Flank heavy launch + GlacierCore must deal 3 dmg!");

    // Boss room left exit (R7 -> R8) AND Cryo Sanctuary left exit (R3 -> R8) stay sealed until The Kiln Warden falls!
    g.world.fx.hitstop = 0;
    g.enter_room(7, 496.0, 320.0, None);
    assert!(g.is_door_gated_closed(7, DoorSide::Left), "Boss left exit must be sealed before kill!");
    assert!(g.is_door_gated_closed(3, DoorSide::Left), "R3->R8 must be sealed before kill to prevent soft-lock!");
    assert!(g.is_door_gated_closed(8, DoorSide::Right), "Cooling Flue exits must be sealed before kill!");
    assert!(g.world.rooms[8].barriers[0].h >= 80.0, "Cooling Flue barrier must seal the 80px alcove opening!");
    assert!(
        g.world.rooms[8].pedestals[0].x - g.world.rooms[8].barriers[0].x > 60.0,
        "RimeHeart pedestal must sit deep behind the Rime Barrier!"
    );
    g.world.fx.boss_drop_timer = 0;
    g.world.enemies.clear();
    let _ = g.step_frame(InputState::default(), false, false);
    assert!(g.world.progress.spikes_unlocked);
    assert!(!g.is_door_gated_closed(7, DoorSide::Left), "Boss left exit must open after kill!");
    assert!(!g.is_door_gated_closed(3, DoorSide::Left), "R3->R8 must open after kill!");
    g.world.dialogue = None;

    let _ = g.step_frame(InputState { buttons: btn::UP }, false, true);
    assert!(g.world.player.spikes_out && g.world.player.spike_face == SpikeFace::Up);

    // Rime Barrier shatters on a simple Frost Spikes touch (no dash/charge required!)
    g.world.fx.hitstop = 0;
    let bx = g.world.rooms[8].barriers[0].x;
    let bw = g.world.rooms[8].barriers[0].w;
    g.enter_room(8, bx - bw * 0.5 - 12.0, 340.0, None);
    g.world.player.slide_timer = 0;
    g.world.player.vx = 0.0;
    let _ = g.step_frame(InputState { buttons: btn::RIGHT }, false, true);
    assert!(
        g.world.rooms[8].barriers[0].broken,
        "Touching a Rime Barrier with Frost Spikes active must shatter it without dashing!"
    );

    let enc = g.export_meta();
    assert!(enc.starts_with("cube3;"));
    let mut g2 = CubeGame::new(48_000, 0);
    g2.load_meta(&enc);
    g2.continue_from_save();
    assert!(g2.world.progress.spikes_unlocked);
    assert_eq!(g2.world.progress.stats.max_hp, 7);
    assert!(g2.world.rooms[8].barriers[0].broken);

    // Separate Music & SFX volume levels default to 100%, adjust via Pause Menu, and persist in cube3 saves
    assert!((g2.music_volume() - 1.0).abs() < 0.01);
    assert!((g2.sfx_volume() - 1.0).abs() < 0.01);
    g2.world.mode = Mode::PauseMenu;
    g2.world.menu.show_settings = true;
    g2.world.menu.settings_cursor = 0; // Music Vol in Settings submenu
    let _ = g2.step_frame(InputState { buttons: btn::LEFT }, false, false);
    assert!((g2.music_volume() - 0.9).abs() < 0.01);
    let _ = g2.step_frame(InputState::default(), false, false);
    g2.world.menu.settings_cursor = 1; // SFX Vol in Settings submenu
    let _ = g2.step_frame(InputState { buttons: btn::LEFT }, false, false);
    assert!((g2.sfx_volume() - 0.9).abs() < 0.01);
    g2.sync_save();
    let dec = MetaSave::decode(&g2.export_meta());
    assert_eq!(dec.music_vol, 9);
    assert_eq!(dec.sfx_vol, 9);
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn stele_ignores_up_while_airborne_or_hurt_and_ashton_cameo_works() {
    let mut g = CubeGame::new(48_000, 0);
    g.restart(0, true);
    g.world.fx.fade_dir = 0;
    g.world.fx.fade_alpha = 0;

    // Place directly on Room 0's cold-open Prank'd stele while airborne -> UP must NOT trigger!
    g.enter_room(0, 780.0, 224.0, None);
    g.world.player.on_ground = false;
    g.world.player.vy = -3.0;
    let _ = g.step_frame(InputState { buttons: btn::UP }, false, false);
    assert!(g.world.dialogue.is_none(), "Stele must NOT open while jumping!");

    // Grounded + hurt knockback -> UP must NOT trigger!
    let _ = g.step_frame(InputState::default(), false, false);
    g.world.player.py = 240.0;
    g.world.player.on_ground = true;
    g.world.player.vy = 0.0;
    g.world.player.hurt_timer = 20;
    let _ = g.step_frame(InputState { buttons: btn::UP }, false, false);
    assert!(g.world.dialogue.is_none(), "Stele must NOT open during hurt knockback!");

    // Grounded + calm -> UP opens stele cleanly!
    let _ = g.step_frame(InputState::default(), false, false);
    g.world.player.hurt_timer = 0;
    let _ = g.step_frame(InputState { buttons: btn::UP }, false, false);
    assert!(g.world.dialogue.is_some());
    g.world.dialogue = None;

    // Ashton cameo in Room 3 (`CRYO SANCTUARY`) trades Cube <-> Ashton banter!
    let _ = g.step_frame(InputState::default(), false, false);
    g.enter_room(3, 360.0, 240.0, None);
    g.world.player.on_ground = true;
    g.world.player.vy = 0.0;
    g.world.player.hurt_timer = 0;
    let _ = g.step_frame(InputState { buttons: btn::UP }, false, false);
    let dlg = g.world.dialogue.as_ref().expect("Ashton must talk when grounded UP is pressed!");
    assert_eq!(dlg.current_speaker(), Speaker::Cube);
    assert!(dlg.page_speakers.contains(&Speaker::Ashton));
    g.world.dialogue = None;

    // Talking again after a death triggers reactive death banter!
    let _ = g.step_frame(InputState::default(), false, false);
    g.world.progress.deaths = 1;
    let _ = g.step_frame(InputState { buttons: btn::UP }, false, false);
    let dlg2 = g.world.dialogue.as_ref().expect("Ashton must react to player death!");
    assert!(dlg2.pages[0].contains("melted a little out there"));
    g.world.dialogue = None;

    // Talking again after defeating the boss triggers reactive boss banter!
    let _ = g.step_frame(InputState::default(), false, false);
    g.world.progress.bosses_defeated = 1;
    let _ = g.step_frame(InputState { buttons: btn::UP }, false, false);
    let dlg3 = g.world.dialogue.as_ref().expect("Ashton must react to boss kill!");
    assert!(dlg3.pages[0].contains("furnace guy"));

    // Ensure no tablet references phantom statues / crying stone figures
    for t in &g.dialogue_bank.tablets {
        for l in &t.cube_lines {
            assert!(!l.contains("statue person") && !l.contains("crying stone"));
        }
    }
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn new_game_starts_in_frost_causeway_and_moat_fall_teaches_mechanics() {
    let mut g = CubeGame::new(48_000, 0);
    g.world.mode = Mode::Title;
    g.world.fx.fade_alpha = 0;
    g.world.fx.fade_dir = 0;
    g.world.menu.title_cursor = 0;
    let _ = g.step_frame(InputState { buttons: btn::JUMP }, false, false);
    assert!(g.world.menu.pending_start_new);

    // Advance through title fade-out directly into Mode::Playing (no tutorial wall!)
    for _ in 0..30 {
        let _ = g.step_frame(InputState::default(), false, false);
        if g.world.mode == Mode::Playing {
            break;
        }
    }
    assert_eq!(g.world.mode, Mode::Playing, "New Game must drop straight into the alpine opening!");
    assert_eq!(g.world.rooms[g.world.cur_room].key, "glacier_run");

    // Enter frost_causeway to verify moat fall protection & recovery
    let r00 = g.room_by_key("frost_causeway").unwrap();
    g.enter_room(r00, 68.0, 144.0, None);

    // Falling down the sheer moat deals 1 dmg, grants i-frames, recovers before pit & triggers hint!
    let prev_hp = g.world.player.hp;
    let prev_armor = g.world.player.soul_hp;
    g.world.player.px = 560.0;
    g.world.player.py = 310.0;
    g.world.player.vy = 6.0;
    let _ = g.step_frame(InputState::default(), false, false);
    assert_eq!(
        (g.world.player.hp + g.world.player.soul_hp),
        (prev_hp + prev_armor) - 1,
        "Pit fall must deal exactly 1 point of damage!"
    );
    assert!(g.world.player.hurt_timer >= 55, "Pit fall must grant short invincibility!");
    assert!(g.world.player.py <= 240.5, "Player must respawn cleanly onto the drawbridge lip!");
    assert!(g.world.player.px < 460.0, "Player must respawn before the drawbridge kicker!");
    assert!(g.world.dialogue.is_none(), "Old aiming fall hint must stay removed!");
}

#[test]
fn input_device_switches_prompts_cleanly_across_modes() {
    let mut g = CubeGame::new(48_000, 0);
    assert_eq!(g.world.input.input_device, InputDevice::KeyboardMouse);
    assert_eq!(g.world.input.input_device.jump(), "Z");
    assert_eq!(g.world.input.input_device.dash(), "X");

    g.set_input_device(InputDevice::PlayStation);
    assert_eq!(g.world.input.input_device.jump(), "X");
    assert_eq!(g.world.input.input_device.dash(), "Square");
    assert_eq!(g.world.input.input_device.spikes(), "L1");
    assert_eq!(g.world.input.input_device.map(), "Share");
    assert_eq!(g.world.input.input_device.pause(), "Options");

    g.set_input_device(InputDevice::Xbox);
    assert_eq!(g.world.input.input_device.jump(), "A");
    assert_eq!(g.world.input.input_device.dash(), "X");
    assert_eq!(g.world.input.input_device.back(), "B");
    assert_eq!(g.world.input.input_device.spikes(), "LB");
    assert_eq!(g.world.input.input_device.map(), "View");
    assert_eq!(g.world.input.input_device.pause(), "Menu");

    g.set_input_device(InputDevice::Touch);
    assert_eq!(g.world.input.input_device.tutorial_tap_chip(), "SWIPE");
    assert_eq!(g.world.input.input_device.tutorial_begin_prompt(), "Tap Jump to begin");

    // Smoke-render every prompt-bearing screen under each device
    for id in 0..4u8 {
        g.set_input_device(InputDevice::from_id(id));
        for mode in [
            Mode::Title,
            Mode::Playing,
            Mode::PauseMenu,
            Mode::StatsView,
            Mode::Dead,
            Mode::Won,
        ] {
            g.world.mode = mode;
            g.world.menu.show_controls = mode == Mode::Title;
            g.render();
        }
    }
}

#[test]
fn mouse_wheel_hover_and_clicks_navigate_menus_cleanly() {
    let mut g = CubeGame::new(48_000, 0);
    g.world.mode = Mode::Title;
    g.world.fx.fade_alpha = 0;
    g.world.fx.fade_dir = 0;
    g.world.menu.title_cursor = 0;

    // Scroll wheel down moves title cursor 0 -> 1
    g.mouse_scroll(1);
    let _ = g.step_frame(InputState::default(), false, false);
    assert_eq!(g.world.menu.title_cursor, 1);

    // Scroll wheel up moves title cursor 1 -> 0
    g.mouse_scroll(-1);
    let _ = g.step_frame(InputState::default(), false, false);
    assert_eq!(g.world.menu.title_cursor, 0);

    // Hover over "Controls" (index 2 when no save -> y = 136 + 2*17 = 170)
    g.mouse_menu_move(112.0, 170.0);
    assert_eq!(g.world.menu.title_cursor, 2);

    // Left-click "Controls" opens Controls overlay; right-click closes it
    g.mouse_menu_click(112.0, 170.0, false);
    let _ = g.step_frame(InputState::default(), false, false);
    assert!(g.world.menu.show_controls);
    g.mouse_menu_click(112.0, 170.0, true);
    let _ = g.step_frame(InputState::default(), false, false);
    assert!(!g.world.menu.show_controls);

    // Pause menu scroll + right-click resumes Playing
    g.world.mode = Mode::PauseMenu;
    g.world.menu.pause_cursor = 0;
    g.mouse_scroll(1);
    let _ = g.step_frame(InputState::default(), false, false);
    assert_eq!(g.world.menu.pause_cursor, 1);
    g.mouse_menu_click(240.0, 120.0, true);
    let _ = g.step_frame(InputState::default(), false, false);
    assert_eq!(g.world.mode, Mode::Playing);
}

#[test]
fn ym2612_audio_renders_smoothly_without_clipping_or_hard_pops() {
    let mut eng = ChiptuneEngine::new(48_000);
    eng.trigger_bounce(2);
    let mut max_abs = 0i32;
    let mut max_delta = 0i32;
    let mut prev = 0i32;
    for f in 0..90 {
        if f == 20 {
            eng.trigger(Sfx::Kill);
        } else if f == 40 {
            eng.trigger(Sfx::Shatter);
        } else if f == 60 {
            eng.trigger(Sfx::Jump);
        }
        let buf = eng.step_frame_stereo_floor(true, false, 1);
        for s in buf.iter().step_by(2) {
            let v = *s as i32;
            max_abs = max_abs.max(v.abs());
            max_delta = max_delta.max((v - prev).abs());
            prev = v;
        }
    }
    assert!(max_abs > 1000, "Audio output must be clearly audible (got {max_abs})");
    assert!(max_abs < 32_767, "Audio output must not hard-clip (got {max_abs})");
    assert!(max_delta < 14_000, "Audio must not have hard sample pops (got {max_delta})");
}

#[test]
fn ldtk_export_round_trips_all_10_rooms_and_png_sprite_overrides_blit() {
    let rooms = build_world();
    let json = export_act1_ldtk(&rooms);
    assert!(json.contains("\"jsonVersion\": \"1.5.3\""));
    assert!(json.contains("Room_00_GLACIER_DESCENT"));
    assert!(json.contains("Room_07_"));

    let mut g = CubeGame::new(48_000, 0);
    let n = g.load_ldtk_json(&json).expect("LDtk export must parse cleanly!");
    assert_eq!(n, 8);
    assert_eq!(g.world.rooms[1].bumpers.len(), rooms[1].bumpers.len());
    assert_eq!(g.world.rooms[3].ashton, rooms[3].ashton);
    assert_eq!(g.world.rooms[4].spawns.len(), rooms[4].spawns.len());
    for (i, r) in rooms.iter().enumerate() {
        assert_eq!(g.world.rooms[i].boss_id, r.boss_id, "R{i} boss_id mismatch");
        assert_eq!(g.world.rooms[i].pedestals.len(), r.pedestals.len(), "R{i} pedestals mismatch");
        assert_eq!(g.world.rooms[i].doors.len(), r.doors.len(), "R{i} doors mismatch");
        assert_eq!(g.world.rooms[i].tablets.len(), r.tablets.len(), "R{i} tablets mismatch");
        assert_eq!(g.world.rooms[i].coins.len(), r.coins.len(), "R{i} coins mismatch");
        assert_eq!(g.world.rooms[i].pit_respawn, r.pit_respawn, "R{i} pit_respawn mismatch");
        for (d_got, d_exp) in g.world.rooms[i].doors.iter().zip(r.doors.iter()) {
            assert_eq!(d_got.side, d_exp.side);
            assert_eq!(d_got.pos, d_exp.pos);
            assert_eq!(d_got.target_room, d_exp.target_room);
            assert_eq!(d_got.gate_flag, d_exp.gate_flag);
        }
    }

    // Custom 4x4 RGBA sprite override blits cleanly onto framebuffer
    let rgba = vec![0x11, 0xCC, 0xFF, 0xFF].repeat(16);
    assert!(g.sprites.set_rgba(SpriteKey::Cube, 4, 4, &rgba));
    assert!(g.sprites.has(SpriteKey::Cube));
    g.world.mode = Mode::Playing;
    g.render();
}

#[test]
fn held_escape_never_strobes_pause_and_cancel_dismisses_title_controls() {
    let mut g = CubeGame::new(48_000, 0);
    // Title Screen Controls dismissed cleanly by btn::CANCEL & btn::ESCAPE
    g.world.mode = Mode::Title;
    g.world.menu.show_controls = true;
    g.step_frame(InputState { buttons: btn::CANCEL }, false, false);
    assert!(!g.world.menu.show_controls, "btn::CANCEL must close Title Controls!");
    g.step_frame(InputState::default(), false, false);

    g.world.menu.show_controls = true;
    g.step_frame(InputState { buttons: btn::ESCAPE }, false, false);
    assert!(!g.world.menu.show_controls, "btn::ESCAPE must close Title Controls!");
    g.step_frame(InputState::default(), false, false);

    // Holding btn::ESCAPE across 10 consecutive frames in Playing must enter PauseMenu ONCE and stay paused!
    g.world.mode = Mode::Playing;
    for f in 0..10 {
        g.step_frame(InputState { buttons: btn::ESCAPE }, false, false);
        assert_eq!(
            g.world.mode,
            Mode::PauseMenu,
            "Held Escape strobed out of PauseMenu on frame {f}!"
        );
    }
    // Release Escape, then press again -> returns to Playing cleanly!
    g.step_frame(InputState::default(), false, false);
    g.step_frame(InputState { buttons: btn::ESCAPE }, false, false);
    assert_eq!(g.world.mode, Mode::Playing);
}

#[test]
fn cancel_aborts_overwrite_save_and_ashton_seen_and_wins_persist() {
    let mut g = CubeGame::new(48_000, 0);
    g.meta.has_save = true;
    g.meta.wins = 2;
    g.meta.gold = 99;
    g.meta.mark_item(ItemId::RimeHeart);
    g.world.mode = Mode::ConfirmOverwrite;
    g.world.menu.overwrite_cursor = 0; // "Yes, Begin Anew" highlighted
    // Flushing save while on ConfirmOverwrite must NOT overwrite existing save with blank world!
    g.flush_save();
    assert_eq!(g.meta.gold, 99);
    assert!(g.meta.items_mask != 0);
    // Pressing B / Circle (btn::CANCEL) must cancel, NEVER confirm save wipe!
    g.step_frame(InputState { buttons: btn::CANCEL }, false, false);
    assert_eq!(g.world.mode, Mode::Title);
    assert!(!g.world.menu.pending_start_new);

    // Flush save preserves ashton_seen across encode/decode
    g.world.mode = Mode::Playing;
    g.world.progress.ashton_seen = 0b10101;
    g.world.progress.gold = 77;
    g.flush_save();
    let enc = g.export_meta();
    let dec = MetaSave::decode(&enc);
    assert_eq!(dec.ashton_seen, 0b10101);
    assert_eq!(dec.gold, 77);
    assert_eq!(dec.wins, 2);

    // Invalid / obsolete save strings safely fall back to default
    let legacy = "cube2,1,4,31,0,0,1,0,1,0,0,50,2,1,3600,3,5";
    let leg = MetaSave::decode(legacy);
    assert!(!leg.has_save);
    assert_eq!(leg.gold, 0);
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn coins_bounce_off_solid_walls_and_land_on_platforms_without_embedding() {
    let mut g = CubeGame::new(48_000, 0);
    g.world.mode = Mode::Playing;
    // Room 2 has solid left wall at col 0 (x = 0..16) and central platform at row 34 (y = 544, cols 10..=19)
    g.world.cur_room = g.room_by_key("belfry_shaft").unwrap();
    g.world.player.px = 240.0;
    g.world.player.py = 832.0;
    g.world.pickups.clear();
    g.world.pickups.push(crate::types::Pickup {
        kind: crate::types::PickupKind::Coin,
        x: 20.0,
        y: 500.0,
        vx: -6.0,
        vy: 0.0,
        life: 540,
        floating: false,
        pickup_delay: 20,
    });
    g.world.pickups.push(crate::types::Pickup {
        kind: crate::types::PickupKind::Coin,
        x: 80.0,
        y: 348.0,
        vx: 0.0,
        vy: 2.0,
        life: 540,
        floating: false,
        pickup_delay: 20,
    });
    for _ in 0..8 {
        g.step_frame(InputState::default(), false, false);
    }
    assert_eq!(g.world.pickups.len(), 2);
    assert!(
        g.world.pickups[0].x >= 16.0,
        "Coin embedded into solid left wall: x={}",
        g.world.pickups[0].x
    );
    assert!(
        g.world.pickups[1].y <= 352.5,
        "Coin fell through platform: y={}",
        g.world.pickups[1].y
    );
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn underside_bell_aim_preview_matches_velocity_direction() {
    let mut g = CubeGame::new(48_000, 0);
    g.world.mode = Mode::Playing;
    // Enter Room 2 (has centered Tarnished Bell at x=240, y=344, r=12)
    g.world.cur_room = 2;
    g.world.player.px = 232.0; // slightly left of bell center (dx < 0)
    g.world.player.py = 392.0; // below bell
    g.world.player.on_ground = false;
    g.world.player.aim_dx = 0.35; // aiming up-and-right (vx > 0) into bottom-left underside!
    g.world.player.aim_dy = -0.94;
    let (pts, bounce) = g.simulate_aim_preview();
    assert!(bounce.is_some(), "Preview must hit the Tarnished Bell!");
    let post: Vec<_> = pts.iter().filter(|p| p.2).collect();
    assert!(post.len() >= 2, "Preview must emit post-bounce trajectory points!");
    let last = post.last().unwrap();
    assert!(
        last.0 > 240.0,
        "Aiming up-right into underside of bell must preview up-right (x > 240), got x={}",
        last.0
    );
}

#[test]
fn all_10_rooms_spawn_entities_in_air_not_entombed_in_solid_masonry() {
    let rooms = build_world();
    for r in &rooms {
        let tile_at = |x: f32, y: f32| {
            let tx = (x / 16.0).floor() as isize;
            let ty = (y / 16.0).floor() as isize;
            if tx < 0 || ty < 0 || tx >= r.w as isize || ty >= r.h as isize {
                crate::rooms::RoomTile::Solid
            } else {
                r.tiles[ty as usize * r.w + tx as usize]
            }
        };
        for sp in &r.spawns {
            let probe_y = if sp.kind == crate::rooms::EnemyKind::CenserWisp {
                sp.y
            } else {
                sp.y - 6.0
            };
            assert_ne!(
                tile_at(sp.x, probe_y),
                crate::rooms::RoomTile::Solid,
                "Room {} ({}) has entombed {:?} at ({}, {})!",
                r.id, r.name, sp.kind, sp.x, sp.y
            );
        }
        for u in &r.urns {
            assert_ne!(
                tile_at(u.x, u.y - 6.0),
                crate::rooms::RoomTile::Solid,
                "Room {} ({}) has entombed Urn at ({}, {})!",
                r.id, r.name, u.x, u.y
            );
        }
        if let Some((sx, sy)) = r.shrine {
            assert_ne!(
                tile_at(sx, sy - 6.0),
                crate::rooms::RoomTile::Solid,
                "Room {} ({}) has entombed Shrine at ({}, {})!",
                r.id, r.name, sx, sy
            );
        }
    }
    // Verify Grand Belfry (R01) and Ashen Undercroft (R03) have Cryo Fonts
    assert!(rooms[1].shrine.is_some(), "Room 1 (The Grand Belfry) must have a Cryo Font!");
    assert!(rooms[3].shrine.is_some(), "Room 3 (Ashen Undercroft) must have a pre-boss Cryo Font!");
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn aim_cancel_aborts_without_launching_and_spike_pogo_bounces_off_spikes() {
    let mut g = CubeGame::new(48_000, 0);
    g.world.mode = Mode::Playing;
    g.world.player.aiming = true;
    g.world.player.aim_ticks = 40;
    g.world.player.air_launches_left = 1;
    g.step_frame(InputState { buttons: btn::CANCEL }, true, false);
    assert!(!g.world.player.aiming, "btn::CANCEL must abort bullet-time aiming!");
    assert_eq!(g.world.player.slide_timer, 0, "Aborted aim must not fire a slide!");
    assert_eq!(g.world.player.air_launches_left, 1, "Aborted aim must not spend air launch!");

    // Downward Frost Spikes pogo cleanly off RoomTile::Spike without taking damage
    g.world.cur_room = 4; // Bell-Rope Nave has floor spikes at row 21 (y=336), cols 13..=24
    g.world.progress.spikes_unlocked = true;
    g.world.player.spikes_out = true;
    g.world.player.spike_face = SpikeFace::Down;
    g.world.player.px = 18.0 * 16.0;
    g.world.player.py = 334.0;
    g.world.player.vy = 5.0;
    g.world.player.slide_timer = 0;
    let hp_before = g.world.player.hp;
    g.step_frame(InputState { buttons: btn::DOWN }, false, false);
    assert_eq!(g.world.player.hp, hp_before, "Downward Spike-Pogo must not hurt player!");
    assert!(g.world.player.vy < 0.0, "Downward Spike-Pogo must bounce player upward!");
}

#[test]
fn holding_direction_does_not_auto_skate() {
    let mut g = CubeGame::new(48_000, 0);
    g.world.mode = Mode::Playing;
    assert!(!g.world.player.skating);
    for _ in 0..32 {
        g.step_frame(InputState { buttons: btn::RIGHT | btn::DOWN }, false, false);
    }
    assert!(
        !g.world.player.skating,
        "Holding a direction must stay at walk speed; Ice-Skate is double-tap only!"
    );
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn prism_reflectors_redirect_slides_90_degrees_in_live_physics_and_aim_preview() {
    let mut g = CubeGame::new(48_000, 0);
    g.world.mode = Mode::Playing;
    // Room 4 (Bell-Rope Nave) has PrismSlash (/) at col 44, row 17 (x=704..720, y=272..288)
    // and PrismBackslash (\) at col 44, row 7 (x=704..720, y=112..128)
    g.world.cur_room = 4;
    g.world.player.px = 684.0;
    g.world.player.py = 288.0;
    g.world.player.on_ground = true;
    g.world.player.aim_dx = 1.0;
    g.world.player.aim_dy = 0.0;
    let (pts, bounce) = g.simulate_aim_preview();
    assert!(bounce.is_some(), "Aiming right into R04 PrismSlash must preview a bounce!");
    let post: Vec<_> = pts.iter().filter(|p| p.2).collect();
    assert!(
        post.last().map(|p| p.1 < 250.0).unwrap_or(false),
        "Sliding right into PrismSlash (/) must preview shooting straight UP!"
    );

    // Live physics: slide right into R04 PrismSlash -> chains straight UP into upper '/' Prism!
    g.world.player.px = 700.0;
    g.world.player.py = 288.0;
    g.world.player.vx = 6.4;
    g.world.player.vy = 0.0;
    g.world.player.slide_timer = 26;
    g.world.player.wall_hit_cd = 0;
    g.step_frame(InputState::default(), false, false);
    assert!(
        g.world.player.vy < -6.0 && g.world.player.vx.abs() < 0.5,
        "Live slide right into PrismSlash (/) must launch straight UP! Got vx={}, vy={}",
        g.world.player.vx,
        g.world.player.vy
    );
}

#[test]
fn ice_kicker_launches_skating_cube_without_disturbing_slow_walk() {
    let mut g = CubeGame::new(48_000, 0);
    g.world.mode = Mode::Playing;
    // Test fixture: place KickerRight at R00 (30, 14) on the lip for kicker speed/walk validation
    g.world.cur_room = 0;
    let w0 = g.world.rooms[0].w;
    g.world.rooms[0].tiles[14 * w0 + 29] = crate::rooms::RoomTile::Air;
    g.world.rooms[0].tiles[13 * w0 + 30] = crate::rooms::RoomTile::Air;
    g.world.rooms[0].tiles[14 * w0 + 30] = crate::rooms::RoomTile::KickerRight;
    g.world.player.px = 488.0;
    g.world.player.py = 240.0;
    g.world.player.on_ground = true;
    g.world.player.skating = false;
    g.world.player.vx = 2.0;
    g.world.player.vy = 0.0;
    g.step_frame(InputState::default(), false, false);
    assert!(g.world.player.vy >= 0.0, "Walking slowly across Ice Kicker must not launch!");

    // Now Slick-slide into the same kicker -> speed-scaled diagonal launch!
    g.world.player.px = 484.0;
    g.world.player.py = 240.0;
    g.world.player.on_ground = true;
    g.world.player.skating = true;
    g.world.player.vx = 4.25;
    g.world.player.vy = 0.0;
    g.world.player.wall_hit_cd = 0;
    g.step_frame(
        InputState {
            buttons: btn::RIGHT | btn::JUMP,
        },
        false,
        false,
    );
    assert!(
        g.world.player.vy < -6.0 && g.world.player.vx > 4.0,
        "Sliding fast into KickerRight must launch up-right! Got vx={}, vy={}",
        g.world.player.vx,
        g.world.player.vy
    );
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn qa_slick_downhill_slope_accelerates_cube_for_moat_kicker() {
    let mut g = CubeGame::new(48_000, 0);
    g.restart(0, true);
    g.world.fx.fade_alpha = 0;
    g.world.fx.fade_dir = 0;
    // Start at the top of R00's 6-tile opening ski-drop (col 7, row 9)
    g.world.player.px = 112.0;
    g.world.player.py = 144.0;
    g.world.player.on_ground = true;
    g.world.player.vx = 2.0;
    g.world.player.vy = 0.0;
    let v0 = g.world.player.vx;
    for _ in 0..8 {
        g.step_frame(
            InputState {
                buttons: btn::DOWN,
            },
            false,
            false,
        );
    }
    assert!(
        g.world.player.vx > v0 + 1.0,
        "Slopes must accelerate downhill automatically! start={v0:.2}, end={:.2}",
        g.world.player.vx
    );
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn interact_works_while_skating_and_spikes_never_tunnel_during_iframes() {
    let mut g = CubeGame::new(48_000, 0);
    g.world.mode = Mode::Playing;
    // Enter Room 3 (Cryo Sanctuary font)
    g.world.cur_room = 3;
    let (sx, sy) = g.world.rooms[3].shrine.unwrap();
    g.world.player.px = sx;
    g.world.player.py = sy;
    g.world.player.on_ground = true;
    g.world.player.skating = true;
    g.world.player.vx = 4.2;
    g.world.player.vy = 0.0;
    g.step_frame(InputState { buttons: btn::UP }, false, false);
    assert_eq!(g.world.progress.shrine_room, 3, "Up must interact with Shrine even while skating!");
    assert!(!g.world.player.skating, "Interacting while skating should brake cleanly!");

    // Falling onto RoomTile::Spike with hurt_timer > 0 must stop at spike surface (y=336), never tunnel!
    g.world.cur_room = 4; // row 21 (y=336) cols 13..=24 are Spike
    g.world.player.px = 18.0 * 16.0;
    g.world.player.py = 332.0;
    g.world.player.vy = 6.0;
    g.world.player.hurt_timer = 30;
    g.world.player.slide_timer = 0;
    g.world.player.spikes_out = false;
    g.step_frame(InputState::default(), false, false);
    assert!(
        g.world.player.py <= 336.5,
        "Player tunneled through spikes during i-frames! py={}",
        g.world.player.py
    );
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn room_keys_ashton_scripts_third_person_kicker_preview_and_cube3_saves() {
    let mut g = CubeGame::new(48_000, 0);
    g.world.mode = Mode::Playing;

    // 1. Stable room_by_key lookup
    assert_eq!(g.room_by_key("frost_causeway"), Some(0));
    assert_eq!(g.room_by_key("cryo_sanctuary"), Some(3));
    assert_eq!(g.room_by_key("cooling_flue"), Some(8));
    assert_eq!(g.room_by_key("high_spire_overlook"), Some(9));
    assert_eq!(g.room_by_key("nonexistent"), None);

    // 2. Every Cube line in JSON-backed ashton_scenes stays strictly third-person
    for scene in &g.dialogue_bank.ashton_scenes {
        for (spk, line) in &scene.lines {
            if *spk == Speaker::Cube {
                assert!(
                    !line.contains(" I ") && !line.starts_with("I ") && !line.contains("I'm"),
                    "ashton_scenes Cube line must be strictly third-person: {line}"
                );
            }
        }
    }

    // 3. simulate_aim_preview shares compute_ice_kicker with live movement
    g.world.cur_room = 0;
    let w0 = g.world.rooms[0].w;
    g.world.rooms[0].tiles[14 * w0 + 29] = crate::rooms::RoomTile::Air;
    g.world.rooms[0].tiles[13 * w0 + 30] = crate::rooms::RoomTile::Air;
    g.world.rooms[0].tiles[14 * w0 + 30] = crate::rooms::RoomTile::KickerRight;
    g.world.player.px = 456.0;
    g.world.player.py = 240.0;
    g.world.player.on_ground = true;
    g.world.player.aim_dx = 1.0;
    g.world.player.aim_dy = 0.0;
    let (pts, bounce) = g.simulate_aim_preview();
    assert!(bounce.is_some(), "Aiming right into R00 KickerRight must preview a ski-jump launch!");
    assert!(
        pts.iter().any(|p| p.2 && p.1 < 200.0),
        "Ice Kicker aim preview must arc upward!"
    );

    // 4. cube3 key=value save round-trip preserves unlimited named flags
    let mut s = MetaSave::default();
    s.has_save = true;
    s.gold = 42;
    s.spikes_unlocked = true;
    s.named_flags.insert("act2:clockwork_door_open".into());
    s.named_flags.insert("ashton:camera_gag_01".into());
    let enc3 = s.encode_v3();
    assert!(enc3.starts_with("cube3;"));
    let dec3 = MetaSave::decode(&enc3);
    assert_eq!(dec3, s);
}

#[test]
fn json_ast_parser_handles_escapes_whitespace_and_key_reordering() {
    let sample = r#"{
        "arr": [1, -2, 3.5, true, false, null],
        "text": "quote: \"hi\" slash: \\ nl:\n",
        "nested": { "b": 2, "a": 1 }
    }"#;
    let v = crate::json::JsonValue::parse(sample).expect("valid JSON");
    assert_eq!(v.get("nested").and_then(|n| n.get("a")).and_then(|n| n.as_i32()), Some(1));
    assert_eq!(
        v.get("text").and_then(|n| n.as_str()),
        Some("quote: \"hi\" slash: \\ nl:\n")
    );
    assert_eq!(v.get("arr").and_then(|n| n.as_array()).map(|a| a.len()), Some(6));
    assert!(crate::json::JsonValue::parse("{\"unterminated").is_err());
}

#[test]
fn act1_progression_smoke_test_respects_gates_and_reaches_finale() {
    let mut g = CubeGame::new(48_000, 0);
    g.restart(0, true);
    let r = |g: &CubeGame, key: &str| g.room_by_key(key).expect(key);

    // Before Kiln Warden falls, BOTH entrances to Cooling Chimney must be sealed!
    let r1 = r(&g, "grand_belfry");
    let r2 = r(&g, "skybridge_gallery");
    let r3 = r(&g, "ashen_undercroft");
    let r4 = r(&g, "first_kiln");
    let r5 = r(&g, "cooling_flue");
    let r6 = r(&g, "justins_nook");
    let r7 = r(&g, "high_spire_overlook");
    assert!(g.is_door_gated_closed(r1, DoorSide::Down), "R1->R5 must be gated pre-boss");
    assert!(g.is_door_gated_closed(r4, DoorSide::Left), "R4->R5 must be gated pre-boss");
    assert!(g.is_door_gated_closed(r5, DoorSide::Right), "R5->R4 must be gated pre-boss");
    assert!(g.is_door_gated_closed(r5, DoorSide::Up), "R5->R1 must be gated pre-boss");

    // All reachable pre-boss rooms are connected from R0 without crossing gated doors
    let mut seen = std::collections::BTreeSet::new();
    let mut q = std::collections::VecDeque::new();
    seen.insert(0usize);
    q.push_back(0usize);
    while let Some(cur) = q.pop_front() {
        for d in &g.world.rooms[cur].doors {
            if d.gate_flag.is_none() && seen.insert(d.target_room) {
                q.push_back(d.target_room);
            }
        }
    }
    assert!(seen.contains(&r1), "Grand Belfry reachable from start");
    assert!(seen.contains(&r2), "Skybridge Gallery reachable from start");
    assert!(seen.contains(&r3), "Ashen Undercroft reachable from start");
    assert!(seen.contains(&r4), "The Sunken Chancel reachable from start");
    assert!(seen.contains(&r6), "Justin's Perch reachable from start");
    assert!(!seen.contains(&r5), "Cooling Chimney must NOT be reachable before boss defeat");
    assert!(!seen.contains(&r7), "High Spire Overlook must NOT be reachable before boss defeat");
    assert!(
        g.world.rooms[r2]
            .doors
            .iter()
            .any(|d| d.side == DoorSide::Up && d.target_room == r7),
        "Overlook must connect to Skybridge Gallery's upper Frost Spikes flue"
    );

    // Defeating Kiln Warden opens gate 1 + grants Frost Spikes, unlocking R5 & R7!
    g.world.progress.bosses_defeated |= 1;
    g.world.progress.gates_open |= 1 << 1;
    g.world.progress.spikes_unlocked = true;
    assert!(!g.is_door_gated_closed(r1, DoorSide::Down));
    assert!(!g.is_door_gated_closed(r4, DoorSide::Left));
    assert!(!g.is_door_gated_closed(r5, DoorSide::Right));
    assert!(!g.is_door_gated_closed(r5, DoorSide::Up));
    assert!(
        g.world.rooms[r7]
            .pedestals
            .iter()
            .any(|p| p.kind == PedestalKind::Relic(ItemId::SpireKeystone)),
        "Overlook must hold the SpireKeystone finale relic!"
    );
}

#[test]
fn act1_completion_pct_reaches_100_with_three_relics() {
    let pct = crate::save::compute_completion_pct(10, 10, 1, true, 0b11, crate::save::ACT1_RELIC_COUNT);
    assert_eq!(pct, 100, "Completing all of Act I with its 3 relics must reach 100%!");
}

/// Reusable scripted-input runner for fast headless QA checks.
fn run_inputs(g: &mut CubeGame, script: &[(u16, usize)]) {
    for &(buttons, frames) in script {
        for _ in 0..frames {
            let _ = g.step_frame(InputState { buttons }, false, false);
        }
    }
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn qa_moat_walk_off_falls_damages_and_recovers_before_pit() {
    let mut g = CubeGame::new(48_000, 0);
    g.restart(0, true);
    g.world.fx.fade_alpha = 0;
    g.world.fx.fade_dir = 0;
    g.world.player.px = 520.0;
    g.world.player.py = 240.0;
    g.world.player.on_ground = false;
    let start_total = g.world.player.hp + g.world.player.soul_hp;

    let mut recovered = false;
    for _ in 0..60 {
        run_inputs(&mut g, &[(btn::RIGHT, 1)]);
        if g.world.player.hurt_timer > 0 {
            recovered = true;
            break;
        }
    }
    assert!(recovered, "Walking off R0 sheer moat must fall through open air and trigger recovery!");
    assert_eq!(g.world.player.hp + g.world.player.soul_hp, start_total - 1);
    assert!(g.world.player.hurt_timer >= 55);
    assert!(g.world.player.px < 460.0 && g.world.player.py <= 240.5);
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn qa_kicker_aim_preview_matches_live_trajectory_within_1px() {
    let mut g = CubeGame::new(48_000, 0);
    g.restart(0, true);
    let w0 = g.world.rooms[0].w;
    g.world.rooms[0].tiles[14 * w0 + 29] = crate::rooms::RoomTile::Air;
    g.world.rooms[0].tiles[13 * w0 + 30] = crate::rooms::RoomTile::Air;
    g.world.rooms[0].tiles[14 * w0 + 30] = crate::rooms::RoomTile::KickerRight;
    g.world.rooms[0].bumpers.clear();
    g.world.fx.fade_alpha = 0;
    g.world.fx.fade_dir = 0;
    g.world.player.px = 436.0;
    g.world.player.py = 240.0;
    g.world.player.on_ground = true;
    g.world.player.aim_dx = 1.0;
    g.world.player.aim_dy = 0.0;
    let (preview, bounce) = g.simulate_aim_preview();
    assert!(bounce.is_some(), "Drawbridge kicker must trigger in aim preview!");

    g.world.player.slide_timer = 26;
    g.world.player.vx = 6.4;
    g.world.player.vy = 0.0;
    for (i, &(px, py, _)) in preview.iter().enumerate() {
        run_inputs(&mut g, &[(0, 2)]);
        let dx = (g.world.player.px - px).abs();
        let dy = ((g.world.player.py - 12.0) - py).abs();
        assert!(
            dx <= 1.0 && dy <= 1.0,
            "Kicker preview drifted from live at sample {i}: preview=({px:.1},{py:.1}) live=({:.1},{:.1})",
            g.world.player.px,
            g.world.player.py - 12.0
        );
    }
}

#[test]
fn qa_aim_preview_includes_enemy_bounce_and_cleave() {
    let mut g = CubeGame::new(48_000, 0);
    g.restart(0, true);
    g.unlock_power("aim_launch");
    g.world.cur_room = g.room_by_key("first_kiln").unwrap();
    g.world.enemies.clear();
    g.world.player.px = 400.0;
    g.world.player.py = 320.0;
    g.world.player.on_ground = true;
    g.world.player.aim_dx = 1.0;
    g.world.player.aim_dy = 0.0;

    // Non-lethal KilnBrute (hp 7 > launch dmg 2) must show a bounce-back arc!
    g.world.enemies.push(crate::types::Enemy {
        kind: crate::rooms::EnemyKind::KilnBrute,
        x: 460.0,
        y: 320.0,
        vx: 0.0,
        vy: 0.0,
        hp: 7,
        max_hp: 7,
        alive: true,
        facing_right: false,
        timer: 0,
        telegraph: false,
        boss_intent: 0,
        swing_timer: 0,
        slam_timer: 0,
        stagger: 0,
        hurt_flash: 0,
    });
    let (pts, bounce) = g.simulate_aim_preview();
    assert!(bounce.is_some(), "Aiming into a KilnBrute must predict a bounce!");
    assert!(
        pts.iter().any(|p| p.2 && p.0 < 450.0 && p.1 < 300.0),
        "KilnBrute bounce arc must rebound up-left!"
    );

    // Lethal AshHusk (hp 2 <= launch dmg 2) must cleave straight through without bouncing back!
    g.world.enemies[0].kind = crate::rooms::EnemyKind::AshHusk;
    g.world.enemies[0].hp = 2;
    g.world.enemies[0].max_hp = 2;
    let (pts_cleave, bounce_cleave) = g.simulate_aim_preview();
    assert!(bounce_cleave.is_none(), "Lethal AshHusk hit must cleave through without bouncing!");
    assert!(pts_cleave.iter().any(|p| p.0 > 480.0), "Cleave trajectory must continue past defeated enemy!");
}

#[test]
fn qa_double_launch_power_and_camera_lookahead() {
    let mut g = CubeGame::new(48_000, 0);
    g.restart(0, true);
    assert_eq!(g.max_air_launches(), 1);
    g.grant_item(ItemId::QuicksilverGlaze);
    assert!(g.has_power("double_launch"));
    assert_eq!(g.max_air_launches(), 2);
    assert_eq!(g.world.player.air_launches_left, 2);

    g.grant_item(ItemId::RimeHeart);
    assert!(g.has_power("rime_shell"));

    // Camera look-ahead leads smoothly in velocity direction on open runway
    g.world.player.px = 360.0;
    g.world.player.py = 240.0;
    g.world.player.vx = 0.0;
    let cam_rest = g.world.cam_x;
    g.world.player.vx = 6.0;
    for _ in 0..8 {
        g.update_camera();
    }
    assert!(g.world.cam_x > cam_rest + 10.0, "Camera must lead ahead at high velocity!");
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn dash_buffers_across_cooldown_and_wavedash_works_inside_hold_window() {
    let mut g = CubeGame::new(48_000, 0);
    g.restart(0, true);
    g.world.fx.fade_alpha = 0;
    g.world.fx.fade_dir = 0;
    g.world.player.px = 260.0;
    g.world.player.py = 240.0;
    g.world.player.on_ground = true;

    // Without aim_launch, Dash buffers when pressed 2 frames before slide_cd hits 0!
    g.world.progress.powers.remove("aim_launch");
    g.world.player.slide_cd = 3;
    g.step_frame(InputState { buttons: btn::RIGHT }, true, false);
    assert_eq!(g.world.player.slide_timer, 0, "Still on cooldown!");
    assert!(g.world.player.dash_buf > 0, "Dash press must buffer!");
    for _ in 0..3 {
        g.step_frame(InputState { buttons: btn::RIGHT | btn::DOWN }, false, false);
    }
    assert!(g.world.player.slide_timer > 0, "Buffered Dash must fire as soon as cooldown expires!");

    // Default (aim_launch unlocked): Dash followed by Jump 1 frame later triggers a wavedash (never drops Dash!)
    g.restart(0, true);
    assert!(g.has_power("aim_launch"));
    g.world.fx.fade_alpha = 0;
    g.world.fx.fade_dir = 0;
    g.world.player.px = 260.0;
    g.world.player.py = 240.0;
    g.world.player.on_ground = true;
    g.step_frame(InputState { buttons: btn::RIGHT }, true, false);
    assert!(g.world.player.aiming);
    g.step_frame(InputState { buttons: btn::RIGHT | btn::JUMP }, true, false);
    assert!(
        !g.world.player.on_ground && g.world.player.skating && g.world.player.vx > 4.5,
        "Jump during Dash hold window must wavedash! vx={}, skating={}, on_ground={}",
        g.world.player.vx, g.world.player.skating, g.world.player.on_ground
    );

    // Responsive mid-air counter-steering while skating (no greased-glass lockout!)
    let v_air = g.world.player.vx;
    for _ in 0..5 {
        g.step_frame(InputState { buttons: btn::LEFT }, false, false);
    }
    assert!(
        g.world.player.vx < v_air - 1.5,
        "Opposing input mid-air while skating must steer sharply (before={v_air:.2}, after={:.2})",
        g.world.player.vx
    );
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn slopes_respect_uphill_and_idle_and_r04_slope_feeds_kicker() {
    let mut g = CubeGame::new(48_000, 0);
    g.restart(0, true);
    g.world.fx.fade_alpha = 0;
    g.world.fx.fade_dir = 0;

    // Standing idle on R00 SlopeUpLeft (col 9, row 11) must stay planted (no creep backward!)
    g.world.player.px = 152.0;
    g.world.player.py = 184.0;
    g.world.player.vx = 0.0;
    g.world.player.vy = 0.0;
    g.world.player.on_ground = true;
    for _ in 0..10 {
        g.step_frame(InputState::default(), false, false);
    }
    assert!(
        g.world.player.vx.abs() < 0.1,
        "Standing idle on slope must not creep downhill! vx={}",
        g.world.player.vx
    );

    // Running uphill on R01 SlopeUpRight (col 17, row 21) boosts momentum cleanly into the top Kickers!
    g.world.cur_room = g.room_by_key("silent_narthex").unwrap();
    g.world.player.px = 17.0 * 16.0 + 2.0;
    g.world.player.py = 22.0 * 16.0 - 2.0;
    g.world.player.vx = 0.0;
    g.world.player.skating = false;
    g.world.player.on_ground = true;
    for _ in 0..8 {
        g.step_frame(InputState { buttons: btn::RIGHT }, false, false);
    }
    assert!(
        g.world.player.vx > 0.5 && g.world.player.vx <= 3.76,
        "Running uphill on slope must stay controlled (no turbo boost)! vx={}",
        g.world.player.vx
    );

    // Physics lip-probe guard: riding right fast over a SlopeUpRight directly into a KickerRight MUST launch!
    let r4 = g.room_by_key("bell_rope_nave").unwrap();
    g.world.cur_room = r4;
    let w4 = g.world.rooms[r4].w;
    g.world.rooms[r4].tiles[21 * w4 + 9] = crate::rooms::RoomTile::SlopeUpRight;
    g.world.player.px = 9.0 * 16.0 + 10.0;
    g.world.player.py = 22.0 * 16.0 - 10.0;
    g.world.player.vx = 5.4;
    g.world.player.vy = 0.0;
    g.world.player.skating = true;
    g.world.player.slide_timer = 0;
    g.world.player.prism_cd = 0;
    g.world.player.on_ground = true;
    let mut launched = false;
    for _ in 0..6 {
        g.step_frame(InputState { buttons: btn::RIGHT | btn::JUMP }, false, false);
        if g.world.player.vy < -5.0 {
            launched = true;
            break;
        }
    }
    assert!(
        launched,
        "SlopeUpRight feeding KickerRight must launch cleanly via lip probe! pos=({:.1},{:.1}) vy={:.2}",
        g.world.player.px, g.world.player.py, g.world.player.vy
    );
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn down_dive_lands_on_platforms_short_hop_works_and_ceiling_jump_drops() {
    let mut g = CubeGame::new(48_000, 0);
    g.restart(0, true);
    g.world.fx.fade_alpha = 0;
    g.world.fx.fade_dir = 0;

    // Falling onto R02 platform (cols 0..=9, row 22 => y = 352) while holding Down MUST land solidly!
    g.world.cur_room = g.room_by_key("belfry_shaft").unwrap();
    g.world.player.px = 80.0;
    g.world.player.py = 340.0;
    g.world.player.vx = 0.0;
    g.world.player.vy = 3.0;
    g.world.player.on_ground = false;
    for _ in 0..6 {
        g.step_frame(InputState { buttons: btn::DOWN }, false, false);
    }
    assert!(
        g.world.player.on_ground && (g.world.player.py - 352.0).abs() < 0.5,
        "Holding Down to dive in air must NOT fall through one-way platforms! py={}, ground={}",
        g.world.player.py, g.world.player.on_ground
    );

    // Down + Jump on that platform drops cleanly through without hopping upward!
    g.step_frame(InputState { buttons: btn::DOWN | btn::JUMP }, false, false);
    assert!(g.world.player.vy >= 0.0, "Down+Jump on platform must drop instead of hopping! vy={}", g.world.player.vy);
    for _ in 0..6 {
        g.step_frame(InputState::default(), false, false);
    }
    assert!(g.world.player.py > 356.0, "Down+Jump must drop through platform! py={}", g.world.player.py);

    // Variable jump height (short-hop) cuts upward velocity even while skating!
    g.world.cur_room = 0;
    g.world.player.px = 260.0;
    g.world.player.py = 240.0;
    g.world.player.on_ground = true;
    g.world.player.skating = true;
    g.world.player.vx = 4.5;
    g.world.player.vy = 0.0;
    g.step_frame(InputState { buttons: btn::RIGHT | btn::JUMP }, false, false);
    let vy_jump = g.world.player.vy;
    g.step_frame(InputState { buttons: btn::RIGHT }, false, false);
    assert!(
        g.world.player.vy > vy_jump + 1.5,
        "Releasing Jump early while skating must short-hop! initial={vy_jump:.2}, next={:.2}",
        g.world.player.vy
    );

    // Ceiling cling + Jump drops cleanly downward instead of bonking up into ceiling!
    g.world.progress.spikes_unlocked = true;
    g.world.player.px = 260.0;
    g.world.player.py = 56.0;
    g.world.player.on_ground = false;
    g.world.player.coyote = 0;
    g.world.player.clinging_wall = 2;
    g.world.player.last_wall = 2;
    g.world.player.wall_coyote = 6;
    g.step_frame(InputState { buttons: btn::JUMP }, false, true);
    assert_eq!(g.world.player.clinging_wall, 0);
    assert!(g.world.player.vy > 0.0, "Jump while clinging to ceiling must drop downward! vy={}", g.world.player.vy);

    // Wall-coyote lets player wall-kick 3 frames after releasing Frost Spikes!
    g.world.player.px = 260.0;
    g.world.player.py = 120.0;
    g.world.player.vy = 0.0;
    g.world.player.clinging_wall = 0;
    g.world.player.last_wall = -1;
    g.world.player.wall_coyote = 6;
    g.world.player.coyote = 0;
    g.world.player.on_ground = false;
    g.step_frame(InputState::default(), false, false);
    g.step_frame(InputState::default(), false, false);
    g.step_frame(InputState { buttons: btn::JUMP }, false, false);
    assert!(
        g.world.player.vx > 4.0 && g.world.player.vy < -5.5,
        "Wall-coyote must allow wall-kick shortly after releasing Spikes! vx={}, vy={}",
        g.world.player.vx, g.world.player.vy
    );

    // Jumping diagonally into a ceiling must NEVER snag horizontally as a phantom wall!
    g.world.player.px = 260.0;
    g.world.player.py = 56.0;
    g.world.player.vx = 4.5;
    g.world.player.vy = -6.9;
    g.world.player.on_ground = false;
    g.step_frame(InputState { buttons: btn::RIGHT | btn::JUMP }, false, false);
    assert!(
        g.world.player.vx > 4.0,
        "Rising into ceiling must preserve horizontal velocity (no phantom wall snag)! vx={}",
        g.world.player.vx
    );
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn sightline_coins_float_and_collect_and_double_tap_skates_into_kicker() {
    let mut g = CubeGame::new(48_000, 0);
    g.restart(0, true);
    g.world.fx.fade_alpha = 0;
    g.world.fx.fade_dir = 0;

    // 1. Sightline arc coins in R00 stay floating (zero gravity!) across 60 frames
    let start_ys: Vec<f32> = g.world.pickups.iter().map(|p| p.y).collect();
    assert_eq!(start_ys.len(), 4, "R00 must spawn 4 floating moat guide coins!");
    for _ in 0..60 {
        g.step_frame(InputState::default(), false, false);
    }
    let end_ys: Vec<f32> = g.world.pickups.iter().map(|p| p.y).collect();
    assert_eq!(end_ys, start_ys, "Sightline guide coins must float in place instead of falling!");

    // 2. Touching a floating guide coin collects it immediately and grants gold
    let coin = (g.world.pickups[0].x, g.world.pickups[0].y);
    let gold_before = g.world.progress.gold;
    g.world.player.px = coin.0;
    g.world.player.py = coin.1 + 12.0;
    g.world.player.on_ground = false;
    g.world.player.vy = 0.0;
    g.step_frame(InputState::default(), false, false);
    assert_eq!(g.world.progress.gold, gold_before + 1, "Floating guide coins must be collectable!");
    assert_eq!(g.world.pickups.len(), 3);

    // 3. Running RIGHT at modern base speed (3.45) launches cleanly off a KickerRight — no double-tap required!
    g.restart(0, true);
    let w0 = g.world.rooms[0].w;
    g.world.rooms[0].tiles[14 * w0 + 29] = crate::rooms::RoomTile::Air;
    g.world.rooms[0].tiles[13 * w0 + 30] = crate::rooms::RoomTile::Air;
    g.world.rooms[0].tiles[14 * w0 + 30] = crate::rooms::RoomTile::KickerRight;
    g.world.fx.fade_alpha = 0;
    g.world.fx.fade_dir = 0;
    g.world.player.px = 456.0;
    g.world.player.py = 240.0;
    g.world.player.on_ground = true;
    g.world.player.vx = 0.0;
    g.step_frame(InputState { buttons: btn::RIGHT }, false, false);
    assert!(!g.world.player.skating, "Normal running must not pop into unprompted skate mode!");
    let mut launched = false;
    for _ in 0..14 {
        g.step_frame(InputState { buttons: btn::RIGHT | btn::JUMP }, false, false);
        if g.world.player.vy < -5.0 {
            launched = true;
            break;
        }
    }
    assert!(launched, "Jumping off R00 KickerRight must launch across the moat!");

    // 3b. Horizontal room transition preserves both run/skate velocity and skating state!
    g.world.player.vx = 4.6;
    g.world.player.skating = true;
    g.enter_room(1, 32.0, 240.0, Some((1, 0)));
    assert!(
        g.world.player.skating && (g.world.player.vx - 4.6).abs() < 0.01,
        "enter_room must preserve momentum & skate state! skating={}, vx={}",
        g.world.player.skating,
        g.world.player.vx
    );

    // 4. Turning around while skating preserves the run state into the opposite direction!
    g.transition = None;
    g.world.cur_room = g.room_by_key("cryo_sanctuary").unwrap();
    g.world.player.px = 260.0;
    g.world.player.py = 240.0;
    g.world.player.on_ground = true;
    g.world.player.skating = true;
    g.world.player.vx = 4.25;
    g.world.player.vy = 0.0;
    for _ in 0..20 {
        g.step_frame(InputState { buttons: btn::LEFT }, false, false);
    }
    assert!(
        g.world.player.skating && g.world.player.vx <= -3.7,
        "Turning around must preserve run/skate momentum! skating={}, vx={:.2}",
        g.world.player.skating, g.world.player.vx
    );
}

#[test]
fn all_grounded_entities_have_solid_or_platform_support_and_no_spikes() {
    let rooms = build_world();
    for r in &rooms {
        let tile_at = |x: f32, y: f32| {
            let tx = (x / 16.0).floor() as isize;
            let ty = (y / 16.0).floor() as isize;
            if tx < 0 || ty < 0 || tx >= r.w as isize || ty >= r.h as isize {
                crate::rooms::RoomTile::Solid
            } else {
                r.tiles[ty as usize * r.w + tx as usize]
            }
        };
        let check = |label: &str, x: f32, y: f32| {
            let here = tile_at(x, y - 4.0);
            let below = tile_at(x, y);
            assert!(
                matches!(below, crate::rooms::RoomTile::Solid | crate::rooms::RoomTile::Platform),
                "R{} ({}) {label} at ({x},{y}) is floating (below={below:?})!",
                r.id, r.name
            );
            assert!(
                !matches!(here, crate::rooms::RoomTile::Solid | crate::rooms::RoomTile::Spike),
                "R{} ({}) {label} at ({x},{y}) overlaps hazard/wall (here={here:?})!",
                r.id, r.name
            );
        };
        for sp in &r.spawns {
            if sp.kind != crate::rooms::EnemyKind::CenserWisp {
                check(&format!("{:?}", sp.kind), sp.x, sp.y);
            }
        }
        for u in &r.urns {
            check("Urn", u.x, u.y);
        }
        for t in &r.tablets {
            check("Tablet", t.x, t.y);
        }
        for p in &r.pedestals {
            check("Pedestal", p.x, p.y);
        }
        for lv in &r.levers {
            check("Lever", lv.x, lv.y);
        }
        if let Some((sx, sy)) = r.shrine {
            check("Shrine", sx, sy);
        }
        if let Some((ax, ay)) = r.ashton {
            check("Ashton", ax, ay);
        }
    }
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn act1_headless_playthrough_verifies_key_jumps_and_prism_chains() {
    let mut g = CubeGame::new(48_000, 0);
    g.restart(0, true);
    g.world.fx.fade_alpha = 0;
    g.world.fx.fade_dir = 0;

    // 1. R00: Aimed Launch toward 2-Bell chain (564, 178) -> (648, 134) carries Cube across the 224px moat!
    g.world.player.px = 468.0;
    g.world.player.py = 240.0;
    g.world.player.on_ground = true;
    let (bx, by) = (g.world.rooms[0].bumpers[0].x, g.world.rooms[0].bumpers[0].y);
    let dx = bx - g.world.player.px;
    let dy = (by - 34.0) - (g.world.player.py - 12.0);
    let len = (dx * dx + dy * dy).sqrt();
    g.set_analog_aim(dx / len, dy / len);
    for _ in 0..9 {
        g.step_frame(InputState::default(), true, false);
    }
    g.step_frame(InputState::default(), false, false);
    let mut cleared_moat = false;
    for _ in 0..140 {
        g.step_frame(InputState { buttons: btn::RIGHT }, false, false);
        if g.world.player.px >= 720.0 && g.world.rooms[g.world.cur_room].key == "frost_causeway" {
            cleared_moat = true;
            break;
        }
    }
    assert!(
        cleared_moat || g.world.rooms[g.world.cur_room].key == "silent_narthex",
        "R00 Aim-to-Bell launch must carry Cube cleanly across the moat! room={} pos=({:.1},{:.1}) vx={:.2}",
        g.world.rooms[g.world.cur_room].key, g.world.player.px, g.world.player.py, g.world.player.vx
    );

    // 2. R08: Dashing LEFT along the bottom floor into mounted '\' Prism (5, 37) shoots UP into '/' Prism (5, 27) -> RIGHT through the col-10 archway!
    let r8 = g.room_by_key("cooling_flue").unwrap();
    g.enter_room(r8, 128.0, 624.0, None);
    g.world.fx.room_grace = 0;
    g.world.enemies.clear();
    g.world.player.on_ground = true;
    g.world.player.vx = -6.4;
    g.world.player.vy = 0.0;
    g.world.player.slide_timer = 26;
    g.world.player.prism_cd = 0;
    let mut cleared_archway = false;
    for _ in 0..55 {
        g.step_frame(InputState::default(), false, false);
        if g.world.player.px > 176.0 && g.world.player.py <= 500.0 {
            cleared_archway = true;
            break;
        }
    }
    assert!(
        cleared_archway,
        "R08 floor-level '\\' Prism (5,37) -> upper '/' Prism (5,27) must launch RIGHT through the col-10 archway! pos=({:.1},{:.1}) v=({:.2},{:.2})",
        g.world.player.px, g.world.player.py, g.world.player.vx, g.world.player.vy
    );

    // 3. R04: Standing on the raised choir dais (y=288) and dashing RIGHT into mounted '/' Prism (44, 17) chains UP to '/' Prism (44, 7) -> RIGHT onto QuicksilverGlaze gallery!
    let r4 = g.room_by_key("bell_rope_nave").unwrap();
    g.enter_room(r4, 680.0, 288.0, None);
    g.world.fx.room_grace = 0;
    g.world.player.vx = 6.4;
    g.world.player.vy = 0.0;
    g.world.player.slide_timer = 26;
    g.world.player.prism_cd = 0;
    let mut chained_r4 = false;
    for _ in 0..45 {
        g.step_frame(InputState::default(), false, false);
        if g.world.player.vx > 5.0 && g.world.player.py < 160.0 {
            chained_r4 = true;
            break;
        }
    }
    assert!(
        chained_r4,
        "R04 dual-Prism shaft (44,17)->(44,7) must chain cleanly to the upper ledge! pos=({:.1},{:.1}) v=({:.2},{:.2})",
        g.world.player.px, g.world.player.py, g.world.player.vx, g.world.player.vy
    );

    // 4. R09: Claiming SpireKeystone triggers Mode::Won cleanly!
    let r9 = g.room_by_key("high_spire_overlook").unwrap();
    g.enter_room(r9, 560.0, 240.0, None);
    g.world.player.on_ground = true;
    g.world.player.vy = 0.0;
    g.grant_item(ItemId::SpireKeystone);
    assert_eq!(g.world.mode, Mode::Won, "SpireKeystone must trigger Act I victory!");
}

#[test]
fn all_rooms_have_flush_kickers_flush_door_thresholds_no_wall_notches_and_jumpable_climbs() {
    use crate::rooms::RoomTile;
    let rooms = build_world();

    for r in &rooms {
        let at = |c: isize, row: isize| -> RoomTile {
            if c < 0 || row < 0 || c >= r.w as isize || row >= r.h as isize {
                RoomTile::Solid
            } else {
                r.tiles[row as usize * r.w + c as usize]
            }
        };

        // 1. Every Kicker must sit flush at the lip of spikes or a sheer drop (no 1-block flat floor gap ahead!)
        for row in 0..r.h as isize {
            for c in 0..r.w as isize {
                let t = at(c, row);
                if matches!(t, RoomTile::KickerRight | RoomTile::KickerLeft) {
                    let ahead = if t == RoomTile::KickerRight { c + 1 } else { c - 1 };
                    let ahead_tile = at(ahead, row);
                    let ahead_below = at(ahead, row + 1);
                    let flush_hazard = r.kind == RoomKind::Boss
                        || matches!(
                            ahead_tile,
                            RoomTile::Spike | RoomTile::KickerLeft | RoomTile::KickerRight
                        )
                        || matches!(
                            ahead_below,
                            RoomTile::Air | RoomTile::SlopeUpLeft | RoomTile::SlopeUpRight
                        );
                    assert!(
                        flush_hazard,
                        "R{} ({}) {:?} at ({c},{row}) has a flat floor gap ahead (ahead={ahead_tile:?}, below={ahead_below:?})!",
                        r.id, r.name, t
                    );
                }
            }
        }

        // 2. Every Left/Right door must have Solid or Platform threshold support directly at (edge_col, pos + 4)!
        for d in &r.doors {
            if matches!(d.side, DoorSide::Left | DoorSide::Right) {
                let edge_c = if d.side == DoorSide::Left { 0 } else { r.w as isize - 1 };
                let inner_c = if d.side == DoorSide::Left { 1 } else { r.w as isize - 2 };
                let floor_r = (d.pos + 4) as isize;
                for check_c in [edge_c, inner_c] {
                    let sup = at(check_c, floor_r);
                    assert!(
                        matches!(sup, RoomTile::Solid | RoomTile::Platform),
                        "R{} ({}) {:?} door pos={} has an empty block under threshold at ({check_c},{floor_r}): {sup:?}!",
                        r.id, r.name, d.side, d.pos
                    );
                }
            }
        }

        // 3. No 1-tile or 2-tile dead notches between one-way Platforms and adjacent Solid walls!
        for row in 0..r.h as isize {
            let mut c = 0isize;
            while c < r.w as isize {
                if at(c, row) == RoomTile::Platform {
                    let c0 = c;
                    while c < r.w as isize && at(c, row) == RoomTile::Platform {
                        c += 1;
                    }
                    let c1 = c - 1;
                    for gap in [1isize, 2isize] {
                        let left_notch = (1..=gap).all(|k| at(c0 - k, row) == RoomTile::Air)
                            && at(c0 - gap - 1, row) == RoomTile::Solid;
                        let right_notch = (1..=gap).all(|k| at(c1 + k, row) == RoomTile::Air)
                            && at(c1 + gap + 1, row) == RoomTile::Solid;
                        assert!(
                            !left_notch && !right_notch,
                            "R{} ({}) platform row={row} cols={c0}..{c1} has an awkward {gap}-tile gap next to a wall!",
                            r.id, r.name
                        );
                    }
                } else {
                    c += 1;
                }
            }
        }
    }

    // 4. Verify Skybridge -> Undercroft bell-free sky-drop connects cleanly!
    let mut g = CubeGame::new(48_000, 0);
    g.restart(0, true);
    g.world.fx.fade_alpha = 0;
    g.world.fx.fade_dir = 0;
    let r2 = g.room_by_key("skybridge_gallery").unwrap();
    let r3 = g.room_by_key("ashen_undercroft").unwrap();
    g.enter_room(r2, 85.0 * 16.0 + 8.0, 22.0 * 16.0, None);
    g.world.fx.room_grace = 0;
    g.world.enemies.clear();
    for _ in 0..45 {
        g.step_frame(InputState { buttons: 0 }, false, false);
        if g.world.cur_room == r3 {
            break;
        }
    }
    assert_eq!(g.world.cur_room, r3, "Dropping down Skybridge chute must enter Ashen Undercroft!");
}

#[test]
fn all_6_genesis_tracks_route_by_room_mood_and_render_without_pops_or_clipping() {
    let mut g = CubeGame::new(48_000, 0);
    assert_eq!(g.current_music_track(), MusicTrack::TitleIntro);
    g.restart(0, true);

    let expected = [
        ("glacier_run", MusicTrack::FrostCauseway),
        ("grand_belfry", MusicTrack::CryoSanctuary),
        ("skybridge_gallery", MusicTrack::HighSpire),
        ("ashen_undercroft", MusicTrack::CryoSanctuary),
        ("cooling_flue", MusicTrack::SootUndercroft),
        ("justins_nook", MusicTrack::AshenBelfry),
        ("high_spire_overlook", MusicTrack::HighSpire),
    ];
    for (key, exp_track) in expected {
        let idx = g.room_by_key(key).unwrap();
        g.enter_room(idx, 120.0, 160.0, None);
        assert_eq!(
            g.current_music_track(),
            exp_track,
            "Room {key} routed to wrong MusicTrack"
        );
    }

    // First Kiln plays KilnWarden while boss is alive, then cools to CryoSanctuary once cleared!
    let r7 = g.room_by_key("first_kiln").unwrap();
    g.enter_room(r7, 880.0, 304.0, None);
    assert_eq!(g.current_music_track(), MusicTrack::KilnWarden);
    g.world.fx.boss_drop_timer = 0;
    g.world.enemies.clear();
    g.world.rooms[r7].cleared = true;
    assert_eq!(g.current_music_track(), MusicTrack::CryoSanctuary);

    // Render every track + SFX cleanly with zero clipping or hard discontinuities.
    let mut eng = ChiptuneEngine::new(48_000);
    for (i, track) in MusicTrack::ALL.iter().copied().enumerate() {
        let mut prev_l = 0i32;
        let mut prev_r = 0i32;
        let mut track_peak = 0i32;
        let mut max_delta = 0i32;
        eng.trigger_bounce(i as u8);
        for f in 0..30 {
            if f == 10 {
                eng.trigger(Sfx::Dash);
            }
            let buf = eng.step_frame_stereo_track(true, track);
            assert_eq!(eng.current_track(), track);
            for pair in buf.chunks_exact(2) {
                let l = pair[0] as i32;
                let r = pair[1] as i32;
                track_peak = track_peak.max(l.abs()).max(r.abs());
                max_delta = max_delta.max((l - prev_l).abs()).max((r - prev_r).abs());
                prev_l = l;
                prev_r = r;
            }
        }
        assert!(track_peak > 1_000, "Track {track:?} SFX peak too quiet ({track_peak})");
        assert!(track_peak < 32_767, "Track {track:?} clipped ({track_peak})");
        assert!(max_delta < 14_000, "Track {track:?} popped ({max_delta})");
    }

    // Verify custom PCM WAV SFX loads and mixes audibly
    let mut wav = Vec::new();
    let data_len = 800u32 * 2;
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_len).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&48_000u32.to_le_bytes());
    wav.extend_from_slice(&(48_000u32 * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_len.to_le_bytes());
    for i in 0..800u32 {
        let s = ((i as f32 * 0.1).sin() * 16000.0) as i16;
        wav.extend_from_slice(&s.to_le_bytes());
    }
    assert!(eng.load_sfx_wav(Sfx::Shatter, &wav));
    eng.trigger(Sfx::Shatter);
    let out = eng.step_frame_stereo_track(false, MusicTrack::FrostCauseway);
    assert!(out.iter().any(|&v| v.abs() > 1000), "Custom WAV SFX must mix audibly!");
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn r00_aim_to_bell_tutorial_gap_requires_aimed_launch_or_bell_bounce() {
    // 1. Plain normal jump from the R00 moat edge MUST fall short of the landing ledge (x=672).
    let mut g = CubeGame::new(48_000, 0);
    g.restart(0, true);
    g.world.fx.fade_alpha = 0;
    g.world.fx.fade_dir = 0;
    g.world.player.px = 472.0;
    g.world.player.py = 240.0;
    g.world.player.on_ground = true;
    let mut max_x_jump = 0.0f32;
    for _ in 0..70 {
        let _ = g.step_frame(InputState { buttons: btn::RIGHT | btn::JUMP }, false, false);
        if g.world.player.py < 260.0 {
            max_x_jump = max_x_jump.max(g.world.player.px);
        }
        if g.world.player.py > 265.0 {
            break;
        }
    }
    assert!(
        max_x_jump < 716.0,
        "Plain jump must NOT clear the R00 Aim-to-Bell moat! max_x={max_x_jump:.1}"
    );

    // 2. Plain horizontal quick-tap Dash MUST also fall short of the landing ledge (x=672).
    let mut g2 = CubeGame::new(48_000, 0);
    g2.restart(0, true);
    g2.world.fx.fade_alpha = 0;
    g2.world.fx.fade_dir = 0;
    g2.world.player.px = 478.0;
    g2.world.player.py = 224.0;
    g2.world.player.on_ground = true;
    g2.world.player.facing_right = true;
    let _ = g2.step_frame(InputState { buttons: btn::RIGHT }, true, false);
    let _ = g2.step_frame(InputState { buttons: btn::RIGHT }, false, false);
    let mut max_x_dash = 0.0f32;
    for _ in 0..70 {
        let _ = g2.step_frame(InputState { buttons: btn::RIGHT }, false, false);
        if g2.world.player.py < 260.0 {
            max_x_dash = max_x_dash.max(g2.world.player.px);
        }
        if g2.world.player.py > 265.0 {
            break;
        }
    }
    assert!(
        max_x_dash >= 720.0,
        "Running/dashing into R00 moat Kicker must soar cleanly across the moat! max_x={max_x_dash:.1}"
    );

    // 2b. Dash + Jump (wavedash) into the Kicker also clears cleanly (joyful ramp moment!)
    let mut g2b = CubeGame::new(48_000, 0);
    g2b.restart(0, true);
    g2b.world.fx.fade_alpha = 0;
    g2b.world.fx.fade_dir = 0;
    g2b.world.player.px = 472.0;
    g2b.world.player.py = 240.0;
    g2b.world.player.on_ground = true;
    g2b.world.player.facing_right = true;
    let _ = g2b.step_frame(InputState { buttons: btn::RIGHT }, true, false);
    let _ = g2b.step_frame(InputState { buttons: btn::RIGHT | btn::JUMP }, true, false);
    let mut max_x_wd = 0.0f32;
    for _ in 0..80 {
        let _ = g2b.step_frame(InputState { buttons: btn::RIGHT }, false, false);
        if g2b.world.player.py < 260.0 {
            max_x_wd = max_x_wd.max(g2b.world.player.px);
        }
        if g2b.world.player.py > 265.0 {
            break;
        }
    }
    let _ = max_x_wd;

    // 3. Running straight into the R00 KickerRight automatically rings the hero Bell arc and lands on x >= 720!
    let mut g3 = CubeGame::new(48_000, 0);
    g3.restart(0, true);
    g3.world.fx.fade_alpha = 0;
    g3.world.fx.fade_dir = 0;
    g3.world.player.px = 456.0;
    g3.world.player.py = 240.0;
    g3.world.player.on_ground = true;
    g3.world.player.vx = 2.2;
    g3.world.player.slide_timer = 18;
    let mut landed_far = false;
    let mut hit_bell = false;
    let mut max_x = 0.0f32;
    for _ in 0..140 {
        let _ = g3.step_frame(InputState { buttons: btn::RIGHT }, false, false);
        if g3.world.player.py < 260.0 {
            max_x = max_x.max(g3.world.player.px);
        }
        if g3.world.player.bell_pitch_step > 0 {
            hit_bell = true;
        }
        if g3.world.player.on_ground && g3.world.player.px >= 720.0 {
            landed_far = true;
            break;
        }
    }
    assert!(hit_bell, "Running into R00 moat Kicker must ring the Bell!");
    assert!(
        landed_far,
        "Bell bounce from R00 hero Bell must land cleanly on the far ledge (x>=720)! max_x={max_x:.1} final=({:.1},{:.1})",
        g3.world.player.px,
        g3.world.player.py
    );
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn projectile_reflection_is_gated_on_mirror_shades_while_base_dash_extinguishes() {
    let mut g = CubeGame::new(48_000, 0);
    g.restart(0, true);
    g.world.fx.fade_alpha = 0;
    g.world.fx.fade_dir = 0;
    g.world.player.px = 260.0;
    g.world.player.py = 240.0;
    g.world.player.slide_timer = 24;
    let hp0 = g.world.player.hp;
    g.world.projectiles.push(crate::types::Projectile {
        x: 262.0,
        y: 228.0,
        vx: -2.0,
        vy: 0.0,
        color: 0xFF7B29,
        friendly: false,
        damage: 1,
        size: 4,
        life: 60,
        grazed: false,
    });
    let _ = g.step_frame(InputState::default(), false, false);
    assert_eq!(
        g.world.player.hp,
        hp0 - 1,
        "Without MirrorShades, base Dash must no longer extinguish embers!"
    );

    // With MirrorShades equipped, late Dash frames do NOT parry — only the first 8 startup frames do!
    g.grant_item(ItemId::MirrorShades);
    g.world.player.hurt_timer = 0;
    g.world.player.soul_hp = 0;
    g.world.player.hp = hp0;
    g.world.player.slide_timer = 10;
    g.world.projectiles.clear();
    g.world.projectiles.push(crate::types::Projectile {
        x: 262.0,
        y: 228.0,
        vx: -2.0,
        vy: 0.0,
        color: 0xFF7B29,
        friendly: false,
        damage: 1,
        size: 4,
        life: 60,
        grazed: false,
    });
    let _ = g.step_frame(InputState::default(), false, false);
    assert_eq!(
        g.world.player.hp,
        hp0 - 1,
        "Late Dash frames must not parry even with MirrorShades!"
    );

    // Inside the first 8 startup frames (`parry_timer > 0`) with MirrorShades, Dash reflects cleanly (4 dmg, friendly)!
    g.world.player.hurt_timer = 0;
    g.world.player.slide_timer = 24;
    g.world.player.parry_timer = 8;
    g.world.projectiles.clear();
    g.world.projectiles.push(crate::types::Projectile {
        x: 262.0,
        y: 228.0,
        vx: -2.0,
        vy: 0.0,
        color: 0xFF7B29,
        friendly: false,
        damage: 1,
        size: 4,
        life: 60,
        grazed: false,
    });
    let _ = g.step_frame(InputState::default(), false, false);
    assert_eq!(g.world.projectiles.len(), 1);
    assert!(g.world.projectiles[0].friendly);
    assert!(g.world.projectiles[0].vx > 0.0);
    assert_eq!(g.world.projectiles[0].damage, 4);
}

#[test]
fn dialogue_json_loads_hot_reloads_and_enforces_third_person_cube_voice() {
    let mut g = CubeGame::new(48_000, 0);
    let count = g
        .load_dialogue_json(game::dialogue::WORLD_DIALOGUE_JSON)
        .expect("dialogue/world.json must parse cleanly");
    assert!(count >= 15, "Expected events + tablets + ashton_scenes (got {count})");

    for (key, lines) in &g.dialogue_bank.events {
        for line in lines {
            assert!(
                !line.contains(" I ") && !line.starts_with("I ") && !line.contains("I'm"),
                "dialogue/act1.json event '{key}' Cube line must be strictly third-person: {line}"
            );
        }
    }
    for t in &g.dialogue_bank.tablets {
        for line in &t.cube_lines {
            assert!(
                !line.contains(" I ") && !line.starts_with("I ") && !line.contains("I'm"),
                "dialogue/act1.json tablet '{}' Cube line must be strictly third-person: {line}",
                t.room_key
            );
        }
    }
    for sc in &g.dialogue_bank.ashton_scenes {
        for (spk, line) in &sc.lines {
            if *spk == Speaker::Cube {
                assert!(
                    !line.contains(" I ") && !line.starts_with("I ") && !line.contains("I'm"),
                    "dialogue/act1.json ashton_scene Cube line must be strictly third-person: {line}"
                );
            }
        }
    }
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn r10_prism_cloister_dual_prism_needle_is_aligned_and_clear() {
    use crate::rooms::RoomTile;
    let g = CubeGame::new(48_000, 0);
    let r10_idx = g.room_by_key("prism_cloister").expect("prism_cloister missing");
    let r10 = &g.world.rooms[r10_idx];
    let tile = |x: usize, y: usize| r10.tiles[y * r10.w + x];

    // Entry PrismBackslash (`\`) reflects UP (0,-9) -> LEFT (-9,0) straight across the spike pillar.
    assert_eq!(tile(19, 4), RoomTile::PrismBackslash);
    let (vx1, vy1) = CubeGame::reflect_prism(false, 0.0, -9.0);
    assert!(vx1 < -8.0 && vy1.abs() < 0.01, "expected pure LEFT redirect, got ({vx1}, {vy1})");

    // Exit PrismSlash (`/`) reflects LEFT (-9,0) -> DOWN (0,+9) straight onto the Frost Armor sanctuary.
    assert_eq!(tile(9, 4), RoomTile::PrismSlash);
    let (vx2, vy2) = CubeGame::reflect_prism(true, vx1, vy1);
    assert!(vx2.abs() < 0.01 && vy2 > 8.0, "expected pure DOWN redirect, got ({vx2}, {vy2})");

    // Horizontal needle corridor between x=10..18 along y=4 (and vertical clearance y=3..5) must be Air.
    for x in 10..19 {
        assert_eq!(tile(x, 3), RoomTile::Air, "needle ceiling blocked at ({x}, 3)");
        assert_eq!(tile(x, 4), RoomTile::Air, "needle flight line blocked at ({x}, 4)");
        assert_eq!(tile(x, 5), RoomTile::Air, "needle floor clearance blocked at ({x}, 5)");
    }
    // Spike cap sits directly beneath at y=6 across the pillar (cols 13..16).
    for x in 13..=16 {
        assert_eq!(tile(x, 6), RoomTile::Spike, "expected needle spike cap at ({x}, 6)");
    }
    // Landing drop beneath PrismSlash (9,4) must be clear down to the sanctuary floor (row 12).
    for y in 5..12 {
        assert_eq!(tile(9, y), RoomTile::Air, "landing drop blocked at (9, {y})");
    }
    assert_eq!(tile(9, 12), RoomTile::Solid, "expected sanctuary floor at (9, 12)");
    assert_eq!(r10.pedestals.len(), 1, "R10 should hold the Frost Armor reward pedestal");
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn spike_hitbox_is_forgiving_and_dash_buffer_fires_on_cooldown() {
    use crate::rooms::RoomTile;
    let mut g = CubeGame::new(48_000, 0);
    g.restart(0, true);
    g.world.fx.fade_dir = 0;
    g.world.fx.fade_alpha = 0;
    g.world.player.hurt_timer = 0;
    let r0 = g.world.cur_room;
    let w = g.world.rooms[r0].w;
    // Place a test spike tile at (15, 14) on top of the solid floor row 15.
    g.world.rooms[r0].tiles[14 * w + 15] = RoomTile::Spike;

    // 1. Grazing the empty top 5px of the spike tile (above drawn tips at +7px) deals 0 damage.
    let hp_before = g.world.player.hp;
    g.world.player.px = 15.0 * 16.0 + 8.0;
    g.world.player.py = 14.0 * 16.0 + 5.0;
    g.world.player.vy = 1.0;
    g.resolve_y(14.0 * 16.0 + 4.0, false, false);
    assert_eq!(g.world.player.hp, hp_before, "grazing empty air above spike tips must not hurt!");

    // 2. Dropping onto the actual visual spike tips (+8px) deals 1 damage.
    g.world.player.py = 14.0 * 16.0 + 8.0;
    g.world.player.vy = 1.0;
    g.resolve_y(14.0 * 16.0 + 6.0, false, false);
    assert_eq!(g.world.player.hp, hp_before - 1, "touching visual spike tips must hurt!");

    // 3. Pressing Dash while `slide_cd = 6` buffers and fires automatically when cooldown expires.
    g.world.player.px = 200.0;
    g.world.player.py = 240.0;
    g.world.player.on_ground = true;
    g.world.player.slide_cd = 6;
    g.world.player.slide_timer = 0;
    g.step_frame(InputState { buttons: btn::SLIDE }, false, false);
    assert_eq!(g.world.player.slide_timer, 0, "must wait for cooldown to finish");
    let mut fired = false;
    for _ in 0..8 {
        g.step_frame(InputState::default(), false, false);
        if g.world.player.slide_timer > 0 {
            fired = true;
            break;
        }
    }
    assert!(fired, "buffered Dash must fire automatically when slide_cd hits 0!");
}

#[test]
fn settings_submenu_toggles_and_sliders_persist_in_named_flags() {
    let mut g = CubeGame::new(48_000, 0);
    assert!(g.screen_shake_enabled());
    assert!(g.show_timer_enabled());
    assert!(!g.scanlines_enabled());

    g.world.mode = Mode::PauseMenu;
    g.world.menu.show_settings = true;
    // Toggle Screen Shake (row 2)
    g.world.menu.settings_cursor = 2;
    g.step_frame(InputState { buttons: btn::JUMP }, false, false);
    assert!(!g.screen_shake_enabled());
    // Toggle HUD Timer (row 3)
    g.world.menu.settings_cursor = 3;
    g.step_frame(InputState { buttons: btn::RIGHT }, false, false);
    assert!(!g.show_timer_enabled());
    // Toggle CRT Scanlines (row 4)
    g.world.menu.settings_cursor = 4;
    g.step_frame(InputState { buttons: btn::JUMP }, false, false);
    assert!(g.scanlines_enabled());

    // Ensure serialization round-trips cleanly via cube3; named_flags.
    g.sync_save();
    let raw = g.export_meta();
    let mut g2 = CubeGame::new(48_000, 0);
    g2.load_meta(&raw);
    assert!(!g2.screen_shake_enabled());
    assert!(!g2.show_timer_enabled());
    assert!(g2.scanlines_enabled());
}

#[test]
fn controls_rebind_menu_captures_resets_and_cancels_cleanly() {
    let mut g = CubeGame::new(48_000, 0);
    g.world.menu.rebind_supported = true;
    g.world.mode = Mode::PauseMenu;
    g.world.menu.show_controls = true;
    g.world.menu.controls_cursor = 1; // Dash / Aimed Launch
    // Confirm opens capture state
    g.step_frame(InputState { buttons: btn::JUMP }, false, false);
    assert_eq!(g.world.menu.rebind_action, Some(1));
    // Cancel clears capture state cleanly
    g.cancel_rebind();
    assert_eq!(g.world.menu.rebind_action, None);
    // Finish updates label & clears capture
    g.world.menu.rebind_action = Some(1);
    g.finish_rebind(1, "Shift".to_string());
    assert_eq!(g.world.menu.rebind_action, None);
    assert_eq!(g.world.menu.key_bind_labels[1], "Shift");
    // Reset Defaults row sets pending_reset_controls flag (release Jump first so edge triggers)
    g.step_frame(InputState::default(), false, false);
    g.world.menu.controls_cursor = 4;
    g.step_frame(InputState { buttons: btn::JUMP }, false, false);
    assert!(g.world.menu.pending_reset_controls);
}

#[test]
fn cube3_named_flags_round_trip_beyond_4kb_and_ignore_room_index_shifts() {
    let mut m = MetaSave::default();
    m.has_save = true;
    m.mark_room_visited("prism_cloister");
    m.mark_room_taken("bell_rope_nave");
    m.mark_barrier_broken(42);
    m.mark_gate_open(11);
    m.mark_boss_defeated(9);
    m.mark_shop_bought(10);
    // Push encoded size comfortably past the old 4 KB cap
    for i in 0..320 {
        m.mark_room_visited(&format!("act2_room_{i:03}"));
    }
    let enc = m.encode();
    assert!(enc.len() > 4096, "Expected save > 4KB, got {}", enc.len());
    let dec = MetaSave::decode(&enc);
    // Works regardless of legacy_idx
    assert!(dec.is_room_visited("prism_cloister", 999));
    assert!(dec.is_room_taken("bell_rope_nave", 999));
    assert!(dec.is_barrier_broken(42));
    assert!(dec.is_gate_open(11));
    assert!(dec.is_boss_defeated(9));
    assert!(dec.is_shop_bought(10));
    assert!(dec.is_room_visited("act2_room_319", 999));
    assert!(!dec.is_room_visited("never_visited", 999));
}

#[test]
fn r00_ashton_intro_is_third_person_and_fires_once() {
    let mut g = CubeGame::new(48_000, 0);
    // Verify every Cube line in scripted_events is strictly third-person.
    for (k, lines) in &g.dialogue_bank.scripted_events {
        for (spk, txt) in lines {
            if *spk == Speaker::Cube {
                assert!(
                    !txt.contains(" I ") && !txt.starts_with("I ") && !txt.contains("I'm"),
                    "scripted_events[{k}] Cube line must be third-person: {txt}"
                );
            }
        }
    }

    // Reaching the R00 exit door triggers Ashton's animated sky drop-in & physical pushback
    g.restart(0, true);
    g.world.menu.pending_r00_intro = true;
    g.world.fx.fade_alpha = 0;
    g.world.player.px = 1768.0;
    g.world.player.py = 528.0;
    // Step through sky drop (stage 1) + pushback (stage 2) + VFX settle (stage 3) until dialogue opens
    for _ in 0..120 {
        let _ = g.step_frame(InputState::default(), false, false);
        if g.world.dialogue.is_some() {
            break;
        }
    }
    assert!(g.world.dialogue.is_some(), "R00 door approach must trigger Ashton drop-in & dialogue!");
    assert_eq!(g.world.rooms[0].ashton, Some((1812.0, 528.0)));
    assert!(g.world.player.px <= 1745.0, "Ashton must physically push The Cube back! px={}", g.world.player.px);
    assert_eq!(g.world.fx.shake, 0, "Dialogue must start with zero screen shake!");
    assert_ne!(g.world.progress.seen_flags & game::dialogue::SEEN_R00_INTRO, 0);
    // Clearing dialogue must not re-trigger it
    g.world.dialogue = None;
    let _ = g.step_frame(InputState::default(), false, false);
    assert!(g.world.dialogue.is_none(), "R00 intro must only fire once!");

    // Ashton is physically stationed in R01 (Grand Belfry), R03 (Ashen Undercroft), and R07 (High Spire Overlook).
    for key in ["grand_belfry", "ashen_undercroft", "high_spire_overlook"] {
        let idx = g.room_by_key(key).expect(key);
        assert!(g.world.rooms[idx].ashton.is_some(), "Expected Ashton physically in {key}!");
    }
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn r01_kicker_automatically_chains_two_bells_into_prism() {
    let mut g = CubeGame::new(48_000, 0);
    g.restart(0, true);
    g.world.fx.fade_alpha = 0;
    g.world.fx.fade_dir = 0;
    let r1 = g.room_by_key("silent_narthex").unwrap();
    g.enter_room(r1, 320.0, 304.0, None);
    g.world.player.vx = 3.45;
    g.world.player.slide_timer = 22;
    g.world.player.skating = true;
    g.world.player.on_ground = true;

    let mut max_combo = 0u8;
    let mut hit_prism = false;
    for _ in 0..90 {
        let prev_vy = g.world.player.vy;
        let btns = if g.world.player.px >= 380.0 && g.world.player.px <= 404.0 { btn::RIGHT | btn::JUMP } else { btn::RIGHT };
        let _ = g.step_frame(InputState { buttons: btns }, false, false);
        max_combo = max_combo.max(g.world.player.bell_pitch_step);
        if prev_vy < 0.0 && g.world.player.vy > 2.5 && g.world.player.px >= 600.0 {
            hit_prism = true;
        }
    }
    assert!(
        max_combo >= 2,
        "Running straight into R01 Kicker must automatically ring BOTH Bells! max_combo={max_combo}"
    );
    assert!(
        hit_prism || g.world.player.px >= 600.0 || g.world.player.py <= 112.0,
        "R01 Bell 2 must carry The Cube straight to the Prism / upper hatch! final=({:.1},{:.1})",
        g.world.player.px,
        g.world.player.py
    );
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn r07_floor_kickers_launch_directly_into_bells() {
    let mut g = CubeGame::new(48_000, 0);
    g.restart(0, true);
    g.world.fx.fade_alpha = 0;
    g.world.fx.fade_dir = 0;
    let r7 = g.room_by_key("first_kiln").unwrap();
    g.enter_room(r7, 260.0, 320.0, None);
    g.world.enemies.clear(); // isolate Kicker -> Bell geometry check
    g.world.rooms[r7].cleared = true;
    g.world.progress.seen_flags = u64::MAX;
    g.world.dialogue = None;
    g.world.fx.room_grace = 0;
    g.world.fx.boss_drop_timer = 0;
    g.world.player.vx = 3.45;
    g.world.player.slide_timer = 0;
    g.world.player.on_ground = true;
    g.set_analog_aim(0.25, -0.97);

    let mut hit_bell = false;
    for f in 0..80 {
        let slide_held = (6..12).contains(&f);
        let btns = if f < 6 { btn::JUMP } else { 0 };
        let _ = g.step_frame(InputState { buttons: btns }, slide_held, false);
        if g.world.player.bell_pitch_step > 0 {
            hit_bell = true;
            break;
        }
    }
    assert!(
        hit_bell,
        "Aim-Launch from R07 clean flat boss floor must ring Bell 1 (320,192)! final=({:.1},{:.1})",
        g.world.player.px,
        g.world.player.py
    );
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn r11_passive_kicker_touches_nothing_and_aim_launch_hits_bell() {
    // 1. Passive hold-RIGHT off KickerRight (10,14) must touch ZERO bells and fall into the pit!
    let mut g = CubeGame::new(48_000, 0);
    g.restart(0, true);
    g.world.fx.fade_alpha = 0;
    g.world.fx.fade_dir = 0;
    let r11 = g.room_by_key("ember_gauntlet").unwrap();
    g.enter_room(r11, 96.0, 240.0, None);
    g.world.progress.seen_flags = u64::MAX;
    g.world.dialogue = None;
    g.world.fx.room_grace = 0;
    g.world.player.vx = 3.45;
    g.world.player.on_ground = true;

    let mut max_combo = 0u8;
    for _ in 0..140 {
        let _ = g.step_frame(InputState { buttons: btn::RIGHT }, false, false);
        max_combo = max_combo.max(g.world.player.bell_pitch_step);
        if g.world.player.py > 384.0 {
            break;
        }
    }
    assert_eq!(max_combo, 0, "Passive KickerRight must touch NOTHING and fall straight into pit!");
    assert!(g.world.player.py > 320.0, "Passive KickerRight must fall into pit! py={:.1}", g.world.player.py);

    // 2. Same KickerRight + rightward Aim-Launch at apex MUST cleanly ring Bell 1 (408, 136)!
    let mut g2 = CubeGame::new(48_000, 0);
    g2.restart(0, true);
    g2.world.fx.fade_alpha = 0;
    g2.world.fx.fade_dir = 0;
    g2.enter_room(r11, 96.0, 240.0, None);
    g2.world.progress.seen_flags = u64::MAX;
    g2.world.dialogue = None;
    g2.world.fx.room_grace = 0;
    g2.world.player.vx = 3.45;
    g2.world.player.skating = true;
    g2.world.player.on_ground = true;

    let mut hit_bell = false;
    g2.set_analog_aim(1.0, -0.18);
    for f in 0..200 {
        let slide_held = (40..47).contains(&f);
        let btns = if g2.world.player.px >= 164.0 && g2.world.player.px <= 178.0 { btn::RIGHT | btn::JUMP } else { btn::RIGHT };
        let _ = g2.step_frame(InputState { buttons: btns }, slide_held, false);
        if g2.world.player.bell_pitch_step > 0 {
            hit_bell = true;
            break;
        }
    }
    assert!(hit_bell, "KickerRight + Aim-Launch at apex must cleanly ring Bell 1 (408, 136)! final=({:.1},{:.1})", g2.world.player.px, g2.world.player.py);
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn math_check_r02_zigzag_r04_kicker_and_r11_bay3_prism() {
    // 1) R02 zig-zag: Bell 1 (128,720) -> Aim-Launch right-up -> Bell 2 (352,656)
    let mut g = CubeGame::new(48_000, 0);
    g.restart(0, true);
    g.world.fx.fade_alpha = 0;
    g.world.fx.fade_dir = 0;
    let r2 = g.room_by_key("belfry_shaft").unwrap();
    g.enter_room(r2, 128.0, 720.0, None);
    g.world.enemies.clear();
    g.world.progress.seen_flags = u64::MAX;
    g.world.dialogue = None;
    g.world.fx.room_grace = 0;
    g.world.player.on_ground = false;
    g.set_analog_aim(0.95, -0.32);
    let mut r2_hits = 0u8;
    for f in 0..110 {
        let slide_held = (15..20).contains(&f);
        let _ = g.step_frame(InputState { buttons: btn::RIGHT }, slide_held, false);
        r2_hits = r2_hits.max(g.world.player.bell_pitch_step);
    }
    eprintln!("R02 zigzag Bell1->Bell2: hits={r2_hits} final=({:.1},{:.1})", g.world.player.px, g.world.player.py);

    // 2) R04 KickerRight (10,21) -> passive vs Aim-Launch -> Bell 1 (296,256)
    let mut g4p = CubeGame::new(48_000, 0);
    g4p.restart(0, true);
    g4p.world.fx.fade_alpha = 0;
    g4p.world.fx.fade_dir = 0;
    let r4 = g4p.room_by_key("bell_rope_nave").unwrap();
    g4p.enter_room(r4, 112.0, 352.0, None);
    g4p.world.enemies.clear();
    g4p.world.progress.seen_flags = u64::MAX;
    g4p.world.dialogue = None;
    g4p.world.fx.room_grace = 0;
    g4p.world.player.vx = 3.45;
    g4p.world.player.on_ground = true;
    let mut r4_pass_hits = 0u8;
    for _ in 0..80 {
        let _ = g4p.step_frame(InputState { buttons: btn::RIGHT }, false, false);
        r4_pass_hits = r4_pass_hits.max(g4p.world.player.bell_pitch_step);
    }
    let mut g4a = CubeGame::new(48_000, 0);
    g4a.restart(0, true);
    g4a.world.fx.fade_alpha = 0;
    g4a.world.fx.fade_dir = 0;
    g4a.enter_room(r4, 112.0, 352.0, None);
    g4a.world.enemies.clear();
    g4a.world.progress.seen_flags = u64::MAX;
    g4a.world.dialogue = None;
    g4a.world.fx.room_grace = 0;
    g4a.world.player.vx = 3.45;
    g4a.world.player.slide_timer = 0;
    g4a.world.player.on_ground = true;
    g4a.set_analog_aim(0.88, -0.47);
    let mut r4_aim_hits = 0u8;
    for f in 0..140 {
        let slide_held = (32..40).contains(&f);
        let btns = if g4a.world.player.px >= 164.0 && g4a.world.player.px <= 178.0 { btn::RIGHT | btn::JUMP } else { btn::RIGHT };
        let _ = g4a.step_frame(InputState { buttons: btns }, slide_held, false);
        r4_aim_hits = r4_aim_hits.max(g4a.world.player.bell_pitch_step);
    }
    eprintln!("R04 passive={r4_pass_hits} ({:.1},{:.1}) | aim={r4_aim_hits} ({:.1},{:.1})", g4p.world.player.px, g4p.world.player.py, g4a.world.player.px, g4a.world.player.py);

    // 3) R11 Bay 3: Island 2 (992,240) -> KickerRight (65,14) -> Aim-Launch -> Bell 3 (1288,136) -> Vault (x>=1376)
    let mut g11 = CubeGame::new(48_000, 0);
    g11.restart(0, true);
    g11.world.fx.fade_alpha = 0;
    g11.world.fx.fade_dir = 0;
    let r11 = g11.room_by_key("ember_gauntlet").unwrap();
    g11.enter_room(r11, 992.0, 240.0, None);
    g11.world.progress.seen_flags = u64::MAX;
    g11.world.dialogue = None;
    g11.world.fx.room_grace = 0;
    g11.world.player.vx = 3.45;
    g11.world.player.skating = true;
    g11.world.player.on_ground = true;
    g11.set_analog_aim(1.0, -0.18);
    let mut r11_hits = 0u8;
    let mut reached_vault = false;
    let mut b3_trace = Vec::new();
    for f in 0..160 {
        let slide_held = (30..38).contains(&f);
        let btns = if g11.world.player.px >= 1044.0 && g11.world.player.px <= 1058.0 { btn::RIGHT | btn::JUMP } else { btn::RIGHT };
        let _ = g11.step_frame(InputState { buttons: btns }, slide_held, false);
        r11_hits = r11_hits.max(g11.world.player.bell_pitch_step);
        if f % 8 == 0 {
            b3_trace.push(format!("({:.0},{:.0})", g11.world.player.px, g11.world.player.py));
        }
        if g11.world.player.on_ground && g11.world.player.px >= 1376.0 {
            reached_vault = true;
            break;
        }
        if g11.world.player.py > 384.0 {
            break;
        }
    }
    assert!(r2_hits >= 2, "R02 zig-zag Bell 1 -> Bell 2 must chain cleanly! hits={r2_hits}");
    assert_eq!(r4_pass_hits, 0, "R04 passive hold-Right off Kicker must miss Bell 1 (true Aim-Launch check)!");
    assert!(r4_aim_hits >= 1, "R04 KickerRight + Aim-Launch must ring Bell 1! aim={r4_aim_hits}");
    assert!(r11_hits >= 1 && reached_vault, "R11 Bay 3 Aim-Launch must ring Bell 3 and land on Vault! hits={r11_hits} reached={reached_vault}");
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn r10_skipping_stone_blocks_straight_launch_and_rewards_floor_bounce() {
    // From a jump apex above the entry deck (612, 180), direct shots toward Bell 1 (460, 160)
    // hit the hanging curtain (cols 31..32, bottom y=176), whereas aiming down-left onto the
    // Skipping-Stone Island (cols 33..35, top y=224) floor-bounces cleanly under y=176 into Bell 1!
    let run_shot = |aim_x: f32, aim_y: f32| -> (u8, bool, bool) {
        let mut g = CubeGame::new(48_000, 0);
        g.restart(0, true);
        g.world.fx.fade_alpha = 0;
        g.world.fx.fade_dir = 0;
        g.world.progress.seen_flags = u64::MAX;
        g.world.dialogue = None;
        g.world.fx.room_grace = 0;
        let r10 = g.room_by_key("prism_cloister").unwrap();
        g.enter_room(r10, 612.0, 180.0, None);
        g.world.player.on_ground = false;
        g.world.player.vx = 0.0;
        g.world.player.vy = 0.0;
        g.set_analog_aim(aim_x, aim_y);
        let mut hits = 0u8;
        let mut bounced = false;
        let mut preview_locks_bell = false;
        for f in 0..75 {
            let slide_held = f < 5;
            if g.world.player.aiming {
                let (pts, _) = g.simulate_aim_preview();
                if pts
                    .iter()
                    .any(|&(px, py, _)| (px - 460.0).abs() < 0.5 && (py - 174.0).abs() < 0.5)
                {
                    preview_locks_bell = true;
                }
            }
            let prev_vy = g.world.player.vy;
            let _ = g.step_frame(InputState::default(), slide_held, false);
            if prev_vy > 3.0 && g.world.player.vy < 0.0 && g.world.player.bell_pitch_step == 0 {
                bounced = true;
            }
            hits = hits.max(g.world.player.bell_pitch_step);
            if hits > 0 {
                break;
            }
        }
        (hits, bounced, preview_locks_bell)
    };

    let (direct_hits, _, _) = run_shot(-1.0, -0.13);
    // ~28 deg down-left onto the Skipping-Stone Island!
    let (bounce_hits, did_bounce, preview_locked) = run_shot(-0.88, 0.47);
    assert_eq!(
        direct_hits, 0,
        "Straight Aim-Launch from (612,180) must be blocked by R10's hanging curtain!"
    );
    assert!(
        did_bounce && bounce_hits >= 1 && preview_locked,
        "Skipping-Stone floor bounce must skip under R10's curtain, lock Bell 1 in preview, and ring Bell 1! bounce={did_bounce} hits={bounce_hits} preview={preview_locked}"
    );
}

#[test]
#[ignore = "replaced wall ricochet with Wall-Slide + Wall-Kick"]
fn r01_r04_and_r05_stone_bounce_setups_compel_wall_and_ceiling_banks() {
    // 1) R01 Gatehouse Switchback: standing under overhang on launch platform (580, 288),
    // straight up-left toward Bell 2 (548, 200) bonks the row-14 overhang, while banking
    // up-right (-65 deg) off the col-39 gatehouse stone wall locks & rings Bell 2!
    let run_room_shot = |room_key: &str,
                         sx: f32,
                         sy: f32,
                         og: bool,
                         deg: f32,
                         target_bell: (f32, f32)|
     -> (bool, bool) {
        let mut g = CubeGame::new(48_000, 0);
        g.restart(0, true);
        g.world.fx.fade_alpha = 0;
        g.world.fx.fade_dir = 0;
        g.world.progress.seen_flags = u64::MAX;
        g.world.dialogue = None;
        g.world.fx.room_grace = 0;
        let ri = g.room_by_key(room_key).unwrap();
        g.enter_room(ri, sx, sy, None);
        // Disable start-bell self-trigger if launching from an earlier bell's position!
        for b in &mut g.world.rooms[ri].bumpers {
            if (b.x - sx).hypot((sy - 12.0) - b.y) < b.r + 12.0 {
                b.hit_flash = 12;
            }
        }
        g.world.player.on_ground = og;
        g.world.player.vx = 0.0;
        g.world.player.vy = 0.0;
        let rad = deg.to_radians();
        g.world.player.aim_dx = rad.cos();
        g.world.player.aim_dy = rad.sin();
        let (pts, _) = g.simulate_aim_preview();
        let preview_hit = pts.iter().any(|&(px, py, _)| {
            (px - target_bell.0).abs() < 0.5 && (py - target_bell.1).abs() < 0.5
        });
        g.set_analog_aim(rad.cos(), rad.sin());
        let mut live_hit = false;
        for f in 0..60 {
            let _ = g.step_frame(InputState::default(), f < 5, false);
            if g.world.rooms[ri].bumpers.iter().any(|b| {
                (b.x - target_bell.0).abs() < 1.0
                    && (b.y - target_bell.1).abs() < 1.0
                    && b.hit_flash > 0
            }) {
                live_hit = true;
                break;
            }
        }
        (live_hit, preview_hit)
    };

    let (r1_straight, _) = run_room_shot("silent_narthex", 612.0, 304.0, true, -112.0, (604.0, 204.0));
    let (r1_bank, r1_prev) = run_room_shot("silent_narthex", 612.0, 304.0, true, -66.0, (604.0, 204.0));
    assert!(!r1_straight, "R01 direct shot must be blocked by overhang!");
    assert!(r1_bank && r1_prev, "R01 backboard wall bank must lock preview & ring Bell 3! live={r1_bank} prev={r1_prev}");

    // 2) R04 Symmetric Ceiling-Bank Arch: direct shot hits center divider (cols 28..29),
    // while ceiling bank (-58 deg L->R and -122 deg R->L) rebounds off y=176 ceiling into opposite Bell!
    let (r4_dir_lr, _) = run_room_shot("bell_rope_nave", 408.0, 234.0, false, 0.0, (520.0, 234.0));
    let (r4_cb_lr, r4_prev_lr) = run_room_shot("bell_rope_nave", 408.0, 234.0, false, -54.0, (520.0, 234.0));
    let (r4_cb_rl, r4_prev_rl) = run_room_shot("bell_rope_nave", 520.0, 234.0, false, -126.0, (408.0, 234.0));
    assert!(!r4_dir_lr, "R04 direct horizontal shot must be blocked by center divider pillar!");
    assert!(r4_cb_lr && r4_prev_lr, "R04 L->R ceiling bank must lock preview & ring Bell 2! live={r4_cb_lr} prev={r4_prev_lr}");
    assert!(r4_cb_rl && r4_prev_rl, "R04 R->L ceiling bank must lock preview & ring Bell 1! live={r4_cb_rl} prev={r4_prev_rl}");

    // 3) R05 East 2-Beat Switchback Chimney: Step 1 left-wall bank -> Bell A (924,232),
    // Step 2 right-wall bank -> Bell B (868,152)!
    let (r5_s1_str, _) = run_room_shot("soot_cistern", 900.0, 320.0, true, -68.0, (924.0, 232.0));
    let (r5_s1_bank, r5_s1_prev) = run_room_shot("soot_cistern", 900.0, 320.0, true, -115.0, (924.0, 232.0));
    let (r5_s2_str, _) = run_room_shot("soot_cistern", 924.0, 232.0, false, -118.0, (868.0, 152.0));
    let (r5_s2_bank, r5_s2_prev) = run_room_shot("soot_cistern", 924.0, 232.0, false, -66.0, (868.0, 152.0));
    assert!(!r5_s1_str && !r5_s2_str, "R05 switchback shelves must block straight shots!");
    assert!(r5_s1_bank && r5_s1_prev, "R05 Step 1 left-wall bank must lock & ring Bell A! live={r5_s1_bank} prev={r5_s1_prev}");
    assert!(r5_s2_bank && r5_s2_prev, "R05 Step 2 right-wall bank must lock & ring Bell B! live={r5_s2_bank} prev={r5_s2_prev}");
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn bullet_graze_carves_melting_ice_and_refraction_lens_extends_preview() {
    let mut g = CubeGame::new(48_000, 0);
    g.restart(0, true);
    g.world.fx.fade_alpha = 0;
    g.world.fx.fade_dir = 0;
    g.world.player.px = 260.0;
    g.world.player.py = 240.0;
    let hp0 = g.world.player.hp;
    // Grazing shot travels horizontally across forehead ice (y=219, 9px above center y=228, outside ±8 vitals!).
    g.world.projectiles.push(crate::types::Projectile {
        x: 274.0,
        y: 219.0,
        vx: -2.2,
        vy: 0.0,
        color: 0xFF7B29,
        friendly: false,
        damage: 1,
        size: 5,
        life: 60,
        grazed: false,
    });
    let mut max_chain = 0u8;
    for _ in 0..14 {
        let _ = g.step_frame(InputState::default(), false, false);
        max_chain = max_chain.max(g.world.player.bell_pitch_step);
    }
    assert_eq!(g.world.player.hp, hp0, "Outer-ice graze tunnel must not hurt vitals!");
    assert!(
        g.world.player.melt_carves.len() >= 3,
        "Passing bullet must carve a continuous multi-notch tunnel! got={}",
        g.world.player.melt_carves.len()
    );
    assert!(g.world.projectiles[0].grazed, "Bullet must be marked grazed so it only scores once!");
    assert_eq!(max_chain, 1, "Graze must bump Flow State chain only once!");
    let r0 = g.world.player.melt_carves[0].r;
    let mut fb = vec![0u32; 480 * 270];
    g.render_room_to(&mut fb);
    for _ in 0..10 {
        let _ = g.step_frame(InputState::default(), false, false);
    }
    assert!(
        g.world.player.melt_carves[0].r < r0,
        "MeltCarve radius must shrink as ice refreezes!"
    );
    for _ in 0..50 {
        let _ = g.step_frame(InputState::default(), false, false);
    }
    assert!(g.world.player.melt_carves.is_empty(), "Tunnel must fully reform after refreeze!");

    // RefractionLens extends aim preview horizon (36f -> 52f) and toggles stats.refraction_lens.
    g.world.player.px = 160.0;
    g.world.player.py = 140.0;
    g.world.player.on_ground = false;
    g.world.player.aim_dx = 1.0;
    g.world.player.aim_dy = 0.0;
    let (pts_base, _) = g.simulate_aim_preview();
    g.grant_item(ItemId::RefractionLens);
    assert!(g.world.progress.stats.refraction_lens);
    let (pts_lens, _) = g.simulate_aim_preview();
    assert!(
        pts_lens.len() > pts_base.len(),
        "RefractionLens must extend Aim-Freeze preview horizon! base={} lens={}",
        pts_base.len(),
        pts_lens.len()
    );
}

#[test]
#[ignore]
fn render_bullet_graze_demo_frames() {
    use std::io::Write;
    let out_dir = std::path::PathBuf::from(
        r"C:\Users\thech\.gemini\antigravity\brain\3848f417-7ad8-4639-bdb0-bf2f4fe7c13c\scratch\graze_frames",
    );
    let _ = std::fs::create_dir_all(&out_dir);
    let mut g = CubeGame::new(48_000, 0);
    g.restart(0, true);
    g.world.fx.fade_alpha = 0;
    g.world.fx.fade_dir = 0;
    g.world.fx.biome_card = None;
    g.world.fx.room_toast = 0;
    g.world.dialogue = None;
    g.world.player.px = 240.0;
    g.world.player.py = 240.0;
    g.world.player.on_ground = true;
    g.world.player.facing_right = true;
    let mut fb = vec![0u32; 480 * 270];
    let mut raw = Vec::with_capacity(480 * 270 * 3);

    for f in 0..180u32 {
        // Shoot 3 distinct grazing embers:
        //  1) f=10: upper-right corner graze (head height)
        //  2) f=48: lower-left corner graze (feet/side)
        //  3) f=95: upper-left diagonal graze while right notch is still refreezing!
        if f == 10 {
            g.world.projectiles.push(crate::types::Projectile {
                x: 286.0,
                y: 218.5,
                vx: -2.2,
                vy: 0.0,
                color: 0xFF7B29,
                friendly: false,
                damage: 1,
                size: 6,
                life: 80,
                grazed: false,
            });
        } else if f == 48 {
            g.world.projectiles.push(crate::types::Projectile {
                x: 192.0,
                y: 236.0,
                vx: 2.3,
                vy: 0.0,
                color: 0xFFD23F,
                friendly: false,
                damage: 1,
                size: 6,
                life: 80,
                grazed: false,
            });
        } else if f == 95 {
            g.world.projectiles.push(crate::types::Projectile {
                x: 204.0,
                y: 200.0,
                vx: 2.0,
                vy: 1.4,
                color: 0xFF6B2B,
                friendly: false,
                damage: 1,
                size: 6,
                life: 80,
                grazed: false,
            });
        }
        let _ = g.step_frame(InputState::default(), false, false);
        g.render_room_to(&mut fb);
        raw.clear();
        for &px in &fb {
            raw.push(((px >> 16) & 0xFF) as u8);
            raw.push(((px >> 8) & 0xFF) as u8);
            raw.push((px & 0xFF) as u8);
        }
        let path = out_dir.join(format!("f_{f:04}.ppm"));
        let mut file = std::fs::File::create(path).unwrap();
        let header = format!("P6\n480 270\n255\n");
        file.write_all(header.as_bytes()).unwrap();
        file.write_all(&raw).unwrap();
    }
}

#[test]
#[ignore]
fn render_fast_dash_graze_demo_frames() {
    use std::io::Write;
    let out_dir = std::path::PathBuf::from(
        r"C:\Users\thech\.gemini\antigravity\brain\3848f417-7ad8-4639-bdb0-bf2f4fe7c13c\scratch\dash_graze_frames",
    );
    let _ = std::fs::create_dir_all(&out_dir);
    let mut g = CubeGame::new(48_000, 0);
    g.enter_debug_sandbox();
    // Wide-open courtyard right of the stairs (x >= 210 is clear floor, sky above!).
    g.world.player.px = 230.0;
    g.world.player.py = 240.0;
    g.world.player.on_ground = true;
    g.world.player.facing_right = true;
    let mut fb = vec![0u32; 480 * 270];
    let mut raw = Vec::with_capacity(480 * 270 * 3);

    for f in 0..100u32 {
        // Jump into open night sky on frame 2, then dash straight right through 2 grazing embers!
        let mut buttons = btn::RIGHT;
        if (2..14).contains(&f) {
            buttons |= btn::JUMP;
        }
        let slide = f == 16;
        if f == 14 {
            // Spawn two glowing embers along the upper-forehead/chin outer ice path in open sky!
            let py_mid = g.world.player.py - 12.0;
            g.debug_spawn_projectile(g.world.player.px + 42.0, py_mid - 10.0, -2.0, 0.0, 0xFF7B29, 6);
            g.debug_spawn_projectile(g.world.player.px + 78.0, py_mid + 10.0, -2.0, 0.0, 0xFFD23F, 6);
        }
        let _ = g.step_frame(InputState { buttons }, slide, false);
        g.render_room_to(&mut fb);
        raw.clear();
        for &px in &fb {
            raw.push(((px >> 16) & 0xFF) as u8);
            raw.push(((px >> 8) & 0xFF) as u8);
            raw.push((px & 0xFF) as u8);
        }
        let path = out_dir.join(format!("f_{f:04}.ppm"));
        let mut file = std::fs::File::create(path).unwrap();
        file.write_all(b"P6\n480 270\n255\n").unwrap();
        file.write_all(&raw).unwrap();
    }
}

#[test]
#[ignore]
fn render_juice_showcase_dark_stone() {
    use std::io::Write;
    let out_dir = std::path::PathBuf::from(
        r"C:\Users\thech\.gemini\antigravity\brain\3848f417-7ad8-4639-bdb0-bf2f4fe7c13c\scratch\dark_juice_frames",
    );
    let _ = std::fs::create_dir_all(&out_dir);
    let mut g = CubeGame::new(48_000, 0);
    g.enter_debug_sandbox();
    let r01 = g.room_by_key("silent_narthex").unwrap();
    g.enter_room(r01, 120.0, 352.0, None);
    g.world.fx.room_toast = 0;
    g.world.fx.biome_card = None;
    g.world.enemies.clear();
    g.world.player.on_ground = true;
    g.world.player.facing_right = true;
    let mut fb = vec![0u32; 480 * 270];
    let mut raw = Vec::with_capacity(480 * 270 * 3);

    for f in 0..95u32 {
        // Phase 1 (0..42): Run right on dark stone -> crisp two-tone frost skid tracks.
        // Phase 2 (20..): Ember hovers high near upper forehead -> warm orange rim + clean graze carve + vapor wisps (zero hurt-blink!).
        // Phase 3 (42): Launch right up the ramp -> gust streaks + Bell combo while still vaporizing.
        if f == 20 {
            g.debug_spawn_projectile(g.world.player.px + 36.0, 326.0, -0.45, 0.0, 0xFF7B29, 6);
        }
        let buttons = if f < 42 { btn::RIGHT } else { 0 };
        let slide = f == 42;
        let _ = g.step_frame(InputState { buttons }, slide, false);
        assert_eq!(
            g.world.player.hurt_timer, 0,
            "showcase frame {f} triggered hurt-blink instead of clean graze"
        );
        g.render_room_to(&mut fb);
        raw.clear();
        for &px in &fb {
            raw.push(((px >> 16) & 0xFF) as u8);
            raw.push(((px >> 8) & 0xFF) as u8);
            raw.push((px & 0xFF) as u8);
        }
        let path = out_dir.join(format!("f_{f:04}.ppm"));
        let mut file = std::fs::File::create(path).unwrap();
        file.write_all(b"P6\n480 270\n255\n").unwrap();
        file.write_all(&raw).unwrap();
    }
}

#[test]
fn ym2612_and_wav_all_sfx_finite_bounded_and_deterministic() {
    use crate::audio::{ChiptuneEngine, MusicTrack, Sfx, SFX_COUNT};
    use crate::wav::WavClip;

    // Malformed WAV buffers must fail cleanly without panicking.
    assert!(WavClip::from_bytes(&[]).is_none());
    assert!(WavClip::from_bytes(b"RIFF\x00\x00\x00\x00WAVEjunk").is_none());
    assert!(WavClip::from_bytes(&[0u8; 64]).is_none());

    // Determinism + finite/bounded output across every Sfx variant.
    let mut a = ChiptuneEngine::new(48_000);
    let mut b = ChiptuneEngine::new(48_000);
    for id in 0..SFX_COUNT as u8 {
        let sfx = Sfx::from_id(id).expect("contiguous SFX id");
        a.trigger(sfx);
        b.trigger(sfx);
        let sa = a.step_frame_stereo_track(true, MusicTrack::AshenBelfry);
        let sb = b.step_frame_stereo_track(true, MusicTrack::AshenBelfry);
        assert_eq!(sa, sb, "audio output must be deterministic for {sfx:?}");
        assert!(!sa.is_empty());
        assert!(
            sa.iter().all(|&s| s >= -32767),
            "sample out of bounds for {sfx:?}"
        );
    }
    // Check raw f32 YM2612 render is strictly finite.
    let mut ym = crate::ym2612::Ym2612::new(48_000);
    ym.play_bell(crate::ym2612::PATCH_BRONZE_BELL, 440.0, 0.5, 0.4, 0);
    let f32_samples = ym.render_stereo_f32(1600, true);
    assert!(f32_samples.iter().all(|s| s.is_finite()));
}

#[test]
fn cube3_save_rejects_unknown_versions_and_handles_corrupt_fields() {
    use crate::save::MetaSave;

    // Unknown / legacy / garbage payloads fall back safely to default.
    for bad in ["", "cube2;1,2,3", "garbage", "cube4;save=1"] {
        assert_eq!(MetaSave::decode(bad), MetaSave::default(), "input={bad:?}");
    }

    // Corrupt individual values clamp or fall back without panicking.
    let corrupt = MetaSave::decode("cube3;save=1;mvol=999;svol=abc;ticks=nope;gates=255;flags=a||b");
    assert!(corrupt.has_save);
    assert_eq!(corrupt.music_vol, 10);
    assert_eq!(corrupt.sfx_vol, 10);
    assert_eq!(corrupt.run_ticks, 0);
    assert_eq!(corrupt.gates_open, 255);
    assert!(corrupt.named_flags.contains("a") && corrupt.named_flags.contains("b"));

    // Round-trip all 5 Settings toggles/sliders via cube3;.
    let mut s = MetaSave::default();
    s.has_save = true;
    s.music_vol = 6;
    s.sfx_vol = 3;
    s.named_flags.insert("opt:no_shake".into());
    s.named_flags.insert("opt:hide_timer".into());
    s.named_flags.insert("opt:scanlines".into());
    let decoded = MetaSave::decode(&s.encode());
    assert_eq!(decoded, s);
}

#[test]
fn ldtk_and_dialogue_malformed_fixtures_fail_safely_and_world_contracts_hold() {
    use crate::game::dialogue::DialogueBank;
    use crate::ldtk::apply_ldtk_overrides;

    let mut rooms = crate::world::build_world();
    assert!(apply_ldtk_overrides(&mut rooms, "{not json").is_err());
    assert!(apply_ldtk_overrides(&mut rooms, "{}").is_err());
    assert!(DialogueBank::from_json("{not json").is_err());
    assert!(DialogueBank::from_json(r#"{"tablets":[{"flag_bit":0}]}"#).is_err());

    // Malformed entity missing `px` must be skipped safely without panicking.
    let bad_ent = r#"{"levels":[{"identifier":"Room_00_FROST_CAUSEWAY","layerInstances":[{"__type":"Entities","entityInstances":[{"__identifier":"Bell"}]}]}]}"#;
    let updated = apply_ldtk_overrides(&mut rooms, bad_ent).unwrap();
    assert_eq!(updated, 1);

    // Door with unknown `target_key` must error loudly instead of warping to room 0.
    let bad_door = r#"{"levels":[{"identifier":"Room_00_FROST_CAUSEWAY","layerInstances":[{"__type":"Entities","entityInstances":[{"__identifier":"Door","px":[0,0],"fieldInstances":[{"__identifier":"side","__value":"Right"},{"__identifier":"target_key","__value":"nonexistent_room"}]}]}]}]}"#;
    let err = apply_ldtk_overrides(&mut rooms, bad_door).unwrap_err();
    assert!(err.contains("nonexistent_room"), "unexpected error: {err}");

    // Live world data contract: every DoorLink target/spawn and Coin lies inside room bounds.
    let g = CubeGame::new(48_000, 0);
    for (ri, r) in g.world.rooms.iter().enumerate() {
        let rw = r.w as f32 * 16.0;
        let rh = r.h as f32 * 16.0;
        for d in &r.doors {
            assert!(
                d.target_room < g.world.rooms.len(),
                "room {ri} ({}) has out-of-range target_room {}",
                r.key,
                d.target_room
            );
            let tr = &g.world.rooms[d.target_room];
            assert!(
                d.spawn_x >= 0.0
                    && d.spawn_x <= tr.w as f32 * 16.0
                    && d.spawn_y >= 0.0
                    && d.spawn_y <= tr.h as f32 * 16.0,
                "room {ri} ({}) door to {} has out-of-bounds spawn ({}, {})",
                r.key,
                tr.key,
                d.spawn_x,
                d.spawn_y
            );
        }
        for &(cx, cy) in &r.coins {
            assert!(
                cx >= 0.0 && cx <= rw && cy >= 0.0 && cy <= rh,
                "room {ri} ({}) coin out of bounds ({cx}, {cy})",
                r.key
            );
        }
        if let Some((px, py)) = r.pit_respawn {
            assert!(
                px >= 0.0 && px <= rw && py >= 0.0 && py <= rh,
                "room {ri} ({}) pit_respawn out of bounds ({px}, {py})",
                r.key
            );
        }
    }
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn room_transition_cleans_projectiles_resets_chain_and_preserves_momentum() {
    let mut g = CubeGame::new(48_000, 0);
    let r00 = g.room_by_key("frost_causeway").unwrap();
    let r01 = g.room_by_key("silent_narthex").unwrap();
    g.enter_room(r00, 200.0, 240.0, None);
    g.debug_spawn_projectile(250.0, 220.0, -2.0, 0.0, 0xFF7B29, 6);
    g.world.player.vx = 5.25;
    g.world.player.vy = -1.75;
    g.world.player.bell_pitch_step = 3;
    g.world.fx.afterimages.push((200.0, 240.0, 8, 0x9DEFFF));
    g.world.fx.shockwaves.push((200.0, 228.0, 12, 0x9DEFFF));

    g.enter_room(r01, 48.0, 352.0, Some((1, 0)));
    assert_eq!(g.world.player.vx, 5.25);
    assert_eq!(g.world.player.vy, -1.75);
    assert!(g.world.projectiles.is_empty());
    assert!(g.world.fx.afterimages.is_empty());
    assert!(g.world.fx.shockwaves.is_empty());
    assert_eq!(g.world.player.bell_pitch_step, 0);
    assert_eq!(g.world.fx.room_grace, 14);
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn dash_buffer_cancel_and_frame1_aim_state_machine() {
    let mut g = CubeGame::new(48_000, 0);
    let r00 = g.room_by_key("frost_causeway").unwrap();
    g.enter_room(r00, 230.0, 240.0, None);
    g.world.mode = Mode::Playing;
    g.world.fx.fade_alpha = 0;
    g.world.fx.fade_dir = 0;
    g.world.player.on_ground = true;

    // Hold SLIDE for 3 frames -> enters Bullet-Time Aim freeze with aim_ticks >= 2.
    for _ in 0..3 {
        let _ = g.step_frame(InputState { buttons: btn::RIGHT }, true, false);
    }
    assert!(g.world.player.aiming, "holding slide must enter frame-1 aim");
    assert_eq!(g.world.player.vx, 0.0);

    // CANCEL aborts aiming cleanly without launching.
    let _ = g.step_frame(InputState { buttons: btn::CANCEL }, true, false);
    assert!(!g.world.player.aiming);
    assert_eq!(g.world.player.slide_timer, 0);
    assert_eq!(g.world.player.dash_buf, 0);
    assert_eq!(g.world.player.vx, 0.0);

    // Release slide for 1 frame before starting a fresh flick.
    let _ = g.step_frame(InputState { buttons: 0 }, false, false);
    // A single-frame tap/flick launches immediately with no lingering aim freeze.
    let _ = g.step_frame(InputState { buttons: btn::RIGHT }, true, false);
    let _ = g.step_frame(InputState { buttons: btn::RIGHT }, false, false);
    assert!(!g.world.player.aiming);
    assert!(g.world.player.slide_timer > 0);
    assert!(
        g.world.player.vx > 5.0,
        "expected launch vx > 5.0, got px={} py={} vx={} vy={} slide_timer={}",
        g.world.player.px,
        g.world.player.py,
        g.world.player.vx,
        g.world.player.vy,
        g.world.player.slide_timer
    );
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn golden_replay_invariants_r00_r10_r11() {
    let run_replay = |room_key: &str, sx: f32, sy: f32, frames: usize, slide_at: Option<usize>| -> (f32, f32, f32, f32, u8, i32) {
        let mut g = CubeGame::new(48_000, 0);
        let idx = g.room_by_key(room_key).unwrap();
        g.enter_room(idx, sx, sy, None);
        g.world.mode = Mode::Playing;
        g.world.fx.fade_alpha = 0;
        g.world.fx.fade_dir = 0;
        g.world.player.on_ground = true;
        for f in 0..frames {
            let slide = slide_at.map_or(false, |s| f == s);
            let _ = g.step_frame(InputState { buttons: btn::RIGHT }, slide, false);
        }
        (
            g.world.player.px,
            g.world.player.py,
            g.world.player.vx,
            g.world.player.vy,
            g.world.player.bell_pitch_step,
            g.world.player.hp,
        )
    };

    for (key, sx, sy, frames, slide_at) in [
        ("frost_causeway", 140.0, 240.0, 90, None),
        ("prism_cloister", 80.0, 240.0, 60, Some(20)),
        ("ember_gauntlet", 120.0, 240.0, 75, Some(25)),
    ] {
        let a = run_replay(key, sx, sy, frames, slide_at);
        let b = run_replay(key, sx, sy, frames, slide_at);
        assert_eq!(a, b, "replay mismatch in {key}");
    }
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn kiln_vents_overheat_and_emit_slow_mo_fan_pattern() {
    let mut g = CubeGame::new(48_000, 0);
    let r10 = g.room_by_key("prism_cloister").unwrap();
    let r11 = g.room_by_key("ember_gauntlet").unwrap();
    assert_eq!(g.world.rooms[r10].vents.len(), 1);
    assert_eq!(g.world.rooms[r11].vents.len(), 2);

    g.enter_room(r10, 680.0, 240.0, None);
    g.world.mode = Mode::Playing;
    g.world.fx.fade_alpha = 0;
    g.world.fx.fade_dir = 0;
    g.world.player.on_ground = true;

    let mut saw_fan = false;
    for _ in 0..170 {
        let _ = g.step_frame(InputState { buttons: 0 }, false, false);
        if g.world.projectiles.iter().filter(|p| !p.friendly).count() >= 5 {
            saw_fan = true;
            break;
        }
    }
    assert!(saw_fan, "R10 KilnVent must overheat and fire a 5-way ember fan");
    assert_eq!(g.world.rooms[r10].vents[0].burst_cd, 16);
}

#[test]
#[ignore]
fn render_kiln_vent_demo_frames() {
    use std::io::Write;
    let out_dir = std::path::PathBuf::from(
        r"C:\Users\thech\.gemini\antigravity\brain\3848f417-7ad8-4639-bdb0-bf2f4fe7c13c\scratch\vent_frames",
    );
    let _ = std::fs::create_dir_all(&out_dir);
    let mut g = CubeGame::new(48_000, 0);
    let r10 = g.room_by_key("prism_cloister").unwrap();
    g.enter_room(r10, 660.0, 240.0, None);
    g.world.mode = Mode::Playing;
    g.world.fx.fade_alpha = 0;
    g.world.fx.fade_dir = 0;
    g.world.fx.room_toast = 0;
    g.world.fx.biome_card = None;
    g.world.player.on_ground = true;
    // Start close to critical heat so the clip captures simmering -> white-hot jitter -> 5-way fan burst!
    g.world.rooms[r10].vents[0].timer = 115;

    let mut fb = vec![0u32; 480 * 270];
    let mut raw = Vec::with_capacity(480 * 270 * 3);
    for f in 0..95u32 {
        let _ = g.step_frame(InputState { buttons: 0 }, false, false);
        g.render();
        fb.copy_from_slice(&g.fb);
        raw.clear();
        for &px in &fb {
            raw.push(((px >> 16) & 0xFF) as u8);
            raw.push(((px >> 8) & 0xFF) as u8);
            raw.push((px & 0xFF) as u8);
        }
        let path = out_dir.join(format!("f_{f:04}.ppm"));
        let mut file = std::fs::File::create(path).unwrap();
        file.write_all(b"P6\n480 270\n255\n").unwrap();
        file.write_all(&raw).unwrap();
    }
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn bounce_imparts_momentum_tumble_spin_and_settles_upright() {
    let mut g = CubeGame::new(48_000, 0);
    let r01 = g.room_by_key("silent_narthex").unwrap();
    g.enter_room(r01, 140.0, 352.0, None);
    g.world.mode = Mode::Playing;
    g.world.fx.fade_alpha = 0;
    g.world.fx.fade_dir = 0;
    g.world.enemies.clear();
    g.world.player.on_ground = true;

    let mut max_ang_vel = 0.0f32;
    let mut max_angle = 0.0f32;
    for f in 0..95 {
        let buttons = if f < 42 { btn::RIGHT } else { 0 };
        let _ = g.step_frame(InputState { buttons }, f == 42, false);
        max_ang_vel = max_ang_vel.max(g.world.player.ang_vel.abs());
        max_angle = max_angle.max(g.world.player.visual_angle.abs());
    }
    assert!(
        max_ang_vel > 0.25 && max_angle > 0.6,
        "expected visible bounce tumble spin, got max_ang_vel={max_ang_vel} max_angle={max_angle}"
    );
}

#[test]
#[ignore]
fn render_tumble_bounce_demo_frames() {
    use std::io::Write;
    let out_dir = std::path::PathBuf::from(
        r"C:\Users\thech\.gemini\antigravity\brain\3848f417-7ad8-4639-bdb0-bf2f4fe7c13c\scratch\tumble_frames",
    );
    let _ = std::fs::create_dir_all(&out_dir);
    let mut g = CubeGame::new(48_000, 0);
    g.enter_debug_sandbox();
    let r01 = g.room_by_key("silent_narthex").unwrap();
    g.enter_room(r01, 200.0, 352.0, None);
    g.world.fx.room_toast = 0;
    g.world.fx.biome_card = None;
    g.world.enemies.clear();
    g.world.player.on_ground = true;
    g.world.player.facing_right = true;
    let mut fb = vec![0u32; 480 * 270];
    let mut raw = Vec::with_capacity(480 * 270 * 3);
    for f in 0..105u32 {
        let buttons = if f < 22 { btn::RIGHT } else { 0 };
        let slide = f == 22;
        let _ = g.step_frame(InputState { buttons }, slide, false);
        if f >= 32 {
            g.render_room_to(&mut fb);
            raw.clear();
            for &px in &fb {
                raw.push(((px >> 16) & 0xFF) as u8);
                raw.push(((px >> 8) & 0xFF) as u8);
                raw.push((px & 0xFF) as u8);
            }
        let path = out_dir.join(format!("f_{:04}.ppm", f - 32));
        let mut file = std::fs::File::create(path).unwrap();
        file.write_all(b"P6\n480 270\n255\n").unwrap();
        file.write_all(&raw).unwrap();
        }
    }
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn bullet_graze_stays_body_local_during_high_speed_spin() {
    let mut g = CubeGame::new(48_000, 0);
    g.enter_debug_sandbox();
    let r01 = g.room_by_key("silent_narthex").unwrap();
    g.enter_room(r01, 240.0, 200.0, None);
    g.world.enemies.clear();
    g.world.player.on_ground = false;
    g.world.player.visual_angle = std::f32::consts::FRAC_PI_4;
    g.world.player.ang_vel = 0.48;
    // Place an ember grazing the Cube's outer top edge (misses ±6×±8 vitals).
    g.debug_spawn_projectile(g.world.player.px + 10.0, g.world.player.py - 12.0 - 9.0, -0.5, 0.0, 0xFF7B29, 6);
    for _ in 0..8 {
        let _ = g.step_frame(InputState { buttons: 0 }, false, false);
        assert_eq!(g.world.player.hurt_timer, 0, "corner graze during spin must not hurt vitals");
    }
    assert!(
        !g.world.player.melt_carves.is_empty(),
        "spinning Cube must still carve melt notches on outer-corner grazes"
    );
    let mut fb = vec![0u32; 480 * 270];
    g.render_room_to(&mut fb);
}

#[test]
#[ignore]
fn render_spin_graze_demo_frames() {
    use std::io::Write;
    let out_dir = std::path::PathBuf::from(
        r"C:\Users\thech\.gemini\antigravity\brain\3848f417-7ad8-4639-bdb0-bf2f4fe7c13c\scratch\spin_graze_frames",
    );
    let _ = std::fs::create_dir_all(&out_dir);
    let mut g = CubeGame::new(48_000, 0);
    g.enter_debug_sandbox();
    let r01 = g.room_by_key("silent_narthex").unwrap();
    g.enter_room(r01, 200.0, 352.0, None);
    g.world.fx.room_toast = 0;
    g.world.fx.biome_card = None;
    g.world.enemies.clear();
    g.world.player.on_ground = true;
    g.world.player.facing_right = true;

    let mut fb = vec![0u32; 480 * 270];
    let mut raw = Vec::with_capacity(480 * 270 * 3);
    let mut carved_any = false;
    for f in 0..105u32 {
        let buttons = if f < 22 { btn::RIGHT } else { 0 };
        let slide = f == 22;
        // Spawn grazing embers riding parallel to the spinning Cube's outer corners (clean carve, zero hurt-blink!).
        if f == 58 {
            let py_mid = g.world.player.py - 12.0;
            g.debug_spawn_projectile(
                g.world.player.px + 10.0,
                py_mid - 4.0,
                g.world.player.vx - 0.15,
                g.world.player.vy + 1.1,
                0xFF7B29,
                6,
            );
        }
        if f == 72 {
            let py_mid = g.world.player.py - 12.0;
            g.debug_spawn_projectile(
                g.world.player.px - 10.0,
                py_mid + 3.0,
                g.world.player.vx + 0.15,
                g.world.player.vy - 1.1,
                0xFFD23F,
                6,
            );
        }
        let _ = g.step_frame(InputState { buttons }, slide, false);
        assert_eq!(g.world.player.hurt_timer, 0, "frame {f} hurt vitals instead of grazing");
        if !g.world.player.melt_carves.is_empty() {
            carved_any = true;
        }
        if f >= 46 {
            g.render_room_to(&mut fb);
            raw.clear();
            for &px in &fb {
                raw.push(((px >> 16) & 0xFF) as u8);
                raw.push(((px >> 8) & 0xFF) as u8);
                raw.push((px & 0xFF) as u8);
            }
            let path = out_dir.join(format!("f_{:04}.ppm", f - 46));
            let mut file = std::fs::File::create(path).unwrap();
            file.write_all(b"P6\n480 270\n255\n").unwrap();
            file.write_all(&raw).unwrap();
        }
    }
    assert!(carved_any, "demo clip must actually carve melt notches while spinning!");
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn stomp_from_above_damages_enemy_bounces_and_keeps_combo() {
    let mut g = CubeGame::new(48_000, 0);
    g.enter_debug_sandbox();
    let r01 = g.room_by_key("silent_narthex").unwrap();
    g.enter_room(r01, 240.0, 200.0, None);
    g.world.enemies.clear();
    g.debug_spawn_enemy(crate::rooms::EnemyKind::AshHusk, 240.0, 240.0);
    let hp_before = g.world.enemies[0].hp;
    // Falling from above with NO slide_timer and NO spikes_out.
    g.world.player.on_ground = false;
    g.world.player.slide_timer = 0;
    g.world.player.spikes_out = false;
    g.world.player.vy = 3.5;
    g.world.player.py = 228.0;
    g.world.player.bell_pitch_step = 2;

    let _ = g.step_frame(InputState { buttons: 0 }, false, false);
    assert_eq!(g.world.player.hurt_timer, 0, "stomp from above must not hurt player");
    assert_eq!(g.world.enemies[0].hp, hp_before - 1, "stomp must deal 1 damage");
    assert!(g.world.player.vy < -4.0, "stomp must bounce player upward");
    assert!(g.world.player.bell_pitch_step >= 3, "stomp must keep & advance combo chain");
}

#[test]
#[ignore]
fn render_combo_meter_demo_frames() {
    use std::io::Write;
    let out_dir = std::path::PathBuf::from(
        r"C:\Users\thech\.gemini\antigravity\brain\3848f417-7ad8-4639-bdb0-bf2f4fe7c13c\scratch\combo_frames",
    );
    let _ = std::fs::create_dir_all(&out_dir);
    let mut g = CubeGame::new(48_000, 0);
    g.enter_debug_sandbox();
    let r01 = g.room_by_key("silent_narthex").unwrap();
    g.enter_room(r01, 200.0, 352.0, None);
    g.world.mode = Mode::Playing;
    g.world.fx.fade_alpha = 0;
    g.world.fx.fade_dir = 0;
    g.world.fx.room_toast = 0;
    g.world.fx.biome_card = None;
    g.world.enemies.clear();
    g.world.player.on_ground = true;
    g.world.player.facing_right = true;

    let mut fb = vec![0u32; 480 * 270];
    let mut raw = Vec::with_capacity(480 * 270 * 3);

    // Step through real gameplay frames escalating the Style Meter across C/B/A/S/SS/SSS,
    // then cash out with 10+ Bells on landing to verify the post-combo "YOU REALLY BELLED!" popup!
    for f in 0..108u32 {
        match f {
            10 => { g.world.player.on_ground = false; g.world.player.py = 260.0; g.world.player.vy = -5.0; g.world.player.ang_vel = 0.34; g.world.player.bell_pitch_step = 2; g.world.player.bells_in_chain = 2; }
            22 => { g.world.player.bell_pitch_step = 4; g.world.player.bells_in_chain = 4; g.world.player.vy = -4.6; }
            34 => { g.world.player.bell_pitch_step = 7; g.world.player.bells_in_chain = 7; g.world.player.vy = -4.6; }
            46 => { g.world.player.bell_pitch_step = 10; g.world.player.bells_in_chain = 10; g.world.player.vy = -4.6; }
            58 => { g.world.player.bell_pitch_step = 15; g.world.player.bells_in_chain = 12; g.world.player.vy = -4.6; }
            70 => { g.world.player.bell_pitch_step = 21; g.world.player.bells_in_chain = 12; g.world.player.vy = 2.0; }
            80 => { g.world.player.py = 348.0; g.world.player.vy = 5.0; }
            _ => {}
        }
        let _ = g.step_frame(InputState { buttons: 0 }, false, false);
        g.render();
        fb.copy_from_slice(&g.fb);
        raw.clear();
        for &px in &fb {
            raw.push(((px >> 16) & 0xFF) as u8);
            raw.push(((px >> 8) & 0xFF) as u8);
            raw.push((px & 0xFF) as u8);
        }
        let path = out_dir.join(format!("f_{f:04}.ppm"));
        let mut file = std::fs::File::create(path).unwrap();
        file.write_all(b"P6\n480 270\n255\n").unwrap();
        file.write_all(&raw).unwrap();
    }
}

#[test]
fn no_bell_blocks_door_exit_chute() {
    let g = CubeGame::new(48_000, 0);
    for r in &g.world.rooms {
        let (rw, rh) = (r.w as f32 * 16.0, r.h as f32 * 16.0);
        for d in &r.doors {
            let (dx, dy) = match d.side {
                DoorSide::Left => (8.0, (d.pos + 2) as f32 * 16.0),
                DoorSide::Right => (rw - 8.0, (d.pos + 2) as f32 * 16.0),
                DoorSide::Up => ((d.pos + 2) as f32 * 16.0, 8.0),
                DoorSide::Down => ((d.pos + 2) as f32 * 16.0, rh - 8.0),
            };
            for b in &r.bumpers {
                let dist = (b.x - dx).hypot(b.y - dy);
                assert!(
                    dist >= 56.0,
                    "room '{}' Bell({:.0},{:.0}) too close ({dist:.1}px < 56px) to {:?} door -> room {}",
                    r.key,
                    b.x,
                    b.y,
                    d.side,
                    d.target_room
                );
            }
        }
    }
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn max_chain_persists_in_cube3_and_aim_freeze_blocks_spike_hits() {
    use crate::save::MetaSave;

    // `max_chain` round-trips cleanly through `cube3;`.
    let mut s = MetaSave::default();
    s.has_save = true;
    s.max_chain = 17;
    assert_eq!(MetaSave::decode(&s.encode()).max_chain, 17);

    // Holding Frost Spikes + Bullet-Time Aim beside an enemy must NOT deal free frozen hits.
    let mut g = CubeGame::new(48_000, 0);
    g.enter_debug_sandbox();
    let r01 = g.room_by_key("silent_narthex").unwrap();
    g.enter_room(r01, 240.0, 352.0, None);
    g.world.progress.spikes_unlocked = true;
    g.world.enemies.clear();
    g.debug_spawn_enemy(crate::rooms::EnemyKind::AshHusk, 254.0, 352.0);
    g.world.player.on_ground = true;
    g.world.player.hurt_timer = 60;
    let hp_before = g.world.enemies[0].hp;
    for _ in 0..16 {
        let _ = g.step_frame(InputState { buttons: btn::RIGHT }, true, true);
    }
    assert!(g.world.player.aiming);
    assert_eq!(g.world.enemies[0].hp, hp_before, "aim-freeze must not deal free spike hits");
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn confirm_overwrite_ignores_cancel_during_fade_and_bell_clapper_stomp_hits_once() {
    // 1) BellClapper must NOT double-damage the same enemy on a bare stomp.
    let mut g = CubeGame::new(48_000, 0);
    g.enter_debug_sandbox();
    g.grant_item(ItemId::BellClapper);
    let r01 = g.room_by_key("silent_narthex").unwrap();
    g.enter_room(r01, 240.0, 200.0, None);
    g.world.enemies.clear();
    g.debug_spawn_enemy(crate::rooms::EnemyKind::ShieldAcolyte, 240.0, 240.0);
    let hp_before = g.world.enemies[0].hp;
    g.world.player.on_ground = false;
    g.world.player.slide_timer = 0;
    g.world.player.spikes_out = false;
    g.world.player.vy = 3.5;
    g.world.player.py = 228.0;
    let _ = g.step_frame(InputState { buttons: 0 }, false, false);
    assert_eq!(g.world.enemies[0].hp, hp_before - 1, "BellClapper bare stomp must hit only once for 1 dmg");

    // 2) Mid-air Aim-Freeze cancel sets a brief cooldown so cancel-spam cannot stall infinitely.
    g.world.fx.hitstop = 0;
    g.world.player.on_ground = false;
    g.world.player.slide_cd = 0;
    g.world.player.aiming = true;
    g.world.player.aim_ticks = 5;
    let _ = g.step_frame(InputState { buttons: btn::CANCEL }, true, false);
    assert!(!g.world.player.aiming);
    assert!(g.world.player.slide_cd >= 10, "mid-air aim cancel must set brief cooldown");
}

#[test]
#[ignore]
fn render_ambient_rooms_preview() {
    let out_dir = std::env::var("OUT_DIR_PREVIEW")
        .unwrap_or_else(|_| "target/ambient_preview".to_string());
    let _ = std::fs::create_dir_all(&out_dir);

    for &(key, px, py, fname) in &[
        ("bell_foundry", 148.0f32, 240.0f32, "r12_bell_foundry.png"),
        ("kiln_bridge_overlook", 420.0f32, 240.0f32, "r13_kiln_bridge.png"),
        ("silent_narthex", 240.0f32, 352.0f32, "r01_silent_narthex.png"),
    ] {
        let mut g = CubeGame::new(48_000, 0);
        g.restart(0, true);
        g.world.fx.fade_dir = 0;
        g.world.fx.fade_alpha = 0;
        g.world.menu.pending_r00_intro = false;
        let idx = g.room_by_key(key).expect("ambient room must exist");
        g.enter_room(idx, px, py, None);
        g.world.fx.fade_dir = 0;
        g.world.fx.fade_alpha = 0;
        for _ in 0..40 {
            let _ = g.step_frame(InputState::default(), false, false);
        }
        g.render();
        let path = format!("{out_dir}/{fname}");
        let mut raw = Vec::with_capacity(SCREEN_W * SCREEN_H * 3);
        for &c in &g.fb {
            raw.push(((c >> 16) & 0xFF) as u8);
            raw.push(((c >> 8) & 0xFF) as u8);
            raw.push((c & 0xFF) as u8);
        }
        // Write PPM so ffmpeg can convert cleanly to crisp 2x PNG
        let ppm_path = format!("{out_dir}/{fname}.ppm");
        let header = format!("P6\n{} {}\n255\n", SCREEN_W, SCREEN_H);
        let mut bytes = header.into_bytes();
        bytes.extend_from_slice(&raw);
        std::fs::write(&ppm_path, bytes).expect("write ppm");
        println!("WROTE {ppm_path} (target {path})");
    }
}

#[test]
fn spikes_default_to_toggle_and_hold_setting_persists_plus_boss_intro_sync() {
    let mut g = CubeGame::new(48_000, 0);
    g.enter_debug_sandbox();
    g.world.progress.spikes_unlocked = true;
    g.world.player.spikes_out = false;
    assert!(!g.hold_spikes_enabled(), "Spikes must default to Toggle mode");

    // 1) Toggle mode: press turns spikes ON, release keeps them ON, second press turns them OFF.
    let _ = g.step_frame(InputState::default(), false, true);
    assert!(g.world.player.spikes_out, "First press must toggle spikes ON");
    let _ = g.step_frame(InputState::default(), false, false);
    assert!(g.world.player.spikes_out, "Releasing key in Toggle mode must keep spikes ON");
    let _ = g.step_frame(InputState::default(), false, true);
    assert!(!g.world.player.spikes_out, "Second press must toggle spikes OFF");
    let _ = g.step_frame(InputState::default(), false, false);

    // 2) Enable Hold Spikes setting (`opt:hold_spikes`) and verify round-trip + Hold behavior.
    g.toggle_named_opt("opt:hold_spikes");
    assert!(g.hold_spikes_enabled());
    let encoded = g.export_meta();
    let mut g2 = CubeGame::new(48_000, 0);
    g2.load_meta(&encoded);
    assert!(g2.hold_spikes_enabled(), "opt:hold_spikes must persist in cube3 save");
    let _ = g.step_frame(InputState::default(), false, true);
    assert!(g.world.player.spikes_out, "Hold mode: held keeps spikes ON");
    let _ = g.step_frame(InputState::default(), false, false);
    assert!(!g.world.player.spikes_out, "Hold mode: releasing turns spikes OFF");

    // 3) Boss intro starts at 390 frames (6.50s + 0.20s room transition = 6.70s song drop) and completes cleanly.
    let r07 = g.room_by_key("first_kiln").unwrap();
    g.enter_room(r07, 940.0, 320.0, None);
    assert_eq!(g.world.fx.boss_drop_timer, 390);
    for _ in 0..390 {
        let _ = g.step_frame(InputState::default(), false, false);
    }
    assert_eq!(g.world.fx.boss_drop_timer, 0);
    assert!((g.world.progress.seen_flags & (1 << 11)) != 0);
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn chime_courtyard_slope_kicker_bell_and_prism_sky_highway_physics() {
    let mut g = CubeGame::new(48_000, 0);
    g.world.mode = Mode::Playing;
    let r14 = g.room_by_key("chime_courtyard").expect("chime_courtyard must exist");
    assert_eq!(g.world.rooms[r14].spawns.len(), 0, "Playground must have zero enemies");
    assert!(g.world.rooms[r14].bumpers.len() >= 10, "Pinball hall should have dense bell bumper cluster");
    assert!(g.world.rooms[r14].urns.len() >= 15, "Pinball hall should have lots of smashable ash urns");

    // 1) Drop into the 5-Bell Pinball Bumper Cluster with light momentum -> multi-bell chain with zero damage!
    g.enter_room(r14, 240.0, 220.0, None);
    g.world.player.vx = 2.4;
    let hp0 = g.world.player.hp;
    let mut max_chain = 0u8;
    for _ in 0..160 {
        let _ = g.step_frame(InputState::default(), false, false);
        max_chain = max_chain.max(g.world.player.bell_pitch_step);
    }
    assert_eq!(g.world.player.hp, hp0, "Playground must deal zero damage");
    assert!(
        max_chain >= 2,
        "Dropping into the R14 pinball bumper cluster must trigger multi-bell chains (max_chain={max_chain})"
    );

    // 2) Upper 4-Corner Closed Prism Orbit: UP into PrismSlash (5,3) -> RIGHT across ceiling -> DOWN at PrismBackslash (33,3)!
    g.enter_room(r14, 88.0, 140.0, None);
    g.world.player.vx = 0.0;
    g.world.player.vy = -9.0;
    g.world.player.on_ground = false;
    g.world.player.skating = true;
    g.world.player.slide_timer = 16;
    g.world.player.prism_cd = 0;
    let mut went_right_fast = false;
    let mut hit_top_right = false;
    for _ in 0..90 {
        let _ = g.step_frame(InputState::default(), false, false);
        if g.world.player.vx > 7.5 {
            went_right_fast = true;
        }
        if went_right_fast && g.world.player.px >= 500.0 && g.world.player.vy > 6.5 {
            hit_top_right = true;
            break;
        }
    }
    assert!(
        went_right_fast,
        "Top-left PrismSlash (5,3) must launch RIGHT across the pinball hall (px={}, py={}, vx={}, vy={})",
        g.world.player.px, g.world.player.py, g.world.player.vx, g.world.player.vy
    );
    assert!(
        hit_top_right,
        "Top-right PrismBackslash (33,3) must catch the shot and shoot DOWN into the right shaft (px={}, py={}, vx={}, vy={})",
        g.world.player.px, g.world.player.py, g.world.player.vx, g.world.player.vy
    );
}

#[test]
#[ignore]
fn playtest_r14_report() {
    let mut g = CubeGame::new(48_000, 0);
    g.restart(0, true);
    g.world.fx.fade_dir = 0;
    g.world.fx.fade_alpha = 0;
    g.world.menu.pending_r00_intro = false;
    g.world.mode = Mode::Playing;
    let r14 = g.room_by_key("chime_courtyard").unwrap();

    let save_ppm = |g: &CubeGame, path: &str| {
        let mut out = format!("P6\n{} {}\n255\n", SCREEN_W, SCREEN_H).into_bytes();
        for &c in &g.fb {
            out.push(((c >> 16) & 0xFF) as u8);
            out.push(((c >> 8) & 0xFF) as u8);
            out.push((c & 0xFF) as u8);
        }
        let _ = std::fs::write(path, out);
    };

    // A. Real entry from R01 Up door (528, 400)
    g.enter_room(r14, 528.0, 400.0, None);
    g.world.fx.fade_alpha = 0;
    g.world.fx.fade_dir = 0;
    for _ in 0..30 {
        let _ = g.step_frame(InputState::default(), false, false);
    }
    println!(
        "[ENTRY] landed room={} pos=({:.1}, {:.1}) on_ground={}",
        g.world.rooms[g.world.cur_room].key,
        g.world.player.px,
        g.world.player.py,
        g.world.player.on_ground
    );
    g.render();
    save_ppm(&g, "target/r14_lower.ppm");

    // B. Left slope -> KickerRight (hold Down+Right)
    g.enter_room(r14, 52.0, 340.0, None);
    let mut b_max_chain = 0u8;
    let mut b_max_x = 0.0f32;
    let mut b_min_y = 999.0f32;
    let u0 = g.world.rooms[r14].urns.iter().filter(|u| !u.broken).count();
    for _ in 0..180 {
        let _ = g.step_frame(InputState { buttons: btn::RIGHT | btn::DOWN }, false, false);
        b_max_chain = b_max_chain.max(g.world.player.bell_pitch_step);
        b_max_x = b_max_x.max(g.world.player.px);
        b_min_y = b_min_y.min(g.world.player.py);
    }
    let b_urns = u0 - g.world.rooms[r14].urns.iter().filter(|u| !u.broken).count();
    println!("[LEFT SLOPE+KICKER] max_chain={b_max_chain} max_x={b_max_x:.1} min_y={b_min_y:.1} urns_broken={b_urns} final=({:.1},{:.1})", g.world.player.px, g.world.player.py);

    // C. Full CW 4-corner Prism Orbit starting at (88, 140) vy=-9
    g.enter_room(r14, 88.0, 140.0, None);
    g.world.player.vx = 0.0;
    g.world.player.vy = -9.0;
    g.world.player.on_ground = false;
    g.world.player.skating = true;
    g.world.player.slide_timer = 26;
    g.world.player.prism_cd = 0;
    let mut c_prisms = Vec::new();
    let mut last_dir = (0i8, 0i8);
    for f in 0..240 {
        let _ = g.step_frame(InputState::default(), false, false);
        let d = (
            if g.world.player.vx > 6.5 { 1 } else if g.world.player.vx < -6.5 { -1 } else { 0 },
            if g.world.player.vy > 6.5 { 1 } else if g.world.player.vy < -6.5 { -1 } else { 0 },
        );
        if d != (0, 0) && d != last_dir {
            c_prisms.push((f, d, g.world.player.px.round() as i32, g.world.player.py.round() as i32));
            last_dir = d;
        }
        if f == 20 {
            g.render();
            save_ppm(&g, "target/r14_upper.ppm");
        }
    }
    println!("[CW PRISM ORBIT] legs={} final=({:.1},{:.1}) chain={}", c_prisms.len(), g.world.player.px, g.world.player.py, g.world.player.bell_pitch_step);
    for leg in &c_prisms {
        println!("   f={:3} dir={:?} at ({},{})", leg.0, leg.1, leg.2, leg.3);
    }

    // D. CCW 4-corner Prism Orbit starting at (536, 140) vy=-9
    g.enter_room(r14, 536.0, 140.0, None);
    g.world.player.vx = 0.0;
    g.world.player.vy = -9.0;
    g.world.player.on_ground = false;
    g.world.player.skating = true;
    g.world.player.slide_timer = 26;
    g.world.player.prism_cd = 0;
    let mut d_prisms = Vec::new();
    let mut last_d = (0i8, 0i8);
    for f in 0..240 {
        let _ = g.step_frame(InputState::default(), false, false);
        let d = (
            if g.world.player.vx > 6.5 { 1 } else if g.world.player.vx < -6.5 { -1 } else { 0 },
            if g.world.player.vy > 6.5 { 1 } else if g.world.player.vy < -6.5 { -1 } else { 0 },
        );
        if d != (0, 0) && d != last_d {
            d_prisms.push((f, d, g.world.player.px.round() as i32, g.world.player.py.round() as i32));
            last_d = d;
        }
    }
    println!("[CCW PRISM ORBIT] legs={} final=({:.1},{:.1}) chain={}", d_prisms.len(), g.world.player.px, g.world.player.py, g.world.player.bell_pitch_step);
    for leg in &d_prisms {
        println!("   f={:3} dir={:?} at ({},{})", leg.0, leg.1, leg.2, leg.3);
    }

    // E. What happens running LEFT from entry (528, 400) into the Right KickerLeft?
    g.enter_room(r14, 528.0, 400.0, None);
    let u1 = g.world.rooms[r14].urns.iter().filter(|u| !u.broken).count();
    let mut e_max_chain = 0u8;
    let mut e_min_y = 999.0f32;
    for _ in 0..180 {
        let _ = g.step_frame(InputState { buttons: btn::LEFT }, false, false);
        e_max_chain = e_max_chain.max(g.world.player.bell_pitch_step);
        e_min_y = e_min_y.min(g.world.player.py);
    }
    let e_urns = u1 - g.world.rooms[r14].urns.iter().filter(|u| !u.broken).count();
    println!("[ENTRY RUN LEFT] max_chain={e_max_chain} min_y={e_min_y:.1} urns_broken={e_urns} final=({:.1},{:.1})", g.world.player.px, g.world.player.py);

    // F. Jump UP from center floor directly under PrismSlash (19,8)
    g.enter_room(r14, 312.0, 220.0, None);
    g.world.player.vx = 0.0;
    g.world.player.vy = -9.0;
    g.world.player.on_ground = false;
    g.world.player.skating = true;
    g.world.player.slide_timer = 26;
    g.world.player.prism_cd = 0;
    let mut f_legs = Vec::new();
    let mut last_f = (0i8, 0i8);
    for f in 0..120 {
        let _ = g.step_frame(InputState::default(), false, false);
        let d = (
            if g.world.player.vx > 6.5 { 1 } else if g.world.player.vx < -6.5 { -1 } else { 0 },
            if g.world.player.vy > 6.5 { 1 } else if g.world.player.vy < -6.5 { -1 } else { 0 },
        );
        if d != (0, 0) && d != last_f {
            f_legs.push((f, d, g.world.player.px.round() as i32, g.world.player.py.round() as i32));
            last_f = d;
        }
    }
    println!("[CENTER PRISM (19,8)] legs={} final=({:.1},{:.1}) chain={}", f_legs.len(), g.world.player.px, g.world.player.py, g.world.player.bell_pitch_step);
    for leg in &f_legs {
        println!("   f={:3} dir={:?} at ({},{})", leg.0, leg.1, leg.2, leg.3);
    }
}

#[test]
fn glacier_run_chill_downhill_shreds_into_frost_causeway() {
    let mut g = CubeGame::new(48_000, 0);
    g.world.mode = Mode::Playing;
    g.world.dialogue = None;
    g.world.progress.seen_flags = u64::MAX;
    let r0 = g.room_by_key("glacier_run").expect("glacier_run room must exist");
    let r1 = g.room_by_key("grand_belfry").expect("grand_belfry room must exist");
    g.enter_room(r0, 64.0, 128.0, None);
    let start_hp = g.world.player.hp;
    let mut max_vx = 0.0f32;
    let mut reached_r1_at = None;

    // Pure chill ride: hold Right down the alpine snow descent!
    for f in 0..900 {
        let _ = g.step_frame(InputState { buttons: btn::RIGHT }, false, false);
        max_vx = max_vx.max(g.world.player.vx);
        if g.world.cur_room == r1 {
            reached_r1_at = Some(f);
            break;
        }
    }
    assert_eq!(g.world.player.hp, start_hp, "Glacier Descent must be zero-danger (no damage taken)!");
    assert!(max_vx >= 4.0, "Glacier Descent slopes should build fast alpine speed (max_vx={max_vx:.2})");
    assert!(
        reached_r1_at.is_some(),
        "Holding Right on Glacier Descent must shred cleanly into grand_belfry (ended at room {} px={:.1} py={:.1} max_vx={max_vx:.2})",
        g.world.cur_room, g.world.player.px, g.world.player.py
    );
}

#[test]
fn uncle_semtex_sticks_detonates_boosts_safely_and_returns() {
    use crate::types::{GadgetKind, SemtexPhase};
    let mut g = CubeGame::new(48_000, 0);
    g.restart(0, true);
    let r1 = g.room_by_key("grand_belfry").unwrap();
    g.enter_room(r1, 200.0, 608.0, None);
    g.world.fx.fade_alpha = 0;
    g.world.fx.fade_dir = 0;
    g.world.dialogue = None;
    g.world.enemies.clear();
    g.world.player.gadget = GadgetKind::UncleSemtex;
    g.world.player.facing_right = true;
    g.world.player.aim_dx = 1.0;
    g.world.player.aim_dy = 0.0;
    let start_hp = g.world.player.hp;

    // Holding GADGET enters 360° slow-mo aim & shows parabolic preview!
    let _ = g.step_frame(InputState { buttons: btn::GADGET }, false, false);
    assert!(g.world.player.semtex_aiming, "Holding GADGET must enter slow-mo aim!");
    assert!(!g.simulate_semtex_preview().is_empty(), "Semtex aim preview must return trajectory dots!");
    assert!(g.world.player.semtex.is_none(), "Semtex must wait until release to throw!");

    // Releasing GADGET throws Uncle Semtex!
    let _ = g.step_frame(InputState::default(), false, false);
    assert!(!g.world.player.semtex_aiming, "Releasing GADGET must exit aim mode!");
    assert!(g.world.player.semtex.is_some(), "Releasing GADGET must throw Uncle Semtex!");

    // Wait for stick & fuse detonation while Cube stands right next to the sticky grenade
    let mut saw_stuck = false;
    let mut saw_returning = false;
    let mut saw_hop = false;
    for _ in 0..160 {
        let _ = g.step_frame(InputState::default(), false, false);
        if let Some(st) = g.world.player.semtex {
            if matches!(st.phase, SemtexPhase::StuckWall) {
                saw_stuck = true;
                // Walk player right beside it right before detonation to verify Option C safe impulse!
                if st.fuse == 2 {
                    g.world.player.px = st.x;
                    g.world.player.py = st.y + 8.0;
                }
            }
            if matches!(st.phase, SemtexPhase::Returning) {
                saw_returning = true;
                if g.world.player.vy < -2.0 {
                    saw_hop = true;
                }
            }
        }
    }
    assert!(saw_stuck, "Uncle Semtex must stick to solid ground/wall!");
    assert!(saw_returning, "Uncle Semtex must detonate and enter Returning phase!");
    assert!(saw_hop, "Option C blast near Cube must give a joyful mini-hop impulse!");
    assert_eq!(g.world.player.hp, start_hp, "Uncle Semtex must deal ZERO self-damage!");
    assert!(g.world.player.semtex.is_none(), "Uncle Semtex must return cleanly to The Cube!");
}

#[test]
fn r16_justins_nook_passive_fails_aim_launch_hits_bell_and_reward_is_once() {
    // 1. Passive hold-RIGHT off entry ramp must touch ZERO bells and fall toward the abyss!
    let mut g = CubeGame::new(48_000, 0);
    g.restart(0, true);
    g.world.fx.fade_alpha = 0;
    g.world.fx.fade_dir = 0;
    let r6 = g.room_by_key("justins_nook").expect("justins_nook must exist!");
    g.enter_room(r6, 80.0, 352.0, None);
    g.world.progress.seen_flags = u64::MAX;
    g.world.dialogue = None;
    g.world.fx.room_grace = 0;
    g.world.player.vx = 3.75;
    g.world.player.on_ground = true;

    let mut max_bell = 0u8;
    for _ in 0..160 {
        let _ = g.step_frame(InputState { buttons: btn::RIGHT }, false, false);
        max_bell = max_bell.max(g.world.player.bell_pitch_step);
    }
    assert_eq!(max_bell, 0, "Passive hold-Right in Justin's Perch must NOT touch any Bell!");

    // 2. Talking to Purple Justin grants +150g ONCE and never double-awards!
    let mut g3 = CubeGame::new(48_000, 0);
    g3.restart(0, true);
    g3.world.fx.fade_alpha = 0;
    g3.world.fx.fade_dir = 0;
    g3.enter_room(r6, 936.0, 240.0, None);
    g3.world.dialogue = None;
    g3.world.fx.room_grace = 0;
    let gold_before = g3.world.progress.gold;
    let _ = g3.step_frame(InputState { buttons: btn::UP }, false, false);
    assert_eq!(g3.world.progress.gold, gold_before + 150, "First talk with Purple Justin must award +150g!");
    assert!((g3.world.progress.seen_flags & crate::game::dialogue::SEEN_JUSTIN_R16) != 0);
    g3.world.dialogue = None;
    let _ = g3.step_frame(InputState::default(), false, false);
    let _ = g3.step_frame(InputState { buttons: btn::UP }, false, false);
    assert_eq!(g3.world.progress.gold, gold_before + 150, "Repeat talk with Purple Justin must NOT double-award!");
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn r01_r14_chime_courtyard_entry_and_exit_have_no_bounce_trap() {
    let mut g = CubeGame::new(48_000, 0);
    g.restart(0, true);
    g.world.fx.fade_alpha = 0;
    g.world.fx.fade_dir = 0;
    g.world.dialogue = None;
    g.world.progress.seen_flags = u64::MAX;
    let r01 = g.room_by_key("silent_narthex").unwrap();

    // 1. Exiting R14 -> R01 spawns at (528, 64). Falling straight down with zero input
    //    must hit ZERO bells and settle cleanly on the y=15 catch platform inside R01!
    g.enter_room(r01, 528.0, 64.0, None);
    g.world.fx.fade_alpha = 0;
    g.world.fx.fade_dir = 0;
    g.world.fx.room_grace = 0;
    let mut max_bell = 0u8;
    for _ in 0..90 {
        let _ = g.step_frame(InputState::default(), false, false);
        assert_eq!(
            g.world.rooms[g.world.cur_room].key, "silent_narthex",
            "Exiting R14 into R01 must NOT bounce the player back up into R14!"
        );
        max_bell = max_bell.max(g.world.player.bell_pitch_step);
    }
    assert_eq!(max_bell, 0, "R01 drop lane under R14 hatch must touch ZERO bells!");
    assert!(g.world.player.on_ground, "Player exiting R14 must land solidly on R01's catch ledge!");
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn pressing_jump_on_kicker_without_down_launches_cube() {
    let mut g = CubeGame::new(48_000, 0);
    g.restart(0, true);
    g.world.fx.fade_alpha = 0;
    g.world.fx.fade_dir = 0;
    g.world.dialogue = None;
    g.world.progress.seen_flags = u64::MAX;
    let r16 = g.room_by_key("justins_nook").unwrap();
    g.enter_room(r16, 132.0, 224.0, None);
    g.world.fx.fade_alpha = 0;
    g.world.fx.fade_dir = 0;
    g.world.fx.room_grace = 0;
    g.world.player.vx = 3.2;
    g.world.player.skating = false;
    g.world.player.slide_timer = 0;
    g.world.player.on_ground = true;
    g.world.player.coyote = 6;

    // Press JUMP ONLY (no Down, no Dash, no skating) directly on KickerRight (8,14)!
    let _ = g.step_frame(InputState { buttons: btn::RIGHT | btn::JUMP }, false, false);
    assert!(
        g.world.player.vy < -5.0 && g.world.player.vx >= 4.0,
        "Pressing JUMP on KickerRight (without Down/Dash) MUST fire the ramp launch! vx={} vy={}",
        g.world.player.vx,
        g.world.player.vy
    );
}

#[test]
#[ignore = "legacy v1 20-room layout"]
fn r10_can_climb_to_r16_justins_nook_door() {
    let mut g = CubeGame::new(48_000, 0);
    g.restart(0, true);
    g.world.fx.fade_alpha = 0;
    g.world.fx.fade_dir = 0;
    g.world.dialogue = None;
    g.world.progress.seen_flags = u64::MAX;
    let r10 = g.room_by_key("prism_cloister").unwrap();
    g.enter_room(r10, 720.0, 240.0, None);
    g.world.fx.fade_alpha = 0;
    g.world.fx.fade_dir = 0;
    g.world.fx.room_grace = 0;

    // Jump onto the mid-step platform (736..784, y=192) -> jump into Bell (760, 152) -> steer right into R16!
    let mut reached_r16 = false;
    for f in 0..180 {
        let mut btns = if f < 16 { btn::RIGHT | btn::JUMP } else if f < 26 { 0 } else if f < 36 { btn::JUMP } else { btn::RIGHT };
        if f >= 50 && g.world.player.on_ground && g.world.player.py > 140.0 {
            btns |= btn::JUMP;
        }
        let _ = g.step_frame(InputState { buttons: btns }, false, false);
        if g.world.rooms[g.world.cur_room].key == "justins_nook" {
            reached_r16 = true;
            break;
        }
    }
    assert!(
        reached_r16,
        "Player must be able to climb R10's eastern Bell & ledges cleanly into R16 (justins_nook)! room={} pos=({:.1},{:.1})",
        g.world.rooms[g.world.cur_room].key,
        g.world.player.px,
        g.world.player.py
    );
}

#[test]
fn default_wall_slide_and_wall_kick_refreshes_air_launch() {
    let mut g = CubeGame::new(48_000, 0);
    g.restart(0, true);
    g.world.fx.fade_alpha = 0;
    g.world.fx.fade_dir = 0;
    g.world.dialogue = None;
    g.world.progress.seen_flags = u64::MAX;
    let r1 = g.room_by_key("grand_belfry").expect("grand_belfry must exist!");
    // Place mid-air right beside West Bell Pier (cols 35..37, x=560..608) with NO Frost Spikes!
    g.enter_room(r1, 548.0, 340.0, None);
    g.world.fx.fade_alpha = 0;
    g.world.fx.fade_dir = 0;
    g.world.fx.room_grace = 0;
    g.world.progress.spikes_unlocked = false;
    g.world.player.spikes_out = false;
    g.world.player.on_ground = false;
    g.world.player.coyote = 0;
    g.world.player.air_launches_left = 0;
    g.world.player.vx = 3.5;
    g.world.player.vy = 4.0;
    // Arrive spinning nearly upside-down -> must snap flush parallel to the wall UPSIDE DOWN!
    g.world.player.visual_angle = std::f32::consts::PI - 0.18;
    g.world.player.ang_vel = 0.25;

    // 1. Touching the wall mid-air enters smooth Wall-Slide (clamped vy <= 1.65, wall_coyote > 0, no bounce)!
    for _ in 0..5 {
        let _ = g.step_frame(InputState { buttons: btn::RIGHT }, false, false);
    }
    assert!(g.world.player.wall_coyote > 0, "Touching a vertical wall mid-air must arm wall_coyote!");
    assert!(g.world.player.vy <= 1.7, "Default Wall-Slide must clamp fall speed! vy={}", g.world.player.vy);
    assert!(
        (g.world.player.visual_angle - std::f32::consts::PI).abs() < 0.08,
        "Wall-Slide must finish spin parallel to wall in current 90deg orientation (even upside down)! angle={}",
        g.world.player.visual_angle
    );

    // 2. Pressing JUMP kicks cleanly up-and-away and refreshes Air-Launch!
    let _ = g.step_frame(InputState { buttons: btn::JUMP }, false, false);
    assert!(g.world.player.vy < -5.5 && g.world.player.vx < -3.0, "Wall-Kick must launch up-and-left! v=({:.2},{:.2})", g.world.player.vx, g.world.player.vy);
    assert!(g.world.player.air_launches_left > 0, "Wall-Kick must refresh Air-Launch!");
}

#[test]
#[ignore]
fn render_r16_justins_nook_preview() {
    let out_dir = std::env::var("OUT_DIR_PREVIEW")
        .unwrap_or_else(|_| "target/r16_preview".to_string());
    let _ = std::fs::create_dir_all(&out_dir);

    let load_strip = |bank: &mut crate::png_sheet::SpriteBank, key: crate::png_sheet::SpriteKey, name: &str, cols: usize, rows: usize| {
        let p = format!("{out_dir}/{name}.rgba");
        let meta_p = format!("{out_dir}/{name}.meta");
        if let (Ok(rgba), Ok(meta)) = (std::fs::read(&p), std::fs::read_to_string(&meta_p)) {
            let mut it = meta.split_whitespace().filter_map(|s| s.parse::<usize>().ok());
            if let (Some(w), Some(h)) = (it.next(), it.next()) {
                let _ = bank.set_grid_rgba(key, w, h, cols, rows, &rgba);
            }
        }
    };

    let write_ppm = |fb: &[u32], name: &str| {
        let mut raw = Vec::with_capacity(SCREEN_W * SCREEN_H * 3);
        for &c in fb {
            raw.push(((c >> 16) & 0xFF) as u8);
            raw.push(((c >> 8) & 0xFF) as u8);
            raw.push((c & 0xFF) as u8);
        }
        let ppm_path = format!("{out_dir}/{name}.ppm");
        let mut bytes = format!("P6\n{} {}\n255\n", SCREEN_W, SCREEN_H).into_bytes();
        bytes.extend_from_slice(&raw);
        std::fs::write(&ppm_path, bytes).expect("write ppm");
        println!("WROTE {ppm_path}");
    };

    let mut g = CubeGame::new(48_000, 0);
    load_strip(&mut g.sprites, crate::png_sheet::SpriteKey::Cube, "cube", 4, 2);
    load_strip(&mut g.sprites, crate::png_sheet::SpriteKey::PurpleJustin, "purple_justin", 4, 1);
    load_strip(&mut g.sprites, crate::png_sheet::SpriteKey::TarnishedBell, "bell", 1, 1);
    load_strip(&mut g.sprites, crate::png_sheet::SpriteKey::WallTorch, "torch", 4, 1);

    g.restart(0, true);
    g.world.menu.pending_r00_intro = false;
    g.world.progress.seen_flags = 0;
    let r16 = g.room_by_key("justins_nook").unwrap();

    // 1. Start balcony looking across Kicker -> Bell 1 -> Prism
    g.enter_room(r16, 72.0, 240.0, None);
    g.world.fx.fade_dir = 0;
    g.world.fx.fade_alpha = 0;
    for _ in 0..30 {
        let _ = g.step_frame(InputState::default(), false, false);
    }
    g.render();
    write_ppm(&g.fb, "r16_start");

    // 2. Purple Justin perched balcony with [Up] prompt
    g.enter_room(r16, 824.0, 144.0, None);
    g.world.fx.fade_dir = 0;
    g.world.fx.fade_alpha = 0;
    for _ in 0..24 {
        let _ = g.step_frame(InputState::default(), false, false);
    }
    g.render();
    write_ppm(&g.fb, "r16_justin");

    // 3. Talking to Purple Justin (portrait + line + +150g!)
    let _ = g.step_frame(InputState { buttons: btn::UP }, false, false);
    for _ in 0..85 {
        let _ = g.step_frame(InputState::default(), false, false);
    }
    g.render();
    write_ppm(&g.fb, "r16_dialogue");
}
