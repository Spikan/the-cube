# THE CUBE — Act I: The Ashen Belfry

A native Rust pure-collision dark-gothic Metroidvania (`480×270` moody twilight pixel art, Windows / macOS / Linux desktop + WebAssembly/mobile).

**[Play in the browser →](https://spikan.github.io/the-cube/)**

Beneath the sunken cathedral, the **Three Kilns** have reignited—sending hot ash skyward and melting the snowlands. Enter **The Cube**: a glossy block of ice in jet-black sunglasses who speaks strictly in the third person, thinks he's starring in a canceled revival of *Prank'd* hosted by his ash-cloaked rival **Ashton**, and uses pure physical momentum, 360° bullet-time aimed launches, bell-chaining, melt-and-refreeze bullet grazing, and directional **Frost Spikes** to descend into **The First Kiln**.

## Highlights
- **12 handcrafted rooms** in [`levels/world.ldtk`](levels/world.ldtk) (including the optional **`R10` Prism Cloister** Bell + dual-Prism mastery gauntlet and **`R11` Ember Gauntlet** pre-boss arena), with startup loading for levels, sprites, WAV SFX, and `dialogue/world.json`.
- **`R00` ramp & Bell cold open:** Symmetrical `KickerRight` launch through the hero Tarnished Bell with floating coin sightlines and `BELL COMBO` callouts (`"YOU REALLY BELLED"` at ×3+).
- **Momentum-first movement:** Snappy single-curve base run (`3.45`, cross-room momentum preserved), slope dive-pumping, wavedashes, forgiving visual-tip spike damage hitboxes, 8-frame Dash buffer, crisp `0.40s` Dash cooldown (instant resets on Bells, Prisms, Kickers, floor bounces, and enemy refreshes), and a diegetic recharging cooldown bar right beneath The Cube.
- **Modern Settings & Audio:** Dedicated **`Settings`** submenu (Title + Pause) with segmented pixel slider bars for **Music Vol** / **SFX Vol** (`100%` default, persisted in `cube3;` saves) and toggle pills for **Screen Shake**, **HUD Timer**, and **CRT Scanlines**, plus desktop **`F11` / `Alt+Enter`** borderless Fullscreen toggle. Hybrid audio pairs 7 streamed & looped soundtrack MP3s (`music/`), PCM `.wav` foley SFX (`sfx/`), and a zero-dependency YM2612 Genesis FM synth for pitch-scaled bell chimes, UI clicks, and voice blips.
- **Steam-ready architecture:** Zero external dependencies and zero `unsafe` code in `cube-engine`, plus CI covering `ubuntu-latest`, `windows-latest`, and `wasm32-unknown-unknown`.

## Build & Play

### Desktop (Windows / macOS / Linux)
```powershell
cargo test -p cube-engine --locked
cargo build --release -p cube-app
```
On Windows, run `.\play_the_cube.bat` (or `target\release\cube-app.exe`).
On Linux, install audio/windowing/gamepad headers first: `libasound2-dev libx11-dev libxkbcommon-dev libwayland-dev libudev-dev pkg-config`.

### Web (WASM)
```powershell
cargo build --release --target wasm32-unknown-unknown -p cube-web
```
Run `.\build_web.bat` on Windows to stage `web/cube_web.wasm`, `web/sfx/*.wav`, and `web/music/*.mp3`, or push to `main` to deploy automatically via [`.github/workflows/pages.yml`](.github/workflows/pages.yml).

## Controls

| Action | Keyboard / Mouse | Controller (DualSense / Xbox) |
|---|---|---|
| Move (snappy base run; momentum preserved across rooms) | Arrows / WASD | D-Pad / Left Stick |
| **Slope Dive-Pump** / Air Tuck | Hold `Down` / `S` | Hold `Down` |
| Jump / Momentum Long-Jump / Wall-Kick | `Z` / `Space` | `Cross` / `A` |
| **Unified 360° Aimed Launch** (`2 dmg`) | Tap or Hold `X` / `J` / `Left-Click` → Release | Tap or Hold `Square` / `X` / `R1` / `R2` → Release |
| Hold **Directional Frost Spikes** (1 side) | Hold `C` / `Q` / `E` / `L` / `Right-Click` | Hold `Triangle` / `Y` / `L1` / `L2` |
| Back / Cancel Aim | `Escape` / `LeftShift` / `Middle-Click` | `Circle` / `B` |
| Interact / Read Stele / Rest at Font | `Up` / `W` | `D-Pad Up` |
| World Map / Pause Menu / Mute Music / Fullscreen | `Tab` (`P`) / `Enter` / `M` / `F11` (`Alt+Enter`) | `Create` / `Options` |

## Mechanics Notes
- **Tarnished Bells:** Ring and bounce on **every touch** (chaining 2+ spawns `BELL COMBO xN`; 3+ triggers `"YOU REALLY BELLED"`).
- **Rime Barriers:** Shatter on touch whenever **Frost Spikes** are active (no dash required).
- **Bullet Graze:** Embers that clip The Cube's outer ice outside the vitals hurtbox carve melting notches that steam and refreeze in real time.

## Project Layout
- `crates/cube-engine` — Zero-dependency simulation, physics, software renderer, LDtk parser, saves, WAV mixer, and YM2612 synth (`src/tests.rs` holds the engine test suite).
- `crates/cube-app` — Native desktop shell (`minifb`, `rodio` MP3 streaming + unified SFX stream, `gilrs` + DualSense HID, `png` overrides, `F11`/`Alt+Enter` fullscreen).
- `crates/cube-web` — WebAssembly bridge paired with `web/index.html`.
- `levels/world.ldtk` — Authoritative 12-room world map (tiles, doors, entities, `Coin` sightline arcs, and `PitRespawn` anchors).
- `dialogue/world.json` — Dialogue bank (events, `scripted_events`, tablets, and Ashton scenes).
- `music/` & `sfx/` — Streamed MP3 soundtrack and PCM `.wav` foley SFX.

## License
- **Source code** (`crates/`, build scripts, CI workflows): [MIT License](LICENSE) (`© 2026 Grickus AI`).
- **Creative assets** (`assets/`, `music/`, `sfx/`, `levels/`, `dialogue/`, lore & branding): **All Rights Reserved** — see [LICENSE-ASSETS](LICENSE-ASSETS).
