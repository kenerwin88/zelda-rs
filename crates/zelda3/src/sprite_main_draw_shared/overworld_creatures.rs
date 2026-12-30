//! Overworld enemy, aquatic creature, and wildlife draw and behavior tables.

use crate::zelda_rtl::sprite::{large_sprite, small_sprite, DrawMultipleData};
pub(in crate::zelda_rtl::sprite_main_draw) const FEATURE_GAME_CHANGING_BUG_FIXES_DRAW: u32 = 16384;
pub(in crate::zelda_rtl::sprite_main_draw) const ZORA_SURFACING_GRAPHICS: [u8; 16] =
    [4, 3, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 0, 0];
pub(in crate::zelda_rtl::sprite_main_draw) const THROWABLE_SCENERY_CHARS: [u8; 12] = [
    0x42, 0x44, 0x46, 0, 0x46, 0x44, 0x42, 0x44, 0x44, 0, 0x46, 0x44,
];
pub(in crate::zelda_rtl::sprite_main_draw) const THROWABLE_SCENERY_FLAGS: [u8; 9] = [0x0c, 0x0c, 0x0c, 0, 0, 0, 0xb0, 0x08, 0xb4];

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const WATER_RIPPLE_DRAW_FRAMES: [[DrawMultipleData; 2]; 3] = WaterRipplePose {
        RippleA => [small_sprite(0, 10, 0xd8).toggle_bank(), small_sprite(8, 10, 0xd8).toggle_bank().flip_x()],
        RippleB => [small_sprite(0, 10, 0xd9).toggle_bank(), small_sprite(8, 10, 0xd9).toggle_bank().flip_x()],
        RippleC => [small_sprite(0, 10, 0xda).toggle_bank(), small_sprite(8, 10, 0xda).toggle_bank().flip_x()],
    };
}

pub(in crate::zelda_rtl::sprite_main_draw) const WATER_RIPPLE_CYCLE: [WaterRipplePose; 4] = {
    use WaterRipplePose::*;
    [RippleA, RippleB, RippleC, RippleB]
};

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const BOMBER_PELLET_DRAW_FRAMES: [[DrawMultipleData; 3]; 5] = BomberPelletPose {
        Embers => [
            small_sprite(-11, 0, 0x9b).toggle_bank(),
            small_sprite(0, -8, 0x9b).toggle_bank().flip_x().flip_y(),
            small_sprite(6, 6, 0x9b).toggle_bank().flip_x(),
        ],
        SmallBurst => [
            large_sprite(-15, -6, 0x8a).toggle_bank(),
            large_sprite(-4, -14, 0x8a).toggle_bank(),
            large_sprite(2, 0, 0x8a).toggle_bank(),
        ],
        LargeBurst => [
            large_sprite(-15, -6, 0x86).toggle_bank(),
            large_sprite(-4, -14, 0x86).toggle_bank(),
            large_sprite(2, 0, 0x86).toggle_bank(),
        ],
        Fireball => [
            large_sprite(-4, -4, 0x86).toggle_bank(),
            large_sprite(-4, -4, 0x86).toggle_bank(),
            large_sprite(-4, -4, 0x86).toggle_bank(),
        ],
        Flash => [
            large_sprite(-4, -4, 0xaa).toggle_bank(),
            large_sprite(-4, -4, 0xaa).toggle_bank(),
            large_sprite(-4, -4, 0xaa).toggle_bank(),
        ],
    };
}

pub(in crate::zelda_rtl::sprite_main_draw) const PIKIT_TONGUE_LENGTH_MULTIPLIERS: [u8; 4] = [0x33, 0x66, 0x99, 0xcc];

pub(in crate::zelda_rtl::sprite_main_draw) const PIKIT_TONGUE_DRAW_CHARS: [u8; 8] =
    [0xee, 0xfd, 0xed, 0xfd, 0xee, 0xfd, 0xed, 0xfd];

pub(in crate::zelda_rtl::sprite_main_draw) const PIKIT_TONGUE_DRAW_FLAGS: [u8; 8] = [0, 0, 0, 0x40, 0x40, 0xc0, 0x80, 0x80];

pub(in crate::zelda_rtl::sprite_main_draw) const PIKIT_GRABBED_ITEM_X_OFFSETS: [i8; 20] = [
    -4, 4, -4, 4, 0, 8, 0, 8, 0, 8, 0, 8, 0, 8, 0, 8, -4, 4, -4, 4,
];

pub(in crate::zelda_rtl::sprite_main_draw) const PIKIT_GRABBED_ITEM_Y_OFFSETS: [i8; 20] = [
    -4, -4, 4, 4, -4, -4, 4, 4, -4, -4, 4, 4, -4, -4, 4, 4, -4, -4, 4, 4,
];

pub(in crate::zelda_rtl::sprite_main_draw) const PIKIT_GRABBED_ITEM_CHARS: [u8; 20] = [
    0x6e, 0x6f, 0x7e, 0x7f, 0x63, 0x7c, 0x73, 0x7c, 0xb, 0x7c, 0x1b, 0x7c, 0xec, 0xf9, 0xfc, 0xf9,
    0xea, 0xeb, 0xfa, 0xfb,
];

pub(in crate::zelda_rtl::sprite_main_draw) const PIKIT_GRABBED_ITEM_FLAGS: [u8; 5] = [0x24, 0x24, 0x28, 0x29, 0x2f];

pub(in crate::zelda_rtl::sprite_main_draw) const CRAB_DRAW_X_OFFSETS: [i16; 4] = [-8, 8, -8, 8];

pub(in crate::zelda_rtl::sprite_main_draw) const CRAB_DRAW_CHARS: [u8; 4] = [0x8e, 0x8e, 0xae, 0xae];

pub(in crate::zelda_rtl::sprite_main_draw) const CRAB_DRAW_FLAGS: [u8; 4] = [0, 0x40, 0, 0x40];

pub(in crate::zelda_rtl::sprite_main_draw) const OCTOROCK_DRAW_X_OFFSETS: [i8; 9] = [8, 0, 4, 8, 0, 4, 9, -1, 4];

pub(in crate::zelda_rtl::sprite_main_draw) const OCTOROCK_DRAW_Y_OFFSETS: [i8; 9] = [6, 6, 9, 6, 6, 9, 6, 6, 9];

pub(in crate::zelda_rtl::sprite_main_draw) const OCTOROCK_DRAW_CHARS: [u8; 9] =
    [0xbb, 0xbb, 0xba, 0xab, 0xab, 0xaa, 0xa9, 0xa9, 0xb9];

pub(in crate::zelda_rtl::sprite_main_draw) const OCTOROCK_DRAW_FLAGS: [u8; 9] =
    [0x65, 0x25, 0x25, 0x65, 0x25, 0x25, 0x65, 0x25, 0x25];

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const BOULDER_DRAW_FRAMES: [[DrawMultipleData; 4]; 4] = BoulderPose {
        RollA => [
            large_sprite(-8, -8, 0xcc).toggle_bank(),
            large_sprite(8, -8, 0xce).toggle_bank(),
            large_sprite(-8, 8, 0xec).toggle_bank(),
            large_sprite(8, 8, 0xee).toggle_bank(),
        ],
        RollB => [
            large_sprite(-8, -8, 0xce).toggle_bank().flip_x(),
            large_sprite(8, -8, 0xcc).toggle_bank().flip_x(),
            large_sprite(-8, 8, 0xee).toggle_bank().flip_x(),
            large_sprite(8, 8, 0xec).toggle_bank().flip_x(),
        ],
        RollC => [
            large_sprite(-8, -8, 0xee).toggle_bank().flip_x().flip_y(),
            large_sprite(8, -8, 0xec).toggle_bank().flip_x().flip_y(),
            large_sprite(-8, 8, 0xce).toggle_bank().flip_x().flip_y(),
            large_sprite(8, 8, 0xcc).toggle_bank().flip_x().flip_y(),
        ],
        RollD => [
            large_sprite(-8, -8, 0xec).toggle_bank().flip_y(),
            large_sprite(8, -8, 0xee).toggle_bank().flip_y(),
            large_sprite(-8, 8, 0xcc).toggle_bank().flip_y(),
            large_sprite(8, 8, 0xce).toggle_bank().flip_y(),
        ],
    };
}

pub(in crate::zelda_rtl::sprite_main_draw) const ZAZAK_DRAW_CHARS: [u8; 8] = [0x82, 0x82, 0x80, 0x84, 0x88, 0x88, 0x86, 0x84];

pub(in crate::zelda_rtl::sprite_main_draw) const ZAZAK_DRAW_FLAGS: [u8; 8] = [0x40, 0, 0, 0, 0x40, 0, 0, 0];

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const ZAZAK_DRAW_FRAMES: [[DrawMultipleData; 3]; 8] = ZazakPose {
        FrontA => [large_sprite(0, -8, 0x08), large_sprite(-4, 0, 0xa0), large_sprite(4, 0, 0xa1)],
        FrontB => [
            large_sprite(0, -7, 0x08),
            large_sprite(-4, 1, 0xa1).flip_x(),
            large_sprite(4, 1, 0xa0).flip_x(),
        ],
        BackA => [large_sprite(0, -8, 0x0e), large_sprite(-4, 0, 0xa3), large_sprite(4, 0, 0xa4)],
        BackB => [
            large_sprite(0, -7, 0x0e),
            large_sprite(-4, 1, 0xa4).flip_x(),
            large_sprite(4, 1, 0xa3).flip_x(),
        ],
        LeftA => [large_sprite(0, -9, 0x0c), large_sprite(0, 0, 0xa6), large_sprite(0, 0, 0xa6)],
        LeftB => [large_sprite(0, -8, 0x0c), large_sprite(0, 0, 0xa8), large_sprite(0, 0, 0xa8)],
        RightA => [
            large_sprite(0, -9, 0x0c).flip_x(),
            large_sprite(0, 0, 0xa6).flip_x(),
            large_sprite(0, 0, 0xa6).flip_x(),
        ],
        RightB => [
            large_sprite(0, -8, 0x0c).flip_x(),
            large_sprite(0, 0, 0xa8).flip_x(),
            large_sprite(0, 0, 0xa8).flip_x(),
        ],
    };
}

pub(in crate::zelda_rtl::sprite_main_draw) const LEEVER_DRAW_COUNTS: [u8; 14] = [1, 1, 1, 3, 3, 3, 3, 3, 3, 1, 1, 1, 1, 1];

pub(in crate::zelda_rtl::sprite_main_draw) const LEEVER_DRAW_X_OFFSETS: [i8; 56] = [
    2, 6, 6, 6, 0, 8, 8, 8, 0, 8, 8, 8, 0, 8, 0, 8, 0, 8, 0, 8, 0, 0, 0, 8, 0, 0, 0, 8, 0, 0, 0, 8,
    0, 0, 0, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];

pub(in crate::zelda_rtl::sprite_main_draw) const LEEVER_DRAW_Y_OFFSETS: [i8; 56] = [
    8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 5, 5, 8, 8, 5, 5, 8, 8, 2, 2, 8, 8, 1, 1, 8, 8, 0, 0, 8, 8,
    -1, -1, 8, 8, 8, -2, -2, 0, 8, -2, -2, 0, 8, -2, -2, 0, 8, -2, -2, 0, 8, -2, -2, 0,
];

pub(in crate::zelda_rtl::sprite_main_draw) const LEEVER_DRAW_CHARS: [u8; 56] = [
    0x28, 0x28, 0x28, 0x28, 0x28, 0x28, 0x28, 0x28, 0x38, 0x38, 0x38, 0x38, 8, 9, 0x28, 0x28, 8, 9,
    0xd9, 0xd9, 8, 8, 0xd8, 0xd8, 8, 8, 0xda, 0xda, 6, 6, 0xd9, 0xd9, 0x26, 0x26, 0xd8, 0xd8, 0x6c,
    6, 6, 0, 0x6c, 0x26, 0x26, 0, 0x6c, 6, 6, 0, 0x6c, 0x26, 0x26, 0, 0x6c, 8, 8, 0,
];

pub(in crate::zelda_rtl::sprite_main_draw) const LEEVER_DRAW_FLAGS: [u8; 56] = [
    1, 0x41, 0x41, 0x41, 1, 0x41, 0x41, 0x41, 1, 0x41, 0x41, 0x41, 1, 1, 1, 0x41, 1, 1, 0, 0x40, 1,
    1, 0, 0x40, 1, 1, 0, 0x40, 1, 1, 0, 0x40, 0, 1, 0, 0x40, 6, 0x41, 0x41, 0, 6, 0x41, 0x41, 0, 6,
    1, 1, 0, 6, 1, 1, 0, 6, 1, 1, 0,
];

pub(in crate::zelda_rtl::sprite_main_draw) const LEEVER_DRAW_SIZES: [u8; 56] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 2, 0, 0, 2, 2, 0, 0, 2, 2, 0, 0,
    2, 2, 0, 0, 2, 2, 2, 0, 2, 2, 2, 0, 2, 2, 2, 0, 2, 2, 2, 0, 2, 2, 2, 0,
];

// Shared world, item, and enemy draw tables promoted from sprite_main_draw.rs method bodies.
pub(in crate::zelda_rtl::sprite_main_draw) const SURFACE_XY: [i8; 8] = [-32, -24, -16, -8, 8, 16, 24, 32];

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const FISH_DRAW_FRAMES: [[DrawMultipleData; 2]; 8] = FishPose {
        Unknown0 => [small_sprite(-4, 8, 0x5e).xor_palette(2), small_sprite(4, 8, 0x5f).xor_palette(2)],
        Unknown1 => [
            small_sprite(-4, 8, 0x5e).xor_palette(2).flip_y(),
            small_sprite(4, 8, 0x5f).xor_palette(2).flip_y(),
        ],
        HorizontalA => [
            small_sprite(-4, 8, 0x5f).xor_palette(2).flip_x(),
            small_sprite(4, 8, 0x5e).xor_palette(2).flip_x(),
        ],
        HorizontalB => [
            small_sprite(-4, 8, 0x5f).xor_palette(2).flip_x().flip_y(),
            small_sprite(4, 8, 0x5e).xor_palette(2).flip_x().flip_y(),
        ],
        VerticalA => [small_sprite(0, 0, 0x61).xor_palette(2), small_sprite(0, 8, 0x71).xor_palette(2)],
        VerticalB => [
            small_sprite(0, 0, 0x61).xor_palette(2).flip_x(),
            small_sprite(0, 8, 0x71).xor_palette(2).flip_x(),
        ],
        VerticalC => [
            small_sprite(0, 0, 0x71).xor_palette(2).flip_y(),
            small_sprite(0, 8, 0x61).xor_palette(2).flip_y(),
        ],
        VerticalD => [
            small_sprite(0, 0, 0x71).xor_palette(2).flip_x().flip_y(),
            small_sprite(0, 8, 0x61).xor_palette(2).flip_x().flip_y(),
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const FISH_DRAW_FRAMES2: [[DrawMultipleData; 3]; 3] = Fish2Pose {
        ShadowA => [
            small_sprite(-2, 11, 0x38).xor_palette(2),
            small_sprite(0, 11, 0x38).xor_palette(2),
            small_sprite(2, 11, 0x38).xor_palette(2),
        ],
        ShadowB => [
            small_sprite(-1, 11, 0x38).xor_palette(2),
            small_sprite(0, 11, 0x38).xor_palette(2),
            small_sprite(1, 11, 0x38).xor_palette(2),
        ],
        ShadowC => [
            small_sprite(0, 11, 0x38).xor_palette(2),
            small_sprite(0, 11, 0x38).xor_palette(2),
            small_sprite(0, 11, 0x38).xor_palette(2),
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const CHIMNEY_SMOKE_DRAW_FRAMES: [[DrawMultipleData; 4]; 2] = ChimneySmokePose {
        LargePuff => [
            small_sprite(0, 0, 0x86),
            small_sprite(8, 0, 0x87),
            small_sprite(0, 8, 0x96),
            small_sprite(8, 8, 0x97),
        ],
        SmallPuff => [
            small_sprite(1, 1, 0x86),
            small_sprite(7, 1, 0x87),
            small_sprite(1, 7, 0x96),
            small_sprite(7, 7, 0x97),
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const VULTURE_DRAW_FRAMES: [[DrawMultipleData; 2]; 4] = VulturePose {
        WingsUp => [large_sprite(-8, 0, 0x86), large_sprite(8, 0, 0x86).flip_x()],
        WingsOut => [large_sprite(-8, 0, 0x80), large_sprite(8, 0, 0x80).flip_x()],
        WingsDown => [large_sprite(-8, 0, 0x82), large_sprite(8, 0, 0x82).flip_x()],
        WingsFolded => [large_sprite(-8, 0, 0x84), large_sprite(8, 0, 0x84).flip_x()],
    };
}

pub(in crate::zelda_rtl::sprite_main_draw) const RAVEN_ASCEND_TIMERS: [u8; 2] = [16, 248];

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const BOMBER_DRAW_FRAMES: [[DrawMultipleData; 2]; 11] = BomberPose {
        LeftA => [large_sprite(0, 0, 0xc6).flip_x(), large_sprite(0, 0, 0xc6).flip_x()],
        LeftB => [large_sprite(0, 0, 0xc4).flip_x(), large_sprite(0, 0, 0xc4).flip_x()],
        RightA => [large_sprite(0, 0, 0xc6), large_sprite(0, 0, 0xc6)],
        RightB => [large_sprite(0, 0, 0xc4), large_sprite(0, 0, 0xc4)],
        WingsUpA => [large_sprite(-8, 0, 0xc0), large_sprite(8, 0, 0xc0).flip_x()],
        WingsDownA => [large_sprite(-8, 0, 0xc2), large_sprite(8, 0, 0xc2).flip_x()],
        WingsUpB => [large_sprite(-8, 0, 0xe0), large_sprite(8, 0, 0xe0).flip_x()],
        WingsDownB => [large_sprite(-8, 0, 0xe2), large_sprite(8, 0, 0xe2).flip_x()],
        WingsOut => [large_sprite(-8, 0, 0xe4), large_sprite(8, 0, 0xe4).flip_x()],
        LeftC => [large_sprite(0, 0, 0xe6).flip_x(), large_sprite(0, 0, 0xe6).flip_x()],
        LeftD => [large_sprite(0, 0, 0xe6), large_sprite(0, 0, 0xe6)],
    };
}

pub(in crate::zelda_rtl::sprite_main_draw) const SWAMOLA_TARGET_X_OFFSETS: [i8; 9] = [0, 0, 32, 32, 32, 0, -32, -32, -32];

pub(in crate::zelda_rtl::sprite_main_draw) const SWAMOLA_TARGET_Y_OFFSETS: [i8; 9] = [0, -32, -32, 0, 32, 32, 32, 0, -32];

pub(in crate::zelda_rtl::sprite_main_draw) const OCTOROK_SPIT_POSE_BY_DELAY: [u8; 20] =
    [0, 2, 2, 2, 1, 1, 1, 0, 0, 0, 0, 0, 2, 2, 2, 2, 2, 1, 1, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const FOUR_WAY_OCTOROK_SPIT_POSE_BY_DELAY: [u8; 10] = [2, 2, 2, 2, 2, 2, 2, 2, 1, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const HINOX_RANDOM_DIRECTIONS: [u8; 8] = [2, 3, 3, 2, 0, 1, 1, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const HINOX_BOMB_X_OFFSETS: [i8; 4] = [8, -8, -13, 13];

pub(in crate::zelda_rtl::sprite_main_draw) const HINOX_BOMB_Y_OFFSETS: [i8; 4] = [-11, -11, -16, -16];

pub(in crate::zelda_rtl::sprite_main_draw) const HINOX_BOMB_X_VELOCITIES: [i8; 4] = [24, -24, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const HINOX_BOMB_Y_VELOCITIES: [i8; 4] = [0, 0, 24, -24];

pub(in crate::zelda_rtl::sprite_main_draw) const VULTURE_GRAPHICS: [u8; 4] = [1, 2, 3, 2];

pub(in crate::zelda_rtl::sprite_main_draw) const DEAD_ROCK_GRAPHICS: [u8; 9] = [0, 1, 0, 1, 2, 2, 3, 3, 4];

pub(in crate::zelda_rtl::sprite_main_draw) const DEAD_ROCK_OAM_FLAGS: [u8; 9] = [0x40, 0x40, 0, 0, 0, 0x40, 0, 0x40, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const DEAD_ROCK_X_VELOCITIES: [u8; 4] = [32, 0xe0, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const DEAD_ROCK_Y_VELOCITIES: [u8; 4] = [0, 0, 32, 0xe0];

pub(in crate::zelda_rtl::sprite_main_draw) const CUCCO_CALM_CIRCLE_X_VELOCITIES: [i8; 16] = [
    0, 8, 11, 14, 16, 14, 11, 8, 0, -8, -11, -14, -16, -14, -11, -8,
];

pub(in crate::zelda_rtl::sprite_main_draw) const CUCCO_CALM_CIRCLE_Y_VELOCITIES: [i8; 16] = [
    -16, -14, -11, -8, 0, 8, 11, 14, 16, 14, 11, 8, 0, -9, -11, -14,
];

pub(in crate::zelda_rtl::sprite_main_draw) const ALTAR_ZELDA_HEAD_FLAGS: [u8; 4] = [0x40, 0, 0, 0];

// Generic DrawMultipleData tables promoted from sprite_main_draw.rs draw helpers.
sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_CATFISH_SPLASH_OF_WATER_DRAW_FRAMES: [[DrawMultipleData; 2]; 4] = SpriteCatfishSplashOfWaterPose {
        Droplets => [small_sprite(-8, -4, 0x80), small_sprite(18, -7, 0x80)],
        Spray => [small_sprite(-5, -2, 0xbf), small_sprite(15, -4, 0xaf).flip_x()],
        TallSplash => [large_sprite(0, -4, 0xe7), large_sprite(0, -4, 0xe7)],
        WideSplash => [large_sprite(0, -4, 0xc0), large_sprite(0, -4, 0xc0)],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const SWAMOLA_RIPPLES_DRAW_FRAMES: [[DrawMultipleData; 2]; 4] = SwamolaRipplesPose {
        RippleA => [small_sprite(0, 4, 0xd8), small_sprite(8, 4, 0xd8).flip_x()],
        RippleB => [small_sprite(0, 4, 0xd9), small_sprite(8, 4, 0xd9).flip_x()],
        RippleC => [small_sprite(0, 4, 0xda), small_sprite(8, 4, 0xda).flip_x()],
        RippleD => [small_sprite(0, 4, 0xd9), small_sprite(8, 4, 0xd9).flip_x()],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const CUKEMAN_DRAW_FRAMES: [[DrawMultipleData; 3]; 6] = CukemanPose {
        EyesCenter => [
            small_sprite(0, 0, 0xf3).toggle_bank(),
            small_sprite(7, 0, 0xf3).toggle_bank().flip_x(),
            small_sprite(4, 7, 0xe0).toggle_bank().xor_palette(3),
        ],
        EyesRight => [
            small_sprite(-1, 2, 0xf3).toggle_bank(),
            small_sprite(6, 1, 0xf3).toggle_bank().flip_x(),
            small_sprite(4, 8, 0xe0).toggle_bank().xor_palette(3),
        ],
        EyesLeft => [
            small_sprite(1, 1, 0xf3).toggle_bank(),
            small_sprite(8, 2, 0xf3).toggle_bank().flip_x(),
            small_sprite(4, 8, 0xe0).toggle_bank().xor_palette(3),
        ],
        Unknown3 => [
            small_sprite(-2, 0, 0xf3).toggle_bank(),
            small_sprite(10, 0, 0xf3).toggle_bank().flip_x(),
            small_sprite(4, 7, 0xe0).toggle_bank().xor_palette(3),
        ],
        Unknown4 => [
            small_sprite(0, 0, 0xf3).toggle_bank(),
            small_sprite(8, 0, 0xf3).toggle_bank().flip_x(),
            small_sprite(4, 6, 0xe0).toggle_bank().xor_palette(3),
        ],
        Unknown5 => [
            small_sprite(-5, 0, 0xf3).toggle_bank(),
            small_sprite(16, 0, 0xf3).toggle_bank().flip_x(),
            small_sprite(4, 8, 0xe0).toggle_bank().xor_palette(3),
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const SNAP_DRAGON_DRAW_FRAMES: [[DrawMultipleData; 4]; 8] = SnapDragonPose {
        TurnA => [
            small_sprite(4, -8, 0x8f),
            small_sprite(12, -8, 0x9f),
            large_sprite(-4, 0, 0x8c),
            large_sprite(4, 0, 0x8d),
        ],
        TurnB => [
            small_sprite(4, -8, 0x2b),
            small_sprite(12, -8, 0x3b),
            large_sprite(-4, 0, 0x28),
            large_sprite(4, 0, 0x29),
        ],
        TurnC => [
            small_sprite(-4, -8, 0x3c),
            small_sprite(4, -8, 0x3d),
            large_sprite(-4, 0, 0xaa),
            large_sprite(4, 0, 0xab),
        ],
        TurnD => [
            small_sprite(-4, -8, 0x3e),
            small_sprite(4, -8, 0x3f),
            large_sprite(-4, 0, 0xad),
            large_sprite(4, 0, 0xae),
        ],
        TurnE => [
            small_sprite(-4, -8, 0x9f).flip_x(),
            small_sprite(4, -8, 0x8f).flip_x(),
            large_sprite(-4, 0, 0x8d).flip_x(),
            large_sprite(4, 0, 0x8c).flip_x(),
        ],
        TurnF => [
            small_sprite(-4, -8, 0x3b).flip_x(),
            small_sprite(4, -8, 0x2b).flip_x(),
            large_sprite(-4, 0, 0x29).flip_x(),
            large_sprite(4, 0, 0x28).flip_x(),
        ],
        TurnG => [
            small_sprite(4, -8, 0x3d).flip_x(),
            small_sprite(12, -8, 0x3c).flip_x(),
            large_sprite(-4, 0, 0xab).flip_x(),
            large_sprite(4, 0, 0xaa).flip_x(),
        ],
        TurnH => [
            small_sprite(4, -8, 0x3f).flip_x(),
            small_sprite(12, -8, 0x3e).flip_x(),
            large_sprite(-4, 0, 0xae).flip_x(),
            large_sprite(4, 0, 0xad).flip_x(),
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const LYNEL_DRAW_FRAMES: [[DrawMultipleData; 3]; 11] = LynelPose {
        LeftA => [large_sprite(-5, -11, 0xcc), large_sprite(-4, 0, 0xe4), large_sprite(4, 0, 0xe5)],
        LeftB => [large_sprite(-5, -10, 0xcc), large_sprite(-4, 0, 0xe7), large_sprite(4, 0, 0xe8)],
        LeftC => [large_sprite(-5, -11, 0xc8), large_sprite(-4, 0, 0xe4), large_sprite(4, 0, 0xe5)],
        RightA => [
            large_sprite(5, -11, 0xcc).flip_x(),
            large_sprite(-4, 0, 0xe5).flip_x(),
            large_sprite(4, 0, 0xe4).flip_x(),
        ],
        RightB => [
            large_sprite(5, -10, 0xcc).flip_x(),
            large_sprite(-4, 0, 0xe8).flip_x(),
            large_sprite(4, 0, 0xe7).flip_x(),
        ],
        RightC => [
            large_sprite(5, -11, 0xc8).flip_x(),
            large_sprite(-4, 0, 0xe8).flip_x(),
            large_sprite(4, 0, 0xe7).flip_x(),
        ],
        FrontA => [large_sprite(0, -9, 0xce), large_sprite(-4, 0, 0xea), large_sprite(4, 0, 0xeb)],
        Unknown7 => [
            large_sprite(0, -9, 0xce),
            large_sprite(-4, 0, 0xeb).flip_x(),
            large_sprite(4, 0, 0xea).flip_x(),
        ],
        FrontB => [large_sprite(0, -9, 0xca), large_sprite(-4, 0, 0xeb).flip_x(), large_sprite(4, 0, 0xeb)],
        Unknown9 => [large_sprite(0, -14, 0xc6), large_sprite(-4, 0, 0xed), large_sprite(4, 0, 0xee)],
        Unknown10 => [
            large_sprite(0, -14, 0xc6),
            large_sprite(-4, 0, 0xee).flip_x(),
            large_sprite(4, 0, 0xed).flip_x(),
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const KYAMERON_DRAW_FRAMES: [[DrawMultipleData; 4]; 7] = KyameronPose {
        TallDrop => [
            small_sprite(1, 8, 0xb4),
            small_sprite(7, 8, 0xb5),
            small_sprite(4, -3, 0x86),
            large_sprite(0, -13, 0xa2).flip_y(),
        ],
        ShortDrop => [
            small_sprite(2, 8, 0xb4),
            small_sprite(6, 8, 0xb5),
            small_sprite(4, -6, 0x96),
            large_sprite(0, -20, 0xa2),
        ],
        Orb => [
            small_sprite(4, -1, 0x96),
            large_sprite(0, -27, 0xa2),
            large_sprite(0, -27, 0xa2),
            large_sprite(0, -27, 0xa2),
        ],
        Specks => [
            small_sprite(-6, -6, 0xdf).toggle_bank(),
            small_sprite(14, -6, 0xdf).toggle_bank().flip_x(),
            small_sprite(-6, 14, 0xdf).toggle_bank().flip_y(),
            small_sprite(14, 14, 0xdf).toggle_bank().flip_x().flip_y(),
        ],
        Scatter => [
            small_sprite(-6, -6, 0x96),
            small_sprite(14, -6, 0x96).flip_x(),
            small_sprite(-6, 14, 0x96).flip_y(),
            small_sprite(14, 14, 0x96).flip_x().flip_y(),
        ],
        Split => [
            small_sprite(-4, -4, 0x8d).toggle_bank(),
            small_sprite(12, -4, 0x8d).toggle_bank().flip_x(),
            small_sprite(-4, 12, 0x8d).toggle_bank().flip_y(),
            small_sprite(12, 12, 0x8d).toggle_bank().flip_x().flip_y(),
        ],
        FourOrbs => [
            small_sprite(0, 0, 0x8d).toggle_bank(),
            small_sprite(8, 0, 0x8d).toggle_bank().flip_x(),
            small_sprite(0, 8, 0x8d).toggle_bank().flip_y(),
            small_sprite(8, 8, 0x8d).toggle_bank().flip_x().flip_y(),
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const GREAT_CATFISH_DRAW_FRAMES: [[DrawMultipleData; 4]; 7] = GreatCatfishPose {
        TurnA => [
            large_sprite(-4, 4, 0x8c),
            large_sprite(4, 4, 0x8d),
            large_sprite(-4, 4, 0x8c),
            large_sprite(4, 4, 0x8d),
        ],
        TurnB => [
            large_sprite(-4, -4, 0x8c),
            large_sprite(4, -4, 0x8d),
            large_sprite(-4, 4, 0x9c),
            large_sprite(4, 4, 0x9d),
        ],
        TurnC => [
            large_sprite(-4, -4, 0x8d).flip_x(),
            large_sprite(4, -4, 0x8c).flip_x(),
            large_sprite(-4, 4, 0x9d).flip_x(),
            large_sprite(4, 4, 0x9c).flip_x(),
        ],
        TurnD => [
            large_sprite(-4, -4, 0x9d).flip_x().flip_y(),
            large_sprite(4, -4, 0x9c).flip_x().flip_y(),
            large_sprite(-4, 4, 0x8d).flip_x().flip_y(),
            large_sprite(4, 4, 0x8c).flip_x().flip_y(),
        ],
        TurnE => [
            large_sprite(-4, 4, 0x9d).flip_x().flip_y(),
            large_sprite(4, 4, 0x9c).flip_x().flip_y(),
            large_sprite(-4, 4, 0x9d).flip_x().flip_y(),
            large_sprite(4, 4, 0x9c).flip_x().flip_y(),
        ],
        Eyes => [
            small_sprite(0, 8, 0xbd),
            small_sprite(8, 8, 0xbd).flip_x(),
            small_sprite(8, 8, 0xbd).flip_x(),
            small_sprite(8, 8, 0xbd).flip_x(),
        ],
        MouthOpen => [
            large_sprite(-8, 0, 0x86),
            large_sprite(8, 0, 0x86).flip_x(),
            large_sprite(8, 0, 0x86).flip_x(),
            large_sprite(8, 0, 0x86).flip_x(),
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const PIKIT_DRAW_FRAMES: [[DrawMultipleData; 2]; 4] = PikitPose {
        Tall => [large_sprite(0, 0, 0xc8), large_sprite(0, 0, 0xc8)],
        Short => [large_sprite(0, 0, 0xca), large_sprite(0, 0, 0xca)],
        Closed => [large_sprite(-8, 0, 0xcc), large_sprite(8, 0, 0xcc).flip_x()],
        Open => [large_sprite(-8, 0, 0xce), large_sprite(8, 0, 0xce).flip_x()],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const MOBLIN_DRAW_FRAMES: [[DrawMultipleData; 4]; 12] = MoblinPose {
        WalkDownA => [
            small_sprite(-2, 3, 0x91).flip_y(),
            small_sprite(-2, 11, 0x90).flip_y(),
            large_sprite(0, -10, 0x86),
            large_sprite(0, 0, 0x8a),
        ],
        WalkDownB => [
            small_sprite(-2, 7, 0x91).flip_y(),
            small_sprite(-2, 15, 0x90).flip_y(),
            large_sprite(0, -10, 0x86),
            large_sprite(0, 0, 0x8a).flip_x(),
        ],
        WalkUpA => [
            large_sprite(0, -9, 0x84),
            large_sprite(0, 0, 0xa0),
            small_sprite(11, -5, 0x90),
            small_sprite(11, 3, 0x91),
        ],
        WalkUpB => [
            large_sprite(0, -9, 0x84),
            large_sprite(0, 0, 0xa0).flip_x(),
            small_sprite(11, -8, 0x90),
            small_sprite(11, 0, 0x91),
        ],
        WalkLeftA => [
            small_sprite(-4, 8, 0x80),
            small_sprite(4, 8, 0x81),
            large_sprite(0, -9, 0x88),
            large_sprite(0, 0, 0xa6),
        ],
        WalkLeftB => [
            small_sprite(-9, 6, 0x80),
            small_sprite(-1, 6, 0x81),
            large_sprite(0, -8, 0x88),
            large_sprite(0, 0, 0xa4),
        ],
        WalkRightA => [
            small_sprite(12, 8, 0x80).flip_x(),
            small_sprite(4, 8, 0x81).flip_x(),
            large_sprite(0, -9, 0x88).flip_x(),
            large_sprite(0, 0, 0xa6).flip_x(),
        ],
        WalkRightB => [
            small_sprite(17, 6, 0x80).flip_x(),
            small_sprite(9, 6, 0x81).flip_x(),
            large_sprite(0, -8, 0x88).flip_x(),
            large_sprite(0, 0, 0xa4).flip_x(),
        ],
        SpearDown => [
            small_sprite(-3, -5, 0x91).flip_y(),
            small_sprite(-3, 3, 0x90).flip_y(),
            large_sprite(0, -10, 0x86),
            large_sprite(0, 0, 0xa8),
        ],
        SpearUp => [
            small_sprite(11, -11, 0x90),
            small_sprite(11, -3, 0x91),
            large_sprite(0, -9, 0x84),
            large_sprite(0, 0, 0x82).flip_x(),
        ],
        SpearLeft => [
            small_sprite(-2, -3, 0x80),
            small_sprite(6, -3, 0x81),
            large_sprite(0, -9, 0x88),
            large_sprite(0, 0, 0xa2),
        ],
        SpearRight => [
            small_sprite(10, -3, 0x80).flip_x(),
            small_sprite(2, -3, 0x81).flip_x(),
            large_sprite(0, -9, 0x88).flip_x(),
            large_sprite(0, 0, 0xa2).flip_x(),
        ],
    };
}

// ---------------------------------------------------------------------------
// Promoted sprite_main_draw method-local tables. Names retain their owning
// helper to keep generic C table names such as X/Y/FLAGS readable at callsites.
// ---------------------------------------------------------------------------

pub(in crate::zelda_rtl::sprite_main_draw) const ZORA_DRAW_X_OFFSETS: [i8; 26] = [
    4, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, -4, 11, 0, 4, -8, 18, -8, 18,
];

pub(in crate::zelda_rtl::sprite_main_draw) const ZORA_DRAW_Y_OFFSETS: [i8; 26] = [
    4, 4, 0, 0, 0, 0, 0, -3, 0, -3, -3, -3, -3, -3, -3, -3, -6, -6, -8, -9, -3, 5, -10, -11, -10,
    -11,
];

pub(in crate::zelda_rtl::sprite_main_draw) const ZORA_DRAW_CHARS: [u8; 26] = [
    0xa8, 0xa8, 0x88, 0x88, 0x88, 0x88, 0x88, 0xa4, 0x88, 0xa4, 0xa4, 0xa4, 0xa6, 0xa6, 0xa4, 0xc0,
    0x8a, 0x8a, 0xae, 0xaf, 0xa6, 0x8d, 0xcf, 0xcf, 0xdf, 0xdf,
];

pub(in crate::zelda_rtl::sprite_main_draw) const ZORA_DRAW_FLAGS: [u8; 26] = [
    0x25, 0x25, 0x25, 0x25, 0xe5, 0xe5, 0x25, 0x20, 0xe5, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x24,
    0x25, 0x25, 0x24, 0x64, 0x20, 0x26, 0x24, 0x64, 0x24, 0x64,
];

pub(in crate::zelda_rtl::sprite_main_draw) const ZORA_DRAW_BIG: [u8; 26] = [
    0, 0, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 0, 0, 2, 0, 0, 0, 0, 0,
];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_FIREBALL_OFFSETS: [u8; 4] = [3, 2, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_FIREBALL_X_OFFSETS: [i8; 4] = [4, 4, -4, 16];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_FIREBALL_Y_OFFSETS: [i8; 4] = [0, 16, 8, 8];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_FIREBALL_WIDTHS: [u8; 4] = [8, 8, 4, 4];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_FIREBALL_HEIGHTS: [u8; 4] = [4, 4, 8, 8];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_ZORA_MAIN_ATTACK_GFX: [u8; 8] = [5, 5, 6, 10, 6, 5, 5, 5];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_ZORA_MAIN_SUBMERGE_GFX: [u8; 12] = [12, 11, 9, 8, 7, 0, 0, 0, 0, 0, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_SPAWN_BIG_SPLASH_X_OFFSETS: [i8; 8] = [-8, -5, 4, 13, 16, 13, 4, -5];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_SPAWN_BIG_SPLASH_Y_OFFSETS: [i8; 8] = [4, -5, -8, -5, 4, 13, 16, 13];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_SPAWN_BIG_SPLASH_LOCAL_X_VELOCITIES: [i8; 8] = [-8, -6, 0, 6, 8, 6, 0, -6];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_SPAWN_BIG_SPLASH_LOCAL_Y_VELOCITIES: [i8; 8] = [0, -6, -8, -6, 0, 6, 8, 6];

pub(in crate::zelda_rtl::sprite_main_draw) const ZORA_KING_DRAW_X_OFFSETS_1: [i8; 8] = [-23, 23, 23, 23, -20, -15, 13, 18];

pub(in crate::zelda_rtl::sprite_main_draw) const ZORA_KING_DRAW_Y_OFFSETS_1: [i8; 8] = [-8, -8, -8, -8, -7, 0, 0, -7];

pub(in crate::zelda_rtl::sprite_main_draw) const ZORA_KING_DRAW_CHARS_1: [u8; 8] = [0xae, 0xae, 0xae, 0xae, 0xac, 0xac, 0xac, 0xac];

pub(in crate::zelda_rtl::sprite_main_draw) const ZORA_KING_DRAW_FLAGS_1: [u8; 8] = [0, 0x40, 0x40, 0x40, 0, 0, 0x40, 0x40];

pub(in crate::zelda_rtl::sprite_main_draw) const WALKING_ZORA_DRAW_CHARS: [u8; 4] = [0xce, 0xce, 0xa4, 0xee];

pub(in crate::zelda_rtl::sprite_main_draw) const WALKING_ZORA_DRAW_FLAGS: [u8; 4] = [0x40, 0, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const WALKING_ZORA_DRAW_CHARS_2: [u8; 8] =
    [0xcc, 0xec, 0xcc, 0xec, 0xe8, 0xe8, 0xca, 0xca];

pub(in crate::zelda_rtl::sprite_main_draw) const WALKING_ZORA_DRAW_FLAGS_2: [u8; 8] = [0x40, 0x40, 0, 0, 0, 0x40, 0, 0x40];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_CF_SWAMOLA_TARGET_DIR: [u8; 8] = [1, 2, 3, 4, 5, 6, 7, 8];

pub(in crate::zelda_rtl::sprite_main_draw) const SWAMOLA_DRAW_LOCAL_GRAPHICS: [u8; 16] =
    [7, 6, 5, 4, 3, 4, 5, 6, 7, 6, 5, 4, 3, 4, 5, 6];

pub(in crate::zelda_rtl::sprite_main_draw) const SWAMOLA_DRAW_SECONDARY_GRAPHICS: [u8; 4] = [0, 0, 1, 2];

pub(in crate::zelda_rtl::sprite_main_draw) const SWAMOLA_DRAW_FLAGS: [u8; 16] = [
    0xc0, 0xc0, 0xc0, 0xc0, 0x80, 0x80, 0x80, 0x80, 0, 0, 0, 0, 0, 0x40, 0x40, 0x40,
];

pub(in crate::zelda_rtl::sprite_main_draw) const SWAMOLA_DRAW_HIST_OFFS: [u8; 4] = [8, 16, 22, 26];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_D0_LYNEL_ATTACK_GFX: [u8; 4] = [5, 2, 8, 10];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_D0_LYNEL_LOCAL_GRAPHICS: [u8; 8] = [3, 0, 6, 9, 4, 1, 7, 10];

pub(in crate::zelda_rtl::sprite_main_draw) const BUZZ_BLOB_DRAW_X_OFFSETS: [u16; 3] = [0, 8, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const BUZZ_BLOB_DRAW_Y_OFFSETS: [i16; 3] = [-8, -8, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const BUZZ_BLOB_DRAW_CHARS: [u8; 18] = [
    0xf0, 0xf0, 0xe1, 0, 0, 0xce, 0, 0, 0xce, 0xe3, 0xe3, 0xca, 0xe4, 0xe5, 0xcc, 0xe5, 0xe4, 0xcc,
];

pub(in crate::zelda_rtl::sprite_main_draw) const BUZZ_BLOB_DRAW_FL: [u8; 18] = [
    0, 0x40, 0, 0, 0, 0, 0, 0, 0x40, 0, 0x40, 0, 0, 0, 0, 0x40, 0x40, 0x40,
];

pub(in crate::zelda_rtl::sprite_main_draw) const BUZZ_BLOB_DRAW_EXT: [u8; 3] = [0, 0, 2];

pub(in crate::zelda_rtl::sprite_main_draw) const KYAMERON_DRAW_FLAGS: [u8; 12] = [0x40, 0, 0, 0, 0, 0, 0, 0, 0, 0x40, 0xc0, 0x80];

pub(in crate::zelda_rtl::sprite_main_draw) const PIROGUSU_DRAW_FLAGS: [u8; 28] = [
    0, 0x80, 0x40, 0, 0, 0, 0, 0x80, 0x80, 0xc0, 0x40, 0x40, 0, 0x40, 0x80, 0xc0, 0x40, 0xc0, 0,
    0x80, 0, 0x40, 0x80, 0xc0, 0x40, 0xc0, 0, 0x80,
];

pub(in crate::zelda_rtl::sprite_main_draw) const PIROGUSU_DRAW_LOCAL_GRAPHICS: [u8; 28] = [
    0, 0, 1, 1, 2, 3, 4, 3, 2, 3, 4, 3, 5, 5, 5, 5, 7, 7, 7, 7, 6, 6, 6, 6, 8, 8, 8, 8,
];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_HOARDER_COVERED_LOCAL_GRAPHICS: [u8; 4] = [3, 4, 5, 4];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_HOARDER_COVERED_LOCAL_X_VELOCITIES: [i8; 4] = [-12, 12, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_HOARDER_COVERED_LOCAL_Y_VELOCITIES: [i8; 4] = [0, 0, -12, 12];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_HOARDER_FRANTIC_LOCAL_GRAPHICS: [u8; 4] = [0, 1, 0, 1];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_HOARDER_FRANTIC_OAM_FLAGS: [u8; 4] = [0, 0, 0x40, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_HOARDER_FRANTIC_LOCAL_X_VELOCITIES: [i8; 4] = [-16, 16, -16, 16];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_HOARDER_FRANTIC_LOCAL_Y_VELOCITIES: [i8; 4] = [-16, -16, 16, 16];

pub(in crate::zelda_rtl::sprite_main_draw) const COVERED_RUPEE_CRAB_DRAW_Y_OFFSETS: [i8; 12] =
    [0, 0, 0, -3, 0, -5, 0, -6, 0, -6, 0, -6];

pub(in crate::zelda_rtl::sprite_main_draw) const COVERED_RUPEE_CRAB_DRAW_CHARS: [u8; 12] = [
    0x44, 0x44, 0xe8, 0x44, 0xe8, 0x44, 0xe6, 0x44, 0xe8, 0x44, 0xe6, 0x44,
];

pub(in crate::zelda_rtl::sprite_main_draw) const COVERED_RUPEE_CRAB_DRAW_FL: [u8; 12] =
    [0, 0x0c, 3, 0x0c, 3, 0x0c, 3, 0x0c, 3, 0x0c, 0x43, 0x0c];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_0_F_OCTOBALLOON_Z: [u8; 8] = [16, 17, 18, 19, 20, 19, 18, 17];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_0_D_BUZZBLOB_LOCAL_GRAPHICS: [u8; 4] = [0, 1, 0, 2];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_0_D_BUZZBLOB_OBJ_PRIO: [u8; 4] = [10, 2, 8, 2];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_08_OCTOROK_NEXT_DIR: [u8; 4] = [2, 3, 1, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_08_OCTOROK_DIRECTIONS: [u8; 4] = [3, 2, 0, 1];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_08_OCTOROK_LOCAL_X_VELOCITIES: [i8; 4] = [24, -24, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_08_OCTOROK_LOCAL_Y_VELOCITIES: [i8; 4] = [0, 0, 24, -24];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_08_OCTOROK_OAM_FLAGS: [u8; 4] = [0x40, 0, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_0_E_SNAPDRAGON_DELAY: [u8; 4] = [0x20, 0x30, 0x40, 0x50];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_0_E_SNAPDRAGON_LOCAL_GRAPHICS: [u8; 4] = [4, 0, 6, 2];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_0_E_SNAPDRAGON_LOCAL_X_VELOCITIES: [i8; 8] =
    [8, -8, 8, -8, 16, -16, 16, -16];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_0_E_SNAPDRAGON_LOCAL_Y_VELOCITIES: [i8; 8] =
    [8, 8, -8, -8, 16, 16, -16, -16];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_20_SLUGGULA_LOCAL_GRAPHICS: [u8; 8] = [0, 1, 0, 1, 2, 3, 4, 5];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_20_SLUGGULA_OAM_FLAGS: [u8; 8] = [0x40, 0x40, 0, 0, 0, 0, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_20_SLUGGULA_XYVEL: [i8; 6] = [16, -16, 0, 0, 16, -16];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_4_D_TOPPO_X_OFFS: [i8; 4] = [-32, 32, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_4_D_TOPPO_Y_OFFS: [i8; 4] = [0, 0, -32, 32];

pub(in crate::zelda_rtl::sprite_main_draw) const TOPPO_DRAW_X_OFFSETS: [i8; 15] = [0, 8, 8, 0, 8, 8, 0, 0, 8, 0, 0, 0, 0, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const TOPPO_DRAW_Y_OFFSETS: [i8; 15] = [8, 8, 8, 8, 8, 8, 0, 8, 8, 0, 0, 0, 0, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const TOPPO_DRAW_CHARS: [u8; 15] = [
    0xc8, 0xc8, 0xc8, 0xca, 0xca, 0xca, 0xc0, 0xc8, 0xc8, 0xc2, 0xc2, 0xc2, 0xc2, 0xc2, 0xc2,
];

pub(in crate::zelda_rtl::sprite_main_draw) const TOPPO_DRAW_FLAGS: [u8; 15] = [
    0, 0x40, 0x40, 0, 0x40, 0x40, 0, 0, 0x40, 0, 0, 0, 0x40, 0x40, 0x40,
];

pub(in crate::zelda_rtl::sprite_main_draw) const TOPPO_DRAW_BIG: [u8; 15] = [0, 0, 0, 0, 0, 0, 2, 0, 0, 2, 2, 2, 2, 2, 2];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_4_C_GELDMAN_EMERGE_GFX: [u8; 8] = [3, 2, 0, 0, 0, 0, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_4_C_GELDMAN_PURSUE_GFX: [u8; 2] = [4, 5];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_4_C_GELDMAN_SUBMERGE_GFX: [u8; 5] = [0, 1, 2, 3, 3];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_58_CRAB_LOCAL_X_VELOCITIES: [i8; 4] = [28, -28, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_58_CRAB_LOCAL_Y_VELOCITIES: [i8; 4] = [0, 0, 12, -12];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_71_LEEVER_EMERGE_GFX: [u8; 16] =
    [10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 2, 1, 2, 1, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_71_LEEVER_ATTACK_GFX: [u8; 4] = [9, 10, 11, 12];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_71_LEEVER_ATTACK_SPD: [u8; 2] = [12, 8];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_71_LEEVER_SUBMERGE_GFX: [u8; 16] =
    [10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 2, 1, 2, 1, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_12_MOBLIN_LOCAL_X_VELOCITIES: [i8; 4] = [16, -16, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_12_MOBLIN_LOCAL_Y_VELOCITIES: [i8; 4] = [0, 0, 16, -16];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_12_MOBLIN_DELAY: [u8; 4] = [0x10, 0x20, 0x30, 0x40];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_12_MOBLIN_SECONDARY_GRAPHICS: [u8; 8] = [11, 10, 8, 9, 7, 5, 0, 2];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_12_MOBLIN_DIRS: [u8; 8] = [2, 3, 2, 3, 0, 1, 0, 1];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_12_MOBLIN_LOCAL_GRAPHICS: [u8; 4] = [6, 4, 0, 2];

pub(in crate::zelda_rtl::sprite_main_draw) const OCTOBALLOON_DRAW_X_OFFSETS: [i8; 12] = [-4, 4, -4, 4, -8, 8, -8, 8, -4, 4, -4, 4];

pub(in crate::zelda_rtl::sprite_main_draw) const OCTOBALLOON_DRAW_Y_OFFSETS: [i8; 12] = [-4, -4, 4, 4, -8, -8, 8, 8, -4, -4, 4, 4];

pub(in crate::zelda_rtl::sprite_main_draw) const OCTOBALLOON_DRAW_CHARS: [u8; 12] = [
    0x8c, 0x8c, 0x9c, 0x9c, 0x86, 0x86, 0x86, 0x86, 0x86, 0x86, 0x86, 0x86,
];

pub(in crate::zelda_rtl::sprite_main_draw) const OCTOBALLOON_DRAW_FL: [u8; 12] =
    [0, 0x40, 0, 0x40, 0, 0x40, 0x80, 0xc0, 0, 0x40, 0x80, 0xc0];

pub(in crate::zelda_rtl::sprite_main_draw) const MOBLIN_DRAW_OBJ_OFFS: [u8; 12] = [2, 2, 0, 0, 2, 2, 2, 2, 2, 2, 2, 2];

pub(in crate::zelda_rtl::sprite_main_draw) const MOBLIN_DRAW_HEAD_CHAR: [u8; 4] = [0x88, 0x88, 0x86, 0x84];

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const TEKTITE_DRAW_FRAMES: [[DrawMultipleData; 2]; 3] = TektitePose {
        LegsSpread => [large_sprite(-8, 0, 0xc8), large_sprite(8, 0, 0xc8).flip_x()],
        LegsRaised => [large_sprite(-8, 0, 0xca), large_sprite(8, 0, 0xca).flip_x()],
        LegsTucked => [large_sprite(-8, 0, 0xea), large_sprite(8, 0, 0xea).flip_x()],
    };
}

// ---------------------------------------------------------------------------
// Promoted SpriteDraw method-local tables. Names retain the owning helper so
// generic C table names stay readable at callsites.
// ---------------------------------------------------------------------------

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_52_KING_ZORA_SURFACING_GFX: [u8; 16] =
    [0, 0, 0, 3, 9, 8, 7, 6, 9, 8, 7, 6, 5, 4, 5, 4];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_52_KING_ZORA_DIALOGUE_GFX: [u8; 8] = [0, 0, 1, 2, 1, 2, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_52_KING_ZORA_SUBMERGE_GFX: [u8; 21] = [
    12, 12, 12, 12, 12, 12, 11, 11, 11, 11, 11, 10, 10, 10, 10, 3, 3, 3, 3, 3, 3,
];

pub(in crate::zelda_rtl::sprite_main_draw) const ZORA_KING_DRAW_X_OFFSETS_0: [i8; 52] = [
    -8, 8, -8, 8, -8, 8, -8, 8, -8, 8, -8, 8, -8, 8, -8, 8, 0, 0, 0, 0, 0, 0, 0, 0, -8, 8, -8, 8,
    -8, 8, -8, 8, -8, 8, -8, 8, -8, 8, -8, 8, -9, 9, -9, 9, -10, 10, -10, 10, -11, 11, -11, 11,
];

pub(in crate::zelda_rtl::sprite_main_draw) const ZORA_KING_DRAW_Y_OFFSETS_0: [i8; 52] = [
    -18, -18, -2, -2, -18, -18, -2, -2, -18, -18, -2, -2, -12, -12, 4, 4, 0, 0, 0, 0, 0, 0, 0, 0,
    -8, -8, 8, 8, -8, -8, 8, 8, -8, -8, 8, 8, -8, -8, 8, 8, -5, -5, 5, 5, -5, -5, 5, 5, -5, -5, 5,
    5,
];

pub(in crate::zelda_rtl::sprite_main_draw) const ZORA_KING_DRAW_CHARS_0: [u8; 52] = [
    0xc0, 0xc0, 0xe0, 0xe0, 0xc2, 0xea, 0xe2, 0xe2, 0xea, 0xc2, 0xe2, 0xe2, 0xc0, 0xc0, 0xe4, 0xe6,
    0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0xc4, 0xc6, 0xe4, 0xe6, 0xc6, 0xc4, 0xe6, 0xe4,
    0xe6, 0xe4, 0xc6, 0xc4, 0xe4, 0xe6, 0xc4, 0xc6, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88,
    0x88, 0x88, 0x88, 0x88,
];

pub(in crate::zelda_rtl::sprite_main_draw) const ZORA_KING_DRAW_FLAGS_0: [u8; 52] = [
    0, 0x40, 0, 0x40, 0, 0x40, 0, 0x40, 0, 0x40, 0, 0x40, 0, 0x40, 5, 5, 5, 5, 5, 5, 0xc5, 0xc5,
    0xc5, 0xc5, 5, 5, 5, 5, 0x45, 0x45, 0x45, 0x45, 0xc5, 0xc5, 0xc5, 0xc5, 0x85, 0x85, 0x85, 0x85,
    4, 0x44, 0x84, 0xc4, 4, 0x44, 0x84, 0xc4, 4, 0x44, 0x84, 0xc4,
];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_CATFISH_QUAKE_MEDALLION_Z_VELOCITIES: [u8; 4] = [0x20, 0x10, 8, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const CATFISH_BIG_FISH_EMERGE_GFX: [u8; 16] =
    [1, 2, 2, 2, 2, 3, 3, 3, 4, 4, 4, 5, 0, 0, 0, 0];

// $1D:E0BF through E0D3. Index 20 reaches the first instruction byte
// following the named table when the outdoor splash clears carry.
pub(in crate::zelda_rtl::sprite_main_draw) const CATFISH_BIG_FISH_CONVERSATE_GFX: [u8; 21] = [
    0, 6, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 6, 6, 0xbd,
];

// GreatCatfish_Draw computes E240 + (BD - 1) * 32 = F9C0. Preserve
// the source's full 16-bit coordinates and eighth-byte extended attributes.
pub(in crate::zelda_rtl::sprite_main_draw) const GREAT_CATFISH_SPLASH_CARRY_DRAW: [[u8; 8]; 4] = [
    [0xf0, 0x0d, 0xc9, 0x07, 0xd0, 0x03, 0x20, 0x4e],
    [0xfa, 0xbd, 0xf0, 0x0d, 0xd0, 0x03, 0xfe, 0x80],
    [0x0d, 0x60, 0x01, 0x02, 0x03, 0x01, 0x03, 0x01],
    [0x02, 0x03, 0x0d, 0x0d, 0x0d, 0x0b, 0x0b, 0x06],
];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_CF_SWAMOLA_Z_ACCEL: [i8; 2] = [2, -2];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_CF_SWAMOLA_Z_VEL_TARGET: [i8; 2] = [12, -12];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_D0_LYNEL_X_TARGETS: [i8; 4] = [-96, 96, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_D0_LYNEL_Y_TARGETS: [i8; 4] = [8, 8, -96, 112];
