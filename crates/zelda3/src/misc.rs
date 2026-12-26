// Methods ported from zelda3/src/misc.c and included inside ZeldaState.

use super::*;
use crate::game_state::{DungeonItem, EquipmentItem};

#[path = "item_awards.rs"]
mod item_awards;
pub(super) use item_awards::chest_item_alternate;

#[cfg(test)]
#[path = "item_award_tests.rs"]
mod item_award_tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RandomResult {
    value: u8,
    carry: bool,
}

impl RandomResult {
    pub(crate) const fn new(value: u8, carry: bool) -> Self {
        Self { value, carry }
    }

    pub(crate) const fn value(self) -> u8 {
        self.value
    }

    pub(crate) const fn carry(self) -> bool {
        self.carry
    }

    pub(crate) const fn masked_adc(self, mask: u8, operand: u8) -> u8 {
        (self.value & mask)
            .wrapping_add(operand)
            .wrapping_add(self.carry as u8)
    }
}

// Static lookup tables ported from misc.c.
const RECEIVE_ITEM_OAM_EXT_SIZES: [u8; 76] = [
    0, 0, 0, 0, 0, 2, 2, 0, 0, 0, 0, 0, 0, 2, 2, 2, 2, 2, 2, 0, 2, 0, 2, 2, 0, 2, 2, 2, 2, 2, 2, 2,
    2, 2, 2, 2, 0, 2, 2, 2, 2, 2, 0, 2, 2, 2, 2, 2, 2, 2, 2, 2, 0, 0, 0, 2, 2, 2, 2, 2, 2, 2, 2, 2,
    2, 2, 0, 0, 2, 0, 2, 2, 2, 0, 2, 2,
];
const RECEIVE_ITEM_DRAW_Y_OFFSETS: [i8; 76] = [
    -5, -5, -5, -5, -5, -4, -4, -5, -5, -4, -4, -4, -2, -4, -4, -4, -4, -4, -4, -4, -4, -4, -4, -4,
    -4, -4, -4, -4, -4, -4, -4, -4, -4, -4, -4, -5, -4, -4, -4, -4, -4, -4, -2, -4, -4, -4, -4, -4,
    -4, -4, -4, -4, -2, -2, -2, -4, -4, -4, -4, -4, -4, -4, -4, -4, -4, -4, -2, -2, -4, -2, -4, -4,
    -4, -5, -4, -4,
];
const RECEIVE_ITEM_PALETTE_BITS: [u8; 76] = [
    4, 4, 4, 4, 4, 0, 0, 4, 4, 4, 4, 4, 5, 0, 0, 0, 0, 0, 0, 4, 0, 4, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4, 4, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 4, 4, 0, 4, 0, 0, 0, 4, 0, 0,
];
const RECEIVE_ITEM_GRAPHICS: [u8; 76] = [
    6, 0x18, 0x18, 0x18, 0x2d, 0x20, 0x2e, 9, 9, 0x0a, 8, 5, 0x10, 0x0b, 0x2c, 0x1b, 0x1a, 0x1c,
    0x14, 0x19, 0x0c, 7, 0x1d, 0x2f, 7, 0x15, 0x12, 0x0d, 0x0d, 0x0e, 0x11, 0x17, 0x28, 0x27, 4, 4,
    0x0f, 0x16, 3, 0x13, 1, 0x1e, 0x10, 0, 0, 0, 0, 0, 0, 0x30, 0x22, 0x21, 0x24, 0x24, 0x24, 0x23,
    0x23, 0x23, 0x29, 0x2a, 0x2c, 0x2b, 3, 3, 0x34, 0x35, 0x31, 0x33, 2, 0x32, 0x36, 0x37, 0x2c, 6,
    0x0c, 0x38,
];
const LIT_TORCH_COLOR_PLUS_BY_COUNT: [u8; 4] = [31, 8, 4, 0];
pub(crate) fn native_item_receipt_table_byte(address: u32) -> Option<u8> {
    match address {
        0x09836c..=0x0983b7 => Some(RECEIVE_ITEM_DRAW_Y_OFFSETS[(address - 0x09836c) as usize] as u8),
        0x0983b8..=0x098403 => Some(RECEIVE_ITEM_PALETTE_BITS[(address - 0x0983b8) as usize]),
        0x098404..=0x09844f => Some(RECEIVE_ITEM_GRAPHICS[(address - 0x098404) as usize]),
        0x098450..=0x09849b => Some(RECEIVE_ITEM_OAM_EXT_SIZES[(address - 0x098450) as usize]),
        0x0dbb5b..=0x0dbb5d => Some([0, 0x80, 0x40][(address - 0x0dbb5b) as usize]),
        _ => None,
    }
}
const ITEM_RECEIPT_BOTTLED_ITEM_IDS: [u8; 7] = [0x16, 0x2b, 0x2c, 0x2d, 0x3d, 0x3c, 0x48];
const ITEM_RECEIPT_POTION_ITEM_IDS: [u8; 5] = [0x2e, 0x2f, 0x30, 0xff, 0x0e];


const ARBITRARY_SFX_PAN_BY_SCREEN_COLUMN: [u8; 8] = [0x80, 0x80, 0x80, 0, 0, 0x40, 0x40, 0x40];
const LINK_BODY_DMA_BASE_SOURCES: [u16; 303] = [
    0x8080, 0x8080, 0x8080, 0x8080, 0x8080, 0x8040, 0x8040, 0x8040, 0x8040, 0x8040, 0x8000, 0x8000,
    0x8000, 0x8000, 0x8000, 0x8000, 0x9440, 0x8080, 0x8080, 0x8080, 0x9400, 0x8040, 0x80c0, 0x80c0,
    0x8000, 0x8000, 0x8000, 0x8000, 0x8000, 0x8000, 0x8000, 0x8000, 0x8080, 0x8080, 0x8080, 0x8080,
    0x8080, 0x8040, 0x8040, 0x8040, 0x8040, 0x8040, 0x8000, 0xa8c0, 0xa900, 0x8000, 0xa8c0, 0xa900,
    0x9100, 0x8080, 0x8080, 0x90c0, 0x8040, 0x8000, 0x8000, 0x8000, 0x8000, 0x8000, 0x8000, 0x9a00,
    0x9140, 0x9180, 0x8000, 0x9500, 0x9480, 0x94c0, 0x94c0, 0x9ae0, 0x8080, 0x8080, 0x9a60, 0x80c0,
    0x80c0, 0x9aa0, 0x8000, 0x8000, 0x9aa0, 0x8000, 0x8000, 0x8080, 0x8080, 0x8100, 0x8100, 0x85c0,
    0x8000, 0x8000, 0x85c0, 0x8000, 0x8000, 0xadc0, 0xadc0, 0xadc0, 0xadc0, 0xadc0, 0xad40, 0xad40,
    0xad40, 0xad40, 0xad40, 0xad80, 0xad80, 0xad80, 0xad80, 0xad80, 0xad80, 0x8040, 0x9400, 0x8040,
    0x8000, 0x8080, 0x8080, 0x9440, 0x8000, 0x8000, 0x8000, 0x8000, 0x8080, 0x8040, 0x8040, 0x8000,
    0x8000, 0x8000, 0x8000, 0x8000, 0x8000, 0xc440, 0x8140, 0x8140, 0xca40, 0x8000, 0x8000, 0x8000,
    0x8000, 0x8000, 0x8000, 0x8040, 0x85c0, 0x8040, 0x85c0, 0x8100, 0x80c0, 0x91c0, 0x8080, 0x8080,
    0x8040, 0x8040, 0x8000, 0x8000, 0x8000, 0x8000, 0x8080, 0x8080, 0x9100, 0xa0c0, 0xa100, 0xa100,
    0xa1c0, 0xa400, 0xa440, 0xa1c0, 0xa400, 0xa440, 0x8080, 0xc480, 0x8080, 0x8040, 0x8040, 0xca80,
    0xca80, 0xca00, 0xc400, 0xca00, 0xc400, 0x81c0, 0x8080, 0x8080, 0x8080, 0x8080, 0x8080, 0x8080,
    0x8080, 0x8080, 0x8040, 0x8040, 0x8040, 0x8040, 0x8040, 0x8040, 0x8040, 0x8000, 0xa8c0, 0xa900,
    0x8000, 0x8000, 0xa8c0, 0xa900, 0x8000, 0xa8c0, 0xa900, 0x8000, 0x8000, 0xa8c0, 0xa900, 0x8040,
    0x8040, 0x8040, 0x8080, 0x8080, 0x8040, 0x8040, 0x8040, 0x8040, 0x8000, 0x8000, 0x8000, 0x8000,
    0xd080, 0x8080, 0x90c0, 0xd000, 0x9080, 0xd040, 0x9080, 0xd040, 0xd080, 0xd080, 0xd080, 0xd080,
    0xd080, 0xd000, 0xd000, 0xd000, 0xd000, 0xd000, 0xd040, 0xd040, 0xd040, 0xd040, 0xd040, 0xd040,
    0x8040, 0xd000, 0x85c0, 0x85c0, 0x85c0, 0xdc40, 0xdc40, 0xdc40, 0x85c0, 0x85c0, 0x85c0, 0xdc40,
    0xdc40, 0xdc40, 0xe1c0, 0xd000, 0x8000, 0xe400, 0xe400, 0xe440, 0x90c0, 0x90c0, 0xd000, 0x8000,
    0x8000, 0xd040, 0x8000, 0x8000, 0xd040, 0xe400, 0xe400, 0xe400, 0x9080, 0xa5c0, 0xac40, 0xe480,
    0x8180, 0x90c0, 0x80c0, 0xe180, 0xd000, 0xe4c0, 0xe4c0, 0xe840, 0xe840, 0xe840, 0xe540, 0xe540,
    0xe540, 0xe900, 0xe900, 0xe900, 0xe900, 0x8080, 0x8080, 0x8000, 0xa9c0, 0x8080, 0x8140, 0x91c0,
    0x8040, 0xa800, 0xa840,
];
const LINK_HEAD_DMA_BASE_SOURCES: [u16; 303] = [
    0x8840, 0x8800, 0x8580, 0x8800, 0x8580, 0x84c0, 0x8500, 0x8540, 0x8500, 0x8540, 0x8400, 0x8440,
    0x8480, 0x8400, 0x8440, 0x8480, 0x9640, 0x8c40, 0x8c80, 0xad00, 0x9600, 0x8980, 0x8c00, 0xacc0,
    0x8880, 0x88c0, 0x8900, 0x8940, 0x8880, 0x88c0, 0x8900, 0x8940, 0xb0c0, 0xb100, 0xb140, 0xb100,
    0xb140, 0xb000, 0xb040, 0xb080, 0xec80, 0xecc0, 0xb180, 0xd440, 0xb1c0, 0xb180, 0xd440, 0xb1c0,
    0x8c80, 0xad00, 0x95c0, 0x99c0, 0xb440, 0x9580, 0xb480, 0xb4c0, 0x9580, 0xb480, 0xb4c0, 0x9c20,
    0x8000, 0x8000, 0x8000, 0x9700, 0x9680, 0x96c0, 0x96c0, 0x9ce0, 0x8c80, 0xb540, 0x9c60, 0xb580,
    0x8c00, 0x9ca0, 0x8900, 0xb500, 0x9ca0, 0x8900, 0xb500, 0x8c40, 0xec40, 0x8c00, 0xec00, 0x8dc0,
    0x9540, 0x89c0, 0x8dc0, 0x9540, 0x89c0, 0xb940, 0xb980, 0xb9c0, 0xb980, 0xb9c0, 0xb5c0, 0xb800,
    0xb840, 0xb800, 0xb840, 0xb880, 0xb8c0, 0xb900, 0xb880, 0xb8c0, 0xb900, 0x8980, 0x9600, 0xbcc0,
    0x8400, 0xbc80, 0x8c40, 0x9640, 0xa040, 0xa080, 0xa000, 0xbc40, 0xbd40, 0x8500, 0xbd00, 0xbd80,
    0xbd80, 0x88c0, 0x8900, 0xe9c0, 0x8900, 0xc640, 0xc040, 0xc000, 0xcc40, 0x8940, 0x88c0, 0x8900,
    0xe9c0, 0x8900, 0x8940, 0x8d40, 0x8d80, 0x8d40, 0x8d80, 0xbd00, 0xb000, 0xb000, 0xa480, 0xa480,
    0xa480, 0xa480, 0xac00, 0xac00, 0xac00, 0xac00, 0xa140, 0xa180, 0xa180, 0xa4c0, 0xa4c0, 0xa500,
    0x9d40, 0x9d80, 0x9dc0, 0x9d40, 0x9d80, 0x9dc0, 0x8d00, 0xc680, 0xc180, 0xc140, 0x8c00, 0xcc80,
    0xcc80, 0xcc00, 0xc600, 0xcc00, 0xc600, 0xbd00, 0x8580, 0x8800, 0xc9c0, 0xccc0, 0xcdc0, 0xcd00,
    0xcd40, 0xcd80, 0x8500, 0x8540, 0xc940, 0xc980, 0x8540, 0xc940, 0xc980, 0x8440, 0x8480, 0xc1c0,
    0xc900, 0xc580, 0xc5c0, 0xc8c0, 0x8440, 0x8480, 0xc1c0, 0xc900, 0xc580, 0xc5c0, 0xc8c0, 0xbd00,
    0xacc0, 0xc040, 0xd540, 0xd580, 0xd4c0, 0xd500, 0xd4c0, 0xd500, 0xd440, 0xd480, 0xd440, 0xd480,
    0xd1c0, 0xd400, 0xd100, 0xd100, 0xd140, 0xd180, 0xd140, 0xd180, 0xb0c0, 0xb100, 0xb140, 0xb100,
    0xb140, 0xdd40, 0xdd80, 0xddc0, 0xdd80, 0xddc0, 0xdc80, 0xdcc0, 0xdd00, 0xdc80, 0xdcc0, 0xdd00,
    0xd100, 0xd100, 0xe000, 0xe040, 0xe080, 0xe0c0, 0xe100, 0xe140, 0xe000, 0xe040, 0xe080, 0xe0c0,
    0xe100, 0xe140, 0x8000, 0xd0c0, 0x8000, 0xb940, 0xb980, 0xb940, 0xdd40, 0xdd80, 0xdd40, 0xdc80,
    0xdcc0, 0xc0c0, 0xdc80, 0xdcc0, 0xc0c0, 0xb9c0, 0xb980, 0xb9c0, 0xa560, 0xa5a0, 0xac80, 0xed00,
    0x8000, 0x8cc0, 0xbd00, 0xe380, 0xbdc0, 0xe500, 0xe500, 0xe880, 0xe8c0, 0xe8c0, 0xe800, 0xe5c0,
    0xe5c0, 0xe940, 0xe980, 0xe940, 0xe980, 0xbd40, 0x8c80, 0xa080, 0x8000, 0xa980, 0xbd00, 0xbdc0,
    0xb400, 0xa880, 0xedc0,
];
const LINK_HAND_DMA_BASE_SOURCES: [u16; 27] = [
    0x9a40, 0x9e00, 0x9d20, 0x9f20, 0x9b20, 0xbc20, 0xbc20, 0xbe20, 0xbe20, 0xbe00, 0xbe00, 0xbe00,
    0xbe00, 0xa540, 0xa540, 0xa540, 0xa540, 0xbc00, 0xbc00, 0xbc00, 0xbc00, 0xa740, 0xa740, 0xa740,
    0xa740, 0xe780, 0xe780,
];
const LINK_SWORD_DMA_BASE_SOURCES: [u16; 8] = [
    0x9000, 0x9020, 0x9060, 0x91e0, 0x90a0, 0x90c0, 0x9100, 0x9140,
];
// The final shield word is also the first auxiliary-table word.
const LINK_SHIELD_DMA_BASE_SOURCES: [u16; 4] = [0x9300, 0x9340, 0x9380, 0x9480];
const LINK_AUX_DMA_BASE_SOURCES: [u16; 128] = [
    0x9480, 0x94c0, 0x94e0, 0x95c0, 0x9500, 0x9520, 0x9540, 0x9480, 0x9640, 0x9680, 0x96a0, 0x9780,
    0x96c0, 0x96e0, 0x9700, 0x9480, 0x9800, 0x9840, 0x98a0, 0x9480, 0x9480, 0x9480, 0x9480, 0x9480,
    0x9ac0, 0x9b00, 0x9480, 0x9480, 0x9480, 0x9480, 0x9480, 0x9480, 0x9bc0, 0x9c00, 0x9c40, 0x9c80,
    0x9cc0, 0x9d00, 0x9d40, 0x9480, 0x9f40, 0x9f80, 0x9fc0, 0x9fe0, 0xa000, 0x9480, 0x9480, 0x9480,
    0xa100, 0x9480, 0x9480, 0x9480, 0x9480, 0x9480, 0x9480, 0x9480, 0x9480, 0x9480, 0x9480, 0x9480,
    0x9480, 0x9480, 0x9480, 0x9480, 0x98c0, 0x9900, 0x99c0, 0x99e0, 0x9a00, 0x9a20, 0x9a40, 0x9a60,
    0x9480, 0x9480, 0x9480, 0x9480, 0x9480, 0x9480, 0x9480, 0x9480, 0x9a80, 0x9480, 0x9480, 0x9480,
    0x9480, 0x9480, 0x9480, 0x9480, 0x9480, 0x9480, 0x9480, 0x9480, 0x9480, 0x9480, 0x9480, 0x9480,
    0x9480, 0x9480, 0x9480, 0x9480, 0x9480, 0x9480, 0x9480, 0x9480, 0x9480, 0x9480, 0x9480, 0x9480,
    0x9480, 0x9480, 0x9480, 0x9480, 0x9480, 0x9480, 0x9480, 0x9480, 0x9480, 0x9480, 0x9480, 0x9480,
    0x9480, 0x9480, 0x9480, 0x9480, 0x9480, 0x9480, 0x9480, 0x9480,
];
const LINK_AUX_DMA_GROUP_OFFSETS: [u16; 16] = [
    0x00e0, 0x00e0, 0x0060, 0x0080, 0x01c0, 0x00e0, 0x0040, 0x0000, 0x0080, 0x0000, 0x0040, 0x0000,
    0x0000, 0x0000, 0x0000, 0x0000,
];
const LINK_PUSH_BLOCK_DMA_BASE_SOURCES: [u16; 4] = [0xa480, 0xa4c0, 0xa500, 0xa540];
const LINK_ANIMATED_TILE_DMA_COUNTDOWNS: [u16; 6] = [14, 4, 6, 16, 6, 8];
const LINK_ANIMATED_TILE_DMA_SOURCE_OFFSETS: [u16; 15] = [
    0, 0x20, 0x40, 0, 0x20, 0x40, 0, 0x40, 0x80, 0, 0x40, 0x80, 0xb340, 0xb400, 0xb4c0,
];

// Preserve the contiguous layout of native constant data. The source indexes
// these tables in bytes, including odd offsets and reads spanning fragments.
const LINK_DMA_TABLE_FRAGMENTS: &[(u16, &[u16])] = &[
    (0x8494, &LINK_PUSH_BLOCK_DMA_BASE_SOURCES),
    (0x849c, &LINK_SWORD_DMA_BASE_SOURCES),
    (0x84ac, &LINK_SHIELD_DMA_BASE_SOURCES),
    (0x84b2, &LINK_AUX_DMA_BASE_SOURCES),
    (0x85b2, &LINK_AUX_DMA_GROUP_OFFSETS),
    (0x85d2, &LINK_ANIMATED_TILE_DMA_COUNTDOWNS),
    (0x85de, &LINK_ANIMATED_TILE_DMA_SOURCE_OFFSETS),
    (0x9396, &LINK_BODY_DMA_BASE_SOURCES),
    (0x95f4, &LINK_HEAD_DMA_BASE_SOURCES),
    (0x9852, &LINK_HAND_DMA_BASE_SOURCES),
];

pub(crate) fn link_dma_data_byte(address: u32) -> Option<u8> {
    LINK_DMA_TABLE_FRAGMENTS.iter().find_map(|&(base, words)| {
        let offset = address.checked_sub(u32::from(base))? as usize;
        words.get(offset / 2).map(|word| word.to_le_bytes()[offset & 1])
    })
}

fn link_dma_table_word(base: u16, byte_index: u16) -> u16 {
    let address = u32::from(base) + u32::from(byte_index);
    let read = |addr| {
        link_dma_data_byte(addr).unwrap_or_else(|| {
            panic!("sprite DMA table {base:#06x} byte index {byte_index:#06x}: missing at {addr:#08x}")
        })
    };
    u16::from_le_bytes([read(address), read(address + 1)])
}

fn receive_item_tab1_misc(item: u8) -> u8 {
    RECEIVE_ITEM_OAM_EXT_SIZES
        .get(item as usize)
        .copied()
        .unwrap_or(0)
}

fn receive_item_tab2_misc(item: u8) -> i8 {
    RECEIVE_ITEM_DRAW_Y_OFFSETS
        .get(item as usize)
        .copied()
        .unwrap_or(0)
}

fn receive_item_tab3_misc(item: u8) -> u8 {
    RECEIVE_ITEM_PALETTE_BITS
        .get(item as usize)
        .copied()
        .unwrap_or(0)
}

pub(super) fn receive_item_gfx_misc(item: u8) -> u8 {
    RECEIVE_ITEM_GRAPHICS
        .get(item as usize)
        .copied()
        .unwrap_or(0)
}

impl ZeldaState {
    pub(super) fn get_random_number(&mut self) -> u8 {
        self.get_random_number_with_carry().value()
    }

    pub(super) fn get_random_number_with_carry(&mut self) -> RandomResult {
        let before = self.game_state.world.region.rng_seed();
        let value = before.wrapping_add(self.game_state.frame.frame_counter);
        let value = if value & 1 != 0 {
            value >> 1
        } else {
            (value >> 1) ^ 0xb8
        };
        self.set_rng_seed(value);
        RandomResult::new(value, false)
    }

    pub(super) fn module_reserved_12(&mut self) {
        // C Module_Unknown0 is an assert(0) main-module slot.
        panic!("module_reserved_12 reached");
    }

    pub(super) fn module_reserved_13(&mut self) {
        // C Module_Unknown1 is an assert(0) main-module slot.
        panic!("module_reserved_13 reached");
    }

    pub(super) fn sound_load_intro_song_bank(&mut self) {
        self.ram[..3].copy_from_slice(&[0x00, 0x80, 0x19]);
        self.select_song_bank_asset(0);
    }

    pub(super) fn load_overworld_songs(&mut self) {
        self.begin_song_bank_transfer(0);
    }

    pub(super) fn load_dungeon_songs(&mut self) {
        self.begin_song_bank_transfer(1);
    }

    pub(super) fn load_credits_songs(&mut self) {
        self.begin_song_bank_transfer(2);
    }

    fn begin_song_bank_transfer(&mut self, asset: usize) {
        let asset_stream = self
            .asset_raw(asset)
            .expect("runtime song bank asset must be loaded")
            .to_vec();
        let stream = self
            .assets
            .as_ref()
            .and_then(|assets| assets.asset_by_name(&format!("kSpcRuntimeUpload{asset}")))
            .map(<[u8]>::to_vec)
            .unwrap_or_else(|| asset_stream.clone());
        if !self.begin_runtime_song_bank_transfer(asset as u8, &stream) {
            self.load_song_bank(&asset_stream);
        }
    }

    pub(super) fn select_song_bank_asset(&mut self, asset: usize) {
        self.select_modern_sample_bank(asset as u8);
    }

    pub fn zelda_debug_song_bank_summary(&self, asset: usize) -> String {
        let Some(bank) = self.asset_raw(asset) else {
            return format!("song_bank[{asset}]=missing");
        };
        let mut ram = [0u8; 0x10000];
        let mut cursor = 0usize;
        let mut blocks = 0usize;
        let mut total_bytes = 0usize;
        let mut first_target = None;
        let mut min_target = 0xffffusize;
        let mut max_written = 0usize;
        while cursor + 4 <= bank.len() {
            let num_bytes = u16::from_le_bytes([bank[cursor], bank[cursor + 1]]) as usize;
            if num_bytes == 0 {
                cursor += 2;
                break;
            }
            let mut target = u16::from_le_bytes([bank[cursor + 2], bank[cursor + 3]]) as usize;
            cursor += 4;
            if cursor + num_bytes > bank.len() {
                return format!(
                    "song_bank[{asset}] malformed blocks={blocks} target={target:04x} len={num_bytes} remaining={}",
                    bank.len().saturating_sub(cursor)
                );
            }
            first_target.get_or_insert(target);
            min_target = min_target.min(target);
            for &byte in &bank[cursor..cursor + num_bytes] {
                ram[target & 0xffff] = byte;
                target = target.wrapping_add(1);
            }
            max_written = max_written.max(target.wrapping_sub(1) & 0xffff);
            cursor += num_bytes;
            blocks += 1;
            total_bytes += num_bytes;
        }
        let first_target = first_target.unwrap_or(0);
        let reset_vector = u16::from_le_bytes([ram[0xfffe], ram[0xffff]]);
        let code800 = &ram[0x800..0x808];
        let code878 = &ram[0x878..0x880];
        format!(
            "song_bank[{asset}] size={} blocks={blocks} total_bytes={total_bytes} first_target={first_target:04x} range={min_target:04x}-{max_written:04x} reset={reset_vector:04x} ram0800={code800:02x?} ram0878={code878:02x?} parse_end={cursor}",
            bank.len()
        )
    }

    fn kill_agahnim_load_music(&mut self) {
        self.clear_core_update_disable_flag();
        self.increment_overworld_map_state();
        self.increment_submodule();
        self.load_ow_music_if_needed();
    }

    fn kill_aghanim_init(&mut self) {
        self.set_music_control(8);
        self.set_edge_transition_direction_bits(8);
        self.initialize_mirror_hdma();
        self.set_overworld_map_state(0);
        self.palette_filter_initialize_white_filter();
        self.overworld_load_gfx_and_screen_size();
        self.increment_submodule();
        self.follower_link_state_mut().set_handler_state(20);
        self.set_bg1_x_offset(0);
        self.set_bg1_y_offset(0);
        self.game_state.dungeon.savegame_state
            .clear_savegame_state_bits();
        self.follower_link_state_mut().clear_movement_velocity();
        self.set_main_color_constant(0, 0x7fff);
        self.set_main_color_constant(32, 0x7fff);
        self.ancilla_terminate_select_interactives(0);
        self.link_reset_properties_a();
    }

    fn kill_aghanim_func2(&mut self) {
        self.set_hdma_enable_mask(192);
        self.mirror_warp_build_waving_hdma_table();
        self.increment_submodule();
        self.set_subsubmodule(0);
    }

    fn kill_aghanim_func3(&mut self) {
        self.mirror_warp_build_waving_hdma_table();
        if self.game_state.frame.subsubmodule != 0 {
            self.set_subsubmodule(0);
            self.increment_submodule();
        }
    }

    fn kill_aghanim_func4(&mut self) {
        self.mirror_warp_build_dewaving_hdma_table();
        if self.game_state.frame.subsubmodule != 0 {
            self.set_subsubmodule(0);
            self.increment_submodule();
        }
    }

    fn kill_aghanim_func5(&mut self) {
        self.hdma_retarget_channel7_window();
        for i in 0..240 {
            self.set_spotlight_hdma_table_dynamic_entry(i, 0xff00);
        }
        self.set_countdown(0);
        self.set_darkening_or_lightening_screen(0);
        self.game_state.messaging.dialogue_message_index.set_value(0x35);
        self.main_show_text_message();
        self.reload_previously_loaded_sheets();
        self.hud_rebuild_indoor();
        self.set_hdma_enable_mask(0x80);
        self.set_main_module(21);
        self.set_submodule(6);
        self.set_subsubmodule(24);
    }

    fn kill_aghanim_func6(&mut self) {
        self.decrement_subsubmodule();
        if self.game_state.frame.subsubmodule == 0 {
            self.increment_submodule();
            self.set_ambient_sound_effect(9);
        }
    }

    fn kill_aghanim_func7(&mut self) {
        self.render_text();
        if self.game_state.frame.submodule == 0 {
            self.set_overworld_map_state(0);
            self.set_ambient_sound_effect(5);
            if !self.game_state.inventory.items.has_moon_pearl() {
                self.game_state.messaging.dialogue_message_index.set_value(0x36);
                self.main_show_text_message();
                self.set_ambient_sound_effect(0);
                self.set_main_module(21);
                self.set_submodule(8);
            } else {
                self.set_submodule(9);
            }
        }
    }

    fn kill_aghanim_func8(&mut self) {
        self.render_text();
        if self.game_state.frame.submodule == 0 {
            self.set_subsubmodule(32);
            self.set_submodule(12);
        }
    }

    fn kill_aghanim_func12(&mut self) {
        self.decrement_subsubmodule();
        if self.game_state.frame.subsubmodule != 0 {
            return;
        }
        self.reset_ancilla_and_cutscene();
        self.overworld_set_song_list();
        self.set_overworld_event_bits(0x1b, 32);
        self.game_state.inventory.save_progress.set_palace_index_x2(255);
        self.set_submodule(0);
        self.set_overworld_map_state(0);
        self.clear_core_update_disable_flag();
        self.set_main_module(9);
        self.set_bg1_y_low(0);
        let music = if self.game_state.inventory.items.has_moon_pearl() {
            9
        } else {
            4
        };
        self.set_music_control(music);
        self.game_state.inventory.save_progress.set_map_icons_indicator(6);
    }

    pub(super) fn dungeon_light_torch(&mut self) {
        if !self.game_state.dungeon.torch.targets_torch() {
            self.dungeon_torch_mut().clear_target();
            return;
        }

        let r8 = if (self.game_state.world.location.dungeon_room() as u8) == 0 {
            0x80
        } else {
            0xc0
        };
        let i = self.game_state.dungeon.torch.attr_index()
            + ((self.game_state.dungeon.torch.torches_start_index() >> 1) as usize);
        // DUNG_OBJECT_POS_IN_OBJDATA (0x520) is owned by the dungeon object parser
        // (DungeonObjectTrackingState); read the live value from that sole owner
        // (matches the ROM reading $0520 directly) rather than a torch-held copy.
        let opos = self
            .game_state
            .dungeon
            .object_tracking
            .object_pos_in_objdata(i) as usize;
        let mut tilemap_pos = self
            .game_state
            .dungeon
            .object_tracking
            .object_tilemap_pos(i);
        if tilemap_pos & 0x8000 != 0 {
            return;
        }
        tilemap_pos |= 0x8000;
        self.game_state.dungeon.object_tracking
            .set_object_tilemap_pos(i, tilemap_pos);
        if r8 == 0 {
            self.dungeon_torch_mut()
                .set_torch_data_word_index(opos, tilemap_pos);
        }

        let x = tilemap_pos & 0x3fff;
        self.room_draw_adjust_torch_lighting_change(x, 0x0eca, x);
        let sfx = 42 | self.calculate_sfx_pan_arbitrary(((x & 0x7f) * 2) as u8);
        self.set_sound_effect_1(sfx);
        self.request_nmi_copy_packets();

        if self.game_state.dungeon.torch.wants_lights_out() != 0 {
            let lit = self.game_state.dungeon.torch.lit_torches();
            self.dungeon_torch_mut().increment_lit_torches();
            if lit < 3 {
                let color_plus = LIT_TORCH_COLOR_PLUS_BY_COUNT
                    [self.game_state.dungeon.torch.lit_torches() as usize];
                self.set_sub_screen_layers(0);
                self.set_overworld_fixed_color_adjustment(color_plus);
                self.set_submodule(10);
                self.set_subsubmodule(0);
            }
        }

        let torch_timer = self.game_state.dungeon.torch.attr_index();
        self.dungeon_torch_mut().set_timer(torch_timer, r8);
        self.dungeon_torch_mut().clear_target();
    }

    pub(super) fn room_draw_adjust_torch_lighting_change(&mut self, x: u16, y: u16, r8: u16) {
        let ptr = self.src_ptr(y);
        let x = (x >> 1) as usize;
        self.set_overworld_tile_attribute_word(x, ptr[0]);
        self.set_overworld_tile_attribute_word(x + 64, ptr[1]);
        self.set_overworld_tile_attribute_word(x + 1, ptr[2]);
        self.set_overworld_tile_attribute_word(x + 65, ptr[3]);
        // These writes hit the BG2 tilemap RAM directly (OVERWORLD_TILE_ATTR_BUFFER aliases
        // DUNG_BG2) but bypass the live dungeon bg2 cache. Mirror the 2x2 block back so the
        // frame-end bg2_tiles projection doesn't re-stamp the stale pre-change tiles (f309018).
        let dst = crate::game_state::constants::nmi::OVERWORLD_TILE_ATTR_BUFFER + x * 2;
        self.game_state
            .dungeon
            .room_tilemaps
            .mirror_decoded_map32_from_ram(&self.ram, dst);
        self.dungeon_prep_overlay_dma_next_prep(0, r8);
    }

    pub(super) fn dungeon_prep_overlay_dma_next_prep(&mut self, dst: usize, r8: u16) -> usize {
        // $01:B88E JSR $F764 (also door/torch callers): M16/X16.
        // $01:F764..F77B selects four rows and the horizontal/vertical header;
        // the shared $F77C body is a fallthrough, not another source call.


        let vertical = (r8 & 0x003f) >= 0x003a;

        let r6 = 0x0880 + u16::from(vertical);
        self.dungeon_prep_overlay_dma_body(dst, r8, r6, 4)
    }

    pub(super) fn dungeon_prep_overlay_dma_watergate(&mut self, dst: usize, r8: u16, r6: u16, loops: usize) -> usize {
        // $01:F396/$F650 JSR $F77C, M16/X16; callers supply row count/header.

        self.dungeon_prep_overlay_dma_body(dst, r8, r6, loops)
    }

    #[rustfmt::skip]
    fn dungeon_prep_overlay_dma_body(&mut self, dst: usize, r8: u16, r6: u16, loops: usize) -> usize {
        // $01:F77C..F7F0: address packing, four tile words per row,
        // actual orientation and row branches, shared STY/RTS exactly once.

        let mut dst = dst;
        let mut r8 = r8;
        for _row in 0..loops {

            let x = (r8 >> 1) as usize;
            self.set_overworld_tile_upload_word(dst, ((r8 & 0x40) << 4) | ((r8 & 0x303f) >> 1) | ((r8 & 0x0f80) >> 2));
            self.set_overworld_tile_upload_word(dst + 1, r6);
            let attr0 = self.overworld_tile_attribute_word(x);
            self.set_overworld_tile_upload_word(dst + 2, attr0);
            if r6 & 1 == 0 {

                for j in 1..=3 {
                    let attr = self.overworld_tile_attribute_word(x + j);
                    self.set_overworld_tile_upload_word(dst + 2 + j, attr);
                }
                r8 = r8.wrapping_add(128);
            } else {


                for (j, offset) in [64usize, 128, 192].into_iter().enumerate() {
                    let attr = self.overworld_tile_attribute_word(x + offset);
                    self.set_overworld_tile_upload_word(dst + 3 + j, attr);
                }
                r8 = r8.wrapping_add(2);
            }

            dst += 6;

        }

        self.terminate_overworld_tile_upload_words(dst);
        dst
    }

    fn src_ptr(&self, src: u16) -> [u16; 4] {
        let Some(data) = self.asset_raw(69) else {
            return [0; 4];
        };
        let offset = src as usize;
        [
            read_word_from_slice(data, offset),
            read_word_from_slice(data, offset + 2),
            read_word_from_slice(data, offset + 4),
            read_word_from_slice(data, offset + 6),
        ]
    }

    pub(super) fn module05_load_file(&mut self) {
        self.enable_force_blank();
        self.set_overworld_map_state(0);
        self.dungeon_environment_mut()
            .clear_somaria_block_bg_check_flag();
        self.follower_state_mut().clear_tagalong_shared_state_a();
        self.follower_state_mut().clear_draw_anim_frame();
        self.follower_state_mut().set_appearance_none_flag(0);
        self.follower_link_state_mut()
            .clear_player_pose_draw_counter();
        self.follower_link_state_mut()
            .clear_player_special_draw_flag();
        self.erase_tile_maps_normal();
        self.load_default_graphics();
        self.sprite_load_graphics_properties();
        self.init_load_default_tile_attr();
        self.decompress_sword_graphics();
        self.decompress_shield_graphics();
        self.link_initialize();
        self.load_follower_graphics();
        self.sprite_workspace_mut().set_graphics_subset(0, 70);
        self.sprite_workspace_mut().set_graphics_subset(1, 70);
        self.sprite_workspace_mut().set_graphics_subset(2, 70);
        self.sprite_workspace_mut().set_graphics_subset(3, 70);
        self.start_shared_message_timer(0x0200);
        self.set_vertical_irq_trigger(48);

        if self.game_state.inventory.save_progress.dark_world_state() != 0 {
            if self.game_state.world.location.is_indoors() {
                self.load_dungeon_room_rebuild_hud();
            } else {
                self.hud_search_for_equipped_item();
                self.hud_rebuild();
                self.hud_update_equipped_item();
                self.clear_game_over_check_flag();
                self.set_dungeon_room(32);
                self.set_main_module(8);
                self.set_submodule(0);
                self.set_subsubmodule(0);
                self.clear_restart_check_flag();
            }
        } else if self.game_state.display.mosaic_level != 0
            || (self.game_state.system_signals.game_over_check_flag() != 0
                && self.game_state.system_signals.restart_check_flag() == 0)
            || self.game_state.inventory.save_progress.progress_indicator() < 2
            || self
                .game_state
                .inventory
                .save_progress
                .which_starting_point()
                == 5
        {
            self.load_dungeon_room_rebuild_hud();
        } else {
            let message = if self.game_state.inventory.items.mirror() == 2 {
                0x0185
            } else {
                0x0184
            };
            self.game_state.messaging.dialogue_message_index.set_value(message);
            self.main_show_text_message();
            self.dungeon_load_palettes();
            self.set_screen_brightness(15);
            self.set_main_screen_layers(4);
            self.set_sub_screen_layers(0);
            self.set_main_module(27);
        }
    }

    pub(super) fn load_dungeon_room_rebuild_hud(&mut self) {
        self.clear_mosaic_level();
        self.set_mosaic_copy(7);
        self.hud_search_for_equipped_item();
        self.hud_rebuild();
        self.hud_update_equipped_item();
        self.module_pre_dungeon();
    }

    pub(super) fn load_pre_dungeon_keys(&mut self) {
        let d = self
            .game_state
            .inventory
            .save_progress
            .palace_index_x2_word();
        let keys = if d != 0x00ff {
            let index = if d == 2 { 0 } else { (d >> 1) as usize };
            self.game_state
                .inventory
                .dungeon_key_slots
                .keys_earned_slot(index)
        } else {
            0xff
        };
        self.game_state.inventory.player_resources.set_keys(keys);
    }

    pub(super) fn init_load_default_tile_attr(&mut self) {
        self.dungeon_room_parser_mut()
            .copy_default_tile_attrs_head(&DUNGEON_DEFAULT_ATTR[..0x140]);
        self.dungeon_room_parser_mut()
            .copy_default_tile_attrs_tail(&DUNGEON_DEFAULT_ATTR[0x140..0x180]);
    }

    pub(super) fn module13_boss_victory_pendant(&mut self) {
        match self.game_state.frame.submodule {
            0 => self.boss_victory_heal(),
            1 => self.dungeon_start_victory_spin(),
            2 => self.dungeon_run_victory_spin(),
            3 => self.dungeon_close_victory_spin(),
            4 => self.dungeon_prep_exit_with_spotlight(),
            5 => self.spotlight_configure_table_and_control_without_caller_interruption(),
            _ => {}
        }
        self.sprite_main();
        self.link_oam_main();
    }

    pub(super) fn boss_victory_heal(&mut self) {
        if !self.hud_refill_magic_power() {
            self.increment_overworld_map_state();
        }
        if !self.hud_refill_health() {
            self.increment_overworld_map_state();
        }
        if self.overworld_map_state() == 0 {
            self.follower_link_state_mut()
                .clear_button_mask_b_y_bits(0x40);
            self.dungeon_reset_torch_background_and_player_inner();
            self.follower_link_state_mut().set_facing(2);
            self.follower_link_state_mut().set_last_direction(2 << 1);
            self.increment_hud_update_flag();
            self.increment_submodule();
            self.set_subsubmodule(16);
            self.follower_link_state_mut().increment_immobilized_flag();
        }
        self.set_overworld_map_state(0);
        self.hud_refill_logic();
    }

    pub(super) fn dungeon_start_victory_spin(&mut self) {
        self.decrement_subsubmodule();
        if self.game_state.frame.subsubmodule != 0 {
            return;
        }
        self.follower_link_state_mut().clear_immobilized();
        self.follower_link_state_mut().set_facing(2);
        self.link_animate_victory_spin();
        self.ancilla_terminate_select_interactives(0);
        self.ancilla_add_victory_spin();
        self.increment_submodule();
    }

    pub(super) fn dungeon_run_victory_spin(&mut self) {
        self.link_main();
        if self.game_state.player.follower_link.handler_state() != 0 {
            return;
        }
        if self.game_state.inventory.items.sword_type().wrapping_add(1) & 0xfe != 0 {
            self.set_sound_effect_1(0x2c);
        }
        self.follower_link_state_mut().force_hold_sword_up();
        self.set_subsubmodule(32);
        self.increment_submodule();
    }

    pub(super) fn dungeon_close_victory_spin(&mut self) {
        if self.trace_frame_matches(241475) {
            eprintln!(
                "[VSPIN-NEW] ssm_before={}",
                self.game_state.frame.subsubmodule
            );
        }
        self.decrement_subsubmodule();
        if self.game_state.frame.subsubmodule != 0 {
            return;
        }
        self.increment_submodule();
        self.follower_link_state_mut().clear_movement_velocity();
        self.set_overworld_fixed_color_adjustment(0);
    }

    pub(super) fn module15_mirror_warp_from_aga(&mut self) {
        match self.game_state.frame.submodule {
            0 => self.kill_agahnim_load_music(),
            1 => self.kill_aghanim_init(),
            2 => self.kill_aghanim_func2(),
            3 => self.kill_aghanim_func3(),
            4 => self.kill_aghanim_func4(),
            5 => self.kill_aghanim_func5(),
            6 => self.kill_aghanim_func6(),
            7 => self.kill_aghanim_func7(),
            8 => self.kill_aghanim_func8(),
            9 => self.boss_victory_heal(),
            10 => self.dungeon_start_victory_spin(),
            11 => self.dungeon_run_victory_spin(),
            12 => self.kill_aghanim_func12(),
            _ => {}
        }
        if self.game_state.frame.submodule < 2 || self.game_state.frame.submodule >= 5 {
            self.sprite_main();
            self.link_oam_main();
        }
    }

    pub(super) fn module16_boss_victory_crystal(&mut self) {
        match self.game_state.frame.submodule {
            0 => self.boss_victory_heal(),
            1 => self.dungeon_start_victory_spin(),
            2 => self.dungeon_run_victory_spin(),
            3 => self.dungeon_close_victory_spin(),
            4 => self.module16_04_fade_and_end(),
            _ => {}
        }
        self.sprite_main();
        self.link_oam_main();
    }

    pub(super) fn module16_04_fade_and_end(&mut self) {
        self.decrement_screen_brightness();
        if self.game_state.display.screen_brightness != 0 {
            return;
        }
        self.set_bg1_x_offset(0);
        self.set_bg1_y_offset(0);
        self.follower_link_state_mut().set_y_velocity(0);
        self.follower_link_state_mut().clear_immobilized();
        self.palette_revert_translucency_swap();
        self.follower_link_state_mut().set_handler_state(0);
        {
            self.follower_link_state_mut().set_receive_item_index(0);
            self.follower_link_state_mut().clear_item_hold_pose();
            self.follower_link_state_mut()
                .clear_sprite_damage_disable_timer();
        }
        let saved_module = self.game_state.frame.saved_module_for_menu;
        self.set_main_module(saved_module);
        self.set_submodule(0);
        self.set_subsubmodule(0);
        self.open_spotlight_next2();
    }

    pub(super) fn triforce_room_link_approach_triforce(&mut self) {
        let y = self.game_state.player.follower_link.y() as u8;
        if y < 152 {
            self.follower_link_state_mut().clear_animation_step();
            self.follower_link_state_mut()
                .set_direction_and_last_direction(0);
            if self
                .follower_link_state_mut()
                .decrement_spin_attack_delay_timer()
                == 0
            {
                self.follower_link_state_mut().set_item_hold_pose(2);
                self.increment_subsubmodule();
            }
        } else {
            if y < 169 {
                self.follower_link_state_mut().set_speed_setting(0x14);
            }
            self.follower_link_state_mut()
                .set_direction_and_last_direction(8);
            self.follower_link_state_mut().set_facing(0);
            self.follower_link_state_mut()
                .set_spin_attack_delay_timer(64);
        }
    }

    pub(super) fn ancilla_add_item_receipt(&mut self, ain: u8, yin: u8, chest_pos: u16) {
        let Some(k) = self.ancilla_add_simple(ain, yin) else {
            return;
        };

        let item = self.game_state.player.follower_link.receive_item_index();
        self.follower_link_state_mut()
            .set_immobilized_flag(if item == 0x20 { 2 } else { 1 });
        self.grant_initial_item_award(item);

        let mut bottle_scan = true;
        if item == 0x1f {
            self.follower_link_state_mut().clear_bunny_body_state();
        } else if item == 0x4b || item == 0x1e {
            self.game_state.inventory.player_resources
                .add_ability_flags(if item == 0x4b { 4 } else { 2 });
        }

        if item == 0x1b || item == 0x1c {
            bottle_scan = false;
            self.palette_update_gloves_color();
        } else if matches!(item, 0x37..=0x39) {
            let bit = match item {
                0x37 => 4,
                0x38 => 1,
                _ => 2,
            };
            let value = self.game_state.inventory.player_resources.pendant_flags() | bit;
            self.game_state.inventory.player_resources.set_pendant_flags(value);
            if value & 7 == 7 {
                self.game_state.inventory.save_progress.set_map_icons_indicator(4);
            }
            self.increment_overworld_map_state();
        } else if item == 0x22 {
            bottle_scan = false;
            self.game_state.inventory.items
                .grant_equipment_if_empty(EquipmentItem::Armor, 1);
        } else if matches!(item, 0x25 | 0x32 | 0x33) {
            bottle_scan = false;
            let mask = 0x8000u16
                >> ((self.game_state.inventory.save_progress.palace_index_x2() >> 1) as u16);
            let reward = match item {
                0x25 => DungeonItem::Compass,
                0x32 => DungeonItem::BigKey,
                _ => DungeonItem::Map,
            };
            self.game_state.inventory.player_resources.grant_dungeon_item(reward, mask);
        } else if item == 0x3e {
            if self
                .game_state
                .player
                .follower_link
                .is_lifting_or_carrying()
            {
                self.follower_link_state_mut().set_picking_throw_state(2);
            }
        } else if item == 0x20 {
            self.increment_overworld_map_state();
            for i in (0..=4).rev() {
                if matches!(self.ancilla_slot_view(i).ancilla_type(), 7 | 0x2c) {
                    self.ancilla_slot_view_mut(i).clear();
                    self.follower_link_state_mut().clear_state_bits();
                    self.follower_link_state_mut().clear_picking_throw_state();
                }
            }
            if self.game_state.player.follower_link.is_cape_active() {
                bottle_scan = false;
                self.follower_link_state_mut().set_cape_transform_timer(32);
                self.follower_link_state_mut()
                    .clear_sprite_damage_disable_timer();
                self.follower_link_state_mut().clear_cape_mode();
                self.ancilla_add_cape_poof(0x23, 4);
                let sfx = 0x15 | self.link_calculate_sfx_pan();
                self.set_sound_effect_1(sfx);
            }
        } else if item == 0x29 {
            if self.game_state.inventory.items.mushroom() != 2 {
                bottle_scan = false;
                self.game_state.inventory.items
                    .grant_equipment(EquipmentItem::Mushroom, 1);
                self.hud_refresh_icon();
            }
        } else if item == 0x24
            || (self.game_state.player.follower_link.item_receipt_method() != 2
                && matches!(item, 0x27 | 0x28 | 0x31))
        {
            bottle_scan = false;
            let add = match item {
                0x28 => 3,
                0x31 => 10,
                _ => 1,
            };
            if item == 0x24 {
                let keys = self.game_state.inventory.player_resources.keys();
                self.game_state.inventory.player_resources
                    .set_keys(keys.saturating_add(add).min(99));
            } else {
                let filler = self.game_state.inventory.player_resources.bomb_filler();
                self.game_state.inventory.player_resources
                    .set_bomb_filler(filler.saturating_add(add).min(99));
            }
            self.hud_refresh_icon();
        } else if item == 0x17 {
            bottle_scan = false;
            self.game_state.inventory.player_resources.advance_heart_piece_count();
            let sfx = 0x2d | self.link_calculate_sfx_pan();
            self.set_sound_effect_2(sfx);
        } else if item == 1 {
            self.overworld_set_song_list();
        } else {
            bottle_scan = true;
        }
        if bottle_scan {
            self.item_receipt_give_bottled_item(item);
        }

        let mut gfx = receive_item_gfx_misc(item);
        if gfx == 0xff {
            gfx = 0;
        } else if gfx == 0x20 || gfx == 0x2d || gfx == 0x2e {
            self.decompress_shield_graphics();
            self.palette_load_shield();
        }
        self.decode_animated_sprite_tile_variable(gfx);
        if (gfx == 6 || gfx == 0x18) && item != 0 {
            self.decompress_sword_graphics();
            self.palette_load_sword();
        }

        {
            let mut receipt = self.ancilla_slot_view_mut(k);
            receipt.set_item_to_link(item);
            receipt.set_work_byte_1(0);
        }
        if item == 1 && self.game_state.player.follower_link.item_receipt_method() != 2 {
            self.ancilla_slot_view_mut(k).set_timer(160);
            self.set_submodule(43);
            self.set_countdown(0);
            self.ancilla_add_ms_cutscene(0x35, 4);
            self.ancilla_slot_view_mut(k).set_work_byte_3(2);
        } else {
            self.ancilla_slot_view_mut(k).set_work_byte_3(9);
        }

        let aux_timer = if matches!(item, 0x20 | 0x37 | 0x38 | 0x39) {
            0x68
        } else if item == 0x26 {
            0x02
        } else if self.game_state.player.follower_link.item_receipt_method() != 0 {
            0x38
        } else {
            0x60
        };

        let item_receipt_method = self.game_state.player.follower_link.item_receipt_method();
        {
            let mut receipt = self.ancilla_slot_view_mut(k);
            receipt.set_work_byte_4(5);
            receipt.set_step(item_receipt_method);
            receipt.set_aux_timer(aux_timer);
        }

        let (x, y) = if self.game_state.player.follower_link.item_receipt_method() == 1 {
            let y = ((chest_pos & 0x1f80) >> 4)
                .wrapping_add(self.game_state.dungeon.room_load.loading_bg_offset_v() & 0xff00)
                .wrapping_add(receive_item_tab2_misc(item) as i16 as u16);
            let x = ((chest_pos & 0x007e) << 2)
                .wrapping_add(self.game_state.dungeon.room_load.loading_bg_offset_h() & 0xff00)
                .wrapping_add(receive_item_tab3_misc(item) as u16);
            (x, y)
        } else {
            if self.ancilla_slot_view(k).step() == 0 && item == 1 {
                let sfx = self.link_calculate_sfx_pan() | 0x2c;
                self.set_sound_effect_1(sfx);
            } else if matches!(item, 0x20 | 0x37 | 0x38 | 0x39) {
                let music = self.link_calculate_sfx_pan() | 0x13;
                self.set_music_control(music);
            } else if item != 0x3e && item != 0x17 {
                let sfx = self.link_calculate_sfx_pan() | 0x0f;
                self.set_sound_effect_2(sfx);
            }

            let method = if self.game_state.player.follower_link.item_receipt_method() == 3 {
                0
            } else {
                self.game_state.player.follower_link.item_receipt_method()
            };

            let x_offset = if method != 0 {
                receive_item_tab3_misc(item) as u16
            } else if receive_item_tab1_misc(item) == 0 {
                10
            } else if item == 0x20 {
                0
            } else {
                6
            };
            let y_offset = if method != 0 {
                receive_item_tab2_misc(item) as i16
            } else {
                -14
            } + if method == 2 { -8 } else { 0 };
            (
                self.game_state
                    .player
                    .follower_link
                    .x()
                    .wrapping_add(x_offset),
                self.game_state
                    .player
                    .follower_link
                    .y()
                    .wrapping_add(y_offset as u16),
            )
        };

        self.ancilla_set_xy(k, x, y);
    }

    pub(super) fn item_receipt_give_bottled_item(&mut self, item: u8) {
        if let Some(j) = ITEM_RECEIPT_BOTTLED_ITEM_IDS
            .iter()
            .position(|&candidate| candidate == item)
        {
            if self
                .game_state.inventory.items
                .fill_first_empty_bottle_with(j as u8 + 2)
            {
                return;
            }
        }
        if let Some(j) = ITEM_RECEIPT_POTION_ITEM_IDS
            .iter()
            .position(|&candidate| candidate == item)
        {
            self.game_state.inventory.items
                .replace_first_empty_bottle_with(j as u8 + 3);
        }
    }

    pub(super) fn module17_save_and_quit(&mut self) {
        if self.game_state.frame.submodule == 0 {
            self.increment_submodule();
        }
        if self.game_state.frame.submodule == 1 {
            self.decrement_screen_brightness();
            if self.game_state.display.screen_brightness == 0 {
                self.set_mosaic_copy(15);
                self.set_subsubmodule(1);
                self.death_func15(false);
            }
        }
        self.sprite_main();
        self.link_oam_main();
    }

    pub(super) fn wall_master_send_player_to_last_entrance(&mut self) {
        self.save_dungeon_keys_misc();
        self.dungeon_flag_room_data_quadrants();
        self.sprite_disable_all();
        self.sprite_reset_all_no_disable();
        self.clear_restart_check_flag();
        self.set_main_module(17);
        self.set_submodule(0);
        self.clear_bg_vram_load_mode();
        self.reset_some_things_after_death(17);
    }

    pub(super) fn sprite_sfx_queue_sfx1_with_pan(&mut self, k: usize, a: u8) {
        if self
            .game_state
            .system_signals
            .ambient_sound_effect_is_clear()
        {
            let x = self.sprite_slot_view(k).x();
            let sfx = a | Self::calculate_sfx_pan_with_scroll(
                x,
                self.game_state.display.ppu_scroll_copy.bg2_h_copy2(),
            );
            self.set_ambient_sound_effect(sfx);
        }
    }

    /// ROM: `SaveDungeonKeys_misc`
    pub(super) fn save_dungeon_keys_misc(&mut self) {
        let idx = self.game_state.inventory.save_progress.palace_index_x2();
        if idx == 0xff {
            return;
        }
        let slot = if idx == 2 { 0 } else { (idx >> 1) as usize };
        let keys = self.game_state.inventory.player_resources.keys();
        self.game_state.inventory.dungeon_key_slots
            .set_keys_earned_slot(slot, keys);
    }

    pub(super) fn handle_item_tile_action_overworld(
        &mut self,
        x: u16,
        y: u16,
    ) -> crate::tile_definition::NativeTile {
        let attribute = if self.game_state.world.location.is_indoors() {
            self.handle_item_tile_action_dungeon(x, y)
        } else {
            self.overworld_tool_and_tile_interaction(x, y) as u8
        };
        crate::tile_definition::NativeTile::from_cartridge(attribute)
    }
}

pub(super) const DUNG_ANIMATED_TILES: [u8; 24] = [
    0x5d, 0x5d, 0x5d, 0x5d, 0x5d, 0x5d, 0x5d, 0x5f, 0x5d, 0x5f, 0x5f, 0x5e, 0x5f, 0x5e, 0x5e, 0x5d,
    0x5d, 0x5e, 0x5d, 0x5d, 0x5d, 0x5d, 0x5d, 0x5d,
];

const DUNGEON_DEFAULT_ATTR: [u8; 384] = [
    1, 1, 1, 0, 2, 1, 2, 0, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 0, 0, 1, 0, 0, 2, 0, 0, 2, 2, 2, 2, 2,
    2, 2, 2, 2, 1, 1, 1, 2, 2, 2, 2, 2, 1, 1, 0, 0, 2, 2, 2, 2, 2, 2, 1, 2, 2, 2, 2, 2, 1, 1, 0, 0,
    0, 0, 0, 0x2a, 1, 0x20, 1, 1, 4, 1, 1, 0x18, 1, 2, 0x1c, 1, 0x28, 0x28, 0x2a, 0x2a, 1, 2, 1, 1,
    4, 0, 0, 0, 0x28, 1, 0xa, 0, 1, 1, 0xc, 0xc, 2, 2, 2, 2, 0x28, 0x2a, 0x20, 0x20, 0x20, 2, 8, 0,
    4, 4, 1, 1, 1, 2, 2, 2, 0, 0, 0x20, 0x20, 0, 2, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0x18, 0x10, 0x10, 1, 1, 1, 1, 1, 4, 4, 4, 4, 4, 4, 1, 2, 2,
    0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0x62, 0x62, 0, 0, 0x24, 0x24, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x62, 0x62, 0x27, 2, 2, 2,
    0x27, 0x27, 1, 0, 0, 0, 0, 0x24, 0, 0, 0, 0, 0x27, 0x27, 0x27, 0x27, 0x27, 0x10, 2, 1, 0, 0, 0,
    0x24, 0, 0, 0, 0, 0x27, 2, 2, 2, 0x27, 0x27, 0x27, 0x27, 2, 2, 2, 0x24, 0, 0, 0, 0, 0x27, 0x27,
    0x27, 0x27, 0x27, 0x20, 2, 2, 1, 2, 2, 0x23, 2, 0, 0, 0, 0x27, 0x27, 0x27, 0x27, 0x27, 0x20, 2,
    0x27, 2, 0x54, 0, 0, 0x27, 2, 2, 2, 0x27, 0x27, 0x27, 0x27, 0x27, 0x27, 2, 0x27, 2, 0x54, 0, 0,
    0x27, 2, 2, 2, 0x27, 0x27, 0, 0x27, 0x60, 0x60, 1, 1, 1, 1, 2, 2, 0xd, 0, 0, 0x4b, 0x67, 0x67,
    0x67, 0x67, 0x66, 0x66, 0x66, 0x66, 0, 0, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x27, 0x63, 0x27,
    0x55, 0x55, 1, 0x44, 0, 1, 0x20, 2, 2, 0x1c, 0x3a, 0x3b, 0, 0x27, 0x63, 0x27, 0x53, 0x53, 1,
    0x44, 1, 0xd, 0, 0, 0, 9, 9, 9, 9,
];

impl ZeldaState {
    pub(super) fn calculate_sfx_pan_with_scroll(x: u16, bg2hofs: u16) -> u8 {
        let relative = x.wrapping_sub(bg2hofs.wrapping_add(80));
        if relative < 80 {
            0
        } else if (relative as i16) >= 0 {
            0x40
        } else {
            0x80
        }
    }

    pub(super) fn link_calculate_sfx_pan(&self) -> u8 {
        Self::calculate_sfx_pan_with_scroll(
            self.game_state.player.follower_link.x(),
            self.game_state.display.ppu_scroll_copy.bg2_h_copy2(),
        )
    }

    pub(super) fn play_sfx_set_pan(&mut self, a: u8) -> u8 {
        self.set_raw_sfx_pan_value(a);
        a | self.link_calculate_sfx_pan()
    }

    pub(super) fn ancilla_sfx2_near(&mut self, a: u8) -> u8 {
        let panned = self.play_sfx_set_pan(a);
        self.set_sound_effect_1(panned);
        panned
    }

    pub(super) fn ancilla_sfx3_near(&mut self, a: u8) {
        let panned = self.play_sfx_set_pan(a);
        self.set_sound_effect_2(panned);
    }

    pub(super) fn calculate_sfx_pan_arbitrary(&self, a: u8) -> u8 {
        ARBITRARY_SFX_PAN_BY_SCREEN_COLUMN[((a
            .wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_h_copy2_low())
            >> 5)
            & 7) as usize]
    }

    pub(super) fn sprite_calculate_sfx_pan(&self, k: usize) -> u8 {
        let x = self.sprite_slot_view(k).x();
        Self::calculate_sfx_pan_with_scroll(
            x,
            self.game_state.display.ppu_scroll_copy.bg2_h_copy2(),
        )
    }

    pub(super) fn sprite_sfx_queue_sfx2_with_pan(&mut self, k: usize, a: u8) {
        if !self.game_state.system_signals.has_sound_effect_1() {
            let sfx = self.sprite_sfx_apply_panning(k, a);
            self.set_sound_effect_1(sfx);
        }
    }

    pub(super) fn sprite_sfx_queue_sfx3_with_pan(&mut self, k: usize, a: u8) {
        if !self.game_state.system_signals.has_sound_effect_2() {
            let sfx = self.sprite_sfx_apply_panning(k, a);
            self.set_sound_effect_2(sfx);
        }
    }

    fn sprite_sfx_apply_panning(&self, k: usize, a: u8) -> u8 {
        a | self.sprite_calculate_sfx_pan(k)
    }

    pub(super) fn main_show_text_message(&mut self) {
        if self.game_state.frame.main_module != 14 {
            self.clear_tile_interaction_shared_flag();
            self.messaging_state_mut().clear_module();
            self.set_submodule(2);
            self.save_main_module_for_menu();
            self.set_main_module(14);
        }
    }

    pub(super) fn nmi_prepare_sprites(&mut self) {
        // 1. Pack 128 extended OAM entries (2 bits each) into 32 bytes.
        for i in 0..32 {
            let base = i * 4;
            let packed = (self.game_state.oam.extended_byte(base + 3) << 6)
                | (self.game_state.oam.extended_byte(base + 2) << 4)
                | (self.game_state.oam.extended_byte(base + 1) << 2)
                | self.game_state.oam.extended_byte(base);
            self.oam_state_mut().set_packed_extended_oam_byte(i, packed);
        }

        // 2. Compute the 14 sprite DMA source words.
        let link = &self.game_state.player.follower_link;
        let gfx = link.link_dma_graphics_index_word();
        let body = link_dma_table_word(0x9396, gfx);
        let head = link_dma_table_word(0x95f4, gfx);
        let left_hand = link_dma_table_word(0x9852, link.link_dma_left_sprite_bank_word());
        let right_hand = link_dma_table_word(0x9852, link.link_dma_right_sprite_bank_word());
        let sword = link_dma_table_word(0x849c, u16::from(link.sword_dma_graphics_index()));
        let shield = link_dma_table_word(0x84ac, u16::from(link.shield_dma_graphics_index()));
        let staging = u16::from(link.link_dma_staging_index());
        let group = ((staging & 0xf8) >> 2) & 0xff;
        let aux_idx = (staging << 1) & 0xff;
        let aux = link_dma_table_word(0x84b2, aux_idx);
        let aux_upper = aux.wrapping_add(link_dma_table_word(0x85b2, group));
        let pb_idx = ((u16::from(self.game_state.player.pushed_block.animation_mode()) & 3) << 1) & 0xff;
        let pushed_block = link_dma_table_word(0x8494, pb_idx);

        let source_words = [
            body,
            body.wrapping_add(0x200),
            head,
            head.wrapping_add(0x200),
            left_hand,
            right_hand,
            sword,
            sword.wrapping_add(0x180),
            shield,
            shield.wrapping_add(0xc0),
            aux,
            aux_upper,
            pushed_block,
            pushed_block.wrapping_add(0x100),
        ];
        for (index, word) in source_words.into_iter().enumerate() {
            self.display_core_mut()
                .set_sprite_preparation_source_word(index, word);
        }

        // 3. Advance animated background and Link tile DMA timers.
        let bg_cd = self
            .game_state
            .display
            .bg_tile_animation_countdown
            .wrapping_sub(1);
        self.reset_bg_tile_animation_countdown(bg_cd);
        if bg_cd == 0 {
            let overlay = self.game_state.world.region.overlay_index();
            let next_cd = if overlay == 0xb5 || overlay == 0xbc {
                0x17
            } else {
                9
            };
            self.reset_bg_tile_animation_countdown(next_cd);
            let mut bg_off = self
                .player_state_mut()
                .link_dma_source_offset()
                .wrapping_add(0x400);
            if bg_off == 0xc00 {
                bg_off = 0;
            }
            self.player_state_mut().set_link_dma_source_offset(bg_off);
            self.set_animated_tile_data_source_address(bg_off.wrapping_add(0xa680));
        }

        let link_cd = self.player_state_mut().link_dma_countdown().wrapping_sub(1);
        self.player_state_mut().set_link_dma_countdown(link_cd);
        if link_cd == 0 {
            let mut idx = (self.player_state_mut().link_dma_tile_offset() as u8).wrapping_add(2);
            if idx == 12 {
                idx = 0;
            }
            self.player_state_mut()
                .set_link_dma_tile_offset(u16::from(idx));
            let next_cd = link_dma_table_word(0x85d2, u16::from(idx));
            self.player_state_mut().set_link_dma_countdown(next_cd);
            let src_upper = 0xb280u16.wrapping_add(link_dma_table_word(0x85de, u16::from(idx)));
            self.display_core_mut()
                .set_sprite_preparation_animation_word(0, src_upper);
            self.display_core_mut()
                .set_sprite_preparation_animation_word(1, src_upper.wrapping_add(0x60));
        }

        // 4. Compute the 3 pointer word pairs.
        for pair in 0..3 {
            let ptr = self.display_core_mut().sprite_preparation_pointer_word(pair);
            let shifted = ptr << 1;
            let carry = ptr & 0x8000 != 0;
            let base = if pair == 2 { 0xb540u32 } else { 0xb940u32 };
            let sum1 = u32::from(shifted) + base + u32::from(carry);
            let first = sum1 as u16;
            let carry1 = sum1 > 0xffff;
            let second = (u32::from(first) + 0x200 + u32::from(carry1)) as u16;
            self.display_core_mut()
                .set_sprite_preparation_pointer_word(pair * 2, first);
            self.display_core_mut()
                .set_sprite_preparation_pointer_word(pair * 2 + 1, second);
        }
    }

    pub(super) fn module_main_routing(&mut self) {

        // `Module_MainRouting` (`$00:80B5`): `LDY $10`, three `LDA $80xx,Y
        // : STA $0x` table loads of the module's long pointer (Y is at most
        // 27, no page crossing) and `JML [$03]`: 24 + 3 x (32 + 24) + 48.
        // A host that resumes a suspended dialogue call stack re-enters the
        // translated module through here, but the ROM's RTI returns straight
        // into the suspended routine: no routing runs.

        match self.game_state.frame.main_module {
            0 => self.module00_intro(),
            1 => self.module01_file_select(),
            2 => self.module02_copy_file(),
            3 => self.module03_kill_file(),
            4 => self.module04_name_file(),
            5 => self.module05_load_file(),
            6 => self.module_pre_dungeon(),
            7 => self.module07_dungeon(),
            8 | 10 => self.module08_overworld_load(),
            9 | 11 => self.module09_overworld(),
            12 => self.module_reserved_12(),
            13 => self.module_reserved_13(),
            14 => self.module0e_interface(),
            15 => self.module0f_spotlight_close(),
            16 => self.module10_spotlight_open(),
            17 => self.module11_dungeon_falling_entrance(),
            18 => self.module12_game_over(),
            19 => self.module13_boss_victory_pendant(),
            20 => self.module14_attract(),
            21 => self.module15_mirror_warp_from_aga(),
            22 => self.module16_boss_victory_crystal(),
            23 => self.module17_save_and_quit(),
            24 => self.module18_ganon_emerges(),
            25 => self.module19_triforce_room(),
            26 => self.module1_a_credits(),
            27 => self.module1b_spawn_select(),
            _ => {}
        }
    }
}
