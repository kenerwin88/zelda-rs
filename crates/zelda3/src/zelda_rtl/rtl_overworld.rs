//! `ZeldaState` methods split out of `zelda_rtl.rs` by topic (overworld).
//! Mechanical move: bodies are unchanged; private methods became
//! `pub(super)` so the parent module and its siblings can call them.

use super::*;

impl ZeldaState {
    pub(crate) fn select_overworld_song_bank(&mut self) {
        self.game_state.system_signals.select_overworld_song_bank();
    }

    pub(crate) fn set_overworld_screen(&mut self, value: u8) {
        self.world_location_mut().set_overworld_screen(value);
    }

    pub(crate) fn set_overworld_screen_word(&mut self, value: u16) {
        self.world_location_mut().set_overworld_screen_word(value);
    }

    pub(crate) fn set_overworld_offset_base_y(&mut self, value: u16) {
        self.world_scroll_mut().set_overworld_offset_base_y(value);
    }

    pub(crate) fn set_overworld_offset_base_x(&mut self, value: u16) {
        self.world_scroll_mut().set_overworld_offset_base_x(value);
    }

    pub(crate) fn set_overworld_offset_mask_y(&mut self, value: u16) {
        self.world_scroll_mut().set_overworld_offset_mask_y(value);
    }

    pub(crate) fn set_overworld_offset_mask_x(&mut self, value: u16) {
        self.world_scroll_mut().set_overworld_offset_mask_x(value);
    }

    pub(crate) fn set_overworld_area_index(&mut self, value: u8) {
        self.game_state.world.region.set_overworld_area_index(value);
    }

    pub(crate) fn set_overworld_area_index_word(&mut self, value: u16) {
        self.game_state.world.region.set_overworld_area_index_word(value);
    }

    pub(crate) fn set_flag_overworld_area_changed(&mut self, value: u8) {
        self.game_state.world.region
            .set_flag_overworld_area_changed(value);
    }

    pub(crate) fn clear_flag_overworld_area_changed(&mut self) {
        self.game_state.world.region.clear_flag_overworld_area_changed();
    }

    pub(crate) fn set_fullsize_overworld_quadrants(&mut self) {
        self.world_transient_mut()
            .set_fullsize_overworld_quadrants();
    }

    pub(crate) fn set_overworld_hole_scan_step(&mut self, value: u8) {
        self.world_transient_mut()
            .set_overworld_hole_scan_step(value);
    }

    pub(crate) fn set_overworld_peg_puzzle_progress(&mut self, value: u16) {
        self.world_transient_mut()
            .set_overworld_peg_puzzle_progress(value);
    }

    pub(crate) fn set_overworld_bomb_tile_sweep_x(&mut self, value: u16) {
        self.world_transient_mut()
            .set_overworld_bomb_tile_sweep_x(value);
    }

    pub(crate) fn set_overworld_bomb_tile_sweep_y_end(&mut self, value: u16) {
        self.world_transient_mut()
            .set_overworld_bomb_tile_sweep_y_end(value);
    }

    pub(crate) fn overworld_map_state(&self) -> u8 {
        self.game_state.world.overworld.map_ui.map_state()
    }

    pub(crate) fn overworld_map_state_word(&self) -> u16 {
        self.game_state.world.overworld.map_ui.map_state_word()
    }

    pub(crate) fn set_overworld_map_state(&mut self, value: u8) {
        self.game_state.world.overworld.map_ui.set_map_state(value);
    }

    pub(crate) fn set_overworld_map_state_word(&mut self, value: u16) {
        self.game_state.world.overworld.map_ui.set_map_state_word(value);
    }

    pub(crate) fn increment_overworld_map_state(&mut self) {
        self.game_state.world.overworld.map_ui.increment_map_state();
    }

    pub(crate) fn overworld_map_flags(&self) -> u8 {
        self.game_state.world.overworld.map_ui.map_flags
    }

    pub(crate) fn set_overworld_map_flags(&mut self, value: u8) {
        self.game_state.world.overworld.map_ui.set_map_flags(value);
    }

    pub(crate) fn and_overworld_map_flags(&mut self, value: u8) {
        self.game_state.world.overworld.map_ui.and_map_flags(value);
    }

    pub(crate) fn overworld_is_big_area(&self) -> bool {
        self.game_state.world.overworld.screen_size.is_big_area()
    }

    pub(crate) fn clear_overworld_big_area_high(&mut self) {
        self.game_state.world.overworld.screen_size.clear_big_area_high();
    }

    pub(crate) fn set_overworld_big_area_low(&mut self, value: u8) {
        self.game_state.world.overworld.screen_size.set_big_area_low(value);
    }

    pub(crate) fn set_overworld_right_bottom_bound_low(&mut self, value: u8) {
        self.game_state.world.overworld.screen_size
            .set_right_bottom_bound_low(value);
    }

    pub(crate) fn set_overworld_right_bottom_bound_high(&mut self, value: u8) {
        self.game_state.world.overworld.screen_size
            .set_right_bottom_bound_high(value);
    }

    pub(crate) fn set_overworld_transition_countdown(&mut self, value: u8) {
        self.game_state.world.overworld.transition.set_countdown(value);
    }

    pub(crate) fn decrement_overworld_transition_countdown(&mut self) -> u8 {
        self.game_state.world.overworld.transition.decrement_countdown()
    }

    pub(crate) fn overworld_tile_attribute_word(&self, index: usize) -> u16 {
        self.game_state
            .display
            .overworld_tile_attribute_word(&self.ram, index)
    }

    pub(crate) fn set_overworld_tile_attribute_word(&mut self, index: usize, value: u16) {
        let address = crate::game_state::constants::nmi::OVERWORLD_TILE_ATTR_BUFFER + index * 2;
        write_le_u16(&mut self.ram, address, value);
        debug_assert_eq!(
            self.game_state
                .display
                .overworld_tile_attribute_word(&self.ram, index),
            value
        );
    }

    pub(crate) fn set_overworld_tile_upload_word(&mut self, index: usize, value: u16) {
        let address = crate::game_state::constants::nmi::VRAM_UPLOAD_TILE_BUF + index * 2;
        write_le_u16(&mut self.ram, address, value);
        debug_assert_eq!(
            self.game_state
                .display
                .overworld_tile_upload_word(&self.ram, index),
            value
        );
    }

    pub(crate) fn terminate_overworld_tile_upload_words(&mut self, index: usize) {
        self.set_overworld_tile_upload_word(index, 0xffff);
    }

    pub(crate) fn set_overworld_fixed_color_adjustment(&mut self, value: u8) {
        self.dungeon_room_effects_mut()
            .set_fixed_color_plusminus_write_through(value);
    }

    pub(crate) fn set_overworld_event_bits(&mut self, screen: usize, mask: u8) {
        self.game_state.world.overworld.event_info.set_event_bits(screen, mask);
    }

    #[cfg(test)]
    pub(crate) fn set_overworld_event_info(&mut self, screen: usize, value: u8) {
        self.game_state.world.overworld.event_info
            .set_event_info(screen, value);
    }

    pub(crate) fn clear_overworld_event_bits(&mut self, screen: usize, mask: u8) {
        self.game_state.world.overworld.event_info
            .clear_event_bits(screen, mask);
    }

    pub(crate) fn overworld_config_table(&self) -> OverworldConfigTableRead<'_> {
        OverworldConfigTableRead::new(
            &self.game_state.world.overworld.config_table,
            usize::from(self.game_state.world.location.overworld_screen_index()),
        )
    }

    pub(crate) fn copy_overworld_music_primary(&mut self, data: &[u8]) {
        self.game_state.world.overworld.config_table.copy_music_primary(data);
    }

    pub(crate) fn copy_overworld_music_secondary(&mut self, data: &[u8]) {
        self.game_state.world.overworld.config_table.copy_music_secondary(data);
    }

    pub(crate) fn set_overworld_music(&mut self, screen: usize, value: u8) {
        self.game_state.world.overworld.config_table.set_music(screen, value);
    }

    pub(crate) fn clear_overworld_aux_or_main_offset(&mut self) {
        self.palette_buffer_mut()
            .clear_overworld_aux_or_main_offset();
    }

    pub(crate) fn keep_overworld_aux_or_main_low_byte(&mut self) {
        self.palette_buffer_mut()
            .keep_overworld_aux_or_main_low_byte();
    }

    pub(crate) fn overworld_map16_decode(&self) -> OverworldMap16Decode<'_> {
        OverworldMap16Decode::new(&self.ram)
    }

    pub(crate) fn copy_overworld_map16_decode_source_from(&mut self, data: &[u8]) {
        OverworldMap16DecodeScratch::copy_source_from(&mut self.ram, data);
    }

    pub(crate) fn copy_overworld_map16_scratch_to_source_words_high(&mut self, len: usize) {
        OverworldMap16DecodeScratch::copy_scratch_to_source_words_high(&mut self.ram, len);
    }

    pub(crate) fn copy_overworld_map16_scratch_to_source_words_low(&mut self, len: usize) {
        OverworldMap16DecodeScratch::copy_scratch_to_source_words_low(&mut self.ram, len);
    }

    pub(crate) fn write_overworld_map16_decompressed_byte(&mut self, dst: usize, value: u8) {
        OverworldMap16DecodeScratch::write_decompressed_byte(&mut self.ram, dst, value);
    }

    pub(crate) fn fill_overworld_map16_decode_block(&mut self, dst: usize, table: &[u8], x: usize) {
        OverworldMap16DecodeScratch::decode_block_fill(&mut self.ram, dst, table, x);
    }

    pub(crate) fn set_overworld_map16_decode_last(&mut self, value: u16) {
        OverworldMap16DecodeScratch::set_decode_last(&mut self.ram, value);
    }

    pub(crate) fn set_overworld_map16_decode_tmp(&mut self, value: u16) {
        OverworldMap16DecodeScratch::set_decode_tmp(&mut self.ram, value);
    }

    pub(crate) fn bombos_fire_column_mut(
        &mut self,
        slot: usize,
    ) -> NativeBombosFireColumnBridgeMut<'_> {
        NativeBombosFireColumnBridgeMut::new(
            &mut self.game_state.effects.bombos_spell,
            &mut self.ram,
            slot,
        )
    }

    pub(crate) fn set_weather_vane_countdown(&mut self, value: u16) {
        self.game_state.world.overworld.weather_vane.set_countdown(value);
    }

    pub(crate) fn tick_weather_vane_countdown(&mut self) -> u16 {
        self.game_state.world.overworld.weather_vane.tick_countdown()
    }

    pub(crate) fn set_weather_vane_source_slot(&mut self, value: u8) {
        self.game_state.world.overworld.weather_vane.set_source_slot(value);
    }

    pub(crate) fn weather_vane_debris_mut(
        &mut self,
        slot: usize,
    ) -> NativeWeatherVaneDebrisBridgeMut<'_> {
        NativeWeatherVaneDebrisBridgeMut::new(
            &mut self.game_state.effects.weather_vane_debris,
            &mut self.ram,
            slot,
        )
    }

    pub(crate) fn set_overworld_sprite_presence_marker(&mut self, index: usize, value: u8) {
        self.game_state.sprites.overworld_sprite_presence
            .set_marker(index, value);
    }

    pub(crate) fn clear_overworld_sprite_loaded_mask(&mut self, block: u16, loaded_mask: u8) {
        if usize::from(block >> 3) < crate::game_state::OVERWORLD_SPRITE_FLAG_COUNT {
            self.overworld_sprite_loaded_mut().clear_loaded_mask(block, loaded_mask);
        } else {
            // $09:C0F5..C111 uses a wrapping bank-7F pointer even beyond
            // the typed table. Preserve the store to the adjacent WRAM owner.
            let pointer = 0xef80u16.wrapping_add(block >> 3);
            let address = 0x10000 + usize::from(pointer);
            let value = self.ram[address] & !loaded_mask;
            self.store_overworld_sprite_loaded_byte_wrapped(pointer, value);
        }
    }

    pub(crate) fn store_overworld_sprite_loaded_byte_wrapped(
        &mut self,
        pointer: u16,
        value: u8,
    ) {
        // KillSelf computes EF80 + (block >> 3) in 16 bits before adding
        // bank 7F. A wrapped pointer reaches the BG character buffer; only
        // in-table addresses also update the typed loaded-mask mirror.
        // `value` was sampled and masked by the retained native call, so a
        // resumed store must not read/modify the destination a second time.
        let address = 0x10000 + usize::from(pointer);
        self.ram[address] = value;
        if let Some(index) = address.checked_sub(OVERWORLD_SPRITE_WAS_LOADED) {
            if index < crate::game_state::OVERWORLD_SPRITE_FLAG_COUNT {
                self.game_state
                    .sprites
                    .overworld_sprite_loaded
                    .set_byte(index, value);
            }
        }
    }

    pub(crate) fn set_overworld_sprite_loaded_mask(&mut self, block: u16, loaded_mask: u8) {
        self.overworld_sprite_loaded_mut()
            .set_loaded_mask(block, loaded_mask);
    }

    pub(crate) fn clear_all_overworld_sprite_loaded_masks(&mut self) {
        self.overworld_sprite_loaded_mut().clear_all();
    }

    pub fn set_overworld_map16_load_state(&mut self, state: OverworldMap16LoadState) {
        self.overworld_map16_mut().set_active_load(state);
    }

    pub fn overworld_prev_map16_load_state(&self) -> OverworldMap16LoadState {
        self.game_state.world.overworld.map16.previous_load
    }

    pub fn set_overworld_prev_map16_load_state(&mut self, state: OverworldMap16LoadState) {
        self.overworld_map16_mut().set_previous_load(state);
    }

    pub fn overworld_spexit_map16_src_off(&self) -> u16 {
        self.game_state.world.overworld.map16.special_exit_src_off
    }

    pub fn set_overworld_spexit_map16_src_off(&mut self, src_off: u16) {
        self.overworld_map16_mut().set_special_exit_src_off(src_off);
    }

    pub fn overworld_exit_map16_src_off(&self) -> u16 {
        self.game_state.world.overworld.map16.exit_src_off
    }

    pub fn set_overworld_exit_map16_src_off(&mut self, src_off: u16) {
        self.overworld_map16_mut().set_exit_src_off(src_off);
    }

    pub fn sync_overworld_map16_state_from_ram(&mut self) {
        self.overworld_map16_mut().sync_from_ram();
    }

}
