//! Good places: for a hero without an army, and for dwellings and tunnels that
//! something else has covered. In 1993 castles and towns
//! are placed over them, and a creature of such a dwelling can never be hired.

use super::route::walkable;
use super::*;

/// Dwellings of weaker creatures stand open from the start.
const FIRST_HIDDEN: u8 = 10;

pub(super) fn is_building(tile: u8) -> bool {
    matches!(tile, CASTLE_LEFT | CASTLE_GATE | CASTLE_RIGHT | OWN_CASTLE_GATE | TOWN)
}
fn right_of((x, y): Pos) -> Pos {
    (x + 1, y)
}

impl Island {
    fn is_before_a_gate(&self, (x, y): Pos) -> bool {
        self.castles.iter().any(|c| c.at == (x, y - 1))
    }

    /// Whether a dwelling can never be entered where it is.
    pub fn is_dwelling_lost(&self, n: usize) -> bool {
        let Dwelling { at, species, .. } = self.dwellings[n];
        let tile = self.tile(at);
        is_building(tile)
            || matches!(tile, STONE | UNDERGROUND)
            || species < FIRST_HIDDEN && tile != DWELLING
            || self.is_before_a_gate(at)
            || self.dwellings[..n].iter().any(|d| d.at == at)
    }

    /// Whether a tunnel has no entrance or leads into a wall.
    pub fn is_tunnel_lost(&self, n: usize) -> bool {
        let (at, exit) = (self.tunnels[n], right_of(self.tunnels[n]));
        self.tile(at) != UNDERGROUND
            || is_building(self.tile(exit))
            || self.is_before_a_gate(exit)
            || self.tunnels[..n].contains(&at)
    }

    /// Grass where a dwelling or a tunnel may be put.
    fn free_places(&self, hero: Pos) -> Vec<Pos> {
        let taken = |p: Pos| {
            p == hero
                || self.is_before_a_gate(p)
                || self.dwellings.iter().any(|d| d.at == p)
                || self.tunnels.iter().any(|&t| t == p || right_of(t) == p)
        };
        square(5..=59).filter(|&p| self.tile(p) == GRASS && !taken(p)).collect()
    }
}

impl Game {
    /// Gives every lost dwelling and tunnel another place, by the rules of this game.
    pub fn clear_places(&mut self) {
        if !self.setup.rules.clear_places {
            return;
        }
        for island in 0..ISLANDS {
            let hero = if island == self.island { self.hero } else { (0, 0) };
            for n in 0..self.islands[island].dwellings.len() {
                let map = &self.islands[island];
                let Dwelling { at, species, .. } = map.dwellings[n];
                if !map.is_dwelling_lost(n) {
                    continue;
                }
                let open = species < FIRST_HIDDEN;
                // An open one under mere grass only has to appear.
                let elsewhere = !open
                    || map.tile(at) != GRASS
                    || map.is_before_a_gate(at)
                    || map.dwellings[..n].iter().any(|d| d.at == at);
                let mut to = at;
                if elsewhere {
                    let mut places = map.free_places(hero);
                    places.retain(|&(x, y)| {
                        DIRECTIONS.iter().any(|(dx, dy)| walkable(map.tile((x + dx, y + dy))))
                    });
                    let Some(place) = self.pick(&places) else { continue };
                    to = place;
                }
                let map = &mut self.islands[island];
                map.dwellings[n].at = to;
                map.dwellings[n].visited &= !elsewhere;
                if open {
                    map.set(to, DWELLING);
                }
            }
            for n in 0..2 {
                let map = &self.islands[island];
                if !map.is_tunnel_lost(n) {
                    continue;
                }
                let mut places = map.free_places(hero);
                let all = places.clone();
                places.retain(|&p| all.contains(&right_of(p)));
                let Some(to) = self.pick(&places) else { continue };
                let map = &mut self.islands[island];
                let from = map.tunnels[n];
                if map.tile(from) == UNDERGROUND && map.tunnels[1 - n] != from {
                    map.set(from, GRASS);
                }
                map.tunnels[n] = to;
                map.set(to, UNDERGROUND);
            }
        }
    }

    pub(super) fn pick(&mut self, places: &[Pos]) -> Option<Pos> {
        if places.is_empty() {
            return None;
        }
        Some(places[self.rng.next(places.len() as i32) as usize])
    }

    /// Where a beaten hero wakes up. If the rules ask for a safe place and there is
    /// none, it is any grass, as in 1993.
    pub(super) fn landing_place(&mut self) -> Pos {
        if self.setup.rules.safe_landing {
            let places = self.safe_places();
            if let Some(place) = self.pick(&places) {
                return place;
            }
        }
        self.random_grass(self.island)
    }

    /// The land of this island from which one can walk to one of the goals.
    fn open_land(&self, goals: &[u8]) -> [[bool; SIZE]; SIZE] {
        let map = self.map();
        // Found from the goals outwards.
        let mut open = [[false; SIZE]; SIZE];
        let mut edge: Vec<Pos> =
            square(REACH).filter(|&p| goals.contains(&map.tile(p))).collect();
        while let Some(p) = edge.pop() {
            for d in DIRECTIONS {
                let q = (p.0 + d.0, p.1 + d.1);
                if in_reach(q) && !open[q.0 as usize][q.1 as usize] && walkable(map.tile(q)) {
                    open[q.0 as usize][q.1 as usize] = true;
                    edge.push(q);
                }
            }
        }
        open
    }

    /// Whether the hero can walk to a town, without workers.
    pub(super) fn can_walk_to_a_town(&self) -> bool {
        // The own tile may be one that nobody can walk onto, so the steps count.
        let open = self.open_land(&[TOWN]);
        DIRECTIONS.iter().any(|d| {
            let p = (self.hero.0 + d.0, self.hero.1 + d.1);
            open[p.0 as usize][p.1 as usize] || self.tile(p) == TOWN
        })
    }

    /// The grass of this island with a way to a town or a dwelling and nobody
    /// near who would chase the hero. By the later rule to a town, if there is any.
    pub(super) fn safe_places(&self) -> Vec<Pos> {
        if self.setup.rules.town_in_reach {
            let places = self.safe_places_near(&[TOWN]);
            if !places.is_empty() {
                return places;
            }
        }
        self.safe_places_near(&[TOWN, DWELLING])
    }

    fn safe_places_near(&self, goals: &[u8]) -> Vec<Pos> {
        let map = self.map();
        let open = self.open_land(goals);
        let chased =
            |p: Pos| around(p, roamers::NOTICE_RADIUS).any(|q| matches!(map.tile(q), ARMY | MAGE));
        square(REACH)
            .filter(|&p| map.tile(p) == GRASS && open[p.0 as usize][p.1 as usize] && !chased(p))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::super::setup::RuleSet;
    use super::*;

    const WITHOUT: Setup = Setup { rules: RuleSet { clear_places: false, ..RuleSet::MODERN } };

    fn lost(game: &Game) -> (usize, usize) {
        let count = |test: fn(&Island, usize) -> bool, n: usize| {
            game.islands.iter().map(|i| (0..n).filter(|&k| test(i, k)).count()).sum()
        };
        (count(Island::is_dwelling_lost, 8), count(Island::is_tunnel_lost, 2))
    }

    #[test]
    fn a_new_world_loses_no_dwelling_and_no_tunnel() {
        let (mut dwellings, mut tunnels, mut worlds) = (0, 0, 0);
        for level in 0..4 {
            for seed in 0..60 {
                let old = Game::with_setup(level, seed, WITHOUT);
                let new = Game::with_setup(level, seed, Setup::MODERN);
                let (d, t) = lost(&old);
                (dwellings, tunnels, worlds) = (dwellings + d, tunnels + t, worlds + (d + t > 0) as u32);
                assert_eq!(lost(&new), (0, 0), "level {level}, seed {seed}");
                if (d, t) == (0, 0) {
                    assert_eq!(old.islands_text(), new.islands_text());
                }
                // Only the places change, not who lives there.
                for (a, b) in old.islands.iter().zip(&new.islands) {
                    let who = |i: &Island| i.dwellings.clone().map(|d| (d.species, d.count));
                    assert_eq!(who(a), who(b));
                }
            }
        }
        println!("of 240 worlds {worlds} had losses: {dwellings} dwellings, {tunnels} tunnels");
        assert!(dwellings > 0 && tunnels > 0);
    }

    #[test]
    fn strong_magic_opens_every_dwelling() {
        for seed in 0..60 {
            let mut game = Game::with_setup(seed as usize % 4, seed, Setup::MODERN);
            game.magic = 11;
            game.refresh_dwellings();
            for island in &game.islands {
                assert!(island.dwellings.iter().all(|d| island.tile(d.at) == DWELLING));
                assert!(island.tunnels.iter().all(|&t| island.tile(t) == UNDERGROUND));
            }
        }
    }

    #[test]
    fn a_saved_game_is_repaired_once_and_only_by_its_rules() {
        for seed in 0..30 {
            let mut game = Game::with_setup(0, seed, WITHOUT);
            let before = lost(&game);
            assert_eq!(lost(&Game::load(&game.save(), 1).unwrap()), before);
            game.setup = Setup::MODERN;
            let repaired = Game::load(&game.save(), 1).unwrap();
            assert_eq!(lost(&repaired), (0, 0));
            let again = Game::load(&repaired.save(), 2).unwrap();
            for (a, b) in repaired.islands.iter().zip(&again.islands) {
                assert_eq!(a.tunnels, b.tunnels);
                assert_eq!(a.dwellings.clone().map(|d| d.at), b.dwellings.clone().map(|d| d.at));
            }
        }
    }

    #[test]
    fn a_hidden_dwelling_changed_to_weak_creatures_appears() {
        let mut seen = 0;
        // Weaker creatures move in only without the rule against it.
        let rules = RuleSet { no_weaker_dwellings: false, ..RuleSet::MODERN };
        for seed in 0..40 {
            let mut game = Game::with_setup(0, seed, Setup { rules });
            game.magic = 2;
            game.transmute_dwellings(4);
            let map = &game.islands[4];
            for d in map.dwellings.iter().filter(|d| d.species < FIRST_HIDDEN) {
                assert_eq!(map.tile(d.at), DWELLING);
                seen += 1;
            }
        }
        assert!(seen > 0);
    }

    impl Game {
        fn islands_text(&self) -> String {
            serde_json::to_string(&self.islands).unwrap()
        }
    }
}
