//! Dev-only scripted driver for capturing screenshots of the real game.
//!
//! Set `PAW_SCRIPT` to a `;`-separated list of steps and the game replays them
//! as real input, saving screenshots and exiting when done:
//!
//! ```text
//! PAW_SCRIPT="wait 60; shot menu; key Enter; wait 20; shot setup; click 640 400; quit" cargo run
//! ```
//!
//! Steps:
//! - `wait N`     - let N frames pass
//! - `until menu|setup|board|turn|human|action` - wait for the title screen, the skirmish setup or
//!   a loaded battle board (then a few frames more, past first-frame input guards).
//!   `human` also waits for the computer to finish and the human turn banner to clear.
//!   Prefer this over long `wait`s at startup: frame timing varies with load time
//! - `key NAME`   - press and release a key (`Space`, `Enter`, `Escape`, `Tab`, arrows, `KeyA`..`KeyZ`)
//! - `hold NAME N` - hold a key down for N frames (zoom, key repeat)
//! - `click X Y`  - left-click at logical window coordinates (reaches egui and cursor-based picking)
//! - `window W H` - resize the native window (orientation checks)
//! - `move X Y`   - move the cursor without clicking (hover)
//! - `tap tile|unit X Y` - tap a projected tile or the visible unit sprite
//! - `touch down|move|up X Y` - a finger on the screen (tap = down then up)
//! - `boot STAGE SECS` - jump the opening sequence (disclaimer|studio|intro|title|menu)
//! - `shot NAME`  - save `NAME.png` into `PAW_SHOT_DIR` (default `screenshots/`)
//! - `unit X Y FIELD VALUE` - set the unit on tile (X, Y)'s `hp` (0-100), `ammo` or `stamina`
//! - `battle TERRAIN TERRAIN HOMEWORLD [SECONDS] [VARIANT] [ATTACKER DEFENDER] [UNIT UNIT]` - battle preview (faction folders and unit asset names)
//! - `charge`     - fill the player's CO power meter
//! - `gameover win|lose` - end the current battle immediately
//! - `quit`       - exit the app
//!
//! `PAW_BARE=1` hides the title screen's UI so `shot` captures the bare diorama.
//!
//! `PAW_EXPORT_MAPS=DIR` writes every built-in map to `DIR/<id>.json` (`MapData` as
//! JSON, as the game sets it up) and exits without opening a window. The website
//! (pawandclaw.raskell.io) builds its map pages from these.
//!
//! Native builds only; inert unless `PAW_SCRIPT` is set.

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::MouseButtonInput;
use bevy::input::ButtonState;
use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};
use bevy::window::{CursorMoved, PrimaryWindow};
use std::collections::VecDeque;
use std::path::PathBuf;

/// `PAW_EXPORT_MAPS=DIR`: write each built-in map as JSON, then exit
pub fn export_maps_if_asked() {
    let Some(dir) = std::env::var_os("PAW_EXPORT_MAPS") else { return };
    let dir = PathBuf::from(dir);
    std::fs::create_dir_all(&dir).expect("create map export dir");
    for id in crate::game::MapId::all_builtin() {
        let path = dir.join(format!("{id:?}.json"));
        let json = serde_json::to_string_pretty(&crate::game::get_builtin_map(id)).expect("serialize map");
        std::fs::write(&path, json).expect("write map");
        println!("{}", path.display());
    }
    std::process::exit(0);
}

pub struct DevScriptPlugin;

impl Plugin for DevScriptPlugin {
    fn build(&self, app: &mut App) {
        let Ok(script) = std::env::var("PAW_SCRIPT") else { return };
        // Scripted captures keep ticking when another window takes focus.
        app.insert_resource(bevy::winit::WinitSettings::continuous());
        let steps = parse(&script);
        let out_dir = PathBuf::from(std::env::var("PAW_SHOT_DIR").unwrap_or_else(|_| "screenshots".into()));
        std::fs::create_dir_all(&out_dir).expect("create screenshot dir");
        // Scripts start at the main menu; PAW_BOOT=1 plays the whole opening
        // sequence, even when it has been seen before; PAW_BOOT=launch starts
        // the way a real launch does
        match std::env::var("PAW_BOOT").as_deref() {
            Err(_) => { app.insert_resource(crate::states::BootSequence { stage: crate::states::BootStage::Menu, ..default() }); }
            Ok("launch") => {}
            Ok(_) => { app.insert_resource(crate::states::BootSequence::default()); }
        }
        app.insert_resource(DevScript { steps, wait: 0, until_armed: false, release: None, held: None, out_dir })
            .add_systems(First, run_script);
    }
}

#[derive(Debug)]
enum Step {
    Wait(u32),
    Until(String),
    Key(KeyCode),
    Hold(KeyCode, u32),
    Click(f32, f32),
    Move(f32, f32),
    Shot(String),
    SetUnit(i32, i32, String, i32),
    BattlePreview(BattlePreview),
    Charge,
    GameOver(Option<bool>),
    /// Give the player's army this commander (by data key, e.g. `dusty`)
    Commander(String),
    /// Jump the opening sequence to a stage and time: `boot intro 19.5`
    Boot(crate::states::BootStage, f32),
    /// A finger: `touch down|move|up X Y`
    Touch(bevy::input::touch::TouchPhase, f32, f32),
    TapTile(bool, i32, i32),
    /// Resize the native viewport, including phone orientation checks.
    Window(u32, u32),
    Quit,
}

#[derive(Debug)]
struct BattlePreview {
    left: String,
    right: String,
    homeworld: String,
    seconds: f32,
    variant: String,
    attacker: String,
    defender: String,
    attacker_unit: Option<String>,
    defender_unit: Option<String>,
}

#[derive(Resource)]
struct DevScript {
    steps: VecDeque<Step>,
    wait: u32,
    /// Let the preceding input reach Update before testing the next screen.
    until_armed: bool,
    /// Key or mouse button to release on the next frame
    release: Option<Release>,
    /// Key held down by `hold`, released once its wait runs out
    held: Option<KeyCode>,
    out_dir: PathBuf,
}

enum Release {
    Key(KeyCode),
    Mouse,
    Touch(Vec2),
}

fn parse(script: &str) -> VecDeque<Step> {
    script
        .split(';')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|step| {
            let parts: Vec<&str> = step.split_whitespace().collect();
            let num = |i: usize| -> f32 {
                parts.get(i).and_then(|p| p.parse().ok()).unwrap_or_else(|| panic!("bad step: {step}"))
            };
            match parts[0] {
                "wait" => Step::Wait(num(1) as u32),
                "until" => Step::Until(parts[1].to_string()),
                "key" => Step::Key(key_code(parts[1])),
                "hold" => Step::Hold(key_code(parts[1]), num(2) as u32),
                "click" => Step::Click(num(1), num(2)),
                "tap" => Step::TapTile(parts[1] == "unit", num(2) as i32, num(3) as i32),
                "move" => Step::Move(num(1), num(2)),
                "boot" => {
                    use crate::states::BootStage;
                    let stage = match parts.get(1).copied() {
                        Some("disclaimer") => BootStage::Disclaimer,
                        Some("studio") => BootStage::Studio,
                        Some("intro") => BootStage::Intro,
                        Some("title") => BootStage::Title,
                        _ => BootStage::Menu,
                    };
                    Step::Boot(stage, parts.get(2).and_then(|v| v.parse().ok()).unwrap_or(0.0))
                }
                "touch" => {
                    use bevy::input::touch::TouchPhase;
                    let phase = match parts.get(1).copied() {
                        Some("down") => TouchPhase::Started,
                        Some("move") => TouchPhase::Moved,
                        Some("up") => TouchPhase::Ended,
                        _ => panic!("bad step: {step} (touch down|move|up X Y)"),
                    };
                    Step::Touch(phase, num(2), num(3))
                }
                "shot" => Step::Shot(parts[1].to_string()),
                "window" => Step::Window(num(1) as u32, num(2) as u32),
                "unit" => Step::SetUnit(num(1) as i32, num(2) as i32, parts[3].to_string(), num(4) as i32),
                "battle" => Step::BattlePreview(BattlePreview {
                    left: parts[1].to_string(), right: parts[2].to_string(), homeworld: parts[3].to_string(),
                    seconds: parts.get(4).map_or(0.51, |s| s.parse().expect("battle preview seconds")),
                    variant: parts.get(5).copied().unwrap_or("hit").to_string(),
                    attacker: parts.get(6).copied().unwrap_or("western").to_string(),
                    defender: parts.get(7).copied().unwrap_or("nether").to_string(),
                    attacker_unit: parts.get(8).map(|s| s.to_string()),
                    defender_unit: parts.get(9).map(|s| s.to_string()),
                }),
                "charge" => Step::Charge,
                "co" => Step::Commander(parts[1].to_string()),
                "gameover" => Step::GameOver(if parts.get(1) == Some(&"draw") { None } else { Some(parts.get(1) == Some(&"win")) }),
                "quit" => Step::Quit,
                other => panic!("unknown dev script step '{other}'"),
            }
        })
        .collect()
}

fn key_code(name: &str) -> KeyCode {
    match name {
        "Space" => KeyCode::Space,
        "Enter" => KeyCode::Enter,
        "Escape" => KeyCode::Escape,
        "Tab" => KeyCode::Tab,
        "F5" => KeyCode::F5,
        "F9" => KeyCode::F9,
        "ArrowUp" => KeyCode::ArrowUp,
        "ArrowDown" => KeyCode::ArrowDown,
        "ArrowLeft" => KeyCode::ArrowLeft,
        "ArrowRight" => KeyCode::ArrowRight,
        letter if letter.len() == 4 && letter.starts_with("Key") => letter_key(letter.as_bytes()[3]),
        other => panic!("unsupported key '{other}' in dev script"),
    }
}

fn letter_key(letter: u8) -> KeyCode {
    const KEYS: [KeyCode; 26] = [
        KeyCode::KeyA, KeyCode::KeyB, KeyCode::KeyC, KeyCode::KeyD, KeyCode::KeyE, KeyCode::KeyF, KeyCode::KeyG,
        KeyCode::KeyH, KeyCode::KeyI, KeyCode::KeyJ, KeyCode::KeyK, KeyCode::KeyL, KeyCode::KeyM, KeyCode::KeyN,
        KeyCode::KeyO, KeyCode::KeyP, KeyCode::KeyQ, KeyCode::KeyR, KeyCode::KeyS, KeyCode::KeyT, KeyCode::KeyU,
        KeyCode::KeyV, KeyCode::KeyW, KeyCode::KeyX, KeyCode::KeyY, KeyCode::KeyZ,
    ];
    match letter {
        b'A'..=b'Z' => KEYS[(letter - b'A') as usize],
        _ => panic!("unsupported key 'Key{}' in dev script", letter as char),
    }
}

fn run_script(
    mut script: ResMut<DevScript>,
    mut commands: Commands,
    mut window: Query<(Entity, &mut Window), With<PrimaryWindow>>,
    mut keys: MessageWriter<KeyboardInput>,
    mut buttons: MessageWriter<MouseButtonInput>,
    mut cursor: MessageWriter<CursorMoved>,
    mut touches: MessageWriter<bevy::input::touch::TouchInput>,
    mut game_result: ResMut<crate::game::GameResult>,
    battle_config: Res<crate::game::BattleConfig>,
    mut units: Query<(&crate::game::GridPosition, &mut crate::game::Unit)>,
    state: Res<State<crate::states::GameState>>,
    setup: Res<crate::ui::BattleSetupState>,
    (banner, turn): (Res<crate::game::TurnBanner>, Res<crate::game::TurnState>),
    map: Res<crate::game::GameMap>,
    sprites: Res<crate::game::SpriteAssets>,
    mut commanders: ResMut<crate::game::Commanders>,
) {
    let Ok((window, mut window_state)) = window.single_mut() else { return };

    if let Some(release) = script.release.take() {
        match release {
            Release::Key(key_code) => {
                keys.write(key_message(key_code, ButtonState::Released, window));
            }
            Release::Touch(position) => {
                touches.write(bevy::input::touch::TouchInput { phase: bevy::input::touch::TouchPhase::Ended,
                    position, window, id: 1, force: None });
            }
            Release::Mouse => {
                buttons.write(MouseButtonInput { button: MouseButton::Left, state: ButtonState::Released, window });
            }
        }
        return;
    }

    if script.wait > 0 {
        script.wait -= 1;
        return;
    }

    if let Some(key_code) = script.held.take() {
        keys.write(key_message(key_code, ButtonState::Released, window));
        return;
    }

    // `until` holds the script until the screen it names is up
    if let Some(Step::Until(screen)) = script.steps.front() {
        if !script.until_armed {
            script.until_armed = true;
            script.wait = 10;
            return;
        }
        use crate::states::GameState;
        let ready = match screen.as_str() {
            "menu" => *state.get() == GameState::Menu && sprites.loading_complete,
            "setup" => *state.get() == GameState::Battle && setup.needs_setup,
            "board" => *state.get() == GameState::Battle && !setup.needs_setup && map.width > 0,
            // The board, once the match intro or "Day N" banner has played and input is live
            "turn" => *state.get() == GameState::Battle && !setup.needs_setup && map.width > 0 && banner.faction.is_some() && !banner.playing(),
            "human" => *state.get() == GameState::Battle && !setup.needs_setup && map.width > 0
                && !game_result.game_over && !battle_config.is_ai_faction(turn.current_faction)
                && turn.phase == crate::game::TurnPhase::Select
                && banner.faction == Some(turn.current_faction) && !banner.playing(),
            "action" => *state.get() == GameState::Battle && turn.phase == crate::game::TurnPhase::Action,
            other => panic!("unknown screen '{other}' for `until` (menu, setup, board, turn, human, action)"),
        };
        if ready {
            script.steps.pop_front();
            script.until_armed = false;
            script.wait = 10;
        }
        return;
    }

    let Some(step) = script.steps.pop_front() else { return };
    match step {
        Step::Wait(frames) => script.wait = frames,
        Step::Until(_) => unreachable!("handled above"),
        Step::Key(key_code) => {
            keys.write(key_message(key_code, ButtonState::Pressed, window));
            script.release = Some(Release::Key(key_code));
        }
        Step::Hold(key_code, frames) => {
            keys.write(key_message(key_code, ButtonState::Pressed, window));
            script.held = Some(key_code);
            script.wait = frames;
        }
        // Board picking reads the window's cursor position, so set that too
        Step::Boot(stage, secs) => {
            commands.insert_resource(crate::states::BootSequence { stage, elapsed: secs, skipped_intro: false });
        }
        Step::Touch(phase, x, y) => {
            touches.write(bevy::input::touch::TouchInput { phase, position: Vec2::new(x, y), window, force: None, id: 1 });
        }
        Step::TapTile(sprite, x, y) => {
            commands.queue(move |world: &mut World| {
                let map = world.resource::<crate::game::GameMap>();
                let tile = Vec3::new((x as f32 + 0.5 - map.width as f32 / 2.0) * crate::game::TILE_SIZE,
                    4.0, (y as f32 + 0.5 - map.height as f32 / 2.0) * crate::game::TILE_SIZE);
                let point = if sprite {
                    world.query::<(&crate::game::GridPosition, &Transform)>().iter(world)
                        .find(|(p, _)| (p.x, p.y) == (x, y)).expect("tap unit exists").1.translation
                } else { tile };
                let (camera, transform) = world.query_filtered::<(&Camera, &GlobalTransform), With<Camera3d>>()
                    .single(world).expect("board camera");
                let position = camera.world_to_viewport(transform, point).expect("tap in viewport");
                world.write_message(bevy::input::touch::TouchInput { phase: bevy::input::touch::TouchPhase::Started,
                    position, window, id: 1, force: None });
                world.resource_mut::<DevScript>().release = Some(Release::Touch(position));
            });
        }
        Step::Window(width, height) => { window_state.resolution.set(width as f32, height as f32); }
        Step::Move(x, y) => {
            window_state.set_cursor_position(Some(Vec2::new(x, y)));
            cursor.write(CursorMoved { window, position: Vec2::new(x, y), delta: None });
        }
        Step::Click(x, y) => {
            window_state.set_cursor_position(Some(Vec2::new(x, y)));
            cursor.write(CursorMoved { window, position: Vec2::new(x, y), delta: None });
            buttons.write(MouseButtonInput { button: MouseButton::Left, state: ButtonState::Pressed, window });
            script.release = Some(Release::Mouse);
        }
        Step::Shot(name) => {
            let path = script.out_dir.join(format!("{name}.png"));
            let metadata = script.out_dir.join(format!("{name}.json"));
            commands.queue(move |world: &mut World| {
                let units: Vec<_> = world.query::<(Entity, &crate::game::GridPosition, &crate::game::Unit)>().iter(world)
                    .map(|(e, p, u)| serde_json::json!({"entity":e.to_bits(),"pos":[p.x,p.y],"hp":u.hp,
                        "stamina":u.stamina,"moved":u.moved,"exhausted":u.exhausted})).collect();
                let zoom = world.resource::<crate::game::CameraZoom>();
                let angle = world.resource::<crate::game::CameraAngle>();
                let cursor = world.resource::<crate::game::GridCursor>();
                let data = serde_json::json!({ "zoom": zoom.current, "min": zoom.min, "max": zoom.max,
                    "viewport": [zoom.viewport.x, zoom.viewport.y],
                    "look_at": [angle.look_at.x, angle.look_at.y], "cursor": [cursor.x, cursor.y],
                    "day": world.resource::<crate::game::TurnState>().turn_number,
                    "faction": world.resource::<crate::game::TurnState>().current_faction,
                    "phase":format!("{:?}",world.resource::<crate::game::TurnState>().phase), "units":units,
                    "selected":world.resource::<crate::game::MovementHighlights>().selected_unit.map(|e|e.to_bits()),
                    "touch_preview":world.resource::<crate::game::MovementPath>().touch_order.map(|(_,p,a)|serde_json::json!({"tile":[p.x,p.y],"attack":a})),
                    "path":world.resource::<crate::game::MovementPath>().path.iter().map(|p|[p.x,p.y]).collect::<Vec<_>>() });
                std::fs::write(metadata, serde_json::to_string_pretty(&data).unwrap()).expect("write screenshot metadata");
            });
            info!("Dev script: screenshot -> {}", path.display());
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
            // Give the capture time to be written before the next step
            script.wait = 5;
        }
        Step::Charge => {
            commanders.power_meter.insert(battle_config.player_faction, 1_000_000);
        }
        Step::Commander(key) => {
            let id = *crate::game::CommanderId::all().iter()
                .find(|&&id| crate::game::commander_to_key(id) == key)
                .unwrap_or_else(|| panic!("unknown commander '{key}' in dev script"));
            commanders.set_commander(battle_config.player_faction, id);
        }
        Step::BattlePreview(preview) => {
            commands.queue(move |world: &mut World| preview_battle(world, preview));
        }
        Step::SetUnit(x, y, field, value) => {
            for (pos, mut unit) in units.iter_mut().filter(|(p, _)| p.x == x && p.y == y) {
                match field.as_str() {
                    "hp" => unit.hp = value,
                    "ammo" => unit.ammo = value.max(0) as u32,
                    "stamina" => unit.stamina = value.max(0) as u32,
                    other => panic!("unknown unit field '{other}' in dev script"),
                }
                info!("Dev script: unit at ({}, {}) {} = {}", pos.x, pos.y, field, value);
            }
        }
        Step::GameOver(win) => {
            let player = battle_config.player_faction;
            game_result.game_over = true;
            game_result.winner = win.map(|win| if win { player } else { battle_config.next_faction(player) });
            game_result.victory_type = crate::game::VictoryType::Elimination;
        }
        Step::Quit => {
            info!("Dev script finished");
            commands.write_message(AppExit::Success);
        }
    }
}

/// A frozen visual fixture; it never changes live unit HP or rolls combat.
fn preview_battle(world: &mut World, preview: BattlePreview) {
    use crate::game::*;
    let BattlePreview { left, right, homeworld, seconds, variant, attacker, defender, attacker_unit, defender_unit } = preview;
    let data = world.resource::<GameData>();
    let terrain = |key: &str| *Terrain::all().iter().find(|&&t| data.terrain(t).asset_name == key)
        .unwrap_or_else(|| panic!("unknown terrain '{key}' in battle preview"));
    let faction = |key: &str| *Faction::all().iter().find(|&&f| data.faction(f).asset_folder == key)
        .unwrap_or_else(|| panic!("unknown faction '{key}' in battle preview"));
    let world_id = Homeworld(faction(&homeworld));
    let combatant = |terrain, faction, unit: Option<&str>| Combatant {
        faction, terrain, hp: 100,
        unit_type: unit.map_or_else(|| match terrain {
            Terrain::Pond | Terrain::LilyPads | Terrain::Dock => UnitType::Frigate,
            Terrain::Roost => UnitType::Skywing,
            _ => UnitType::Scout,
        }, |key| *UnitType::all().iter().find(|&&u| data.unit(u).asset_name == key)
            .unwrap_or_else(|| panic!("unknown unit '{key}' in battle preview"))),
    };
    let mut report = BattleReport {
        attacker: combatant(terrain(&left), faction(&attacker), attacker_unit.as_deref()),
        defender: combatant(terrain(&right), faction(&defender), defender_unit.as_deref()),
        strikes: vec![Strike { by_attacker: true, target_hp_after: if variant == "defeat" { 0 } else { 50 }, ranged: variant == "ranged" }],
    };
    report.strikes[0].ranged |= data.projectile_attack(report.attacker.faction, report.attacker.unit_type);
    if variant == "counter" {
        report.strikes.push(Strike { by_attacker: false, target_hp_after: 65,
            ranged: data.projectile_attack(report.defender.faction, report.defender.unit_type) });
    }
    world.resource_mut::<GameMap>().homeworld = world_id;
    let mut scene = BattleScene::default();
    scene.current = Some((report, seconds.max(0.0)));
    world.insert_resource(scene);
}

fn key_message(key_code: KeyCode, state: ButtonState, window: Entity) -> KeyboardInput {
    KeyboardInput { key_code, logical_key: Key::Unidentified(bevy::input::keyboard::NativeKey::Unidentified), state, text: None, repeat: false, window }
}
