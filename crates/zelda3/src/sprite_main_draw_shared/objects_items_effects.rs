//! Scenery, switches, items, shops, projectiles, and hazard effect tables.

use crate::zelda_rtl::sprite::{large_sprite, small_sprite, DrawMultipleData};
// ---------------------------------------------------------------------------
// File-local RAM offsets. The canonical zelda_rtl.rs already exports the
// frequently-shared ones; these are the remaining `variables.h` addresses
// referenced by SpriteDraw_*. Local names use `_DRAW` so they cannot clash
// with constants other sprite_main_* modules declare for their own use.
// ---------------------------------------------------------------------------

// variables.h:672 — sprite_ignore_projectile.
// variables.h:721..722 — sprite_B / sprite_C live in pages 0xDA0..0xDC0.
// variables.h:727..728 — sprite_delay_aux1 / aux2.
// variables.h:737 — sprite_F.
// variables.h:739..742 — sprite_anim_clock / sprite_G / sprite_delay_aux3 /
// sprite_hit_timer.
// variables.h:743 — sprite_y_recoil.
// variables.h:776 — light/dark world flag.
// variables.h:758..761 — repulsespark_*.
// variables.h:755 — sprite_tiletype.
// overlord.c stores the active overlord slot here before sprite code consumes it.
// variables.h:766..768 — garnish_active / tmp_counter / shared draw scratch.
// variables.h:910 — sram_progress_indicator_3.
// hud.c private table mirrored for bomb shop purchase gating.
pub(in crate::zelda_rtl::sprite_main_draw) const MAX_BOMBS_FOR_LEVEL_DRAW: [u8; 8] = [10, 15, 20, 25, 30, 35, 40, 50];
// hud.h:10 — kHudItem_BookMudora.
pub(in crate::zelda_rtl::sprite_main_draw) const HUD_ITEM_BOOK_MUDORA_DRAW: u8 = 15;
// player.h:30 — kPlayerState_OpeningDesertPalace.
pub(in crate::zelda_rtl::sprite_main_draw) const PLAYER_STATE_OPENING_DESERT_PALACE_DRAW: u8 = 27;

// ---------------------------------------------------------------------------
// kLargeShadow_Dmd from sprite_main.c:373 — 15-entry shadow table used by
// SpriteDraw_BigShadow.
// ---------------------------------------------------------------------------
sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const LARGE_SHADOW_DRAW_FRAMES: [[DrawMultipleData; 3]; 5] = LargeShadowPose {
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
pub(in crate::zelda_rtl::sprite_main_draw) const ABSORB_BIG_KEY_MASKS_DRAW: [u16; 2] = [0x40, 0x20];
pub(in crate::zelda_rtl::sprite_main_draw) const HEART_REFILL_X_ACCELERATIONS: [i8; 2] = [1, -1];
pub(in crate::zelda_rtl::sprite_main_draw) const HEART_REFILL_X_VELOCITY_TARGETS: [i8; 2] = [10, -10];
pub(in crate::zelda_rtl::sprite_main_draw) const PLAYER_DAMAGE_NONZERO_MASK_DRAW: u8 = 2;

// kThrowableScenery_DrawLarge_* from sprite_main.c:137-141.
pub(in crate::zelda_rtl::sprite_main_draw) const THROWABLE_SCENERY_LARGE_X_OFFSETS: [i16; 4] = [-8, 8, -8, 8];
pub(in crate::zelda_rtl::sprite_main_draw) const THROWABLE_SCENERY_LARGE_Y_OFFSETS: [i16; 4] = [-14, -14, 2, 2];
pub(in crate::zelda_rtl::sprite_main_draw) const THROWABLE_SCENERY_LARGE_DRAW_FLAGS: [u8; 4] = [0, 0x40, 0x80, 0xc0];
pub(in crate::zelda_rtl::sprite_main_draw) const THROWABLE_SCENERY_LARGE_EXTRA_X_OFFSETS: [i16; 3] = [-6, 0, 6];
pub(in crate::zelda_rtl::sprite_main_draw) const THROWABLE_SCENERY_LARGE_OAM_FLAGS: [u8; 2] = [0xc, 0];
pub(in crate::zelda_rtl::sprite_main_draw) const SCATTER_DEBRIS_X_OFFSETS: [i16; 4] = [-8, 8, -8, 8];
pub(in crate::zelda_rtl::sprite_main_draw) const SCATTER_DEBRIS_Y_OFFSETS: [i16; 4] = [-8, -8, 8, 8];

// Shared draw tables promoted from sprite_main_draw.rs method bodies.
sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const MASTER_SWORD_LIGHT_BALL_DRAW_FRAMES: [[DrawMultipleData; 1]; 12] = MasterSwordLightBallPose {
        SmallA => [large_sprite(-6, 4, 0x82)],
        SmallB => [large_sprite(-6, 4, 0x82).flip_x()],
        SmallC => [large_sprite(-6, 4, 0x82).flip_x().flip_y()],
        SmallD => [large_sprite(-6, 4, 0x82).flip_y()],
        MediumA => [large_sprite(-6, 4, 0xa0)],
        MediumB => [large_sprite(-6, 4, 0xa0).flip_x()],
        MediumC => [large_sprite(-6, 4, 0xa0).flip_x().flip_y()],
        MediumD => [large_sprite(-6, 4, 0xa0).flip_y()],
        LargeA => [large_sprite(-6, 4, 0x80)],
        LargeB => [large_sprite(-6, 4, 0x80).flip_x()],
        LargeC => [large_sprite(-6, 4, 0x80).flip_x().flip_y()],
        LargeD => [large_sprite(-6, 4, 0x80).flip_y()],
    };
}

pub(in crate::zelda_rtl::sprite_main_draw) const BEAMOS_EYEBALL_DRAW_X_OFFSETS: [i8; 32] = [
    -1, 0, 1, 2, 3, 4, 5, 7, 8, 10, 11, 12, 13, 14, 15, 16, 17, 15, 14, 13, 12, 11, 10, 8, 7, 5, 4,
    3, 2, 1, 0, -2,
];

pub(in crate::zelda_rtl::sprite_main_draw) const BEAMOS_EYEBALL_DRAW_Y_OFFSETS: [i8; 32] = [
    11, 12, 13, 14, 14, 15, 15, 15, 15, 15, 15, 14, 14, 13, 12, 11, 10, 9, 8, 7, 7, 6, 6, 6, 6, 6,
    6, 7, 7, 8, 9, 10,
];

pub(in crate::zelda_rtl::sprite_main_draw) const BEAMOS_EYEBALL_DRAW_CHARS: [u8; 32] = [
    0x5b, 0x5b, 0x5a, 0x5a, 0x4b, 0x4b, 0x4a, 0x4a, 0x4a, 0x4a, 0x4b, 0x4b, 0x5a, 0x5a, 0x5b, 0x5b,
    0x5b, 0x5b, 0x4c, 0x4c, 0x4c, 0x4c, 0x4c, 0x4c, 0x5b, 0x5b, 0x4c, 0x4c, 0x4c, 0x4c, 0x4c, 0x4c,
];

pub(in crate::zelda_rtl::sprite_main_draw) const BEAMOS_EYEBALL_DRAW_FLAGS: [u8; 32] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40,
    0x40, 0x40, 0x40, 0x40, 0, 0, 0, 0, 0, 0, 0, 0,
];

pub(in crate::zelda_rtl::sprite_main_draw) const OCTOSTONE_DRAW_X_OFFSETS: [i8; 16] = [
    0, 8, 0, 8, -8, 16, -8, 16, -12, 20, -12, 20, -14, 22, -14, 22,
];

pub(in crate::zelda_rtl::sprite_main_draw) const OCTOSTONE_DRAW_Y_OFFSETS: [i8; 16] = [
    0, 0, 8, 8, -8, -8, 16, 16, -12, -12, 20, 20, -14, -14, 22, 22,
];

pub(in crate::zelda_rtl::sprite_main_draw) const OCTOSTONE_DRAW_FLAGS: [u8; 16] = [
    0, 0x40, 0x80, 0xc0, 0, 0x40, 0x80, 0xc0, 0, 0x40, 0x80, 0xc0, 0, 0x40, 0x80, 0xc0,
];

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const DRAW_FOUR_AROUND_ONE_DRAW_FRAMES: [[DrawMultipleData; 5]; 6] = DrawFourAroundOnePose {
        Centered => [
            small_sprite(4, 2, 0xe1).xor_palette(1),
            small_sprite(4, -3, 0xe3).xor_palette(1),
            small_sprite(-1, 2, 0xe3).xor_palette(1),
            small_sprite(9, 2, 0xe3).xor_palette(1),
            small_sprite(4, 7, 0xe3).xor_palette(1),
        ],
        OrbitA => [
            small_sprite(4, 2, 0xe1).xor_palette(1),
            small_sprite(3, -3, 0xe3).xor_palette(1),
            small_sprite(9, 1, 0xe3).xor_palette(1),
            small_sprite(-1, 3, 0xe3).xor_palette(1),
            small_sprite(5, 7, 0xe3).xor_palette(1),
        ],
        OrbitB => [
            small_sprite(4, 2, 0xe1).xor_palette(1),
            small_sprite(1, -3, 0xe3).xor_palette(1),
            small_sprite(9, -1, 0xe3).xor_palette(1),
            small_sprite(-1, 5, 0xe3).xor_palette(1),
            small_sprite(7, 7, 0xe3).xor_palette(1),
        ],
        OrbitC => [
            small_sprite(4, 2, 0xe1).xor_palette(1),
            small_sprite(0, -2, 0xe3).xor_palette(1),
            small_sprite(8, -2, 0xe3).xor_palette(1),
            small_sprite(0, 6, 0xe3).xor_palette(1),
            small_sprite(8, 6, 0xe3).xor_palette(1),
        ],
        OrbitD => [
            small_sprite(4, 2, 0xe1).xor_palette(1),
            small_sprite(7, -3, 0xe3).xor_palette(1),
            small_sprite(-1, -1, 0xe3).xor_palette(1),
            small_sprite(9, 5, 0xe3).xor_palette(1),
            small_sprite(1, 7, 0xe3).xor_palette(1),
        ],
        OrbitE => [
            small_sprite(4, 2, 0xe1).xor_palette(1),
            small_sprite(5, -3, 0xe3).xor_palette(1),
            small_sprite(-1, 1, 0xe3).xor_palette(1),
            small_sprite(9, 3, 0xe3).xor_palette(1),
            small_sprite(3, 7, 0xe3).xor_palette(1),
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const SHOP_KEEPER_ITEM_WITH_PRICE_DRAW_FRAMES: [[DrawMultipleData; 5]; 7] = ShopKeeperItemWithPricePose {
        Potion => [
            small_sprite(-4, 16, 0x31).xor_palette(1),
            small_sprite(4, 16, 0x13).xor_palette(1),
            small_sprite(12, 16, 0x30).xor_palette(1),
            large_sprite(0, 0, 0xc0).xor_palette(1),
            large_sprite(0, 11, 0x6c).toggle_bank().xor_palette(1),
        ],
        Shield => [
            small_sprite(0, 16, 0x13).xor_palette(1),
            small_sprite(0, 16, 0x13).xor_palette(1),
            small_sprite(8, 16, 0x30).xor_palette(1),
            large_sprite(0, 0, 0xce).xor_palette(2),
            small_sprite(4, 12, 0x38).toggle_bank().xor_palette(1),
        ],
        Unknown2 => [
            small_sprite(-4, 16, 0x13).xor_palette(1),
            small_sprite(4, 16, 0x30).xor_palette(1),
            small_sprite(12, 16, 0x30).xor_palette(1),
            large_sprite(0, 0, 0xcc).xor_palette(4),
            small_sprite(4, 12, 0x38).toggle_bank().xor_palette(1),
        ],
        Heart => [
            small_sprite(0, 16, 0x31).xor_palette(1),
            small_sprite(0, 16, 0x31).xor_palette(1),
            small_sprite(8, 16, 0x30).xor_palette(1),
            small_sprite(4, 8, 0x29).toggle_bank().xor_palette(1),
            small_sprite(4, 11, 0x38).toggle_bank().xor_palette(1),
        ],
        Unknown4 => [
            small_sprite(-4, 16, 0x03).xor_palette(1),
            small_sprite(-4, 16, 0x03).xor_palette(1),
            small_sprite(4, 16, 0x30).xor_palette(1),
            large_sprite(0, 0, 0xc4).xor_palette(2),
            small_sprite(0, 11, 0x38).toggle_bank().xor_palette(1),
        ],
        Bombs => [
            small_sprite(0, 16, 0x13).xor_palette(1),
            small_sprite(0, 16, 0x13).xor_palette(1),
            small_sprite(8, 16, 0x30).xor_palette(1),
            large_sprite(0, 0, 0xe8).xor_palette(2),
            large_sprite(0, 11, 0x6c).toggle_bank().xor_palette(1),
        ],
        Unknown6 => [
            small_sprite(0, 16, 0x31).xor_palette(1),
            small_sprite(0, 16, 0x31).xor_palette(1),
            small_sprite(8, 16, 0x30).xor_palette(1),
            small_sprite(4, 8, 0xf4).toggle_bank().xor_palette(7),
            small_sprite(4, 11, 0x38).toggle_bank().xor_palette(1),
        ],
    };
}

pub(in crate::zelda_rtl::sprite_main_draw) const BEAMOS_DRAW_Y_OFFSETS: [i8; 2] = [-16, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const BEAMOS_DRAW_CHARS: [u8; 2] = [0x48, 0x68];

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const DUST_CLOUD_DRAW_FRAMES: [[DrawMultipleData; 4]; 6] = DustCloudPose {
        Puff => [
            small_sprite(0, -3, 0x8b),
            small_sprite(3, 0, 0x9b),
            small_sprite(-3, 0, 0x8b).flip_x().flip_y(),
            small_sprite(0, 3, 0x9b).flip_x().flip_y(),
        ],
        Expand => [
            large_sprite(0, -5, 0x8a),
            large_sprite(5, 0, 0x8a),
            large_sprite(-5, 0, 0x8a),
            large_sprite(0, 5, 0x8a),
        ],
        SwirlA => [
            large_sprite(0, -7, 0x86),
            large_sprite(7, 0, 0x86),
            large_sprite(-7, 0, 0x86),
            large_sprite(0, 7, 0x86),
        ],
        SwirlB => [
            large_sprite(0, -9, 0x86).flip_y(),
            large_sprite(9, 0, 0x86).flip_y(),
            large_sprite(-9, 0, 0x86).flip_y(),
            large_sprite(0, 9, 0x86).flip_y(),
        ],
        SwirlC => [
            large_sprite(0, -9, 0x86).flip_x().flip_y(),
            large_sprite(9, 0, 0x86).flip_x().flip_y(),
            large_sprite(-9, 0, 0x86).flip_x().flip_y(),
            large_sprite(0, 9, 0x86).flip_x().flip_y(),
        ],
        SwirlD => [
            large_sprite(0, -7, 0x86).flip_x(),
            large_sprite(7, 0, 0x86).flip_x(),
            large_sprite(-7, 0, 0x86).flip_x(),
            large_sprite(0, 7, 0x86).flip_x(),
        ],
    };
}

pub(in crate::zelda_rtl::sprite_main_draw) const DUST_CLOUD_GRAPHICS: [u8; 9] = [0, 1, 2, 3, 4, 5, 1, 0, 0xff];

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const LANDMINE_DRAW_FRAMES: [[DrawMultipleData; 2]; 1] = LandminePose {
        Shadow => [small_sprite(0, 4, 0x70), small_sprite(8, 4, 0x70).flip_x()],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const FLAME_DRAW_FRAMES: [[DrawMultipleData; 2]; 6] = FlamePose {
        FireA => [large_sprite(0, 0, 0x8e).toggle_bank(), large_sprite(0, 0, 0x8e).toggle_bank()],
        FireB => [large_sprite(0, 0, 0xa0).toggle_bank(), large_sprite(0, 0, 0xa0).toggle_bank()],
        FireC => [
            large_sprite(0, 0, 0x8e).toggle_bank().flip_x(),
            large_sprite(0, 0, 0x8e).toggle_bank().flip_x(),
        ],
        FireD => [
            large_sprite(0, 0, 0xa0).toggle_bank().flip_x(),
            large_sprite(0, 0, 0xa0).toggle_bank().flip_x(),
        ],
        Split => [large_sprite(0, 0, 0xa2).toggle_bank(), large_sprite(0, 0, 0xa2).toggle_bank()],
        Embers => [small_sprite(0, -6, 0xa4).toggle_bank(), small_sprite(8, -6, 0xa5).toggle_bank()],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const ENERGY_BALL_DRAW_FRAMES: [[DrawMultipleData; 4]; 2] = EnergyBallPose {
        Diamond => [
            small_sprite(4, -3, 0xce),
            small_sprite(11, 4, 0xce),
            small_sprite(4, 11, 0xce),
            small_sprite(-3, 4, 0xce),
        ],
        Square => [
            small_sprite(-1, -1, 0xce),
            small_sprite(9, -1, 0xce),
            small_sprite(-1, 9, 0xce),
            small_sprite(9, 9, 0xce),
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const WIZZBEAM_DRAW_FRAMES: [[DrawMultipleData; 2]; 4] = WizzbeamPose {
        CurveRight => [small_sprite(0, -4, 0xc5), small_sprite(0, 4, 0xc5).flip_y()],
        CurveLeft => [small_sprite(0, -4, 0xc5).flip_x(), small_sprite(0, 4, 0xc5).flip_x().flip_y()],
        CurveUp => [small_sprite(-4, 0, 0xd2).flip_x(), small_sprite(4, 0, 0xd2)],
        CurveDown => [small_sprite(-4, 0, 0xd2).flip_x().flip_y(), small_sprite(4, 0, 0xd2).flip_y()],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const PENGATOR_DRAW_FRAMES0: [[DrawMultipleData; 2]; 20] = Pengator0Pose {
        LeftA => [large_sprite(-1, -8, 0x82), large_sprite(0, 0, 0x88)],
        LeftB => [large_sprite(-1, -7, 0x82), large_sprite(0, 0, 0x8a)],
        LeftC => [large_sprite(-3, -6, 0x82), large_sprite(0, 0, 0x88)],
        LeftSlide => [large_sprite(-6, -4, 0x82), large_sprite(0, 0, 0x8a)],
        LeftTumble => [large_sprite(-4, 0, 0xa2), large_sprite(4, 0, 0xa3)],
        RightA => [large_sprite(1, -8, 0x82).flip_x(), large_sprite(0, 0, 0x88).flip_x()],
        RightB => [large_sprite(1, -7, 0x82).flip_x(), large_sprite(0, 0, 0x8a).flip_x()],
        RightC => [large_sprite(3, -6, 0x82).flip_x(), large_sprite(0, 0, 0x88).flip_x()],
        RightSlide => [large_sprite(6, -4, 0x82).flip_x(), large_sprite(0, 0, 0x8a).flip_x()],
        RightTumble => [large_sprite(4, 0, 0xa2).flip_x(), large_sprite(-4, 0, 0xa3).flip_x()],
        FrontA => [large_sprite(0, -7, 0x80), large_sprite(0, 0, 0x86)],
        FrontB => [large_sprite(0, -7, 0x80).flip_x(), large_sprite(0, 0, 0x86).flip_x()],
        FrontC => [large_sprite(0, -4, 0x80), large_sprite(0, 0, 0x86)],
        FrontSlide => [large_sprite(0, -1, 0x80), large_sprite(0, 0, 0x86)],
        FrontTumble => [large_sprite(-8, 0, 0x8e), large_sprite(8, 0, 0x8e).flip_x()],
        BackA => [large_sprite(0, -8, 0x84), large_sprite(0, 0, 0x8c)],
        BackB => [large_sprite(0, -8, 0x84).flip_x(), large_sprite(0, 0, 0x8c).flip_x()],
        BackC => [large_sprite(0, -7, 0x84), large_sprite(0, 0, 0x8c)],
        BackSlide => [large_sprite(0, 0, 0x8c).flip_x(), large_sprite(0, -6, 0x84).flip_x()],
        BackTumble => [large_sprite(-8, 0, 0xa0), large_sprite(8, 0, 0xa0).flip_x()],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const PENGATOR_DRAW_FRAMES1: [[DrawMultipleData; 2]; 2] = Pengator1Pose {
        BeakA => [small_sprite(0, 16, 0xb5), small_sprite(8, 16, 0xb5).flip_x()],
        BeakB => [small_sprite(0, -8, 0xa5), small_sprite(8, -8, 0xa5).flip_x()],
    };
}

pub(in crate::zelda_rtl::sprite_main_draw) const SPIKE_ROLLER_DRAW_X_OFFSETS: [u8; 32] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x10, 0x20, 0x30, 0x40, 0x50, 0x60, 0x70, 0,
    0x10, 0x20, 0x30, 0x40, 0x50, 0x60, 0x70,
];

pub(in crate::zelda_rtl::sprite_main_draw) const SPIKE_ROLLER_DRAW_Y_OFFSETS: [u8; 32] = [
    0, 0x10, 0x20, 0x30, 0x40, 0x50, 0x60, 0x70, 0, 0x10, 0x20, 0x30, 0x40, 0x50, 0x60, 0x70, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];

pub(in crate::zelda_rtl::sprite_main_draw) const SPIKE_ROLLER_DRAW_CHARS: [u8; 32] = [
    0x8e, 0x9e, 0x9e, 0x9e, 0x9e, 0x9e, 0x9e, 0x8e, 0x8e, 0x9e, 0x9e, 0x9e, 0x9e, 0x9e, 0x9e, 0x8e,
    0x88, 0x89, 0x89, 0x89, 0x89, 0x89, 0x89, 0x88, 0x88, 0x89, 0x89, 0x89, 0x89, 0x89, 0x89, 0x88,
];

pub(in crate::zelda_rtl::sprite_main_draw) const SPIKE_ROLLER_DRAW_FLAGS: [u8; 32] = [
    0, 0, 0, 0x80, 0, 0, 0, 0x80, 0x40, 0x40, 0x40, 0xc0, 0x40, 0x40, 0x40, 0xc0, 0, 0, 0, 0x40, 0,
    0, 0, 0x40, 0x80, 0x80, 0x80, 0xc0, 0x80, 0x80, 0x80, 0xc0,
];

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const MEDALLION_TABLET_DRAW_FRAMES: [[DrawMultipleData; 4]; 5] = MedallionTabletPose {
        Intact => [
            large_sprite(-8, -16, 0x8c),
            large_sprite(8, -16, 0x8c).flip_x(),
            large_sprite(-8, 0, 0xac),
            large_sprite(8, 0, 0xac).flip_x(),
        ],
        Cracked => [
            large_sprite(-8, -13, 0x8a),
            large_sprite(8, -13, 0x8a).flip_x(),
            large_sprite(-8, 0, 0xac),
            large_sprite(8, 0, 0xac).flip_x(),
        ],
        Broken => [
            large_sprite(-8, -8, 0x8a),
            large_sprite(8, -8, 0x8a).flip_x(),
            large_sprite(-8, 0, 0xac),
            large_sprite(8, 0, 0xac).flip_x(),
        ],
        Crumbling => [
            large_sprite(-8, -4, 0x8a),
            large_sprite(8, -4, 0x8a).flip_x(),
            large_sprite(-8, 0, 0xaa),
            large_sprite(8, 0, 0xaa).flip_x(),
        ],
        Rubble => [
            large_sprite(-8, 0, 0xaa),
            large_sprite(8, 0, 0xaa).flip_x(),
            large_sprite(-8, 0, 0xaa),
            large_sprite(8, 0, 0xaa).flip_x(),
        ],
    };
}

pub(in crate::zelda_rtl::sprite_main_draw) const MOVABLE_STATUE_DIRECTIONS: [u8; 4] = [4, 6, 0, 2];

pub(in crate::zelda_rtl::sprite_main_draw) const MOVABLE_STATUE_JOYPAD_MASKS: [u8; 4] = [1, 2, 4, 8];

pub(in crate::zelda_rtl::sprite_main_draw) const MOVABLE_STATUE_X_VELOCITIES: [u8; 4] = [0xf0, 16, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const MOVABLE_STATUE_Y_VELOCITIES: [u8; 4] = [0, 0, 0xf0, 16];

pub(in crate::zelda_rtl::sprite_main_draw) const MOVABLE_STATUE_SWITCH_X_OFFSETS: [u8; 4] = [3, 12, 3, 12];

pub(in crate::zelda_rtl::sprite_main_draw) const MOVABLE_STATUE_SWITCH_Y_OFFSETS: [u8; 4] = [3, 3, 12, 12];

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const MOVABLE_STATUE_DRAW_FRAMES: [[DrawMultipleData; 3]; 1] = MovableStatuePose {
        Statue => [small_sprite(0, -8, 0xc2), small_sprite(8, -8, 0xc2).flip_x(), large_sprite(0, 0, 0xc0)],
    };
}

pub(in crate::zelda_rtl::sprite_main_draw) const MOVABLE_MANTLE_X_OFFSETS: [u8; 6] = [0, 0x10, 0x20, 0, 0x10, 0x20];

pub(in crate::zelda_rtl::sprite_main_draw) const MOVABLE_MANTLE_Y_OFFSETS: [u8; 6] = [0, 0, 0, 0x10, 0x10, 0x10];

pub(in crate::zelda_rtl::sprite_main_draw) const MOVABLE_MANTLE_CHARS: [u8; 6] = [0x0c, 0x0e, 0x0c, 0x2c, 0x2e, 0x2c];

pub(in crate::zelda_rtl::sprite_main_draw) const MOVABLE_MANTLE_FLAGS: [u8; 6] = [0x31, 0x31, 0x71, 0x31, 0x31, 0x71];

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const MAGIC_POWDER_DRAW_FRAMES: [[DrawMultipleData; 2]; 1] = MagicPowderPose {
        Item => [large_sprite(0, 0, 0xe6).xor_palette(2), large_sprite(0, 0, 0xe6).xor_palette(2)],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const GREEN_POTION_ITEM_DRAW_FRAMES: [[DrawMultipleData; 3]; 1] = GreenPotionItemPose {
        BottleAndPrice => [
            large_sprite(0, 0, 0xc0).xor_palette(4),
            small_sprite(8, 18, 0x30).xor_palette(5),
            small_sprite(-1, 18, 0x22).xor_palette(5),
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const BLUE_POTION_ITEM_DRAW_FRAMES: [[DrawMultipleData; 4]; 1] = BluePotionItemPose {
        BottleAndPrice => [
            large_sprite(0, 0, 0xc0).xor_palette(2),
            small_sprite(13, 18, 0x30).xor_palette(5),
            small_sprite(5, 18, 0x22).xor_palette(5),
            small_sprite(-3, 18, 0x31).xor_palette(5),
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const RED_POTION_ITEM_DRAW_FRAMES: [[DrawMultipleData; 4]; 1] = RedPotionItemPose {
        BottleAndPrice => [
            large_sprite(0, 0, 0xc0).xor_palette(1),
            small_sprite(13, 18, 0x30).xor_palette(5),
            small_sprite(5, 18, 0x02).xor_palette(5),
            small_sprite(-3, 18, 0x31).xor_palette(5),
        ],
    };
}

pub(in crate::zelda_rtl::sprite_main_draw) const UP_PULL_ANIMATION_DELAYS: [u8; 10] = [8, 24, 4, 4, 4, 4, 4, 4, 2, 10];

pub(in crate::zelda_rtl::sprite_main_draw) const UP_PULL_PLAYER_ACTION_STATES: [u8; 10] = [6, 7, 8, 8, 8, 8, 8, 9, 9, 9];

pub(in crate::zelda_rtl::sprite_main_draw) const DOWN_PULL_ANIMATION_DELAYS: [u8; 12] = [5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5];

pub(in crate::zelda_rtl::sprite_main_draw) const DOWN_PULL_PLAYER_ACTION_STATES: [u8; 12] = [1, 1, 2, 2, 3, 3, 1, 1, 4, 4, 5, 5];

pub(in crate::zelda_rtl::sprite_main_draw) const BAD_PULL_DOWN_SWITCH_X_OFFSETS: [i8; 5] = [-4, 12, 0, -4, 4];

pub(in crate::zelda_rtl::sprite_main_draw) const BAD_PULL_DOWN_SWITCH_Y_OFFSETS: [i8; 5] = [-3, -3, 0, 5, 5];

pub(in crate::zelda_rtl::sprite_main_draw) const BAD_PULL_DOWN_SWITCH_DRAW_CHARS: [u8; 5] = [0xd2, 0xd2, 0xc4, 0xe4, 0xe4];

pub(in crate::zelda_rtl::sprite_main_draw) const BAD_PULL_DOWN_SWITCH_DRAW_FLAGS: [u8; 5] = [0x40, 0, 0, 0x40, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const BAD_PULL_DOWN_SWITCH_DRAW_SIZES: [u8; 5] = [0, 0, 2, 2, 2];

pub(in crate::zelda_rtl::sprite_main_draw) const BAD_PULL_SWITCH_CENTER_Y_OFFSETS: [u8; 6] = [0, 1, 2, 3, 4, 5];

pub(in crate::zelda_rtl::sprite_main_draw) const BAD_PULL_UP_SWITCH_CHARS: [u8; 2] = [0xa2, 0xa4];

pub(in crate::zelda_rtl::sprite_main_draw) const BAD_PULL_SWITCH_TOP_Y_OFFSETS: [u8; 6] = [0, 1, 2, 3, 4, 5];

pub(in crate::zelda_rtl::sprite_main_draw) const GOOD_PULL_SWITCH_BOTTOM_Y_OFFSETS: [u8; 14] =
    [1, 1, 2, 3, 2, 3, 4, 5, 6, 7, 6, 7, 7, 7];

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const BUMPER_DRAW_FRAMES: [[DrawMultipleData; 4]; 2] = BumperPose {
        CrossA => [
            large_sprite(-8, -8, 0xec),
            large_sprite(8, -8, 0xec).flip_x(),
            large_sprite(-8, 8, 0xec).flip_y(),
            large_sprite(8, 8, 0xec).flip_x().flip_y(),
        ],
        CrossB => [
            large_sprite(-7, -7, 0xec),
            large_sprite(7, -7, 0xec).flip_x(),
            large_sprite(-7, 7, 0xec).flip_y(),
            large_sprite(7, 7, 0xec).flip_x().flip_y(),
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const FAKE_SWORD_DRAW_FRAMES: [[DrawMultipleData; 2]; 1] = FakeSwordPose {
        Sword => [small_sprite(4, 0, 0xf4), small_sprite(4, 8, 0xf5)],
    };
}

pub(in crate::zelda_rtl::sprite_main_draw) const RABBIT_BEAM_GFX: [u8; 6] = [0xd7, 0xd7, 0xd7, 0x91, 0x91, 0x91];

pub(in crate::zelda_rtl::sprite_main_draw) const HEART_PIECE_MESSAGES: [u16; 4] = [0x158, 0x155, 0x156, 0x157];

pub(in crate::zelda_rtl::sprite_main_draw) const FIREBAT_DRAW_X_OFFSETS: [i8; 2] = [-8, 8];

pub(in crate::zelda_rtl::sprite_main_draw) const FIREBAT_DRAW_CHARS: [u8; 7] = [0x88, 0x88, 0x8a, 0x8c, 0x68, 0xaa, 0xa8];

pub(in crate::zelda_rtl::sprite_main_draw) const FIREBAT_DRAW_FLAGS: [u8; 14] = [
    0, 0xc0, 0x80, 0x40, 0, 0x40, 0, 0x40, 0, 0x40, 0, 0x40, 0, 0x40,
];

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const FIRE_PHLEGM_DRAW_FRAMES: [[DrawMultipleData; 2]; 8] = FirePhlegmPose {
        RightA => [small_sprite(0, 0, 0xc3), small_sprite(-8, 0, 0xc2)],
        RightB => [small_sprite(0, 0, 0xc3).flip_y(), small_sprite(-8, 0, 0xc2).flip_y()],
        LeftA => [small_sprite(0, 0, 0xc3).flip_x(), small_sprite(8, 0, 0xc2).flip_x()],
        LeftB => [small_sprite(0, 0, 0xc3).flip_x().flip_y(), small_sprite(8, 0, 0xc2).flip_x().flip_y()],
        DownA => [small_sprite(0, 0, 0xd4), small_sprite(0, -8, 0xd3)],
        DownB => [small_sprite(0, 0, 0xd4).flip_x(), small_sprite(0, -8, 0xd3).flip_x()],
        UpA => [small_sprite(0, 0, 0xd4).flip_y(), small_sprite(0, 8, 0xd3).flip_y()],
        UpB => [small_sprite(0, 0, 0xd4).flip_x().flip_y(), small_sprite(0, 8, 0xd3).flip_x().flip_y()],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const FLYING_TILE_DRAW_FRAMES: [[DrawMultipleData; 4]; 2] = FlyingTilePose {
        Diamond => [
            small_sprite(0, 0, 0xd3),
            small_sprite(8, 0, 0xd3).flip_x(),
            small_sprite(0, 8, 0xd3).flip_y(),
            small_sprite(8, 8, 0xd3).flip_x().flip_y(),
        ],
        Square => [
            small_sprite(0, 0, 0xc3),
            small_sprite(8, 0, 0xc3).flip_x(),
            small_sprite(0, 8, 0xc3).flip_y(),
            small_sprite(8, 8, 0xc3).flip_x().flip_y(),
        ],
    };
}

pub(in crate::zelda_rtl::sprite_main_draw) const DASH_TREE_TOP_GRID_CHAR_FLAGS: [u16; 16] = [
    0x3100, 0x3102, 0x7102, 0x7100, 0x3120, 0x3122, 0x7122, 0x7120, 0x3104, 0x3106, 0x7106, 0x7104,
    0x3124, 0x3126, 0x7126, 0x7124,
];

pub(in crate::zelda_rtl::sprite_main_draw) const ANTIFAIRY_CIRCLE_VELOCITY_TARGETS: [u8; 2] = [18, (-18i8) as u8];

pub(in crate::zelda_rtl::sprite_main_draw) const CRYSTAL_SWITCH_PAL: [u8; 2] = [2, 4];

pub(in crate::zelda_rtl::sprite_main_draw) const WARP_VORTEX_FLAGS: [u8; 4] = [0, 0x40, 0xc0, 0x80];

pub(in crate::zelda_rtl::sprite_main_draw) const WALKING_ZORA_SPAWN_X_OFFSETS: [i8; 4] = [8, -8, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const WALKING_ZORA_SPAWN_Y_OFFSETS: [i8; 4] = [0, 0, 8, -8];

pub(in crate::zelda_rtl::sprite_main_draw) const WALKING_ZORA_SPAWN_X_VELOCITIES: [i8; 4] = [24, -24, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const WALKING_ZORA_SPAWN_Y_VELOCITIES: [i8; 4] = [0, 0, 24, -24];

pub(in crate::zelda_rtl::sprite_main_draw) const SOLDIER_B_STEP_X_VELOCITIES: [i8; 8] = [1, 1, -1, -1, -1, -1, 1, 1];

pub(in crate::zelda_rtl::sprite_main_draw) const SOLDIER_B_STEP_Y_VELOCITIES: [i8; 8] = [-1, 1, 1, -1, -1, 1, 1, -1];

pub(in crate::zelda_rtl::sprite_main_draw) const SOLDIER_B_FAST_X_VELOCITIES: [i8; 8] = [8, 0, -8, 0, -8, 0, 8, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const SOLDIER_B_FAST_Y_VELOCITIES: [i8; 8] = [0, 8, 0, -8, 0, 8, 0, -8];

pub(in crate::zelda_rtl::sprite_main_draw) const ZAZAK_DIR2: [u8; 8] = [2, 3, 2, 3, 0, 1, 0, 1];

pub(in crate::zelda_rtl::sprite_main_draw) const SOLDIER_B_FAST_COLLISION_MASKS: [u8; 8] = [1, 4, 2, 8, 2, 4, 1, 8];

pub(in crate::zelda_rtl::sprite_main_draw) const SOLDIER_B_COLLISION_MASKS: [u8; 8] = [8, 1, 4, 2, 8, 2, 4, 1];

pub(in crate::zelda_rtl::sprite_main_draw) const SOLDIER_B_FAST_NEXT_DIRECTIONS: [u8; 8] = [1, 2, 3, 0, 5, 6, 7, 4];

pub(in crate::zelda_rtl::sprite_main_draw) const SOLDIER_B_NEXT_DIRECTIONS: [u8; 8] = [3, 0, 1, 2, 7, 4, 5, 6];

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const TRIDENT_DRAW_FRAMES: [[DrawMultipleData; 5]; 10] = TridentPose {
        UpLeftA => [
            small_sprite(10, -10, 0x64).xor_palette(4),
            small_sprite(5, -15, 0x64).xor_palette(4),
            small_sprite(0, -20, 0x64).xor_palette(4),
            small_sprite(-5, -25, 0x64).xor_palette(4),
            large_sprite(-18, -38, 0x44).xor_palette(4),
        ],
        Up => [
            small_sprite(1, -4, 0x65).xor_palette(4),
            small_sprite(1, -11, 0x65).xor_palette(4),
            small_sprite(1, -18, 0x65).xor_palette(4),
            small_sprite(1, -25, 0x65).xor_palette(4),
            large_sprite(-3, -40, 0x62).xor_palette(4),
        ],
        DownLeftA => [
            small_sprite(-8, -9, 0x64).xor_palette(4).flip_x(),
            small_sprite(-3, -14, 0x64).xor_palette(4).flip_x(),
            small_sprite(3, -20, 0x64).xor_palette(4).flip_x(),
            small_sprite(9, -26, 0x64).xor_palette(4).flip_x(),
            large_sprite(12, -37, 0x44).xor_palette(4).flip_x(),
        ],
        Left => [
            small_sprite(-10, -20, 0x74).xor_palette(4).flip_x(),
            small_sprite(-3, -20, 0x74).xor_palette(4).flip_x(),
            small_sprite(4, -20, 0x74).xor_palette(4).flip_x(),
            small_sprite(11, -20, 0x74).xor_palette(4).flip_x(),
            large_sprite(18, -23, 0x60).xor_palette(4).flip_x(),
        ],
        UpLeftB => [
            small_sprite(-10, -30, 0x64).xor_palette(4).flip_x().flip_y(),
            small_sprite(-4, -24, 0x64).xor_palette(4).flip_x().flip_y(),
            small_sprite(2, -18, 0x64).xor_palette(4).flip_x().flip_y(),
            small_sprite(8, -12, 0x64).xor_palette(4).flip_x().flip_y(),
            large_sprite(12, -8, 0x44).xor_palette(4).flip_x().flip_y(),
        ],
        Down => [
            small_sprite(1, -32, 0x65).xor_palette(4).flip_y(),
            small_sprite(1, -25, 0x65).xor_palette(4).flip_y(),
            small_sprite(1, -18, 0x65).xor_palette(4).flip_y(),
            small_sprite(1, -11, 0x65).xor_palette(4).flip_y(),
            large_sprite(-3, -5, 0x62).xor_palette(4).flip_y(),
        ],
        DownRight => [
            small_sprite(13, -30, 0x64).xor_palette(4).flip_y(),
            small_sprite(8, -25, 0x64).xor_palette(4).flip_y(),
            small_sprite(2, -19, 0x64).xor_palette(4).flip_y(),
            small_sprite(-4, -13, 0x64).xor_palette(4).flip_y(),
            large_sprite(-16, -9, 0x44).xor_palette(4).flip_y(),
        ],
        Right => [
            small_sprite(14, -20, 0x74).xor_palette(4),
            small_sprite(7, -20, 0x74).xor_palette(4),
            small_sprite(0, -20, 0x74).xor_palette(4),
            small_sprite(-7, -20, 0x74).xor_palette(4),
            large_sprite(-21, -23, 0x60).xor_palette(4),
        ],
        UpRight => [
            small_sprite(13, -30, 0x64).xor_palette(4).flip_y(),
            small_sprite(8, -25, 0x64).xor_palette(4).flip_y(),
            small_sprite(2, -19, 0x64).xor_palette(4).flip_y(),
            small_sprite(-4, -13, 0x64).xor_palette(4).flip_y(),
            large_sprite(-16, -9, 0x44).xor_palette(4).flip_y(),
        ],
        DownLeftB => [
            small_sprite(-10, -30, 0x64).xor_palette(4).flip_x().flip_y(),
            small_sprite(-4, -24, 0x64).xor_palette(4).flip_x().flip_y(),
            small_sprite(-4, -24, 0x64).xor_palette(4).flip_x().flip_y(),
            small_sprite(-4, -24, 0x64).xor_palette(4).flip_x().flip_y(),
            small_sprite(-4, -24, 0x64).xor_palette(4).flip_x().flip_y(),
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const DIGGING_GAME_GUY_DRAW_FRAMES: [[DrawMultipleData; 3]; 3] = DiggingGameGuyPose {
        BackA => [
            large_sprite(0, -8, 0x40).xor_palette(5),
            small_sprite(4, 9, 0x56).xor_palette(6),
            large_sprite(0, 0, 0x42).xor_palette(5),
        ],
        BackB => [
            large_sprite(0, -8, 0x40).xor_palette(5),
            large_sprite(0, 0, 0x42).xor_palette(5),
            large_sprite(0, 0, 0x42).xor_palette(5),
        ],
        Front => [
            large_sprite(-1, -7, 0x40).xor_palette(5),
            large_sprite(-1, 0, 0x44).xor_palette(5),
            large_sprite(-1, 0, 0x44).xor_palette(5),
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const BOMB_SHOP_ENTITY_DRAW_FRAMES: [[DrawMultipleData; 1]; 6] = BombShopEntityPose {
        MerchantA => [large_sprite(0, 0, 0x48).xor_palette(5)],
        MerchantB => [large_sprite(0, 0, 0x4c).xor_palette(5)],
        Bombs => [large_sprite(0, 0, 0xc2).xor_palette(2)],
        Unknown3 => [large_sprite(0, 0, 0xc2).xor_palette(2)],
        RedBomb => [large_sprite(0, 0, 0x4e).xor_palette(4)],
        Unknown5 => [large_sprite(0, 0, 0x4e).xor_palette(4)],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const BIG_FAERIE_DRAW_FRAMES: [[DrawMultipleData; 4]; 4] = BigFaeriePose {
        WingsDownA => [
            large_sprite(-4, -8, 0x8e),
            large_sprite(4, -8, 0x8e).flip_x(),
            large_sprite(-4, 8, 0xae),
            large_sprite(4, 8, 0xae).flip_x(),
        ],
        WingsUpA => [
            large_sprite(-4, -8, 0x8c),
            large_sprite(4, -8, 0x8c).flip_x(),
            large_sprite(-4, 8, 0xac),
            large_sprite(4, 8, 0xac).flip_x(),
        ],
        WingsDownB => [
            large_sprite(-4, -8, 0x8a),
            large_sprite(4, -8, 0x8a).flip_x(),
            large_sprite(-4, 8, 0xaa),
            large_sprite(4, 8, 0xaa).flip_x(),
        ],
        WingsUpB => [
            large_sprite(-4, -8, 0x8c),
            large_sprite(4, -8, 0x8c).flip_x(),
            large_sprite(-4, 8, 0xac),
            large_sprite(4, 8, 0xac).flip_x(),
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const DESERT_BARRIER_DRAW_FRAMES: [[DrawMultipleData; 4]; 1] = DesertBarrierPose {
        Stone => [
            large_sprite(-8, -8, 0x8e),
            large_sprite(8, -8, 0x8e).flip_x(),
            large_sprite(-8, 8, 0xae),
            large_sprite(8, 8, 0xae).flip_x(),
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const SAGE_MANTLE_DRAW_FRAMES: [[DrawMultipleData; 4]; 1] = SageMantlePose {
        Mantle => [
            large_sprite(0, 0, 0x2c).xor_palette(3).xor_priority(1),
            large_sprite(16, 0, 0x2c).xor_palette(3).xor_priority(1).flip_x(),
            large_sprite(0, 16, 0x2e).xor_palette(3),
            large_sprite(16, 16, 0x2e).xor_palette(3).flip_x(),
        ],
    };
}

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_SPAWN_PROBE_ALWAYS_LOCAL_X_VELOCITIES: [i8; 64] = [
    -16, -16, -16, -16, -16, -16, -16, -16, -16, -14, -12, -10, -8, -6, -4, -2, 0, 2, 4, 6, 8, 10,
    12, 14, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 14, 12, 10, 8, 6, 4, 2,
    0, -2, -4, -6, -8, -10, -12, -14, -16, -16, -16, -16, -16, -16, -16, -16, -16,
];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_SPAWN_PROBE_ALWAYS_LOCAL_Y_VELOCITIES: [i8; 64] = [
    0, 2, 4, 6, 8, 10, 12, 14, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 14,
    12, 10, 8, 6, 4, 2, 0, -2, -4, -6, -8, -10, -12, -14, -16, -16, -16, -16, -16, -16, -16, -16,
    -16, -16, -16, -16, -16, -16, -16, -16, -16, -14, -12, -10, -8, -6, -4, -2, 0,
];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_BEAMOS_LASER_HIT_X_OFFSETS: [i8; 4] = [-4, 4, -4, 4];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_BEAMOS_LASER_HIT_Y_OFFSETS: [i8; 4] = [-4, -4, 4, 4];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_BEAMOS_LASER_HIT_FLAGS: [u8; 4] = [6, 0x46, 0x86, 0xc6];

pub(in crate::zelda_rtl::sprite_main_draw) const BOMBOS_TABLET_MESSAGES: [u16; 2] = [0x10d, 0x10f];

pub(in crate::zelda_rtl::sprite_main_draw) const ETHER_TABLET_MESSAGES: [u16; 2] = [0x10d, 0x10e];

pub(in crate::zelda_rtl::sprite_main_draw) const PULL_SWITCH_FACING_DOWN_YOFFS: [u8; 12] =
    [9, 9, 10, 10, 11, 11, 12, 12, 13, 13, 14, 14];

pub(in crate::zelda_rtl::sprite_main_draw) const BAD_PULL_DOWN_SWITCH_DRAW_BAD_PULL_SWITCH_Y_OFFSET_INDEX_BY_GRAPHICS: [u8; 12] =
    [0, 0, 1, 1, 2, 2, 3, 3, 4, 5, 5, 5];

pub(in crate::zelda_rtl::sprite_main_draw) const BAD_PULL_UP_SWITCH_DRAW_BAD_PULL_SWITCH_Y_OFFSET_INDEX_BY_GRAPHICS: [u8; 12] =
    [0, 0, 1, 1, 2, 2, 3, 3, 4, 5, 5, 5];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_93_BUMPER_VELOCITIES: [i8; 4] = [0, 2, -2, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_D4_LANDMINE_OAM_FLAGS: [u8; 4] = [4, 2, 8, 2];

pub(in crate::zelda_rtl::sprite_main_draw) const TRIDENT_DRAW_X_OFFSETS: [i8; 5] = [24, -16, 0, 16, -8];

pub(in crate::zelda_rtl::sprite_main_draw) const TRIDENT_DRAW_Y_OFFSETS: [i8; 5] = [4, 4, 16, 21, 19];

pub(in crate::zelda_rtl::sprite_main_draw) const BOT_DRAW_LOCAL_GRAPHICS: [u8; 4] = [0, 1, 0, 1];

pub(in crate::zelda_rtl::sprite_main_draw) const BOT_DRAW_FLAGS: [u8; 4] = [0, 0, 0x40, 0x40];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_BOMB_SHOP_CLERK_LOCAL_GRAPHICS: [u8; 8] = [0, 1, 0, 1, 0, 1, 0, 1];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_BOMB_SHOP_CLERK_DELAY: [u8; 8] = [255, 32, 255, 24, 15, 24, 255, 15];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_BOMB_SHOP_HUFF_OAM_FLAGS: [u8; 4] = [4, 0x44, 0xc4, 0x84];

pub(in crate::zelda_rtl::sprite_main_draw) const FAERIE_CLOUD_DRAW_XY: [u16; 8] = [0xfff4, 0xfffa, 0, 6, 12, 18, 0, 6];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_57_DESERT_STATUE_NEXT_D: [u8; 4] = [3, 2, 0, 1];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_57_DESERT_STATUE_XV: [i8; 4] = [16, -16, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_57_DESERT_STATUE_YV: [i8; 4] = [0, 0, 16, -16];

pub(in crate::zelda_rtl::sprite_main_draw) const DASH_TREE_TOP_DRAW_X_OFFSETS: [i8; 16] =
    [10, 22, 30, 1, 34, 5, 13, 29, 0, 17, 27, 44, 15, 33, 18, 26];

pub(in crate::zelda_rtl::sprite_main_draw) const DASH_TREE_TOP_DRAW_Y_OFFSETS: [i8; 16] =
    [0, 4, 2, 7, 10, 16, 24, 23, 34, 35, 30, 31, 46, 42, 10, 11];

pub(in crate::zelda_rtl::sprite_main_draw) const DASH_TREE_TOP_DRAW_CHARS: [u8; 6] = [8, 8, 0x28, 0x28, 0x2a, 0x2a];

pub(in crate::zelda_rtl::sprite_main_draw) const DASH_TREE_TOP_DRAW_FL: [u8; 6] = [0x31, 0x71, 0x31, 0x71, 0x31, 0x71];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_82_ANTIFAIRY_CIRCLE_VEL: [i8; 2] = [1, -1];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_7_E_FIREBAR_CLOCKWISE_INCR: [i16; 4] = [-2, 2, -1, 1];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_BA_WHIRLPOOL_OAM_FLAGS: [u8; 4] = [0, 0x40, 0xc0, 0x80];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_5_D_ROLLER_VERTICAL_DOWN_FIRST_XYVEL: [i8; 6] = [-16, 16, 0, 0, -16, 16];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_66_WALL_CANNON_VERTICAL_LEFT_LOCAL_X_VELOCITIES: [i8; 4] = [0, 0, -16, 16];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_66_WALL_CANNON_VERTICAL_LEFT_LOCAL_Y_VELOCITIES: [i8; 4] = [-16, 16, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_66_WALL_CANNON_VERTICAL_LEFT_LOCAL_GRAPHICS: [u8; 4] = [0, 0, 2, 2];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_66_WALL_CANNON_VERTICAL_LEFT_OAM_FLAGS: [u8; 4] = [0x40, 0, 0, 0x80];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_5_B_SPARK_CLOCKWISE_OAM_FLAGS: [u8; 4] = [0, 0x40, 0x80, 0xc0];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_5_B_SPARK_CLOCKWISE_DIRECTIONS: [u8; 8] = [1, 3, 2, 0, 7, 5, 6, 4];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_80_FIRESNAKE_OAM_FLAGS: [u8; 4] = [0, 0x40, 0x80, 0xc0];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_80_FIRESNAKE_LOCAL_X_VELOCITIES: [i8; 4] = [24, -24, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_80_FIRESNAKE_LOCAL_Y_VELOCITIES: [i8; 4] = [0, 0, 24, -24];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_87_KODONGO_FIRE_OAM_FLAGS: [u8; 4] = [0, 0x40, 0xc0, 0x80];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_87_KODONGO_FIRE_LOCAL_GRAPHICS: [u8; 32] = [
    5, 4, 3, 1, 2, 0, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0,
];

pub(in crate::zelda_rtl::sprite_main_draw) const ARCHERY_GAME_DRAW_PRIZE_X_OFFSETS: [i8; 5] = [-8, -8, 0, 8, 16];

pub(in crate::zelda_rtl::sprite_main_draw) const ARCHERY_GAME_DRAW_PRIZE_Y_OFFSETS: [i8; 5] = [-24, -16, -20, -20, -20];

pub(in crate::zelda_rtl::sprite_main_draw) const ARCHERY_GAME_DRAW_PRIZE_CHARS: [u8; 3] = [0x0b, 0x1b, 0xb6];

pub(in crate::zelda_rtl::sprite_main_draw) const ARCHERY_GAME_DRAW_PRIZE_FLAGS: [u8; 5] = [0x38, 0x38, 0x34, 0x35, 0x35];

pub(in crate::zelda_rtl::sprite_main_draw) const ARCHERY_GAME_DRAW_PRIZE_CHARS_3: [u8; 6] = [0x12, 0x32, 0x31, 3, 0x22, 0x33];

pub(in crate::zelda_rtl::sprite_main_draw) const ARCHERY_GAME_DRAW_PRIZE_CHARS_4: [u8; 6] = [0x7c, 0x7c, 0x22, 2, 0x12, 0x33];

pub(in crate::zelda_rtl::sprite_main_draw) const ARCHERY_GAME_GUY_DRAW_X_OFFSETS: [i8; 15] =
    [0, 0, 0, 0, 0, -5, 0, -1, -1, 0, 0, 0, 0, 1, 1];

pub(in crate::zelda_rtl::sprite_main_draw) const ARCHERY_GAME_GUY_DRAW_Y_OFFSETS: [i8; 15] = [
    0, -10, -10, 0, -10, -3, 0, -10, -10, 0, -10, -10, 0, -10, -10,
];

pub(in crate::zelda_rtl::sprite_main_draw) const ARCHERY_GAME_GUY_DRAW_CHARS: [u8; 15] =
    [0x26, 6, 6, 8, 6, 0x3a, 0x26, 6, 6, 0x26, 6, 6, 0x26, 6, 6];

pub(in crate::zelda_rtl::sprite_main_draw) const ARCHERY_GAME_GUY_DRAW_FLAGS: [u8; 15] =
    [8, 6, 6, 8, 6, 8, 8, 6, 6, 8, 6, 6, 8, 6, 6];

pub(in crate::zelda_rtl::sprite_main_draw) const ARCHERY_GAME_GUY_DRAW_BIG: [u8; 15] =
    [2, 2, 2, 2, 2, 0, 2, 2, 2, 2, 2, 2, 2, 2, 2];

pub(in crate::zelda_rtl::sprite_main_draw) const PUSH_SWITCH_DRAW_OAM: [(i8, i8, u8, u8); 40] = [
    (4, 20, 0xdc, 0x20),
    (4, 12, 0xdd, 0x20),
    (4, 12, 0xdd, 0x20),
    (4, 12, 0xdd, 0x20),
    (0, 0, 0xca, 0x20),
    (3, 12, 0xdd, 0x20),
    (3, 20, 0xdc, 0x20),
    (3, 20, 0xdc, 0x20),
    (3, 20, 0xdc, 0x20),
    (0, 0, 0xca, 0x20),
    (-8, 8, 0xea, 0x20),
    (0, 8, 0xeb, 0x20),
    (-8, 16, 0xfa, 0x20),
    (0, 16, 0xfb, 0x20),
    (0, 0, 0xca, 0x20),
    (-12, 4, 0xcc, 0x20),
    (-4, 4, 0xcd, 0x20),
    (-4, 4, 0xcd, 0x20),
    (-4, 4, 0xcd, 0x20),
    (0, 0, 0xca, 0x20),
    (-10, 4, 0xcc, 0x20),
    (-4, 4, 0xcd, 0x20),
    (-4, 4, 0xcd, 0x20),
    (-4, 4, 0xcd, 0x20),
    (0, 0, 0xca, 0x20),
    (-8, 4, 0xcc, 0x20),
    (-4, 4, 0xcd, 0x20),
    (-4, 4, 0xcd, 0x20),
    (-4, 4, 0xcd, 0x20),
    (0, 0, 0xca, 0x20),
    (4, 3, 0xe2, 0x20),
    (-6, 4, 0xcc, 0x20),
    (-4, 4, 0xcd, 0x20),
    (-4, 4, 0xcd, 0x20),
    (0, 0, 0xca, 0x20),
    (4, 3, 0xf1, 0x20),
    (-6, 4, 0xcc, 0x20),
    (-4, 4, 0xcd, 0x20),
    (-4, 4, 0xcd, 0x20),
    (0, 0, 0xca, 0x20),
];

pub(in crate::zelda_rtl::sprite_main_draw) const PUSH_SWITCH_DRAW_WH: [u8; 16] = [
    8, 6, 0x10, 0x10, 0x10, 8, 0x10, 8, 0x10, 8, 0x10, 8, 0x10, 3, 0x10, 8,
];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_21_WATER_SWITCH_DELAY: [u8; 10] = [40, 6, 3, 3, 3, 5, 1, 1, 3, 12];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_21_WATER_SWITCH_DIR: [u8; 10] = [0, 1, 2, 3, 4, 5, 5, 6, 7, 6];
