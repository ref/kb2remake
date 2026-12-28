//! The route of the hero, its words and the tile under the mouse.

use super::*;

const GOLD: Color = Color::new(1.0, 0.86, 0.45, 1.0);
const LATER: Color = Color::new(0.68, 0.76, 0.92, 1.0);

// Route marks: `#` is the dark border, `o` the colour, `+` white.
const STEP_MARK: [&str; 7] =
    ["  ###  ", " ##o## ", "##ooo##", "#ooooo#", "##ooo##", " ##o## ", "  ###  "];
const GOAL_MARK: [&str; 11] = [
    " ###   ### ", "##o## ##o##", "#ooo###ooo#", "##ooo#ooo##", " ##ooooo## ", "  ##ooo##  ",
    " ##ooooo## ", "##ooo#ooo##", "#ooo###ooo#", "##o## ##o##", " ###   ### ",
];
const FLAG_MARK: [&str; 20] = [
    "####          ", "#+####        ", "#+oo####      ", "#+ooooo####   ", "#+oooooooo### ",
    "#+oooooooooo##", "#+oooooooo### ", "#+ooooo####   ", "#+oo####      ", "#+####        ",
    "#+#           ", "#+#           ", "#+#           ", "#+#           ", "#+#           ",
    "#+#           ", "#+#           ", "#+#           ", "#+#           ", "###           ",
];

/// The corners of the tile under the mouse.
pub(super) fn draw_hover(frame: &Frame, at: Pos) {
    let (p, cell, unit) = (frame.place(vec(at)), frame.cell, frame.unit);
    let (long, thin) = (8.0 * unit, unit);
    let color = Color::new(1.0, 1.0, 1.0, 0.8);
    for (x, right) in [(0.0, false), (cell.x, true)] {
        for (y, low) in [(0.0, false), (cell.y, true)] {
            let left = p.x + x - if right { long } else { 0.0 };
            let top = p.y + y - if low { long } else { 0.0 };
            draw_rectangle(left, p.y + y - if low { thin } else { 0.0 }, long, thin, color);
            draw_rectangle(p.x + x - if right { thin } else { 0.0 }, top, thin, long, color);
        }
    }
}

/// Draws a mark from letters with its middle at a place.
fn stamp(frame: &Frame, middle: Vec2, rows: &[&str], color: Color) {
    let corner = middle - vec2(rows[0].len() as f32, rows.len() as f32) / 2.0 * frame.unit;
    let corner = if frame.classic { corner } else { corner.floor() };
    for (y, row) in rows.iter().enumerate() {
        for (x, letter) in row.chars().enumerate() {
            let tint = match letter {
                '#' => Color::new(0.10, 0.07, 0.12, 1.0),
                'o' => color,
                '+' => WHITE,
                _ => continue,
            };
            let p = corner + vec2(x as f32, y as f32) * frame.unit;
            draw_rectangle(p.x, p.y, frame.unit, frame.unit, tint);
        }
    }
}

/// Words under a place of the route.
pub(super) struct Label {
    at: Vec2,
    text: String,
    color: Color,
}

/// Draws the steps of a route, a flag where a week runs out and a cross at the
/// end. The words come later, over the fog.
pub(super) fn draw_route(game: &Game, frame: &Frame, path: &[Pos]) -> Vec<Label> {
    let ends = game.week_ends(path);
    let mut weeks = 0;
    let mut previous = vec(game.hero);
    let mut labels = vec![];
    for (i, (&p, &week_end)) in path.iter().zip(&ends).enumerate() {
        let at = vec(p);
        // Gold is reachable this week, pale blue only later.
        let color = if weeks == 0 { GOLD } else { LATER };
        let middle = |p: Vec2| frame.place(p) + frame.cell * vec2(0.5, 0.6);
        let c = middle(at);
        let last = i + 1 == path.len();
        stamp(frame, middle((at + previous) / 2.0), &["###", "#o#", "###"], color);
        stamp(frame, c, if last { &GOAL_MARK } else { &STEP_MARK }, color);
        previous = at;
        if week_end {
            // A flag stands where the week runs out.
            weeks += 1;
            stamp(frame, c - vec2(-4.0, 9.0) * frame.unit, &FLAG_MARK, Color::new(0.90, 0.22, 0.20, 1.0));
        }
        if week_end || last {
            let text = if week_end {
                t!("map.week_ends", n = game.week() + weeks - 1)
            } else {
                let cost: i32 = path.iter().map(|&p| route::move_cost(game.map().tile(p))).sum();
                t!("map.cost", n = cost)
            };
            labels.push(Label { at, text, color });
        }
    }
    labels
}

pub(super) fn draw_labels(geometry: &Geometry, labels: &[Label]) {
    let unit = hud::scale();
    let size = 24.0 * unit;
    for Label { at, text, color } in labels {
        let c = geometry.corner(*at) + geometry.tile * vec2(0.5, 0.84);
        let width = hud::width(text, size);
        draw_rectangle(c.x - width / 2.0 - 8.0 * unit, c.y, width + 16.0 * unit, 28.0 * unit, hud::panel());
        hud::text(text, c.x - width / 2.0, c.y + 20.0 * unit, size, *color);
    }
}
