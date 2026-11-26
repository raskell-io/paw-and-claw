//! Battle ammunition drawn on the release-to-impact arc.

use bevy_egui::egui;
use crate::game::ProjectileStyle;
use crate::ui::theme;

pub(super) fn draw(
    painter: &egui::Painter,
    style: ProjectileStyle,
    position: egui::Pos2,
    direction: f32,
    fade: f32,
) {
    if style == ProjectileStyle::Arrow {
        for n in 0..3 {
            let p = position + egui::vec2(0.0, n as f32 * 7.0);
            painter.line_segment([p - egui::vec2(direction * 12.0, 0.0), p],
                egui::Stroke::new(3.0_f32, theme::GOLD_LIGHT.gamma_multiply(fade)));
            painter.add(egui::Shape::convex_polygon(vec![p + egui::vec2(direction * 3.0, 0.0),
                p - egui::vec2(direction * 4.0, 3.0), p - egui::vec2(direction * 4.0, -3.0)],
                theme::PARCHMENT.gamma_multiply(fade), egui::Stroke::NONE));
        }
        return;
    }

    // A single readable stone. Hard pixel edges and a lit upper face match
    // the sprites; the siege stone is larger than the slinger's ammunition.
    let pixel = if style == ProjectileStyle::Boulder { 3.0 } else { 1.5 };
    let colors = [
        egui::Color32::TRANSPARENT,
        egui::Color32::from_rgb(40, 43, 45),
        egui::Color32::from_rgb(103, 111, 113),
        egui::Color32::from_rgb(178, 185, 176),
    ];
    let rows = ["0011100", "0133310", "1333321", "1332221", "1222221", "0122210", "0011100"];
    let origin = position - egui::Vec2::splat(pixel * 3.5);
    for (y, row) in rows.iter().enumerate() {
        for (x, value) in row.bytes().enumerate() {
            if value == b'0' { continue; }
            let min = origin + egui::vec2(x as f32, y as f32) * pixel;
            painter.rect_filled(egui::Rect::from_min_size(min, egui::Vec2::splat(pixel)), 0,
                colors[(value - b'0') as usize].gamma_multiply(fade));
        }
    }
}
