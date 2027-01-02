//! Dungeon map rendering, floor selection, room markers, and graphics recovery.

use super::*;

impl ZeldaState {
    /// ROM: `Module0E_03_DungeonMap`
    pub(in crate::zelda_rtl) fn module0e_03_dungeon_map(&mut self) {
        self.replay_trace_ram_watch("dungmap-before-submodule");
        match self.overworld().map_ui.map_state() {
            0 => self.dung_map_backup(),
            1 => self.module0e_03_01_draw_map(),
            2 => self.dung_map_lighten_up_map(),
            3 => self.dungeon_map_handle_input_and_sprites(),
            4 => self.dung_map_4(),
            5 => self.dung_map_fade_map_to_black(),
            6 => self.dungeon_map_recover_gfx(),
            7 => self.toggle_star_tiles_and_advance(),
            _ => self.dung_map_restore_old(),
        }
        self.replay_trace_ram_watch("dungmap-after-submodule");
    }

    /// ROM: `Module0E_03_01_DrawMap`
    pub(in crate::zelda_rtl) fn module0e_03_01_draw_map(&mut self) {
        self.replay_trace_ram_watch("dungmap-draw-before-init");
        match self.game_state.dungeon_map_display.dungmap_init_state() {
            0 => self.module0e_03_01_00_prep_map_graphics(),
            1 => self.module0e_03_01_01_draw_level(),
            2 => self.module0e_03_01_02_draw_floors_backdrop(),
            3 => self.module0e_03_01_03_draw_rooms(),
            4 => self.dungeon_map_draw_room_markers(),
            // C dispatches through kDungMapInit and asserts in debug if this
            // state is outside the initialized table.
            state => panic!("Module0E_03_01_DrawMap invalid dungmap_init_state {state}"),
        }
        self.replay_trace_ram_watch("dungmap-draw-after-init");
    }

    /// ROM: `Module0E_03_01_00_PrepMapGraphics`
    pub(in crate::zelda_rtl) fn module0e_03_01_00_prep_map_graphics(&mut self) {
        self.replay_trace_ram_watch("dungmap-prep-entry");
        let hdmaen_bak = self.game_state.display.hdma_enable_mask;
        self.clear_hdma_enable_mask();
        let main_tile_theme = self.game_state.world.palette_theme.main_tile_theme_index();
        let sprite_gfx = self.game_state.sprites.system.graphics_index();
        let aux_tile_theme = self.game_state.world.palette_theme.aux_tile_theme_index();
        let main_layers = self.game_state.display.main_screen_layers;
        let sub_layers = self.game_state.display.sub_screen_layers;
        self.ppu_scroll_mut().set_mapbak_main_tile_theme_index(main_tile_theme);
        self.ppu_scroll_mut().set_mapbak_sprite_graphics_index(sprite_gfx);
        self.ppu_scroll_mut().set_mapbak_aux_tile_theme_index(aux_tile_theme);
        self.ppu_scroll_mut().set_mapbak_tm(main_layers);
        self.ppu_scroll_mut().set_mapbak_ts(sub_layers);
        self.game_state.world.palette_theme.set_main_tile_theme_index(32);
        let graphics_index =
            0x80 | (self.game_state.inventory.save_progress.palace_index_x2() >> 1);
        self.sprite_system_mut().set_graphics_index(graphics_index);
        self.game_state.world.palette_theme.set_aux_tile_theme_index(64);
        self.set_main_screen_layers(0x16);
        self.display_update().set_sub_screen_layers(1);
        self.erase_tile_maps_dungeonmap();

        self.initialize_tilesets();
        self.select_overworld_aux_palette_offset();
        self.replay_trace_ram_watch("dungmap-prep-before-bg-palette");
        self.palette_load_dungeon_map_bg();
        self.replay_trace_ram_watch("dungmap-prep-after-bg-palette");
        self.palette_load_dungeon_map_sprite();
        self.replay_trace_ram_watch("dungmap-prep-after-sprite-palette");
        self.set_hud_palette(1);
        self.palette_load_hud();
        self.replay_trace_ram_watch("dungmap-prep-after-hud-palette");
        self.load_actual_gear_palettes();
        self.replay_trace_ram_watch("dungmap-prep-after-gear-palette");
        self.signals_mut().increment_cgram_update_flag();
        self.increment_dungeon_map_init_state();
        self.set_hdma_enable_mask(hdmaen_bak);
        self.request_background_stripes(BackgroundStripes::DungeonMap);
        self.set_core_update_disable_flag(9);
        self.replay_trace_ram_watch("dungmap-prep-exit");
    }

    /// ROM: `Module0E_03_01_01_DrawLEVEL`
    pub(in crate::zelda_rtl) fn module0e_03_01_01_draw_level(&mut self) {
        let dung = usize::from(self.game_state.inventory.save_progress.palace_index_x2() >> 1)
            .min(DUNGEON_MAP_LEVEL_LABEL_INDEX_BY_DUNGEON.len() - 1);
        let i = DUNGEON_MAP_LEVEL_LABEL_INDEX_BY_DUNGEON[dung] >> 1;
        if i >= 0 {
            let i = i as usize;
            self.display_update().write_vram_upload_level_label_tiles(
                &DUNGEON_MAP_LEVEL_LABEL_TOP_STRIPE,
                &DUNGEON_MAP_LEVEL_LABEL_BOTTOM_STRIPE,
            );
            self.display_update()
                .write_vram_upload_buffer_word(14, DUNGEON_MAP_LEVEL_LABEL_TOP_TILES[i]);
            self.display_update()
                .write_vram_upload_buffer_word(30, DUNGEON_MAP_LEVEL_LABEL_BOTTOM_TILES[i]);
            self.request_background_stripes(BackgroundStripes::UploadBuffer);
        }
        self.increment_dungeon_map_init_state();
    }

    /// ROM: `Module0E_03_01_02_DrawFloorsBackdrop`
    pub(in crate::zelda_rtl) fn module0e_03_01_02_draw_floors_backdrop(&mut self) {
        let dung = usize::from(self.game_state.inventory.save_progress.palace_index_x2() >> 1)
            .min(DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON.len() - 1);
        let t5 = DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON[dung];
        let mut offs = 0usize;

        if t5 & 0x0100 != 0 {
            for &tile in &DUNGEON_MAP_FLOOR_LIST_HEADER_STRIPE {
                self.display_update()
                    .write_vram_upload_buffer_word(offs * 2, tile);
                offs += 1;
            }
            let mut t = 0x1123u16;
            for _ in 0..16 {
                self.display_update()
                    .write_vram_upload_buffer_word(offs * 2, t.swap_bytes());
                self.display_update()
                    .write_vram_upload_buffer_word((offs + 1) * 2, 0x0e40);
                self.display_update()
                    .write_vram_upload_buffer_word((offs + 2) * 2, 0x1b2e);
                t = t.wrapping_add(0x20);
                offs += 3;
            }
        }

        let t5_low = t5 as u8;
        let tab7_index = if t5_low >= 0x50 {
            usize::from((t5_low >> 4).wrapping_sub(4))
        } else if t5 & 0x0f >= 5 {
            usize::from(t5 & 0x0f)
        } else {
            0
        };
        let mut t7 = DUNGEON_MAP_FLOOR_LIST_VRAM_STARTS[tab7_index];
        let t7_org = t7;
        let mut j = 0usize;
        loop {
            self.display_update()
                .write_vram_upload_buffer_word(offs * 2, t7.swap_bytes());
            offs += 1;
            self.display_update()
                .write_vram_upload_buffer_word(offs * 2, 0x0e40);
            offs += 1;
            self.display_update().write_vram_upload_buffer_word(
                offs * 2,
                DUNGEON_MAP_FLOOR_LIST_LABEL_TILES[j] + if t5 & 0x0200 != 0 { 0x0400 } else { 0 },
            );
            offs += 1;
            if j != 6 {
                j += 1;
            }
            t7 = t7.wrapping_add(0x20);
            if t7 >= 0x1360 {
                break;
            }
        }
        self.display_update()
            .set_vram_upload_cursor((offs * 2) as u16);
        self.display_update()
            .dungeon_map_build_floor_list_boxes(t5 as u8, t7_org);
        let offset = self.game_state.display.vram_upload_cursor_usize();
        self.display_update()
            .terminate_vram_upload_buffer_at(offset);
        self.increment_dungeon_map_init_state();
        self.request_background_stripes(BackgroundStripes::UploadBuffer);
    }

    /// ROM: `Module0E_03_01_03_DrawRooms`
    pub(in crate::zelda_rtl) fn module0e_03_01_03_draw_rooms(&mut self) {
        self.clear_dungeon_map_floor_scroll_step();
        self.clear_dungeon_map_idx();
        let dung = usize::from(self.game_state.inventory.save_progress.palace_index_x2() >> 1)
            .min(DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON.len() - 1);
        let t =
            (-(i16::from((DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON[dung] & 0x0f) as u8)) as u16) as u8;
        if self.game_state.dungeon.stair_movement.current_floor_word() != u16::from(t) {
            let dung_cur_floor = u16::from(self.game_state.dungeon.stair_movement.current_floor());
            self.set_dungeon_map_current_floor(dung_cur_floor);
        } else {
            let dung_cur_floor = self
                .game_state
                .dungeon
                .stair_movement
                .current_floor_word()
                .wrapping_add(1);
            let dungmap_idx = self
                .game_state
                .dungeon_map_display
                .dungmap_idx()
                .wrapping_add(2);
            self.set_dungeon_map_current_floor(dung_cur_floor);
            self.set_dungeon_map_idx(dungmap_idx);
        }
        self.dungeon_map_draw_floor_numbers_by_room(0, !0x1000);
        self.messaging_update()
            .dungeon_map_draw_border_for_rooms(0, !0x1000);
        self.dungeon_map_draw_dungeon_layout(0);
        self.decrement_dungeon_map_current_floor_byte();
        self.dungeon_map_draw_floor_numbers_by_room(0x0300, !0x1000);
        self.messaging_update()
            .dungeon_map_draw_border_for_rooms(0x0300, !0x1000);
        self.dungeon_map_draw_dungeon_layout(0x0300);

        let dungmap_cur_floor = self
            .game_state
            .dungeon_map_display
            .dungmap_cur_floor()
            .wrapping_add(1);
        self.set_dungeon_map_current_floor(dungmap_cur_floor);
        self.clear_dungeon_map_scroll_state();
        self.request_graphics_upload(GraphicsUpload::Bg2Left);
        self.set_nmi_load_target_page(0x22);
        self.increment_dungeon_map_init_state();
    }

    /// ROM: `DungeonMap_DrawFloorNumbersByRoom`
    pub(in crate::zelda_rtl) fn dungeon_map_draw_floor_numbers_by_room(&mut self, pd: u16, r8: u16) {
        let mut p = 0x00deu16;
        loop {
            let t = (((p.wrapping_add(pd)) & 0x0fff) >> 1) as usize;
            self.messaging_update()
                .set_messaging_render_buffer_word(t, 0x0f00);
            self.messaging_update()
                .set_messaging_render_buffer_word(t + 1, 0x0f00);
            p = p.wrapping_add(0x40);
            if p == 0x039e {
                break;
            }
        }
        let t = (((0x035eu16.wrapping_add(pd)) & 0x0fff) >> 1) as usize;

        let floor = self.game_state.dungeon_map_display.dungmap_cur_floor();
        let (q1, q2) = if (floor & 0x80) != 0 {
            (
                0x1f1c,
                DUNGEON_MAP_FLOOR_NUMBER_TILES[usize::from((!(floor as u8)) & 0x07)],
            )
        } else {
            (
                DUNGEON_MAP_FLOOR_NUMBER_TILES[usize::from(floor & 0x0f)],
                0x1f1d,
            )
        };

        self.messaging_update()
            .set_messaging_render_buffer_word(t, q1 & r8);
        self.messaging_update()
            .set_messaging_render_buffer_word(t + 1, q2 & r8);
    }

    /// ROM: `DungeonMap_DrawDungeonLayout`
    pub(in crate::zelda_rtl) fn dungeon_map_draw_dungeon_layout(&mut self, pd: i32) {
        for i in 0..5 {
            let arg_x = ((292 + 128 * i + pd) & 0x0fff) >> 1;
            self.dungeon_map_draw_single_row_of_rooms(i, arg_x);
        }
    }

    /// ROM: `DungeonMap_DrawSingleRowOfRooms`
    pub(in crate::zelda_rtl) fn dungeon_map_draw_single_row_of_rooms(&mut self, i: i32, mut arg_x: i32) {
        let dung = usize::from(self.game_state.inventory.save_progress.palace_index_x2() >> 1)
            .min(DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON.len() - 1);
        let t5 = DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON[dung];
        let dungmask = DUNG_MAP_UPPER_BITMASKS[dung & 0x0f];
        let curp = self.get_dungmap_floor_layout();
        let has_map = self
            .game_state
            .inventory
            .player_resources
            .has_dungeon_map_mask(dungmask);

        for j in 0..5 {
            let mut r14 = self
                .game_state
                .dungeon_map_display
                .dungmap_cur_floor_byte()
                .wrapping_add((t5 & 0x0f) as u8);
            let room_index = usize::from(r14) * 25 + (i as usize) * 5 + j as usize;
            let v = curp.get(room_index).copied().unwrap_or(0x0f);
            let yv = if v == 0x0f {
                0x51
            } else {
                r14 = (self.saved_room_flags(usize::from(v)) & 0x0f) as u8;
                let mut k = 0usize;
                let mut count = 0usize;
                while k < curp.len() && curp[k] != v {
                    count += usize::from(curp[k] != 0x0f);
                    k += 1;
                }
                self.get_other_dungmap_info(count)
            };

            let base = usize::from(yv) * 4;
            let av0 =
                self.dungeon_map_room_tile(DUNGEON_MAP_ROOM_QUADRANT_TILES[base], r14, 8, has_map);
            let av1 = self.dungeon_map_room_tile(
                DUNGEON_MAP_ROOM_QUADRANT_TILES[base + 1],
                r14,
                4,
                has_map,
            );
            let av2 = self.dungeon_map_room_tile(
                DUNGEON_MAP_ROOM_QUADRANT_TILES[base + 2],
                r14,
                2,
                has_map,
            );
            let av3 = self.dungeon_map_room_tile(
                DUNGEON_MAP_ROOM_QUADRANT_TILES[base + 3],
                r14,
                1,
                has_map,
            );
            let idx = arg_x as usize;
            self.messaging_update()
                .set_messaging_render_buffer_word(idx, av0);
            self.messaging_update()
                .set_messaging_render_buffer_word(idx + 1, av1);
            self.messaging_update()
                .set_messaging_render_buffer_word(idx + 32, av2);
            self.messaging_update()
                .set_messaging_render_buffer_word(idx + 33, av3);
            arg_x += 2;
        }
    }

    pub(super) fn dungeon_map_room_tile(&self, mut r12: u16, r14: u8, bit: u8, has_map: bool) -> u16 {
        let r12_org = r12;
        if r12 != 0x0b00 && (r14 & bit) == 0 {
            if (r12 & 0x1000) == 0 {
                r12 = 0x0400;
            } else if has_map {
                return (r12 & !0x1c00) | 0x0c00;
            } else {
                r12 = 0;
            }
        } else {
            r12 = 0;
        }

        if has_map || (r14 & bit) != 0 {
            r12.wrapping_add(r12_org)
        } else {
            0x0b00
        }
    }

    /// ROM: `DungeonMap_DrawRoomMarkers`
    pub(in crate::zelda_rtl) fn dungeon_map_draw_room_markers(&mut self) {
        let dung = usize::from(self.game_state.inventory.save_progress.palace_index_x2() >> 1)
            .min(DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON.len() - 1);
        let t5 = (DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON[dung] & 0x0f) as u8;
        let floor1 = t5.wrapping_add(self.game_state.dungeon.stair_movement.current_floor());

        let mut room = self.game_state.world.location.dungeon_room();
        for i in 0..3 {
            if room == DUNGEON_MAP_ROOM_REMAP_FROM[i] {
                room = DUNGEON_MAP_ROOM_REMAP_TO[i];
            }
        }

        let roomp = self.get_dungmap_floor_layout();
        let mut xcoord = 0u8;
        let mut ycoord = 0u8;
        let base = usize::from(floor1) * 25;
        for i in 0..25 {
            if roomp.get(base + i).copied().unwrap_or(0x0f) == room as u8 {
                break;
            }
            if xcoord < 64 {
                xcoord = xcoord.wrapping_add(16);
            } else {
                xcoord = 0;
                ycoord = ycoord.wrapping_add(16);
            }
        }

        let marker_x = u16::from(xcoord)
            .wrapping_add(0x90)
            .wrapping_add((self.game_state.player.follower_link.x() & 0x01e0) >> 5);
        self.set_dungeon_map_player_marker_x(marker_x);
        self.set_dungeon_map_location_marker_base_y(ycoord);

        let idx = usize::from((self.game_state.dungeon_map_display.dungmap_idx() >> 1) & 1);
        let marker_y = u16::from(ycoord)
            .wrapping_add(DUNGEON_MAP_MARKER_Y_BASES[idx])
            .wrapping_add((self.game_state.player.follower_link.y() & 0x01e0) >> 5);
        self.set_dungeon_map_player_marker_y(marker_y);

        let floor2 = t5.wrapping_add(DUNGEON_MAP_BOSS_FLOOR_OFFSETS[dung] as u8);
        let marker_base = usize::from(floor2) * 25;
        self.reset_dungeon_map_marker_offsets();

        let lookfor = DUNGEON_MAP_BOSS_ROOM_BY_DUNGEON[dung];
        for j in (0..25).rev() {
            let value = roomp.get(marker_base + j).copied().unwrap_or(0x0f);
            if value != 0x0f && value == lookfor {
                break;
            }
            let marker_x_offset = self.shift_dungeon_map_marker_x_left();
            if (marker_x_offset as i16) < 0 {
                self.reset_dungeon_map_marker_x_and_shift_marker_y_low_up();
            }
        }

        let floor3 = (self.game_state.dungeon_map_display.dungmap_cur_floor_byte() as i8)
            .wrapping_sub(DUNGEON_MAP_BOSS_FLOOR_OFFSETS[dung] as i8);
        let marker_y_offset = self
            .game_state
            .dungeon_map_display
            .marker_y_offset()
            .wrapping_add_signed(i16::from(floor3) * 0x60)
            .wrapping_add(DUNGEON_MAP_MARKER_Y_BASES[0]);
        self.set_dungeon_map_marker_y_offset(marker_y_offset);
        self.overworld_mut().map_ui.increment_map_state();
        self.set_screen_brightness(0);
        self.clear_dungeon_map_init_state();
    }

    /// ROM: `DungeonMap_HandleInputAndSprites`
    pub(in crate::zelda_rtl) fn dungeon_map_handle_input_and_sprites(&mut self) {
        self.dungeon_map_handle_input();
        self.dungeon_map_draw_sprites();
    }

    /// ROM: `DungeonMap_HandleInput`
    pub(in crate::zelda_rtl) fn dungeon_map_handle_input(&mut self) {
        if self.want_exit_dungeon_map() {
            let overworld_map_state = self.overworld().map_ui.map_state().wrapping_add(2);
            self.overworld_mut().map_ui.set_map_state(overworld_map_state);
            self.clear_dungeon_map_init_state();
        } else {
            self.dungeon_map_handle_movement_input();
        }
    }

    pub(super) fn want_exit_dungeon_map(&self) -> bool {
        if self
            .game_state
            .inventory
            .save_progress
            .hud_current_item_slot(1)
            != 0
        {
            self.game_state.player.follower_link.filtered_joypad_h() & 0x20 != 0
        } else {
            self.game_state.player.follower_link.filtered_joypad_l() & 0x40 != 0
        }
    }

    /// ROM: `DungeonMap_HandleMovementInput`
    pub(in crate::zelda_rtl) fn dungeon_map_handle_movement_input(&mut self) {
        self.dungeon_map_handle_floor_select();
        if self
            .game_state
            .dungeon_map_display
            .dungmap_floor_scroll_step()
            != 0
        {
            self.dungeon_map_scroll_floors();
        }
    }

    /// ROM: `DungeonMap_HandleFloorSelect`
    pub(in crate::zelda_rtl) fn dungeon_map_handle_floor_select(&mut self) {
        let t5 = DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON[usize::from(
            self.game_state.inventory.save_progress.palace_index_x2() >> 1,
        )
        .min(DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON.len() - 1)];
        let r2 = ((t5 >> 4) & 0x0f) as u8;
        let r3 = (t5 & 0x0f) as u8;
        if r2.wrapping_add(r3) < 3
            || self
                .game_state
                .dungeon_map_display
                .dungmap_floor_scroll_step()
                != 0
            || (self.game_state.player.follower_link.joypad1h_last() & 0x0c) == 0
        {
            return;
        }

        self.dungeon_map_mut().clear_current_floor_high();
        let mut scroll_draw_offset = self.game_state.dungeon_map_display.scroll_draw_offset();
        if (self.game_state.player.follower_link.joypad1h_last() & 8) != 0 {
            if u16::from(r2).wrapping_sub(1)
                == self.game_state.dungeon_map_display.dungmap_cur_floor()
            {
                return;
            }
            let floor = self
                .game_state
                .dungeon_map_display
                .dungmap_cur_floor()
                .wrapping_add(1);
            self.set_dungeon_map_current_floor(floor);
            scroll_draw_offset = scroll_draw_offset.wrapping_sub(0x300) & 0x0fff;
        } else {
            if (!r3).wrapping_add(2) == self.game_state.dungeon_map_display.dungmap_cur_floor_byte()
            {
                return;
            }
            let new_floor = self
                .game_state
                .dungeon_map_display
                .dungmap_cur_floor()
                .wrapping_sub(2);
            self.set_dungeon_map_current_floor(new_floor);
            scroll_draw_offset = scroll_draw_offset.wrapping_add(0x600) & 0x0fff;
        }

        self.dungeon_map_draw_floor_numbers_by_room(scroll_draw_offset, !0x1000);
        self.messaging_update()
            .dungeon_map_draw_border_for_rooms(scroll_draw_offset, !0x1000);
        self.dungeon_map_draw_dungeon_layout(scroll_draw_offset as i32);
        self.increment_dungeon_map_floor_scroll_step();
        let joypad_h = self.game_state.player.follower_link.joypad1h_last();
        self.set_dungeon_map_scroll_input(u16::from(joypad_h));
        let x = usize::from((joypad_h >> 3) & 1);
        let target = self
            .game_state
            .display
            .ppu_scroll_copy
            .bg2_v_copy2()
            .wrapping_add_signed(DUNGEON_MAP_FLOOR_SCROLL_TARGET_DELTAS[x]);
        self.set_dungeon_map_scroll_target_y(target);
        if x == 0 {
            scroll_draw_offset = scroll_draw_offset.wrapping_sub(0x300) & 0x0fff;
            let floor = self
                .game_state
                .dungeon_map_display
                .dungmap_cur_floor()
                .wrapping_add(1);
            self.set_dungeon_map_current_floor(floor);
        }
        self.set_dungeon_map_scroll_draw_offset(scroll_draw_offset);
        self.request_graphics_upload(GraphicsUpload::Bg2Left);
    }

    /// ROM: `DungeonMap_ScrollFloors`
    pub(in crate::zelda_rtl) fn dungeon_map_scroll_floors(&mut self) {
        let x = self
            .game_state
            .dungeon_map_display
            .scroll_input_direction_index();
        let marker_y = self
            .game_state
            .dungeon_map_display
            .dungmap_player_marker_y()
            .wrapping_add_signed(i16::from(DUNGEON_MAP_SCROLL_MARKER_Y_DELTAS[x]));
        self.set_dungeon_map_player_marker_y(marker_y);
        self.add_dungeon_map_marker_y_offset_signed(i16::from(
            DUNGEON_MAP_SCROLL_MARKER_Y_DELTAS[x],
        ));
        let bg2 = self
            .game_state
            .display
            .ppu_scroll_copy
            .bg2_v_copy2()
            .wrapping_add_signed(i16::from(DUNGEON_MAP_SCROLL_BG_Y_DELTAS[x]));
        self.ppu_scroll_mut().set_bg2_v_copy2(bg2);
        if bg2
            == self
                .game_state
                .dungeon_map_display
                .dungmap_scroll_target_y()
        {
            self.clear_dungeon_map_floor_scroll_step();
        }
    }

    /// ROM: `DungeonMap_DrawSprites`
    pub(in crate::zelda_rtl) fn dungeon_map_draw_sprites(&mut self) {
        let dung = usize::from(self.game_state.inventory.save_progress.palace_index_x2() >> 1)
            .min(DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON.len() - 1);
        let r2 = (DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON[dung] & 0x0f) as u8;
        let floor = r2.wrapping_add(self.game_state.dungeon.stair_movement.current_floor());

        let mut spr_pos = 0usize;
        let mut r14 = 0u16;
        self.dungeon_map_draw_link_pointing(spr_pos, r2, floor);
        spr_pos += 1;
        loop {
            spr_pos = self.dungeon_map_draw_location_marker(spr_pos, r14);
            r14 = r14.wrapping_add(1);
            if spr_pos == 9 {
                break;
            }
        }
        spr_pos = self.dungeon_map_draw_blinking_indicator(spr_pos);
        spr_pos = self.dungeon_map_draw_boss_icon(spr_pos);
        let _ = self.dungeon_map_draw_floor_number_objects(spr_pos);
        self.dungeon_map_draw_floor_blinker();
    }

    /// ROM: `DungeonMap_DrawLinkPointing`
    pub(in crate::zelda_rtl) fn dungeon_map_draw_link_pointing(&mut self, spr_pos: usize, r2: u8, mut r3: u8) {
        let dung = usize::from(self.game_state.inventory.save_progress.palace_index_x2() >> 1)
            .min(DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON.len() - 1);
        let t5 = DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON[dung] as u8;
        if 4i8.wrapping_sub(r2 as i8) >= 0 {
            r3 = r3.wrapping_add(4u8.wrapping_sub(r2));
            let a = ((t5 >> 4) as i8).wrapping_sub(4);
            if a >= 0 {
                r3 = r3.wrapping_sub(a as u8);
            }
        }
        let y = DUNGEON_MAP_FLOOR_Y_POSITIONS[usize::from(r3)].wrapping_sub(4);
        let flags = if self.palette_swap_enabled() {
            0x30
        } else {
            0x3e
        };
        self.oam_update()
            .set_oam_plain(spr_pos, 0x19, y, 0, flags, 2);
    }

    /// ROM: `DungeonMap_DrawBlinkingIndicator`
    pub(in crate::zelda_rtl) fn dungeon_map_draw_blinking_indicator(&mut self, spr_pos: usize) -> usize {
        let marker_y = self
            .game_state
            .dungeon_map_display
            .dungmap_player_marker_y();
        let y = if marker_y < 256 { marker_y as u8 } else { 0xf0 }.wrapping_sub(3);
        let screen_x = self
            .game_state
            .dungeon_map_display
            .dungmap_player_marker_x_byte()
            .wrapping_sub(3);
        let tile_flags = DUNGEON_MAP_PLAYER_MARKER_OAM_FLAGS
            [usize::from((self.game_state.frame.frame_counter >> 2) & 3)];
        self.oam_update()
            .set_oam_plain(spr_pos, screen_x, y, 0x34, tile_flags, 0);
        spr_pos + 1
    }

    /// ROM: `DungeonMap_DrawLocationMarker`
    pub(in crate::zelda_rtl) fn dungeon_map_draw_location_marker(&mut self, mut spr_pos: usize, r14: u16) -> usize {
        for i in (0..4).rev() {
            let r15 = self
                .game_state
                .dungeon_map_display
                .location_marker_base_y()
                .wrapping_add(DUNGEON_MAP_MARKER_Y_BASES[usize::from(r14)] as u8);
            let mut fr = (self.game_state.frame.frame_counter >> 2) & 1;
            let marker_y = self
                .game_state
                .dungeon_map_display
                .dungmap_player_marker_y();
            if ((marker_y.wrapping_add(1)) & 0x00f0) == u16::from(r15.wrapping_add(1))
                && marker_y < 256
            {
                fr = fr.wrapping_add(2);
            }
            let x = (self
                .game_state
                .dungeon_map_display
                .dungmap_player_marker_x()
                & 0x00f0)
                .wrapping_add_signed(i16::from(DUNGEON_MAP_LOCATION_MARKER_X_OFFSETS[i]))
                as u8;
            let y = u16::from(r15)
                .wrapping_add_signed(i16::from(DUNGEON_MAP_LOCATION_MARKER_Y_OFFSETS[i]))
                as u8;
            self.oam_update().set_oam_plain(
                spr_pos,
                x,
                y,
                0,
                DUNGEON_MAP_LOCATION_MARKER_CHARS[usize::from(fr)]
                    | DUNGEON_MAP_LOCATION_MARKER_OAM_FLAGS[i],
                2,
            );
            spr_pos += 1;
        }
        spr_pos
    }

    /// ROM: `DungeonMap_DrawFloorNumberObjects`
    pub(in crate::zelda_rtl) fn dungeon_map_draw_floor_number_objects(&mut self, spr_pos: usize) -> usize {
        let t5 = DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON[usize::from(
            self.game_state.inventory.save_progress.palace_index_x2() >> 1,
        )
        .min(DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON.len() - 1)];
        let mut r2 = ((t5 >> 4) & 0x0f) as u8;
        let mut r3 = (t5 & 0x0f) as u8;
        let mut yv = 7u8;
        if r2.wrapping_add(r3) != 8 && r2 < 4 {
            yv = 6;
            let mut i = 3u8;
            while i != 0 && i != r2 {
                yv = yv.wrapping_sub(1);
                i = i.wrapping_sub(1);
            }
            if r3 >= 5 {
                let mut i = 5u8;
                while i != r3 && r3 != 8 {
                    yv = yv.wrapping_add(1);
                    i = i.wrapping_add(1);
                }
            }
        }

        let mut r4 = DUNGEON_MAP_FLOOR_Y_POSITIONS[usize::from(yv)].wrapping_add(1);
        r2 = r2.wrapping_sub(1);
        r3 = 0u8.wrapping_sub(r3);
        let mut pos = spr_pos;
        loop {
            let left = if (r2 as i8) < 0 {
                0x1c
            } else {
                DUNGEON_MAP_FLOOR_DIGIT_CHARS[usize::from(r2)]
            };
            let right = if (r2 as i8) < 0 {
                DUNGEON_MAP_FLOOR_DIGIT_CHARS[usize::from(r2 ^ 0xff)]
            } else {
                0x1d
            };
            self.oam_update()
                .set_oam_plain(pos, 0x30, r4, left, 0x3d, 0);
            self.oam_update()
                .set_oam_plain(pos + 1, 0x38, r4, right, 0x3d, 0);
            r4 = r4.wrapping_add(16);
            let done = r2 == r3;
            pos += 2;
            r2 = r2.wrapping_sub(1);
            if done {
                break;
            }
        }
        pos
    }

    /// ROM: `DungeonMap_DrawFloorBlinker`
    pub(in crate::zelda_rtl) fn dungeon_map_draw_floor_blinker(&mut self) {
        let mut floor = self.game_state.dungeon_map_display.dungmap_cur_floor_byte();
        let t5 = DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON[usize::from(
            self.game_state.inventory.save_progress.palace_index_x2() >> 1,
        )
        .min(DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON.len() - 1)] as u8;
        let mut flag = u8::from(((t5 >> 4) & 0x0f).wrapping_add(t5 & 0x0f) != 1);
        floor = floor.wrapping_sub(flag);
        let mut r0;
        let mut i = flag;
        loop {
            r0 = floor.wrapping_add(t5 & 0x0f);
            let a = 4i8.wrapping_sub((t5 & 0x0f) as i8);
            if a >= 0 {
                r0 = r0.wrapping_add(a as u8);
                let a = ((t5 >> 4) as i8).wrapping_sub(4);
                if a >= 0 {
                    r0 = r0.wrapping_sub(a as u8);
                }
            }
            floor = floor.wrapping_add(1);
            if i == 0 {
                break;
            }
            i = i.wrapping_sub(1);
        }
        if (self.game_state.frame.frame_counter & 0x10) == 0 {
            return;
        }
        let y = DUNGEON_MAP_FLOOR_Y_POSITIONS[usize::from(r0)].wrapping_sub(4);
        loop {
            let mut x = 40u8;
            let mut spr_pos =
                0x40 + usize::from(DUNGEON_MAP_FLOOR_BLINKER_SPRITE_OFFSETS[usize::from(flag)]);
            for i in (0..4).rev() {
                let t = 0x3d | if i != 0 { 0 } else { 0x40 };
                self.oam_update().set_oam_plain(
                    spr_pos,
                    x,
                    y.wrapping_add(flag.wrapping_mul(16)),
                    DUNGEON_MAP_FLOOR_BLINKER_CHARS[i],
                    t,
                    0,
                );
                self.oam_update().set_oam_plain(
                    spr_pos + 4,
                    x,
                    y.wrapping_add(flag.wrapping_mul(16)).wrapping_add(8),
                    DUNGEON_MAP_FLOOR_BLINKER_CHARS[i],
                    t | 0x80,
                    0,
                );
                x = x.wrapping_add(8);
                spr_pos += 1;
            }
            if flag == 0 {
                break;
            }
            flag = flag.wrapping_sub(1);
        }
    }

    /// ROM: `DungeonMap_DrawBossIcon`
    pub(in crate::zelda_rtl) fn dungeon_map_draw_boss_icon(&mut self, spr_pos: usize) -> usize {
        let dung = usize::from(self.game_state.inventory.save_progress.palace_index_x2() >> 1)
            .min(DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON.len() - 1);
        if (self.saved_room_flags(usize::from(DUNGEON_MAP_BOSS_ROOM_BY_DUNGEON[dung])) & 0x0800)
            != 0
            || !self
                .game_state
                .inventory
                .player_resources
                .has_compass_mask(DUNG_MAP_UPPER_BITMASKS[dung & 0x0f])
            || DUNGEON_MAP_BOSS_FLOOR_OFFSETS[dung] < 0
        {
            return spr_pos;
        }
        let spr_pos = self.dungeon_map_draw_boss_icon_by_floor(spr_pos);
        if (self.game_state.frame.frame_counter & 0x0f) >= 10 {
            return spr_pos;
        }
        let xy = DUNGEON_MAP_BOSS_ICON_XY_BY_DUNGEON[dung];
        let x = (xy >> 8)
            .wrapping_add(self.game_state.dungeon_map_display.marker_x_offset())
            .wrapping_add(0x90) as u8;
        let marker_y_offset = self.game_state.dungeon_map_display.marker_y_offset();
        let y = if marker_y_offset < 256 {
            xy.wrapping_add(marker_y_offset) as u8
        } else {
            0xf0
        };
        self.oam_update()
            .set_oam_plain(spr_pos, x, y, 0x31, 0x33, 0);
        spr_pos + 1
    }

    /// ROM: `DungeonMap_DrawBossIconByFloor`
    pub(in crate::zelda_rtl) fn dungeon_map_draw_boss_icon_by_floor(&mut self, spr_pos: usize) -> usize {
        let dung = usize::from(self.game_state.inventory.save_progress.palace_index_x2() >> 1)
            .min(DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON.len() - 1);
        let t5 = DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON[dung] as u8;
        let r2 = t5 & 0x0f;
        let mut r3 = r2.wrapping_add(DUNGEON_MAP_BOSS_FLOOR_OFFSETS[dung] as u8);
        if 4i8.wrapping_sub(r2 as i8) >= 0 {
            r3 = r3.wrapping_add(4u8.wrapping_sub(r2));
            let a = ((t5 >> 4) as i8).wrapping_sub(4);
            if a >= 0 {
                r3 = r3.wrapping_sub(a as u8);
            }
        }
        if (self.game_state.frame.frame_counter & 0x0f) >= 10 {
            return spr_pos;
        }
        self.oam_update().set_oam_plain(
            spr_pos,
            0x4c,
            DUNGEON_MAP_FLOOR_Y_POSITIONS[usize::from(r3)],
            0x31,
            0x33,
            0,
        );
        spr_pos + 1
    }

    /// ROM: `DungeonMap_RecoverGFX`
    pub(in crate::zelda_rtl) fn dungeon_map_recover_gfx(&mut self) {
        let hdmaen_bak = self.game_state.display.hdma_enable_mask;
        self.clear_hdma_enable_mask();
        self.erase_tile_maps_normal();

        let main_screen_layers = self.game_state.display.ppu_scroll_copy.mapbak_tm();
        let sub_screen_layers = self.game_state.display.ppu_scroll_copy.mapbak_ts();
        self.set_main_screen_layers(main_screen_layers);
        self.display_update()
            .set_sub_screen_layers(sub_screen_layers);
        let main_tile_theme = self
            .game_state
            .display
            .ppu_scroll_copy
            .mapbak_main_tile_theme_index();
        self.game_state.world.palette_theme
            .set_main_tile_theme_index(main_tile_theme);
        let graphics_index = self
            .game_state
            .display
            .ppu_scroll_copy
            .mapbak_sprite_graphics_index();
        self.sprite_system_mut().set_graphics_index(graphics_index);
        let aux_tile_theme = self
            .game_state
            .display
            .ppu_scroll_copy
            .mapbak_aux_tile_theme_index();
        self.game_state.world.palette_theme
            .set_aux_tile_theme_index(aux_tile_theme);

        self.initialize_tilesets();
        self.clear_overworld_aux_or_main_offset();
        self.set_hud_palette(0);
        self.hud_rebuild();

        self.overworld_mut().transition.clear_screen_transition();
        self.game_state.dungeon.room_load.clear_quadrant_upload_index();
        for _ in 0..4 {
            self.water_flood_build_one_quadrant_for_vram();
            self.upload_tilemap_now();
            self.dungeon_prepare_next_room_quadrant_upload();
            self.upload_tilemap_now();
        }
        assert_eq!(self.game_state.dungeon.room_load.quadrant_upload_index(), 0x10);

        self.clear_pending_graphics_upload();
        self.frame_mut().set_subsubmodule(0);
        self.set_hdma_enable_mask(hdmaen_bak);
        let mapbak_palette = self
            .game_state
            .display
            .palette_buffer
            .overworld_palette_backup()
            .to_vec();
        self.display_update().copy_main_full_from_tagged(
            &mapbak_palette,
            crate::game_state::PaletteSliceSource::MirrorBank(zelda3_palette::Bank::Backup),
        );
        let fixed_color_plusminus = self.game_state.dungeon.room_effects.fixed_color_plusminus();
        self.or_fixed_color_red(fixed_color_plusminus);
        self.or_fixed_color_green(fixed_color_plusminus);
        self.or_fixed_color_blue(fixed_color_plusminus);

        self.signals_mut().set_sound_effect_2(16);
        self.signals_mut().set_music_control(0xf3);
        self.recover_peg_gfx_from_mapping();
        self.signals_mut().increment_cgram_update_flag();
        self.overworld_mut().map_ui.increment_map_state();
        self.set_screen_brightness(0);
        self.clear_core_update_disable_flag();
    }

    pub(in crate::zelda_rtl) fn toggle_star_tiles_and_advance(&mut self) {
        self.reset_star_tile_graphics();
        self.overworld_mut().map_ui.increment_map_state();
    }

    /// ROM: `DungMap_4`
    pub(in crate::zelda_rtl) fn dung_map_4(&mut self) {
        let scroll_target = self
            .game_state
            .dungeon_map_display
            .dungmap_scroll_target_y();
        let y = self
            .game_state
            .display
            .ppu_scroll_copy
            .bg2_v_copy2()
            .wrapping_add(scroll_target);
        self.ppu_scroll_mut().set_bg2_v_copy2(y);
        let marker_y = self
            .game_state
            .dungeon_map_display
            .dungmap_player_marker_y()
            .wrapping_sub(scroll_target);
        self.set_dungeon_map_player_marker_y(marker_y);
        let new_row = self.decrement_bottle_menu_row();
        if new_row == 0 {
            let overworld_map_state = self.overworld().map_ui.map_state().wrapping_sub(1);
            self.overworld_mut().map_ui.set_map_state(overworld_map_state);
        }
    }

    /// ROM: `DungMap_LightenUpMap`
    pub(in crate::zelda_rtl) fn dung_map_lighten_up_map(&mut self) {
        self.increment_screen_brightness();
        if self.game_state.display.screen_brightness == 0x0f {
            self.overworld_mut().map_ui.increment_map_state();
        }
    }

    /// ROM: `DungMap_Backup`
    pub(in crate::zelda_rtl) fn dung_map_backup(&mut self) {
        self.decrement_screen_brightness();
        if self.game_state.display.screen_brightness != 0 {
            return;
        }
        self.display_update().set_mosaic_copy(3);
        let hdmaen = self.game_state.display.hdma_enable_mask;
        self.ppu_scroll_mut().set_mapbak_hdmaen(hdmaen);
        self.enable_force_blank();
        self.overworld_mut().map_ui.increment_map_state();
        self.clear_dungeon_map_init_state();
        self.display_update().set_fixed_color_red(0x20);
        self.display_update().set_fixed_color_green(0x40);
        self.display_update().set_fixed_color_blue(0x80);
        self.follower_link_state_mut()
            .set_link_dma_graphics_index_word(0x0250);
        let palette = self
            .game_state
            .display
            .palette_buffer
            .main_full_slice()
            .to_vec();
        self.display_update().backup_overworld_palette_from_tagged(
            &palette,
            crate::game_state::PaletteSliceSource::MirrorBank(zelda3_palette::Bank::Main),
        );
        let bg1_x_offset = self.game_state.world.scroll.bg1_x_offset();
        let bg1_y_offset = self.game_state.world.scroll.bg1_y_offset();
        self.ppu_scroll_mut().set_mapbak_bg1_x_offset(bg1_x_offset);
        self.ppu_scroll_mut().set_mapbak_bg1_y_offset(bg1_y_offset);
        self.scroll_mut().set_bg1_offsets(0, 0);
        let bg1hofs = self.game_state.display.ppu_scroll_copy.bg1_h_copy2();
        let bg2hofs = self.game_state.display.ppu_scroll_copy.bg2_h_copy2();
        let bg1vofs = self.game_state.display.ppu_scroll_copy.bg1_v_copy2();
        let bg2vofs = self.game_state.display.ppu_scroll_copy.bg2_v_copy2();
        self.ppu_scroll_mut().set_map_backup_scrolls(bg1hofs, bg2hofs, bg1vofs, bg2vofs);
        self.ppu_scroll_mut().set_bg1_live(0, 0);
        self.ppu_scroll_mut().set_bg2_live(0, 0);
        self.ppu_scroll_mut().set_bg3_live(0, 0);
        let cgwsel = self
            .game_state
            .display
            .palette_filter
            .color_window_and_math_word();
        self.ppu_scroll_mut().set_mapbak_cgwsel_word(cgwsel);
        self.set_color_window_selection(0x02);
        self.set_color_math_control(0x20);
        self.messaging_update()
            .fill_messaging_render_buffer_word_range(0, 2048, 0x0300);
        self.signals_mut().set_sound_effect_2(16);
        self.signals_mut().set_music_control(0xf2);
    }

    /// ROM: `DungMap_FadeMapToBlack`
    pub(in crate::zelda_rtl) fn dung_map_fade_map_to_black(&mut self) {
        self.decrement_screen_brightness();
        if self.game_state.display.screen_brightness != 0 {
            return;
        }
        self.enable_force_blank();
        self.overworld_mut().map_ui.increment_map_state();
        let cgwsel = self.game_state.display.ppu_scroll_copy.mapbak_cgwsel_word();
        let bg1hofs = self
            .game_state
            .display
            .ppu_scroll_copy
            .map_backup_bg1_h_copy2();
        let bg2hofs = self
            .game_state
            .display
            .ppu_scroll_copy
            .map_backup_bg2_h_copy2();
        let bg1vofs = self
            .game_state
            .display
            .ppu_scroll_copy
            .map_backup_bg1_v_copy2();
        let bg2vofs = self
            .game_state
            .display
            .ppu_scroll_copy
            .map_backup_bg2_v_copy2();
        self.set_color_window_and_math_word(cgwsel);
        self.ppu_scroll_mut().set_bg1_h_copy2(bg1hofs);
        self.ppu_scroll_mut().set_bg2_h_copy2(bg2hofs);
        self.ppu_scroll_mut().set_bg1_v_copy2(bg1vofs);
        self.ppu_scroll_mut().set_bg2_v_copy2(bg2vofs);
        self.ppu_scroll_mut().set_bg3_v_copy2(0);
        self.ppu_scroll_mut().set_bg3_h_copy2(0);
        let bg1_x_offset = self
            .game_state
            .display
            .ppu_scroll_copy
            .mapbak_bg1_x_offset();
        let bg1_y_offset = self
            .game_state
            .display
            .ppu_scroll_copy
            .mapbak_bg1_y_offset();
        self.scroll_mut().set_bg1_offsets(bg1_x_offset, bg1_y_offset);
        self.signals_mut().increment_cgram_update_flag();
    }

    /// ROM: `DungMap_RestoreOld`
    pub(in crate::zelda_rtl) fn dung_map_restore_old(&mut self) {
        self.orient_lamp_light_cone();
        self.increment_screen_brightness();
        if self.game_state.display.screen_brightness != 0x0f {
            return;
        }
        let saved_module = self.game_state.frame.saved_module_for_menu;
        self.frame_mut().enter_module(saved_module, 0);
        self.overworld_mut().map_ui.set_map_state(0);
        self.frame_mut().set_subsubmodule(0);
        self.set_screen_brightness(0x0f);
        let hdma_enable_mask = self.game_state.display.ppu_scroll_copy.mapbak_hdmaen();
        self.set_hdma_enable_mask(hdma_enable_mask);
    }

    /// ROM: `Death_InitializeGameOverLetters`
    pub(in crate::zelda_rtl) fn death_initialize_game_over_letters(&mut self) {
        self.game_state.minigame.set_flag_boomerang_in_place(0);
        for i in 0..8 {
            self.ancilla_mut(i).set_x(0xb0);
        }
        self.ancilla_mut(0).set_ancilla_type(1);
        self.messaging_state_mut().set_game_over_letter_cursor(6);
    }

    pub(in crate::zelda_rtl) fn copy_save_to_wram(&mut self) {
        let k = 0x0f;
        self.overworld_mut().bird_travel_destinations.clear_destination(k);
        self.overworld_mut().map_ui.clear_bird_travel_stop_status(k);

        let save_offset = self.game_state.save_load_transfer.source_offset_usize();
        if save_offset + 0x500 <= self.sram.len() {
            let save = self.sram[save_offset..save_offset + 0x500].to_vec();
            self.replace_live_save(&save);
        }

        self.set_bg_tile_animation_countdown(7);
        self.follower_link_state_mut()
            .reset_link_dma_animation_cycle(7);
        self.set_message_dma_destination_address(0x6040);
        self.set_message_dma_tile_base(0x4841);
        self.set_message_dma_tile_limit(0x007f);
        self.set_message_dma_tile_sentinel(0xffff);
        if self
            .game_state
            .enhanced_features
            .has(SAVE_LOAD_MISC_BUG_FIXES_FLAG)
        {
            self.clear_mosaic_level();
        }

        self.game_state.inventory.save_progress.request_post_message_refresh();
        self.frame_mut().enter_module(5, 0);
        self.region_mut().set_which_entrance(0);
        self.clear_core_update_disable_flag();
        self.set_hud_palette(0);
    }
}

impl crate::zelda_rtl::DisplayUpdate<'_> {
    /// ROM: `DungeonMap_BuildFloorListBoxes`
    pub(in crate::zelda_rtl) fn dungeon_map_build_floor_list_boxes(
        &mut self,
        t5: u8,
        mut r14: u16,
    ) {
        let n = usize::from((t5 & 0x0f).wrapping_add(t5 >> 4)).max(1);
        r14 = r14
            .wrapping_sub(0x40 - 2)
            .wrapping_add(u16::from(t5 & 0x0f) * 0x40);
        let mut offs = self.state.vram_upload_cursor_usize() >> 1;
        for _ in 0..n {
            self.write_vram_upload_buffer_word(offs * 2, r14.swap_bytes());
            offs += 1;
            self.write_vram_upload_buffer_word(offs * 2, 0x0700);
            offs += 1;
            for (x, &tile) in DUNGEON_MAP_FLOOR_LIST_BOX_TILES.iter().enumerate() {
                self.write_vram_upload_buffer_word(offs * 2, tile);
                offs += 1;
                if x == 3 {
                    r14 = r14.wrapping_add(0x20);
                    self.write_vram_upload_buffer_word(offs * 2, r14.swap_bytes());
                    offs += 1;
                    self.write_vram_upload_buffer_word(offs * 2, 0x0700);
                    offs += 1;
                }
            }
            r14 = r14.wrapping_sub(0x40 + 0x20);
        }
        self.set_vram_upload_cursor((offs * 2) as u16);
    }
}

impl crate::zelda_rtl::MessagingUpdate<'_> {
    /// ROM: `DungeonMap_DrawBorderForRooms`
    pub(in crate::zelda_rtl) fn dungeon_map_draw_border_for_rooms(&mut self, pd: u16, mask: u16) {
        for i in 0..4 {
            let idx = (((DUNGEON_MAP_ROOM_BORDER_CORNER_POSITIONS[i].wrapping_add(pd)) & 0x0fff)
                >> 1) as usize;
            self.set_messaging_render_buffer_word(
                idx,
                DUNGEON_MAP_ROOM_BORDER_CORNER_TILES[i] & mask,
            );
        }
        for i in 0..2 {
            let r4 = DUNGEON_MAP_ROOM_BORDER_HORIZONTAL_POSITIONS[i].wrapping_add(pd);
            for j in (0..20u16).step_by(2) {
                let idx = (((r4.wrapping_add(j)) & 0x0fff) >> 1) as usize;
                self.set_messaging_render_buffer_word(
                    idx,
                    DUNGEON_MAP_ROOM_BORDER_HORIZONTAL_TILES[i] & mask,
                );
            }
        }
        for i in 0..2 {
            let r4 = DUNGEON_MAP_ROOM_BORDER_VERTICAL_POSITIONS[i].wrapping_add(pd);
            for j in (0..0x280u16).step_by(0x40) {
                let idx = (((r4.wrapping_add(j)) & 0x0fff) >> 1) as usize;
                self.set_messaging_render_buffer_word(
                    idx,
                    DUNGEON_MAP_ROOM_BORDER_VERTICAL_TILES[i] & mask,
                );
            }
        }
    }
}
