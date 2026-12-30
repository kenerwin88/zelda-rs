use super::sprite::{large_sprite, small_sprite, DrawMultipleData};

pub(super) const POLYHEDRAL_PALETTE: [u16; 8] =
    [0, 0x14d, 0x1b0, 0x1f3, 0x256, 0x279, 0x2fd, 0x35f];
pub(super) const FEATURE_DIM_ENDING_FLASHES: u32 = 65536;
pub(super) const ENDING_SCENE_ENTRANCES: [u16; 16] = [
    0x1000, 2, 0x1002, 0x1012, 0x1004, 0x1006, 0x1010, 0x1014, 0x100a, 0x1016, 0x5d, 0x64, 0x100e,
    0x1008, 0x1018, 0x180,
];
pub(super) const ENDING_SPRITE_PACKS: [u8; 17] = [
    0x28, 0x46, 0x27, 0x2e, 0x2b, 0x2b, 0xe, 0x2c, 0x1a, 0x29, 0x47, 0x28, 0x27, 0x28, 0x2a, 0x28,
    0x2d,
];
pub(super) const ENDING_SPRITE_PALETTES: [u8; 17] = [
    1, 0x40, 1, 4, 1, 1, 1, 0x11, 1, 1, 0x47, 0x40, 1, 1, 1, 1, 1,
];
pub(super) const ENDING_SCENE_SCROLL_TARGET_Y: [u16; 16] = [
    0x6f2, 0x210, 0x72c, 0xc00, 0x10c, 0xa9b, 0x10, 0x510, 0x89, 0xa8e, 0x222c, 0x2510, 0x826,
    0x5c, 0x20a, 0x30,
];
pub(super) const ENDING_SCENE_SCROLL_TARGET_X: [u16; 16] = [
    0x77f, 0x480, 0x193, 0xaa, 0x878, 0x847, 0x4fd, 0xc57, 0x40f, 0x478, 0xa00, 0x200, 0x201,
    0xaa1, 0x26f, 0,
];
pub(super) const ENDING_SCENE_SCROLL_Y_VELOCITIES: [i8; 16] =
    [-1, -1, 1, -1, 1, 1, 0, 1, 0, -1, -1, 0, 0, 0, 1, -1];
pub(super) const ENDING_SCENE_SCROLL_X_VELOCITIES: [i8; 16] =
    [0, 0, -1, 0, 0, -1, 1, 0, -1, 0, 0, 0, 1, -1, 1, 0];
pub(super) const BG2HOFS: usize = 0x210f;
pub(super) type IntroSpriteEnt = (i8, i8, u8, u8, u8);

pub(super) const ENDING_SPRITE_X_OFFSETS: [u16; 85] = [
    0x1e0, 0x200, 0x1ed, 0x203, 0x1da, 0x216, 0x1c8, 0x228, 0x1c0, 0x1e0, 0x208, 0x228, 0xf8, 0xf0,
    0x278, 0x298, 0x1e0, 0x200, 0x220, 0x288, 0x1e2, 0xe0, 0x150, 0xe8, 0x168, 0x128, 0x170, 0x170,
    0x335, 0x335, 0x300, 0xb8, 0xce, 0xac, 0xc4, 0x3b0, 0x390, 0x3d0, 0xf8, 0xc8, 0x80, 0xf8, 0xf8,
    0xf8, 0xf8, 0xf8, 0xe8, 0xf8, 0xd8, 0xf8, 0xc8, 0x108, 0x70, 0x70, 0x70, 0x68, 0x88, 0x70,
    0x40, 0x70, 0x4f, 0x61, 0x37, 0x79, 0xc8, 0x278, 0x258, 0x1d8, 0x1c8, 0x188, 0x270, 0x180,
    0x2e8, 0x270, 0x270, 0x2a0, 0x2a0, 0x2a4, 0x2fc, 0x76, 0x73, 0x76, 0x0, 0xd0, 0x80,
];
pub(super) const ENDING_SPRITE_Y_OFFSETS: [u16; 85] = [
    0x158, 0x158, 0x138, 0x138, 0x140, 0x140, 0x150, 0x150, 0x120, 0x120, 0x120, 0x120, 0x60, 0x37,
    0xc2, 0xc2, 0x16b, 0x16c, 0x16b, 0xb8, 0x16b, 0x80, 0x60, 0x146, 0x146, 0x1c6, 0x70, 0x70,
    0x128, 0x128, 0x16f, 0xf5, 0xfc, 0x10d, 0x10d, 0x40, 0x40, 0x40, 0x150, 0x158, 0xf4, 0x120,
    0x120, 0x120, 0x120, 0x120, 0x108, 0x100, 0xd8, 0xd8, 0xf0, 0xf0, 0x3c, 0x3c, 0x3c, 0x90, 0x80,
    0x3c, 0x16c, 0x16c, 0x174, 0x174, 0x175, 0x175, 0x250, 0x2b0, 0x2b0, 0x2a0, 0x2b0, 0x2b0,
    0x2b8, 0xd8, 0x24b, 0x1b0, 0x1c8, 0x1c8, 0x1b0, 0x230, 0x230, 0x8b, 0x83, 0x85, 0x2c, 0xf8,
    0x100,
];
pub(super) const ENDING_SCENE_SPRITE_RANGES: [usize; 17] = [
    0, 12, 14, 21, 28, 31, 35, 38, 40, 41, 52, 58, 64, 71, 72, 79, 85,
];


sprite_frames! {
    pub(super) const END_SEQUENCE_DRAW_FRAMES0: [[DrawMultipleData; 3]; 4] = EndSequence0Pose {
        SideA => [
            large_sprite(0, -8, 0x2a).toggle_bank().xor_palette(3),
            large_sprite(0, -8, 0x2a).toggle_bank().xor_palette(3),
            large_sprite(0, 0, 0xca).toggle_bank().xor_palette(7).flip_x(),
        ],
        SideB => [
            large_sprite(0, -8, 0x2a).toggle_bank().xor_palette(3),
            large_sprite(0, -8, 0x2a).toggle_bank().xor_palette(3),
            large_sprite(0, 0, 0xca).toggle_bank().xor_palette(7),
        ],
        FrontA => [
            small_sprite(-2, 0, 0x77).toggle_bank().xor_palette(7),
            large_sprite(0, -8, 0x2a).toggle_bank().xor_palette(3),
            large_sprite(0, 0, 0xca).toggle_bank().xor_palette(7).flip_x(),
        ],
        FrontB => [
            small_sprite(-3, 0, 0x66).toggle_bank().xor_palette(7),
            large_sprite(0, -8, 0x2a).toggle_bank().xor_palette(3),
            large_sprite(0, 0, 0xca).toggle_bank().xor_palette(7).flip_x(),
        ],
    };
}

sprite_frames! {
    pub(super) const END_SEQUENCE_DRAW_FRAMES1: [[DrawMultipleData; 3]; 2] = EndSequence1Pose {
        NetRaisedA => [
            large_sprite(14, -7, 0x48).toggle_bank().xor_palette(6),
            large_sprite(0, -6, 0x44).toggle_bank().xor_palette(4),
            large_sprite(0, 0, 0x4e).toggle_bank().xor_palette(4),
        ],
        NetRaisedB => [
            large_sprite(13, -14, 0x48).toggle_bank().xor_palette(6),
            large_sprite(0, -8, 0x44).toggle_bank().xor_palette(4),
            large_sprite(0, 0, 0x46).toggle_bank().xor_palette(4),
        ],
    };
}

sprite_frames! {
    pub(super) const END_SEQUENCE_DRAW_FRAMES2: [[DrawMultipleData; 8]; 2] = EndSequence2Pose {
        PairA => [
            small_sprite(-2, -16, 0x78).toggle_bank().xor_palette(6).xor_priority(3),
            large_sprite(0, -24, 0x24).toggle_bank().xor_palette(6).xor_priority(3),
            large_sprite(0, -16, 0xc2).toggle_bank().xor_palette(6).xor_priority(3),
            small_sprite(61, -16, 0x77).toggle_bank().xor_palette(3).xor_priority(3),
            large_sprite(64, -24, 0xc4).toggle_bank().xor_palette(3).xor_priority(3),
            large_sprite(64, -16, 0xca).toggle_bank().xor_palette(3).xor_priority(3).flip_x(),
            large_sprite(0, -6, 0x6c).xor_palette(1).xor_priority(3),
            large_sprite(64, -6, 0x6c).xor_palette(1).xor_priority(3),
        ],
        PairB => [
            small_sprite(-2, -16, 0x68).toggle_bank().xor_palette(6).xor_priority(3),
            large_sprite(0, -24, 0x24).toggle_bank().xor_palette(6).xor_priority(3),
            large_sprite(0, -16, 0xc2).toggle_bank().xor_palette(6).xor_priority(3),
            small_sprite(61, -16, 0x66).toggle_bank().xor_palette(3).xor_priority(3),
            large_sprite(64, -24, 0xc4).toggle_bank().xor_palette(3).xor_priority(3),
            large_sprite(64, -16, 0xca).toggle_bank().xor_palette(3).xor_priority(3).flip_x(),
            large_sprite(0, -6, 0x6c).xor_palette(1).xor_priority(3),
            large_sprite(64, -6, 0x6c).xor_palette(1).xor_priority(3),
        ],
    };
}

sprite_frames! {
    pub(super) const END_SEQUENCE_DRAW_FRAMES3: [[DrawMultipleData; 4]; 3] = EndSequence3Pose {
        LeftPair => [
            large_sprite(0, 0, 0x22),
            large_sprite(48, 0, 0x64),
            large_sprite(0, 10, 0x6c).toggle_bank(),
            large_sprite(48, 10, 0x6c).toggle_bank(),
        ],
        MiddlePair => [
            large_sprite(0, 0, 0x64),
            large_sprite(48, 0, 0x22),
            large_sprite(0, 10, 0x6c).toggle_bank(),
            large_sprite(48, 10, 0x6c).toggle_bank(),
        ],
        RightPair => [
            large_sprite(0, 0, 0x64),
            large_sprite(48, 0, 0x64),
            large_sprite(0, 10, 0x6c).toggle_bank(),
            large_sprite(48, 10, 0x6c).toggle_bank(),
        ],
    };
}

sprite_frames! {
    pub(super) const END_SEQUENCE_DRAW_FRAMES4: [[DrawMultipleData; 4]; 2] = EndSequence4Pose {
        SwordDown => [
            small_sprite(10, 8, 0x32).xor_palette(5).flip_y(),
            small_sprite(10, 16, 0x22).xor_palette(5).flip_y(),
            large_sprite(0, -10, 0x00).xor_palette(4),
            large_sprite(0, 0, 0x2c).xor_palette(4),
        ],
        SwordUp => [
            small_sprite(10, -14, 0x22).xor_palette(5),
            small_sprite(10, -6, 0x32).xor_palette(5),
            large_sprite(0, -10, 0x2a).xor_palette(4),
            large_sprite(0, 0, 0x28).xor_palette(4),
        ],
    };
}

sprite_frames! {
    pub(super) const END_SEQUENCE_DRAW_FRAMES5: [[DrawMultipleData; 5]; 2] = EndSequence5Pose {
        BannerA => [
            small_sprite(10, 16, 0x05).xor_palette(5).flip_y(),
            small_sprite(10, 8, 0x15).xor_palette(5).flip_y(),
            large_sprite(-4, 2, 0x07).xor_palette(5),
            large_sprite(0, -7, 0x00).xor_palette(7),
            large_sprite(0, 1, 0x02).xor_palette(7),
        ],
        Unknown1 => [
            small_sprite(10, -20, 0x05).xor_palette(5),
            small_sprite(10, -12, 0x15).xor_palette(5),
            large_sprite(-7, 1, 0x07).xor_palette(5).flip_x(),
            large_sprite(0, -7, 0x00).xor_palette(7),
            large_sprite(0, 1, 0x02).xor_palette(7),
        ],
    };
}

sprite_frames! {
    pub(super) const END_SEQUENCE_DRAW_FRAMES6: [[DrawMultipleData; 3]; 1] = EndSequence6Pose {
        Seated => [
            large_sprite(-6, -2, 0x06).toggle_bank().xor_palette(3),
            large_sprite(0, -9, 0x0e).toggle_bank().xor_palette(4),
            large_sprite(0, -1, 0x08).toggle_bank().xor_palette(4),
        ],
    };
}

sprite_frames! {
    pub(super) const END_SEQUENCE_DRAW_FRAMES7: [[DrawMultipleData; 5]; 2] = EndSequence7Pose {
        Unknown0 => [
            large_sprite(0, -10, 0x2a).xor_palette(4),
            large_sprite(0, 0, 0x28).xor_palette(4),
            small_sprite(10, 16, 0x05).xor_palette(5).flip_y(),
            small_sprite(10, 8, 0x15).xor_palette(5).flip_y(),
            large_sprite(-4, 2, 0x07).xor_palette(5),
        ],
        Banner => [
            large_sprite(0, -7, 0x00).xor_palette(7),
            large_sprite(0, 1, 0x02).xor_palette(7),
            small_sprite(10, -20, 0x05).xor_palette(5),
            small_sprite(10, -12, 0x15).xor_palette(5),
            large_sprite(-7, 1, 0x07).xor_palette(5).flip_x(),
        ],
    };
}

sprite_frames! {
    pub(super) const END_SEQUENCE_DRAW_FRAMES8: [[DrawMultipleData; 1]; 1] = EndSequence8Pose {
        Shadow => [small_sprite(0, -19, 0xaf).toggle_bank().xor_palette(4).xor_priority(3)],
    };
}

sprite_frames! {
    pub(super) const END_SEQUENCE_DRAW_FRAMES9: [[DrawMultipleData; 2]; 2] = EndSequence9Pose {
        Front => [
            large_sprite(-16, -24, 0x04).toggle_bank().xor_palette(3).xor_priority(3),
            large_sprite(-16, -16, 0x64).toggle_bank().xor_palette(3).xor_priority(3),
        ],
        Back => [
            large_sprite(-16, -24, 0x62).toggle_bank().xor_palette(3).xor_priority(3),
            large_sprite(-16, -16, 0x64).toggle_bank().xor_palette(3).xor_priority(3),
        ],
    };
}

sprite_frames! {
    pub(super) const END_SEQUENCE_DRAW_FRAMES10: [[DrawMultipleData; 1]; 4] = EndSequence10Pose {
        BoundA => [large_sprite(0, 0, 0x0c).xor_palette(6)],
        BoundB => [large_sprite(0, 0, 0x0a).xor_palette(6)],
        BoundC => [large_sprite(0, 0, 0xc5).xor_palette(6)],
        BoundD => [large_sprite(0, 0, 0xe1).xor_palette(6)],
    };
}

sprite_frames! {
    pub(super) const END_SEQUENCE_DRAW_FRAMES11: [[DrawMultipleData; 6]; 1] = EndSequence11Pose {
        Seated => [
            small_sprite(1, 4, 0x2a),
            small_sprite(1, 12, 0x3a),
            large_sprite(4, 0, 0x26),
            large_sprite(0, 9, 0x24),
            large_sprite(8, 9, 0x24).flip_x(),
            large_sprite(4, 20, 0x6c).toggle_bank(),
        ],
    };
}

sprite_frames! {
    pub(super) const END_SEQUENCE_DRAW_FRAMES12: [[DrawMultipleData; 3]; 7] = EndSequence12Pose {
        FrontA => [
            large_sprite(0, -7, 0x00).toggle_bank().xor_palette(6),
            large_sprite(0, -7, 0x00).toggle_bank().xor_palette(6),
            large_sprite(0, 0, 0x06).toggle_bank().xor_palette(6),
        ],
        FrontB => [
            large_sprite(0, -7, 0x00).toggle_bank().xor_palette(6),
            large_sprite(0, -7, 0x00).toggle_bank().xor_palette(6),
            large_sprite(0, 0, 0x06).toggle_bank().xor_palette(6).flip_x(),
        ],
        FrontC => [
            large_sprite(0, -8, 0x00).toggle_bank().xor_palette(6),
            large_sprite(0, -8, 0x00).toggle_bank().xor_palette(6),
            large_sprite(0, 0, 0x20).toggle_bank().xor_palette(6),
        ],
        SideA => [
            large_sprite(0, -8, 0x02).toggle_bank().xor_palette(6),
            large_sprite(0, -8, 0x02).toggle_bank().xor_palette(6),
            large_sprite(0, 0, 0x2c).toggle_bank().xor_palette(6),
        ],
        SideB => [
            small_sprite(-3, 0, 0x2f).toggle_bank().xor_palette(6),
            large_sprite(0, -7, 0x02).toggle_bank().xor_palette(6),
            large_sprite(0, 0, 0x2c).toggle_bank().xor_palette(6),
        ],
        SideC => [
            small_sprite(-5, 2, 0x2f).toggle_bank().xor_palette(6),
            large_sprite(0, -8, 0x02).toggle_bank().xor_palette(6),
            large_sprite(0, 0, 0x2c).toggle_bank().xor_palette(6),
        ],
        SideD => [
            small_sprite(-5, 2, 0x3f).toggle_bank().xor_palette(6),
            large_sprite(0, -8, 0x02).toggle_bank().xor_palette(6),
            large_sprite(0, 0, 0x2c).toggle_bank().xor_palette(6),
        ],
    };
}

sprite_frames! {
    pub(super) const END_SEQUENCE_DRAW_FRAMES13: [[DrawMultipleData; 2]; 8] = EndSequence13Pose {
        StepA => [large_sprite(0, -7, 0x00).xor_palette(7), large_sprite(0, 1, 0x02).xor_palette(7).flip_x()],
        StepB => [large_sprite(0, -8, 0x00).xor_palette(7), large_sprite(0, 1, 0x02).xor_palette(7)],
        StepC => [large_sprite(0, -9, 0x00).xor_palette(7), large_sprite(0, 1, 0x02).xor_palette(7)],
        StepD => [large_sprite(0, -7, 0x00).xor_palette(7), large_sprite(0, 1, 0x02).xor_palette(7)],
        StepE => [large_sprite(0, -7, 0x00).xor_palette(7), large_sprite(0, 1, 0x02).xor_palette(7).flip_x()],
        StepF => [large_sprite(0, -8, 0x00).xor_palette(7), large_sprite(0, 1, 0x02).xor_palette(7).flip_x()],
        StepG => [large_sprite(0, -9, 0x00).xor_palette(7), large_sprite(0, 1, 0x02).xor_palette(7).flip_x()],
        StepH => [large_sprite(0, -7, 0x00).xor_palette(7), large_sprite(0, 1, 0x02).xor_palette(7).flip_x()],
    };
}

sprite_frames! {
    pub(super) const END_SEQUENCE_DRAW_FRAMES14: [[DrawMultipleData; 1]; 6] = EndSequence14Pose {
        Unknown0 => [small_sprite(0, 0, 0x00)],
        SmallCross => [small_sprite(0, 0, 0xc7).xor_palette(2).xor_priority(3)],
        SmallStar => [small_sprite(0, 0, 0x80).xor_palette(2).xor_priority(3)],
        LargeCross => [small_sprite(0, 0, 0xb6).xor_palette(2).xor_priority(3)],
        LargeStar => [small_sprite(0, 0, 0xb7).xor_palette(2).xor_priority(3)],
        DiagonalStar => [small_sprite(0, 0, 0xa6).xor_palette(2).xor_priority(3)],
    };
}

sprite_frames! {
    pub(super) const END_SEQUENCE_DRAW_FRAMES15: [[DrawMultipleData; 6]; 1] = EndSequence15Pose {
        Standing => [
            small_sprite(-3, 17, 0x2b),
            small_sprite(-3, 25, 0x3b),
            large_sprite(0, 0, 0x0e),
            large_sprite(16, 0, 0x0e).flip_x(),
            large_sprite(0, 16, 0x2e),
            large_sprite(16, 16, 0x2e).flip_x(),
        ],
    };
}

sprite_frames! {
    pub(super) const END_SEQUENCE_DRAW_FRAMES16: [[DrawMultipleData; 3]; 1] = EndSequence16Pose {
        Standing => [
            large_sprite(8, 5, 0x04).xor_palette(5),
            large_sprite(0, 16, 0x06).xor_palette(4),
            large_sprite(16, 16, 0x06).xor_palette(4).flip_x(),
        ],
    };
}

sprite_frames! {
    pub(super) const END_SEQUENCE_DRAW_FRAMES17: [[DrawMultipleData; 2]; 1] = EndSequence17Pose {
        Standing => [large_sprite(0, 0, 0x00), large_sprite(0, 11, 0x02)],
    };
}

sprite_frames! {
    pub(super) const END_SEQUENCE_DRAW_FRAMES18: [[DrawMultipleData; 2]; 1] = EndSequence18Pose {
        Shadow => [large_sprite(0, 0, 0x0e), large_sprite(0, 64, 0x6c)],
    };
}

sprite_frames! {
    pub(super) const END_SEQUENCE_DRAW_FRAMES19: [[DrawMultipleData; 2]; 4] = EndSequence19Pose {
        FrontA => [large_sprite(0, 0, 0x82).xor_palette(4), large_sprite(0, 7, 0x4e).xor_palette(5)],
        SideA => [large_sprite(0, 0, 0x80).xor_palette(4).flip_x(), large_sprite(0, 7, 0x4e).xor_palette(5)],
        FrontB => [large_sprite(0, 0, 0x82).xor_palette(4), large_sprite(0, 7, 0x4e).xor_palette(5)],
        SideB => [large_sprite(0, 0, 0x80).xor_palette(4), large_sprite(0, 7, 0x4e).xor_palette(5)],
    };
}

sprite_frames! {
    pub(super) const END_SEQUENCE_DRAW_FRAMES20: [[DrawMultipleData; 3]; 2] = EndSequence20Pose {
        ArmRaised => [
            small_sprite(-4, 1, 0x68).xor_palette(6),
            large_sprite(0, -8, 0x40).xor_palette(6),
            large_sprite(0, 1, 0x42).xor_palette(6),
        ],
        ArmLowered => [
            small_sprite(-4, 1, 0x78).xor_palette(6),
            large_sprite(0, -8, 0x40).xor_palette(6),
            large_sprite(0, 1, 0x42).xor_palette(6),
        ],
    };
}

sprite_frames! {
    pub(super) const END_SEQUENCE_DRAW_FRAMES21: [[DrawMultipleData; 3]; 2] = EndSequence21Pose {
        StandA => [
            small_sprite(8, 5, 0x79).xor_palette(3),
            large_sprite(0, -10, 0x8e).xor_palette(4),
            large_sprite(0, 0, 0x6e).xor_palette(3),
        ],
        StandB => [
            large_sprite(0, -10, 0x8e).xor_palette(4),
            large_sprite(0, -10, 0x8e).xor_palette(4),
            large_sprite(0, 0, 0x6e).xor_palette(3),
        ],
    };
}

sprite_frames! {
    pub(super) const END_SEQUENCE_DRAW_FRAMES22: [[DrawMultipleData; 3]; 2] = EndSequence22Pose {
        StandA => [
            small_sprite(11, -3, 0x69).xor_palette(4),
            large_sprite(0, -12, 0x04).xor_palette(4),
            large_sprite(0, 0, 0x60).xor_palette(4),
        ],
        StandB => [
            small_sprite(10, -3, 0x67).xor_palette(4),
            large_sprite(0, -12, 0x04).xor_palette(4),
            large_sprite(0, 0, 0x60).xor_palette(4),
        ],
    };
}

sprite_frames! {
    pub(super) const END_SEQUENCE_DRAW_FRAMES23: [[DrawMultipleData; 3]; 2] = EndSequence23Pose {
        ArmRaised => [
            small_sprite(-2, 1, 0x68).xor_palette(4),
            large_sprite(0, -8, 0xc0).xor_palette(4),
            large_sprite(0, 0, 0xc2).xor_palette(4),
        ],
        ArmLowered => [
            small_sprite(-3, 1, 0x78).xor_palette(4),
            large_sprite(0, -8, 0xc0).xor_palette(4),
            large_sprite(0, 0, 0xc2).xor_palette(4),
        ],
    };
}

sprite_frames! {
    pub(super) const END_SEQUENCE_DRAW_FRAMES24: [[DrawMultipleData; 2]; 2] = EndSequence24Pose {
        StepA => [large_sprite(0, -10, 0x4c).xor_palette(4), large_sprite(0, 0, 0x6c).xor_palette(5)],
        StepB => [large_sprite(0, -9, 0x4c).xor_palette(4), large_sprite(0, 0, 0xa8).xor_palette(5)],
    };
}

sprite_frames! {
    pub(super) const END_SEQUENCE_DRAW_FRAMES25: [[DrawMultipleData; 2]; 2] = EndSequence25Pose {
        StepA => [large_sprite(0, -7, 0x4a).xor_palette(4), large_sprite(0, 0, 0x6a).xor_palette(6)],
        StepB => [large_sprite(0, -7, 0x4a).xor_palette(4), large_sprite(0, 0, 0xa6).xor_palette(6)],
    };
}

sprite_frames! {
    pub(super) const END_SEQUENCE_DRAW_FRAMES26: [[DrawMultipleData; 3]; 4] = EndSequence26Pose {
        SideA => [
            large_sprite(-18, -24, 0xa4).toggle_bank().xor_palette(4).xor_priority(3),
            large_sprite(-16, -16, 0xa8).toggle_bank().xor_palette(4).xor_priority(3),
            large_sprite(-18, -24, 0xa4).toggle_bank().xor_palette(4).xor_priority(3),
        ],
        SideB => [
            large_sprite(-18, -24, 0xa4).toggle_bank().xor_palette(4).xor_priority(3),
            large_sprite(-16, -16, 0xa6).toggle_bank().xor_palette(4).xor_priority(3),
            large_sprite(-18, -24, 0xa4).toggle_bank().xor_palette(4).xor_priority(3),
        ],
        FrontA => [
            small_sprite(-6, -17, 0x2d).toggle_bank().xor_palette(4).xor_priority(3),
            large_sprite(-16, -24, 0xa0).toggle_bank().xor_palette(4).xor_priority(3),
            large_sprite(-16, -16, 0xaa).toggle_bank().xor_palette(4).xor_priority(3),
        ],
        FrontB => [
            small_sprite(-5, -17, 0x2c).toggle_bank().xor_palette(4).xor_priority(3),
            large_sprite(-16, -24, 0xa0).toggle_bank().xor_palette(4).xor_priority(3),
            large_sprite(-16, -16, 0xaa).toggle_bank().xor_palette(4).xor_priority(3),
        ],
    };
}

sprite_frames! {
    pub(super) const END_SEQUENCE_DRAW_FRAMES27: [[DrawMultipleData; 2]; 3] = EndSequence27Pose {
        Flash => [large_sprite(0, -4, 0xaa).xor_priority(3), large_sprite(0, -4, 0xaa).xor_priority(3)],
        Sparks => [
            small_sprite(-4, -8, 0x90).xor_priority(3),
            small_sprite(12, -8, 0x90).xor_priority(3).flip_x(),
        ],
        Stars => [
            small_sprite(-6, -10, 0x91).xor_priority(3),
            small_sprite(14, -10, 0x91).xor_priority(3).flip_x(),
        ],
    };
}

sprite_frames! {
    pub(super) const END_SEQUENCE_DRAW_FRAMES28: [[DrawMultipleData; 2]; 4] = EndSequence28Pose {
        BackA => [
            large_sprite(0, 0, 0x22).toggle_bank().xor_palette(3),
            large_sprite(0, -8, 0xc2).toggle_bank().xor_palette(4),
        ],
        BackB => [
            large_sprite(0, 0, 0x22).toggle_bank().xor_palette(3).flip_x(),
            large_sprite(0, -8, 0xc2).toggle_bank().xor_palette(4),
        ],
        SideA => [
            large_sprite(0, -9, 0xc4).toggle_bank().xor_palette(4),
            large_sprite(0, 0, 0x22).toggle_bank().xor_palette(3),
        ],
        SideB => [
            large_sprite(0, -9, 0x24).toggle_bank().xor_palette(4),
            large_sprite(0, 0, 0x22).toggle_bank().xor_palette(3),
        ],
    };
}

sprite_frames! {
    pub(super) const END_SEQUENCE_DRAW_FRAMES29: [[DrawMultipleData; 3]; 1] = EndSequence29Pose {
        Chests => [
            large_sprite(-16, -12, 0x08).toggle_bank().xor_palette(7).xor_priority(3),
            large_sprite(0, -12, 0x20).toggle_bank().xor_palette(7).xor_priority(3),
            large_sprite(16, -12, 0x20).toggle_bank().xor_palette(7).xor_priority(3),
        ],
    };
}

sprite_frames! {
    pub(super) const END_SEQUENCE_DRAW_FRAMES30: [[DrawMultipleData; 1]; 1] = EndSequence30Pose {
        Panel => [large_sprite(0, 0, 0x86)],
    };
}

sprite_frames! {
    pub(super) const END_SEQUENCE_DRAW_FRAMES31: [[DrawMultipleData; 1]; 1] = EndSequence31Pose {
        Tool => [large_sprite(0, 0, 0x60).flip_y()],
    };
}

pub(super) const END_SEQUENCE_DRAW_FRAME_SETS: [&[super::sprite::SpriteFrame]; 32] = [
    &END_SEQUENCE_DRAW_FRAMES0,
    &END_SEQUENCE_DRAW_FRAMES1,
    &END_SEQUENCE_DRAW_FRAMES2,
    &END_SEQUENCE_DRAW_FRAMES3,
    &END_SEQUENCE_DRAW_FRAMES4,
    &END_SEQUENCE_DRAW_FRAMES5,
    &END_SEQUENCE_DRAW_FRAMES6,
    &END_SEQUENCE_DRAW_FRAMES7,
    &END_SEQUENCE_DRAW_FRAMES8,
    &END_SEQUENCE_DRAW_FRAMES9,
    &END_SEQUENCE_DRAW_FRAMES10,
    &END_SEQUENCE_DRAW_FRAMES11,
    &END_SEQUENCE_DRAW_FRAMES12,
    &END_SEQUENCE_DRAW_FRAMES13,
    &END_SEQUENCE_DRAW_FRAMES14,
    &END_SEQUENCE_DRAW_FRAMES15,
    &END_SEQUENCE_DRAW_FRAMES16,
    &END_SEQUENCE_DRAW_FRAMES17,
    &END_SEQUENCE_DRAW_FRAMES18,
    &END_SEQUENCE_DRAW_FRAMES19,
    &END_SEQUENCE_DRAW_FRAMES20,
    &END_SEQUENCE_DRAW_FRAMES21,
    &END_SEQUENCE_DRAW_FRAMES22,
    &END_SEQUENCE_DRAW_FRAMES23,
    &END_SEQUENCE_DRAW_FRAMES24,
    &END_SEQUENCE_DRAW_FRAMES25,
    &END_SEQUENCE_DRAW_FRAMES26,
    &END_SEQUENCE_DRAW_FRAMES27,
    &END_SEQUENCE_DRAW_FRAMES28,
    &END_SEQUENCE_DRAW_FRAMES29,
    &END_SEQUENCE_DRAW_FRAMES30,
    &END_SEQUENCE_DRAW_FRAMES31,
];

// ---------------------------------------------------------------------------
// Promoted ending method-local tables. Names retain the owning helper so
// generic C table names stay readable at callsites.
// ---------------------------------------------------------------------------

pub(super) const INTRO_COPY_SPRITE_TYPE4_TO_OAM_LEFT_ENTRIES: [(i8, i8, u8, u8, u8); 16] = [
    (0, 0, 0x80, 0x2b, 2),
    (16, 0, 0x82, 0x2b, 2),
    (32, 0, 0x84, 0x2b, 2),
    (48, 0, 0x86, 0x2b, 2),
    (0, 16, 0xa0, 0x2b, 2),
    (16, 16, 0xa2, 0x2b, 2),
    (32, 16, 0xa4, 0x2b, 2),
    (48, 16, 0xa6, 0x2b, 2),
    (0, 32, 0x88, 0x2b, 2),
    (16, 32, 0x8a, 0x2b, 2),
    (32, 32, 0x8c, 0x2b, 2),
    (48, 32, 0x8e, 0x2b, 2),
    (0, 48, 0xa8, 0x2b, 2),
    (16, 48, 0xaa, 0x2b, 2),
    (32, 48, 0xac, 0x2b, 2),
    (48, 48, 0xae, 0x2b, 2),
];

pub(super) const INTRO_COPY_SPRITE_TYPE4_TO_OAM_RIGHT_ENTRIES: [(i8, i8, u8, u8, u8); 16] = [
    (48, 0, 0x80, 0x6b, 2),
    (32, 0, 0x82, 0x6b, 2),
    (16, 0, 0x84, 0x6b, 2),
    (0, 0, 0x86, 0x6b, 2),
    (48, 16, 0xa0, 0x6b, 2),
    (32, 16, 0xa2, 0x6b, 2),
    (16, 16, 0xa4, 0x6b, 2),
    (0, 16, 0xa6, 0x6b, 2),
    (48, 32, 0x88, 0x6b, 2),
    (32, 32, 0x8a, 0x6b, 2),
    (16, 32, 0x8c, 0x6b, 2),
    (0, 32, 0x8e, 0x6b, 2),
    (48, 48, 0xa8, 0x6b, 2),
    (32, 48, 0xaa, 0x6b, 2),
    (16, 48, 0xac, 0x6b, 2),
    (0, 48, 0xae, 0x6b, 2),
];

pub(super) const INITIALIZE_SCENE_SPRITE_TRIFORCE_ROOM_TRIANGLE_X_OFFSETS: [i16; 3] =
    [0x4e, 0x5f, 0x72];

pub(super) const INITIALIZE_SCENE_SPRITE_TRIFORCE_ROOM_TRIANGLE_Y_OFFSETS: [i16; 3] =
    [0x9c, 0x9c, 0x9c];

pub(super) const INITIALIZE_SCENE_SPRITE_TRIFORCE_ROOM_TRIANGLE_X_VELOCITIES: [i8; 3] = [-2, 0, 2];

pub(super) const INITIALIZE_SCENE_SPRITE_TRIFORCE_ROOM_TRIANGLE_Y_VELOCITIES: [i8; 3] = [4, -4, 4];

pub(super) const ANIMATE_TRIFORCE_ROOM_TRIANGLE_HANDLE_CONTRACTING_FINAL_X: [u8; 3] =
    [0x59, 0x5f, 0x67];

pub(super) const ANIMATE_TRIFORCE_ROOM_TRIANGLE_HANDLE_CONTRACTING_FINAL_Y: [u8; 3] =
    [0x74, 0x68, 0x74];

pub(super) const INITIALIZE_SCENE_SPRITE_CREDITS_TRIANGLE_X_OFFSETS: [u8; 3] = [0x29, 0x5f, 0x97];

pub(super) const INITIALIZE_SCENE_SPRITE_CREDITS_TRIANGLE_Y_OFFSETS: [u8; 3] = [0x70, 0x20, 0x70];

pub(super) const ANIMATE_SCENE_SPRITE_CREDITS_TRIANGLE_X_ACCELERATION: [i8; 3] = [-1, 0, 1];

pub(super) const ANIMATE_SCENE_SPRITE_CREDITS_TRIANGLE_Y_ACCELERATION: [i8; 3] = [1, -1, 1];

pub(super) const CREDITS_HANDLE_SCENE_FADE_CREDITS_SCENE_FADE_SCROLL_LIMITS: [u16; 16] = [
    0x300, 0x280, 0x250, 0x2e0, 0x280, 0x250, 0x2c0, 0x2c0, 0x250, 0x250, 0x280, 0x250, 0x480,
    0x400, 0x250, 0x500,
];

pub(super) const CREDITS_HANDLE_SCENE_FADE_CREDITS_CASE0_SPRITE_CHARS: [u8; 12] = [
    0x1e, 0x20, 0x22, 0x22, 0x22, 0x22, 0x22, 0x22, 0x16, 0x16, 0x16, 0x16,
];

pub(super) const CREDITS_HANDLE_SCENE_FADE_CREDITS_CASE0_SPRITE_GFX: [u8; 12] =
    [6, 3, 2, 2, 2, 2, 2, 2, 6, 6, 6, 6];

pub(super) const CREDITS_HANDLE_SCENE_FADE_CASE0_OAM_FLAGS: [u8; 12] = [
    0x3b, 0x31, 0x3d, 0x3f, 0x39, 0x3b, 0x37, 0x3d, 0x39, 0x37, 0x37, 0x39,
];

pub(super) const ENDING_FUNC2_DELAYS: [u8; 27] = [
    10, 10, 10, 10, 20, 8, 8, 0, 255, 12, 12, 12, 12, 12, 12, 30, 8, 4, 4, 4, 0, 0, 255, 255, 144,
    4, 0,
];

pub(super) const ENDING_FUNC2_ENDING_SPRITE_ANIMATION_STEPS: [i8; 28] = [
    0, 0, 1, 0, 1, 0, 2, 3, 0, 2, 0, 1, 0, 1, 0, 1, 2, 3, 4, 5, 6, 3, 0, -1, -1, -1, 2, 3,
];

pub(super) const CREDITS_SPRITE_DRAW_ADD_SPARKLE_DELAYS: [u8; 6] = [32, 4, 4, 4, 5, 6];

pub(super) const CREDITS_SPRITE_DRAW_WALK_LINK_AWAY_FROM_PEDESTAL_DMA_SOURCES: [u16; 8] =
    [0x16c, 0x16e, 0x170, 0x172, 0x16c, 0x174, 0x176, 0x178];

pub(super) const CREDITS_SPRITE_DRAW_MOVE_SQUIRREL_X_VELOCITIES: [i8; 4] = [32, 24, -32, -24];

pub(super) const CREDITS_SPRITE_DRAW_MOVE_SQUIRREL_Y_VELOCITIES: [i8; 4] = [8, -8, -8, 8];

pub(super) const CREDITS_SPRITE_DRAW_CIRCLING_BIRDS_TARGET_X_OFFSETS: [i8; 2] = [0x20, -0x20];

pub(super) const CREDITS_SPRITE_DRAW_CIRCLING_BIRDS_TARGET_Y_OFFSETS: [i8; 2] = [0x10, -0x10];

pub(super) const END_SEQUENCE_32_HEALTH_AFTER_DEATH: [u8; 21] = [
    0x18, 0x18, 0x18, 0x18, 0x18, 0x20, 0x20, 0x28, 0x28, 0x30, 0x30, 0x38, 0x38, 0x38, 0x40, 0x40,
    0x40, 0x48, 0x48, 0x48, 0x50,
];

#[derive(Clone, Copy)]
pub(super) enum CreditsDeathCountSource {
    Palace(usize),
    Total,
}

impl CreditsDeathCountSource {
    pub(super) fn count(self, progress: &crate::game_state::SaveProgressState) -> u16 {
        match self {
            Self::Palace(palace) => progress.death_count_for_palace(palace),
            Self::Total => progress.total_death_save_counter(),
        }
    }
}

pub(super) const CREDITS_DEATH_COUNT_ORDER: [CreditsDeathCountSource; 14] = {
    use CreditsDeathCountSource::{Palace, Total};
    [
        Palace(1),
        Palace(0),
        Palace(2),
        Palace(3),
        Palace(10),
        Palace(6),
        Palace(5),
        Palace(8),
        Palace(11),
        Palace(9),
        Palace(7),
        Palace(12),
        Palace(13),
        Total,
    ]
};

pub(super) const CREDITS_ADD_NEXT_ATTRIBUTION_DIGITS_SCROLL_Y: [u16; 14] = [
    0x290, 0x298, 0x2a0, 0x2a8, 0x2b0, 0x2ba, 0x2c2, 0x2ca, 0x2d2, 0x2da, 0x2e2, 0x2ea, 0x2f2,
    0x310,
];

pub(super) const CREDITS_ADD_NEXT_ATTRIBUTION_DIGIT_CHARS: [u16; 2] = [0x3ce6, 0x3cf6];

pub(super) const INTRO_PERIODIC_SWORD_AND_INTRO_FLASH_CHARS: [u8; 10] =
    [0, 2, 0x20, 0x22, 4, 6, 8, 0x0a, 0x0c, 0x0e];

pub(super) const INTRO_PERIODIC_SWORD_AND_INTRO_FLASH_X_OFFSETS: [u8; 10] =
    [0x40, 0x40, 0x30, 0x50, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40];

pub(super) const INTRO_PERIODIC_SWORD_AND_INTRO_FLASH_Y_OFFSETS: [u16; 10] =
    [0x10, 0x20, 0x28, 0x28, 0x30, 0x40, 0x50, 0x60, 0x70, 0x80];

pub(super) const INTRO_SPRITE_TYPE_A_0_X_OFFSETS: [i16; 3] = [-38, 95, 230];

pub(super) const INTRO_SPRITE_TYPE_A_0_Y_OFFSETS: [i16; 3] = [200, -67, 200];

pub(super) const INTRO_SPRITE_TYPE_A_0_X_VELOCITIES: [i8; 3] = [1, 0, -1];

pub(super) const INTRO_SPRITE_TYPE_A_0_Y_VELOCITIES: [i8; 3] = [-1, 1, -1];

pub(super) const ANIMATE_SCENE_SPRITE_COPYRIGHT_SPRITE_ENTRIES: [(i8, i8, u8, u8, u8); 13] = [
    (0, 0, 0x40, 0x0a, 0),
    (8, 0, 0x41, 0x0a, 0),
    (16, 0, 0x42, 0x0a, 0),
    (24, 0, 0x68, 0x0a, 0),
    (32, 0, 0x41, 0x0a, 0),
    (40, 0, 0x42, 0x0a, 0),
    (48, 0, 0x43, 0x0a, 0),
    (56, 0, 0x44, 0x0a, 0),
    (64, 0, 0x50, 0x0a, 0),
    (72, 0, 0x51, 0x0a, 0),
    (80, 0, 0x52, 0x0a, 0),
    (88, 0, 0x53, 0x0a, 0),
    (96, 0, 0x54, 0x0a, 0),
];

pub(super) const INITIALIZE_SCENE_SPRITE_SPARKLE_X_OFFSETS: [u8; 4] = [0xc2, 0x98, 0x6f, 0x34];

pub(super) const INITIALIZE_SCENE_SPRITE_SPARKLE_Y_OFFSETS: [u8; 4] = [0x7c, 0x54, 0x7c, 0x57];

pub(super) const ANIMATE_SCENE_SPRITE_SPARKLE_SPRITE_ENTRIES: [(i8, i8, u8, u8, u8); 4] = [
    (0, 0, 0x80, 0x34, 0),
    (0, 0, 0xb7, 0x34, 0),
    (-4, -3, 0x64, 0x38, 2),
    (-4, -3, 0x62, 0x34, 2),
];

pub(super) const ANIMATE_SCENE_SPRITE_SPARKLE_STATES: [u8; 8] = [0, 1, 2, 3, 2, 1, 0xff, 0xff];

pub(super) const ANIMATE_SCENE_SPRITE_DRAW_TRIANGLE_LEFT_ENTRIES: [(i8, i8, u8, u8, u8); 16] = [
    (0, 0, 0x80, 0x1b, 2),
    (16, 0, 0x82, 0x1b, 2),
    (32, 0, 0x84, 0x1b, 2),
    (48, 0, 0x86, 0x1b, 2),
    (0, 16, 0xa0, 0x1b, 2),
    (16, 16, 0xa2, 0x1b, 2),
    (32, 16, 0xa4, 0x1b, 2),
    (48, 16, 0xa6, 0x1b, 2),
    (0, 32, 0x88, 0x1b, 2),
    (16, 32, 0x8a, 0x1b, 2),
    (32, 32, 0x8c, 0x1b, 2),
    (48, 32, 0x8e, 0x1b, 2),
    (0, 48, 0xa8, 0x1b, 2),
    (16, 48, 0xaa, 0x1b, 2),
    (32, 48, 0xac, 0x1b, 2),
    (48, 48, 0xae, 0x1b, 2),
];

pub(super) const ANIMATE_SCENE_SPRITE_DRAW_TRIANGLE_RIGHT_ENTRIES: [(i8, i8, u8, u8, u8); 16] = [
    (48, 0, 0x80, 0x5b, 2),
    (32, 0, 0x82, 0x5b, 2),
    (16, 0, 0x84, 0x5b, 2),
    (0, 0, 0x86, 0x5b, 2),
    (48, 16, 0xa0, 0x5b, 2),
    (32, 16, 0xa2, 0x5b, 2),
    (16, 16, 0xa4, 0x5b, 2),
    (0, 16, 0xa6, 0x5b, 2),
    (48, 32, 0x88, 0x5b, 2),
    (32, 32, 0x8a, 0x5b, 2),
    (16, 32, 0x8c, 0x5b, 2),
    (0, 32, 0x8e, 0x5b, 2),
    (48, 48, 0xa8, 0x5b, 2),
    (32, 48, 0xaa, 0x5b, 2),
    (16, 48, 0xac, 0x5b, 2),
    (0, 48, 0xae, 0x5b, 2),
];

pub(super) const INTRO_DISPLAY_LOGO_INTRO_LOGO_X: [u8; 4] = [0x60, 0x70, 0x80, 0x88];

pub(super) const INTRO_DISPLAY_LOGO_INTRO_LOGO_TILE: [u8; 4] = [0x69, 0x6b, 0x6d, 0x6e];

// ---------------------------------------------------------------------------
// Promoted nested ending tables from credits and intro match arms.
// ---------------------------------------------------------------------------

pub(super) const INTRO_SPRITE_TYPE_B_456_Y_ACCELERATION: [i8; 3] = [-1, -1, -1];

pub(super) const INTRO_SPRITE_TYPE_B_456_FINAL_Y2: [u8; 3] = [0x72, 0x66, 0x72];

pub(super) const CREDITS_HANDLE_SCENE_FADE_CREDITS_CASE2_BIRD_FLAG_FRAMES: [u8; 2] = [0x20, 0x40];

pub(super) const CREDITS_HANDLE_SCENE_FADE_CREDITS_CASE2_BIRD_OAM_VELOCITY_OFFSETS: [i8; 2] =
    [16, -16];

pub(super) const CREDITS_HANDLE_SCENE_FADE_CREDITS_CASE2_SPRITE_CHARS: [u8; 5] =
    [0x28, 0x2a, 0x2c, 0x2e, 0x2c];

pub(super) const CREDITS_HANDLE_SCENE_FADE_CREDITS_CASE2_SPRITE_GFX: [u8; 5] = [3, 3, 3, 3, 3];

pub(super) const CREDITS_HANDLE_SCENE_FADE_CASE2_DELAYS: [u8; 2] = [0x30, 0x10];

pub(super) const CREDITS_HANDLE_SCENE_FADE_CASE3_GRAPHICS: [u8; 4] = [1, 2, 3, 2];

pub(super) const CREDITS_HANDLE_SCENE_FADE_CREDITS_CASE4_SPRITE_CHARS: [u8; 2] = [0x30, 0x32];

pub(super) const CREDITS_HANDLE_SCENE_FADE_CREDITS_CASE4_SPRITE_GFX: [u8; 2] = [2, 2];

pub(super) const CREDITS_HANDLE_SCENE_FADE_CASE4_COUNTERS: [u16; 2] = [0x20, 0];

pub(super) const CREDITS_HANDLE_SCENE_FADE_CASE4_XY_VELOCITIES: [i8; 10] =
    [0, -12, -16, -12, 0, 12, 16, 12, 0, -12];

pub(super) const CREDITS_HANDLE_SCENE_FADE_CASE4_DELAY_VELOCITIES: [u8; 24] = [
    0x3b, 0x14, 0x1e, 0x1d, 0x2c, 0x2b, 0x42, 0x20, 0x27, 0x28, 0x2e, 0x38, 0x3a, 0x4c, 0x32, 0x44,
    0x2e, 0x2f, 0x1e, 0x28, 0x47, 0x35, 0x32, 0x30,
];

pub(super) const CREDITS_HANDLE_SCENE_FADE_CREDITS_CASE5_SHIELD_DMA_GFX: [u8; 2] = [0, 4];

pub(super) const CREDITS_HANDLE_SCENE_FADE_CREDITS_CASE5_LINK_DMA_GFX: [u16; 2] = [0x0a, 0x224];

pub(super) const CREDITS_HANDLE_SCENE_FADE_CREDITS_CASE5_SPRITE_CHARS: [u8; 2] = [10, 14];

pub(super) const CREDITS_HANDLE_SCENE_FADE_SPRITE_TYPES: [u8; 3] = [0x52, 0x55, 0x55];

pub(super) const CREDITS_HANDLE_SCENE_FADE_OAM_SIZES: [u8; 3] = [0x20, 8, 8];

pub(super) const CREDITS_HANDLE_SCENE_FADE_STATES: [u8; 3] = [3, 1, 1];

pub(super) const CREDITS_HANDLE_SCENE_FADE_GRAPHICS: [u8; 6] = [0, 5, 5, 1, 6, 6];

pub(super) const CREDITS_HANDLE_SCENE_FADE_GRAPHICS_STEPS: [i8; 2] = [1, -1];

pub(super) const CREDITS_HANDLE_SCENE_FADE_DELAYS1: [u8; 4] = [16, 14, 16, 18];

pub(super) const CREDITS_HANDLE_SCENE_FADE_DELAYS2: [u8; 4] = [20, 48, 20, 20];

pub(super) const CREDITS_HANDLE_SCENE_FADE_DIRECTIONS: [u8; 4] = [0, 1, 0, 1];

pub(super) const CREDITS_HANDLE_SCENE_FADE_OAM_FLAGS: [u8; 4] = [55, 55, 59, 61];

pub(super) const CREDITS_HANDLE_SCENE_FADE_CREDITS_CASE8_RUN_SPRITE_CHARS: [u8; 4] = [8, 8, 12, 12];

pub(super) const CREDITS_HANDLE_SCENE_FADE_WISH_POND_X_OFFSETS: [u8; 8] =
    [0, 4, 8, 12, 16, 20, 24, 0];

pub(super) const CREDITS_HANDLE_SCENE_FADE_WISH_POND_Y_OFFSETS: [u8; 8] =
    [0, 8, 16, 24, 32, 40, 4, 36];

pub(super) const CREDITS_HANDLE_SCENE_FADE_GRAPHICS_2: [u8; 16] =
    [1, 1, 2, 2, 1, 1, 1, 1, 2, 2, 2, 2, 0, 0, 0, 0];

pub(super) const CREDITS_HANDLE_SCENE_FADE_CREDITS_CASE12_SPRITE_GFX: [u8; 3] = [3, 3, 8];

pub(super) const CREDITS_HANDLE_SCENE_FADE_Z_OFFSETS: [u8; 15] =
    [2, 4, 5, 6, 6, 7, 7, 7, 7, 6, 6, 5, 4, 2, 0];

pub(super) const CREDITS_HANDLE_SCENE_FADE_CREDITS_CASE14_BIRD_GFX_FRAMES: [u8; 4] = [0, 1, 0, 2];

pub(super) const CREDITS_HANDLE_SCENE_FADE_CREDITS_CASE14_TIMING_THRESHOLDS: [u8; 5] =
    [2, 8, 32, 32, 8];

pub(super) const CREDITS_HANDLE_SCENE_FADE_X_OFFSETS: [u8; 4] = [0x76, 0x73, 0x71, 0x78];

pub(super) const CREDITS_HANDLE_SCENE_FADE_Y_OFFSETS: [u8; 4] = [0x8b, 0x83, 0x8d, 0x85];

pub(super) const CREDITS_HANDLE_SCENE_FADE_DELAYS: [u8; 8] = [6, 6, 6, 6, 6, 6, 10, 8];

pub(super) const CREDITS_HANDLE_SCENE_FADE_OAM_FLAGS_2: [u8; 4] = [0x61, 0x61, 0x3b, 0x39];

pub(super) const INTRO_PERIODIC_SWORD_AND_INTRO_FLASH_INTRO_SWORD_SPARKLE_TIMERS: [u8; 8] =
    [4, 4, 6, 6, 6, 4, 4, 0];

pub(super) const INTRO_PERIODIC_SWORD_AND_INTRO_FLASH_SPARKLE_CHARS: [u8; 7] =
    [0x28, 0x37, 0x27, 0x36, 0x27, 0x37, 0x28];

pub(super) const INTRO_PERIODIC_SWORD_AND_INTRO_FLASH_SPARKLE_CHARS_2: [u8; 8] =
    [0x26, 0x20, 0x24, 0x34, 0x25, 0x20, 0x35, 0x20];

pub(super) const INTRO_SPRITE_TYPE_B_0_X_LIMITS: [u8; 3] = [75, 95, 117];

pub(super) const INTRO_SPRITE_TYPE_B_0_Y_LIMITS: [u8; 3] = [88, 48, 88];

#[cfg(test)]
mod death_count_tests {
    use super::*;

    #[test]
    fn credits_sources_preserve_the_original_table_including_the_total_alias() {
        // Frozen pre-refactor indices. Index 15 is 0xf405 (total deaths),
        // beyond the fourteen palace counters; it must not become zero.
        let indices = [1, 0, 2, 3, 10, 6, 5, 8, 11, 9, 7, 12, 13, 15];
        for seed in [0, 1, 127, 255] {
            let ram: Vec<u8> = (0..0x20000).map(|i| (i * 37 + seed) as u8).collect();
            let progress = crate::game_state::SaveProgressState::load_from_ram(&ram);
            for (source, index) in CREDITS_DEATH_COUNT_ORDER.iter().zip(indices) {
                let address = 0xf3e7 + index * 2;
                assert_eq!(
                    source.count(&progress),
                    u16::from_le_bytes([ram[address], ram[address + 1]])
                );
            }
        }
    }
}
