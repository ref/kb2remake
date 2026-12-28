//! Armies that chase the hero, the wizard and the black mage.

use super::*;

/// Enemies notice the hero at this distance, as in the original.
pub const NOTICE_RADIUS: i32 = 2;

impl Game {
    /// `RelocateArmy`: a wandering army appears on random grass.
    pub fn relocate_army(&mut self, island: usize, army: usize) {
        let at = self.random_grass(island);
        self.islands[island].armies[army].at = Some(at);
        self.islands[island].set(at, ARMY);
    }

    /// `who`, an army, the wizard or the mage, is gone from a tile of the current island.
    /// In 1993 only grass is left, whatever has been there.
    pub fn leave(&mut self, at: Pos, who: u8) {
        if !self.setup.rules.kept_treasures {
            return self.set(at, GRASS);
        }
        // Saving takes the wizard and the mage off the map before they leave.
        if self.tile(at) == who {
            let under = self.map_mut().uncover(at);
            self.set(at, under);
        }
    }

    /// The original wipes the wizard and the mage off the map when it saves, and
    /// the game goes on: nobody can meet them until they move.
    pub fn hide_roamers(&mut self) {
        for (at, who) in [(self.wizard.at, WIZARD), (self.mage.at, MAGE)] {
            self.leave(at, who);
        }
    }

    /// `EnterIsland`: the wizard and the mage come along.
    pub fn enter_island(&mut self, island: usize) {
        self.hide_roamers();
        self.wizard.at = self.random_grass(island);
        self.islands[island].set(self.wizard.at, WIZARD);
        self.mage.at = self.random_grass(island);
        self.islands[island].set(self.mage.at, MAGE);
        self.island = island;
    }

    /// `MoveRoamer`: a random step, or a jump once the age exceeds the
    /// difficulty.
    fn roam(&mut self, mut roamer: Roamer, tile: u8) -> Roamer {
        let (x, y) = roamer.at;
        let to = if roamer.age > self.difficulty {
            roamer.age = 0;
            self.leave(roamer.at, tile);
            self.random_grass(self.island)
        } else {
            roamer.age += 1;
            let (dx, dy) = CLOCKWISE[self.rng.next(79) as usize / 10];
            let to = (x + dx, y + dy);
            if self.tile(to) != GRASS {
                return roamer;
            }
            self.leave(roamer.at, tile);
            to
        };
        self.set(to, tile);
        roamer.at = to;
        roamer
    }
    pub fn move_wizard(&mut self) {
        self.wizard = self.roam(self.wizard, WIZARD);
    }
    pub fn move_mage(&mut self) {
        self.mage = self.roam(self.mage, MAGE);
    }
    /// After a visit both jump to another place at once.
    pub fn dismiss_wizard(&mut self) {
        self.wizard.age = self.difficulty + 1;
        self.move_wizard();
    }
    pub fn dismiss_mage(&mut self) {
        self.mage.age = self.difficulty + 1;
        self.move_mage();
    }

    /// `AdvanceNearbyRoamers`: armies and the mage within two tiles of the hero
    /// step towards the place the hero is going to, and may take it first.
    pub fn advance_roamers(&mut self, target: Pos) {
        self.session.stone_cooldown = (self.session.stone_cooldown - 1).max(0);
        self.session.mage_idle = true;
        let hero = self.hero;
        // A roamer that has moved is not moved again in the same scan.
        let mut moved: Vec<Pos> = vec![];
        for at in around(hero, NOTICE_RADIUS) {
            let tile = self.tile(at);
            if tile != ARMY && tile != MAGE || moved.contains(&at) {
                continue;
            }
            if tile == ARMY && self.enemy_grace > 0 {
                self.enemy_grace -= 1;
                continue;
            }
            let (x, y) = at;
            let near = (x - target.0).abs() <= 1 && (y - target.1).abs() <= 1;
            let to = if near {
                target
            } else {
                (x + (hero.0 - x).signum(), y + (hero.1 - y).signum())
            };
            if !matches!(self.tile(to), GRASS | SCROLL | TREASURE) || moved.contains(&to) {
                continue;
            }
            if tile == MAGE {
                self.session.mage_idle = false;
                self.mage.at = to;
            } else if let Some(army) = self.map().army_at(at) {
                self.map_mut().armies[army].at = Some(to);
            }
            self.leave(at, tile);
            if self.setup.rules.kept_treasures {
                self.map_mut().cover(to);
            }
            self.set(to, tile);
            moved.push(to);
        }
    }

    /// `RegrowMountain`: a mountain cut on the last island grows back.
    pub fn regrow_mountain(&mut self, target: Pos) {
        if self.session.regrowth_countdown == 0 {
            return;
        }
        self.session.regrowth_countdown -= 1;
        let Some(at) = self.session.regrowth else { return };
        if self.session.regrowth_countdown > 0 {
            return;
        }
        if at == target {
            self.session.regrowth_countdown = 1;
            return;
        }
        let last = ISLANDS - 1;
        if self.islands[last].tile(at) == SHIP {
            self.abandon_ship();
        }
        let map = &mut self.islands[last];
        if map.tile(at) == ARMY {
            if let Some(army) = map.army_at(at) {
                map.armies[army].at = None;
            }
            map.uncover(at);
        }
        map.set(at, map.joined(MOUNTAIN, at));
        for ((dx, dy), theirs, _) in NEIGHBOURS {
            let p = (at.0 + dx, at.1 + dy);
            let tile = map.tile(p);
            if (MOUNTAIN..MOUNTAIN + 16).contains(&tile) {
                map.set(p, tile | theirs);
            }
        }
        self.session.regrowth = None;
    }
}

#[cfg(test)]
mod tests {
    use super::testing::meadow;
    use super::*;

    /// Open grass around the hero, no roamers near.
    fn field() -> Game {
        let mut game = Game::new(0, 4);
        meadow(&mut game, 5..=60);
        game.hero = (30, 30);
        game.enemy_grace = 0;
        game
    }

    #[test]
    fn armies_chase_from_two_tiles_and_take_the_target() {
        let mut game = field();
        game.map_mut().armies[7].at = Some((32, 28));
        game.set((32, 28), ARMY);
        game.map_mut().armies[8].at = Some((33, 30));
        game.set((33, 30), ARMY);
        game.advance_roamers((29, 31));
        assert_eq!(game.map().armies[7].at, Some((31, 29)));
        assert_eq!(game.map().armies[8].at, Some((33, 30)));
        game.advance_roamers((30, 29));
        assert_eq!(game.tile((30, 29)), ARMY);
    }

    #[test]
    fn calm_enemies_only_use_up_the_grace() {
        let mut game = field();
        game.enemy_grace = 1;
        game.map_mut().armies[7].at = Some((32, 30));
        game.set((32, 30), ARMY);
        game.advance_roamers((29, 30));
        assert_eq!((game.enemy_grace, game.tile((32, 30))), (0, ARMY));
        game.advance_roamers((29, 30));
        assert_eq!(game.tile((31, 30)), ARMY);
    }

    #[test]
    fn mountains_grow_back() {
        let mut game = field();
        game.islands[4].set((20, 20), ROAD);
        game.islands[4].set((21, 20), MOUNTAIN);
        game.session.regrowth = Some((20, 20));
        game.session.regrowth_countdown = 2;
        game.regrow_mountain((9, 9));
        assert_eq!(game.islands[4].tile((20, 20)), ROAD);
        game.regrow_mountain((9, 9));
        assert!((MOUNTAIN + 8..MOUNTAIN + 16).contains(&game.islands[4].tile((20, 20))));
        assert_eq!(game.islands[4].tile((21, 20)), MOUNTAIN + 4);
    }

    #[test]
    fn treasures_and_scrolls_outlive_the_roamers_on_them() {
        for (kept, under) in [(true, TREASURE), (false, GRASS)] {
            let mut game = field();
            game.setup.rules.kept_treasures = kept;
            game.map_mut().armies[7].at = Some((32, 28));
            game.set((32, 28), ARMY);
            game.set((31, 29), TREASURE);
            game.advance_roamers((29, 31));
            assert_eq!(game.tile((31, 29)), ARMY);
            // Saving does not lose what is covered.
            let mut loaded = Game::load(&game.save(), 1).unwrap();
            assert_eq!(loaded.tile((31, 29)), ARMY);
            loaded.leave((31, 29), ARMY);
            assert_eq!(loaded.tile((31, 29)), under);
            // The army walks on.
            game.hero = (29, 31);
            game.advance_roamers((28, 32));
            assert_eq!((game.tile((30, 30)), game.tile((31, 29))), (ARMY, under));
        }
    }

    #[test]
    fn a_save_uncovers_what_the_mage_stands_on() {
        let mut game = field();
        game.mage.at = (32, 30);
        game.set((32, 30), MAGE);
        game.set((31, 30), TREASURE);
        game.advance_roamers((29, 30));
        assert_eq!((game.mage.at, game.tile((31, 30))), ((31, 30), MAGE));
        assert_eq!(Game::load(&game.save(), 1).unwrap().tile((31, 30)), TREASURE);
        // The game that goes on after saving keeps it too.
        game.hide_roamers();
        game.dismiss_mage();
        assert_eq!(game.tile((31, 30)), TREASURE);
    }
}
