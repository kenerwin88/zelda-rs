//! Dungeon subsystem modules and shared helpers.
// Methods ported from zelda3/src/dungeon.c and included inside ZeldaState.

use super::*;
use crate::game_state::TileLayer;
use object_draw::DrawTarget;

#[path = "dungeon/entrance.rs"]
mod entrance;
#[path = "dungeon/room_load.rs"]
mod room_load;
#[path = "dungeon/objects.rs"]
mod objects;
#[path = "dungeon/object_draw.rs"]
mod object_draw;
#[path = "dungeon/doors.rs"]
mod doors;
#[path = "dungeon/attributes.rs"]
mod attributes;
#[path = "dungeon/room_tags.rs"]
mod room_tags;
#[path = "dungeon/interaction.rs"]
mod interaction;
#[path = "dungeon/transitions.rs"]
mod transitions;
#[path = "dungeon/stairs.rs"]
mod stairs;
#[path = "dungeon/effects.rs"]
mod effects;
#[path = "dungeon/runtime.rs"]
mod runtime;

mod dungeon_shared;
use dungeon_shared::*;

fn clamp_c_int16_to_u16(value: u16, max: u16) -> u16 {
    if (value as i16) < 0 {
        0
    } else if value > max {
        max
    } else {
        value
    }
}

#[cfg(test)]
#[path = "dungeon_tests.rs"]
mod tests;
