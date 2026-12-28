use super::damage::{Side, apply_damage, strike};
use super::*;
use crate::rules::setup::RuleSet;
use crate::rules::testing::{Monkey, Script, run, stack};

fn game(army: &[(u8, u16)]) -> Game {
    let mut game = Game::new(0, 1);
    game.army = [None; ARMY_SLOTS];
    for (slot, &(species, count)) in army.iter().enumerate() {
        game.army[slot] = stack(species, count);
    }
    game.leadership = 100_000;
    game.weekly_species = 99;
    game.damage_bonus = 0;
    game
}

fn enemies(list: &[(u8, u16)]) -> Stacks {
    let mut stacks = [None; 5];
    for (slot, &(species, count)) in list.iter().enumerate() {
        stacks[slot] = stack(species, count);
    }
    stacks
}

/// Puts a troop on another cell.
fn place<U: Ui>(fight: &mut Fight<U>, cell: Cell, at: Pos) {
    let from = fight.battle.find(cell).unwrap();
    let count = fight.battle.count_at(from);
    fight.battle.put(from, Cell::Empty, 0);
    fight.battle.put(at, cell, count);
}

fn chebyshev(a: Pos, b: Pos) -> i32 {
    (a.0 - b.0).abs().max((a.1 - b.1).abs())
}

/// One blow of `count` creatures, gives the damage taken and the new hit points
/// of the attacker.
fn blow(
    shrugged: &mut u8,
    weapons: (u16, u8),
    (a, count): (u8, i32),
    (d, hit_points): (u8, i32),
) -> (i32, i32) {
    let mut rng = Rng::new(7);
    let (ac, dc) = (CREATURES[a as usize], CREATURES[d as usize]);
    let mut attacker = Side { species: a, creature: &ac, hit_points: count * ac.defense as i32 };
    let mut defender = Side { species: d, creature: &dc, hit_points };
    strike(&mut rng, shrugged, (weapons.0, weapons.1, false), &mut attacker, &mut defender, count as u16);
    (hit_points - defender.hit_points, attacker.hit_points)
}

#[test]
fn damage_kills_whole_creatures_only() {
    let kill = |hit_points: i32, damage| {
        let mut left = hit_points;
        (apply_damage(10, damage, &mut left), left)
    };
    assert_eq!(kill(50, 5), (0, 45));
    assert_eq!(kill(50, 10), (1, 40));
    assert_eq!(kill(45, 5), (0, 40));
    assert_eq!(kill(45, 6), (1, 39));
    assert_eq!(kill(45, 45), (u16::MAX, 0));
}

#[test]
fn special_creatures() {
    let none = &mut 0;
    let plain = (0, 99);
    // Dinosaurs deal their attack in full and get no bonus.
    assert_eq!(blow(none, (500, 99), (21, 2), (20, 4000)).0, 400);
    // The species of the week deals its full attack.
    assert_eq!(blow(none, (500, 4), (4, 10), (20, 4000)).0, 520);
    // Serpents and knights take at least one creature per attacker or blow.
    assert!(blow(none, plain, (15, 10), (18, 5000)).0 >= 1200);
    assert_eq!(blow(none, plain, (19, 1), (20, 4000)).0, 400);
    // Ghosts grow by the damage, vampires only up to their first number.
    let (dealt, ghosts) = blow(none, plain, (12, 10), (20, 4000));
    assert_eq!(ghosts, 700 + dealt);
    assert_eq!(blow(none, plain, (17, 10), (20, 4000)).1, 1100);
    // Dragons shrug off the first six blows.
    let shrugged = &mut 0;
    for _ in 0..6 {
        assert_eq!(blow(shrugged, plain, (21, 1), (23, 9000)).0, 0);
    }
    assert_eq!(blow(shrugged, plain, (21, 1), (23, 9000)).0, 200);
}

#[test]
fn every_troop_has_its_own_shields_but_not_in_1993() {
    for (setup, left) in [(Setup::MODERN, [5, 6, 6]), (Setup::CLASSIC, [5, 5, 5])] {
        let mut game = game(&[(23, 50), (23, 50)]);
        game.setup = setup;
        let mut script = Script::default();
        let mut fight = Fight::new(&mut game, &mut script, &enemies(&[(23, 50)]), 0);
        let troops = [Cell::Enemy(0), Cell::Player(0), Cell::Player(1)];
        let shields = |battle: &Battle| troops.map(|t| battle.shields(&battle.unit(t).unwrap()));
        assert_eq!(shields(&fight.battle), [6, 6, 6]);
        let [foe, own, _] = troops.map(|t| fight.battle.find(t).unwrap());
        run(fight.attack(own, foe));
        assert_eq!(shields(&fight.battle), left);
        for _ in 1..left[0] + 1 {
            run(fight.attack(own, foe));
        }
        let before = fight.battle.unit(troops[0]).unwrap().hit_points;
        run(fight.attack(own, foe));
        assert!(fight.battle.unit(troops[0]).unwrap().hit_points < before);
        // The shields that are left still hold.
        run(fight.attack(foe, own));
        let untouched = fight.battle.unit(troops[1]).unwrap().hit_points == 50 * 1000;
        assert_eq!(untouched, setup == Setup::MODERN);
    }
}

#[test]
fn used_shields_do_not_come_back_from_the_reserve() {
    let mut game = game(&[(23, 5), (20, 5)]);
    let mut script = Script::default();
    let mut fight = Fight::new(&mut game, &mut script, &enemies(&[(0, 9)]), 0);
    fight.battle.player[0].as_mut().unwrap().shrugged = 4;
    fight.send_back(0);
    let unit = fight.battle.player[FIGHTING_SLOTS].unwrap();
    assert_eq!((unit.species, fight.battle.shields(&unit)), (23, 2));
}

#[test]
fn an_attack_is_answered_while_retaliations_last() {
    let mut game = game(&[(20, 1), (20, 1)]);
    let mut script = Script::default();
    let mut fight = Fight::new(&mut game, &mut script, &enemies(&[(24, 100)]), 0);
    place(&mut fight, Cell::Enemy(0), (1, 0));
    fight.ui.steps = [StepOrder::Go((1, 0)), StepOrder::Go((1, -1))].into();
    assert_eq!(fight.battle.retaliations[0], 2);
    run(fight.command(Order::Move(0)));
    assert_eq!(fight.battle.retaliations[0], 1);
    assert!(!fight.battle.can_move[0]);
    run(fight.command(Order::Move(1)));
    assert_eq!(fight.battle.retaliations[0], 0);
    let hits = fight.ui.events.iter().filter(|e| matches!(e, Event::Hit { .. })).count();
    assert_eq!(hits, 4);
}

#[test]
fn bumping_into_the_edge_ends_the_move() {
    let mut game = game(&[(20, 1)]);
    let mut script = Script::default();
    let mut fight = Fight::new(&mut game, &mut script, &enemies(&[(0, 1)]), 0);
    fight.ui.steps = [StepOrder::Go((0, -1)), StepOrder::Go((1, 0))].into();
    run(fight.command(Order::Move(0)));
    assert!(!fight.battle.can_move[0]);
    assert_eq!(fight.battle.find(Cell::Player(0)), Some((0, 0)));
}

#[test]
fn high_leadership_gives_a_low_limit_only_in_1993() {
    let mut game = game(&[(0, 100)]);
    let defense = game.creature(0).defense as i32;
    game.leadership_bonus = 0;
    game.leadership = 65_541 * defense;
    game.setup = Setup::CLASSIC;
    assert_eq!(game.leadership_limit(0), 5);
    game.setup = Setup::MODERN;
    assert_eq!(game.leadership_limit(0), u16::MAX);
    game.leadership = 700 * defense;
    assert_eq!(game.leadership_limit(0), 700);
}

#[test]
fn troops_above_the_leadership_rebel_and_desert() {
    let mut game = game(&[(0, 100), (0, 4)]);
    game.leadership = 10;
    let mut script = Script::default();
    let mut enemy = enemies(&[(0, 1)]);
    let mut fight = Fight::new(&mut game, &mut script, &enemy, 0);
    fight.check_leadership();
    assert_eq!(fight.battle.uncontrolled, [true, false, false, false, false]);
    assert_eq!(fight.battle.player_count, 1);
    fight.result = Some(true);
    fight.finish(&mut enemy);
    assert_eq!(enemy[1], stack(0, 100));
    assert_eq!(game.army[0], None);
    assert_eq!(game.army[1], stack(0, 4));
}

#[test]
fn walkers_go_as_far_as_their_speed() {
    let mut game = game(&[(20, 100)]);
    let mut script = Script::default();
    let mut fight = Fight::new(&mut game, &mut script, &enemies(&[(0, 1), (4, 1)]), 0);
    run(fight.enemy_phase());
    let slow = fight.battle.find(Cell::Enemy(0)).unwrap();
    let fast = fight.battle.find(Cell::Enemy(1)).unwrap();
    assert_eq!(slow, (4, 3));
    assert_eq!(chebyshev(fast, (0, 0)), 2);
}

#[test]
fn flyers_land_next_to_the_target_and_strike() {
    let mut game = game(&[(20, 100)]);
    let mut script = Script::default();
    let mut fight = Fight::new(&mut game, &mut script, &enemies(&[(1, 2000)]), 0);
    run(fight.enemy_phase());
    let at = fight.battle.find(Cell::Enemy(0)).unwrap();
    assert_eq!(chebyshev(at, (0, 0)), 1);
    assert!(fight.ui.cues.contains(&Cue::Hit));
}

#[test]
fn shooters_shoot_from_afar_and_step_away_first() {
    let mut game = game(&[(20, 100)]);
    let mut script = Script::default();
    let mut fight = Fight::new(&mut game, &mut script, &enemies(&[(10, 5)]), 0);
    run(fight.enemy_phase());
    assert_eq!(fight.battle.find(Cell::Enemy(0)), Some((5, 4)));
    assert_eq!(fight.battle.enemy[0].unwrap().shots, 4);
    place(&mut fight, Cell::Enemy(0), (1, 1));
    run(fight.enemy_phase());
    let at = fight.battle.find(Cell::Enemy(0)).unwrap();
    assert!(chebyshev(at, (0, 0)) > 1);
    assert_eq!(fight.battle.enemy[0].unwrap().shots, 3);
}

#[test]
fn a_shot_cannot_be_taken_back() {
    let mut game = game(&[(5, 10)]);
    let mut script = Script::default();
    let mut fight = Fight::new(&mut game, &mut script, &enemies(&[(0, 50)]), 0);
    fight.ui.targets = [None, Some((2, 2)), Some((0, 0))].into();
    run(fight.command(Order::Shoot(0)));
    assert_eq!(fight.battle.player[0].unwrap().shots, 19);
    assert!(!fight.battle.can_move[0]);
}

#[test]
fn random_battles_always_end() {
    let base = Game::new(3, 5);
    let mut monkey = Monkey::new(11);
    let mut wins = 0;
    for seed in 0..5000 {
        let mut game = base.clone();
        game.rng = Rng::new(seed);
        let mut dice = Rng::new(seed ^ 0x1234_5678);
        game.island = dice.next(ISLANDS as i32) as usize;
        game.magic = dice.next(50) as u8;
        game.scrolls = [dice.next(5) as u8; SCROLLS];
        game.leadership = [10, 300, 5_000, 1_000_000][dice.next(4) as usize];
        game.damage_bonus = dice.next(2) as u16 * 500;
        game.setup.rules.own_weapons = seed % 2 == 0;
        game.weekly_species = dice.next(25) as u8;
        let mut troop = |chance: i32| {
            let limit = [2, 20, 500, 65535][dice.next(4) as usize];
            (dice.next(chance) == 0).then(|| Stack {
                species: dice.next(30) as u8,
                count: 1 + dice.next(limit) as u16,
            })
        };
        game.army = std::array::from_fn(|_| troop(2));
        let mut enemy: Stacks = std::array::from_fn(|_| troop(2));
        monkey.questions = 0;
        let outcome = run(fight(&mut game, &mut monkey, &mut enemy, seed as i32 % 11));
        wins += outcome.won as u32;
        if !outcome.won {
            assert!(!game.has_troops());
        }
    }
    assert!(wins > 100, "{wins}");
}

#[test]
fn a_flyer_turns_to_a_neighbour_when_it_cannot_get_closer() {
    let mut game = game(&[(0, 1000), (5, 1000)]);
    game.mutants[0].movement = 3;
    game.mutants[0].flags = 128;
    let mut script = Script::default();
    let mut fight = Fight::new(&mut game, &mut script, &enemies(&[(25, 10)]), 0);
    place(&mut fight, Cell::Player(1), (0, 4));
    place(&mut fight, Cell::Player(0), (0, 1));
    place(&mut fight, Cell::Enemy(0), (0, 0));
    fight.battle.put((1, 1), Cell::Obstacle(FOREST), 0);
    run(fight.enemy_phase());
    assert_eq!(fight.battle.find(Cell::Enemy(0)), Some((0, 0)));
    let attacked = fight
        .ui
        .events
        .iter()
        .any(|e| matches!(e, Event::Hit { from: Some((0, 0)), at: (0, 1), .. }));
    assert!(attacked);
}

#[test]
fn a_wrong_cell_wastes_no_scroll() {
    let mut game = game(&[(1, 10), (0, 10)]);
    game.magic = 5;
    game.scrolls = [1; SCROLLS];
    let mut script = Script::default();
    let mut fight = Fight::new(&mut game, &mut script, &enemies(&[(0, 100)]), 0);
    let foe = fight.battle.find(Cell::Enemy(0)).unwrap();
    // Every scroll can be given up, at any choice, and another one cast instead.
    for key in ['1', '2', '3', '4', '5', '6', '7'] {
        fight.ui.keys = [key].into();
        fight.ui.targets = [Some((3, 3)), None].into();
        run(fight.command(Order::Cast));
        assert!(fight.battle.may_cast);
    }
    fight.ui.keys = ['1'].into();
    fight.ui.targets = [Some((0, 1)), Some(foe), None].into();
    run(fight.command(Order::Cast));
    assert_eq!((fight.game.scrolls, fight.battle.may_cast), ([1; SCROLLS], true));
    // A wrong cell is asked for again.
    fight.ui.keys = ['1'].into();
    fight.ui.targets = [Some((3, 3)), Some((0, 1)), Some(foe), Some((2, 2))].into();
    run(fight.command(Order::Cast));
    assert_eq!(fight.battle.find(Cell::Player(1)), Some((2, 2)));
    assert!(fight.game.scrolls[7] == 0 && !fight.battle.may_cast);
    fight.battle.may_cast = true;
    fight.ui.keys = ['4'].into();
    fight.ui.targets = [Some((3, 3)), Some(foe)].into();
    run(fight.command(Order::Cast));
    assert!(fight.game.scrolls[10] == 0 && fight.battle.frozen == Some(0));
}

#[test]
fn in_1993_a_wrong_cell_wastes_the_scroll() {
    let mut game = game(&[(1, 10)]);
    game.setup = Setup::CLASSIC;
    game.magic = 5;
    game.scrolls = [1; SCROLLS];
    let mut script = Script { targets: [Some((3, 3))].into(), ..Script::keys("4") };
    let mut fight = Fight::new(&mut game, &mut script, &enemies(&[(0, 100)]), 0);
    run(fight.command(Order::Cast));
    assert!(fight.game.scrolls[10] == 0 && !fight.battle.may_cast);
}

#[test]
fn in_1993_a_wrong_first_teleport_choice_moves_the_last_flyer() {
    let mut game = game(&[(1, 10), (0, 10)]);
    game.setup = Setup::CLASSIC;
    game.magic = 5;
    game.scrolls = [1; SCROLLS];
    let mut script = Script::keys("1");
    let mut fight = Fight::new(&mut game, &mut script, &enemies(&[(0, 1)]), 0);
    // Without a flight before, a wrong choice and a place move nothing.
    fight.ui.targets = [Some((3, 3)), Some((3, 2)), Some((0, 1)), Some((2, 2))].into();
    run(fight.command(Order::Cast));
    assert_eq!(fight.battle.find(Cell::Player(1)), Some((2, 2)));
    fight.ui.targets = [Some((1, 0))].into();
    run(fight.command(Order::Fly(0)));
    fight.ui.keys = ['1'].into();
    fight.battle.may_cast = true;
    fight.game.scrolls = [1; SCROLLS];
    fight.ui.targets = [Some((3, 3)), Some((4, 4))].into();
    run(fight.command(Order::Cast));
    assert_eq!(fight.battle.find(Cell::Player(0)), Some((4, 4)));
}

#[test]
fn a_troop_acts_once_even_after_a_visit_to_the_reserve() {
    let mut game = game(&[(20, 5), (0, 5), (0, 5)]);
    let mut script = Script::default();
    let mut fight = Fight::new(&mut game, &mut script, &enemies(&[(24, 100)]), 0);
    fight.ui.targets = [Some((5, 4))].into();
    run(fight.command(Order::Shoot(0)));
    // The centaurs and the peasants change places through the reserve.
    fight.send_back(0);
    fight.send_back(1);
    fight.bring_in(6);
    fight.bring_in(5);
    let species = |slot: usize| fight.battle.player[slot].unwrap().species;
    assert_eq!((species(0), species(1)), (0, 20));
    assert_eq!(fight.battle.can_move[..3], [true, false, true]);
    run(fight.command(Order::Shoot(1)));
    assert_eq!(fight.battle.player[1].unwrap().shots, 9);
    run(fight.enemy_phase());
    assert!(fight.battle.can_move[1]);
}

/// The first troop shoots and goes to the reserve. Gives how many of the others
/// may still act before the enemy does.
fn left_after_a_visit(setup: Setup, keys: &str) -> usize {
    let mut game = game(&[(20, 5), (0, 5), (0, 5)]);
    game.setup = setup;
    let mut script = Script::keys(keys);
    let mut fight = Fight::new(&mut game, &mut script, &enemies(&[(24, 100)]), 0);
    fight.ui.targets = [Some((5, 4))].into();
    run(fight.command(Order::Shoot(0)));
    run(fight.command(Order::Reserve));
    let mut left = 0;
    while fight.battle.acted < fight.battle.player_count {
        let slot = (0..5)
            .find(|&i| fight.battle.can_move[i] && fight.battle.find(Cell::Player(i)).is_some())
            .expect("somebody may act while the round goes on");
        run(fight.command(Order::Move(slot)));
        left += 1;
    }
    left
}

#[test]
fn a_troop_sent_away_after_acting_costs_nobody_a_turn() {
    // Nobody goes, the shooter goes, it goes and comes back.
    for keys in ["", "1", "1\t1"] {
        assert_eq!(left_after_a_visit(Setup::MODERN, keys), 2, "{keys:?}");
    }
    // In 1993 it stays in the count.
    assert_eq!(left_after_a_visit(Setup::CLASSIC, "1"), 1);
    // Those who have not acted take their turn along.
    assert_eq!(left_after_a_visit(Setup::MODERN, "2"), 1);
}

#[test]
fn rebels_do_not_hold_the_round_after_a_visit_to_the_reserve() {
    let mut game = game(&[(0, 60_000), (20, 5), (0, 5)]);
    game.leadership = 1000;
    let mut script = Script::keys("2");
    let mut fight = Fight::new(&mut game, &mut script, &enemies(&[(24, 100)]), 0);
    fight.check_leadership();
    assert!(fight.battle.uncontrolled[0]);
    fight.battle.can_move[0] = false;
    run(fight.command(Order::Reserve));
    // The rebels have had their turn, the last troop has not.
    assert_eq!((fight.battle.acted, fight.battle.player_count), (1, 2));
}

#[test]
fn the_damage_shown_is_the_damage_done() {
    let mut game = game(&[(5, 40)]);
    game.weekly_species = 3;
    for bonus in [0, 100] {
        game.damage_bonus = bonus;
        // An ordinary troop, the one of the week, dinosaurs and dragons.
        for species in [5, 3, 21, 23] {
            let creature = *game.creature(species);
            let hit_points = creature.defense as i32 * 10 - 1;
            let mut unit = recruit(&creature, Stack { species, count: 10 });
            unit.hit_points = hit_points;
            let (least, most) = damage_range(&game, Cell::Player(0), &unit);
            let peasants = *game.creature(0);
            let mut seen = (i32::MAX, 0);
            for _ in 0..20_000 {
                let mut attacker = Side { species, creature: &creature, hit_points };
                let mut defender = Side { species: 0, creature: &peasants, hit_points: 1_000_000 };
                let weapons = (bonus, game.weekly_species);
                strike(&mut game.rng, &mut 0, (weapons.0, weapons.1, true), &mut attacker, &mut defender, 10);
                let damage = 1_000_000 - defender.hit_points;
                seen = (seen.0.min(damage), seen.1.max(damage));
            }
            assert!(least <= seen.0 && seen.1 <= most, "{species}: {seen:?}");
            // Only a very wide range may miss its ends by chance.
            assert!(seen.0 - least < 10 && most - seen.1 < 10, "{species}: {seen:?}");
        }
    }
}

#[test]
fn weapons_strengthen_the_enemies_only_in_1993() {
    for (setup, enemy_gets) in [(Setup::CLASSIC, 500), (Setup::MODERN, 0)] {
        let taken = |bonus: u16, from_enemy: bool| {
            let mut game = game(&[(0, 1000)]);
            (game.setup, game.damage_bonus) = (setup, bonus);
            let mut script = Script::default();
            let mut fight = Fight::new(&mut game, &mut script, &enemies(&[(0, 1000)]), 0);
            let (own, foe) = (Cell::Player(0), Cell::Enemy(0));
            let (a, d) = if from_enemy { (foe, own) } else { (own, foe) };
            let (from, to) = (fight.battle.find(a).unwrap(), fight.battle.find(d).unwrap());
            let unit = fight.battle.unit(a).unwrap();
            let shown = damage_range(fight.game, a, &unit);
            let before = fight.battle.unit(d).unwrap().hit_points;
            run(fight.attack(from, to));
            (before - fight.battle.unit(d).unwrap().hit_points, shown)
        };
        for (from_enemy, extra) in [(false, 500), (true, enemy_gets)] {
            let (plain, shown) = taken(0, from_enemy);
            let (armed, shown_armed) = taken(500, from_enemy);
            assert_eq!(armed - plain, extra);
            assert_eq!(shown_armed, (shown.0 + extra, shown.1 + extra));
        }
    }
}

#[test]
fn in_1993_the_mark_of_a_troop_stays_with_its_place() {
    let mut game = game(&[(20, 5), (0, 5), (0, 5)]);
    game.setup = Setup::CLASSIC;
    let mut script = Script::default();
    let mut fight = Fight::new(&mut game, &mut script, &enemies(&[(24, 100)]), 0);
    assert_eq!(fight.battle.can_move[..5], [true, true, true, false, false]);
    fight.ui.targets = [Some((5, 4)), Some((5, 4))].into();
    run(fight.command(Order::Shoot(0)));
    fight.send_back(0);
    fight.send_back(1);
    fight.bring_in(6);
    fight.bring_in(5);
    // The centaurs stand on the place of the peasants and shoot again.
    assert_eq!(fight.battle.can_move[..3], [false, true, true]);
    run(fight.command(Order::Shoot(1)));
    assert_eq!(fight.battle.player[1].unwrap().shots, 8);
}

/// Casts a scroll on the first troop with so many of ten healthy ones alive.
/// Gives the count, the hit points, the scrolls left and the right to cast.
fn cast_on(rules: RuleSet, scroll: usize, alive: u16, magic: u8) -> (u16, i32, u8, bool) {
    let mut game = game(&[(20, 10)]);
    game.setup.rules = rules;
    game.magic = magic;
    game.scrolls = [3; SCROLLS];
    let defense = CREATURES[20].defense as i32;
    let mut script = Script::default();
    let mut fight = Fight::new(&mut game, &mut script, &enemies(&[(20, 10)]), 0);
    let unit = fight.battle.player[0].as_mut().unwrap();
    (unit.count, unit.hit_points) = (alive, alive as i32 * defense);
    fight.battle.set_count((0, 0), alive);
    fight.ui.keys = [char::from(b'1' + scroll as u8 - 7)].into();
    fight.ui.targets = [Some((0, 0))].into();
    run(fight.command(Order::Cast));
    let unit = fight.battle.player[0].unwrap();
    let may_cast = fight.battle.may_cast;
    (unit.count, unit.hit_points, fight.game.scrolls[scroll], may_cast)
}

#[test]
fn resurrection_raises_what_it_gives_and_never_takes() {
    let defense = CREATURES[20].defense as i32;
    let magic = (2 * defense / 50) as u8;
    let raised = magic as i32 * 50;
    let living = |hit_points: i32| (hit_points + defense - 1) / defense;
    let (count, hit_points, scrolls, may_cast) = cast_on(RuleSet::MODERN, 12, 3, magic);
    assert_eq!((hit_points, scrolls, may_cast), (3 * defense + raised, 2, false));
    assert_eq!(count as i32, living(hit_points));
    // In 1993 the living are counted twice.
    let (count, hit_points, ..) = cast_on(RuleSet::CLASSIC, 12, 3, magic);
    assert_eq!(count as i32, 3 + hit_points / defense);
    // A healthy troop and one that has grown keep all they have, and the scroll.
    assert_eq!(cast_on(RuleSet::MODERN, 12, 10, magic), (10, 10 * defense, 3, true));
    assert_eq!(cast_on(RuleSet::MODERN, 12, 15, magic), (15, 15 * defense, 3, true));
    assert_eq!(cast_on(RuleSet::CLASSIC, 12, 15, magic).0, 10);
}

#[test]
fn multiply_stops_at_the_most_a_troop_can_have() {
    let defense = CREATURES[20].defense as i32;
    let most = (u16::MAX, u16::MAX as i32 * defense);
    let near = cast_on(RuleSet::MODERN, 8, u16::MAX - 1, 200);
    assert_eq!(near, (most.0, most.1, 2, false));
    assert_eq!(cast_on(RuleSet::MODERN, 8, u16::MAX, 200), (most.0, most.1, 3, true));
    assert!(cast_on(RuleSet::CLASSIC, 8, u16::MAX, 200).0 < 100);
}

#[test]
fn a_flight_keeps_the_turn_and_gives_no_second_scroll() {
    for (rules, slot, may_cast) in [(RuleSet::MODERN, 0, false), (RuleSet::CLASSIC, 1, true)] {
        let flyer = (0..25).find(|&s| CREATURES[s as usize].can_fly()).unwrap();
        let mut game = game(&[(flyer, 10), (20, 10)]);
        game.setup.rules = rules;
        game.session.battle_slot = 0;
        let mut script = Script::default();
        let mut fight = Fight::new(&mut game, &mut script, &enemies(&[(20, 10)]), 0);
        fight.battle.may_cast = false;
        fight.ui.targets = [Some((3, 3))].into();
        run(fight.command(Order::Fly(0)));
        assert_eq!(fight.battle.cell((3, 3)), Cell::Player(0));
        assert_eq!((fight.battle.active_slot(), fight.battle.may_cast), (Some(slot), may_cast));
        assert!(fight.battle.can_move[0]);
    }
}

#[test]
fn very_large_troops_strike_with_all_their_strength() {
    // Twice a third of the strength is just above 16 bits.
    let count = (98_400 / CREATURES[20].attack as i32 + 1) as u16;
    let mut game = game(&[(20, count)]);
    let cell = Cell::Player(0);
    let full = CREATURES[20].attack as i32 * count as i32;
    let most = |game: &Game| {
        let unit = recruit(&CREATURES[20], Stack { species: 20, count });
        damage_range(game, cell, &unit).1
    };
    assert!(most(&game) > full * 9 / 10);
    game.setup = Setup::CLASSIC;
    assert!(most(&game) < full / 2);
    let mut rng = Rng::new(3);
    let rolls: Vec<i32> = (0..200).map(|_| rng.next_large(100_000)).collect();
    assert!(rolls.iter().any(|&n| n > 90_000) && rolls.iter().all(|n| (0..100_000).contains(n)));
}

#[test]
fn the_enemy_knows_the_strongest_troop() {
    // The first one is stronger, but its power does not fit into 16 bits.
    let attack = CREATURES[20].attack as u32;
    let army = [(20, (70_000 / attack) as u16 + 1), (20, (30_000 / attack) as u16)];
    for (rules, strongest) in [(RuleSet::MODERN, 0), (RuleSet::CLASSIC, 1)] {
        let mut game = game(&army);
        game.setup.rules = rules;
        let mut script = Script::default();
        let fight = Fight::new(&mut game, &mut script, &enemies(&[(0, 10)]), 0);
        assert_eq!(fight.preferred_targets(0)[2], Some(strongest), "{army:?}");
    }
}
