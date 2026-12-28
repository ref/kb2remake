//! Blows: DAMAGE.INC.

use super::*;

/// Species with a way of their own.
const GHOSTS: u8 = 12;
const SERPENTS: u8 = 15;
const VAMPIRES: u8 = 17;
const KNIGHTS: u8 = 19;
const DINOSAURS: u8 = 21;
const DEMONS: u8 = 22;
const DRAGONS: u8 = 23;
const CYCLOPES: u8 = 24;

/// How many blows a troop shrugs off in a battle.
pub(super) fn most_shields(species: u8) -> u8 {
    match species {
        DRAGONS => 6,
        CYCLOPES | FIRST_MUTANT..30 => 4,
        _ => 0,
    }
}

/// `ApplyDamage`: takes hit points away and gives the number killed, 65535
/// when nothing is left.
pub(super) fn apply_damage(defense: u16, damage: i32, hit_points: &mut i32) -> u16 {
    if *hit_points <= damage {
        *hit_points = 0;
        return u16::MAX;
    }
    let defense = defense.max(1) as i32;
    let before = *hit_points;
    let left = before.wrapping_sub(damage);
    *hit_points = left;
    let killed = (before / defense).wrapping_sub(left / defense) as u16;
    // A wounded creature is still alive.
    if before % defense == 0 && killed > 0 && left % defense > 0 { killed - 1 } else { killed }
}

/// The hit points of so many healthy creatures.
pub(super) fn most_hit_points(creature: &Creature, count: u16) -> i32 {
    (creature.defense.max(1) as i32).saturating_mul(count as i32)
}

/// How many creatures are alive, the wounded one too.
pub(super) fn living(creature: &Creature, hit_points: i32) -> u16 {
    let defense = creature.defense.max(1) as i32;
    (hit_points / defense + (hit_points % defense > 0) as i32).clamp(0, u16::MAX as i32) as u16
}

/// As `living`, but the number wraps at 16 bits as in the original.
pub(super) fn counted(creature: &Creature, hit_points: i32) -> u16 {
    let defense = creature.defense.max(1) as i32;
    (hit_points / defense + (hit_points % defense > 0) as i32) as u16
}

/// One side of a blow.
pub(super) struct Side<'a> {
    pub species: u8,
    pub creature: &'a Creature,
    pub hit_points: i32,
}

pub(super) struct Blow {
    pub killed: u16,
    pub resisted: bool,
    /// The demons have halved the defender.
    pub halved: bool,
}

/// What the weapons add to a blow of the troop in `cell`. In 1993 the enemies get
/// it too. Troops out of control still carry the weapons of the hero.
fn weapon_bonus(game: &Game, cell: Cell) -> u16 {
    match cell {
        Cell::Enemy(_) if game.setup.rules.own_weapons => 0,
        _ => game.damage_bonus,
    }
}

/// The damage of a troop in battle, for the screen. `cell` tells the side.
pub fn damage_range(game: &Game, cell: Cell, unit: &Unit) -> (i32, i32) {
    let count = counted(game.creature(unit.species), unit.hit_points);
    troop_damage(game, unit.species, count, weapon_bonus(game, cell))
}

/// The least and the most so many creatures can take off by one blow. What depends
/// on the enemy is left out: serpents and knights may do more, demons may halve a
/// troop.
pub fn troop_damage(game: &Game, species: u8, count: u16, bonus: u16) -> (i32, i32) {
    let full = (game.creature(species).attack as i32).wrapping_mul(count as i32);
    if species == DINOSAURS {
        return (full, full);
    }
    let bonus = bonus as i32;
    let (least, most) = if species == game.weekly_species {
        (full, full)
    } else {
        // The dice of the original take 16 bits.
        let dice = full.wrapping_mul(2) / 3;
        let dice = if game.setup.rules.full_strength { dice } else { dice as u16 as i32 };
        (full / 3, full / 3 + (dice - 1).max(0))
    };
    let times = if species == DRAGONS { 3 } else { 1 };
    ((least + bonus).wrapping_mul(times), (most + bonus).wrapping_mul(times))
}

/// `ResolveStrike`. Changes the hit points of both sides. `large` rolls the dice of
/// very large troops in full. `shrugged` counts the blows the defender has shrugged off.
pub(super) fn strike(
    game_rng: &mut Rng,
    shrugged: &mut u8,
    (bonus, weekly, large): (u16, u8, bool),
    attacker: &mut Side,
    defender: &mut Side,
    attacker_initial: u16,
) -> Blow {
    let count = counted(attacker.creature, attacker.hit_points);
    let attack = attacker.creature.attack as i32;
    let full = attack.wrapping_mul(count as i32);
    let rolled = if attacker.species == weekly {
        full
    } else {
        let dice = full.wrapping_mul(2) / 3;
        let rolled = if large { game_rng.next_large(dice) } else { game_rng.next(dice) };
        rolled.wrapping_add(full / 3)
    };
    let mut damage = (bonus as i32).wrapping_add(rolled);
    let mut halved = false;
    match attacker.species {
        GHOSTS => attacker.hit_points = attacker.hit_points.wrapping_add(damage),
        SERPENTS if !matches!(defender.species, KNIGHTS | DEMONS | DRAGONS) => {
            let least = (defender.creature.defense as i32).wrapping_mul(count as i32);
            damage = damage.max(least);
        }
        VAMPIRES if defender.species != KNIGHTS => {
            let defense = CREATURES[VAMPIRES as usize].defense as i32;
            let grown = attacker.hit_points.wrapping_add(damage);
            attacker.hit_points = if (grown / defense) as u16 > attacker_initial {
                (attacker_initial as i32).wrapping_mul(defense)
            } else {
                grown
            };
        }
        KNIGHTS => damage = damage.max(defender.creature.defense as i32),
        DINOSAURS => damage = full,
        DEMONS => {
            let half = (defender.hit_points as u32 >> 1) as i32;
            if game_rng.next(10) > 5 && half > damage {
                damage = half;
                halved = true;
            }
        }
        DRAGONS => damage = damage.wrapping_mul(3),
        _ => {}
    }
    let resisted = *shrugged < most_shields(defender.species);
    if resisted {
        *shrugged += 1;
        damage = 0;
    }
    let killed = apply_damage(defender.creature.defense, damage, &mut defender.hit_points);
    Blow { killed, resisted, halved }
}

impl<U: Ui> Fight<'_, U> {
    /// `AttackUnit`: the troop on `from` strikes the troop on `to`.
    pub(super) async fn attack(&mut self, from: Pos, to: Pos) {
        let (a_cell, d_cell) = (self.battle.cell(from), self.battle.cell(to));
        let (Some(mut a), Some(mut d)) = (self.battle.unit(a_cell), self.battle.unit(d_cell)) else {
            return;
        };
        self.ui.cue(Cue::Hit);
        let a_creature = *self.game.creature(a.species);
        let d_creature = *self.game.creature(d.species);
        let mut striker =
            Side { species: a.species, creature: &a_creature, hit_points: a.hit_points };
        let mut struck =
            Side { species: d.species, creature: &d_creature, hit_points: d.hit_points };
        let rules = self.game.setup.rules;
        let weapons = (weapon_bonus(self.game, a_cell), self.game.weekly_species, rules.full_strength);
        let shrugged = match &mut self.battle.common_shrugged {
            Some(common) => &mut common[d.species as usize],
            None => &mut d.shrugged,
        };
        let blow = strike(
            &mut self.game.rng,
            shrugged,
            weapons,
            &mut striker,
            &mut struck,
            a.initial_count,
        );
        let grown = striker.hit_points > a.hit_points;
        a.hit_points = striker.hit_points;
        let damage = d.hit_points.saturating_sub(struck.hit_points);
        d.hit_points = struck.hit_points;
        if grown {
            if rules.true_growth {
                // In 1993 the wounded one is not counted.
                a.hit_points = a.hit_points.min(most_hit_points(&a_creature, u16::MAX));
                a.count = living(&a_creature, a.hit_points);
            } else {
                a.count = (a.hit_points / a_creature.defense.max(1) as i32) as u16;
            }
            if rules.full_strength {
                a.attack_power = (a_creature.attack as i32).wrapping_mul(a.count as i32);
            }
            self.battle.set_count(from, a.count);
        }
        let mut killed = blow.killed;
        let mut fallen = None;
        if killed > 0 && killed >= d.count {
            killed = d.count;
            fallen = Some(d_cell);
            self.battle.put(to, Cell::Empty, 0);
        } else if killed > 0 {
            d.count -= killed;
            self.battle.set_count(to, d.count);
            d.attack_power = (d_creature.attack as i32).wrapping_mul(d.count as i32);
        }
        self.battle.set_unit(a_cell, Some(a));
        self.battle.set_unit(d_cell, fallen.is_none().then_some(d));
        match fallen {
            Some(Cell::Player(_)) => self.lose_troop(),
            Some(_) => self.lose_enemy(),
            None => {}
        }
        self.watch(Event::Hit {
            from: Some(from),
            at: to,
            damage,
            killed,
            fallen,
            resisted: blow.resisted,
        })
        .await;
        if blow.halved && !blow.resisted {
            self.watch(Event::Halved(to)).await;
        }
        if grown {
            self.watch(Event::Grown(from)).await;
        }
    }

    fn lose_troop(&mut self) {
        // Troops out of control are not in the count but are taken off it.
        self.battle.player_count = self.battle.player_count.wrapping_sub(1);
        self.battle.acted = self.battle.acted.wrapping_sub(1);
        // With nothing on the field the original hangs in the enemy turn.
        if self.battle.player_count == 0 || self.battle.player_on_field() == 0 {
            self.result = Some(false);
        }
    }

    fn lose_enemy(&mut self) {
        self.battle.enemy_count = self.battle.enemy_count.wrapping_sub(1);
        if self.battle.enemy_count == 0 {
            self.result = Some(true);
        }
    }

    /// Damage by magic or poison to the enemy on `at`: `ReportEnemyLoss`.
    pub(super) async fn hurt_enemy(&mut self, slot: usize, at: Pos, damage: i32) {
        let Some(mut unit) = self.battle.enemy[slot] else { return };
        let creature = *self.game.creature(unit.species);
        let before = unit.hit_points;
        let mut killed = apply_damage(creature.defense, damage, &mut unit.hit_points);
        let damage = before.saturating_sub(unit.hit_points);
        let shown = self.battle.count_at(at);
        let mut fallen = None;
        if killed > 0 && shown <= killed {
            killed = shown;
            fallen = Some(Cell::Enemy(slot));
            self.battle.put(at, Cell::Empty, 0);
            self.battle.enemy[slot] = None;
            self.lose_enemy();
        } else {
            if killed > 0 {
                let left = shown - killed;
                self.battle.set_count(at, left);
                unit.count = unit.count.wrapping_sub(killed);
                unit.attack_power = (creature.attack as i32).wrapping_mul(left as i32);
            }
            self.battle.enemy[slot] = Some(unit);
        }
        self.watch(Event::Hit { from: None, at, damage, killed, fallen, resisted: false }).await;
    }
}
