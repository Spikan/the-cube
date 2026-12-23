# THE CUBE — Act I: The Ashen Belfry

A native Rust pure-collision dark-gothic Metroidvania (`480×270` moody twilight pixel art, Windows / macOS / Linux desktop + WebAssembly/mobile).

**[Play in the browser →](https://spikan.github.io/the-cube/)**

Beneath the sunken cathedral, the **Three Kilns** have reignited—sending hot ash skyward and melting the snowlands. Enter **The Cube**: a glossy block of ice in jet-black sunglasses who speaks strictly in the third person, thinks he's starring in a canceled revival of *Prank'd* hosted by his ash-cloaked rival **Ashton**, and uses pure physical momentum, double-tap ice-skating, 360° bullet-time aimed launches, bell-chaining, and directional **Frost Spikes** to descend into **The First Kiln**.

## Highlights
- **10 handcrafted rooms** in [`levels/act1.ldtk`](levels/act1.ldtk) with live **`F5`** hot-reload for levels, sprites, and WAV SFX.
- **Involuntary `R00` Aim-to-Bell tutorial:** Master 360° bullet-time launches across a wide 2-Bell chasm right in the opening room, with floating coin sightlines and `BELL COMBO` callouts (`"YOU REALLY BELLED"` at ×3+).
- **Momentum-first movement:** Double-tap Ice Skate with frost skid trails, slope dive-pumping, wavedashes, crisp `0.40s` Dash cooldown (with instant resets on Bells, Prisms, Kickers, and enemy refreshes), and a diegetic recharging cooldown bar right beneath The Cube.
- **Hybrid audio:** 6 streamed & looped soundtrack MP3s (`music/`), PCM `.wav` foley SFX (`sfx/`), and a zero-dependency YM2612 Genesis FM synth for pitch-scaled bell chimes, UI clicks, and dialogue voice blips — with separate **Music Vol** and **SFX Vol** sliders (`100%` default, persisted in `cube3;` saves).
- **Steam-ready architecture:** Zero external dependencies and zero `unsafe` code in `cube-engine`, plus cross-platform CI covering Windows, macOS, and Linux.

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
| Move & Double-Tap **Ice-Skate** | Arrows / WASD (Double-Tap `L/R`) | D-Pad / Left Stick (Double-Tap `L/R`) |
| **Slope Dive-Pump** / Air Tuck | Hold `Down` / `S` | Hold `Down` |
| Jump / Momentum Long-Jump / Wall-Kick | `Z` / `Space` | `Cross` / `A` |
| Quick-Tap **Dash / Ice Tackle** (`1 dmg`) | Tap `X` / `J` / `Left-Click` | Tap `Square` / `X` / `R1` / `R2` |
| Hold **360° Bullet-Time Aimed Launch** (`2 dmg`) | Hold `X` / `Left-Click` → Release | Hold `Square` / `X` / `R1` / `R2` → Release |
| Hold **Directional Frost Spikes** (1 side) | Hold `C` / `Q` / `E` / `L` / `Right-Click` | Hold `Triangle` / `Y` / `L1` / `L2` |
| Back / Cancel Aim | `Escape` / `Right-Click` (menus) | `Circle` / `B` |
| Interact / Read Stele / Rest at Font | `Up` / `W` | `D-Pad Up` |
| World Map / Pause Menu / Mute Music | `Tab` (`P`) / `Enter` / `M` | `Create` / `Options` |

## Mechanics Notes
- **Tarnished Bells:** Only ring and bounce when struck during an active Dash/Aimed Launch (or while already chaining mid-air Bell-to-Bell).
- **Rime Barriers:** Shatter on touch whenever **Frost Spikes** are active (no dash required).
- **Ember Projectiles:** Base Dash cleanly extinguishes enemy embers; reflecting them back is gated on the **Mirror Shades** relic.

## Project Layout
- `crates/cube-engine` — Zero-dependency simulation, physics, software renderer, LDtk parser, saves, WAV mixer, and YM2612 synth (`src/tests.rs` holds all 40 engine tests).
- `crates/cube-app` — Native desktop shell (`minifb`, `cpal`, `rodio` MP3 streaming, `gilrs` + DualSense HID, `png` overrides).
- `crates/cube-web` — WebAssembly bridge paired with `web/index.html`.
- `levels/act1.ldtk` — Authoritative 10-room Act I world map (tiles, entities, `Coin` sightline arcs, and `PitRespawn` anchors).
- `music/` & `sfx/` — Streamed MP3 soundtrack and PCM `.wav` foley SFX.
