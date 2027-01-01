//! Messaging, interface menus, maps, game over, and VWF dialogue subsystems.

use super::*;
use crate::types::{sign16, Point16U};

mod messaging_shared;
use messaging_shared::*;

#[path = "messaging/interface.rs"]
mod interface;
#[path = "messaging/game_over.rs"]
mod game_over;
#[path = "messaging/world_map.rs"]
mod world_map;
#[path = "messaging/dungeon_map.rs"]
mod dungeon_map;
#[path = "messaging/dialogue.rs"]
mod dialogue;

impl ZeldaState {
    fn set_menu_timer(&mut self, value: u8) {
        self.game_state.messaging.runtime.set_menu_timer(&mut self.ram, value);
    }

    // Iris and input repeat act on the tick that reaches zero.
    fn tick_menu_timer(&mut self) -> u8 {
        let remaining = self.game_state.messaging.runtime.menu_animation_timer().wrapping_sub(1);
        self.set_menu_timer(remaining);
        remaining
    }

    // Fades and flute confirmation wait through that tick.
    fn menu_delay_blocks_this_frame(&mut self) -> bool {
        if self.game_state.messaging.runtime.menu_animation_timer() == 0 {
            return false;
        }
        self.tick_menu_timer();
        true
    }
}

#[cfg(test)]
mod tests {
    use crate::zelda_rtl::ZeldaState;

    #[test]
    fn flute_menu_allows_navigation_on_the_last_frame_of_confirmation_delay() {
        let mut state = ZeldaState::new();
        state.overworld_mut().map_ui.set_map_state(5);
        state.set_menu_timer(1);
        state.follower_link_state_mut().set_filtered_joypad_h(4);
        state.follower_link_state_mut().set_joypad1l_last(0x80);
        state.flute_menu_handle_selection();
        assert_eq!(state.overworld().map_ui.map_state(), 5);
        assert_eq!(state.overworld().map_ui.birdtravel_status(), 1);

        state.flute_menu_handle_selection();
        assert_eq!(state.overworld().map_ui.map_state(), 6);
        assert_eq!(state.overworld().map_ui.birdtravel_status(), 1);
    }

    #[test]
    fn dialogue_wait_consumes_two_bytes_on_frame_31_or_immediately_with_b() {
        for skip in [false, true] {
            let mut state = ZeldaState::new();
            state.messaging_text_mut().load_decoded_dialogue(&[0x78, 0, 0x7f]);
            if skip {
                state.follower_link_state_mut().set_joypad1l_last(0x80);
            } else {
                for remaining in (1..=30).rev() {
                    state.render_text_draw_message_characters_and_complete_call();
                    let runtime = &state.game_state.messaging.runtime;
                    assert_eq!(runtime.dialogue_msg_read_pos(), 0);
                    assert_eq!(runtime.text_wait_countdown(), remaining);
                }
            }
            state.render_text_draw_message_characters_and_complete_call();
            let runtime = &state.game_state.messaging.runtime;
            assert_eq!(runtime.dialogue_msg_read_pos(), 2);
            assert_eq!(runtime.text_wait_countdown(), 0);
        }
    }

    #[test]
    fn dialogue_skip_preserves_high_byte_of_long_wait() {
        let mut state = ZeldaState::new();
        state.messaging_text_mut().load_decoded_dialogue(&[0x78, 15, 0x7f]);
        state.render_text_draw_message_characters_and_complete_call();
        assert_eq!(state.game_state.messaging.runtime.text_wait_countdown(), 499);
        state.follower_link_state_mut().set_joypad1l_last(0x80);
        state.render_text_draw_message_characters_and_complete_call();
        let runtime = &state.game_state.messaging.runtime;
        assert_eq!(runtime.dialogue_msg_read_pos(), 2);
        assert_eq!(runtime.text_wait_countdown(), 0x100);
    }

    #[test]
    fn dialogue_prompt_ignores_direction_until_end_message() {
        let mut state = ZeldaState::new();
        state.messaging_text_mut().load_decoded_dialogue(&[0x7e, 0x7f]);
        state.follower_link_state_mut().set_filtered_joypad_h(1);
        state.render_text_draw_message_characters_and_complete_call();
        assert_eq!(state.game_state.messaging.runtime.dialogue_msg_read_pos(), 0);
        state.follower_link_state_mut().set_filtered_joypad_h(0x80);
        state.render_text_draw_message_characters_and_complete_call();
        assert_eq!(state.game_state.messaging.runtime.dialogue_msg_read_pos(), 1);
        state.follower_link_state_mut().set_filtered_joypad_h(1);
        for remaining in (0..28).rev() {
            state.set_sound_effect_2(0);
            state.render_text_draw_message_characters_and_complete_call();
            let runtime = &state.game_state.messaging.runtime;
            assert_eq!(runtime.text_wait_countdown2(), remaining);
            assert_ne!(runtime.text_render_state(), 4);
            let cue = if remaining == 1 { 36 } else { 0 };
            assert_eq!(state.game_state.system_signals.sound_effect_2(), cue);
        }
        state.render_text_draw_message_characters_and_complete_call();
        assert_eq!(state.game_state.messaging.runtime.text_render_state(), 4);
        assert_eq!(state.game_state.messaging.runtime.dialogue_msg_read_pos(), 1);
    }

    #[test]
    fn dialogue_finish_publishes_only_its_owned_bytes() {
        let mut state = ZeldaState::new();
        state.set_main_module(14);
        state.set_submodule(2);
        state.game_state.frame.saved_module_for_menu = 9;
        state.write_wram_byte(0x010c, 9);
        state.messaging_state_mut().set_module(1);
        state.messaging_state_mut().set_text_msgbox_topleft(0x61a4);
        let before = state.ram.clone();

        state.render_text_draw_finish();
        assert_eq!(
            &state.ram[0x1002..0x100a],
            &[0x61, 0xa4, 0x42, 0x2e, 0x7f, 0x38, 0xff, 0xff]
        );
        assert_eq!(&state.ram[0x1cd0..0x1cd2], &0x61a4u16.to_le_bytes());
        assert_eq!(
            (
                state.read_wram_byte(0x10),
                state.read_wram_byte(0x11),
                state.ram[0x14],
                state.ram[0x1cd8],
            ),
            (9, 0, 1, 0)
        );
        for (address, (old, new)) in before.iter().zip(state.ram.iter()).enumerate() {
            if !matches!(
                address,
                0x10 | 0x11 | 0x14 | 0x1cd8 | 0x1cd0..=0x1cd1 | 0x1002..=0x1009
            ) {
                assert_eq!(old, new, "unexpected finish write at ${address:05x}");
            }
        }
    }

    #[test]
    fn dialogue_scroll_pacing_advances_across_three_frames_with_authentic_config() {
        let mut state = ZeldaState::new();
        state.pacing = crate::PacingState::new(crate::PacingConfig::authentic());
        state.messaging_state_mut().set_dialogue_scroll_speed(4);
        state.messaging_state_mut().clear_dialogue_msg_read_pos();
        // 0x73 = TEXT_CMD_SCROLL, 0x7f = TEXT_CMD_END_MESSAGE in US dialogue encoding.
        state.messaging_text_mut().load_decoded_dialogue(&[0x73, 0x7f]);

        // First scroll group: 2px immediately, then 2px + 1px via pacing.
        state.render_text_draw_message_characters_and_complete_call();
        assert!(state.pacing.is_dialogue_scrolling());
        assert_eq!(
            state
                .game_state
                .messaging
                .dialogue_source_offset
                .bank_offset_low_nibble(),
            2
        );
        assert_eq!(state.game_state.messaging.runtime.dialogue_msg_read_pos(), 0);

        let p1 = state.pacing.advance_dialogue_scroll().unwrap();
        assert_eq!(p1, 2);
        assert!(!state.render_text_scroll_pixels(p1));
        assert!(state.pacing.is_dialogue_scrolling());

        let p2 = state.pacing.advance_dialogue_scroll().unwrap();
        assert_eq!(p2, 1);
        assert!(!state.render_text_scroll_pixels(p2));
        assert!(!state.pacing.is_dialogue_scrolling());
        assert_eq!(
            state
                .game_state
                .messaging
                .dialogue_source_offset
                .bank_offset_low_nibble(),
            5
        );

        // Advance to the final pixel of the 16-pixel line (nibble 15 -> 0).
        assert!(!state.render_text_scroll_pixels(10));
        assert_eq!(
            state
                .game_state
                .messaging
                .dialogue_source_offset
                .bank_offset_low_nibble(),
            15
        );
        state.render_text_draw_message_characters_and_complete_call();
        assert!(!state.pacing.is_dialogue_scrolling());
        assert_eq!(state.game_state.messaging.runtime.dialogue_msg_read_pos(), 1);
        assert_eq!(state.game_state.messaging.vwf_render.current_line(), 4);
        assert_eq!(state.game_state.messaging.vwf_render.next_line_requested(), 1);
    }

    #[test]
    fn module0e_interface_after_run_adds_scroll_offsets() {
        let mut state = ZeldaState::new();
        state.set_bg2_x(0x0100);
        state.set_bg2_y(0x0200);
        state.set_bg1_x(0x0300);
        state.set_bg1_y(0x0400);
        state.set_bg1_x_offset(0x0015);
        state.set_bg1_y_offset(0x002a);

        state.complete_module0e_interface_after_run();
        let copy = &state.game_state.display.ppu_scroll_copy;
        assert_eq!(copy.bg2_h_copy(), 0x0115);
        assert_eq!(copy.bg2_v_copy(), 0x022a);
        assert_eq!(copy.bg1_h_copy(), 0x0315);
        assert_eq!(copy.bg1_v_copy(), 0x042a);
    }
}
