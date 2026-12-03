//! Quiet edge tabs reveal finger-sized commands only when they are needed.

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};
use super::{hud::HudContext, icons::{self, Icon}, input::MenuInput, theme};
use crate::game::{
    BattleScene, CameraZoom, Dialogue, EndTurnRequest, Faction, FactionMember,
    GridCursor, GridPosition, HandOver, MapMenu, ModalOpen, MovementHighlights,
    MovementPath, SelectUnitRequest, TurnBanner, TurnPhase, Unit,
};

#[derive(Resource, Default)]
pub struct EndTurnConfirmation {
    pub faction: Option<Faction>,
    shown: bool,
    end_selected: bool,
}

impl EndTurnConfirmation {
    /// End immediately only when no units or ready powers would be left unused.
    pub fn request(&mut self, faction: Faction, ready: usize, power_ready: bool) -> bool {
        *self = Self::default();
        if ready == 0 && !power_ready { return true; }
        self.faction = Some(faction);
        false
    }

    fn confirm(&mut self, current: Faction) -> bool {
        let requested = self.faction;
        *self = Self::default();
        requested == Some(current)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DockPage { Tools, Turn }

/// A drawer owns input until dismissed, so a closing tap cannot move a unit.
#[derive(Resource, Default)]
pub struct BattleDock {
    page: Option<DockPage>,
    faction: Option<Faction>,
    shown: bool,
    selected: usize,
}

impl BattleDock {
    pub fn is_open(&self) -> bool { self.page.is_some() }
    pub fn tools_open(&self) -> bool { self.page == Some(DockPage::Tools) }

    fn toggle(&mut self, page: DockPage, faction: Faction) {
        *self = if self.page == Some(page) { Self::default() }
            else { Self { page: Some(page), faction: Some(faction), ..default() } };
    }

    fn take_turn(&mut self, faction: Faction) -> bool {
        let valid = self.page == Some(DockPage::Turn) && self.faction == Some(faction);
        *self = Self::default();
        valid
    }
}

#[derive(Clone, Copy)]
enum DockAction { Menu, ZoomIn, ZoomOut, NextUnit, EndTurn }

#[derive(bevy::ecs::system::SystemParam)]
pub struct Controls<'w, 's> {
    confirmation: ResMut<'w, EndTurnConfirmation>,
    menu: ResMut<'w, MapMenu>,
    cursor: ResMut<'w, GridCursor>,
    highlights: ResMut<'w, MovementHighlights>,
    path: ResMut<'w, MovementPath>,
    zoom: ResMut<'w, CameraZoom>,
    end_turn: MessageWriter<'w, EndTurnRequest>,
    select_unit: MessageWriter<'w, SelectUnitRequest>,
    units: Query<'w, 's, (Entity, &'static Unit, &'static FactionMember, &'static GridPosition)>,
    banner: Res<'w, TurnBanner>,
    hand_over: Res<'w, HandOver>,
    scene: Res<'w, BattleScene>,
    dialogue: Res<'w, Dialogue>,
    commanders: Res<'w, crate::game::Commanders>,
    saves: Res<'w, super::saves::SaveMenu>,
}

pub fn draw_battle_controls(
    mut contexts: EguiContexts,
    hud: HudContext,
    modal: Res<ModalOpen>,
    input: MenuInput,
    mut controls: Controls,
    mut dock: ResMut<BattleDock>,
) {
    let faction = hud.turn.current_faction;
    let live = hud.battle_active() && !hud.is_ai_turn(&hud.turn)
        && hud.turn.phase == TurnPhase::Select && !controls.banner.playing()
        && controls.hand_over.faction.is_none() && !controls.scene.busy()
        && !controls.dialogue.active();
    if !live {
        *controls.confirmation = EndTurnConfirmation::default();
        *dock = BattleDock::default();
        return;
    }
    let Ok(ctx) = contexts.ctx_mut() else { return };
    if controls.menu.open || controls.saves.is_open() {
        *dock = BattleDock::default();
        return;
    }
    if dock.faction.is_some_and(|owner| owner != faction) { *dock = BattleDock::default(); }
    let mut ready: Vec<_> = controls.units.iter()
        .filter(|(_, u, f, _)| f.faction == faction && !u.exhausted)
        .map(|(e, _, _, p)| (e, (p.x, p.y))).collect();
    ready.sort_by_key(|(_, (x, y))| (*y, *x));
    let power = [crate::game::PowerLevel::Super, crate::game::PowerLevel::Power].into_iter()
        .find(|&level| controls.commanders.can_activate(faction, level, &hud.game_data));

    if let Some(requested) = controls.confirmation.faction {
        *dock = BattleDock::default();
        if requested != faction {
            *controls.confirmation = EndTurnConfirmation::default();
            return;
        }
        let accept = std::mem::replace(&mut controls.confirmation.shown, true);
        let mut end = false;
        let mut cancel = false;
        if accept {
            if input.left() || input.right() { controls.confirmation.end_selected = !controls.confirmation.end_selected; }
            cancel = input.back() || (input.confirm() && !controls.confirmation.end_selected);
            end = input.confirm() && controls.confirmation.end_selected;
        }
        theme::backdrop(ctx, "end_turn_backdrop", 100);
        egui::Area::new(egui::Id::new("end_turn_confirmation"))
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .order(egui::Order::Tooltip)
            .show(ctx, |ui| {
                theme::card().show(ui, |ui| {
                    ui.set_width(theme::screen_pixels(ctx, 330.0).min(ctx.content_rect().width() - 64.0));
                    theme::heading(ui, "End your turn?");
                    let noun = if ready.len() == 1 { "unit can" } else { "units can" };
                    if !ready.is_empty() { ui.label(theme::body(format!("{} {noun} still act.", ready.len()), 20.0)); }
                    if power.is_some() { ui.label(theme::body("Your CO power is ready.", 20.0).color(theme::LEAF)); }
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        let width = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
                        cancel |= button(ui, "Keep playing", width, false, true).clicked();
                        end |= button(ui, "End turn", width, true, true).clicked();
                    });
                });
            });
        if cancel {
            *controls.confirmation = EndTurnConfirmation::default();
        } else if end && controls.confirmation.confirm(faction) {
            finish_turn(&mut controls);
        }
        return;
    }
    if modal.0 && !dock.is_open() { return; }
    if let Some((unit, tile, attack)) = controls.path.touch_order {
        if controls.highlights.selected_unit == Some(unit) && !dock.is_open() {
            egui::Area::new(egui::Id::new("touch_order_hint"))
                .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -theme::screen_pixels(ctx, 72.0)))
                .interactable(false)
                .show(ctx, |ui| {
                    theme::card().show(ui, |ui| {
                        let verb = if attack { "attack" } else { "move" };
                        ui.label(theme::bold(format!("Tap ({}, {}) again to {verb}", tile.x + 1, tile.y + 1), 18.0));
                    });
                });
        }
    }

    let margin = theme::screen_pixels(ctx, 12.0);
    let gap = theme::screen_pixels(ctx, 8.0);
    let left = egui::Area::new(egui::Id::new("battle_tools"))
        .anchor(egui::Align2::LEFT_BOTTOM, egui::vec2(margin, -margin))
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            if edge_tab(ui, Icon::Menu, "Menu", dock.page == Some(DockPage::Tools), None).clicked() {
                dock.toggle(DockPage::Tools, faction);
            }
        });
    let right = egui::Area::new(egui::Id::new("battle_turn_controls"))
        .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-margin, -margin))
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                if controls.highlights.selected_unit.is_some()
                    && edge_tab(ui, Icon::Undo, "Cancel", false, None).clicked() {
                    *controls.highlights = MovementHighlights::default();
                    controls.path.clear();
                    *dock = BattleDock::default();
                }
                if let Some(level) = power {
                    if edge_tab(ui, Icon::Star, "Power", false, None).clicked() {
                        controls.menu.open = true;
                        controls.menu.preview_power = Some(level);
                        *dock = BattleDock::default();
                    }
                }
                if ready.is_empty() {
                    // The full action appears when it becomes the obvious next step.
                    if button_with_icon(ui, "End turn", theme::screen_pixels(ctx, 126.0), true, true, Some(Icon::Hourglass)).clicked() {
                        *dock = BattleDock::default();
                        if controls.confirmation.request(faction, 0, power.is_some()) { finish_turn(&mut controls); }
                    }
                } else if edge_tab(ui, Icon::Hourglass, "Turn", dock.page == Some(DockPage::Turn), Some(ready.len())).clicked() {
                    dock.toggle(DockPage::Turn, faction);
                }
            });
        });

    let tools_open = ctx.animate_bool_with_time(egui::Id::new("battle_tools_slide"), dock.page == Some(DockPage::Tools), 0.16);
    let turn_open = ctx.animate_bool_with_time(egui::Id::new("battle_turn_slide"), dock.page == Some(DockPage::Turn), 0.16);
    let Some(page) = dock.page else { return };
    let accept = std::mem::replace(&mut dock.shown, true);
    let actions = match page {
        DockPage::Tools => &[DockAction::Menu, DockAction::ZoomIn, DockAction::ZoomOut][..],
        DockPage::Turn => &[DockAction::NextUnit, DockAction::EndTurn][..],
    };
    if accept { input.step_vertical(&mut dock.selected, actions.len()); }
    let mut action = (accept && input.confirm()).then(|| actions[dock.selected]);
    let mut close = accept && input.back();
    let (align, sign, progress) = match page {
        DockPage::Tools => (egui::Align2::LEFT_BOTTOM, 1.0, tools_open),
        DockPage::Turn => (egui::Align2::RIGHT_BOTTOM, -1.0, turn_open),
    };
    let slide = theme::screen_pixels(ctx, 20.0) * (1.0 - progress);
    let panel = egui::Area::new(egui::Id::new("battle_command_drawer"))
        .anchor(align, egui::vec2(sign * (margin - slide), -theme::screen_pixels(ctx, 68.0)))
        .order(egui::Order::Tooltip)
        .show(ctx, |ui| {
            theme::card()
                .inner_margin(egui::Margin::same(10))
                .show(ui, |ui| {
                    ui.set_width(theme::screen_pixels(ctx, 220.0));
                    ui.spacing_mut().item_spacing.y = theme::screen_pixels(ctx, 4.0);
                    theme::heading(ui, if page == DockPage::Turn { "Your turn" } else { "Field tools" });
                    if page == DockPage::Turn {
                        let noun = if ready.len() == 1 { "unit" } else { "units" };
                        ui.label(theme::body(format!("{} {noun} can still act", ready.len()), 17.0).color(theme::INK_SOFT));
                    }
                    ui.add_space(4.0);
                    let height = (ctx.content_rect().height() - theme::screen_pixels(ctx, 92.0) - ui.min_rect().height() - 16.0).max(0.0);
                    egui::ScrollArea::vertical().max_height(height).min_scrolled_height(0.0).show(ui, |ui| {
                    for (i, &item) in actions.iter().enumerate() {
                        let (icon, label, detail, enabled) = match item {
                            DockAction::Menu => (Icon::Menu, "Battle menu", Some("Intel, powers, saves"), true),
                            DockAction::ZoomIn => (Icon::ZoomIn, "Zoom in", None, controls.zoom.current > controls.zoom.min + 0.001),
                            DockAction::ZoomOut => (Icon::ZoomOut, "Zoom out", None, controls.zoom.current < controls.zoom.max - 0.001),
                            DockAction::NextUnit => (Icon::Paw, "Next unit", None, !ready.is_empty()),
                            DockAction::EndTurn => (Icon::Hourglass, "End turn", Some("Unused units will wait"), true),
                        };
                        let response = command_row(ui, icon, label, detail, dock.selected == i, enabled);
                        if theme::pointer_selects(ui, &response) { dock.selected = i; }
                        if response.clicked() { action = Some(item); }
                        if dock.selected == i && (input.up() || input.down()) { response.scroll_to_me(Some(egui::Align::Center)); }
                    }
                    });
                });
        });
    // Outside taps dismiss only; never pass through to the board underneath.
    close |= accept && ctx.input(|i| i.pointer.any_click() && i.pointer.interact_pos().is_some_and(|p|
        !panel.response.rect.contains(p) && !left.response.rect.contains(p) && !right.response.rect.contains(p)));
    if close {
        *dock = BattleDock::default();
        return;
    }
    match action {
        Some(DockAction::Menu) => {
            *dock = BattleDock::default();
            controls.menu.open = true;
        }
        Some(DockAction::ZoomIn) => controls.zoom.current = (controls.zoom.current / 1.25).max(controls.zoom.min),
        Some(DockAction::ZoomOut) => controls.zoom.current = (controls.zoom.current * 1.25).min(controls.zoom.max),
        Some(DockAction::NextUnit) if !ready.is_empty() => {
            let selected = controls.highlights.selected_unit;
            let at = ready.iter().position(|(e, _)| Some(*e) == selected);
            let (entity, (x, y)) = ready[at.map_or(0, |i| (i + 1) % ready.len())];
            controls.cursor.x = x;
            controls.cursor.y = y;
            controls.cursor.visible = true;
            controls.cursor.follow = true;
            controls.select_unit.write(SelectUnitRequest(entity));
            *dock = BattleDock::default();
        }
        Some(DockAction::EndTurn) if dock.take_turn(faction) => {
            if controls.confirmation.request(faction, ready.len(), power.is_some()) { finish_turn(&mut controls); }
        },
        _ => {}
    }
}

/// The visual tab is quiet; its hit area remains 48 logical pixels square.
fn edge_tab(ui: &mut egui::Ui, icon: Icon, label: &str, open: bool, badge: Option<usize>) -> egui::Response {
    let px = |n| theme::screen_pixels(ui.ctx(), n);
    let size = px(48.0);
    let inset = px(2.0);
    let icon_size = px(22.0);
    let label_size = px(11.0);
    let (rect, response) = ui.allocate_exact_size(egui::Vec2::splat(size), egui::Sense::click());
    let hot = response.hovered() || response.is_pointer_button_down_on();
    let fill = if open { theme::FRAME_BLUE } else if hot { theme::GOLD_LIGHT } else { theme::PARCHMENT };
    let ink = if open { theme::IVORY } else { theme::FRAME_DARK };
    theme::pixel_panel(ui.painter(), rect.shrink(inset), fill, theme::FRAME_DARK);
    icons::paint(ui.painter(), egui::Rect::from_center_size(rect.center() - egui::vec2(0.0, size * 0.1), egui::Vec2::splat(icon_size)),
        if open { Icon::Close } else { icon }, ink);
    ui.painter().text(egui::pos2(rect.center().x, rect.bottom() - size * 0.2), egui::Align2::CENTER_CENTER,
        if open { "Close" } else { label }, egui::FontId::new(label_size, theme::bold_family()), ink);
    if let Some(count) = badge.filter(|_| !open) {
        let center = rect.right_top() + egui::vec2(-size * 0.12, size * 0.13);
        ui.painter().rect_filled(egui::Rect::from_center_size(center, egui::Vec2::splat(size * 0.34)), 0, theme::WOOD_DARK);
        ui.painter().text(center, egui::Align2::CENTER_CENTER, count.to_string(),
            egui::FontId::new(label_size, theme::bold_family()), theme::PARCHMENT);
    }
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, if open { "Close controls" } else { label }));
    if response.clicked() { theme::queue_sound(ui.ctx(), "menu_confirm"); }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn command_row(ui: &mut egui::Ui, icon: Icon, label: &str, detail: Option<&str>, selected: bool, enabled: bool) -> egui::Response {
    let height = theme::screen_pixels(ui.ctx(), 48.0);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), height),
        if enabled { egui::Sense::click() } else { egui::Sense::hover() });
    theme::row_background(ui.painter(), rect, enabled && selected, enabled && response.hovered());
    if selected && enabled { theme::selection_cursor(ui, rect); }
    let ink = if enabled { theme::INK } else { theme::INK_SOFT };
    let size = theme::screen_pixels(ui.ctx(), 22.0);
    icons::paint(ui.painter(), egui::Rect::from_center_size(egui::pos2(rect.left() + size + 18.0, rect.center().y), egui::Vec2::splat(size)), icon, ink);
    let x = rect.left() + size * 1.9 + 18.0;
    let title_y = rect.center().y - if detail.is_some() { theme::screen_pixels(ui.ctx(), 8.0) } else { 0.0 };
    theme::row_text(ui.painter(), egui::pos2(x, title_y), label,
        egui::FontId::new(theme::screen_pixels(ui.ctx(), 16.0), theme::bold_family()), ink, rect.right() - x - 8.0);
    if let Some(detail) = detail {
        theme::row_text(ui.painter(), egui::pos2(x, rect.center().y + theme::screen_pixels(ui.ctx(), 11.0)), detail,
            egui::FontId::proportional(theme::screen_pixels(ui.ctx(), 12.0)), theme::INK_SOFT, rect.right() - x - 8.0);
    }
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, label));
    if response.clicked() { theme::queue_sound(ui.ctx(), "menu_confirm"); }
    response
}

fn finish_turn(controls: &mut Controls) {
    *controls.highlights = MovementHighlights::default();
    controls.path.clear();
    controls.end_turn.write(EndTurnRequest);
}

fn button(ui: &mut egui::Ui, label: &str, width: f32, primary: bool, enabled: bool) -> egui::Response {
    button_with_icon(ui, label, width, primary, enabled, None)
}

fn button_with_icon(ui: &mut egui::Ui, label: &str, width: f32, primary: bool, enabled: bool, icon: Option<super::icons::Icon>) -> egui::Response {
    let height = theme::screen_pixels(ui.ctx(), 48.0);
    let sense = if enabled { egui::Sense::click() } else { egui::Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), sense);
    let pressed = response.is_pointer_button_down_on();
    let fill = if !enabled { theme::PARCHMENT_DEEP }
        else if pressed { theme::GOLD }
        else if primary { theme::FRAME_BLUE }
        else if response.hovered() { theme::GOLD_LIGHT } else { theme::PARCHMENT };
    theme::pixel_panel(ui.painter(), rect, fill, theme::WOOD_DARK);
    let mut center = rect.center();
    if let Some(icon) = icon {
        let size = theme::screen_pixels(ui.ctx(), 18.0);
        let icon_center = egui::pos2(rect.left() + theme::screen_pixels(ui.ctx(), 16.0), center.y);
        let ink = if primary && !pressed { theme::PARCHMENT } else { theme::WOOD };
        super::icons::paint(ui.painter(), egui::Rect::from_center_size(icon_center, egui::Vec2::splat(size)), icon, ink);
        center.x += theme::screen_pixels(ui.ctx(), 10.0);
    }
    ui.painter().text(center, egui::Align2::CENTER_CENTER, label,
        egui::FontId::new(theme::screen_pixels(ui.ctx(), 16.0), theme::bold_family()),
        if !enabled { theme::INK_SOFT } else if primary && !pressed { theme::PARCHMENT } else { theme::INK });
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, label));
    if response.clicked() { theme::queue_sound(ui.ctx(), "menu_confirm"); }
    response.on_hover_cursor(if enabled { egui::CursorIcon::PointingHand } else { egui::CursorIcon::Default })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turn_drawer_cannot_end_a_different_turn_or_consume_a_double_tap() {
        let mut dock = BattleDock::default();
        dock.toggle(DockPage::Tools, Faction::Western);
        assert!(!dock.take_turn(Faction::Western), "the tools drawer never ends a turn");
        dock.toggle(DockPage::Turn, Faction::Western);
        assert!(!dock.take_turn(Faction::Nether), "a stale drawer cannot end the next army's turn");
        dock.toggle(DockPage::Turn, Faction::Western);
        assert!(dock.take_turn(Faction::Western));
        assert!(!dock.take_turn(Faction::Western));
        assert!(!dock.is_open());
    }

    #[test]
    fn unused_units_require_confirmation_and_it_cannot_carry_into_another_turn() {
        let mut confirmation = EndTurnConfirmation::default();
        assert!(!confirmation.request(Faction::Western, 3, false));
        assert!(!confirmation.confirm(Faction::Nether));
        assert!(confirmation.faction.is_none());
        assert!(!confirmation.request(Faction::Western, 1, false));
        assert!(confirmation.confirm(Faction::Western));
        assert!(!confirmation.confirm(Faction::Western), "a double tap cannot end two turns");
        assert!(confirmation.request(Faction::Western, 0, false));
        assert!(!confirmation.request(Faction::Western, 0, true));
        assert!(confirmation.confirm(Faction::Western));
        assert!(confirmation.faction.is_none());
    }
}
