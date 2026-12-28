//! Talking stones and the ritual stone (`TalkingStoneVisit` of KBEVENTS.PAS).

use super::*;

/// Moves during which a stone repeats itself.
const HINT_COOLDOWN: i32 = 30;

impl Game {
    /// The ritual stone opens only when entered from the south.
    pub async fn visit_stone<U: Ui>(&mut self, ui: &mut U, at: Pos) {
        if self.ritual_stone == Some((self.island, at)) && self.hero == (at.0, at.1 + 1) {
            self.visit_workshop(ui).await;
        } else {
            self.stone_report(ui, at).await;
        }
    }

    async fn stone_report<U: Ui>(&mut self, ui: &mut U, at: Pos) {
        let window = Window::new(t!("stone.title")).scene(Scene::Stone);
        // The white spell and 100 pearls call the spirit into one stone.
        if self.island == ISLANDS - 1
            && self.session.spirit_stone == at
            && self.spells[7]
            && self.cargo[6] > 99
        {
            self.ritual_stone = Some((self.island, at));
            self.cargo[6] = 0;
            let window = window.line(t!("stone.summoned"));
            ui.tell(self, window).await;
            return;
        }
        if self.session.stone_cooldown == 0 {
            self.session.stone_hint = self.rng.next(159) / 10;
        }
        self.session.stone_cooldown = HINT_COOLDOWN;
        let window = window.line(self.stone_hint());
        ui.tell(self, window).await;
    }

    fn stone_hint(&mut self) -> String {
        let text = match self.session.stone_hint {
            0 | 2 | 4 if self.island > 0 => {
                let name = town_name(self.map().towns[0].name);
                return t!("stone.find_town", name = name);
            }
            0 | 2 | 4 => t!("stone.empty"),
            1 => t!("stone.garden"),
            3 => t!("stone.rest"),
            5 => t!("stone.illegible"),
            6 | 7 | 10 => return self.spell_hint(),
            8 => t!("stone.animals"),
            9 => t!("stone.deadly"),
            11 => t!("stone.predecessor"),
            12 => t!("stone.interest"),
            13 => t!("stone.ritual"),
            14 => t!("stone.statue"),
            _ => t!("stone.tomorrow"),
        };
        text.into()
    }

    /// Where the spell is, on the hardest level. It also shifts the repeated
    /// hint to another one.
    fn spell_hint(&mut self) -> String {
        if self.difficulty != 3 {
            return t!("stone.cuckoo").into();
        }
        if self.magic < 10 {
            return t!("stone.too_early").into();
        }
        let Some(spell) = self.hidden_spell else { return t!("stone.cuckoo").into() };
        self.session.stone_hint += 2;
        let island = island_name(spell.island);
        t!("stone.spell_hidden", island = island, x = spell.at.0, y = spell.at.1)
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::{Script, run};
    use super::*;

    #[test]
    fn a_stone_repeats_itself_for_a_while() {
        let mut game = Game::new(3, 1);
        let mut ui = Script::default();
        run(game.visit_stone(&mut ui, (20, 20)));
        let hint = game.session.stone_hint;
        run(game.visit_stone(&mut ui, (20, 20)));
        assert_eq!(game.session.stone_hint, hint);
        assert_eq!(ui.seen[0].lines, ui.seen[1].lines);
    }

    #[test]
    fn pearls_call_the_spirit() {
        let mut game = Game::new(3, 1);
        game.island = 4;
        game.spells[7] = true;
        game.cargo[6] = 150;
        let at = game.session.spirit_stone;
        run(game.visit_stone(&mut Script::default(), at));
        assert_eq!((game.ritual_stone, game.cargo[6]), (Some((4, at)), 0));
    }
}
