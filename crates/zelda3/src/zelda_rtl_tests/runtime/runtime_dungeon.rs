//! ZeldaState runtime tests — dungeon.
//! Split mechanically from the hub file; bodies unchanged.

use super::*;
use crate::tile_definition::NativeTile;

#[test]
fn parity_probe_direct_entrance_loads_room_from_entrance_assets() {
    let mut state = ZeldaState::new();
    state.assets = Some(probe_entrance_asset_pack(0x2a, 0x0122));

    let room = state.parity_probe_direct_entrance(0x2a);

    assert_eq!(room, 0x0122);
    assert_eq!(read_le_u16(&state.wram_image(), 0x048e), 0x0122);
    assert_eq!(state.ram[0x001b], 1);
}

#[test]
fn parity_probe_dungeon_room_marks_room_as_indoor_surface() {
    let mut state = ZeldaState::new();

    let room = state.parity_probe_dungeon_room(0x002d);

    assert_eq!(room, 0x002d);
    assert_eq!(read_le_u16(&state.wram_image(), 0x048e), 0x002d);
    assert_eq!(read_le_u16(&state.wram_image(), 0x00a0), 0x002d);
    assert_eq!(state.ram[0x001b], 1);
}

#[test]
fn triforce_poly_step0_falls_through_once_like_c() {
    let mut state = ZeldaState::new();
    state.attract_scene_mut().set_intro_step_index(0);
    state.game_state.poly.poly_runtime_mut().set_config1(10);
    state.frame_mut().set_subsubmodule(8);
    state.game_state.poly.poly_runtime_mut().set_angle_a(7);
    state.game_state.poly.poly_runtime_mut().set_angle_b(11);

    state.triforce_room_handle_poly();

    assert_eq!(state.game_state.poly.runtime.config1(), 8);
    assert_eq!(state.game_state.ending.attract_scene.intro_step_index(), 0);
    assert_eq!(state.game_state.frame.subsubmodule, 8);
    assert_eq!(state.game_state.poly.runtime.angle_a(), 8);
    assert_eq!(state.game_state.poly.runtime.angle_b(), 13);
    assert_eq!(
        state.game_state.ending.attract_scene.intro_did_run_step(),
        1
    );
    assert_eq!(state.ram[0x1e02], 0);
    assert_eq!(
        state.game_state.ending.attract_scene.intro_frame_counter(),
        1
    );
}


#[test]
fn outdoor_y_collision_starts_falling_into_pit() {
    let mut state = ZeldaState::new();
    state.set_indoor_flag(0);
    state.tile_detect_position_mut().or_pit_tile(5);

    state.start_movement_collision_checks_y_handle_outdoors();

    assert_eq!(link_test_byte(&state, LINK_SPRITE_OAM_STATE_TIMER), 9);
    assert_eq!(state.game_state.player.follower_link.near_pit_state(), 1);
    assert_eq!(state.game_state.player.follower_link.handler_state(), 1);
}

#[test]
fn outdoor_x_deepwater_without_flippers_hops_from_safe_return() {
    let mut state = ZeldaState::new();
    state.set_indoor_flag(0);
    set_link_test_byte(&mut state, LINK_DIRECTION_LAST, 3);
    set_link_test_byte(&mut state, LINK_LAST_DIRECTION_MOVED_TOWARDS, 3);
    state.tile_detect_position_mut().set_deepwater(4);
    set_link_test_byte(&mut state, LINK_Y_COORD_SAFE_RETURN_LO, 0x34);
    set_link_test_byte(&mut state, LINK_Y_COORD_SAFE_RETURN_HI, 0x12);
    set_link_test_byte(&mut state, LINK_X_COORD_SAFE_RETURN_LO, 0x78);
    set_link_test_byte(&mut state, LINK_X_COORD_SAFE_RETURN_HI, 0x56);

    state.start_movement_collision_checks_x_handle_outdoors();

    assert_eq!(link_test_word(&state, LINK_Y_COORD), 0x1234);
    assert_eq!(link_test_word(&state, LINK_X_COORD), 0x5678);
    assert_eq!(link_test_byte(&state, LINK_IS_IN_DEEP_WATER), 1);
    assert_eq!(
        state.game_state.player.follower_link.swim_direction_flags(),
        3
    );
    assert_eq!(
        state.game_state.player.follower_link.actual_x_velocity(),
        16
    );
    assert_eq!(state.game_state.player.follower_link.actual_y_velocity(), 0);
    assert_eq!(
        state.game_state.player.follower_link.actual_z_velocity(),
        24
    );
    assert_eq!(
        state.game_state.player.follower_link.incapacitated_timer(),
        16
    );
    assert_eq!(state.game_state.player.follower_link.auxiliary_state(), 1);
    assert_eq!(state.game_state.player.follower_link.handler_state(), 6);
}

#[test]
fn outdoor_y_spike_damage_rebounds_and_unequips_cape() {
    let mut state = ZeldaState::new();
    state.tile_detect_position_mut().set_spike_cactus_tiles(1);
    set_link_test_byte(&mut state, LINK_LAST_DIRECTION_MOVED_TOWARDS, 0);
    set_link_test_byte(&mut state, LINK_DISABLE_SPRITE_DAMAGE, 1);
    set_link_test_byte(&mut state, LINK_ELECTROCUTE_ON_TOUCH, 1);
    set_link_test_word(&mut state, LINK_Y_COORD, 0x40);

    state.start_movement_collision_checks_y_handle_outdoors();

    assert_eq!(link_test_byte(&state, LINK_GIVE_DAMAGE), 8);
    assert_eq!(link_test_byte(&state, LINK_BUNNY_TRANSFORM_TIMER), 32);
    assert_eq!(link_test_byte(&state, LINK_DISABLE_SPRITE_DAMAGE), 0);
    assert_eq!(link_test_byte(&state, LINK_ELECTROCUTE_ON_TOUCH), 0);
    assert_eq!(
        state.game_state.player.follower_link.actual_y_velocity(),
        24
    );
    assert_eq!(state.game_state.player.follower_link.actual_x_velocity(), 0);
    assert_eq!(
        state.game_state.player.follower_link.actual_z_velocity(),
        36
    );
    assert_eq!(
        state.game_state.player.follower_link.incapacitated_timer(),
        24
    );
    assert_eq!(state.game_state.player.follower_link.auxiliary_state(), 1);
}

#[test]
fn outdoor_x_spike_damage_applies_tile_rebound() {
    let mut state = ZeldaState::new();
    state.tile_detect_position_mut().set_spike_cactus_tiles(1);
    set_link_test_byte(&mut state, LINK_LAST_DIRECTION_MOVED_TOWARDS, 2);
    set_link_test_word(&mut state, LINK_X_COORD, 0x40);

    state.start_movement_collision_checks_x_handle_outdoors();

    assert_eq!(link_test_byte(&state, LINK_GIVE_DAMAGE), 8);
    assert_eq!(
        state.game_state.player.follower_link.actual_x_velocity(),
        24
    );
    assert_eq!(state.game_state.player.follower_link.actual_y_velocity(), 0);
    assert_eq!(
        state.game_state.player.follower_link.actual_z_velocity(),
        36
    );
    assert_eq!(
        state.game_state.player.follower_link.incapacitated_timer(),
        24
    );
    assert_eq!(state.game_state.player.follower_link.auxiliary_state(), 1);
}

#[test]
fn outdoor_x_misc_bugfix_runs_slope_check_while_dashing_vertically() {
    let mut state = ZeldaState::new();
    state.follower_link_state_mut().set_running_state(1);
    state.follower_link_state_mut().set_facing(0);
    set_link_test_byte(&mut state, LINK_X_VEL, 1);
    state.tile_detect_position_mut().set_slope_collision_bits(5);
    set_link_test_word(&mut state, LINK_X_COORD, 0x44);
    state.game_state.enhanced_features.set_bits(0x1000);

    state.start_movement_collision_checks_x_handle_outdoors();

    assert_eq!(link_test_word(&state, LINK_X_COORD), 0x40);
    assert_eq!(link_test_byte(&state, LINK_MOVING_AGAINST_DIAG_TILE), 0x25);
}

#[test]
fn cache_camera_properties_if_outdoors_snapshots_scroll_state() {
    let mut state = ZeldaState::new();
    state.ppu_scroll_mut().set_bg2_live(0x1111, 0x2222);
    set_link_test_word(&mut state, LINK_Y_COORD, 0x3333);
    set_link_test_word(&mut state, LINK_X_COORD, 0x4444);
    state.room_bounds_mut().set_y_bound(0, 0x5555);
    state.room_bounds_mut().set_x_bound(2, 0x6666);
    state.camera_mut().set_up_down_scroll_target(0x7777);
    state.camera_mut().set_left_right_scroll_target_end(0x8888);
    state.camera_mut().set_camera_y_coord_scroll_low(0x9999);
    state.set_quadrant_fullsize_y(2);
    set_link_test_byte(&mut state, LINK_QUADRANT_Y, 2);
    state.follower_link_state_mut().set_facing(8);
    state.follower_link_state_mut().set_lower_level_state(1);
    state.ram[IS_STANDING_IN_DOORWAY] = 2;
    state.game_state.dungeon.stair_movement.set_current_floor(0xff);

    state.cache_camera_properties_if_outdoors();

    assert_eq!(
        state
            .game_state
            .display
            .ppu_scroll_copy
            .bg2_h_copy2_cached(),
        0x1111
    );
    assert_eq!(
        state
            .game_state
            .display
            .ppu_scroll_copy
            .bg2_v_copy2_cached(),
        0x2222
    );
    assert_eq!(link_test_word(&state, LINK_Y_COORD_CACHED), 0x3333);
    assert_eq!(link_test_word(&state, LINK_X_COORD_CACHED), 0x4444);
    assert_eq!(
        state.game_state.world.transient.cached_room_bounds_y_start,
        0x5555
    );
    assert_eq!(
        state.game_state.world.transient.cached_room_bounds_x_end,
        0x6666
    );
    assert_eq!(
        read_le_u16(&state.wram_image(), UP_DOWN_SCROLL_TARGET_CACHED),
        0x7777
    );
    assert_eq!(
        read_le_u16(&state.wram_image(), LEFT_RIGHT_SCROLL_TARGET_END_CACHED),
        0x8888
    );
    assert_eq!(
        read_le_u16(&state.wram_image(), CAMERA_Y_COORD_SCROLL_LOW_CACHED),
        0x9999
    );
    assert_eq!(state.read_wram_byte(QUADRANT_FULLSIZE_Y_CACHED), 2);
    assert_eq!(link_test_byte(&state, LINK_QUADRANT_Y_CACHED), 2);
    assert_eq!(link_test_byte(&state, LINK_DIRECTION_FACING_CACHED), 8);
    assert_eq!(link_test_byte(&state, LINK_IS_ON_LOWER_LEVEL_CACHED), 1);
    assert_eq!(state.read_wram_byte(IS_STANDING_IN_DOORWAY_CACHED), 2);
    assert_eq!(state.wram_image()[DUNG_CUR_FLOOR_CACHED], 0xff);
}

#[test]
fn dungeon_layer_change_updates_floor_room_and_visited_flags() {
    let mut state = ZeldaState::new();
    state.set_dungeon_room(0x0104);
    state.ram[ABOUT_TO_JUMP_OFF_LEDGE] = 1;
    state.set_quadrant_fullsize_y(1);
    state.set_quadrant_fullsize_x(1);
    set_link_test_byte(&mut state, LINK_QUADRANT_Y, 1);
    set_link_test_byte(&mut state, LINK_QUADRANT_X, 1);

    state.dungeon_handle_layer_change();

    assert_eq!(state.game_state.world.location.dungeon_room(), 0x0114);
    assert_eq!(link_test_byte(&state, LINK_IS_ON_LOWER_LEVEL_MIRROR), 1);
    assert_eq!(state.game_state.player.follower_link.lower_level_state(), 1);
    assert_eq!(state.read_wram_byte(ABOUT_TO_JUMP_OFF_LEDGE), 0);
    assert_ne!(read_le_u16(&state.wram_image(), DUNG_QUADRANTS_VISITED), 0);

    state
        .game_state.dungeon.stair_movement
        .set_kind_of_in_room_staircase_word(2);
    state.follower_link_state_mut().set_lower_level_state(0);
    state.dungeon_handle_layer_change();
    assert_eq!(state.game_state.player.follower_link.lower_level_state(), 0);
}

#[test]
fn push_block_target_flag_reads_dungeon_attr_table() {
    let mut state = ZeldaState::new();
    state.follower_link_state_mut().set_lower_level_state(1);
    state
        .dungeon_bg2_attributes_mut()
        .set_bg2_attr(0x1000 + 0x145, 0x72);

    assert_eq!(
        state.push_block_target_tile(5, 0x28),
        NativeTile::from_cartridge(0x72)
    );
}

#[test]
fn push_block_attempt_checks_both_target_tiles() {
    let mut state = ZeldaState::new();
    state
        .tile_detect_position_mut()
        .set_location_calc_mask(0x01ff);
    set_link_test_byte(&mut state, LINK_LAST_DIRECTION_MOVED_TOWARDS, 0);
    state
        .dungeon_bg2_attributes_mut()
        .set_bg2_attr(0x18 * 8 + 4, 0);
    state
        .dungeon_bg2_attributes_mut()
        .set_bg2_attr(0x18 * 8 + 5, 11);

    assert!(state.push_block_attempt_to_push_the_block(0, 0x20, 0x20));

    state
        .dungeon_bg2_attributes_mut()
        .set_bg2_attr(0x18 * 8 + 5, 9);
    assert!(!state.push_block_attempt_to_push_the_block(0, 0x20, 0x20));
}


#[test]
fn dungeon_map_floor_selection_respects_every_source_lower_bound() {
    // Every scrollable dungeon's lower bound from the source floor table.
    for (palace, bottom) in [
        (0, 0u8),
        (2, 0xfe),
        (6, 0),
        (8, 1),
        (10, 0xff),
        (14, 0xff),
        (18, 0xfa),
        (20, 1),
        (22, 0xff),
        (24, 0xfe),
        (26, 0),
    ] {
        let mut state = ZeldaState::new();
        state.game_state.inventory.save_progress.set_palace_index_x2(palace);
        state.set_dungeon_map_current_floor(0xa500 | u16::from(bottom));
        state.follower_link_state_mut().set_joypad1h_last(4);
        state.ppu_scroll_mut().set_bg2_v_copy2(0x240);
        state.dungeon_map_handle_movement_input();
        assert_eq!(
            state.game_state.dungeon_map_display.dungmap_cur_floor(),
            u16::from(bottom)
        );
        assert_eq!(
            state
                .game_state
                .dungeon_map_display
                .dungmap_floor_scroll_step(),
            0
        );
        assert_eq!(
            state.game_state.display.ppu_scroll_copy.bg2_v_copy2(),
            0x240
        );
    }
}

#[test]
fn dungeon_map_floor_selection_uses_word_increments_across_byte_wrap() {
    for (floor, input, expected) in [(0xff, 8, 0x100), (1, 4, 0)] {
        let mut state = ZeldaState::new();
        state.game_state.inventory.save_progress.set_palace_index_x2(2);
        state.set_dungeon_map_current_floor(floor);
        state.follower_link_state_mut().set_joypad1h_last(input);
        state.dungeon_map_handle_floor_select();
        assert_eq!(
            state.game_state.dungeon_map_display.dungmap_cur_floor(),
            expected
        );
        assert_eq!(
            state
                .game_state
                .dungeon_map_display
                .dungmap_floor_scroll_step(),
            1
        );
    }
}


#[test]
fn trinexx_breath_tile_collision_checkpoint_resumes_to_the_atomic_breath() {
    for sprite_type in [0xccu8, 0xcd] {
        let mut state = ZeldaState::new();
        state.oam_state_mut().set_current_pointer(OAM_BUF as u16);
        state.sprite_mut(12).set_sprite_type(sprite_type);
        state.sprite_mut(12).set_state(9);
        state.sprite_mut(12).set_e(1);
        state.sprite_mut(12).set_subtype2(0x32);
        state.sprite_mut(12).set_x_velocity(0x10);
        state.sprite_mut(12).set_x_low(0x45);
        state.sprite_mut(12).set_x_high(8);
        state.sprite_mut(12).set_y_low(0xa9);
        state.sprite_mut(12).set_y_high(0x15);
        let mut atomic = state.clone();
        if sprite_type == 0xcc {
            atomic.sprite_cc(12);
        } else {
            atomic.sprite_cd(12);
        }
        assert!(state.trinexx_breath_until_tile_collision(12));
        assert_eq!(state.sprite(12).subtype2, 0x33);
        assert_eq!(state.sprite(12).state, 9);
        state
            .sprite_update()
            .trinexx_breath_after_tile_collision(12);
        assert_eq!(
            *state.wram_image(),
            *atomic.wram_image(),
            "breath type {sprite_type:#x}"
        );
        assert_eq!(state.game_state.sprites, atomic.game_state.sprites);
        assert_eq!(state.game_state.oam, atomic.game_state.oam);
    }
}

#[test]
fn c_dungeon_cache_trans_sprites_resumes_after_slot15_state_clear() {
    // The ROM step at $09:c17f commits the first loop statement from
    // sprite.c Dungeon_CacheTransSprites: alt_sprite_state[15] = 0. The
    // cache flag was written just before it, but no type/position/dynamic
    // field and no lower slot has been touched yet.
    let mut state = ZeldaState::new();
    state.set_indoor_flag(1);
    for slot in 0..16 {
        let mut live = state.sprite_mut(slot);
        live.set_state(9);
        live.set_sprite_type(0x20 + slot as u8);
        live.set_x_low(0x30 + slot as u8);
        live.set_x_high(0x40 + slot as u8);
        live.set_y_low(0x50 + slot as u8);
        live.set_y_high(0x60 + slot as u8);
        live.set_graphics(0x70 + slot as u8);
        live.set_a(0x80 + slot as u8);
    }
    for field in CachedSpriteCacheField::C_SOURCE_ORDER {
        for slot in 0..16 {
            state.ram[field.alt_address() + slot] = 0xa5;
        }
    }
    state.sync_native_game_state_from_ram();
    let mut atomic = state.clone();
    let progress = sprite::DungeonResetSpritesCpuProgress::Cache {
        slot: 15,
        field: CachedSpriteCacheField::StateClear,
    };

    state.dungeon_reset_sprites_through_cpu_progress(progress);

    assert_eq!(
        state.read_wram_byte(CachedSpriteCacheField::StateClear.alt_address() + 15),
        0,
    );
    assert_eq!(
        state.read_wram_byte(CachedSpriteCacheField::Type.alt_address() + 15),
        0xa5,
    );
    assert_eq!(
        state.read_wram_byte(CachedSpriteCacheField::StateClear.alt_address() + 14),
        0xa5,
    );
    assert_eq!(state.sprite(15).state, 9);

    state.dungeon_resume_reset_sprites_after_cpu_progress(progress);
    atomic.dungeon_reset_sprites();
    assert_eq!(*state.wram_image(), *atomic.wram_image());
    assert_eq!(state.game_state.sprites, atomic.game_state.sprites);
}

#[test]
fn dungeon_sprite_loader_resumes_each_field_boundary_with_native_record_values() {
    use sprite::DungeonSpriteLoadCheckpoint as Field;
    let mut data = Vec::new();
    let mut ranges = vec![(0, 0); 60];
    put_test_asset(&mut data, &mut ranges, 58,
        vec![0x02, 0x66, 0x21, 0x41, 0xfe, 0x00, 0xe4, 0x99, 0x31, 0x42, 0xff]);
    put_test_asset(&mut data, &mut ranges, 59, vec![0, 0]);
    let mut initial = ZeldaState::new();
    initial.assets = Some(AssetPack::from_data_ranges(data, ranges));
    initial.sprite_mut(1).set_x(0x7777);
    initial.game_state.scratch_counter.set(0xa5);
    initial.sprite_workspace_mut().set_shared_scratch_a(0x55);
    let mut atomic = initial.clone();
    atomic.dungeon_reset_sprites();
    for field in [Field::State, Field::TempY, Field::Floor, Field::YLow, Field::YHigh,
        Field::SharedX, Field::XLow, Field::XHigh, Field::Type, Field::SubtypeClear,
        Field::TempSubtype, Field::SubtypeFinal, Field::SpawnIndex, Field::Complete] {
        let mut state = initial.clone();
        let progress = DungeonResetSpritesCpuProgress::Load(
            state.dungeon_load_progress_for_slot(1, field));
        state.dungeon_reset_sprites_through_cpu_progress(progress);
        if field == Field::YHigh {
            assert_eq!(state.game_state.scratch_counter.value(), 0x99);
            assert_eq!(state.sprite(1).y(), 0x0190);
            assert_eq!(state.sprite(1).x(), 0x7777);
            // Only the preceding record has published X scratch.
            assert_eq!(state.read_wram_byte(crate::game_state::constants::TEMP_COUNTER + 1), 0x21);
        }
        state.dungeon_resume_reset_sprites_after_cpu_progress(progress);
        assert_eq!(*state.wram_image(), *atomic.wram_image(), "resumed RAM after {field:?}");
        assert_eq!(state.game_state.sprites, atomic.game_state.sprites,
            "resumed native sprite state after {field:?}");
    }
}

