//! Overworld/dungeon/map palette sets, screen flash, iris spotlight tables, force blank, and translucency swaps.

use super::*;
use zelda3_palette::sprite::{AccentPalette, AreaPalette};

impl ZeldaState {
    pub(in crate::zelda_rtl) fn overworld_load_screens_palette_set(&mut self) {
        let sc = self.game_state.world.location.overworld_screen_index() & 0x3f;
        let mut x = if matches!(sc, 3 | 5 | 7) { 2 } else { 0 };
        if self.game_state.world.location.overworld_screen_index() & 0x40 != 0 {
            x += 1;
        }
        self.overworld_load_area_palettes_ex(x);
    }

    /// ROM: `Overworld_LoadAreaPalettesEx`
    pub(in crate::zelda_rtl) fn overworld_load_area_palettes_ex(&mut self, palette: u8) {
        self.set_overworld_palette_mode(palette);
        self.keep_overworld_aux_or_main_low_byte();
        self.palette_load_sprite_main();
        self.palette_load_sprite_environment();
        self.palette_load_sp5l();
        self.palette_load_sp6l();
        self.palette_load_sword();
        self.palette_load_shield();
        self.palette_load_link_armor_and_gloves();
        let sp0l = if self.game_state.inventory.save_progress.dark_world_state() & 0x40 != 0 {
            AccentPalette::EmeraldAndBark
        } else {
            AccentPalette::SalmonAndMoss
        };
        self.display_update().set_sp0l(sp0l as u8);
        self.palette_load_sp0l();
        self.palette_load_hud();
        self.palette_load_ow_bg_main();
    }

    /// ROM: `SpecialOverworld_CopyPalettesToCache`
    pub(in crate::zelda_rtl) fn special_overworld_copy_palettes_to_cache(&mut self) {
        for i in 32..(32 * 8) {
            self.display_update().set_main_color_constant(i, 0);
        }
        for i in 0..8 {
            for base in [0x00, 0x08, 0x10, 0x18, 0xd8, 0xe8, 0xf0, 0xf8] {
                self.display_update()
                    .copy_color((Bank::Aux, base + i), (Bank::Main, base + i));
            }
        }
        self.display_update().set_mosaic_copy(0xf7);
        self.display_update().set_mosaic_level(0xf7);
        self.signals_mut().increment_cgram_update_flag();
    }

    pub(super) fn overworld_select_palettes(&mut self, bg: u8, spr: u8) {
        self.clear_overworld_aux_or_main_offset();
        let bg_base = bg as usize * 3;
        if OW_BG_PAL_INFO[bg_base] >= 0 {
            self.game_state.world.palette_theme
                .set_overworld_palette_aux1_hi(OW_BG_PAL_INFO[bg_base] as u8);
        }
        if OW_BG_PAL_INFO[bg_base + 1] >= 0 {
            self.set_overworld_palette_aux2_hi(OW_BG_PAL_INFO[bg_base + 1] as u8);
        }
        if OW_BG_PAL_INFO[bg_base + 2] >= 0 {
            self.set_overworld_palette_aux3_lo(OW_BG_PAL_INFO[bg_base + 2] as u8);
        }
        if let Some((slot5, slot6)) = OW_SPR_PAL_INFO[usize::from(spr)] {
            self.display_update().set_sp5l(slot5 as u8);
            self.display_update().set_sp6l(slot6 as u8);
        }
    }

    /// ROM: `Overworld_LoadPalettes`
    pub(in crate::zelda_rtl) fn overworld_load_palettes(&mut self, bg: u8, spr: u8) {
        self.overworld_select_palettes(bg, spr);
        self.palette_load_ow_bg1();
        self.palette_load_ow_bg2();
        self.palette_load_ow_bg3();
        self.palette_load_sp5l();
        self.palette_load_sp6l();
    }

    /// ROM: `Palette_SetOwBgColor`
    pub(in crate::zelda_rtl) fn palette_set_ow_bg_color(&mut self) {
        let color = self.game_state.world.palette_get_ow_bg_color();
        self.display_update().palette_set_bg_and_fixed_color(color);
    }

    /// ROM: `Palette_SpecialOw`
    pub(in crate::zelda_rtl) fn palette_special_ow(&mut self) {
        let color = self.game_state.world.palette_get_ow_bg_color();
        self.display_update().set_aux_color_constant(0, color);
        self.display_update().set_aux_color_constant(32, color);
        self.display_update().set_backdrop_color_black();
    }

    /// ROM: `Palette_AssertTranslucencySwap`
    pub(in crate::zelda_rtl) fn palette_assert_translucency_swap_with_cycle_charge(&mut self) {
        self.palette_set_translucency_swap(true);
    }

    /// ROM: `Palette_Load_SpriteEnvironment`
    pub(in crate::zelda_rtl) fn palette_load_sprite_environment_with_cycle_scope(&mut self) {
        self.palette_load_sprite_environment();
    }

    /// ROM: `Palette_Load_SpriteEnvironment_Dungeon`
    pub(in crate::zelda_rtl) fn palette_load_sprite_environment_dungeon_with_cycle_scope(&mut self) {
        self.palette_load_sprite_environment_dungeon();
    }

    /// ROM: `Palette_Load_DungeonMapSprite`
    pub(in crate::zelda_rtl) fn palette_load_dungeon_map_sprite(&mut self) {
        if let Some(palette) = self.asset_raw(91).map(Vec::from) {
            let aux_or_main = self
                .game_state
                .display
                .palette_buffer
                .overworld_aux_or_main_offset() as usize;
            for pal in 0..=2 {
                for i in 0..=6 {
                    let color = read_word_from_slice(&palette, (pal * 7 + i) * 2);
                    let idx = ((0x182 + aux_or_main) >> 1) + pal * 0x10 + i;
                    self.set_aux_color_asset(idx, color);
                }
            }
        }
    }

    /// ROM: `Palette_Load_DungeonMapBG`
    pub(in crate::zelda_rtl) fn palette_load_dungeon_map_bg(&mut self) {
        if let Some(palette) = self.asset_raw(90).map(Vec::from) {
            let aux_or_main = self
                .game_state
                .display
                .palette_buffer
                .overworld_aux_or_main_offset() as usize;
            for pal in 0..=5 {
                for i in 0..=15 {
                    let color = read_word_from_slice(&palette, (pal * 16 + i) * 2);
                    let idx = ((0x40 + aux_or_main) >> 1) + pal * 0x10 + i;
                    self.set_aux_color_asset(idx, color);
                }
            }
        }
    }

    /// ROM: `Palette_Load_OWBGMain`
    pub(in crate::zelda_rtl) fn palette_load_owbg_main(&mut self) {
        self.palette_load_ow_bg_main();
    }

    /// ROM: `Palette_LoadAgahnim`
    pub(in crate::zelda_rtl) fn palette_load_agahnim(&mut self) {
        let src = PALETTE_SPRITE_AUX1_SNES_ADDR + AreaPalette::MossAndRose as u32 * 7 * 2;
        self.palette_load_multiple_arbitrary_snes(src, 0x162, 6);
        self.palette_load_multiple_arbitrary_snes(src, 0x182, 6);
        self.palette_load_multiple_arbitrary_snes(src, 0x1a2, 6);
        self.palette_load_multiple_arbitrary_snes(
            PALETTE_SPRITE_AUX1_SNES_ADDR + AreaPalette::NavyAndCopper as u32 * 7 * 2,
            0x1c2,
            6,
        );
        self.signals_mut().increment_cgram_update_flag();
    }

    pub(in crate::zelda_rtl) fn asset_bytes(&self, asset: usize, index: usize) -> Option<&[u8]> {
        Some(self.asset_memblk(asset, index)?.ptr)
    }

    pub(in crate::zelda_rtl) fn handle_screen_flash(&mut self) {
        let flash = self
            .game_state
            .ending
            .attract_scene
            .intro_palette_flash_count();
        if flash == 0 || self.game_state.frame.submodule != 0 {
            return;
        }
        self.attract_scene_mut()
            .set_intro_palette_flash_count(flash.wrapping_sub(1));
        if self
            .game_state
            .ending
            .attract_scene
            .intro_palette_flash_count()
            == 0
        {
            self.palette_restore_bg_and_hud();
            return;
        }
        if flash & 1 != 0 {
            self.filter_majorly_whiten_bg();
        } else {
            self.palette_restore_bg_from_flash();
        }
        self.signals_mut().increment_cgram_update_flag();
    }

    /// ROM: `ApplyPaletteFilter_bounce`
    pub(in crate::zelda_rtl) fn apply_palette_filter_bounce(&mut self) {
        self.display_update().palette_filter_range(0, 1);
        self.display_update().palette_filter_range(0x20, 0xd8);
        self.display_update().palette_filter_range(0xe0, 0xf0);
        self.signals_mut().increment_cgram_update_flag();

        let countdown = self.game_state.display.palette_filter.countdown_word();
        let target = self.game_state.display.mosaic_target_level as u16;
        if self
            .game_state
            .display
            .palette_filter
            .darkening_or_lightening_screen_word()
            == 0
        {
            let next = countdown.wrapping_add(1);
            self.set_countdown_word(next);
            if next != target {
                return;
            }
        } else {
            self.set_countdown_word(countdown.wrapping_sub(1));
            if countdown != target {
                return;
            }
        }
        let mode = self
            .game_state
            .display
            .palette_filter
            .darkening_or_lightening_screen_word()
            ^ 2;
        self.set_darkening_or_lightening_screen_word(mode);
        self.set_countdown_word(0);
        self.frame_mut().increment_subsubmodule();
    }

    /// ROM: `Spotlight_open`
    pub(in crate::zelda_rtl) fn spotlight_open(&mut self) {
        self.spotlight_internal(0, 2);
    }

    pub(in crate::zelda_rtl) fn spotlight_internal(&mut self, x: u8, y: u8) {
        self.set_spotlight_window_radius(x as u16);
        self.set_spotlight_window_state(y as u16);
        self.hdma_setup(0x00f2fb, 0x00f2fb, 0x41, 0x26, 0x26, 0);
        self.set_bg12_window_selection(0x33);
        self.set_bg34_window_selection(3);
        self.set_object_color_window_selection(0x33);
        let main_screen = self.game_state.display.main_screen_layers;
        self.set_main_screen_window_layers(main_screen);
        let sub_screen = self.game_state.display.sub_screen_layers;
        self.set_sub_screen_window_layers(sub_screen);
        if self.game_state.world.location.is_outdoors() {
            self.display_update().set_fixed_color_red(0x20);
            self.display_update().set_fixed_color_green(0x40);
            self.display_update().set_fixed_color_blue(0x80);
        }
        self.iris_spotlight_configure_table();
        self.set_hdma_enable_mask(0x80);
        self.set_screen_brightness(0x0f);
    }

    /// ROM: `IrisSpotlight_ConfigureTable`
    pub(in crate::zelda_rtl) fn iris_spotlight_configure_table(&mut self) -> bool {
        let r14 = self
            .game_state
            .player
            .follower_link
            .y()
            .wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_v_copy2())
            .wrapping_add(12);
        let radius = self.game_state.display.spotlight_hdma.window_radius();
        self.display_update()
            .set_spotlight_y_lower(r14.wrapping_sub(radius));
        self.display_update()
            .set_spotlight_y_upper(r14.wrapping_add(radius));
        let x_center = self
            .game_state
            .player
            .follower_link
            .x()
            .wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_h_copy2())
            .wrapping_add(8);
        self.display_update()
            .set_spotlight_window_x_center(x_center);
        self.set_spotlight_window_y_buffer(radius);

        let mut r6 = r14.wrapping_mul(2).max(224);
        let mut r4 = r14.wrapping_mul(2).wrapping_sub(r6);
        loop {
            let r8 = if r6 < self.game_state.display.spotlight_hdma.y_upper() {
                let t = self
                    .game_state
                    .display
                    .spotlight_hdma
                    .window_y_buffer_byte();
                if self.game_state.display.spotlight_hdma.window_y_buffer() != 0 {
                    self.decrement_spotlight_window_y_buffer();
                }
                self.game_state
                    .display
                    .iris_spotlight_calculate_circle_value(t)
            } else {
                0x00ff
            };
            if r4 < 224 {
                self.display_update()
                    .set_spotlight_hdma_table_dynamic_entry(r4 as usize, r8);
            }
            if r6 < 224 {
                self.display_update()
                    .set_spotlight_hdma_table_dynamic_entry(r6 as usize, r8);
            }
            if r4 == r14 {
                break;
            }
            r4 = r4.wrapping_add(1);
            r6 = r6.wrapping_sub(1);
        }

        self.clear_spotlight_hdma_table_dynamic_range(224, 16);
        self.display_update()
            .project_spotlight_dynamic_hdma_table_range_to_reserved(0, 224);

        let idx = (self.game_state.display.spotlight_hdma.window_state() >> 1) as usize;
        let delta = SPOTLIGHT_DELTA_SIZE[idx] as i16 as u16;
        let next = self
            .game_state
            .display
            .spotlight_hdma
            .window_radius()
            .wrapping_add(delta);
        self.set_spotlight_window_radius(next);
        if next != SPOTLIGHT_GOAL[idx] {
            return false;
        }

        if self.game_state.display.spotlight_hdma.window_state() == 0 {
            self.set_screen_brightness(0x80);
        } else {
            self.display_update().iris_spotlight_reset_table();
        }
        self.frame_mut().set_subsubmodule(0);
        self.frame_mut().set_submodule(0);
        let main_module = self.game_state.frame.main_module;
        if main_module == 7 || main_module == 16 {
            if self.game_state.world.location.is_outdoors() {
                let ambient = self
                    .game_state
                    .world
                    .overworld_config_table()
                    .current_music()
                    >> 4;
                self.signals_mut().set_ambient_sound_effect(ambient);
            }
            if self.game_state.system_signals.queued_music_control() != 0xff {
                let music = self.game_state.system_signals.queued_music_control();
                self.signals_mut().set_music_control(music);
            }
        }
        let saved_module = self.game_state.frame.saved_module_for_menu;
        self.frame_mut().set_main_module(saved_module);
        if self.game_state.frame.main_module == 6 {
            self.sprite_reset_all();
        }
        true
    }

    /// ROM: `Overworld_CopyPalettesToCache`
    pub(in crate::zelda_rtl) fn overworld_copy_palettes_to_cache(&mut self) {
        for index in 0..256 {
            self.display_update()
                .copy_color((Bank::Aux, index), (Bank::Main, index));
        }
        self.signals_mut().increment_cgram_update_flag();
    }

    pub(in crate::zelda_rtl) fn enable_force_blank(&mut self) {
        if self.game_state.display.is_hdma_channel_enabled(7) && self.dma.channel[7].b_adr == 0x26 {
            let terminal = read_le_u16(&self.ram, RESERVED_HDMA_TABLE + 224 * 2);
            self.ppu.window1_left = terminal as u8;
            self.ppu.window1_right = (terminal >> 8) as u8;
        }
        self.set_screen_brightness(0x80);
        self.clear_hdma_enable_mask();
    }

    // ----- Palette backdrop / OW background color helpers ---------------------
    // Port of zelda3/src/load_gfx.c:1820-1856 plus LoadGearPalette at 1913.

    pub(in crate::zelda_rtl) fn palette_bg_and_fixed_color_black(&mut self) {
        self.display_update().palette_set_bg_and_fixed_color(0);
    }

    pub(in crate::zelda_rtl) fn palette_assert_translucency_swap(&mut self) {
        self.palette_set_translucency_swap(true);
    }

    /// ROM: `Palette_SetTranslucencySwap`
    pub(in crate::zelda_rtl) fn palette_set_translucency_swap(&mut self, v: bool) {
        self.follower_state_mut()
            .set_palette_swap_flag(if v { 1 } else { 0 });
        // Three banded swaps over 8 consecutive entries each: 0x80<->0xF0, 0x88<->0xF8, 0xB8<->0xD8.
        // For each pair, swap the two aux words and mirror each into main (the
        // original reads both aux words up front, then writes the swapped values
        // into both aux and main).
        for i in 0..8 {
            let pairs: [(usize, usize); 3] = [
                (0x80 + i, 0xf0 + i),
                (0x88 + i, 0xf8 + i),
                (0xb8 + i, 0xd8 + i),
            ];
            for (low, high) in pairs {
                self.display_update()
                    .swap_colors((Bank::Aux, low), (Bank::Aux, high));
                self.display_update()
                    .copy_color((Bank::Aux, low), (Bank::Main, low));
                self.display_update()
                    .copy_color((Bank::Aux, high), (Bank::Main, high));
            }
        }
        self.signals_mut().increment_cgram_update_flag();
    }

    /// ROM: `Palette_RevertTranslucencySwap`
    pub(in crate::zelda_rtl) fn palette_revert_translucency_swap(&mut self) {
        self.palette_set_translucency_swap(false);
    }
}

impl crate::game_state::DisplayState {
    pub(in crate::zelda_rtl) fn iris_spotlight_calculate_circle_value(&self, a: u8) -> u16 {
        let radius = self.spotlight_hdma.window_radius() as u8;
        let div = if radius == 0 {
            0xffff
        } else {
            ((a as u16) << 8) / radius as u16
        };
        let t = (div >> 1) as usize;
        let r10 = SPOTLIGHT_CIRCLE_X_RADIUS_CURVE[t];
        let p = 2 * ((((r10 as u16) * (radius as u16)) >> 8) as u8 as u16);
        if r10 == 0 {
            return 0x00ff;
        }
        let x_center = self.spotlight_hdma.window_x_center();
        let r2 = x_center.wrapping_add(p).min(255);
        let r0_raw = x_center.wrapping_sub(p);
        let r0 = if (r0_raw as i16) < 0 {
            0
        } else {
            r0_raw.min(255)
        };
        let result = r0 | (r2 << 8);
        if result == 0xffff {
            0x00ff
        } else {
            result
        }
    }
}

impl crate::game_state::WorldState {
    /// ROM: `Palette_GetOwBgColor`
    pub(in crate::zelda_rtl) fn palette_get_ow_bg_color(&self) -> u16 {
        let ow_screen = u16::from(self.location.overworld_screen_index());
        if ow_screen < 0x80 {
            return if ow_screen & 0x40 != 0 {
                0x2A32
            } else {
                0x2669
            };
        }
        let room = self.location.dungeon_room();
        if room == 0x180 || room == 0x182 || room == 0x183 {
            return 0x19C6;
        }
        0x2669
    }
}

impl crate::zelda_rtl::DisplayUpdate<'_> {
    /// ROM: `IrisSpotlight_ResetTable`
    pub(in crate::zelda_rtl) fn iris_spotlight_reset_table(&mut self) {
        for i in 0..240 {
            self.set_spotlight_hdma_table_dynamic_entry(i, 0xff00);
        }
    }

    /// ROM: `Palette_SetBgAndFixedColor`
    pub(in crate::zelda_rtl) fn palette_set_bg_and_fixed_color(&mut self, color: u16) {
        self.set_main_color_constant(0, color);
        self.set_main_color_constant(32, color);
        self.set_aux_color_constant(0, color);
        self.set_aux_color_constant(32, color);
        self.set_backdropcolor_black();
    }

    pub(in crate::zelda_rtl) fn set_backdropcolor_black(&mut self) {
        self.set_fixed_color_red(0x20);
        self.set_fixed_color_green(0x40);
        self.set_fixed_color_blue(0x80);
    }
}
