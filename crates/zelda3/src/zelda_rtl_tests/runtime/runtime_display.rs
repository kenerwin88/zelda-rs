//! ZeldaState runtime tests — display.
//! Split mechanically from the hub file; bodies unchanged.

use super::*;

#[test]
fn new_state_exposes_first_nmi_link_dma_source() {
    let state = ZeldaState::new();

    assert_eq!(&state.wram_image()[0..3], &[0x00, 0x80, 0x00]);
}

#[test]
fn rom_palette_words_fall_back_to_generated_assets_without_rom() {
    let mut state = ZeldaState::new();
    let ranges: [(u32, usize, u16); 14] = [
        (PALETTE_DUNGEON_BG_MAIN_SNES_ADDR, 79, 0x1111),
        (PALETTE_MAIN_SPRITE_SNES_ADDR, 80, 0x2222),
        (PALETTE_ARMOR_AND_GLOVES_SNES_ADDR, 81, 0x3333),
        (PALETTE_SWORD_SNES_ADDR, 82, 0x4444),
        (PALETTE_SHIELD_SNES_ADDR, 83, 0x5555),
        (PALETTE_SPRITE_AUX3_SNES_ADDR, 84, 0x6666),
        (PALETTE_MISC_SPRITE_INDOORS_SNES_ADDR, 85, 0x7777),
        (PALETTE_SPRITE_AUX1_SNES_ADDR, 86, 0x8888),
        (PALETTE_OVERWORLD_BG_MAIN_SNES_ADDR, 87, 0x9999),
        (PALETTE_OVERWORLD_BG_AUX12_SNES_ADDR, 88, 0xaaaa),
        (PALETTE_OVERWORLD_BG_AUX3_SNES_ADDR, 89, 0xbbbb),
        (PALETTE_PALACE_MAP_BG_SNES_ADDR, 90, 0xcccc),
        (PALETTE_PALACE_MAP_SPRITE_SNES_ADDR, 91, 0xdddd),
        (HUD_PALETTE_SNES_ADDR, 92, 0xeeee),
    ];
    let mut data = Vec::new();
    let mut asset_ranges = vec![(0, 0); 93];
    for &(_, asset, value) in &ranges {
        let start = data.len();
        data.extend_from_slice(&value.to_le_bytes());
        data.extend_from_slice(&(value ^ 0xffff).to_le_bytes());
        asset_ranges[asset] = (start, data.len());
    }
    state.assets = Some(AssetPack::from_data_ranges(data, asset_ranges));

    for &(base, _, value) in &ranges {
        assert_eq!(state.rom_or_asset_word_snes(base), Some(value));
        assert_eq!(state.rom_or_asset_word_snes(base + 2), Some(value ^ 0xffff));
    }
}



#[test]
fn link_zap_mosaic_bounces_between_zero_and_c0() {
    let mut state = ZeldaState::new();
    state.display_update().set_mosaic_level(0xb0);

    state.display_update().link_zap_handle_mosaic();

    assert_eq!(state.game_state.display.mosaic_level, 0xc0);
    assert_eq!(state.game_state.display.mosaic_direction, 1);
    assert_eq!(state.game_state.display.mosaic_copy, 0x63);
    assert_eq!(state.game_state.display.bg_mode, 9);

    state.display_update().set_mosaic_level(0x10);
    state.display_update().link_zap_handle_mosaic();
    assert_eq!(state.game_state.display.mosaic_level, 0);
    assert_eq!(state.game_state.display.mosaic_direction, 0);
    assert_eq!(state.game_state.display.mosaic_copy, 3);
}

#[test]
fn load_actual_gear_palettes_applies_enhanced_glove_color() {
    let mut state = ZeldaState::new();
    state.game_state.enhanced_features.set_bits(0x1000);
    state.game_state.inventory.items.set_inventory_item(20, 2);

    state.load_actual_gear_palettes();

    assert_eq!(
        read_le_u16(&state.wram_image(), AUX_PALETTE_BUFFER + 0xfd * 2),
        0x0376
    );
    assert_eq!(
        read_le_u16(&state.wram_image(), MAIN_PALETTE_BUFFER + 0xfd * 2),
        0x0376
    );
    assert_eq!(state.read_wram_byte(FLAG_UPDATE_CGRAM_IN_NMI), 2);
}

#[test]
fn screen_effects_hold_blank_until_next_span() {
    let mut state = ZeldaState::new();
    state.set_screen_effect(ScreenEffect::AttractWindows);
    state.dma.channel[6].mode = 0;
    state.dma.channel[6].b_adr = 0;

    assert_eq!(state.dma.channel[6].a_adr, 0xfa87);
    assert_eq!(state.dma.channel[6].a_bank, 0x0c);
    assert_eq!(state.dma.channel[6].b_adr, 0);
    assert_eq!(state.dma.channel[7].a_adr, 0xfa94);

    state.set_hdma_enable_mask(1 << 6);
    state.ppu.forced_blank = false;
    // One byte per entry reads the zero after 0xff as a terminator.
    assert!(state.screen_effects().scanlines.iter().all(|row| row.forced_blank));
    // In pair mode the same zero is data, followed by a new span at row 32.
    state.dma.channel[6].mode = 1;
    let rows = state.screen_effects().scanlines;
    assert!(rows[0].forced_blank);
    assert!(rows[31].forced_blank);
    assert!(!rows[32].forced_blank);
    assert!(!state.ppu.forced_blank);
}

#[test]
fn cgram_capture_preserves_dma_state() {
    let mut state = ZeldaState::new();
    state.set_hdma_enable_mask(0);
    state.dma.channel[1].hdma_active = true;
    state.dma.channel[6].hdma_active = true;
    let dma_before = state.dma.save_c_saveload();

    state.screen_effects();

    assert_eq!(state.dma.save_c_saveload(), dma_before);
}

#[test]
fn repeated_display_captures_preserve_dma_and_ppu_latches() {
    let mut state = ZeldaState::new();
    state.set_hdma_enable_mask(1 << 6);
    state.set_screen_effect(ScreenEffect::AttractWindows);
    state.dma.channel[6].mode = 0;
    state.dma.channel[6].b_adr = 0x0d;
    state.dma.channel[2].hdma_active = true;
    state.dma.channel[7].hdma_active = true;
    state.ppu.scroll_prev = 0x12;
    state.ppu.scroll_prev2 = 0x34;
    let dma_before = state.dma.save_c_saveload();
    let scroll_latches_before = (state.ppu.scroll_prev, state.ppu.scroll_prev2);
    let bg_scrolls_before: [(u16, u16); 4] = std::array::from_fn(|i| {
        (
            state.ppu.bg_layer[i].h_scroll,
            state.ppu.bg_layer[i].v_scroll,
        )
    });
    let mode7_before = (state.ppu.m7_matrix, state.ppu.m7_prev);

    for _ in 0..3 {
        state.screen_effects();
        assert_eq!(state.dma.save_c_saveload(), dma_before);
        assert_eq!(
            (state.ppu.scroll_prev, state.ppu.scroll_prev2),
            scroll_latches_before
        );
        assert_eq!(
            std::array::from_fn::<_, 4, _>(|i| {
                (
                    state.ppu.bg_layer[i].h_scroll,
                    state.ppu.bg_layer[i].v_scroll,
                )
            }),
            bg_scrolls_before
        );
        assert_eq!((state.ppu.m7_matrix, state.ppu.m7_prev), mode7_before);
    }
}

#[test]
fn simple_hdma_get_ptr_maps_mode7_zoom_tables() {
    let state = ZeldaState::new();

    assert_eq!(
        state.simple_hdma_get_ptr(0x0add27).unwrap()[0..4],
        [0x77, 0x01, 0x76, 0x01]
    );
    assert_eq!(
        state.simple_hdma_get_ptr(0x0ade07).unwrap()[0..4],
        [0x35, 0x01, 0x35, 0x01]
    );
    assert_eq!(
        state.simple_hdma_get_ptr(0x0adee7).unwrap()[0..4],
        [0x88, 0x00, 0x88, 0x00]
    );
    assert_eq!(
        state.simple_hdma_get_ptr(0x0adfc7).unwrap()[0..4],
        [0x70, 0x00, 0x70, 0x00]
    );
}

#[test]
fn name_file_x_scroll_both_horizontal_bits_match_c_rom_table() {
    let mut state = ZeldaState::new();
    state.follower_link_state_mut().set_joypad1h_last(0x03);
    state.set_select_file_name_column(21);

    state.name_file_check_for_scroll_input_x();

    let select_file = &state.game_state.messaging.select_file_menu;
    assert_eq!(select_file.name_column(), 53);
    assert_eq!(select_file.name_scroll_x_step(), 1);
    assert_eq!(select_file.name_scroll_x_direction(), 2);
}


#[test]
fn chr_half_slot_uploads_one_half_per_call_and_stops_after_the_pair() {
    // Packs 2 and 8 each have distinct first and second halves.
    let mut data = Vec::new();
    for index in 1..=8 {
        let offset: u16 = if index <= 2 { 0 } else { 0x600 };
        data.extend_from_slice(&offset.to_le_bytes());
    }
    for marker in [1, 2, 3, 4] {
        data.extend_from_slice(&[marker; 0x300]);
    }
    data.extend_from_slice(&8u16.to_le_bytes());
    let mut ranges = vec![(0, 0); 65];
    ranges[64] = (0, data.len());
    let mut state = ZeldaState::new();
    state.assets = Some(AssetPack::from_data_ranges(data, ranges));

    for (start, first, second, second_page) in [(7, 1, 2, 0x46), (17, 3, 3, 0x44)] {
        state.set_chr_halfslot_request(start);
        for (next, page, marker) in [(start + 1, 0x44, first), (0, second_page, second)] {
            state.request_graphics_upload(GraphicsUpload::Idle);
            state.graphics_load_chr_half_slot();
            let display = &state.game_state.display;
            assert_eq!(display.chr_halfslot_request, next);
            assert_eq!(display.pending_graphics_upload, GraphicsUpload::HalfSheet);
            assert_eq!(display.nmi_load_target_page(), page);
            let buffer = &state.wram_image()[NMI_BG_CHAR_HALF_BUFFER..][..0x400];
            assert_eq!(buffer, &[marker; 0x400]);
        }
        state.request_graphics_upload(GraphicsUpload::Idle);
        state.graphics_load_chr_half_slot();
        assert_eq!(state.game_state.display.pending_graphics_upload, GraphicsUpload::Idle);
    }
}
