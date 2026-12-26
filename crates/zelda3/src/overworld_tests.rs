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
    state.set_bg1_x(0xffaa);
    state.set_bg1_y(0xfebb);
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
