//! Numbers and names of the game, from KBTABLES.PAS. Islands, castles and
//! towns are counted from 0 here and from 1 in the original.

use crate::lang::nth;
use serde::{Deserialize, Serialize};

pub const ISLANDS: usize = 5;

/// IslandFactors and IslandIncomeFactors: the two tables are equal.
pub const ISLAND_FACTORS: [i32; ISLANDS] = [50, 100, 150, 200, 500];
pub const TREASURE_GOLD_BASES: [i32; ISLANDS] = [5, 25, 50, 75, 200];
pub const SHIP_PRICE: i32 = 500;
pub const SPECIES_BASES: [i32; ISLANDS] = [0, 5, 10, 12, 15];
/// The last species that can be summoned on an island.
pub const SUMMONING_LIMITS: [u8; ISLANDS] = [9, 14, 19, 24, 24];

/// Species below this are ordinary, the five from here on are mutants.
pub const FIRST_MUTANT: u8 = 25;

pub const DWELLING_CAPACITIES: [u16; 25] = [
    1000, 400, 500, 500, 500, 200, 200, 200, 200, 200, 100, 100, 100, 100, 100, 30, 50, 50, 50,
    70, 30, 50, 30, 30, 30,
];

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Creature {
    /// For mutants the low byte is weeks to live, the high byte is the species
    /// whose body they took. The original uses the whole number as a price in
    /// several places, and so do we.
    pub price: u16,
    pub movement: u8,
    /// Bits 0-4 shots, bits 5-6 retaliations, bit 7 flying.
    pub flags: u8,
    /// Hit points of one creature; also the leadership it needs.
    pub defense: u16,
    pub attack: u16,
}

impl Creature {
    pub fn shots(&self) -> u8 {
        self.flags & 31
    }
    pub fn retaliations(&self) -> u8 {
        self.flags >> 5 & 3
    }
    pub fn can_fly(&self) -> bool {
        self.flags >= 128
    }
    pub fn weeks_left(&self) -> u8 {
        self.price as u8
    }
    pub fn appearance(&self) -> u8 {
        (self.price >> 8) as u8
    }
}

const fn c(price: u16, movement: u8, flags: u8, defense: u16, attack: u16) -> Creature {
    Creature { price, movement, flags, defense, attack }
}

pub const CREATURES: [Creature; 25] = [
    c(50, 1, 32, 2, 1),
    c(100, 1, 160, 8, 3),
    c(60, 2, 42, 5, 1),
    c(85, 2, 64, 8, 2),
    c(75, 3, 32, 7, 2),
    c(200, 2, 52, 18, 6),
    c(300, 1, 32, 25, 8),
    c(250, 1, 64, 22, 6),
    c(200, 2, 32, 20, 6),
    c(200, 1, 32, 20, 6),
    c(500, 3, 37, 60, 22),
    c(800, 4, 32, 70, 22),
    c(600, 3, 32, 70, 15),
    c(700, 2, 32, 60, 30),
    c(1000, 1, 96, 100, 25),
    c(1500, 1, 32, 70, 65),
    c(2000, 1, 64, 130, 50),
    c(2000, 1, 192, 110, 40),
    c(3000, 2, 40, 120, 45),
    c(3000, 1, 64, 150, 55),
    c(5000, 3, 74, 400, 200),
    c(5000, 2, 64, 450, 200),
    c(7000, 1, 192, 500, 200),
    c(10000, 1, 224, 1000, 250),
    c(8000, 2, 64, 600, 400),
];
pub const NEW_MUTANT: Creature = c(10, 1, 64, 10, 10);

/// The names are texts of `lang`, in the order of the tables here.
macro_rules! names {
    ($($name:ident: $list:expr),+ $(,)?) => {
        $(pub fn $name(n: usize) -> &'static str { $list(n) })+
    };
}
names! {
    island_name: |n| nth("islands", n),
    level_name: |n| nth("levels", n),
    ruler_name: |n| nth("rulers", n),
    worker_name: |n| nth("worker_kinds", n),
    castle_name: |n| nth("castles", n),
    town_name: |n| nth("towns", n),
    scroll_name: |n| nth("scrolls", n),
    wizard_offer: |n| nth("wizard_offers", n),
    spell_color: |n| nth("spell_colors", n),
    spell_effect: |n| nth("spell_effects", n),
    goods_name: |n| nth("goods", n),
}

pub fn creature_name(species: u8) -> &'static str {
    nth("creatures", species as usize)
}

/// Order of workers everywhere in the game.
pub const CARPENTERS: usize = 0;
pub const WOODCUTTERS: usize = 1;
pub const STONECUTTERS: usize = 2;
pub const DIGGERS: usize = 3;

/// By island and town.
pub const WORKER_CAPACITIES: [[[u8; 4]; 5]; ISLANDS] = [
    [[2, 3, 1, 2], [2, 3, 0, 1], [0, 2, 1, 2], [1, 1, 3, 1], [2, 1, 1, 1]],
    [[4, 2, 0, 0], [5, 1, 0, 0], [4, 2, 0, 4], [3, 1, 0, 0], [3, 2, 0, 2]],
    [[1, 4, 0, 3], [2, 4, 0, 3], [0, 5, 2, 2], [2, 5, 2, 1], [2, 3, 0, 5]],
    [[0, 2, 5, 1], [1, 1, 4, 0], [1, 3, 3, 1], [0, 3, 7, 0], [1, 0, 5, 0]],
    [[1, 0, 5, 1], [1, 1, 5, 0], [1, 0, 4, 2], [2, 0, 7, 3], [0, 1, 5, 0]],
];

/// Scrolls 0-6 are for travelling, 7-13 for battle.
pub const SCROLLS: usize = 14;
pub const SCROLL_PRICES: [i32; SCROLLS] =
    [500, 2000, 1500, 1000, 5000, 1500, 2000, 500, 2000, 3000, 500, 1000, 5000, 3000];
/// What towns teach: `SCROLL_CHOICE_ORDER[Random(SCROLL_CHOICE_BOUNDS[island]) / 10]`.
pub const SCROLL_CHOICE_ORDER: [usize; SCROLLS] = [1, 2, 10, 0, 5, 7, 11, 13, 3, 8, 12, 4, 6, 9];
pub const SCROLL_CHOICE_BOUNDS: [i32; ISLANDS] = [59, 79, 109, 139, 139];

/// Prices of the sixth offer of the wizard.
pub const WIZARD_OFFERS: [i32; 6] = [100_000, 500_000, 200_000, 200_000, 400_000, 100_000];

pub const SPELLS: usize = 8;
pub const RITUAL_COSTS: [u8; SPELLS] = [15, 7, 10, 10, 8, 11, 13, 0];

pub const GOODS: usize = 7;
pub const GOODS_BASE_PRICES: [i32; GOODS] = [100, 150, 200, 150, 300, 400, 500];
pub const GOODS_VARIATIONS: [[i32; GOODS]; ISLANDS] = [
    [20, 25, 30, 25, 40, 50, 60],
    [30, 35, 40, 35, 50, 60, 70],
    [40, 45, 50, 45, 60, 70, 80],
    [50, 55, 60, 55, 70, 80, 90],
    [60, 65, 70, 65, 80, 90, 100],
];

/// The object tile that shows the relic of an island. The first has none.
pub const RELIC_TILES: [u8; ISLANDS] = [0, 26, 25, 24, 27];

/// World generation, by level and island.
pub const GRASS_ATTEMPTS: [[u32; ISLANDS]; 4] =
    [[0, 3000, 1500, 1000, 1000], [0, 2500, 1000, 1000, 1000], [0, 2500, 1000, 700, 1000], [0, 2500, 800, 700, 1000]];
pub const RIVER_BUDGETS: [[i32; ISLANDS]; 4] =
    [[1000, 1500, 1200, 1000, 200], [1000, 1500, 1000, 800, 200], [1000, 2000, 800, 500, 100], [1000, 2000, 800, 500, 100]];
pub const FOREST_ATTEMPTS: [[u32; ISLANDS]; 4] =
    [[2000, 1000, 0, 500, 200], [2500, 1000, 0, 1000, 200], [3000, 1500, 0, 1000, 200], [3000, 1500, 0, 1000, 200]];
pub const MOUNTAIN_ATTEMPTS: [[u32; ISLANDS]; 4] =
    [[1000, 500, 600, 0, 0], [1000, 500, 800, 0, 0], [2000, 1000, 800, 0, 0], [2500, 1000, 800, 0, 0]];
pub const SAND_ATTEMPTS: [[u32; ISLANDS]; 4] =
    [[600, 100, 200, 300, 0], [1000, 500, 800, 500, 0], [300, 500, 500, 700, 0], [300, 500, 500, 700, 0]];
pub const ARMY_BUDGETS: [[u16; ISLANDS]; 4] =
    [[300, 1000, 1500, 5000, 10000], [500, 1200, 2000, 5000, 15000], [1000, 2000, 5000, 10000, 50000], [1000, 2000, 5000, 10000, 65000]];
pub const GUARDIAN_DRAGONS: [u16; 4] = [2, 5, 7, 10];
pub const WEEK_LIMITS: [i32; 4] = [600, 400, 300, 200];
