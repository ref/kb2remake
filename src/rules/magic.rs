//! Scrolls for travelling: `AdventureMagic` of KBCAMPGN.PAS.

use super::*;

impl Game {
    /// Gives the town that a passage led to: the turn goes on from its tile.
    pub async fn cast_scroll<U: Ui>(&mut self, ui: &mut U) -> Option<Pos> {
        if self.magic == 0 {
            ui.notice(self, t!("common.no_magic")).await;
            return None;
        }
        let mut window = Window::new(t!("magic.title"))
            .scene(Scene::Scroll)
            .line(t!("magic.scrolls", held = self.scrolls_held(), capacity = self.scroll_capacity));
        let battle: Vec<String> = (7..SCROLLS)
            .map(|n| t!("magic.in_list", name = scroll_name(n), count = self.scrolls[n]))
            .collect();
        window = window.line(t!("magic.for_battle", list = battle.join(", ")));
        for n in 0..7 {
            window = window.choice(t!("common.name_and_count", name = scroll_name(n), count = self.scrolls[n]));
        }
        let scroll = ui.ask(self, window).await?;
        if self.scrolls[scroll] == 0 {
            ui.notice(self, t!("magic.no_scroll")).await;
            return None;
        }
        let mut town = None;
        let cast = match scroll {
            0 => self.stop_time(ui).await,
            1 => {
                let power = self.magic as i32;
                self.enemy_grace = if power > 5 { power } else { power * 3 };
                true
            }
            2 => self.pass_to_castle(ui).await,
            3 => {
                town = self.pass_to_town(ui).await;
                town.is_some()
            }
            4 => self.summon_army(ui).await,
            5 => {
                self.leadership_bonus += self.magic as i32 * 50;
                true
            }
            _ => self.gift_scroll(ui).await,
        };
        if cast {
            self.scrolls[scroll] -= 1;
            ui.effect(self, Effect::Spell).await;
        }
        town
    }

    /// `CastTimeStop`: no more than 500 moves a week.
    async fn stop_time<U: Ui>(&mut self, ui: &mut U) -> bool {
        if self.session.time_stopped >= 500 {
            ui.notice(self, t!("magic.time_limit")).await;
            return false;
        }
        let days = (self.magic as i32 * 10 + 1).min(500 - self.session.time_stopped);
        self.extra_days += days;
        self.session.time_stopped += days;
        true
    }

    async fn pass_to_castle<U: Ui>(&mut self, ui: &mut U) -> bool {
        if self.visited_castles.is_empty() {
            ui.notice(self, t!("magic.no_castles")).await;
            return false;
        }
        let mut window = Window::new(t!("magic.choose_castle")).scene(Scene::Castle);
        for &(island, slot) in &self.visited_castles {
            let name = castle_name(self.islands[island].castles[slot].name);
            window = window.choice(t!("common.place", name = name, island = island_name(island)));
        }
        let Some(n) = ui.ask(self, window).await else { return false };
        let (island, slot) = self.visited_castles[n];
        self.enter_island(island);
        let (x, y) = self.map().castles[slot].at;
        self.hero = (x, y + 1);
        true
    }

    async fn pass_to_town<U: Ui>(&mut self, ui: &mut U) -> Option<Pos> {
        if self.visited_towns.is_empty() {
            ui.notice(self, t!("magic.no_towns")).await;
            return None;
        }
        let mut window = Window::new(t!("magic.choose_town")).scene(Scene::Tile(TOWN));
        for &(island, slot) in &self.visited_towns {
            let name = town_name(self.islands[island].towns[slot].name);
            window = window.choice(t!("common.place", name = name, island = island_name(island)));
        }
        let n = ui.ask(self, window).await?;
        let (island, slot) = self.visited_towns[n];
        self.enter_island(island);
        let at = self.map().towns[slot].at;
        self.hero = self.map().grass_near(at);
        Some(at)
    }

    async fn summon_army<U: Ui>(&mut self, ui: &mut U) -> bool {
        let power = self.magic as i32 * if self.map_parts < 4 { 30 } else { 70 };
        let mut window = Window::new(t!("magic.summon")).scene(Scene::Scroll);
        for species in 0..=SUMMONING_LIMITS[self.island] {
            let count = power / self.creature(species).defense as i32;
            window = window.choice(t!("common.name_and_count", name = creature_name(species), count = count));
        }
        let Some(species) = ui.ask(self, window).await else { return false };
        let species = species as u8;
        let count = (power / self.creature(species).defense as i32) as u16;
        if count == 0 {
            return false;
        }
        if self.setup.rules.true_growth {
            let place = army::place_for(&self.army, species);
            if place.and_then(|slot| self.army[slot]).is_some_and(|s| s.count == u16::MAX) {
                ui.notice(self, t!("magic.in_vain")).await;
                return false;
            }
            if place.is_none() {
                ui.notice(self, t!("common.too_many_kinds")).await;
                return false;
            }
        }
        // In 1993 the scroll is spent even when there is no place. The summoned army
        // does not count as an army until troops are hired, as in the original.
        if !self.join(species, count) {
            ui.notice(self, t!("common.too_many_kinds")).await;
        }
        true
    }

    async fn gift_scroll<U: Ui>(&mut self, ui: &mut U) -> bool {
        let mut window = Window::new(t!("magic.choose_scroll")).scene(Scene::Scroll);
        for scroll in 0..SCROLLS {
            window = window.choice(scroll_name(scroll));
        }
        let Some(n) = ui.ask(self, window).await else { return false };
        self.scrolls[n] = self.scrolls[n].wrapping_add(1);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::{Script, run, stack};
    use super::*;

    /// Calls creatures of the first kind. Tells whether the scroll is spent.
    fn summon(setup: Setup, army: [Option<Stack>; ARMY_SLOTS]) -> (bool, Game) {
        let mut game = Game::with_setup(0, 4, setup);
        (game.army, game.magic, game.army_ready) = (army, 50, false);
        let spent = run(game.summon_army(&mut Script::keys("1")));
        (spent, game)
    }

    #[test]
    fn a_summoning_that_brings_nobody_keeps_the_scroll() {
        let full = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10].map(|species| stack(species, 1));
        let mut grown = [None; ARMY_SLOTS];
        grown[0] = stack(0, u16::MAX);
        let mut nearly = grown;
        nearly[0] = stack(0, u16::MAX - 1);
        for (army, spent) in [(full, false), (grown, false), (nearly, true)] {
            assert_eq!(summon(Setup::MODERN, army).0, spent);
            assert!(summon(Setup::CLASSIC, army).0);
        }
        assert_eq!(summon(Setup::MODERN, nearly).1.army[0], stack(0, u16::MAX));
        assert!(summon(Setup::CLASSIC, nearly).1.army[0].unwrap().count < u16::MAX - 1);
    }

    #[test]
    fn summoned_troops_can_fight() {
        for (setup, ending) in [(Setup::MODERN, None), (Setup::CLASSIC, Some(Ending::NoArmy))] {
            let mut game = summon(setup, [None; ARMY_SLOTS]).1;
            assert!(!game.army_ready && game.has_troops());
            game.enemy_grace = 0;
            let army = game.map().armies.iter().position(|a| {
                a.at.is_some() && a.stacks.iter().flatten().count() > 1
            });
            let at = game.map().armies[army.unwrap()].at.unwrap();
            run(game.visit_army(&mut Script::keys("y"), at));
            assert_eq!(game.ending, ending);
        }
        // Without any troops an attack still ends the game.
        let mut game = Game::new(0, 4);
        game.army = [None; ARMY_SLOTS];
        assert!(!game.has_an_army());
    }
}
