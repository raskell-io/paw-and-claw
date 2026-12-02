# Paw & Claw Game Rules

## Project Overview
Turn-based tactics game inspired by Advance Wars, built with Bevy (Rust).
Art style and setting inspired by Root: A Game of Woodland Might and Right.

## Code Organization
```
src/
├── main.rs          # App setup, camera, lighting
├── game/            # Game logic
│   ├── mod.rs       # Plugin registration
│   ├── map.rs       # Terrain, tiles
│   ├── unit.rs      # Unit types, stats
│   ├── faction.rs   # Factions
│   ├── commander.rs # CO abilities
│   ├── combat.rs    # Attack, capture, etc.
│   ├── battle_scene.rs # Battle replays: reports, queue, timing, Full/Quick/Off
│   ├── movement.rs  # Input, pathfinding
│   ├── turn.rs      # Turn management
│   ├── ai.rs        # AI opponents
│   ├── fog.rs       # Fog of war
│   ├── weather.rs   # Weather effects
│   ├── modding.rs   # Data loading
│   ├── audio.rs     # Sound effects: PlaySfx, event-driven sounds, volume settings
│   ├── save.rs      # Save/load: slots + autosave, localStorage on web, backups
│   ├── campaign.rs  # Story missions: data, progress, dialogue
│   └── custom_maps.rs # Maps from the editor, stored with the saves, offered in setup
├── ui/              # egui UI code
│   ├── mod.rs       # Plugin, action menu, hover tracking
│   ├── theme.rs     # Palette, fonts, shared widgets (cards, menu rows, meters)
│   ├── icons.rs     # Pixel-art UI icons (9x9 masks, auto outline)
│   ├── input.rs     # MenuInput: keyboard + gamepad menu navigation
│   ├── boot.rs      # Opening: disclaimers, studio stamp, intro, "Press any button"
│   ├── menu.rs      # Main menu
│   ├── setup.rs     # Skirmish setup (armies: person/computer, teams; commanders; map)
│   ├── campaign.rs  # Campaign mission list and the story dialogue box
│   ├── hud.rs       # Battle HUD, inspect card, unit tokens
│   ├── production.rs# Build menu
│   ├── saves.rs     # Save/load slot screen, save toasts, F5/F9
│   ├── battle_scene.rs # Draws the side-view battle scene
│   ├── map_menu.rs  # AW map menu: units, intel, commanders, options, end turn
│   ├── overlays.rs  # Game over, battle teardown
│   └── editor.rs    # Map editor
└── dev.rs           # PAW_SCRIPT screenshot driver (native, dev only)
```

## Key Types
- `Faction` - Western (main), Northern, Southern, Eastern, Nether (antagonist)
- `UnitType` - Scout, Shocktrooper, Recon, Ironclad, etc.
- `Terrain` - Grass, Thicket, Base, Outpost, etc.
- `CommanderId` - Kira, Tanuki, Grimjaw, etc.

## Mechanics
Rules follow Advance Wars 2 / Dual Strike; check there before inventing a rule.
- Capture removes the unit's displayed HP (1-10) from 20 points; leaving resets it
- Damage: AW2 formula, rounded down; fliers get no terrain stars; weather never changes damage
- Primary weapons (`tables` in damage_tables.ron) use ammo; `secondary` (machine guns) never does
- HQs don't build; workshops/docks/roosts build what `builds` lists in terrain.ron
- Repair 2 HP for 10% of cost per HP at turn start, after income; fliers and boats burn
  `daily_stamina` and are lost at 0
- Units pass through friends, join only if one is wounded, board transports by moving onto them
- Indirect units can't move and fire, and never counterattack, including against
  another indirect or with Counter Break. Combat, forecast and AI share
  `can_counterattack`: adjacent direct weapon, live units, ammo and diving checks.
- CO meter charges by displayed HP funds value lost, half for damage dealt.
  Meter points remain 100 funds for save compatibility; `power_remainder` preserves
  smaller amounts across battles/saves. Older saves default the remainder to zero.
- COs copy AW2/DS COs: always-on abilities + CO Power + Super CO Power (9000 funds
  per star initially, +20% per use through nine uses, then fixed at 2x after ten);
  either power also gives every unit +10 attack and defense
- Fog: forests and lily pads hide units except from neighbours; hidden enemies spring traps
- Diving (AW Sub): units with `dive_stamina` in units.ron get Dive/Surface in the action menu.
  Submerged they burn `dive_stamina` a day, only `hits_divers` units can hit them
  (`GameData::weapon_vs`), and in fog they stay hidden unless an enemy is adjacent
  (`FogOfWar::concealed`)
- Armies: `BattleConfig.armies` (2-4, turn order), each with a faction, `ai` (person or computer)
  and `team`. Use `allied()` for friend/foe (attacks, captures, powers, fog vision), `viewer()`
  for whose eyes the board is seen through, `facing_left()` for art direction. Never assume one
  opponent; `rival()` is only for screens that show a single one
- Day limit (setup, `BattleConfig::day_limit`): after the last day the team holding the most
  properties wins (unit HP breaks a tie), `VictoryType::DayLimit`; an exact team tie is a draw
  (`GameResult::winner == None`). The HUD shows "Day N / limit"
- An army is out when routed or its HQ falls; HQ capture hands its properties to the captor,
  its units leave the field. The battle ends when one team is left
- Hot seat: several people take turns on one device; with fog, `HandOver` covers the board
  before each person's turn, and computer turns show the last person's view
- Maps mark army slots with placeholder factions (`ARMY_SLOTS`: Eastern, Northern, Western,
  Southern); `MapData::with_armies` hands them to the factions playing, unused slots go neutral
- Fresh Skirmishes default to Twin Bases, with equal opening income, muster sites and troop
  value. Setup reports uneven opening resources and offers Swap starting sides for two armies.
  Resource equality is not a claim of terrain or commander balance; preserve asymmetric scenarios
- AI uses `FogOfWar::update_for` with its own army and allied vision. Planning uses expected
  damage with actual commander bonuses; only combat rolls luck. Revalidate each action against
  the current board, replan stale targets, and use the human movement trap rule for hidden blockers.
  Recruitment considers every combat unit a building supports, including specialist counters.
  Long-term movement goals use terrain-cost routes to reachable capture, firing and supply
  positions, cached per unit type and primary-weapon availability during planning. These
  routes use only known targets; ordinary movement still enforces blockers and fog traps.
  `game/ai/tests.rs` contains a real-system match fixture and the opt-in catalog sweep;
  `game/ai/tests/long_matches.rs` adds 60-day land/naval checks with equal commanders
- Non-capturers avoid parking on uncaptured properties so infantry can take them;
  attacks still get their normal scoring. When stamina/ammunition is low and a friendly
  supply route exists, movement follows that route instead of competing HQ/attack goals.
  Low-fuel carriers may unload useful passengers at their current stop before refueling
- AI transports compare walking with pickup, travel and an exhausted landing turn.
  Reserve both units for a rendezvous, board only after walking finishes, and
  replan after cargo changes. Land on distinct adjacent passable tiles; never
  nest loaded transports. Use only the army's visible board for route planning,
  and actual occupancy for final trap/landing checks. Recruit carriers only
  for useful routes with unmet demand; count only passengers who benefit from a ride
  from that factory, not everyone the carrier could hold. Count embarked troops in recruitment.
  Cache passenger, carrier and delivery distances within each planning/production
  pass. CO power effects resolve before planning resumes, including reinforcements.
- Turns end only through `EndTurnRequest` (handled by `turn::pass_turn`): from the map menu
  or the AI. The map menu (`ui/map_menu.rs`, Esc / right click / Start, or confirm on a tile
  with nothing to do) follows AW: Units, Intel, Commanders, powers, Options, End turn. Each turn opens with
  a "Day N" banner (`TurnBanner`), the battle's first with the map/CO intro; while it plays
  the board is modal and the AI waits. Human turns move the cursor to that army's HQ;
  AI camera following respects viewer fog and manual input

## Rendering
- 3D perspective camera looking down at board, over a bright daytime sky (`ClearColor`)
- Bright Advance Wars palette: terrain and sprites are unlit and the camera has
  `Tonemapping::None`, so PNG colors reach the screen as drawn. Keep it that way
  (a tonemapper greys them); brighten art at its source (`tools/sprites/ground_tiles.py`)
- Tiles are flat quads on XZ plane
- Units are 2D sprites billboarded toward camera
- Authored map walks use `units/{faction}/{id}-walk-{north|south|east|west}.png`:
  follow each route segment, preserve stride across corners, never mirror authored
  views. North is negative world Z. At rest restore idle art and army facing.
  Native 32px or evenly padded square frames up to 64px are supported; only the
  visible body scales to compensate for padding. All eleven ground combat
  unit types have their own four-direction walks and battle attacks in every
  faction. All four flying unit types have four flight views in every faction;
  Hawk Riders, Sky Knights and Bombardiers also have battle attacks. Skyferries
  remain noncombatant transports. Flying movement uses the same `walk` path convention;
  animate the bird or bat wings, keep riders seated and banners attached.
  Rafts and Galleys also have four rowing views in every faction, with crew
  strokes and moving oars; keep their hulls and rigging together. Rafts remain
  noncombatant transports. Galleys throw a harpoon from the forward deck,
  using `Bolt` artwork on a shallow arc against divers and flying targets.
  Divers and Flagships complete the naval movement roster in every faction:
  Divers swim (or row their covered Nether boat), while Flagship crew row
  beneath their own sails and cabins. Divers strike with their held weapon
  or crocodile jaws; Flagship deck catapults launch one `Boulder` on a high arc.
  Dive/Surface tint and state remain independent of movement animation.
  Caravans and Supply Carts complete four-direction movement for all 21 unit
  types in all five factions. Keep draft animals, quartermasters, harnesses,
  shafts, wheels and cargo connected throughout the gait; the Northern
  Caravan keeps its sled runners. Both support units remain noncombatants,
  with their existing cargo and resupply rules and battle idle art.
  Heavy beasts keep crew seated and towers attached through their strides and contact poses.
  Battle attacks support evenly padded 64–96px canvases, preserving the original
  64px pixel scale and center. Frame 5 of 8 is melee contact or ranged release;
  ranged weapons release halfway through windup, before projectile impact and HP loss.
  `factions.ron`'s optional `projectile_units` gives a direct unit a cosmetic bow
  shot (Outriders except Southern's spear, and Western's Hawk Rider). Resolve this per combatant, including
  counters and first strikes; it never changes range, damage or counterattack rules.
  A unit's optional `projectile` selects Arrow, Bolt, Stone, Boulder or Firepot artwork
  and release timing. Hawkbane throws one small stone; Catapults and Trebuchets
  launch a larger stone on a higher arc. Skylances fire one heavy bolt from
  a saddle-mounted ballista. Keep this outside combat stats and preserve the
  omitted-field defaults for old mods.
  Faction `projectile_overrides` takes precedence over unit artwork. Northern
  Bombardiers drop stones; the other four drop clay fire pots. Drops descend
  from the lowered hand, with a whoosh on release and a hit or boom on impact.
  Clean Bombardier ready and movement poses contain no falling ammunition;
  generated projectiles and premature impact flashes stay out of attack strips.
  Each bow release draws one arrow. Projectile origins account for a flying
  rider's bow height or a sailor's deck height. Flight endpoints account for
  airborne targets and naval hulls; naval shots must not originate at the sail.
- Grid coordinates: (x, y) maps to world (x, 0, z)

## Input
- Mouse for selection and commands; the mouse takes the cursor only when it
  actually moves, so a resting pointer never overrides keys. With a unit
  selected, hovering a reachable tile draws the route there (cheapest route
  when the pointer jumps) and clicking moves; picking uses the tile-top plane
- Arrows/WASD move the grid cursor; the camera follows a key-driven cursor,
  keeping `SCROLL_LOOKAHEAD` tiles of map visible beyond it (`keep_cursor_in_view`)
- Zoom (Q/E, wheel) is proportional and limited per map/window by `fit_camera_to_map`:
  fully out frames the whole board; fully in shows about seven tiles across on phones
  or `ZOOM_IN_TILES` on desktop. Phones open at about 8.5 tiles in portrait or 12 in
  landscape. Rotation preserves logical pixel size within the zoom limits, or keeps
  a deliberately chosen full overview. Pan bounds use the visible ground span on each axis
- Visible AI actions smoothly pull the camera inside a central viewing area. Both the
  rendered route tile and destination must be visible to the viewer (allies are exempt).
  AI turns never jump to an unseen HQ or follow the stale human cursor. Direct camera
  input pauses following for three seconds; a held board touch keeps it paused
- Touch (`game/touch.rs`): a finger down hovers, lifting it without dragging is a tap (a left
  click), one-finger drag pans, pinch zooms; touches starting on egui panels belong to egui.
  Board picking reads `BoardPointer` (mouse or finger), never the window cursor directly.
  Opaque pixel-framed edge tabs (`ui/battle_controls.rs`) reveal Menu/zoom and Next unit/End turn
  drawers. The turn drawer warns about ready units before ending; with none ready, a direct
  End turn button appears. Cancel appears only with a selected unit. `BattleDock` is modal;
  outside taps dismiss without acting on the board. Touch selection prefers a
  nearby ready unit's visible sprite; exact empty workshop taps and movement destinations
  keep their tile. Next unit sends `SelectUnitRequest` through the normal selection path
- All gameplay should work with gamepad (portability goal)

## UI Guidelines
- HUD: one fixed 176x54 logical-pixel army panel (48px CO portrait, stars, funds, day,
  exceptional weather badge) for the army whose turn it is, in the top corner away
  from the cursor. The tile/unit box uses the opaque `hud_card`.
- Loaded transports always show a cargo-count badge alongside HP; other status icons
  cycle above it. Their inspect card lists numbered passenger portraits, HP, stamina
  and ammunition without requiring hover, respecting hidden-HP commander traits.
  Landscape transport inspection sits opposite the inspected unit and above the controls.
  Keyboard cursor inspection takes priority over a resting pointer. Unload rows use the
  same passenger numbering plus HP, landing direction and terrain; save notices sit below menus
- Interface text uses Pixel Operator (CC0); keep Alegreya for the title mark.
  Menus follow the user's GBA Advance Wars / Fire Emblem direction: stepped blue-and-ivory
  double frames, hard shadows, opaque parchment, blue title ribbons, gold focus bars and an
  original pixel glove cursor. `theme::MenuFrame` owns layout-preserving frame painting;
  `row_background`, `selection_cursor` and `row_text` keep custom rows consistent.
  The main menu separates its command list from contextual help on landscape screens;
  numbered setup tabs and faction portrait frames carry the same design into Skirmish.
  See `.claude/ui-style.md` for the visual review and implementation notes
- Icons come from `ui/icons.rs` (`menu_item_icon`, `heading_icon`, `icons::icon`); the UI font
  lacks most symbol glyphs, so don't use Unicode symbols as icons
- The UI scales with the window (`ui::UiScale`, down to 0.72 on a phone in landscape), so
  layouts are designed for 1280x720 points and must still fit ~1100x540. Screen positions
  from the 3D camera (logical pixels) divide by `UiScale` before drawing in egui.
  Try other screens with `PAW_WINDOW=844x390 cargo run` (desktop only)
- Phone targets compensate for that scale: `theme::target_height` keeps action rows at
  least 44 logical pixels, battle controls at 48. Use `theme::screen_pixels` for screen-sized
  controls, not Retina physical pixels. Narrow setup screens use tabs; scroll menus keep
  Back/Close visible. Scroll to a selection only after keyboard navigation, never each frame
- Short phone layouts reserve footer space before sizing scroll areas, including notices.
  Results scroll their statistics separately from rematch/title buttons. The web canvas uses
  dynamic viewport height and both top and bottom safe-area insets
- Commander art: portraits (`sprites/portraits`) everywhere, full-body figures (`sprites/figures`,
  `PortraitTextures::figure`) in the intro; both face right and are mirrored for the second army
- The title/menu backdrop is a live skirmish diorama (`game/diorama.rs`) on Spann Island under a
  circling camera; it borrows the battle resources while the menu is up and clears them on exit
- The game opens with `BootSequence` (states/mod.rs): disclaimers, the raskell.io stamp, the
  animated intro (synced to the `intro` song's beats), the title slam, "Press any button", then
  the main menu. Any button skips a stage. Dev scripts start at the menu; `PAW_BOOT=1` keeps it
- Build every screen from `ui/theme.rs` (parchment cards, `menu_item`, `key_hint`, `meter`);
  don't hardcode colors or use stock egui windows
- Menus must work with `MenuInput` (keyboard + gamepad), not just the mouse; use
  `theme::pointer_selects` so a resting mouse doesn't steal keyboard focus
- A screen opened by a keypress must ignore input on its first frame
- Modals set `ModalOpen` (via `update_modal_state`) so the board ignores their input
- Battle scenes (`game/battle_scene.rs` runs them, `ui/battle_scene.rs` draws them): combat
  rolls once on copies and reveals HP during the strikes. Live HP/ammo, casualties, power
  charge and damage earnings apply only when the scene ends or is skipped; Off applies them
  immediately. Attack requests queue and scenes play after the attacker's walk; the board,
  AI, turn changes and saving wait while `BattleScene::busy()`. Full/Quick/Off in map menu Options
  (`DisplaySettings`, saved); any button skips. Units use their 64x64 battle sprites.
  Presentation follows the user's Fire Emblem preference: one visible combatant per board
  unit, with a transparent backdrop over the dimmed board and a small terrain patch for each
  side. HP changes the bar, never the number of figures. The patch uses that unit's
  destination tile and the map's
  homeworld palette; keep large scenery and repeated squad figures out of the scene.
  Melee motion, ranged arrival, contact sparks and impact sounds land when HP starts falling.
  Counter/first-strike captions appear during their windup; defeated fighters retreat and fade
  only after HP reaches zero. Board HUD
  and save notifications stay hidden during the duel
- Saves: open `saves::SaveMenu` (never write save files from UI code); anything new that a battle
  needs to resume belongs in `SaveGame` (bump `SaveGame::VERSION` if old saves can't carry it)
- Everything spawned for a battle gets `BattleEntity` (required by `Unit`, `Tile`, ...)
  so `overlays::reset_battle` can tear it down

## Screenshots
Drive the real game and capture screens with the dev script, e.g.:
`PAW_SCRIPT="wait 90; key Enter; wait 30; shot setup; quit" cargo run`
Steps: wait N, until menu|setup|board|turn|action (turn = banner done, input live;
action = movement finished and the unit's action menu is ready), touch down|move|up X Y,
key NAME, hold NAME N, click X Y, window W H, unit X Y FIELD VALUE, charge, co KEY, move X Y,
shot NAME, gameover win|lose|draw, quit. Use `until action` before choosing a unit's
post-move action: fixed frame waits vary with render speed.
`battle TERRAIN TERRAIN HOMEWORLD [SECONDS] [hit|counter|defeat|ranged] [ATTACKER DEFENDER]` previews a battle using terrain
asset keys and the homeworld faction folder. It changes no live units or combat results.
Wait 15 frames before the first preview screenshot to let the egui area's opening fade finish.
Output goes to `screenshots/`, which is gitignored. Captures land a few frames after
`shot`, so wait before sending the next input. Each shot also writes JSON camera/cursor/turn
metadata. `window W H` resizes the native window for orientation checks.
`PAW_BARE=1` hides the title screen's UI, leaving only the diorama (website hero shots):
`PAW_BARE=1 PAW_SCRIPT="until menu; wait 90; shot diorama; quit" cargo run`
