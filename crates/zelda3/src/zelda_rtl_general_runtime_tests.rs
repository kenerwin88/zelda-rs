use super::*;
use crate::dialogue_ir::{
    DialogueIrKind, TEXT_CMD_2, TEXT_CMD_COLOR, TEXT_CMD_END_MESSAGE, TEXT_CMD_NAME,
    TEXT_CMD_NUMBER, TEXT_CMD_WAIT, TEXT_COMMAND_START_US,
};
use crate::game_state::constants::{
    ANCILLA_ALLOC_ROTATE, ANCILLA_TYPE, ANCILLA_X_LO, ANCILLA_X_VELOCITY, ANIMATED_TILE_DATA_SRC,
    BG2_X_SCROLL, BG_TILE_ANIMATION_COUNTDOWN, DIALOGUE_MESSAGE_INDEX, DMA_SOURCE_ADDR_0,
    DMA_SOURCE_ADDR_1, DMA_SOURCE_ADDR_10, DMA_SOURCE_ADDR_11, DMA_SOURCE_ADDR_12,
    DMA_SOURCE_ADDR_13, DMA_SOURCE_ADDR_14, DMA_SOURCE_ADDR_15, DMA_SOURCE_ADDR_16,
    DMA_SOURCE_ADDR_17, DMA_SOURCE_ADDR_18, DMA_SOURCE_ADDR_19, DMA_SOURCE_ADDR_2,
    DMA_SOURCE_ADDR_20, DMA_SOURCE_ADDR_21, DMA_SOURCE_ADDR_3, DMA_SOURCE_ADDR_4,
    DMA_SOURCE_ADDR_5, DMA_SOURCE_ADDR_6, DMA_SOURCE_ADDR_7, DMA_SOURCE_ADDR_8, DMA_SOURCE_ADDR_9,
    DUNG_BG1, DUNG_BG2, TM_COPY, TS_COPY,
};
use crate::game_state::constants::{FLAG_IS_ANCILLA_TO_PICK_UP, SPRITE_LIMIT_INSTANCE};
use crate::game_state::CachedSpriteCacheField;
use crate::game_state::FrameState;

fn test_sync_all(state: &mut ZeldaState) {
    state.ram[0x42] = state.ram[0x42].wrapping_add(1);
}





fn link_test_byte(state: &ZeldaState, addr: usize) -> u8 {
    state.read_wram_byte(addr)
}

fn set_link_test_byte(state: &mut ZeldaState, addr: usize, value: u8) {
    state.write_wram_byte(addr, value);
}

fn link_test_word(state: &ZeldaState, addr: usize) -> u16 {
    state.read_wram_image_word(addr, 2)
}

fn set_link_test_word(state: &mut ZeldaState, addr: usize, value: u16) {
    state.write_wram_word(addr, value);
}

fn put_test_asset(data: &mut Vec<u8>, ranges: &mut [(usize, usize)], index: usize, bytes: Vec<u8>) {
    let start = data.len();
    data.extend(bytes);
    ranges[index] = (start, data.len());
}

fn pack_test_memblk_arrays(items: &[Vec<u8>]) -> Vec<u8> {
    assert!(!items.is_empty());
    let payload_before_last = items[..items.len() - 1].iter().map(Vec::len).sum::<usize>();
    let wide_offsets = payload_before_last >= 65536;
    let mut data = Vec::new();
    let mut offset = 0usize;
    for item in &items[..items.len() - 1] {
        offset += item.len();
        if wide_offsets {
            data.extend_from_slice(&(offset as u32).to_le_bytes());
        } else {
            data.extend_from_slice(&(offset as u16).to_le_bytes());
        }
    }
    for item in items {
        data.extend_from_slice(item);
    }
    let marker = if wide_offsets {
        8192 + items.len() - 1
    } else {
        items.len() - 1
    };
    data.extend_from_slice(&(marker as u16).to_le_bytes());
    data
}

fn dialogue_source_sidecar_asset(messages: &[Vec<u8>]) -> Vec<u8> {
    let state = ZeldaState::new();
    let table = messages
        .iter()
        .map(|message| state.dialogue_ir_for_decoded_bytes(message))
        .collect::<Vec<_>>();
    let mut asset = DIALOGUE_SOURCE_SIDECAR_MAGIC.to_vec();
    asset.extend(bincode::serialize(&table).unwrap());
    asset
}

fn asset_pack_with_named_assets(
    data: Vec<u8>,
    ranges: Vec<(usize, usize)>,
    named_assets: &[(usize, &str)],
) -> AssetPack {
    let mut names = vec![String::new(); ranges.len()];
    for &(index, name) in named_assets {
        names[index] = name.to_string();
    }
    AssetPack::from_named_data_ranges(data, ranges, names)
}

fn test_asset_pack_bytes(named_assets: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let mut key_signature = Vec::new();
    for &(name, _) in named_assets {
        key_signature.extend_from_slice(name.as_bytes());
        key_signature.push(0);
    }
    let mut bytes = Vec::new();
    bytes.extend_from_slice(ASSET_SIGNATURE_PREFIX);
    bytes.extend_from_slice(&[0; 64]);
    bytes.extend_from_slice(&(named_assets.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&(key_signature.len() as u32).to_le_bytes());
    for (_, payload) in named_assets {
        bytes.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    }
    bytes.extend_from_slice(&key_signature);
    for (_, payload) in named_assets {
        while bytes.len() & 3 != 0 {
            bytes.push(0);
        }
        bytes.extend_from_slice(payload);
    }
    bytes
}

fn probe_entrance_asset_pack(entrance_index: usize, room: u16) -> AssetPack {
    let mut data = Vec::new();
    let mut ranges = vec![(0, 0); 56];
    let byte_len = entrance_index + 1;
    let word_len = (entrance_index + 1) * 2;

    let mut rooms = vec![0; word_len];
    write_le_u16(&mut rooms, entrance_index * 2, room);
    put_test_asset(&mut data, &mut ranges, 11, rooms);

    put_test_asset(&mut data, &mut ranges, 12, vec![0; byte_len * 8]);
    for asset in [13, 14, 15, 16, 17, 18, 26] {
        put_test_asset(&mut data, &mut ranges, asset, vec![0; word_len]);
    }
    for asset in [19, 20, 21, 22, 23, 24, 25, 27] {
        put_test_asset(&mut data, &mut ranges, asset, vec![0; byte_len]);
    }
    put_test_asset(&mut data, &mut ranges, 53, Vec::new());
    put_test_asset(&mut data, &mut ranges, 54, vec![0; 116]);
    put_test_asset(&mut data, &mut ranges, 55, Vec::new());

    AssetPack::from_data_ranges(data, ranges)
}

fn probe_overworld_asset_pack(screen: usize) -> AssetPack {
    let mut data = Vec::new();
    let mut ranges = vec![(0, 0); 109];
    put_test_asset(&mut data, &mut ranges, 107, vec![1; screen + 1]);
    put_test_asset(&mut data, &mut ranges, 108, vec![0; screen + 1]);
    AssetPack::from_data_ranges(data, ranges)
}

// Topical test files split out of this hub (see the declarations' paths).
#[path = "zelda_rtl_tests/runtime/runtime_audio.rs"]
mod runtime_audio;
#[path = "zelda_rtl_tests/runtime/runtime_dialogue.rs"]
mod runtime_dialogue;
#[path = "zelda_rtl_tests/runtime/runtime_display.rs"]
mod runtime_display;
#[path = "zelda_rtl_tests/runtime/runtime_dungeon.rs"]
mod runtime_dungeon;
#[path = "zelda_rtl_tests/runtime/runtime_dungeon_roles.rs"]
mod runtime_dungeon_roles;
#[path = "zelda_rtl_tests/runtime/runtime_entity_tiles.rs"]
mod runtime_entity_tiles;
#[path = "zelda_rtl_tests/runtime/runtime_entrance_backup.rs"]
mod runtime_entrance_backup;
#[path = "zelda_rtl_tests/runtime/runtime_boss_prize_countdown.rs"]
mod runtime_boss_prize_countdown;
#[path = "zelda_rtl_tests/runtime/runtime_water_hdma_window.rs"]
mod runtime_water_hdma_window;
#[path = "zelda_rtl_tests/runtime/runtime_door_step_owner.rs"]
mod runtime_door_step_owner;
#[path = "zelda_rtl_tests/runtime/runtime_blast_wall_owner.rs"]
mod runtime_blast_wall_owner;
#[path = "zelda_rtl_tests/runtime/runtime_spawn_record_carry.rs"]
mod runtime_spawn_record_carry;
#[path = "zelda_rtl_tests/runtime/runtime_boss_prize_retry.rs"]
mod runtime_boss_prize_retry;
#[path = "zelda_rtl_tests/runtime/runtime_items.rs"]
mod runtime_items;
#[path = "zelda_rtl_tests/runtime/runtime_misc.rs"]
mod runtime_misc;
#[path = "zelda_rtl_tests/runtime/runtime_object_records.rs"]
mod runtime_object_records;
#[path = "zelda_rtl_tests/runtime/runtime_overworld.rs"]
mod runtime_overworld;
#[path = "zelda_rtl_tests/runtime/runtime_palette_backup.rs"]
mod runtime_palette_backup;
#[path = "zelda_rtl_tests/runtime/runtime_player_collision.rs"]
mod runtime_player_collision;
#[path = "zelda_rtl_tests/runtime/runtime_player_transitions.rs"]
mod runtime_player_transitions;
#[path = "zelda_rtl_tests/runtime/runtime_scroll_bounds.rs"]
mod runtime_scroll_bounds;
#[path = "zelda_rtl_tests/runtime/runtime_spotlight.rs"]
mod runtime_spotlight;
#[path = "zelda_rtl_tests/runtime/runtime_sprites.rs"]
mod runtime_sprites;
#[path = "zelda_rtl_tests/runtime/runtime_startup.rs"]
mod runtime_startup;
#[path = "zelda_rtl_tests/runtime/runtime_tile_behavior.rs"]
mod runtime_tile_behavior;
#[path = "zelda_rtl_tests/runtime/runtime_tile_definitions.rs"]
mod runtime_tile_definitions;
#[path = "zelda_rtl_tests/runtime/runtime_world_transient_owners.rs"]
mod runtime_world_transient_owners;







