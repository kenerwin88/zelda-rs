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
pub(super) const PRIEST_DRAW_FRAMES: [DrawMultipleData; 20] = [
    DrawMultipleData {
        x: 0,
        y: -8,
        char_flags: 0x0e20,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 0,
        char_flags: 0x0e26,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: -8,
        char_flags: 0x0e20,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 0,
        char_flags: 0x4e26,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: -8,
        char_flags: 0x0e0e,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 0,
        char_flags: 0x0e24,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: -8,
        char_flags: 0x0e0e,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 0,
        char_flags: 0x0e24,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: -8,
        char_flags: 0x0e22,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 0,
        char_flags: 0x0e28,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: -8,
        char_flags: 0x0e22,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 0,
        char_flags: 0x0e2a,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: -8,
        char_flags: 0x4e22,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 0,
        char_flags: 0x4e28,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: -8,
        char_flags: 0x4e22,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 0,
        char_flags: 0x4e2a,
        ext: 2,
    },
    DrawMultipleData {
        x: -7,
        y: 1,
        char_flags: 0x0e0a,
        ext: 2,
    },
    DrawMultipleData {
        x: 3,
        y: 3,
        char_flags: 0x0e0c,
        ext: 2,
    },
    DrawMultipleData {
        x: -7,
        y: 1,
        char_flags: 0x0e0a,
        ext: 2,
    },
    DrawMultipleData {
        x: 3,
        y: 3,
        char_flags: 0x0e0c,
        ext: 2,
    },
];

// sprite_main.c:13127.
pub(super) const UNCLE_DRAW_FRAMES: [DrawMultipleData; 48] = [
    dmd(0, -10, 0x0e00, 2),
    dmd(0, 0, 0x0c06, 2),
    dmd(0, -10, 0x0e00, 2),
    dmd(0, 0, 0x0c06, 2),
    dmd(0, -10, 0x0e00, 2),
    dmd(0, 0, 0x0c06, 2),
    dmd(0, -10, 0x0e02, 2),
    dmd(0, 0, 0x0c06, 2),
    dmd(0, -10, 0x0e02, 2),
    dmd(0, 0, 0x0c06, 2),
    dmd(0, -10, 0x0e02, 2),
    dmd(0, 0, 0x0c06, 2),
    dmd(-7, 2, 0x0d07, 2),
    dmd(-7, 2, 0x0d07, 2),
    dmd(10, 12, 0x8d05, 0),
    dmd(10, 4, 0x8d15, 0),
    dmd(0, -10, 0x0e00, 2),
    dmd(0, 0, 0x0c04, 2),
    dmd(-7, 1, 0x0d07, 2),
    dmd(-7, 1, 0x0d07, 2),
    dmd(10, 13, 0x8d05, 0),
    dmd(10, 5, 0x8d15, 0),
    dmd(0, -9, 0x0e00, 2),
    dmd(0, 1, 0x4c04, 2),
    dmd(-7, 8, 0x8d05, 0),
    dmd(1, 8, 0x8d06, 0),
    dmd(0, -10, 0x0e02, 2),
    dmd(-6, -1, 0x4d07, 2),
    dmd(0, 0, 0x0c23, 2),
    dmd(0, 0, 0x0c23, 2),
    dmd(-9, 7, 0x8d05, 0),
    dmd(-1, 7, 0x8d06, 0),
    dmd(0, -9, 0x0e02, 2),
    dmd(-6, 0, 0x4d07, 2),
    dmd(0, 1, 0x0c25, 2),
    dmd(0, 1, 0x0c25, 2),
    dmd(-10, -17, 0x0d07, 2),
    dmd(15, -12, 0x8d15, 0),
    dmd(15, -4, 0x8d05, 0),
    dmd(0, -28, 0x0e08, 2),
    dmd(-8, -19, 0x0c20, 2),
    dmd(8, -19, 0x4c20, 2),
    dmd(0, -28, 0x0e08, 2),
    dmd(0, -28, 0x0e08, 2),
    dmd(-8, -19, 0x0c20, 2),
    dmd(8, -19, 0x4c20, 2),
    dmd(-8, -19, 0x0c20, 2),
    dmd(8, -19, 0x4c20, 2),
];
pub(super) const UNCLE_DRAW_SWORD_DMA_INDEX: [u8; 8] = [8, 8, 0, 0, 6, 6, 0, 0];
pub(super) const UNCLE_DRAW_SHIELD_DMA_INDEX: [u8; 8] = [0, 0, 0, 0, 4, 4, 0, 0x8b];
pub(super) const UNCLE_ROM_DRAW_TABLE: u16 = 0xd203;
pub(super) const UNCLE_ROM_DRAW_DIRECTION_STRIDE: u16 = 12 * 8;
pub(super) const UNCLE_ROM_DRAW_GRAPHICS_STRIDE: u16 = 6 * 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum UncleDrawSource {
    PortedTable { start: usize },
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
pub(super) const THIEF_DRAW_FRAMES: [DrawMultipleData; 24] = [
    DrawMultipleData {
        x: 0,
        y: -6,
        char_flags: 0x0000,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 0,
        char_flags: 0x0006,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: -6,
        char_flags: 0x0000,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 0,
        char_flags: 0x4006,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: -6,
        char_flags: 0x0000,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 0,
        char_flags: 0x0020,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: -7,
        char_flags: 0x0004,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 0,
        char_flags: 0x0022,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: -7,
        char_flags: 0x0004,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 0,
        char_flags: 0x4022,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: -7,
        char_flags: 0x0004,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 0,
        char_flags: 0x0024,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: -8,
        char_flags: 0x0002,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 0,
        char_flags: 0x000a,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: -7,
        char_flags: 0x0002,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 0,
        char_flags: 0x000e,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: -7,
        char_flags: 0x0002,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 0,
        char_flags: 0x000a,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: -8,
        char_flags: 0x4002,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 0,
        char_flags: 0x400a,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: -7,
        char_flags: 0x4002,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 0,
        char_flags: 0x400e,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: -7,
        char_flags: 0x4002,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 0,
        char_flags: 0x400a,
        ext: 2,
    },
];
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
pub(super) const RETURNING_SMITHY_DRAW_FRAMES: [DrawMultipleData; 8] = [
    DrawMultipleData {
        x: 0,
        y: 0,
        char_flags: 0x4122,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 0,
        char_flags: 0x0122,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 0,
        char_flags: 0x4122,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 0,
        char_flags: 0x0122,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 0,
        char_flags: 0x0122,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 0,
        char_flags: 0x0122,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 0,
        char_flags: 0x4122,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 0,
        char_flags: 0x4122,
        ext: 2,
    },
];
pub(super) const RETURNING_SMITHY_DMA: [u8; 8] = [0xc0, 0xc0, 0xa0, 0xa0, 0x80, 0x60, 0x80, 0x60];

// Smithy_Main animation tables (sprite_main.c:10090..10091).
pub(super) const SMITHY_GFX: [u8; 8] = [0, 1, 2, 3, 3, 2, 1, 0];
pub(super) const SMITHY_FRAME_DURATIONS: [u8; 8] = [24, 4, 1, 16, 16, 5, 10, 16];
pub(super) const SMITHY_DRAW_FRAMES: [DrawMultipleData; 20] = [
    dmd(1, 0, 0x4040, 2),
    dmd(-11, -10, 0x4060, 2),
    dmd(-1, 0, 0x0040, 2),
    dmd(11, -10, 0x0060, 2),
    dmd(1, 0, 0x4040, 2),
    dmd(-3, -14, 0x4044, 2),
    dmd(-1, 0, 0x0040, 2),
    dmd(3, -14, 0x0044, 2),
    dmd(1, 0, 0x4042, 2),
    dmd(11, -10, 0x0060, 2),
    dmd(-1, 0, 0x0042, 2),
    dmd(-11, -10, 0x4060, 2),
    dmd(1, 0, 0x4042, 2),
    dmd(13, 2, 0x4062, 2),
    dmd(-1, 0, 0x0042, 2),
    dmd(-13, 2, 0x0062, 2),
    dmd(0, 0, 0x4064, 2),
    dmd(0, 0, 0x4062, 2),
    dmd(0, 0, 0x0064, 2),
    dmd(0, 0, 0x0064, 2),
];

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
                start: usize::from(direction) * 12 + usize::from(graphics) * 6,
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
pub(super) const KIKI_DRAW_FRAMES1: [DrawMultipleData; 32] = [
    dmd(0, -6, 0x0020, 2),
    dmd(0, 0, 0x0022, 2),
    dmd(0, -6, 0x0020, 2),
    dmd(0, 0, 0x4022, 2),
    dmd(0, -6, 0x0020, 2),
    dmd(0, 0, 0x0022, 2),
    dmd(0, -6, 0x0020, 2),
    dmd(0, 0, 0x4022, 2),
    dmd(-1, -6, 0x0020, 2),
    dmd(0, 0, 0x0022, 2),
    dmd(-1, -6, 0x0020, 2),
    dmd(0, 0, 0x0022, 2),
    dmd(1, -6, 0x4020, 2),
    dmd(0, 0, 0x4022, 2),
    dmd(1, -6, 0x4020, 2),
    dmd(0, 0, 0x4022, 2),
    dmd(0, -6, 0x01ce, 2),
    dmd(0, 0, 0x01ee, 2),
    dmd(0, -6, 0x01ce, 2),
    dmd(0, 0, 0x01ee, 2),
    dmd(0, -6, 0x41ce, 2),
    dmd(0, 0, 0x41ee, 2),
    dmd(0, -6, 0x41ce, 2),
    dmd(0, 0, 0x41ee, 2),
    dmd(-1, -6, 0x01ce, 2),
    dmd(0, 0, 0x01ec, 2),
    dmd(-1, -6, 0x41ce, 2),
    dmd(0, 0, 0x01ec, 2),
    dmd(1, -6, 0x41ce, 2),
    dmd(0, 0, 0x41ec, 2),
    dmd(1, -6, 0x01ce, 2),
    dmd(0, 0, 0x41ec, 2),
];
pub(super) const KIKI_DRAW_FRAMES2: [DrawMultipleData; 12] = [
    dmd(0, -6, 0x01ca, 0),
    dmd(8, -6, 0x41ca, 0),
    dmd(0, 2, 0x01da, 0),
    dmd(8, 2, 0x41da, 0),
    dmd(0, 10, 0x01cb, 0),
    dmd(8, 10, 0x41cb, 0),
    dmd(0, -6, 0x01db, 0),
    dmd(8, -6, 0x41db, 0),
    dmd(0, 2, 0x01cc, 0),
    dmd(8, 2, 0x41cc, 0),
    dmd(0, 10, 0x01dc, 0),
    dmd(8, 10, 0x41dd, 0),
];
pub(super) const KIKI_DMA: [u8; 32] = [
    0x20, 0xc0, 0x20, 0xc0, 0, 0xa0, 0, 0xa0, 0x40, 0x80, 0x40, 0x60, 0x40, 0x80, 0x40, 0x60, 0, 0,
    0xfa, 0xff, 0x20, 0, 0, 2, 0, 0, 0, 0, 0x22, 0, 0, 2,
];

