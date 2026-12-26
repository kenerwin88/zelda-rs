//! Screen-to-screen scroll transitions, camera boundaries, and screen entry finalization.

use super::*;

impl ZeldaState {
    pub(in crate::zelda_rtl) fn overworld_handle_map_scroll(&mut self) {


        let dir = self.screen_transition_direction_bits();
        let _entry = match dir { 1 => 0x02f2a5, 2 => 0x02f2ac, 4 => 0x02f2b3,
            5 | 6 => 0x02f2ba, 8 => 0x02f2c8, 9 | 10 => 0x02f2cf, _ => 0 };


        let dst = match dir {
            1 => {
                let dst = self.check_for_newly_loaded_map_areas_east(0);
                self.clear_screen_transition_direction_bits();
                dst
            }
            2 => {
                let dst = self.check_for_newly_loaded_map_areas_west(0);
                self.clear_screen_transition_direction_bits();
                dst
            }
            4 => {
                let dst = self.check_for_newly_loaded_map_areas_south(0);
                self.clear_screen_transition_direction_bits();
                dst
            }
            5 | 6 => {
                let dst = self.check_for_newly_loaded_map_areas_south(0);
                self.and_screen_transition_direction_bits(3);
                dst
            }
            8 => {
                let dst = self.check_for_newly_loaded_map_areas_north(0);
                self.clear_screen_transition_direction_bits();
                dst
            }
            9 | 10 => {
                let dst = self.check_for_newly_loaded_map_areas_north(0);
                self.and_screen_transition_direction_bits(3);
                dst
            }
            _ => {
                self.set_submodule(0);
                panic!("overworld_handle_map_scroll invalid direction {dir}");
            }
        };
        self.write_overworld_vram_word(dst, 0xffff);
        self.write_overworld_vram_word(dst + 1, 0xffff);
        if dst != 0 {

            self.set_pending_nmi_subroutine(3);
        }

        let screen_transition = self.screen_transition_direction_bits();
        self.set_screen_transition(screen_transition);
    }

    /// ROM: `Overworld_RunScrollTransition`
    pub(in crate::zelda_rtl) fn overworld_run_scroll_transition(&mut self) {
        self.link_handle_moving_animation_full_long_entry();
        self.graphics_incremental_vram_upload();
        let rv = self.overworld_scroll_transition();
        if rv & 0x0f == 0 {
            let direction_bits = self.edge_transition_direction_bits();
            self.set_screen_transition_direction_bits(direction_bits);
            self.overworld_transition_scroll_and_load_map();
            self.clear_screen_transition_direction_bits();
        }
    }

    /// ROM: `Module09_LoadNewSprites`
    pub(in crate::zelda_rtl) fn module09_load_new_sprites(&mut self) {
        if self.screen_transition() == 1 {
            let bg2v = self
                .game_state
                .display
                .ppu_scroll_copy
                .bg2_v_copy2()
                .wrapping_add(2);
            self.set_bg2_y(bg2v);
            let link_y = self.game_state.player.follower_link.y().wrapping_add(2);
            self.follower_link_state_mut().set_y(link_y);
        }
        self.sprite_overworld_reload_all_just_load();
        self.memorized_tile_mut().clear_count();
        if self.game_state.inventory.save_progress.progress_indicator() >= 2
            && self.game_state.frame.submodule != 18
        {
            self.overworld_set_fixed_col_and_scroll();
        }
        self.overworld_start_scroll_transition();
    }

    /// ROM: `Overworld_StartScrollTransition`
    pub(in crate::zelda_rtl) fn overworld_start_scroll_transition(&mut self) {
        self.increment_submodule();
        if self.edge_transition_direction_bits() >= 4 {
            let direction_bits = self.edge_transition_direction_bits();
            self.set_screen_transition_direction_bits(direction_bits);
            self.overworld_transition_scroll_and_load_map();
            self.clear_screen_transition_direction_bits();
        }
    }

    /// ROM: `Overworld_EaseOffScrollTransition`
    pub(in crate::zelda_rtl) fn overworld_ease_off_scroll_transition(&mut self) {
        if self.overworld_map_is_small() {
            let direction_bits = self.edge_transition_direction_bits();
            self.set_screen_transition_direction_bits(direction_bits);
            self.overworld_transition_scroll_and_load_map();
            self.clear_screen_transition_direction_bits();
        }
        self.increment_subsubmodule();
        if self.game_state.frame.subsubmodule < 8 {
            return;
        }
        let dir = self.edge_transition_direction_bits();
        if (dir == 8 || dir == 2) && self.game_state.frame.subsubmodule < 9 {
            return;
        }

        self.set_subsubmodule(0);
        self.set_edge_transition_direction_bits(0);

        if self.overworld_map_is_small() {
            // RAM-resident backup (C reads orange_blue_barrier_state / word_7EC174 /
            // word_7EC176 live): a dungeon visit may legitimately have overwritten
            // the barrier-aliased src_off word.
            let backup = SmallOverworldMap16ScrollBackupState::load_from_ram(&self.ram);
            self.store_overworld_map16_load_state(OverworldMap16LoadState {
                src_off: backup.src_off,
                dst_off: backup.dst_off,
                y_unit: backup.y_unit,
            });
        }
        self.increment_submodule();
        self.follower_disable();
    }

    pub(in crate::zelda_rtl) fn overworld_handle_transitions(&mut self) {
        // $02:A5E1 JSR $A9C4. Complete self body, excluding map scrolling,
        // edge eligibility, room reset, graphics and palette children.


        if self.has_screen_transition_direction_bits() {

            self.overworld_handle_map_scroll();
        }


        let current_area = self.game_state.world.region.current_area_of_player_word();
        let area_half = (self.game_state.world.region.current_area_of_player() >> 1) as usize;
        let bounds = self.overworld_right_bottom_scroll_bound();
        let mut transition: Option<(u8, usize)> = None;

        if self.game_state.player.follower_link.y_velocity() != 0 {

            let dir = self.game_state.player.follower_link.direction() & 12;
            let t = self
                .game_state
                .player
                .follower_link
                .y()
                .wrapping_sub(OVERWORLD_AREA_BASE_Y[area_half]);
            if t < 4 {

                transition = Some((dir, 3));
            } else {

                if t >= bounds {

                    transition = Some((dir, 2));
                }
            }
        }

        if transition.is_none() {

            if self.game_state.player.follower_link.x_velocity() != 0 {

                let dir = self.game_state.player.follower_link.direction() & 3;
                let t = self
                    .game_state
                    .player
                    .follower_link
                    .x()
                    .wrapping_sub(OVERWORLD_AREA_BASE_X[area_half]);
                if t < 6 {

                    transition = Some((dir, 1));
                } else {

                    if t >= bounds.wrapping_add(4) {
                        transition = Some((dir, 0));
                    }
                }
            }
        }

        let Some((dir, y_idx)) = transition else {
            // ROM $02:AA2E

            self.overworld_check_special_switch_area();

            return;
        };


        let expected_dir = [1u8, 2, 4, 8][y_idx];
        let rejected = if expected_dir != dir {
            true
        } else {


            let rejected = self.link_check_for_edge_screen_transition();


            rejected
        };
        if rejected {
            // ROM $02:AA2E
            // JSL/RTS have the same work in either incoming accumulator width.

            self.overworld_check_special_switch_area();

            return;
        }


        self.dungeon_reset_torch_background_and_player_inner();

        let mut map16 = self.overworld_map16_src_off();
        map16 &= SPECIAL_SWITCH_MAP16_MASKS[y_idx];
        let pushed = (current_area.wrapping_add_signed(SPECIAL_SWITCH_AREA_DELTAS[y_idx]) >> 1)
            as usize
            & 0x3f;
        let map16_add = SPECIAL_SWITCH_MAP16_OFFSETS[y_idx * 64 + pushed];
        map16 = map16.wrapping_add(map16_add);
        self.set_overworld_map16_src_off(map16);

        let old_screen = self.game_state.world.location.overworld_screen_index();
        if old_screen == 0x2a {

            self.set_ambient_sound_effect(0x80);
        }


        let new_area = OVERWORLD_AREA_TILEMAP_HEADS[pushed]
            | self.game_state.inventory.save_progress.dark_world_state();
        self.set_overworld_screen(new_area);
        self.set_overworld_area_index(new_area);
        let has_music = if self.game_state.inventory.save_progress.dark_world_state() == 0 {

            true
        } else {

            let has_pearl = self.game_state.inventory.items.moon_pearl() != 0;

            has_pearl
        };
        if has_music {

            let music = self.overworld_config_table().music(new_area as usize);
            if music & 0xf0 == 0 {

                self.set_ambient_sound_effect(5);
            }

            if !self.zelda_is_playing_music_track(music & 0x0f) {

                self.set_music_control(0xf1);
            }
        }


        self.overworld_load_gfx_and_screen_size();

        self.set_submodule(1);
        self.set_edge_transition_direction_bits(dir);
        self.set_screen_transition_direction_bits(dir);
        let dir_enum = self.dir_to_enum(dir as i32) as u8;
        // $02:AAC7 shifts the actual direction until its first set bit.
        let mut remaining = dir;
        loop {

            if remaining & 1 != 0 { break; }

            remaining >>= 1;
        }

        self.set_transition_direction_enum(dir_enum);
        self.set_screen_transition(dir_enum);
        self.set_ow_entrance_value(0);
        // C clears only the LOW byte here (`dung_savegame_info[BIG_ROCK] = 0`, a u8 write),
        // leaving the high byte intact (e.g. 0x0100 stays 0x0100). Clearing the whole u16
        // would blank a live big-rock starting address and then re-project 0 over RAM.
        let big_rock = self
            .game_state
            .dungeon
            .object_tracking
            .big_rock_starting_address();
        self.game_state.dungeon.object_tracking
            .set_big_rock_starting_address(big_rock & 0xff00);
        self.set_transition_counter(0);

        let mosaic = if old_screen & 0x3f == 0 {

            true
        } else {

            let mosaic = self.game_state.world.location.overworld_screen_index() & 0xbf == 0;

            mosaic
        };
        if mosaic {

            self.set_subsubmodule(0);
            self.set_submodule(13);
            self.set_mosaic_copy(0);
            self.clear_mosaic_level();
        } else {

            let sc = self.game_state.world.location.overworld_screen_index() as usize;
            self.overworld_load_palettes(
                self.get_overworld_bg_palette(sc as u8),
                self.overworld_config_table().sprite_palette(sc),
            );

            self.overworld_copy_palettes_to_cache();

        }
    }

    /// ROM: `Overworld_OperateCameraScroll`
    pub(in crate::zelda_rtl) fn overworld_operate_camera_scroll(&mut self) {
        let z = if self.game_state.world.transient.allow_scroll_z() != 0
            && self.game_state.player.follower_link.z() != 0xffff
        {
            self.game_state.player.follower_link.z()
        } else {
            0
        };
        let y = self
            .game_state
            .player
            .follower_link
            .y()
            .wrapping_sub(z)
            .wrapping_add(12);

        let link_y_velocity = self.game_state.player.follower_link.y_velocity();
        if link_y_velocity != 0 {
            let vy = if (link_y_velocity as i8).is_negative() {
                -1
            } else {
                1
            };
            let mut av = if (link_y_velocity as i8).is_negative() {
                (!link_y_velocity).wrapping_add(1)
            } else {
                link_y_velocity
            };
            let mut r4 = 0u16;
            while av != 0 {
                if (link_y_velocity as i8).is_negative() {
                    if y <= self
                        .game_state
                        .world
                        .camera_boundaries
                        .camera_y_coord_scroll_low()
                    {
                        r4 = r4.wrapping_add(self.overworld_camera_boundary_check(6, 0, vy, 0) as u16);
                    }
                } else if y
                    >= self
                        .game_state
                        .world
                        .camera_boundaries
                        .camera_y_coord_scroll_hi()
                {
                    r4 = r4.wrapping_add(self.overworld_camera_boundary_check(6, 2, vy, 0) as u16);
                }
                av = av.wrapping_sub(1);
            }
            self.set_overworld_vertical_scroll_delta(r4);
            let oi = self.game_state.world.region.overlay_index();
            if oi != 0x97 && oi != 0x9d && r4 != 0 {
                let (subp, mut scroll) = if oi == 0xb5 || oi == 0xbe {
                    ((r4 & 3) << 14, r4 >> 2)
                } else {
                    ((r4 & 1) << 15, r4 >> 1)
                };
                if scroll
                    >= if oi == 0xb5 || oi == 0xbe {
                        0x3000
                    } else {
                        0x7000
                    }
                {
                    scroll |= 0xf000;
                }
                self.add_bg1_v_live_subpixel(subp, scroll);
                if self.game_state.world.location.overworld_screen_index() & 0x3f == 0x1b {
                    let bg1 = self.game_state.display.ppu_scroll_copy.bg1_v_copy2();
                    if bg1 <= 0x0600 {
                        self.set_bg1_y(0x0600);
                    } else if bg1 >= 0x06c0 {
                        self.set_bg1_y(0x06c0);
                    }
                }
            }
        }

        let x = self.game_state.player.follower_link.x().wrapping_add(8);
        let link_x_velocity = self.game_state.player.follower_link.x_velocity();
        if link_x_velocity != 0 {
            let vx = if (link_x_velocity as i8).is_negative() {
                -1
            } else {
                1
            };
            let mut ax = if (link_x_velocity as i8).is_negative() {
                (!link_x_velocity).wrapping_add(1)
            } else {
                link_x_velocity
            };
            let mut r4 = 0u16;
            while ax != 0 {
                if (link_x_velocity as i8).is_negative() {
                    if x <= self
                        .game_state
                        .world
                        .camera_boundaries
                        .camera_x_coord_scroll_low()
                    {
                        r4 = r4.wrapping_add(self.overworld_camera_boundary_check(0, 4, vx, 4) as u16);
                    }
                } else if x
                    >= self
                        .game_state
                        .world
                        .camera_boundaries
                        .camera_x_coord_scroll_hi()
                {
                    r4 = r4.wrapping_add(self.overworld_camera_boundary_check(0, 6, vx, 4) as u16);
                }
                ax = ax.wrapping_sub(1);
            }
            self.set_overworld_horizontal_scroll_delta(r4);
            let oi = self.game_state.world.region.overlay_index();
            if oi != 0x97 && oi != 0x9d && r4 != 0 {
                let (subp, mut scroll) = if oi == 0x95 || oi == 0x9e {
                    ((r4 & 3) << 14, r4 >> 2)
                } else {
                    ((r4 & 1) << 15, r4 >> 1)
                };
                if scroll
                    >= if oi == 0x95 || oi == 0x9e {
                        0x3000
                    } else {
                        0x7000
                    }
                {
                    scroll |= 0xf000;
                }
                self.add_bg1_h_live_subpixel(subp, scroll);
            }
        }

        if self.game_state.world.location.overworld_screen_index() != 0x47 {
            if self.game_state.world.region.overlay_index() == 0x9c {
                self.subtract_bg1_v_live_subpixel(0x2000);
                let scroll_delta = self.overworld_vertical_scroll_delta();
                let bg1_v = self
                    .game_state
                    .display
                    .ppu_scroll_copy
                    .bg1_v_copy2()
                    .wrapping_add(scroll_delta);
                self.set_bg1_y(bg1_v);
                self.copy_bg2_h_live_to_bg1_h_live();
            } else if self.game_state.world.region.overlay_index() == 0x97
                || self.game_state.world.region.overlay_index() == 0x9d
            {
                self.add_bg1_v_live_subpixel(0x2000, 0);
                self.add_bg1_h_live_subpixel(0x2000, 0);
            }
        }

        if self.game_state.world.location.dungeon_room() == 0x0181 {
            let bg2v = self.game_state.display.ppu_scroll_copy.bg2_v_copy2() | 0x0100;
            self.set_bg1_y(bg2v);
            self.copy_bg2_h_live_to_bg1_h_live();
        }
    }

    pub(in crate::zelda_rtl) fn overworld_camera_boundary_check(
        &mut self,
        xa: i32,
        ya: i32,
        vd: i32,
        r8: i32,
    ) -> i32 {
        let ya = (ya >> 1) as usize;
        let r8 = (r8 >> 1) as usize;
        let vertical_axis = xa != 0;
        if self
            .game_state
            .display
            .ppu_scroll_copy
            .bg2_copy2_for_axis(vertical_axis)
            == self.game_state.world.room_bounds.packed_bound(ya)
        {
            self.clear_opposed_scroll_counters(ya);
            return 0;
        }
        self.add_bg2_copy2_for_axis_signed(vertical_axis, vd as i16);

        let horizontal = r8 != 0;
        self.add_camera_scroll_for_axis(horizontal, vd as i16);

        let mut value = self
            .game_state
            .world
            .camera_boundaries
            .overworld_scroll_counter_for_axis(ya)
            .wrapping_add(1);
        if (value.wrapping_sub(0x10) as i16) >= 0 {
            value = value.wrapping_sub(0x10);
            self.or_screen_transition_direction_bits(OVERWORLD_SCROLL_DIRECTION_BITS[ya] as u8);
        }
        self.set_opposed_scroll_counter_pair(ya, value);
        vd
    }

    pub(in crate::zelda_rtl) fn overworld_scroll_transition(&mut self) -> i32 {
        self.increment_transition_counter();
        let y = self.screen_transition() as usize;
        let d = OVERWORLD_TRANSITION_SCROLL_DELTAS[y];
        let rv;
        if y < 2 {
            self.set_overworld_vertical_scroll_delta_low(d as u8);
            rv = self
                .game_state
                .display
                .ppu_scroll_copy
                .bg2_v_copy2()
                .wrapping_add_signed(d);
            self.set_bg2_y(rv);
            if self.game_state.world.location.overworld_screen_index() != 0x1b
                && self.game_state.world.location.overworld_screen_index() != 0x5b
            {
                self.set_bg1_y(rv);
            }
            if self.transition_counter() >= OVERWORLD_TRANSITION_PLAYER_MOVE_FRAMES[y] {
                let link_y = self
                    .game_state
                    .player
                    .follower_link
                    .y()
                    .wrapping_add_signed(d);
                self.follower_link_state_mut().set_y(link_y);
            }
            if rv
                != self
                    .game_state
                    .world
                    .camera_boundaries
                    .up_down_scroll_target(y)
            {
                return rv as i32;
            }
            if y == 0 {
                let bg2 = self
                    .game_state
                    .display
                    .ppu_scroll_copy
                    .bg2_v_copy2()
                    .wrapping_sub(2);
                self.set_bg2_y(bg2);
            }
            let link_y = self.game_state.player.follower_link.y() & !7;
            self.follower_link_state_mut().set_y(link_y);
            let camera_hi = link_y
                .wrapping_add_signed(OVERWORLD_TRANSITION_CAMERA_OFFSETS[y])
                .wrapping_add(11);
            self.set_camera_scroll_from_link_for_axis(false, camera_hi);
            self.clear_opposed_scroll_counters(0);
        } else {
            self.set_overworld_horizontal_scroll_delta_low(d as u8);
            rv = self
                .game_state
                .display
                .ppu_scroll_copy
                .bg2_h_copy2()
                .wrapping_add_signed(d);
            self.set_bg2_x(rv);
            if self.game_state.world.location.overworld_screen_index() != 0x1b
                && self.game_state.world.location.overworld_screen_index() != 0x5b
            {
                self.set_bg1_x(rv);
            }
            if self.transition_counter() >= OVERWORLD_TRANSITION_PLAYER_MOVE_FRAMES[y] {
                let link_x = self
                    .game_state
                    .player
                    .follower_link
                    .x()
                    .wrapping_add_signed(d);
                self.follower_link_state_mut().set_x(link_x);
            }
            if rv
                != self
                    .game_state
                    .world
                    .camera_boundaries
                    .up_down_scroll_target(y)
            {
                return rv as i32;
            }
            let link_x = self.game_state.player.follower_link.x() & !7;
            self.follower_link_state_mut().set_x(link_x);
            let camera_hi = link_x
                .wrapping_add_signed(OVERWORLD_TRANSITION_CAMERA_OFFSETS[y])
                .wrapping_add(11);
            self.set_camera_scroll_from_link_for_axis(true, camera_hi);
            self.clear_opposed_scroll_counters(2);
        }

        let area = ((self.game_state.world.region.current_area_of_player_word() >> 1) as i16)
            + OVERWORLD_ADJACENT_AREA_DELTAS[y];
        self.overworld_set_camera_boundaries(
            if self.overworld_is_big_area() { 1 } else { 0 },
            area as i32,
        );
        self.set_flag_overworld_area_changed(1);
        self.increment_submodule();
        self.set_subsubmodule(0);
        self.set_transition_counter(0);
        self.sprite_initialize_slots();
        rv as i32
    }

    /// ROM: `Overworld_FinalizeEntryOntoScreen`
    pub(in crate::zelda_rtl) fn overworld_finalize_entry_onto_screen(&mut self) {
        self.link_handle_moving_animation_full_long_entry();
        let transition_dir = self.transition_direction_enum();
        let mut d: i16 = if transition_dir & 1 != 0 { 2 } else { -2 };
        if transition_dir & 2 != 0 {
            let link_x = self
                .game_state
                .player
                .follower_link
                .x()
                .wrapping_add_signed(d);
            self.follower_link_state_mut().set_x(link_x);
            d = link_x as i16;
        } else {
            let link_y = self
                .game_state
                .player
                .follower_link
                .y()
                .wrapping_add_signed(d);
            self.follower_link_state_mut().set_y(link_y);
            d = link_y as i16;
        }
        if (d & 0x00fe)
            == i16::from(OVERWORLD_ENTRY_SETTLE_COORDINATES[usize::from(transition_dir)])
        {
            self.set_submodule(0);
            self.set_subsubmodule(0);
            let m = self
                .overworld_config_table()
                .music(self.game_state.world.location.overworld_screen_index() as usize);
            self.set_ambient_sound_effect(m >> 4);
            if self.game_state.system_signals.current_music_control() == 0xf1 {
                self.set_music_control(m & 0x0f);
            }
        }
        self.overworld_operate_camera_scroll();
        if self.has_screen_transition_direction_bits() {
            self.overworld_handle_map_scroll();
        }
    }

    /// ROM: `Overworld_Func1F`
    pub(in crate::zelda_rtl) fn overworld_func1f(&mut self) {
        self.link_handle_moving_animation_full_long_entry();
        let transition_dir = self.transition_direction_enum();
        let vel: i8 = if transition_dir & 1 != 0 { 1 } else { -1 };
        if transition_dir & 2 != 0 {
            let link_x = self
                .game_state
                .player
                .follower_link
                .x()
                .wrapping_add_signed(vel as i16);
            self.follower_link_state_mut().set_x(link_x);
            self.follower_link_state_mut().set_x_velocity(vel as u8);
        } else {
            let link_y = self
                .game_state
                .player
                .follower_link
                .y()
                .wrapping_add_signed(vel as i16);
            self.follower_link_state_mut().set_y(link_y);
            self.follower_link_state_mut().set_y_velocity(vel as u8);
        }
        if self.decrement_overworld_transition_countdown() == 0 {
            self.set_main_module(9);
            self.set_subsubmodule(0);
            self.set_submodule(0);
        }
        self.overworld_operate_camera_scroll();
    }

    /// ROM: `Module08_02_LoadAndAdvance`
    pub(in crate::zelda_rtl) fn module08_02_load_and_advance(&mut self) {
        self.overworld_load_and_build_screen();
        self.set_main_module(16);
        self.set_submodule(0);
        self.set_subsubmodule(0);
    }
}
