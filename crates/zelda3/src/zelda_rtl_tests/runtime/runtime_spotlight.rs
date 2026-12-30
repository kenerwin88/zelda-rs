use super::*;
use crate::pacing::PacingConfig;

#[test]
fn spotlight_open_and_close_follow_declarative_pacing_divider() {
    let mut authentic = ZeldaState::new();
    authentic.set_pacing(PacingConfig::authentic());
    authentic.set_main_module(0x10);
    authentic.set_submodule(1);
    authentic.set_spotlight_window_state(2);
    authentic.set_spotlight_window_radius(4);

    // Frame 1: spotlight steps once on the first frame.
    authentic.module10_spotlight_open();
    let after_first = authentic.game_state.display.spotlight_hdma.window_radius();
    assert!(after_first > 4);

    // Frame 2: with authentic divider = 2, spotlight holds its radius for 1 beat.
    authentic.module10_spotlight_open();
    assert_eq!(
        authentic.game_state.display.spotlight_hdma.window_radius(),
        after_first
    );

    // Frame 3: spotlight steps again.
    authentic.module10_spotlight_open();
    assert!(authentic.game_state.display.spotlight_hdma.window_radius() > after_first);

    // With instant pacing (divider = 1), spotlight steps every frame.
    let mut instant = ZeldaState::new();
    instant.set_pacing(PacingConfig::instant());
    instant.set_main_module(0x10);
    instant.set_submodule(1);
    instant.set_spotlight_window_state(2);
    instant.set_spotlight_window_radius(4);

    instant.module10_spotlight_open();
    let r1 = instant.game_state.display.spotlight_hdma.window_radius();
    instant.module10_spotlight_open();
    let r2 = instant.game_state.display.spotlight_hdma.window_radius();
    instant.module10_spotlight_open();
    let r3 = instant.game_state.display.spotlight_hdma.window_radius();
    assert!(r1 > 4 && r2 > r1 && r3 > r2);
}

#[test]
fn area_transition_hold_respects_pacing_config() {
    let mut authentic = ZeldaState::new();
    authentic.set_pacing(PacingConfig::authentic());
    authentic.pacing.arm_area_transition_hold();
    assert!(authentic.pacing.tick_transition_hold());

    let mut instant = ZeldaState::new();
    instant.set_pacing(PacingConfig::instant());
    instant.pacing.arm_area_transition_hold();
    assert!(!instant.pacing.tick_transition_hold());
}

#[test]
fn transition_hold_defers_scroll_but_services_audio_on_every_nmi() {
    for (config, frames, next_pixel) in [
        (PacingConfig::authentic(), 6, 4),
        (PacingConfig::snappy(), 2, 5),
    ] {
        let mut state = ZeldaState::new();
        state.set_animated_tile_data_source_address(0x8000);
        state.set_pacing(config);
        state.messaging_state_mut().set_dialogue_scroll_speed(4);
        state.messaging_text_mut().load_decoded_dialogue(&[0x73, 0x7f]);
        state.render_text_draw_message_characters_and_complete_call();
        let offset = |s: &ZeldaState| {
            s.game_state.messaging.dialogue_source_offset.bank_offset_low_nibble()
        };
        let first_pixel = offset(&state);
        assert_eq!(first_pixel, config.dialogue_scroll_steps[0] as u8);
        state.pacing.arm_area_transition_hold();
        for remaining in (0..frames).rev() {
            state.set_ambient_sound_effect(1);
            state.run_frame_internal(0, crate::RUN_MAIN);
            assert_eq!(state.game_state.system_signals.ambient_sound_effect(), 0);
            assert_eq!(state.pacing.transition_hold_remaining, remaining);
            assert_eq!(offset(&state), first_pixel);
        }
        state.run_frame_internal(0, crate::RUN_MAIN);
        assert_eq!(offset(&state), next_pixel);
        assert_eq!(state.game_state.messaging.runtime.dialogue_msg_read_pos(), 0);
    }
}

#[test]
fn joypad_edges_follow_nmi_latching_through_transition_hold() {
    let mut state = ZeldaState::new();
    state.set_animated_tile_data_source_address(0x8000);
    state.set_pacing(PacingConfig::authentic());
    state.pacing.arm_area_transition_hold();
    state.clear_nmi_update_latch();

    // Start and A arrive on the first NMI. A latched update cannot sample again.
    let buttons = 0x1080_u16.reverse_bits();
    let pads = |s: &ZeldaState| {
        let pad = &s.game_state.player.follower_link;
        (
            pad.joypad1h_last(),
            pad.joypad1l_last(),
            pad.filtered_joypad_h(),
            pad.filtered_joypad_l(),
        )
    };
    state.run_frame_internal(buttons, crate::RUN_MAIN);
    assert_eq!(pads(&state), (0x10, 0x80, 0x10, 0x80));
    for _ in 0..5 {
        state.run_frame_internal(0, crate::RUN_MAIN);
        assert_eq!(pads(&state), (0x10, 0x80, 0x10, 0x80));
    }

    // The first resumed update sees held buttons, then a release and a fresh press.
    state.run_frame_internal(buttons, crate::RUN_MAIN);
    assert_eq!(pads(&state), (0x10, 0x80, 0, 0));
    state.run_frame_internal(0, crate::RUN_MAIN);
    assert_eq!(pads(&state), (0, 0, 0, 0));
    state.run_frame_internal(buttons, crate::RUN_MAIN);
    assert_eq!(pads(&state), (0x10, 0x80, 0x10, 0x80));
}
