//! The enemy turn: ENEMYAI.INC. The pathfinding is greedy: every step goes to
//! the neighbour nearest to the target, and the choices between equal ones are
//! those of the original, slips included.

use super::*;

/// Cost of a cell that cannot be stepped on.
const BLOCKED: u8 = 255;
/// The original can dance away from the player forever.
const ESCAPE_ATTEMPTS: u32 = 16;

fn distance(a: Pos, b: Pos) -> u8 {
    ((a.0 - b.0).abs() + (a.1 - b.1).abs()) as u8
}

/// `TEnemyAIState`: kept from one enemy to the next within a turn.
#[derive(Default)]
pub(super) struct Plan {
    /// The cell of the enemy and of its target when the costs were made.
    pub at: Pos,
    pub target: Pos,
    costs: [[u8; ROWS]; COLUMNS],
    /// Three neighbours, the last one the best. Not cleared between steps.
    candidates: [Pos; 3],
    pub best: Pos,
    /// Rank of the previous choice: a step must not be worse.
    pub previous: u8,
    pub steps: u8,
    /// A neighbouring troop that a careful step has turned to.
    noticed: Option<usize>,
}

impl Plan {
    /// `BuildCostMap`: the distance to the target from every free cell.
    pub fn aim(&mut self, battle: &Battle, at: Pos, target: Pos) {
        (self.at, self.target) = (at, target);
        for (x, y) in cells() {
            let far = distance(target, (x, y));
            let open = far == 0 || battle.cell((x, y)) == Cell::Empty;
            self.costs[x as usize][y as usize] = if open { far } else { BLOCKED };
        }
    }

    /// `ChooseStep`: picks `best` among the neighbours of `from` and tells
    /// whether there is someone to strike.
    pub fn choose(&mut self, battle: &Battle, careful: bool, (x, y): Pos) -> bool {
        let mut ranks = [100u8; 3];
        let c = &mut self.candidates;
        for dy in -1..=1 {
            for dx in -1..=1 {
                // The first candidate is overwritten even by cells that do not
                // qualify, and may be chosen below.
                c[0] = (x + dx, y + dy);
                if (dx, dy) == (0, 0) || !inside(c[0]) {
                    continue;
                }
                let cost = self.costs[c[0].0 as usize][c[0].1 as usize];
                if ranks[0] < cost {
                    continue;
                }
                ranks[0] = cost;
                for i in 0..2 {
                    if ranks[i] < ranks[i + 1] {
                        ranks.swap(i, i + 1);
                        c.swap(i, i + 1);
                    }
                }
            }
        }
        let diagonal = |p: Pos| p.0 != x && p.1 != y;
        if careful && ranks[2] > self.previous {
            match battle.adjacent((x, y), is_player) {
                Some(victim) => {
                    if let Cell::Player(slot) = battle.cell(victim) {
                        self.noticed = Some(slot);
                    }
                    self.best = victim;
                    ranks[2] = 0;
                }
                None => {
                    self.best = (x, y);
                    self.steps = 1;
                }
            }
        } else {
            self.best = if ranks[2] < ranks[1] || diagonal(c[2]) {
                c[2]
            } else if diagonal(c[1]) {
                c[1]
            } else if ranks[1] != ranks[0] {
                c[2]
            } else if diagonal(c[0]) {
                c[0]
            } else {
                c[1]
            };
        }
        self.previous = ranks[2];
        ranks[2] == 0
    }
}

/// What a shooter does with its turn.
enum Volley {
    Done,
    /// It could not get away and walks up to this troop.
    Trapped(usize),
}

impl<U: Ui> Fight<'_, U> {
    /// `EnemyPhase`.
    pub(super) async fn enemy_phase(&mut self) {
        self.watch(Event::EnemyPhase(true)).await;
        self.battle.can_move = [true; ARMY_SLOTS];
        for slot in 0..FIGHTING_SLOTS {
            if let Some(unit) = self.battle.player[slot] {
                self.battle.retaliations[slot] = self.game.creature(unit.species).retaliations();
            }
        }
        let mut plan = Plan::default();
        for slot in 0..5 {
            self.enemy_turn(slot, &mut plan).await;
            if self.result == Some(false) || self.battle.enemy_count == 0 {
                return;
            }
        }
        self.battle.can_move = [true; ARMY_SLOTS];
        for slot in 0..5 {
            if let Some(unit) = self.battle.enemy[slot] {
                self.battle.retaliations[slot] = self.game.creature(unit.species).retaliations();
            }
        }
        self.battle.acted = 0;
        self.battle.may_cast = true;
        self.round_start = true;
        self.watch(Event::EnemyPhase(false)).await;
    }

    async fn enemy_turn(&mut self, slot: usize, plan: &mut Plan) {
        if self.battle.enemy[slot].is_none() {
            return;
        }
        let Some(at) = self.battle.find(Cell::Enemy(slot)) else { return };
        if self.battle.frozen == Some(slot) {
            self.battle.frozen = None;
            self.watch(Event::Frozen(at)).await;
            return;
        }
        if !self.suffer_poison(slot, at).await {
            return;
        }
        let Some(unit) = self.battle.enemy[slot] else { return };
        let mut preferred = self.preferred_targets(unit.species);
        let Some(first) = preferred.into_iter().flatten().next() else { return };
        let movement = self.game.creature(unit.species).movement;

        if unit.can_fly {
            plan.noticed = None;
            self.fly_at(slot, first, plan).await;
            // A neighbour noticed on the way replaces the first target.
            preferred[0] = plan.noticed.or(preferred[0]);
        } else if unit.shots > 0 {
            match self.shooter_turn(slot, first, plan).await {
                Volley::Done => {}
                Volley::Trapped(victim) => {
                    self.aim(plan, slot, victim);
                    self.attack_run(movement, plan).await;
                }
            }
            return;
        }
        self.choose_target(slot, preferred, movement, plan);
        self.attack_run(movement, plan).await;
    }

    /// Poison: nothing on the first turn, then 30 and 50 times the magic, and
    /// the last blow takes the turn. Gives false when the enemy may not act.
    async fn suffer_poison(&mut self, slot: usize, at: Pos) -> bool {
        let (factor, next) = match self.battle.poison[slot] {
            0 => return true,
            1 => (0, 2),
            2 => (30, 3),
            _ => (50, 0),
        };
        if factor > 0 {
            self.watch(Event::Poisoned(at)).await;
            self.hurt_enemy(slot, at, self.game.magic as i32 * factor).await;
        }
        self.battle.poison[slot] = next;
        // The original goes on to move an enemy that the poison has killed.
        next != 0 && self.battle.enemy[slot].is_some()
    }

    /// Whom to go for, best first: its own kind or the strongest shooter,
    /// whichever hits harder, and then the strongest of all.
    pub(super) fn preferred_targets(&self, species: u8) -> [Option<usize>; 3] {
        let players = &self.battle.player[..FIGHTING_SLOTS];
        let troops = || players.iter().enumerate().filter_map(|(i, u)| u.map(|u| (i, u)));
        let power = |i: usize| players[i].map_or(0, |u| u.attack_power);
        let mut kin = troops().find(|(_, u)| u.species == species).map(|(i, _)| i);
        let mut shooter: Option<usize> = None;
        for (i, unit) in troops().filter(|(_, u)| u.shots > 0) {
            if shooter.is_none_or(|best| power(best) < unit.attack_power) {
                shooter = Some(i);
            }
        }
        if let (Some(a), Some(b)) = (kin, shooter)
            && power(a) < power(b)
        {
            (kin, shooter) = (Some(b), Some(a));
        }
        // In 1993 the best power is kept in a word, so large ones are cut.
        let full = self.game.setup.rules.full_strength;
        let (mut strongest, mut best) = (None, 0);
        for (i, unit) in troops() {
            if unit.attack_power > best {
                let kept = if full { unit.attack_power } else { unit.attack_power as u16 as i32 };
                (strongest, best) = (Some(i), kept);
            }
        }
        let list = [kin, shooter, strongest];
        if list == [None; 3] {
            // The original hangs when nobody is worth attacking.
            return [troops().map(|(i, _)| i).next(), None, None];
        }
        list
    }

    fn aim(&self, plan: &mut Plan, slot: usize, victim: usize) {
        let at = self.battle.find(Cell::Enemy(slot));
        let target = self.battle.find(Cell::Player(victim));
        if let (Some(at), Some(target)) = (at, target) {
            plan.aim(&self.battle, at, target);
        }
    }

    /// `ChooseFlight`: a flyer that is not next to its target lands by it.
    async fn fly_at(&mut self, slot: usize, victim: usize, plan: &mut Plan) {
        self.aim(plan, slot, victim);
        plan.previous = distance(plan.target, plan.at);
        if plan.choose(&self.battle, true, plan.at) {
            return;
        }
        let (tx, ty) = plan.target;
        let landing = (1..=COLUMNS as i32)
            .flat_map(|r| {
                (-r..=r).flat_map(move |dy| (-r..=r).map(move |dx| (tx + dx, ty + dy)))
            })
            .find(|&p| inside(p) && self.battle.cell(p) == Cell::Empty);
        if let Some(to) = landing {
            self.relocate(plan.at, to).await;
        }
    }

    /// Leaves `plan` aimed at the first target within reach, or else at the
    /// neighbour of a slow troop, or at the first target.
    fn choose_target(
        &self,
        slot: usize,
        preferred: [Option<usize>; 3],
        movement: u8,
        plan: &mut Plan,
    ) {
        for victim in preferred.into_iter().flatten() {
            self.aim(plan, slot, victim);
            plan.steps = movement;
            let mut from = plan.at;
            loop {
                if plan.choose(&self.battle, false, from) {
                    return;
                }
                plan.steps = plan.steps.wrapping_sub(1);
                from = plan.best;
                if plan.steps == 0 {
                    break;
                }
            }
        }
        if movement == 1
            && let Some(near) = self.battle.adjacent(plan.at, is_player)
            && let Cell::Player(victim) = self.battle.cell(near)
        {
            self.aim(plan, slot, victim);
        } else if let Some(first) = preferred.into_iter().flatten().next() {
            self.aim(plan, slot, first);
        }
    }

    async fn attack_run(&mut self, movement: u8, plan: &mut Plan) {
        let mut at = plan.at;
        plan.steps = movement;
        loop {
            self.battle.steps_left = plan.steps;
            plan.previous = distance(plan.target, at);
            if plan.choose(&self.battle, true, at) {
                let to = plan.best;
                self.attack(at, to).await;
                if self.result == Some(false) {
                    break;
                }
                if self.battle.count_at(to) > 0
                    && let Cell::Player(victim) = self.battle.cell(to)
                    && self.battle.retaliations[victim] > 0
                {
                    self.attack(to, at).await;
                    self.battle.retaliations[victim] -= 1;
                }
                plan.steps = 1;
            } else {
                // A slip of the choice may point at a troop or off the field,
                // which breaks the original: such a step is not taken. Onto an
                // obstacle it walks, and the obstacle is gone.
                let to = plan.best;
                if inside(to) && matches!(self.battle.cell(to), Cell::Empty | Cell::Obstacle(_)) {
                    self.relocate(at, to).await;
                    at = to;
                }
            }
            plan.steps = plan.steps.wrapping_sub(1);
            if plan.steps == 0 {
                break;
            }
        }
        self.battle.steps_left = 0;
    }

    /// `ShooterTurn`: steps away from neighbours and shoots.
    async fn shooter_turn(&mut self, slot: usize, victim: usize, plan: &mut Plan) -> Volley {
        self.aim(plan, slot, victim);
        let Some(unit) = self.battle.enemy[slot] else { return Volley::Done };
        let reach = self.game.creature(unit.species).movement as i32 - 1;
        let mut at = plan.at;
        for attempt in 0.. {
            let Some(mut near) = self.battle.adjacent(at, is_player) else { break };
            let goal = (-reach..=reach)
                .flat_map(|dx| (-reach..=reach).map(move |dy| (dx, dy)))
                .find(|&(dx, dy)| {
                    let to = (at.0 + dx, at.1 + dy);
                    inside(to)
                        && self.battle.adjacent(to, is_player).is_none()
                        && self.battle.cell(to) == Cell::Empty
                });
            if let Some((mut dx, mut dy)) = goal.filter(|_| attempt < ESCAPE_ATTEMPTS) {
                // A step into an occupied cell is lost, and the rest go on from
                // where the troop is, unless a troop of the player is at hand.
                let mut caught = false;
                while !caught && (dx, dy) != (0, 0) {
                    let step = (dx.signum(), dy.signum());
                    (dx, dy) = (dx - step.0, dy - step.1);
                    let next = (at.0 + step.0, at.1 + step.1);
                    if inside(next) && self.battle.cell(next) == Cell::Empty {
                        self.relocate(at, next).await;
                        at = next;
                    } else if let Some(found) = self.battle.adjacent(at, is_player) {
                        near = found;
                        caught = true;
                    }
                }
                if !caught {
                    continue;
                }
            }
            if let Cell::Player(other) = self.battle.cell(near) {
                return Volley::Trapped(other);
            }
            return Volley::Done;
        }
        self.attack(at, plan.target).await;
        if let Some(unit) = &mut self.battle.enemy[slot] {
            unit.shots = unit.shots.wrapping_sub(1);
        }
        Volley::Done
    }
}
