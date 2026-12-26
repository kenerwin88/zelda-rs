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
