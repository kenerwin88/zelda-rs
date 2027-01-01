//! ZeldaState runtime tests — overworld.
//! Split mechanically from the hub file; bodies unchanged.

use super::*;
use crate::tile_definition::NativeTile;

#[test]
fn parity_probe_overworld_screen_loads_screen_properties() {
    let mut state = ZeldaState::new();
    state.assets = Some(probe_overworld_asset_pack(0x005a));
    state.set_indoor_flag(1);

    let screen = state.parity_probe_overworld_screen(0x005a);

    assert_eq!(screen, 0x005a);
    assert_eq!(read_le_u16(&state.wram_image(), 0x008a), 0x005a);
    assert_eq!(state.ram[0x001b], 0);
}

#[test]
fn overworld_map16_stripes_follow_rom_long_indexed_wram_reads_past_bg2_page() {
    let mut data = Vec::new();
    let mut ranges = vec![(0, 0); 71];
    put_test_asset(&mut data, &mut ranges, 70, vec![0; 9 * 8]);

    let mut state = ZeldaState::new();
    state.assets = Some(AssetPack::from_data_ranges(data, ranges));
    state.set_overworld_map16_load_state(OverworldMap16LoadState {
        src_off: 0x1802,
        dst_off: 0x001a,
        y_unit: 0x0008,
    });
    state.overworld_mut().transition.set_direction_bits(1);

    let crossed_page_words = [
        0x0dc4, 0x0c68, 0x0270, 0x0271, 0x0c6c, 0x0272, 0x0273, 0x0c69,
    ];
    for (index, value) in crossed_page_words.into_iter().enumerate() {
        let source_offset = 0x2032 + index * 0x80;
        write_le_u16(&mut state.ram, DUNG_BG2 + source_offset, value);
    }

    state.buffer_and_build_map16_stripes_x(0);

    let captured = std::array::from_fn(|index| {
        state
            .game_state
            .world
            .transient
            .overworld_map16_stripe_word(index)
    });
    assert_eq!(captured, crossed_page_words);
}

#[test]
fn overworld_tile_attribute_uses_map16_and_map8_assets() {
    let mut state = ZeldaState::new();
    state.scroll_mut().set_overworld_offset_base_y(0x20);
    state.scroll_mut().set_overworld_offset_mask_y(0x1f);
    state.scroll_mut().set_overworld_offset_base_x(3);
    state.scroll_mut().set_overworld_offset_mask_x(0x3f);
    state.dungeon_room_tilemaps_mut().set_bg2_tile(32, 5);

    let mut data = vec![0; 0x100];
    write_le_u16(&mut data, (5 * 4 + 2) * 2, 0x4007);
    data[0x80 + 7] = 0x10;
    let mut ranges = vec![(0, 0); 164];
    ranges[70] = (0, 0x80);
    ranges[163] = (0x80, 0x100);
    state.assets = Some(AssetPack::from_data_ranges(data, ranges));

    assert_eq!(
        state.overworld_tile_definition_at_location(4, 0x28),
        NativeTile::from_cartridge(0x11)
    );
}

#[test]
fn boomerang_bombs_book_and_desert_prayer_match_c_state() {
    let mut boom = ZeldaState::new();
    boom.follower_link_state_mut().set_filtered_joypad_h(0x40);
    boom.game_state.inventory.items.set_inventory_item(1, 1);
    boom.link_item_boomerang();
    assert_eq!(boom.game_state.player.follower_link.item_in_hand(), 0x80);
    assert_eq!(boom.game_state.minigame.flag_boomerang_in_place(), 1);
    assert_eq!(link_test_byte(&boom, LINK_DELAY_TIMER_SPIN_ATTACK), 6);
    assert_eq!(link_test_byte(&boom, LINK_CANT_CHANGE_DIRECTION) & 1, 1);

    set_link_test_byte(&mut boom, LINK_DELAY_TIMER_SPIN_ATTACK, 0);
    boom.ram[PLAYER_HANDLER_TIMER] = 1;
    boom.link_item_boomerang();
    assert_eq!(boom.game_state.player.follower_link.item_in_hand(), 0);
    assert_eq!(boom.ram[PLAYER_HANDLER_TIMER], 0);
    assert_eq!(
        boom.game_state.player.follower_link.button_mask_b_y() & 0x40,
        0
    );
    assert_eq!(link_test_byte(&boom, LINK_CANT_CHANGE_DIRECTION) & 1, 0);

    let mut bombs = ZeldaState::new();
    bombs.follower_link_state_mut().set_filtered_joypad_h(0x40);
    bombs.game_state.inventory.player_resources.set_bombs(1);
    bombs.link_item_bombs();
    // C `AncillaAdd_Bomb(7, 1)` allocates via `Ancilla_AllocInit(7, 1)`, which
    // for ancilla types 7/8 walks slots [limit..0], so slot 1 receives the
    // bomb ancilla. See zelda3/src/ancilla.c:5763 and ancilla.c:6990.
    assert_eq!(bombs.ancilla(1).ancilla_type, 7);
    assert_eq!(
        bombs.game_state.player.follower_link.button_mask_b_y() & 0x40,
        0
    );
    assert_eq!(link_test_byte(&bombs, LINK_ITEM_BOMBS), 0);
    assert_eq!(bombs.game_state.player.follower_link.item_in_hand(), 0);

    let mut book = ZeldaState::new();
    book.follower_link_state_mut().set_filtered_joypad_h(0x40);
    book.link_item_book();
    assert_eq!(book.game_state.system_signals.sound_effect_1() & 0x3f, 60);

    let mut prayer = ZeldaState::new();
    prayer.follower_link_state_mut().set_filtered_joypad_h(0x40);
    prayer.ram[ITEM_PICKUP_IN_PROGRESS_FLAG] = 1;
    prayer.frame_mut().set_main_module(9);
    set_link_test_byte(&mut prayer, LINK_DIRECTION, 0x0f);
    prayer.link_item_book();
    assert_eq!(prayer.game_state.frame.submodule, 5);
    assert_eq!(prayer.game_state.frame.saved_module_for_menu, 9);
    assert_eq!(prayer.game_state.frame.main_module, 14);
    assert_eq!(prayer.game_state.frame.modal_pause_flag, 1);
    assert_eq!(
        prayer
            .game_state
            .player
            .follower_link
            .y_button_action_timer(),
        22
    );
    assert_eq!(prayer.game_state.player.follower_link.state_bits(), 2);
    assert_eq!(link_test_byte(&prayer, LINK_DIRECTION), 0);
    assert_eq!(prayer.game_state.system_signals.ambient_sound_effect(), 17);
    assert_eq!(prayer.game_state.system_signals.music_control(), 242);
}

#[test]
fn flute_item_countdown_and_weather_vane_branch_match_c_state() {
    let mut countdown = ZeldaState::new();
    countdown
        .follower_link_state_mut()
        .set_button_mask_b_y(0x40);
    countdown.ram[FLUTE_COUNTDOWN] = 2;
    countdown.link_item_flute();
    assert_eq!(countdown.ram[FLUTE_COUNTDOWN], 1);
    assert_eq!(
        countdown.game_state.player.follower_link.button_mask_b_y() & 0x40,
        0x40
    );

    let mut flute = ZeldaState::new();
    flute.follower_link_state_mut().set_filtered_joypad_h(0x40);
    flute.game_state.inventory.items.set_flute(2);
    flute.set_overworld_screen_word(0x18);
    set_link_test_word(&mut flute, LINK_Y_COORD, 0x780);
    set_link_test_word(&mut flute, LINK_X_COORD, 0x200);
    flute.link_item_flute();
    assert_eq!(flute.ram[FLUTE_COUNTDOWN], 128);
    assert_eq!(flute.game_state.system_signals.sound_effect_1(), 0);
    assert_eq!(flute.game_state.frame.submodule, 45);
    assert_eq!(flute.ancilla(4).ancilla_type, 55);

    let mut shovel_dispatch = ZeldaState::new();
    shovel_dispatch
        .follower_link_state_mut()
        .set_filtered_joypad_h(0x40);
    shovel_dispatch.game_state.inventory.items.set_flute(1);
    shovel_dispatch.link_item_shovel_and_flute();
    assert_eq!(
        shovel_dispatch
            .game_state
            .player
            .follower_link
            .position_mode(),
        1
    );
}

#[test]
fn mirror_item_crossing_and_follower_cleanup_match_core_state() {
    let mut mirror = ZeldaState::new();
    mirror.follower_link_state_mut().set_filtered_joypad_h(0x40);
    mirror.game_state.enhanced_features.set_bits(8);
    mirror.set_overworld_screen_word(0x40);
    set_link_test_word(&mut mirror, LINK_Y_COORD, 0x1234);
    set_link_test_word(&mut mirror, LINK_X_COORD, 0x5678);
    mirror.follower_link_state_mut().set_actual_x_velocity(7);
    mirror.follower_link_state_mut().set_actual_y_velocity(9);
    mirror.link_item_mirror();
    assert_eq!(mirror.wram_image()[LAST_LIGHT_VS_DARK_WORLD], 0x40);
    assert_eq!(mirror.overworld().bird_travel_destinations.destination(15).y, 0x1234);
    assert_eq!(mirror.overworld().bird_travel_destinations.destination(15).x, 0x5678);
    assert_eq!(mirror.game_state.frame.submodule, 35);
    assert_eq!(
        link_test_byte(&mirror, LINK_TRIGGERED_BY_WHIRLPOOL_SPRITE),
        1
    );
    assert_eq!(mirror.game_state.player.follower_link.handler_state(), 20);
    assert_eq!(
        mirror.game_state.player.follower_link.actual_x_velocity(),
        0
    );
    assert_eq!(
        mirror.game_state.player.follower_link.actual_y_velocity(),
        0
    );

    let mut crossing = ZeldaState::new();
    crossing.ram[LAST_LIGHT_VS_DARK_WORLD] = 0;
    crossing.set_overworld_screen_word(0x40);
    let mut data = vec![0; 0x100];
    data[0x80] = 1;
    let mut ranges = vec![(0, 0); 164];
    ranges[70] = (0, 0x80);
    ranges[163] = (0x80, 0x100);
    crossing.assets = Some(AssetPack::from_data_ranges(data, ranges));
    crossing.link_state_crossing_worlds();
    assert_eq!(crossing.game_state.frame.submodule, 44);
    assert_eq!(crossing.game_state.player.follower_link.handler_state(), 20);

    let mut follower = ZeldaState::new();
    follower.follower_state_mut().set_indicator(13);
    follower.follower_state_mut().set_dropped(1);
    set_link_test_byte(&mut follower, LINK_CAPE_MODE, 1);
    follower.handle_followers_after_mirroring();
    assert_eq!(follower.ram[SUPER_BOMB_INDICATOR_TIMER], 0xfe);
    assert_eq!(follower.ram[SUPER_BOMB_INDICATOR_COUNTER], 0);
    assert_eq!(follower.ram[FOLLOWER_INDICATOR], 0);
    assert_eq!(link_test_byte(&follower, LINK_CAPE_MODE), 0);
    assert_eq!(link_test_byte(&follower, LINK_BUNNY_TRANSFORM_TIMER), 0);
}

#[test]
fn item_tile_behavior_routes_overworld_attr_to_tile_execute() {
    let mut state = ZeldaState::new();
    state
        .tile_detect_position_mut()
        .set_location_calc_mask(0x01ff);
    state.scroll_mut().set_overworld_offset_mask_y(0x1f);
    state.scroll_mut().set_overworld_offset_mask_x(0x3f);
    state.dungeon_room_tilemaps_mut().set_bg2_tile(16, 7);

    let mut data = vec![0; 0x100];
    write_le_u16(&mut data, 7 * 4 * 2, 3);
    data[0x80 + 3] = 1;
    let mut ranges = vec![(0, 0); 164];
    ranges[70] = (0, 0x80);
    ranges[163] = (0x80, 0x100);
    state.assets = Some(AssetPack::from_data_ranges(data, ranges));

    state.tile_detect_main_handler(1);

    assert_eq!(state.game_state.player.tile_detection.collision_bits(), 0);
    assert_eq!(read_le_u16(&state.wram_image(), TILEDETECT_NORMAL_TILES), 1);
}


#[test]
fn pre_overworld_sprite_reset_phase_clears_old_sprite_slots_before_the_reload_tail() {
    let mut state = ZeldaState::new();
    {
        let mut sprite = state.sprite_mut(0);
        sprite.set_sprite_type(0x73);
        sprite.set_state(9);
    }

    state.sprite_begin_reload_all_overworld();

    assert_eq!(state.sprite(0).state, 0);
    assert_eq!(state.sprite(0).sprite_type, 0x73);
}

#[test]
fn c_overworld_handle_rain_color_math_branches_are_source_exact() {
    // C `src/overworld.c::OverworldOverlay_HandleRain` has exactly these
    // color-math branches: 3/88 -> $32, 5/44/90 -> $72, 36 -> SFX $36 and
    // $32, with every other frame leaving both values alone.
    for (frame_counter, expected_color_math, expected_sfx) in [
        (3, 0x32, 0x00),
        (88, 0x32, 0x00),
        (5, 0x72, 0x00),
        (44, 0x72, 0x00),
        (90, 0x72, 0x00),
        (36, 0x32, 0x36),
        (37, 0x55, 0x00),
    ] {
        let mut state = ZeldaState::new();
        state.game_state.frame.set_frame_counter(frame_counter);
        state.set_color_math_control(0x55);
        state.signals_mut().set_sound_effect_1(0);

        state.overworld_overlay_handle_rain();

        assert_eq!(
            state.game_state.display.palette_filter.color_math_control(),
            expected_color_math,
            "frame counter {frame_counter}",
        );
        assert_eq!(
            state.game_state.system_signals.sound_effect_1(),
            expected_sfx,
            "frame counter {frame_counter}",
        );
    }
}


#[test]
fn overworld_map32_decodes_packed_quadrants_across_cache_boundaries() {
    let mut data = Vec::new();
    let mut ranges = vec![(0, 0); 64];
    for quadrant in 0..4u8 {
        put_test_asset(
            &mut data,
            &mut ranges,
            60 + usize::from(quadrant),
            vec![1, 2, 3, 4 + quadrant, 0x12, 0x34, 5 + quadrant, 6, 7, 8, 0x56, 0x78],
        );
    }
    let mut state = ZeldaState::new();
    state.assets = Some(AssetPack::from_data_ranges(data, ranges));
    state.set_overworld_map16_decode_last(0xffff);
    for (input, expected) in [(6, 0x404), (8, 0x505), (10, 0x606)] {
        state.overworld_parse_map32_definition(DUNG_BG2, input);
        for (quadrant, offset) in [0, 2, 128, 130].into_iter().enumerate() {
            let delta = if input == 10 { 0 } else { quadrant as u16 };
            assert_eq!(read_le_u16(&state.ram, DUNG_BG2 + offset), expected + delta);
        }
    }
}

#[test]
fn overworld_stripe_headers_and_quarter_order_match_both_upload_layouts() {
    use crate::game_state::constants::UVRAM_DATA;
    let mut data = Vec::new();
    let mut ranges = vec![(0, 0); 71];
    put_test_asset(&mut data, &mut ranges, 70, vec![1, 0x80, 2, 0x40, 3, 0x20, 4, 0x10]);
    let mut state = ZeldaState::new();
    state.assets = Some(AssetPack::from_data_ranges(data, ranges));
    state.set_overworld_map16_load_state(OverworldMap16LoadState {
        src_off: 0x410, dst_off: 17, y_unit: 18,
    });
    state.overworld_mut().transition.set_direction_bits(2);
    assert_eq!(state.buffer_and_build_map16_stripes_x(1), 133);
    let words = |state: &ZeldaState, offsets: [usize; 7]| {
        offsets.map(|i| read_le_u16(&state.ram, UVRAM_DATA + 2 * i))
    };
    assert_eq!(words(&state, [1, 34, 67, 2, 35, 3, 36]),
               [0x402, 0x403, 0xc02, 0x8001, 0x4002, 0x2003, 0x1004]);
    state.overworld_mut().transition.set_direction_bits(8);
    assert_eq!(state.buffer_and_build_map16_stripes_y(1), 131);
    assert_eq!(words(&state, [1, 66, 2, 3, 34, 35, 130]),
               [0x880, 0xc80, 0x8001, 0x4002, 0x2003, 0x1004, 0x1004]);
}
