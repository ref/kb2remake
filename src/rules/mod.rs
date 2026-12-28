//! The rules of the 1993 game. Nothing here knows about the screen: rules talk
//! to the player through the `Ui` trait and wait for the answers, so the order
//! of actions and random numbers stays the same as in the original.
//!
//! The original counts islands, castles, towns and slots from 1, we count from
//! 0. Formulas that use the number itself therefore say `island + 1`.

pub mod army;
pub mod battle;
pub mod calendar;
pub mod campaign;
pub mod castle;
pub mod commands;
pub mod dwelling;
pub mod encounters;
pub mod generate;
pub mod island;
pub mod mage;
pub mod magic;
pub mod market;
pub mod places;
pub mod reserve;
pub mod rng;
pub mod roamers;
pub mod route;
pub mod scroll;
pub mod setup;
pub mod stone;
pub mod tables;
pub mod town;
pub mod turn;
pub mod ui;
pub mod wizard;
pub mod workers;
pub mod workshop;

#[cfg(test)]
pub mod testing;

pub use generate::Place;
pub use island::*;
pub use rng::Rng;
pub use setup::Setup;
pub use tables::*;
pub use turn::Action;
pub use ui::*;

use serde::{Deserialize, Serialize};

pub const WEEK_DAYS: i32 = 200;
pub const ARMY_SLOTS: usize = 10;
/// The first five fight, the rest wait in reserve.
pub const FIGHTING_SLOTS: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Ending {
    OutOfTime,
    /// Went into battle without an army.
    NoArmy,
    /// Sailed to Malgrimia: "the end of the first series".
    Malgrimia,
}

/// The ritual spell hidden on some island.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct HiddenSpell {
    pub island: usize,
    pub at: Pos,
    pub effect: usize,
}

/// The wizard or the black mage.
#[derive(Clone, Copy, Default, Debug, Serialize, Deserialize)]
pub struct Roamer {
    pub at: Pos,
    /// Moves since the last jump; jumps when it exceeds the difficulty.
    pub age: i32,
}

#[derive(Clone, Default, Debug)]
pub struct Market {
    /// Moves since the prices were set. A byte in the original, so it wraps.
    pub age: u8,
    /// The town the prices belong to.
    pub town: Option<Place>,
    pub stock: [u8; GOODS],
    /// What the player pays and gets.
    pub buy: [i32; GOODS],
    pub sell: [i32; GOODS],
}

/// What the original keeps in memory but does not write into saved games.
#[derive(Clone, Default, Debug)]
pub struct Session {
    pub market: Market,
    /// Next offer of the contract menu, `0..5`.
    pub contract_offer: usize,
    /// Days added by time stop this week, 500 at most.
    pub time_stopped: i32,
    /// Workers come back to a town every second week, not in the first one.
    pub restock_due: bool,
    /// A mountain cut on the last island and the turns until it grows back.
    pub regrowth: Option<Pos>,
    pub regrowth_countdown: i32,
    /// The stone on the last island that hears the white spell.
    pub spirit_stone: Pos,
    pub stone_hint: i32,
    /// Talking stones repeat the same hint until this many moves have passed.
    pub stone_cooldown: i32,
    /// The black mage walks at random unless it has just chased the hero.
    pub mage_idle: bool,
    /// `CurrentBattleSlot`: carries over from one battle to the next.
    pub battle_slot: u8,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Game {
    pub rng: Rng,
    pub islands: Vec<Island>,
    /// The current island.
    pub island: usize,
    pub hero: Pos,

    /// 6, 5, 4, 3 from the easiest level to the hardest.
    pub difficulty: i32,
    /// Weeks left until the end of the game.
    pub weeks: i32,
    /// Moves left in this week.
    pub days: i32,
    /// Moves of stopped time, spent before `days`.
    pub extra_days: i32,

    pub gold: i32,
    pub income: i32,
    pub leadership: i32,
    /// Lasts until the end of the week.
    pub leadership_bonus: i32,
    pub damage_bonus: u16,
    pub magic: u8,
    /// Power left this week for creating mutants.
    pub ritual_power: u8,
    pub scroll_capacity: u8,
    pub scrolls: [u8; SCROLLS],
    pub tornadoes: u8,
    pub map_parts: u8,

    /// The first five fight, the rest are in reserve.
    pub army: [Option<Stack>; ARMY_SLOTS],
    /// `ArmyAvailable`: without it an attack ends the game. It is not always
    /// the same as having troops, as in the original.
    pub army_ready: bool,
    pub mutants: [Creature; 5],
    pub weekly_species: u8,
    pub siege_engine: bool,
    pub workers: [u16; 4],
    pub cargo: [u16; GOODS],
    /// The highest price seen for each of the goods.
    pub cargo_max_prices: [i32; GOODS],

    /// `ShipOwned`.
    pub ship_owned: bool,
    /// `ShipAbandonBlocked`: the hero is on the ship.
    pub aboard: bool,
    pub ship_island: usize,
    pub ship: Pos,
    /// The tile under the moored ship.
    pub ship_background: u8,

    /// Castles to take by island and offer; `None` when done.
    pub contracts: [[Option<Place>; 5]; ISLANDS],
    /// Index into `contracts`.
    pub contract: Option<Place>,
    /// In order of the first visit, for the passage scrolls.
    pub visited_castles: Vec<Place>,
    pub visited_towns: Vec<Place>,
    /// Quests of island rulers: starts at 3, falls to 0 as castles are taken
    /// and then a reward waits, 100 means war. See `castle.rs`.
    pub quests: [u8; ISLANDS],
    /// Bit 0: the ruler has received the hero, bit 1: the map part is taken, bit 2:
    /// the ruler has given a reward. Games saved before bit 2 do not have it.
    pub audiences: [u8; ISLANDS],
    pub wizard_trust: [u8; ISLANDS],
    pub highest_island: usize,
    /// How many islands the hero may sail to.
    pub unlocked_islands: usize,
    pub relics: [bool; ISLANDS],

    /// Colour of each ritual spell, the number for `spell_color`.
    pub spell_colors: [usize; SPELLS],
    /// `SpellAvailable`: found; `SpellUsed`: its effect is known.
    pub spells: [bool; SPELLS],
    pub spells_known: [bool; SPELLS],
    pub hidden_spell: Option<HiddenSpell>,
    pub guardian: Stacks,
    pub ritual_stone: Option<(usize, Pos)>,
    pub instructions_shown: bool,

    /// Enemies stay calm while this is above zero.
    pub enemy_grace: i32,
    pub wizard: Roamer,
    pub mage: Roamer,

    /// What the game is played by. Old saved games do not have it.
    #[serde(default)]
    pub setup: Setup,
    /// The modern rules the player was last asked about. Older games have none.
    #[serde(default)]
    pub offered: Option<setup::RuleSet>,
    /// How the player saw the game when it was saved. The rules never ask for it.
    #[serde(default)]
    pub look: Option<setup::Look>,

    #[serde(skip)]
    pub session: Session,
    #[serde(skip)]
    pub ending: Option<Ending>,
}

impl Game {
    pub fn map(&self) -> &Island {
        &self.islands[self.island]
    }
    pub fn map_mut(&mut self) -> &mut Island {
        &mut self.islands[self.island]
    }
    pub fn tile(&self, p: Pos) -> u8 {
        self.map().tile(p)
    }
    /// Changes a tile of the current island.
    pub fn set(&mut self, p: Pos, tile: u8) {
        self.islands[self.island].set(p, tile);
    }
    pub fn look_around(&mut self) {
        self.islands[self.island].reveal(self.hero, self.setup.rules.sight as i32);
    }
    pub fn creature(&self, species: u8) -> &Creature {
        match species {
            0..FIRST_MUTANT => &CREATURES[species as usize],
            _ => &self.mutants[(species - FIRST_MUTANT) as usize],
        }
    }
    pub fn creature_mut(&mut self, species: u8) -> &mut Creature {
        &mut self.mutants[(species - FIRST_MUTANT) as usize]
    }
    pub fn total_leadership(&self) -> i32 {
        self.leadership.wrapping_add(self.leadership_bonus)
    }
    /// The most creatures of a kind that obey. In 1993 the number is cut to 16 bits.
    pub fn leadership_limit(&self, species: u8) -> u16 {
        let limit = self.total_leadership() / self.creature(species).defense.max(1) as i32;
        if self.setup.rules.full_leadership { limit.clamp(0, u16::MAX as i32) as u16 } else { limit as u16 }
    }
    pub fn spells_found(&self) -> usize {
        self.spells.iter().filter(|&&s| s).count()
    }
    pub fn scrolls_held(&self) -> i32 {
        self.scrolls.iter().map(|&n| n as i32).sum()
    }
    pub fn has_troops(&self) -> bool {
        self.army.iter().any(Option::is_some)
    }
    /// Whether an attack is a battle and not the end of the game. In 1993 troops
    /// from a scroll or a guard are not enough for that.
    pub fn has_an_army(&self) -> bool {
        self.army_ready || self.setup.rules.any_troops_fight && self.has_troops()
    }
    /// The first grass tile found at random on an island.
    pub fn random_grass(&mut self, island: usize) -> Pos {
        loop {
            let p = (self.rng.next(65), self.rng.next(65));
            if self.islands[island].tile(p) == GRASS {
                return p;
            }
        }
    }
    /// `PaymentFailed` turned around: takes the money or complains.
    pub async fn pay<U: Ui>(&mut self, ui: &mut U, cost: i32) -> bool {
        if self.gold >= cost {
            self.gold -= cost;
            return true;
        }
        ui.notice(self, t!("common.no_money")).await;
        false
    }
    /// `EncounterLanding`: the hero steps to a place, leaving the ship behind.
    pub fn land(&mut self, to: Pos) {
        if self.aboard {
            self.aboard = false;
            self.moor_ship(self.hero);
        }
        self.hero = to;
    }
    /// `PlaceShip`.
    pub fn moor_ship(&mut self, at: Pos) {
        self.ship_island = self.island;
        self.ship = at;
        self.ship_background = self.tile(at);
        self.set(at, SHIP);
    }
    /// `AbandonShip`: restores the tile under the ship and loses the ship.
    pub fn abandon_ship(&mut self) {
        let (at, tile) = (self.ship, self.ship_background);
        self.islands[self.ship_island].set(at, tile);
        self.ship_owned = false;
    }
}
