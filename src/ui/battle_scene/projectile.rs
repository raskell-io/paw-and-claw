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
    if style == ProjectileStyle::Firepot {
        // A clay vessel with a short glowing fuse, matching the bomber's load.
        let colors = [egui::Color32::TRANSPARENT,
            egui::Color32::from_rgb(53, 30, 25), egui::Color32::from_rgb(145, 75, 39),
            egui::Color32::from_rgb(211, 136, 67), egui::Color32::from_rgb(255, 211, 90)];
        let rows = ["0000040", "0000400", "0011100", "0013100", "0133320",
            "1333321", "1332221", "1222221", "0122210", "0011100"];
        let pixel = 2.0;
        let origin = position - egui::vec2(3.5, 5.0) * pixel;
        for (y, row) in rows.iter().enumerate() {
            for (x, value) in row.bytes().enumerate() {
                if value == b'0' { continue; }
                let min = origin + egui::vec2(x as f32, y as f32) * pixel;
                painter.rect_filled(egui::Rect::from_min_size(min, egui::Vec2::splat(pixel)), 0,
                    colors[(value - b'0') as usize].gamma_multiply(fade));
            }
        }
        return;
    }

    if style == ProjectileStyle::Arrow {
        // The duel shows one archer, so each bow release sends one arrow.
        painter.line_segment([position - egui::vec2(direction * 12.0, 0.0), position],
            egui::Stroke::new(3.0_f32, theme::GOLD_LIGHT.gamma_multiply(fade)));
        painter.add(egui::Shape::convex_polygon(vec![position + egui::vec2(direction * 3.0, 0.0),
            position - egui::vec2(direction * 4.0, 3.0), position - egui::vec2(direction * 4.0, -3.0)],
            theme::PARCHMENT.gamma_multiply(fade), egui::Stroke::NONE));
        return;
    }

    if style == ProjectileStyle::Bolt {
        // One heavy quarrel, with a broad steel head and pale fletching.
        // Reflect the whole silhouette for a shot from the right-hand side.
        let point = |x: f32, y: f32| position + egui::vec2(direction * x, y);
        painter.line_segment([point(-15.0, 0.0), point(6.0, 0.0)],
            egui::Stroke::new(5.0_f32, theme::WOOD_DARK.gamma_multiply(fade)));
        painter.line_segment([point(-15.0, 0.0), point(6.0, 0.0)],
            egui::Stroke::new(2.0_f32, theme::GOLD_LIGHT.gamma_multiply(fade)));
        for side in [-1.0, 1.0] {
            painter.add(egui::Shape::convex_polygon(vec![point(-15.0, 0.0),
                point(-19.0, side * 5.0), point(-12.0, side * 4.0), point(-7.0, 0.0)],
                theme::PARCHMENT.gamma_multiply(fade), egui::Stroke::NONE));
        }
        painter.add(egui::Shape::convex_polygon(vec![point(12.0, 0.0),
            point(2.0, 5.0), point(2.0, -5.0)],
            egui::Color32::from_rgb(197, 208, 203).gamma_multiply(fade),
            egui::Stroke::new(1.0_f32, theme::WOOD_DARK.gamma_multiply(fade))));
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
