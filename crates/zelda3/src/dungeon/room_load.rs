//! Room headers, floor and object loading, and tilemap uploads.

use super::*;

impl ZeldaState {

    #[cfg(test)]
    pub(crate) fn parity_probe_direct_entrance(&mut self, entrance_index: u16) -> u16 {
        self.set_which_entrance_word(entrance_index);
        self.dungeon_load_entrance();
        self.game_state.dungeon.room_tracking.room_index2_word()
    }

    #[cfg(test)]
    pub(crate) fn parity_probe_dungeon_room(&mut self, room: u16) -> u16 {
        self.set_indoor_flag(1);
        self.set_dungeon_room(room);
        self.game_state.dungeon.room_tracking.set_room_index2_word(room);
        self.game_state.dungeon.room_tracking.room_index2_word()
    }

    pub fn developer_prepare_synthetic_room(&mut self, room: u16) {
        self.set_indoor_flag(1);
        self.set_dungeon_room(room);
        self.game_state.dungeon.room_tracking.set_room_index2_word(room);
        self.frame_mut().enter_module(0x07, 0x00);
        self.frame_mut().set_subsubmodule(0x00);

        for slot in 0..16 {
            self.sprite_mut(slot).clear();
            self.sprite_mut(slot).set_sprite_type(0);
        }
        for slot in 0..crate::game_state::ANCILLA_SLOT_COUNT {
            self.ancilla_mut(slot).clear();
        }
        for slot in 0..8 {
            self.overlord_slot_view_mut(slot).set_overlord_type(0);
        }
        for slot in 0..0x1e {
            self.garnish_slot_view_mut(slot).set_garnish_type(0);
        }
        for slot in 0..16 {
            self.cached_sprite_slot_mut(slot).clear_state();
            self.cached_sprite_slot_mut(slot).set_type_byte(0);
        }
        self.sprite_system_mut().clear_alt_sprites_flag();

        self.messaging_state_mut().set_text_render_state(0);
        self.messaging_state_mut().set_text_incremental_state(0);
        self.messaging_state_mut().clear_module();
        self.game_state.messaging.dialogue_message_index.set_value(0);
        self.clear_shared_message_timer();
        self.messaging_state_mut().clear_message_or_sprite_state_cache();
        self.sync_native_game_state_from_ram();
    }

    /// Load + draw a dungeon entrance room from a fresh state and load its
    /// blockset CHR into VRAM, returning the blockset theme (`main_tile_theme_index`).
    pub fn parity_probe_dungeon_load_and_draw(&mut self, entrance: u16) -> u16 {
        self.dungeon_load_and_draw_entrance_room(entrance as u8);
        self.initialize_tilesets();
        u16::from(self.game_state.world.palette_theme.main_tile_theme_index())
    }

    /// Read a BG1 tilemap word (tile8 entry) from the loaded room.
    pub fn parity_probe_dungeon_bg1_map8_entry(&self, tile_index: usize) -> u16 {
        self.game_state.dungeon.room_tilemaps.bg1_tile(tile_index)
    }

    /// Read a BG2 (dungeon floor) tilemap word from the loaded room.
    pub fn parity_probe_dungeon_bg2_map8_entry(&self, tile_index: usize) -> u16 {
        self.game_state.dungeon.room_tilemaps.bg2_tile(tile_index)
    }

    pub fn developer_queue_music_track(&mut self, track: u8) {
        self.signals_mut().set_music_control(track);
        self.signals_mut().set_last_music_control(0);
    }

    /// ROM: `Dungeon_LoadAndDrawEntranceRoom`
    pub(in crate::zelda_rtl) fn dungeon_load_and_draw_entrance_room(&mut self, room: u8) {
        self.region_mut().set_which_entrance(room);
        self.dungeon_load_entrance();
        self.dungeon_torch_mut().clear_lit_torches();
        self.dungeon_torch_mut().clear_dungeon_dark_with_lantern();
        self.dungeon_load_and_draw_room();
        self.dungeon_reset_torch_background_and_player();
    }

    /// ROM: `Dungeon_LoadAndDrawRoom`
    pub(in crate::zelda_rtl) fn dungeon_load_and_draw_room(&mut self) {
        let hdma = self.game_state.display.hdma_enable_mask;
        self.clear_hdma_enable_mask();
        self.dungeon_load_room();
        self.overworld_mut().transition.clear_screen_transition();
        self.overworld_mut().map_ui.set_map_state(0);
        self.dungeon_upload_room_quadrants();
        self.set_hdma_enable_mask(hdma);
        self.clear_pending_graphics_upload();
        self.overworld_mut().map_ui.set_map_state(0);
        self.frame_mut().set_subsubmodule(0);
    }

    /// ROM: `Dungeon_LoadCustomTileAttr`
    pub(in crate::zelda_rtl) fn dungeon_load_custom_tile_attr(&mut self) {
        let offset = self.asset_u16(
            51,
            self.game_state.world.palette_theme.aux_tile_theme_index() as usize,
        ) as usize;
        let attrs = self.asset_raw(52).expect("missing dungeon tile attr asset");
        let custom_attrs = attrs[offset..offset + 0x80].to_vec();
        self.dungeon_room_parser_mut()
            .copy_custom_tile_attrs(&custom_attrs);
    }

    /// ROM: `Dungeon_LoadRoom`
    pub(super) fn dungeon_load_room(&mut self) {
        self.dungeon_load_header();
        self.dungeon_load_room_before_floors();
        self.room_draw_draw_floors_current_room();
        self.dungeon_room_tilemaps_mut()
            .copy_line_pointer_bytes(&DUNGEON_DRAW_OBJECT_OFFSETS_BG1);
        self.room_draw_draw_all_objects_current_room();

        self.dungeon_torch_mut().resync_from_ram();
        let room = self.game_state.world.location.dungeon_room();
        for offset in (0..0x018c).step_by(4) {
            if self
                .game_state
                .dungeon
                .movable_blocks
                .movable_block_room_for_offset(offset)
                == room
            {
                let tilemap = self
                    .game_state
                    .dungeon
                    .movable_blocks
                    .movable_block_tilemap_for_offset(offset);
                self.draw_objects_pushable_block(tilemap, offset as u16);
            }
        }

        let misc_objs = self.game_state.dungeon.object_tracking.misc_object_index();
        self.dungeon_torch_mut()
            .set_torch_index_range_start(misc_objs);
        self.dungeon_torch_mut().set_torch_index(misc_objs);

        let mut i = 0usize;
        loop {
            if self
                .game_state
                .dungeon
                .torch
                .torch_data_word_at_byte_offset(i)
                == room
            {
                i += 2;
                loop {
                    let t = self
                        .game_state
                        .dungeon
                        .torch
                        .torch_data_word_at_byte_offset(i);
                    i += 2;
                    self.draw_objects_lightable_torch(t, (i - 2) as u16);
                    if self
                        .game_state
                        .dungeon
                        .torch
                        .torch_data_word_at_byte_offset(i)
                        == 0xffff
                    {
                        break;
                    }
                }
                break;
            }
            i += 2;
            loop {
                let t = self
                    .game_state
                    .dungeon
                    .torch
                    .torch_data_word_at_byte_offset(i);
                i += 2;
                if t == 0xffff {
                    break;
                }
            }
            if i == 0x0120 {
                break;
            }
        }
        self.game_state.dungeon.room_load.set_load_ptr_offset(0x0120);
        if room == 0x51 {
            self.room_prioritize_throne_room_door_edge();
        }
    }

    pub(super) fn dungeon_load_room_before_floors(&mut self) {
        self.dungeon_load_room_reset_floor_velocity();
        self.dungeon_environment_mut()
            .clear_somaria_block_bg_check_flag();
        self.dungeon_environment_mut()
            .clear_somaria_block_switch_counter();
        self.game_state.dungeon.room_load
            .copy_header_collision_2_to_mirror();
        let primary_header_tag = self.game_state.dungeon.header.primary_header_tag();
        self.game_state.dungeon.room_load
            .set_header_collision_2_mirror_high(primary_header_tag);
        self.game_state.player.bg1_movement_accumulator.set_buffer(0x30);
        self.game_state.player.bg1_movement_accumulator.set_x_subpixel(0xff);
        for &offset in &[
            0x41a, 0x420, 0x422, 0x424, 0x436, 0x452, 0x453, 0x454, 0x456, 0x44e, 0x450, 0x0fc,
            0x45c, 0x438, 0x43a, 0x43c, 0x43e, 0x440, 0x442, 0x4ae, 0x444, 0x446, 0x448, 0x49a,
            0x49c, 0x49e, 0x47e, 0x480, 0x482, 0x484, 0x4a2, 0x4a4, 0x4a6, 0x4a8, 0x430, 0x432,
            0x42c, 0x42e, 0x478, 0x496, 0x498, 0x4b0, 0x460,
        ] {
            self.dungeon_room_parser_mut()
                .clear_room_parser_words(&[offset]);
        }
        self.water_hdma_window_mut().set_window_y_radius_alt(0);
        self.dungeon_room_effects_mut().clear_blast_wall_state();
        self.game_state.dungeon.door_setup.clear_invisible_door_marker();
        self.game_state.dungeon.door_setup.clear_reset_xy_check_flags();
        self.dungeon_torch_mut().clear_torch_indices();
        self.dungeon_torch_mut().clear_timers();
        self.game_state.dungeon.object_tracking
            .clear_replacement_tile_states();
        self.game_state.dungeon.object_tracking
            .clear_object_data_positions();
        self.game_state.dungeon.object_tracking.clear_misc_object_index();
        self.game_state.dungeon.room_items.clear_item_counts();
        self.game_state.dungeon.doors.set_current_door_index(0);
        self.game_state.dungeon.stair_lists.clear_all_counts();
        self.game_state.dungeon.room_load.clear_quadrant_upload_index();
        self.game_state.dungeon.moving_floor.clear_floor_move_flags();
        self.game_state.dungeon.moving_floor.clear_floor_offsets();
        for i in 0..16 {
            self.game_state.dungeon.object_tracking
                .set_object_tilemap_pos(i, 0);
        }
        self.game_state.dungeon.doors.clear_door_tilemap_addresses();
        self.game_state.dungeon.doors.clear_door_tables();
        self.game_state.dungeon.doors.clear_door_switch_triggered();
        self.game_state.dungeon.door_setup
            .clear_exit_door_count_and_flags();
        self.game_state.dungeon.door_setup.clear_width_road_address();
        self.game_state.dungeon.room_load.set_load_ptr_offset(0);
    }

    pub(super) fn dungeon_load_room_reset_floor_velocity(&mut self) {
        self.game_state.dungeon.moving_floor.set_floor_y_velocity(0);
        self.game_state.dungeon.moving_floor.set_floor_x_velocity(0);
    }

    /// ROM: `Dungeon_LoadHeader`
    pub(super) fn dungeon_load_header(&mut self) {
        self.dungeon_environment_mut()
            .clear_water_puzzle_state_changed();
        self.dungeon_environment_mut()
            .clear_somaria_block_switch_counter();
        self.dungeon_environment_mut()
            .clear_movable_block_was_pushed();

        let submodule = self.game_state.frame.submodule;
        let bg_h = self.game_state.display.ppu_scroll_copy.bg2_h_copy2();
        let bg_v = self.game_state.display.ppu_scroll_copy.bg2_v_copy2();
        let direction = self.game_state.player.follower_link.direction() & 0x0f;
        let (load_h, load_v) = if submodule == 0 {
            (bg_h & !0x01ff, bg_v & !0x01ff)
        } else if submodule == 21 || (6..18).contains(&submodule) {
            (
                bg_h.wrapping_add(0x20) & !0x01ff,
                bg_v.wrapping_add(0x20) & !0x01ff,
            )
        } else if (direction >> 1) < 2 {
            (
                bg_h.wrapping_add(
                    DUNGEON_LOAD_HEADER_ADJUSTMENTS[(direction >> 1) as usize] as u16,
                ) & !0x01ff,
                bg_v.wrapping_add(0x20) & !0x01ff,
            )
        } else {
            (
                bg_h.wrapping_add(0x20) & !0x01ff,
                bg_v.wrapping_add(
                    DUNGEON_LOAD_HEADER_ADJUSTMENTS[(direction >> 3) as usize] as u16,
                ) & !0x01ff,
            )
        };
        self.game_state.dungeon.room_load
            .set_loading_bg_offsets(load_h, load_v);

        let room = self.game_state.world.location.dungeon_room() as usize;
        let header = self
            .get_room_header_ptr(room)
            .expect("dungeon room must have a header")
            .to_vec();

        let bg2_properties = self.game_state.dungeon.room_load.bg2_properties();
        self.game_state.dungeon.room_load
            .set_bg2_properties_backup(bg2_properties);
        self.game_state.dungeon.room_load
            .set_bg2_properties(header[0] >> 5);
        self.game_state.dungeon.room_load
            .set_header_collision((header[0] >> 2) & 7);
        self.dungeon_torch_mut().copy_lights_out_request();
        self.dungeon_torch_mut()
            .set_lights_out_request(header[0] & 1);
        let (background, accent, slot5, slot6) = DUNGEON_PALETTES[usize::from(header[1])];
        self.set_palette_main_indoors(background);
        self.display_update().set_sp0l(accent as u8);
        self.display_update().set_sp5l(slot5 as u8);
        self.display_update().set_sp6l(slot6 as u8);
        self.game_state.world.palette_theme
            .set_aux_tile_theme_index(header[2]);
        self.sprite_system_mut()
            .set_graphics_index(header[3].wrapping_add(0x40));
        self.game_state.dungeon.room_load
            .set_header_collision_2(header[4]);
        self.game_state.dungeon.header.set_header_tag(0, header[5]);
        self.game_state.dungeon.header.set_header_tag(1, header[6]);
        self.game_state.dungeon.header
            .set_hole_teleporter_planes(header[7], header[8]);
        self.game_state.dungeon.header
            .copy_travel_destinations_from_header(&header);
        self.dungeon_environment_mut().set_trapdoors_down(1);
        self.game_state.dungeon.room_load.clear_overlay_to_load();
        self.game_state.dungeon.room_runtime
            .set_room_index_x3((room as u16).wrapping_mul(3));

        let saved = self.saved_room_flags(room);
        self.game_state.dungeon.doors.set_opened_doors(saved & 0xf000);
        self.game_state.dungeon.doors
            .set_opened_doors_including_adjacent((saved & 0xf000) | 0x0f00);
        self.game_state.dungeon.savegame_state
            .set_savegame_state_bits((saved & 0x0ff0) << 4);
        self.game_state.dungeon.room_load
            .set_quadrants_visited(saved & 0x000f);

        self.load_current_room_door_tilemap_addresses(room);

        if (room.wrapping_sub(1) & 0x0f) != 0x0f {
            self.dungeon_check_adjacent_rooms_for_open_doors(18, room.wrapping_sub(1));
        }
        if (room.wrapping_add(1) & 0x0f) != 0 {
            self.dungeon_check_adjacent_rooms_for_open_doors(12, room.wrapping_add(1));
        }
        if room >= 16 {
            self.dungeon_check_adjacent_rooms_for_open_doors(6, room - 16);
        }
        if room + 16 < 0x140 {
            self.dungeon_check_adjacent_rooms_for_open_doors(0, room + 16);
        }
    }

    fn load_current_room_door_tilemap_addresses(&mut self, room: usize) {
        let doors = self
            .get_room_door_info(room)
            .expect("dungeon room must have door info")
            .to_vec();
        self.game_state.dungeon.doors
            .load_room_door_tilemap_addresses_from_info(&doors);
    }

    /// ROM: `Dungeon_CheckAdjacentRoomsForOpenDoors`
    fn dungeon_check_adjacent_rooms_for_open_doors(&mut self, idx: usize, room: usize) {
        self.load_adjacent_room_doors(room);

        for i in 0..8 {
            let mut a = self.game_state.dungeon.door_setup.adjacent_door(i);
            if a == 0xffff {
                break;
            }
            a &= 0x00ff;
            let mut j = idx;
            while j < idx + 6 {
                if a == DUNGEON_CHECK_ADJACENT_ROOMS_FOR_OPEN_DOORS_LOOKUP_TABLE[j] {
                    let rev = DUNGEON_CHECK_ADJACENT_ROOMS_FOR_OPEN_DOORS_LOOKUP_TABLE2[j] as u8;
                    for door in 0..8 {
                        let cur = self.game_state.dungeon.doors.door_tilemap_address(door);
                        if cur as u8 == rev {
                            let kind = (cur >> 8) as u8;
                            if kind == 0x30 {
                                break;
                            }
                            if kind == 0x44 || kind == 0x18 {
                                if room
                                    != self.game_state.dungeon.room_tracking.previous_room_index()
                                {
                                    break;
                                }
                                self.dungeon_environment_mut().clear_trapdoors_down();
                            } else if self.game_state.dungeon.door_setup.adjacent_door_flags()
                                & upper_bitmask(i)
                                == 0
                            {
                                break;
                            }
                            let opened = self
                                .game_state
                                .dungeon
                                .doors
                                .opened_doors_including_adjacent()
                                | upper_bitmask(door);
                            self.game_state.dungeon.doors
                                .set_opened_doors_including_adjacent(opened);
                            break;
                        }
                    }
                    break;
                }
                j += 1;
            }
        }
    }

    fn load_adjacent_room_doors(&mut self, room: usize) {
        let flags = (self.saved_room_flags(room) & 0xf000) | 0x0f00;
        self.game_state.dungeon.door_setup.set_adjacent_door_flags(flags);
        let Some(doors) = self.get_room_door_info(room).map(Vec::from) else {
            self.game_state.dungeon.door_setup.mark_no_adjacent_doors();
            return;
        };
        self.game_state.dungeon.door_setup
            .load_adjacent_doors_from_room_info(&doors);
    }

    /// ROM: `RoomDraw_DrawFloorsCurrentRoom`
    pub(super) fn room_draw_draw_floors_current_room(&mut self) {
        let room = self.game_state.world.location.dungeon_room() as usize;
        let Some(room_layout) = self.dungeon_room_layout(room).map(Vec::from) else {
            return;
        };
        if room_layout.is_empty() {
            return;
        }
        self.room_draw_draw_floors(&room_layout);
    }

    /// ROM: `RoomDraw_DrawFloors`
    pub(super) fn room_draw_draw_floors(&mut self, level_data: &[u8]) {
        let offs = self.game_state.dungeon.room_load.load_ptr_offset() as usize;
        let floor_types = level_data.get(offs).copied().unwrap_or(0);
        self.dungeon_room_tilemaps_mut()
            .copy_bg2_draw_line_offsets();
        self.dungeon_room_parser_mut()
            .set_floor_1_filler_low(floor_types & 0xf0);
        self.dungeon_room_parser_mut().set_floor_1_filler_high(0);
        self.room_draw_floor_chunks(TileLayer::Bg1.base(), (floor_types & 0xf0) as usize);

        self.dungeon_room_tilemaps_mut()
            .copy_bg1_draw_line_offsets();
        self.dungeon_room_parser_mut()
            .set_floor_2_filler_low((floor_types & 0x0f) << 4);
        self.dungeon_room_parser_mut().set_floor_2_filler_high(0);
        self.room_draw_floor_chunks(TileLayer::Bg2.base(), ((floor_types & 0x0f) << 4) as usize);
        self.game_state.dungeon.room_load.set_load_ptr_offset(1);
    }

    /// ROM: `RoomDraw_DrawAllObjectsCurrentRoom`
    pub(super) fn room_draw_draw_all_objects_current_room(&mut self) {
        let room = self.game_state.world.location.dungeon_room() as usize;
        let Some(room_layout) = self.dungeon_room_layout(room).map(Vec::from) else {
            return;
        };
        let old_offs = self.game_state.dungeon.room_load.load_ptr_offset() as usize;
        let layout = room_layout.get(old_offs).copied().unwrap_or(0) as usize;
        self.dungeon_room_parser_mut()
            .set_room_layout_and_starting_quadrant(layout as u16);
        if let Some(default_layout) = self.default_room_layout(layout >> 2).map(Vec::from) {
            self.game_state.dungeon.room_load.set_load_ptr_offset(0);
            self.room_data_draw_objects_from(&default_layout);
        }

        self.game_state.dungeon.room_load
            .set_load_ptr_offset(old_offs.saturating_add(1) as u16);
        self.room_data_draw_objects_from(&room_layout);
        let pos = self
            .game_state
            .dungeon
            .room_load
            .load_ptr_offset()
            .wrapping_add(2);
        self.game_state.dungeon.room_load.set_load_ptr_offset(pos);
        self.dungeon_room_tilemaps_mut()
            .copy_bg2_draw_line_offsets();
        self.room_data_draw_objects_from(&room_layout);
        let pos = self
            .game_state
            .dungeon
            .room_load
            .load_ptr_offset()
            .wrapping_add(2);
        self.game_state.dungeon.room_load.set_load_ptr_offset(pos);
        self.dungeon_room_tilemaps_mut()
            .copy_bg1_draw_line_offsets();
        self.room_data_draw_objects_from(&room_layout);
        self.game_state.dungeon.room_load.set_load_ptr_offset(0x0120);
    }

    /// ROM: `RoomData_DrawObjects_from`
    pub(super) fn room_data_draw_objects_from(&mut self, layout: &[u8]) {
        loop {
            self.game_state.dungeon.room_load
                .set_draw_width_indicator_word(0);
            self.game_state.dungeon.room_load
                .set_draw_height_indicator_word(0);
            let pos = self.game_state.dungeon.room_load.load_ptr_offset() as usize;
            let raw = read_word_from_slice(layout, pos);
            if raw == 0xffff {
                return;
            }
            if raw == 0xfff0 {
                break;
            }
            let idx = layout[pos + 2];
            self.game_state.dungeon.room_load
                .set_load_ptr_offset(pos.wrapping_add(3) as u16);
            self.room_data_draw_object(raw, idx);
        }
        loop {
            let pos = self
                .game_state
                .dungeon
                .room_load
                .load_ptr_offset()
                .wrapping_add(2) as usize;
            self.game_state.dungeon.room_load.set_load_ptr_offset(pos as u16);
            let raw = read_word_from_slice(layout, pos);
            if raw == 0xffff {
                return;
            }
            self.room_data_draw_object_door(raw);
        }
    }

    /// ROM: `RoomData_DrawObject`
    pub(super) fn room_data_draw_object(&mut self, raw: u16, idx: u8) {
        if raw & 0xfc != 0xfc {
            let width = (raw & 3) as u8;
            let height = ((raw >> 8) & 3) as u8;
            self.game_state.dungeon.room_load
                .set_draw_dimensions_words(u16::from(width), u16::from(height));
            let x = (raw as u8 >> 2) as u16;
            let y = raw >> 10;
            let dsto = y * 64 + x;
            if idx < 0xf8 {
                self.draw_sized_object(idx, width, height, dsto);
            } else {
                let object = ((idx & 7) << 4) | (((raw >> 8) as u8 & 3) << 2) | (raw as u8 & 3);
                self.draw_extended_object(object, dsto);
            }
        } else {
            let x = ((raw & 3) << 4) | ((raw >> 12) & 0x0f);
            let y = (((raw >> 8) & 0x0f) << 2) | ((idx as u16) >> 6);
            let dsto = y * 64 + x;
            self.draw_fixed_object(idx & 0x3f, dsto);
        }
    }

    /// ROM: `Dungeon_UploadRoomQuadrants`
    pub(super) fn dungeon_upload_room_quadrants(&mut self) {
        self.game_state.dungeon.room_load.clear_quadrant_upload_index();
        self.overworld_mut().map_ui.set_map_state(0);
        for _ in 0..4 {
            self.tile_map_prep_not_water_on_tag();
            self.upload_tilemap_now();
            self.dungeon_prepare_next_room_quadrant_upload();
            self.upload_tilemap_now();
        }
        self.clear_pending_graphics_upload();
        self.overworld_mut().map_ui.set_map_state(0);
        self.frame_mut().set_subsubmodule(0);
    }

    /// ROM: `Dungeon_PrepareNextRoomQuadrantUpload`
    pub(in crate::zelda_rtl) fn dungeon_prepare_next_room_quadrant_upload(&mut self) {
        let quadrant = self.game_state.dungeon.room_load.quadrant_upload_index() as usize;
        self.copy_dungeon_quadrant_to_upload_buffer(TileLayer::Bg2.base(), quadrant);
        self.game_state.dungeon.room_load
            .advance_quadrant_upload_index_by(4);
        let table_index = ((self.overworld().transition.screen_transition() as usize & 0x0f)
            + quadrant)
            & ROOM_QUADRANT_UPLOAD_TABLE_MASK;
        self.set_nmi_load_target_page(UPLOAD_BG_DSTS[table_index]);
        self.request_graphics_upload(GraphicsUpload::Tilemap);
        self.set_core_update_disable_flag(1);
    }

    /// ROM: `Dungeon_PrepareNextRoomQuadrantUploadFrom`
    pub(super) fn dungeon_prepare_next_room_quadrant_upload_from(
        &mut self,
        source_base: usize,
        quadrant_upload: usize,
        dst_bias: u8,
    ) {
        self.copy_dungeon_quadrant_to_upload_buffer(source_base, quadrant_upload);
        let table_index = ((self.overworld().transition.screen_transition() as usize & 0x0f)
            + quadrant_upload)
            & ROOM_QUADRANT_UPLOAD_TABLE_MASK;
        self.set_nmi_load_target_page(UPLOAD_BG_DSTS[table_index] + dst_bias);
        self.request_graphics_upload(GraphicsUpload::Tilemap);
        self.set_core_update_disable_flag(1);
    }

    fn copy_dungeon_quadrant_to_upload_buffer(
        &mut self,
        source_base: usize,
        quadrant_upload: usize,
    ) {
        let table_index = ((self.overworld().transition.screen_transition() as usize & 0x0f)
            + quadrant_upload)
            & ROOM_QUADRANT_UPLOAD_TABLE_MASK;
        for ordinal in 0..1024usize {
            let row = ordinal / 128;
            let block = (ordinal % 128) / 8;
            let y = (ordinal % 8) / 2;
            let x = ordinal % 2;
            let src = UPLOAD_BG_SRCS[table_index] + row * 512 + block * 4 + xy(x, y) * 2;
            let dst = (row * 128 + block * 2 + y * 32 + x) * 2;
            let value = self
                .game_state
                .dungeon
                .room_tilemaps
                .room_tilemap_word_by_byte_offset(source_base, src);
            self.write_vram_upload_tilemap_word(dst, value);
        }
    }

    pub(in crate::zelda_rtl) fn upload_tilemap_now(&mut self) {
        let Some((dst, word_count)) =
            full_tilemap_nmi_vram_region(self.game_state.display.nmi_load_target_page())
        else {
            return;
        };
        for i in 0..word_count {
            self.ppu.vram[dst + i] = self.vram_upload_tilemap_word(i * 2);
        }
        self.clear_vram_upload_cursor();
        self.clear_core_update_disable_flag();
    }

    pub(super) fn dungeon_room_layout(&self, room: usize) -> Option<&[u8]> {
        let offset = self.asset_u16(4, room) as usize;
        let data = self.asset_raw(3)?;
        data.get(offset..)
    }

    pub(super) fn default_room_layout(&self, index: usize) -> Option<&[u8]> {
        let offset = self.asset_u16(47, index) as usize;
        let data = self.asset_raw(46)?;
        data.get(offset..)
    }

    pub(super) fn dungeon_room_header(&self, room: usize) -> Option<&[u8]> {
        let offset = self.asset_u16(7, room) as usize;
        let data = self.asset_raw(6)?;
        data.get(offset..)
    }

    pub(in crate::zelda_rtl) fn set_and_save_visited_quadrant_flags(&mut self) {
        let player_quadrant_y = self.game_state.player.follower_link.quadrant_y();
        let player_quadrant_x = self.game_state.player.follower_link.quadrant_x();
        let index = self
            .game_state
            .world
            .transient
            .dungeon_quadrant_visit_index(player_quadrant_y, player_quadrant_x);
        let flag = DUNGEON_QUADRANT_VISITING_FLAGS[index];
        let visited = self.game_state.dungeon.room_load.or_quadrants_visited(flag);

        let room = self.game_state.world.location.dungeon_room() as usize;
        let saved = self.saved_room_flags(room) | visited;
        self.set_saved_room_flags(room, saved);
    }

    /// ROM: `Dungeon_PlayBlipAndCacheQuadrantVisits`
    pub(in crate::zelda_rtl) fn dungeon_play_blip_and_cache_quadrant_visits(&mut self) {
        self.set_hud_floor_changed_timer(1);
        self.signals_mut().set_sound_effect_2(36);
        self.set_and_save_visited_quadrant_flags();
    }
}

impl crate::game_state::InventoryState {
    pub(in crate::zelda_rtl) fn save_dungeon_keys(&mut self) {
        let mut idx = self.save_progress.palace_index_x2();
        if idx == 0xff {
            return;
        }
        if idx == 2 {
            idx = 0;
        }
        let keys = self.player_resources.keys();
        self.dungeon_key_slots.set_keys_earned(idx, keys);
    }

    pub(in crate::zelda_rtl) fn save_palace_deaths(&mut self) {
        let j = self.save_progress.palace_index_x2() as usize;
        let deaths = self.save_progress.pending_death_save_counter();
        self.save_progress
            .set_death_count_for_palace(j >> 1, deaths);
        if j != 8 {
            self.save_progress.clear_pending_death_save_counter();
        }
    }
}

impl crate::zelda_rtl::DisplayUpdate<'_> {
    pub(in crate::zelda_rtl) fn select_dungeon_area_palettes(&mut self, index: u8) {
        let (_, _, slot5, slot6) = DUNGEON_PALETTES[usize::from(index)];
        self.set_sp5l(slot5 as u8);
        self.set_sp6l(slot6 as u8);
    }
}
