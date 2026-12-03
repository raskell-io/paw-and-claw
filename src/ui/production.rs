//! Unit production at owned bases

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};

use super::hud::format_funds;
use super::input::MenuInput;
use super::icons::{self, Icon};
use super::theme;
use crate::game::{
    spawn_unit_with_state, AiState, BattleConfig, Commanders, FactionFunds, GameData, GameMap, GameResult,
    ProductionState, SpriteAssets, TurnState, Unit, UnitType,
};

/// Read-only context for the production menu (separate from the HUD's, which
/// reads funds immutably)
#[derive(SystemParam)]
pub struct ProductionContext<'w> {
    game_data: Res<'w, GameData>,
    game_result: Res<'w, GameResult>,
    ai_state: Res<'w, AiState>,
    battle_config: Res<'w, BattleConfig>,
}

#[derive(SystemParam)]
pub struct UnitSpawner<'w, 's> {
    commands: Commands<'w, 's>,
    map: Res<'w, GameMap>,
    sprite_assets: Res<'w, SpriteAssets>,
    images: Res<'w, Assets<Image>>,
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<StandardMaterial>>,
    play: MessageWriter<'w, crate::game::PlaySfx>,
}

pub fn draw_production_menu(
    mut contexts: EguiContexts,
    ctx_res: ProductionContext,
    mut production: ResMut<ProductionState>,
    mut funds: ResMut<FactionFunds>,
    turn_state: Res<TurnState>,
    commanders: Res<Commanders>,
    unit_textures: Res<super::UnitTextures>,
    time: Res<Time>,
    mut spawner: UnitSpawner,
    input: MenuInput,
    mut selected: Local<usize>,
    mut shown: Local<bool>,
    mut shortfall: Local<Option<u32>>,
) {
    let ai_turn = ctx_res.ai_state.enabled && ctx_res.battle_config.is_ai_faction(turn_state.current_faction);
    if !production.active || ctx_res.game_result.game_over || ai_turn {
        production.active = false;
        *shown = false;
        return;
    }
    // Ignore the keypress that opened the menu
    let accept_input = std::mem::replace(&mut *shown, true);
    if !accept_input {
        *selected = 0;
        *shortfall = None;
    }

    let game_data: &GameData = &ctx_res.game_data;
    let faction = turn_state.current_faction;
    let co = commanders.get_bonuses(faction, game_data);
    let co_cost = co.cost();
    let available = funds.get(faction);
    // Everything this building makes (`builds` in terrain.ron), cheapest first
    let (bx, by) = production.base_position;
    let Some(building) = spawner.map.get(bx, by) else {
        production.active = false;
        return;
    };
    // Storehouses muster ground units like workshops under AW Hachi's Merchant Union
    let building = if co.mods.build_on_cities && building == crate::game::Terrain::Storehouse {
        crate::game::Terrain::Workshop
    } else {
        building
    };
    let roster: Vec<(UnitType, u32)> = game_data.buildable_units(building).into_iter()
        .map(|unit_type| (unit_type, game_data.production_cost(unit_type, co_cost)))
        .collect();
    if roster.is_empty() {
        production.active = false;
        return;
    }
    *selected = (*selected).min(roster.len() - 1);
    let mut moved_selection = false;

    let mut build: Option<usize> = None;
    let mut close = false;
    if accept_input {
        moved_selection = input.step_vertical(&mut selected, roster.len());
        if input.confirm() {
            build = Some(*selected);
        }
        close |= input.back();
    }

    let Ok(ctx) = contexts.ctx_mut() else { return };
    theme::backdrop(ctx, "production_backdrop", 110);
    egui::Area::new(egui::Id::new("production_menu"))
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .order(egui::Order::Tooltip)
        .show(ctx, |ui| {
            theme::card().show(ui, |ui| {
                ui.set_width(theme::menu_width(ctx, 440.0));
                let header = theme::banner(ui, Some(Icon::Banner), "Recruit", theme::FRAME_BLUE);
                ui.painter().text(egui::pos2(header.right() - 10.0, header.center().y), egui::Align2::RIGHT_CENTER,
                    format!("{} funds", format_funds(available)), egui::FontId::new(18.0, theme::bold_family()), theme::IVORY);
                if let Some(missing) = *shortfall {
                    theme::chip(ui, &format!("Need {} more funds", format_funds(missing)), theme::BERRY);
                }
                if co_cost < 1.0 {
                    theme::chip(ui, &format!("Commander discount {:.0}%", (1.0 - co_cost) * 100.0), theme::LEAF);
                }
                ui.add_space(6.0);

                let color = theme::faction_color(game_data, faction);
                // The highlighted unit marches in place, at the board's selected-unit pace
                let tick = (time.elapsed_secs() * 8.0) as u32;
                // Long rosters scroll, keeping the highlighted row in view
                let notices = usize::from(shortfall.is_some()) + usize::from(co_cost < 1.0);
                let details_height = if ctx.content_rect().height() > theme::screen_pixels(ctx, 350.0) { 54.0 } else { 0.0 };
                let list_height = (ctx.content_rect().height() - 112.0 - theme::target_height(ctx, 44.0)
                    - details_height - notices as f32 * 28.0).clamp(0.0, 5.5 * theme::target_height(ctx, 58.0));
                egui::ScrollArea::vertical().max_height(list_height).min_scrolled_height(0.0)
                    .auto_shrink([false, true]).show(ui, |ui| {
                    for (i, (unit_type, cost)) in roster.iter().enumerate() {
                        let affordable = available >= *cost;
                        let sprite = unit_textures.get(faction, *unit_type)
                            .map(|(texture, frames)| (texture, if i == *selected { tick % frames } else { 0 }, frames));
                        let response = roster_row(ui, game_data, *unit_type, *cost, color, sprite, affordable, i == *selected);
                        if i == *selected && moved_selection {
                            response.scroll_to_me(Some(egui::Align::Center));
                        }
                        if theme::pointer_selects(ui, &response) {
                            *selected = i;
                        }
                        if response.clicked() {
                            *selected = i;
                            *shortfall = None;
                        }
                    }
                });

                ui.add_space(6.0);
                if details_height > 0.0 {
                    ui.add_sized([ui.available_width(), details_height - 4.0], egui::Label::new(
                        theme::body(&game_data.unit(roster[*selected].0).description, 16.0)).wrap());
                }
                ui.horizontal(|ui| {
                    if theme::key_hint_button(ui, "Enter", "Recruit", false) { build = Some(*selected); }
                    if theme::compact(ui.ctx()) {
                        if theme::key_hint_button(ui, "Esc", "Close", false) { close = true; }
                        return;
                    }
                    theme::key_hint(ui, "↑↓", "Choose", false);
                    theme::key_hint(ui, "Esc", "Close", false);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Close").clicked() {
                            close = true;
                        }
                    });
                });
            });
        });

    if let Some(i) = build {
        let (unit_type, cost) = roster[i];
        *shortfall = cost.checked_sub(available).filter(|&m| m > 0);
        if funds.spend(faction, cost) {
            let (x, y) = production.base_position;
            // Fresh units can't act on the turn they're built
            let mut unit = Unit::new(unit_type, game_data);
            unit.exhausted = true;
            let s = &mut spawner;
            spawn_unit_with_state(&mut s.commands, &s.map, &mut s.meshes, &mut s.materials, &s.sprite_assets,
                &s.images, game_data, faction, unit, x, y);
            info!("Built {:?} at ({}, {}) for {} funds", unit_type, x, y, cost);
            spawner.play.write(crate::game::PlaySfx("build"));
            close = true;
        } else {
            spawner.play.write(crate::game::PlaySfx("error"));
        }
    }
    if close {
        production.active = false;
        production.base_entity = None;
    }
}

fn roster_row(
    ui: &mut egui::Ui,
    game_data: &GameData,
    unit_type: UnitType,
    cost: u32,
    faction_color: egui::Color32,
    sprite: Option<(egui::TextureId, u32, u32)>,
    affordable: bool,
    selected: bool,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), theme::target_height(ui.ctx(), 58.0)), egui::Sense::click());
    let painter = ui.painter();
    theme::row_background(painter, rect, selected, response.hovered());
    if selected { theme::selection_cursor(ui, rect); }

    let data = game_data.unit(unit_type);
    let stats = &data.stats;
    let token = egui::pos2(rect.left() + 50.0, rect.center().y);
    let token_color = if affordable { faction_color } else { theme::shade(faction_color, 0.5) };
    if let Some((texture, frame, frames)) = sprite {
        // The unit's own map sprite (one frame of its strip) on a square faction tile.
        painter.rect_filled(egui::Rect::from_center_size(token, egui::Vec2::splat(40.0)), 0,
            theme::shade(token_color, 0.65));
        let size = 48.0; // 1.5x the 32px sprite
        let uv_width = 1.0 / frames.max(1) as f32;
        let uv = egui::Rect::from_min_max(egui::pos2(frame as f32 * uv_width, 0.0), egui::pos2((frame + 1) as f32 * uv_width, 1.0));
        let tint = if affordable { egui::Color32::WHITE } else { egui::Color32::from_gray(120) };
        painter.image(texture, egui::Rect::from_center_size(token, egui::vec2(size, size)), uv, tint);
    } else {
        theme::pixel_panel(painter, egui::Rect::from_center_size(token, egui::Vec2::splat(36.0)),
            token_color, theme::shade(token_color, 0.5));
        painter.text(token + egui::vec2(0.0, 1.0), egui::Align2::CENTER_CENTER, data.symbol.to_string(),
            egui::FontId::new(20.0, theme::title_family()), theme::PARCHMENT);
    }

    let ink = if affordable { theme::INK } else { theme::INK_SOFT };
    let x = rect.left() + 78.0;
    theme::row_text(painter, egui::pos2(x, rect.top() + 18.0), &data.name,
        egui::FontId::new(18.0, theme::bold_family()), ink, rect.right() - x - 104.0);
    let (min_r, max_r) = stats.attack_range;
    let range = if min_r == max_r { format!("{min_r}") } else { format!("{min_r}–{max_r}") };
    // Move and range as icons, then the description, clear of the price column
    let text_clip = egui::Rect::from_min_max(rect.min, egui::pos2(rect.right() - 104.0, rect.bottom()));
    let clipped = painter.with_clip_rect(text_clip);
    let line_y = rect.top() + 39.0;
    let mut cx = x;
    for (icon, value) in [(Icon::Boot, stats.movement.to_string()), (Icon::Target, range)] {
        icons::paint(&clipped, egui::Rect::from_center_size(egui::pos2(cx + 8.0, line_y), egui::vec2(17.0, 17.0)), icon, icon.color());
        let text = clipped.text(egui::pos2(cx + 19.0, line_y), egui::Align2::LEFT_CENTER, value,
            egui::FontId::new(14.0, theme::bold_family()), ink);
        cx = text.right() + 10.0;
    }
    theme::row_text(&clipped, egui::pos2(cx, line_y), &data.description,
        egui::FontId::proportional(14.0), theme::INK_SOFT, text_clip.right() - cx);

    let price = painter.text(egui::pos2(rect.right() - 12.0, rect.center().y), egui::Align2::RIGHT_CENTER, format_funds(cost),
        egui::FontId::new(18.0, theme::bold_family()), if affordable { theme::WOOD_DARK } else { theme::BERRY });
    icons::paint(painter, egui::Rect::from_center_size(egui::pos2(price.left() - 12.0, rect.center().y), egui::vec2(20.0, 20.0)),
        Icon::Coin, Icon::Coin.color());

    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}
