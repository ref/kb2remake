//! Tools of the developer: options of the command line and ready games for
//! pictures and tests.
//!
//! The run:
//! --screenshot FILE saves one picture and exits, --keys "Right m Esc" presses keys before it,
//! --monkey N presses random keys for N frames before the picture,
//! --settle N waits N frames between the last key and the picture,
//! --menu begins with the start menu, --demo only looks around,
//! --arena offers the test battles,
//! --battle-test FILE saves a picture of a battle, see `battle_view/shot.rs`,
//! --export-references saves the old pictures for drawing new ones.
//!
//! The settings:
//! --prefs reads and writes the settings file, which a scripted run leaves alone,
//! --lang ru speaks Russian, --plain has neither mouse nor hints,
//! --setup 1-2 takes the ready rules of the menu, --classic is the look of 1993,
//! --computed draws the mountains without their picture, --pixel N sets the size of a pixel,
//! --no-fog opens the map.
//!
//! The game:
//! --seed N, --level 0-3, --island 1-5 choose the world, --near TILE starts beside an object,
//! --sights starts where most kinds of objects are seen, --gold N, --rich gives everything,
//! --bridge after --near 48 builds one over the water, --moored puts a ship there,
//! --aboard starts on the ship, --awake ends the calm of the enemies,
//! --guests puts the guardian and the black mage beside the hero,
//! --own-castle after --near 2 makes that castle yours,
//! --ritual after --near 22 --island 5 --level 3 makes that stone the ritual one,
//! --won is before the last castle of the land, --lost shows the end.

use crate::demo;
use crate::rules::{self, Game, Setup};

/// Developer options of the command line.
pub struct Options(pub Vec<String>);

impl Options {
    pub fn has(&self, name: &str) -> bool {
        self.0.iter().any(|a| a == name)
    }
    pub fn text(&self, name: &str) -> Option<String> {
        self.0.iter().position(|a| a == name).and_then(|i| self.0.get(i + 1)).cloned()
    }
    pub fn setup(&self) -> Option<Setup> {
        Setup::READY.get((self.number("--setup")? as usize).checked_sub(1)?).copied()
    }
    pub fn number(&self, name: &str) -> Option<i32> {
        self.text(name)?.parse().ok()
    }
}

/// A game for a picture or a test, by the options that change the game itself.
pub fn prepared_game(options: &Options) -> Game {
    let level = options.number("--level").unwrap_or(0).clamp(0, 3) as usize;
    let setup = options.setup().unwrap_or_default();
    let mut game = Game::with_setup(level, options.number("--seed").unwrap_or(1) as u32, setup);
    if let Some(n) = options.number("--island") {
        game.enter_island((n - 1).clamp(0, 4) as usize);
        game.hero = game.random_grass(game.island);
    }
    if options.has("--rich") {
        game.gold = 500_000;
        game.leadership = 5000;
        game.magic = 20;
        game.scroll_capacity = 60;
        game.scrolls = [3; rules::SCROLLS];
        game.tornadoes = 3;
        game.workers = [9; 4];
        game.siege_engine = true;
        game.unlocked_islands = 5;
        for (species, count) in [(3, 200), (7, 90), (10, 60), (14, 40), (20, 9), (2, 300)] {
            game.join(species, count);
        }
        game.army_ready = true;
        game.relics = [false, true, true, true, true];
        game.spells = [true; rules::SPELLS];
        game.ritual_power = 60;
        game.cargo[6] = 200;
    }
    if options.has("--won") {
        // The land is saved, the ancient map is whole and one castle is taken.
        game.map_parts = 5;
        game.quests = [0; 5];
        let island = game.island;
        let castle = &mut game.islands[island].castles[1];
        castle.owned = true;
        let at = castle.at;
        game.islands[island].set(at, rules::OWN_CASTLE_GATE);
        // At the gate of the master of the land.
        let (x, y) = game.islands[island].castles[0].at;
        game.hero = (x, y + 1);
    }
    if let Some(gold) = options.number("--gold") {
        game.gold = gold;
    }
    if let Some(tile) = options.number("--near") {
        let places = (2..=63).flat_map(|x| (2..=63).map(move |y| (x, y)));
        let places: Vec<_> = places.filter(|&p| game.tile(p) == tile as u8).collect();
        // From below, as castles demand.
        let open = places.iter().find(|&&(x, y)| game.tile((x, y + 1)) == rules::GRASS);
        if let Some(&(x, y)) = open.or(places.first()) {
            game.hero = (x, y + 1);
            game.islands[game.island].set(game.hero, rules::GRASS);
        }
    }
    if options.has("--bridge") {
        let (x, y) = game.hero;
        for p in [(x, y - 1), (x, y - 2), (x + 1, y - 2), (x + 2, y - 2)] {
            game.set(p, rules::ROAD);
        }
    }
    if options.has("--moored") {
        game.moor_ship((game.hero.0, game.hero.1 - 1));
    }
    if options.has("--guests") {
        // The two who are seldom met: the guardian and the black mage.
        let (x, y) = game.hero;
        game.set((x - 1, y), rules::GUARDIAN);
        game.set((x + 1, y), rules::MAGE);
        game.mage.at = (x + 1, y);
    }
    if options.has("--awake") {
        game.enemy_grace = 0;
    }
    if options.has("--own-castle") {
        let gate = (game.hero.0, game.hero.1 - 1);
        let island = &mut game.islands[game.island];
        if let Some(castle) = island.castles.iter_mut().find(|c| c.at == gate) {
            castle.owned = true;
            island.set(gate, rules::OWN_CASTLE_GATE);
        }
    }
    if options.has("--ritual") {
        game.ritual_stone = Some((game.island, (game.hero.0, game.hero.1 - 1)));
    }
    if options.has("--lost") {
        game.ending = Some(rules::Ending::OutOfTime);
    }
    if options.has("--sights") {
        // The place that shows most kinds of ground and objects at once.
        if let Some(&best) = demo::sights(&game).first() {
            game.hero = best;
        }
    }
    game.aboard = options.has("--aboard");
    game.look_around();
    game
}
