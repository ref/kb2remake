//! The army on the map (ARMY.INC): what each troop of the line is worth and the
//! exchange with the reserve. Castle garrisons are exchanged the same way.

use super::*;

// Keys of the complaints.
pub(super) const NO_SUCH_TROOPS: &str = "army.no_such";
pub(super) const LINE_FULL: &str = "army.line_full";
pub(super) const RESERVE_FULL: &str = "army.reserve_full";

/// Keys of the army slots.
const KEYS: [char; ARMY_SLOTS] = ['1', '2', '3', '4', '5', '6', '7', '8', '9', '0'];

/// `TransferArrangement` from the reserve side. Without a row it is the turn of the
/// sixth troop itself.
fn call_up(
    army: &mut [Option<Stack>; ARMY_SLOTS],
    row: Option<usize>,
    sixth: &mut Option<Stack>,
) -> Result<(), &'static str> {
    row.map_or(*sixth, |row| army[row]).ok_or(NO_SUCH_TROOPS)?;
    let free = army[..FIGHTING_SLOTS].iter().position(Option::is_none).ok_or(LINE_FULL)?;
    // The sixth troop takes the first place, whose troop moves on.
    let row = row.unwrap_or(0);
    army[free] = army[row];
    army[row] = sixth.take();
    Ok(())
}

/// The line side of `TransferArrangement` and of `TransferGarrison`: a troop goes over
/// to the other side, or waits in the sixth place. It never joins alike troops.
pub(super) fn send_over(
    troop: &mut Option<Stack>,
    side: &mut [Option<Stack>],
    sixth: &mut Option<Stack>,
) -> Result<(), &'static str> {
    if troop.is_none() {
        return Err(NO_SUCH_TROOPS);
    }
    let place = side.iter_mut().chain([sixth]).find(|p| p.is_none()).ok_or(RESERVE_FULL)?;
    *place = troop.take();
    Ok(())
}

impl Game {
    /// `ArmyOverview`, the A key on the map.
    pub async fn arrange_army<U: Ui>(&mut self, ui: &mut U) {
        if !self.has_an_army() {
            ui.tell(self, Window::new(t!("army.title")).line(t!("army.none"))).await;
            return;
        }
        // A troop sent to a full reserve waits in the sixth place. Left there on
        // leaving it is lost in 1993, else it goes back to the line.
        let mut sixth = None;
        let mut marked = 0;
        loop {
            let (mut window, places) = self.army_window(sixth, ui.shows_hints());
            window.marked = marked;
            let Some((n, dismissed)) = ui.ask_or_dismiss(self, window).await else { break };
            marked = n;
            if dismissed {
                let mut troop = places[n].map_or(sixth, |slot| self.army[slot]);
                self.dismiss(ui, &mut troop).await;
                *places[n].map_or(&mut sixth, |slot| &mut self.army[slot]) = troop;
                if sixth.is_none() && self.army.iter().all(Option::is_none) {
                    self.army_ready = false;
                    return;
                }
                continue;
            }
            let moved = match places[n] {
                Some(slot) if slot < FIGHTING_SLOTS => {
                    let (line, reserve) = self.army.split_at_mut(FIGHTING_SLOTS);
                    send_over(&mut line[slot], reserve, &mut sixth)
                }
                row => call_up(&mut self.army, row, &mut sixth),
            };
            if let Err(text) = moved {
                ui.notice(self, t!(text)).await;
            }
        }
        // It came from the line and left a free place there.
        if self.setup.rules.safe_exchange
            && let Some(free) = self.army.iter().position(Option::is_none)
        {
            self.army[free] = sixth;
        }
    }

    /// The whole army as one table, and the slot behind every row.
    fn army_window(&self, sixth: Option<Stack>, ranges: bool) -> (Window, Vec<Option<usize>>) {
        let (line, reserve) = self.army.split_at(FIGHTING_SLOTS);
        let window = Window::new(t!("army.title"));
        let help = t!("army.help");
        let sides = [(t!("army.line"), line), (t!("army.reserve"), reserve)];
        self.exchange_table(window, help, sides, sixth, ranges)
    }

    /// Two sides of an exchange as one table, and the slot behind every row: 0-4
    /// of the first side, 5-9 of the second one. The troop without a slot is the
    /// one in the sixth place. With `ranges` a blow is shown from the least to the most.
    pub(super) fn exchange_table(
        &self,
        mut window: Window,
        help: &'static str,
        sides: [(&str, &[Option<Stack>]); 2],
        sixth: Option<Stack>,
        ranges: bool,
    ) -> (Window, Vec<Option<usize>>) {
        window.columns = vec![
            "",
            t!("army.count"),
            t!("army.attack"),
            t!("army.defense"),
            t!("army.state"),
        ];
        window.help = Some(help);
        let mut places = vec![];
        for (side, (name, stacks)) in sides.into_iter().enumerate() {
            let empty = stacks.iter().all(Option::is_none);
            window = window.heading(if empty { t!("army.empty", side = name) } else { name.into() });
            for (n, stack) in stacks.iter().enumerate() {
                if let Some(stack) = *stack {
                    // The keys belong to the slots: 1-5 and 6-9, 0.
                    let slot = side * FIGHTING_SLOTS + n;
                    window = self.troop_row(window, KEYS[slot], stack, ranges);
                    places.push(Some(slot));
                }
            }
        }
        if let Some(stack) = sixth {
            window = window.heading(if self.setup.rules.safe_exchange { t!("army.waits") } else { t!("army.waiting") });
            window = self.troop_row(window, 'x', stack, ranges);
            places.push(None);
        }
        (window, places)
    }

    fn troop_row(&self, window: Window, key: char, stack: Stack, ranges: bool) -> Window {
        let creature = self.creature(stack.species);
        let count = stack.count as i32;
        let mutant = stack.species >= FIRST_MUTANT;
        let rebel = !mutant && count > self.total_leadership() / creature.defense as i32;
        let state = if mutant {
            t!("army.weeks_left", weeks = creature.weeks_left())
        } else if rebel {
            t!("army.rebels").into()
        } else {
            t!("army.obeys").into()
        };
        let attack = if ranges {
            let (least, most) = battle::troop_damage(self, stack.species, stack.count, self.damage_bonus);
            if least == most { most.to_string() } else { format!("{least}-{most}") }
        } else {
            count.wrapping_mul(creature.attack as i32).to_string()
        };
        let cells = vec![
            creature_name(stack.species).to_string(),
            count.to_string(),
            attack,
            count.wrapping_mul(creature.defense as i32).to_string(),
            state,
        ];
        window.row(key, Some(Scene::Creature(stack.species)), cells, rebel)
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::{Script, run, stack};
    use super::*;

    #[test]
    fn the_army_shows_the_damage_of_a_battle() {
        let mut game = Game::new(0, 1);
        (game.weekly_species, game.damage_bonus) = (3, 500);
        game.army[0] = stack(0, 60);
        let shown = |ranges| format!("{:?}", game.army_window(None, ranges).0);
        assert!(shown(true).contains("\"520-559\""), "{}", shown(true));
        assert!(shown(false).contains("\"60\"") && !shown(false).contains("520"));
    }

    #[test]
    fn troops_go_to_the_reserve_and_back() {
        let mut game = Game::new(0, 1);
        game.army_ready = true;
        game.army[0] = stack(0, 10);
        game.army[1] = stack(1, 20);
        let mut ui = Script::keys("1\u{1b}");
        run(game.arrange_army(&mut ui));
        assert_eq!((game.army[0], game.army[5]), (None, stack(0, 10)));
        let text = ui.text();
        assert!(text.contains("Peasants | 10 | 10 | 20 | under control"), "{text}");
        assert!(text.contains("Reserve: nobody") && text.contains("Reserve\n"));
        run(game.arrange_army(&mut Script::keys("6")));
        assert_eq!(game.army[..2], [stack(0, 10), stack(1, 20)]);
        assert!(game.army[5].is_none());
    }

    #[test]
    fn troops_are_dismissed_from_the_line_and_from_the_reserve() {
        let mut game = Game::new(0, 1);
        game.army_ready = true;
        (game.army[0], game.army[5]) = (stack(0, 10), stack(1, 20));
        run(game.arrange_army(&mut Script::keys("d6n")));
        assert_eq!(game.army[5], stack(1, 20));
        run(game.arrange_army(&mut Script::keys("d6y")));
        assert!(game.army[5].is_none() && game.army[0].is_some() && game.army_ready);
        // Without troops the window closes.
        let mut ui = Script::keys("d1y");
        run(game.arrange_army(&mut ui));
        assert!(!game.has_an_army() && !game.army_ready);
        assert_eq!(ui.seen.len(), 2);
    }

    #[test]
    fn a_waiting_troop_can_be_dismissed() {
        let mut game = full_army();
        run(game.arrange_army(&mut Script::keys("1dxy")));
        assert!(game.army[0].is_none());
        assert_eq!(game.army.iter().flatten().count(), 9);
    }

    fn full_army() -> Game {
        let mut game = Game::new(0, 1);
        game.army_ready = true;
        for (slot, place) in game.army.iter_mut().enumerate() {
            *place = stack(slot as u8, 1);
        }
        game
    }

    #[test]
    fn a_full_reserve_takes_one_more_troop_and_loses_it_only_in_1993() {
        let mut game = full_army();
        game.setup = Setup::CLASSIC;
        run(game.arrange_army(&mut Script::keys("1")));
        assert!(game.army[0].is_none());
        assert_eq!(game.army.iter().flatten().count(), 9);
        let mut game = full_army();
        let before = game.army;
        run(game.arrange_army(&mut Script::keys("1")));
        assert_eq!(game.army, before);
    }

    #[test]
    fn the_sixth_place_lets_full_sides_exchange_troops() {
        let mut game = full_army();
        run(game.arrange_army(&mut Script::keys("16")));
        assert_eq!((game.army[0], game.army[5]), (stack(5, 1), stack(0, 1)));
        let mut game = full_army();
        run(game.arrange_army(&mut Script::keys("1x")));
        assert_eq!(game.army.iter().flatten().count(), 10);
    }

    #[test]
    fn without_an_army_there_is_nothing_to_show() {
        // In 1993 troops that do not count as an army are not shown either.
        for (setup, troops, shown) in [
            (Setup::CLASSIC, stack(0, 10), false),
            (Setup::MODERN, stack(0, 10), true),
            (Setup::MODERN, None, false),
        ] {
            let mut game = Game::with_setup(0, 1, setup);
            game.army[0] = troops;
            let mut ui = Script::default();
            run(game.arrange_army(&mut ui));
            assert_eq!(ui.text().contains("You have no army!"), !shown);
        }
    }
}
