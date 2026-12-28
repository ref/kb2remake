//! One turn on the map, ported from the main loop of KB2.PAS.

use super::*;

/// What the player may do on the map. In the original every one took a move.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    /// A step by one tile. `(0, 0)` stays and waits.
    Move(Pos),
    Workers,
    EndWeek,
    Spells,
    Tornado,
    Magic,
    Contract,
    Army,
    Dismiss,
    Search,
    Status,
    Cargo,
    Voyage,
    Map,
    /// Saving and other things done outside of the rules.
    Nothing,
    /// A key without a meaning.
    Stray,
}

impl Action {
    /// Looking and setting up.
    fn only_looks(self) -> bool {
        use Action::*;
        matches!(self, Spells | Contract | Army | Status | Cargo | Map | Nothing)
    }
}

impl Game {
    /// Does everything the original does between two key presses.
    pub async fn act<U: Ui>(&mut self, ui: &mut U, action: Action) {
        if self.is_free(action) {
            match action {
                Action::Move(_) => ui.cue(Cue::Blocked),
                _ => self.look(ui, action).await,
            }
            return;
        }
        self.look_around();
        self.hide_spell();
        self.move_wizard();
        let hero = self.hero;
        let mut target = hero;
        // A key without a meaning is a step on the spot, as in 1993.
        let mut moving = matches!(action, Action::Move(_) | Action::Stray);
        match action {
            Action::Move((dx, dy)) => {
                let to = (hero.0 + dx, hero.1 + dy);
                if in_reach(to) {
                    target = to;
                }
            }
            Action::Workers => moving = self.call_workers(ui).await,
            Action::EndWeek => (self.extra_days, self.days) = (0, 1),
            Action::Tornado => self.cast_tornado(ui).await,
            Action::Magic if !self.aboard => {
                target = self.cast_scroll(ui).await.unwrap_or(hero);
            }
            Action::Dismiss => self.dismiss_troops(ui).await,
            Action::Search => self.search_spell(ui).await,
            Action::Voyage if self.aboard => self.sail(ui).await,
            _ => self.look(ui, action).await,
        }
        if self.ending.is_some() {
            return;
        }
        // After a voyage or a passage this still looks at the old coordinates,
        // now on another island, as the original does.
        if self.tile(target) >= FOREST {
            ui.cue(Cue::Blocked);
            target = self.hero;
        } else {
            ui.cue(Cue::Step);
            self.session.market.age = self.session.market.age.wrapping_add(1);
        }
        self.regrow_mountain(target);
        if moving {
            self.advance_roamers(target);
            if self.session.mage_idle {
                self.move_mage();
            }
            self.visit(ui, target).await;
            if self.ending.is_some() {
                return;
            }
        }
        if self.extra_days > 0 {
            self.extra_days -= 1;
        } else {
            self.days -= 1;
            if self.days <= 0 {
                self.look_around();
                self.end_week(ui).await;
            }
        }
        self.look_around();
    }

    /// Whether an action takes no move by the rules of this game. In 1993 every
    /// key press took one; the keys that never reach the rules are in
    /// `docs/changes-from-1993.md`.
    pub fn is_free(&self, action: Action) -> bool {
        let rules = &self.setup.rules;
        match action {
            Action::Move(step) => rules.free_bumps && self.is_blocked(step),
            Action::Stray => rules.free_stray_keys,
            _ => rules.free_looks && action.only_looks(),
        }
    }

    /// The actions that only show something.
    async fn look<U: Ui>(&mut self, ui: &mut U, action: Action) {
        match action {
            Action::Spells => self.report_spells(ui).await,
            Action::Contract => self.report_contract(ui).await,
            Action::Army => self.arrange_army(ui).await,
            Action::Status => ui.hero_status(self).await,
            Action::Cargo => self.report_cargo(ui).await,
            Action::Map => ui.island_map(self).await,
            _ => {}
        }
    }

    /// Whether a step leads into an obstacle or off the map.
    fn is_blocked(&self, (dx, dy): Pos) -> bool {
        let to = (self.hero.0 + dx, self.hero.1 + dy);
        if (dx, dy) == (0, 0) {
            return false;
        }
        if !in_reach(to) {
            return true;
        }
        match self.tile(to) {
            WATER..=63 => !self.aboard,
            CASTLE_LEFT | CASTLE_RIGHT => true,
            tile => tile >= FOREST,
        }
    }

    async fn visit<U: Ui>(&mut self, ui: &mut U, at: Pos) {
        match self.tile(at) {
            GRASS => self.land(at),
            SAND..=47 => {
                self.land(at);
                if self.extra_days > 0 {
                    self.extra_days = 0;
                } else {
                    self.days = if self.days > 29 { self.days - 29 } else { 1 };
                }
            }
            WATER..=63 if self.aboard => self.hero = at,
            ROAD => self.hero = at,
            CASTLE_GATE | OWN_CASTLE_GATE => self.visit_castle(ui, at).await,
            TOWN => self.visit_town(ui, at).await,
            DWELLING => self.visit_dwelling(ui, at).await,
            ARMY => self.visit_army(ui, at).await,
            SCROLL => self.visit_scroll(ui, at).await,
            TREASURE => self.visit_treasure(ui, at).await,
            UNDERGROUND => self.visit_tunnel(ui, at),
            WIZARD => self.visit_wizard(ui).await,
            MAGE => self.visit_mage(ui).await,
            STONE => self.visit_stone(ui, at).await,
            GUARDIAN => self.visit_guardian(ui, at).await,
            SHIP => self.board_ship(at),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::testing::{Script, meadow, run};
    use super::*;

    #[test]
    fn looking_is_free_and_doing_is_not() {
        let mut game = Game::new(0, 4);
        let left = |game: &Game| game.days + game.extra_days;
        use Action::*;
        for action in [Spells, Contract, Army, Status, Cargo, Map, Nothing, Stray] {
            let before = game.save();
            run(game.act(&mut Script::default(), action));
            assert_eq!(game.save(), before, "{action:?}");
        }
        for action in [Move((0, 0)), Tornado, Magic, Search, Dismiss, Workers, Voyage] {
            let before = left(&game);
            run(game.act(&mut Script::default(), action));
            assert_eq!(left(&game), before - 1, "{action:?}");
        }
    }

    #[test]
    fn in_1993_a_stray_key_is_a_step_on_the_spot() {
        for (action, cost) in [(Action::Stray, 30), (Action::Nothing, 1)] {
            let mut game = Game::with_setup(0, 4, Setup::CLASSIC);
            meadow(&mut game, 24..=36);
            (game.hero, game.enemy_grace, game.extra_days, game.days) = ((30, 30), 0, 0, 200);
            game.set((30, 30), SAND);
            game.set((28, 30), ARMY);
            run(game.act(&mut Script::default(), action));
            assert_eq!((game.hero, 200 - game.days), ((30, 30), cost), "{action:?}");
            // Only a step lets the enemies come closer.
            assert_eq!(game.tile((28, 30)) == ARMY, action == Action::Nothing);
        }
    }

    #[test]
    fn bumping_into_an_obstacle_is_free() {
        let mut game = Game::new(0, 4);
        meadow(&mut game, 26..=34);
        (game.hero, game.enemy_grace) = ((30, 30), 0);
        game.set((30, 30), SAND);
        game.set((28, 30), ARMY);
        for obstacle in [FOREST, MOUNTAIN + 3, WATER, CASTLE_LEFT] {
            game.set((31, 30), obstacle);
            let days = game.days;
            run(game.act(&mut Script::default(), Action::Move((1, 0))));
            assert_eq!((game.hero, game.days), ((30, 30), days));
            assert_eq!(game.tile((28, 30)), ARMY, "the enemy waits");
        }
        let days = game.days;
        game.set((31, 30), SAND);
        run(game.act(&mut Script::default(), Action::Move((1, 0))));
        assert_eq!((game.hero, game.days), ((31, 30), days - 30));
    }

    #[test]
    fn in_1993_every_key_press_takes_a_move() {
        let mut game = Game::with_setup(0, 4, Setup::CLASSIC);
        game.army_ready = true;
        use Action::*;
        for action in [Spells, Contract, Army, Status, Cargo, Map, Nothing, Stray] {
            let left = game.days + game.extra_days;
            run(game.act(&mut Script::default(), action));
            assert_eq!(game.days + game.extra_days, left - 1, "{action:?}");
        }
    }

    #[test]
    fn in_1993_bumping_takes_a_move_and_thirty_on_sand() {
        let mut game = Game::with_setup(0, 4, Setup::CLASSIC);
        meadow(&mut game, 24..=36);
        (game.hero, game.enemy_grace, game.extra_days) = ((30, 30), 99, 0);
        for obstacle in [FOREST, MOUNTAIN + 3, WATER, CASTLE_LEFT] {
            game.set((31, 30), obstacle);
            for (ground, cost) in [(GRASS, 1), (SAND, 30)] {
                game.set((30, 30), ground);
                game.days = 200;
                run(game.act(&mut Script::default(), Action::Move((1, 0))));
                // Over water the original looks at the tile ahead, not at the own one.
                let cost = if obstacle == WATER || obstacle == CASTLE_LEFT { 1 } else { cost };
                assert_eq!((game.hero, 200 - game.days), ((30, 30), cost), "{obstacle}");
            }
        }
    }
}
