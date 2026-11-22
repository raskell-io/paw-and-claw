//! Title screen

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};

use super::icons::Icon;
use super::input::MenuInput;
use super::theme::{self, Tone};
use crate::states::GameState;

struct MenuEntry {
    icon: Icon,
    label: &'static str,
    detail: String,
    target: Option<MenuTarget>,
}

#[derive(Clone)]
enum MenuTarget {
    State(GameState),
    /// The campaign's mission list
    Campaign,
    /// The load screen, on the newest save
    Continue,
    Quit,
}

fn entries(continue_detail: Option<&str>, campaign_detail: String) -> Vec<MenuEntry> {
    let mut entries = Vec::new();
    // Continue leads when there's a battle to go back to
    if let Some(detail) = continue_detail {
        entries.push(MenuEntry { icon: Icon::OpenBook, label: "Continue", detail: detail.to_string(), target: Some(MenuTarget::Continue) });
    }
    entries.extend([
        MenuEntry { icon: Icon::Banner, label: "Campaign", detail: campaign_detail, target: Some(MenuTarget::Campaign) },
        MenuEntry { icon: Icon::Swords, label: "Skirmish", detail: "Pick a faction, a commander and a map".into(), target: Some(MenuTarget::State(GameState::Battle)) },
        MenuEntry { icon: Icon::Quill, label: "Map Editor", detail: "Paint your own battlefield".into(), target: Some(MenuTarget::State(GameState::Editor)) },
    ]);
    // Browsers own the tab lifecycle, so only offer Quit on native
    if cfg!(not(target_arch = "wasm32")) {
        entries.push(MenuEntry { icon: Icon::Door, label: "Quit", detail: "Back to the burrow".into(), target: Some(MenuTarget::Quit) });
    }
    entries
}

/// Whether `PAW_BARE` is set: the title screen then draws none of its UI (title,
/// menu, forest frame, hints), only the live diorama behind it. Desktop dev aid
fn bare_title() -> bool {
    static BARE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *BARE.get_or_init(|| std::env::var_os("PAW_BARE").is_some())
}

pub fn draw_main_menu(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<GameState>>,
    mut exit: MessageWriter<AppExit>,
    input: MenuInput,
    time: Res<Time>,
    boot: Res<crate::states::BootSequence>,
    mut save_menu: ResMut<super::saves::SaveMenu>,
    save_index: Res<crate::game::SaveIndex>,
    game_data: Res<crate::game::GameData>,
    progress: Res<crate::game::CampaignProgress>,
    mut setup: ResMut<super::BattleSetupState>,
    mut selected: Local<usize>,
    mut shown: Local<bool>,
) {
    // The opening sequence comes first (ui/boot.rs); the load screen sits on top
    if boot.stage != crate::states::BootStage::Menu || save_menu.blocks_input() {
        *shown = false;
        return;
    }
    // PAW_BARE=1 leaves the diorama on its own, for captures of the title screen
    if bare_title() {
        return;
    }
    // The button that left the title screen must not also pick an entry
    let accept_input = std::mem::replace(&mut *shown, true);
    let newest = save_index.newest();
    let continue_detail = newest.map(|(_, s)| format!("Day {} · {} · {}", s.day, s.map, crate::game::time_ago(s.saved_at)));
    // Where the story stands
    let campaign = &game_data.campaign;
    let campaign_detail = match progress.next(campaign) {
        Some(0) => campaign.tagline.clone(),
        Some(i) => format!("Mission {} of {} · {}", i + 1, campaign.missions.len(), campaign.missions[i].name),
        None => "Complete · replay any mission".to_string(),
    };
    let entries = entries(continue_detail.as_deref(), campaign_detail);
    let enabled: Vec<usize> = (0..entries.len()).filter(|&i| entries[i].target.is_some()).collect();
    // Keyboard/gamepad navigation skips disabled entries
    let mut pos = enabled.iter().position(|&i| i == *selected).unwrap_or(0);
    let moved_selection = accept_input && input.step_vertical(&mut pos, enabled.len());
    *selected = enabled[pos];

    let mut activate = (accept_input && input.confirm()).then_some(*selected);

    let Ok(ctx) = contexts.ctx_mut() else { return };
    egui::CentralPanel::default().frame(egui::Frame::NONE).show(ctx, |ui| {
        let screen = ui.max_rect();
        theme::forest_frame(ui.painter(), screen, time.elapsed_secs());

        // On a short landscape screen the title sits beside the menu. Keep
        // every row at finger size and let the list scroll within its card.
        let compact = theme::compact(ctx);
        let side_by_side = screen.width() > screen.height() * 1.35;
        let card_width = 350.0_f32.min(screen.width() - 48.0);
        let title_pos = if side_by_side {
            egui::pos2(screen.left() + (screen.width() - card_width - 48.0) / 2.0, screen.center().y - 48.0)
        } else {
            egui::pos2(screen.center().x, screen.top() + if compact { 64.0 } else { screen.height() * 0.2 })
        };
        let title_font = egui::FontId::new(if compact { 64.0 } else { 84.0 }, theme::title_family());
        ui.painter().text(title_pos + egui::vec2(0.0, 4.0), egui::Align2::CENTER_CENTER, "Paw & Claw",
            title_font.clone(), egui::Color32::from_black_alpha(140));
        ui.painter().text(title_pos, egui::Align2::CENTER_CENTER, "Paw & Claw", title_font, theme::PARCHMENT);
        ui.painter().text(title_pos + egui::vec2(0.0, if compact { 46.0 } else { 58.0 }), egui::Align2::CENTER_CENTER,
            "Tactics of the Woodland Realms", egui::FontId::new(22.0, theme::display_family()), theme::GOLD_LIGHT);

        let card_top = if side_by_side { screen.top() + if compact { 24.0 } else { screen.height() * 0.28 } }
            else { title_pos.y + if compact { 82.0 } else { 110.0 } };
        let card_left = if side_by_side { screen.right() - card_width - 24.0 } else { screen.center().x - card_width / 2.0 };
        let card_rect = egui::Rect::from_min_max(
            egui::pos2(card_left, card_top),
            egui::pos2(card_left + card_width, screen.bottom() - if side_by_side { 24.0 } else { 64.0 }),
        );
        let mut card_ui = ui.new_child(egui::UiBuilder::new().max_rect(card_rect));
        theme::card().show(&mut card_ui, |ui| {
            ui.set_width(card_width - 28.0);
            theme::heading_icon(ui, Some(Icon::Menu), "Main menu");
            egui::ScrollArea::vertical().id_salt("main_menu_entries")
                .max_height((card_rect.height() - 60.0).max(0.0))
                .min_scrolled_height(0.0).auto_shrink([false, true]).show(ui, |ui| {
                for (i, entry) in entries.iter().enumerate() {
                    let response = theme::menu_item_icon(ui, Some(entry.icon), entry.label,
                        if side_by_side { None } else { Some(&entry.detail) }, i == *selected,
                        entry.target.is_some(), Tone::Normal);
                    if i == *selected && (moved_selection || !accept_input) {
                        response.scroll_to_me(Some(egui::Align::Center));
                    }
                    if theme::pointer_selects(ui, &response) && entry.target.is_some() {
                        *selected = i;
                    }
                    if response.clicked() {
                        activate = Some(i);
                    }
                }
            });
        });

        // A separate help window keeps the command list short and readable.
        // Narrow portrait layouts retain the descriptions directly below it.
        if side_by_side {
            let width = (card_left - screen.left() - 64.0).min(480.0);
            let help_rect = egui::Rect::from_min_size(
                egui::pos2(title_pos.x - width / 2.0, title_pos.y + if compact { 78.0 } else { 96.0 }),
                egui::vec2(width, 70.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(help_rect), |ui| {
                theme::hud_card().show(ui, |ui| {
                    ui.set_width(width - 24.0);
                    let mut job = egui::text::LayoutJob::simple(entries[*selected].detail.clone(),
                        egui::FontId::proportional(17.0), theme::INK, ui.available_width());
                    job.wrap.max_rows = 2;
                    ui.label(ui.painter().layout_job(job));
                });
            });
        }

        // Controls hint along the bottom
        let hint_width = if side_by_side { card_left - screen.left() - 48.0 } else { screen.width() - 48.0 };
        let hint_rect = egui::Rect::from_min_size(egui::pos2(screen.left() + 24.0, screen.bottom() - 58.0), egui::vec2(hint_width, 30.0));
        ui.scope_builder(egui::UiBuilder::new().max_rect(hint_rect), |ui| {
            if compact {
                ui.label(theme::body("Tap to choose · swipe to scroll", 16.0).color(theme::PARCHMENT));
                return;
            }
            ui.horizontal(|ui| {
                theme::key_hint(ui, "↑↓", "Choose", true);
                theme::key_hint(ui, "Enter", "Select", true);
            });
        });
        let version_x = if side_by_side { card_left - 24.0 } else { screen.right() - 24.0 };
        ui.painter().text(egui::pos2(version_x, screen.bottom() - 26.0), egui::Align2::RIGHT_CENTER,
            concat!("v", env!("CARGO_PKG_VERSION")), egui::FontId::proportional(14.0), theme::PARCHMENT.gamma_multiply(0.6));
    });

    if let Some(i) = activate {
        match entries[i].target.clone() {
            Some(MenuTarget::State(state)) => {
                setup.campaign = false;
                next_state.set(state);
            }
            Some(MenuTarget::Campaign) => {
                setup.campaign = true;
                next_state.set(GameState::Battle);
            }
            Some(MenuTarget::Continue) => {
                save_menu.open(super::saves::SaveMode::Load, false, newest.map(|(slot, _)| slot));
            }
            Some(MenuTarget::Quit) => {
                exit.write(AppExit::Success);
            }
            None => {}
        }
    }
}
