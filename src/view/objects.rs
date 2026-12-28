//! What moves or is built on the redrawn map: bridges, banners, smoke, dust.

use super::*;

/// The bridge of the carpenters after the tile of 1993: small cobbles, beams
/// across the way, and stone rails where there is water beside it.
pub(super) fn bridge(game: &Game, (x, y): Pos, at: Vec2, grid: Vec2) {
    let grey = |k: f32| Color::new(k, k, k * 1.02, 1.0);
    let (w, h) = (grid.x, grid.y);
    let bar = |x: f32, y: f32, w: f32, h: f32, k: f32| draw_rectangle(at.x + x, at.y + y, w, h, grey(k));
    let is_water = |dx: i32, dy: i32| {
        let p = (x + dx, y + dy);
        Island::inside(p) && matches!(game.map().tile(p), WATER..=63 | SHIP)
    };
    bar(0.0, 0.0, w, h, 0.17);
    // Cobbles of 7 x 6 art pixels, every other row moved by half a stone.
    let (wide, high) = (7.0, 6.0);
    for row in 0..(h / high) as i32 {
        let top = row as f32 * high;
        for n in 0..=(w / wide) as i32 {
            let start = n as f32 * wide - if row % 2 == 0 { 0.0 } else { 3.0 };
            let (left, right) = (start.max(0.0), (start + wide - 1.0).min(w));
            if right - left < 1.0 {
                continue;
            }
            let salt = (x * 31 + y * 57 + row * 13 + n * 29 + row * n * 5).rem_euclid(7) as f32;
            let tone = 0.50 + salt * 0.018;
            bar(left, top, right - left, high - 1.0, tone);
            bar(left, top, right - left, 1.0, tone + 0.17);
            bar(left, top + high - 2.0, right - left, 1.0, tone - 0.13);
        }
    }
    // A beam lies on every side where the way goes on.
    for (side, dx, dy) in [(0.0, 0, -1), (h - 3.0, 0, 1)] {
        if !is_water(dx, dy) {
            bar(0.0, side, w, 3.0, 0.36);
            bar(0.0, side + 1.0, w, 1.0, 0.62);
        }
    }
    for (side, dx, dy) in [(0.0, -1, 0), (w - 3.0, 1, 0)] {
        if !is_water(dx, dy) {
            bar(side, 0.0, 3.0, h, 0.36);
            bar(side + 1.0, 0.0, 1.0, h, 0.62);
        }
    }
    // Rails: a dark edge, a light top, a shadow on the stones.
    let shade = |x: f32, y: f32, w: f32, h: f32| {
        draw_rectangle(at.x + x, at.y + y, w, h, Color::new(0.0, 0.0, 0.05, 0.35));
    };
    if is_water(0, -1) {
        bar(0.0, 0.0, w, 7.0, 0.14);
        bar(0.0, 1.0, w, 5.0, 0.66);
        bar(0.0, 1.0, w, 2.0, 0.88);
        shade(0.0, 7.0, w, 3.0);
    }
    for (dx, left, inner) in [(-1, 0.0, 7.0), (1, w - 7.0, w - 9.0)] {
        if is_water(dx, 0) {
            bar(left, 0.0, 7.0, h, 0.14);
            bar(left + 1.0, 0.0, 5.0, h, 0.66);
            bar(left + 1.0, 0.0, 2.0, h, 0.88);
            shade(inner, 0.0, 2.0, h);
        }
    }
    if is_water(0, 1) {
        // The near side shows its wall, and its shadow falls on the water.
        bar(0.0, h - 14.0, w, 14.0, 0.14);
        bar(0.0, h - 13.0, w, 5.0, 0.66);
        bar(0.0, h - 13.0, w, 2.0, 0.88);
        bar(0.0, h - 7.0, w, 6.0, 0.36);
        for n in 0..(w / 12.0) as i32 {
            bar(n as f32 * 12.0 + 11.0, h - 7.0, 1.0, 6.0, 0.20);
        }
        shade(0.0, h, w, 4.0);
    }
    // Posts where two rails or the ends of a rail stand.
    for (dx, left) in [(-1, 0.0), (1, w - 9.0)] {
        for (dy, top) in [(-1, 0.0), (1, h - 15.0)] {
            let ends = is_water(dx, dy) || is_water(dx, 0) != is_water(0, dy);
            if ends && (is_water(dx, 0) || is_water(0, dy)) {
                bar(left, top, 9.0, 12.0, 0.12);
                bar(left + 1.0, top + 1.0, 7.0, 7.0, 0.74);
                bar(left + 1.0, top + 1.0, 7.0, 2.0, 0.93);
                bar(left + 1.0, top + 8.0, 7.0, 3.0, 0.42);
            }
        }
    }
}

/// Blue banners over a castle that belongs to the player. `at` is the corner of
/// the gate tile.
pub(super) fn banners(at: Vec2, grid: Vec2, time: f32) {
    let unit = (grid.x / 63.0).round().max(1.0);
    for (n, x) in [-0.86, 0.5, 1.86].into_iter().enumerate() {
        let pole = (at + vec2(x, -0.30) * grid).round();
        draw_rectangle(pole.x, pole.y, unit, 14.0 * unit, Color::from_hex(0x3a2c20));
        for i in 0..11 {
            let wave = ((i as f32 * 0.7 - time * 5.0 + n as f32).sin() * 0.12 * i as f32).round();
            let color = if i < 2 { 0xf0f0ff } else if i % 4 < 2 { 0x3f6fe0 } else { 0x3560c8 };
            let left = pole.x + (i as f32 + 1.0) * unit;
            draw_rectangle(left, pole.y + wave * unit, unit, 6.0 * unit, Color::from_hex(color));
        }
    }
}

/// A rectangle of whole pixels, at least one.
fn speck(at: Vec2, w: f32, h: f32, color: Color) {
    let p = at.round();
    draw_rectangle(p.x, p.y, w.round().max(1.0), h.round().max(1.0), color);
}

/// Smoke over the chimney of a town. `offset` keeps the towns out of step.
pub(super) fn smoke(at: Vec2, grid: Vec2, time: f32, offset: f32) {
    for i in 0..5 {
        let t = (time * 0.22 + offset + i as f32 / 5.0).fract();
        let sway = (t * 7.0 + offset).sin() * 0.03 + t * 0.12;
        let size = 2.0 + t * 4.0;
        let color = Color::new(0.93, 0.94, 0.97, (1.0 - t) * 0.55);
        speck(at + vec2(0.62 + sway, 0.08 - t * 0.42) * grid, size, size, color);
    }
}

/// The glints of a treasure.
pub(super) fn sparkle(at: Vec2, grid: Vec2, time: f32, offset: f32) {
    for i in 0..3 {
        let t = (time * 0.5 + offset + i as f32 * 0.37).fract();
        let r = (((t * 3.0 - 1.0) * PI).cos().max(0.0) * 3.0).round();
        let c = at + vec2(0.28 + i as f32 * 0.22, 0.24 + (i % 2) as f32 * 0.12) * grid;
        if t < 0.5 {
            speck(c - vec2(r, 0.0), r * 2.0 + 1.0, 1.0, WHITE);
            speck(c - vec2(0.0, r), 1.0, r * 2.0 + 1.0, WHITE);
        }
    }
}

/// The dust of a step on the tile at `at`; `age` runs from 0 to 1.
pub(super) fn dust(at: Vec2, grid: Vec2, age: f32) {
    for i in 0..6 {
        let a = i as f32 * 1.7;
        let spread = vec2(a.cos() * 0.24, a.sin() * 0.05 - age * 0.10);
        let p = at + (vec2(0.5, 0.92) + spread * (0.5 + age)) * grid;
        let size = 1.0 + age * 3.0;
        speck(p, size, size, Color::new(0.90, 0.83, 0.66, (1.0 - age).max(0.0) * 0.5));
    }
}
