//! The redrawn pictures as the game needs them: already small, and a part of the
//! program. `bake` makes them from the large ones of `assets/hd`.

use crate::pixels::decode;
use macroquad::prelude::Image;

macro_rules! built_in {
    ($($name:literal)*) => {
        &[$(($name, include_bytes!(concat!("../assets/ready/", $name, ".png")))),*]
    };
}

/// A new picture is baked first, then named here.
const PICTURES: &[(&str, &[u8])] = built_in![
    "castle" "army" "army_calm" "knight" "town" "dwelling" "scroll" "treasure" "tunnel" "wizard"
    "stone" "ship" "sailing" "guardian" "mage" "siege" "grail" "sceptre" "sword" "pentacle"
    "mountain_map" "mountain_battle" "panel_contract" "panel_siege" "panel_magic" "panel_gold"
    "panel_map" "title" "courtyard" "tower" "peasant" "leshy" "native" "skeleton" "boar" "elf"
    "warrior" "zombie" "gorilla" "dwarf" "druid" "lion" "ghost" "cannibal" "troll" "serpent"
    "elephant" "vampire" "giant" "knight_foot" "centaur" "dinosaur" "demon" "dragon" "cyclops"
];

pub fn picture(name: &str) -> Image {
    let found = PICTURES.iter().find(|p| p.0 == name);
    decode(found.unwrap_or_else(|| panic!("no picture {name}")).1)
}

#[cfg(test)]
pub fn names() -> impl Iterator<Item = &'static str> {
    PICTURES.iter().map(|p| p.0)
}
