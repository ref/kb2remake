//! Small plants, stones and stumps on the grass. They only decorate: the rules
//! know nothing about them.

use crate::pixels::{Pixel, crisp, rgb};
use crate::rules::*;
use macroquad::prelude::*;

/// Every letter is a colour, see `tint`.
const ART: [&[&str]; 14] = [
    // 0: tall grass
    &["....l......", ".l..g..l...", ".g..g.lg.l.", "..g.gdg.g..", "d.ggdgdgd..", ".dgdddgd.d.", "..dddddd..."],
    // 1: bush
    &["......lll.......", "...lllglgll.....", "..lglggggglgll..", ".lgggdgglggggll.", ".ggdggggggdgggg.", "dgggggdggggggdgd", "dgdggdddggdggdgd", ".ddgdddddddgddd.", "...kdddkkdddkk.."],
    // 2: bush with berries
    &["....llll........", "..llglggll.lll..", ".lgrggglggrgggl.", ".ggggdggggggdgg.", "dgdggggrggdgrggd", "dggrgdddggggggdd", ".ddgddrddgdddgd.", "..kdddkkkdddkk.."],
    // 3: mushrooms
    &["...rrr......", "..rrwrr.....", ".rwrrrwr....", ".RRRRRRR.rr.", "...wWk..rwrr", "...wWk..RRRR", "...wWk...wW.", "..dwWkd.dwWd"],
    // 4: stone with moss
    &["....sssss.....", "..ssssmmss....", ".smsssmmmssS..", ".mmssssmssSSS.", "sssssssssSSSSk", "sssssssSSSSSSk", ".SSSSSSSSSSkk.", "dkkkkkkkkkkkkd"],
    // 5: small stones
    &["...sss......", "..ssssS.....", ".sssSSSk.ss.", ".SSSSSkkssSk", "dkkkkkkdkkkd"],
    // 6: stump
    &["...ccccc....", "..cbcccbc...", ".kcbcbcbck..", ".kbcccccbk..", ".bkbbbbbkB..", ".bbBbbBbBB..", ".bbBbbBbBBd.", "dbBkbBkBkBBd", ".kk.kk.kk..."],
    // 7: daisies
    &[".w.......w..", "wyw..w..wyw.", ".w..wyw..w..", ".d...w...d..", ".dg..d..gd..", "..d..d..d..."],
    // 8: poppies
    &["..rr.....rr.", ".rrrr...rrRr", ".rkRr.r..RR.", "..RR.rRr..d.", "..d...d..dg.", ".gd..gd..d..", "..d...d..d.."],
    // 9: cornflowers
    &[".v.v....v.v.", "..V..v.v.V..", ".v.v..V.v.v.", "..d..v.v.d..", "..dg..d.gd..", "...d..d.d..."],
    // 10: buttercups
    &["..y....y....", ".yYy..yYy.y.", "..y.y..y.yYy", "..dyYy.d..y.", ".gd.y.gd..d.", "..d.d..d.gd."],
    // 11: fern
    &["......l.......", ".ll..lg..ll...", "l.gl.g..lg.l..", "..dgl.g.lgd...", ".l..dggggd..l.", "lgglddgddllgg.", "..ddggdgggdd..", "....dkddkd...."],
    // 12: reeds
    &["..b.....b...", "..B..b..B.l.", "..B..B..B.g.", ".lg..B.lg.g.", ".gg.lg.gglg.", "..g.gg.g.gd.", "..gdgg.gdgd.", "..ddgddgdd..", "...ddddddd.."],
    // 13: dry branch bush
    &[".c....c...c.", "..c.c.b..c..", "...b..bcb...", ".cb.bbB...c.", "...bbB.bcc..", "....BbbB....", ".....BB.....", "....kBBk...."],
];

fn tint(mark: char) -> Option<[u8; 4]> {
    let c = match mark {
        'l' => 0x8ac850,
        'g' => 0x4c9a3e,
        'd' => 0x2c6b37,
        'k' => 0x26352f,
        'r' => 0xe0483a,
        'R' => 0x9c2a30,
        'w' => 0xf6f0de,
        'W' => 0xc9bda4,
        'y' => 0xf8d24a,
        'Y' => 0xd98a2a,
        'v' => 0x7d8cf0,
        'V' => 0x4a4fc0,
        's' => 0xaeb0a4,
        'S' => 0x7d8380,
        'm' => 0x6f9a48,
        'b' => 0x9a6638,
        'B' => 0x65402a,
        'c' => 0xc79a62,
        _ => return None,
    };
    Some(rgb(c))
}

/// How often each piece grows on each island.
const GROWS: [[u32; 14]; ISLANDS] = [
    // Tall grass, bushes, mushrooms, stones, stump, flowers, fern, reeds, dry bush.
    [7, 3, 2, 1, 1, 1, 1, 6, 5, 5, 5, 1, 0, 0],
    [8, 2, 1, 2, 1, 1, 1, 1, 0, 2, 3, 3, 9, 0],
    [6, 2, 4, 4, 2, 1, 4, 1, 0, 1, 1, 8, 0, 0],
    [7, 1, 1, 0, 6, 7, 1, 3, 1, 3, 2, 1, 0, 2],
    [3, 0, 0, 0, 3, 5, 0, 0, 1, 0, 1, 0, 0, 9],
];

/// All pieces in one picture. A meadow has hundreds of them, and only things of the same
/// picture go to the graphics card together; one by one they are slow in a browser.
pub struct Decor {
    sheet: Texture2D,
    places: Vec<Rect>,
    /// A white pixel, for the shadows.
    white: Rect,
}

/// The pieces side by side with a gap between them and a white pixel at the end: the
/// pixels, how wide they are and where everything is.
fn sheet() -> (Vec<Pixel>, usize, Vec<Rect>, Rect) {
    let mut places = vec![];
    let mut left = 0;
    for rows in ART {
        places.push(Rect::new(left as f32, 0.0, rows[0].len() as f32, rows.len() as f32));
        left += rows[0].len() + 1;
    }
    let (w, h) = (left + 1, ART.iter().map(|rows| rows.len()).max().unwrap_or(1));
    let mut pixels = vec![[0; 4]; w * h];
    for (rows, place) in ART.iter().zip(&places) {
        for (y, row) in rows.iter().enumerate() {
            for (x, mark) in row.chars().enumerate() {
                pixels[y * w + place.x as usize + x] = tint(mark).unwrap_or([0; 4]);
            }
        }
    }
    pixels[left] = [255; 4];
    (pixels, w, places, Rect::new(left as f32, 0.0, 1.0, 1.0))
}

/// A steady random number for a place on the map.
fn roll(x: i32, y: i32, salt: u32) -> u32 {
    let mut n = (x as u32).wrapping_mul(0x9e37_79b1) ^ (y as u32).wrapping_mul(0x85eb_ca77);
    n = (n ^ salt.wrapping_mul(0xc2b2_ae3d)).wrapping_mul(0x27d4_eb2f);
    n = (n ^ (n >> 15)).wrapping_mul(0x2c1b_3c6d);
    (n ^ (n >> 13)) >> 4
}

impl Decor {
    pub fn load() -> Self {
        let (pixels, w, places, white) = sheet();
        Decor { sheet: crisp(&pixels, w), places, white }
    }

    fn part(&self, source: Rect, to: Rect, color: Color) {
        let params = DrawTextureParams { source: Some(source), dest_size: Some(to.size()), ..Default::default() };
        draw_texture_ex(&self.sheet, to.x, to.y, color, params);
    }

    /// Decorates a free grass tile whose top left corner is `at`.
    pub fn draw(&self, island: usize, (x, y): Pos, at: Vec2, grid: Vec2) {
        // Growth comes in groups: some places are lush, others are bare.
        let lush = roll(x.div_euclid(3), y.div_euclid(3), 1) % 4;
        let count = (roll(x, y, 2) % 3 + lush).div_ceil(2);
        let kinds = &GROWS[island];
        let total: u32 = kinds.iter().sum();
        // The same piece tends to repeat within a group.
        let favourite = roll(x.div_euclid(2), y.div_euclid(2), 3) % total;
        let mut spots: Vec<(Vec2, usize)> = (0..count)
            .map(|i| {
                let salt = 10 + i * 5;
                let own = roll(x, y, salt) % total;
                let mut pick = if roll(x, y, salt + 1).is_multiple_of(2) { favourite } else { own };
                let kind = kinds.iter().position(|&w| {
                    let found = pick < w;
                    pick = pick.saturating_sub(w);
                    found
                });
                let part = |salt| (roll(x, y, salt) % 1000) as f32 / 1000.0;
                // Shores and crowns reach into the tile, so keep off its border.
                let spot = vec2(0.22 + 0.56 * part(salt + 2), 0.32 + 0.48 * part(salt + 3));
                (spot * grid, kind.unwrap_or(0))
            })
            .collect();
        // Everything but a stump or a big stone grows in small groups.
        for i in 0..spots.len() {
            let (spot, kind) = spots[i];
            let more = match kind {
                4..=6 => 0,
                1..=3 | 13 => roll(x, y, 50 + i as u32) % 3,
                _ => 2 + roll(x, y, 50 + i as u32) % 4,
            };
            for n in 0..more {
                let salt = 60 + i as u32 * 20 + n * 2;
                let part = |salt| (roll(x, y, salt) % 1000) as f32 / 1000.0 - 0.5;
                let near = spot + vec2(part(salt) * 46.0, part(salt + 1) * 26.0);
                spots.push((near.clamp(grid * 0.16, grid * 0.88), kind));
            }
        }
        spots.sort_by(|a, b| a.0.y.total_cmp(&b.0.y));
        for (spot, kind) in spots {
            let size = self.places[kind].size();
            let p = (at + spot - vec2(size.x / 2.0, size.y)).round();
            let shadow = Rect::new(p.x + 1.0, p.y + size.y - 1.0, size.x, 2.0);
            self.part(self.white, shadow, Color::new(0.05, 0.16, 0.12, 0.30));
            self.part(self.places[kind], Rect::new(p.x, p.y, size.x, size.y), WHITE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sheet_holds_every_piece_as_drawn() {
        let (pixels, w, places, white) = sheet();
        for (rows, place) in ART.iter().zip(&places) {
            for (y, row) in rows.iter().enumerate() {
                assert_eq!(row.len(), place.w as usize);
                for (x, mark) in row.chars().enumerate() {
                    assert_eq!(pixels[y * w + place.x as usize + x], tint(mark).unwrap_or([0; 4]));
                }
            }
        }
        assert_eq!(pixels[white.x as usize], [255; 4]);
    }
}
