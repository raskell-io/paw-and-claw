//! Advance Wars map menu. Esc (gamepad Start) opens it, as does confirming on a
//! tile with nothing to do. Like AW it leads with battle information (your
//! units, intel on both armies, the commanders), then the CO powers, options
//! and End Turn.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};

use super::hud::format_funds;
use super::icons::Icon;
use super::input::MenuInput;
use super::setup::passive_bonuses;
use super::theme::{self, Tone};
use super::saves::{SaveMenu, SaveMode};
use super::{BattleSetupState, PortraitTextures};
use crate::game::{
    AiState, BattleConfig, Commanders, EndTurnRequest, Faction, FactionFunds, FactionMember, FogOfWar,
    GameData, GameResult, GridCursor, GridPosition, InputMode, MapMenu, PowerActivatedEvent,
    PowerLevel, Tile, TurnState, Unit, Weather,
};
use crate::states::GameState;

#[derive(Clone, Copy, PartialEq, Default)]
enum Page {
    #[default]
    Main,
    Units,
    Intel,
    Commanders,
    Power(PowerLevel),
    Options,
}

#[derive(Clone, Copy, PartialEq)]
enum MainItem {
    Units,
    Intel,
    Commanders,
    Power(PowerLevel),
    Options,
    EndTurn,
}

#[derive(Clone, Copy, PartialEq)]
enum OptionItem {
    SoundEffects,
    Music,
    Battles,
    Fog,
    Controls,
    Save,
    Load,
    Title,
}

const OPTION_ITEMS: [OptionItem; 8] = [
    OptionItem::SoundEffects, OptionItem::Music, OptionItem::Battles, OptionItem::Fog, OptionItem::Controls,
    OptionItem::Save, OptionItem::Load, OptionItem::Title,
];

/// Where the player is in the menu
#[derive(Default)]
pub struct MenuNav {
    page: Page,
    selected: usize,
    /// Whether the menu was already open last frame (the key that opened it
    /// must not also pick an item)
    shown: bool,
    /// The selection moved by keys this frame, so lists scroll to it
    stepped: bool,
}

/// What the menu can change
#[derive(SystemParam)]
pub struct MenuActions<'w> {
    end_confirmation: ResMut<'w, super::battle_controls::EndTurnConfirmation>,
    commanders: ResMut<'w, Commanders>,
    power_events: MessageWriter<'w, PowerActivatedEvent>,
    end_turn: MessageWriter<'w, EndTurnRequest>,
    next_state: ResMut<'w, NextState<GameState>>,
    fog: ResMut<'w, FogOfWar>,
    input_mode: ResMut<'w, InputMode>,
    saves: ResMut<'w, SaveMenu>,
    cursor: ResMut<'w, GridCursor>,
    audio: ResMut<'w, crate::game::AudioSettings>,
    display: ResMut<'w, crate::game::DisplaySettings>,
}

/// What the menu shows
#[derive(SystemParam)]
pub struct MenuInfo<'w, 's> {
    game_data: Res<'w, GameData>,
    battle_config: Res<'w, BattleConfig>,
    turn_state: Res<'w, TurnState>,
    funds: Res<'w, FactionFunds>,
    weather: Res<'w, Weather>,
    setup: Res<'w, BattleSetupState>,
    game_result: Res<'w, GameResult>,
    ai_state: Res<'w, AiState>,
    portraits: Res<'w, PortraitTextures>,
    units: Query<'w, 's, (&'static Unit, &'static FactionMember, &'static GridPosition)>,
    tiles: Query<'w, 's, &'static Tile>,
    battle_map: Res<'w, crate::game::BattleMap>,
    dialogue: Res<'w, crate::game::Dialogue>,
}

impl MenuInfo<'_, '_> {
    /// The army the menu speaks for: the person playing (or playing next)
    fn player(&self) -> Faction {
        self.battle_config.viewer(self.turn_state.current_faction)
    }

    /// Every army, this one first, then the rest in turn order
    fn armies(&self) -> Vec<Faction> {
        let player = self.player();
        std::iter::once(player)
            .chain(self.battle_config.armies.iter().map(|a| a.faction).filter(|&f| f != player))
            .collect()
    }

    fn players_turn(&self) -> bool {
        !(self.ai_state.enabled && self.battle_config.is_ai_faction(self.turn_state.current_faction))
    }

    /// The player's units, ready ones first, as (unit, position)
    fn my_units(&self) -> Vec<(&Unit, (i32, i32))> {
        let mut list: Vec<_> = self.units.iter()
            .filter(|(_, f, _)| f.faction == self.player())
            .map(|(u, _, p)| (u, (p.x, p.y)))
            .collect();
        list.sort_by_key(|(u, (x, y))| (u.exhausted, *y, *x));
        list
    }
}

pub fn draw_map_menu(
    mut contexts: EguiContexts,
    mut menu: ResMut<MapMenu>,
    mut actions: MenuActions,
    info: MenuInfo,
    input: MenuInput,
    gamepads: Query<&Gamepad>,
    mut nav: Local<MenuNav>,
) {
    // The save screen opened from here sits on top until it closes
    if actions.saves.is_open() {
        return;
    }
    if info.setup.needs_setup || info.game_result.game_over || info.dialogue.active() {
        menu.open = false;
    } else if gamepads.iter().any(|pad| pad.just_pressed(GamepadButton::Start)) {
        menu.open = !menu.open;
    }
    if !menu.open {
        *nav = MenuNav::default();
        return;
    }
    if let Some(level) = menu.preview_power.take() {
        nav.page = Page::Power(level);
        nav.selected = 0;
        nav.shown = false;
    }
    let accept_input = std::mem::replace(&mut nav.shown, true);
    let game_data = &*info.game_data;
    let player = info.player();
    let co = game_data.commander(actions.commanders.get_active(player));

    // The entries on this page, for keyboard navigation
    let main_items: Vec<MainItem> = {
        let mut items = vec![MainItem::Units, MainItem::Intel, MainItem::Commanders];
        if info.players_turn() {
            for (level, has) in [(PowerLevel::Power, co.power.is_some()), (PowerLevel::Super, true)] {
                if has && actions.commanders.can_activate(player, level, game_data) {
                    items.push(MainItem::Power(level));
                }
            }
        }
        items.push(MainItem::Options);
        if info.players_turn() && info.turn_state.phase == crate::game::TurnPhase::Select {
            items.push(MainItem::EndTurn);
        }
        items
    };
    let my_units = info.my_units();
    let count = match nav.page {
        Page::Main => main_items.len(),
        Page::Units => my_units.len(),
        Page::Options => OPTION_ITEMS.len(),
        Page::Intel | Page::Commanders => 0,
        Page::Power(_) => 1,
    };

    let mut confirmed = None;
    let mut back = false;
    nav.stepped = false;
    if accept_input {
        if nav.page == Page::Commanders {
            // Left/right flips through the commanders
            nav.stepped = input.step_horizontal(&mut nav.selected, info.armies().len());
        } else if count > 0 {
            nav.stepped = input.step_vertical(&mut nav.selected, count);
            // Left/right turn the volume rows down and up
            if nav.page == Page::Options {
                let step = if input.left() { -0.1 } else if input.right() { 0.1 } else { 0.0 };
                if step != 0.0 {
                    match OPTION_ITEMS.get(nav.selected) {
                        Some(OptionItem::SoundEffects) => actions.audio.sfx = step_volume(actions.audio.sfx, step, false),
                        Some(OptionItem::Music) => actions.audio.music = step_volume(actions.audio.music, step, false),
                        _ => {}
                    }
                }
            }
        }
        if input.confirm() && count > 0 {
            confirmed = Some(nav.selected);
        }
        back = input.back();
    }
    nav.selected = nav.selected.min(count.max(if nav.page == Page::Commanders { info.armies().len() } else { 1 }) - 1);

    let Ok(ctx) = contexts.ctx_mut() else { return };
    let mut hint: Option<&'static str> = None;
    theme::backdrop(ctx, "map_menu_backdrop", 110);
    egui::Area::new(egui::Id::new("map_menu"))
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .order(egui::Order::Tooltip)
        .show(ctx, |ui| {
            theme::card().show(ui, |ui| {
                let compact = theme::compact(ctx);
                let width = match nav.page {
                    Page::Main => 300.0,
                    Page::Units => 380.0,
                    Page::Intel => (200.0 + 130.0 * info.armies().len() as f32).max(460.0),
                    Page::Commanders | Page::Power(_) => 460.0,
                    Page::Options => 320.0,
                };
                ui.set_width(theme::menu_width(ctx, width));
                let footer = if compact { theme::screen_pixels(ctx, 52.0) } else { 0.0 };
                egui::ScrollArea::vertical().max_height((ctx.content_rect().height() - 64.0 - footer).max(0.0)).min_scrolled_height(0.0)
                    .auto_shrink([false, true]).show(ui, |ui| match nav.page {
                Page::Main => {
                    theme::heading_icon(ui, Some(Icon::Menu), &info.battle_config.day_label(info.turn_state.turn_number));
                    ui.label(theme::body(format!("{} · {}", info.battle_map.name,
                        info.weather.current.name()), 14.0).color(theme::INK_SOFT));
                    ui.add_space(4.0);
                    for (i, item) in main_items.iter().enumerate() {
                        let ready_units = my_units.iter().filter(|(u, _)| !u.exhausted).count();
                        let (label, detail, tone) = match item {
                            MainItem::Units => ("Units".to_string(), Some(format!("{} ready of {}", ready_units, my_units.len())), Tone::Normal),
                            MainItem::Intel => ("Intel".to_string(), Some("Armies, funds, properties".to_string()), Tone::Normal),
                            MainItem::Commanders => ("Commanders".to_string(), Some("Abilities and powers".to_string()), Tone::Normal),
                            MainItem::Power(PowerLevel::Super) => (co.super_power.name.clone(), Some("Super CO Power".to_string()), Tone::Normal),
                            MainItem::Power(_) => (co.power.as_ref().map_or(String::new(), |p| p.name.clone()), Some("CO Power".to_string()), Tone::Normal),
                            MainItem::Options => ("Options".to_string(), Some("Fog, controls, save, quit".to_string()), Tone::Normal),
                            MainItem::EndTurn => ("End turn".to_string(), None, Tone::Danger),
                        };
                        if matches!(item, MainItem::Options) {
                            ui.separator();
                        }
                        let icon = match item {
                            MainItem::Units => Icon::Paw,
                            MainItem::Intel => Icon::Scroll,
                            MainItem::Commanders => Icon::Crown,
                            MainItem::Power(_) => Icon::Star,
                            MainItem::Options => Icon::Gear,
                            MainItem::EndTurn => Icon::Hourglass,
                        };
                        let response = theme::menu_item_icon(ui, Some(icon), &label, detail.as_deref(), i == nav.selected, true, tone);
                        if nav.stepped && i == nav.selected { response.scroll_to_me(Some(egui::Align::Center)); }
                        if theme::pointer_selects(ui, &response) {
                            nav.selected = i;
                        }
                        if response.clicked() {
                            confirmed = Some(i);
                        }
                    }
                    hint = hint.or(hints(ui, &[("↑↓", "Choose"), ("Enter", "Select"), ("Esc", "Close")]));
                }
                Page::Units => {
                    heading(ui, "Units", &format!("{} in the field", my_units.len()));
                    if my_units.is_empty() {
                        ui.label(theme::body("No units yet. Build some at a workshop.", 15.0).color(theme::INK_SOFT));
                    }
                    {
                        for (i, (unit, (x, y))) in my_units.iter().enumerate() {
                            let mut detail = format!("{} HP", unit.display_hp());
                            if unit.exhausted {
                                detail.push_str(" · done");
                            }
                            if unit.has_cargo() {
                                detail.push_str(&format!(" · {} aboard", unit.cargo.len()));
                            }
                            detail.push_str(&format!(" · {}", game_data.terrain_name(
                                info.tiles.iter().find(|t| t.position.x == *x && t.position.y == *y)
                                    .map_or(crate::game::Terrain::Grass, |t| t.terrain))));
                            let tone = if unit.exhausted { Tone::Muted } else { Tone::Normal };
                            let response = theme::menu_item(ui, game_data.unit_name(unit.unit_type), Some(&detail), i == nav.selected, true, tone);
                            if i == nav.selected && nav.stepped {
                                response.scroll_to_me(Some(egui::Align::Center));
                            }
                            if theme::pointer_selects(ui, &response) {
                                nav.selected = i;
                            }
                            if response.clicked() {
                                confirmed = Some(i);
                            }
                        }
                    }
                    hint = hint.or(hints(ui, &[("↑↓", "Choose"), ("Enter", "Go to unit"), ("Esc", "Back")]));
                }
                Page::Intel => {
                    heading(ui, "Intel", &format!("Day {} · {}", info.turn_state.turn_number,
                        info.weather.current.name()));
                    // A campaign mission says what it asks of the player
                    if let Some(mission) = info.battle_map.mission.as_deref().and_then(|key| game_data.campaign.mission(key)) {
                        ui.horizontal(|ui| {
                            super::icons::icon(ui, Icon::Flag, 20.0);
                            ui.label(theme::bold(format!("Objective: {}", mission.objective.describe()), 16.0).color(theme::WOOD_DARK));
                        });
                        ui.add_space(4.0);
                    }
                    intel(ui, &info, &actions.commanders);
                    hint = hint.or(hints(ui, &[("Esc", "Back")]));
                }
                Page::Commanders => {
                    let army = info.armies().get(nav.selected).copied().unwrap_or(player);
                    commander_page(ui, &info, &actions.commanders, army);
                    hint = hint.or(hints(ui, &[("←→", "Other commander"), ("Esc", "Back")]));
                }
                Page::Power(level) => {
                    let power = if level == PowerLevel::Super { Some(&co.super_power) } else { co.power.as_ref() };
                    if let Some(power) = power {
                        theme::heading_icon(ui, Some(Icon::Star), &power.name);
                        ui.label(theme::bold(&co.name, 20.0));
                        ui.label(theme::body(&power.description, 19.0));
                        ui.add_space(8.0);
                        ui.label(theme::body("Lasts until your next turn. The charge is spent when activated.", 16.0).color(theme::INK_SOFT));
                    }
                }
                Page::Options => {
                    heading(ui, "Options", "");
                    for (i, item) in OPTION_ITEMS.iter().enumerate() {
                        let (label, detail, tone) = match item {
                            OptionItem::SoundEffects => (format!("Sound effects: {}", volume_bar(actions.audio.sfx)), Some("←→ to adjust"), Tone::Normal),
                            OptionItem::Music => (format!("Music: {}", volume_bar(actions.audio.music)), Some("←→ to adjust"), Tone::Normal),
                            OptionItem::Battles => (format!("Battle scenes: {}", actions.display.battle.name()), Some("Full, quick or off"), Tone::Normal),
                            OptionItem::Fog => (format!("Fog of war: {}", if actions.fog.enabled { "On" } else { "Off" }), None, Tone::Normal),
                            OptionItem::Controls => (format!("Controls: {}", actions.input_mode.name()), None, Tone::Normal),
                            OptionItem::Save if !info.players_turn() => ("Save game".to_string(), Some("On your turn"), Tone::Muted),
                            OptionItem::Save => ("Save game".to_string(), Some("Three slots · F5"), Tone::Normal),
                            OptionItem::Load => ("Load game".to_string(), Some("A slot or the autosave · F9"), Tone::Normal),
                            OptionItem::Title => ("Retreat to title".to_string(), Some("Abandons this battle"), Tone::Danger),
                        };
                        if *item == OptionItem::Title {
                            ui.separator();
                        }
                        let icon = match item {
                            OptionItem::SoundEffects => Icon::Bell,
                            OptionItem::Music => Icon::Note,
                            OptionItem::Battles => Icon::Swords,
                            OptionItem::Fog => Icon::Cloud,
                            OptionItem::Controls => Icon::Gamepad,
                            OptionItem::Save => Icon::Book,
                            OptionItem::Load => Icon::OpenBook,
                            OptionItem::Title => Icon::Door,
                        };
                        let response = theme::menu_item_icon(ui, Some(icon), &label, detail, i == nav.selected, true, tone);
                        if nav.stepped && i == nav.selected { response.scroll_to_me(Some(egui::Align::Center)); }
                        if theme::pointer_selects(ui, &response) {
                            nav.selected = i;
                        }
                        if response.clicked() {
                            confirmed = Some(i);
                        }
                    }
                    hint = hint.or(hints(ui, &[("↑↓", "Choose"), ("Enter", "Select"), ("Esc", "Back")]));
                }
                });
                if compact || matches!(nav.page, Page::Power(_)) {
                    ui.separator();
                    ui.horizontal(|ui| {
                        if let Page::Power(level) = nav.page {
                            if actions.commanders.can_activate(player, level, game_data)
                                && theme::key_hint_button(ui, "Enter", "Activate", false) { confirmed = Some(0); }
                        }
                        if nav.page == Page::Commanders
                            && theme::key_hint_button(ui, "←→", "Next commander", false) { hint = Some("←→"); }
                        let label = if nav.page == Page::Main { "Close" } else { "Back" };
                        if theme::key_hint_button(ui, "Esc", label, false) { hint = Some("Esc"); }
                    });
                }
            });
        });

    // Tapped hints: Esc backs out, Enter confirms, the arrows step
    match hint {
        Some("Esc") => back = true,
        Some("Enter") if count > 0 => confirmed = Some(nav.selected),
        Some("←→") => nav.selected = (nav.selected + 1) % info.armies().len().max(1),
        _ => {}
    }
    if back {
        if nav.page == Page::Main {
            menu.open = false;
        } else {
            // Back to the main page, on the entry that led here
            let from = match nav.page {
                Page::Units => MainItem::Units,
                Page::Intel => MainItem::Intel,
                Page::Commanders => MainItem::Commanders,
                Page::Power(level) => MainItem::Power(level),
                _ => MainItem::Options,
            };
            nav.page = Page::Main;
            nav.selected = main_items.iter().position(|&i| i == from).unwrap_or(0);
        }
        return;
    }
    let Some(index) = confirmed else { return };
    let open_page = |nav: &mut MenuNav, page| {
        nav.page = page;
        nav.selected = 0;
    };
    match nav.page {
        Page::Main => match main_items[index] {
            MainItem::Units => open_page(&mut nav, Page::Units),
            MainItem::Intel => open_page(&mut nav, Page::Intel),
            MainItem::Commanders => open_page(&mut nav, Page::Commanders),
            MainItem::Options => open_page(&mut nav, Page::Options),
            MainItem::Power(level) => open_page(&mut nav, Page::Power(level)),
            MainItem::EndTurn => {
                let ready = my_units.iter().filter(|(u, _)| !u.exhausted).count();
                if actions.end_confirmation.request(player, ready, [PowerLevel::Power, PowerLevel::Super].iter()
                    .any(|&level| actions.commanders.can_activate(player, level, game_data))) {
                    actions.end_turn.write(EndTurnRequest);
                }
                menu.open = false;
            }
        },
        Page::Units => {
            // Jump the cursor (and camera) to the unit
            let (_, (x, y)) = my_units[index];
            actions.cursor.x = x;
            actions.cursor.y = y;
            actions.cursor.follow = true;
            menu.open = false;
        }
        Page::Options => match OPTION_ITEMS[index] {
            OptionItem::SoundEffects => actions.audio.sfx = step_volume(actions.audio.sfx, 0.1, true),
            OptionItem::Music => actions.audio.music = step_volume(actions.audio.music, 0.1, true),
            OptionItem::Battles => actions.display.battle = actions.display.battle.cycle(),
            OptionItem::Fog => actions.fog.enabled = !actions.fog.enabled,
            OptionItem::Controls => *actions.input_mode = actions.input_mode.cycle(),
            // Saving waits for the player's own turn
            OptionItem::Save if !info.players_turn() => {}
            OptionItem::Save => {
                actions.saves.open(SaveMode::Save, true, None);
                menu.open = false;
            }
            OptionItem::Load => {
                actions.saves.open(SaveMode::Load, true, None);
                menu.open = false;
            }
            OptionItem::Title => {
                menu.open = false;
                actions.next_state.set(GameState::Menu);
            }
        },
        Page::Power(level) => {
            if info.players_turn() {
                if let Some(effects) = actions.commanders.activate_power(player, level, game_data) {
                    actions.power_events.write(PowerActivatedEvent { faction: player, level, effects });
                    menu.open = false;
                }
            }
        }
        Page::Intel | Page::Commanders => {}
    }
}

/// A 0..1 volume as a percentage, "Off" when silent
fn volume_bar(volume: f32) -> String {
    if volume <= 0.0 { "Off".to_string() } else { format!("{}%", (volume * 100.0).round()) }
}

/// Step a volume by `step`, wrapping past full back to silent when `wrap`
fn step_volume(volume: f32, step: f32, wrap: bool) -> f32 {
    let next = ((volume + step) * 10.0).round() / 10.0;
    if wrap && next > 1.0 + 1e-3 { 0.0 } else { next.clamp(0.0, 1.0) }
}

fn heading(ui: &mut egui::Ui, title: &str, detail: &str) {
    theme::heading(ui, title);
    if !detail.is_empty() {
        ui.label(theme::body(detail, 14.0).color(theme::INK_SOFT));
    }
}

/// The key hints under a page, tappable for touch and mouse players; returns
/// the key whose hint was pressed
fn hints(ui: &mut egui::Ui, keys: &[(&'static str, &str)]) -> Option<&'static str> {
    // Finger controls live in a fixed footer outside the scrollable content.
    if theme::compact(ui.ctx()) { return None; }
    ui.add_space(6.0);
    let mut pressed = None;
    ui.horizontal(|ui| {
        for (key, action) in keys {
            if theme::key_hint_button(ui, key, action, false) {
                pressed = Some(*key);
            }
        }
    });
    pressed
}

/// Side by side numbers for both armies, like AW's Intel screen
fn intel(ui: &mut egui::Ui, info: &MenuInfo, commanders: &Commanders) {
    let game_data = &*info.game_data;
    let armies = info.armies();
    let stats = |army: Faction| {
        let units: Vec<&Unit> = info.units.iter().filter(|(_, f, _)| f.faction == army).map(|(u, _, _)| u).collect();
        let value: u32 = units.iter()
            .map(|u| game_data.unit_stats(u.unit_type).cost * u.display_hp() as u32 / 10)
            .sum();
        let owned: Vec<&Tile> = info.tiles.iter().filter(|t| t.owner == Some(army)).collect();
        let co = commanders.get_bonuses(army, game_data);
        let income: i32 = owned.iter()
            .map(|t| (game_data.terrain_income(t.terrain) as i32 + co.mods.income).max(0))
            .sum();
        (units.len(), value, owned.len(), income.max(0) as u32)
    };
    let columns: Vec<_> = armies.iter().map(|&a| (a, stats(a))).collect();
    if ui.available_width() < 200.0 + 130.0 * armies.len() as f32 {
        for (army, (units, value, properties, income)) in &columns {
            theme::banner(ui, Some(Icon::Banner), game_data.faction_name(*army), theme::faction_color(game_data, *army));
            ui.label(theme::bold(&game_data.commander(commanders.get_active(*army)).name, 18.0));
            ui.label(theme::body(format!("{} funds · {} income / day", format_funds(info.funds.get(*army)), format_funds(*income)), 17.0));
            ui.label(theme::body(format!("{units} units · {properties} properties · {} army value", format_funds(*value)), 17.0));
            let full = commanders.power_cost(*army, PowerLevel::Super, game_data).unwrap_or(1).max(1);
            ui.label(theme::body(format!("Power meter: {}%", (commanders.get_charge(*army) * 100 / full).min(100)), 17.0));
            ui.add_space(8.0);
        }
        return;
    }
    theme::well().show(ui, |ui| {
        ui.set_width(ui.available_width());
        egui::Grid::new("intel").num_columns(armies.len() + 1).spacing([28.0, 6.0]).show(ui, |ui| {
            ui.label("");
            for (army, _) in &columns {
                ui.label(theme::bold(game_data.faction_name(*army), 16.0)
                    .color(theme::shade(theme::faction_color(game_data, *army), 0.75)));
            }
            ui.end_row();
            let row = |ui: &mut egui::Ui, icon: Icon, name: &str, values: Vec<String>| {
                ui.horizontal(|ui| {
                    super::icons::icon(ui, icon, 20.0);
                    ui.label(theme::body(name, 15.0).color(theme::INK_SOFT));
                });
                for v in values {
                    ui.label(theme::bold(v, 16.0));
                }
                ui.end_row();
            };
            row(ui, Icon::Crown, "Commander", armies.iter().map(|&a| game_data.commander(commanders.get_active(a)).name.clone()).collect());
            row(ui, Icon::Coin, "Funds", armies.iter().map(|&a| format_funds(info.funds.get(a))).collect());
            row(ui, Icon::Coin, "Income / day", columns.iter().map(|(_, s)| format_funds(s.3)).collect());
            row(ui, Icon::Flag, "Properties", columns.iter().map(|(_, s)| s.2.to_string()).collect());
            row(ui, Icon::Paw, "Units", columns.iter().map(|(_, s)| s.0.to_string()).collect());
            row(ui, Icon::Scroll, "Army value", columns.iter().map(|(_, s)| format_funds(s.1)).collect());
            row(ui, Icon::Star, "Power meter", armies.iter().map(|&a| {
                let full = commanders.power_cost(a, PowerLevel::Super, game_data).unwrap_or(1).max(1);
                format!("{}%", (commanders.get_charge(a) * 100 / full).min(100))
            }).collect());
        });
    });
}

/// One commander: portrait, abilities and both powers
fn commander_page(ui: &mut egui::Ui, info: &MenuInfo, commanders: &Commanders, army: Faction) {
    let game_data = &*info.game_data;
    let co_id = commanders.get_active(army);
    let co = game_data.commander(co_id);
    let color = theme::faction_color(game_data, army);
    ui.horizontal(|ui| {
        theme::portrait_facing(ui, 84.0, color, &co.name, info.portraits.get(co_id), info.battle_config.facing_left(army));
        ui.vertical(|ui| {
            ui.label(theme::display(&co.name, 28.0).color(theme::WOOD_DARK));
            ui.label(theme::bold(game_data.faction_name(army), 15.0).color(theme::shade(color, 0.75)));
            ui.label(theme::body(format!("Plays like {}", co.based_on), 13.0).color(theme::INK_SOFT));
        });
    });
    ui.add_space(4.0);
    ui.label(theme::body(&co.description, 15.0).color(theme::INK));
    ui.add_space(2.0);
    ui.horizontal_wrapped(|ui| {
        let bonuses = passive_bonuses(co, game_data);
        if bonuses.is_empty() {
            theme::chip(ui, "Balanced", theme::INK_SOFT);
        }
        for (text, positive) in bonuses {
            theme::chip(ui, &text, if positive { theme::LEAF } else { theme::BERRY });
        }
    });
    let active = commanders.active_power(army);
    let powers = co.power.iter().map(|p| (PowerLevel::Power, p, "CO Power"))
        .chain(std::iter::once((PowerLevel::Super, &co.super_power, "Super CO Power")));
    for (level, power, kind) in powers {
        ui.add_space(6.0);
        let status = if active == level { " · active" } else { "" };
        ui.label(theme::bold(format!("{} · {kind}, {} stars{status}", power.name, power.stars), 15.0).color(theme::WOOD_DARK));
        ui.label(theme::body(&power.description, 14.0).color(theme::INK_SOFT));
    }
}
