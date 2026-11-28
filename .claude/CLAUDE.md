# Paw & Claw - Project Context

## Overview
Turn-based tactics game inspired by **Advance Wars**, built with Bevy 0.17 (Rust).

**Art style and setting** inspired by **Root: A Game of Woodland Might and Right** - anthropomorphic woodland creatures in a territorial conflict.

## Factions
5 factions, mirroring Advance Wars structure:
- **Western Frontier** - Cunning survivalists, main protagonist faction (like Orange Star)
- **Northern Realm** - Stalwart defenders (like Blue Moon)
- **Southern Pride** - Mighty beasts (like Green Earth)
- **Eastern Empire** - Disciplined armies (like Yellow Comet)
- **Nether Dominion** - Antagonist faction, subterranean swarm (like Black Hole)

## Tech Stack
- **Engine**: Bevy 0.17
- **Renderer**: wgpu (default, WebGPU-based)
- **Platforms**: Windows, macOS, Linux (Web planned)

## Architecture
- 3D board with 2D billboarded sprites (Advance Wars: Dual Strike style)
- ECS-based game logic
- **Data-driven design** for moddability

## Modding System (Implemented)

The game uses RON files for moddable content. For WASM builds, data is embedded at compile time. For native builds, mods can override data from `mods/` directory.

### Data Files (assets/data/)
- `factions.ron` - 5 factions: names, colors, animals, sprite folders. Factions are cosmetic; every gameplay effect comes from commanders
- `units.ron` - 21 unit types with full stats (`dive_stamina`/`hits_divers` for diving)
- `homeworlds.ron` - five cosmetic environments, palettes and preview/battle colors; maps and saves store `homeworld` independently of the armies
- `terrain.ron` - 17 terrain types with properties (`builds` and `resupplies` list the unit classes a property makes and serves)
- `commanders.ron` - 28 commanders copying the Advance Wars 2 / Dual Strike COs (abilities, CO Power, Super CO Power)
- `damage_tables.ron` - attacker vs defender base damage (missing entry = can't attack)
- `movement_costs.ron` - movement cost per terrain and unit class
- `audio.ron` - sound effects and music by id (files under `assets/audio/`)
- `campaign.ron` - story missions in order: armies and COs, a map drawn as text (or a built-in
  map), objective (`Defeat` or `Survive(days)`), fog/weather, and briefing/day/victory/defeat
  dialogue. A mod's file replaces missions by `key` and appends new ones

### Core Module
- `src/game/modding.rs` - Data structures, loading, validation
- `GameData` resource is the single source of truth for game data. Enums like
  `UnitType`/`Terrain`/`Faction`/`CommanderId` are identifiers only; never add
  hardcoded stats/names to them. Pass `&GameData` to functions that need data.

### Build Targets
- **WASM**: All RON embedded via `include_str!` - single artifact
- **Native**: Embedded defaults + mod override support

### Web build
- `tools/web/build.sh [OUT_DIR]` builds the browser version (WebGL2, profile `web-release`) into
  a static folder: wasm + JS from `wasm-bindgen`, `web/index.html`, runtime assets
- The wasm-bindgen CLI must match the `wasm-bindgen` version in Cargo.lock
  (`cargo install wasm-bindgen-cli --version <it> --locked`); `wasm-opt` shrinks it if installed
- `.github/workflows/pages.yml` builds and publishes it to GitHub Pages on pushes to `main`
- Test locally: `python3 -m http.server -d dist`, then open http://localhost:8000

See `modding.md` for detailed documentation.

### Audio
- `tools/audio/sfx.py` synthesizes every sound effect into `assets/audio/sfx/*.wav`, aiming for
  the Game Boy Advance (sampled-instrument feel, not NES squares): FM bells and brass,
  plucked strings, filtered saws and noise, then an 18 kHz / 8-bit output stage. Re-run it
  after editing a sound
- `game/audio.rs` plays them: send `PlaySfx("id")`, or let it react to game events.
  Menu rows queue their own tick/confirm sounds (`theme::queue_sound`)
- CO music uses original fuller instrumental arrangements: `tools/audio/co_themes.json`
  records all 28 briefs, counterparts, source IDs and loop points; `master_music.py`
  masters 44.1 kHz stereo OGGs at matched loudness without the 8-bit stage.
  See `tools/audio/README.md`. `music.py` still renders army power themes and jingles,
  and refuses to overwrite the new CO files. `audio::choose_music` selects the
  `co_<key>` theme (army fallback for modded COs), loaded on demand and crossfaded
  once the incoming sink is ready. Retired track entities release their handles.

### Saves
- `game/save.rs`: a save is a whole battle (`SaveGame`, versioned; older versions are refused).
  Three manual slots plus an autosave (start of each human turn, after each of their units acts);
  saving only at quiet moments of a human turn (`BattleSnapshot::can_save`)
- Desktop: `saves/save_{auto,1,2,3}.json`. Web: localStorage `paw_and_claw_save_*` (the installed
  home-screen app has its own storage, apart from the browser tab's), so the web build can export
  every slot to one backup file and import it (`pawExportSaves`/`pawImportSaves` in `web/index.html`)
- Loading sets `PendingLoad`; `apply_pending_load` (Battle state) rebuilds the board with the normal
  spawn code and restores the state, then the turn resumes with its Day banner
- UI: `ui/saves.rs` (slot screen, toasts, F5/F9), Continue on the title screen, map menu Options

### Campaign
- `game/campaign.rs`: `CampaignData` (in `GameData`, checked by `validate`), `CampaignProgress`
  (cleared missions and best days, stored as `campaign` with the saves; `PAW_UNLOCK=1` opens
  every mission), `Dialogue` (story lines; while one runs the board is modal and the turn banner,
  so the AI too, waits)
- A mission is an ordinary battle: `BattleMap::mission` holds its key, so it saves and loads
  like any other. `Survive(days)` sets `BattleConfig::holdout` (`VictoryType::Holdout`)
- UI: `ui/campaign.rs` (mission list in place of skirmish setup when `BattleSetupState::campaign`,
  dialogue box); the result screen offers Next mission / Try again / Mission list

### Battles and maps
- Built-in skirmish maps: 24 total, including 15 renamed Advance Wars adaptations.
  Six additional layouts live in `assets/data/maps/classics.ron`, embedded by
  `game/maps/classics.rs`; provenance and terrain changes are in that directory's
  README. Keep existing `MapId` variants stable for saves; display names can change.
- Skirmish: 2-4 armies, each played by a person (hot seat) or the computer, free-for-all or
  2 vs 2 (armies 1 & 3 vs 2 & 4). See the Armies notes in `.claude/rules/game.md`
- The map editor saves maps with the saves (`saves/map_<name>.json`, localStorage on the web);
  `CustomMaps` lists them and setup offers them once every army has an HQ (`map_problem`)

### Sprites
- `assets/sprites/manifest.json` is the source of truth for all generated sprites
  (style, faction palettes, one subject per unit/terrain/portrait)
- `tools/sprites/manifest.py render|check|status|prompts` builds prompts, checks them
  against the game data, and tracks which PNGs exist
- Full workflow: `assets/sprites/README.md`. Art is medieval woodland (no guns/engines)
- `tools/sprites/brand.py MASCOT_PNG` draws the boot art in `assets/sprites/brand/` (the raskell.io
  mascot as a red stamp seal, the cartoon hand and stamp, washi paper); the mascot comes from
  www.raskell.io (`static/raskell-mascot.avif`, converted to PNG)
- The boot screen's wordmark (`brand/wordmark_raskell.png`, `brand/wordmark_studios.png`) is the
  raskell studios label: rendered from the brand kit in raskell-io/context (`brand/`), white, tinted in
  `src/ui/boot.rs`; the letter cuts there come from `raskell-studios-letters.json`

---

## Portability Goal

Keep codebase clean and platform-agnostic. Console (Switch) is a future possibility but not a "flip a switch" workflow - requires porting work under Nintendo's developer program.

**Current focus**: Write portable code now, worry about console later.

See `portability.md` for guidelines.

### Key Principles
1. **Gamepad-first UX** - All gameplay works with controller
2. **Conservative GPU** - Basic 3D, StandardMaterial, billboards
3. **No platform hacks** - Use Bevy's abstractions
4. **Resolution flexible** - UI scales to various screens
