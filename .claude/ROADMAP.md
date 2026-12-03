# Paw & Claw - Development Roadmap

## Current State (2026-12-03)

### Core Gameplay ✅
- Turn-based tactics combat
- 5 factions (4 main + Nether antagonist)
- 21 unit types (foot, mounted, air, naval and support)
- 28 commanders with CO powers and Super CO powers
- Fog of war
- Weather system
- AI opponents
- Save/load system
- Six-mission campaign, The Hollow Roads
- 24 built-in maps, including 15 renamed Advance Wars adaptations
- 2-4 armies, free-for-all or teams, with hot-seat play
- Map editor and custom map loading

### Technical ✅
- Bevy 0.17 engine
- 3D board with 2D billboarded sprites
- bevy_egui for UI
- RON-based modding system
- WebGL2 browser build with touch controls and save backups

## Next Work

- Prioritize Skirmish polish and phone playtesting before further Campaign work
  (2026-11-22). Combat must reveal its outcome in the battle animation before
  updating the tiled board; preserve the existing damage formula and luck rules.
  The phone usability, battle drama, match flow and initial fairness pass is implemented;
  see `skirmish-review.md` for verification and remaining playtest limits.
- All 21 unit types now have four authored movement views in every faction:
  420 movement clips plus 85 combat attacks. See `assets/sprites/README.md`.
  The counterattack, CO charging/readiness and fuller commander-music pass is
  complete. The user resumed animations: Militia, Bowmen and Halberdiers now
  have 15 faction-specific hit reactions; Outriders, Chargers, Warbeasts and
  Colossi add twenty more. Hawkbane, Catapults, Trebuchets and Skylances add
  another twenty, completing hits for all eleven ground combat types.
  Hawk Riders, Sky Knights, Bombardiers and Skyferries add twenty aerial hits.
  Caravans, Supply Carts, Rafts, Galleys, Divers and Flagships add thirty more,
  completing all 105 hit reactions. Preserve their impact timing. AI transport
  pickup, delivery, return trips and island capture planning are implemented.
  Phone camera framing, rotation, visible AI following and passenger inspection are
  implemented, as are capture-tile clearance, stronger supply routing and transport
  demand based on useful rides. Portrait browser play, responsive menus, touch order
  previews, undo and ready-power/turn controls are implemented. Six seeded naval
  scenarios replay exactly; foggy Toil Crossing still reaches the 60-day limit with
  late-game congestion. Next: its strategy review, longer human Skirmish playtests,
  and physical iPhone Safari/home-screen checks in both orientations.
- Check the larger imported skirmish maps in normal play, including naval and
  air routes and phone camera navigation. Layout validation alone does not
  establish balance under Paw & Claw's rules.
- After Skirmish is polished, play all six campaign missions through normal
  victories and defeats to assess difficulty, AI behavior and starting funds.
  Scripted screen transitions are a smoke check, not evidence of balance.

---

## Phase 1: Complete Moddability

### Data-Driven Refactor
- [x] Replace hardcoded `Faction::name()` with `GameData` lookups
- [x] Replace hardcoded `UnitType` stats with `GameData` lookups
- [x] Replace hardcoded `Terrain` properties with `GameData` lookups
- [x] Replace hardcoded `Commander` data with `GameData` lookups
- [x] Externalize damage tables to RON
- [x] Externalize movement cost tables to RON

### Map System
- [ ] Move the remaining code-authored skirmish maps into data (six already use RON)
- [ ] Map editor improvements
- [x] Custom map loading

---

## Phase 2: Polish & Content

### Visual Polish
- [x] Unit sprites and faction colors
- [x] Terrain tile sprites
- [x] Five selectable homeworld environments: 68 regional tile atlases and 24 natural features
- [x] All 28 commander portraits
- [x] All 28 commander full-body figures (completed 2026-11-21)
- [x] Parchment UI, faction HUD and studio boot sequence
- [x] GBA tactics menu pass: layered pixel frames, blue ribbons, glove cursor, compact
  title commands, numbered setup tabs and consistent recruitment/save/field menus
- [x] Battle replay scenes, damage effects and animation playback
- [x] Western Militia pilot: four directional walks and sword attack
- [x] Militia in all five factions: 20 directional walks and five battle attacks
- [x] Bowmen and Halberdiers in all five factions: 40 more walks and ten attacks
- [x] Outriders and Chargers in all five factions: 40 mounted walks and ten attacks
- [x] Warbeasts and Colossi in all five factions: 40 heavy walks and ten attacks
- [x] Hawkbane and Catapults in all five factions: 40 walks and ten stone attacks
- [x] Trebuchets and Skylances in all five factions: 40 walks and ten artillery attacks
- [x] Hawk Riders and Sky Knights in all five factions: 40 flight loops and ten aerial attacks
- [x] Complete authored movement roster: all 21 types in all five factions,
  with 420 directional movement clips and 85 attacks for the 17 combat types
- [x] Militia, Bowmen and Halberdiers: 15 hit/recovery clips, impact-gated
  playback, lethal recoil holds and generic fallback for the rest of the roster
- [x] Outriders, Chargers, Warbeasts and Colossi: 20 faction-specific
  hit/recovery clips with attached riders, retained weapons and lethal holds
- [x] Hawkbane, Catapults, Trebuchets and Skylances: 20 faction-specific
  hit/recovery clips with bracing crews, retained loads and secured launchers
- [x] Hawk Riders, Sky Knights, Bombardiers and Skyferries: 20 faction-specific
  hit/recovery clips with retained wings, riders, weapons and passenger baskets
- [x] Caravans, Supply Carts, Rafts, Galleys, Divers and Flagships: 30 hit/recovery
  clips, completing all 105 faction-specific hits with intact cargo and hulls
- [x] Sound effects and commander music
- [x] Fuller original stereo arrangements for all 28 COs, matched loudness,
  verified loops, loading-aware crossfades and released inactive music assets

### Gameplay Refinement
- [x] Initial Skirmish fairness pass: own-army AI fog, commander-aware estimates and movement,
  specialist recruitment, even default opening, side swapping and exact-tie draws
- [x] Terrain-aware AI routes around rivers/headlands, reachable objectives and dock resupply;
  full catalog and extended 60-day land/naval flow checks
- [x] AI transport boarding, amphibious landings and island capture planning
- [x] Capture-tile clearance, useful transport demand and low-supply landing/refueling priorities
- [x] Closer phone camera, rotation scale, fog-safe AI action following and touch priority
- [x] Persistent cargo counts and readable passenger inspection/unload choices
- [ ] Balance pass on all units
- [ ] Balance pass on all commanders
- [x] Additional maps
- [x] Tutorial/campaign mode
- [ ] Campaign difficulty playthrough and tuning

### Quality of Life
- [x] Undo move (before confirming action)
- [x] Quick save/load and autosave
- [x] Battle scene options: Full, Quick, Off
- [x] Short-screen menus, fixed result actions, defeat fades and counterattack cues
- [x] Native Skirmish recruitment, capture/save/resume, HQ victory and rematch checks
- [ ] Accessibility options

---

## Phase 3: Multiplayer (Future)

### Local Multiplayer
- [x] Hot-seat mode, with a handover cover in fog
- [ ] Split-screen consideration

### Online Multiplayer
- [ ] Networking architecture
- [ ] Lobby/matchmaking
- [ ] Replay system

---

## Phase 4: Platform Expansion (Future)

### Web (WASM)
- [x] WebGL2 build target
- [x] Touch controls for mobile browsers
- [x] Phone battle controls: direct End turn, Next unit, Cancel and zoom; larger
  touch targets, sprite-aware selection and safe-area layout
- [x] Quiet opaque edge tabs and sliding command drawers; show full End turn
  only when no units remain ready, while preserving finger-sized targets
- [ ] Verify touch behavior on a physical iPhone in Safari and home-screen mode

### Desktop Distribution
- [ ] Steam release preparation
- [ ] Steam Deck optimization

### Console (Long-term)
- [ ] Nintendo Switch (requires developer program)
- [ ] Gamepad-first UX already in place
- [ ] See `.claude/portability.md`

---

## Technical Debt

### Bevy 0.17 Migration Cleanup
- [x] Replace deprecated `EventReader` with `MessageReader`
- [x] Replace deprecated `add_event` with `add_message`
- [x] Update deprecated egui methods

### Code Quality
- [x] Remove unused code (dead_code warnings)
- [x] Automated game-logic, map, campaign-data and save round-trip checks
- [x] Victory-to-next-mission regression coverage (rout and HQ capture)
- [x] Fresh-mission and replay autosaves, even with an unchanged day and unit count
- [x] Holdout deadline coverage
- [ ] Full save/load UI and campaign replay automation

---

## Non-Goals (Out of Scope)

- Real-time combat (this is turn-based)
- 3D unit models (billboarded sprites are intentional)
- MMO features
- Microtransactions
