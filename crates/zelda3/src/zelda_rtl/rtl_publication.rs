//! Display/buffer publication helpers for `ZeldaState`.

use super::*;

impl ZeldaState {
    pub(crate) fn staged_bg_and_sprite_decompression_buffers(&self) -> Vec<u8> {
        GraphicsDecompressionScratch::staged_bg_and_sprite_buffers(&self.ram)
    }

    pub(crate) fn mark_select_file_save_slot_present(&mut self, slot: usize) {
        self.select_file_menu_mut().mark_save_slot_present(slot);
    }

    #[track_caller]
    pub(crate) fn assert_native_display_state_matches_ram(&self) {
        self.game_state
            .display
            .debug_assert_core_matches_ram(&self.ram);
    }
}
