//! What lies over the field: the cursor, the marks, the numbers of the troops and
//! the lines above and below.

use super::*;

const PLAYER_BADGE: Color = Color::new(0.13, 0.27, 0.66, 0.95);
const ENEMY_BADGE: Color = Color::new(0.64, 0.13, 0.13, 0.95);

const SHIELD: [&str; 8] =
    ["kkkkkkk", "kwbwbbk", "kwbwbbk", "kwwwwwk", "kbbwbdk", "kkbwdkk", ".kkwkk.", "..kkk.."];
const ARROW: [&str; 7] = [
    "kkkk...kkk...",
    "krrrk..kwwk..",
    ".krrkkkkwwwk.",
    "..kyyyyywwwwk",
    ".krrkkkkwwwk.",
    "krrrk..kwwk..",
    "kkkk...kkk...",
];
pub(super) const WING: [&str; 9] = [
    "kk.........kk",
    "kwk.......kwk",
    "kwwkk...kkwwk",
    "kwwwwk.kwwwwk",
    ".kwwwwkwwwwk.",
    ".kbwwwwwwwbk.",
    "..kbbwwwbbk..",
    "...kkkwkkk...",
    ".....kkk.....",
];
const MARK: [&str; 5] = [".kkk.", "kyyyk", "kywyk", "kyyyk", ".kkk."];

fn icon_color(letter: u8) -> Option<Color> {
    let (r, g, b, a) = match letter {
        b'k' => (0.05, 0.06, 0.10, 0.95),
        b'w' => (0.95, 0.97, 1.0, 1.0),
        b'b' => (0.36, 0.58, 0.95, 1.0),
        b'd' => (0.20, 0.36, 0.72, 1.0),
        b'y' => (0.86, 0.62, 0.28, 1.0),
        b'r' => (1.0, 0.30, 0.22, 1.0),
        _ => return None,
    };
    Some(Color::new(r, g, b, a))
}

/// Text that stays sharp on dense screens, centred on a point.
fn text(line: &str, middle: Vec2, size: f32, color: Color) {
    if classic() {
        let (wide, high) = (look::width(line, size), look::height(size));
        return look::text(line, middle.x - wide / 2.0, middle.y + high / 2.0, size, color);
    }
    let dpi = screen_dpi_scale();
    let pixels = (size * dpi).round().max(8.0) as u16;
    let measure = measure_text(line, None, pixels, 1.0 / dpi);
    let params = TextParams {
        font_size: pixels,
        font_scale: 1.0 / dpi,
        color,
        ..Default::default()
    };
    let x = ((middle.x - measure.width / 2.0) * dpi).round() / dpi;
    // Digits and capitals stand about 0.62 of the size above the base line.
    let y = ((middle.y + size * 0.31) * dpi).round() / dpi;
    draw_text_ex(line, x, y, params);
}

fn text_width(line: &str, size: f32) -> f32 {
    if classic() {
        return look::width(line, size);
    }
    let dpi = screen_dpi_scale();
    measure_text(line, None, (size * dpi).round().max(8.0) as u16, 1.0 / dpi).width
}

/// The size, or a smaller one with which the line fits.
fn fitted(line: &str, size: f32, room: f32) -> f32 {
    if classic() {
        return look::fitting(line.chars().count(), size, room);
    }
    size * (room / text_width(line, size)).min(1.0)
}

/// What the parts of one frame of the screen need to know.
pub(super) struct Screen<'a> {
    pub(super) game: &'a Game,
    pub(super) battle: &'a Battle,
    pub(super) scene: &'a BattleScene,
    pub(super) field: Rect,
    pub(super) cell: Vec2,
    pub(super) dpi: f32,
}

impl Screen<'_> {
    /// Physical pixels of the screen for a pixel of a creature.
    pub(super) fn pixel(&self) -> Vec2 {
        if classic() {
            return (self.cell * self.dpi / FRAME).round();
        }
        creature_scale(self.cell * self.dpi * vec2(1.04, 0.96))
    }

    /// The top left corner of a place given in cells.
    pub(super) fn corner(&self, at: Vec2) -> Vec2 {
        self.field.point() + at * self.cell
    }

    pub(super) fn rect(&self, at: Pos) -> Rect {
        let corner = self.corner(vec(at));
        Rect::new(corner.x, corner.y, self.cell.x, self.cell.y)
    }

    /// The troop that is waiting for orders or moving.
    pub(super) fn active(&self) -> Option<Pos> {
        if self.scene.mode == Mode::Command && self.scene.animation.is_none() {
            // Orders go to the troop under the cursor.
            let at = self.scene.cursor;
            return matches!(self.battle.cell(at), Cell::Player(slot) if self.battle.can_move[slot])
                .then_some(at);
        }
        self.battle.active_slot().map(|_| self.battle.cursor)
    }

    /// Where the cursor is shown.
    fn pointed(&self) -> Pos {
        match self.scene.mode {
            Mode::Step => self.battle.cursor,
            _ => self.scene.cursor,
        }
    }

    pub(super) fn highlights(&self) {
        self.options();
        // In 1993 only the cursor showed whose turn it is.
        if classic() {
            return;
        }
        let Some(at) = self.active() else { return };
        let r = self.rect(at);
        let pulse = 0.5 + 0.5 * (self.scene.time * 4.0).sin();
        let glow = Color::new(1.0, 0.85, 0.30, 0.16 + 0.10 * pulse);
        draw_rectangle(r.x, r.y, r.w, r.h, glow);
        let ring = Color::new(1.0, 0.85, 0.35, 0.75);
        draw_rectangle_lines(r.x + 2.0, r.y + 2.0, r.w - 4.0, r.h - 4.0, 4.0, ring);
    }

    /// The active troop with its place, its steps and whether a click flies.
    pub(super) fn mover(&self) -> Option<(Pos, u8, bool)> {
        if self.scene.animation.is_some() {
            return None;
        }
        let at = self.active()?;
        let Cell::Player(slot) = self.battle.cell(at) else { return None };
        let unit = self.battle.player[slot]?;
        match self.scene.mode {
            Mode::Command => Some((at, self.game.creature(unit.species).movement, unit.can_fly)),
            Mode::Step => Some((at, self.battle.steps_left, false)),
            Mode::Target(_) => None,
        }
    }

    /// Where the active troop can walk. A flyer can go anywhere: nothing to mark.
    fn options(&self) {
        if !hints() {
            return;
        }
        let Some((at, steps, flies)) = self.mover() else { return };
        if flies {
            return;
        }
        let mut cells: Vec<Pos> = reach(self.battle, at, steps).into_iter().map(|n| n.0).collect();
        cells.retain(|&p| self.battle.cell(p) == Cell::Empty);
        cells.iter().for_each(|&p| self.dot_at(p, 0.85));
    }

    /// A small mark in the middle of a cell.
    pub(super) fn dot_at(&self, at: Pos, alpha: f32) {
        let r = self.rect(at);
        let dot = self.dot();
        let size = vec2(MARK[0].len() as f32, MARK.len() as f32) * dot;
        self.icon(&MARK, r.point() + (r.size() - size) / 2.0, dot, alpha);
    }

    /// Whether the active troop can hit this enemy now.
    pub(super) fn can_hit(&self, at: Pos) -> bool {
        if !matches!(self.battle.cell(at), Cell::Enemy(_)) {
            return false;
        }
        if self.scene.mode == Mode::Target(Targeting::Shot) {
            return self.scene.animation.is_none();
        }
        let Some((from, steps, flies)) = self.mover() else { return false };
        let act = plan(self.battle, from, steps, flies, at);
        matches!(act, Some(Act::Shoot | Act::Strike(_) | Act::Swoop(_)))
    }

    /// The side of a pixel of the small pictures, whole on the screen.
    pub(super) fn dot(&self) -> f32 {
        (self.cell.y * self.dpi / 72.0).round().max(1.0) / self.dpi
    }

    /// A small picture from letters, see `icon_color`.
    pub(super) fn icon(&self, rows: &[&str], at: Vec2, dot: f32, alpha: f32) {
        let at = (at * self.dpi).round() / self.dpi;
        for (y, row) in rows.iter().enumerate() {
            for (x, letter) in row.bytes().enumerate() {
                if let Some(color) = icon_color(letter) {
                    let corner = at + vec2(x as f32, y as f32) * dot;
                    let color = Color { a: color.a * alpha, ..color };
                    draw_rectangle(corner.x, corner.y, dot, dot, color);
                }
            }
        }
    }

    /// The shield that has taken a blow, large over the troop.
    pub(super) fn parry(&self, at: Pos, progress: f32) {
        let r = self.rect(at);
        let dot = self.dot() * 4.0;
        let size = vec2(SHIELD[0].len() as f32, SHIELD.len() as f32) * dot;
        let up = progress * self.cell.y * 0.12;
        let corner = vec2(r.x + (r.w - size.x) / 2.0, r.y + r.h * 0.40 - size.y / 2.0 - up);
        self.icon(&SHIELD, corner, dot, ((1.0 - progress) * 2.0).clamp(0.0, 1.0));
    }

    /// The pulsing corners of `PulseCell`, coloured by what is being chosen.
    pub(super) fn cursor(&self) {
        if self.scene.animation.is_some() {
            return;
        }
        if classic() {
            return self.old_cursor();
        }
        let color = match self.scene.mode {
            Mode::Command => WHITE,
            Mode::Step => Color::new(1.0, 0.95, 0.30, 1.0),
            Mode::Target(Targeting::Shot) => Color::new(1.0, 0.32, 0.25, 1.0),
            Mode::Target(_) => Color::new(0.55, 0.95, 1.0, 1.0),
        };
        let pulse = 0.5 + 0.5 * (self.scene.time * 7.0).sin();
        let r = self.rect(self.pointed());
        let inset = 3.0 + pulse * self.cell.y * 0.035;
        let (long, thick) = (self.cell.y * 0.22, (self.cell.y * 0.030).max(3.0).round());
        let dark = Color::new(0.0, 0.0, 0.0, 0.7);
        for right in [false, true] {
            for low in [false, true] {
                let x = if right { r.right() - inset } else { r.x + inset };
                let y = if low { r.bottom() - inset } else { r.y + inset };
                for (grow, tint) in [(2.0, dark), (0.0, color)] {
                    let left = if right { x - long } else { x };
                    let top = if low { y - thick } else { y };
                    let size = vec2(long, thick) + grow * 2.0;
                    draw_rectangle(left - grow, top - grow, size.x, size.y, tint);
                    let left = if right { x - thick } else { x };
                    let top = if low { y - long } else { y };
                    let size = vec2(thick, long) + grow * 2.0;
                    draw_rectangle(left - grow, top - grow, size.x, size.y, tint);
                }
            }
        }
    }

    /// `PulseCell`: corners that change between green and a colour. The lines are two
    /// pixels high and three wide.
    fn old_cursor(&self) {
        let color = match self.scene.mode {
            _ if (self.scene.time * 4.0).fract() < 0.5 => look::GREEN,
            Mode::Command => BLACK,
            Mode::Step => Color::new(1.0, 1.0, 1.0 / 3.0, 1.0),
            Mode::Target(Targeting::Shot) => Color::new(1.0, 1.0 / 3.0, 1.0 / 3.0, 1.0),
            Mode::Target(_) => WHITE,
        };
        let pixel = self.pixel() / self.dpi;
        let corner = self.rect(self.pointed()).point();
        // The upright lines stick out one pixel beside the level ones.
        for (arm, left, right, low) in
            [(vec2(16.0, 2.0), 10.0, 70.0, 50.0), (vec2(3.0, 11.0), 9.0, 84.0, 41.0)]
        {
            for at in [vec2(left, 1.0), vec2(right, 1.0), vec2(left, low), vec2(right, low)] {
                let at = corner + at * pixel;
                draw_rectangle(at.x, at.y, arm.x * pixel.x, arm.y * pixel.y, color);
            }
        }
    }

    /// The sizes of the troops; a moving one gets its number when it arrives.
    pub(super) fn badges(&self) {
        let moving = match self.scene.animation {
            Some(Animation { event: Event::Moved { to, .. }, .. }) => Some(to),
            _ => None,
        };
        for column in 0..COLUMNS as i32 {
            for row in 0..ROWS as i32 {
                let at = (column, row);
                let cell = self.battle.cell(at);
                if matches!(cell, Cell::Enemy(_) | Cell::Player(_)) && moving != Some(at) {
                    self.badge(at, cell);
                }
            }
        }
    }

    /// The size of the troop, behind its back.
    fn badge(&self, at: Pos, cell: Cell) {
        let count = self.battle.counts[at.0 as usize][at.1 as usize];
        if count == 0 {
            return;
        }
        let line = count.to_string();
        let size = (self.cell.y * 0.19).max(14.0);
        let wide = (text_width(&line, size) + size * 0.55).max(size * 1.5);
        let high = size * 0.95;
        let r = self.rect(at);
        // `DrawCellCount` wrote every number on black in the right corner.
        let old = classic();
        let own = matches!(cell, Cell::Player(_));
        let enemy = old || !own;
        let edge = if old { 0.0 } else { 7.0 };
        let (wide, high) = if old {
            let letter = self.pixel() * 8.0 / self.dpi;
            (letter.x * line.len() as f32, letter.y)
        } else {
            (wide, high)
        };
        let x = if enemy { r.right() - wide - edge } else { r.x + edge };
        let y = r.bottom() - high - edge;
        if old {
            draw_rectangle(x, y, wide, high, BLACK);
            look::exact(&line, vec2(x, y), self.pixel());
        } else {
            let color = if own { PLAYER_BADGE } else { ENEMY_BADGE };
            draw_rectangle(x - 2.0, y - 2.0, wide + 4.0, high + 4.0, Color::new(0.0, 0.0, 0.0, 0.75));
            draw_rectangle(x, y, wide, high, color);
            text(&line, vec2(x + wide / 2.0, y + high / 2.0), size, WHITE);
        }

        if !hints() {
            return;
        }
        // The health of the whole troop, on the free part of the lower edge.
        let Some(unit) = self.battle.unit(cell) else { return };
        let (left, right) = if enemy { (r.x + 9.0, x - 5.0) } else { (x + wide + 5.0, r.right() - 9.0) };
        let full = self.full_health(&unit) as f32;
        let part = (unit.hit_points as f32 / full).clamp(0.0, 1.0);
        let thick = (high * 0.42).round();
        let top = y + high - thick;
        let room = right - left;
        draw_rectangle(left - 2.0, top - 2.0, room + 4.0, thick + 4.0, Color::new(0.0, 0.0, 0.0, 0.75));
        let color = match part {
            0.6.. => Color::new(0.33, 0.78, 0.30, 1.0),
            0.3.. => Color::new(0.93, 0.74, 0.22, 1.0),
            _ => Color::new(0.88, 0.26, 0.20, 1.0),
        };
        // What the present blow has taken stays pale for a moment.
        if let Some(Animation { event: Event::Hit { at: hit, damage, .. }, progress }) = self.scene.animation
            && hit == at
            && progress < 0.6
        {
            let before = ((unit.hit_points as f32 + damage as f32) / full).min(1.0);
            draw_rectangle(left, top, (room * before).round(), thick, Color::new(1.0, 0.92, 0.80, 1.0));
        }
        draw_rectangle(left, top, (room * part).round().max(2.0), thick, color);

        // The blows the troop will still shrug off, a shield for each.
        let shields = self.battle.shields(&unit);
        let dot = self.dot();
        let wide = (SHIELD[0].len() as f32 + 1.0) * dot;
        let dot = if wide * 6.0 > room { room / 6.0 / (wide / dot) } else { dot };
        let step = (SHIELD[0].len() as f32 + 1.0) * dot;
        let high = SHIELD.len() as f32 * dot;
        let lost = matches!(self.scene.animation, Some(Animation {
            event: Event::Hit { at: hit, resisted: true, .. }, progress,
        }) if hit == at && progress < 0.5);
        for n in 0..shields + lost as u8 {
            let alpha = if n == shields { 0.45 } else { 1.0 };
            let along = if enemy { n as f32 * step } else { room - (n + 1) as f32 * step };
            self.icon(&SHIELD, vec2(left + along, top - high - dot * 2.0), dot, alpha);
        }

        if unit.can_fly {
            let dot = self.dot();
            let size = vec2(WING[0].len() as f32, WING.len() as f32) * dot;
            let x = if enemy { r.right() - size.x - 9.0 } else { r.x + 9.0 };
            self.icon(&WING, vec2(x, y - size.y - 5.0), dot, 1.0);
        }

        // The arrows of a shooter, above its number.
        if unit.shots > 0 {
            let blocked = own && enemy_beside(self.battle, at);
            let line = unit.shots.to_string();
            let size = size * 0.82;
            let dot = self.dot();
            let arrow = ARROW[0].len() as f32 * dot;
            let wide = arrow + text_width(&line, size) + dot * 6.0;
            let high = size * 0.95;
            let x = if enemy { r.right() - wide - 7.0 } else { r.x + 7.0 };
            let y = y - high - 5.0;
            let alpha = if blocked { 0.40 } else { 1.0 };
            draw_rectangle(x - 2.0, y - 2.0, wide + 4.0, high + 4.0, Color::new(0.0, 0.0, 0.0, 0.75));
            let middle = y + (high - ARROW.len() as f32 * dot) / 2.0;
            self.icon(&ARROW, vec2(x + dot * 2.0, middle), dot, alpha);
            let right = x + arrow + dot * 4.0 + text_width(&line, size) / 2.0;
            text(&line, vec2(right, y + high / 2.0), size, Color { a: alpha, ..GOLD });
            if blocked {
                let red = Color::new(0.95, 0.25, 0.20, 1.0);
                draw_line(x, y + high, x + wide, y, dot * 1.5, red);
            }
        }
    }

    /// The health a troop had at first, or more when it has grown.
    fn full_health(&self, unit: &Unit) -> i32 {
        let one = self.game.creature(unit.species).defense as i32;
        one.saturating_mul(unit.initial_count as i32).max(unit.hit_points).max(1)
    }

    /// The health and the damage of a troop.
    fn strength(&self, cell: Cell, unit: &Unit) -> String {
        let one = self.game.creature(unit.species).defense;
        let full = self.full_health(unit);
        let (least, most) = damage_range(self.game, cell, unit);
        let damage = if least == most { most.to_string() } else { format!("{least}-{most}") };
        t!("battle.strength", health = unit.hit_points, full = full, one = one, damage = damage)
    }

    pub(super) fn shout(&self, line: &str, middle: Vec2, size: f32, color: Color) {
        let shadow = Color::new(0.0, 0.0, 0.0, color.a * 0.85);
        let step = (size * 0.06).max(2.0);
        for offset in [vec2(-step, 0.0), vec2(step, 0.0), vec2(0.0, -step), vec2(step, step)] {
            text(line, middle + offset, size, shadow);
        }
        text(line, middle, size, color);
    }

    /// A framed word on the lower part of a cell, like `ShowHalved`.
    pub(super) fn label(&self, at: Pos, line: &str, color: Color) {
        let r = self.rect(at);
        let size = (self.cell.y * 0.20).max(16.0);
        let wide = text_width(line, size) + size;
        let middle = vec2(r.x + r.w / 2.0, r.y + r.h * 0.62);
        let (x, y) = (middle.x - wide / 2.0, middle.y - size * 0.7);
        if classic() {
            draw_rectangle(x, y, wide, size * 1.4, look::BAR);
            return text(line, middle, size, WHITE);
        }
        draw_rectangle(x, y, wide, size * 1.4, PANEL);
        draw_rectangle_lines(x, y, wide, size * 1.4, 3.0, color);
        text(line, middle, size, color);
    }

    /// Small crosses drifting over a cell: up for `way` -1, down for 1.
    pub(super) fn sparks(&self, at: Pos, progress: f32, color: Color, way: f32) {
        let r = self.rect(at);
        let arm = (self.cell.y * 0.035).max(3.0);
        for i in 0..14 {
            let t = (progress * 1.6 + i as f32 * 0.137).fract();
            let x = r.x + r.w * (0.15 + 0.7 * ((i as f32 * 0.618).fract()));
            let y = r.y + r.h * if way < 0.0 { 0.9 - 0.8 * t } else { 0.1 + 0.8 * t };
            let tint = Color { a: (t * std::f32::consts::PI).sin(), ..color };
            draw_rectangle(x - arm, y - arm / 4.0, arm * 2.0, arm / 2.0, tint);
            draw_rectangle(x - arm / 4.0, y - arm, arm / 2.0, arm * 2.0, tint);
        }
    }

    pub(super) fn banner(&self, line: &str) {
        let size = (self.cell.y * 0.30).max(24.0);
        let middle = self.field.point() + self.field.size() / 2.0;
        let high = size * 1.7;
        let wide = text_width(line, size) + size * 2.0;
        let corner = (middle - vec2(wide, high) / 2.0).round();
        let place = Rect::new(corner.x, corner.y, wide, high);
        if classic() {
            look::dialog(place, 3.0);
        } else {
            crate::hud::frame(place);
        }
        text(line, middle, size, GOLD);
    }

    /// The line `AwaitCellKey` writes above the field.
    fn message(&self) -> String {
        match self.scene.mode {
            Mode::Target(Targeting::OwnTroop) => {
                return t!("battle.choose_own").into();
            }
            Mode::Target(Targeting::EnemyTroop) => {
                return t!("battle.choose_enemy").into();
            }
            Mode::Target(Targeting::Place) => return t!("battle.choose_place").into(),
            _ => {}
        }
        let aiming = self.scene.mode == Mode::Target(Targeting::Shot);
        // The mouse over an enemy is enough to look at it.
        let enemy = |p: &Pos| matches!(self.battle.cell(*p), Cell::Enemy(_));
        let at = self.scene.hover.filter(enemy).unwrap_or(self.pointed());
        match self.battle.cell(at) {
            Cell::Player(slot) if slot < 5 => self.troop_line(slot),
            // An enemy can be looked at.
            Cell::Enemy(slot) if self.battle.enemy[slot].is_some() && hints() => {
                let unit = self.battle.enemy[slot].expect("checked");
                format!("{}     {}", creature_name(unit.species), self.strength(self.battle.cell(at), &unit))
            }
            _ if aiming => t!("battle.choose_enemy").into(),
            _ => t!("battle.choose_order").into(),
        }
    }

    /// The same line in the words of 1993.
    pub(super) fn old_message(&self) -> String {
        if matches!(self.scene.mode, Mode::Target(_)) {
            return self.message();
        }
        let Cell::Player(slot) = self.battle.cell(self.pointed()) else {
            return t!("battle.old_keys").into();
        };
        let Some(unit) = self.battle.player.get(slot).copied().flatten() else { return String::new() };
        if !self.battle.can_move[slot] {
            return self.troop_line(slot);
        }
        let movement = match self.scene.mode {
            Mode::Step => self.battle.steps_left,
            _ => self.game.creature(unit.species).movement,
        };
        let name = creature_name(unit.species).to_uppercase();
        let mut line = format!("{name}  {}", t!("battle.old_movement", n = movement));
        if unit.shots > 0 {
            line += &format!(" / {}", t!("battle.old_shots", n = unit.shots));
        }
        if unit.can_fly {
            line += &format!(" / {}", t!("battle.old_flight"));
        }
        line
    }

    fn troop_line(&self, slot: usize) -> String {
        let Some(unit) = self.battle.player[slot] else { return String::new() };
        if !self.battle.can_move[slot] {
            return if self.battle.uncontrolled[slot] {
                t!("battle.uncontrolled").into()
            } else {
                t!("battle.moved").into()
            };
        }
        let movement = match self.scene.mode {
            Mode::Command => self.game.creature(unit.species).movement,
            Mode::Step => self.battle.steps_left,
            // The original writes 0 while aiming.
            Mode::Target(_) => 0,
        };
        let mut line = format!("{}     ", creature_name(unit.species));
        if hints() {
            line += &format!("{}  /  ", self.strength(Cell::Player(slot), &unit));
        }
        line += &t!("battle.movement", n = movement);
        if unit.shots > 0 {
            line += &format!("  /  {}", t!("battle.shots", n = unit.shots));
        }
        if unit.can_fly {
            line += &format!("  /  {}", t!("battle.flight"));
        }
        line
    }

    pub(super) fn status(&self, screen: Vec2) {
        let s = line_scale(screen);
        let high = (TOP - 8.0) * s;
        draw_rectangle(0.0, 0.0, screen.x, high, crate::hud::panel());
        let time = if self.game.extra_days > 0 {
            t!("battle.days", n = self.game.extra_days)
        } else {
            t!("battle.weeks", n = self.game.weeks)
        };
        let middle = high / 2.0;
        let line = self.message();
        // Both parts of the line have letters of one size.
        let size = fitted(&line, 26.0 * s, screen.x - text_width(&time, 26.0 * s) - 80.0 * s);
        let right = text_width(&time, size);
        text(&time, vec2(screen.x - 20.0 * s - right / 2.0, middle), size, WHITE);
        let wide = text_width(&line, size);
        text(&line, vec2(20.0 * s + wide / 2.0, middle), size, GOLD);
    }

    pub(super) fn hints(&self, screen: Vec2) {
        let keys = match self.scene.mode {
            Mode::Command => t!("battle.help_command"),
            Mode::Step => t!("battle.help_step"),
            Mode::Target(Targeting::Shot) => t!("battle.help_shot"),
            Mode::Target(_) => t!("battle.help_target"),
        };
        let s = line_scale(screen);
        let top = screen.y - (BOTTOM - 10.0) * s;
        draw_rectangle(0.0, top, screen.x, screen.y - top, crate::hud::panel());
        let lines = crate::hud::key_lines(keys, 21.0 * s, screen.x - 32.0 * s);
        let step = (screen.y - top) / lines.len() as f32;
        for (n, line) in lines.iter().enumerate() {
            let size = fitted(line, 21.0 * s, screen.x - 32.0 * s);
            text(line, vec2(screen.x / 2.0, top + step * (n as f32 + 0.5)), size, crate::hud::DIM);
        }
    }
}
