//! ZeldaState lifecycle, frame loop, PPU scanline helpers, initialization, and ROM/asset lookup.

use super::*;

impl ZeldaState {
    pub(crate) fn sync_native_game_state_from_ram(&mut self) {
        // Refresh remaining RAM-mirrored legacy structs while preserving all
        // live native-owned structs (including retired-bridge owners and
        // palette provenance). External seeds/checkpoints load native owners
        // explicitly via `import_wram_image` or `reload_direct_native_states_from_ram`.
        let mut reloaded = GameState::load_from_ram(&self.ram);
        Self::preserve_direct_native_states(&mut self.game_state, &mut reloaded);
        self.game_state = reloaded;
    }

    #[cfg(test)]
    pub(crate) fn project_native_game_state_to_ram(&mut self) {
        self.game_state.write_to_ram(&mut self.ram);
    }

    pub fn new() -> Self {
        let mut state = Self {
            ram: {
                let mut ram = vec![0; WRAM_SIZE];
                ram[0x0001] = 0x80;
                ram[0xbd40..0xbdc0].fill(0x55);
                ram
            },
            game_state: GameState::default(),
            pacing: crate::PacingState::default(),
            sram: vec![0; SRAM_SIZE],
            ppu: PpuState::new(),
            vram_chr_source: crate::chr_source::VramChrSourceTable::new(),
            vram_chr_preview_source: crate::chr_source::VramChrSourceTable::new(),
            animated_tile_pack: 0,
            bg3_vwf_glyph_runs: Vec::new(),
            bg3_vwf_glyph_run_dialogue_offsets: Vec::new(),
            bg3_vwf_glyph_run_dialogue_message_id: 0,
            published_bg3_vwf_glyph_runs: Vec::new(),
            published_bg3_vwf_glyph_run_dialogue_offsets: Vec::new(),
            published_dialogue_msg_read_pos: 0,
            published_dialogue_message_id: 0,
            rom_damage_check_y_register: None,
            dma: DmaState::new(),
            frame_ctr_dbg: 0,
            previous_host_controller_input: 0,
            rom: Vec::new(),
            assets: None,
            gloves_color: default_gloves_color(),
            initialized: false,
            apply_links_movement_to_camera_called: false,
            wanted_zelda_features: 0,
            state_recorder: StateRecorder::default(),
            dialogue_blk_index: 0,
            dialogue_font_blk_index: 0,
            dialogue_flags: 0,
            ending_coords: sprite::PrepOamCoordsRet::default(),
            audio: audio::AudioState::default(),
        };
        state.reload_direct_native_states_from_ram();
        state.sync_native_game_state_from_ram();
        state
    }

    pub fn reset(&mut self, preserve_sram: bool) {
        self.zelda_reset(preserve_sram);
    }

    pub fn zelda_initialize(&mut self) {
        self.dma.reset();
        self.ppu.reset();
        self.initialized = true;
    }

    pub fn zelda_reset(&mut self, preserve_sram: bool) {
        self.pacing.reset();
        self.frame_ctr_dbg = 0;
        self.previous_host_controller_input = 0;
        self.dma.reset();
        self.ppu.reset();
        self.bg3_vwf_glyph_runs.clear();
        self.bg3_vwf_glyph_run_dialogue_offsets.clear();
        self.published_bg3_vwf_glyph_runs.clear();
        self.published_bg3_vwf_glyph_run_dialogue_offsets.clear();
        self.import_wram_image(&vec![0; self.ram.len()]);
        if !preserve_sram {
            self.sram.fill(0);
        }
        self.zelda_restore_music_after_load_locked(true);
        self.initialized = true;
        self.apply_links_movement_to_camera_called = false;
        self.sync_native_game_state_from_ram();
    }

    /// Native builds always run in modern lag-free mode with declarative pacing.
    pub fn set_lag_free(&mut self, _enabled: bool) {}

    pub fn lag_free(&self) -> bool {
        true
    }

    pub fn set_pacing(&mut self, config: crate::PacingConfig) {
        self.pacing.config = config;
    }

    pub fn set_rom(&mut self, rom: &[u8]) {
        self.rom = strip_copier_header(rom).to_vec();
    }

    pub fn set_assets(&mut self, assets: &[u8]) -> Result<(), String> {
        let parsed = AssetPack::parse(assets)?;
        let driver_clock_assets = match (
            parsed.asset_by_name(SPC_DRIVER_TIMING_ASSET_NAME),
            parsed.asset(0),
        ) {
            (Some(driver), Some(intro_bank)) => Some((driver, intro_bank)),
            _ => None,
        };
        if let Some((driver, intro_bank)) = driver_clock_assets {
            self.initialize_spc_driver_clock(driver, intro_bank)?;
        } else {
            self.clear_spc_driver_clock();
        }
        self.assets = Some(parsed);
        self.gloves_color = default_gloves_color();
        Ok(())
    }

    /// Execute one complete modern 60 Hz game frame (init -> poly -> game loop -> NMI).
    pub fn run_frame_internal(&mut self, input: u16, run_what: u8) {
        if !self.initialized_animated_tile_data_source() {
            self.zelda_initialization_code();
        }
        if self.pacing.tick_transition_hold() {
            self.interrupt_nmi(input);
            return;
        }
        if run_what & crate::RUN_POLY != 0 {
            self.zelda_run_poly_loop();
        }
        if run_what & crate::RUN_MAIN != 0 {
            self.zelda_run_game_loop();
        }
        self.interrupt_nmi(input);
        self.sync_overworld_map16_state_from_ram();
    }

    pub fn zelda_run_frame_internal(&mut self, input: u16, run_what: u8) {
        self.run_frame_internal(input, run_what);
    }

    pub(super) fn zelda_ppu_write(&mut self, adr: u32, val: u8) {
        debug_assert!((0x2100..=0x213f).contains(&adr));
        self.ppu.write(adr as u8, val);
    }

    pub(super) fn zelda_ppu_write_word(&mut self, adr: u32, val: u16) {
        self.zelda_ppu_write(adr, val as u8);
        self.zelda_ppu_write(adr + 1, (val >> 8) as u8);
    }

    pub(super) fn ram_bytes_from(ram: &[u8], offset: usize, len: usize) -> Vec<u8> {
        ram.get(offset..offset + len)
            .map_or_else(Vec::new, |bytes| bytes.to_vec())
    }

    pub(super) fn u16_table_bytes(table: &[u16], byte_offset: usize) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(table.len() * 2);
        for &value in table {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        bytes
            .get(byte_offset..)
            .map_or_else(Vec::new, |s| s.to_vec())
    }

    /// Simulate 224 HDMA scanlines and capture (fixed_color_r, fixed_color_g, fixed_color_b)
    /// per scanline.  Used for GPU color math parity diagnostics.
    pub fn ppu_scanline_fixed_color(&mut self) -> Box<[(u8, u8, u8); 224]> {
        for i in 0..8 {
            self.dma.channel[i].hdma_active = self.game_state.display.is_hdma_channel_enabled(i);
        }
        let saved_cgram = self.ppu.cgram.clone();
        let saved_cgram_pointer = self.ppu.cgram_pointer;
        let saved_cgram_second_write = self.ppu.cgram_second_write;
        let saved_cgram_buffer = self.ppu.cgram_buffer;
        let saved_forced_blank = self.ppu.forced_blank;
        let saved_brightness = self.ppu.brightness;
        let saved_screen_enabled = self.ppu.screen_enabled;
        let saved_window1_left = self.ppu.window1_left;
        let saved_window1_right = self.ppu.window1_right;
        let saved_window2_left = self.ppu.window2_left;
        let saved_window2_right = self.ppu.window2_right;
        let saved_fcr = self.ppu.fixed_color_r;
        let saved_fcg = self.ppu.fixed_color_g;
        let saved_fcb = self.ppu.fixed_color_b;

        let channels: [_; 8] = std::array::from_fn(|i| self.dma.channel[i]);
        let mut hdma: [SimpleHdma; 8] = Default::default();
        for i in 0..8 {
            self.simple_hdma_init(&mut hdma[i], &channels[i]);
        }

        let mut result = Box::new([(0u8, 0u8, 0u8); 224]);
        for entry in result.iter_mut() {
            for channel in hdma.iter_mut() {
                self.simple_hdma_do_line(channel);
            }
            *entry = (
                self.ppu.fixed_color_r,
                self.ppu.fixed_color_g,
                self.ppu.fixed_color_b,
            );
        }

        self.ppu.cgram = saved_cgram;
        self.ppu.cgram_pointer = saved_cgram_pointer;
        self.ppu.cgram_second_write = saved_cgram_second_write;
        self.ppu.cgram_buffer = saved_cgram_buffer;
        self.ppu.forced_blank = saved_forced_blank;
        self.ppu.brightness = saved_brightness;
        self.ppu.screen_enabled = saved_screen_enabled;
        self.ppu.window1_left = saved_window1_left;
        self.ppu.window1_right = saved_window1_right;
        self.ppu.window2_left = saved_window2_left;
        self.ppu.window2_right = saved_window2_right;
        self.ppu.fixed_color_r = saved_fcr;
        self.ppu.fixed_color_g = saved_fcg;
        self.ppu.fixed_color_b = saved_fcb;
        result
    }

    pub(super) fn configure_ppu_side_space(&mut self) {
        self.sync_native_game_state_from_ram();
        self.assert_native_world_location_state_matches_ram();
        self.assert_native_display_state_matches_ram();
        let mut extra_left = 0u16;
        let mut extra_right = 0u16;
        let mut extra_bottom = 0u16;
        let frame = self.game_state.frame;
        let mut module = frame.main_module;
        if module == 14 {
            module = self.game_state.frame.saved_module_for_menu;
        }

        if module == 9 {
            if frame.main_module == 14 && frame.submodule == 7 && self.overworld_map_state() >= 4 {
                extra_left = PPU_SIDE_SPACE_LIMIT;
                extra_right = PPU_SIDE_SPACE_LIMIT;
                extra_bottom = 16;
            } else {
                let bg2x = self.game_state.display.ppu_scroll_copy.bg2_h_copy2();
                let bg2y = self.game_state.display.ppu_scroll_copy.bg2_v_copy2();
                // The camera boundary words belong to the room bounds owner.
                let bounds = &self.game_state.world.room_bounds;
                extra_left = bg2x.wrapping_sub(bounds.packed_left());
                extra_right = bounds.packed_right().wrapping_sub(bg2x);
                extra_bottom = bounds.packed_bottom().wrapping_sub(bg2y);
            }
        } else if module == 7 {
            if !(self.game_state.dungeon.torch.dungeon_dark_with_lantern()
                && self.game_state.display.sub_screen_layers != 0)
            {
                let qm = (self.game_state.world.transient.quadrant_fullsize_x() >> 1) as usize;
                let bg2x = self.game_state.display.ppu_scroll_copy.bg2_h_copy2();
                extra_left = bg2x.saturating_sub(self.game_state.world.room_bounds.x_bound(qm));
                extra_right = self
                    .game_state
                    .world
                    .room_bounds
                    .x_bound(qm + 2)
                    .saturating_sub(bg2x);
            }
            let qy = (self.game_state.world.transient.quadrant_fullsize_y() >> 1) as usize;
            let bg2y = self.game_state.display.ppu_scroll_copy.bg2_v_copy2();
            extra_bottom = self
                .game_state
                .world
                .room_bounds
                .y_bound(qy + 2)
                .saturating_sub(bg2y);
        } else if module == 20 || module == 0 || module == 1 {
            extra_left = PPU_SIDE_SPACE_LIMIT;
            extra_right = PPU_SIDE_SPACE_LIMIT;
            extra_bottom = 16;
        }

        self.ppu.extra_left_cur = extra_left.min(PPU_SIDE_SPACE_LIMIT) as u8;
        self.ppu.extra_right_cur = extra_right.min(PPU_SIDE_SPACE_LIMIT) as u8;
        self.ppu.extra_bottom_cur = extra_bottom.min(16) as u8;
    }

    pub(super) fn zelda_initialization_code(&mut self) {
        self.sound_load_intro_song_bank();
        self.startup_initialize_memory();
        self.set_animated_tile_data_source_address(0xa680);
        self.sync_native_game_state_from_ram();
    }

    pub(super) fn startup_initialize_memory(&mut self) {
        let mut image = self.wram_image().into_owned();
        image[0x0000..0x2000].fill(0);
        image[0xc500..0xc502].fill(0);
        self.sram[0x1ffe..0x2000].fill(0);
        for slot in 0..3 {
            let sig_off = 0x3e5 + slot * 0x500;
            let sig = u16::from_le_bytes([self.sram[sig_off], self.sram[sig_off + 1]]);
            if sig != 0x55aa {
                self.sram[sig_off..sig_off + 2].fill(0);
            }
        }
        image[0x13] = 0x80;
        image[0x15] = image[0x15].wrapping_add(1);
        self.import_wram_image(&image);
        self.zelda_ppu_write_word(0x212e, 0);
        self.sync_native_game_state_from_ram();
        self.initialize_palette_mirror_from_buffers();
    }

    pub(super) fn zelda_run_game_loop(&mut self) {
        // Multi-frame dialogue line scroll pacing (e.g. 2px, 2px, 1px across 3 frames).
        if let Some(pixels) = self.pacing.advance_dialogue_scroll() {
            let done = self.render_text_scroll_pixels(pixels);
            if done {
                let read_pos = self.game_state.messaging.runtime.dialogue_msg_read_pos();
                self.messaging_state_mut()
                    .set_dialogue_msg_read_pos(read_pos.wrapping_add(1));
                self.pacing.clear_dialogue_scroll();
            }
            self.finish_dialogue_character_render_call();
            self.complete_module0e_interface_after_run();
            self.nmi_prepare_sprites();
            self.clear_nmi_update_latch();
            return;
        }

        self.increment_frame_counter();
        self.clear_oam_buffer();
        self.module_main_routing();
        self.nmi_prepare_sprites();
        self.clear_nmi_update_latch();
    }

    pub(super) fn finish_recoil_landing(&mut self) {
        if self.game_state.player.follower_link.lower_level_state() == 2 {
            self.follower_link_state_mut().set_lower_level_state(0);
        }
        if self
            .game_state
            .player
            .follower_link
            .about_to_jump_off_ledge()
            != 0
        {
            self.dungeon_handle_layer_change();
        }
        self.follower_link_state_mut().finish_recoil_landing();
    }

    pub(super) fn finish_ground_movement_tail(&mut self, clear_vel_after: bool) {
        self.link_handle_diagonal_collision();
        self.finish_ground_movement_after_diagonal(clear_vel_after);
    }

    pub(super) fn finish_ground_movement_tail_marked(&mut self, clear_vel_after: bool, _marked: bool) {
        self.finish_ground_movement_tail(clear_vel_after);
    }

    pub(super) fn finish_ground_movement_after_diagonal(&mut self, clear_vel_after: bool) {
        self.link_handle_velocity();
        self.link_handle_cardinal_collision();
        self.link_handle_moving_animation_full_long_entry();
        if clear_vel_after {
            self.finish_ground_movement_clear_vel_tail();
            return;
        }
        self.finish_ground_movement_camera_tail();
    }

    pub(super) fn finish_ground_movement_clear_vel_tail(&mut self) {
        self.follower_link_state_mut().clear_movement_velocity();
        self.finish_ground_movement_camera_tail();
    }

    pub(super) fn read_predefined_tile_words(&self, src: u16, count: usize) -> Vec<u16> {
        let start = (src >> 1) as usize;
        (0..count).map(|i| self.asset_u16(69, start + i)).collect()
    }

    pub(super) fn apply_opened_chest_tiles(&mut self, pos: u16, loc: u16, src: &[u16]) -> u16 {
        let attr = if loc < 0x8000 {
            crate::tile_definition::NativeTile::OPEN_CHEST
        } else {
            crate::tile_definition::NativeTile::GROUND
        };
        let positions = [pos, pos + 64, pos + 1, pos + 65];
        for (i, &tile_pos) in positions.iter().enumerate() {
            // C writes `dung_bg2[tile_pos]` flat; a chest at tile_pos >= 0x1000 spills into
            // the contiguous BG1 span. set_bg2_tile drops that OOB index, leaving the opened
            // chest's spilled tile undrawn — route through the spill-aware path (as
            // Dungeon_Store2x2 / set_spiral_stair_wall_priority do).
            self.dungeon_room_tilemaps_mut().set_room_tilemap_word(
                crate::game_state::constants::DUNG_BG2,
                tile_pos,
                src[i],
            );
            self.dungeon_bg2_attributes_mut()
                .set_bg2_tile(tile_pos as usize, attr);
        }

        let dst = self.game_state.display.current_vram_upload_data_address();
        for (i, &tile_pos) in positions.iter().enumerate() {
            let base = dst + i * 6;
            let addr = self.dungeon_map_vram_addr(tile_pos);
            self.write_vram_upload_absolute_word(base, addr);
            self.write_vram_upload_absolute_word(base + 2, 0x0100);
            self.write_vram_upload_absolute_word(base + 4, src[i]);
        }
        self.write_vram_upload_absolute_word(dst + 24, 0xffff);
        self.advance_vram_upload_cursor_by(24);
        self.set_bg_vram_load_mode(1);
        self.dungeon_flag_room_data_quadrants();
        if self.game_state.system_signals.sound_effect_2() == 0 {
            self.set_sound_effect_2(14);
        }
        loc & 0x7fff
    }

    pub(super) fn set_backdrop_color_black(&mut self) {
        self.set_fixed_color_red(0x20);
        self.set_fixed_color_green(0x40);
        self.set_fixed_color_blue(0x80);
    }

    pub(super) fn write_intro_x(&mut self, k: usize, value: i16) {
        self.intro_actor_mut(k).set_x(value);
    }

    pub(super) fn write_intro_y(&mut self, k: usize, value: i16) {
        self.intro_actor_mut(k).set_y(value);
    }

    pub(super) fn rom_byte_snes(&self, addr: u32) -> Option<u8> {
        if addr & 0x8000 == 0 {
            return None;
        }
        let offset = (((addr >> 16) & 0x7f) as usize) * 0x8000 + (addr as usize & 0x7fff);
        self.rom.get(offset).copied()
    }

    pub(super) fn rom_word_snes(&self, addr: u32) -> Option<u16> {
        Some(self.rom_byte_snes(addr)? as u16 | ((self.rom_byte_snes(addr + 1)? as u16) << 8))
    }

    pub(super) fn rom_or_asset_word_snes(&self, addr: u32) -> Option<u16> {
        self.rom_word_snes(addr)
            .or_else(|| self.palette_asset_word_snes(addr))
    }

    pub(super) fn asset_memblk(&self, asset: usize, index: usize) -> Option<MemBlk<'_>> {
        let asset = self.assets.as_ref()?.asset(asset)?;
        Some(find_index_in_memblk(MemBlk { ptr: asset }, index))
    }

    pub(super) fn asset_raw(&self, asset: usize) -> Option<&[u8]> {
        self.assets.as_ref()?.asset(asset)
    }

    pub(super) fn asset_u8(&self, asset: usize, index: usize) -> u8 {
        self.asset_raw(asset)
            .and_then(|data| data.get(index))
            .copied()
            .unwrap_or(0)
    }

    pub(super) fn asset_u16(&self, asset: usize, index: usize) -> u16 {
        self.asset_raw(asset)
            .map(|data| read_word_from_slice(data, index * 2))
            .unwrap_or(0)
    }

    pub(super) fn clear_intro_wram_block_columns(&mut self, start_offset: u16, stop_offset: u16) -> u16 {
        self.flush_direct_native_states_to_ram();
        let next_offset = SystemWorkArea::clear_intro_wram_block_columns(
            |base| self.write_wram_word(base, 0),
            start_offset,
            stop_offset,
        );
        self.reload_direct_native_states_from_ram();
        self.sync_native_game_state_from_ram();
        next_offset
    }
}

impl Default for ZeldaState {
    fn default() -> Self {
        Self::new()
    }
}

