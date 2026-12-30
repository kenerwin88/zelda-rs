//! Sprite subsystem modules, shared types, property tables, and regression tests.
// Methods ported from zelda3/src/sprite.c and included inside ZeldaState.

use super::*;
use crate::tile_definition::{EntityCollision, NativeTile};
use crate::types::{
    project_speed_from_differences, sign16, sign8, PairU8, Point16U, PointU8, ProjectSpeedRet,
    SpriteHitBox,
};

#[cfg(feature = "parity-debug")]
#[path = "sprite/sprite_trace.rs"]
pub mod sprite_trace;
mod sprite_shared;
use sprite_shared::*;

/// Static tables use signed pixel offsets. Encoded records use wrapping 16-bit offsets.
/// Each part toggles bits in the actor's OAM flags, so no modifiers means inherit.
#[derive(Copy, Clone)]
pub(super) struct DrawMultipleData<Offset = i8> {
    x: Offset,
    y: Offset,
    tile: u8,
    flags_xor: u8,
    ext: u8,
}

#[derive(Clone, Copy, Default)]
pub(super) struct SpriteFrame {
    pub(super) parts: &'static [DrawMultipleData],
    #[cfg(feature = "parity-debug")]
    table: &'static str,
    #[cfg(feature = "parity-debug")]
    index: usize,
}

impl SpriteFrame {
    pub(super) const fn new(
        _table: &'static str,
        _index: usize,
        parts: &'static [DrawMultipleData],
    ) -> Self {
        Self {
            parts,
            #[cfg(feature = "parity-debug")]
            table: _table,
            #[cfg(feature = "parity-debug")]
            index: _index,
        }
    }

    pub(super) fn prefix(mut self, count: usize) -> Self {
        self.parts = &self.parts[..count];
        self
    }
}

type DrawMultipleWordData = DrawMultipleData<u16>;

pub(super) const fn small_sprite(x: i8, y: i8, tile: u8) -> DrawMultipleData {
    DrawMultipleData {
        x,
        y,
        tile,
        flags_xor: 0,
        ext: 0,
    }
}

pub(super) const fn large_sprite(x: i8, y: i8, tile: u8) -> DrawMultipleData {
    DrawMultipleData {
        ext: 2,
        ..small_sprite(x, y, tile)
    }
}

impl DrawMultipleData {
    const fn toggle(mut self, mask: u8) -> Self {
        self.flags_xor ^= mask;
        self
    }

    pub(super) const fn toggle_bank(self) -> Self {
        self.toggle(0x01)
    }

    pub(super) const fn xor_palette(self, mask: u8) -> Self {
        assert!(mask < 8);
        self.toggle(mask << 1)
    }

    pub(super) const fn xor_priority(self, mask: u8) -> Self {
        assert!(mask < 4);
        self.toggle(mask << 4)
    }

    pub(super) const fn flip_x(self) -> Self {
        self.toggle(0x40)
    }

    pub(super) const fn flip_y(self) -> Self {
        self.toggle(0x80)
    }

    fn widened(&self) -> DrawMultipleWordData {
        DrawMultipleWordData {
            x: self.x as i16 as u16,
            y: self.y as i16 as u16,
            tile: self.tile,
            flags_xor: self.flags_xor,
            ext: self.ext,
        }
    }
}

// `Sprite_SetSpawnedCoordinates` consumes this struct (sprite.h:28-34).
#[derive(Copy, Clone, Default)]
pub(super) struct SpriteSpawnInfo {
    pub r0_x: u16,
    pub r2_y: u16,
    pub r4_z: u8,
    pub r5_overlord_x: u16,
    pub r7_overlord_y: u16,
}

#[derive(Copy, Clone, Default, serde::Serialize, serde::Deserialize, Debug)]
pub(super) struct PrepOamCoordsRet {
    pub x: u16,
    pub y: u16,
    pub r4: u8,
    pub flags: u8,
}

impl PrepOamCoordsRet {
    pub(super) fn from_tuple(t: (u16, u16, u8)) -> Self {
        Self {
            x: t.0,
            y: t.1,
            r4: 0,
            flags: t.2,
        }
    }
}

/// A C statement boundary inside `Dungeon_LoadSingleSprite` (`sprite.c:3649-3660`).
///
/// The room loader can cross vblank between these writes.  Keeping the
/// checkpoint semantic lets the translated loader execute the same prefix and
/// resume the same record without replaying already-visible sprite fields.
#[derive(
    Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum DungeonSpriteLoadCheckpoint {
    State,
    TempY,
    Floor,
    YLow,
    YHigh,
    SharedX,
    XLow,
    XHigh,
    Type,
    SubtypeClear,
    TempSubtype,
    SubtypeFinal,
    SpawnIndex,
    Complete,
}

impl DungeonSpriteLoadCheckpoint {
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct DungeonLoadSpritesCpuProgress {
    /// Zero-based ordinal among normal sprite-slot publications. Room-list
    /// marker, overlord, and already-loaded records do not publish
    /// `sprite_state` and therefore do not consume an ordinal.
    pub normal_load_ordinal: u16,
    pub slot: u8,
    pub checkpoint: DungeonSpriteLoadCheckpoint,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum DungeonSpriteDisableCpuProgress {
    /// The descending live-sprite loop has visited slots 15 through `slot`.
    SpriteStatesThrough { slot: u8 },
    /// The live-sprite loop is complete and the descending ancilla loop has
    /// cleared slots 9 through `slot`.
    AncillasThrough { slot: u8 },
    /// Both descending loops are complete and the held-ancilla flag is clear.
    AncillaPickupFlagCleared,
    /// `sprite_limit_instance = 0` has published after the two loops.
    SpriteLimitInstanceCleared,
}

impl DungeonSpriteDisableCpuProgress {
    const fn source_ordinal(self) -> u8 {
        match self {
            Self::SpriteStatesThrough { slot } => 15 - slot,
            Self::AncillasThrough { slot } => 16 + (9 - slot),
            Self::AncillaPickupFlagCleared => 26,
            Self::SpriteLimitInstanceCleared => 27,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum DungeonResetSpritesCpuProgress {
    Cache {
        slot: u8,
        field: CachedSpriteCacheField,
    },
    /// Source-level progress within `Sprite_DisableAll`. This deliberately
    /// describes Zelda statements rather than the backend PC that observed
    /// them, so a native timing owner can later publish the same receipt.
    Disable(DungeonSpriteDisableCpuProgress),
    /// Descending garnish-type clear: this slot and all higher slots have
    /// published; lower slots still belong to the interrupted reset body.
    GarnishTypesThrough { slot: u8 },
    /// `Sprite_DisableAll` has completed, including its final garnish-slot
    /// clear, but the remaining room-history bookkeeping and new room sprite
    /// load have not yet published.
    SpritesDisabled,
    /// `Sprite_DisableAll` has returned and the caller has published
    /// `sprcoll_x_size = 0xffff`; the paired Y-size store is still pending.
    CollisionXSizeSet,
    /// Both collision-size stores have published. The following four-entry
    /// room-history search is read-only, so this is also the resumable source
    /// checkpoint anywhere inside that search before its first mutation.
    RoomHistorySearchStarted,
    Load(DungeonLoadSpritesCpuProgress),
    /// Room origin and sorting setting are published, but the first room
    /// record has not yet mutated a sprite or an overlord.
    LoadStarted,
    /// Reset and room history have completed; the loader is reading its
    /// pointer and room number before the first room-origin store.
    LoadBeforeOrigin,
}

fn hex_nibble(byte: u8) -> u8 {
    match byte {
        b'0'..=b'9' => byte - b'0',
        b'a'..=b'f' => byte - b'a' + 10,
        b'A'..=b'F' => byte - b'A' + 10,
        _ => 0,
    }
}

fn sprite_init_value(table: usize, ty: u8) -> u8 {
    let idx = (table * SPRITE_INIT_TABLE_LEN + ty as usize) * 2;
    let bytes = SPRITE_INIT_TABLES_C_HEX.as_bytes();
    (hex_nibble(bytes[idx]) << 4) | hex_nibble(bytes[idx + 1])
}

fn empty_sprite_hit_box() -> SpriteHitBox {
    SpriteHitBox {
        r0_xlo: 0,
        r8_xhi: 0,
        r1_ylo: 0,
        r9_yhi: 0,
        r2: 0,
        r3: 0,
        r4_spr_xlo: 0,
        r10_spr_xhi: 0,
        r5_spr_ylo: 0,
        r11_spr_yhi: 0,
        r6_spr_xsize: 0,
        r7_spr_ysize: 0,
    }
}

#[path = "sprite/loading.rs"]
mod loading;
#[path = "sprite/runtime.rs"]
mod runtime;
#[path = "sprite/garnish.rs"]
mod garnish;
#[path = "sprite/lifecycle.rs"]
mod lifecycle;
#[path = "sprite/collision.rs"]
mod collision;
#[path = "sprite/drawing.rs"]
mod drawing;
#[path = "sprite/movement_spawn.rs"]
mod movement_spawn;

#[cfg(test)]
#[path = "sprite_tests.rs"]
mod tests;
