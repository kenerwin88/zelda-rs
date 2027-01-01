//! Overworld subsystem modules and shared helpers.
use super::*;
use crate::game_state::constants::DUNG_BG2;
use crate::types::{sign16, Point16U};

mod overworld_shared;
use overworld_shared::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(super) enum ScrollDirection {
    North = 0,
    South = 1,
    West = 2,
    East = 3,
}

impl ScrollDirection {
    const BY_INDEX: [Self; 4] = [Self::North, Self::South, Self::West, Self::East];

    pub(super) fn from_y_velocity(velocity: i8) -> Self {
        if velocity < 0 {
            Self::North
        } else {
            Self::South
        }
    }

    pub(super) fn from_x_velocity(velocity: i8) -> Self {
        if velocity < 0 {
            Self::West
        } else {
            Self::East
        }
    }

    /// BG1 moves at half speed, or quarter speed for selected overlays.
    pub(super) fn parallax(self, overlay: u8, delta: i16) -> Option<(u16, u16)> {
        if delta == 0 || matches!(overlay, 0x97 | 0x9d) {
            return None;
        }
        let shift = match (self.horizontal(), overlay) {
            (true, 0x95 | 0x9e) | (false, 0xb5 | 0xbe) => 2,
            _ => 1,
        };
        Some(((delta as u16) << (16 - shift), (delta >> shift) as u16))
    }

    fn bits(self) -> u8 {
        8 >> self as u8
    }

    fn from_bits(bits: u8) -> Option<Self> {
        Self::BY_INDEX.into_iter().find(|dir| dir.bits() == bits)
    }

    // A diagonal camera update consumes its vertical component first.
    fn next_scroll(bits: u8) -> Option<(Self, u8)> {
        match bits {
            5 | 6 | 9 | 10 => Some((Self::from_bits(bits & 12)?, bits & 3)),
            _ => Some((Self::from_bits(bits)?, 0)),
        }
    }

    fn ease_frames(self) -> u8 {
        match self {
            Self::North | Self::West => 9,
            Self::South | Self::East => 8,
        }
    }

    fn horizontal(self) -> bool {
        matches!(self, Self::West | Self::East)
    }

    fn step(self) -> i16 {
        match self {
            Self::North | Self::West => -1,
            Self::South | Self::East => 1,
        }
    }

    fn can_scroll(self, src: u16) -> bool {
        // Each map16 row occupies 128 bytes.
        match self {
            Self::North => (src as i16).wrapping_sub(0x80) >= 0,
            Self::South => src < 0x1800,
            Self::West => src & 0x7f != 0,
            Self::East => src % 0x80 < 0x60,
        }
    }
}

const TURTLE_ROCK_ENTRANCE_DRAW_POSITIONS: [u16; 16] = [
    0x099e, 0x09a0, 0x09a2, 0x09a4, 0x0a1e, 0x0a20, 0x0a22, 0x0a24, 0x0a9e, 0x0aa0, 0x0aa2, 0x0aa4,
    0x0b1e, 0x0b20, 0x0b22, 0x0b24,
];
const MIRE_ENTRANCE_BODY_POSITIONS: [u16; 12] = [
    0x0622, 0x0624, 0x0626, 0x0628, 0x06a2, 0x06a4, 0x06a6, 0x06a8, 0x0722, 0x0724, 0x0726, 0x0728,
];
const MIRE_ENTRANCE_MASK_BITS: [u8; 26] = [
    0xff, 0xf7, 0xf7, 0xfb, 0xee, 0xee, 0xee, 0xee, 0xee, 0xee, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa,
    0xaa, 0x88, 0x88, 0x88, 0x88, 0x80, 0x80, 0x80, 0x80, 0x80,
];
const OVERWORLD_RAIN_X_OFFSETS: [u8; 4] = [1, 0, 1, 0];
const OVERWORLD_RAIN_Y_OFFSETS: [u8; 4] = [0, 17, 0, 17];
const OVERWORLD_SECRET_TILE_BY_TYPE: [u16; 4] = [0x0dcc, 0x0212, 0xffff, 0x0db4];
const LW_TURTLE_ROCK_PEG_POSITIONS: [u16; 3] = [0x0826, 0x05a0, 0x081a];
const PACKED_ENEMY_DAMAGE_SOURCE_BYTES: usize = 0x800;
const OVERWORLD_DOOR_ANIM_TILES: [u16; 56] = [
    0x0da8, 0x0da9, 0x0daa, 0x0dab, 0x0dac, 0x0dad, 0x0dae, 0x0daf, 0x0db0, 0x0db1, 0x0db2, 0x0db3,
    0x0db6, 0x0db7, 0x0db8, 0x0db9, 0x0dba, 0x0dbb, 0x0dbc, 0x0dbd, 0x0dcd, 0x0dce, 0x0dcf, 0x0dd0,
    0x0dd3, 0x0dd4, 0x0dd5, 0x0dd6, 0x0dd7, 0x0dd8, 0x0dd9, 0x0dda, 0x0dd1, 0x0dd2, 0x0dd3, 0x0dd4,
    0x0dd1, 0x0dd2, 0x0dd7, 0x0dd8, 0x0918, 0x0919, 0x091a, 0x091b, 0x0ddb, 0x0ddc, 0x0ddd, 0x0dde,
    0x0dd1, 0x0dd2, 0x0ddb, 0x0ddc, 0x0e21, 0x0e22, 0x0e23, 0x0e24,
];

#[path = "overworld/destination.rs"]
mod destination;
#[path = "overworld/load.rs"]
mod load;
#[path = "overworld/entrances.rs"]
mod entrances;
#[path = "overworld/warp_and_travel.rs"]
mod warp_and_travel;
#[path = "overworld/map_decode.rs"]
mod map_decode;
#[path = "overworld/scroll.rs"]
mod scroll;
#[path = "overworld/secrets_and_overlays.rs"]
mod secrets_and_overlays;

#[cfg(test)]
#[path = "overworld_tests.rs"]
mod tests;
