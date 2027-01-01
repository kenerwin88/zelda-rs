//! `ZeldaState` methods split out of `zelda_rtl.rs` by topic (audio).
//! Mechanical move: bodies are unchanged; private methods became
//! `pub(super)` so the parent module and its siblings can call them.

use super::*;

impl ZeldaState {
    pub(crate) fn set_rupee_sfx_sound_delay(&mut self, value: u8) {
        self.hud_mut().set_rupee_sfx_sound_delay(value);
    }
}
