# Skirmish review — 2026-11-22

The four requested priorities were phone usability, battle drama, match flow and faction
balance. This pass corrects observable problems while retaining the Advance Wars combat
tables, commander powers and luck rules. Campaign expansion remains deferred.

## Changes

- Phone menus reserve room for footers and notices. Short setup screens use more of their
  height for the active tab. Results keep rematch/title actions visible. Safari's canvas
  reserves the Home indicator inset as well as the notch and tracks dynamic viewport height.
- Counterattacks and first strikes receive a windup cue. Ranged arrival and impact sound
  coincide with damage. A defeated fighter retreats and fades after its HP reaches zero.
  The existing transparent duel over the dimmed board and terrain ground patches remain.
- AI uses its own fog, commander bonuses, secondary weapons and legal movement budget.
  Stale actions replan; hidden blockers stop movement without overlap or free travel.
  Threats count each enemy once per tile. Corrected property scoring and scouting priorities
  prevent armies from camping when opponents are unseen.
- Recruitment considers specialist counters and commander city production. Fresh setup
  starts on Twin Bases; maps disclose uneven opening resources and two-army games offer
  side swapping. Exact day-limit ties are draws, including a usable result screen.

## Verification

- `cargo test --offline -q`: 118 passed, one catalog sweep intentionally ignored.
- `cargo test --offline skirmish_catalog_audit -- --ignored --nocapture`: all 24 built-in
  layouts, each with fog on and off, using all 28 commanders across 48 complete matches.
  Every match included combat. Outcomes: 38 day limits, nine eliminations, one HQ capture.
  Each tick checks positive bounded HP and no overlapping units. These matches use actual
  AI, production, captures, commander powers, upkeep, combat and victory systems; only
  visual travel is completed instantly and battle presentation is off.
- Native screenshot checks: 667×240 and 750×320 phone viewports, plus 1280×720 desktop;
  main-menu scrolling, setup tabs, recruitment with insufficient funds, victory/draw actions,
  counterattack, ranged and defeat scenes. Real touch messages open and dismiss the turn drawer.
- Native input-driven flow: recruit a unit and verify its cost/exhaustion; manual save matches
  autosave. Capture an HQ halfway, save, reload, finish the next turn's capture, reach an HQ
  victory, and choose Play again to return to setup. Verified saved capture progress and logs.
- Local scripts, logs and screenshots: `.sprite-work/skirmish-polish-20261122/` (ignored).

## Limits and next playtest

Physical iPhone Safari and home-screen mode still need device testing. Native phone-size
checks do not prove browser touch behavior. Check scrolling with browser bars visible,
recruitment, battle timing, save/resume and rematch on the deployed version.

The catalog sweep is a flow and legality check, not a controlled win-rate tournament:
commander pairs differ between runs. Equal opening resources do not prove terrain balance.
Most games reached the 30-day cap; longer games, naval routes and human commander matchups
remain the next balance review. No arbitrary unit or commander stat changes were made.

## Western Militia animation pilot — 2026-11-23

- Four eight-frame authored walks follow north/south/east/west movement. Stride
  continues through corners, padded art retains its pixel scale, and stopping restores
  idle. Other roster designs keep their own existing artwork.
- An eight-frame sword attack uses the established windup/contact/recovery clock.
  Hit reaction, defeat fade, damage timing and combat rules retain their existing behavior.
- `cargo test --offline -q`: 119 passed, one catalog sweep ignored. The movement
  regression covers a complete four-corner route, opposing-army handedness, stride phase,
  completion and idle restoration. Fifteen Python sprite-pipeline tests also pass.
- Native build and real keyboard-input moves passed in all four directions, including
  multiple stride frames and the destination action menu. All 422 sprites loaded.
  Phone-sized battle captures check windup, contact and recovery at 750×320.
- Local evidence: `.sprite-work/militia-animation-20261123/` (ignored). Physical iPhone
  playback remains a device playtest; this is one unit's pilot, not full-roster animation.

## Militia across all factions — 2026-11-23

- Added distinct Northern, Southern, Eastern and Nether walking and attack clips:
  all five Militia variants now have four walking directions and one battle attack.
  Other unit types retain their existing idle animation. Northern keeps its axe;
  each faction retains its own character, equipment and team palette.
- Sprite loading preserves even padded canvases from 32–64px. Nether's east
  walk uses 40px; the others use 44px. Verified each generated reference remains
  unchanged and centered with equal padding. No animated frame was recentered or scaled.
- The builder now validates and writes a faction's clip once using its own
  specification. Regression covers two factions with different canvases and frame counts.
- Eastern attack required a reviewed forward-strike keyframe and separate windup
  and recovery interpolations. Rejected candidates hid or clipped the sword. Contact
  remains frame 5 of 8 and recovery returns to the existing idle pose.
- `cargo test --offline -q`: 119 passed, one catalog sweep ignored. Sixteen Python
  sprite-pipeline tests and the manifest check pass; native build succeeds.
- Sixteen real keyboard-input moves (four directions × four added factions) reached
  their intended destinations and action menus. All armies were set to face left
  at rest, checking that authored walking views are not mirrored with the army.
  Four phone-sized battle previews check windup, contact, recovery and counterattack;
  80 screenshots in `.sprite-work/militia-factions-20261123/` (ignored). All 442
  runtime sprites load. Physical iPhone playback still needs device playtesting.

## Bowmen and Halberdiers across all factions — 2026-11-24

- Added 40 directional walks and ten attacks for the ten distinct faction/unit
  designs. Militia, Bowmen and Halberdiers now have authored movement and battle
  attacks throughout the five factions: 75 clips total.
- Bow release, shot sound and projectile launch share the same timing. Release
  is at 0.7s, arrival and HP countdown begin at 0.9s in Full mode. Melee contact
  stays at 0.9s. Regression covers both sides, release, impact and recovery.
- Polearm attacks use 96px frames around unchanged 64px references. The extra
  transparent margin preserves complete blades without enlarging the fighter
  or shifting the ground line. Loader regression accepts valid padded strips
  and rejects odd, oversized or malformed exports. All 40 map references and
  five padded battle references were verified pixel-exact in generated frame 0.
- Reviewed all source clips and recorded prompts, selections, hashes, rejected
  candidates and generation usage in `originals/infantry-animation-generation.json`.
  Selected bow poses hold as needed to synchronize release with projectile flight.
- `cargo test --offline -q`: 121 passed, one catalog sweep ignored. Sixteen Python
  sprite tests, the manifest check and native build pass.
- Forty real keyboard-input moves reached their expected destinations, completed
  their action, and persisted to manual saves. Armies face left at rest to check
  that authored directions remain independent of army mirroring. Ten 750×320
  battle previews cover bow draw/release/flight/impact/recovery and polearm
  windup/contact/recovery/counterattack. All 492 sprites load with zero failures.
  Evidence: 210 screenshots, logs and `native-verification.json` under
  `.sprite-work/infantry-animation-20261124/` (ignored). Physical iPhone Safari
  playback remains a device playtest.

## Outriders and Chargers across all factions — 2026-11-25

- Added forty cardinal walks and ten mounted attacks, bringing authored coverage
  to 125 clips across Militia, Bowmen, Halberdiers, Outriders and Chargers.
  Riders follow their saddles; light mounts trot or bound, armored mounts take
  heavier steps. Eastern's south-facing Outrider was regenerated from a true
  back-view reference to distinguish it clearly from the side view.
- All forty walk references retain pixel-exact centered registration. Ten battle
  references add sixteen transparent pixels around unchanged 64px art, keeping
  complete spears, ears and tails visible without changing the fighter's scale.
  Prompts, selections, hashes and rejected candidates are recorded in
  `originals/mounted-animation-generation.json`.
- Outriders use each faction's actual weapon: bows in four factions, a spear in
  Southern. Optional `projectile_units` faction data affects presentation only;
  direct attack range, damage, ammunition and counterattack rules stay unchanged.
  Each side selects its own effect, including counter-first commander powers.
  Bow launch uses a shot sound, never the siege boom associated with indirect
  wheeled units. Live board damage still waits for the replay to finish.
- `cargo test --offline -q`: 124 passed, one catalog sweep ignored. Three new
  regressions cover cosmetic faction data with old-mod defaults, mixed weapon
  strikes/counter-first ordering, and release/impact audio with private board HP.
  Sixteen Python sprite tests, the manifest check and native build pass.
- Forty real three-tile moves completed in all cardinal directions and persisted
  to manual saves, with armies facing left at rest. Ten 750×320 battle previews
  cover windup, release/contact, flight, recovery, counters and mirroring.
  All 542 sprites load without failures. Evidence: 238 screenshots, logs and
  `native-verification.json` under `.sprite-work/mounted-animation-20261125/`
  (ignored). Physical iPhone Safari playback remains a device playtest.

## Warbeasts and Colossi across all factions — 2026-11-25

- Added forty cardinal walks and ten heavy attacks: 175 authored clips now cover
  seven unit types throughout all five factions. Warbeasts take deliberate
  strides and thrust their lances; Colossi use weight-bearing steps and tusk
  or shoulder attacks, keeping their towers and crew attached.
- All forty 32px walk references remain pixel-exact, centered in 44px canvases
  with six pixels of padding. Ten battle references preserve the original 64px
  art inside 96px canvases. None of the 400 selected frames touches an export
  edge. Northern and Eastern lance attacks were regenerated after the first
  candidates confused the forward point and rear shaft. Prompts, selections,
  hashes and rejections are in `originals/heavy-animation-generation.json`.
- This batch changes artwork and documentation. Existing attack timing, map
  damage reveal, combat rules and stats retain their behavior.
- `cargo test --offline -q`: 124 passed, one catalog sweep ignored. Sixteen
  Python sprite tests, the manifest check and native build pass.
- Forty real three-tile moves completed in all four directions and persisted
  to manual saves, with armies facing left at rest. Ten 750×320 battle previews
  cover eight phases each, including contact, recovery and counterattacks.
  All 592 runtime sprites load without failures; towers, tusks and lances fit
  the phone layout. Evidence: 240 screenshots, logs and
  `native-verification.json` under `.sprite-work/heavy-animation-20261125/`
  (ignored). Physical iPhone Safari playback remains a device playtest.

## Hawkbane and Catapults across all factions — 2026-11-26

- Added forty cardinal walks and ten attacks: 225 authored clips now cover
  nine unit types throughout all five factions. Hawkbane mounts stride with
  their slingers seated; Catapult wheels turn with the walking crew. Slings
  wind up and release, while Catapult arms wind down, snap forward and reset.
- All forty 32px walk references remain centered in padded canvases: 44px
  except Western Hawkbane's 40px east view. Ten battle references preserve
  their original 64px artwork in 96px canvases. None of the 400 selected frames
  touches an export edge. Nether Catapult's east and west loops repeat four
  clean poses, excluding unwanted firing effects from generated candidates.
  Prompts, selections, source hashes and rejections from 141 generations are
  recorded in `originals/ranged-animation-generation.json`.
- Optional unit data selects stone or boulder artwork. Hawkbane launches a
  small stone; Catapult launches a larger stone on a higher arc. Each leaves
  the raised weapon before HP changes on impact. Existing mods without the
  field retain their presentation. Ranges, damage, ammo use, counterattacks
  and the delayed board reveal retain their rules.
- Rust tests: 125 passed, one catalog sweep ignored. Sixteen Python sprite
  tests and the manifest check pass. Combat tests cover slings on either side,
  including counter-first attacks, release/impact sounds and unrevealed board
  HP and ammunition.
- The native build passes. Forty real three-tile moves reached and saved
  their destinations, with armies facing left at rest. Ten 750×320 battle
  previews cover windup, release, flight, impact, recovery, counters and
  mirroring. All 642 runtime sprites load without failures. Evidence: 260
  screenshots, logs and `native-verification.json` under
  `.sprite-work/ranged-animation-20261126/` (ignored). Physical iPhone Safari
  playback remains a device playtest.

## Trebuchets and Skylances across all factions — 2026-11-26

- Added forty cardinal walks and ten attacks. All eleven ground combat unit
  types now have authored movement and attacks in every faction: 275 clips.
  Trebuchet crews walk with their wheeled machines; Skylance mounts stride
  while carrying a seated gunner and saddle-mounted ballista.
- All forty walking references remain pixel-exact in centered 44px canvases.
  The original 64px battle art remains at its native scale inside 96px canvases.
  All 400 selected frames pass edge checks, and each walking loop has at least
  four distinct poses. Provenance, selected indices and rejected candidates
  from 78 jobs / 87 generations are recorded in
  `originals/artillery-animation-generation.json`.
- Trebuchet attacks use separate loaded windup, empty-sling release and
  recovery stages. Initial Skylance attacks that became handheld bows were
  rejected. The final clips preserve mounted launchers, with a corrected
  empty-weapon keyframe for Western. Generated flying ammunition and effects
  are omitted so the engine controls flight and impact.
- Trebuchets use the existing boulder effect. Skylances fire one heavy bolt
  with a steel head and pale fletching on a shallower arc. Both retain their
  3–5-tile range, ammo use and indirect-fire rules. Tests cover the cosmetic
  data fields, preserved ranges and compatibility with older mods.
- Rust tests: 125 passed, one catalog sweep ignored. Sixteen Python sprite
  tests, the manifest check and native build pass. The prior 225 animation
  specifications and all existing sprite PNGs remain unchanged.
- Forty native moves reached their destinations and persisted to manual
  saves: three tiles for Trebuchets and two grass tiles for Skylances, whose
  existing wheeled movement costs apply. Ten 750×320 battle previews cover
  windup, release, flight, impact, recovery, settled HP, outro and mirroring,
  with ground targets for Trebuchets and flying targets for Skylances.
  All 692 runtime sprites load without failures. Evidence: 260 screenshots,
  logs and `native-verification.json` under
  `.sprite-work/artillery-animation-20261126/` (ignored). Physical iPhone
  Safari playback remains a device playtest.

## Hawk Rider and Sky Knight animations (2026-11-26)

- All five factions gain four eight-frame flight loops and an eight-frame
  attack for each unit type: 40 movement clips and ten attacks. The roster now
  has 325 clips across thirteen unit types. Native map and battle references
  retain their 32px and 64px scale inside 44px and 96px animation canvases.
- Flight animates bird wings or bat membranes while riders stay seated and
  equipment stays attached. Eastern loops were regenerated with explicit
  bird-wing instructions after early versions overemphasized moving banners.
  All 400 selected frames pass canvas-edge checks; each flight loop contains
  at least four distinct poses. The initial visible pixels match their
  references; four MiniMax inputs differ only in RGB beneath zero alpha.
- Spear and lance attacks have reviewed anticipation, extension and recovery.
  Clipped lance-tip frames were excluded. Western Hawk Rider uses a separate
  clean bow draw, omitting premature white flashes, then releases before the
  engine projectile reaches its target. Its faction data selects cosmetic
  projectile presentation; attack ranges, damage and targeting are unchanged.
- Bow shots now send one arrow for the single visible archer. Aerial shots
  originate at the rider's bow and use a shallow arc; projectiles aimed at
  flying targets account for their height.
- The generation record, prompts, selections and hashes are in
  `originals/flight-animation-generation.json`: 78 jobs / 88 generations.
  The prior 275 animation specifications and existing PNGs are unchanged.
- Rust tests: 125 passed, one catalog sweep ignored. Sixteen Python sprite
  tests, the manifest check and native build pass. Forty native moves reached
  their three-tile destinations and persisted to manual saves. All 742
  runtime sprites load without failures.
- Ten 750×320 battle previews cover anticipation, contact/release, impact,
  recovery, counterattacks, settled HP and mirroring. Hawk Riders also strike
  ground targets. Six additional projectile cases check Bowmen, Outriders,
  Hawkbane, Skylance and Hawk Rider shots against air and ground targets.
  Evidence: 324 screenshots, logs and `native-verification.json` under
  `.sprite-work/flight-animation-20261126/` (ignored). These are native phone-size
  checks; physical iPhone Safari playback remains a device playtest.

## Bombardier and Skyferry animations (2026-11-26)

- All five factions gain four eight-frame flight loops for each unit and an
  eight-frame Bombardier attack: 40 movement clips and five attacks. All four
  flying unit types now have cardinal flight views. The complete manifest has
  370 clips: 300 movement views and 70 attacks across fifteen unit types.
  Skyferries remain noncombatant transports.
- Birds and bats beat their wings while riders and passenger baskets stay
  attached. Clean Bombardier reference poses remove ammunition that was already
  falling in the original stills; movement never releases a weapon. Those ready
  poses also replace the ten Bombardier map/battle originals and their runtime
  idle sheets. All other existing PNGs and the prior 325 animation definitions
  are unchanged.
- All 360 selected frames pass clipping and reference-registration checks.
  Map art retains its native 32px scale inside 44px canvases; battle art keeps
  its 64px scale inside 96px canvases. References are centered once before
  animation; generated animation frames are never recentered or resized.
- Bombardiers raise their hand, throw, and recover. Packed frame index 4 is
  release at 0.7 seconds in Full mode; the separate projectile arrives at 0.9
  seconds, when HP loss and impact sound begin. Northern drops a stone; the
  other factions drop a clay fire pot. A faction's optional
  `projectile_overrides` selects artwork without changing targeting, range,
  damage, ammunition or counterattack rules. Old mods may omit the field.
- Initial clips that dropped bombs during movement, showed premature flashes,
  or used weak wing motion were replaced. Reviewed frame selections omit the
  remaining early flashes and a clipped projectile. PixelLab's exact editor
  erased 77 isolated projectile/effect pixels from four attack frames; every
  other visible pixel was verified unchanged.
- Provenance, prompts, frame selections, exact edits and hashes are in
  `originals/airlift-animation-generation.json`: 91 generation jobs / 118
  generations, plus two free exact edits. Evidence is under the ignored
  `.sprite-work/airlift-animation-20261126/` directory.
- Validation: 127 Rust tests pass (one catalog sweep ignored), along with all
  16 Python sprite tests, the manifest check and native build. Forty native
  moves reach their expected destinations and persist to manual saves. All
  787 runtime sprites load without failures.
- Ten 750×320 battle previews cover Bombardier windup, release, flight, impact,
  recovery and mirroring, plus each Skyferry defending against a Sky Knight.
  Six existing projectile cases also pass visual review. Five transport
  scenarios board a Militia, fly three tiles, unload, and preserve passenger
  HP/stamina and the empty carrier in manual saves. Evidence: 294 screenshots,
  logs and `native-verification.json`.
- The native script now supports `until action`; action selection waits for
  movement completion instead of assuming a fixed frame count. These are
  native phone-size checks; physical iPhone Safari remains a device playtest.

## Raft and Galley animations (2026-11-26)

- All five factions gain four eight-frame rowing loops for both units and an
  eight-frame Galley attack: 40 movement clips and five attacks. The manifest
  now contains 415 clips: 340 movement views and 75 attacks across seventeen
  unit types. Divers, Flagships and the two ground support types are next.
- Crew pole or row while sails billow and hulls hold together. Each faction
  keeps its original hull, rigging, colors and crew. Map art retains its 32px
  scale inside 44px canvases, and battle art its 64px scale inside 96px canvases.
  All 360 selected frames pass clipping and reference-registration checks.
  The prior 370 animation definitions and every existing PNG are unchanged.
- Galleys throw one harpoon from the forward deck. Release occurs at packed
  frame index 4 (0.7 seconds in Full mode), before impact and HP loss at 0.9
  seconds. Their cosmetic `Bolt` setting preserves adjacent anti-diver and
  anti-air attacks and existing primary/secondary ammunition rules. Rafts
  remain noncombatant transports.
- Naval projectiles now originate at deck height and strike naval hulls;
  Galley harpoons use a shallow arc. A native review caught the original
  raised-weapon origin launching above the sail. Airborne targets retain
  their separate height adjustment.
- Northern's first attack candidate kept holding its spear and was replaced
  with an overarm throw. Western's detached generated harpoon was removed
  with a guarded 19-pixel edit; all other pixels are unchanged. Southern's
  eastward Raft loop omits a frame with a stray wake pixel at the canvas edge.
- Provenance, prompts, frame selections, exact edits and hashes are in
  `originals/naval-animation-generation.json`: 56 generation jobs / 56
  generations, plus one free exact edit. Local evidence is under the ignored
  `.sprite-work/naval-animation-20261126/` directory.
- Validation completed November 27: 127 Rust tests pass (one catalog sweep
  ignored), along with all 16 Python sprite tests, the manifest check and
  native build. Forty three-tile moves reach their expected destinations and
  persist to manual saves. All 832 runtime sprites load without failures.
- Ten 750×320 battle previews cover windup, release, flight, impact, recovery
  and mirroring, plus each Raft defending against a Diver. Five Galley
  anti-air cases and five counterattack cases exercise the deck launch point;
  eight existing projectile cases include Bombardiers and Flagships firing
  on ships. The checks record 342 screenshots, logs and
  `native-verification.json`.
- Every faction's Raft boards a Militia and Ram Riders, rows three tiles and
  unloads both in one action. Manual saves preserve both passengers' HP,
  stamina and ammunition and the empty Raft. One native driver run opened
  Campaign instead of Continue; its retry and the final projectile checks use
  F9 to load the fixture directly. These are native phone-size checks;
  physical iPhone Safari playback remains a device playtest.


## Divers and Flagships (November 27, 2026)

- All five factions gain four eight-frame movement loops and one battle attack
  for each unit: 40 movement clips and ten attacks. The manifest now has 465
  clips: 380 movement views and 85 attacks across nineteen unit types. All
  four naval types are covered; Caravan and Supply Cart movement remain next.
- Divers retain their faction-specific swimming bodies, weapons and clothing;
  Nether's water-shrew rows its covered boat. Flagships retain their hulls,
  cabins, sails and rowing crew. Western swimming corrections preserve the
  green hood; Eastern Flagship corrections keep the pagoda visible instead
  of inventing a large sail over it.
- Divers strike with their held weapon or Southern crocodile jaws at packed
  frame index 4 (0.9 seconds in Full mode). Flagships release a single stone
  at index 4 (0.7 seconds); the engine projectile arrives at 0.9 seconds,
  when HP begins falling. The cosmetic `Boulder` setting preserves indirect
  range, targeting, damage, ammo and counterattack rules.
- Southern, Eastern and Nether Flagship battle idles now show a visible
  foredeck catapult. These three source images and their runtime idle sheets
  are the only pre-existing PNGs changed. Map idles and the prior 415
  animation definitions are unchanged. No generated animation frame is
  resized or recentered; all 400 selected frames pass edge and registration
  checks at their original 32px/64px art scales inside 44px/96px canvases.
- Flash-bearing or hand-throw candidates were replaced or excluded. Three
  free guarded PixelLab edits remove 283 isolated stone pixels from nine
  frames, preserving every other visible pixel. The engine owns the single
  projectile and impact. Western's Diver retains a small water splash during
  its lunge, without a premature hit effect.
- Prompts, generation IDs, selections, exact edits and source hashes are in
  `originals/deepwater-animation-generation.json`: 75 jobs / 91 generations.
  Local evidence is under `.sprite-work/deepwater-animation-20261127/`.
- The native build, all 127 Rust tests (one catalog sweep ignored), all 16
  Python sprite tests and the manifest check pass. All 882 runtime sprites
  load without failures.
- Forty three-tile movement cases reach their intended destinations and
  persist to manual saves. Ten 750×320 battle previews cover windup,
  release, flight, contact, impact, recovery and mirroring. Five Diver
  counters, five shore bombardments and eight existing projectile cases
  complete the battle review.
- Every faction's Diver moves surfaced and submerged, then Dives or Surfaces.
  Ten saved-state checks preserve HP 83 and ammo 4, spend exactly three
  movement stamina (57 to 54), and save the expected submerged/exhausted state.
  Visual checks confirm submerged tint during movement and normal color on
  surfacing. The final checks contain 357 screenshots plus logs and
  `native-verification.json`.
- Two initial native launches reported one failed sprite load: the Northern
  Diver battle visibly substituted a token for an existing Western Galley,
  and a Nether westward movement run logged one failure. Both cases passed
  on explicit rerun without asset changes; the final harness requires all
  882 sprites loaded. Initial failure logs remain in the local evidence.
  These checks use native phone-sized windows; physical iPhone Safari still
  requires device playtesting.


## Caravans and Supply Carts (November 27, 2026)

- All five factions gain four eight-frame movement loops for both support
  units: 40 clips. Four-direction movement now covers all 21 unit types in
  every faction. The manifest contains 505 clips: 420 movement views and
  85 attacks. Caravans and Supply Carts remain noncombatants.
- Caravans keep their faction-specific draft animals (mule, reindeer, zebra,
  water buffalo and aardvark). Quartermasters keep their squirrel, badger,
  warthog, tanuki and naked mole rat designs. Harnesses, cart shafts, cargo,
  canopies and team cloth remain attached through the gait; wheels rotate
  around their axles, and the Northern Caravan keeps its sled runners.
- The Northern quartermaster reference faces west, so its cardinal rotation
  indices account for that rather than treating it as an east-facing source.
  Western Caravan front and rear references were corrected to a vertical
  travel axis after the first candidates read too diagonally. Both corrected
  references received new walking loops.
- All 320 selected frames pass 44px canvas, clear-edge and first-pose
  registration checks, with at least four distinct poses per loop. Native
  32px art keeps six pixels of transparent padding per side. No generated
  animation frame is recentered or resized. All existing PNGs, the prior
  465 animation definitions, combat stats, cargo rules and resupply rules
  are unchanged.
- Prompts, generation IDs, reference overrides, selections and source hashes
  are in `originals/support-animation-generation.json`: 54 generation jobs /
  54 generations. Local evidence is under
  `.sprite-work/support-animation-20261127/`.
- All 127 regular Rust tests, all 16 Python sprite tests and the manifest
  check pass. The regular Rust run leaves the catalog sweep and native I/O
  stress test opt-in; the I/O stress test passes separately.
- Native visual checks exposed the intermittent PNG EOF seen in the prior
  batch. An isolated stress check reproduced a zero-byte read of an intact
  1,622-byte Archer strip (one mismatch in 52,500 concurrent reads). The
  dependency lock now uses `piper` 0.2.5, whose upstream fix addresses bytes
  lost when its writer closes: <https://github.com/smol-rs/piper/pull/31>.
  `native_sprite_reads_preserve_every_byte` is an opt-in native regression
  check (`cargo test native_sprite_reads_preserve_every_byte -- --ignored`).
  After the update, all 52,500 reads match their source bytes. The initial
  failure and reproduction logs remain in the local evidence.
- The native build passes. Final scripted evidence covers 40 three-tile
  moves, ten defending battle previews, ten Caravan boarding/unloading
  cases and five Supply Cart resupply cases (290 screenshots). All final
  runs load 922 sprites with zero failures. Both foot classes retain their
  passenger HP, ammunition and spent stamina; carts refill only adjacent
  friendly ammunition and stamina, leaving HP, enemies and distant allies
  unchanged. The 15 cargo/resupply cases run on the rebuilt I/O fix.
  Battle previews use native phone-sized windows; physical iPhone Safari
  remains a device playtest.

## Combat and CO charging review — 2026-11-28

- User priority: improve the Skirmish experience before more animation work.
  Indirect units must never retaliate, including against another indirect unit
  or under the counter-first power. Combat, forecast and AI now share the same
  adjacent/direct/weapon/ammo/diving eligibility check. AI risk estimates use
  that actual counter damage rather than an attack-stat approximation.
- Initial power thresholds already match AW2: 9000 funds per star, full value
  of displayed HP lost and half the damage dealt. Fixed small-hit truncation:
  dealing 1 HP to a Militia now retains its 50 funds of charge instead of losing
  it. Fractional charge persists across saves; existing saves load with zero
  remainder and keep their whole meter points. Powered and full meters discard
  incoming charge as before.
- Fixed late power fatigue: costs rise by 20% through the ninth use, then
  settle at 2x after ten uses, rather than remaining at 3x. Reference:
  [Xenesis's AW2 CO charging research](https://gamefaqs.gamespot.com/gba/589391-advance-wars-2-black-hole-rising/faqs/24202).
  No arbitrary reduction to the initial power costs was made.
- The HUD visibly labels normal/super readiness and points to Menu; phones no
  longer depend on a hover tooltip to discover a charged power.
- Verification: 138 regular Rust tests pass (three opt-in tests skipped), plus
  the separate 48-match catalog audit. New regressions cover indirect exchanges,
  Counter Break, secondary weapons, fractional charge, power fatigue and old saves.
  Four native runs at 750×320 and 393×750 produced seven screenshots and four
  saves. The siege exchange leaves the attacker at 100 HP/8 ammo and the wounded
  defender at 9 ammo even under Counter Break. Meter remainders survive save/load.
  Evidence: `.sprite-work/experience-20261128/`. Physical iPhone Safari and the
  player's assessment of pacing remain playtest checks.

## Fuller CO soundtrack — 2026-11-28

- Replaced all 28 procedural CO recordings with original instrumental
  arrangements, using each AW2/DS counterpart's broad musical character as the
  brief. The assumed direction is the original handheld soundtracks; the user
  has not yet clarified GBA versus Re-Boot Camp. No original recordings or
  melodies were imported. The 28 briefs, generation IDs, links and repeat regions
  live in `tools/audio/co_themes.json`; rebuilding is documented in
  `tools/audio/README.md`. Legacy sketches remain in `music.py`, whose CLI now
  prevents overwriting the new CO files.
- `master_music.py` extracts the repeat regions, matches loudness, encodes
  44.1 kHz stereo Vorbis without the 8-bit filter, and checks the decoded files.
  All 28 registry IDs have distinct new recordings: 34.15 minutes total,
  39.645–93.974 seconds per loop, 43,107,646 bytes total, largest file 2,133,608
  bytes. No clipping; maximum decoded boundary discontinuity is 0.00653 full
  scale. A short edge taper covers Vorbis transform ringing.
- Themes load on demand. An outgoing track remains audible until the incoming
  player is ready, then both crossfade. Retired players release their asset
  handles rather than accumulating every visited theme across matches.
- Verification: 138 Rust tests pass and the native build is clean. A 750×320
  scripted run exercised CO theme → power theme → enemy CO → returning CO,
  checked retired-track release/reloading, saved the next turn, and reported no
  asset failures. Three screenshots and the log are under
  `.sprite-work/experience-20261128/audio-transition-ai-750x320/`.
  Audio hashes, mastering measurements and roster verification are under
  `.sprite-work/music-20261128/`. These are technical playback checks; the
  musical direction still needs the user's listening and physical-phone feedback.

## Long-match navigation review (November 27, 2026)

- Two focused regressions reproduced stalled movement: a capturer facing a
  river waited instead of taking a distant bridge, and another waited beside
  an unreachable island property instead of heading for a reachable one.
  Both now pass. An empty Galley also follows a channel around a headland
  to its dock instead of heading toward an incompatible nearby land property.
- Strategic movement uses reverse terrain-cost distance fields. Progress
  toward a reachable goal remains useful even when the route initially leads
  away from it, or the goal is far across the map. The fields respect movement
  classes and commander terrain rules; firing destinations respect weapon
  compatibility, minimum range and commander range bonuses. Ships can approach
  a valid offshore firing position without needing a route onto dry land.
- Fields are cached per type and primary-weapon availability within a plan.
  They ignore temporary occupants for long-term routing; actual movement
  retains the existing occupancy, stamina and hidden-blocker rules. Hidden
  troops never become route targets. Unit stats, damage tables, commander
  powers, combat luck and map layouts are unchanged.
- All 133 regular Rust tests pass, plus both opt-in match audits. Focused
  tests cover bridge detours, disconnected islands, dock resupply, terrain
  costs versus forward paths, commander terrain/range bonuses, offshore
  firing positions, incompatible targets and hidden troops.
- The catalog audit runs all 24 layouts with fog on/off and all 28 commanders
  represented. The new long audit runs eight land/coastal/island layouts with
  fog on/off, Dusty on both sides and a 60-day cap. All 64 final matches finish
  with legal HP and no overlapping units. Observed results:

  | Audit | Version | HQ capture | Elimination | Day limit |
  | --- | --- | ---: | ---: | ---: |
  | 48 catalog matches, 30 days | Before | 9 | 2 | 37 |
  | 48 catalog matches, 30 days | After | 11 | 14 | 23 |
  | 16 long matches, 60 days | Before | 2 | 5 | 9 |
  | 16 long matches, 60 days | After | 6 | 7 | 3 |

- These are flow observations with live combat luck, not seeded tournaments
  or human win-rate estimates. Asymmetric map openings remain intentional.
  Both Toil Crossing runs and foggy Sole Haven still reach 60 days. AI transport
  boarding/landings and island capture planning remain the next naval review;
  no balance claim is made for the entire roster or commander catalog.
- Reproduce with `cargo test skirmish_catalog_audit -- --ignored --nocapture`
  and `cargo test skirmish_long_match_audit -- --ignored --nocapture`.
  Local logs and comparisons: `.sprite-work/skirmish-long-match-20261127/`.
- Native build and four route previews pass at 1000×640 and 750×320, with
  eight screenshots and four manual saves. The militia moves from (3,8) to
  (3,5), spending three stamina toward its bridge; the empty Galley moves to
  (3,2), spending six toward the channel. Every run loads all 922 sprites.
  The dev driver now supports `until human`, waiting through AI execution
  and the correct human turn banner before input. Physical iPhone Safari
  remains a device playtest.

## Infantry hit reactions (2026-11-29)

- Militia, Bowmen and Halberdiers now have eight-frame hit/recovery strips
  in every faction: 15 clips, 120 frames. The total is 420 movement clips,
  85 attacks and 15 hit reactions. Runtime loading includes 937 sprites.
- Reactions begin at impact, after projectile flight. Survivors recover
  before a counterattack; lethal hits hold the recoil pose through the
  defeat fade. Zero-damage strikes do not play hurt reactions. Missing or
  malformed optional strips keep the generic reaction. Board damage still
  waits until the battle scene finishes.
- The 96px canvases preserve native 64px art with equal 16px padding.
  Selected frames preserve faction weapons; Eastern Bowmen exclude generated
  sparks, Southern Bowmen exclude firing poses, and Nether Halberdiers use a
  corrected side-facing recoil. Every strip ends on the exact ready reference.
  Sources and frame selections: `assets/sprites/originals/infantry-hit-animation-generation.json`.
- Portrait previews exposed names overlapping HP pips. Narrow battle bars
  now use a name row above the pips and HP number. Landscape bars retain the
  existing single row.
- All 141 regular Rust tests and 17 sprite-pipeline tests pass. Focused cases
  cover impact timing, ranged arrival, reversed strike order, zero damage,
  lethal holds, malformed strips and preserved frame registration. Manifest
  validation and native builds pass.
- Native previews cover all 15 reactions at 750×320 and 393×750, including
  explicit left-facing army configurations. The portrait pass was repeated
  after the bar correction. Full, Quick, Off and skipped real combat all
  resolve retaliation and persist valid outcomes; the skip commits after
  1.41 seconds, before the 3.4-second full replay would finish.
- Evidence: `.sprite-work/hit-animation-20261128/`. These are native phone-size
  checks; physical iPhone Safari remains a device playtest. Other unit types
  still use the generic hit effect until their authored reactions are added.

## Mounted and heavy hit reactions (2026-12-01)

- Outriders, Chargers, Warbeasts and Colossi now have eight-frame hit/recovery
  strips in every faction: 20 clips, 160 frames. The roster now has 420 movement
  clips, 85 attacks and 35 hit reactions, with 957 runtime sprites loading.
- Riders, weapons and fortress platforms remain attached to their mounts.
  The 96px canvases preserve native 64px art with equal 16px padding, without
  per-frame scaling, cropping or recentering. Every strip returns to its exact
  ready reference. Clean recoil poses are reversed for recovery; the corrected
  Nether Warbeast excludes generated weapon flashes. Sources and selections:
  `assets/sprites/originals/mounted-heavy-hit-animation-generation.json`.
- Existing playback is unchanged: recoil begins at impact, survivors recover
  before retaliation, and defeated units hold their recoil through the fade.
  Zero damage does not trigger a hurt reaction; board damage waits for playback.
- All 141 regular Rust tests and 17 sprite-pipeline tests pass. Manifest
  validation and the native build pass. All 20 source/runtime strips have
  eight nonempty frames, transparent borders and an exact ready endpoint.
- Twenty native preview runs cover all five factions, both explicit facings,
  and 750×320 / 393×750 windows. The 400 screenshots cover pre-impact, recoil,
  recovery, retaliation and defeat. Real Outrider (Quick) and Colossus (Full)
  exchanges also complete, retaliate and save valid HP, adding six screenshots.
- Evidence: `.sprite-work/mounted-hit-animation-20261201/`. These are native
  phone-size checks; physical iPhone Safari remains a device playtest. Ranged,
  air, naval and support units remain the next hit-reaction batches. Skirmish
  refinement remains ahead of Campaign work.

## Ranged and siege hit reactions (2026-12-01)

- Hawkbane, Catapults, Trebuchets and Skylances now have eight-frame
  hit/recovery strips in all five factions: 20 clips, 160 frames. All eleven
  ground combat types now have authored hits. Totals are 420 movement clips,
  85 attacks and 55 hits, with 977 runtime sprites loading.
- Crews and mounts brace while retaining their loaded weapons and mechanisms.
  Eleven candidates were regenerated to remove attack-like motion, altered
  launcher designs or generated flashes. Western Catapult uses clean early
  recoil frames; Nether Trebuchet reverses clean late recovery poses. Southern
  Trebuchet retains its unmanned reference. No impact effects are baked into
  the selected strips. Provenance and exact selections:
  `assets/sprites/originals/ranged-siege-hit-animation-generation.json`.
- All strips preserve native 64px scale inside a 96px canvas, with equal 16px
  padding, transparent frame borders and the exact original ready endpoint.
  Existing impact timing, zero-damage suppression, lethal recoil holds and
  delayed board damage are unchanged. This batch changes assets, not rules.
- All 141 regular Rust tests and 17 sprite-pipeline tests pass, along with
  manifest validation and the native build. Twenty native preview runs cover
  every new reaction at 750×320 and 393×750 with both explicit facings: 400
  screenshots spanning pre-impact, recoil, recovery, ready and defeat poses.
- Four real Charger attacks exercise Hawkbane/Trebuchet in Quick mode and
  Catapult/Skylance in Full mode, saving valid outcomes after playback.
  Hawkbane retaliates and spends one ammunition; the three indirect defenders
  do not retaliate, leave the attacker at full HP and retain their ammunition.
  These checks add 12 screenshots, for 412 total.
- Evidence: `.sprite-work/ranged-hit-animation-20261201/`. These are native
  phone-size checks; physical iPhone Safari remains a device playtest. Air,
  naval and support hit reactions remain, with Skirmish ahead of Campaign.

## Aerial hit reactions (2026-12-01)

- Hawk Riders, Sky Knights, Bombardiers and Skyferries now have eight-frame
  hit/recovery strips in all five factions: 20 clips, 160 frames. All eleven
  ground combat types and all four aerial types now have authored hits. Totals
  are 420 movement clips, 85 attacks and 75 hits, with 997 runtime sprites.
- Birds and bats briefly brace while keeping riders, wings, weapons, carried
  ammunition and passenger baskets attached. Northern and Eastern Hawk Rider
  candidates were regenerated to retain their complete spears. Clean recoil
  poses reverse into recovery without added flashes or projectile releases.
  Provenance and selections:
  `assets/sprites/originals/aerial-hit-animation-generation.json`.
- Every strip preserves native 64px scale with equal 16px padding on a 96px
  canvas, transparent frame borders and the exact ready endpoint. Existing
  impact timing, zero-damage suppression, lethal holds and delayed board
  damage are unchanged. Skyferries remain unarmed transports.
- All 141 regular Rust tests and 17 sprite-pipeline tests pass, along with
  manifest validation and the native build. Twenty native preview runs cover
  all five factions, both explicit facings and 750×320 / 393×750 windows:
  400 screenshots spanning pre-impact, recoil, recovery, ready and defeat.
- Five real Hawkbane attacks exercise every aerial type in Quick or Full
  playback. Hawk Riders and Bombardiers counterattack and spend ammunition;
  Sky Knights cannot retaliate against ground units, and Skyferries never
  retaliate. A surviving loaded Skyferry preserves its passenger's type, HP,
  stamina and ammunition exactly. A destroyed Skyferry removes its passenger
  after playback. Saved outcomes pass all assertions, adding 15 screenshots
  for 415 total.
- Evidence: `.sprite-work/air-hit-animation-20261201/`. These are native
  phone-size checks; physical iPhone Safari remains a device playtest. Naval
  and ground-support hit reactions remain, followed by further Skirmish work
  on AI transport boarding and island landings. Campaign remains later.

## Naval and ground-support hit reactions (2026-12-02)

- Caravans, Supply Carts, Rafts, Galleys, Divers and Flagships now have
  eight-frame hit/recovery strips in every faction: 30 clips, 240 frames.
  All 21 unit types now have hits across all five factions. Totals are 420
  movement clips, 85 attacks and 105 hits: 610 animation specifications and
  1,027 runtime sprites. The new runtime strips add 171,920 bytes.
- Twenty-four initial candidates were regenerated after review found added
  effects, splashes or rowing strokes; Western Diver received a second
  correction. Selected poses retain harnesses, cargo, hulls, masts, oars and
  held equipment. Early poses preserve the Northern/Nether Caravans, Northern
  Diver and Southern/Nether Supply Carts. Western Diver uses clean late
  settling poses. All generation IDs and selected frames are recorded in
  `assets/sprites/originals/naval-support-hit-animation-generation.json`.
- The 96px canvases preserve native 64px art with equal 16px padding. All
  thirty strips have eight nonempty frames, transparent borders and an exact
  ready endpoint. Existing impact timing, zero-damage suppression, lethal
  holds and delayed board damage are unchanged. This batch changes assets;
  cargo, resupply, diving, targeting and retaliation rules are unchanged.
- All 141 regular Rust tests and 17 sprite-pipeline tests pass, along with
  manifest validation and the native build.
- Ten native preview runs cover all thirty clips in 750×320 landscape and
  393×750 portrait windows, with opposing explicit army facings between the
  orientations. All 1,027 sprites load without failures. The 180 screenshots
  cover pre-impact, recoil and defeat; naval units use pond platforms and
  ground support uses grass, with each faction's homeworld colors.
- Eight real battles exercise all six new types in Quick or Full playback.
  Galleys and submerged Divers retaliate and spend ammunition; Flagships and
  unarmed support units do not. The surviving Diver stays submerged. A loaded
  Caravan and two-passenger Raft preserve every passenger's type, HP, stamina
  and ammunition when they survive; lethal attacks remove the transport and
  its passengers after playback. Saved outcomes pass all assertions. These
  checks add 24 screenshots, for 204 total.
- Evidence: `.sprite-work/naval-support-hit-animation-20261202/`. These are
  native phone-size checks; physical iPhone Safari remains a device playtest.
  The next Skirmish priority is AI transport boarding and island landings,
  followed by longer map/balance playtests. Campaign remains later.

## AI transport routes and island landings (2026-12-02)

- Caravans, Rafts and Skyferries now coordinate passenger pickups, deliver
  useful troops near reachable objectives, and return for further rides.
  Routes compare walking with the entire ride, including the exhausted
  landing turn. Nearby captures take precedence over boarding. Full carriers,
  other armies' transports and nested loaded transports are excluded.
- Boarding waits for the passenger's walk to finish. Pickup orders reserve
  both units; cargo changes trigger fresh planning. Execution pays real
  terrain/stamina costs, respects fog traps and checks the actual landing
  occupancy. Two passengers land on distinct adjacent passable tiles and
  retain their HP, ammunition and stamina. Low-fuel carriers use supply routes.
- Recruitment considers transport demand at each factory and existing usable
  capacity. Embarked troops count toward army composition. Passenger routes,
  pickup routes and delivery fields are cached for each planning/production
  pass; no new save state, unit stats or combat rules are introduced.
- The catalog sweep exposed a CO reinforcement scheduling race. Power effects
  now resolve before AI planning resumes, so a freshly summoned unit cannot
  overlap a move planned against the earlier board. Unload resolution also
  rejects duplicate, occupied and nonadjacent landing tiles.
- All 151 regular Rust tests pass. Focused real-system fixtures cover all three
  transport types enabling HQ captures, two-passenger Rafts, return trips,
  hidden boarding blockers, a lost carrier, invalid unloads and reinforcements.
  The 48-game catalog sweep passes across all 24 maps and all commanders,
  checking every update for overlapping units and invalid HP.
- The final 16-game, 60-day audit records 492 boarding orders and 338 landing
  orders. Fifteen matches end through HQ capture or elimination; no-fog Toil
  Ferry reaches the day limit. The pre-change observation was 13 decisive
  finishes and three day limits. Luck is unseeded, so these runs demonstrate
  flow and transport use, not comparative win rates or established balance.
  The slowest native headless update in the final run was 65.5 ms; this is
  not an iPhone performance measurement.
- Native rendered checks show a Raft in 750×320 landscape and a Skyferry in
  393×750 portrait boarding, crossing and landing. Eight screenshots and saved
  outcomes confirm the passengers reach the opposite island and leave cargo;
  all 1,027 sprites load without failures. Landing-turn exhaustion is checked
  before handover in the system tests (handover resets the army's action flags).
- Evidence: `.sprite-work/transport-ai-20261202/`. Next: longer human matches
  on the larger naval maps, particularly Toil Ferry, plus physical iPhone
  camera/menu playtesting. Campaign remains later.

## Phone camera and passenger readability (2026-12-02)

- Phones open closer to the action (about 8.5 tiles across in portrait, 12 in
  landscape), with proportional zoom and a full-board overview still available.
  Rotation preserves unit pixel size within the map's zoom bounds, or preserves
  an explicitly chosen overview. Pan limits account for each axis's visible ground.
- The camera follows the actual rendered position of visible AI actions. Fog checks
  cover both the current route tile and logical destination; unseen enemy HQs never
  become turn-start camera targets. Keyboard camera input, dragging and pinching take
  priority for three seconds, renewed while a board touch remains held.
- Cargo counts stay visible alongside HP, even when low-supply icons are cycling.
  Transport inspection lists numbered passengers with portraits, HP, stamina and ammo;
  hidden-HP CO traits still apply. The landscape card avoids the inspected transport,
  keyboard inspection beats a resting pointer, and save toasts remain below action menus.
  Unload choices show the matching passenger number, HP, direction and terrain.
- Validation: 154 regular Rust tests pass (three opt-in audits remain ignored).
  Six native runs captured 50 screenshots at 393×750 and 750×320, including rotation
  in both directions, overview/close zoom, visible and fog-hidden AI orders, held-drag
  priority, two real unloads and the resulting two/one/empty passenger displays.
  Both passengers retained their exact HP, stamina and ammo after unloading. All runs
  loaded 1,027 sprites without failures. Rotation metadata confirms equal zoom/viewport
  height ratios and overview preservation; camera metadata confirms hidden movement
  does not pan and a held manual drag stays in control.
- Evidence: `.sprite-work/phone-camera-cargo-20261202/`. These are native phone-size
  checks, not physical iPhone Safari results. Next: human playtests on larger naval
  maps, the remaining Toil Ferry stalemate and broader touch-menu review. Campaign later.

## Capture traffic and transport supply decisions (2026-12-02)

- Two fresh Toil Crossing traces reached day 60, with idle non-capturers repeatedly
  standing on properties needed by nearby infantry. Ordinary movement now avoids
  those capture tiles; attacking a defender still receives its normal score.
- Low-supply movement now prioritizes a reachable friendly supply route instead of
  balancing it against the enemy HQ's pull. A low-fuel carrier already at a useful
  landing may unload before returning, while its passengers remain exhausted for
  the landing turn. It cannot start another pickup while low on fuel.
- Transport recruitment previously counted every compatible troop as demand, including
  troops already beside their objective. It now counts only troops whose journey
  benefits from a ride from that factory, then checks existing/bought capacity.
- Validation: 157 regular tests pass. New cases cover four escort types clearing
  cities/workshops/HQs, a ferry returning to a friendly roost under HQ pressure, and
  all three carrier types completing a low-fuel landing. The recruitment fixture now
  includes troops already on the destination island who need no ride.
- All 48 catalog games pass the existing per-update occupancy, HP and turn-progress
  checks. The 16-game long audit records 692 boarding orders and 509 landing orders:
  thirteen finish through HQ capture/elimination, while clear Sole Haven, clear
  Stormy Point and foggy Toil Crossing reach the day limit. Clear Toil Crossing ends
  by HQ capture on day 54. This run is not evidence that all stalemates are solved,
  nor a win-rate comparison: combat luck and equal-score order choices are unseeded.
  The slowest update was 55.1 ms during concurrent audits, not an iPhone timing.
- Three completed native runs at 750×320 and 393×750 capture seven screenshots.
  Raft and Skyferry passengers land with their exact HP/stamina/ammo preserved; the
  carrier stays at its landing tile. A caravan clears a neutral workshop and infantry
  completes its capture through normal turns. All 1,027 sprites load without failures.
  An earlier capture fixture correctly ended by HQ capture and was isolated for the
  workshop check. Physical iPhone Safari remains the user's playtest.
- Evidence: `.sprite-work/skirmish-flow-20261202/`. Reproduce the detailed audit with
  `PAW_AUDIT_MAP=ToilFerry PAW_AUDIT_DIR=.sprite-work/toil-audit cargo test skirmish_long_match_audit -- --ignored --nocapture`.
  Omit `PAW_AUDIT_MAP` for all eight maps in both fog modes. Optional evidence includes
  turn-start board snapshots, executed-order traces and final boards. Next: larger
  naval human playtests and broader touch-menu review; Campaign remains later.

## Portrait phones, deliberate orders and replayable naval checks — 2026-12-03

- Browser play no longer puts a rotation overlay over portrait screens. The install
  manifest accepts any orientation; the existing safe-area and dynamic-height canvas
  sizing remains. Cards clamp their content width to the viewport. Intel stacks army
  summaries on narrow screens, and setup shortens its tabs before their labels overlap.
- Recruitment selects a unit before the separate Recruit action. Taller screens show
  its description; roster scrolling leaves Recruit and Close visible. Save, power,
  results and action menus retain reachable bottom controls. Short field drawers scroll.
- Touching a legal move tile or a visible attackable enemy previews the order. Tapping
  that same tile again commits; changing unit/action/tile re-arms it. Camera drags clear
  the armed order. After moving, named attack rows identify targets by tile coordinates.
  Enemy sprite hit areas only include already legal, visible targets.
- Undo stays outside the action list's scroll area. Escape, controller Back and right-click
  use that same undo path, restoring position, movement flags and stamina. Board and menu
  shortcuts no longer race to exhaust or erase the pending unit. Selection cancellation
  has one owner. A direct mouse target attack also correctly exhausts its attacker.
- Ready powers have a field button and a description/Activate screen. Turn controls warn
  about unused troops and ready powers, with Keep playing as the default keyboard choice.
- Combat uses an independently seeded random stream per world. Live play seeds from
  entropy; audit fixtures can specify `PAW_AUDIT_SEED`. AI equal-score movement choices and
  analysis lists use stable spatial ordering. Damage bounds, commander stats and delayed
  board-result publication are unchanged.

Verification: 158 regular tests pass. All 48 catalog cases (24 maps, fog off/on) finish
and include combat, with bounded HP and no overlaps: 15 eliminations, ten HQ captures,
23 day limits. These varied-commander outcomes are flow checks, not balance estimates.
Native checks cover 320×568, 393×750, 750×320 and 667×240; 65 captures include title/setup,
recruitment, saves, commanders/powers, intel, drawers, end-turn warnings, results and
rotation. Real touch events verify preview before movement/attack, exact stamina restoration
on undo, and board HP remaining unchanged during combat. Recruiting spends the expected
funds and exhausts the recruit. Deliberate Super activation heals and persists the power.
All 1,027 sprites load without failure. Physical iPhone Safari remains a device playtest.

Six long naval scenarios (Dusty vs Dusty, two seeds per case) were each run twice.
Every pair produced byte-identical executed-order traces, final boards and summaries:

| Map / fog | Seed 20261203 | Seed 20261204 |
| --- | --- | --- |
| Sole Haven / clear | 60-day limit | Northern HQ capture, day 34 |
| Stormy Point / clear | Northern HQ capture, day 39 | Northern elimination, day 43 |
| Toil Crossing / fog | 60-day limit | 60-day limit |

The day-limit cases still fight on day 60. Toil's two runs record 207/248 boardings and
142/180 landings; late snapshots also show crowded armies and repeated stationary orders.
This makes its late-game strategy/congestion a reproducible next investigation. Neither
these six scenarios nor the catalog sweep establish win rates or map balance.

Evidence and runners: `.sprite-work/phone-experience-20261203/` (ignored). Reproduce one
naval case with `PAW_AUDIT_MAP=ToilFerry PAW_AUDIT_FOG=true PAW_AUDIT_SEED=20261203 PAW_AUDIT_DIR=.sprite-work/toil-seeded cargo test skirmish_long_match_audit -- --ignored --nocapture`.
Use separate evidence directories for replays; compare `orders`, `final` and `summary`
JSON files. Invalid map/fog/seed filters fail explicitly. Campaign expansion stays deferred.
