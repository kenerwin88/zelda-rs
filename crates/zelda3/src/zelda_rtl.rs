//! Minimal runtime environment from `src/zelda_rtl.c`.
//!
//! This is deliberately a skeleton: it owns the memory regions the oracle
//! compares and exposes the same frame entry point that later module ports
//! will fill in.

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
    NativeAncillaSlotView, NativeAttractSceneBridgeMut, NativeAttractVramDestinationBridgeMut,
    NativeBeamosLaserHistoryBridgeMut,
    NativeBirdTravelDestinationBridgeMut,
    NativeBlastWallBridgeMut, NativeBlastWallExplosionBridgeMut, NativeBlastWallFireballBridgeMut,
    NativeBlastWallFragmentBridgeMut, NativeBombosBlastBridgeMut, NativeBombosFireColumnBridgeMut,
    NativeBombosSpellBridgeMut, NativeCachedSpriteBridgeMut, NativeDecodedMessageTextBridgeMut,
    NativeDisplayStateBridgeMut, NativeDoorDebrisBridgeMut,
    NativeDungeonBg2AttributeBridgeMut,
    NativeDungeonEnvironmentBridgeMut, NativeDungeonMapDisplayBridgeMut,
    NativeDungeonRoomEffectsBridgeMut, NativeDungeonRoomParserBridgeMut,
    NativeDungeonRoomTilemapBridgeMut,
    NativeDungeonScratchWordBridgeMut, NativeDungeonTorchBridgeMut, NativeEffectAngleScratchBridgeMut, NativeEtherOrbitBridgeMut, NativeFailedSpinSparkleSpawnBridgeMut, NativeFollowerLinkBridgeMut,
    NativeFollowerRuntimeBridgeMut, NativeHappinessPondRupeeBridgeMut, NativeHudStateBridgeMut,
    NativeIntroActorBridgeMut, NativeIntroSwordBridgeMut,
    NativeLanmolaSegmentMotionBridgeMut,
    NativeMemorizedTileBridgeMut,
    NativeMessagingRenderBufferBridgeMut, NativeMessagingRuntimeBridgeMut, NativeMoldormHistoryBridgeMut, NativeOamStateBridgeMut, NativeOverworldEntranceBridgeMut,
    NativeOverworldMap16BridgeMut,
    NativeOverworldScrollDeltaBridgeMut, NativeOverworldSpriteLoadedBridgeMut,
    NativePaletteBufferBridgeMut, NativePaletteFilterBridgeMut,
    NativePolyRuntimeBridgeMut, NativePpuScrollCopyBridgeMut,
    NativeQuakeBoltBridgeMut,
    NativeQuakeSpellBridgeMut, NativeRoomBoundsBridgeMut, NativeSaveLoadTransferBridgeMut,
    NativeSelectFileMenuBridgeMut,
    NativeSkullWoodsFireBridgeMut,
    NativeSkullWoodsFireSlotBridgeMut, NativeSpecialExitPositionBridgeMut,
    NativeSpotlightHdmaBridgeMut, NativeSpriteDrawWorkPositionBridgeMut, NativeSpriteHitboxWorkOffsetBridgeMut,
    NativeSpriteSlotBridgeMut, NativeSpriteSlotView, NativeSpriteSystemBridgeMut,
    NativeSpriteWorkspaceBridgeMut, NativeSwamolaHistoryBridgeMut, NativeSwamolaTargetBridgeMut,
    NativeTagalongSlotBridgeMut, NativeTileDetectionBridgeMut,
    NativeTowerSealBridgeMut, NativeTowerSealOrbitBridgeMut, NativeTowerSealSparkleBridgeMut,
    NativeVramUploadBufferBridgeMut, NativeVwfRenderBridgeMut,
    NativeWaterHdmaWindowBridgeMut, NativeWeatherVaneDebrisBridgeMut,
    NativeWorldLocationBridgeMut,
    NativeWorldScrollBridgeMut,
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
const FLAG_UPDATE_CGRAM_IN_NMI: usize = 0x15;
const HUD_TILEMAP_NMI_WORDS: usize = 165;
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
const LINK_SPRITE_OAM_STATE_TIMER: usize = 0x5c;
const LINK_CANT_CHANGE_DIRECTION: usize = 0x50;
const LINK_CAPE_MODE: usize = 0x55;
const LINK_IS_BUNNY: usize = 0x56;
// NES_Ver2: BKONFG/DRMKFG, tile-detect block and door direction flags.
const LINK_LAST_DIRECTION_MOVED_TOWARDS: usize = 0x66;
const LINK_MOVING_AGAINST_DIAG_TILE: usize = 0x6b;
const LINK_DIRECTION: usize = 0x67;
const BG1_X_OFFSET: usize = 0x11a;
const BG1_Y_OFFSET: usize = 0x11c;
const LAST_LIGHT_VS_DARK_WORLD: usize = 0x7b;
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
const LINK_IS_NEAR_MOVEABLE_STATUE: usize = 0x2fa;
const PLAYER_HANDLER_TIMER: usize = 0x300;
// NES_Ver2: PKYNOT, player key-not flag; Rust call sites use it to gate pit correction.
const PIT_CORRECTION_ACTIVE_FLAG: usize = 0x302;
const EQ_SELECTED_ROD: usize = 0x307;
const DUNG_FLOOR_X_VEL: usize = 0x312;
const LINK_IS_ON_LOWER_LEVEL_MIRROR: usize = 0x476;
// NES_Ver2: PYDMMD/PYDMFM, Y-button action mode and frame counter.
const COUNTDOWN_FOR_BLINK: usize = 0x31f;
// NES_Ver2 swim RAM block: frame counter, mode, active flag, max speed, direction, acceleration.
const SWIM_STROKE_FRAME_COUNTER: usize = 0x326;
const LINK_MAYBE_SWIM_FASTER: usize = 0x32a;
const TILEDETECT_NORMAL_TILES: usize = 0x343;
const LINK_IS_IN_DEEP_WATER: usize = 0x345;
const LINK_FLAG_MOVING: usize = 0x34a;
const LINK_SWIM_HARD_STROKE: usize = 0x34f;
const LINK_DEBUG_VALUE_2: usize = 0x350;
const LINK_ELECTROCUTE_ON_TOUCH: usize = 0x360;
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
const OVERWORLD_SPRITE_WAS_LOADED: usize = 0x1ef80;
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
// NES_Ver2: OPTHPT/OPTBPT, option head/body DMA pointers.
const RAW_SFX_PAN_VALUE: usize = 0x0cf8;
const SPRITE_FLAGS5: usize = 0x0be0;
const SPRITE_DEFL_BITS: usize = 0x0caa;
const SPRITE_Y_VEL: usize = 0x0d40;
const SPRITE_X_VEL: usize = 0x0d50;
const SPRITE_AI_STATE: usize = 0x0d80;
const SPRITE_A: usize = 0x0d90;
const SPRITE_STATE: usize = 0x0dd0;
const SPRITE_DELAY_MAIN: usize = 0x0df0;
const SPRITE_E: usize = 0x0e90;
const SPRITE_PAUSE: usize = 0x0f00;
const SPRITE_OAM_FLAGS: usize = 0x0f50;
const OVERLORD_GEN1: usize = 0x0b28;
const OVERLORD_GEN2: usize = 0x0b30;
const REPULSESPARK_TIMER: usize = 0x0fac;
const BLIND_HEAD_ANIM_COUNTER: usize = 0x0b69;
// NES_Ver2: MEMSTT, bird-travel status.
const BEAMOS_X_HI: usize = 0x1fe00;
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

// Topical split of this module (see zelda_rtl/*.rs).
mod rtl_asset_pack;
mod rtl_bridges;
mod rtl_recorder;
mod rtl_runtime;
use rtl_asset_pack::*;
pub use rtl_recorder::{SaveLoadCommand, StateRecoderMultiPatch, StateRecorder};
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

