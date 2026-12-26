//! Iris/spotlight HDMA table accessors for `ZeldaState`.

use super::*;

impl ZeldaState {
    pub(crate) fn set_spotlight_y_lower(&mut self, value: u16) {
        self.spotlight_hdma_mut().set_y_lower(value);
    }

    pub(crate) fn set_spotlight_y_upper(&mut self, value: u16) {
        self.spotlight_hdma_mut().set_y_upper(value);
    }

    pub(crate) fn set_spotlight_window_x_center(&mut self, value: u16) {
        self.spotlight_hdma_mut().set_window_x_center(value);
    }

    pub(crate) fn set_spotlight_window_state(&mut self, value: u16) {
        self.spotlight_hdma_mut().set_window_state(value);
    }

    pub(crate) fn set_spotlight_window_radius(&mut self, value: u16) {
        self.spotlight_hdma_mut().set_window_radius(value);
    }

    pub(crate) fn set_spotlight_window_y_buffer(&mut self, value: u16) {
        self.spotlight_hdma_mut().set_window_y_buffer(value);
    }

    pub(crate) fn decrement_spotlight_window_y_buffer(&mut self) -> u16 {
        self.spotlight_hdma_mut().decrement_window_y_buffer()
    }

    pub(crate) fn set_spotlight_window_radius_byte(&mut self, value: u8) {
        self.spotlight_hdma_mut().set_window_radius_byte(value);
    }

    pub(crate) fn set_spotlight_window_state_byte(&mut self, value: u8) {
        self.spotlight_hdma_mut().set_window_state_byte(value);
    }

    pub(crate) fn set_spotlight_window_y_buffer_byte(&mut self, value: u8) {
        self.spotlight_hdma_mut().set_window_y_buffer_byte(value);
    }

    pub(crate) fn increment_spotlight_window_y_buffer_byte(&mut self) {
        self.spotlight_hdma_mut().increment_window_y_buffer_byte();
    }

    pub(crate) fn shr_spotlight_window_radius_byte(&mut self, shift: u8) {
        self.spotlight_hdma_mut().shr_window_radius_byte(shift);
    }

    pub(crate) fn add_spotlight_window_radius_byte(&mut self, value: u8) {
        self.spotlight_hdma_mut().add_window_radius_byte(value);
    }

    pub(crate) fn spotlight_hdma_table_dynamic_entry(&self, index: usize) -> u16 {
        self.game_state
            .display
            .spotlight_hdma
            .hdma_table_dynamic_entry(index)
    }

    pub(crate) fn set_spotlight_hdma_table_dynamic_entry(&mut self, index: usize, value: u16) {
        self.spotlight_hdma_mut()
            .set_hdma_table_dynamic_entry(index, value);
    }

    pub(crate) fn clear_spotlight_hdma_table_dynamic(&mut self, count: usize) {
        self.spotlight_hdma_mut().clear_hdma_table_dynamic(count);
    }

    pub(crate) fn clear_spotlight_hdma_table_dynamic_range(&mut self, start: usize, count: usize) {
        self.spotlight_hdma_mut()
            .clear_hdma_table_dynamic_range(start, count);
    }

    pub(super) fn restore_spotlight_hdma_from_saveload_buffer(&mut self) {
        // C copies SAVELOAD_HDMA_TABLE[0..224] -> HDMA_TABLE_DYNAMIC[0..224] as a raw ram copy,
        // leaving the off-screen entries 224-239 at their loaded-snapshot value. Routing through
        // the native spotlight table instead re-projects ITS stale 224-239 (0xff00) over the
        // snapshot's zeros -> a 1390-frame parity divergence in the off-screen HDMA scanlines
        // (page 0x1dc00). Do the raw ram copy; load_snes_state's following
        // sync_native_game_state_from_ram reloads the native table from this ram.
        self.spotlight_hdma_mut()
            .copy_saveload_buffer_to_dynamic_table_ram(224);
    }

    /// Adopt a cartridge WRAM image's live HDMA table. The cartridge builds
    /// its spotlight/mirror table at `$1B00`, where the port keeps only a
    /// save-time copy; seeding the port from a cartridge image must move it
    /// into the port's dynamic table.
    pub fn adopt_cartridge_hdma_table(&mut self) {
        self.restore_spotlight_hdma_from_saveload_buffer();
        self.sync_native_game_state_from_ram();
    }

    pub(super) fn backup_spotlight_hdma_to_saveload_buffer(&mut self) {
        self.spotlight_hdma_mut()
            .backup_dynamic_table_to_saveload_buffer(224);
    }

    pub(crate) fn project_spotlight_dynamic_hdma_table_range_to_reserved(
        &mut self,
        start: usize,
        count: usize,
    ) {
        self.spotlight_hdma_mut()
            .project_dynamic_table_range_to_reserved_hdma_table(start, count);
    }
}
