//! Legacy WRAM mirror bridges for hardware/display/HDMA/scroll domains.

use super::*;

pub(crate) struct NativeAttractVramDestinationBridgeMut<'a> {
    pub(super) display: &'a mut DisplayState,
    pub(super) ram: &'a mut [u8],
}

impl<'a> NativeAttractVramDestinationBridgeMut<'a> {
    pub(crate) fn new(display: &'a mut DisplayState, ram: &'a mut [u8]) -> Self {
        Self { display, ram }
    }

    pub(super) fn debug_assert_matches_ram(&self) {
        debug_assert_eq!(
            self.display.attract_vram_destination_address,
            read_le_u16(self.ram, ATTRACT_VRAM_DST)
        );
    }

    pub(crate) fn set_address(&mut self, value: u16) {
        self.display.set_attract_vram_destination_address(value);
        write_le_u16(self.ram, ATTRACT_VRAM_DST, value);
        self.debug_assert_matches_ram();
    }

    pub(crate) fn clear_address(&mut self) {
        self.display.clear_attract_vram_destination_address();
        write_le_u16(self.ram, ATTRACT_VRAM_DST, 0);
        self.debug_assert_matches_ram();
    }

    pub(crate) fn set_page_offset(&mut self, value: u8) {
        self.display.set_attract_vram_destination_page_offset(value);
        write_le_u16(
            self.ram,
            ATTRACT_VRAM_DST,
            self.display.attract_vram_destination_address,
        );
        self.debug_assert_matches_ram();
    }

    pub(crate) fn decrement_page_offset(&mut self) {
        self.display
            .decrement_attract_vram_destination_page_offset();
        write_le_u16(
            self.ram,
            ATTRACT_VRAM_DST,
            self.display.attract_vram_destination_address,
        );
        self.debug_assert_matches_ram();
    }

    pub(crate) fn decrement_address(&mut self) -> u16 {
        let next = self.display.decrement_attract_vram_destination_address();
        write_le_u16(self.ram, ATTRACT_VRAM_DST, next);
        self.debug_assert_matches_ram();
        next
    }
}

pub(crate) struct NativePaletteFilterBridgeMut<'a> {
    pub(super) display: &'a mut DisplayState,
    pub(super) ram: &'a mut [u8],
}

impl<'a> NativePaletteFilterBridgeMut<'a> {
    pub(crate) fn new(display: &'a mut DisplayState, ram: &'a mut [u8]) -> Self {
        display.palette_filter = PaletteFilterState::load_from_ram(&*ram);
        Self { display, ram }
    }

    pub(super) fn sync(&mut self) {
        self.display.palette_filter.write_to_ram(
            &mut crate::game_state::native::ram_target::DiffTarget::new(self.ram),
        );
        self.debug_assert_matches_ram();
    }

    pub(super) fn debug_assert_matches_ram(&self) {
        debug_assert_eq!(
            self.display.palette_filter,
            PaletteFilterState::load_from_ram(self.ram)
        );
    }

    pub(crate) fn set_fixed_color_component(&mut self, index: usize, value: u8) {
        if self
            .display
            .palette_filter
            .set_fixed_color_component(index, value)
        {
            self.sync();
        }
    }

    pub(crate) fn or_fixed_color_component(&mut self, index: usize, value: u8) {
        if self
            .display
            .palette_filter
            .or_fixed_color_component(index, value)
        {
            self.sync();
        }
    }

    forward_synced! {
        display.palette_filter;
        fn set_countdown(value: u8);
        fn increment_countdown();
        fn decrement_countdown();
        fn set_countdown_word(value: u16);
        fn set_darkening_or_lightening_screen(value: u8);
        fn xor_darkening_or_lightening_screen(value: u8);
        fn set_darkening_or_lightening_screen_word(value: u16);
        fn set_color_window_selection(value: u8);
        fn set_color_window_and_math_word(value: u16);
        fn set_color_math_control(value: u8);
        fn set_fixed_color_red(value: u8);
        fn or_fixed_color_red(value: u8);
        fn subtract_fixed_color_red(value: u8);
        fn set_fixed_color_green(value: u8);
        fn or_fixed_color_green(value: u8);
        fn subtract_fixed_color_green(value: u8);
        fn set_fixed_color_blue(value: u8);
        fn or_fixed_color_blue(value: u8);
        fn subtract_fixed_color_blue(value: u8);
    }
}

pub(crate) struct NativeHudStateBridgeMut<'a> {
    pub(super) display: &'a mut DisplayState,
    pub(super) ram: &'a mut [u8],
}

impl<'a> NativeHudStateBridgeMut<'a> {
    pub(crate) fn new(display: &'a mut DisplayState, ram: &'a mut [u8]) -> Self {
        Self { display, ram }
    }

    pub(super) fn sync_runtime(&mut self) {
        self.display.hud_runtime.write_to_ram(self.ram);
        self.debug_assert_runtime_matches_ram();
    }

    pub(super) fn debug_assert_runtime_matches_ram(&self) {
        debug_assert_eq!(
            self.display.hud_runtime,
            HudRuntimeState::load_from_ram(self.ram)
        );
    }

    pub(crate) fn set_floor_changed_timer(&mut self, value: u16) {
        self.display.hud_tilemap.set_floor_changed_timer(value);
        write_le_u16(self.ram, HUD_FLOOR_CHANGED_TIMER, value);
    }

    pub(crate) fn set_super_bomb_indicator_timer(&mut self, value: u8) {
        self.display
            .hud_runtime
            .set_super_bomb_indicator_timer(value);
        self.sync_runtime();
    }

    pub(crate) fn set_super_bomb_indicator_counter(&mut self, value: u8) {
        self.display
            .hud_runtime
            .set_super_bomb_indicator_counter(value);
        self.sync_runtime();
    }

    pub(crate) fn set_rupee_sfx_sound_delay(&mut self, value: u8) {
        self.display.hud_runtime.set_rupee_sfx_sound_delay(value);
        self.sync_runtime();
    }

    pub(crate) fn set_is_doing_heart_animation(&mut self, value: u8) {
        self.display.hud_runtime.set_heart_animation_active(value);
        self.sync_runtime();
    }

    pub(crate) fn set_tile_word(&mut self, tile: usize, value: u16) {
        let offset = tile * 2;
        if offset + 1 < self.display.hud_tilemap.tile_indices.len() {
            self.display.hud_tilemap.set_tile_word(tile, value);
            write_le_u16(self.ram, HUD_TILE_INDICES_BUFFER + offset, value);
        }
    }

    pub(crate) fn clear_is_doing_heart_animation(&mut self) {
        self.display.hud_runtime.clear_heart_animation_active();
        self.sync_runtime();
    }

    pub(crate) fn set_heart_refill_countdown(&mut self, value: u8) {
        self.display.hud_runtime.set_heart_refill_countdown(value);
        self.sync_runtime();
    }

    pub(crate) fn set_heart_refill_anim_subpos(&mut self, value: u8) {
        self.display
            .hud_runtime
            .set_heart_refill_animation_subpixel(value);
        self.sync_runtime();
    }

    pub(crate) fn set_flashing_circle_timer(&mut self, value: u8) {
        self.display.hud_runtime.set_flashing_circle_timer(value);
        self.sync_runtime();
    }

    /// `hud_tmp1` ($BD) is a ROM scratch byte that TileDetection_Execute and
    /// the 3bpp->4bpp converters overwrite between menu sessions; it lives in
    /// RAM only (route host 1042435: the ROM's menu accepted a first-frame
    /// d-pad press because the overworld load had left $BD zero).
    pub(crate) fn set_prev_joypad_h(&mut self, value: u8) {
        self.ram[MENU_PREV_JOYPAD_H] = value;
    }

    pub(crate) fn clear_prev_joypad_h(&mut self) {
        self.ram[MENU_PREV_JOYPAD_H] = 0;
    }

    pub(crate) fn set_equipment_menu_exit_state(&mut self, value: u8) {
        self.display
            .hud_runtime
            .set_equipment_menu_exit_state(value);
        self.sync_runtime();
    }

    pub(crate) fn set_bottle_menu_row(&mut self, value: u8) {
        self.display.hud_runtime.set_bottle_menu_row(value);
        self.sync_runtime();
    }

    pub(crate) fn decrement_bottle_menu_row(&mut self) -> u8 {
        let row = self.display.hud_runtime.decrement_bottle_menu_row();
        self.sync_runtime();
        row
    }

    pub(crate) fn set_tick_counter(&mut self, value: u8) {
        self.display.hud_runtime.set_tick_counter(value);
        self.sync_runtime();
    }

    pub(crate) fn clear_floor_changed_timer_low(&mut self) {
        self.display.hud_tilemap.clear_floor_changed_timer_low();
        self.ram[HUD_FLOOR_CHANGED_TIMER] = 0;
    }
}

pub(crate) struct NativeWaterHdmaWindowBridgeMut<'a> {
    pub(super) display: &'a mut DisplayState,
    pub(super) ram: &'a mut [u8],
}

impl<'a> NativeWaterHdmaWindowBridgeMut<'a> {
    pub(crate) fn new(display: &'a mut DisplayState, ram: &'a mut [u8]) -> Self {
        display.water_hdma_window = WaterHdmaWindowState::load_from_ram(&*ram);
        Self { display, ram }
    }

    pub(super) fn debug_assert_matches_ram(&self) {
        debug_assert_eq!(
            self.display.water_hdma_window,
            WaterHdmaWindowState::load_from_ram(self.ram)
        );
        debug_assert_eq!(
            self.display.spotlight_hdma,
            SpotlightHdmaState::load_from_ram(self.ram)
        );
    }

    pub(super) fn sync(&mut self) {
        self.display.water_hdma_window
            .write_to_ram(&mut crate::game_state::native::ram_target::DiffTarget::new(
                self.ram,
            ));
        self.debug_assert_matches_ram();
    }

    pub(crate) fn set_window_y_target(&mut self, value: u16) {
        self.display.water_hdma_window.set_window_y_target(value);
        write_le_u16(self.ram, WATER_HDMA_WINDOW_Y_TARGET, value);
        self.sync();
    }

    pub(crate) fn set_window_y_radius_alt(&mut self, value: u16) {
        self.display
            .water_hdma_window
            .set_window_y_radius_alt(value);
        write_le_u16(self.ram, WATER_HDMA_WINDOW_Y_RADIUS_ALT, value);
        self.sync();
    }

    /// The room draw positions the window center x then y, as the original stores them.
    pub(crate) fn set_window_position(&mut self, x: u16, y: u16) {
        self.display.water_hdma_window.set_window_x(x);
        self.display.water_hdma_window.set_window_y(y);
        self.sync();
    }

    pub(crate) fn advance_watergate_window_y_radius(&mut self) -> u8 {
        let value = self.display.advance_watergate_window_y_radius();
        write_le_u16(
            self.ram,
            SPOTLIGHT_Y_UPPER,
            self.display.spotlight_hdma.y_upper(),
        );
        self.ram[SPOTLIGHT_WINDOW_Y_BUFFER] = self.display.spotlight_hdma.window_y_buffer_byte();
        self.sync();
        value
    }

    forward_synced! {
        display.water_hdma_window;
        fn decrement_watergate_spotlight_y_upper() -> u16;
        fn set_watergate_pointer(value: u8);
        fn increment_watergate_pointer() -> u8;
        fn set_watergate_tilemap_pos_x2(value: u16);
        fn set_window_x(value: u16);
        fn set_window_y(value: u16);
        fn set_window_x_radius(value: u16);
        fn set_window_y_radius(value: u16);
        fn set_window_y_radius_byte(value: u8);
        fn increment_window_y_radius_byte() -> u8;
        fn set_watergate_spotlight_y_upper(value: u16);
    }
}

pub(crate) struct NativeVramUploadBufferBridgeMut<'a> {
    pub(super) display: &'a mut DisplayState,
    pub(super) ram: &'a mut [u8],
}

impl<'a> NativeVramUploadBufferBridgeMut<'a> {
    pub(crate) fn new(display: &'a mut DisplayState, ram: &'a mut [u8]) -> Self {
        Self { display, ram }
    }

    pub(super) fn debug_assert_matches_ram(&self) {
        debug_assert_eq!(
            self.display.vram_upload_cursor,
            read_le_u16(self.ram, VRAM_UPLOAD_OFFSET)
        );
    }

    pub(crate) fn set_offset(&mut self, value: u16) {
        self.display.set_vram_upload_cursor(value);
        write_le_u16(self.ram, VRAM_UPLOAD_OFFSET, value);
        self.debug_assert_matches_ram();
    }

    pub(crate) fn clear_offset(&mut self) {
        self.set_offset(0);
    }

    pub(crate) fn advance_offset_by(&mut self, value: u16) -> u16 {
        let next = self.display.advance_vram_upload_cursor_by(value);
        write_le_u16(self.ram, VRAM_UPLOAD_OFFSET, next);
        self.debug_assert_matches_ram();
        next
    }

    #[track_caller]
    pub(crate) fn write_buffer_byte(&mut self, offset: usize, value: u8) {
        self.ram[VRAM_UPLOAD_DATA + offset] = value;
    }

    #[track_caller]
    pub(crate) fn write_buffer_word(&mut self, offset: usize, value: u16) {
        write_le_u16(self.ram, VRAM_UPLOAD_DATA + offset, value);
    }

    #[track_caller]
    pub(crate) fn write_tilemap_word(&mut self, offset: usize, value: u16) {
        write_le_u16(self.ram, VRAM_UPLOAD_OFFSET + offset, value);
    }

    pub(crate) fn write_overworld_vram_word(&mut self, word_index: usize, value: u16) {
        write_le_u16(self.ram, UVRAM_DATA + word_index * 2, value);
    }

    #[track_caller]
    pub(crate) fn write_absolute_byte(&mut self, address: usize, value: u8) {
        self.ram[address] = value;
    }

    #[track_caller]
    pub(crate) fn write_absolute_word(&mut self, address: usize, value: u16) {
        write_le_u16(self.ram, address, value);
    }

    pub(crate) fn copy_buffer_bytes(&mut self, offset: usize, data: &[u8]) {
        self.ram[VRAM_UPLOAD_DATA + offset..VRAM_UPLOAD_DATA + offset + data.len()]
            .copy_from_slice(data);
    }

    pub(crate) fn terminate_buffer_at(&mut self, offset: usize) {
        self.ram[VRAM_UPLOAD_DATA + offset] = 0xff;
    }

    pub(crate) fn write_level_label_tiles(&mut self, left: &[u8; 14], right: &[u8; 14]) {
        self.ram[VRAM_UPLOAD_DATA + 32] = 0xff;
        for i in (0..14).rev() {
            self.ram[VRAM_UPLOAD_DATA + i] = left[i];
            self.ram[VRAM_UPLOAD_DATA + i + 16] = right[i];
        }
    }

    pub(crate) fn write_map16_update_packet(
        &mut self,
        address: usize,
        vram_pos: u16,
        tiles: [u16; 4],
    ) {
        write_le_u16(self.ram, address, vram_pos.swap_bytes());
        write_le_u16(self.ram, address + 2, 0x0300);
        write_le_u16(self.ram, address + 4, tiles[0]);
        write_le_u16(self.ram, address + 6, tiles[1]);
        write_le_u16(
            self.ram,
            address + 8,
            vram_pos.wrapping_add(0x20).swap_bytes(),
        );
        write_le_u16(self.ram, address + 10, 0x0300);
        write_le_u16(self.ram, address + 12, tiles[2]);
        write_le_u16(self.ram, address + 14, tiles[3]);
        write_le_u16(self.ram, address + 16, 0xffff);
    }

    pub(crate) fn write_single_tile_stripe_packet(
        &mut self,
        address: usize,
        stripe: u16,
        tile: u16,
    ) {
        write_le_u16(self.ram, address, stripe);
        write_le_u16(self.ram, address + 2, 0x0100);
        write_le_u16(self.ram, address + 4, tile);
    }

    pub(crate) fn write_tile_stripe_sentinel(&mut self, address: usize) {
        write_le_u16(self.ram, address, 0xffff);
    }
}

adopting_bridge!(NativeSpotlightHdmaBridgeMut, state: SpotlightHdmaState);

impl<'a> NativeSpotlightHdmaBridgeMut<'a> {
    forward_synced! {
        state;
        fn set_y_lower(value: u16);
        fn set_y_upper(value: u16);
        fn set_window_x_center(value: u16);
        fn set_window_state(value: u16);
        fn set_window_radius(value: u16);
        fn set_window_y_buffer(value: u16);
        fn decrement_window_y_buffer() -> u16;
        fn set_window_radius_byte(value: u8);
        fn set_window_state_byte(value: u8);
        fn set_window_y_buffer_byte(value: u8);
        fn increment_window_y_buffer_byte();
        fn shr_window_radius_byte(shift: u8);
        fn add_window_radius_byte(value: u8);
        fn set_hdma_table_dynamic_entry(index: usize, value: u16);
        fn clear_hdma_table_dynamic(count: usize);
        fn clear_hdma_table_dynamic_range(start: usize, count: usize);
    }

    pub(super) fn sync_dynamic_table_words_from_ram(&mut self, source: usize, count: usize) {
        let count = count.min(SPOTLIGHT_HDMA_WORD_COUNT);
        let mut words = vec![0; count];
        for (index, word) in words.iter_mut().enumerate() {
            *word = read_le_u16(self.ram, source + index * 2);
        }
        self.state.copy_hdma_table_dynamic_from_words(&words);
        self.sync();
    }

    pub(super) fn project_dynamic_table_words_to_ram(&mut self, destination: usize, count: usize) {
        let count = count.min(SPOTLIGHT_HDMA_WORD_COUNT);
        for index in 0..count {
            write_le_u16(
                self.ram,
                destination + index * 2,
                self.state.hdma_table_dynamic_entry(index),
            );
        }
    }

    #[cfg(test)]
    pub(crate) fn restore_dynamic_table_from_saveload_buffer(&mut self, count: usize) {
        self.sync_dynamic_table_words_from_ram(SAVELOAD_HDMA_TABLE, count);
    }

    pub(crate) fn backup_dynamic_table_to_saveload_buffer(&mut self, count: usize) {
        self.project_dynamic_table_words_to_ram(SAVELOAD_HDMA_TABLE, count);
    }

    pub(crate) fn copy_saveload_buffer_to_dynamic_table_ram(&mut self, count: usize) {
        let bytes = count.min(SPOTLIGHT_HDMA_WORD_COUNT) * 2;
        self.ram.copy_within(
            SAVELOAD_HDMA_TABLE..SAVELOAD_HDMA_TABLE + bytes,
            HDMA_TABLE_DYNAMIC,
        );
    }

    pub(crate) fn restore_dynamic_table_bytes(&mut self, bytes: &[u8]) {
        let n = bytes.len().min(HDMA_DYNAMIC_TABLE_LEN);
        self.ram[HDMA_TABLE_DYNAMIC..HDMA_TABLE_DYNAMIC + n].copy_from_slice(&bytes[..n]);
        self.sync_dynamic_table_words_from_ram(HDMA_TABLE_DYNAMIC, n / 2);
    }

    #[cfg(test)]
    pub(crate) fn project_dynamic_table_to_reserved_hdma_table(&mut self, count: usize) {
        self.project_dynamic_table_words_to_ram(RESERVED_HDMA_TABLE, count);
    }

    pub(crate) fn project_dynamic_table_range_to_reserved_hdma_table(
        &mut self,
        start: usize,
        count: usize,
    ) {
        let start = start.min(SPOTLIGHT_HDMA_WORD_COUNT);
        let end = start.saturating_add(count).min(SPOTLIGHT_HDMA_WORD_COUNT);
        for index in start..end {
            write_le_u16(
                self.ram,
                RESERVED_HDMA_TABLE + index * 2,
                self.state.hdma_table_dynamic_entry(index),
            );
        }
    }
}

adopting_bridge!(NativePpuScrollCopyBridgeMut, state: PpuScrollCopyState);

impl<'a> NativePpuScrollCopyBridgeMut<'a> {
    // Live scroll (copy2) is staged separately from the values published to the PPU.
    pub(crate) fn set_bg1_live(&mut self, x: u16, y: u16) {
        self.state.set_bg1_h_copy2(x);
        self.state.set_bg1_v_copy2(y);
        self.sync();
    }

    pub(crate) fn set_bg2_live(&mut self, x: u16, y: u16) {
        self.state.set_bg2_h_copy2(x);
        self.state.set_bg2_v_copy2(y);
        self.sync();
    }

    pub(crate) fn set_bg3_live(&mut self, x: u16, y: u16) {
        self.state.set_bg3_h_copy2(x);
        self.state.set_bg3_v_copy2(y);
        self.sync();
    }

    forward_synced! {
        state;
        fn set_mapbak_tm(value: u8);
        fn set_mapbak_ts(value: u8);
        fn set_mapbak_tm_word(value: u16);
        fn set_bg1_h_high(value: u8);
        fn set_bg1_h_copy(value: u16);
        fn set_bg1_v_copy(value: u16);
        fn set_bg2_h_copy(value: u16);
        fn set_bg2_v_copy(value: u16);
        fn set_bg1_h_copy2(value: u16);
        fn set_bg1_v_copy2(value: u16);
        fn set_bg2_h_copy2(value: u16);
        fn set_bg2_v_copy2(value: u16);
        fn set_bg3_h_copy2(value: u16);
        fn set_bg3_v_copy2(value: u16);
        fn set_bg3_v_copy2_low(value: u8);
        fn set_mode7_center_x(value: u16);
        fn set_mode7_center_y(value: u16);
        fn set_bg1_h_live_and_copy(value: u16);
        fn set_bg1_v_live_and_copy(value: u16);
        fn set_bg2_h_live_and_copy(value: u16);
        fn set_bg2_v_live_and_copy(value: u16);
        fn set_bg1_bg2_h_live_and_copy(value: u16);
        fn set_bg1_bg2_v_live_and_copy(value: u16);
        fn set_bg1_bg2_live_and_copy(bg2_h: u16, bg2_v: u16, bg1_h: u16, bg1_v: u16);
        fn cache_bg2_live_scroll();
        fn cache_bg2_live_scroll_from(bg2_h: u16, bg2_v: u16);
        fn save_special_exit_bg2_live_scroll();
        fn save_exit_bg2_live_scroll();
        fn restore_special_exit_bg2_scroll_to_all_layers();
        fn restore_exit_bg2_scroll_to_all_layers();
        fn set_map_backup_scrolls(bg1_h: u16, bg2_h: u16, bg1_v: u16, bg2_v: u16);
        fn add_bg1_h_copy_low(value: u8);
        fn add_bg1_v_copy_low(value: u8);
        fn add_bg2_v_copy_low(value: u8);
        fn subtract_bg2_h_copy_low(value: u8);
        fn add_bg2_h_copy2_signed(value: i8);
        fn add_bg2_v_copy2_signed(value: i8);
        fn add_bg3_v_copy2_signed(value: i8);
        fn clear_bg1_scroll_subpixels();
        fn add_bg1_h_live_subpixel(subpixel: u16, scroll: u16);
        fn add_bg1_v_live_subpixel(subpixel: u16, scroll: u16);
        fn subtract_bg1_v_live_subpixel(value: u32);
        fn add_bg1_h_copy2_subpixel(subpixel: u16, scroll: u16);
        fn add_bg1_v_copy2_subpixel(subpixel: u16, scroll: u16);
        fn subtract_bg1_v_copy2_subpixel(subpixel: u16, scroll: u16);
        fn set_bg1_h_subpixel(value: u16);
        fn set_bg1_v_subpixel(value: u16);
        fn step_bg2_h_copy2_toward_cached();
        fn step_bg2_v_copy2_toward_cached();
        fn add_bg2_h_copy2(value: u16);
        fn add_bg2_v_copy2(value: u16);
        fn add_bg2_copy2_for_axis_signed(vertical: bool, value: i16);
        fn copy_bg1_live_to_ppu_copy();
        fn copy_live_to_ppu_copy();
        fn copy_bg2_live_to_bg1_live();
        fn copy_bg2_h_live_to_bg1_h_live();
        fn set_mapbak_main_tile_theme_index(value: u8);
        fn set_mapbak_sprite_graphics_index(value: u8);
        fn set_mapbak_aux_tile_theme_index(value: u8);
        fn set_mapbak_bg1_x_offset(value: u16);
        fn set_mapbak_bg1_y_offset(value: u16);
        fn set_mapbak_cgwsel_word(value: u16);
        fn set_mapbak_hdmaen(value: u8);
    }
}

pub(crate) struct NativeDisplayStateBridgeMut<'a> {
    pub(super) display: &'a mut DisplayState,
    pub(super) ram: &'a mut [u8],
}

impl<'a> NativeDisplayStateBridgeMut<'a> {
    pub(crate) fn new(display: &'a mut DisplayState, ram: &'a mut [u8]) -> Self {
        Self { display, ram }
    }

    pub(super) fn debug_assert_screen_brightness_matches_ram(&self) {
        debug_assert_eq!(
            self.display.screen_brightness,
            ram_byte(self.ram, INIDISP_COPY)
        );
    }

    pub(super) fn debug_assert_nmi_update_latch_matches_ram(&self) {
        debug_assert_eq!(
            self.display.nmi_update_latch,
            ram_byte(self.ram, NMI_BOOLEAN)
        );
    }

    pub(super) fn debug_assert_core_update_disable_flag_matches_ram(&self) {
        debug_assert_eq!(
            self.display.core_update_disable_flag,
            ram_byte(self.ram, NMI_DISABLE_CORE_UPDATES)
        );
    }

    pub(super) fn debug_assert_pending_nmi_subroutine_matches_ram(&self) {
        debug_assert_eq!(
            self.display.pending_nmi_subroutine,
            ram_byte(self.ram, NMI_SUBROUTINE_INDEX)
        );
    }

    pub(super) fn debug_assert_bg_vram_load_mode_matches_ram(&self) {
        debug_assert_eq!(
            self.display.bg_vram_load_mode,
            ram_byte(self.ram, NMI_LOAD_BG_FROM_VRAM)
        );
    }

    pub(super) fn debug_assert_pending_tilemap_update_matches_ram(&self) {
        debug_assert_eq!(
            self.display.pending_tilemap_update_destination_page,
            ram_byte(self.ram, NMI_UPDATE_TILEMAP_DST)
        );
        debug_assert_eq!(
            self.display.pending_tilemap_update_source_offset,
            read_le_u16(self.ram, NMI_UPDATE_TILEMAP_SRC)
        );
    }

    pub(super) fn debug_assert_bg_mode_matches_ram(&self) {
        debug_assert_eq!(self.display.bg_mode, ram_byte(self.ram, BGMODE_COPY));
    }

    pub(super) fn debug_assert_main_screen_layers_match_ram(&self) {
        debug_assert_eq!(self.display.main_screen_layers, ram_byte(self.ram, TM_COPY));
    }

    pub(super) fn debug_assert_screen_layer_masks_match_ram(&self) {
        debug_assert_eq!(self.display.main_screen_layers, ram_byte(self.ram, TM_COPY));
        debug_assert_eq!(self.display.sub_screen_layers, ram_byte(self.ram, TS_COPY));
    }

    pub(super) fn debug_assert_window_layer_masks_match_ram(&self) {
        debug_assert_eq!(
            self.display.bg12_window_selection,
            ram_byte(self.ram, W12SEL_COPY)
        );
        debug_assert_eq!(
            self.display.bg34_window_selection,
            ram_byte(self.ram, W34SEL_COPY)
        );
        debug_assert_eq!(
            self.display.object_color_window_selection,
            ram_byte(self.ram, WOBJSEL_COPY)
        );
        debug_assert_eq!(
            self.display.main_screen_window_layers,
            ram_byte(self.ram, TMW_COPY)
        );
        debug_assert_eq!(
            self.display.sub_screen_window_layers,
            ram_byte(self.ram, TSW_COPY)
        );
    }

    pub(super) fn debug_assert_nmi_copy_packets_request_matches_ram(&self) {
        debug_assert_eq!(
            self.display.nmi_copy_packets_request,
            ram_byte(self.ram, NMI_COPY_PACKETS_FLAG)
        );
    }

    pub(super) fn debug_assert_pending_polyhedral_update_matches_ram(&self) {
        debug_assert_eq!(
            self.display.pending_polyhedral_update,
            ram_byte(self.ram, NMI_FLAG_UPDATE_POLYHEDRAL)
        );
    }

    pub(super) fn debug_assert_chr_halfslot_request_matches_ram(&self) {
        debug_assert_eq!(
            self.display.chr_halfslot_request,
            ram_byte(self.ram, LOAD_CHR_HALFSLOT_EVEN_ODD)
        );
    }

    pub(super) fn debug_assert_nmi_thread_control_matches_ram(&self) {
        debug_assert_eq!(
            self.display.nmi_thread_active,
            ram_byte(self.ram, NMI_THREAD_ACTIVE) != 0
        );
        debug_assert_eq!(
            self.display.nmi_thread_stack_pointer,
            read_le_u16(self.ram, POLY_THREAD_STACK)
        );
    }

    pub(super) fn debug_assert_irq_control_matches_ram(&self) {
        debug_assert_eq!(self.display.irq_control_flag, ram_byte(self.ram, IRQ_FLAG));
        debug_assert_eq!(
            self.display.vertical_irq_trigger,
            ram_byte(self.ram, VIRQ_TRIGGER)
        );
        debug_assert_eq!(
            self.display.crystal_rotation_counter,
            ram_byte(self.ram, CRYSTAL_ROTATION_COUNTER)
        );
    }

    pub(super) fn debug_assert_sprite_dma_pointers_match_ram(&self) {
        debug_assert_eq!(
            self.display.sprite_dma_head_pointer,
            ram_byte(self.ram, DMA_HEAD_POINTER)
        );
        debug_assert_eq!(
            self.display.sprite_dma_body_pointer,
            ram_byte(self.ram, DMA_BODY_POINTER)
        );
    }

    pub(super) fn debug_assert_hdma_enable_mask_matches_ram(&self) {
        debug_assert_eq!(
            self.display.hdma_enable_mask,
            ram_byte(self.ram, HDMAEN_COPY)
        );
    }

    pub(super) fn debug_assert_mosaic_control_matches_ram(&self) {
        debug_assert_eq!(self.display.mosaic_copy, ram_byte(self.ram, MOSAIC_COPY));
        debug_assert_eq!(self.display.mosaic_level, ram_byte(self.ram, MOSAIC_LEVEL));
        debug_assert_eq!(
            self.display.mosaic_target_level,
            ram_byte(self.ram, MOSAIC_TARGET_LEVEL)
        );
        debug_assert_eq!(
            self.display.mosaic_direction,
            ram_byte(self.ram, MOSAIC_INC_OR_DEC)
        );
    }

    pub(super) fn debug_assert_nmi_load_target_address_matches_ram(&self) {
        debug_assert_eq!(
            self.display.nmi_load_target_address,
            read_le_u16(self.ram, NMI_LOAD_TARGET_ADDR)
        );
    }

    pub(super) fn debug_assert_incremental_vram_upload_counter_matches_ram(&self) {
        debug_assert_eq!(
            self.display.incremental_vram_upload_counter,
            ram_byte(self.ram, INCREMENTAL_COUNTER_FOR_VRAM)
        );
    }

    pub(super) fn debug_assert_link_dma_sources_match_ram(&self) {
        for slot in LINK_DMA_SOURCE_SLOTS {
            debug_assert_eq!(
                self.display.link_dma_sources.source(slot),
                read_le_u16(self.ram, slot.ram_address())
            );
        }
    }

    pub(super) fn debug_assert_bg_tile_animation_countdown_matches_ram(&self) {
        debug_assert_eq!(
            self.display.bg_tile_animation_countdown,
            read_le_u16(self.ram, BG_TILE_ANIMATION_COUNTDOWN)
        );
    }

    pub(super) fn debug_assert_message_dma_destination_address_matches_ram(&self) {
        debug_assert_eq!(
            self.display.message_dma_destination_address,
            read_le_u16(self.ram, MESSAGE_DMA_DST_ADDR)
        );
    }

    pub(super) fn debug_assert_message_dma_tile_range_matches_ram(&self) {
        debug_assert_eq!(
            self.display.message_dma_tile_base,
            read_le_u16(self.ram, MESSAGE_DMA_TILE_BASE)
        );
        debug_assert_eq!(
            self.display.message_dma_tile_limit,
            read_le_u16(self.ram, MESSAGE_DMA_TILE_LIMIT)
        );
        debug_assert_eq!(
            self.display.message_dma_tile_sentinel,
            read_le_u16(self.ram, MESSAGE_DMA_TILE_SENTINEL)
        );
    }

    pub(super) fn debug_assert_travel_bird_tile_offset_matches_ram(&self) {
        debug_assert_eq!(
            self.display.travel_bird_tile_offset,
            ram_byte(self.ram, FLAG_TRAVEL_BIRD)
        );
    }

    pub(super) fn debug_assert_animated_tile_upload_metadata_matches_ram(&self) {
        debug_assert_eq!(
            self.display.animated_tile_data_source_address,
            read_le_u16(self.ram, ANIMATED_TILE_DATA_SRC)
        );
        debug_assert_eq!(
            self.display.animated_tile_vram_destination_address,
            read_le_u16(self.ram, ANIMATED_TILE_VRAM_ADDR)
        );
    }

    pub(crate) fn set_screen_brightness(&mut self, value: u8) {
        self.display.set_screen_brightness(value);
        self.ram[INIDISP_COPY] = value;
        self.debug_assert_screen_brightness_matches_ram();
    }

    pub(crate) fn increment_screen_brightness(&mut self) -> u8 {
        let value = self.display.increment_screen_brightness();
        self.ram[INIDISP_COPY] = value;
        self.debug_assert_screen_brightness_matches_ram();
        value
    }

    pub(crate) fn decrement_screen_brightness(&mut self) -> u8 {
        let value = self.display.decrement_screen_brightness();
        self.ram[INIDISP_COPY] = value;
        self.debug_assert_screen_brightness_matches_ram();
        value
    }

    #[track_caller]
    pub(crate) fn latch_nmi_update(&mut self) {
        crate::types::ww_check(NMI_BOOLEAN, 1, "nmi-latch-set", 1);
        self.display.latch_nmi_update();
        self.ram[NMI_BOOLEAN] = 1;
        self.debug_assert_nmi_update_latch_matches_ram();
    }

    #[track_caller]
    pub(crate) fn clear_nmi_update_latch(&mut self) {
        crate::types::ww_check(NMI_BOOLEAN, 1, "nmi-latch-clear", 0);
        self.display.clear_nmi_update_latch();
        self.ram[NMI_BOOLEAN] = 0;
        self.debug_assert_nmi_update_latch_matches_ram();
    }

    pub(crate) fn set_core_update_disable_flag(&mut self, value: u8) {
        self.display.set_core_update_disable_flag(value);
        self.ram[NMI_DISABLE_CORE_UPDATES] = value;
        self.debug_assert_core_update_disable_flag_matches_ram();
    }

    pub(crate) fn set_core_update_disable_flag_word(&mut self, value: u16) {
        self.display.set_core_update_disable_flag_word(value);
        write_le_u16(self.ram, NMI_DISABLE_CORE_UPDATES, value);
        self.debug_assert_core_update_disable_flag_matches_ram();
    }

    pub(crate) fn clear_core_update_disable_flag(&mut self) {
        self.display.clear_core_update_disable_flag();
        self.ram[NMI_DISABLE_CORE_UPDATES] = 0;
        self.debug_assert_core_update_disable_flag_matches_ram();
    }

    pub(crate) fn increment_core_update_disable_flag(&mut self) -> u8 {
        let value = self.display.increment_core_update_disable_flag();
        self.ram[NMI_DISABLE_CORE_UPDATES] = value;
        self.debug_assert_core_update_disable_flag_matches_ram();
        value
    }

    pub(crate) fn set_pending_nmi_subroutine(&mut self, value: u8) {
        self.display.set_pending_nmi_subroutine(value);
        self.ram[NMI_SUBROUTINE_INDEX] = value;
        self.debug_assert_pending_nmi_subroutine_matches_ram();
    }

    pub(crate) fn clear_pending_nmi_subroutine(&mut self) {
        self.display.clear_pending_nmi_subroutine();
        self.ram[NMI_SUBROUTINE_INDEX] = 0;
        self.debug_assert_pending_nmi_subroutine_matches_ram();
    }

    pub(crate) fn take_pending_nmi_subroutine(&mut self) -> u8 {
        let value = self.display.take_pending_nmi_subroutine();
        self.ram[NMI_SUBROUTINE_INDEX] = 0;
        self.debug_assert_pending_nmi_subroutine_matches_ram();
        value
    }

    #[track_caller]
    pub(crate) fn set_bg_vram_load_mode(&mut self, value: u8) {
        crate::types::ww_check(NMI_LOAD_BG_FROM_VRAM, 1, "bg-vram-load-set", u32::from(value));
        self.display.set_bg_vram_load_mode(value);
        self.ram[NMI_LOAD_BG_FROM_VRAM] = value;
        self.debug_assert_bg_vram_load_mode_matches_ram();
    }

    #[track_caller]
    pub(crate) fn clear_bg_vram_load_mode(&mut self) {
        crate::types::ww_check(NMI_LOAD_BG_FROM_VRAM, 1, "bg-vram-load-clear", 0);
        self.display.clear_bg_vram_load_mode();
        self.ram[NMI_LOAD_BG_FROM_VRAM] = 0;
        self.debug_assert_bg_vram_load_mode_matches_ram();
    }

    pub(crate) fn queue_tilemap_update(&mut self, destination_page: u8, source_offset: u16) {
        self.display
            .queue_tilemap_update(destination_page, source_offset);
        self.ram[NMI_UPDATE_TILEMAP_DST] = destination_page;
        write_le_u16(self.ram, NMI_UPDATE_TILEMAP_SRC, source_offset);
        self.debug_assert_pending_tilemap_update_matches_ram();
    }

    pub(crate) fn clear_pending_tilemap_update_destination(&mut self) {
        self.display.clear_pending_tilemap_update_destination();
        self.ram[NMI_UPDATE_TILEMAP_DST] = 0;
        self.debug_assert_pending_tilemap_update_matches_ram();
    }

    pub(crate) fn set_bg_mode(&mut self, value: u8) {
        self.display.set_bg_mode(value);
        self.ram[BGMODE_COPY] = value;
        self.debug_assert_bg_mode_matches_ram();
    }

    pub(crate) fn set_main_screen_layers(&mut self, value: u8) {
        self.display.set_main_screen_layers(value);
        self.ram[TM_COPY] = value;
        self.debug_assert_main_screen_layers_match_ram();
    }

    pub(crate) fn and_main_screen_layers(&mut self, value: u8) {
        self.display.and_main_screen_layers(value);
        self.ram[TM_COPY] = self.display.main_screen_layers;
        self.debug_assert_main_screen_layers_match_ram();
    }

    pub(crate) fn or_main_screen_layers(&mut self, value: u8) {
        self.display.or_main_screen_layers(value);
        self.ram[TM_COPY] = self.display.main_screen_layers;
        self.debug_assert_main_screen_layers_match_ram();
    }

    pub(crate) fn set_sub_screen_layers(&mut self, value: u8) {
        self.display.set_sub_screen_layers(value);
        crate::types::ww_check(
            TS_COPY,
            1,
            "display.set_sub_screen_layers",
            u32::from(value),
        );
        self.ram[TS_COPY] = value;
        self.debug_assert_screen_layer_masks_match_ram();
    }

    pub(crate) fn clear_sub_screen_layers_word(&mut self) {
        self.display.clear_sub_screen_layers_word_alias();
        crate::types::ww_check(TS_COPY, 2, "display.clear_sub_screen_layers_word", 0);
        write_le_u16(self.ram, TS_COPY, 0);
        self.debug_assert_screen_layer_masks_match_ram();
        self.debug_assert_window_layer_masks_match_ram();
    }

    pub(crate) fn and_sub_screen_layers(&mut self, value: u8) {
        self.display.and_sub_screen_layers(value);
        crate::types::ww_check(
            TS_COPY,
            1,
            "display.and_sub_screen_layers",
            u32::from(self.display.sub_screen_layers),
        );
        self.ram[TS_COPY] = self.display.sub_screen_layers;
        self.debug_assert_screen_layer_masks_match_ram();
    }

    pub(crate) fn or_sub_screen_layers(&mut self, value: u8) {
        self.display.or_sub_screen_layers(value);
        crate::types::ww_check(
            TS_COPY,
            1,
            "display.or_sub_screen_layers",
            u32::from(self.display.sub_screen_layers),
        );
        self.ram[TS_COPY] = self.display.sub_screen_layers;
        self.debug_assert_screen_layer_masks_match_ram();
    }

    pub(crate) fn set_layer_masks_word(&mut self, value: u16) {
        self.display.set_layer_masks_word(value);
        crate::types::ww_check(TM_COPY, 2, "display.set_layer_masks_word", u32::from(value));
        write_le_u16(self.ram, TM_COPY, value);
        self.debug_assert_screen_layer_masks_match_ram();
    }

    pub(crate) fn set_bg12_window_selection(&mut self, value: u8) {
        self.display.set_bg12_window_selection(value);
        self.ram[W12SEL_COPY] = value;
        self.debug_assert_window_layer_masks_match_ram();
    }

    pub(crate) fn set_bg34_window_selection(&mut self, value: u8) {
        self.display.set_bg34_window_selection(value);
        self.ram[W34SEL_COPY] = value;
        self.debug_assert_window_layer_masks_match_ram();
    }

    pub(crate) fn set_object_color_window_selection(&mut self, value: u8) {
        self.display.set_object_color_window_selection(value);
        self.ram[WOBJSEL_COPY] = value;
        self.debug_assert_window_layer_masks_match_ram();
    }

    pub(crate) fn set_main_screen_window_layers(&mut self, value: u8) {
        self.display.set_main_screen_window_layers(value);
        self.ram[TMW_COPY] = value;
        self.debug_assert_window_layer_masks_match_ram();
    }

    pub(crate) fn set_sub_screen_window_layers(&mut self, value: u8) {
        self.display.set_sub_screen_window_layers(value);
        self.ram[TSW_COPY] = value;
        self.debug_assert_window_layer_masks_match_ram();
    }

    pub(crate) fn set_window_layer_masks(
        &mut self,
        bg12_window_selection: u8,
        bg34_window_selection: u8,
        object_color_window_selection: u8,
        main_screen_window_layers: u8,
        sub_screen_window_layers: u8,
    ) {
        self.display.set_window_layer_masks(
            bg12_window_selection,
            bg34_window_selection,
            object_color_window_selection,
            main_screen_window_layers,
            sub_screen_window_layers,
        );
        self.ram[W12SEL_COPY] = bg12_window_selection;
        self.ram[W34SEL_COPY] = bg34_window_selection;
        self.ram[WOBJSEL_COPY] = object_color_window_selection;
        self.ram[TMW_COPY] = main_screen_window_layers;
        self.ram[TSW_COPY] = sub_screen_window_layers;
        self.debug_assert_window_layer_masks_match_ram();
    }

    pub(crate) fn clear_window_layer_masks(&mut self) {
        self.display.clear_window_layer_masks();
        self.ram[W12SEL_COPY] = 0;
        self.ram[W34SEL_COPY] = 0;
        self.ram[WOBJSEL_COPY] = 0;
        self.ram[TMW_COPY] = 0;
        self.ram[TSW_COPY] = 0;
        self.debug_assert_window_layer_masks_match_ram();
    }

    pub(crate) fn clear_window_main_sub_masks(&mut self) {
        self.display.clear_window_main_sub_masks();
        write_le_u16(self.ram, TMW_COPY, 0);
        self.debug_assert_window_layer_masks_match_ram();
    }

    pub(crate) fn set_nmi_copy_packets_request(&mut self, value: u8) {
        self.display.set_nmi_copy_packets_request(value);
        self.ram[NMI_COPY_PACKETS_FLAG] = value;
        self.debug_assert_nmi_copy_packets_request_matches_ram();
    }

    pub(crate) fn request_nmi_copy_packets(&mut self) {
        self.display.request_nmi_copy_packets();
        self.ram[NMI_COPY_PACKETS_FLAG] = 1;
        self.debug_assert_nmi_copy_packets_request_matches_ram();
    }

    pub(crate) fn clear_nmi_copy_packets_request(&mut self) {
        self.display.clear_nmi_copy_packets_request();
        self.ram[NMI_COPY_PACKETS_FLAG] = 0;
        self.debug_assert_nmi_copy_packets_request_matches_ram();
    }

    pub(crate) fn request_polyhedral_nmi_update(&mut self) {
        self.display.request_polyhedral_nmi_update();
        self.ram[NMI_FLAG_UPDATE_POLYHEDRAL] = 0xff;
        self.debug_assert_pending_polyhedral_update_matches_ram();
    }

    pub(crate) fn clear_pending_polyhedral_update(&mut self) {
        self.display.clear_pending_polyhedral_update();
        self.ram[NMI_FLAG_UPDATE_POLYHEDRAL] = 0;
        self.debug_assert_pending_polyhedral_update_matches_ram();
    }

    pub(crate) fn set_chr_halfslot_request(&mut self, value: u8) {
        self.display.set_chr_halfslot_request(value);
        self.ram[LOAD_CHR_HALFSLOT_EVEN_ODD] = value;
        self.debug_assert_chr_halfslot_request_matches_ram();
    }

    pub(crate) fn clear_chr_halfslot_request(&mut self) {
        self.display.clear_chr_halfslot_request();
        self.ram[LOAD_CHR_HALFSLOT_EVEN_ODD] = 0;
        self.debug_assert_chr_halfslot_request_matches_ram();
    }

    pub(crate) fn increment_chr_halfslot_request(&mut self) -> u8 {
        let value = self.display.increment_chr_halfslot_request();
        self.ram[LOAD_CHR_HALFSLOT_EVEN_ODD] = value;
        self.debug_assert_chr_halfslot_request_matches_ram();
        value
    }

    pub(crate) fn activate_nmi_thread(&mut self) {
        self.display.activate_nmi_thread();
        self.ram[NMI_THREAD_ACTIVE] = 1;
        self.debug_assert_nmi_thread_control_matches_ram();
    }

    pub(crate) fn deactivate_nmi_thread(&mut self) {
        self.display.deactivate_nmi_thread();
        self.ram[NMI_THREAD_ACTIVE] = 0;
        self.debug_assert_nmi_thread_control_matches_ram();
    }

    pub(crate) fn set_nmi_thread_stack_pointer(&mut self, value: u16) {
        self.display.set_nmi_thread_stack_pointer(value);
        write_le_u16(self.ram, POLY_THREAD_STACK, value);
        self.debug_assert_nmi_thread_control_matches_ram();
    }

    pub(crate) fn set_irq_control_flag(&mut self, value: u8) {
        self.display.set_irq_control_flag(value);
        self.ram[IRQ_FLAG] = value;
        self.debug_assert_irq_control_matches_ram();
    }

    pub(crate) fn clear_irq_control_flag(&mut self) {
        self.display.clear_irq_control_flag();
        self.ram[IRQ_FLAG] = 0;
        self.debug_assert_irq_control_matches_ram();
    }

    pub(crate) fn set_vertical_irq_trigger(&mut self, value: u8) {
        self.display.set_vertical_irq_trigger(value);
        self.ram[VIRQ_TRIGGER] = value;
        self.debug_assert_irq_control_matches_ram();
    }

    pub(crate) fn advance_crystal_rotation_counter(&mut self, amount: u8) -> bool {
        let carry = self.display.advance_crystal_rotation_counter(amount);
        self.ram[CRYSTAL_ROTATION_COUNTER] = self.display.crystal_rotation_counter;
        self.debug_assert_irq_control_matches_ram();
        carry
    }

    pub(crate) fn set_sprite_dma_head_pointer(&mut self, value: u8) {
        self.display.set_sprite_dma_head_pointer(value);
        self.ram[DMA_HEAD_POINTER] = value;
        self.debug_assert_sprite_dma_pointers_match_ram();
    }

    pub(crate) fn set_sprite_dma_body_pointer(&mut self, value: u8) {
        self.display.set_sprite_dma_body_pointer(value);
        self.ram[DMA_BODY_POINTER] = value;
        self.debug_assert_sprite_dma_pointers_match_ram();
    }

    pub(crate) fn set_hdma_enable_mask(&mut self, value: u8) {
        self.display.set_hdma_enable_mask(value);
        self.ram[HDMAEN_COPY] = value;
        self.debug_assert_hdma_enable_mask_matches_ram();
    }

    pub(crate) fn clear_hdma_enable_mask(&mut self) {
        self.display.clear_hdma_enable_mask();
        self.ram[HDMAEN_COPY] = 0;
        self.debug_assert_hdma_enable_mask_matches_ram();
    }

    pub(crate) fn set_mosaic_copy(&mut self, value: u8) {
        self.display.set_mosaic_copy(value);
        self.ram[MOSAIC_COPY] = value;
        self.debug_assert_mosaic_control_matches_ram();
    }

    pub(crate) fn set_mosaic_copy_from_level_or(&mut self, mask: u8) {
        self.display.set_mosaic_copy_from_level_or(mask);
        self.ram[MOSAIC_COPY] = self.display.mosaic_copy;
        self.debug_assert_mosaic_control_matches_ram();
    }

    pub(crate) fn set_mosaic_level(&mut self, value: u8) {
        self.display.set_mosaic_level(value);
        self.ram[MOSAIC_LEVEL] = value;
        self.debug_assert_mosaic_control_matches_ram();
    }

    pub(crate) fn clear_mosaic_level(&mut self) {
        self.display.clear_mosaic_level();
        self.ram[MOSAIC_LEVEL] = 0;
        self.debug_assert_mosaic_control_matches_ram();
    }

    pub(crate) fn clear_mosaic_level_word(&mut self) {
        self.display.clear_mosaic_level_word_alias();
        write_le_u16(self.ram, MOSAIC_LEVEL, 0);
        self.debug_assert_mosaic_control_matches_ram();
    }

    pub(crate) fn increment_mosaic_level_by(&mut self, value: u8) -> u8 {
        let level = self.display.increment_mosaic_level_by(value);
        self.ram[MOSAIC_LEVEL] = level;
        self.debug_assert_mosaic_control_matches_ram();
        level
    }

    pub(crate) fn decrement_mosaic_level_by(&mut self, value: u8) -> u8 {
        let level = self.display.decrement_mosaic_level_by(value);
        self.ram[MOSAIC_LEVEL] = level;
        self.debug_assert_mosaic_control_matches_ram();
        level
    }

    pub(crate) fn set_mosaic_target_level(&mut self, value: u8) {
        self.display.set_mosaic_target_level(value);
        self.ram[MOSAIC_TARGET_LEVEL] = value;
        self.debug_assert_mosaic_control_matches_ram();
    }

    pub(crate) fn set_mosaic_target_level_word(&mut self, value: u16) {
        self.display.set_mosaic_target_level_word(value);
        write_le_u16(self.ram, MOSAIC_TARGET_LEVEL, value);
        self.debug_assert_mosaic_control_matches_ram();
    }

    pub(crate) fn clear_mosaic_target_level(&mut self) {
        self.display.clear_mosaic_target_level();
        self.ram[MOSAIC_TARGET_LEVEL] = 0;
        self.debug_assert_mosaic_control_matches_ram();
    }

    pub(crate) fn clear_mosaic_target_level_word(&mut self) {
        self.display.clear_mosaic_target_level_word_alias();
        write_le_u16(self.ram, MOSAIC_TARGET_LEVEL, 0);
        self.debug_assert_mosaic_control_matches_ram();
    }

    pub(crate) fn set_mosaic_direction(&mut self, value: u8) {
        self.display.set_mosaic_direction(value);
        self.ram[MOSAIC_INC_OR_DEC] = value;
        self.debug_assert_mosaic_control_matches_ram();
    }

    pub(crate) fn clear_mosaic_direction(&mut self) {
        self.display.clear_mosaic_direction();
        self.ram[MOSAIC_INC_OR_DEC] = 0;
        self.debug_assert_mosaic_control_matches_ram();
    }

    pub(crate) fn set_nmi_load_target_page(&mut self, value: u8) {
        self.display.set_nmi_load_target_page(value);
        self.ram[NMI_LOAD_TARGET_ADDR] = value;
        self.debug_assert_nmi_load_target_address_matches_ram();
    }

    pub(crate) fn set_nmi_load_target_address(&mut self, value: u16) {
        self.display.set_nmi_load_target_address(value);
        write_le_u16(self.ram, NMI_LOAD_TARGET_ADDR, value);
        self.debug_assert_nmi_load_target_address_matches_ram();
    }

    pub(crate) fn reset_incremental_vram_upload_counter(&mut self) {
        self.display.reset_incremental_vram_upload_counter();
        self.ram[INCREMENTAL_COUNTER_FOR_VRAM] = 0;
        self.debug_assert_incremental_vram_upload_counter_matches_ram();
    }

    pub(crate) fn increment_vram_upload_counter(&mut self) -> u8 {
        let value = self.display.increment_vram_upload_counter();
        self.ram[INCREMENTAL_COUNTER_FOR_VRAM] = value;
        self.debug_assert_incremental_vram_upload_counter_matches_ram();
        value
    }

    pub(super) fn set_link_dma_source(&mut self, slot: LinkDmaSourceSlot, value: u16) {
        self.display.set_link_dma_source(slot, value);
        write_le_u16(self.ram, slot.ram_address(), value);
        self.debug_assert_link_dma_sources_match_ram();
    }

    pub(crate) fn set_link_body_dma_sources(&mut self, top: u16, bottom: u16) {
        self.set_link_dma_source(LinkDmaSourceSlot::BodyTop, top);
        self.set_link_dma_source(LinkDmaSourceSlot::BodyBottom, bottom);
    }

    pub(crate) fn set_link_head_dma_sources(&mut self, top: u16, bottom: u16) {
        self.set_link_dma_source(LinkDmaSourceSlot::HeadTop, top);
        self.set_link_dma_source(LinkDmaSourceSlot::HeadBottom, bottom);
    }

    pub(crate) fn set_link_hand_dma_sources(&mut self, left: u16, right: u16) {
        self.set_link_dma_source(LinkDmaSourceSlot::HandLeft, left);
        self.set_link_dma_source(LinkDmaSourceSlot::HandRight, right);
    }

    pub(crate) fn set_link_sword_dma_sources(&mut self, upper: u16, lower: u16) {
        self.set_link_dma_source(LinkDmaSourceSlot::SwordUpper, upper);
        self.set_link_dma_source(LinkDmaSourceSlot::SwordLower, lower);
    }

    pub(crate) fn set_link_shield_dma_sources(&mut self, upper: u16, lower: u16) {
        self.set_link_dma_source(LinkDmaSourceSlot::ShieldUpper, upper);
        self.set_link_dma_source(LinkDmaSourceSlot::ShieldLower, lower);
    }

    pub(crate) fn set_link_aux_dma_sources(&mut self, upper: u16, lower: u16) {
        self.set_link_dma_source(LinkDmaSourceSlot::AuxUpper, upper);
        self.set_link_dma_source(LinkDmaSourceSlot::AuxLower, lower);
    }

    pub(crate) fn set_link_push_dma_sources(&mut self, upper: u16, lower: u16) {
        self.set_link_dma_source(LinkDmaSourceSlot::PushUpper, upper);
        self.set_link_dma_source(LinkDmaSourceSlot::PushLower, lower);
    }

    pub(crate) fn set_link_animated_tile_dma_sources(&mut self, upper: u16, lower: u16) {
        self.set_link_dma_source(LinkDmaSourceSlot::AnimatedTileUpper, upper);
        self.set_link_dma_source(LinkDmaSourceSlot::AnimatedTileLower, lower);
    }

    pub(crate) fn set_link_head_pointer_dma_sources(&mut self, upper: u16, lower: u16) {
        self.set_link_dma_source(LinkDmaSourceSlot::HeadPointerUpper, upper);
        self.set_link_dma_source(LinkDmaSourceSlot::HeadPointerLower, lower);
    }

    pub(crate) fn set_link_body_pointer_dma_sources(&mut self, upper: u16, lower: u16) {
        self.set_link_dma_source(LinkDmaSourceSlot::BodyPointerUpper, upper);
        self.set_link_dma_source(LinkDmaSourceSlot::BodyPointerLower, lower);
    }

    pub(crate) fn set_travel_bird_dma_sources(&mut self, upper: u16, lower: u16) {
        self.set_link_dma_source(LinkDmaSourceSlot::TravelBirdUpper, upper);
        self.set_link_dma_source(LinkDmaSourceSlot::TravelBirdLower, lower);
    }

    pub(crate) fn set_sprite_preparation_source_word(&mut self, word: usize, value: u16) {
        use LinkDmaSourceSlot::*;
        let slot = [BodyTop, BodyBottom, HeadTop, HeadBottom, HandLeft, HandRight,
            SwordUpper, SwordLower, ShieldUpper, ShieldLower, AuxUpper, AuxLower,
            PushUpper, PushLower][word];
        self.set_link_dma_source(slot, value);
    }

    pub(crate) fn set_sprite_preparation_pointer_word(&mut self, word: usize, value: u16) {
        let slot = [
            LinkDmaSourceSlot::HeadPointerUpper, LinkDmaSourceSlot::HeadPointerLower,
            LinkDmaSourceSlot::BodyPointerUpper, LinkDmaSourceSlot::BodyPointerLower,
            LinkDmaSourceSlot::TravelBirdUpper, LinkDmaSourceSlot::TravelBirdLower,
        ][word];
        self.set_link_dma_source(slot, value);
    }

    pub(crate) fn sprite_preparation_pointer_word(&self, pointer: usize) -> u16 {
        // The native producers own the low byte; the adjacent byte remains in
        // the native WRAM image. NMI_PrepareSprites loads both. Keep byte-sized
        // producers from clearing that retained high byte or interpreting it
        // as part of a gameplay flag (notably the travel-bird flag).
        let (address, low) = [
            (DMA_HEAD_POINTER, self.display.sprite_dma_head_pointer),
            (DMA_BODY_POINTER, self.display.sprite_dma_body_pointer),
            (FLAG_TRAVEL_BIRD, self.display.travel_bird_tile_offset),
        ][pointer];
        debug_assert_eq!(ram_byte(self.ram, address), low);
        read_le_u16(self.ram, address)
    }

    pub(crate) fn set_sprite_preparation_animation_word(&mut self, word: usize, value: u16) {
        let slot = [LinkDmaSourceSlot::AnimatedTileUpper, LinkDmaSourceSlot::AnimatedTileLower][word];
        self.set_link_dma_source(slot, value);
    }

    pub(crate) fn reset_bg_tile_animation_countdown(&mut self, value: u16) {
        self.display.reset_bg_tile_animation_countdown(value);
        write_le_u16(self.ram, BG_TILE_ANIMATION_COUNTDOWN, value);
        self.debug_assert_bg_tile_animation_countdown_matches_ram();
    }


    pub(crate) fn set_message_dma_destination_address(&mut self, value: u16) {
        self.display.set_message_dma_destination_address(value);
        write_le_u16(self.ram, MESSAGE_DMA_DST_ADDR, value);
        self.debug_assert_message_dma_destination_address_matches_ram();
    }

    pub(crate) fn set_message_dma_tile_base(&mut self, value: u16) {
        self.display.set_message_dma_tile_base(value);
        write_le_u16(self.ram, MESSAGE_DMA_TILE_BASE, value);
        self.debug_assert_message_dma_tile_range_matches_ram();
    }

    pub(crate) fn set_message_dma_tile_limit(&mut self, value: u16) {
        self.display.set_message_dma_tile_limit(value);
        write_le_u16(self.ram, MESSAGE_DMA_TILE_LIMIT, value);
        self.debug_assert_message_dma_tile_range_matches_ram();
    }

    pub(crate) fn set_message_dma_tile_sentinel(&mut self, value: u16) {
        self.display.set_message_dma_tile_sentinel(value);
        write_le_u16(self.ram, MESSAGE_DMA_TILE_SENTINEL, value);
        self.debug_assert_message_dma_tile_range_matches_ram();
    }

    pub(crate) fn set_travel_bird_tile_offset(&mut self, value: u8) {
        self.display.set_travel_bird_tile_offset(value);
        self.ram[FLAG_TRAVEL_BIRD] = value;
        self.debug_assert_travel_bird_tile_offset_matches_ram();
    }

    pub(crate) fn set_animated_tile_data_source_address(&mut self, value: u16) {
        self.display.set_animated_tile_data_source_address(value);
        write_le_u16(self.ram, ANIMATED_TILE_DATA_SRC, value);
        self.debug_assert_animated_tile_upload_metadata_matches_ram();
    }

    pub(crate) fn set_animated_tile_vram_destination_address(&mut self, value: u16) {
        self.display
            .set_animated_tile_vram_destination_address(value);
        write_le_u16(self.ram, ANIMATED_TILE_VRAM_ADDR, value);
        self.debug_assert_animated_tile_upload_metadata_matches_ram();
    }

    pub(crate) fn set_overworld_tile_attribute_word(&mut self, index: usize, value: u16) {
        let address = crate::game_state::constants::nmi::OVERWORLD_TILE_ATTR_BUFFER + index * 2;
        write_le_u16(self.ram, address, value);
        debug_assert_eq!(
            self.display.overworld_tile_attribute_word(self.ram, index),
            value
        );
    }

    pub(crate) fn set_overworld_tile_upload_word(&mut self, index: usize, value: u16) {
        let address = crate::game_state::constants::nmi::VRAM_UPLOAD_TILE_BUF + index * 2;
        write_le_u16(self.ram, address, value);
        debug_assert_eq!(
            self.display.overworld_tile_upload_word(self.ram, index),
            value
        );
    }

    pub(crate) fn terminate_overworld_tile_upload_words(&mut self, index: usize) {
        self.set_overworld_tile_upload_word(index, 0xffff);
    }

    pub(crate) fn copy_tilemap_upload_stripe_bytes(&mut self, bytes: &[u8]) {
        let start = crate::game_state::constants::nmi::TILEMAP_UPLOAD_BUFFER;
        let len = bytes.len().min(self.ram.len().saturating_sub(start));
        self.ram[start..start + len].copy_from_slice(&bytes[..len]);
        let cursor = self
            .display
            .apply_tilemap_upload_prefix_to_vram_cursor(&bytes[..len]);
        write_le_u16(self.ram, VRAM_UPLOAD_OFFSET, cursor);
        debug_assert_eq!(
            self.display.vram_upload_cursor,
            read_le_u16(self.ram, VRAM_UPLOAD_OFFSET)
        );
    }
}

