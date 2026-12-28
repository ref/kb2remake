//! Battles. The field is 6 columns by 5 rows: the player starts on the left,
//! the enemy on the right.

use super::*;

mod control;
mod damage;
mod enemy;
mod losses;
mod orders;
mod reserve;
mod spells;
#[cfg(test)]
mod tests;

pub use damage::{damage_range, troop_damage};
pub use losses::Losses;

pub const COLUMNS: usize = 6;
pub const ROWS: usize = 5;

/// `TCombatUnit`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Unit {
    pub species: u8,
    pub can_fly: bool,
    pub shots: u8,
    pub count: u16,
    pub hit_points: i32,
    pub attack_power: i32,
    pub initial_count: u16,
    /// The blows it has shrugged off in this battle.
    pub shrugged: u8,
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub enum Cell {
    #[default]
    Empty,
    /// Terrain of the island: 48, 64 or 80 as on the map.
    Obstacle(u8),
    /// A slot in `Battle::enemy`.
    Enemy(usize),
    /// A slot in `Battle::player`, always below 5.
    Player(usize),
}

/// `TBattleState` and the field.
#[derive(Clone, Debug)]
pub struct Battle {
    /// `field[column][row]`.
    pub field: [[Cell; ROWS]; COLUMNS],
    /// `BattleDistances`: the size of the troop shown on the cell.
    pub counts: [[u16; ROWS]; COLUMNS],
    pub enemy: [Option<Unit>; 5],
    /// The first five fight, the rest are in reserve.
    pub player: [Option<Unit>; ARMY_SLOTS],
    /// See `carry_mark` for what a visit to the reserve does to it.
    pub can_move: [bool; ARMY_SLOTS],
    /// Troops above the leadership limit fight for themselves.
    pub uncontrolled: [bool; 5],
    pub retaliations: [u8; 5],
    /// 0 is healthy, then the turns of an infection.
    pub poison: [u8; 5],
    pub frozen: Option<usize>,
    pub enemy_count: u8,
    /// `ReadyPlayerCount`: troops that have already acted.
    pub acted: u8,
    pub player_count: u8,
    /// Where the cursor of the original stands: the active troop.
    pub cursor: Pos,
    /// Steps left for the troop that is moving, for the screen.
    pub steps_left: u8,
    /// `BattleValue`: the reward for the victory.
    pub value: i32,
    /// No scroll has been used since the enemy moved.
    pub may_cast: bool,
    /// In 1993 all troops of a species, of both sides, count the blows they have
    /// shrugged off together.
    pub common_shrugged: Option<[u8; 30]>,
}

/// What the player may command. Slots are those of `Battle::player`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Order {
    Move(usize),
    Fly(usize),
    Shoot(usize),
    /// Opens the list of battle scrolls.
    Cast,
    /// Opens the reserve.
    Reserve,
    /// Goes to the next troop.
    Next,
    EndTurn,
    Flee,
}

/// Orders to a moving troop, one step at a time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StepOrder {
    Go(Pos),
    Shoot,
    Stop,
}

/// What the player is asked to point at. Wrong cells are asked again.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Targeting {
    /// An enemy to shoot. Esc is not allowed.
    Shot,
    OwnTroop,
    EnemyTroop,
    /// An empty cell to fly or teleport to.
    Place,
}

/// What the screen may animate. The state given with it is already changed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// The troops are on the field.
    Start,
    Moved { from: Pos, to: Pos },
    /// `from` is `None` for magic and poison. `killed` counts the dead, and
    /// `fallen` keeps the troop that is no longer on the field.
    /// `damage` is the health really lost, `resisted` tells that the troop has
    /// shrugged the blow off.
    Hit {
        from: Option<Pos>,
        at: Pos,
        damage: i32,
        killed: u16,
        fallen: Option<Cell>,
        resisted: bool,
    },
    /// A demon has halved the troop.
    Halved(Pos),
    /// A troop has grown by magic or by drinking blood.
    Grown(Pos),
    Frozen(Pos),
    Poisoned(Pos),
    /// The enemy phase begins or ends.
    EnemyPhase(bool),
    End,
}

/// `BattleResult` and `BattleValue`.
#[derive(Clone, Default, Debug)]
pub struct Outcome {
    pub won: bool,
    pub value: i32,
    pub losses: Losses,
}

/// The terrain that lies on the field, by island.
const OBSTACLES: [u8; ISLANDS] = [FOREST, WATER, FOREST, MOUNTAIN, MOUNTAIN];

fn inside((x, y): Pos) -> bool {
    (0..COLUMNS as i32).contains(&x) && (0..ROWS as i32).contains(&y)
}

impl Battle {
    pub fn empty() -> Self {
        Battle {
            field: Default::default(),
            counts: Default::default(),
            enemy: [None; 5],
            player: [None; ARMY_SLOTS],
            can_move: [true; ARMY_SLOTS],
            uncontrolled: [false; 5],
            retaliations: [0; 5],
            poison: [0; 5],
            frozen: None,
            enemy_count: 0,
            acted: 0,
            player_count: 0,
            cursor: (0, 0),
            steps_left: 0,
            value: 0,
            may_cast: true,
            common_shrugged: None,
        }
    }
    /// Everything outside the field is empty.
    pub fn cell(&self, at: Pos) -> Cell {
        if inside(at) { self.field[at.0 as usize][at.1 as usize] } else { Cell::Empty }
    }
    /// The troop of the player under the cursor.
    pub fn active_slot(&self) -> Option<usize> {
        match self.cell(self.cursor) {
            Cell::Player(slot) => Some(slot),
            _ => None,
        }
    }
    fn count_at(&self, at: Pos) -> u16 {
        if inside(at) { self.counts[at.0 as usize][at.1 as usize] } else { 0 }
    }
    fn put(&mut self, at: Pos, cell: Cell, count: u16) {
        if inside(at) {
            self.field[at.0 as usize][at.1 as usize] = cell;
            self.counts[at.0 as usize][at.1 as usize] = count;
        }
    }
    fn set_count(&mut self, at: Pos, count: u16) {
        if inside(at) {
            self.counts[at.0 as usize][at.1 as usize] = count;
        }
    }
    /// The troop on a cell, for the screen.
    pub fn unit(&self, cell: Cell) -> Option<Unit> {
        match cell {
            Cell::Player(slot) => self.player[slot],
            Cell::Enemy(slot) => self.enemy[slot],
            Cell::Empty | Cell::Obstacle(_) => None,
        }
    }
    /// How many more blows a troop will shrug off, for the screen.
    pub fn shields(&self, unit: &Unit) -> u8 {
        let shrugged = self.common_shrugged.map_or(unit.shrugged, |common| common[unit.species as usize]);
        damage::most_shields(unit.species).saturating_sub(shrugged)
    }
    fn set_unit(&mut self, cell: Cell, unit: Option<Unit>) {
        match cell {
            Cell::Player(slot) => self.player[slot] = unit,
            Cell::Enemy(slot) => self.enemy[slot] = unit,
            Cell::Empty | Cell::Obstacle(_) => {}
        }
    }
    /// `FindUnitCell`: column by column.
    fn find(&self, cell: Cell) -> Option<Pos> {
        cells().find(|&p| self.cell(p) == cell)
    }
    /// `FindAdjacent`: the first neighbour that fits, row by row.
    fn adjacent(&self, (x, y): Pos, wanted: fn(Cell) -> bool) -> Option<Pos> {
        (-1..=1)
            .flat_map(|dy| (-1..=1).map(move |dx| (x + dx, y + dy)))
            .find(|&p| p != (x, y) && inside(p) && wanted(self.cell(p)))
    }
    fn player_on_field(&self) -> u8 {
        cells().filter(|&p| is_player(self.cell(p))).count() as u8
    }
}

fn cells() -> impl Iterator<Item = Pos> {
    (0..COLUMNS as i32).flat_map(|x| (0..ROWS as i32).map(move |y| (x, y)))
}

fn is_player(cell: Cell) -> bool {
    matches!(cell, Cell::Player(_))
}

fn is_enemy(cell: Cell) -> bool {
    matches!(cell, Cell::Enemy(_))
}

/// A battle in progress.
struct Fight<'a, U: Ui> {
    game: &'a mut Game,
    ui: &'a mut U,
    battle: Battle,
    /// `BattleResult`: `Some(true)` is a victory.
    result: Option<bool>,
    /// `RoundMagicReady`: the leadership is to be checked.
    round_start: bool,
    /// `TeleportX`, `TeleportY`: the cell last chosen to be moved, or where the
    /// last flight or teleport ended.
    teleport_from: Option<Pos>,
}

impl<'a, U: Ui> Fight<'a, U> {
    /// Lays out the field.
    fn new(game: &'a mut Game, ui: &'a mut U, enemy: &Stacks, density: i32) -> Self {
        let mut battle = Battle::empty();
        if !game.setup.rules.own_shields {
            battle.common_shrugged = Some([0; 30]);
        }
        let terrain = OBSTACLES[game.island];
        for _ in 0..game.rng.next(density) {
            let n = game.rng.next(149) / 5;
            battle.put((n % 6, n / 6), Cell::Obstacle(terrain), 0);
        }
        for (slot, stack) in enemy.iter().enumerate() {
            let Some(stack) = *stack else { continue };
            let at = (COLUMNS as i32 - 1, 4 - battle.enemy_count as i32);
            battle.put(at, Cell::Enemy(slot), stack.count);
            let creature = *game.creature(stack.species);
            let price = (creature.price / 2) as i32;
            battle.value = battle.value.wrapping_add(price.wrapping_mul(stack.count as i32));
            battle.enemy[slot] = Some(recruit(&creature, stack));
            battle.retaliations[slot] = creature.retaliations();
            battle.enemy_count += 1;
        }
        if !game.setup.rules.one_act_a_round {
            // In 1993 an empty place of the line has nothing to give at first.
            for slot in 0..FIGHTING_SLOTS {
                battle.can_move[slot] = game.army[slot].is_some();
            }
        }
        for slot in 0..ARMY_SLOTS {
            let Some(stack) = game.army[slot] else { continue };
            if slot < FIGHTING_SLOTS {
                let at = (0, battle.player_count as i32);
                battle.put(at, Cell::Player(slot), stack.count);
                battle.player_count += 1;
            }
            battle.player[slot] = Some(recruit(game.creature(stack.species), stack));
        }
        Fight {
            game,
            ui,
            battle,
            result: None,
            round_start: true,
            teleport_from: None,
        }
    }

    async fn watch(&mut self, event: Event) {
        self.ui.watch(self.game, &self.battle, event).await;
    }

    async fn target(&mut self, what: Targeting) -> Option<Pos> {
        self.ui.target(self.game, &self.battle, what).await
    }

    /// `RelocateUnit`. The cursor goes with a troop of the player.
    async fn relocate(&mut self, from: Pos, to: Pos) {
        if from == to {
            return;
        }
        let (cell, count) = (self.battle.cell(from), self.battle.count_at(from));
        self.battle.put(to, cell, count);
        self.battle.put(from, Cell::Empty, 0);
        if self.battle.cursor == from && is_player(cell) {
            self.battle.cursor = to;
        }
        self.watch(Event::Moved { from, to }).await;
    }

    async fn run(&mut self) {
        if self.battle.player_count == 0 {
            self.result = Some(false);
            return;
        }
        self.watch(Event::Start).await;
        if self.game.rng.next(30) < 15 {
            self.battle.acted = self.battle.player_count;
        }
        // The original never ends a battle without enemies.
        if self.battle.enemy_count == 0 {
            self.result = Some(true);
        }
        while self.result.is_none() {
            if self.battle.acted >= self.battle.player_count {
                self.enemy_phase().await;
                if self.result.is_some() {
                    break;
                }
                self.next_unit();
            }
            if self.round_start {
                self.check_leadership();
                self.uncontrolled_turn().await;
                // The original waits for one more key here.
                if self.result.is_some() {
                    break;
                }
            }
            let order = self.ui.order(self.game, &self.battle).await;
            self.command(order).await;
        }
    }

    /// Writes the survivors into the army and the enemy stacks.
    fn finish(&mut self, enemy: &mut Stacks) {
        let stack = |unit: Unit| Stack { species: unit.species, count: unit.count };
        *enemy = self.battle.enemy.map(|unit| unit.map(stack));
        for slot in 0..ARMY_SLOTS {
            if self.result != Some(true) {
                self.game.army[slot] = None;
                continue;
            }
            self.game.army[slot] = self.battle.player[slot].map(stack);
            let Some(unit) = self.game.army[slot] else { continue };
            // Unlike in the fight, mutants are counted here too.
            if unit.count > self.game.leadership_limit(unit.species) {
                self.game.army[slot] = None;
                // Troops from the field join the enemy, those in reserve just leave.
                if slot < FIGHTING_SLOTS
                    && let Some(place) = enemy.iter_mut().find(|s| s.is_none())
                {
                    *place = Some(unit);
                }
            }
        }
    }
}

fn recruit(creature: &Creature, stack: Stack) -> Unit {
    let count = stack.count as i32;
    Unit {
        species: stack.species,
        can_fly: creature.can_fly(),
        shots: creature.shots(),
        count: stack.count,
        hit_points: (creature.defense as i32).wrapping_mul(count),
        attack_power: (creature.attack as i32).wrapping_mul(count),
        initial_count: stack.count,
        shrugged: 0,
    }
}

/// Fights with `enemy`. `density` limits the number of obstacles. The army of
/// the player and `enemy` hold the survivors afterwards.
pub async fn fight<U: Ui>(
    game: &mut Game,
    ui: &mut U,
    enemy: &mut Stacks,
    density: i32,
) -> Outcome {
    let army = game.army;
    let mut fight = Fight::new(game, ui, enemy, density);
    fight.run().await;
    fight.finish(enemy);
    fight.watch(Event::End).await;
    let won = fight.result == Some(true);
    let losses = Losses::new(&army, &fight.battle, &fight.game.army, won);
    Outcome { won, value: fight.battle.value, losses }
}
