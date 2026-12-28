//! The reserve during a battle: the A key of RESERVES.INC.

use super::*;

impl<U: Ui> Fight<'_, U> {
    /// `ReserveMenu`. Only troops of the first column can leave the field.
    pub(super) async fn reserve_menu(&mut self) {
        let mut from_reserve = false;
        loop {
            let fighting: Vec<usize> = (0..ROWS as i32)
                .filter_map(|y| match self.battle.cell((0, y)) {
                    Cell::Player(slot) => Some(slot),
                    _ => None,
                })
                .collect();
            let waiting: Vec<usize> =
                (FIGHTING_SLOTS..ARMY_SLOTS).filter(|&i| self.battle.player[i].is_some()).collect();
            let (shown, other, other_title, switch) = if from_reserve {
                (&waiting, &fighting, t!("battle.fighting"), t!("battle.show_fighting"))
            } else {
                (&fighting, &waiting, t!("battle.waiting"), t!("battle.show_waiting"))
            };
            let title = if from_reserve { t!("battle.bring") } else { t!("battle.send") };
            let mut window = Window::new(title).line(other_title);
            for &slot in other {
                window = window.line(self.describe(slot));
            }
            for &slot in shown {
                window = window.choice(self.describe(slot));
            }
            let Some(choice) = self.ui.ask(self.game, window.keyed('\t', switch)).await else {
                break;
            };
            match shown.get(choice) {
                None => from_reserve = !from_reserve,
                Some(&slot) if from_reserve => self.bring_in(slot),
                Some(&slot) => self.send_back(slot),
            }
        }
        self.battle.player_count = self.battle.player_on_field();
        if self.game.setup.rules.one_act_a_round {
            self.recount_acted();
        }
        if self.battle.player_count == 0 {
            self.result = Some(false);
        }
    }

    /// The round goes on while a troop on the field may still act. In 1993 a troop
    /// that had acted stayed in the count after it left, and another troop lost
    /// its turn.
    fn recount_acted(&mut self) {
        let acted = (0..FIGHTING_SLOTS)
            .filter(|&i| !self.battle.can_move[i] && self.battle.find(Cell::Player(i)).is_some());
        self.battle.acted = acted.count() as u8;
    }

    fn describe(&self, slot: usize) -> String {
        match self.battle.player[slot] {
            Some(unit) => t!("common.name_and_count", name = creature_name(unit.species), count = unit.count),
            None => String::new(),
        }
    }

    pub(super) fn bring_in(&mut self, from: usize) {
        let Some(slot) = (0..FIGHTING_SLOTS).find(|&i| self.battle.player[i].is_none()) else {
            return;
        };
        let free = (0..ROWS as i32).find(|&y| self.battle.cell((0, y)) == Cell::Empty);
        let (Some(y), Some(unit)) = (free, self.battle.player[from]) else { return };
        self.battle.player[slot] = Some(unit);
        self.battle.player[from] = None;
        self.carry_mark(from, slot);
        self.battle.put((0, y), Cell::Player(slot), unit.count);
        self.battle.player_count = self.battle.player_count.wrapping_add(1);
    }

    /// Whether a troop has acted goes with it. In 1993 the mark stayed with the
    /// place, so one troop could act several times in a round.
    fn carry_mark(&mut self, from: usize, to: usize) {
        if self.game.setup.rules.one_act_a_round {
            self.battle.can_move[to] = self.battle.can_move[from];
        }
    }

    pub(super) fn send_back(&mut self, from: usize) {
        let Some(slot) = (FIGHTING_SLOTS..ARMY_SLOTS).find(|&i| self.battle.player[i].is_none())
        else {
            return;
        };
        let Some(at) = self.battle.find(Cell::Player(from)) else { return };
        self.battle.player[slot] = self.battle.player[from].take();
        self.carry_mark(from, slot);
        self.battle.put(at, Cell::Empty, 0);
        self.battle.player_count = self.battle.player_count.wrapping_sub(1);
    }
}
