use super::*;
use crate::game_state::save_format::{write_sram_checksum, LiveSave};
use crate::game_state::EquipmentItem;
use sha2::{Digest, Sha256};

// Captured from the pre-refactor 38a9515b implementation. Each case hashes
// the complete WRAM after interleaved owner writes, save import, and reset.
#[test]
fn save_progress_effects_match_frozen_baseline() {
    let mut results = String::new();
    for seed in 0..32u16 {
        let mut game = ZeldaState::new();
        for (index, byte) in game.ram.iter_mut().enumerate() {
            *byte = (index as u16).wrapping_mul(37).wrapping_add(seed * 13) as u8;
        }
    { let image = game.ram.clone(); game.import_wram_image(&image); }
        let seed_image = game.ram.clone();
        game.import_wram_image(&seed_image);
        game.sync_native_game_state_from_ram();
        let mut digest = Sha256::new();
        for room in 0..320 {
            game.game_state.inventory.save_progress
                .or_dungeon_info_word(room, (room as u16).wrapping_mul(73));
        }
        game.game_state.inventory.player_resources.set_current_health(seed as u8);
        game.game_state.inventory.items
            .grant_equipment(EquipmentItem::Bow, seed as u8);
        game.game_state.inventory.save_progress.xor_palace_index_x2(7);
        game.game_state.inventory.save_progress
            .set_hud_current_item_slot(8, seed as u8);
        game.game_state.inventory.save_progress.set_progress_indicator(seed as u8);
        game.game_state.inventory.save_progress.or_progress_flags(0x81);
        game.game_state.inventory.save_progress.xor_progress_flags(0x40);
        game.game_state.inventory.save_progress.or_progress_indicator_3(0x92);
        game.game_state.inventory.save_progress
            .clear_progress_indicator_3_bits(0x10);
        game.game_state.inventory.save_progress.set_map_icons_indicator(seed as u8);
        game.game_state.inventory.save_progress.set_which_starting_point(3);
        game.game_state.inventory.save_progress.xor_dark_world_state(0x40);
        game.game_state.inventory.save_progress
            .increment_pending_death_save_counter();
        for palace in 0..16 {
            game.game_state.inventory.save_progress
                .set_death_count_for_palace(palace, (palace as u16) * 113 + seed);
        }
        game.game_state.inventory.save_progress
            .set_total_death_save_counter(0xffff);
        game.game_state.inventory.save_progress.set_dungeon_info_checksum(0x5a5a);
        digest.update(&game.wram_image());
        // The former runtime publication is now an unchanged wire observation.
        digest.update(&game.wram_image());
        let save: Vec<u8> = (0..0x500)
            .map(|i| (i as u16 * 19 + seed * 7) as u8)
            .collect();
        game.replace_live_save(&save);
        digest.update(&game.wram_image());
        game.game_state.inventory.save_progress.request_post_message_refresh();
        digest.update(&game.wram_image());
        game.clear_live_save();
        digest.update(&game.wram_image());
        game.game_state.inventory.save_progress.set_progress_indicator(2);
        game.game_state.inventory.save_progress.or_dungeon_info_word(0x109, 0x82);
        digest.update(&game.wram_image());
        results.push_str(&format!("{:x}\n", digest.finalize()));
    }
    assert_eq!(
        results,
        include_str!("testdata/save-progress-effects-38a9515b.txt")
    );
}

#[test]
fn cartridge_save_skips_incomplete_primary_and_backup_blocks() {
    let ram = vec![0x39; 0x20000];
    for length in [0, 0x4ff, 0x500, 0x9ff, 0xa00, 0x13ff, 0x1400, 0x2000] {
        for slot in [0, 0x500, 0xa00] {
            let mut sram = vec![0xa5; length];
            LiveSave::from_wram(&ram).copy_to_sram(&mut sram, slot);
            write_sram_checksum(&mut sram, slot, 0x1234);
            let mut expected = vec![0xa5; length];
            for offset in [slot, slot + 0xf00] {
                if offset + 0x500 <= length {
                    expected[offset..offset + 0x500].fill(0x39);
                    expected[offset + 0x4fe] = 0x34;
                    expected[offset + 0x4ff] = 0x12;
                }
            }
            assert_eq!(sram, expected);
        }
    }
}

#[test]
fn native_progress_owns_only_its_records_and_mutates_without_save_bank_reload() {
    let mut game = ZeldaState::new();
    for (index, byte) in game.ram.iter_mut().enumerate() {
        *byte = (index * 37 + index / 251) as u8;
    }
    { let image = game.ram.clone(); game.import_wram_image(&image); }
    let seed_image = game.ram.clone();
    game.import_wram_image(&seed_image);
    game.sync_native_game_state_from_ram();
    let captured = game.game_state.inventory.save_progress.clone();
    let encoded = bincode::serialize(&captured).unwrap();
    assert_eq!(
        encoded.len(),
        687,
        "only 320 room records, named counters/flags, and seven runtime bytes"
    );
    let restored: crate::game_state::SaveProgressState = bincode::deserialize(&encoded).unwrap();
    assert_eq!(restored, captured);
    let mut projected = vec![0xa5; 0x20000];
    captured.encode_progress_to_ram(&mut projected);
    let mut expected = vec![0xa5; 0x20000];
    for range in [
        0xf000..0xf280,
        0xf3c5..0xf3cb,
        0xf3e7..0xf407,
        0xf4fe..0xf500,
    ] {
        expected[range.clone()].copy_from_slice(&game.wram_image()[range]);
    }
    assert_eq!(
        projected, expected,
        "progress must not encode another owner's bytes"
    );
    let old_flags = captured.progress_flags();
    let old_room = captured.dungeon_info_word(319);
    game.ram[0xf3c6] ^= 0xff;
    game.ram[0xf27e] ^= 0xff;
    game.game_state.inventory.player_resources.set_current_health(0x38);
    let foreign_before = game.wram_image()[0xf280..0xf3c5].to_vec();
    game.game_state.inventory.save_progress.or_progress_flags(0x80);
    game.game_state.inventory.save_progress.or_dungeon_info_word(319, 0x8000);
    assert_eq!(
        game.game_state.inventory.save_progress.progress_flags(),
        old_flags | 0x80
    );
    assert_eq!(
        game.game_state
            .inventory
            .save_progress
            .dungeon_info_word(319),
        old_room | 0x8000
    );
    assert_eq!(game.read_wram_byte(0xf3c6), old_flags | 0x80);
    assert_eq!(read_le_u16(&game.wram_image(), 0xf27e), old_room | 0x8000);
    assert_eq!(&game.wram_image()[0xf280..0xf3c5], foreign_before);
    assert_eq!(
        bincode::serialize(&captured).unwrap(),
        encoded,
        "captured snapshots must remain independent"
    );
}

#[test]
fn extended_room_indices_preserve_the_source_save_word_contract() {
    // The former SaveProgressState bank admitted all 640 words, not just
    // the 320 room records. Cover every alias and the first rejected index.
    let pattern: Vec<u8> = (0..0x20000).map(|i| (i * 37 + i / 251) as u8).collect();
    for room in 0..=640 {
        let mut game = ZeldaState::new();
        game.import_wram_image(&pattern);
        game.sync_native_game_state_from_ram();
        let before = if room < 640 {
            read_le_u16(&pattern, 0xf000 + room * 2)
        } else {
            0
        };
        assert_eq!(game.saved_room_flags(room), before);
        let flags = before | 0x800f;
        assert_eq!(game.add_saved_room_flags(room, 0x800f), flags);
        let mut expected = pattern.clone();
        if room < 640 {
            write_le_u16(&mut expected, 0xf000 + room * 2, flags);
        }
        assert_eq!(
            *game.wram_image(), expected,
            "room index {room}: missing or extra write"
        );
        assert_eq!(
            game.saved_room_flags(room),
            if room < 640 { flags } else { 0 }
        );
        assert_eq!(
            game.game_state.inventory.save_progress,
            crate::game_state::SaveProgressState::load_from_ram(&game.wram_image())
        );
        assert_eq!(
            game.game_state.inventory.player_resources,
            crate::game_state::InventoryState::load_from_ram(&expected).player_resources,
            "aliased resource writes retire at the source word"
        );
    }
}
