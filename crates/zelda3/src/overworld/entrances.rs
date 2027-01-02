//! Overworld module 09 dispatch, player control, dungeon entrance animations, drowning/pits, and tile tools.

use super::*;

// The normal and mosaic routes share handlers but advance different
// submodule bytes. Decode for dispatch only, preserving the original byte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TransitionPhase {
    LoadAuxGraphics,
    FinishGraphics,
    LoadMap,
    LoadSprites,
    StartScroll,
    Scroll,
    EaseOff,
    Finalize,
    StartMosaic,
    FadeIn,
}

impl TransitionPhase {
    fn decode(submodule: u8) -> Option<Self> {
        match submodule {
            1 | 15 | 26 | 38 => Some(Self::LoadAuxGraphics),
            2 | 16 | 27 | 39 => Some(Self::FinishGraphics),
            3 | 17 => Some(Self::LoadMap),
            4 | 18 => Some(Self::LoadSprites),
            5 | 19 => Some(Self::StartScroll),
            6 | 20 => Some(Self::Scroll),
            7 | 21 => Some(Self::EaseOff),
            8 => Some(Self::Finalize),
            13 | 23 | 36 => Some(Self::StartMosaic),
            22 | 41 => Some(Self::FadeIn),
            _ => None,
        }
    }
}

impl ZeldaState {
    /// ROM: `Module09_Overworld`
    pub(in crate::zelda_rtl) fn module09_overworld(&mut self) {
        let submodule = self.game_state.frame.submodule;
        if let Some(phase) = TransitionPhase::decode(submodule) {
            self.run_transition_phase(phase);
        } else {
            self.run_overworld_action(submodule);
        }
        self.complete_module09_overworld_after_submodule();
    }

    fn run_transition_phase(&mut self, phase: TransitionPhase) {
        use TransitionPhase::*;
        match phase {
            LoadAuxGraphics => self.module09_load_aux_gfx(),
            FinishGraphics => self.overworld_finish_trans_gfx(),
            LoadMap => self.module09_load_new_map_and_gfx(),
            LoadSprites => self.module09_load_new_sprites(),
            StartScroll => self.overworld_start_scroll_transition(),
            Scroll => self.overworld_run_scroll_transition(),
            EaseOff => self.overworld_ease_off_scroll_transition(),
            Finalize => self.overworld_finalize_entry_onto_screen(),
            StartMosaic => self.overworld_start_mosaic_transition(),
            FadeIn => self.module09_fade_back_in_from_mosaic(),
        }
    }

    fn run_overworld_action(&mut self, submodule: u8) {
        match submodule {
            0 => self.module09_00_player_control(),
            9 => self.module09_09_open_big_door_from_exiting(),
            10 => self.module09_0a_walk_from_exiting_facing_down(),
            11 => self.module09_0b_walk_from_exiting_facing_up(),
            12 => self.module09_0c_open_big_door(),
            14 => self.pre_overworld_load_overlays(),
            24 => self.overworld_func18(),
            25 => self.overworld_func19(),
            28 => self.overworld_func1c(),
            29 => self.overworld_func1d(),
            30 => self.overworld_func1e(),
            31 => self.overworld_func1f(),
            32 => self.overworld_load_overlays2(),
            33 => self.overworld_load_ambient_overlay_false(),
            34 => self.overworld_func22(),
            35 | 44 => self.module09_mirror_warp(),
            37 => self.overworld_load_overlays(),
            40 => self.overworld_load_and_build_screen(),
            42 => self.module09_2a_recover_from_drowning(),
            43 => self.overworld_func2b(),
            45 => self.overworld_weathervane_explosion(),
            46 => self.module09_2e_whirlpool(),
            47 => self.overworld_func2f(),
            submodule => panic!("Module09_Overworld invalid submodule_index: {submodule}"),
        }
    }

    pub(in crate::zelda_rtl) fn complete_module09_overworld_after_submodule(&mut self) {
        let bg2x = self.game_state.display.ppu_scroll_copy.bg2_h_copy2();
        let bg2y = self.game_state.display.ppu_scroll_copy.bg2_v_copy2();
        let bg1x = self.game_state.display.ppu_scroll_copy.bg1_h_copy2();
        let bg1y = self.game_state.display.ppu_scroll_copy.bg1_v_copy2();
        let offx = self.game_state.world.scroll.bg1_x_offset();
        let offy = self.game_state.world.scroll.bg1_y_offset();

        self.ppu_scroll_mut().set_bg2_h_live_and_copy(bg2x.wrapping_add(offx));
        self.ppu_scroll_mut().set_bg2_v_live_and_copy(bg2y.wrapping_add(offy));
        self.ppu_scroll_mut().set_bg1_h_live_and_copy(bg1x.wrapping_add(offx));
        self.ppu_scroll_mut().set_bg1_v_live_and_copy(bg1y.wrapping_add(offy));
        self.sprite_main();

        self.ppu_scroll_mut().set_bg2_live(bg2x, bg2y);
        self.ppu_scroll_mut().set_bg1_live(bg1x, bg1y);
        self.link_oam_main();
        self.hud_refill_logic();
        self.overworld_overlay_handle_rain();
    }

    /// ROM: `Module09_00_PlayerControl`
    pub(in crate::zelda_rtl) fn module09_00_player_control(&mut self) {
        if (self
            .game_state
            .world
            .transient
            .flag_custom_spell_anim_active()
            | self.game_state.player.follower_link.immobilized_flag()
            | self.game_state.player.follower_link.menu_block_flag()
            | self.special_entrance_trigger())
            == 0
        {
            if self.game_state.player.follower_link.filtered_joypad_h() & 0x10 != 0 {
                self.overworld_mut().map_ui.set_map_state(0);
                self.frame_mut().set_submodule(1);
                self.frame_mut().save_main_module_for_menu();
                self.frame_mut().set_main_module(14);
                return;
            }
            if self.did_press_button_for_map() {
                self.overworld_mut().map_ui.set_map_state(0);
                self.frame_mut().set_submodule(7);
                self.frame_mut().save_main_module_for_menu();
                self.frame_mut().set_main_module(14);
                return;
            }
            if self.game_state.player.follower_link.joypad1h_last() & 0x20 != 0 {
                self.display_select_menu();
                return;
            }
            self.hud_handle_item_switch_inputs();
        }
        if self.special_entrance_trigger() != 0 {
            self.overworld_animate_entrance();
        }
        self.link_main();
        if self
            .game_state
            .display
            .hud_state()
            .super_bomb_indicator_timer()
            != 0xff
        {
            self.hud_super_bomb_indicator();
        }
        let area = ((self.game_state.player.follower_link.y() & 0x1e00) >> 5)
            | ((self.game_state.player.follower_link.x() & 0x1e00) >> 8);
        self.region_mut().set_current_area_of_player_word(area);
        self.graphics_load_chr_half_slot();
        self.overworld_operate_camera_scroll();
        if self.game_state.frame.main_module != 11 {
            self.overworld_use_entrance();
            self.overworld_dw_death_mountain_palette_animation();
            self.overworld_handle_transitions();
        } else {
            self.scroll_and_check_for_sow_exit();
        }
    }

    /// ROM: `Overworld_UseEntrance`
    pub(in crate::zelda_rtl) fn overworld_use_entrance(&mut self) {
        let xc = self.game_state.player.follower_link.x() >> 3;
        let yc = self.game_state.player.follower_link.y().wrapping_add(7);
        let mut pos = ((yc.wrapping_sub(self.game_state.world.scroll.overworld_offset_base_y())
            & self.game_state.world.scroll.overworld_offset_mask_y())
            * 8)
        .wrapping_add(
            xc.wrapping_sub(self.game_state.world.scroll.overworld_offset_base_x())
                & self.game_state.world.scroll.overworld_offset_mask_x(),
        );

        let tile = self.game_state.dungeon.room_tilemaps.bg2_tile_by_byte_pos(pos);
        let mut quarters = self.map8_quarters(tile);
        if self.game_state.player.follower_link.facing() == 0 {
            let mut a = quarters[1] & 0x41ff;
            if a == 0x00e9 {
                self.overworld_draw_map16_persist(pos, 0x0da4);
                self.overworld_draw_map16_persist(pos.wrapping_add(2), 0x0da6);
                self.signals_mut().set_sound_effect_2(21);
                self.request_background_stripes(BackgroundStripes::UploadBuffer);
                return;
            }
            if a != 0x0149 && a != 0x0169 {
                let neighbor = self.game_state.dungeon.room_tilemaps.bg2_tile(((pos >> 1) + 1) as usize);
                quarters = self.map8_quarters(neighbor);
                a = quarters[0] & 0x41ff;
                if a == 0x40e9 {
                    pos = pos.wrapping_sub(2);
                    self.overworld_draw_map16_persist(pos, 0x0da4);
                    self.overworld_draw_map16_persist(pos.wrapping_add(2), 0x0da6);
                    self.signals_mut().set_sound_effect_2(21);
                    self.request_background_stripes(BackgroundStripes::UploadBuffer);
                    return;
                }
                if a == 0x4149 || a == 0x4169 {
                    pos = pos.wrapping_sub(2);
                } else {
                    a = 0;
                }
            }
            if a == 0x0149 || a == 0x0169 || a == 0x4149 || a == 0x4169 {
                self.game_state.dungeon.doors.clear_door_open_counter_low();
                if a & 0x20 != 0 {
                    if self.game_state.inventory.save_progress.progress_indicator() & 0x0f < 3 {
                        self.game_state.dungeon.doors.set_door_open_counter_low(24);
                        self.game_state.dungeon.object_tracking
                            .set_big_rock_starting_address(pos.wrapping_sub(0x80));
                        self.signals_mut().set_sound_effect_2(21);
                        self.frame_mut().set_subsubmodule(0);
                        self.game_state.dungeon.doors.set_door_animation_step_low(0);
                        self.frame_mut().set_submodule(12);
                        return;
                    }
                } else {
                    self.game_state.dungeon.object_tracking
                        .set_big_rock_starting_address(pos.wrapping_sub(0x80));
                    self.signals_mut().set_sound_effect_2(21);
                    self.frame_mut().set_subsubmodule(0);
                    self.game_state.dungeon.doors.set_door_animation_step_low(0);
                    self.frame_mut().set_submodule(12);
                    return;
                }
            }
        }

        if !self.lookup_in_ow_entrance_tab(
            quarters[2] & 0x01ff,
            quarters[3] & 0x01ff,
        ) {
            self.set_big_key_door_message_triggered(0);
            return;
        }

        let lx = self.lookup_in_ow_entrance_tab2(pos);
        if lx < 0 {
            return;
        }
        let entrance = self
            .asset_raw(126)
            .expect("Overworld_UseEntrance missing kOverworld_Entrance_Id asset")[lx as usize];
        if self.game_state.sprites.follower_runtime.dropped() == 0
            && (self.game_state.player.follower_link.item_hold_pose() == 1
                || !self.can_enter_with_tagalong(i32::from(entrance).wrapping_sub(1)))
        {
            if self
                .game_state
                .world
                .transient
                .big_key_door_message_triggered()
                == 0
            {
                self.set_big_key_door_message_triggered(1);
                self.game_state.messaging.dialogue_message_index.set_value(5);
                self.main_show_text_message();
            }
        } else {
            self.region_mut().set_which_entrance(entrance);
            self.follower_link_state_mut().clear_auxiliary_state();
            self.follower_link_state_mut().set_incapacitated_timer(0);
            self.frame_mut().set_main_module(15);
            self.frame_mut().set_saved_module_for_menu(6);
            self.frame_mut().set_submodule(0);
            self.frame_mut().set_subsubmodule(0);
        }
    }

    /// ROM: `Overworld_AnimateEntrance`
    pub(in crate::zelda_rtl) fn overworld_animate_entrance(&mut self) {
        let j = self.special_entrance_trigger();
        self.follower_link_state_mut().set_immobilized_flag(j);
        self.frame_mut().set_modal_pause_flag(j);
        self.set_core_update_disable_flag(j);
        match j {
            1 => self.overworld_animate_entrance_palace_of_darkness(),
            2 => self.overworld_animate_entrance_skull(),
            3 => self.overworld_animate_entrance_mire(),
            4 => self.overworld_animate_entrance_turtle_rock(),
            5 => self.overworld_animate_entrance_ganons_tower(),
            _ => panic!("Overworld_AnimateEntrance invalid trigger_special_entrance: {j}"),
        }
    }

    pub(super) fn entrance_counter_inc_is(&mut self, target: u8) -> bool {
        self.increment_entrance_sequence_counter();
        self.entrance_sequence_counter() == target
    }

    pub(super) fn entrance_draw_tiles(&mut self, entries: &[(u16, u16)]) {
        for &(pos, tile) in entries {
            self.overworld_draw_map16_persist(pos, tile);
        }
        self.request_background_stripes(BackgroundStripes::UploadBuffer);
    }

    /// ROM: `OverworldEntrance_AdvanceAndBoom`
    pub(in crate::zelda_rtl) fn overworld_entrance_advance_and_boom(&mut self) {
        self.frame_mut().increment_subsubmodule();
        self.clear_entrance_sequence_counter();
        self.signals_mut().set_sound_effect_1(12);
        self.signals_mut().set_sound_effect_2(7);
    }

    /// ROM: `OverworldEntrance_PlayJingle`
    pub(in crate::zelda_rtl) fn overworld_entrance_play_jingle(&mut self) {
        self.signals_mut().set_sound_effect_2(27);
        self.clear_special_entrance_trigger();
        self.frame_mut().set_subsubmodule(0);
        self.clear_core_update_disable_flag();
        self.follower_link_state_mut().clear_immobilized();
        self.frame_mut().clear_modal_pause_flag();
        self.scroll_mut().set_bg1_offsets(0, 0);
    }

    /// ROM: `OverworldEntrance_DrawManyTR`
    pub(in crate::zelda_rtl) fn overworld_entrance_draw_many_tr(&mut self) {
        for (i, pos) in TURTLE_ROCK_ENTRANCE_DRAW_POSITIONS.into_iter().enumerate() {
            self.overworld_draw_map16_persist(pos, 0x0e78 + i as u16);
        }
        self.request_background_stripes(BackgroundStripes::UploadBuffer);
        self.set_core_update_disable_flag(1);
    }

    /// ROM: `Overworld_AnimateEntrance_PoD`
    pub(in crate::zelda_rtl) fn overworld_animate_entrance_palace_of_darkness(&mut self) {
        match self.game_state.frame.subsubmodule {
            0 => {
                if !self.entrance_counter_inc_is(0x40) {
                    return;
                }
                self.overworld_entrance_advance_and_boom();
                self.overworld_mut().event_info.set_event_bits(0x5e, 0x20);
                self.entrance_draw_tiles(&[
                    (0x01e6, 0x0e31),
                    (0x02ea, 0x0e30),
                    (0x026a, 0x0e26),
                    (0x02ea, 0x0e27),
                ]);
            }
            1 => {
                if !self.entrance_counter_inc_is(0x20) {
                    return;
                }
                self.overworld_entrance_advance_and_boom();
                self.entrance_draw_tiles(&[(0x026a, 0x0e28), (0x02ea, 0x0e29)]);
            }
            2 => {
                if !self.entrance_counter_inc_is(0x20) {
                    return;
                }
                self.overworld_entrance_advance_and_boom();
                self.entrance_draw_tiles(&[(0x026a, 0x0e2a), (0x02ea, 0x0e2b), (0x036a, 0x0e2c)]);
            }
            3 => {
                if !self.entrance_counter_inc_is(0x20) {
                    return;
                }
                self.overworld_entrance_advance_and_boom();
                self.entrance_draw_tiles(&[(0x026a, 0x0e2d), (0x02ea, 0x0e2e), (0x036a, 0x0e2f)]);
            }
            4 => {
                if self.entrance_counter_inc_is(0x20) {
                    self.overworld_entrance_play_jingle();
                }
            }
            _ => {}
        }
    }

    /// ROM: `Overworld_AnimateEntrance_Skull`
    pub(in crate::zelda_rtl) fn overworld_animate_entrance_skull(&mut self) {
        let entries: &[(u16, u16)] = match self.game_state.frame.subsubmodule {
            0 => {
                if !self.entrance_counter_inc_is(4) {
                    return;
                }
                &[(0x409 * 2, 0x0e06), (0x40a * 2, 0x0e06)]
            }
            1 => {
                if !self.entrance_counter_inc_is(12) {
                    return;
                }
                &[
                    (0x3c8 * 2, 0x0e07),
                    (0x3c9 * 2, 0x0e08),
                    (0x3ca * 2, 0x0e09),
                    (0x3cb * 2, 0x0e0a),
                ]
            }
            2 => {
                if !self.entrance_counter_inc_is(12) {
                    return;
                }
                &[
                    (0x388 * 2, 0x0e07),
                    (0x389 * 2, 0x0e08),
                    (0x38a * 2, 0x0e09),
                    (0x38b * 2, 0x0e0a),
                ]
            }
            3 => {
                if !self.entrance_counter_inc_is(12) {
                    return;
                }
                &[
                    (0x2c8 * 2, 0x0e11),
                    (0x2cb * 2, 0x0e12),
                    (0x308 * 2, 0x0e0d),
                    (0x309 * 2, 0x0e0e),
                    (0x30a * 2, 0x0e0f),
                    (0x30b * 2, 0x0e10),
                    (0x349 * 2, 0x0e0b),
                    (0x34a * 2, 0x0e0c),
                ]
            }
            4 => {
                if !self.entrance_counter_inc_is(12) {
                    return;
                }
                &[
                    (0x2c8 * 2, 0x0e13),
                    (0x2cb * 2, 0x0e14),
                    (0x308 * 2, 0x0e15),
                    (0x309 * 2, 0x0e16),
                    (0x30a * 2, 0x0e17),
                    (0x30b * 2, 0x0e18),
                    (0x349 * 2, 0x0e19),
                    (0x34a * 2, 0x0e1a),
                ]
            }
            _ => return,
        };
        self.clear_entrance_sequence_counter();
        self.frame_mut().increment_subsubmodule();
        if self.game_state.frame.subsubmodule == 1 {
            let screen = self.game_state.world.location.overworld_screen_index() as usize;
            self.overworld_mut().event_info.set_event_bits(screen, 0x20);
        }
        self.entrance_draw_tiles(entries);
        self.signals_mut().set_sound_effect_2(0x16);
        if self.game_state.frame.subsubmodule == 5 {
            self.overworld_entrance_play_jingle();
        }
    }

    pub(super) fn draw_mire_body(&mut self, start: u16) {
        for (i, pos) in MIRE_ENTRANCE_BODY_POSITIONS.into_iter().enumerate() {
            self.overworld_draw_map16_persist(pos, start + i as u16);
        }
        self.request_background_stripes(BackgroundStripes::UploadBuffer);
    }

    pub(super) fn draw_mire_row(&mut self, row: u16, start: u16) -> u16 {
        for i in 0..4 {
            self.overworld_draw_map16_persist(row + i * 2, start + i);
        }
        start + 4
    }

    /// ROM: `Overworld_AnimateEntrance_Mire`
    pub(in crate::zelda_rtl) fn overworld_animate_entrance_mire(&mut self) {
        if self.game_state.frame.subsubmodule >= 2 {
            let x = if self.game_state.frame.frame_counter & 1 != 0 {
                (-1i16) as u16
            } else {
                1
            };
            self.scroll_mut().set_bg1_x_offset(x);
            self.scroll_mut().set_bg1_y_offset(x.wrapping_neg());
        }

        match self.game_state.frame.subsubmodule {
            0 => {
                self.increment_entrance_sequence_counter();
                let mut j = self.entrance_sequence_counter() as u16;
                if j < 32 {
                    return;
                }
                j -= 32;
                if j == 207 {
                    self.frame_mut().set_subsubmodule(1);
                    self.clear_entrance_sequence_counter();
                }
                self.display_update().set_sub_screen_layers(u8::from(
                    MIRE_ENTRANCE_MASK_BITS[(j >> 3) as usize] & (0x80 >> (j & 7)) != 0,
                ));
            }
            1 | 2 => {
                self.increment_entrance_sequence_counter();
                let j = self.entrance_sequence_counter();
                if j == 16 {
                    self.frame_mut().increment_subsubmodule();
                    self.signals_mut().set_ambient_sound_effect(7);
                }
                if j == 72 {
                    self.overworld_entrance_advance_and_boom();
                    let screen = self.game_state.world.location.overworld_screen_index() as usize;
                    self.overworld_mut().event_info.set_event_bits(screen, 0x20);
                    self.draw_mire_body(0x0e48);
                }
            }
            3 => {
                if self.entrance_counter_inc_is(72) {
                    self.overworld_entrance_advance_and_boom();
                    let j = self.draw_mire_row(0x05a2, 0x0e54);
                    self.draw_mire_body(j);
                }
            }
            4 => {
                if self.entrance_counter_inc_is(80) {
                    self.overworld_entrance_advance_and_boom();
                    let j = self.draw_mire_row(0x0522, 0x0e64);
                    let j = self.draw_mire_row(0x05a2, j);
                    self.draw_mire_body(j);
                }
            }
            5 => {
                if self.entrance_counter_inc_is(128) {
                    self.overworld_entrance_play_jingle();
                    self.signals_mut().set_ambient_sound_effect(5);
                }
            }
            _ => {}
        }
    }

    /// ROM: `Overworld_AnimateEntrance_TurtleRock`
    pub(in crate::zelda_rtl) fn overworld_animate_entrance_turtle_rock(&mut self) {
        let x = if self.game_state.frame.frame_counter & 1 != 0 {
            (-1i16) as u16
        } else {
            1
        };
        self.scroll_mut().set_bg1_x_offset(x);
        self.scroll_mut().set_bg1_y_offset(x.wrapping_neg());

        match self.game_state.frame.subsubmodule {
            0 => {
                let screen = self.game_state.world.location.overworld_screen_index() as usize;
                self.overworld_mut().event_info.set_event_bits(screen, 0x20);
                self.display_update()
                    .dungeon_approach_fixed_color_variable(0);
                self.turtle_rock_vram_common(0x10);
            }
            1 => self.turtle_rock_vram_common(0x14),
            2 => self.turtle_rock_vram_common(0x18),
            3 => self.turtle_rock_vram_common(0x1c),
            4 => {
                for i in 0..8 {
                    self.display_update().set_main_color_constant(0x58 + i, 0);
                    self.display_update().set_aux_color_constant(0x68 + i, 0);
                }
                self.ppu_scroll_mut().copy_bg2_live_to_bg1_live();
                self.frame_mut().increment_subsubmodule();
                self.signals_mut().increment_cgram_update_flag();
            }
            5 => {
                self.overworld_entrance_draw_many_tr();
                self.display_update().set_sub_screen_layers(1);
                self.set_color_window_selection(2);
                self.set_color_math_control(0x22);
                let end = self.game_state.display.vram_upload_cursor_usize();
                let mut off = 0usize;
                while off != end {
                    let v0 = self.vram_upload_buffer_word(off) | 0x10;
                    self.display_update().write_vram_upload_buffer_word(off, v0);
                    for word in [2usize, 3] {
                        let offset = off + word * 2;
                        if self.vram_upload_buffer_word(offset) == 0x08aa {
                            self.display_update()
                                .write_vram_upload_buffer_word(offset, 0x01e3);
                        }
                    }
                    off += 8;
                }
                self.clear_entrance_sequence_counter();
                self.frame_mut().increment_subsubmodule();
            }
            6 => {
                if self.game_state.frame.frame_counter & 1 == 0 {
                    if self.entrance_sequence_counter() & 7 == 0 {
                        self.palette_filter_restore_additive(0xb0, 0xc0);
                        self.palette_filter_restore_subtractive(0xd0, 0xe0);
                        self.signals_mut().increment_cgram_update_flag();
                        self.signals_mut().set_sound_effect_2(2);
                    }
                    self.decrement_entrance_sequence_counter();
                    if self.entrance_sequence_counter() == 0 {
                        self.set_entrance_sequence_counter(0x30);
                        self.frame_mut().increment_subsubmodule();
                    }
                }
            }
            7 => {
                if self.game_state.frame.frame_counter & 1 == 0
                    && self.entrance_sequence_counter() & 7 == 0
                {
                    self.signals_mut().set_sound_effect_2(2);
                }
                self.decrement_entrance_sequence_counter();
                if self.entrance_sequence_counter() == 0 {
                    self.overworld_entrance_draw_many_tr();
                    self.display_update().set_sub_screen_layers(0);
                    self.set_color_window_selection(0x82);
                    self.set_color_math_control(0x20);
                    self.frame_mut().increment_subsubmodule();
                    self.signals_mut().set_ambient_sound_effect(5);
                }
            }
            8 => self.overworld_entrance_play_jingle(),
            _ => {}
        }
    }

    pub(super) fn turtle_rock_vram_common(&mut self, first: u16) {
        self.display_update()
            .write_vram_upload_buffer_word(0, first);
        self.display_update()
            .write_vram_upload_buffer_word(2, 0xfe47);
        self.display_update()
            .write_vram_upload_buffer_word(4, 0x01e3);
        self.write_vram_upload_buffer_byte(6, 0xff);
        self.frame_mut().increment_subsubmodule();
        self.request_background_stripes(BackgroundStripes::UploadBuffer);
    }

    /// ROM: `Overworld_AnimateEntrance_GanonsTower`
    pub(in crate::zelda_rtl) fn overworld_animate_entrance_ganons_tower(&mut self) {
        match self.game_state.frame.subsubmodule {
            0 | 1 => {
                let screen = self.game_state.world.location.overworld_screen_index() as usize;
                self.overworld_mut().event_info.set_event_bits(screen, 0x20);
                self.ganon_tower_entrance_func1();
            }
            2 => {
                self.ganon_tower_entrance_func1();
                if self.game_state.display.sub_screen_layers == 0 {
                    self.display_update().set_sub_screen_layers(1);
                    self.increment_entrance_sequence_counter();
                    if self.entrance_sequence_counter() == 3 {
                        self.clear_entrance_sequence_counter();
                        self.signals_mut().set_ambient_sound_effect(7);
                    } else {
                        self.frame_mut().set_subsubmodule(0);
                    }
                }
            }
            3 => self.ganon_tower_draw_after(
                48,
                &[
                    (0x045e, 0x0e88),
                    (0x0460, 0x0e89),
                    (0x04de, 0x0ea2),
                    (0x04e0, 0x0ea3),
                    (0x055e, 0x0e8a),
                    (0x0560, 0x0e8b),
                ],
            ),
            4 => self.ganon_tower_draw_after(
                48,
                &[
                    (0x045e, 0x0e8c),
                    (0x0460, 0x0e8d),
                    (0x04de, 0x0e8e),
                    (0x04e0, 0x0e8f),
                    (0x055e, 0x0e90),
                    (0x0560, 0x0e91),
                ],
            ),
            5 => self.ganon_tower_draw_after(
                52,
                &[
                    (0x045e, 0x0e92),
                    (0x0460, 0x0e93),
                    (0x04de, 0x0e94),
                    (0x04e0, 0x0e94),
                    (0x055e, 0x0e95),
                    (0x0560, 0x0e95),
                ],
            ),
            6 => self.ganon_tower_draw_after(
                32,
                &[
                    (0x045e, 0x0e96),
                    (0x0460, 0x0e97),
                    (0x04de, 0x0e98),
                    (0x04e0, 0x0e99),
                ],
            ),
            7 => self.ganon_tower_draw_after(32, &[(0x04de, 0x0e9a), (0x04e0, 0x0e9b)]),
            8 => self.ganon_tower_draw_after(
                32,
                &[
                    (0x04de, 0x0e9c),
                    (0x04e0, 0x0e9d),
                    (0x055e, 0x0e9e),
                    (0x0560, 0x0e9f),
                ],
            ),
            9 => self.ganon_tower_draw_after(32, &[(0x055e, 0x0e9a), (0x0560, 0x0e9b)]),
            10 => self.ganon_tower_draw_after(
                32,
                &[
                    (0x055e, 0x0e9c),
                    (0x0560, 0x0e9d),
                    (0x05de, 0x0ea0),
                    (0x05e0, 0x0ea1),
                ],
            ),
            11 => {
                if self.entrance_counter_inc_is(32) {
                    self.signals_mut().set_ambient_sound_effect(5);
                    self.overworld_entrance_advance_and_boom();
                    self.entrance_draw_tiles(&[(0x05de, 0x0e9a), (0x05e0, 0x0e9b)]);
                }
            }
            12 => {
                if self.entrance_counter_inc_is(72) {
                    self.overworld_entrance_play_jingle();
                    self.clear_entrance_sequence_counter();
                    self.signals_mut().set_music_control(13);
                    self.signals_mut().set_ambient_sound_effect(9);
                }
            }
            _ => {}
        }
    }

    pub(super) fn ganon_tower_draw_after(&mut self, target: u8, entries: &[(u16, u16)]) {
        if self.entrance_counter_inc_is(target) {
            self.overworld_entrance_advance_and_boom();
            self.entrance_draw_tiles(entries);
        }
    }

    pub(in crate::zelda_rtl) fn adjust_link_bunny_status(&mut self) {
        if self.game_state.inventory.items.moon_pearl() != 0 {
            self.force_nonbunny_status();
        }
    }

    pub(in crate::zelda_rtl) fn force_nonbunny_status(&mut self) {
        self.follower_link_state_mut().set_handler_state(0);
        self.follower_link_state_mut().clear_temp_bunny_timer();
        self.follower_link_state_mut().clear_bunny_transform_flags();
        if self.game_state.enhanced_features.has(4) {
            self.follower_link_state_mut().clear_running();
        }
    }

    pub(in crate::zelda_rtl) fn recover_position_after_drowning(&mut self) {
        self.follower_link_state_mut()
            .restore_position_from_cached();
        let cached_bounds = (
            self.game_state.world.transient.cached_room_bounds_y_start(),
            self.game_state.world.transient.cached_room_bounds_y_end(),
            self.game_state.world.transient.cached_room_bounds_x_start(),
            self.game_state.world.transient.cached_room_bounds_x_end(),
        );
        self.room_bounds_mut()
            .restore_from_cached_safe_return_bounds(
                cached_bounds.0,
                cached_bounds.1,
                cached_bounds.2,
                cached_bounds.3,
            );

        self.camera_mut().restore_scroll_targets_from_cached();

        if self.game_state.world.location.is_indoors() {
            self.camera_mut().restore_camera_y_from_cached_indoor();
            self.camera_mut().restore_camera_x_from_cached_indoor();
        }
        self.restore_quadrant_fullsize_from_cached();
        self.follower_link_state_mut()
            .restore_quadrants_from_cached();
        if self.game_state.world.location.is_outdoors() {
            self.camera_mut().update_camera_hi_outdoor();
        }

        self.follower_link_state_mut().restore_facing_from_cached();
        self.follower_link_state_mut()
            .restore_lower_level_state_from_cached();
        let doorway_state = self
            .game_state
            .world
            .transient
            .is_standing_in_doorway_cached();
        self.follower_link_state_mut()
            .set_doorway_state(doorway_state);
        self.game_state.dungeon.stair_movement.restore_cached_floor();
        self.follower_link_state_mut().set_visibility_status(0);
        self.follower_link_state_mut().set_blink_countdown(0x90);
        self.dungeon_play_blip_and_cache_quadrant_visits();
        self.follower_link_state_mut()
            .clear_sprite_damage_disable_timer();
        self.link_reset_state_after_damaging_pit();
        self.follower_state_mut().set_appearance_none_flag(0);
        self.follower_initialize();
        self.dungeon_environment_mut()
            .clear_water_puzzle_state_changed();
        self.overworld_mut().map_ui.set_map_state(0);
        self.frame_mut().set_subsubmodule(0);
        self.overworld_mut().transition.clear_screen_transition();
        self.frame_mut().set_submodule(0);
        if self.game_state.inventory.player_resources.current_health() == 0 {
            let main_screen_layers = self.game_state.display.main_screen_layers;
            let sub_screen_layers = self.game_state.display.sub_screen_layers;
            // C: `mapbak_TM = TM_copy; mapbak_TS = TS_copy`. MAPBAK_TM/MAPBAK_TS are
            // owned by display.ppu_scroll_copy (the game-over restore reads them
            // from there and its bundle projects them on every scroll sync); a
            // separate world-transient copy re-stamped a stale subscreen mask over
            // this backup and the dungeon came back with BG1 on the subscreen
            // (f391181 scanline-0 gray).
            self.ppu_scroll_mut().set_mapbak_tm(main_screen_layers);
            self.ppu_scroll_mut().set_mapbak_ts(sub_screen_layers);
            self.frame_mut().save_main_module_for_menu();
            self.frame_mut().enter_module(18, 1);
            self.follower_link_state_mut().clear_blink_countdown();
        }
    }

    /// ROM: `Module09_2A_RecoverFromDrowning`
    pub(in crate::zelda_rtl) fn module09_2a_recover_from_drowning(&mut self) {
        match self.game_state.frame.subsubmodule {
            0 => self.module09_2a_00_scroll_to_land(),
            _ => self.recover_position_after_drowning(),
        }
    }

    /// ROM: `Module09_2A_00_ScrollToLand`
    pub(in crate::zelda_rtl) fn module09_2a_00_scroll_to_land(&mut self) {
        let cached_x = self.game_state.player.follower_link.cached_x();
        let cached_y = self.game_state.player.follower_link.cached_y();

        let mut x = self.game_state.player.follower_link.x();
        let mut xd = 0u16;
        if x != cached_x {
            let d = if x > cached_x { -1 } else { 1 };
            x = x.wrapping_add_signed(d);
            if x != cached_x {
                x = x.wrapping_add_signed(d);
            }
            xd = x.wrapping_sub(self.game_state.player.follower_link.x());
            self.follower_link_state_mut().set_x(x);
        }

        let mut y = self.game_state.player.follower_link.y();
        let mut yd = 0u16;
        if y != cached_y {
            let d = if y > cached_y { -1 } else { 1 };
            y = y.wrapping_add_signed(d);
            if y != cached_y {
                y = y.wrapping_add_signed(d);
            }
            yd = y.wrapping_sub(self.game_state.player.follower_link.y());
            self.follower_link_state_mut().set_y(y);
        }

        self.follower_link_state_mut()
            .set_movement_velocity_from_delta(xd, yd);
        if y == cached_y && x == cached_x {
            self.frame_mut().increment_subsubmodule();
            self.follower_link_state_mut().set_incapacitated_timer(0);
            self.game_state.sprite_battle.clear_damaging_enemies_timer();
        }
        self.overworld_operate_camera_scroll();
        if self.overworld().transition.has_direction_bits() {
            self.overworld_handle_map_scroll();
        }
    }

    pub(in crate::zelda_rtl) fn take_damage_from_pit(&mut self) {
        self.follower_link_state_mut().set_visibility_status(12);
        let submodule = if self.game_state.world.location.is_indoors() {
            20
        } else {
            42
        };
        self.frame_mut().set_submodule(submodule);
        let health = self.game_state.inventory.player_resources.decrement_current_health_by(8);
        if health >= 0xa8 {
            self.game_state.inventory.player_resources.set_current_health(0);
        }
    }

    /// ROM: `Overworld_GetPitDestination`
    pub(in crate::zelda_rtl) fn overworld_get_pit_destination(&mut self) {
        let x = self.game_state.player.follower_link.x() & !7;
        let y = self.game_state.player.follower_link.y() & !7;
        let ws = &self.game_state.world.scroll;
        let pos = ((y.wrapping_sub(ws.overworld_offset_base_y()) & ws.overworld_offset_mask_y())
            << 3)
            .wrapping_add(
                ((x >> 3).wrapping_sub(ws.overworld_offset_base_x()))
                    & ws.overworld_offset_mask_x(),
            );

        let fall_hole_area = self
            .asset_raw(127)
            .expect("Overworld_GetPitDestination missing kFallHole_Area asset");
        let fall_hole_pos = self
            .asset_raw(128)
            .expect("Overworld_GetPitDestination missing kFallHole_Pos asset");
        let fall_hole_entrances = self
            .asset_raw(129)
            .expect("Overworld_GetPitDestination missing kFallHole_Entrances asset");
        for i in (0..=18).rev() {
            if read_word_from_slice(fall_hole_pos, i * 2) == pos
                && read_word_from_slice(fall_hole_area, i * 2)
                    == self.game_state.world.region.overworld_area_index()
            {
                let entrance = fall_hole_entrances[i];
                self.region_mut().set_which_entrance(entrance);
                self.set_overworld_hole_scan_step(0);
                return;
            }
        }

        self.game_state.inventory.save_progress.set_dark_world_state(0);
        self.region_mut().set_which_entrance(130);
        self.set_overworld_hole_scan_step(0);
    }

    /// ROM: `Overworld_ToolAndTileInteraction`
    pub(in crate::zelda_rtl) fn overworld_tool_and_tile_interaction(&mut self, x: u16, y: u16) -> u16 {
        self.set_overworld_hole_tilemap_pos(0);
        self.tile_detect_position_mut().set_interacting_tile(0);

        let ws = &self.game_state.world.scroll;
        let pos = ((y.wrapping_sub(ws.overworld_offset_base_y()) & ws.overworld_offset_mask_y())
            .wrapping_mul(8))
        .wrapping_add(x.wrapping_sub(ws.overworld_offset_base_x()) & ws.overworld_offset_mask_x());
        let attr = self
            .game_state
            .dungeon
            .room_tilemaps
            .bg2_tile_by_byte_pos(pos);
        self.game_state
            .player
            .price_overworld_tool_tile_prefix(attr);
        // The selection prefix retains its early exits. This scope owns only
        // the mutation suffix; secret, packet and spawn children stay separate.

        let mut yv = 0u16;
        let mut check_secret = false;
        let mut memoize = false;

        let item_in_hand = self.game_state.player.follower_link.item_in_hand();
        let position_mode = self.game_state.player.follower_link.position_mode();
        if item_in_hand & 2 == 0 {
            if item_in_hand & 0x40 == 0 {
                if matches!(
                    attr,
                    0x034 | 0x071 | 0x035 | 0x10d | 0x10f | 0x0e1 | 0x0e2 | 0x0da | 0x0f8 | 0x10e
                ) {
                    if position_mode != 1 {
                        return attr;
                    }

                    if self.game_state.world.location.overworld_screen_index() == 0x2a
                        && pos == 0x0492 {  self.set_overworld_hole_tilemap_pos(pos); }

                    yv = 0x0dc9;
                    check_secret = true;
                    memoize = true;
                } else if attr == 0x037e {
                    if position_mode == 1 {
                        return attr;
                    }

                    self.tile_detect_position_mut()
                        .set_interaction_scratch_y(x.wrapping_mul(8).wrapping_sub(8));
                    self.tile_detect_position_mut()
                        .set_interaction_scratch_x(y.wrapping_sub(8) & !7);
                    self.tile_detect_position_mut().set_interacting_tile(3);
                    yv = 0x0dc5;
                    check_secret = true;
                    memoize = true;
                }
            }

            if !memoize {
                if attr == 0x036 || attr == 0x072a {
                    if position_mode != 1 {
                        self.tile_detect_position_mut()
                            .set_interaction_scratch_y((x & !1).wrapping_mul(8));
                        self.tile_detect_position_mut()
                            .set_interaction_scratch_x(y & !0x0f);
                        let terrain = if attr == 0x036 { 2 } else { 4 };
                        self.tile_detect_position_mut()
                            .set_interacting_tile(terrain);
                        yv = if attr == 0x072a { 0x0dc8 } else { 0x0dc7 };
                        check_secret = true;
                        memoize = true;
                    }
                } else {
                    return attr;
                }
            }
        } else if attr == 0x021b {
            self.signals_mut().set_sound_effect_1(17);
            self.handle_peg_puzzles(pos);
            yv = 0x0dcb;
            memoize = true;
        } else {
            self.overworld_pick_hammer_sfx(attr);
            return attr;
        }

        if memoize {
            if check_secret {
                let (secret, _carry) = self.overworld_reveal_secret_result(pos);

                if secret != 0 {
                    yv = secret;
                }
            }

            self.dungeon_room_tilemaps_mut()
                .set_bg2_tile_by_byte_pos(pos, yv);
            self.memorized_tiles_update()
                .overworld_memorize_map16_change(pos, yv);

            self.overworld_draw_map16(pos, yv);

            self.request_background_stripes(BackgroundStripes::UploadBuffer);
        }

        let map8_index = attr as usize * 4 + (((y & 8) >> 2) | (x & 1)) as usize;
        let map16_to_map8 = self
            .asset_raw(70)
            .expect("Overworld_ToolAndTileInteraction missing kMap16ToMap8 asset");
        let tile_attrs = self
            .asset_raw(163)
            .expect("Overworld_ToolAndTileInteraction missing kMap8DataToTileAttr asset");
        let map8 = read_word_from_slice(map16_to_map8, map8_index * 2);
        let tile_attr = tile_attrs[(map8 & 0x01ff) as usize] as u16;
        let terrain = self.game_state.player.tile_detection.interacting_tile();
        if terrain != 0 {
            let sx = self
                .game_state
                .player
                .tile_detection
                .interaction_scratch_y();
            let sy = self
                .game_state
                .player
                .tile_detection
                .interaction_scratch_x();
            self.sprite_spawn_immediately_smashed_terrain(terrain as u8, sx, sy);

            self.ancilla_add_bush_poof(sx, sy);
        }

        tile_attr
    }

    /// ROM: `Overworld_PickHammerSfx`
    pub(in crate::zelda_rtl) fn overworld_pick_hammer_sfx(&mut self, a: u16) {
        let map16_to_map8 = self
            .asset_raw(70)
            .expect("Overworld_PickHammerSfx missing kMap16ToMap8 asset");
        let tile_attrs = self
            .asset_raw(163)
            .expect("Overworld_PickHammerSfx missing kMap8DataToTileAttr asset");
        let map8 = read_word_from_slice(map16_to_map8, a as usize * 8);
        let attr = tile_attrs[(map8 & 0x01ff) as usize];
        let sound_effect_1 = if attr < 0x50 {
            return;
        } else if attr < 0x52 {
            26
        } else if attr == 0x54 {
            17
        } else if attr < 0x58 {
            5
        } else {
            return;
        };
        self.signals_mut().set_sound_effect_1(sound_effect_1);
    }

    /// ROM: `Overworld_HandleLiftableTiles`
    pub(in crate::zelda_rtl) fn overworld_handle_liftable_tiles(&mut self, pt_arg: &mut Point16U) -> u8 {
        let pos = self.overworld_get_link_map16_coords(pt_arg);
        let pt = *pt_arg;
        let a = self
            .game_state
            .dungeon
            .room_tilemaps
            .bg2_tile_by_byte_pos(pos);
        if matches!(a, 0x36d | 0x23b) {
            return self.smash_rock_pile_from_lift(a, pos, 0, pt);
        }
        if matches!(a, 0x36e | 0x23c) {
            return self.smash_rock_pile_from_lift(a, pos, 1, pt);
        }
        if matches!(a, 0x374 | 0x23d) {
            return self.smash_rock_pile_from_lift(a, pos, 2, pt);
        }
        if matches!(a, 0x375 | 0x23e) {
            return self.smash_rock_pile_from_lift(a, pos, 3, pt);
        }

        let y = match a {
            0x36 => Some(0x0dc7),
            0x72a => Some(0x0dc8),
            0x20f | 0x239 => Some(0x0dca),
            0x101 => Some(0x0dc6),
            _ => None,
        };
        if let Some(y) = y {
            return self.overworld_lifting_small_obj(a, pos, y, pt);
        }

        let t =
            a as usize * 4 + if pt.x & 8 != 0 { 2 } else { 0 } + if pt.y & 8 != 0 { 1 } else { 0 };
        let map16_to_map8 = self
            .asset_raw(70)
            .expect("Overworld_HandleLiftableTiles missing kMap16ToMap8 asset");
        let tile_attrs = self
            .asset_raw(163)
            .expect("Overworld_HandleLiftableTiles missing kMap8DataToTileAttr asset");
        let map8 = read_word_from_slice(map16_to_map8, t * 2);
        tile_attrs[(map8 & 0x01ff) as usize]
    }
}

#[test]
fn overworld_transition_phases_share_handlers_across_routes() {
    use TransitionPhase::*;
    for (offset, phase) in [LoadAuxGraphics, FinishGraphics, LoadMap, LoadSprites, StartScroll, Scroll, EaseOff]
        .into_iter().enumerate()
    {
        for start in [1, 15] {
            assert_eq!(TransitionPhase::decode(start + offset as u8), Some(phase));
        }
    }
    assert_eq!(TransitionPhase::decode(8), Some(Finalize));
    assert_eq!(TransitionPhase::decode(22), Some(FadeIn));
    assert_eq!(TransitionPhase::decode(0), None);
    assert_eq!(TransitionPhase::decode(255), None);
}

impl crate::game_state::PlayerState {
    // $1B:BD82..BE48 is the selection prefix, before any terrain mutation
    // or secret child. BF1A is owned only on the prefix's actual early exit.
    pub(super) fn price_overworld_tool_tile_prefix(&self, attr: u16) {
        let hand = self.follower_link.item_in_hand();
        if hand & 2 != 0 {
            return;
        }

        if hand & 0x40 != 0 {
            return;
        }

        for (value, _pc, _branch) in [
            (0x34, 0x1bbdef, 0x1bbdf7),
            (0x71, 0x1bbdf9, 0x1bbdfc),
            (0x35, 0x1bbdfe, 0x1bbe01),
            (0x10d, 0x1bbe03, 0x1bbe06),
            (0x10f, 0x1bbe08, 0x1bbe0b),
            (0xe1, 0x1bbe0d, 0x1bbe10),
            (0xe2, 0x1bbe12, 0x1bbe15),
            (0xda, 0x1bbe17, 0x1bbe1a),
            (0xf8, 0x1bbe1c, 0x1bbe1f),
            (0x10e, 0x1bbe21, 0x1bbe24),
        ] {
            if attr == value {
                return;
            }
        }

        if attr == 0x37e {
            return;
        }

        if attr == 0x36 {
            return;
        }

        if attr == 0x72a {}
    }
}
