//! Ganon emergence, Triforce room sequence, polyhedral rendering, and triangle sprites.

use super::*;
use zelda3_palette::sprite::EnvironmentPalette;

impl ZeldaState {
    pub(super) fn ending_asset_u16(&self, asset: usize, index: usize) -> u16 {
        let data = self
            .asset_raw(asset)
            .unwrap_or_else(|| panic!("missing ending asset {asset}"));
        read_word_from_slice(data, index * 2)
    }

    pub(in crate::zelda_rtl) fn credits_load_scene_overworld_prep_gfx(&mut self) {
        self.enable_force_blank();
        self.erase_tile_maps_normal();
        self.set_color_window_selection(0x82);
        let k = (self.game_state.frame.submodule >> 1) as usize;
        self.set_dungeon_room(ENDING_SCENE_ENTRANCES[k]);
        if k != 6 && k != 15 {
            self.load_overworld_from_dungeon();
        } else {
            self.overworld_enter_special_area();
        }
        self.signals_mut().set_music_control(0);
        self.signals_mut().set_ambient_sound_effect(0);

        let t = self.game_state.world.location.overworld_screen_index() & !0x40;
        self.decompress_animated_overworld_tiles(if t == 3 || t == 5 || t == 7 {
            0x58
        } else {
            0x5a
        });
        let k = (self.game_state.frame.submodule >> 1) as usize;
        self.sprite_system_mut()
            .set_graphics_index(ENDING_SPRITE_PACKS[k]);
        let sprpal = ENDING_SPRITE_PALETTES[k];
        self.set_hud_palette(1);
        self.initialize_tilesets();
        self.overworld_load_screens_palette_set();
        self.overworld_load_palettes(
            self.get_overworld_bg_palette(self.game_state.world.location.overworld_screen_index()),
            sprpal,
        );
        self.palette_load_hud();
        if self.game_state.frame.submodule == 0 {
            self.transfer_font_to_vram();
        }
        self.overworld_load_palettes_inner();
        self.overworld_set_fixed_col_and_scroll();
        if self.game_state.world.location.overworld_screen_index() >= 128 {
            self.palette_set_ow_bg_color();
        }
        self.display_update().set_bg_mode(9);
        self.frame_mut().increment_subsubmodule();
    }

    pub(in crate::zelda_rtl) fn credits_load_scene_overworld_overlay(&mut self) {
        self.overworld_load_overlays2();
        self.signals_mut().set_music_control(0);
        self.signals_mut().set_ambient_sound_effect(0);
        self.frame_mut().decrement_submodule();
        self.frame_mut().increment_subsubmodule();
    }

    pub(in crate::zelda_rtl) fn credits_load_scene_overworld_load_map(&mut self) {
        self.overworld_load_and_build_screen();
        self.credits_prep_and_load_sprites();
        self.ending_scratch_mut().clear_primary_word();
        self.frame_mut().set_subsubmodule(0);
    }

    pub(in crate::zelda_rtl) fn credits_operate_scrolling_and_tile_map(&mut self) {
        self.credits_handle_camera_scroll_control();
        if self.overworld().transition.has_direction_bits() {
            self.overworld_handle_map_scroll();
        }
    }

    pub(in crate::zelda_rtl) fn credits_load_cool_background(&mut self) {
        self.game_state.world.palette_theme.set_main_tile_theme_index(33);
        self.game_state.world.palette_theme.set_aux_tile_theme_index(59);
        self.sprite_system_mut().set_graphics_index(45);
        self.initialize_tilesets();
        self.set_overworld_screen(0x5b);
        self.overworld_load_palettes(
            self.get_overworld_bg_palette(self.game_state.world.location.overworld_screen_index()),
            0x13,
        );
        self.set_overworld_palette_aux2_hi(3);
        self.palette_load_ow_bg2();
        self.overworld_copy_palettes_to_cache();
        self.overworld_load_overlays2();
        self.set_bg1_y_low(0);
        self.set_bg1_x_low(0);
        self.frame_mut().decrement_submodule();
    }

    pub(in crate::zelda_rtl) fn credits_load_scene_dungeon(&mut self) {
        self.enable_force_blank();
        self.erase_tile_maps_normal();
        let i = (self.game_state.frame.submodule >> 1) as usize;
        self.set_which_entrance_word(ENDING_SCENE_ENTRANCES[i]);
        self.dungeon_load_entrance();
        self.dungeon_torch_mut().clear_lit_torches();
        self.dungeon_torch_mut().clear_dungeon_dark_with_lantern();

        self.dungeon_load_and_draw_room();
        self.decompress_animated_dungeon_tiles(
            DUNG_ANIMATED_TILES
                [self.game_state.world.palette_theme.main_tile_theme_index() as usize]
                as usize,
        );
        self.sprite_system_mut()
            .set_graphics_index(ENDING_SPRITE_PACKS[i]);
        self.display_update()
            .select_dungeon_area_palettes(ENDING_SPRITE_PALETTES[i] & 0x3f);
        self.game_state
            .world
            .palette_theme
            .set_misc_sprites_graphics_index(10);
        self.initialize_tilesets();
        self.set_sp6r_indoors(EnvironmentPalette::AmberAndClay as u8);
        self.dungeon_load_palettes();
        self.display_update().set_bg_mode(9);
        self.ending_scratch_mut().clear_primary_word();
        self.set_screen_brightness(0);
        self.frame_mut().increment_submodule();
        self.credits_prep_and_load_sprites();
    }

    pub(in crate::zelda_rtl) fn module18_ganon_emerges(&mut self) {
        let hofs2 = self.game_state.display.ppu_scroll_copy.bg2_h_copy2();
        let vofs2 = self.game_state.display.ppu_scroll_copy.bg2_v_copy2();
        let hofs1 = self.game_state.display.ppu_scroll_copy.bg1_h_copy2();
        let vofs1 = self.game_state.display.ppu_scroll_copy.bg1_v_copy2();
        let bg1_x_offset = self.game_state.world.scroll.bg1_x_offset();
        let bg1_y_offset = self.game_state.world.scroll.bg1_y_offset();
        self.ppu_scroll_mut().set_bg1_bg2_live_and_copy(
            hofs2.wrapping_add(bg1_x_offset),
            vofs2.wrapping_add(bg1_y_offset),
            hofs1.wrapping_add(bg1_x_offset),
            vofs1.wrapping_add(bg1_y_offset),
        );
        self.sprite_main();
        self.ppu_scroll_mut().set_bg1_v_copy2(vofs1);
        self.ppu_scroll_mut().set_bg1_h_copy2(hofs1);
        self.ppu_scroll_mut().set_bg2_v_copy2(vofs2);
        self.ppu_scroll_mut().set_bg2_h_copy2(hofs2);
        match self.overworld().map_ui.map_state() {
            0 => {
                self.dungeon_handle_layer_effect();
                self.call_for_duck_indoors();
                self.game_state.inventory.save_dungeon_keys();
                self.overworld_mut().map_ui.increment_map_state();
                self.follower_link_state_mut().increment_immobilized_flag();
            }
            1 => {
                self.dungeon_handle_layer_effect();
                if self.game_state.frame.submodule == 10 {
                    self.set_overworld_screen(91);
                    self.set_indoor_flag(0);
                    self.frame_mut().enter_module(24, 0);
                    self.overworld_mut().map_ui.set_map_state(2);
                }
            }
            2 => {
                self.dungeon_handle_layer_effect();
                self.decrement_screen_brightness();
                if self.game_state.display.screen_brightness == 0 {
                    self.enable_force_blank();
                    self.overworld_mut().map_ui.increment_map_state();
                    self.hud_rebuild_indoor();
                    self.follower_link_state_mut().clear_movement_velocity();
                }
            }
            3 => {
                self.overworld_mut().map_ui.set_birdtravel_status(8);
                self.overworld_mut().map_ui.clear_bird_travel_stop_status(1);
                self.flute_menu_load_selected_screen();
                self.load_ow_music_if_needed();
                self.signals_mut().set_music_control(9);
            }
            4 => {
                self.overworld_load_overlay_and_map();
                self.frame_mut().set_subsubmodule(0);
            }
            5 => {
                self.increment_screen_brightness();
                if self.game_state.display.screen_brightness == 15 {
                    self.game_state.dungeon.savegame_state
                        .clear_savegame_state_bits();
                    self.frame_mut().clear_modal_pause_flag();
                    self.sprite_spawn_bat_crash_cutscene();
                    self.follower_link_state_mut().set_facing(2);
                    self.frame_mut().set_saved_module_for_menu(9);
                    self.set_indoor_flag(0);
                    self.overworld_mut().map_ui.increment_map_state();
                    self.frame_mut().set_subsubmodule(128);
                    self.game_state.inventory.save_progress.set_palace_index_x2(255);
                }
            }
            6 => {}
            7 => {
                self.frame_mut().decrement_subsubmodule();
                if self.game_state.frame.subsubmodule == 0 {
                    self.overworld_mut().map_ui.increment_map_state();
                }
            }
            8 => self.bird_travel_finish_doit(),
            _ => {}
        }
        self.link_oam_main();
    }

    pub(in crate::zelda_rtl) fn module19_triforce_room(&mut self) {
        match self.game_state.frame.subsubmodule {
            0 => {
                self.link_reset_properties_a();
                self.follower_link_state_mut()
                    .set_last_direction_moved_towards(0);
                self.signals_mut().set_music_control(0xf1);
                self.reset_transition_props_and_advance_reset_interface();
            }
            1 => {
                self.display_update().conditional_mosaic_control();
                self.apply_palette_filter_bounce();
            }
            2 => {
                self.enable_force_blank();
                self.load_credits_songs();
                self.set_dungeon_room(0x189);
                self.erase_tile_maps_normal();
                self.palette_revert_translucency_swap();
                self.overworld_enter_special_area();
                self.overworld_load_overlays2();
                self.frame_mut().increment_subsubmodule();
                self.frame_mut().enter_module(25, 0);
            }
            3 => {
                self.game_state.world.palette_theme.set_main_tile_theme_index(36);
                self.sprite_system_mut().set_graphics_index(125);
                self.game_state.world.palette_theme.set_aux_tile_theme_index(81);
                self.initialize_tilesets();
                self.overworld_load_area_palettes_ex(4);
                self.overworld_load_palettes(14, 0);
                self.special_overworld_copy_palettes_to_cache();
                self.frame_mut().increment_subsubmodule();
            }
            4 => {
                let bak0 = self.game_state.frame.subsubmodule;
                self.module08_02_load_and_advance();
                self.frame_mut().set_subsubmodule(bak0.wrapping_add(1));
                self.set_screen_brightness(15);
                self.set_countdown(31);
                self.clear_mosaic_target_level();
                self.ppu_scroll_mut().set_bg1_h_high(1);
                self.set_color_window_selection(2);
                self.set_color_math_control(50);
                self.display_update().set_mosaic_level(240);
                {
                    let mut player = self.follower_link_state_mut();
                    player.set_y_low(236);
                    player.set_x_low(120);
                    player.set_lower_level_state(2);
                }
                self.signals_mut().set_music_control(32);
                self.frame_mut().enter_module(25, 0);
            }
            5 => {
                self.follower_link_state_mut()
                    .set_direction_and_last_direction(8);
                self.follower_link_state_mut().set_facing(0);
                if self.game_state.player.follower_link.y_low() < 192 {
                    self.follower_link_state_mut()
                        .set_direction_and_last_direction(0);
                    self.follower_link_state_mut().clear_animation_step();
                    self.frame_mut().increment_subsubmodule();
                }
            }
            6 => {
                if self.game_state.display.palette_filter.countdown() & 1 == 0
                    && self.game_state.display.mosaic_level != 0
                {
                    self.display_update().decrement_mosaic_level_by(0x10);
                }
                self.display_update().set_bg_mode(9);
                self.display_update().set_mosaic_copy_from_level_or(7);
                self.apply_palette_filter_bounce();
            }
            7 => {
                self.triforce_room_prep_gfx_slot_for_poly();
                self.game_state.messaging.dialogue_message_index.set_value(0x173);
                self.main_show_text_message();
                self.render_text();
                self.ending_scratch_mut().set_primary_low(0x80);
                self.frame_mut().set_main_module(25);
                self.frame_mut().increment_subsubmodule();
            }
            case @ (8..=13) => {
                self.advance_polyhedral();
                match case {
                    8 | 10 => {
                        if self.game_state.frame.subsubmodule == 11 {
                            self.signals_mut().set_music_control(33);
                            self.frame_mut().set_main_module(25);
                            self.follower_link_state_mut()
                                .set_direction_and_last_direction(0);
                            self.frame_mut().increment_submodule();
                        }
                    }
                    9 => {
                        self.render_text();
                        if self.game_state.frame.submodule == 0 {
                            self.overworld_mut().map_ui.set_map_state(0);
                            self.frame_mut().set_main_module(25);
                            self.frame_mut().increment_subsubmodule();
                        }
                    }
                    11 => {
                        self.triforce_room_link_approach_triforce();
                        if self.game_state.frame.subsubmodule == 12 {
                            self.follower_link_state_mut()
                                .set_direction_and_last_direction(0);
                        }
                    }
                    12 => {
                        if self.ending_scratch_mut().decrement_primary_low() == 0 {
                            self.palette_anim_get_master_sword2();
                            self.frame_mut().increment_submodule();
                        }
                    }
                    13 => {
                        self.palette_filter_blinding_white_triforce();
                        if self
                            .game_state
                            .display
                            .palette_filter
                            .darkening_or_lightening_screen()
                            == 255
                        {
                            self.frame_mut().increment_subsubmodule();
                        }
                    }
                    _ => {}
                }
            }
            14 => {
                self.decrement_screen_brightness();
                if self.game_state.display.screen_brightness == 0 {
                    self.frame_mut().enter_module(26, 0);
                    self.frame_mut().set_subsubmodule(0);
                    self.set_irq_control_flag(0xff);
                    self.deactivate_nmi_thread();
                    self.clear_pending_polyhedral_update();
                    self.game_state.inventory.save_progress.set_dark_world_state(0);
                }
            }
            _ => {}
        }
        self.ppu_scroll_mut().copy_live_to_ppu_copy();
        if self.game_state.frame.subsubmodule < 7 || self.game_state.frame.subsubmodule >= 11 {
            self.link_handle_velocity();
            self.link_handle_moving_animation_full_long_entry();
        }
        self.link_oam_main();
    }

    pub(in crate::zelda_rtl) fn intro_clear1kb_blocks_of_wram(&mut self) {
        let i = self.game_state.dungeon.scratch_word.primary_word();
        let r18 = self.game_state.dungeon.scratch_word.secondary_word();
        let i = self.clear_intro_wram_block_columns(i, r18);
        self.ending_scratch_mut().set_primary_word(i);
        self.ending_scratch_mut()
            .set_secondary_word(i.wrapping_sub(0x400));
    }

    pub(in crate::zelda_rtl) fn intro_copy_sprite_type4_to_oam(&mut self, k: usize) {
        self.animate_scene_sprite_add_objects_to_oam_buffer(
            k,
            if k == 2 {
                &INTRO_COPY_SPRITE_TYPE4_TO_OAM_RIGHT_ENTRIES
            } else {
                &INTRO_COPY_SPRITE_TYPE4_TO_OAM_LEFT_ENTRIES
            },
        );
    }

    pub(in crate::zelda_rtl) fn exit_0_cca90(&mut self, _k: usize) {
    }

    #[rustfmt::skip]
    pub(in crate::zelda_rtl) fn animate_scene_sprite_add_objects_to_oam_buffer(&mut self, k: usize, entries: &[IntroSpriteEnt]) {
        self.animate_scene_sprite_add_objects_to_oam_buffer_with_offset(k, entries, 0, 0);
    }

    #[rustfmt::skip]
    pub(super) fn animate_scene_sprite_add_objects_to_oam_buffer_with_offset(&mut self, k: usize, entries: &[IntroSpriteEnt], x_delta: i16, y_delta: i16) {
        let x = self.game_state.ending.intro_actor(k).x();
        let y = self.game_state.ending.intro_actor(k).y();
        let mut oam = self.allocate_intro_sprite_oam_entries(entries.len());
        for &(x_off, y_off, charnum, flags, ext) in entries {
            let obj_x = x.wrapping_add((x_off as i16).wrapping_add(x_delta) as u16);
            let obj_y = y.wrapping_add((y_off as i16).wrapping_add(y_delta) as u16);

            self.oam_update().set_oam_helper0_at(oam, obj_x, obj_y, charnum, flags, ext);
            oam += 4;
        }
    }

    pub(in crate::zelda_rtl) fn triforce_room_prep_gfx_slot_for_poly(&mut self) {
        self.game_state.world.palette_theme
            .set_misc_sprites_graphics_index(8);
        self.load_common_sprites();
        self.intro_init_gfx_helper();
        self.game_state.ending.intro_actor_mut(0).set_init_phase(1);
        self.game_state.ending.intro_actor_mut(1).set_init_phase(1);
        self.game_state.ending.intro_actor_mut(2).set_init_phase(1);
        self.game_state.ending.intro_actor_mut(0).set_subtype(4);
        self.game_state.ending.intro_actor_mut(1).set_subtype(5);
        self.game_state.ending.intro_actor_mut(2).set_subtype(6);
        self.set_screen_brightness(15);
        self.frame_mut().increment_submodule();
    }

    pub(in crate::zelda_rtl) fn credits_initialize_polyhedral(&mut self) {
        self.game_state.world.palette_theme
            .set_misc_sprites_graphics_index(8);
        self.load_common_sprites();
        self.intro_init_gfx_helper();
        self.game_state.poly.poly_runtime_mut().clear_config1();
        for k in 0..3 {
            self.game_state.ending.intro_actor_mut(k).set_init_phase(1);
            self.game_state.ending.intro_actor_mut(k).set_subtype(7);
        }
        self.set_screen_brightness(15);
        self.frame_mut().increment_submodule();
    }

    pub(in crate::zelda_rtl) fn advance_polyhedral(&mut self) {
        self.triforce_room_handle_poly();
        self.scene_animate_every_sprite();
    }

    pub(in crate::zelda_rtl) fn triforce_room_handle_poly(&mut self) {
        self.activate_nmi_thread();
        self.pause_intro_triangle_motion();
        if self.game_state.ending.attract_scene.intro_did_run_step() != 0 {
            return;
        }
        match self.game_state.ending.attract_scene.intro_step_index() {
            0 => {
                self.game_state.poly.poly_runtime_mut().subtract_config1(2);
                if self.game_state.poly.runtime.config1() < 2 {
                    self.game_state.poly.poly_runtime_mut().clear_config1();
                    self.attract_scene_mut().increment_intro_step_index();
                    self.frame_mut().increment_subsubmodule();
                }
                if self.game_state.frame.subsubmodule >= 10 {
                    self.attract_scene_mut().increment_intro_step_index();
                    self.game_state.ending.intro_actor_mut(1).set_y_velocity(5);
                }
                self.game_state.poly.poly_runtime_mut().add_angle_b(2);
                self.game_state.poly.poly_runtime_mut().add_angle_a(1);
            }
            1 => {
                if self.game_state.frame.subsubmodule >= 10 {
                    self.attract_scene_mut().increment_intro_step_index();
                    self.game_state.ending.intro_actor_mut(1).set_y_velocity(5);
                }
                self.game_state.poly.poly_runtime_mut().add_angle_b(2);
                self.game_state.poly.poly_runtime_mut().add_angle_a(1);
            }
            2 => {
                self.start_triforce_countdown(0x1c0);
                if self.game_state.poly.runtime.config1() < 128 {
                    self.game_state.poly.poly_runtime_mut().increment_config1();
                } else if (self.game_state.poly.runtime.angle_b().wrapping_sub(10) & 0x7f) >= 92
                    && self.game_state.poly.runtime.angle_a().wrapping_sub(11) >= 220
                {
                    self.game_state.poly.poly_runtime_mut().clear_angles();
                    self.frame_mut().increment_subsubmodule();
                    self.attract_scene_mut().increment_intro_step_index();
                    self.signals_mut().set_sound_effect_1(44);
                    self.display_update().set_main_color_constant(0xd7, 0x7fff);
                    self.signals_mut().increment_cgram_update_flag();
                    self.attract_scene_mut().set_intro_step_timer(6);
                    break_triforce_handle_poly(self);
                    return;
                }
                self.game_state.poly.poly_runtime_mut().add_angle_b(5);
                self.game_state.poly.poly_runtime_mut().add_angle_a(3);
            }
            3 => {
                self.attract_scene_mut().decrement_intro_step_timer();
                if self.game_state.ending.attract_scene.intro_step_timer() == 0 {
                    self.set_main_color_asset(0xd7, POLYHEDRAL_PALETTE[7]);
                    self.signals_mut().increment_cgram_update_flag();
                    self.attract_scene_mut().increment_intro_step_index();
                }
            }
            _ => {}
        }
        self.mark_poly_thread_go();
        self.resume_intro_triangle_motion();
        self.attract_scene_mut().increment_intro_frame_counter();
    }

    pub(in crate::zelda_rtl) fn credits_animate_the_triangles(&mut self) {
        self.attract_scene_mut().increment_intro_frame_counter();
        self.activate_nmi_thread();
        if self.game_state.ending.attract_scene.intro_did_run_step() == 0 {
            self.game_state.poly.poly_runtime_mut().add_angle_b(3);
            self.game_state.poly.poly_runtime_mut().add_angle_a(1);
            self.mark_poly_thread_go();
        }
        self.scene_animate_every_sprite();
    }

    pub(in crate::zelda_rtl) fn intro_sprite_type_b_456(&mut self, k: usize) {
        self.intro_copy_sprite_type4_to_oam(k);
        if self
            .game_state
            .ending
            .intro_scene
            .triangle_motion_is_paused()
        {
            return;
        }
        self.game_state.ending.animate_scene_sprite_move_triangle(k);
        match self.game_state.ending.attract_scene.intro_step_index() {
            0 => {
                if self.game_state.ending.attract_scene.intro_frame_counter() & 7 == 0 {
                    self.game_state.ending.intro_actor_mut(k).add_x_velocity(
                        ANIMATE_SCENE_SPRITE_CREDITS_TRIANGLE_X_ACCELERATION[k] as u8,
                    );
                }
                if self.game_state.ending.attract_scene.intro_frame_counter() & 3 == 0 {
                    self.game_state
                        .ending
                        .intro_actor_mut(k)
                        .add_y_velocity(INTRO_SPRITE_TYPE_B_456_Y_ACCELERATION[k] as u8);
                }
            }
            1 => {
                self.game_state.ending.intro_actor_mut(k).set_x_velocity(0);
                self.game_state.ending.intro_actor_mut(k).set_y_velocity(0);
            }
            2 => {
                if self.game_state.ending.attract_scene.intro_frame_counter() & 3 == 0 {
                    self.game_state
                        .ending
                        .animate_triforce_room_triangle_handle_contracting(k);
                }
                if ANIMATE_TRIFORCE_ROOM_TRIANGLE_HANDLE_CONTRACTING_FINAL_X[k]
                    == self.game_state.ending.intro_actor(k).x_low()
                {
                    self.game_state.ending.intro_actor_mut(k).set_x_velocity(0);
                }
                if ANIMATE_TRIFORCE_ROOM_TRIANGLE_HANDLE_CONTRACTING_FINAL_Y[k]
                    == self.game_state.ending.intro_actor(k).y_low()
                {
                    self.game_state.ending.intro_actor_mut(k).set_y_velocity(0);
                }
            }
            3 | 4 => {
                let ctr = self.game_state.ending.intro_scene.triforce_countdown;
                if ctr == 0 {
                    self.game_state
                        .ending
                        .intro_actor_mut(k)
                        .set_y_low(INTRO_SPRITE_TYPE_B_456_FINAL_Y2[k]);
                } else {
                    self.decrement_triforce_countdown();
                }
            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn animate_scene_sprite_credits_triangle(&mut self, k: usize) {
        self.load_triforce_sprite_palette();
        self.intro_copy_sprite_type4_to_oam(k);
        self.game_state.ending.animate_scene_sprite_move_triangle(k);
        if self.game_state.frame.submodule != 36 {
            self.game_state.ending.intro_actor_mut(k).set_state(0);
            return;
        }
        if self.game_state.ending.intro_actor(k).state() != 80 {
            self.game_state.ending.intro_actor_mut(k).increment_state();
            self.game_state
                .ending
                .intro_actor_mut(k)
                .add_x_velocity(ANIMATE_SCENE_SPRITE_CREDITS_TRIANGLE_X_ACCELERATION[k] as u8);
            self.game_state
                .ending
                .intro_actor_mut(k)
                .add_y_velocity(ANIMATE_SCENE_SPRITE_CREDITS_TRIANGLE_Y_ACCELERATION[k] as u8);
        }
    }
}

fn break_triforce_handle_poly(state: &mut ZeldaState) {
    state.mark_poly_thread_go();
    state.resume_intro_triangle_motion();
    state.attract_scene_mut().increment_intro_frame_counter();
}

impl crate::game_state::EndingState {
    pub(in crate::zelda_rtl) fn initialize_scene_sprite_triforce_room_triangle(
        &mut self,
        k: usize,
    ) {
        // $0C:CBE8..CC12, M8/X8.
        self.write_intro_x(
            k,
            INITIALIZE_SCENE_SPRITE_TRIFORCE_ROOM_TRIANGLE_X_OFFSETS[k],
        );
        self.write_intro_y(
            k,
            INITIALIZE_SCENE_SPRITE_TRIFORCE_ROOM_TRIANGLE_Y_OFFSETS[k],
        );
        self.intro_actor_mut(k)
            .set_x_velocity(INITIALIZE_SCENE_SPRITE_TRIFORCE_ROOM_TRIANGLE_X_VELOCITIES[k] as u8);
        self.intro_actor_mut(k)
            .set_y_velocity(INITIALIZE_SCENE_SPRITE_TRIFORCE_ROOM_TRIANGLE_Y_VELOCITIES[k] as u8);
        self.intro_actor_mut(k).increment_init_phase();
    }

    pub(in crate::zelda_rtl) fn animate_triforce_room_triangle_handle_contracting(
        &mut self,
        k: usize,
    ) {
        let xv = self.intro_actor(k).x_velocity().wrapping_add(
            if self.intro_actor(k).x_low()
                <= ANIMATE_TRIFORCE_ROOM_TRIANGLE_HANDLE_CONTRACTING_FINAL_X[k]
            {
                1
            } else {
                0xff
            },
        );
        self.intro_actor_mut(k).set_x_velocity(match xv {
            0x11 => 0x10,
            0xef => 0xf0,
            _ => xv,
        });
        let yv = self.intro_actor(k).y_velocity().wrapping_add(
            if self.intro_actor(k).y_low()
                <= ANIMATE_TRIFORCE_ROOM_TRIANGLE_HANDLE_CONTRACTING_FINAL_Y[k]
            {
                1
            } else {
                0xff
            },
        );
        self.intro_actor_mut(k).set_y_velocity(match yv {
            0x11 => 0x10,
            0xef => 0xf0,
            _ => yv,
        });
    }

    pub(in crate::zelda_rtl) fn initialize_scene_sprite_credits_triangle(&mut self, k: usize) {
        // $0C:CD19..CD37.
        self.intro_actor_mut(k).set_x(i16::from(
            INITIALIZE_SCENE_SPRITE_CREDITS_TRIANGLE_X_OFFSETS[k],
        ));
        self.intro_actor_mut(k).set_y(i16::from(
            INITIALIZE_SCENE_SPRITE_CREDITS_TRIANGLE_Y_OFFSETS[k],
        ));
        self.intro_actor_mut(k).increment_init_phase();
    }
}
