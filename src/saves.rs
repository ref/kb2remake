//! Saved games: plain files, on the disk or in the storage of the browser. The settings
//! lie beside them.

#[cfg(not(target_arch = "wasm32"))]
pub(crate) use crate::disk as store;
use crate::rules::Game;
#[cfg(target_arch = "wasm32")]
pub(crate) use crate::web as store;

/// The game written by the S key and loaded by "Continue".
pub const CURRENT: &str = "current";

fn file(name: &str) -> String {
    format!("{name}.json")
}

pub fn write(name: &str, game: &Game) -> Result<(), String> {
    store::write(&file(name), &game.save())
}

pub fn read(name: &str, seed: u32) -> Result<Game, String> {
    Game::load(&store::read(&file(name))?, seed)
}

pub fn exists(name: &str) -> bool {
    store::exists(&file(name))
}

/// Whether "Continue" leads to a game that is not kept under a name as well.
pub fn is_current_unique() -> bool {
    let Ok(current) = store::read(&file(CURRENT)) else { return false };
    !list().iter().any(|name| store::read(&file(name)).is_ok_and(|other| other == current))
}

/// Tells the browser whether closing the page would lose something.
pub fn unsaved(yes: bool) {
    #[cfg(target_arch = "wasm32")]
    crate::web::unsaved(yes);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = yes;
}

/// Names of the player's own saves, the newest first.
pub fn list() -> Vec<String> {
    let files = store::files();
    let names = files.iter().filter_map(|file| file.strip_suffix(".json"));
    names.filter(|name| *name != CURRENT).map(String::from).collect()
}
