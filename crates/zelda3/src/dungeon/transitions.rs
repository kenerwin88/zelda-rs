//! Room scrolling, edge transitions, warps, and graphics handoffs.

use super::*;

impl ZeldaState {
    /// ROM: `ResetTransitionPropsAndAdvance_ResetInterface`
    pub(in crate::zelda_rtl) fn reset_transition_props_and_advance_reset_interface(&mut self) {
        self.overworld_mut().map_ui.set_map_state(0);
        self.reset_transition_props_and_advance_submodule();
    }

    pub(super) fn reset_transition_props_and_advance_submodule(&mut self) {
         // $8CAC-$8CCD, through the darkness branch.
        self.clear_mosaic_level_word();
        self.set_darkening_or_lightening_screen(0);
        self.set_countdown(0);
        self.set_mosaic_target_level(31);
        self.game_state.dungeon.room_runtime.clear_reserved_gfx_config();
        self.dungeon_torch_mut().clear_lit_torches();
        if self.game_state.dungeon.torch.dungeon_dark_with_lantern() {
            self.set_color_window_selection(0x02);
            self.set_color_math_control(0xb3);
        }
         // SEP; STZ darkness; JSR cleanup.
        self.dungeon_torch_mut().clear_dungeon_dark_with_lantern();
        self.dungeon_reset_torch_background_and_player_inner();
         // JSR palette cache.
        self.overworld_copy_palettes_to_cache();
         // INC state; RTS.
        self.frame_mut().increment_subsubmodule();
    }

    /// ROM: `RoomBounds_AddX_A`
    pub(super) fn room_bounds_add_x_a(&mut self) {
        self.room_bounds_mut().add_x_bounds_a(0x0100);
    }

    /// ROM: `RoomBounds_AddX_B`
    pub(super) fn room_bounds_add_x_b(&mut self) {
        self.room_bounds_mut().add_x_bounds_b(0x0200);
    }

    /// ROM: `RoomBounds_SubX_B`
    pub(super) fn room_bounds_sub_x_b(&mut self) {
        self.room_bounds_mut().add_x_bounds_b(0xfe00);
    }

    /// ROM: `RoomBounds_SubX_A`
    pub(super) fn room_bounds_sub_x_a(&mut self) {
        self.room_bounds_mut().add_x_bounds_a(0xff00);
    }

    /// ROM: `RoomBounds_AddY_A`
    pub(super) fn room_bounds_add_y_a(&mut self) {
        self.room_bounds_mut().add_y_bounds_a(0x0100);
    }

    /// ROM: `RoomBounds_AddY_B`
    pub(super) fn room_bounds_add_y_b(&mut self) {
        self.room_bounds_mut().add_y_bounds_b(0x0200);
    }

    /// ROM: `RoomBounds_SubY_B`
    pub(super) fn room_bounds_sub_y_b(&mut self) {
        self.room_bounds_mut().add_y_bounds_b(0xfe00);
    }

    /// ROM: `RoomBounds_SubY_A`
    pub(super) fn room_bounds_sub_y_a(&mut self) {
        self.room_bounds_mut().add_y_bounds_a(0xff00);
    }

    /// ROM: `AdjustQuadrantAndCamera_right`
    pub(in crate::zelda_rtl) fn adjust_quadrant_and_camera_right(&mut self) {
        self.follower_link_state_mut().toggle_quadrant_x();
        self.dungeon_adjust_quadrant();
        self.room_bounds_add_x_a();
        self.set_and_save_visited_quadrant_flags();
    }

    /// ROM: `AdjustQuadrantAndCamera_left`
    pub(in crate::zelda_rtl) fn adjust_quadrant_and_camera_left(&mut self) {
        self.follower_link_state_mut().toggle_quadrant_x();
        self.dungeon_adjust_quadrant();
        self.room_bounds_sub_x_a();
        self.set_and_save_visited_quadrant_flags();
    }

    /// ROM: `AdjustQuadrantAndCamera_down`
    pub(in crate::zelda_rtl) fn adjust_quadrant_and_camera_down(&mut self) {
        self.follower_link_state_mut().toggle_quadrant_y();
        self.dungeon_adjust_quadrant();
        self.room_bounds_add_y_a();
        self.set_and_save_visited_quadrant_flags();
    }

    /// ROM: `AdjustQuadrantAndCamera_up`
    pub(in crate::zelda_rtl) fn adjust_quadrant_and_camera_up(&mut self) {
        self.follower_link_state_mut().toggle_quadrant_y();
        self.dungeon_adjust_quadrant();
        self.room_bounds_sub_y_a();
        self.set_and_save_visited_quadrant_flags();
    }

    /// ROM: `Dungeon_AdjustQuadrant`
    pub(super) fn dungeon_adjust_quadrant(&mut self) {
        let quadrant_y = self.game_state.player.follower_link.quadrant_y();
        let quadrant_x = self.game_state.player.follower_link.quadrant_x();
        // dung_layout_and_starting_quadrant is owned solely by DungeonRoomParserState
        // (it is a uint16 set by the room-object parser, C dungeon.c:2661); the low
        // byte feeds the composite key (C dungeon.c:8239).
        let layout = self
            .game_state
            .dungeon
            .room_parser
            .room_layout_and_starting_quadrant() as u8;
        self.game_state.dungeon.room_load
            .update_layout_quadrant_key(layout, quadrant_y, quadrant_x);
    }

    /// ROM: `Dungeon_AdjustForRoomLayout`
    pub(super) fn dungeon_adjust_for_room_layout(&mut self) {
        self.dungeon_adjust_quadrant();

        let flags =
            LAYOUT_QUADRANT_FLAGS[self.game_state.dungeon.room_load.layout_quadrant_key() as usize];
        let horizontal_mask = self.game_state.player.follower_link.quadrant_x_mask();
        let vertical_mask = self.game_state.player.follower_link.quadrant_y_mask();
        let blast_wall_x_open = self.game_state.dungeon.room_effects.blast_wall_x_open();
        let blast_wall_y_open = self.game_state.dungeon.room_effects.blast_wall_y_open();
        self.world_update().apply_dungeon_layout_quadrant_fullsize(
            flags,
            horizontal_mask,
            vertical_mask,
            blast_wall_x_open,
            blast_wall_y_open,
        );
        let reset_xy_flags = self.game_state.dungeon.door_setup.reset_xy_check_flags();

        self.apply_reset_xy_quadrant_overrides(reset_xy_flags);
        if crate::debug_env::var_os!("ZELDA3_DEBUG_QUADRANT").is_some() {
            eprintln!(
                "[QUADRANT-LAYOUT] host={} room={:#x} key={:#x} quad_y={:#x} flags={:#x} x_mask={:#x} y_mask={:#x} quad_x={:#x} blast=({},{}) reset_xy={:#x}",
                self.frame_ctr_dbg,
                self.game_state.world.location.dungeon_room(),
                self.game_state.dungeon.room_load.layout_quadrant_key(),
                self.game_state.player.follower_link.quadrant_y(),
                flags,
                horizontal_mask,
                vertical_mask,
                self.game_state.player.follower_link.quadrant_x(),
                blast_wall_x_open,
                blast_wall_y_open,
                reset_xy_flags,
            );
        }
    }

    /// ROM: `Dung_SaveDataForCurrentRoom`
    pub(super) fn dung_save_data_for_current_room(&mut self) {
        let saved = (self.game_state.dungeon.savegame_state.savegame_state_bits() >> 4)
            | (self.game_state.dungeon.doors.opened_doors() & 0xf000)
            | self.game_state.dungeon.room_load.quadrants_visited();
        let room = self.game_state.world.location.dungeon_room() as usize;
        self.set_saved_room_flags(room, saved);
    }

    pub(super) fn save_quadrants_to_sram(&mut self) {
        let room = self.game_state.world.location.dungeon_room() as usize;
        let saved =
            self.saved_room_flags(room) | self.game_state.dungeon.room_load.quadrants_visited();
        self.set_saved_room_flags(room, saved);
    }

    /// ROM: `Dung_HandleExitToOverworld`
    pub(super) fn dung_handle_exit_to_overworld(&mut self) {
        self.game_state.inventory.save_dungeon_keys();
        self.save_quadrants_to_sram();
        self.frame_mut().set_saved_module_for_menu(8);
        self.frame_mut().enter_module(15, 0);
        self.frame_mut().set_subsubmodule(0);
        self.dungeon_reset_torch_background_and_player_inner();
    }

    /// ROM: `Dungeon_FlagRoomData_Quadrants`
    pub(in crate::zelda_rtl) fn dungeon_flag_room_data_quadrants(&mut self) {
        let player_quadrant_y = self.game_state.player.follower_link.quadrant_y();
        let player_quadrant_x = self.game_state.player.follower_link.quadrant_x();
        let index = self
            .game_state
            .world
            .transient
            .dungeon_quadrant_visit_index(player_quadrant_y, player_quadrant_x);
        self.game_state.dungeon.room_load
            .or_quadrants_visited(DUNGEON_QUADRANT_VISITING_FLAGS[index]);
        self.dung_save_data_for_current_room();
    }

    /// ROM: `DungeonTransition_AdjustCamera_X`
    pub(super) fn dungeon_transition_adjust_camera_x(&mut self, arg: u8) {
        let index = arg as usize * 2;
        self.camera_mut().set_left_right_scroll_target(
            DUNGEON_TRANSITION_ADJUST_CAMERA_X_UP_DOWN_SCROLL_VALUES[index],
        );
        self.camera_mut().set_left_right_scroll_target_end(
            DUNGEON_TRANSITION_ADJUST_CAMERA_X_UP_DOWN_SCROLL_VALUES[index + 1],
        );
    }

    /// ROM: `DungeonTransition_AdjustCamera_Y`
    pub(super) fn dungeon_transition_adjust_camera_y(&mut self, arg: u8) {
        let index = arg as usize;
        self.camera_mut().set_up_down_scroll_target(
            DUNGEON_TRANSITION_ADJUST_CAMERA_Y_UP_DOWN_SCROLL_VALUES[index],
        );
        self.camera_mut().set_up_down_scroll_target_end(
            DUNGEON_TRANSITION_ADJUST_CAMERA_Y_UP_DOWN_SCROLL_VALUES[index + 1],
        );
    }

    /// ROM: `HandleEdgeTransition_AdjustCameraBoundaries`
    pub(super) fn handle_edge_transition_adjust_camera_boundaries(&mut self, arg: u8) {
        self.overworld_mut().transition.set_screen_transition(arg);
        if self.game_state.player.follower_link.direction() & 3 != 0 {
            let mut index = if self.game_state.player.follower_link.direction() & 1 != 0 {
                0
            } else {
                2
            };
            if self.game_state.player.follower_link.quadrant_x() != 0 {
                index += 1;
            }
            self.camera_mut().set_camera_x_coord_scroll_low(
                HANDLE_EDGE_TRANSITION_ADJUST_CAMERA_BOUNDARIES_CAMERA_X_BOUNDS[index],
            );
            self.camera_mut().set_camera_x_coord_scroll_hi(
                HANDLE_EDGE_TRANSITION_ADJUST_CAMERA_BOUNDARIES_CAMERA_X_BOUNDS[index]
                    .wrapping_add(2),
            );
        } else {
            let mut index = if self.game_state.player.follower_link.direction() & 4 != 0 {
                0
            } else {
                2
            };
            if self.game_state.player.follower_link.quadrant_y() != 0 {
                index += 1;
            }
            self.camera_mut().set_camera_y_coord_scroll_low(
                HANDLE_EDGE_TRANSITION_ADJUST_CAMERA_BOUNDARIES_CAMERA_Y_BOUNDS[index],
            );
            self.camera_mut().set_camera_y_coord_scroll_hi(
                HANDLE_EDGE_TRANSITION_ADJUST_CAMERA_BOUNDARIES_CAMERA_Y_BOUNDS[index]
                    .wrapping_add(2),
            );
        }
    }

    /// ROM: `Dungeon_StartInterRoomTrans_Left`
    pub(super) fn dungeon_start_inter_room_trans_left(&mut self) {
        assert_eq!(self.game_state.frame.submodule, 0);
        let quadrant_x = self.follower_link_state_mut().toggle_quadrant_x();
        self.dungeon_adjust_quadrant();
        self.room_bounds_sub_x_a();
        self.dung_save_data_for_current_room();
        self.dungeon_transition_adjust_camera_x(quadrant_x ^ 1);
        self.handle_edge_transition_adjust_camera_boundaries(3);
        self.frame_mut().set_submodule(1);
        if self.game_state.player.follower_link.quadrant_x() != 0 {
            self.room_bounds_sub_x_b();
            let previous_room = self.game_state.world.location.dungeon_room_index();
            self.game_state.dungeon.room_tracking
                .set_room_index_prev(previous_room);
            if self.game_state.player.follower_link.tile_below() & 0xcf == 0x89 {
                let room = self.game_state.dungeon.header.travel_destination(3);
                self.set_dungeon_room_index(room);
                self.dungeon_adjust_for_teleport_doors(
                    self.game_state
                        .world
                        .location
                        .dungeon_room_index()
                        .wrapping_add(1),
                    0xff,
                );
            } else {
                if self.game_state.world.location.dungeon_room_index()
                    != self.game_state.dungeon.room_tracking.room_index2()
                {
                    let previous_room = self.game_state.dungeon.room_tracking.room_index2();
                    self.game_state.dungeon.room_tracking
                        .set_room_index_prev(previous_room);
                    self.dungeon_adjust_after_spiral_stairs();
                }
                self.decrement_dungeon_room_index_by(1);
            }
            self.finish_super_tile_transition_room_side_effects();
        }
        self.set_room_transitioning_flags(0);
        self.update_quadrant_fullsize_y_after_transition();
    }

    /// ROM: `Dung_StartInterRoomTrans_Left_Plus`
    pub(in crate::zelda_rtl) fn dung_start_inter_room_trans_left_plus(&mut self) {
        let x = self.game_state.player.follower_link.x().wrapping_sub(8);
        self.follower_link_state_mut().set_x(x);
        self.dungeon_start_inter_room_trans_left();
    }

    /// ROM: `Dungeon_StartInterRoomTrans_Right`
    pub(super) fn dungeon_start_inter_room_trans_right(&mut self) {
        assert_eq!(self.game_state.frame.submodule, 0);
        let quadrant_x = self.follower_link_state_mut().toggle_quadrant_x();
        self.dungeon_adjust_quadrant();
        self.room_bounds_add_x_a();
        self.dung_save_data_for_current_room();
        self.dungeon_transition_adjust_camera_x(quadrant_x);
        self.handle_edge_transition_adjust_camera_boundaries(2);
        self.frame_mut().set_submodule(1);
        if self.game_state.player.follower_link.quadrant_x() == 0 {
            self.room_bounds_add_x_b();
            let previous_room = self.game_state.world.location.dungeon_room_index();
            self.game_state.dungeon.room_tracking
                .set_room_index_prev(previous_room);
            if self.game_state.player.follower_link.tile_below() & 0xcf == 0x89 {
                let room = self.game_state.dungeon.header.travel_destination(4);
                self.set_dungeon_room_index(room);
                self.dungeon_adjust_for_teleport_doors(
                    self.game_state
                        .world
                        .location
                        .dungeon_room_index()
                        .wrapping_sub(1),
                    1,
                );
            } else {
                if self.game_state.world.location.dungeon_room_index()
                    != self.game_state.dungeon.room_tracking.room_index2()
                {
                    let previous_room = self.game_state.dungeon.room_tracking.room_index2();
                    self.game_state.dungeon.room_tracking
                        .set_room_index_prev(previous_room);
                    self.dungeon_adjust_after_spiral_stairs();
                }
                self.increment_dungeon_room_index_by(1);
            }
            self.finish_super_tile_transition_room_side_effects();
        }
        self.set_room_transitioning_flags(0);
        self.update_quadrant_fullsize_y_after_transition();
    }

    /// ROM: `Dungeon_StartInterRoomTrans_Up`
    pub(in crate::zelda_rtl) fn dungeon_start_inter_room_trans_up(&mut self) {
        assert_eq!(self.game_state.frame.submodule, 0);
        let quadrant_y = self.follower_link_state_mut().toggle_quadrant_y();
        self.dungeon_adjust_quadrant();
        self.room_bounds_sub_y_a();
        self.dung_save_data_for_current_room();
        self.dungeon_transition_adjust_camera_y(quadrant_y ^ 2);
        self.handle_edge_transition_adjust_camera_boundaries(1);
        self.frame_mut().set_submodule(1);
        if self.game_state.player.follower_link.quadrant_y() != 0 {
            self.room_bounds_sub_y_b();
            let previous_room = self.game_state.world.location.dungeon_room_index();
            self.game_state.dungeon.room_tracking
                .set_room_index_prev(previous_room);
            if self.game_state.player.follower_link.tile_below() == 0x8e {
                self.dung_handle_exit_to_overworld();
                return;
            }
            if self.game_state.world.location.dungeon_room_index() == 0 {
                self.game_state.inventory.save_dungeon_keys();
                self.frame_mut().enter_module(25, 0);
                self.frame_mut().set_subsubmodule(0);
                return;
            }
            // B86E branches past adjustment when the room indices match.
            // The C translation inverted this condition; follow the ROM.
            if self.game_state.dungeon.room_tracking.room_index2()
                != self.game_state.world.location.dungeon_room_index()
            {
                let previous_room = self.game_state.dungeon.room_tracking.room_index2();
                self.game_state.dungeon.room_tracking
                    .set_room_index_prev(previous_room);
                self.dungeon_adjust_after_spiral_stairs();
            }
            self.decrement_dungeon_room_index_by(0x10);
            self.finish_super_tile_transition_room_side_effects();
        }
        self.set_room_transitioning_flags(0);
        self.update_quadrant_fullsize_x_after_transition();
    }

    /// ROM: `Dungeon_StartInterRoomTrans_Down`
    pub(super) fn dungeon_start_inter_room_trans_down(&mut self) {
        assert_eq!(self.game_state.frame.submodule, 0);
        let quadrant_y = self.follower_link_state_mut().toggle_quadrant_y();
        self.dungeon_adjust_quadrant();
        self.room_bounds_add_y_a();
        self.dung_save_data_for_current_room();
        self.dungeon_transition_adjust_camera_y(quadrant_y);
        self.handle_edge_transition_adjust_camera_boundaries(0);
        self.frame_mut().set_submodule(1);
        if self.game_state.player.follower_link.quadrant_y() == 0 {
            self.room_bounds_add_y_b();
            let previous_room = self.game_state.world.location.dungeon_room_index();
            self.game_state.dungeon.room_tracking
                .set_room_index_prev(previous_room);
            if self.game_state.player.follower_link.tile_below() == 0x8e {
                self.dung_handle_exit_to_overworld();
                return;
            }
            if self.game_state.world.location.dungeon_room_index()
                != self.game_state.dungeon.room_tracking.room_index2()
            {
                let previous_room = self.game_state.dungeon.room_tracking.room_index2();
                self.game_state.dungeon.room_tracking
                    .set_room_index_prev(previous_room);
                self.dungeon_adjust_after_spiral_stairs();
            }
            self.increment_dungeon_room_index_by(0x10);
            self.finish_super_tile_transition_room_side_effects();
        }
        self.set_room_transitioning_flags(0);
        self.update_quadrant_fullsize_x_after_transition();
    }

    fn finish_super_tile_transition_room_side_effects(&mut self) {
        self.frame_mut().set_submodule(2);
        if self.game_state.world.transient.room_transitioning_flags() & 1 != 0 {
            self.follower_link_state_mut().toggle_lower_level_state();
            self.follower_link_state_mut().mirror_lower_level_state();
        }
        if self.game_state.world.transient.room_transitioning_flags() & 2 != 0 {
            self.game_state.inventory.save_progress.xor_palace_index_x2(2);
        }
    }

    fn update_quadrant_fullsize_x_after_transition(&mut self) {
        let flags =
            LAYOUT_QUADRANT_FLAGS[self.game_state.dungeon.room_load.layout_quadrant_key() as usize];
        let mask = self.game_state.player.follower_link.quadrant_x_mask();
        let blast_wall_x_open = self.game_state.dungeon.room_effects.blast_wall_x_open();
        self.world_update()
            .apply_dungeon_layout_horizontal_fullsize(flags, mask, blast_wall_x_open);
    }

    fn update_quadrant_fullsize_y_after_transition(&mut self) {
        let flags =
            LAYOUT_QUADRANT_FLAGS[self.game_state.dungeon.room_load.layout_quadrant_key() as usize];
        let mask = self.game_state.player.follower_link.quadrant_y_mask();
        let blast_wall_y_open = self.game_state.dungeon.room_effects.blast_wall_y_open();
        if crate::debug_env::var_os!("ZELDA3_DEBUG_QUADRANT").is_some() {
            eprintln!(
                "[QUADRANT] host={} room={:#x} key={:#x} quad_y={:#x} flags={:#x} y_mask={:#x} quad_x={:#x} blast_y={} -> fullsize_y={}",
                self.frame_ctr_dbg,
                self.game_state.world.location.dungeon_room(),
                self.game_state.dungeon.room_load.layout_quadrant_key(),
                self.game_state.player.follower_link.quadrant_y(),
                flags,
                mask,
                self.game_state.player.follower_link.quadrant_x(),
                blast_wall_y_open,
                u8::from(blast_wall_y_open || flags & mask == 0) * 2,
            );
        }
        self.world_update()
            .apply_dungeon_layout_vertical_fullsize(flags, mask, blast_wall_y_open);
    }

    /// ROM: `HandleEdgeTransitionMovementEast_RightBy8`
    pub(in crate::zelda_rtl) fn handle_edge_transition_movement_east_right_by8(&mut self) {
        let x = self.game_state.player.follower_link.x().wrapping_add(8);
        self.follower_link_state_mut().set_x(x);
        self.dungeon_start_inter_room_trans_right();
    }

    /// ROM: `HandleEdgeTransitionMovementSouth_DownBy16`
    pub(in crate::zelda_rtl) fn handle_edge_transition_movement_south_down_by16(&mut self) {
        let y = self.game_state.player.follower_link.y().wrapping_add(16);
        self.follower_link_state_mut().set_y(y);
        self.dungeon_start_inter_room_trans_down();
    }

    /// ROM: `Module07_15_WarpPad`
    pub(in crate::zelda_rtl) fn module07_15_warp_pad(&mut self) {
        if self.game_state.frame.subsubmodule >= 3 {
            self.graphics_incremental_vram_upload();
            self.dungeon_load_attribute_selectable();
        }
        match self.game_state.frame.subsubmodule {
            0 => self.reset_transition_props_and_advance_reset_interface(),
            1 => self.module07_15_01_apply_mosaic_and_filter(),
            2 => self.dungeon_initialize_room_from_special(),
            3 => self.dungeon_transition_load_sprite_gfx(),
            4 => self.module07_15_04_sync_room_props_and_build_overlay(),
            5 => self.dungeon_inter_room_trans_state4(),
            6 => self.dungeon_inter_room_trans_not_dark_room(),
            7 => self.dungeon_inter_room_trans_state4(),
            8 => self.dungeon_inter_room_trans_not_dark_room(),
            9 => self.dungeon_inter_room_trans_state4(),
            10 => self.dungeon_inter_room_trans_not_dark_room(),
            11 => self.dungeon_inter_room_trans_state4(),
            12 => self.dungeon_staircase14(),
            13 => self.module07_15_0e_fade_in_from_warp(),
            14 => self.module07_15_0f_finalize_and_cache_entry(),
            other => panic!("invalid Module07_15_WarpPad subsubmodule_index {other}"),
        }
    }

    /// ROM: `Dung_TagRoutine_TrapdoorsUp`
    pub(super) fn dung_tag_routine_trapdoors_up(&mut self) {
        if self.game_state.dungeon.environment.trapdoors_down() != 0 {
            self.dungeon_environment_mut().clear_trapdoors_down();
            self.game_state.dungeon.doors.clear_current_door_pos();
            self.game_state.dungeon.doors.clear_door_animation_step();
            self.signals_mut().set_sound_effect_2(0x1b);
            self.frame_mut().set_submodule(5);
        }
    }

    pub(in crate::zelda_rtl) fn calculate_transition_landing(&mut self) -> u8 {
        let mut pos = ((self.game_state.player.follower_link.y().wrapping_add(12) & 0x01f8) << 3)
            | ((self.game_state.player.follower_link.x().wrapping_add(8) & 0x01f8) >> 3);
        pos |= self
            .game_state
            .player
            .follower_link
            .lower_level_tilemap_offset();

        let tile = self
            .game_state
            .dungeon
            .bg2_attributes
            .bg2_tile(pos as usize);
        let result = tile.transition_landing();
        self.game_state.dungeon.room_runtime.set_landing_class(result);
        result
    }

    pub(super) fn mirror_bg1_bg2_offs(&mut self) {
        let h = self.game_state.display.ppu_scroll_copy.bg2_h_copy2();
        let v = self.game_state.display.ppu_scroll_copy.bg2_v_copy2();
        self.ppu_scroll_mut().set_bg1_live(h, v);
    }

    /// ROM: `Dungeon_InterRoomTrans_State13`
    pub(in crate::zelda_rtl) fn dungeon_inter_room_trans_state13(&mut self) {
        if self.game_state.dungeon.torch.any_lights_out_request() != 0 {
            self.apply_palette_filter_bounce();
        }
        self.dungeon_intra_room_trans_state5();
    }

    /// ROM: `Module07_01_SubtileTransition`
    pub(in crate::zelda_rtl) fn module07_01_subtile_transition(&mut self) {
        self.follower_link_state_mut()
            .cache_previous_position_from_current();
        self.link_handle_moving_animation_full_long_entry();
        match self.game_state.frame.subsubmodule {
            0 => self.dungeon_transition_subtile_prep_transition(),
            1 => self.dungeon_transition_subtile_apply_filter(),
            2 => self.dungeon_transition_subtile_reset_shutters(),
            3 => self.dungeon_transition_scroll_room(),
            4 => self.dungeon_transition_find_subtile_landing(),
            5 => self.dungeon_intra_room_trans_state5(),
            6 => self.dungeon_transition_subtile_apply_filter(),
            7 => self.dungeon_transition_subtile_trigger_shutters(),
            _ => panic!("invalid dungeon subtile transition index"),
        }
    }

    /// ROM: `Module07_02_SupertileTransition`
    pub(in crate::zelda_rtl) fn module07_02_supertile_transition(&mut self) {
        self.follower_link_state_mut()
            .cache_previous_position_from_current();
        if self.game_state.frame.subsubmodule != 0 {
            if self.game_state.frame.subsubmodule >= 7 {
                self.graphics_incremental_vram_upload();
            }
            self.dungeon_load_attribute_selectable();
        }
        self.link_handle_moving_animation_full_long_entry();
        match self.game_state.frame.subsubmodule {
            0 => self.module07_02_00_initialize_transition(),
            1 => self.module07_02_01_load_next_room(),
            2 => self.module07_02_faded_filter(),
            3 => self.dungeon_inter_room_trans_state3(),
            4 => self.dungeon_inter_room_trans_state4(),
            5 => self.dungeon_inter_room_trans_not_dark_room(),
            6 => self.dungeon_inter_room_trans_state4(),
            7 => self.dungeon_inter_room_trans_state7(),
            8 => self.dungeon_transition_scroll_room(),
            9 => self.dungeon_inter_room_trans_state9(),
            10 => self.dungeon_inter_room_trans_state10(),
            11 => self.dungeon_inter_room_trans_state9(),
            12 => self.dungeon_inter_room_trans_state12(),
            13 => self.dungeon_inter_room_trans_state13(),
            14 => self.module07_02_faded_filter(),
            15 => self.dungeon_inter_room_trans_state15(),
            _ => panic!("invalid dungeon supertile transition index"),
        }
    }

    /// ROM: `Module07_02_00_InitializeTransition`
    pub(super) fn module07_02_00_initialize_transition(&mut self) {
        let bak = self
            .game_state
            .dungeon
            .torch
            .dungeon_dark_with_lantern_raw();
        self.reset_transition_props_and_advance_submodule();
        self.dungeon_torch_mut()
            .set_dungeon_dark_with_lantern_raw(bak);
    }

    /// ROM: `Module07_02_01_LoadNextRoom`
    pub(super) fn module07_02_01_load_next_room(&mut self) {
        self.dungeon_load_room();
        self.reset_star_tile_graphics();
        self.load_trans_aux_gfx_sprite();
        self.frame_mut().increment_subsubmodule();
        self.overworld_mut().map_ui.set_map_state(0);
        let dungeon_room_index = self.game_state.world.location.dungeon_room_index();
        self.game_state.dungeon.room_tracking
            .set_room_index2(dungeon_room_index);
        self.dungeon_reset_sprites();
        if !self.game_state.dungeon.torch.dungeon_dark_with_lantern() {
            self.mirror_bg1_bg2_offs();
        }
        self.dungeon_torch_mut().clear_dungeon_dark_with_lantern();
    }

    /// ROM: `Dungeon_InterRoomTrans_State3`
    pub(super) fn dungeon_inter_room_trans_state3(&mut self) {
        if self.game_state.dungeon.torch.any_lights_out_request() != 0 {
            self.display_update().set_sub_screen_layers(0);
        }
        self.dungeon_adjust_for_room_layout();
        self.load_new_sprite_gfx_set();
        self.mirror_bg1_bg2_offs();
        self.water_flood_build_one_quadrant_for_vram();
        self.frame_mut().increment_subsubmodule();
    }

    /// ROM: `Dungeon_InterRoomTrans_State10`
    pub(super) fn dungeon_inter_room_trans_state10(&mut self) {
        if self.game_state.dungeon.torch.any_lights_out_request() != 0 {
            self.apply_palette_filter_bounce();
        }
        self.dungeon_inter_room_trans_not_dark_room();
    }

    /// ROM: `Dungeon_SpiralStaircase11`
    pub(super) fn dungeon_spiral_staircase11(&mut self) {
        self.apply_palette_filter_bounce();
        self.water_flood_build_one_quadrant_for_vram();
        self.frame_mut().increment_subsubmodule();
    }

    /// ROM: `Dungeon_InterRoomTrans_notDarkRoom`
    pub(in crate::zelda_rtl) fn dungeon_inter_room_trans_not_dark_room(&mut self) {
        self.water_flood_build_one_quadrant_for_vram();
        self.frame_mut().increment_subsubmodule();
    }

    /// ROM: `Dungeon_InterRoomTrans_State9`
    pub(in crate::zelda_rtl) fn dungeon_inter_room_trans_state9(&mut self) {
        if self.game_state.dungeon.torch.any_lights_out_request() != 0 {
            self.apply_palette_filter_bounce();
        }
        self.dungeon_inter_room_trans_state4();
    }

    /// ROM: `Dungeon_SpiralStaircase12`
    pub(super) fn dungeon_spiral_staircase12(&mut self) {
        self.apply_palette_filter_bounce();
        self.dungeon_prepare_next_room_quadrant_upload();
        self.frame_mut().increment_subsubmodule();
    }

    /// ROM: `Dungeon_InterRoomTrans_State4`
    pub(super) fn dungeon_inter_room_trans_state4(&mut self) {
        self.dungeon_prepare_next_room_quadrant_upload();
        self.frame_mut().increment_subsubmodule();
    }

    /// ROM: `Dungeon_InterRoomTrans_State12`
    pub(super) fn dungeon_inter_room_trans_state12(&mut self) {
        if self.game_state.frame.submodule == 2 {
            if self.overworld().map_ui.map_state() != 5 {
                return;
            }
            self.subtile_transition_calculate_landing();
            if self.game_state.dungeon.torch.any_lights_out_request() != 0 {
                self.apply_palette_filter_bounce();
            }
        }
        self.frame_mut().increment_subsubmodule();
        self.dungeon_reset_torch_background_and_player();
    }

    /// ROM: `Dungeon_Staircase14`
    pub(super) fn dungeon_staircase14(&mut self) {
        self.frame_mut().increment_subsubmodule();
        self.dungeon_reset_torch_background_and_player();
    }

    /// ROM: `Dungeon_InterRoomTrans_State7`
    pub(super) fn dungeon_inter_room_trans_state7(&mut self) {
        self.mirror_bg1_bg2_offs();
        if self.game_state.world.location.dungeon_room() != 54
            && self.game_state.world.location.dungeon_room() != 56
        {
            let y = if SPIRAL_SUBSCREEN_LAYER_BY_BG2
                [self.game_state.dungeon.room_load.bg2_properties() as usize]
                != 0
            {
                0x0116
            } else {
                0x0016
            };
            let tm_ts = self.game_state.display.main_screen_layers as u16
                | ((self.game_state.display.sub_screen_layers as u16) << 8);
            if y != tm_ts
                && (self.game_state.display.main_screen_layers == 0x17
                    || (self.game_state.display.main_screen_layers
                        | self.game_state.display.sub_screen_layers)
                        != 0x17)
            {
                self.set_main_screen_layers(y as u8);
                self.display_update().set_sub_screen_layers((y >> 8) as u8);
            }
        }
        self.dungeon_transition_run_filtering();
    }

    /// ROM: `DungeonTransition_FindSubtileLanding`
    pub(super) fn dungeon_transition_find_subtile_landing(&mut self) {
        self.dungeon_reset_torch_background_and_player_inner();
        self.subtile_transition_calculate_landing();
        self.frame_mut().increment_subsubmodule();
        let room = self.game_state.world.location.dungeon_room() as usize;
        let visited = self.game_state.dungeon.room_load.quadrants_visited();
        self.add_saved_room_flags(room, visited);
    }

    pub(super) fn subtile_transition_calculate_landing(&mut self) {
        let st = self.overworld().transition.screen_transition();
        let mut a = self.calculate_transition_landing();

        if a == 2 {
            a = 1;
        }

        if a == 4 {
            a = 2;
        }

        let index = a as usize + self.overworld().transition.screen_transition() as usize * 5;
        let mut v = STAIRCASE_LANDING_COORDINATES[index];
        if v < 0 {
            v = v.wrapping_add(8);
        } else {
            v = v.wrapping_sub(8);
        }

        if st & 2 != 0 {
            self.follower_link_state_mut().set_x_low(v as u8);
        } else {
            self.follower_link_state_mut().set_y_low(v as u8);
        }
        self.follower_link_state_mut().set_visibility_status(0);
    }

    /// ROM: `Dungeon_IntraRoomTrans_State5`
    pub(super) fn dungeon_intra_room_trans_state5(&mut self) {
        self.link_handle_moving_animation_full_long_entry();
        if !self.dungeon_transition_move_link_out_door() {
            return;
        }
        if self.game_state.dungeon.room_runtime.landing_class_is_pit() {
            self.follower_link_state_mut().clear_doorway_state();
        }
        self.follower_link_state_mut()
            .set_force_move_any_direction(0);
        self.game_state.dungeon.room_runtime.clear_landing_class();
        self.overworld_mut().transition.clear_screen_transition();
        self.frame_mut().increment_subsubmodule();
    }

    /// ROM: `DungeonTransition_MoveLinkOutDoor`
    pub(super) fn dungeon_transition_move_link_out_door(&mut self) -> bool {
        // $02:C191..C1E4: complete direction/coordinate update and carry return.

        let index = self.game_state.dungeon.room_runtime.landing_class() as usize
            + self.overworld().transition.screen_transition() as usize * 5;
        let target = STAIRCASE_LANDING_COORDINATES[index] as u8;
        let step = if self.overworld().transition.screen_transition() & 1 != 0 {
            (-2i16) as u16
        } else {
            2
        };

        if self.overworld().transition.screen_transition() & 2 == 0 {
            let y = self.game_state.player.follower_link.y().wrapping_add(step);
            self.follower_link_state_mut().set_y(y);
            

            (y as u8 & 0xfe) == target
        } else {
            let x = self.game_state.player.follower_link.x().wrapping_add(step);
            self.follower_link_state_mut().set_x(x);
            

            (x as u8 & 0xfe) == target
        }
    }

    /// ROM: `DungeonTransition_Subtile_PrepTransition`
    pub(super) fn dungeon_transition_subtile_prep_transition(&mut self) {
        self.set_darkening_or_lightening_screen_word(0);
        self.set_countdown_word(0);
        self.set_mosaic_target_level(31);
        self.game_state.dungeon.room_runtime.clear_reserved_gfx_config();
        self.dungeon_environment_mut()
            .clear_somaria_block_switch_counter();
        self.dungeon_environment_mut()
            .clear_water_puzzle_state_changed();
        self.frame_mut().increment_subsubmodule();
    }

    /// ROM: `DungeonTransition_Subtile_ApplyFilter`
    pub(super) fn dungeon_transition_subtile_apply_filter(&mut self) {
        if self.game_state.dungeon.torch.wants_lights_out() == 0 {
            self.frame_mut().increment_subsubmodule();
            return;
        }
        self.apply_palette_filter_bounce();
        if self.game_state.display.palette_filter.countdown() != 0 {
            self.apply_palette_filter_bounce();
        }
    }

    /// ROM: `DungeonTransition_Subtile_ResetShutters`
    pub(super) fn dungeon_transition_subtile_reset_shutters(&mut self) {
        self.dungeon_environment_mut().set_trapdoors_down_low(0);
        self.game_state.dungeon.doors.set_door_animation_step_low(7);
        let bak = self.game_state.frame.submodule;
        self.operate_shutter_doors();
        self.frame_mut().set_submodule(bak);
        self.set_countdown(31);
        self.clear_mosaic_target_level();
        self.frame_mut().increment_subsubmodule();
    }

    /// ROM: `DungeonTransition_Subtile_TriggerShutters`
    pub(super) fn dungeon_transition_subtile_trigger_shutters(&mut self) {
        self.reset_then_cache_room_entry_properties();
        if self.game_state.dungeon.environment.trapdoors_down_low() == 0 {
            self.dungeon_environment_mut().set_trapdoors_down_low(1);
            self.game_state.dungeon.doors.clear_current_door_pos();
            self.game_state.dungeon.doors.clear_door_animation_step();
            self.frame_mut().set_submodule(5);
        }
    }

    /// ROM: `DungeonTransition_RunFiltering`
    pub(super) fn dungeon_transition_run_filtering(&mut self) {
        if self.game_state.dungeon.torch.any_lights_out_request() != 0 {
            let torch = if self.game_state.dungeon.torch.wants_lights_out() != 0 {
                self.game_state.dungeon.torch.lit_torches() as usize
            } else {
                3
            };
            self.dungeon_room_effects_mut()
                .set_fixed_color_plusminus(DUNGEON_LIT_TORCH_COLOR_PLUS[torch]);
            let color_delta = self.game_state.dungeon.room_effects.fixed_color_plusminus();
            self.display_update()
                .dungeon_approach_fixed_color_variable(color_delta);
            self.clear_mosaic_target_level();
        }
        self.dungeon_handle_translucency_and_palette();
    }

    /// ROM: `Module07_02_FadedFilter`
    pub(in crate::zelda_rtl) fn module07_02_faded_filter(&mut self) {
        if self.game_state.dungeon.torch.any_lights_out_request() != 0 {
            self.apply_palette_filter_bounce();
            if self.game_state.display.palette_filter.countdown() != 0 {
                self.apply_palette_filter_bounce();
            }
        } else {
            self.frame_mut().increment_subsubmodule();
        }
    }

    /// ROM: `Dungeon_InterRoomTrans_State15`
    pub(in crate::zelda_rtl) fn dungeon_inter_room_trans_state15(&mut self) {
        self.reset_then_cache_room_entry_properties();
        if self.game_state.dungeon.environment.trapdoors_down_low() == 0
            && (self.game_state.world.location.dungeon_room_index() != 172
                || self.game_state.dungeon.savegame_state.savegame_state_bits() & 0x3000 != 0)
        {
            self.dungeon_environment_mut().set_trapdoors_down_low(1);
            // C writes `ram[DUNG_CUR_DOOR_POS_DUNGEON] = 0` as a byte here (0x68e only),
            // leaving the high byte 0x68f intact (a stale leftover).
            self.game_state.dungeon.doors.clear_current_door_pos_low_byte();
            self.game_state.dungeon.doors.set_door_animation_step_low(0);
            self.frame_mut().set_submodule(5);
        }
        self.dungeon_play_music_if_defeated();
    }

    /// ROM: `DungeonTransition_LoadSpriteGFX`
    pub(in crate::zelda_rtl) fn dungeon_transition_load_sprite_gfx(&mut self) {
        self.load_new_sprite_gfx_set();
        self.dungeon_reset_sprites();
        self.dungeon_transition_run_filtering();
    }

    /// ROM: `Module07_04_UnlockDoor`
    pub(in crate::zelda_rtl) fn module07_04_unlock_door(&mut self) {
        self.dungeon_opening_locked_door_combined(false);
    }

    /// ROM: `Module07_03_OverlayChange`
    pub(in crate::zelda_rtl) fn module07_03_overlay_change(&mut self) {
        // $01:B83E: the cursor distinguishes fresh drawing from resumed
        // attribute/DMA work. The drawing, DMA and attribute bodies own
        // their instructions, including the drawing child's cursor advance.

        let overlay_index = self.game_state.dungeon.room_load.overlay_to_load() as usize;
        let overlay_offs = self.asset_u16(49, overlay_index) as usize;
        let overlay_data = self
            .asset_raw(48)
            .expect("missing dungeon room overlay asset")
            .to_vec();
        let overlay = &overlay_data[overlay_offs..];
        if self.game_state.dungeon.room_load.load_ptr_offset() == 0 {
            self.game_state.dungeon.room_load.set_draw_height_indicator_word(0);
            self.dungeon_draw_room_overlay(overlay);

            self.game_state.dungeon.room_load.set_load_ptr_offset(0);
            self.game_state.dungeon.room_load.set_draw_height_indicator_word(0);
        }

        let mut dst_pos = 0usize;
        let mut offset = usize::from(self.game_state.dungeon.room_load.load_ptr_offset());
        loop {
            let marker = overlay[offset] as u16 | ((overlay[offset + 1] as u16) << 8);
            if marker == 0xffff {
                break;
            }

            let p =
                ((overlay[offset] as u16 >> 2) | ((overlay[offset + 1] as u16 >> 2) << 6)) as usize;
            offset += 3;
            self.game_state.dungeon.room_load.set_load_ptr_offset(offset as u16);
            dst_pos = self.dungeon_prep_overlay_dma_next_prep(dst_pos, (p * 2) as u16);

            self.dungeon_update().dungeon_draw_room_overlay_apply(p);

        }

        self.terminate_overworld_tile_upload_words(dst_pos);
        self.request_nmi_copy_packets();
        self.frame_mut().set_submodule(0);
    }

    /// ROM: `Module07_05_ControlShutters`
    pub(in crate::zelda_rtl) fn module07_05_control_shutters(&mut self) {
        self.operate_shutter_doors();
    }

    /// ROM: `Module07_06_FatInterRoomStairs`
    pub(in crate::zelda_rtl) fn module07_06_fat_inter_room_stairs(&mut self) {
        if self.game_state.frame.subsubmodule >= 3 {
            self.dungeon_load_attribute_selectable();
        }
        if self.game_state.frame.subsubmodule >= 13 {
            self.graphics_incremental_vram_upload();
            if self
                .game_state
                .dungeon
                .stair_movement
                .staircase_move_counter()
                == 0
            {
                self.module07_06_fat_inter_room_stairs_dispatch();
                return;
            }
            if self
                .game_state
                .dungeon
                .stair_movement
                .staircase_move_counter()
                == 0x10
            {
                self.follower_link_state_mut().set_speed_modifier(2);
            }
            self.game_state.dungeon.stair_movement
                .decrement_staircase_move_counter();
            let direction = if self.game_state.dungeon.stair_movement.staircase_index() & 4 != 0 {
                4
            } else {
                8
            };
            self.follower_link_state_mut().set_direction(direction);
            self.link_handle_velocity();
            self.dungeon_handle_camera();
        }

        self.link_handle_moving_animation_full_long_entry();
        self.module07_06_fat_inter_room_stairs_dispatch();
    }

    /// ROM: `Module07_06_FatInterRoomStairs_dispatch`
    fn module07_06_fat_inter_room_stairs_dispatch(&mut self) {
        match self.game_state.frame.subsubmodule {
            0 => self.reset_transition_props_and_advance_reset_interface(),
            1 => {
                self.apply_palette_filter_bounce();
                if self.game_state.display.palette_filter.countdown() != 0 {
                    self.apply_palette_filter_bounce();
                }
            }
            2 => self.dungeon_initialize_room_from_special(),
            3 => self.dungeon_transition_trigger_bgc34_update_and_advance(),
            4 => self.dungeon_transition_trigger_bgc56_update_and_advance(),
            5 => self.dungeon_transition_load_sprite_gfx(),
            6 => self.dungeon_transition_adjust_for_fat_stair_scroll(),
            7 => self.dungeon_inter_room_trans_state4(),
            8 => self.dungeon_inter_room_trans_not_dark_room(),
            9 => self.dungeon_inter_room_trans_state4(),
            10 => self.dungeon_spiral_staircase11(),
            11 => self.dungeon_spiral_staircase12(),
            12 => self.dungeon_spiral_staircase11(),
            13 => self.dungeon_spiral_staircase12(),
            14 => self.dungeon_double_apply_and_increment_grayscale(),
            15 => self.dungeon_staircase14(),
            16 => {
                if (self
                    .game_state
                    .display
                    .palette_filter
                    .darkening_or_lightening_screen()
                    | self.game_state.display.palette_filter.countdown())
                    == 0
                    && self.overworld().map_ui.map_state() == 5
                {
                    self.reset_then_cache_room_entry_properties();
                }
            }
            _ => panic!("invalid fat inter-room stair index"),
        }
    }

    /// ROM: `Dungeon_InitializeRoomFromSpecial`
    pub(super) fn dungeon_initialize_room_from_special(&mut self) {
        self.dungeon_adjust_after_spiral_stairs();
        self.dungeon_load_room();
        self.reset_star_tile_graphics();
        self.load_trans_aux_gfx();
        self.dungeon_load_custom_tile_attr();
        let dungeon_room_index = self.game_state.world.location.dungeon_room_index();
        self.game_state.dungeon.room_tracking
            .set_room_index2(dungeon_room_index);
        self.follower_initialize();
        self.frame_mut().increment_subsubmodule();
    }

    /// ROM: `DungeonTransition_AdjustForFatStairScroll`
    pub(super) fn dungeon_transition_adjust_for_fat_stair_scroll(&mut self) {
        self.mirror_bg1_bg2_offs();
        self.dungeon_adjust_for_room_layout();
        let mut ts = SPIRAL_SUBSCREEN_LAYER_BY_BG2
            [self.game_state.dungeon.room_load.bg2_properties() as usize];
        let mut tm = 0x16;
        if ts < 0 {
            tm = 0x17;
            ts = 0;
        }
        self.set_main_screen_layers(tm);
        self.display_update().set_sub_screen_layers(ts as u8);

        self.follower_link_state_mut().set_speed_modifier(1);
        if self.game_state.dungeon.stair_movement.staircase_index() & 4 != 0 {
            self.game_state.dungeon.stair_movement.decrement_current_floor();
            self.game_state.dungeon.stair_movement
                .set_staircase_move_counter(32);
            self.signals_mut().set_sound_effect_1(0x19);
        } else {
            self.game_state.dungeon.stair_movement.increment_current_floor();
            self.game_state.dungeon.stair_movement
                .set_staircase_move_counter(48);
            self.signals_mut().set_sound_effect_1(0x17);
        }
        self.signals_mut().set_sound_effect_2(0x24);
        self.dungeon_play_blip_and_cache_quadrant_visits();
        self.dungeon_inter_room_trans_not_dark_room();
    }

    /// ROM: `DungeonTransition_ScrollRoom`
    pub(super) fn dungeon_transition_scroll_room(&mut self) {
        self.overworld_mut().transition.increment_transition_counter();
        let i = self.overworld().transition.screen_transition() as usize;
        self.scroll_mut().set_bg1_offsets(0, 0);
        let delta = DUNGEON_TRANSITION_SCROLL_DELTAS[i] as i16 as u16;

        let t = if i >= 2 {
            let t = self
                .game_state
                .display
                .ppu_scroll_copy
                .bg2_h_copy2()
                .wrapping_add(delta)
                & !1;
            self.ppu_scroll_mut().set_bg2_h_copy2(t);
            self.ppu_scroll_mut().set_bg1_h_copy2(t);
            if self.transition_counter() >= DUNGEON_TRANSITION_PLAYER_MOVE_FRAMES[i] {
                let x = self.game_state.player.follower_link.x().wrapping_add(delta);
                self.follower_link_state_mut().set_x(x);
            }
            t
        } else {
            let t = self
                .game_state
                .display
                .ppu_scroll_copy
                .bg2_v_copy2()
                .wrapping_add(delta)
                & !1;
            self.ppu_scroll_mut().set_bg2_v_copy2(t);
            self.ppu_scroll_mut().set_bg1_v_copy2(t);
            if self.transition_counter() >= DUNGEON_TRANSITION_PLAYER_MOVE_FRAMES[i] {
                let y = self.game_state.player.follower_link.y().wrapping_add(delta);
                self.follower_link_state_mut().set_y(y);
            }
            t
        };

        if (t & 0x01fc)
            == self
                .game_state
                .world
                .camera_boundaries
                .up_down_scroll_target(i)
        {
            self.set_and_save_visited_quadrant_flags();
            self.frame_mut().increment_subsubmodule();
            self.overworld_mut().transition.set_transition_counter(0);
            if self.game_state.frame.submodule == 2 {
                self.water_flood_build_one_quadrant_for_vram();
            }
        }
    }

    /// ROM: `DungeonTransition_TriggerBGC34UpdateAndAdvance`
    pub(in crate::zelda_rtl) fn dungeon_transition_trigger_bgc34_update_and_advance(&mut self) {
        self.prep_trans_aux_gfx();
        self.request_graphics_upload(GraphicsUpload::BackgroundSheets3And4);
        self.set_core_update_disable_flag(9);
        self.frame_mut().increment_subsubmodule();
    }

    /// ROM: `DungeonTransition_TriggerBGC56UpdateAndAdvance`
    pub(super) fn dungeon_transition_trigger_bgc56_update_and_advance(&mut self) {
        self.request_graphics_upload(GraphicsUpload::BackgroundSheets5And6);
        self.set_core_update_disable_flag(10);
        self.frame_mut().increment_subsubmodule();
    }

    /// ROM: `Dungeon_TryScreenEdgeTransition`
    pub(in crate::zelda_rtl) fn dungeon_try_screen_edge_transition(&mut self) {
         // REP, Y-velocity test.
        let mut dir = None;

        if self.game_state.player.follower_link.y_velocity() != 0 {
             // Axis direction, masked Y, north comparison.
            let y = self.game_state.player.follower_link.y() & 0x01ff;
            if y < 4 {
                dir = Some(3);
            } else {
                 // South comparison.
                if y >= 476 {
                    dir = Some(2);
                }
            }
        }

        if dir.is_none() {
             // X-velocity test.
            if self.game_state.player.follower_link.x_velocity() != 0 {
                 // Axis direction, masked X, west comparison.
                let x = self.game_state.player.follower_link.x() & 0x01ff;
                if x < 8 {
                    dir = Some(1);
                } else {
                     // East comparison.
                    if x >= 489 {
                        dir = Some(0);
                    }
                }
            }
        }

        let Some(dir) = dir else {
             // Shared SEP : RTS.
            return;
        };

         // SEP : JSL predicate.
        let blocked = self.player_update().check_for_edge_screen_transition();
         // BCS after the predicate returns.
        if blocked {
        } else {
             // Main-module gate.
            if self.game_state.frame.main_module == 7 {
                self.dungeon_handle_edge_transition_movement(dir);
                self.game_state
                    .frame
                    .dungeon_finish_screen_edge_after_movement();
            }
        }

    }

    /// ROM: `Dungeon_HandleEdgeTransitionMovement`
    pub(super) fn dungeon_handle_edge_transition_movement(&mut self, dir: u8) {
        self.follower_link_state_mut().mask_direction(
            DUNGEON_HANDLE_EDGE_TRANSITION_MOVEMENT_LIMIT_DIRECTION_ON_ONE_AXIS[dir as usize],
        );
        match dir {
            0 => self.dungeon_start_inter_room_trans_right(),
            1 => self.dungeon_start_inter_room_trans_left(),
            2 => self.dungeon_start_inter_room_trans_down(),
            3 => self.dungeon_start_inter_room_trans_up(),
            _ => unreachable!(),
        }
    }

    /// ROM: `Dungeon_AdjustAfterSpiralStairs`
    pub(in crate::zelda_rtl) fn dungeon_adjust_after_spiral_stairs(&mut self) {
        // Straight-line $02:A2F0..A37B; all byte-high adjustments, no children.

        let room = self.game_state.world.location.dungeon_room();
        let prev = self
            .game_state
            .dungeon
            .room_tracking
            .previous_room_index_word();
        let xd = ((room & 0x000f) as i32 - (prev & 0x000f) as i32) * 0x200;
        self.add_dungeon_room_delta_x(xd as i16 as u16);

        let yd = (((room & 0x00f0) >> 4) as i32 - ((prev & 0x00f0) >> 4) as i32) * 0x200;
        self.add_dungeon_room_delta_y(yd as i16 as u16);
    }

    /// ROM: `Dungeon_AdjustForTeleportDoors`
    pub(super) fn dungeon_adjust_for_teleport_doors(&mut self, room: u8, flag: u8) {
        self.game_state.dungeon.room_tracking
            .set_room_index2_word(room as u16);
        self.game_state.dungeon.room_tracking
            .set_previous_room_index_word(room as u16);

        let link_x_hi = self.game_state.player.follower_link.x() >> 8;
        let xx = ((room & 0x0f) as u16)
            .wrapping_mul(2)
            .wrapping_sub(link_x_hi)
            .wrapping_add(flag as u16);
        self.add_dungeon_room_delta_x(xx << 8);

        let link_y_hi = self.game_state.player.follower_link.y() >> 8;
        let yy = (((room & 0xf0) >> 3) as u16).wrapping_sub(link_y_hi);
        self.add_dungeon_room_delta_y(yy << 8);

        let y_hi = (self.game_state.player.follower_link.y() >> 8) as u8;
        for i in 0..20 {
            self.tagalong_slot_mut(i).set_y_high(y_hi);
        }
    }

    fn add_dungeon_room_delta_x(&mut self, delta: u16) {
        let link_x = self.game_state.player.follower_link.x().wrapping_add(delta);
        self.follower_link_state_mut().set_x(link_x);
        self.ppu_scroll_mut().add_bg2_h_copy2(delta);
        for index in 0..4 {
            let value = self
                .game_state
                .world
                .room_bounds
                .x_bound(index)
                .wrapping_add(delta);
            self.room_bounds_mut().set_x_bound(index, value);
        }
    }

    fn add_dungeon_room_delta_y(&mut self, delta: u16) {
        let link_y = self.game_state.player.follower_link.y().wrapping_add(delta);
        self.follower_link_state_mut().set_y(link_y);
        self.ppu_scroll_mut().add_bg2_v_copy2(delta);
        for index in 0..4 {
            let value = self
                .game_state
                .world
                .room_bounds
                .y_bound(index)
                .wrapping_add(delta);
            self.room_bounds_mut().set_y_bound(index, value);
        }
    }
}

impl crate::game_state::FrameState {
    pub(super) fn dungeon_finish_screen_edge_after_movement(&mut self) {
        // Recheck after movement (which can exit the dungeon).
        if self.main_module == 7 {
            self.set_submodule(2);
        }
    }
}
