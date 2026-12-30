//! Dungeon and town NPC handlers: Crystal Maiden, Zelda, Uncle, Priest, Thief, Kiki, Cucco, and Smithy.

//! Ported Priest / Thief / Kiki / Cucco / Smithy handlers from sprite_main.c.
//!
//! Each method preserves a 1:1 mapping to the C source (sprite_main.c lines
//! 1493, 5473..5653, 6236, 9367..9468, 9990..10302, 10859..10906,
//! 12877, 13022..13027, 17330..17445, 24358..24611, 25047..25055).
//! The original C body is reproduced as a comment block immediately above
//! each port so a reviewer can verify behavior line-by-line.
//!
//! Helpers reached from these handlers route through canonical ports, with
//! local `_for_dn` adapters kept only where the split module needs a narrow
//! signature bridge.

use super::sprite::{large_sprite, small_sprite, DrawMultipleData};
use super::*;

// Local mirrors of sprite-RAM addresses that are not yet exposed through
// `zelda_rtl.rs`. The C declarations live in `src/variables.h`.
// Feature flag bit (features.h:40).
#[path = "sprite_main_dungeon_npcs/tables.rs"]
mod tables;
use tables::*;

#[path = "sprite_main_dungeon_npcs/zelda_and_uncle.rs"]
mod zelda_and_uncle;
#[path = "sprite_main_dungeon_npcs/priest_and_thief.rs"]
mod priest_and_thief;
#[path = "sprite_main_dungeon_npcs/kiki_cucco_smithy.rs"]
mod kiki_cucco_smithy;

#[cfg(test)]
#[path = "sprite_main_dungeon_npcs_tests.rs"]
mod tests;
