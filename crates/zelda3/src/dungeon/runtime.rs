//! Module 07 dispatch, player control, camera, and room maintenance.

use super::*;

impl ZeldaState {

    /// ROM: `Mirror_SaveRoomData`
    pub(in crate::zelda_rtl) fn mirror_save_room_data(&mut self) {
        if self.game_state.inventory.save_progress.palace_index_x2() == 0xff {
            self.signals_mut().set_sound_effect_1(60);
            return;
        }
        self.frame_mut().set_submodule(25);
        self.frame_mut().set_subsubmodule(0);
        self.signals_mut().set_sound_effect_1(51);
        self.dungeon_flag_room_data_quadrants();
        self.game_state.inventory.save_dungeon_keys();
    }

    /// ROM: `Dung_TagRoutine_0x00`
    pub(super) fn dung_tag_routine_0x00(&mut self, _k: usize) {

         // RTS, including the empty tag's return.
    }

    pub(in crate::zelda_rtl) fn run_dungeon_submodule(&mut self) {
        match self.game_state.frame.submodule {
            0 => self.module07_00_player_control(),
            1 => self.module07_01_subtile_transition(),
            2 => self.module07_02_supertile_transition(),
            3 => self.module07_03_overlay_change(),
            4 => self.module07_04_unlock_door(),
            5 => self.module07_05_control_shutters(),
            6 => self.module07_06_fat_inter_room_stairs(),
            7 => self.module07_07_falling_transition(),
            8 => self.module07_08_north_intra_room_stairs(),
            9 => self.module07_09_open_cracked_door(),
            10 => self.module07_0a_change_brightness(),
            11 => self.module07_0b_drain_swamp_pool(),
            12 => self.module07_0c_flood_swamp_water(),
            13 => self.module07_0d_flood_dam(),
            14 => self.module07_0e_spiral_stairs(),
            15 => self.module07_0f_landing_wipe(),
            16 => self.module07_10_south_intra_room_stairs(),
            17..=19 => self.module07_11_straight_interroom_stairs(),
            20 => self.module07_14_recover_from_fall(),
            21 => self.module07_15_warp_pad(),
            22 => self.module07_16_update_pegs(),
            23 => self.module07_17_pressure_plate(),
            24 => self.module07_18_rescued_maiden(),
            25 => self.module07_19_mirror_fade(),
            26 => self.module07_1a_room_draw_open_triforce_door_bounce(),
            _ => panic!("invalid dungeon submodule index"),
        }
    }

    pub(in crate::zelda_rtl) fn module07_dungeon(&mut self) {
        self.dungeon_handle_layer_effect();
        self.replay_trace_ram_watch("module07-after-layer-effect");
        self.run_dungeon_submodule();
        self.replay_trace_ram_watch("module07-after-submodule");

        let runs_push_block_handler = !self
            .game_state
            .enhanced_features
            .has(FEATURE_MISC_BUG_FIXES_DUNGEON)
            || self.game_state.frame.main_module == 7;
        if runs_push_block_handler {
            self.game_state.dungeon.object_tracking.clear_misc_object_index();
            self.dungeon_push_block_handler();
            self.replay_trace_ram_watch("module07-after-push-blocks");
            if self.game_state.frame.submodule == 0 {
                self.graphics_load_chr_half_slot();
                self.dungeon_handle_camera();
                self.replay_trace_ram_watch("module07-after-camera");
                if self.game_state.frame.submodule == 0 {
                    self.dungeon_handle_room_tags();
                    self.replay_trace_ram_watch("module07-after-room-tags");
                    if self.game_state.frame.submodule == 0 {
                        self.dungeon_process_torches_and_doors();
                        self.replay_trace_ram_watch("module07-after-torches-doors");
                        if self.game_state.dungeon.room_effects.crush_wall_progress() & 255 != 0 {
                            self.dungeon_clear_away_exploding_wall();
                            self.replay_trace_ram_watch("module07-after-blast-wall");
                        }
                        if self.game_state.player.follower_link.doorway_state() == 0 {
                            self.dungeon_try_screen_edge_transition();
                            self.replay_trace_ram_watch("module07-after-screen-edge");
                        }
                    }
                }
            }
        }

        self.orient_lamp_light_cone();
        self.replay_trace_ram_watch("module07-after-lamp");

        let bg2x = self.game_state.display.ppu_scroll_copy.bg2_h_copy2();
        let bg2y = self.game_state.display.ppu_scroll_copy.bg2_v_copy2();
        let bg1x = self.game_state.display.ppu_scroll_copy.bg1_h_copy2();
        let bg1y = self.game_state.display.ppu_scroll_copy.bg1_v_copy2();

        let bg1_x_offset = self.game_state.world.scroll.bg1_x_offset();
        let bg1_y_offset = self.game_state.world.scroll.bg1_y_offset();
        self.ppu_scroll_mut().set_bg1_bg2_live_and_copy(
            bg2x.wrapping_add(bg1_x_offset),
            bg2y.wrapping_add(bg1_y_offset),
            bg1x.wrapping_add(bg1_x_offset),
            bg1y.wrapping_add(bg1_y_offset),
        );

        let mut bg1x_restore = bg1x;
        let mut bg1y_restore = bg1y;
        if self
            .game_state
            .dungeon
            .room_load
            .header_collision_2_mirror()
            != 0
        {
            bg1x_restore = self
                .game_state
                .display
                .ppu_scroll_copy
                .bg2_h_copy2()
                .wrapping_add(self.game_state.dungeon.moving_floor.floor_x_offset());
            bg1y_restore = self
                .game_state
                .display
                .ppu_scroll_copy
                .bg2_v_copy2()
                .wrapping_add(self.game_state.dungeon.moving_floor.floor_y_offset());
            self.ppu_scroll_mut().set_bg1_h_copy2(bg1x_restore);
            self.ppu_scroll_mut().copy_bg1_live_to_ppu_copy();
            self.ppu_scroll_mut().set_bg1_v_copy2(bg1y_restore);
            self.ppu_scroll_mut().copy_bg1_live_to_ppu_copy();
        }

        self.sprite_dungeon_draw_all_push_blocks();
        self.replay_trace_ram_watch("module07-after-draw-push-blocks");

        self.sprite_main();
        self.replay_trace_ram_watch("module07-after-sprite-main");

        self.ppu_scroll_mut().set_bg2_live(bg2x, bg2y);
        self.ppu_scroll_mut().set_bg1_live(bg1x_restore, bg1y_restore);
        self.link_oam_main();
        self.replay_trace_ram_watch("module07-after-link-oam");

        self.hud_refill_logic();
        self.replay_trace_ram_watch("module07-after-refill");
        self.hud_floor_indicator();
        self.replay_trace_ram_watch("module07-after-floor-indicator");
    }

    pub(in crate::zelda_rtl) fn module07_00_player_control(&mut self) {

         // Spell, immobilization and menu-block gate.
        if (self
            .game_state
            .world
            .transient
            .flag_custom_spell_anim_active()
            | self.game_state.player.follower_link.immobilized_flag()
            | self.game_state.player.follower_link.menu_block_flag())
            == 0
        {
             // Taken BEQ, then pause-button test.
            if self.game_state.player.follower_link.filtered_joypad_h() & 0x10 != 0 {
                 // Clear map state, select pause, publish module, RTS.
                self.overworld_mut().map_ui.set_map_state(0);
                self.frame_mut().set_submodule(1);
                self.frame_mut().save_main_module_for_menu();
                self.frame_mut().set_main_module(14);
                return;
            }
             // Skip pause setup, then map-button test.
            if self.did_press_button_for_map() {
                 // Palace gate.
                if self.game_state.inventory.save_progress.palace_index_x2() != 0xff {
                     // Low room-byte gate.
                    if self.game_state.world.location.dungeon_room_index() != 0 {

                        self.overworld_mut().map_ui.set_map_state(0);
                        self.frame_mut().set_submodule(3);
                        self.frame_mut().save_main_module_for_menu();
                        self.frame_mut().set_main_module(14);
                        return;
                    }
                }
            }
            // Every rejected map gate lands at the same Select check. The ROM
            // leaves $0200 alone on this path; only pause/map entry clears it.

            if self.game_state.player.follower_link.joypad1h_last() & 0x20 != 0 {
                 // Progress gate.
                if self.game_state.inventory.save_progress.progress_indicator() != 0 {
                     // Choice backup, message index, saved module, JSL.
                    self.display_select_menu();
                     // Restore module, select menu, common RTS.
                    return;
                }
            }
             // Taken Select/progress rejection.
            self.replay_trace_ram_watch("module07-before-hud-switch");
            self.hud_handle_item_switch_inputs();
            self.replay_trace_ram_watch("module07-after-hud-switch");
        } else {
             // JMP Link_Main call.
        }

        self.replay_trace_ram_watch("module07-before-link-main");
        self.link_main();
         // RTS after Link_Main returns.
        self.replay_trace_ram_watch("module07-after-link-main");
    }

    pub(in crate::zelda_rtl) fn dungeon_handle_camera(&mut self) {

        // BA31..BA5E executes even when vertical velocity is zero.

        let z = if self.game_state.world.transient.allow_scroll_z() != 0 {

            if self.game_state.player.follower_link.z() != 0xffff {

                self.game_state.player.follower_link.z()
            } else {

                0
            }
        } else {

            0
        };

        let link_y_vel = self.game_state.player.follower_link.y_velocity();
        if link_y_vel != 0 {
            let y = self.game_state.player.follower_link.y().wrapping_sub(z) & 0x01ff;
            let y = y.wrapping_add(12);
            let moving_up = (link_y_vel as i8).is_negative();

            let scrollamt: i16 = if moving_up { -1 } else { 1 };
            let steps = if moving_up {
                (link_y_vel as i8).wrapping_neg() as u8
            } else {
                link_y_vel
            };

            for _step in 0..steps {
                 // Loop velocity/direction test.
                let mut qm = self
                    .game_state
                    .world
                    .transient
                    .vertical_room_bounds_base_index();
                if moving_up {
                     // Compare the low camera limit.
                    if y > self
                        .game_state
                        .world
                        .camera_boundaries
                        .camera_y_coord_scroll_low()
                    {
                         // BCS not taken, BCC taken.

                        continue;
                    }
                     // Taken BCS to room-bound test.
                } else {
                     // Taken direction branch, high limit.
                    if y < self
                        .game_state
                        .world
                        .camera_boundaries
                        .camera_y_coord_scroll_hi()
                    {


                        continue;
                    }
                     // Four INX instructions.
                    qm += 2;
                }

                 // Live BG2 versus selected room bound.
                if self.game_state.display.ppu_scroll_copy.bg2_v_copy2()
                    == self.game_state.world.room_bounds.y_bound(qm)
                {


                    continue;
                }

                 // Update BG2, then test room sentinel.
                let bg2 = self
                    .game_state
                    .display
                    .ppu_scroll_copy
                    .bg2_v_copy2()
                    .wrapping_add(scrollamt as u16);
                self.ppu_scroll_mut().set_bg2_v_copy2(bg2);
                if self.game_state.world.location.dungeon_room() == 0xffff {


                    continue;
                }


                let subpixel = self
                    .game_state
                    .display
                    .ppu_scroll_copy
                    .bg1_v_subpixel()
                    .wrapping_add(0x8000);
                self.ppu_scroll_mut().set_bg1_v_subpixel(subpixel);
                let bg1_delta = (scrollamt >> 1) + i16::from(subpixel & 0x8000 == 0);
                let bg1 = self
                    .game_state
                    .display
                    .ppu_scroll_copy
                    .bg1_v_copy2()
                    .wrapping_add(bg1_delta as u16);
                self.ppu_scroll_mut().set_bg1_v_copy2(bg1);
                let camera_low = self
                    .game_state
                    .world
                    .camera_boundaries
                    .camera_y_coord_scroll_low()
                    .wrapping_add(scrollamt as u16);
                self.camera_mut().set_camera_y_coord_scroll_low(camera_low);
                self.camera_mut().set_camera_y_coord_scroll_hi(camera_low.wrapping_add(2));
                 // DEY : BNE.
            }
        }

         // BAD4..BAE9 horizontal setup and velocity test.
        let link_x_vel = self.game_state.player.follower_link.x_velocity();
        if link_x_vel != 0 {
            let x = (self.game_state.player.follower_link.x() & 0x01ff).wrapping_add(8);
            let moving_left = (link_x_vel as i8).is_negative();

            let scrollamt: i16 = if moving_left { -1 } else { 1 };
            let steps = if moving_left {
                (link_x_vel as i8).wrapping_neg() as u8
            } else {
                link_x_vel
            };

            for _step in 0..steps {

                let mut qm = self
                    .game_state
                    .world
                    .transient
                    .horizontal_room_bounds_base_index();
                if moving_left {

                    if x > self
                        .game_state
                        .world
                        .camera_boundaries
                        .camera_x_coord_scroll_low()
                    {


                        continue;
                    }

                } else {

                    if x < self
                        .game_state
                        .world
                        .camera_boundaries
                        .camera_x_coord_scroll_hi()
                    {


                        continue;
                    }

                    qm += 2;
                }


                if self.game_state.display.ppu_scroll_copy.bg2_h_copy2()
                    == self.game_state.world.room_bounds.x_bound(qm)
                {


                    continue;
                }


                let bg2 = self
                    .game_state
                    .display
                    .ppu_scroll_copy
                    .bg2_h_copy2()
                    .wrapping_add(scrollamt as u16);
                self.ppu_scroll_mut().set_bg2_h_copy2(bg2);
                if self.game_state.world.location.dungeon_room() == 0xffff {


                    continue;
                }


                let subpixel = self
                    .game_state
                    .display
                    .ppu_scroll_copy
                    .bg1_h_subpixel()
                    .wrapping_add(0x8000);
                self.ppu_scroll_mut().set_bg1_h_subpixel(subpixel);
                let bg1_delta = (scrollamt >> 1) + i16::from(subpixel & 0x8000 == 0);
                let bg1 = self
                    .game_state
                    .display
                    .ppu_scroll_copy
                    .bg1_h_copy2()
                    .wrapping_add(bg1_delta as u16);
                self.ppu_scroll_mut().set_bg1_h_copy2(bg1);
                let camera_low = self
                    .game_state
                    .world
                    .camera_boundaries
                    .camera_x_coord_scroll_low()
                    .wrapping_add(scrollamt as u16);
                self.camera_mut().set_camera_x_coord_scroll_low(camera_low);
                self.camera_mut().set_camera_x_coord_scroll_hi(camera_low.wrapping_add(2));

            }
        }

         // BB5F room sentinel test.
        if self.game_state.world.location.dungeon_room() != 0xffff {
            let bg2_properties = self.game_state.dungeon.room_load.bg2_properties();

            if bg2_properties == 0
                || bg2_properties == 2
                || bg2_properties == 3
                || bg2_properties == 4
                || bg2_properties >= 6
            {
                 // Fall through MirrorBg1Bg2Offs.
                self.ppu_scroll_mut().copy_bg2_live_to_bg1_live();
            }
        }
         // SEP : RTS, shared by both tails.
    }

    pub(in crate::zelda_rtl) fn sprite_dungeon_draw_all_push_blocks(&mut self) {

         // Bank setup and the two-slot activity gate.
        if self.game_state.dungeon.object_tracking.changeable_object_index(0)
            | self.game_state.dungeon.object_tracking.changeable_object_index(1) == 0
        {
             // Taken BEQ, PLB, RTL.
            return;
        }
         // LDX #1.
        for i in (0..=1).rev() {

            if self
                .game_state
                .dungeon
                .object_tracking
                .changeable_object_index(i)
                != 0
            {
                 // Select slot, save X, JSR.
                self.sprite_handle_pushed_blocks_one(i);
                 // Restore X after the callee returns.
            }

        }

    }
}
