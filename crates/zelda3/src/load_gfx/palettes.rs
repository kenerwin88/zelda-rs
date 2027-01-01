//! Gear, file-select, overworld, dungeon, and HUD palette loading and basic fade filters.

use super::*;
use zelda3_palette::sprite::{AccentPalette, EnvironmentPalette, MainPalette};

impl ZeldaState {
    pub(in crate::zelda_rtl) fn filter_majorly_whiten_bg_marked(&mut self) {
        self.filter_majorly_whiten_bg();
    }

    pub(super) fn sprite_gfx_subset(&self, slot: usize) -> u8 {
        self.game_state.sprites.workspace.graphics_subset(slot)
    }

    /// Public read-only accessor for the per-area sprite CHR identity: the 4
    /// `graphics_subset` packs (`slot` 0..4) loaded into VRAM by the sprite
    /// graphics loader. Used by the sprite-sheets probe/dump to key sprite cells
    /// by a stable per-area context (a hash of these 4 values). `slot >= 4`
    /// returns 0.
    pub fn parity_probe_sprite_graphics_subset(&self, slot: usize) -> u8 {
        if slot >= 4 {
            return 0;
        }
        self.sprite_gfx_subset(slot)
    }

    pub(super) fn set_sprite_gfx_subset(&mut self, slot: usize, pack: u8) {
        self.sprite_workspace_mut().set_graphics_subset(slot, pack);
    }

    pub(in crate::zelda_rtl) fn world_map_setup_hdma(&mut self) {
        self.ppu_scroll_mut().set_bg1_live(0x0080, 0x00c8);
        self.ppu_scroll_mut().set_mode7_center_y(0x01c9);
        self.ppu_scroll_mut().set_mode7_center_x(0x0100);
        self.set_bg12_window_selection(0);
        self.set_bg34_window_selection(0);
        self.set_object_color_window_selection(0);
        self.set_main_screen_window_layers(0);
        self.set_sub_screen_window_layers(0);
        if self.game_state.frame.main_module == 20 {
            self.hdma_setup(0x0abddd, 0x0abddd, 0x42, 0x1b, 0x1e, 0);
            self.set_hdma_enable_mask(0xc0);
        } else if self.game_state.frame.submodule != 10 {
            self.overworld_mut().map_zoom.set_step_counter(4);
            self.overworld_mut().map_zoom.set_timer(12);
            self.overworld_mut().map_ui.set_map_flags(1);
            let y = self.game_state.player.special_exit_position.map_zoom_y();
            self.ppu_scroll_mut().set_bg1_v_copy2(y);
            self.ppu_scroll_mut().set_mode7_center_y(y.wrapping_add(0x100));
            let t0 = self
                .game_state
                .player
                .special_exit_position
                .map_zoom_x_offset();
            let abs_t0 = if (t0 as i16) < 0 {
                0u16.wrapping_sub(t0)
            } else {
                t0
            };
            let t1 = abs_t0.wrapping_mul(5) >> 1;
            let t2 = if (t0 as i16) < 0 {
                0u16.wrapping_sub(t1)
            } else {
                t1
            };
            self.ppu_scroll_mut().set_bg1_h_copy2(t2.wrapping_add(0x80) & !1);
            self.overworld_map_setup_hdma();
            self.set_hdma_enable_mask(0xc0);
        } else {
            self.overworld_mut().map_zoom.set_step_counter(4);
            self.overworld_mut().map_zoom.set_timer(33);
            self.overworld_mut().map_ui.set_map_flags(0);
            self.hdma_setup(0x0abdcf, 0x0abdcf, 0x42, 0x1b, 0x1e, 10);
            self.set_hdma_enable_mask(0xc0);
        }
    }

    pub(in crate::zelda_rtl) fn load_overworld_map_palette(&mut self) {
        if let Some(palette) = self.asset_raw(93).map(Vec::from) {
            let offset = if self.game_state.world.location.overworld_screen_index() & 0x40 != 0 {
                0x100
            } else {
                0
            };
            let len = 0x100.min(palette.len().saturating_sub(offset));
            self.display_update().copy_main_palette_bytes_tagged(
                &palette[offset..offset + len],
                len,
                PaletteSliceSource::AssetBytes,
            );
        }
    }

    pub(in crate::zelda_rtl) fn load_actual_gear_palettes(&mut self) {
        let inventory = &self.game_state.inventory.items;
        self.load_gear_palettes(
            inventory.sword_type(),
            inventory.shield_type(),
            inventory.armor(),
        );
        if self
            .game_state
            .enhanced_features
            .has(LOAD_GFX_FEATURES0_MISC_BUG_FIXES)
        {
            self.palette_update_gloves_color();
        }
    }

    pub(in crate::zelda_rtl) fn palette_electro_themed_gear(&mut self) {
        self.load_gear_palettes(2, 2, 4);
    }

    /// ROM: `LoadGearPalettes_bunny`
    pub(in crate::zelda_rtl) fn load_gear_palettes_bunny(&mut self) {
        self.load_gear_palettes(
            self.game_state.inventory.items.sword_type(),
            self.game_state.inventory.items.shield_type(),
            3,
        );
    }

    pub(in crate::zelda_rtl) fn load_gear_palettes(&mut self, sword: u8, shield: u8, armor: u8) {
        let sword_index = if sword != 0 && sword != 0xff {
            sword.wrapping_sub(1) as usize
        } else {
            0
        };
        self.load_gear_palette_from_asset(82, sword_index * 3, 0x1b2, 2);

        let shield_index = if shield != 0 {
            shield.wrapping_sub(1) as usize
        } else {
            0
        };
        self.load_gear_palette_from_asset(83, shield_index * 4, 0x1b8, 3);

        self.load_gear_palette_from_asset(81, armor as usize * 15, 0x1e2, 14);
        self.signals_mut().increment_cgram_update_flag();
    }

    /// ROM: `Palette_UpdateGlovesColor`
    pub(in crate::zelda_rtl) fn palette_update_gloves_color(&mut self) {
        let gloves = self.game_state.inventory.items.gloves();
        if gloves != 0 {
            let color = self.gloves_color(gloves.wrapping_sub(1) as usize);
            self.set_aux_color_asset(0xfd, color);
            self.set_main_color_asset(0xfd, color);
        }
        self.signals_mut().increment_cgram_update_flag();
    }

    pub(in crate::zelda_rtl) fn palette_load_for_file_select(&mut self) {
        for slot in 0..3 {
            let src = slot * 0x500;
            let k = slot * 0x20;
            self.palette_load_for_file_select_armor(
                k,
                self.sram[src + KSRM_OFFS_ARMOR],
                self.sram[src + KSRM_OFFS_GLOVES],
            );
            self.palette_load_for_file_select_sword(k, self.sram[src + KSRM_OFFS_SWORD]);
            self.palette_load_for_file_select_shield(k, self.sram[src + KSRM_OFFS_SHIELD]);
        }

        let Some(main_sprite_palette) = self.asset_raw(80).map(Vec::from) else {
            return;
        };
        for i in 0..7 {
            let color = read_word_from_slice(&main_sprite_palette, (7 + i) * 2);
            self.set_aux_color_asset(0xe8 + i, color);
            self.set_main_color_asset(0xe8 + i, color);

            let color = read_word_from_slice(&main_sprite_palette, (15 + 7 + i) * 2);
            self.set_aux_color_asset(0xf8 + i, color);
            self.set_main_color_asset(0xf8 + i, color);
        }
    }

    pub(in crate::zelda_rtl) fn palette_load_for_file_select_armor(&mut self, k: usize, armor: u8, gloves: u8) {
        let Some(palette) = self.asset_raw(81).map(Vec::from) else {
            return;
        };
        let src = armor as usize * 15 * 2;
        for i in 0..15 {
            let color = read_word_from_slice(&palette, src + i * 2);
            self.set_aux_color_asset(k + 0x81 + i, color);
            self.set_main_color_asset(k + 0x81 + i, color);
        }
        if gloves != 0 {
            let color = self.gloves_color(gloves.wrapping_sub(1) as usize);
            self.set_aux_color_asset(k + 0x8d, color);
            self.set_main_color_asset(k + 0x8d, color);
        }
    }

    pub(super) fn gloves_color(&self, glove_index: usize) -> u16 {
        self.gloves_color[glove_index & 1]
    }

    pub(in crate::zelda_rtl) fn palette_load_for_file_select_sword(&mut self, k: usize, sword: u8) {
        let Some(palette) = self.asset_raw(82).map(Vec::from) else {
            return;
        };
        let sword = if sword != 0 { sword.wrapping_sub(1) } else { 0 } as usize;
        let src = sword * 3 * 2;
        for i in 0..3 {
            let color = read_word_from_slice(&palette, src + i * 2);
            self.set_aux_color_asset(k + 0x99 + i, color);
            self.set_main_color_asset(k + 0x99 + i, color);
        }
    }

    pub(in crate::zelda_rtl) fn palette_load_for_file_select_shield(&mut self, k: usize, shield: u8) {
        let Some(palette) = self.asset_raw(83).map(Vec::from) else {
            return;
        };
        let shield = if shield != 0 {
            shield.wrapping_sub(1)
        } else {
            0
        } as usize;
        let src = shield * 4 * 2;
        for i in 0..4 {
            let color = read_word_from_slice(&palette, src + i * 2);
            self.set_aux_color_asset(k + 0x9c + i, color);
            self.set_main_color_asset(k + 0x9c + i, color);
        }
    }

    pub(in crate::zelda_rtl) fn load_gear_palette_from_asset(
        &mut self,
        asset: usize,
        color_offset: usize,
        dst: usize,
        x_ents: usize,
    ) {
        let Some(palette) = self.asset_raw(asset).map(Vec::from) else {
            return;
        };
        let base = color_offset * 2;
        let dst_index = dst >> 1;
        for i in 0..=x_ents {
            let color = read_word_from_slice(&palette, base + i * 2);
            self.set_aux_color_asset(dst_index + i, color);
            self.set_main_color_asset(dst_index + i, color);
        }
    }

    pub(in crate::zelda_rtl) fn reset_hud_palettes_4_and_5(&mut self) {
        for i in 0..8 {
            self.display_update().set_main_color_constant(16 + i, 0);
        }
        self.set_countdown_word(0);
        self.set_darkening_or_lightening_screen_word(2);
        self.signals_mut().increment_cgram_update_flag();
    }

    pub(in crate::zelda_rtl) fn palette_filter_history(&mut self) {
        self.display_update().palette_filter_range(0x10, 0x18);
        self.palette_filter_incr_countdown();
    }

    pub(in crate::zelda_rtl) fn palette_filter_incr_countdown(&mut self) {
        let countdown = self
            .game_state
            .display
            .palette_filter
            .countdown_word()
            .wrapping_add(1);
        if countdown == 0x1f {
            self.set_countdown_word(0);
            let mode = self
                .game_state
                .display
                .palette_filter
                .darkening_or_lightening_screen_word()
                ^ 2;
            self.set_darkening_or_lightening_screen_word(mode);
            if mode != 0 {
                if self.game_state.frame.main_module == 0x14 {
                    self.attract_scene_mut().increment_legend_flag();
                } else {
                    let link = self.game_state.player.follower_link;
                    let [y, x] = u16::from_le_bytes([link.actual_y_velocity(), link.actual_x_velocity()])
                        .wrapping_add(1)
                        .to_le_bytes();
                    self.follower_link_state_mut().set_actual_velocity_xy(x, y);
                }
            }
        } else {
            self.set_countdown_word(countdown);
        }
        self.signals_mut().increment_cgram_update_flag();
    }

    pub(in crate::zelda_rtl) fn palette_fade_intro_one_step(&mut self) {
        self.palette_filter_restore_additive(0x100, 0x1a0);
        self.palette_filter_restore_additive(0x0c0, 0x100);
        self.decrement_countdown();
        self.signals_mut().increment_cgram_update_flag();
    }

    pub(in crate::zelda_rtl) fn palette_fade_intro2(&mut self) {
        self.palette_filter_restore_additive(0x40, 0xc0);
        self.palette_filter_restore_additive(0x40, 0xc0);
        self.decrement_countdown();
        self.signals_mut().increment_cgram_update_flag();
    }

    /// ROM: `PaletteFilter_RestoreAdditive`
    pub(in crate::zelda_rtl) fn palette_filter_restore_additive(&mut self, from: usize, to: usize) {
        self.display_update().transform_main_range(
            from >> 1,
            to >> 1,
            PaletteTransform::RestoreAdditive,
        );
    }

    pub(in crate::zelda_rtl) fn filter_majorly_whiten_bg(&mut self) {
        let amount = if self
            .game_state
            .enhanced_features
            .has(LOAD_GFX_FEATURES0_DIM_FLASHES)
        {
            3
        } else {
            14
        };
        self.display_update()
            .transform_main_range(32, 128, PaletteTransform::Whiten { amount });
        if self.game_state.display.palette_buffer.aux_color(0) != 0 {
            self.display_update()
                .copy_color((Bank::Main, 32), (Bank::Main, 0));
        } else {
            self.display_update().set_main_color_constant(0, 0);
        }
    }

    pub(in crate::zelda_rtl) fn palette_restore_bg_from_flash(&mut self) {
        for i in 32..128 {
            self.display_update()
                .copy_color((Bank::Aux, i), (Bank::Main, i));
        }
        self.display_update()
            .copy_color((Bank::Main, 32), (Bank::Main, 0));
        self.palette_restore_coldata();
    }

    /// ROM: `Palette_Restore_BG_And_HUD`
    pub(in crate::zelda_rtl) fn palette_restore_bg_and_hud(&mut self) {
        let src = self.game_state.display.palette_buffer.aux_full_slice()[..0x100].to_vec();
        self.display_update().copy_main_palette_bytes_tagged(
            &src,
            0x100,
            PaletteSliceSource::MirrorBank(Bank::Aux),
        );
        self.signals_mut().increment_cgram_update_flag();
        self.palette_restore_coldata();
    }

    pub(in crate::zelda_rtl) fn palette_restore_coldata(&mut self) {
        if self.game_state.world.location.is_indoors() {
            return;
        }
        let rgb = match self.game_state.world.location.overworld_screen_index() {
            3 | 5 | 7 => 0x8c4c26u32,
            0x43 | 0x45 | 0x47 => 0x874a26,
            0x5b => 0x894f33,
            _ => 0x804020,
        };
        self.display_update().set_fixed_color_red(rgb as u8);
        self.display_update()
            .set_fixed_color_green((rgb >> 8) as u8);
        self.display_update()
            .set_fixed_color_blue((rgb >> 16) as u8);
    }

    pub(in crate::zelda_rtl) fn overworld_load_all_palettes(&mut self) {
        self.clear_aux_sprite_subpalettes();
        self.clear_main_full();
        self.overworld_load_all_palettes_after_clear();
    }

    pub(in crate::zelda_rtl) fn overworld_load_all_palettes_after_clear(&mut self) {
        self.set_overworld_palette_mode(5);
        self.game_state.world.palette_theme
            .set_overworld_palette_aux1_hi(3);
        self.set_overworld_palette_aux2_hi(3);
        self.set_overworld_palette_aux3_lo(0);
        self.set_sp6r_indoors(EnvironmentPalette::PeachAndLilac as u8);
        self.display_update()
            .set_sp0l(AccentPalette::CrimsonAndSilver as u8);
        self.follower_state_mut().set_palette_swap_flag(0);
        self.clear_overworld_aux_or_main_offset();

        self.palette_bg_and_fixed_color_black();
        self.palette_load_sp0l();
        self.palette_load_sprite_main();
        self.palette_load_ow_bg_main();
        self.palette_load_ow_bg1();
        self.palette_load_ow_bg2();
        self.palette_load_ow_bg3();
        self.palette_load_sprite_environment_dungeon();
        self.palette_load_hud();

        for i in 0..8 {
            self.display_update()
                .copy_color((Bank::Aux, 0xe8 + i), (Bank::Main, 0xd8 + i));
        }
    }

    /// ROM: `Dungeon_LoadPalettes`
    pub(in crate::zelda_rtl) fn dungeon_load_palettes(&mut self) {
        self.dungeon_load_palettes_before_cache();
        self.overworld_copy_palettes_to_cache();
    }

    pub(in crate::zelda_rtl) fn dungeon_load_palettes_before_cache(&mut self) {
        self.clear_overworld_aux_or_main_offset();
        self.palette_bg_and_fixed_color_black();
        self.palette_load_sp0l();
        self.palette_load_sprite_main();
        self.palette_load_sp5l();
        self.palette_load_sp6l();
        self.palette_load_sword();
        self.palette_load_shield();
        self.palette_load_sprite_environment();
        self.palette_load_link_armor_and_gloves();
        self.palette_load_hud();
        self.palette_load_dungeon_set();
        self.overworld_load_palettes_before_cache();
    }

    /// ROM: `Overworld_LoadPalettesInner`
    pub(in crate::zelda_rtl) fn overworld_load_palettes_inner(&mut self) {
        self.overworld_load_palettes_before_cache();
        self.overworld_copy_palettes_to_cache();
    }

    pub(super) fn overworld_load_palettes_before_cache(&mut self) {
        let main_indoors = self
            .game_state
            .display
            .palette_buffer
            .main_palette_indoors();
        let aux3_lo = self
            .game_state
            .display
            .palette_buffer
            .overworld_palette_aux3_lo();
        let main_indoors_copy = self
            .game_state
            .world
            .palette_theme
            .palette_main_indoors_copy();
        self.set_overworld_main_indoors_palette_backup(main_indoors);
        self.set_overworld_aux3_bg_palette_7_backup(aux3_lo);
        self.set_overworld_main_indoors_copy_palette_backup(main_indoors_copy);
        self.set_darkening_or_lightening_screen_word(2);
        self.set_countdown_word(0);
        self.clear_mosaic_target_level_word();
    }

    /// ROM: `Palette_Load_Sp0L`
    pub(in crate::zelda_rtl) fn palette_load_sp0l(&mut self) {
        let src = PALETTE_SPRITE_AUX3_SNES_ADDR
            + self
                .game_state
                .display
                .palette_buffer
                .sprite_palette_0_left() as u32
                * 7
                * 2;
        let dst = if self.palette_swap_enabled() {
            0x1e2
        } else {
            0x102
        };
        self.palette_load_single(src, dst, 6);
    }

    pub(in crate::zelda_rtl) fn palette_load_sp5l(&mut self) {
        let src = PALETTE_SPRITE_AUX1_SNES_ADDR
            + self
                .game_state
                .display
                .palette_buffer
                .sprite_palette_5_left() as u32
                * 7
                * 2;
        self.palette_load_single(src, 0x1a2, 6);
    }

    pub(in crate::zelda_rtl) fn palette_load_sp6l(&mut self) {
        let src = PALETTE_SPRITE_AUX1_SNES_ADDR
            + self
                .game_state
                .display
                .palette_buffer
                .sprite_palette_6_left() as u32
                * 7
                * 2;
        self.palette_load_single(src, 0x1c2, 6);
    }

    /// ROM: `Palette_Load_Sword`
    pub(in crate::zelda_rtl) fn palette_load_sword(&mut self) {
        let sword = self.game_state.inventory.items.sword_type();
        let sword_index = if (sword as i8) > 0 {
            sword.wrapping_sub(1) as usize
        } else {
            0
        };
        self.load_gear_palette_from_asset(82, sword_index * 3, 0x1b2, 2);
        self.signals_mut().increment_cgram_update_flag();
    }

    /// ROM: `Palette_Load_Shield`
    pub(in crate::zelda_rtl) fn palette_load_shield(&mut self) {
        let shield = self.game_state.inventory.items.shield_type();
        let shield_index = if shield != 0 {
            shield.wrapping_sub(1) as usize
        } else {
            0
        };
        self.load_gear_palette_from_asset(83, shield_index * 4, 0x1b8, 3);
        self.signals_mut().increment_cgram_update_flag();
    }

    /// ROM: `Palette_Load_SpriteMain`
    pub(in crate::zelda_rtl) fn palette_load_sprite_main(&mut self) {
        let first_row = if self.game_state.world.location.overworld_screen_index() & 0x40 != 0 {
            MainPalette::DarkOliveAndRed
        } else {
            MainPalette::LightJadeAndRed
        };
        let offset = first_row as u32 * 15 * 2;
        self.palette_load_multiple(PALETTE_MAIN_SPRITE_SNES_ADDR + offset, 0x122, 14, 3);
    }

    pub(in crate::zelda_rtl) fn palette_load_ow_bg_main(&mut self) {
        let src = PALETTE_OVERWORLD_BG_MAIN_SNES_ADDR
            + self
                .game_state
                .display
                .palette_buffer
                .overworld_palette_mode() as u32
                * 35
                * 2;
        self.palette_load_multiple(src, 0x42, 6, 4);
    }

    pub(in crate::zelda_rtl) fn palette_load_ow_bg1(&mut self) {
        let src = PALETTE_OVERWORLD_BG_AUX12_SNES_ADDR
            + self
                .game_state
                .world
                .palette_theme
                .overworld_palette_aux1_hi() as u32
                * 21
                * 2;
        self.palette_load_multiple(src, 0x52, 6, 2);
    }

    pub(in crate::zelda_rtl) fn palette_load_ow_bg2(&mut self) {
        let src = PALETTE_OVERWORLD_BG_AUX12_SNES_ADDR
            + self
                .game_state
                .display
                .palette_buffer
                .overworld_palette_aux2_hi() as u32
                * 21
                * 2;
        self.palette_load_multiple(src, 0xb2, 6, 2);
    }

    pub(in crate::zelda_rtl) fn palette_load_ow_bg3(&mut self) {
        let src = PALETTE_OVERWORLD_BG_AUX3_SNES_ADDR
            + self
                .game_state
                .display
                .palette_buffer
                .overworld_palette_aux3_lo() as u32
                * 7
                * 2;
        self.palette_load_single(src, 0xe2, 6);
    }

    pub(in crate::zelda_rtl) fn palette_load_sprite_environment_dungeon(&mut self) {
        let src = PALETTE_MISC_SPRITE_INDOORS_SNES_ADDR
            + self
                .game_state
                .display
                .palette_buffer
                .sprite_palette_6_right_indoors() as u32
                * 7
                * 2;
        self.palette_load_single(src, 0x1d2, 6);
    }

    pub(in crate::zelda_rtl) fn palette_load_sprite_environment(&mut self) {
        if self.game_state.world.location.is_indoors() {
            self.palette_load_sprite_environment_dungeon();
        } else {
            self.palette_misc_sprite_outdoors();
        }
    }

    pub(in crate::zelda_rtl) fn palette_misc_sprite_outdoors(&mut self) {
        use EnvironmentPalette::*;
        let (primary, slot6) = if self.game_state.world.location.overworld_screen_index() & 0x40 != 0 {
            (BrownAndMint, LilacAndSage)
        } else {
            (OliveAndSeafoam, ForestAndSand)
        };
        let source = |row: EnvironmentPalette| {
            PALETTE_MISC_SPRITE_INDOORS_SNES_ADDR + row as u32 * 7 * 2
        };
        let dst = if self.palette_swap_enabled() {
            0x1f2
        } else {
            0x112
        };
        self.palette_load_single(source(primary), dst, 6);
        self.palette_load_single(source(slot6), 0x1d2, 6);
    }

    /// ROM: `Palette_Load_HUD`
    pub(in crate::zelda_rtl) fn palette_load_hud(&mut self) {
        let src = HUD_PALETTE_SNES_ADDR
            + self.game_state.display.palette_buffer.hud_palette() as u32 * 32 * 2;
        self.palette_load_multiple(src, 0, 15, 1);
    }

    pub(in crate::zelda_rtl) fn palette_load_multiple_arbitrary_snes(
        &mut self,
        src: u32,
        dst: usize,
        x_ents: usize,
    ) {
        let dst_index = dst >> 1;
        for i in 0..=x_ents {
            let Some(color) = self.rom_or_asset_word_snes(src + i as u32 * 2) else {
                return;
            };
            self.set_aux_color_asset(dst_index + i, color);
            self.set_main_color_asset(dst_index + i, color);
        }
    }

    pub(in crate::zelda_rtl) fn palette_load_dungeon_set(&mut self) {
        let src = PALETTE_DUNGEON_BG_MAIN_SNES_ADDR
            + (self
                .game_state
                .display
                .palette_buffer
                .main_palette_indoors()
                >> 1) as u32
                * 90
                * 2;
        self.palette_load_multiple(src, 0x42, 14, 5);
        let dst = if self.palette_swap_enabled() {
            0x1e2
        } else {
            0x112
        };
        self.palette_load_single(src, dst, 6);
    }

    /// ROM: `Palette_Load_LinkArmorAndGloves`
    pub(in crate::zelda_rtl) fn palette_load_link_armor_and_gloves(&mut self) {
        let armor = self.game_state.inventory.items.armor() as usize;
        let Some(palette) = self.asset_raw(81).map(Vec::from) else {
            return;
        };
        let src = armor * 15 * 2;
        for i in 0..15 {
            let color = read_word_from_slice(&palette, src + i * 2);
            self.set_aux_color_asset((0x1e2 >> 1) + i, color);
            self.set_main_color_asset((0x1e2 >> 1) + i, color);
        }
        self.palette_update_gloves_color();
    }

    pub(in crate::zelda_rtl) fn palette_load_single(&mut self, src: u32, dst: usize, x_ents: usize) {
        let base_byte = ((dst
            + self
                .game_state
                .display
                .palette_buffer
                .overworld_aux_or_main_offset() as usize)
            >> 1)
            * 2;
        let base_idx = base_byte >> 1;
        for i in 0..=x_ents {
            let Some(color) = self.rom_or_asset_word_snes(src + i as u32 * 2) else {
                return;
            };
            self.set_aux_color_asset(base_idx + i, color);
        }
    }

    pub(in crate::zelda_rtl) fn palette_load_multiple(
        &mut self,
        src: u32,
        dst: usize,
        x_ents: usize,
        y_pals: usize,
    ) {
        let row_words = x_ents + 1;
        let total_words = row_words * (y_pals + 1);
        let palette_offset = self
            .game_state
            .display
            .palette_buffer
            .overworld_aux_or_main_offset() as usize;
        for ordinal in 0..total_words {
            let row = ordinal / row_words;
            let column = ordinal % row_words;
            let Some(color) = self.rom_or_asset_word_snes(src + ordinal as u32 * 2) else {
                return;
            };
            let byte_offset = dst + row * 32 + palette_offset + column * 2;
            self.set_aux_color_asset(byte_offset >> 1, color);
        }
    }
}

impl crate::zelda_rtl::DisplayUpdate<'_> {
    pub(in crate::zelda_rtl) fn palette_filter_range(&mut self, from: usize, to: usize) {
        let countdown = self.state.palette_filter.countdown_word();
        let darkening = self.state.palette_filter.is_darkening();
        self.transform_main_range(
            from,
            to,
            PaletteTransform::FilterRange {
                countdown,
                darkening,
            },
        );
    }
}
