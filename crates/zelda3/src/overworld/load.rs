//! Overworld module 08 loading, dungeon/special-area entry, ambient overlays, and entrance lookups.

use super::*;

impl ZeldaState {
    pub fn parity_probe_overworld_screen(&mut self, screen: u16) -> u16 {
        self.set_indoor_flag(0);
        self.set_overworld_area_index_word(screen);
        self.set_overworld_screen_word(screen);
        self.overworld_load_new_screen_properties();
        u16::from(self.game_state.world.location.overworld_screen_index())
    }

    pub fn parity_probe_overworld_screen_and_build_map(&mut self, screen: u16) -> u16 {
        self.set_indoor_flag(0);
        self.set_overworld_area_index_word(screen);
        self.set_overworld_screen_word(screen);
        self.overworld_load_new_screen_properties();
        let sc = self.game_state.world.location.overworld_screen_index();
        self.decompress_animated_overworld_tiles(0x5e);
        self.initialize_tilesets();
        self.overworld_load_screens_palette_set();
        self.overworld_load_palettes(
            self.get_overworld_bg_palette(sc),
            self.overworld_config_table().sprite_palette(sc as usize),
        );
        self.palette_set_ow_bg_color();
        self.overworld_load_palettes_inner();
        for i in 0..0x100usize {
            self.ppu.cgram[i] = read_le_u16(&self.ram, MAIN_PALETTE_BUFFER + i * 2);
        }
        self.commit_palette_provenance_cgram();
        self.overworld_load_and_build_screen();
        u16::from(self.game_state.world.location.overworld_screen_index())
    }

    pub fn parity_probe_overworld_bg2_map8_entry(&self, tile_index: usize) -> u16 {
        self.game_state
            .dungeon
            .bg2_attributes
            .bg2_attr_word(tile_index * 2)
    }

    /// ROM: `Module08_OverworldLoad`
    pub(in crate::zelda_rtl) fn module08_overworld_load(&mut self) {
        match self.game_state.frame.submodule {
            0 => self.pre_overworld_load_properties(),
            1 => self.pre_overworld_load_overlays(),
            2 => self.module08_02_load_and_advance(),
            submodule => panic!("Module08_OverworldLoad invalid submodule_index: {submodule}"),
        }
    }

    /// ROM: `PreOverworld_LoadProperties`
    pub(in crate::zelda_rtl) fn pre_overworld_load_properties(&mut self) {
        if self.game_state.frame.main_module == 8 {
            self.pacing.arm_area_transition_hold();
        }
        self.set_color_window_selection(0x82);
        self.dungeon_environment_mut()
            .clear_somaria_block_bg_check_flag();
        self.adjust_link_bunny_status();
        if self.game_state.frame.main_module == 8 {
            self.load_overworld_from_dungeon();
        } else {
            self.load_overworld_from_special_overworld();
        }
        self.overworld_set_song_list();
        self.game_state.inventory.player_resources.set_keys(0xff);
        self.hud_refill_logic();

        let world_location = &self.game_state.world.location;
        let sc = world_location.overworld_screen_index();
        let dr = world_location.dungeon_room_index();
        let (xt, ow_anim_tiles) = pre_overworld_music_selection(
            sc,
            dr,
            self.game_state.system_signals.queued_music_control(),
            self.game_state.inventory.save_progress.progress_indicator(),
            self.game_state
                .world
                .transient
                .savegame_has_master_sword_flags(),
            self.game_state.inventory.save_progress.dark_world_state(),
            self.game_state.inventory.items.moon_pearl(),
        );

        self.set_queued_music_control(xt);
        self.decompress_animated_overworld_tiles(ow_anim_tiles);
        self.initialize_tilesets();
        self.overworld_load_screens_palette_set();
        self.overworld_load_palettes(
            self.get_overworld_bg_palette(sc),
            self.overworld_config_table().sprite_palette(sc as usize),
        );
        self.palette_set_ow_bg_color();
        if self.game_state.frame.main_module == 8 {
            self.overworld_load_palettes_inner();
        } else {
            self.special_overworld_copy_palettes_to_cache();
        }
        self.overworld_set_fixed_col_and_scroll();
        self.set_overworld_fixed_color_adjustment(0);
        self.follower_initialize();

        if sc & 0x3f == 0 {
            self.decode_animated_sprite_tile_variable(0x1e);
        }
        self.set_saved_module_for_menu(9);
        self.sprite_begin_reload_all_overworld();
        self.sprite_finish_reload_all_overworld();
        if sc & 0x40 == 0 {
            self.sprite_initialize_mirror_portal();
        }
        let ambient_sound_effect =
            if self.game_state.inventory.save_progress.progress_indicator() < 2 {
                1
            } else {
                5
            };
        self.set_ambient_sound_effect(ambient_sound_effect);
        if self.game_state.sprites.follower_runtime.indicator() == 6 {
            self.follower_state_mut().set_indicator(0);
        }

        self.follower_link_state_mut().clear_doorway_state();
        self.follower_link_state_mut().set_button_mask_b_y(0);
        self.follower_link_state_mut().clear_button_b_frames();
        self.follower_link_state_mut().clear_direction_lock();
        self.follower_link_state_mut().set_speed_setting(0);
        self.follower_link_state_mut().clear_movement_velocity();
        self.follower_link_state_mut()
            .clear_water_ripple_or_grass_state();
        self.dungeon_reset_torch_background_and_player_inner();
        if self.game_state.inventory.items.moon_pearl() == 0
            && self.game_state.inventory.save_progress.dark_world_state() != 0
        {
            self.follower_link_state_mut().set_bunny_state(1);
            self.follower_link_state_mut().set_handler_state(23);
            self.load_gear_palettes_bunny();
        }
        self.set_bg_mode(9);
        self.dungeon_torch_mut().clear_lights_out_request();
        self.game_state.dungeon.room_load.set_header_collision(0);
        self.follower_link_state_mut().clear_lower_level_states();
        self.increment_submodule();
        self.increment_hud_update_flag();
        self.game_state.dungeon.savegame_state
            .clear_savegame_state_bits();
        self.load_ow_music_if_needed();
    }

    pub(in crate::zelda_rtl) fn load_overworld_from_dungeon(&mut self) {


        self.set_indoor_flag(0);
        self.dungeon_torch_mut().clear_dungeon_dark_with_lantern();
        self.set_overworld_fixed_color_adjustment(0);
        self.game_state.inventory.save_progress.set_palace_index_x2(0xff);
        self.memorized_tile_mut().clear_count();

        let room = self.game_state.world.location.dungeon_room();

        if room != 0x0104 && (0x0100..0x0180).contains(&room) {

            self.load_cached_entrance_properties();

        } else {

            let exit_screen = self
                .asset_raw(130)
                .expect("load_overworld_from_dungeon missing kExitData_ScreenIndex asset")
                .to_vec();
            let exit_rooms = self
                .asset_raw(131)
                .expect("load_overworld_from_dungeon missing kExitDataRooms asset")
                .to_vec();
            let exit_map16_src = self
                .asset_raw(132)
                .expect("load_overworld_from_dungeon missing kExitData_Map16LoadSrcOff asset")
                .to_vec();
            let exit_scroll_x = self
                .asset_raw(133)
                .expect("load_overworld_from_dungeon missing kExitData_ScrollX asset")
                .to_vec();
            let exit_scroll_y = self
                .asset_raw(134)
                .expect("load_overworld_from_dungeon missing kExitData_ScrollY asset")
                .to_vec();
            let exit_x = self
                .asset_raw(135)
                .expect("load_overworld_from_dungeon missing kExitData_XCoord asset")
                .to_vec();
            let exit_y = self
                .asset_raw(136)
                .expect("load_overworld_from_dungeon missing kExitData_YCoord asset")
                .to_vec();
            let exit_camera_x = self
                .asset_raw(137)
                .expect("load_overworld_from_dungeon missing kExitData_CameraXScroll asset")
                .to_vec();
            let exit_camera_y = self
                .asset_raw(138)
                .expect("load_overworld_from_dungeon missing kExitData_CameraYScroll asset")
                .to_vec();
            let exit_normal_door = self
                .asset_raw(139)
                .expect("load_overworld_from_dungeon missing kExitData_NormalDoor asset")
                .to_vec();
            let exit_fancy_door = self
                .asset_raw(140)
                .expect("load_overworld_from_dungeon missing kExitData_FancyDoor asset")
                .to_vec();
            let exit_scroll_up_seed = self
                .asset_raw(141)
                .expect("load_overworld_from_dungeon missing kExitData_Unk1 asset")
                .to_vec();
            let exit_scroll_left_seed = self
                .asset_raw(142)
                .expect("load_overworld_from_dungeon missing kExitData_Unk3 asset")
                .to_vec();

            let k = (0..79)
                .rev()
                .find(|&k| {


                    let matched = read_word_from_slice(&exit_rooms, k * 2) == room;

                    matched
                })
                .unwrap_or_else(|| {
                    panic!("load_overworld_from_dungeon missing exit data for room {room:#06x}")
                });


            for (_pc, _base) in [(0x02e4dd, 0xdf15), (0x02e4ea, 0xdfb3),
                (0x02e4f7, 0xe051), (0x02e4fc, 0xe0ef), (0x02e501, 0xde77),
                (0x02e51d, 0xe18d), (0x02e528, 0xe22b), (0x02e538, 0xe367),
                (0x02e53e, 0xe405)] {

            }
            for (_pc, _base) in [(0x02e549, 0xde28), (0x02e556, 0xe2c9)] {

            }


            let scroll_y = read_word_from_slice(&exit_scroll_y, k * 2);
            self.set_bg1_bg2_v_live_and_copy(scroll_y);
            let scroll_x = read_word_from_slice(&exit_scroll_x, k * 2);
            self.set_bg1_bg2_h_live_and_copy(scroll_x);

            let link_y = read_word_from_slice(&exit_y, k * 2);
            let link_x = read_word_from_slice(&exit_x, k * 2);
            self.follower_link_state_mut().set_y(link_y);
            self.follower_link_state_mut().set_x(link_x);

            let src = read_word_from_slice(&exit_map16_src, k * 2);
            self.set_overworld_map16_src_off(src);
            self.set_overworld_map16_y_unit((src.wrapping_sub(0x400) & 0x0f80) >> 7);
            self.set_overworld_map16_dst_off((src.wrapping_sub(0x10) & 0x003e) >> 1);

            let camera_y = read_word_from_slice(&exit_camera_y, k * 2);
            self.set_camera_y_coord_scroll_low(camera_y);
            self.set_camera_y_coord_scroll_hi(camera_y.wrapping_sub(2));
            let camera_x = read_word_from_slice(&exit_camera_x, k * 2);
            self.set_camera_x_coord_scroll_low(camera_x);
            self.set_camera_x_coord_scroll_hi(camera_x.wrapping_sub(2));

            // C does `write_le_u16(LINK_DIRECTION_FACING, 2)` — a 16-bit store to 0x2f that also
            // zeroes the high byte at 0x30 (= LINK_Y_VELOCITY, mode-reused). set_facing only writes
            // the 0x2f byte, so clear LINK_Y_VELOCITY too to match (else a stale Link Y-velocity
            // lingers through the special-area exit, f241475).
            self.follower_link_state_mut().set_facing(2);
            self.follower_link_state_mut().set_y_velocity(0);
            let entrance_value = read_word_from_slice(&exit_normal_door, k * 2);
            let big_rock_starting_address = read_word_from_slice(&exit_fancy_door, k * 2);
            self.set_ow_entrance_value(entrance_value);
            self.game_state.dungeon.object_tracking
                .set_big_rock_starting_address(big_rock_starting_address);
            let screen = exit_screen[k] as u16;
            self.set_overworld_area_index_word(screen);
            self.set_overworld_screen_word(screen);

            let scroll_up_seed = exit_scroll_up_seed[k] as i8 as i16 as u16;
            let scroll_left_seed = exit_scroll_left_seed[k] as i8 as i16 as u16;
            self.set_overworld_scroll_up_counter(scroll_up_seed);
            self.set_overworld_scroll_left_counter(scroll_left_seed);
            self.set_overworld_scroll_down_counter(scroll_up_seed.wrapping_neg());
            self.set_overworld_scroll_right_counter(scroll_left_seed.wrapping_neg());
        }

        self.overworld_load_new_screen_properties_from(true);
    }

    pub(super) fn overworld_enter_special_area_before_palettes(&mut self) -> (u8, u8, u8) {
        self.memorized_tile_mut().clear_count();
        self.save_spexit_area_index();
        self.save_spexit_tm_copy();
        self.save_special_exit_bg2_live_scroll();
        self.special_exit_position_mut().store_from_player();
        self.save_spexit_camera_coords();
        let overworld_screen = self.game_state.world.location.overworld_screen();
        self.set_special_exit_screen_index(overworld_screen);
        let map16 = self.game_state.world.overworld.map16.active_load;
        self.store_overworld_spexit_map16_src_off(map16.src_off);
        let top = self.game_state.world.room_bounds.packed_top();
        let bottom = self.game_state.world.room_bounds.packed_bottom();
        let left = self.game_state.world.room_bounds.packed_left();
        let right = self.game_state.world.room_bounds.packed_right();
        self.set_special_exit_room_bounds(top, bottom, left, right);
        self.copy_spexit_scroll_targets();
        self.copy_spexit_scroll_counters();
        self.game_state.world.palette_theme
            .save_special_exit_tile_themes();
        self.sprite_system_mut().save_special_exit_graphics_index();

        self.load_overworld_from_dungeon();
        if self.game_state.world.location.dungeon_room() == 0x1010 {
            self.set_dungeon_room(0x182);
        }

        let room_bak = self.game_state.world.location.dungeon_room_index();
        self.decrement_dungeon_room_index_by(0x80);
        let i = self.game_state.world.location.dungeon_room_index() as usize;
        self.follower_link_state_mut()
            .set_facing(SPECIAL_EXIT_DIRECTIONS[i]);
        self.reset_incremental_vram_upload_counter();
        self.sprite_system_mut()
            .set_graphics_index(SPECIAL_EXIT_SPRITE_GRAPHICS[i]);
        self.game_state.world.palette_theme
            .set_aux_tile_theme_index(SPECIAL_EXIT_AUX_GRAPHICS[i]);
        (
            room_bak,
            SPECIAL_EXIT_BG_PALETTES[i],
            SPECIAL_EXIT_SPRITE_PALETTES[i],
        )
    }

    pub(super) fn overworld_enter_special_area_after_palettes(&mut self, room_bak: u8) {
        let j = (self.game_state.world.location.dungeon_room_index() & 0x3f) as usize;
        self.set_overworld_offset_base_y(SPECIAL_EXIT_TOP_BOUNDS[j]);
        self.set_overworld_offset_base_x(SPECIAL_EXIT_LEFT_EDGE_OF_MAP[j] >> 3);
        self.set_overworld_offset_mask_y(0x03f0);
        self.set_overworld_offset_mask_x(0x03f0 >> 3);

        let k = (self.game_state.world.location.dungeon_room_index() & 0x7f) as usize;
        self.room_bounds_mut().set_packed_bounds(
            SPECIAL_EXIT_TOP_BOUNDS[k],
            SPECIAL_EXIT_BOTTOM_BOUNDS[k],
            SPECIAL_EXIT_LEFT_BOUNDS[k],
            SPECIAL_EXIT_RIGHT_BOUNDS[k],
        );
        self.set_up_down_scroll_target(SPECIAL_EXIT_SCROLL_Y_START[k]);
        self.set_up_down_scroll_target_end(SPECIAL_EXIT_SCROLL_Y_END[k]);
        self.set_left_right_scroll_target(SPECIAL_EXIT_SCROLL_X_START[k]);
        self.set_left_right_scroll_target_end(SPECIAL_EXIT_SCROLL_X_END[k]);

        self.set_dungeon_room_index(room_bak);
        self.palette_special_ow();
    }

    /// ROM: `Overworld_EnterSpecialArea`
    pub(in crate::zelda_rtl) fn overworld_enter_special_area(&mut self) {
        let (room_bak, bg_palette, sprite_palette) =
            self.overworld_enter_special_area_before_palettes();
        self.overworld_load_palettes(bg_palette, sprite_palette);
        self.overworld_enter_special_area_after_palettes(room_bak);
    }

    pub(in crate::zelda_rtl) fn get_overworld_bg_palette(&self, idx: u8) -> u8 {
        self.asset_raw(109)
            .expect("get_overworld_bg_palette missing kOverworldBgPalettes asset")[idx as usize]
    }

    /// ROM: `Overworld_SetFixedColAndScroll`
    pub(in crate::zelda_rtl) fn overworld_set_fixed_col_and_scroll(&mut self) {
        self.set_sub_screen_layers(0);
        let si = self.game_state.world.location.overworld_screen_index() as u16;
        let mut p = 0x19c6;
        if si == 0x80 {
            if self.game_state.world.location.dungeon_room() == 0x181 {
                self.set_sub_screen_layers(1);
                p = if si & 0x40 != 0 { 0x2a32 } else { 0x2669 };
            }
        } else if si != 0x81 {
            p = 0;
            if si != 0x5b && (si & 0xbf) != 3 && (si & 0xbf) != 5 && (si & 0xbf) != 7 {
                p = if si & 0x40 != 0 { 0x2a32 } else { 0x2669 };
            }
        }
        self.set_main_color_constant(0, p);
        self.set_aux_color_constant(0, p);
        self.set_main_color_constant(32, p);
        self.set_aux_color_constant(32, p);
        self.set_fixed_color_red(0x20);
        self.set_fixed_color_green(0x40);
        self.set_fixed_color_blue(0x80);
        if si != 0 && si != 0x40 && si != 0x5b {
            if si == 0x70 {
                self.set_sub_screen_layers(1);
                self.increment_cgram_update_flag();
                return;
            }
            let cv = if si == 3 || si == 5 || si == 7 {
                0x8c4c26
            } else if si == 0x43 || si == 0x45 {
                0x874a26
            } else {
                self.increment_cgram_update_flag();
                return;
            };
            self.set_fixed_color_red(cv as u8);
            self.set_fixed_color_green((cv >> 8) as u8);
            self.set_fixed_color_blue((cv >> 16) as u8);
        }
        if self.game_state.frame.submodule != 4 {
            self.copy_bg2_live_to_bg1_live();
            if (si & 0x3f) == 0x1b {
                let bg2_hofs = self.game_state.display.ppu_scroll_copy.bg2_h_copy2();
                let y = (bg2_hofs.wrapping_sub(0x0778) as i16) >> 1;
                self.set_bg1_h_copy2(bg2_hofs.wrapping_sub(y as u16));

                let mut a = self.game_state.display.ppu_scroll_copy.bg1_v_copy2();
                if a >= 0x06c0 {
                    a = a.wrapping_sub(0x0600) & 0x03ff;
                    let value = if a < 0x0180 {
                        (a >> 1) | 0x0600
                    } else {
                        0x06c0
                    };
                    self.set_bg1_y(value);
                } else {
                    self.set_bg1_y(((a & 0x00ff) >> 1) | 0x0600);
                }
            }
        } else if (si & 0x3f) == 0x1b {
            let value = if self.edge_transition_direction_bits() != 8 {
                0x0838
            } else {
                self.game_state.display.ppu_scroll_copy.bg2_h_copy2()
            };
            self.set_bg1_x(value);
            self.set_bg1_y(0x06c0);
        }
        self.set_sub_screen_layers(1);
        self.increment_cgram_update_flag();
    }

    /// ROM: `Ancilla_TerminateWaterfallSplashes`
    pub(in crate::zelda_rtl) fn ancilla_terminate_waterfall_splashes(&mut self) {
        if self.game_state.world.location.overworld_screen_index() == 0x0f {
            for i in (0..=4).rev() {
                if self.ancilla_slot_view(i).ancilla_type() == 0x41 {
                    self.ancilla_slot_view_mut(i).clear();
                }
            }
        }
    }

    /// ROM: `Module09_LoadAuxGFX`
    pub(in crate::zelda_rtl) fn module09_load_aux_gfx(&mut self) {
        self.module09_load_aux_gfx_prefix();
        self.complete_module09_load_aux_gfx();
    }

    /// The synchronous writes `Module09_LoadAuxGFX` performs before its long
    /// decompression.
    pub(super) fn module09_load_aux_gfx_prefix(&mut self) {
        // $02:AB88..ABAC: four event-bit read/mask/write triples.

        self.clear_overworld_event_bits(0x3b, 0x20);
        self.clear_overworld_event_bits(0x7b, 0x20);

        let saved267 = self.saved_room_flags(267) & !0x0080;
        let saved40 = self.saved_room_flags(40) & !0x0100;
        self.set_saved_room_flags(267, saved267);
        self.set_saved_room_flags(40, saved40);
    }

    pub(in crate::zelda_rtl) fn complete_module09_load_aux_gfx(&mut self) {
        // $02:ABB0..ABC5: two JSLs, request stores, submodule INC, RTS.

        self.load_trans_aux_gfx();
        self.prep_trans_aux_gfx();
        self.set_core_update_disable_flag(9);
        self.set_pending_nmi_subroutine(9);
        self.increment_submodule();
    }

    /// The cheap prefix of `Overworld_LoadOverlays2`. Returns `true` when the
    /// source's special-area `getout` path already finished the whole call
    /// (sub-screen layers cleared, submodule advanced) so the caller must not
    /// run `finish_overworld_load_overlays` (route host 1568434: the credits'
    /// master-sword grove scene advanced the submodule twice).
    pub(super) fn prepare_overworld_load_overlays(&mut self) -> bool {


        let overworld_screen = self.game_state.world.location.overworld_screen();
        self.set_prev_screen_index_word(overworld_screen);
        self.store_overworld_prev_map16_load_state(
            self.game_state.world.overworld.map16.active_load,
        );
        let screen_transition = self.screen_transition();
        self.set_previous_screen_transition(screen_transition);
        self.save_previous_screen_transition_direction_bits();

        self.clear_overlay_index_word();
        self.clear_bg1_scroll_subpixels();

        let si = u16::from(self.game_state.world.location.overworld_screen_index());
        let mut xv;
        if si >= 0x80 {

            xv = 0x97;
            let room = self.game_state.world.location.dungeon_room();
            if room == 0x0180 {

                if self.game_state.world.overworld.event_info.event_info(0x80) & 0x40 != 0 {

                    self.set_sub_screen_layers(0);
                    self.increment_submodule();
                    return true;
                }

            } else if room == 0x0181 {

                xv = 0x94;
            } else if room == 0x0189 {


                xv = 0x93;
            } else {


                if room == 0x0182 || room == 0x0183 {

                    self.set_ambient_sound_effect(1);
                }

                self.set_sub_screen_layers(0);
                self.increment_submodule();
                return true;
            }
        } else if (si & 0x3f) == 0 {

            if si & 0x40 != 0 {   }
            else {

                if self.game_state.world.overworld.event_info.event_info(0x80) & 0x40 != 0 {  }
            }
            xv = if (si & 0x40) == 0
                && self.game_state.world.overworld.event_info.event_info(0x80) & 0x40 != 0
            {
                0x9e
            } else {
                0x9d
            };
        } else if matches!(si, 0x03 | 0x05 | 0x07) {


            xv = 0x95;
        } else if matches!(si, 0x43 | 0x45 | 0x47) {

            for _pc in [0x02afc3, 0x02afcd, 0x02afd2, 0x02afd7] {  }

            xv = 0x9c;
        } else if si == 0x70 {

            for _pc in [0x02afc3, 0x02afcd, 0x02afd2, 0x02afd7, 0x02afdf, 0x02afe4, 0x02afe9, 0x02afee] {  }
            xv = 0x9c;
            if self.game_state.world.overworld.event_info.event_info(0x70) & 0x20 == 0 {

                xv = 0x9f;
            }
        } else {

            for _pc in [0x02afc3, 0x02afcd, 0x02afd2, 0x02afd7, 0x02afdf, 0x02afe4, 0x02afe9] {  }

            if self.game_state.inventory.save_progress.progress_indicator() < 2 {  }
            xv = if self.game_state.inventory.save_progress.progress_indicator() < 2 {
                0x9f
            } else {
                0x96
            };
        }


        self.set_overworld_map16_src_off(0x0390);
        self.set_overlay_index_word(xv);
        self.set_overworld_screen_word(xv);
        let src = self.overworld_map16_src_off();
        self.set_overworld_map16_y_unit((src.wrapping_sub(0x400) & 0x0f80) >> 7);
        self.set_overworld_map16_dst_off((src.wrapping_sub(0x10) & 0x003e) >> 1);
        self.clear_screen_transition();
        self.clear_edge_transition_direction_bits();
        self.clear_screen_transition_direction_bits_word();
        self.set_color_window_selection(0x82);
        self.set_main_screen_layers(0x16);
        self.set_sub_screen_layers(1);
        let ambient_sound_effect = self
            .overworld_config_table()
            .music(self.game_state.world.location.overworld_screen_index() as usize)
            >> 4;
        self.set_ambient_sound_effect(ambient_sound_effect);

        if matches!(xv, 0x97 | 0x94 | 0x93 | 0x9d | 0x9e | 0x9f) {
            let _branch = match xv { 0x97 => 0x02b054, 0x94 => 0x02b058, 0x93 => 0x02b05c,
                0x9d => 0x02b060, 0x9e => 0x02b064, _ => 0x02b068 };
            for _pc in [0x02b056, 0x02b05a, 0x02b05e, 0x02b062, 0x02b066] {

            }

            self.set_color_math_control(0x72);
        } else {
            for _pc in [0x02b056, 0x02b05a, 0x02b05e, 0x02b062, 0x02b066, 0x02b06a] {  }
            if xv == 0x95 {  }
            else {  if xv == 0x9c {  }
                else {

                    let _prev = self.game_state.world.region.prev_screen_index_byte();

                }
            }
            let prev = self.game_state.world.region.prev_screen_index_byte();
            if xv == 0x95
                || xv == 0x9c
                || prev == 0x5b
                || (prev == 0x1b
                    && (self.game_state.frame.submodule == 35
                        || self.game_state.frame.submodule == 44))
            {
                self.set_color_math_control(0x20);
            } else {
                self.set_sub_screen_layers(0);
                self.set_color_math_control(0x20);
            }
        }

        false
    }

    pub(in crate::zelda_rtl) fn finish_overworld_load_overlays(&mut self) {
        self.load_overworld_overlay();
        self.finish_overworld_load_overlays_suffix();
    }

    pub(super) fn finish_overworld_load_overlays_suffix(&mut self) {


        if self.game_state.world.region.overlay_index() == 0x94 {

            let value = self.game_state.display.ppu_scroll_copy.bg1_v_copy2() | 0x0100;
            self.set_bg1_y(value);
        }


        let overworld_screen = self.game_state.world.region.prev_screen_index_word();
        self.set_overworld_screen_word(overworld_screen);
        self.store_overworld_map16_load_state(self.game_state.world.overworld.map16.previous_load);
        let screen_transition = self.previous_screen_transition();
        self.set_screen_transition(screen_transition);
        self.restore_previous_screen_transition_direction_bits();
    }

    /// ROM: `Overworld_LoadOverlays2`
    pub(in crate::zelda_rtl) fn overworld_load_overlays2(&mut self) {
        if self.prepare_overworld_load_overlays() {
            return;
        }
        self.finish_overworld_load_overlays();
    }

    /// ROM: `Overworld_LoadOverlays`
    pub(in crate::zelda_rtl) fn overworld_load_overlays(&mut self) {
        self.sprite_initialize_slots();
        self.sprite_reload_all_overworld();
        self.follower_link_state_mut().clear_state_bits();
        self.follower_link_state_mut().clear_picking_throw_state();
        self.set_ambient_sound_effect(5);
        self.overworld_load_overlays2();
    }

    /// ROM: `PreOverworld_LoadOverlays`
    pub(in crate::zelda_rtl) fn pre_overworld_load_overlays(&mut self) {
        self.set_ambient_sound_effect(5);
        if self.prepare_overworld_load_overlays() {
            return;
        }
        self.finish_overworld_load_overlays();
    }

    /// ROM: `Overworld_LoadAmbientOverlay`
    pub(in crate::zelda_rtl) fn overworld_load_ambient_overlay(&mut self, load_map_data: bool) {
        let saved_offsets = self.begin_overworld_ambient_overlay_map_position();
        if load_map_data {
            self.overworld_draw_quadrants_and_overlays();
        }
        self.finish_overworld_ambient_overlay_map8(saved_offsets);
    }

    pub(in crate::zelda_rtl) fn begin_overworld_ambient_overlay_map_position(&mut self) -> (u16, u16, u16) {
        let saved_offsets = (
            self.overworld_map16_src_off(),
            self.overworld_map16_dst_off(),
            self.overworld_map16_y_unit(),
        );
        if self.overworld_map_is_small() {
            self.set_small_overworld_mirror_map_position();
        }
        saved_offsets
    }

    pub(in crate::zelda_rtl) fn finish_overworld_ambient_overlay_map8(&mut self, saved_offsets: (u16, u16, u16)) {
        self.map16_to_map8(OverworldMap16SourcePage::Main, 0);
        self.set_overworld_map16_y_unit(saved_offsets.2);
        self.set_overworld_map16_dst_off(saved_offsets.1);
        self.set_overworld_map16_src_off(saved_offsets.0);
        self.set_pending_nmi_subroutine(4);
        self.set_core_update_disable_flag(4);
        self.increment_submodule();
        self.set_screen_brightness(0);
    }

    /// ROM: `Overworld_LoadAmbientOverlayFalse`
    pub(in crate::zelda_rtl) fn overworld_load_ambient_overlay_false(&mut self) {
        self.overworld_load_ambient_overlay(false);
    }

    /// ROM: `Overworld_LoadAndBuildScreen`
    pub(in crate::zelda_rtl) fn overworld_load_and_build_screen(&mut self) {
        self.overworld_load_ambient_overlay(true);
    }

    pub(in crate::zelda_rtl) fn load_overworld_overlay(&mut self) {


        self.overworld_load_load_sub_overlay_map32();
        self.load_overworld_overlay_after_map32();
    }

    pub(super) fn load_overworld_overlay_after_map32(&mut self) {


        self.map16_to_map8(OverworldMap16SourcePage::Overlay, 0x1000);

        self.set_pending_nmi_subroutine(4);
        self.set_core_update_disable_flag(4);
        self.increment_submodule();
    }

    pub(in crate::zelda_rtl) fn get_map16_to_map8_table(&self) -> Vec<u8> {
        self.asset_raw(70)
            .expect("get_map16_to_map8_table missing kMap16ToMap8 asset")
            .to_vec()
    }

    pub(in crate::zelda_rtl) fn lookup_in_ow_entrance_tab(&self, r0: u16, r2: u16) -> bool {
        for i in (0..OVERWORLD_ENTRANCE_PRIMARY_AREA_BY_INDEX.len()).rev() {
            if r0 == OVERWORLD_ENTRANCE_PRIMARY_AREA_BY_INDEX[i]
                && r2 == OVERWORLD_ENTRANCE_SECONDARY_AREA_BY_INDEX[i]
            {
                return true;
            }
        }
        false
    }

    pub(in crate::zelda_rtl) fn lookup_in_ow_entrance_tab2(&self, pos: u16) -> i32 {
        let entrance_pos = self
            .asset_raw(125)
            .expect("lookup_in_ow_entrance_tab2 missing kOverworld_Entrance_Pos asset");
        let entrance_area = self
            .asset_raw(124)
            .expect("lookup_in_ow_entrance_tab2 missing kOverworld_Entrance_Area asset");
        for i in (0..=128).rev() {
            if pos == read_word_from_slice(entrance_pos, i * 2)
                && self.game_state.world.region.overworld_area_index_word()
                    == read_word_from_slice(entrance_area, i * 2)
            {
                return i as i32;
            }
        }
        -1
    }

    pub(in crate::zelda_rtl) fn can_enter_with_tagalong(&self, e: i32) -> bool {
        let t = self.game_state.sprites.follower_runtime.indicator();
        t == 0 || t == 5 || t == 14 || t == 1 || (t == 7 || t == 8) && e >= 59
    }
}
