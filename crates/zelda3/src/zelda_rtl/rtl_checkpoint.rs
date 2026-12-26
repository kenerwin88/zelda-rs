//! Palette mirror snapshots, state-restoration helpers, and display capture entry.

use super::*;

impl ZeldaState {
    /// The committed provenance-clean CGRAM mirror for the renderer.
    pub fn cgram_provenance_snapshot(&self) -> zelda3_palette::CgramProvenanceSnapshot {
        self.game_state
            .display
            .palette_provenance
            .0
            .cgram_snapshot()
    }

    /// Serialize the provenance mirror for a checkpoint trailer.
    pub fn palette_mirror_snapshot_bytes(&self) -> Vec<u8> {
        bincode::serialize(&self.game_state.display.palette_provenance.0)
            .expect("palette mirror is a fixed-size POD struct and always serializes")
    }

    /// Install a provenance mirror captured by [`Self::palette_mirror_snapshot_bytes`].
    pub fn restore_palette_mirror_from_bytes(&mut self, bytes: &[u8]) -> Result<(), String> {
        let mirror = bincode::deserialize(bytes).map_err(|e| e.to_string())?;
        self.game_state.display.palette_provenance.0 = mirror;
        Ok(())
    }

    pub(crate) fn set_msu_resume_info(&mut self, slot: MsuResumeSlot, info: MsuResumeInfoState) {
        self.game_state.system_signals.set_msu_resume_info(slot, info);
    }

    pub(crate) fn set_death_backup_current_music(&mut self, value: u8) {
        self.game_state.system_signals
            .set_death_backup_current_music(value);
    }

    pub(crate) fn set_death_backup_ambient_sound(&mut self, value: u8) {
        self.game_state.system_signals
            .set_death_backup_ambient_sound(value);
    }

    pub(crate) fn restore_spexit_area_index(&mut self) {
        self.world_region_mut().restore_spexit_area_index();
    }

    pub(crate) fn restore_exit_area_index(&mut self) {
        self.world_region_mut().restore_exit_area_index();
    }

    pub(crate) fn restore_quadrant_fullsize_from_cached(&mut self) {
        self.world_transient_mut()
            .restore_quadrant_fullsize_from_cached();
    }

    pub(crate) fn restore_spexit_layer_masks(&mut self) {
        let layer_masks = self.game_state.world.transient.special_exit_layer_masks();
        self.set_layer_masks_word(layer_masks);
    }

    pub(crate) fn restore_exit_layer_masks(&mut self) {
        let layer_masks = self.game_state.world.transient.exit_layer_masks();
        self.set_layer_masks_word(layer_masks);
    }

    pub(crate) fn backup_overworld_big_area_low(&mut self) {
        self.overworld_screen_size_mut().backup_big_area_low();
    }

    pub(crate) fn restore_previous_screen_transition_direction_bits(&mut self) {
        self.overworld_transition_mut()
            .restore_previous_direction_bits();
    }

    pub(crate) fn dungeon_star_tile_restore_source_offsets(&self) -> (usize, usize) {
        if self.game_state.dungeon.room_effects.star_tile_phase() != 0 {
            (32, 0)
        } else {
            (0, 32)
        }
    }

    pub(crate) fn backup_overworld_palette_from_tagged(
        &mut self,
        palette: &[u8],
        source: crate::game_state::PaletteSliceSource,
    ) {
        self.palette_buffer_mut()
            .backup_overworld_palette_from_tagged(palette, source);
    }

    pub(crate) fn resume_intro_triangle_motion(&mut self) {
        self.intro_scene_bridge_mut().resume_triangle_motion();
    }

    pub(crate) fn restore_select_file_remembered_cursor(&mut self) {
        self.select_file_menu_mut().restore_remembered_cursor();
    }

    pub fn restore_saveload_hdma_scratch_bytes(&mut self, bytes: &[u8]) {
        SpotlightHdmaState::restore_saveload_scratch_bytes(&mut self.ram, bytes);
    }

    pub fn restore_hdma_dynamic_table_bytes(&mut self, bytes: &[u8]) {
        self.spotlight_hdma_mut().restore_dynamic_table_bytes(bytes);
    }

    pub(crate) fn overworld_palette_backup_mut(
        &mut self,
    ) -> NativeOverworldPaletteBackupBridgeMut<'_> {
        NativeOverworldPaletteBackupBridgeMut::new(
            &mut self.game_state.display.overworld_palette_backup,
            &mut self.ram,
        )
    }

    pub(crate) fn set_overworld_main_indoors_palette_backup(&mut self, value: u8) {
        self.overworld_palette_backup_mut()
            .set_main_indoors_backup(value);
    }

    pub(crate) fn set_overworld_aux3_bg_palette_7_backup(&mut self, value: u8) {
        self.overworld_palette_backup_mut()
            .set_aux3_bg_palette_7_backup(value);
    }

    pub(crate) fn set_overworld_main_indoors_copy_palette_backup(&mut self, value: u8) {
        self.overworld_palette_backup_mut()
            .set_main_indoors_copy_backup(value);
    }

    pub fn set_small_overworld_map16_scroll_backup_state(
        &mut self,
        state: SmallOverworldMap16ScrollBackupState,
    ) {
        self.overworld_map16_mut().set_small_scroll_backup(state);
    }

    /// Invoke `capture` against the current coherent display state.
    pub fn with_display_snapshot<R>(&mut self, capture: impl FnOnce(&mut ZeldaState) -> R) -> R {
        capture(self)
    }
}
