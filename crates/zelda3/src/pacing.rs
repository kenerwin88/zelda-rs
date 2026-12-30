//! Declarative frame-based pacing for authentic ALttP game feel.
//!
//! On the original SNES hardware, most gameplay ran at 60 Hz while a handful of
//! heavy presentation routines (VWF text scrolling, iris/spotlight HDMA table
//! generation, major area loads, and the Triforce/crystal 3D thread) naturally
//! spanned multiple vblanks. Rather than emulating 65816 master cycles or
//! preserving undesirable gameplay slowdown, this module expresses those
//! feel-critical cadences directly as simple, readable frame counters.

use serde::{Deserialize, Serialize};

/// Tunable frame cadences that preserve original ALttP reading and transition feel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PacingConfig {
    /// Pixel rows scrolled per frame during dialogue line advances (5 rows total).
    /// `[2, 2, 1]` matches the original SNES 3-frame line-scroll rhythm.
    pub dialogue_scroll_steps: [u16; 3],
    /// Number of frames per iris/spotlight wipe radius step.
    /// `2` matches the original ~30 Hz iris close/open speed.
    pub spotlight_step_frames: u8,
    /// Optional brief dark beat (in frames) inserted on major area/dungeon loads
    /// so fade-to-black transitions breathe instead of flashing instantaneously.
    pub area_transition_hold_frames: u8,
    /// Number of frames between 3D polyhedral (Triforce / crystal) rotation steps.
    pub poly_step_frames: u8,
}

impl Default for PacingConfig {
    fn default() -> Self {
        Self::authentic()
    }
}

impl PacingConfig {
    /// Authentic ALttP reading, wipe, and transition feel without gameplay lag.
    pub const fn authentic() -> Self {
        Self {
            dialogue_scroll_steps: [2, 2, 1],
            spotlight_step_frames: 2,
            area_transition_hold_frames: 6,
            poly_step_frames: 2,
        }
    }

    /// Slightly brisker modern feel: faster 2-frame text scroll, smooth 60 Hz wipes,
    /// and a brief 2-frame dark transition beat.
    pub const fn snappy() -> Self {
        Self {
            dialogue_scroll_steps: [3, 2, 0],
            spotlight_step_frames: 1,
            area_transition_hold_frames: 2,
            poly_step_frames: 1,
        }
    }

    /// Zero extra presentation holds (useful for fast tests or turbo mode).
    pub const fn instant() -> Self {
        Self {
            dialogue_scroll_steps: [5, 0, 0],
            spotlight_step_frames: 1,
            area_transition_hold_frames: 0,
            poly_step_frames: 1,
        }
    }
}

/// Runtime frame counters driven by [`PacingConfig`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PacingState {
    pub config: PacingConfig,
    /// Current step index inside `config.dialogue_scroll_steps` while a line is scrolling.
    pub dialogue_scroll_phase: Option<u8>,
    /// Frame divider counter for iris/spotlight wipes.
    pub spotlight_frame_phase: u8,
    /// Remaining dark-screen hold frames for an area transition.
    pub transition_hold_remaining: u8,
    /// Frame divider counter for 3D polyhedral animation steps.
    pub poly_frame_phase: u8,
}

impl PacingState {
    pub const fn new(config: PacingConfig) -> Self {
        Self {
            config,
            dialogue_scroll_phase: None,
            spotlight_frame_phase: 0,
            transition_hold_remaining: 0,
            poly_frame_phase: 0,
        }
    }

    pub fn reset(&mut self) {
        self.dialogue_scroll_phase = None;
        self.spotlight_frame_phase = 0;
        self.transition_hold_remaining = 0;
        self.poly_frame_phase = 0;
    }

    /// Returns `true` when an iris/spotlight wipe should advance its radius on this frame.
    pub fn should_step_spotlight(&mut self) -> bool {
        let period = self.config.spotlight_step_frames.max(1);
        let ready = self.spotlight_frame_phase == 0;
        self.spotlight_frame_phase = (self.spotlight_frame_phase + 1) % period;
        ready
    }

    pub fn reset_spotlight_phase(&mut self) {
        self.spotlight_frame_phase = 0;
    }

    /// Returns `true` when the 3D polyhedral worker should advance one step on this frame.
    pub fn should_step_poly(&mut self) -> bool {
        let period = self.config.poly_step_frames.max(1);
        let ready = self.poly_frame_phase == 0;
        self.poly_frame_phase = (self.poly_frame_phase + 1) % period;
        ready
    }

    /// Begin a multi-frame dialogue line scroll and return the pixel rows to scroll now.
    pub fn begin_dialogue_scroll(&mut self) -> u16 {
        let first = self.config.dialogue_scroll_steps[0];
        if self.config.dialogue_scroll_steps[1] > 0 {
            self.dialogue_scroll_phase = Some(1);
        } else {
            self.dialogue_scroll_phase = None;
        }
        first
    }

    /// Continue an in-flight dialogue line scroll, returning `Some(pixels)` if active.
    pub fn advance_dialogue_scroll(&mut self) -> Option<u16> {
        let idx = usize::from(self.dialogue_scroll_phase?);
        let pixels = self
            .config
            .dialogue_scroll_steps
            .get(idx)
            .copied()
            .unwrap_or(0);
        let next = idx + 1;
        if self
            .config
            .dialogue_scroll_steps
            .get(next)
            .copied()
            .unwrap_or(0)
            > 0
        {
            self.dialogue_scroll_phase = Some(next as u8);
        } else {
            self.dialogue_scroll_phase = None;
        }
        (pixels > 0).then_some(pixels)
    }

    pub fn is_dialogue_scrolling(&self) -> bool {
        self.dialogue_scroll_phase.is_some()
    }

    pub fn clear_dialogue_scroll(&mut self) {
        self.dialogue_scroll_phase = None;
    }

    /// Arm a short dark hold after a major area/dungeon transition load.
    pub fn arm_area_transition_hold(&mut self) {
        if self.config.area_transition_hold_frames > 0 {
            self.transition_hold_remaining = self.config.area_transition_hold_frames;
        }
    }

    /// Consume one transition hold frame if active.
    pub fn tick_transition_hold(&mut self) -> bool {
        if self.transition_hold_remaining > 0 {
            self.transition_hold_remaining -= 1;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authentic_dialogue_scroll_totals_five_pixels_across_three_frames() {
        let mut pacing = PacingState::new(PacingConfig::authentic());
        let p0 = pacing.begin_dialogue_scroll();
        assert!(pacing.is_dialogue_scrolling());
        let p1 = pacing.advance_dialogue_scroll().unwrap();
        assert!(pacing.is_dialogue_scrolling());
        let p2 = pacing.advance_dialogue_scroll().unwrap();
        assert!(!pacing.is_dialogue_scrolling());
        assert_eq!(pacing.advance_dialogue_scroll(), None);
        assert_eq!([p0, p1, p2], [2, 2, 1]);
    }

    #[test]
    fn instant_dialogue_scroll_finishes_in_one_frame() {
        let mut pacing = PacingState::new(PacingConfig::instant());
        assert_eq!(pacing.begin_dialogue_scroll(), 5);
        assert!(!pacing.is_dialogue_scrolling());
        assert_eq!(pacing.advance_dialogue_scroll(), None);
    }

    #[test]
    fn spotlight_divider_alternates_at_authentic_cadence() {
        let mut pacing = PacingState::new(PacingConfig::authentic());
        assert!(pacing.should_step_spotlight());
        assert!(!pacing.should_step_spotlight());
        assert!(pacing.should_step_spotlight());
        assert!(!pacing.should_step_spotlight());
    }

    #[test]
    fn poly_rotation_advances_every_other_frame_in_authentic_mode() {
        let mut pacing = PacingState::new(PacingConfig::authentic());
        for expected in [true, false, true, false, true, false] {
            assert_eq!(pacing.should_step_poly(), expected);
        }
    }

    #[test]
    fn area_transition_hold_counts_down_cleanly() {
        let mut pacing = PacingState::new(PacingConfig::authentic());
        pacing.arm_area_transition_hold();
        let mut held = 0;
        while pacing.tick_transition_hold() {
            held += 1;
        }
        assert_eq!(held, PacingConfig::authentic().area_transition_hold_frames);
    }
}
