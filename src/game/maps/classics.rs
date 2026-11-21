//! Embedded woodland adaptations of classic skirmish layouts.
//! Provenance and deliberate terrain changes live in assets/data/maps/README.md.

use std::sync::LazyLock;

use serde::Deserialize;

use super::{map_from_rows, MapData, MapId, UnitType, ARMY_SLOTS};

#[derive(Deserialize)]
struct ClassicMap {
    id: MapId,
    name: String,
    description: String,
    rows: Vec<String>,
    /// Coordinates owned by each army, in turn order. Unlisted sites are neutral.
    owners: Vec<Vec<(i32, i32)>>,
    /// (one-based army slot, unit type, x, y)
    #[serde(default)]
    units: Vec<(usize, UnitType, i32, i32)>,
}

static MAPS: LazyLock<Vec<ClassicMap>> = LazyLock::new(|| {
    ron::from_str(include_str!("../../../assets/data/maps/classics.ron"))
        .expect("embedded classic maps must be valid RON")
});

fn definition(id: MapId) -> &'static ClassicMap {
    MAPS.iter()
        .find(|map| map.id == id)
        .expect("classic map must be in the catalog")
}

pub(super) fn name(id: MapId) -> &'static str {
    &definition(id).name
}

pub(super) fn build(id: MapId) -> MapData {
    let definition = definition(id);
    let rows: Vec<&str> = definition.rows.iter().map(String::as_str).collect();
    let mut map = map_from_rows(&definition.name, &rows);
    map.description.clone_from(&definition.description);
    assert!((2..=ARMY_SLOTS.len()).contains(&definition.owners.len()));
    for (slot, properties) in definition.owners.iter().enumerate() {
        for &(x, y) in properties {
            map.add_property(x, y, ARMY_SLOTS[slot]);
        }
    }
    for &(slot, unit, x, y) in &definition.units {
        assert!((1..=definition.owners.len()).contains(&slot));
        map.add_unit(unit, ARMY_SLOTS[slot - 1], x, y);
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{get_builtin_map, map_problem, Faction, GameData, Terrain, UnitClass};
    use std::collections::{HashSet, VecDeque};

    #[test]
    fn every_catalog_entry_is_selectable_once() {
        let ids = MapId::all_builtin();
        for entry in MAPS.iter() {
            assert_eq!(MAPS.iter().filter(|map| map.id == entry.id).count(), 1);
            assert_eq!(ids.iter().filter(|&&id| id == entry.id).count(), 1);
        }
    }

    #[test]
    fn imports_preserve_sizes_hqs_and_starting_economies() {
        // Reference counts from the source layouts; property totals include HQs.
        for (id, size, hqs, properties, workshops) in [
            (
                MapId::LandsEnd,
                (32, 27),
                vec![(26, 18), (26, 5)],
                vec![8, 14],
                vec![4, 5],
            ),
            (
                MapId::RiversFour,
                (25, 16),
                vec![(1, 7), (22, 2), (22, 14)],
                vec![7, 10, 11],
                vec![4, 4, 4],
            ),
            (
                MapId::LongRoad,
                (15, 20),
                vec![(2, 1), (13, 18)],
                vec![5, 6],
                vec![2, 3],
            ),
            (
                MapId::HourglassIsle,
                (16, 24),
                vec![(8, 2), (7, 21)],
                vec![4, 4],
                vec![3, 3],
            ),
            (
                MapId::TrebleRidge,
                (16, 12),
                vec![(13, 11), (0, 11), (4, 11), (8, 11)],
                vec![3, 2, 2, 2],
                vec![2, 1, 1, 1],
            ),
            (
                MapId::FinalBattle,
                (16, 12),
                vec![(7, 5), (4, 0), (11, 0), (7, 9)],
                vec![8, 5, 5, 4],
                vec![5, 2, 2, 1],
            ),
        ] {
            let map = get_builtin_map(id);
            assert_eq!((map.width, map.height), size, "{}", map.name);
            assert_eq!(map.army_count(), hqs.len(), "{}", map.name);
            assert_eq!(map_problem(&map), None, "{}", map.name);
            for (slot, &hq) in hqs.iter().enumerate() {
                let army = ARMY_SLOTS[slot];
                assert_eq!(map.hq_of(army), Some(hq), "{}", map.name);
                let owned: Vec<_> = map.properties.iter().filter(|p| p.owner == army).collect();
                assert_eq!(
                    owned.len(),
                    properties[slot],
                    "{}: army {} properties",
                    map.name,
                    slot + 1
                );
                assert_eq!(
                    owned
                        .iter()
                        .filter(|p| map.get_terrain(p.x, p.y) == Some(Terrain::Workshop))
                        .count(),
                    workshops[slot],
                    "{}: army {} workshops",
                    map.name,
                    slot + 1
                );
            }
        }
    }

    #[test]
    fn classic_battles_have_capture_routes_and_valid_patrols() {
        let data = GameData::load_defaults();
        for entry in MAPS.iter() {
            let map = get_builtin_map(entry.id);
            let start = map.hq_of(ARMY_SLOTS[0]).unwrap();
            let mut reached = HashSet::from([start]);
            let mut queue = VecDeque::from([start]);
            while let Some((x, y)) = queue.pop_front() {
                for next in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
                    if map
                        .get_terrain(next.0, next.1)
                        .is_some_and(|terrain| data.is_passable(terrain, UnitClass::Foot))
                        && reached.insert(next)
                    {
                        queue.push_back(next);
                    }
                }
            }
            for &army in &ARMY_SLOTS[..map.army_count()] {
                assert!(
                    reached.contains(&map.hq_of(army).unwrap()),
                    "{}: no capture route to {army:?}",
                    map.name
                );
            }
            for unit in &map.units {
                assert!(
                    reached.contains(&(unit.x, unit.y)),
                    "{}: stranded unit",
                    map.name
                );
                assert!(data.is_passable(
                    map.get_terrain(unit.x, unit.y).unwrap(),
                    data.unit_stats(unit.unit_type).class
                ));
            }
        }
        let patrol = get_builtin_map(MapId::LongRoad);
        assert_eq!(patrol.units.len(), 2);
        let positions: HashSet<_> = patrol
            .units
            .iter()
            .map(|u| {
                assert_eq!(u.faction, ARMY_SLOTS[1]);
                assert_eq!(u.unit_type, UnitType::Recon);
                (u.x, u.y)
            })
            .collect();
        assert_eq!(positions, HashSet::from([(5, 5), (13, 10)]));
    }

    #[test]
    fn woodland_adaptations_and_smaller_matches_keep_working() {
        let long = get_builtin_map(MapId::LongRoad);
        for (x, y) in [(7, 3), (10, 7)] {
            assert_eq!(long.get_terrain(x, y), Some(Terrain::Hollow));
            assert!(!long.properties.iter().any(|p| (p.x, p.y) == (x, y)));
        }
        let finale = get_builtin_map(MapId::FinalBattle);
        for (x, y) in [(6, 3), (8, 3), (9, 9), (1, 10), (14, 10)] {
            assert_eq!(finale.get_terrain(x, y), Some(Terrain::Outpost));
        }
        for entry in MAPS.iter() {
            let full = get_builtin_map(entry.id);
            for count in 2..=full.army_count() {
                let factions = [
                    Faction::Nether,
                    Faction::Western,
                    Faction::Southern,
                    Faction::Northern,
                ];
                let map = full.with_armies(&factions[..count]);
                for &faction in &factions[..count] {
                    assert!(map.hq_of(faction).is_some(), "{}", map.name);
                }
                assert!(map
                    .properties
                    .iter()
                    .all(|p| factions[..count].contains(&p.owner)));
                assert_eq!(
                    map.terrain
                        .iter()
                        .flatten()
                        .filter(|&&t| t == Terrain::Base)
                        .count(),
                    count
                );
            }
        }
    }
}
