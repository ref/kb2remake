//! The tiles of 1993 for the map: the sheets, the water in motion and the figures.

use super::*;
use crate::pixels::{Pixel, TILE_H, TILE_W, cut_tile, smooth};

/// Art is enlarged by whole pixels, then smoothly fitted to the screen. This
/// keeps pixels crisp and restores the tall pixels of the 640x350 EGA mode.
const UPSCALE: (usize, usize) = (3, 4);
pub(super) const WATER_FRAMES: usize = 4;
const TRANSPARENT: [u8; 3] = [0x55, 0xff, 0x55];
const WATER_BLUE: [u8; 3] = [0x55, 0x55, 0xff];

pub(super) const SHEETS: [(u8, &[u8]); 6] = [
    (0, include_bytes!("../../assets/original/subject1.png")),
    (16, include_bytes!("../../assets/original/subject2.png")),
    (SAND, include_bytes!("../../assets/original/desert.png")),
    (WATER, include_bytes!("../../assets/original/water.png")),
    (FOREST, include_bytes!("../../assets/original/wood.png")),
    (MOUNTAIN, include_bytes!("../../assets/original/mountain.png")),
];

/// The knight ready to attack and at attention.
const KNIGHTS: &[u8] = include_bytes!("../../assets/original/enemy.png");

type Pixels = Vec<Pixel>;

pub(super) struct Art {
    tiles: Vec<Texture2D>,
    water: Vec<Vec<Texture2D>>,
    pub(super) hero: Texture2D,
    pub(super) sailor: Texture2D,
    ship: Texture2D,
    /// The knight at attention, while the enemies do not attack.
    calm: Texture2D,
}

fn upload(pixels: &Pixels) -> Texture2D {
    smooth(pixels, TILE_W, UPSCALE)
}

/// Drifts the small dark ripples of a water tile sideways, leaving shores alone.
fn ripple(pixels: &Pixels, frame: usize) -> Pixels {
    let blue = |x: usize, y: usize| pixels[y * TILE_W + x][..3] == WATER_BLUE;
    let mut out = pixels.clone();
    for y in 1..TILE_H - 1 {
        // Rows move out of step so the surface does not slide as one sheet.
        let shift = [0, 1, 2, 1][(frame + y / 3) % WATER_FRAMES];
        for x in 3..TILE_W - 6 {
            let lone = !blue(x, y)
                && (x - 3..=x + 5).all(|i| i == x || i == x + 1 || blue(i, y))
                && blue(x, y - 1)
                && blue(x, y + 1);
            if lone && shift > 0 && blue(x + 1, y) {
                out.swap(y * TILE_W + x, y * TILE_W + x + shift);
            }
        }
    }
    out
}

impl Art {
    pub(super) fn load() -> Self {
        let mut tiles = Vec::new();
        let mut water = Vec::new();
        let mut cuts = vec![];
        for (first, bytes) in SHEETS {
            let sheet = decode(bytes);
            // Keep vector positions equal to tile numbers.
            assert_eq!(tiles.len(), first as usize);
            for n in 0..16 {
                let pixels = cut_tile(&sheet, n);
                tiles.push(upload(&pixels));
                if first == WATER {
                    water.push((0..WATER_FRAMES).map(|f| upload(&ripple(&pixels, f))).collect());
                }
                if [HERO, SHIP, SAILING_HERO].contains(&(first + n as u8)) {
                    let cut = pixels
                        .iter()
                        .map(|&p| if p[..3] == TRANSPARENT { [0; 4] } else { p })
                        .collect();
                    cuts.push(upload(&cut));
                }
            }
        }
        let sailor = cuts.pop().expect("the sheet has both heroes and the ship");
        let ship = cuts.pop().expect("the sheet has both heroes and the ship");
        let hero = cuts.pop().expect("the sheet has both heroes and the ship");
        let calm = cut_tile(&decode(KNIGHTS), 1);
        Art { tiles, water, hero, sailor, ship, calm: upload(&calm) }
    }

    /// The picture of a tile and what lies over it.
    pub(super) fn tile(&self, game: &Game, id: u8, water_frame: usize) -> (&Texture2D, Option<&Texture2D>) {
        match id {
            48..=63 => (&self.water[(id - WATER) as usize][water_frame], None),
            // `ComposeTile`: the ship lies on what was there before it.
            SHIP => (self.tile(game, game.ship_background, water_frame).0, Some(&self.ship)),
            ARMY if game.enemy_grace > 0 => (&self.calm, None),
            _ => (&self.tiles[id as usize], None),
        }
    }
}
