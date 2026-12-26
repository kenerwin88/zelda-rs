//! Mothula, Kholdstare, Arrghus, Terrorpin, and mid/late-game dungeon & overworld sprite behaviors.

//! Ported Mothula-boss handlers from sprite_main.c.
//!
//! Each method preserves a 1:1 mapping to the C source (sprite_main.c
//! lines 13775, 22508, 22591, 22599, 22620). The original C body is
//! reproduced as a comment block immediately above each port so a
//! reviewer can verify behavior line-by-line.
//!
//! Helpers whose graph reaches outside the currently-ported subset
//! (`Sprite_MoveZ`, `Sprite_MoveXY`, `Sprite_CheckDamageToAndFromLink`,
//! `Sprite_ApplySpeedTowardsLink`, `Sprite_Get16BitCoords`,
//! `Sprite_SpawnDynamically`/`Sprite_SetSpawnedCoordinates`) keep
//! `_for_mothula` adapter names so the data-state side of these handlers
//! stays exercisable while the remaining canonical ports land.

use crate::zelda_rtl::sprite::SpriteSpawnInfo;
use super::*;
use crate::tile_definition::NativeTile;
use crate::types::{sign8, SpriteHitBox};

mod sprite_main_mothula_shared;
use sprite_main_mothula_shared::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum WallmasterMainPrefixOutcome {
    Return,
    Continue,
    SendPlayer,
}

#[path = "sprite_main_mothula/ice_and_grove.rs"]
mod ice_and_grove;
#[path = "sprite_main_mothula/dungeon_enemies.rs"]
mod dungeon_enemies;
#[path = "sprite_main_mothula/overworld_creatures.rs"]
mod overworld_creatures;
#[path = "sprite_main_mothula/arrghus_and_terrorpin.rs"]
mod arrghus_and_terrorpin;
#[path = "sprite_main_mothula/mothula_and_knights.rs"]
mod mothula_and_knights;

#[cfg(test)]
#[path = "sprite_main_mothula_tests.rs"]
mod tests;
