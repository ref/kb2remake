//! What the active troop can do on the field, and what a click makes it do.

use super::*;

pub fn field_cells() -> impl Iterator<Item = Pos> {
    (0..COLUMNS as i32).flat_map(|x| (0..ROWS as i32).map(move |y| (x, y)))
}

/// Steps between two cells, diagonal ones included.
pub fn far(a: Pos, b: Pos) -> i32 {
    (a.0 - b.0).abs().max((a.1 - b.1).abs())
}

pub(super) fn enemy_beside(battle: &Battle, at: Pos) -> bool {
    field_cells().any(|p| far(p, at) == 1 && matches!(battle.cell(p), Cell::Enemy(_)))
}

/// What a troop can reach on foot: the steps to free cells and to the enemies
/// it can strike. The blow takes a step too.
pub(super) fn reach(battle: &Battle, from: Pos, steps: u8) -> Vec<(Pos, u8)> {
    let mut found = vec![(from, 0)];
    let mut n = 0;
    while n < found.len() {
        let (at, done) = found[n];
        n += 1;
        // A blow ends the way.
        if done == steps || (at != from && battle.cell(at) != Cell::Empty) {
            continue;
        }
        for p in field_cells().filter(|&p| far(p, at) == 1) {
            let open = match battle.cell(p) {
                Cell::Empty | Cell::Enemy(_) => true,
                Cell::Player(slot) => battle.uncontrolled[slot],
                Cell::Obstacle(_) => false,
            };
            if open && !found.iter().any(|f| f.0 == p) {
                found.push((p, done + 1));
            }
        }
    }
    found.remove(0);
    found
}

/// The steps from a troop to a cell over free ground, empty when there is no
/// way. The last one may be a blow.
pub fn way_on_field(battle: &Battle, from: Pos, to: Pos) -> Vec<Pos> {
    let mut before = vec![(from, from)];
    let mut n = 0;
    while n < before.len() && !before.iter().any(|b| b.0 == to) {
        let at = before[n].0;
        n += 1;
        let mut near: Vec<Pos> = field_cells().filter(|&p| far(p, at) == 1).collect();
        // Straight steps first.
        near.sort_by_key(|p| (p.0 - at.0).abs() + (p.1 - at.1).abs());
        for p in near {
            let open = p == to || battle.cell(p) == Cell::Empty;
            if open && !matches!(battle.cell(p), Cell::Obstacle(_)) && !before.iter().any(|b| b.0 == p) {
                before.push((p, at));
            }
        }
    }
    let mut steps = vec![];
    let mut at = to;
    while at != from {
        let Some(&(_, back)) = before.iter().find(|b| b.0 == at) else { return vec![] };
        steps.insert(0, (at.0 - back.0, at.1 - back.1));
        at = back;
    }
    steps
}

/// What a click on a cell makes the active troop do. The picture under the mouse
/// and the click itself both come from here, so they always agree.
#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    /// The cells of the way.
    Walk(Vec<Pos>),
    /// The same, with the enemy as the last one.
    Strike(Vec<Pos>),
    Shoot,
    Fly(Pos),
    /// Flies beside the enemy and strikes it.
    Swoop(Pos),
}

pub fn plan(battle: &Battle, from: Pos, steps: u8, flies: bool, at: Pos) -> Option<Act> {
    let unit = battle.unit(battle.cell(from))?;
    let way = || {
        let mut p = from;
        let way = way_on_field(battle, from, at).into_iter();
        way.map(|d| { p = (p.0 + d.0, p.1 + d.1); p }).collect::<Vec<Pos>>()
    };
    let enemy = match battle.cell(at) {
        Cell::Enemy(_) => true,
        Cell::Player(slot) if battle.uncontrolled[slot] => true,
        Cell::Empty => false,
        _ => return None,
    };
    if !enemy {
        if flies {
            return Some(Act::Fly(at));
        }
        let way = way();
        return (!way.is_empty()).then_some(Act::Walk(way));
    }
    if unit.shots > 0 && !enemy_beside(battle, from) {
        return Some(Act::Shoot);
    }
    if flies && far(from, at) > 1 {
        let free = field_cells().filter(|&p| far(p, at) == 1 && battle.cell(p) == Cell::Empty);
        let away = |p: &Pos| (p.0 - from.0).pow(2) + (p.1 - from.1).pow(2);
        return free.min_by_key(away).map(Act::Swoop);
    }
    let way = way();
    if way.is_empty() {
        None
    } else if way.len() <= steps as usize {
        Some(Act::Strike(way))
    } else {
        Some(Act::Walk(way))
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_click_shoots_strikes_or_flies() {
        let mut battle = Battle::empty();
        let unit = |shots| Unit {
            species: 5,
            can_fly: false,
            shots,
            count: 1,
            hit_points: 1,
            attack_power: 1,
            initial_count: 1,
            shrugged: 0,
        };
        battle.player[0] = Some(unit(3));
        battle.enemy[0] = Some(unit(0));
        battle.field[0][0] = Cell::Player(0);
        battle.field[3][0] = Cell::Enemy(0);
        // A shooter shoots with any number of steps left.
        assert_eq!(plan(&battle, (0, 0), 1, false, (3, 0)), Some(Act::Shoot));
        battle.player[0] = Some(unit(0));
        let way = vec![(1, 0), (2, 0), (3, 0)];
        assert_eq!(plan(&battle, (0, 0), 2, false, (3, 0)), Some(Act::Walk(way.clone())));
        assert_eq!(plan(&battle, (0, 0), 3, false, (3, 0)), Some(Act::Strike(way)));
        assert_eq!(plan(&battle, (0, 0), 1, true, (3, 0)), Some(Act::Swoop((2, 0))));
        assert_eq!(plan(&battle, (0, 0), 1, true, (5, 4)), Some(Act::Fly((5, 4))));
        // Next to an enemy there is no shooting.
        battle.player[0] = Some(unit(3));
        battle.field[1][0] = Cell::Enemy(0);
        assert_eq!(plan(&battle, (0, 0), 1, false, (1, 0)), Some(Act::Strike(vec![(1, 0)])));
    }

    #[test]
    fn a_troop_reaches_what_its_steps_allow() {
        let mut battle = Battle::empty();
        battle.field[1][0] = Cell::Obstacle(FOREST);
        battle.field[1][1] = Cell::Obstacle(FOREST);
        battle.field[1][2] = Cell::Enemy(0);
        let near = reach(&battle, (0, 0), 2);
        assert_eq!(near.iter().find(|n| n.0 == (1, 2)), Some(&((1, 2), 2)));
        // Nothing beyond the enemy, and no way through the forest.
        assert_eq!(near.len(), 3);
        assert_eq!(reach(&battle, (0, 0), 1), [((0, 1), 1)]);
    }
}
