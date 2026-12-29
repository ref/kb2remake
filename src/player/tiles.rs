//! The start menu: tiles over the title picture.

use super::*;
use crate::hud::{DIM, TEXT};

/// What a new game is made of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Version {
    Modern,
    Original,
    Own,
}

/// What the start menu offers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Offer {
    Continue,
    New(Version),
    Load,
    Settings,
    Quit,
}

/// How a tile looks.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// The large one at the left, with the picture of the game.
    Game,
    /// The new title picture or that of 1993 above the name.
    Title(Art),
    /// A low line.
    Line,
}

pub(super) struct Tile {
    key: char,
    offer: Offer,
    label: &'static str,
}

/// The tiles from the left to the right and down. Without a game to go on with the
/// large one is missing and nothing stands in its place.
pub(super) fn tiles(started: bool, saved: bool) -> Vec<Tile> {
    let offers = [
        (started, None, Offer::Continue, t!("menu.continue")),
        (true, None, Offer::New(Version::Modern), t!("menu.new_modern")),
        (true, None, Offer::New(Version::Original), t!("menu.new_original")),
        (true, None, Offer::New(Version::Own), t!("menu.new_own")),
        (saved, Some('l'), Offer::Load, t!("menu.load")),
        (true, Some('p'), Offer::Settings, t!("menu.settings")),
        (cfg!(not(target_arch = "wasm32")), Some('q'), Offer::Quit, t!("menu.quit")),
    ];
    let shown = offers.into_iter().filter(|o| o.0).zip('1'..);
    shown.map(|((_, key, offer, label), n)| Tile { key: key.unwrap_or(n), offer, label }).collect()
}

impl Tile {
    fn kind(&self) -> Kind {
        match self.offer {
            Offer::Continue => Kind::Game,
            Offer::New(Version::Modern) => Kind::Title(Art::New),
            Offer::New(Version::Original) => Kind::Title(Art::Original),
            _ => Kind::Line,
        }
    }
}

/// The game behind "Continue" as the menu shows it.
#[derive(Default)]
pub(super) struct Shown {
    pub picture: Option<Texture2D>,
    pub caption: String,
}

/// The size of its picture without the scale.
const PICTURE: Vec2 = Vec2::new(628.0, 420.0);

/// A part of a picture fills a place. Its middle and its height are given in shares
/// of the picture.
fn part(texture: &Texture2D, place: Rect, middle: Vec2, high: f32) {
    let h = texture.height() * high;
    let w = h * place.w / place.h;
    let x = (texture.width() * middle.x - w / 2.0).clamp(0.0, (texture.width() - w).max(0.0));
    let y = (texture.height() * middle.y - h / 2.0).clamp(0.0, texture.height() - h);
    let params = DrawTextureParams {
        dest_size: Some(place.size()),
        source: Some(Rect::new(x, y, w, h)),
        ..Default::default()
    };
    draw_texture_ex(texture, place.x, place.y, WHITE, params);
}

/// Where an arrow leads: the large tile is alone at the left.
fn moved(at: usize, (dx, dy): (i32, i32), count: usize, large: bool) -> usize {
    match (dx, dy) {
        (-1, _) if large => 0,
        (1, _) if large && at == 0 => 1,
        _ => (at as i32 + dy).rem_euclid(count as i32) as usize,
    }
}

impl Player {
    /// The picture and the words for the large tile.
    pub(super) fn show_game(&mut self, game: &Game, look: Look) -> Shown {
        let before = classic();
        set_classic(look.art == Art::Original);
        let picture = self.view.portrait(game, PICTURE * hud::scale());
        set_classic(before);
        let version = if game.setup == Setup::CLASSIC {
            t!("menu.is_original")
        } else if game.setup == Setup::MODERN || game.offered == Some(game.setup.rules) {
            t!("menu.is_modern")
        } else {
            t!("menu.is_own")
        };
        let caption = t!("menu.game", island = island_name(game.island), n = game.week(), version = version);
        Shown { picture: Some(picture), caption }
    }

    fn draw_tiles(&self, tiles: &[Tile], selected: usize, shown: &Shown) -> Vec<Rect> {
        self.draw_title();
        let s = hud::scale();
        let middle = screen_width() / 2.0;
        let large = tiles[0].kind() == Kind::Game;
        if large {
            hud::shade();
            let title = t!("menu.title");
            text_in_the_middle(title, middle, 76.0 * s, 52.0 * s);
        }
        hud::help_bar(t!("about.credits"));
        let mut top = 110.0 * s;
        let mut places = vec![];
        for (n, tile) in tiles.iter().enumerate() {
            let marked = n == selected;
            let kind = tile.kind();
            let place = match kind {
                Kind::Game => Rect::new(middle - 540.0 * s, 110.0 * s, 660.0 * s, 560.0 * s),
                Kind::Title(_) => Rect::new(middle + 150.0 * s, top, 390.0 * s, 176.0 * s),
                Kind::Line => Rect::new(middle + 150.0 * s, top, 390.0 * s, 42.0 * s),
            };
            match kind {
                Kind::Game => {}
                Kind::Title(_) => top += 190.0 * s,
                Kind::Line => top += 46.0 * s,
            }
            let (size, base) = match kind {
                Kind::Game => (36.0 * s, place.y + 482.0 * s),
                Kind::Title(_) => (26.0 * s, place.y + 152.0 * s),
                Kind::Line => (25.0 * s, place.y + 28.0 * s),
            };
            if kind == Kind::Line {
                hud::plate(place);
            } else {
                hud::frame(place);
            }
            if marked {
                hud::mark(place);
                let bar = match kind {
                    Kind::Line => place,
                    Kind::Title(_) => Rect::new(place.x + 12.0 * s, base - 25.0 * s, place.w - 24.0 * s, 36.0 * s),
                    Kind::Game => Rect::new(place.x + 16.0 * s, base - 32.0 * s, place.w - 32.0 * s, 46.0 * s),
                };
                draw_rectangle(bar.x, bar.y, bar.w, bar.h, hud::marked_line());
            }
            match kind {
                Kind::Game => {
                    let at = Rect::new(place.x + 16.0 * s, place.y + 16.0 * s, PICTURE.x * s, PICTURE.y * s);
                    draw_rectangle(at.x, at.y, at.w, at.h, hud::hollow());
                    if let Some(picture) = &shown.picture {
                        part(picture, at, vec2(0.5, 0.5), 1.0);
                    }
                    let room = place.w - 76.0 * s;
                    let size = hud::fitted(&shown.caption, 23.0 * s, room);
                    hud::text(&shown.caption, place.x + 60.0 * s, place.y + 526.0 * s, size, DIM);
                }
                Kind::Title(art) => {
                    let at = Rect::new(place.x + 12.0 * s, place.y + 12.0 * s, place.w - 24.0 * s, 108.0 * s);
                    let (from, high) = match art {
                        Art::New => (vec2(0.30, 0.27), 0.36),
                        Art::Original => (vec2(0.24, 0.30), 0.27),
                    };
                    part(self.status.title_picture(art), at, from, high);
                }
                Kind::Line => {}
            }
            let left = if kind == Kind::Game { 24.0 } else { 20.0 } * s;
            let after = if kind == Kind::Game { 60.0 } else { 50.0 } * s;
            hud::text(&tile.key.to_ascii_uppercase().to_string(), place.x + left, base, size, hud::GOLD);
            let size = hud::fitted(tile.label, size, place.w - after - 14.0 * s);
            hud::text(tile.label, place.x + after, base, size, if marked { WHITE } else { TEXT });
            places.push(place);
        }
        places
    }

    /// Shows the tiles until one is chosen .
    pub(super) async fn pick_tile(&mut self, tiles: &[Tile], shown: &Shown) -> Offer {
        let mut selected = 0;
        let large = tiles[0].kind() == Kind::Game;
        loop {
            let places = self.draw_tiles(tiles, selected, shown);
            self.next_frame().await;
            let under = places.iter().position(|p| p.contains(self.input.mouse));
            if let (Some(n), true) = (under, self.input.mouse_moved || self.input.click) {
                selected = n;
                if self.input.click {
                    return tiles[n].offer;
                }
            }
            match self.input.key {
                Some(KeyCode::Enter | KeyCode::KpEnter) => return tiles[selected].offer,
                Some(key @ (KeyCode::Up | KeyCode::Down | KeyCode::Left | KeyCode::Right)) => {
                    selected = moved(selected, direction(key), tiles.len(), large);
                }
                Some(key) => {
                    if let Some(tile) = tiles.iter().find(|t| Some(t.key) == letter(key)) {
                        return tile.offer;
                    }
                }
                None => {}
            }
        }
    }
}

fn text_in_the_middle(line: &str, x: f32, y: f32, size: f32) {
    hud::text(line, x - hud::width(line, size) / 2.0, y, size, hud::GOLD);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_start_offers_no_game_to_go_on_with() {
        let keys = |started, saved| tiles(started, saved).iter().map(|t| t.key).collect::<String>();
        assert_eq!(keys(true, true), "1234lpq");
        assert_eq!(keys(false, false), "123pq");
        assert_eq!(tiles(true, false)[0].offer, Offer::Continue);
        assert_eq!(tiles(false, false)[0].offer, Offer::New(Version::Modern));
    }

    #[test]
    fn the_arrows_go_around_and_to_the_large_tile() {
        assert_eq!(moved(0, (0, 1), 8, true), 1);
        assert_eq!(moved(0, (0, -1), 8, true), 7);
        assert_eq!(moved(7, (0, 1), 8, true), 0);
        assert_eq!(moved(5, (-1, 0), 8, true), 0);
        assert_eq!(moved(0, (1, 0), 8, true), 1);
        assert_eq!(moved(4, (1, 0), 8, true), 4);
        // Without a game there is one column.
        assert_eq!(moved(3, (-1, 0), 5, false), 3);
        assert_eq!(moved(0, (1, 0), 5, false), 0);
    }
}
