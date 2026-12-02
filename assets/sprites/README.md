# Sprite Pipeline

How Paw & Claw's sprites are specified, generated, checked and brought into the
game. Follow this whenever sprites are added, regenerated or restyled.

## Overview

```
manifest.json ──render──▶ prompts ──generate (PixelLab)──▶ PNGs ──▶ assets/sprites/... ──▶ game
      ▲                                                                    │
      └──────────────────────── check / status ◀───────────────────────────┘
```

- **`assets/sprites/manifest.json`** is the single source of truth: the shared
  style, the faction palettes, and a short *subject* for every sprite.
- **`tools/sprites/manifest.py`** turns subjects into full prompts, checks the
  manifest against the game data, and reports which sprites exist.
- The game loads PNGs by path. Missing sprites fall back to the colored
  faction tokens, so art can arrive one file at a time.

## Art direction (decided)

- **Medieval woodland.** Redwall/Root feel, with no guns or engines. Advance Wars
  roles map to medieval equivalents: tanks become armored war-beasts with a rider
  (every Advance Wars vehicle that fights is a mounted unit), artillery
  becomes catapults and trebuchets, missiles become ballistae, aircraft become
  birds with riders, ships become rafts, galleys and longships.
- **Anthropomorphic animals**, each faction with its own species and motifs
  (see `factions` in the manifest and `prompts/art-direction.md`).
- **Readable at small size:** a clear silhouette, a 1px dark outline, 3-4 tone
  shading and light from the upper left.
- **Advance Wars Dual Strike spirit on the map.** Every unit has two sprites:
  a small, chunky **map sprite** (32×32, few colors, bold outline) for the board,
  and a detailed **battle sprite** (64×64) for battle scenes. Both come from the
  same subject in the manifest.
- Idle units face **right** in a low top-down view and mirror for their army.
  Authored walking views face north, south, east or west along the map route.

## Scale: the forest floor

The armies are small animals, so the map is the woodland floor at their scale,
not an Advance Wars landscape. Terrain features are **bushes, tufts of tall
grass, pebbles, fallen twigs, stumps, creeks and puddles**, never mountains,
whole forests or castles. A "boulder" is a big pebble, a "thicket" is a bush,
and buildings are burrows, twig towers and acorn granaries. Every feature
prompt carries this through the `features` style in the manifest.

## Roster

The internal ID (left) is stable: it's used in code, saves and file names. The
display name and description live in `assets/data/units.ron` and must match the
manifest (`check` enforces this).

| ID | Name | Role | Eastern | Northern | Western | Southern | Nether |
|---|---|---|---|---|---|---|---|
| scout | Militia | Cheap infantry with a sword (Northern: an axe), captures | tanuki | hedgehog | raccoon | meerkat | mole |
| archer | Bowmen | Unarmored light foot artillery, range 2-3 | red panda | stoat | squirrel | mongoose | shrew |
| shocktrooper | Halberdier | Anti-armor infantry, halberd held level | snow monkey | badger | opossum | hyena | naked mole rat |
| recon | Outrider | Fast scout | fox on sika deer | stoat on hare | coyote on pronghorn | meerkat on cheetah | shrew on ferret |
| ironclad | Charger | Main war-beast | tanuki on boar | stoat on brown bear | armadillo | meerkat on warthog | mole on pangolin |
| juggernaut | Warbeast | Heavy war-beast | water buffalo | elk | bison | rhinoceros | mole on anteater |
| behemoth | Colossus | Strongest ground unit | pagoda tortoise | mammoth fortress | watchtower tortoise | war elephant | giant pangolin tower |
| flak | Hawkbane | Anti-air slinger on a mount | crane on sika deer | hedgehog on reindeer | raccoon on pronghorn | meerkat on zebra | skunk on shrew |
| siege | Catapult | Indirect fire, short | red panda | badger | opossum | hyena | mole rat |
| barrage | Trebuchet | Indirect fire, long | snow monkey | brown bear | coyote | baboon | moles |
| stinger | Skylance | Long-range anti-air | fox | fox | raccoon | meerkat | mole |
| carrier | Caravan | Foot transport | buffalo cart | reindeer sledge | mule wagon | zebra cart | aardvark wagon |
| supplier | Supply Cart | Resupply | tanuki | badger | squirrel | warthog | mole rat |
| ferrier | Skyferry | Air transport | crane | swan | condor | marabou stork | bat with basket |
| skywing | Hawk Rider | Air-to-ground | monkey on kite | stoat on goshawk | raccoon on hawk | meerkat on eagle | shrew on bat |
| raptor | Sky Knight | Air superiority | fox on pheasant | fox on snowy owl | coyote on eagle | lion on eagle | mole on bat |
| talon | Bombardier | Bomber | tanuki on owl | badger on raven | opossum on vulture | hyena on vulture | skunk on bat |
| barge | Raft | Naval transport | bamboo raft | log raft | log raft | reed raft | wooden barge |
| frigate | Galley | Anti-air/anti-diver ship | war junk | longship | keelboat | sun galley | dark wooden galley |
| lurker | Diver | Submerged ambusher | otter | seal | beaver | crocodile | water shrew in covered boat |
| dreadnought | Flagship | Naval bombardment | atakebune | dragon longship | river fort | sun warship | iron-prow wooden warship |

The full subjects live in the manifest. This table is a summary.

## Sprite specs

Everything on the board shares one 32px grid, so a map sprite, a feature and a
tile all have the same pixel size, and one sprite spans one tile.

| Kind | Canvas | View | Background | Path |
|---|---|---|---|---|
| Unit map sprites | 32×32 | low top-down, facing right | transparent | `units/{faction}/{id}.png` |
| Unit battle sprites | 64×64 | side view, facing right | transparent | `battle/{faction}/{id}.png` |
| Terrain tiles | 32×32 | top-down, seamless | opaque | `terrain/tiles/{id}.png` |
| Terrain features | 32×32 | low top-down | transparent | `terrain/features/{id}.png` |
| Commander portraits | 64×64 | head and shoulders | `#4E321C` | `portraits/{id}.png` |
| Commander figures | 80×144 | full body, facing right | transparent | `figures/{id}.png` |

Battle sprites are shown in the battle scenes (`ui/battle_scene.rs`); a unit
without one falls back to its map sprite. Each faction has its own 21 map and
21 battle originals in `originals/{units|battle}/{faction}/`. The builder makes
two-frame idle strips in `units/{faction}/` and `battle/{faction}/`.

The Northern, Southern, Eastern and Nether rosters were completed on
2026-11-21: 166 new originals, retaining the existing Western roster and
Northern axe Militia. They use **Pro Flash**, native 32×32 or 64×64 canvases,
transparent backgrounds and the faction's Militia as the initial style reference
(all "Copy from style image" options on). Southern, Eastern and Nether's
Militia references were derived from Western's established pixel style.
Selected corrections use another approved unit of the same kind as a reference
to keep wide wagons and ships completely inside the canvas.
`originals/{faction}-generation.json` records prompts, source hashes and usage.
These are distinct unit designs with procedural idle frames. Militia, Bowmen,
Halberdiers, Outriders, Chargers, Warbeasts, Colossi, Hawkbane, Catapults,
Trebuchets and Skylances have authored walk and attack clips in all five
factions. Hawk Riders and Sky Knights have four flight loops and an attack
per faction; the other unit types still need theirs.

### PixelLab settings

Each style in the manifest has a `pixellab` block with the settings that
worked, and `prompts` prints them with every prompt.

**Team colors (palette swap).** As in Advance Wars, armies are told apart by
color. `python3 tools/sprites/team_colors.py` builds each army's map and battle
units from its raw originals: the green team cloth is repainted in the army's
color (`factions.ron`), the unit is stood on the ground and given its idle sheet.
Western is recolored too, so all five read the same way. Re-run the builder
after adding or regenerating originals.

For the swap to read well, every roster is drawn with **large, flat team
cloth in one bright pure green**: tabards and cloaks for walkers, saddle
blankets and caparisons for mounts, canvas tops, banners and sails for wagons,
siege engines and boats. Put that in every unit prompt ("wearing a large bright
pure green tabard; the bright green cloth covers most of the body"). Any other
green in a design would be recolored too, so avoid it. Each army's own original
in `originals/{units|battle}/{faction}/{id}.png` takes precedence over the
Western fallback. Rebuild the army with `--factions northern` after adding
reviewed Northern originals; its distinct designs are preserved.

**Buildings** are a woodland army's field camp: command tent (HQ), forge tent
(workshop), lookout on stilts (outpost), supply depot (storehouse), jetty and
boat shed (dock) and perch tower (roost). They're generated with the bush as
the style image and every bit of canvas and flag in bright pure green, kept in
`originals/features/`, and `team_colors.py` builds the neutral grey-and-white
version plus one per army. The game swaps in the owner's version when a
property changes hands, so colored buildings need no pennant.

**Commander portraits** are 64×64 busts in the spirit of Dual Strike's CO
portraits, generated with **Pro Flash** with **Remove background off**: plain
dark brown background, the army's colour on the clothing. Every army uses the
Western anchor, Dusty (`anchors/western-portrait.png`), as the style image, so
all 28 read as one set. Under "Copy from style image", untick **Color
palette** (keep outline, detail and shading) so each army's colours come
through, and end the prompt with "Match the style image's framing and size,
outline, shading and plain dark brown background". Start the description with
"{Name} portrait." so downloads can be told apart. Changing the output size
re-renders the form and clears the description, so pick the size first.

**Commander figures** (`figures/{id}.png`) are the full-body art supported by the
intro, like Advance Wars' standing CO art: 80x144, **Remove background on**,
facing right, made with Pro Flash using the commander's own portrait as the
style image (all "Copy from style image" boxes on, so face and colours match).
Describe the whole outfit and a pose that shows the character, and end with
"Same character as the style image: same face, colours and outfit … No text,
no ground, no shadow". The game mirrors them for the second army.
All **28 figures are present**: the 17 Southern, Eastern and Nether figures
were completed on 2026-11-21, retaining the 11 existing Western and Northern
figures. The current opening sequence still features Western and Northern;
all 28 figures are loaded and available to the UI.

`originals/figures-generation.json` records the new prompts, portrait hashes,
original hashes and actual usage: 120 generations including three rejected
attempts. Dredge, Hivemind and Tusker needed more compact poses to keep their
complete silhouettes inside the canvas. Their corrected `figure_pose` values
are in the manifest so `render` preserves them. The accepted downloads are
kept unchanged in both `originals/figures/` and `figures/`; they need no team
color conversion. Every new figure was compared with its portrait and checked
for transparency, 80×144 dimensions and clear canvas edges.

`manifest.py prompts --kind figures --missing` prints any future missing
figures (the portrait's subject plus `figure_pose` where specified).

Keep every design grounded, like Root or Redwall: practical medieval clothing,
leather, iron and cloth, no magic, glowing effects or bone armour. The Nether
Dominion are burrowing and nocturnal mammals (moles, anteaters, skunks, shrews,
pangolins, aardvarks, naked mole rats, bats), not insects.

**Unit map sprites** use **Create image → Pro → Pro Flash** at 32×32 with the
faction's anchor (`anchors/{faction}-map.png`) as the **style image**, one unit
per call (5 generations, about 40 seconds). Start each description with the
unit's name ("Recon unit. …") so the downloaded files can be told apart, then
"A single tiny map unit sprite … facing right: {subject}. {faction look}. Match
the style image exactly …". Keep the raw download in
`originals/units/{faction}/`, stand ground and naval units on row 30 (fliers
stay as drawn), and make the idle sheet with `idle_frames.py` (`--feet 3` for
walkers, `--feet 0` for boats and fliers, which bob whole). The first sprite,
the Western Scout, was made with Pixen (1 generation, no style image), with:
transparent background, direction East, view Low top-down, Low detail, Black
outline.

Lessons from the first tests:
- **16×16 doesn't work.** The model can't draw a readable creature at that size.
  32×32 still gives chunky pixels at board scale.
- The detailed 64×64 look ("Highly detailed") is great for battle sprites but
  too fine for the map.
- Check the downloaded PNG really is transparent. If it isn't, run
  `python3 tools/sprites/remove_bg.py IN.png OUT.png`, which clears the flat
  background up to the sprite's outline.

### Terrain the Dual Strike way

- **Ground tiles are drawn by code**, not generated:
  `python3 tools/sprites/ground_tiles.py` writes all 17 tiles in a fixed,
  bright palette (meadow, sand, creek, pond, flagstones).
  Generated ground came out far too busy to repeat across a map.
- **Tiles can be strips of variants** (32px columns), and the game picks one per tile:
  - Meadow tiles have 4 variants (plain, clover, flowers, both), picked by position.
  - `log.png` (shown in game as "Trail") is a 16-column atlas indexed by which
    neighbors are trail or a base (1 N, 2 E, 4 S, 8 W), so paths join up. A
    trail tile with no trail neighbors shows the fallen-log sprite instead.
  - `shore.png` is indexed the same way by which sides face water, so the sand
    runs only along the waterline.
- **The board is flat** (land and shore height 4, water 2 in `terrain.ron`),
  and tiles butt together with no grid gaps. Tile sides are shaded darker.
  Height comes from features.
- **Features stand on plain meadow:** every land feature's ground tile is
  ordinary grass, so the sprite alone says what's there. Owned properties
  aren't tinted; their pennant shows the owner.
- **Features match the bush.** The bush (thicket) is drawn by code:
  `python3 tools/sprites/nature_features.py`. Every other feature (pebble,
  log, stump, brambles, tall grass, lookout, granary, burrow-home base) is
  generated with **Create image → Pro → Pro Flash**, with the bush as the
  **style image** (copy palette, outline, detail and shading). That's 5–6
  generations a call, so ask for a sheet: one 128×64 call gave a 4×2 grid of
  objects. The objects don't sit on the grid, and ones at the edge can come
  out clipped, so slice by the gaps between them, fit each into 32×32
  standing on the bottom row, and soften the outline. Keep the raw sheet in
  `assets/sprites/originals/features/`. Code-drawn versions of these looked
  like programmer art next to the bush; Pixen (no style image) drifted in style.
- **Features have no black outlines.** Dual Strike outlines terrain in darker
  shades of the object's own colors, so it stays subtle while units, which keep
  dark outlines, stand out. Generate with "Selective outline", then run
  `python3 tools/sprites/soften_outline.py RAW.png assets/sprites/terrain/features/NAME.png`,
  which recolors any remaining near-black pixels. Keep the raw download in
  `assets/sprites/originals/features/` so the step can be re-tuned.
- **Features don't bring their own ground.** PixelLab draws trees, mountains
  and buildings on a little grass-and-earth platform no matter the prompt or
  view setting (tested: Low top-down, None, Side). Strip it with
  `python3 tools/sprites/strip_ground.py RAW.png OUT.png --cut N --grass-from M`
  (`--preview` prints the rows to choose N and M), then soften the outline.
  Current values: forest `--cut 27 --grass-from 22`, mountain `--cut 24 --grass-from 20`,
  base `--cut 29 --grass-from 22`.
- Forests and mountains stand on plain grass (no separate forest-floor tile),
  so the feature carries the look, as in Dual Strike.
- **Coastlines are autotiled in the game:** each water tile gets sand and foam
  along every side (and corner) that touches land, built once per neighbor
  pattern and cached (`shoreline_texture` in `src/game/map.rs`).

### Unit animation

- A unit image whose width is a whole multiple of its height is a strip of
  square frames. Idle units play in sync: 3 fps at rest, 8 fps when selected.
  Exhausted units keep the slow idle.
- Until real frames exist, `python3 tools/sprites/idle_frames.py IN.png OUT.png`
  makes the classic 2-frame idle: the body bobs one pixel while the feet stay
  planted. Keep the single-frame original in `originals/`.
- Optional `units/{faction}/{id}-walk.png` strips play at 8 fps only while
  moving. Each move starts at frame zero; stopping restores the idle sprite.
  Without a walk strip, movement uses the existing faster idle.
- Directional strips use `{id}-walk-{north|south|east|west}.png` and take
  precedence over the legacy side view. Grid Y maps to world Z: north is
  negative, south positive. Turning changes the view without restarting the
  stride, and authored directions are never mirrored for the opposing army.
  Movement maintains a steady pace through tile boundaries. At rest the
  ordinary idle texture, size and army facing return.
- Directional clips preserve native 32px art with equal padding for the stride,
  tail and weapons. Most Militia frames are 44×44 (six pixels per side); Nether's
  east view is 40×40 (four per side). The renderer supports even canvases from
  32 to 64px and enlarges only the visible quad by canvas/32, preserving world
  size per pixel and the original ground line. Keep that padding; do not crop
  or recenter each frame.
- Optional `battle/{faction}/{id}-attack.png` strips play once per strike,
  including counterattacks. The first half winds up; the middle frame is melee
  contact or ranged release. A bow releases halfway through windup, leaving
  time for the projectile to arrive before HP falls. The second half recovers
  before the idle beat. For eight frames, contact/release is frame 5 (index 4).
  The review board uses `ranged: true` to match this timing. The battle clock
  also controls Quick mode, mirroring and skipping.
- Battle attack canvases may be evenly padded from 64 to 96px. Halberdiers,
  Outriders, Chargers, Warbeasts, Colossi, Hawkbane, Catapults, Trebuchets,
  Skylances, Hawk Riders and Sky Knights use 96px, adding 16 transparent
  pixels around the unchanged 64px reference to keep complete weapons, horns,
  tusks, tails and towers visible through an attack. Rendering preserves the same
  pixel scale, center and footing as idle; do not resize the character to fill
  the larger canvas. Padded references live in `originals/keyframes/battle/`.
- `manifest.json` now contains 610 animation specifications: all 21 unit types
  have four directional movement clips in every faction (420 total), the 17
  combat types have 85 attacks, and all 21 types have 105 hit reactions across
  all five factions. Generation records and selected frame indices live
  in `originals/*-animation-generation.json`.
- Optional `battle/{faction}/{id}-hit.png` strips begin only when damage lands,
  never during windup or projectile flight. Eight frames recoil and recover
  across the 0.6-second impact window. A lethal strike holds frame 4 (index 3)
  through the defeat fade, without returning to a healthy stance. Zero-damage
  blows do not play hurt reactions. Missing or malformed strips retain the
  generic hit effect. Hit canvases use 96px with 16px equal padding around the
  unchanged 64px reference. The first infantry batch covers all five factions;
  `originals/infantry-hit-animation-generation.json` records its provenance.
  Eastern Bowmen use a forward/reverse selection of clean recoil poses to
  exclude generated sparks; Southern Bowmen reverse clean flinch poses and
  exclude late firing frames. Every clip ends on the exact original reference;
  impact effects remain controlled by the game.
- Mounted and heavy hit clips keep the rider attached to the saddle, the
  weapon intact, and fortress platforms attached to the beast. Outriders
  flinch; Chargers and Warbeasts brace; Colossi absorb the blow with a smaller
  head-and-shoulder recoil. The same impact/recovery timing and lethal hold
  apply. All twenty new strips retain native scale, transparent margins and
  the exact ready endpoint. Provenance and frame selections are recorded in
  `originals/mounted-heavy-hit-animation-generation.json`.
- Hawkbane and siege hit clips use bracing mounts and crews, keeping their
  loaded slings, throwing mechanisms and mounted ballistae intact. Southern's
  Trebuchet retains its unmanned reference. Selected frames exclude generated
  flashes, projectile releases and altered weapon designs. Every strip retains
  native scale, transparent margins and the exact ready endpoint. These visual
  reactions do not change combat rules: Hawkbane remains a direct unit;
  Catapults, Trebuchets and Skylances never counterattack. Provenance and frame
  selections: `originals/ranged-siege-hit-animation-generation.json`.
- Aerial hit clips briefly brace and tuck bird or bat wings while retaining
  seated riders, complete weapons, carried ammunition and passenger baskets.
  Northern and Eastern Hawk Riders use corrected clips that keep their entire
  spears visible. Selected frames preserve native scale and transparent margins,
  and finish on the exact ready reference. Skyferries remain unarmed transports;
  hit playback does not alter targeting, cargo or retaliation rules. Provenance
  and selections: `originals/aerial-hit-animation-generation.json`.
- Caravans, Supply Carts, Rafts, Galleys, Divers and Flagships complete the hit
  roster with thirty clips. Draft animals and quartermasters brace while
  retaining their loads; ship crews and sails flex with hulls and oars secured.
  Twenty-four initial candidates were regenerated to remove added effects or
  rowing strokes, with a second correction for Western Diver. Clean early
  poses keep Northern and Nether Caravans, Northern Diver and Southern/Nether
  Supply Carts intact. Western Diver uses late settling poses that exclude the
  generated splashes. Every strip has an exact ready endpoint. These assets
  leave cargo, diving, resupply, targeting and retaliation rules unchanged.
  Provenance: `originals/naval-support-hit-animation-generation.json`.
- Mounted clips keep rider and saddle together, with light trots or bounds for
  Outriders and heavier strides for Chargers. Southern's Outrider thrusts a spear;
  the other four factions shoot a bow. Their `projectile_units` setting in
  `factions.ron` is presentation only: all Outriders keep their direct attack range
  and permit adjacent counterattacks. Each combatant uses its own weapon effect.
- Warbeasts use deliberate hoof or paw strides and lance attacks. Colossi move
  with short weight-bearing steps while their towers and crew stay attached;
  attacks use tusks or head-and-shoulder shoves. Their attack clips stay in
  place because the battle scene supplies the forward lunge. All remain melee
  units with unchanged combat stats and damage timing.
- Hawkbane mounts stride with their slingers seated; Catapult crews walk while
  the wheels turn. These walks use 44px canvases except Western Hawkbane's
  40px east view. Nether Catapult's east and west loops repeat four clean
  footfall poses, excluding generated firing effects. Slings wind up before
  releasing, and Catapult arms wind down, snap forward and reset. Selected
  release frames have empty cups; the engine draws the flying stone. Separate
  wound and released references preserve the mechanism through interpolation.
  `units.ron` selects Stone for Hawkbane and Boulder for Catapult; the latter
  has a larger projectile and higher arc. Attack ranges, damage, ammunition
  and counterattack rules are unchanged.
- Trebuchets roll with their throwing mechanism secured and crew walking
  beside the chassis. Skylance mounts walk with the gunner seated and the
  ballista anchored to the saddle. All forty views use 44px canvases around
  unchanged 32px references. Trebuchet attacks combine reviewed windup,
  empty-sling release and recovery stages. Skylances keep the rigid launcher
  through recoil and reload; Western uses a corrected empty-weapon keyframe.
  Generated loose ammunition, flames, sparks and handheld-bow substitutions
  are excluded from the selected frames. `units.ron` selects Boulder for
  Trebuchet and a single heavy Bolt for Skylance. Both keep their 3–5-tile
  range and existing indirect-fire rules.
- Hawk Riders and Sky Knights use eight-frame wingbeat cycles in all four
  directions. The runtime filenames retain `walk-{direction}` for the shared
  movement loader. Native 32px references are padded to 44px; both bird wings
  or bat membranes stay attached and riders remain seated. Eastern loops use
  explicit bird-wing prompts to avoid animating banners as wings. Battle
  attacks use 96px canvases and reviewed mounted spear/lance thrusts. Western's
  Hawk Rider instead combines a clean bow draw with release and recovery;
  `factions.ron` gives only that Hawk Rider projectile presentation. Its arrow
  releases before impact, while melee full extension coincides with impact.
  Both unit types retain their 1-tile range and existing targeting rules.
  Bow releases draw one arrow per combatant; aerial shots start at the rider's
  bow and follow a shallow arc, with target height respected for flying units.
- Eastern Militia's attack uses an explicitly reviewed strike keyframe, followed by
  separate windup and recovery interpolations. The source pose is preserved in
  `originals/keyframes/battle/eastern/scout-strike.png`. This keeps the complete
  blade visible at contact; the rejected vanishing, upright and clipped-sword
  candidates are documented in the generation record.
- Prepare correctly positioned, green-clothed references with
  `python3 tools/sprites/animations.py prepare /private/tmp/paw-animation-refs`.
  Use PixelLab's **Animate with text (New)** (API `/v2/animate-with-text-v3`),
  transparent background, eight frames and the manifest prompt. This tool
  preserves the first frame and meters generations; it no longer requires a
  paid subscription merely to access it. Check the account balance and live
  cost before generating. See the [official tool guide](https://www.pixellab.ai/docs/tools/animate-with-text-new).
- Review the animation at native size, checking stable feet, body, palette,
  complete weapons, loop closure and the contact frame. Save the untouched
  horizontal strip to
  `originals/animations/{units|battle}/{faction}/{id}-{walk|attack}.png`, then
  run `python3 tools/sprites/animations.py build` (also run by `team_colors.py`).
  This recolors every frame without centering frames individually or reducing
  the strip to a bob. An army with its own static design, such as Northern
  axe Militia, needs its own action strip; it never inherits the sword clip.
  Each faction's explicit specification owns its canvas dimensions and frame
  count; the builder validates and writes each runtime strip only once.
  Directional strips append `-{direction}` before `.png`; their 32×32 rotation
  references live in `originals/directions/units/{faction}/`. PixelLab's
  character V3 exporter prepends a static reference to eight generated frames;
  the walking pilot imports generated indices 1–8 to avoid a pause each loop.
- `python3 tools/sprites/animations.py status` reports generated clips;
  `python3 -m unittest discover -s tools/sprites -p 'test_*.py'` checks the
  frame-preserving builder. Missing or malformed runtime strips fall back
  to the existing idle art.

#### Import and review exports

Import either a horizontal PNG strip or individual PNG frames in playback
order. For example, the eight-frame walk export can be imported with:

```sh
python3 tools/sprites/animations.py import units western scout walk --direction north /path/to/scout-walk-north.png
python3 tools/sprites/review.py /private/tmp/paw-sprite-review.html
```

The importer validates canvas dimensions, frame count and transparency before
writing an original. It refuses to overwrite an existing original unless
`--replace` is supplied, and never updates runtime art by itself. For separate
frames, pass them in explicit playback order (use zero-padded filenames if
using a shell glob). No cropping, scaling or automatic sorting is applied.

Open the generated HTML review board locally. It embeds all portraits and
available figures, puts the campaign's missing commanders first, and offers
faction filters, native-size viewing, left-facing previews and animation
playback/frame scrubbing. Pending clips show a labelled static reference;
imported clips show the actual frames and melee-contact or bow-release timing. This is a
snapshot: rebuild the HTML after importing or promoting art. After reviewing
the original, run `animations.py build` to create the faction-colored runtime
strips, then verify them in a real battle.

## Workflow

### 1. Edit the manifest

Change subjects, styles or palettes in `manifest.json`, then rebuild the
prompts and verify:

```sh
python3 tools/sprites/manifest.py render   # rebuild every "prompt" field
python3 tools/sprites/manifest.py check    # must pass before generating
```

If you rename a unit, change `name`, `symbol` and `description` in both the
manifest and `assets/data/units.ron`. `check` reports any mismatch.

### 2. Lock the style with anchor sprites

Consistency across 210 unit images is the hard part. Before batch work:

1. For each faction, generate one **anchor** unit (Militia is a good choice)
   in both sizes from its prompts. Iterate until it's right.
2. Generate every other sprite for that faction with the anchor as the
   **style reference** (PixelLab's Pro model takes a style image; with Pixen,
   use the anchor as the init image).
3. Keep the approved anchors as `originals/units/{faction}/scout.png` and
   `originals/battle/{faction}/scout.png`. These are the reference paths used
   by the API queue; `anchors/` also contains earlier style experiments.

### 3. Generate

For a faction that currently has recolored placeholders, export its missing
**originals**, rather than relying on runtime-file presence:

```sh
python3 tools/sprites/pixellab_queue.py /private/tmp/paw-northern --roster northern
```

This writes an offline `queue.json`, one Pro Flash request per image, and
`prompts.md` for browser use. It uses that faction's original Militia in each
size as the reference, puts Bowmen first, and skips originals already saved.
Each prompt uses the manifest's animal and faction styling, with green team
cloth for recoloring. For a new faction, add `--anchors` to export just its
two Militia references, using Western's established pixel style. Review and
save those originals before exporting the remaining roster.

Submit through the secure store after checking the live cost and balance:

```sh
secret run PIXELLAB_API_KEY=pixellab-api-key -- python3 tools/sprites/pixellab_client.py /private/tmp/paw-northern --name units-northern-archer
```

The client saves job receipts and downloads to `candidates/`. Repeat the same
command to resume a job; it does not submit it again. After reviewing the first
image, `--all --jobs 3` submits the rest. A request with an uncertain submission
outcome stops for inspection. Keep requests and receipts unchanged; put any
confirmed retry or art correction in a new queue directory.

```sh
python3 tools/sprites/roster_review.py /private/tmp/northern-review.html --faction northern --candidates /private/tmp/paw-northern/candidates
```

This creates a contact sheet and an HTML board with native-size, mirrored and
idle previews in faction colors. Save approved downloads to their queue's
`raw` paths, then run `python3 tools/sprites/team_colors.py --factions northern`
and check the roster and combat in the game. Preserve prompts, reference and
image hashes, and actual generation usage in `originals/{faction}-generation.json`;
keep account download URLs and credentials out of the repository.

Print the prompts you need, with target path and size:

```sh
python3 tools/sprites/manifest.py prompts --faction western --kind units    # map sprites
python3 tools/sprites/manifest.py prompts --faction western --kind battle   # battle sprites
python3 tools/sprites/manifest.py prompts --missing          # only what's still missing
```

In PixelLab: paste the prompt, set the canvas size, attach the faction anchor
as the style reference, generate, and export a transparent PNG to the listed
path. Clean up stray pixels in Aseprite if needed.

For the missing commander figures and Militia pilot, an offline API queue
can be prepared with
`python3 tools/sprites/pixellab_queue.py /private/tmp/paw-pixellab-queue`.
It embeds the portrait/first-frame references in the documented v2 requests
and lists raw and runtime destinations. It does not upload or spend anything.
Read the live balance and price estimate before submitting, inspect the first
figure before batching, and save every completed job's originals and usage.
Credentials belong in the secure store, never in these request files.

For work that must survive a restart, put queues and receipts under the
git-ignored `.sprite-work/` directory instead of `/private/tmp`, which may be
cleared on reboot. The 2026-11-21 commander batch uses
`.sprite-work/commanders-20261121/`: its `jobs/` contains PixelLab MCP receipts,
`candidates/` retains every download, and `review.html` is the final local
review board. Keep submitted requests unchanged and inspect saved job IDs
before retrying. These MCP receipts are separate from the API client's format.

### 4. Review in game

```sh
python3 tools/sprites/manifest.py status -v
PAW_SCRIPT="wait 90; key Enter; wait 30; key Enter; wait 60; shot board; quit" cargo run
```

Judge sprites on the real board at real size (`screenshots/board.png`), not
in the generator. Reject anything that doesn't read at a glance.

### How the game uses sprites

- Sprites load at startup. Native builds only request files that exist.
  "Begin Battle" waits until loading has finished, so every unit and tile
  spawns with whatever art is available.
- **Units:** drawn as camera-facing billboards. Player units face right and
  enemies are mirrored. Units with art lose their letter token and keep an HP
  pip, and stand on a faction-colored ground mark. Without art, a unit stays a
  colored card with a letter token.
- **Tiles:** the texture covers the tile top, and the sides continue it as a
  thin strip. Owned properties are tinted toward their owner's color.
- **Features** (trees, rocks, buildings) appear only when they have a sprite.
  They stand at the back of their tile, and properties fly a pennant in the
  owner's color, which updates on capture.
- **Portraits** replace the commander initial medallions in setup and the HUD.
- Textures use nearest-neighbor sampling, so pixel art stays crisp.

### Testing without real art

```sh
python3 tools/sprites/placeholders.py /tmp/paw-placeholders --factions western,northern
BEVY_ASSET_ROOT=/tmp/paw-placeholders cargo run
```

`BEVY_ASSET_ROOT` points the game at another asset folder, which is also handy
for previewing a batch of new art before copying it into `assets/`.

### 5. Record decisions

When the style changes (palette, view, size, a new faction look), update the
manifest and this README in the same commit so the set can be regenerated.

## Notes

- **Licensing:** check the generator's terms for commercial use and output
  ownership before shipping. Steam requires disclosing AI-generated content.
- **Faction colors:** runtime unit cloth and UI colors come from
  `assets/data/factions.ron`: Western red-orange, Northern blue, Southern
  green, Eastern yellow and Nether dark violet. The green in raw unit art is
  a recoloring mask; fur, armor and other materials keep their own palettes.
- `prompts/` keeps the original art direction and palette notes. The old
  per-unit prompt files were replaced by the manifest.

## Homeworld terrain

Each faction has a home region, independent of the armies fighting there:

| Region | Environment | Example skirmish map |
|---|---|---|
| Western Woodlands | Leafy bushes, moss, pebbles and dirt trails | Woodland |
| Northern Pinewoods | Snowy pine scrub, winter grass and granite | Mountain Pass |
| Southern Savanna | Golden grass, acacia scrub and red sandstone | Twin Bases |
| Eastern Groves | Bamboo, pink blossoms and mossy river stones | Ancient Ruins |
| Nether Hollows | Roots, natural mushrooms, limestone and burrows | The Fortress |

Skirmish setup's **Armies → Homeworld** row cycles the map setting and the five
regions; it works by touch, keyboard and gamepad. The map editor also stores a
homeworld. A battle's environment survives saving and loading. Maps and saves
without this field retain the original Western woodland. `homeworld: Northern`
in `campaign.ron` sets a mission's location; Creekside Stand uses the Northern
pinewoods, while the rest of The Hollow Roads remains in the Western Frontier.

This is an art expansion, with the existing 17 terrain roles and movement,
cover and capture rules. A snowy stream remains water, and a mushroom thicket
provides the same cover as a leafy one. Field-camp buildings retain their
recognizable silhouettes and owner colors in every region.

Western uses the existing tiles and features. The other four regions add
**68 ground atlases and 24 natural feature sprites** under
`terrain/homeworlds/{faction}/{tiles|features}/`. Terrain metadata and preview,
shore and battle-scene colors live in `assets/data/homeworlds.ron`; the sprite
manifest records the same palettes and the feature subjects. `manifest.py check`
checks that these agree, and `status` includes every regional asset.

- Run `python3 tools/sprites/homeworlds.py` to rebuild the deterministic ground
  atlases. These reuse the existing 32px trails, banks and bridges, with snow
  drifts or cavern gravel in place of flowers where appropriate.
- Features are 32×32 transparent Pro Flash images, referenced to the existing
  Western thicket. Copy outline, detail and shading; leave color palette off.
  Each is a distinct regional object at woodland-animal scale.
- Reviewed raw downloads stay in `originals/terrain/{faction}/`. Run
  `python3 tools/sprites/homeworlds.py --features` to rebuild ground and align
  features to the tile floor, preserving their nontransparent pixels.
- `originals/homeworlds-generation.json` records prompts, raw hashes, reference
  hash and usage, including the rejected wide Southern stump. Work receipts
  and the comparison board remain in ignored `.sprite-work/homeworlds-20261122/`.
