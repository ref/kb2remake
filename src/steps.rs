//! Turns the arrows into steps on the map. One press is one step; an arrow held
//! for a while makes the hero run until something stops him. Two arrows pressed together make a diagonal
//! step, because many keyboards have no number pad.

use crate::rules::Pos;
use std::collections::VecDeque;

/// Fingers never land together: how long the first arrow waits for the second.
const TOGETHER: f64 = 0.07;
/// Steps remembered while the hero is still on the way.
const MOST: usize = 2;

/// How long an arrow is held before the hero runs.
const RUN_AFTER: f64 = 0.35;

#[derive(Default)]
pub struct Steps {
    pressed: VecDeque<Step>,
    held: Pos,
    /// When the first arrow went down, and when the direction changed last.
    held_since: f64,
    turned: f64,
    /// The hero was stopped: he waits until an arrow is pressed again.
    halted: bool,
}

struct Step {
    to: Pos,
    pressed: f64,
}

impl Steps {
    /// `to` is the direction of the arrows pressed at the moment `now`.
    pub fn press(&mut self, to: Pos, now: f64) {
        if self.halted {
            (self.halted, self.held_since) = (false, now);
        }
        if let Some(last) = self.pressed.back_mut() {
            let across = (last.to.0 == 0) != (to.0 == 0) && (last.to.1 == 0) != (to.1 == 0);
            if across && now - last.pressed < TOGETHER {
                last.to = (last.to.0 + to.0, last.to.1 + to.1);
                return;
            }
        }
        if self.pressed.len() < MOST {
            self.pressed.push_back(Step { to, pressed: now });
        }
    }

    /// `to` is the direction of the arrows that are down in this frame.
    pub fn hold(&mut self, to: Pos, now: f64) {
        if to == self.held {
            return;
        }
        if self.held == (0, 0) {
            self.held_since = now;
        }
        (self.held, self.turned) = (to, now);
    }

    /// The next step, when no second arrow can join it any more.
    pub fn next(&mut self, now: f64) -> Option<Pos> {
        let Some(first) = self.pressed.front() else {
            // Two arrows are never let go together either: a short turn is no turn.
            let runs = self.held != (0, 0) && !self.halted;
            return (runs && now - self.held_since >= RUN_AFTER && now - self.turned >= TOGETHER)
                .then_some(self.held);
        };
        let diagonal = first.to.0 != 0 && first.to.1 != 0;
        if !diagonal && now - first.pressed < TOGETHER {
            return None;
        }
        self.pressed.pop_front().map(|step| step.to)
    }

    /// Stops the hero, even if an arrow is still held.
    pub fn stop(&mut self) {
        self.pressed.clear();
        self.halted = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_press_is_one_step() {
        let mut steps = Steps::default();
        steps.press((1, 0), 1.0);
        assert_eq!(steps.next(1.01), None);
        assert_eq!(steps.next(1.1), Some((1, 0)));
        assert_eq!(steps.next(2.0), None);
    }

    #[test]
    fn two_arrows_together_are_a_diagonal() {
        let mut steps = Steps::default();
        steps.press((0, -1), 1.0);
        steps.press((1, 0), 1.04);
        assert_eq!(steps.next(1.04), Some((1, -1)));
        assert_eq!(steps.next(2.0), None);
    }

    #[test]
    fn a_later_arrow_is_a_turn() {
        let mut steps = Steps::default();
        steps.press((0, -1), 1.0);
        steps.press((1, 0), 1.12);
        steps.press((1, 0), 1.2);
        assert_eq!(steps.next(1.3), Some((0, -1)));
        assert_eq!(steps.next(1.3), Some((1, 0)));
        // More presses than that would carry the hero too far.
        assert_eq!(steps.next(1.3), None);
    }

    #[test]
    fn a_held_arrow_runs_after_a_while_and_until_it_is_let_go() {
        let mut steps = Steps::default();
        steps.press((1, 0), 1.0);
        steps.hold((1, 0), 1.0);
        assert_eq!(steps.next(1.1), Some((1, 0)));
        assert_eq!(steps.next(1.25), None);
        assert_eq!(steps.next(1.4), Some((1, 0)));
        assert_eq!(steps.next(1.55), Some((1, 0)));
        steps.hold((0, 0), 1.6);
        assert_eq!(steps.next(1.7), None);
        // A new press waits again.
        steps.press((1, 0), 2.0);
        steps.hold((1, 0), 2.0);
        assert_eq!(steps.next(2.1), Some((1, 0)));
        assert_eq!(steps.next(2.2), None);
    }

    #[test]
    fn a_stopped_hero_runs_only_after_a_new_press() {
        let mut steps = Steps::default();
        steps.press((1, 0), 1.0);
        steps.hold((1, 0), 1.0);
        steps.stop();
        steps.hold((1, 0), 5.0);
        assert_eq!(steps.next(5.0), None);
        steps.press((0, 1), 6.0);
        steps.hold((0, 1), 6.0);
        assert_eq!(steps.next(6.1), Some((0, 1)));
        assert_eq!(steps.next(6.2), None);
        assert_eq!(steps.next(6.4), Some((0, 1)));
    }

    #[test]
    fn letting_go_of_a_diagonal_gives_no_straight_step() {
        let mut steps = Steps::default();
        steps.hold((1, -1), 1.0);
        assert_eq!(steps.next(1.5), Some((1, -1)));
        steps.hold((1, 0), 1.6);
        assert_eq!(steps.next(1.62), None);
        steps.hold((0, 0), 1.64);
        assert_eq!(steps.next(2.0), None);
    }
}
