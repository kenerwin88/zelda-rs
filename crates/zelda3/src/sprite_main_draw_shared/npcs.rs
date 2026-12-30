//! Villager, story character, fairy, and minigame NPC draw and behavior tables.

use crate::zelda_rtl::sprite::{large_sprite, small_sprite, DrawMultipleData};
// hud.h:9 — kHudItem_Flute.
pub(in crate::zelda_rtl::sprite_main_draw) const HUD_ITEM_FLUTE_DRAW: u8 = 13;
// hud.h:7 — kHudItem_Mushroom.
pub(in crate::zelda_rtl::sprite_main_draw) const HUD_ITEM_MUSHROOM_DRAW: u8 = 5;

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const FLUTE_BOY_DRAW_FRAMES: [[DrawMultipleData; 4]; 4] = FluteBoyPose {
        @parts {
            // In the grove (iter-474000), inherited slot 0 XOR 5 selects Green & Gold.
            let grove_palette_xor = 5;
            let instrument_or_sleeve = small_sprite(-1, -1, 0xbe).xor_palette(grove_palette_xor);
            let body = large_sprite(0, 0, 0xaa).xor_palette(grove_palette_xor);
            let head = large_sprite(0, -10, 0xa8).xor_palette(grove_palette_xor);
            let alternate_foot = small_sprite(0, 8, 0xbf).xor_palette(grove_palette_xor);

            // The repeated body keeps all four OAM slots in their original order.
            let resting = [instrument_or_sleeve, body, head, body];
            let tapping = [instrument_or_sleeve, alternate_foot, head, body];
        }
        Resting => resting,
        Tapping => tapping,
        RestingRepeat => resting,
        TappingRepeat => tapping,
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const FLUTE_AARDVARK_DRAW_FRAMES: [[DrawMultipleData; 2]; 4] = FluteAardvarkPose {
        Sitting => [large_sprite(0, -16, 0xe6).xor_palette(3), large_sprite(0, -8, 0xc8).xor_palette(3)],
        Flash => [large_sprite(0, -16, 0xe6).xor_palette(3), large_sprite(0, -8, 0xca).xor_palette(3)],
        SittingAlternate => [large_sprite(0, -16, 0xe8).xor_palette(3), large_sprite(0, -8, 0xca).xor_palette(3)],
        Stump => [large_sprite(0, -16, 0xcc), large_sprite(0, -8, 0xdc)],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const BUG_NET_KID_DRAW_FRAMES: [[DrawMultipleData; 6]; 3] = BugNetKidPose {
        InBed => [
            small_sprite(4, 0, 0x27),
            large_sprite(0, -5, 0x0e),
            large_sprite(-8, 6, 0x0a).xor_palette(2),
            large_sprite(8, 6, 0x0a).xor_palette(2).flip_x(),
            large_sprite(-8, 14, 0x0a).xor_palette(2).flip_y(),
            large_sprite(8, 14, 0x0a).xor_palette(2).flip_x().flip_y(),
        ],
        Unknown1 => [
            large_sprite(0, -5, 0x0e),
            large_sprite(0, -5, 0x0e),
            large_sprite(-8, 6, 0x0a).xor_palette(2),
            large_sprite(8, 6, 0x0a).xor_palette(2).flip_x(),
            large_sprite(-8, 14, 0x0a).xor_palette(2).flip_y(),
            large_sprite(8, 14, 0x0a).xor_palette(2).flip_x().flip_y(),
        ],
        Unknown2 => [
            large_sprite(0, -5, 0x2e),
            large_sprite(0, -5, 0x2e),
            large_sprite(-8, 7, 0x0a).xor_palette(2),
            large_sprite(8, 7, 0x0a).xor_palette(2).flip_x(),
            large_sprite(-8, 14, 0x0a).xor_palette(2).flip_y(),
            large_sprite(8, 14, 0x0a).xor_palette(2).flip_x().flip_y(),
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const BULLY_DRAW_FRAMES: [[DrawMultipleData; 2]; 4] = BullyPose {
        RightA => [
            large_sprite(0, -7, 0xe0).xor_palette(3).flip_x(),
            large_sprite(0, 0, 0xe2).xor_palette(3).flip_x(),
        ],
        RightB => [
            large_sprite(0, -7, 0xe0).xor_palette(3).flip_x(),
            large_sprite(0, 0, 0xc4).xor_palette(3).flip_x(),
        ],
        LeftA => [large_sprite(0, -7, 0xe0).xor_palette(3), large_sprite(0, 0, 0xe2).xor_palette(3)],
        LeftB => [large_sprite(0, -7, 0xe0).xor_palette(3), large_sprite(0, 0, 0xc4).xor_palette(3)],
    };
}

pub(in crate::zelda_rtl::sprite_main_draw) const RUNNING_MAN_RECOIL_X_VELOCITIES: [i8; 2] = [-24, 24];

pub(in crate::zelda_rtl::sprite_main_draw) const TALKING_TREE_EYE_BASE_X_OFFSETS: [i8; 2] = [9, -9];

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const LADY_DRAW_FRAMES: [[DrawMultipleData; 2]; 8] = LadyPose {
        BackA => [large_sprite(0, -8, 0xe0), large_sprite(0, 0, 0xe8)],
        BackB => [large_sprite(0, -7, 0xe0), large_sprite(0, 1, 0xe8).flip_x()],
        FrontA => [large_sprite(0, -8, 0xc0), large_sprite(0, 0, 0xc2)],
        FrontB => [large_sprite(0, -7, 0xc0), large_sprite(0, 1, 0xc2).flip_x()],
        LeftA => [large_sprite(0, -8, 0xe2), large_sprite(0, 0, 0xe4)],
        LeftB => [large_sprite(0, -7, 0xe2), large_sprite(0, 1, 0xe6)],
        RightA => [large_sprite(0, -8, 0xe2).flip_x(), large_sprite(0, 0, 0xe4).flip_x()],
        RightB => [large_sprite(0, -7, 0xe2).flip_x(), large_sprite(0, 1, 0xe6).flip_x()],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const YOUNG_SNITCH_LADY_DRAW_FRAMES: [[DrawMultipleData; 2]; 8] = YoungSnitchLadyPose {
        BackA => [large_sprite(0, -8, 0x26), large_sprite(0, 0, 0xe8)],
        BackB => [large_sprite(0, -7, 0x26), large_sprite(0, 1, 0xe8).flip_x()],
        FrontA => [large_sprite(0, -8, 0x24), large_sprite(0, 0, 0xc2)],
        FrontB => [large_sprite(0, -7, 0x24), large_sprite(0, 1, 0xc2).flip_x()],
        LeftA => [large_sprite(0, -8, 0x28), large_sprite(0, 0, 0xe4)],
        LeftB => [large_sprite(0, -7, 0x28), large_sprite(0, 1, 0xe6)],
        RightA => [large_sprite(0, -8, 0x28).flip_x(), large_sprite(0, 0, 0xe4).flip_x()],
        RightB => [large_sprite(0, -7, 0x28).flip_x(), large_sprite(0, 1, 0xe6).flip_x()],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const HOBO_DRAW_FRAMES: [[DrawMultipleData; 4]; 3] = HoboPose {
        Sleeping => [
            large_sprite(-5, 3, 0xa6),
            large_sprite(3, 3, 0xa7),
            large_sprite(-5, 3, 0xa6),
            large_sprite(3, 3, 0xa7),
        ],
        Awake => [
            small_sprite(-5, 3, 0xab),
            large_sprite(3, 3, 0xa7),
            large_sprite(-5, 3, 0xa6),
            large_sprite(3, 3, 0xa7),
        ],
        WithBottle => [
            large_sprite(5, -11, 0x8a),
            small_sprite(-5, 3, 0xab),
            large_sprite(3, 3, 0x88),
            large_sprite(-5, 3, 0xa6),
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const RUNNING_MAN_DRAW_FRAMES: [[DrawMultipleData; 2]; 8] = RunningManPose {
        Unknown0 => [large_sprite(0, -8, 0x2c), large_sprite(0, 0, 0xee).xor_palette(4)],
        Unknown1 => [large_sprite(0, -7, 0x2c), large_sprite(0, 1, 0xee).xor_palette(4).flip_x()],
        FrontA => [large_sprite(0, -8, 0x2a), large_sprite(0, 0, 0xca).xor_palette(4)],
        FrontB => [large_sprite(0, -7, 0x2a), large_sprite(0, 1, 0xca).xor_palette(4).flip_x()],
        LeftA => [large_sprite(0, -8, 0x2e), large_sprite(0, 0, 0xcc).xor_palette(4)],
        LeftB => [large_sprite(0, -7, 0x2e), large_sprite(0, 1, 0xce).xor_palette(4)],
        RightA => [large_sprite(0, -8, 0x2e).flip_x(), large_sprite(0, 0, 0xcc).xor_palette(4).flip_x()],
        RightB => [large_sprite(0, -7, 0x2e).flip_x(), large_sprite(0, 1, 0xce).xor_palette(4).flip_x()],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const ELDER_DRAW_FRAMES: [[DrawMultipleData; 2]; 2] = ElderPose {
        ArmRaised => [large_sprite(0, -9, 0xa0), large_sprite(0, 0, 0xa2)],
        ArmLowered => [large_sprite(0, -8, 0xa0), large_sprite(0, 0, 0xa4).flip_x()],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const SHOPKEEPER_DRAW_FRAMES: [[DrawMultipleData; 2]; 2] = ShopkeeperPose {
        StandA => [large_sprite(0, -8, 0x00).xor_palette(6), large_sprite(0, 0, 0x10).xor_palette(6)],
        StandB => [
            large_sprite(0, -8, 0x00).xor_palette(6),
            large_sprite(0, 0, 0x10).xor_palette(6).flip_x(),
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const FLUTE_BOY_FATHER_DRAW_FRAMES: [[DrawMultipleData; 2]; 3] = FluteBoyFatherPose {
        SideA => [large_sprite(0, -7, 0x86), large_sprite(0, 0, 0x88)],
        SideB => [large_sprite(0, -6, 0x86), large_sprite(0, 0, 0x88)],
        FacingForward => [large_sprite(0, -8, 0x84), large_sprite(0, 0, 0x88)],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const FLUTE_BOY_OSTRICH_DRAW_FRAMES: [[DrawMultipleData; 4]; 4] = FluteBoyOstrichPose {
        Unknown0 => [
            large_sprite(-4, -8, 0x80),
            large_sprite(4, -8, 0x81),
            large_sprite(-4, 8, 0xa3),
            large_sprite(4, 8, 0xa4),
        ],
        Unknown1 => [
            large_sprite(-4, -8, 0x80),
            large_sprite(4, -8, 0x81),
            large_sprite(-4, 8, 0xa0),
            large_sprite(4, 8, 0xa1),
        ],
        Unknown2 => [
            large_sprite(-4, -8, 0x80),
            large_sprite(4, -8, 0x81),
            large_sprite(-4, 8, 0x83),
            large_sprite(4, 8, 0x84),
        ],
        Unknown3 => [
            large_sprite(-4, -7, 0x80),
            large_sprite(4, -7, 0x81),
            large_sprite(-4, 9, 0xa3),
            large_sprite(4, 9, 0xa4),
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const OLD_MOUNTAIN_MAN_DRAW_FRAMES_0: [[DrawMultipleData; 2]; 1] = OldMountainMan0Pose {
        Standing => [large_sprite(0, 0, 0xac), large_sprite(0, 8, 0xae)],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const OLD_MOUNTAIN_MAN_DRAW_FRAMES_1: [[DrawMultipleData; 2]; 8] = OldMountainMan1Pose {
        Unknown0 => [large_sprite(0, 0, 0x20).toggle_bank(), large_sprite(0, 8, 0x22).toggle_bank()],
        Unknown1 => [large_sprite(0, 1, 0x20).toggle_bank(), large_sprite(0, 9, 0x22).toggle_bank().flip_x()],
        Unknown2 => [large_sprite(0, 0, 0x20).toggle_bank(), large_sprite(0, 8, 0x22).toggle_bank()],
        Unknown3 => [large_sprite(0, 1, 0x20).toggle_bank(), large_sprite(0, 9, 0x22).toggle_bank().flip_x()],
        Unknown4 => [large_sprite(-2, 0, 0x20).toggle_bank(), large_sprite(0, 8, 0x22).toggle_bank()],
        Unknown5 => [large_sprite(-2, 1, 0x20).toggle_bank(), large_sprite(0, 9, 0x22).toggle_bank()],
        Unknown6 => [
            large_sprite(2, 0, 0x20).toggle_bank().flip_x(),
            large_sprite(0, 8, 0x22).toggle_bank().flip_x(),
        ],
        Unknown7 => [
            large_sprite(2, 1, 0x20).toggle_bank().flip_x(),
            large_sprite(0, 9, 0x22).toggle_bank().flip_x(),
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const INN_KEEPER_DRAW_FRAMES: [[DrawMultipleData; 2]; 1] = InnKeeperPose {
        Unknown0 => [large_sprite(0, -8, 0xc4), large_sprite(0, 0, 0xca)],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const ELDER_WIFE_DRAW_FRAMES: [[DrawMultipleData; 2]; 2] = ElderWifePose {
        StandA => [large_sprite(0, -5, 0x8e), large_sprite(0, 5, 0x28)],
        StandB => [large_sprite(0, -4, 0x8e), large_sprite(0, 5, 0x28).flip_x()],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const MIDDLE_AGED_MAN_DRAW_FRAMES: [[DrawMultipleData; 2]; 1] = MiddleAgedManPose {
        Standing => [large_sprite(0, -8, 0xea), large_sprite(0, 0, 0xec)],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const BLIND_HIDEOUT_GUY_DRAW_FRAMES: [[DrawMultipleData; 2]; 8] = BlindHideoutGuyPose {
        Unknown0 => [large_sprite(0, -8, 0x0c), large_sprite(0, 0, 0xca)],
        Unknown1 => [large_sprite(0, -8, 0x0c), large_sprite(0, 0, 0xca).flip_x()],
        Unknown2 => [large_sprite(0, -8, 0x0c), large_sprite(0, 0, 0xca)],
        Unknown3 => [large_sprite(0, -8, 0x0c), large_sprite(0, 0, 0xca).flip_x()],
        Unknown4 => [large_sprite(0, -8, 0x0e), large_sprite(0, 0, 0xca)],
        Unknown5 => [large_sprite(0, -8, 0x0e), large_sprite(0, 0, 0xca).flip_x()],
        Unknown6 => [large_sprite(0, -8, 0x0e).flip_x(), large_sprite(0, 0, 0xca)],
        Unknown7 => [large_sprite(0, -8, 0x0e).flip_x(), large_sprite(0, 0, 0xca).flip_x()],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const SWEEPING_LADY_DRAW_FRAMES: [[DrawMultipleData; 2]; 2] = SweepingLadyPose {
        SweepA => [large_sprite(0, -7, 0x8e), large_sprite(0, 5, 0x8a)],
        SweepB => [large_sprite(0, -8, 0x8e), large_sprite(0, 4, 0x8c)],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const FORTUNE_TELLER_DRAW_FRAMES: [[DrawMultipleData; 3]; 4] = FortuneTellerPose {
        Unknown0 => [
            large_sprite(0, -48, 0x0c),
            small_sprite(0, -32, 0x2c),
            small_sprite(8, -32, 0x2c).flip_x(),
        ],
        Unknown1 => [
            large_sprite(0, -48, 0x0a),
            small_sprite(0, -32, 0x2a),
            small_sprite(8, -32, 0x2a).flip_x(),
        ],
        Unknown2 => [
            large_sprite(-4, -40, 0x66),
            large_sprite(4, -40, 0x66).flip_x(),
            large_sprite(-4, -40, 0x66),
        ],
        Unknown3 => [
            large_sprite(-4, -40, 0x68),
            large_sprite(4, -40, 0x68).flip_x(),
            large_sprite(-4, -40, 0x68),
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const MAZE_GAME_GUY_DRAW_FRAMES: [[DrawMultipleData; 2]; 8] = MazeGameGuyPose {
        @parts {
            let head = large_sprite(0, -10, 0x00);
            let body = large_sprite(0, 0, 0x20);
            let right_head = large_sprite(0, -10, 0x02).flip_x();
            let left_head = large_sprite(0, -10, 0x02);
            let forward = [head, body];
            let right = [right_head, body];
            let left = [left_head, body];
        }
        ForwardA => forward,
        ForwardB => forward,
        ForwardC => forward,
        ForwardD => forward,
        RightA => right,
        RightB => right,
        LeftA => left,
        LeftB => left,
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const DRINKING_GUY_DRAW_FRAMES: [[DrawMultipleData; 3]; 2] = DrinkingGuyPose {
        DrinkA => [
            small_sprite(8, 2, 0xae),
            large_sprite(0, -9, 0x22).xor_palette(4),
            large_sprite(0, 0, 0x06),
        ],
        DrinkB => [
            small_sprite(7, 0, 0xaf),
            large_sprite(0, -9, 0x22).xor_palette(4),
            large_sprite(0, 0, 0x06),
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const TALKING_TREE_DRAW_FRAMES: [[DrawMultipleData; 4]; 3] = TalkingTreePose {
        MouthA => [
            small_sprite(1, -1, 0xe8),
            small_sprite(1, 7, 0xf8),
            small_sprite(7, -1, 0xe8).flip_x(),
            small_sprite(7, 7, 0xf8).flip_x(),
        ],
        MouthB => [
            small_sprite(0, -1, 0xe8),
            small_sprite(0, 7, 0xf8),
            small_sprite(8, -1, 0xe8).flip_x(),
            small_sprite(8, 7, 0xf8).flip_x(),
        ],
        MouthC => [
            small_sprite(0, 0, 0xe8),
            small_sprite(0, 7, 0xf8),
            small_sprite(8, 0, 0xe8).flip_x(),
            small_sprite(8, 7, 0xf8).flip_x(),
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const STORY_TELLER_1_DRAW_FRAMES: [[DrawMultipleData; 1]; 10] = StoryTeller1Pose {
        FrontA => [large_sprite(0, 0, 0x4a).xor_palette(5)],
        FrontB => [large_sprite(0, 0, 0x6e).xor_palette(5).flip_x()],
        GestureA => [large_sprite(0, 0, 0x24).xor_palette(5)],
        GestureB => [large_sprite(0, 0, 0x24).xor_palette(5).flip_x()],
        Unknown4 => [large_sprite(0, 0, 0x04).xor_palette(4)],
        Unknown5 => [large_sprite(0, 0, 0x04).xor_palette(4).flip_x()],
        BackA => [large_sprite(0, 0, 0x6a).xor_palette(5)],
        BackB => [large_sprite(0, 0, 0x6c).xor_palette(5)],
        ArmsRaisedA => [large_sprite(0, 0, 0x0e).xor_palette(5)],
        ArmsRaisedB => [large_sprite(0, 0, 0x2e).xor_palette(5)],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const SMITHY_FROG_DRAW_FRAMES: [[DrawMultipleData; 1]; 1] = SmithyFrogPose {
        Frog => [large_sprite(0, 0, 0xc8)],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const SMITHY_SPARK_DRAW_FRAMES: [[DrawMultipleData; 2]; 3] = SmithySparkPose {
        Flash => [
            large_sprite(0, 3, 0xaa).toggle_bank().flip_x(),
            large_sprite(0, -1, 0xaa).toggle_bank().flip_x(),
        ],
        Sparks => [small_sprite(-4, 0, 0x90).toggle_bank(), small_sprite(12, 0, 0x90).toggle_bank().flip_x()],
        Stars => [small_sprite(-5, -2, 0x91).toggle_bank(), small_sprite(13, -2, 0x91).toggle_bank()],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const QUARREL_BROS_DRAW_FRAMES: [[DrawMultipleData; 2]; 8] = QuarrelBrosPose {
        StandA => [large_sprite(0, -12, 0x04), large_sprite(0, 0, 0x0a)],
        StandB => [large_sprite(0, -11, 0x04), large_sprite(0, 1, 0x0a).flip_x()],
        StandC => [large_sprite(0, -12, 0x04), large_sprite(0, 0, 0x0a)],
        StandD => [large_sprite(0, -11, 0x04), large_sprite(0, 1, 0x0a).flip_x()],
        StandE => [large_sprite(0, -12, 0x08), large_sprite(0, 0, 0x0a)],
        StandF => [large_sprite(0, -11, 0x08), large_sprite(0, 1, 0x0a).flip_x()],
        StandG => [large_sprite(0, -12, 0x08).flip_x(), large_sprite(0, 0, 0x0a)],
        StandH => [large_sprite(0, -11, 0x08).flip_x(), large_sprite(0, 1, 0x0a).flip_x()],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const LUMBERJACKS_DRAW_FRAMES: [[DrawMultipleData; 11]; 3] = LumberjacksPose {
        SawLeft => [
            small_sprite(-23, 5, 0xbe).xor_palette(1),
            small_sprite(-15, 5, 0xbf).xor_palette(1),
            small_sprite(-7, 5, 0xbf).xor_palette(1),
            small_sprite(1, 5, 0xbf).xor_palette(1),
            small_sprite(9, 5, 0xbf).xor_palette(1),
            small_sprite(17, 5, 0xbf).xor_palette(1),
            small_sprite(25, 5, 0xbe).xor_palette(1).flip_x(),
            large_sprite(-32, -8, 0xa8).flip_x(),
            large_sprite(-32, 4, 0xa6).flip_x(),
            large_sprite(30, -8, 0xa8),
            large_sprite(31, 4, 0xa4),
        ],
        SawCenter => [
            small_sprite(-19, 5, 0xbe).xor_palette(1),
            small_sprite(-11, 5, 0xbf).xor_palette(1),
            small_sprite(-3, 5, 0xbf).xor_palette(1),
            small_sprite(5, 5, 0xbf).xor_palette(1),
            small_sprite(13, 5, 0xbf).xor_palette(1),
            small_sprite(21, 5, 0xbf).xor_palette(1),
            small_sprite(29, 5, 0xbe).xor_palette(1).flip_x(),
            large_sprite(-31, -8, 0xa8).flip_x(),
            large_sprite(-32, 4, 0xa4).flip_x(),
            large_sprite(31, -8, 0xa8),
            large_sprite(31, 4, 0xa6),
        ],
        SawRight => [
            small_sprite(-19, 5, 0xbe).xor_palette(1),
            small_sprite(-11, 5, 0xbf).xor_palette(1),
            small_sprite(-3, 5, 0xbf).xor_palette(1),
            small_sprite(5, 5, 0xbf).xor_palette(1),
            small_sprite(13, 5, 0xbf).xor_palette(1),
            small_sprite(21, 5, 0xbf).xor_palette(1),
            small_sprite(29, 5, 0xbe).xor_palette(1).flip_x(),
            large_sprite(-32, -8, 0x0e).flip_x(),
            large_sprite(-32, 4, 0xa4).flip_x(),
            large_sprite(32, -8, 0x0e),
            large_sprite(31, 4, 0xa6),
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const TROUGH_BOY_DRAW_FRAMES: [[DrawMultipleData; 2]; 4] = TroughBoyPose {
        FrontA => [large_sprite(0, -8, 0x82).xor_palette(4), large_sprite(0, 0, 0xaa).xor_palette(5)],
        FrontB => [large_sprite(0, -8, 0x82).xor_palette(4), large_sprite(0, 0, 0xaa).xor_palette(5)],
        SideA => [
            large_sprite(0, -8, 0x80).xor_palette(4).flip_x(),
            large_sprite(0, 0, 0xaa).xor_palette(5),
        ],
        SideB => [large_sprite(0, -8, 0x80).xor_palette(4), large_sprite(0, 0, 0xaa).xor_palette(5)],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const RETREAT_BAT_DRAW_FRAMES: [&[DrawMultipleData]; 20] = RetreatBatPose {
        @parts {
            let single_a: &[DrawMultipleData] = &[small_sprite(0, 0, 0x4b).xor_palette(2)];
            let single_b: &[DrawMultipleData] = &[small_sprite(5, -4, 0x5b).xor_palette(2)];
            let single_c: &[DrawMultipleData] = &[large_sprite(-2, -4, 0x64).xor_palette(2)];
            let single_d: &[DrawMultipleData] = &[large_sprite(-2, -4, 0x49).xor_palette(2)];
            let pair_a: &[DrawMultipleData] = &[
                large_sprite(-8, -9, 0x6c).xor_palette(2),
                large_sprite(8, -9, 0x6c).xor_palette(2).flip_x(),
            ];
            let pair_b: &[DrawMultipleData] = &[
                large_sprite(-8, -7, 0x4c).xor_palette(2),
                large_sprite(8, -7, 0x4c).xor_palette(2).flip_x(),
            ];
            let pair_c: &[DrawMultipleData] = &[
                large_sprite(-8, -8, 0x62).xor_palette(2),
                large_sprite(8, -8, 0x62).xor_palette(2).flip_x(),
            ];
            let spread: &[DrawMultipleData] = &[
                large_sprite(0, 0, 0x4e).xor_palette(2),
                large_sprite(16, 0, 0x4e).xor_palette(2).flip_x(),
                large_sprite(0, 16, 0x6e).xor_palette(2),
                large_sprite(16, 16, 0x6e).xor_palette(2).flip_x(),
            ];
        }
        SingleA => single_a,
        SingleARepeat => single_a,
        SingleB => single_b,
        SingleBRepeat => single_b,
        SingleC => single_c,
        SingleCRepeat => single_c,
        SingleD => single_d,
        SingleDRepeat => single_d,
        PairA => pair_a,
        PairARepeat => pair_a,
        PairB => pair_b,
        PairBRepeat => pair_b,
        WingsUpA => &[
            large_sprite(-8, -9, 0x44).xor_palette(2),
            large_sprite(8, -9, 0x44).xor_palette(2).flip_x(),
        ],
        PairC => pair_c,
        WingsUpB => &[
            large_sprite(-8, -7, 0x60).xor_palette(2),
            large_sprite(8, -7, 0x60).xor_palette(2).flip_x(),
        ],
        PairCRepeat => pair_c,
        SpreadA => spread,
        SpreadB => spread,
        SpreadC => spread,
        SpreadD => spread,
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const GANON_BAT_DRAW_FRAMES: [[DrawMultipleData; 2]; 3] = GanonBatPose {
        WingsUp => [
            large_sprite(-8, 0, 0x60).toggle_bank().xor_palette(2),
            large_sprite(8, 0, 0x60).toggle_bank().xor_palette(2).flip_x(),
        ],
        WingsLevel => [
            large_sprite(-8, 0, 0x62).toggle_bank().xor_palette(2),
            large_sprite(8, 0, 0x62).toggle_bank().xor_palette(2).flip_x(),
        ],
        WingsDown => [
            large_sprite(-8, 0, 0x44).toggle_bank().xor_palette(2),
            large_sprite(8, 0, 0x44).toggle_bank().xor_palette(2).flip_x(),
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const EVIL_BARRIER_DRAW_FRAMES: [[DrawMultipleData; 9]; 5] = EvilBarrierPose {
        @parts {
            let center_a = large_sprite(0, 0, 0xe8);
            let top_left_a = small_sprite(-29, 3, 0xca);
            let bottom_left_a = small_sprite(-29, 11, 0xda);
            let top_right_a = small_sprite(37, 3, 0xca).flip_x();
            let bottom_right_a = small_sprite(37, 11, 0xda).flip_x();
            let center_b = large_sprite(0, 0, 0xcc);
            let top_left_b = small_sprite(-29, 3, 0xcb);
            let bottom_left_b = small_sprite(-29, 11, 0xdb);
            let top_right_b = small_sprite(37, 3, 0xcb).flip_x();
            let bottom_right_b = small_sprite(37, 11, 0xdb).flip_x();
        }
        BeamA => [
            center_a,
            top_left_a,
            bottom_left_a,
            top_right_a,
            bottom_right_a,
            large_sprite(-24, -2, 0xe6),
            large_sprite(-8, -2, 0xe6),
            large_sprite(8, -2, 0xe6).flip_x(),
            large_sprite(24, -2, 0xe6).flip_x(),
        ],
        Flash => [
            center_b,
            top_left_b,
            bottom_left_b,
            top_right_b,
            bottom_right_b,
            center_b,
            center_b,
            center_b,
            center_b,
        ],
        BeamB => [
            center_b,
            top_left_b,
            bottom_left_b,
            top_right_b,
            bottom_right_b,
            large_sprite(-24, -2, 0xe6).flip_y(),
            large_sprite(-8, -2, 0xe6).flip_y(),
            large_sprite(8, -2, 0xe6).flip_x().flip_y(),
            large_sprite(24, -2, 0xe6).flip_x().flip_y(),
        ],
        Sparks => [
            center_a,
            top_left_a,
            bottom_left_a,
            top_right_a,
            bottom_right_a,
            center_a,
            center_a,
            center_a,
            center_a,
        ],
        Inactive => [
            top_left_b,
            bottom_left_b,
            top_right_b,
            bottom_right_b,
            bottom_right_b,
            bottom_right_b,
            bottom_right_b,
            bottom_right_b,
            bottom_right_b,
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const CHATTY_AGAHNIM_DRAW_FRAMES: [[DrawMultipleData; 4]; 4] = ChattyAgahnimPose {
        ArmsLow => [
            large_sprite(-8, -8, 0x82).toggle_bank().xor_palette(5),
            large_sprite(8, -8, 0x82).toggle_bank().xor_palette(5).flip_x(),
            large_sprite(-8, 8, 0xa2).toggle_bank().xor_palette(5),
            large_sprite(8, 8, 0xa2).toggle_bank().xor_palette(5).flip_x(),
        ],
        ArmsRaised => [
            large_sprite(-8, -8, 0x80).toggle_bank().xor_palette(5),
            large_sprite(8, -8, 0x80).toggle_bank().xor_palette(5).flip_x(),
            large_sprite(-8, 8, 0xa0).toggle_bank().xor_palette(5),
            large_sprite(8, 8, 0xa0).toggle_bank().xor_palette(5).flip_x(),
        ],
        ArmsOut => [
            large_sprite(-8, -8, 0x80).toggle_bank().xor_palette(5),
            large_sprite(8, -8, 0x82).toggle_bank().xor_palette(5).flip_x(),
            large_sprite(-8, 8, 0xa0).toggle_bank().xor_palette(5),
            large_sprite(8, 8, 0xa2).toggle_bank().xor_palette(5).flip_x(),
        ],
        ArmsIn => [
            large_sprite(-8, -8, 0x82).toggle_bank().xor_palette(5),
            large_sprite(8, -8, 0x80).toggle_bank().xor_palette(5).flip_x(),
            large_sprite(-8, 8, 0xa2).toggle_bank().xor_palette(5),
            large_sprite(8, 8, 0xa0).toggle_bank().xor_palette(5).flip_x(),
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const FAERIE_QUEEN_DRAW_FRAMES: [[DrawMultipleData; 10]; 2] = FaerieQueenPose {
        SilhouetteA => [
            large_sprite(0, 0, 0xe9),
            large_sprite(16, 0, 0xe9).flip_x(),
            large_sprite(0, 0, 0xe9),
            large_sprite(16, 0, 0xe9).flip_x(),
            large_sprite(0, 0, 0xe9),
            large_sprite(16, 0, 0xe9).flip_x(),
            large_sprite(0, 16, 0xeb),
            large_sprite(16, 16, 0xeb).flip_x(),
            large_sprite(0, 32, 0xed),
            large_sprite(16, 32, 0xed).flip_x(),
        ],
        SilhouetteB => [
            small_sprite(0, 0, 0xef),
            small_sprite(24, 0, 0xef).flip_x(),
            small_sprite(0, 8, 0xff),
            small_sprite(24, 8, 0xff).flip_x(),
            large_sprite(0, 0, 0xe9),
            large_sprite(16, 0, 0xe9).flip_x(),
            large_sprite(0, 16, 0xeb),
            large_sprite(16, 16, 0xeb).flip_x(),
            large_sprite(0, 32, 0xed),
            large_sprite(16, 32, 0xed).flip_x(),
        ],
    };
}

sprite_frames! {
    pub(in crate::zelda_rtl::sprite_main_draw) const CRYSTAL_MAIDEN_DRAW_FRAMES: [[DrawMultipleData; 2]; 8] = CrystalMaidenPose {
        Unknown0 => [large_sprite(1, -7, 0x20).toggle_bank(), large_sprite(1, 3, 0x22).toggle_bank()],
        BackB => [large_sprite(1, -7, 0x20).toggle_bank(), large_sprite(1, 3, 0x22).toggle_bank().flip_x()],
        FrontA => [large_sprite(1, -7, 0x20).toggle_bank(), large_sprite(1, 3, 0x22).toggle_bank()],
        FrontB => [large_sprite(1, -7, 0x20).toggle_bank(), large_sprite(1, 3, 0x22).toggle_bank().flip_x()],
        LeftA => [large_sprite(1, -7, 0x20).toggle_bank(), large_sprite(1, 3, 0x22).toggle_bank()],
        LeftB => [large_sprite(1, -7, 0x20).toggle_bank(), large_sprite(1, 3, 0x22).toggle_bank()],
        RightA => [
            large_sprite(1, -7, 0x20).toggle_bank().flip_x(),
            large_sprite(1, 3, 0x22).toggle_bank().flip_x(),
        ],
        RightB => [
            large_sprite(1, -7, 0x20).toggle_bank().flip_x(),
            large_sprite(1, 3, 0x22).toggle_bank().flip_x(),
        ],
    };
}

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_BAT_CRASH_X_POSITIONS: [u16; 4] = [0x07dc, 0x07f0, 0x0820, 0x0818];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_BAT_CRASH_Y_POSITIONS: [u16; 4] = [0x062e, 0x0636, 0x0630, 0x05e0];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_BAT_CRASH_DELAY: [u8; 5] = [4, 3, 4, 6, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const BAT_CRASH_SPAWN_DEBRIS_X_OFFSETS: [i8; 30] = [
    -8, 0, 8, 16, 24, 32, -8, 0, 8, 16, 24, 32, -8, 0, 8, 16, 24, 32, -8, 0, 8, 16, 24, 32, -8, 0,
    8, 16, 24, 32,
];

pub(in crate::zelda_rtl::sprite_main_draw) const BAT_CRASH_SPAWN_DEBRIS_Y_OFFSETS: [i8; 30] = [
    0x30, 0x30, 0x30, 0x30, 0x30, 0x30, 0x28, 0x28, 0x28, 0x28, 0x28, 0x28, 0x20, 0x20, 0x20, 0x20,
    0x20, 0x20, 0x18, 0x18, 0x18, 0x18, 0x18, 0x18, 0x10, 0x10, 0x10, 0x10, 0x10, 0x10,
];

pub(in crate::zelda_rtl::sprite_main_draw) const BAT_CRASH_SPAWN_DEBRIS_LOCAL_X_VELOCITIES: [i8; 30] = [
    -30, -25, -8, 8, 25, 30, -50, -45, -20, 20, 45, 50, -50, -35, -25, 25, 35, 50, -45, -50, -60,
    60, 50, 45, -30, -35, -40, 40, 35, 30,
];

pub(in crate::zelda_rtl::sprite_main_draw) const BAT_CRASH_SPAWN_DEBRIS_LOCAL_Y_VELOCITIES: [i8; 30] = [
    2, 5, 10, 10, 5, 2, 5, 20, 30, 30, 20, 5, 10, 30, 40, 40, 30, 10, -20, -40, -60, -60, -40, -20,
    -10, -20, -40, -40, -20, -10,
];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_OLD_SNITCH_LADY_XD: [i8; 2] = [-32, 32];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_OLD_SNITCH_LADY_LOCAL_X_VELOCITIES: [i8; 4] = [0, 0, -9, 9];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_OLD_SNITCH_LADY_LOCAL_Y_VELOCITIES: [i8; 4] = [-9, 9, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_HOBO_SMOKE_OAM_FLAGS: [u8; 4] = [0, 64, 128, 192];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_RUNNING_MAN_LOCAL_X_VELOCITIES: [i8; 4] = [0, 0, -54, 54];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_RUNNING_MAN_LOCAL_Y_VELOCITIES: [i8; 4] = [-54, 54, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_RUNNING_MAN_DIRECTIONS: [i8; 4] = [3, 1, 3, -1];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_RUNNING_MAN_A: [u8; 4] = [120, 24, 128, 3];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_RUNNING_MAN_PLAYER_STATE_RECOIL_WALL_LOCAL: u8 = 13;

pub(in crate::zelda_rtl::sprite_main_draw) const OLD_MOUNTAIN_MAN_DRAW_DMA: [u8; 16] = [
    0x20, 0xc0, 0x20, 0xc0, 0, 0xa0, 0, 0xa0, 0x40, 0x80, 0x40, 0x60, 0x40, 0x80, 0x40, 0x60,
];

pub(in crate::zelda_rtl::sprite_main_draw) const WITCH_DRAW_DATA_A: [(i8, i8, u8, u8); 16] = [
    (-3, 8, 0xae, 0x00),
    (-3, 16, 0xbe, 0x00),
    (-2, 8, 0xae, 0x00),
    (-2, 16, 0xbe, 0x00),
    (-1, 8, 0xaf, 0x00),
    (-1, 16, 0xbf, 0x00),
    (0, 9, 0xaf, 0x00),
    (0, 17, 0xbf, 0x00),
    (1, 10, 0xaf, 0x00),
    (1, 18, 0xbf, 0x00),
    (0, 11, 0xaf, 0x00),
    (0, 18, 0xbf, 0x00),
    (-1, 10, 0xae, 0x00),
    (-1, 18, 0xbe, 0x00),
    (-3, 9, 0xae, 0x00),
    (-3, 17, 0xbe, 0x00),
];

pub(in crate::zelda_rtl::sprite_main_draw) const WITCH_DRAW_DATA_B: [(i8, i8, u8, u8); 3] = [
    (0, -4, 0x80, 0x00),
    (-11, 15, 0x86, 0x04),
    (-3, 15, 0x86, 0x44),
];

pub(in crate::zelda_rtl::sprite_main_draw) const WITCH_DRAW_DATA_C: [(i8, i8, u8, u8); 2] =
    [(0, 4, 0x84, 0x00), (0, 4, 0x82, 0x00)];

pub(in crate::zelda_rtl::sprite_main_draw) const FORTUNE_TELLER_LIGHT_OR_DARK_WORLD_PRICES: [u8; 4] = [10, 15, 20, 30];

pub(in crate::zelda_rtl::sprite_main_draw) const FORTUNE_TELLER_PERFORM_PSEUDO_SCIENCE_READINGS: [u8; 16] = [
    0xea, 0xeb, 0xec, 0xed, 0xee, 0xef, 0xf0, 0xf1, 0xf6, 0xf7, 0xf8, 0xf9, 0xfa, 0xfb, 0xfc, 0xfd,
];

pub(in crate::zelda_rtl::sprite_main_draw) const TALKING_TREE_MOUTH_SECONDARY_GRAPHICS: [u8; 4] = [0, 2, 3, 1];
/// ROM $9D:F9B0: `kTalkingTree_Gfx2` followed by the state-2 code bytes. The
/// ROM computes Y = delay>>1 but then loads the table with X, the sprite
/// slot (`LDA $F9B0,X`), so slots 4..15 read the instruction stream that
/// follows the four-entry table (route host 440910: slot 12 reads $9D).
pub(in crate::zelda_rtl::sprite_main_draw) const TALKING_TREE_MOUTH_SECONDARY_GRAPHICS_BY_SLOT: [u8; 16] = [
    0x00, 0x02, 0x03, 0x01, 0xbd, 0xf0, 0x0d, 0x4a, 0xa8, 0xbd, 0xb0, 0xf9, 0x9d, 0xc0, 0x0d, 0xbd,
];

pub(in crate::zelda_rtl::sprite_main_draw) const TALKING_TREE_MOUTH_MSGS_2: [u16; 2] = [0x0082, 0x007d];

pub(in crate::zelda_rtl::sprite_main_draw) const TALKING_TREE_MOUTH_MSGS: [u16; 4] = [0x007e, 0x007f, 0x0080, 0x0081];

pub(in crate::zelda_rtl::sprite_main_draw) const TALKING_TREE_MOUTH_SCREENS: [u8; 4] = [0x58, 0x5d, 0x72, 0x6b];

pub(in crate::zelda_rtl::sprite_main_draw) const TALKING_TREE_MOUTH_LOCAL_GRAPHICS: [u8; 8] = [1, 2, 3, 1, 3, 1, 2, 3];

pub(in crate::zelda_rtl::sprite_main_draw) const TALKING_TREE_MOUTH_DELAY: [u8; 8] = [13, 13, 13, 11, 11, 6, 16, 8];

pub(in crate::zelda_rtl::sprite_main_draw) const TALKING_TREE_EYE_X_OFFSETS_1: [i8; 5] = [-2, -1, 0, 1, 2];

pub(in crate::zelda_rtl::sprite_main_draw) const TALKING_TREE_EYE_Y_OFFSETS_1: [i8; 5] = [-1, 0, 0, 0, -1];

pub(in crate::zelda_rtl::sprite_main_draw) const GERUDO_MAN_DRAW_X_OFFSETS: [i8; 18] =
    [4, 4, 4, 4, 4, 4, -8, 8, 8, -8, 8, 8, -16, 0, 16, -16, 0, 16];

pub(in crate::zelda_rtl::sprite_main_draw) const GERUDO_MAN_DRAW_Y_OFFSETS: [i8; 18] =
    [8, 8, 8, 8, 8, 8, 4, 4, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const GERUDO_MAN_DRAW_CHARS: [u8; 18] = [
    0xb8, 0xb8, 0xb8, 0xb8, 0xb8, 0xb8, 0xa6, 0xa6, 0xa6, 0xa6, 0xa6, 0xa6, 0xa4, 0xa2, 0xa0, 0xa0,
    0xa2, 0xa4,
];

pub(in crate::zelda_rtl::sprite_main_draw) const GERUDO_MAN_DRAW_FL: [u8; 18] = [
    0, 0, 0, 0x40, 0x40, 0x40, 0, 0x40, 0x40, 0, 0x40, 0x40, 0x40, 0x40, 0x40, 0, 0, 0,
];

pub(in crate::zelda_rtl::sprite_main_draw) const GERUDO_MAN_DRAW_BIG: [u8; 18] =
    [0, 0, 0, 0, 0, 0, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2];

pub(in crate::zelda_rtl::sprite_main_draw) const RECRUIT_DRAW_SOLDIER_CH: [u8; 4] = [0x42, 0x42, 0x40, 0x44];

pub(in crate::zelda_rtl::sprite_main_draw) const RECRUIT_DRAW_SOLDIER_FL: [u8; 4] = [0x40, 0, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const RECRUIT_DRAW_X_OFFSETS: [i16; 8] = [2, 2, -2, -2, 0, 0, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const RECRUIT_DRAW_CHARS: [u8; 8] = [0x8a, 0x8c, 0x8a, 0x8c, 0x86, 0x88, 0x8e, 0xa0];

pub(in crate::zelda_rtl::sprite_main_draw) const RECRUIT_DRAW_FL: [u8; 8] = [0x40, 0x40, 0, 0, 0, 0, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_LUMBERJACKS_MESSAGES: [u16; 4] = [0x012c, 0x012d, 0x012e, 0x012d];



pub(in crate::zelda_rtl::sprite_main_draw) const FAERIE_QUEEN_DRAW_X_OFFSETS: [u8; 24] = [
    0, 16, 0, 8, 16, 24, 0, 8, 16, 24, 0, 16, 0, 16, 0, 8, 16, 24, 0, 8, 16, 24, 0, 16,
];

pub(in crate::zelda_rtl::sprite_main_draw) const FAERIE_QUEEN_DRAW_Y_OFFSETS: [u8; 24] = [
    0, 0, 16, 16, 16, 16, 24, 24, 24, 24, 32, 32, 0, 0, 16, 16, 16, 16, 24, 24, 24, 24, 32, 32,
];

pub(in crate::zelda_rtl::sprite_main_draw) const FAERIE_QUEEN_DRAW_CHARS: [u8; 24] = [
    0xc7, 0xc7, 0xcf, 0xca, 0xca, 0xcf, 0xdf, 0xda, 0xda, 0xdf, 0xcb, 0xcb, 0xcd, 0xcd, 0xc9, 0xca,
    0xca, 0xc9, 0xd9, 0xda, 0xda, 0xd9, 0xcb, 0xcb,
];

pub(in crate::zelda_rtl::sprite_main_draw) const FAERIE_QUEEN_DRAW_FL: [u8; 24] = [
    0, 0x40, 0, 0, 0x40, 0x40, 0, 0, 0x40, 0x40, 0, 0x40, 0, 0x40, 0, 0, 0x40, 0x40, 0, 0, 0x40,
    0x40, 0, 0x40,
];

pub(in crate::zelda_rtl::sprite_main_draw) const FAERIE_QUEEN_DRAW_BIG: [u8; 24] = [
    2, 2, 0, 0, 0, 0, 0, 0, 0, 0, 2, 2, 2, 2, 0, 0, 0, 0, 0, 0, 0, 0, 2, 2,
];

pub(in crate::zelda_rtl::sprite_main_draw) const CRYSTAL_MAIDEN_DRAW_DMA: [u8; 16] = [
    0x20, 0xc0, 0x20, 0xc0, 0, 0xa0, 0, 0xa0, 0x40, 0x80, 0x40, 0x60, 0x40, 0x80, 0x40, 0x60,
];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_1_F_SICK_KID_LOCAL_GRAPHICS: [i8; 8] = [0, 1, 0, 1, 0, 1, 2, -1];

pub(in crate::zelda_rtl::sprite_main_draw) const SPRITE_1_F_SICK_KID_DELAY: [u8; 7] = [8, 12, 8, 12, 8, 96, 16];

pub(in crate::zelda_rtl::sprite_main_draw) const BAT_CRASH_DRAW_HARDCODED_GARBAGE_OAMS: [(i8, i8, u8, u8); 8] = [
    (104, -105, 0x57, 0x01),
    (120, -105, 0x57, 0x01),
    (-120, -105, 0x57, 0x01),
    (104, -89, 0x57, 0x01),
    (120, -89, 0x57, 0x01),
    (-120, -89, 0x57, 0x01),
    (101, -112, 0x57, 0x01),
    (-117, -112, 0x57, 0x01),
];

pub(in crate::zelda_rtl::sprite_main_draw) const ALTAR_ZELDA_DRAW_BODY_X_OFFS: [u8; 16] =
    [4, 4, 3, 3, 2, 2, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0];

pub(in crate::zelda_rtl::sprite_main_draw) const HOBO_WAKE_UP: [(HoboPose, u8); 7] = {
    use HoboPose::*;
    [
        (Sleeping, 6),
        (Awake, 2),
        (Sleeping, 6),
        (Awake, 6),
        (Sleeping, 2),
        (Awake, 100),
        (WithBottle, 30),
    ]
};
