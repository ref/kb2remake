//! Panels over the map: windows with choices, the side panel, messages.

use crate::chart::{self, Chart, Pictures};
use crate::look::{self, classic, hints};
use crate::pixels::vec;
use crate::rules::{self, Game, Island, SIZE, Scene, TableLine, WEEK_DAYS};
use crate::rules::{castle_name, island_name};
use crate::status::{ICONS, Icon, Status};
use crate::terrain::GRID;
use macroquad::prelude::*;

pub const GOLD: Color = Color::new(1.0, 0.86, 0.45, 1.0);
pub const PANEL: Color = Color::new(0.04, 0.05, 0.10, 0.82);
const SOLID: Color = Color::new(0.055, 0.065, 0.13, 0.96);
/// Heads of an explanation.
pub const WARM: Color = FRAME;
const FRAME: Color = Color::new(0.80, 0.66, 0.36, 1.0);
const FRAME_DARK: Color = Color::new(0.36, 0.28, 0.17, 1.0);
pub const TEXT: Color = Color::new(0.90, 0.91, 0.94, 1.0);
const WARNING: Color = Color::new(1.0, 0.45, 0.38, 1.0);
const MARKED: Color = Color::new(0.80, 0.66, 0.36, 0.22);
pub const DIM: Color = Color::new(0.62, 0.66, 0.76, 1.0);

/// The letters of every text: those of macroquad with Cyrillic ones added by
/// `tools/cyrillic_font.py`.
pub const FONT: &[u8] = include_bytes!("../assets/fonts/ProggyCyrillic.ttf");

pub fn load_font() {
    set_default_font(load_ttf_font_from_bytes(FONT).expect("the font is built in"));
}

/// Everything on panels grows with the window.
pub fn scale() -> f32 {
    (screen_height() / 850.0).min(screen_width() / 1200.0).clamp(0.6, 3.0)
}

/// A colour of our windows, or the one that stood there in 1993.
fn either(new: Color, old: Color) -> Color {
    if classic() { old } else { new }
}
pub fn panel() -> Color {
    either(PANEL, BLACK)
}
fn bright_line() -> Color {
    either(FRAME, WHITE)
}
pub fn dark_line() -> Color {
    either(FRAME_DARK, look::GREY)
}
/// Behind the chosen line.
pub fn marked_line() -> Color {
    either(MARKED, look::BAR)
}
/// Behind a picture.
pub fn hollow() -> Color {
    either(Color::new(0.10, 0.14, 0.20, 1.0), BLACK)
}

pub fn width(text: &str, size: f32) -> f32 {
    if classic() {
        return look::width(text, size);
    }
    measure_text(text, None, size as u16, 1.0).width
}
/// The size, or a smaller one with which the line fits.
pub fn fitted(line: &str, size: f32, room: f32) -> f32 {
    if classic() {
        return look::fitting(line.chars().count(), size, room);
    }
    size * (room / width(line, size)).min(1.0)
}
pub fn text(line: &str, x: f32, y: f32, size: f32, color: Color) {
    if classic() {
        return look::text(line, x, y, size, color);
    }
    draw_text(line, x.round(), y.round(), size.floor(), color);
}

/// A dark plate with a double golden border, or the black window of 1993.
pub fn frame(area: Rect) {
    if classic() {
        return look::dialog(area, 3.0 * scale());
    }
    let s = scale().round().max(1.0);
    draw_rectangle(area.x + 5.0 * s, area.y + 6.0 * s, area.w, area.h, Color::new(0.0, 0.0, 0.0, 0.4));
    draw_rectangle(area.x, area.y, area.w, area.h, SOLID);
    draw_rectangle_lines(area.x, area.y, area.w, area.h, 4.0 * s, FRAME);
    let inner = 5.0 * s;
    let (w, h) = (area.w - inner * 2.0, area.h - inner * 2.0);
    draw_rectangle_lines(area.x + inner, area.y + inner, w, h, 2.0 * s, FRAME_DARK);
}

/// A line of a window. The keys in a list of keys are golden: up to three capitals
/// or digits with two spaces behind them, at the start or after three spaces.
fn window_line(line: &str, x: f32, y: f32, size: f32) {
    text(line, x, y, size, TEXT);
    let mut from = 0;
    for part in line.split("   ") {
        let begin = from + part.len() - part.trim_start().len();
        from += part.len() + 3;
        let Some((key, _)) = part.trim_start().split_once("  ") else { continue };
        if (1..=3).contains(&key.len()) && key.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit()) {
            text(key, x + width(&line[..begin], size), y, size, GOLD);
        }
    }
}

/// Darkens the title picture behind a wide window or the tiles of the start menu.
pub fn shade() {
    let color = either(Color::new(0.02, 0.025, 0.05, 0.74), Color::new(0.0, 0.0, 0.0, 0.74));
    draw_rectangle(0.0, 0.0, screen_width(), screen_height(), color);
}

/// A low plate with a thin border.
pub fn plate(area: Rect) {
    draw_rectangle(area.x, area.y, area.w, area.h, either(SOLID, BLACK));
    draw_rectangle_lines(area.x, area.y, area.w, area.h, (3.0 * scale()).max(2.0), dark_line());
}

/// A bright border around the chosen tile.
pub fn mark(area: Rect) {
    let s = scale();
    let (x, y, w, h) = (area.x - 4.0 * s, area.y - 4.0 * s, area.w + 8.0 * s, area.h + 8.0 * s);
    draw_rectangle_lines(x, y, w, h, 7.0 * s, either(GOLD, look::BAR));
}

/// A button, bright when it is the chosen one.
pub fn button(at: Rect, key: &str, label: &str, marked: bool) {
    let s = scale();
    draw_rectangle(at.x, at.y, at.w, at.h, if marked { marked_line() } else { hollow() });
    let line = if marked { either(GOLD, WHITE) } else { dark_line() };
    draw_rectangle_lines(at.x, at.y, at.w, at.h, 3.0 * s, line);
    let gap = |size: f32| if key.is_empty() { 0.0 } else { width(key, size) + 12.0 * s };
    let full = 24.0 * s;
    let size = fitted(label, full, at.w - gap(full) - 12.0 * s);
    let gap = gap(size);
    let x = at.x + (at.w - gap - width(label, size)) / 2.0;
    let base = at.y + at.h / 2.0 + 7.0 * s;
    text(key, x, base, size, GOLD);
    text(label, x + gap, base, size, if marked { WHITE } else { TEXT });
}

/// A box of a list, with or without its tick, made of pixels like the game.
pub fn tick(at: Vec2, on: bool) {
    let dpi = screen_dpi_scale();
    let p = (2.2 * scale() * dpi).round().max(1.0) / dpi;
    let at = (at * dpi).round() / dpi;
    let side = 11.0 * p;
    let line = if on { bright_line() } else { either(DIM, look::GREY) };
    draw_rectangle(at.x, at.y, side, side, line);
    draw_rectangle(at.x + p, at.y + p, side - p * 2.0, side - p * 2.0, hollow());
    if !on {
        return;
    }
    let color = either(Color::new(0.55, 0.86, 0.45, 1.0), Color::new(1.0 / 3.0, 1.0, 1.0 / 3.0, 1.0));
    // Seven columns, each two pixels high.
    for (n, down) in [5, 6, 7, 6, 5, 4, 3].into_iter().enumerate() {
        draw_rectangle(at.x + (n + 2) as f32 * p, at.y + down as f32 * p, p, p * 2.0, color);
    }
}

/// Breaks a line at spaces so that it fits.
pub fn wrap(line: &str, size: f32, room: f32) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in line.split(' ') {
        let last = lines.last_mut().expect("there is always a line");
        let joined = if last.is_empty() { word.to_string() } else { format!("{last} {word}") };
        if last.is_empty() || width(&joined, size) <= room {
            *last = joined;
        } else {
            lines.push(word.to_string());
        }
    }
    lines
}

/// Breaks a paragraph so that no short scrap is left in its last line.
fn paragraph(line: &str, size: f32, room: f32) -> Vec<String> {
    let lines = wrap(line, size, room);
    let scrap = |lines: &[String]| lines.len() > 1 && width(&lines[lines.len() - 1], size) < room * 0.25;
    if !scrap(&lines) {
        return lines;
    }
    let narrower = (14..20).rev().map(|n| wrap(line, size, room * n as f32 / 20.0));
    let mut same = narrower.take_while(|l| l.len() == lines.len());
    same.find(|l| !scrap(l)).unwrap_or(lines)
}

/// A choice as it is drawn: the key, then lines that fit. The explanation of a
/// choice stands under its name and is dimmer.
struct Label {
    key: String,
    lines: Vec<(String, bool)>,
}

impl Label {
    fn new(choice: &rules::Choice, size: f32, room: f32) -> Self {
        let key = match choice.key {
            '\t' => "Tab".to_string(),
            key => key.to_ascii_uppercase().to_string(),
        };
        let room = room - Self::indent(&key, size);
        let parts = choice.label.split('\n').enumerate();
        let lines = parts.flat_map(|(n, part)| wrap(part, size, room).into_iter().map(move |l| (l, n > 0)));
        Label { lines: lines.collect(), key }
    }
    fn indent(key: &str, size: f32) -> f32 {
        width(key, size) + width("M  ", size) - width("M", size)
    }
    fn width(&self, size: f32) -> f32 {
        let widest = self.lines.iter().map(|(l, _)| width(l, size)).fold(0.0, f32::max);
        Self::indent(&self.key, size) + widest
    }
}

/// What the player has typed so far.
pub struct Field<'a> {
    pub typed: &'a str,
    /// The next key replaces it all.
    pub marked: bool,
}

/// The width of a creature in a row of a table, and the heights of the lines.
const ICON: f32 = 104.0;
const TALL_ROW: f32 = 70.0;
const ROW: f32 = 42.0;
/// Under the picture of a town there is less room.
const TOWN_ROW: f32 = 34.0;
const HEADING: f32 = 38.0;
/// A small picture with a number under it, and how many stand side by side.
const SMALL: Vec2 = Vec2::new(102.0, 74.0);
const SMALL_ROW: f32 = 120.0;
const SIDE_BY_SIDE: usize = 5;

/// The table of a window, measured before it is drawn.
struct Table<'a> {
    window: &'a rules::Window,
    s: f32,
    icon: f32,
    columns: Vec<f32>,
    /// Numbers stand at the right edge of their column.
    numbers: Vec<bool>,
}

impl<'a> Table<'a> {
    fn height_of(window: &rules::Window, line: &TableLine) -> f32 {
        match line {
            TableLine::Heading(name) if name.is_empty() => 18.0,
            TableLine::Heading(_) => HEADING,
            TableLine::Fact(..) => 32.0,
            TableLine::Pictures(all) => all.len().div_ceil(SIDE_BY_SIDE) as f32 * SMALL_ROW,
            TableLine::Row { icon: Some(_), .. } => TALL_ROW,
            TableLine::Row { .. } if window.scene == Some(Scene::Town) => TOWN_ROW,
            TableLine::Row { .. } => ROW,
        }
    }
    /// Columns without names need no line above a heading.
    fn has_header(window: &rules::Window) -> bool {
        let named = window.columns.iter().any(|name| !name.is_empty());
        named || !window.columns.is_empty() && !matches!(window.table.first(), Some(TableLine::Heading(_)))
    }
    /// Without the scale.
    fn height(window: &rules::Window) -> f32 {
        let header = if Self::has_header(window) { HEADING } else { 0.0 };
        header + window.table.iter().map(|line| Self::height_of(window, line)).sum::<f32>()
    }
    fn new(window: &'a rules::Window, s: f32) -> Self {
        let mut columns: Vec<f32> = window.columns.iter().map(|c| width(c, 20.0 * s)).collect();
        let mut numbers = vec![true; columns.len()];
        let mut icon = 0.0;
        for line in &window.table {
            let TableLine::Row { icon: picture, cells, .. } = line else { continue };
            if picture.is_some() {
                icon = ICON * s;
            }
            for (n, cell) in cells.iter().enumerate() {
                columns[n] = columns[n].max(width(cell, 26.0 * s));
                numbers[n] &= cell.trim_start_matches('$').chars().all(|c| c.is_ascii_digit() || c == '-');
            }
        }
        Table { window, s, icon, columns, numbers }
    }
    fn gap(&self) -> f32 {
        30.0 * self.s
    }
    fn width(&self) -> f32 {
        let facts = self.window.table.iter().map(|line| match line {
            TableLine::Fact(name, value) => width(name, 26.0 * self.s) + width(value, 26.0 * self.s),
            TableLine::Pictures(all) => all.len().min(SIDE_BY_SIDE) as f32 * SMALL.x * self.s,
            _ => 0.0,
        });
        let facts = facts.fold(0.0, f32::max) + self.gap() * 2.0;
        let rows = 28.0 * self.s + self.icon + self.columns.iter().map(|c| c + self.gap()).sum::<f32>();
        rows.max(facts)
    }
    /// Draws the table and gives the places of its rows.
    fn draw(&self, x: f32, mut y: f32, wide: f32, selected: usize, picture: impl Fn(Scene, Rect)) -> Vec<Rect> {
        let s = self.s;
        let first = x + 28.0 * s + self.icon;
        let cell = |n: usize, line: &str, size: f32, y: f32, color: Color| {
            let left = first + self.columns[..n].iter().map(|c| c + self.gap()).sum::<f32>();
            let push = if self.numbers[n] { self.columns[n] - width(line, size) } else { 0.0 };
            text(line, left + push, y, size, color);
        };
        if Self::has_header(self.window) {
            for (n, name) in self.window.columns.iter().enumerate() {
                cell(n, name, 20.0 * s, y + 20.0 * s, DIM);
            }
            y += HEADING * s;
        }
        let mut places = vec![];
        for line in &self.window.table {
            let high = Self::height_of(self.window, line) * s;
            match line {
                TableLine::Heading(name) => {
                    text(name, x, y + 24.0 * s, 24.0 * s, GOLD);
                    draw_rectangle(x, (y + high - 6.0 * s).round(), wide - 16.0 * s, s.max(1.0), dark_line());
                }
                TableLine::Fact(name, value) => {
                    let (size, base) = (26.0 * s, y + 21.0 * s);
                    text(name, x, base, size, TEXT);
                    text(value, x + wide - 16.0 * s - width(value, size), base, size, WHITE);
                }
                TableLine::Pictures(all) => {
                    for (n, (scene, number)) in all.iter().enumerate() {
                        let cell = vec2((n % SIDE_BY_SIDE) as f32 * SMALL.x, (n / SIDE_BY_SIDE) as f32 * SMALL_ROW);
                        let at = vec2(x, y + 10.0 * s) + cell * s;
                        // Wider than its place: the pictures have empty edges.
                        let side = 2.0 * s;
                        picture(*scene, Rect::new(at.x - side, at.y, SMALL.x * s + side * 2.0, SMALL.y * s));
                        let size = 24.0 * s;
                        let middle = at.x + (SMALL.x * s - width(number, size)) / 2.0;
                        text(number, middle, at.y + SMALL.y * s + 22.0 * s, size, WHITE);
                    }
                }
                TableLine::Row { icon, cells, warning } => {
                    let place = Rect::new(x - 8.0 * s, y, wide, high);
                    let marked = places.len() == selected;
                    if marked {
                        draw_rectangle(place.x, place.y, place.w, place.h, marked_line());
                    }
                    let base = y + high / 2.0 + 8.0 * s;
                    let key = self.window.choices[places.len()].key.to_ascii_uppercase();
                    text(&key.to_string(), x, base, 26.0 * s, GOLD);
                    if let Some(scene) = icon {
                        // The new pictures fill their place to the top.
                        let room = vec2(ICON, if classic() { TALL_ROW } else { TALL_ROW - 6.0 });
                        let size = room * s;
                        // Wider than its column for the same reason.
                        let side = 24.0 * s;
                        let left = x + 20.0 * s - side;
                        picture(*scene, Rect::new(left, y + high - size.y - 2.0 * s, size.x + side * 2.0, size.y));
                    }
                    for (n, value) in cells.iter().enumerate() {
                        let color = match (*warning && n + 1 == cells.len() && !(marked && classic()), marked) {
                            (true, _) => WARNING,
                            (_, true) => WHITE,
                            _ => TEXT,
                        };
                        cell(n, value, 26.0 * s, base, color);
                    }
                    places.push(place);
                }
            }
            y += high;
        }
        places
    }
}

/// Where a window stands.
#[derive(Clone, Copy)]
pub enum Place {
    /// In the middle of the screen.
    Middle,
    /// In the middle of what the side panel leaves free, if the window fits there.
    BesidePanel,
    /// At the top, from the first place to the right, but not beyond the second one.
    Aside(f32, f32),
}

/// Draws a window and gives the places of its choices. `field` is what the player
/// has typed so far.
pub fn window(
    window: &rules::Window,
    selected: usize,
    field: Option<Field>,
    stands: Place,
    picture: impl Fn(Scene, Rect),
) -> Vec<Rect> {
    let (sw, sh) = (screen_width(), screen_height());
    let mut s = scale();
    // Long lists get smaller letters instead of leaving the screen.
    let in_table = window.table.iter().filter(|l| matches!(l, TableLine::Row { .. })).count();
    // The castle is three tiles wide and needs a larger place than the rest.
    let scene = match window.scene {
        None | Some(Scene::Town) => 0.0,
        Some(Scene::Castle) => 310.0,
        Some(_) => 190.0,
    };
    let pad = 28.0;
    let widest_text = if scene > 0.0 { 620.0 } else { 720.0 };
    let room = |s: f32| (sw * 0.86 - (scene + pad * 3.0) * s).min(widest_text * s);
    let broken = |text: &str, s: f32| -> Vec<String> {
        text.split('\n').flat_map(|l| paragraph(l, 26.0 * s, room(s))).collect()
    };
    let texts = |s: f32| {
        let lines: Vec<String> = window.lines.iter().flat_map(|l| broken(l, s)).collect();
        let choices = window.choices[in_table..].iter();
        let labels: Vec<Label> = choices.map(|c| Label::new(c, 26.0 * s, room(s))).collect();
        let note = window.note.as_ref().map_or(vec![], |note| broken(note, s));
        let label_lines: usize = labels.iter().map(|l| l.lines.len()).sum();
        (lines, labels, note, label_lines)
    };
    let (lines, _, note, label_lines) = texts(s);
    let rows = lines.len() + label_lines + 3 + note.len();
    // The town has a wide picture above the text.
    let has_banner = window.scene == Some(Scene::Town);
    let banner = if has_banner { vec2(540.0, 312.0) } else { Vec2::ZERO };
    let tall = rows as f32 * 32.0 + Table::height(window) + banner.y * 1.05;
    s *= (sh * 0.9 / (tall * s)).min(1.0);
    let banner = banner * s;
    let banner_space = if has_banner { banner.y + 14.0 * s } else { 0.0 };
    let table = Table::new(window, s);
    let table_height = Table::height(window) * s;
    let (size, line) = (26.0 * s, 32.0 * s);
    let (lines, labels, note, label_lines) = texts(s);
    let (pad, scene) = (pad * s, scene * s);
    let scene_height = scene.min(190.0 * s);
    let widest = lines.iter().chain(&note).map(|l| width(l, size));
    let widest = widest.chain(labels.iter().map(|l| l.width(size))).fold(0.0, f32::max);
    let title_size = 34.0 * s;
    let title = if window.title.is_empty() { 0.0 } else { title_size + 14.0 * s };
    let gap = if labels.is_empty() || lines.is_empty() { 0.0 } else { 12.0 * s };
    let field_height = if field.is_some() { 48.0 * s } else { 0.0 };
    let note_height = if note.is_empty() { 0.0 } else { note.len() as f32 * line + 12.0 * s };
    let text_height =
        note_height + title + (lines.len() + label_lines) as f32 * line + gap + field_height + table_height + banner_space;
    let text_width = widest.max(width(&window.title, title_size)).max(300.0 * s).max(table.width()).max(banner.x) + 16.0 * s;
    let text_width = text_width.max(width(window.help.unwrap_or(""), 20.0 * s));
    let scene_space = if scene > 0.0 { scene + pad } else { 0.0 };
    let hint = 26.0 * s;
    let area = vec2(
        text_width + scene_space + pad * 2.0,
        text_height.max(scene_height * if window.icons.is_empty() { 1.0 } else { 1.9 }) + pad * 2.0 + hint,
    );
    let mut at = (vec2(sw, sh) - area) / 2.0;
    match stands {
        Place::Aside(left, right) => at = vec2(left.min(right - area.x).max(8.0 * s), at.y.min(24.0 * s)),
        Place::BesidePanel if area.x + 16.0 * s <= side_area().x => at.x = (side_area().x - area.x) / 2.0,
        Place::BesidePanel | Place::Middle => {}
    }
    let at = at.round();
    frame(Rect::new(at.x, at.y, area.x, area.y));
    if has_banner {
        let wide = area.x - pad * 2.0;
        let place = Rect::new((at.x + pad + (wide - banner.x) / 2.0).round(), at.y + pad, banner.x, banner.y);
        draw_rectangle(place.x, place.y, place.w, place.h, hollow());
        picture(Scene::Town, place);
        draw_rectangle_lines(place.x, place.y, place.w, place.h, 2.0, dark_line());
    } else if let Some(what) = window.scene {
        let place = Rect::new(at.x + pad, at.y + pad, scene, scene_height);
        draw_rectangle(place.x, place.y, place.w, place.h, hollow());
        picture(what, Rect::new(place.x + 8.0, place.y + 8.0, place.w - 16.0, place.h - 16.0));
        draw_rectangle_lines(place.x, place.y, place.w, place.h, 2.0, dark_line());
        for (i, &icon) in window.icons.iter().enumerate() {
            let side = (scene - 8.0) / 2.0;
            let cell = vec2((i % 2) as f32, (i / 2) as f32) * (side + 8.0);
            let corner = place.point() + vec2(0.0, scene_height + 8.0) + cell;
            draw_rectangle(corner.x, corner.y, side, side, hollow());
            picture(icon, Rect::new(corner.x + 6.0, corner.y + 6.0, side - 12.0, side - 12.0));
        }
    }
    let x = at.x + pad + scene_space;
    let mut y = at.y + pad + banner_space;
    if title > 0.0 {
        text(&window.title, x, y + title_size * 0.75, title_size, GOLD);
        y += title;
    }
    for l in &lines {
        window_line(l, x, y + size * 0.8, size);
        y += line;
    }
    let mut places = vec![];
    if in_table > 0 || table_height > 0.0 {
        places = table.draw(x, y, text_width, selected, &picture);
        y += table_height;
    }
    y += gap;
    for (i, label) in labels.iter().enumerate() {
        let i = i + in_table;
        let high = label.lines.len() as f32 * line;
        let place = Rect::new(x - 8.0 * s, y - 2.0 * s, text_width, high);
        if i == selected {
            draw_rectangle(place.x, place.y, place.w, place.h, marked_line());
        }
        text(&label.key, x, y + size * 0.8, size, GOLD);
        let after = Label::indent(&label.key, size);
        let color = if i == selected { WHITE } else { TEXT };
        for (n, (part, explains)) in label.lines.iter().enumerate() {
            let color = if *explains && i != selected { DIM } else { color };
            text(part, x + after, y + n as f32 * line + size * 0.8, size, color);
        }
        places.push(place);
        y += high;
    }
    for (n, l) in note.iter().enumerate() {
        text(l, x, y + 12.0 * s + n as f32 * line + size * 0.8, size, TEXT);
    }
    y += note_height;
    let typing = field.is_some();
    if let Some(Field { typed, marked }) = field {
        let blink = if get_time() % 1.0 < 0.5 { "_" } else { "" };
        draw_rectangle(x, y + 6.0 * s, text_width - 16.0 * s, 36.0 * s, Color::new(0.0, 0.0, 0.0, 0.5));
        if marked {
            draw_rectangle(x + 6.0 * s, y + 9.0 * s, width(typed, size) + 8.0 * s, 30.0 * s, marked_line());
        }
        text(&format!("{typed}{blink}"), x + 10.0 * s, y + 31.0 * s, size, WHITE);
    }
    let help = match (typing, window.choices.is_empty(), window.must_choose) {
        (true, ..) => t!("window.help_input"),
        (_, true, _) => t!("window.any_key"),
        (_, _, true) => t!("window.choose_one"),
        _ => window.help.unwrap_or(t!("window.leave")),
    };
    let small = 20.0 * s;
    text(help, at.x + area.x - pad - width(help, small), at.y + area.y - 16.0 * s, small, DIM);
    places
}

/// The screen of the ritual stone, laid out as in 1993: the spells above, the new
/// troop below on the left, the donor on the right, the line of battle at the
/// edge. Gives the places of the choices of the window.
pub fn ritual(
    window: &rules::Window,
    ritual: &rules::Ritual,
    selected: usize,
    status: &Status,
    picture: impl Fn(Scene, Rect),
) -> Vec<Rect> {
    let s = scale();
    let pad = 24.0 * s;
    let cross = vec2(780.0, 650.0) * s;
    let troops = 170.0 * s;
    let area = vec2(cross.x + troops + pad * 3.0, cross.y + 154.0 * s);
    let at = ((vec2(screen_width(), screen_height()) - area) / 2.0).round();
    frame(Rect::new(at.x, at.y, area.x, area.y));
    let left = at.x + pad;
    let edge = left + cross.x;
    let size = 24.0 * s;
    let right = |line: &str, x: f32, y: f32, color: Color| text(line, x - width(line, size), y, size, color);
    text(t!("ritual.title"), left, at.y + 44.0 * s, 34.0 * s, GOLD);
    right(&t!("ritual.power", n = ritual.power), edge, at.y + 42.0 * s, WHITE);

    let cross = status.draw_cross(Rect::new(left, at.y + 104.0 * s, cross.x, cross.y));
    // Relics lie in the arms of the cross.
    for (n, &relic) in ritual.relics.iter().enumerate() {
        let x = [0.015, 0.14, 0.75, 0.875][n % 4];
        let side = vec2(0.11, 0.13) * cross.size();
        picture(relic, Rect::new(cross.x + x * cross.w, cross.y + 0.435 * cross.h, side.x, side.y));
    }
    let mut places = vec![];
    let choosing_spell = ritual.spell.is_none();
    for (n, (name, price)) in ritual.spells.iter().enumerate() {
        let row = Rect::new(left - 8.0 * s, at.y + (62.0 + n as f32 * 29.0) * s, cross.w + 16.0 * s, 29.0 * s);
        let marked = if choosing_spell { n == selected } else { ritual.spell == Some(n) };
        if marked {
            draw_rectangle(row.x, row.y, row.w, row.h, either(Color::new(0.36, 0.30, 0.18, 1.0), look::BAR));
        }
        let base = row.y + 21.0 * s;
        let color = if marked { WHITE } else if choosing_spell { TEXT } else { DIM };
        text(&(n + 1).to_string(), left, base, size, GOLD);
        text(name, left + 26.0 * s, base, size, color);
        right(&price.to_string(), edge, base, color);
        if choosing_spell {
            places.push(row);
        }
    }

    let donor = ritual.donors.get(if choosing_spell { usize::MAX } else { selected });
    let list = |x: f32, name: &str, values: Option<&rules::Qualities>| {
        let wide = cross.w * 0.33;
        let mut y = cross.y + cross.h * 0.70;
        text(name, x, y, size, GOLD);
        for n in 0..values.map_or(7, |v| v.len()) {
            y += 25.0 * s;
            text(rules::quality_name(n), x, y, size, DIM);
            let value = values.map_or("-", |v| v[n].as_str());
            right(value, x + wide, y, TEXT);
        }
    };
    list(left, ritual.name, ritual.body.as_ref().map(|b| &b.1));
    let name = donor.map_or(t!("ritual.donor_name"), |d| rules::creature_name(d.0));
    list(edge - cross.w * 0.33, name, donor.map(|d| &d.1));
    if let Some((species, _)) = ritual.body {
        let place = Rect::new(
            cross.x + cross.w * 0.397,
            cross.y + cross.h * 0.40,
            cross.w * 0.206,
            cross.h * 0.20,
        );
        draw_rectangle(place.x, place.y, place.w, place.h, BLACK);
        picture(Scene::Creature(species), place);
    }

    let x = edge + pad;
    let high = (area.y - 100.0 * s) / 5.0;
    for (n, (species, _)) in ritual.donors.iter().enumerate() {
        let place = Rect::new(x, at.y + 24.0 * s + n as f32 * high, troops, high - 8.0 * s);
        let marked = !choosing_spell && n == selected;
        draw_rectangle(place.x, place.y, place.w, place.h, hollow());
        picture(Scene::Creature(*species), Rect::new(place.x, place.y, place.w, place.h - 26.0 * s));
        if !marked {
            draw_rectangle(place.x, place.y, place.w, place.h, Color::new(0.055, 0.065, 0.13, 0.45));
        }
        let color = if marked { WHITE } else { DIM };
        draw_rectangle_lines(place.x, place.y, place.w, place.h, 3.0 * s, if marked { bright_line() } else { dark_line() });
        text(&format!("{}  {}", n + 1, rules::creature_name(*species)), x + 8.0 * s, place.bottom() - 8.0 * s, 20.0 * s, color);
        if !choosing_spell {
            places.push(place);
        }
    }
    debug_assert_eq!(places.len(), window.choices.len());
    let help = if choosing_spell {
        t!("ritual.help_spell")
    } else {
        t!("ritual.help_donor")
    };
    let small = 20.0 * s;
    text(help, at.x + area.x - pad - width(help, small), at.y + area.y - 16.0 * s, small, DIM);
    places
}

/// The words over and under the picture of a lost game.
pub fn defeat(picture: Rect, reason: &str) {
    let s = scale();
    let size = 34.0 * s;
    let line = t!("ending.sorry");
    let middle = screen_width() / 2.0;
    draw_rectangle_lines(picture.x, picture.y, picture.w, picture.h, 4.0 * s, bright_line());
    text(line, middle - width(line, size) / 2.0, picture.y - 18.0 * s, size, GOLD);
    let size = 26.0 * s;
    text(reason, middle - width(reason, size) / 2.0, picture.bottom() + 34.0 * s, size, TEXT);
}

/// Marks the tiles beside the hero, bright where the workers have something to
/// do, and asks for one. A place is the middle of a tile and its size.
pub fn sides(question: &str, places: [(Vec2, Vec2); 4], suits: [bool; 4]) {
    let s = scale();
    let glow = 0.75 + 0.25 * (get_time() as f32 * 5.0).sin();
    for (n, ((middle, tile), suits)) in places.into_iter().zip(suits).enumerate() {
        let corner = (middle - tile / 2.0).round();
        let color = if suits { Color::new(1.0, 0.86, 0.45, glow) } else { Color::new(0.85, 0.87, 0.92, 0.55) };
        if suits {
            draw_rectangle(corner.x, corner.y, tile.x, tile.y, Color { a: 0.22 * glow, ..color });
        }
        draw_rectangle_lines(corner.x, corner.y, tile.x, tile.y, 6.0 * s, color);
        // An arrow away from the hero.
        let out = Vec2::from([(0.0, -1.0), (-1.0, 0.0), (1.0, 0.0), (0.0, 1.0)][n]);
        let long = tile.y * 0.16;
        let (tip, back) = (middle + out * long, middle - out * long);
        let wing = vec2(out.y, out.x) * long;
        draw_triangle(tip, back + wing, back - wing, color);
    }
    let size = 26.0 * s;
    let line = t!("workers.where_help", question = question);
    let area = vec2(width(&line, size) + 48.0 * s, 58.0 * s);
    let at = vec2((screen_width() - area.x) / 2.0, screen_height() - area.y - 60.0 * s).round();
    frame(Rect::new(at.x, at.y, area.x, area.y));
    text(&line, at.x + 24.0 * s, at.y + 37.0 * s, size, TEXT);
}

/// The top line of the demo: the island and the looks to choose from.
pub fn looks_bar(island: &str, looks: &[&str], current: usize) {
    let s = scale();
    let (size, pad) = (26.0 * s, 16.0 * s);
    draw_rectangle(0.0, 0.0, screen_width(), 46.0 * s, panel());
    text(island, pad, 31.0 * s, size, GOLD);
    let mut x = pad * 3.0 + width(island, size);
    for (n, name) in looks.iter().enumerate() {
        let label = format!("{}  {name}", n + 1);
        let wide = width(&label, size);
        let chosen = current == n;
        if chosen {
            draw_rectangle(x - pad / 2.0, 6.0 * s, wide + pad, 34.0 * s, marked_line());
        }
        text(&label, x, 31.0 * s, size, if chosen { WHITE } else { DIM });
        x += wide + pad * 2.0;
    }
}

fn map_color(tile: u8) -> Color {
    use rules::*;
    let [r, g, b] = match tile {
        SAND..=47 => [230, 205, 95],
        ROAD => [170, 165, 155],
        WATER..=63 => [60, 80, 200],
        FOREST..=79 => [20, 110, 45],
        MOUNTAIN..=95 => [150, 92, 48],
        CASTLE_LEFT..=CASTLE_RIGHT => [255, 255, 255],
        OWN_CASTLE_GATE => [90, 140, 255],
        SHIP => [240, 240, 255],
        TOWN => [255, 120, 220],
        ARMY => [225, 45, 45],
        WIZARD => [255, 150, 40],
        MAGE => [150, 60, 200],
        TREASURE | SCROLL => [255, 240, 120],
        DWELLING | UNDERGROUND | STONE | GUARDIAN => [70, 230, 230],
        _ => [85, 190, 85],
    };
    Color::from_rgba(r, g, b, 255)
}

/// The map of 1993: a coloured point for every tile.
fn small_map(map: &Island, area: Rect, hero: Vec2, everything: bool) {
    let px = area.w / SIZE as f32;
    for y in 0..SIZE as i32 {
        for x in 0..SIZE as i32 {
            if everything || map.is_seen((x, y)) {
                let color = map_color(map.tile((x, y)));
                let at = (area.x + x as f32 * px, area.y + y as f32 * px);
                draw_rectangle(at.0, at.1, px + 0.5, px + 0.5, color);
            }
        }
    }
    let dot = area.point() + (hero + 0.5) * px;
    draw_circle(dot.x, dot.y, px * 1.6 + 1.0, BLACK);
    draw_circle(dot.x, dot.y, px * 1.6, WHITE);
}

/// Between two pictures of the side panel.
const ICON_GAP: f32 = 7.0;

/// The size of a panel picture: a whole enlargement keeps all pixels equal.
fn icon_size() -> Vec2 {
    let dpi = screen_dpi_scale();
    let fit = 102.0 * scale() / GRID.x * dpi;
    GRID * if fit >= 1.0 { fit.floor() } else { fit } / dpi
}

/// From one picture with words to the next: three lines have to fit.
fn section() -> f32 {
    let s = scale();
    (icon_size().y + ICON_GAP * s).max(76.0 * s)
}

/// Where the side panel is: clicks there do not reach the ground.
pub fn side_area() -> Rect {
    let s = scale();
    if !hints() {
        // Only the pictures, as in 1993.
        let (icon, pad) = (icon_size(), 12.0 * s);
        let h = (icon.y + ICON_GAP * s) * ICONS.len() as f32 - ICON_GAP * s + pad * 2.0;
        let w = icon.x + pad * 2.0;
        return Rect::new(screen_width() - w - 14.0 * s, 14.0 * s, w, h);
    }
    let w = 236.0 * s;
    let icons = section() * ICONS.len() as f32;
    Rect::new(screen_width() - w - 14.0 * s, 14.0 * s, w, w + icons + 38.0 * s)
}

/// The map of the island, the five pictures of the original and what they mean.
pub fn side_panel(game: &Game, everything: bool, status: &Status, chart: &mut Chart, art: Pictures) {
    let s = scale();
    let area = side_area();
    frame(area);
    let pad = 12.0 * s;
    let dpi = screen_dpi_scale();
    if !hints() {
        for (n, what) in ICONS.into_iter().enumerate() {
            let icon = icon_size();
            let at = area.point() + vec2(pad, pad + n as f32 * (icon.y + ICON_GAP * s));
            let at = (at * dpi).round() / dpi;
            status.draw(what, game, Rect::new(at.x, at.y, icon.x, icon.y));
        }
        return;
    }
    let map = Rect::new(area.x + pad, area.y + pad, area.w - pad * 2.0, area.w - pad * 2.0);
    draw_rectangle(map.x, map.y, map.w, map.h, BLACK);
    if classic() {
        let hero = vec(game.hero);
        small_map(game.map(), map, hero, everything);
    } else {
        chart.draw_small(game, map, everything, art);
    }
    let contract = game.contract_castle();
    let castle =
        contract.map_or(t!("panel.no_contract"), |(i, n)| castle_name(game.islands[i].castles[n].name));
    let icon = icon_size();
    let (size, small) = (23.0 * s, 20.0 * s);
    let mut y = map.y + map.h + 12.0 * s;
    for what in ICONS {
        let (name, value, more) = match what {
            Icon::Contract => (t!("panel.contract"), castle.to_string(), String::new()),
            Icon::SiegeEngine => {
                let owned = if game.siege_engine { t!("common.yes") } else { t!("common.no") };
                (t!("panel.engine"), owned.into(), String::new())
            }
            Icon::Magic => (
                t!("panel.magic"),
                game.magic.to_string(),
                t!("panel.scrolls", held = game.scrolls_held(), capacity = game.scroll_capacity),
            ),
            Icon::Gold => (t!("panel.gold"), game.gold.to_string(), t!("panel.income", gold = game.income)),
            Icon::Map => (t!("panel.map"), t!("panel.map_parts", n = game.map_parts), String::new()),
        };
        let at = vec2(map.x, y);
        // Whole physical pixels, or the picture would get uneven ones.
        let at = (at * dpi).round() / dpi;
        status.draw(what, game, Rect::new(at.x, at.y, icon.x, icon.y));
        let left = at.x + icon.x + 10.0 * s;
        let room = map.x + map.w - left;
        let line = |words: &str, row: f32, size: f32, color: Color| {
            let size = fitted(words, size, room);
            text(words, left, at.y + row * s, size, color);
        };
        line(name, 18.0, small, DIM);
        line(&value, 42.0, size, if what == Icon::Gold { GOLD } else { TEXT });
        if !more.is_empty() {
            line(&more, 63.0, small, DIM);
        }
        y += section();
    }
    let leadership = game.total_leadership().to_string();
    text(t!("hero.leadership"), map.x, y + 18.0 * s, size, DIM);
    text(&leadership, map.x + map.w - width(&leadership, size), y + 18.0 * s, size, TEXT);
}

pub fn title_bar(game: &Game) {
    let s = scale();
    let moves = if game.extra_days > 0 {
        t!("map.time_stands", n = game.extra_days)
    } else {
        t!("map.moves", n = game.days, most = WEEK_DAYS)
    };
    let calm = match game.enemy_grace {
        0 => String::new(),
        n => format!("    {}", t!("map.calm", n = n)),
    };
    let title = format!(
        "{}    {}    {moves}{calm}",
        island_name(game.island),
        t!("map.week", n = game.week(), most = game.week_limit()),
    );
    // Without the line of keys below, this tells how to find them, as in 1993.
    let title = if hints() { title } else { format!("{title}    {}", t!("map.all_keys")) };
    let size = fitted(&title, 28.0 * s, side_area().x - 60.0 * s);
    let area = Rect::new(14.0 * s, 14.0 * s, width(&title, size) + 32.0 * s, 46.0 * s);
    plate(area);
    text(&title, area.x + 16.0 * s, area.y + 31.0 * s, size, GOLD);
}

pub fn help_bar(help: &str) {
    let s = scale();
    let (sw, sh) = (screen_width(), screen_height());
    let lines = key_lines(help, 21.0 * s, sw - 32.0);
    let high = (12.0 + 20.0 * lines.len() as f32) * s;
    draw_rectangle(0.0, sh - high, sw, high, panel());
    for (n, line) in lines.iter().rev().enumerate() {
        let size = fitted(line, 21.0 * s, sw - 32.0);
        text(line, 16.0, sh - (10.0 + 20.0 * n as f32) * s, size, DIM);
    }
}

/// The wide letters of 1993 cannot shrink much: a line of keys too long for them
/// is cut in two between two keys.
pub fn key_lines(help: &str, size: f32, room: f32) -> Vec<&str> {
    if !classic() || width(help, size) <= room {
        return vec![help];
    }
    let gaps = help.match_indices("   ").map(|(at, _)| at);
    match gaps.min_by_key(|at| at.abs_diff(help.len() / 2)) {
        Some(at) => vec![help[..at].trim(), help[at..].trim()],
        None => vec![help],
    }
}

pub fn message(line: &str, seconds_left: f32) {
    let s = scale();
    let alpha = seconds_left.clamp(0.0, 1.0);
    let size = 30.0 * s;
    let w = width(line, size);
    let (left, sh) = ((screen_width() - w) / 2.0, screen_height());
    let place = Rect::new(left - 20.0 * s, sh - 100.0 * s, w + 40.0 * s, 48.0 * s);
    draw_rectangle(place.x, place.y, place.w, place.h, Color { a: 0.85 * alpha, ..panel() });
    let border = Color { a: alpha, ..dark_line() };
    draw_rectangle_lines(place.x, place.y, place.w, place.h, (3.0 * s).max(2.0), border);
    text(line, left, sh - 68.0 * s, size, Color { a: alpha, ..WHITE });
}

/// The map of the island over the whole screen.
pub fn big_map(game: &Game, everything: bool, chart: &mut Chart, art: Pictures) {
    let s = scale();
    let side = (screen_height() * 0.80).min(screen_width() * 0.6);
    let side = if classic() { side } else { chart::side(side) };
    let pad = 20.0 * s;
    // The new map has the legend beside it.
    let legend = if classic() { 0.0 } else { 250.0 * s };
    let (w, h) = (side + pad * 2.0 + legend, side + pad * 2.0 + 74.0 * s);
    let at = vec2((screen_width() - w) / 2.0, (screen_height() - h) / 2.0).round();
    frame(Rect::new(at.x, at.y, w, h));
    text(island_name(game.island), at.x + pad, at.y + pad + 22.0 * s, 34.0 * s, GOLD);
    let place = t!("map.point", x = game.hero.0, y = game.hero.1);
    let size = 26.0 * s;
    text(&place, at.x + w - pad - width(&place, size), at.y + pad + 20.0 * s, size, TEXT);
    let map = Rect::new(at.x + pad, at.y + pad + 38.0 * s, side, side);
    draw_rectangle(map.x, map.y, map.w, map.h, BLACK);
    if classic() {
        let hero = vec(game.hero);
        small_map(game.map(), map, hero, everything);
    } else {
        let signs = chart.draw_big(game, map, everything, art);
        let beside = Rect::new(map.right() + pad, map.y, legend - pad, map.h);
        chart.legend(game, &signs, beside, art);
    }
    let help = if game.map().local_map {
        t!("map.close_map")
    } else {
        t!("window.any_key")
    };
    let small = 20.0 * s;
    text(help, at.x + w - pad - width(help, small), at.y + h - 16.0 * s, small, DIM);
}
