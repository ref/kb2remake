//! Commands of the player: COMBAT.INC and PLAYER.INC.

use super::*;

impl<U: Ui> Fight<'_, U> {
    pub(super) async fn command(&mut self, order: Order) {
        match order {
            Order::Flee => self.result = Some(false),
            Order::EndTurn => self.battle.acted = self.battle.player_count,
            Order::Next => self.next_unit(),
            Order::Move(slot) => {
                if let Some(at) = self.ready(slot) {
                    self.battle.cursor = at;
                    self.move_troop(slot).await;
                    if self.result.is_none() {
                        self.next_unit();
                    }
                }
            }
            Order::Shoot(slot) => {
                if let Some(at) = self.ready(slot)
                    && self.battle.player[slot].is_some_and(|u| u.shots > 0)
                {
                    self.battle.cursor = at;
                    self.shoot(slot, at).await;
                    if self.result.is_none() {
                        self.next_unit();
                    }
                }
            }
            Order::Fly(slot) => {
                if let Some(at) = self.ready(slot)
                    && self.battle.player[slot].is_some_and(|u| u.can_fly)
                {
                    self.battle.cursor = at;
                    self.fly(at).await;
                }
            }
            Order::Cast => self.cast().await,
            Order::Reserve => self.reserve_menu().await,
        }
    }

    /// The place of a troop that may still act.
    fn ready(&self, slot: usize) -> Option<Pos> {
        if slot >= FIGHTING_SLOTS || !self.battle.can_move[slot] {
            return None;
        }
        self.battle.find(Cell::Player(slot))
    }

    /// `NextPlayerUnit`.
    pub(super) fn next_unit(&mut self) {
        if self.battle.acted >= self.battle.player_count {
            return;
        }
        let after = |slot: u8| if slot > 3 { 0 } else { slot + 1 };
        let first = after(self.game.session.battle_slot);
        let mut slot = first;
        while self.battle.player[slot as usize].is_none() || !self.battle.can_move[slot as usize] {
            slot = after(slot);
            if slot == first {
                self.battle.acted = self.battle.player_count;
                self.game.session.battle_slot = slot;
                return;
            }
        }
        self.game.session.battle_slot = slot;
        if let Some(at) = self.battle.find(Cell::Player(slot as usize)) {
            self.battle.cursor = at;
        }
    }

    /// `MovePlayerUnit`.
    async fn move_troop(&mut self, slot: usize) {
        let Some(unit) = self.battle.player[slot] else { return };
        let mut movement = self.game.creature(unit.species).movement;
        let mut at = self.battle.cursor;
        self.battle.acted = self.battle.acted.wrapping_add(1);
        loop {
            self.battle.steps_left = movement;
            match self.ui.step(self.game, &self.battle).await {
                StepOrder::Stop => break,
                StepOrder::Shoot => {
                    if self.battle.player[slot].is_some_and(|u| u.shots > 0) {
                        // Shooting on the way does not count as one more troop.
                        let acted = self.battle.acted;
                        self.shoot(slot, at).await;
                        self.battle.acted = acted;
                        movement = 0;
                    }
                }
                StepOrder::Go((dx, dy)) => {
                    if !DIRECTIONS.contains(&(dx, dy)) {
                        continue;
                    }
                    // A step over the edge is a step onto itself, which ends the move.
                    let next = (at.0 + dx, at.1 + dy);
                    let to = if inside(next) { next } else { at };
                    match self.battle.cell(to) {
                        Cell::Empty => {
                            self.relocate(at, to).await;
                            at = to;
                            movement = movement.wrapping_sub(1);
                        }
                        Cell::Enemy(other) => {
                            self.attack(at, to).await;
                            if self.battle.count_at(to) > 0 && self.battle.retaliations[other] > 0 {
                                self.attack(to, at).await;
                                self.battle.retaliations[other] -= 1;
                            }
                            movement = 0;
                        }
                        Cell::Player(other) => {
                            if self.battle.uncontrolled[other] {
                                self.attack(at, to).await;
                                if self.battle.count_at(to) > 0 {
                                    self.attack(to, at).await;
                                    // The counter of the enemy in the same slot, unchecked.
                                    let left = &mut self.battle.retaliations[other];
                                    *left = left.wrapping_sub(1);
                                }
                            }
                            movement = 0;
                        }
                        Cell::Obstacle(_) => {}
                    }
                }
            }
            if movement == 0 {
                break;
            }
        }
        self.battle.steps_left = 0;
        self.battle.can_move[slot] = false;
    }

    /// `ShootUnit`. Does nothing next to an enemy. The shot is spent before the
    /// target is chosen, so there is no way back.
    async fn shoot(&mut self, slot: usize, from: Pos) {
        if self.battle.adjacent(from, is_enemy).is_some() {
            return;
        }
        if let Some(unit) = &mut self.battle.player[slot] {
            unit.shots = unit.shots.wrapping_sub(1);
        }
        self.battle.acted = self.battle.acted.wrapping_add(1);
        // There is always a target: at worst the shooter wastes the shot on itself.
        loop {
            let Some(at) = self.target(Targeting::Shot).await else { continue };
            match self.battle.cell(at) {
                Cell::Enemy(_) => self.attack(from, at).await,
                // A troop under control is not hit, but the shot is gone.
                Cell::Player(other) => {
                    if self.battle.uncontrolled[other] {
                        self.attack(from, at).await;
                    }
                }
                Cell::Empty | Cell::Obstacle(_) => continue,
            }
            break;
        }
        self.battle.can_move[slot] = false;
    }

    /// The F key. Flying takes no turn. In 1993 it even gives the magic back, and
    /// the next troop is chosen.
    async fn fly(&mut self, from: Pos) {
        if self.game.setup.rules.plain_flight {
            if let Some(to) = self.choose_cell(Targeting::Place).await {
                self.relocate(from, to).await;
                self.teleport_from = Some(to);
            }
            return;
        }
        self.teleport(Some(from)).await;
        self.next_unit();
        self.battle.may_cast = true;
    }
}
