//! Chests, tunnels, wandering armies and what follows a battle.

use super::battle::Outcome;
use super::*;

/// The window after a battle; with the hints on it tells the losses too.
fn with_losses<U: Ui>(ui: &U, window: Window, outcome: &Outcome) -> Window {
    if ui.shows_hints() { outcome.losses.show(window) } else { window }
}

impl Game {
    /// `TreasureVisit`.
    pub async fn visit_treasure<U: Ui>(&mut self, ui: &mut U, at: Pos) {
        self.land(at);
        self.set(at, GRASS);
        let factor = ISLAND_FACTORS[self.island];
        let window = Window::new(t!("treasure.title")).scene(Scene::Treasure);
        match self.rng.next(factor) {
            0..=2 => {
                self.scroll_capacity = self.scroll_capacity.wrapping_add(1);
                ui.tell(self, window.line(t!("treasure.capacity"))).await;
            }
            3..=7 => {
                let scroll = self.rng.next(139) as usize / 10;
                self.scrolls[scroll] = self.scrolls[scroll].wrapping_add(1);
                ui.tell(self, window.line(t!("treasure.scroll", name = scroll_name(scroll)))).await;
            }
            8..=14 => {
                self.income += factor * 10;
                ui.cue(Cue::Raise);
                let window = window.line(t!("treasure.diamonds", gold = factor * 10));
                ui.tell(self, window).await;
            }
            n => {
                let gold = (n + TREASURE_GOLD_BASES[self.island]) * 10;
                ui.cue(Cue::Coins(gold as u16));
                let window = window
                    .line(t!("common.gold", gold = gold))
                    .choice(t!("treasure.keep"))
                    .choice(t!("treasure.share", n = gold / 50))
                    .must_choose();
                match ui.ask(self, window).await {
                    Some(1) => self.leadership += gold / 50,
                    _ => self.gold += gold,
                }
            }
        }
    }

    /// `UndergroundVisit`: out of the other tunnel, one tile to the right.
    pub fn visit_tunnel<U: Ui>(&mut self, ui: &mut U, at: Pos) {
        self.land(at);
        ui.cue(Cue::Tunnel);
        let [a, b] = self.map().tunnels;
        let exit = if a == at { b } else { a };
        self.hero = (exit.0 + 1, exit.1);
    }

    /// `BoardShip`.
    pub fn board_ship(&mut self, at: Pos) {
        self.hero = at;
        self.aboard = true;
        self.abandon_ship();
        self.ship_owned = true;
    }

    /// The join offer inside `ArmyReport`: few enemies left offer troops of a
    /// random kind. They leave the map whatever the answer is.
    pub async fn offer_to_join<U: Ui>(&mut self, ui: &mut U, at: Pos) {
        let species = self.rng.next(SUMMONING_LIMITS[self.island] as i32) as u8;
        let count = match (self.leadership / self.creature(species).defense as i32) as u16 {
            0 => 10,
            n => n,
        };
        let window = Window::new(t!("meeting.offer"))
            .scene(Scene::Creature(species))
            .line(t!("meeting.want_to_join", name = creature_name(species)));
        let agreed = ui.confirm(self, window).await;
        if self.tile(at) == ARMY {
            self.leave(at, ARMY);
        } else {
            self.set(at, GRASS);
        }
        if !agreed {
            return;
        }
        let known = self.army.iter().flatten().any(|s| s.species == species);
        if !self.join(species, count) {
            ui.notice(self, t!("common.too_many_kinds")).await;
        } else if !known {
            self.army_ready = true;
        }
    }

    /// `WanderingArmyVisit`.
    pub async fn visit_army<U: Ui>(&mut self, ui: &mut U, at: Pos) {
        let Some(army) = self.map().army_at(at) else {
            // The original never stops looking for an army it has lost.
            self.leave(at, ARMY);
            return;
        };
        let stacks = self.map().armies[army].stacks;
        if stacks.iter().flatten().count() <= 1 {
            return self.offer_to_join(ui, at).await;
        }
        if self.enemy_grace > 0 && !self.has_troops() {
            return ui.notice(self, t!("meeting.no_army")).await;
        }
        let reserve = self.army[FIGHTING_SLOTS..].iter().flatten().count();
        let needed_magic = [0, 2, 5, 10, 20, 35][reserve];
        let mut window = Window::new(t!("meeting.army")).scene(Scene::Tile(ARMY));
        if self.magic < needed_magic {
            window = window.line(t!("meeting.army_unknown"));
        } else {
            window.lines = army::describe_stacks(&stacks);
        }
        window = window.line(t!("common.will_you_fight"));
        // An army standing on the hero's own tile does not let go.
        let trapped = self.tile(self.hero) == ARMY;
        let fight = if trapped {
            ui.ask(self, window.keyed('y', t!("common.answer_yes")).must_choose()).await;
            true
        } else {
            ui.confirm(self, window).await
        };
        if !fight {
            return;
        }
        if !self.has_an_army() {
            self.ending = Some(Ending::NoArmy);
            return;
        }
        let mut stacks = stacks;
        let outcome = battle::fight(self, ui, &mut stacks, 10).await;
        self.map_mut().armies[army].stacks = stacks;
        if outcome.won {
            self.victory(ui, &outcome, false).await;
            if let Some(at) = self.map_mut().armies[army].at.take() {
                self.leave(at, ARMY);
            }
        } else {
            self.defeat(ui, &outcome, at).await;
        }
    }

    /// `VictoryReport`: gold for the beaten army and more leadership.
    pub async fn victory<U: Ui>(&mut self, ui: &mut U, outcome: &Outcome, siege: bool) {
        let value = outcome.value;
        let mut leadership = self.rng.next(value / 500);
        if siege {
            leadership += value / 1000;
        }
        let leadership = leadership as u16 as i32;
        self.gold = self.gold.wrapping_add(value);
        self.leadership = self.leadership.wrapping_add(leadership);
        ui.cue(Cue::Victory);
        let window = Window::new(t!("meeting.victory"))
            .scene(Scene::Victory)
            .line(t!("meeting.earned", gold = value, n = leadership));
        ui.tell(self, with_losses(ui, window, outcome)).await;
    }

    /// `DefeatReport`: `at` is the place the hero was going to.
    pub async fn defeat<U: Ui>(&mut self, ui: &mut U, outcome: &Outcome, at: Pos) {
        self.army_ready = false;
        self.land(at);
        if self.ship_owned {
            self.abandon_ship();
        }
        self.hero = self.landing_place();
        let loss = self.rng.next(outcome.value / 400);
        self.enemy_grace = 40;
        self.leadership = if loss < self.leadership { self.leadership - loss } else { 10 };
        self.siege_engine = false;
        self.look_around();
        ui.cue(Cue::Defeat);
        let window = Window::new(t!("meeting.defeat"))
            .scene(Scene::Defeat)
            .line(t!("meeting.driven", n = loss));
        ui.tell(self, with_losses(ui, window, outcome)).await;
    }

    /// `RitualGuardianVisit`: the guardian of a ritual spell.
    pub async fn visit_guardian<U: Ui>(&mut self, ui: &mut U, at: Pos) {
        let mut stacks = self.guardian;
        let mut window = Window::new(t!("meeting.guardian")).scene(Scene::Tile(GUARDIAN));
        if stacks.iter().flatten().count() <= 1 {
            self.offer_to_join(ui, at).await;
        } else {
            window.lines = army::describe_stacks(&stacks);
        }
        if !ui.confirm(self, window.line(t!("common.will_you_fight"))).await {
            return;
        }
        if self.has_an_army() {
            let outcome = battle::fight(self, ui, &mut stacks, 8).await;
            self.guardian = stacks;
            if let (true, Some(spell)) = (outcome.won, self.hidden_spell) {
                let color = spell_color(self.spell_colors[spell.effect]);
                self.spells[spell.effect] = true;
                if self.spells_found() == 1 {
                    self.instructions_shown = false;
                }
                let text = t!("meeting.spell_found", color = color);
                let window = Window::new(t!("meeting.spell_title")).line(text);
                ui.tell(self, with_losses(ui, window, &outcome)).await;
            } else if ui.shows_hints() {
                // In 1993 the battle ends without a word here.
                let window = if outcome.won {
                    Window::new(t!("meeting.victory")).scene(Scene::Victory)
                } else {
                    Window::new(t!("meeting.defeat")).scene(Scene::Defeat)
                };
                ui.tell(self, outcome.losses.show(window)).await;
            }
        }
        self.set(at, GRASS);
        self.hidden_spell = None;
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::{Script, run};
    use super::*;

    fn threatened(game: &Game) -> bool {
        let (x, y) = game.hero;
        let near = |d: &Pos| matches!(game.tile((x + d.0, y + d.1)), ARMY | MAGE);
        (-2..=2).flat_map(|dx| (-2..=2).map(move |dy| (dx, dy))).any(|d| near(&d))
    }

    /// Whether the route finder of the mouse knows a way to a town or a dwelling.
    fn finds_a_way(game: &Game) -> bool {
        let map = game.map();
        let places = map.towns.iter().map(|t| t.at).chain(map.dwellings.iter().map(|d| d.at));
        places.into_iter().any(|p| {
            matches!(game.tile(p), TOWN | DWELLING) && !game.path(p, true).is_empty()
        })
    }

    #[test]
    fn a_beaten_hero_lands_in_a_safe_place() {
        let (mut fine_before, mut without, mut islands) = (0, 0, 0);
        let beaten = Outcome { value: 1000, ..Default::default() };
        for level in 0..4 {
            for seed in 0..15 {
                for island in 0..ISLANDS {
                    let mut game = Game::with_setup(level, seed, Setup::MODERN);
                    game.enter_island(island);
                    islands += 1;
                    if game.safe_places().is_empty() {
                        without += 1;
                        continue;
                    }
                    let at = game.random_grass(island);
                    run(game.defeat(&mut Script::default(), &beaten, at));
                    assert!(!threatened(&game) && finds_a_way(&game), "{level} {seed} {island}");
                    game.setup = Setup::CLASSIC;
                    run(game.defeat(&mut Script::default(), &beaten, at));
                    fine_before += (!threatened(&game) && finds_a_way(&game)) as i32;
                }
            }
        }
        println!("{islands} islands, {without} without a safe place, {fine_before} fine by chance");
        assert!(without * 20 < islands, "{without} of {islands}");
        assert!(fine_before < islands - without);
    }

    #[test]
    fn a_new_game_begins_with_a_way_to_a_town_and_only_a_closed_start_moves() {
        let to_a_town = |game: &Game| {
            let towns = game.map().towns.iter().map(|t| t.at);
            towns.into_iter().any(|p| !game.path(p, true).is_empty())
        };
        let mut moved = 0;
        for level in 0..4 {
            for seed in 0..60 {
                let rules = setup::RuleSet { town_in_reach: false, ..setup::RuleSet::MODERN };
                let mut old = Game::with_setup(level, seed, Setup { rules });
                let mut new = Game::with_setup(level, seed, Setup::MODERN);
                // The wizard and the mage may stand in the way, but they walk on.
                old.hide_roamers();
                new.hide_roamers();
                assert!(to_a_town(&new), "level {level}, seed {seed}");
                if to_a_town(&old) {
                    assert_eq!(old.hero, new.hero);
                } else {
                    moved += 1;
                }
            }
        }
        assert!(moved > 0);
    }

    #[test]
    fn without_a_safe_place_any_grass_will_do() {
        let mut game = Game::with_setup(0, 1, Setup::MODERN);
        for x in 0..SIZE as i32 {
            for y in 0..SIZE as i32 {
                if matches!(game.tile((x, y)), TOWN | DWELLING) {
                    game.set((x, y), GRASS);
                }
            }
        }
        assert!(game.safe_places().is_empty());
        let at = game.landing_place();
        assert_eq!(game.tile(at), GRASS);
    }

    #[test]
    fn only_the_hints_tell_the_losses() {
        for hints in [false, true] {
            let mut game = Game::with_setup(0, 1, Setup::MODERN);
            let mut script = Script { hints, ..Default::default() };
            run(game.victory(&mut script, &Outcome { won: true, ..Default::default() }, false));
            assert_eq!(!script.seen[0].table.is_empty(), hints);
        }
    }
}
