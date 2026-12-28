//! Castles of island rulers and of enemies, ported from CASTLE.INC.

use super::reserve::*;
use super::*;

// Keys of the complaints.
const GUARD_FULL: &str = "castle.guard_full";
const NO_MUTANTS: &str = "castle.no_mutants";
/// A ruler who asks for more castles than this is offended.
const MOST_CASTLES: u8 = 5;

// Bits of `audiences`: the ruler has received the hero, the map part is taken, a
// reward was given.
const RECEIVED: u8 = 1;
pub(super) const MAP_PART: u8 = 2;
const REWARDED: u8 = 4;

/// How it stands with the reward of the ruler of an island.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Favour {
    NotEarned,
    Waiting,
    Rewarded,
    /// At war without a reward.
    AtWar,
}

fn castle_window(name: usize) -> Window {
    Window::new(t!("common.castle_title", name = castle_name(name))).scene(Scene::Castle)
}

/// The guard side of `TransferGarrison`: into the army, to its own kind first.
/// Without a row it is the turn of the sixth troop itself.
fn leave_guard(
    army: &mut [Option<Stack>; ARMY_SLOTS],
    guard: &mut Stacks,
    row: Option<usize>,
    sixth: &mut Option<Stack>,
) -> Result<(), &'static str> {
    let stack = row.map_or(*sixth, |row| guard[row]).ok_or(NO_SUCH_TROOPS)?;
    if let Some(own) = army.iter_mut().flatten().find(|s| s.species == stack.species) {
        own.count = own.count.wrapping_add(stack.count);
    } else {
        let free = army[..FIGHTING_SLOTS].iter().position(Option::is_none).ok_or(LINE_FULL)?;
        army[free] = Some(stack);
    }
    let waiting = sixth.take();
    if let Some(row) = row {
        guard[row] = waiting;
    }
    Ok(())
}

impl Game {
    /// `CastleVisit`. The gate opens to the south only and the hero never
    /// steps onto it.
    pub async fn visit_castle<U: Ui>(&mut self, ui: &mut U, at: Pos) {
        if at.1 > self.hero.1 {
            return;
        }
        // A castle lost on another island leaves a gate here without a castle;
        // the original searches for it past the end of its table.
        let Some(slot) = self.map().castles.iter().position(|c| c.at == at) else { return };
        if self.map().castles[slot].owned {
            return self.visit_garrison(ui, slot).await;
        }
        let place = (self.island, slot);
        if !self.visited_castles.contains(&place) {
            self.visited_castles.push(place);
        }
        if slot == 0 && !self.at_war(self.island) {
            self.visit_ruler(ui).await;
        } else {
            self.challenge_castle(ui, slot, at).await;
        }
    }

    async fn visit_ruler<U: Ui>(&mut self, ui: &mut U) {
        loop {
            let price = (self.island as i32 + 1) * 3000;
            // In 1993 a bought map is sold again for the same price.
            let map = if self.map().local_map {
                t!("castle.map_bought").into()
            } else {
                t!("castle.buy_map", price = price)
            };
            let window = castle_window(self.map().castles[0].name)
                .line(t!("castle.home", ruler = ruler_name(self.island)))
                .line(t!("castle.your_gold", gold = self.gold))
                .choice(map)
                .choice(t!("castle.visit"))
                .choice(t!("castle.war"));
            match ui.ask(self, window).await {
                Some(0) if self.setup.rules.honest_prices && self.map().local_map => {
                    ui.notice(self, t!("castle.map_bought")).await;
                }
                Some(0) => {
                    if self.pay(ui, price).await {
                        self.map_mut().local_map = true;
                    }
                }
                Some(1) => return self.audience(ui).await,
                Some(_) => {
                    self.quests[self.island] = 100;
                    return;
                }
                None => return,
            }
        }
    }

    async fn audience<U: Ui>(&mut self, ui: &mut U) {
        let island = self.island;
        let ruler = ruler_name(island);
        let window = Window::new(t!("castle.audience")).scene(Scene::Castle);
        if self.quests[island] == 0 {
            self.reward(ui, window).await;
        } else if self.audiences[island] & RECEIVED != 0 {
            let left = self.quests[island];
            let window = if left <= MOST_CASTLES {
                window.line(t!("castle.quest", ruler = ruler, n = left))
            } else {
                self.quests[island] = 100;
                window.line(t!("castle.offended", ruler = ruler))
            };
            ui.tell(self, window).await;
        } else {
            self.audiences[island] |= RECEIVED;
            let window = window.line(t!("castle.welcome", ruler = ruler));
            ui.tell(self, window).await;
        }
    }

    /// The part of the ancient map of an island, if it is not taken yet.
    pub(super) fn take_map_part(&mut self, island: usize) {
        if self.audiences[island] & MAP_PART == 0 {
            self.audiences[island] |= MAP_PART;
            self.map_parts = self.map_parts.wrapping_add(1);
        }
    }

    /// What the rewards of a ruler give besides their names, in the order of the
    /// choices. 1993 does not tell it.
    fn reward_gains(&self) -> [Option<String>; 4] {
        let first = self.army[..4].iter().flatten().next();
        let troops = first.map(|s| {
            let name = creature_name(s.species);
            t!("castle.gain_troops", name = name, now = s.count, then = s.count.wrapping_mul(2))
        });
        let map = if self.audiences[self.island] & MAP_PART == 0 {
            t!("castle.gain_map")
        } else {
            t!("castle.gain_no_map")
        };
        [None, troops, Some(map.to_string()), Some(t!("castle.gain_rank").to_string())]
    }

    /// A ruler at war does not receive the hero, the castle can only be taken.
    pub fn at_war(&self, island: usize) -> bool {
        self.quests[island] >= 10
    }

    /// Every reward ends in war as well, but the reward is what counts. A scroll
    /// can make a ruler offer one more.
    pub fn favour(&self, island: usize) -> Favour {
        if self.quests[island] == 0 {
            Favour::Waiting
        } else if self.audiences[island] & REWARDED != 0 {
            Favour::Rewarded
        } else if self.at_war(island) {
            Favour::AtWar
        } else {
            Favour::NotEarned
        }
    }

    async fn reward<U: Ui>(&mut self, ui: &mut U, window: Window) {
        let island = self.island;
        self.transmute_dwellings(island);
        let mut window = window.line(t!("castle.reward", ruler = ruler_name(island)));
        let names = [
            t!("castle.reward_gold"),
            t!("castle.reward_troops"),
            t!("castle.reward_map"),
            t!("castle.reward_rank"),
        ];
        let gains = if ui.shows_hints() {
            window.note = Some(t!("castle.reward_income", n = (island + 1) * 2000));
            self.reward_gains()
        } else {
            Default::default()
        };
        for (name, gain) in names.into_iter().zip(gains) {
            window = window.choice(match gain {
                Some(gain) => format!("{name}\n{gain}"),
                None => name.to_string(),
            });
        }
        let window = window.must_choose();
        match ui.ask(self, window).await {
            Some(1) => {
                // Doubles the first troop; the fifth place is left out.
                if let Some(stack) = self.army[..4].iter_mut().flatten().next() {
                    stack.count = stack.count.wrapping_mul(2);
                }
            }
            Some(2) => {
                self.take_map_part(island);
                self.magic = self.magic.wrapping_add(5);
                self.scroll_capacity = self.scroll_capacity.wrapping_add(10);
            }
            Some(3) => {
                self.leadership = self.leadership.wrapping_add(1000);
                self.magic = self.magic.wrapping_add(8);
                self.scroll_capacity = self.scroll_capacity.wrapping_add(15);
            }
            _ => self.gold = self.gold.wrapping_add(500_000),
        }
        self.income = self.income.wrapping_add((island as i32 + 1) * 2000);
        self.quests[island] = 100;
        self.audiences[island] |= REWARDED;
        self.refresh_magic(ui);
    }

    /// A castle of an enemy, or of a ruler at war with the hero.
    async fn challenge_castle<U: Ui>(&mut self, ui: &mut U, slot: usize, at: Pos) {
        // In 1993 the sixth taunt is never heard.
        let taunts = if self.setup.rules.sixth_taunt { 6 } else { 5 };
        let taunt = crate::lang::nth("taunts", self.rng.next(taunts) as usize);
        let castle = &self.map().castles[slot];
        let mut window = castle_window(castle.name).line(taunt);
        if ui.shows_hints() && castle.reported {
            window = window.line("").line(t!("castle.reported"));
            window.lines.extend(army::describe_guard(&castle.stacks));
            window = window.line("");
        }
        window = window.line(t!("castle.offence"));
        if ui.shows_hints() {
            window.note = self.early_siege(slot).map(Into::into);
        }
        if !ui.confirm(self, window).await {
            return;
        }
        if !self.siege_engine {
            ui.notice(self, t!("castle.no_engine")).await;
        } else if !self.has_an_army() {
            self.ending = Some(Ending::NoArmy);
        } else {
            self.siege(ui, slot, at).await;
        }
    }

    /// What a castle taken before the first audience does to the ruler of its land.
    /// 1993 does not tell it.
    fn early_siege(&self, slot: usize) -> Option<&'static str> {
        let (island, left) = (self.island, self.quests[self.island]);
        if self.audiences[island] & RECEIVED != 0 || left >= 10 {
            return None;
        }
        // A contract signed on this island for this castle takes one off again.
        let signed = self.contract.is_some_and(|(signed, offer)| {
            signed == island && self.contracts[island][offer] == Some((island, slot))
        });
        Some(if left + 1 - signed as u8 > MOST_CASTLES {
            t!("castle.early_offence")
        } else {
            t!("castle.early")
        })
    }

    async fn siege<U: Ui>(&mut self, ui: &mut U, slot: usize, at: Pos) {
        let gold_before = self.gold;
        let mut stacks = self.map().castles[slot].stacks;
        let outcome = battle::fight(self, ui, &mut stacks, 0).await;
        self.map_mut().castles[slot].stacks = stacks;
        if outcome.won {
            self.capture_castle(ui, slot, &outcome, gold_before).await;
        } else {
            self.defeat(ui, &outcome, at).await;
        }
    }

    async fn capture_castle<U: Ui>(
        &mut self,
        ui: &mut U,
        slot: usize,
        outcome: &battle::Outcome,
        gold_before: i32,
    ) {
        let island = self.island;
        let at = self.map().castles[slot].at;
        self.set(at, OWN_CASTLE_GATE);
        self.map_mut().castles[slot].owned = true;
        self.income = self.income.wrapping_add(ISLAND_FACTORS[island] * 20);
        // Castles taken before the first audience are added to the quest.
        if self.audiences[island] & RECEIVED == 0 {
            self.quests[island] = self.quests[island].wrapping_add(1);
        }
        if slot == 0 {
            self.take_map_part(island);
        }
        self.victory(ui, outcome, true).await;
        self.close_contract((island, slot), gold_before);
    }

    /// A signed contract for this castle counts for the quest of the island
    /// where it was signed and pays a tenth of the spoils on top.
    fn close_contract(&mut self, castle: Place, gold_before: i32) {
        let Some((island, offer)) = self.contract else { return };
        if self.contracts[island][offer] != Some(castle) {
            return;
        }
        self.contracts[island][offer] = None;
        self.quests[island] = self.quests[island].saturating_sub(1);
        let bonus = self.gold.wrapping_sub(gold_before) / 10;
        self.gold = self.gold.wrapping_add(bonus);
        self.contract = None;
    }

    /// `GarrisonVisit`: exchange with the guard of an own castle. In 1993 a sixth
    /// troop left over and mutants in the guard are lost on leaving; by the later
    /// rule neither can be sent there.
    async fn visit_garrison<U: Ui>(&mut self, ui: &mut U, slot: usize) {
        let name = self.map().castles[slot].name;
        let mut guard = self.map().castles[slot].stacks;
        let mut sixth = None;
        let mut marked = 0;
        loop {
            let (mut window, places) = self.exchange_table(
                Window::new(t!("common.castle_title", name = castle_name(name))),
                t!("castle.guard_help"),
                [(t!("army.line"), &self.army[..FIGHTING_SLOTS]), (t!("castle.guard"), &guard)],
                sixth,
                ui.shows_hints(),
            );
            if guard.iter().flatten().any(|s| s.species >= FIRST_MUTANT) {
                window = window.line(t!("castle.mutants"));
            }
            window.marked = marked;
            let Some(n) = ui.ask(self, window).await else { break };
            marked = n;
            let careful = self.setup.rules.safe_exchange;
            let moved = match places[n] {
                Some(slot)
                    if careful
                        && slot < FIGHTING_SLOTS
                        && self.army[slot].is_some_and(|s| s.species >= FIRST_MUTANT) =>
                {
                    Err(NO_MUTANTS)
                }
                Some(slot)
                    if careful && slot < FIGHTING_SLOTS && guard.iter().all(Option::is_some) =>
                {
                    Err(GUARD_FULL)
                }
                Some(slot) if slot < FIGHTING_SLOTS => {
                    send_over(&mut self.army[slot], &mut guard, &mut sixth)
                }
                slot => {
                    let row = slot.map(|slot| slot - FIGHTING_SLOTS);
                    leave_guard(&mut self.army, &mut guard, row, &mut sixth)
                }
            };
            if let Err(text) = moved {
                ui.notice(self, t!(text)).await;
            }
        }
        for place in &mut guard {
            if place.is_some_and(|s| s.species >= FIRST_MUTANT) {
                *place = None;
            }
        }
        self.map_mut().castles[slot].stacks = guard;
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::{Script, run, stack};
    use super::*;

    /// The hero stands before the gate of a castle of the first island.
    fn at_gate(slot: usize) -> (Game, Pos) {
        let mut game = Game::new(1, 3);
        let at = game.map().castles[slot].at;
        game.hero = (at.0, at.1 + 1);
        (game, at)
    }

    #[test]
    fn the_guard_takes_neither_mutants_nor_a_sixth_troop() {
        let (mut game, at) = at_gate(1);
        game.map_mut().castles[1].owned = true;
        let guard = [1, 2, 3, 4, 5].map(|species| stack(species, 5));
        game.map_mut().castles[1].stacks = guard;
        game.army = [None; ARMY_SLOTS];
        game.army[0] = stack(20, 7);
        game.army[1] = stack(25, 2);
        let army = game.army;
        let mut ui = Script::keys("12\u{1b}");
        run(game.visit_castle(&mut ui, at));
        let text = ui.text();
        assert!(text.contains(t!("castle.guard_full")) && text.contains(t!("castle.no_mutants")));
        assert_eq!((game.army, game.map().castles[1].stacks), (army, guard));
    }

    #[test]
    fn the_sixth_taunt_is_heard_only_in_the_modern_rules() {
        for (setup, heard) in [(Setup::MODERN, true), (Setup::CLASSIC, false)] {
            let (mut game, at) = at_gate(1);
            game.setup = setup;
            let mut ui = Script::default();
            for _ in 0..200 {
                run(game.visit_castle(&mut ui, at));
            }
            assert_eq!(ui.text().contains(crate::lang::nth("taunts", 5)), heard);
        }
    }

    #[test]
    fn the_gate_shows_the_guard_a_town_has_told_about() {
        let shown = |hints, asked| {
            let (mut game, at) = at_gate(1);
            game.map_mut().castles[1].stacks = [stack(0, 120), None, None, None, None];
            if asked {
                let town = game.map().towns[1].at;
                run(game.visit_town(&mut Script::keys("3"), town));
            }
            // The knowledge is saved with the game.
            let mut game = Game::load(&game.save(), 1).unwrap();
            let mut ui = Script { hints, ..Script::keys("n") };
            run(game.visit_castle(&mut ui, at));
            let text = ui.text();
            assert_eq!(text.contains(t!("castle.reported")), text.contains("Peasants: many"));
            text.contains(t!("castle.reported"))
        };
        assert!(shown(true, true));
        assert!(!shown(true, false) && !shown(false, true));
    }

    #[test]
    fn the_hints_warn_of_a_siege_before_the_audience() {
        let shown = |hints, audience, left, signed| {
            let (mut game, at) = at_gate(1);
            (game.audiences[0], game.quests[0]) = (audience, left);
            if signed {
                game.contracts[0][0] = Some((0, 1));
                game.contract = Some((0, 0));
            }
            let mut ui = Script { hints, ..Script::keys("n") };
            run(game.visit_castle(&mut ui, at));
            let text = ui.text();
            (text.contains(t!("castle.early")), text.contains(t!("castle.early_offence")))
        };
        assert_eq!(shown(true, 0, 3, false), (true, false));
        assert_eq!(shown(true, 0, 5, false), (false, true));
        assert_eq!(shown(true, 0, 5, true), (true, false));
        assert_eq!(shown(true, 1, 3, false), (false, false));
        assert_eq!(shown(true, 0, 100, false), (false, false));
        assert_eq!(shown(false, 0, 3, false), (false, false));
    }

    #[test]
    fn in_1993_the_guard_takes_a_sixth_troop_and_drops_mutants() {
        let (mut game, at) = at_gate(1);
        game.setup = Setup::CLASSIC;
        game.map_mut().castles[1].owned = true;
        game.map_mut().castles[1].stacks = [stack(1, 5), stack(25, 2), None, None, None];
        game.army[0] = stack(2, 20);
        game.army[1] = stack(1, 10);
        // The first key sends slot 0 to the guard, the second one takes the
        // leshies of the guard back to their own kind.
        run(game.visit_castle(&mut Script::keys("16\u{1b}"), at));
        assert_eq!(game.army[..2], [None, stack(1, 15)]);
        assert_eq!(game.map().castles[1].stacks, [None, None, stack(2, 20), None, None]);
    }

    #[test]
    fn a_troop_waiting_for_the_guard_comes_back_or_is_lost() {
        for (keys, back) in [("1x", stack(20, 7)), ("1", None)] {
            let (mut game, at) = at_gate(1);
            game.setup = Setup::CLASSIC;
            game.map_mut().castles[1].owned = true;
            let guard = [1, 2, 3, 4, 5].map(|species| stack(species, 5));
            game.map_mut().castles[1].stacks = guard;
            game.army = [None; ARMY_SLOTS];
            game.army[0] = stack(20, 7);
            let mut ui = Script::keys(keys);
            run(game.visit_castle(&mut ui, at));
            assert!(ui.text().contains("these warriors will leave you"));
            assert_eq!(game.army[0], back);
            assert_eq!(game.map().castles[1].stacks, guard);
        }
    }

    #[test]
    fn a_map_is_paid_once_but_in_1993_again() {
        for (setup, left) in [(Setup::MODERN, 7000), (Setup::CLASSIC, 4000)] {
            let (mut game, at) = at_gate(0);
            (game.setup, game.gold) = (setup, 10_000);
            run(game.visit_castle(&mut Script::keys("11\u{1b}"), at));
            assert_eq!((game.gold, game.map().local_map), (left, true));
        }
    }

    #[test]
    fn the_ruler_receives_then_rewards() {
        let (mut game, at) = at_gate(0);
        game.gold = 3000;
        run(game.visit_castle(&mut Script::keys("12"), at));
        assert!(game.map().local_map);
        assert_eq!((game.gold, game.audiences[0]), (0, 1));
        assert_eq!(game.favour(0), Favour::NotEarned);
        game.quests[0] = 0;
        assert_eq!(game.favour(0), Favour::Waiting);
        game.army[0] = stack(0, 7);
        let income = game.income;
        run(game.visit_castle(&mut Script::keys("22"), at));
        assert_eq!(game.army[0], stack(0, 14));
        assert_eq!((game.income, game.quests[0]), (income + 2000, 100));
        assert_eq!((game.favour(0), game.favour(1)), (Favour::Rewarded, Favour::NotEarned));
        assert!(game.at_war(0) && !game.at_war(1));
        assert_eq!(Game::load(&game.save(), 1).unwrap().favour(0), Favour::Rewarded);
        assert_eq!(game.visited_castles, [(0, 0)]);
        // The scroll of peace.
        game.quests[0] = 0;
        assert_eq!(game.favour(0), Favour::Waiting);
    }

    #[test]
    fn a_war_without_a_reward_is_no_favour() {
        let (mut game, at) = at_gate(0);
        run(game.visit_castle(&mut Script::keys("3"), at));
        assert_eq!(game.favour(0), Favour::AtWar);
    }

    #[test]
    fn the_hints_tell_what_the_rewards_give() {
        for (hints, had_part) in [(false, false), (true, false), (true, true)] {
            let (mut game, at) = at_gate(0);
            game.map_mut().local_map = true;
            game.quests[0] = 0;
            game.army[0] = stack(0, 7);
            game.audiences[0] = if had_part { 3 } else { 1 };
            let before = (game.magic, game.leadership, game.scroll_capacity, game.map_parts);
            let mut ui = Script { hints, ..Script::keys("23") };
            run(game.visit_castle(&mut ui, at));
            let text = ui.text();
            for told in ["now 7, then 14", "+5 magic power", "+8 magic power, +1000 leadership", "$2000"] {
                assert_eq!(text.contains(told), hints, "{told}");
            }
            assert_eq!(text.contains("already have"), had_part);
            let parts = before.3 + if had_part { 0 } else { 1 };
            let after = (before.0 + 5, before.1, before.2 + 10, parts);
            assert_eq!((game.magic, game.leadership, game.scroll_capacity, game.map_parts), after);
        }
    }

    #[test]
    fn a_siege_needs_an_engine_and_an_army() {
        let (mut game, at) = at_gate(1);
        let mut ui = Script::keys("y");
        run(game.visit_castle(&mut ui, at));
        assert!(ui.text().contains("siege engine"));
        game.siege_engine = true;
        run(game.visit_castle(&mut Script::keys("y"), at));
        assert_eq!(game.ending, Some(Ending::NoArmy));
    }

    #[test]
    fn a_captured_castle_closes_the_contract() {
        let (mut game, at) = at_gate(0);
        game.contracts[0][2] = Some((0, 0));
        game.contract = Some((0, 2));
        let (gold, income) = (game.gold, game.income);
        let won = battle::Outcome { won: true, value: 1000, ..Default::default() };
        run(game.capture_castle(&mut Script::default(), 0, &won, gold));
        assert_eq!(game.tile(at), OWN_CASTLE_GATE);
        assert_eq!((game.gold, game.income), (gold + 1100, income + 1000));
        assert_eq!((game.quests[0], game.map_parts, game.audiences[0]), (3, 1, 2));
        assert_eq!((game.contract, game.contracts[0][2]), (None, None));
    }
}
