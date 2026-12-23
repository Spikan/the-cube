//! Headless room/mode screenshot exporter for fast human & agent visual QA.
//! Usage:
//!   cargo run -p cube-engine --example render_room -- <target> <out.ppm> [cam_x] [cam_y]
//! Targets: any `WorldRoom::key` (e.g. `frost_causeway`, `silent_narthex`, `belfry_shaft`)
//!          or `title`, `paused`, `map`, `stats`, `won`.

use cube_engine::{CubeGame, Mode, SCREEN_H, SCREEN_W};
use std::env;
use std::fs::File;
use std::io::Write;

fn write_ppm(path: &str, fb: &[u32]) {
    let mut f = File::create(path).expect("create ppm");
    writeln!(f, "P6\n{} {}\n255", SCREEN_W, SCREEN_H).expect("write ppm header");
    let mut buf = Vec::with_capacity(SCREEN_W * SCREEN_H * 3);
    for &px in fb {
        buf.push(((px >> 16) & 0xFF) as u8);
        buf.push(((px >> 8) & 0xFF) as u8);
        buf.push((px & 0xFF) as u8);
    }
    f.write_all(&buf).expect("write ppm pixels");
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: render_room <room_key|title|paused|map|stats|won> <out.ppm> [cam_x] [cam_y]");
        std::process::exit(2);
    }
    let target = &args[1];
    let out_path = &args[2];
    let cam_x: Option<f32> = args.get(3).and_then(|s| s.parse().ok());
    let cam_y: Option<f32> = args.get(4).and_then(|s| s.parse().ok());

    let mut g = CubeGame::new(48_000, 0);
    g.world.tick = 48;
    if let Ok(dir) = env::var("PREVIEW_RGBA_DIR") {
        for (name, key) in [
            ("cube.rgba", cube_engine::SpriteKey::Cube),
            ("kiln_warden.rgba", cube_engine::SpriteKey::KilnWarden),
        ] {
            if let Ok(bytes) = std::fs::read(format!("{dir}/{name}")) {
                if bytes.len() >= 8 {
                    let w = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as usize;
                    let h = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) as usize;
                    g.sprites.set_rgba(key, w, h, &bytes[8..]);
                }
            }
        }
    }

    match target.as_str() {
        "title" => g.world.mode = Mode::Title,
        "intro0" => {
            g.world.mode = Mode::Intro;
            g.world.menu.intro_tick = 110;
        }
        "intro1" => {
            g.world.mode = Mode::Intro;
            g.world.menu.intro_tick = 420;
        }
        "intro2" => {
            g.world.mode = Mode::Intro;
            g.world.menu.intro_tick = 740;
        }
        "paused" => {
            g.restart(0, true);
            g.world.fx.fade_alpha = 0;
            g.world.fx.fade_dir = 0;
            g.world.mode = Mode::PauseMenu;
        }
        "settings" => {
            g.restart(0, true);
            g.world.fx.fade_alpha = 0;
            g.world.fx.fade_dir = 0;
            g.world.mode = Mode::PauseMenu;
            g.world.menu.show_settings = true;
            g.world.menu.settings_cursor = 0;
        }
        "map" => {
            g.restart(0, true);
            g.world.fx.fade_alpha = 0;
            g.world.fx.fade_dir = 0;
            for r in &mut g.world.rooms {
                r.visited = true;
            }
            g.world.mode = Mode::Paused;
        }
        "stats" => {
            g.restart(0, true);
            g.world.fx.fade_alpha = 0;
            g.world.fx.fade_dir = 0;
            g.world.mode = Mode::StatsView;
        }
        "won" => {
            g.restart(0, true);
            g.world.fx.fade_alpha = 0;
            g.world.fx.fade_dir = 0;
            g.world.mode = Mode::Won;
        }
        key => {
            g.restart(0, true);
            g.world.fx.fade_alpha = 0;
            g.world.fx.fade_dir = 0;
            let idx = g.room_by_key(key).unwrap_or_else(|| {
                eprintln!("Unknown room key: {key}");
                std::process::exit(1);
            });
            let (sx, sy) = g.world.rooms[idx]
                .shrine
                .unwrap_or(((g.world.rooms[idx].w as f32) * 8.0, (g.world.rooms[idx].h as f32 - 3.0) * 16.0));
            g.enter_room(idx, sx, sy, None);
            g.world.fx.room_toast = 0;
            g.world.fx.biome_card = None;
            if let Some(cx) = cam_x {
                g.world.cam_x = cx;
            }
            if let Some(cy) = cam_y {
                g.world.cam_y = cy;
            }
        }
    }

    g.render();
    write_ppm(out_path, &g.fb);
    println!("Rendered {target} -> {out_path}");
}
