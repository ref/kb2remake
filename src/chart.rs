//! The map of an island in the modern look, small on the side panel and over the
//! whole screen: the land in small pixels and on it the pictures of the game made
//! small. A dwelling the hero has been to shows its creature, a castle its name.

use crate::battle_view::BattleView;
use crate::hud;
use crate::mini::Mini;
use crate::pixels::{crisp, rgb, vec};
use crate::rules::castle::Favour;
use crate::rules::*;
use crate::sprites::Sprites;
use crate::terrain::ground_colors;
use macroquad::prelude::*;
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Hash, Debug)]
enum Land {
    Grass,
    Sand,
    Water,
    Forest,
    Mountain,
    Road,
}

fn land(tile: u8) -> Land {
    match tile {
        SAND..=47 => Land::Sand,
        ROAD => Land::Road,
        WATER..=63 | SHIP | SAILING_HERO => Land::Water,
        FOREST..=79 => Land::Forest,
        MOUNTAIN..=95 => Land::Mountain,
        _ => Land::Grass,
    }
}

/// What the map has a sign for, in the order of the legend.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Sign {
    OwnCastle,
    /// The castle of the ruler of the land, once the hero has been there.
    RulersCastle,
    Castle,
    Town,
    Dwelling,
    /// A dwelling the hero has been to, with the species that lives there.
    Creature(u8),
    Army,
    Ship,
    Treasure,
    Scroll,
    Underground,
    Stone,
    Wizard,
    Mage,
    Guardian,
}

const SIGNS: [Sign; 14] = [
    Sign::OwnCastle, Sign::RulersCastle, Sign::Castle, Sign::Town, Sign::Dwelling, Sign::Army, Sign::Ship, Sign::Treasure,
    Sign::Scroll, Sign::Underground, Sign::Stone, Sign::Wizard, Sign::Mage, Sign::Guardian,
];

fn sign(tile: u8) -> Option<Sign> {
    Some(match tile {
        OWN_CASTLE_GATE => Sign::OwnCastle,
        CASTLE_GATE => Sign::Castle,
        TOWN => Sign::Town,
        DWELLING => Sign::Dwelling,
        ARMY => Sign::Army,
        SHIP => Sign::Ship,
        TREASURE => Sign::Treasure,
        SCROLL => Sign::Scroll,
        UNDERGROUND => Sign::Underground,
        STONE => Sign::Stone,
        WIZARD => Sign::Wizard,
        MAGE => Sign::Mage,
        GUARDIAN => Sign::Guardian,
        _ => return None,
    })
}

/// What the hero knows from having been there.
fn known(game: &Game, sign: Sign, at: Pos) -> Sign {
    match sign {
        Sign::Dwelling => {
            let visited = game.map().dwellings.iter().find(|d| d.at == at && d.visited);
            visited.map_or(sign, |d| Sign::Creature(d.species))
        }
        Sign::Castle if game.map().castles[0].at == at && game.visited_castles.contains(&(game.island, 0)) => {
            Sign::RulersCastle
        }
        _ => sign,
    }
}

/// How much larger than a dwelling its creature is.
const CREATURE: f32 = 1.2;
/// The bright line around the pictures.
const WHITE_LINE: u32 = 0xf4f3e8;
/// The name of a castle whose ruler is at war with the hero.
const HOSTILE: u32 = 0xff6a5a;
/// The medal at the name of the ruler's castle: `r` and `R` the ribbon, `y` and
/// `Y` the metal, `W` its shine, `o` its shadow.
const MEDAL: [&str; 13] = [
    "rrr...rrr",
    "rRr...rRr",
    ".rRr.rRr.",
    "..rRrRr..",
    "...rRr...",
    "..yyyyy..",
    ".yYYYYYo.",
    "yYYyWyYYo",
    "yYyWWWyYo",
    "yYYyWyYYo",
    "yYYyyyYYo",
    ".yYYYYYo.",
    "..ooooo..",
];
/// The tick of a received reward, on the lower right of the medal.
const TICK: [&str; 6] = ["......g", ".....gg", "g...gg.", "gg.gg..", ".ggg...", "..g...."];

/// The colour of a pixel of the medal, grey until the reward is earned.
fn medal_color(pixel: u8, earned: bool) -> Option<Color> {
    let (bright, grey) = match pixel {
        b'r' => (0xb02a2a, 0x3c3c42),
        b'R' => (0xe05048, 0x505058),
        b'y' => (0xf0a818, 0x74747c),
        b'Y' => (0xffd83a, 0x85858e),
        b'W' => (0xfff8c8, 0x9a9aa4),
        b'o' => (0xa86c14, 0x55555c),
        _ => return None,
    };
    Some(Color::from_hex(if earned { bright } else { grey }))
}

/// About `high` high; a war without a reward has no medal.
fn draw_medal(middle: Vec2, high: f32, favour: Favour) {
    if favour == Favour::AtWar {
        return;
    }
    let dpi = screen_dpi_scale();
    let px = (high * dpi / MEDAL.len() as f32).round().max(1.0) / dpi;
    let corner = ((middle - vec2(4.5, 6.5) * px) * dpi).round() / dpi;
    for (y, row) in MEDAL.iter().enumerate() {
        for (x, pixel) in row.bytes().enumerate() {
            if let Some(color) = medal_color(pixel, favour != Favour::NotEarned) {
                draw_rectangle(corner.x + x as f32 * px, corner.y + y as f32 * px, px, px, color);
            }
        }
    }
    if favour != Favour::Rewarded {
        return;
    }
    // Finer than the medal, to hide little of it; the dark line keeps them apart.
    let px = (high * dpi / 19.0).round().max(1.0) / dpi;
    let corner = ((middle + px) * dpi).round() / dpi;
    for dark in [true, false] {
        for (y, row) in TICK.iter().enumerate() {
            for (x, _) in row.bytes().enumerate().filter(|c| c.1 == b'g') {
                let at = corner + vec2(x as f32, y as f32) * px;
                if dark {
                    draw_rectangle(at.x - px, at.y - px, px * 3.0, px * 3.0, Color::from_hex(0x10141c));
                } else {
                    draw_rectangle(at.x, at.y, px, px, Color::from_hex(0x5ee05a));
                }
            }
        }
    }
}

impl Sign {
    /// The tile whose picture it takes.
    fn tile(self) -> u8 {
        match self {
            Sign::OwnCastle | Sign::RulersCastle | Sign::Castle => CASTLE_GATE,
            Sign::Town => TOWN,
            Sign::Dwelling | Sign::Creature(_) => DWELLING,
            Sign::Army => ARMY,
            Sign::Ship => SHIP,
            Sign::Treasure => TREASURE,
            Sign::Scroll => SCROLL,
            Sign::Underground => UNDERGROUND,
            Sign::Stone => STONE,
            Sign::Wizard => WIZARD,
            Sign::Mage => MAGE,
            Sign::Guardian => GUARDIAN,
        }
    }

    fn is_castle(self) -> bool {
        matches!(self, Sign::OwnCastle | Sign::RulersCastle | Sign::Castle)
    }

    /// The colours of the picture and of the line around it.
    fn dressed(self, mini: Mini, thick: usize) -> Mini {
        let walls = |[r, g, b]: [f32; 3], by: [f32; 3]| [r * by[0], g * by[1], b * by[2]];
        match self {
            // The passage has the same pyramid as the dwellings.
            Sign::Underground => mini.recolored(|[r, g, b]| {
                if g > r + 15.0 { [g * 0.75, r + (g - r) * 0.15, b] } else { [r, g, b] }
            }),
            Sign::OwnCastle => mini.recolored(|c| walls(c, [0.45, 0.72, 1.2])),
            Sign::RulersCastle => mini.recolored(|c| walls(c, [1.15, 0.88, 0.35])),
            _ => mini,
        }
        .outlined(WHITE_LINE, thick)
    }

    fn name(self) -> &'static str {
        match self {
            Sign::OwnCastle => t!("chart.own_castle"),
            Sign::RulersCastle => t!("chart.rulers_castle"),
            Sign::Castle => t!("chart.castle"),
            Sign::Town => t!("chart.town"),
            Sign::Dwelling | Sign::Creature(_) => t!("chart.dwelling"),
            Sign::Army => t!("chart.army"),
            Sign::Ship => t!("chart.ship"),
            Sign::Treasure => t!("chart.treasure"),
            Sign::Scroll => t!("chart.scroll"),
            Sign::Underground => t!("chart.underground"),
            Sign::Stone => t!("chart.stone"),
            Sign::Wizard => t!("chart.wizard"),
            Sign::Mage => t!("chart.mage"),
            Sign::Guardian => t!("chart.guardian"),
        }
    }
}

/// Chance that depends only on the place, 0 to 1.
fn grain(x: i32, y: i32, salt: u32) -> f32 {
    let n = (x as u32).wrapping_mul(0x9e37_79b1) ^ (y as u32).wrapping_mul(0x85eb_ca77) ^ salt.wrapping_mul(0xc2b2_ae3d);
    let n = (n ^ n >> 15).wrapping_mul(0x2c1b_3c6d);
    let n = (n ^ n >> 12).wrapping_mul(0x297a_2d39);
    ((n ^ n >> 15) & 0xffff) as f32 / 65535.0
}

/// The same, but soft from place to place.
fn soft(x: f32, y: f32, salt: u32) -> f32 {
    let (left, top) = (x.floor(), y.floor());
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (ease(x - left), ease(y - top));
    let at = |dx: i32, dy: i32| grain(left as i32 + dx, top as i32 + dy, salt);
    let upper = at(0, 0) + (at(1, 0) - at(0, 0)) * u;
    let lower = at(0, 1) + (at(1, 1) - at(0, 1)) * u;
    upper + (lower - upper) * v
}

/// The land with `fine` art pixels to a tile. `lands` goes row by row and has
/// nothing where the hero has not been. `foam` and trees are too much for the small map.
fn paint(lands: &[Option<Land>], fine: usize, island: usize, foam: bool) -> Vec<[u8; 4]> {
    let w = SIZE * fine;
    let at_tile = |x: i32, y: i32| {
        let edge = SIZE as i32 - 1;
        lands[y.clamp(0, edge) as usize * SIZE + x.clamp(0, edge) as usize]
    };
    // The borders between the tiles wind a little.
    let kinds: Vec<Option<Land>> = (0..w * w)
        .map(|i| {
            let x = ((i % w) as f32 + 0.5) / fine as f32;
            let y = ((i / w) as f32 + 0.5) / fine as f32;
            let own = at_tile(x as i32, y as i32);
            let dx = (soft(x * 1.4, y * 1.4, 1) - 0.5) * 1.0;
            let dy = (soft(x * 1.4, y * 1.4, 2) - 0.5) * 1.0;
            let moved = at_tile((x + dx).floor() as i32, (y + dy).floor() as i32);
            if own == Some(Land::Road) || moved == Some(Land::Road) { own } else { moved }
        })
        .collect();
    let kind = |x: i32, y: i32| {
        let edge = w as i32 - 1;
        kinds[y.clamp(0, edge) as usize * w + x.clamp(0, edge) as usize]
    };
    let ground = ground_colors(island);
    let grass = |n: usize| {
        let [r, g, b] = ground[n].map(|v| (v.min(1.0) * 255.0) as u8);
        [r, g, b, 255]
    };
    let unknown = rgb(0x0b0d17);
    (0..w * w)
        .map(|i| {
            let (x, y) = ((i % w) as i32, (i / w) as i32);
            let Some(own) = kinds[i] else { return unknown };
            let around = |far: i32, test: &dyn Fn(Option<Land>) -> bool| {
                [(far, 0), (-far, 0), (0, far), (0, -far)].iter().any(|d| test(kind(x + d.0, y + d.1)))
            };
            // The known land fades into the unknown.
            if (x + y) % 2 == 0 && around(1, &|k| k.is_none()) {
                return unknown;
            }
            let chance = grain(x, y, 3);
            let wide = soft(x as f32 / fine as f32 * 0.4, y as f32 / fine as f32 * 0.4, 4);
            let is_land = |k: Option<Land>| k.is_some_and(|k| k != Land::Water);
            match own {
                Land::Water if foam && around(1, &is_land) => rgb(0xa9d8f8),
                Land::Water if around(1 + foam as i32, &is_land) => rgb(0x68a4ec),
                Land::Water if chance > 0.99 => rgb(0x68a4ec),
                Land::Water => rgb(if wide + chance * 0.15 < 0.5 { 0x3357c0 } else { 0x4577dc }),
                Land::Grass | Land::Sand if around(1, &|k| k == Some(Land::Water)) => rgb(0xecc870),
                Land::Grass => match wide + (chance - 0.5) * 0.45 {
                    n if n < 0.36 => grass(1),
                    n if n < 0.68 => grass(2),
                    _ => grass(3),
                },
                Land::Sand => rgb(match wide + (chance - 0.5) * 0.5 {
                    n if n < 0.35 => 0xd9ac54,
                    n if n < 0.80 => 0xecc870,
                    _ => 0xf8e19c,
                }),
                Land::Road => rgb(if chance < 0.3 { 0x737c88 } else { 0x9da5aa }),
                Land::Forest if kind(x, y + 1) != Some(Land::Forest) => rgb(0x0e2c20),
                // The small map is too coarse for single trees.
                Land::Forest if !foam => rgb(if wide < 0.5 { 0x1c5a29 } else { 0x246b2c }),
                Land::Forest => {
                    // Round tree tops, every second row between those above.
                    let row = y.div_euclid(4);
                    let (u, v) = ((x + row % 2 * 2).rem_euclid(4), y.rem_euclid(4));
                    rgb(match (u, v) {
                        (0, 0) | (3, 0) | (0, 3) | (3, 3) => 0x0e2c20,
                        (1, 0) | (1, 1) | (0, 1) => 0x3f8f35,
                        (_, 3) | (3, _) => 0x174d27,
                        _ => 0x246b2c,
                    })
                }
                Land::Mountain if kind(x, y + 1) != Some(Land::Mountain) => rgb(0x4a281c),
                Land::Mountain if kind(x, y - 1) != Some(Land::Mountain) => rgb(0xc48a4e),
                Land::Mountain => rgb(if wide < 0.45 { 0x8a5029 } else { 0x9a5c30 }),
            }
        })
        .collect()
}

struct Painted {
    /// What was painted: the land, the size and the scale of a tile, the island.
    key: (Vec<Option<Land>>, f32, f32, usize),
    land: Texture2D,
}

/// One of the two maps with the land as painted last.
pub struct Chart {
    painted: Option<Painted>,
    /// Pictures made so far, by what they show and their width.
    minis: HashMap<(Picture, u32), Texture2D>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Picture {
    Hero,
    Sign(Sign),
    Creature((u8, bool)),
}

/// Where the pictures come from.
#[derive(Clone, Copy)]
pub struct Pictures<'a> {
    pub sprites: &'a Sprites,
    pub creatures: &'a BattleView,
}

/// Where the tiles are on the screen.
struct Place {
    /// The painted land.
    area: Rect,
    tile: f32,
}

impl Place {
    fn middle(&self, p: Pos) -> Vec2 {
        self.area.point() + (vec(p) + 0.5) * self.tile
    }
}

/// Art pixels to a tile, about six, and screen pixels to an art pixel, so that
/// the land fits into `room`.
fn grid(room: f32) -> (f32, f32) {
    let tile = (room * screen_dpi_scale() / SIZE as f32).max(2.0);
    let coarse = (tile / 6.5).round().max(1.0);
    ((tile / coarse).floor().max(2.0), coarse)
}

/// How wide the land will be in this room.
pub fn side(room: f32) -> f32 {
    let (fine, coarse) = grid(room);
    fine * coarse * SIZE as f32 / screen_dpi_scale()
}

impl Chart {
    pub fn new() -> Chart {
        Chart { painted: None, minis: HashMap::new() }
    }

    /// Draws the land into the middle of a square.
    fn draw_land(&mut self, game: &Game, square: Rect, everything: bool) -> Place {
        let map = game.map();
        let lands: Vec<Option<Land>> = (0..SIZE * SIZE)
            .map(|i| ((i % SIZE) as i32, (i / SIZE) as i32))
            .map(|p| (everything || map.is_seen(p)).then(|| land(map.tile(p))))
            .collect();
        let dpi = screen_dpi_scale();
        let (fine, coarse) = grid(square.w);
        let key = (lands, fine, coarse, game.island);
        if self.painted.as_ref().is_none_or(|p| p.key != key) {
            let pixels = paint(&key.0, fine as usize, game.island, coarse > 1.0);
            self.painted = Some(Painted { key, land: crisp(&pixels, SIZE * fine as usize) });
        }
        let tile = fine * coarse / dpi;
        let side = tile * SIZE as f32;
        let at = ((square.point() + (square.size() - side) / 2.0) * dpi).round() / dpi;
        let params = DrawTextureParams { dest_size: Some(Vec2::splat(side)), ..Default::default() };
        if let Some(p) = &self.painted {
            draw_texture_ex(&p.land, at.x, at.y, WHITE, params);
        }
        Place { area: Rect::new(at.x, at.y, side, side), tile }
    }

    /// Draws a picture with its middle at a place. A common one is `wide` real pixels.
    fn draw_mini(&mut self, picture: Picture, middle: Vec2, wide: f32, make: impl FnOnce(usize) -> Option<Mini>) {
        let minis = &mut self.minis;
        let key = (picture, wide.to_bits());
        if !minis.contains_key(&key) {
            let Some(mini) = make(if wide > 30.0 { 2 } else { 1 }) else { return };
            // Every size of the window needs other pictures.
            if minis.len() >= 256 {
                minis.clear();
            }
            minis.insert(key, mini.texture());
        }
        let texture = &minis[&key];
        let dpi = screen_dpi_scale();
        let size = texture.size() / dpi;
        let at = ((middle - size / 2.0) * dpi).round() / dpi;
        draw_texture_ex(texture, at.x, at.y, WHITE, DrawTextureParams { dest_size: Some(size), ..Default::default() });
    }

    fn draw_sign(&mut self, game: &Game, art: Pictures, sign: Sign, middle: Vec2, wide: f32) {
        if let Sign::Creature(species) = sign {
            let picture = Picture::Creature(art.creatures.look(game, species));
            let make = |thick| Some(art.creatures.mini(game, species, wide * CREATURE).outlined(WHITE_LINE, thick));
            return self.draw_mini(picture, middle, wide, make);
        }
        // A castle is three tiles wide.
        let tile = if sign.is_castle() { wide * 0.5 } else { wide };
        let make = |thick| Some(sign.dressed(art.sprites.mini(sign.tile(), tile)?, thick));
        self.draw_mini(Picture::Sign(sign), middle, wide, make);
    }

    /// The signs on the known land, the most important ones last.
    fn shown(game: &Game, everything: bool) -> Vec<(Sign, Pos)> {
        let map = game.map();
        let places = (0..SIZE as i32).flat_map(|y| (0..SIZE as i32).map(move |x| (x, y)));
        let mut shown: Vec<_> = places
            .filter(|&p| everything || map.is_seen(p))
            .filter_map(|p| sign(map.tile(p)).map(|s| (known(game, s, p), p)))
            .collect();
        let rank = |s: Sign| match s {
            Sign::Treasure | Sign::Scroll => 0,
            Sign::Army | Sign::Mage | Sign::Guardian => 2,
            _ => 1,
        };
        shown.sort_by_key(|s| rank(s.0));
        shown
    }

    /// The small map of the side panel.
    pub fn draw_small(&mut self, game: &Game, square: Rect, everything: bool, art: Pictures) {
        let place = self.draw_land(game, square, everything);
        let dpi = screen_dpi_scale();
        for (sign, p) in Self::shown(game, everything) {
            let at = place.middle(p);
            if matches!(sign, Sign::Treasure | Sign::Scroll) {
                let dot = (place.tile * dpi / 3.0).round().max(1.0) * 2.0 / dpi;
                draw_rectangle(at.x - dot, at.y - dot, dot * 2.0, dot * 2.0, Color::from_hex(0x1c1620));
                draw_rectangle(at.x - dot / 2.0, at.y - dot / 2.0, dot, dot, Color::from_hex(0xf9cc3e));
            } else {
                self.draw_sign(game, art, sign, at, (place.tile * dpi * 3.2).round());
            }
        }
        // The rider would be lost here among the others.
        let at = place.middle(game.hero);
        for (radius, color) in [(1.5, 0x1c1620), (1.1, 0xffffff), (0.55, 0xe8513f)] {
            draw_circle(at.x, at.y, place.tile * radius, Color::from_hex(color));
        }
    }

    /// The land with everything on it. Gives the signs that can be seen, for the
    /// legend.
    pub fn draw_big(&mut self, game: &Game, square: Rect, everything: bool, art: Pictures) -> Vec<Sign> {
        let place = self.draw_land(game, square, everything);
        let wide = (place.tile * screen_dpi_scale() * 2.8).round();
        let shown = Self::shown(game, everything);
        for &(sign, p) in &shown {
            self.draw_sign(game, art, sign, place.middle(p), wide);
        }
        let hero = |thick| Some(art.sprites.mini(HERO, wide * 1.15)?.outlined(WHITE_LINE, thick));
        self.draw_mini(Picture::Hero, place.middle(game.hero), wide, hero);
        for (slot, castle) in game.map().castles.iter().enumerate() {
            let sign = shown.iter().find(|s| s.1 == castle.at && s.0.is_castle());
            if let Some(&(sign, _)) = sign
                && (sign == Sign::OwnCastle || game.visited_castles.contains(&(game.island, slot)))
            {
                self.draw_name(&place, sign, castle, &shown, game);
            }
        }
        shown.into_iter().map(|s| s.0).collect()
    }

    fn draw_name(&self, place: &Place, sign: Sign, castle: &Castle, shown: &[(Sign, Pos)], game: &Game) {
        let size = 19.0 * hud::scale();
        let name = castle_name(castle.name);
        let favour = Some(game.favour(game.island)).filter(|&f| sign == Sign::RulersCastle && f != Favour::AtWar);
        let words = hud::width(name, size) + size * 0.6;
        let plate = vec2(words + if favour.is_some() { size } else { 0.0 }, size * 1.1);
        // Beside the castle where it hides the least, above it if nothing is there.
        let hidden = |corner: Vec2| {
            let area = Rect::new(corner.x, corner.y, plate.x, plate.y);
            let half = place.tile * 1.4;
            let figures = shown.iter().map(|&(_, p)| place.middle(p) - half);
            figures.filter_map(|p| area.intersect(Rect::new(p.x, p.y, half * 2.0, half * 2.0))).map(|o| o.w * o.h).sum::<f32>()
        };
        let far = plate / 2.0 + place.tile * vec2(2.4, 1.3);
        let at = [(0.0, -1.0), (0.0, 1.0), (1.0, 0.0), (-1.0, 0.0)]
            .map(|(x, y)| self.inside(place, place.middle(castle.at) + vec2(x, y) * far - plate / 2.0, plate))
            .into_iter()
            .min_by(|&a, &b| hidden(a).total_cmp(&hidden(b)))
            .expect("four places");
        draw_rectangle(at.x, at.y, plate.x, plate.y, Color::new(0.04, 0.05, 0.10, 0.80));
        let color = match sign {
            Sign::RulersCastle if game.at_war(game.island) => Color::from_hex(HOSTILE),
            Sign::RulersCastle => hud::GOLD,
            Sign::OwnCastle => Color::from_hex(0x8fc8ff),
            _ => WHITE,
        };
        hud::text(name, at.x + size * 0.3, at.y + size * 0.82, size, color);
        if let Some(favour) = favour {
            draw_medal(vec2(at.x + words + size * 0.3, at.y + plate.y / 2.0), size, favour);
        }
    }

    /// Moves a corner so that the whole thing stays on the map.
    fn inside(&self, place: &Place, corner: Vec2, size: Vec2) -> Vec2 {
        corner.clamp(place.area.point() + 3.0, place.area.point() + place.area.size() - size - 3.0)
    }

    /// The signs with their names, from the top down.
    pub fn legend(&mut self, game: &Game, signs: &[Sign], area: Rect, art: Pictures) {
        let s = hud::scale();
        let (size, line) = (21.0 * s, 36.0 * s);
        let mut y = area.y;
        for sign in SIGNS.into_iter().filter(|s| signs.contains(s)) {
            let wide = (30.0 * s * screen_dpi_scale()).round();
            self.draw_sign(game, art, sign, vec2(area.x + 16.0 * s, y + line / 2.0), wide);
            hud::text(sign.name(), area.x + 42.0 * s, y + line / 2.0 + size * 0.3, size, WHITE);
            y += line;
            if sign == Sign::RulersCastle {
                let favour = game.favour(game.island);
                draw_medal(vec2(area.x + 16.0 * s, y + line / 2.0), 26.0 * s, favour);
                let (text, color) = match favour {
                    Favour::NotEarned => (t!("chart.not_earned"), WHITE),
                    Favour::Waiting => (t!("chart.waiting"), WHITE),
                    Favour::Rewarded => (t!("chart.rewarded"), WHITE),
                    Favour::AtWar => (t!("chart.at_war"), Color::from_hex(HOSTILE)),
                };
                hud::text(text, area.x + 42.0 * s, y + line / 2.0 + size * 0.3, size, color);
                y += line;
            }
        }
        if signs.iter().any(|s| matches!(s, Sign::Creature(_))) {
            y += 10.0 * s;
            for part in hud::wrap(t!("chart.hired"), size, area.w) {
                y += size * 1.15;
                hud::text(&part, area.x, y, size, Color::from_hex(0xf9cc3e));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sign_is_found_by_its_tile() {
        for s in SIGNS.into_iter().filter(|s| !s.is_castle()) {
            assert_eq!(sign(s.tile()), Some(s));
        }
        assert!(MEDAL.iter().all(|row| row.len() == MEDAL[0].len()));
        assert!(TICK.iter().all(|row| row.len() == TICK[0].len()));
    }

    #[test]
    fn only_what_was_visited_is_known() {
        let mut game = Game::new(Default::default(), 1);
        let (castle, dwelling) = (game.map().castles[0].at, game.map().dwellings[0].at);
        assert_eq!(known(&game, Sign::Castle, castle), Sign::Castle);
        assert_eq!(known(&game, Sign::Dwelling, dwelling), Sign::Dwelling);
        game.visited_castles.push((game.island, 0));
        game.map_mut().dwellings[0].visited = true;
        assert_eq!(known(&game, Sign::Castle, castle), Sign::RulersCastle);
        assert_eq!(known(&game, Sign::Castle, game.map().castles[1].at), Sign::Castle);
        assert!(matches!(known(&game, Sign::Dwelling, dwelling), Sign::Creature(_)));
    }

    #[test]
    fn the_unknown_gives_nothing_away() {
        let mut lands = vec![None; SIZE * SIZE];
        lands[30 * SIZE + 30] = Some(Land::Water);
        let pixels = paint(&lands, 6, 0, true);
        let known = pixels.iter().filter(|&&p| p != rgb(0x0b0d17)).count();
        assert!((1..200).contains(&known), "{known}");
        assert!(paint(&vec![None; SIZE * SIZE], 6, 0, true).iter().all(|&p| p == rgb(0x0b0d17)));
    }

    #[test]
    #[ignore = "a measurement"]
    fn how_long_painting_takes() {
        let lands: Vec<_> = (0..SIZE * SIZE).map(|i| Some(land(if i / 7 % 3 == 0 { WATER } else { GRASS }))).collect();
        let start = std::time::Instant::now();
        (0..20).for_each(|_| assert!(!paint(&lands, 6, 0, false).is_empty()));
        println!("{:?} each", start.elapsed() / 20);
    }
}
