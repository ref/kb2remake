//! The battle screen: the field of 6x5 cells on the ground of the island, the
//! creatures on it, redrawn or as they were, and the animations of what happens.

use crate::decor::Decor;
use crate::look::{self, as_in_1993, classic, hints};
use crate::mini::{self, Mini};
use crate::pixels::{Canvas, decode, upload, vec};
use crate::rules::battle::{
    Battle, COLUMNS, Cell, Event, ROWS, Targeting, Unit, damage_range,
};
use crate::rules::{FIRST_MUTANT, FOREST, GRASS, Game, MOUNTAIN, Pos, WATER, creature_name};
use crate::sound::{FALL_STEP_MS, fall_steps};
use crate::ready;
use crate::terrain::{Style, Terrain};
use macroquad::prelude::*;

mod art;
mod ground;
mod overlay;
mod old_screen;
mod plan;
mod shot;

use art::*;
#[cfg(test)]
pub use art::{NEW_FRAME, REDRAWN};
use ground::*;
use overlay::{Screen, WING};
pub use plan::{Act, far, field_cells, plan, way_on_field};
use plan::{enemy_beside, reach};
pub use shot::test_shot;

/// The room of the lines above and below the field, before `line_scale`.
const TOP: f32 = 52.0;
const BOTTOM: f32 = 46.0;
const PANEL: Color = Color::new(0.04, 0.05, 0.10, 0.88);
const GOLD: Color = Color::new(1.0, 0.86, 0.45, 1.0);
pub const FLASH_TIME: f32 = 0.4;
const NUMBER_TIME: f32 = 0.9;

/// What the player is doing, which decides the cursor and the text.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub enum Mode {
    #[default]
    Command,
    /// The active troop is moving step by step.
    Step,
    Target(Targeting),
}

/// An event being shown. `progress` runs from 0 to 1 over `duration(event)`.
#[derive(Clone, Copy, Debug)]
pub struct Animation {
    pub event: Event,
    pub progress: f32,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct BattleScene {
    pub cursor: Pos,
    /// The cell under the mouse.
    pub hover: Option<Pos>,
    pub mode: Mode,
    pub animation: Option<Animation>,
    /// Seconds, for pulsing and breathing.
    pub time: f32,
    /// The B key: brighten the troops of the player.
    pub mark_own: bool,
}

/// How long an event is shown, in seconds.
pub fn duration(event: &Event) -> f32 {
    match *event {
        Event::Start => 0.7,
        Event::Moved { .. } => 0.22,
        Event::Hit { at, fallen, .. } => match fallen {
            Some(_) => (FLASH_TIME + fall_time(at.0)).max(NUMBER_TIME),
            None => NUMBER_TIME,
        },
        Event::Halved(_) => 0.8,
        Event::Grown(_) | Event::Frozen(_) | Event::Poisoned(_) => 0.7,
        Event::EnemyPhase(_) => 0.5,
        Event::End => 0.0,
    }
}

fn fall_time(column: i32) -> f32 {
    (fall_steps(column) * FALL_STEP_MS) as f32 / 1000.0
}

/// How much the lines above and below the field grow in a large window.
fn line_scale(screen: Vec2) -> f32 {
    (screen.y / 850.0).min(screen.x / 1200.0).clamp(1.0, 3.0)
}

/// The room above and below the field in a window of this size.
fn margins(screen: Vec2) -> (f32, f32) {
    (TOP * line_scale(screen), BOTTOM * line_scale(screen))
}

/// The original field: every pixel of the pictures is a whole number of pixels
/// of the screen, so the cells grow by steps.
fn old_field(screen: Vec2, dpi: f32) -> Rect {
    let count = vec2(COLUMNS as f32, ROWS as f32);
    let (above, below) = margins(screen);
    let room = (screen - vec2(24.0, above + below + 20.0)) * dpi / count / FRAME;
    let high = room.y.floor().max(1.0);
    let wide = (high * 0.75).round().min(room.x.floor()).max(1.0);
    let size = vec2(wide, high.min((wide * 1.5).round())) * FRAME * count / dpi;
    let free = vec2(screen.x, screen.y - above - below) - size;
    let at = (vec2(0.0, above) + free / 2.0) * dpi;
    Rect::new(at.x.floor() / dpi, at.y.floor() / dpi, size.x, size.y)
}

/// Where the field lies in a window of this size.
fn field_rect(screen: Vec2) -> Rect {
    if as_in_1993() {
        return old_screen::Place::new(screen, screen_dpi_scale()).field();
    }
    if classic() {
        return old_field(screen, screen_dpi_scale());
    }
    let (above, below) = margins(screen);
    let room = screen.y - above - below - 20.0;
    let widest = (screen.x - 24.0) / COLUMNS as f32 * 6.0 / 7.0;
    // A cell has the shape of an original tile on its screen, 7:6.
    let high = (room / ROWS as f32).min(widest).max(6.0).floor();
    let wide = (high * 7.0 / 6.0).floor();
    let size = vec2(wide * COLUMNS as f32, high * ROWS as f32);
    let x = ((screen.x - size.x) / 2.0).floor();
    let y = above + ((screen.y - above - below - size.y) / 2.0).floor();
    Rect::new(x, y, size.x, size.y)
}

/// The cell under a point of the window.
pub fn cell_at(x: f32, y: f32, screen: Vec2) -> Option<Pos> {
    let field = field_rect(screen);
    if x < field.x || y < field.y || x >= field.right() || y >= field.bottom() {
        return None;
    }
    let column = ((x - field.x) / field.w * COLUMNS as f32) as i32;
    let row = ((y - field.y) / field.h * ROWS as f32) as i32;
    Some((column.min(COLUMNS as i32 - 1), row.min(ROWS as i32 - 1)))
}

/// The species last seen in every slot, enemy first: a fallen troop may be gone
/// from the battle when its flight is shown.
type Memory = [[Option<u8>; 5]; 2];

pub struct BattleView {
    /// By species, five to a sheet.
    plain: Vec<Sheet>,
    /// The same bodies with the blue taken away, as `StoreMutantFrames` does.
    mutant: Vec<Sheet>,
    redrawn: Vec<Redrawn>,
    decor: Decor,
    terrain: Terrain,
    canvas: Canvas,
    /// The tiles of `GROUNDS`.
    old_ground: [(u8, Texture2D); 4],
    memory: Memory,
}

impl BattleView {
    pub async fn load() -> BattleView {
        let images: Vec<Image> = SHEETS
            .iter()
            .map(|b| decode(b))
            .collect();
        let mut redrawn = vec![];
        for (body, name) in (0..).zip(REDRAWN) {
            let figure = ready::picture(name);
            let ground = shadow(&images[(body / 5) as usize], body);
            redrawn.extend([false, true].map(|mutant| Redrawn::new(body, mutant, figure.get_image_data(), &ground)));
        }
        BattleView {
            redrawn,
            plain: images.iter().map(|i| Sheet::new(i, 0)).collect(),
            mutant: images.iter().map(|i| Sheet::new(i, 1)).collect(),
            decor: Decor::load(),
            terrain: Terrain::new(Style::Smooth),
            canvas: Canvas::new(vec2(64.0, 64.0)),
            old_ground: GROUNDS.map(|(tile, bytes)| (tile, upload(&decode(bytes), FilterMode::Nearest))),
            memory: Default::default(),
        }
    }

    /// Draws the whole battle screen.
    pub fn draw(&mut self, game: &Game, battle: &Battle, scene: &BattleScene) {
        self.remember(battle);
        let screen = vec2(screen_width(), screen_height());
        let field = field_rect(screen);
        let cell = field.size() / vec2(COLUMNS as f32, ROWS as f32);
        if classic() {
            clear_background(BLACK);
            if as_in_1993() {
                old_screen::Place::new(screen, screen_dpi_scale()).frame();
            } else {
                draw_old_frame(field);
            }
            self.draw_old_ground(battle, field, cell);
        } else {
            self.draw_ground(game, battle, scene, screen, field);
            draw_frame(screen, field, cell);
        }
        let view = Screen { game, battle, scene, field, cell, dpi: screen_dpi_scale() };
        view.highlights();
        self.preview(&view);
        self.glow(&view);
        self.draw_troops(&view);
        self.lighten(&view);
        view.cursor();
        view.badges();
        self.draw_animation(&view);
        if as_in_1993() {
            old_screen::Place::new(screen, screen_dpi_scale()).header(&view.old_message());
            return;
        }
        view.status(screen);
        if hints() {
            view.hints(screen);
        }
    }

    fn remember(&mut self, battle: &Battle) {
        for slot in 0..5 {
            if let Some(unit) = battle.enemy[slot] {
                self.memory[0][slot] = Some(unit.species);
            }
            if let Some(unit) = battle.player[slot] {
                self.memory[1][slot] = Some(unit.species);
            }
        }
    }

    fn species(&self, view: &Screen, cell: Cell) -> Option<u8> {
        let known = |unit: Option<Unit>, side: usize, slot: usize| {
            unit.map(|u| u.species).or(self.memory[side][slot])
        };
        match cell {
            Cell::Enemy(slot) => known(view.battle.enemy[slot], 0, slot),
            Cell::Player(slot) => known(view.battle.player[slot], 1, slot.min(4)),
            _ => None,
        }
    }

    /// Where the picture of a troop goes, and how large it is.
    fn place(view: &Screen, at: Vec2) -> (Vec2, Vec2) {
        let dpi = view.dpi;
        if classic() {
            // The picture is the whole cell.
            return ((view.corner(at) * dpi).round() / dpi, view.cell);
        }
        let size = view.pixel() * FRAME / dpi;
        let corner = view.corner(at) + vec2((view.cell.x - size.x) / 2.0, view.cell.y - size.y);
        let corner = corner - vec2(0.0, view.cell.y * 0.03);
        ((corner * dpi).round() / dpi, size)
    }

    /// A troop standing at a place given in cells. `light` picks one of `LIGHTS`.
    fn troop(&self, view: &Screen, cell: Cell, at: Vec2, light: Option<usize>, tint: Color) {
        let Some(species) = self.species(view, cell) else { return };
        let enemy = matches!(cell, Cell::Enemy(_));
        let (corner, size) = Self::place(view, at);
        self.frame(self.art(view.game, species, light), corner, size, enemy, tint);
    }

    fn draw_troops(&self, view: &Screen) {
        let animation = view.scene.animation;
        for row in 0..ROWS as i32 {
            for column in 0..COLUMNS as i32 {
                let at = (column, row);
                let cell = view.battle.cell(at);
                if !matches!(cell, Cell::Enemy(_) | Cell::Player(_)) {
                    continue;
                }
                let mut light = (view.scene.mark_own && matches!(cell, Cell::Player(_)))
                    .then_some(MARKED);
                match animation.map(|a| (a.event, a.progress)) {
                    // Drawn on its way by `draw_animation`.
                    Some((Event::Moved { to, .. }, _)) if to == at => continue,
                    Some((Event::Hit { at: hit, fallen, .. }, progress)) if hit == at => {
                        let seconds = progress * duration(&animation.unwrap().event);
                        if fallen.is_none() && seconds < FLASH_TIME {
                            light = Some((seconds / FLASH_TIME * 4.0) as usize);
                        }
                    }
                    _ => {}
                }
                let frozen = matches!(cell, Cell::Enemy(n) if view.battle.frozen == Some(n));
                let tint = if frozen { Color::new(0.6, 0.85, 1.0, 1.0) } else { WHITE };
                let mut place = vec(at);
                // The active troop breathes.
                if !classic() && view.active() == Some(at) && (view.scene.time * 2.2).fract() < 0.5 {
                    place.y -= creature_scale(view.cell * view.dpi).y / view.dpi / view.cell.y;
                }
                self.troop(view, cell, place, light, tint);
            }
        }
    }

    /// A soft glow around the enemies that can be hit. It breathes slowly and is
    /// brighter on the enemy that is pointed at.
    fn glow(&self, view: &Screen) {
        if !hints() {
            return;
        }
        let step = view.pixel() / view.dpi / view.cell;
        let pulse = 0.5 + 0.5 * (view.scene.time * 2.6).sin();
        let aiming = view.scene.mode == Mode::Target(Targeting::Shot);
        for p in field_cells().filter(|&p| view.can_hit(p)) {
            let pointed = view.scene.hover == Some(p) || (aiming && view.scene.cursor == p);
            let strength = if pointed { 1.0 } else { 0.25 + 0.30 * pulse };
            // From the faint outer ring to the edge of the figure.
            for (ring, alpha) in [(3.0, 0.10), (2.0, 0.18), (1.0, 0.45)] {
                let color = Color::new(1.0, 0.36, 0.16, alpha * strength);
                for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)] {
                    let slant = if dx != 0 && dy != 0 { 0.7 } else { 1.0 };
                    let shift = (vec2(dx as f32, dy as f32) * ring * slant).round() * step;
                    let at = vec(p) + shift;
                    self.troop(view, view.battle.cell(p), at, Some(WHITENED), color);
                }
            }
        }
    }

    /// The figure of the enemy that is pointed at gets a little lighter.
    fn lighten(&self, view: &Screen) {
        if !hints() {
            return;
        }
        let aiming = view.scene.mode == Mode::Target(Targeting::Shot);
        let pointed = if aiming { Some(view.scene.cursor) } else { view.scene.hover };
        if let Some(p) = pointed.filter(|&p| view.can_hit(p)) {
            let at = vec(p);
            let light = Color::new(1.0, 0.9, 0.75, 0.22);
            self.troop(view, view.battle.cell(p), at, Some(WHITENED), light);
        }
    }

    /// The way and the place the troop would come to by a click.
    fn preview(&self, view: &Screen) {
        if !hints() {
            return;
        }
        let (Some((from, steps, flies)), Some(to)) = (view.mover(), view.scene.hover) else {
            return;
        };
        let stop = match plan(view.battle, from, steps, flies, to) {
            Some(Act::Walk(mut way)) => {
                way.truncate(steps as usize);
                way
            }
            Some(Act::Strike(mut way)) => {
                way.pop();
                way
            }
            Some(Act::Fly(at) | Act::Swoop(at)) => vec![at],
            _ => return,
        };
        let Some((&last, before)) = stop.split_last() else { return };
        // The last step of a way too long may be an enemy.
        if view.battle.cell(last) != Cell::Empty {
            return;
        }
        before.iter().for_each(|&p| view.dot_at(p, 1.0));
        let r = view.rect(last);
        let gold = Color::new(1.0, 0.85, 0.35, 0.9);
        draw_rectangle_lines(r.x + 3.0, r.y + 3.0, r.w - 6.0, r.h - 6.0, 4.0, gold);
        let place = vec(last);
        self.troop(view, view.battle.cell(from), place, None, Color::new(1.0, 1.0, 1.0, 0.55));
        if flies {
            let dot = view.dot() * 2.0;
            view.icon(&WING, r.point() + vec2(dot * 2.0, dot * 2.0), dot, 1.0);
        }
    }

    fn draw_animation(&self, view: &Screen) {
        let Some(Animation { event, progress }) = view.scene.animation else { return };
        let progress = progress.clamp(0.0, 1.0);
        let seconds = progress * duration(&event);
        match event {
            Event::Moved { from, to } => {
                let cell = view.battle.cell(to);
                let t = progress * progress * (3.0 - 2.0 * progress);
                self.troop(view, cell, vec(from).lerp(vec(to), t), None, WHITE);
            }
            Event::Hit { at, damage, killed, fallen, resisted, .. } => {
                if resisted && hints() {
                    view.parry(at, seconds / NUMBER_TIME);
                }
                if let Some(cell) = fallen {
                    if seconds < FLASH_TIME {
                        let light = (seconds / FLASH_TIME * 4.0) as usize;
                        self.troop(view, cell, vec(at), Some(light.min(WHITENED)), WHITE);
                    } else {
                        self.flight(view, cell, at, seconds - FLASH_TIME);
                    }
                }
                if damage > 0 && hints() {
                    let t = (seconds / NUMBER_TIME).min(1.0);
                    let middle = view.corner(vec(at)) + view.cell * vec2(0.5, 0.42 - 0.25 * t);
                    let alpha = ((1.0 - t) * 3.0).min(1.0);
                    let color = Color::new(1.0, 0.35, 0.25, alpha);
                    view.shout(&format!("-{damage}"), middle, view.cell.y * 0.30, color);
                    // `ApplyDamage` gives 65535 for a troop that is wiped out.
                    if killed > 0 && killed < u16::MAX {
                        let below = middle + vec2(0.0, view.cell.y * 0.23);
                        let color = Color::new(1.0, 0.86, 0.45, alpha);
                        view.shout(&t!("battle.killed", n = killed), below, view.cell.y * 0.21, color);
                    }
                }
            }
            Event::Halved(at) => view.label(at, t!("battle.halved"), GOLD),
            Event::Frozen(at) => {
                view.sparks(at, progress, Color::new(0.70, 0.95, 1.0, 1.0), 1.0);
                view.label(at, t!("battle.frozen"), Color::new(0.65, 0.92, 1.0, 1.0));
            }
            Event::Poisoned(at) => {
                view.sparks(at, progress, Color::new(0.55, 0.95, 0.20, 1.0), -1.0);
                view.label(at, t!("battle.poisoned"), Color::new(0.65, 1.0, 0.35, 1.0));
            }
            Event::Grown(at) => view.sparks(at, progress, GOLD, -1.0),
            // The battle of 1993 had no such words.
            Event::Start | Event::EnemyPhase(_) if as_in_1993() => {}
            Event::Start => view.banner(t!("battle.start")),
            Event::EnemyPhase(true) => view.banner(t!("battle.enemy_turn")),
            Event::EnemyPhase(false) => view.banner(t!("battle.your_turn")),
            Event::End => {}
        }
    }

    /// `RemoveFallenUnit`: the white shape of the troop leaves for the far edge
    /// by thirds of a cell, leaving a trail.
    fn flight(&self, view: &Screen, cell: Cell, at: Pos, seconds: f32) {
        let steps = fall_steps(at.0);
        let done = (seconds * 1000.0) as u32 / FALL_STEP_MS;
        if done >= steps {
            return;
        }
        let direction = if at.0 > 2 { -1.0 } else { 1.0 };
        for i in 0..=done {
            let place = vec2(at.0 as f32 + direction * i as f32 / 3.0, at.1 as f32);
            let alpha = 0.9 - ((done - i) as f32 / 6.0).min(0.8);
            let tint = Color::new(1.0, 1.0, 1.0, alpha);
            self.troop(view, cell, place, Some(WHITENED), tint);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_point_of_the_field_finds_its_cell() {
        for screen in [vec2(1512.0, 945.0), vec2(1920.0, 1080.0), vec2(640.0, 900.0)] {
            let field = field_rect(screen);
            assert!(field.x >= 0.0 && field.right() <= screen.x, "{screen}");
            let (above, below) = margins(screen);
            assert!(field.y >= above - 1.0 && field.bottom() <= screen.y - below + 1.0);
            let cell = field.size() / vec2(6.0, 5.0);
            for column in 0..6 {
                for row in 0..5 {
                    let p = field.point() + vec2(column as f32 + 0.5, row as f32 + 0.5) * cell;
                    assert_eq!(cell_at(p.x, p.y, screen), Some((column, row)));
                }
            }
            assert_eq!(cell_at(field.x - 1.0, field.y + 1.0, screen), None);
            assert_eq!(cell_at(field.x + 1.0, field.bottom(), screen), None);
        }
    }

    #[test]
    fn the_original_field_fits_and_has_whole_pixels() {
        for dpi in [1.0, 2.0] {
            for screen in [vec2(1512.0, 945.0), vec2(1920.0, 1080.0), vec2(1280.0, 800.0), vec2(700.0, 900.0)] {
                let field = old_field(screen, dpi);
                assert!(field.x >= 0.0 && field.right() <= screen.x, "{screen}");
                let (above, below) = margins(screen);
                assert!(field.y >= above - 1.0 && field.bottom() <= screen.y - below, "{screen}");
                let pixel = field.size() * dpi / vec2(6.0, 5.0) / FRAME;
                assert!((pixel - pixel.round()).abs().max_element() < 0.001, "{screen} {pixel}");
            }
        }
    }

}
