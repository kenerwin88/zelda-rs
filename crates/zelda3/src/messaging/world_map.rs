//! Flute bird-travel menu and Mode 7 overworld map UI and sprites.

use super::*;

impl ZeldaState {
    /// ROM: `Module0E_0A_FluteMenu`
    pub(in crate::zelda_rtl) fn module0e_0a_flute_menu(&mut self) {
        match self.overworld().map_ui.map_state() {
            0 => self.world_map_fade_out(),
            1 => {
                self.overworld_mut().map_ui.set_birdtravel_status(0);
                self.world_map_load_light_world_map();
            }
            2 => self.world_map_load_sprite_gfx(),
            3 => self.world_map_brighten(),
            4 => {
                self.set_menu_timer(0x10);
                self.overworld_mut().map_ui.increment_map_state();
            }
            5 => self.flute_menu_handle_selection(),
            6 => self.world_map_restore_graphics(),
            7 => self.flute_menu_load_selected_screen(),
            8 => self.overworld_load_overlay_and_map(),
            9 => self.flute_menu_fade_in_and_quack(),
            // C Module0E_0A_FluteMenu asserts outside states 0..=9.
            state => panic!("Module0E_0A_FluteMenu invalid overworld_map_state {state}"),
        }
    }

    /// ROM: `FluteMenu_HandleSelection`
    pub(in crate::zelda_rtl) fn flute_menu_handle_selection(&mut self) {
        let input = &self.game_state.player.follower_link;
        let low = input.joypad1l_last();
        let confirm = (low | input.joypad1h_last()) & 0xc0 != 0;
        // The delay blocks confirmation but leaves destination navigation active.
        if !self.menu_delay_blocks_this_frame() && confirm {
            if self.game_state.enhanced_features.has(FEATURE_CANCEL_BIRD_TRAVEL) {
                // Once confirmed, the same byte carries the buttons into the fade.
                self.set_menu_timer(low);
            }
            self.overworld_mut().map_ui.increment_map_state();
            return;
        }

        if self.game_state.player.follower_link.filtered_joypad_h() & 10 != 0 {
            self.overworld_mut().map_ui.decrement_birdtravel_status();
            self.signals_mut().set_sound_effect_2(32);
        }
        if self.game_state.player.follower_link.filtered_joypad_h() & 5 != 0 {
            self.overworld_mut().map_ui.increment_birdtravel_status();
            self.signals_mut().set_sound_effect_2(32);
        }
        self.overworld_mut().map_ui.and_birdtravel_status(7);

        let mut pt = Point16U { x: 0, y: 0 };
        if self.game_state.frame.frame_counter & 0x10 != 0
            && self.world_map_calculate_oam_coordinates(&mut pt)
        {
            self.world_map_add_sprite(16, 2, 0x3e, 0, pt.x.wrapping_sub(4), pt.y.wrapping_sub(4));
        }

        let ybak = self.game_state.player.special_exit_position.y();
        let xbak = self.game_state.player.special_exit_position.x();
        for i in (0..8).rev() {
            let bird_x = u16::from(BIRD_TRAVEL_X_HIGH[i]) << 8 | u16::from(BIRD_TRAVEL_X_LOW[i]);
            let bird_y = u16::from(BIRD_TRAVEL_Y_HIGH[i]) << 8 | u16::from(BIRD_TRAVEL_Y_LOW[i]);
            self.overworld_mut().bird_travel_destinations.set_destination(i, bird_x, bird_y);
            self.game_state.player.special_exit_position
                .set_position(bird_x, bird_y);

            if self.world_map_calculate_oam_coordinates(&mut pt) {
                self.world_map_add_sprite(
                    i,
                    0,
                    if i == usize::from(self.overworld().map_ui.birdtravel_status()) {
                        0x30 + (self.game_state.frame.frame_counter & 6)
                    } else {
                        0x32
                    },
                    BIRD_TRAVEL_OVERWORLD_SCREEN_BY_STOP[i],
                    pt.x,
                    pt.y,
                );
            }
        }
        self.game_state.player.special_exit_position.set_position(xbak, ybak);
    }

    /// ROM: `FluteMenu_LoadSelectedScreen`
    pub(in crate::zelda_rtl) fn flute_menu_load_selected_screen(&mut self) {
        self.overworld_mut().event_info.clear_event_bits(0x3b, 0x20);
        self.overworld_mut().event_info.clear_event_bits(0x7b, 0x20);
        let dung_267 = self.saved_room_flags(267) & !0x0080;
        let dung_40 = self.saved_room_flags(40) & !0x0100;
        self.set_saved_room_flags(267, dung_267);
        self.set_saved_room_flags(40, dung_40);

        if self.game_state.messaging.runtime.menu_animation_timer() & 0x40 == 0 {
            self.flute_menu_load_transport();
        }

        self.flute_menu_load_selected_screen_palettes();
        let t = self.game_state.world.location.overworld_screen_index() & 0xbf;
        self.decompress_animated_overworld_tiles(if t == 3 || t == 5 || t == 7 {
            0x58
        } else {
            0x5a
        });
        self.overworld_set_fixed_col_and_scroll();
        self.clear_overworld_aux_or_main_offset();
        self.set_hud_palette(0);
        self.initialize_tilesets();
        self.overworld_mut().map_ui.increment_map_state();
        self.game_state.dungeon.room_load.set_draw_width_indicator(0);
        self.overworld_load_overlays2();
        self.frame_mut().decrement_submodule();
        self.signals_mut().set_sound_effect_2(16);
        let m = self
            .game_state
            .world
            .overworld_config_table()
            .current_music();
        self.signals_mut().set_ambient_sound_effect(m >> 4);
        let track = m & 0x0f;
        let music = if self.zelda_is_playing_music_track(track) {
            0xf3
        } else {
            track
        };
        self.signals_mut().set_music_control(music);
    }

    /// ROM: `Overworld_LoadOverlayAndMap`
    pub(in crate::zelda_rtl) fn overworld_load_overlay_and_map(&mut self) {
        let bak1 = self.game_state.frame.main_module_word();
        let bak2 = self.overworld().map_ui.map_state_word();
        self.overworld_load_and_build_screen();
        self.overworld_mut().map_ui.set_map_state_word(bak2.wrapping_add(1));
        self.frame_mut().set_main_module_word(bak1);
    }

    /// ROM: `FluteMenu_FadeInAndQuack`
    pub(in crate::zelda_rtl) fn flute_menu_fade_in_and_quack(&mut self) {
        self.increment_screen_brightness();
        if self.game_state.display.screen_brightness == 15 {
            self.bird_travel_finish_doit();
        } else {
            self.sprite_main();
        }
    }

    /// ROM: `BirdTravel_Finish_Doit`
    pub(in crate::zelda_rtl) fn bird_travel_finish_doit(&mut self) {
        self.overworld_mut().map_ui.set_map_state(0);
        self.frame_mut().set_subsubmodule(0);
        let saved_module = self.game_state.frame.saved_module_for_menu;
        self.frame_mut().enter_module(saved_module, 0);
        let hdma_enable_mask = self.game_state.display.ppu_scroll_copy.mapbak_hdmaen();
        self.set_hdma_enable_mask(hdma_enable_mask);
        self.add_bird_travel_something(0x27, 4);
        self.sprite_main();
    }

    /// ROM: `Messaging_OverworldMap`
    pub(in crate::zelda_rtl) fn messaging_overworld_map(&mut self) {
        match self.overworld().map_ui.map_state() {
            0 => self.world_map_fade_out(),
            1 => self.world_map_load_light_world_map(),
            2 => self.world_map_load_dark_world_map(),
            3 => self.world_map_load_sprite_gfx(),
            4 => self.world_map_brighten(),
            5 => self.world_map_player_control(),
            6 => self.world_map_restore_graphics(),
            7 => self.world_map_exit_map(),
            _ => {}
        }
    }

    /// ROM: `WorldMap_FadeOut`
    pub(in crate::zelda_rtl) fn world_map_fade_out(&mut self) {
        self.decrement_screen_brightness();
        if self.game_state.display.screen_brightness != 0 {
            return;
        }
        let hdmaen = self.game_state.display.hdma_enable_mask;
        self.ppu_scroll_mut().set_mapbak_hdmaen(hdmaen);
        self.enable_force_blank();
        self.display_update().set_mosaic_copy(3);
        self.overworld_mut().map_ui.increment_map_state();
        // C backs up MAPBAK_TM:MAPBAK_TS from the RAM word TM_COPY:TS_COPY.
        let tm_ts = read_le_u16(&self.ram, crate::game_state::constants::TM_COPY);
        self.ppu_scroll_mut().set_mapbak_tm_word(tm_ts);
        let bg1hofs = self.game_state.display.ppu_scroll_copy.bg1_h_copy2();
        let bg2hofs = self.game_state.display.ppu_scroll_copy.bg2_h_copy2();
        let bg1vofs = self.game_state.display.ppu_scroll_copy.bg1_v_copy2();
        let bg2vofs = self.game_state.display.ppu_scroll_copy.bg2_v_copy2();
        self.ppu_scroll_mut().set_map_backup_scrolls(bg1hofs, bg2hofs, bg1vofs, bg2vofs);
        self.ppu_scroll_mut().set_bg1_h_copy2(0);
        self.ppu_scroll_mut().set_bg2_h_copy2(0);
        self.ppu_scroll_mut().set_bg3_h_copy2(0);
        self.ppu_scroll_mut().set_bg1_v_copy2(0);
        self.ppu_scroll_mut().set_bg2_v_copy2(0);
        self.ppu_scroll_mut().set_bg3_v_copy2(0);
        let cgwsel_cgadsub = self
            .game_state
            .display
            .palette_filter
            .color_window_and_math_word();
        self.ppu_scroll_mut().set_mapbak_cgwsel_word(cgwsel_cgadsub);
        self.follower_link_state_mut()
            .set_link_dma_graphics_index_word(0x01fc);
        if self.game_state.world.location.overworld_screen_index() < 0x80 {
            self.game_state.player.special_exit_position.store_from_player_ram(&self.ram);
        }
        if self.game_state.inventory.save_progress.progress_indicator() < 2 {
            self.set_color_window_selection(0x80);
            self.set_color_math_control(0x61);
        }
        self.signals_mut().set_sound_effect_2(16);
        self.signals_mut().set_ambient_sound_effect(5);
        self.signals_mut().set_music_control(0xf2);
        self.display_update().set_bg_mode(7);
    }

    /// ROM: `WorldMap_LoadDarkWorldMap`
    pub(in crate::zelda_rtl) fn world_map_load_dark_world_map(&mut self) {
        if u16::from(self.game_state.world.location.overworld_screen_index()) & 0x40 != 0 {
            if let Some(tilemap) = self.asset_raw(68).map(Vec::from) {
                let len = tilemap.len().min(1024);
                self.copy_tilemap_upload_stripe_bytes(&tilemap[..len]);
            }
            self.request_graphics_upload(GraphicsUpload::DarkWorldMap);
        }
        self.overworld_mut().map_ui.increment_map_state();
    }

    /// ROM: `WorldMap_LoadSpriteGFX`
    pub(in crate::zelda_rtl) fn world_map_load_sprite_gfx(&mut self) {
        self.set_chr_halfslot_request(0x10);
        self.graphics_load_chr_half_slot();
        self.clear_chr_halfslot_request();
        self.overworld_mut().map_ui.increment_map_state();
    }

    /// ROM: `WorldMap_Brighten`
    pub(in crate::zelda_rtl) fn world_map_brighten(&mut self) {
        self.increment_screen_brightness();
        if self.game_state.display.screen_brightness == 15 {
            self.overworld_mut().map_ui.increment_map_state();
        }
    }

    /// ROM: `WorldMap_PlayerControl`
    pub(in crate::zelda_rtl) fn world_map_player_control(&mut self) {
        if self.overworld_map_flags() & 0x80 != 0 {
            self.overworld_mut().map_ui.and_map_flags(!0x80);
            self.overworld_map_setup_hdma();
        }

        if self.overworld_map_flags() == 0 && self.did_press_button_for_map() {
            self.overworld_mut().map_ui.increment_map_state();
            return;
        }

        if self.game_state.dungeon.room_load.draw_width_indicator() != 0 {
            let draw_width = self
                .game_state
                .dungeon
                .room_load
                .draw_width_indicator()
                .wrapping_sub(1);
            self.game_state.dungeon.room_load
                .set_draw_width_indicator(draw_width);
        } else if self.game_state.player.follower_link.filtered_joypad_l() & 0x30 != 0
            || self.did_press_button_for_map()
        {
            self.signals_mut().set_sound_effect_2(36);
            self.game_state.dungeon.room_load.set_draw_width_indicator(8);
            let t = (self.overworld_map_flags() ^ 1) & 1;
            self.overworld_mut().map_ui.set_map_flags(t | 0x80);
            self.overworld_mut().map_zoom.set_timer(OVERWORLD_MAP_ZOOM_TIMERS[t as usize]);
            if self.mode7_zoom_timer() == 12 {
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
            } else {
                self.ppu_scroll_mut().set_bg1_v_copy2(200);
                self.ppu_scroll_mut().set_mode7_center_y(200 + 256);
                self.ppu_scroll_mut().set_bg1_h_copy2(128);
            }
        }

        if self.overworld_map_flags() != 0 {
            let k = ((self.game_state.player.follower_link.joypad1h_last() & 12) >> 1) as usize;
            let bg1vofs = self.game_state.display.ppu_scroll_copy.bg1_v_copy2();
            if bg1vofs != OVERWORLD_MAP_SCROLL_TARGETS[k] {
                let next = bg1vofs.wrapping_add(OVERWORLD_MAP_SCROLL_DELTAS[k] as u16);
                self.ppu_scroll_mut().set_bg1_v_copy2(next);
                self.ppu_scroll_mut().set_mode7_center_y(next.wrapping_add(0x100));
            }
            let k = ((self.game_state.player.follower_link.joypad1h_last() & 3) * 2 + 1) as usize;
            let bg1hofs = self.game_state.display.ppu_scroll_copy.bg1_h_copy2();
            if bg1hofs != OVERWORLD_MAP_SCROLL_TARGETS[k] {
                self.ppu_scroll_mut()
                    .set_bg1_h_copy2(bg1hofs.wrapping_add(OVERWORLD_MAP_SCROLL_DELTAS[k] as u16));
            }
        }

        self.world_map_handle_sprites();
    }

    /// ROM: `WorldMap_RestoreGraphics`
    pub(in crate::zelda_rtl) fn world_map_restore_graphics(&mut self) {
        self.decrement_screen_brightness();
        if self.game_state.display.screen_brightness != 0 {
            return;
        }
        self.enable_force_blank();
        self.overworld_mut().map_ui.increment_map_state();
        let aux = self
            .game_state
            .display
            .palette_buffer
            .aux_full_slice()
            .to_vec();
        self.display_update().copy_main_full_from_tagged(
            &aux,
            crate::game_state::PaletteSliceSource::MirrorBank(zelda3_palette::Bank::Aux),
        );
        let cgwsel_cgadsub = self.game_state.display.ppu_scroll_copy.mapbak_cgwsel_word();
        self.set_color_window_and_math_word(cgwsel_cgadsub);
        self.ppu_scroll_mut().set_bg3_live(0, 0);
        let bg1hofs = self
            .game_state
            .display
            .ppu_scroll_copy
            .map_backup_bg1_h_copy2();
        let bg2hofs = self
            .game_state
            .display
            .ppu_scroll_copy
            .map_backup_bg2_h_copy2();
        let bg1vofs = self
            .game_state
            .display
            .ppu_scroll_copy
            .map_backup_bg1_v_copy2();
        let bg2vofs = self
            .game_state
            .display
            .ppu_scroll_copy
            .map_backup_bg2_v_copy2();
        self.ppu_scroll_mut().set_bg1_h_copy2(bg1hofs);
        self.ppu_scroll_mut().set_bg2_h_copy2(bg2hofs);
        self.ppu_scroll_mut().set_bg1_v_copy2(bg1vofs);
        self.ppu_scroll_mut().set_bg2_v_copy2(bg2vofs);
        let tm_ts = self.game_state.display.ppu_scroll_copy.mapbak_tm_word();
        self.set_layer_masks_word(tm_ts);
        self.attract_set_up_conclusion_hdma();
    }

    /// ROM: `Attract_SetUpConclusionHDMA`
    pub(in crate::zelda_rtl) fn attract_set_up_conclusion_hdma(&mut self) {
        // $0A:BC33 points only channel 7 at the table; channel 6 keeps the
        // world map's ($0A:BDCF, indirect bank $0A) for later effects.
        self.set_screen_effect(ScreenEffect::VerticalPerspective);
        self.set_hdma_enable_mask(0x80);
        self.display_update().set_bg_mode(9);
        self.clear_core_update_disable_flag();
    }

    /// ROM: `WorldMap_ExitMap`
    pub(in crate::zelda_rtl) fn world_map_exit_map(&mut self) {
        self.clear_overworld_aux_or_main_offset();
        self.set_hud_palette(0);
        self.initialize_tilesets();
        self.signals_mut().increment_cgram_update_flag();
        self.game_state.dungeon.room_load.set_draw_width_indicator(0);
        self.overworld_mut().map_ui.set_map_state(0);
        self.frame_mut().set_subsubmodule(0);
        let saved_module = self.game_state.frame.saved_module_for_menu;
        self.frame_mut().enter_module(saved_module, 32);
        self.clear_vram_upload_cursor();
        let hdma_enable_mask = self.game_state.display.ppu_scroll_copy.mapbak_hdmaen();
        self.set_hdma_enable_mask(hdma_enable_mask);
        let music = self
            .game_state
            .world
            .overworld_config_table()
            .current_music();
        self.signals_mut().set_ambient_sound_effect(music >> 4);
        self.signals_mut().set_sound_effect_2(0x10);
        self.signals_mut().set_music_control(0xf3);
    }

    /// ROM: `WorldMap_HandleSprites`
    pub(in crate::zelda_rtl) fn world_map_handle_sprites(&mut self) {
        let ybak = self.game_state.player.special_exit_position.y();
        let xbak = self.game_state.player.special_exit_position.x();

        if self.game_state.frame.frame_counter & 0x10 != 0 {
            if let Some((x, y)) = self.world_map_calculate_current_oam_coordinates() {
                self.world_map_add_sprite(0, 2, 0x3e, 0, x.wrapping_sub(4), y.wrapping_sub(4));
            }
        }

        let k = 15;
        if self.game_state.world.location.overworld_screen_index() < 0x40
            && !self
                .game_state
                .world
                .overworld
                .bird_travel_destinations
                .destination(k)
                .is_empty()
        {
            if self.game_state.frame.frame_counter == 0 {
                self.overworld_mut().map_ui.increment_bird_travel_stop_status(k);
            }
            let bird = self
                .game_state
                .world
                .overworld
                .bird_travel_destinations
                .destination(k);
            let bird_x = bird.x;
            let bird_y = bird.y;
            self.game_state.player.special_exit_position
                .set_position(bird_x, bird_y);
            if let Some((x, y)) = self.world_map_calculate_current_oam_coordinates() {
                self.world_map_add_sprite(
                    15,
                    2,
                    OVERWORLD_MAP_BIRD_FRAME_CHARS
                        [(self.game_state.frame.frame_counter >> 1 & 3) as usize],
                    0x6a,
                    x,
                    y,
                );
            }
        }

        if self.game_state.world.overworld.event_info.event_info(0x5b) & 0x20 == 0
            && (((self
                .game_state
                .inventory
                .save_progress
                .map_icons_indicator()
                >= 6) as u8
                ^ self.game_state.world.region.is_in_dark_world() as u8)
                & 1)
                == 0
        {
            self.world_map_handle_crystal_sprites();
        }

        self.game_state.player.special_exit_position.set_position(xbak, ybak);
    }

    /// ROM: `WorldMap_HandleCrystalSprites`
    pub(super) fn world_map_handle_crystal_sprites(&mut self) {
        let k = self
            .game_state
            .inventory
            .save_progress
            .map_icons_indicator() as usize;
        if k >= 9 {
            return;
        }
        for crystal in 0..7 {
            let have_marker = if crystal < 3 {
                self.game_state
                    .inventory
                    .overworld_map_check_for_pendant(crystal)
                    || self
                        .game_state
                        .inventory
                        .overworld_map_check_for_crystal(crystal)
            } else {
                self.game_state
                    .inventory
                    .overworld_map_check_for_crystal(crystal)
            };
            if have_marker || (OVERWORLD_MAP_CRYSTAL_ICON_X_POSITIONS[crystal][k] as i16) < 0 {
                continue;
            }
            self.game_state.player.special_exit_position.set_position(
                OVERWORLD_MAP_CRYSTAL_ICON_X_POSITIONS[crystal][k],
                OVERWORLD_MAP_CRYSTAL_ICON_Y_POSITIONS[crystal][k],
            );
            let mut info = OVERWORLD_MAP_CRYSTAL_ICON_INFO_TILES[crystal][k];
            let t = (info >> 8) as u8;
            if t != 0 {
                if t != 100 && self.game_state.frame.frame_counter & 0x10 != 0 {
                    continue;
                }
                self.game_state.player.special_exit_position
                    .offset_position(0u16.wrapping_sub(4), 0u16.wrapping_sub(4));
            }
            if let Some((x, y)) = self.world_map_calculate_current_oam_coordinates() {
                let mut ext = 2;
                if info >> 8 == 0 {
                    info = u16::from(
                        OVERWORLD_MAP_CRYSTAL_ICON_FRAMES
                            [(self.game_state.frame.frame_counter >> 3 & 3) as usize],
                    ) << 8
                        | 0x32;
                    ext = 0;
                }
                self.world_map_add_sprite(14 - crystal, ext, info as u8, (info >> 8) as u8, x, y);
            }
        }
    }

    /// ROM: `WorldMap_CalculateOamCoordinates`
    pub(in crate::zelda_rtl) fn world_map_calculate_oam_coordinates(&mut self, pt: &mut Point16U) -> bool {
        if let Some((x, y)) = self.world_map_calculate_current_oam_coordinates() {
            pt.x = x;
            pt.y = y;
            true
        } else {
            false
        }
    }

    /// ROM: `WorldMap_CalculateCurrentOamCoordinates`
    pub(super) fn world_map_calculate_current_oam_coordinates(&self) -> Option<(u16, u16)> {
        let spexit = &self.game_state.player.special_exit_position;
        let y_spexit = spexit.y();
        let x_spexit = spexit.x();
        if self.overworld_map_flags() == 0 {
            let j = (-(i32::from(y_spexit >> 4))
                + i32::from(self.game_state.display.ppu_scroll_copy.mode7_center_y())
                + i32::from((y_spexit >> 3) & 1)
                - 0xc0) as usize;
            let yval = 13u16.wrapping_mul(*OVERWORLD_MAP_PROJECTION_CURVE.get(j)? as u16) >> 4;
            let mut at = (x_spexit >> 4) as u8;
            let below = at < 0x80;
            at = at.wrapping_sub(0x80);
            if (at as i8) < 0 {
                at = !at;
            }
            let t1 = (((if yval < 224 { yval } else { 0 }) * 0x54) >> 8) as u8 + 0xb2;
            let t2 = ((u16::from(at) * u16::from(t1)) >> 8) as u8;
            let x = if below {
                0x80u16.wrapping_sub(u16::from(t2))
            } else {
                u16::from(t2).wrapping_add(0x80)
            };
            Some((
                x.wrapping_sub(self.game_state.display.ppu_scroll_copy.bg1_h_copy2())
                    .wrapping_add(0x80),
                yval + 12,
            ))
        } else {
            let t0 = (-(i32::from(y_spexit >> 4))
                + i32::from(self.game_state.display.ppu_scroll_copy.mode7_center_y())
                - 0x80) as u16;
            if t0 >= 0x100 {
                return None;
            }
            let t1 = (t0 * 37) >> 4;
            let yval = *OVERWORLD_MAP_PROJECTION_CURVE.get(t1 as usize)? as u16;
            let mut t2 = x_spexit;
            let below = t2 < 0x7f8;
            t2 = t2.wrapping_sub(0x7f8);
            if (t2 as i16) < 0 {
                t2 = (!t2).wrapping_add(1);
            }
            let t3 = if yval < 226 { yval } else { 0 };
            let t4 = ((t3 * 84) >> 8) + 178;
            let t5 = ((t2 as u8 as u16) * t4) >> 8;
            let t6 = ((t2 >> 8) * t4).wrapping_add(t5);
            let mut t7 = if below {
                0x800u16.wrapping_sub(t6)
            } else {
                t6.wrapping_add(0x800)
            };
            let below2 = t7 < 0x800;
            t7 = t7.wrapping_sub(0x800);
            let t8 = if below2 { (!t7).wrapping_add(1) } else { t7 };
            let t9 = ((t8 as u8 as u16) * 45) >> 8;
            let t10 = ((t8 >> 8) * 45).wrapping_add(t9);
            let t11 = if below2 {
                0x80u16.wrapping_sub(t10)
            } else {
                t10.wrapping_add(0x80)
            };
            let xval = t11.wrapping_sub(self.game_state.display.ppu_scroll_copy.bg1_h_copy2());
            let xt = if self
                .game_state
                .enhanced_features
                .has(FEATURE_EXTEND_SCREEN64_MAP)
            {
                0x48
            } else {
                0
            };
            if xval.wrapping_add(0x80).wrapping_add(xt) >= 0x100 + xt * 2 {
                return None;
            }
            Some((xval.wrapping_add(0x81), yval.wrapping_add(16)))
        }
    }

    /// ROM: `WorldMap_AddSprite`
    pub(in crate::zelda_rtl) fn world_map_add_sprite(
        &mut self,
        spr: usize,
        big: u8,
        flags: u8,
        ch: u8,
        x: u16,
        y: u16,
    ) {
        let mut big = big;
        let mut flags = flags;
        let mut ch = ch;
        let mut x = x;
        let mut y = y;

        if self.game_state.frame.frame_counter & 0x10 == 0 && ch == 100 {
            assert!(spr >= 8);
            ch = OVERWORLD_MAP_ICON_TILES[spr - 8];
            flags = 0x32;
            big = 0;
        } else {
            x = x.wrapping_sub(4);
            y = y.wrapping_sub(4);
        }
        if self
            .game_state
            .enhanced_features
            .has(FEATURE_EXTEND_SCREEN64_MAP)
        {
            big |= ((x >> 8) as u8) & 1;
        }
        self.oam_update()
            .set_oam_plain(spr, x as u8, y as u8, ch, flags, big);
    }

}

impl crate::game_state::InventoryState {
    /// ROM: `OverworldMap_CheckForPendant`
    pub(in crate::zelda_rtl) fn overworld_map_check_for_pendant(&self, k: usize) -> bool {
        self.save_progress.map_icons_indicator() == 3
            && self.player_resources.pendant_flags() & OVERWORLD_MAP_PENDANT_BIT_MASKS[k] != 0
    }

    /// ROM: `OverworldMap_CheckForCrystal`
    pub(in crate::zelda_rtl) fn overworld_map_check_for_crystal(&self, k: usize) -> bool {
        self.save_progress.map_icons_indicator() == 7
            && self.player_resources.crystal_flags() & OVERWORLD_MAP_CRYSTAL_BIT_MASKS[k] != 0
    }
}
