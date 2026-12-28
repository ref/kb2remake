//! A picture of a sample battle for the developer.

use super::*;

/// A developer tool behind `--battle-test FILE`: draws a sample battle, saves a
/// picture of it and exits. `--size WxH`, `--island N`, `--scene NAME`,
/// `--progress P`, `--time SECONDS`, `--hover X,Y`, `--classic`, `--plain` and
/// `--lang ru` choose what is shown.
pub async fn test_shot(file: &str) {
    let args: Vec<String> = std::env::args().collect();
    let option =
        |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    if let Some((w, h)) = option("--size").as_deref().and_then(|s| s.split_once('x')) {
        let dpi = screen_dpi_scale();
        let number = |v: &str, other: f32| v.parse().unwrap_or(other) / dpi;
        request_new_screen_size(number(w, 1280.0), number(h, 800.0));
    }
    look::set_classic(args.iter().any(|a| a == "--classic"));
    look::set_hints(!args.iter().any(|a| a == "--plain"));
    if option("--lang").as_deref() == Some("ru") {
        crate::lang::speak(crate::lang::Language::Russian);
    }
    crate::hud::load_font();
    let mut view = BattleView::load().await;
    let mut game = Game::new(0, 7);
    game.island = option("--island").and_then(|v| v.parse::<usize>().ok()).unwrap_or(1).clamp(1, 5) - 1;
    game.mutants[0].price = 17 << 8 | 10;

    let unit = |species: u8, count: u16| {
        let creature = game.creature(species);
        Some(Unit {
            species,
            can_fly: creature.can_fly(),
            shots: creature.shots(),
            count,
            hit_points: creature.defense as i32 * count as i32 - creature.defense as i32 / 3,
            attack_power: 1,
            initial_count: (count as i32 * 11 / (3 + species as i32 % 5 * 2)) as u16,
            shrugged: 0,
        })
    };
    let mut battle = Battle {
        field: Default::default(),
        counts: Default::default(),
        enemy: [unit(3, 45), unit(16, 6), unit(23, 1), unit(22, 3), unit(8, 14)],
        player: Default::default(),
        can_move: std::array::from_fn(|slot| slot != 2),
        uncontrolled: Default::default(),
        retaliations: Default::default(),
        poison: Default::default(),
        frozen: None,
        enemy_count: 5,
        acted: 0,
        player_count: 5,
        cursor: (0, 1),
        steps_left: 2,
        value: 0,
        may_cast: true,
        common_shrugged: None,
    };
    for (slot, (species, count)) in
        [(0, 1200), (5, 40), (10, 7), (20, 12), (25, 130)].into_iter().enumerate()
    {
        battle.player[slot] = unit(species, count);
    }
    let troops = [
        ((0, 0), Cell::Player(0), 1200),
        ((0, 1), Cell::Player(1), 40),
        ((0, 2), Cell::Player(2), 7),
        ((1, 3), Cell::Player(3), 12),
        ((0, 4), Cell::Player(4), 130),
        ((5, 0), Cell::Enemy(0), 45),
        ((5, 1), Cell::Enemy(1), 6),
        ((4, 2), Cell::Enemy(2), 1),
        ((5, 3), Cell::Enemy(3), 3),
        ((5, 4), Cell::Enemy(4), 14),
    ];
    for ((x, y), cell, count) in troops {
        battle.field[x][y] = cell;
        battle.counts[x][y] = count;
    }
    let obstacle = [FOREST, WATER, FOREST, MOUNTAIN, MOUNTAIN][game.island.min(4)];
    for (x, y) in [(2, 0), (2, 1), (3, 3), (2, 4)] {
        battle.field[x][y] = Cell::Obstacle(obstacle);
    }

    let progress = option("--progress").and_then(|v| v.parse().ok()).unwrap_or(0.5);
    let time = option("--time").and_then(|v| v.parse().ok()).unwrap_or(0.3);
    let name = option("--scene").unwrap_or_default();
    let mut scene = BattleScene { cursor: (0, 1), time, ..Default::default() };
    let hit = |at, killed, fallen| Event::Hit { from: None, at, damage: 250, killed, fallen, resisted: false };
    let event = match name.as_str() {
        "hit" => Some(hit((5, 4), 4, None)),
        "resisted" => {
            battle.enemy[2].as_mut().expect("the dragon").shrugged = 2;
            Some(Event::Hit {
                from: None,
                at: (4, 2),
                damage: 0,
                killed: 0,
                fallen: None,
                resisted: true,
            })
        }
        "fall" => {
            battle.field[4][2] = Cell::Empty;
            battle.counts[4][2] = 0;
            Some(hit((4, 2), 1, Some(Cell::Enemy(2))))
        }
        "halved" => Some(Event::Halved((0, 0))),
        "frozen" => Some(Event::Frozen((5, 1))),
        "enemy" => Some(Event::EnemyPhase(true)),
        "move" => Some(Event::Moved { from: (1, 2), to: (0, 1) }),
        _ => None,
    };
    if let Some((x, y)) = option("--hover").as_deref().and_then(|s| s.split_once(',')) {
        scene.hover = Some((x.parse().unwrap(), y.parse().unwrap()));
    }
    scene.animation = event.map(|event| Animation { event, progress });
    match name.as_str() {
        "shot" => {
            scene.mode = Mode::Target(Targeting::Shot);
            scene.cursor = (5, 1);
        }
        "step" => scene.mode = Mode::Step,
        "walker" => scene.cursor = (0, 4),
        "flyer" => {
            let mut leshies = unit(1, 60).expect("a troop");
            leshies.initial_count = 70;
            battle.player[4] = Some(leshies);
            battle.counts[0][4] = 60;
            scene.cursor = (0, 4);
        }
        "melee" => {
            battle.field[2][2] = battle.field[4][2];
            battle.counts[2][2] = 1;
            battle.field[4][2] = Cell::Empty;
            battle.counts[4][2] = 0;
            scene.cursor = (1, 3);
        }
        "mark" => scene.mark_own = true,
        // Both armies before the first move, laid out as in the game of 1993.
        "start" => {
            battle.player[4] = unit(18, 30);
            battle.field = Default::default();
            battle.counts = Default::default();
            for slot in 0..5 {
                let count = |unit: Option<Unit>| unit.map_or(0, |u| u.count);
                battle.field[0][slot] = Cell::Player(slot);
                battle.counts[0][slot] = count(battle.player[slot]);
                battle.field[5][4 - slot] = Cell::Enemy(slot);
                battle.counts[5][4 - slot] = count(battle.enemy[slot]);
            }
            for (x, y) in [(1, 1), (1, 2), (2, 2), (4, 2), (4, 4)] {
                battle.field[x][y] = Cell::Obstacle(obstacle);
            }
            battle.can_move = [true; 10];
            scene.cursor = (0, 0);
        }
        _ => {}
    }
    for _ in 0..30 {
        view.draw(&game, &battle, &scene);
        next_frame().await;
    }
    view.draw(&game, &battle, &scene);
    get_screen_data().export_png(file);
}
