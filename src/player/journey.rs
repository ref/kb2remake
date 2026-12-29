//! The way over the map: routes, keys and what they do.

use super::*;

impl Player {
    /// Plays until the end of the game or until the player leaves.
    pub async fn play(&mut self, game: &mut Game) {
        self.view.reset();
        self.in_menu = false;
        self.saved = false;
        let mut path: Vec<Pos> = vec![];
        let mut riding = false;
        let mut steps = Steps::default();
        if matches!(game.magic, 1 | 3 | 5 | 11) {
            // New dwellings open: the original plays it at every start.
            self.sounds.play(Cue::Magic);
        }
        if self.prefs.mouse {
            self.message = (t!("map.plan").into(), 6.0);
        }
        while game.ending.is_none() {
            let mouse = self.prefs.mouse;
            if !mouse {
                // Only clicks lead along a route.
                path.clear();
                riding = false;
            }
            // A ride ends with its route; the next click plans a new one.
            riding &= !path.is_empty();
            let on_panel = hud::side_area().contains(self.input.mouse);
            let pointed = self.view.tile_at(self.input.mouse);
            let pointed = (mouse && !on_panel && Island::inside(pointed)).then_some(pointed);
            self.draw_map(game, &path, pointed);
            self.show_message();
            self.next_frame().await;

            if self.input.wheel != 0.0 {
                self.view.zoom(self.input.wheel);
            }
            let pressed = self.input.pressed_direction();
            if pressed != (0, 0) {
                steps.press(pressed, get_time());
            }
            steps.hold(self.input.direction(), get_time());
            if pressed != (0, 0) || self.input.right_click {
                path.clear();
                riding = false;
            }
            if self.input.click && let Some(goal) = pointed {
                if riding {
                    // A click on the way only stops the ride.
                    riding = false;
                } else if path.last() == Some(&goal) {
                    riding = true;
                } else {
                    path = game.path(goal, self.view.fog_off);
                    if path.is_empty() && goal != game.hero {
                        self.say(t!("map.no_way"));
                    }
                }
            }

            let mut action = None;
            if let Some(key) = self.input.key {
                if direction(key) == (0, 0) {
                    steps.stop();
                }
                match key {
                    KeyCode::Space if !path.is_empty() => riding = !riding,
                    KeyCode::F10 | KeyCode::Escape => {
                        if !path.is_empty() {
                            path.clear();
                            riding = false;
                        } else if self.leave(game).await {
                            return;
                        }
                    }
                    KeyCode::Kp5 | KeyCode::Space => action = Some(Action::Move((0, 0))),
                    _ => action = self.command(game, key).await,
                }
            }
            if action.is_none() && self.view.arrived() {
                if let Some(step) = steps.next(get_time()) {
                    action = Some(Action::Move(step));
                } else if riding && !path.is_empty() {
                    let p = path.remove(0);
                    action = Some(Action::Move((p.0 - game.hero.0, p.1 - game.hero.1)));
                }
            }
            let Some(action) = action else { continue };

            if let Action::Move((dx, _)) = action {
                self.view.face(dx);
            } else if !game.is_free(action) {
                path.clear();
                riding = false;
            }
            let (hero, weeks, near) = (game.hero, game.weeks, enemies_near(game));
            self.interrupted = false;
            if !self.saved && !game.is_free(action) {
                saves::unsaved(true);
            }
            game.act(self, action).await;
            if std::mem::take(&mut self.saved) && !game.is_free(action) {
                // The turn has brought the wizard back; in 1993 he was gone till the next one.
                game.hide_roamers();
            }
            self.ritual = None;
            if let Action::Move((dx, dy)) = action {
                if game.hero != (hero.0 + dx, hero.1 + dy) {
                    path.clear();
                }
                if game.hero == hero && (dx, dy) != (0, 0) {
                    // Every push against an obstacle may take moves.
                    steps.stop();
                }
                if game.hero == hero && !self.interrupted && (dx, dy) != (0, 0) {
                    self.explain(game, (hero.0 + dx, hero.1 + dy));
                }
            }
            // Stop when something happens; the route waits for a click.
            if self.interrupted || game.weeks != weeks || enemies_near(game) > near {
                riding = false;
                steps.stop();
            }
        }
        self.show_ending(game).await;
    }

    /// Says why the hero did not move.
    fn explain(&mut self, game: &Game, at: Pos) {
        match game.tile(at) {
            WATER..=63 => self.say(t!("map.water")),
            FOREST..=79 => self.say(t!("map.forest")),
            MOUNTAIN..=95 => self.say(t!("map.mountain")),
            CASTLE_LEFT | CASTLE_RIGHT => self.say(t!("map.wall")),
            _ => {}
        }
    }

    /// Letters of the original game.
    async fn command(&mut self, game: &mut Game, key: KeyCode) -> Option<Action> {
        Some(match letter(key)? {
            'a' => Action::Army,
            'b' => Action::Cargo,
            'c' => Action::Search,
            'd' => Action::Dismiss,
            'e' => Action::EndWeek,
            'f' => {
                self.change_prefs(|p| p.sound = !p.sound);
                self.say(if self.sounds.on { t!("map.sound_on") } else { t!("map.sound_off") });
                Action::Nothing
            }
            'g' => {
                self.tell(game, credits()).await;
                Action::Nothing
            }
            'i' => Action::Contract,
            'm' => Action::Map,
            'n' if !game.aboard => {
                self.say(t!("map.need_ship"));
                Action::Voyage
            }
            'n' => Action::Voyage,
            'o' => {
                self.tell(game, help(game, self.prefs.mouse)).await;
                Action::Nothing
            }
            'r' => Action::Spells,
            's' => {
                self.save(game, saves::CURRENT).await;
                Action::Nothing
            }
            't' => Action::Tornado,
            'u' => {
                if game.aboard {
                    self.say(t!("map.no_scrolls_at_sea"));
                }
                Action::Magic
            }
            'v' => Action::Status,
            'w' => Action::Workers,
            // The keys below are not in the original and take no moves.
            'l' => {
                let art = if classic() { Art::New } else { Art::Original };
                self.change_prefs(|p| p.art = art);
                self.say(if classic() { t!("map.art_original") } else { t!("map.art_new") });
                return None;
            }
            'p' => {
                self.settings(game).await;
                return None;
            }
            // The number pad walks.
            _ if direction(key) != (0, 0) => return None,
            _ => Action::Stray,
        })
    }
}

/// Armies close enough to chase the hero.
fn enemies_near(game: &Game) -> usize {
    let (x, y) = game.hero;
    if game.enemy_grace > 0 {
        return 0;
    }
    (x - 2..=x + 2)
        .flat_map(|x| (y - 2..=y + 2).map(move |y| (x, y)))
        .filter(|&p| game.tile(p) == ARMY)
        .count()
}

fn credits() -> rules::Window {
    rules::Window::new(t!("about.title"))
        .line(t!("about.text", version = env!("CARGO_PKG_VERSION")))
}

fn help(game: &Game, mouse: bool) -> rules::Window {
    let mut window = rules::Window::new(t!("keys.title")).line(t!("keys.keys"));
    if game.spells_found() > 0 {
        window = window.line(t!("keys.spells"));
    }
    window = window.line("").line(t!("keys.walking"));
    let rules = game.setup.rules;
    if mouse {
        window = window.line(t!("keys.mouse"));
    }
    window = window.line(match rules.free_bumps {
        true => t!("keys.bumps_free"),
        false => t!("keys.bumps_cost"),
    });
    window.line(match rules.free_looks {
        true => t!("keys.looks_free"),
        false => t!("keys.looks_cost"),
    })
}
