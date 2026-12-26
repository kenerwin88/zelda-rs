//! Rain overlay, Magic Mirror HDMA warp, whirlpool, spotlight transitions, flute travel, and screen properties.

use super::*;

impl ZeldaState {
    /// ROM: `Module10_00_OpenIris`
    pub(in crate::zelda_rtl) fn module10_00_open_iris(&mut self) {
        self.spotlight_open();
        self.increment_submodule();
    }

    /// ROM: `OverworldOverlay_HandleRain`
    pub(in crate::zelda_rtl) fn overworld_overlay_handle_rain(&mut self) {
        let screen = self.game_state.world.location.overworld_screen_index();
        if screen != 0x70
            && self.game_state.inventory.save_progress.progress_indicator() >= 2
        {
            return;
        }
        if self.game_state.world.overworld.event_info.event_info(0x70) & 0x20 != 0 {
            return;
        }
        match self.game_state.frame.frame_counter {
            3 | 88 => self.set_color_math_control(0x32),
            5 | 44 | 90 => self.set_color_math_control(0x72),
            36 => {
                self.set_sound_effect_1(0x36);
                self.set_color_math_control(0x32);
            }
            _ => {}
        }
        if self.game_state.frame.frame_counter & 3 != 0 {
            return;
        }
        let next = self
            .game_state
            .world
            .transient
            .move_overlay_counter
            .wrapping_add(1)
            & 3;
        self.world_transient_mut().set_move_overlay_ctr(next);
        let idx = usize::from(next);
        let bg1_x = self.game_state.display.ppu_scroll_copy.bg1_h_copy2();
        let high_x = ((bg1_x >> 8) as u8).wrapping_add(OVERWORLD_RAIN_X_OFFSETS[idx]);
        self.set_bg1_x((bg1_x & 0xff) | (u16::from(high_x) << 8));
        let bg1_y = self.game_state.display.ppu_scroll_copy.bg1_v_copy2();
        let high_y = ((bg1_y >> 8) as u8).wrapping_add(OVERWORLD_RAIN_Y_OFFSETS[idx]);
        self.set_bg1_y((bg1_y & 0xff) | (u16::from(high_y) << 8));
    }

    /// ROM: `Overworld_ResetMosaicDown`
    pub(in crate::zelda_rtl) fn overworld_reset_mosaic_down(&mut self) {
        if self.game_state.display.palette_filter.countdown() & 1 != 0 {
            self.decrement_mosaic_level_by(0x10);
        }
        self.set_bg_mode(9);
        self.set_mosaic_copy_from_level_or(7);
    }

    /// ROM: `Overworld_Func1D`
    pub(in crate::zelda_rtl) fn overworld_func1d(&mut self) {
        // Overworld_Func1D is an assert-only dispatch slot in the C port.
        panic!("Overworld_Func1D reached");
    }

    /// ROM: `Overworld_Func1E`
    pub(in crate::zelda_rtl) fn overworld_func1e(&mut self) {
        // Overworld_Func1E is an assert-only dispatch slot in the C port.
        panic!("Overworld_Func1E reached");
    }

    /// ROM: `Overworld_FinishTransGfx`
    pub(in crate::zelda_rtl) fn overworld_finish_trans_gfx(&mut self) {
        self.set_core_update_disable_flag(10);
        self.set_pending_nmi_subroutine(10);
        self.increment_submodule();
    }

    /// ROM: `Overworld_Func22`
    pub(in crate::zelda_rtl) fn overworld_func22(&mut self) {
        self.increment_screen_brightness();
        if self.game_state.display.screen_brightness == 15 {
            self.set_submodule(0);
            self.set_subsubmodule(0);
        }
    }

    /// ROM: `Overworld_Func18`
    pub(in crate::zelda_rtl) fn overworld_func18(&mut self) {
        self.follower_link_state_mut().clear_swim_fast_state();
        let module = self.game_state.frame.main_module;
        let submodule = self.game_state.frame.submodule;
        self.overworld_enter_special_area();
        self.overworld_load_overlays();
        self.set_submodule(submodule.wrapping_add(1));
        self.set_main_module(module);
    }

    /// ROM: `Overworld_Func19`
    pub(in crate::zelda_rtl) fn overworld_func19(&mut self) {
        let module = self.game_state.frame.main_module;
        let submodule = self.game_state.frame.submodule;
        self.module08_02_load_and_advance();
        self.set_submodule(submodule.wrapping_add(1));
        self.set_main_module(module);
    }

    /// ROM: `Overworld_Func2B`
    pub(in crate::zelda_rtl) fn overworld_func2b(&mut self) {
        self.palette_anim_get_master_sword();
    }

    /// ROM: `Overworld_WeathervaneExplosion`
    pub(in crate::zelda_rtl) fn overworld_weathervane_explosion(&mut self) {}

    pub(in crate::zelda_rtl) fn initialize_mirror_hdma(&mut self) {
        // $02:B232 JSL $00:FDEE, M8/X8, DB=$00: initialize wave
        // scratch/channel registers and the ROM's 224-word table prefix.


        self.clear_hdma_enable_mask();

        self.game_state.inventory.mirror_warp.initialize_hdma_wave_state();

        self.hdma_set_transfer_only(0x42, 0x0d, 0x0f);

        let value = self.game_state.display.ppu_scroll_copy.bg2_h_copy2();
        // $00:FE3E..FE55: X=$3E down to zero, seven interleaved stores.
        for i in (0..32).rev() {

            for stripe in 0..7 {
                self.set_spotlight_hdma_table_dynamic_entry(i + stripe * 32, value);
            }

        }
        // Preserve native off-screen padding; it has no ROM instructions.
        for i in 224..240 {
            self.set_spotlight_hdma_table_dynamic_entry(i, value);
        }

        self.set_hdma_enable_mask(0xc0);

    }

    /// ROM: `MirrorWarp_BuildWavingHDMATable`
    pub(in crate::zelda_rtl) fn mirror_warp_build_waving_hdma_table(&mut self) {
        self.mirror_warp_run_animation_submodules();
        self.mirror_warp_build_waving_table_after_animation();
    }

    pub(super) fn mirror_warp_build_waving_table_after_animation(&mut self) {
        if self.game_state.frame.frame_counter & 1 != 0 {
            return;
        }

        let mut y = 240usize - 8;
        loop {
            let value = self.spotlight_hdma_table_dynamic_entry(y - 8);
            for off in [0usize, 2, 4, 6] {
                self.set_spotlight_hdma_table_dynamic_entry(y + off, value);
            }
            y -= 8;
            if y == 0 {
                break;
            }
        }

        let mirror = &self.game_state.inventory.mirror_warp;
        let target = mirror.target_offset();
        let mut t = mirror.displacement().wrapping_add(mirror.velocity_delta());
        if !sign16(t.wrapping_sub(target) ^ target) {
            t = target;
            let mirror = &mut self.game_state.inventory.mirror_warp;
            mirror.reset_wave_and_subpixel();
            mirror.toggle_target_index();
        }

        self.game_state.inventory.mirror_warp.set_displacement(t);
        t = t.wrapping_add(self.game_state.inventory.mirror_warp.subpixel());
        self.game_state.inventory.mirror_warp.set_subpixel_low_from(t);
        if sign16(t) {
            t |= 0x00ff;
        } else {
            t &= !0x00ff;
        }

        t = self
            .game_state
            .inventory
            .mirror_warp
            .wave_offset()
            .wrapping_add(t.swap_bytes());
        self.game_state.inventory.mirror_warp.set_wave_offset(t);
        if self.game_state.display.palette_filter.countdown() >= 0x30 && (t & !7) == 0 {
            self.game_state.inventory.mirror_warp
                .shrink_target_offsets_for_dewaving();
            self.increment_subsubmodule();
            t = 0;
        }

        let value = t.wrapping_add(self.game_state.display.ppu_scroll_copy.bg2_h_copy2());
        for off in [0usize, 2, 4, 6] {
            self.set_spotlight_hdma_table_dynamic_entry(off, value);
        }
    }

    /// ROM: `MirrorWarp_BuildDewavingHDMATable`
    pub(in crate::zelda_rtl) fn mirror_warp_build_dewaving_hdma_table(&mut self) {
        self.mirror_warp_run_animation_submodules();
        self.mirror_warp_build_dewaving_table_after_animation();
    }

    pub(super) fn mirror_warp_build_dewaving_table_after_animation(&mut self) {
        if self.game_state.frame.frame_counter & 1 != 0 {
            return;
        }

        let mut y = 240usize - 8;
        loop {
            let value = self.spotlight_hdma_table_dynamic_entry(y - 8);
            for off in [0usize, 2, 4, 6] {
                self.set_spotlight_hdma_table_dynamic_entry(y + off, value);
            }
            y -= 8;
            if y == 0 {
                break;
            }
        }

        let t = self.spotlight_hdma_table_dynamic_entry(0x0c0)
            | self.spotlight_hdma_table_dynamic_entry(0x0c8)
            | self.spotlight_hdma_table_dynamic_entry(0x0d0)
            | self.spotlight_hdma_table_dynamic_entry(0x0d8);
        if t == self.game_state.display.ppu_scroll_copy.bg2_h_copy2() {
            self.clear_hdma_enable_mask();
            self.increment_subsubmodule();
            self.overworld_set_fixed_col_and_scroll();

            if self.game_state.world.location.overworld_screen_index() & 0x3f != 0x1b {
                let bg2x = self.game_state.display.ppu_scroll_copy.bg2_h_copy2();
                let bg2y = self.game_state.display.ppu_scroll_copy.bg2_v_copy2();
                self.set_bg1_x(bg2x);
                self.set_bg1_h_copy(bg2x);
                self.set_bg2_h_copy(bg2x);
                self.set_bg1_y(bg2y);
                self.set_bg1_v_copy(bg2y);
                self.set_bg2_v_copy(bg2y);
            }
        }
    }

    /// ROM: `MirrorWarp_FinalizeAndLoadDestination`
    pub(in crate::zelda_rtl) fn mirror_warp_finalize_and_load_destination(&mut self) {
        self.hdma_retarget_channel7_window();
        self.iris_spotlight_reset_table();
        self.set_countdown_word(0);
        self.set_darkening_or_lightening_screen_word(0);
        self.reload_previously_loaded_sheets();
        self.complete_mirror_warp_finalize_after_reload();
    }

    pub(super) fn complete_mirror_warp_finalize_after_reload(&mut self) {


        // $02:B297 follows the completed $B293 JSL, including on continuation.

        self.overworld_set_song_list();

        self.set_hdma_enable_mask(0x80);

        let screen = self.game_state.world.location.overworld_screen_index() as usize;
        let music = self.overworld_config_table().music(screen);
        self.set_music_control(music & 0x0f);
        self.set_ambient_sound_effect(music >> 4);
        if self.game_state.world.location.overworld_screen_index() < 0x40 {

        } else {

            if self.game_state.inventory.items.moon_pearl() != 0 {

            }
        }
        if self.game_state.world.location.overworld_screen_index() >= 0x40
            && self.game_state.inventory.items.moon_pearl() == 0
        {
            self.set_music_control(4);
        }


        self.save_submodule_for_menu();
        self.set_submodule(0);
        self.set_subsubmodule(0);
        self.set_overworld_map_state(0);
        self.clear_core_update_disable_flag();
    }

    /// ROM: `Module09_MirrorWarp`
    pub(in crate::zelda_rtl) fn module09_mirror_warp(&mut self) {
        // $02:B1FA JSL $B1FF (Module09/$23's $A453 table word). JumpTableLong pulls
        // its return: only STY/PLY remain in that child; the rest is this frame.


        {


        }

        self.increment_core_update_disable_flag();
        match self.game_state.frame.subsubmodule {
            0 => {

                if self.game_state.world.location.overworld_screen_index() >= 0x80 {

                    self.set_submodule(0);
                    self.set_subsubmodule(0);
                    self.set_overworld_map_state(0);
                    return;
                }


                self.set_music_control(8);
                self.set_flag_overworld_area_changed(8);
                self.follower_link_state_mut().set_blink_countdown(0x90);
                self.initialize_mirror_hdma();

                self.game_state.inventory.save_progress.xor_dark_world_state(0x40);
                self.set_overworld_peg_puzzle_progress(0);
                let screen = (self.game_state.world.location.overworld_screen_index() & 0x3f)
                    | self.game_state.inventory.save_progress.dark_world_state();
                self.set_overworld_screen(screen);
                self.set_overworld_area_index(screen);
                self.set_overworld_map_state(0);
                self.palette_filter_initialize_white_filter();

                self.overworld_load_gfx_and_screen_size();

                self.increment_subsubmodule();
            }
            1 => {

                self.increment_subsubmodule();
                self.set_hdma_enable_mask(0xc0);
                self.mirror_warp_build_waving_hdma_table();
            }
            2 => self.mirror_warp_build_waving_hdma_table(),
            3 => self.mirror_warp_build_dewaving_hdma_table(),
            _ => self.mirror_warp_finalize_and_load_destination(),
        }
    }

    pub(super) fn set_small_overworld_mirror_map_position(&mut self) {
        self.set_overworld_map16_src_off(0x0390);
        self.set_overworld_map16_y_unit((0x0390u16.wrapping_sub(0x0400) & 0x0f80) >> 7);
        self.set_overworld_map16_dst_off((0x0390u16.wrapping_sub(0x0010) & 0x003e) >> 1);
    }

    /// ROM: `Overworld_DrawScreenAtCurrentMirrorPosition`
    pub(in crate::zelda_rtl) fn overworld_draw_screen_at_current_mirror_position(&mut self) {
        let bak_src_off = self.overworld_map16_src_off();
        let bak_dst_off = self.overworld_map16_dst_off();
        let bak_y_unit = self.overworld_map16_y_unit();
        if self.overworld_map_is_small() {
            self.set_small_overworld_mirror_map_position();
        }
        self.overworld_draw_quadrants_and_overlays();
        if self.game_state.frame.submodule == 44 {
            self.mirror_bonk_recover_changed_tiles();
        }
        self.set_overworld_map16_y_unit(bak_y_unit);
        self.set_overworld_map16_dst_off(bak_dst_off);
        self.set_overworld_map16_src_off(bak_src_off);
    }

    /// `MirrorWarp_LoadSpritesAndColors` after its blink-countdown store: the
    /// Map16ToMap8 conversion, palette loads, sprite reset/reload, and portal.
    pub(in crate::zelda_rtl) fn mirror_warp_load_sprites_and_colors_after_blink(&mut self) {
        self.mirror_warp_load_sprites_map16_palettes_and_reset();
        self.mirror_warp_load_sprites_reload_and_portal();
    }

    /// The first phase: the fixed-size main-page conversion, the palette
    /// loads and colour constants, and `Sprite_ResetAll` (the wire clears the
    /// sprite table three hosts into the call at route host 211560).
    pub(super) fn mirror_warp_load_sprites_map16_palettes_and_reset(&mut self) {
        let bak_src_off = self.overworld_map16_src_off();
        let bak_dst_off = self.overworld_map16_dst_off();
        let bak_y_unit = self.overworld_map16_y_unit();
        if self.overworld_map_is_small() {
            self.set_small_overworld_mirror_map_position();
        }
        self.map16_to_map8(OverworldMap16SourcePage::Main, 0);
        self.set_overworld_map16_y_unit(bak_y_unit);
        self.set_overworld_map16_dst_off(bak_dst_off);
        self.set_overworld_map16_src_off(bak_src_off);

        self.overworld_load_screens_palette_set();
        let sc = self.game_state.world.location.overworld_screen_index() as usize;
        self.overworld_load_palettes(
            self.get_overworld_bg_palette(sc as u8),
            self.overworld_config_table().sprite_palette(sc),
        );
        self.palette_special_ow();
        self.overworld_set_fixed_col_and_scroll();
        if self.game_state.world.location.overworld_screen_index() == 0x1b
            || self.game_state.world.location.overworld_screen_index() == 0x5b
        {
            self.set_sub_screen_layers(1);
        }
        for i in 0..16 * 6 {
            self.set_main_color_constant(32 + i, 0x7fff);
        }
        self.set_main_color_constant(0, 0x7fff);
        if u16::from(self.game_state.world.location.overworld_screen_index()) == 0x5b {
            self.set_main_color_constant(0, 0);
            self.set_main_color_constant(32, 0);
        }
        self.sprite_reset_all();
    }

    /// The second phase: the overworld sprite reload, Link's item reset, the
    /// torch/player reset, and the portal spawn.
    pub(super) fn mirror_warp_load_sprites_reload_and_portal(&mut self) {
        self.sprite_reload_all_overworld();
        self.link_item_reset_from_overworld_things();
        self.dungeon_reset_torch_background_and_player_inner();
        self.follower_link_state_mut().set_handler_state(20);
        if self.game_state.world.location.overworld_screen_index() & 0x40 == 0 {
            self.sprite_initialize_mirror_portal();
        }
    }

    /// ROM: `Module09_2E_Whirlpool`
    pub(in crate::zelda_rtl) fn module09_2e_whirlpool(&mut self) {
        self.increment_core_update_disable_flag();
        match self.game_state.frame.subsubmodule {
            0 => {
                self.set_sound_effect_1(0x34);
                self.set_ambient_sound_effect(5);
                self.set_overworld_map_state(0);
                self.set_countdown(0);
                self.increment_subsubmodule();
            }
            1 => self.palette_filter_whirlpool_blue(),
            2 => self.palette_filter_isolate_whirlpool_blue(),
            3 => {
                self.set_fixed_color_blue(0x9f);
                self.clear_overworld_aux_or_main_offset();
                self.set_hud_palette(0);
                self.find_partner_whirlpool_exit();
                self.game_state.dungeon.room_load.set_draw_width_indicator(0);
                if !self.prepare_overworld_load_overlays() {
                    self.finish_overworld_load_overlays();
                    self.complete_module09_load_overlays_case_tail();
                }
            }
            4 | 6 => {
                self.set_pending_nmi_subroutine(13);
                self.increment_core_update_disable_flag();
                self.increment_subsubmodule();
            }
            5 => {
                self.overworld_load_overlay_and_map();
                self.set_pending_nmi_subroutine(12);
                self.set_screen_brightness(0x0f);
                self.increment_core_update_disable_flag();
                self.increment_subsubmodule();
            }
            7 => {
                self.module09_load_aux_gfx();
                self.decrement_submodule();
                self.increment_subsubmodule();
            }
            8 => {
                self.overworld_finish_trans_gfx();
                self.set_screen_brightness(0x0f);
                self.increment_core_update_disable_flag();
                self.decrement_submodule();
                self.increment_subsubmodule();
            }
            9 => {
                self.clear_overworld_aux_or_main_offset();
                self.palette_load_sprite_main();
                self.palette_load_sprite_environment_with_cycle_scope();
                self.palette_load_sp0l();
                self.palette_load_hud();
                self.palette_load_owbg_main();
                let sc = self.game_state.world.location.overworld_screen_index() as usize;
                self.overworld_load_palettes(
                    self.get_overworld_bg_palette(sc as u8),
                    self.overworld_config_table().sprite_palette(sc),
                );
                self.palette_set_ow_bg_color();
                self.overworld_set_fixed_col_and_scroll();
                self.load_new_sprite_gfx_set();
                self.set_fixed_color_blue(0x80);
                self.set_screen_brightness(0x0f);
                self.increment_core_update_disable_flag();
                self.increment_subsubmodule();
            }
            10 => {
                self.palette_filter_whirlpool_restore_red_green();
                if self.game_state.display.palette_filter.countdown() != 0 {
                    self.palette_filter_whirlpool_restore_red_green();
                }
            }
            11 => {
                self.graphics_incremental_vram_upload();
                self.palette_filter_whirlpool_restore_blue();
            }
            12 => {
                self.follower_link_state_mut().set_blink_countdown(144);
                self.reload_previously_loaded_sheets();
                self.set_hdma_enable_mask(0x80);
                let music = self
                    .overworld_config_table()
                    .music(self.game_state.world.location.overworld_screen_index() as usize);
                self.set_ambient_sound_effect(music >> 4);
                let music_control =
                    if self.game_state.inventory.save_progress.dark_world_state() != 0 {
                        9
                    } else {
                        2
                    };
                self.set_music_control(music_control);
                self.set_submodule(0);
                self.set_subsubmodule(0);
                self.set_overworld_map_state(0);
                self.clear_core_update_disable_flag();
            }
            _ => {}
        }
    }

    pub(super) fn complete_module09_load_overlays_case_tail(&mut self) {
        self.decrement_submodule();
        self.set_pending_nmi_subroutine(12);
        self.clear_cgram_update_flag();
        self.set_fixed_color_blue(0x80);
        self.set_screen_brightness(0x0f);
        self.increment_core_update_disable_flag();
        self.increment_subsubmodule();
    }

    /// ROM: `Spotlight_ConfigureTableAndControl`
    pub(in crate::zelda_rtl) fn spotlight_configure_table_and_control_without_caller_interruption(&mut self) {
        self.spotlight_configure_table_and_control();
    }

    pub(in crate::zelda_rtl) fn spotlight_configure_table_and_control(&mut self) {
        self.iris_spotlight_configure_table();
        self.deactivate_nmi_thread();
        self.clear_pending_polyhedral_update();
        if self.game_state.frame.submodule != 0 {
            return;
        }
        if self.game_state.frame.main_module == 6 {
            self.follower_link_state_mut()
                .restore_y_from_overworld_exit();
        }
        self.open_spotlight_next2();
    }

    /// ROM: `OpenSpotlight_Next2`
    pub(in crate::zelda_rtl) fn open_spotlight_next2(&mut self) {
        if self.game_state.frame.main_module != 9 {
            self.enable_force_blank();
            self.link_item_reset_from_overworld_things();
        }

        if self.game_state.frame.main_module == 9 {
            if self.game_state.world.location.dungeon_room() != 0x20 {
                let submodule = if self.game_state.player.follower_link.has_facing() {
                    0x0a
                } else {
                    0x0b
                };
                self.set_submodule(submodule);
            }
            self.set_overworld_transition_countdown(16);
            let big_rock = self
                .game_state
                .dungeon
                .object_tracking
                .big_rock_starting_address();
            if (self.ow_entrance_value() as u8 | big_rock as u8) != 0 && big_rock & 0xff00 != 0 {
                self.game_state.dungeon.doors
                    .set_door_open_counter_low(if big_rock & 0x8000 != 0 { 0x18 } else { 0 });
                self.game_state.dungeon.object_tracking
                    .set_big_rock_starting_address(big_rock & 0x7fff);
                self.game_state.dungeon.doors.set_door_animation_step_low(0);
                self.set_submodule(9);
                self.set_subsubmodule(0);
                self.set_sound_effect_2(21);
            }
        }

        self.set_bg12_window_selection(0);
        self.set_bg34_window_selection(0);
        self.set_object_color_window_selection(0);
        self.set_main_screen_window_layers(0);
        self.set_sub_screen_window_layers(0);
        self.follower_link_state_mut().clear_force_hold_sword_up();

        match self.game_state.world.location.overworld_screen_index() {
            3 | 5 | 7 => {
                self.set_fixed_color_red(0x26);
                self.set_fixed_color_green(0x4c);
                self.set_fixed_color_blue(0x8c);
            }
            0x43 | 0x45 | 0x47 => {
                self.set_fixed_color_red(0x26);
                self.set_fixed_color_green(0x4a);
                self.set_fixed_color_blue(0x87);
            }
            _ => {}
        }
    }

    /// ROM: `Module10_SpotlightOpen`
    pub(in crate::zelda_rtl) fn module10_spotlight_open(&mut self) {
        self.sprite_main();
        if self.game_state.frame.submodule == 0 {
            self.pacing.reset_spotlight_phase();
            self.module10_00_open_iris();
        } else if self.pacing.should_step_spotlight() {
            self.spotlight_configure_table_and_control();
        }
        self.link_oam_main();
    }

    /// ROM: `Module0F_SpotlightClose`
    pub(in crate::zelda_rtl) fn module0f_spotlight_close(&mut self) {
        self.sprite_main();
        let stepped = if self.game_state.frame.submodule == 0 {
            self.pacing.reset_spotlight_phase();
            self.dungeon_prep_exit_with_spotlight();
            true
        } else if self.pacing.should_step_spotlight() {
            self.spotlight_configure_table_and_control();
            true
        } else {
            false
        };
        if stepped {
            self.module0f_spotlight_close_link_and_oam();
        } else {
            self.link_oam_main();
        }
    }

    pub(in crate::zelda_rtl) fn module0f_spotlight_close_link_and_oam(&mut self) {
        if self.game_state.world.location.is_outdoors() {
            if self.game_state.world.location.overworld_screen_index() == 0x0f {
                self.follower_link_state_mut()
                    .set_water_ripple_or_grass_state(1);
            }
            self.follower_link_state_mut().set_speed_setting(6);
            self.link_handle_velocity();
            self.follower_link_state_mut().clear_movement_velocity();
        }

        let mut i = self.game_state.player.follower_link.facing_index();
        if self.game_state.world.location.is_outdoors() {
            i = if self.game_state.world.region.which_entrance() == 0x43 {
                1
            } else {
                0
            };
        }

        let dir = OVERWORLD_SCREEN_TRANSITION_DIRECTION_BITS[i];
        self.follower_link_state_mut()
            .set_direction_and_last_direction(dir);
        self.link_handle_moving_animation_full_long_entry();
        self.link_oam_main();
    }

    /// ROM: `Dungeon_PrepExitWithSpotlight`
    pub(in crate::zelda_rtl) fn dungeon_prep_exit_with_spotlight(&mut self) {
        self.deactivate_nmi_thread();
        self.clear_pending_polyhedral_update();

        if self.game_state.world.location.is_outdoors() {
            self.ancilla_terminate_waterfall_splashes();
            self.follower_link_state_mut()
                .store_overworld_exit_y_from_current();
        }

        let mut m = self
            .zelda_get_entrance_music_track(self.game_state.world.region.which_entrance() as i32);
        if m != 3 || {
            m = self.game_state.inventory.save_progress.progress_indicator();
            m >= 2
        } {
            if m != 0xf2 {
                m = 0xf1;
            } else if self.game_state.system_signals.current_music_control() == 12 {
                m = 7;
            }
            self.set_music_control(m);
        }

        self.clear_hud_floor_changed_timer();
        self.hud_floor_indicator();
        self.increment_hud_update_flag();
        self.iris_spotlight_close();
        self.increment_submodule();
    }

    pub(in crate::zelda_rtl) fn set_target_overworld_warp_to_pyramid(&mut self) {
        if self.game_state.frame.main_module != 21 {
            return;
        }
        self.load_overworld_from_dungeon();
        self.decompress_animated_overworld_tiles(0x5a);
        self.reset_ancilla_and_cutscene();
    }

    pub(in crate::zelda_rtl) fn reset_ancilla_and_cutscene(&mut self) {
        self.ancilla_terminate_select_interactives(0);
        self.follower_link_state_mut()
            .clear_sprite_damage_disable_timer();
        self.follower_link_state_mut().clear_button_b_frames();
        self.follower_link_state_mut().set_button_mask_b_y(0);
        self.follower_link_state_mut().clear_force_hold_sword_up();
        self.follower_link_state_mut().clear_immobilized();
    }

    /// ROM: `Overworld_ResetMosaic_alwaysIncrease`
    pub(in crate::zelda_rtl) fn overworld_reset_mosaic_always_increase(&mut self) {
        self.increment_mosaic_level_by(0x10);
        self.set_bg_mode(9);
        self.set_mosaic_copy_from_level_or(7);
    }

    /// ROM: `FluteMenu_LoadTransport`
    pub(in crate::zelda_rtl) fn flute_menu_load_transport(&mut self) {
        self.memorized_tile_mut().clear_count();
        let k = self.birdtravel_status() as usize;
        let bird_travel_index_x2 = self.birdtravel_status_word() << 1;
        self.set_birdtravel_status_word(bird_travel_index_x2);
        self.overworld_load_bird_travel_pos(k);
    }

    /// ROM: `Overworld_LoadBirdTravelPos`
    pub(in crate::zelda_rtl) fn overworld_load_bird_travel_pos(&mut self, k: usize) {
        self.overworld_load_bird_travel_pos_prefix(k);
        self.sprite_reset_all();
        self.sprite_reload_all_overworld();
        self.complete_bird_travel_position_after_sprite_reload();
    }

    /// ROM: `FluteMenu_LoadTransportThroughInitialSpriteDisable`
    pub(in crate::zelda_rtl) fn flute_menu_load_transport_through_initial_sprite_disable(&mut self) {
        self.memorized_tile_mut().clear_count();
        let k = self.birdtravel_status() as usize;
        let bird_travel_index_x2 = self.birdtravel_status_word() << 1;
        self.set_birdtravel_status_word(bird_travel_index_x2);
        self.overworld_load_bird_travel_pos_prefix(k);
        self.sprite_disable_all();
    }

    pub(in crate::zelda_rtl) fn complete_bird_travel_initial_reset_and_begin_reload(&mut self) {
        self.sprite_reset_all_no_disable();
        self.sprite_disable_all();
    }

    pub(in crate::zelda_rtl) fn complete_bird_travel_reload_reset_before_presence(&mut self) {
        self.sprite_reset_all_no_disable();
    }

    pub(in crate::zelda_rtl) fn complete_bird_travel_position_after_sprite_reload(&mut self) {
        self.follower_link_state_mut().clear_doorway_state();
        self.dungeon_reset_torch_background_and_player_inner();
    }

    /// ROM: `Overworld_LoadBirdTravelPosPrefix`
    pub(super) fn overworld_load_bird_travel_pos_prefix(&mut self, k: usize) {
        let screen_index = self
            .asset_raw(113)
            .expect("Overworld_LoadBirdTravelPos missing kBirdTravel_ScreenIndex asset")
            .to_vec();
        let map16_src = self
            .asset_raw(114)
            .expect("Overworld_LoadBirdTravelPos missing kBirdTravel_Map16LoadSrcOff asset")
            .to_vec();
        let scroll_x_table = self
            .asset_raw(115)
            .expect("Overworld_LoadBirdTravelPos missing kBirdTravel_ScrollX asset")
            .to_vec();
        let scroll_y_table = self
            .asset_raw(116)
            .expect("Overworld_LoadBirdTravelPos missing kBirdTravel_ScrollY asset")
            .to_vec();
        let link_x_table = self
            .asset_raw(117)
            .expect("Overworld_LoadBirdTravelPos missing kBirdTravel_LinkXCoord asset")
            .to_vec();
        let link_y_table = self
            .asset_raw(118)
            .expect("Overworld_LoadBirdTravelPos missing kBirdTravel_LinkYCoord asset")
            .to_vec();
        let camera_x_table = self
            .asset_raw(119)
            .expect("Overworld_LoadBirdTravelPos missing kBirdTravel_CameraXScroll asset")
            .to_vec();
        let camera_y_table = self
            .asset_raw(120)
            .expect("Overworld_LoadBirdTravelPos missing kBirdTravel_CameraYScroll asset")
            .to_vec();
        let scroll_up_seed_table = self
            .asset_raw(121)
            .expect("Overworld_LoadBirdTravelPos missing kBirdTravel_Unk1 asset")
            .to_vec();
        let scroll_left_seed_table = self
            .asset_raw(122)
            .expect("Overworld_LoadBirdTravelPos missing kBirdTravel_Unk3 asset")
            .to_vec();

        let scroll_y = read_word_from_slice(&scroll_y_table, k * 2);
        let scroll_x = read_word_from_slice(&scroll_x_table, k * 2);
        self.set_bg1_y(scroll_y);
        self.set_bg2_y(scroll_y);
        self.set_bg1_v_copy(scroll_y);
        self.set_bg2_v_copy(scroll_y);
        self.set_bg1_x(scroll_x);
        self.set_bg2_x(scroll_x);
        self.set_bg1_h_copy(scroll_x);
        self.set_bg2_h_copy(scroll_x);

        let link_y = read_word_from_slice(&link_y_table, k * 2);
        let link_x = read_word_from_slice(&link_x_table, k * 2);
        self.follower_link_state_mut().set_y(link_y);
        self.follower_link_state_mut().set_x(link_x);

        let scroll_up_seed = scroll_up_seed_table[k] as i8 as i16 as u16;
        let scroll_left_seed = scroll_left_seed_table[k] as i8 as i16 as u16;
        self.set_overworld_scroll_up_counter(scroll_up_seed);
        self.set_overworld_scroll_left_counter(scroll_left_seed);
        self.set_overworld_scroll_down_counter(scroll_up_seed.wrapping_neg());
        self.set_overworld_scroll_right_counter(scroll_left_seed.wrapping_neg());

        let screen = read_word_from_slice(&screen_index, k * 2);
        self.set_overworld_area_index_word(screen);
        self.set_overworld_screen_word(screen);

        let src = read_word_from_slice(&map16_src, k * 2);
        self.set_overworld_map16_src_off(src);
        self.set_overworld_map16_y_unit((src.wrapping_sub(0x400) & 0x0f80) >> 7);
        self.set_overworld_map16_dst_off((src.wrapping_sub(0x10) & 0x003e) >> 1);

        let camera_y = read_word_from_slice(&camera_y_table, k * 2);
        self.set_camera_y_coord_scroll_low(camera_y);
        self.set_camera_y_coord_scroll_hi(camera_y.wrapping_sub(2));
        let camera_x = read_word_from_slice(&camera_x_table, k * 2);
        self.set_camera_x_coord_scroll_low(camera_x);
        self.set_camera_x_coord_scroll_hi(camera_x.wrapping_sub(2));

        self.set_ow_entrance_value(0);
        self.game_state.dungeon.object_tracking
            .set_big_rock_starting_address(0);
        self.overworld_load_new_screen_properties();
    }

    /// ROM: `FluteMenu_LoadSelectedScreenPalettes`
    pub(in crate::zelda_rtl) fn flute_menu_load_selected_screen_palettes(&mut self) {
        self.overworld_load_screens_palette_set();
        let sc = self.game_state.world.location.overworld_screen_index() as usize;
        let bg = self.get_overworld_bg_palette(sc as u8);
        let spr = self.overworld_config_table().sprite_palette(sc);
        self.overworld_load_palettes(bg, spr);
        self.palette_set_ow_bg_color();
        self.overworld_load_palettes_inner();
    }

    pub(in crate::zelda_rtl) fn find_partner_whirlpool_exit(&mut self) {
        if let Some(index) = self.partner_whirlpool_exit_index() {
            self.memorized_tile_mut().clear_count();
            self.overworld_load_bird_travel_pos(index + 9);
        }
    }

    pub(super) fn partner_whirlpool_exit_index(&self) -> Option<usize> {
        let screen = u16::from(self.game_state.world.location.overworld_screen_index());
        let whirlpool_areas = self
            .asset_raw(123)
            .expect("find_partner_whirlpool_exit missing kWhirlpoolAreas asset")
            .to_vec();
        let count = whirlpool_areas.len() / 2;
        (0..count)
            .rev()
            .find(|&index| read_word_from_slice(&whirlpool_areas, index * 2) == screen)
    }

    /// Enter the interruptible second sprite reload inside the whirlpool's
    /// concrete `Overworld_LoadBirdTravelPos` caller. Its preceding
    /// `Sprite_ResetAll` has already produced the reset generation visible on
    /// ROM: `Overworld_LoadNewScreenProperties`
    pub(in crate::zelda_rtl) fn overworld_load_new_screen_properties(&mut self) {
        self.overworld_load_new_screen_properties_from(false);
    }

    pub(super) fn overworld_load_new_screen_properties_from(&mut self, _priced_exit: bool) {


        self.tile_detect_position_mut()
            .set_location_calc_mask(!7u16);
        self.overworld_load_gfx_and_screen_size();

        self.set_overworld_right_bottom_bound_low(0xe4);
        self.clear_overworld_big_area_high();
        let big = self.overworld_is_big_area();

        let area = (self.game_state.world.location.overworld_screen_index() & 0x3f) as usize;

        self.overworld_set_camera_boundaries(if big { 1 } else { 0 }, area as i32);

        self.follower_link_state_mut().set_quadrants(0, 2);
        self.set_fullsize_overworld_quadrants();
        self.follower_link_state_mut().disable_oam_offsets();
        {
            self.follower_link_state_mut().reset_direction_masks();
            self.follower_link_state_mut().set_z_low(0xff);
            self.follower_link_state_mut().set_actual_z_velocity(0xff);
        }
    }

    pub(in crate::zelda_rtl) fn load_cached_entrance_properties(&mut self) {


        self.restore_exit_area_index();
        self.restore_exit_layer_masks();

        self.restore_exit_bg2_scroll_to_all_layers();

        self.follower_link_state_mut()
            .restore_position_from_overworld_exit();
        if self.game_state.world.location.dungeon_room() < 0x0124 {

            let link_y = self.game_state.player.follower_link.y().wrapping_sub(0x10);
            self.follower_link_state_mut().set_y(link_y);
        }

        self.follower_link_state_mut().set_facing(2);
        if self.game_state.world.region.ow_entrance_value() == 0xffff {

            let link_y = self.game_state.player.follower_link.y().wrapping_add(0x20);
            self.follower_link_state_mut().set_y(link_y);
            self.follower_link_state_mut().set_facing(0);
        }


        let overworld_screen = self.exit_screen_index();
        self.set_overworld_screen_word(overworld_screen);
        self.set_overworld_map16_src_off(self.overworld_exit_map16_src_off());
        let src = self.overworld_map16_src_off();
        self.set_overworld_map16_y_unit((src.wrapping_sub(0x400) & 0x0f80) >> 7);
        self.set_overworld_map16_dst_off((src.wrapping_sub(0x10) & 0x003e) >> 1);

        self.restore_exit_camera_scroll();

        let exit_room_bounds = {
            let bounds = &self.game_state.world.camera_boundaries;
            (
                bounds.exit_room_bound_y_start(),
                bounds.exit_room_bound_y_end(),
                bounds.exit_room_bound_x_start(),
                bounds.exit_room_bound_x_end(),
            )
        };
        self.room_bounds_mut().set_packed_bounds(
            exit_room_bounds.0,
            exit_room_bounds.1,
            exit_room_bounds.2,
            exit_room_bounds.3,
        );
        self.restore_exit_scroll_targets();
        self.restore_exit_scroll_counters();
        let backup = &self.game_state.dungeon.entrance_backup;
        let (overworld, main, aux, sprite_graphics) = (
            backup.exit_tile_theme(0),
            backup.exit_tile_theme(1),
            backup.exit_tile_theme(2),
            backup.exit_tile_theme(3),
        );
        self.game_state.world.palette_theme
            .restore_exit_tile_themes(overworld, main, aux);
        self.sprite_system_mut()
            .restore_exit_graphics_index(sprite_graphics);
    }

    pub(in crate::zelda_rtl) fn load_overworld_from_special_overworld(&mut self) {
        self.memorized_tile_mut().clear_count();
        self.restore_spexit_area_index();
        self.restore_spexit_layer_masks();

        self.restore_special_exit_bg2_scroll_to_all_layers();

        self.special_exit_position_mut().restore_player_position();
        let overworld_screen = self.special_exit_screen_index();
        self.set_overworld_screen_word(overworld_screen);
        self.set_overworld_map16_src_off(self.overworld_spexit_map16_src_off());
        let src = self.overworld_map16_src_off();
        self.set_overworld_map16_y_unit((src.wrapping_sub(0x400) & 0x0f80) >> 7);
        self.set_overworld_map16_dst_off((src.wrapping_sub(0x10) & 0x003e) >> 1);

        self.restore_special_exit_camera_scroll();

        let special_exit_room_bounds = {
            let bounds = &self.game_state.world.camera_boundaries;
            (
                bounds.spexit_room_bound_y_start(),
                bounds.spexit_room_bound_y_end(),
                bounds.spexit_room_bound_x_start(),
                bounds.spexit_room_bound_x_end(),
            )
        };
        self.room_bounds_mut().set_packed_bounds(
            special_exit_room_bounds.0,
            special_exit_room_bounds.1,
            special_exit_room_bounds.2,
            special_exit_room_bounds.3,
        );
        self.restore_spexit_scroll_targets();
        self.restore_spexit_scroll_counters();
        self.game_state.world.palette_theme
            .restore_special_exit_tile_themes();
        self.sprite_system_mut()
            .restore_special_exit_graphics_index();

        let sc = self.game_state.world.location.overworld_screen_index() as usize;
        self.overworld_load_palettes(
            self.get_overworld_bg_palette(sc as u8),
            self.overworld_config_table().sprite_palette(sc),
        );
        self.palette_special_ow();
        self.follower_link_state_mut().set_quadrants(0, 2);
        self.set_fullsize_overworld_quadrants();
        self.follower_link_state_mut().disable_oam_offsets();
        {
            self.follower_link_state_mut().reset_direction_masks();
            self.follower_link_state_mut().set_z_low(0xff);
            self.follower_link_state_mut().set_actual_z_velocity(0xff);
        }
        self.link_reset_swimming_state();
        self.overworld_load_gfx_and_screen_size();
        self.set_overworld_right_bottom_bound_low(228);
        self.clear_overworld_big_area_high();
    }

    /// ROM: `Overworld_LoadGFXAndScreenSize`
    pub(in crate::zelda_rtl) fn overworld_load_gfx_and_screen_size(&mut self) {
        let i = self.game_state.world.location.overworld_screen_index() as usize;
        self.reset_incremental_vram_upload_counter();
        let graphics_index = self.overworld_config_table().sprite_graphics(i);
        self.sprite_system_mut().set_graphics_index(graphics_index);
        let aux_tile_theme_index = self.asset_u8(108, i);
        self.game_state.world.palette_theme
            .set_aux_tile_theme_index(aux_tile_theme_index);
        self.backup_overworld_big_area_low();

        let small = self.asset_u8(107, i & 0x3f) != 0;
        self.set_overworld_big_area_low(if small { 0 } else { 0x20 });
        self.set_overworld_right_bottom_bound_high(if small { 1 } else { 3 });
        let is_dark_world_screen =
            self.game_state.world.location.overworld_screen_index() & 0x40 != 0;
        let main_tile_theme_index = if is_dark_world_screen { 0x21 } else { 0x20 };
        self.game_state.world.palette_theme
            .set_main_tile_theme_index(main_tile_theme_index);
        let packs = 6 + if is_dark_world_screen { 8 } else { 0 };
        self.game_state.world.palette_theme
            .set_misc_sprites_graphics_index(VARIOUS_PACKS_OVERWORLD[packs]);

        let j = (self.game_state.world.location.overworld_screen_index() & 0xbf) as usize;
        self.set_overworld_offset_base_y(overworld_offset_base_y_c_index(j));
        self.set_overworld_offset_base_x(overworld_offset_base_x_c_index(j) >> 3);
        let mask = if self.overworld_is_big_area() {
            0x03f0
        } else {
            0x01f0
        };
        self.set_overworld_offset_mask_y(mask);
        self.set_overworld_offset_mask_x(mask >> 3);
    }

    /// ROM: `Overworld_SetCameraBoundaries`
    pub(in crate::zelda_rtl) fn overworld_set_camera_boundaries(&mut self, big: i32, area: i32) {
        assert!(
            (0..64).contains(&area),
            "Overworld_SetCameraBoundaries area out of range: {area}"
        );
        assert!(
            (0..=1).contains(&big),
            "Overworld_SetCameraBoundaries big out of range: {big}"
        );
        let area = area as usize;
        let big = big as usize;
        let ystart = OVERWORLD_AREA_BASE_Y[area];
        let xstart = OVERWORLD_AREA_BASE_X[area];
        self.room_bounds_mut().set_packed_bounds(
            ystart,
            ystart.wrapping_add(OVERWORLD_AREA_HEIGHTS_BY_SIZE[big]),
            xstart,
            xstart.wrapping_add(OVERWORLD_AREA_WIDTHS_BY_SIZE[big]),
        );
        let up_down = OVERWORLD_VERTICAL_SCROLL_TARGETS[area];
        self.set_up_down_scroll_target(up_down);
        self.set_up_down_scroll_target_end(
            up_down.wrapping_add(OVERWORLD_VERTICAL_SCROLL_SPANS_BY_SIZE[big]),
        );
        let left_right = OVERWORLD_HORIZONTAL_SCROLL_TARGETS[area];
        self.set_left_right_scroll_target(left_right);
        self.set_left_right_scroll_target_end(
            left_right.wrapping_add(OVERWORLD_HORIZONTAL_SCROLL_SPANS_BY_SIZE[big]),
        );
    }
}
