//! The creatures of the battle: the sheets of 1993, the redrawn pictures, their
//! colours for mutants and flashes.

use super::*;
use crate::pixels::crisp;

pub(super) const FRAME: Vec2 = Vec2::new(96.0, 60.0);
/// Each creature has three frames in its row of the atlas, and they are equal.
const FRAMES: u8 = 3;
/// EGA colour numbers: the art sheets use this one for the see-through parts.
const CLEAR: u8 = 10;
/// The ground under the feet is painted dark green on the lowest rows of a
/// frame. It is drawn as a real shadow, which suits any ground.
const SHADOW: u8 = 2;
const SHADOW_TOP: usize = 52;
/// Bits ORed into the colours of a troop: the four steps of the hit flash of
/// `AnimateImpact` and, last, the brightening of `MarkPlayerUnits`.
const LIGHTS: [u8; 5] = [1, 3, 7, 15, 8];
/// Names of the redrawn pictures, by species.
pub const REDRAWN: [&str; 25] = [
    "peasant",
    "leshy",
    "native",
    "skeleton",
    "boar",
    "elf",
    "warrior",
    "zombie",
    "gorilla",
    "dwarf",
    "druid",
    "lion",
    "ghost",
    "cannibal",
    "troll",
    "serpent",
    "elephant",
    "vampire",
    "giant",
    "knight_foot",
    "centaur",
    "dinosaur",
    "demon",
    "dragon",
    "cyclops",
];
/// A redrawn frame: the same place as an original one, but its pixels are square.
pub const NEW_FRAME: Vec2 = Vec2::new(96.0, 80.0);
pub(super) const WHITENED: usize = 3;
pub(super) const MARKED: usize = 4;

const EGA: [[u8; 3]; 16] = [
    [0, 0, 0],
    [0, 0, 170],
    [0, 170, 0],
    [0, 170, 170],
    [170, 0, 0],
    [170, 0, 170],
    [170, 85, 0],
    [170, 170, 170],
    [85, 85, 85],
    [85, 85, 255],
    [85, 255, 85],
    [85, 255, 255],
    [255, 85, 85],
    [255, 85, 255],
    [255, 255, 85],
    [255, 255, 255],
];

pub(super) const SHEETS: [&[u8]; 5] = [
    include_bytes!("../../assets/original/army0.png"),
    include_bytes!("../../assets/original/army1.png"),
    include_bytes!("../../assets/original/army2.png"),
    include_bytes!("../../assets/original/army3.png"),
    include_bytes!("../../assets/original/army4.png"),
];

/// Whole screen pixels per art pixel, across and down. The pixels of the EGA
/// screen were taller than wide.
pub(super) fn creature_scale(room: Vec2) -> Vec2 {
    let most = (room / FRAME).floor().max(Vec2::ONE);
    let x = most.x.min((most.y * 0.75).round().max(1.0));
    let y = most.y.min((x * 1.5).round());
    vec2(x, y)
}

/// The same for a table, where a creature must not stand on the one above it.
/// Half steps keep it large.
fn table_scale(room: Vec2) -> Vec2 {
    let high = ((room.y / FRAME.y * 2.0).floor() / 2.0).max(1.0);
    if high.fract() == 0.0 {
        return creature_scale(room);
    }
    let wide = (high * 1.5).ceil() / 2.0;
    vec2(wide.min((room.x / FRAME.x * 2.0).floor() / 2.0).max(1.0), high)
}

fn color_number(pixel: &[u8]) -> u8 {
    EGA.iter().position(|c| c[..] == pixel[..3]).unwrap_or(0) as u8
}

/// A creature sheet as a texture. `removed` bits are taken from the first frame
/// of every creature, `light` bits are added to the whole figure. `shadows` turn
/// the painted ground under the feet into a shadow.
fn recolored(sheet: &Image, removed: u8, light: u8, shadows: bool) -> Texture2D {
    let width = sheet.width as usize;
    let mut pixels = Vec::with_capacity(sheet.bytes.len() / 4);
    for (i, pixel) in sheet.get_image_data().iter().enumerate() {
        let (x, y) = (i % width, i / width);
        let frame = y / FRAME.y as usize * 4 + x / FRAME.x as usize;
        let mut color = color_number(pixel);
        if frame.is_multiple_of(FRAMES as usize) {
            color &= !removed;
        }
        // The empty sixteenth place of the atlas is black, not a figure.
        if color == CLEAR || frame >= 15 {
            pixels.push([0; 4]);
        } else if shadows && color == SHADOW && y % FRAME.y as usize >= SHADOW_TOP {
            pixels.push([8, 30, 24, 105]);
        } else {
            let [r, g, b] = EGA[(color | light) as usize];
            pixels.push([r, g, b, 255]);
        }
    }
    crisp(&pixels, width)
}

pub(super) struct Sheet {
    plain: Texture2D,
    /// With the ground under the feet as it was painted.
    old: Texture2D,
    lit: [Texture2D; 5],
}

impl Sheet {
    pub(super) fn new(image: &Image, removed: u8) -> Sheet {
        Sheet {
            plain: recolored(image, removed, 0, true),
            old: recolored(image, removed, 0, false),
            lit: LIGHTS.map(|light| recolored(image, removed, light, false)),
        }
    }
    fn normal(&self) -> &Texture2D {
        if classic() { &self.old } else { &self.plain }
    }
}

/// A redrawn creature on the grid of the battle ground.
pub(super) struct Redrawn {
    body: u8,
    mutant: bool,
    plain: Texture2D,
    lit: [Texture2D; 5],
}

impl Redrawn {
    /// `figure` is a frame without a ground, `ground` the shadow under the feet.
    pub(super) fn new(body: u8, mutant: bool, figure: &[[u8; 4]], ground: &[[u8; 4]]) -> Redrawn {
        let picture = |light: u8| {
            let whitened = light == LIGHTS[WHITENED];
            let pixels: Vec<_> = figure
                .iter()
                .zip(ground)
                .map(|(&p, &under)| match p[3] {
                    0 if whitened => [0; 4],
                    0 => under,
                    _ => relit(p, mutant, light),
                })
                .collect();
            crisp(&pixels, NEW_FRAME.x as usize)
        };
        Redrawn { body, mutant, plain: picture(0), lit: LIGHTS.map(picture) }
    }
}

/// What `recolored` does to the colours of 1993, for any colour.
fn relit([r, g, b, a]: [u8; 4], mutant: bool, light: u8) -> [u8; 4] {
    let b = if mutant { b / 3 } else { b };
    let [r, g, b] = [(r, 4), (g, 2), (b, 1)].map(|(c, bit)| {
        let c = if light & bit != 0 { c.max(170) } else { c };
        if light & 8 == 0 { c } else { c + (255 - c) / 4 }
    });
    if light & 15 == 15 { [255, 255, 255, a] } else { [r, g, b, a] }
}

/// The shadow that a frame of 1993 has on its lowest rows. Only the figure itself is
/// fully solid, so that the maps can leave the shadow out.
pub(super) fn shadow(sheet: &Image, body: u8) -> Vec<[u8; 4]> {
    let frame = (body % 5 * FRAMES) as usize;
    let (left, top) = (frame % 4 * FRAME.x as usize, frame / 4 * FRAME.y as usize);
    let (w, h) = (NEW_FRAME.x as usize, NEW_FRAME.y as usize);
    // These bodies have no green of their own, and their shadows reach higher.
    let highest = match body {
        11 => 44,
        15 => 0,
        10 | 24 => 50,
        _ => SHADOW_TOP,
    };
    let data = sheet.get_image_data();
    (0..w * h)
        .map(|i| {
            let (x, y) = (i % w, i / w * FRAME.y as usize / h);
            match color_number(&data[(top + y) * sheet.width as usize + left + x]) {
                _ if y < highest => [0; 4],
                SHADOW => [8, 30, 24, 105],
                _ => [0; 4],
            }
        })
        .collect()
}

impl BattleView {
    /// Whose picture a species has, and whether it is recoloured for a mutant.
    pub fn look(&self, game: &Game, species: u8) -> (u8, bool) {
        if species < FIRST_MUTANT {
            return (species, false);
        }
        let mut body = game.creature(species).appearance();
        // A mutant made from a mutant takes the body of that one.
        if (FIRST_MUTANT..FIRST_MUTANT + 5).contains(&body) {
            body = game.creature(body).appearance();
        }
        (if body < FIRST_MUTANT { body } else { 0 }, true)
    }

    /// The picture of a species and where it is in the texture. `light` picks one
    /// of `LIGHTS`.
    pub(super) fn art(&self, game: &Game, species: u8, light: Option<usize>) -> (&Texture2D, Rect) {
        let (body, mutant) = self.look(game, species);
        let redrawn = self.redrawn.iter().find(|r| (r.body, r.mutant) == (body, mutant));
        if let Some(new) = redrawn.filter(|_| !classic()) {
            let texture = light.map_or(&new.plain, |n| &new.lit[n]);
            return (texture, Rect::new(0.0, 0.0, NEW_FRAME.x, NEW_FRAME.y));
        }
        let sheet = &(if mutant { &self.mutant } else { &self.plain })[(body / 5) as usize];
        let frame = body % 5 * FRAMES;
        let corner = vec2((frame % 4) as f32, (frame / 4) as f32) * FRAME;
        let texture = light.map_or(sheet.normal(), |n| &sheet.lit[n]);
        (texture, Rect::new(corner.x, corner.y, FRAME.x, FRAME.y))
    }

    /// Draws a creature into the place of a frame of 1993.
    pub(super) fn frame(&self, (texture, source): (&Texture2D, Rect), at: Vec2, size: Vec2, flipped: bool, tint: Color) {
        // Redrawn pixels stay square, and the feet where they were.
        let high = if source.h == NEW_FRAME.y { size.x * source.h / source.w } else { size.y };
        let params = DrawTextureParams {
            dest_size: Some(vec2(size.x, high)),
            source: Some(source),
            flip_x: flipped,
            ..Default::default()
        };
        draw_texture_ex(texture, at.x, at.y + size.y - high, tint, params);
    }

    /// The picture of a creature for other windows, as large as fits in `rect`
    /// by whole pixels, standing on its lower edge.
    pub fn creature_picture(
        &self,
        game: &Game,
        species: u8,
        rect: Rect,
        flipped: bool,
    ) {
        let dpi = screen_dpi_scale();
        let picture = self.art(game, species, None);
        let room = rect.size() * dpi;
        let scale = if picture.1.h == NEW_FRAME.y {
            // Taller than the place of 1993. Half steps keep it large.
            Vec2::splat(((room / NEW_FRAME).min_element() * 2.0).floor().max(1.0) / 2.0)
        } else {
            table_scale(room)
        };
        let size = scale * FRAME / dpi;
        let at = vec2(rect.x + (rect.w - size.x) / 2.0, rect.bottom() - size.y);
        let at = (at * dpi).round() / dpi;
        self.frame(picture, at, size, flipped, WHITE);
    }

    /// A small copy of a creature for the map, at most `room` pixels wide and high.
    pub fn mini(&self, game: &Game, species: u8, room: f32) -> Mini {
        let (texture, source) = self.art(game, species, None);
        let image = texture.get_texture_data();
        let [x, y, w, h] = [source.x, source.y, source.w, source.h].map(|v| v as usize);
        let part = mini::solid(&image, (x, y, w, h));
        // The pixels of the EGA screen were taller than wide.
        let tall = if source.h == FRAME.y { 4.0 / 3.0 } else { 1.0 };
        let size = vec2(part.2 as f32, part.3 as f32 * tall);
        Mini::new(&image, part, size * room / size.max_element())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redrawn_creatures_flash_like_the_old_ones() {
        assert_eq!(relit([200, 100, 0, 255], false, 0), [200, 100, 0, 255]);
        assert_eq!(relit([200, 100, 0, 255], false, LIGHTS[0]), [200, 100, 170, 255]);
        assert_eq!(relit([200, 100, 0, 255], false, LIGHTS[2]), [200, 170, 170, 255]);
        assert_eq!(relit([20, 10, 0, 255], true, LIGHTS[WHITENED]), [255; 4]);
        let [r, g, b, _] = relit([200, 100, 0, 255], false, LIGHTS[MARKED]);
        assert!(r > 200 && g > 100 && b > 0);
        assert_eq!(relit([90, 90, 90, 255], true, 0), [90, 90, 30, 255]);
    }

    #[test]
    fn pictures_grow_by_whole_pixels_and_keep_their_shape() {
        for room in [vec2(96.0, 60.0), vec2(230.0, 185.0), vec2(385.0, 317.0), vec2(50.0, 30.0)] {
            let scale = creature_scale(room);
            assert_eq!(scale, scale.floor());
            assert!(scale.x >= 1.0 && scale.y >= scale.x && scale.y <= scale.x * 1.5);
        }
    }

    #[test]
    fn creatures_of_a_table_stay_in_their_row() {
        for high in 60..400 {
            // The place of a row in `hud.rs`: 152 wide and 70 high.
            let room = vec2(high as f32 * 152.0 / 70.0, high as f32);
            let scale = table_scale(room);
            assert_eq!(scale * 2.0, (scale * 2.0).floor());
            assert!((scale * FRAME).cmple(room).all(), "{room} {scale}");
            assert!(scale.y >= scale.x && scale.y <= scale.x * 1.5, "{room} {scale}");
        }
    }
}
