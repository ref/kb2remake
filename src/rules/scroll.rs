//! Paper scrolls lying on the ground (SCROLL.INC).

use super::*;

/// What scrolls 1..=14 say; scroll 0 shows the contract castles instead.
const NARRATIVES: [&str; 14] = [
    "scroll.wizard",
    "scroll.smaller_army",
    "scroll.skill",
    "scroll.ship",
    "scroll.erased",
    "scroll.memory",
    "scroll.gold_lost",
    "scroll.gold_doubled",
    "scroll.another_place",
    "scroll.town_workers",
    "scroll.workers_lost",
    "scroll.leadership",
    "scroll.big_ears",
    "scroll.lords_paper",
];

impl Game {
    /// `PaperScrollVisit`: a chart of the next island and a random event take
    /// turns on every island but the last.
    pub async fn visit_scroll<U: Ui>(&mut self, ui: &mut U, at: Pos) {
        self.land(at);
        self.set(at, GRASS);
        let window = Window::new(t!("scroll.title")).scene(Scene::Scroll);
        if self.map().paper_chart && self.island < ISLANDS - 1 {
            let next = self.island + 1;
            self.unlocked_islands = self.unlocked_islands.max(next + 1);
            let window = window.line(t!("scroll.map", name = island_name(next)));
            ui.tell(self, window).await;
        } else {
            self.paper_event(ui, window).await;
        }
        // The island may have changed since the scroll was picked up.
        let last = self.island == ISLANDS - 1;
        let map = self.map_mut();
        map.paper_chart = !map.paper_chart && !last;
    }

    async fn paper_event<U: Ui>(&mut self, ui: &mut U, window: Window) {
        let event = self.rng.next(149) as usize / 10;
        let window = match event {
            0 => self.contract_list(window),
            _ => window.line(t!(NARRATIVES[event - 1])),
        };
        match event {
            2 => self.dismiss_highest(),
            3 => self.damage_bonus = self.damage_bonus.wrapping_add(500),
            4 if self.ship_owned => self.abandon_ship(),
            6 => self.forget_discovery(),
            7 => self.gold = 0,
            8 => self.gold = self.gold.wrapping_mul(2),
            9 => self.hero = self.random_grass(self.island),
            10 => self.restore_workers(self.island),
            11 => self.workers = [0; 4],
            12 => self.leadership = self.leadership.wrapping_mul(2),
            13 => self.quests[self.island] = 10,
            14 => {
                let island = self.rng.next(4) as usize;
                self.quests[island] = 0;
            }
            _ => {}
        }
        ui.tell(self, window).await;
        if event == 1 {
            self.visit_wizard(ui).await;
        }
    }

    fn contract_list(&self, window: Window) -> Window {
        let mut window = window.line(t!("scroll.contracts"));
        for &(island, slot) in self.contracts[self.island].iter().flatten() {
            let castle = &self.islands[island].castles[slot];
            window = window.line(t!(
                "common.place_with_point",
                name = castle_name(castle.name),
                island = island_name(island),
                x = castle.at.0,
                y = castle.at.1,
            ));
        }
        window
    }

    /// The troop of the highest species leaves. Peasants never beat the first
    /// place, so with peasants only it is the first place that is emptied.
    fn dismiss_highest(&mut self) {
        let (mut troops, mut best, mut best_slot) = (0, 0, 0);
        for (slot, stack) in self.army.iter().enumerate() {
            let Some(stack) = stack else { continue };
            troops += 1;
            if stack.species > best {
                (best, best_slot) = (stack.species, slot);
            }
        }
        if troops > 0 {
            self.army[best_slot] = None;
            if troops == 1 {
                self.army_ready = false;
            }
        }
    }

    /// `ForgetDiscovery`: the explored land and the known passages are lost.
    pub fn forget_discovery(&mut self) {
        self.islands.iter_mut().for_each(Island::forget);
        self.islands.iter_mut().flat_map(|i| &mut i.castles).for_each(|c| c.reported = false);
        self.visited_castles.clear();
        self.visited_towns.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::{Script, run};
    use super::*;

    #[test]
    fn charts_and_events_take_turns() {
        let mut game = Game::new(0, 8);
        game.map_mut().paper_chart = true;
        let at = game.random_grass(0);
        run(game.visit_scroll(&mut Script::default(), at));
        assert_eq!((game.unlocked_islands, game.map().paper_chart), (2, false));
        assert_eq!(game.hero, at);
    }

    #[test]
    fn every_event_happens_and_the_next_scroll_is_a_chart() {
        let mut seen = std::collections::BTreeSet::new();
        for seed in 0..200 {
            let mut game = Game::new(0, 8);
            game.rng = Rng::new(seed);
            game.map_mut().paper_chart = false;
            let at = game.random_grass(0);
            let mut ui = Script::default();
            run(game.visit_scroll(&mut ui, at));
            seen.insert(ui.seen[0].lines[0].clone());
            assert!(game.map().paper_chart);
        }
        assert_eq!(seen.len(), 15);
    }

    #[test]
    fn peasants_only_lose_the_first_place() {
        let mut game = Game::new(0, 8);
        game.army[1] = Some(Stack { species: 0, count: 5 });
        game.army_ready = true;
        game.dismiss_highest();
        assert!(game.army[1].is_some() && !game.army_ready);
    }
}
