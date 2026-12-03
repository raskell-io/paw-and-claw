//! Handheld tactics menus: ivory paper, blue enamel frames and gold cursors.
//!
//! Palette follows `assets/sprites/prompts/palette.md` and the art direction
//! ("charming woodland warfare ... storybook presentation"). Fonts are
//! Pixel Operator (CC0) for interface text, Alegreya (OFL) for the title mark.
//! Both are embedded so WASM builds stay one file; licenses are in `assets/fonts/`.

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};
use egui::{Color32, CornerRadius, FontFamily, FontId, Margin, RichText, Stroke, TextStyle};
use std::sync::Arc;

use crate::game::{Faction, GameData};

// ============================================================================
// PALETTE
// ============================================================================

/// Panel paper
pub const PARCHMENT: Color32 = Color32::from_rgb(0xF3, 0xE6, 0xC8);
/// Recessed areas on parchment (rows, wells)
pub const PARCHMENT_DEEP: Color32 = Color32::from_rgb(0xE7, 0xD5, 0xAD);
/// Main text
pub const INK: Color32 = Color32::from_rgb(0x3B, 0x2A, 0x1E);
/// Secondary text
pub const INK_SOFT: Color32 = Color32::from_rgb(0x7A, 0x63, 0x4C);
/// Frames, borders, primary buttons
pub const WOOD: Color32 = Color32::from_rgb(0x7A, 0x4F, 0x2C);
pub const WOOD_DARK: Color32 = Color32::from_rgb(0x4E, 0x32, 0x1C);
/// Selection and highlights
pub const GOLD: Color32 = Color32::from_rgb(0xD9, 0xA4, 0x41);
pub const GOLD_LIGHT: Color32 = Color32::from_rgb(0xF2, 0xCF, 0x73);
/// Positive values (healing, damage dealt, bonuses)
pub const LEAF: Color32 = Color32::from_rgb(0x4E, 0x7F, 0x2E);
/// Danger (damage taken, destroy, surrender)
pub const BERRY: Color32 = Color32::from_rgb(0xB0, 0x3E, 0x2A);
/// Informational accents
pub const SKY: Color32 = Color32::from_rgb(0x3F, 0x72, 0x9B);
/// GBA-style window trim, kept separate from the woodland terrain palette.
pub const FRAME_DARK: Color32 = Color32::from_rgb(0x20, 0x30, 0x50);
pub const FRAME_BLUE: Color32 = Color32::from_rgb(0x46, 0x65, 0x99);
pub const FRAME_LIGHT: Color32 = Color32::from_rgb(0xA3, 0xC2, 0xDB);
pub const IVORY: Color32 = Color32::from_rgb(0xFF, 0xF7, 0xD6);


/// Stroke with a concrete f32 width (egui's `Stroke::new` is generic over the width)
pub fn stroke(width: f32, color: Color32) -> Stroke {
    Stroke::new(width, color)
}

/// Convert a Bevy color (e.g. faction color from GameData) to egui
pub fn to_egui(color: Color) -> Color32 {
    let c = color.to_srgba();
    Color32::from_rgb((c.red * 255.0) as u8, (c.green * 255.0) as u8, (c.blue * 255.0) as u8)
}

pub fn faction_color(game_data: &GameData, faction: Faction) -> Color32 {
    to_egui(game_data.faction_color(faction))
}

/// Darker shade of a color, for borders and text on faction banners
pub fn shade(color: Color32, factor: f32) -> Color32 {
    let f = |c: u8| (c as f32 * factor).clamp(0.0, 255.0) as u8;
    Color32::from_rgb(f(color.r()), f(color.g()), f(color.b()))
}

// ============================================================================
// FONTS & STYLE
// ============================================================================

const FONT_BODY: &str = "pixel-operator";
const FONT_BOLD: &str = "pixel-operator-bold";
const FONT_DISPLAY: &str = "pixel-operator-sc-bold";
const FONT_TITLE: &str = "alegreya-sc-black";

/// Bold body text family
pub fn bold_family() -> FontFamily {
    FontFamily::Name(FONT_BOLD.into())
}

/// Small-caps display family for headings
pub fn display_family() -> FontFamily {
    FontFamily::Name(FONT_DISPLAY.into())
}

/// Heaviest small-caps family for the game title
pub fn title_family() -> FontFamily {
    FontFamily::Name(FONT_TITLE.into())
}

pub fn display(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).font(FontId::new(size, display_family()))
}

pub fn bold(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).font(FontId::new(size, bold_family()))
}

pub fn body(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).font(FontId::proportional(size))
}

/// Install fonts and visuals once egui is ready
pub fn apply_theme(mut contexts: EguiContexts, scale: Res<super::UiScale>, mut applied: Local<bool>) {
    let Ok(ctx) = contexts.ctx_mut() else { return };
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("logical_ui_scale"), scale.0));
    if *applied {
        return;
    }
    ctx.set_fonts(fonts());
    ctx.all_styles_mut(style);
    *applied = true;
}

/// Convert logical screen pixels to UI points, independent of Retina density.
/// Small-window scaling must never shrink a finger target below 44 pixels.
pub fn screen_pixels(ctx: &egui::Context, pixels: f32) -> f32 {
    let scale = ctx.data(|d| d.get_temp::<f32>(egui::Id::new("logical_ui_scale"))).unwrap_or(1.0);
    pixels / scale
}

pub fn compact(ctx: &egui::Context) -> bool {
    ctx.content_rect().height() < screen_pixels(ctx, 540.0)
        || ctx.content_rect().width() < screen_pixels(ctx, 700.0)
}

/// Content width inside a card, leaving its frame and a small screen gutter.
pub fn menu_width(ctx: &egui::Context, preferred: f32) -> f32 {
    preferred.min((ctx.content_rect().width() - 28.0 - screen_pixels(ctx, 16.0)).max(1.0))
}

pub fn target_height(ctx: &egui::Context, preferred: f32) -> f32 {
    if compact(ctx) { preferred.max(screen_pixels(ctx, 44.0)) } else { preferred }
}

fn fonts() -> egui::FontDefinitions {
    let mut fonts = egui::FontDefinitions::default();
    let mut add = |name: &str, bytes: &'static [u8]| {
        fonts.font_data.insert(name.to_owned(), Arc::new(egui::FontData::from_static(bytes)));
    };
    add(FONT_BODY, include_bytes!("../../assets/fonts/PixelOperator.ttf"));
    add(FONT_BOLD, include_bytes!("../../assets/fonts/PixelOperator-Bold.ttf"));
    add(FONT_DISPLAY, include_bytes!("../../assets/fonts/PixelOperatorSC-Bold.ttf"));
    add(FONT_TITLE, include_bytes!("../../assets/fonts/AlegreyaSC-Black.ttf"));

    // egui's default fonts stay as fallbacks for symbols and emoji
    let fallbacks = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let family = |primary: &str| {
        let mut list = vec![primary.to_owned()];
        list.extend(fallbacks.iter().cloned());
        list
    };
    fonts.families.insert(FontFamily::Proportional, family(FONT_BODY));
    fonts.families.insert(bold_family(), family(FONT_BOLD));
    fonts.families.insert(display_family(), family(FONT_DISPLAY));
    fonts.families.insert(title_family(), family(FONT_TITLE));
    fonts
}

fn style(style: &mut egui::Style) {
    style.text_styles = [
        (TextStyle::Small, FontId::proportional(13.0)),
        (TextStyle::Body, FontId::proportional(17.0)),
        (TextStyle::Button, FontId::new(17.0, bold_family())),
        (TextStyle::Heading, FontId::new(26.0, display_family())),
        (TextStyle::Monospace, FontId::monospace(14.0)),
    ]
    .into();

    style.spacing.item_spacing = egui::vec2(8.0, 4.0);
    style.spacing.button_padding = egui::vec2(14.0, 6.0);
    style.spacing.window_margin = Margin::same(16);
    style.interaction.selectable_labels = false;
    style.spacing.scroll = egui::style::ScrollStyle::solid();
    style.spacing.scroll.bar_width = 8.0;
    style.spacing.scroll.handle_min_length = 24.0;
    style.spacing.scroll.foreground_color = true;

    let v = &mut style.visuals;
    v.dark_mode = false;
    v.override_text_color = Some(INK);
    v.panel_fill = PARCHMENT;
    v.window_fill = PARCHMENT;
    v.window_stroke = stroke(2.0, FRAME_DARK);
    v.window_corner_radius = CornerRadius::ZERO;
    v.window_shadow = pixel_shadow();
    v.popup_shadow = pixel_shadow();
    v.menu_corner_radius = CornerRadius::ZERO;
    v.faint_bg_color = PARCHMENT_DEEP;
    v.extreme_bg_color = PARCHMENT_DEEP;
    v.selection.bg_fill = GOLD_LIGHT;
    v.selection.stroke = stroke(1.0, WOOD_DARK);

    let radius = CornerRadius::ZERO;
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = PARCHMENT;
    w.noninteractive.weak_bg_fill = PARCHMENT;
    w.noninteractive.bg_stroke = stroke(1.0, Color32::from_rgb(0xC9, 0xAE, 0x7E));
    w.noninteractive.fg_stroke = stroke(1.0, INK);
    w.noninteractive.corner_radius = radius;

    w.inactive.bg_fill = PARCHMENT_DEEP;
    w.inactive.weak_bg_fill = PARCHMENT_DEEP;
    w.inactive.bg_stroke = stroke(1.0, FRAME_BLUE);
    w.inactive.fg_stroke = stroke(1.0, INK);
    w.inactive.corner_radius = radius;

    w.hovered.bg_fill = GOLD_LIGHT;
    w.hovered.weak_bg_fill = GOLD_LIGHT;
    w.hovered.bg_stroke = stroke(1.5, WOOD);
    w.hovered.fg_stroke = stroke(1.5, INK);
    w.hovered.corner_radius = radius;
    w.hovered.expansion = 0.0;

    w.active.bg_fill = GOLD;
    w.active.weak_bg_fill = GOLD;
    w.active.bg_stroke = stroke(1.5, WOOD_DARK);
    w.active.fg_stroke = stroke(1.5, INK);
    w.active.corner_radius = radius;

    w.open = w.active;
}

// ============================================================================
// FRAMES
// ============================================================================

fn pixel_shadow() -> egui::Shadow {
    egui::Shadow { offset: [3, 3], blur: 0, spread: 0, color: FRAME_DARK }
}

fn stepped_rect(mesh: &mut egui::Mesh, rect: egui::Rect, cut: f32, color: Color32) {
    if !rect.is_positive() { return; }
    let cut = cut.min(rect.width() * 0.25).min(rect.height() * 0.25);
    mesh.add_colored_rect(rect.shrink2(egui::vec2(cut, 0.0)), color);
    for x in [rect.left(), rect.right() - cut] {
        mesh.add_colored_rect(egui::Rect::from_min_size(egui::pos2(x, rect.top() + cut),
            egui::vec2(cut, rect.height() - cut * 2.0)), color);
    }
}

fn pixel_geometry(painter: &egui::Painter, rect: egui::Rect) -> (egui::Rect, f32) {
    let d = painter.ctx().pixels_per_point();
    (egui::Rect::from_min_max((rect.min * d).round() / d, (rect.max * d).round() / d),
        (2.0 * d).round().max(1.0) / d)
}

/// Solid meshes avoid antialiasing seams between the tiny border steps.
pub fn pixel_panel(painter: &egui::Painter, rect: egui::Rect, fill: Color32, border: Color32) {
    let (rect, p) = pixel_geometry(painter, rect);
    let mut mesh = egui::Mesh::default();
    stepped_rect(&mut mesh, rect, p, border);
    stepped_rect(&mut mesh, rect.shrink(p), p, fill.lerp_to_gamma(IVORY, 0.55));
    stepped_rect(&mut mesh, rect.shrink(p * 2.0), 0.0, fill);
    mesh.add_colored_rect(egui::Rect::from_min_max(rect.left_bottom() + egui::vec2(p * 2.0, -p * 2.0),
        rect.right_bottom() - egui::vec2(p * 2.0, p)), shade(fill, 0.75));
    painter.add(mesh);
}

/// egui lays out the content; one mesh paints a stepped, double-lined window
/// behind it. The geometry stays the same as the old cards on small screens.
pub struct MenuFrame {
    layout: egui::Frame,
    accent: Color32,
    fill: Color32,
}

impl MenuFrame {
    pub fn inner_margin(mut self, margin: impl Into<Margin>) -> Self {
        self.layout = self.layout.inner_margin(margin); self
    }
    pub fn stroke(mut self, border: Stroke) -> Self {
        self.accent = border.color;
        self.layout = self.layout.stroke(stroke(border.width, Color32::TRANSPARENT)); self
    }
    pub fn fill(mut self, fill: Color32) -> Self { self.fill = fill; self }
    pub fn show<R>(self, ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> egui::InnerResponse<R> {
        let background = ui.painter().add(egui::Shape::Noop);
        let response = self.layout.show(ui, add);
        let (rect, p) = pixel_geometry(ui.painter(), response.response.rect);
        let mut mesh = egui::Mesh::default();
        stepped_rect(&mut mesh, rect.translate(egui::vec2(p * 2.0, p * 2.0)), p * 2.0, FRAME_DARK);
        stepped_rect(&mut mesh, rect, p * 2.0, FRAME_DARK);
        stepped_rect(&mut mesh, rect.shrink(p), p, IVORY);
        stepped_rect(&mut mesh, rect.shrink(p * 2.0), p, self.accent);
        stepped_rect(&mut mesh, rect.shrink(p * 3.0), 0.0, self.fill);
        ui.painter().set(background, mesh);
        response
    }
}

/// Opaque ivory window with blue trim and a hard offset shadow.
pub fn card() -> MenuFrame {
    MenuFrame { layout: egui::Frame::new().stroke(stroke(2.0, Color32::TRANSPARENT))
        .inner_margin(Margin::same(12)), accent: FRAME_BLUE, fill: PARCHMENT }
}

/// Compact card for HUD elements floating over the board
pub fn hud_card() -> MenuFrame {
    card().inner_margin(Margin::symmetric(10, 6))
}

/// Recessed well inside a card
pub fn well() -> egui::Frame {
    egui::Frame::new()
        .fill(PARCHMENT_DEEP)
        .corner_radius(CornerRadius::ZERO)
        .inner_margin(Margin::same(10))
}

// ============================================================================
// WIDGETS
// ============================================================================

/// Card heading in small caps with a thin rule underneath
pub fn heading(ui: &mut egui::Ui, text: &str) {
    heading_icon(ui, None, text);
}

/// A compact blue title ribbon, like a handheld command window.
pub fn heading_icon(ui: &mut egui::Ui, icon: Option<super::icons::Icon>, text: &str) {
    banner(ui, icon, text, FRAME_BLUE);
}

pub fn banner(ui: &mut egui::Ui, icon: Option<super::icons::Icon>, text: &str, color: Color32) -> egui::Rect {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 28.0), egui::Sense::hover());
    let painter = ui.painter().with_clip_rect(ui.clip_rect().intersect(rect));
    pixel_panel(&painter, rect, color, FRAME_DARK);
    let mut x = rect.left() + 10.0;
    if let Some(icon) = icon {
        super::icons::paint(&painter, egui::Rect::from_center_size(egui::pos2(x + 9.0, rect.center().y),
            egui::Vec2::splat(22.0)), icon, GOLD_LIGHT);
        x += 26.0;
    }
    painter.text(egui::pos2(x + 1.0, rect.center().y + 1.0), egui::Align2::LEFT_CENTER,
        text, FontId::new(20.0, display_family()), FRAME_DARK);
    painter.text(egui::pos2(x, rect.center().y), egui::Align2::LEFT_CENTER,
        text, FontId::new(20.0, display_family()), IVORY);
    rect
}

/// Setup tabs keep their full finger target but read as tabs, not list rows.
pub fn tab(ui: &mut egui::Ui, width: f32, label: &str, selected: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, target_height(ui.ctx(), 38.0)), egui::Sense::click());
    pixel_panel(ui.painter(), rect, if selected { GOLD_LIGHT } else { FRAME_BLUE }, FRAME_DARK);
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, label, FontId::new(20.0, display_family()),
        if selected { FRAME_DARK } else { IVORY });
    if selected {
        ui.painter().rect_filled(egui::Rect::from_min_max(rect.left_bottom() - egui::vec2(-4.0, 5.0),
            rect.right_bottom() - egui::vec2(4.0, 2.0)), 0, GOLD);
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A shared selection bar for commands, recruits, saves and army rows.
pub fn row_background(painter: &egui::Painter, rect: egui::Rect, selected: bool, hovered: bool) {
    if selected {
        pixel_panel(painter, rect, GOLD_LIGHT, WOOD);
        let band = egui::Rect::from_min_max(rect.min + egui::vec2(4.0, 4.0), egui::pos2(rect.right() - 4.0, rect.center().y));
        painter.rect_filled(band, 0, IVORY.gamma_multiply(0.2));
    } else if hovered {
        painter.rect_filled(rect.shrink(2.0), 0, PARCHMENT_DEEP);
    }
    if !selected {
        painter.hline((rect.left() + 6.0)..=(rect.right() - 6.0), rect.bottom() - 1.0,
            stroke(1.0, PARCHMENT_DEEP));
    }
}

/// Original pixel glove. Its two-frame nudge follows keyboard, pad and touch focus.
pub fn selection_cursor(ui: &egui::Ui, rect: egui::Rect) {
    let bob = (ui.input(|i| i.time) * 3.0) as u32 % 2;
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(160));
    let d = ui.ctx().pixels_per_point();
    let cell = (1.5 * d).round().max(1.0) / d;
    let origin = ((egui::pos2(rect.left() + 5.0 + bob as f32 * 2.0, rect.center().y) - egui::vec2(0.0, cell * 4.5)) * d).round() / d;
    let mut mesh = egui::Mesh::default();
    for (y, row) in [".....########...", "....#WWWWWWWW#..", "..###WWWW#####..", ".#WWWWWWWWWW#...",
        "#CC#WWWWWWWW#...", "#CC#WWWWWWWW#...", "#CC#WWWWWWW#....", ".###SSSSSS#.....", "....######......"].iter().enumerate() {
        for (x, c) in row.bytes().enumerate() {
            let color = match c { b'#' => FRAME_DARK, b'W' => IVORY, b'S' => FRAME_LIGHT, b'C' => GOLD, _ => continue };
            mesh.add_colored_rect(egui::Rect::from_min_size(origin + egui::vec2(x as f32, y as f32) * cell, egui::Vec2::splat(cell)), color);
        }
    }
    ui.painter().add(mesh);
}

/// Visual tone of a menu row
#[derive(Clone, Copy, PartialEq)]
pub enum Tone {
    Normal,
    Danger,
    /// Done for now, like a unit that has already moved
    Muted,
}

/// A full-width menu row that shows keyboard/gamepad selection and mouse hover
/// the same way. Returns the response so callers can sync hover with selection.
pub fn menu_item(ui: &mut egui::Ui, label: &str, detail: Option<&str>, selected: bool, enabled: bool, tone: Tone) -> egui::Response {
    menu_item_icon(ui, None, label, detail, selected, enabled, tone)
}

/// Queue a UI sound (an id in audio.ron) for `ui::ui_sounds` to play: theme
/// widgets draw with egui alone and can't reach Bevy's audio
pub fn queue_sound(ctx: &egui::Context, id: &'static str) {
    ctx.data_mut(|d| d.get_temp_mut_or_default::<Vec<&'static str>>(egui::Id::new("ui_sounds")).push(id));
}

/// Take the UI sounds queued since the last call
pub fn take_sounds(ctx: &egui::Context) -> Vec<&'static str> {
    ctx.data_mut(|d| d.remove_temp::<Vec<&'static str>>(egui::Id::new("ui_sounds"))).unwrap_or_default()
}

/// A menu row with a pixel icon before its label
pub fn menu_item_icon(ui: &mut egui::Ui, icon: Option<super::icons::Icon>, label: &str, detail: Option<&str>, selected: bool, enabled: bool, tone: Tone) -> egui::Response {
    let height = target_height(ui.ctx(), if detail.is_some() { 48.0 } else { 38.0 });
    let width = ui.available_width();
    let sense = if enabled { egui::Sense::click() } else { egui::Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), sense);
    if enabled {
        // A tick when the selection lands here (keys, pad or mouse), a blip when clicked
        let was_selected = ui.ctx().data(|d| d.get_temp::<bool>(response.id)).unwrap_or(false);
        if selected && !was_selected {
            queue_sound(ui.ctx(), "menu_move");
        }
        ui.ctx().data_mut(|d| d.insert_temp(response.id, selected));
        if response.clicked() {
            queue_sound(ui.ctx(), "menu_confirm");
        }
    }
    let painter = ui.painter();
    row_background(painter, rect, selected && enabled, response.hovered() && enabled);

    let text_color = match (enabled, tone) {
        (false, _) => Color32::from_rgb(0xA8, 0x95, 0x7C),
        (true, Tone::Danger) => BERRY,
        (true, Tone::Normal) => INK,
        (true, Tone::Muted) => INK_SOFT,
    };
    let mut left = rect.left() + 34.0;
    if let Some(icon) = icon {
        let size = if detail.is_some() { 30.0 } else { 26.0 };
        let icon_rect = egui::Rect::from_center_size(egui::pos2(left + size / 2.0, rect.center().y), egui::vec2(size, size));
        let color = if enabled { icon.color() } else { Color32::from_rgb(0xB8, 0xA8, 0x90) };
        super::icons::paint(painter, icon_rect, icon, color);
        left += size + 10.0;
    }
    if selected && enabled {
        selection_cursor(ui, rect);
    }
    let title_y = if detail.is_some() { rect.center().y - 9.0 } else { rect.center().y };
    row_text(painter, egui::pos2(left, title_y), label, FontId::new(18.0, bold_family()), text_color, rect.right() - left - 10.0);
    if let Some(detail) = detail {
        row_text(painter, egui::pos2(left, rect.center().y + 10.0), detail,
            FontId::proportional(14.0), if enabled { INK_SOFT } else { text_color }, rect.right() - left - 10.0);
    }

    if enabled { response.on_hover_cursor(egui::CursorIcon::PointingHand) } else { response }
}

/// One text line with an ellipsis rather than painting over the next column.
pub fn row_text(painter: &egui::Painter, at: egui::Pos2, text: &str, font: FontId, color: Color32, width: f32) {
    let mut job = egui::text::LayoutJob::simple(text.to_string(), font, color, width.max(1.0));
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let galley = painter.layout_job(job);
    let pos = at - egui::vec2(0.0, galley.size().y / 2.0);
    painter.galley(pos, galley, color);
}

/// Whether the mouse is actively pointing at this item. A pointer resting
/// over a menu must not fight keyboard/gamepad selection, so only movement counts.
pub fn pointer_selects(ui: &egui::Ui, response: &egui::Response) -> bool {
    response.hovered() && ui.input(|i| i.pointer.delta() != egui::Vec2::ZERO)
}

/// Blue command button with a gold focus border.
pub fn primary_button(ui: &mut egui::Ui, label: &str, enabled: bool, focused: bool) -> egui::Response {
    let size = egui::vec2(ui.available_width().min(260.0), target_height(ui.ctx(), 48.0));
    let sense = if enabled { egui::Sense::click() } else { egui::Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    let hot = enabled && (focused || response.hovered());
    let fill = match (enabled, hot) {
        (false, _) => Color32::from_rgb(0xB8, 0xA6, 0x8A),
        (true, true) => FRAME_BLUE,
        (true, false) => FRAME_DARK,
    };
    let painter = ui.painter();
    pixel_panel(painter, rect, fill, if hot { GOLD } else { FRAME_DARK });
    painter.text(rect.center(), egui::Align2::CENTER_CENTER, label, FontId::new(22.0, display_family()),
        if enabled { IVORY } else { Color32::from_rgb(0xEC, 0xE2, 0xCC) });
    if enabled { response.on_hover_cursor(egui::CursorIcon::PointingHand) } else { response }
}

/// Keyboard/gamepad hint: a key cap followed by what it does
pub fn key_hint(ui: &mut egui::Ui, key: &str, action: &str, on_dark: bool) {
    let key = match key {
        "↑↓" => "Up/Down",
        "←→" => "Left/Right",
        "↑↓←→" | "←↑↓→" => "Arrows",
        _ => key,
    };
    let cap = egui::Frame::new()
        .fill(if on_dark { Color32::from_rgb(0xE9, 0xDB, 0xBB) } else { PARCHMENT_DEEP })
        .stroke(stroke(1.0, if on_dark { Color32::from_rgb(0x9C, 0x83, 0x5E) } else { Color32::from_rgb(0xB8, 0x98, 0x64) }))
        .corner_radius(CornerRadius::ZERO)
        .inner_margin(Margin::symmetric(6, 1));
    cap.show(ui, |ui| ui.add(egui::Label::new(bold(key, 13.0).color(INK)).extend()));
    if !action.is_empty() {
        ui.add(egui::Label::new(body(action, 14.0).color(if on_dark { PARCHMENT } else { INK_SOFT })).extend());
    }
    ui.add_space(8.0);
}

/// A key hint that can also be tapped or clicked, for players without that
/// key (touch, mouse). Returns whether it was pressed.
pub fn key_hint_button(ui: &mut egui::Ui, key: &str, action: &str, on_dark: bool) -> bool {
    if compact(ui.ctx()) {
        let text = if action.is_empty() { key } else { action };
        let font = FontId::new(18.0, bold_family());
        let text_width = ui.painter().layout_no_wrap(text.to_string(), font.clone(), FRAME_DARK).size().x;
        let width = screen_pixels(ui.ctx(), 64.0).max(text_width + 20.0).min(ui.available_width());
        let (rect, response) = ui.allocate_exact_size(
            egui::vec2(width, target_height(ui.ctx(), 38.0)), egui::Sense::click());
        pixel_panel(ui.painter(), rect, if response.hovered() { GOLD_LIGHT } else { PARCHMENT_DEEP }, FRAME_BLUE);
        ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, text, font, FRAME_DARK);
        return response.on_hover_cursor(egui::CursorIcon::PointingHand).clicked();
    }
    let response = ui.scope(|ui| {
        ui.horizontal(|ui| key_hint(ui, key, action, on_dark));
    }).response.interact(egui::Sense::click());
    response.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

/// Horizontal meter (HP, power, capture progress). `segments` > 1 draws notches.
#[allow(dead_code)] // shared widget, currently unused
pub fn meter(ui: &mut egui::Ui, width: f32, height: f32, fraction: f32, fill: Color32, segments: u32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    let painter = ui.painter();
    let r = CornerRadius::ZERO;
    painter.rect_filled(rect, r, Color32::from_rgb(0xD8, 0xC3, 0x96));
    let mut filled = rect;
    filled.set_width(rect.width() * fraction.clamp(0.0, 1.0));
    if filled.width() > 0.5 {
        painter.rect_filled(filled, r, fill);
    }
    for i in 1..segments {
        let x = rect.left() + rect.width() * i as f32 / segments as f32;
        painter.vline(x, rect.y_range(), stroke(1.0, Color32::from_black_alpha(50)));
    }
    painter.rect_stroke(rect, r, stroke(1.0, WOOD_DARK), egui::StrokeKind::Inside);
    response
}

/// Texture coordinates for a commander portrait: art faces right, and the
/// second army's commanders are mirrored to face left, like their units
pub fn portrait_uv(facing_left: bool) -> egui::Rect {
    if facing_left {
        egui::Rect::from_min_max(egui::pos2(1.0, 0.0), egui::pos2(0.0, 1.0))
    } else {
        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0))
    }
}

pub fn portrait(ui: &mut egui::Ui, size: f32, color: Color32, name: &str, image: Option<egui::TextureId>) -> egui::Response {
    portrait_facing(ui, size, color, name, image, false)
}

/// A square sprite portrait; `facing_left` mirrors the art (second army).
pub fn portrait_facing(ui: &mut egui::Ui, size: f32, color: Color32, name: &str, image: Option<egui::TextureId>, facing_left: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    pixel_panel(ui.painter(), rect, color, shade(color, 0.55));
    if let Some(texture) = image {
        let inner = rect.shrink(3.0);
        egui::Image::new((texture, inner.size()))
            .uv(portrait_uv(facing_left))
            .paint_at(ui, inner);
        return response;
    }
    let painter = ui.painter();
    let initial: String = name.chars().next().map(|ch| ch.to_uppercase().collect()).unwrap_or_default();
    painter.text(rect.center(), egui::Align2::CENTER_CENTER, initial,
        FontId::new(size * 0.5, bold_family()), PARCHMENT);
    response
}

/// Small rectangular badge showing a stat change, e.g. "+10% ATK".
pub fn chip(ui: &mut egui::Ui, text: &str, color: Color32) {
    // Measured before it's placed, so a wrapping row can move it to the next line
    let galley = ui.painter().layout_no_wrap(text.to_string(), FontId::new(13.0, bold_family()), shade(color, 0.8));
    let padding = egui::vec2(8.0, 2.0);
    let (rect, _) = ui.allocate_exact_size(galley.size() + padding * 2.0, egui::Sense::hover());
    let painter = ui.painter();
    painter.rect(rect, 0, PARCHMENT_DEEP,
        stroke(1.0, color), egui::StrokeKind::Inside);
    painter.galley(rect.min + padding, galley, shade(color, 0.8));
}

/// Dim the whole screen behind a modal
pub fn backdrop(ctx: &egui::Context, id: &str, alpha: u8) {
    egui::Area::new(egui::Id::new(id))
        .fixed_pos(egui::Pos2::ZERO)
        .order(egui::Order::Foreground)
        .interactable(true)
        .show(ctx, |ui| {
            let screen = ui.ctx().content_rect();
            ui.allocate_rect(screen, egui::Sense::click());
            ui.painter().rect_filled(screen, 0.0, Color32::from_black_alpha(alpha));
        });
}

/// Paint the full-screen forest backdrop used by the title and setup screens
/// The title screen's frame around the live diorama behind it: a dark sky
/// band at the top so the title reads, the nearer pine silhouettes along the
/// bottom, and the middle left open onto the battle
pub fn forest_frame(painter: &egui::Painter, rect: egui::Rect, time: f32) {
    // Shade behind the title only, fading out above the menu: the bright
    // battlefield below stays as it is
    let shade_bottom = egui::lerp(rect.top()..=rect.bottom(), 0.42);
    vertical_gradient(painter, egui::Rect::from_min_max(rect.min, egui::pos2(rect.right(), shade_bottom)),
        Color32::from_rgba_unmultiplied(0x1C, 0x3A, 0x52, 150), Color32::from_rgba_unmultiplied(0x1C, 0x3A, 0x52, 0));
    pine_layers(painter, rect, time, &[
        (0.84, 105.0, Color32::from_rgb(0x3C, 0x74, 0x3A), 37.0),
        (0.94, 140.0, Color32::from_rgb(0x2A, 0x55, 0x2C), 71.0),
    ]);
}

/// Eight flat colour bands keep backgrounds in the same limited palette as the art.
fn vertical_gradient(painter: &egui::Painter, rect: egui::Rect, top: Color32, bottom: Color32) {
    let mut mesh = egui::Mesh::default();
    for i in 0..8 {
        mesh.add_colored_rect(egui::Rect::from_min_max(
            egui::pos2(rect.left(), (rect.top() + rect.height() * i as f32 / 8.0).floor()),
            egui::pos2(rect.right(), (rect.top() + rect.height() * (i + 1) as f32 / 8.0).floor())),
            top.lerp_to_gamma(bottom, i as f32 / 7.0));
    }
    painter.add(egui::Shape::mesh(mesh));
}

pub fn forest_backdrop(painter: &egui::Painter, rect: egui::Rect, time: f32) {
    vertical_gradient(painter, rect, FRAME_DARK, Color32::from_rgb(0x30, 0x58, 0x60));
    // A quiet tile grid evokes a tactics map beneath the menu windows.
    let mut x = rect.left();
    while x < rect.right() {
        painter.vline(x, rect.y_range(), stroke(1.0, FRAME_LIGHT.gamma_multiply(0.08)));
        x += 32.0;
    }
    let mut y = rect.top();
    while y < rect.bottom() {
        painter.hline(rect.x_range(), y, stroke(1.0, FRAME_LIGHT.gamma_multiply(0.08)));
        y += 32.0;
    }

    // Three layers of pine silhouettes, nearer layers darker and larger
    pine_layers(painter, rect, time, &[
        (0.62, 70.0, Color32::from_rgb(0x3F, 0x76, 0x44), 0.0),
        (0.74, 95.0, Color32::from_rgb(0x30, 0x60, 0x36), 37.0),
        (0.88, 130.0, Color32::from_rgb(0x22, 0x4A, 0x28), 71.0),
    ]);
}

/// Rows of swaying pine silhouettes: (horizon 0..1, tree height, colour, seed)
fn pine_layers(painter: &egui::Painter, rect: egui::Rect, time: f32, layers: &[(f32, f32, Color32, f32)]) {
    for &(horizon, tree_h, color, seed) in layers {
        let base_y = egui::lerp(rect.top()..=rect.bottom(), horizon);
        painter.rect_filled(egui::Rect::from_min_max(egui::pos2(rect.left(), base_y), rect.max), 0.0, color);
        let spacing = tree_h * 0.55;
        let mut x = rect.left() - spacing;
        let mut i = 0.0_f32;
        while x < rect.right() + spacing {
            let h = tree_h * (0.7 + 0.3 * ((i * 1.7 + seed).sin() * 0.5 + 0.5));
            let w = h * 0.42;
            let sway = ((time * 0.6 + i + seed).sin() * 1.5).round() * 2.0;
            for tier in 0..3 {
                let tier_f = tier as f32;
                let top = base_y - h + tier_f * h * 0.22;
                let half = w * (0.45 + tier_f * 0.25);
                let bottom = base_y - h * 0.18 * (2.0 - tier_f);
                let mut mesh = egui::Mesh::default();
                let mut y = (top / 4.0).floor() * 4.0;
                while y < bottom {
                    let wide = (((y + 4.0 - top) / (bottom - top)).clamp(0.0, 1.0) * half / 4.0).ceil() * 4.0;
                    let center = ((x + sway) / 4.0).round() * 4.0;
                    mesh.add_colored_rect(egui::Rect::from_min_max(egui::pos2(center - wide, y), egui::pos2(center + wide, y + 4.0)), color);
                    y += 4.0;
                }
                painter.add(mesh);
            }
            x += spacing * (0.8 + 0.4 * ((i * 2.3 + seed).cos() * 0.5 + 0.5));
            i += 1.0;
        }
    }

    // Fireflies
    for i in 0..18 {
        let fi = i as f32;
        let px = rect.left() + rect.width() * ((fi * 0.618).fract());
        let py = egui::lerp(rect.top()..=rect.bottom(), 0.55 + 0.35 * ((fi * 0.377).fract()))
            + (time * 0.8 + fi).sin() * 6.0;
        let glow = ((time * 1.3 + fi * 1.9).sin() * 0.5 + 0.5) * 0.8;
        let at = (egui::pos2(px, py) / 2.0).round() * 2.0;
        painter.rect_filled(egui::Rect::from_center_size(at, egui::Vec2::splat(6.0)), 0, GOLD_LIGHT.gamma_multiply(glow * 0.25));
        painter.rect_filled(egui::Rect::from_center_size(at, egui::Vec2::splat(2.0)), 0, GOLD_LIGHT.gamma_multiply(glow));
    }
}

