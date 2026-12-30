//! Dungeon enemy, soldier, and trooper draw and behavior tables.

use crate::zelda_rtl::sprite::{large_sprite, small_sprite, DrawMultipleData};

// ---------------------------------------------------------------------------
// kChainBallTrooperHead_* from sprite_main.c:293-294.
// kFlailTrooperBody_* from sprite_main.c:295-336.
// kFlailTrooperWeapon_* from sprite_main.c:356-362.
// ---------------------------------------------------------------------------
pub(in crate::zelda_rtl::sprite_main_draw) const CHAIN_BALL_TROOPER_HEAD_CHARS: [u8; 4] = [2, 2, 0, 4];
pub(in crate::zelda_rtl::sprite_main_draw) const CHAIN_BALL_TROOPER_HEAD_FLAGS: [u8; 4] = [0x40, 0, 0, 0];
pub(in crate::zelda_rtl::sprite_main_draw) const CHAIN_BALL_TROOPER_BODY_CHAR_BY_STATE: [u8; 4] = [0x0d, 0x60, 0x22, 0x10];
pub(in crate::zelda_rtl::sprite_main_draw) const FLAIL_TROOPER_GRAPHICS: [u8; 32] = [
    0x10, 0x11, 0x12, 0x13, 0x10, 0x11, 0x12, 0x13, 6, 7, 8, 9, 6, 7, 8, 9, 0, 1, 2, 3, 0, 1, 4, 5,
    0x0a, 0x0b, 0x0c, 0x0d, 0x0a, 0x0b, 0x0e, 0x0f,
];
pub(in crate::zelda_rtl::sprite_main_draw) const FLAIL_TROOPER_BODY_X_OFFSETS: [i8; 72] = [
    -4, 4, 12, -4, 4, 13, -4, 4, 13, -4, 4, 13, -4, 4, 13, -4, 4, 13, 0, 0, 4, 0, 0, 5, 0, 0, 6, 0,
    0, 4, -4, 4, -6, -4, 4, -5, -4, 4, -5, -4, 4, -6, -4, 4, -5, -4, 4, -6, 0, 0, 4, 0, 0, 3, 0, 0,
    2, 0, 0, 4, 0, 0, 0, 0, 0, 0, -4, 4, 4, -4, 4, 4,
];
pub(in crate::zelda_rtl::sprite_main_draw) const FLAIL_TROOPER_BODY_Y_OFFSETS: [i8; 72] = [
    0, 0, -4, 0, 0, -4, 0, 0, -3, 0, 0, -2, 0, 0, -3, 0, 0, -2, 0, 0, 1, 0, 0, 1, 0, 0, 2, 0, 0, 2,
    0, 0, -2, 0, 0, -2, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0, 1, 0, 0, 1, 0, 0, 2, 0, 0, 2,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
pub(in crate::zelda_rtl::sprite_main_draw) const FLAIL_TROOPER_BODY_CHARS: [u8; 72] = [
    0x46, 6, 0x2f, 0x46, 6, 0x2f, 0x48, 0xd, 0x2f, 0x48, 0xd, 0x2f, 0x49, 0xc, 0x2f, 0x49, 0xc,
    0x2f, 8, 8, 0x2f, 8, 8, 0x2f, 0x22, 0x22, 0x2f, 0x22, 0x22, 0x2f, 0xa, 0x64, 0x2f, 0xa, 0x64,
    0x2f, 0x2c, 0x67, 0x2f, 0x2c, 0x67, 0x2f, 0x2d, 0x66, 0x2f, 0x2d, 0x66, 0x2f, 8, 8, 0x2f, 8, 8,
    0x2f, 0x22, 0x22, 0x2f, 0x22, 0x22, 0x2f, 0x62, 0x62, 0x62, 0x62, 0x62, 0x62, 0x46, 0x4b, 0x4b,
    0x69, 0x64, 0x64,
];
pub(in crate::zelda_rtl::sprite_main_draw) const FLAIL_TROOPER_BODY_FLAGS: [u8; 72] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x40, 0x40, 0, 0x40, 0x40, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0x40, 0x40, 0, 0x40, 0x40, 0, 0, 0x40, 0, 0, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40,
    0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0, 0,
    0, 0, 0x40, 0x40, 0, 0x40, 0x40,
];
pub(in crate::zelda_rtl::sprite_main_draw) const FLAIL_TROOPER_BODY_SIZES: [u8; 72] = [
    2, 2, 0, 2, 2, 0, 2, 2, 0, 2, 2, 0, 2, 2, 0, 2, 2, 0, 2, 2, 0, 2, 2, 0, 2, 2, 0, 2, 2, 0, 2, 2,
    0, 2, 2, 0, 2, 2, 0, 2, 2, 0, 2, 2, 0, 2, 2, 0, 2, 2, 0, 2, 2, 0, 2, 2, 0, 2, 2, 0, 2, 2, 2, 2,
    2, 2, 2, 2, 2, 2, 2, 2,
];
pub(in crate::zelda_rtl::sprite_main_draw) const FLAIL_TROOPER_BODY_SEGMENT_COUNTS: [u8; 24] = [
    2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1, 1, 1, 1,
];
pub(in crate::zelda_rtl::sprite_main_draw) const FLAIL_TROOPER_BODY_SPRITE_OFFSETS: [u8; 24] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 8, 8, 8, 8,
];
pub(in crate::zelda_rtl::sprite_main_draw) const FLAIL_TROOPER_CHAIN_SEGMENT_SCALES: [u8; 4] = [0x33, 0x66, 0x99, 0xcc];
pub(in crate::zelda_rtl::sprite_main_draw) const FLAIL_TROOPER_CHAIN_RADIUS_BY_FRAME: [u8; 32] = [
    0x10, 0x12, 0x14, 0x16, 0x18, 0x1a, 0x1c, 0x1e, 0x20, 0x22, 0x24, 0x26, 0x28, 0x2a, 0x2c, 0x2e,
    0x30, 0x2e, 0x2c, 0x2a, 0x28, 0x26, 0x24, 0x22, 0x20, 0x1e, 0x1c, 0x1a, 0x18, 0x16, 0x14, 0x12,
];
pub(in crate::zelda_rtl::sprite_main_draw) const FLAIL_TROOPER_WEAPON_X_CENTER_BY_DIRECTION: [i8; 4] = [4, 4, 12, -5];
pub(in crate::zelda_rtl::sprite_main_draw) const FLAIL_TROOPER_WEAPON_Y_CENTER_BY_DIRECTION: [i8; 4] = [-2, -2, -6, -4];
pub(in crate::zelda_rtl::sprite_main_draw) const FLAIL_TROOPER_ATTACK_DIRECTIONS: [u8; 4] = [3, 1, 2, 0];
pub(in crate::zelda_rtl::sprite_main_draw) const ROPE_GRAPHICS: [u8; 8] = [0, 0, 2, 3, 2, 3, 1, 1];
pub(in crate::zelda_rtl::sprite_main_draw) const ROPE_OAM_FLAGS: [u8; 8] = [0, 0x40, 0, 0, 0x40, 0x40, 0, 0x40];
pub(in crate::zelda_rtl::sprite_main_draw) const ROPE_FAST_GFX_BY_DIRECTION: [u8; 8] = [4, 5, 2, 3, 0, 1, 6, 7];
pub(in crate::zelda_rtl::sprite_main_draw) const ROPE_X_VELOCITIES: [i8; 8] = [8, -8, 0, 0, 16, -16, 0, 0];
pub(in crate::zelda_rtl::sprite_main_draw) const ROPE_Y_VELOCITIES: [i8; 8] = [0, 0, 8, -8, 0, 0, 0x10, -0x10];
pub(in crate::zelda_rtl::sprite_main_draw) const ROPE_IDLE_GFX_BY_DIRECTION: [u8; 4] = [2, 3, 1, 0];
pub(in crate::zelda_rtl::sprite_main_draw) const RECRUIT_X_VELOCITIES: [u8; 8] = [12, 244, 0, 0, 18, 238, 0, 0];
pub(in crate::zelda_rtl::sprite_main_draw) const RECRUIT_Y_VELOCITIES: [u8; 8] = [0, 0, 12, 244, 0, 0, 18, 238];

pub(in crate::zelda_rtl::sprite_main_draw) const METAL_BALL_LARGE_X_OFFSETS: [i8; 4] = [-8, 8, -8, 8];

pub(in crate::zelda_rtl::sprite_main_draw) const METAL_BALL_LARGE_Y_OFFSETS: [i8; 4] = [-8, -8, 8, 8];

pub(in crate::zelda_rtl::sprite_main_draw) const METAL_BALL_LARGE_CHARS: [u8; 8] = [0x84, 0x88, 0x88, 0x88, 0x86, 0x88, 0x88, 0x88];

pub(in crate::zelda_rtl::sprite_main_draw) const METAL_BALL_LARGE_FLAGS: [u8; 4] = [0, 0, 0xc0, 0x80];

pub(in crate::zelda_rtl::sprite_main_draw) const ENEMY_BOMB_EXPLOSION_X_OFFSETS: [i8; 16] =
    [-12, 12, -12, 12, -8, 8, -8, 8, -8, 8, -8, 8, 0, 0, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const ENEMY_BOMB_EXPLOSION_Y_OFFSETS: [i8; 16] =
    [-12, -12, 12, 12, -8, -8, 8, 8, -8, -8, 8, 8, 0, 0, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const ENEMY_BOMB_EXPLOSION_CHARS: [u8; 16] = [
    0x88, 0x88, 0x88, 0x88, 0x8a, 0x8a, 0x8a, 0x8a, 0x84, 0x84, 0x84, 0x84, 0x86, 0x86, 0x86, 0x86,
];

pub(in crate::zelda_rtl::sprite_main_draw) const ENEMY_BOMB_EXPLOSION_FLAGS: [u8; 16] = [
    0, 0x40, 0x80, 0xc0, 0, 0x40, 0x80, 0xc0, 0, 0x40, 0x80, 0xc0, 0, 0, 0, 0,
];

pub(in crate::zelda_rtl::sprite_main_draw) const SOLDIER_THROWING_DRAW_X_OFFSETS: [i8; 16] =
    [15, 7, 17, 9, -8, 0, -10, -2, 13, 13, 13, 13, -4, -4, -4, -4];

pub(in crate::zelda_rtl::sprite_main_draw) const SOLDIER_THROWING_DRAW_Y_OFFSETS: [i8; 16] = [
    -2, -2, -2, -2, -2, -2, -2, -2, 8, 0, 10, 2, -14, -6, -16, -8,
];

pub(in crate::zelda_rtl::sprite_main_draw) const SOLDIER_THROWING_DRAW_CHARS: [u8; 16] = [
    0x6f, 0x7f, 0x6f, 0x7f, 0x6f, 0x7f, 0x6f, 0x7f, 0x6e, 0x7e, 0x6e, 0x7e, 0x6e, 0x7e, 0x6e, 0x7e,
];

pub(in crate::zelda_rtl::sprite_main_draw) const SOLDIER_THROWING_DRAW_FLAGS: [u8; 16] = [
    0x40, 0x40, 0x40, 0x40, 0, 0, 0, 0, 0x80, 0x80, 0x80, 0x80, 0, 0, 0, 0,
];

pub(in crate::zelda_rtl::sprite_main_draw) const ARCHER_WEAPON_BASE_FRAME_BY_DIRECTION: [u8; 4] = [9, 3, 0, 6];

pub(in crate::zelda_rtl::sprite_main_draw) const ARCHER_SOLDIER_DRAW_X_OFFSETS: [i8; 48] = [
    -1, 7, 3, 3, -1, 7, 3, 3, -1, 7, 7, 7, -5, -5, -10, -2, -4, -4, -6, 2, -5, -5, -5, -5, 6, 14,
    11, 11, 6, 14, 11, 11, 6, 14, 14, 14, 11, 11, 18, 10, 12, 12, 14, 6, 11, 11, 11, 11,
];

pub(in crate::zelda_rtl::sprite_main_draw) const ARCHER_SOLDIER_DRAW_Y_OFFSETS: [i8; 48] = [
    7, 7, 3, 11, 6, 6, 1, 9, 7, 7, 7, 7, -2, 6, 2, 2, -2, 6, 2, 2, -2, 6, 6, 6, -6, -6, -12, -4,
    -6, -6, -9, -1, -6, -6, -6, -6, -2, 6, 2, 2, -2, 6, 2, 2, -2, 6, 6, 6,
];

pub(in crate::zelda_rtl::sprite_main_draw) const ARCHER_SOLDIER_DRAW_CHARS: [u8; 48] = [
    0xa, 0xa, 0x2a, 0x2b, 0x1a, 0x1a, 0x2a, 0x2b, 0xa, 0xa, 0xa, 0xa, 0xb, 0xb, 0x3d, 0x3a, 0x1b,
    0x1b, 0x3d, 0x3a, 0xb, 0xb, 0xb, 0xb, 0xa, 0xa, 0x2b, 0x2a, 0xa, 0xa, 0x2b, 0x2a, 0xa, 0xa,
    0xa, 0xa, 0xb, 0xb, 0x3d, 0x3a, 0x1b, 0x1b, 0x3d, 0x3a, 0xb, 0xb, 0xb, 0xb,
];

pub(in crate::zelda_rtl::sprite_main_draw) const ARCHER_SOLDIER_DRAW_FLAGS: [u8; 48] = [
    0xd, 0x4d, 8, 8, 0xd, 0x4d, 8, 8, 0xd, 0x4d, 0x4d, 0x4d, 0xd, 0x8d, 0x48, 0x48, 0xd, 0x8d,
    0x48, 0x48, 0xd, 0x8d, 0x8d, 0x8d, 0x8d, 0xcd, 0x88, 0x88, 0x8d, 0xcd, 0x88, 0x88, 0x8d, 0xcd,
    0xcd, 0xcd, 0x4d, 0xcd, 8, 8, 0x4d, 0xcd, 8, 8, 0x4d, 0xcd, 0xcd, 0xcd,
];

pub(in crate::zelda_rtl::sprite_main_draw) const STALFOS_KNIGHT_HEAD_CHARS: [u8; 4] = [0x66, 0x66, 0x46, 0x46];

pub(in crate::zelda_rtl::sprite_main_draw) const STALFOS_KNIGHT_HEAD_FLAGS: [u8; 4] = [0x40, 0, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const POE_DRAW_X_OFFSETS: [i8; 2] = [9, -1];

pub(in crate::zelda_rtl::sprite_main_draw) const POE_DRAW_CHARS: [u8; 4] = [0x7c, 0x80, 0xb7, 0x80];

pub(in crate::zelda_rtl::sprite_main_draw) const BARI_BURST_X_VELOCITIES: [u8; 16] = [
    0, 8, 11, 14, 16, 14, 11, 8, 0, 0xf8, 0xf5, 0xf2, 0xf0, 0xf2, 0xf5, 0xf8,
];

pub(in crate::zelda_rtl::sprite_main_draw) const BARI_BURST_Y_VELOCITIES: [u8; 16] = [
    0xf0, 0xf2, 0xf5, 0xf8, 0, 8, 11, 14, 16, 14, 11, 8, 0, 0xf7, 0xf5, 0xf2,
];

pub(in crate::zelda_rtl::sprite_main_draw) const BARI_GRAPHICS: [u8; 2] = [0, 3];

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const RED_BARI_DRAW_FRAMES: [[DrawMultipleData; 4]; 2] = RedBariPose {
        Extended => [
            small_sprite(0, 0, 0x22),
            small_sprite(8, 0, 0x22).flip_x(),
            small_sprite(0, 8, 0x32),
            small_sprite(8, 8, 0x32).flip_x(),
        ],
        Contracted => [
            small_sprite(0, 0, 0x23),
            small_sprite(8, 0, 0x23).flip_x(),
            small_sprite(0, 8, 0x33),
            small_sprite(8, 8, 0x33).flip_x(),
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const HARD_HAT_BEETLE_DRAW_FRAMES: [[DrawMultipleData; 2]; 2] = HardHatBeetlePose {
        ShellA => [large_sprite(0, -4, 0x40).toggle_bank(), large_sprite(0, 2, 0x42).toggle_bank()],
        ShellB => [large_sprite(0, -5, 0x40).toggle_bank(), large_sprite(0, 2, 0x44).toggle_bank()],
    };
}

pub(in crate::zelda_rtl::sprite_main_draw) const ENEMY_ARROW_X_VELOCITIES: [u8; 8] = [0, 0, 16, 16, 0, 0, 0xf0, 0xf0];

pub(in crate::zelda_rtl::sprite_main_draw) const ENEMY_ARROW_Y_VELOCITIES: [u8; 8] = [16, 16, 0, 0, 0xf0, 0xf0, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const ENEMY_ARROW_DIRECTIONS: [u8; 4] = [0, 2, 1, 3];

pub(in crate::zelda_rtl::sprite_main_draw) const ENEMY_ARROW_DRAW_X_OFFSETS: [i16; 8] = [-8, 0, 0, 8, 0, 0, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const ENEMY_ARROW_DRAW_Y_OFFSETS: [i16; 8] = [0, 0, 0, 0, -8, 0, 0, 8];

pub(in crate::zelda_rtl::sprite_main_draw) const ENEMY_ARROW_DRAW_CHARS: [u8; 32] = [
    0x3a, 0x3d, 0x3d, 0x3a, 0x2a, 0x2b, 0x2b, 0x2a, 0x7c, 0x6c, 0x6c, 0x7c, 0x7b, 0x6b, 0x6b, 0x7b,
    0x3a, 0x3b, 0x3b, 0x3a, 0x2a, 0x3c, 0x3c, 0x2a, 0x81, 0x80, 0x80, 0x81, 0x91, 0x90, 0x90, 0x91,
];

pub(in crate::zelda_rtl::sprite_main_draw) const ENEMY_ARROW_DRAW_FLAGS: [u8; 32] = [
    8, 8, 0x48, 0x48, 8, 8, 0x88, 0x88, 9, 0x49, 9, 0x49, 9, 0x89, 9, 0x89, 8, 0x88, 0xc8, 0x48, 8,
    8, 0x88, 0x88, 0x49, 0x49, 9, 9, 0x89, 0x89, 9, 9,
];

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const ARMOS_DRAW_FRAMES: [[DrawMultipleData; 2]; 1] = ArmosPose {
        Statue => [large_sprite(0, -16, 0xc0), large_sprite(0, 0, 0xe0)],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const FREEZOR_DRAW_FRAMES0: [[DrawMultipleData; 4]; 7] = Freezor0Pose {
        Silhouette => [
            large_sprite(-8, 0, 0xa6),
            large_sprite(8, 0, 0xa6).flip_x(),
            large_sprite(-8, 0, 0xa6),
            large_sprite(8, 0, 0xa6).flip_x(),
        ],
        ArmsUp => [
            large_sprite(-8, 0, 0xa6),
            large_sprite(8, 0, 0xa6).flip_x(),
            small_sprite(0, 11, 0xab),
            small_sprite(8, 11, 0xab).flip_x(),
        ],
        ArmsLeft => [
            large_sprite(-8, 0, 0xac),
            large_sprite(8, 0, 0xa8).flip_x(),
            small_sprite(0, 11, 0xba),
            small_sprite(8, 11, 0xbb),
        ],
        ArmsRight => [
            large_sprite(-8, 0, 0xa8),
            large_sprite(8, 0, 0xac).flip_x(),
            small_sprite(0, 11, 0xbb).flip_x(),
            small_sprite(8, 11, 0xba).flip_x(),
        ],
        WideGlow => [
            small_sprite(0, 2, 0xae),
            small_sprite(8, 2, 0xae).flip_x(),
            small_sprite(0, 10, 0xbe),
            small_sprite(8, 10, 0xbe).flip_x(),
        ],
        SmallGlow => [
            small_sprite(0, 4, 0xaf),
            small_sprite(8, 4, 0xaf).flip_x(),
            small_sprite(0, 12, 0xbf),
            small_sprite(8, 12, 0xbf).flip_x(),
        ],
        Spark => [
            small_sprite(0, 8, 0xaa),
            small_sprite(8, 8, 0xaa).flip_x(),
            small_sprite(0, 8, 0xaa),
            small_sprite(8, 8, 0xaa).flip_x(),
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const FREEZOR_DRAW_FRAMES1: [[DrawMultipleData; 8]; 1] = Freezor1Pose {
        Glow => [
            small_sprite(0, 0, 0xae),
            small_sprite(8, 0, 0xae).flip_x(),
            small_sprite(0, 8, 0xbe),
            small_sprite(8, 8, 0xbe).flip_x(),
            small_sprite(-2, 0, 0xae),
            small_sprite(10, 0, 0xae).flip_x(),
            small_sprite(-2, 8, 0xbe),
            small_sprite(10, 8, 0xbe).flip_x(),
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const ROPA_DRAW_FRAMES: [[DrawMultipleData; 3]; 4] = RopaPose {
        CurlA => [small_sprite(0, -8, 0x26), small_sprite(8, -8, 0x27), large_sprite(0, 0, 0x08)],
        CurlB => [small_sprite(0, -8, 0x36), small_sprite(8, -8, 0x37), large_sprite(0, 0, 0x0a)],
        CurlC => [
            small_sprite(0, -8, 0x27).flip_x(),
            small_sprite(8, -8, 0x26).flip_x(),
            large_sprite(0, 0, 0x08).flip_x(),
        ],
        CurlD => [
            small_sprite(0, -8, 0x37).flip_x(),
            small_sprite(8, -8, 0x36).flip_x(),
            large_sprite(0, 0, 0x08).flip_x(),
        ],
    };
}

pub(in crate::zelda_rtl::sprite_main_draw) const ZORO_X_VELOCITIES: [i8; 4] = [16, -16, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const WIZZROBE_BEAM_XY_VELOCITIES: [i8; 6] = [32, -32, 0, 0, 32, -32];

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const STAL_DRAW_FRAMES: [[DrawMultipleData; 2]; 3] = StalPose {
        SkullA => [large_sprite(0, 0, 0x44), small_sprite(4, 11, 0x70)],
        SkullB => [large_sprite(0, 0, 0x44), small_sprite(4, 12, 0x70)],
        SkullC => [large_sprite(0, 0, 0x44), small_sprite(4, 13, 0x70)],
    };
}

pub(in crate::zelda_rtl::sprite_main_draw) const GIBO_OAM_FLAGS: [u8; 4] = [0, 0x40, 0xc0, 0x80];

pub(in crate::zelda_rtl::sprite_main_draw) const GIBO_ALT_OAM_FLAGS: [u8; 2] = [11, 7];

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const GIBO_DRAW_FRAMES: [[DrawMultipleData; 4]; 8] = GiboPose {
        SpinA => [
            large_sprite(4, -4, 0x8a).flip_x(),
            small_sprite(-4, -4, 0x8f).flip_x(),
            small_sprite(12, 12, 0x8e).flip_x(),
            large_sprite(-4, 4, 0x8c).flip_x(),
        ],
        SpinB => [
            large_sprite(4, -4, 0xaa).flip_x(),
            small_sprite(-4, -4, 0x9f).flip_x(),
            small_sprite(12, 12, 0x9e).flip_x(),
            large_sprite(-4, 4, 0xac).flip_x(),
        ],
        SpinC => [
            large_sprite(3, -3, 0xaa).flip_x(),
            small_sprite(-3, -3, 0x9f).flip_x(),
            small_sprite(11, 11, 0x9e).flip_x(),
            large_sprite(-3, 3, 0xac).flip_x(),
        ],
        SpinD => [
            large_sprite(3, -3, 0x8a).flip_x(),
            small_sprite(-3, -3, 0x8f).flip_x(),
            small_sprite(11, 11, 0x8e).flip_x(),
            large_sprite(-3, 3, 0x8c).flip_x(),
        ],
        SpinE => [
            large_sprite(-3, -4, 0x8a),
            small_sprite(13, -4, 0x8f),
            small_sprite(-3, 12, 0x8e),
            large_sprite(5, 4, 0x8c),
        ],
        SpinF => [
            large_sprite(-3, -4, 0xaa),
            small_sprite(13, -4, 0x9f),
            small_sprite(-3, 12, 0x9e),
            large_sprite(5, 4, 0xac),
        ],
        SpinG => [
            large_sprite(-2, -3, 0xaa),
            small_sprite(12, -3, 0x9f),
            small_sprite(-2, 11, 0x9e),
            large_sprite(4, 3, 0xac),
        ],
        SpinH => [
            large_sprite(-2, -3, 0x8a),
            small_sprite(12, -3, 0x8f),
            small_sprite(-2, 11, 0x8e),
            large_sprite(4, 3, 0x8c),
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const LASER_EYE_DRAW_FRAMES: [[DrawMultipleData; 3]; 8] = LaserEyePose {
        LeftClosed => [
            small_sprite(8, -4, 0xc8).flip_x(),
            small_sprite(8, 4, 0xd8).flip_x(),
            small_sprite(8, 12, 0xc8).flip_x().flip_y(),
        ],
        LeftOpen => [
            small_sprite(8, -4, 0xc9).flip_x(),
            small_sprite(8, 4, 0xd9).flip_x(),
            small_sprite(8, 12, 0xc9).flip_x().flip_y(),
        ],
        RightClosed => [small_sprite(0, -4, 0xc8), small_sprite(0, 4, 0xd8), small_sprite(0, 12, 0xc8).flip_y()],
        RightOpen => [small_sprite(0, -4, 0xc9), small_sprite(0, 4, 0xd9), small_sprite(0, 12, 0xc9).flip_y()],
        BottomClosed => [small_sprite(-4, 8, 0xd6), small_sprite(4, 8, 0xd7), small_sprite(12, 8, 0xd6).flip_x()],
        BottomOpen => [small_sprite(-4, 8, 0xc6), small_sprite(4, 8, 0xc7), small_sprite(12, 8, 0xc6).flip_x()],
        Unknown6 => [
            small_sprite(-4, 0, 0xd6).flip_y(),
            small_sprite(4, 0, 0xd7).flip_y(),
            small_sprite(12, 0, 0xd6).flip_x().flip_y(),
        ],
        Unknown7 => [
            small_sprite(-4, 0, 0xc6).flip_y(),
            small_sprite(4, 0, 0xc7).flip_y(),
            small_sprite(12, 0, 0xc6).flip_x().flip_y(),
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const GIBDO_DRAW_FRAMES: [[DrawMultipleData; 2]; 12] = GibdoPose {
        FrontA => [large_sprite(0, -9, 0x80), large_sprite(0, 0, 0x8a)],
        FrontB => [large_sprite(0, -8, 0x80), large_sprite(0, 1, 0x8a).flip_x()],
        FrontC => [large_sprite(0, -9, 0x82), large_sprite(0, 0, 0x8c)],
        FrontD => [large_sprite(0, -8, 0x82), large_sprite(0, 0, 0x8e)],
        LeftA => [large_sprite(0, -9, 0x84), large_sprite(0, 0, 0xa0)],
        LeftB => [large_sprite(0, -8, 0x84), large_sprite(0, 1, 0xa0).flip_x()],
        LeftC => [large_sprite(0, -9, 0x86), large_sprite(0, 0, 0xa2)],
        Unknown7 => [large_sprite(0, -9, 0x88), large_sprite(0, 0, 0xa4)],
        RightA => [large_sprite(0, -9, 0x88).flip_x(), large_sprite(0, 0, 0xa4).flip_x()],
        RightB => [large_sprite(0, -9, 0x82).flip_x(), large_sprite(0, 0, 0x8c).flip_x()],
        RightC => [large_sprite(0, -9, 0x86).flip_x(), large_sprite(0, 0, 0xa2).flip_x()],
        RightD => [large_sprite(0, -8, 0x82).flip_x(), large_sprite(0, 1, 0x8e).flip_x()],
    };
}

pub(in crate::zelda_rtl::sprite_main_draw) const CHOMP_Z_VELOCITY_TARGETS: [i8; 2] = [8, -8];

pub(in crate::zelda_rtl::sprite_main_draw) const CHOMP_X_VELOCITY_TARGETS: [i8; 4] = [16, -16, 28, -28];

pub(in crate::zelda_rtl::sprite_main_draw) const RAT_GRAPHICS_BY_ANIM_STATE: [u8; 16] =
    [0, 0, 3, 3, 1, 2, 4, 5, 1, 2, 4, 5, 0, 0, 3, 3];

pub(in crate::zelda_rtl::sprite_main_draw) const RAT_IDLE_ANIM_STATES: [u8; 8] = [10, 11, 6, 7, 2, 3, 14, 15];

pub(in crate::zelda_rtl::sprite_main_draw) const RAT_RUN_ANIM_STATES: [u8; 8] = [8, 9, 4, 5, 0, 1, 12, 13];

pub(in crate::zelda_rtl::sprite_main_draw) const RAT_WALL_TURN_DIRECTIONS: [u8; 4] = [2, 3, 1, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const KEESE_ATTACK_START_PHASES: [i8; 4] = [2, 10, 6, 14];

pub(in crate::zelda_rtl::sprite_main_draw) const KEESE_ATTACK_X_VELOCITIES: [i8; 16] = [
    0, 8, 11, 14, 16, 14, 11, 8, 0, -8, -11, -14, -16, -14, -11, -8,
];

pub(in crate::zelda_rtl::sprite_main_draw) const KEESE_ATTACK_Y_VELOCITIES: [i8; 16] = [
    -16, -14, -11, -8, 0, 8, 11, 14, 16, 14, 11, 8, 0, -9, -11, -14,
];

// Remaining Rat, Keese, and Soldier-B behavior tables promoted from sprite_main_draw.rs.
pub(in crate::zelda_rtl::sprite_main_draw) const RAT_OAM_FLIP_BY_ANIM_STATE: [u8; 16] = [
    0, 0x40, 0, 0x40, 0, 0, 0, 0, 0x40, 0x40, 0x40, 0x40, 0x80, 0xc0, 0x80, 0xc0,
];

pub(in crate::zelda_rtl::sprite_main_draw) const KEESE_ORBIT_DIRECTION_STEPS: [i8; 2] = [1, -1];

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const WALL_MASTER_DRAW_FRAMES: [[DrawMultipleData; 4]; 2] = WallMasterPose {
        Open => [
            large_sprite(-4, 0, 0xa6).toggle_bank(),
            small_sprite(12, 0, 0xaa).toggle_bank(),
            small_sprite(-4, 16, 0xba).toggle_bank(),
            large_sprite(4, 8, 0xa8).toggle_bank(),
        ],
        Closed => [
            large_sprite(-4, 0, 0xab).toggle_bank(),
            small_sprite(12, 0, 0xaf).toggle_bank(),
            small_sprite(-4, 16, 0xbf).toggle_bank(),
            large_sprite(4, 8, 0xad).toggle_bank(),
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const WIZZROBE_DRAW_FRAMES: [[DrawMultipleData; 3]; 8] = WizzrobePose {
        FrontA => [small_sprite(0, -8, 0xb2), small_sprite(8, -8, 0xb3), large_sprite(0, 0, 0x88)],
        FrontB => [small_sprite(0, -8, 0xb2), small_sprite(8, -8, 0xb3), large_sprite(0, 0, 0x86)],
        LeftA => [small_sprite(0, -8, 0xb2), small_sprite(8, -8, 0xb3), large_sprite(0, 0, 0x8c)],
        LeftB => [small_sprite(0, -8, 0xb2), small_sprite(8, -8, 0xb3), large_sprite(0, 0, 0x8a)],
        RightA => [small_sprite(0, -8, 0xb2), small_sprite(8, -8, 0xb3), large_sprite(0, 0, 0x8c).flip_x()],
        RightB => [small_sprite(0, -8, 0xb2), small_sprite(8, -8, 0xb3), large_sprite(0, 0, 0x8a).flip_x()],
        BackA => [small_sprite(0, -8, 0xb2), small_sprite(8, -8, 0xb3), large_sprite(0, 0, 0xa4)],
        BackB => [small_sprite(0, -8, 0xb2), small_sprite(8, -8, 0xb3), large_sprite(0, 0, 0x8e)],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const STALFOS_BONE_DRAW_FRAMES: [[DrawMultipleData; 2]; 4] = StalfosBonePose {
        DiagonalDownA => [small_sprite(-4, -2, 0x2f).flip_y(), small_sprite(4, 2, 0x2f).flip_x()],
        DiagonalUpA => [small_sprite(-4, 2, 0x2f), small_sprite(4, -2, 0x2f).flip_x().flip_y()],
        DiagonalUpB => [small_sprite(2, -4, 0x3f).flip_x(), small_sprite(-2, 4, 0x3f).flip_y()],
        DiagonalDownB => [small_sprite(-2, -4, 0x3f), small_sprite(2, 4, 0x3f).flip_x().flip_y()],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const STALFOS_DRAW_FRAMES: [[DrawMultipleData; 3]; 12] = StalfosPose {
        @parts {
            let body = large_sprite(0, 0, 0x06);
            let step = large_sprite(0, 1, 0x06).flip_x();
            let side_head = large_sprite(0, -10, 0x02);
            let side_body = large_sprite(0, 0, 0x0e);
            let mirrored_head = large_sprite(0, -10, 0x02).flip_x();
            let mirrored_lower = large_sprite(0, 0, 0x08).flip_x();
            let lower = large_sprite(0, 0, 0x08);
            let crouched_body = large_sprite(0, 0, 0x0a);
            let crouched_head = large_sprite(0, -6, 0x04);
        }
        WalkDownA => [large_sprite(0, -10, 0x00), body, body],
        WalkDownB => [large_sprite(0, -9, 0x00), step, step],
        WalkUpA => [large_sprite(0, -10, 0x04), body, body],
        WalkUpB => [large_sprite(0, -9, 0x04), step, step],
        WalkLeftA => [side_head, small_sprite(5, 5, 0x2e), large_sprite(0, 0, 0x24)],
        WalkLeftB => [side_head, side_body, side_body],
        WalkRightA => [mirrored_head, small_sprite(3, 5, 0x2e).flip_x(), large_sprite(0, 0, 0x24).flip_x()],
        WalkRightB => [mirrored_head, large_sprite(0, 0, 0x0e).flip_x(), side_body],
        CrouchA => [large_sprite(2, -8, 0x02).flip_x(), mirrored_lower, mirrored_lower],
        CrouchB => [large_sprite(-2, -8, 0x02), lower, lower],
        CrouchC => [large_sprite(0, -6, 0x00), crouched_body, crouched_body],
        CrouchD => [crouched_body, crouched_head, crouched_head],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const STALFOS_KNIGHT_DRAW_FRAMES: [[DrawMultipleData; 5]; 7] = StalfosKnightPose {
        SwordUp => [
            small_sprite(-4, -8, 0x64),
            large_sprite(-4, 0, 0x61),
            large_sprite(4, 0, 0x62),
            small_sprite(-3, 16, 0x74),
            small_sprite(11, 16, 0x74).flip_x(),
        ],
        SwordOut => [
            small_sprite(-4, -7, 0x64),
            large_sprite(-4, 1, 0x61),
            large_sprite(4, 1, 0x62),
            small_sprite(-3, 16, 0x65),
            small_sprite(11, 16, 0x65).flip_x(),
        ],
        SwordDiagonal => [
            large_sprite(-4, -8, 0x48),
            large_sprite(4, -8, 0x49),
            large_sprite(-4, 8, 0x4b),
            large_sprite(4, 8, 0x4c),
            large_sprite(4, 8, 0x4c),
        ],
        CrumbleStart => [
            large_sprite(-4, 8, 0x68),
            large_sprite(4, 8, 0x69),
            large_sprite(4, 8, 0x69),
            large_sprite(4, 8, 0x69),
            large_sprite(4, 8, 0x69),
        ],
        Unknown4 => [
            small_sprite(12, -7, 0x64).flip_x(),
            large_sprite(-4, 1, 0x62).flip_x(),
            large_sprite(4, 1, 0x61).flip_x(),
            small_sprite(-3, 16, 0x65),
            small_sprite(11, 16, 0x65).flip_x(),
        ],
        Unknown5 => [
            small_sprite(12, -8, 0x64).flip_x(),
            large_sprite(-4, 0, 0x62).flip_x(),
            large_sprite(4, 0, 0x61).flip_x(),
            small_sprite(-3, 16, 0x74),
            small_sprite(11, 16, 0x74).flip_x(),
        ],
        Unknown6 => [
            large_sprite(-4, -8, 0x49).flip_x(),
            large_sprite(4, -8, 0x48).flip_x(),
            large_sprite(-4, 8, 0x4c).flip_x(),
            large_sprite(4, 8, 0x4b).flip_x(),
            large_sprite(4, 8, 0x4b).flip_x(),
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const BABUSU_DRAW_FRAMES: [[DrawMultipleData; 2]; 20] = BabusuPose {
        Spark => [
            small_sprite(0, 4, 0x80).toggle_bank().xor_palette(1).flip_x(),
            small_sprite(0, 4, 0x80).toggle_bank().xor_palette(1).flip_x(),
        ],
        Cross => [
            small_sprite(0, 4, 0xb6).toggle_bank().xor_palette(1).flip_x(),
            small_sprite(0, 4, 0xb6).toggle_bank().xor_palette(1).flip_x(),
        ],
        TwinSparks => [
            small_sprite(0, 4, 0xb7).toggle_bank().xor_palette(1).flip_x(),
            small_sprite(8, 4, 0x80).toggle_bank().xor_palette(1),
        ],
        SparkAndCross => [
            small_sprite(0, 4, 0x80).toggle_bank().xor_palette(1).flip_x(),
            small_sprite(8, 4, 0xb6).toggle_bank().xor_palette(1),
        ],
        LargeSpark => [
            small_sprite(8, 4, 0xb7).toggle_bank().xor_palette(1),
            small_sprite(8, 4, 0xb7).toggle_bank().xor_palette(1),
        ],
        SmallSpark => [
            small_sprite(8, 4, 0x80).toggle_bank().xor_palette(1),
            small_sprite(8, 4, 0x80).toggle_bank().xor_palette(1),
        ],
        Unknown6 => [
            small_sprite(4, 0, 0x80).toggle_bank().xor_palette(1).flip_y(),
            small_sprite(4, 0, 0x80).toggle_bank().xor_palette(1).flip_y(),
        ],
        Unknown7 => [
            small_sprite(4, 0, 0xb6).toggle_bank().xor_palette(1).flip_y(),
            small_sprite(4, 0, 0xb6).toggle_bank().xor_palette(1).flip_y(),
        ],
        Unknown8 => [
            small_sprite(4, 0, 0xb7).toggle_bank().xor_palette(1).flip_y(),
            small_sprite(4, 8, 0x80).toggle_bank().xor_palette(1),
        ],
        Unknown9 => [
            small_sprite(4, 0, 0x80).toggle_bank().xor_palette(1).flip_y(),
            small_sprite(4, 8, 0xb6).toggle_bank().xor_palette(1),
        ],
        Unknown10 => [
            small_sprite(4, 8, 0xb7).toggle_bank().xor_palette(1),
            small_sprite(4, 8, 0xb7).toggle_bank().xor_palette(1),
        ],
        Unknown11 => [
            small_sprite(4, 8, 0x80).toggle_bank().xor_palette(1),
            small_sprite(4, 8, 0x80).toggle_bank().xor_palette(1),
        ],
        ShadowDownA => [large_sprite(0, -8, 0x4e).xor_palette(5), large_sprite(0, 0, 0x5e).xor_palette(5)],
        ShadowDownB => [
            large_sprite(0, -8, 0x4e).xor_palette(5).flip_x(),
            large_sprite(0, 0, 0x5e).xor_palette(5).flip_x(),
        ],
        Unknown14 => [large_sprite(8, 0, 0x6c).xor_palette(5), large_sprite(0, 0, 0x6b).xor_palette(5)],
        Unknown15 => [
            large_sprite(8, 0, 0x6c).xor_palette(5).flip_y(),
            large_sprite(0, 0, 0x6b).xor_palette(5).flip_y(),
        ],
        ShadowUpA => [
            large_sprite(0, 8, 0x4e).xor_palette(5).flip_y(),
            large_sprite(0, 0, 0x5e).xor_palette(5).flip_y(),
        ],
        ShadowUpB => [
            large_sprite(0, 8, 0x4e).xor_palette(5).flip_x().flip_y(),
            large_sprite(0, 0, 0x5e).xor_palette(5).flip_x().flip_y(),
        ],
        Unknown18 => [
            large_sprite(-8, 0, 0x6c).xor_palette(5).flip_x(),
            large_sprite(0, 0, 0x6b).xor_palette(5).flip_x(),
        ],
        Unknown19 => [
            large_sprite(-8, 0, 0x6c).xor_palette(5).flip_x().flip_y(),
            large_sprite(0, 0, 0x6b).xor_palette(5).flip_x().flip_y(),
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const GORIYA_DRAW_FRAMES_2: [[DrawMultipleData; 1]; 3] = Goriya2Pose {
        Tip => [small_sprite(10, 4, 0x77).flip_x()],
        Unknown1 => [small_sprite(-2, 4, 0x77)],
        Unknown2 => [small_sprite(4, 4, 0x76)],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const GORIYA_DRAW_FRAMES: [&[DrawMultipleData]; 10] = GoriyaPose {
        FrontA => &[
            large_sprite(-4, -8, 0x44),
            small_sprite(12, -8, 0x44).flip_x(),
            small_sprite(-4, 8, 0x64),
            large_sprite(4, 0, 0x54).flip_x(),
        ],
        FrontB => &[
            large_sprite(-4, -8, 0x44),
            small_sprite(12, -8, 0x44).flip_x(),
            small_sprite(-4, 8, 0x74).flip_x(),
            large_sprite(4, 0, 0x62).flip_x(),
        ],
        FrontC => &[
            small_sprite(-4, -8, 0x44),
            large_sprite(4, -8, 0x44).flip_x(),
            large_sprite(-4, 0, 0x62),
            small_sprite(12, 8, 0x64).flip_x(),
        ],
        BackA => &[
            large_sprite(-4, -8, 0x46),
            small_sprite(12, -8, 0x46).flip_x(),
            small_sprite(-4, 8, 0x66),
            large_sprite(4, 0, 0x56).flip_x(),
        ],
        BackB => &[
            large_sprite(-4, -8, 0x46),
            small_sprite(12, -8, 0x46).flip_x(),
            small_sprite(-4, 8, 0x75).flip_x(),
            large_sprite(4, 0, 0x6a).flip_x(),
        ],
        BackC => &[
            small_sprite(-4, -8, 0x46),
            large_sprite(4, -8, 0x46).flip_x(),
            large_sprite(-4, 0, 0x6a),
            small_sprite(12, 8, 0x75),
        ],
        LeftA => &[large_sprite(-2, -8, 0x4e), large_sprite(0, 0, 0x6c)],
        LeftB => &[large_sprite(-2, -7, 0x4e), large_sprite(0, 0, 0x6e)],
        RightA => &[large_sprite(2, -8, 0x4e).flip_x(), large_sprite(0, 0, 0x6c).flip_x()],
        RightB => &[large_sprite(2, -7, 0x4e).flip_x(), large_sprite(0, 0, 0x6e).flip_x()],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const SPIKE_TRAP_DRAW_FRAMES: [[DrawMultipleData; 4]; 1] = SpikeTrapPose {
        Spikes => [
            large_sprite(-8, -8, 0xc4),
            large_sprite(8, -8, 0xc4).flip_x(),
            large_sprite(-8, 8, 0xc4).flip_y(),
            large_sprite(8, 8, 0xc4).flip_x().flip_y(),
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const EYEGORE_DRAW_FRAMES: [[DrawMultipleData; 4]; 12] = EyegorePose {
        EyeClosed => [
            large_sprite(-4, -4, 0xa2),
            large_sprite(4, -4, 0xa2).flip_x(),
            large_sprite(-4, 4, 0x9c),
            large_sprite(4, 4, 0x9c).flip_x(),
        ],
        EyeHalfOpen => [
            large_sprite(-4, -4, 0xa4),
            large_sprite(4, -4, 0xa4).flip_x(),
            large_sprite(-4, 4, 0x9c),
            large_sprite(4, 4, 0x9c).flip_x(),
        ],
        EyeOpen => [
            large_sprite(-4, -4, 0x8c),
            large_sprite(4, -4, 0x8c).flip_x(),
            large_sprite(-4, 4, 0x9c),
            large_sprite(4, 4, 0x9c).flip_x(),
        ],
        FrontA => [
            large_sprite(-4, -3, 0x8c),
            small_sprite(12, -3, 0x8c).flip_x(),
            small_sprite(-4, 13, 0xbc),
            large_sprite(4, 5, 0x8a).flip_x(),
        ],
        FrontB => [
            small_sprite(-4, -3, 0x8c),
            large_sprite(4, -3, 0x8c).flip_x(),
            large_sprite(-4, 5, 0x8a),
            small_sprite(12, 13, 0xbc).flip_x(),
        ],
        LeftA => [
            large_sprite(0, -4, 0xaa),
            large_sprite(0, 4, 0xa6),
            large_sprite(0, -4, 0xaa),
            large_sprite(0, 4, 0xa6),
        ],
        LeftB => [
            large_sprite(0, -3, 0xaa),
            large_sprite(0, 4, 0xa8),
            large_sprite(0, -3, 0xaa),
            large_sprite(0, 4, 0xa8),
        ],
        RightA => [
            large_sprite(0, -4, 0xaa).flip_x(),
            large_sprite(0, 4, 0xa6).flip_x(),
            large_sprite(0, -4, 0xaa).flip_x(),
            large_sprite(0, 4, 0xa6).flip_x(),
        ],
        RightB => [
            large_sprite(0, -3, 0xaa).flip_x(),
            large_sprite(0, 4, 0xa8).flip_x(),
            large_sprite(0, -3, 0xaa).flip_x(),
            large_sprite(0, 4, 0xa8).flip_x(),
        ],
        BackA => [
            large_sprite(-4, -4, 0x8e),
            large_sprite(4, -4, 0x8e).flip_x(),
            large_sprite(-4, 4, 0x9e),
            large_sprite(4, 4, 0x9e).flip_x(),
        ],
        BackB => [
            large_sprite(-4, -3, 0x8e),
            small_sprite(12, -3, 0x8e).flip_x(),
            small_sprite(-4, 13, 0xbd),
            large_sprite(4, 5, 0xa0).flip_x(),
        ],
        BackC => [
            small_sprite(-4, -3, 0x8e),
            large_sprite(4, -3, 0x8e).flip_x(),
            large_sprite(-4, 5, 0xa0),
            small_sprite(12, 13, 0xbd).flip_x(),
        ],
    };
}

pub(in crate::zelda_rtl::sprite_main_draw) const STALFOS_DRAW_CHARS: [u8; 4] = [2, 2, 0, 4];

pub(in crate::zelda_rtl::sprite_main_draw) const STALFOS_DRAW_FLAGS: [u8; 4] = [0x70, 0x30, 0x30, 0x30];

pub(in crate::zelda_rtl::sprite_main_draw) const TUTORIAL_SOLDIER_DRAW_X_OFFSETS: [i16; 20] = [
    4, 0, -6, -6, 2, 0, 0, -7, -7, -7, 0, 0, 0x0f, 0x0f, 0x0f, 6, 0x0e, -4, 4, 0,
];

pub(in crate::zelda_rtl::sprite_main_draw) const TUTORIAL_SOLDIER_DRAW_Y_OFFSETS: [i16; 20] = [
    0, -10, -4, 12, 12, 0, -9, -11, -3, 5, 0, -9, -11, -3, 5, -11, 5, 0, 0, -9,
];

pub(in crate::zelda_rtl::sprite_main_draw) const TUTORIAL_SOLDIER_DRAW_CHARS: [u8; 20] = [
    0x46, 0x40, 0, 0x28, 0x29, 0x4e, 0x42, 0x39, 0x2a, 0x3a, 0x4e, 0x42, 0x39, 0x2a, 0x3a, 0x26,
    0x38, 0x64, 0x64, 0x44,
];

pub(in crate::zelda_rtl::sprite_main_draw) const TUTORIAL_SOLDIER_DRAW_FLAGS: [u8; 20] = [
    0x40, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x40, 0x40, 0x40, 0x40, 0x40, 0, 0x40, 0, 0x40, 0,
];

pub(in crate::zelda_rtl::sprite_main_draw) const TUTORIAL_SOLDIER_DRAW_BIG: [u8; 20] =
    [2, 2, 2, 0, 0, 2, 2, 0, 0, 0, 2, 2, 0, 0, 0, 2, 0, 2, 2, 2];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_D3_STAL_STAL_GFX: [u8; 5] = [2, 2, 1, 0, 1];


pub(in crate::zelda_rtl::sprite_main_draw) const PSYCHO_TROOPER_DRAW_SHADOW: [u8; 4] = [0x0c, 0x0c, 0x0a, 0x0a];

pub(in crate::zelda_rtl::sprite_main_draw) const JAVELIN_TROOPER_DRAW_SHADOW: [u8; 4] = [0x0c, 0x0c, 0x0a, 0x0a];

pub(in crate::zelda_rtl::sprite_main_draw) const BUSH_JAVELIN_SOLDIER_DRAW_SHADOW: [u8; 4] = [0x0c, 0x0c, 0x0a, 0x0a];

pub(in crate::zelda_rtl::sprite_main_draw) const ARCHER_SOLDIER_DRAW_WEAPON_OAM_OFFS: [u8; 4] = [0, 0, 0, 16];

pub(in crate::zelda_rtl::sprite_main_draw) const ARCHER_SOLDIER_DRAW_HEAD_OAM_OFFS: [u8; 4] = [16, 16, 16, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const ARCHER_SOLDIER_DRAW_BODY_OAM_OFFS: [u8; 4] = [20, 20, 20, 4];

pub(in crate::zelda_rtl::sprite_main_draw) const ARCHER_SOLDIER_DRAW_SHADOW: [u8; 4] = [0x0c, 0x0c, 0x0a, 0x0a];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_48_RED_JAVELIN_GUARD_LOCAL_GRAPHICS: [u8; 4] = [12, 0, 18, 8];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_48_RED_JAVELIN_GUARD_DIR_LOCK: [u8; 4] = [3, 2, 0, 1];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_46_BLUE_ARCHER_LOCAL_GRAPHICS: [u8; 4] = [8, 0, 12, 5];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_46_BLUE_ARCHER_DIR_LOCK: [u8; 4] = [3, 2, 0, 1];

pub(in crate::zelda_rtl::sprite_main_draw) const CHAIN_BALL_TROOPER_DRAW_SHADOW: [u8; 4] = [0x0c, 0x0c, 0x0a, 0x0a];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_63_DEBIRANDO_PIT_OPENING_GFX: [u8; 4] = [5, 4, 3, 3];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_63_DEBIRANDO_PIT_CLOSING_GFX: [u8; 4] = [3, 3, 4, 5];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_64_DEBIRANDO_EMERGE_GFX: [u8; 2] = [1, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_64_DEBIRANDO_SUBMERGE_GFX: [u8; 2] = [0, 1];

pub(in crate::zelda_rtl::sprite_main_draw) const DEBIRANDO_PIT_DRAW_X_OFFSETS: [i16; 24] = [
    -8, 8, -8, 8, -8, 8, -8, 8, -8, 8, -8, 8, 0, 8, 0, 8, 0, 8, 0, 8, -8, 8, -8, 8,
];

pub(in crate::zelda_rtl::sprite_main_draw) const DEBIRANDO_PIT_DRAW_Y_OFFSETS: [i16; 24] = [
    -8, -8, 8, 8, -8, -8, 8, 8, -8, -8, 8, 8, 0, 0, 8, 8, 0, 0, 8, 8, -8, -8, 8, 8,
];

pub(in crate::zelda_rtl::sprite_main_draw) const DEBIRANDO_PIT_DRAW_CHARS: [u8; 24] = [
    4, 4, 4, 4, 0x22, 0x22, 0x22, 0x22, 2, 2, 2, 2, 0x29, 0x29, 0x29, 0x29, 0x39, 0x39, 0x39, 0x39,
    0x2a, 0x2a, 0x2a, 0x2a,
];

pub(in crate::zelda_rtl::sprite_main_draw) const DEBIRANDO_PIT_DRAW_FL: [u8; 24] = [
    0, 0x40, 0x80, 0xc0, 0, 0x40, 0x80, 0xc0, 0, 0x40, 0x80, 0xc0, 0, 0x40, 0x80, 0xc0, 0, 0x40,
    0x80, 0xc0, 0, 0x40, 0x80, 0xc0,
];

pub(in crate::zelda_rtl::sprite_main_draw) const DEBIRANDO_PIT_DRAW_BIG: [u8; 6] = [2, 2, 2, 0, 0, 2];

pub(in crate::zelda_rtl::sprite_main_draw) const DEBIRANDO_DRAW_X_OFFSETS: [i8; 16] =
    [0, 8, 0, 8, 0, 0, 0, 8, 0, 0, 0, 0, 0, 0, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const DEBIRANDO_DRAW_Y_OFFSETS: [i8; 16] =
    [2, 2, 6, 6, -2, -2, 6, 6, -4, -4, -4, -4, -4, -4, -4, -4];

pub(in crate::zelda_rtl::sprite_main_draw) const DEBIRANDO_DRAW_CHARS: [u8; 16] = [
    0, 0, 0xd8, 0xd8, 0, 0, 0xd9, 0xd9, 0, 0, 0, 0, 0x20, 0x20, 0x20, 0x20,
];

pub(in crate::zelda_rtl::sprite_main_draw) const DEBIRANDO_DRAW_FL: [u8; 16] =
    [1, 0x41, 0, 0x40, 1, 1, 0, 0x40, 1, 1, 1, 1, 1, 1, 1, 1];

pub(in crate::zelda_rtl::sprite_main_draw) const DEBIRANDO_DRAW_BIG: [u8; 16] = [0, 0, 0, 0, 2, 2, 0, 0, 2, 2, 2, 2, 2, 2, 2, 2];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_02_STALFOS_HEAD_OAM_FLAGS: [u8; 4] = [0, 0, 0, 0x40];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_02_STALFOS_HEAD_LOCAL_GRAPHICS: [u8; 4] = [0, 1, 2, 1];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_18_MINI_MOLDORM_LOCAL_X_VELOCITIES: [i8; 16] = [
    24, 22, 17, 9, 0, -9, -17, -22, -24, -22, -17, -9, 0, 9, 17, 22,
];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_18_MINI_MOLDORM_LOCAL_Y_VELOCITIES: [i8; 16] = [
    0, 9, 17, 22, 24, 22, 17, 9, 0, -9, -17, -22, -24, -22, -17, -9,
];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_18_MINI_MOLDORM_NEXT_DIR: [u8; 16] =
    [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_13_MINI_HELMASAUR_LOCAL_GRAPHICS: [u8; 8] = [3, 4, 3, 4, 2, 2, 5, 5];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_13_MINI_HELMASAUR_OAM_FLAGS: [u8; 8] = [0x40, 0x40, 0, 0, 0, 0x40, 0x40, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_19_POE_ACCEL: [i8; 4] = [1, -1, 2, -2];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_19_POE_OAM_FLAGS: [u8; 2] = [0x40, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_19_POE_LOCAL_Y_VELOCITIES: [i8; 2] = [8, -8];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_6_D_RAT_LOCAL_X_VELOCITIES: [i8; 4] = [24, -24, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_6_D_RAT_LOCAL_Y_VELOCITIES: [i8; 4] = [0, 0, 24, -24];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_7_C_GREEN_STALFOS_DIRECTIONS: [u8; 4] = [4, 6, 0, 2];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_7_C_GREEN_STALFOS_OAM_FLAGS: [u8; 4] = [0x40, 0, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_7_C_GREEN_STALFOS_LOCAL_GRAPHICS: [u8; 4] = [0, 0, 1, 2];

pub(in crate::zelda_rtl::sprite_main_draw) const CHAIN_CHOMP_DRAW_LOCAL_GRAPHICS: [u8; 16] =
    [0, 1, 2, 3, 3, 3, 2, 1, 0, 0, 0, 4, 4, 4, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const CHAIN_CHOMP_DRAW_OAM_FLAGS: [u8; 16] = [
    0x40, 0x40, 0x40, 0x40, 0, 0, 0, 0, 0, 0, 0, 0, 0x40, 0x40, 0x40, 0x40,
];

pub(in crate::zelda_rtl::sprite_main_draw) const BUSH_SOLDIER_COMMON_DRAW_Y_OFFSETS: [i8; 14] =
    [8, 8, 8, 8, 2, 8, 0, 8, -3, 8, -3, 8, -3, 8];

pub(in crate::zelda_rtl::sprite_main_draw) const BUSH_SOLDIER_COMMON_DRAW_CHARS: [u8; 14] = [
    0x20, 0x20, 0x20, 0x20, 0x40, 0x20, 0x40, 0x20, 0x40, 0x20, 0x42, 0x20, 0x42, 0x20,
];

pub(in crate::zelda_rtl::sprite_main_draw) const BUSH_SOLDIER_COMMON_DRAW_FLAGS: [u8; 14] =
    [9, 3, 0x49, 0x43, 9, 3, 0x49, 0x43, 9, 3, 0x49, 0x43, 9, 3];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_23_RED_BARI_BARI_IDLE_X_VELOCITIES: [u8; 2] = [8, 0xf8];

pub(in crate::zelda_rtl::sprite_main_draw) const ZOL_DRAW_OAM_FLAGS: [u8; 4] = [0, 0, 0x40, 0x40];

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const ZOL_DRAW_FRAMES: [[DrawMultipleData; 2]; 4] = ZolPose {
        ShadowA => [
            small_sprite(0, 8, 0x6c).toggle_bank().xor_palette(1),
            small_sprite(8, 8, 0x6d).toggle_bank().xor_palette(1),
        ],
        ShadowB => [small_sprite(0, 8, 0x60), small_sprite(8, 8, 0x70)],
        SmallBlob => [small_sprite(0, 8, 0x70).flip_x(), small_sprite(8, 8, 0x60).flip_x()],
        Unknown3 => [large_sprite(0, 0, 0x40), large_sprite(0, 0, 0x40)],
    };
}

pub(in crate::zelda_rtl::sprite_main_draw) const BOMB_TROOPER_DRAW_ARM_X_OFFSETS: [i8; 8] = [-1, 1, 2, 0, 9, 9, -8, -8];

pub(in crate::zelda_rtl::sprite_main_draw) const BOMB_TROOPER_DRAW_ARM_Y_OFFSETS: [i8; 8] =
    [-12, -12, -12, -12, -16, -14, -12, -14];
