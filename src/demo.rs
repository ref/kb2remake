//! The demo: looking at the world without playing. Nothing costs moves, nobody
//! attacks, the whole island is open, and number keys switch the looks.

use crate::hud;
use crate::input::letter;
use crate::look::{classic, set_classic};
use crate::player::Player;
use crate::rules::*;
use macroquad::prelude::*;
use std::collections::VecDeque;

/// The number key of a look is its place here.
fn looks() -> [&'static str; 2] {
    [t!("demo.new"), t!("demo.original")]
}

/// Seconds to look at a place before riding on.
const REST: f32 = 2.5;

/// Places that show many kinds of ground and objects at once, best first and
/// far from each other.
pub fn sights(game: &Game) -> Vec<Pos> {
    let score = |(x, y): Pos| {
        let mut seen = [0; 256];
        for dx in -3..=2 {
            for dy in -2..=2 {
                seen[game.tile((x + dx, y + dy)) as usize] += 1;
            }
        }
        let count = |tiles: std::ops::RangeInclusive<u8>, most: i32| {
            tiles.map(|t| seen[t as usize]).sum::<i32>().min(most)
        };
        count(CASTLE_LEFT..=CASTLE_RIGHT, 3) * 5
            + count(TREASURE..=TREASURE, 1) * 9
            + count(ARMY..=ARMY, 1) * 3
            + count(TOWN..=TOWN, 1) * 5
            + count(SAND..=47, 4) * 2
            + count(WATER..=63, 8) * 4
            + count(FOREST..=79, 8) * 2
            + count(MOUNTAIN..=95, 8) * 2
    };
    let mut places: Vec<_> = (6..=59)
        .flat_map(|x| (5..=60).map(move |y| (x, y)))
        .filter(|&p| game.tile(p) == GRASS)
        .map(|p| (score(p), p))
        .collect();
    places.sort_by_key(|p| -p.0);
    let mut best: Vec<Pos> = vec![];
    for (_, p) in places {
        if best.len() < 8 && best.iter().all(|b| (b.0 - p.0).abs().max((b.1 - p.1).abs()) > 9) {
            best.push(p);
        }
    }
    best
}

impl Player {
    /// Shows the world until the player leaves. The look is changed for the demo only.
    pub async fn demo(&mut self, seed: u32, island: usize) {
        let mut game = Game::new(3, seed);
        let fog_off = std::mem::replace(&mut self.view.fog_off, true);
        let mut island = island;
        let mut places = arrive(&mut game, island);
        let mut place = 0;
        let mut path: VecDeque<Pos> = VecDeque::new();
        let mut by_itself = false;
        let mut rest = 0.0;
        let mut bar = true;
        self.view.reset();
        loop {
            let pointed = self.view.tile_at(self.input.mouse);
            let pointed = Island::inside(pointed).then_some(pointed);
            self.view.draw(&game, &[], pointed);
            if bar {
                hud::looks_bar(island_name(island), &looks(), classic() as usize);
                hud::help_bar(t!("demo.help"));
            }
            self.next_frame().await;

            if self.input.wheel != 0.0 {
                self.view.zoom(self.input.wheel);
            }
            if let Some(key) = self.input.key {
                match (key, letter(key)) {
                    (KeyCode::Escape | KeyCode::F10, _) => break,
                    (KeyCode::Tab, _) => set_classic(!classic()),
                    (KeyCode::Space, _) => {
                        by_itself = !by_itself;
                        rest = 0.0;
                        path.clear();
                    }
                    (_, Some(c @ '1'..='2')) => set_classic(c == '2'),
                    (_, Some('p')) => {
                        place = (place + 1) % places.len();
                        game.hero = places[place];
                        path.clear();
                        self.view.reset();
                    }
                    (_, Some('n')) => {
                        island = (island + 1) % ISLANDS;
                        places = arrive(&mut game, island);
                        place = 0;
                        path.clear();
                    }
                    (_, Some('f')) => self.view.fog_off = !self.view.fog_off,
                    (_, Some('h')) => bar = !bar,
                    _ => {}
                }
            }
            if let (true, Some(goal)) = (self.input.click, pointed) {
                by_itself = false;
                path = game.path(goal, true).into();
            }
            if self.view.arrived() {
                let (dx, dy) = self.input.direction();
                let mut next = None;
                if (dx, dy) != (0, 0) {
                    by_itself = false;
                    path.clear();
                    next = Some((game.hero.0 + dx, game.hero.1 + dy));
                } else {
                    if by_itself && path.is_empty() {
                        rest -= get_frame_time();
                    }
                    if by_itself && path.is_empty() && rest <= 0.0 {
                        rest = REST;
                        place = (place + 1) % places.len();
                        path = game.path(places[place], true).into();
                        if path.is_empty() {
                            // No way by land: jump there.
                            game.hero = places[place];
                            self.view.reset();
                        }
                    }
                    next = path.pop_front().or(next);
                }
                if let Some(p) = next.filter(|&p| Island::inside(p)) {
                    self.view.face(p.0 - game.hero.0);
                    game.hero = p;
                    game.aboard = (WATER..=63).contains(&game.tile(p));
                    game.look_around();
                }
            }
        }
        self.view.fog_off = fog_off;
        // Windows, battles and the map have the same look again.
        self.apply_prefs();
        self.view.reset();
    }
}

/// Puts the hero at the best place of an island.
fn arrive(game: &mut Game, island: usize) -> Vec<Pos> {
    game.enter_island(island);
    game.aboard = false;
    let mut places = sights(game);
    if places.is_empty() {
        places.push(game.random_grass(island));
    }
    game.hero = places[0];
    game.look_around();
    places
}
