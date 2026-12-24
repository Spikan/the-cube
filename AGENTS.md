# AGENTS.md — THE CUBE (The Ashen Belfry)

Guide for coding agents working in `the-cube`.

## Game Identity & Lore Invariants
- **Protagonist:** **The Cube** — a glossy block of ice in jet-black sunglasses who speaks **strictly in the third person** (`"The Cube"` / never `" I "`, `"I "`, `"I'm"`). Enforced by unit tests across both tablets and `ASHTON_SCENES`.
  - **Voice origin:** Corruption of Ice Cube's announcer lines in *Call of Duty: Black Ops* (e.g., `"Enemy picture of a ... inbound"` callouts), devolved into an upward-inflected, lovable himbo who says `"um"` and `"yeah"` a lot, frequently ends sentences with `"yeah?"` / `"uh yeah"`, and is a genuine **trans ally** who doesn't care what gender anyone is—he just admittedly has some trouble telling by sight (`"Um, hey little boy or girl, are you a boy or a girl? The Cube can't really tell, uh yeah."`). Never write him as mean-spirited or mocking.
- **Dynamic:** The Cube is a delusional superfan of *Prank'd* (offbrand *Punk'd*) who always thinks he's being pranked and is **genuinely excited to see what Ashton has cooked up next**—his blissful optimism is his primary motivation (he isn't trying to save the world, he's just hyped for the next bit). **Ashton** (an ash man who used to host *Prank'd*) knows how dangerous the Kilns really are, wants to be left alone, and insists there are no cameras.
- **World Identity (The Ashen Belfry):** An ancient abbey built to keep the Three Kilns asleep—giving every mechanic architectural meaning: **Tarnished Bells** (abbey cooling/alarm bells), **45° Ice Prisms** (frozen skylight/lighthouse mirrors), and **Timber Ice Kickers** (foundry/bell-rigging cargo ramps). Vertical tiers follow heat vs. cold: Furnace Engine (`R05–R07`, `R11`) → Bell Works (`R01–R04`, `R10`) → Above the Smoke Line (`R00`, `R09`).
- **World Structure (One Continuous World):** The player experiences **one continuous Metroidvania world** with distinct named zones (**The Ashen Belfry** → **Clockwork Keep** → **Third Kiln**) and **light backtracking** (1–2 optional Belfry secrets opened by later powers)—NOT disconnected Acts/Chapters. Keep `R09` (`high_spire_overlook`) as the demo endpoint until the first Clockwork Keep room is built.
- **Ashen Belfry Scope:** Focus on **introducing character and mechanics** in 12 distinct multi-screen rooms—not cramming a full RPG/economy into the opening zone.
- **Target Platform:** **Steam (desktop keyboard/mouse + DualSense/Xbox)**. Mobile touch controls in `web/index.html` are intentionally left as-is for now.

## Architecture & Source of Truth
- **`levels/world.ldtk` is authoritative** for room layout, dimensions (`pxWid`/`pxHei`), world map placement (`worldX`/`worldY`), `biome` & `room_kind` metadata (`fieldInstances`), IntGrid tiles, `DoorLink` entities, and entity placements — including floating sightline **`Coin`** arcs and **`PitRespawn`** anchors. Grow future zones in this single world file.
  - All 12 rooms must have **0 overlaps**, and every `DoorLink` must be **strictly orthogonal with an exact `32px` (2-tile) gap** (enforced in `crates/cube-engine/src/tests.rs`).
  - Desktop builds load external assets once at startup (`levels/world.ldtk`, `assets/sprites/*.png`, `sfx/*.wav`, `dialogue/world.json`) and support **`F11` / `Alt+Enter`** borderless Fullscreen toggle, plus dev flags (`--skip-intro`, `--room <key>`, `--x <px>`).
  - Debug builds (`#[cfg(debug_assertions)]`) include **F7 / Shift+F7** room cycling, **F8** Frost Spikes toggle, and **F10** hitbox/velocity/barrier overlay.
- **Module Layout:**
  - `crates/cube-engine/src/lib.rs` is a thin re-export root (`#![forbid(unsafe_code)]`); all **51** unit/integration tests live in `crates/cube-engine/src/tests.rs`.
  - Simulation splits into `game/{mod,persistence,menus,physics,combat,dialogue,player}.rs`.
  - Rendering splits into `render/{mod,hud,map,menus}.rs`, with `png_sheet.rs` providing `blit_bottom_center_transformed` (rotation + squash/stretch) for sprite overrides.
  - Audio splits into `audio.rs` (`MusicTrack`, `Sfx`, `BGM_MASTER_GAIN`, `ChiptuneEngine`), `wav.rs` (PCM `.wav` mixer), and `ym2612.rs` (4-op Genesis FM synth). Desktop MP3 streaming lives in `crates/cube-app/src/music.rs`.
- **Room Identifiers:** Prefer stable `WorldRoom::key` + `CubeGame::room_by_key(&str)` over brittle `usize` room indices (`cur == 3`, `rooms[8]`).
- **Door System:** Rooms load `doors: Vec<DoorLink>` straight from `levels/world.ldtk` (supporting multiple exits per wall with independent `gate_flag`s and explicit `(target_room, spawn_x, spawn_y)`).
- **Dialogue:** **`dialogue/world.json` is the single source of truth** for tablet inscriptions, Cube lines, Ashton scenes, and `scripted_events` (loaded into `DialogueBank` at startup). `world.rs` holds only tablet `(room_key, x, y, flag_bit)` placement anchors. Ashton appears physically in `R00`, `R03`, `R06`, and `R09` (no Codec radio).
- **Saves:** `cube-engine` has **zero external dependencies** and **zero `unsafe` code**. `MetaSave` uses extensible `cube3;` key=value saves with key-based `named_flags: BTreeSet<String>` (`vis:<key>`, `taken:<key>`, `bar:<id>`, `gate:<id>`, `boss:<id>`, `shop:<bit>`) and `music_vol` / `sfx_vol` (`0..=10`, default `10` = 100%). Legacy `cube2` CSV decoding has been removed. `cube-web` enforces a symmetric `MAX_META_BYTES = 16384` on both import and export.
- **Soft-lock rule:** Both ends of `cooling_flue` (`R7 ↔ R8` and `R3 ↔ R8`) stay gated on `Some(1)` until **Kiln Warden** falls and unlocks **Frost Spikes**.

## Core Physics & Visual Rules
- **Controls (3-button + Down dive):** **Jump** (`Cross` / `A` / `Z` — South face button), **Slope Dive-Pump** (hold `Down` in air or on 45° slopes — slopes accelerate automatically, holding `Down` dives/glides), **Single-Curve Run** (accelerates smoothly up to skate speed without double-tap), **Dash / Aimed Launch** (`Square` / `X` / `R1` / `R2` / `L-Click` — West face button; tap = horizontal Ice Tackle, hold = **360° Bullet-Time Aimed Launch** — **core mechanic, unlocked from the start**: freezes The Cube in place with **no auto-fire timer** while enemies/world crawl in slow-mo; fires on release or cancels on `Circle`/`B`), **Frost Spikes** (`Triangle` / `Y` / `L1` / `L2` / `C` — North face button), **Back / Cancel** (`Circle` / `B` — East face button). Gamepad prompts render as a 4-button blank diamond flashing the target side. Flowing out of a grounded Dash or jumping out of one (wavedash) preserves momentum.
- **Key Act I Tuning:**
  - Regular Dash cooldown is **`24` frames (`~0.40s`)**, reset instantly to `0` on **Bell bounces, Prism reflections, Ice Kickers, and enemy air-refreshes**, with a diegetic `20×2px` recharging bar beneath The Cube and a sunglasses glint when ready.
  - **Tarnished Bells** ring & bounce on **every touch** (like Sonic springs / Celeste bumpers — intuitive & forgiving). Chaining 2+ Bells spawns `BELL COMBO xN`; 3+ triggers the **`"YOU REALLY BELLED"`** banner.
  - **Rime Barriers** shatter on touch whenever `spikes_out` is active (within `10px`, no dash required).
  - **Projectile reflection** is gated on `ItemId::MirrorShades` (`mirror_parry`); base Dash cleanly extinguishes enemy embers.
  - **`R00` (`frost_causeway`)** is a joyful **ramp moment**: flush `KickerRight (30, 14)` launches through 1 symmetrical hero `Bell (608, 148)` and 4 mirrored Coins (no lying `"Hold [X] Aim at Bell"` prompt). Aimed Launch is taught cleanly in `R01`/`R10`.
  - **Challenge Room Blueprint (proven in `R11`):** Every true execution challenge should **fail passive hold-Right** (verified by headless physics test) and **require an active input at the Kicker/Bell apex** (e.g., `KickerRight →` open abyss → `Bell` `232px` past the Kicker edge, reachable only via Aim-Launch). Escalate later rooms by adding mandatory `45°` **Prism banks**, double mid-air Aim-Launches, or tighter landing islands—never by nerfing base movement.
- **Aim Preview Parity:** Live physics and `simulate_aim_preview` MUST share pure helpers in `game/physics.rs`:
  - `CubeGame::find_prism_hit` & `CubeGame::reflect_prism` (45° cyan crystalline Prisms, tiles `4`/`5`)
  - `CubeGame::find_solid_wall_x` (pre-step Y leading-edge guard + slope support-block exemption)
  - `CubeGame::find_ice_kicker` / `CubeGame::compute_ice_kicker` (timber-and-brass ski-jump ramps, tiles `6`/`7` — run **before** `resolve_x` and clear ramp lip!)
  - `CubeGame::compute_bell_bounce` (momentum-preserving upward/forward vaults — avoid radial pinball knockback!)
- **Visual Readability:** Keep **Ice Kickers** warm timber/brass with gold chevrons, visually distinct from **cool cyan glassy 45° Prisms**. Doorways leading to a Cryo Font emit drifting cyan mist + a pulsing Font diamond emblem. Keep the web canvas `cursor: none;` so only the engine's custom pixel crosshair renders (no doubled OS cursor).

## Build, Test & Deploy
- **Engine tests (primary check):** `cargo test -p cube-engine --quiet` (51 tests)
  - Note: on headless Linux VMs without `libasound2-dev`, `cargo check --workspace` fails on `alsa-sys` in `cube-app`. That is an environment dependency, not a code error.
- **CI:** `.github/workflows/ci.yml` runs `cargo test -p cube-engine --locked` and builds `cube-app --release` on `ubuntu-latest` and `windows-latest` on pushes/PRs to `main`.
- **Web / GitHub Pages:** `.github/workflows/pages.yml` builds `cube-web` (`wasm32-unknown-unknown`), stages `web/cube_web.wasm` + `web/sfx/*.wav` + `web/music/*.mp3`, and deploys `web/` to the **`gh-pages`** branch (`build_type: legacy`) on pushes to `main`. Audio is hybrid: **streamed looped MP3 BGM** (`music/*.mp3` via `rodio` on desktop / HTML5 Audio on web, both scaled by `BGM_MASTER_GAIN = 0.29` so `100%` slider sits comfortably under SFX), **PCM `.wav` foley SFX** (`sfx/*.wav`), and **YM2612 Genesis FM synth** for pitch-scaled bells, UI clicks, and voice blips. Bump `WASM_URL` query string in `web/index.html` when publishing notable web builds.
- **Do not commit** `target/`, `web/*.wasm`, `web/sfx/`, or `web/music/` (gitignored).
