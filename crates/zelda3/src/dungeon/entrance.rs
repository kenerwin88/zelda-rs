//! Dungeon entrance selection, initialization, and pre-dungeon setup.

use super::*;
use zelda3_palette::sprite::EnvironmentPalette;
use crate::zelda_rtl::misc::DUNG_ANIMATED_TILES;

impl ZeldaState {
    /// ROM: `Dungeon_LoadEntrance`
    pub(in crate::zelda_rtl) fn dungeon_load_entrance(&mut self) {
        self.set_indoor_flag(1);
        if self.game_state.system_signals.game_over_check_flag() != 0 {
            self.signals_mut().clear_game_over_check_flag();
        } else {
            self.region_mut().save_exit_area_index();
            self.save_exit_tm_copy();
            self.ppu_scroll_mut().save_exit_bg2_live_scroll();
            self.follower_link_state_mut()
                .store_overworld_exit_position_from_current();
            let overworld_screen = self.game_state.world.location.overworld_screen();
            self.overworld_mut().exit.set_exit_screen(overworld_screen);
            self.set_overworld_exit_map16_src_off(
                self.game_state.world.overworld.map16.active_load.src_off,
            );
            self.camera_mut().save_exit_camera_coords();
            let room_bounds_y_start = self.game_state.world.room_bounds.packed_bound(0);
            let room_bounds_y_end = self.game_state.world.room_bounds.packed_bound(1);
            let room_bounds_x_start = self.game_state.world.room_bounds.packed_bound(2);
            let room_bounds_x_end = self.game_state.world.room_bounds.packed_bound(3);
            self.camera_mut().save_exit_room_bounds(
                room_bounds_y_start,
                room_bounds_y_end,
                room_bounds_x_start,
                room_bounds_x_end,
            );
            self.camera_mut().copy_exit_scroll_targets();
            self.camera_mut().copy_exit_scroll_counters();
            self.cache_exit_tile_themes();
            self.set_overworld_screen(0);
            self.region_mut().clear_overlay_index_word();
        }
        self.scroll_mut().set_bg1_offsets(0, 0);
        self.signals_mut().clear_game_over_check_flag();

        let (i, starting) = if self.game_state.sprites.follower_runtime.indicator_word() == 4
            || self.game_state.system_signals.restart_check_flag() != 0
        {
            let i = self
                .game_state
                .inventory
                .save_progress
                .which_starting_point() as usize;
            let entrance = self.asset_u8(44, i);
            // The original stores the starting-point entrance as a word.
            self.set_which_entrance_word(u16::from(entrance));
            (i, true)
        } else {
            (
                self.game_state.world.region.which_entrance() as usize,
                false,
            )
        };

        let assets = if starting {
            &STARTING_POINT_ASSETS
        } else {
            &ENTRANCE_DATA_ASSETS
        };

        let room = self.asset_u16(assets.rooms, i);
        self.set_dungeon_room(room);
        self.game_state.dungeon.room_tracking.set_room_index2_word(room);

        let scroll_y = self.asset_u16(assets.scroll_y, i);
        self.ppu_scroll_mut().set_bg1_v_copy2(scroll_y);
        self.ppu_scroll_mut().set_bg2_v_copy2(scroll_y);
        self.ppu_scroll_mut().set_bg1_v_copy(scroll_y);
        self.ppu_scroll_mut().set_bg2_v_copy(scroll_y);

        let scroll_x = self.asset_u16(assets.scroll_x, i);
        self.ppu_scroll_mut().set_bg1_h_copy(scroll_x);
        self.ppu_scroll_mut().set_bg2_h_copy(scroll_x);
        self.ppu_scroll_mut().set_bg1_h_copy2(scroll_x);
        self.ppu_scroll_mut().set_bg2_h_copy2(scroll_x);

        if self
            .game_state
            .inventory
            .save_progress
            .progress_indicator_word()
            != 0
        {
            let player_y = self.asset_u16(assets.player_y, i);
            let player_x = self.asset_u16(assets.player_x, i);
            self.follower_link_state_mut().set_y(player_y);
            self.follower_link_state_mut().set_x(player_x);
        }

        let camera_y = self.asset_u16(assets.camera_y, i);
        self.camera_mut().set_camera_y_coord_scroll_low(camera_y);
        self.camera_mut().set_camera_y_coord_scroll_hi(camera_y.wrapping_add(2));
        let camera_x = self.asset_u16(assets.camera_x, i);
        self.camera_mut().set_camera_x_coord_scroll_low(camera_x);
        self.camera_mut().set_camera_x_coord_scroll_hi(camera_x.wrapping_add(2));

        self.tile_detect_position_mut()
            .set_location_calc_mask(0x01f8);
        let door_settings = self.asset_u16(assets.door_settings, i);
        self.region_mut().set_ow_entrance_value(door_settings);
        self.camera_mut().set_up_down_scroll_target(0);
        self.camera_mut().set_up_down_scroll_target_end(0x0110);
        self.camera_mut().set_left_right_scroll_target(0);
        self.camera_mut().set_left_right_scroll_target_end(0x0100);

        for j in 0..4 {
            let value = (self.asset_u8(assets.relative_coords, i * 8 + j) as u16) << 8;
            let value = if j >= 2 { value | 0x10 } else { value };
            self.room_bounds_mut().set_y_bound(j, value);
        }
        for j in 0..4 {
            let value = (self.asset_u8(assets.relative_coords, i * 8 + 4 + j) as u16) << 8;
            self.room_bounds_mut().set_x_bound(j, value);
        }

        let main_tile_theme = self.asset_u8(assets.blockset, i);
        self.game_state.world.palette_theme
            .set_main_tile_theme_index(main_tile_theme);
        let current_floor = self.asset_u8(assets.floor, i);
        self.game_state.dungeon.stair_movement
            .set_current_floor(current_floor);
        let palace_index_x2 = self.asset_u8(assets.palace, i);
        self.game_state.inventory.save_progress
            .set_palace_index_x2(palace_index_x2);

        let starting_bg = self.asset_u8(assets.starting_bg, i);
        self.follower_link_state_mut()
            .set_lower_level_states(starting_bg >> 4, starting_bg & 0x0f);

        let quadrant1 = self.asset_u8(assets.quadrant1, i);
        self.set_quadrant_fullsize_x(quadrant1 >> 4);
        self.set_quadrant_fullsize_y(quadrant1 & 0x0f);
        let quadrant2 = self.asset_u8(assets.quadrant2, i);
        self.follower_link_state_mut()
            .set_quadrants_from_packed_nibbles(quadrant2);

        if starting {
            self.follower_link_state_mut().set_facing(2);
            self.follower_link_state_mut().clear_doorway_state();
            let queued_music_control = self.asset_u8(45, i);
            self.signals_mut().set_queued_music_control(queued_music_control);
            if i == 0 && self.game_state.inventory.save_progress.progress_indicator() == 0 {
                self.signals_mut().set_queued_music_control(0xff);
            }
            self.signals_mut().clear_restart_check_flag();
        } else {
            self.game_state.dungeon.object_tracking
                .set_big_rock_starting_address(0);
            self.follower_link_state_mut()
                .set_facing(if i == 0 || i == 0x43 { 2 } else { 0 });
            let doorway_state = self.asset_u8(ENTRANCE_DATA_ASSETS.doorway_orientation, i);
            self.follower_link_state_mut()
                .set_doorway_state(doorway_state);
            let queued_music_control = self.zelda_get_entrance_music_track(i as i32);
            self.signals_mut().set_queued_music_control(queued_music_control);
            if self.game_state.system_signals.queued_music_control() == 3
                && self.game_state.inventory.save_progress.progress_indicator() >= 2
            {
                self.signals_mut().set_queued_music_control(18);
            }
            if room >= 0x100 {
                self.game_state.dungeon.stair_movement.set_current_floor(0);
            }
        }

        self.follower_link_state_mut().disable_oam_offsets();
        self.follower_link_state_mut().reset_direction_masks();
        self.follower_link_state_mut().set_z_low(0xff);
        self.follower_link_state_mut().set_actual_z_velocity(0xff);

        self.dungeon_room_effects_mut().clear_star_tile_phase();
        self.dungeon_environment_mut()
            .clear_orange_blue_barrier_state();
        let movable_init = self
            .asset_raw(53)
            .expect("missing movable block init asset")
            .to_vec();
        self.game_state.dungeon.movable_blocks
            .copy_records_from_bytes(&movable_init);
        let torch_init = self
            .asset_raw(54)
            .expect("missing torch init asset")
            .to_vec();
        {
            let mut torch = self.dungeon_torch_mut();
            torch.copy_torch_data_table(&torch_init);
            torch.copy_torch_init_to_movable_blocks(&torch_init);
        }
        let torch_junk = self
            .asset_raw(55)
            .expect("missing torch junk asset")
            .to_vec();
        self.dungeon_torch_mut().copy_torch_junk(&torch_junk);
        self.dungeon_room_parser_mut().clear_pot_reveal_masks();
        self.memorized_tile_mut().clear_entry_addresses();
    }

    /// ROM: `Dungeon_ResetTorchBackgroundAndPlayer`
    pub(super) fn dungeon_reset_torch_background_and_player(&mut self) {
        let bg_properties = self.game_state.dungeon.room_load.bg2_properties() as usize;
        let mut tm = 0x16;
        let mut ts = DUNGEON_RESET_TORCH_BACKGROUND_AND_PLAYER_SPIRAL_BG_PROPERTIES[bg_properties];
        if ts < 0 {
            tm = 0x17;
            ts = 0;
        }
        if bg_properties == 2 {
            ts = 3;
        }
        self.set_main_screen_layers(tm);
        self.display_update().set_sub_screen_layers(ts as u8);
        self.hud_restore_torch_background();
        self.dungeon_reset_torch_background_and_player_inner();
    }

    /// ROM: `Dungeon_ResetTorchBackgroundAndPlayerInner`
    pub(in crate::zelda_rtl) fn dungeon_reset_torch_background_and_player_inner(&mut self) {
        self.ancilla_terminate_select_interactives(0);
        self.dungeon_reset_player_after_interactive_cleanup();
    }

    pub(in crate::zelda_rtl) fn dungeon_reset_player_after_interactive_cleanup(&mut self) {
        if self.game_state.player.follower_link.is_running()
            && !self
                .game_state
                .enhanced_features
                .has(DUNGEON_RESET_TORCH_BACKGROUND_AND_PLAYER_INNER_FEATURES0_TURN_WHILE_DASHING)
        {
            self.follower_link_state_mut().clear_auxiliary_state();
            self.follower_link_state_mut().set_incapacitated_timer(0);
            self.follower_link_state_mut().set_actual_z_velocity(0xff);
            self.follower_link_state_mut()
                .set_recoil_z_velocity_for_dungeon_reset(0xff);
            self.follower_link_state_mut()
                .set_spin_attack_delay_timer(0);
            self.follower_link_state_mut().set_speed_setting(0);
            self.game_state.player.swim_acceleration.set_mode(0, 0);
            self.follower_link_state_mut().clear_running();
            self.follower_link_state_mut().set_handler_state(0);
        }
    }

    /// ROM: `Module_PreDungeon`
    pub(in crate::zelda_rtl) fn module_pre_dungeon(&mut self) {
        self.signals_mut().set_ambient_sound_effect(5);
        self.signals_mut().set_sound_effect_1(0);

        self.set_dungeon_room(0);
        self.game_state.dungeon.room_tracking
            .set_previous_room_index_word(0);
        self.game_state.dungeon.savegame_state.clear_savegame_state_low();
        self.game_state.dungeon.savegame_state
            .clear_savegame_state_high();
        self.clear_agahnim_palette_settings(12);
        self.dungeon_load_entrance();

        self.game_state.inventory.load_pre_dungeon_keys();
        self.hud_rebuild();
        self.dungeon_torch_mut().clear_lit_torches();
        self.dungeon_torch_mut().clear_dungeon_dark_with_lantern();

        self.dungeon_load_and_draw_room();
        self.dungeon_load_custom_tile_attr();
        let animated = DUNG_ANIMATED_TILES
            [self.game_state.world.palette_theme.main_tile_theme_index() as usize];
        self.decompress_animated_dungeon_tiles(animated as usize);
        self.dungeon_load_attribute_table();
        self.game_state.world.palette_theme
            .set_misc_sprites_graphics_index(10);
        self.initialize_tilesets();
        // PALETTE_SP6R_INDOORS (0xab1) is read by palette_load_sprite_environment_dungeon
        // off display.palette_buffer, not world.palette_theme. Set the display owner so
        // the immediately-following dungeon_load_palettes() loads the selector-10 sprite
        // environment palette instead of a stale selector.
        self.set_sp6r_indoors(EnvironmentPalette::AmberAndClay as u8);
        self.dungeon_load_palettes();

        let room = self.game_state.world.location.dungeon_room();
        self.game_state.dungeon.room_load
            .set_loading_bg_offsets((room & 0x000f) << 9, (room & 0x0ff0) << 5);
        if room == 0x0104 && self.game_state.inventory.save_progress.progress_flags() & 0x10 != 0 {
            self.dungeon_torch_mut().clear_lights_out_request();
        }
        self.set_and_save_visited_quadrant_flags();

        self.set_color_window_selection(2);
        let mut torch = self.game_state.dungeon.torch.lit_torches() as usize;
        let color_math_control = if self.game_state.dungeon.torch.wants_lights_out() == 0 {
            torch = 3;
            if self.game_state.dungeon.room_load.bg2_properties() == 7 {
                0x32
            } else if self.game_state.dungeon.room_load.bg2_properties() == 4 {
                0x62
            } else {
                0x20
            }
        } else {
            0xb3
        };
        self.set_color_math_control(color_math_control);
        self.dungeon_room_effects_mut()
            .set_fixed_color_plusminus(DUNGEON_LIT_TORCH_COLOR_PLUS[torch]);
        let color_delta = self.game_state.dungeon.room_effects.fixed_color_plusminus();
        self.display_update()
            .dungeon_approach_fixed_color_variable(color_delta);
        self.set_countdown(0x1f);
        self.clear_mosaic_target_level();
        self.set_darkening_or_lightening_screen(2);
        self.clear_overworld_aux_or_main_offset();
        self.follower_link_state_mut().clear_speed_modifier();
        self.follower_link_state_mut().set_button_mask_b_y(0);
        self.follower_link_state_mut().clear_button_b_frames();
        self.dungeon_reset_torch_background_and_player();
        self.link_check_bunny_status();
        self.reset_then_cache_room_entry_properties();
        if self.game_state.sprites.follower_runtime.indicator() == 13 {
            self.follower_state_mut().set_indicator(0);
            self.set_super_bomb_indicator_timer(0);
            self.hud_remove_super_bomb_indicator();
        }
        self.display_update().set_bg_mode(9);
        self.follower_initialize();

        self.sprite_reset_all();
        self.dungeon_reset_sprites();
        self.messaging_state_mut()
            .clear_message_or_sprite_state_cache();
        self.game_state.dungeon.room_runtime.skip_room_tags_once();

        if self.game_state.inventory.save_progress.progress_indicator() == 0
            && self.game_state.inventory.save_progress.progress_flags() & 0x10 == 0
        {
            self.display_update().set_fixed_color_red(0x30);
            self.display_update().set_fixed_color_green(0x50);
            self.display_update().set_fixed_color_blue(0x80);
            self.dungeon_torch_mut().clear_lights_out_requests();
            self.link_tuck_into_bed();
        }

        self.frame_mut().set_saved_module_for_menu(7);
        self.frame_mut().enter_module(7, 15);
        let _ = self.dungeon_load_song_bank_if_needed();
        self.module_pre_dungeon_set_ambient_sfx();
        self.pacing.arm_area_transition_hold();
    }

    pub(super) fn link_check_bunny_status(&mut self) {
        if self.game_state.player.follower_link.handler_state() == 2 {
            let handler_state = if !self.game_state.player.follower_link.is_bunny_mirror() {
                0
            } else if self.game_state.inventory.items.has_moon_pearl() {
                28
            } else {
                23
            };
            self.follower_link_state_mut()
                .set_handler_state(handler_state);
        }
    }

    pub(super) fn reset_then_cache_room_entry_properties(&mut self) {
        self.overworld_mut().map_ui.set_map_state(0);
        self.frame_mut().set_subsubmodule(0);
        self.overworld_mut().transition.clear_screen_transition();
        self.frame_mut().set_submodule(0);
        self.dungeon_environment_mut()
            .clear_water_puzzle_state_changed();
        self.dungeon_environment_mut()
            .clear_movable_block_was_pushed();
        self.cache_camera_properties();
    }

    pub(super) fn module_pre_dungeon_set_ambient_sfx(&mut self) {
        if self.game_state.inventory.save_progress.progress_indicator() < 2 {
            self.signals_mut().set_ambient_sound_effect(5);
            if (self.game_state.dungeon.stair_movement.current_floor() as i8) >= 0
                && self.game_state.world.location.dungeon_room() != 2
                && self.game_state.world.location.dungeon_room() != 18
            {
                self.signals_mut().set_ambient_sound_effect(3);
            }
        }
    }
}
