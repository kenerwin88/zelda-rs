//! ZeldaState runtime tests — sprites.
//! Split mechanically from the hub file; bodies unchanged.

use super::*;

#[test]
fn ancilla_slot_accessors_keep_native_state_and_ram_synced() {
    let mut state = ZeldaState::new();

    state.ancilla_slot_view_mut(3).set_x_velocity(0x80);
    state.ancilla_slot_view_mut(3).set_x_low(0x44);
    state.ancilla_slot_view_mut(0).increment_ancilla_type();

    assert_eq!(state.ancilla_slot_view(3).x_velocity(), 0x80);
    assert_eq!(state.ancilla_slot_view(3).x_low(), 0x44);
    assert_eq!(state.ancilla_slot_view(0).ancilla_type(), 1);
    assert_eq!(state.read_wram_byte(ANCILLA_X_VELOCITY + 3), 0x80);
    assert_eq!(state.read_wram_byte(ANCILLA_X_LO + 3), 0x44);
    assert_eq!(state.read_wram_byte(ANCILLA_TYPE), 1);
}

#[test]
fn credits_module_sets_oam_region_words_like_c() {
    let mut state = ZeldaState::new();
    state.set_submodule(38);
    for offset in 0..6 {
        state.ram[0x0fe0 + offset] = 0xff;
    }

    state.module1_a_credits();

    assert_eq!(read_le_u16(&state.wram_image(), 0x0fe0), 0x0030);
    assert_eq!(read_le_u16(&state.wram_image(), 0x0fe2), 0x01d0);
    assert_eq!(read_le_u16(&state.wram_image(), 0x0fe4), 0x0000);
}

#[test]
fn credits_prep_resets_sprite_properties_before_scene_setup() {
    let mut state = ZeldaState::new();
    state.set_submodule(0);
    let k = 15;
    for base in [
        SPRITE_PAUSE,
        SPRITE_E,
        SPRITE_X_VEL,
        SPRITE_Y_VEL,
        SPRITE_AI_STATE,
        SPRITE_A,
        SPRITE_DELAY_MAIN,
        SPRITE_OAM_FLAGS,
        SPRITE_STATE,
        SPRITE_FLAGS5,
        SPRITE_DEFL_BITS,
    ] {
        state.ram[base + k] = 0xa5;
    }

    state.credits_prep_and_load_sprites();

    for base in [
        SPRITE_PAUSE,
        SPRITE_E,
        SPRITE_X_VEL,
        SPRITE_Y_VEL,
        SPRITE_AI_STATE,
        SPRITE_A,
        SPRITE_DELAY_MAIN,
        SPRITE_OAM_FLAGS,
        SPRITE_STATE,
        SPRITE_FLAGS5,
        SPRITE_DEFL_BITS,
    ] {
        assert_eq!(state.read_wram_byte(base + k), 0, "base ${base:04x}");
    }
}


#[test]
fn sprite_repel_dash_uses_facing_as_rebound_direction() {
    let mut state = ZeldaState::new();
    state.follower_link_state_mut().set_running_state(1);
    set_link_test_byte(&mut state, LINK_DASH_CTR, 32);
    state.follower_link_state_mut().set_facing(4);

    state.sprite_repel_dash();

    assert_eq!(link_test_byte(&state, LINK_LAST_DIRECTION_MOVED_TOWARDS), 2);
    assert_eq!(
        state.game_state.player.follower_link.actual_x_velocity(),
        24
    );
    assert_eq!(state.game_state.player.follower_link.actual_y_velocity(), 0);
    assert_eq!(
        state.game_state.player.follower_link.incapacitated_timer(),
        24
    );
}

#[test]
fn edge_transition_recoil_guard_restores_previous_position() {
    let mut state = ZeldaState::new();
    state.set_main_module(7);
    set_link_test_byte(&mut state, LINK_X_VEL, 1);
    state.follower_link_state_mut().set_incapacitated_timer(5);
    state.follower_link_state_mut().set_actual_x_velocity(12);
    state.follower_link_state_mut().set_actual_y_velocity(34);
    set_link_test_word(&mut state, LINK_X_COORD, 0x01e9);
    set_link_test_word(&mut state, LINK_Y_COORD, 0x0123);
    set_link_test_word(&mut state, LINK_X_COORD_PREV, 0x0088);
    set_link_test_word(&mut state, LINK_Y_COORD_PREV, 0x0099);

    state.dungeon_try_screen_edge_transition();

    assert_eq!(state.game_state.player.follower_link.actual_x_velocity(), 0);
    assert_eq!(state.game_state.player.follower_link.actual_y_velocity(), 0);
    assert_eq!(link_test_byte(&state, LINK_RECOILMODE_TIMER), 3);
    assert_eq!(link_test_word(&state, LINK_X_COORD), 0x0088);
    assert_eq!(link_test_word(&state, LINK_Y_COORD), 0x0099);
    assert_eq!(state.game_state.frame.submodule, 0);
}

#[test]
fn cancel_dash_clears_running_state_and_dash_ancilla() {
    let mut state = ZeldaState::new();
    state.follower_link_state_mut().set_running_state(1);
    set_link_test_byte(&mut state, LINK_COUNTDOWN_FOR_DASH, 12);
    state.follower_link_state_mut().set_speed_setting(16);
    set_link_test_byte(&mut state, LINK_CANT_CHANGE_DIRECTION, 1);
    state.game_state.player.swim_acceleration.set_mode(0, 0x1234);
    state.ancilla_slot_view_mut(0).set_ancilla_type(0x1e);
    state.ancilla_slot_view_mut(4).set_ancilla_type(0x1e);

    state.link_cancel_dash();

    assert_eq!(state.ancilla_slot_view(0).ancilla_type(), 0);
    assert_eq!(state.ancilla_slot_view(4).ancilla_type(), 0);
    assert_eq!(link_test_byte(&state, LINK_COUNTDOWN_FOR_DASH), 0);
    assert_eq!(state.game_state.player.follower_link.speed_setting(), 0);
    assert_eq!(state.game_state.player.follower_link.running_state(), 0);
    assert_eq!(link_test_byte(&state, LINK_CANT_CHANGE_DIRECTION), 0);
    assert_eq!(state.game_state.player.swim_acceleration.mode(0), 0);
}


#[test]
fn sprite_reset_all_semantic_split_resumes_without_replaying_disable() {
    let mut state = ZeldaState::new();
    state.set_indoor_flag(1);
    for slot in 0..16 {
        let mut sprite = state.sprite_slot_view_mut(slot);
        sprite.set_state(9);
        sprite.set_sprite_type(0x40 + slot as u8);
    }
    state.sprite_system_mut().set_limit_instance(7);
    state.oam_state_mut().set_sprite_sorting_setting(5);

    let mut atomic = state.clone();
    atomic.sprite_reset_all();

    state.sprite_disable_all();
    assert!(
        (0..16).all(|slot| state.sprite_slot_view(slot).state() == 0),
        "the semantic checkpoint must include every completed C disable",
    );
    assert_eq!(
        state.read_wram_byte(crate::game_state::constants::SORT_SPRITES_SETTING),
        5,
        "Sprite_ResetAll_noDisable must remain pending at the checkpoint",
    );

    state.sprite_reset_all_no_disable();

    assert_eq!(*state.wram_image(), *atomic.wram_image());
    assert_eq!(state.game_state.sprites, atomic.game_state.sprites);
}

#[test]
fn super_bomb_purchase_pays_once_before_suspended_follower_graphics() {
    let mut state = ZeldaState::new();
    state.set_main_module(7);
    state.set_submodule(0);
    state.follower_link_state_mut().set_position(0x80, 0x80);
    state.follower_link_state_mut().set_filtered_joypad_l(0x80);
    state.game_state.inventory.player_resources.set_rupees_goal(300);
    {
        let mut sprite = state.sprite_slot_view_mut(14);
        sprite.set_state(9);
        sprite.set_sprite_type(0xb5);
        sprite.set_subtype2(2);
        sprite.set_x(0x80);
        sprite.set_y(0x80);
    }
    state.sprite_prep_load_properties(14);
    state.sprite_slot_view_mut(14).set_subtype2(2);
    let mut atomic = state.clone();
    atomic.sprite_bomb_shop_super_bomb(14);
    assert!(state.sprite_bomb_shop_super_bomb_before_follower_graphics(14));
    assert_eq!(
        state.game_state.inventory.player_resources.rupees_goal(),
        200
    );
    assert_eq!(state.game_state.sprites.follower_runtime.indicator(), 13);
    assert_eq!(state.sprite_slot_view(14).state(), 9);
    state.load_follower_graphics();
    state.sprite_bomb_shop_super_bomb_after_follower_graphics(14);
    assert_eq!(
        state.game_state.inventory.player_resources.rupees_goal(),
        200
    );
    assert_eq!(state.game_state, atomic.game_state);
    assert_eq!(*state.wram_image(), *atomic.wram_image());
}

#[test]
fn intro_submodule_one_continues_memory_clear_and_logo_oam() {
    let mut state = ZeldaState::new();
    state.run_frame_internal(0, crate::RUN_MAIN);
    state.run_frame_internal(0, crate::RUN_MAIN);

    assert_eq!(state.game_state.frame.submodule, 1);
    assert_eq!(state.game_state.frame.subsubmodule, 2);
    assert_eq!(
        &state.wram_image()[OAM_BUF..OAM_BUF + 16],
        &[
            0x60, 0x68, 0x69, 0x32, 0x70, 0x68, 0x6b, 0x32, 0x80, 0x68, 0x6d, 0x32, 0x88, 0x68,
            0x6e, 0x32
        ]
    );
    assert_eq!(state.game_state.dungeon.scratch_word.primary_word(), 0x17fe);
    assert_eq!(
        state.game_state.dungeon.scratch_word.secondary_word(),
        0x13fe
    );
}

#[test]
fn sprite_initialize_reset_prefix_commits_only_source_completed_stores() {
    let mut split = ZeldaState::new();
    let slot = 1;
    {
        let mut sprite = split.sprite_slot_view_mut(slot);
        sprite.set_state(8);
        sprite.set_sprite_type(2);
        sprite.set_x_velocity(0xe0);
        sprite.set_y_velocity(0x38);
        sprite.set_y_subpixel(0x80);
        sprite.set_ai_state(2);
        sprite.set_wall_collision(0x77);
        sprite.set_z(0x55);
        sprite.set_health(0x66);
    }
    let mut atomic = split.clone();

    split.sprite_prep_reset_properties_prefix(slot, 20);
    {
        let sprite = split.sprite_slot_view(slot);
        assert_eq!(sprite.x_velocity(), 0);
        assert_eq!(sprite.y_velocity(), 0);
        assert_eq!(sprite.y_subpixel(), 0);
        assert_eq!(sprite.ai_state(), 0);
        assert_eq!(sprite.wall_collision(), 0);
        assert_eq!(sprite.z(), 0x55, "store 21 remains pending");
        assert_eq!(sprite.health(), 0x66, "store 22 remains pending");
        assert_eq!(sprite.state(), 8, "the property loader has not returned");
    }

    split.sprite_prep_reset_properties_from(slot, 20);
    split.sprite_module_initialize_properties_after_reset(slot);
    split.sprite_module_initialize_after_properties(slot);
    atomic.sprite_module_initialize(slot);

    let split_sprite = split.sprite_slot_view(slot);
    let atomic_sprite = atomic.sprite_slot_view(slot);
    assert_eq!(split_sprite.state(), atomic_sprite.state());
    assert_eq!(split_sprite.x_velocity(), atomic_sprite.x_velocity());
    assert_eq!(split_sprite.y_velocity(), atomic_sprite.y_velocity());
    assert_eq!(split_sprite.y_subpixel(), atomic_sprite.y_subpixel());
    assert_eq!(split_sprite.ai_state(), atomic_sprite.ai_state());
    assert_eq!(
        split_sprite.wall_collision(),
        atomic_sprite.wall_collision()
    );
    assert_eq!(split_sprite.z(), atomic_sprite.z());
    assert_eq!(split_sprite.health(), atomic_sprite.health());
    assert_eq!(split_sprite.flags2(), atomic_sprite.flags2());
    assert_eq!(split_sprite.flags3(), atomic_sprite.flags3());
    assert_eq!(split_sprite.flags4(), atomic_sprite.flags4());
    assert_eq!(split_sprite.flags5(), atomic_sprite.flags5());
}

#[test]
fn ancilla_allocation_rotation_follows_the_rom_past_the_five_slots() {
    // On the hardware `ancilla_alloc_rotate` ($03C4) is also arr25[2]; the
    // fairy revival leaves 9 in it. `Ancilla_AddAncilla` then walks
    // `LDX $03C4 : DEX : LDA $0C4A,X` from index 8 down through raw RAM until
    // it finds a sparkle/arrow slot (types $3c/$13/$0a). Route frame 150466.
    let mut state = ZeldaState::new();
    for slot in 0..5usize {
        state.ancilla_slot_view_mut(slot).set_ancilla_type(0x20); // full, not reusable
    }
    state.set_ancilla_alloc_rotate(9);
    state.ram[ANCILLA_TYPE + 8] = 0; // garbage RAM past the arrays: no match
    state.ancilla_slot_view_mut(3).set_ancilla_type(0x3c);

    let slot = state.ancilla_add_simple(0x05, 4);

    assert_eq!(
        slot,
        Some(3),
        "walks 8,7,6,5,4 through raw RAM, then reuses the sparkle in slot 3"
    );
    assert_eq!(state.ancilla_alloc_rotate(), 3);
    assert_eq!(state.read_wram_byte(ANCILLA_ALLOC_ROTATE), 3);
    assert_eq!(
        state.ancilla_slot_view(2).work_byte_25(),
        3,
        "the rotation byte is arr25[2] on the hardware"
    );

    // Control: the ordinary rotation (start 4) still reuses the highest-index
    // reusable slot below the start, exactly as before the relocation.
    let mut ordinary = ZeldaState::new();
    for slot in 0..5usize {
        ordinary.ancilla_slot_view_mut(slot).set_ancilla_type(0x20);
    }
    ordinary.ancilla_slot_view_mut(1).set_ancilla_type(0x13);
    ordinary.set_ancilla_alloc_rotate(4);
    assert_eq!(ordinary.ancilla_add_simple(0x05, 4), Some(1));
    assert_eq!(ordinary.ancilla_alloc_rotate(), 1);
}

