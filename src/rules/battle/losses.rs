//! What a battle has cost the hero. 1993 did not tell it.

use super::*;

/// Troops of one kind and how many of them are gone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Loss {
    pub species: u8,
    pub gone: u32,
}

#[derive(Clone, Default, Debug, PartialEq)]
pub struct Losses {
    pub own: Vec<Loss>,
    /// Troops that lived through a victory and left: too many for the leadership.
    pub left: Vec<Loss>,
}

type Troops = Vec<(u8, u32)>;

/// Adds up the troops of a kind, which may stand in several places.
fn troops(all: impl Iterator<Item = (u8, u16)>) -> Troops {
    let mut sums = Troops::new();
    for (species, count) in all {
        match sums.iter_mut().find(|t| t.0 == species) {
            Some(sum) => sum.1 += count as u32,
            None => sums.push((species, count as u32)),
        }
    }
    sums
}

fn stacks(all: &[Option<Stack>]) -> Troops {
    troops(all.iter().flatten().map(|s| (s.species, s.count)))
}

fn units(all: &[Option<Unit>]) -> Troops {
    troops(all.iter().flatten().map(|u| (u.species, u.count)))
}

/// Magic may leave more than there were: that is no loss.
fn missing(before: &Troops, after: &Troops) -> Vec<Loss> {
    let losses = before.iter().map(|&(species, before)| {
        let after = after.iter().find(|t| t.0 == species).map_or(0, |t| t.1);
        Loss { species, gone: before.saturating_sub(after) }
    });
    losses.filter(|l| l.gone > 0).collect()
}

impl Losses {
    /// `army` went into the battle, `end` is its last state and `kept` the army
    /// after it. A beaten hero loses everybody, also those who stood to the end.
    pub(super) fn new(
        army: &[Option<Stack>; ARMY_SLOTS],
        end: &Battle,
        kept: &[Option<Stack>; ARMY_SLOTS],
        won: bool,
    ) -> Self {
        let standing = if won { units(&end.player) } else { vec![] };
        Losses {
            own: missing(&stacks(army), &standing),
            left: missing(&standing, &stacks(kept)),
        }
    }

    /// Adds the losses to the window after a battle.
    pub fn show(&self, window: Window) -> Window {
        let troops = |losses: &[Loss]| -> Vec<(Scene, String)> {
            losses.iter().map(|l| (Scene::Creature(l.species), format!("-{}", l.gone))).collect()
        };
        let window = window.heading(t!("battle.own_losses"));
        let window = if self.own.is_empty() {
            window.fact(t!("battle.no_losses"), "")
        } else {
            window.pictures(troops(&self.own))
        };
        if self.left.is_empty() {
            return window;
        }
        window.heading(t!("battle.left")).pictures(troops(&self.left))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn army(all: &[(u8, u16)]) -> [Option<Stack>; ARMY_SLOTS] {
        std::array::from_fn(|n| all.get(n).map(|&(species, count)| Stack { species, count }))
    }

    /// The end of a battle with these troops of the hero.
    fn end(own: &[(u8, u16)]) -> Battle {
        let unit = |&(species, count): &(u8, u16)| {
            recruit(&CREATURES[species as usize], Stack { species, count })
        };
        let mut battle = Battle::empty();
        battle.player = std::array::from_fn(|n| own.get(n).map(unit));
        battle
    }

    fn loss(species: u8, gone: u32) -> Loss {
        Loss { species, gone }
    }

    #[test]
    fn a_victory_costs_what_is_missing_wherever_the_troops_stand() {
        // The troops have changed places, one has grown and one has left.
        let after = end(&[(5, 9), (0, 30), (2, 12), (7, 50)]);
        let losses = Losses::new(
            &army(&[(0, 40), (2, 10), (3, 4), (5, 9), (7, 60)]),
            &after,
            &army(&[(5, 9), (0, 30), (2, 12)]),
            true,
        );
        assert_eq!(losses.own, [loss(0, 10), loss(3, 4), loss(7, 10)]);
        assert_eq!(losses.left, [loss(7, 50)]);
    }

    #[test]
    fn a_defeat_costs_the_whole_army() {
        let after = end(&[(0, 30)]);
        let before = army(&[(0, 40), (2, 10)]);
        let losses = Losses::new(&before, &after, &army(&[]), false);
        assert_eq!(losses.own, [loss(0, 40), loss(2, 10)]);
        assert!(losses.left.is_empty());
    }
}
