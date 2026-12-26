//! Zelda 3 game logic — modern native Rust implementation of *The Legend of
//! Zelda: A Link to the Past*.

#![cfg_attr(not(test), allow(dead_code))]

pub mod chr_source;
pub mod config;
pub mod debug_env;
pub mod game_output;
pub(crate) mod game_state;
pub mod modern_audio;
pub mod modern_audio_sequence;
pub mod modern_music_catalog;
pub mod modern_music_globals;
mod modern_sample_bank;
pub mod modern_sfx_catalog;
pub mod modern_sfx_dsp_catalog;
pub mod modern_sfx_pitch_catalog;
pub mod pacing;
mod spc_driver_clock;
pub(crate) mod tile_definition;
pub mod types;
pub mod util;
pub mod zelda_rtl;

pub use chr_source::{
    chr_content_hash32, LogicalChrSrc, VramChrSourceTable, CHR_KIND_BG, CHR_KIND_BG3,
    CHR_KIND_BG_ANIM, CHR_KIND_BG_STREAM, CHR_KIND_LINK, CHR_KIND_LINK_CONTENT, CHR_KIND_NONE,
    CHR_KIND_SPRITE, CHR_LINK_SRC_RAM_FLAG, VRAM_CHR_SLOTS,
};
pub use game_state::{
    CachedSpriteCacheField, OverworldMap16LoadState, SmallOverworldMap16ScrollBackupState,
};
pub use pacing::{PacingConfig, PacingState};
pub use zelda3_dialogue as dialogue_ir;
pub use zelda_rtl::{Bg3VwfGlyphRun, ZeldaState, SRAM_SIZE, VRAM_WORDS};

pub const RUN_MAIN: u8 = 1;
pub const RUN_POLY: u8 = 2;
