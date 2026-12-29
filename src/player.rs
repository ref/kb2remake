//! The player at the screen: shows what the rules tell and answers with the
//! keyboard and the mouse.

use crate::look::{classic, hints, set_classic, set_hints};
use crate::chart::{Chart, Pictures};
use crate::battle_view::{
    self, Act, Animation, BattleScene, BattleView, Mode, far, field_cells, plan, way_on_field,
};
use crate::effects;
use crate::hud;
use crate::input::{Input, direction, letter};
use crate::prefs::{Pace, Prefs};
use crate::rules::battle::{Battle, COLUMNS, Cell, Event, Order, ROWS, StepOrder, Targeting};
use crate::rules::setup::{Art, Look};
use crate::rules::{self, *};
use crate::saves;
use crate::sound::Sounds;
use crate::status::Status;
use crate::steps::Steps;
use crate::view::{FOG_COLOR, MapView};
use macroquad::prelude::*;
use std::collections::VecDeque;

mod journey;
mod menu;
pub use menu::fresh_seed;
mod tiles;
mod ui;

use ui::total_price;

const MESSAGE_TIME: f32 = 2.5;

pub struct Player {
    pub view: MapView,
    pub input: Input,
    pub prefs: Prefs,
    sounds: Sounds,
    status: Status,
    battle_view: BattleView,
    small_chart: Chart,
    big_chart: Chart,
    /// The battle as last seen, while there is one. Windows open over it.
    battle: Option<Battle>,
    scene: BattleScene,
    /// Steps planned by a click on the battlefield, and the target at the end.
    steps: VecDeque<Pos>,
    shot_at: Option<Pos>,
    /// Where a click has sent a flyer.
    fly_to: Option<Pos>,
    /// The enemy to strike after the flight.
    then_strike: Option<(usize, Pos)>,
    /// The cursor of the battle and of the player when a window was asked for.
    left_at: Option<(Pos, Pos)>,
    message: (String, f32),
    /// The start menu is open: the title picture is shown instead of the game.
    pub in_menu: bool,
    /// The screen of the ritual stone while the hero works there.
    ritual: Option<(rules::Window, usize)>,
    /// A window was shown during the last action.
    interrupted: bool,
    /// The game has been saved during the last action.
    saved: bool,
    /// Whether the window fills the screen now.
    fullscreen: bool,
}

impl Player {
    pub async fn load(input: Input, prefs: Prefs, export_references: bool) -> Self {
        let mut player = Player {
            view: MapView::load(export_references),
            input,
            prefs,
            sounds: Sounds::load(),
            status: Status::load(),
            battle_view: BattleView::load().await,
            small_chart: Chart::new(),
            big_chart: Chart::new(),
            battle: None,
            scene: BattleScene::default(),
            steps: VecDeque::new(),
            shot_at: None,
            fly_to: None,
            then_strike: None,
            left_at: None,
            message: (String::new(), 0.0),
            in_menu: false,
            ritual: None,
            interrupted: false,
            saved: false,
            fullscreen: false,
        };
        player.apply_prefs();
        player
    }

    /// Makes the settings of the player work.
    pub fn apply_prefs(&mut self) {
        crate::lang::speak(self.prefs.language);
        set_classic(self.prefs.art == Art::Original);
        set_hints(self.prefs.hints);
        self.view.pace = self.prefs.pace.factor();
        (self.sounds.on, self.sounds.volume) = (self.prefs.sound, self.prefs.volume);
        if self.fullscreen != self.prefs.fullscreen && !self.input.is_scripted() {
            self.fullscreen = self.prefs.fullscreen;
            set_fullscreen(self.fullscreen);
        }
    }
    pub fn write_prefs(&self) {
        if self.input.keeps_prefs() {
            self.prefs.write();
        }
    }
    /// The same for a change by a single key.
    fn change_prefs(&mut self, change: impl Fn(&mut Prefs)) {
        change(&mut self.prefs);
        self.apply_prefs();
        self.write_prefs();
    }

    fn say(&mut self, text: &str) {
        self.message = (text.into(), MESSAGE_TIME);
    }

    pub fn picture(&self, game: &Game, scene: Scene, area: Rect) {
        let tile = match scene {
            Scene::Town => return self.status.draw_town(area),
            Scene::Castle => CASTLE_GATE,
            Scene::Wizard => WIZARD,
            Scene::Mage => MAGE,
            Scene::Stone => STONE,
            Scene::Scroll => SCROLL,
            Scene::Treasure => TREASURE,
            Scene::Tile(tile) => tile,
            Scene::Victory | Scene::Defeat => HERO,
            Scene::Creature(species) => {
                self.battle_view.creature_picture(game, species, area, false);
                return;
            }
        };
        if classic() {
            self.view.original_tile(game, tile, area);
        } else {
            self.view.sprites.picture(tile, area);
        }
    }

    /// The map with the panels. A message on it is drawn by `show_message`.
    fn draw_map(&mut self, game: &Game, path: &[Pos], pointed: Option<Pos>) {
        self.view.draw(game, path, pointed);
        let art = Pictures { sprites: &self.view.sprites, creatures: &self.battle_view };
        hud::side_panel(game, self.view.fog_off, &self.status, &mut self.small_chart, art);
        hud::title_bar(game);
        if self.prefs.hints {
            hud::help_bar(t!("map.help"));
        }
        self.message.1 -= get_frame_time();
    }

    /// Only over the bare map: under a window or a question it would look out.
    fn show_message(&self) {
        if self.message.1 > 0.0 {
            hud::message(&self.message.0, self.message.1);
        }
    }

    /// In the start menu windows stand on the plate of the title picture, on the map
    /// they leave the side panel free.
    pub fn window_place(&self) -> hud::Place {
        if self.in_menu {
            let (left, right) = self.status.title_place();
            hud::Place::Aside(left, right)
        } else if self.battle.is_some() {
            hud::Place::Middle
        } else {
            hud::Place::BesidePanel
        }
    }

    pub fn draw_title(&self) {
        self.status.draw_title();
    }

    /// What is behind a window.
    pub fn draw_scene(&mut self, game: &Game) {
        if self.in_menu {
            self.status.draw_title();
            hud::help_bar(t!("about.credits"));
        } else if let Some(battle) = &self.battle {
            self.scene.time = get_time() as f32;
            self.battle_view.draw(game, battle, &self.scene);
        } else {
            self.draw_map(game, &[], None);
            if let Some((window, selected)) = &self.ritual {
                self.draw_window(game, window, *selected);
            }
        }
    }

    /// Draws a window with choices and gives their places.
    fn draw_window(&self, game: &Game, window: &rules::Window, selected: usize) -> Vec<Rect> {
        let picture = |scene, area| self.picture(game, scene, area);
        match &window.ritual {
            Some(ritual) => hud::ritual(window, ritual, selected, &self.status, picture),
            None => hud::window(window, selected, None, self.window_place(), picture),
        }
    }

    /// After a choice at the ritual stone its screen stays behind the messages.
    fn stay_at_ritual(&mut self, window: rules::Window, selected: usize) {
        if window.ritual.is_some() {
            self.ritual = Some((window, selected));
        }
    }

    /// Reads the next frame and handles the keys that work everywhere.
    pub async fn next_frame(&mut self) {
        self.input.next().await;
        // Esc leaves the full screen of a browser without asking the game.
        #[cfg(target_arch = "wasm32")]
        if crate::web::left_fullscreen() && self.fullscreen {
            self.fullscreen = false;
            self.change_prefs(|p| p.fullscreen = false);
        }
        if self.input.key == Some(KeyCode::Enter)
            && (is_key_down(KeyCode::LeftAlt) || is_key_down(KeyCode::RightAlt))
            || self.input.key == Some(KeyCode::F11)
        {
            self.change_prefs(|p| p.fullscreen = !p.fullscreen);
            self.input.key = None;
        }
    }

    /// Asks for a word or a number. What the window suggests is taken with Enter, and
    /// the first key typed replaces it.
    async fn type_line(
        &mut self,
        game: &Game,
        mut window: rules::Window,
        digits_only: bool,
        most: usize,
    ) -> Option<String> {
        self.interrupted = true;
        let mut typed = window.suggested.map(|n| n.to_string()).unwrap_or_default();
        let mut marked = !typed.is_empty();
        loop {
            if let Some(price) = window.price {
                window.note = Some(total_price(game, price, &typed));
            }
            self.draw_scene(game);
            let field = hud::Field { typed: &typed, marked };
            hud::window(&window, 0, Some(field), self.window_place(), |scene, area| self.picture(game, scene, area));
            self.next_frame().await;
            let Some(key) = self.input.key else { continue };
            match key {
                KeyCode::Escape => return None,
                KeyCode::Enter | KeyCode::KpEnter => return Some(typed),
                KeyCode::Backspace => {
                    if std::mem::take(&mut marked) {
                        typed.clear();
                    }
                    typed.pop();
                }
                _ => {
                    let fits = |c: &char| if digits_only { c.is_ascii_digit() } else { c.is_ascii_alphanumeric() };
                    let c = letter(key).filter(fits);
                    if let Some(c) = c {
                        if std::mem::take(&mut marked) {
                            typed.clear();
                        }
                        if typed.len() < most {
                            typed.push(c);
                        }
                    }
                }
            }
        }
    }
}

/// Clears the screen while nothing is ready yet.
pub async fn show_loading() {
    clear_background(FOG_COLOR);
    let text = t!("menu.loading");
    let size = 34.0 * hud::scale();
    let at = (vec2(screen_width(), screen_height()) - vec2(hud::width(text, size), 0.0)) / 2.0;
    hud::text(text, at.x, at.y, size, hud::GOLD);
    next_frame().await;
}
