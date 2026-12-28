//! Dwellings where troops are hired (DWELLING.INC) and how they change.

use super::generate::random_species;
use super::*;

impl Game {
    /// `DwellingVisit`: the hero stays outside and hires until Esc.
    pub async fn visit_dwelling<U: Ui>(&mut self, ui: &mut U, at: Pos) {
        let Some(n) = self.map().dwellings.iter().position(|d| d.at == at) else {
            // The original searches past the end of the list.
            self.set(at, GRASS);
            return;
        };
        loop {
            let Dwelling { species, count: stock, .. } = self.map().dwellings[n];
            let creature = *self.creature(species);
            let mut limit = self.leadership_limit(species);
            let Some(slot) = army::place_for(&self.army, species) else {
                ui.notice(self, t!("common.too_many_kinds")).await;
                return;
            };
            self.map_mut().dwellings[n].visited = true;
            let had = self.army[slot].map_or(0, |s| s.count);
            limit = limit.saturating_sub(had);
            let flies = if creature.can_fly() { t!("common.yes") } else { t!("common.no") };
            let mut window = Window::new(creature_name(species))
                .scene(Scene::Creature(species))
                .line(t!("common.gold", gold = self.gold))
                .line(t!("dwelling.stock", stock = stock, price = creature.price))
                .line(t!("dwelling.movement", n = creature.movement))
                .line(t!("dwelling.defense", n = creature.defense))
                .line(t!("dwelling.attack", n = creature.attack))
                .line(t!("dwelling.flies", answer = flies))
                .line(t!("dwelling.limit", n = limit));
            if ui.shows_hints() {
                window.price = Some(creature.price as i32);
                // All that obey and can surely be paid. For none the field stays empty.
                let paid = self.gold / creature.price.max(1) as i32;
                window.suggested = Some(paid.min(limit.min(stock) as i32)).filter(|&n| n > 0);
            }
            let Some(typed) = ui.number(self, window).await else { return };
            // In 1993 Enter with nothing typed hired 0 creatures, see below.
            if typed.is_none() && self.setup.rules.free_stray_keys {
                continue;
            }
            let Some(bought) =
                self.take(ui, typed.unwrap_or(0), limit, creature.price, stock).await
            else {
                return;
            };
            let dwelling = &mut self.map_mut().dwellings[n];
            dwelling.count = dwelling.count.wrapping_sub(bought);
            // Hiring none, or more than allowed, still makes an empty troop
            // of a new kind which counts as an army.
            if self.army[slot].is_none() {
                self.army_ready = true;
                self.enemy_grace = 0;
            }
            let count = had.wrapping_add(bought);
            self.army[slot] = Some(Stack { species, count });
        }
    }

    /// `RefreshMagic` and `RefreshDwellings`: what new magic brings to the islands.
    pub(super) fn refresh_magic<U: Ui>(&mut self, ui: &mut U) {
        self.hide_spell();
        self.refresh_dwellings();
        if matches!(self.magic, 1 | 3 | 5 | 11) {
            ui.cue(Cue::Magic);
        }
    }

    /// `RefreshDwellings`: stronger magic opens dwellings of stronger creatures.
    pub fn refresh_dwellings(&mut self) {
        for (magic, species) in [(10, 22..=24), (4, 20..=21), (2, 15..=19), (0, 10..=14)] {
            if self.magic <= magic {
                continue;
            }
            for island in &mut self.islands {
                for i in 0..island.dwellings.len() {
                    let Dwelling { at, species: s, .. } = island.dwellings[i];
                    if species.contains(&s) && !places::is_building(island.tile(at)) {
                        island.set(at, DWELLING);
                    }
                }
            }
        }
    }

    /// `TransmuteDwellings`: new creatures, stronger with more magic.
    pub fn transmute_dwellings(&mut self, island: usize) {
        let tier = match self.magic {
            0 | 1 => return,
            2..=5 => 1,
            6..=10 => 2,
            11..=20 => 3,
            _ => 4,
        };
        for i in 0..self.islands[island].dwellings.len() {
            let old = self.islands[island].dwellings[i].species;
            let species = if self.setup.rules.no_weaker_dwellings {
                self.no_weaker_species(tier, old)
            } else {
                random_species(&mut self.rng, tier)
            };
            // Those who stay are full again.
            let stays = self.setup.rules.no_weaker_dwellings && species == old;
            let dwelling = &mut self.islands[island].dwellings[i];
            if !stays {
                dwelling.species = species;
                dwelling.visited = false;
            }
            dwelling.count = DWELLING_CAPACITIES[dwelling.species as usize];
        }
        // A hidden one with weak creatures would never appear.
        self.clear_places();
    }

    /// Draws until the creatures are no weaker than the old ones, by their price.
    /// Where this magic brings only weaker ones, the old ones stay.
    fn no_weaker_species(&mut self, tier: usize, old: u8) -> u8 {
        let least = self.creature(old).price;
        let first = SPECIES_BASES[tier] as u8;
        if (first..first + 10).all(|s| self.creature(s).price < least) {
            return old;
        }
        loop {
            let species = random_species(&mut self.rng, tier);
            if self.creature(species).price >= least {
                return species;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::{NOTHING_TYPED, Script, run};
    use super::*;

    fn game() -> (Game, Pos) {
        let mut game = Game::new(0, 6);
        game.gold = 100_000;
        game.leadership = 1000;
        let at = game.map().dwellings[0].at;
        game.map_mut().dwellings[0] = Dwelling { at, species: 0, count: 50, visited: false };
        (game, at)
    }

    #[test]
    fn no_weaker_creatures_move_in() {
        let mut weaker_in_1993 = 0;
        for setup in Setup::READY {
            for seed in 0..40 {
                let mut game = Game::with_setup(3, seed, setup);
                game.magic = 6;
                game.islands[4].dwellings[0].count = 0;
                let prices = |g: &Game| {
                    g.islands[4].dwellings.clone().map(|d| g.creature(d.species).price)
                };
                let before = prices(&game);
                game.transmute_dwellings(4);
                let weaker = before.iter().zip(prices(&game)).filter(|(a, b)| b < *a).count();
                if setup == Setup::MODERN {
                    assert_eq!(weaker, 0);
                } else {
                    weaker_in_1993 += weaker;
                }
                for d in &game.islands[4].dwellings {
                    assert_eq!(d.count, DWELLING_CAPACITIES[d.species as usize]);
                }
            }
        }
        assert!(weaker_in_1993 > 0);
    }

    #[test]
    fn hires_until_escape() {
        let (mut game, at) = game();
        let mut ui = Script { numbers: [10, 5].into(), ..Default::default() };
        run(game.visit_dwelling(&mut ui, at));
        assert_eq!(game.army[0], Some(Stack { species: 0, count: 15 }));
        assert_eq!((game.map().dwellings[0].count, game.gold), (35, 100_000 - 750));
        assert!(game.army_ready && game.enemy_grace == 0);
    }

    #[test]
    fn the_map_knows_a_dwelling_after_a_visit() {
        let (mut game, at) = game();
        run(game.visit_dwelling(&mut Script::default(), at));
        let visited = |game: &Game| game.map().dwellings.iter().filter(|d| d.visited).count();
        assert_eq!(visited(&game), 1);
        assert!(game.map().dwellings[0].visited);
        // Other creatures live there now.
        game.magic = 25;
        game.transmute_dwellings(0);
        assert_eq!(visited(&game), 0);
    }

    #[test]
    fn an_older_saved_dwelling_is_not_visited() {
        let old = r#"{"at":[3,4],"species":2,"count":7}"#;
        let dwelling: Dwelling = serde_json::from_str(old).expect("the field has a default");
        assert!(!dwelling.visited && dwelling.count == 7);
    }

    #[test]
    fn hiring_too_many_leaves_an_empty_troop() {
        let (mut game, at) = game();
        let mut ui = Script { numbers: [51].into(), ..Default::default() };
        run(game.visit_dwelling(&mut ui, at));
        assert_eq!(game.army[0], Some(Stack { species: 0, count: 0 }));
        assert!(game.army_ready);
    }

    #[test]
    fn enter_on_an_empty_quantity_stays_in_the_dwelling() {
        let empty_troop = Some(Stack { species: 0, count: 0 });
        for (setup, after) in [(Setup::MODERN, None), (Setup::CLASSIC, empty_troop)] {
            let (mut game, at) = game();
            game.setup = setup;
            let army_ready = game.army_ready;
            let mut ui = Script { numbers: [NOTHING_TYPED].into(), ..Default::default() };
            run(game.visit_dwelling(&mut ui, at));
            assert_eq!(game.army[0], after);
            assert_eq!(game.army_ready, army_ready || after.is_some());
            assert_eq!((ui.seen.len(), game.gold), (2, 100_000));
            // The next answer hires as usual.
            ui.numbers = [NOTHING_TYPED, 5].into();
            run(game.visit_dwelling(&mut ui, at));
            assert_eq!(game.army[0], Some(Stack { species: 0, count: 5 }));
        }
    }

    #[test]
    fn the_field_suggests_all_that_can_be_hired() {
        // Few obey, few are there, little gold.
        for (leadership, stock, gold) in [(70, 50, 100_000), (100_000, 50, 100_000), (100_000, 50, 60)] {
            let (mut game, at) = game();
            let n = game.map().dwellings.iter().position(|d| d.at == at).unwrap();
            game.map_mut().dwellings[n].count = stock;
            (game.leadership, game.leadership_bonus, game.gold) = (leadership, 0, gold);
            let creature = *game.creature(game.map().dwellings[n].species);
            let all = (leadership / creature.defense as i32).min(stock as i32).min(gold / creature.price as i32);
            let mut ui = Script { hints: true, numbers: [all].into(), ..Default::default() };
            run(game.visit_dwelling(&mut ui, at));
            assert_eq!(ui.seen[0].suggested, Some(all));
            assert_eq!(game.army[0].map(|s| s.count as i32), Some(all));
            if gold > 5000 {
                assert_eq!(ui.seen[1].suggested, None);
            }
            let mut ui = Script::default();
            run(game.visit_dwelling(&mut ui, at));
            assert_eq!(ui.seen[0].suggested, None);
        }
    }

    #[test]
    fn magic_changes_the_dwellings() {
        let (mut game, _) = game();
        game.magic = 25;
        game.transmute_dwellings(0);
        assert!(game.map().dwellings.iter().all(|d| d.species >= 15 && d.count > 0));
    }
}
