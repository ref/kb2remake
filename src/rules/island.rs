//! The map of one island and what stands on it.

use serde::{Deserialize, Serialize};
use std::ops::RangeInclusive;

pub const SIZE: usize = 66;
pub type Pos = (i32, i32);

// Tile numbers are the same as in the original game and its art sheets.
pub const GRASS: u8 = 0;
pub const CASTLE_LEFT: u8 = 1;
pub const CASTLE_GATE: u8 = 2;
pub const CASTLE_RIGHT: u8 = 3;
/// A bridge or a road through water, sand or mountains.
pub const ROAD: u8 = 4;
pub const ARMY: u8 = 5;
pub const HERO: u8 = 6;
pub const TOWN: u8 = 7;
pub const DWELLING: u8 = 8;
pub const SCROLL: u8 = 9;
pub const TREASURE: u8 = 10;
pub const UNDERGROUND: u8 = 11;
pub const WIZARD: u8 = 12;
pub const SHIP: u8 = 14;
pub const SAILING_HERO: u8 = 15;
pub const SIEGE_ENGINE: u8 = 16;
pub const OWN_CASTLE_GATE: u8 = 18;
pub const STONE: u8 = 22;
pub const GUARDIAN: u8 = 23;
pub const MAGE: u8 = 28;
// Ground: the base plus bits for the same ground above 1, below 2, left 4, right 8.
pub const SAND: u8 = 32;
pub const WATER: u8 = 48;
pub const FOREST: u8 = 64;
pub const MOUNTAIN: u8 = 80;

pub const DIRECTIONS: [Pos; 8] =
    [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];
/// The neighbours in the order in which wanderers draw or try them.
pub const CLOCKWISE: [Pos; 8] =
    [(-1, -1), (0, -1), (1, -1), (1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0)];
/// Neighbours of a ground tile: the bit a neighbour has for the tile, and the
/// bit the tile has for the neighbour.
pub const NEIGHBOURS: [(Pos, u8, u8); 4] =
    [((0, -1), 2, 1), ((0, 1), 1, 2), ((-1, 0), 8, 4), ((1, 0), 4, 8)];

/// The columns and rows the hero can get to.
pub const REACH: RangeInclusive<i32> = 2..=63;

pub fn in_reach((x, y): Pos) -> bool {
    REACH.contains(&x) && REACH.contains(&y)
}

/// A square of the map, column by column. Draws depend on this order.
pub fn square(side: RangeInclusive<i32>) -> impl Iterator<Item = Pos> {
    side.clone().flat_map(move |x| side.clone().map(move |y| (x, y)))
}

/// The places up to `distance` tiles away and the middle itself, column by column.
pub fn around((x, y): Pos, distance: i32) -> impl Iterator<Item = Pos> {
    square(-distance..=distance).map(move |(dx, dy)| (x + dx, y + dy))
}

/// One of up to five or ten troops. The original marks an empty place with
/// species 100, we use `None`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stack {
    pub species: u8,
    pub count: u16,
}
pub type Stacks = [Option<Stack>; 5];

#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct Castle {
    /// The gate.
    pub at: Pos,
    /// The number for `castle_name`.
    pub name: usize,
    pub owned: bool,
    pub stacks: Stacks,
    pub value: i32,
    /// A town has told the hero about the guard. Old saved games do not know it.
    #[serde(default)]
    pub reported: bool,
}

#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct Town {
    pub at: Pos,
    /// The number for `town_name`.
    pub name: usize,
    /// The scroll sold here.
    pub scroll: usize,
    pub workers: [u8; 4],
}

#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct Dwelling {
    pub at: Pos,
    pub species: u8,
    pub count: u16,
    /// The hero has seen who lives here, so the map may show it.
    #[serde(default)]
    pub visited: bool,
}

#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct WanderingArmy {
    /// `None` when the army has been beaten.
    pub at: Option<Pos>,
    pub stacks: Stacks,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Island {
    /// Column by column, as in the original.
    tiles: Vec<u8>,
    seen: Vec<bool>,
    pub castles: [Castle; 5],
    pub towns: [Town; 5],
    pub dwellings: [Dwelling; 8],
    /// The first five stand at castle gates.
    pub armies: [WanderingArmy; 21],
    pub tunnels: [Pos; 2],
    pub local_map: bool,
    /// Whether the next paper scroll is a chart of the next island.
    pub paper_chart: bool,
    /// Treasures and scrolls under armies and the black mage.
    #[serde(default)]
    covered: Vec<(Pos, u8)>,
}

impl Island {
    pub fn filled(tile: u8) -> Self {
        Island {
            tiles: vec![tile; SIZE * SIZE],
            seen: vec![false; SIZE * SIZE],
            castles: Default::default(),
            towns: Default::default(),
            dwellings: Default::default(),
            armies: Default::default(),
            tunnels: Default::default(),
            local_map: false,
            paper_chart: false,
            covered: vec![],
        }
    }
    pub fn inside((x, y): Pos) -> bool {
        (0..SIZE as i32).contains(&x) && (0..SIZE as i32).contains(&y)
    }
    fn index((x, y): Pos) -> usize {
        x as usize * SIZE + y as usize
    }
    /// Everything outside the map counts as open sea.
    pub fn tile(&self, p: Pos) -> u8 {
        if Self::inside(p) { self.tiles[Self::index(p)] } else { WATER + 15 }
    }
    pub fn set(&mut self, p: Pos, tile: u8) {
        if Self::inside(p) {
            self.tiles[Self::index(p)] = tile;
        }
    }
    /// A roamer steps onto a treasure or a scroll.
    pub fn cover(&mut self, p: Pos) {
        let tile = self.tile(p);
        if matches!(tile, TREASURE | SCROLL) {
            self.covered.push((p, tile));
        }
    }
    /// What shows up when a roamer is gone.
    pub fn uncover(&mut self, p: Pos) -> u8 {
        let found = self.covered.iter().position(|c| c.0 == p);
        found.map_or(GRASS, |n| self.covered.swap_remove(n).1)
    }
    pub fn is_seen(&self, p: Pos) -> bool {
        Self::inside(p) && self.seen[Self::index(p)]
    }
    pub fn forget(&mut self) {
        self.seen.fill(false);
    }
    pub fn reveal(&mut self, at: Pos, sight: i32) {
        for p in around(at, sight).filter(|&p| Self::inside(p)) {
            self.seen[Self::index(p)] = true;
        }
    }
    /// Ground tile of `base` joined to its neighbours of the same ground.
    pub fn joined(&self, base: u8, (x, y): Pos) -> u8 {
        NEIGHBOURS
            .iter()
            .filter(|(d, ..)| (base..base + 16).contains(&self.tile((x + d.0, y + d.1))))
            .fold(base, |tile, (_, _, ours)| tile + ours)
    }
    /// The first grass tile around, in the order of the original. Without any its
    /// loops run out below and right.
    pub fn grass_near(&self, at: Pos) -> Pos {
        around(at, 1).find(|&p| self.tile(p) == GRASS).unwrap_or((at.0 + 1, at.1 + 1))
    }
    pub fn army_at(&self, p: Pos) -> Option<usize> {
        self.armies.iter().position(|a| a.at == Some(p))
    }
}
