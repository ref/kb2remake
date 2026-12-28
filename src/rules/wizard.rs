//! The wizard: workers, magic, travel, hints and rare services (WIZARD.INC).

use super::castle::MAP_PART;
use super::*;

#[derive(Clone, Copy)]
enum Service {
    Workers,
    Magic,
    Travel,
    Castle,
    Spells,
    Tornado,
    /// One of `WIZARD_OFFERS`.
    Special(usize),
}

/// Key, worker and price.
const HIRES: [(char, usize, i32); 4] = [
    ('1', CARPENTERS, 500),
    ('2', WOODCUTTERS, 1000),
    ('3', DIGGERS, 500),
    ('4', STONECUTTERS, 2000),
];

impl Game {
    /// `WizardVisit`. The hero does not move.
    pub async fn visit_wizard<U: Ui>(&mut self, ui: &mut U) {
        let trust = self.wizard_trust[self.island];
        let mut window = Window::new(t!("wizard.title"))
            .scene(Scene::Wizard)
            .line(t!("common.gold", gold = self.gold))
            .keyed('1', t!("wizard.more_workers"));
        let mut services = vec![Service::Workers];
        if trust > 0 {
            window = window.keyed('2', t!("wizard.more_magic"));
            services.push(Service::Magic);
        }
        if trust > 1 {
            window = window.keyed('3', t!("wizard.travel"));
            services.push(Service::Travel);
        }
        if trust > 2 {
            if self.magic < 10 {
                window = window.keyed('4', t!("wizard.castle"));
                services.push(Service::Castle);
            } else {
                window = window.keyed('4', t!("wizard.spells"));
                services.push(Service::Spells);
            }
        }
        if trust > 3 {
            window = window.keyed('5', t!("wizard.tornado"));
            services.push(Service::Tornado);
        }
        if trust > 4 {
            let offer = loop {
                let n = self.rng.next(10) as usize;
                if n < WIZARD_OFFERS.len() && !self.is_vain(n) {
                    break n;
                }
            };
            let (name, price) = (wizard_offer(offer), WIZARD_OFFERS[offer]);
            window = window.keyed('6', t!("wizard.offer", name = name, price = price));
            services.push(Service::Special(offer));
        }

        // Only a refused payment for services 2 to 5 loses the wizard's favour.
        let mut content = true;
        if let Some(n) = ui.ask(self, window).await {
            match services[n] {
                Service::Workers => self.wizard_workers(ui).await,
                Service::Magic => {
                    content = self.pay(ui, 5000).await;
                    if content {
                        self.magic = self.magic.wrapping_add(1);
                        self.refresh_magic(ui);
                    }
                }
                // The destination first, then the price.
                Service::Travel if self.setup.rules.honest_prices && self.gold >= 5000 => {
                    if self.wizard_travel(ui).await {
                        self.gold -= 5000;
                    }
                }
                Service::Travel => {
                    content = self.pay(ui, 5000).await;
                    if content {
                        self.wizard_travel(ui).await;
                    }
                }
                Service::Castle
                    if self.setup.rules.honest_prices && self.contract_castle().is_none() =>
                {
                    ui.notice(self, t!("wizard.no_contract")).await;
                }
                Service::Castle => {
                    content = self.pay(ui, 1000).await;
                    if content {
                        self.wizard_contract(ui).await;
                    }
                }
                Service::Spells => self.instruction_book(ui).await,
                Service::Tornado => {
                    content = self.pay(ui, 10_000).await;
                    if content {
                        self.tornadoes = self.tornadoes.wrapping_add(1);
                    }
                }
                Service::Special(offer) => {
                    if self.pay(ui, WIZARD_OFFERS[offer]).await {
                        self.special_offer(offer);
                    }
                }
            }
        }

        self.dismiss_wizard();
        // After travelling it is the trust of the new island that grows.
        let trust = &mut self.wizard_trust[self.island];
        if content && *trust < 10 {
            *trust += 1;
        }
    }

    /// Without enough gold the wizard waits for another choice.
    async fn wizard_workers<U: Ui>(&mut self, ui: &mut U) {
        let mut window = Window::new(t!("wizard.workers_title"))
            .scene(Scene::Wizard)
            .line(t!("common.gold", gold = self.gold));
        for (key, worker, price) in HIRES {
            window = window.keyed(key, t!("common.name_and_price", name = worker_name(worker), price = price));
        }
        while let Some(n) = ui.ask(self, window.clone()).await {
            let (_, worker, price) = HIRES[n];
            if self.pay(ui, price).await {
                let gained = (self.magic as u16).max(1);
                self.workers[worker] = self.workers[worker].wrapping_add(gained);
                return;
            }
        }
    }

    /// An offer that would give nothing. In 1993 the wizard makes it all the same.
    fn is_vain(&self, offer: usize) -> bool {
        self.setup.rules.honest_prices
            && match offer {
                1 => self.audiences[self.island] & MAP_PART != 0,
                4 => self.magic < 2,
                _ => false,
            }
    }

    /// `IslandTravel`. Tells whether the hero has left; in 1993 the money is taken
    /// even if he stays.
    async fn wizard_travel<U: Ui>(&mut self, ui: &mut U) -> bool {
        // The wizard takes the ship's record along, wherever the ship was.
        let honest = self.setup.rules.honest_prices;
        if self.ship_owned && !honest {
            self.ship_island = self.island;
        }
        let mut window = Window::new(t!("wizard.title")).scene(Scene::Wizard);
        for island in 0..=self.unlocked_islands.clamp(1, ISLANDS - 1) {
            window = window.choice(island_name(island));
        }
        let Some(island) = ui.ask(self, window).await else { return false };
        if self.ship_owned && honest {
            self.ship_island = self.island;
        }
        self.enter_island(island);
        if island == self.unlocked_islands {
            self.unlocked_islands = island + 1;
        }
        self.hero = self.random_grass(self.island);
        self.highest_island = self.highest_island.max(self.island);
        true
    }

    async fn wizard_contract<U: Ui>(&mut self, ui: &mut U) {
        let Some((island, slot)) = self.contract_castle() else {
            ui.notice(self, t!("common.no_contract")).await;
            return;
        };
        let (x, y) = self.islands[island].castles[slot].at;
        let window = Window::new(t!("wizard.castle_title"))
            .scene(Scene::Wizard)
            .line(t!("wizard.continent", name = island_name(island)))
            .line(t!("wizard.x", n = x))
            .line(t!("wizard.y", n = y));
        ui.tell(self, window).await;
    }

    /// `InstructionBook`, only on the hardest level.
    async fn instruction_book<U: Ui>(&mut self, ui: &mut U) {
        if self.difficulty != 3 {
            ui.notice(self, t!("wizard.hardest_only")).await;
            return;
        }
        if self.spells_found() == 0 {
            if self.instructions_shown {
                ui.notice(self, t!("wizard.no_spell")).await;
            } else {
                self.introduce(ui, t!("wizard.greeting")).await;
            }
            return;
        }
        if !self.instructions_shown {
            self.introduce(ui, t!("wizard.creation")).await;
        }
        for spell in 0..SPELLS {
            if self.spells[spell] {
                self.spell_page(ui, spell).await;
            }
        }
    }

    async fn introduce<U: Ui>(&mut self, ui: &mut U, text: &str) {
        self.instructions_shown = true;
        let window = Window::new(t!("wizard.speaks")).scene(Scene::Wizard).line(text);
        ui.tell(self, window).await;
    }

    async fn spell_page<U: Ui>(&mut self, ui: &mut U, spell: usize) {
        self.spells_known[spell] = true;
        let color = spell_color(self.spell_colors[spell]);
        let mut window = Window::new(t!("wizard.spell_title", color = color))
            .scene(Scene::Wizard)
            .line(spell_effect(spell));
        // The white spell has a page of its own.
        window = if spell < 7 {
            let power = RITUAL_COSTS[spell];
            window.line(t!("wizard.ritual")).line(t!("wizard.power_needed", n = power))
        } else {
            window.line(t!("wizard.spirit"))
        };
        ui.tell(self, window).await;
    }

    fn special_offer(&mut self, offer: usize) {
        let island = self.island;
        match offer {
            0 => {
                for town in &mut self.islands[island].towns {
                    town.scroll = self.rng.next(13) as usize;
                }
            }
            // Paid for nothing when this part of the map is already taken.
            1 => self.take_map_part(island),
            2 => self.restore_workers(island),
            3 => {
                for dwelling in &mut self.islands[island].dwellings {
                    dwelling.count = DWELLING_CAPACITIES[dwelling.species as usize];
                }
            }
            4 => self.transmute_dwellings(island),
            _ => self.damage_bonus = self.damage_bonus.wrapping_add(1000),
        }
    }

    /// Fills all towns of an island with workers again.
    pub fn restore_workers(&mut self, island: usize) {
        let towns = self.islands[island].towns.iter_mut();
        for (town, workers) in towns.zip(WORKER_CAPACITIES[island]) {
            town.workers = workers;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::{Script, run};
    use super::*;

    #[test]
    fn a_visit_earns_trust_and_sends_the_wizard_away() {
        let mut game = Game::new(0, 3);
        let hero = game.hero;
        let carpenters = game.workers[CARPENTERS];
        run(game.visit_wizard(&mut Script::keys("11")));
        assert_eq!(game.workers[CARPENTERS], carpenters + 1);
        assert_eq!((game.wizard_trust[0], game.hero), (1, hero));
        assert_eq!(game.tile(game.wizard.at), WIZARD);

        game.gold = 0;
        run(game.visit_wizard(&mut Script::keys("2")));
        assert_eq!((game.wizard_trust[0], game.magic), (1, 1));
    }

    #[test]
    fn without_gold_for_some_workers_others_can_be_hired() {
        for setup in Setup::READY {
            let mut game = Game::with_setup(0, 3, setup);
            game.gold = 700;
            let before = game.workers;
            // Too dear, then the diggers.
            run(game.visit_wizard(&mut Script::keys("143")));
            assert_eq!((game.workers[STONECUTTERS], game.gold), (before[STONECUTTERS], 200));
            assert_eq!(game.workers[DIGGERS], before[DIGGERS] + 1);
            // Too dear, then Esc.
            let before = game.workers;
            run(game.visit_wizard(&mut Script::keys("14\u{1b}")));
            assert_eq!((game.workers, game.gold), (before, 200));
        }
    }

    #[test]
    fn travel_opens_the_next_island() {
        let mut game = Game::new(0, 3);
        game.wizard_trust[0] = 2;
        game.gold = 5000;
        run(game.visit_wizard(&mut Script::keys("32")));
        assert_eq!((game.island, game.unlocked_islands, game.highest_island), (1, 2, 1));
        assert_eq!((game.wizard_trust, game.gold), ([2, 1, 0, 0, 0], 0));
        assert!([GRASS, WIZARD, MAGE].contains(&game.tile(game.hero)));
    }

    #[test]
    fn a_journey_not_made_costs_nothing_but_in_1993() {
        for (setup, left) in [(Setup::MODERN, 5000), (Setup::CLASSIC, 0)] {
            let mut game = Game::with_setup(0, 3, setup);
            (game.wizard_trust[0], game.gold) = (2, 5000);
            run(game.visit_wizard(&mut Script::keys("3\u{1b}")));
            assert_eq!((game.gold, game.island), (left, 0));
        }
    }

    #[test]
    fn a_hint_without_a_contract_costs_nothing_but_in_1993() {
        for (setup, left) in [(Setup::MODERN, 5000), (Setup::CLASSIC, 4000)] {
            let mut game = Game::with_setup(0, 3, setup);
            (game.wizard_trust[0], game.gold) = (3, 5000);
            run(game.visit_wizard(&mut Script::keys("4")));
            assert_eq!(game.gold, left);
        }
    }

    #[test]
    fn the_wizard_offers_nothing_in_vain() {
        for (setup, vain) in [(Setup::MODERN, false), (Setup::CLASSIC, true)] {
            let mut offered = false;
            for seed in 0..60 {
                let mut game = Game::with_setup(0, seed, setup);
                (game.wizard_trust[0], game.audiences[0], game.magic) = (5, 2, 1);
                let mut ui = Script::keys("\u{1b}");
                run(game.visit_wizard(&mut ui));
                let text = ui.text();
                offered |= [1, 4].iter().any(|&n| text.contains(wizard_offer(n)));
            }
            assert_eq!(offered, vain);
        }
    }

    #[test]
    fn the_book_explains_found_spells() {
        let mut game = Game::new(3, 3);
        game.wizard_trust[0] = 3;
        game.magic = 10;
        game.spells[1] = true;
        let mut ui = Script::keys("4");
        run(game.visit_wizard(&mut ui));
        assert!(game.spells_known[1] && game.instructions_shown);
        assert!(ui.text().contains("Magic power needed: 7"));
    }
}
