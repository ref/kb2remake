//! The black mage (`BlackMage` of KBEVENTS.PAS).

use super::*;

const MISCHIEF: [&str; 12] = [
    "mage.magic",
    "mage.continent",
    "mage.place",
    "mage.workers",
    "mage.gold",
    "mage.leadership",
    "mage.ship",
    "mage.map",
    "mage.memory",
    "mage.time",
    "mage.scrolls",
    "mage.army",
];

impl Game {
    pub async fn visit_mage<U: Ui>(&mut self, ui: &mut U) {
        let event = self.rng.next(119) as usize / 10;
        match event {
            0 => self.magic = self.magic.saturating_sub(1),
            1 => {
                let island = self.rng.next(ISLANDS as i32) as usize;
                self.enter_island(island);
                self.hero = self.random_grass(island);
            }
            2 => self.hero = self.random_grass(self.island),
            3 => self.workers = [0; 4],
            4 => self.gold = 0,
            5 => self.leadership = self.rng.next(self.leadership.min(65535)),
            6 => {
                if self.ship_owned {
                    self.abandon_ship();
                }
            }
            7 => self.map_mut().local_map = false,
            8 => self.forget_discovery(),
            9 => {
                let lost = self.rng.next(11);
                self.extra_days = 0;
                self.weeks = if lost < self.weeks { self.weeks - lost } else { 1 };
            }
            10 => self.scrolls = [0; SCROLLS],
            _ => {
                self.army = [None; ARMY_SLOTS];
                self.army_ready = false;
            }
        }
        let window = Window::new(t!("mage.title"))
            .scene(Scene::Mage)
            .line(t!(MISCHIEF[event]));
        ui.tell(self, window).await;
        self.dismiss_mage();
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::{Script, run};
    use super::*;

    #[test]
    fn every_mischief_happens() {
        let mut seen = std::collections::BTreeSet::new();
        for seed in 0..200 {
            let mut game = Game::new(0, 2);
            game.rng = Rng::new(seed);
            let mut ui = Script::default();
            run(game.visit_mage(&mut ui));
            assert_eq!(game.tile(game.mage.at), MAGE);
            assert!(game.weeks >= 1);
            seen.insert(ui.seen[0].lines[0].clone());
        }
        assert_eq!(seen.len(), MISCHIEF.len());
    }
}
