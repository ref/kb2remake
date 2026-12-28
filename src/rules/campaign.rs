//! A new game, saved games and hidden dwellings.

use super::generate::generate;
use super::*;

/// The original numbers of a level: gold, workers, difficulty, magic, scrolls.
const GOLD: [i32; 4] = [20_000, 15_000, 10_000, 0];
const WORKERS: [[u16; 4]; 4] = [[4, 6, 3, 0], [4, 4, 2, 0], [2, 3, 0, 0], [2, 2, 0, 0]];
const MAGIC: [u8; 4] = [1, 1, 0, 0];
const SCROLL_CAPACITY: [u8; 4] = [4, 3, 2, 2];

impl Game {
    /// `level` is 0..4 from the easiest to the hardest.
    pub fn new(level: usize, seed: u32) -> Self {
        Self::with_setup(level, seed, Setup::default())
    }
    pub fn with_setup(level: usize, seed: u32, setup: Setup) -> Self {
        let mut rng = Rng::new(seed);
        let charts = [(); ISLANDS - 1].map(|_| rng.next(20) >= 10);
        let mut free = [true; SPELLS];
        let spell_colors = [(); SPELLS].map(|_| loop {
            let color = rng.next(79) as usize / 10;
            if std::mem::take(&mut free[color]) {
                break color;
            }
        });
        let mut world = generate(&mut rng, level);
        for (island, chart) in world.islands.iter_mut().zip(charts) {
            island.paper_chart = chart;
        }
        let mut game = Game {
            rng,
            islands: world.islands,
            island: 0,
            hero: (0, 0),
            difficulty: 6 - level as i32,
            weeks: WEEK_LIMITS[level],
            days: WEEK_DAYS,
            extra_days: 0,
            gold: GOLD[level],
            income: 500,
            leadership: 50,
            leadership_bonus: 0,
            damage_bonus: 0,
            magic: MAGIC[level],
            ritual_power: 0,
            scroll_capacity: SCROLL_CAPACITY[level],
            scrolls: [0; SCROLLS],
            tornadoes: 0,
            map_parts: 0,
            army: [None; ARMY_SLOTS],
            army_ready: false,
            mutants: [NEW_MUTANT; 5],
            weekly_species: 0,
            siege_engine: false,
            workers: WORKERS[level],
            cargo: [0; GOODS],
            cargo_max_prices: [0; GOODS],
            ship_owned: false,
            aboard: false,
            ship_island: 0,
            ship: (0, 0),
            ship_background: GRASS,
            contracts: world.contracts,
            contract: None,
            visited_castles: vec![],
            visited_towns: vec![],
            quests: [3; ISLANDS],
            audiences: [0; ISLANDS],
            wizard_trust: [0; ISLANDS],
            highest_island: 0,
            unlocked_islands: 1,
            relics: [false; ISLANDS],
            spell_colors,
            spells: [false; SPELLS],
            spells_known: [false; SPELLS],
            hidden_spell: None,
            guardian: [None; 5],
            ritual_stone: None,
            instructions_shown: false,
            enemy_grace: 40,
            wizard: Roamer::default(),
            mage: Roamer::default(),
            setup,
            offered: Some(setup::RuleSet::MODERN),
            look: None,
            session: Session::default(),
            ending: None,
        };
        game.clear_places();
        game.hero = game.start(level);
        game.refresh_dwellings();
        if game.setup.rules.town_in_reach && !game.can_walk_to_a_town() {
            let places = game.safe_places();
            if let Some(place) = game.pick(&places) {
                game.hero = place;
            }
        }
        game.wake_up();
        game
    }

    /// `PlaceInitialHero`.
    fn start(&mut self, level: usize) -> Pos {
        let map = &self.islands[0];
        match level {
            0 => map.grass_near(map.towns[0].at),
            1 => (map.castles[0].at.0, map.castles[0].at.1 + 1),
            _ => self.random_grass(0),
        }
    }

    /// `PrepareLoadedCampaign`: done for new and for loaded games.
    fn wake_up(&mut self) {
        let island = self.island;
        self.wizard = Roamer { at: self.random_grass(island), age: 0 };
        self.set(self.wizard.at, WIZARD);
        self.mage = Roamer { at: self.random_grass(island), age: 0 };
        self.set(self.mage.at, MAGE);
        // Paper scrolls of this island change places.
        let scrolls: Vec<Pos> =
            square(5..=60).filter(|&p| self.tile(p) == SCROLL).collect();
        for &p in &scrolls {
            self.set(p, GRASS);
        }
        for _ in scrolls {
            let p = self.random_grass(island);
            self.set(p, SCROLL);
        }
        let last = &self.islands[ISLANDS - 1];
        // Row by row, unlike the other searches.
        self.session.spirit_stone = (3..=65)
            .flat_map(|y| (3..=65).map(move |x| (x, y)))
            .find(|&p| last.tile(p) == STONE)
            .unwrap_or((66, 66));
        self.session.time_stopped = self.extra_days;
        self.look_around();
    }

    pub fn save(&self) -> String {
        let mut copy = self.clone();
        copy.hide_roamers();
        serde_json::to_string(&copy).expect("the game state can be written")
    }
    /// Roamers and paper scrolls change places, as in the original.
    pub fn load(text: &str, seed: u32) -> Result<Self, String> {
        let mut game: Game = serde_json::from_str(text).map_err(|e| e.to_string())?;
        game.setup.rules = game.setup.rules.sound();
        game.rng = Rng::new(seed);
        game.clear_places();
        game.refresh_dwellings();
        game.wake_up();
        Ok(game)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn worlds_of_all_levels_are_sound() {
        for level in 0..4 {
            for seed in 0..60 {
                let game = Game::new(level, seed);
                let mut names = vec![];
                for (n, map) in game.islands.iter().enumerate() {
                    for i in 0..SIZE as i32 {
                        assert_eq!(map.tile((i, 0)), WATER + 15);
                        assert_eq!(map.tile((65, i)), WATER + 15);
                    }
                    assert_eq!(map.castles[0].stacks[0].unwrap().species, 23);
                    for (c, castle) in map.castles.iter().enumerate() {
                        assert!(castle.value > 0);
                        assert_eq!(map.armies[c].at, Some((castle.at.0, castle.at.1 + 1)));
                        names.push(castle.name);
                    }
                    assert_eq!(map.dwellings.iter().filter(|d| d.count == 0).count(), 0);
                    assert!(map.dwellings.iter().all(|d| d.species as i32 >= SPECIES_BASES[n]));
                }
                names.sort();
                names.dedup();
                assert_eq!(names.len(), 25);
                let mut contracts: Vec<_> = game.contracts.as_flattened().to_vec();
                contracts.sort();
                contracts.dedup();
                assert_eq!(contracts.len(), 25);
            }
        }
    }

    #[test]
    fn saves_keep_everything_but_the_roamers() {
        let mut game = Game::new(2, 5);
        game.gold = 777;
        game.army[6] = Some(Stack { species: 25, count: 12 });
        let loaded = Game::load(&game.save(), 9).unwrap();
        assert_eq!((loaded.gold, loaded.hero, loaded.army[6]), (777, game.hero, game.army[6]));
        assert_eq!(loaded.tile(loaded.wizard.at), WIZARD);
        let count = |g: &Game, tile| {
            (0..66).flat_map(|x| (0..66).map(move |y| (x, y))).filter(|&p| g.tile(p) == tile).count()
        };
        for tile in [WIZARD, MAGE] {
            assert_eq!(count(&loaded, tile), 1);
        }
        assert_eq!(count(&loaded, SCROLL), count(&game, SCROLL));
    }

    #[test]
    fn magic_opens_dwellings() {
        let hidden = |g: &Game| {
            g.islands.iter().flat_map(|i| i.dwellings.iter().map(move |d| (i, d)))
                .filter(|(i, d)| i.tile(d.at) == GRASS).count()
        };
        let mut game = Game::new(3, 1);
        let before = hidden(&game);
        game.magic = 11;
        game.refresh_dwellings();
        assert!(before > 5 && hidden(&game) == 0);
    }
}
