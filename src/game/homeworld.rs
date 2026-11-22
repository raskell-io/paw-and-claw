//! A battlefield's environment belongs to the map, independently of its armies.
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use super::{Faction, Terrain};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Homeworld(pub Faction);

impl Default for Homeworld {
    fn default() -> Self { Self(Faction::Western) }
}

impl Homeworld {
    pub const ALL: [Self; 5] = [Self(Faction::Western), Self(Faction::Northern),
        Self(Faction::Southern), Self(Faction::Eastern), Self(Faction::Nether)];
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HomeworldData {
    pub name: String,
    pub description: String,
    pub ground: [u8; 3],
    pub cover: [u8; 3],
    pub sky: [u8; 3],
    pub plains: [[u8; 3]; 3],
    pub shore: [[u8; 3]; 3],
    pub river: [[u8; 3]; 3],
    pub sea: [[u8; 3]; 3],
    pub trail: [[u8; 3]; 3],
    pub stone: [[u8; 3]; 3],
}

impl HomeworldData {
    pub fn terrain_palette(&self, terrain: Terrain) -> [[u8; 3]; 3] {
        match terrain {
            Terrain::Pond | Terrain::LilyPads => self.sea,
            Terrain::Creek => self.river,
            Terrain::Shore | Terrain::Dock => self.shore,
            Terrain::Log => self.trail,
            Terrain::Base => self.stone,
            _ => self.plains,
        }
    }

    pub fn terrain_color(&self, terrain: Terrain) -> Color {
        let rgb = match terrain {
            Terrain::Thicket | Terrain::Brambles => self.cover,
            Terrain::Boulder | Terrain::Hollow => self.stone[1],
            _ => self.terrain_palette(terrain)[0],
        };
        Color::srgb_u8(rgb[0], rgb[1], rgb[2])
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HomeworldsRegistry {
    pub homeworlds: HashMap<String, HomeworldData>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{GameData, MapData};

    #[test]
    fn maps_keep_their_homeworld_when_armies_change_or_the_map_is_saved() {
        let data = GameData::load_defaults();
        for world in Homeworld::ALL {
            assert!(!data.homeworld(world).name.is_empty());
            let mut map = MapData::new("Homeworld", 4, 4);
            map.homeworld = world;
            let remapped = map.with_factions(Faction::Southern, Faction::Eastern);
            assert_eq!(remapped.homeworld, world);
            let saved = serde_json::to_string(&remapped).unwrap();
            assert_eq!(serde_json::from_str::<MapData>(&saved).unwrap().homeworld, world);
        }
    }

    #[test]
    fn old_custom_maps_default_to_woodland() {
        let mut old = serde_json::to_value(MapData::new("Old map", 4, 4)).unwrap();
        old.as_object_mut().unwrap().remove("homeworld");
        assert_eq!(serde_json::from_value::<MapData>(old).unwrap().homeworld, Homeworld::default());
    }
}
