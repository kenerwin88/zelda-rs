//! Ported Ganon-boss handlers from sprite_main.c.
//!
//! Each method preserves a 1:1 mapping to the C source (sprite_main.c lines
//! 14392..15075). The original C body is reproduced as a comment block above
//! each port so a reviewer can verify behavior line-by-line.
//!
//! Helpers reached from these handlers use `_for_ganon` suffixes where this
//! split module needs an explicit adapter to a shared canonical port or a
//! local table/OAM emitter.

use super::sprite::{large_sprite, DrawMultipleData};
use super::*;
use crate::tile_definition::NativeTile;
use crate::types::sign8;

// ---------------------------------------------------------------------------
// File-local RAM offsets. These mirror variables.h and are kept local because
// the global tables in zelda_rtl.rs are not exported (the other sprite_main_*
// files follow the same convention).
// ---------------------------------------------------------------------------

// variables.h:225, 727 — torch state owned by dungeon.c helpers.
// variables.h:666 — sprite_obj_prio.
// variables.h:752 — sprite_n.
// variables.h:670 — sprite_ignore_projectile.
// variables.h sprite_bump_damage at g_ram+0xCD2.
// sprite_B / sprite_C live in pages 0xD90..0xDB0.
// sprite_delay_aux1 .. aux4
// sprite_health
// sprite_anim_clock
// sprite_G
// sprite_hit_timer
// tmp_counter
// garnish_countdown
// swamola_target_x_lo / y_lo
const SWAMOLA_TARGET_X_LO_GANON: usize = 0x1fd5c;
const SWAMOLA_TARGET_Y_LO_GANON: usize = 0x1fd68;
// Live Link position is accessed through RamPlayerStateView.

// ---------------------------------------------------------------------------
// Static tables shared across the Ganon handlers (sprite_main.c:402..464).
// ---------------------------------------------------------------------------

const GANON_SPIN_G_STATES: [u8; 16] = [8, 7, 6, 5, 4, 3, 2, 1, 8, 7, 6, 5, 4, 3, 2, 1];

// Sin-table used by GanonSin (sprite_main.c:338).
const GANON_SINE_LOOKUP_TABLE: [u16; 256] = [
    0, 3, 6, 9, 12, 15, 18, 21, 25, 28, 31, 34, 37, 40, 40, 46, 49, 53, 56, 59, 62, 65, 68, 71, 74,
    77, 80, 83, 86, 89, 92, 95, 97, 100, 103, 106, 109, 112, 115, 117, 120, 123, 126, 128, 131,
    134, 136, 139, 142, 144, 147, 149, 152, 155, 157, 159, 162, 164, 167, 169, 171, 174, 176, 178,
    181, 183, 185, 187, 189, 191, 193, 195, 197, 199, 201, 203, 205, 207, 209, 211, 212, 214, 216,
    217, 219, 221, 222, 224, 225, 227, 228, 230, 231, 232, 234, 235, 236, 237, 238, 239, 241, 242,
    243, 244, 244, 245, 246, 247, 248, 249, 249, 250, 251, 251, 252, 252, 253, 253, 254, 254, 254,
    255, 255, 255, 255, 255, 255, 255, 256, 255, 255, 255, 255, 255, 255, 255, 254, 254, 254, 253,
    253, 252, 252, 251, 251, 250, 249, 249, 248, 247, 246, 245, 244, 244, 243, 242, 241, 239, 238,
    237, 236, 235, 234, 232, 231, 230, 228, 227, 225, 224, 222, 221, 219, 217, 216, 214, 212, 211,
    209, 207, 205, 203, 201, 199, 197, 195, 193, 191, 189, 187, 185, 183, 181, 178, 176, 174, 171,
    169, 167, 164, 162, 159, 157, 155, 152, 149, 147, 144, 142, 139, 136, 134, 131, 128, 126, 123,
    120, 117, 115, 112, 109, 106, 103, 100, 97, 95, 92, 89, 86, 83, 80, 77, 74, 71, 68, 65, 62, 59,
    56, 53, 49, 46, 43, 40, 37, 34, 31, 28, 25, 21, 18, 15, 12, 9, 6, 3,
];

// PhantomGanon_Draw table (sprite_main.c:14393).
// Packed as (x:i8, y:i8, char:u16, big:u8).
sprite_frames! {
    const PHANTOM_GANON_DRAW_FRAMES: [[DrawMultipleData; 8]; 2] = PhantomGanonPose {
        Front => [
            large_sprite(-16, -8, 0x46).toggle_bank().xor_palette(6),
            large_sprite(-8, -8, 0x47).toggle_bank().xor_palette(6),
            large_sprite(8, -8, 0x47).toggle_bank().xor_palette(6).flip_x(),
            large_sprite(16, -8, 0x46).toggle_bank().xor_palette(6).flip_x(),
            large_sprite(-16, 8, 0x69).toggle_bank().xor_palette(6),
            large_sprite(-8, 8, 0x6a).toggle_bank().xor_palette(6),
            large_sprite(8, 8, 0x6a).toggle_bank().xor_palette(6).flip_x(),
            large_sprite(16, 8, 0x69).toggle_bank().xor_palette(6).flip_x(),
        ],
        Unknown1 => [
            large_sprite(-16, -8, 0x46).toggle_bank().xor_palette(6),
            large_sprite(-8, -8, 0x47).toggle_bank().xor_palette(6),
            large_sprite(8, -8, 0x47).toggle_bank().xor_palette(6).flip_x(),
            large_sprite(16, -8, 0x46).toggle_bank().xor_palette(6).flip_x(),
            large_sprite(-16, 8, 0x66).toggle_bank().xor_palette(6),
            large_sprite(-8, 8, 0x67).toggle_bank().xor_palette(6),
            large_sprite(8, 8, 0x67).toggle_bank().xor_palette(6).flip_x(),
            large_sprite(16, 8, 0x66).toggle_bank().xor_palette(6).flip_x(),
        ],
    };
}

// Ganon_HandleFireBatCircle (sprite_main.c:14559..14560).
const GANON_FIRE_BAT_CIRCLE_X_COMPONENTS: [i8; 16] = [
    0, 16, 24, 28, 32, 28, 24, 16, 0, -16, -24, -28, -32, -28, -24, -16,
];
const GANON_FIRE_BAT_CIRCLE_Y_COMPONENTS: [i8; 16] = [
    32, 28, 24, 16, 0, -16, -24, -28, -32, -28, -24, -16, 0, 16, 24, 28,
];

// Ganon_SpawnFallingTilesOverlord (sprite_main.c:14989..14991).
const GANON_FALLING_TILE_OVERLORD_TYPES: [u8; 4] = [12, 13, 14, 15];
const GANON_FALLING_TILE_OVERLORD_X_LOW: [u8; 4] = [0x18, 0xd8, 0xd8, 0x18];
const GANON_FALLING_TILE_OVERLORD_Y_LOW: [u8; 4] = [0x28, 0x28, 0xd8, 0xd8];

// Ganon_Func1 (sprite_main.c:15023).
const GANON_FUNC1_16X16_Y_OFFSETS: [i8; 2] = [0, -16];

// Ganon_Phase1_AnimateTridentSpin (sprite_main.c:15036).
const GANON_TRIDENT_SPIN_GRAPHICS: [u8; 16] = [0, 0, 1, 1, 0, 0, 1, 1, 8, 8, 9, 9, 8, 8, 9, 9];

// Ganon_HandleAnimation_Idle (sprite_main.c:15045..15046).
const GANON_IDLE_G_STATES: [u8; 2] = [9, 10];
const GANON_IDLE_GRAPHICS: [u8; 2] = [2, 10];

// Ganon_SelectWarpLocation (sprite_main.c:15053..15058).
const GANON_WARP_SUBTYPES: [u8; 32] = [
    4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3,
];
const GANON_WARP_TARGET_Y_LOW: [u8; 8] = [0x40, 0x30, 0x30, 0x40, 0xb0, 0xc0, 0xc0, 0xb0];
const GANON_WARP_TARGET_X_LOW: [u8; 8] = [0x30, 0x50, 0xa0, 0xc0, 0x40, 0x60, 0x90, 0xb0];

// Ganon_ShakeHead (sprite_main.c:15070..15073).
const GANON_SHAKE_HEAD_DIRECTIONS: [u8; 18] =
    [0, 0, 0, 1, 2, 2, 2, 1, 0, 0, 0, 1, 1, 1, 1, 1, 0, 16];

// Ganon_Draw (sprite_main.c:402..464, 15077..15130).
const GANON_DRAW_X_OFFSETS: [i8; 204] = [
    18, -8, 8, -8, 8, -18, -18, 18, -8, 8, -8, 8, 18, -8, 8, -8, 8, -18, -18, 18, -8, 8, -8, 8, 16,
    -8, 8, -8, 8, -18, -18, 16, -8, 8, -11, 11, 16, -8, 8, -8, 8, -18, -18, 16, -8, 8, -11, 11, 16,
    -8, 8, -8, 8, -18, -18, 16, -8, 8, -11, 11, 18, -8, 8, -8, 8, -18, -18, 18, -8, 8, -8, 8, 18,
    -8, 8, -8, 8, -18, -18, 18, -8, 8, -8, 8, 18, -8, 8, -8, 8, -18, -18, 18, -8, 8, -11, 11, -8,
    8, -8, 8, -8, 8, -8, 8, -18, -18, 18, 18, -8, 8, -8, 8, -8, 8, -8, 8, -18, -18, 18, 18, -8, 8,
    -8, 8, -8, 8, -10, 10, -18, -18, 18, 18, -8, 8, -8, 8, -8, 8, -10, 10, -18, -18, 18, 18, -8, 8,
    -8, 8, -8, 8, -10, 10, -18, -18, 18, 18, -8, 8, -8, 8, -8, 8, -8, 8, -18, -18, 18, 18, -8, 8,
    -8, 8, -8, 8, -8, 8, -18, -18, 18, 18, -7, -8, 8, -8, 8, -9, 8, -14, -14, -8, 8, 8, -8, 8, -8,
    8, -18, -18, 18, 18, -8, 8, -11, 11,
];
const GANON_DRAW_Y_OFFSETS: [i8; 204] = [
    -8, -16, -16, -13, -13, -9, -1, -16, 3, 3, 8, 8, -8, -16, -16, -13, -13, -9, -1, -16, 3, 3, 8,
    8, 5, -10, -10, -13, -13, -7, 1, -3, 3, 3, 8, 8, 5, -10, -10, -13, -13, -7, 1, -3, 3, 3, 8, 8,
    5, -10, -10, -13, -13, -7, 1, -3, 3, 3, 8, 8, -1, -16, -16, -13, -13, -9, -1, -9, 3, 3, 8, 8,
    -10, -16, -16, -13, -13, -18, -10, -18, 3, 3, 8, 8, 1, -10, -10, -13, -13, -7, 1, -7, 3, 3, 8,
    8, -12, -12, 4, 4, -18, -18, 10, 10, -16, -8, -4, 4, -12, -12, 4, 4, -18, -18, 10, 10, -16, -8,
    -4, 4, -12, -12, 4, 4, -12, -12, 10, 10, -4, 4, -4, 4, -12, -12, 4, 4, -12, -12, 10, 10, -4, 4,
    -4, 4, -12, -12, 4, 4, -12, -12, 10, 10, -4, 4, -4, 4, -12, -12, 4, 4, -18, -18, 10, 10, -4, 4,
    -4, 4, -12, -12, 4, 4, -18, -18, 10, 10, -16, -8, -16, -8, -7, -12, -12, 4, 4, 7, 13, -11, -4,
    -16, -16, -16, -10, -10, -13, -13, -7, -7, -7, -7, 3, 3, 8, 8,
];
const GANON_DRAW_CHARS: [u8; 204] = [
    0x16, 0, 0, 2, 2, 8, 0x18, 6, 0x22, 0x22, 0x20, 0x20, 0x46, 0, 0, 2, 2, 8, 0x18, 0x36, 0x22,
    0x22, 0x20, 0x20, 0x1a, 0, 0, 4, 4, 0x38, 0x48, 0x0a, 0x24, 0x24, 0x20, 0x20, 0x1a, 0x40, 0x42,
    4, 4, 0x38, 0x48, 0x0a, 0x24, 0x24, 0x20, 0x20, 0x1a, 0x42, 0x40, 4, 4, 0x38, 0x48, 0x0a, 0x24,
    0x24, 0x20, 0x20, 0x18, 0, 0, 2, 2, 8, 0x18, 8, 0x22, 0x22, 0x20, 0x20, 0x16, 0x6a, 0x6a, 0x0e,
    0x0e, 6, 0x16, 6, 0x22, 0x22, 0x20, 0x20, 0x48, 0, 0, 4, 4, 0x38, 0x48, 0x38, 0x24, 0x24, 0x20,
    0x20, 0x4e, 0x4e, 0x6e, 0x6e, 0x6c, 0x6c, 0xa2, 0xa2, 0x0c, 0x1c, 0x3c, 0x4c, 0x4e, 0x4e, 0x6e,
    0x6e, 0x6c, 0x6c, 0xa2, 0xa2, 0x3a, 0x4a, 0x3c, 0x4c, 0x84, 0x84, 0xa4, 0xa4, 0xa0, 0xa0, 0xa2,
    0xa2, 0x3c, 0x4c, 0x3c, 0x4c, 0x84, 0x84, 0xa4, 0xa4, 0x80, 0x82, 0xa2, 0xa2, 0x3c, 0x4c, 0x3c,
    0x4c, 0x84, 0x84, 0xa4, 0xa4, 0x82, 0x80, 0xa2, 0xa2, 0x3c, 0x4c, 0x3c, 0x4c, 0x4e, 0x4e, 0x6e,
    0x6e, 0x6c, 0x6c, 0xa2, 0xa2, 0x3c, 0x4c, 0x3c, 0x4c, 0x4e, 0x4e, 0x6e, 0x6e, 0x6c, 0x6c, 0xa2,
    0xa2, 0x0c, 0x1c, 0x0c, 0x1c, 0xe0, 0xc6, 0xc8, 0xe6, 0xe8, 0x20, 0x20, 8, 0x18, 0xc0, 0xc2,
    0xc2, 0, 0, 0xce, 0xce, 0xec, 0xec, 0xec, 0xec, 0xee, 0xee, 0xc4, 0xc4,
];
const GANON_DRAW_FLAGS: [u8; 204] = [
    0x4c, 0x0c, 0x4c, 0x0a, 0x4a, 0x0c, 0x0c, 0x4c, 0x0a, 0x4a, 0x0c, 0x4c, 0x4c, 0x0c, 0x4c, 0x0a,
    0x4a, 0x0c, 0x0c, 0x4c, 0x0a, 0x4a, 0x0c, 0x4c, 0x4c, 0x0c, 0x4c, 0x0a, 0x4a, 0x0c, 0x0c, 0x4c,
    0x0a, 0x4a, 0x0c, 0x4c, 0x4c, 0x0c, 0x0c, 0x0a, 0x4a, 0x0c, 0x0c, 0x4c, 0x0a, 0x4a, 0x0c, 0x4c,
    0x4c, 0x4c, 0x4c, 0x0a, 0x4a, 0x0c, 0x0c, 0x4c, 0x0a, 0x4a, 0x0c, 0x4c, 0x4c, 0x0c, 0x4c, 0x0a,
    0x4a, 0x0c, 0x0c, 0x4c, 0x0a, 0x4a, 0x0c, 0x4c, 0x4c, 0x0c, 0x4c, 0x0a, 0x4a, 0x0c, 0x0c, 0x4c,
    0x0a, 0x4a, 0x0c, 0x4c, 0x4c, 0x0c, 0x4c, 0x0a, 0x4a, 0x0c, 0x0c, 0x4c, 0x0a, 0x4a, 0x0c, 0x4c,
    0x0a, 0x4a, 0x0a, 0x4a, 0x0c, 0x4c, 0x0c, 0x4c, 0x0c, 0x0c, 0x4c, 0x4c, 0x0a, 0x4a, 0x0a, 0x4a,
    0x0c, 0x4c, 0x0c, 0x4c, 0x0c, 0x0c, 0x4c, 0x4c, 0x0a, 0x4a, 0x0a, 0x4a, 0x0c, 0x4c, 0x0c, 0x4c,
    0x0c, 0x0c, 0x4c, 0x4c, 0x0a, 0x4a, 0x0a, 0x4a, 0x0c, 0x0c, 0x0c, 0x4c, 0x0c, 0x0c, 0x4c, 0x4c,
    0x0a, 0x4a, 0x0a, 0x4a, 0x4c, 0x4c, 0x0c, 0x4c, 0x0c, 0x0c, 0x4c, 0x4c, 0x0a, 0x4a, 0x0a, 0x4a,
    0x0c, 0x4c, 0x0c, 0x4c, 0x0c, 0x0c, 0x4c, 0x4c, 0x0a, 0x4a, 0x0a, 0x4a, 0x0c, 0x4c, 0x0c, 0x4c,
    0x0c, 0x0c, 0x4c, 0x4c, 0x0c, 0x0a, 0x0a, 0x0a, 0x0a, 0x0c, 0x4c, 0x0c, 0x0c, 0x0c, 0x0c, 0x0c,
    0x0c, 0x4c, 0x0a, 0x4a, 0x0c, 0x0c, 0x4c, 0x4c, 0x0a, 0x4a, 0x0c, 0x4c,
];
const GANON_DRAW_PATCH_CHARS: [u8; 12] = [
    0x40, 0x42, 0, 0, 0x42, 0x40, 0x82, 0x80, 0xa0, 0xa0, 0x80, 0x82,
];
const GANON_DRAW_PATCH_FLAGS: [u8; 12] = [0, 0, 0, 0x40, 0x40, 0x40, 0x40, 0x40, 0, 0x40, 0, 0];
const GANON_DRAW_OAM_START_OFFSETS: [u8; 17] =
    [1, 1, 1, 1, 1, 1, 15, 1, 4, 4, 4, 4, 4, 4, 4, 15, 15];
sprite_frames! {
    const GANON_DRAW_FRAMES: [[DrawMultipleData; 2]; 1] = GanonPose {
        Cape => [
            large_sprite(16, -3, 0x0a).xor_palette(6).flip_x(),
            large_sprite(16, 5, 0x1a).xor_palette(6).flip_x(),
        ],
    };
}
sprite_frames! {
    const GANON_LARGE_SHADOW_DRAW_FRAMES: [[DrawMultipleData; 3]; 5] = GanonLargeShadowPose {
        ShadowA => [
            large_sprite(-6, 19, 0x6c).xor_palette(4),
            large_sprite(0, 19, 0x6c).xor_palette(4),
            large_sprite(6, 19, 0x6c).xor_palette(4),
        ],
        ShadowB => [
            large_sprite(-5, 19, 0x6c).xor_palette(4),
            large_sprite(0, 19, 0x6c).xor_palette(4),
            large_sprite(5, 19, 0x6c).xor_palette(4),
        ],
        ShadowC => [
            large_sprite(-4, 19, 0x6c).xor_palette(4),
            large_sprite(0, 19, 0x6c).xor_palette(4),
            large_sprite(4, 19, 0x6c).xor_palette(4),
        ],
        ShadowD => [
            large_sprite(-3, 19, 0x6c).xor_palette(4),
            large_sprite(0, 19, 0x6c).xor_palette(4),
            large_sprite(3, 19, 0x6c).xor_palette(4),
        ],
        ShadowE => [
            large_sprite(-2, 19, 0x6c).xor_palette(4),
            large_sprite(0, 19, 0x6c).xor_palette(4),
            large_sprite(2, 19, 0x6c).xor_palette(4),
        ],
    };
}

// Additional Ganon state-machine tables promoted from C-local statics.
const GANON_FIRE_BAT_SECONDARY_GRAPHICS: [u8; 9] = [4, 4, 4, 3, 3, 3, 2, 2, 2];
const GANON_DELAY_AUX4_GRAPHICS: [u8; 2] = [16, 10];
const GANON_PHASE1_WARP_GRAPHICS: [u8; 2] = [2, 10];
const GANON_PHASE1_TRIDENT_SPAWN_X_OFFSETS: [i8; 2] = [24, -16];
const GANON_PHASE1_TRIDENT_SPAWN_Y_OFFSETS: [i8; 2] = [4, 4];
const GANON_PHASE1_TRIDENT_X_VELOCITIES: [i8; 16] = [
    32, 28, 24, 16, 0, -16, -24, -28, -32, -28, -24, -16, 0, 16, 24, 28,
];
const GANON_PHASE1_TRIDENT_Y_VELOCITIES: [i8; 16] = [
    0, 16, 24, 28, 32, 28, 24, 16, 0, -16, -24, -28, -32, -28, -24, -16,
];
const GANON_PHASE2_SECONDARY_GRAPHICS: [u8; 2] = [0, 8];
const GANON_TRIDENT_CHASE_GRAPHICS: [u8; 2] = [2, 10];
const GANON_BAT_ORBIT_RADIUS_DELTAS: [i8; 16] =
    [0, 0, 0, 0, -1, -1, -2, -1, 0, 0, 0, 0, 1, 2, 1, 1];
const GANON_FIRE_BAT_RELEASE_DELAYS: [u8; 8] = [0x10, 0x30, 0x50, 0x70, 0x90, 0xb0, 0xd0, 0xbd];
const GANON_PHASE12_GRAPHICS: [u8; 6] = [5, 6, 7, 13, 14, 10];
const GANON_PHASE15_GRAPHICS: [u8; 2] = [6, 14];
const GANON_PHASE16_LANDING_GRAPHICS: [u8; 2] = [2, 10];
const GANON_PHASE17_START_GRAPHICS: [u8; 2] = [6, 14];
const GANON_PHASE17_ATTACK_GRAPHICS: [u8; 2] = [7, 10];
const GANON_PHASE19_GRAPHICS: [u8; 2] = [5, 13];
const PHANTOM_GANON_BAT_GRAPHICS: [u8; 4] = [0, 1, 2, 1];
const PHANTOM_GANON_BAT_TARGET_X_VELOCITIES: [u8; 2] = [32, (-32i8) as u8];
const PHANTOM_GANON_BAT_TARGET_Y_VELOCITIES: [u8; 2] = [16, (-16i8) as u8];

// ---------------------------------------------------------------------------
// Inline helpers from sprite_main.c:1570..1580 — GanonMult / GanonSin.
// ---------------------------------------------------------------------------

// static inline uint8 GanonMult(uint16 a, uint8 b) {
//   if (a >= 256)
//     return b;
//   int p = a * b;
//   return (p >> 8) + (p >> 7 & 1);
// }
fn ganon_mult(a: u16, b: u8) -> u8 {
    if a >= 256 {
        return b;
    }
    let p: u32 = u32::from(a) * u32::from(b);
    ((p >> 8).wrapping_add((p >> 7) & 1)) as u8
}

// static inline int8 GanonSin(uint16 a, uint8 b) {
//   uint8 t = GanonMult(kSinusLookupTable[a & 0xff], b);
//   return (a & 0x100) ? -t : t;
// }
fn ganon_sin(a: u16, b: u8) -> i8 {
    let t = ganon_mult(GANON_SINE_LOOKUP_TABLE[(a & 0xff) as usize], b);
    if (a & 0x100) != 0 {
        (0i8).wrapping_sub(t as i8)
    } else {
        t as i8
    }
}

/// Reproduce Ganon's carry-sensitive head-direction calculation at $9D:8F24.
///
/// `Sprite_IsRightOfLink` returns the low delta byte in `$0f`, but its final
/// 16-bit subtraction also leaves the CPU carry set when Link is at or to the
/// right of the sprite. The caller immediately executes `ADC #$20` without a
/// `CLC`, so that carry is part of the horizontal dead-zone calculation. The
/// C source expression omits this machine-level dependency.
fn ganon_head_direction(link_x: u16, sprite_x: u16) -> u8 {
    let (delta, borrowed) = link_x.overflowing_sub(sprite_x);
    let centered = (delta as u8)
        .wrapping_add(32)
        .wrapping_add(u8::from(!borrowed));
    if centered < 64 {
        1
    } else if crate::types::sign16(delta) {
        0
    } else {
        2
    }
}

mod ganon_phase {
    pub(super) const INTRO: u8 = 0;
    pub(super) const THROW_TRIDENT: u8 = 1;
    pub(super) const AWAIT_RETURN: u8 = 2;
    pub(super) const SPIN_RECOVERY: u8 = 3;
    pub(super) const SHAKE_AND_WARP: u8 = 4;
    pub(super) const TRIDENT_WARP: u8 = 5;
    pub(super) const CHECK_PHASE: u8 = 6;
    pub(super) const SUMMON_BATS: u8 = 7;
    pub(super) const RELEASE_BATS: u8 = 8;
    pub(super) const WAIT_FOR_BATS: u8 = 9;
    pub(super) const BAT_WARP: u8 = 10;
    pub(super) const AFTER_BAT_WARP: u8 = 11;
    pub(super) const PREPARE_JUMP: u8 = 12;
    pub(super) const FLOOR_WARP: u8 = 13;
    pub(super) const AFTER_FLOOR_WARP: u8 = 14;
    pub(super) const ASCEND: u8 = 15;
    pub(super) const COLLAPSE_FLOOR: u8 = 16;
    pub(super) const DARK_ROOM: u8 = 17;
    pub(super) const DARK_WARP: u8 = 18;
    pub(super) const RECOVER_FROM_HIT: u8 = 19;
}

impl ZeldaState {
    pub(super) fn swish_every16_frames(&mut self, k: usize) {
        if (self.game_state.frame.frame_counter & 15) == 0 {
            self.sprite_sfx_queue_sfx3_with_pan(k, 0x06);
        }
    }

    pub(super) fn sprite_ganon_trident(&mut self, k: usize) {
        self.trident_draw(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        self.sprite_check_damage_to_and_from_link(k);
        self.swish_every16_frames(k);
        self.sprite_move_xy(k);
        self.sprite_slot_view_mut(k).decrement_subtype2();
        let j = ((self.sprite_slot_view(k).subtype2() >> 2) & 7) as usize;
        self.sprite_slot_view_mut(k).set_g(GANON_SPIN_G_STATES[j]);
        if self.sprite_slot_view(k).delay_main() != 0 {
            if (self.sprite_slot_view(k).delay_main() & 1) != 0 {
                return;
            }
            let pt = self.sprite_project_speed_towards_link(k, 32);
            self.sprite_approach_target_speed(k, pt.x, pt.y);
        } else {
            let x = self.sprite_get_x(0).wrapping_add_signed(
                if self.sprite_slot_view(0).direction() != 0 {
                    -16
                } else {
                    24
                },
            );
            let y = self.sprite_get_y(0).wrapping_sub(16);
            if self.ganon_attempt_trident_catch(x, y) {
                self.sprite_slot_view_mut(k).set_state(0);
                let mut slot = self.sprite_slot_view_mut(0);
                slot.set_ai_state(ganon_phase::SPIN_RECOVERY);
                slot.set_delay_main(16);
            }
            // ROM $1D:8B42
            let pt = self.sprite_project_speed_towards_location_long_marked(k, x, y, 32);
            self.sprite_approach_target_speed(k, pt.x, pt.y);
        }
    }

    pub(super) fn sprite_fire_bat_trailer(&mut self, k: usize) {
        self.fire_bat_draw(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        self.fire_bat_move(k);
    }

    pub(super) fn sprite_spiral_fire_bat(&mut self, k: usize) {
        self.fire_bat_draw(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        let x = (u16::from(self.sprite_slot_view(k).b()) << 8)
            | u16::from(self.sprite_slot_view(k).a());
        let y = (u16::from(self.sprite_slot_view(k).e()) << 8)
            | u16::from(self.sprite_slot_view(k).c());
        // ROM $1D:8B5D, $1D:8B6D
        let pt = self.sprite_project_speed_towards_location_long_marked(k, x, y, 2);
        // ROM $1D:8B5D, $1D:8B6D
        let pt2 = self.sprite_project_speed_towards_location_long_marked(k, x, y, 80);
        self.sprite_slot_view_mut(k)
            .set_x_velocity(pt2.y.wrapping_sub(pt.x));
        self.sprite_slot_view_mut(k)
            .set_y_velocity(0u8.wrapping_sub(pt2.x).wrapping_sub(pt.y));
        self.fire_bat_move(k);
    }

    pub(super) fn sprite_fire_bat_launched(&mut self, k: usize) {
        const POSITION: u8 = 0;
        const WAIT_TO_LAUNCH: u8 = 1;
        const FLY: u8 = 2;

        self.fire_bat_draw(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        self.sprite_check_damage_to_link(k);
        match self.sprite_slot_view(k).ai_state() {
            POSITION => {
                self.get_position_relative_to_the_great_overlord_ganon(k);
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.sprite_slot_view_mut(k).set_ai_state(WAIT_TO_LAUNCH);
                } else {
                    let graphics = (self.sprite_slot_view(k).delay_main() >> 2) & 1;
                    self.sprite_slot_view_mut(k).set_graphics(graphics);
                }
            }
            WAIT_TO_LAUNCH => {
                self.get_position_relative_to_the_great_overlord_ganon(k);
                self.sprite_slot_view_mut(k).increment_subtype2();
                let graphics = (self.sprite_slot_view(k).subtype2() >> 2) & 1;
                self.sprite_slot_view_mut(k).set_graphics(graphics);
            }
            FLY => {
                self.sprite_move_xy(k);
                self.sprite_slot_view_mut(k).set_deflection_bits(64);
                if self.sprite_slot_view(k).delay_aux1() == 0 {
                    if self.sprite_slot_view(k).delay_main() == 0 {
                        self.fire_bat_animate(k);
                        self.fire_bat_animate(k);
                    } else {
                        let mut t = self.sprite_slot_view(k).delay_main().wrapping_sub(1);
                        if t == 0 {
                            t = 35;
                            self.sprite_slot_view_mut(k).set_delay_aux1(t);
                        }
                        self.sprite_slot_view_mut(k).set_graphics((t >> 2) & 1);
                    }
                } else if self.sprite_slot_view(k).delay_aux1() == 1 {
                    self.sprite_apply_speed_towards_link(k, 48);
                    self.sprite_sfx_queue_sfx3_with_pan(k, 0x1e);
                    self.fire_bat_animate(k);
                    self.fire_bat_animate(k);
                } else {
                    let graphics = GANON_FIRE_BAT_SECONDARY_GRAPHICS
                        [(self.sprite_slot_view(k).delay_aux1() >> 2) as usize];
                    self.sprite_slot_view_mut(k).set_graphics(graphics);
                }
            }
            _ => {}
        }
    }

    pub(super) fn sprite_d6_ganon(&mut self, k: usize) {
        use ganon_phase::*;

        if sign8(self.sprite_slot_view(k).ai_state()) {
            if self.sprite_return_if_inactive(k) {
                return;
            }
            if self.sprite_slot_view(k).delay_main() == 0 {
                self.sprite_slot_view_mut(k).set_state(0);
            }
            if (self.sprite_slot_view(k).delay_main() & 1) == 0 {
                self.ganon_draw(k);
            }
            return;
        }

        if self.sprite_slot_view(k).delay_aux4() != 0 {
            let graphics =
                GANON_DELAY_AUX4_GRAPHICS[(self.sprite_slot_view(k).direction() & 1) as usize];
            self.sprite_slot_view_mut(k).set_graphics(graphics);
        }

        if self.game_state.dungeon.torch.ganon_torch_count() == 2
            && self.game_state.dungeon.torch.ganon_torch_count() != self.sprite_slot_view(k).room()
        {
            self.sprite_slot_view_mut(k).set_delay_aux1(64);
        }
        let torch_count = self.game_state.dungeon.torch.ganon_torch_count();
        self.sprite_slot_view_mut(k).set_room(torch_count);

        self.ganon_draw(k);
        if self.sprite_slot_view(k).delay_aux1() != 0 {
            self.sprite_slot_view_mut(k).set_graphics(15);
            self.ganon_enable_invincibility(k);
            // $1D:8F03 enters $1D:C211; complete two-call body.
            self.sprite_check_damage_to_and_from_link(k);
            return;
        }
        if self.sprite_return_if_inactive(k) {
            return;
        }

        if self.sprite_slot_view(k).delay_aux2() == 1 {
            self.ganon_extinguish_torch_for_ganon();
        } else if self.sprite_slot_view(k).delay_aux2() == 16 {
            self.ganon_extinguish_torch_adjust_translucency_for_ganon();
        }

        let head_direction = ganon_head_direction(
            self.game_state.player.follower_link.x(),
            self.sprite_get_x(k),
        );
        self.sprite_slot_view_mut(k)
            .set_head_direction(head_direction);

        if self.sprite_slot_view(k).delay_aux4() != 0 {
            let delay_aux4 = self.sprite_slot_view(k).delay_aux4();
            self.sprite_slot_view_mut(k)
                .set_ignore_projectile(delay_aux4);
            if self.sprite_return_if_recoiling(k) {
                return;
            }
            self.sprite_slot_view_mut(k).set_delay_main(0);
            return;
        }

        if (self.sprite_slot_view(k).ignore_projectile()
            | self.game_state.player.follower_link.immobilized_flag())
            == 0
            && self.game_state.dungeon.torch.ganon_torch_count() == 2
        {
            // $1D:8F55 enters $1D:C211; complete two-call body.
            self.sprite_check_damage_to_and_from_link(k);
        }
        self.sprite_slot_view_mut(k).set_ignore_projectile(0);

        match self.sprite_slot_view(k).ai_state() {
            INTRO => self.ganon_ai_intro(k),
            THROW_TRIDENT => self.ganon_ai_phase1_trident(k),
            AWAIT_RETURN => self.ganon_ai_phase1_await_return(k),
            SPIN_RECOVERY => self.ganon_ai_phase1_spin_recover(k),
            SHAKE_AND_WARP => self.ganon_ai_phase1_shake_and_warp(k),
            TRIDENT_WARP | BAT_WARP | FLOOR_WARP | DARK_WARP => self.ganon_ai_warp_and_catch_trident(k),
            CHECK_PHASE => self.ganon_ai_phase1_transition_check(k),
            SUMMON_BATS | RELEASE_BATS | WAIT_FOR_BATS | AFTER_BAT_WARP => {
                self.ganon_ai_fire_bat_phase(k)
            }
            PREPARE_JUMP | AFTER_FLOOR_WARP | ASCEND | COLLAPSE_FLOOR => {
                self.ganon_ai_floor_collapse_phase(k)
            }
            DARK_ROOM | RECOVER_FROM_HIT => self.ganon_ai_dark_room_phase(k),
            _ => {}
        }
    }

    fn ganon_ai_intro(&mut self, k: usize) {
        use ganon_phase::*;

        if self.sprite_slot_view(k).delay_main() == 0 {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_ai_state(THROW_TRIDENT);
            sprite.set_delay_main(128);
        } else if self.sprite_slot_view(k).delay_main() == 32 {
            self.set_music_control(0x1f);
        } else if self.sprite_slot_view(k).delay_main() == 64 {
            self.game_state
                .messaging
                .dialogue_message_index
                .set_value(0x16f);
            self.sprite_show_message_minimal_c();
        }
    }

    fn ganon_ai_phase1_trident(&mut self, k: usize) {
        use ganon_phase::*;

        if self.sprite_slot_view(k).health() < 209 {
            self.sprite_slot_view_mut(k).set_health(208);
        }
        if self.sprite_slot_view(k).delay_main() < 64 {
            if self.sprite_slot_view(k).delay_main() == 0 {
                self.ganon_select_warp_location(k, TRIDENT_WARP);
            } else {
                let graphics = GANON_PHASE1_WARP_GRAPHICS
                    [(self.sprite_slot_view(k).direction() & 1) as usize];
                self.sprite_slot_view_mut(k).set_graphics(graphics);
            }
        } else if self.sprite_slot_view(k).delay_main() != 64 {
            self.ganon_phase1_animate_trident_spin(k);
        } else {
            self.sprite_slot_view_mut(k).set_g(0);
            let mut info = crate::zelda_rtl::sprite::SpriteSpawnInfo::default();
            let j = self.sprite_spawn_dynamically(k, 0xc9, &mut info);
            assert!(
                j >= 0,
                "Sprite_D6_Ganon expected phase-1 trident spawn to succeed"
            );
            let j = j as usize;
            let i = usize::from(self.sprite_slot_view(k).direction() & 1);
            self.sprite_set_x(
                j,
                info.r0_x
                    .wrapping_add_signed(i16::from(GANON_PHASE1_TRIDENT_SPAWN_X_OFFSETS[i])),
            );
            self.sprite_set_y(
                j,
                info.r2_y
                    .wrapping_add_signed(i16::from(GANON_PHASE1_TRIDENT_SPAWN_Y_OFFSETS[i])),
            );
            self.sprite_apply_speed_towards_link(k, 31);
            let angle = Self::sprite_convert_velocity_to_angle(
                self.sprite_slot_view(k).x_velocity(),
                self.sprite_slot_view(k).y_velocity(),
                false,
            );
            let vi = usize::from(angle.wrapping_sub(2) & 0x0f);
            self.sprite_slot_view_mut(j)
                .set_x_velocity(GANON_PHASE1_TRIDENT_X_VELOCITIES[vi] as u8);
            self.sprite_slot_view_mut(j)
                .set_y_velocity(GANON_PHASE1_TRIDENT_Y_VELOCITIES[vi] as u8);
            let mut slot = self.sprite_slot_view_mut(j);
            slot.set_delay_main(112);
            slot.set_anim_clock(2);
            slot.set_oam_flags(1);
            slot.set_flags2(4);
            slot.set_deflection_bits(0x84);
            slot.set_direction(2);
            slot.set_bump_damage(7);
            slot.set_ignore_projectile(7);
        }
    }

    fn ganon_ai_phase1_await_return(&mut self, k: usize) {
        if self.sprite_slot_view(k).health() < 209 {
            self.sprite_slot_view_mut(k).set_health(208);
        }
        let graphics =
            GANON_PHASE2_SECONDARY_GRAPHICS[(self.sprite_slot_view(k).direction() & 1) as usize];
        self.sprite_slot_view_mut(k).set_graphics(graphics);
        if self.sprite_slot_view(k).delay_main() != 0 {
            self.sprite_slot_view_mut(k).increment_ignore_projectile();
            if (self.sprite_slot_view(k).delay_main() & 1) != 0 {
                self.sprite_slot_view_mut(k).set_graphics(255);
            }
        }
    }

    fn ganon_ai_phase1_spin_recover(&mut self, k: usize) {
        use ganon_phase::*;

        if self.sprite_slot_view(k).health() < 209 {
            self.sprite_slot_view_mut(k).set_health(208);
        }
        if self.sprite_slot_view(k).delay_main() != 0 {
            self.ganon_phase1_animate_trident_spin(k);
        } else {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_ai_state(CHECK_PHASE);
            sprite.set_delay_main(127);
            self.ganon_handle_animation_idle(k);
        }
    }

    fn ganon_ai_phase1_shake_and_warp(&mut self, k: usize) {
        use ganon_phase::*;

        if self.sprite_slot_view(k).health() < 209 {
            self.sprite_slot_view_mut(k).set_health(208);
        }
        if self.sprite_slot_view(k).delay_main() != 0 {
            self.ganon_shake_head(k);
        } else {
            self.ganon_select_warp_location(k, TRIDENT_WARP);
        }
    }

    fn ganon_ai_warp_and_catch_trident(&mut self, k: usize) {
        use ganon_phase::*;

        if self.sprite_slot_view(k).ai_state() == FLOOR_WARP {
            self.sprite_slot_view_mut(k).set_health(100);
        }
        self.sprite_slot_view_mut(k).increment_ignore_projectile();
        let x = (u16::from(self.sprite_slot_view(k).x_high()) << 8)
            | u16::from(
                self.game_state
                    .effects
                    .sprite_histories
                    .swamola_target(0)
                    .x_low(),
            );
        let y = (u16::from(self.sprite_slot_view(k).y_high()) << 8)
            | u16::from(
                self.game_state
                    .effects
                    .sprite_histories
                    .swamola_target(0)
                    .y_low(),
            );
        if self.ganon_attempt_trident_catch(x, y) {
            let direction = self.sprite_slot_view(k).subtype() >> 2;
            self.sprite_slot_view_mut(k).set_direction(direction);
            if self.sprite_slot_view(k).ai_state() == TRIDENT_WARP {
                let mut actor = self.sprite_slot_view_mut(k);
                actor.set_ai_state(AWAIT_RETURN);
                actor.set_delay_main(32);
            } else if self.sprite_slot_view(k).health() >= 161 {
                let mut actor = self.sprite_slot_view_mut(k);
                actor.set_ai_state(AFTER_BAT_WARP);
                actor.set_delay_main(40);
            } else if self.sprite_slot_view(k).health() >= 97 {
                let mut actor = self.sprite_slot_view_mut(k);
                actor.set_ai_state(AFTER_FLOOR_WARP);
                actor.set_delay_main(40);
            } else {
                let mut actor = self.sprite_slot_view_mut(k);
                actor.set_ai_state(DARK_ROOM);
                actor.set_delay_main(104);
            }
        } else {
            let pt = self.sprite_project_speed_towards_location(k, x, y, 32);
            self.sprite_approach_target_speed(k, pt.x, pt.y);
            self.sprite_move_xy(k);
            if self.sprite_slot_view(k).delay_main() == 0
                || (self.game_state.frame.frame_counter & 1) != 0
            {
                self.sprite_slot_view_mut(k).set_graphics(255);
                return;
            }
            let graphics = GANON_TRIDENT_CHASE_GRAPHICS
                [(self.sprite_slot_view(k).direction() & 1) as usize];
            self.sprite_slot_view_mut(k).set_graphics(graphics);
            if (self.game_state.frame.frame_counter & 7) == 0 {
                let mut info = crate::zelda_rtl::sprite::SpriteSpawnInfo::default();
                let j = self.sprite_spawn_dynamically(k, 0xd6, &mut info);
                if j >= 0 {
                    let j = j as usize;
                    self.sprite_set_spawned_coordinates(j, &info);
                    let mut slot = self.sprite_slot_view_mut(j);
                    slot.set_ignore_projectile(24);
                    slot.set_delay_main(24);
                    slot.set_ai_state(255);
                    let graphics = self.sprite_slot_view(k).graphics();
                    let head_direction = self.sprite_slot_view(k).head_direction();
                    self.sprite_slot_view_mut(j).set_graphics(graphics);
                    self.sprite_slot_view_mut(j)
                        .set_head_direction(head_direction);
                }
            }
        }
    }

    fn ganon_ai_phase1_transition_check(&mut self, k: usize) {
        use ganon_phase::*;

        if self.sprite_slot_view(k).health() < 209 {
            self.sprite_slot_view_mut(k).set_health(208);
        }
        if self.sprite_slot_view(k).delay_main() == 0 {
            if self.sprite_slot_view(k).health() >= 209 {
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_ai_state(THROW_TRIDENT);
                sprite.set_delay_main(128);
            } else {
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_delay_main(255);
                sprite.set_ai_state(SUMMON_BATS);
            }
        } else {
            self.ganon_shake_head(k);
        }
    }

    fn ganon_ai_fire_bat_phase(&mut self, k: usize) {
        use ganon_phase::*;

        match self.sprite_slot_view(k).ai_state() {
            SUMMON_BATS => {
                if self.sprite_slot_view(k).health() < 161 {
                    self.sprite_slot_view_mut(k).set_health(160);
                }
                self.overlord_slot_view_mut(2).set_x_low(40);
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_ai_state(RELEASE_BATS);
                    sprite.set_delay_main(255);
                } else {
                    if self.sprite_slot_view(k).delay_main() < 0xc0
                        && (self.sprite_slot_view(k).delay_main() & 0x0f) == 0
                    {
                        self.ganon_spawn_spiral_bat(k);
                    }
                    self.ganon_phase1_animate_trident_spin(k);
                    self.ganon_handle_fire_bat_circle(k);
                }
            }
            RELEASE_BATS => {
                if self.sprite_slot_view(k).health() < 161 {
                    self.sprite_slot_view_mut(k).set_health(160);
                }
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_ai_state(WAIT_FOR_BATS);
                    sprite.set_delay_main(127);
                    self.ganon_handle_animation_idle(k);
                    for j in (1..=8usize).rev() {
                        self.sprite_slot_view_mut(j).set_ai_state(2);
                        self.sprite_slot_view_mut(j)
                            .set_delay_main(GANON_FIRE_BAT_RELEASE_DELAYS[j - 1]);
                    }
                } else {
                    let idx = ((self.sprite_slot_view(k).delay_main() >> 4) & 15) as usize;
                    self.overlord_slot_view_mut(2)
                        .add_x_low(GANON_BAT_ORBIT_RADIUS_DELTAS[idx] as u8);
                    self.ganon_phase1_animate_trident_spin(k);
                    self.ganon_handle_fire_bat_circle(k);
                }
            }
            WAIT_FOR_BATS => {
                if self.sprite_slot_view(k).health() < 161 {
                    self.sprite_slot_view_mut(k).set_health(160);
                }
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.ganon_select_warp_location(k, BAT_WARP);
                } else {
                    self.ganon_shake_head(k);
                }
            }
            AFTER_BAT_WARP => {
                self.sprite_slot_view_mut(k).increment_ignore_projectile();
                self.ganon_handle_animation_idle(k);
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_delay_main(255);
                    sprite.set_ai_state(SUMMON_BATS);
                } else if (self.sprite_slot_view(k).delay_main() & 1) != 0 {
                    self.sprite_slot_view_mut(k).set_graphics(255);
                }
            }
            _ => {}
        }
    }

    fn ganon_ai_floor_collapse_phase(&mut self, k: usize) {
        use ganon_phase::*;

        match self.sprite_slot_view(k).ai_state() {
            PREPARE_JUMP => {
                let j = self.sprite_slot_view(k).delay_main();
                if j == 0 {
                    self.ganon_select_warp_location(k, FLOOR_WARP);
                    return;
                }
                let mut t = 0usize;
                if j < 96 {
                    t = 1;
                    if j < 72 {
                        if j == 66 {
                            self.ganon_func1(k, 3);
                        }
                        t = 2;
                    }
                }
                if self.sprite_slot_view(k).direction() != 0 {
                    t += 3;
                }
                self.sprite_slot_view_mut(k)
                    .set_graphics(GANON_PHASE12_GRAPHICS[t]);
                if (self.sprite_slot_view(k).hit_timer() & 127) == 1 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_ai_state(ASCEND);
                    sprite.set_z_velocity(24);
                    sprite.set_delay_main(0);
                }
            }
            AFTER_FLOOR_WARP => {
                self.sprite_slot_view_mut(k).increment_ignore_projectile();
                self.ganon_handle_animation_idle(k);
                self.sprite_slot_view_mut(k).set_g(0);
                if self.sprite_slot_view(k).delay_main() == 0 {
                    if (self.get_random_number() & 1) != 0 {
                        self.ganon_select_warp_location(k, FLOOR_WARP);
                    } else {
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.set_delay_main(127);
                        sprite.set_ai_state(PREPARE_JUMP);
                    }
                } else if (self.sprite_slot_view(k).delay_main() & 1) != 0 {
                    self.sprite_slot_view_mut(k).set_graphics(255);
                }
            }
            ASCEND => {
                if self.sprite_slot_view(k).delay_main() != 0 {
                    if self.sprite_slot_view(k).delay_main() == 1 {
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.set_ai_state(COLLAPSE_FLOOR);
                        sprite.set_z_velocity(160);
                        return;
                    }
                } else {
                    self.sprite_move_z(k);
                    self.sprite_slot_view_mut(k).subtract_z_velocity(1);
                    if self.sprite_slot_view(k).z_velocity() == 0 {
                        self.sprite_slot_view_mut(k).set_delay_main(32);
                    }
                }
                let graphics =
                    GANON_PHASE15_GRAPHICS[(self.sprite_slot_view(k).direction() & 1) as usize];
                self.sprite_slot_view_mut(k).set_graphics(graphics);
            }
            COLLAPSE_FLOOR => {
                self.set_bg1_y_offset(0);
                if self.sprite_slot_view(k).delay_main() != 0 {
                    if self.sprite_slot_view(k).delay_main() == 1 {
                        self.set_ambient_sound_effect(5);
                        self.ganon_select_warp_location(k, FLOOR_WARP);
                        self.follower_link_state_mut().clear_immobilized();
                        self.ganon_spawn_falling_tiles_overlord(k);
                        if self.sprite_slot_view(k).anim_clock() >= 4 {
                            self.ganon_select_warp_location(k, BAT_WARP);
                            let mut sprite = self.sprite_slot_view_mut(k);
                            sprite.set_health(96);
                            sprite.set_delay_aux2(224);
                            self.game_state
                                .messaging
                                .dialogue_message_index
                                .set_value(0x170);
                            self.sprite_show_message_minimal_c();
                        }
                    } else {
                        let offs: u16 = if ((self.sprite_slot_view(k).delay_main() - 1) & 1) != 0 {
                            (-1i16) as u16
                        } else {
                            1
                        };
                        self.set_bg1_y_offset(offs);
                        self.follower_link_state_mut().immobilize();
                    }
                } else {
                    self.sprite_move_z(k);
                    if sign8(self.sprite_slot_view(k).z()) {
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.set_z_velocity(0);
                        sprite.set_z(0);
                        sprite.set_delay_main(96);
                        self.set_ambient_sound_effect(7);
                        self.sprite_sfx_queue_sfx2_with_pan(k, 0x0c);
                    }
                    let graphics = GANON_PHASE16_LANDING_GRAPHICS
                        [(self.sprite_slot_view(k).direction() & 1) as usize];
                    self.sprite_slot_view_mut(k).set_graphics(graphics);
                }
            }
            _ => {}
        }
    }

    fn ganon_ai_dark_room_phase(&mut self, k: usize) {
        use ganon_phase::*;

        match self.sprite_slot_view(k).ai_state() {
            DARK_ROOM => {
                let graphics = GANON_PHASE17_START_GRAPHICS
                    [(self.sprite_slot_view(k).direction() & 1) as usize];
                self.sprite_slot_view_mut(k).set_graphics(graphics);
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.ganon_select_warp_location(k, DARK_WARP);
                    return;
                } else if self.sprite_slot_view(k).delay_main() == 52 {
                    self.ganon_func1(k, 5);
                } else if self.sprite_slot_view(k).delay_main() < 52 {
                    let graphics = GANON_PHASE17_ATTACK_GRAPHICS
                        [(self.sprite_slot_view(k).direction() & 1) as usize];
                    self.sprite_slot_view_mut(k).set_graphics(graphics);
                }
                if self.sprite_slot_view(k).delay_main() >= 72
                    || self.sprite_slot_view(k).delay_main() < 40
                {
                    self.sprite_slot_view_mut(k).increment_ignore_projectile();
                    if (self.sprite_slot_view(k).delay_main() & 1) != 0 {
                        self.sprite_slot_view_mut(k).set_graphics(255);
                    }
                }
                self.ganon_enable_invincibility(k);
            }
            RECOVER_FROM_HIT => {
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_oam_flags(5);
                sprite.set_flags(2);
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.sprite_slot_view_mut(k).set_oam_flags(1);
                    self.ganon_select_warp_location(k, DARK_WARP);
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_sprite_type(0xd6);
                    sprite.set_hit_timer(0);
                } else {
                    let graphics =
                        GANON_PHASE19_GRAPHICS[(self.sprite_slot_view(k).direction() & 1) as usize];
                    self.sprite_slot_view_mut(k).set_graphics(graphics);
                }
            }
            _ => {}
        }
    }

    pub(super) fn phantom_ganon_draw(&mut self, k: usize) {
        self.oam_state_mut().set_current_pointer(0x950);
        self.oam_state_mut().set_current_extended_pointer(0xa74);
        let g = self.sprite_slot_view(k).graphics() as usize;
        let frames = PHANTOM_GANON_DRAW_FRAMES.get(g).copied().unwrap_or_default();
        self.sprite_draw_multiple(k, frames);
    }

    pub(super) fn sprite_spawn_phantom_ganon(&mut self, k: usize) {
        let mut info = crate::zelda_rtl::sprite::SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(k, 0xc9, &mut info);
        assert!(
            j >= 0,
            "Sprite_SpawnPhantomGanon expected Sprite_SpawnDynamically to succeed"
        );
        let j = j as usize;
        self.sprite_set_spawned_coordinates(j, &info);
        let mut slot = self.sprite_slot_view_mut(j);
        slot.set_flags2(2);
        slot.set_ignore_projectile(2);
        slot.set_anim_clock(1);
        slot.set_oam_flags(0);
    }

    pub(super) fn sprite_phantom_ganon(&mut self, k: usize) {
        if self.sprite_slot_view(k).ai_state() == 0 {
            self.phantom_ganon_draw(k);
            if self.sprite_return_if_inactive(k) {
                return;
            }
            self.sprite_move_axis(k, false);
            self.sprite_slot_view_mut(k).increment_subtype2();
            if (self.sprite_slot_view(k).subtype2() & 31) == 0 {
                let y_velocity = self.sprite_slot_view(k).y_velocity().wrapping_sub(1);
                self.sprite_slot_view_mut(k).set_y_velocity(y_velocity);
                if self.sprite_slot_view(k).y_velocity() == 252 {
                    let j = self.spawn_boss_poof(k);
                    assert!(
                        j >= 0,
                        "Sprite_PhantomGanon expected SpawnBossPoof to succeed"
                    );
                    let j = j as usize;
                    let y = self.sprite_get_y(j).wrapping_sub(20);
                    self.sprite_set_y(j, y);
                } else if self.sprite_slot_view(k).y_velocity() == 251 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.increment_ai_state();
                    sprite.set_delay_main(255);
                    sprite.set_y_velocity((-4i8) as u8);
                }
            }
        } else {
            self.ganon_bat_draw(k);
            if self.sprite_slot_view(k).pause() != 0 {
                self.sprite_slot_view_mut(k).set_state(0);
                let bits = self.game_state.dungeon.savegame_state.savegame_state_bits() | 0x8000;
                self.game_state.dungeon.savegame_state
                    .set_savegame_state_bits(bits);
            }
            if self.sprite_return_if_inactive(k) {
                return;
            }
            let graphics = PHANTOM_GANON_BAT_GRAPHICS
                [usize::from((self.game_state.frame.frame_counter >> 2) & 3)];
            self.sprite_slot_view_mut(k).set_graphics(graphics);
            if self.sprite_slot_view(k).delay_main() != 0 {
                if self.sprite_slot_view(k).delay_main() < 208 {
                    let j = usize::from(self.sprite_slot_view(k).head_direction() & 1);
                    let y_velocity = self
                        .sprite_slot_view(k)
                        .y_velocity()
                        .wrapping_add(if j != 0 { 0xff } else { 1 });
                    self.sprite_slot_view_mut(k).set_y_velocity(y_velocity);
                    if self.sprite_slot_view(k).y_velocity()
                        == PHANTOM_GANON_BAT_TARGET_Y_VELOCITIES[j]
                    {
                        let head_direction =
                            self.sprite_slot_view(k).head_direction().wrapping_add(1);
                        self.sprite_slot_view_mut(k)
                            .set_head_direction(head_direction);
                    }
                    let j = usize::from(self.sprite_slot_view(k).direction() & 1);
                    let x_velocity = self
                        .sprite_slot_view(k)
                        .x_velocity()
                        .wrapping_add(if j != 0 { 0xff } else { 1 });
                    self.sprite_slot_view_mut(k).set_x_velocity(x_velocity);
                    if self.sprite_slot_view(k).x_velocity()
                        == PHANTOM_GANON_BAT_TARGET_X_VELOCITIES[j]
                    {
                        self.sprite_slot_view_mut(k).increment_direction();
                    }
                    if self.sprite_slot_view(k).x_velocity() == 0 {
                        self.sprite_sfx_queue_sfx3_with_pan(k, 0x1e);
                    }
                }
                let x = self.game_state.player.follower_link.x() & 0xff00 | 0x78;
                let y = self.game_state.player.follower_link.y() & 0xff00 | 0x50;
                // ROM $1D:8986
                let pt = self.sprite_project_speed_towards_location_long_marked(k, x, y, 5);
                let xvel = self.sprite_slot_view(k).x_velocity();
                let yvel = self.sprite_slot_view(k).y_velocity();
                self.sprite_slot_view_mut(k)
                    .set_x_velocity(xvel.wrapping_add(pt.x));
                self.sprite_slot_view_mut(k)
                    .set_y_velocity(yvel.wrapping_add(pt.y));
                self.sprite_move_xy(k);
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_x_velocity(xvel);
                sprite.set_y_velocity(yvel);
            } else {
                self.sprite_move_xy(k);
                if self.sprite_slot_view(k).x_velocity() != 64 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.add_x_velocity(1);
                    sprite.add_y_velocity((-1i8) as u8);
                }
            }
        }
    }

    pub(super) fn ganon_attempt_trident_catch(&self, x: u16, y: u16) -> bool {
        let cx = self.game_state.sprites.workspace.current_sprite_x();
        let cy = self.game_state.sprites.workspace.current_sprite_y();
        cx.wrapping_sub(x).wrapping_add(4) < 8 && cy.wrapping_sub(y).wrapping_add(4) < 8
    }

    pub(super) fn ganon_handle_fire_bat_circle(&mut self, _k: usize) {
        // WORD(overlord_x_lo[0]) -= 4 — 16-bit wrap.
        self.overlord_slot_view_mut(0)
            .subtract_adjacent_x_low_word(4);

        let scale = self.overlord_slot_view(2).x_low();
        let sprite0_x = self.sprite_get_x(0);
        let sprite0_y = self.sprite_get_y(0);

        for i in 0..8usize {
            let base = self.overlord_slot_view(0).adjacent_x_low_word();
            let t: u16 = base.wrapping_add((i as u16).wrapping_mul(64)) & 0x1ff;
            if self.sprite_slot_view(i + 1).ai_state() != 2 {
                let j = ((t >> 5).wrapping_sub(4) & 0xf) as usize;
                // (int8)kGanonMath_X[j] >> 2 — arithmetic shift on signed.
                self.sprite_slot_view_mut(i + 1)
                    .set_x_velocity((GANON_FIRE_BAT_CIRCLE_X_COMPONENTS[j] >> 2) as u8);
                self.sprite_slot_view_mut(i + 1)
                    .set_y_velocity((GANON_FIRE_BAT_CIRCLE_Y_COMPONENTS[j] >> 2) as u8);
            }
            // x = Sprite_GetX(0) + (int8)GanonSin(t, overlord_x_lo[2])
            // i32 to allow the negative-extend before re-casting to 16-bit / 8-bit.
            let xs = ganon_sin(t, scale) as i16;
            let x = (sprite0_x as i32).wrapping_add(xs as i32);
            self.overlord_slot_view_mut(i + 1).set_circle_x(x as u16);

            let ys = ganon_sin(t.wrapping_add(0x80), scale) as i16;
            let y = (sprite0_y as i32).wrapping_add(ys as i32);
            self.overlord_slot_view_mut(i + 1).set_circle_y(y as u16);
        }
        self.game_state.scratch_counter.set(8);
    }

    pub(super) fn ganon_spawn_spiral_bat(&mut self, k: usize) {
        if let Some((j, info)) = self.spawn_sprite_dynamically_ex(k, 0xc9, 8) {
            self.sprite_set_spawned_coordinates(j, &info);
            let mut bat = self.sprite_slot_view_mut(j);
            bat.set_anim_clock(4);
            bat.set_oam_flags(3);
            bat.set_flags3(0x40);
            bat.set_flags2(1);
            bat.set_deflection_bits(0x80);
            bat.set_y_high(128);
            bat.set_delay_main(48);
            bat.set_bump_damage(7);
            bat.set_ignore_projectile(7);
        }
    }

    pub(super) fn ganon_enable_invincibility(&mut self, k: usize) {
        if (self.sprite_slot_view(k).hit_timer() & 127) == 26 {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_hit_timer(0);
            sprite.set_ai_state(ganon_phase::RECOVER_FROM_HIT);
            sprite.set_delay_main(127);
            sprite.set_sprite_type(215);
        }
    }

    pub(super) fn ganon_spawn_falling_tiles_overlord(&mut self, k: usize) {
        // The C loop keeps walking down past slot 0. The accessor layer keeps
        // the modernized port inside the real overlord slot range.
        let mut j_i32: i32 = 7;
        while j_i32 >= 0 && self.overlord_slot_view(j_i32 as usize).overlord_type() != 0 {
            j_i32 -= 1;
        }
        if j_i32 < 0 {
            return;
        }

        let t = self.sprite_slot_view(k).anim_clock();
        if t >= 4 {
            return;
        }
        self.sprite_slot_view_mut(k)
            .set_anim_clock(t.wrapping_add(1));

        let j = j_i32 as usize;
        let ti = t as usize;
        self.overlord_slot_view_mut(j)
            .set_overlord_type(GANON_FALLING_TILE_OVERLORD_TYPES[ti]);
        self.overlord_slot_view_mut(j)
            .set_x_low(GANON_FALLING_TILE_OVERLORD_X_LOW[ti]);
        // overlord_x_hi[j] = link_x_coord >> 8  — read the high byte of the 16-bit link_x_coord.
        let x_high = self.game_state.player.follower_link.x_high();
        self.overlord_slot_view_mut(j).set_x_high(x_high);
        self.overlord_slot_view_mut(j)
            .set_y_low(GANON_FALLING_TILE_OVERLORD_Y_LOW[ti]);
        let y_high = self.game_state.player.follower_link.y_high();
        self.overlord_slot_view_mut(j).set_y_high(y_high);
        // overlord_gen1 / overlord_gen2 — clear both.
        self.overlord_slot_view_mut(j).set_gen1(0);
        self.overlord_slot_view_mut(j).set_gen2(0);
    }

    pub(super) fn ganon_func1(&mut self, k: usize, t: u8) {
        self.game_state.scratch_counter.set(t);
        if let Some((j, info)) = self.spawn_sprite_dynamically_ex(k, 0xC9, 8) {
            self.sprite_sfx_queue_sfx2_with_pan(k, 0x2a);
            self.sprite_set_spawned_coordinates(j, &info);
            let mut slot = self.sprite_slot_view_mut(j);
            slot.set_ignore_projectile(t);
            slot.set_anim_clock(t);
            slot.set_oam_flags(3);
            slot.set_flags3(0x40);
            slot.set_flags2(0x21);
            slot.set_deflection_bits(0x40);
            let d = self.sprite_slot_view(k).direction() as usize;
            let y = info.r2_y.wrapping_add(GANON_FUNC1_16X16_Y_OFFSETS[d] as i16 as u16);
            self.sprite_set_y(j, y);
            self.sprite_apply_speed_towards_link(j, 32);
            self.sprite_slot_view_mut(j).set_delay_main(16);
            let sprite0 = self.sprite_slot_view(0);
            let x_low = sprite0.x_low();
            let x_high = sprite0.x_high();
            let y_low = sprite0.y_low();
            let y_high = sprite0.y_high();
            let mut sprite = self.sprite_slot_view_mut(j);
            sprite.set_a(x_low);
            sprite.set_b(x_high);
            sprite.set_c(y_low);
            sprite.set_e(y_high);
            let mut slot = self.sprite_slot_view_mut(j);
            slot.set_bump_damage(7);
            slot.set_ignore_projectile(7);
        }
    }

    pub(super) fn ganon_phase1_animate_trident_spin(&mut self, k: usize) {
        let base = ((self.sprite_slot_view(k).delay_main() >> 2) & 7) as usize;
        let bonus = if self.sprite_slot_view(k).direction() != 0 {
            8
        } else {
            0
        };
        let j = base + bonus;
        self.sprite_slot_view_mut(k).set_g(GANON_SPIN_G_STATES[j]);
        self.sprite_slot_view_mut(k)
            .set_graphics(GANON_TRIDENT_SPIN_GRAPHICS[j]);
        // SwishEvery16Frames(k) — inline-ported (sprite_main.c:14416).
        if (self.game_state.frame.frame_counter & 15) == 0 {
            self.sprite_sfx_queue_sfx3_with_pan(k, 0x6);
        }
    }

    pub(super) fn ganon_handle_animation_idle(&mut self, k: usize) {
        let d = self.sprite_slot_view(k).direction() as usize;
        self.sprite_slot_view_mut(k).set_g(GANON_IDLE_G_STATES[d]);
        self.sprite_slot_view_mut(k)
            .set_graphics(GANON_IDLE_GRAPHICS[d]);
    }

    pub(super) fn ganon_select_warp_location(&mut self, k: usize, a: u8) {
        let rnd = self.get_random_number();
        // `GetRandomNumber() & 3 | sprite_subtype[k] << 2` — note C precedence:
        // `&` binds tighter than `|`, so `(rnd & 3) | (subtype << 2)`.
        let idx = ((rnd & 3) | (self.sprite_slot_view(k).subtype() << 2)) as usize;
        let j = GANON_WARP_SUBTYPES[idx & 0x1f];
        self.sprite_slot_view_mut(k).set_subtype(j);
        let ju = j as usize;
        self.swamola_target_mut(0)
            .set_x_low(GANON_WARP_TARGET_X_LOW[ju]);
        self.swamola_target_mut(0)
            .set_y_low(GANON_WARP_TARGET_Y_LOW[ju]);
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.set_ai_state(a);
        sprite.set_x_velocity(0);
        sprite.set_y_velocity(0);
        sprite.set_delay_main(48);
        self.sprite_sfx_queue_sfx3_with_pan(k, 0x28);
    }

    pub(super) fn ganon_shake_head(&mut self, k: usize) {
        let idx = (self.sprite_slot_view(k).delay_main() >> 3) as usize;
        // The C array is 18 entries; sprite_delay_main >> 3 in the
        // boss-fight path is always within bounds (delay <= 127 -> idx <= 15
        // before the death cases). Guard defensively at 18 to mirror C
        // out-of-bounds memory access by clamping (no panic, no UB).
        self.sprite_slot_view_mut(k)
            .set_head_direction(GANON_SHAKE_HEAD_DIRECTIONS[idx % 18]);
    }

    pub(super) fn ganon_draw(&mut self, k: usize) {
        let g = self.sprite_slot_view(k).graphics();
        if sign8(g)
            || (self.sprite_slot_view(k).ai_state() != 19
                && self.sprite_slot_view(k).delay_aux4() == 0
                && self.game_state.dungeon.torch.ganon_torch_count() == 0)
        {
            let _ = self.sprite_prep_oam_coord_or_double_ret(k);
            return;
        }

        self.trident_draw(k);

        let Some(info) = self.sprite_prep_oam_coord_or_double_ret(k) else {
            return;
        };

        self.ganon_draw_emit_body_oam_for_ganon(k, info);
        self.ganon_draw_patch_head_oam_for_ganon(k);
        if self.game_state.frame.submodule != 0 {
            self.sprite_correct_oam_entries(k, 9, 0xff);
        }

        if self.sprite_slot_view(k).g() == 9 {
            self.oam_state_mut().set_current_pointer(0x828);
            self.oam_state_mut().set_current_extended_pointer(0xa2a);
            self.ganon_draw_emit_g9_overlay_for_ganon(k);
        }

        let z = (self.sprite_slot_view(k).z() as u16).wrapping_sub(1);
        let frame: u16 = if (z >> 11) > 4 { 4 } else { z >> 11 };
        let cy = self.game_state.sprites.workspace.current_sprite_y();
        self.sprite_workspace_mut()
            .set_current_sprite_y(cy.wrapping_add(z));
        self.oam_state_mut().set_current_pointer(0x9f4);
        self.oam_state_mut().set_current_extended_pointer(0xa9d);
        let bak = self.sprite_slot_view(k).oam_flags();
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.set_oam_flags(0);
        sprite.set_object_priority(48);
        self.sprite_draw_large_shadow_for_ganon(k, frame as usize);
        self.sprite_slot_view_mut(k).set_oam_flags(bak);
        self.sprite_get16_bit_coords(k);
    }

    // -----------------------------------------------------------------
    // Local helpers (each named with `_for_ganon` suffix to keep this split
    // module's adaptation points explicit).
    // -----------------------------------------------------------------

    // Ganon_ExtinguishTorch_adjust_translucency / Ganon_ExtinguishTorch:
    // the original calls the dungeon's Dungeon_ExtinguishTorch.
    fn ganon_extinguish_torch_adjust_translucency_for_ganon(&mut self) {
        self.palette_assert_translucency_swap();
        self.dungeon_torch_mut().set_target(NativeTile::torch(0));
        self.dungeon_extinguish_torch();
    }

    fn ganon_extinguish_torch_for_ganon(&mut self) {
        self.dungeon_torch_mut().set_target(NativeTile::torch(1));
        self.dungeon_extinguish_torch();
    }

    fn ganon_draw_emit_body_oam_for_ganon(&mut self, k: usize, info: (u16, u16, u8)) {
        let (info_x, info_y, info_flags) = info;
        let mut oam = self.game_state.oam.current_pointer_usize() + 5 * 4;
        let g = self.sprite_slot_view(k).graphics() as usize;
        for i in 0..12 {
            let j = g * 12 + i;
            let flags_mask = if (info_flags & 0x0f) >= 5 { 0xf0 } else { 0xff };
            let flags = info_flags | (GANON_DRAW_FLAGS[j] & flags_mask);
            let x = info_x.wrapping_add_signed(i16::from(GANON_DRAW_X_OFFSETS[j])) as u8;
            let y = info_y.wrapping_add_signed(i16::from(GANON_DRAW_Y_OFFSETS[j])) as u8;
            self.set_oam_plain_at(oam, x, y, GANON_DRAW_CHARS[j], flags, 2);
            oam += 4;
        }
    }

    fn ganon_draw_patch_head_oam_for_ganon(&mut self, k: usize) {
        let g = self.sprite_slot_view(k).graphics() as usize;
        let offs = GANON_DRAW_OAM_START_OFFSETS[g];
        if offs == 15 {
            return;
        }
        let oam = self.game_state.oam.current_pointer_usize() + (5 + usize::from(offs)) * 4;
        let j = usize::from(self.sprite_slot_view(k).head_direction()) * 2
            + if self.sprite_slot_view(k).direction() != 0 {
                6
            } else {
                0
            };
        self.oam_state_mut()
            .set_entry_char(oam, GANON_DRAW_PATCH_CHARS[j]);
        self.oam_state_mut()
            .merge_entry_flags(oam, 0x3f, GANON_DRAW_PATCH_FLAGS[j]);
        self.oam_state_mut()
            .set_entry_char(oam + 4, GANON_DRAW_PATCH_CHARS[j + 1]);
        self.oam_state_mut()
            .merge_entry_flags(oam + 4, 0x3f, GANON_DRAW_PATCH_FLAGS[j + 1]);
    }

    fn ganon_draw_emit_g9_overlay_for_ganon(&mut self, k: usize) {
        self.sprite_draw_multiple(k, GanonPose::Cape.frame());
    }

    fn sprite_draw_large_shadow_for_ganon(&mut self, k: usize, frame: usize) {
        self.sprite_draw_multiple(k, GANON_LARGE_SHADOW_DRAW_FRAMES[frame]);
    }
}

#[cfg(test)]
#[path = "sprite_main_ganon_tests.rs"]
mod tests;
