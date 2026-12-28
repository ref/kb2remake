//! Players for the tests: one follows a script, the other presses anything.

use super::battle::{Battle, Cell, Event, Order, StepOrder, Targeting};
use super::setup::RuleSet;
use super::*;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::pin::pin;
use std::task::{Context, Poll, Waker};

/// Runs rules to the end. Test players answer at once, so nothing ever waits.
pub fn run<T>(future: impl Future<Output = T>) -> T {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("a test player must answer at once"),
    }
}

pub fn stack(species: u8, count: u16) -> Option<Stack> {
    Some(Stack { species, count })
}

/// Turns a square of the current island into grass.
pub fn meadow(game: &mut Game, side: std::ops::RangeInclusive<i32>) {
    for p in square(side) {
        game.set(p, GRASS);
    }
}

/// Among `Script::numbers`: Enter with nothing typed.
pub const NOTHING_TYPED: i32 = i32::MIN;

/// Answers from the lists. When a list is over it says Esc, and in battle it
/// flees. `seen` keeps every window shown.
#[derive(Default)]
pub struct Script {
    /// Keys of choices. A key that is not offered fails the test. In a list of own
    /// troops `d` before a key dismisses.
    pub keys: VecDeque<char>,
    pub numbers: VecDeque<i32>,
    pub sides: VecDeque<usize>,
    pub orders: VecDeque<Order>,
    pub steps: VecDeque<StepOrder>,
    pub targets: VecDeque<Option<Pos>>,
    pub seen: Vec<Window>,
    pub cues: Vec<Cue>,
    pub events: Vec<Event>,
    pub hints: bool,
}

impl Script {
    pub fn keys(keys: &str) -> Self {
        Script { keys: keys.chars().collect(), ..Default::default() }
    }
    /// All the text shown so far.
    pub fn text(&self) -> String {
        let mut text = String::new();
        for window in &self.seen {
            for line in std::iter::once(&window.title)
                .chain(&window.lines)
                .chain(window.choices.iter().map(|c| &c.label))
                .chain(&window.note)
            {
                text.push_str(line);
                text.push('\n');
            }
            for line in &window.table {
                match line {
                    TableLine::Heading(line) => text.push_str(line),
                    TableLine::Row { cells, .. } => text.push_str(&cells.join(" | ")),
                    TableLine::Fact(name, value) => text.push_str(&format!("{name}: {value}")),
                    TableLine::Pictures(all) => text.push_str(&format!("{all:?}")),
                }
                text.push('\n');
            }
        }
        text
    }
}

impl Ui for Script {
    fn shows_hints(&self) -> bool {
        self.hints
    }
    fn hides_spent_rows(&self) -> bool {
        true
    }
    async fn ask(&mut self, _: &Game, window: Window) -> Option<usize> {
        let answer = if window.choices.is_empty() {
            None
        } else {
            match self.keys.pop_front() {
                Some('\u{1b}') | None if window.must_choose => Some(0),
                Some('\u{1b}') | None => None,
                Some(key) => Some(
                    window
                        .choices
                        .iter()
                        .position(|c| c.key == key)
                        .unwrap_or_else(|| panic!("no key {key:?} in {window:?}")),
                ),
            }
        };
        self.seen.push(window);
        answer
    }
    async fn ask_or_dismiss(&mut self, game: &Game, window: Window) -> Option<(usize, bool)> {
        let dismissed = self.keys.pop_front_if(|key| *key == 'd').is_some();
        Some((self.ask(game, window).await?, dismissed))
    }
    async fn confirm_dismissal(&mut self, game: &Game, window: Window) -> bool {
        self.confirm(game, window).await
    }
    async fn number(&mut self, _: &Game, window: Window) -> Option<Option<i32>> {
        self.seen.push(window);
        self.numbers.pop_front().map(|n| (n != NOTHING_TYPED).then_some(n))
    }
    async fn amount(&mut self, game: &Game, window: Window, _: &[Offer]) -> Option<(usize, i32)> {
        let row = self.ask(game, window).await?;
        Some((row, self.numbers.pop_front()?))
    }
    async fn side(&mut self, _: &Game, _: &str, _: [bool; 4]) -> Option<usize> {
        self.sides.pop_front()
    }
    fn cue(&mut self, cue: Cue) {
        self.cues.push(cue);
    }
    async fn effect(&mut self, _: &Game, _: Effect) {}
    async fn island_map(&mut self, _: &Game) {}
    async fn hero_status(&mut self, _: &Game) {}
    async fn order(&mut self, _: &Game, _: &Battle) -> Order {
        self.orders.pop_front().unwrap_or(Order::Flee)
    }
    async fn step(&mut self, _: &Game, _: &Battle) -> StepOrder {
        self.steps.pop_front().unwrap_or(StepOrder::Stop)
    }
    async fn target(&mut self, _: &Game, _: &Battle, _: Targeting) -> Option<Pos> {
        self.targets.pop_front().flatten()
    }
    async fn watch(&mut self, _: &Game, _: &Battle, event: Event) {
        self.events.push(event);
    }
}

/// Presses anything that is allowed.
pub struct Monkey {
    pub rng: Rng,
    /// Questions asked since the last action on the map: finds endless menus.
    pub questions: u32,
    /// How many times every window, order and event was met.
    pub met: BTreeMap<String, u32>,
    /// Every window shown, when `KB2REMAKE_TEXTS` asks for them.
    pub shown: Option<BTreeSet<String>>,
}

impl Monkey {
    pub fn new(seed: u32) -> Self {
        let shown = std::env::var_os("KB2REMAKE_TEXTS").map(|_| BTreeSet::new());
        Monkey { rng: Rng::new(seed), questions: 0, met: BTreeMap::new(), shown }
    }
    fn meet(&mut self, what: String) {
        *self.met.entry(what).or_default() += 1;
    }
    fn count(&mut self, what: &str) {
        self.questions += 1;
        assert!(self.questions < 20_000, "an endless loop: {what}");
        if let Some(shown) = &mut self.shown {
            shown.insert(what.into());
        }
    }
    fn cell(&mut self) -> Pos {
        (self.rng.next(6), self.rng.next(5))
    }
}

impl Ui for Monkey {
    async fn ask(&mut self, _: &Game, window: Window) -> Option<usize> {
        self.count(&format!("{window:?}"));
        let title = window.title.split(|c: char| c.is_ascii_digit() || c == ':').next().unwrap_or("");
        self.meet(format!("window {:?} {}", window.scene, title));
        let count = window.choices.len() as i32;
        if count == 0 || !window.must_choose && self.rng.next(6) == 0 {
            return None;
        }
        Some(self.rng.next(count) as usize)
    }
    async fn number(&mut self, _: &Game, window: Window) -> Option<Option<i32>> {
        self.count(&format!("{window:?}"));
        let limit = [3, 30, 300, 3000][self.rng.next(4) as usize];
        // Enter with nothing typed takes the place of 0.
        (self.rng.next(5) > 0).then(|| Some(self.rng.next(limit)).filter(|&n| n > 0))
    }
    async fn amount(&mut self, game: &Game, window: Window, offers: &[Offer]) -> Option<(usize, i32)> {
        let row = self.ask(game, window).await?;
        Some((row, self.rng.next(offers[row].stock as i32 + 1)))
    }
    async fn side(&mut self, _: &Game, question: &str, _: [bool; 4]) -> Option<usize> {
        self.count(question);
        (self.rng.next(6) > 0).then(|| self.rng.next(4) as usize)
    }
    fn cue(&mut self, _: Cue) {}
    async fn effect(&mut self, _: &Game, effect: Effect) {
        self.meet(format!("effect {effect:?}").split(['(', '{']).next().unwrap().to_string());
    }
    async fn island_map(&mut self, _: &Game) {}
    async fn hero_status(&mut self, _: &Game) {}
    async fn order(&mut self, _: &Game, battle: &Battle) -> Order {
        self.count("orders");
        let slot = battle.active_slot().unwrap_or(0);
        match self.rng.next(200) {
            0 => Order::Flee,
            1..=9 => Order::Reserve,
            10..=30 => Order::Cast,
            31..=40 => Order::EndTurn,
            41..=60 => Order::Next,
            61..=90 => Order::Fly(slot),
            91..=130 => Order::Shoot(slot),
            _ => Order::Move(slot),
        }
    }
    async fn step(&mut self, _: &Game, _: &Battle) -> StepOrder {
        self.count("steps");
        match self.rng.next(20) {
            0 => StepOrder::Stop,
            1 => StepOrder::Shoot,
            // Mostly to the right, where the enemy stands.
            n => StepOrder::Go(DIRECTIONS[[0, 4, 5, 0, 4, 5, 1, 2, 3][n as usize % 9]]),
        }
    }
    async fn target(&mut self, _: &Game, battle: &Battle, goal: Targeting) -> Option<Pos> {
        self.count("targets");
        // Half of the time a sensible cell.
        let cells = (0..6).flat_map(|x| (0..5).map(move |y| (x, y)));
        let good: Vec<Pos> = cells
            .filter(|&p| match goal {
                Targeting::Shot | Targeting::EnemyTroop => matches!(battle.cell(p), Cell::Enemy(_)),
                Targeting::OwnTroop => matches!(battle.cell(p), Cell::Player(_)),
                Targeting::Place => battle.cell(p) == Cell::Empty,
            })
            .collect();
        if good.is_empty() || self.rng.next(2) == 0 {
            return Some(self.cell());
        }
        Some(good[self.rng.next(good.len() as i32) as usize])
    }
    async fn watch(&mut self, _: &Game, _: &Battle, event: Event) {
        self.meet(format!("event {event:?}").split(['(', '{']).next().unwrap().to_string());
    }
}

const ACTIONS: [Action; 15] = [
    Action::Workers,
    Action::EndWeek,
    Action::Spells,
    Action::Tornado,
    Action::Magic,
    Action::Contract,
    Action::Army,
    Action::Dismiss,
    Action::Search,
    Action::Status,
    Action::Cargo,
    Action::Voyage,
    Action::Map,
    Action::Nothing,
    Action::Stray,
];

/// A rich and strong hero sees more of the game.
fn strengthen(game: &mut Game, monkey: &mut Monkey) {
    game.gold = game.gold.max(3_000_000);
    game.leadership = game.leadership.max(20_000);
    game.magic = game.magic.max(5 + monkey.rng.next(40) as u8);
    game.scrolls = [30; SCROLLS];
    game.scroll_capacity = game.scroll_capacity.max(200);
    game.unlocked_islands = 5;
    game.siege_engine = true;
    for _ in 0..7 {
        let species = monkey.rng.next(25) as u8;
        game.join(species, 400);
    }
    game.army_ready = true;
    if game.difficulty == 3 {
        // Enough to create mutants.
        game.spells = [(); SPELLS].map(|_| monkey.rng.next(2) == 0);
        game.spells_known = game.spells;
        game.ritual_power = 60;
        game.cargo[6] = 100;
        game.ritual_stone = Some((ISLANDS - 1, game.session.spirit_stone));
    }
}

/// Plays a whole game at random, often walking to a place worth visiting.
/// The rules are a random mix, so that long tests meet all of them together.
pub fn play_at_random(level: usize, seed: u32, moves: u32, immortal: bool) -> (Game, Monkey) {
    let mut dice = Rng::new(seed ^ 0x3c6e_f372);
    let mut coin = || dice.next(2) == 0;
    let rules = RuleSet {
        sight: 2 + coin() as u8 * 2 + coin() as u8,
        free_bumps: coin(),
        free_looks: coin(),
        free_stray_keys: coin(),
        one_act_a_round: coin(),
        own_weapons: coin(),
        safe_landing: coin(),
        clear_places: coin(),
        town_in_reach: coin(),
        no_weaker_dwellings: coin(),
        honest_prices: coin(),
        safe_exchange: coin(),
        careful_magic: coin(),
        kept_treasures: coin(),
        full_strength: coin(),
        true_growth: coin(),
        plain_flight: coin(),
        any_troops_fight: coin(),
        sixth_taunt: coin(),
        hire_all: coin(),
        full_leadership: coin(),
        own_shields: coin(),
    };
    play_with(Setup { rules }, level, seed, moves, immortal)
}

pub fn play_with(setup: Setup, level: usize, seed: u32, moves: u32, immortal: bool) -> (Game, Monkey) {
    let mut game = Game::with_setup(level, seed, setup);
    let mut monkey = Monkey::new(seed ^ 0x5bd1);
    if seed.is_multiple_of(3) {
        strengthen(&mut game, &mut monkey);
    }
    if seed.is_multiple_of(6) {
        game.enter_island(seed as usize / 6 % ISLANDS);
        game.hero = game.random_grass(game.island);
    }
    let mut route: VecDeque<Pos> = VecDeque::new();
    for _ in 0..moves {
        monkey.questions = 0;
        if route.is_empty() && monkey.rng.next(3) > 0 {
            let goals: Vec<Pos> = square(REACH)
                .filter(|&p| (CASTLE_GATE..SAND).contains(&game.tile(p)) && p != game.hero)
                .collect();
            if !goals.is_empty() {
                let goal = goals[monkey.rng.next(goals.len() as i32) as usize];
                route = game.path(goal, true).into();
            }
        }
        let action = if monkey.rng.next(40) == 0 {
            ACTIONS[monkey.rng.next(ACTIONS.len() as i32) as usize]
        } else if let Some(p) = route.pop_front() {
            let step = (p.0 - game.hero.0, p.1 - game.hero.1);
            if step.0.abs() > 1 || step.1.abs() > 1 {
                route.clear();
                continue;
            }
            Action::Move(step)
        } else {
            Action::Move(DIRECTIONS[monkey.rng.next(8) as usize])
        };
        run(game.act(&mut monkey, action));
        if let Some(ending) = game.ending {
            monkey.meet(format!("ending {ending:?}"));
            if !immortal {
                break;
            }
            // Only for the test: another life in the same world.
            game.ending = None;
            game.weeks = game.weeks.max(100);
            strengthen(&mut game, &mut monkey);
            route.clear();
        }
        assert!(Island::inside(game.hero), "the hero left the map after {action:?}");
        if immortal && monkey.rng.next(1000) == 0 {
            strengthen(&mut game, &mut monkey);
            if monkey.rng.next(3) == 0 {
                // To the ritual stone and its workshop, or beside a guardian.
                game.enter_island(monkey.rng.next(5) as usize);
                if game.difficulty == 3 && monkey.rng.next(2) == 0 {
                    game.enter_island(ISLANDS - 1);
                    let (x, y) = game.session.spirit_stone;
                    game.hero = (x, y + 1);
                    run(game.act(&mut monkey, Action::Move((0, -1))));
                }
                let wanted = [STONE, GUARDIAN, OWN_CASTLE_GATE][monkey.rng.next(3) as usize];
                let found = square(REACH).find(|&p| game.tile(p) == wanted);
                game.hero = found.map_or(game.random_grass(game.island), |p| (p.0, p.1 + 1));
            }
            route.clear();
        }
        if monkey.rng.next(1500) == 0 {
            game = Game::load(&game.save(), seed).expect("a saved game loads");
            route.clear();
        }
    }
    (game, monkey)
}

#[test]
fn random_games_never_hang_or_crash() {
    for seed in 0..24 {
        play_at_random(seed as usize % 4, seed, 6000, seed % 2 == 0);
    }
}

/// Writes the windows of some random games into the file `KB2REMAKE_TEXTS`: to see
/// what a change of texts has done, and to read a translation in its place:
/// `KB2REMAKE_LANG=ru` speaks Russian.
#[test]
#[ignore = "a tool"]
fn write_texts() {
    let file = std::env::var("KB2REMAKE_TEXTS").expect("KB2REMAKE_TEXTS names a file");
    if std::env::var("KB2REMAKE_LANG").is_ok_and(|l| l == "ru") {
        crate::lang::speak(crate::lang::Language::Russian);
    }
    let mut shown = BTreeSet::new();
    for seed in 0..60 {
        let (_, monkey) = play_at_random(3 - seed as usize % 4, seed, 6000, true);
        shown.extend(monkey.shown.into_iter().flatten());
    }
    let shown: Vec<_> = shown.into_iter().collect();
    std::fs::write(file, shown.join("\n")).unwrap();
}

/// The long night run: `cargo test --release long -- --ignored --nocapture`.
#[test]
#[ignore = "takes minutes"]
fn long_random_games() {
    let first: u32 = std::env::var("FIRST").ok().and_then(|n| n.parse().ok()).unwrap_or(1000);
    let games: u32 = std::env::var("GAMES").ok().and_then(|n| n.parse().ok()).unwrap_or(400);
    let threads: Vec<_> = (0..4)
        .map(|thread| {
            std::thread::spawn(move || {
                let (mut met, mut broken) = (BTreeMap::<String, u32>::new(), vec![]);
                for seed in (first..first + games).filter(|n| n % 4 == thread) {
                    let level = seed as usize / 7 % 4;
                    match std::panic::catch_unwind(|| play_at_random(level, seed, 60_000, true)) {
                        Ok((game, monkey)) => {
                            for (what, n) in monkey.met {
                                *met.entry(what).or_default() += n;
                            }
                            *met.entry(format!("week {}", game.weeks / 100)).or_default() += 1;
                        }
                        Err(_) => broken.push((level, seed)),
                    }
                }
                (met, broken)
            })
        })
        .collect();
    let (mut met, mut broken) = (BTreeMap::<String, u32>::new(), vec![]);
    for thread in threads {
        let (part, bad) = thread.join().unwrap();
        for (what, n) in part {
            *met.entry(what).or_default() += n;
        }
        broken.extend(bad);
    }
    for (what, n) in met {
        println!("{n:>9} {what}");
    }
    assert!(broken.is_empty(), "broken games (level, seed): {broken:?}");
}
