//! Module 12 game-over sequence, iris wipe, revival fairy, and save/continue.

use super::*;
use zelda3_palette::sprite::EnvironmentPalette;

impl ZeldaState {
    /// ROM: `Animate_GAMEOVER_Letters`
    pub(in crate::zelda_rtl) fn animate_gameover_letters(&mut self) {
        match self.ancilla(0).ancilla_type {
            0 => self.frame_mut().increment_submodule(),
            1 => self.game_over_text_sweep_left(),
            2 => self.game_over_text_unfurl_right(),
            3 => self.game_over_text_draw(),
            _ => {}
        }
    }

    /// ROM: `GameOverText_SweepLeft`
    pub(in crate::zelda_rtl) fn game_over_text_sweep_left(&mut self) {
        let mut k = self.game_state.minigame.flag_boomerang_in_place() as usize;
        self.sprite_system_mut().set_cur_object_index(k as u8);
        self.ancilla_mut(k).set_x_velocity(0x80);
        self.sprite_update().ancilla_move_x(k);
        if self.ancilla(k).x() < u16::from(GAME_OVER_SWEEP_LEFT_X_TARGETS[k]) {
            self.ancilla_mut(k)
                .set_x_low(GAME_OVER_SWEEP_LEFT_X_TARGETS[k]);
            k += 1;
            self.game_state.minigame
                .set_flag_boomerang_in_place(k as u8);
            if k == 8 {
                self.game_state.minigame.set_flag_boomerang_in_place(7);
                self.ancilla_mut(0).increment_ancilla_type();
                self.messaging_state_mut().clear_game_over_letter_cursor();
                self.signals_mut().set_sound_effect_2(38);
                self.game_over_text_draw();
                return;
            }
        }
        if k == 7 {
            let mut j = 6i32;
            let x = self.ancilla(k).x_low;
            while j != i32::from(self.game_state.messaging.runtime.game_over_letter_cursor()) {
                self.ancilla_mut(j as usize).set_x_low(x);
                j -= 1;
            }
            let hookshot = self.game_state.messaging.runtime.game_over_letter_cursor() as usize;
            if self.ancilla(k).x() < u16::from(GAME_OVER_SWEEP_LEFT_X_TARGETS[hookshot]) {
                self.messaging_state_mut()
                    .decrement_game_over_letter_cursor();
            }
        }
        self.game_over_text_draw();
    }

    /// ROM: `GameOverText_UnfurlRight`
    pub(in crate::zelda_rtl) fn game_over_text_unfurl_right(&mut self) {
        let mut k = self.game_state.minigame.flag_boomerang_in_place() as usize;
        self.sprite_system_mut().set_cur_object_index(k as u8);
        self.ancilla_mut(k).set_x_velocity(0x60);
        self.sprite_update().ancilla_move_x(k);
        let j = self.game_state.messaging.runtime.game_over_letter_cursor() as usize;
        if self.ancilla(k).x() >= u16::from(GAME_OVER_UNFURL_RIGHT_X_TARGETS[j]) {
            self.ancilla_mut(j)
                .set_x_low(GAME_OVER_UNFURL_RIGHT_X_TARGETS[j]);
            self.messaging_state_mut()
                .increment_game_over_letter_cursor();
            if self.game_state.messaging.runtime.game_over_letter_cursor() == 8 {
                self.frame_mut().increment_submodule();
                self.ancilla_mut(0).increment_ancilla_type();
                self.game_over_text_draw();
                return;
            }
        }
        let end =
            i32::from(self.game_state.messaging.runtime.game_over_letter_cursor()).wrapping_sub(1);
        k = self.game_state.minigame.flag_boomerang_in_place() as usize;
        let mut j = k as i32;
        let x = self.ancilla(k).x_low;
        loop {
            self.ancilla_mut(j as usize).set_x_low(x);
            j -= 1;
            if j == end {
                break;
            }
        }
        self.game_over_text_draw();
    }

    /// ROM: `Module12_GameOver`
    pub(in crate::zelda_rtl) fn module12_game_over(&mut self) {
        match self.game_state.frame.submodule {
            0 => self.game_over_advance_immediately(),
            1 => self.death_func1(),
            2 => self.game_over_delay_before_iris(),
            3 => self.game_over_iris_wipe(),
            4 => self.death_func4(),
            5 => self.game_over_splat_and_fade(),
            6 => self.death_func6(),
            7 => self.animate_gameover_letters_bounce(),
            8 => self.game_over_finalize_gameovr(),
            9 => self.game_over_save_and_or_continue(),
            10 => self.game_over_initialize_revival_fairy(),
            11 => self.revival_fairy_main_bounce(),
            12 => self.game_over_rise_a_little(),
            13 => self.game_over_restore0d(),
            14 => self.game_over_restore0e(),
            15 => self.game_over_resituate_link(),
            _ => {}
        }
        if self.game_state.frame.submodule != 9 {
            self.link_oam_main();
        }
    }

    /// ROM: `GameOver_AdvanceImmediately`
    pub(in crate::zelda_rtl) fn game_over_advance_immediately(&mut self) {
        self.frame_mut().increment_submodule();
        self.death_func1();
    }

    /// ROM: `Death_Func1`
    pub(in crate::zelda_rtl) fn death_func1(&mut self) {
        let current_music = self.game_state.system_signals.current_music_control();
        let ambient_sound = self.game_state.system_signals.last_ambient_sound_effect();
        self.signals_mut().set_death_backup_current_music(current_music);
        self.signals_mut().set_death_backup_ambient_sound(ambient_sound);
        self.signals_mut().set_music_control(0xf1);
        self.signals_mut().set_ambient_sound_effect(5);
        self.overworld_mut().map_ui.set_map_state(5);
        self.follower_link_state_mut().clear_conveyor_belt_state();
        self.tile_detect_position_mut().set_layer_collision_flags(0);
        self.follower_link_state_mut().clear_cape_mode();
        let palette_filter_countdown = self.game_state.display.palette_filter.countdown_word();
        let darkening_or_lightening_screen = self
            .game_state
            .display
            .palette_filter
            .darkening_or_lightening_screen_word();
        self.ppu_scroll_mut().set_mapbak_bg1_x_offset(palette_filter_countdown);
        self.ppu_scroll_mut().set_mapbak_bg1_y_offset(darkening_or_lightening_screen);
        let palette = self
            .game_state
            .display
            .palette_buffer
            .aux_visible_slice()
            .to_vec();
        self.display_update().backup_overworld_palette_from_tagged(
            &palette[..palette.len().min(256)],
            crate::game_state::PaletteSliceSource::MirrorBank(zelda3_palette::Bank::Aux),
        );
        self.clear_aux_visible_subpalettes();
        self.set_countdown_word(0);
        self.set_darkening_or_lightening_screen_word(0);
        self.scroll_mut().set_bg1_offsets(0, 0);
        let cgwsel = self
            .game_state
            .display
            .palette_filter
            .color_window_and_math_word();
        self.ppu_scroll_mut().set_mapbak_cgwsel_word(cgwsel);
        self.set_menu_timer(32);
        self.clear_floor_changed_timer_low();
        self.hud_floor_indicator();
        self.signals_mut().increment_hud_update_flag();
        self.signals_mut().set_ambient_sound_effect(5);
        self.frame_mut().increment_submodule();
    }

    /// ROM: `GameOver_DelayBeforeIris`
    pub(in crate::zelda_rtl) fn game_over_delay_before_iris(&mut self) {
        if self.tick_menu_timer() != 0 {
            return;
        }
        self.death_initialize_game_over_letters();
        self.iris_spotlight_close();
        self.set_object_color_window_selection(0x30);
        self.set_bg34_window_selection(0);
        self.frame_mut().increment_submodule();
    }

    /// ROM: `GameOver_IrisWipe`
    pub(in crate::zelda_rtl) fn game_over_iris_wipe(&mut self) {
        self.palette_filter_restore_bg_substractive_strict();
        self.display_update().copy_color(
            (zelda3_palette::Bank::Main, 32),
            (zelda3_palette::Bank::Main, 0),
        );
        let bak = self.game_state.frame.main_module;
        self.iris_spotlight_configure_table();
        self.frame_mut().set_main_module(bak);
        if self.game_state.frame.submodule != 0 {
            return;
        }
        let bases = [0x20usize, 0x30, 0x40, 0x50, 0x60, 0x70];
        for store in 0..96 {
            let color = store / bases.len();
            let base = bases[store % bases.len()];
            self.display_update()
                .set_main_color_constant(base + color, 0x18);
        }
        self.display_update().set_main_color_constant(0, 0x18);
        self.display_update().set_main_color_constant(32, 0x18);
        self.display_update().iris_spotlight_reset_table();
        self.display_update().set_fixed_color_red(32);
        self.display_update().set_fixed_color_green(64);
        self.display_update().set_fixed_color_blue(128);
        self.set_bg12_window_selection(0);
        self.set_bg34_window_selection(0);
        self.set_object_color_window_selection(0);
        self.frame_mut().set_submodule(4);
        self.signals_mut().increment_cgram_update_flag();
        self.set_screen_brightness(15);
        self.set_main_screen_layers(20);
        self.display_update().set_sub_screen_layers(0);
        self.set_color_math_control(32);
        self.set_menu_timer(64);
        self.set_countdown(0);
        self.set_darkening_or_lightening_screen(0);
        self.death_prep_faint();
    }

    /// ROM: `GameOver_SplatAndFade`
    pub(in crate::zelda_rtl) fn game_over_splat_and_fade(&mut self) {
        if self.menu_delay_blocks_this_frame() {
            return;
        }
        self.palette_filter_restore_bg_substractive_strict();
        self.display_update().copy_color(
            (zelda3_palette::Bank::Main, 32),
            (zelda3_palette::Bank::Main, 0),
        );
        if self
            .game_state
            .display
            .palette_filter
            .darkening_or_lightening_screen()
            != 0xff
        {
            return;
        }
        self.clear_mosaic_level();
        self.display_update().clear_mosaic_direction();
        self.display_update().set_mosaic_copy(3);
        for i in 0..4 {
            if self.game_state.inventory.items.bottle(i) == 6 {
                self.game_state.inventory.items.set_bottle(i, 2);
                self.set_menu_timer(12);
                self.set_chr_halfslot_request(15);
                self.graphics_load_chr_half_slot();
                self.clear_chr_halfslot_request();
                self.frame_mut().set_submodule(10);
                return;
            }
        }
        self.game_state.dungeon.object_tracking
            .clear_changeable_object_index(0);
        self.game_state.dungeon.object_tracking
            .clear_changeable_object_index(1);
        self.request_graphics_upload(GraphicsUpload::GameOverText);
        self.set_core_update_disable_flag(22);
        self.frame_mut().increment_submodule();
    }

    /// ROM: `Death_Func6`
    pub(in crate::zelda_rtl) fn death_func6(&mut self) {
        self.set_menu_timer(12);
        self.set_chr_halfslot_request(15);
        self.graphics_load_chr_half_slot();
        self.clear_chr_halfslot_request();
        self.set_sp6r_indoors(EnvironmentPalette::PeachAndLilac as u8);
        self.select_overworld_aux_palette_offset();
        self.palette_load_sprite_environment_dungeon();
        self.palette_load_sprite_main();
        self.signals_mut().increment_cgram_update_flag();
        self.frame_mut().increment_submodule();
        self.death_player_swoon();
    }

    /// ROM: `Death_Func4`
    pub(in crate::zelda_rtl) fn death_func4(&mut self) {
        self.death_player_swoon();
    }

    /// ROM: `Animate_GAMEOVER_Letters_bounce`
    pub(in crate::zelda_rtl) fn animate_gameover_letters_bounce(&mut self) {
        self.animate_gameover_letters();
    }

    /// ROM: `GameOver_Finalize_GAMEOVR`
    pub(in crate::zelda_rtl) fn game_over_finalize_gameovr(&mut self) {
        self.animate_gameover_letters();
        let bak1 = self.game_state.frame.main_module;
        let bak2 = self.game_state.frame.submodule;
        self.messaging_state_mut().set_module(2);
        self.render_text();
        self.frame_mut().set_submodule(bak2.wrapping_add(1));
        self.frame_mut().set_main_module(bak1);
        self.set_menu_timer(2);
        self.signals_mut().set_music_control(11);
    }

    fn update_game_over_selection(&mut self) {
        const SELECT: u8 = 0x20;
        const UP: u8 = 0x08;
        const DOWN: u8 = 0x04;
        const REPEAT_FRAMES: u8 = 12;

        // Select advances immediately. Held directions repeat only on expiry.
        let advance = if self.game_state.player.follower_link.filtered_joypad_h() & SELECT != 0 {
            true
        } else {
            if self.tick_menu_timer() != 0 {
                return;
            }
            let held = self.game_state.player.follower_link.joypad1h_last();
            if held & (UP | DOWN) == 0 {
                self.set_menu_timer(1);
                return;
            }
            held & DOWN != 0
        };

        if advance {
            self.frame_mut().increment_subsubmodule();
            if self.game_state.frame.subsubmodule >= 3 {
                self.frame_mut().set_subsubmodule(0);
            }
        } else {
            self.frame_mut().decrement_subsubmodule();
            if (self.game_state.frame.subsubmodule as i8).is_negative() {
                self.frame_mut().set_subsubmodule(2);
            }
        }
        self.set_menu_timer(REPEAT_FRAMES);
        self.signals_mut().set_sound_effect_2(32);
    }

    /// ROM: `GameOver_SaveAndOrContinue`
    pub(in crate::zelda_rtl) fn game_over_save_and_or_continue(&mut self) {
        self.game_over_animate_choice_fairy();
        self.animate_gameover_letters();
        self.update_game_over_selection();

        if ((self.game_state.player.follower_link.filtered_joypad_l() & 0xc0)
            | self.game_state.player.follower_link.filtered_joypad_h())
            & 0xd0
            == 0
        {
            return;
        }
        self.signals_mut().set_sound_effect_1(44);
        self.death_func15(self.game_state.frame.subsubmodule != 2);
    }

    /// ROM: `Death_Func15`
    pub(in crate::zelda_rtl) fn death_func15(&mut self, count_as_death: bool) {
        self.signals_mut().set_music_control(0xf1);
        if self.game_state.world.location.is_indoors() {
            self.dungeon_flag_room_data_quadrants();
        }
        self.adjust_link_bunny_status();
        if self.game_state.inventory.save_progress.progress_indicator() < 3 {
            self.game_state.inventory.save_progress.set_dark_world_state(0);
            if !self.game_state.inventory.items.has_moon_pearl() {
                self.force_nonbunny_status();
            }
        }
        if self.game_state.world.location.dungeon_room() == 0 {
            self.set_indoor_flag(0);
        }

        self.reset_some_things_after_death(self.game_state.world.location.dungeon_room() as u8);
        if matches!(
            self.game_state.sprites.follower_runtime.indicator(),
            6 | 9 | 10 | 13
        ) {
            self.follower_state_mut().set_indicator(0);
        }

        let health = POST_DEATH_HEALTH_BY_CAPACITY
            [(self.game_state.inventory.player_resources.health_capacity() >> 3) as usize];
        self.signals_mut().set_restart_check_flag(health);
        self.game_state.inventory.player_resources.set_current_health(health);
        let palace = self.game_state.inventory.save_progress.palace_index_x2();
        if palace != 0xff {
            let slot = if palace == 2 { 0 } else { palace } >> 1;
            let keys = self.game_state.inventory.player_resources.keys();
            self.game_state.inventory.dungeon_key_slots
                .set_keys_earned_slot(slot as usize, keys);
        }

        self.sprite_reset_all();
        if self
            .game_state
            .inventory
            .save_progress
            .total_death_save_counter_is_uninitialized()
            && (!self.game_state.enhanced_features.has(4096) || count_as_death)
        {
            self.game_state.inventory.save_progress
                .increment_pending_death_save_counter();
        }
        self.signals_mut().increment_game_over_check_flag();

        if self.game_state.frame.subsubmodule != 1 {
            if self.game_state.world.location.is_indoors() {
                if self.game_state.sprites.follower_runtime.indicator() != 1
                    && self.game_state.inventory.save_progress.palace_index_x2() != 0xff
                {
                    self.signals_mut().clear_restart_check_flag();
                } else {
                    self.signals_mut().set_queued_music_control(0);
                    self.set_indoor_flag(0);
                    if self.game_state.inventory.save_progress.dark_world_state() != 0 {
                        self.set_dungeon_room(32);
                    }
                }
            } else if self.game_state.inventory.save_progress.dark_world_state() != 0 {
                self.set_dungeon_room(32);
            }

            if self.game_state.inventory.save_progress.progress_indicator() != 0 {
                if self.game_state.frame.subsubmodule == 0 {
                    self.save_game_file();
                }
                self.frame_mut().enter_module(5, 0);
                self.clear_background_stripes();
            } else {
                let offset = self.selected_save_slot_source_offset();
                self.save_load_scratch_mut().set_source_offset(offset);
                self.signals_mut().clear_game_over_check_flag();
                self.copy_save_to_wram();
            }
        } else {
            if self.game_state.inventory.save_progress.progress_indicator() != 0 {
                self.save_game_file();
            }
            self.set_main_screen_layers(16);
            self.set_indoor_flag(0);
            self.death_func31();
            self.signals_mut().clear_restart_check_flag();
            self.signals_mut().clear_game_over_check_flag();
            self.signals_mut().set_queued_music_control(0);
            self.ppu_scroll_mut().set_bg1_h_copy2(0);
            self.ppu_scroll_mut().set_bg2_h_copy2(0);
            self.ppu_scroll_mut().set_bg3_h_copy2(0);
            self.ppu_scroll_mut().set_bg1_v_copy2(0);
            self.ppu_scroll_mut().set_bg2_v_copy2(0);
            self.ppu_scroll_mut().set_bg3_v_copy2(0);
            self.ppu_scroll_mut().set_bg1_h_copy(0);
            self.ppu_scroll_mut().set_bg2_h_copy(0);
            self.ppu_scroll_mut().set_bg1_v_copy(0);
            self.ppu_scroll_mut().set_bg2_v_copy(0);
            self.clear_live_save();
            self.signals_mut().select_overworld_song_bank();
            self.load_overworld_songs();
        }
    }

    /// ROM: `GameOver_AnimateChoiceFairy`
    pub(in crate::zelda_rtl) fn game_over_animate_choice_fairy(&mut self) {
        let screen_y = DEATH_SPR_Y0[self.game_state.frame.subsubmodule as usize];
        let tile_number = DEATH_SPR_CHAR0[(self.game_state.frame.frame_counter >> 3 & 1) as usize];
        self.oam_update().set_oam_plain(
            0x14,
            0x34,
            screen_y,
            tile_number,
            0x78,
            2,
        );
    }

    /// ROM: `GameOver_InitializeRevivalFairy`
    pub(in crate::zelda_rtl) fn game_over_initialize_revival_fairy(&mut self) {
        self.configure_revival_ancillae();
        self.game_state.inventory.player_resources.set_heart_filler(56);
        self.frame_mut().increment_submodule();
        self.overworld_mut().map_ui.set_map_state(0);
    }

    /// ROM: `RevivalFairy_Main_bounce`
    pub(in crate::zelda_rtl) fn revival_fairy_main_bounce(&mut self) {
        self.revival_fairy_main();
    }

    /// ROM: `GameOver_RiseALittle`
    pub(in crate::zelda_rtl) fn game_over_rise_a_little(&mut self) {
        if self.game_state.inventory.player_resources.heart_filler() == 0 {
            let palette = self
                .game_state
                .display
                .palette_buffer
                .overworld_palette_backup()[..256]
                .to_vec();
            self.display_update().copy_aux_visible_from_tagged(
                &palette,
                crate::game_state::PaletteSliceSource::MirrorBank(zelda3_palette::Bank::Backup),
            );
            self.clear_main_visible_subpalettes();
            self.display_update().set_main_color_constant(0, 0);
            self.set_countdown_word(0);
            self.set_darkening_or_lightening_screen_word(2);
            let cgwsel = self.game_state.display.ppu_scroll_copy.mapbak_cgwsel_word();
            self.set_color_window_and_math_word(cgwsel);
            self.frame_mut().increment_submodule();
        }
        self.revival_fairy_main();
        self.hud_refill_logic();
    }

    /// ROM: `GameOver_Restore0D`
    pub(in crate::zelda_rtl) fn game_over_restore0d(&mut self) {
        if !self
            .game_state
            .display
            .hud_state()
            .is_doing_heart_animation()
        {
            self.set_chr_halfslot_request(1);
            self.graphics_load_chr_half_slot();
            let fixed_color = self.game_state.dungeon.room_effects.fixed_color_plusminus();
            self.display_update()
                .dungeon_approach_fixed_color_variable(fixed_color);
            self.frame_mut().increment_submodule();
        }
        self.revival_fairy_main();
        self.hud_refill_logic();
    }

    /// ROM: `GameOver_Restore0E`
    pub(in crate::zelda_rtl) fn game_over_restore0e(&mut self) {
        self.graphics_load_chr_half_slot();
        let sub_screen_layers = self.game_state.display.ppu_scroll_copy.mapbak_ts();
        self.display_update()
            .set_sub_screen_layers(sub_screen_layers);
        self.frame_mut().increment_submodule();
    }

    /// ROM: `GameOver_ResituateLink`
    pub(in crate::zelda_rtl) fn game_over_resituate_link(&mut self) {
        self.palette_filter_restore_bg_additive_strict();
        self.display_update().copy_color(
            (zelda3_palette::Bank::Main, 32),
            (zelda3_palette::Bank::Main, 0),
        );
        if self.game_state.display.palette_filter.countdown() != 32 {
            return;
        }
        if self.game_state.world.location.is_outdoors() {
            self.overworld_set_fixed_col_and_scroll();
        }
        let sub_screen_layers = self.game_state.display.ppu_scroll_copy.mapbak_ts();
        self.display_update()
            .set_sub_screen_layers(sub_screen_layers);
        let saved_module = self.game_state.frame.saved_module_for_menu;
        self.frame_mut().enter_module(saved_module, 0);
        self.follower_link_state_mut().set_blink_countdown(144);
        let music = self.game_state.system_signals.death_backup_current_music();
        self.signals_mut().set_music_control(music);
        let ambient = self.game_state.system_signals.death_backup_ambient_sound();
        self.signals_mut().set_ambient_sound_effect(ambient);
        let palette_filter_countdown = self
            .game_state
            .display
            .ppu_scroll_copy
            .mapbak_bg1_x_offset();
        let darkening_or_lightening_screen = self
            .game_state
            .display
            .ppu_scroll_copy
            .mapbak_bg1_y_offset();
        self.set_countdown_word(palette_filter_countdown);
        self.set_darkening_or_lightening_screen_word(darkening_or_lightening_screen);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_timer_distinguishes_expiry_from_the_next_frame() {
        let mut state = ZeldaState::new();
        state.set_menu_timer(1);
        assert_eq!(state.tick_menu_timer(), 0);
        state.set_menu_timer(1);
        assert!(state.menu_delay_blocks_this_frame());
        assert!(!state.menu_delay_blocks_this_frame());
        assert_eq!(state.game_state.messaging.runtime.menu_animation_timer(), 0);
        assert_eq!(state.tick_menu_timer(), 255);
    }

    #[test]
    fn game_over_selection_wraps_repeats_and_prioritizes_select() {
        let mut state = ZeldaState::new();
        state.set_menu_timer(1);
        state.follower_link_state_mut().set_joypad1h_last(8);
        state.update_game_over_selection();
        assert_eq!(state.game_state.frame.subsubmodule, 2);
        assert_eq!(state.game_state.system_signals.sound_effect_2(), 32);
        state.signals_mut().set_sound_effect_2(0);
        for _ in 0..11 {
            state.update_game_over_selection();
            assert_eq!(state.game_state.frame.subsubmodule, 2);
            assert_eq!(state.game_state.system_signals.sound_effect_2(), 0);
        }
        state.update_game_over_selection();
        assert_eq!(state.game_state.frame.subsubmodule, 1);
        state.follower_link_state_mut().set_filtered_joypad_h(0x20);
        state.update_game_over_selection();
        assert_eq!(state.game_state.frame.subsubmodule, 2);
        state.update_game_over_selection();
        assert_eq!(state.game_state.frame.subsubmodule, 0);
    }
}
