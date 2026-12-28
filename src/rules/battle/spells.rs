//! Battle scrolls: BATMAGIC.INC.

use super::damage::{counted, living, most_hit_points};
use super::*;

const TELEPORT: usize = 7;
const MULTIPLY: usize = 8;
const LIGHTNING: usize = 9;
const FROST: usize = 10;
const CLUB: usize = 11;
const RESURRECTION: usize = 12;

impl<U: Ui> Fight<'_, U> {
    /// `MagicMenu`.
    pub(super) async fn cast(&mut self) {
        if !self.battle.may_cast {
            self.ui.notice(self.game, t!("magic.already_cast")).await;
            return;
        }
        if self.game.magic == 0 {
            self.ui.notice(self.game, t!("common.no_magic")).await;
            return;
        }
        let mut window = Window::new(t!("magic.title")).scene(Scene::Scroll);
        for scroll in TELEPORT..SCROLLS {
            let held = self.game.scrolls[scroll];
            window = window.choice(t!("common.name_and_count", name = scroll_name(scroll), count = held));
        }
        let Some(choice) = self.ui.ask(self.game, window).await else { return };
        let scroll = TELEPORT + choice;
        if self.game.scrolls[scroll] == 0 {
            self.ui.notice(self.game, t!("magic.no_magic_now")).await;
            return;
        }
        let careful = self.game.setup.rules.careful_magic;
        let mut aim = None;
        if careful {
            aim = self.choose_cells(scroll).await;
            if aim.is_none() {
                return;
            }
        }
        self.game.scrolls[scroll] -= 1;
        match (scroll, aim) {
            (TELEPORT, Some((from, Some(to)))) => {
                self.relocate(from, to).await;
                self.teleport_from = Some(to);
            }
            (TELEPORT, _) => self.teleport(None).await,
            (MULTIPLY | RESURRECTION, _) => {
                if !self.cast_on_troop(scroll, aim.map(|a| a.0)).await {
                    self.game.scrolls[scroll] += 1;
                    return;
                }
            }
            _ => self.cast_on_enemy(scroll, aim.map(|a| a.0)).await,
        }
        self.battle.may_cast = false;
    }

    /// The cell of a scroll, for Teleport also the place to go to. A wrong cell is
    /// asked for again, and `None` keeps the scroll.
    async fn choose_cells(&mut self, scroll: usize) -> Option<(Pos, Option<Pos>)> {
        let what = match scroll {
            TELEPORT | MULTIPLY | RESURRECTION => Targeting::OwnTroop,
            _ => Targeting::EnemyTroop,
        };
        let at = self.choose_cell(what).await?;
        if scroll == TELEPORT {
            return Some((at, Some(self.choose_cell(Targeting::Place).await?)));
        }
        Some((at, None))
    }

    pub(super) async fn choose_cell(&mut self, what: Targeting) -> Option<Pos> {
        loop {
            let at = self.target(what).await?;
            if !inside(at) {
                continue;
            }
            let cell = self.battle.cell(at);
            let fits = match what {
                Targeting::OwnTroop => is_player(cell),
                Targeting::Place => cell == Cell::Empty,
                Targeting::EnemyTroop | Targeting::Shot => is_enemy(cell),
            };
            if fits {
                return Some(at);
            }
        }
    }

    /// Moves a troop: chosen already for a flight, to be chosen for the scroll.
    /// The original takes turns between choosing a troop and choosing a place,
    /// whether or not the choice was good. So a wrong first pointing of the
    /// scroll moves whatever stands where the last flight or teleport ended.
    pub(super) async fn teleport(&mut self, source: Option<Pos>) {
        let mut place_next = source.is_some();
        if place_next {
            self.teleport_from = source;
        }
        loop {
            let what = if place_next { Targeting::Place } else { Targeting::OwnTroop };
            let Some(at) = self.target(what).await else { return };
            if !place_next {
                if is_player(self.battle.cell(at)) {
                    self.teleport_from = Some(at);
                }
            } else if let Some(from) = self.teleport_from
                && inside(at)
                && self.battle.cell(at) == Cell::Empty
            {
                // With nothing chosen yet in this battle the original reads
                // uninitialised memory; we move nothing and ask on.
                self.relocate(from, at).await;
                self.teleport_from = Some(at);
                return;
            }
            place_next = !place_next;
        }
    }

    /// Multiply and Resurrection. Without a cell chosen before it is asked for, and
    /// a wrong one wastes the scroll. False keeps it: it would do nothing.
    async fn cast_on_troop(&mut self, scroll: usize, aim: Option<Pos>) -> bool {
        let aim = match aim {
            Some(at) => Some(at),
            None => self.target(Targeting::OwnTroop).await,
        };
        let Some(at) = aim else { return true };
        let Cell::Player(slot) = self.battle.cell(at) else { return true };
        let Some(mut unit) = self.battle.player[slot] else { return true };
        let creature = *self.game.creature(unit.species);
        let defense = creature.defense.max(1) as i32;
        let power = self.game.magic as i32;
        let rules = self.game.setup.rules;
        if rules.true_growth {
            let (gift, most) = match scroll {
                MULTIPLY => (power * 30, u16::MAX),
                _ => (power * 50, unit.initial_count),
            };
            let grown = unit.hit_points.saturating_add(gift).min(most_hit_points(&creature, most));
            if grown <= unit.hit_points {
                self.ui.notice(self.game, t!("magic.in_vain")).await;
                return false;
            }
            unit.hit_points = grown;
            unit.count = living(&creature, grown);
        } else if scroll == MULTIPLY {
            unit.hit_points = unit.hit_points.wrapping_add(power * 30);
            unit.count = counted(&creature, unit.hit_points);
        } else {
            let restored = unit.hit_points.wrapping_add(power * 50);
            // The original adds the present number to the restored one.
            let count = (self.battle.count_at(at) as i32).wrapping_add(restored / defense) as u16;
            if unit.initial_count >= count {
                unit.count = count;
                unit.hit_points = restored;
            } else {
                unit.count = unit.initial_count;
                unit.hit_points = defense.wrapping_mul(unit.count as i32);
            }
        }
        if rules.full_strength {
            unit.attack_power = (creature.attack as i32).wrapping_mul(unit.count as i32);
        }
        self.battle.set_count(at, unit.count);
        self.battle.player[slot] = Some(unit);
        self.watch(Event::Grown(at)).await;
        true
    }

    /// Lightning, Frost, Club and Infection, in the same way.
    async fn cast_on_enemy(&mut self, scroll: usize, aim: Option<Pos>) {
        let aim = match aim {
            Some(at) => Some(at),
            None => self.target(Targeting::EnemyTroop).await,
        };
        let Some(at) = aim else { return };
        let Cell::Enemy(slot) = self.battle.cell(at) else { return };
        let power = self.game.magic as i32;
        match scroll {
            LIGHTNING | CLUB => {
                self.ui.cue(Cue::Hit);
                let factor = if scroll == LIGHTNING { 80 } else { 50 };
                self.hurt_enemy(slot, at, power * factor).await;
            }
            FROST => self.battle.frozen = Some(slot),
            _ => self.battle.poison[slot] = 1,
        }
    }
}
