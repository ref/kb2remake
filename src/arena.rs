//! Test battles for the developer (`--arena`): ready armies to try the battlefield
//! without looking for an enemy on the map. No saved game is touched.

use crate::player::{Player, fresh_seed};
use crate::rules::battle::fight;
use crate::rules::island::Stacks;
use crate::rules::*;

/// Their names are `arena_battles`; the last one takes random armies.
pub const ARENA_BATTLES: usize = 5;
const RANDOM: usize = 4;

/// The troops of both sides as species and numbers. The sixth troop of the
/// player and the next ones wait in the reserve.
type Troops = &'static [(u8, u16)];

/// The island and the armies of the ready battles.
const BATTLES: [(usize, Troops, Troops); RANDOM] = [
    (0, &[(5, 40), (10, 12), (20, 3), (1, 60), (17, 8)], &[(2, 100), (3, 60), (4, 80), (7, 40), (14, 9)]),
    (3, &[(24, 4), (25, 10), (19, 12), (5, 60), (4, 100)], &[(23, 2), (21, 2), (14, 12), (3, 90)]),
    (2, &[(6, 60), (11, 20), (9, 60), (8, 50), (4, 120), (0, 300)], &[(7, 60), (13, 20), (16, 8), (3, 120), (14, 10)]),
    (4, &[(6, 40), (5, 30), (19, 8), (12, 10)], &[(18, 8), (15, 10), (22, 2), (16, 10), (13, 20)]),
];

/// A game made only for the battle, the enemy and the limit of obstacles.
pub fn prepare(battle: usize, seed: u32) -> (Game, Stacks, i32) {
    let mut game = Game::new(3, seed);
    let mut enemy: Stacks = Default::default();
    game.army = Default::default();
    // Enough for every army here: nobody rebels.
    game.leadership = 60_000;
    game.magic = 10;
    game.scrolls = [9; SCROLLS];
    // The body of a vampire and ten weeks to live.
    game.mutants[0] = Creature { price: 17 << 8 | 10, movement: 2, flags: 64, defense: 150, attack: 60 };
    let stack = |&(species, count): &(u8, u16)| Some(Stack { species, count });
    if let Some((island, own, other)) = BATTLES.get(battle) {
        game.island = *island;
        for (place, troop) in game.army.iter_mut().zip(*own) {
            *place = stack(troop);
        }
        for (place, troop) in enemy.iter_mut().zip(*other) {
            *place = stack(troop);
        }
    } else {
        let mut dice = Rng::new(seed ^ 0x5bd1_e995);
        game.island = dice.next(ISLANDS as i32) as usize;
        // Every troop has about the same health, so the sides are close.
        let strength = 500 << dice.next(4);
        let mut troop = || {
            let species = dice.next(FIRST_MUTANT as i32) as u8;
            let health = strength / 2 + dice.next(strength);
            let one = CREATURES[species as usize].defense as i32;
            Some(Stack { species, count: (health / one).max(1) as u16 })
        };
        for place in game.army.iter_mut().take(FIGHTING_SLOTS).chain(&mut enemy) {
            *place = troop();
        }
    }
    (game, enemy, 10)
}

impl Player {
    /// The list of the test battles, until the player leaves it.
    pub async fn arena(&mut self) {
        let backdrop = &Game::new(3, fresh_seed());
        self.in_menu = true;
        loop {
            let mut list = Window::new(t!("arena.title")).line(t!("arena.note"));
            for n in 0..ARENA_BATTLES {
                list = list.choice(crate::lang::nth("arena_battles", n));
            }
            let Some(battle) = self.ask(backdrop, list).await else { return };
            let (mut game, mut enemy, density) = prepare(battle, fresh_seed());
            // By the rules chosen last for a new game.
            game.setup = self.prefs.setup;
            self.in_menu = false;
            let outcome = fight(&mut game, self, &mut enemy, density).await;
            self.in_menu = true;
            let text = if outcome.won { t!("arena.won") } else { t!("arena.lost") };
            self.tell(backdrop, outcome.losses.show(Window::default().line(text))).await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::testing::{Monkey, run};

    #[test]
    fn test_battles_are_ready_and_end() {
        for battle in 0..ARENA_BATTLES {
            for seed in 0..20 {
                let (mut game, mut enemy, density) = prepare(battle, seed);
                assert!(game.army.iter().take(FIGHTING_SLOTS).flatten().count() > 3);
                for stack in game.army.iter().flatten() {
                    let health = game.creature(stack.species).defense as i32 * stack.count as i32;
                    assert!(health <= game.total_leadership(), "{battle} {stack:?}");
                }
                let mut monkey = Monkey::new(seed);
                let outcome = run(fight(&mut game, &mut monkey, &mut enemy, density));
                assert!(outcome.won || !game.has_troops());
            }
        }
    }
}
