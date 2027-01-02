//! `ZeldaState` methods split out of `zelda_rtl.rs` by topic (scroll).
//! Mechanical move: bodies are unchanged; private methods became
//! `pub(super)` so the parent module and its siblings can call them.

use super::*;

impl ZeldaState {
    pub(crate) fn set_bg1_x_low(&mut self, value: u8) {
        let hi = self.game_state.display.ppu_scroll_copy.bg1_h_copy2() & 0xff00;
        self.ppu_scroll_mut().set_bg1_h_copy2(hi | u16::from(value));
    }

    pub(crate) fn set_bg1_y_low(&mut self, value: u8) {
        let hi = self.game_state.display.ppu_scroll_copy.bg1_v_copy2() & 0xff00;
        self.ppu_scroll_mut().set_bg1_v_copy2(hi | u16::from(value));
    }

    pub(crate) fn set_allow_scroll_z(&mut self, value: u8) {
        self.world_transient_mut().set_allow_scroll_z(value);
    }

    pub(crate) fn mode7_zoom_timer(&self) -> u8 {
        self.game_state.world.overworld.map_zoom.timer
    }

    pub(crate) fn set_overworld_vertical_scroll_delta_low(&mut self, value: u8) {
        self.overworld_scroll_delta_mut()
            .set_vertical_delta_low_byte(value);
    }

    pub(crate) fn set_overworld_horizontal_scroll_delta_low(&mut self, value: u8) {
        self.overworld_scroll_delta_mut()
            .set_horizontal_delta_low_byte(value);
    }

    pub(crate) fn set_overworld_vertical_scroll_delta(&mut self, value: u16) {
        self.overworld_scroll_delta_mut()
            .set_vertical_delta_word(value);
    }

    pub(crate) fn set_overworld_horizontal_scroll_delta(&mut self, value: u16) {
        self.overworld_scroll_delta_mut()
            .set_horizontal_delta_word(value);
    }

    pub(crate) fn clear_overworld_vertical_scroll_delta_low(&mut self) {
        self.overworld_scroll_delta_mut()
            .clear_vertical_delta_low_byte();
    }

    pub(crate) fn set_bg12_window_selection(&mut self, value: u8) {
        self.display_core_mut().set_bg12_window_selection(value);
    }

    pub(crate) fn set_bg34_window_selection(&mut self, value: u8) {
        self.display_core_mut().set_bg34_window_selection(value);
    }

    pub(crate) fn set_object_color_window_selection(&mut self, value: u8) {
        self.display_core_mut()
            .set_object_color_window_selection(value);
    }

    pub(crate) fn set_main_screen_window_layers(&mut self, value: u8) {
        self.display_core_mut().set_main_screen_window_layers(value);
    }

    pub(crate) fn set_sub_screen_window_layers(&mut self, value: u8) {
        self.display_core_mut().set_sub_screen_window_layers(value);
    }

    pub(crate) fn clear_window_layer_masks(&mut self) {
        self.display_core_mut().clear_window_layer_masks();
    }

    pub(crate) fn clear_window_main_sub_masks(&mut self) {
        self.display_core_mut().clear_window_main_sub_masks();
    }

    pub(crate) fn set_hdma_enable_mask(&mut self, value: u8) {
        self.display_core_mut().set_hdma_enable_mask(value);
    }

    pub(crate) fn clear_hdma_enable_mask(&mut self) {
        self.display_core_mut().clear_hdma_enable_mask();
    }

    pub(crate) fn clear_dungeon_map_floor_scroll_step(&mut self) {
        self.dungeon_map_mut().clear_dungmap_floor_scroll_step();
    }

    pub(crate) fn increment_dungeon_map_floor_scroll_step(&mut self) {
        self.dungeon_map_mut().increment_dungmap_floor_scroll_step();
    }

    pub(crate) fn set_dungeon_map_scroll_draw_offset(&mut self, value: u16) {
        self.dungeon_map_mut().set_scroll_draw_offset(value);
    }

    pub(crate) fn set_dungeon_map_scroll_input(&mut self, value: u16) {
        self.dungeon_map_mut().set_scroll_input(value);
    }

    pub(crate) fn set_dungeon_map_scroll_target_y(&mut self, value: u16) {
        self.dungeon_map_mut().set_dungmap_scroll_target_y(value);
    }

    pub(crate) fn clear_dungeon_map_scroll_state(&mut self) {
        self.dungeon_map_mut().clear_scroll_state();
    }

    pub(crate) fn set_color_window_selection(&mut self, value: u8) {
        self.palette_filter_mut().set_color_window_selection(value);
    }

    pub(crate) fn set_color_window_and_math_word(&mut self, value: u16) {
        self.palette_filter_mut()
            .set_color_window_and_math_word(value);
    }

    pub(crate) fn dungeon_bg2_attribute_table(&self) -> &[u8] {
        self.game_state
            .display
            .dungeon_bg2_attribute_table(&self.ram)
    }

    pub(crate) fn dungeon_bg1_attribute_table(&self) -> &[u8] {
        self.game_state
            .display
            .dungeon_bg1_attribute_table(&self.ram)
    }

    pub(crate) fn set_select_file_name_scroll_x(&mut self, value: u16) {
        self.select_file_menu_mut().set_name_scroll_x(value);
    }

    pub(crate) fn set_select_file_name_scroll_x_step(&mut self, value: u8) {
        self.select_file_menu_mut().set_name_scroll_x_step(value);
    }

    pub(crate) fn advance_select_file_name_scroll_x_step_by(&mut self, value: u8) -> u8 {
        self.select_file_menu_mut()
            .advance_name_scroll_x_step_by(value)
    }

    pub(crate) fn clear_select_file_name_scroll_y_step(&mut self) {
        self.select_file_menu_mut().clear_name_scroll_y_step();
    }

    pub(crate) fn increment_select_file_name_scroll_y_step(&mut self) -> u8 {
        self.select_file_menu_mut().increment_name_scroll_y_step()
    }

    pub(crate) fn set_select_file_name_scroll_x_direction(&mut self, value: u8) {
        self.select_file_menu_mut()
            .set_name_scroll_x_direction(value);
    }

    pub(super) fn simple_hdma_get_ptr(&self, p: u32) -> Option<Vec<u8>> {
        let ram = &self.ram;
        match p {
            0x0cfa87 => Some(ATTRACT_BG_DMA_SETUP.to_vec()),
            0x0cfa94 => Some(ATTRACT_TILEMAP_DMA_SETUP.to_vec()),
            0x0ebd53 => Some(ENDING_HDMA_SETUP.to_vec()),
            0x00f2fb => Some(SPOTLIGHT_INDIRECT_HDMA_SETUP.to_vec()),
            0x0abdcf => Some(MAP_MODE_HDMA_SETUP_NEAR.to_vec()),
            0x0abdd6 => Some(MAP_MODE_HDMA_SETUP_FAR.to_vec()),
            0x0abddd => Some(ATTRACT_INDIRECT_HDMA_SETUP.to_vec()),
            0x02c80c => Some(PRAYING_SCENE_HDMA_SETUP.to_vec()),
            0x001b00 => Some(Self::ram_bytes_from(ram, HDMA_TABLE_DYNAMIC, 0x1e0)),
            0x001be0 => Some(Self::ram_bytes_from(ram, HDMA_TABLE_DYNAMIC + 0xe0, 0x100)),
            0x001bf0 => Some(Self::ram_bytes_from(ram, HDMA_TABLE_DYNAMIC + 0xf0, 0xf0)),
            0x0add27 => Some(Self::u16_table_bytes(&MAP_MODE_PERSPECTIVE_ZOOMS_NEAR, 0)),
            0x0ade07 => Some(Self::u16_table_bytes(
                &MAP_MODE_PERSPECTIVE_ZOOMS_NEAR,
                0xe0,
            )),
            0x0adee7 => Some(Self::u16_table_bytes(&MAP_MODE_PERSPECTIVE_ZOOMS_FAR, 0)),
            0x0adfc7 => Some(Self::u16_table_bytes(&MAP_MODE_PERSPECTIVE_ZOOMS_FAR, 0xe0)),
            // The ending HDMA table points at the four packed room bounds.
            0x000600 | 0x000602 | 0x000604 | 0x000606 => {
                Some(self.read_wram_image_word(p as usize, 2).to_le_bytes().to_vec())
            }
            0x0000e2 => Some(Self::ram_bytes_from(
                ram,
                PpuScrollCopyState::bg2_h_copy2_offset(),
                2,
            )),
            _ => None,
        }
    }

    /// Channels enabled for the next visible frame.
    pub fn hdma_enable_mask(&self) -> u8 {
        self.game_state.display.hdma_enable_mask
    }

    /// `$00:FE2E`: the mirror warp writes only `$4360`/`$4370` (transfer
    /// unit and B-bus register). Both channels keep the table address and
    /// banks the previous HDMA effect left, so after the world map BG1 reads
    /// the map's perspective table instead of the wave table.
    pub(super) fn hdma_set_transfer_only(&mut self, transfer_unit: u8, reg6: u8, reg7: u8) {
        for (channel, reg) in [(6, reg6), (7, reg7)] {
            let ch = &mut self.dma.channel[channel];
            ch.mode = transfer_unit & 7;
            ch.fixed = transfer_unit & 8 != 0;
            ch.decrement = transfer_unit & 0x10 != 0;
            ch.unused_bit = transfer_unit & 0x20 != 0;
            ch.indirect = transfer_unit & 0x40 != 0;
            ch.from_b = transfer_unit & 0x80 != 0;
            ch.b_adr = reg;
        }
    }

    pub(super) fn hdma_retarget_channel7_window(&mut self) {
        self.dma.write_register(0x4370, 0x41);
        self.dma.write_register(0x4371, 0x26);
    }

    pub(super) fn hdma_setup(
        &mut self,
        addr6: u32,
        addr7: u32,
        transfer_unit: u8,
        reg6: u8,
        reg7: u8,
        indirect_bank: u8,
    ) {
        if addr6 != 0 {
            let ch = &mut self.dma.channel[6];
            ch.mode = transfer_unit & 7;
            ch.fixed = transfer_unit & 8 != 0;
            ch.decrement = transfer_unit & 0x10 != 0;
            ch.unused_bit = transfer_unit & 0x20 != 0;
            ch.indirect = transfer_unit & 0x40 != 0;
            ch.from_b = transfer_unit & 0x80 != 0;
            ch.b_adr = reg6;
            ch.a_adr = addr6 as u16;
            ch.a_bank = (addr6 >> 16) as u8;
            ch.ind_bank = indirect_bank;
        }

        let ch = &mut self.dma.channel[7];
        ch.mode = transfer_unit & 7;
        ch.fixed = transfer_unit & 8 != 0;
        ch.decrement = transfer_unit & 0x10 != 0;
        ch.unused_bit = transfer_unit & 0x20 != 0;
        ch.indirect = transfer_unit & 0x40 != 0;
        ch.from_b = transfer_unit & 0x80 != 0;
        ch.b_adr = reg7;
        ch.a_adr = addr7 as u16;
        ch.a_bank = (addr7 >> 16) as u8;
        ch.ind_bank = indirect_bank;
    }

    pub(super) fn finish_ground_movement_camera_tail(&mut self) {
        self.follower_link_state_mut().clear_pit_correction();
        self.finish_ground_movement_camera_after_pit_clear();
    }

    pub(super) fn finish_ground_movement_camera_after_pit_clear(&mut self) {
        if self.apply_links_movement_to_camera_called && self.game_state.enhanced_features.has(4096)
        {
            return;
        }
        self.handle_indoor_camera_and_doors();
    }
}

impl crate::zelda_rtl::DisplayUpdate<'_> {
    pub(crate) fn set_window_layer_masks(
        &mut self,
        bg12_window_selection: u8,
        bg34_window_selection: u8,
        object_color_window_selection: u8,
        main_screen_window_layers: u8,
        sub_screen_window_layers: u8,
    ) {
        self.display_core_mut().set_window_layer_masks(
            bg12_window_selection,
            bg34_window_selection,
            object_color_window_selection,
            main_screen_window_layers,
            sub_screen_window_layers,
        );
    }
}
