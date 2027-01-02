//! Ending credits text scroll, attributions, final fade, and crystal cutscene polyhedral setup.

use super::*;

impl ZeldaState {
    pub(in crate::zelda_rtl) fn end_sequence_32(&mut self) {
        self.enable_force_blank();
        self.erase_tile_maps_triforce();
        self.transfer_font_to_vram();
        self.credits_load_cool_background();
        self.credits_initialize_polyhedral();
        self.set_screen_brightness(128);
        self.select_overworld_aux_palette_offset();
        self.set_hud_palette(1);
        self.palette_load_hud();
        self.signals_mut().increment_cgram_update_flag();
        self.game_state.inventory.save_progress.set_death_count_for_palace(4, 0);
        let palace_13 = self
            .game_state
            .inventory
            .save_progress
            .death_count_for_palace(13)
            .wrapping_add(
                self.game_state
                    .inventory
                    .save_progress
                    .pending_death_save_counter(),
            );
        self.game_state.inventory.save_progress
            .set_death_count_for_palace(13, palace_13);
        let mut sum = palace_13;
        for i in (0..=12).rev() {
            sum = sum.wrapping_add(
                self.game_state
                    .inventory
                    .save_progress
                    .death_count_for_palace(i),
            );
        }
        self.game_state.inventory.save_progress.set_total_death_save_counter(sum);
        self.game_state.inventory.save_progress.clear_pending_death_save_counter();
        let health = END_SEQUENCE_32_HEALTH_AFTER_DEATH
            [(self.game_state.inventory.player_resources.health_capacity() >> 3) as usize];
        self.game_state.inventory.player_resources.set_current_health(health);
        self.game_state.inventory.save_progress.set_dark_world_state(0x40);

        self.save_game_file();

        self.display_update().set_aux_color_constant(38, 0);
        self.display_update().set_main_color_constant(38, 0);
        self.display_update().set_aux_color_constant(0, 0);
        self.display_update().set_main_color_constant(0, 0);
        self.set_main_screen_layers(0x16);
        self.display_update().set_sub_screen_layers(0);
        self.ending_scratch_mut().set_primary_word(0x6800);
        self.ending_scratch_mut().set_secondary_word(0);
        self.clear_ending_palace_death_count_digit_step();
        self.ppu_scroll_mut().set_bg2_v_copy2((-0x48i16) as u16);
        self.ppu_scroll_mut().set_bg2_h_copy2(0x90);
        self.ppu_scroll_mut().set_bg3_v_copy2(0);
        self.ppu_scroll_mut().set_bg3_h_copy2(0);
        self.credits_add_next_attribution();
        self.signals_mut().set_music_control(0x22);
        self.set_color_window_selection(0);
        self.set_color_math_control(162);
        self.zelda_ppu_write(0x2108, 0x12);
        self.display_update().set_fixed_color_red(0x3f);
        self.display_update().set_fixed_color_green(0x5f);
        self.display_update().set_fixed_color_blue(0x9f);
        self.frame_mut().set_subsubmodule(64);
        self.set_screen_brightness(0);
        self.set_screen_effect(ScreenEffect::CreditsScroll);
        self.set_hdma_enable_mask(0x80);
        self.ppu_scroll_mut().copy_live_to_ppu_copy();
    }

    pub(in crate::zelda_rtl) fn credits_fade_out_fixed_col(&mut self) {
        self.frame_mut().decrement_subsubmodule();
        if self.game_state.frame.subsubmodule == 0 {
            self.frame_mut().set_subsubmodule(16);
            if self.game_state.display.palette_filter.fixed_color_red() != 32 {
                self.subtract_fixed_color_red(1);
            } else if self.game_state.display.palette_filter.fixed_color_green() != 64 {
                self.subtract_fixed_color_green(1);
            } else if self.game_state.display.palette_filter.fixed_color_blue() != 128 {
                self.subtract_fixed_color_blue(1);
            }
        }
    }

    pub(in crate::zelda_rtl) fn credits_fade_color_and_begin_animating(&mut self) {
        self.credits_fade_out_fixed_col();
        self.set_core_update_disable_flag(1);
        self.credits_animate_the_triangles();
        if self.game_state.frame.frame_counter & 3 == 0 {
            let bg2 = self
                .game_state
                .display
                .ppu_scroll_copy
                .bg2_h_copy2()
                .wrapping_add(1);
            self.ppu_scroll_mut().set_bg2_h_copy2(bg2);
            if bg2 == 0x0c00 {
                self.zelda_ppu_write(0x2108, 0x13);
            }
            let a1 = bg2 >> 1;
            let a0 = a1.wrapping_add(bg2);
            self.room_bounds_mut()
                .set_packed_bounds(a0, a0 >> 1, a1, a1 >> 1);
            if self.game_state.display.ppu_scroll_copy.bg3_v_copy2() == 3288 {
                self.ending_scratch_mut().set_primary_word(0x80);
                self.frame_mut().increment_submodule();
            } else {
                self.ppu_scroll_mut().add_bg3_v_copy2_signed(1);
                let bg3v = self.game_state.display.ppu_scroll_copy.bg3_v_copy2();
                if bg3v & 7 == 0 {
                    self.ending_scratch_mut().set_secondary_word(bg3v >> 3);
                    self.credits_add_next_attribution();
                }
            }
        }
        self.ppu_scroll_mut().copy_live_to_ppu_copy();
    }

    pub(in crate::zelda_rtl) fn credits_add_next_attribution(&mut self) {
        let mut dst = self.game_state.display.current_vram_upload_data_address();
        let mut r16 = self.game_state.dungeon.scratch_word.primary_word();

        self.display_update()
            .write_vram_upload_absolute_word(dst, r16.swap_bytes());
        self.display_update()
            .write_vram_upload_absolute_word(dst + 2, 0x3e40);
        let blank_tile = self.ending_asset_u16(76, 159);
        self.display_update()
            .write_vram_upload_absolute_word(dst + 4, blank_tile);
        dst += 6;

        let r18 = self.game_state.dungeon.scratch_word.secondary_word() as usize;
        if r18 < 394 {
            let text_off = self.ending_asset_u16(75, r18) as usize;
            let text = self
                .asset_raw(74)
                .unwrap_or_else(|| panic!("missing ending asset 74"))
                .to_vec();
            if text[text_off] != 0xff {
                let addr_delta = text[text_off] as u16;
                let n = text[text_off + 1];
                self.display_update().write_vram_upload_absolute_word(
                    dst,
                    r16.wrapping_add(addr_delta).swap_bytes(),
                );
                self.display_update()
                    .write_vram_upload_absolute_word(dst + 2, (n as u16).swap_bytes());
                dst += 4;
                let count = ((n.wrapping_add(1)) >> 1) as usize;
                for q in 0..count {
                    let ch = text[text_off + 2 + q] as usize;
                    let tile = self.ending_asset_u16(76, ch);
                    self.display_update()
                        .write_vram_upload_absolute_word(dst, tile);
                    dst += 2;
                }
            }

            let credits = &self.game_state.ending.credits;
            let which_idx = credits.palace_death_count_index();
            if credits.should_write_digit_for_scroll_y(
                (r18 as u16).wrapping_mul(2),
                CREDITS_ADD_NEXT_ATTRIBUTION_DIGITS_SCROLL_Y[which_idx],
            ) {
                let t = CREDITS_ADD_NEXT_ATTRIBUTION_DIGIT_CHARS[credits.digit_tile_base_index()];
                self.set_ending_death_count_digit_tile_base(t);
                self.display_update()
                    .write_vram_upload_absolute_word(dst, r16.wrapping_add(0x19).swap_bytes());
                self.display_update()
                    .write_vram_upload_absolute_word(dst + 2, 0x0500);
                let progress = &self.game_state.inventory.save_progress;
                let mut deaths = CREDITS_DEATH_COUNT_ORDER[which_idx].count(progress);
                if deaths >= 1000 {
                    deaths = 999;
                }
                self.display_update()
                    .write_vram_upload_absolute_word(dst + 8, t.wrapping_add(deaths % 10));
                deaths /= 10;
                self.display_update()
                    .write_vram_upload_absolute_word(dst + 6, t.wrapping_add(deaths % 10));
                deaths /= 10;
                self.display_update()
                    .write_vram_upload_absolute_word(dst + 4, t.wrapping_add(deaths));
                dst += 10;
                self.advance_ending_palace_death_count_digit_step();
            }
        }

        r16 = r16.wrapping_add(0x20);
        if r16 & 0x3ff == 0 {
            r16 = (r16 & 0x6800) ^ 0x800;
        }
        self.ending_scratch_mut().set_primary_word(r16);
        let upload_base = self.game_state.display.vram_upload_buffer_base();
        self.display_update()
            .set_vram_upload_cursor((dst - upload_base) as u16);
        self.write_vram_upload_absolute_byte(dst, 0xff);
        self.request_background_stripes(BackgroundStripes::UploadBuffer);
    }

    pub(super) fn credits_ending_sequence_text_payload(&self) -> Vec<u16> {
        let scene = (self.game_state.frame.submodule >> 1) as usize;
        let mut curo = self.ending_asset_u16(77, scene) as usize;
        let endo = self.ending_asset_u16(77, scene + 1) as usize;
        let data = self
            .asset_raw(78)
            .unwrap_or_else(|| panic!("missing ending asset 78"));
        let mut payload = Vec::new();
        while curo != endo {
            let a = u16::from_le_bytes([data[curo], data[curo + 1]]);
            let b = u16::from_le_bytes([data[curo + 2], data[curo + 3]]);
            payload.push(a);
            payload.push(b);
            let m = ((b >> 9) & 0x7f) as usize;
            curo += 4;
            for _ in 0..=m {
                let ch = data[curo] as usize;
                payload.push(self.ending_asset_u16(76, ch));
                curo += 1;
            }
        }
        payload
    }

    pub(in crate::zelda_rtl) fn credits_add_ending_sequence_text(&mut self) {
        let payload = self.credits_ending_sequence_text_payload();
        let base = self.game_state.display.vram_upload_buffer_base();
        self.display_update()
            .write_vram_upload_absolute_word(base, 0x0060);
        self.display_update()
            .write_vram_upload_absolute_word(base + 2, 0xfe47);
        let blank_tile = self.ending_asset_u16(76, 159);
        self.display_update()
            .write_vram_upload_absolute_word(base + 4, blank_tile);
        let dst = base + 6;
        for (index, &word) in payload.iter().enumerate() {
            self.display_update()
                .write_vram_upload_absolute_word(dst + index * 2, word);
        }
        let end = dst + payload.len() * 2;
        self.display_update()
            .set_vram_upload_cursor((end - base) as u16);
        self.write_vram_upload_absolute_byte(end, 0xff);
        self.request_background_stripes(BackgroundStripes::UploadBuffer);
    }

    pub(in crate::zelda_rtl) fn credits_brighten_triangles(&mut self) {
        if self.game_state.frame.frame_counter & 15 == 0 {
            self.increment_screen_brightness();
            if self.game_state.display.screen_brightness == 15 {
                self.frame_mut().increment_submodule();
            }
        }
        self.credits_animate_the_triangles();
    }

    pub(in crate::zelda_rtl) fn credits_stop_credits_scroll(&mut self) {
        if self.ending_scratch_mut().decrement_primary_low() == 0 {
            self.set_darkening_or_lightening_screen_word(0);
            self.set_countdown_word(0);
            self.set_mosaic_target_level_word(0x1f);
            self.frame_mut().increment_submodule();
            self.ending_scratch_mut().set_primary_word(0x00c0);
            self.ending_scratch_mut().set_secondary_word(0);
        }
        self.credits_animate_the_triangles();
    }

    pub(in crate::zelda_rtl) fn credits_fade_and_disperse_triangles(&mut self) {
        self.ending_scratch_mut().decrement_primary_low();
        if self.game_state.dungeon.scratch_word.secondary_low() == 0 {
            self.apply_palette_filter_bounce();
            if self.game_state.display.palette_filter.countdown() != 0 {
                self.credits_animate_the_triangles();
                return;
            }
            self.ending_scratch_mut().increment_secondary_low();
        }
        if self.game_state.dungeon.scratch_word.primary_low() != 0 {
            self.credits_animate_the_triangles();
            return;
        }
        self.frame_mut().increment_submodule();
        self.palette_filter_wish_ponds_inner();
    }

    pub(in crate::zelda_rtl) fn credits_fade_in_the_end(&mut self) {
        if self.game_state.frame.frame_counter & 7 == 0 {
            self.palette_filter_sp5f();
            if self.game_state.display.palette_filter.countdown() == 0 {
                self.frame_mut().increment_submodule();
            }
        }
        self.oam_update().credits_hang_forever();
    }

    pub(in crate::zelda_rtl) fn crystal_cutscene_initialize_polyhedral(&mut self) {
        // $1E:CDD9..CE02, straight-line.

        self.game_state.poly.poly_runtime_mut().set_config1(156);
        self.game_state.poly.poly_runtime_mut().set_color_mode(1);
        self.activate_nmi_thread();
        self.mark_poly_thread_go();
        self.game_state.poly.poly_runtime_mut().set_base_x(32);
        self.game_state.poly.poly_runtime_mut().set_base_y(32);
        self.game_state
            .poly
            .poly_runtime_mut()
            .set_shape_depth_bias_low(32);
        self.game_state.poly.poly_runtime_mut().set_model(0);
        self.game_state.poly.poly_runtime_mut().set_angle_a(16);
        self.display_update().set_sub_screen_layers(0);
        self.set_main_screen_layers(0x16);
    }
}

impl crate::zelda_rtl::OamUpdate<'_> {
    pub(in crate::zelda_rtl) fn credits_hang_forever(&mut self) {
        self.set_oam_plain(0, 0xa0, 0xb8, 0x00, 0x3b, 2);
        self.set_oam_plain(1, 0xb0, 0xb8, 0x02, 0x3b, 2);
        self.set_oam_plain(2, 0xc0, 0xb8, 0x04, 0x3b, 2);
        self.set_oam_plain(3, 0xd0, 0xb8, 0x06, 0x3b, 2);
    }
}
