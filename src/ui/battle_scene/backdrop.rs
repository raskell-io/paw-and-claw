//! Minimal terrain stages: a transparent field and a small patch beneath each fighter.
//! No skyline, buildings or scenery wall competes with the combat animation.
use bevy_egui::egui;
use crate::game::{GameData, Homeworld, HomeworldData, Terrain};
use crate::ui::theme;

type Rgb = [u8; 3];
fn mix(a: Rgb, b: Rgb, k: f32) -> Rgb {
    std::array::from_fn(|i| (a[i] as f32 * (1.0 - k) + b[i] as f32 * k) as u8)
}

/// A logical pixel grid; the patch mirrors to sit under either combatant.
struct Stage<'a> {
    painter: &'a egui::Painter,
    rect: egui::Rect,
    fade: f32,
    mirror: bool,
}

impl Stage<'_> {
    fn color(&self, rgb: Rgb) -> egui::Color32 {
        egui::Color32::from_rgb(rgb[0], rgb[1], rgb[2]).gamma_multiply(self.fade)
    }

    fn block(&self, x: f32, y: f32, w: f32, h: f32, rgb: Rgb) {
        let x = if self.mirror { 240.0 - x - w } else { x };
        let rect = egui::Rect::from_min_size(
            self.rect.min + egui::vec2(x * self.rect.width() / 240.0, y * self.rect.height() / 160.0),
            egui::vec2(w * self.rect.width() / 240.0, h * self.rect.height() / 160.0),
        );
        self.painter.rect_filled(rect, 0, self.color(rgb));
    }
}

/// The stepped outline of a shallow ground oval, like a small tactical stage.
fn span(y: i32) -> (i32, i32) {
    match y {
        119..=122 => (66, 199),
        123..=126 => (43, 220),
        127..=130 => (28, 231),
        131..=145 => (21, 235),
        146..=149 => (32, 226),
        150..=153 => (50, 211),
        154..=156 => (77, 184),
        _ => (0, 0),
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw(
    painter: &egui::Painter,
    half: egui::Rect,
    terrain: Terrain,
    data: &GameData,
    world: Homeworld,
    left: bool,
    t: f32,
    fade: f32,
) {
    let env = data.homeworld(world);
    let c = Stage {
        painter,
        rect: egui::Rect::from_min_max(half.min, egui::pos2(half.right(), half.bottom() - 46.0)),
        fade, mirror: !left,
    };
    let water = matches!(terrain, Terrain::Creek | Terrain::Pond | Terrain::LilyPads | Terrain::Dock);
    let palette = match terrain {
        Terrain::Dock | Terrain::LilyPads | Terrain::Pond => env.sea,
        Terrain::Hollow | Terrain::Workshop | Terrain::Outpost | Terrain::Storehouse | Terrain::Roost => env.trail,
        Terrain::Boulder => env.stone,
        _ => env.terrain_palette(terrain),
    };
    // A thin front edge gives the patch depth, without a landscape behind it.
    for y in 119..=156 {
        let (x0, x1) = span(y);
        c.block(x0 as f32, y as f32 + 2.0, (x1 - x0) as f32, 1.0,
            if water { palette[1] } else { mix(env.ground, palette[1], 0.5) });
    }
    for y in 119..=156 {
        let (x0, x1) = span(y);
        c.block(x0 as f32, y as f32, (x1 - x0) as f32, 1.0, palette[0]);
    }
    for i in 0..60 {
        let y = 123 + i * 17 % 31;
        let (x0, x1) = span(y);
        let drift = if water { (t * 2.0).floor() as i32 % 4 } else { 0 };
        let x = x0 + 4 + (i * 71 + drift) % (x1 - x0 - 24);
        let color = palette[if i % 3 == 0 { 2 } else { 1 }];
        c.block(x as f32, y as f32, if water { 8.0 + (i % 4) as f32 * 2.0 } else { 2.0 + (i % 3) as f32 }, 1.0, color);
        if matches!(terrain, Terrain::Grass | Terrain::TallGrass | Terrain::Thicket | Terrain::Brambles) {
            c.block(x as f32 + 1.0, y as f32 - 2.0, 1.0, 2.0, color);
        }
    }
    match terrain {
        Terrain::Grass | Terrain::Pond => {}
        Terrain::TallGrass => {
            for x in [52.0, 69.0, 91.0, 199.0, 216.0] { tuft(&c, x, 132.0, 13.0, env); }
        }
        Terrain::Thicket => {
            for (x, y) in [(48.0, 127.0), (64.0, 122.0), (82.0, 126.0), (208.0, 128.0)] {
                c.block(x, y, 21.0, 9.0, mix(env.cover, [20, 40, 30], 0.3));
                c.block(x + 3.0, y - 4.0, 15.0, 10.0, env.cover);
                c.block(x + 6.0, y - 6.0, 9.0, 3.0, mix(env.cover, env.plains[2], 0.5));
            }
        }
        Terrain::Brambles => {
            for i in 0..11 {
                let x = 40.0 + i as f32 * 15.0;
                let y = 131.0 + (i % 2) as f32 * 4.0;
                c.block(x, y, 18.0, 3.0, env.cover);
                c.block(x + 4.0, y - 7.0, 2.0, 10.0, env.trail[1]);
                c.block(x + 2.0, y - 5.0, 7.0, 2.0, env.trail[1]);
                c.block(x + 13.0, y - 4.0, 2.0, 5.0, env.cover);
            }
        }
        Terrain::Boulder => {
            for (x, y, size) in [(48.0, 132.0, 23.0), (75.0, 126.0, 15.0), (209.0, 139.0, 12.0)] {
                c.block(x, y, size, 9.0, env.stone[1]);
                c.block(x + 2.0, y - 6.0, size - 4.0, 9.0, env.stone[0]);
                c.block(x + 5.0, y - 7.0, size - 9.0, 2.0, env.stone[2]);
            }
        }
        Terrain::Log | Terrain::Hollow => {
            for (x, y, width) in [(53.0, 128.0, 143.0), (43.0, 140.0, 174.0), (61.0, 151.0, 130.0)] {
                c.block(x, y, width, 1.0, palette[1]);
            }
            if terrain == Terrain::Hollow {
                // Bark and a cut tree ring, kept low at the edge of the stage.
                c.block(43.0, 126.0, 32.0, 12.0, env.trail[1]);
                c.block(47.0, 123.0, 24.0, 12.0, env.trail[2]);
                c.block(51.0, 125.0, 16.0, 7.0, env.trail[1]);
                c.block(55.0, 127.0, 8.0, 3.0, env.trail[2]);
            }
        }
        Terrain::Creek => {
            for x in [47.0, 69.0, 205.0] {
                c.block(x, 127.0, 8.0, 3.0, env.stone[0]);
                tuft(&c, x, 126.0, 8.0, env);
            }
        }
        Terrain::LilyPads => {
            for (x, y) in [(51.0, 132.0), (80.0, 124.0), (206.0, 143.0)] {
                c.block(x, y, 19.0, 5.0, env.cover);
                c.block(x + 3.0, y - 2.0, 13.0, 8.0, env.cover);
                c.block(x + 4.0, y - 2.0, 10.0, 1.0, env.plains[2]);
                c.block(x + 9.0, y + 2.0, 10.0, 1.0, env.sea[0]);
            }
        }
        Terrain::Shore => {
            for y in 128..=145 {
                let (x0, _) = span(y);
                let width = 12 + (y / 4 % 3) * 4;
                c.block(x0 as f32, y as f32, width as f32, 1.0, env.river[0]);
                c.block((x0 + width) as f32, y as f32, 2.0, 1.0, env.river[2]);
            }
        }
        Terrain::Base => {
            for y in [127, 139, 151] {
                let (x0, x1) = span(y);
                c.block(x0 as f32, y as f32, (x1 - x0) as f32, 1.0, env.stone[1]);
                for i in 0..6 {
                    let x = x0 + 10 + i * 27;
                    if x + 23 < x1 {
                        c.block(x as f32, y as f32 + 1.0, 1.0, 5.0, env.stone[1]);
                        c.block(x as f32 + 2.0, y as f32 + 2.0, 20.0, 1.0, env.stone[2]);
                    }
                }
            }
        }
        Terrain::Dock | Terrain::Workshop => {
            // Only the outer edge is planked at a dock; the boat floats in water.
            for i in 0..7 {
                let x = 39.0 + i as f32 * 6.0;
                c.block(x, 128.0, 5.0, 15.0, env.trail[1]);
                c.block(x, 128.0, 4.0, 13.0, env.trail[0]);
                c.block(x + 1.0, 128.0, 2.0, 1.0, env.trail[2]);
            }
        }
        Terrain::Roost => {
            for i in 0..24 {
                let x = 48.0 + (i * 37 % 165) as f32;
                let y = 127.0 + (i * 13 % 24) as f32;
                c.block(x, y, 8.0, 1.0, env.shore[2]);
                c.block(x + 4.0, y - 2.0, 1.0, 5.0, env.trail[1]);
            }
        }
        Terrain::Outpost => {
            for x in [48.0, 60.0, 72.0, 205.0] {
                c.block(x, 121.0, 3.0, 16.0, env.trail[1]);
                c.block(x, 122.0, 1.0, 14.0, env.trail[2]);
            }
        }
        Terrain::Storehouse => {
            c.block(49.0, 124.0, 20.0, 13.0, env.trail[1]);
            c.block(51.0, 125.0, 16.0, 10.0, env.trail[2]);
            c.block(57.0, 125.0, 2.0, 10.0, env.trail[1]);
            for i in 0..9 { c.block(73.0 + (i * 7 % 19) as f32, 132.0 + (i * 3 % 9) as f32, 2.0, 1.0, env.shore[2]); }
        }
    }

    let label = data.terrain_name(terrain);
    let x = if left { half.left() + 18.0 } else { half.right() - 18.0 };
    let pos = egui::pos2(x, half.bottom() - 62.0);
    let align = if left { egui::Align2::LEFT_CENTER } else { egui::Align2::RIGHT_CENTER };
    painter.text(pos + egui::vec2(1.0, 2.0), align, label, egui::FontId::proportional(16.0),
        theme::WOOD_DARK.gamma_multiply(fade));
    painter.text(pos,
        if left { egui::Align2::LEFT_CENTER } else { egui::Align2::RIGHT_CENTER },
        label, egui::FontId::proportional(16.0), theme::PARCHMENT.gamma_multiply(fade));
}

fn tuft(c: &Stage, x: f32, base: f32, height: f32, env: &HomeworldData) {
    for i in 0..5 {
        let h = height - (i * 7 % 5) as f32;
        c.block(x + i as f32 * 2.0, base - h, 1.0, h, env.cover);
        c.block(x + i as f32 * 2.0 + 1.0, base - h + 2.0, 1.0, h - 3.0, env.plains[2]);
    }
}
