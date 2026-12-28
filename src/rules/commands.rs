//! Commands of the player that are not steps: letters on the keyboard.

use super::*;

impl Game {
    /// `RitualSpellReport`.
    pub async fn report_spells<U: Ui>(&mut self, ui: &mut U) {
        if self.spells_found() == 0 {
            return;
        }
        let mut window = Window::new(t!("command.spells"));
        for n in (0..SPELLS).filter(|&n| self.spells[n]) {
            let color = spell_color(self.spell_colors[n]);
            let effect = if self.spells_known[n] { spell_effect(n) } else { t!("common.unknown") };
            window = window.line(t!("command.spell", color = color, effect = effect));
        }
        ui.tell(self, window).await;
    }

    /// `CastTornado`: throws armies and the mage out of sight.
    pub async fn cast_tornado<U: Ui>(&mut self, ui: &mut U) {
        if self.tornadoes == 0 {
            ui.notice(self, t!("command.no_tornado")).await;
            return;
        }
        self.tornadoes -= 1;
        ui.effect(self, Effect::Tornado).await;
        for at in around(self.hero, 2) {
            match self.tile(at) {
                ARMY => {
                    let army = self.map().army_at(at);
                    self.leave(at, ARMY);
                    if let Some(army) = army {
                        self.relocate_army(self.island, army);
                    }
                }
                MAGE => self.dismiss_mage(),
                _ => {}
            }
        }
    }

    /// `CurrentContract`.
    pub async fn report_contract<U: Ui>(&mut self, ui: &mut U) {
        match self.contract_castle() {
            Some(castle) => ui.tell(self, self.describe_contract(castle)).await,
            None => ui.notice(self, t!("common.no_contract")).await,
        }
    }

    /// The castle of the signed contract.
    pub fn contract_castle(&self) -> Option<Place> {
        self.contract.and_then(|(island, offer)| self.contracts[island][offer])
    }

    /// `ContractReport`.
    pub fn describe_contract(&self, (island, slot): Place) -> Window {
        let castle = &self.islands[island].castles[slot];
        Window::new(t!("command.contract"))
            .scene(Scene::Castle)
            .line(t!("command.take_castle", name = castle_name(castle.name)))
            .line(t!("command.contract_value", price = castle.value / 100))
    }

    /// `DismissArmy`.
    pub async fn dismiss_troops<U: Ui>(&mut self, ui: &mut U) {
        let slots: Vec<usize> = (0..ARMY_SLOTS).filter(|&i| self.army[i].is_some()).collect();
        let mut window = Window::new(t!("army.dismiss"));
        if slots.is_empty() {
            return ui.tell(self, window.line(t!("army.nobody"))).await;
        }
        for &slot in &slots {
            let stack = self.army[slot].expect("the slot is taken");
            window = window.choice(t!("common.name_and_count", name = creature_name(stack.species), count = stack.count));
        }
        if let Some(n) = ui.ask(self, window).await {
            let mut troop = self.army[slots[n]];
            self.dismiss(ui, &mut troop).await;
            self.army[slots[n]] = troop;
            self.army_ready &= self.army.iter().any(Option::is_some);
        }
    }

    /// Lets a troop go for good, if the player is sure.
    pub(super) async fn dismiss<U: Ui>(&self, ui: &mut U, troop: &mut Option<Stack>) {
        let Some(stack) = *troop else { return };
        let window = Window::new(t!("army.dismiss"))
            .scene(Scene::Creature(stack.species))
            .line(t!("common.name_and_count", name = creature_name(stack.species), count = stack.count))
            .line(t!("army.sure"));
        if ui.confirm_dismissal(self, window).await {
            *troop = None;
        }
    }

    /// `SearchRitualSpell`: the spell appears as a guardian on its place.
    pub async fn search_spell<U: Ui>(&mut self, ui: &mut U) {
        let at = self.hero;
        if !self.hidden_spell.is_some_and(|s| s.island == self.island && s.at == at) {
            ui.notice(self, t!("command.nothing_found")).await;
            return;
        }
        self.set(at, GUARDIAN);
        self.hero = self.map().grass_near(at);
        for slot in 0..5 {
            let species = self.rng.next(249) as u8 / 10;
            let count = (self.leadership / self.creature(species).defense as i32) as u16;
            self.guardian[slot] = (count > 0).then_some(Stack { species, count });
        }
    }

    /// `PlaceHiddenSpell`: with magic 10 a ritual spell appears somewhere.
    pub(super) fn hide_spell(&mut self) {
        if self.magic <= 9 || self.hidden_spell.is_some() || self.spells_found() == SPELLS {
            return;
        }
        let island = self.rng.next(49) as usize / 10;
        let at = loop {
            let p = (self.rng.next(65), self.rng.next(65));
            let tile = self.islands[island].tile(p);
            if tile == GRASS || tile > FOREST {
                break p;
            }
        };
        let effect = loop {
            let n = self.rng.next(79) as usize / 10;
            if !self.spells[n] {
                break n;
            }
        };
        self.hidden_spell = Some(HiddenSpell { island, at, effect });
    }

    /// `CargoReport`.
    pub async fn report_cargo<U: Ui>(&mut self, ui: &mut U) {
        let mut window = Window::new(t!("command.cargo"));
        for n in 0..GOODS {
            let (have, best) = (self.cargo[n], self.cargo_max_prices[n]);
            window = window.fact(goods_name(n), t!("command.goods", count = have, price = best));
        }
        ui.tell(self, window).await;
    }

    /// `SeaVoyage`.
    pub async fn sail<U: Ui>(&mut self, ui: &mut U) {
        let mut window = Window::new(t!("command.voyage")).scene(Scene::Tile(SHIP));
        let open = self.unlocked_islands.min(ISLANDS);
        for island in 0..open {
            window = window.choice(island_name(island));
        }
        let malgrimia = self.map_parts > 4 && self.difficulty == 3;
        if malgrimia {
            window = window.keyed('6', t!("command.malgrimia"));
        }
        let Some(island) = ui.ask(self, window).await else { return };
        if island == open {
            self.ending = Some(Ending::Malgrimia);
            return;
        }
        self.enter_island(island);
        if island == ISLANDS - 1 {
            self.bury_roads();
        }
        if self.extra_days == 0 {
            self.days = 1;
        }
        self.hero = (3, 3);
    }

    /// The desert swallows the roads built on the last island.
    fn bury_roads(&mut self) {
        let map = &mut self.islands[ISLANDS - 1];
        for p in square(3..=65) {
            if map.tile(p) == ROAD {
                map.set(p, map.joined(SAND, p));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    #[test]
    fn troops_are_dismissed_only_after_a_question() {
        let mut game = Game::new(0, 1);
        game.army_ready = true;
        (game.army[0], game.army[6]) = (stack(0, 10), stack(1, 20));
        let before = game.army;
        for keys in ["1n", "1", ""] {
            let mut ui = Script::keys(keys);
            run(game.dismiss_troops(&mut ui));
            assert_eq!(game.army, before, "{keys}");
            assert_eq!(ui.seen.len(), 1 + usize::from(!keys.is_empty()));
        }
        run(game.dismiss_troops(&mut Script::keys("2y")));
        assert!(game.army[6].is_none() && game.army[0].is_some() && game.army_ready);
        run(game.dismiss_troops(&mut Script::keys("1y")));
        assert!(game.army[0].is_none() && !game.army_ready);
    }

    #[test]
    fn malgrimia_needs_the_whole_map_and_the_hardest_level() {
        for (level, parts, reached) in [(3, 5, true), (3, 4, false), (2, 5, false)] {
            let mut game = Game::new(level, 1);
            game.unlocked_islands = ISLANDS;
            game.map_parts = parts;
            let mut ui = Script::default();
            run(game.sail(&mut ui));
            let offered = ui.seen[0].choices.iter().any(|c| c.key == '6');
            assert_eq!(offered, reached, "{level} {parts}");
            if offered {
                run(game.sail(&mut Script::keys("6")));
                assert_eq!(game.ending, Some(Ending::Malgrimia));
            }
        }
    }
}
