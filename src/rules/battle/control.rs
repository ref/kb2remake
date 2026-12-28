//! Troops above the leadership limit: `CheckLeadership` and `UncontrolledTurn`.

use super::*;

impl<U: Ui> Fight<'_, U> {
    /// Counts the troops that obey. Mutants always do.
    pub(super) fn check_leadership(&mut self) {
        self.battle.player_count = 0;
        for slot in 0..FIGHTING_SLOTS {
            let Some(unit) = self.battle.player[slot] else { continue };
            let rebel = unit.species < FIRST_MUTANT
                && unit.count > self.game.leadership_limit(unit.species);
            self.battle.uncontrolled[slot] = rebel;
            if !rebel {
                self.battle.player_count += 1;
            }
        }
    }

    /// Rebels attack a neighbour, their own side first, or wander about.
    pub(super) async fn uncontrolled_turn(&mut self) {
        for slot in 0..FIGHTING_SLOTS {
            let Some(unit) = self.battle.player[slot] else { continue };
            if !self.battle.uncontrolled[slot] {
                continue;
            }
            self.battle.can_move[slot] = false;
            let mut movement = self.game.creature(unit.species).movement;
            let Some(mut at) = self.battle.find(Cell::Player(slot)) else { continue };
            loop {
                let victim = self
                    .battle
                    .adjacent(at, is_player)
                    .or_else(|| self.battle.adjacent(at, is_enemy));
                if let Some(to) = victim {
                    self.attack(at, to).await;
                    if self.battle.count_at(to) > 0 {
                        self.attack(to, at).await;
                    }
                    break;
                }
                let Some(to) = self.wander(at) else { break };
                movement = movement.wrapping_sub(1);
                self.battle.steps_left = movement;
                self.relocate(at, to).await;
                at = to;
                if movement == 0 {
                    break;
                }
            }
            self.battle.steps_left = 0;
        }
        self.round_start = false;
    }

    /// A random free neighbour. The upper left one is never picked, and the
    /// original hangs when there is no other: then the troop stays.
    fn wander(&mut self, (x, y): Pos) -> Option<Pos> {
        let mut pick = self.game.rng.next(10) as usize;
        let mut step = (1, 1);
        for _ in 0..16 {
            pick += 1;
            match CLOCKWISE.get(pick) {
                Some(&next) => step = next,
                None => pick = 0,
            }
            let to = (x + step.0, y + step.1);
            if inside(to) && self.battle.cell(to) == Cell::Empty {
                return Some(to);
            }
        }
        None
    }
}
