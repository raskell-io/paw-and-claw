# Classic battlefields

Paw & Claw has 24 built-in skirmish maps, including 15 woodland adaptations of
Advance Wars layouts. Select them under **Skirmish → Battlefield**. The three-
and four-army maps also accept fewer armies; unused HQs become neutral outposts.

The names echo their inspirations. Existing `MapId` values stay unchanged so
saved battles and campaign references still resolve. Old saves retain the map
name recorded when they were saved.

## Added layouts

| Paw & Claw | Inspiration | First game / selected layout | Size | Armies |
|---|---|---|---|---|
| Woodland's End | Land's End | AW1 layout | 32 × 27 | 2 |
| Four Creeks | Rivers Four | AW1 layout | 25 × 16 | 3 |
| Long Trail | Long Road | AW2; Dual Strike revision | 15 × 20 | 2 |
| Hourglass Islet | Hourglass Isle | AW2 Versus | 16 × 24 | 2 |
| Treble Rise | Treble Ridge | Dual Strike | 16 × 12 | 4 |
| Final Stand | Final Battle | Dual Strike War Room | 16 × 12 | 4 |

Hourglass Islet gives both armies three workshops. The War Room layouts retain
their asymmetric starting positions and production. They are established
scenario layouts, not a claim of competitive balance under Paw & Claw's rules.
Skirmish uses the selected commanders, teams and rules; it does not recreate
the original War Room opponents, scoring or scripted AI.

Army 1 occupies the original player's position. Long Trail also keeps the two
enemy Outriders at (5, 5) and (13, 10). All other added maps start without units.
In Treble Rise, army 1 starts at the east end and armies 2–4 run west to east
along the other three HQs. Final Stand places army 1 centrally, then the other
armies northwest, northeast and south.

## Terrain adaptation

The catalog in `classics.ron` embeds on both native and web builds. It uses the
same row notation as the earlier imports in `src/game/maps.rs`:

| Advance Wars | Paw & Claw | Symbol |
|---|---|---|
| Plain / wood / mountain | Grass / thicket / boulder | `. T o` |
| Road or bridge | Trail (draws as a bridge over water) | `=` |
| River / sea / shoal / reef | Creek / pond / shore / lily pads | `~ w s r` |
| HQ / base / city | Base / workshop / storehouse | `B F S` |
| Airport / port | Roost / dock | `A P` |

Two deliberate adaptations use existing woodland mechanics:

- **Long Trail:** the silos at (7, 3) and (10, 7) become non-capturable hollow
  stumps (`h`). They provide cover but cannot launch missiles or earn income.
- **Final Stand:** the five communication towers at (6, 3), (8, 3), (9, 9),
  (1, 10) and (14, 10) become outposts (`O`). Their original owners are retained.
  They provide normal outpost income and repairs, without an army attack bonus.
  This increases starting income for armies 2–4 by one outpost each.

Coordinates are zero-based, from the top-left. Terrain, routes, other property
types, ownership and the two predeployed units are retained from the reference
transcriptions. No automatic extra workshops are needed on these six maps.

## Sources and reproducibility

Original game and mode listings: [War Room](https://warswiki.org/wiki/War_Room)
and [Battle Maps](https://warswiki.org/wiki/Battle_Maps). Reference grids and
ownership were decoded from the following Commander Wars map transcriptions,
retrieved 2026-11-20. Each source file's SHA-256 is recorded beside its RON entry;
the Git blob IDs below identify the exact source bytes.

| Layout | Reference file | Git blob |
|---|---|---|
| Land's End | [LAND'S END.map](https://github.com/Robosturm/Commander_Wars/blob/master/maps/war_room_maps/LAND%27S%20END.map) | `030974c05a212502b51bc4f736e268d39de6dcc0` |
| Rivers Four | [RIVERS FOUR.map](https://github.com/Robosturm/Commander_Wars/blob/master/maps/war_room_maps/RIVERS%20FOUR.map) | `c157b4129eb6d59eb0162e7c5453756fe90a02c7` |
| Long Road | [LONG ROAD.map](https://github.com/Robosturm/Commander_Wars/blob/master/maps/war_room_maps/LONG%20ROAD.map) | `0ce5357aa0b31d3b02f07fe1f8b3ff9dfd8d2d2d` |
| Hourglass Isle | [HOURGLASS ISLE.map](https://github.com/Robosturm/Commander_Wars/blob/master/maps/2_player/HOURGLASS%20ISLE.map) | `701e6f4c4fe469d9c5e8504b3c0ab71157bf02d5` |
| Treble Ridge | [Treble Ridge.map](https://github.com/Robosturm/Commander_Wars/blob/master/maps/war_room_maps/Treble%20Ridge.map) | `5f8fc6819d1dbaa6e05387bb62646e49675e4ae6` |
| Final Battle | [Final Battle.map](https://github.com/Robosturm/Commander_Wars/blob/master/maps/war_room_maps/Final%20Battle.map) | `7832655be1b672c6f5468b7f13f411346e75ed66` |

The Dual Strike images on [Long Road](https://warswiki.org/wiki/Long_Road),
[Treble Ridge](https://warswiki.org/wiki/Treble_Ridge) and
[Final Battle](https://warswiki.org/wiki/Final_Battle) provide visual references.
The earlier AW1 revisions of Land's End and Rivers Four differ from their Dual
Strike images: respectively three rather than four airports, and 17 rather than
15 factories. The RON catalog retains the earlier counts.

Only translated layout data is included here; no source engine code, ROM data,
screenshots or original game artwork is bundled. The source games and original
map designs are by Intelligent Systems / Nintendo.

## Earlier layouts, renamed

Their terrain and starting ownership are unchanged by this addition.

| Previous name | Display name |
|---|---|
| Spann Island | Spann Isle |
| Sole Harbor | Sole Haven |
| Pivot Isle | Pivot Island |
| Ridge Island | Ridge Isle |
| Twin Isle | Twin Islets |
| Moji Island | Mossy Island |
| Duo Falls | Duet Falls |
| Toil Ferry | Toil Crossing |
| Point Stormy | Stormy Point |

## Validation

`cargo test game::maps` checks catalog registration, dimensions, ownership,
production for every army, original HQ coordinates and starting property
counts, infantry capture routes, patrol placements, the explicit woodland
adaptations, and remapping to two, three or four selected factions.

`PAW_EXPORT_MAPS=DIR cargo run` exports the actual built-in `MapData` as JSON
without opening a window, including the new maps and their display names.
