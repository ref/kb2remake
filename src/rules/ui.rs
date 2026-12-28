//! How the rules talk to the player. The game window, the tests and the
//! self-playing robot are three implementations of `Ui`.

use super::battle::{Battle, Event, Order, StepOrder, Targeting};
use super::{Game, Pos};

/// The tiles beside the hero: up, left, right, down.
pub const SIDES: [Pos; 4] = [(0, -1), (-1, 0), (1, 0), (0, 1)];

/// A picture shown beside the text of a window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scene {
    Town,
    Castle,
    Wizard,
    Mage,
    Stone,
    Scroll,
    Treasure,
    Creature(u8),
    /// An object by its tile number.
    Tile(u8),
    Victory,
    Defeat,
}

#[derive(Clone, Debug)]
pub struct Choice {
    /// Pressing it picks the choice; Enter and the mouse work as well.
    pub key: char,
    /// Lines after the first one explain the choice.
    pub label: String,
}

/// A line of the table of a window.
#[derive(Clone, Debug)]
pub enum TableLine {
    Heading(String),
    /// Belongs to the next choice: the first row to the first choice.
    Row { icon: Option<Scene>, cells: Vec<String>, warning: bool },
    /// A name and its value, only to look at.
    Fact(String, String),
    /// Small pictures with a number under each.
    Pictures(Vec<(Scene, String)>),
}

/// What a troop at the ritual stone is worth, in the order of `quality_name`.
pub type Qualities = [String; 7];
pub fn quality_name(n: usize) -> &'static str {
    crate::lang::nth("qualities", n)
}

/// The screen of the ritual stone. The choices of its window are the spells, or
/// the donors when `spell` is chosen.
#[derive(Clone, Debug)]
pub struct Ritual {
    pub power: u8,
    pub relics: Vec<Scene>,
    /// The name of a spell and its price.
    pub spells: Vec<(String, u8)>,
    pub spell: Option<usize>,
    pub name: &'static str,
    /// The troop that gave the bodies.
    pub body: Option<(u8, Qualities)>,
    pub donors: Vec<(u8, Qualities)>,
}

/// Something sold by the piece.
#[derive(Clone, Copy, Debug)]
pub struct Offer {
    pub price: i32,
    pub stock: u16,
    /// Everything together: the price is for the whole and the stock is one.
    pub whole: bool,
}

/// Text with an optional list of choices. The player may always leave with Esc
/// unless `must_choose` is set.
#[derive(Clone, Default, Debug)]
pub struct Window {
    pub title: String,
    pub scene: Option<Scene>,
    /// Small pictures under the scene.
    pub icons: Vec<Scene>,
    pub lines: Vec<String>,
    /// Names of the columns, when the choices are rows of a table.
    pub columns: Vec<&'static str>,
    pub table: Vec<TableLine>,
    pub choices: Vec<Choice>,
    /// A line under the choices.
    pub note: Option<String>,
    pub must_choose: bool,
    /// The choice marked at first.
    pub marked: usize,
    /// Shown as the screen of the ritual stone; the text says the same.
    pub ritual: Option<Box<Ritual>>,
    /// The price of one, to show what the number typed will cost.
    pub price: Option<i32>,
    /// The number that stands in the field at first.
    pub suggested: Option<i32>,
    /// What the keys do, instead of the usual words.
    pub help: Option<&'static str>,
}

impl Window {
    pub fn new(title: impl Into<String>) -> Self {
        Window { title: title.into(), ..Default::default() }
    }
    pub fn scene(mut self, scene: Scene) -> Self {
        self.scene = Some(scene);
        self
    }
    /// Adds a text, which may have several lines.
    pub fn line(mut self, text: impl Into<String>) -> Self {
        self.lines.extend(text.into().split('\n').map(String::from));
        self
    }
    /// Adds a choice with the next digit, then letters: 1-9, a, b, c...
    pub fn choice(self, label: impl Into<String>) -> Self {
        let n = self.choices.len() as u8;
        let key = if n < 9 { b'1' + n } else { b'a' + n - 9 };
        self.keyed(key as char, label)
    }
    pub fn keyed(mut self, key: char, label: impl Into<String>) -> Self {
        self.choices.push(Choice { key, label: label.into() });
        self
    }
    pub fn heading(mut self, text: impl Into<String>) -> Self {
        self.table.push(TableLine::Heading(text.into()));
        self
    }
    pub fn fact(mut self, name: &str, value: impl ToString) -> Self {
        self.table.push(TableLine::Fact(name.into(), value.to_string()));
        self
    }
    pub fn pictures(mut self, all: Vec<(Scene, String)>) -> Self {
        self.table.push(TableLine::Pictures(all));
        self
    }
    /// Adds a choice shown as a row of the table. `warning` marks its last cell.
    pub fn row(mut self, key: char, icon: Option<Scene>, cells: Vec<String>, warning: bool) -> Self {
        let label = cells[0].clone();
        self.table.push(TableLine::Row { icon, cells, warning });
        self.keyed(key, label)
    }
    pub fn must_choose(mut self) -> Self {
        self.must_choose = true;
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cue {
    Victory,
    /// Coins ring at a pitch in Hz that depends on the sum.
    Coins(u16),
    Raise,
    Tunnel,
    Purchase(u16),
    Magic,
    Hit,
    Defeat,
    Step,
    Blocked,
}

/// A short animation on the map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Effect {
    /// The hero has cast a spell or has been moved by one.
    Spell,
    Tornado,
}

#[allow(async_fn_in_trait)]
pub trait Ui {
    /// Shows a window. Gives the index of the choice, or `None` for Esc. A
    /// window without choices waits for any key and gives `None`.
    async fn ask(&mut self, game: &Game, window: Window) -> Option<usize>;
    /// Like `ask`, for a list of own troops: `true` when the choice is to be
    /// dismissed.
    async fn ask_or_dismiss(&mut self, game: &Game, window: Window) -> Option<(usize, bool)> {
        Some((self.ask(game, window).await?, false))
    }
    /// Whether troops may really be dismissed. In 1993 nobody asked, so the robot
    /// of the tests is not asked either and its games stay the same.
    async fn confirm_dismissal(&mut self, _: &Game, _: Window) -> bool {
        true
    }
    /// Asks for a number under the text of a window; `None` for Esc and
    /// `Some(None)` for Enter with nothing typed.
    async fn number(&mut self, game: &Game, window: Window) -> Option<Option<i32>>;
    /// Shows a table of goods, one choice for each of the offers. Gives the row
    /// and how many to buy, or `None` for Esc.
    async fn amount(&mut self, game: &Game, window: Window, offers: &[Offer]) -> Option<(usize, i32)>;
    /// Asks on the map for one of the four tiles beside the hero. `suits` tells
    /// which of `SIDES` are fit for the work.
    async fn side(&mut self, game: &Game, question: &str, suits: [bool; 4]) -> Option<usize>;
    fn cue(&mut self, cue: Cue);
    /// Whether windows tell more than in 1993: the least and the most damage of
    /// troops, what each reward of a ruler gives. The rules stay the same.
    fn shows_hints(&self) -> bool {
        false
    }
    /// Whether a row that does nothing any more is left out. The robot of the tests
    /// keeps it: its games depend on the number of rows.
    fn hides_spent_rows(&self) -> bool {
        false
    }
    async fn effect(&mut self, game: &Game, effect: Effect);
    /// Shows the map of the current island and waits.
    async fn island_map(&mut self, game: &Game);
    /// Shows the hero, the army, gold and relics and waits.
    async fn hero_status(&mut self, game: &Game);

    /// The next command in battle.
    async fn order(&mut self, game: &Game, battle: &Battle) -> Order;
    /// The next step of the troop that has started to move.
    async fn step(&mut self, game: &Game, battle: &Battle) -> StepOrder;
    /// A cell of the battlefield; `None` for Esc where it is allowed.
    async fn target(&mut self, game: &Game, battle: &Battle, what: Targeting) -> Option<Pos>;
    /// Something has happened in battle; `battle` is the state after it.
    async fn watch(&mut self, game: &Game, battle: &Battle, event: Event);

    async fn tell(&mut self, game: &Game, window: Window) {
        self.ask(game, window).await;
    }
    async fn notice(&mut self, game: &Game, text: &str) {
        self.ask(game, Window::default().line(text)).await;
    }
    /// Adds Yes and No to a window. Esc means No.
    async fn confirm(&mut self, game: &Game, window: Window) -> bool {
        self.ask(game, window.keyed('y', t!("common.answer_yes")).keyed('n', t!("common.answer_no"))).await == Some(0)
    }
}
