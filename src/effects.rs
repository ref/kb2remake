//! Short animations over the map: magic around the hero and the tornado.

use crate::rules::Effect;
use macroquad::prelude::*;

/// Seconds that an effect takes.
pub fn length(effect: Effect) -> f32 {
    match effect {
        Effect::Spell => 0.6,
        Effect::Tornado => 1.5,
    }
}

fn dot(at: Vec2, size: f32, color: Color) {
    let p = (at / size).round() * size;
    draw_rectangle(p.x, p.y, size, size, color);
}

/// `at` is the middle of the hero's tile, `t` goes from 0 to 1.
pub fn draw(effect: Effect, at: Vec2, tile: Vec2, t: f32) {
    match effect {
        Effect::Spell => spell(at, tile, t),
        Effect::Tornado => tornado(at, tile, t),
    }
}

/// Sparks rise around the hero in a spiral.
fn spell(at: Vec2, tile: Vec2, t: f32) {
    let size = (tile.x / 42.0).max(1.0).round();
    let fade = (1.0 - t).min(t * 6.0).clamp(0.0, 1.0);
    let glow = Color::new(0.55, 0.80, 1.0, 0.10 * fade);
    for ring in 1..=4 {
        let r = tile.x * 0.17 * ring as f32;
        draw_ellipse(at.x, at.y, r, r * 0.95, 0.0, glow);
    }
    for i in 0..48 {
        let own = i as f32 / 48.0;
        let turn = own * 25.0 + t * 7.0;
        let height = 0.55 - (own + t * 0.8).fract() * 1.15;
        let r = 0.62 - t * 0.15;
        let p = at + vec2(turn.cos() * r, height + turn.sin() * 0.10) * tile;
        let color = [
            Color::new(1.0, 1.0, 1.0, fade),
            Color::new(0.45, 0.90, 1.0, fade),
            Color::new(1.0, 0.86, 0.40, fade),
        ][i % 3];
        dot(p, size * if i % 5 == 0 { 2.0 } else { 1.0 }, color);
    }
}

/// A funnel goes around the two tiles about the hero, where the spell works.
fn tornado(at: Vec2, tile: Vec2, t: f32) {
    let size = (tile.x / 28.0).max(1.0).round();
    let fade = (t * 6.0).min((1.0 - t) * 5.0).clamp(0.0, 1.0);
    let way = t * std::f32::consts::TAU * 1.5;
    let foot = at + vec2(way.cos() * 1.7, way.sin() * 1.6 + 0.4) * tile;
    draw_ellipse(foot.x, foot.y, tile.x * 0.35, tile.y * 0.10, 0.0, Color::new(0.0, 0.0, 0.0, 0.25 * fade));
    for i in 0..1100 {
        let up = (i as f32 * 0.618_034).fract();
        let own = (i as f32 * 12.9898).sin() * 437.585;
        let turn = own.fract() * std::f32::consts::TAU + t * (46.0 - up * 18.0);
        let r = 0.07 + up * up * 0.55 + (i % 7) as f32 * 0.006;
        let sway = (up * 4.0 + t * 12.0).sin() * 0.10 * up;
        let p = foot + vec2(turn.cos() * r + sway, -up * 1.8 + turn.sin() * r * 0.28) * tile;
        let light = 0.45 + 0.30 * turn.cos() + 0.15 * up;
        let shade = Color::new(light * 0.95, light * 0.97, light * 1.05, fade * 0.85);
        dot(p, size, shade);
    }
    // Leaves and dust at the foot.
    for i in 0..40 {
        let turn = i as f32 * 1.9 + t * 30.0;
        let r = 0.25 + (i as f32 * 0.37).fract() * 0.45;
        let p = foot + vec2(turn.cos() * r, turn.sin() * r * 0.3 - (i as f32 * 0.71).fract() * 0.2) * tile;
        let color = if i % 3 == 0 {
            Color::new(0.35, 0.60, 0.25, fade)
        } else {
            Color::new(0.72, 0.60, 0.42, fade)
        };
        dot(p, size, color);
    }
}
