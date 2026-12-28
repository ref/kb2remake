//! The ritual stone where mutants are created (`Workshop` of KBEVENTS.PAS).

use super::*;

/// The white spell gives nothing to a mutant.
const EFFECTS: usize = 7;
const BODIES: usize = 0;

/// The troop whose creatures become the bodies of the new one.
#[derive(Clone, Copy)]
struct Body {
    slot: usize,
    species: u8,
    count: u16,
}

impl Game {
    pub async fn visit_workshop<U: Ui>(&mut self, ui: &mut U) {
        if self.difficulty != 3 || self.magic <= 9 {
            let window = Window::new(t!("ritual.title"))
                .scene(Scene::Stone)
                .line(t!("ritual.not_yet"));
            ui.tell(self, window).await;
            return;
        }
        let spells: Vec<usize> = (0..EFFECTS).filter(|&n| self.spells[n]).collect();
        let free = (FIRST_MUTANT..FIRST_MUTANT + 5)
            .find(|&m| self.army.iter().flatten().all(|s| s.species != m));
        let refusal = if self.spells_found() == 0 {
            Some(t!("ritual.no_spells"))
        } else if free.is_none() {
            Some(t!("ritual.no_more"))
        } else if self.army[..FIGHTING_SLOTS].iter().all(Option::is_none) {
            Some(t!("ritual.no_warriors"))
        } else if spells.is_empty() {
            // Only the white spell: the original shows a list of garbage.
            Some(t!("ritual.no_fit_spells"))
        } else {
            None
        };
        let Some(new) = free.filter(|_| refusal.is_none()) else {
            ui.notice(self, refusal.unwrap_or_default()).await;
            return;
        };

        // Each relic makes every spell cheaper by one.
        let discount = self.relics[1..].iter().filter(|&&r| r).count() as u8;
        let mut creature = NEW_MUTANT;
        let mut body: Option<Body> = None;
        // The attack and defense on the screen: the whole total of the last
        // donor, though each new warrior gets only the value of one of its
        // creatures.
        let mut shown = (0, 0);
        let mut marked = 0;
        loop {
            let mut window = self.workshop_window(new, &creature, body, shown, &spells, discount);
            window.marked = marked;
            let ritual = window.ritual.clone();
            let Some(n) = ui.ask(self, window).await else { break };
            marked = n;
            let effect = spells[n];
            if self.ritual_power == 0 {
                ui.notice(self, t!("ritual.no_power")).await;
                continue;
            }
            let Some(slot) = self.choose_donor(ui, ritual, n).await else { continue };
            let Some(donor) = self.army[slot].take() else { continue };
            let power = self.ritual_power as u16 + discount as u16;
            let cost = RITUAL_COSTS[effect] as u16;
            // In 1993 power exactly equal to the price is not enough.
            let careful = self.setup.rules.careful_magic;
            if power < cost || power == cost && !careful {
                self.ritual_power = 0;
                body = None;
                ui.notice(self, t!("ritual.failed")).await;
                continue;
            }
            self.ritual_power = (power - cost) as u8;
            if effect == BODIES {
                body = Some(Body { slot, species: donor.species, count: donor.count });
            } else if body.is_none() {
                // The power and the warriors are lost all the same.
                ui.notice(self, t!("ritual.bodies_first")).await;
                continue;
            }
            let from = *self.creature(donor.species);
            if effect == BODIES || effect == 2 {
                shown.0 = total(from.attack, donor.count);
            }
            if effect == BODIES || effect == 3 {
                shown.1 = total(from.defense, donor.count);
            }
            transfer(&mut creature, &from, donor.count, effect);
        }

        if let Some(Body { slot, species, count }) = body {
            // A mutant body passes on its looks.
            let looks = match species {
                0..FIRST_MUTANT => species,
                _ => self.creature(species).appearance(),
            };
            // The power left is its weeks to live. None at all would count as 256.
            creature.price = (looks as u16) << 8 | self.ritual_power.max(1) as u16;
            *self.creature_mut(new) = creature;
            self.army[slot] = Some(Stack { species: new, count });
        }
    }

    fn workshop_window(
        &self,
        new: u8,
        creature: &Creature,
        body: Option<Body>,
        shown: (i32, i32),
        spells: &[usize],
        discount: u8,
    ) -> Window {
        let mut window = Window::new(t!("ritual.title"))
            .scene(Scene::Stone)
            .line(t!("ritual.new", name = creature_name(new)))
            .line(t!("ritual.power", n = self.ritual_power));
        if discount > 0 {
            window = window.line(t!("ritual.discount", n = discount));
        }
        match body {
            Some(Body { species, count, .. }) => {
                window = window
                    .line(t!("ritual.bodies", count = count, name = creature_name(species)))
                    .line(traits(creature, shown));
            }
            None => window = window.line(t!("ritual.no_bodies")),
        }
        let mut prices = vec![];
        for &n in spells {
            let color = spell_color(self.spell_colors[n]);
            let effect = if self.spells_known[n] { spell_effect(n) } else { t!("common.unknown") };
            let cost = RITUAL_COSTS[n] - discount;
            window = window.choice(t!("ritual.spell", color = color, cost = cost, effect = effect));
            prices.push((t!("command.spell", color = color, effect = effect), cost));
        }
        let donors = self.army[..FIGHTING_SLOTS].iter().flatten();
        window.ritual = Some(Box::new(Ritual {
            power: self.ritual_power,
            relics: (1..ISLANDS)
                .filter(|&n| self.relics[n])
                .map(|n| Scene::Tile(RELIC_TILES[n]))
                .collect(),
            spells: prices,
            spell: None,
            name: creature_name(new),
            body: body.map(|b| (b.species, qualities(creature, b.count, shown))),
            donors: donors
                .map(|s| (s.species, qualities(self.creature(s.species), s.count, self.totals(*s))))
                .collect(),
        }));
        window
    }

    async fn choose_donor<U: Ui>(
        &mut self,
        ui: &mut U,
        ritual: Option<Box<Ritual>>,
        spell: usize,
    ) -> Option<usize> {
        let slots: Vec<usize> =
            (0..FIGHTING_SLOTS).filter(|&i| self.army[i].is_some()).collect();
        if slots.is_empty() {
            ui.notice(self, t!("ritual.no_warriors")).await;
            return None;
        }
        let mut window = Window::new(t!("ritual.donors")).scene(Scene::Stone);
        window.ritual = ritual.map(|r| Box::new(Ritual { spell: Some(spell), ..*r }));
        for &slot in &slots {
            let stack = self.army[slot]?;
            let Stack { species, count } = stack;
            let traits = traits(self.creature(species), self.totals(stack));
            window = window.choice(t!("ritual.donor", name = creature_name(species), count = count, traits = traits));
        }
        let n = ui.ask(self, window).await?;
        Some(slots[n])
    }

    fn totals(&self, stack: Stack) -> (i32, i32) {
        let creature = self.creature(stack.species);
        (total(creature.attack, stack.count), total(creature.defense, stack.count))
    }
}

/// Attack or defense of a whole troop, as far as the screen could show it.
fn total(each: u16, count: u16) -> i32 {
    (count as i32).wrapping_mul(each as i32).min(999_999)
}

/// The value of one creature, taken from the total of its troop. The original
/// divides by zero for an empty troop, we keep the value.
fn share(each: u16, count: u16) -> u16 {
    total(each, count).checked_div(count as i32).map_or(each, |v| v as u16)
}

fn qualities(creature: &Creature, count: u16, (attack, defense): (i32, i32)) -> Qualities {
    [
        count.to_string(),
        creature.movement.to_string(),
        creature.retaliations().to_string(),
        attack.to_string(),
        defense.to_string(),
        if creature.can_fly() { t!("common.yes") } else { t!("common.no") }.to_string(),
        creature.shots().to_string(),
    ]
}

fn traits(creature: &Creature, (attack, defense): (i32, i32)) -> String {
    t!(
        "ritual.traits",
        movement = creature.movement,
        retaliations = creature.retaliations(),
        attack = attack,
        defense = defense,
        flies = if creature.can_fly() { t!("common.yes") } else { t!("common.no") },
        shots = creature.shots(),
    )
}

/// Copies the qualities of a donor which a spell gives; the body spell gives all.
fn transfer(to: &mut Creature, from: &Creature, count: u16, effect: usize) {
    let gives = |n| effect == BODIES || effect == n;
    if gives(1) {
        to.movement = from.movement;
    }
    if gives(2) {
        to.attack = share(from.attack, count);
    }
    if gives(3) {
        to.defense = share(from.defense, count);
    }
    for (n, mask) in [(4, 96), (5, 128), (6, 31)] {
        if gives(n) {
            to.flags = to.flags & !mask | from.flags & mask;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::{Script, run};
    use super::*;

    fn mage() -> Game {
        let mut game = Game::new(3, 2);
        game.magic = 40;
        game.ritual_power = 40;
        game.spells[0] = true;
        game.spells[5] = true;
        game.army[0] = Some(Stack { species: 0, count: 10 });
        game.army[1] = Some(Stack { species: 23, count: 2 });
        game
    }

    #[test]
    fn bodies_take_the_qualities_of_donors() {
        let mut game = mage();
        // Peasant bodies, then the flight of the dragons.
        run(game.visit_workshop(&mut Script::keys("1121")));
        assert_eq!(game.army[0], Some(Stack { species: 25, count: 10 }));
        assert_eq!(game.army[1], None);
        let mutant = game.mutants[0];
        assert_eq!((mutant.defense, mutant.attack, mutant.can_fly()), (2, 1, true));
        assert_eq!((mutant.appearance(), mutant.weeks_left()), (0, 40 - 15 - 11));
    }

    #[test]
    fn the_panel_shows_the_total_of_the_donor() {
        let mut game = mage();
        game.spells[2] = true;
        // Ten peasant bodies, then the attack of two dragons.
        let mut ui = Script::keys("1121");
        run(game.visit_workshop(&mut ui));
        let attack = CREATURES[23].attack;
        assert!(ui.text().contains(&format!("attack {}, defense 20,", attack * 2)));
        assert_eq!(game.mutants[0].attack, attack);
    }

    #[test]
    fn exact_power_is_enough_for_a_week() {
        let mut game = mage();
        game.ritual_power = 15;
        run(game.visit_workshop(&mut Script::keys("11")));
        assert_eq!((game.army[0], game.ritual_power), (Some(Stack { species: 25, count: 10 }), 0));
        assert_eq!(game.mutants[0].weeks_left(), 1);
        let mut game = mage();
        game.ritual_power = 14;
        run(game.visit_workshop(&mut Script::keys("11")));
        assert_eq!((game.army[0], game.ritual_power), (None, 0));
    }

    #[test]
    fn exact_power_is_not_enough_in_1993() {
        let mut game = mage();
        game.setup = Setup::CLASSIC;
        game.ritual_power = 15;
        run(game.visit_workshop(&mut Script::keys("11")));
        assert_eq!((game.army[0], game.ritual_power), (None, 0));
        assert_eq!(game.mutants[0], NEW_MUTANT);
    }
}
