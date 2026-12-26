//! Sprite initialization (prep) routines, garnish allocators, and NPC/boss/item spawn setup.

//! Ported SpritePrep_* helpers from sprite_main.c.


use crate::zelda_rtl::sprite::SpriteSpawnInfo;
use super::*;
use crate::types::{sign16, sign8};

mod sprite_main_prep_shared;
use sprite_main_prep_shared::*;

#[path = "sprite_main_prep/core_and_minigames.rs"]
mod core_and_minigames;
#[path = "sprite_main_prep/garnish_and_projectiles.rs"]
mod garnish_and_projectiles;
#[path = "sprite_main_prep/npcs_and_ponds.rs"]
mod npcs_and_ponds;
#[path = "sprite_main_prep/world_and_boss_prep.rs"]
mod world_and_boss_prep;

#[cfg(test)]
#[path = "sprite_main_prep_tests.rs"]
mod tests;
