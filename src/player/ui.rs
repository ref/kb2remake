//! How the rules reach the player: windows, choices and the orders of a battle.

use super::*;

impl Player {
    /// Shows a window till a choice is made. `true` when it was made with the second
    /// key, which acts on the marked choice.
    async fn choose(
        &mut self,
        game: &Game,
        window: rules::Window,
        second: Option<KeyCode>,
    ) -> Option<(usize, bool)> {
        self.interrupted = true;
        // Enter must not start a battle or buy anything by accident.
        let mut selected = window.choices.iter().position(|c| c.key == 'n').unwrap_or(window.marked);
        selected = selected.min(window.choices.len().saturating_sub(1));
        let opened = get_time();
        if window.ritual.is_some() {
            self.ritual = None;
        }
        loop {
            self.draw_scene(game);
            let places = self.draw_window(game, &window, selected);
            self.next_frame().await;
            let under = places.iter().position(|p| p.contains(self.input.mouse));
            if let (Some(n), true) = (under, self.input.mouse_moved) {
                selected = n;
            }
            let count = window.choices.len();
            if count == 0 {
                // A key pressed a moment ago was meant for something else.
                let ready = get_time() - opened > 0.2;
                if ready && (self.input.click || self.input.key.is_some()) {
                    return None;
                }
                continue;
            }
            if self.input.click && let Some(n) = under {
                self.stay_at_ritual(window, n);
                return Some((n, false));
            }
            match self.input.key {
                Some(KeyCode::Escape) if !window.must_choose => return None,
                Some(KeyCode::Up) => selected = (selected + count - 1) % count,
                Some(KeyCode::Down) => selected = (selected + 1) % count,
                Some(KeyCode::Enter | KeyCode::KpEnter) => {
                    self.stay_at_ritual(window, selected);
                    return Some((selected, false));
                }
                Some(key) if Some(key) == second => return Some((selected, true)),
                Some(key) => {
                    let picked = letter(key);
                    if let Some(n) = window.choices.iter().position(|c| Some(c.key) == picked) {
                        self.stay_at_ritual(window, n);
                        return Some((n, false));
                    }
                }
                None => {}
            }
        }
    }
}

impl Ui for Player {
    fn shows_hints(&self) -> bool {
        hints()
    }
    fn hides_spent_rows(&self) -> bool {
        true
    }
    async fn ask(&mut self, game: &Game, window: rules::Window) -> Option<usize> {
        Some(self.choose(game, window, None).await?.0)
    }

    async fn ask_or_dismiss(&mut self, game: &Game, window: rules::Window) -> Option<(usize, bool)> {
        self.choose(game, window, Some(KeyCode::D)).await
    }

    async fn confirm_dismissal(&mut self, game: &Game, window: rules::Window) -> bool {
        self.confirm(game, window).await
    }

    async fn number(&mut self, game: &Game, window: rules::Window) -> Option<Option<i32>> {
        Some(self.type_line(game, window, true, 6).await?.parse().ok())
    }

    async fn amount(
        &mut self,
        game: &Game,
        mut window: rules::Window,
        offers: &[Offer],
    ) -> Option<(usize, i32)> {
        self.interrupted = true;
        window.columns.push(t!("hiring.column"));
        window.help = Some(t!("hiring.help"));
        let mut row = window.marked;
        let mut wanted = 0;
        loop {
            let mut shown = window.clone();
            let rows = shown.table.iter_mut().filter_map(|line| match line {
                TableLine::Row { cells, .. } => Some(cells),
                TableLine::Heading(_) | TableLine::Fact(..) | TableLine::Pictures(_) => None,
            });
            for (n, cells) in rows.enumerate() {
                let marked = n == row && !offers[n].whole;
                cells.push(if marked { format!("< {wanted} >") } else { String::new() });
            }
            let rules::Offer { price, stock, whole } = offers[row];
            let stock = stock as i32;
            if whole {
                wanted = stock;
            }
            // A poor hero is asked for a random part of the price.
            let up_to = self.shows_hints() && game.haggles();
            let total = match (stock, wanted) {
                (0, _) => t!("hiring.nobody").into(),
                (_, 0) => t!("hiring.how_many").into(),
                _ if whole && up_to => t!("hiring.buy_all_up_to", price = price),
                _ if whole => t!("hiring.buy_all", price = price),
                _ if up_to => t!("hiring.buy_up_to", n = wanted, price = price * wanted),
                _ => t!("hiring.buy", n = wanted, price = price * wanted),
            };
            shown = shown.keyed('$', total);
            self.draw_scene(game);
            let places =
                hud::window(&shown, row, None, self.window_place(), |scene, area| self.picture(game, scene, area));
            self.next_frame().await;

            let before = row;
            let mut change = self.input.wheel.clamp(-1.0, 1.0).round() as i32;
            let mut buy = false;
            if self.input.click {
                match places.iter().position(|p| p.contains(self.input.mouse)) {
                    Some(n) if n == offers.len() => buy = true,
                    Some(n) if n == row => change = 1,
                    Some(n) => row = n,
                    None => {}
                }
            }
            if self.input.right_click {
                change = -1;
            }
            match self.input.key {
                Some(KeyCode::Escape) => return None,
                Some(KeyCode::Up) => row = (row + offers.len() - 1) % offers.len(),
                Some(KeyCode::Down) => row = (row + 1) % offers.len(),
                Some(KeyCode::Left) => change = -1,
                Some(KeyCode::Right) => change = 1,
                Some(KeyCode::Enter | KeyCode::KpEnter) => buy = true,
                Some(key) => {
                    let picked = window.choices.iter().position(|c| Some(c.key) == letter(key));
                    row = picked.unwrap_or(row);
                }
                None => {}
            }
            if row != before {
                wanted = 0;
            } else if buy && wanted > 0 {
                return Some((row, wanted));
            } else {
                wanted = (wanted + change).clamp(0, stock);
            }
        }
    }

    async fn side(&mut self, game: &Game, question: &str, suits: [bool; 4]) -> Option<usize> {
        self.interrupted = true;
        let beside = SIDES.map(|(dx, dy)| (game.hero.0 + dx, game.hero.1 + dy));
        loop {
            self.draw_map(game, &[], None);
            let places = beside.map(|p| self.view.on_screen(p));
            hud::sides(question, places, suits);
            self.next_frame().await;
            if self.input.right_click {
                return None;
            }
            if self.input.click {
                let at = self.view.tile_at(self.input.mouse);
                if let Some(n) = beside.iter().position(|&p| p == at) {
                    return Some(n);
                }
            }
            match self.input.key {
                Some(KeyCode::Escape) => return None,
                Some(key) => {
                    if let Some(n) = SIDES.iter().position(|&side| side == direction(key)) {
                        return Some(n);
                    }
                }
                None => {}
            }
        }
    }

    fn cue(&mut self, cue: Cue) {
        self.sounds.play(cue);
    }

    async fn effect(&mut self, game: &Game, effect: Effect) {
        let mut time = 0.0;
        while time < effects::length(effect) {
            self.draw_scene(game);
            let (at, tile) = self.view.on_screen(game.hero);
            effects::draw(effect, at, tile, time / effects::length(effect));
            self.next_frame().await;
            time += get_frame_time().clamp(0.001, 0.05) * self.prefs.pace.factor();
        }
    }

    async fn island_map(&mut self, game: &Game) {
        self.interrupted = true;
        let mut everything = self.view.fog_off;
        loop {
            self.draw_scene(game);
            let art = Pictures { sprites: &self.view.sprites, creatures: &self.battle_view };
            hud::big_map(game, everything, &mut self.big_chart, art);
            self.next_frame().await;
            match self.input.key {
                Some(KeyCode::Space) if game.map().local_map => everything = !everything,
                Some(_) => return,
                None if self.input.click => return,
                None => {}
            }
        }
    }

    async fn hero_status(&mut self, game: &Game) {
        let wages: i32 = game.army.iter().flatten().map(|&s| game.wage(s)).sum();
        let mut window = rules::Window::new(t!("hero.title"))
            .scene(Scene::Tile(HERO))
            .fact(t!("hero.leadership"), game.total_leadership())
            .heading("")
            .fact(t!("hero.gold"), format!("${}", game.gold))
            .fact(t!("hero.income"), format!("${}", game.income))
            .fact(t!("hero.wages"), format!("${wages}"))
            .heading("")
            .fact(t!("hero.magic"), game.magic)
            .fact(t!("hero.scrolls"), game.scroll_capacity)
            .heading("")
            .fact(t!("hero.tornadoes"), game.tornadoes)
            .fact(t!("hero.map_parts"), game.map_parts);
        // Never shown in 1993.
        if hints() && game.damage_bonus > 0 {
            window = window.fact(t!("hero.skill"), format!("+{}", game.damage_bonus));
        }
        let found = (0..ISLANDS).filter(|&n| game.relics[n]);
        window.icons = found.map(|n| Scene::Tile(RELIC_TILES[n])).collect();
        self.tell(game, window).await;
    }

    async fn order(&mut self, game: &Game, battle: &Battle) -> Order {
        self.battle = Some(battle.clone());
        // After a window the cursor stays where the player has left it.
        let cursor = match self.left_at.take() {
            Some((before, cursor)) if before == battle.cursor => cursor,
            _ => battle.cursor,
        };
        self.scene = BattleScene { cursor, ..Default::default() };
        self.steps.clear();
        self.shot_at = None;
        self.fly_to = None;
        if let Some((slot, enemy)) = self.then_strike.take()
            && let Some(from) = field_cells().find(|&p| battle.cell(p) == Cell::Player(slot))
            && far(from, enemy) == 1
        {
            self.steps = way_on_field(battle, from, enemy).into();
            return Order::Move(slot);
        }
        loop {
            self.scene.hover = self.pointed_cell();
            self.draw_scene(game);
            self.next_frame().await;
            self.scene.mark_own = is_key_down(KeyCode::B);
            self.move_cursor();
            // The troop under the cursor, if it can be ordered.
            let ready = |at: Pos| match battle.cell(at) {
                Cell::Player(slot) if battle.can_move[slot] => Some(slot),
                _ => None,
            };
            let slot = ready(self.scene.cursor);
            let unit = slot.and_then(|slot| battle.player[slot]);
            if let (true, Some(at)) = (self.input.click, self.pointed_cell()) {
                if let (Cell::Player(_), false) = (battle.cell(at), at == self.scene.cursor) {
                    self.scene.cursor = at;
                } else if let Some(slot) = slot {
                    let from = self.scene.cursor;
                    let steps = unit.map_or(0, |u| game.creature(u.species).movement);
                    let flies = unit.is_some_and(|u| u.can_fly);
                    match plan(battle, from, steps, flies, at) {
                        Some(Act::Shoot) => {
                            self.shot_at = Some(at);
                            return Order::Shoot(slot);
                        }
                        Some(Act::Fly(to)) => {
                            self.fly_to = Some(to);
                            return Order::Fly(slot);
                        }
                        Some(Act::Swoop(to)) => {
                            self.fly_to = Some(to);
                            self.then_strike = Some((slot, at));
                            return Order::Fly(slot);
                        }
                        Some(_) => {
                            self.steps = way_on_field(battle, from, at).into();
                            return Order::Move(slot);
                        }
                        None => {}
                    }
                }
            }
            let Some(key) = self.input.key else { continue };
            if key == KeyCode::F10 {
                let window = rules::Window::new(t!("battle.flee"))
                    .line(t!("battle.flee_loss"));
                if self.confirm(game, window).await {
                    return Order::Flee;
                }
                continue;
            }
            match (letter(key), slot) {
                (Some('m'), Some(slot)) => return Order::Move(slot),
                (Some('f'), Some(slot)) if unit.is_some_and(|u| u.can_fly) => {
                    return Order::Fly(slot);
                }
                (Some('s'), Some(slot)) if unit.is_some_and(|u| u.shots > 0) => {
                    return Order::Shoot(slot);
                }
                (Some(order @ ('u' | 'a')), _) => {
                    self.left_at = Some((battle.cursor, self.scene.cursor));
                    return if order == 'u' { Order::Cast } else { Order::Reserve };
                }
                (Some('n'), _) => return Order::Next,
                (Some('e'), _) => return Order::EndTurn,
                (Some('p'), _) => self.settings(game).await,
                (Some('o'), _) => self.tell(game, battle_help(self.prefs.mouse)).await,
                _ => {}
            }
        }
    }

    async fn step(&mut self, game: &Game, battle: &Battle) -> StepOrder {
        self.battle = Some(battle.clone());
        self.scene.mode = Mode::Step;
        self.scene.cursor = battle.cursor;
        if let Some(step) = self.steps.pop_front() {
            return StepOrder::Go(step);
        }
        loop {
            self.scene.hover = self.pointed_cell();
            self.draw_scene(game);
            self.next_frame().await;
            if let (true, Some(at)) = (self.input.click, self.pointed_cell()) {
                // A click on another own troop only asks for it: never bump into it.
                let own = matches!(battle.cell(at), Cell::Player(slot) if !battle.uncontrolled[slot]);
                if own && at != battle.cursor {
                    continue;
                }
                let act = plan(battle, battle.cursor, battle.steps_left, false, at);
                if act == Some(Act::Shoot) {
                    self.shot_at = Some(at);
                    return StepOrder::Shoot;
                }
                self.steps = way_on_field(battle, battle.cursor, at).into();
                if let Some(step) = self.steps.pop_front() {
                    return StepOrder::Go(step);
                }
                if at == battle.cursor {
                    return StepOrder::Stop;
                }
            }
            if self.input.right_click {
                return StepOrder::Stop;
            }
            let Some(key) = self.input.key else { continue };
            let step = direction(key);
            if step != (0, 0) {
                return StepOrder::Go(step);
            }
            match key {
                KeyCode::Escape | KeyCode::Space | KeyCode::Kp5 => return StepOrder::Stop,
                KeyCode::S => return StepOrder::Shoot,
                _ => {}
            }
        }
    }

    async fn target(&mut self, game: &Game, battle: &Battle, what: Targeting) -> Option<Pos> {
        self.battle = Some(battle.clone());
        if what == Targeting::Shot && self.shot_at.is_some() {
            return self.shot_at.take();
        }
        if what == Targeting::Place && self.fly_to.is_some() {
            return self.fly_to.take();
        }
        // Another try goes on from the same cell.
        let again = matches!(self.scene.mode, Mode::Target(_));
        if !again && matches!(what, Targeting::Shot | Targeting::EnemyTroop) {
            let from = battle.cursor;
            self.scene.cursor = nearest_enemy(battle, from).unwrap_or(from);
        }
        self.scene.mode = Mode::Target(what);
        loop {
            self.draw_scene(game);
            self.next_frame().await;
            self.move_cursor();
            if let (true, Some(at)) = (self.input.click, self.pointed_cell()) {
                return Some(at);
            }
            let leave = self.input.right_click || self.input.key == Some(KeyCode::Escape);
            if leave && what != Targeting::Shot {
                return None;
            }
            if let Some(KeyCode::Enter | KeyCode::KpEnter) = self.input.key {
                return Some(self.scene.cursor);
            }
        }
    }

    async fn watch(&mut self, game: &Game, battle: &Battle, event: Event) {
        self.interrupted = true;
        if event == Event::End {
            self.battle = None;
            return;
        }
        self.battle = Some(battle.clone());
        if !(self.scene.mode == Mode::Step && matches!(event, Event::Moved { .. })) {
            self.scene.mode = Mode::Command;
        }
        self.scene.cursor = battle.cursor;
        let length = battle_view::duration(&event);
        let mut fall = match event {
            Event::Hit { at, fallen: Some(_), .. } => Some(at.0),
            _ => None,
        };
        let pace = self.prefs.pace;
        let mut time = if pace == Pace::Instant { length } else { 0.0 };
        while time < length {
            self.scene.animation = Some(Animation { event, progress: time / length });
            self.draw_scene(game);
            self.next_frame().await;
            time += get_frame_time().clamp(0.001, 0.05) * pace.factor();
            if time >= battle_view::FLASH_TIME
                && let Some(column) = fall.take()
            {
                self.sounds.play_fall(column);
            }
        }
        self.scene.animation = None;
    }
}

impl Player {
    fn pointed_cell(&self) -> Option<Pos> {
        if !self.prefs.mouse {
            return None;
        }
        let screen = vec2(screen_width(), screen_height());
        battle_view::cell_at(self.input.mouse.x, self.input.mouse.y, screen)
    }

    /// Moves the cursor of the battlefield with the arrows.
    fn move_cursor(&mut self) {
        let Some(key) = self.input.key else { return };
        let (dx, dy) = direction(key);
        let (x, y) = (self.scene.cursor.0 + dx, self.scene.cursor.1 + dy);
        if (0..COLUMNS as i32).contains(&x) && (0..ROWS as i32).contains(&y) {
            self.scene.cursor = (x, y);
        }
    }
}

fn nearest_enemy(battle: &Battle, at: Pos) -> Option<Pos> {
    field_cells()
        .filter(|&p| matches!(battle.cell(p), Cell::Enemy(_)))
        .min_by_key(|&p| far(p, at))
}

fn battle_help(mouse: bool) -> rules::Window {
    let mut window = rules::Window::new(t!("battle_keys.title")).line(t!("battle_keys.keys"));
    if mouse {
        window = window.line(t!("battle_keys.mouse"));
    }
    if hints() {
        window = window
            .line(t!("battle_keys.dots"))
            .line(t!("battle_keys.glow"))
            .line(t!("battle_keys.shield"));
    }
    window
}

/// What the typed number will cost: a line under a purchase.
pub(super) fn total_price(game: &Game, price: i32, typed: &str) -> String {
    let full = price.saturating_mul(typed.parse().unwrap_or(0));
    if game.haggles() {
        t!("hiring.total_up_to", price = full)
    } else if full > game.gold {
        t!("hiring.total_missing", price = full, gold = full - game.gold)
    } else {
        t!("hiring.total", price = full)
    }
}
