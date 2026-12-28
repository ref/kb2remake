//! The battle screen of 1993, pixel by pixel. The places are those of the original
//! 640x350 screen, measured on a picture of the running game.

use super::*;

/// The part of the screen that the game used; the rest was black.
const USED: Rect = Rect::new(4.0, 3.0, 593.0, 323.0);
/// The upper left corner of the cells.
const FIELD: Vec2 = Vec2::new(8.0, 22.0);

/// Where that screen lies in a window: every old pixel is a whole number of ours.
pub(super) struct Place {
    corner: Vec2,
    pixel: Vec2,
    dpi: f32,
}

impl Place {
    pub(super) fn new(screen: Vec2, dpi: f32) -> Place {
        let room = screen * dpi / USED.size();
        let high = room.y.floor().max(1.0);
        // The pixels of the old screen were taller than wide.
        let wide = (high * 0.75).round().min(room.x.floor()).max(1.0);
        let pixel = vec2(wide, high.min((wide * 1.5).round()));
        let corner = ((screen * dpi - USED.size() * pixel) / 2.0).max(Vec2::ZERO).floor();
        Place { corner: corner - USED.point() * pixel, pixel, dpi }
    }

    fn at(&self, x: f32, y: f32) -> Vec2 {
        (self.corner + vec2(x, y) * self.pixel) / self.dpi
    }

    pub(super) fn field(&self) -> Rect {
        let corner = self.at(FIELD.x, FIELD.y);
        let size = FRAME * vec2(COLUMNS as f32, ROWS as f32) * self.pixel / self.dpi;
        Rect::new(corner.x, corner.y, size.x, size.y)
    }

    /// A rectangle from one pixel to another, both included.
    fn fill(&self, from: (f32, f32), to: (f32, f32), color: Color) {
        let (a, b) = (self.at(from.0, from.1), self.at(to.0 + 1.0, to.1 + 1.0));
        draw_rectangle(a.x, a.y, b.x - a.x, b.y - a.y, color);
    }

    pub(super) fn frame(&self) {
        self.fill((4.0, 3.0), (596.0, 325.0), WHITE);
        self.fill((6.0, 5.0), (594.0, 17.0), look::GREY);
        self.fill((8.0, 7.0), (591.0, 15.0), BLACK);
        self.fill((6.0, 20.0), (594.0, 323.0), look::GREY);
        // What was left of the border between the map and the five pictures.
        self.fill((491.0, 20.0), (492.0, 21.0), WHITE);
        self.fill((491.0, 322.0), (492.0, 323.0), WHITE);
        // The cells end before the border does.
        self.fill((584.0, 22.0), (591.0, 321.0), look::LIGHT_GREEN);
    }

    pub(super) fn header(&self, line: &str) {
        look::exact(line, self.at(16.0, 8.0), self.pixel);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_whole_screen_fits_and_has_whole_pixels() {
        for dpi in [1.0, 2.0] {
            for screen in [vec2(1512.0, 945.0), vec2(1920.0, 1080.0), vec2(1280.0, 800.0), vec2(700.0, 900.0)] {
                let place = Place::new(screen, dpi);
                let (from, to) = (place.at(4.0, 3.0), place.at(597.0, 326.0));
                assert!(from.min_element() >= 0.0 && to.x <= screen.x && to.y <= screen.y, "{screen}");
                assert_eq!(place.pixel, place.pixel.floor());
                assert_eq!(place.corner, place.corner.floor());
                let cell = place.field().size() * dpi / vec2(6.0, 5.0) / FRAME;
                assert!((cell - place.pixel).abs().max_element() < 0.001, "{screen} {cell}");
            }
        }
    }
}
