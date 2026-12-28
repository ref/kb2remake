//! Objects for the redrawn look, and how a large picture becomes a small one made
//! of pixels.

use crate::mini::Mini;
use crate::pixels::{TILE_H, TILE_W, cut, enlarge, upload};
use crate::ready;
use crate::rules::*;
use crate::terrain::GRID;
use macroquad::prelude::*;

const GRASS_COLORS: [[u8; 3]; 3] = [[0x55, 0xff, 0x55], [0x00, 0xaa, 0x00], [0x55, 0xff, 0xff]];
/// Background colour that the art prompts ask for.
const KEY: [u8; 4] = [255, 0, 255, 255];

pub struct Sprite {
    texture: Texture2D,
    /// Size in art pixels. Sprites stand on the bottom edge of their tile.
    size: Vec2,
}

pub struct Kind {
    pub tile: u8,
    pub file: &'static str,
    /// Tiles taken from the original sheet, side by side.
    span: usize,
    /// Largest size of a redrawn picture, in tiles.
    #[cfg_attr(not(test), expect(dead_code, reason = "only `bake` shrinks pictures to it"))]
    pub room: Vec2,
}

/// No tile of the map: the army at attention, while the enemies do not attack.
pub const CALM_ARMY: u8 = u8::MAX;

const fn kind(tile: u8, file: &'static str, span: usize, w: f32, h: f32) -> Kind {
    Kind { tile, file, span, room: Vec2::new(w, h) }
}

pub const KINDS: [Kind; 19] = [
    kind(CASTLE_LEFT, "castle", 3, 3.0, 1.3),
    kind(ARMY, "army", 1, 0.9, 1.0),
    kind(HERO, "knight", 1, 1.05, 1.05),
    kind(TOWN, "town", 1, 1.0, 1.05),
    kind(DWELLING, "dwelling", 1, 1.0, 1.0),
    kind(SCROLL, "scroll", 1, 0.95, 0.6),
    kind(TREASURE, "treasure", 1, 0.9, 0.8),
    kind(UNDERGROUND, "tunnel", 1, 1.0, 1.0),
    kind(WIZARD, "wizard", 1, 1.0, 1.0),
    kind(STONE, "stone", 1, 0.9, 0.9),
    kind(SHIP, "ship", 1, 1.15, 1.15),
    kind(SAILING_HERO, "sailing", 1, 1.15, 1.15),
    kind(GUARDIAN, "guardian", 1, 0.9, 1.0),
    kind(MAGE, "mage", 1, 1.0, 1.0),
    kind(SIEGE_ENGINE, "siege", 1, 1.0, 1.0),
    kind(RELIC_TILES[1], "grail", 1, 1.0, 1.0),
    kind(RELIC_TILES[2], "sceptre", 1, 1.0, 1.0),
    kind(RELIC_TILES[3], "sword", 1, 1.0, 1.0),
    kind(RELIC_TILES[4], "pentacle", 1, 1.0, 1.0),
];

/// Clears the `ground` connected to the picture border. With `enclosed`, also the
/// ground inside the figure, such as between the legs of the horse.
fn cut_out(pixels: &mut [[u8; 4]], w: usize, ground: &[[u8; 3]], enclosed: bool) {
    let h = pixels.len() / w;
    let mut stack: Vec<usize> = (0..pixels.len())
        .filter(|&i| {
            let border = i % w == 0 || i % w == w - 1 || i / w == 0 || i / w == h - 1;
            border || (enclosed && pixels[i][..3] == ground[0])
        })
        .collect();
    while let Some(i) = stack.pop() {
        if pixels[i][3] == 0 || !ground.contains(&[pixels[i][0], pixels[i][1], pixels[i][2]]) {
            continue;
        }
        pixels[i] = [0; 4];
        let (x, y) = (i % w, i / w);
        if x > 0 { stack.push(i - 1) }
        if x + 1 < w { stack.push(i + 1) }
        if y > 0 { stack.push(i - w) }
        if y + 1 < h { stack.push(i + w) }
    }
    // Drop loose specks left over from the grass.
    let mut seen = vec![false; pixels.len()];
    for start in 0..pixels.len() {
        let mut group = vec![];
        let mut stack = vec![start];
        while let Some(i) = stack.pop() {
            if seen[i] || pixels[i][3] == 0 {
                continue;
            }
            seen[i] = true;
            group.push(i);
            let (x, y) = (i % w, i / w);
            for ny in y.saturating_sub(1)..(y + 2).min(h) {
                for nx in x.saturating_sub(1)..(x + 2).min(w) {
                    stack.push(ny * w + nx);
                }
            }
        }
        if group.len() < 16 {
            for i in group {
                pixels[i] = [0; 4];
            }
        }
    }
}

/// Whether a pixel of a redrawn picture belongs to the figure.
pub fn solid(p: &[u8; 4]) -> bool {
    let key = p[0] > 170 && p[2] > 170 && p[1] < 75 && p[0].abs_diff(p[2]) < 60;
    p[3] > 127 && !key
}

/// Every pixel that shows the figure, and whether its colour can be trusted.
/// Edges are blurred, so pinkish pixels close to the background are mixed with it.
pub fn masks(image: &Image) -> (Vec<bool>, Vec<bool>) {
    const REACH: usize = 8;
    let w = image.width as usize;
    let data = image.get_image_data();
    let figure: Vec<bool> = data.iter().map(solid).collect();
    // Spread the background sideways, then up and down.
    let spread = |from: &[bool], step: usize, line: &dyn Fn(usize) -> usize| {
        let mut out = from.to_vec();
        for (i, &empty) in from.iter().enumerate() {
            let border = empty
                && [i.wrapping_sub(step), i + step].iter().any(|&n| from.get(n) == Some(&false));
            for k in 1..=if border { REACH } else { 0 } {
                for n in [i.wrapping_sub(k * step), i + k * step] {
                    if n < out.len() && line(n) == line(i) {
                        out[n] = true;
                    }
                }
            }
        }
        out
    };
    let empty: Vec<bool> = figure.iter().map(|f| !f).collect();
    let near = spread(&spread(&empty, 1, &|i| i / w), w, &|i| i % w);
    let clean = (0..data.len())
        .map(|i| {
            let p = &data[i];
            let pinkish = p[0].min(p[2]) > p[1].saturating_add(20);
            figure[i] && !(near[i] && pinkish)
        })
        .collect();
    (figure, clean)
}

/// Shrinks like `shrink`, but every new pixel listens most to the source pixels
/// that differ from their surroundings. Thin lines, rivets and bricks stay as
/// strong as they were, so nothing has to be sharpened afterwards.
pub fn shrink_crisp(
    image: &Image,
    (x0, y0, x1, y1): (usize, usize, usize, usize),
    (ow, oh): (usize, usize),
) -> Vec<[u8; 4]> {
    let data = image.get_image_data();
    let w = image.width as usize;
    let (figure, clean) = masks(image);
    let range = |o: usize, start: usize, end: usize, count: usize| {
        let a = start + o * (end - start) / count;
        a..(start + (o + 1) * (end - start) / count).max(a + 1)
    };
    let gather = |i: usize, weight: &dyn Fn(&[u8; 4]) -> f32| {
        let (mut sum, mut total, mut hit, mut all) = ([0.0f32; 3], 0.0f32, 0u32, 0u32);
        for y in range(i / ow, y0, y1, oh) {
            for x in range(i % ow, x0, x1, ow) {
                let n = y * w + x;
                all += 1;
                hit += figure[n] as u32;
                if clean[n] {
                    let k = weight(&data[n]);
                    total += k;
                    (0..3).for_each(|c| sum[c] += data[n][c] as f32 * k);
                }
            }
        }
        (hit * 5 > all * 2 && total > 0.0).then(|| sum.map(|v| v / total))
    };
    let soft: Vec<_> = (0..ow * oh).map(|i| gather(i, &|_| 1.0)).collect();
    (0..ow * oh)
        .map(|i| {
            if soft[i].is_none() {
                return [0; 4];
            }
            let (x, y) = (i % ow, i / ow);
            let (mut around, mut count) = ([0.0f32; 3], 0.0f32);
            for ny in y.saturating_sub(1)..(y + 2).min(oh) {
                for nx in x.saturating_sub(1)..(x + 2).min(ow) {
                    if let Some(c) = soft[ny * ow + nx] {
                        count += 1.0;
                        (0..3).for_each(|k| around[k] += c[k]);
                    }
                }
            }
            let around = around.map(|v| v / count);
            let unlike = |p: &[u8; 4]| {
                let far: f32 = (0..3).map(|k| (p[k] as f32 - around[k]).powi(2)).sum();
                far.sqrt() / 442.0 + 0.004
            };
            let c = gather(i, &unlike).unwrap_or(around).map(|v| v.clamp(0.0, 255.0) as u8);
            [c[0], c[1], c[2], 255]
        })
        .collect()
}

/// Shrinks a whole picture without a background.
pub fn shrink_whole(image: &Image, size: (usize, usize)) -> Vec<[u8; 4]> {
    shrink_crisp(image, (0, 0, image.width as usize, image.height as usize), size)
}

/// All objects on the grid of the map.
pub struct Sprites(Vec<(u8, Sprite)>);

impl Sprites {
    pub fn load() -> Self {
        let calm = (CALM_ARMY, "army_calm");
        let files = KINDS.iter().map(|k| (k.tile, k.file)).chain([calm]);
        let sprite = |file| {
            let image = ready::picture(file);
            Sprite { size: vec2(image.width as f32, image.height as f32), texture: upload(&image, FilterMode::Nearest) }
        };
        Sprites(files.map(|(tile, file)| (tile, sprite(file))).collect())
    }

    /// The picture of an object. The castle is one picture for all its tiles.
    fn get(&self, id: u8) -> Option<&Sprite> {
        let id = if id == CASTLE_GATE || id == OWN_CASTLE_GATE { CASTLE_LEFT } else { id };
        self.0.iter().find(|(tile, _)| *tile == id).map(|(_, sprite)| sprite)
    }

    /// Draws the object of a tile whose top left corner on the canvas is `at`.
    pub fn draw(&self, id: u8, at: Vec2, flip: bool) {
        // The castle is drawn from its middle tile.
        if id == CASTLE_LEFT || id == CASTLE_RIGHT {
            return;
        }
        let found = self.get(id).or_else(|| self.get(ARMY).filter(|_| id == CALM_ARMY));
        let Some(s) = found else { return };
        let p = (at + vec2((GRID.x - s.size.x) / 2.0, GRID.y - s.size.y)).round();
        let params =
            DrawTextureParams { dest_size: Some(s.size), flip_x: flip, ..Default::default() };
        draw_texture_ex(&s.texture, p.x, p.y, WHITE, params);
    }

    /// Draws an object as large as fits a part of the window, for the panels.
    pub fn picture(&self, id: u8, area: Rect) {
        let Some(s) = self.get(id) else { return };
        // Whole enlargement keeps all pixels equal.
        let dpi = screen_dpi_scale();
        let fit = (area.size() / s.size).min_element();
        let scale = if fit * dpi >= 1.0 { (fit * dpi).floor() / dpi } else { fit };
        let size = s.size * scale;
        let at = area.point() + (area.size() - size) / 2.0;
        let params = DrawTextureParams { dest_size: Some(size), ..Default::default() };
        draw_texture_ex(&s.texture, at.x, at.y, WHITE, params);
    }

    /// A small copy for the maps; something one tile wide becomes `tile` pixels wide.
    pub fn mini(&self, id: u8, tile: f32) -> Option<Mini> {
        let image = self.get(id)?.texture.get_texture_data();
        let size = vec2(image.width as f32, image.height as f32) * tile / GRID.x;
        Some(Mini::new(&image, (0, 0, image.width(), image.height()), size))
    }
}

/// Generated ground. An original sheet has 16 tiles, one for each set of equal
/// neighbours (1 up, 2 down, 4 left, 8 right). In the order below they join
/// into whole shapes: a lone tile, a row, a column and a 3x3 block. Artists
/// draw these shapes, and the game cuts them back into tiles.
const COLUMNS: [u8; 4] = [0, 8, 12, 4];
const ROWS: [u8; 4] = [0, 2, 3, 1];

/// Column and row of a tile in the joined picture.
pub fn joined_place(n: u8) -> (u8, u8) {
    let column = COLUMNS.iter().position(|&c| c == n & 12).unwrap_or(0);
    let row = ROWS.iter().position(|&r| r == n & 3).unwrap_or(0);
    (column as u8, row as u8)
}

/// Writes the original objects for artists, cut out of their grass, on magenta.
/// `sheet` is the first original sheet, `stones` the second one.
pub fn export_objects(sheet: &Image, stones: &Image) {
    for k in &KINDS {
        let (source, n) = if k.tile < 16 { (sheet, k.tile) } else { (stones, k.tile - 16) };
        let (left, top) = (n as usize % 4 * TILE_W, n as usize / 4 * TILE_H);
        let width = k.span * TILE_W;
        let mut pixels = cut(source, (left, top, width, TILE_H));
        // Things of the status screen lie on black, not on grass. The wall
        // painting on the town house uses the grass colour.
        let on_black = k.tile == SIEGE_ENGINE || RELIC_TILES[1..].contains(&k.tile);
        let ground: &[[u8; 3]] = if on_black { &[[0, 0, 0]] } else { &GRASS_COLORS };
        cut_out(&mut pixels, width, ground, k.tile != TOWN && !on_black);
        let keyed: Vec<_> = pixels.iter().map(|&p| if p[3] == 0 { KEY } else { p }).collect();
        let by = if k.span == 1 { (12, 16) } else { (6, 8) };
        write_png(&enlarge(&keyed, width, by), k.file);
    }
}

/// Writes an original ground sheet for artists: joined shapes on magenta.
pub fn export_ground(sheet: &Image, name: &str) {
    let source = sheet.get_image_data();
    let mut joined = vec![KEY; TILE_W * TILE_H * 16];
    for (i, target) in joined.iter_mut().enumerate() {
        let (x, y) = (i % (TILE_W * 4), i / (TILE_W * 4));
        let n = (COLUMNS[x / TILE_W] + ROWS[y / TILE_H]) as usize;
        let (left, top) = (n % 4 * TILE_W, n / 4 * TILE_H);
        let at = |x: usize, y: usize| source[(top + y) * TILE_W * 4 + left + x];
        let (x, y) = (x % TILE_W, y % TILE_H);
        // Forest shares its green with grass. Only grass is mixed with the
        // bright green, so look for that nearby.
        let p = at(x, y);
        let bright = (y.saturating_sub(2)..(y + 3).min(TILE_H))
            .flat_map(|y| (x.saturating_sub(2)..(x + 3).min(TILE_W)).map(move |x| (x, y)))
            .filter(|&(x, y)| at(x, y)[..3] == GRASS_COLORS[0])
            .count();
        let near_grass = name != "forest" || bright >= 3;
        let grass = GRASS_COLORS.contains(&[p[0], p[1], p[2]]) && near_grass;
        if !grass {
            *target = p;
        }
    }
    write_png(&enlarge(&joined, TILE_W * 4, (3, 4)), name);
}

/// Writes `assets/reference/<name>.png`; the game is run from the project folder.
/// `Image::export_png` flips rows, because it is meant for screen captures.
fn write_png(image: &Image, name: &str) {
    let row = image.width as usize * 4;
    let bytes = image.bytes.chunks(row).rev().flatten().copied().collect();
    Image { bytes, ..*image }.export_png(&format!("assets/reference/{name}.png"));
}
