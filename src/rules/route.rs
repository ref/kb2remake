//! The way to a place chosen with the mouse. Not in the original, but the
//! steps cost the same moves as there.

use super::*;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Tiles a route may cross without visiting anything on the way but scrolls
/// and chests.
pub fn walkable(tile: u8) -> bool {
    matches!(tile, GRASS | ROAD | SCROLL | TREASURE | SAND..=47)
}

/// Moves needed to enter a tile. Visiting a place takes a move as well.
pub fn move_cost(tile: u8) -> i32 {
    match tile {
        SAND..=47 => 30,
        _ => 1,
    }
}

impl Game {
    /// The cheapest route over the known land, or over water on a ship. Empty
    /// when there is none.
    pub fn path(&self, goal: Pos, ignore_fog: bool) -> Vec<Pos> {
        let map = self.map();
        if !in_reach(goal) || goal == self.hero {
            return vec![];
        }
        let is_water = |p: Pos| (WATER..=63).contains(&map.tile(p));
        let sails = |p: Pos| self.aboard && (p == self.hero || is_water(p));
        let mut best = [[i32::MAX; SIZE]; SIZE];
        let mut from = [[self.hero; SIZE]; SIZE];
        best[self.hero.0 as usize][self.hero.1 as usize] = 0;
        // The counter keeps equal routes in search order: straight steps first.
        let mut count = 0;
        let mut queue = BinaryHeap::from([Reverse((0, count, self.hero))]);
        while let Some(Reverse((cost, _, p))) = queue.pop() {
            if p == goal {
                let mut path = vec![goal];
                let mut at = from[goal.0 as usize][goal.1 as usize];
                while at != self.hero {
                    path.push(at);
                    at = from[at.0 as usize][at.1 as usize];
                }
                path.reverse();
                return path;
            }
            if cost > best[p.0 as usize][p.1 as usize] {
                continue;
            }
            for d in DIRECTIONS {
                let q = (p.0 + d.0, p.1 + d.1);
                if !in_reach(q)
                    || !(ignore_fog || map.is_seen(q))
                    || is_water(q) && !sails(p)
                    || !(q == goal || is_water(q) || walkable(map.tile(q)))
                {
                    continue;
                }
                let total = cost + move_cost(map.tile(q));
                if total < best[q.0 as usize][q.1 as usize] {
                    best[q.0 as usize][q.1 as usize] = total;
                    from[q.0 as usize][q.1 as usize] = p;
                    count += 1;
                    queue.push(Reverse((total, count, q)));
                }
            }
        }
        vec![]
    }

    /// For every step of a route, whether the week ends on it.
    pub fn week_ends(&self, path: &[Pos]) -> Vec<bool> {
        let (mut extra, mut days) = (self.extra_days, self.days);
        path.iter()
            .map(|&p| {
                let cost = move_cost(self.tile(p));
                if extra > 0 && cost == 1 {
                    extra -= 1;
                    return false;
                }
                // Sand eats all the stopped time and one move more.
                days -= if extra > 0 { 1 } else { cost };
                extra = 0;
                let ended = days <= 0;
                if ended {
                    days = WEEK_DAYS;
                }
                ended
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::testing::{Script, run};
    use super::*;

    #[test]
    fn routes_are_made_of_valid_steps() {
        let mut found = 0;
        for seed in 0..20 {
            let game = Game::new(2, seed);
            for town in &game.map().towns {
                let mut at = game.hero;
                let path = game.path(town.at, true);
                found += !path.is_empty() as i32;
                for p in path {
                    assert!((p.0 - at.0).abs() <= 1 && (p.1 - at.1).abs() <= 1);
                    assert!(p == town.at || walkable(game.tile(p)));
                    at = p;
                }
            }
        }
        assert!(found > 20);
    }

    #[test]
    fn the_week_ends_where_the_route_says() {
        for (days, extra) in [(5, 0), (45, 0), (3, 4), (90, 2)] {
            let mut game = Game::new(1, 3);
            for x in 5..60 {
                for y in 5..60 {
                    game.set((x, y), if x % 4 == 0 { SAND } else { GRASS });
                }
            }
            (game.hero, game.days, game.extra_days) = ((10, 10), days, extra);
            game.enemy_grace = 99;
            let path = game.path((20, 14), true);
            let ends = game.week_ends(&path);
            for (p, end) in path.iter().zip(ends) {
                let weeks = game.weeks;
                let step = (p.0 - game.hero.0, p.1 - game.hero.1);
                run(game.act(&mut Script::default(), Action::Move(step)));
                assert_eq!(game.weeks < weeks, end);
            }
        }
    }
}
