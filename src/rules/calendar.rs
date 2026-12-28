//! The end of a week, ported from CALENDAR.INC.

use super::*;

impl Game {
    /// How many weeks the whole game may last.
    pub fn week_limit(&self) -> i32 {
        WEEK_LIMITS[(6 - self.difficulty) as usize]
    }
    /// The number of this week, from 1.
    pub fn week(&self) -> i32 {
        self.week_limit() - self.weeks + 1
    }

    pub async fn end_week<U: Ui>(&mut self, ui: &mut U) {
        self.days = WEEK_DAYS;
        self.weeks -= 1;
        if self.weeks == 0 {
            self.ending = Some(Ending::OutOfTime);
            return;
        }
        self.gold = self.gold.wrapping_add(self.income);
        self.ritual_power = self.magic;
        self.session.time_stopped = 0;
        let (payroll, left) = self.pay_army();
        let mut report = Window::new(t!("week.title"))
            .fact(t!("week.gold"), format!("${}", self.gold))
            .fact(t!("hero.income"), format!("${}", self.income))
            .fact(t!("hero.wages"), format!("${payroll}"));
        let gone: Vec<String> =
            left.into_iter().map(|species| t!("week.left", name = creature_name(species))).collect();
        if !gone.is_empty() {
            report.note = Some(gone.join("\n"));
        }
        self.gold -= payroll;
        self.lose_empty_castles();
        ui.tell(self, report).await;

        let species = self.rng.next(24) as u8;
        self.weekly_species = species;
        let mut news = Window::new(t!("week.rise", name = creature_name(species)))
            .scene(Scene::Creature(species))
            .line(t!("week.stars"));
        for dwelling in self.islands.iter_mut().flat_map(|i| &mut i.dwellings) {
            if dwelling.species == species {
                dwelling.count = DWELLING_CAPACITIES[species as usize];
            }
        }
        let restock = self.session.restock_due;
        self.session.restock_due = !restock;
        if restock {
            // The last island and the fifth towns are never chosen, as in the
            // original.
            let slot = self.rng.next(4) as usize;
            let island = self.rng.next(4) as usize;
            let town = &mut self.islands[island].towns[slot];
            town.workers = WORKER_CAPACITIES[island][slot];
            news = news.line(t!("week.workers", name = town_name(town.name)));
        }
        self.reinforce_enemy();
        self.move_ritual_stone();
        self.leadership_bonus = 0;
        ui.tell(self, news).await;
    }

    /// Pays the wages. While they cannot be paid the most expensive troop
    /// leaves and returns a part of its price. Mutants grow older on every
    /// pass, so troops leaving shorten their lives, as in the original.
    fn pay_army(&mut self) -> (i32, Vec<u8>) {
        let mut left = vec![];
        loop {
            let (mut payroll, mut largest, mut largest_slot) = (0i32, 0, 0);
            for slot in 0..ARMY_SLOTS {
                let Some(stack) = self.army[slot] else { continue };
                if stack.species < FIRST_MUTANT {
                    let cost = self.wage(stack);
                    if cost > largest {
                        (largest, largest_slot) = (cost, slot);
                    }
                    payroll += cost;
                } else if self.creature(stack.species).weeks_left() == 1 {
                    self.army[slot] = None;
                    left.push(stack.species);
                } else {
                    let price = self.creature(stack.species).price;
                    let weeks = (price as u8).wrapping_sub(1) as u16;
                    self.creature_mut(stack.species).price = price & 0xff00 | weeks;
                }
            }
            if payroll > self.gold {
                if let Some(stack) = self.army[largest_slot].take() {
                    let price = self.creature(stack.species).price as i32;
                    self.gold += price.wrapping_mul(stack.count as i32) / 100;
                    payroll -= largest;
                    left.push(stack.species);
                }
                if self.gold > payroll {
                    return (payroll, left);
                }
                if largest > 0 {
                    continue;
                }
            }
            // The original repeats while the gold is not above the wages, and
            // so hangs when they are equal. We go on instead.
            return (payroll, left);
        }
    }

    /// `LoseEmptyCastles`: a castle without a garrison is taken back.
    fn lose_empty_castles(&mut self) {
        for island in 0..ISLANDS {
            for slot in 0..5 {
                let castle = &self.islands[island].castles[slot];
                if !castle.owned || castle.stacks.iter().any(Option::is_some) {
                    continue;
                }
                let at = castle.at;
                // The original draws the gate on the current island, not on
                // the island of the castle.
                self.set(at, CASTLE_GATE);
                self.income -= ISLAND_FACTORS[island] * 20;
                let strength = self.leadership.wrapping_mul(2);
                let mut stacks = [None; 5];
                for stack in &mut stacks {
                    let species = self.rng.next(24) as u8;
                    let count = (strength / CREATURES[species as usize].defense as i32) as u16;
                    if count > 0 {
                        *stack = Some(Stack { species, count });
                    }
                }
                let castle = &mut self.islands[island].castles[slot];
                castle.owned = false;
                castle.stacks = stacks;
                castle.reported = false;
            }
        }
    }

    /// Sends a beaten or a weak army back into the field.
    fn reinforce_enemy(&mut self) {
        let island = (self.rng.next(self.unlocked_islands as i32) as usize).min(4);
        let castle = self.rng.next(5) as usize;
        if self.islands[island].castles[castle].owned {
            return;
        }
        let beaten = self.islands[island].armies.iter().position(|a| a.at.is_none());
        let army = if let Some(army) = beaten {
            self.relocate_army(island, army);
            Some(army)
        } else {
            let leadership = self.total_leadership();
            self.islands[island].armies.iter().position(|a| {
                a.stacks[1].is_none_or(|s| {
                    leadership > (s.count.wrapping_mul(self.creature(s.species).defense)) as i32
                })
            })
        };
        let Some(army) = army else { return };
        for slot in 0..5 {
            let species = self.rng.next(249) as u8 / 10;
            let count = (self.total_leadership() / self.creature(species).defense as i32) as u16;
            let stack = &mut self.islands[island].armies[army].stacks[slot];
            if count > 1 {
                *stack = Some(Stack { species, count });
            } else if let Some(old) = stack {
                old.count = count;
            }
        }
    }

    fn move_ritual_stone(&mut self) {
        let island = self.rng.next(49) as usize / 10;
        let ordinal = self.rng.next(49) as usize / 10;
        let map = &self.islands[island];
        // Fewer stones than the drawn number: the original stops at the corner.
        let at = square(3..=65)
            .filter(|&p| map.tile(p) == STONE)
            .nth(ordinal)
            .unwrap_or((65, 65));
        self.ritual_stone = Some((island, at));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_guard_and_a_lost_memory_are_not_reported() {
        let mut game = Game::new(0, 1);
        for castle in &mut game.islands[0].castles[1..3] {
            castle.reported = true;
        }
        game.islands[0].castles[1].owned = true;
        game.islands[0].castles[1].stacks = [None; 5];
        game.lose_empty_castles();
        let reported = |game: &Game| [1, 2].map(|n| game.islands[0].castles[n].reported);
        assert_eq!(reported(&game), [false, true]);
        game.forget_discovery();
        assert_eq!(reported(&game), [false, false]);
    }
}
