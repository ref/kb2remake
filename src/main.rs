//! KB2 Remake. The rules live in `rules`, everything else is the screen.

// No console window beside the game on Windows.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[macro_use]
mod lang;

mod arena;
#[cfg(test)]
mod bake;
mod battle_view;
mod chart;
mod decor;
mod demo;
mod dev;
#[cfg(not(target_arch = "wasm32"))]
mod disk;
mod effects;
mod first_language;
mod hud;
mod input;
mod look;
mod mini;
mod own_rules;
mod palette;
mod pixels;
mod player;
mod prefs;
mod ready;
mod rules;
mod saves;
mod settings;
mod sound;
mod sprites;
mod status;
mod steps;
mod terrain;
mod view;
#[cfg(target_arch = "wasm32")]
mod web;

use dev::{Options, prepared_game};
use input::Input;
use macroquad::miniquad::conf::Icon;
use macroquad::prelude::*;
use player::Player;
use prefs::Prefs;
use rules::setup::Art;

fn conf() -> Conf {
    Conf {
        window_title: "KB2 Remake".into(),
        window_width: 1280,
        window_height: 800,
        high_dpi: true,
        icon: window_icon(),
        ..Default::default()
    }
}

/// Without one of its own the window would show the logo of the library.
fn window_icon() -> Option<Icon> {
    // On a Mac the icon of the application is better than the largest one here.
    if cfg!(target_os = "macos") {
        return None;
    }
    Some(Icon {
        small: pixels::decode(include_bytes!("../assets/icon/16.png")).bytes.try_into().expect("16 x 16"),
        medium: pixels::decode(include_bytes!("../assets/icon/32.png")).bytes.try_into().expect("32 x 32"),
        big: pixels::decode(include_bytes!("../assets/icon/64.png")).bytes.try_into().expect("64 x 64"),
    })
}

#[macroquad::main(conf)]
async fn main() {
    let options = Options(std::env::args().collect());
    if let Some(file) = options.text("--battle-test") {
        return battle_view::test_shot(&file).await;
    }
    let mut input = Input::new(options.text("--keys"), options.text("--screenshot"));
    input.with_prefs = options.has("--prefs");
    if let Some(n) = options.number("--settle") {
        input.settle = n as u32;
    }
    if let Some(n) = options.number("--monkey") {
        input.monkey = n as u32;
        macroquad::rand::srand(options.number("--seed").unwrap_or(1) as u64);
    }
    // Developer runs neither read nor spoil the settings of the player.
    let mut prefs = if input.keeps_prefs() { Prefs::read() } else { Prefs { sound: false, ..Prefs::default() } };
    if options.text("--lang").as_deref() == Some("ru") {
        prefs.language = lang::Language::Russian;
    }
    lang::speak(prefs.language);
    hud::load_font();
    player::show_loading().await;
    let export = options.has("--export-references");
    let mut player = Player::load(input, prefs, export).await;
    if export {
        return;
    }
    player.view.fog_off = options.has("--no-fog");
    if options.has("--classic") {
        player.prefs.art = Art::Original;
        player.apply_prefs();
    }
    if options.has("--plain") {
        (player.prefs.mouse, player.prefs.hints) = (false, false);
        player.apply_prefs();
    }
    if let Some(setup) = options.setup() {
        player.prefs.setup = setup;
    }
    player.view.pictured = !options.has("--computed");
    player.view.enlarge = options.number("--pixel").map(|n| n.max(1) as f32);
    if options.has("--demo") {
        let island = options.number("--island").unwrap_or(1).clamp(1, 5) as usize - 1;
        player.demo(options.number("--seed").unwrap_or(3) as u32, island).await;
    } else if options.has("--arena") {
        return player.arena().await;
    } else if player.input.is_scripted() && !options.has("--menu") {
        player.play(&mut prepared_game(&options)).await;
    }
    loop {
        match player.start_menu().await {
            Some(mut game) => player.play(&mut game).await,
            // The random player may not stop the test.
            None if player.input.monkey > 0 => {}
            // A page cannot close itself.
            None if cfg!(target_arch = "wasm32") => {}
            None => break,
        }
    }
}
