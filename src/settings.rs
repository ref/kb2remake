//! The settings: one list describes every switch, and one screen shows any part
//! of it.

use crate::hud;
use crate::input::letter;
use crate::lang::Language;
use crate::player::Player;
use crate::prefs::{LOUDEST, Pace, Prefs};
use crate::rules::setup::Art;
use crate::rules::*;
use macroquad::prelude::*;

/// One switch: its values and where it is kept.
pub struct Knob {
    /// Keys of texts, or the values themselves when they are numbers.
    name: &'static str,
    values: &'static [&'static str],
    get: fn(&Prefs) -> usize,
    set: fn(&mut Prefs, usize),
}

const NO_YES: &[&str] = &["common.no", "common.yes"];

macro_rules! switch {
    ($name:expr, $($field:ident).+) => {
        switch!($name, NO_YES, $($field).+)
    };
    ($name:expr, $values:expr, $($field:ident).+) => {
        Knob {
            name: $name,
            values: $values,
            get: |p| p.$($field).+ as usize,
            set: |p, n| p.$($field).+ = n == 1,
        }
    };
}

/// How many switches from the first belong to the game being played: the others are
/// the same for every game.
const OF_GAME: usize = 3;

/// Everything that can be changed without changing the rules, which stay as they are
/// until the game ends.
pub const SETTINGS: &[Knob] = &[
    Knob {
        name: "settings.art",
        values: &["values.original", "values.new"],
        get: |p| p.art as usize,
        set: |p, n| p.art = [Art::Original, Art::New][n],
    },
    switch!("settings.mouse", mouse),
    switch!("settings.hints", hints),
    Knob {
        name: "settings.language",
        values: &["language.english", "language.russian"],
        get: |p| p.language as usize,
        set: |p, n| p.language = [Language::English, Language::Russian][n],
    },
    switch!("settings.fullscreen", fullscreen),
    switch!("settings.sound", sound),
    Knob {
        name: "settings.volume",
        values: &["1", "2", "3", "4", "5", "6", "7", "8", "9", "10"],
        get: |p| p.volume.clamp(1, LOUDEST) as usize - 1,
        set: |p, n| p.volume = n as u8 + 1,
    },
    Knob {
        name: "settings.pace",
        values: &["values.normal", "values.fast", "values.instant"],
        get: |p| p.pace as usize,
        set: |p, n| p.pace = [Pace::Normal, Pace::Fast, Pace::Instant][n],
    },
];

impl Knob {
    fn value(&self, prefs: &Prefs) -> &'static str {
        t!(self.values[(self.get)(prefs).min(self.values.len() - 1)])
    }
    /// The next value or, with -1, the one before; the last one leads to the first.
    fn turn(&self, prefs: &mut Prefs, by: i32) {
        let count = self.values.len() as i32;
        let n = ((self.get)(prefs) as i32 + by).rem_euclid(count);
        (self.set)(prefs, n as usize);
    }
}

/// The page with the switches from `first` on. The start menu has no game yet and
/// leaves out those of a game.
fn page(prefs: &Prefs, first: usize) -> Window {
    let mut window = Window::new(t!("settings.title"));
    window.columns = vec!["", ""];
    window.help = Some(t!("settings.help"));
    for (n, knob) in SETTINGS[first..].iter().enumerate() {
        if first == 0 && n == 0 {
            window = window.heading(t!("settings.this_game"));
        } else if first == 0 && n == OF_GAME {
            window = window.heading(t!("settings.all_games"));
        }
        let wide = knob.values.iter().map(|v| t!(*v).chars().count()).max().unwrap_or(0);
        let cells = vec![t!(knob.name).into(), format!("< {:^wide$} >", knob.value(prefs))];
        window = window.row((b'1' + n as u8) as char, None, cells, false);
    }
    window
}

impl Player {
    /// Shows the switches until the player leaves. Every change works at once.
    pub async fn settings(&mut self, backdrop: &Game) {
        let first = if self.in_menu { OF_GAME } else { 0 };
        let mut row = 0;
        loop {
            let window = page(&self.prefs, first);
            self.draw_scene(backdrop);
            let stands = self.window_place();
            let places = hud::window(&window, row, None, stands, |scene, area| self.picture(backdrop, scene, area));
            self.next_frame().await;
            let count = places.len();
            let under = places.iter().position(|p| p.contains(self.input.mouse));
            if let (Some(n), true) = (under, self.input.mouse_moved || self.input.click) {
                row = n;
            }
            let mut turn = 0;
            if under.is_some() {
                turn = self.input.click as i32 - self.input.right_click as i32;
            }
            match self.input.key {
                Some(KeyCode::Escape) => break,
                Some(KeyCode::Up) => row = (row + count - 1) % count,
                Some(KeyCode::Down) => row = (row + 1) % count,
                Some(KeyCode::Left) => turn = -1,
                Some(KeyCode::Right | KeyCode::Enter | KeyCode::KpEnter | KeyCode::Space) => turn = 1,
                Some(key) => {
                    if let Some(n) = window.choices.iter().position(|c| Some(c.key) == letter(key)) {
                        (row, turn) = (n, 1);
                    }
                }
                None => {}
            }
            if turn != 0 {
                SETTINGS[first + row].turn(&mut self.prefs, turn);
                self.apply_prefs();
            }
        }
        self.write_prefs();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_start_menu_leaves_out_what_belongs_to_a_game() {
        let game: Vec<_> = SETTINGS[..OF_GAME].iter().map(|k| k.name).collect();
        assert_eq!(game, ["settings.art", "settings.mouse", "settings.hints"]);
        let count = |first| page(&Prefs::default(), first).choices.len();
        assert_eq!((count(0), count(OF_GAME)), (SETTINGS.len(), SETTINGS.len() - OF_GAME));
    }

    #[test]
    fn every_switch_goes_around_and_changes_only_itself() {
        for knob in SETTINGS {
            let start = Prefs::default();
            let mut prefs = start;
            let mut seen = vec![];
            for _ in knob.values {
                seen.push(knob.value(&prefs));
                let others = |p: &Prefs| {
                    SETTINGS.iter().filter(|k| k.name != knob.name).map(|k| (k.get)(p)).collect::<Vec<_>>()
                };
                let before = others(&prefs);
                knob.turn(&mut prefs, 1);
                assert_eq!(others(&prefs), before, "{}", knob.name);
            }
            assert_eq!(prefs, start, "{}", knob.name);
            seen.sort();
            assert_eq!(seen.len(), { seen.dedup(); seen.len() }, "{}", knob.name);
            knob.turn(&mut prefs, -1);
            knob.turn(&mut prefs, 1);
            assert_eq!(prefs, start);
        }
    }
}
