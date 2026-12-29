//! The menu before the game, saving, leaving and the end.

use super::tiles::{Offer, Shown, Version, tiles};
use super::*;

pub fn fresh_seed() -> u32 {
    (macroquad::miniquad::date::now() * 1000.0) as u64 as u32
}

impl Player {
    /// The menu before the game. `None` leaves the program.
    pub async fn start_menu(&mut self) -> Option<Game> {
        // Windows are always asked over some game.
        let backdrop = Game::new(3, fresh_seed());
        self.view.reset();
        self.in_menu = true;
        saves::unsaved(false);
        loop {
            let current = saves::exists(saves::CURRENT).then(|| saves::read(saves::CURRENT, fresh_seed()));
            let shown = match &current {
                Some(Ok(game)) => self.show_game(game, game.look.unwrap_or(self.prefs.look())),
                _ => Shown::default(),
            };
            let names = saves::list();
            let picked = self.pick_tile(&tiles(current.is_some(), !names.is_empty()), &shown).await;
            let loaded = match picked {
                Offer::Continue => current.unwrap_or(Err(String::new())),
                Offer::Load => {
                    let mut list = rules::Window::new(t!("menu.saved"));
                    for name in names.iter().take(20) {
                        list = list.choice(name);
                    }
                    let Some(n) = self.ask(&backdrop, list).await else { continue };
                    if !self.may_replace(&backdrop).await {
                        continue;
                    }
                    // From now on "Continue" means this game.
                    match saves::read(&names[n], fresh_seed()) {
                        Ok(game) => self.keep(&backdrop, game).await,
                        error => error,
                    }
                }
                Offer::Settings => {
                    self.settings(&backdrop).await;
                    continue;
                }
                Offer::Quit => return None,
                Offer::New(version) => {
                    if !self.may_replace(&backdrop).await {
                        continue;
                    }
                    let Some((setup, level)) = self.choose_game(&backdrop, version).await else { continue };
                    let mut game = Game::with_setup(level, fresh_seed(), setup);
                    game.look = Some(self.prefs.look());
                    self.keep(&backdrop, game).await
                }
            };
            let mut game = match loaded {
                Ok(game) => game,
                Err(error) => {
                    self.notice(&backdrop, &t!("menu.cannot_open", error = error)).await;
                    continue;
                }
            };
            let Some(asked) = self.offer_rules(&backdrop, &mut game).await else { continue };
            // The answer has to last, or the same question comes again.
            if asked {
                game = match self.keep(&backdrop, game).await {
                    Ok(game) => game,
                    Err(error) => {
                        self.notice(&backdrop, &t!("menu.cannot_open", error = error)).await;
                        continue;
                    }
                };
            }
            // A game from before this keeps the look that is on.
            if let Some(look) = game.look {
                self.change_prefs(|p| p.set_look(look));
            }
            return Some(game);
        }
    }

    /// Writes a game that begins, so that "Continue" means it. A browser may forbid that;
    /// there the game begins all the same.
    async fn keep(&mut self, backdrop: &Game, game: Game) -> Result<Game, String> {
        match saves::write(saves::CURRENT, &game) {
            Err(error) if cfg!(target_arch = "wasm32") => {
                self.notice(backdrop, &t!("menu.not_kept", error = error)).await;
                Ok(game)
            }
            written => written.map(|()| game),
        }
    }

    /// The rules, the look and the level of a new game. `None` goes back to the menu,
    /// which looks as before.
    async fn choose_game(&mut self, backdrop: &Game, version: Version) -> Option<(Setup, usize)> {
        let before = self.prefs.look();
        let chosen = loop {
            let (setup, look) = match version {
                Version::Modern => (Setup::MODERN, Look::MODERN),
                Version::Original => (Setup::CLASSIC, Look::CLASSIC),
                Version::Own => {
                    if !self.choose_own_rules().await {
                        break None;
                    }
                    (Setup { rules: self.prefs.own_rules }, self.prefs.own_look)
                }
            };
            self.change_prefs(|p| p.set_look(look));
            let mut levels = rules::Window::new(t!("menu.level"));
            for level in 0..4 {
                levels = levels.choice(level_name(level));
            }
            match self.ask(backdrop, levels).await {
                Some(level) => break Some((setup, level)),
                // Back to where the rules were ticked.
                None if version == Version::Own => {}
                None => break None,
            }
        };
        self.change_prefs(|p| match chosen {
            Some((setup, _)) => p.setup = setup,
            None => p.set_look(before),
        });
        chosen
    }

    /// Asks before the game behind "Continue" is lost.
    async fn may_replace(&mut self, backdrop: &Game) -> bool {
        if !saves::is_current_unique() {
            return true;
        }
        let window = rules::Window::new(t!("menu.replace")).line(t!("menu.replace_text"));
        self.confirm(backdrop, window).await
    }

    pub(super) async fn save(&mut self, game: &mut Game, name: &str) {
        if game.aboard {
            self.say(t!("saving.not_at_sea"));
            return;
        }
        // It comes back as it is seen now.
        game.look = Some(self.prefs.look());
        let text = match saves::write(name, game) {
            Ok(()) => {
                saves::unsaved(false);
                game.hide_roamers();
                self.saved = true;
                t!("saving.done").to_string()
            }
            Err(error) => t!("saving.failed", error = error),
        };
        self.notice(game, &text).await;
    }

    pub(super) async fn leave(&mut self, game: &mut Game) -> bool {
        let mut window = rules::Window::new(t!("saving.leave"));
        if game.aboard {
            window = window.line(t!("saving.leave_at_sea"));
        }
        if !self.confirm(game, window).await {
            return false;
        }
        if !game.aboard {
            let window = rules::Window::new(t!("saving.own_name"));
            if self.confirm(game, window).await {
                let window = rules::Window::new(t!("saving.name"));
                let name = self.type_line(game, window, false, 12).await;
                if let Some(name) = name.filter(|n| !n.is_empty()) {
                    self.save(game, &name).await;
                }
            }
        }
        true
    }

    async fn show_defeat(&mut self, reason: &str) {
        let opened = get_time();
        loop {
            let edge = 64.0 * hud::scale();
            let room = Rect::new(20.0, edge, screen_width() - 40.0, screen_height() - edge * 2.0);
            let place = self.status.draw_defeat(room);
            hud::defeat(place, reason);
            self.next_frame().await;
            // A key pressed a moment ago was meant for something else.
            if get_time() - opened > 1.0 && (self.input.click || self.input.key.is_some()) {
                return;
            }
        }
    }

    pub(super) async fn show_ending(&mut self, game: &Game) {
        let window = match game.ending {
            Some(Ending::Malgrimia) => rules::Window::new(t!("ending.malgrimia"))
                .scene(Scene::Tile(SHIP))
                .line(t!("ending.malgrimia_text")),
            Some(Ending::OutOfTime) => {
                return self.show_defeat(t!("ending.time")).await;
            }
            Some(Ending::NoArmy) => {
                return self.show_defeat(t!("ending.no_army")).await;
            }
            None => return,
        };
        self.tell(game, window).await;
    }
}
