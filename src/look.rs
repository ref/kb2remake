//! The look of 1993 for everything that is not the map: the letters of the game,
//! its colours and its frames. The map has its own pictures in `view`.

use crate::pixels::{decode, upload};
use macroquad::prelude::*;
use std::cell::{Cell, OnceCell};

thread_local! {
    static CLASSIC: Cell<bool> = const { Cell::new(false) };
    static HINTS: Cell<bool> = const { Cell::new(true) };
    static LETTERS: OnceCell<&'static Texture2D> = const { OnceCell::new() };
}

/// Whether the player has chosen the graphics of 1993.
pub fn classic() -> bool {
    CLASSIC.get()
}
pub fn set_classic(on: bool) {
    CLASSIC.set(on);
}

/// Whether the screen shows more than in 1993: health, damage and shields, where a
/// troop can go and whom it can hit, the small map and the numbers beside it.
pub fn hints() -> bool {
    HINTS.get()
}
pub fn set_hints(on: bool) {
    HINTS.set(on);
}

/// Whether the screen should be the one of 1993 and nothing more.
pub fn as_in_1993() -> bool {
    classic() && !hints()
}

/// The colours of the EGA screen that the windows used.
pub const GREY: Color = Color::new(2.0 / 3.0, 2.0 / 3.0, 2.0 / 3.0, 1.0);
pub const GREEN: Color = Color::new(0.0, 2.0 / 3.0, 0.0, 1.0);
pub const LIGHT_GREEN: Color = Color::new(1.0 / 3.0, 1.0, 1.0 / 3.0, 1.0);
/// Behind the chosen line of a list.
pub const BAR: Color = Color::new(2.0 / 3.0, 0.0, 0.0, 1.0);
const LIGHT_RED: Color = Color::new(1.0, 1.0 / 3.0, 1.0 / 3.0, 1.0);

/// 8x8 letters, 16 in a row, in the order of the DOS code page 866.
const FONT: &[u8] = include_bytes!("../assets/original/font.png");
const LETTER: f32 = 8.0;

/// The place of a letter in the font. The font ends before the letter `ё`.
fn code(letter: char) -> Option<u8> {
    let n = letter as u32;
    match n {
        0x20..=0x7e => Some(n as u8),
        0x410..=0x43f => Some((n - 0x410) as u8 + 0x80),
        0x440..=0x44f => Some((n - 0x440) as u8 + 0xe0),
        0x401 => Some(0x85),
        0x451 => Some(0xa5),
        _ => None,
    }
}

/// Physical pixels of the screen for a pixel of a letter, across and down. The
/// pixels of 1993 were taller than wide. About as large as our usual letters.
fn pixel(size: f32, dpi: f32) -> Vec2 {
    let x = (size * dpi * 0.055).round().max(1.0);
    vec2(x, (x * 1.4).round().max(2.0))
}

pub fn width(line: &str, size: f32) -> f32 {
    let dpi = screen_dpi_scale();
    line.chars().count() as f32 * LETTER * pixel(size, dpi).x / dpi
}

/// How high the capitals stand.
pub fn height(size: f32) -> f32 {
    let dpi = screen_dpi_scale();
    7.0 * pixel(size, dpi).y / dpi
}

/// The largest size up to `size` with which so many letters fit.
pub fn fitting(letters: usize, size: f32, room: f32) -> f32 {
    let dpi = screen_dpi_scale();
    let most = (room * dpi / (letters.max(1) as f32 * LETTER)).floor().max(1.0);
    if pixel(size, dpi).x <= most { size } else { most / (dpi * 0.055) }
}

/// The colours of our windows as one of the few of the old ones.
fn tone(color: Color) -> Color {
    let bright = color.r * 0.3 + color.g * 0.59 + color.b * 0.11;
    let near = if color.r > 0.85 && color.g < 0.6 {
        LIGHT_RED
    } else if bright > 0.8 {
        WHITE
    } else if bright < 0.15 {
        BLACK
    } else {
        GREY
    };
    Color { a: color.a, ..near }
}

/// `y` is the line the letters stand on.
pub fn text(line: &str, x: f32, y: f32, size: f32, color: Color) {
    let dpi = screen_dpi_scale();
    let pixel = pixel(size, dpi);
    let top = (y * dpi).round() / dpi - 7.0 * pixel.y / dpi;
    letters(line, vec2(x, top), pixel, tone(color));
}

/// White letters with pixels of a given size; `at` is their top left corner.
pub fn exact(line: &str, at: Vec2, pixel: Vec2) {
    letters(line, at, pixel, WHITE);
}

fn letters(line: &str, at: Vec2, pixel: Vec2, color: Color) {
    LETTERS.with(|letters| {
        let texture = letters.get_or_init(|| {
            let mut image = decode(FONT);
            for p in image.get_image_data_mut() {
                p[3] = p[0];
            }
            // Kept to the end: the screen may be gone before this place is.
            Box::leak(Box::new(upload(&image, FilterMode::Nearest)))
        });
        let dpi = screen_dpi_scale();
        let step = pixel * LETTER / dpi;
        let at = (at * dpi).round() / dpi;
        for (n, letter) in line.chars().enumerate() {
            let code = code(letter).unwrap_or(b'?');
            let from = vec2((code % 16) as f32, (code / 16) as f32) * LETTER;
            let params = DrawTextureParams {
                dest_size: Some(step),
                source: Some(Rect::new(from.x, from.y, LETTER, LETTER)),
                ..Default::default()
            };
            draw_texture_ex(texture, at.x + n as f32 * step.x, at.y, color, params);
        }
    });
}

/// `DrawDialog`: a black window with a white border and a grey one inside.
pub fn dialog(area: Rect, line: f32) {
    let line = line.round().max(1.0);
    for (inset, color) in [(0.0, WHITE), (line, GREY), (line * 2.0, BLACK)] {
        let (w, h) = (area.w - inset * 2.0, area.h - inset * 2.0);
        draw_rectangle(area.x + inset, area.y + inset, w, h, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_old_font_has_every_letter() {
        let image = decode(FONT);
        let (wide, side) = (image.width(), LETTER as usize);
        let files = [include_str!("../assets/lang/en.txt"), include_str!("../assets/lang/ru.txt")];
        for letter in files.concat().chars().filter(|&c| c != '\n' && c != ' ') {
            let code = code(letter).unwrap_or_else(|| panic!("no {letter:?}")) as usize;
            let (left, top) = (code % 16 * side, code / 16 * side);
            let lit = (0..side * side)
                .filter(|i| image.bytes[((top + i / side) * wide + left + i % side) * 4] > 0)
                .count();
            assert!(lit > 0, "{letter:?} is empty");
        }
    }

    #[test]
    fn letters_grow_by_whole_pixels() {
        for dpi in [1.0, 2.0] {
            for size in 8..80 {
                let p = pixel(size as f32, dpi);
                assert_eq!(p, p.floor());
                assert!(p.x >= 1.0 && p.y > p.x && p.y <= p.x * 2.0);
            }
        }
    }
}
