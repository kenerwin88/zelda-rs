//! Intro sequence, Ganon emergence, Triforce room, and ending credits subsystems.

use super::*;
use crate::types::sign8;
use crate::zelda_rtl::misc::DUNG_ANIMATED_TILES;

mod ending_shared;
use ending_shared::*;

#[path = "ending/triforce_room.rs"]
mod triforce_room;
#[path = "ending/credits_scenes.rs"]
mod credits_scenes;
#[path = "ending/credits_text.rs"]
mod credits_text;
#[path = "ending/intro.rs"]
mod intro;
