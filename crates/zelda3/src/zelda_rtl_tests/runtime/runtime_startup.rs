//! ZeldaState runtime tests — startup.
//! Split mechanically from the hub file; bodies unchanged.

use super::*;

#[test]
fn reset_can_preserve_sram() {
    let mut state = ZeldaState::new();
    state.ram[1] = 1;
    state.sram[1] = 2;
    state.vram_mut()[1] = 3;

    state.reset(true);

    assert_eq!(state.read_wram_byte(1), 0);
    assert_eq!(state.sram[1], 2);
    assert_eq!(state.vram()[1], 0);
}

#[test]
fn sram_path_prefers_explicit_save_dir() {
    assert_eq!(
        ZeldaState::sram_path_from_env(
            Some("/tmp/z3-save".into()),
            Some("/tmp/xdg".into()),
            Some("/tmp/home".into()),
        ),
        PathBuf::from("/tmp/z3-save/sram.dat")
    );
}

#[test]
fn intro_background_settings_write_ppu_tilemap_regs() {
    let mut state = ZeldaState::new();
    state.ppu.bg_layer[0].tilemap_adr = 0;
    state.ppu.bg_layer[1].tilemap_adr = 0;
    state.ppu.bg_layer[2].tilemap_adr = 0;

    state.intro_initialize_background_settings();

    assert_eq!(state.game_state.display.bg_mode, 9);
    assert_eq!(state.game_state.display.mosaic_copy, 0);
    assert_eq!(state.ppu.bg_layer[0].tilemap_adr, 0x1000);
    assert!(state.ppu.bg_layer[0].tilemap_wider);
    assert!(state.ppu.bg_layer[0].tilemap_higher);
    assert_eq!(state.ppu.bg_layer[1].tilemap_adr, 0);
    assert!(state.ppu.bg_layer[1].tilemap_wider);
    assert!(state.ppu.bg_layer[1].tilemap_higher);
    assert_eq!(state.ppu.bg_layer[2].tilemap_adr, 0x6000);
    assert!(state.ppu.bg_layer[2].tilemap_wider);
    assert!(state.ppu.bg_layer[2].tilemap_higher);
}

#[test]
fn save_and_load_func_append_and_copy_bytes() {
    let mut arr = ByteArray::default();
    let mut src = [1, 2, 3, 4];
    ZeldaState::save_func(&mut arr, &mut src);
    assert_eq!(arr.data, src);

    let mut st = LoadFuncState::new(&arr.data);
    let mut dst = [0; 4];
    ZeldaState::load_func(&mut st, &mut dst);
    assert_eq!(dst, src);
    assert_eq!(st.remaining(), 0);
}



#[test]
fn language_and_save_slot_shells_match_defaults() {
    let mut state = ZeldaState::new();
    state.dialogue_blk_index = 7;
    state.dialogue_font_blk_index = 8;
    state.dialogue_flags = 9;

    state.zelda_set_language(None);

    assert_eq!(state.dialogue_blk_index, 0);
    assert_eq!(state.dialogue_font_blk_index, 0);
    assert_eq!(state.dialogue_flags, 0);
    assert_eq!(
        ZeldaState::save_slot_path(SaveLoadCommand::Load, 3).unwrap(),
        PathBuf::from("saves/save3.sav")
    );
    assert!(ZeldaState::save_slot_path(SaveLoadCommand::Save, 256).is_none());
    assert_eq!(
        ZeldaState::save_slot_path(SaveLoadCommand::Replay, 256).unwrap(),
        Path::new("saves/ref").join("Chapter 1 - Zelda's Rescue.sav")
    );
}

#[test]
fn damaging_pit_reset_restores_ground_or_permabunny_state() {
    let mut state = ZeldaState::new();
    set_link_test_byte(&mut state, LINK_IS_BUNNY, 1);
    set_link_test_byte(&mut state, LINK_ITEM_MOON_PEARL, 0);
    state.follower_link_state_mut().set_swim_direction_flags(8);
    set_link_test_byte(&mut state, LINK_IS_IN_DEEP_WATER, 1);
    set_link_test_byte(&mut state, LINK_DISABLE_SPRITE_DAMAGE, 1);
    state.follower_link_state_mut().set_pit_data_index(1);
    state.ram[SWIMMING_COUNTDOWN] = 7;
    state
        .game_state.player.swim_acceleration
        .set_speed_active_flag(0, 0x1234);

    state.link_reset_state_after_damaging_pit();

    assert_eq!(state.game_state.player.follower_link.handler_state(), 23);
    assert_eq!(link_test_byte(&state, LINK_DIRECTION_LAST), 8);
    assert_eq!(link_test_byte(&state, LINK_IS_IN_DEEP_WATER), 0);
    assert_eq!(link_test_byte(&state, LINK_DISABLE_SPRITE_DAMAGE), 0);
    assert_eq!(state.game_state.player.follower_link.pit_data_index(), 0);
    assert_eq!(state.read_wram_byte(SWIMMING_COUNTDOWN), 0);
    assert_eq!(
        state
            .game_state
            .player
            .swim_acceleration
            .speed_active_flag(0),
        0
    );

    set_link_test_byte(&mut state, LINK_ITEM_MOON_PEARL, 1);
    state.follower_link_state_mut().set_handler_state(6);
    state.link_reset_state_after_damaging_pit();
    assert_eq!(state.game_state.player.follower_link.handler_state(), 0);
}

#[test]
fn set_to_deep_water_resets_swim_state_and_latches_direction() {
    let mut state = ZeldaState::new();
    set_link_test_byte(&mut state, LINK_DIRECTION_LAST, 8);
    state.follower_link_state_mut().set_grabbing_wall(1);
    state.follower_link_state_mut().set_speed_setting(2);
    state.ram[SWIMMING_COUNTDOWN] = 7;
    state.game_state.player.swim_acceleration.set_acceleration(0, 0x1234);

    state.link_set_to_deep_water();

    assert_eq!(link_test_byte(&state, LINK_IS_IN_DEEP_WATER), 1);
    assert_eq!(
        state.game_state.player.follower_link.swim_direction_flags(),
        8
    );
    assert_eq!(state.game_state.player.follower_link.grabbing_wall(), 0);
    assert_eq!(state.game_state.player.follower_link.speed_setting(), 0);
    assert_eq!(state.read_wram_byte(SWIMMING_COUNTDOWN), 0);
    assert_eq!(state.game_state.player.swim_acceleration.acceleration(0), 0);
}

#[test]
fn reset_all_acceleration_clears_swim_accel_pairs() {
    let mut state = ZeldaState::new();
    for offset in [0, 2] {
        state
            .game_state.player.swim_acceleration
            .set_speed_active_flag(offset, 0xffff);
        state.game_state.player.swim_acceleration.set_mode(offset, 0xffff);
        state
            .game_state.player.swim_acceleration
            .set_acceleration(offset, 0xffff);
        state.game_state.player.swim_acceleration.set_max_speed(offset, 0xffff);
    }
    for offset in [SWIM_STROKE_FRAME_COUNTER, SWIM_STROKE_FRAME_COUNTER + 2] {
        write_le_u16(&mut state.ram, offset, 0xffff);
    }
    state
        .game_state.player.swim_acceleration
        .set_acceleration_direction(0, 0xffff);

    state.reset_all_acceleration();

    for offset in [0, 2] {
        assert_eq!(
            state
                .game_state
                .player
                .swim_acceleration
                .speed_active_flag(offset),
            0
        );
        assert_eq!(state.game_state.player.swim_acceleration.mode(offset), 0);
        assert_eq!(
            state
                .game_state
                .player
                .swim_acceleration
                .acceleration(offset),
            0
        );
        assert_eq!(
            state.game_state.player.swim_acceleration.max_speed(offset),
            0
        );
    }
    for offset in [SWIM_STROKE_FRAME_COUNTER, SWIM_STROKE_FRAME_COUNTER + 2] {
        assert_eq!(read_le_u16(&state.wram_image(), offset), 0);
    }
    assert_eq!(
        state
            .game_state
            .player
            .swim_acceleration
            .acceleration_direction(0),
        0xffff
    );
}

#[test]
fn swim_movement_without_input_resets_idle_flag_moving_state() {
    let mut state = ZeldaState::new();
    state.follower_link_state_mut().set_handler_state(4);
    set_link_test_byte(&mut state, LINK_FLAG_MOVING, 1);
    state.ram[PLAYER_DEFENSE_FLAGS] = 0xff;
    state.ram[PIT_CORRECTION_ACTIVE_FLAG] = 1;
    state
        .game_state.player.swim_acceleration
        .set_speed_active_flag(0, 0x1111);

    state.link_handle_swim_movements();

    assert_eq!(link_test_byte(&state, LINK_Y_VEL), 0);
    assert_eq!(link_test_byte(&state, LINK_X_VEL), 0);
    assert_eq!(state.read_wram_byte(PLAYER_DEFENSE_FLAGS) & 0x0f, 0);
    assert_eq!(
        state
            .game_state
            .player
            .swim_acceleration
            .speed_active_flag(0),
        0
    );
    assert_eq!(state.read_wram_byte(PIT_CORRECTION_ACTIVE_FLAG), 0);
}

#[test]
fn exiting_dash_resets_or_counts_down_like_c_state() {
    let mut state = ZeldaState::new();
    state.follower_link_state_mut().set_handler_state(18);
    set_link_test_byte(&mut state, LINK_COUNTDOWN_FOR_DASH, 3);

    state.link_state_exiting_dash();

    assert_eq!(link_test_byte(&state, LINK_COUNTDOWN_FOR_DASH), 4);
    assert_eq!(state.game_state.player.follower_link.handler_state(), 18);

    state.follower_link_state_mut().set_joypad1h_last(1);
    state.follower_link_state_mut().set_running_state(1);
    state.follower_link_state_mut().set_speed_setting(16);
    set_link_test_byte(&mut state, LINK_CANT_CHANGE_DIRECTION, 1);
    state.follower_link_state_mut().set_button_b_frames(8);
    state.game_state.player.swim_acceleration.set_mode(0, 0x1234);

    state.link_state_exiting_dash();

    assert_eq!(link_test_byte(&state, LINK_COUNTDOWN_FOR_DASH), 0);
    assert_eq!(state.game_state.player.follower_link.speed_setting(), 0);
    assert_eq!(state.game_state.player.follower_link.handler_state(), 0);
    assert_eq!(state.game_state.player.follower_link.running_state(), 0);
    assert_eq!(state.game_state.player.swim_acceleration.mode(0), 0);
    assert_eq!(link_test_byte(&state, LINK_CANT_CHANGE_DIRECTION), 0);
}

#[test]
fn tile_main_handler_spike_trigger_applies_damage_and_bunny_reset() {
    let mut state = ZeldaState::new();
    state.set_indoor_flag(1);
    set_link_test_byte(&mut state, LINK_IS_BUNNY, 1);
    set_link_test_byte(&mut state, LINK_IS_BUNNY_MIRROR, 1);
    set_link_test_byte(&mut state, LINK_ITEM_MOON_PEARL, 1);
    set_link_test_word(&mut state, LINK_TIMER_TEMPBUNNY, 0x1234);
    set_link_test_byte(&mut state, LINK_NEED_FOR_POOF_FOR_TRANSFORM, 1);
    state
        .tile_detect_position_mut()
        .set_location_calc_mask(0x01ff);
    state
        .dungeon_bg2_attributes_mut()
        .set_bg2_attr(16 * 8 + 1, 0x0d);

    state.tile_detect_main_handler(0);

    assert_eq!(link_test_byte(&state, LINK_GIVE_DAMAGE), 8);
    assert_eq!(link_test_byte(&state, LINK_IS_BUNNY), 0);
    assert_eq!(link_test_byte(&state, LINK_IS_BUNNY_MIRROR), 0);
    assert_eq!(link_test_byte(&state, LINK_NEED_FOR_POOF_FOR_TRANSFORM), 0);
    assert_eq!(link_test_word(&state, LINK_TIMER_TEMPBUNNY), 0);
}

#[test]
fn attract_low_work_area_clear_refreshes_native_state_before_reuse() {
    let mut state = ZeldaState::new();
    state.attract_scene_mut().set_state(1);

    state.clear_attract_low_work_area();

    assert_eq!(state.game_state.ending.attract_scene.state(), 0);
}

#[test]
fn intro_fade_in_bg_start_skips_to_file_select_loader() {
    let mut state = ZeldaState::new();
    state.set_main_module(0);
    state.set_submodule(7);
    state.set_subsubmodule(0xf3);
    state.set_countdown(0);
    state.follower_link_state_mut().set_filtered_joypad_h(0x10);
    state.set_indoor_flag(1);
    set_link_test_byte(&mut state, LINK_Y_COORD, 0x12);
    state.ram[LINK_Y_COORD + 0x6f] = 0x34;
    state.game_state.inventory.save_progress.set_dungeon_info_word(0, 0x56);

    state.module00_intro();

    assert_eq!(state.game_state.display.irq_control_flag, 0xff);
    assert_eq!(state.game_state.display.main_screen_layers, 0x15);
    assert_eq!(state.game_state.display.sub_screen_layers, 0);
    assert_eq!(state.game_state.world.location.indoor_flag(), 0);
    assert_eq!(state.game_state.system_signals.music_control(), 0xf1);
    assert_eq!(state.game_state.frame.main_module, 1);
    assert_eq!(state.game_state.frame.submodule, 0);
    assert_eq!(state.read_wram_byte(RESTART_CHECK_FLAG), 1);
    assert_eq!(link_test_byte(&state, LINK_Y_COORD), 0);
    assert_eq!(state.read_wram_byte(LINK_Y_COORD + 0x6f), 0);
    assert_eq!(state.read_wram_byte(SAVE_DUNG_INFO), 0);
}

#[test]
fn fire_debirando_nested_property_reset_resumes_from_the_exact_source_call() {
    let mut split = ZeldaState::new();
    let slot = 0;
    {
        let mut sprite = split.sprite_slot_view_mut(slot);
        sprite.set_state(8);
        sprite.set_sprite_type(0x64);
        sprite.set_head_direction(0x0e);
        sprite.set_ai_state(2);
    }
    let mut atomic = split.clone();

    split.sprite_module_initialize_properties(slot);
    split.sprite_slot_view_mut(slot).set_sprite_type(0x63);
    split.sprite_prep_reset_properties_prefix(slot, 1);
    {
        let sprite = split.sprite_slot_view(slot);
        assert_eq!(
            sprite.state(),
            9,
            "the outer property load already returned"
        );
        assert_eq!(
            sprite.sprite_type(),
            0x63,
            "the conversion precedes the nested reset"
        );
        assert_eq!(
            sprite.head_direction(),
            0,
            "the outer reset already cleared this field"
        );
        assert_eq!(
            sprite.ai_state(),
            0,
            "the outer reset already cleared this field"
        );
    }

    split.sprite_prep_reset_properties_from(slot, 1);
    split.sprite_prep_load_properties_after_reset(slot);
    split.sprite_prep_fire_debirando_after_property_reload(slot);
    atomic.sprite_module_initialize(slot);

    assert_eq!(
        split.game_state.sprites.sprite_slots, atomic.game_state.sprites.sprite_slots,
        "split execution must equal the atomic Fire Debirando initializer",
    );
}
