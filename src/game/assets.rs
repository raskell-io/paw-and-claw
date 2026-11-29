use bevy::prelude::*;
use bevy::ecs::system::SystemParam;
use std::collections::HashMap;

use super::{CommanderId, Faction, UnitType, Terrain, GameData};

/// System parameter that bundles sprite assets and mesh/material stores for 3D rendering
#[derive(SystemParam)]
pub struct SpriteAssetsParam<'w> {
    pub assets: Res<'w, SpriteAssets>,
    pub images: Res<'w, Assets<Image>>,
    pub meshes: ResMut<'w, Assets<Mesh>>,
    pub materials: ResMut<'w, Assets<StandardMaterial>>,
}

pub struct AssetPlugin;

impl Plugin for AssetPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SpriteAssets>()
            .add_systems(Startup, start_asset_loading)
            .add_systems(Update, check_asset_loading_state);
    }
}

/// Handles to every optional sprite. Paths follow `assets/sprites/manifest.json`;
/// anything that doesn't exist is simply absent and callers fall back to tokens
/// and flat colors.
#[derive(Resource, Default)]
pub struct SpriteAssets {
    pub unit_sprites: HashMap<(Faction, UnitType), Handle<Image>>,
    /// Optional 32x32 walk strips, separate from the idle art
    pub unit_walk_sprites: HashMap<(Faction, UnitType), Handle<Image>>,
    pub unit_directional_walk_sprites: HashMap<(Faction, UnitType, super::WalkDirection), Handle<Image>>,
    /// 64x64 battle-scene idle sprites
    pub battle_sprites: HashMap<(Faction, UnitType), Handle<Image>>,
    pub battle_attack_sprites: HashMap<(Faction, UnitType), Handle<Image>>,
    pub battle_hit_sprites: HashMap<(Faction, UnitType), Handle<Image>>,
    pub homeworld_tiles: HashMap<(super::Homeworld, Terrain), Handle<Image>>,
    pub homeworld_features: HashMap<(super::Homeworld, Terrain), Handle<Image>>,
    pub terrain_tiles: HashMap<Terrain, Handle<Image>>,
    pub terrain_features: HashMap<Terrain, Handle<Image>>,
    /// Buildings in an army's colors (`terrain/features/{faction}/{id}.png`);
    /// the plain feature sprite is the neutral one
    pub owned_features: HashMap<(Terrain, Faction), Handle<Image>>,
    pub portraits: HashMap<CommanderId, Handle<Image>>,
    /// Full-body commander art (`figures/{id}.png`, 80x144, transparent)
    pub figures: HashMap<CommanderId, Handle<Image>>,
    /// Every requested sprite has finished loading (or failed)
    pub loading_complete: bool,
}

impl SpriteAssets {
    pub fn unit_sprite_path(game_data: &GameData, faction: Faction, unit_type: UnitType) -> String {
        format!(
            "sprites/units/{}/{}.png",
            game_data.faction(faction).asset_folder,
            game_data.unit(unit_type).asset_name
        )
    }

    pub fn battle_sprite_path(game_data: &GameData, faction: Faction, unit_type: UnitType) -> String {
        Self::unit_sprite_path(game_data, faction, unit_type).replacen("sprites/units/", "sprites/battle/", 1)
    }

    pub fn unit_walk_path(game_data: &GameData, faction: Faction, unit_type: UnitType) -> String {
        Self::unit_sprite_path(game_data, faction, unit_type).replace(".png", "-walk.png")
    }

    pub fn unit_directional_walk_path(game_data: &GameData, faction: Faction, unit_type: UnitType, direction: super::WalkDirection) -> String {
        Self::unit_sprite_path(game_data, faction, unit_type).replace(".png", &format!("-walk-{}.png", direction.key()))
    }

    pub fn battle_attack_path(game_data: &GameData, faction: Faction, unit_type: UnitType) -> String {
        Self::battle_sprite_path(game_data, faction, unit_type).replace(".png", "-attack.png")
    }

    pub fn battle_hit_path(game_data: &GameData, faction: Faction, unit_type: UnitType) -> String {
        Self::battle_sprite_path(game_data, faction, unit_type).replace(".png", "-hit.png")
    }

    pub fn terrain_tile_path(game_data: &GameData, terrain: Terrain) -> String {
        format!("sprites/terrain/tiles/{}.png", game_data.terrain(terrain).asset_name)
    }

    pub fn terrain_feature_path(game_data: &GameData, terrain: Terrain) -> String {
        format!("sprites/terrain/features/{}.png", game_data.terrain(terrain).asset_name)
    }

    pub fn owned_feature_path(game_data: &GameData, terrain: Terrain, faction: Faction) -> String {
        format!("sprites/terrain/features/{}/{}.png", game_data.faction(faction).asset_folder, game_data.terrain(terrain).asset_name)
    }

    pub fn portrait_path(id: CommanderId) -> String {
        format!("sprites/portraits/{}.png", super::modding::commander_to_key(id))
    }

    pub fn figure_path(id: CommanderId) -> String {
        format!("sprites/figures/{}.png", super::modding::commander_to_key(id))
    }

    /// A handle is usable once its image has actually loaded
    fn ready(images: &Assets<Image>, handle: Option<&Handle<Image>>) -> Option<Handle<Image>> {
        handle.filter(|h| images.contains(*h)).cloned()
    }

    pub fn unit_sprite(&self, images: &Assets<Image>, faction: Faction, unit_type: UnitType) -> Option<Handle<Image>> {
        Self::ready(images, self.unit_sprites.get(&(faction, unit_type)))
    }

    pub fn battle_sprite(&self, images: &Assets<Image>, faction: Faction, unit_type: UnitType) -> Option<Handle<Image>> {
        Self::ready(images, self.battle_sprites.get(&(faction, unit_type)))
    }

    /// Malformed or unfinished animation exports fall back to the idle sprite.
    fn ready_strip(images: &Assets<Image>, handle: Option<&Handle<Image>>, size: u32) -> Option<Handle<Image>> {
        let handle = Self::ready(images, handle)?;
        let image = images.get(&handle)?;
        (image.height() == size && super::frame_count(image) > 1).then_some(handle)
    }

    pub fn unit_walk(&self, images: &Assets<Image>, faction: Faction, unit_type: UnitType) -> Option<Handle<Image>> {
        Self::ready_strip(images, self.unit_walk_sprites.get(&(faction, unit_type)), 32)
    }

    pub fn unit_directional_walk(&self, images: &Assets<Image>, faction: Faction, unit_type: UnitType, direction: super::WalkDirection) -> Option<Handle<Image>> {
        let handle = Self::ready(images, self.unit_directional_walk_sprites.get(&(faction, unit_type, direction)))?;
        let image = images.get(&handle)?;
        // The generator adds equal padding around the native 32px reference;
        // the amount varies by silhouette. Keep these pixels instead of scaling
        // or cropping the art. UnitBody compensates using the canvas size.
        ((32..=64).contains(&image.height()) && image.height() % 2 == 0
            && super::frame_count(image) > 1).then_some(handle)
    }

    pub fn battle_attack(&self, images: &Assets<Image>, faction: Faction, unit_type: UnitType) -> Option<Handle<Image>> {
        Self::ready_battle_action(images, self.battle_attack_sprites.get(&(faction, unit_type)))
    }

    pub fn battle_hit(&self, images: &Assets<Image>, faction: Faction, unit_type: UnitType) -> Option<Handle<Image>> {
        Self::ready_battle_action(images, self.battle_hit_sprites.get(&(faction, unit_type)))
    }

    fn ready_battle_action(images: &Assets<Image>, handle: Option<&Handle<Image>>) -> Option<Handle<Image>> {
        let handle = Self::ready(images, handle)?;
        let image = images.get(&handle)?;
        // Long weapons need room beyond the native 64px idle canvas. The UI
        // preserves pixel scale and the original center when drawing padding.
        ((64..=96).contains(&image.height()) && image.height() % 2 == 0
            && super::frame_count(image) > 1).then_some(handle)
    }

    pub fn tile_sprite(&self, images: &Assets<Image>, terrain: Terrain, world: super::Homeworld) -> Option<Handle<Image>> {
        Self::ready(images, self.homeworld_tiles.get(&(world, terrain)))
            .or_else(|| Self::ready(images, self.terrain_tiles.get(&terrain)))
    }

    pub fn feature_sprite(&self, images: &Assets<Image>, terrain: Terrain, world: super::Homeworld) -> Option<Handle<Image>> {
        Self::ready(images, self.homeworld_features.get(&(world, terrain)))
            .or_else(|| Self::ready(images, self.terrain_features.get(&terrain)))
    }

    /// A building in its owner's colors, or the neutral sprite when unowned
    /// (or when there's no colored version)
    pub fn owned_feature_sprite(&self, images: &Assets<Image>, terrain: Terrain, owner: Option<Faction>, world: super::Homeworld) -> Option<Handle<Image>> {
        owner.and_then(|faction| Self::ready(images, self.owned_features.get(&(terrain, faction))))
            .or_else(|| self.feature_sprite(images, terrain, world))
    }

    /// Whether this building has versions in army colors (then it needs no pennant)
    pub fn has_owned_features(&self, terrain: Terrain) -> bool {
        self.owned_features.keys().any(|(t, _)| *t == terrain)
    }

    pub fn portrait(&self, images: &Assets<Image>, id: CommanderId) -> Option<Handle<Image>> {
        Self::ready(images, self.portraits.get(&id))
    }

    pub fn figure(&self, images: &Assets<Image>, id: CommanderId) -> Option<Handle<Image>> {
        Self::ready(images, self.figures.get(&id))
    }

    fn all_handles(&self) -> impl Iterator<Item = &Handle<Image>> {
        self.unit_sprites.values()
            .chain(self.unit_walk_sprites.values())
            .chain(self.unit_directional_walk_sprites.values())
            .chain(self.battle_sprites.values())
            .chain(self.battle_attack_sprites.values())
            .chain(self.battle_hit_sprites.values())
            .chain(self.homeworld_tiles.values())
            .chain(self.homeworld_features.values())
            .chain(self.terrain_tiles.values())
            .chain(self.terrain_features.values())
            .chain(self.owned_features.values())
            .chain(self.portraits.values())
            .chain(self.figures.values())
    }
}

/// Whether a sprite file is worth requesting, so missing art (a commander
/// without a figure yet) doesn't fill the log with "path not found" errors.
/// Native builds look at the disk; the web build can't, so it checks the list
/// of sprite files that build.rs made at compile time.
fn sprite_exists(path: &str) -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    {
        bevy::asset::io::file::FileAssetReader::get_base_path().join("assets").join(path).exists()
    }
    #[cfg(target_arch = "wasm32")]
    {
        include_str!(concat!(env!("OUT_DIR"), "/sprite_files.txt")).lines().any(|file| file == path)
    }
}

/// Request every sprite that exists at startup
fn start_asset_loading(asset_server: Res<AssetServer>, mut sprites: ResMut<SpriteAssets>, game_data: Res<GameData>) {
    let load = |path: String| sprite_exists(&path).then(|| asset_server.load(path));

    for &faction in Faction::all() {
        for &unit_type in UnitType::all() {
            if let Some(handle) = load(SpriteAssets::unit_sprite_path(&game_data, faction, unit_type)) {
                sprites.unit_sprites.insert((faction, unit_type), handle);
            }
            if let Some(handle) = load(SpriteAssets::battle_sprite_path(&game_data, faction, unit_type)) {
                sprites.battle_sprites.insert((faction, unit_type), handle);
            }
            if let Some(handle) = load(SpriteAssets::unit_walk_path(&game_data, faction, unit_type)) {
                sprites.unit_walk_sprites.insert((faction, unit_type), handle);
            }
            for direction in super::WalkDirection::ALL {
                if let Some(handle) = load(SpriteAssets::unit_directional_walk_path(&game_data, faction, unit_type, direction)) {
                    sprites.unit_directional_walk_sprites.insert((faction, unit_type, direction), handle);
                }
            }
            if let Some(handle) = load(SpriteAssets::battle_attack_path(&game_data, faction, unit_type)) {
                sprites.battle_attack_sprites.insert((faction, unit_type), handle);
            }
            if let Some(handle) = load(SpriteAssets::battle_hit_path(&game_data, faction, unit_type)) {
                sprites.battle_hit_sprites.insert((faction, unit_type), handle);
            }
        }
    }
    for &terrain in Terrain::all() {
        for world in super::Homeworld::ALL {
            let folder = super::faction_to_key(world.0);
            let name = &game_data.terrain(terrain).asset_name;
            if let Some(handle) = load(format!("sprites/terrain/homeworlds/{folder}/tiles/{name}.png")) {
                sprites.homeworld_tiles.insert((world, terrain), handle);
            }
            if let Some(handle) = load(format!("sprites/terrain/homeworlds/{folder}/features/{name}.png")) {
                sprites.homeworld_features.insert((world, terrain), handle);
            }
        }
        if let Some(handle) = load(SpriteAssets::terrain_tile_path(&game_data, terrain)) {
            sprites.terrain_tiles.insert(terrain, handle);
        }
        if game_data.terrain_has_feature(terrain) {
            if let Some(handle) = load(SpriteAssets::terrain_feature_path(&game_data, terrain)) {
                sprites.terrain_features.insert(terrain, handle);
            }
            if game_data.terrain_capturable(terrain) {
                for &faction in Faction::all() {
                    if let Some(handle) = load(SpriteAssets::owned_feature_path(&game_data, terrain, faction)) {
                        sprites.owned_features.insert((terrain, faction), handle);
                    }
                }
            }
        }
    }
    for &id in CommanderId::all() {
        if let Some(handle) = load(SpriteAssets::portrait_path(id)) {
            sprites.portraits.insert(id, handle);
        }
        if let Some(handle) = load(SpriteAssets::figure_path(id)) {
            sprites.figures.insert(id, handle);
        }
    }

    info!(
        "Requested sprites: {} units, {} terrain tiles, {} terrain features, {} portraits",
        sprites.unit_sprites.len(), sprites.terrain_tiles.len(), sprites.terrain_features.len(), sprites.portraits.len()
    );
}

/// Flag when every requested sprite has resolved, so battles can start with
/// all available art in place
fn check_asset_loading_state(asset_server: Res<AssetServer>, mut sprites: ResMut<SpriteAssets>) {
    if sprites.loading_complete {
        return;
    }
    let mut loaded = 0;
    let mut failed = 0;
    for handle in sprites.all_handles() {
        match asset_server.get_load_state(handle) {
            Some(bevy::asset::LoadState::Loaded) => loaded += 1,
            Some(bevy::asset::LoadState::Failed(_)) => failed += 1,
            _ => return,
        }
    }
    sprites.loading_complete = true;
    info!("Sprite loading complete: {loaded} loaded, {failed} failed");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Stress the same concurrent file reader used at startup. piper 0.2.4
    /// could report EOF before delivering valid PNG bytes; keep 0.2.5+ locked.
    /// Run explicitly after changing asset I/O dependencies.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    #[ignore = "concurrent native file-reader stress check"]
    fn native_sprite_reads_preserve_every_byte() {
        use bevy::asset::io::{file::FileAssetReader, AssetReader, Reader};
        use bevy::tasks::TaskPoolBuilder;
        use std::path::Path;

        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        let sources: Vec<_> = include_str!(concat!(env!("OUT_DIR"), "/sprite_files.txt"))
            .lines()
            .filter(|path| path.starts_with("sprites/units/"))
            .map(|path| (path, std::fs::read(root.join(path)).unwrap()))
            .collect();
        assert!(!sources.is_empty());
        let reader = FileAssetReader::new(&root);
        let pool = TaskPoolBuilder::new().num_threads(4).build();
        for round in 0..100 {
            pool.scope(|scope| {
                for (path, expected) in &sources {
                    let reader = &reader;
                    scope.spawn(async move {
                        let mut file = reader.read(Path::new(path)).await.unwrap();
                        let mut bytes = Vec::new();
                        file.read_to_end(&mut bytes).await.unwrap();
                        assert!(bytes == *expected,
                            "round {round}, {path}: expected {} bytes, got {}",
                            expected.len(), bytes.len());
                    });
                }
            });
        }
    }

    #[test]
    fn action_loading_waits_for_valid_strips_and_keeps_the_idle_fallback() {
        let mut images = Assets::<Image>::default();
        let mut sprites = SpriteAssets::default();
        let key = (Faction::Northern, UnitType::Scout);
        let idle = images.add(Image::default());
        sprites.unit_sprites.insert(key, idle.clone());
        assert!(sprites.unit_walk(&images, key.0, key.1).is_none());

        let mut image = Image::default();
        image.resize(bevy::render::render_resource::Extent3d { width: 256, height: 32, depth_or_array_layers: 1 });
        let walk = images.add(image);
        sprites.unit_walk_sprites.insert(key, walk.clone());
        assert_eq!(sprites.unit_walk(&images, key.0, key.1), Some(walk.clone()));
        // A 2D grid export or wrong canvas size is not a horizontal walk strip.
        images.get_mut(&walk).unwrap().resize(bevy::render::render_resource::Extent3d { width: 128, height: 64, depth_or_array_layers: 1 });
        assert!(sprites.unit_walk(&images, key.0, key.1).is_none());
        images.remove(walk.id());
        assert!(sprites.unit_walk(&images, key.0, key.1).is_none());
        assert_eq!(sprites.unit_sprite(&images, key.0, key.1), Some(idle));
        // Directional exports add equal padding around the native 32px art.
        let direction = super::super::WalkDirection::North;
        let mut padded = Image::default();
        padded.resize(bevy::render::render_resource::Extent3d { width: 352, height: 44, depth_or_array_layers: 1 });
        let padded = images.add(padded);
        sprites.unit_directional_walk_sprites.insert((key.0, key.1, direction), padded.clone());
        assert_eq!(sprites.unit_directional_walk(&images, key.0, key.1, direction), Some(padded.clone()));
        images.get_mut(&padded).unwrap().resize(bevy::render::render_resource::Extent3d { width: 320, height: 40, depth_or_array_layers: 1 });
        assert_eq!(sprites.unit_directional_walk(&images, key.0, key.1, direction), Some(padded.clone()));
        images.get_mut(&padded).unwrap().resize(bevy::render::render_resource::Extent3d { width: 320, height: 41, depth_or_array_layers: 1 });
        assert!(sprites.unit_directional_walk(&images, key.0, key.1, direction).is_none());
        assert!(sprites.unit_directional_walk(&images, key.0, key.1, super::super::WalkDirection::South).is_none());
    }

    #[test]
    fn battle_actions_accept_padded_horizontal_strips_but_reject_malformed_exports() {
        let mut images = Assets::<Image>::default();
        let mut sprites = SpriteAssets::default();
        let key = (Faction::Southern, UnitType::Shocktrooper);
        let attack = images.add(Image::default());
        sprites.battle_attack_sprites.insert(key, attack.clone());
        sprites.battle_hit_sprites.insert(key, attack.clone());
        for size in [64, 80, 96] {
            images.get_mut(&attack).unwrap().resize(bevy::render::render_resource::Extent3d {
                width: size * 8, height: size, depth_or_array_layers: 1,
            });
            assert_eq!(sprites.battle_attack(&images, key.0, key.1), Some(attack.clone()));
            assert_eq!(sprites.battle_hit(&images, key.0, key.1), Some(attack.clone()));
        }
        for (width, height) in [(96, 96), (767, 96), (520, 65), (800, 100)] {
            images.get_mut(&attack).unwrap().resize(bevy::render::render_resource::Extent3d {
                width, height, depth_or_array_layers: 1,
            });
            assert!(sprites.battle_attack(&images, key.0, key.1).is_none());
            assert!(sprites.battle_hit(&images, key.0, key.1).is_none());
        }
        assert!(sprites.battle_hit(&images, Faction::Nether, key.1).is_none());
    }
}
