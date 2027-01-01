use super::*;

#[test]
fn pre_overworld_music_selection_preserves_f2_goto_setsong_path() {
    let (xt, ow_anim_tiles) = pre_overworld_music_selection(0x6c, 0x1c, 0xf2, 2, 0, 0x40, 1);

    assert_eq!(xt, 0xf3);
    assert_eq!(ow_anim_tiles, 0x5a);
}

#[test]
fn pre_overworld_music_selection_applies_darkworld_override_without_f2() {
    let (xt, ow_anim_tiles) = pre_overworld_music_selection(0x6c, 0x1c, 0x09, 2, 0, 0x40, 1);

    assert_eq!(xt, 9);
    assert_eq!(ow_anim_tiles, 0x5a);
}

#[test]
fn turtle_rock_vram_common_terminates_nmi_upload_data() {
    let mut state = ZeldaState::new();
    state.write_vram_upload_buffer_byte(6, 0);
    state.ram[UVRAM_DATA_OVERWORLD + 6] = 0;

    state.turtle_rock_vram_common(0x10);

    assert_eq!(state.vram_upload_buffer_byte(6), 0xff);
    assert_eq!(state.read_wram_byte(UVRAM_DATA_OVERWORLD + 6), 0);
}

#[test]
fn overworld_rain_triggers_thunder_and_scrolls_overlay() {
    let mut state = ZeldaState::new();
    state.game_state.frame.set_frame_counter(36);
    state.ppu_scroll_mut().set_bg1_live(0xffaa, 0xfebb);
    state.world_transient_mut().set_move_overlay_ctr(3);

    state.overworld_overlay_handle_rain();

    assert_eq!(state.game_state.system_signals.sound_effect_1(), 0x36);
    assert_eq!(
        state.game_state.display.palette_filter.color_math_control(),
        0x32
    );
    assert_eq!(state.game_state.world.transient.move_overlay_counter, 0);
    assert_eq!(state.game_state.display.ppu_scroll_copy.bg1_h_copy2(), 0x00aa);
    assert_eq!(state.game_state.display.ppu_scroll_copy.bg1_v_copy2(), 0xfebb);
}

#[test]
fn overworld_direction_encodings_and_diagonal_order() {
    use ScrollDirection::*;
    for (index, bits, direction, frames) in [
        (0, 8, North, 9), (1, 4, South, 8), (2, 2, West, 9), (3, 1, East, 8),
    ] {
        assert_eq!(ScrollDirection::BY_INDEX[index], direction);
        assert_eq!(direction.bits(), bits);
        assert_eq!(ScrollDirection::next_scroll(bits), Some((direction, 0)));
        assert_eq!(direction.ease_frames(), frames);
    }
    for (bits, vertical, remaining) in [(5, South, 1), (6, South, 2), (9, North, 1), (10, North, 2)] {
        assert_eq!(ScrollDirection::next_scroll(bits), Some((vertical, remaining)));
    }
    for bits in [0, 3, 7, 11, 12, 13, 14, 15, 16, 255] {
        assert_eq!(ScrollDirection::next_scroll(bits), None);
    }
}

#[test]
fn overworld_ease_off_finishes_on_the_direction_specific_frame() {
    for (bits, frames) in [(8, 9), (4, 8), (2, 9), (1, 8)] {
        let mut state = ZeldaState::new();
        state.frame_mut().set_submodule(7);
        state.overworld_mut().transition.set_edge_direction_bits(bits);
        state.frame_mut().set_subsubmodule(frames - 2);
        state.overworld_ease_off_scroll_transition();
        assert_eq!(state.game_state.frame.submodule, 7);
        assert_eq!(state.overworld().transition.edge_direction_bits(), bits);
        state.overworld_ease_off_scroll_transition();
        assert_eq!(state.game_state.frame.submodule, 8);
        assert_eq!(state.game_state.frame.subsubmodule, 0);
        assert_eq!(state.overworld().transition.edge_direction_bits(), 0);
    }
}

#[test]
fn overworld_transition_moves_link_only_after_the_camera_head_start() {
    for (direction, first_move, delta) in [
        (ScrollDirection::North, 27, -8),
        (ScrollDirection::South, 27, 8),
        (ScrollDirection::West, 30, -8),
        (ScrollDirection::East, 30, 8),
    ] {
        for screen in [0, 0x1b, 0x5b] {
            let mut state = ZeldaState::new();
            state.set_overworld_screen(screen);
            state.overworld_mut().transition.set_screen_transition(direction as u8);
            state.overworld_mut().transition.set_transition_counter(first_move - 2);
            state.follower_link_state_mut().set_position(0x100, 0x100);
            state.ppu_scroll_mut().set_bg2_live(0x100, 0x100);
            let horizontal = matches!(direction, ScrollDirection::West | ScrollDirection::East);
            for step in 1..=3 {
                let scroll = 0x100u16.wrapping_add_signed(step * delta);
                assert_eq!(state.overworld_scroll_transition(), i32::from(scroll));
                let position = 0x100u16.wrapping_add_signed((step - 1) * delta);
                let link = &state.game_state.player.follower_link;
                let bg = &state.game_state.display.ppu_scroll_copy;
                let bg1 = if screen == 0 { scroll } else { 0 };
                if horizontal {
                    assert_eq!((link.x(), link.y()), (position, 0x100));
                    assert_eq!((bg.bg1_h_copy2(), bg.bg1_v_copy2()), (bg1, 0));
                } else {
                    assert_eq!((link.x(), link.y()), (0x100, position));
                    assert_eq!((bg.bg1_h_copy2(), bg.bg1_v_copy2()), (0, bg1));
                }
            }
        }
    }
}

#[test]
fn overworld_north_transition_corrects_only_bg2_on_arrival() {
    let mut state = ZeldaState::new();
    state.region_mut().set_current_area_of_player_word(0x20);
    state.overworld_mut().transition.set_screen_transition(ScrollDirection::North as u8);
    state.overworld_mut().transition.set_transition_counter(26);
    state.camera_mut().set_up_down_scroll_target(0x100);
    state.ppu_scroll_mut().set_bg2_v_copy2(0x108);
    state.follower_link_state_mut().set_y(0x10f);

    assert_eq!(state.overworld_scroll_transition(), 0x100);
    let bg = &state.game_state.display.ppu_scroll_copy;
    assert_eq!(bg.bg1_v_copy2(), 0x100);
    assert_eq!(bg.bg2_v_copy2(), 0xfe);
    assert_eq!(state.game_state.player.follower_link.y(), 0x100);
    assert_eq!(state.transition_counter(), 0);
}
