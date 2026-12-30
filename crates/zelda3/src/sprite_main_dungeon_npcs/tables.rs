//! Static tables and shared helpers for dungeon/town NPC handlers.

use super::*;

// hud.h:8.
pub(super) const HUD_ITEM_HAMMER: u8 = 12;
pub(super) const SPRITE_TYPE_UNCLE_AND_PRIEST: u8 = 0x73;

// sprite_main.c:13 — `kSpriteKeese_Tab2` (cosine wave used by Cucco_Calm).
pub(super) const CUCCO_CALM_CIRCLE_X_VELOCITIES: [i8; 16] = [
    0, 8, 11, 14, 16, 14, 11, 8, 0, -8, -11, -14, -16, -14, -11, -8,
];
// sprite_main.c:14 — `kSpriteKeese_Tab3` (sine wave; note the `-9` at index 13
// matches the original ROM's quirky entry).
pub(super) const CUCCO_CALM_CIRCLE_Y_VELOCITIES: [i8; 16] = [
    -16, -14, -11, -8, 0, 8, 11, 14, 16, 14, 11, 8, 0, -9, -11, -14,
];

// sprite_main.c:9445.
pub(super) const CHICKEN_AVENGER: [u8; 2] = [0, 0xff];

/// Replays the two chained 16-bit `ADC` sequences at ROM $06:a7ff-$06:a843.
///
/// `GetRandomNumber` returns with a meaningful carry. The intervening STA,
/// AND, branch, and loads preserve it, so the first coordinate addition must
/// consume that carry. Its 16-bit carry-out then feeds the other coordinate,
/// exactly as the low-byte/high-byte ADC pairs do in the ROM.
pub(super) fn cucco_avenger_spawn_coordinates(
    random: super::misc::RandomResult,
    bg2_h: u16,
    bg2_v: u16,
) -> (u16, u16) {
    fn adc_u8(value: u16, addend: u8, carry: bool) -> (u16, bool) {
        let sum = u32::from(value) + u32::from(addend) + u32::from(carry);
        (sum as u16, sum > u32::from(u16::MAX))
    }

    let t = random.value();
    if t & 2 != 0 {
        let (x, carry) = adc_u8(bg2_h, t, random.carry());
        let (y, _) = adc_u8(bg2_v, CHICKEN_AVENGER[(t & 1) as usize], carry);
        (x, y)
    } else {
        let (y, carry) = adc_u8(bg2_v, t, random.carry());
        let (x, _) = adc_u8(bg2_h, CHICKEN_AVENGER[(t & 1) as usize], carry);
        (x, y)
    }
}

// sprite.c:507.
pub(super) const ABSORPTION_SFX: [u8; 15] = [
    0xb, 0xa, 0xa, 0xa, 0xb, 0xb, 0xb, 0xb, 0xb, 0xb, 0xb, 0xb, 0x2f, 0x2f, 0xb,
];

// sprite_main.c:80.
sprite_frames! {
    pub(super) const PRIEST_DRAW_FRAMES: [[DrawMultipleData; 2]; 10] = PriestPose {
        BackA => [large_sprite(0, -8, 0x20).xor_palette(7), large_sprite(0, 0, 0x26).xor_palette(7)],
        Unknown1 => [
            large_sprite(0, -8, 0x20).xor_palette(7),
            large_sprite(0, 0, 0x26).xor_palette(7).flip_x(),
        ],
        FrontA => [large_sprite(0, -8, 0x0e).xor_palette(7), large_sprite(0, 0, 0x24).xor_palette(7)],
        Unknown3 => [large_sprite(0, -8, 0x0e).xor_palette(7), large_sprite(0, 0, 0x24).xor_palette(7)],
        SideA => [large_sprite(0, -8, 0x22).xor_palette(7), large_sprite(0, 0, 0x28).xor_palette(7)],
        Unknown5 => [large_sprite(0, -8, 0x22).xor_palette(7), large_sprite(0, 0, 0x2a).xor_palette(7)],
        Unknown6 => [
            large_sprite(0, -8, 0x22).xor_palette(7).flip_x(),
            large_sprite(0, 0, 0x28).xor_palette(7).flip_x(),
        ],
        Unknown7 => [
            large_sprite(0, -8, 0x22).xor_palette(7).flip_x(),
            large_sprite(0, 0, 0x2a).xor_palette(7).flip_x(),
        ],
        Unknown8 => [large_sprite(-7, 1, 0x0a).xor_palette(7), large_sprite(3, 3, 0x0c).xor_palette(7)],
        Unknown9 => [large_sprite(-7, 1, 0x0a).xor_palette(7), large_sprite(3, 3, 0x0c).xor_palette(7)],
    };
}

// sprite_main.c:13127.
sprite_frames! {
    pub(super) const UNCLE_DRAW_FRAMES: [[DrawMultipleData; 6]; 8] = UnclePose {
        @parts {
            let head_a = large_sprite(0, -10, 0x00).xor_palette(7);
            let body = large_sprite(0, 0, 0x06).xor_palette(6);
            let head_b = large_sprite(0, -10, 0x02).xor_palette(7);
            let left_gear = large_sprite(-7, 2, 0x07).toggle_bank().xor_palette(6);
            let raised_left_gear = large_sprite(-7, 1, 0x07).toggle_bank().xor_palette(6);
            let side_body = large_sprite(0, 0, 0x23).xor_palette(6);
            let side_step = large_sprite(0, 1, 0x25).xor_palette(6);
            let high_head = large_sprite(0, -28, 0x08).xor_palette(7);
            let high_left = large_sprite(-8, -19, 0x20).xor_palette(6);
            let high_right = large_sprite(8, -19, 0x20).xor_palette(6).flip_x();
        }
        Back => [head_a, body, head_a, body, head_a, body],
        Front => [head_b, body, head_b, body, head_b, body],
        ShieldA => [
            left_gear,
            left_gear,
            small_sprite(10, 12, 0x05).toggle_bank().xor_palette(6).flip_y(),
            small_sprite(10, 4, 0x15).toggle_bank().xor_palette(6).flip_y(),
            head_a,
            large_sprite(0, 0, 0x04).xor_palette(6),
        ],
        ShieldB => [
            raised_left_gear,
            raised_left_gear,
            small_sprite(10, 13, 0x05).toggle_bank().xor_palette(6).flip_y(),
            small_sprite(10, 5, 0x15).toggle_bank().xor_palette(6).flip_y(),
            large_sprite(0, -9, 0x00).xor_palette(7),
            large_sprite(0, 1, 0x04).xor_palette(6).flip_x(),
        ],
        SwordDown => [
            small_sprite(-7, 8, 0x05).toggle_bank().xor_palette(6).flip_y(),
            small_sprite(1, 8, 0x06).toggle_bank().xor_palette(6).flip_y(),
            head_b,
            large_sprite(-6, -1, 0x07).toggle_bank().xor_palette(6).flip_x(),
            side_body,
            side_body,
        ],
        SwordOut => [
            small_sprite(-9, 7, 0x05).toggle_bank().xor_palette(6).flip_y(),
            small_sprite(-1, 7, 0x06).toggle_bank().xor_palette(6).flip_y(),
            large_sprite(0, -9, 0x02).xor_palette(7),
            large_sprite(-6, 0, 0x07).toggle_bank().xor_palette(6).flip_x(),
            side_step,
            side_step,
        ],
        ShieldAndSword => [
            large_sprite(-10, -17, 0x07).toggle_bank().xor_palette(6),
            small_sprite(15, -12, 0x15).toggle_bank().xor_palette(6).flip_y(),
            small_sprite(15, -4, 0x05).toggle_bank().xor_palette(6).flip_y(),
            high_head,
            high_left,
            high_right,
        ],
        Seated => [high_head, high_head, high_left, high_right, high_left, high_right],
    };
}
pub(super) const UNCLE_DRAW_SWORD_DMA_INDEX: [u8; 8] = [8, 8, 0, 0, 6, 6, 0, 0];
pub(super) const UNCLE_DRAW_SHIELD_DMA_INDEX: [u8; 8] = [0, 0, 0, 0, 4, 4, 0, 0x8b];
pub(super) const UNCLE_ROM_DRAW_TABLE: u16 = 0xd203;
pub(super) const UNCLE_ROM_DRAW_DIRECTION_STRIDE: u16 = 12 * 8;
pub(super) const UNCLE_ROM_DRAW_GRAPHICS_STRIDE: u16 = 6 * 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum UncleDrawSource {
    PortedTable { frame: usize },
    WrappedWram { address: u16 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct UncleEquipmentDmaIndices {
    pub(super) sword: u8,
    pub(super) shield: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct UncleDrawPlan {
    pub(super) source: UncleDrawSource,
    pub(super) equipment: UncleEquipmentDmaIndices,
}

// sprite_main.c:17369..17371.
pub(super) const THIEF_GFX: [u8; 12] = [11, 8, 2, 5, 9, 6, 0, 3, 10, 7, 1, 4];
pub(super) const THIEF_SPAWN_ITEMS: [u8; 4] = [0xd9, 0xe1, 0xdc, 0xd9];
pub(super) const THIEF_SPAWN_XVEL: [i8; 6] = [0, 24, 24, 0, -24, -24];
sprite_frames! {
    pub(super) const THIEF_DRAW_FRAMES: [[DrawMultipleData; 2]; 12] = ThiefPose {
        FrontA => [large_sprite(0, -6, 0x00), large_sprite(0, 0, 0x06)],
        FrontB => [large_sprite(0, -6, 0x00), large_sprite(0, 0, 0x06).flip_x()],
        BackA => [large_sprite(0, -6, 0x00), large_sprite(0, 0, 0x20)],
        BackB => [large_sprite(0, -7, 0x04), large_sprite(0, 0, 0x22)],
        BackC => [large_sprite(0, -7, 0x04), large_sprite(0, 0, 0x22).flip_x()],
        BackD => [large_sprite(0, -7, 0x04), large_sprite(0, 0, 0x24)],
        LeftA => [large_sprite(0, -8, 0x02), large_sprite(0, 0, 0x0a)],
        LeftB => [large_sprite(0, -7, 0x02), large_sprite(0, 0, 0x0e)],
        LeftC => [large_sprite(0, -7, 0x02), large_sprite(0, 0, 0x0a)],
        RightA => [large_sprite(0, -8, 0x02).flip_x(), large_sprite(0, 0, 0x0a).flip_x()],
        RightB => [large_sprite(0, -7, 0x02).flip_x(), large_sprite(0, 0, 0x0e).flip_x()],
        RightC => [large_sprite(0, -7, 0x02).flip_x(), large_sprite(0, 0, 0x0a).flip_x()],
    };
}
pub(super) const THIEF_DRAW_CHAR: [u8; 4] = [2, 2, 0, 4];
pub(super) const THIEF_DRAW_FLAGS: [u8; 4] = [0x40, 0, 0, 0];

pub(super) const ZELDA_XVEL: [i8; 4] = [0, 0, -9, 9];
pub(super) const ZELDA_YVEL: [i8; 4] = [-9, 9, 0, 0];
pub(super) const ZELDA_ENTERING_SANCTUARY_DELAYS: [u8; 4] = [38, 26, 44, 1];
pub(super) const ZELDA_ENTERING_SANCTUARY_DIRECTIONS: [u8; 4] = [1, 3, 1, 2];
pub(super) const THIEF_SPAWN_YVEL: [i8; 6] = [-32, -16, 16, 32, 16, -16];

// Returning Smithy tables (sprite_main.c:9996..9999).
pub(super) const RETURNING_SMITHY_DELAY: [i8; 3] = [104, 12, 0];
pub(super) const RETURNING_SMITHY_DIR: [i8; 3] = [0, 2, -1];
pub(super) const RETURNING_SMITHY_XVEL: [i8; 4] = [0, 0, -13, 13];
pub(super) const RETURNING_SMITHY_YVEL: [i8; 4] = [-13, 13, 0, 0];
sprite_frames! {
    pub(super) const RETURNING_SMITHY_DRAW_FRAMES: [[DrawMultipleData; 1]; 8] = ReturningSmithyPose {
        BackA => [large_sprite(0, 0, 0x22).toggle_bank().flip_x()],
        BackB => [large_sprite(0, 0, 0x22).toggle_bank()],
        FrontA => [large_sprite(0, 0, 0x22).toggle_bank().flip_x()],
        Unknown3 => [large_sprite(0, 0, 0x22).toggle_bank()],
        LeftA => [large_sprite(0, 0, 0x22).toggle_bank()],
        LeftB => [large_sprite(0, 0, 0x22).toggle_bank()],
        Unknown6 => [large_sprite(0, 0, 0x22).toggle_bank().flip_x()],
        Unknown7 => [large_sprite(0, 0, 0x22).toggle_bank().flip_x()],
    };
}
pub(super) const RETURNING_SMITHY_DMA: [u8; 8] = [0xc0, 0xc0, 0xa0, 0xa0, 0x80, 0x60, 0x80, 0x60];

// Smithy_Main animation tables (sprite_main.c:10090..10091).
pub(super) const SMITHY_GFX: [u8; 8] = [0, 1, 2, 3, 3, 2, 1, 0];
pub(super) const SMITHY_FRAME_DURATIONS: [u8; 8] = [24, 4, 1, 16, 16, 5, 10, 16];
sprite_frames! {
    pub(super) const SMITHY_DRAW_FRAMES: [[DrawMultipleData; 2]; 10] = SmithyPose {
        HammerUpLeft => [large_sprite(1, 0, 0x40).flip_x(), large_sprite(-11, -10, 0x60).flip_x()],
        HammerDownLeft => [large_sprite(-1, 0, 0x40), large_sprite(11, -10, 0x60)],
        HammerVertical => [large_sprite(1, 0, 0x40).flip_x(), large_sprite(-3, -14, 0x44).flip_x()],
        HammerLow => [large_sprite(-1, 0, 0x40), large_sprite(3, -14, 0x44)],
        HammerSideLeft => [large_sprite(1, 0, 0x42).flip_x(), large_sprite(11, -10, 0x60)],
        HammerSideRight => [large_sprite(-1, 0, 0x42), large_sprite(-11, -10, 0x60).flip_x()],
        SeatedLeft => [large_sprite(1, 0, 0x42).flip_x(), large_sprite(13, 2, 0x62).flip_x()],
        SeatedRight => [large_sprite(-1, 0, 0x42), large_sprite(-13, 2, 0x62)],
        FrontA => [large_sprite(0, 0, 0x64).flip_x(), large_sprite(0, 0, 0x62).flip_x()],
        FrontB => [large_sprite(0, 0, 0x64), large_sprite(0, 0, 0x64)],
    };
}

// Smithy_Spark animation tables (sprite_main.c:10259..10260).
pub(super) const SMITHY_SPARK_GFX: [i8; 7] = [0, 1, 2, 1, 2, 1, -1];
pub(super) const SMITHY_SPARK_DELAY: [i8; 6] = [4, 1, 3, 2, 1, 1];

// UncleAndSage Y-offset (sprite_main.c:10888).
pub(super) const UNCLE_AND_SAGE_Y: [i16; 3] = [0, -9, 0];
// The ROM's walk-out tables have TWO entries, but Uncle_AtHouse ($85de3e)
// runs its step-advance block unconditionally — on the FINAL advance it reads
// one entry past each table. Those out-of-range ROM bytes are fixed data
// (Snes9x trace, PC $05decd/$05ded3: delay=0x02, direction=0xBD) and the
// direction 0xBD then indexes far past the velocity tables (PC $05deda/$05dee0
// observed xvel=0x90, yvel=0x0D). The third entries below ARE those ROM bytes,
// kept so WRAM stays byte-identical with the oracle (the stale slot residue is
// re-read when room 0x0104 reloads at ~frame 14661).
pub(super) const UNCLE_LEAVE_HOUSE_DELAYS: [u8; 3] = [64, 224, 2];
pub(super) const UNCLE_LEAVE_HOUSE_DIRECTIONS: [u8; 3] = [2, 1, 0xbd];
pub(super) const UNCLE_LEAVE_HOUSE_X_VELOCITIES: [i8; 4] = [0, 0, -12, 12];
pub(super) const UNCLE_LEAVE_HOUSE_Y_VELOCITIES: [i8; 4] = [-12, 12, 0, 0];
// ROM bytes at UNCLE_LEAVE_HOUSE_X/Y_VELOCITIES + 0xBD (the corrupt-direction
// lookup of the final step), observed via the instrumented Snes9x trace.
pub(super) const UNCLE_LEAVE_HOUSE_OOB_X_VELOCITY: i8 = 0x90u8 as i8;
pub(super) const UNCLE_LEAVE_HOUSE_OOB_Y_VELOCITY: i8 = 0x0d;
pub(super) const UNCLE_WRAPPED_DEPARTURE_EQUIPMENT_DMA: UncleEquipmentDmaIndices = UncleEquipmentDmaIndices {
    sword: 0,
    shield: 6,
};

pub(super) fn uncle_draw_plan(direction: u8, graphics: u8) -> Option<UncleDrawPlan> {
    if direction <= 3 {
        let equipment_index = usize::from(direction) * 2 + usize::from(graphics);
        return Some(UncleDrawPlan {
            source: UncleDrawSource::PortedTable {
                frame: equipment_index,
            },
            equipment: UncleEquipmentDmaIndices {
                sword: UNCLE_DRAW_SWORD_DMA_INDEX[equipment_index],
                shield: UNCLE_DRAW_SHIELD_DMA_INDEX[equipment_index],
            },
        });
    }
    if direction != UNCLE_LEAVE_HOUSE_DIRECTIONS[2] {
        return None;
    }
    let address = UNCLE_ROM_DRAW_TABLE
        .wrapping_add(u16::from(direction) * UNCLE_ROM_DRAW_DIRECTION_STRIDE)
        .wrapping_add(u16::from(graphics) * UNCLE_ROM_DRAW_GRAPHICS_STRIDE);
    (address < 0x2000).then_some(UncleDrawPlan {
        source: UncleDrawSource::WrappedWram { address },
        equipment: UNCLE_WRAPPED_DEPARTURE_EQUIPMENT_DMA,
    })
}

// CrystalMaiden_RunCutscene message table (sprite_main.c:23297).
pub(super) const CRYSTAL_MAIDEN_MSGS: [u16; 9] = [
    0x133, 0x132, 0x137, 0x134, 0x136, 0x132, 0x135, 0x138, 0x13c,
];

// Kiki_OfferEntranceService leave targets and per-state vectors
// (sprite_main.c:24470..24514).
pub(super) const KIKI_LEAVE_X: [u16; 3] = [0xf4f, 0xf70, 0xf5d];
pub(super) const KIKI_LEAVE_Y: [u16; 3] = [0x661, 0x64c, 0x624];
pub(super) const KIKI_ZVEL: [u8; 2] = [32, 28];
pub(super) const KIKI_LEAVE_Y_ACCELERATION_BY_TARGET: [i8; 3] = [2, 1, -1i8];
pub(super) const KIKI_FINAL_LEAVE_HOP_DELAYS: [u8; 2] = [82, 0];
pub(super) const KIKI_XVEL7: [i8; 4] = [0, 0, -9, 9];
pub(super) const KIKI_YVEL7: [i8; 4] = [-9, 9, 0, 0];
sprite_frames! {
    pub(super) const KIKI_DRAW_FRAMES1: [[DrawMultipleData; 2]; 16] = Kiki1Pose {
        @parts {
            let head = large_sprite(0, -6, 0x20);
            let body = large_sprite(0, 0, 0x22);
            let mirrored_body = large_sprite(0, 0, 0x22).flip_x();
            let left_head = large_sprite(-1, -6, 0x20);
            let right_head = large_sprite(1, -6, 0x20).flip_x();
            let alternate_head = large_sprite(0, -6, 0xce).toggle_bank();
            let alternate_body = large_sprite(0, 0, 0xee).toggle_bank();
            let mirrored_head = large_sprite(0, -6, 0xce).toggle_bank().flip_x();
            let mirrored_alternate_body = large_sprite(0, 0, 0xee).toggle_bank().flip_x();
            let lower_body = large_sprite(0, 0, 0xec).toggle_bank();
            let mirrored_lower_body = large_sprite(0, 0, 0xec).toggle_bank().flip_x();
            let step = [head, body];
            let mirrored_step = [head, mirrored_body];
            let lean_left = [left_head, body];
            let lean_right = [right_head, mirrored_body];
            let alternate = [alternate_head, alternate_body];
            let mirrored_alternate = [mirrored_head, mirrored_alternate_body];
        }
        Step => step,
        MirroredStep => mirrored_step,
        StepRepeat => step,
        MirroredStepRepeat => mirrored_step,
        LeanLeftA => lean_left,
        LeanLeftB => lean_left,
        LeanRightA => lean_right,
        LeanRightB => lean_right,
        AlternateA => alternate,
        AlternateB => alternate,
        MirroredAlternateA => mirrored_alternate,
        MirroredAlternateB => mirrored_alternate,
        SideA => [large_sprite(-1, -6, 0xce).toggle_bank(), lower_body],
        SideB => [large_sprite(-1, -6, 0xce).toggle_bank().flip_x(), lower_body],
        SideC => [large_sprite(1, -6, 0xce).toggle_bank().flip_x(), mirrored_lower_body],
        SideD => [large_sprite(1, -6, 0xce).toggle_bank(), mirrored_lower_body],
    };
}
sprite_frames! {
    pub(super) const KIKI_DRAW_FRAMES2: [[DrawMultipleData; 6]; 2] = Kiki2Pose {
        Front => [
            small_sprite(0, -6, 0xca).toggle_bank(),
            small_sprite(8, -6, 0xca).toggle_bank().flip_x(),
            small_sprite(0, 2, 0xda).toggle_bank(),
            small_sprite(8, 2, 0xda).toggle_bank().flip_x(),
            small_sprite(0, 10, 0xcb).toggle_bank(),
            small_sprite(8, 10, 0xcb).toggle_bank().flip_x(),
        ],
        Unknown1 => [
            small_sprite(0, -6, 0xdb).toggle_bank(),
            small_sprite(8, -6, 0xdb).toggle_bank().flip_x(),
            small_sprite(0, 2, 0xcc).toggle_bank(),
            small_sprite(8, 2, 0xcc).toggle_bank().flip_x(),
            small_sprite(0, 10, 0xdc).toggle_bank(),
            small_sprite(8, 10, 0xdd).toggle_bank().flip_x(),
        ],
    };
}
pub(super) const KIKI_DMA: [u8; 32] = [
    0x20, 0xc0, 0x20, 0xc0, 0, 0xa0, 0, 0xa0, 0x40, 0x80, 0x40, 0x60, 0x40, 0x80, 0x40, 0x60, 0, 0,
    0xfa, 0xff, 0x20, 0, 0, 2, 0, 0, 0, 0, 0x22, 0, 0, 2,
];

