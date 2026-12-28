//! Workers change the ground: they fell trees, cut mountains, build bridges.
//! `WorkersMenu` of WORKERS.INC.

use super::*;

/// What a kind of workers works on and what is left behind.
struct Job {
    kind: usize,
    ground: std::ops::Range<u8>,
    result: u8,
}

/// In the order of the menu.
const JOBS: [Job; 4] = [
    Job { kind: CARPENTERS, ground: SAND..FOREST, result: ROAD },
    Job { kind: WOODCUTTERS, ground: FOREST..MOUNTAIN, result: GRASS },
    Job { kind: DIGGERS, ground: GRASS..GRASS + 1, result: WATER },
    Job { kind: STONECUTTERS, ground: MOUNTAIN..MOUNTAIN + 16, result: GRASS },
];

impl Game {
    /// Gives true when a direction was chosen. The original then goes on as if
    /// the hero had stepped onto the place where he stands.
    pub async fn call_workers<U: Ui>(&mut self, ui: &mut U) -> bool {
        let mut window = Window::new(t!("workers.title"));
        for job in &JOBS {
            let (name, count) = (worker_name(job.kind), self.workers[job.kind]);
            window = window.choice(t!("common.name_and_count", name = name, count = count));
        }
        let Some(n) = ui.ask(self, window).await else { return false };
        let job = &JOBS[n];
        if self.workers[job.kind] == 0 {
            ui.notice(self, t!("workers.none")).await;
            return false;
        }
        let beside = SIDES.map(|(dx, dy)| (self.hero.0 + dx, self.hero.1 + dy));
        let suits = beside.map(|at| job.ground.contains(&self.tile(at)));
        let question = t!("workers.where", name = worker_name(job.kind));
        let Some(side) = ui.side(self, &question, suits).await else { return false };
        let at = beside[side];
        if job.ground.contains(&self.tile(at)) {
            self.change_ground(job, at);
            self.workers[job.kind] -= 1;
        }
        true
    }

    fn change_ground(&mut self, job: &Job, at: Pos) {
        // Only one mountain of the last island is remembered at a time.
        if self.island == ISLANDS - 1
            && job.ground.start == MOUNTAIN
            && self.session.regrowth.is_none()
        {
            self.session.regrowth = Some(at);
            self.session.regrowth_countdown = 6;
        }
        let mut result = job.result;
        for ((dx, dy), theirs, ours) in NEIGHBOURS {
            let p = (at.0 + dx, at.1 + dy);
            let tile = self.tile(p);
            if job.result == GRASS && job.ground.contains(&tile) {
                // As in the original, a tile without the bit changes its kind.
                self.set(p, tile.wrapping_sub(theirs));
            } else if job.result == WATER && (WATER..WATER + 16).contains(&tile) {
                result += ours;
                self.set(p, tile.wrapping_add(theirs));
            }
        }
        self.set(at, result);
    }
}

#[cfg(test)]
mod tests {
    use super::testing::{Script, meadow, run};
    use super::*;

    fn field(island: usize) -> Game {
        let mut game = Game::new(0, 4);
        game.island = island;
        meadow(&mut game, 20..=40);
        game.hero = (30, 30);
        game.workers = [2; 4];
        game
    }

    fn working(kind: &str, side: usize) -> Script {
        Script { sides: [side].into(), ..Script::keys(kind) }
    }

    #[test]
    fn a_cut_mountain_is_unjoined_and_remembered_on_the_last_island() {
        let mut game = field(ISLANDS - 1);
        game.set((31, 30), MOUNTAIN + 8);
        game.set((32, 30), MOUNTAIN + 4);
        assert!(run(game.call_workers(&mut working("4", 2))));
        assert_eq!((game.tile((31, 30)), game.tile((32, 30))), (GRASS, MOUNTAIN));
        assert_eq!(game.workers[STONECUTTERS], 1);
        assert_eq!(game.session.regrowth, Some((31, 30)));
        assert_eq!(game.session.regrowth_countdown, 6);
    }

    #[test]
    fn diggers_join_the_new_water_to_the_old() {
        let mut game = field(0);
        game.set((30, 28), WATER);
        assert!(run(game.call_workers(&mut working("3", 0))));
        assert_eq!(game.tile((30, 29)), WATER + 1);
        assert_eq!(game.tile((30, 28)), WATER + 2);
        assert_eq!(game.workers[DIGGERS], 1);
    }

    #[test]
    fn a_wrong_place_costs_nothing_and_no_workers_give_no_direction() {
        let mut game = field(0);
        assert!(run(game.call_workers(&mut working("1", 1))));
        assert_eq!(game.workers, [2; 4]);
        game.workers = [0; 4];
        assert!(!run(game.call_workers(&mut working("1", 1))));
    }
}
