//! Minimal runtime environment from `src/zelda_rtl.c`.
//!
//! This is deliberately a skeleton: it owns the memory regions the oracle
//! compares and exposes the same frame entry point that later module ports
//! will fill in.

#![allow(non_snake_case)]

use std::ffi::OsString;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::{env, fs};

use snes::{DmaChannel, DmaState, PpuState, WRAM_SIZE};

use crate::config::config_value_bytes;
#[cfg(test)]
use crate::game_state::constants::messaging::MODULE as MESSAGING_MODULE;
use crate::game_state::constants::nmi::{
    BG_CHAR_BUFFER_1 as NMI_BG_CHAR_BUFFER_1, BG_CHAR_HALF_BUFFER as NMI_BG_CHAR_HALF_BUFFER,
};
use crate::game_state::constants::{
    HDMA_TABLE_DYNAMIC, MESSAGING_BUF_LOAD_GFX,
    MOVING_WALL_REPLACEMENT_BUFFER, OVERWORLD_SCROLL_X_END, OVERWORLD_SCROLL_X_START,
    OVERWORLD_SCROLL_Y_END, RESERVED_HDMA_TABLE,
    VWF_ARR,
};
use crate::game_state::{
    lanmola_flat_trail_entry_from_ram, ArmosKnightHomePositionMut, BossHomePositionRead,
    CachedSpriteRead, DungeonStairList, FollowerLinkState, GameState, GarnishSlotMut,
    GarnishSlotView, GraphicsDecompressionScratch, HappinessPondRupeeSnapshot, HudStateRead,
    HudTilemapState, IntroActorRead, LanmolaFlatTrailEntry, LinkDmaSourceSlot,
    MsuResumeInfoState, MsuResumeSlot, MultiselectChoiceRead, NativeAncillaSlotBridgeMut,
    NativeAncillaSlotView, NativeArcheryGameBridgeMut, NativeAttractSceneBridgeMut,
    NativeAttractVramDestinationBridgeMut, NativeBeamosLaserHistoryBridgeMut,
    NativeBg1MovementAccumulatorBridgeMut, NativeBirdTravelDestinationBridgeMut,
    NativeBlastWallBridgeMut, NativeBlastWallExplosionBridgeMut, NativeBlastWallFireballBridgeMut,
    NativeBlastWallFragmentBridgeMut, NativeBombosBlastBridgeMut, NativeBombosFireColumnBridgeMut,
    NativeBombosSpellBridgeMut, NativeCachedSpriteBridgeMut, NativeChainChompHistoryBridgeMut,
    NativeDecodedMessageTextBridgeMut, NativeDialogueMessageIndexBridgeMut,
    NativeDialogueNumberBridgeMut, NativeDialogueSourceOffsetBridgeMut,
    NativeDiggingGamePrizeBridgeMut, NativeDisplayStateBridgeMut, NativeDoorDebrisBridgeMut,
    NativeDualLayerTileCacheBridgeMut, NativeDungeonBg2AttributeBridgeMut,
    NativeDungeonDoorBridgeMut, NativeDungeonEntranceBackupBridgeMut,
    NativeDungeonEnvironmentBridgeMut, NativeDungeonHeaderBridgeMut,
    NativeDungeonKeySlotsBridgeMut, NativeDungeonMapDisplayBridgeMut,
    NativeDungeonMovableBlockBridgeMut, NativeDungeonMovingFloorBridgeMut,
    NativeDungeonObjectTrackingBridgeMut, NativeDungeonRoomDoorSetupBridgeMut,
    NativeDungeonRoomEffectsBridgeMut, NativeDungeonRoomItemBridgeMut,
    NativeDungeonRoomLoadBridgeMut, NativeDungeonRoomParserBridgeMut,
    NativeDungeonRoomRuntimeBridgeMut, NativeDungeonRoomTilemapBridgeMut,
    NativeDungeonRoomTrackingBridgeMut, NativeDungeonSavegameBridgeMut,
    NativeDungeonScratchWordBridgeMut, NativeDungeonSecretBridgeMut,
    NativeDungeonStairListsBridgeMut, NativeDungeonStairMovementBridgeMut,
    NativeDungeonTorchBridgeMut, NativeEffectAngleScratchBridgeMut, NativeEndingCreditBridgeMut,
    NativeEnemyDamageSubclassTableBridgeMut, NativeEnhancedFeaturesBridgeMut,
    NativeEtherOrbitBridgeMut, NativeFailedSpinSparkleSpawnBridgeMut, NativeFollowerLinkBridgeMut,
    NativeFollowerRuntimeBridgeMut, NativeGarnishRuntimeBridgeMut,
    NativeHappinessPondRupeeBridgeMut, NativeHudInventoryOrderBridgeMut, NativeHudStateBridgeMut,
    NativeIntroActorBridgeMut, NativeIntroSceneBridgeMut, NativeIntroSwordBridgeMut,
    NativeInventoryItemsBridgeMut, NativeLanmolaSegmentMotionBridgeMut,
    NativeMazeGameTimerBridgeMut, NativeMemorizedTileBridgeMut,
    NativeMessagingRenderBufferBridgeMut, NativeMessagingRuntimeBridgeMut, NativeMinigameBridgeMut,
    NativeMirrorWarpBridgeMut, NativeMoldormHistoryBridgeMut, NativeMultiselectChoiceBridgeMut,
    NativeOamStateBridgeMut, NativeOverworldConfigTableBridgeMut, NativeOverworldEntranceBridgeMut,
    NativeOverworldEventInfoBridgeMut, NativeOverworldExitBridgeMut, NativeOverworldMap16BridgeMut,
    NativeOverworldMapUiBridgeMut, NativeOverworldMapZoomBridgeMut,
    NativeOverworldPaletteBackupBridgeMut, NativeOverworldScreenSizeBridgeMut,
    NativeOverworldScrollDeltaBridgeMut, NativeOverworldSpriteLoadedBridgeMut,
    NativeOverworldSpritePresenceBridgeMut, NativeOverworldTransitionBridgeMut,
    NativePaletteBufferBridgeMut, NativePaletteFilterBridgeMut, NativePlayerResourcesBridgeMut,
    NativePolyFaceCoordsBridgeMut, NativePolyProjectedVerticesBridgeMut,
    NativePolyRasterEdgeBridgeMut, NativePolyRuntimeBridgeMut, NativePpuScrollCopyBridgeMut,
    NativePrizeDropCycleBridgeMut, NativePushedBlockBridgeMut, NativeQuakeBoltBridgeMut,
    NativeQuakeSpellBridgeMut, NativeRoomBoundsBridgeMut, NativeSaveLoadTransferBridgeMut,
    NativeSaveProgressBridgeMut, NativeScratchCounterBridgeMut, NativeSelectFileMenuBridgeMut,
    NativeSharedMessageTimerBridgeMut, NativeSkullWoodsFireBridgeMut,
    NativeSkullWoodsFireSlotBridgeMut, NativeSpecialExitPositionBridgeMut,
    NativeSpotlightHdmaBridgeMut, NativeSpriteBattleBridgeMut,
    NativeSpriteDrawWorkPositionBridgeMut, NativeSpriteHitboxWorkOffsetBridgeMut,
    NativeSpriteSlotBridgeMut, NativeSpriteSlotView, NativeSpriteSystemBridgeMut,
    NativeSpriteWorkspaceBridgeMut, NativeSwamolaHistoryBridgeMut, NativeSwamolaTargetBridgeMut,
    NativeSwimAccelerationBridgeMut, NativeTagalongSlotBridgeMut, NativeTileDetectionBridgeMut,
    NativeTowerSealBridgeMut, NativeTowerSealOrbitBridgeMut, NativeTowerSealSparkleBridgeMut,
    NativeTrinexxPaletteBridgeMut, NativeVramUploadBufferBridgeMut, NativeVwfRenderBridgeMut,
    NativeWaterHdmaWindowBridgeMut, NativeWeatherVaneBridgeMut, NativeWeatherVaneDebrisBridgeMut,
    NativeWorldCameraBoundariesBridgeMut, NativeWorldLocationBridgeMut,
    NativeWorldPaletteThemeBridgeMut, NativeWorldRegionBridgeMut, NativeWorldScrollBridgeMut,
    NativeWorldTransientBridgeMut, OverlordSlotMut, OverlordSlotView, OverworldConfigTableRead,
    OverworldMap16Decode, OverworldMap16DecodeScratch, OverworldMap16LoadState,
    OverworldMap16SourcePage, PpuScrollCopyState, RamPlayerStateViewMut,
    SmallOverworldMap16ScrollBackupState, SpotlightHdmaState, SystemSignalsState,
    SystemWorkArea, TagalongSlotRead,
};
use crate::types::{read_le_u16, write_le_u16, xy, MemBlk};
use crate::util::{byte_array_append_byte, byte_array_append_data, find_index_in_memblk, ByteArray};

const DUNGEON_ANIMATED_BG_VRAM_DESTINATION: usize = 0x3b00;
const OVERWORLD_ANIMATED_BG_VRAM_DESTINATION: usize = 0x3c00;

const ASSET_SIGNATURE_PREFIX: &[u8; 16] = b"Zelda3_v0     \n\0";
const DIALOGUE_SOURCE_SIDECAR_ASSET_NAME: &str = "kDialogueSourceSemantic";
const SPC_DRIVER_TIMING_ASSET_NAME: &str = "kSpcDriverTimingProgram";
const DIALOGUE_SOURCE_SIDECAR_MAGIC: &[u8; 16] = b"Z3DLGSRCv1\0\0\0\0\0\0";
const REFERENCE_SAVE_NAMES: [&str; 13] = [
    "Chapter 1 - Zelda's Rescue.sav",
    "Chapter 2 - After Eastern Palace.sav",
    "Chapter 3 - After Desert Palace.sav",
    "Chapter 4 - After Tower of Hera.sav",
    "Chapter 5 - After Hyrule Castle Tower.sav",
    "Chapter 6 - After Dark Palace.sav",
    "Chapter 7 - After Swamp Palace.sav",
    "Chapter 8 - After Skull Woods.sav",
    "Chapter 9 - After Gargoyle's Domain.sav",
    "Chapter 10 - After Ice Palace.sav",
    "Chapter 11 - After Misery Mire.sav",
    "Chapter 12 - After Turtle Rock.sav",
    "Chapter 13 - After Ganon's Tower.sav",
];
const FEATURES0_MISC_BUG_FIXES: u32 = 4096;

const PALETTE_ASSET_SNES_RANGES: &[(u32, usize)] = &[
    (PALETTE_MAIN_SPRITE_SNES_ADDR, 80),
    (PALETTE_ARMOR_AND_GLOVES_SNES_ADDR, 81),
    (PALETTE_SWORD_SNES_ADDR, 82),
    (PALETTE_SHIELD_SNES_ADDR, 83),
    (PALETTE_SPRITE_AUX3_SNES_ADDR, 84),
    (PALETTE_MISC_SPRITE_INDOORS_SNES_ADDR, 85),
    (PALETTE_SPRITE_AUX1_SNES_ADDR, 86),
    (HUD_PALETTE_SNES_ADDR, 92),
    (PALETTE_DUNGEON_BG_MAIN_SNES_ADDR, 79),
    (PALETTE_PALACE_MAP_SPRITE_SNES_ADDR, 91),
    (PALETTE_PALACE_MAP_BG_SNES_ADDR, 90),
    (PALETTE_OVERWORLD_BG_MAIN_SNES_ADDR, 87),
    (PALETTE_OVERWORLD_BG_AUX12_SNES_ADDR, 88),
    (PALETTE_OVERWORLD_BG_AUX3_SNES_ADDR, 89),
];

const UPPER_BITMASKS: [u16; 16] = [
    0x8000, 0x4000, 0x2000, 0x1000, 0x0800, 0x0400, 0x0200, 0x0100, 0x0080, 0x0040, 0x0020, 0x0010,
    0x0008, 0x0004, 0x0002, 0x0001,
];

fn non_empty_path(value: Option<OsString>) -> Option<PathBuf> {
    let value = value?;
    if value.is_empty() {
        None
    } else {
        Some(PathBuf::from(value))
    }
}

#[path = "ancilla.rs"]
mod ancilla;
#[path = "attract.rs"]
mod attract;
#[path = "audio.rs"]
mod audio;
#[path = "dungeon.rs"]
mod dungeon;
#[path = "ending.rs"]
mod ending;
#[cfg(feature = "map-preview")]
#[path = "map_preview.rs"]
pub mod map_preview;
#[path = "hud.rs"]
mod hud;
#[path = "load_gfx.rs"]
mod load_gfx;
#[path = "messaging.rs"]
mod messaging;
#[path = "misc.rs"]
mod misc;
#[path = "nmi.rs"]
mod nmi;
#[path = "overlord.rs"]
mod overlord;
#[path = "overworld.rs"]
mod overworld;
#[path = "player.rs"]
mod player;
#[path = "player_oam.rs"]
mod player_oam;
#[path = "poly.rs"]
mod poly;
#[path = "select_file.rs"]
mod select_file;
#[path = "sprite.rs"]
mod sprite;
#[path = "sprite_main_lanes.rs"]
mod sprite_main_lanes;
pub use crate::game_state::CachedSpriteCacheField;
pub use sprite::{
    DungeonLoadSpritesCpuProgress, DungeonResetSpritesCpuProgress, DungeonSpriteDisableCpuProgress,
    DungeonSpriteLoadCheckpoint,
};
#[path = "sprite_main.rs"]
mod sprite_main;
#[path = "sprite_main_blind.rs"]
mod sprite_main_blind;
#[path = "sprite_main_draw.rs"]
mod sprite_main_draw;
#[path = "sprite_main_dungeon_npcs.rs"]
mod sprite_main_dungeon_npcs;
#[path = "sprite_main_ganon.rs"]
mod sprite_main_ganon;
#[path = "sprite_main_guard.rs"]
mod sprite_main_guard;
#[path = "sprite_main_helmasaur_king.rs"]
mod sprite_main_helmasaur_king;
#[path = "sprite_main_hinox_shop.rs"]
mod sprite_main_hinox_shop;
#[path = "sprite_main_mothula.rs"]
mod sprite_main_mothula;
#[path = "sprite_main_npcs.rs"]
mod sprite_main_npcs;
#[path = "sprite_main_prep.rs"]
mod sprite_main_prep;
#[path = "sprite_main_small_bosses.rs"]
mod sprite_main_small_bosses;
#[path = "sprite_main_world.rs"]
mod sprite_main_world;
#[path = "tagalong.rs"]
mod tagalong;
#[path = "tile_detect.rs"]
mod tile_detect;

pub const SRAM_SIZE: usize = 0x2000;
pub const VRAM_WORDS: usize = 0x8000;

const SPIN_ATTACK_DELAYS: [u8; 18] = [1, 0, 0, 0, 0, 3, 0, 0, 1, 0, 3, 3, 3, 3, 4, 4, 1, 5];

/// The ROM page starting at the spin-attack delay table (`$07:9CBF`). The
/// ROM indexes that table with the raw `button_b_frames` byte, which carries
/// the charged-spin flag in bit 7 (route host 240019 read index $91 = $A0),
/// so out-of-table indices read the code bytes that follow it.
const SPIN_ATTACK_DELAY_ROM_PAGE: [u8; 256] = [
    0x01, 0x00, 0x00, 0x00, 0x00, 0x03, 0x00, 0x00, 0x01, 0x00, 0x03, 0x03, 0x03, 0x03, 0x04, 0x04,
    0x01, 0x05, 0x01, 0x02, 0x03, 0x04, 0x00, 0x09, 0x12, 0x1b, 0xa5, 0x3b, 0x29, 0x10, 0xd0, 0xdf,
    0x24, 0x3a, 0x30, 0x20, 0x24, 0xf4, 0x10, 0xd7, 0xa6, 0x6c, 0xf0, 0x0b, 0x20, 0x3e, 0xd7, 0xa5,
    0x0e, 0x29, 0x30, 0x49, 0x30, 0xf0, 0xc8, 0xa9, 0x80, 0x04, 0x3a, 0x20, 0x66, 0x9c, 0xa9, 0x01,
    0x04, 0x50, 0x64, 0x2e, 0x24, 0xf0, 0x30, 0x04, 0xa9, 0x01, 0x04, 0x3a, 0x20, 0x65, 0xae, 0xa5,
    0x67, 0x29, 0xf0, 0x85, 0x67, 0xc6, 0x3d, 0x10, 0x56, 0xe6, 0x3c, 0xa5, 0x3c, 0xc9, 0x09, 0xb0,
    0x52, 0xaa, 0xbd, 0xbf, 0x9c, 0x85, 0x3d, 0xe0, 0x05, 0xd0, 0x2d, 0xaf, 0x59, 0xf3, 0x7e, 0xf0,
    0x10, 0xc9, 0x01, 0xf0, 0x0c, 0xc9, 0xff, 0xf0, 0x08, 0xa0, 0x04, 0xa9, 0x26, 0x22, 0xc2, 0x93,
    0x09, 0xa0, 0x01, 0xaf, 0x59, 0xf3, 0x7e, 0xf0, 0x26, 0xc9, 0xff, 0xf0, 0x22, 0xc9, 0x01, 0xf0,
    0x02, 0xa0, 0x06, 0x20, 0x77, 0xd0, 0x80, 0x17, 0xe0, 0x04, 0x90, 0x13, 0xa5, 0x3a, 0x29, 0x01,
    0xf0, 0x0d, 0x24, 0xf0, 0x10, 0x09, 0xa5, 0x3a, 0x29, 0xfe, 0x85, 0x3a, 0x82, 0xf8, 0xfe, 0x20,
    0x63, 0x9e, 0x60, 0x24, 0xf0, 0x30, 0x29, 0xa5, 0x79, 0xc9, 0x30, 0x90, 0x08, 0x20, 0x84, 0x9d,
    0x64, 0x79, 0x82, 0xf6, 0x09, 0x64, 0x5e, 0xa5, 0x48, 0x29, 0xf6, 0x85, 0x48, 0x64, 0x3d, 0x64,
    0x3c, 0xa5, 0x3a, 0x29, 0x7e, 0x85, 0x3a, 0xa5, 0x50, 0x29, 0xfe, 0x85, 0x50, 0x82, 0xc3, 0x00,
    0x24, 0x48, 0x30, 0x06, 0xa5, 0x48, 0x29, 0x09, 0xd0, 0x08, 0xa5, 0x47, 0xf0, 0x58, 0xc9, 0x01,
    0xf0, 0xd3, 0xa5, 0x3c, 0xc9, 0x09, 0xd0, 0x09, 0xa2, 0x0a, 0x86, 0x3c, 0xbd, 0xbf, 0x9c, 0x85,
];

/// `kSpinAttackDelays[button_b_frames]` exactly as the ROM reads it.
pub(super) const fn spin_attack_delay_for_frames(frames: u8) -> u8 {
    SPIN_ATTACK_DELAY_ROM_PAGE[frames as usize]
}
const FIRE_BEAM_SOUNDS: [u8; 8] = [1, 2, 3, 4, 0, 9, 18, 27];
const LINK_SPIN_GRAPHICS_BY_DIR: [u8; 48] = [
    10, 11, 10, 6, 7, 8, 9, 2, 3, 4, 5, 10, 0, 1, 0, 2, 3, 4, 5, 6, 7, 8, 9, 0, 12, 13, 12, 4, 5,
    6, 7, 8, 9, 2, 3, 12, 14, 15, 14, 8, 9, 2, 3, 4, 5, 6, 7, 14,
];
const LINK_SPIN_DELAYS: [u8; 12] = [1, 5, 1, 1, 1, 1, 1, 1, 1, 1, 1, 5];
const HOP_SOUTH_Y: [i8; 2] = [-8, 8];
const HOP_SOUTH_Y2: [i8; 2] = [-16, 16];
const HOP_HORIZ_VEL_Z: [u8; 8] = [32, 32, 32, 40, 48, 56, 64, 72];
const HOP_HORIZ_VEL_X: [u8; 8] = [16, 28, 28, 28, 28, 28, 28, 28];
const HOP_HORIZ_X_STEP: [i8; 2] = [-8, 8];
const HOP_HORIZ_X_FALLBACK: [i8; 2] = [-32, 32];
const HOP_HORIZ_X_FINAL: [i8; 2] = [-16, 16];
const HOP_HORIZ_X_VEL: [u8; 24] = [
    20, 20, 20, 24, 24, 24, 24, 28, 28, 36, 36, 36, 36, 36, 36, 38, 38, 38, 38, 38, 38, 38, 40, 40,
];
const HOP_HORIZ_Z_VEL: [u8; 24] = [
    20, 20, 20, 20, 20, 20, 20, 24, 24, 32, 32, 32, 36, 36, 36, 38, 38, 38, 38, 38, 38, 38, 40, 40,
];
const LEDGE_DOWN_X_VEL: [u8; 24] = [
    4, 4, 4, 10, 10, 10, 11, 18, 18, 18, 20, 20, 20, 20, 22, 22, 26, 26, 26, 26, 28, 28, 28, 28,
];
const LEDGE_DIAG_DX: [i8; 2] = [-8, 8];
const LEDGE_DIAG_DY: [i8; 2] = [-9, 9];
const LEDGE_DIAG_BITS: [u8; 2] = [6, 3];
const LEDGE_DIAG_DY2: [i8; 2] = [-24, 24];
const FALL_HOLE_PIT_DIRS: [u8; 4] = [12, 3, 10, 5];
const FALL_HOLE_DIRS: [u8; 8] = [5, 6, 9, 10, 4, 8, 1, 2];
const FALL_HOLE_DIRS2: [u8; 8] = [10, 9, 6, 5, 8, 4, 2, 1];
const GRAB_WALL_ANIM_STEPS: [u8; 7] = [0, 1, 2, 3, 1, 2, 3];
const GRAB_WALL_ANIM_TIMER: [u8; 7] = [0, 5, 5, 12, 5, 5, 12];
const GRAB_WALL_ANIM_STEPS2: [u8; 10] = [0, 1, 2, 3, 4, 0, 1, 2, 3, 0x20];

const LINK_Y_COORD: usize = 0x20;
const LINK_X_COORD: usize = 0x22;
const LINK_Z_COORD: usize = 0x24;
const LINK_DIRECTION_LAST: usize = 0x26;
const NMI_LOAD_BG_FROM_VRAM: usize = 0x14;
const NMI_COPY_PACKETS_FLAG: usize = 0x18;
const FLAG_UPDATE_CGRAM_IN_NMI: usize = 0x15;
const HUD_TILEMAP_NMI_WORDS: usize = 165;
const HUD_TILEMAP_VRAM_DESTINATION: usize = 0x6040;
const FULL_TILEMAP_NMI_WORDS: usize = 0x400;
// Shared zero-page scratch; NES_Ver2 aliases include BMWORK/CRTNL/CRTNR, but these slots
// are reused by unrelated player, overworld, and tile-detection code paths.
const LINK_SUBPIXEL_Y: usize = 0x2a;
const LINK_SUBPIXEL_X: usize = 0x2b;
// NES_Ver2: PYFLCH, player frame-change counter.
const LINK_FRAME_CHANGE_COUNTER: usize = 0x2d;
const LINK_Y_VEL: usize = 0x30;
const LINK_X_VEL: usize = 0x31;
const LINK_Y_COORD_SAFE_RETURN_LO: usize = 0x3e;
const LINK_X_COORD_SAFE_RETURN_LO: usize = 0x3f;
const LINK_Y_COORD_SAFE_RETURN_HI: usize = 0x40;
const LINK_X_COORD_SAFE_RETURN_HI: usize = 0x41;
// NES_Ver2: KENKYL, "y key flag".
const LINK_DELAY_TIMER_SPIN_ATTACK: usize = 0x3d;
// NES_Ver2: HANIFG1, "sword defense flag".
const PLAYER_DEFENSE_FLAGS: usize = 0x48;
const CAPE_DECREMENT_COUNTER: usize = 0x4c;
const LINK_SPRITE_OAM_STATE_TIMER: usize = 0x5c;
const LINK_CANT_CHANGE_DIRECTION: usize = 0x50;
const LINK_CAPE_MODE: usize = 0x55;
const LINK_IS_BUNNY: usize = 0x56;
// NES_Ver2: BKONFG/DRMKFG, tile-detect block and door direction flags.
const LINK_LAST_DIRECTION_MOVED_TOWARDS: usize = 0x66;
const LINK_MOVING_AGAINST_DIAG_TILE: usize = 0x6b;
const LINK_DIRECTION: usize = 0x67;
const LINK_SPIN_ATTACK_STEP_COUNTER: usize = 0x79;
const BG1_X_OFFSET: usize = 0x11a;
const BG1_Y_OFFSET: usize = 0x11c;
const LAST_LIGHT_VS_DARK_WORLD: usize = 0x7b;
const DUNG_LINE_PTRS_ROW0: usize = 0xbf;
const DUNG_LOAD_PTR_OFFS: usize = 0xba;
const QUADRANT_FULLSIZE_X: usize = 0xa6;
const QUADRANT_FULLSIZE_Y: usize = 0xa7;
const LINK_QUADRANT_X: usize = 0xa9;
const LINK_QUADRANT_Y: usize = 0xaa;
const IS_STANDING_IN_DOORWAY: usize = 0x6c;
const DUNG_HDR_COLLISION_2: usize = 0xad;
const KSRM_OFFS_GLOVES: usize = 0x354;
const KSRM_OFFS_DIED_COUNTER: usize = 0x405;
const KSRM_OFFS_HEALTH: usize = 0x36c;
const KSRM_OFFS_SWORD: usize = 0x359;
const KSRM_OFFS_SHIELD: usize = 0x35a;
const KSRM_OFFS_ARMOR: usize = 0x35b;
const KSRM_OFFS_NAME: usize = 0x3d9;
const LINK_DMA_GRAPHICS_INDEX: usize = 0x100;
// NES_Ver2: KENCPT/TATCPT, sword and shield graphics DMA indices.
const CHEAT_WALK_THROUGH_WALLS: usize = 0x37f;
// NES_Ver2: GOVRCFG, game-over check flag.
// NES_Ver2: BKMODE, "block mode flag".
const SWIMMING_COUNTDOWN: usize = 0x2cb;
const TIMER_TAGALONG_REACQUIRE: usize = 0x2d2;
const SHARED_MESSAGE_TIMER: usize = 0x2cd;
const SWIM_STROKE_ANIM_STEP: usize = 0x2cc;
const TILE_INTERACTION_SHARED_FLAG: usize = 0x223;
const LINK_POSE_FOR_ITEM: usize = 0x2da;
const LINK_TRIGGERED_BY_WHIRLPOOL_SPRITE: usize = 0x2db;
const LINK_IS_BUNNY_MIRROR: usize = 0x2e0;
const LINK_BUNNY_TRANSFORM_TIMER: usize = 0x2e2;
// NES_Ver2: HLMKCT, pit/hole correction timer.
const ITEM_RECEIPT_METHOD: usize = 0x2e9;
const LINK_RECEIVEITEM_INDEX: usize = 0x2d8;
// NES_Ver2: ATMTTM, item holding timer.
const LINK_ITEM_HOLDING_TIMER: usize = 0x2d9;
const ITEM_PICKUP_IN_PROGRESS_FLAG: usize = 0x2ed;
const MESSAGE_OR_SPRITE_STATE_CACHE: usize = 0x2f0;
const LINK_WANT_MAKE_NOISE_WHEN_DASHED: usize = 0x2f8;
const LINK_IS_NEAR_MOVEABLE_STATUE: usize = 0x2fa;
const PLAYER_HANDLER_TIMER: usize = 0x300;
// NES_Ver2: PKYNOT, player key-not flag; Rust call sites use it to gate pit correction.
const PIT_CORRECTION_ACTIVE_FLAG: usize = 0x302;
const EQ_SELECTED_ROD: usize = 0x307;
const DUNG_FLOOR_X_VEL: usize = 0x312;
const LINK_IS_ON_LOWER_LEVEL_MIRROR: usize = 0x476;
// NES_Ver2: PYDMMD/PYDMFM, Y-button action mode and frame counter.
const STEP_COUNTER_FOR_SPIN_ATTACK: usize = 0x31d;
const SPIN_ATTACK_SOUND_LATCH: usize = 0x324;
const COUNTDOWN_FOR_BLINK: usize = 0x31f;
// NES_Ver2 swim RAM block: frame counter, mode, active flag, max speed, direction, acceleration.
const SWIM_STROKE_FRAME_COUNTER: usize = 0x326;
const LINK_MAYBE_SWIM_FASTER: usize = 0x32a;
const TILEDETECT_NORMAL_TILES: usize = 0x343;
const LINK_IS_IN_DEEP_WATER: usize = 0x345;
const LINK_FLAG_MOVING: usize = 0x34a;
const LINK_SWIM_HARD_STROKE: usize = 0x34f;
const LINK_DEBUG_VALUE_2: usize = 0x350;
const FLAG_FOR_BOOMERANG_IN_PLACE: usize = 0x35f;
const LINK_ELECTROCUTE_ON_TOUCH: usize = 0x360;
const LINK_ACTUAL_VEL_Z_MIRROR: usize = 0x362;
const LINK_ACTUAL_VEL_Z_COPY_MIRROR: usize = 0x363;
const LINK_Z_COORD_MIRROR: usize = 0x364;
const LINK_ACTUAL_VEL_Z_COPY: usize = 0x2c7;
const LINK_RECOILMODE_TIMER: usize = 0x2c6;
const LINK_TIMER_JUMP_LEDGE: usize = 0x375;
const LINK_COUNTDOWN_FOR_DASH: usize = 0x374;
const LINK_DASH_CTR: usize = 0x2f1;
const LINK_GIVE_DAMAGE: usize = 0x373;
// NES_Ver2: HIKUFG, "pull set flag".
const LINK_DISABLE_SPRITE_DAMAGE: usize = 0x37b;
const FLUTE_COUNTDOWN: usize = 0x3f0;
// NES_Ver2: BELFLG, moving-floor BG check flags.
// NES_Ver2: BOGNTM, hookshot/bowgun BG check-off timer.
const LINK_ON_CONVEYOR_BELT: usize = 0x3f3;
const LINK_TIMER_TEMPBUNNY: usize = 0x3f5;
const LINK_NEED_FOR_POOF_FOR_TRANSFORM: usize = 0x3f7;
const DUNG_QUADRANTS_VISITED: usize = 0x408;
// NES_Ver2: BG1MBF, "BG.1 move calc. buffer".
const SUPER_BOMB_INDICATOR_TIMER: usize = 0x4b4;
const SUPER_BOMB_INDICATOR_COUNTER: usize = 0x4b5;
// NES_Ver2: CWLFLG, crush-wall check/progress flag.
const ABOUT_TO_JUMP_OFF_LEDGE: usize = 0x47a;
// NES_Ver2: RESTSFG, restart check flag.
const RESTART_CHECK_FLAG: usize = 0x04aa;
const HUD_FLOOR_CHANGED_TIMER: usize = 0x04a0;
// NES_Ver2 WN* window/iris work RAM: X center, Y buffer, radius, and wipe state.
const DRAG_PLAYER_X: usize = 0x0b7c;
const DRAG_PLAYER_Y: usize = 0x0b7e;
const ARCHERY_GAME_HIT_COUNTER: usize = 0x0b88;
const ITEM_DROP_COUNTER: usize = 0x0b9b;
const ENHANCED_FEATURES0: usize = 0x064c;
const RAM_BUGS_FIXED: usize = 0x064a;
const BUGFIX_POLY_RENDERER: u8 = 1;
const BUGFIX_LATEST: u8 = 1;
const FEATURES0_SKIP_INTRO_ON_KEYPRESS: u32 = 128;
const LINK_X_COORD_PREV: usize = 0x0fc2;
const LINK_Y_COORD_PREV: usize = 0x0fc4;
const ALT_SPRITES_FLAG: usize = 0x0ffa;
const CUR_OBJECT_INDEX: usize = 0x0fa0;
const ANCILLA_AUX_TIMER: usize = 0x3b1;
const ANCILLA_Y_LO: usize = 0x0bfa;
const ANCILLA_Y_HI: usize = 0x0c0e;
const ANCILLA_X_HI: usize = 0x0c18;
const ANCILLA_X_VEL: usize = 0x0c2c;
const OVERWORLD_SPRITE_WAS_LOADED: usize = 0x1ef80;
const EXTENDED_OAM: usize = 0x0a00;
const LINK_ITEM_BOW: usize = 0x0f340;
const LINK_ITEM_BOMBS: usize = 0x0f343;
const LINK_ITEM_BOTTLE_INFO: usize = 0x0f35c;
const LINK_ITEM_FLIPPERS: usize = 0x0f356;
const LINK_ITEM_MOON_PEARL: usize = 0x0f357;
const LINK_RUPEES_GOAL: usize = 0x0f360;
const LINK_MAGIC_POWER: usize = 0x0f36e;
const LINK_NUM_KEYS: usize = 0x0f36f;
const LINK_HEARTS_FILLER: usize = 0x0f372;
const LINK_MAGIC_FILLER: usize = 0x0f373;
const LINK_BOMB_FILLER: usize = 0x0f375;
const LINK_ARROW_REFILL_COUNTER: usize = 0x0f376;
const LINK_NUM_ARROWS: usize = 0x0f377;
const LINK_MAGIC_CONSUMPTION: usize = 0x0f37b;
const NUMBER_OF_TIMES_HURT_BY_SPRITES: usize = 0x0cfc;
const SAVE_DUNG_INFO: usize = 0x0f000;
const PEG_TILE_GFX_BUFFER: usize = 0xb340;
// Reuses NES_Ver2 SPYPS as the low byte of a prison soldier X sentinel.
const OVERWORLD_MAP_STATE: usize = 0x200;
// NES_Ver2: OPTHPT/OPTBPT, option head/body DMA pointers.
const RAW_SFX_PAN_VALUE: usize = 0x0cf8;
const SPRITE_FLAGS5: usize = 0x0be0;
const SPRITE_DEFL_BITS: usize = 0x0caa;
const SPRITE_X_LO: usize = 0x0d10;
const SPRITE_Y_VEL: usize = 0x0d40;
const SPRITE_X_VEL: usize = 0x0d50;
const SPRITE_AI_STATE: usize = 0x0d80;
const SPRITE_A: usize = 0x0d90;
const SPRITE_STATE: usize = 0x0dd0;
const SPRITE_DELAY_MAIN: usize = 0x0df0;
const SPRITE_TYPE: usize = 0x0e20;
const SPRITE_E: usize = 0x0e90;
const SPRITE_PAUSE: usize = 0x0f00;
const SPRITE_OAM_FLAGS: usize = 0x0f50;
const OVERLORD_GEN1: usize = 0x0b28;
const OVERLORD_GEN2: usize = 0x0b30;
const REPULSESPARK_TIMER: usize = 0x0fac;
const BLIND_HEAD_ANIM_COUNTER: usize = 0x0b69;
// NES_Ver2: MEMSTT, bird-travel status.
const BEAMOS_X_HI: usize = 0x1fe00;
const LINK_DMA_SOURCE_OFFSET: usize = 0x0c00f;
const LINK_DMA_COUNTDOWN: usize = 0x0c013;
const DUNG_WANT_LIGHTS_OUT: usize = 0x0c005;
const DUNG_WANT_LIGHTS_OUT_COPY: usize = 0x0c006;
const AGAHNIM_PAL_SETTING: usize = 0x0c019;
const DEBUG_ROOM_BOUNDS_TOP: usize = 0x600;
const LINK_Y_COORD_CACHED: usize = 0x0c184;
const LINK_X_COORD_CACHED: usize = 0x0c186;
const UP_DOWN_SCROLL_TARGET_CACHED: usize = 0x0c190;
const LEFT_RIGHT_SCROLL_TARGET_END_CACHED: usize = 0x0c196;
const CAMERA_Y_COORD_SCROLL_LOW_CACHED: usize = 0x0c198;
const QUADRANT_FULLSIZE_Y_CACHED: usize = 0x0c19d;
const LINK_QUADRANT_Y_CACHED: usize = 0x0c19f;
const LINK_DIRECTION_FACING_CACHED: usize = 0x0c1a6;
const LINK_IS_ON_LOWER_LEVEL_CACHED: usize = 0x0c1a7;
const IS_STANDING_IN_DOORWAY_CACHED: usize = 0x0c1a9;
const DUNG_CUR_FLOOR_CACHED: usize = 0x0c1aa;
const AUX_BG_SUBSET_0: usize = 0x0c2f8;
const AUX_PALETTE_BUFFER: usize = 0x0c300;
const MAIN_PALETTE_BUFFER: usize = 0x0c500;
const HUD_TILE_INDICES_BUFFER: usize = 0x0c700;
const OAM_BUF: usize = 0x0800;
const BYTEWISE_EXTENDED_OAM: usize = 0x0a20;
const SELECTED_SAVE_SLOT_X2: usize = 0x1ffe;
const FOLLOWER_INDICATOR: usize = 0x0f3cc;
const POLYHEDRAL_BUFFER: usize = 0xe800;

const GRAPHICS_HALF_SLOT_PACKS: [u8; 20] =
    [1, 1, 8, 8, 9, 9, 2, 2, 2, 2, 3, 3, 4, 4, 5, 5, 8, 8, 8, 8];

const PALETTE_MAIN_SPRITE_SNES_ADDR: u32 = 0x9bd218;
const PALETTE_ARMOR_AND_GLOVES_SNES_ADDR: u32 = 0x9bd308;
const PALETTE_SPRITE_AUX3_SNES_ADDR: u32 = 0x9bd39e;
const PALETTE_MISC_SPRITE_INDOORS_SNES_ADDR: u32 = 0x9bd446;
const PALETTE_SPRITE_AUX1_SNES_ADDR: u32 = 0x9bd4e0;
const PALETTE_SWORD_SNES_ADDR: u32 = 0x9bd630;
const PALETTE_SHIELD_SNES_ADDR: u32 = 0x9bd648;
const PALETTE_DUNGEON_BG_MAIN_SNES_ADDR: u32 = 0x9bd734;
const PALETTE_PALACE_MAP_SPRITE_SNES_ADDR: u32 = 0x9bd70a;
const PALETTE_PALACE_MAP_BG_SNES_ADDR: u32 = 0x9be544;
const PALETTE_OVERWORLD_BG_MAIN_SNES_ADDR: u32 = 0x9be6c8;
const PALETTE_OVERWORLD_BG_AUX12_SNES_ADDR: u32 = 0x9be86c;
const PALETTE_OVERWORLD_BG_AUX3_SNES_ADDR: u32 = 0x9be604;
const HUD_PALETTE_SNES_ADDR: u32 = 0x9bd660;

const DUNGEON_DRAW_OBJECT_OFFSETS_BG1: [u8; 33] = [
    0, 0x20, 0x7e, 2, 0x20, 0x7e, 4, 0x20, 0x7e, 6, 0x20, 0x7e, 0x80, 0x20, 0x7e, 0x82, 0x20, 0x7e,
    0x84, 0x20, 0x7e, 0x86, 0x20, 0x7e, 0, 0x21, 0x7e, 0x80, 0x21, 0x7e, 0, 0x22, 0x7e,
];
const DUNGEON_QUADRANT_OFFSETS: [usize; 4] = [0x0000, 0x0040, 0x1000, 0x1040];
const DOOR_TYPE_REGULAR: u8 = 0;
const DOOR_TYPE_EXIT_TO_OW: u8 = 18;
const DOOR_TYPE_SHUTTERS_TWO_WAY: u8 = 24;
const DOOR_TYPE_THRONE_ROOM: u8 = 20;
const DOOR_TYPE_SLASHABLE: u8 = 50;
const DOOR_TYPE_36: u8 = 54;
const DOOR_TYPE_38: u8 = 56;
const DOOR_POSITION_UP: [u16; 12] = [
    0x21c, 0x23c, 0x25c, 0x39c, 0x3bc, 0x3dc, 0x121c, 0x123c, 0x125c, 0x139c, 0x13bc, 0x13dc,
];
const DOOR_POSITION_DOWN: [u16; 12] = [
    0xd1c, 0xd3c, 0xd5c, 0xb9c, 0xbbc, 0xbdc, 0x1d1c, 0x1d3c, 0x1d5c, 0x1b9c, 0x1bbc, 0x1bdc,
];
const DOOR_TYPE_SRC_UP: [u16; 52] = [
    0x2716, 0x272e, 0x272e, 0x2746, 0x2746, 0x2746, 0x2746, 0x2746, 0x2746, 0x275e, 0x275e, 0x275e,
    0x275e, 0x2776, 0x278e, 0x27a6, 0x27be, 0x27be, 0x27d6, 0x27d6, 0x27ee, 0x2806, 0x2806, 0x281e,
    0x2836, 0x2836, 0x2836, 0x2836, 0x284e, 0x2866, 0x2866, 0x2866, 0x2866, 0x287e, 0x2896, 0x28ae,
    0x28c6, 0x28de, 0x28f6, 0x28f6, 0x28f6, 0x290e, 0x2926, 0x2958, 0x2978, 0x2990, 0x2990, 0x2990,
    0x2990, 0x29a8, 0x29c0, 0x29d8,
];
const DOOR_TYPE_SRC_DOWN: [u16; 48] = [
    0x29f0, 0x2a08, 0x2a08, 0x2a20, 0x2a20, 0x2a20, 0x2a20, 0x2a20, 0x2a20, 0x2a38, 0x2a38, 0x2a38,
    0x2a38, 0x2a50, 0x2a68, 0x2a80, 0x2a98, 0x2a98, 0x2a98, 0x2a98, 0x2a98, 0x2ab0, 0x2ac8, 0x2ae0,
    0x2af8, 0x2af8, 0x2af8, 0x2af8, 0x2b10, 0x2b28, 0x2b28, 0x2b28, 0x2b28, 0x2b40, 0x2b58, 0x2b70,
    0x2b88, 0x2ba0, 0x2bb8, 0x2bb8, 0x2bb8, 0x2bd0, 0x2be8, 0x2c1a, 0x2c3a, 0x2c52, 0x2c6a, 0x2c6a,
];
const UPLOAD_BG_SRCS: [usize; 16] = [
    0x0000, 0x1000, 0x0000, 0x0040, 0x0040, 0x1040, 0x1000, 0x1040, 0x1000, 0x0000, 0x0040, 0x0000,
    0x1040, 0x0040, 0x1040, 0x1000,
];
const UPLOAD_BG_DSTS: [u8; 16] = [1, 5, 9, 13, 2, 6, 10, 14, 3, 7, 11, 15, 4, 8, 12, 16];
const NMI_VRAM_ADDRS: [usize; 35] = [
    0, 0, 4, 8, 12, 8, 12, 0, 4, 0, 8, 4, 12, 4, 12, 0, 8, 16, 20, 24, 28, 24, 28, 16, 20, 16, 24,
    20, 28, 20, 28, 16, 24, 96, 104,
];

fn full_tilemap_nmi_vram_region(target_page: u8) -> Option<(usize, usize)> {
    let destination = *NMI_VRAM_ADDRS.get(usize::from(target_page))? << 8;
    let end = destination.checked_add(FULL_TILEMAP_NMI_WORDS)?;
    (end <= 0x8000).then_some((destination, FULL_TILEMAP_NMI_WORDS))
}

const ATTRACT_LEGEND_TILEMAP_BYTES_0: [u8; 158] = [
    0x61, 0x65, 0x40, 0x28, 0, 0x35, 0x61, 0x85, 0x40, 0x28, 0x10, 0x35, 0x61, 0xa5, 0, 0x29, 1,
    0x35, 2, 0x35, 1, 0x35, 2, 0x35, 1, 0x35, 2, 0x35, 1, 0x35, 2, 0x35, 1, 0x35, 3, 0x31, 3, 0x71,
    2, 0x35, 1, 0x35, 2, 0x35, 1, 0x35, 2, 0x35, 1, 0x35, 2, 0x35, 1, 0x35, 2, 0x35, 1, 0x35, 0x61,
    0xc5, 0, 0x29, 0x11, 0x35, 0x12, 0x35, 0x11, 0x35, 0x12, 0x35, 0x11, 0x35, 0x12, 0x35, 0x11,
    0x35, 0x12, 0x35, 0x11, 0x35, 0x13, 0x35, 0x13, 0x75, 0x12, 0x35, 0x11, 0x35, 0x12, 0x35, 0x11,
    0x35, 0x12, 0x35, 0x11, 0x35, 0x12, 0x35, 0x11, 0x35, 0x12, 0x35, 0x11, 0x35, 0x61, 0xe5, 0,
    0x29, 0x20, 0x35, 0x21, 0x35, 0x20, 0x35, 0x21, 0x35, 0x20, 0x35, 0x21, 0x35, 0x20, 0x35, 0x21,
    0x35, 0x20, 0x35, 0x21, 0x35, 0x20, 0x35, 0x21, 0x35, 0x20, 0x35, 0x21, 0x35, 0x20, 0x35, 0x21,
    0x35, 0x20, 0x35, 0x21, 0x35, 0x20, 0x35, 0x21, 0x35, 0x20, 0x35, 0x62, 5, 0x40, 0x28, 0, 0xb5,
    0xff, 0x61,
];

const ATTRACT_LEGEND_TILEMAP_BYTES_1: [u8; 238] = [
    0x61, 0x65, 0x40, 0x28, 0, 0x35, 0x61, 0x85, 0, 0x13, 0x10, 0x35, 0x4e, 0x75, 0x6e, 0x35, 0x10,
    0x35, 0x4e, 0x35, 0x10, 0x35, 0x4c, 0x35, 0x10, 0x35, 0x4e, 0x75, 0x49, 0x35, 0x61, 0x8f, 0x40,
    8, 0x10, 0x35, 0x61, 0x94, 0, 0x0b, 0x4e, 0x75, 0x6e, 0x35, 0x10, 0x35, 0x4e, 0x35, 0x10, 0x35,
    0x4c, 0x35, 0x61, 0xa5, 0, 0x29, 0x5f, 0x75, 0x5e, 0x75, 0x7e, 0x35, 0x7f, 0x35, 0x5e, 0x35,
    0x5f, 0x35, 0x4d, 0x35, 0x5f, 0x75, 0x5e, 0x75, 0x4a, 0x35, 0x4b, 0x35, 0x10, 0x35, 0x49, 0x75,
    0x10, 0x35, 0x5f, 0x75, 0x5e, 0x75, 0x7e, 0x35, 0x7f, 0x35, 0x5e, 0x35, 0x5f, 0x35, 0x4d, 0x35,
    0x61, 0xc5, 0, 0x29, 0x50, 0x35, 0x51, 0x35, 0x52, 0x35, 0x53, 0x35, 0x54, 0x35, 0x55, 0x35,
    0x56, 0x35, 0x57, 0x35, 0x58, 0x35, 0x59, 0x35, 0x5a, 0x35, 0x5b, 0x35, 0x5c, 0x35, 0x5d, 0x35,
    0x50, 0x35, 0x51, 0x35, 0x52, 0x35, 0x53, 0x35, 0x54, 0x35, 0x55, 0x35, 0x56, 0x35, 0x61, 0xe5,
    0, 0x29, 0x60, 0x35, 0x61, 0x35, 0x62, 0x35, 0x63, 0x35, 0x64, 0x35, 0x65, 0x35, 0x66, 0x35,
    0x67, 0x35, 0x68, 0x35, 0x69, 0x35, 0x6a, 0x35, 0x6b, 0x35, 0x6c, 0x35, 0x6d, 0x35, 0x60, 0x35,
    0x61, 0x35, 0x62, 0x35, 0x63, 0x35, 0x64, 0x35, 0x65, 0x35, 0x66, 0x35, 0x62, 5, 0, 0x29, 0x70,
    0x35, 0x71, 0x35, 0x72, 0x35, 0x73, 0x35, 0x74, 0x35, 0x75, 0x35, 0x76, 0x35, 0x77, 0x35, 0x78,
    0x35, 0x79, 0x35, 0x7a, 0x35, 0x7b, 0x35, 0x7c, 0x35, 0x7d, 0x35, 0x70, 0x35, 0x71, 0x35, 0x72,
    0x35, 0x73, 0x35, 0x74, 0x35, 0x75, 0x35, 0x76, 0x35, 0xff, 0x61,
];

const ATTRACT_LEGEND_TILEMAP_BYTES_2: [u8; 200] = [
    0x61, 0x65, 0x40, 0x28, 0, 0x35, 0x61, 0x85, 0x40, 0x28, 0x10, 0x35, 0x61, 0xa5, 0, 0x1d, 0x22,
    0x35, 0x23, 0x35, 0x10, 0x35, 0x22, 0x35, 0x23, 0x35, 0x10, 0x35, 0x22, 0x35, 0x23, 0x35, 0x10,
    0x35, 0x22, 0x35, 0x23, 0x35, 0x10, 0x35, 0x10, 0x75, 0x23, 0x75, 0x22, 0x75, 0x61, 0xb4, 0x40,
    6, 0x10, 0x35, 0x61, 0xb8, 0, 3, 0x23, 0x75, 0x22, 0x75, 0x61, 0xc5, 0, 0x29, 4, 0x35, 5, 0x35,
    6, 0x35, 4, 0x35, 5, 0x35, 6, 0x35, 4, 0x35, 5, 0x35, 6, 0x35, 4, 0x35, 5, 0x35, 6, 0x35, 6,
    0x75, 5, 0x75, 4, 0x75, 0x10, 0x75, 0x23, 0x75, 0x22, 0x75, 6, 0x75, 5, 0x75, 4, 0x75, 0x61,
    0xe5, 0, 0x29, 0x14, 0x35, 0x15, 0x35, 0x16, 0x35, 0x14, 0x35, 0x15, 0x35, 0x16, 0x35, 0x14,
    0x35, 0x15, 0x35, 0x16, 0x35, 0x14, 0x35, 0x15, 0x35, 0x16, 0x35, 0x16, 0x75, 0x15, 0x75, 0x14,
    0x75, 6, 0x75, 5, 0x75, 4, 0x75, 0x16, 0x75, 0x15, 0x75, 0x14, 0x75, 0x62, 5, 0, 0x29, 0x24,
    0x35, 0x25, 0x35, 0x26, 0x35, 0x24, 0x35, 0x25, 0x35, 0x26, 0x35, 0x24, 0x35, 0x25, 0x35, 0x26,
    0x35, 0x24, 0x35, 0x25, 0x35, 0x26, 0x35, 0x26, 0x75, 0x25, 0x75, 0x24, 0x75, 0x26, 0x75, 0x25,
    0x75, 0x24, 0x75, 0x26, 0x75, 0x25, 0x75, 0x24, 0x75, 0xff, 0x61,
];

const ATTRACT_LEGEND_TILEMAP_BYTES_3: [u8; 266] = [
    0x61, 0x65, 0, 0x29, 0, 0x35, 0, 0x35, 0x1b, 0x35, 0x30, 0x35, 0x31, 0x35, 0x32, 0x35, 0, 0x35,
    0, 0x35, 0, 0x35, 0x33, 0x35, 0x41, 0x35, 0x41, 0x75, 0x33, 0x75, 0, 0x75, 0, 0x75, 0, 0x75,
    0x32, 0x75, 0x31, 0x75, 0x30, 0x75, 0x1b, 0x75, 0, 0x75, 0x61, 0x85, 0x40, 0x1e, 0x10, 0x35,
    0x61, 0x86, 0, 9, 0x34, 0x35, 0x0b, 0x35, 0x40, 0x35, 0x41, 0x35, 0x42, 0x35, 0x61, 0x95, 0, 9,
    0x42, 0x75, 0x41, 0x75, 0x40, 0x75, 0x0b, 0x75, 0x34, 0x75, 0x61, 0xa5, 0, 0x29, 0x43, 0x35,
    0x44, 0x35, 7, 0x35, 8, 0x35, 9, 0x35, 0x0a, 0x35, 0x10, 0x35, 0x0c, 0x35, 0x0d, 0x35, 0x0e,
    0x35, 0x0f, 0x35, 0x0f, 0x75, 0x0e, 0x75, 0x0d, 0x75, 0x0c, 0x75, 0x10, 0x75, 0x0a, 0x75, 9,
    0x75, 8, 0x75, 7, 0x75, 0x44, 0x75, 0x61, 0xc5, 0, 0x29, 0x35, 0x35, 0x36, 0x35, 0x17, 0x35,
    0x18, 0x35, 0x19, 0x35, 0x1a, 0x35, 0x10, 0x35, 0x1c, 0x35, 0x1d, 0x35, 0x1e, 0x35, 0x1f, 0x35,
    0x1f, 0x75, 0x1e, 0x75, 0x1d, 0x75, 0x1c, 0x75, 0x10, 0x75, 0x1a, 0x75, 0x19, 0x75, 0x18, 0x75,
    0x17, 0x75, 0x36, 0x75, 0x61, 0xe5, 0, 0x29, 0x45, 0x35, 0x46, 0x35, 0x27, 0x35, 0x28, 0x35,
    0x29, 0x35, 0x2a, 0x35, 0x2b, 0x35, 0x2c, 0x35, 0x2d, 0x35, 0x2e, 0x35, 0x2f, 0x35, 0x2f, 0x75,
    0x2e, 0x75, 0x2d, 0x75, 0x2c, 0x75, 0x2b, 0x75, 0x2a, 0x75, 0x29, 0x75, 0x28, 0x75, 0x27, 0x75,
    0x46, 0x75, 0x62, 5, 0, 0x29, 0x47, 0x35, 0x48, 0x35, 0x37, 0x35, 0x38, 0x35, 0x39, 0x35, 0x3a,
    0x35, 0x3b, 0x35, 0x3c, 0x35, 0x3d, 0x35, 0x3e, 0x35, 0x3f, 0x35, 0x3f, 0x75, 0x3e, 0x75, 0x3d,
    0x75, 0x3c, 0x75, 0x3b, 0x75, 0x3a, 0x75, 0x39, 0x75, 0x38, 0x75, 0x37, 0x75, 0x48, 0x75, 0xff,
    0,
];

const SIMPLE_HDMA_B_ADR_OFFSETS: [[u8; 4]; 8] = [
    [0, 0, 0, 0],
    [0, 1, 0, 1],
    [0, 0, 0, 0],
    [0, 0, 1, 1],
    [0, 1, 2, 3],
    [0, 1, 0, 1],
    [0, 0, 0, 0],
    [0, 0, 1, 1],
];
const SIMPLE_HDMA_TRANSFER_LENGTH: [usize; 8] = [1, 2, 2, 4, 4, 4, 2, 4];
const DMA_SAVELOAD_SLOT_SIZE: usize = snes::dma::DmaState::C_SAVELOAD_SIZE;
const PPU_SAVELOAD_SLOT_SIZE: usize = snes::ppu::PpuState::C_SAVELOAD_SIZE;
const APU_RAM_SAVELOAD_SIZE: usize = 0x10000;
const DSP_SAVELOAD_SIZE: usize = 3024;
const PPU_SIDE_SPACE_LIMIT: u16 = snes::consts::PPU_EXTRA_LEFT_RIGHT as u16;
const ATTRACT_BG_DMA_SETUP: [u8; 13] = [
    0x20, 0xff, 0x00, 0x50, 0x18, 0xe0, 0x50, 0x18, 0xe0, 1, 0xff, 0x00, 0,
];
const ATTRACT_TILEMAP_DMA_SETUP: [u8; 10] = [0x48, 0xff, 0x00, 0x30, 0x30, 0xd8, 1, 0xff, 0x00, 0];
const ENDING_HDMA_SETUP: [u8; 19] = [
    0x52, 0x00, 0x06, 8, 0xe2, 0x00, 8, 0x02, 0x06, 5, 0x04, 0x06, 0x10, 0x06, 0x06, 0x81, 0xe2,
    0x00, 0,
];
const SPOTLIGHT_INDIRECT_HDMA_SETUP: [u8; 7] = [0xf8, 0x00, 0x1b, 0xf8, 0xf0, 0x1b, 0];
const MAP_MODE_HDMA_SETUP_NEAR: [u8; 7] = [0xf0, 0x27, 0xdd, 0xf0, 0x07, 0xde, 0];
const MAP_MODE_HDMA_SETUP_FAR: [u8; 7] = [0xf0, 0xe7, 0xde, 0xf0, 0xc7, 0xdf, 0];
const ATTRACT_INDIRECT_HDMA_SETUP: [u8; 7] = [0xf0, 0x00, 0x1b, 0xf0, 0xe0, 0x1b, 0];
const PRAYING_SCENE_HDMA_SETUP: [u8; 7] = [0xf8, 0x00, 0x1b, 0xf8, 0xf0, 0x1b, 0];
const MAP_MODE_PERSPECTIVE_ZOOMS_NEAR: [u16; 240] = [
    375, 374, 373, 373, 372, 371, 371, 370, 369, 369, 368, 367, 367, 366, 365, 365, 364, 363, 363,
    361, 361, 360, 359, 359, 358, 357, 357, 356, 355, 355, 354, 354, 353, 352, 352, 351, 351, 350,
    349, 349, 348, 348, 347, 346, 346, 345, 345, 344, 343, 343, 342, 342, 341, 341, 340, 339, 339,
    338, 338, 337, 337, 336, 335, 335, 334, 334, 333, 333, 332, 332, 331, 331, 330, 330, 328, 327,
    327, 326, 326, 325, 325, 324, 324, 323, 323, 322, 322, 321, 321, 320, 320, 319, 319, 318, 318,
    317, 317, 316, 316, 315, 315, 314, 314, 313, 313, 312, 312, 311, 311, 310, 310, 309, 309, 309,
    308, 308, 307, 307, 306, 306, 305, 305, 304, 304, 303, 303, 303, 302, 302, 301, 301, 300, 300,
    299, 299, 299, 298, 298, 297, 297, 295, 295, 294, 294, 294, 293, 293, 292, 292, 292, 291, 291,
    290, 290, 289, 289, 289, 288, 288, 287, 287, 287, 286, 286, 285, 285, 285, 284, 284, 283, 283,
    283, 282, 282, 281, 281, 281, 280, 280, 279, 279, 279, 278, 278, 278, 277, 277, 276, 276, 276,
    275, 275, 275, 274, 274, 273, 273, 273, 272, 272, 272, 271, 271, 271, 270, 270, 269, 269, 269,
    268, 268, 268, 267, 267, 267, 266, 266, 266, 265, 265, 265, 264, 264, 264, 263, 263, 262, 262,
    262, 261, 261, 261, 260, 260, 260, 259, 259, 259, 258, 258,
];
const MAP_MODE_PERSPECTIVE_ZOOMS_FAR: [u16; 240] = [
    136, 136, 135, 135, 135, 135, 135, 134, 134, 134, 133, 133, 133, 133, 132, 132, 132, 132, 132,
    131, 131, 131, 130, 130, 130, 130, 130, 129, 129, 129, 129, 129, 128, 128, 128, 127, 127, 127,
    127, 127, 126, 126, 126, 126, 126, 125, 125, 125, 124, 124, 124, 124, 124, 124, 123, 123, 123,
    123, 123, 122, 122, 122, 121, 121, 121, 121, 121, 121, 120, 120, 120, 120, 120, 120, 119, 119,
    119, 118, 118, 118, 118, 118, 118, 117, 117, 117, 117, 117, 117, 116, 116, 116, 116, 115, 115,
    115, 115, 115, 115, 114, 114, 114, 114, 114, 114, 113, 113, 113, 113, 112, 112, 112, 112, 112,
    112, 112, 111, 111, 111, 111, 111, 111, 110, 110, 110, 110, 110, 109, 109, 109, 109, 109, 109,
    108, 108, 108, 108, 108, 108, 108, 107, 107, 107, 107, 107, 106, 106, 106, 106, 106, 106, 106,
    105, 105, 105, 105, 105, 105, 105, 104, 104, 104, 104, 104, 103, 103, 103, 103, 103, 103, 103,
    103, 102, 102, 102, 102, 102, 102, 102, 101, 101, 101, 101, 101, 101, 100, 100, 100, 100, 100,
    100, 100, 100, 99, 99, 99, 99, 99, 99, 99, 99, 98, 98, 98, 98, 98, 97, 97, 97, 97, 97, 97, 97,
    97, 97, 96, 96, 96, 96, 96, 96, 96, 96, 96, 95, 95, 95, 95, 95, 95, 95, 94, 94, 94, 94, 94, 94,
    94, 94, 94,
];

#[derive(Clone, Default)]
struct SimpleHdma {
    table: Option<Vec<u8>>,
    table_pos: usize,
    indir: Vec<u8>,
    indir_pos: usize,
    rep_count: u8,
    mode: u8,
    ppu_addr: u8,
    indir_bank: u8,
}

enum SaveLoadFunc<'a, 'b> {
    Save(&'a mut ByteArray),
    Load(&'a mut LoadFuncState<'b>),
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct StateRecorder {
    pub last_inputs: u16,
    pub frames_since_last: u32,
    pub total_frames: u32,
    pub replay_pos: u32,
    pub replay_pos_last_complete: u32,
    pub replay_frame_counter: u32,
    pub replay_next_cmd_at: u32,
    pub replay_cmd: u8,
    pub replay_mode: bool,
    pub log: ByteArray,
    pub base_snapshot: ByteArray,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StateRecoderMultiPatch {
    pub count: u32,
    pub addr: u32,
    pub vals: [u8; 256],
}

impl Default for StateRecoderMultiPatch {
    fn default() -> Self {
        Self {
            count: 0,
            addr: 0,
            vals: [0; 256],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveLoadCommand {
    Save = 0,
    Load = 1,
    Replay = 2,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct AssetPack {
    data: Vec<u8>,
    ranges: Vec<(usize, usize)>,
    #[serde(default)]
    names: Vec<String>,
    #[serde(skip)]
    tile_catalog: std::sync::OnceLock<Vec<[crate::tile_definition::NativeTile; 2]>>,
    #[serde(skip)]
    dialogue_source_ir_table:
        std::sync::OnceLock<Option<Vec<Vec<crate::dialogue_ir::DialogueIrOp>>>>,
}

impl AssetPack {
    const OVERWORLD_ATTRIBUTES_ASSET: usize = 163;

    fn parse(data: &[u8]) -> Result<Self, String> {
        if data.len() < 88 || &data[..16] != ASSET_SIGNATURE_PREFIX {
            return Err("invalid zelda3_assets.dat signature".to_string());
        }

        let count = read_le_u32(data, 80)? as usize;
        let key_sig_len = read_le_u32(data, 84)? as usize;
        let sizes_start = 88usize;
        let key_sig_start = sizes_start
            .checked_add(count.checked_mul(4).ok_or("asset count overflow")?)
            .ok_or("asset header overflow")?;
        let mut offset = key_sig_start
            .checked_add(key_sig_len)
            .ok_or("asset key signature overflow")?;
        if key_sig_start > data.len() || offset > data.len() {
            return Err("asset header extends past file".to_string());
        }
        let names = data[key_sig_start..offset]
            .split(|byte| *byte == 0)
            .filter(|name| !name.is_empty())
            .map(|name| String::from_utf8(name.to_vec()).map_err(|_| "asset name is not utf8"))
            .collect::<Result<Vec<_>, _>>()?;
        if names.len() != count {
            return Err(format!(
                "asset key signature has {} names, expected {count}",
                names.len()
            ));
        }

        let mut ranges = Vec::with_capacity(count);
        for i in 0..count {
            let size = read_le_u32(data, sizes_start + i * 4)? as usize;
            offset = (offset + 3) & !3;
            let end = offset.checked_add(size).ok_or("asset range overflow")?;
            if end > data.len() {
                return Err("asset range extends past file".to_string());
            }
            ranges.push((offset, end));
            offset = end;
        }

        let data = data.to_vec();
        let dialogue_source_ir_table =
            Self::parse_dialogue_source_ir_table_result(&data, &ranges, &names)?;
        if names.iter().any(|name| name == "kDialogue") && dialogue_source_ir_table.is_none() {
            return Err(format!(
                "asset pack contains kDialogue but is missing required {DIALOGUE_SOURCE_SIDECAR_ASSET_NAME}"
            ));
        }

        let tile_catalog = std::sync::OnceLock::from(Self::decode_tile_catalog(&data, &ranges));
        Ok(Self {
            data,
            ranges,
            names,
            tile_catalog,
            dialogue_source_ir_table: std::sync::OnceLock::from(dialogue_source_ir_table),
        })
    }

    fn from_data_ranges(data: Vec<u8>, ranges: Vec<(usize, usize)>) -> Self {
        Self::from_named_data_ranges(data, ranges, Vec::new())
    }

    fn from_named_data_ranges(
        data: Vec<u8>,
        ranges: Vec<(usize, usize)>,
        names: Vec<String>,
    ) -> Self {
        let dialogue_source_ir_table = Self::parse_dialogue_source_ir_table(&data, &ranges, &names);
        let tile_catalog = std::sync::OnceLock::from(Self::decode_tile_catalog(&data, &ranges));
        Self {
            data,
            ranges,
            names,
            tile_catalog,
            dialogue_source_ir_table: std::sync::OnceLock::from(dialogue_source_ir_table),
        }
    }

    fn asset(&self, index: usize) -> Option<&[u8]> {
        let (start, end) = *self.ranges.get(index)?;
        Some(&self.data[start..end])
    }

    fn asset_by_name(&self, name: &str) -> Option<&[u8]> {
        let index = self.names.iter().position(|candidate| candidate == name)?;
        self.asset(index)
    }

    fn dialogue_source_sidecar_in<'a>(
        data: &'a [u8],
        ranges: &[(usize, usize)],
        names: &[String],
    ) -> Result<Option<&'a [u8]>, String> {
        let Some(index) = names
            .iter()
            .position(|name| name == DIALOGUE_SOURCE_SIDECAR_ASSET_NAME)
        else {
            return Ok(None);
        };
        let (start, end) = *ranges
            .get(index)
            .ok_or_else(|| format!("{DIALOGUE_SOURCE_SIDECAR_ASSET_NAME} range is missing"))?;
        let asset = data
            .get(start..end)
            .ok_or_else(|| format!("{DIALOGUE_SOURCE_SIDECAR_ASSET_NAME} range is invalid"))?;
        let payload = asset
            .strip_prefix(DIALOGUE_SOURCE_SIDECAR_MAGIC)
            .ok_or_else(|| {
                format!("{DIALOGUE_SOURCE_SIDECAR_ASSET_NAME} has invalid semantic sidecar magic")
            })?;
        if payload.is_empty() {
            return Err(format!(
                "{DIALOGUE_SOURCE_SIDECAR_ASSET_NAME} has empty semantic sidecar payload"
            ));
        }
        Ok(Some(payload))
    }

    fn parse_dialogue_source_ir_table(
        data: &[u8],
        ranges: &[(usize, usize)],
        names: &[String],
    ) -> Option<Vec<Vec<crate::dialogue_ir::DialogueIrOp>>> {
        Self::parse_dialogue_source_ir_table_result(data, ranges, names)
            .ok()
            .flatten()
    }

    fn parse_dialogue_source_ir_table_result(
        data: &[u8],
        ranges: &[(usize, usize)],
        names: &[String],
    ) -> Result<Option<Vec<Vec<crate::dialogue_ir::DialogueIrOp>>>, String> {
        let Some(payload) = Self::dialogue_source_sidecar_in(data, ranges, names)? else {
            return Ok(None);
        };
        let table = bincode::deserialize(payload).map_err(|err| {
            format!("failed to deserialize {DIALOGUE_SOURCE_SIDECAR_ASSET_NAME}: {err}")
        })?;
        Ok(Some(table))
    }

    fn source_dialogue_ir_for_message(
        &self,
        message_id: u16,
    ) -> Option<Vec<crate::dialogue_ir::DialogueIrOp>> {
        let table = self
            .dialogue_source_ir_table
            .get_or_init(|| {
                Self::parse_dialogue_source_ir_table(&self.data, &self.ranges, &self.names)
            })
            .as_ref()?;
        table.get(usize::from(message_id)).cloned()
    }

    fn decode_tile_catalog(
        data: &[u8],
        ranges: &[(usize, usize)],
    ) -> Vec<[crate::tile_definition::NativeTile; 2]> {
        use crate::tile_definition::NativeTile;
        let bytes = ranges
            .get(Self::OVERWORLD_ATTRIBUTES_ASSET)
            .map(|&(start, end)| &data[start..end])
            .unwrap_or(&[]);
        (0..512)
            .map(|index| {
                let tile = NativeTile::from_cartridge(bytes.get(index).copied().unwrap_or(0));
                [tile, tile.with_cartridge_orientation(1)]
            })
            .collect()
    }

    fn outdoor_tile_definition(&self, map8: u16) -> crate::tile_definition::NativeTile {
        let catalog = self
            .tile_catalog
            .get_or_init(|| Self::decode_tile_catalog(&self.data, &self.ranges));
        catalog[(map8 & 0x01ff) as usize][((map8 >> 14) & 1) as usize]
    }

    fn asset_mut(&mut self, index: usize) -> Option<&mut [u8]> {
        if index == Self::OVERWORLD_ATTRIBUTES_ASSET {
            self.tile_catalog.take();
        }
        let (start, end) = *self.ranges.get(index)?;
        Some(&mut self.data[start..end])
    }
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct ZeldaState {
    pub ram: Vec<u8>,
    #[serde(default)]
    pub(crate) game_state: GameState,
    /// Declarative frame-based pacing for authentic ALttP text, wipe, and transition feel.
    #[serde(default)]
    pub pacing: crate::PacingState,
    pub sram: Vec<u8>,
    pub ppu: PpuState,
    /// Per-VRAM-slot logical CHR source bookkeeping for the modern renderer.
    #[serde(skip)]
    pub vram_chr_source: crate::chr_source::VramChrSourceTable,
    /// Raw source identity for authoring/preview tooling.
    #[serde(skip)]
    pub vram_chr_preview_source: crate::chr_source::VramChrSourceTable,
    /// Graphics pack last decompressed into the animated-tile buffer (0xa680).
    #[serde(skip)]
    pub animated_tile_pack: u16,
    /// Dynamic BG3 VWF glyph placements in message-buffer pixel space.
    #[serde(skip)]
    bg3_vwf_glyph_runs: Vec<Bg3VwfGlyphRun>,
    bg3_vwf_glyph_run_dialogue_offsets: Vec<u16>,
    #[serde(skip)]
    bg3_vwf_glyph_run_dialogue_message_id: u16,
    /// Published BG3 VWF glyph placements exposed to the renderer after NMI upload.
    #[serde(skip)]
    published_bg3_vwf_glyph_runs: Vec<Bg3VwfGlyphRun>,
    #[serde(skip)]
    published_bg3_vwf_glyph_run_dialogue_offsets: Vec<u16>,
    #[serde(skip)]
    published_dialogue_msg_read_pos: u16,
    #[serde(skip)]
    published_dialogue_message_id: u16,
    /// Carried Y register quirk from `Sprite_CheckDamageToPlayer` used by callers.
    #[serde(skip)]
    pub(crate) rom_damage_check_y_register: Option<u8>,
    pub dma: DmaState,
    pub frame_ctr_dbg: u32,
    #[serde(default)]
    previous_host_controller_input: u16,
    rom: Vec<u8>,
    assets: Option<AssetPack>,
    #[serde(default = "default_gloves_color")]
    gloves_color: [u16; 2],
    initialized: bool,
    apply_links_movement_to_camera_called: bool,
    pub wanted_zelda_features: u32,
    pub state_recorder: StateRecorder,
    dialogue_blk_index: usize,
    dialogue_font_blk_index: usize,
    dialogue_flags: u8,
    ending_coords: sprite::PrepOamCoordsRet,
    audio: audio::AudioState,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct PolyWorkMetrics {
    pub divide_calls: u32,
    pub divide_shifts: u32,
    pub faces: u32,
    pub visible_faces: u32,
    pub edge_segments: u32,
    pub scanlines: u32,
    pub span_words: u32,
}

const LINK_DMA_EXPANDED_HIGH_PLANES_START: usize = 0xbd40;
const LINK_DMA_EXPANDED_HIGH_PLANES_LEN: usize = 0x80;
const LINK_DMA_EXPANDED_HIGH_PLANES_HALF_LEN: usize = LINK_DMA_EXPANDED_HIGH_PLANES_LEN / 2;

fn default_gloves_color() -> [u16; 2] {
    [0x52f6, 0x0376]
}

fn wram_patch_addr(addr: usize) -> u32 {
    debug_assert!(addr < WRAM_SIZE);
    addr as u32
}

macro_rules! zelda_ppu_scroll_copy_methods {
    (
        $(
            fn $name:ident($($arg:ident: $ty:ty),*);
        )*
    ) => {
        $(
            pub(crate) fn $name(&mut self, $($arg: $ty),*) {
                self.ppu_scroll_copy_mut().$name($($arg),*);
            }
        )*
    };
}

macro_rules! zelda_world_camera_boundary_methods {
    (
        $(
            fn $name:ident($($arg:ident: $ty:ty),*) $(-> $ret:ty)?;
        )*
    ) => {
        $(
            pub(crate) fn $name(&mut self, $($arg: $ty),*) $(-> $ret)? {
                self.world_camera_boundaries_mut().$name($($arg),*)
            }
        )*
    };
}

macro_rules! zelda_bridge_accessors {
    (
        $(
            $vis:vis fn $name:ident() -> $bridge:ident { $($target:tt)+ }
        )*
    ) => {
        $(
            $vis fn $name(&mut self) -> $bridge<'_> {
                $bridge::new(&mut self.$($target)+, &mut self.ram)
            }
        )*
    };
}

impl ZeldaState {
    /// Single definition of regression state (ledger schema 3, state domain v2).
    /// Hashes WRAM and SRAM, then explicit native owners/control fields using
    /// fixed-width little-endian bincode streamed into FNV-1a (no allocation).
    /// This is deliberately not a checkpoint or a hash of Rust memory layout.
    /// Excludes immutable assets/ROM, PPU/display queues, audio internals and
    /// most serde-skipped timing continuations. PCM is checked by the ledger.
    /// WRAM-backed native mirrors are excluded regardless of their refresh timing.
    pub fn canonical_state_hash(&self) -> u64 {
        struct Digest(u64);
        impl std::io::Write for Digest {
            fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
                for &byte in bytes {
                    self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(0x100000001b3);
                }
                Ok(bytes.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        use std::io::Write;
        let mut digest = Digest(0xcbf29ce484222325);
        digest.write_all(b"zelda3-state-v2").unwrap();
        digest.write_all(&self.wram_image()).unwrap();
        digest.write_all(&self.sram).unwrap();
        bincode::serialize_into(
            &mut digest,
            &(
                self.initialized,
                self.apply_links_movement_to_camera_called,
                self.wanted_zelda_features,
                self.previous_host_controller_input,
                self.dialogue_blk_index as u64,
                self.dialogue_font_blk_index as u64,
                self.dialogue_flags,
                &self.pacing,
                self.gloves_color,
            ),
        )
        .expect("regression state serialization");
        self.game_state.hash_non_wram_fields(&mut digest);
        digest.0
    }

    /// Player compatibility operations borrow only their remaining WRAM domain.
    pub(crate) fn follower_link_state_mut(&mut self) -> NativeFollowerLinkBridgeMut<'_> {
        NativeFollowerLinkBridgeMut::new(&mut self.game_state.player.follower_link, &mut self.ram)
    }

    pub(crate) fn player_magic_mut(&mut self) -> crate::game_state::NativePlayerMagicBridgeMut<'_> {
        // Preserve the former player entry observation while its raw writers remain.
        self.game_state.player.follower_link = FollowerLinkState::load_from_ram(&self.ram);
        crate::game_state::NativePlayerMagicBridgeMut::new(
            &mut self.game_state.inventory.player_resources.magic,
            &mut self.ram,
        )
    }

    zelda_bridge_accessors! {
        pub(crate) fn enhanced_features_mut() -> NativeEnhancedFeaturesBridgeMut {
            game_state.enhanced_features
        }
        pub(crate) fn special_exit_position_mut() -> NativeSpecialExitPositionBridgeMut {
            game_state.player.special_exit_position
        }
        pub(crate) fn swim_acceleration_mut() -> NativeSwimAccelerationBridgeMut {
            game_state.player.swim_acceleration
        }
        pub(crate) fn bg1_move_calc_mut() -> NativeBg1MovementAccumulatorBridgeMut {
            game_state.player.bg1_movement_accumulator
        }
        pub(crate) fn tile_detect_position_mut() -> NativeTileDetectionBridgeMut {
            game_state.player.tile_detection
        }
        pub(crate) fn ppu_scroll_copy_mut() -> NativePpuScrollCopyBridgeMut {
            game_state.display.ppu_scroll_copy
        }
        pub(crate) fn attract_scene_mut() -> NativeAttractSceneBridgeMut {
            game_state.ending.attract_scene
        }
        pub(crate) fn dialogue_message_index_mut() -> NativeDialogueMessageIndexBridgeMut {
            game_state.messaging.dialogue_message_index
        }
        pub(crate) fn multiselect_choice_mut() -> NativeMultiselectChoiceBridgeMut {
            game_state.messaging.multiselect_choice
        }
        pub(crate) fn pushed_block_mut() -> NativePushedBlockBridgeMut {
            game_state.player.pushed_block
        }
        pub(crate) fn inventory_items_mut() -> NativeInventoryItemsBridgeMut {
            game_state.inventory.items
        }
        pub(crate) fn player_resources_mut() -> NativePlayerResourcesBridgeMut {
            game_state.inventory.player_resources
        }
        fn world_location_mut() -> NativeWorldLocationBridgeMut {
            game_state.world.location
        }
        pub(crate) fn world_scroll_mut() -> NativeWorldScrollBridgeMut {
            game_state.world.scroll
        }
        pub(crate) fn world_palette_theme_mut() -> NativeWorldPaletteThemeBridgeMut {
            game_state.world.palette_theme
        }
        pub(crate) fn world_region_mut() -> NativeWorldRegionBridgeMut {
            game_state.world.region
        }
        pub(crate) fn world_transient_mut() -> NativeWorldTransientBridgeMut {
            game_state.world.transient
        }
        pub(crate) fn overworld_map_ui_mut() -> NativeOverworldMapUiBridgeMut {
            game_state.world.overworld.map_ui
        }
        pub(crate) fn overworld_map_zoom_mut() -> NativeOverworldMapZoomBridgeMut {
            game_state.world.overworld.map_zoom
        }
        pub(crate) fn overworld_screen_size_mut() -> NativeOverworldScreenSizeBridgeMut {
            game_state.world.overworld.screen_size
        }
        pub(crate) fn overworld_scroll_delta_mut() -> NativeOverworldScrollDeltaBridgeMut {
            game_state.world.overworld.scroll_delta
        }
        pub(crate) fn overworld_entrance_mut() -> NativeOverworldEntranceBridgeMut {
            game_state.world.overworld.entrance
        }
        pub(crate) fn overworld_exit_mut() -> NativeOverworldExitBridgeMut {
            game_state.world.overworld.exit
        }
        pub(crate) fn overworld_transition_mut() -> NativeOverworldTransitionBridgeMut {
            game_state.world.overworld.transition
        }
        fn attract_vram_destination_bridge_mut() -> NativeAttractVramDestinationBridgeMut {
            game_state.display
        }
        pub(crate) fn display_core_mut() -> NativeDisplayStateBridgeMut {
            game_state.display
        }
        pub(crate) fn dungeon_secret_scratch_mut() -> NativeDungeonSecretBridgeMut {
            game_state.dungeon_secret
        }
        pub(crate) fn temp_counter_mut() -> NativeScratchCounterBridgeMut {
            game_state.scratch_counter
        }
        pub(crate) fn overworld_event_info_mut() -> NativeOverworldEventInfoBridgeMut {
            game_state.world.overworld.event_info
        }
        fn overworld_config_table_mut() -> NativeOverworldConfigTableBridgeMut {
            game_state.world.overworld.config_table
        }
        pub(crate) fn palette_buffer_mut() -> NativePaletteBufferBridgeMut {
            game_state.display
        }
        pub(crate) fn palette_filter_mut() -> NativePaletteFilterBridgeMut {
            game_state.display
        }
        pub(crate) fn hud_mut() -> NativeHudStateBridgeMut {
            game_state.display
        }
        fn hud_inventory_order_bridge_mut() -> NativeHudInventoryOrderBridgeMut {
            game_state.display
        }
        pub(crate) fn archery_game_mut() -> NativeArcheryGameBridgeMut {
            game_state.archery_game
        }
        pub(crate) fn minigame_state_mut() -> NativeMinigameBridgeMut {
            game_state.minigame
        }
        pub(crate) fn sprite_battle_mut() -> NativeSpriteBattleBridgeMut {
            game_state.sprite_battle
        }
        fn shared_message_timer_bridge_mut() -> NativeSharedMessageTimerBridgeMut {
            game_state.messaging.shared_message_timer
        }
        fn intro_scene_bridge_mut() -> NativeIntroSceneBridgeMut {
            game_state.ending.intro_scene
        }
        fn ending_credit_bridge_mut() -> NativeEndingCreditBridgeMut {
            game_state.ending.credits
        }
        pub(crate) fn intro_sword_mut() -> NativeIntroSwordBridgeMut {
            game_state.intro_sword
        }
        pub(crate) fn room_bounds_mut() -> NativeRoomBoundsBridgeMut {
            game_state.world.room_bounds
        }
        fn vram_upload_mut() -> NativeVramUploadBufferBridgeMut {
            game_state.display
        }
        pub(crate) fn poly_runtime_mut() -> NativePolyRuntimeBridgeMut {
            game_state.poly.runtime
        }
        pub(crate) fn poly_projected_vertex_mut() -> NativePolyProjectedVerticesBridgeMut {
            game_state.poly.projected_vertices
        }
        pub(crate) fn poly_face_coords_mut() -> NativePolyFaceCoordsBridgeMut {
            game_state.poly.face_coords
        }
        pub(crate) fn poly_raster_edge_mut() -> NativePolyRasterEdgeBridgeMut {
            game_state.poly.raster_edge
        }
        pub(crate) fn effect_angle_scratch_mut() -> NativeEffectAngleScratchBridgeMut {
            game_state.effects.angle_scratch
        }
        pub(crate) fn quake_spell_scratch_mut() -> NativeQuakeSpellBridgeMut {
            game_state.effects.quake_spell
        }
        pub(crate) fn bombos_spell_scratch_mut() -> NativeBombosSpellBridgeMut {
            game_state.effects.bombos_spell
        }
        pub(crate) fn tower_seal_scratch_mut() -> NativeTowerSealBridgeMut {
            game_state.effects.tower_seal
        }
        pub(crate) fn blast_wall_scratch_mut() -> NativeBlastWallBridgeMut {
            game_state.effects.entrance_effects
        }
        pub(crate) fn skull_woods_fire_scratch_mut() -> NativeSkullWoodsFireBridgeMut {
            game_state.effects.entrance_effects
        }
        fn weather_vane_bridge_mut() -> NativeWeatherVaneBridgeMut {
            game_state.world.overworld.weather_vane
        }
        fn bird_travel_destination_bridge_mut() -> NativeBirdTravelDestinationBridgeMut {
            game_state.world.overworld.bird_travel_destinations
        }
        pub(crate) fn door_debris_mut() -> NativeDoorDebrisBridgeMut {
            game_state.sprites.ancilla_slots
        }
        pub(crate) fn digging_game_prize_mut() -> NativeDiggingGamePrizeBridgeMut {
            game_state.effects.digging_game_prize
        }
        pub(crate) fn dialogue_number_mut() -> NativeDialogueNumberBridgeMut {
            game_state.messaging.dialogue_number
        }
        pub(crate) fn messaging_state_mut() -> NativeMessagingRuntimeBridgeMut {
            game_state.messaging
        }
        pub(crate) fn messaging_text_mut() -> NativeDecodedMessageTextBridgeMut {
            game_state.messaging
        }
        fn messaging_render_buffer_mut() -> NativeMessagingRenderBufferBridgeMut {
            game_state.messaging.render_buffer
        }
        fn vwf_render_mut() -> NativeVwfRenderBridgeMut {
            game_state.messaging.vwf_render
        }
        pub(crate) fn dialogue_source_offset_mut() -> NativeDialogueSourceOffsetBridgeMut {
            game_state.messaging.dialogue_source_offset
        }
        fn select_file_menu_mut() -> NativeSelectFileMenuBridgeMut {
            game_state.messaging.select_file_menu
        }
        pub(crate) fn follower_state_mut() -> NativeFollowerRuntimeBridgeMut {
            game_state.sprites.follower_runtime
        }
        pub(crate) fn chain_chomp_history_mut() -> NativeChainChompHistoryBridgeMut {
            game_state.sprites.chain_chomp_history
        }
        pub(crate) fn maze_game_timer_mut() -> NativeMazeGameTimerBridgeMut {
            game_state.sprites.maze_game_timer
        }
        pub(crate) fn ether_orbit_mut() -> NativeEtherOrbitBridgeMut {
            game_state.sprites.ether_orbit
        }
        pub(crate) fn prize_drop_cycle_mut() -> NativePrizeDropCycleBridgeMut {
            game_state.sprites.prize_drop_cycle
        }
        pub(crate) fn dual_layer_tile_cache_mut() -> NativeDualLayerTileCacheBridgeMut {
            game_state.sprites.dual_layer_tile_cache
        }
        pub(crate) fn garnish_state_mut() -> NativeGarnishRuntimeBridgeMut {
            game_state.sprites.garnish_runtime
        }
        pub(crate) fn oam_state_mut() -> NativeOamStateBridgeMut {
            game_state.oam
        }
        fn overworld_sprite_presence_mut() -> NativeOverworldSpritePresenceBridgeMut {
            game_state.sprites.overworld_sprite_presence
        }
        pub(crate) fn memorized_tile_mut() -> NativeMemorizedTileBridgeMut {
            game_state.memorized_tiles
        }
        fn overworld_sprite_loaded_mut() -> NativeOverworldSpriteLoadedBridgeMut {
            game_state.sprites.overworld_sprite_loaded
        }
        fn trinexx_palette_bridge_mut() -> NativeTrinexxPaletteBridgeMut {
            game_state.display
        }
        pub(crate) fn spotlight_hdma_mut() -> NativeSpotlightHdmaBridgeMut {
            game_state.display.spotlight_hdma
        }
        pub(crate) fn water_hdma_window_mut() -> NativeWaterHdmaWindowBridgeMut {
            game_state.display
        }
        pub(crate) fn overworld_map16_mut() -> NativeOverworldMap16BridgeMut {
            game_state.world.overworld.map16
        }
    }

    /// Observe the live magic owner at the original cost-check boundary.
    pub(crate) fn magic_consumption_level(&mut self) -> u8 {
        let magic = &mut self.game_state.inventory.player_resources.magic;
        magic.consumption_level()
    }

    pub(crate) fn set_ambient_sound_effect(&mut self, value: u8) {
        self.game_state.system_signals.set_ambient_sound_effect(value);
    }

    pub(crate) fn set_sound_effect_1(&mut self, value: u8) {
        crate::types::ww_check(0x12e, 1, "sound_effect_1", u32::from(value));
        self.game_state.system_signals.set_sound_effect_1(value);
    }

    pub(crate) fn set_sound_effect_2(&mut self, value: u8) {
        self.game_state.system_signals.set_sound_effect_2(value);
    }

    pub(crate) fn set_msu_volume(&mut self, value: u8) {
        self.game_state.system_signals.set_msu_volume(value);
    }

    pub(crate) fn set_sound_effect_1_word(&mut self, value: u16) {
        self.game_state.system_signals.set_sound_effect_1_word(value);
    }

    pub(crate) fn set_ambient_sound_effect_word(&mut self, value: u16) {
        self.game_state.system_signals
            .set_ambient_sound_effect_word(value);
    }

    pub(crate) fn clear_sound_effect_1(&mut self) {
        self.game_state.system_signals.clear_sound_effect_1();
    }

    pub(crate) fn clear_sound_effect_2(&mut self) {
        self.game_state.system_signals.clear_sound_effect_2();
    }

    pub(crate) fn clear_ambient_sound_effect(&mut self) {
        self.game_state.system_signals.clear_ambient_sound_effect();
    }

    pub(crate) fn increment_hud_update_flag(&mut self) -> u8 {
        self.game_state.system_signals.increment_hud_update_flag()
    }

    pub(crate) fn clear_hud_update_flag(&mut self) {
        self.game_state.system_signals.clear_hud_update_flag();
    }

    pub(crate) fn set_bugs_fixed(&mut self, value: u8) {
        self.game_state.system_signals.set_bugs_fixed(value);
    }

    pub(crate) fn clear_game_over_check_flag(&mut self) {
        self.game_state.system_signals.clear_game_over_check_flag();
    }

    pub(crate) fn clear_restart_check_flag(&mut self) {
        self.game_state.system_signals.clear_restart_check_flag();
    }

    pub(crate) fn set_restart_check_flag(&mut self, value: u8) {
        self.game_state.system_signals.set_restart_check_flag(value);
    }

    pub(crate) fn increment_game_over_check_flag(&mut self) {
        self.game_state.system_signals.increment_game_over_check_flag();
    }

    fn set_compatibility_ram_byte(&mut self, offset: usize, value: u8) {
        self.write_wram_byte(offset, value);
    }

    zelda_ppu_scroll_copy_methods! {
        fn set_mapbak_tm(value: u8);
        fn set_mapbak_ts(value: u8);
        fn set_mapbak_tm_word(value: u16);
        fn set_bg1_h_high(value: u8);
        fn set_bg1_h_copy(value: u16);
        fn set_bg1_v_copy(value: u16);
        fn set_bg2_h_copy(value: u16);
        fn set_bg2_v_copy(value: u16);
        fn set_bg1_h_copy2(value: u16);
        fn set_bg1_v_copy2(value: u16);
        fn set_bg2_h_copy2(value: u16);
        fn set_bg2_v_copy2(value: u16);
        fn set_bg3_h_copy2(value: u16);
        fn set_bg3_v_copy2(value: u16);
        fn set_bg3_v_copy2_low(value: u8);
        fn set_mode7_center_x(value: u16);
        fn set_mode7_center_y(value: u16);
        fn set_bg1_h_live_and_copy(value: u16);
        fn set_bg1_v_live_and_copy(value: u16);
        fn set_bg2_h_live_and_copy(value: u16);
        fn set_bg2_v_live_and_copy(value: u16);
        fn set_bg1_bg2_h_live_and_copy(value: u16);
        fn set_bg1_bg2_v_live_and_copy(value: u16);
        fn set_bg1_bg2_live_and_copy(bg2_h: u16, bg2_v: u16, bg1_h: u16, bg1_v: u16);
        fn cache_bg2_live_scroll_from(bg2_h: u16, bg2_v: u16);
        fn save_special_exit_bg2_live_scroll();
        fn save_exit_bg2_live_scroll();
        fn restore_special_exit_bg2_scroll_to_all_layers();
        fn restore_exit_bg2_scroll_to_all_layers();
        fn set_map_backup_scrolls(bg1_h: u16, bg2_h: u16, bg1_v: u16, bg2_v: u16);
        fn add_bg1_h_copy_low(value: u8);
        fn add_bg1_v_copy_low(value: u8);
        fn add_bg2_v_copy_low(value: u8);
        fn subtract_bg2_h_copy_low(value: u8);
        fn add_bg2_h_copy2_signed(value: i8);
        fn add_bg2_v_copy2_signed(value: i8);
        fn add_bg3_v_copy2_signed(value: i8);
        fn clear_bg1_scroll_subpixels();
        fn add_bg1_h_live_subpixel(subpixel: u16, scroll: u16);
        fn add_bg1_v_live_subpixel(subpixel: u16, scroll: u16);
        fn subtract_bg1_v_live_subpixel(value: u32);
        fn add_bg1_h_copy2_subpixel(subpixel: u16, scroll: u16);
        fn add_bg1_v_copy2_subpixel(subpixel: u16, scroll: u16);
        fn subtract_bg1_v_copy2_subpixel(subpixel: u16, scroll: u16);
        fn set_bg1_h_subpixel(value: u16);
        fn set_bg1_v_subpixel(value: u16);
        fn step_bg2_h_copy2_toward_cached();
        fn step_bg2_v_copy2_toward_cached();
        fn add_bg2_h_copy2(value: u16);
        fn add_bg2_v_copy2(value: u16);
        fn add_bg2_copy2_for_axis_signed(vertical: bool, value: i16);
        fn copy_bg1_live_to_ppu_copy();
        fn copy_live_to_ppu_copy();
        fn copy_bg2_live_to_bg1_live();
        fn copy_bg2_h_live_to_bg1_h_live();
        fn set_mapbak_main_tile_theme_index(value: u8);
        fn set_mapbak_sprite_graphics_index(value: u8);
        fn set_mapbak_aux_tile_theme_index(value: u8);
        fn set_mapbak_bg1_x_offset(value: u16);
        fn set_mapbak_bg1_y_offset(value: u16);
        fn set_mapbak_cgwsel_word(value: u16);
        fn set_mapbak_hdmaen(value: u8);
    }

    pub(crate) fn multiselect_choice(&self) -> MultiselectChoiceRead<'_> {
        MultiselectChoiceRead::new(
            &self.game_state.messaging.multiselect_choice,
            &self.game_state.messaging.runtime,
        )
    }

    pub(crate) fn inventory_item(&self, index: usize) -> u8 {
        match index {
            3 => self.game_state.inventory.player_resources.bombs(),
            15 => self
                .game_state
                .inventory
                .player_resources
                .equipped_bottle_index(),
            _ => self.game_state.inventory.items.inventory_item(index),
        }
    }

    pub(crate) fn set_main_module(&mut self, value: u8) {
        self.game_state.frame.set_main_module(value);
    }

    pub(crate) fn set_main_module_word(&mut self, value: u16) {
        self.game_state.frame.set_main_module_word(value);
    }

    pub(crate) fn set_submodule(&mut self, value: u8) {
        self.game_state.frame.set_submodule(value);
    }

    #[track_caller]
    pub(crate) fn increment_submodule(&mut self) {
        self.game_state.frame.increment_submodule();
    }

    #[track_caller]
    pub(crate) fn decrement_submodule(&mut self) {
        self.game_state.frame.decrement_submodule();
    }

    #[track_caller]
    pub(crate) fn set_subsubmodule(&mut self, value: u8) {
        self.game_state.frame.set_subsubmodule(value);
    }

    #[track_caller]
    pub(crate) fn increment_subsubmodule(&mut self) {
        self.game_state.frame.increment_subsubmodule();
    }

    #[track_caller]
    pub(crate) fn decrement_subsubmodule(&mut self) {
        self.game_state.frame.decrement_subsubmodule();
    }

    pub(crate) fn set_frame_counter(&mut self, value: u8) {
        self.game_state.frame.set_frame_counter(value);
    }

    pub(crate) fn increment_frame_counter(&mut self) {
        self.game_state.frame.increment_frame_counter();
    }

    pub(crate) fn clear_modal_pause_flag(&mut self) {
        self.game_state.frame.clear_modal_pause_flag();
    }

    pub(crate) fn set_modal_pause_flag(&mut self, value: u8) {
        self.game_state.frame.set_modal_pause_flag(value);
    }

    pub(crate) fn increment_modal_pause_flag(&mut self) -> u8 {
        self.game_state.frame.increment_modal_pause_flag()
    }

    zelda_world_camera_boundary_methods! {
        fn set_camera_y_coord_scroll_low(value: u16);
        fn set_camera_y_coord_scroll_hi(value: u16);
        fn set_camera_x_coord_scroll_low(value: u16);
        fn set_camera_x_coord_scroll_hi(value: u16);
        fn add_camera_scroll_for_axis(horizontal: bool, delta: i16) -> u16;
        fn set_camera_scroll_from_link_for_axis(horizontal: bool, value: u16);
        fn set_up_down_scroll_target(value: u16);
        fn set_up_down_scroll_target_end(value: u16);
        fn set_left_right_scroll_target(value: u16);
        fn set_left_right_scroll_target_end(value: u16);
        fn cache_scroll_targets();
        fn cache_camera_scroll();
        fn restore_scroll_targets_from_cached();
        fn set_overworld_scroll_up_counter(value: u16);
        fn set_overworld_scroll_down_counter(value: u16);
        fn set_overworld_scroll_left_counter(value: u16);
        fn set_overworld_scroll_right_counter(value: u16);
        fn set_overworld_scroll_counter_for_axis(ya: usize, value: u16);
        fn clear_opposed_scroll_counters(ya: usize);
        fn set_opposed_scroll_counter_pair(ya: usize, value: u16);
        fn set_special_exit_room_bounds(y_start: u16, y_end: u16, x_start: u16, x_end: u16);
        fn save_exit_room_bounds(y_start: u16, y_end: u16, x_start: u16, x_end: u16);
        fn copy_spexit_scroll_targets();
        fn copy_spexit_scroll_counters();
        fn restore_spexit_scroll_targets();
        fn restore_spexit_scroll_counters();
        fn copy_exit_scroll_targets();
        fn copy_exit_scroll_counters();
        fn restore_exit_scroll_targets();
        fn restore_exit_scroll_counters();
        fn save_spexit_camera_coords();
        fn save_exit_camera_coords();
        fn restore_exit_camera_scroll();
        fn restore_special_exit_camera_scroll();
        fn restore_camera_y_from_cached_indoor();
        fn restore_camera_x_from_cached_indoor();
        fn update_camera_hi_outdoor();
    }

    pub(crate) fn set_rng_seed(&mut self, value: u8) {
        self.world_region_mut().set_rng_seed(value);
    }

    pub(crate) fn set_dark_world_region_index(&mut self, value: u8) {
        self.world_region_mut().set_dark_world_region_index(value);
    }

    pub(crate) fn set_which_entrance(&mut self, value: u8) {
        self.world_region_mut().set_which_entrance(value);
    }

    /// The ending's scene table stores `which_entrance` as a word; the high
    /// byte lands on the overworld hole-scan step, which has its own owner.
    pub(crate) fn set_which_entrance_word(&mut self, value: u16) {
        self.world_region_mut().set_which_entrance(value as u8);
        self.world_transient_mut()
            .set_overworld_hole_scan_step((value >> 8) as u8);
    }

    pub(crate) fn clear_overlay_index_word(&mut self) {
        self.world_region_mut().clear_overlay_index_word();
    }

    pub(crate) fn set_overlay_index_word(&mut self, value: u16) {
        self.world_region_mut().set_overlay_index_word(value);
    }

    pub(crate) fn set_overlay_high(&mut self, value: u8) {
        self.world_region_mut().set_overlay_high(value);
    }

    pub(crate) fn set_prev_screen_index_word(&mut self, value: u16) {
        self.world_region_mut().set_prev_screen_index_word(value);
    }

    pub(crate) fn set_ow_entrance_value(&mut self, value: u16) {
        self.world_region_mut().set_ow_entrance_value(value);
    }

    pub(crate) fn ow_entrance_value(&self) -> u16 {
        self.game_state.world.region.ow_entrance_value()
    }

    pub(crate) fn clear_custom_spell_animation(&mut self) {
        self.world_transient_mut().clear_custom_spell_animation();
    }

    pub(crate) fn set_custom_spell_animation_active(&mut self) {
        self.world_transient_mut()
            .set_custom_spell_animation_active();
    }

    pub(crate) fn set_flag_travel_bird(&mut self, value: u8) {
        // FLAG_TRAVEL_BIRD (0xaf4) is one byte but was modeled by TWO native fields:
        // world.travel_bird_flag (set here, no readers) and display.travel_bird_tile_offset
        // (read for the DMA tile source in misc.rs / has_travel_bird_tile_upload, and projected
        // LAST in GameState::write_to_ram). Writing world.travel_bird_flag let display's stale
        // copy re-project over the duck's per-frame cycling value (f533517, travel-bird duck).
        // Target the display field that actually owns the byte so the write survives.
        self.set_travel_bird_tile_offset(value);
    }

    pub(crate) fn clear_tile_interaction_shared_flag(&mut self) {
        self.world_transient_mut()
            .clear_tile_interaction_shared_flag();
    }

    pub(crate) fn clear_hud_floor_changed_timer(&mut self) {
        // HUD_FLOOR_CHANGED_TIMER (0x4a0) is owned by display.hud_tilemap (see
        // set_hud_floor_changed_timer / hud_floor_indicator), not world_transient. Clear the
        // low byte there so the write reaches RAM and is not re-clobbered by a stale projection.
        self.clear_floor_changed_timer_low();
    }

    pub(crate) fn cache_quadrant_fullsize_state(&mut self) {
        self.world_transient_mut().cache_quadrant_fullsize_state();
    }

    pub(crate) fn set_quadrant_fullsize_x(&mut self, value: u8) {
        self.world_transient_mut().set_quadrant_fullsize_x(value);
    }

    pub(crate) fn set_quadrant_fullsize_y(&mut self, value: u8) {
        self.world_transient_mut().set_quadrant_fullsize_y(value);
    }

    pub(crate) fn apply_reset_xy_quadrant_overrides(&mut self, reset_xy_flags: u16) {
        self.world_transient_mut()
            .apply_reset_xy_quadrant_overrides(reset_xy_flags);
    }

    pub(crate) fn set_overworld_map16_stripe_word(&mut self, index: usize, value: u16) {
        self.world_transient_mut()
            .set_overworld_map16_stripe_word(index, value);
    }

    pub(crate) fn birdtravel_status(&self) -> u8 {
        self.game_state.world.overworld.map_ui.birdtravel_status()
    }

    pub(crate) fn birdtravel_status_word(&self) -> u16 {
        self.game_state
            .world
            .overworld
            .map_ui
            .birdtravel_status_word()
    }

    pub(crate) fn set_birdtravel_status(&mut self, value: u8) {
        self.overworld_map_ui_mut().set_birdtravel_status(value);
    }

    pub(crate) fn set_birdtravel_status_word(&mut self, value: u16) {
        self.overworld_map_ui_mut()
            .set_birdtravel_status_word(value);
    }

    pub(crate) fn and_birdtravel_status(&mut self, value: u8) {
        self.overworld_map_ui_mut().and_birdtravel_status(value);
    }

    pub(crate) fn decrement_birdtravel_status(&mut self) {
        self.overworld_map_ui_mut().decrement_birdtravel_status();
    }

    pub(crate) fn increment_birdtravel_status(&mut self) {
        self.overworld_map_ui_mut().increment_birdtravel_status();
    }

    pub(crate) fn clear_bird_travel_stop_status(&mut self, slot: usize) {
        self.overworld_map_ui_mut()
            .clear_bird_travel_stop_status(slot);
    }

    pub(crate) fn increment_bird_travel_stop_status(&mut self, slot: usize) {
        self.overworld_map_ui_mut()
            .increment_bird_travel_stop_status(slot);
    }

    pub(crate) fn special_entrance_trigger(&self) -> u8 {
        self.game_state
            .world
            .overworld
            .entrance
            .special_entrance_trigger
    }

    pub(crate) fn set_special_entrance_trigger(&mut self, value: u8) {
        self.overworld_entrance_mut()
            .set_special_entrance_trigger(value);
    }

    pub(crate) fn clear_special_entrance_trigger(&mut self) {
        self.overworld_entrance_mut()
            .clear_special_entrance_trigger();
    }

    pub(crate) fn entrance_sequence_counter(&self) -> u8 {
        self.game_state.world.overworld.entrance.sequence_counter
    }

    pub(crate) fn set_entrance_sequence_counter(&mut self, value: u8) {
        self.overworld_entrance_mut().set_sequence_counter(value);
    }

    pub(crate) fn clear_entrance_sequence_counter(&mut self) {
        self.overworld_entrance_mut().clear_sequence_counter();
    }

    pub(crate) fn increment_entrance_sequence_counter(&mut self) -> u8 {
        self.overworld_entrance_mut().increment_sequence_counter()
    }

    pub(crate) fn decrement_entrance_sequence_counter(&mut self) -> u8 {
        self.overworld_entrance_mut().decrement_sequence_counter()
    }

    pub(crate) fn exit_screen_index(&self) -> u16 {
        self.game_state.world.overworld.exit.exit_screen
    }

    pub(crate) fn set_exit_screen_index(&mut self, value: u16) {
        self.overworld_exit_mut().set_exit_screen(value);
    }

    pub(crate) fn special_exit_screen_index(&self) -> u16 {
        self.game_state.world.overworld.exit.special_exit_screen
    }

    pub(crate) fn set_special_exit_screen_index(&mut self, value: u16) {
        self.overworld_exit_mut().set_special_exit_screen(value);
    }

    pub(crate) fn screen_transition_direction_bits(&self) -> u8 {
        self.game_state.world.overworld.transition.direction_bits()
    }

    pub(crate) fn screen_transition_direction_bits_word(&self) -> u16 {
        self.game_state
            .world
            .overworld
            .transition
            .direction_bits_word()
    }

    pub(crate) fn has_screen_transition_direction_bits(&self) -> bool {
        self.game_state
            .world
            .overworld
            .transition
            .has_direction_bits()
    }

    pub(crate) fn edge_transition_direction_bits(&self) -> u8 {
        self.game_state
            .world
            .overworld
            .transition
            .edge_direction_bits()
    }

    pub(crate) fn set_edge_transition_direction_bits(&mut self, value: u8) {
        self.overworld_transition_mut()
            .set_edge_direction_bits(value);
    }

    pub(crate) fn clear_edge_transition_direction_bits(&mut self) {
        self.overworld_transition_mut().clear_edge_direction_bits();
    }

    pub(crate) fn set_screen_transition_direction_bits(&mut self, value: u8) {
        self.overworld_transition_mut().set_direction_bits(value);
    }

    pub(crate) fn set_screen_transition_direction_bits_word(&mut self, value: u16) {
        self.overworld_transition_mut()
            .set_direction_bits_word(value);
    }

    pub(crate) fn clear_screen_transition_direction_bits(&mut self) {
        self.overworld_transition_mut().clear_direction_bits();
    }

    pub(crate) fn clear_screen_transition_direction_bits_word(&mut self) {
        self.overworld_transition_mut().clear_direction_bits_word();
    }

    pub(crate) fn and_screen_transition_direction_bits(&mut self, value: u8) {
        self.overworld_transition_mut().and_direction_bits(value);
    }

    pub(crate) fn or_screen_transition_direction_bits(&mut self, value: u8) {
        self.overworld_transition_mut().or_direction_bits(value);
    }

    pub(crate) fn transition_direction_enum(&self) -> u8 {
        self.game_state.world.overworld.transition.direction_enum()
    }

    pub(crate) fn set_transition_direction_enum(&mut self, value: u8) {
        self.overworld_transition_mut().set_direction_enum(value);
    }

    pub(crate) fn screen_transition(&self) -> u8 {
        self.game_state
            .world
            .overworld
            .transition
            .screen_transition()
    }

    pub(crate) fn set_screen_transition(&mut self, value: u8) {
        self.overworld_transition_mut().set_screen_transition(value);
    }

    pub(crate) fn set_screen_transition_word(&mut self, value: u16) {
        self.overworld_transition_mut()
            .set_screen_transition_word(value);
    }

    pub(crate) fn clear_screen_transition(&mut self) {
        self.overworld_transition_mut().clear_screen_transition();
    }

    pub(crate) fn transition_counter(&self) -> u8 {
        self.game_state
            .world
            .overworld
            .transition
            .transition_counter
    }

    pub(crate) fn set_transition_counter(&mut self, value: u8) {
        self.overworld_transition_mut()
            .set_transition_counter(value);
    }

    pub(crate) fn increment_transition_counter(&mut self) -> u8 {
        self.overworld_transition_mut()
            .increment_transition_counter()
    }

    pub(crate) fn previous_screen_transition(&self) -> u8 {
        self.game_state
            .world
            .overworld
            .transition
            .previous_screen_transition
    }

    pub(crate) fn set_previous_screen_transition(&mut self, value: u8) {
        self.overworld_transition_mut()
            .set_previous_screen_transition(value);
    }

    pub(crate) fn set_screen_brightness(&mut self, value: u8) {
        self.display_core_mut().set_screen_brightness(value);
    }

    pub(crate) fn increment_screen_brightness(&mut self) -> u8 {
        self.display_core_mut().increment_screen_brightness()
    }

    pub(crate) fn decrement_screen_brightness(&mut self) -> u8 {
        self.display_core_mut().decrement_screen_brightness()
    }

    pub(crate) fn set_core_update_disable_flag(&mut self, value: u8) {
        self.display_core_mut().set_core_update_disable_flag(value);
    }

    pub(crate) fn set_core_update_disable_flag_word(&mut self, value: u16) {
        self.display_core_mut()
            .set_core_update_disable_flag_word(value);
    }

    pub(crate) fn clear_core_update_disable_flag(&mut self) {
        self.display_core_mut().clear_core_update_disable_flag();
    }

    pub(crate) fn increment_core_update_disable_flag(&mut self) -> u8 {
        self.display_core_mut().increment_core_update_disable_flag()
    }

    pub(crate) fn set_bg_mode(&mut self, value: u8) {
        self.display_core_mut().set_bg_mode(value);
    }

    pub(crate) fn set_main_screen_layers(&mut self, value: u8) {
        self.display_core_mut().set_main_screen_layers(value);
    }

    pub(crate) fn and_main_screen_layers(&mut self, value: u8) {
        self.display_core_mut().and_main_screen_layers(value);
    }

    pub(crate) fn or_main_screen_layers(&mut self, value: u8) {
        self.display_core_mut().or_main_screen_layers(value);
    }

    pub(crate) fn set_sub_screen_layers(&mut self, value: u8) {
        self.display_core_mut().set_sub_screen_layers(value);
    }

    pub(crate) fn clear_sub_screen_layers_word(&mut self) {
        self.display_core_mut().clear_sub_screen_layers_word();
    }

    pub(crate) fn and_sub_screen_layers(&mut self, value: u8) {
        self.display_core_mut().and_sub_screen_layers(value);
    }

    pub(crate) fn or_sub_screen_layers(&mut self, value: u8) {
        self.display_core_mut().or_sub_screen_layers(value);
    }

    pub(crate) fn set_layer_masks_word(&mut self, value: u16) {
        self.display_core_mut().set_layer_masks_word(value);
    }

    pub(crate) fn set_irq_control_flag(&mut self, value: u8) {
        self.display_core_mut().set_irq_control_flag(value);
    }

    pub(crate) fn clear_irq_control_flag(&mut self) {
        self.display_core_mut().clear_irq_control_flag();
    }

    pub(crate) fn set_vertical_irq_trigger(&mut self, value: u8) {
        self.display_core_mut().set_vertical_irq_trigger(value);
    }

    pub(crate) fn advance_crystal_rotation_counter(&mut self, amount: u8) -> bool {
        self.display_core_mut()
            .advance_crystal_rotation_counter(amount)
    }

    pub(crate) fn set_mosaic_copy(&mut self, value: u8) {
        self.display_core_mut().set_mosaic_copy(value);
    }

    pub(crate) fn set_mosaic_copy_from_level_or(&mut self, mask: u8) {
        self.display_core_mut().set_mosaic_copy_from_level_or(mask);
    }

    pub(crate) fn set_mosaic_level(&mut self, value: u8) {
        self.display_core_mut().set_mosaic_level(value);
    }

    pub(crate) fn clear_mosaic_level(&mut self) {
        self.display_core_mut().clear_mosaic_level();
    }

    pub(crate) fn clear_mosaic_level_word(&mut self) {
        self.display_core_mut().clear_mosaic_level_word();
    }

    pub(crate) fn increment_mosaic_level_by(&mut self, value: u8) -> u8 {
        self.display_core_mut().increment_mosaic_level_by(value)
    }

    pub(crate) fn decrement_mosaic_level_by(&mut self, value: u8) -> u8 {
        self.display_core_mut().decrement_mosaic_level_by(value)
    }

    pub(crate) fn set_mosaic_target_level(&mut self, value: u8) {
        self.display_core_mut().set_mosaic_target_level(value);
    }

    pub(crate) fn set_mosaic_target_level_word(&mut self, value: u16) {
        self.display_core_mut().set_mosaic_target_level_word(value);
    }

    pub(crate) fn clear_mosaic_target_level(&mut self) {
        self.display_core_mut().clear_mosaic_target_level();
    }

    pub(crate) fn clear_mosaic_target_level_word(&mut self) {
        self.display_core_mut().clear_mosaic_target_level_word();
    }

    pub(crate) fn set_mosaic_direction(&mut self, value: u8) {
        self.display_core_mut().set_mosaic_direction(value);
    }

    pub(crate) fn clear_mosaic_direction(&mut self) {
        self.display_core_mut().clear_mosaic_direction();
    }


    pub(crate) fn reset_bg_tile_animation_countdown(&mut self, value: u16) {
        self.display_core_mut()
            .reset_bg_tile_animation_countdown(value);
    }


    pub(crate) fn set_animated_tile_data_source_address(&mut self, value: u16) {
        self.display_core_mut()
            .set_animated_tile_data_source_address(value);
    }

    pub(crate) fn initialized_animated_tile_data_source(&self) -> bool {
        self.game_state.display.has_animated_tile_data_source()
    }

    pub(crate) fn sprite_workspace_mut(&mut self) -> NativeSpriteWorkspaceBridgeMut<'_> {
        NativeSpriteWorkspaceBridgeMut::new(
            &mut self.game_state.sprites.workspace,
            &mut self.game_state.sprites.overworld_sprite_presence,
            &mut self.ram,
        )
    }

    pub(super) fn clear_attract_low_work_area(&mut self) {
        SystemWorkArea::clear_attract_low_work_area(&mut self.ram);
        self.sync_native_game_state_from_ram();
    }

    pub(super) fn restore_link_safe_return_position(&mut self) {
        self.follower_link_state_mut()
            .restore_position_from_safe_return();
    }

    pub(super) fn set_link_z_coord_mirror_low_ff(&mut self) {
        self.follower_link_state_mut().force_z_mirror_low_ff();
    }

    pub(crate) fn set_travel_bird_tile_offset(&mut self, value: u8) {
        self.display_core_mut().set_travel_bird_tile_offset(value);
    }

    zelda_bridge_accessors! {
        pub(crate) fn save_progress_mut() -> NativeSaveProgressBridgeMut {
            game_state.inventory.save_progress
        }
        pub(crate) fn mirror_warp_scratch_mut() -> NativeMirrorWarpBridgeMut {
            game_state.inventory.mirror_warp
        }
        pub(crate) fn dungeon_entrance_backup_mut() -> NativeDungeonEntranceBackupBridgeMut {
            game_state.dungeon.entrance_backup
        }
        pub(crate) fn dungeon_header_mut() -> NativeDungeonHeaderBridgeMut {
            game_state.dungeon.header
        }
        pub(crate) fn dungeon_key_slots_mut() -> NativeDungeonKeySlotsBridgeMut {
            game_state.inventory.dungeon_key_slots
        }
        pub(crate) fn dungeon_torch_mut() -> NativeDungeonTorchBridgeMut {
            game_state.dungeon.torch
        }
        pub(crate) fn dungeon_savegame_state_mut() -> NativeDungeonSavegameBridgeMut {
            game_state.dungeon.savegame_state
        }
    }

    zelda_bridge_accessors! {
        pub(crate) fn dungeon_bg2_attributes_mut() -> NativeDungeonBg2AttributeBridgeMut {
            game_state.dungeon.bg2_attributes
        }
        pub(crate) fn dungeon_stair_lists_mut() -> NativeDungeonStairListsBridgeMut {
            game_state.dungeon.stair_lists
        }
        pub(crate) fn dungeon_stair_movement_mut() -> NativeDungeonStairMovementBridgeMut {
            game_state.dungeon.stair_movement
        }
        pub(crate) fn dungeon_moving_floor_mut() -> NativeDungeonMovingFloorBridgeMut {
            game_state.dungeon.moving_floor
        }
        pub(crate) fn dungeon_room_tracking_mut() -> NativeDungeonRoomTrackingBridgeMut {
            game_state.dungeon.room_tracking
        }
        pub(crate) fn dungeon_object_tracking_mut() -> NativeDungeonObjectTrackingBridgeMut {
            game_state.dungeon.object_tracking
        }
        pub(crate) fn dungeon_doors_mut() -> NativeDungeonDoorBridgeMut {
            game_state.dungeon.doors
        }
        pub(crate) fn dungeon_room_load_mut() -> NativeDungeonRoomLoadBridgeMut {
            game_state.dungeon.room_load
        }
        pub(crate) fn dungeon_environment_mut() -> NativeDungeonEnvironmentBridgeMut {
            game_state.dungeon.environment
        }
        pub(crate) fn dungeon_room_tilemaps_mut() -> NativeDungeonRoomTilemapBridgeMut {
            game_state.dungeon.room_tilemaps
        }
        pub(crate) fn dungeon_room_items_mut() -> NativeDungeonRoomItemBridgeMut {
            game_state.dungeon.room_items
        }
        pub(crate) fn dungeon_room_effects_mut() -> NativeDungeonRoomEffectsBridgeMut {
            game_state.dungeon.room_effects
        }
        pub(crate) fn dungeon_room_parser_mut() -> NativeDungeonRoomParserBridgeMut {
            game_state.dungeon.room_parser
        }
        pub(crate) fn dungeon_room_doors_mut() -> NativeDungeonRoomDoorSetupBridgeMut {
            game_state.dungeon.door_setup
        }
        pub(crate) fn dungeon_room_runtime_mut() -> NativeDungeonRoomRuntimeBridgeMut {
            game_state.dungeon.room_runtime
        }
        pub(crate) fn dungeon_movable_blocks_mut() -> NativeDungeonMovableBlockBridgeMut {
            game_state.dungeon.movable_blocks
        }
        pub(crate) fn scratch_word_mut() -> NativeDungeonScratchWordBridgeMut {
            game_state.dungeon.scratch_word
        }
        pub(crate) fn ending_scratch_mut() -> NativeDungeonScratchWordBridgeMut {
            game_state.dungeon.scratch_word
        }
    }

    pub(crate) fn dungeon_map_mut(&mut self) -> NativeDungeonMapDisplayBridgeMut<'_> {
        NativeDungeonMapDisplayBridgeMut::new(&mut self.game_state.dungeon_map_display, &mut self.ram, self.game_state.frame.main_module)
    }

    pub(crate) fn save_load_scratch_mut(&mut self) -> NativeSaveLoadTransferBridgeMut<'_> {
        NativeSaveLoadTransferBridgeMut::new(&mut self.game_state.save_load_transfer, &mut self.ram, self.game_state.frame.main_module)
    }

    #[track_caller]
    pub(crate) fn set_main_color(&mut self, index: usize, value: u16) {
        self.palette_buffer_mut().set_main_color(index, value);
    }

    #[track_caller]
    pub(crate) fn set_aux_color(&mut self, index: usize, value: u16) {
        self.palette_buffer_mut().set_aux_color(index, value);
    }

    /// Palette word read from ROM or a palette asset (baked constant data).
    pub(crate) fn set_main_color_asset(&mut self, index: usize, value: u16) {
        self.palette_buffer_mut().set_main_color_asset(index, value);
    }

    pub(crate) fn set_aux_color_asset(&mut self, index: usize, value: u16) {
        self.palette_buffer_mut().set_aux_color_asset(index, value);
    }

    /// Literal constant the game writes (0 clears, white fills, fixed colors).
    pub(crate) fn set_main_color_constant(&mut self, index: usize, value: u16) {
        self.palette_buffer_mut()
            .set_main_color_constant(index, value);
    }

    pub(crate) fn set_aux_color_constant(&mut self, index: usize, value: u16) {
        self.palette_buffer_mut()
            .set_aux_color_constant(index, value);
    }

    /// Copy one palette word between shadow banks, mirroring provenance.
    pub(crate) fn copy_color(
        &mut self,
        from: (zelda3_palette::Bank, usize),
        to: (zelda3_palette::Bank, usize),
    ) {
        self.palette_buffer_mut().copy_color(from, to);
    }

    /// Swap two palette words within one shadow bank, mirroring provenance.
    pub(crate) fn swap_colors(
        &mut self,
        a: (zelda3_palette::Bank, usize),
        b: (zelda3_palette::Bank, usize),
    ) {
        self.palette_buffer_mut().swap_colors(a, b);
    }

    /// Apply one of the game's pure palette transforms to a main-bank word
    /// range, updating shadow, RAM, and mirror with the same math.
    pub(crate) fn transform_main_range(
        &mut self,
        from_word: usize,
        to_word: usize,
        transform: crate::game_state::PaletteTransform,
    ) {
        self.palette_buffer_mut()
            .transform_main_range(from_word, to_word, transform);
    }

    pub(crate) fn clear_main_full(&mut self) {
        self.palette_buffer_mut().clear_main_full();
    }

    pub(crate) fn copy_aux_visible_from_tagged(
        &mut self,
        palette: &[u8],
        source: crate::game_state::PaletteSliceSource,
    ) {
        self.palette_buffer_mut()
            .copy_aux_visible_from_tagged(palette, source);
    }

    pub(crate) fn copy_aux_full_from_tagged(
        &mut self,
        palette: &[u8],
        source: crate::game_state::PaletteSliceSource,
    ) {
        self.palette_buffer_mut()
            .copy_aux_full_from_tagged(palette, source);
    }

    pub(crate) fn copy_main_full_from_tagged(
        &mut self,
        palette: &[u8],
        source: crate::game_state::PaletteSliceSource,
    ) {
        self.palette_buffer_mut()
            .copy_main_full_from_tagged(palette, source);
    }

    pub(crate) fn set_sp0l(&mut self, value: u8) {
        self.palette_buffer_mut().set_sp0l(value);
    }

    pub(crate) fn set_sp5l(&mut self, value: u8) {
        self.palette_buffer_mut().set_sp5l(value);
    }

    pub(crate) fn set_sp6l(&mut self, value: u8) {
        self.palette_buffer_mut().set_sp6l(value);
    }

    pub(crate) fn set_bg_tile_animation_countdown(&mut self, value: u16) {
        self.palette_buffer_mut()
            .set_bg_tile_animation_countdown(value);
    }

    pub(crate) fn set_countdown(&mut self, value: u8) {
        self.palette_filter_mut().set_countdown(value);
    }

    pub(crate) fn increment_countdown(&mut self) {
        self.palette_filter_mut().increment_countdown();
    }

    pub(crate) fn decrement_countdown(&mut self) {
        self.palette_filter_mut().decrement_countdown();
    }

    pub(crate) fn set_countdown_word(&mut self, value: u16) {
        self.palette_filter_mut().set_countdown_word(value);
    }

    pub(crate) fn set_darkening_or_lightening_screen(&mut self, value: u8) {
        self.palette_filter_mut()
            .set_darkening_or_lightening_screen(value);
    }

    pub(crate) fn xor_darkening_or_lightening_screen(&mut self, value: u8) {
        self.palette_filter_mut()
            .xor_darkening_or_lightening_screen(value);
    }

    pub(crate) fn set_darkening_or_lightening_screen_word(&mut self, value: u16) {
        self.palette_filter_mut()
            .set_darkening_or_lightening_screen_word(value);
    }

    pub(crate) fn set_color_math_control(&mut self, value: u8) {
        self.palette_filter_mut().set_color_math_control(value);
    }

    pub(crate) fn set_fixed_color_red(&mut self, value: u8) {
        self.palette_filter_mut().set_fixed_color_red(value);
    }

    pub(crate) fn or_fixed_color_red(&mut self, value: u8) {
        self.palette_filter_mut().or_fixed_color_red(value);
    }

    pub(crate) fn subtract_fixed_color_red(&mut self, value: u8) {
        self.palette_filter_mut().subtract_fixed_color_red(value);
    }

    pub(crate) fn set_fixed_color_green(&mut self, value: u8) {
        self.palette_filter_mut().set_fixed_color_green(value);
    }

    pub(crate) fn or_fixed_color_green(&mut self, value: u8) {
        self.palette_filter_mut().or_fixed_color_green(value);
    }

    pub(crate) fn subtract_fixed_color_green(&mut self, value: u8) {
        self.palette_filter_mut().subtract_fixed_color_green(value);
    }

    pub(crate) fn set_fixed_color_blue(&mut self, value: u8) {
        self.palette_filter_mut().set_fixed_color_blue(value);
    }

    pub(crate) fn or_fixed_color_blue(&mut self, value: u8) {
        self.palette_filter_mut().or_fixed_color_blue(value);
    }

    pub(crate) fn subtract_fixed_color_blue(&mut self, value: u8) {
        self.palette_filter_mut().subtract_fixed_color_blue(value);
    }

    pub(crate) fn or_fixed_color_component(&mut self, index: usize, value: u8) {
        self.palette_filter_mut()
            .or_fixed_color_component(index, value);
    }

    pub(crate) fn hud_state(&self) -> HudStateRead<'_> {
        HudStateRead::new(
            &self.game_state.display.hud_runtime,
            &self.game_state.display.hud_tilemap,
        )
    }

    pub(crate) fn set_super_bomb_indicator_timer(&mut self, value: u8) {
        self.hud_mut().set_super_bomb_indicator_timer(value);
    }

    pub(crate) fn set_super_bomb_indicator_counter(&mut self, value: u8) {
        self.hud_mut().set_super_bomb_indicator_counter(value);
    }

    pub(crate) fn set_is_doing_heart_animation(&mut self, value: u8) {
        self.hud_mut().set_is_doing_heart_animation(value);
    }

    pub(crate) fn clear_is_doing_heart_animation(&mut self) {
        self.hud_mut().clear_is_doing_heart_animation();
    }

    pub(crate) fn set_heart_refill_countdown(&mut self, value: u8) {
        self.hud_mut().set_heart_refill_countdown(value);
    }

    pub(crate) fn set_heart_refill_anim_subpos(&mut self, value: u8) {
        self.hud_mut().set_heart_refill_anim_subpos(value);
    }

    pub(crate) fn set_flashing_circle_timer(&mut self, value: u8) {
        self.hud_mut().set_flashing_circle_timer(value);
    }

    pub(crate) fn set_prev_joypad_h(&mut self, value: u8) {
        self.hud_mut().set_prev_joypad_h(value);
    }

    pub(crate) fn clear_prev_joypad_h(&mut self) {
        self.hud_mut().clear_prev_joypad_h();
    }

    pub(crate) fn set_equipment_menu_exit_state(&mut self, value: u8) {
        self.hud_mut().set_equipment_menu_exit_state(value);
    }

    pub(crate) fn set_bottle_menu_row(&mut self, value: u8) {
        self.hud_mut().set_bottle_menu_row(value);
    }

    pub(crate) fn decrement_bottle_menu_row(&mut self) -> u8 {
        self.hud_mut().decrement_bottle_menu_row()
    }

    pub(crate) fn set_tick_counter(&mut self, value: u8) {
        self.hud_mut().set_tick_counter(value);
    }

    pub(crate) fn set_hud_floor_changed_timer(&mut self, value: u16) {
        self.game_state
            .display
            .hud_tilemap
            .set_floor_changed_timer(value);
        write_le_u16(&mut self.ram, HUD_FLOOR_CHANGED_TIMER, value);
        self.debug_assert_hud_tilemap_matches_ram();
    }

    pub(crate) fn clear_floor_changed_timer_low(&mut self) {
        self.game_state
            .display
            .hud_tilemap
            .clear_floor_changed_timer_low();
        self.ram[HUD_FLOOR_CHANGED_TIMER] = 0;
        self.debug_assert_hud_tilemap_matches_ram();
    }

    pub(crate) fn set_hud_tile_word(&mut self, tile: usize, value: u16) {
        let offset = tile * 2;
        if offset + 1 < MOVING_WALL_REPLACEMENT_BUFFER - HUD_TILE_INDICES_BUFFER {
            self.game_state
                .display
                .hud_tilemap
                .set_tile_word(tile, value);
            write_le_u16(&mut self.ram, HUD_TILE_INDICES_BUFFER + offset, value);
            self.debug_assert_hud_tilemap_matches_ram();
        }
    }

    pub(crate) fn set_hud_tile_byte(&mut self, offset: usize, value: u8) {
        assert!(offset < MOVING_WALL_REPLACEMENT_BUFFER - HUD_TILE_INDICES_BUFFER);
        self.game_state.display.hud_tilemap.set_tile_byte(offset, value);
        self.ram[HUD_TILE_INDICES_BUFFER + offset] = value;
        self.debug_assert_hud_tilemap_matches_ram();
    }

    pub(crate) fn initialize_default_hud_inventory_order(&mut self, count: usize) {
        self.hud_inventory_order_bridge_mut()
            .initialize_default_order(count);
    }

    pub(crate) fn swap_hud_inventory_order_items(&mut self, old_pos: usize, new_pos: usize) {
        self.hud_inventory_order_bridge_mut()
            .swap_items(old_pos, new_pos);
    }

    pub(crate) fn pause_intro_triangle_motion(&mut self) {
        self.intro_scene_bridge_mut().pause_triangle_motion();
    }

    pub(crate) fn start_triforce_countdown(&mut self, value: u16) {
        self.intro_scene_bridge_mut().set_triforce_countdown(value);
    }

    pub(crate) fn decrement_triforce_countdown(&mut self) {
        self.intro_scene_bridge_mut().decrement_triforce_countdown();
    }

    pub(crate) fn clear_ending_palace_death_count_digit_step(&mut self) {
        self.ending_credit_bridge_mut()
            .clear_palace_death_count_digit_step();
    }

    pub(crate) fn advance_ending_palace_death_count_digit_step(&mut self) {
        self.ending_credit_bridge_mut()
            .advance_palace_death_count_digit_step();
    }

    pub(crate) fn set_ending_death_count_digit_tile_base(&mut self, value: u16) {
        self.ending_credit_bridge_mut()
            .set_death_count_digit_tile_base(value);
    }

    pub(crate) fn set_aux_bg_subset_pack(&mut self, index: usize, value: u8) {
        self.ram[AUX_BG_SUBSET_0 + index] = value;
    }

    pub(crate) fn copy_to_primary_decompression_buffer(&mut self, data: &[u8]) {
        GraphicsDecompressionScratch::copy_to_primary_buffer(&mut self.ram, data);
    }

    pub(crate) fn animated_tile_dma_source_bytes(&self) -> &[u8] {
        self.game_state
            .display
            .animated_tile_dma_source_bytes(&self.ram)
    }

    pub(crate) fn secondary_stripe_upload_buffer(&self) -> &[u8] {
        self.game_state
            .display
            .secondary_stripe_upload_buffer(&self.ram)
    }

    pub(crate) fn background_character_buffer(&self) -> &[u8] {
        self.game_state
            .display
            .background_character_buffer(&self.ram)
    }

    pub(crate) fn background_character_secondary_buffer(&self) -> &[u8] {
        self.game_state
            .display
            .background_character_secondary_buffer(&self.ram)
    }

    pub(crate) fn background_character_half_buffer(&self) -> &[u8] {
        self.game_state
            .display
            .background_character_half_buffer(&self.ram)
    }

    pub(crate) fn intro_actor(&self, slot: usize) -> IntroActorRead<'_> {
        IntroActorRead::new(&self.game_state.ending.intro_actors, slot)
    }

    pub(crate) fn intro_actor_mut(&mut self, slot: usize) -> NativeIntroActorBridgeMut<'_> {
        NativeIntroActorBridgeMut::new(
            &mut self.game_state.ending.intro_actors,
            &mut self.ram,
            slot,
        )
    }

    pub(crate) fn quake_bolt_mut(&mut self, slot: usize) -> NativeQuakeBoltBridgeMut<'_> {
        NativeQuakeBoltBridgeMut::new(
            &mut self.game_state.effects.quake_bolts,
            &mut self.ram,
            slot,
        )
    }

    pub(crate) fn happiness_pond_rupee_mut(
        &mut self,
        slot: usize,
    ) -> NativeHappinessPondRupeeBridgeMut<'_> {
        NativeHappinessPondRupeeBridgeMut::new(
            &mut self.game_state.effects.happiness_pond_rupees,
            &mut self.ram,
            slot,
        )
    }

    #[cfg(test)]
    pub(crate) fn bird_travel_destination(
        &self,
        slot: usize,
    ) -> crate::game_state::BirdTravelDestinationState {
        self.game_state
            .world
            .overworld
            .bird_travel_destinations
            .destination(slot)
    }

    pub(crate) fn set_bird_travel_destination(&mut self, slot: usize, x: u16, y: u16) {
        self.bird_travel_destination_bridge_mut()
            .set_destination(slot, x, y);
    }

    pub(crate) fn clear_bird_travel_destination(&mut self, slot: usize) {
        self.bird_travel_destination_bridge_mut()
            .clear_destination(slot);
    }

    pub(crate) fn moldorm_history_mut(&mut self, slot: usize) -> NativeMoldormHistoryBridgeMut<'_> {
        NativeMoldormHistoryBridgeMut::new(
            &mut self.game_state.effects.sprite_histories,
            &mut self.ram,
            slot,
        )
    }

    pub(crate) fn beamos_laser_history_mut(
        &mut self,
        slot: usize,
    ) -> NativeBeamosLaserHistoryBridgeMut<'_> {
        NativeBeamosLaserHistoryBridgeMut::new(
            &mut self.game_state.effects.sprite_histories,
            &mut self.ram,
            slot,
        )
    }

    pub(crate) fn lanmola_segment_motion_mut(
        &mut self,
        slot: usize,
    ) -> NativeLanmolaSegmentMotionBridgeMut<'_> {
        NativeLanmolaSegmentMotionBridgeMut::new(
            &mut self.game_state.effects.sprite_histories,
            &mut self.ram,
            slot,
        )
    }

    pub(crate) fn lanmola_flat_trail_entry(&self, slot: usize) -> LanmolaFlatTrailEntry {
        lanmola_flat_trail_entry_from_ram(&self.ram, slot)
    }

    pub(crate) fn draw_scratch_position_mut(
        &mut self,
    ) -> NativeSpriteDrawWorkPositionBridgeMut<'_> {
        NativeSpriteDrawWorkPositionBridgeMut::new(
            &mut self.game_state.sprites.draw_hitbox_work,
            &mut self.ram,
        )
    }

    pub(crate) fn hitbox_scratch_offset_mut(
        &mut self,
    ) -> NativeSpriteHitboxWorkOffsetBridgeMut<'_> {
        NativeSpriteHitboxWorkOffsetBridgeMut::new(
            &mut self.game_state.sprites.draw_hitbox_work,
            &mut self.ram,
        )
    }

    pub(crate) fn set_messaging_render_buffer_word(&mut self, index: usize, value: u16) {
        self.messaging_render_buffer_mut().set_word(index, value);
    }

    pub(crate) fn set_messaging_render_buffer_word_at_byte_offset(
        &mut self,
        byte_offset: usize,
        value: u16,
    ) {
        self.messaging_render_buffer_mut()
            .set_word_at_byte_offset(byte_offset, value);
    }

    pub(crate) fn set_messaging_render_buffer_byte(&mut self, offset: usize, value: u8) {
        self.messaging_render_buffer_mut().set_byte(offset, value);
    }

    pub(crate) fn xor_messaging_render_buffer_mask(&mut self, offset: usize, mask: u8) {
        self.messaging_render_buffer_mut().xor_mask(offset, mask);
    }

    pub(crate) fn clear_messaging_render_buffer_mask(&mut self, offset: usize, mask: u8) {
        self.messaging_render_buffer_mut().clear_mask(offset, mask);
    }


    pub(crate) fn fill_messaging_render_buffer_word_range(
        &mut self,
        start_index: usize,
        count: usize,
        value: u16,
    ) {
        self.messaging_render_buffer_mut()
            .fill_word_range(start_index, count, value);
    }

    pub(crate) fn arrghus_puff_home_position(&self, puff_slot: usize) -> BossHomePositionRead {
        // Puff homes reuse the overlord work bank, offset by seven slots.
        // Read the current bytes; BossHomePositionRead keeps a value snapshot.
        use crate::game_state::constants::{
            OVERLORD_GEN1, OVERLORD_GEN3, OVERLORD_X_LO, OVERLORD_Y_LO,
        };
        let s = puff_slot + 7;
        BossHomePositionRead::from_xy_bytes(
            self.ram[OVERLORD_X_LO + s],
            self.ram[OVERLORD_Y_LO + s],
            self.ram[OVERLORD_GEN1 + s],
            self.ram[OVERLORD_GEN3 + s],
        )
    }

    pub(crate) fn armos_knight_home_position(&self, slot: usize) -> BossHomePositionRead {
        // The coordinator and Arrghus puffs share the overlord work bytes.
        let slot_view = self.overlord_slot_view(slot);
        BossHomePositionRead::from_xy_bytes(
            slot_view.x_high(),
            slot_view.y_high(),
            slot_view.gen2(),
            slot_view.floor(),
        )
    }

    pub(crate) fn armos_knight_home_position_mut(
        &mut self,
        slot: usize,
    ) -> ArmosKnightHomePositionMut<'_> {
        ArmosKnightHomePositionMut::new(&mut self.ram, slot)
    }

    pub(crate) fn enemy_damage_subclass_table_mut(
        &mut self,
    ) -> NativeEnemyDamageSubclassTableBridgeMut<'_> {
        NativeEnemyDamageSubclassTableBridgeMut::new(
            &mut self.game_state.sprites.enemy_damage_subclasses,
            &mut self.ram,
        )
    }

    /// Byte extent of the SAVELOAD_HDMA_TABLE scratch region (0x1b00..0x1cd0).
    /// This is a save-time scratch buffer: `save_snes_state` projects the live
    /// spotlight dynamic table into it so the loader can rebuild HDMA_TABLE_DYNAMIC.
    /// Outside a save it has no behavioral meaning, but the checkpoint stores
    /// whatever the projection wrote, so a resumed run's WRAM at 0x1b00 differs
    /// from a from-scratch run. Capturing/restoring the pristine bytes makes resume
    /// byte-faithful without affecting the dynamic-table reconstruction (which has
    /// already happened via restore_spotlight_hdma_from_saveload_buffer +
    /// sync_native_game_state_from_ram by the time we overwrite this region back).
    pub const SAVELOAD_HDMA_SCRATCH_LEN: usize = SpotlightHdmaState::SAVELOAD_SCRATCH_LEN;

    /// Byte extent of the live spotlight HDMA dynamic table (0x1dba0, 240 words).
    /// The C-style saveload reconstructs the native spotlight dynamic table from
    /// the LOSSY SAVELOAD_HDMA_TABLE projection (only 224 words round-trip, and the
    /// native sync re-derives entries), so a resumed run's native spotlight backing
    /// can differ from a continuous run. We capture the live table bytes and, on
    /// load, both restore them to RAM and re-sync the native model directly from
    /// them, making the spotlight backing byte-faithful.
    pub const HDMA_DYNAMIC_TABLE_LEN: usize = SpotlightHdmaState::DYNAMIC_TABLE_LEN;

    pub(crate) fn sync_native_game_state_from_ram(&mut self) {
        // The palette-provenance mirror is derived metadata that RAM cannot
        // reconstruct (load_from_ram defaults it to all-Unknown). The palette
        // shadow is only ever written through the provenance-aware bridge, so
        // the mirror stays valid across a native resync — carry it over
        // instead of poisoning it (the ZELDA3_PALETTE_PROVENANCE_CHECK gate
        // would catch any drift this assumption misses). The one exception is a
        // full-state snapshot restore, which bulk-writes the palette shadow
        // outside the bridge; `load_snes_state` reconstitutes the mirror after
        // resync to cover it.
        let palette_provenance = std::mem::take(&mut self.game_state.display.palette_provenance);
        // Refresh legacy mirrors while preserving the live native owners.
        // External seeds/checkpoints use import_wram_image before this refresh.
        let frame = self.game_state.frame;
        let system_signals = self.game_state.system_signals;
        let resources = self.game_state.inventory.player_resources;
        let items = self.game_state.inventory.items;
        let save_progress = self.game_state.inventory.save_progress.clone();
        self.game_state = GameState::load_from_ram(&self.ram);
        self.game_state.frame = frame;
        self.game_state.system_signals = system_signals;
        self.game_state.inventory.player_resources = resources;
        self.game_state.inventory.items = items;
        self.game_state.inventory.save_progress = save_progress;
        self.game_state.display.palette_provenance = palette_provenance;
    }

    #[cfg(test)]
    pub(crate) fn project_native_game_state_to_ram(&mut self) {
        self.game_state.write_to_ram(&mut self.ram);
    }

    pub fn new() -> Self {
        let mut state = Self {
            ram: {
                let mut ram = vec![0; WRAM_SIZE];
                ram[0x0001] = 0x80;
                ram[0xbd40..0xbdc0].fill(0x55);
                ram
            },
            game_state: GameState::default(),
            pacing: crate::PacingState::default(),
            sram: vec![0; SRAM_SIZE],
            ppu: PpuState::new(),
            vram_chr_source: crate::chr_source::VramChrSourceTable::new(),
            vram_chr_preview_source: crate::chr_source::VramChrSourceTable::new(),
            animated_tile_pack: 0,
            bg3_vwf_glyph_runs: Vec::new(),
            bg3_vwf_glyph_run_dialogue_offsets: Vec::new(),
            bg3_vwf_glyph_run_dialogue_message_id: 0,
            published_bg3_vwf_glyph_runs: Vec::new(),
            published_bg3_vwf_glyph_run_dialogue_offsets: Vec::new(),
            published_dialogue_msg_read_pos: 0,
            published_dialogue_message_id: 0,
            rom_damage_check_y_register: None,
            dma: DmaState::new(),
            frame_ctr_dbg: 0,
            previous_host_controller_input: 0,
            rom: Vec::new(),
            assets: None,
            gloves_color: default_gloves_color(),
            initialized: false,
            apply_links_movement_to_camera_called: false,
            wanted_zelda_features: 0,
            state_recorder: StateRecorder::default(),
            dialogue_blk_index: 0,
            dialogue_font_blk_index: 0,
            dialogue_flags: 0,
            ending_coords: sprite::PrepOamCoordsRet::default(),
            audio: audio::AudioState::default(),
        };
        state.sync_native_game_state_from_ram();
        state
    }

    pub fn reset(&mut self, preserve_sram: bool) {
        self.zelda_reset(preserve_sram);
    }

    pub fn zelda_initialize(&mut self) {
        self.dma.reset();
        self.ppu.reset();
        self.initialized = true;
    }

    pub fn zelda_reset(&mut self, preserve_sram: bool) {
        self.pacing.reset();
        self.frame_ctr_dbg = 0;
        self.previous_host_controller_input = 0;
        self.dma.reset();
        self.ppu.reset();
        self.bg3_vwf_glyph_runs.clear();
        self.bg3_vwf_glyph_run_dialogue_offsets.clear();
        self.published_bg3_vwf_glyph_runs.clear();
        self.published_bg3_vwf_glyph_run_dialogue_offsets.clear();
        self.import_wram_image(&vec![0; self.ram.len()]);
        if !preserve_sram {
            self.sram.fill(0);
        }
        self.zelda_restore_music_after_load_locked(true);
        self.initialized = true;
        self.apply_links_movement_to_camera_called = false;
        self.sync_native_game_state_from_ram();
    }

    /// Native builds always run in modern lag-free mode with declarative pacing.
    pub fn set_lag_free(&mut self, _enabled: bool) {}

    pub fn lag_free(&self) -> bool {
        true
    }

    pub fn set_pacing(&mut self, config: crate::PacingConfig) {
        self.pacing.config = config;
    }

    pub fn set_rom(&mut self, rom: &[u8]) {
        self.rom = strip_copier_header(rom).to_vec();
    }

    pub fn set_assets(&mut self, assets: &[u8]) -> Result<(), String> {
        let parsed = AssetPack::parse(assets)?;
        let driver_clock_assets = match (
            parsed.asset_by_name(SPC_DRIVER_TIMING_ASSET_NAME),
            parsed.asset(0),
        ) {
            (Some(driver), Some(intro_bank)) => Some((driver, intro_bank)),
            _ => None,
        };
        if let Some((driver, intro_bank)) = driver_clock_assets {
            self.initialize_spc_driver_clock(driver, intro_bank)?;
        } else {
            self.clear_spc_driver_clock();
        }
        self.assets = Some(parsed);
        self.gloves_color = default_gloves_color();
        Ok(())
    }

    /// Execute one complete modern 60 Hz game frame (init -> poly -> game loop -> NMI).
    pub fn run_frame_internal(&mut self, input: u16, run_what: u8) {
        if !self.initialized_animated_tile_data_source() {
            self.zelda_initialization_code();
        }
        if self.pacing.tick_transition_hold() {
            self.interrupt_nmi(input);
            return;
        }
        if run_what & crate::RUN_POLY != 0 {
            self.zelda_run_poly_loop();
        }
        if run_what & crate::RUN_MAIN != 0 {
            self.zelda_run_game_loop();
        }
        self.interrupt_nmi(input);
        self.sync_overworld_map16_state_from_ram();
    }

    pub fn zelda_run_frame_internal(&mut self, input: u16, run_what: u8) {
        self.run_frame_internal(input, run_what);
    }

    fn zelda_ppu_write(&mut self, adr: u32, val: u8) {
        debug_assert!((0x2100..=0x213f).contains(&adr));
        self.ppu.write(adr as u8, val);
    }

    fn zelda_ppu_write_word(&mut self, adr: u32, val: u16) {
        self.zelda_ppu_write(adr, val as u8);
        self.zelda_ppu_write(adr + 1, (val >> 8) as u8);
    }

    fn ram_bytes_from(ram: &[u8], offset: usize, len: usize) -> Vec<u8> {
        ram.get(offset..offset + len)
            .map_or_else(Vec::new, |bytes| bytes.to_vec())
    }

    fn u16_table_bytes(table: &[u16], byte_offset: usize) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(table.len() * 2);
        for &value in table {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        bytes
            .get(byte_offset..)
            .map_or_else(Vec::new, |s| s.to_vec())
    }

    /// Simulate 224 HDMA scanlines and capture (fixed_color_r, fixed_color_g, fixed_color_b)
    /// per scanline.  Used for GPU color math parity diagnostics.
    pub fn ppu_scanline_fixed_color(&mut self) -> Box<[(u8, u8, u8); 224]> {
        for i in 0..8 {
            self.dma.channel[i].hdma_active = self.game_state.display.is_hdma_channel_enabled(i);
        }
        let saved_cgram = self.ppu.cgram.clone();
        let saved_cgram_pointer = self.ppu.cgram_pointer;
        let saved_cgram_second_write = self.ppu.cgram_second_write;
        let saved_cgram_buffer = self.ppu.cgram_buffer;
        let saved_forced_blank = self.ppu.forced_blank;
        let saved_brightness = self.ppu.brightness;
        let saved_screen_enabled = self.ppu.screen_enabled;
        let saved_window1_left = self.ppu.window1_left;
        let saved_window1_right = self.ppu.window1_right;
        let saved_window2_left = self.ppu.window2_left;
        let saved_window2_right = self.ppu.window2_right;
        let saved_fcr = self.ppu.fixed_color_r;
        let saved_fcg = self.ppu.fixed_color_g;
        let saved_fcb = self.ppu.fixed_color_b;

        let channels: [_; 8] = std::array::from_fn(|i| self.dma.channel[i]);
        let mut hdma: [SimpleHdma; 8] = Default::default();
        for i in 0..8 {
            self.simple_hdma_init(&mut hdma[i], &channels[i]);
        }

        let mut result = Box::new([(0u8, 0u8, 0u8); 224]);
        for entry in result.iter_mut() {
            for channel in hdma.iter_mut() {
                self.simple_hdma_do_line(channel);
            }
            *entry = (
                self.ppu.fixed_color_r,
                self.ppu.fixed_color_g,
                self.ppu.fixed_color_b,
            );
        }

        self.ppu.cgram = saved_cgram;
        self.ppu.cgram_pointer = saved_cgram_pointer;
        self.ppu.cgram_second_write = saved_cgram_second_write;
        self.ppu.cgram_buffer = saved_cgram_buffer;
        self.ppu.forced_blank = saved_forced_blank;
        self.ppu.brightness = saved_brightness;
        self.ppu.screen_enabled = saved_screen_enabled;
        self.ppu.window1_left = saved_window1_left;
        self.ppu.window1_right = saved_window1_right;
        self.ppu.window2_left = saved_window2_left;
        self.ppu.window2_right = saved_window2_right;
        self.ppu.fixed_color_r = saved_fcr;
        self.ppu.fixed_color_g = saved_fcg;
        self.ppu.fixed_color_b = saved_fcb;
        result
    }

    fn configure_ppu_side_space(&mut self) {
        self.sync_native_game_state_from_ram();
        self.assert_native_world_location_state_matches_ram();
        self.assert_native_display_state_matches_ram();
        let mut extra_left = 0u16;
        let mut extra_right = 0u16;
        let mut extra_bottom = 0u16;
        let frame = self.game_state.frame;
        let mut module = frame.main_module;
        if module == 14 {
            module = self.game_state.frame.saved_module_for_menu;
        }

        if module == 9 {
            if frame.main_module == 14 && frame.submodule == 7 && self.overworld_map_state() >= 4 {
                extra_left = PPU_SIDE_SPACE_LIMIT;
                extra_right = PPU_SIDE_SPACE_LIMIT;
                extra_bottom = 16;
            } else {
                let bg2x = self.game_state.display.ppu_scroll_copy.bg2_h_copy2();
                let bg2y = self.game_state.display.ppu_scroll_copy.bg2_v_copy2();
                // The camera boundary words belong to the room bounds owner.
                let bounds = &self.game_state.world.room_bounds;
                extra_left = bg2x.wrapping_sub(bounds.packed_left());
                extra_right = bounds.packed_right().wrapping_sub(bg2x);
                extra_bottom = bounds.packed_bottom().wrapping_sub(bg2y);
            }
        } else if module == 7 {
            if !(self.game_state.dungeon.torch.dungeon_dark_with_lantern()
                && self.game_state.display.sub_screen_layers != 0)
            {
                let qm = (self.game_state.world.transient.quadrant_fullsize_x() >> 1) as usize;
                let bg2x = self.game_state.display.ppu_scroll_copy.bg2_h_copy2();
                extra_left = bg2x.saturating_sub(self.game_state.world.room_bounds.x_bound(qm));
                extra_right = self
                    .game_state
                    .world
                    .room_bounds
                    .x_bound(qm + 2)
                    .saturating_sub(bg2x);
            }
            let qy = (self.game_state.world.transient.quadrant_fullsize_y() >> 1) as usize;
            let bg2y = self.game_state.display.ppu_scroll_copy.bg2_v_copy2();
            extra_bottom = self
                .game_state
                .world
                .room_bounds
                .y_bound(qy + 2)
                .saturating_sub(bg2y);
        } else if module == 20 || module == 0 || module == 1 {
            extra_left = PPU_SIDE_SPACE_LIMIT;
            extra_right = PPU_SIDE_SPACE_LIMIT;
            extra_bottom = 16;
        }

        self.ppu.extra_left_cur = extra_left.min(PPU_SIDE_SPACE_LIMIT) as u8;
        self.ppu.extra_right_cur = extra_right.min(PPU_SIDE_SPACE_LIMIT) as u8;
        self.ppu.extra_bottom_cur = extra_bottom.min(16) as u8;
    }

    pub fn byte_array_append_vl(arr: &mut ByteArray, mut v: u32) {
        while v >= 255 {
            byte_array_append_byte(arr, 255);
            v -= 255;
        }
        byte_array_append_byte(arr, v as u8);
    }

    pub fn state_recorder_read_vl(data: &[u8], replay_pos: &mut usize) -> u32 {
        let mut value = 0u32;
        loop {
            assert!(*replay_pos < data.len());
            let byte = data[*replay_pos];
            *replay_pos += 1;
            value = value.wrapping_add(byte as u32);
            if byte != 255 {
                return value;
            }
        }
    }

    pub fn load_func(ctx: &mut LoadFuncState<'_>, data: &mut [u8]) {
        debug_assert!(ctx.remaining() >= data.len());
        let end = ctx.pos + data.len();
        data.copy_from_slice(&ctx.p[ctx.pos..end]);
        ctx.pos = end;
    }

    fn load_snes_state(&mut self, func: &mut SaveLoadFunc<'_, '_>) {
        self.internal_save_load(func);
        self.restore_spotlight_hdma_from_saveload_buffer();
        self.zelda_restore_music_after_load_locked(false);
        self.sync_native_game_state_from_ram();
        self.reconstitute_palette_mirror_from_shadow();
        self.assert_native_world_location_state_matches_ram();
        self.assert_native_display_state_matches_ram();
        self.sync_overworld_map16_state_from_ram();
    }

    pub fn seed_memory_from_foreign_image(
        &mut self,
        wram: &[u8],
        vram: &[u8],
        sram: &[u8],
        cgram: &[u16],
        oam: &[u8],
        host_frame: u32,
    ) -> Result<(), String> {
        if wram.len() != self.ram.len() {
            return Err(format!(
                "seed WRAM has {} bytes, expected {}",
                wram.len(),
                self.ram.len()
            ));
        }
        if vram.len() != 0x1_0000 {
            return Err(format!(
                "seed VRAM has {} bytes, expected 65536",
                vram.len()
            ));
        }
        if cgram.len() != 0x100 {
            return Err(format!(
                "seed CGRAM has {} colors, expected 256",
                cgram.len()
            ));
        }
        if oam.len() != 0x220 {
            return Err(format!("seed OAM has {} bytes, expected 544", oam.len()));
        }
        if sram.is_empty() || sram.len() > self.sram.len() {
            return Err(format!(
                "seed SRAM has {} bytes, expected 1..={}",
                sram.len(),
                self.sram.len()
            ));
        }
        self.pacing.reset();
        self.import_wram_image(wram);
        self.sram[..sram.len()].copy_from_slice(sram);
        self.ppu.vram = vram
            .chunks_exact(2)
            .map(|w| u16::from_le_bytes([w[0], w[1]]))
            .collect();
        self.ppu.cgram = cgram.to_vec();
        self.ppu.oam = oam
            .chunks_exact(2)
            .map(|w| u16::from_le_bytes([w[0], w[1]]))
            .collect();
        self.frame_ctr_dbg = host_frame;
        self.state_recorder.replay_frame_counter = host_frame;
        let bank = usize::from(wram[crate::game_state::constants::RESIDENT_SONG_BANK_KIND] != 0);
        let bank_stream = self
            .asset_raw(bank)
            .ok_or("foreign seed needs its resident song bank")?
            .to_vec();
        self.load_song_bank(&bank_stream);
        self.seed_saved_music_ports_from_wram(wram);
        self.zelda_restore_music_after_load_locked(false);
        self.sync_native_game_state_from_ram();
        self.reconstitute_palette_mirror_from_shadow();
        self.assert_native_world_location_state_matches_ram();
        self.assert_native_display_state_matches_ram();
        self.sync_overworld_map16_state_from_ram();
        Ok(())
    }

    pub fn state_recorder_init(sr: &mut StateRecorder) {
        *sr = StateRecorder::default();
    }

    pub fn state_recorder_record_cmd(sr: &mut StateRecorder, cmd: u8) {
        let frames = sr.frames_since_last;
        sr.frames_since_last = 0;
        let x = if cmd < 0xc0 { 0xf } else { 0x1 };
        byte_array_append_byte(
            &mut sr.log,
            cmd | if frames < x { frames as u8 } else { x as u8 },
        );
        if frames >= x {
            Self::byte_array_append_vl(&mut sr.log, frames - x);
        }
    }

    pub fn state_recorder_record(sr: &mut StateRecorder, inputs: u16) {
        let diff = inputs ^ sr.last_inputs;
        if diff != 0 {
            sr.last_inputs = inputs;
            for i in 0..12 {
                if (diff >> i) & 1 != 0 {
                    Self::state_recorder_record_cmd(sr, (i << 4) as u8);
                }
            }
        }
        sr.frames_since_last = sr.frames_since_last.wrapping_add(1);
        sr.total_frames = sr.total_frames.wrapping_add(1);
    }

    pub fn state_recorder_record_patch_byte(
        sr: &mut StateRecorder,
        addr: u32,
        value: &[u8],
        num: usize,
    ) {
        assert!(addr < 0x20000);
        assert!(num <= value.len());
        let lq = (num.saturating_sub(1)).min(3);
        Self::state_recorder_record_cmd(
            sr,
            0xc0 | (if addr & 0x10000 != 0 { 2 } else { 0 }) | ((lq as u8) << 2),
        );
        if lq == 3 {
            Self::byte_array_append_vl(&mut sr.log, (num - 1 - 3) as u32);
        }
        byte_array_append_byte(&mut sr.log, (addr >> 8) as u8);
        byte_array_append_byte(&mut sr.log, addr as u8);
        for &byte in value.iter().take(num) {
            byte_array_append_byte(&mut sr.log, byte);
        }
    }

    pub fn state_recorder_clear_key_log(&mut self, sr: &mut StateRecorder) {
        sr.base_snapshot.data.clear();
        let mut save = SaveLoadFunc::Save(&mut sr.base_snapshot);
        self.save_snes_state(&mut save);

        let old_log = std::mem::take(&mut sr.log);
        let old_frames_since_last = sr.frames_since_last;
        sr.frames_since_last = 0;
        if sr.last_inputs != 0 {
            for i in 0..12 {
                if (sr.last_inputs >> i) & 1 != 0 {
                    Self::state_recorder_record_cmd(sr, (i << 4) as u8);
                }
            }
        }
        if sr.replay_mode {
            if sr.replay_next_cmd_at != u32::MAX {
                sr.replay_next_cmd_at = sr.replay_next_cmd_at.wrapping_sub(old_frames_since_last);
                sr.frames_since_last = sr.replay_next_cmd_at;
                sr.replay_pos_last_complete = sr.log.size() as u32;
                Self::state_recorder_record_cmd(sr, sr.replay_cmd);
                let old_replay_pos = sr.replay_pos as usize;
                sr.replay_pos = sr.log.size() as u32;
                byte_array_append_data(&mut sr.log, &old_log.data[old_replay_pos..]);
            }
            sr.total_frames = sr.total_frames.wrapping_sub(sr.replay_frame_counter);
            sr.replay_frame_counter = 0;
        } else {
            sr.total_frames = 0;
        }
        sr.frames_since_last = 0;
    }

    pub fn read_from_file<R: Read>(f: &mut R, data: &mut [u8]) {
        f.read_exact(data).expect("fread failed");
    }

    pub fn state_recorder_load<R: Read>(
        &mut self,
        sr: &mut StateRecorder,
        f: &mut R,
        replay_mode: bool,
    ) {
        let mut hdr_bytes = [0u8; 32];
        Self::read_from_file(f, &mut hdr_bytes);
        let mut hdr = [0u32; 8];
        for i in 0..8 {
            hdr[i] = u32::from_le_bytes([
                hdr_bytes[i * 4],
                hdr_bytes[i * 4 + 1],
                hdr_bytes[i * 4 + 2],
                hdr_bytes[i * 4 + 3],
            ]);
        }
        assert_eq!(hdr[0], 1);

        sr.total_frames = hdr[1];
        sr.log.data.resize(hdr[2] as usize, 0);
        Self::read_from_file(f, &mut sr.log.data);
        sr.last_inputs = hdr[3] as u16;
        sr.frames_since_last = hdr[4];

        sr.base_snapshot
            .data
            .resize(if hdr[5] & 1 != 0 { hdr[6] as usize } else { 0 }, 0);
        Self::read_from_file(f, &mut sr.base_snapshot.data);

        sr.replay_next_cmd_at = 0;
        sr.replay_mode = replay_mode;
        if replay_mode {
            sr.frames_since_last = 0;
            sr.last_inputs = 0;
            sr.replay_pos = 0;
            sr.replay_pos_last_complete = 0;
            sr.replay_frame_counter = 0;
            if !sr.base_snapshot.data.is_empty() {
                let mut state = LoadFuncState::new(&sr.base_snapshot.data);
                let mut load = SaveLoadFunc::Load(&mut state);
                self.load_snes_state(&mut load);
                assert_eq!(state.remaining(), 0);
            } else {
                self.zelda_reset(false);
            }
        } else {
            sr.replay_pos = hdr[5] >> 1;
            sr.replay_pos_last_complete = sr.replay_pos;
            sr.replay_frame_counter = hdr[7];
            sr.replay_mode = sr.replay_frame_counter != 0;

            let mut arr = vec![0; hdr[6] as usize];
            Self::read_from_file(f, &mut arr);
            let mut state = LoadFuncState::new(&arr);
            let mut load = SaveLoadFunc::Load(&mut state);
            self.load_snes_state(&mut load);
            assert_eq!(state.remaining(), 0);
        }
    }

    pub fn input_state_read_from_file(&self) -> i32 {
        0
    }

    /// Match Snes9x libretro's opposing-direction handling.
    ///
    /// The core reports buttons in libretro ID order: Up, Down, Left, Right.
    /// With `Settings.UpAndDown` disabled, each pressed direction first clears
    /// both directions on its axis and then sets itself. Consequently Down wins
    /// Up+Down and Right wins Left+Right. Preserve every non-direction button.
    fn sanitize_frame_inputs(inputs: i32) -> u16 {
        let mut raw = inputs as u16;
        // Reject impossible opposing D-pad combinations (Down wins Up+Down, Right wins Left+Right).
        const UP: u16 = 0x0800;
        const DOWN: u16 = 0x0400;
        const LEFT: u16 = 0x0200;
        const RIGHT: u16 = 0x0100;
        if raw & (UP | DOWN) == (UP | DOWN) {
            raw &= !UP;
        }
        if raw & (LEFT | RIGHT) == (LEFT | RIGHT) {
            raw &= !LEFT;
        }
        raw
    }

    pub fn zelda_run_frame(&mut self, inputs: i32) -> bool {
        self.zelda_run_frame_with_replay_input_override(inputs, None)
    }

    pub fn zelda_set_language(&mut self, language: Option<&str>) {
        let mut found = [0u8, 0, 0];
        if let Some(language) = language {
            let language_bytes = config_value_bytes(language);
            for i in 0.. {
                let Some(map) = self.asset_memblk(96, i) else {
                    eprintln!("Unable to find language '{}'", language);
                    break;
                };
                let name = find_index_in_memblk(map, 0);
                if name.ptr == language_bytes {
                    let conf = find_index_in_memblk(map, 1);
                    if conf.ptr.len() >= 3 {
                        found.copy_from_slice(&conf.ptr[..3]);
                    }
                    break;
                }
            }
        }
        self.dialogue_blk_index = found[0] as usize;
        self.dialogue_font_blk_index = found[1] as usize;
        self.dialogue_flags = found[2];
    }

    pub fn state_recoder_multi_patch_init(mp: &mut StateRecoderMultiPatch) {
        mp.count = 0;
        mp.addr = 0;
    }

    pub fn state_recoder_multi_patch_commit(
        sr: &mut StateRecorder,
        mp: &mut StateRecoderMultiPatch,
    ) {
        if mp.count != 0 {
            Self::state_recorder_record_patch_byte(sr, mp.addr, &mp.vals, mp.count as usize);
        }
    }

    pub fn state_recoder_multi_patch_patch(
        &mut self,
        sr: &mut StateRecorder,
        mp: &mut StateRecoderMultiPatch,
        addr: u32,
        value: u8,
    ) {
        if mp.count >= 256 || addr != mp.addr.wrapping_add(mp.count) {
            Self::state_recoder_multi_patch_commit(sr, mp);
            mp.addr = addr;
            mp.count = 0;
        }
        mp.vals[mp.count as usize] = value;
        mp.count += 1;
        self.set_compatibility_ram_byte(addr as usize, value);
    }

    pub fn patch_command(&mut self, c: char) {
        let mut state_recorder = std::mem::take(&mut self.state_recorder);
        let mut mp = StateRecoderMultiPatch::default();
        Self::state_recoder_multi_patch_init(&mut mp);
        match c {
            'w' => {
                self.state_recoder_multi_patch_patch(
                    &mut state_recorder,
                    &mut mp,
                    wram_patch_addr(LINK_HEARTS_FILLER),
                    80,
                );
                self.state_recoder_multi_patch_patch(
                    &mut state_recorder,
                    &mut mp,
                    wram_patch_addr(LINK_MAGIC_FILLER),
                    80,
                );
            }
            'W' => {
                self.state_recoder_multi_patch_patch(
                    &mut state_recorder,
                    &mut mp,
                    wram_patch_addr(LINK_BOMB_FILLER),
                    10,
                );
                self.state_recoder_multi_patch_patch(
                    &mut state_recorder,
                    &mut mp,
                    wram_patch_addr(LINK_ARROW_REFILL_COUNTER),
                    10,
                );
                let rupees = self
                    .game_state
                    .inventory
                    .player_resources
                    .rupees_goal()
                    .wrapping_add(100);
                self.state_recoder_multi_patch_patch(
                    &mut state_recorder,
                    &mut mp,
                    wram_patch_addr(LINK_RUPEES_GOAL),
                    rupees as u8,
                );
                self.state_recoder_multi_patch_patch(
                    &mut state_recorder,
                    &mut mp,
                    wram_patch_addr(LINK_RUPEES_GOAL + 1),
                    (rupees >> 8) as u8,
                );
            }
            'k' => self.state_recorder_clear_key_log(&mut state_recorder),
            'o' => self.state_recoder_multi_patch_patch(
                &mut state_recorder,
                &mut mp,
                wram_patch_addr(LINK_NUM_KEYS),
                1,
            ),
            'l' => Self::state_recorder_stop_replay(&mut state_recorder),
            'E' => self.state_recoder_multi_patch_patch(
                &mut state_recorder,
                &mut mp,
                wram_patch_addr(CHEAT_WALK_THROUGH_WALLS),
                self.game_state
                    .player
                    .follower_link
                    .cheat_walk_through_walls()
                    ^ 1,
            ),
            _ => {}
        }
        Self::state_recoder_multi_patch_commit(&mut state_recorder, &mut mp);
        self.state_recorder = state_recorder;
    }

    fn zelda_initialization_code(&mut self) {
        self.sound_load_intro_song_bank();
        self.startup_initialize_memory();
        self.set_animated_tile_data_source_address(0xa680);
        self.sync_native_game_state_from_ram();
    }

    fn startup_initialize_memory(&mut self) {
        let mut image = self.wram_image().into_owned();
        image[0x0000..0x2000].fill(0);
        image[0xc500..0xc502].fill(0);
        self.sram[0x1ffe..0x2000].fill(0);
        for slot in 0..3 {
            let sig_off = 0x3e5 + slot * 0x500;
            let sig = u16::from_le_bytes([self.sram[sig_off], self.sram[sig_off + 1]]);
            if sig != 0x55aa {
                self.sram[sig_off..sig_off + 2].fill(0);
            }
        }
        image[0x13] = 0x80;
        image[0x15] = image[0x15].wrapping_add(1);
        self.import_wram_image(&image);
        self.zelda_ppu_write_word(0x212e, 0);
        self.sync_native_game_state_from_ram();
        self.initialize_palette_mirror_from_buffers();
    }

    fn zelda_run_game_loop(&mut self) {
        // Multi-frame dialogue line scroll pacing (e.g. 2px, 2px, 1px across 3 frames).
        if let Some(pixels) = self.pacing.advance_dialogue_scroll() {
            let done = self.render_text_scroll_pixels(pixels);
            if done {
                let read_pos = self.game_state.messaging.runtime.dialogue_msg_read_pos();
                self.messaging_state_mut()
                    .set_dialogue_msg_read_pos(read_pos.wrapping_add(1));
                self.pacing.clear_dialogue_scroll();
            }
            self.finish_dialogue_character_render_call();
            self.complete_module0e_interface_after_run();
            self.nmi_prepare_sprites();
            self.clear_nmi_update_latch();
            return;
        }

        self.increment_frame_counter();
        self.clear_oam_buffer();
        self.module_main_routing();
        self.nmi_prepare_sprites();
        self.clear_nmi_update_latch();
    }

    fn finish_recoil_landing(&mut self) {
        if self.game_state.player.follower_link.lower_level_state() == 2 {
            self.follower_link_state_mut().set_lower_level_state(0);
        }
        if self
            .game_state
            .player
            .follower_link
            .about_to_jump_off_ledge()
            != 0
        {
            self.dungeon_handle_layer_change();
        }
        self.follower_link_state_mut().finish_recoil_landing();
    }

    fn finish_ground_movement_tail(&mut self, clear_vel_after: bool) {
        self.link_handle_diagonal_collision();
        self.finish_ground_movement_after_diagonal(clear_vel_after);
    }

    fn finish_ground_movement_tail_marked(&mut self, clear_vel_after: bool, _marked: bool) {
        self.finish_ground_movement_tail(clear_vel_after);
    }

    fn finish_ground_movement_after_diagonal(&mut self, clear_vel_after: bool) {
        self.link_handle_velocity();
        self.link_handle_cardinal_collision();
        self.link_handle_moving_animation_full_long_entry();
        if clear_vel_after {
            self.finish_ground_movement_clear_vel_tail();
            return;
        }
        self.finish_ground_movement_camera_tail();
    }

    fn finish_ground_movement_clear_vel_tail(&mut self) {
        self.follower_link_state_mut().clear_movement_velocity();
        self.finish_ground_movement_camera_tail();
    }

    fn read_predefined_tile_words(&self, src: u16, count: usize) -> Vec<u16> {
        let start = (src >> 1) as usize;
        (0..count).map(|i| self.asset_u16(69, start + i)).collect()
    }

    fn apply_opened_chest_tiles(&mut self, pos: u16, loc: u16, src: &[u16]) -> u16 {
        let attr = if loc < 0x8000 {
            crate::tile_definition::NativeTile::OPEN_CHEST
        } else {
            crate::tile_definition::NativeTile::GROUND
        };
        let positions = [pos, pos + 64, pos + 1, pos + 65];
        for (i, &tile_pos) in positions.iter().enumerate() {
            // C writes `dung_bg2[tile_pos]` flat; a chest at tile_pos >= 0x1000 spills into
            // the contiguous BG1 span. set_bg2_tile drops that OOB index, leaving the opened
            // chest's spilled tile undrawn — route through the spill-aware path (as
            // Dungeon_Store2x2 / set_spiral_stair_wall_priority do).
            self.dungeon_room_tilemaps_mut().set_room_tilemap_word(
                crate::game_state::constants::DUNG_BG2,
                tile_pos,
                src[i],
            );
            self.dungeon_bg2_attributes_mut()
                .set_bg2_tile(tile_pos as usize, attr);
        }

        let dst = self.game_state.display.current_vram_upload_data_address();
        for (i, &tile_pos) in positions.iter().enumerate() {
            let base = dst + i * 6;
            let addr = self.dungeon_map_vram_addr(tile_pos);
            self.write_vram_upload_absolute_word(base, addr);
            self.write_vram_upload_absolute_word(base + 2, 0x0100);
            self.write_vram_upload_absolute_word(base + 4, src[i]);
        }
        self.write_vram_upload_absolute_word(dst + 24, 0xffff);
        self.advance_vram_upload_cursor_by(24);
        self.set_bg_vram_load_mode(1);
        self.dungeon_flag_room_data_quadrants();
        if self.game_state.system_signals.sound_effect_2() == 0 {
            self.set_sound_effect_2(14);
        }
        loc & 0x7fff
    }

    fn set_backdrop_color_black(&mut self) {

        // $0E:D60B..D617: three fixed-color stores and RTL.

        self.set_fixed_color_red(0x20);
        self.set_fixed_color_green(0x40);
        self.set_fixed_color_blue(0x80);
    }

    fn write_intro_x(&mut self, k: usize, value: i16) {
        self.intro_actor_mut(k).set_x(value);
    }

    fn write_intro_y(&mut self, k: usize, value: i16) {
        self.intro_actor_mut(k).set_y(value);
    }

    fn rom_byte_snes(&self, addr: u32) -> Option<u8> {
        if addr & 0x8000 == 0 {
            return None;
        }
        let offset = (((addr >> 16) & 0x7f) as usize) * 0x8000 + (addr as usize & 0x7fff);
        self.rom.get(offset).copied()
    }

    fn rom_word_snes(&self, addr: u32) -> Option<u16> {
        Some(self.rom_byte_snes(addr)? as u16 | ((self.rom_byte_snes(addr + 1)? as u16) << 8))
    }

    fn rom_or_asset_word_snes(&self, addr: u32) -> Option<u16> {
        self.rom_word_snes(addr)
            .or_else(|| self.palette_asset_word_snes(addr))
    }

    fn asset_memblk(&self, asset: usize, index: usize) -> Option<MemBlk<'_>> {
        let asset = self.assets.as_ref()?.asset(asset)?;
        Some(find_index_in_memblk(MemBlk { ptr: asset }, index))
    }

    fn asset_raw(&self, asset: usize) -> Option<&[u8]> {
        self.assets.as_ref()?.asset(asset)
    }

    fn asset_u8(&self, asset: usize, index: usize) -> u8 {
        self.asset_raw(asset)
            .and_then(|data| data.get(index))
            .copied()
            .unwrap_or(0)
    }

    fn asset_u16(&self, asset: usize, index: usize) -> u16 {
        self.asset_raw(asset)
            .map(|data| read_word_from_slice(data, index * 2))
            .unwrap_or(0)
    }

    fn clear_intro_wram_block_columns(&mut self, start_offset: u16, stop_offset: u16) -> u16 {
        let next_offset = SystemWorkArea::clear_intro_wram_block_columns(
            |base| self.write_wram_word(base, 0),
            start_offset,
            stop_offset,
        );
        self.sync_native_game_state_from_ram();
        next_offset
    }

    #[cfg(test)]
    fn debug_compatibility_ram_u32(&self, offset: usize) -> u32 {
        u32::from_le_bytes(std::array::from_fn(|byte| self.read_wram_byte(offset + byte)))
    }
}

impl Default for ZeldaState {
    fn default() -> Self {
        Self::new()
    }
}

fn strip_copier_header(rom: &[u8]) -> &[u8] {
    if rom.len() & 0xfffff == 0x200 {
        &rom[0x200..]
    } else {
        rom
    }
}

fn next_snes_addr(addr: u32) -> u32 {
    let next = addr.wrapping_add(1);
    if next & 0x8000 == 0 {
        next.wrapping_add(0x8000)
    } else {
        next
    }
}

fn read_le_u32(bytes: &[u8], offset: usize) -> Result<u32, String> {
    let end = offset
        .checked_add(4)
        .ok_or_else(|| "asset offset overflow".to_string())?;
    let word = bytes
        .get(offset..end)
        .ok_or_else(|| "asset header truncated".to_string())?;
    Ok(u32::from_le_bytes([word[0], word[1], word[2], word[3]]))
}

fn size_1to16(width: u8, height: u8) -> u16 {
    ((width as u16) << 2 | height as u16) + 1
}

fn size_a_to_a_plus_15(width: u8, height: u8, base: u16) -> u16 {
    ((width as u16) << 2 | height as u16) + base
}

fn size_1to15_or(width: u8, height: u8, fallback: u16) -> u16 {
    let size = (width as u16) << 2 | height as u16;
    if size == 0 {
        fallback
    } else {
        size
    }
}

fn read_word_from_slice(bytes: &[u8], offset: usize) -> u16 {
    bytes.get(offset).copied().unwrap_or(0) as u16
        | ((bytes.get(offset + 1).copied().unwrap_or(0) as u16) << 8)
}

fn upper_bitmask(index: usize) -> u16 {
    UPPER_BITMASKS[index & 0x0f]
}

fn decompress_asset(src: &[u8]) -> Vec<u8> {
    let mut dst = Vec::new();
    let mut cursor = 0usize;
    loop {
        let Some(mut cmd) = src.get(cursor).copied() else {
            return dst;
        };
        cursor += 1;
        if cmd == 0xff {
            return dst;
        }

        let len = if cmd & 0xe0 != 0xe0 {
            let len = (cmd & 0x1f) as usize + 1;
            cmd &= 0xe0;
            len
        } else {
            let Some(next) = src.get(cursor).copied() else {
                return dst;
            };
            cursor += 1;
            let len = next as usize + (((cmd & 3) as usize) << 8) + 1;
            cmd = (cmd << 3) & 0xe0;
            len
        };

        if cmd == 0 {
            for _ in 0..len {
                let Some(value) = src.get(cursor).copied() else {
                    return dst;
                };
                cursor += 1;
                dst.push(value);
            }
        } else if cmd & 0x80 != 0 {
            let Some(lo) = src.get(cursor).copied() else {
                return dst;
            };
            let Some(hi) = src.get(cursor + 1).copied() else {
                return dst;
            };
            cursor += 2;
            let mut offset = lo as usize | ((hi as usize) << 8);
            for _ in 0..len {
                let value = dst.get(offset).copied().unwrap_or(0);
                dst.push(value);
                offset += 1;
            }
        } else if cmd & 0x40 == 0 {
            let Some(value) = src.get(cursor).copied() else {
                return dst;
            };
            cursor += 1;
            dst.extend(std::iter::repeat_n(value, len));
        } else if cmd & 0x20 == 0 {
            let Some(lo) = src.get(cursor).copied() else {
                return dst;
            };
            let Some(hi) = src.get(cursor + 1).copied() else {
                return dst;
            };
            cursor += 2;
            for i in 0..len {
                dst.push(if i & 1 == 0 { lo } else { hi });
            }
        } else {
            let Some(mut value) = src.get(cursor).copied() else {
                return dst;
            };
            cursor += 1;
            for _ in 0..len {
                dst.push(value);
                value = value.wrapping_add(1);
            }
        }
    }
}

// Topical split of this module (see zelda_rtl/*.rs).
mod rtl_actors;
mod rtl_audio;
mod rtl_checkpoint;
mod rtl_diagnostics;
mod rtl_dialogue;
mod rtl_dungeon;
mod rtl_nmi;
mod rtl_oam_obj;
mod rtl_overworld;
mod rtl_palette;
mod rtl_poly;
mod rtl_publication;
mod rtl_save;
mod rtl_scroll;
mod rtl_spotlight;
mod rtl_types_display;
mod rtl_vram;
mod rtl_wram;
pub use rtl_wram::{NativeOwnedWramRange, NATIVE_OWNED_WRAM};
pub use rtl_types_display::*;


#[cfg(test)]
#[path = "zelda_rtl_tests/dialogue.rs"]
mod dialogue_tests;

#[cfg(test)]
#[path = "zelda_rtl_general_runtime_tests.rs"]
mod general_runtime_tests;

#[cfg(test)]
#[path = "chr_source_tests.rs"]
mod chr_source_tests;

