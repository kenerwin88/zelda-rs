//! Shared Blind boss draw, movement, and projectile tables.

use super::sprite::{large_sprite, small_sprite, DrawMultipleData};

// Tables shared by Blind head drawing (from sprite_main.c lines 400-401).
pub(super) const BLIND_HEAD_DRAW_CHARS: [u8; 16] = [
    0x86, 0x86, 0x84, 0x82, 0x80, 0x82, 0x84, 0x86, 0x86, 0x86, 0x88, 0x8a, 0x8c, 0x8a, 0x88, 0x86,
];
pub(super) const BLIND_HEAD_DRAW_FLAGS: [u8; 16] = [
    0, 0, 0, 0, 0, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0, 0, 0, 0,
];

// kBlindPoof_Dmd from sprite_main.c:15819.
sprite_frames! {
    pub(super) const BLIND_POOF_DRAW_FRAMES: [&[DrawMultipleData]; 7] = BlindPoofPose {
        Puff => &[large_sprite(-16, -20, 0x86).toggle_bank().xor_palette(2)],
        Expand => &[
            large_sprite(-11, -28, 0x86).toggle_bank().xor_palette(2),
            large_sprite(-23, -26, 0x86).toggle_bank().xor_palette(2),
            large_sprite(-8, -17, 0x86).toggle_bank().xor_palette(2),
            large_sprite(-20, -13, 0x86).toggle_bank().xor_palette(2),
        ],
        ScatterA => &[
            large_sprite(-16, -37, 0x86).toggle_bank().xor_palette(2),
            large_sprite(-27, -31, 0x86).toggle_bank().xor_palette(2),
            large_sprite(-10, -28, 0x86).toggle_bank().xor_palette(2),
            large_sprite(-5, -28, 0x86).toggle_bank().xor_palette(2),
            large_sprite(-20, -27, 0x86).toggle_bank().xor_palette(2),
            large_sprite(-27, -17, 0x86).toggle_bank().xor_palette(2),
            large_sprite(-4, -17, 0x86).toggle_bank().xor_palette(2),
            large_sprite(-16, -13, 0x86).toggle_bank().xor_palette(2),
        ],
        ScatterB => &[
            large_sprite(-18, -37, 0x8a).toggle_bank().xor_palette(2).flip_x(),
            large_sprite(-5, -33, 0x8a).toggle_bank().xor_palette(2).flip_x(),
            large_sprite(-32, -32, 0x8a).toggle_bank().xor_palette(2),
            large_sprite(-23, -31, 0x8a).toggle_bank().xor_palette(2).flip_x(),
            large_sprite(-15, -24, 0x8a).toggle_bank().xor_palette(2).flip_x(),
            large_sprite(-23, -31, 0x8a).toggle_bank().xor_palette(2).flip_x(),
            large_sprite(-15, -24, 0x8a).toggle_bank().xor_palette(2).flip_x(),
            large_sprite(-29, -22, 0x8a).toggle_bank().xor_palette(2),
            large_sprite(-5, -22, 0x8a).toggle_bank().xor_palette(2),
            large_sprite(-16, -14, 0x8a).toggle_bank().xor_palette(2),
        ],
        DisperseA => &[
            large_sprite(-12, -32, 0x8a).toggle_bank().xor_palette(2).flip_x(),
            large_sprite(-26, -29, 0x8a).toggle_bank().xor_palette(2).flip_x(),
            large_sprite(-6, -22, 0x8a).toggle_bank().xor_palette(2).flip_x(),
            large_sprite(-19, -20, 0x8a).toggle_bank().xor_palette(2),
            large_sprite(-26, -29, 0x8a).toggle_bank().xor_palette(2).flip_x(),
            large_sprite(-6, -22, 0x8a).toggle_bank().xor_palette(2).flip_x(),
            large_sprite(-19, -20, 0x8a).toggle_bank().xor_palette(2),
        ],
        DisperseB => &[
            small_sprite(-17, -27, 0x9b).toggle_bank().xor_palette(2),
            small_sprite(-10, -26, 0x9b).toggle_bank().xor_palette(2),
            small_sprite(0, -22, 0x9b).toggle_bank().xor_palette(2).flip_x(),
            small_sprite(-19, -16, 0x9b).toggle_bank().xor_palette(2).flip_x(),
            small_sprite(-6, -12, 0x9b).toggle_bank().xor_palette(2),
        ],
        Reveal => &[
            large_sprite(0, 13, 0x20).toggle_bank().xor_palette(5),
            large_sprite(0, 23, 0x22).toggle_bank().xor_palette(5),
        ],
    };
}

// kBlind_Dmd from sprite_main.c:15863.
sprite_frames! {
    pub(super) const BLIND_DRAW_FRAMES: [[DrawMultipleData; 7]; 15] = BlindPose {
        @parts {
            let upper_left = large_sprite(-8, 7, 0x8e).xor_palette(6);
            let upper_right = large_sprite(8, 7, 0x8e).xor_palette(6).flip_x();
            let lower_left_a = large_sprite(-8, 23, 0xa0).xor_palette(6);
            let lower_right_c = large_sprite(8, 23, 0xa4).xor_palette(6).flip_x();
            let center = large_sprite(0, 0, 0x8c).xor_palette(5);
            let left_edge_a = large_sprite(-19, 3, 0xa6).xor_palette(5);
            let right_edge_a = large_sprite(19, 3, 0xa6).xor_palette(5).flip_x();
            let lower_left_b = large_sprite(-8, 23, 0xa2).xor_palette(6);
            let lower_right_a = large_sprite(8, 23, 0xa0).xor_palette(6).flip_x();
            let left_edge_b = large_sprite(-19, 3, 0xa8).xor_palette(5);
            let right_edge_b = large_sprite(19, 3, 0xa8).xor_palette(5).flip_x();
            let left_edge_c = large_sprite(-19, 3, 0xaa).xor_palette(5);
            let right_edge_c = large_sprite(19, 3, 0xaa).xor_palette(5).flip_x();
            let inset_left = large_sprite(-6, 7, 0x8e).xor_palette(6);
            let inset_right = large_sprite(6, 7, 0x8e).xor_palette(6).flip_x();
            let narrow_right = large_sprite(5, 7, 0x8e).xor_palette(6).flip_x();
            let alternate_center = large_sprite(0, 0, 0x80).xor_palette(5);
            let hem_left = large_sprite(-8, 23, 0xae).xor_palette(6);
            let hem_right = large_sprite(8, 23, 0xae).xor_palette(6).flip_x();
            let raised_hem_left = large_sprite(-8, 23, 0xac).xor_palette(6);
            let raised_hem_right = large_sprite(8, 23, 0xac).xor_palette(6).flip_x();
        }
        ArmsLowA => [upper_left, upper_right, lower_left_a, lower_right_c, center, left_edge_a, right_edge_a],
        ArmsHighA => [upper_left, upper_right, lower_left_b, lower_right_a, center, left_edge_b, right_edge_b],
        ArmsLowB => [
            upper_left,
            upper_right,
            large_sprite(-8, 23, 0xa4).xor_palette(6),
            large_sprite(8, 23, 0xa2).xor_palette(6).flip_x(),
            center,
            left_edge_c,
            right_edge_c,
        ],
        TurnLeft => [
            large_sprite(-15, 5, 0xa6).xor_palette(5),
            inset_left,
            inset_right,
            large_sprite(-6, 23, 0xa4).xor_palette(6),
            large_sprite(6, 23, 0xa0).xor_palette(6).flip_x(),
            large_sprite(0, 0, 0x8a).xor_palette(5),
            large_sprite(16, -1, 0xa6).xor_palette(5).flip_x(),
        ],
        TurnRight => [
            large_sprite(-11, 9, 0xa6).xor_palette(5),
            large_sprite(-4, 7, 0x8e).xor_palette(6),
            narrow_right,
            large_sprite(-4, 23, 0xa4).xor_palette(6),
            large_sprite(5, 23, 0xa0).xor_palette(6).flip_x(),
            large_sprite(0, 0, 0x88).xor_palette(5),
            large_sprite(10, -2, 0xa6).xor_palette(5).flip_x(),
        ],
        SideStep => [
            large_sprite(0, 0, 0x84).xor_palette(5),
            large_sprite(13, 8, 0xa6).xor_palette(5).flip_x(),
            large_sprite(-10, -2, 0xa6).xor_palette(5),
            large_sprite(-5, 7, 0x8e).xor_palette(6),
            narrow_right,
            large_sprite(-5, 23, 0xa0).xor_palette(6),
            large_sprite(5, 23, 0xa4).xor_palette(6).flip_x(),
        ],
        FrontStep => [
            large_sprite(0, 0, 0x82).xor_palette(5),
            large_sprite(18, 4, 0xa6).xor_palette(5).flip_x(),
            large_sprite(-15, -1, 0xa6).xor_palette(5),
            inset_left,
            inset_right,
            large_sprite(-6, 23, 0xa0).xor_palette(6),
            large_sprite(6, 23, 0xa4).xor_palette(6).flip_x(),
        ],
        BattleOpening => [
            alternate_center,
            left_edge_a,
            right_edge_a,
            upper_left,
            upper_right,
            lower_left_a,
            lower_right_c,
        ],
        ArmsHighB => [
            alternate_center,
            left_edge_b,
            right_edge_b,
            upper_left,
            upper_right,
            lower_left_b,
            lower_right_a,
        ],
        RetreatToWall => [
            alternate_center,
            left_edge_c,
            right_edge_c,
            upper_left,
            upper_right,
            lower_left_a,
            lower_right_c,
        ],
        RobeTall => [
            large_sprite(-8, 9, 0x8e).xor_palette(6),
            large_sprite(8, 9, 0x8e).xor_palette(6).flip_x(),
            hem_left,
            hem_right,
            hem_right,
            hem_right,
            large_sprite(0, 2, 0x8c).xor_palette(5),
        ],
        RobeWide => [
            large_sprite(-8, 16, 0x8e).xor_palette(6),
            large_sprite(8, 16, 0x8e).xor_palette(6).flip_x(),
            hem_left,
            hem_right,
            hem_right,
            hem_right,
            large_sprite(0, 9, 0x8c).xor_palette(5),
        ],
        RobeFolded => [
            hem_left,
            hem_right,
            hem_right,
            hem_right,
            hem_right,
            hem_right,
            large_sprite(0, 16, 0x8c).xor_palette(5),
        ],
        RobeFlat => [
            raised_hem_left,
            raised_hem_right,
            raised_hem_right,
            raised_hem_right,
            raised_hem_right,
            raised_hem_right,
            large_sprite(0, 20, 0x8c).xor_palette(5),
        ],
        BehindCurtain => [
            raised_hem_left,
            raised_hem_right,
            raised_hem_right,
            raised_hem_right,
            raised_hem_right,
            raised_hem_right,
            large_sprite(0, 23, 0x8c).xor_palette(5),
        ],
    };
}

pub(super) const BLIND_LASER_GRAPHICS_BY_HEAD_DIR: [u8; 16] =
    [7, 7, 8, 9, 10, 9, 8, 7, 7, 7, 8, 9, 10, 9, 8, 7];

pub(super) const BLIND_LASER_OAM_FLAGS_BY_HEAD_DIR: [u8; 16] = [
    0, 0, 0, 0, 0, 0x40, 0x40, 0x40, 0x40, 0x40, 0xc0, 0xc0, 0x80, 0x80, 0x80, 0x80,
];

pub(super) const BLIND_HEAD_X_POSITION_LIMITS: [u8; 2] = [0x98, 0x58];

pub(super) const BLIND_HEAD_Y_POSITION_LIMITS: [u8; 2] = [0xb0, 0x50];

pub(super) const BLIND_HEAD_Y_VELOCITY_LIMITS: [i8; 2] = [24, -24];

pub(super) const BLIND_HEAD_X_VELOCITY_LIMITS: [i8; 2] = [32, -32];

pub(super) const BLIND_DEFEAT_GRAPHICS_SEQUENCE: [u8; 7] = [20, 19, 18, 17, 16, 15, 15];

pub(super) const BLIND_OSCILLATION_Y_VELOCITY_TARGETS: [i8; 2] = [18, -18];

pub(super) const BLIND_OSCILLATION_X_VELOCITY_TARGETS: [i8; 2] = [24, -24];

pub(super) const BLIND_OSCILLATION_X_POSITION_TARGETS: [u8; 2] = [164, 76];

pub(super) const BLIND_SWITCH_WALL_Y_VELOCITY_TARGETS: [i8; 2] = [64, -64];

pub(super) const BLIND_SWITCH_WALL_Y_POSITION_TARGETS: [u8; 2] = [0x90, 0x50];

pub(super) const BLIND_WHIRL_AROUND_GRAPHICS_TARGETS: [u8; 2] = [0, 9];

pub(super) const BLIND_CURTAIN_POSES: [BlindPose; 4] = {
    use BlindPose::*;
    [BehindCurtain, RobeFlat, RobeFolded, RobeTall]
};

pub(super) const BLIND_REROBE_GRAPHICS: [u8; 5] = [10, 11, 12, 13, 14];

pub(super) const BLIND_ROBE_ANIMATION_GRAPHICS: [u8; 8] = [7, 8, 9, 8, 0, 1, 2, 1];

pub(super) const BLIND_FIREBALL_X_VELOCITIES_BY_HEAD_DIR: [i8; 16] = [
    -32, -28, -24, -16, 0, 16, 24, 28, 32, 28, 24, 16, 0, -16, -24, -28,
];

pub(super) const BLIND_FIREBALL_Y_VELOCITIES_BY_HEAD_DIR: [i8; 16] = [
    0, 16, 24, 28, 32, 28, 24, 16, 0, -16, -24, -28, -32, -28, -24, -16,
];

pub(super) const BLIND_HEAD_DIRECTION_BASES: [u8; 17] =
    [0, 1, 2, 3, 4, 3, 2, 1, 0, 15, 14, 13, 12, 13, 14, 15, 0];

pub(super) const BLIND_HEAD_FRAME_BY_DISTANCE: [u8; 8] = [0, 1, 1, 2, 2, 3, 3, 4];

pub(super) const BLIND_LASER_X_VELOCITIES_BY_HEAD_DIR: [i8; 16] =
    [-8, -8, -8, -4, 0, 4, 8, 8, 8, 8, 8, 4, 0, -4, -8, -8];

pub(super) const BLIND_LASER_Y_VELOCITIES_BY_HEAD_DIR: [i8; 16] =
    [0, 0, 4, 8, 8, 8, 4, 0, 0, 0, -4, -8, -8, -8, -4, 0];


pub(super) const BLIND_HEAD_OAM_OFFSETS_BY_GRAPHICS: [u8; 10] = [4, 4, 4, 5, 5, 0, 0, 0, 0, 0];
