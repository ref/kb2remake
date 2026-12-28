//! The five pictures of the original side panel and the title picture. In 1993
//! the panel pictures were drawn through some of the four colour planes of the
//! screen, so they start dark and get their colours as the hero grows.

use crate::hud;
use crate::look::classic;
use crate::palette;
use crate::pixels::{TILE_W, crisp, cut, cut_tile, decode, enlarge, smooth};
use crate::ready;
use crate::rules::Game;
use crate::rules::setup::Art;
use crate::sprites;
use crate::terrain::GRID;
use macroquad::prelude::*;

const ALL_PLANES: u8 = 15;

/// Top to bottom, as in the original.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Icon {
    Contract,
    SiegeEngine,
    Magic,
    Gold,
    Map,
}

pub const ICONS: [Icon; 5] =
    [Icon::Contract, Icon::SiegeEngine, Icon::Magic, Icon::Gold, Icon::Map];
/// Places in the second sheet of objects.
const PLACES: [usize; 5] = [1, 0, 3, 5, 4];
/// Their redrawn pictures.
pub const FILES: [&str; 5] = ["panel_contract", "panel_siege", "panel_magic", "panel_gold", "panel_map"];
/// The redrawn big pictures.
#[cfg(test)]
pub const BIG: [&str; 3] = ["title", "courtyard", "tower"];
/// Their height in art pixels.
#[cfg(test)]
pub const BIG_H: usize = 400;

const MAGIC_PLANES: [u8; 11] = [8, 2, 12, 3, 6, 7, 9, 13, 10, 14, 11];
const MAP_PLANES: [u8; 5] = [8, 12, 13, 14, 11];
const GOLD_PLANES: [(i32, u8); 11] = [
    (2_000, 8),
    (5_000, 1),
    (10_000, 9),
    (20_000, 2),
    (50_000, 3),
    (75_000, 10),
    (100_000, 11),
    (150_000, 7),
    (200_000, 12),
    (500_000, 13),
    (800_000, 14),
];

fn magic_planes(magic: i32) -> u8 {
    MAGIC_PLANES.get((magic.max(0) as usize).div_ceil(2)).copied().unwrap_or(ALL_PLANES)
}

fn gold_planes(gold: i32) -> u8 {
    GOLD_PLANES.iter().find(|(limit, _)| gold < *limit).map_or(ALL_PLANES, |p| p.1)
}

/// The colour planes through which a picture is seen now.
fn planes(icon: Icon, game: &Game) -> u8 {
    match icon {
        Icon::Contract => if game.contract.is_some() { ALL_PLANES } else { 9 },
        Icon::SiegeEngine => if game.siege_engine { ALL_PLANES } else { 8 },
        // The ball never rests: it shows any power up to that of the hero.
        Icon::Magic => {
            let shown = noise((get_time() / 0.8) as u32) % (game.magic as u32 * 2 + 1) / 2;
            magic_planes(shown as i32)
        }
        Icon::Gold => gold_planes(game.gold),
        Icon::Map => MAP_PLANES.get(game.map_parts as usize).copied().unwrap_or(ALL_PLANES),
    }
}

/// How much of its colour a redrawn picture shows where the one of 1993 is seen
/// through these planes: 0 is dark and grey, 1 all of it.
fn growth(icon: Icon, planes: u8) -> f32 {
    let steps: Vec<u8> = match icon {
        Icon::Contract => vec![9],
        Icon::SiegeEngine => vec![8],
        Icon::Magic => MAGIC_PLANES.to_vec(),
        Icon::Gold => GOLD_PLANES.iter().map(|p| p.1).collect(),
        Icon::Map => MAP_PLANES.to_vec(),
    };
    let step = steps.iter().position(|&p| p == planes).unwrap_or(steps.len());
    step as f32 / steps.len() as f32
}

/// A redrawn picture of the panel with a part of its colour.
fn coloured(pixels: &[[u8; 4]], amount: f32) -> Texture2D {
    // The shared colours come first: they have no pure dark greys, only greenish ones.
    let out: Vec<_> = palette::shared(pixels)
        .iter()
        .map(|p| {
            let grey = (p[0] as f32 * 0.3 + p[1] as f32 * 0.59 + p[2] as f32 * 0.11) * 0.45;
            let [r, g, b] = [p[0], p[1], p[2]].map(|c| (grey + (c as f32 - grey) * amount) as u8);
            [r, g, b, p[3]]
        })
        .collect();
    crisp(&out, GRID.x as usize)
}

/// A redrawn big picture in its own shape.
fn big(name: &str) -> Texture2D {
    let image = ready::picture(name);
    smooth(image.get_image_data(), image.width(), (3, 3))
}

/// Chance for the screen only: the rules keep their own.
fn noise(n: u32) -> u32 {
    let n = (n ^ 0x9e37_79b9).wrapping_mul(0x85eb_ca6b);
    (n ^ n >> 13).wrapping_mul(0xc2b2_ae35) >> 16
}

/// Leaves only some colour planes of an EGA colour.
fn through(p: [u8; 4], planes: u8) -> [u8; 4] {
    // A colour has planes 1 blue, 2 green, 4 red and 8 bright. Brown is the
    // exception: the screen shows dark yellow with less green.
    let bright = p[..3].iter().all(|&c| c == 0x55 || c == 0xff);
    let on = |c: u8| if bright { c == 0xff } else { c > 0 };
    let index =
        (on(p[2]) as u8 | (on(p[1]) as u8) << 1 | (on(p[0]) as u8) << 2 | (bright as u8) << 3) & planes;
    if index == 6 {
        return [0xaa, 0x55, 0, 255];
    }
    let low = if index & 8 > 0 { 0x55 } else { 0 };
    let part = |plane: u8| low + if index & plane > 0 { 0xaa } else { 0 };
    [part(4), part(2), part(1), 255]
}

pub struct Status {
    new: Pictures,
    /// In the colours of 1993.
    old: Pictures,
}

struct Pictures {
    /// Every icon through every set of planes.
    icons: Vec<Vec<Texture2D>>,
    /// The man with the money moves when there is more than a million.
    rich: Vec<Texture2D>,
    title: Texture2D,
    redrawn_title: Option<Texture2D>,
    /// The courtyard of a town.
    town: Texture2D,
    /// The struck tower.
    defeat: Texture2D,
    /// The cross of the ritual stone without the captions in its corners.
    cross: Texture2D,
}

fn icon(sheet: &Image, place: usize, planes: u8, old: bool) -> Texture2D {
    let pixels: Vec<_> = cut_tile(sheet, place).into_iter().map(|p| through(p, planes)).collect();
    if old {
        return smooth(&pixels, TILE_W, (3, 4));
    }
    let (w, h) = (GRID.x as usize, GRID.y as usize);
    let out = sprites::shrink_whole(&enlarge(&pixels, TILE_W, (3, 4)), (w, h));
    crisp(&palette::shared(&out), w)
}

/// A part of a screen of the original, in the shared colours or the `old` ones. `keep` may change a
/// pixel at a place of the part.
fn screen(
    image: &Image,
    part: (usize, usize, usize, usize),
    old: bool,
    keep: impl Fn(usize, usize, [u8; 4]) -> [u8; 4],
) -> Texture2D {
    let w = part.2;
    let pixels = cut(image, part).into_iter().enumerate();
    let pixels: Vec<_> = pixels.map(|(i, p)| keep(i % w, i / w, p)).collect();
    let pixels = if old { pixels } else { palette::shared(&pixels) };
    smooth(&pixels, w, (3, 4))
}

/// Draws a picture as large as fits and gives its place.
fn fit(texture: &Texture2D, area: Rect) -> Rect {
    let size = texture.size() * (area.size() / texture.size()).min_element();
    let at = (area.point() + (area.size() - size) / 2.0).round();
    let params = DrawTextureParams { dest_size: Some(size), ..Default::default() };
    draw_texture_ex(texture, at.x, at.y, WHITE, params);
    Rect::new(at.x, at.y, size.x, size.y)
}

impl Pictures {
    fn load(old: bool) -> Self {
        let objects = decode(include_bytes!("../assets/original/subject2.png"));
        let money = decode(include_bytes!("../assets/original/money.png"));
        let title = decode(include_bytes!("../assets/original/titl.png"));
        let town = decode(include_bytes!("../assets/original/town.png"));
        let defeat = decode(include_bytes!("../assets/original/youlose.png"));
        let cross = decode(include_bytes!("../assets/original/charm.png"));
        let mut pictures = Pictures {
            icons: PLACES
                .iter()
                .map(|&place| (0..=ALL_PLANES).map(|p| icon(&objects, place, p, old)).collect())
                .collect(),
            rich: (0..4).map(|n| icon(&money, n, ALL_PLANES, old)).collect(),
            redrawn_title: None,
            title: screen(&title, (0, 0, title.width(), title.height()), old, |_, _, p| p),
            town: screen(&town, (8, 22, 480, 208), old, |_, _, p| p),
            defeat: screen(&defeat, (8, 22, 584, 299), old, |_, _, p| p),
            cross: screen(&cross, (8, 22, 480, 300), old, |x, y, p| {
                let arm = (178..=302).contains(&x) || (108..=192).contains(&y);
                if arm && p[..3] != [0; 3] { p } else { [0; 4] }
            }),
        };
        if !old {
            pictures.take_redrawn();
        }
        pictures
    }

    /// Replaces the pictures of 1993; the cross has no redrawn one.
    fn take_redrawn(&mut self) {
        self.redrawn_title = Some(big("title"));
        self.town = big("courtyard");
        self.defeat = big("tower");
        for (n, icon) in ICONS.into_iter().enumerate() {
            let image = ready::picture(FILES[n]);
            let pixels = image.get_image_data();
            self.icons[n] = (0..=ALL_PLANES).map(|p| coloured(pixels, growth(icon, p))).collect();
            if icon == Icon::Gold {
                // There is only one pose.
                self.rich = vec![self.icons[n][ALL_PLANES as usize].clone(); 4];
            }
        }
    }
}

impl Status {
    pub fn load() -> Self {
        Status { new: Pictures::load(false), old: Pictures::load(true) }
    }
    fn now(&self) -> &Pictures {
        if classic() { &self.old } else { &self.new }
    }

    pub fn draw(&self, icon: Icon, game: &Game, area: Rect) {
        let texture = if icon == Icon::Gold && game.gold > 999_999 {
            &self.now().rich[noise((get_time() / 0.4) as u32) as usize % 39 / 10]
        } else {
            &self.now().icons[icon as usize][planes(icon, game) as usize]
        };
        let params = DrawTextureParams { dest_size: Some(area.size()), ..Default::default() };
        draw_texture_ex(texture, area.x, area.y, WHITE, params);
    }

    /// The title picture as large as fits the window, the one of 1993 on a 4:3 screen.
    fn title_area(&self) -> Rect {
        let (sw, sh) = (screen_width(), screen_height());
        let shape = self.now().redrawn_title.as_ref().map_or(4.0 / 3.0, |t| t.width() / t.height());
        let h = sh.min(sw / shape);
        let size = vec2(h * shape, h);
        let at = ((vec2(sw, sh) - size) / 2.0).round();
        Rect::new(at.x, at.y, size.x, size.y)
    }

    /// Where a window on the title picture begins and where it ends at the latest.
    /// In 1993 it covers the plate with the authors; the redrawn picture has none,
    /// so the window keeps to its right edge.
    pub fn title_place(&self) -> (f32, f32) {
        let area = self.title_area();
        let margin = 24.0 * hud::scale();
        if self.now().redrawn_title.is_some() {
            (f32::INFINITY, area.right() - margin)
        } else {
            (area.x + area.w * 0.715, screen_width() - margin / 3.0)
        }
    }

    pub fn draw_town(&self, area: Rect) {
        fit(&self.now().town, area);
    }
    pub fn draw_cross(&self, area: Rect) -> Rect {
        fit(&self.now().cross, area)
    }
    pub fn draw_defeat(&self, area: Rect) -> Rect {
        clear_background(if classic() { BLACK } else { Color::new(0.02, 0.025, 0.05, 1.0) });
        fit(&self.now().defeat, area)
    }

    /// The title picture of one look, whatever look is on.
    pub fn title_picture(&self, art: Art) -> &Texture2D {
        let pictures = if art == Art::Original { &self.old } else { &self.new };
        pictures.redrawn_title.as_ref().unwrap_or(&pictures.title)
    }

    pub fn draw_title(&self) {
        clear_background(if classic() { BLACK } else { Color::new(0.02, 0.025, 0.05, 1.0) });
        let area = self.title_area();
        let params = DrawTextureParams { dest_size: Some(area.size()), ..Default::default() };
        let title = self.now().redrawn_title.as_ref().unwrap_or(&self.now().title);
        draw_texture_ex(title, area.x, area.y, WHITE, params);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn planes_follow_the_original_thresholds() {
        let magic = [(0, 8), (1, 2), (2, 2), (3, 12), (10, 7), (19, 11), (20, 11), (21, 15)];
        for (power, planes) in magic {
            assert_eq!(magic_planes(power), planes, "magic {power}");
        }
        for (gold, planes) in [(0, 8), (1_999, 8), (2_000, 1), (799_999, 14), (800_000, 15)] {
            assert_eq!(gold_planes(gold), planes, "gold {gold}");
        }
    }

    #[test]
    fn redrawn_pictures_grow_from_grey_to_all_colours() {
        for (icon, first) in ICONS.into_iter().zip([9, 8, 8, 8, 8]) {
            assert_eq!(growth(icon, first), 0.0, "{icon:?}");
            assert_eq!(growth(icon, ALL_PLANES), 1.0, "{icon:?}");
        }
        assert!(GOLD_PLANES.windows(2).all(|p| growth(Icon::Gold, p[0].1) < growth(Icon::Gold, p[1].1)));
    }

    #[test]
    fn colours_split_into_planes() {
        for colour in [[0, 0, 0], [0xaa, 0x55, 0], [0x55; 3], [0xaa; 3], [255; 3], [0xff, 0x55, 0x55]] {
            let p = [colour[0], colour[1], colour[2], 255];
            assert_eq!(through(p, ALL_PLANES), p);
        }
        assert_eq!(through([255; 4], 8), [0x55, 0x55, 0x55, 255]);
        assert_eq!(through([255; 4], 1), [0, 0, 0xaa, 255]);
        assert_eq!(through([0xaa, 0x55, 0, 255], 8), [0, 0, 0, 255]);
    }
}
