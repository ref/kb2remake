//! The own rules of the player: one list describes every rule, one window ticks
//! them for a new game, and a saved game is asked about those that have changed.

use crate::hud::{self, GOLD, TEXT, WARM, fitted, text, width};
use crate::input::{direction, letter};
use crate::player::Player;
use crate::prefs::Prefs;
use crate::rules::setup::{Art, LEAST_SIGHT, MOST_SIGHT, RuleSet};
use crate::rules::*;
use macroquad::prelude::*;

/// One difference from 1993. All but the sight are on (1) or off (0).
struct Rule {
    /// The key of a text with three lines: the name of the repaired rule, how it was
    /// in 1993 and how it is with a tick.
    text: &'static str,
    values: (u8, u8),
    get: fn(&RuleSet) -> u8,
    set: fn(&mut RuleSet, u8),
}

macro_rules! rule {
    ($text:literal, $field:ident) => {
        Rule { text: $text, values: (0, 1), get: |r| r.$field as u8, set: |r, n| r.$field = n == 1 }
    };
}

type Group = (&'static str, &'static [Rule]);

/// The two columns of the window.
const COLUMNS: [&[Group]; 2] = [
    &[
        (
            "own_rules.map",
            &[
                Rule {
                    text: "rules.sight",
                    values: (LEAST_SIGHT, MOST_SIGHT),
                    get: |r| r.sight,
                    set: |r, n| r.sight = n,
                },
                rule!("rules.free_bumps", free_bumps),
                rule!("rules.free_looks", free_looks),
                rule!("rules.free_stray_keys", free_stray_keys),
                rule!("rules.safe_landing", safe_landing),
                rule!("rules.kept_treasures", kept_treasures),
            ],
        ),
        (
            "own_rules.towns",
            &[
                rule!("rules.honest_prices", honest_prices),
                rule!("rules.hire_all", hire_all),
                rule!("rules.safe_exchange", safe_exchange),
                rule!("rules.full_leadership", full_leadership),
                rule!("rules.sixth_taunt", sixth_taunt),
            ],
        ),
    ],
    &[
        (
            "own_rules.world",
            &[
                rule!("rules.town_in_reach", town_in_reach),
                rule!("rules.clear_places", clear_places),
                rule!("rules.no_weaker_dwellings", no_weaker_dwellings),
            ],
        ),
        (
            "own_rules.battle",
            &[
                rule!("rules.one_act_a_round", one_act_a_round),
                rule!("rules.own_weapons", own_weapons),
                rule!("rules.own_shields", own_shields),
                rule!("rules.full_strength", full_strength),
                rule!("rules.plain_flight", plain_flight),
                rule!("rules.any_troops_fight", any_troops_fight),
                rule!("rules.careful_magic", careful_magic),
                rule!("rules.true_growth", true_growth),
            ],
        ),
    ],
];

fn column(n: usize) -> impl Iterator<Item = &'static Rule> {
    COLUMNS[n].iter().flat_map(|group| group.1)
}
/// All of them, column by column.
fn every() -> impl Iterator<Item = &'static Rule> {
    column(0).chain(column(1))
}

impl Rule {
    /// The name, the way of 1993 and the repaired one.
    fn texts(&self) -> [&'static str; 3] {
        let mut lines = t!(self.text).split('\n');
        [(); 3].map(|()| lines.next().unwrap_or_default())
    }
    fn is_tick(&self) -> bool {
        self.values == (0, 1)
    }
    /// The next value or, with -1, the one before; the last one leads to the first.
    fn turn(&self, rules: &mut RuleSet, by: i32) {
        let (least, most) = (self.values.0 as i32, self.values.1 as i32);
        let n = ((self.get)(rules) as i32 - least + by).rem_euclid(most - least + 1);
        (self.set)(rules, (least + n) as u8);
    }
    /// How a saved game is told that the rule has another value now.
    fn news(&self, now: &RuleSet, then: &RuleSet) -> String {
        let name = self.texts()[0];
        let value = |rules| match (self.get)(rules) {
            0 => t!("common.no").to_string(),
            1 if self.is_tick() => t!("common.yes").to_string(),
            n => n.to_string(),
        };
        if self.is_tick() && (self.get)(then) == 1 {
            // The name says it already.
            return format!("- {name}");
        }
        format!("- {}", t!("changed_rules.rule", name = name, old = value(now), new = value(then)))
    }
}

/// The changed rules this game does not have and was not asked about. A game by
/// the rules of 1993 stays as it is.
fn changed_rules(game: &Game, newest: RuleSet) -> Vec<&'static Rule> {
    let rules = game.setup.rules;
    if rules == RuleSet::CLASSIC {
        return vec![];
    }
    let known = game.offered.unwrap_or(rules);
    let new = |rule: &&Rule| {
        let to = (rule.get)(&newest);
        (rule.get)(&known) != to && (rule.get)(&rules) != to
    };
    every().filter(new).collect()
}

/// Puts the answer into the game. Rules that have not changed stay as chosen.
fn settle_rules(game: &mut Game, newest: RuleSet, changed: &[&Rule], accepted: bool) {
    if accepted {
        changed.iter().for_each(|rule| (rule.set)(&mut game.setup.rules, (rule.get)(&newest)));
    }
    game.offered = Some(newest);
    game.clear_places();
    game.refresh_dwellings();
}

/// The switches above the rules: graphics, hints and mouse.
const LOOKS: usize = 3;

/// What a click on a place of the window does.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Press {
    /// A value of a switch above: the switch and the value.
    Look(usize, bool),
    Rule(usize),
    All,
    Nothing,
    Go,
}

/// Whether a switch above stands at its first value, the modern one.
fn look_is_new(prefs: &Prefs, n: usize) -> bool {
    let look = prefs.own_look;
    [look.art == Art::New, look.hints, look.mouse][n]
}
fn set_look_new(prefs: &mut Prefs, n: usize, on: bool) {
    let look = &mut prefs.own_look;
    match n {
        0 => look.art = if on { Art::New } else { Art::Original },
        1 => look.hints = on,
        _ => look.mouse = on,
    }
}

/// Where an arrow leads: first come the switches above, side by side, then the left
/// column and the right one.
fn moved(at: usize, (dx, dy): (i32, i32)) -> usize {
    let high = [0, 1].map(|n| column(n).count());
    let start = |side: usize| LOOKS + if side == 0 { 0 } else { high[0] };
    if at < LOOKS {
        let side = (at == LOOKS - 1) as usize;
        return match dy {
            0 => (at as i32 + dx).rem_euclid(LOOKS as i32) as usize,
            1 => start(side),
            _ => start(side) + high[side] - 1,
        };
    }
    let side = (at >= start(1)) as usize;
    let row = at - start(side);
    if dx != 0 {
        return start(1 - side) + row.min(high[1 - side] - 1);
    }
    match row as i32 + dy {
        row if (0..high[side] as i32).contains(&row) => start(side) + row as usize,
        _ => side * (LOOKS - 1),
    }
}

/// Draws the window and gives the places that take clicks.
fn draw(prefs: &Prefs, selected: usize) -> Vec<(Rect, Press)> {
    let s = hud::scale();
    let mut places = vec![];
    let high = 768.0 * s;
    // Above the line of keys, in the middle when there is room.
    let top = ((screen_height() - 34.0 * s - high) / 2.0).max(8.0 * s);
    let at = Rect::new((screen_width() / 2.0 - 590.0 * s).round(), top.round(), 1180.0 * s, high);
    hud::frame(at);
    let x = at.x + 30.0 * s;
    let inside = at.w - 60.0 * s;
    let title = t!("own_rules.title");
    text(title, x, at.y + 48.0 * s, 34.0 * s, GOLD);
    let after = width(title, 34.0 * s) + 28.0 * s;
    let note = t!("own_rules.note");
    let size = fitted(note, 22.0 * s, inside - after - 400.0 * s);
    text(note, x + after, at.y + 46.0 * s, size, hud::DIM);
    let mut button = |place: Rect, key: &str, label: &str, marked: bool, press: Press| {
        hud::button(place, key, label, marked);
        places.push((place, press));
    };
    let upper = |right: f32| Rect::new(at.right() - right * s, at.y + 20.0 * s, 186.0 * s, 40.0 * s);
    button(upper(412.0), "A", t!("own_rules.all"), false, Press::All);
    button(upper(216.0), "N", t!("own_rules.nothing"), false, Press::Nothing);

    let (yes, no) = (t!("common.answer_yes"), t!("common.answer_no"));
    let looks = [
        (0.0, 118.0, 118.0, t!("own_rules.art"), t!("own_rules.art_new"), t!("own_rules.art_original")),
        (420.0, 132.0, 84.0, t!("own_rules.hints"), yes, no),
        (800.0, 100.0, 84.0, t!("own_rules.mouse"), yes, no),
    ];
    for (n, (left, name_wide, wide, name, new, old)) in looks.into_iter().enumerate() {
        let left = x + left * s;
        let place = Rect::new(left - 6.0 * s, at.y + 71.0 * s, (name_wide + wide * 2.0 + 20.0) * s, 44.0 * s);
        if n == selected {
            draw_rectangle(place.x, place.y, place.w, place.h, hud::marked_line());
        }
        text(name, left, at.y + 100.0 * s, fitted(name, 25.0 * s, (name_wide - 8.0) * s), GOLD);
        for (i, value) in [new, old].into_iter().enumerate() {
            let left = left + (name_wide + (wide + 8.0) * i as f32) * s;
            let on = i == 0;
            let place = Rect::new(left, at.y + 74.0 * s, wide * s, 38.0 * s);
            button(place, "", value, look_is_new(prefs, n) == on, Press::Look(n, on));
        }
    }

    let wide = 540.0 * s;
    // One size for all, or the wide letters of 1993 would differ from row to row.
    let room = wide - 42.0 * s;
    let size = every().map(|r| fitted(r.texts()[0], 25.0 * s, room)).fold(25.0 * s, f32::min);
    let mut n = LOOKS;
    for (side, groups) in COLUMNS.iter().enumerate() {
        let x = x + side as f32 * 566.0 * s;
        let mut y = at.y + 122.0 * s;
        for (name, rules) in *groups {
            text(t!(*name), x, y + 24.0 * s, 24.0 * s, GOLD);
            draw_rectangle(x, (y + 32.0 * s).round(), wide, s.max(1.0), hud::dark_line());
            y += 38.0 * s;
            for rule in *rules {
                let row = Rect::new(x - 6.0 * s, y, wide + 12.0 * s, 36.0 * s);
                if n == selected {
                    draw_rectangle(row.x, row.y, row.w, row.h, hud::marked_line());
                }
                let color = if n == selected { WHITE } else { TEXT };
                let base = y + 25.0 * s;
                text(rule.texts()[0], x + 38.0 * s, base, size, color);
                let value = (rule.get)(&prefs.own_rules);
                if rule.is_tick() {
                    hud::tick(vec2(x, y + 6.0 * s), value == 1);
                } else {
                    let value = format!("< {value} >");
                    text(&value, x + wide - width(&value, size), base, size, WHITE);
                }
                places.push((row, Press::Rule(n - LOOKS)));
                n += 1;
                y += 36.0 * s;
            }
            y += 12.0 * s;
        }
    }

    let note = Rect::new(x - 6.0 * s, at.y + 616.0 * s, at.w - 48.0 * s, 78.0 * s);
    draw_rectangle(note.x, note.y, note.w, note.h, hud::hollow());
    let lines = match selected.checked_sub(LOOKS).and_then(|n| every().nth(n)) {
        Some(rule) => {
            let [_, was, is] = rule.texts();
            let ticked = if rule.is_tick() { t!("own_rules.ticked") } else { t!("own_rules.chosen") };
            [(t!("own_rules.in_1993"), was), (ticked, is)]
        }
        None => {
            let mut lines = t!([
                "own_rules.about_art",
                "own_rules.about_hints",
                "own_rules.about_mouse",
            ][selected]).split('\n');
            [(); 2].map(|()| ("", lines.next().unwrap_or_default()))
        }
    };
    for (n, (head, line)) in lines.into_iter().enumerate() {
        let y = note.y + (31.0 + 30.0 * n as f32) * s;
        let left = if head.is_empty() { 14.0 } else { 160.0 } * s;
        text(head, note.x + 14.0 * s, y, fitted(head, 24.0 * s, 142.0 * s), WARM);
        text(line, note.x + left, y, fitted(line, 24.0 * s, note.w - left - 10.0 * s), TEXT);
    }
    text(t!("own_rules.kept"), x, at.y + 732.0 * s, 22.0 * s, hud::DIM);
    let go = Rect::new(at.right() - 420.0 * s, at.y + 702.0 * s, 390.0 * s, 46.0 * s);
    hud::button(go, "Enter", t!("own_rules.go"), true);
    places.push((go, Press::Go));
    hud::help_bar(t!("own_rules.help"));
    places
}

impl Player {
    /// The window of the own rules for a new game. Every change is remembered.
    /// Gives `true` when the player goes on with them.
    pub async fn choose_own_rules(&mut self) -> bool {
        let mut selected = LOOKS;
        let gone_on = loop {
            // The graphics are seen at once.
            self.prefs.set_look(self.prefs.own_look);
            self.apply_prefs();
            self.draw_title();
            hud::shade();
            let places = draw(&self.prefs, selected);
            self.next_frame().await;
            let under = places.iter().find(|p| p.0.contains(self.input.mouse)).map(|p| p.1);
            if let (Some(press), true) = (under, self.input.mouse_moved || self.input.click) {
                selected = match press {
                    Press::Rule(n) => LOOKS + n,
                    Press::Look(n, _) => n,
                    _ => selected,
                };
            }
            let mut turn = 0;
            if self.input.click {
                match under {
                    Some(Press::Rule(_)) => turn = 1,
                    Some(Press::Look(n, on)) => set_look_new(&mut self.prefs, n, on),
                    Some(Press::All) => self.prefs.own_rules = RuleSet::MODERN,
                    Some(Press::Nothing) => self.prefs.own_rules = RuleSet::CLASSIC,
                    Some(Press::Go) => break true,
                    None => {}
                }
            } else if self.input.right_click && matches!(under, Some(Press::Rule(_))) {
                turn = -1;
            }
            let number = |n: usize| n >= LOOKS && every().nth(n - LOOKS).is_some_and(|r| !r.is_tick());
            match self.input.key {
                Some(KeyCode::Escape) => break false,
                Some(KeyCode::Enter | KeyCode::KpEnter) => break true,
                Some(KeyCode::Space) => turn = 1,
                Some(key @ (KeyCode::Left | KeyCode::Right)) if number(selected) => turn = direction(key).0,
                Some(key @ (KeyCode::Left | KeyCode::Right | KeyCode::Up | KeyCode::Down)) => {
                    selected = moved(selected, direction(key));
                }
                Some(key) => match letter(key) {
                    Some('a') => self.prefs.own_rules = RuleSet::MODERN,
                    Some('n') => self.prefs.own_rules = RuleSet::CLASSIC,
                    _ => {}
                },
                None => {}
            }
            if turn == 0 {
                continue;
            }
            match selected.checked_sub(LOOKS) {
                Some(n) => every().nth(n).expect("a rule is selected").turn(&mut self.prefs.own_rules, turn),
                None => {
                    let on = look_is_new(&self.prefs, selected);
                    set_look_new(&mut self.prefs, selected, !on);
                }
            }
        };
        self.write_prefs();
        gone_on
    }

    /// Asks about rules changed since the game was saved. Gives whether the game has
    /// to be written again, or `None` when the player goes back to the menu. The
    /// question stays after the release, see decision 48.
    pub async fn offer_rules(&mut self, backdrop: &Game, game: &mut Game) -> Option<bool> {
        let newest = RuleSet::MODERN;
        let changed = changed_rules(game, newest);
        if changed.is_empty() {
            return Some(false);
        }
        let mut window = Window::new(t!("changed_rules.title")).line(t!("changed_rules.text")).line("");
        for rule in &changed {
            window = window.line(rule.news(&game.setup.rules, &newest));
        }
        let window = window.choice(t!("changed_rules.take")).choice(t!("changed_rules.keep"));
        let answer = self.ask(backdrop, window).await?;
        settle_rules(game, newest, &changed, answer == 0);
        Some(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_rule_goes_around_and_changes_only_itself() {
        for rule in every() {
            let start = RuleSet::MODERN;
            let mut rules = start;
            let others = |r: &RuleSet| {
                every().filter(|o| o.text != rule.text).map(|o| (o.get)(r)).collect::<Vec<_>>()
            };
            let mut seen = vec![];
            for _ in rule.values.0..=rule.values.1 {
                seen.push((rule.get)(&rules));
                rule.turn(&mut rules, 1);
                assert_eq!(others(&rules), others(&start), "{}", rule.text);
            }
            assert_eq!(rules, start, "{}", rule.text);
            seen.sort();
            assert_eq!(seen, (rule.values.0..=rule.values.1).collect::<Vec<_>>());
            rule.turn(&mut rules, -1);
            rule.turn(&mut rules, 1);
            assert_eq!(rules, start);
        }
    }

    #[test]
    fn the_window_reaches_every_rule() {
        let mut rules = RuleSet::CLASSIC;
        every().for_each(|rule| (rule.set)(&mut rules, (rule.get)(&RuleSet::MODERN)));
        assert_eq!(rules, RuleSet::MODERN);
        // One line for each field, so a new rule cannot be forgotten here.
        let fields = serde_json::to_value(rules).unwrap().as_object().unwrap().len();
        assert_eq!(every().count(), fields);
    }

    #[test]
    fn the_arrows_reach_every_place() {
        let all = LOOKS + every().count();
        let mut seen = vec![0];
        let mut next = 0;
        while next < seen.len() {
            for step in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let to = moved(seen[next], step);
                assert!(to < all);
                if !seen.contains(&to) {
                    seen.push(to);
                }
            }
            next += 1;
        }
        assert_eq!(seen.len(), all);
        assert_eq!(moved(LOOKS, (1, 0)), LOOKS + column(0).count());
        assert_eq!(moved(LOOKS, (0, -1)), 0);
    }

    /// The window has no room for more: 45 letters for a name, 90 for a line below.
    #[test]
    fn the_texts_of_the_rules_fit() {
        let books = [include_str!("../assets/lang/en.txt"), include_str!("../assets/lang/ru.txt")];
        for book in books {
            for rule in every() {
                let name = rule.text.split_once('.').unwrap().1;
                let section = book.split_once("\n[rules]\n").unwrap().1.split("\n[").next().unwrap();
                let text = section.split_once(&format!("{name} = ")).unwrap().1;
                let mut lines = text.lines();
                assert!(lines.next().unwrap().chars().count() <= 45, "{name}");
                for _ in 0..2 {
                    let line = lines.next().unwrap().strip_prefix("| ").expect("three lines");
                    assert!(line.chars().count() <= 90, "{name}: {line}");
                }
                assert!(!lines.next().unwrap_or("").starts_with(['|', '+']), "{name}");
            }
        }
    }

    #[test]
    fn a_saved_game_is_asked_once_about_changed_rules() {
        let names = |game: &Game, newest| changed_rules(game, newest).iter().map(|r| r.text).collect::<Vec<_>>();
        let newest = RuleSet { sight: 5, ..RuleSet::MODERN };
        let mut game = Game::new(0, 4);
        assert!(names(&game, RuleSet::MODERN).is_empty());
        assert_eq!(names(&game, newest), ["rules.sight"]);
        // What the player has chosen differently is no news.
        game.setup.rules.free_looks = false;
        assert_eq!(names(&game, newest), ["rules.sight"]);
        for accepted in [true, false] {
            let mut game = game.clone();
            let changed = changed_rules(&game, newest);
            settle_rules(&mut game, newest, &changed, accepted);
            let sight = if accepted { 5 } else { 4 };
            assert_eq!(game.setup.rules, RuleSet { sight, free_looks: false, ..RuleSet::MODERN });
            // The answer is saved with the game.
            let game = Game::load(&game.save(), 1).expect("a sound game");
            assert!(names(&game, newest).is_empty());
        }
        // A game from before a rule and from before these questions.
        let mut old: serde_json::Value = serde_json::from_str(&Game::new(0, 4).save()).unwrap();
        old.as_object_mut().unwrap().remove("offered").expect("it is saved");
        old["setup"]["rules"].as_object_mut().unwrap().remove("safe_landing").unwrap();
        let old = Game::load(&old.to_string(), 1).unwrap();
        assert_eq!(names(&old, RuleSet::MODERN), ["rules.safe_landing"]);
        // 1993 stays 1993.
        assert!(names(&Game::with_setup(0, 4, Setup::CLASSIC), newest).is_empty());
    }

    /// Own rules with some repairs off must not get them with an unrelated new rule.
    #[test]
    fn a_new_rule_brings_no_others_with_it() {
        let own = RuleSet { hire_all: false, own_shields: false, ..RuleSet::MODERN };
        let mut game = Game::with_setup(0, 4, Setup { rules: own });
        game.offered = Some(RuleSet { own_shields: false, ..RuleSet::MODERN });
        let changed = changed_rules(&game, RuleSet::MODERN);
        settle_rules(&mut game, RuleSet::MODERN, &changed, true);
        assert_eq!(game.setup.rules, RuleSet { hire_all: false, ..RuleSet::MODERN });
    }
}
