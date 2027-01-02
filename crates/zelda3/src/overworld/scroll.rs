//! Screen-to-screen scroll transitions, camera boundaries, and screen entry finalization.

use super::*;

impl ZeldaState {
    pub(in crate::zelda_rtl) fn overworld_handle_map_scroll(&mut self) {
        let bits = self.overworld().transition.direction_bits();
        let Some((direction, remaining)) = ScrollDirection::next_scroll(bits) else {
            self.frame_mut().set_submodule(0);
            panic!("overworld_handle_map_scroll invalid direction {bits}");
        };
        let dst = self.scroll_new_map_area(direction);
        if remaining == 0 {
            self.overworld_mut().transition.clear_direction_bits();
        } else {
            self.overworld_mut().transition.and_direction_bits(3);
        }
        self.write_overworld_vram_word(dst, 0xffff);
        self.write_overworld_vram_word(dst + 1, 0xffff);
        if dst != 0 {
            self.request_graphics_upload(GraphicsUpload::OverworldScroll);
        }

        let screen_transition = self.overworld().transition.direction_bits();
        self.overworld_mut()
            .transition
            .set_screen_transition(screen_transition);
    }

    /// ROM: `Overworld_RunScrollTransition`
    pub(in crate::zelda_rtl) fn overworld_run_scroll_transition(&mut self) {
        self.link_handle_moving_animation_full_long_entry();
        self.graphics_incremental_vram_upload();
        let rv = self.overworld_scroll_transition();
        if rv & 0x0f == 0 {
            let direction_bits = self.overworld().transition.edge_direction_bits();
            self.overworld_mut()
                .transition
                .set_direction_bits(direction_bits);
            self.overworld_transition_scroll_and_load_map();
            self.overworld_mut().transition.clear_direction_bits();
        }
    }

    /// ROM: `Module09_LoadNewSprites`
    pub(in crate::zelda_rtl) fn module09_load_new_sprites(&mut self) {
        if self.overworld().transition.screen_transition() == ScrollDirection::South as u8 {
            let bg2v = self
                .game_state
                .display
                .ppu_scroll_copy
                .bg2_v_copy2()
                .wrapping_add(2);
            self.ppu_scroll_mut().set_bg2_v_copy2(bg2v);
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
        self.frame_mut().increment_submodule();
        if self.overworld().transition.edge_direction_bits() >= 4 {
            let direction_bits = self.overworld().transition.edge_direction_bits();
            self.overworld_mut()
                .transition
                .set_direction_bits(direction_bits);
            self.overworld_transition_scroll_and_load_map();
            self.overworld_mut().transition.clear_direction_bits();
        }
    }

    /// ROM: `Overworld_EaseOffScrollTransition`
    pub(in crate::zelda_rtl) fn overworld_ease_off_scroll_transition(&mut self) {
        if self.overworld_map_is_small() {
            let direction_bits = self.overworld().transition.edge_direction_bits();
            self.overworld_mut()
                .transition
                .set_direction_bits(direction_bits);
            self.overworld_transition_scroll_and_load_map();
            self.overworld_mut().transition.clear_direction_bits();
        }
        self.frame_mut().increment_subsubmodule();
        let duration =
            ScrollDirection::from_bits(self.overworld().transition.edge_direction_bits())
                .map_or(8, ScrollDirection::ease_frames);
        if self.game_state.frame.subsubmodule < duration {
            return;
        }

        self.frame_mut().set_subsubmodule(0);
        self.overworld_mut().transition.set_edge_direction_bits(0);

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
        self.frame_mut().increment_submodule();
        self.sprite_update().follower_disable();
    }

    pub(in crate::zelda_rtl) fn overworld_handle_transitions(&mut self) {
        if self.overworld().transition.has_direction_bits() {
            self.overworld_handle_map_scroll();
        }

        let current_area = self.game_state.world.region.current_area_of_player_word();
        let area_half = (self.game_state.world.region.current_area_of_player() >> 1) as usize;
        let bounds = self.overworld().screen_size.right_bottom_bound_word();
        let player = &self.game_state.player.follower_link;
        // Vertical boundaries take precedence, even if the facing check fails.
        let mut edge = None;
        if player.y_velocity() != 0 {
            let y = player.y().wrapping_sub(OVERWORLD_AREA_BASE_Y[area_half]);
            let vertical = player.direction() & 12;
            if y < 4 {
                edge = Some((ScrollDirection::North, vertical));
            } else if y >= bounds {
                edge = Some((ScrollDirection::South, vertical));
            }
        }
        if edge.is_none() && player.x_velocity() != 0 {
            let x = player.x().wrapping_sub(OVERWORLD_AREA_BASE_X[area_half]);
            let horizontal = player.direction() & 3;
            if x < 6 {
                edge = Some((ScrollDirection::West, horizontal));
            } else if x >= bounds.wrapping_add(4) {
                edge = Some((ScrollDirection::East, horizontal));
            }
        }
        let Some((direction, dir)) = edge else {
            self.overworld_check_special_switch_area();
            return;
        };
        if direction.bits() != dir || self.player_update().check_for_edge_screen_transition() {
            self.overworld_check_special_switch_area();
            return;
        }
        // Special switch tables run east to north, opposite the camera tables.
        let edge_index = dir.trailing_zeros() as usize;
        self.dungeon_reset_torch_background_and_player_inner();

        let mut map16 = self.overworld_map16_src_off();
        map16 &= SPECIAL_SWITCH_MAP16_MASKS[edge_index];
        let pushed = (current_area.wrapping_add_signed(SPECIAL_SWITCH_AREA_DELTAS[edge_index]) >> 1)
            as usize
            & 0x3f;
        let map16_add = SPECIAL_SWITCH_MAP16_OFFSETS[edge_index * 64 + pushed];
        map16 = map16.wrapping_add(map16_add);
        self.set_overworld_map16_src_off(map16);

        let old_screen = self.game_state.world.location.overworld_screen_index();
        if old_screen == 0x2a {
            self.signals_mut().set_ambient_sound_effect(0x80);
        }

        let new_area = OVERWORLD_AREA_TILEMAP_HEADS[pushed]
            | self.game_state.inventory.save_progress.dark_world_state();
        self.set_overworld_screen(new_area);
        self.region_mut().set_overworld_area_index(new_area);
        let has_music = if self.game_state.inventory.save_progress.dark_world_state() == 0 {
            true
        } else {
            

            self.game_state.inventory.items.moon_pearl() != 0
        };
        if has_music {
            let music = self
                .game_state
                .world
                .overworld_config_table()
                .music(new_area as usize);
            if music & 0xf0 == 0 {
                self.signals_mut().set_ambient_sound_effect(5);
            }

            if !self.zelda_is_playing_music_track(music & 0x0f) {
                self.signals_mut().set_music_control(0xf1);
            }
        }

        self.overworld_load_gfx_and_screen_size();

        self.frame_mut().set_submodule(1);
        self.overworld_mut().transition.set_edge_direction_bits(dir);
        self.overworld_mut().transition.set_direction_bits(dir);
        self.overworld_mut()
            .transition
            .set_direction_enum(direction as u8);
        self.overworld_mut()
            .transition
            .set_screen_transition(direction as u8);
        self.region_mut().set_ow_entrance_value(0);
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
        self.overworld_mut().transition.set_transition_counter(0);

        let mosaic = if old_screen & 0x3f == 0 {
            true
        } else {
            

            self.game_state.world.location.overworld_screen_index() & 0xbf == 0
        };
        if mosaic {
            self.frame_mut().set_subsubmodule(0);
            self.frame_mut().set_submodule(13);
            self.display_update().set_mosaic_copy(0);
            self.clear_mosaic_level();
        } else {
            let sc = self.game_state.world.location.overworld_screen_index() as usize;
            self.overworld_load_palettes(
                self.get_overworld_bg_palette(sc as u8),
                self.game_state
                    .world
                    .overworld_config_table()
                    .sprite_palette(sc),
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

        let vy = self.game_state.player.follower_link.y_velocity_signed();
        if vy != 0 {
            let direction = ScrollDirection::from_y_velocity(vy);
            let delta = self.follow_camera(direction, y, vy.unsigned_abs());
            self.set_overworld_vertical_scroll_delta(delta as u16);
            let overlay = self.game_state.world.region.overlay_index();
            if let Some((fraction, pixels)) = direction.parallax(overlay, delta) {
                self.ppu_scroll_mut().add_bg1_v_live_subpixel(fraction, pixels);
                if self.game_state.world.location.overworld_screen_index() & 0x3f == 0x1b {
                    let bg1 = self.game_state.display.ppu_scroll_copy.bg1_v_copy2();
                    if bg1 <= 0x0600 {
                        self.ppu_scroll_mut().set_bg1_v_copy2(0x0600);
                    } else if bg1 >= 0x06c0 {
                        self.ppu_scroll_mut().set_bg1_v_copy2(0x06c0);
                    }
                }
            }
        }

        let vx = self.game_state.player.follower_link.x_velocity_signed();
        if vx != 0 {
            let x = self.game_state.player.follower_link.x().wrapping_add(8);
            let direction = ScrollDirection::from_x_velocity(vx);
            let delta = self.follow_camera(direction, x, vx.unsigned_abs());
            self.set_overworld_horizontal_scroll_delta(delta as u16);
            let overlay = self.game_state.world.region.overlay_index();
            if let Some((fraction, pixels)) = direction.parallax(overlay, delta) {
                self.ppu_scroll_mut().add_bg1_h_live_subpixel(fraction, pixels);
            }
        }

        if self.game_state.world.location.overworld_screen_index() != 0x47 {
            if self.game_state.world.region.overlay_index() == 0x9c {
                self.ppu_scroll_mut().subtract_bg1_v_live_subpixel(0x2000);
                let scroll_delta = self.overworld().scroll_delta.vertical_delta_word();
                let bg1_v = self
                    .game_state
                    .display
                    .ppu_scroll_copy
                    .bg1_v_copy2()
                    .wrapping_add(scroll_delta);
                self.ppu_scroll_mut().set_bg1_v_copy2(bg1_v);
                self.ppu_scroll_mut().copy_bg2_h_live_to_bg1_h_live();
            } else if self.game_state.world.region.overlay_index() == 0x97
                || self.game_state.world.region.overlay_index() == 0x9d
            {
                self.ppu_scroll_mut().add_bg1_v_live_subpixel(0x2000, 0);
                self.ppu_scroll_mut().add_bg1_h_live_subpixel(0x2000, 0);
            }
        }

        if self.game_state.world.location.dungeon_room() == 0x0181 {
            let bg2v = self.game_state.display.ppu_scroll_copy.bg2_v_copy2() | 0x0100;
            self.ppu_scroll_mut().set_bg1_v_copy2(bg2v);
            self.ppu_scroll_mut().copy_bg2_h_live_to_bg1_h_live();
        }
    }

    fn follow_camera(&mut self, direction: ScrollDirection, position: u16, distance: u8) -> i16 {
        let horizontal = direction.horizontal();
        let step = direction.step();
        let mut delta = 0;
        // Each pixel moves the camera threshold for the next pixel.
        for _ in 0..distance {
            let world = &self.game_state.world;
            let camera = &world.camera_boundaries;
            let should_follow = match direction {
                ScrollDirection::North => position <= camera.camera_y_coord_scroll_low(),
                ScrollDirection::South => position >= camera.camera_y_coord_scroll_hi(),
                ScrollDirection::West => position <= camera.camera_x_coord_scroll_low(),
                ScrollDirection::East => position >= camera.camera_x_coord_scroll_hi(),
            };
            if !should_follow {
                break;
            }

            let scroll = self
                .game_state
                .display
                .ppu_scroll_copy
                .bg2_copy2_for_axis(!horizontal);
            if scroll == world.room_bounds.packed_bound(direction as usize) {
                self.camera_mut()
                    .clear_opposed_scroll_counters(direction as usize);
                break;
            }
            self.ppu_scroll_mut().add_bg2_copy2_for_axis_signed(!horizontal, step);
            self.camera_mut()
                .add_camera_scroll_for_axis(horizontal, step);
            self.game_state.world.advance_scroll_counter(direction, 1);
            delta += step;
        }
        delta
    }

    fn advance_transition_background(&mut self, horizontal: bool, delta: i16) -> u16 {
        if horizontal {
            self.set_overworld_horizontal_scroll_delta_low(delta as u8);
        } else {
            self.set_overworld_vertical_scroll_delta_low(delta as u8);
        }

        let vertical = !horizontal;
        self.ppu_scroll_mut().add_bg2_copy2_for_axis_signed(vertical, delta);
        let scroll = self
            .game_state
            .display
            .ppu_scroll_copy
            .bg2_copy2_for_axis(vertical);
        let screen = self.game_state.world.location.overworld_screen_index();
        if !matches!(screen, 0x1b | 0x5b) {
            if horizontal {
                self.ppu_scroll_mut().set_bg1_h_copy2(scroll);
            } else {
                self.ppu_scroll_mut().set_bg1_v_copy2(scroll);
            }
        }
        scroll
    }

    pub(in crate::zelda_rtl) fn overworld_scroll_transition(&mut self) -> i32 {
        self.overworld_mut()
            .transition
            .increment_transition_counter();
        let index = usize::from(self.overworld().transition.screen_transition());
        let direction = ScrollDirection::BY_INDEX[index];
        let horizontal = direction.horizontal();
        let delta = OVERWORLD_TRANSITION_SCROLL_DELTAS[index];
        let scroll = self.advance_transition_background(horizontal, delta);

        let link = &self.game_state.player.follower_link;
        let mut position = if horizontal { link.x() } else { link.y() };
        if self.transition_counter() >= OVERWORLD_TRANSITION_PLAYER_MOVE_FRAMES[index] {
            position = position.wrapping_add_signed(delta);
            self.player_update()
                .set_transition_player_position(horizontal, position);
        }

        let target = self
            .game_state
            .world
            .camera_boundaries
            .up_down_scroll_target(index);
        if scroll != target {
            return i32::from(scroll);
        }

        // Only BG2 receives the northbound correction. Callers use the unadjusted scroll.
        if direction == ScrollDirection::North {
            self.ppu_scroll_mut().set_bg2_v_copy2(scroll.wrapping_sub(2));
        }
        let aligned = position & !7;
        self.player_update()
            .set_transition_player_position(horizontal, aligned);
        let camera_hi = aligned
            .wrapping_add_signed(OVERWORLD_TRANSITION_CAMERA_OFFSETS[index])
            .wrapping_add(11);
        self.camera_mut()
            .set_camera_scroll_from_link_for_axis(horizontal, camera_hi);
        self.camera_mut()
            .clear_opposed_scroll_counters(if horizontal { 2 } else { 0 });

        let area = ((self.game_state.world.region.current_area_of_player_word() >> 1) as i16)
            + OVERWORLD_ADJACENT_AREA_DELTAS[index];
        self.overworld_set_camera_boundaries(
            if self.overworld().screen_size.is_big_area() {
                1
            } else {
                0
            },
            area as i32,
        );
        self.region_mut().set_flag_overworld_area_changed(1);
        self.frame_mut().increment_submodule();
        self.frame_mut().set_subsubmodule(0);
        self.overworld_mut().transition.set_transition_counter(0);
        self.sprite_initialize_slots();
        i32::from(scroll)
    }

    /// ROM: `Overworld_FinalizeEntryOntoScreen`
    pub(in crate::zelda_rtl) fn overworld_finalize_entry_onto_screen(&mut self) {
        self.link_handle_moving_animation_full_long_entry();
        let transition_dir = self.overworld().transition.direction_enum();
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
            self.frame_mut().set_submodule(0);
            self.frame_mut().set_subsubmodule(0);
            let m = self
                .game_state
                .world
                .overworld_config_table()
                .music(self.game_state.world.location.overworld_screen_index() as usize);
            self.signals_mut().set_ambient_sound_effect(m >> 4);
            if self.game_state.system_signals.current_music_control() == 0xf1 {
                self.signals_mut().set_music_control(m & 0x0f);
            }
        }
        self.overworld_operate_camera_scroll();
        if self.overworld().transition.has_direction_bits() {
            self.overworld_handle_map_scroll();
        }
    }

    /// ROM: `Overworld_Func1F`
    pub(in crate::zelda_rtl) fn overworld_func1f(&mut self) {
        self.link_handle_moving_animation_full_long_entry();
        let transition_dir = self.overworld().transition.direction_enum();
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
        if self.overworld_mut().transition.decrement_countdown() == 0 {
            self.frame_mut().set_main_module(9);
            self.frame_mut().set_subsubmodule(0);
            self.frame_mut().set_submodule(0);
        }
        self.overworld_operate_camera_scroll();
    }

    /// ROM: `Module08_02_LoadAndAdvance`
    pub(in crate::zelda_rtl) fn module08_02_load_and_advance(&mut self) {
        self.overworld_load_and_build_screen();
        self.frame_mut().enter_module(16, 0);
        self.frame_mut().set_subsubmodule(0);
    }
}

impl crate::zelda_rtl::PlayerUpdate<'_> {
    fn set_transition_player_position(&mut self, horizontal: bool, position: u16) {
        if horizontal {
            self.follower_link_state_mut().set_x(position);
        } else {
            self.follower_link_state_mut().set_y(position);
        }
    }
}

impl crate::game_state::WorldState {
    /// Gameplay advances one pixel at a time. Credits apply the full velocity
    /// in one update, still requesting at most one 16-pixel strip per axis.
    pub(in crate::zelda_rtl) fn advance_scroll_counter(
        &mut self,
        direction: ScrollDirection,
        pixels: u8,
    ) {
        let index = direction as usize;
        let mut count = self
            .camera_boundaries
            .overworld_scroll_counter_for_axis(index)
            .wrapping_add(u16::from(pixels));
        let remainder = count.wrapping_sub(16);
        if remainder as i16 >= 0 {
            count = remainder;
            self.overworld
                .transition
                .or_direction_bits(direction.bits());
        }
        self.camera_boundaries
            .set_opposed_scroll_counter_pair(index, count);
    }
}

#[cfg(test)]
mod camera_tests {
    use super::*;

    #[test]
    fn scroll_counter_requests_one_strip_and_preserves_other_flags() {
        for (direction, bit) in [
            (ScrollDirection::North, 8),
            (ScrollDirection::South, 4),
            (ScrollDirection::West, 2),
            (ScrollDirection::East, 1),
        ] {
            let mut world = crate::game_state::WorldState::default();
            world.overworld.transition.set_direction_bits_word(0xab10);
            let index = direction as usize;
            for (pixels, expected, flags) in [
                (15, 15, 0xab10),
                (1, 0, 0xab10 | bit),
                (1, 1, 0xab10 | bit),
                (32, 17, 0xab10 | bit),
            ] {
                world.advance_scroll_counter(direction, pixels);
                let camera = &world.camera_boundaries;
                assert_eq!(camera.overworld_scroll_counter_for_axis(index), expected);
                assert_eq!(
                    camera.overworld_scroll_counter_for_axis(index ^ 1),
                    expected.wrapping_neg()
                );
                assert_eq!(world.overworld.transition.direction_bits_word(), flags);
            }
        }
    }

    #[test]
    fn camera_rechecks_the_follow_threshold_and_room_edge_after_each_pixel() {
        let mut state = ZeldaState::new();
        state.ppu_scroll_mut().set_bg2_h_copy2(100);
        state.camera_mut().set_camera_x_coord_scroll_hi(50);
        state.room_bounds_mut().set_packed_bounds(0, 0, 0, 102);
        assert_eq!(state.follow_camera(ScrollDirection::East, 49, 3), 0);
        assert_eq!(state.follow_camera(ScrollDirection::East, 50, 3), 1);
        assert_eq!(state.follow_camera(ScrollDirection::East, 60, 3), 1);
        assert_eq!(state.game_state.display.ppu_scroll_copy.bg2_h_copy2(), 102);
        let camera = &state.game_state.world.camera_boundaries;
        assert_eq!(camera.overworld_scroll_counter_for_axis(2), 0);
        assert_eq!(camera.overworld_scroll_counter_for_axis(3), 0);
    }

    #[test]
    fn parallax_preserves_signed_subpixels_across_the_velocity_range() {
        for velocity in i8::MIN..=i8::MAX {
            let delta = i16::from(velocity);
            for (direction, overlay, scale) in [
                (ScrollDirection::North, 0xb5, 4),
                (ScrollDirection::South, 0x95, 2),
                (ScrollDirection::West, 0x9e, 4),
                (ScrollDirection::East, 0xbe, 2),
            ] {
                let result = direction.parallax(overlay, delta);
                if delta == 0 {
                    assert_eq!(result, None);
                } else {
                    let (fraction, pixels) = result.unwrap();
                    let fixed = (i32::from(pixels as i16) << 16) + i32::from(fraction);
                    assert_eq!(fixed, (i32::from(delta) << 16) / scale);
                }
                assert_eq!(direction.parallax(0x97, delta), None);
                assert_eq!(direction.parallax(0x9d, delta), None);
            }
        }
    }
}
