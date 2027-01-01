//! Specialty palette filters (wish ponds, Agahnim, whirlpool, Trinexx), water HDMA window, star tiles, and peg updates.

use super::*;

impl ZeldaState {
    /// ROM: `PaletteFilter_WishPonds`
    pub(in crate::zelda_rtl) fn palette_filter_wish_ponds(&mut self) {
        self.display_update().set_sub_screen_layers(2);
        self.set_color_math_control(0x30);
        self.palette_filter_wish_ponds_inner();
    }

    /// ROM: `PaletteFilter_Crystal`
    pub(in crate::zelda_rtl) fn palette_filter_crystal(&mut self) {
        self.display_update().set_sub_screen_layers(1);
        self.palette_filter_wish_ponds_inner();
    }

    /// ROM: `PaletteFilter_WishPonds_Inner`
    pub(in crate::zelda_rtl) fn palette_filter_wish_ponds_inner(&mut self) {
        for i in 0..8 {
            self.display_update().set_main_color_constant(0xd0 + i, 0);
        }
        self.set_countdown_word(0);
        self.set_darkening_or_lightening_screen_word(2);
        self.signals_mut().increment_cgram_update_flag();
    }

    /// ROM: `PaletteFilter_RestoreSP5F`
    pub(in crate::zelda_rtl) fn palette_filter_restore_sp5f(&mut self) {
        for i in 0..8 {
            self.display_update()
                .copy_color((Bank::Aux, 208 + i), (Bank::Main, 208 + i));
        }
        self.display_update().set_sub_screen_layers(0);
        self.set_color_math_control(32);
        self.signals_mut().increment_cgram_update_flag();
    }

    /// ROM: `PaletteFilter_SP5F`
    pub(in crate::zelda_rtl) fn palette_filter_sp5f(&mut self) {
        for _ in 0..2 {
            self.display_update().palette_filter_range(208, 216);
            self.palette_filter_incr_countdown();
            if self.game_state.display.palette_filter.countdown_word() == 0 {
                break;
            }
        }
    }

    /// ROM: `KholdstareShell_PaletteFiltering`
    pub(in crate::zelda_rtl) fn kholdstare_shell_palette_filtering(&mut self) {
        let t = if self
            .game_state
            .enhanced_features
            .has(LOAD_GFX_FEATURES0_MISC_BUG_FIXES)
        {
            0x50
        } else {
            0x40
        };
        if self.game_state.frame.subsubmodule == 0 {
            for i in 0..8 {
                self.display_update()
                    .copy_color((Bank::Aux, t + i), (Bank::Main, t + i));
            }
            self.set_countdown_word(0);
            self.set_darkening_or_lightening_screen_word(0);
            self.signals_mut().increment_cgram_update_flag();
            self.frame_mut().set_subsubmodule(1);
            return;
        }
        for _ in 0..2 {
            self.display_update().palette_filter_range(t, t + 8);
            self.palette_filter_incr_countdown();
            if self.game_state.display.palette_filter.countdown_word() == 0 {
                self.display_update().set_sub_screen_layers(0);
                break;
            }
        }
    }

    pub(in crate::zelda_rtl) fn agahnim_warp_shadow_filter(&mut self, k: usize) {
        let pal_countdown = self.agahnim_palette_word(k);
        let darkening_screen = self.agahnim_palette_word(k + 3);
        self.set_countdown_word(pal_countdown);
        self.set_darkening_or_lightening_screen_word(darkening_screen);
        let t = AGAHNIM_WARP_SHADOW_PALETTE_OFFSETS[k] >> 1;
        for _ in 0..2 {
            self.display_update().palette_filter_range(t, t + 8);
            let countdown = self
                .game_state
                .display
                .palette_filter
                .countdown_word()
                .wrapping_add(1);
            self.set_countdown_word(countdown);
            if countdown == 0x1f {
                self.set_countdown_word(0);
                let screen = self
                    .game_state
                    .display
                    .palette_filter
                    .darkening_or_lightening_screen_word()
                    ^ 2;
                self.set_darkening_or_lightening_screen_word(screen);
                break;
            }
        }
        let pal_countdown = self.game_state.display.palette_filter.countdown_word();
        let darkening_screen = self
            .game_state
            .display
            .palette_filter
            .darkening_or_lightening_screen_word();
        self.set_agahnim_palette_word(k, pal_countdown);
        self.set_agahnim_palette_word(k + 3, darkening_screen);
        self.signals_mut().increment_cgram_update_flag();
    }

    /// ROM: `PaletteFilter_RestoreSubtractive`
    pub(in crate::zelda_rtl) fn palette_filter_restore_subtractive(
        &mut self,
        from: usize,
        to: usize,
    ) {
        self.display_update().transform_main_range(
            from >> 1,
            to >> 1,
            PaletteTransform::RestoreSubtractive,
        );
    }

    /// ROM: `PaletteFilter_InitializeWhiteFilter`
    pub(in crate::zelda_rtl) fn palette_filter_initialize_white_filter(&mut self) {
        for i in 0..256 {
            self.display_update().set_aux_color_constant(i, 0x7fff);
        }
        self.display_update()
            .copy_color((Bank::Main, 0), (Bank::Main, 32));
        self.set_countdown_word(0);
        self.set_darkening_or_lightening_screen_word(2);
        if self.game_state.world.location.overworld_screen_index() == 27 {
            self.display_update().set_aux_color_constant(0, 0);
            self.display_update().set_aux_color_constant(32, 0);
            self.display_update().set_main_color_constant(0, 0);
            self.display_update().set_main_color_constant(32, 0);
        }
        self.game_state.inventory.mirror_warp.set_animation_counter(8);
        self.game_state.inventory.mirror_warp.reset_load_step_counter();
    }

    /// ROM: `MirrorWarp_RunAnimationSubmodules`
    pub(in crate::zelda_rtl) fn mirror_warp_run_animation_submodules(&mut self) {
        let ctr = self.game_state.inventory.mirror_warp.decrement_animation_counter();
        if ctr != 0 {
            self.animate_mirror_warp();
            return;
        }
        self.game_state.inventory.mirror_warp.set_animation_counter(2);
        self.palette_filter_blinding_white();
    }

    /// ROM: `PaletteFilter_BlindingWhite`
    pub(in crate::zelda_rtl) fn palette_filter_blinding_white(&mut self) {
        if self
            .game_state
            .display
            .palette_filter
            .darkening_or_lightening_screen()
            == 0xff
        {
            return;
        }
        if self
            .game_state
            .display
            .palette_filter
            .darkening_or_lightening_screen()
            == 2
        {
            self.palette_filter_restore_additive(0x40, 0x1b0);
            self.palette_filter_restore_additive(0x1c0, 0x1e0);
        } else {
            self.palette_filter_restore_subtractive(0x40, 0x1b0);
            self.palette_filter_restore_subtractive(0x1c0, 0x1e0);
        }
        self.palette_filter_start_blinding_white();
    }

    /// ROM: `PaletteFilter_StartBlindingWhite`
    pub(in crate::zelda_rtl) fn palette_filter_start_blinding_white(&mut self) {
        self.display_update()
            .copy_color((Bank::Main, 32), (Bank::Main, 0));
        if self
            .game_state
            .display
            .palette_filter
            .darkening_or_lightening_screen()
            == 0
        {
            self.increment_countdown();
            if self.game_state.display.palette_filter.countdown() == 66 {
                self.set_darkening_or_lightening_screen(0xff);
                self.game_state.inventory.mirror_warp.set_animation_counter(32);
            }
        } else {
            self.increment_countdown();
            if self.game_state.display.palette_filter.countdown() == 31 {
                self.xor_darkening_or_lightening_screen(2);
                if self.game_state.frame.main_module != 21 {
                    return;
                }
                self.clear_hdma_enable_mask();
                for i in 0..240 {
                    self.display_update()
                        .set_spotlight_hdma_table_dynamic_entry(i, 0x0778);
                }
                self.set_hdma_enable_mask(0xc0);
                self.signals_mut().increment_cgram_update_flag();
                return;
            }
        }
        self.signals_mut().increment_cgram_update_flag();
    }

    /// ROM: `PaletteFilter_BlindingWhiteTriforce`
    pub(in crate::zelda_rtl) fn palette_filter_blinding_white_triforce(&mut self) {
        self.palette_filter_restore_additive(0x40, 0x200);
        self.palette_filter_start_blinding_white();
    }

    /// ROM: `PaletteFilter_WhirlpoolBlue`
    pub(in crate::zelda_rtl) fn palette_filter_whirlpool_blue(&mut self) {
        if self.game_state.frame.frame_counter & 1 != 0 {
            self.display_update().transform_main_range(
                0x20,
                0x100,
                PaletteTransform::WhirlpoolChannel {
                    channel_mask: 0x7c00,
                    step: 0x400,
                    up: true,
                    reference: ChannelReference::Max,
                },
            );
            self.display_update()
                .copy_color((Bank::Main, 32), (Bank::Main, 0));
            if self.game_state.display.palette_filter.countdown() & 1 == 0 {
                self.display_update().increment_mosaic_level_by(16);
            }
            self.increment_countdown();
            if self.game_state.display.palette_filter.countdown() == 31 {
                self.set_countdown(0);
                self.frame_mut().increment_subsubmodule();
                self.display_update().set_mosaic_level(0xf0);
            }
        }
        self.display_update().set_bg_mode(9);
        self.display_update().set_mosaic_copy_from_level_or(3);
        self.signals_mut().increment_cgram_update_flag();
    }

    /// ROM: `PaletteFilter_IsolateWhirlpoolBlue`
    pub(in crate::zelda_rtl) fn palette_filter_isolate_whirlpool_blue(&mut self) {
        // Green then red, both stepped toward 0; the two channels are disjoint
        // and non-interacting so two passes equal the original single loop.
        self.display_update().transform_main_range(
            0x20,
            0x100,
            PaletteTransform::WhirlpoolChannel {
                channel_mask: 0x03e0,
                step: 0x20,
                up: false,
                reference: ChannelReference::Zero,
            },
        );
        self.display_update().transform_main_range(
            0x20,
            0x100,
            PaletteTransform::WhirlpoolChannel {
                channel_mask: 0x001f,
                step: 1,
                up: false,
                reference: ChannelReference::Zero,
            },
        );
        self.display_update()
            .copy_color((Bank::Main, 32), (Bank::Main, 0));
        self.increment_countdown();
        if self.game_state.display.palette_filter.countdown() == 31 {
            self.set_countdown(0);
            self.frame_mut().increment_subsubmodule();
            self.display_update().set_mosaic_level(0xf0);
        }
        self.display_update().set_bg_mode(9);
        self.display_update().set_mosaic_copy_from_level_or(3);
        self.signals_mut().increment_cgram_update_flag();
    }

    /// ROM: `PaletteFilter_WhirlpoolRestoreBlue`
    pub(in crate::zelda_rtl) fn palette_filter_whirlpool_restore_blue(&mut self) {
        if self.game_state.frame.frame_counter & 1 != 0 {
            self.display_update().transform_main_range(
                0x20,
                0x100,
                PaletteTransform::WhirlpoolChannel {
                    channel_mask: 0x7c00,
                    step: 0x400,
                    up: false,
                    reference: ChannelReference::Aux,
                },
            );
            self.display_update()
                .copy_color((Bank::Main, 32), (Bank::Main, 0));
            if self.game_state.display.palette_filter.countdown() & 1 == 0 {
                self.display_update().decrement_mosaic_level_by(16);
            }
            self.increment_countdown();
            if self.game_state.display.palette_filter.countdown() == 31 {
                self.set_countdown(0);
                self.frame_mut().increment_subsubmodule();
                self.clear_mosaic_level();
            }
        }
        self.display_update().set_bg_mode(9);
        self.display_update().set_mosaic_copy_from_level_or(3);
        self.signals_mut().increment_cgram_update_flag();
    }

    /// ROM: `PaletteFilter_WhirlpoolRestoreRedGreen`
    pub(in crate::zelda_rtl) fn palette_filter_whirlpool_restore_red_green(&mut self) {
        // Green then red, both stepped toward aux; disjoint channels, so two
        // passes equal the original single loop.
        self.display_update().transform_main_range(
            0x20,
            0x100,
            PaletteTransform::WhirlpoolChannel {
                channel_mask: 0x03e0,
                step: 0x20,
                up: true,
                reference: ChannelReference::Aux,
            },
        );
        self.display_update().transform_main_range(
            0x20,
            0x100,
            PaletteTransform::WhirlpoolChannel {
                channel_mask: 0x001f,
                step: 1,
                up: true,
                reference: ChannelReference::Aux,
            },
        );
        self.display_update()
            .copy_color((Bank::Main, 32), (Bank::Main, 0));
        self.increment_countdown();
        if self.game_state.display.palette_filter.countdown() == 31 {
            self.set_countdown(0);
            self.frame_mut().increment_subsubmodule();
        }
        self.signals_mut().increment_cgram_update_flag();
    }

    /// ROM: `PaletteFilter_RestoreBGSubstractiveStrict`
    pub(in crate::zelda_rtl) fn palette_filter_restore_bg_substractive_strict(&mut self) {
        if self
            .game_state
            .display
            .palette_filter
            .darkening_or_lightening_screen()
            == 0xff
        {
            return;
        }
        self.palette_filter_restore_subtractive(0x40, 0x100);
        self.increment_countdown();
        if self.game_state.display.palette_filter.countdown() == 0x20 {
            self.set_darkening_or_lightening_screen(0xff);
            self.clear_sub_screen_layers_word();
        }
        self.signals_mut().increment_cgram_update_flag();
    }

    /// ROM: `PaletteFilter_RestoreBGAdditiveStrict`
    pub(in crate::zelda_rtl) fn palette_filter_restore_bg_additive_strict(&mut self) {
        self.palette_filter_restore_additive(0x40, 0x100);
        self.increment_countdown();
        self.signals_mut().increment_cgram_update_flag();
    }

    /// ROM: `Trinexx_FlashShellPalette_Red`
    pub(in crate::zelda_rtl) fn trinexx_flash_shell_palette_red(&mut self) {
        if self.game_state.display.trinexx_palette.red_shell_delay == 0 {
            self.display_update().transform_main_range(
                0x41,
                0x48,
                PaletteTransform::TrinexxChannel {
                    channel_mask: 0x1f,
                    step: 1,
                    up: true,
                    reference: ChannelReference::Max,
                },
            );
            self.signals_mut().increment_cgram_update_flag();
            let step = self.increment_trinexx_red_shell_palette_step();
            if step >= 12 {
                self.set_trinexx_red_shell_palette_step(0);
                self.set_trinexx_red_shell_palette_delay(0);
                return;
            }
            self.set_trinexx_red_shell_palette_delay(3);
        }
        self.decrement_trinexx_red_shell_palette_delay();
    }

    /// ROM: `Trinexx_UnflashShellPalette_Red`
    pub(in crate::zelda_rtl) fn trinexx_unflash_shell_palette_red(&mut self) {
        if self.game_state.display.trinexx_palette.red_shell_delay == 0 {
            self.display_update().transform_main_range(
                0x41,
                0x48,
                PaletteTransform::TrinexxChannel {
                    channel_mask: 0x1f,
                    step: 1,
                    up: false,
                    reference: ChannelReference::Aux,
                },
            );
            self.signals_mut().increment_cgram_update_flag();
            let step = self.increment_trinexx_red_shell_palette_step();
            if step >= 12 {
                self.set_trinexx_red_shell_palette_step(0);
                self.set_trinexx_red_shell_palette_delay(0);
                return;
            }
            self.set_trinexx_red_shell_palette_delay(3);
        }
        self.decrement_trinexx_red_shell_palette_delay();
    }

    /// ROM: `Trinexx_FlashShellPalette_Blue`
    pub(in crate::zelda_rtl) fn trinexx_flash_shell_palette_blue(&mut self) {
        if self.game_state.display.trinexx_palette.blue_shell_delay == 0 {
            self.display_update().transform_main_range(
                0x41,
                0x48,
                PaletteTransform::TrinexxChannel {
                    channel_mask: 0x7c00,
                    step: 0x400,
                    up: true,
                    reference: ChannelReference::Max,
                },
            );
            self.signals_mut().increment_cgram_update_flag();
            let step = self.increment_trinexx_blue_shell_palette_step();
            if step >= 12 {
                self.set_trinexx_blue_shell_palette_step(0);
                self.set_trinexx_blue_shell_palette_delay(0);
                return;
            }
            self.set_trinexx_blue_shell_palette_delay(3);
        }
        self.decrement_trinexx_blue_shell_palette_delay();
    }

    /// ROM: `Trinexx_UnflashShellPalette_Blue`
    pub(in crate::zelda_rtl) fn trinexx_unflash_shell_palette_blue(&mut self) {
        if self.game_state.display.trinexx_palette.blue_shell_delay == 0 {
            self.display_update().transform_main_range(
                0x41,
                0x48,
                PaletteTransform::TrinexxChannel {
                    channel_mask: 0x7c00,
                    step: 0x400,
                    up: false,
                    reference: ChannelReference::Aux,
                },
            );
            self.signals_mut().increment_cgram_update_flag();
            let step = self.increment_trinexx_blue_shell_palette_step();
            if step >= 12 {
                self.set_trinexx_blue_shell_palette_step(0);
                self.set_trinexx_blue_shell_palette_delay(0);
                return;
            }
            self.set_trinexx_blue_shell_palette_delay(3);
        }
        self.decrement_trinexx_blue_shell_palette_delay();
    }

    /// ROM: `IrisSpotlight_close`
    pub(in crate::zelda_rtl) fn iris_spotlight_close(&mut self) {
        self.spotlight_internal(0x7e, 0);
    }

    pub(in crate::zelda_rtl) fn reset_star_tile_graphics(&mut self) {
        self.dungeon_room_effects_mut().clear_star_tile_phase();
        self.dungeon_restore_star_tile_chr();
    }

    /// ROM: `Dungeon_RestoreStarTileChr`
    pub(in crate::zelda_rtl) fn dungeon_restore_star_tile_chr(&mut self) {
        let (xx, yy) = self
            .game_state
            .dungeon
            .dungeon_star_tile_restore_source_offsets();
        let src0 = 0xbdc0 + xx;
        let src1 = 0xbdc0 + yy;
        self.messaging_update()
            .copy_graphics_message_rows(0, src0, src1, 32);
        self.set_pending_nmi_subroutine(0x18);
    }

    /// ROM: `Module07_16_UpdatePegs_Step1`
    pub(in crate::zelda_rtl) fn module07_16_update_pegs_step1(&mut self) {
        if self
            .game_state
            .dungeon
            .environment
            .orange_blue_barrier_state()
            != 0
        {
            self.dungeon_update_peg_gfx_buffer(0x80, 0x100);
        } else {
            self.dungeon_update_peg_gfx_buffer(0x100, 0x80);
        }
    }

    /// ROM: `Module07_16_UpdatePegs_Step2`
    pub(in crate::zelda_rtl) fn module07_16_update_pegs_step2(&mut self) {
        if self
            .game_state
            .dungeon
            .environment
            .orange_blue_barrier_state()
            != 0
        {
            self.dungeon_update_peg_gfx_buffer(0x100, 0x80);
        } else {
            self.dungeon_update_peg_gfx_buffer(0x80, 0x100);
        }
    }

    /// ROM: `Dungeon_UpdatePegGFXBuffer`
    pub(in crate::zelda_rtl) fn dungeon_update_peg_gfx_buffer(&mut self, x: usize, y: usize) {
        self.copy_peg_tile_graphics_to_message_buffer(x, y);
        self.set_pending_nmi_subroutine(23);
    }

    /// ROM: `Dungeon_HandleTranslucencyAndPalette`
    pub(in crate::zelda_rtl) fn dungeon_handle_translucency_and_palette(&mut self) {
        if self.palette_swap_enabled() {
            self.palette_revert_translucency_swap();
        }

        self.set_color_window_selection(2);
        self.set_color_math_control(0xb3);

        let mut torch = self.game_state.dungeon.torch.lit_torches();
        if self.game_state.dungeon.torch.wants_lights_out() == 0 {
            let mut a = 0x20;
            if self.game_state.dungeon.room_load.bg2_properties() != 0 {
                a = 0x32;
                if self.game_state.dungeon.room_load.bg2_properties() != 7 {
                    a = 0x62;
                    if self.game_state.dungeon.room_load.bg2_properties() != 4 {
                        a = 0x20;
                        if self.game_state.dungeon.room_load.bg2_properties() == 2 {
                            self.palette_assert_translucency_swap_with_cycle_charge();
                            a = 0x70;
                            if self.game_state.world.location.dungeon_room_index() == 13 {
                                self.clear_agahnim_palette_settings(6);
                                self.palette_load_agahnim();
                                // Palette_LoadAgahnim returns with X = $D0 (its
                                // last copy ends at $01D0, then SEP #$30), and
                                // $02:A251 indexes the lit-torch table with it:
                                // the byte at $02:A2B5 is $85.
                                self.set_color_math_control(a);
                                self.set_overworld_fixed_color_adjustment(0x85);
                                self.finish_dungeon_translucency_and_palette();
                                return;
                            }
                        }
                    }
                }
            }
            self.set_color_math_control(a);
            torch = 3;
        }
        self.set_overworld_fixed_color_adjustment(
            LIT_TORCHES_COLOR_PLUS
                .get(torch as usize)
                .copied()
                .unwrap_or(0),
        );
        self.finish_dungeon_translucency_and_palette();
    }

    pub(super) fn finish_dungeon_translucency_and_palette(&mut self) {
        self.set_countdown(31);
        self.clear_mosaic_target_level();
        self.set_darkening_or_lightening_screen(2);
        self.clear_overworld_aux_or_main_offset();
        self.palette_load_dungeon_set();
        self.palette_load_sp0l();
        self.palette_load_sp5l();
        self.palette_load_sp6l();
        self.frame_mut().increment_subsubmodule();
    }
}

impl crate::zelda_rtl::DisplayUpdate<'_> {
    pub(in crate::zelda_rtl) fn adjust_water_hdma_window(&mut self) {
        let r10 = self
            .state
            .water_hdma_window
            .window_y()
            .wrapping_sub(self.state.ppu_scroll_copy.bg2_v_copy2());
        let y_radius = self.state.water_hdma_window.window_y_radius();
        self.set_spotlight_y_lower(r10.wrapping_sub(y_radius));
        self.set_spotlight_y_upper(r10.wrapping_add(y_radius));
        self.adjust_water_hdma_window_x(r10);
    }

    /// ROM: `AdjustWaterHDMAWindow_X`
    pub(in crate::zelda_rtl) fn adjust_water_hdma_window_x(&mut self, r10: u16) {
        let window_x_center = self
            .state
            .water_hdma_window
            .window_x()
            .wrapping_sub(self.state.ppu_scroll_copy.bg2_h_copy2());
        self.set_spotlight_window_x_center(window_x_center);
        let r12 = self
            .state
            .water_hdma_window
            .window_x_radius()
            .saturating_sub(1);
        let r2 = window_x_center.wrapping_add(r12).min(255);
        let r0 = window_x_center.wrapping_sub(r12).min(255);
        let r12_pair = r0 | (r2 << 8);

        let mut r6 = r10.wrapping_mul(2);
        if r6 < 0xe0 {
            r6 = 0xe0;
        }
        let mut r4 = r10.wrapping_mul(2).wrapping_sub(r6);
        loop {
            if (r4 as i16) >= 0 {
                let y_lower = self.state.spotlight_hdma.y_lower();
                let a = if (y_lower as i16) >= 0 && r4 < y_lower {
                    0x00ff
                } else {
                    r12_pair
                };
                if r4 < 240 {
                    self.set_spotlight_hdma_table_dynamic_entry(
                        r4 as usize,
                        if a != 0xffff { a } else { 0x00ff },
                    );
                }
            }

            let y_upper = self.state.spotlight_hdma.y_upper();
            let a = if r6 >= y_upper {
                0x00ff
            } else {
                if r6 >= 225 && self.state.water_hdma_window.watergate_spotlight_y_upper() != 0 {
                    self.water_hdma_window_mut()
                        .decrement_watergate_spotlight_y_upper();
                }
                r12_pair
            };
            if r6 < 240 {
                self.set_spotlight_hdma_table_dynamic_entry(
                    r6 as usize,
                    if a != 0xffff { a } else { 0x00ff },
                );
            }
            if r10 == r4 {
                break;
            }
            r6 = r6.wrapping_sub(1);
            r4 = r4.wrapping_add(1);
        }
    }

    /// ROM: `FloodDam_PrepFloodHDMA`
    pub(in crate::zelda_rtl) fn flood_dam_prep_flood_hdma(&mut self) {
        let lower = self
            .state
            .water_hdma_window
            .window_y()
            .wrapping_sub(self.state.ppu_scroll_copy.bg2_v_copy2());
        self.set_spotlight_y_lower(lower);
        let window_x_center = self
            .state
            .water_hdma_window
            .window_x()
            .wrapping_sub(self.state.ppu_scroll_copy.bg2_h_copy2());
        self.set_spotlight_window_x_center(window_x_center);
        let r14 = self.state.water_hdma_window.window_x_radius() ^ 1;
        let mut r4 = 0usize;
        let upper = self.state.spotlight_hdma.y_upper() as usize;
        while r4 != upper {
            self.set_spotlight_hdma_table_dynamic_entry(r4, 0xff00);
            r4 += 1;
        }
        let r12w = r14.wrapping_sub(7).wrapping_add(8);
        let r12_pair = (window_x_center.wrapping_add(r12w) << 8)
            | (window_x_center.wrapping_sub(r12w) & 0x00ff);
        let r10 = (self
            .state
            .spotlight_hdma
            .y_upper()
            .wrapping_add(self.state.water_hdma_window.window_y_radius()))
            ^ 1;
        while r4 < 225 {
            if r4 as u16 >= r10 {
                self.set_spotlight_hdma_table_dynamic_entry(r4, 0x00ff);
            } else {
                let mut a = r4 as u16;
                loop {
                    a = a.wrapping_mul(2);
                    if a < 480 {
                        break;
                    }
                }
                self.set_spotlight_hdma_table_dynamic_entry(
                    a as usize >> 1,
                    if r12_pair == 0xffff { 0x00ff } else { r12_pair },
                );
            }
            r4 += 1;
        }
    }

    /// ROM: `LinkZap_HandleMosaic`
    pub(in crate::zelda_rtl) fn link_zap_handle_mosaic(&mut self) {
        let mut level = self.state.mosaic_level;
        if self.state.mosaic_direction == 0 {
            level = level.wrapping_add(0x10);
            if level == 0xc0 {
                self.set_mosaic_direction(1);
            }
        } else {
            level = level.wrapping_sub(0x10);
            if level == 0 {
                self.clear_mosaic_direction();
            }
        }
        self.set_mosaic_level(level);
        self.set_mosaic_copy((level >> 1) | 3);
        self.set_bg_mode(9);
    }

    /// ROM: `Player_SetCustomMosaicLevel`
    pub(in crate::zelda_rtl) fn player_set_custom_mosaic_level(&mut self, level: u8) {
        self.clear_mosaic_direction();
        self.set_mosaic_level(level);
        self.set_mosaic_copy((level >> 1) | 3);
        self.set_bg_mode(9);
    }
}
