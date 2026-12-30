//! Ported Trinexx / Vitreous / YellowStalfos boss handlers from sprite_main.c.
//!
//! Each method preserves a 1:1 mapping to the C source. The original
//! C body is reproduced as a comment block immediately above each port
//! so a reviewer can verify behavior line-by-line.
//!
//! Helpers that reach into the broader OAM/collision pipelines
//! (`Sprite_DrawSingleLarge`, `Sprite_MoveXYZ`,
//! `Sprite_CheckTileCollision`, `Sprite_CheckDamageToAndFromLink`,
//! `Sprite_CheckDamageFromLink`, `Sprite_Get16BitCoords`,
//! `Sprite_InitializedSegmented`, `SpritePrep_LoadProperties`,
//! `Sprite_SpawnDynamically(Ex)`, `Sprite_SpawnLightning`, and
//! `Sprite_TrinexxD_Draw`) are adapted with the `_for_small_bosses` suffix
//! so the data-state side of the handlers stays exercisable while the rest
//! of the C surface comes online.

use super::sprite::PrepOamCoordsRet;
use super::sprite_main_draw::trinexx_head_sin;
use super::*;
use crate::types::sign8;
use crate::zelda_rtl::sprite::{large_sprite, small_sprite, DrawMultipleData};

// `Sprite_DelayAux3` is shared scratch (variables.h:0xee0).
// Shared scratch used by small-boss draw/update routines.
const SMALL_BOSS_SHARED_WORK_A: usize = 0x0fb6;
// `overlord_x_hi` (variables.h:0xb10).
// kSprite_TrinexxD_Gfx3 / Gfx — angle-to-graphic tables (sprite_main.c:16035-16038).
const TRINEXX_FINAL_PHASE_ANGLE_GRAPHICS: [u8; 8] = [6, 7, 0, 1, 2, 3, 4, 5];
const TRINEXX_FINAL_PHASE_ALT_GRAPHICS: [u8; 8] = [7, 7, 1, 1, 3, 3, 5, 5];
const TRINEXX_BODY_HISTORY_OFFSETS: [u8; 24] = [
    8, 0x0c, 0x10, 0x18, 0x20, 0x28, 0x30, 0x34, 0x38, 0x3c, 0x40, 0x44, 0x48, 0x4c, 0x50, 0x54,
    0x58, 0x5c, 0x60, 0x64, 0x68, 0x6c, 0x70, 0x74,
];
const TRINEXX_BODY_SEGMENT_GRAPHICS: [u8; 24] = [
    2, 2, 2, 3, 3, 3, 2, 2, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
const TRINEXX_BODY_OAM_OFFSETS: [u16; 24] = [
    0x10, 4, 4, 4, 0x10, 0x10, 0x10, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4,
];
const TRINEXX_FINAL_PHASE_X_VELOCITIES: [i8; 4] = [0, -31, 0, 31];
const TRINEXX_FINAL_PHASE_Y_VELOCITIES: [i8; 4] = [31, 0, -31, 0];
const TRINEXX_SIDE_HEAD_X_OFFSETS: [i8; 2] = [-14, 13];
pub(crate) const TRINEXX_SIDE_HEAD_X_TARGETS: [u8; 45] = [
    0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x58, 0x64, 0x6a, 0x6f, 0x74, 0x7a, 0x7e,
    0x80, 0x80, 0x39, 0x48, 0x52, 0x5c, 0x65, 0x73, 0x77, 0x7a, 0x80, 0x1e, 0x24, 0x29, 0x2e, 0x34,
    0x3a, 0x44, 0x4d, 0x80, 0x0a, 0x11, 0x17, 0x1c, 0x22, 0x2a, 0x36, 0x3a, 0x80,
];
pub(crate) const TRINEXX_SIDE_HEAD_Y_TARGETS: [u8; 45] = [
    0x30, 0x28, 0x23, 0x1e, 0x19, 0x13, 0x0c, 6, 0, 0x2f, 0x26, 0x21, 0x1d, 0x18, 0x12, 0x0c, 6, 0,
    0x2f, 0x27, 0x22, 0x1d, 0x18, 0x12, 0x0c, 6, 0, 0x2f, 0x27, 0x22, 0x1d, 0x18, 0x12, 0x0c, 6, 0,
    0x48, 0x3a, 0x32, 0x29, 0x22, 0x19, 0x10, 7, 0,
];
const TRINEXX_HEAD_SPARKLE_FRAME_MASKS: [u8; 8] = [1, 1, 3, 3, 7, 0x0f, 0x1f, 0x1f];
const TRINEXX_HEAD_FRONT_PART_X_OFFSETS: [i8; 5] = [-8, 8, -8, 8, 0];
const TRINEXX_HEAD_FRONT_PART_Y_OFFSETS: [i8; 5] = [-8, -8, 8, 8, 2];
const TRINEXX_HEAD_FRONT_PART_CHARS: [u8; 5] = [4, 4, 0x24, 0x24, 0x0a];
const TRINEXX_HEAD_FRONT_PART_FLAGS: [u8; 5] = [0x40, 0, 0x40, 0, 0];

// kVitreous_Animate_Gfx (sprite_main.c:18532).
const VITREOUS_SIDE_GRAPHICS_BY_LINK_SIDE: [i8; 2] = [2, 1];

// kVitreous_WhichToActivate (sprite_main.c:18542).
const VITREOUS_MINION_ACTIVATION_SLOTS: [u8; 16] =
    [5, 6, 7, 8, 9, 10, 11, 12, 13, 5, 6, 7, 8, 9, 10, 11];

// kVitreous_SpawnSmallerEyes_X/Y/Gfx (sprite_main.c:18157-18159).
const VITREOUS_SMALL_EYE_X_OFFSETS: [i8; 13] =
    [8, 22, -8, -22, 0, 14, 19, 33, 26, -14, -19, -33, -26];
const VITREOUS_SMALL_EYE_Y_OFFSETS: [i8; 13] =
    [-8, -12, -8, -12, 0, -20, -1, -12, -24, -20, -1, -12, -24];
const VITREOUS_SMALL_EYE_GRAPHICS: [u8; 13] = [1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0];

// kVitreous_Dmd (sprite_main.c:18572) — 24 entries used by Vitreous_Draw.
sprite_frames! {
    const VITREOUS_DRAW_FRAMES: [[DrawMultipleData; 4]; 6] = VitreousPose {
        EyeCenter => [
            large_sprite(-8, -8, 0xc0).toggle_bank(),
            large_sprite(8, -8, 0xc0).toggle_bank().flip_x(),
            large_sprite(-8, 8, 0xe0).toggle_bank(),
            large_sprite(8, 8, 0xe0).toggle_bank().flip_x(),
        ],
        EyeRight => [
            large_sprite(-8, -8, 0xc8).toggle_bank(),
            large_sprite(8, -8, 0xca).toggle_bank(),
            large_sprite(-8, 8, 0xe8).toggle_bank(),
            large_sprite(8, 8, 0xea).toggle_bank(),
        ],
        EyeClouded => [
            large_sprite(-8, -8, 0xca).toggle_bank().flip_x(),
            large_sprite(8, -8, 0xc8).toggle_bank().flip_x(),
            large_sprite(-8, 8, 0xea).toggle_bank().flip_x(),
            large_sprite(8, 8, 0xe8).toggle_bank().flip_x(),
        ],
        EyeLeft => [
            large_sprite(-8, -8, 0xc2).toggle_bank(),
            large_sprite(8, -8, 0xc2).toggle_bank().flip_x(),
            large_sprite(-8, 8, 0xe2).toggle_bank(),
            large_sprite(8, 8, 0xe2).toggle_bank().flip_x(),
        ],
        EyeSmall => [
            large_sprite(-8, -8, 0xc4).toggle_bank(),
            large_sprite(8, -8, 0xc4).toggle_bank().flip_x(),
            large_sprite(-8, 8, 0xe4).toggle_bank(),
            large_sprite(8, 8, 0xe4).toggle_bank().flip_x(),
        ],
        EyeDark => [
            large_sprite(-7, -7, 0xc4).toggle_bank(),
            large_sprite(7, -7, 0xc4).toggle_bank().flip_x(),
            large_sprite(-7, 7, 0xe4).toggle_bank(),
            large_sprite(7, 7, 0xe4).toggle_bank().flip_x(),
        ],
    };
}
const LIGHTNING_GRAPHICS_BY_PHASE: [u8; 8] = [0, 1, 2, 3, 0, 1, 2, 3];
const LIGHTNING_OAM_FLAGS_BY_PHASE: [u8; 8] = [0, 0, 0, 0, 0x40, 0x40, 0x40, 0x40];
const LIGHTNING_RANDOM_X_OFFSETS: [i8; 64] = [
    -15, 0, 0, -15, 0, -15, -15, 0, -15, 0, 0, -15, 0, -15, -15, 0, 0, 15, 15, 0, 15, 0, 0, 15, 0,
    15, 15, 0, 15, 0, 0, 15, 0, 15, 15, 0, 15, 0, 0, 15, 0, 15, 15, 0, 15, 0, 0, 15, -15, 0, 0,
    -15, 0, -15, -15, 0, -15, 0, 0, -15, 0, -15, -15, 0,
];
const AGAHNIM_LIGHTNING_X_OFFSETS: [i8; 8] = [-8, 8, 8, -8, 8, -8, -8, 8];

// kYellowStalfos_Gfx2 / Head_Char / Head_Flags / Dmd (sprite_main.c:22903, 22956-22957, 22921).
// `LDA $C4F7,y` indexes with the raw 8-bit sprite_D. The table proper is
// the first four bytes; a falling stalfos spawned with the vanilla
// uninitialized-D bug reads on into the ROM code that follows it (graphics
// 0xB0 from D=0x24 at route frame 91107), so the whole reachable range is
// kept: the 256 bytes of $9E:C4F7.
const YELLOW_STALFOS_IDLE_GRAPHICS_BY_DIRECTION: [u8; 256] = [
    0x06, 0x03, 0x01, 0x01, 0x9e, 0xa0, 0x0b, 0x20, 0x67, 0xc2, 0xbd, 0xf0, 0x0d, 0xd0, 0x03, 0xfe,
    0x80, 0x0d, 0xbc, 0xe0, 0x0d, 0xb9, 0xf7, 0xc4, 0x9d, 0xc0, 0x0d, 0x4c, 0x4e, 0xc4, 0x9e, 0xc0,
    0x0d, 0xa9, 0x02, 0x9d, 0xb0, 0x0e, 0xbd, 0x70, 0x0f, 0x48, 0x20, 0x62, 0xff, 0xbd, 0x80, 0x0f,
    0xc9, 0x40, 0x10, 0x05, 0x1a, 0x1a, 0x9d, 0x80, 0x0f, 0x68, 0x5d, 0x70, 0x0f, 0x10, 0x08, 0xbd,
    0x70, 0x0f, 0x30, 0x03, 0x9e, 0xd0, 0x0d, 0x60, 0x01, 0x01, 0x01, 0x09, 0x0a, 0x0a, 0x0a, 0x0a,
    0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x09, 0x0a, 0x0a, 0x0a, 0x07, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x07, 0x9e, 0xa0, 0x0b, 0x22, 0xaa, 0xf2, 0x06, 0xbd,
    0xf0, 0x0d, 0xd0, 0x03, 0xde, 0x80, 0x0d, 0x4a, 0x4a, 0x4a, 0x4a, 0xa8, 0xb9, 0x3f, 0xc5, 0x9d,
    0xc0, 0x0d, 0xb9, 0x4f, 0xc5, 0x9d, 0xb0, 0x0d, 0x60, 0xa9, 0x02, 0x22, 0x5d, 0xf6, 0x1d, 0x30,
    0x1c, 0x22, 0x64, 0xae, 0x09, 0xa9, 0x0d, 0x99, 0x70, 0x0f, 0xda, 0xbb, 0xa9, 0x10, 0x22, 0x12,
    0xea, 0x06, 0xfa, 0xa9, 0xff, 0x99, 0xf0, 0x0d, 0xa9, 0x20, 0x99, 0x00, 0x0e, 0x60, 0x00, 0x00,
    0x00, 0x00, 0x0a, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x0a, 0x00, 0x00, 0x02, 0x00, 0x00,
    0x00, 0x00, 0x0c, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x0c, 0x00, 0x00, 0x02, 0x00, 0x00,
    0x00, 0x00, 0x2c, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x2c, 0x00, 0x00, 0x02, 0x05, 0x00,
    0x05, 0x00, 0x2e, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x24, 0x00, 0x00, 0x02, 0x04, 0x00,
    0x01, 0x00, 0x3e, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x24, 0x00, 0x00, 0x02, 0x00, 0x00,
];
const YELLOW_STALFOS_OBJECT_PRIORITY_BY_STATE: [u8; 6] = [0x30, 0, 0, 0, 0x30, 0];
const YELLOW_STALFOS_THROW_GRAPHICS: [u8; 32] = [
    8, 5, 1, 1, 8, 5, 1, 1, 8, 5, 1, 1, 7, 4, 2, 2, 7, 4, 2, 2, 7, 4, 2, 2, 7, 4, 2, 2, 7, 4, 2, 2,
];
const YELLOW_STALFOS_THROW_HEAD_X_OFFSETS: [i8; 32] = [
    -0x80, -0x80, -0x80, -0x80, -0x80, -0x80, -0x80, -0x80, -0x80, -0x80, -0x80, -0x80, 0, 0, 0, 0,
    0, 0, 0, 0, -1, 0, 1, 0, -1, 0, 1, 0, 0, 0, 0, 0,
];
const YELLOW_STALFOS_THROW_HEAD_Y_OFFSETS: [u8; 32] = [
    13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 12, 11, 10, 10, 10, 10, 10,
    10, 10, 10, 10, 10, 10, 10, 10,
];
const YELLOW_STALFOS_NEUTRALIZED_GRAPHICS: [u8; 16] =
    [1, 1, 1, 9, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 9];
const YELLOW_STALFOS_NEUTRALIZED_HEAD_Y_OFFSETS: [u8; 16] =
    [10, 10, 10, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 7];
const YELLOW_STALFOS_HEAD_CHARS: [u8; 4] = [2, 2, 0, 4];
const YELLOW_STALFOS_HEAD_FLAGS: [u8; 4] = [0x40, 0, 0, 0];
sprite_frames! {
    const YELLOW_STALFOS_DRAW_FRAMES: [[DrawMultipleData; 2]; 11] = YellowStalfosPose {
        FrontA => [large_sprite(0, 0, 0x0a), large_sprite(0, 0, 0x0a)],
        FrontB => [large_sprite(0, 0, 0x0c), large_sprite(0, 0, 0x0c)],
        BackA => [large_sprite(0, 0, 0x2c), large_sprite(0, 0, 0x2c)],
        BackB => [small_sprite(5, 5, 0x2e), large_sprite(0, 0, 0x24)],
        LeftA => [small_sprite(4, 1, 0x3e), large_sprite(0, 0, 0x24)],
        LeftB => [large_sprite(0, 0, 0x0e), large_sprite(0, 0, 0x0e)],
        RightA => [small_sprite(3, 5, 0x2e).flip_x(), large_sprite(0, 0, 0x24).flip_x()],
        RightB => [small_sprite(4, 1, 0x3e).flip_x(), large_sprite(0, 0, 0x24).flip_x()],
        Unknown8 => [large_sprite(0, 0, 0x0e).flip_x(), large_sprite(0, 0, 0x0e).flip_x()],
        CrouchA => [large_sprite(0, 0, 0x2a), large_sprite(0, 0, 0x2a)],
        CrouchB => [large_sprite(0, 0, 0x2a), large_sprite(0, 0, 0x2a)],
    };
}

// Sprite_DrawMultiple records for the graphics values only the
// past-the-table reads above produce: `$C5A5 + graphics * 16` in bank $9E
// runs on into the ROM bytes after kYellowStalfos_Dmd's 22 records.
const YELLOW_STALFOS_DRAW_RECORDS_PAST_TABLE: [(u8, [[u8; 8]; 2]); 62] = [
    (0x0b, [[0xa9, 0x00, 0xeb, 0xbd, 0xc0, 0x0d, 0xc2, 0x20], [0x0a, 0x0a, 0x0a, 0x0a, 0x69, 0xa5, 0xc5, 0x85]]),
    (0x0c, [[0x08, 0xa5, 0x90, 0x18, 0x69, 0x04, 0x00, 0x85], [0x90, 0xe6, 0x92, 0xe2, 0x20, 0xa9, 0x02, 0x20]]),
    (0x0d, [[0xf0, 0x87, 0xc2, 0x20, 0xa5, 0x90, 0x38, 0xe9], [0x04, 0x00, 0x85, 0x90, 0xc6, 0x92, 0xe2, 0x20]]),
    (0x0e, [[0xbd, 0x00, 0x0f, 0xd0, 0x07, 0x20, 0x9a, 0xc6], [0x22, 0x54, 0xdc, 0x06, 0x60, 0x02, 0x02, 0x00]]),
    (0x0f, [[0x04, 0x40, 0x00, 0x00, 0x00, 0xbd, 0xc0, 0x0d], [0xc9, 0x0a, 0xf0, 0x5e, 0xbd, 0xa0, 0x0d, 0x64]]),
    (0x10, [[0x0d, 0xc9, 0x80, 0xf0, 0x55, 0x85, 0x0c, 0xc9], [0x00, 0x10, 0x02, 0xc6, 0x0d, 0xbd, 0xb0, 0x0d]]),
    (0x12, [[0x65, 0x0c, 0x91, 0x90, 0x29, 0x00, 0x01, 0x85], [0x0e, 0xa5, 0x02, 0x38, 0xe5, 0x0a, 0xc8, 0x91]]),
    (0x1a, [[0xf0, 0xfb, 0xfb, 0x00, 0x10, 0x0d, 0x0d, 0x00], [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]]),
    (0x1c, [[0x03, 0x03, 0x03, 0x00, 0x02, 0x02, 0x02, 0x00], [0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00]]),
    (0x1d, [[0x03, 0x03, 0x03, 0x00, 0x02, 0x02, 0x02, 0x00], [0x00, 0x00, 0x00, 0x00, 0x08, 0x06, 0x00, 0x03]]),
    (0x20, [[0xf5, 0x1d, 0x20, 0x78, 0xfe, 0x20, 0x9b, 0xfe], [0xbd, 0x00, 0x0e, 0xf0, 0x08, 0xc9, 0x08, 0xd0]]),
    (0x22, [[0xf0, 0x29, 0x0f, 0xf0, 0xc7, 0xc0, 0x84, 0xd0], [0x02, 0x09, 0x10, 0xa8, 0xb9, 0x61, 0xc7, 0x9d]]),
    (0x24, [[0x0e, 0xd0, 0x03, 0x20, 0x21, 0xff, 0x20, 0x67], [0xc2, 0x20, 0x2e, 0x8b, 0xfe, 0x80, 0x0e, 0xbd]]),
    (0x2c, [[0x80, 0xa0, 0x80, 0xbd, 0xf0, 0x0d, 0xd0, 0x1d], [0x20, 0x69, 0xfe, 0xa5, 0x0e, 0x18, 0x69, 0x30]]),
    (0x2e, [[0xa9, 0x3f, 0x9d, 0xf0, 0x0d, 0x60, 0x02, 0x02], [0x02, 0x02, 0x01, 0x01, 0x00, 0x00, 0xbd, 0xf0]]),
    (0x30, [[0x0d, 0x29, 0x03, 0xa8, 0xb9, 0x64, 0xc8, 0x9d], [0xf0, 0x0d, 0x60, 0x4a, 0x4a, 0x4a, 0xa8, 0xb9]]),
    (0x3e, [[0x00, 0x02, 0x04, 0x00, 0x04, 0x00, 0x9c, 0x40], [0x00, 0x02, 0xfc, 0xff, 0xfc, 0xff, 0x8c, 0x00]]),
    (0x3f, [[0x00, 0x02, 0x04, 0x00, 0xfc, 0xff, 0x8c, 0x40], [0x00, 0x02, 0xfc, 0xff, 0x04, 0x00, 0x9c, 0x00]]),
    (0x40, [[0x00, 0x02, 0x04, 0x00, 0x04, 0x00, 0x9c, 0x40], [0x00, 0x02, 0xfc, 0xff, 0xfd, 0xff, 0x8c, 0x00]]),
    (0x48, [[0x00, 0x02, 0x00, 0x00, 0x04, 0x00, 0xa8, 0x00], [0x00, 0x02, 0x00, 0x00, 0xfc, 0xff, 0xaa, 0x40]]),
    (0x4a, [[0x00, 0x02, 0x00, 0x00, 0x04, 0x00, 0xa6, 0x40], [0x00, 0x02, 0x00, 0x00, 0xfd, 0xff, 0xaa, 0x40]]),
    (0x4c, [[0x00, 0x02, 0x00, 0x00, 0x04, 0x00, 0xa8, 0x40], [0x00, 0x02, 0xfc, 0xff, 0xfc, 0xff, 0x8e, 0x00]]),
    (0x4e, [[0x00, 0x02, 0x04, 0x00, 0x04, 0x00, 0x9e, 0x40], [0x00, 0x02, 0xfc, 0xff, 0xfd, 0xff, 0x8e, 0x00]]),
    (0x4f, [[0x00, 0x02, 0x0c, 0x00, 0xfd, 0xff, 0x8e, 0x40], [0x00, 0x00, 0xfc, 0xff, 0x0d, 0x00, 0xbd, 0x00]]),
    (0x5d, [[0x0d, 0xbf, 0x03, 0xcb, 0x1e, 0x99, 0x90, 0x0d], [0xbf, 0x09, 0xcb, 0x1e, 0x99, 0xa0, 0x0d, 0xfa]]),
    (0x60, [[0x50, 0x0d, 0x18, 0x79, 0x93, 0xcb, 0x9d, 0x50], [0x0d, 0xd9, 0x95, 0xcb, 0xd0, 0x03, 0xfe, 0x90]]),
    (0x62, [[0x0d, 0xd9, 0x95, 0xcb, 0xd0, 0x03, 0xfe, 0xa0], [0x0d, 0x20, 0x21, 0xff, 0xbd, 0x50, 0x0d, 0xf0]]),
    (0x64, [[0x0e, 0xa9, 0x10, 0xbc, 0x50, 0x0d, 0x10, 0x02], [0xa9, 0xf0, 0x9d, 0x50, 0x0d, 0xa9, 0x10, 0xbc]]),
    (0x67, [[0x03, 0x9e, 0x80, 0x0d, 0x20, 0x9b, 0xfe, 0x20], [0x67, 0xc2, 0xbd, 0x70, 0x0e, 0xd0, 0x03, 0x20]]),
    (0x68, [[0x21, 0xff, 0x20, 0x2e, 0x8b, 0xfe, 0x80, 0x0e], [0xbd, 0x80, 0x0e, 0x4a, 0x4a, 0x4a, 0x29, 0x02]]),
    (0x70, [[0xbd, 0x80, 0x0e, 0x4a, 0x4a, 0x4a, 0x29, 0x01], [0x9d, 0xc0, 0x0d, 0x60, 0xbc, 0xe0, 0x0d, 0xbd]]),
    (0x80, [[0x00, 0xfa, 0xa9, 0x00, 0x8f, 0xcc, 0xf3, 0x7e], [0x9c, 0x28, 0x04, 0xc2, 0x20, 0xa5, 0x22, 0x38]]),
    (0x99, [[0xe2, 0x05, 0xfe, 0x80, 0x0d, 0x60, 0x64, 0x1d], [0xda, 0x22, 0x45, 0xf9, 0x00, 0xfa, 0x9e, 0xd0]]),
    (0x9d, [[0x0d, 0xfe, 0x80, 0x0d, 0xb9, 0x86, 0xcf, 0x9d], [0x50, 0x0d, 0xb9, 0x8e, 0xcf, 0x9d, 0x40, 0x0d]]),
    (0x9e, [[0x60, 0x20, 0xe0, 0x00, 0x00, 0xf0, 0x10, 0x00], [0x00, 0x00, 0x00, 0x20, 0xe0, 0x00, 0x00, 0xf0]]),
    (0xa0, [[0x0d, 0xd0, 0x08, 0xfe, 0x80, 0x0d, 0xa9, 0x60], [0x9d, 0xf0, 0x0d, 0x20, 0x21, 0xff, 0x60, 0xbd]]),
    (0xa8, [[0x0e, 0x38, 0xe9, 0x7e, 0xa8, 0xad, 0x0c, 0x04], [0xc9, 0x12, 0xd0, 0x02, 0xc8, 0xc8, 0xbd, 0x90]]),
    (0xa9, [[0x0d, 0x18, 0x79, 0x12, 0xd0, 0x9d, 0x90, 0x0d], [0xbd, 0xa0, 0x0d, 0x79, 0x16, 0xd0, 0x29, 0x01]]),
    (0xaa, [[0x9d, 0xa0, 0x0d, 0x60, 0x20, 0x84, 0xff, 0xa5], [0x05, 0x8d, 0xb6, 0x0f, 0xa5, 0x00, 0x8d, 0xa8]]),
    (0xae, [[0x00, 0x29, 0xff, 0x00, 0x0a, 0xaa, 0xbf, 0x00], [0xe8, 0x04, 0x85, 0x04, 0xa5, 0x02, 0x29, 0xff]]),
    (0xb0, [[0x42, 0xa5, 0x0f, 0xa4, 0x05, 0xd0, 0x0e, 0x8d], [0x03, 0x42, 0x20, 0x85, 0x8a, 0x0e, 0x16, 0x42]]),
    (0xb9, [[0x1a, 0x18, 0x6d, 0xa8, 0x0f, 0x91, 0x90, 0xa5], [0x0f, 0x8d, 0x02, 0x42, 0xbd, 0xca, 0xd1, 0x8d]]),
    (0xbb, [[0x18, 0x6d, 0xa9, 0x0f, 0xc8, 0x91, 0x90, 0xa9], [0x28, 0xc8, 0x91, 0x90, 0xa5, 0x0d, 0xc8, 0x91]]),
    (0xbc, [[0x90, 0x5a, 0x98, 0x4a, 0x4a, 0xa8, 0xa9, 0x02], [0x91, 0x92, 0x7a, 0xc8, 0xca, 0x10, 0xa9, 0xfa]]),
    (0xbd, [[0xa0, 0xff, 0xa9, 0x03, 0x22, 0xb4, 0xfe, 0x06], [0x8a, 0x45, 0x1a, 0x29, 0x03, 0x05, 0x11, 0x0d]]),
    (0xc0, [[0x1b, 0xc8, 0xb1, 0x90, 0x88, 0xc9, 0xf0, 0xb0], [0x13, 0x18, 0x65, 0xe8, 0x38, 0xe5, 0x20, 0x18]]),
    (0xc2, [[0xc0, 0x10, 0x90, 0xc2, 0x60, 0x40, 0x80, 0xc0], [0x00, 0x40, 0x80, 0xc0, 0x22, 0xf0, 0xdb, 0x06]]),
    (0xc4, [[0x29, 0x3f, 0x19, 0xcd, 0xd1, 0x9d, 0x50, 0x0f], [0xbd, 0x90, 0x0d, 0xf0, 0x14, 0xbd, 0xf0, 0x0d]]),
    (0xc5, [[0x9d, 0xa0, 0x0b, 0xd0, 0x03, 0x9e, 0xd0, 0x0d], [0x60, 0x18, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x18]]),
    (0xc9, [[0x9d, 0x40, 0x0d, 0x60, 0x8a, 0x45, 0x1a, 0x29], [0x07, 0xd0, 0x4c, 0xda, 0x9b, 0xa2, 0x1d, 0xbf]]),
    (0xd0, [[0x50, 0x0f, 0xb9, 0x95, 0xd2, 0x9d, 0xc0, 0x0d], [0x22, 0xf0, 0xdb, 0x06, 0x20, 0x78, 0xfe, 0x20]]),
    (0xda, [[0xe0, 0x0d, 0x20, 0x78, 0xfe, 0x20, 0x9b, 0xfe], [0xa9, 0x01, 0x9d, 0xa0, 0x0b, 0xbd, 0x80, 0x0d]]),
    (0xde, [[0xf0, 0x0d, 0xc9, 0x10, 0xb0, 0x12, 0xa9, 0x7f], [0x85, 0x9a, 0xa9, 0x06, 0x85, 0x1c, 0xa9, 0x10]]),
    (0xe0, [[0x80, 0x0f, 0xc9, 0xff, 0xf0, 0x06, 0x18, 0x69], [0x01, 0x9d, 0x80, 0x0f, 0xbd, 0x90, 0x0f, 0x18]]),
    (0xea, [[0x20, 0xa9, 0x20, 0x22, 0x22, 0xea, 0x06, 0xa5], [0x00, 0x9d, 0x40, 0x0d, 0xa5, 0x01, 0x9d, 0x50]]),
    (0xf0, [[0x0f, 0x60, 0x09, 0x0b, 0xbd, 0xf0, 0x0d, 0xd0], [0x03, 0x4c, 0x09, 0xd5, 0xc9, 0x40, 0xd0, 0x34]]),
    (0xf2, [[0xf6, 0x1d, 0x22, 0x64, 0xae, 0x09, 0xb9, 0xa6], [0xd4, 0x99, 0x60, 0x0e, 0x29, 0x0f, 0x99, 0x50]]),
    (0xf6, [[0x22, 0x8e, 0xfa, 0x05, 0xa9, 0x03, 0x9d, 0x80], [0x0d, 0xa9, 0x20, 0x9d, 0xf0, 0x0d, 0x60, 0xa9]]),
    (0xf7, [[0x02, 0x9d, 0x80, 0x0d, 0xa9, 0x27, 0x9d, 0xf0], [0x0d, 0x60, 0x0c, 0x0d, 0x0e, 0x0f, 0x10, 0x9c]]),
    (0xfa, [[0x00, 0x00, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01], [0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]]),
    (0xfe, [[0x22, 0xca, 0xec, 0x00, 0xfa, 0x80, 0x09, 0x8a], [0xd0, 0x06, 0x20, 0x67, 0xc2, 0x9e, 0xa0, 0x0b]]),
    (0xff, [[0xbd, 0xf0, 0x0d, 0xd0, 0x09, 0xfe, 0x80, 0x0d], [0xa9, 0x27, 0x9d, 0xf0, 0x0d, 0x60, 0xc9, 0x80]]),
];

const TRINEXX_DEATH_EXPLOSION_X_OFFSETS: [i8; 8] = [0, 8, 16, 24, -24, -16, -8, 0];
const TRINEXX_DEATH_EXPLOSION_Y_OFFSETS: [i8; 8] = [0, 8, 16, 24, -24, -16, -8, 0];
const TRINEXX_FIRE_HEAD_INTRO_X: [u8; 4] = [0x60, 0x78, 0x78, 0x90];
const TRINEXX_ICE_HEAD_INTRO_X: [u8; 4] = [0x80, 0x70, 0x60, 0x80];
const VITREOUS_A_BY_RELEASE_COUNT: [u8; 10] =
    [0x20, 0x20, 0x20, 0x40, 0x60, 0x80, 0xa0, 0xc0, 0xe0, 0];
const VITREOUS_FINAL_EYE_X_VELOCITIES: [i8; 2] = [8, -8];
const VITREOUS_EYE_DRAW_X_DELTAS: [i8; 4] = [1, 0, -1, 0];
const VITREOUS_EYE_DRAW_Y_DELTAS: [i8; 4] = [0, 1, 0, -1];
const ICE_BALL_SPLIT_X_VELOCITIES: [i8; 8] = [0, 32, 0, -32, 24, 24, -24, -24];
const ICE_BALL_SPLIT_Y_VELOCITIES: [i8; 8] = [-32, 0, 32, 0, -24, 24, -24, 24];
const RED_BARI_SPLIT_X_OFFSETS: [i8; 2] = [0, 8];
const RED_BARI_SPLIT_X_VELOCITIES: [i8; 2] = [-32, 32];

impl ZeldaState {
    pub(super) fn trinexx_restore_xy(&mut self, k: usize) {
        {
            let value = self.sprite_slot_view(k).a();
            self.sprite_slot_view_mut(k).set_x_low(value);
        }
        let y = ((self.sprite_slot_view(k).g() as u16) << 8)
            .wrapping_add(self.sprite_slot_view(k).c() as u16)
            .wrapping_add(12);
        self.sprite_set_y(k, y);
    }

    pub(super) fn trinexx_cache_position(&mut self, k: usize) {
        {
            let value = self.sprite_slot_view(k).x_low();
            self.sprite_slot_view_mut(k).set_a(value);
        }
        {
            let value = self.sprite_slot_view(k).x_high();
            self.sprite_slot_view_mut(k).set_b(value);
        }
        {
            let value = self.sprite_slot_view(k).y_low();
            self.sprite_slot_view_mut(k).set_c(value);
        }
        {
            let value = self.sprite_slot_view(k).y_high();
            self.sprite_slot_view_mut(k).set_g(value);
        }
    }

    pub(super) fn sprite_trinexx_final_phase(&mut self, k: usize) {
        if self.trinexx_final_phase_prefix(k) {
            self.trinexx_final_phase_switch(k);
        }
    }

    /// `Sprite_Trinexx_FinalPhase` up to its AI-state switch. Returns `false`
    /// on the inactive and dying returns.
    fn trinexx_final_phase_prefix(&mut self, k: usize) -> bool {
        self.trinexx_final_phase_graphics(k);
        self.sprite_trinexx_d_draw(k);
        self.trinexx_final_phase_after_draw(k)
    }

    /// `Sprite_Trinexx_FinalPhase`'s leading graphics selection.
    fn trinexx_final_phase_graphics(&mut self, k: usize) {
        let x_vel = self.sprite_slot_view(k).x_velocity() as i8;
        let y_vel = self.sprite_slot_view(k).y_velocity() as i8;
        let j_init = self.sprite_convert_velocity_to_angle_for_small_bosses(x_vel, y_vel) >> 1;
        let gfx_idx = (j_init as usize) & 7;
        let gfx = TRINEXX_FINAL_PHASE_ANGLE_GRAPHICS[gfx_idx];
        let chose_alt = self.sprite_slot_view(k).delay_aux1() != 0;
        let graphics = if chose_alt {
            TRINEXX_FINAL_PHASE_ALT_GRAPHICS[gfx as usize]
        } else {
            gfx
        };
        self.sprite_slot_view_mut(k).set_graphics(graphics);
    }

    /// `Sprite_Trinexx_FinalPhase` after `Sprite_TrinexxD_Draw` up to its
    /// AI-state switch. Returns `false` on the inactive and dying returns.
    fn trinexx_final_phase_after_draw(&mut self, k: usize) -> bool {
        if self.sprite_return_if_inactive(k) {
            return false;
        }
        if (self.sprite_slot_view(k).ai_state() as i8).is_negative() {
            let t = self.sprite_slot_view(k).delay_main();
            self.sprite_slot_view_mut(k).set_hit_timer(t | 0xe0);
            if t == 0 {
                self.sprite_slot_view_mut(k).set_delay_main(12);
                if self.sprite_slot_view(k).anim_clock() == 0 {
                    self.sprite_slot_view_mut(k).set_hit_timer(255);
                    self.sprite_schedule_boss_for_death(k);
                } else {
                    self.sprite_slot_view_mut(k).decrement_anim_clock();
                    self.sprite_make_boss_explosion(k);
                }
            }
            return false;
        }
        if (self.game_state.frame.frame_counter & 7) == 0 {
            self.sprite_sfx_queue_sfx3_with_pan(k, 0x31);
        }

        self.sprite_slot_view_mut(k).increment_subtype2();
        let j = (self.sprite_slot_view(k).subtype2() & 0x7f) as usize;
        let x = self.sprite_get_x(k);
        let y = self.sprite_get_y(k);
        self.moldorm_history_mut(j).set_position(x, y);

        if self.sprite_slot_view(k).f() == 14 {
            self.sprite_slot_view_mut(k).set_f(8);
            if self.sprite_slot_view(k).ai_state() == 0 {
                self.sprite_slot_view_mut(k).set_ai_state(2);
            }
        }
        self.sprite_move_xy(k);
        self.sprite_check_damage_to_and_from_link(k);
        true
    }

    fn trinexx_final_phase_switch(&mut self, k: usize) {
        match self.sprite_slot_view(k).ai_state() {
            0 => {
                self.trinexx_final_phase_case0_until_tile_collision(k);
                let hit = self.sprite_check_tile_collision(k) != 0;
                self.trinexx_final_phase_case0_after_tile_collision(k, hit);
            }
            1 => {
                if (self.game_state.frame.frame_counter & 1) == 0 {
                    let pt = self.sprite_project_speed_towards_link(k, 31);
                    self.sprite_approach_target_speed(k, pt.x, pt.y);
                }
            }
            _ => {}
        }
    }

    fn trinexx_final_phase_case0_until_tile_collision(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).decrement_a();
        if self.sprite_slot_view(k).a() == 0 {
            self.sprite_slot_view_mut(k).set_ai_state(1);
            self.sprite_slot_view_mut(k).set_delay_main(192);
        }
        self.sprite_get16_bit_coords(k);
    }

    fn trinexx_final_phase_case0_after_tile_collision(&mut self, k: usize, hit: bool) {
        if hit {
            let direction = (self.sprite_slot_view(k).direction().wrapping_add(1)) & 3;
            self.sprite_slot_view_mut(k).set_direction(direction);
            self.sprite_slot_view_mut(k).set_delay_aux1(8);
        }
        let j2 = (self.sprite_slot_view(k).direction() & 3) as usize;
        self.sprite_slot_view_mut(k)
            .set_x_velocity(TRINEXX_FINAL_PHASE_X_VELOCITIES[j2] as u8);
        self.sprite_slot_view_mut(k)
            .set_y_velocity(TRINEXX_FINAL_PHASE_Y_VELOCITIES[j2] as u8);
    }

    pub(super) fn sprite_trinexx_check_damage_to_flashing_segment(&mut self, k: usize) {
        let old_x = self.sprite_get_x(k);
        let old_y = self.sprite_get_y(k);
        let cur_x = self.game_state.sprites.workspace.current_sprite_x();
        let cur_y = self.game_state.sprites.workspace.current_sprite_y();
        self.sprite_set_x(k, cur_x);
        self.sprite_set_y(k, cur_y);
        self.sprite_slot_view_mut(k).set_deflection_bits(0x80);
        self.sprite_slot_view_mut(k).set_flags3(0);
        self.sprite_check_damage_from_link(k);
        self.sprite_slot_view_mut(k).set_deflection_bits(0x84);
        self.sprite_slot_view_mut(k).set_flags3(0x40);
        self.sprite_set_x(k, old_x);
        self.sprite_set_y(k, old_y);
    }

    pub(super) fn sprite_trinexx_d_draw(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).or_object_priority_bits(0x30);
        let mut info = PrepOamCoordsRet::default();
        self.sprite_draw_trinexx_rock_head(k, &mut info);
        for i in 0..usize::from(self.sprite_slot_view(k).anim_clock()) {
            let j = (self
                .sprite_slot_view(k)
                .subtype2()
                .wrapping_sub(TRINEXX_BODY_HISTORY_OFFSETS[i])
                & 0x7f) as usize;
            let history = self.game_state.effects.sprite_histories.moldorm_history(j);
            let cur_x = history.x();
            let cur_y = history.y();
            self.sprite_workspace_mut().set_current_sprite_x(cur_x);
            self.sprite_workspace_mut().set_current_sprite_y(cur_y);

            let link_x = self.game_state.player.follower_link.x();
            let link_y = self.game_state.player.follower_link.y();
            if link_x.wrapping_sub(cur_x).wrapping_add(8) < 16
                && link_y.wrapping_sub(cur_y).wrapping_add(16) < 16
                && !sign8(self.sprite_slot_view(k).ai_state())
                && (self.game_state.player.follower_link.blink_countdown()
                    | self
                        .game_state
                        .player
                        .follower_link
                        .sprite_damage_disable_timer()
                    | self.game_state.frame.submodule
                    | self.game_state.frame.modal_pause_flag)
                    == 0
            {
                self.follower_link_state_mut().set_given_damage(8);
                self.follower_link_state_mut().set_auxiliary_state(1);
                self.follower_link_state_mut().set_incapacitated_timer(16);
                self.follower_link_state_mut().xor_actual_velocity_xy(255);
            }

            let oam = self
                .game_state
                .oam
                .current_pointer()
                .wrapping_add(TRINEXX_BODY_OAM_OFFSETS[i]);
            self.oam_state_mut().set_current_pointer(oam);
            let ext = self
                .game_state
                .oam
                .current_extended_pointer()
                .wrapping_add(TRINEXX_BODY_OAM_OFFSETS[i] >> 2);
            self.oam_state_mut().set_current_extended_pointer(ext);
            self.sprite_slot_view_mut(k).set_oam_flags(1);
            if i == 4 && self.sprite_slot_view(k).ai_state() != 0 {
                self.sprite_trinexx_check_damage_to_flashing_segment(k);
                let oam_flags =
                    (self.sprite_slot_view(k).subtype2() & 6) ^ self.sprite_slot_view(k).oam_flags();
                self.sprite_slot_view_mut(k).set_oam_flags(oam_flags);
            }
            self.sprite_slot_view_mut(k)
                .set_graphics(TRINEXX_BODY_SEGMENT_GRAPHICS[i]);
            if TRINEXX_BODY_SEGMENT_GRAPHICS[i] == 3 {
                self.sprite_slot_view_mut(k).set_graphics(8);
                let mut info = PrepOamCoordsRet::default();
                self.sprite_draw_trinexx_rock_head(k, &mut info);
            } else {
                self.sprite_draw_single_large(k);
            }
        }
        let anim_clock = self.sprite_slot_view(k).anim_clock();
        self.sprite_workspace_mut().set_shared_scratch_a(anim_clock);
    }

    pub(super) fn sprite_cb_trinexx_rock_head(&mut self, k: usize) {
        if self.overlord_slot_view(0).x_high() != 0 {
            self.sprite_trinexx_final_phase(k);
            return;
        }
        self.set_main_screen_layers(0x17);
        self.set_sub_screen_layers(0);
        self.sprite_draw_trinexx_rock_head_and_body(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        let ai_state = self.sprite_slot_view(k).ai_state();
        if (ai_state as i8).is_negative() {
            self.follower_link_state_mut().set_menu_block_flag(ai_state);
            if self.sprite_slot_view(k).delay_main() == 0 {
                self.overlord_slot_view_mut(0).increment_x_high();
                self.sprite_initialized_segmented(k);
                self.sprite_slot_view_mut(k).set_subtype2(0);
                self.sprite_slot_view_mut(k).set_head_direction(0);
                self.sprite_slot_view_mut(k).clear_flags3_bits(0x40);
                self.sprite_slot_view_mut(k).set_deflection_bits(0x80);
                self.sprite_slot_view_mut(k).set_ai_state(0);
                self.sprite_slot_view_mut(k).set_direction(0);
                self.sprite_slot_view_mut(k).set_a(128);
                self.sprite_slot_view_mut(k).set_anim_clock(16);
                self.sprite_slot_view_mut(k).set_x_velocity(0);
                self.sprite_slot_view_mut(k).set_y_velocity(0);
                self.game_state.dungeon.moving_floor
                    .set_floor_y_velocity_high(255);
            } else if self.sprite_slot_view(k).delay_main() == 0xff {
            } else if self.sprite_slot_view(k).delay_main() >= 0xe0 {
                if (self.sprite_slot_view(k).delay_main() & 3) == 0 {
                    self.game_state.dungeon.moving_floor.set_floor_y_velocity(0xffff);
                    self.game_state.dungeon.room_load
                        .set_header_collision_2_mirror(1);
                }
                self.sprite_slot_view_mut(k).set_y_velocity((-8i8) as u8);
                self.sprite_move_axis(k, false);
                self.trinexx_cache_position(k);
                {
                    let value = self.sprite_slot_view(k).y_low().wrapping_sub(12);
                    self.sprite_slot_view_mut(k).set_c(value);
                }
                self.overlord_slot_view_mut(7).add_x_low(2);
            } else if self.sprite_slot_view(k).delay_main() < 0xe0 {
                if (self.sprite_slot_view(k).delay_main() & 3) == 0 {
                    self.sprite_sfx_queue_sfx2_with_pan(k, 0x0c);
                }
                if (self.sprite_slot_view(k).delay_main() & 1) == 0 {
                    self.trinexx_death_explosion_position(k);
                    self.sprite_make_boss_death_explosion_no_sound(k);
                }
                self.sprite_slot_view_mut(k).set_head_direction(255);
            }
            return;
        }
        if (self.sprite_slot_view(1).state() | self.sprite_slot_view(2).state()) == 0
            && self.sprite_slot_view(k).ai_state() < 2
        {
            self.sprite_slot_view_mut(k).set_delay_main(255);
            self.sprite_slot_view_mut(k).set_ai_state(255);
            self.set_sound_effect_2(0x22);
            return;
        }
        self.trinexx_wag_tail(k);
        self.trinexx_handle_shell_collision(k);
        self.sprite_check_damage_to_and_from_link(k);
        if (self.game_state.frame.frame_counter & 63) == 0 {
            let pair = self.sprite_is_right_of_link(k);
            let graphics = if pair.b.wrapping_add(24) < 48 {
                0
            } else if pair.a != 0 {
                1
            } else {
                7
            };
            self.sprite_slot_view_mut(k).set_graphics(graphics);
        }
        if self.overlord_slot_view(6).x_low() != 0 {
            if (self.game_state.frame.frame_counter & 1) == 0 {
                self.overlord_slot_view_mut(6).subtract_x_low(1);
            }
            return;
        }
        if self.sprite_slot_view(1).state() != 0 && self.sprite_slot_view(1).ai_state() == 3 {
            return;
        }
        if self.sprite_slot_view(2).state() != 0 && self.sprite_slot_view(2).ai_state() == 3 {
            return;
        }

        match self.sprite_slot_view(k).ai_state() {
            0 => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let j = self.get_random_number() & 3;
                    if (self.sprite_slot_view(k).subtype() & 0x7f) == j {
                        return;
                    }
                    {
                        let value = self.sprite_slot_view(k).anim_clock().wrapping_add(1);
                        self.sprite_slot_view_mut(k).set_anim_clock(value);
                    }
                    if self.sprite_slot_view(k).anim_clock() == 2 {
                        self.sprite_slot_view_mut(k).set_anim_clock(0);
                        self.sprite_slot_view_mut(k).set_ai_state(2);
                        self.sprite_slot_view_mut(k).set_delay_main(80);
                        return;
                    }
                    self.overlord_slot_view_mut(0)
                        .set_x_low(TRINEXX_FIRE_HEAD_INTRO_X[j as usize]);
                    self.overlord_slot_view_mut(1)
                        .set_x_low(TRINEXX_ICE_HEAD_INTRO_X[j as usize]);
                    let subtype =
                        j.wrapping_add(u8::from((self.get_random_number() & 3) == 0) * 0x80);
                    self.sprite_slot_view_mut(k).set_subtype(subtype);
                    self.sprite_slot_view_mut(k).set_ai_state(1);
                }
            }
            1 => {
                if self.sprite_slot_view(k).subtype() == 0xff
                    && (self.sprite_slot_view(k).delay_main() == 0
                        || self.sprite_is_below_link(k).a == 0)
                {
                    self.sprite_slot_view_mut(k).set_subtype(0);
                    self.sprite_slot_view_mut(k).set_ai_state(0);
                    self.sprite_slot_view_mut(k).set_delay_main(48);
                } else {
                    let x = ((self.sprite_slot_view(k).x_high() as u16) << 8)
                        | u16::from(self.overlord_slot_view(0).x_low());
                    let y = ((self.sprite_slot_view(k).y_high() as u16) << 8)
                        | u16::from(self.overlord_slot_view(1).x_low());
                    let speed = if (self.sprite_slot_view(k).subtype() as i8).is_negative() {
                        16
                    } else {
                        8
                    };
                    let pt = self.sprite_project_speed_towards_location(k, x, y, speed);
                    self.sprite_slot_view_mut(k).set_x_velocity(pt.x);
                    self.sprite_slot_view_mut(k).set_y_velocity(pt.y);

                    let bak_x = self.sprite_slot_view(k).x_low();
                    let bak_y = self.sprite_slot_view(k).y_low();
                    self.sprite_move_xy(k);
                    let floor_y_vel =
                        bak_y.wrapping_sub(self.sprite_slot_view(k).y_low()) as i8 as i16 as u16;
                    let floor_x_vel =
                        bak_x.wrapping_sub(self.sprite_slot_view(k).x_low()) as i8 as i16 as u16;
                    self.game_state.dungeon.moving_floor
                        .set_floor_y_velocity(floor_y_vel);
                    self.game_state.dungeon.moving_floor
                        .set_floor_x_velocity(floor_x_vel);
                    self.game_state.dungeon.room_load
                        .set_header_collision_2_mirror(1);
                    self.trinexx_cache_position(k);
                    {
                        let value = self.sprite_slot_view(k).y_low().wrapping_sub(12);
                        self.sprite_slot_view_mut(k).set_c(value);
                    }
                    if self
                        .overlord_slot_view(0)
                        .x_low()
                        .wrapping_sub(self.sprite_slot_view(k).x_low())
                        .wrapping_add(2)
                        < 4
                        && self
                            .overlord_slot_view(1)
                            .x_low()
                            .wrapping_sub(self.sprite_slot_view(k).y_low())
                            .wrapping_add(2)
                            < 4
                    {
                        self.sprite_slot_view_mut(k).set_ai_state(0);
                        self.sprite_slot_view_mut(k).set_delay_main(48);
                    }
                }

                let mut i = if (self.sprite_slot_view(k).subtype() as i8).is_negative() {
                    2
                } else {
                    1
                };
                loop {
                    let delta = if (self.sprite_slot_view(k).x_velocity() as i8).is_negative() {
                        1
                    } else {
                        0xff
                    };
                    self.sprite_slot_view_mut(k).add_subtype2(delta);
                    if (self.sprite_slot_view(k).subtype2() & 0x0f) == 0 {
                        self.sprite_sfx_queue_sfx2_with_pan(k, 0x21);
                    }
                    i -= 1;
                    if i == 0 {
                        break;
                    }
                }
            }
            2 => {
                self.trinexx_wag_tail(k);
                self.trinexx_wag_tail(k);
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.sprite_slot_view_mut(k).set_ai_state(3);
                    self.sprite_apply_speed_towards_link(k, 48);
                    self.sprite_slot_view_mut(k).set_delay_main(64);
                    self.set_sound_effect_2(0x26);
                }
            }
            3 => {
                self.sprite_move_xy(k);
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.trinexx_restore_xy(k);
                    self.sprite_slot_view_mut(k).set_ai_state(0);
                    self.sprite_slot_view_mut(k).set_delay_main(48);
                } else if self.sprite_slot_view(k).delay_main() == 0x20 {
                    self.sprite_slot_view_mut(k).negate_x_velocity();
                    self.sprite_slot_view_mut(k).negate_y_velocity();
                }
            }
            _ => {}
        }
    }

    pub(super) fn trinexx_wag_tail(&mut self, _k: usize) {
        if self.overlord_slot_view(5).x_low() == 0 {
            self.overlord_slot_view_mut(4).add_x_low(1);
            if (self.overlord_slot_view(4).x_low() & 3) == 0 {
                let j = (self.overlord_slot_view(3).x_low() & 1) as usize;
                let delta: i8 = if j != 0 { -1 } else { 1 };
                self.overlord_slot_view_mut(2).add_x_low(delta as u8);
                let limit: u8 = if j != 0 { 0 } else { 6 };
                if self.overlord_slot_view(2).x_low() == limit {
                    self.overlord_slot_view_mut(3).add_x_low(1);
                    self.overlord_slot_view_mut(5).set_x_low(8);
                }
            }
        } else {
            self.overlord_slot_view_mut(5).subtract_x_low(1);
        }
    }

    pub(super) fn trinexx_handle_shell_collision(&mut self, k: usize) {
        let x =
            (self.sprite_slot_view(k).a() as u16) | ((self.sprite_slot_view(k).b() as u16) << 8);
        let y =
            (self.sprite_slot_view(k).c() as u16) | ((self.sprite_slot_view(k).g() as u16) << 8);
        let link_x = self.game_state.player.follower_link.x();
        let link_y = self.game_state.player.follower_link.y();
        let xd = x.wrapping_sub(link_x).wrapping_add(40);
        let yd = y.wrapping_sub(link_y).wrapping_add(16);
        let no_block = (self.game_state.player.follower_link.blink_countdown()
            | self
                .game_state
                .player
                .follower_link
                .sprite_damage_disable_timer())
            == 0;
        if xd < 80 && yd < 64 && no_block {
            self.follower_link_state_mut().set_given_damage(8);
            let pt = self.sprite_project_speed_towards_link(k, 32);
            self.follower_link_state_mut().set_auxiliary_state(1);
            self.follower_link_state_mut().set_incapacitated_timer(16);
            self.follower_link_state_mut()
                .set_actual_velocity_xy(pt.x, pt.y);
        }
    }

    pub(super) fn sprite_sidenexx(&mut self, k: usize) {
        self.sidenexx_before_head_draw(k);
        self.trinexx_head_draw(k);
        self.sidenexx_after_head_draw(k);
    }

    fn sidenexx_before_head_draw(&mut self, k: usize) {
        let idx = self.sprite_slot_view(k).sprite_type().wrapping_sub(0xcc) as usize;
        let xx = ((self.sprite_slot_view(0).b() as u16) << 8) | self.sprite_slot_view(0).a() as u16;
        let xx = xx.wrapping_add_signed(i16::from(TRINEXX_SIDE_HEAD_X_OFFSETS[idx]));
        self.sprite_slot_view_mut(k).set_a(xx as u8);
        self.sprite_slot_view_mut(k).set_b((xx >> 8) as u8);

        let yy = (((self.sprite_slot_view(0).g() as u16) << 8)
            | self.sprite_slot_view(0).c() as u16)
            .wrapping_sub(0x20);
        self.sprite_slot_view_mut(k).set_c(yy as u8);
        self.sprite_slot_view_mut(k).set_g((yy >> 8) as u8);
        self.sprite_slot_view_mut(k).or_object_priority_bits(0x30);
    }

    pub(super) fn sidenexx_after_head_draw(&mut self, k: usize) {
        if self.sidenexx_after_head_draw_prefix(k) {
            self.sidenexx_ai_switch(k);
        }
    }

    /// Everything after TrinexxHead_Draw up to the AI-state switch. Returns
    /// `false` on the inactive and explode returns.
    fn sidenexx_after_head_draw_prefix(&mut self, k: usize) -> bool {
        if self.sprite_return_if_inactive(k) {
            return false;
        }
        if (self.sprite_slot_view(k).ai_state() as i8).is_negative() {
            {
                let value = self.sprite_slot_view(k).ai_state();
                self.sprite_slot_view_mut(k).set_ignore_projectile(value);
            }
            self.sidenexx_explode(k);
            return false;
        }

        if self.sprite_slot_view(k).hit_timer() != 0 && self.sprite_slot_view(k).ai_state() != 4 {
            self.sprite_slot_view_mut(k).set_hit_timer(0);
            self.sprite_slot_view_mut(k).set_delay_main(128);
            self.sprite_slot_view_mut(k).set_ai_state(4);
            {
                let value = self.sprite_slot_view(k).oam_flags();
                self.sprite_slot_view_mut(k).set_z_velocity(value);
            }
            self.sprite_slot_view_mut(k).set_oam_flags(3);
        }
        self.sprite_check_damage_to_and_from_link(k);
        self.sprite_slot_view_mut(k).or_deflection_bits(4);
        true
    }

    fn sidenexx_ai_switch(&mut self, k: usize) {
        match self.sprite_slot_view(k).ai_state() {
            0 => {
                self.sprite_slot_view_mut(k).or_flags3(0x40);
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.sprite_slot_view_mut(k).set_ai_state(2);
                    self.sprite_slot_view_mut(k).set_subtype2(9);
                    self.sprite_slot_view_mut(k).clear_flags3_bits(0x40);
                }
            }
            1 => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let i = (self.get_random_number() & 7).wrapping_add(1);
                    let old_d = self.sprite_slot_view(k).direction();
                    if i < 5 && old_d != i {
                        self.sprite_slot_view_mut(k).set_direction(i);
                        self.sprite_slot_view_mut(k).set_ai_state(2);
                        if old_d == 1
                            && (self.get_random_number() & 1) == 0
                            && self.sprite_slot_view(0).ai_state() < 2
                        {
                            self.sprite_slot_view_mut(k).set_graphics(0);
                            self.sprite_slot_view_mut(k).set_ai_state(3);
                            self.sprite_slot_view_mut(k).set_delay_main(127);
                        }
                    }
                }
            }
            2 => {
                let target_base = usize::from(self.sprite_slot_view(k).direction()) * 9;
                let f_base = k * 9;
                let mut changed = 0u8;
                for i in 0..9 {
                    for _ in 0..2 {
                        let value = self.cached_sprite_slot(f_base + i).type_byte();
                        let wanted = TRINEXX_SIDE_HEAD_X_TARGETS[target_base + i];
                        if value != wanted {
                            let stepped = value.wrapping_add(
                                if (value.wrapping_sub(wanted) as i8).is_negative() {
                                    1
                                } else {
                                    0xff
                                },
                            );
                            self.cached_sprite_slot_mut(f_base + i).set_type_byte(stepped);
                            changed = changed.wrapping_add(1);
                        }
                    }
                    let value = self.cached_sprite_slot(f_base + i).y_high();
                    let wanted = TRINEXX_SIDE_HEAD_Y_TARGETS[target_base + i];
                    if value != wanted {
                        let stepped = value.wrapping_add(
                            if (value.wrapping_sub(wanted) as i8).is_negative() {
                                1
                            } else {
                                0xff
                            },
                        );
                        self.cached_sprite_slot_mut(f_base + i).set_y_high(stepped);
                        changed = changed.wrapping_add(1);
                    }
                }
                if changed == 0 {
                    self.sprite_slot_view_mut(k).set_ai_state(1);
                    let delay = self.get_random_number() & 15;
                    self.sprite_slot_view_mut(k).set_delay_main(delay);
                }
            }
            3 => {
                let j = self.sprite_slot_view(k).delay_main();
                if j == 0 {
                    self.sprite_slot_view_mut(k).set_ai_state(0);
                    self.sprite_slot_view_mut(k).set_delay_main(32);
                    return;
                }
                if j == 64 {
                    self.sidenexx_exhale_danger(k);
                }
                let subtype = if j < 8 {
                    j
                } else if j < 121 {
                    8
                } else {
                    !(j.wrapping_add(0x80))
                };
                self.sprite_slot_view_mut(k).set_subtype(subtype);
                if j >= 64
                    && (self.game_state.frame.frame_counter
                        & TRINEXX_HEAD_SPARKLE_FRAME_MASKS[((j - 64) >> 3) as usize])
                        == 0
                {
                    let x = ((self.get_random_number() & 0x0f) as i8).wrapping_sub(3);
                    let y = (self.get_random_number() & 0x0f).wrapping_add(12);
                    let sparkle =
                        self.sprite_garnish_spawn_sparkle(k, x as i16 as u16, u16::from(y));
                    if self.sprite_slot_view(k).sprite_type() == 0xcc && sparkle >= 0 {
                        self.garnish_slot_view_mut(sparkle as usize)
                            .set_garnish_type(0x0e);
                    }
                }
            }
            4 => {
                self.sprite_slot_view_mut(k).clear_deflection_bits(4);
                self.sprite_slot_view_mut(k).set_subtype(0);
                let j = self.sprite_slot_view(k).delay_main();
                if j == 0 {
                    self.sprite_slot_view_mut(k).set_ai_state(1);
                    self.sprite_slot_view_mut(k).set_delay_main(32);
                    {
                        let value = self.sprite_slot_view(k).z_velocity();
                        self.sprite_slot_view_mut(k).set_oam_flags(value);
                    }
                    self.sprite_slot_view_mut(k).set_hit_timer(0);
                }
                if j >= 15 {
                    if (63..78).contains(&j) {
                        if self.sprite_slot_view(k).sprite_type() == 0xcd {
                            self.trinexx_flash_shell_palette_blue();
                        } else {
                            self.trinexx_flash_shell_palette_red();
                        }
                    }
                } else if self.sprite_slot_view(k).sprite_type() == 0xcd {
                    self.trinexx_unflash_shell_palette_blue();
                } else {
                    self.trinexx_unflash_shell_palette_red();
                }
            }
            _ => {}
        }
    }

    /// The dying Trinexx body's random explosion offset: two random draws
    /// select the X/Y table entries that become the spawn position.
    fn trinexx_death_explosion_position(&mut self, k: usize) {
        let xi = (self.get_random_number() & 7) as usize;
        let yi = (self.get_random_number() & 7) as usize;
        let x = self
            .sprite_get_x(k)
            .wrapping_add_signed(i16::from(TRINEXX_DEATH_EXPLOSION_X_OFFSETS[xi]));
        let y = self
            .sprite_get_y(k)
            .wrapping_add_signed(i16::from(TRINEXX_DEATH_EXPLOSION_Y_OFFSETS[yi]))
            .wrapping_sub(8);
        self.sprite_workspace_mut().set_current_sprite_x(x);
        self.sprite_workspace_mut().set_current_sprite_y(y);
    }

    pub(super) fn trinexx_head_draw(&mut self, k: usize) {
        {
            let value = self.sprite_slot_view(k).a();
            self.sprite_slot_view_mut(k).set_x_low(value);
        }
        {
            let value = self.sprite_slot_view(k).b();
            self.sprite_slot_view_mut(k).set_x_high(value);
        }
        {
            let value = self.sprite_slot_view(k).c();
            self.sprite_slot_view_mut(k).set_y_low(value);
        }
        {
            let value = self.sprite_slot_view(k).g();
            self.sprite_slot_view_mut(k).set_y_high(value);
        }
        self.sprite_get16_bit_coords(k);

        let Some((info_x, info_y, info_flags)) = self.sprite_prep_oam_coord_or_double_ret(k) else {
            return;
        };
        self.game_state.scratch_counter.set(0);
        self.sprite_workspace_mut().set_shared_scratch_a(0);
        let mut oam = self.game_state.oam.current_pointer_usize();
        let count = self.sprite_slot_view(k).subtype2();

        for i in 0..usize::from(count) {
            let j = i + k * 9;
            let cached_head = self.cached_sprite_slot(j);
            let angle = if k != 2 {
                0x100u16.wrapping_add((0u8).wrapping_sub(cached_head.type_byte()) as u16)
            } else {
                u16::from(cached_head.type_byte())
            };
            let radius = cached_head.y_high();
            let x_delta = trinexx_head_sin(angle, radius) as u8;
            let y_delta = trinexx_head_sin(angle.wrapping_add(0x80), radius) as u8;
            self.draw_scratch_position_mut()
                .set_low_position(x_delta, y_delta);

            if i == 0 {
                for m in 0..5 {
                    let entry_oam = oam + m * 4;
                    let x = info_x.wrapping_add(u16::from(x_delta)) as u8;
                    self.sprite_workspace_mut().set_current_sprite_x_low(x);
                    self.oam_state_mut().set_entry_x(
                        entry_oam,
                        x.wrapping_add(TRINEXX_HEAD_FRONT_PART_X_OFFSETS[m] as u8),
                    );
                    let y = info_y.wrapping_add(u16::from(y_delta)) as u8;
                    self.sprite_workspace_mut().set_current_sprite_y_low(y);
                    let y = y
                        .wrapping_add(TRINEXX_HEAD_FRONT_PART_Y_OFFSETS[m] as u8)
                        .wrapping_add(if m == 4 {
                            self.sprite_slot_view(k).subtype()
                        } else {
                            0
                        });
                    self.oam_state_mut().set_entry_y(entry_oam, y);
                    self.oam_state_mut()
                        .set_entry_char(entry_oam, TRINEXX_HEAD_FRONT_PART_CHARS[m]);
                    self.oam_state_mut().set_entry_flags(
                        entry_oam,
                        info_flags | TRINEXX_HEAD_FRONT_PART_FLAGS[m],
                    );
                    self.oam_state_mut()
                        .set_extended_byte((entry_oam - OAM_BUF) / 4, 2);
                }
                self.sprite_workspace_mut().set_shared_scratch_a(20);
                let base_x = (u16::from(self.sprite_slot_view(k).b()) << 8)
                    | u16::from(self.sprite_slot_view(k).a());
                let base_y = (u16::from(self.sprite_slot_view(k).g()) << 8)
                    | u16::from(self.sprite_slot_view(k).c());
                let x = base_x.wrapping_add_signed(i16::from(x_delta as i8));
                let y = base_y.wrapping_add_signed(i16::from(y_delta as i8));
                self.sprite_set_x(k, x);
                self.sprite_set_y(k, y);
                oam += 20;
            } else {
                let x = info_x.wrapping_add(u16::from(x_delta)) as u8;
                let y = info_y.wrapping_add(u16::from(y_delta)) as u8;
                self.sprite_workspace_mut().set_current_sprite_x_low(x);
                self.sprite_workspace_mut().set_current_sprite_y_low(y);
                self.set_oam_plain_at(oam, x, y, 8, info_flags, 2);
                oam += 4;
            }
        }
        self.game_state.scratch_counter.set(count);
        let scratch = count.wrapping_mul(4).wrapping_add(16);
        self.sprite_workspace_mut().set_shared_scratch_a(scratch);
        if self.game_state.frame.submodule != 0 {
            self.sprite_correct_oam_entries(k, 4, 2);
        }
    }

    pub(super) fn sprite_cc(&mut self, k: usize) {
        if self.sprite_slot_view(k).e() == 0 {
            self.sprite_sidenexx(k);
            return;
        }
        if self.trinexx_breath_until_tile_collision(k) {
            self.trinexx_breath_after_tile_collision(k);
        }
    }

    pub(super) fn sprite_cd(&mut self, k: usize) {
        if self.sprite_slot_view(k).e() == 0 {
            self.sprite_sidenexx(k);
            return;
        }
        if self.trinexx_breath_until_tile_collision(k) {
            self.trinexx_breath_after_tile_collision(k);
        }
    }

    /// The fire ($CC) or ice ($CD) breath body through the
    /// `Sprite_CheckTileCollision` call that ends `Sprite_CC_CD_Common`
    /// ($1D:BD5C). Returns `false` when `Sprite_ReturnIfInactive` took the
    /// double return, so nothing after the OAM prep ran.
    pub(super) fn trinexx_breath_until_tile_collision(&mut self, k: usize) -> bool {
        let sprite_type = self.sprite_slot_view(k).sprite_type();
        assert!(matches!(sprite_type, 0xcc | 0xcd));
        assert_ne!(self.sprite_slot_view(k).e(), 0);
        let _ = self.sprite_prep_oam_coord_or_double_ret(k);
        if self.sprite_return_if_inactive(k) {
            return false;
        }
        if sprite_type == 0xcc {
            self.sprite_move_xy(k);
            self.sprite_trinexx_fire_add_fire_garnish(k);
        } else {
            let old_xvel = self.sprite_slot_view(k).x_velocity();
            let x_velocity = self
                .sprite_slot_view(k)
                .x_velocity()
                .wrapping_add(self.sprite_slot_view(k).c());
            self.sprite_slot_view_mut(k).set_x_velocity(x_velocity);
            self.sprite_move_xy(k);
            self.sprite_slot_view_mut(k).set_x_velocity(old_xvel);
            self.sprite_cd_spawn_garnish(k);
        }
        self.sprite_cc_cd_common_until_tile_collision(k);
        true
    }

    /// The pending `BEQ`/`STZ $0DD0,X` after `Sprite_CheckTileCollision`
    /// returned ($1D:BD5F): the wall-collision byte it published is
    /// re-read from the sprite slot.
    pub(super) fn trinexx_breath_after_tile_collision(&mut self, k: usize) {
        if self.sprite_slot_view(k).wall_collision() != 0 {
            self.sprite_slot_view_mut(k).set_state(0);
        }
    }

    fn sprite_cc_cd_common_until_tile_collision(&mut self, k: usize) {
        if (self.game_state.frame.frame_counter & 3) == 0 {
            let m: i8 = if self.sprite_is_right_of_link(k).a != 0 {
                -1
            } else {
                1
            };
            if self.sprite_slot_view(k).x_velocity() != (m * 16) as u8 {
                {
                    let value = self.sprite_slot_view(k).x_velocity().wrapping_add(m as u8);
                    self.sprite_slot_view_mut(k).set_x_velocity(value);
                }
            }
        }
        self.sprite_check_tile_collision(k);
    }

    pub(super) fn sprite_trinexx_fire_add_fire_garnish(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).increment_subtype2();
        if (self.sprite_slot_view(k).subtype2() & 7) != 0 {
            return;
        }
        self.sprite_sfx_queue_sfx2_with_pan(k, 0x2a);
        self.garnish_flame_trail(k, false);
    }

    pub(super) fn vitreous_spawn_smaller_eyes(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).set_g(9);
        self.sprite_slot_view_mut(k).set_graphics(4);

        // SpriteSpawnInfo info; j = Sprite_SpawnDynamicallyEx(k, 4, &info, 13);
        // for (j = 13; j != 0; j--) — the loop runs even if no slot was free; the
        // per-slot writes still happen against slots 1..13, and the original reuses
        // the (then unfilled) record's x/y, which the port reads as zero.
        let (r0_x, r2_y) = self
            .spawn_sprite_dynamically_ex(k, 0x4, 13)
            .map_or((0, 0), |(_, info)| (info.r0_x, info.r2_y));

        for j in (1usize..=13).rev() {
            self.sprite_slot_view_mut(j).set_state(9);
            self.sprite_slot_view_mut(j).set_sprite_type(0xbe);
            self.sprite_prep_load_properties(j);
            self.sprite_slot_view_mut(j).set_floor(0);
            self.sprite_set_x(
                j,
                r0_x.wrapping_add(VITREOUS_SMALL_EYE_X_OFFSETS[j - 1] as i16 as u16),
            );
            self.sprite_set_y(
                j,
                r2_y.wrapping_add(
                    (VITREOUS_SMALL_EYE_Y_OFFSETS[j - 1] as i16).wrapping_add(32) as u16,
                ),
            );
            {
                let value = self.sprite_slot_view(j).x_low();
                self.sprite_slot_view_mut(j).set_a(value);
            }
            {
                let value = self.sprite_slot_view(j).x_high();
                self.sprite_slot_view_mut(j).set_b(value);
            }
            {
                let value = self.sprite_slot_view(j).y_low();
                self.sprite_slot_view_mut(j).set_c(value);
            }
            {
                let value = self.sprite_slot_view(j).y_high();
                self.sprite_slot_view_mut(j).set_direction(value);
            }
            let gfx = VITREOUS_SMALL_EYE_GRAPHICS[j - 1];
            self.sprite_slot_view_mut(j).set_ignore_projectile(gfx);
            self.sprite_slot_view_mut(j).set_graphics(gfx);
            // ROM Vitreous_SpawnSmallerEyes $1D:DF38: `JSL GetRandomNumber :
            // ADC $0F` adds the RNG carry-out as well (the C port drops it).
            let rand = self.get_random_number_with_carry();
            self.sprite_slot_view_mut(j)
                .set_subtype2(rand.masked_adc(0xff, ((j - 1) * 8) as u8));
        }
    }

    pub(super) fn vitreous_animate(&mut self, k: usize, a: u8) {
        if a == 0x40 || a == 0x41 || a == 0x42 {
            self.sprite_spawn_lightning(k);
        }
        self.sprite_slot_view_mut(k).set_graphics(0);
        let pair = self.sprite_is_right_of_link(k);
        if pair.b.wrapping_add(16) >= 32 {
            self.sprite_slot_view_mut(k)
                .set_graphics(VITREOUS_SIDE_GRAPHICS_BY_LINK_SIDE[pair.a as usize] as u8);
        }
    }

    pub(super) fn vitreous_set_minions_forth(&mut self, k: usize) {
        // $1D:E5DA..E601: full activation self body, excluding RNG.

        self.sprite_slot_view_mut(k).increment_subtype2();
        if (self.sprite_slot_view(k).subtype2() & 63) == 0 {
            let rand = self.get_random_number();

            let j = VITREOUS_MINION_ACTIVATION_SLOTS[(rand & 15) as usize] as usize;
            if self.sprite_slot_view(j).ai_state() == 0 {
                self.sprite_slot_view_mut(j).set_ai_state(1);
                self.set_sound_effect_1(0x15);

            } else {
                self.sprite_slot_view_mut(k).decrement_subtype2();
            }
        }
    }

    pub(super) fn vitreous_draw(&mut self, k: usize) {
        // $1D:E716..E762: complete self caller. DrawMultiple's bank wrapper
        // and the large-shadow writer retain separate child ownership.

        if self.sprite_slot_view(k).ai_state() != 2 {  }
        else {
            if self.sprite_slot_view(k).state() != 9 {  }
        }
        if self.sprite_slot_view(k).ai_state() == 2 && self.sprite_slot_view(k).state() == 9 {
            self.oam_state_mut().set_current_pointer(0x800);
            self.oam_state_mut().set_current_extended_pointer(0xa20);
        }

        let g = self.sprite_slot_view(k).graphics() as usize;
        let frames = VITREOUS_DRAW_FRAMES.get(g).copied().unwrap_or_default();
        self.sprite_draw_multiple(k, frames);

        if self.sprite_slot_view(k).ai_state() == 2 {
            self.sprite_slot_view_mut(k)
                .clear_object_priority_bits(0x0e);
            self.sprite_draw_large_shadow2(k);
        }

    }

    pub(super) fn sprite_bf_lightning(&mut self, k: usize) {
        // $1D:E3ED..E474: self instructions only; drawing, inactive,
        // garnish allocation and RNG retain their existing child ownership.

        let j = (self.sprite_slot_view(k).a() & 7) as usize;
        let oam_flags = (self.sprite_slot_view(k).oam_flags() & 0xb1)
            | LIGHTNING_OAM_FLAGS_BY_PHASE[j]
            | ((self.game_state.frame.frame_counter << 1) & 14);
        self.sprite_slot_view_mut(k).set_oam_flags(oam_flags);
        let graphics = LIGHTNING_GRAPHICS_BY_PHASE[j]
            + if self.game_state.dungeon.room_tracking.room_index2() == 0x20 {
                4
            } else {
                0
            };

        self.sprite_slot_view_mut(k).set_graphics(graphics);
        // ROM $1D:E414 JSL $06:DBF0
        self.sprite_draw_single_large(k);

        if self.sprite_return_if_inactive(k) {
            return;
        }

        if self.sprite_slot_view(k).delay_main() != 0 {
            return;
        }

        self.lightning_spawn_garnish(k);

        self.sprite_slot_view_mut(k).set_delay_main(2);
        let y = self.sprite_get_y(k).wrapping_add(16);
        self.sprite_set_y(k, y);
        if self
            .sprite_slot_view(k)
            .y_low()
            .wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_v_copy2_low())
            >= 0xd0
        {
            self.sprite_slot_view_mut(k).set_state(0);
            return;
        }

        let rr = self.get_random_number() & 7;

        let xoff = LIGHTNING_RANDOM_X_OFFSETS
            [((self.sprite_slot_view(k).a() & 7) as usize) * 8 + rr as usize];

        let x = self.sprite_get_x(k).wrapping_add_signed(i16::from(xoff));
        self.sprite_set_x(k, x);
        self.sprite_slot_view_mut(k).set_a(rr);

    }

    pub(super) fn sprite_bd_vitreous(&mut self, k: usize) {
        if !self.vitreous_before_damage(k) {
            return;
        }
        self.sprite_check_damage_from_link(k);
        self.sprite_check_damage_to_link(k);
        self.vitreous_ai_after_damage(k);
    }

    pub(super) fn vitreous_before_damage(&mut self, k: usize) -> bool {
        if self.sprite_slot_view(k).delay_aux4() != 0 {
            self.sprite_slot_view_mut(k).set_graphics(3);
        }
        self.vitreous_draw(k);
        if self.sprite_return_if_inactive(k) {
            return false;
        }
        self.vitreous_set_minions_forth(k);
        true
    }

    pub(super) fn vitreous_ai_after_damage(&mut self, k: usize) {
        match self.sprite_slot_view(k).ai_state() {
            0 => {
                self.sprite_workspace_mut()
                    .clear_vitreous_eyeball_release_count();
                self.sprite_slot_view_mut(k).set_f(0);
                self.sprite_slot_view_mut(k).or_flags3(64);
                if (self.game_state.frame.frame_counter & 1) == 0 {
                    self.sprite_slot_view_mut(k).decrement_a();
                    if self.sprite_slot_view(k).a() == 0 {
                        self.sprite_slot_view_mut(k).clear_flags3_bits(0x40);
                        self.sprite_slot_view_mut(k).set_delay_aux4(16);
                        self.sprite_slot_view_mut(k).set_ai_state(1);
                        self.sprite_slot_view_mut(k).set_delay_main(128);
                        if self.sprite_slot_view(k).g() == 0 {
                            self.sprite_slot_view_mut(k).set_ai_state(2);
                            self.sprite_slot_view_mut(k).set_delay_main(64);
                            self.sprite_slot_view_mut(k).set_ignore_projectile(0);
                            self.set_sound_effect_1(0x35);
                            return;
                        }
                    }
                }
                let graphics = if (self.game_state.frame.frame_counter & 0x30) != 0 {
                    4
                } else {
                    5
                };
                self.sprite_slot_view_mut(k).set_graphics(graphics);
            }
            1 => {
                self.sprite_slot_view_mut(k).set_f(0);
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.sprite_slot_view_mut(k).set_delay_aux4(16);
                    self.sprite_slot_view_mut(k).set_ai_state(0);
                    let a = VITREOUS_A_BY_RELEASE_COUNT[self.sprite_slot_view(k).g() as usize];
                    self.sprite_slot_view_mut(k).set_a(a);
                } else {
                    self.vitreous_animate(k, self.sprite_slot_view(k).delay_main());
                }
            }
            2 => {
                self.vitreous_animate(k, 0x8b);
                if self.sprite_return_if_recoiling(k) {
                    return;
                }
                if self.sprite_slot_view(k).delay_main() != 0 {
                    let x_velocity = VITREOUS_FINAL_EYE_X_VELOCITIES
                        [((self.sprite_slot_view(k).delay_main() & 2) >> 1) as usize]
                        as u8;
                    self.sprite_slot_view_mut(k).set_x_velocity(x_velocity);
                    self.sprite_move_x(k);
                } else {
                    self.sprite_move_xyz(k);
                    self.sprite_check_tile_collision(k);
                    {
                        let value = self.sprite_slot_view(k).z_velocity().wrapping_sub(2);
                        self.sprite_slot_view_mut(k).set_z_velocity(value);
                    }
                    if (self.sprite_slot_view(k).z() as i8) < 0 {
                        self.sprite_slot_view_mut(k).set_z(0);
                        self.sprite_slot_view_mut(k).set_z_velocity(32);
                        self.sprite_apply_speed_towards_link(k, 16);
                        self.sprite_sfx_queue_sfx2_with_pan(k, 0x21);
                    }
                }
            }
            _ => {}
        }
    }

    pub(super) fn sprite_spawn_lightning(&mut self, k: usize) {
        let mut info = crate::zelda_rtl::sprite::SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(k, 0xbf, &mut info);
        if j >= 0 {
            let j = j as usize;
            self.set_sound_effect_2(0x26);
            self.sprite_set_spawned_coordinates(j, &info);
            let i = self.get_random_number() & 7;
            self.sprite_slot_view_mut(j).set_a(i);
            let t_full =
                i32::from(info.r0_x) + i32::from(AGAHNIM_LIGHTNING_X_OFFSETS[i as usize] as u16);
            self.sprite_set_x(j, t_full as u16);
            let y_low = info
                .r2_y
                .wrapping_add(12)
                .wrapping_add((t_full >> 16) as u16) as u8;
            self.sprite_slot_view_mut(j).set_y_low(y_low);
            self.sprite_slot_view_mut(j).set_delay_main(2);
            self.attract_scene_mut().set_intro_palette_flash_count(32);
        }
    }

    pub(super) fn sprite_be_vitreous_eye(&mut self, k: usize) {
        let j = ((self.sprite_slot_view(k).subtype2() >> 4) & 3) as usize;
        let cur_x = self
            .game_state
            .sprites
            .workspace
            .current_sprite_x()
            .wrapping_add_signed(i16::from(VITREOUS_EYE_DRAW_X_DELTAS[j]));
        let cur_y = self
            .game_state
            .sprites
            .workspace
            .current_sprite_y()
            .wrapping_add_signed(i16::from(VITREOUS_EYE_DRAW_Y_DELTAS[j]));
        self.sprite_workspace_mut().set_current_sprite_x(cur_x);
        self.sprite_workspace_mut().set_current_sprite_y(cur_y);
        // ROM $1D:E794 JSL $06:DBF0
        self.sprite_draw_single_large(k);

        if self.sprite_return_if_inactive(k) {
            return;
        }

        self.sprite_slot_view_mut(k).increment_subtype2();
        if self.sprite_slot_view(k).graphics() != 0 {
            return;
        }

        // ROM $1D:E7A4 JSL $06:F2AA
        self.sprite_check_damage_from_link(k);

        self.sprite_check_damage_to_link(k);

        if self.sprite_slot_view(k).f() == 14 {
            self.sprite_slot_view_mut(k).set_f(5);
        }

        match self.sprite_slot_view(k).ai_state() {
            0 => {
                let link_x = self.game_state.player.follower_link.x();
                let link_y = self.game_state.player.follower_link.y();
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_g(link_x as u8);
                sprite.set_head_direction((link_x >> 8) as u8);
                sprite.set_anim_clock(link_y as u8);
                sprite.set_subtype((link_y >> 8) as u8);
            }
            1 => {
                if self.sprite_return_if_recoiling(k) {
                    return;
                }

                if (((k as u8) ^ self.game_state.frame.frame_counter) & 1) == 0 {
                    let x = ((self.sprite_slot_view(k).head_direction() as u16) << 8)
                        | self.sprite_slot_view(k).g() as u16;
                    let y = ((self.sprite_slot_view(k).subtype() as u16) << 8)
                        | self.sprite_slot_view(k).anim_clock() as u16;
                    // ROM $1D:E84A, $1D:E7F9
                    let pt = self.sprite_project_speed_towards_location_long_marked(k, x, y, 16);

                    self.sprite_slot_view_mut(k).set_x_velocity(pt.x);
                    self.sprite_slot_view_mut(k).set_y_velocity(pt.y);
                }

                self.sprite_move_xy(k);

                let near_x = self.sprite_slot_view(k).g()
                    .wrapping_sub(self.sprite_slot_view(k).x_low()).wrapping_add(4) < 8;

                let near_y = self.sprite_slot_view(k).anim_clock()
                    .wrapping_sub(self.sprite_slot_view(k).y_low()).wrapping_add(4) < 8;

                if near_x && near_y {
                    self.sprite_slot_view_mut(k).set_ai_state(2);
                }

            }
            2 => {
                if self.sprite_return_if_recoiling(k) {
                    return;
                }

                if (((k as u8) ^ self.game_state.frame.frame_counter) & 1) == 0 {
                    let x = ((self.sprite_slot_view(k).b() as u16) << 8)
                        | self.sprite_slot_view(k).a() as u16;
                    let y = ((self.sprite_slot_view(k).direction() as u16) << 8)
                        | self.sprite_slot_view(k).c() as u16;
                    // ROM $1D:E84A, $1D:E7F9
                    let pt = self.sprite_project_speed_towards_location_long_marked(k, x, y, 16);

                    self.sprite_slot_view_mut(k).set_x_velocity(pt.x);
                    self.sprite_slot_view_mut(k).set_y_velocity(pt.y);
                }

                self.sprite_move_xy(k);

                let near_x = self.sprite_slot_view(k).a()
                    .wrapping_sub(self.sprite_slot_view(k).x_low()).wrapping_add(4) < 8;

                let near_y = self.sprite_slot_view(k).c()
                    .wrapping_sub(self.sprite_slot_view(k).y_low()).wrapping_add(4) < 8;

                if near_x && near_y {
                    {
                        let value = self.sprite_slot_view(k).a();
                        self.sprite_slot_view_mut(k).set_x_low(value);
                    }
                    {
                        let value = self.sprite_slot_view(k).b();
                        self.sprite_slot_view_mut(k).set_x_high(value);
                    }
                    {
                        let value = self.sprite_slot_view(k).c();
                        self.sprite_slot_view_mut(k).set_y_low(value);
                    }
                    {
                        let value = self.sprite_slot_view(k).direction();
                        self.sprite_slot_view_mut(k).set_y_high(value);
                    }
                    self.sprite_slot_view_mut(k).set_ai_state(0);
                }

            }
            _ => {}
        }
    }

    pub(super) fn generate_iceball(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).increment_subtype2();
        if (self.sprite_slot_view(k).subtype2() & 127) | self.sprite_slot_view(k).delay_aux1() != 0
        {
            return;
        }
        let mut info = crate::zelda_rtl::sprite::SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(k, 0xa4, &mut info);
        if j >= 0 {
            let j = j as usize;
            self.sprite_set_x(j, self.game_state.player.follower_link.x());
            self.sprite_set_y(j, self.game_state.player.follower_link.y());
            self.sprite_slot_view_mut(j).set_z((-32i8) as u8);
            self.sprite_slot_view_mut(j).set_c((-32i8) as u8);
            self.sprite_sfx_queue_sfx2_with_pan(j, 0x20);
        }
    }

    pub(super) fn ice_ball_split(&mut self, k: usize) {
        self.sprite_sfx_queue_sfx2_with_pan(k, 0x1f);
        let b = (self.get_random_number() & 4) as usize;
        for i in (0..=3usize).rev() {
            let mut info = crate::zelda_rtl::sprite::SpriteSpawnInfo::default();
            let j = self.sprite_spawn_dynamically(k, 0xa4, &mut info);
            if j >= 0 {
                let j = j as usize;
                self.sprite_set_spawned_coordinates(j, &info);
                self.sprite_slot_view_mut(j).set_ai_state(1);
                self.sprite_slot_view_mut(j).set_graphics(1);
                self.sprite_slot_view_mut(j).set_c(1);
                self.sprite_slot_view_mut(j).set_z_velocity(32);
                self.sprite_slot_view_mut(j)
                    .set_x_velocity(ICE_BALL_SPLIT_X_VELOCITIES[i + b] as u8);
                self.sprite_slot_view_mut(j)
                    .set_y_velocity(ICE_BALL_SPLIT_Y_VELOCITIES[i + b] as u8);
                self.sprite_slot_view_mut(j).set_flags4(0x1c);
            }
        }
        self.game_state.scratch_counter.set(0xff);
    }

    pub(super) fn red_bari_split(&mut self, k: usize) {
        self.game_state.scratch_counter.set(1);
        loop {
            let idx = self.game_state.scratch_counter.value() as usize;
            let mut info = crate::zelda_rtl::sprite::SpriteSpawnInfo::default();
            let j = self.sprite_spawn_dynamically(k, 0x23, &mut info);
            if j >= 0 {
                let j = j as usize;
                self.sprite_set_spawned_coordinates(j, &info);
                self.sprite_slot_view_mut(j).set_flags3(0x33);
                self.sprite_slot_view_mut(j).set_oam_flags(3);
                self.sprite_slot_view_mut(j).set_flags4(1);
                self.sprite_slot_view_mut(j).set_c(1);
                self.sprite_set_x(
                    j,
                    info.r0_x
                        .wrapping_add_signed(RED_BARI_SPLIT_X_OFFSETS[idx] as i16),
                );
                self.sprite_slot_view_mut(j)
                    .set_x_velocity(RED_BARI_SPLIT_X_VELOCITIES[idx] as u8);
                self.sprite_slot_view_mut(j).set_delay_aux2(8);
                self.sprite_slot_view_mut(j).set_delay_aux1(64);
            }
            self.game_state.scratch_counter.decrement();
            if (self.game_state.scratch_counter.value() as i8) < 0 {
                break;
            }
        }
    }

    pub(super) fn sidenexx_exhale_danger(&mut self, k: usize) {
        if self.sprite_slot_view(k).sprite_type() == 0xcd {
            for i in 0..2usize {
                let mut info = crate::zelda_rtl::sprite::SpriteSpawnInfo::default();
                let j = self.sprite_spawn_dynamically(k, 0xcd, &mut info);
                if j >= 0 {
                    let j = j as usize;
                    self.sprite_set_spawned_coordinates(j, &info);
                    self.sprite_slot_view_mut(j)
                        .set_c(if i != 0 { 1 } else { (-2i8) as u8 });
                    self.sprite_sfx_queue_sfx3_with_pan(k, 0x19);
                    self.sprite_slot_view_mut(j).set_ignore_projectile(1);
                    self.sprite_slot_view_mut(j).set_e(1);
                    self.sprite_slot_view_mut(j).set_y_velocity(24);
                    self.sprite_slot_view_mut(j).set_flags2(0);
                    self.sprite_slot_view_mut(j).set_flags3(0x40);
                }
            }
            self.sprite_workspace_mut().set_shared_scratch_a(1);
        } else {
            let mut info = crate::zelda_rtl::sprite::SpriteSpawnInfo::default();
            let j =
                self.sprite_spawn_dynamically(k, self.sprite_slot_view(k).sprite_type(), &mut info);
            if j >= 0 {
                let j = j as usize;
                self.sprite_set_spawned_coordinates(j, &info);
                self.sprite_sfx_queue_sfx2_with_pan(k, 0x2a);
                self.sprite_slot_view_mut(j).set_ignore_projectile(1);
                self.sprite_slot_view_mut(j).set_e(1);
                self.sprite_slot_view_mut(j).set_y_velocity(24);
                self.sprite_slot_view_mut(j).set_flags2(0);
                self.sprite_slot_view_mut(j).set_flags3(0x40);
            }
        }
    }

    pub(super) fn spike_block_check_statue_collision(&mut self, k: usize) -> bool {
        for j in (0..16usize).rev() {
            if (((j as u8) ^ self.game_state.frame.frame_counter) & 1) == 0
                && self.sprite_slot_view(j).state() != 0
                && self.sprite_slot_view(j).sprite_type() == 0x1c
            {
                let x0 = self.sprite_get_x(k);
                let y0 = self.sprite_get_y(k);
                let x1 = self.sprite_get_x(j);
                let y1 = self.sprite_get_y(j);
                if x0.wrapping_sub(x1).wrapping_add(16) < 32
                    && y0.wrapping_sub(y1).wrapping_add(8) < 16
                {
                    return false;
                }
            }
        }
        true
    }

    pub(super) fn sidenexx_explode(&mut self, k: usize) {
        if self.sprite_slot_view(k).delay_main() == 0 {
            self.sprite_slot_view_mut(k).set_delay_main(12);
            if self.sprite_slot_view(k).subtype2() == 1 {
                self.sprite_slot_view_mut(k).set_state(0);
            }
            self.sprite_slot_view_mut(k).decrement_subtype2();
            let bg2_x = self.game_state.display.ppu_scroll_copy.bg2_h_copy2_low();
            let bg2_y = self.game_state.display.ppu_scroll_copy.bg2_v_copy2_low();
            self.sprite_workspace_mut().add_current_sprite_x_low(bg2_x);
            self.sprite_workspace_mut().add_current_sprite_y_low(bg2_y);
            self.sprite_make_boss_explosion(k);
        }
    }

    pub(super) fn sprite_85_yellow_stalfos(&mut self, k: usize) {
        if self.sprite_slot_view(k).a() == 0 {
            self.sprite_slot_view_mut(k).set_x_velocity(1);
            self.sprite_slot_view_mut(k).set_y_velocity(1);
            // ROM $1E:C38C -> $1E:8B2E -> $06:E496
            if self.sprite_check_tile_collision(k) != 0 {
                self.sprite_slot_view_mut(k).set_state(0);
                return;
            }
            {
                let value = self.sprite_slot_view(k).a().wrapping_add(1);
                self.sprite_slot_view_mut(k).set_a(value);
            }
            self.sprite_slot_view_mut(k).set_c(10);
            self.sprite_slot_view_mut(k).or_flags3(64);
            self.sprite_sfx_queue_sfx2_with_pan(k, 0x20);
        }

        let ai = self.sprite_slot_view(k).ai_state() as usize;
        if ai < YELLOW_STALFOS_OBJECT_PRIORITY_BY_STATE.len() {
            self.sprite_slot_view_mut(k)
                .or_object_priority_bits(YELLOW_STALFOS_OBJECT_PRIORITY_BY_STATE[ai]);
        }
        self.yellow_stalfos_draw(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        if self.game_state.inventory.items.sword_type() >= 3 {
            if self.sprite_return_if_recoiling(k) {
                return;
            }
        } else if self.sprite_slot_view(k).ai_state() != 5
            && self.sprite_slot_view(k).hit_timer() != 0
        {
            self.sprite_slot_view_mut(k).set_hit_timer(0);
            self.sprite_slot_view_mut(k).set_ai_state(5);
            self.sprite_slot_view_mut(k).set_delay_main(255);
        }
        self.sprite_slot_view_mut(k).set_ignore_projectile(1);
        match self.sprite_slot_view(k).ai_state() {
            0 => {
                self.sprite_slot_view_mut(k).set_head_direction(2);
                let bak0 = self.sprite_slot_view(k).z();
                // ROM $1E:C404
                self.sprite_move_z(k);
                if (self.sprite_slot_view(k).z_velocity().wrapping_sub(192) as i8) >= 0 {
                    {
                        let value = self.sprite_slot_view(k).z_velocity().wrapping_sub(3);
                        self.sprite_slot_view_mut(k).set_z_velocity(value);
                    }
                }
                if (bak0 as i8) >= 0 && (self.sprite_slot_view(k).z() as i8) < 0 {
                    {
                        let value = self.sprite_slot_view(k).ai_state().wrapping_add(1);
                        self.sprite_slot_view_mut(k).set_ai_state(value);
                    }
                    self.sprite_slot_view_mut(k).set_z(0);
                    self.sprite_slot_view_mut(k).set_z_velocity(0);
                    self.sprite_slot_view_mut(k).set_delay_main(64);
                    self.yellow_stalfos_animate(k);
                }
            }
            1 => {
                self.sprite_slot_view_mut(k).set_ignore_projectile(0);
                self.sprite_check_damage_to_and_from_link(k);
                let dir = self.sprite_direction_to_face_link(k);
                self.sprite_slot_view_mut(k).set_head_direction(dir);
                self.sprite_slot_view_mut(k).set_direction(dir);
                if self.sprite_slot_view(k).delay_main() == 0 {
                    {
                        let value = self.sprite_slot_view(k).ai_state().wrapping_add(1);
                        self.sprite_slot_view_mut(k).set_ai_state(value);
                    }
                    self.sprite_slot_view_mut(k).set_delay_main(127);
                }
                self.sprite_slot_view_mut(k).clear_flags3_bits(0x40);
            }
            2 => {
                self.sprite_slot_view_mut(k).set_ignore_projectile(0);
                self.sprite_check_damage_to_and_from_link(k);
                let j = self.sprite_slot_view(k).delay_main();
                if j == 0 {
                    {
                        let value = self.sprite_slot_view(k).ai_state().wrapping_add(1);
                        self.sprite_slot_view_mut(k).set_ai_state(value);
                    }
                    self.sprite_slot_view_mut(k).set_delay_main(64);
                    return;
                }
                if j == 48 {
                    self.yellow_stalfos_emancipate_head(k);
                }
                let gfx_idx =
                    (((j >> 2) & !3) | self.sprite_slot_view(k).direction()) as usize & 31;
                self.sprite_slot_view_mut(k)
                    .set_graphics(YELLOW_STALFOS_THROW_GRAPHICS[gfx_idx]);
                let idx = (j >> 2) as usize & 31;
                self.sprite_slot_view_mut(k)
                    .set_b(YELLOW_STALFOS_THROW_HEAD_X_OFFSETS[idx] as u8);
                self.sprite_slot_view_mut(k)
                    .set_c(YELLOW_STALFOS_THROW_HEAD_Y_OFFSETS[idx]);
                self.sprite_slot_view_mut(k).clear_flags3_bits(0x40);
            }
            3 => {
                self.sprite_slot_view_mut(k).set_ignore_projectile(0);
                self.sprite_check_damage_to_and_from_link(k);
                if self.sprite_slot_view(k).delay_main() == 0 {
                    {
                        let value = self.sprite_slot_view(k).ai_state().wrapping_add(1);
                        self.sprite_slot_view_mut(k).set_ai_state(value);
                    }
                }
                self.yellow_stalfos_animate(k);
            }
            4 => {
                self.sprite_slot_view_mut(k).set_graphics(0);
                self.sprite_slot_view_mut(k).set_head_direction(2);
                let old_z = self.sprite_slot_view(k).z();
                // ROM $1E:C404
                self.sprite_move_z(k);
                if (self.sprite_slot_view(k).z_velocity().wrapping_sub(64) as i8) < 0 {
                    {
                        let value = self.sprite_slot_view(k).z_velocity().wrapping_add(2);
                        self.sprite_slot_view_mut(k).set_z_velocity(value);
                    }
                }
                if (old_z as i8) < 0 && (self.sprite_slot_view(k).z() as i8) >= 0 {
                    self.sprite_slot_view_mut(k).set_state(0);
                }
            }
            5 => {
                self.sprite_slot_view_mut(k).set_ignore_projectile(0);
                self.sprite_check_damage_from_link(k);
                let j = self.sprite_slot_view(k).delay_main();
                if j == 0 {
                    {
                        let value = self.sprite_slot_view(k).ai_state().wrapping_sub(1);
                        self.sprite_slot_view_mut(k).set_ai_state(value);
                    }
                }
                let idx = (j >> 4) as usize & 15;
                self.sprite_slot_view_mut(k)
                    .set_graphics(YELLOW_STALFOS_NEUTRALIZED_GRAPHICS[idx]);
                self.sprite_slot_view_mut(k)
                    .set_c(YELLOW_STALFOS_NEUTRALIZED_HEAD_Y_OFFSETS[idx]);
            }
            _ => {}
        }
    }

    pub(super) fn yellow_stalfos_animate(&mut self, k: usize) {
        let d = usize::from(self.sprite_slot_view(k).direction());
        self.sprite_slot_view_mut(k).set_graphics(YELLOW_STALFOS_IDLE_GRAPHICS_BY_DIRECTION[d]);
        self.sprite_slot_view_mut(k).clear_flags3_bits(0x40);
    }

    pub(super) fn yellow_stalfos_emancipate_head(&mut self, k: usize) {
        if let Some((j, info)) = self.spawn_sprite_dynamically(k, 2) {
            self.sprite_set_spawned_coordinates(j, &info);
            self.sprite_slot_view_mut(j).set_z(13);
            self.sprite_apply_speed_towards_link(j, 16);
            self.sprite_slot_view_mut(j).set_delay_main(255);
            self.sprite_slot_view_mut(j).set_delay_aux1(32);
        }
    }

    pub(super) fn yellow_stalfos_draw(&mut self, k: usize) {
        let old_oam = self.game_state.oam.current_pointer();
        let old_ext = self.game_state.oam.current_extended_pointer();
        self.oam_state_mut()
            .set_current_pointer(old_oam.wrapping_add(4));
        self.oam_state_mut()
            .set_current_extended_pointer(old_ext.wrapping_add(1));
        let g = self.sprite_slot_view(k).graphics();
        let info = match YELLOW_STALFOS_DRAW_FRAMES.get(usize::from(g)) {
            Some(&frame) => self.sprite_draw_multiple(k, frame),
            None => {
                let records = YELLOW_STALFOS_DRAW_RECORDS_PAST_TABLE
                    .iter()
                    .find(|(graphics, _)| *graphics == g)
                    .map_or(&[][..], |(_, records)| &records[..]);
                self.sprite_draw_multiple_from_encoded_records(k, records)
            }
        };
        self.oam_state_mut().set_current_pointer(old_oam);
        self.oam_state_mut().set_current_extended_pointer(old_ext);
        if self.sprite_slot_view(k).pause() == 0 {
            self.yellow_stalfos_draw_head(k, &info);
            self.sprite_draw_shadow_for_small_bosses(k, &info);
        }
    }

    pub(super) fn yellow_stalfos_draw_head(&mut self, k: usize, info: &PrepOamCoordsRet) {
        if self.sprite_slot_view(k).graphics() == 10 || self.sprite_slot_view(k).b() == 0x80 {
            return;
        }
        let j = (self.sprite_slot_view(k).head_direction() & 3) as usize;
        let x = info
            .x
            .wrapping_add(self.sprite_slot_view(k).b() as i8 as i16 as u16);
        let y = info.y.wrapping_sub(self.sprite_slot_view(k).c() as u16);
        let charnum = YELLOW_STALFOS_HEAD_CHARS[j];
        let flags = YELLOW_STALFOS_HEAD_FLAGS[j] | info.flags;
        let oam = self.game_state.oam.current_pointer_usize();
        self.set_oam_helper0_at(oam, x, y, charnum, flags, 2);
    }

    pub(super) fn sprite_evil_barrier(&mut self, k: usize) {
        self.evil_barrier_draw(k);
        if self.sprite_slot_view(k).graphics() == 4 {
            return;
        }

        let graphics = (self.game_state.frame.frame_counter >> 1) & 3;
        self.sprite_slot_view_mut(k).set_graphics(graphics);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        // ROM $1D:F080 JSL $06:F2AA
        if self.sprite_check_damage_from_link(k) != 0
            && self.game_state.inventory.items.sword_type() < 2
        {
            self.sprite_slot_view_mut(k).set_hit_timer(0);
            self.sprite_attempt_damage_to_link_plus_recoil(k);
            if self.game_state.player.follower_link.blink_countdown() == 0 {
                self.follower_link_state_mut().set_electrocute_on_touch(64);
            }
        }

        let link_y = self.game_state.player.follower_link.y();
        let link_x = self.game_state.player.follower_link.x();
        let cur_y = self.game_state.sprites.workspace.current_sprite_y();
        let cur_x = self.game_state.sprites.workspace.current_sprite_x();
        if link_y.wrapping_sub(cur_y).wrapping_add(8) < 24
            && link_x.wrapping_sub(cur_x).wrapping_add(32) < 64
            && sign8(
                self.game_state
                    .player
                    .follower_link
                    .actual_y_velocity()
                    .wrapping_sub(1),
            )
        {
            {
                self.follower_link_state_mut().set_electrocute_on_touch(64);
                self.follower_link_state_mut().set_given_damage(2);
            }
            self.follower_link_state_mut().set_auxiliary_state(1);
            self.follower_link_state_mut().set_incapacitated_timer(12);
            self.follower_link_state_mut().set_actual_velocity_xy(0, 48);
        }
    }

    // -----------------------------------------------------------------
    // Local helpers (named with `_for_small_bosses` suffix to keep call sites
    // aligned with the C source). These route to canonical helpers when
    // available; remaining OAM/collision gaps stay conservative.
    // -----------------------------------------------------------------

    fn sprite_convert_velocity_to_angle_for_small_bosses(&mut self, xv: i8, yv: i8) -> u8 {
        Self::sprite_convert_velocity_to_angle(xv as u8, yv as u8, false)
    }

    /// The shadow draw updates the record it is given; these callers keep theirs.
    fn sprite_draw_shadow_for_small_bosses(&mut self, k: usize, info: &PrepOamCoordsRet) {
        let mut scratch = *info;
        self.sprite_draw_shadow_custom(k, &mut scratch, 10);
    }

}

#[cfg(test)]
#[path = "sprite_main_small_bosses_tests.rs"]
mod tests;
