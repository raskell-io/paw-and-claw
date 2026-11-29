//! Draws a duel over the dimmed board (`game::battle_scene` runs the clock):
//! one fighter per side on a small patch of its tile terrain, with transparent
//! space around them. Health changes the bar, never the number of fighters.
//! The army facing right stands on the left. Strikes lunge (melee) or send a
//! projectile across (ranged); the side that's hit flashes and shakes while its
//! HP counts down. Any button or tap skips.

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};

mod backdrop;
mod projectile;

use super::input::MenuInput;
use super::theme;
use super::UnitTextures;
use crate::game::{
    BattleConfig, BattleReport, BattleScene, Combatant, GameData, UnitClass, UnitType, INTRO, IMPACT, OUTRO,
    PROJECTILE_RELEASE, ProjectileStyle, STRIKE, WINDUP,
};

pub fn draw_battle_scene(
    mut contexts: EguiContexts,
    mut scene: ResMut<BattleScene>,
    game_data: Res<GameData>,
    map: Res<crate::game::GameMap>,
    battle_config: Res<BattleConfig>,
    unit_textures: Res<UnitTextures>,
    input: MenuInput,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
) {
    let Some((report, t)) = scene.current.clone() else { return };
    // Any button or tap skips (not in the first moment, so a double press doesn't)
    if t > 0.25 && (input.confirm() || input.back() || mouse.just_pressed(MouseButton::Left) || touches.any_just_released()) {
        scene.skip = true;
    }
    let Ok(ctx) = contexts.ctx_mut() else { return };
    ctx.request_repaint();
    let screen = ctx.content_rect();
    let ease = |x: f32| { let x = x.clamp(0.0, 1.0); 1.0 - (1.0 - x).powi(3) };
    let fade = ease(t / 0.25) * (1.0 - ((t - (report.duration() - OUTRO)) / OUTRO).clamp(0.0, 1.0));

    // The army facing right stands on the left (attacker first when both face the same way)
    let attacker_left = !battle_config.facing_left(report.attacker.faction) || battle_config.facing_left(report.defender.faction);
    let (hp_attacker, hp_defender) = report.hp_at(t);

    egui::Area::new(egui::Id::new("battle_scene"))
        .fixed_pos(egui::Pos2::ZERO)
        .order(egui::Order::Foreground)
        .interactable(false)
        .show(ctx, |ui| {
            let painter = ui.painter().clone();
            painter.rect_filled(screen, 0, egui::Color32::from_rgba_unmultiplied(12, 18, 26, (205.0 * fade) as u8));
            let width = (screen.width() - 32.0).min(1000.0);
            let height = (screen.height() * 0.66).min(440.0);
            let panel = egui::Rect::from_center_size(screen.center(), egui::vec2(width, height));
            let slide = (1.0 - ease(t / INTRO)) * screen.width() * 0.6;
            let half_rect = |left| {
                if left {
                    egui::Rect::from_min_max(panel.min, egui::pos2(panel.center().x, panel.max.y)).translate(egui::vec2(-slide, 0.0))
                } else {
                    egui::Rect::from_min_max(egui::pos2(panel.center().x, panel.min.y), panel.max).translate(egui::vec2(slide, 0.0))
                }
            };

            // Both ground patches go down first, so a later background draw
            // cannot cover the other fighter's lunge across the center.
            for left in [true, false] {
                let side = if left == attacker_left { &report.attacker } else { &report.defender };
                let half = half_rect(left);
                backdrop::draw(&painter.with_clip_rect(half), half, side.terrain, &game_data, map.homeworld, left, t, fade);
            }

            for left in [true, false] {
                let is_attacker = left == attacker_left;
                let (side, hp) = if is_attacker { (&report.attacker, hp_attacker) } else { (&report.defender, hp_defender) };
                draw_side(ui, &painter, &game_data, &unit_textures, &report, side, hp, is_attacker, left, half_rect(left), t, fade);
            }
            // The weapon's projectile flies across the split.
            if let Some((strike, f)) = report.strike_at(t) {
                if f * STRIKE < WINDUP {
                    let caption = if t >= INTRO + STRIKE { Some("Counterattack!") }
                        else if !strike.by_attacker { Some("First strike!") } else { None };
                    if let Some(caption) = caption {
                        let pos = egui::pos2(panel.center().x, panel.top() + 8.0);
                        painter.text(pos + egui::vec2(1.0, 2.0), egui::Align2::CENTER_CENTER, caption,
                            egui::FontId::new(24.0, theme::display_family()), theme::WOOD_DARK.gamma_multiply(fade));
                        painter.text(pos, egui::Align2::CENTER_CENTER, caption,
                            egui::FontId::new(24.0, theme::display_family()), theme::GOLD_LIGHT.gamma_multiply(fade));
                    }
                }
                if strike.ranged {
                    let shooter_left = strike.by_attacker == attacker_left;
                    // Release halfway through the wind-up, arrive on contact.
                    let k = ((f * STRIKE - PROJECTILE_RELEASE) / (WINDUP - PROJECTILE_RELEASE)).clamp(0.0, 1.0);
                    if k > 0.0 && k < 1.0 {
                        let ground = panel.top() + panel.height() * 0.49;
                        let (mut from, mut to) = if shooter_left {
                            (egui::pos2(panel.left() + width * 0.375, ground), egui::pos2(panel.right() - width * 0.375, ground))
                        } else {
                            (egui::pos2(panel.right() - width * 0.375, ground), egui::pos2(panel.left() + width * 0.375, ground))
                        };
                        let shooter = if strike.by_attacker { &report.attacker } else { &report.defender };
                        let target = if strike.by_attacker { &report.defender } else { &report.attacker };
                        let airborne = |unit| matches!(game_data.unit_class(unit), UnitClass::Air | UnitClass::AirTransport);
                        let naval = |unit| matches!(game_data.unit_class(unit), UnitClass::Naval | UnitClass::NavalTransport);
                        let from_air = airborne(shooter.unit_type);
                        let from_naval = naval(shooter.unit_type);
                        let style = game_data.projectile_style(shooter.faction, shooter.unit_type).unwrap_or(ProjectileStyle::Arrow);
                        let dropping = from_air && matches!(style, ProjectileStyle::Boulder | ProjectileStyle::Stone | ProjectileStyle::Firepot);
                        let toward = if shooter_left { 1.0 } else { -1.0 };
                        if from_air {
                            // Bombs leave the rider's lowered hand; arrows leave
                            // the bow above the bird's body.
                            let lift = if dropping { 0.13 } else { 0.23 };
                            from += egui::vec2(toward * height * 0.08, -height * lift);
                        } else if from_naval {
                            // Sailors release from the forward deck, below the
                            // sail; keep the harpoon attached to that hand.
                            from += egui::vec2(toward * height * 0.13, height * 0.12);
                        } else if style != ProjectileStyle::Arrow {
                            // Raised weapons release above and ahead of the
                            // rider or chassis, then strike the target's body.
                            let lift = if style == ProjectileStyle::Bolt { 0.18 } else { 0.10 };
                            from += egui::vec2(toward * height * 0.08, -height * lift);
                        }
                        if airborne(target.unit_type) {
                            to.y -= height * 0.14;
                        } else if naval(target.unit_type) {
                            to.y += height * 0.12;
                        }
                        let arc = match style {
                            _ if dropping => 0.0,
                            ProjectileStyle::Boulder => 0.30,
                            ProjectileStyle::Bolt if from_naval => 0.06,
                            ProjectileStyle::Bolt => 0.12,
                            ProjectileStyle::Arrow if from_air => 0.08,
                            _ => 0.20,
                        };
                        let p = from + (to - from) * k
                            - egui::vec2(0.0, (k * std::f32::consts::PI).sin() * height * arc);
                        projectile::draw(&painter, style, p, toward, fade);
                    }
                }
            }
            painter.text(egui::pos2(panel.center().x, panel.bottom() + 22.0), egui::Align2::CENTER_CENTER,
                "Tap or press any button to skip", egui::FontId::proportional(14.0), theme::PARCHMENT.gamma_multiply(0.7 * fade));
        });
}

/// One side: terrain stage, fighter, strike motion and the HP bar
#[allow(clippy::too_many_arguments)]
fn draw_side(
    ui: &egui::Ui,
    painter: &egui::Painter,
    game_data: &GameData,
    unit_textures: &UnitTextures,
    report: &BattleReport,
    side: &Combatant,
    hp: f32,
    is_attacker: bool,
    left: bool,
    half: egui::Rect,
    t: f32,
    fade: f32,
) {
    let ground_top = half.top() + half.height() * 0.58;
    // Once the entrance finishes, melee weapons can cross the middle of the
    // shared stage instead of being cut off at an invisible panel boundary.
    let fighter_clip = if t < INTRO { half } else {
        egui::Rect::from_min_max(
            half.min - egui::vec2(if left { 0.0 } else { half.width() * 0.2 }, 0.0),
            half.max + egui::vec2(if left { half.width() * 0.2 } else { 0.0 }, 0.0),
        )
    };
    let painter = painter.with_clip_rect(fighter_clip);

    // Motion: the striking side lunges (melee) or recoils (ranged); the side
    // that's hit flashes and shakes as the blow lands
    let mut offset = egui::Vec2::ZERO;
    let mut flash = 0.0;
    let attack = unit_textures.attack(side.faction, side.unit_type)
        .and_then(|texture| report.attack_frame(t, is_attacker, texture.1).map(|frame| (texture, frame)));
    let hit = unit_textures.hit(side.faction, side.unit_type)
        .and_then(|texture| report.hit_frame(t, is_attacker, texture.1).map(|frame| (texture, frame)));
    if let Some((strike, f)) = report.strike_at(t) {
        let local = f * STRIKE;
        let toward = if left { 1.0 } else { -1.0 };
        if strike.by_attacker == is_attacker {
            let push = strike_motion(local);
            offset.x += toward * if strike.ranged { -10.0 * push } else { (half.width() * 0.2).min(88.0) * push };
        } else if local >= WINDUP && local < WINDUP + IMPACT && report.hit_frame(t, is_attacker, 8).is_some() {
            let k = (local - WINDUP) / IMPACT;
            flash = (1.0 - k).powi(2);
            // Authored recoil supplies the body motion; add only a brief jolt.
            let motion = if hit.is_some() { 0.35 } else { 1.0 };
            offset.x += motion * (-toward * 12.0 * (k * std::f32::consts::PI).sin()
                + (t * 70.0).sin() * 6.0 * (1.0 - k));
        }
    }

    // Each board unit is one combatant, regardless of its remaining HP.
    let shown_hp = (hp / 10.0).ceil();
    let bar_top = half.bottom() - 46.0;
    let size = (half.height() * if big(game_data, side.unit_type) { 0.58 } else { 0.52 }).min(230.0);
    let flier = matches!(game_data.unit_class(side.unit_type), UnitClass::Air | UnitClass::AirTransport);
    let front_y = if flier { half.top() + half.height() * 0.62 } else { ground_top + (bar_top - ground_top) * 0.78 };
    let (texture, frame, canvas_scale) = match hit.or(attack) {
        Some(((texture, frames, scale), frame)) => (Some((texture, frames)), frame, scale),
        None => {
            let texture = unit_textures.battle(side.faction, side.unit_type);
            (texture, ((t * 4.0) as u32) % texture.map_or(1, |(_, f)| f.max(1)), 1.0)
        }
    };
    let defeat = report.defeat_progress(t, is_attacker);
    if hp > 0.0 || defeat.is_some_and(|p| p < 1.0) {
        let toward = if left { 1.0 } else { -1.0 };
        let fall = defeat.unwrap_or(0.0);
        offset += egui::vec2(-toward * size * 0.22 * fall, size * 0.12 * fall);
        let fighter_fade = fade * (1.0 - fall);
        let x = half.center().x + toward * half.width() * 0.25;
        let rect = egui::Rect::from_center_size(egui::pos2(x, front_y - size * 0.45), egui::Vec2::splat(size * canvas_scale)).translate(offset);
        match texture {
            Some((texture, frames)) => {
                let w = 1.0 / frames.max(1) as f32;
                let (u0, u1) = (frame as f32 * w, (frame + 1) as f32 * w);
                // Art faces right; the right-hand side faces left
                let uv = if left {
                    egui::Rect::from_min_max(egui::pos2(u0, 0.0), egui::pos2(u1, 1.0))
                } else {
                    egui::Rect::from_min_max(egui::pos2(u1, 0.0), egui::pos2(u0, 1.0))
                };
                painter.image(texture, rect, uv, egui::Color32::WHITE.gamma_multiply(fighter_fade));
                if flash > 0.0 {
                    painter.image(texture, rect, uv, egui::Color32::from_white_alpha((flash * 200.0 * fade) as u8));
                }
            }
            None => {
                painter.circle_filled(rect.center(), size * 0.3, theme::faction_color(game_data, side.faction).gamma_multiply(fighter_fade));
            }
        }
        if flash > 0.3 {
            // A short contact spark, placed on the side facing the opponent.
            // It begins with damage, never during the anticipatory wind-up.
            let center = rect.center() + egui::vec2(toward * size * 0.26, size * 0.03);
            let radius = size * 0.16 * flash;
            for vertical in [false, true] {
                let points = [(-1.0, 0.0), (0.0, -0.28), (1.0, 0.0), (0.0, 0.28)]
                    .map(|(x, y)| center + if vertical { egui::vec2(y, x) } else { egui::vec2(x, y) } * radius).to_vec();
                painter.add(egui::Shape::convex_polygon(points, theme::GOLD_LIGHT.gamma_multiply(flash * fade), egui::Stroke::NONE));
            }
            painter.circle_filled(center, radius * 0.22, theme::PARCHMENT.gamma_multiply(flash * fade));
        }
    }
    if let Some(fall) = defeat {
        let x = half.center().x + if left { half.width() * 0.25 } else { -half.width() * 0.25 };
        for n in 0..7 {
            let spread = (n as f32 - 3.0) * size * 0.045 * (0.3 + fall);
            let pos = egui::pos2(x + spread, front_y - size * 0.08 * (n % 3) as f32 * fall);
            painter.rect_filled(egui::Rect::from_center_size(pos, egui::Vec2::splat(size * 0.035)), 0,
                theme::PARCHMENT.gamma_multiply((1.0 - fall) * fade * 0.7));
        }
    }

    // Name and HP along the bottom
    let bar = egui::Rect::from_min_max(egui::pos2(half.left(), half.bottom() - 46.0), half.max);
    let color = theme::faction_color(game_data, side.faction);
    painter.rect_filled(bar, 0, theme::shade(color, 0.48).gamma_multiply(fade));
    // Portrait phones need two rows so the name never overlaps the HP pips.
    let compact = bar.width() < 280.0;
    let (name_x, align) = if left { (bar.left() + 16.0, egui::Align2::LEFT_CENTER) } else { (bar.right() - 16.0, egui::Align2::RIGHT_CENTER) };
    let (name_pos, name_align, name_size) = if compact {
        (egui::pos2(bar.center().x, bar.top() + 11.0), egui::Align2::CENTER_CENTER, 13.0)
    } else { (egui::pos2(name_x, bar.center().y), align, 20.0) };
    painter.text(name_pos, name_align, game_data.unit_name(side.unit_type),
        egui::FontId::new(name_size, theme::display_family()), theme::PARCHMENT.gamma_multiply(fade));
    let hp_x = if left { bar.right() - 16.0 } else { bar.left() + 16.0 };
    let hp_y = if compact { bar.top() + 32.0 } else { bar.center().y };
    let hp_align = if left { egui::Align2::RIGHT_CENTER } else { egui::Align2::LEFT_CENTER };
    painter.text(egui::pos2(hp_x, hp_y), hp_align, format!("{}", shown_hp as i32),
        egui::FontId::new(if compact { 22.0 } else { 30.0 }, theme::title_family()), theme::GOLD_LIGHT.gamma_multiply(fade));
    // Ten HP pips beside the number
    let pip_gap = if compact { 2.0 } else { 3.0 };
    let pip_w = if compact { ((bar.width() - 76.0) / 10.0).clamp(3.0, 8.0) } else { 9.0 };
    let pip_h = if compact { 9.0 } else { 14.0 };
    for k in 0..10 {
        let on = (k as f32) < shown_hp;
        let number_gap = if compact { 30.0 } else { 40.0 };
        let x = if left { hp_x - number_gap - (9 - k) as f32 * (pip_w + pip_gap) } else { hp_x + number_gap + k as f32 * (pip_w + pip_gap) };
        let pip = egui::Rect::from_min_size(egui::pos2(x - pip_w / 2.0, hp_y - pip_h / 2.0), egui::vec2(pip_w, pip_h));
        painter.rect_filled(pip, 2, if on { theme::GOLD_LIGHT.gamma_multiply(fade) } else { egui::Color32::from_black_alpha((90.0 * fade) as u8) });
    }
    let _ = ui;
}

/// Large mounts, boats and transports get a little more room in the scene
fn big(game_data: &GameData, unit_type: UnitType) -> bool {
    unit_type == UnitType::Behemoth
        || matches!(game_data.unit_class(unit_type), UnitClass::Naval | UnitClass::NavalTransport | UnitClass::Transport | UnitClass::AirTransport)
}

/// Anticipate, reach contact exactly as damage starts, hold briefly, recover.
/// Idle-only sprites and authored clips share this clock.
fn strike_motion(local: f32) -> f32 {
    const ANTICIPATION: f32 = 0.12;
    const CONTACT_HOLD: f32 = 0.08;
    if local < ANTICIPATION {
        -0.10 * (local.max(0.0) / ANTICIPATION * std::f32::consts::PI).sin()
    } else if local < WINDUP {
        let k = (local - ANTICIPATION) / (WINDUP - ANTICIPATION);
        1.0 - (1.0 - k).powi(2)
    } else {
        let k = ((local - WINDUP - CONTACT_HOLD) / (IMPACT - CONTACT_HOLD)).clamp(0.0, 1.0);
        1.0 - k * k * (3.0 - 2.0 * k)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fighters_reach_contact_when_damage_starts_and_recover_after_impact() {
        assert_eq!(strike_motion(0.0), 0.0);
        assert!(strike_motion(0.06) < 0.0, "small wind-up before the forward rush");
        assert_eq!(strike_motion(WINDUP), 1.0);
        assert_eq!(strike_motion(WINDUP + 0.04), 1.0, "hold the contact pose");
        assert!(strike_motion(WINDUP + IMPACT / 2.0) > 0.0);
        assert_eq!(strike_motion(WINDUP + IMPACT), 0.0);
        assert_eq!(strike_motion(STRIKE), 0.0);
    }
}
