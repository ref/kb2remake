//! World generation, ported from KBWORLD.PAS and WORLDGEN.INC.

use super::island::*;
use super::rng::Rng;
use super::tables::*;

const ISLAND_BASE: [u8; ISLANDS] = [GRASS, WATER, FOREST, MOUNTAIN, MOUNTAIN];
const DESERT_RIM: i32 = 10;

/// `(island, slot)` of a castle or a town.
pub type Place = (usize, usize);

pub struct World {
    pub islands: Vec<Island>,
    /// Castles to take, in the order of contracts: always sorted by name.
    pub contracts: [[Option<Place>; 5]; ISLANDS],
}

fn is_ground(tile: u8) -> bool {
    matches!(tile, GRASS | SAND | FOREST | MOUNTAIN)
}

/// Names are handed out without repeats.
struct Names([bool; 28]);

impl Names {
    fn draw(&mut self, rng: &mut Rng) -> usize {
        loop {
            let n = rng.next(279) as usize / 10;
            if !self.0[n] {
                self.0[n] = true;
                return n;
            }
        }
    }
}

struct Generator<'a> {
    rng: &'a mut Rng,
    map: Island,
    n: usize,
    level: usize,
}

/// A creature that can be met on an island: `island` is a step of difficulty.
pub fn random_species(rng: &mut Rng, island: usize) -> u8 {
    let species = SPECIES_BASES[island] + rng.next(148) / 10;
    (if species > SPECIES_BASES[island] + 9 { species - 5 } else { species }) as u8
}

impl Generator<'_> {
    fn anywhere(&mut self) -> Pos {
        (self.rng.next(65), self.rng.next(65))
    }
    fn inland(&mut self) -> Pos {
        (self.rng.next(55) + 5, self.rng.next(55) + 5)
    }
    fn scatter(&mut self, attempts: u32, tile: u8) {
        for _ in 0..attempts {
            let p = self.anywhere();
            self.map.set(p, tile);
        }
    }
    fn desert_rim(&mut self) {
        for x in 5..=60 {
            for y in 5..=60 {
                let depth = (x.min(65 - x)).min(y.min(65 - y));
                if depth == 5 {
                    self.map.set((x, y), GRASS);
                } else if depth <= DESERT_RIM {
                    self.map.set((x, y), SAND);
                }
            }
        }
    }
    fn river(&mut self) {
        let (mut x, mut y) = match self.rng.next(50) {
            0..=11 => (5, self.rng.next(65)),
            12..=24 => (self.rng.next(65), 65),
            25..=36 => (65, self.rng.next(65)),
            _ => (self.rng.next(65), 5),
        };
        let mut alternate = true;
        let mut budget = RIVER_BUDGETS[self.level][self.n];
        while budget > 2 {
            let (tx, ty) = loop {
                let (tx, ty) = self.anywhere();
                if (tx - x).abs() <= 15 && (ty - y).abs() <= 15 {
                    break (tx, ty);
                }
            };
            let (diag_x, diag_y) =
                (if tx < x { -1 } else { 1 }, if ty < y { -1 } else { 1 });
            let (mut major, mut minor) = ((tx - x).abs(), (ty - y).abs());
            let (mut step_x, mut step_y) = (diag_x, diag_y);
            if major < minor {
                std::mem::swap(&mut major, &mut minor);
                step_x = 0;
            } else {
                step_y = 0;
            }
            let straight = minor * 2;
            let mut error = straight - major;
            let diagonal = error - major;
            major += 1;
            while budget > 2 && major > 0 {
                x = x.clamp(5, 64);
                y = y.clamp(5, 64);
                for p in [(x, y), (x + 1, y), (x, y + 1)] {
                    self.map.set(p, WATER);
                }
                if error < 0 {
                    x += step_x;
                    y += step_y;
                    error += straight;
                } else {
                    if alternate {
                        x += diag_x;
                    } else {
                        y += diag_y;
                        error += diagonal;
                    }
                    alternate = !alternate;
                }
                budget -= 3;
                major -= 1;
            }
            (x, y) = (tx, ty);
        }
    }
    fn sea(&mut self) {
        for x in 0..SIZE as i32 {
            for y in 0..SIZE as i32 {
                if !(5..=60).contains(&x) || !(5..=60).contains(&y) {
                    self.map.set((x, y), WATER);
                }
            }
        }
    }
    /// Armies and tunnels: rock only on the last island, any land elsewhere.
    fn land(&mut self) -> Pos {
        loop {
            let p = self.anywhere();
            let tile = self.map.tile(p);
            if if self.n == 4 { tile == MOUNTAIN } else { tile != WATER } {
                return p;
            }
        }
    }
    /// Stones and dwellings may stand anywhere, even on water or on top of
    /// another object.
    fn site(&mut self) -> Pos {
        loop {
            let p = self.inland();
            if self.n != 4 || matches!(self.map.tile(p), GRASS | MOUNTAIN) {
                return p;
            }
        }
    }
    fn free_site(&mut self) -> Pos {
        loop {
            let p = self.inland();
            let tile = self.map.tile(p);
            if is_ground(tile) || tile == WATER {
                return p;
            }
        }
    }
    fn stones(&mut self) {
        for _ in 0..6 {
            let p = self.site();
            self.map.set(p, STONE);
        }
    }
    fn armies(&mut self) {
        for number in 0..21 {
            let p = self.land();
            // The first five are moved to castle gates later.
            if number > 4 {
                self.map.set(p, ARMY);
                self.map.armies[number].at = Some(p);
            }
            let strength = self.rng.next(ARMY_BUDGETS[self.level][self.n] as i32) as u16 + 10;
            for slot in 0..3 {
                let species = random_species(self.rng, self.n);
                let count = strength / CREATURES[species as usize].defense;
                if count > 2 {
                    self.map.armies[number].stacks[slot] = Some(Stack { species, count });
                }
            }
        }
    }
    fn treasures(&mut self) {
        for _ in 0..30 {
            let p = self.free_site();
            self.map.set(p, TREASURE);
        }
    }
    fn tunnels(&mut self) {
        for i in 0..2 {
            let p = self.land();
            self.map.set(p, UNDERGROUND);
            self.map.set((p.0 + 1, p.1), GRASS);
            self.map.tunnels[i] = p;
        }
    }
    fn dwellings(&mut self) {
        for i in 0..8 {
            let at = self.site();
            let species = random_species(self.rng, self.n);
            // Dwellings of stronger creatures stay hidden until magic grows.
            self.map.set(at, if species < 10 { DWELLING } else { GRASS });
            let count = DWELLING_CAPACITIES[species as usize];
            self.map.dwellings[i] = Dwelling { at, species, count, visited: false };
        }
    }
    fn towns(&mut self, names: &mut Names) {
        for number in 0..5 {
            let (x, y) = loop {
                let (mut x, mut y) = self.anywhere();
                if self.map.tile((x, y)) != WATER {
                    continue;
                }
                // Sail diagonally until the first shore.
                let (mut dx, mut dy) = (1, 1);
                while self.map.tile((x, y)) == WATER {
                    x += dx;
                    y += dy;
                    if x < 5 { x = 5; dx = 1 }
                    if x > 60 { x = 60; dx = -1 }
                    if y > 60 { y = 60; dy = -1 }
                    if y < 5 { y = 5; dy = 1 }
                }
                if is_ground(self.map.tile((x, y))) {
                    break (x, y);
                }
            };
            self.map.set((x, y), TOWN);
            for (dx, dy) in DIRECTIONS {
                if self.map.tile((x + dx, y + dy)) > WATER {
                    self.map.set((x + dx, y + dy), GRASS);
                }
            }
            let offer = self.rng.next(SCROLL_CHOICE_BOUNDS[self.n]) as usize / 10;
            self.map.towns[number] = Town {
                at: (x, y),
                scroll: SCROLL_CHOICE_ORDER[offer],
                name: names.draw(self.rng),
                workers: WORKER_CAPACITIES[self.n][number],
            };
        }
    }
    fn castles(&mut self, names: &mut Names) {
        for number in 0..5 {
            let at = loop {
                let (x, y) = self.anywhere();
                let wet =
                    [x - 1, x, x + 1].iter().any(|&x| self.map.tile((x, y)) == WATER);
                let crowded = self.map.castles[..number]
                    .iter()
                    .any(|c| (c.at.0 - x).abs() < 5 && (c.at.1 - y).abs() < 5);
                if !wet && !crowded && is_ground(self.map.tile((x, y))) {
                    break (x, y);
                }
            };
            self.map.set(at, CASTLE_GATE);
            self.map.castles[number].at = at;
        }
        for number in 0..5 {
            let (x, y) = self.map.castles[number].at;
            self.map.castles[number].name = names.draw(self.rng);
            self.map.set((x, y + 1), ARMY);
            self.map.armies[number].at = Some((x, y + 1));
            for side in [x - 1, x + 1] {
                if self.map.tile((side, y + 1)) != WATER {
                    self.map.set((side, y + 1), GRASS);
                }
            }
            self.map.set((x - 1, y), CASTLE_LEFT);
            self.map.set((x + 1, y), CASTLE_RIGHT);
            for slot in 0..5 {
                let mut stack = self.garrison(number, slot);
                if number == 0 {
                    stack.count = stack.count.wrapping_mul(2);
                }
                let price = CREATURES[stack.species as usize].price as i32;
                self.map.castles[number].value += price * stack.count as i32;
                self.map.castles[number].stacks[slot] = Some(stack);
            }
        }
    }
    fn garrison(&mut self, castle: usize, slot: usize) -> Stack {
        let budget = ARMY_BUDGETS[self.level][self.n];
        loop {
            // On the last island of the hardest levels this overflows 16 bits,
            // which makes some garrisons weaker, as in the original.
            let strength = (self.rng.next(budget as i32) as u16).wrapping_add(budget);
            if castle == 0 && slot == 0 {
                let count = (self.n as u16 + 1) * GUARDIAN_DRAGONS[self.level];
                return Stack { species: 23, count };
            }
            let mut species = self.rng.next(24) as u8;
            if self.n >= 2 {
                species = species.min(19) + 5;
            }
            let count = strength / CREATURES[species as usize].defense;
            if count >= 2 {
                return Stack { species, count };
            }
        }
    }
    fn paper_scrolls(&mut self) {
        for _ in 0..2 {
            let p = if self.n == 4 { self.land() } else { self.free_site() };
            self.map.set(p, SCROLL);
        }
    }
    fn outer_frame(&mut self) {
        let last = SIZE as i32 - 1;
        for i in 0..=last {
            for p in [(i, 0), (i, last), (0, i), (last, i)] {
                self.map.set(p, WATER + 15);
            }
        }
    }
    /// Picks one of 16 pictures by which neighbours share the same terrain.
    fn frame(&mut self, base: u8, remove_isolated: bool) {
        for x in 1..=64 {
            for y in 1..=64 {
                if self.map.tile((x, y)) == base {
                    let tile = self.map.joined(base, (x, y));
                    let isolated = remove_isolated && tile == base;
                    self.map.set((x, y), if isolated { GRASS } else { tile });
                }
            }
        }
    }
}

fn generate_island(rng: &mut Rng, level: usize, n: usize, castles: &mut Names, towns: &mut Names) -> Island {
    let mut g = Generator { rng, map: Island::filled(ISLAND_BASE[n]), n, level };
    g.scatter(GRASS_ATTEMPTS[level][n], GRASS);
    g.scatter(FOREST_ATTEMPTS[level][n], FOREST);
    g.scatter(MOUNTAIN_ATTEMPTS[level][n], MOUNTAIN);
    if n == 4 {
        g.desert_rim();
    } else {
        g.scatter(SAND_ATTEMPTS[level][n], SAND);
    }
    g.river();
    g.sea();
    g.stones();
    g.armies();
    g.treasures();
    g.tunnels();
    g.dwellings();
    g.towns(towns);
    g.castles(castles);
    g.paper_scrolls();
    g.outer_frame();
    g.frame(WATER, false);
    g.frame(SAND, true);
    // On the harder levels lone trees and rocks of the last islands stay.
    g.frame(FOREST, level < 2 || n != 3);
    g.frame(MOUNTAIN, level < 2 || n < 3);
    g.map
}

pub fn generate(rng: &mut Rng, level: usize) -> World {
    let (mut castles, mut towns) = (Names([false; 28]), Names([false; 28]));
    let islands: Vec<Island> =
        (0..ISLANDS).map(|n| generate_island(rng, level, n, &mut castles, &mut towns)).collect();
    let mut places: Vec<Place> =
        (0..ISLANDS).flat_map(|i| (0..5).map(move |slot| (i, slot))).collect();
    places.sort_by_key(|&(i, slot)| islands[i].castles[slot].name);
    let mut contracts = [[None; 5]; ISLANDS];
    for (n, place) in places.into_iter().enumerate() {
        contracts[n / 5][n % 5] = Some(place);
    }
    World { islands, contracts }
}
