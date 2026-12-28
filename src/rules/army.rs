//! Hiring, joining, wages and what the player sees of an enemy army.

use super::*;

/// Where new troops of a species go: to their own kind or to a free place.
pub fn place_for(army: &[Option<Stack>; ARMY_SLOTS], species: u8) -> Option<usize> {
    army.iter()
        .position(|s| s.is_some_and(|s| s.species == species))
        .or_else(|| army.iter().position(Option::is_none))
}

impl Game {
    /// Adds troops and gives false when there is no place for a new species.
    pub fn join(&mut self, species: u8, count: u16) -> bool {
        let Some(slot) = place_for(&self.army, species) else { return false };
        let had = self.army[slot].map_or(0, |s| s.count);
        let count = if self.setup.rules.true_growth {
            had.saturating_add(count)
        } else {
            had.wrapping_add(count)
        };
        self.army[slot] = Some(Stack { species, count });
        true
    }

    /// `price * count / 20` for each ordinary troop. Mutants work for free.
    pub fn wage(&self, stack: Stack) -> i32 {
        if stack.species >= FIRST_MUTANT {
            return 0;
        }
        (self.creature(stack.species).price as i32).wrapping_mul(stack.count as i32) / 20
    }

    /// With 5000 or less in the purse the seller asks for a random part of the
    /// price. This is how the original works.
    pub fn asked_price(&mut self, full: i32) -> i32 {
        if self.haggles() { self.rng.next(full) } else { full }
    }
    pub fn haggles(&self) -> bool {
        self.gold <= 5000
    }

    /// `BuyQuantity` when the quantity is known: takes the money. Gives the
    /// quantity bought, 0 if nothing was; the caller moves the goods. `None` when
    /// the player cannot pay, which ends the visit to the market or the dwelling.
    pub async fn take<U: Ui>(
        &mut self,
        ui: &mut U,
        quantity: i32,
        capacity: u16,
        price: u16,
        stock: u16,
    ) -> Option<u16> {
        if quantity < 0 || quantity > stock as i32 || quantity > capacity as i32 {
            return Some(0);
        }
        let cost = self.asked_price((price as i32).wrapping_mul(quantity));
        if !self.pay(ui, cost).await {
            return None;
        }
        ui.cue(Cue::Purchase((cost / 10) as u16));
        Some(quantity as u16)
    }
}

/// The guard of a castle, as towns tell about it.
pub fn describe_guard(stacks: &Stacks) -> Vec<String> {
    let lines = describe_stacks(stacks);
    if lines.is_empty() { vec![t!("town.no_troops").into()] } else { lines }
}

/// "A few Boars" and so on: the lines of `ArmyReport`.
pub fn describe_stacks(stacks: &Stacks) -> Vec<String> {
    stacks
        .iter()
        .flatten()
        .map(|s| {
            let size = match s.count {
                0..30 => t!("army.few"),
                30..100 => t!("army.some"),
                100..250 => t!("army.many"),
                250..500 => t!("army.horde"),
                _ => t!("army.legion"),
            };
            t!("common.name_and_count", name = creature_name(s.species), count = size)
        })
        .collect()
}
