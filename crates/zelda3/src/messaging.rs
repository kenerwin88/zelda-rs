// Methods ported from zelda3/src/messaging.c and included inside ZeldaState.

use super::*;
use crate::types::{sign16, Pair16U, Point16U};

mod messaging_shared;
use messaging_shared::*;

impl ZeldaState {
    /// ROM: `Module0E_Interface`
    pub(super) fn module0e_interface(&mut self) {
        let submodule = self.game_state.frame.submodule;
        let skip_run = if self.game_state.world.location.is_indoors() {
            if submodule == 3 {
                self.overworld_map_state() != 0 && self.overworld_map_state() != 7
            } else {
                self.dungeon_push_block_handler();
                false
            }
        } else {
            (submodule == 7 || submodule == 10) && self.overworld_map_state() != 0
        };

        if !skip_run {
            self.sprite_main();
            let outdoors = self.game_state.world.location.is_outdoors();
            self.link_oam_main();
            if outdoors {
                self.overworld_overlay_handle_rain();
            }
            self.hud_refill_logic();
            if self.game_state.frame.submodule != 2 {
                self.orient_lamp_light_cone();
            }
        }

        self.replay_trace_ram_watch("module0e-before-run-interface");
        self.RunInterface();
        self.replay_trace_ram_watch("module0e-after-run-interface");
        self.complete_module0e_interface_after_run();
    }

    pub(super) fn complete_module0e_interface_after_run(&mut self) {
        let scroll = &self.game_state.display.ppu_scroll_copy;
        let bg2_h = scroll.bg2_h_copy2();
        let bg2_v = scroll.bg2_v_copy2();
        let bg1_h = scroll.bg1_h_copy2();
        let bg1_v = scroll.bg1_v_copy2();
        let x_off = self.game_state.world.scroll.bg1_x_offset();
        let y_off = self.game_state.world.scroll.bg1_y_offset();
        self.set_bg2_h_copy(bg2_h.wrapping_add(x_off));
        self.set_bg2_v_copy(bg2_v.wrapping_add(y_off));
        self.set_bg1_h_copy(bg1_h.wrapping_add(x_off));
        self.set_bg1_v_copy(bg1_v.wrapping_add(y_off));
        self.replay_trace_ram_watch("module0e-after-scroll-copy");
    }

    /// ROM: `Module_Messaging_0`
    pub(super) fn module_messaging_0(&mut self) {
        // C Module_Messaging_0 is an assert(0) dispatch slot.
        panic!("Module_Messaging_0 hit unsupported C assert(0) path");
    }

    pub(super) fn RunInterface(&mut self) {
        match self.game_state.frame.submodule {
            0 => self.module_messaging_0(),
            1 => self.hud_module_run(),
            2 => self.RenderText(),
            3 => self.module0e_03_dungeon_map(),
            4 => self.module0e_04_red_potion(),
            5 => self.module0e_05_desert_prayer(),
            6 => self.module_messaging_6(),
            7 => self.messaging_overworld_map(),
            8 => self.module0e_08_green_potion(),
            9 => self.module0e_09_blue_potion(),
            10 => self.module0e_0a_flute_menu(),
            11 => self.module0e_0b_save_menu(),
            // Master Sword item receipt sets submodule 43. C dispatches through
            // the 12-entry messaging table without bounds checks, landing on
            // kModule_BossVictory[3] in the adjacent static table.
            43 => self.dungeon_close_victory_spin(),
            // C indexes kMessagingSubmodules directly; this is the Rust
            // bounds guard for the same dispatch table.
            submodule => panic!("RunInterface invalid submodule {submodule}"),
        }
    }

    /// ROM: `Module_Messaging_6`
    pub(super) fn module_messaging_6(&mut self) {
        // C Module_Messaging_6 is an assert(0) dispatch slot.
        panic!("Module_Messaging_6 hit unsupported C assert(0) path");
    }

    pub(super) fn GetDungmapFloorLayout(&self) -> Vec<u8> {
        let idx = (self.game_state.inventory.save_progress.palace_index_x2() >> 1) as usize;
        self.asset_memblk(97, idx)
            .map(|blk| blk.ptr.to_vec())
            .unwrap_or_default()
    }

    pub(super) fn GetOtherDungmapInfo(&self, count: usize) -> u8 {
        let idx = (self.game_state.inventory.save_progress.palace_index_x2() >> 1) as usize;
        self.asset_memblk(98, idx)
            .and_then(|blk| blk.ptr.get(count).copied())
            .unwrap_or(0)
    }

    /// ROM: `Module0E_05_DesertPrayer`
    pub(super) fn module0e_05_desert_prayer(&mut self) {
        match self.game_state.frame.subsubmodule {
            0 => self.reset_transition_props_and_advance_reset_interface(),
            1 => self.apply_palette_filter_bounce(),
            2 => {
                self.desert_prayer_initialize_iris_hdma();
                let countdown = self.game_state.display.mosaic_target_level.wrapping_sub(1);
                self.set_countdown(countdown);
                self.clear_mosaic_target_level();
                self.set_darkening_or_lightening_screen(2);
            }
            3 => {
                self.apply_palette_filter_bounce();
                self.desert_prayer_build_complete_iris_hdma_table();
            }
            4 => {
                self.desert_prayer_build_complete_iris_hdma_table();
            }
            _ => {}
        }
    }

    /// ROM: `Module0E_04_RedPotion`
    pub(super) fn module0e_04_red_potion(&mut self) {
        if self.hud_refill_health() {
            self.finish_potion_refill();
        }
    }

    /// ROM: `Module0E_08_GreenPotion`
    pub(super) fn module0e_08_green_potion(&mut self) {
        if self.hud_refill_magic_power() {
            self.finish_potion_refill();
        }
    }

    /// ROM: `Module0E_09_BluePotion`
    pub(super) fn module0e_09_blue_potion(&mut self) {
        if self.hud_refill_health() {
            self.set_submodule(8);
        }
        if self.hud_refill_magic_power() {
            self.set_submodule(4);
        }
    }

    fn finish_potion_refill(&mut self) {
        self.follower_link_state_mut()
            .clear_button_mask_b_y_bits(0x40);
        self.increment_hud_update_flag();
        self.set_submodule(0);
        let saved_module = self.game_state.frame.saved_module_for_menu;
        self.set_main_module(saved_module);
    }

    /// ROM: `Module0E_0B_SaveMenu`
    pub(super) fn module0e_0b_save_menu(&mut self) {
        if self.game_state.world.location.is_outdoors() {
            self.overworld_dw_death_mountain_palette_animation();
        }
        self.RenderText();
        self.clear_hud_update_flag();
        self.clear_core_update_disable_flag();
        if self.game_state.frame.subsubmodule < 3 {
            self.increment_subsubmodule();
        } else {
            self.clear_bg_vram_load_mode();
        }
        if self.game_state.frame.submodule == 0 {
            self.set_subsubmodule(0);
            self.set_bg_vram_load_mode(1);
            if self.multiselect_choice().value() != 0 {
                self.set_ambient_sound_effect(15);
                self.set_main_module(23);
                self.set_submodule(1);
                self.game_state.dungeon.object_tracking
                    .clear_changeable_object_index(0);
                self.game_state.dungeon.object_tracking
                    .clear_changeable_object_index(1);
            } else {
                self.game_state.messaging.multiselect_choice.restore_backup();
            }
        }
    }

    /// ROM: `Module1B_SpawnSelect`
    pub(super) fn module1b_spawn_select(&mut self) {
        self.RenderText();
        if self.game_state.frame.submodule != 0 {
            return;
        }
        self.clear_bg_vram_load_mode();
        self.EnableForceBlank();
        self.erase_tile_maps_normal();
        let bak = self
            .game_state
            .inventory
            .save_progress
            .which_starting_point();
        let choice = self.multiselect_choice().value();
        self.game_state.inventory.save_progress
            .set_which_starting_point(LOCATION_MENU_START_POSITIONS[choice as usize]);
        self.set_subsubmodule(0);
        self.load_dungeon_room_rebuild_hud();
        self.game_state.inventory.save_progress.set_which_starting_point(bak);
    }

    pub(super) fn CleanUpAndPrepDesertPrayerHDMA(&mut self) {
        self.hdma_setup(0, 0x02c80c, 0x41, 0, 0x26, 0);
        let main_layers = self.game_state.display.main_screen_layers;
        let sub_layers = self.game_state.display.sub_screen_layers;
        self.set_window_layer_masks(0x33, 3, 0x33, main_layers, sub_layers);
        self.set_hdma_enable_mask(0x80);
        self.clear_spotlight_hdma_table_dynamic(240);
        // $02:C7E5 clears its table at $1B00-$1CDF in place, dialogue state
        // at $1CD0 included. The port keeps the live table elsewhere, so clear
        // those bytes and reload the messaging owners from them.
        let messaging = &self.game_state.messaging;
        messaging.write_to_ram(&mut self.ram[..]);
        self.ram[crate::game_state::constants::SAVELOAD_HDMA_TABLE..][..0x1e0].fill(0);
        self.game_state.messaging = crate::game_state::MessagingState::load_from_ram(&self.ram);
    }

    /// ROM: `DesertPrayer_InitializeIrisHDMA`
    pub(super) fn desert_prayer_initialize_iris_hdma(&mut self) {
        self.CleanUpAndPrepDesertPrayerHDMA();
        self.set_spotlight_window_radius_byte(0x26);
        self.set_spotlight_window_state_byte(0);
        self.desert_prayer_build_complete_iris_hdma_table();
        self.increment_subsubmodule();
    }

    /// ROM: `DesertPrayer_BuildIrisHDMATable`
    pub(super) fn desert_prayer_build_complete_iris_hdma_table(&mut self) {
        let r14 = self
            .game_state
            .player
            .follower_link
            .y()
            .wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_v_copy2())
            .wrapping_add(12);
        let radius = self.game_state.display.spotlight_hdma.window_radius_byte();
        let mut spotlight_y_lower = r14.wrapping_sub(u16::from(radius));
        self.set_spotlight_y_lower(spotlight_y_lower);
        let mut r4 = if sign16(spotlight_y_lower) {
            spotlight_y_lower
        } else {
            0
        };
        let spotlight_y_upper = spotlight_y_lower.wrapping_add(u16::from(radius) * 2);
        self.set_spotlight_y_upper(spotlight_y_upper);
        let spotlight_x_center = self
            .game_state
            .player
            .follower_link
            .x()
            .wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_h_copy2())
            .wrapping_add(8);
        self.set_spotlight_window_x_center(spotlight_x_center);
        self.set_spotlight_window_y_buffer_byte(1);

        loop {
            let mut r0 = 0x0100u16;
            let mut r2 = 0x0100u16;
            let in_window =
                sign16(spotlight_y_lower) || (r4 >= spotlight_y_lower && r4 < spotlight_y_upper);
            let radius = self.game_state.display.spotlight_hdma.window_radius_byte();
            let y_buffer = self
                .game_state
                .display
                .spotlight_hdma
                .window_y_buffer_byte();
            let k = if !in_window {
                r4.wrapping_sub(1)
            } else if radius < y_buffer {
                self.set_spotlight_window_y_buffer_byte(1);
                spotlight_y_lower = 0;
                self.set_spotlight_y_lower(0);
                r4 = spotlight_y_upper;
                if r4 >= 225 {
                    break;
                }
                r4.wrapping_sub(1)
            } else {
                let pair = self.desert_hdma_calculate_iris_shape_line();
                if pair.a == 0 {
                    spotlight_y_lower = 0;
                    self.set_spotlight_y_lower(0);
                } else {
                    r2 = spotlight_x_center.wrapping_add(pair.b);
                    r0 = spotlight_x_center.wrapping_sub(pair.b);
                }
                r14.wrapping_sub(u16::from(
                    self.game_state
                        .display
                        .spotlight_hdma
                        .window_y_buffer_byte(),
                ))
                .wrapping_sub(1)
            };

            let t6 = if r0 < 256 {
                r0 as u8
            } else if r0 < 512 {
                255
            } else {
                0
            };
            let t7 = if r2 < 256 { r2 as u8 } else { 255 };
            let r6 = (u16::from(t7) << 8) | u16::from(t6);
            if k < 240 {
                self.set_spotlight_hdma_table_dynamic_entry(
                    k as usize,
                    if r6 == 0xffff { 0x00ff } else { r6 },
                );
            }

            let mirror = sign16(spotlight_y_lower)
                || (r4 >= spotlight_y_lower && r4 < spotlight_y_upper);
            if mirror {
                let k = u16::from(
                    self.game_state
                        .display
                        .spotlight_hdma
                        .window_y_buffer_byte(),
                )
                .wrapping_sub(2)
                .wrapping_add(r14);
                if k < 240 {
                    self.set_spotlight_hdma_table_dynamic_entry(
                        k as usize,
                        if r6 == 0xffff { 0x00ff } else { r6 },
                    );
                }
                self.increment_spotlight_window_y_buffer_byte();
            }

            r4 = r4.wrapping_add(1);
            if !sign16(r4) && r4 >= 225 {
                break;
            }
        }

        if self.game_state.frame.subsubmodule != 4 {
            return;
        }
        if self.game_state.display.spotlight_hdma.window_state_byte() != 1
            && (self.game_state.player.follower_link.filtered_joypad_h()
                | self.game_state.player.follower_link.filtered_joypad_l())
                & 0xc0
                != 0
        {
            self.set_spotlight_window_state_byte(1);
            self.shr_spotlight_window_radius_byte(1);
        }
        if self.game_state.display.spotlight_hdma.window_state_byte() != 0 {
            self.add_spotlight_window_radius_byte(8);
            if self.game_state.display.spotlight_hdma.window_radius_byte() >= 0xc0 {
                self.messaging_state_mut()
                    .xor_message_or_sprite_state_cache(1);
                self.set_music_control(0xf3);
                self.set_ambient_sound_effect(0);
                self.clear_modal_pause_flag();
                self.follower_link_state_mut().set_y_button_action_step(0);
                self.follower_link_state_mut().set_button_mask_b_y(0);
                self.follower_link_state_mut().clear_state_bits();
                self.follower_link_state_mut().clear_direction_lock_bits(1);
                self.set_subsubmodule(0);
                self.set_submodule(0);
                let saved_module = self.game_state.frame.saved_module_for_menu;
                self.set_main_module(saved_module);
                self.clear_window_layer_masks();
                self.iris_spotlight_reset_table();
                return;
            }
        }
        if (self
            .follower_link_state_mut()
            .decrement_spin_attack_delay_timer() as i8)
            .is_negative()
        {
            let i = self
                .game_state
                .player
                .follower_link
                .y_button_action_step()
                .wrapping_add(1);
            if i != 4 {
                self.follower_link_state_mut().set_y_button_action_step(i);
            }
            self.follower_link_state_mut()
                .set_spin_attack_delay_timer(PRAYING_SCENE_DELAYS[i as usize]);
        }
    }

    /// ROM: `DesertHDMA_CalculateIrisShapeLine`
    pub(super) fn desert_hdma_calculate_iris_shape_line(&self) -> Pair16U {
        let y_buffer = self
            .game_state
            .display
            .spotlight_hdma
            .window_y_buffer_byte();
        let radius = self
            .game_state
            .display
            .spotlight_hdma
            .window_radius_byte()
            .max(1);
        let t = (self.snes_divide(u16::from(y_buffer) << 8, radius) >> 1) as usize;
        let r6 = if self.game_state.display.spotlight_hdma.window_state_byte() != 0 {
            PRAYING_IRIS_OPEN_RADIUS_LOOKUP[t.min(128)]
        } else {
            PRAYING_IRIS_CLOSED_RADIUS_LOOKUP[t.min(128)]
        };
        let mut r8 = (u16::from(r6) * u16::from(radius)) >> 8;
        if self.game_state.display.spotlight_hdma.window_state_byte() != 0 {
            r8 <<= 1;
        }
        Pair16U {
            a: u16::from(r6),
            b: r8,
        }
    }

    /// ROM: `OverworldMap_SetupHdma`
    pub(super) fn overworld_map_setup_hdma(&mut self) {
        let addr = PRAYING_IRIS_HDMA_SOURCE_ADDRS[self.overworld_map_flags() as usize];
        self.hdma_setup(addr, addr, 0x42, 0x1b, 0x1e, 10);
    }

    pub(super) fn SaveGameFile(&mut self) {
        let offs = self.selected_save_slot_offset();
        let image = self.wram_image().into_owned();
        let save = crate::game_state::save_format::LiveSave::from_wram(&image);
        save.copy_to_sram(&mut self.sram, offs);
        let sum = save.sum_words(0..0x4fe / 2, 0);
        let checksum = crate::game_state::save_format::LiveSave::checksum(sum);
        self.game_state.inventory.save_progress.set_dungeon_info_checksum(checksum);
        crate::game_state::save_format::write_sram_checksum(&mut self.sram, offs, checksum);
        self.zelda_write_sram();
    }

    /// ROM: `Animate_GAMEOVER_Letters`
    pub(super) fn animate_gameover_letters(&mut self) {
        match self.ancilla_slot_view(0).ancilla_type() {
            0 => self.increment_submodule(),
            1 => self.game_over_text_sweep_left(),
            2 => self.game_over_text_unfurl_right(),
            3 => self.game_over_text_draw(),
            _ => {}
        }
    }

    /// ROM: `GameOverText_SweepLeft`
    pub(super) fn game_over_text_sweep_left(&mut self) {
        let mut k = self.game_state.minigame.flag_boomerang_in_place() as usize;
        self.sprite_system_mut().set_cur_object_index(k as u8);
        self.ancilla_slot_view_mut(k).set_x_velocity(0x80);
        self.ancilla_move_x(k);
        if self.ancilla_get_x(k) < u16::from(GAME_OVER_SWEEP_LEFT_X_TARGETS[k]) {
            self.ancilla_slot_view_mut(k)
                .set_x_low(GAME_OVER_SWEEP_LEFT_X_TARGETS[k]);
            k += 1;
            self.game_state.minigame
                .set_flag_boomerang_in_place(k as u8);
            if k == 8 {
                self.game_state.minigame.set_flag_boomerang_in_place(7);
                self.ancilla_slot_view_mut(0).increment_ancilla_type();
                self.messaging_state_mut().clear_game_over_letter_cursor();
                self.set_sound_effect_2(38);
                self.game_over_text_draw();
                return;
            }
        }
        if k == 7 {
            let mut j = 6i32;
            let x = self.ancilla_slot_view(k).x_low();
            while j != i32::from(self.game_state.messaging.runtime.game_over_letter_cursor()) {
                self.ancilla_slot_view_mut(j as usize).set_x_low(x);
                j -= 1;
            }
            let hookshot = self.game_state.messaging.runtime.game_over_letter_cursor() as usize;
            if self.ancilla_get_x(k) < u16::from(GAME_OVER_SWEEP_LEFT_X_TARGETS[hookshot]) {
                self.messaging_state_mut()
                    .decrement_game_over_letter_cursor();
            }
        }
        self.game_over_text_draw();
    }

    /// ROM: `GameOverText_UnfurlRight`
    pub(super) fn game_over_text_unfurl_right(&mut self) {
        let mut k = self.game_state.minigame.flag_boomerang_in_place() as usize;
        self.sprite_system_mut().set_cur_object_index(k as u8);
        self.ancilla_slot_view_mut(k).set_x_velocity(0x60);
        self.ancilla_move_x(k);
        let j = self.game_state.messaging.runtime.game_over_letter_cursor() as usize;
        if self.ancilla_slot_view(k).x() >= u16::from(GAME_OVER_UNFURL_RIGHT_X_TARGETS[j]) {
            self.ancilla_slot_view_mut(j)
                .set_x_low(GAME_OVER_UNFURL_RIGHT_X_TARGETS[j]);
            self.messaging_state_mut()
                .increment_game_over_letter_cursor();
            if self.game_state.messaging.runtime.game_over_letter_cursor() == 8 {
                self.increment_submodule();
                self.ancilla_slot_view_mut(0).increment_ancilla_type();
                self.game_over_text_draw();
                return;
            }
        }
        let end =
            i32::from(self.game_state.messaging.runtime.game_over_letter_cursor()).wrapping_sub(1);
        k = self.game_state.minigame.flag_boomerang_in_place() as usize;
        let mut j = k as i32;
        let x = self.ancilla_slot_view(k).x_low();
        loop {
            self.ancilla_slot_view_mut(j as usize).set_x_low(x);
            j -= 1;
            if j == end {
                break;
            }
        }
        self.game_over_text_draw();
    }

    /// ROM: `Module12_GameOver`
    pub(super) fn module12_game_over(&mut self) {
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
    pub(super) fn game_over_advance_immediately(&mut self) {
        self.increment_submodule();
        self.death_func1();
    }

    /// ROM: `Death_Func1`
    pub(super) fn death_func1(&mut self) {
        let current_music = self.game_state.system_signals.current_music_control();
        let ambient_sound = self.game_state.system_signals.last_ambient_sound_effect();
        self.set_death_backup_current_music(current_music);
        self.set_death_backup_ambient_sound(ambient_sound);
        self.set_music_control(0xf1);
        self.set_ambient_sound_effect(5);
        self.set_overworld_map_state(5);
        self.follower_link_state_mut().clear_conveyor_belt_state();
        self.tile_detect_position_mut().set_layer_collision_flags(0);
        self.follower_link_state_mut().clear_cape_mode();
        let palette_filter_countdown = self.game_state.display.palette_filter.countdown_word();
        let darkening_or_lightening_screen = self
            .game_state
            .display
            .palette_filter
            .darkening_or_lightening_screen_word();
        self.set_mapbak_bg1_x_offset(palette_filter_countdown);
        self.set_mapbak_bg1_y_offset(darkening_or_lightening_screen);
        let palette = self
            .game_state
            .display
            .palette_buffer
            .aux_visible_slice()
            .to_vec();
        self.backup_overworld_palette_from_tagged(
            &palette[..palette.len().min(256)],
            crate::game_state::PaletteSliceSource::MirrorBank(zelda3_palette::Bank::Aux),
        );
        self.clear_aux_visible_subpalettes();
        self.set_countdown_word(0);
        self.set_darkening_or_lightening_screen_word(0);
        self.set_bg1_x_offset(0);
        self.set_bg1_y_offset(0);
        let cgwsel = self
            .game_state
            .display
            .palette_filter
            .color_window_and_math_word();
        self.set_mapbak_cgwsel_word(cgwsel);
        self.messaging_state_mut().set_menu_animation_timer(32);
        self.clear_floor_changed_timer_low();
        self.hud_floor_indicator();
        self.increment_hud_update_flag();
        self.set_ambient_sound_effect(5);
        self.increment_submodule();
    }

    /// ROM: `GameOver_DelayBeforeIris`
    pub(super) fn game_over_delay_before_iris(&mut self) {
        self.messaging_state_mut().decrement_menu_animation_timer();
        if self.game_state.messaging.runtime.menu_animation_timer() != 0 {
            return;
        }
        self.death_initialize_game_over_letters();
        self.iris_spotlight_close();
        self.set_object_color_window_selection(0x30);
        self.set_bg34_window_selection(0);
        self.increment_submodule();
    }

    /// ROM: `GameOver_IrisWipe`
    pub(super) fn game_over_iris_wipe(&mut self) {
        self.palette_filter_restore_bg_substractive_strict();
        self.copy_color(
            (zelda3_palette::Bank::Main, 32),
            (zelda3_palette::Bank::Main, 0),
        );
        let bak = self.game_state.frame.main_module;
        self.iris_spotlight_configure_table();
        self.set_main_module(bak);
        if self.game_state.frame.submodule != 0 {
            return;
        }
        let bases = [0x20usize, 0x30, 0x40, 0x50, 0x60, 0x70];
        for store in 0..96 {
            let color = store / bases.len();
            let base = bases[store % bases.len()];
            self.set_main_color_constant(base + color, 0x18);
        }
        self.set_main_color_constant(0, 0x18);
        self.set_main_color_constant(32, 0x18);
        self.iris_spotlight_reset_table();
        self.set_fixed_color_red(32);
        self.set_fixed_color_green(64);
        self.set_fixed_color_blue(128);
        self.set_bg12_window_selection(0);
        self.set_bg34_window_selection(0);
        self.set_object_color_window_selection(0);
        self.set_submodule(4);
        self.increment_cgram_update_flag();
        self.set_screen_brightness(15);
        self.set_main_screen_layers(20);
        self.set_sub_screen_layers(0);
        self.set_color_math_control(32);
        self.messaging_state_mut().set_menu_animation_timer(64);
        self.set_countdown(0);
        self.set_darkening_or_lightening_screen(0);
        self.death_prep_faint();
    }

    /// ROM: `GameOver_SplatAndFade`
    pub(super) fn game_over_splat_and_fade(&mut self) {
        if self.game_state.messaging.runtime.menu_animation_timer() != 0 {
            self.messaging_state_mut().decrement_menu_animation_timer();
            return;
        }
        self.palette_filter_restore_bg_substractive_strict();
        self.copy_color(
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
        self.clear_mosaic_direction();
        self.set_mosaic_copy(3);
        for i in 0..4 {
            if self.game_state.inventory.items.bottle(i) == 6 {
                self.game_state.inventory.items.set_bottle(i, 2);
                self.messaging_state_mut().set_menu_animation_timer(12);
                self.set_chr_halfslot_request(15);
                self.graphics_load_chr_half_slot();
                self.clear_chr_halfslot_request();
                self.set_submodule(10);
                return;
            }
        }
        self.game_state.dungeon.object_tracking
            .clear_changeable_object_index(0);
        self.game_state.dungeon.object_tracking
            .clear_changeable_object_index(1);
        self.set_pending_nmi_subroutine(22);
        self.set_core_update_disable_flag(22);
        self.increment_submodule();
    }

    /// ROM: `Death_Func6`
    pub(super) fn death_func6(&mut self) {
        self.messaging_state_mut().set_menu_animation_timer(12);
        self.set_chr_halfslot_request(15);
        self.graphics_load_chr_half_slot();
        self.clear_chr_halfslot_request();
        self.set_sp6r_indoors(5);
        self.select_overworld_aux_palette_offset();
        self.palette_load_sprite_environment_dungeon();
        self.palette_load_sprite_main();
        self.increment_cgram_update_flag();
        self.increment_submodule();
        self.death_player_swoon();
    }

    /// ROM: `Death_Func4`
    pub(super) fn death_func4(&mut self) {
        self.death_player_swoon();
    }

    /// ROM: `Animate_GAMEOVER_Letters_bounce`
    pub(super) fn animate_gameover_letters_bounce(&mut self) {
        self.animate_gameover_letters();
    }

    /// ROM: `GameOver_Finalize_GAMEOVR`
    pub(super) fn game_over_finalize_gameovr(&mut self) {
        self.animate_gameover_letters();
        let bak1 = self.game_state.frame.main_module;
        let bak2 = self.game_state.frame.submodule;
        self.messaging_state_mut().set_module(2);
        self.RenderText();
        self.set_submodule(bak2.wrapping_add(1));
        self.set_main_module(bak1);
        self.messaging_state_mut().set_menu_animation_timer(2);
        self.set_music_control(11);
    }

    /// ROM: `GameOver_SaveAndOrContinue`
    pub(super) fn game_over_save_and_or_continue(&mut self) {
        self.game_over_animate_choice_fairy();
        self.animate_gameover_letters();

        if self.game_state.player.follower_link.filtered_joypad_h() & 0x20 != 0 {
            self.increment_subsubmodule();
            if self.game_state.frame.subsubmodule >= 3 {
                self.set_subsubmodule(0);
            }
            self.messaging_state_mut().set_menu_animation_timer(12);
            self.set_sound_effect_2(32);
        } else {
            self.messaging_state_mut().decrement_menu_animation_timer();
            if self.game_state.messaging.runtime.menu_animation_timer() == 0 {
                self.messaging_state_mut().set_menu_animation_timer(1);
                if self.game_state.player.follower_link.joypad1h_last() & 12 != 0 {
                    if self.game_state.player.follower_link.joypad1h_last() & 4 != 0 {
                        self.increment_subsubmodule();
                        if self.game_state.frame.subsubmodule >= 3 {
                            self.set_subsubmodule(0);
                        }
                    } else {
                        self.decrement_subsubmodule();
                        if (self.game_state.frame.subsubmodule as i8).is_negative() {
                            self.set_subsubmodule(2);
                        }
                    }
                    self.messaging_state_mut().set_menu_animation_timer(12);
                    self.set_sound_effect_2(32);
                }
            }
        }

        if ((self.game_state.player.follower_link.filtered_joypad_l() & 0xc0)
            | self.game_state.player.follower_link.filtered_joypad_h())
            & 0xd0
            == 0
        {
            return;
        }
        self.set_sound_effect_1(44);
        self.death_func15(self.game_state.frame.subsubmodule != 2);
    }

    /// ROM: `Death_Func15`
    pub(super) fn death_func15(&mut self, count_as_death: bool) {
        self.set_music_control(0xf1);
        if self.game_state.world.location.is_indoors() {
            self.dungeon_flag_room_data_quadrants();
        }
        self.AdjustLinkBunnyStatus();
        if self.game_state.inventory.save_progress.progress_indicator() < 3 {
            self.game_state.inventory.save_progress.set_dark_world_state(0);
            if !self.game_state.inventory.items.has_moon_pearl() {
                self.ForceNonbunnyStatus();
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
        self.set_restart_check_flag(health);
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
        self.increment_game_over_check_flag();

        if self.game_state.frame.subsubmodule != 1 {
            if self.game_state.world.location.is_indoors() {
                if self.game_state.sprites.follower_runtime.indicator() != 1
                    && self.game_state.inventory.save_progress.palace_index_x2() != 0xff
                {
                    self.clear_restart_check_flag();
                } else {
                    self.set_queued_music_control(0);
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
                    self.SaveGameFile();
                }
                self.set_main_module(5);
                self.set_submodule(0);
                self.clear_bg_vram_load_mode();
            } else {
                let offset = self.selected_save_slot_source_offset();
                self.save_load_scratch_mut().set_source_offset(offset);
                self.clear_game_over_check_flag();
                self.CopySaveToWRAM();
            }
        } else {
            if self.game_state.inventory.save_progress.progress_indicator() != 0 {
                self.SaveGameFile();
            }
            self.set_main_screen_layers(16);
            self.set_indoor_flag(0);
            self.death_func31();
            self.clear_restart_check_flag();
            self.clear_game_over_check_flag();
            self.set_queued_music_control(0);
            self.set_bg1_x(0);
            self.set_bg2_x(0);
            self.set_bg3_h_copy2(0);
            self.set_bg1_y(0);
            self.set_bg2_y(0);
            self.set_bg3_v_copy2(0);
            self.set_bg1_h_copy(0);
            self.set_bg2_h_copy(0);
            self.set_bg1_v_copy(0);
            self.set_bg2_v_copy(0);
            self.clear_live_save();
            self.select_overworld_song_bank();
            self.load_overworld_songs();
        }
    }

    /// ROM: `GameOver_AnimateChoiceFairy`
    pub(super) fn game_over_animate_choice_fairy(&mut self) {
        self.set_oam_plain(
            0x14,
            0x34,
            DEATH_SPR_Y0[self.game_state.frame.subsubmodule as usize],
            DEATH_SPR_CHAR0[(self.game_state.frame.frame_counter >> 3 & 1) as usize],
            0x78,
            2,
        );
    }

    /// ROM: `GameOver_InitializeRevivalFairy`
    pub(super) fn game_over_initialize_revival_fairy(&mut self) {
        self.configure_revival_ancillae();
        self.game_state.inventory.player_resources.set_heart_filler(56);
        self.increment_submodule();
        self.set_overworld_map_state(0);
    }

    /// ROM: `RevivalFairy_Main_bounce`
    pub(super) fn revival_fairy_main_bounce(&mut self) {
        self.revival_fairy_main();
    }

    /// ROM: `GameOver_RiseALittle`
    pub(super) fn game_over_rise_a_little(&mut self) {
        if self.game_state.inventory.player_resources.heart_filler() == 0 {
            let palette = self
                .game_state
                .display
                .palette_buffer
                .overworld_palette_backup()[..256]
                .to_vec();
            self.copy_aux_visible_from_tagged(
                &palette,
                crate::game_state::PaletteSliceSource::MirrorBank(zelda3_palette::Bank::Backup),
            );
            self.clear_main_visible_subpalettes();
            self.set_main_color_constant(0, 0);
            self.set_countdown_word(0);
            self.set_darkening_or_lightening_screen_word(2);
            let cgwsel = self.game_state.display.ppu_scroll_copy.mapbak_cgwsel_word();
            self.set_color_window_and_math_word(cgwsel);
            self.increment_submodule();
        }
        self.revival_fairy_main();
        self.hud_refill_logic();
    }

    /// ROM: `GameOver_Restore0D`
    pub(super) fn game_over_restore0d(&mut self) {
        if !self.hud_state().is_doing_heart_animation() {
            self.set_chr_halfslot_request(1);
            self.graphics_load_chr_half_slot();
            let fixed_color = self.game_state.dungeon.room_effects.fixed_color_plusminus();
            self.dungeon_approach_fixed_color_variable(fixed_color);
            self.increment_submodule();
        }
        self.revival_fairy_main();
        self.hud_refill_logic();
    }

    /// ROM: `GameOver_Restore0E`
    pub(super) fn game_over_restore0e(&mut self) {
        self.graphics_load_chr_half_slot();
        let sub_screen_layers = self.game_state.display.ppu_scroll_copy.mapbak_ts();
        self.set_sub_screen_layers(sub_screen_layers);
        self.increment_submodule();
    }

    /// ROM: `GameOver_ResituateLink`
    pub(super) fn game_over_resituate_link(&mut self) {
        self.palette_filter_restore_bg_additive_strict();
        self.copy_color(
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
        self.set_sub_screen_layers(sub_screen_layers);
        let saved_module = self.game_state.frame.saved_module_for_menu;
        self.set_main_module(saved_module);
        self.set_submodule(0);
        self.follower_link_state_mut().set_blink_countdown(144);
        let music = self.game_state.system_signals.death_backup_current_music();
        self.set_music_control(music);
        let ambient = self.game_state.system_signals.death_backup_ambient_sound();
        self.set_ambient_sound_effect(ambient);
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

    /// ROM: `Module0E_0A_FluteMenu`
    pub(super) fn module0e_0a_flute_menu(&mut self) {
        match self.overworld_map_state() {
            0 => self.world_map_fade_out(),
            1 => {
                self.set_birdtravel_status(0);
                self.world_map_load_light_world_map();
            }
            2 => self.world_map_load_sprite_gfx(),
            3 => self.world_map_brighten(),
            4 => {
                self.messaging_state_mut().set_menu_animation_timer(0x10);
                self.increment_overworld_map_state();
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
    pub(super) fn flute_menu_handle_selection(&mut self) {
        if self.game_state.messaging.runtime.menu_animation_timer() == 0 {
            if (self.game_state.player.follower_link.joypad1l_last()
                | self.game_state.player.follower_link.joypad1h_last())
                & 0xc0
                != 0
            {
                if self
                    .game_state
                    .enhanced_features
                    .has(FEATURE_CANCEL_BIRD_TRAVEL)
                {
                    let joypad = self.game_state.player.follower_link.joypad1l_last();
                    self.messaging_state_mut().set_menu_animation_timer(joypad);
                }
                self.increment_overworld_map_state();
                return;
            }
        } else {
            self.messaging_state_mut().decrement_menu_animation_timer();
        }

        if self.game_state.player.follower_link.filtered_joypad_h() & 10 != 0 {
            self.decrement_birdtravel_status();
            self.set_sound_effect_2(32);
        }
        if self.game_state.player.follower_link.filtered_joypad_h() & 5 != 0 {
            self.increment_birdtravel_status();
            self.set_sound_effect_2(32);
        }
        self.and_birdtravel_status(7);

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
            self.set_bird_travel_destination(i, bird_x, bird_y);
            self.special_exit_position_mut()
                .set_position(bird_x, bird_y);

            if self.world_map_calculate_oam_coordinates(&mut pt) {
                self.world_map_add_sprite(
                    i,
                    0,
                    if i == usize::from(self.birdtravel_status()) {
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
        self.special_exit_position_mut().set_position(xbak, ybak);
    }

    /// ROM: `FluteMenu_LoadSelectedScreen`
    pub(super) fn flute_menu_load_selected_screen(&mut self) {
        self.clear_overworld_event_bits(0x3b, 0x20);
        self.clear_overworld_event_bits(0x7b, 0x20);
        let dung_267 = self.saved_room_flags(267) & !0x0080;
        let dung_40 = self.saved_room_flags(40) & !0x0100;
        self.set_saved_room_flags(267, dung_267);
        self.set_saved_room_flags(40, dung_40);

        if self.game_state.messaging.runtime.menu_animation_timer() & 0x40 == 0 {
            self.flute_menu_load_transport();
        }

        self.flute_menu_load_selected_screen_palettes();
        let t = self.game_state.world.location.overworld_screen_index() & 0xbf;
        self.DecompressAnimatedOverworldTiles(if t == 3 || t == 5 || t == 7 {
            0x58
        } else {
            0x5a
        });
        self.overworld_set_fixed_col_and_scroll();
        self.clear_overworld_aux_or_main_offset();
        self.set_hud_palette(0);
        self.InitializeTilesets();
        self.increment_overworld_map_state();
        self.game_state.dungeon.room_load.set_draw_width_indicator(0);
        self.overworld_load_overlays2();
        self.decrement_submodule();
        self.set_sound_effect_2(16);
        let m = self.overworld_config_table().current_music();
        self.set_ambient_sound_effect(m >> 4);
        let track = m & 0x0f;
        let music = if self.zelda_is_playing_music_track(track) {
            0xf3
        } else {
            track
        };
        self.set_music_control(music);
    }

    /// ROM: `Overworld_LoadOverlayAndMap`
    pub(super) fn overworld_load_overlay_and_map(&mut self) {
        let bak1 = self.game_state.frame.main_module_word();
        let bak2 = self.overworld_map_state_word();
        self.overworld_load_and_build_screen();
        self.set_overworld_map_state_word(bak2.wrapping_add(1));
        self.set_main_module_word(bak1);
    }

    /// ROM: `FluteMenu_FadeInAndQuack`
    pub(super) fn flute_menu_fade_in_and_quack(&mut self) {
        self.increment_screen_brightness();
        if self.game_state.display.screen_brightness == 15 {
            self.bird_travel_finish_doit();
        } else {
            self.sprite_main();
        }
    }

    /// ROM: `BirdTravel_Finish_Doit`
    pub(super) fn bird_travel_finish_doit(&mut self) {
        self.set_overworld_map_state(0);
        self.set_subsubmodule(0);
        let saved_module = self.game_state.frame.saved_module_for_menu;
        self.set_main_module(saved_module);
        self.set_submodule(0);
        let hdma_enable_mask = self.game_state.display.ppu_scroll_copy.mapbak_hdmaen();
        self.set_hdma_enable_mask(hdma_enable_mask);
        self.add_bird_travel_something(0x27, 4);
        self.sprite_main();
    }

    /// ROM: `Messaging_OverworldMap`
    pub(super) fn messaging_overworld_map(&mut self) {
        match self.overworld_map_state() {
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
    pub(super) fn world_map_fade_out(&mut self) {
        self.decrement_screen_brightness();
        if self.game_state.display.screen_brightness != 0 {
            return;
        }
        let hdmaen = self.game_state.display.hdma_enable_mask;
        self.set_mapbak_hdmaen(hdmaen);
        self.enable_force_blank();
        self.set_mosaic_copy(3);
        self.increment_overworld_map_state();
        // C backs up MAPBAK_TM:MAPBAK_TS from the RAM word TM_COPY:TS_COPY.
        let tm_ts = read_le_u16(&self.ram, crate::game_state::constants::TM_COPY);
        self.set_mapbak_tm_word(tm_ts);
        let bg1hofs = self.game_state.display.ppu_scroll_copy.bg1_h_copy2();
        let bg2hofs = self.game_state.display.ppu_scroll_copy.bg2_h_copy2();
        let bg1vofs = self.game_state.display.ppu_scroll_copy.bg1_v_copy2();
        let bg2vofs = self.game_state.display.ppu_scroll_copy.bg2_v_copy2();
        self.set_map_backup_scrolls(bg1hofs, bg2hofs, bg1vofs, bg2vofs);
        self.set_bg1_x(0);
        self.set_bg2_x(0);
        self.set_bg3_h_copy2(0);
        self.set_bg1_y(0);
        self.set_bg2_y(0);
        self.set_bg3_v_copy2(0);
        let cgwsel_cgadsub = self
            .game_state
            .display
            .palette_filter
            .color_window_and_math_word();
        self.set_mapbak_cgwsel_word(cgwsel_cgadsub);
        self.follower_link_state_mut()
            .set_link_dma_graphics_index_word(0x01fc);
        if self.game_state.world.location.overworld_screen_index() < 0x80 {
            self.special_exit_position_mut().store_from_player();
        }
        if self.game_state.inventory.save_progress.progress_indicator() < 2 {
            self.set_color_window_selection(0x80);
            self.set_color_math_control(0x61);
        }
        self.set_sound_effect_2(16);
        self.set_ambient_sound_effect(5);
        self.set_music_control(0xf2);
        self.set_bg_mode(7);
    }

    /// ROM: `WorldMap_LoadDarkWorldMap`
    pub(super) fn world_map_load_dark_world_map(&mut self) {
        if u16::from(self.game_state.world.location.overworld_screen_index()) & 0x40 != 0 {
            if let Some(tilemap) = self.asset_raw(68).map(Vec::from) {
                let len = tilemap.len().min(1024);
                self.copy_tilemap_upload_stripe_bytes(&tilemap[..len]);
            }
            self.set_pending_nmi_subroutine(21);
        }
        self.increment_overworld_map_state();
    }

    /// ROM: `WorldMap_LoadSpriteGFX`
    pub(super) fn world_map_load_sprite_gfx(&mut self) {
        self.set_chr_halfslot_request(0x10);
        self.graphics_load_chr_half_slot();
        self.clear_chr_halfslot_request();
        self.increment_overworld_map_state();
    }

    /// ROM: `WorldMap_Brighten`
    pub(super) fn world_map_brighten(&mut self) {
        self.increment_screen_brightness();
        if self.game_state.display.screen_brightness == 15 {
            self.increment_overworld_map_state();
        }
    }

    pub(super) fn DidPressButtonForMap(&self) -> bool {
        if self
            .game_state
            .inventory
            .save_progress
            .hud_current_item_slot(1)
            != 0
        {
            self.game_state.player.follower_link.filtered_joypad_h() & 0x20 != 0
        } else {
            self.game_state.player.follower_link.filtered_joypad_l() & 0x40 != 0
        }
    }

    /// ROM: `WorldMap_PlayerControl`
    pub(super) fn world_map_player_control(&mut self) {
        if self.overworld_map_flags() & 0x80 != 0 {
            self.and_overworld_map_flags(!0x80);
            self.overworld_map_setup_hdma();
        }

        if self.overworld_map_flags() == 0 && self.DidPressButtonForMap() {
            self.increment_overworld_map_state();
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
            || self.DidPressButtonForMap()
        {
            self.set_sound_effect_2(36);
            self.game_state.dungeon.room_load.set_draw_width_indicator(8);
            let t = (self.overworld_map_flags() ^ 1) & 1;
            self.set_overworld_map_flags(t | 0x80);
            self.set_mode7_zoom_timer(OVERWORLD_MAP_ZOOM_TIMERS[t as usize]);
            if self.mode7_zoom_timer() == 12 {
                let y = self.game_state.player.special_exit_position.map_zoom_y();
                self.set_bg1_y(y);
                self.set_mode7_center_y(y.wrapping_add(0x100));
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
                self.set_bg1_x(t2.wrapping_add(0x80) & !1);
            } else {
                self.set_bg1_y(200);
                self.set_mode7_center_y(200 + 256);
                self.set_bg1_x(128);
            }
        }

        if self.overworld_map_flags() != 0 {
            let k = ((self.game_state.player.follower_link.joypad1h_last() & 12) >> 1) as usize;
            let bg1vofs = self.game_state.display.ppu_scroll_copy.bg1_v_copy2();
            if bg1vofs != OVERWORLD_MAP_SCROLL_TARGETS[k] {
                let next = bg1vofs.wrapping_add(OVERWORLD_MAP_SCROLL_DELTAS[k] as u16);
                self.set_bg1_y(next);
                self.set_mode7_center_y(next.wrapping_add(0x100));
            }
            let k = ((self.game_state.player.follower_link.joypad1h_last() & 3) * 2 + 1) as usize;
            let bg1hofs = self.game_state.display.ppu_scroll_copy.bg1_h_copy2();
            if bg1hofs != OVERWORLD_MAP_SCROLL_TARGETS[k] {
                self.set_bg1_h_copy2(bg1hofs.wrapping_add(OVERWORLD_MAP_SCROLL_DELTAS[k] as u16));
            }
        }

        self.world_map_handle_sprites();
    }

    /// ROM: `WorldMap_RestoreGraphics`
    pub(super) fn world_map_restore_graphics(&mut self) {
        self.decrement_screen_brightness();
        if self.game_state.display.screen_brightness != 0 {
            return;
        }
        self.EnableForceBlank();
        self.increment_overworld_map_state();
        let aux = self
            .game_state
            .display
            .palette_buffer
            .aux_full_slice()
            .to_vec();
        self.copy_main_full_from_tagged(
            &aux,
            crate::game_state::PaletteSliceSource::MirrorBank(zelda3_palette::Bank::Aux),
        );
        let cgwsel_cgadsub = self.game_state.display.ppu_scroll_copy.mapbak_cgwsel_word();
        self.set_color_window_and_math_word(cgwsel_cgadsub);
        self.set_bg3_h_copy2(0);
        self.set_bg3_v_copy2(0);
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
        self.set_bg1_x(bg1hofs);
        self.set_bg2_x(bg2hofs);
        self.set_bg1_y(bg1vofs);
        self.set_bg2_y(bg2vofs);
        let tm_ts = self.game_state.display.ppu_scroll_copy.mapbak_tm_word();
        self.set_layer_masks_word(tm_ts);
        self.attract_set_up_conclusion_hdma();
    }

    /// ROM: `Attract_SetUpConclusionHDMA`
    pub(super) fn attract_set_up_conclusion_hdma(&mut self) {
        // $0A:BC33 points only channel 7 at the table; channel 6 keeps the
        // world map's ($0A:BDCF, indirect bank $0A) for later effects.
        self.hdma_setup(0, 0x0abddd, 0x42, 0x1b, 0x1e, 0);
        self.set_hdma_enable_mask(0x80);
        self.set_bg_mode(9);
        self.clear_core_update_disable_flag();
    }

    /// ROM: `WorldMap_ExitMap`
    pub(super) fn world_map_exit_map(&mut self) {
        self.clear_overworld_aux_or_main_offset();
        self.set_hud_palette(0);
        self.InitializeTilesets();
        self.increment_cgram_update_flag();
        self.game_state.dungeon.room_load.set_draw_width_indicator(0);
        self.set_overworld_map_state(0);
        self.set_subsubmodule(0);
        let saved_module = self.game_state.frame.saved_module_for_menu;
        self.set_main_module(saved_module);
        self.set_submodule(32);
        self.clear_vram_upload_cursor();
        let hdma_enable_mask = self.game_state.display.ppu_scroll_copy.mapbak_hdmaen();
        self.set_hdma_enable_mask(hdma_enable_mask);
        let music = self.overworld_config_table().current_music();
        self.set_ambient_sound_effect(music >> 4);
        self.set_sound_effect_2(0x10);
        self.set_music_control(0xf3);
    }

    /// ROM: `WorldMap_HandleSprites`
    pub(super) fn world_map_handle_sprites(&mut self) {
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
                self.increment_bird_travel_stop_status(k);
            }
            let bird = self
                .game_state
                .world
                .overworld
                .bird_travel_destinations
                .destination(k);
            let bird_x = bird.x;
            let bird_y = bird.y;
            self.special_exit_position_mut()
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

        self.special_exit_position_mut().set_position(xbak, ybak);
    }

    /// ROM: `WorldMap_HandleCrystalSprites`
    fn world_map_handle_crystal_sprites(&mut self) {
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
                self.overworld_map_check_for_pendant(crystal)
                    || self.overworld_map_check_for_crystal(crystal)
            } else {
                self.overworld_map_check_for_crystal(crystal)
            };
            if have_marker || (OVERWORLD_MAP_CRYSTAL_ICON_X_POSITIONS[crystal][k] as i16) < 0 {
                continue;
            }
            self.special_exit_position_mut().set_position(
                OVERWORLD_MAP_CRYSTAL_ICON_X_POSITIONS[crystal][k],
                OVERWORLD_MAP_CRYSTAL_ICON_Y_POSITIONS[crystal][k],
            );
            let mut info = OVERWORLD_MAP_CRYSTAL_ICON_INFO_TILES[crystal][k];
            let t = (info >> 8) as u8;
            if t != 0 {
                if t != 100 && self.game_state.frame.frame_counter & 0x10 != 0 {
                    continue;
                }
                self.special_exit_position_mut()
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
    pub(super) fn world_map_calculate_oam_coordinates(&mut self, pt: &mut Point16U) -> bool {
        if let Some((x, y)) = self.world_map_calculate_current_oam_coordinates() {
            pt.x = x;
            pt.y = y;
            true
        } else {
            false
        }
    }

    /// ROM: `WorldMap_CalculateCurrentOamCoordinates`
    fn world_map_calculate_current_oam_coordinates(&self) -> Option<(u16, u16)> {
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
    pub(super) fn world_map_add_sprite(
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
        self.set_oam_plain(spr, x as u8, y as u8, ch, flags, big);
    }

    /// ROM: `OverworldMap_CheckForPendant`
    pub(super) fn overworld_map_check_for_pendant(&self, k: usize) -> bool {
        self.game_state
            .inventory
            .save_progress
            .map_icons_indicator()
            == 3
            && self.game_state.inventory.player_resources.pendant_flags()
                & OVERWORLD_MAP_PENDANT_BIT_MASKS[k]
                != 0
    }

    /// ROM: `OverworldMap_CheckForCrystal`
    pub(super) fn overworld_map_check_for_crystal(&self, k: usize) -> bool {
        self.game_state
            .inventory
            .save_progress
            .map_icons_indicator()
            == 7
            && self.game_state.inventory.player_resources.crystal_flags()
                & OVERWORLD_MAP_CRYSTAL_BIT_MASKS[k]
                != 0
    }

    /// ROM: `Module0E_03_DungeonMap`
    pub(super) fn module0e_03_dungeon_map(&mut self) {
        self.replay_trace_ram_watch("dungmap-before-submodule");
        match self.overworld_map_state() {
            0 => self.dung_map_backup(),
            1 => self.module0e_03_01_draw_map(),
            2 => self.dung_map_lighten_up_map(),
            3 => self.dungeon_map_handle_input_and_sprites(),
            4 => self.dung_map_4(),
            5 => self.dung_map_fade_map_to_black(),
            6 => self.dungeon_map_recover_gfx(),
            7 => self.ToggleStarTilesAndAdvance(),
            _ => self.dung_map_restore_old(),
        }
        self.replay_trace_ram_watch("dungmap-after-submodule");
    }

    /// ROM: `Module0E_03_01_DrawMap`
    pub(super) fn module0e_03_01_draw_map(&mut self) {
        self.replay_trace_ram_watch("dungmap-draw-before-init");
        match self.game_state.dungeon_map_display.dungmap_init_state() {
            0 => self.module0e_03_01_00_prep_map_graphics(),
            1 => self.module0e_03_01_01_draw_level(),
            2 => self.module0e_03_01_02_draw_floors_backdrop(),
            3 => self.module0e_03_01_03_draw_rooms(),
            4 => self.dungeon_map_draw_room_markers(),
            // C dispatches through kDungMapInit and asserts in debug if this
            // state is outside the initialized table.
            state => panic!("Module0E_03_01_DrawMap invalid dungmap_init_state {state}"),
        }
        self.replay_trace_ram_watch("dungmap-draw-after-init");
    }

    /// ROM: `Module0E_03_01_00_PrepMapGraphics`
    pub(super) fn module0e_03_01_00_prep_map_graphics(&mut self) {
        self.replay_trace_ram_watch("dungmap-prep-entry");
        let hdmaen_bak = self.game_state.display.hdma_enable_mask;
        self.clear_hdma_enable_mask();
        let main_tile_theme = self.game_state.world.palette_theme.main_tile_theme_index();
        let sprite_gfx = self.game_state.sprites.system.graphics_index();
        let aux_tile_theme = self.game_state.world.palette_theme.aux_tile_theme_index();
        let main_layers = self.game_state.display.main_screen_layers;
        let sub_layers = self.game_state.display.sub_screen_layers;
        self.set_mapbak_main_tile_theme_index(main_tile_theme);
        self.set_mapbak_sprite_graphics_index(sprite_gfx);
        self.set_mapbak_aux_tile_theme_index(aux_tile_theme);
        self.set_mapbak_tm(main_layers);
        self.set_mapbak_ts(sub_layers);
        self.game_state.world.palette_theme.set_main_tile_theme_index(32);
        let graphics_index =
            0x80 | (self.game_state.inventory.save_progress.palace_index_x2() >> 1);
        self.sprite_system_mut().set_graphics_index(graphics_index);
        self.game_state.world.palette_theme.set_aux_tile_theme_index(64);
        self.set_main_screen_layers(0x16);
        self.set_sub_screen_layers(1);
        self.erase_tile_maps_dungeonmap();

        self.InitializeTilesets();
        self.select_overworld_aux_palette_offset();
        self.replay_trace_ram_watch("dungmap-prep-before-bg-palette");
        self.palette_load_dungeon_map_bg();
        self.replay_trace_ram_watch("dungmap-prep-after-bg-palette");
        self.palette_load_dungeon_map_sprite();
        self.replay_trace_ram_watch("dungmap-prep-after-sprite-palette");
        self.set_hud_palette(1);
        self.palette_load_hud();
        self.replay_trace_ram_watch("dungmap-prep-after-hud-palette");
        self.LoadActualGearPalettes();
        self.replay_trace_ram_watch("dungmap-prep-after-gear-palette");
        self.increment_cgram_update_flag();
        self.increment_dungeon_map_init_state();
        self.set_hdma_enable_mask(hdmaen_bak);
        self.set_bg_vram_load_mode(9);
        self.set_core_update_disable_flag(9);
        self.replay_trace_ram_watch("dungmap-prep-exit");
    }

    /// ROM: `Module0E_03_01_01_DrawLEVEL`
    pub(super) fn module0e_03_01_01_draw_level(&mut self) {
        let dung = usize::from(self.game_state.inventory.save_progress.palace_index_x2() >> 1)
            .min(DUNGEON_MAP_LEVEL_LABEL_INDEX_BY_DUNGEON.len() - 1);
        let i = DUNGEON_MAP_LEVEL_LABEL_INDEX_BY_DUNGEON[dung] >> 1;
        if i >= 0 {
            let i = i as usize;
            self.write_vram_upload_level_label_tiles(
                &DUNGEON_MAP_LEVEL_LABEL_TOP_STRIPE,
                &DUNGEON_MAP_LEVEL_LABEL_BOTTOM_STRIPE,
            );
            self.write_vram_upload_buffer_word(14, DUNGEON_MAP_LEVEL_LABEL_TOP_TILES[i]);
            self.write_vram_upload_buffer_word(30, DUNGEON_MAP_LEVEL_LABEL_BOTTOM_TILES[i]);
            self.set_bg_vram_load_mode(1);
        }
        self.increment_dungeon_map_init_state();
    }

    /// ROM: `Module0E_03_01_02_DrawFloorsBackdrop`
    pub(super) fn module0e_03_01_02_draw_floors_backdrop(&mut self) {
        let dung = usize::from(self.game_state.inventory.save_progress.palace_index_x2() >> 1)
            .min(DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON.len() - 1);
        let t5 = DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON[dung];
        let mut offs = 0usize;

        if t5 & 0x0100 != 0 {
            for &tile in &DUNGEON_MAP_FLOOR_LIST_HEADER_STRIPE {
                self.write_vram_upload_buffer_word(offs * 2, tile);
                offs += 1;
            }
            let mut t = 0x1123u16;
            for _ in 0..16 {
                self.write_vram_upload_buffer_word(offs * 2, t.swap_bytes());
                self.write_vram_upload_buffer_word((offs + 1) * 2, 0x0e40);
                self.write_vram_upload_buffer_word((offs + 2) * 2, 0x1b2e);
                t = t.wrapping_add(0x20);
                offs += 3;
            }
        }

        let t5_low = t5 as u8;
        let tab7_index = if t5_low >= 0x50 {
            usize::from((t5_low >> 4).wrapping_sub(4))
        } else if t5 & 0x0f >= 5 {
            usize::from(t5 & 0x0f)
        } else {
            0
        };
        let mut t7 = DUNGEON_MAP_FLOOR_LIST_VRAM_STARTS[tab7_index];
        let t7_org = t7;
        let mut j = 0usize;
        loop {
            self.write_vram_upload_buffer_word(offs * 2, t7.swap_bytes());
            offs += 1;
            self.write_vram_upload_buffer_word(offs * 2, 0x0e40);
            offs += 1;
            self.write_vram_upload_buffer_word(
                offs * 2,
                DUNGEON_MAP_FLOOR_LIST_LABEL_TILES[j] + if t5 & 0x0200 != 0 { 0x0400 } else { 0 },
            );
            offs += 1;
            if j != 6 {
                j += 1;
            }
            t7 = t7.wrapping_add(0x20);
            if t7 >= 0x1360 {
                break;
            }
        }
        self.set_vram_upload_cursor((offs * 2) as u16);
        self.dungeon_map_build_floor_list_boxes(t5 as u8, t7_org);
        let offset = self.game_state.display.vram_upload_cursor_usize();
        self.terminate_vram_upload_buffer_at(offset);
        self.increment_dungeon_map_init_state();
        self.set_bg_vram_load_mode(1);
    }

    /// ROM: `DungeonMap_BuildFloorListBoxes`
    pub(super) fn dungeon_map_build_floor_list_boxes(&mut self, t5: u8, mut r14: u16) {
        let n = usize::from((t5 & 0x0f).wrapping_add(t5 >> 4)).max(1);
        r14 = r14
            .wrapping_sub(0x40 - 2)
            .wrapping_add(u16::from(t5 & 0x0f) * 0x40);
        let mut offs = self.game_state.display.vram_upload_cursor_usize() >> 1;
        for _ in 0..n {
            self.write_vram_upload_buffer_word(offs * 2, r14.swap_bytes());
            offs += 1;
            self.write_vram_upload_buffer_word(offs * 2, 0x0700);
            offs += 1;
            for (x, &tile) in DUNGEON_MAP_FLOOR_LIST_BOX_TILES.iter().enumerate() {
                self.write_vram_upload_buffer_word(offs * 2, tile);
                offs += 1;
                if x == 3 {
                    r14 = r14.wrapping_add(0x20);
                    self.write_vram_upload_buffer_word(offs * 2, r14.swap_bytes());
                    offs += 1;
                    self.write_vram_upload_buffer_word(offs * 2, 0x0700);
                    offs += 1;
                }
            }
            r14 = r14.wrapping_sub(0x40 + 0x20);
        }
        self.set_vram_upload_cursor((offs * 2) as u16);
    }

    /// ROM: `Module0E_03_01_03_DrawRooms`
    pub(super) fn module0e_03_01_03_draw_rooms(&mut self) {
        self.clear_dungeon_map_floor_scroll_step();
        self.clear_dungeon_map_idx();
        let dung = usize::from(self.game_state.inventory.save_progress.palace_index_x2() >> 1)
            .min(DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON.len() - 1);
        let t =
            (-(i16::from((DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON[dung] & 0x0f) as u8)) as u16) as u8;
        if self.game_state.dungeon.stair_movement.current_floor_word() != u16::from(t) {
            let dung_cur_floor = u16::from(self.game_state.dungeon.stair_movement.current_floor());
            self.set_dungeon_map_current_floor(dung_cur_floor);
        } else {
            let dung_cur_floor = self
                .game_state
                .dungeon
                .stair_movement
                .current_floor_word()
                .wrapping_add(1);
            let dungmap_idx = self
                .game_state
                .dungeon_map_display
                .dungmap_idx()
                .wrapping_add(2);
            self.set_dungeon_map_current_floor(dung_cur_floor);
            self.set_dungeon_map_idx(dungmap_idx);
        }
        self.dungeon_map_draw_floor_numbers_by_room(0, !0x1000);
        self.dungeon_map_draw_border_for_rooms(0, !0x1000);
        self.dungeon_map_draw_dungeon_layout(0);
        self.decrement_dungeon_map_current_floor_byte();
        self.dungeon_map_draw_floor_numbers_by_room(0x0300, !0x1000);
        self.dungeon_map_draw_border_for_rooms(0x0300, !0x1000);
        self.dungeon_map_draw_dungeon_layout(0x0300);

        let dungmap_cur_floor = self
            .game_state
            .dungeon_map_display
            .dungmap_cur_floor()
            .wrapping_add(1);
        self.set_dungeon_map_current_floor(dungmap_cur_floor);
        self.clear_dungeon_map_scroll_state();
        self.set_pending_nmi_subroutine(8);
        self.set_nmi_load_target_page(0x22);
        self.increment_dungeon_map_init_state();
    }

    /// ROM: `DungeonMap_DrawBorderForRooms`
    pub(super) fn dungeon_map_draw_border_for_rooms(&mut self, pd: u16, mask: u16) {
        for i in 0..4 {
            let idx = (((DUNGEON_MAP_ROOM_BORDER_CORNER_POSITIONS[i].wrapping_add(pd)) & 0x0fff)
                >> 1) as usize;
            self.set_messaging_render_buffer_word(
                idx,
                DUNGEON_MAP_ROOM_BORDER_CORNER_TILES[i] & mask,
            );
        }
        for i in 0..2 {
            let r4 = DUNGEON_MAP_ROOM_BORDER_HORIZONTAL_POSITIONS[i].wrapping_add(pd);
            for j in (0..20u16).step_by(2) {
                let idx = (((r4.wrapping_add(j)) & 0x0fff) >> 1) as usize;
                self.set_messaging_render_buffer_word(
                    idx,
                    DUNGEON_MAP_ROOM_BORDER_HORIZONTAL_TILES[i] & mask,
                );
            }
        }
        for i in 0..2 {
            let r4 = DUNGEON_MAP_ROOM_BORDER_VERTICAL_POSITIONS[i].wrapping_add(pd);
            for j in (0..0x280u16).step_by(0x40) {
                let idx = (((r4.wrapping_add(j)) & 0x0fff) >> 1) as usize;
                self.set_messaging_render_buffer_word(
                    idx,
                    DUNGEON_MAP_ROOM_BORDER_VERTICAL_TILES[i] & mask,
                );
            }
        }
    }

    /// ROM: `DungeonMap_DrawFloorNumbersByRoom`
    pub(super) fn dungeon_map_draw_floor_numbers_by_room(&mut self, pd: u16, r8: u16) {
        let mut p = 0x00deu16;
        loop {
            let t = (((p.wrapping_add(pd)) & 0x0fff) >> 1) as usize;
            self.set_messaging_render_buffer_word(t, 0x0f00);
            self.set_messaging_render_buffer_word(t + 1, 0x0f00);
            p = p.wrapping_add(0x40);
            if p == 0x039e {
                break;
            }
        }
        let t = (((0x035eu16.wrapping_add(pd)) & 0x0fff) >> 1) as usize;

        let floor = self.game_state.dungeon_map_display.dungmap_cur_floor();
        let (q1, q2) = if (floor & 0x80) != 0 {
            (
                0x1f1c,
                DUNGEON_MAP_FLOOR_NUMBER_TILES[usize::from((!(floor as u8)) & 0x07)],
            )
        } else {
            (
                DUNGEON_MAP_FLOOR_NUMBER_TILES[usize::from(floor & 0x0f)],
                0x1f1d,
            )
        };

        self.set_messaging_render_buffer_word(t, q1 & r8);
        self.set_messaging_render_buffer_word(t + 1, q2 & r8);
    }

    /// ROM: `DungeonMap_DrawDungeonLayout`
    pub(super) fn dungeon_map_draw_dungeon_layout(&mut self, pd: i32) {
        for i in 0..5 {
            let arg_x = ((292 + 128 * i + pd) & 0x0fff) >> 1;
            self.dungeon_map_draw_single_row_of_rooms(i, arg_x);
        }
    }

    /// ROM: `DungeonMap_DrawSingleRowOfRooms`
    pub(super) fn dungeon_map_draw_single_row_of_rooms(&mut self, i: i32, mut arg_x: i32) {
        let dung = usize::from(self.game_state.inventory.save_progress.palace_index_x2() >> 1)
            .min(DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON.len() - 1);
        let t5 = DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON[dung];
        let dungmask = DUNG_MAP_UPPER_BITMASKS[dung & 0x0f];
        let curp = self.GetDungmapFloorLayout();
        let has_map = self
            .game_state
            .inventory
            .player_resources
            .has_dungeon_map_mask(dungmask);

        for j in 0..5 {
            let mut r14 = self
                .game_state
                .dungeon_map_display
                .dungmap_cur_floor_byte()
                .wrapping_add((t5 & 0x0f) as u8);
            let room_index = usize::from(r14) * 25 + (i as usize) * 5 + j as usize;
            let v = curp.get(room_index).copied().unwrap_or(0x0f);
            let yv = if v == 0x0f {
                0x51
            } else {
                r14 = (self.saved_room_flags(usize::from(v)) & 0x0f) as u8;
                let mut k = 0usize;
                let mut count = 0usize;
                while k < curp.len() && curp[k] != v {
                    count += usize::from(curp[k] != 0x0f);
                    k += 1;
                }
                self.GetOtherDungmapInfo(count)
            };

            let base = usize::from(yv) * 4;
            let av0 =
                self.dungeon_map_room_tile(DUNGEON_MAP_ROOM_QUADRANT_TILES[base], r14, 8, has_map);
            let av1 = self.dungeon_map_room_tile(
                DUNGEON_MAP_ROOM_QUADRANT_TILES[base + 1],
                r14,
                4,
                has_map,
            );
            let av2 = self.dungeon_map_room_tile(
                DUNGEON_MAP_ROOM_QUADRANT_TILES[base + 2],
                r14,
                2,
                has_map,
            );
            let av3 = self.dungeon_map_room_tile(
                DUNGEON_MAP_ROOM_QUADRANT_TILES[base + 3],
                r14,
                1,
                has_map,
            );
            let idx = arg_x as usize;
            self.set_messaging_render_buffer_word(idx, av0);
            self.set_messaging_render_buffer_word(idx + 1, av1);
            self.set_messaging_render_buffer_word(idx + 32, av2);
            self.set_messaging_render_buffer_word(idx + 33, av3);
            arg_x += 2;
        }
    }

    fn dungeon_map_room_tile(&self, mut r12: u16, r14: u8, bit: u8, has_map: bool) -> u16 {
        let r12_org = r12;
        if r12 != 0x0b00 && (r14 & bit) == 0 {
            if (r12 & 0x1000) == 0 {
                r12 = 0x0400;
            } else if has_map {
                return (r12 & !0x1c00) | 0x0c00;
            } else {
                r12 = 0;
            }
        } else {
            r12 = 0;
        }

        if has_map || (r14 & bit) != 0 {
            r12.wrapping_add(r12_org)
        } else {
            0x0b00
        }
    }

    /// ROM: `DungeonMap_DrawRoomMarkers`
    pub(super) fn dungeon_map_draw_room_markers(&mut self) {
        let dung = usize::from(self.game_state.inventory.save_progress.palace_index_x2() >> 1)
            .min(DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON.len() - 1);
        let t5 = (DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON[dung] & 0x0f) as u8;
        let floor1 = t5.wrapping_add(self.game_state.dungeon.stair_movement.current_floor());

        let mut room = self.game_state.world.location.dungeon_room();
        for i in 0..3 {
            if room == DUNGEON_MAP_ROOM_REMAP_FROM[i] {
                room = DUNGEON_MAP_ROOM_REMAP_TO[i];
            }
        }

        let roomp = self.GetDungmapFloorLayout();
        let mut xcoord = 0u8;
        let mut ycoord = 0u8;
        let base = usize::from(floor1) * 25;
        for i in 0..25 {
            if roomp.get(base + i).copied().unwrap_or(0x0f) == room as u8 {
                break;
            }
            if xcoord < 64 {
                xcoord = xcoord.wrapping_add(16);
            } else {
                xcoord = 0;
                ycoord = ycoord.wrapping_add(16);
            }
        }

        let marker_x = u16::from(xcoord)
            .wrapping_add(0x90)
            .wrapping_add((self.game_state.player.follower_link.x() & 0x01e0) >> 5);
        self.set_dungeon_map_player_marker_x(marker_x);
        self.set_dungeon_map_location_marker_base_y(ycoord);

        let idx = usize::from((self.game_state.dungeon_map_display.dungmap_idx() >> 1) & 1);
        let marker_y = u16::from(ycoord)
            .wrapping_add(DUNGEON_MAP_MARKER_Y_BASES[idx])
            .wrapping_add((self.game_state.player.follower_link.y() & 0x01e0) >> 5);
        self.set_dungeon_map_player_marker_y(marker_y);

        let floor2 = t5.wrapping_add(DUNGEON_MAP_BOSS_FLOOR_OFFSETS[dung] as u8);
        let marker_base = usize::from(floor2) * 25;
        self.reset_dungeon_map_marker_offsets();

        let lookfor = DUNGEON_MAP_BOSS_ROOM_BY_DUNGEON[dung];
        for j in (0..25).rev() {
            let value = roomp.get(marker_base + j).copied().unwrap_or(0x0f);
            if value != 0x0f && value == lookfor {
                break;
            }
            let marker_x_offset = self.shift_dungeon_map_marker_x_left();
            if (marker_x_offset as i16) < 0 {
                self.reset_dungeon_map_marker_x_and_shift_marker_y_low_up();
            }
        }

        let floor3 = (self.game_state.dungeon_map_display.dungmap_cur_floor_byte() as i8)
            .wrapping_sub(DUNGEON_MAP_BOSS_FLOOR_OFFSETS[dung] as i8);
        let marker_y_offset = self
            .game_state
            .dungeon_map_display
            .marker_y_offset()
            .wrapping_add_signed(i16::from(floor3) * 0x60)
            .wrapping_add(DUNGEON_MAP_MARKER_Y_BASES[0]);
        self.set_dungeon_map_marker_y_offset(marker_y_offset);
        self.increment_overworld_map_state();
        self.set_screen_brightness(0);
        self.clear_dungeon_map_init_state();
    }

    /// ROM: `DungeonMap_HandleInputAndSprites`
    pub(super) fn dungeon_map_handle_input_and_sprites(&mut self) {
        self.dungeon_map_handle_input();
        self.dungeon_map_draw_sprites();
    }

    /// ROM: `DungeonMap_HandleInput`
    pub(super) fn dungeon_map_handle_input(&mut self) {
        if self.WantExitDungeonMap() {
            let overworld_map_state = self.overworld_map_state().wrapping_add(2);
            self.set_overworld_map_state(overworld_map_state);
            self.clear_dungeon_map_init_state();
        } else {
            self.dungeon_map_handle_movement_input();
        }
    }

    fn WantExitDungeonMap(&self) -> bool {
        if self
            .game_state
            .inventory
            .save_progress
            .hud_current_item_slot(1)
            != 0
        {
            self.game_state.player.follower_link.filtered_joypad_h() & 0x20 != 0
        } else {
            self.game_state.player.follower_link.filtered_joypad_l() & 0x40 != 0
        }
    }

    /// ROM: `DungeonMap_HandleMovementInput`
    pub(super) fn dungeon_map_handle_movement_input(&mut self) {
        self.dungeon_map_handle_floor_select();
        if self
            .game_state
            .dungeon_map_display
            .dungmap_floor_scroll_step()
            != 0
        {
            self.dungeon_map_scroll_floors();
        }
    }

    /// ROM: `DungeonMap_HandleFloorSelect`
    pub(super) fn dungeon_map_handle_floor_select(&mut self) {
        let t5 = DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON[usize::from(
            self.game_state.inventory.save_progress.palace_index_x2() >> 1,
        )
        .min(DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON.len() - 1)];
        let r2 = ((t5 >> 4) & 0x0f) as u8;
        let r3 = (t5 & 0x0f) as u8;
        if r2.wrapping_add(r3) < 3
            || self
                .game_state
                .dungeon_map_display
                .dungmap_floor_scroll_step()
                != 0
            || (self.game_state.player.follower_link.joypad1h_last() & 0x0c) == 0
        {
            return;
        }

        self.dungeon_map_mut().clear_current_floor_high();
        let mut scroll_draw_offset = self.game_state.dungeon_map_display.scroll_draw_offset();
        if (self.game_state.player.follower_link.joypad1h_last() & 8) != 0 {
            if u16::from(r2).wrapping_sub(1)
                == self.game_state.dungeon_map_display.dungmap_cur_floor()
            {
                return;
            }
            let floor = self
                .game_state
                .dungeon_map_display
                .dungmap_cur_floor()
                .wrapping_add(1);
            self.set_dungeon_map_current_floor(floor);
            scroll_draw_offset = scroll_draw_offset.wrapping_sub(0x300) & 0x0fff;
        } else {
            // $0A:E9F1 complements the low byte, then INC A twice: 1-r3.
            if (!r3).wrapping_add(2) == self.game_state.dungeon_map_display.dungmap_cur_floor_byte()
            {
                return;
            }
            let new_floor = self
                .game_state
                .dungeon_map_display
                .dungmap_cur_floor()
                .wrapping_sub(2);
            self.set_dungeon_map_current_floor(new_floor);
            scroll_draw_offset = scroll_draw_offset.wrapping_add(0x600) & 0x0fff;
        }

        self.dungeon_map_draw_floor_numbers_by_room(scroll_draw_offset, !0x1000);
        self.dungeon_map_draw_border_for_rooms(scroll_draw_offset, !0x1000);
        self.dungeon_map_draw_dungeon_layout(scroll_draw_offset as i32);
        self.increment_dungeon_map_floor_scroll_step();
        let joypad_h = self.game_state.player.follower_link.joypad1h_last();
        self.set_dungeon_map_scroll_input(u16::from(joypad_h));
        let x = usize::from((joypad_h >> 3) & 1);
        let target = self
            .game_state
            .display
            .ppu_scroll_copy
            .bg2_v_copy2()
            .wrapping_add_signed(DUNGEON_MAP_FLOOR_SCROLL_TARGET_DELTAS[x]);
        self.set_dungeon_map_scroll_target_y(target);
        if x == 0 {
            scroll_draw_offset = scroll_draw_offset.wrapping_sub(0x300) & 0x0fff;
            let floor = self
                .game_state
                .dungeon_map_display
                .dungmap_cur_floor()
                .wrapping_add(1);
            self.set_dungeon_map_current_floor(floor);
        }
        self.set_dungeon_map_scroll_draw_offset(scroll_draw_offset);
        self.set_pending_nmi_subroutine(8);
    }

    /// ROM: `DungeonMap_ScrollFloors`
    pub(super) fn dungeon_map_scroll_floors(&mut self) {
        let x = self
            .game_state
            .dungeon_map_display
            .scroll_input_direction_index();
        let marker_y = self
            .game_state
            .dungeon_map_display
            .dungmap_player_marker_y()
            .wrapping_add_signed(i16::from(DUNGEON_MAP_SCROLL_MARKER_Y_DELTAS[x]));
        self.set_dungeon_map_player_marker_y(marker_y);
        self.add_dungeon_map_marker_y_offset_signed(i16::from(
            DUNGEON_MAP_SCROLL_MARKER_Y_DELTAS[x],
        ));
        let bg2 = self
            .game_state
            .display
            .ppu_scroll_copy
            .bg2_v_copy2()
            .wrapping_add_signed(i16::from(DUNGEON_MAP_SCROLL_BG_Y_DELTAS[x]));
        self.set_bg2_y(bg2);
        if bg2
            == self
                .game_state
                .dungeon_map_display
                .dungmap_scroll_target_y()
        {
            self.clear_dungeon_map_floor_scroll_step();
        }
    }

    /// ROM: `DungeonMap_DrawSprites`
    pub(super) fn dungeon_map_draw_sprites(&mut self) {
        let dung = usize::from(self.game_state.inventory.save_progress.palace_index_x2() >> 1)
            .min(DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON.len() - 1);
        let r2 = (DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON[dung] & 0x0f) as u8;
        let floor = r2.wrapping_add(self.game_state.dungeon.stair_movement.current_floor());

        let mut spr_pos = 0usize;
        let mut r14 = 0u16;
        self.dungeon_map_draw_link_pointing(spr_pos, r2, floor);
        spr_pos += 1;
        loop {
            spr_pos = self.dungeon_map_draw_location_marker(spr_pos, r14);
            r14 = r14.wrapping_add(1);
            if spr_pos == 9 {
                break;
            }
        }
        spr_pos = self.dungeon_map_draw_blinking_indicator(spr_pos);
        spr_pos = self.dungeon_map_draw_boss_icon(spr_pos);
        let _ = self.dungeon_map_draw_floor_number_objects(spr_pos);
        self.dungeon_map_draw_floor_blinker();
    }

    /// ROM: `DungeonMap_DrawLinkPointing`
    pub(super) fn dungeon_map_draw_link_pointing(&mut self, spr_pos: usize, r2: u8, mut r3: u8) {
        let dung = usize::from(self.game_state.inventory.save_progress.palace_index_x2() >> 1)
            .min(DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON.len() - 1);
        let t5 = DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON[dung] as u8;
        if 4i8.wrapping_sub(r2 as i8) >= 0 {
            r3 = r3.wrapping_add(4u8.wrapping_sub(r2));
            let a = ((t5 >> 4) as i8).wrapping_sub(4);
            if a >= 0 {
                r3 = r3.wrapping_sub(a as u8);
            }
        }
        let y = DUNGEON_MAP_FLOOR_Y_POSITIONS[usize::from(r3)].wrapping_sub(4);
        let flags = if self.palette_swap_enabled() {
            0x30
        } else {
            0x3e
        };
        self.set_oam_plain(spr_pos, 0x19, y, 0, flags, 2);
    }

    /// ROM: `DungeonMap_DrawBlinkingIndicator`
    pub(super) fn dungeon_map_draw_blinking_indicator(&mut self, spr_pos: usize) -> usize {
        let marker_y = self
            .game_state
            .dungeon_map_display
            .dungmap_player_marker_y();
        let y = if marker_y < 256 { marker_y as u8 } else { 0xf0 }.wrapping_sub(3);
        self.set_oam_plain(
            spr_pos,
            self.game_state
                .dungeon_map_display
                .dungmap_player_marker_x_byte()
                .wrapping_sub(3),
            y,
            0x34,
            DUNGEON_MAP_PLAYER_MARKER_OAM_FLAGS
                [usize::from((self.game_state.frame.frame_counter >> 2) & 3)],
            0,
        );
        spr_pos + 1
    }

    /// ROM: `DungeonMap_DrawLocationMarker`
    pub(super) fn dungeon_map_draw_location_marker(&mut self, mut spr_pos: usize, r14: u16) -> usize {
        for i in (0..4).rev() {
            let r15 = self
                .game_state
                .dungeon_map_display
                .location_marker_base_y()
                .wrapping_add(DUNGEON_MAP_MARKER_Y_BASES[usize::from(r14)] as u8);
            let mut fr = (self.game_state.frame.frame_counter >> 2) & 1;
            let marker_y = self
                .game_state
                .dungeon_map_display
                .dungmap_player_marker_y();
            if ((marker_y.wrapping_add(1)) & 0x00f0) == u16::from(r15.wrapping_add(1))
                && marker_y < 256
            {
                fr = fr.wrapping_add(2);
            }
            let x = (self
                .game_state
                .dungeon_map_display
                .dungmap_player_marker_x()
                & 0x00f0)
                .wrapping_add_signed(i16::from(DUNGEON_MAP_LOCATION_MARKER_X_OFFSETS[i]))
                as u8;
            let y = u16::from(r15)
                .wrapping_add_signed(i16::from(DUNGEON_MAP_LOCATION_MARKER_Y_OFFSETS[i]))
                as u8;
            self.set_oam_plain(
                spr_pos,
                x,
                y,
                0,
                DUNGEON_MAP_LOCATION_MARKER_CHARS[usize::from(fr)]
                    | DUNGEON_MAP_LOCATION_MARKER_OAM_FLAGS[i],
                2,
            );
            spr_pos += 1;
        }
        spr_pos
    }

    /// ROM: `DungeonMap_DrawFloorNumberObjects`
    pub(super) fn dungeon_map_draw_floor_number_objects(&mut self, spr_pos: usize) -> usize {
        let t5 = DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON[usize::from(
            self.game_state.inventory.save_progress.palace_index_x2() >> 1,
        )
        .min(DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON.len() - 1)];
        let mut r2 = ((t5 >> 4) & 0x0f) as u8;
        let mut r3 = (t5 & 0x0f) as u8;
        let mut yv = 7u8;
        if r2.wrapping_add(r3) != 8 && r2 < 4 {
            yv = 6;
            let mut i = 3u8;
            while i != 0 && i != r2 {
                yv = yv.wrapping_sub(1);
                i = i.wrapping_sub(1);
            }
            if r3 >= 5 {
                let mut i = 5u8;
                while i != r3 && r3 != 8 {
                    yv = yv.wrapping_add(1);
                    i = i.wrapping_add(1);
                }
            }
        }

        let mut r4 = DUNGEON_MAP_FLOOR_Y_POSITIONS[usize::from(yv)].wrapping_add(1);
        r2 = r2.wrapping_sub(1);
        r3 = 0u8.wrapping_sub(r3);
        let mut pos = spr_pos;
        loop {
            let left = if (r2 as i8) < 0 {
                0x1c
            } else {
                DUNGEON_MAP_FLOOR_DIGIT_CHARS[usize::from(r2)]
            };
            let right = if (r2 as i8) < 0 {
                DUNGEON_MAP_FLOOR_DIGIT_CHARS[usize::from(r2 ^ 0xff)]
            } else {
                0x1d
            };
            self.set_oam_plain(pos, 0x30, r4, left, 0x3d, 0);
            self.set_oam_plain(pos + 1, 0x38, r4, right, 0x3d, 0);
            r4 = r4.wrapping_add(16);
            let done = r2 == r3;
            pos += 2;
            r2 = r2.wrapping_sub(1);
            if done {
                break;
            }
        }
        pos
    }

    /// ROM: `DungeonMap_DrawFloorBlinker`
    pub(super) fn dungeon_map_draw_floor_blinker(&mut self) {
        let mut floor = self.game_state.dungeon_map_display.dungmap_cur_floor_byte();
        let t5 = DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON[usize::from(
            self.game_state.inventory.save_progress.palace_index_x2() >> 1,
        )
        .min(DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON.len() - 1)] as u8;
        let mut flag = u8::from(((t5 >> 4) & 0x0f).wrapping_add(t5 & 0x0f) != 1);
        floor = floor.wrapping_sub(flag);
        let mut r0;
        let mut i = flag;
        loop {
            r0 = floor.wrapping_add(t5 & 0x0f);
            let a = 4i8.wrapping_sub((t5 & 0x0f) as i8);
            if a >= 0 {
                r0 = r0.wrapping_add(a as u8);
                let a = ((t5 >> 4) as i8).wrapping_sub(4);
                if a >= 0 {
                    r0 = r0.wrapping_sub(a as u8);
                }
            }
            floor = floor.wrapping_add(1);
            if i == 0 {
                break;
            }
            i = i.wrapping_sub(1);
        }
        if (self.game_state.frame.frame_counter & 0x10) == 0 {
            return;
        }
        let y = DUNGEON_MAP_FLOOR_Y_POSITIONS[usize::from(r0)].wrapping_sub(4);
        loop {
            let mut x = 40u8;
            let mut spr_pos =
                0x40 + usize::from(DUNGEON_MAP_FLOOR_BLINKER_SPRITE_OFFSETS[usize::from(flag)]);
            for i in (0..4).rev() {
                let t = 0x3d | if i != 0 { 0 } else { 0x40 };
                self.set_oam_plain(
                    spr_pos,
                    x,
                    y.wrapping_add(flag.wrapping_mul(16)),
                    DUNGEON_MAP_FLOOR_BLINKER_CHARS[i],
                    t,
                    0,
                );
                self.set_oam_plain(
                    spr_pos + 4,
                    x,
                    y.wrapping_add(flag.wrapping_mul(16)).wrapping_add(8),
                    DUNGEON_MAP_FLOOR_BLINKER_CHARS[i],
                    t | 0x80,
                    0,
                );
                x = x.wrapping_add(8);
                spr_pos += 1;
            }
            if flag == 0 {
                break;
            }
            flag = flag.wrapping_sub(1);
        }
    }

    /// ROM: `DungeonMap_DrawBossIcon`
    pub(super) fn dungeon_map_draw_boss_icon(&mut self, spr_pos: usize) -> usize {
        let dung = usize::from(self.game_state.inventory.save_progress.palace_index_x2() >> 1)
            .min(DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON.len() - 1);
        if (self.saved_room_flags(usize::from(DUNGEON_MAP_BOSS_ROOM_BY_DUNGEON[dung])) & 0x0800)
            != 0
            || !self
                .game_state
                .inventory
                .player_resources
                .has_compass_mask(DUNG_MAP_UPPER_BITMASKS[dung & 0x0f])
            || DUNGEON_MAP_BOSS_FLOOR_OFFSETS[dung] < 0
        {
            return spr_pos;
        }
        let spr_pos = self.dungeon_map_draw_boss_icon_by_floor(spr_pos);
        if (self.game_state.frame.frame_counter & 0x0f) >= 10 {
            return spr_pos;
        }
        let xy = DUNGEON_MAP_BOSS_ICON_XY_BY_DUNGEON[dung];
        let x = (xy >> 8)
            .wrapping_add(self.game_state.dungeon_map_display.marker_x_offset())
            .wrapping_add(0x90) as u8;
        let marker_y_offset = self.game_state.dungeon_map_display.marker_y_offset();
        let y = if marker_y_offset < 256 {
            xy.wrapping_add(marker_y_offset) as u8
        } else {
            0xf0
        };
        self.set_oam_plain(spr_pos, x, y, 0x31, 0x33, 0);
        spr_pos + 1
    }

    /// ROM: `DungeonMap_DrawBossIconByFloor`
    pub(super) fn dungeon_map_draw_boss_icon_by_floor(&mut self, spr_pos: usize) -> usize {
        let dung = usize::from(self.game_state.inventory.save_progress.palace_index_x2() >> 1)
            .min(DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON.len() - 1);
        let t5 = DUNGEON_MAP_FLOOR_RANGE_BY_DUNGEON[dung] as u8;
        let r2 = t5 & 0x0f;
        let mut r3 = r2.wrapping_add(DUNGEON_MAP_BOSS_FLOOR_OFFSETS[dung] as u8);
        if 4i8.wrapping_sub(r2 as i8) >= 0 {
            r3 = r3.wrapping_add(4u8.wrapping_sub(r2));
            let a = ((t5 >> 4) as i8).wrapping_sub(4);
            if a >= 0 {
                r3 = r3.wrapping_sub(a as u8);
            }
        }
        if (self.game_state.frame.frame_counter & 0x0f) >= 10 {
            return spr_pos;
        }
        self.set_oam_plain(
            spr_pos,
            0x4c,
            DUNGEON_MAP_FLOOR_Y_POSITIONS[usize::from(r3)],
            0x31,
            0x33,
            0,
        );
        spr_pos + 1
    }

    /// ROM: `DungeonMap_RecoverGFX`
    pub(super) fn dungeon_map_recover_gfx(&mut self) {
        let hdmaen_bak = self.game_state.display.hdma_enable_mask;
        self.clear_hdma_enable_mask();
        self.erase_tile_maps_normal();

        let main_screen_layers = self.game_state.display.ppu_scroll_copy.mapbak_tm();
        let sub_screen_layers = self.game_state.display.ppu_scroll_copy.mapbak_ts();
        self.set_main_screen_layers(main_screen_layers);
        self.set_sub_screen_layers(sub_screen_layers);
        let main_tile_theme = self
            .game_state
            .display
            .ppu_scroll_copy
            .mapbak_main_tile_theme_index();
        self.game_state.world.palette_theme
            .set_main_tile_theme_index(main_tile_theme);
        let graphics_index = self
            .game_state
            .display
            .ppu_scroll_copy
            .mapbak_sprite_graphics_index();
        self.sprite_system_mut().set_graphics_index(graphics_index);
        let aux_tile_theme = self
            .game_state
            .display
            .ppu_scroll_copy
            .mapbak_aux_tile_theme_index();
        self.game_state.world.palette_theme
            .set_aux_tile_theme_index(aux_tile_theme);

        self.InitializeTilesets();
        self.clear_overworld_aux_or_main_offset();
        self.set_hud_palette(0);
        self.hud_rebuild();

        self.clear_screen_transition();
        self.game_state.dungeon.room_load.clear_quadrant_upload_index();
        for _ in 0..4 {
            self.water_flood_build_one_quadrant_for_vram();
            self.upload_tilemap_now();
            self.dungeon_prepare_next_room_quadrant_upload();
            self.upload_tilemap_now();
        }
        assert_eq!(self.game_state.dungeon.room_load.quadrant_upload_index(), 0x10);

        self.clear_pending_nmi_subroutine();
        self.set_subsubmodule(0);
        self.set_hdma_enable_mask(hdmaen_bak);
        let mapbak_palette = self
            .game_state
            .display
            .palette_buffer
            .overworld_palette_backup()
            .to_vec();
        self.copy_main_full_from_tagged(
            &mapbak_palette,
            crate::game_state::PaletteSliceSource::MirrorBank(zelda3_palette::Bank::Backup),
        );
        let fixed_color_plusminus = self.game_state.dungeon.room_effects.fixed_color_plusminus();
        self.or_fixed_color_red(fixed_color_plusminus);
        self.or_fixed_color_green(fixed_color_plusminus);
        self.or_fixed_color_blue(fixed_color_plusminus);

        self.set_sound_effect_2(16);
        self.set_music_control(0xf3);
        self.RecoverPegGFXFromMapping();
        self.increment_cgram_update_flag();
        self.increment_overworld_map_state();
        self.set_screen_brightness(0);
        self.clear_core_update_disable_flag();
    }

    pub(super) fn ToggleStarTilesAndAdvance(&mut self) {
        self.ResetStarTileGraphics();
        self.increment_overworld_map_state();
    }

    /// ROM: `DungMap_4`
    pub(super) fn dung_map_4(&mut self) {
        let scroll_target = self
            .game_state
            .dungeon_map_display
            .dungmap_scroll_target_y();
        let y = self
            .game_state
            .display
            .ppu_scroll_copy
            .bg2_v_copy2()
            .wrapping_add(scroll_target);
        self.set_bg2_y(y);
        let marker_y = self
            .game_state
            .dungeon_map_display
            .dungmap_player_marker_y()
            .wrapping_sub(scroll_target);
        self.set_dungeon_map_player_marker_y(marker_y);
        let new_row = self.decrement_bottle_menu_row();
        if new_row == 0 {
            let overworld_map_state = self.overworld_map_state().wrapping_sub(1);
            self.set_overworld_map_state(overworld_map_state);
        }
    }

    /// ROM: `DungMap_LightenUpMap`
    pub(super) fn dung_map_lighten_up_map(&mut self) {
        self.increment_screen_brightness();
        if self.game_state.display.screen_brightness == 0x0f {
            self.increment_overworld_map_state();
        }
    }

    /// ROM: `DungMap_Backup`
    pub(super) fn dung_map_backup(&mut self) {
        self.decrement_screen_brightness();
        if self.game_state.display.screen_brightness != 0 {
            return;
        }
        self.set_mosaic_copy(3);
        let hdmaen = self.game_state.display.hdma_enable_mask;
        self.set_mapbak_hdmaen(hdmaen);
        self.EnableForceBlank();
        self.increment_overworld_map_state();
        self.clear_dungeon_map_init_state();
        self.set_fixed_color_red(0x20);
        self.set_fixed_color_green(0x40);
        self.set_fixed_color_blue(0x80);
        self.follower_link_state_mut()
            .set_link_dma_graphics_index_word(0x0250);
        let palette = self
            .game_state
            .display
            .palette_buffer
            .main_full_slice()
            .to_vec();
        self.backup_overworld_palette_from_tagged(
            &palette,
            crate::game_state::PaletteSliceSource::MirrorBank(zelda3_palette::Bank::Main),
        );
        let bg1_x_offset = self.game_state.world.scroll.bg1_x_offset();
        let bg1_y_offset = self.game_state.world.scroll.bg1_y_offset();
        self.set_mapbak_bg1_x_offset(bg1_x_offset);
        self.set_mapbak_bg1_y_offset(bg1_y_offset);
        self.set_bg1_x_offset(0);
        self.set_bg1_y_offset(0);
        let bg1hofs = self.game_state.display.ppu_scroll_copy.bg1_h_copy2();
        let bg2hofs = self.game_state.display.ppu_scroll_copy.bg2_h_copy2();
        let bg1vofs = self.game_state.display.ppu_scroll_copy.bg1_v_copy2();
        let bg2vofs = self.game_state.display.ppu_scroll_copy.bg2_v_copy2();
        self.set_map_backup_scrolls(bg1hofs, bg2hofs, bg1vofs, bg2vofs);
        self.set_bg1_x(0);
        self.set_bg1_y(0);
        self.set_bg2_x(0);
        self.set_bg2_y(0);
        self.set_bg3_h_copy2(0);
        self.set_bg3_v_copy2(0);
        let cgwsel = self
            .game_state
            .display
            .palette_filter
            .color_window_and_math_word();
        self.set_mapbak_cgwsel_word(cgwsel);
        self.set_color_window_selection(0x02);
        self.set_color_math_control(0x20);
        self.fill_messaging_render_buffer_word_range(0, 2048, 0x0300);
        self.set_sound_effect_2(16);
        self.set_music_control(0xf2);
    }

    /// ROM: `DungMap_FadeMapToBlack`
    pub(super) fn dung_map_fade_map_to_black(&mut self) {
        self.decrement_screen_brightness();
        if self.game_state.display.screen_brightness != 0 {
            return;
        }
        self.EnableForceBlank();
        self.increment_overworld_map_state();
        let cgwsel = self.game_state.display.ppu_scroll_copy.mapbak_cgwsel_word();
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
        self.set_color_window_and_math_word(cgwsel);
        self.set_bg1_x(bg1hofs);
        self.set_bg2_x(bg2hofs);
        self.set_bg1_y(bg1vofs);
        self.set_bg2_y(bg2vofs);
        self.set_bg3_v_copy2(0);
        self.set_bg3_h_copy2(0);
        let bg1_x_offset = self
            .game_state
            .display
            .ppu_scroll_copy
            .mapbak_bg1_x_offset();
        let bg1_y_offset = self
            .game_state
            .display
            .ppu_scroll_copy
            .mapbak_bg1_y_offset();
        self.set_bg1_x_offset(bg1_x_offset);
        self.set_bg1_y_offset(bg1_y_offset);
        self.increment_cgram_update_flag();
    }

    /// ROM: `DungMap_RestoreOld`
    pub(super) fn dung_map_restore_old(&mut self) {
        self.OrientLampLightCone();
        self.increment_screen_brightness();
        if self.game_state.display.screen_brightness != 0x0f {
            return;
        }
        let saved_module = self.game_state.frame.saved_module_for_menu;
        self.set_main_module(saved_module);
        self.set_submodule(0);
        self.set_overworld_map_state(0);
        self.set_subsubmodule(0);
        self.set_screen_brightness(0x0f);
        let hdma_enable_mask = self.game_state.display.ppu_scroll_copy.mapbak_hdmaen();
        self.set_hdma_enable_mask(hdma_enable_mask);
    }

    /// ROM: `Death_InitializeGameOverLetters`
    pub(super) fn death_initialize_game_over_letters(&mut self) {
        self.game_state.minigame.set_flag_boomerang_in_place(0);
        for i in 0..8 {
            self.ancilla_slot_view_mut(i).set_x(0xb0);
        }
        self.ancilla_slot_view_mut(0).set_ancilla_type(1);
        self.messaging_state_mut().set_game_over_letter_cursor(6);
    }

    pub(super) fn CopySaveToWRAM(&mut self) {
        let k = 0x0f;
        self.clear_bird_travel_destination(k);
        self.clear_bird_travel_stop_status(k);

        let save_offset = self.game_state.save_load_transfer.source_offset_usize();
        if save_offset + 0x500 <= self.sram.len() {
            let save = self.sram[save_offset..save_offset + 0x500].to_vec();
            self.replace_live_save(&save);
        }

        self.set_bg_tile_animation_countdown(7);
        self.follower_link_state_mut()
            .reset_link_dma_animation_cycle(7);
        self.set_message_dma_destination_address(0x6040);
        self.set_message_dma_tile_base(0x4841);
        self.set_message_dma_tile_limit(0x007f);
        self.set_message_dma_tile_sentinel(0xffff);
        if self
            .game_state
            .enhanced_features
            .has(SAVE_LOAD_MISC_BUG_FIXES_FLAG)
        {
            self.clear_mosaic_level();
        }

        self.game_state.inventory.save_progress.request_post_message_refresh();
        self.set_main_module(5);
        self.set_submodule(0);
        self.set_which_entrance(0);
        self.clear_core_update_disable_flag();
        self.set_hud_palette(0);
    }

    pub(super) fn RenderText(&mut self) {
        match self.game_state.messaging.runtime.module() {
            0 => self.text_initialize(),
            1 => self.text_render(),
            2 => self.render_text_post_death_save_options(),
            _ => {}
        }
    }

    /// ROM: `RenderText_PostDeathSaveOptions`
    pub(super) fn render_text_post_death_save_options(&mut self) {
        self.game_state.messaging.dialogue_message_index.set_value(3);
        self.text_initialize_init_module_state_loop();
        self.messaging_state_mut().set_text_msgbox_topleft(0x61e8);
        self.messaging_state_mut().set_text_render_state(2);
        for _ in 0..5 {
            self.text_render();
        }
    }

    /// ROM: `Text_Initialize`
    pub(super) fn text_initialize(&mut self) {
        if self.game_state.frame.main_module == 20 {
            self.ResetHUDPalettes4and5();
        }
        self.attract_decompress_story_gfx();
        self.text_initialize_init_module_state_loop();
    }

    /// ROM: `Text_Initialize_initModuleStateLoop`
    pub(super) fn text_initialize_init_module_state_loop(&mut self) {
        self.clear_bg3_vwf_glyph_runs();
        for (i, &byte) in TEXT_INITIALIZATION_DATA.iter().enumerate() {
            self.messaging_state_mut()
                .initialize_msgbox_byte(i as u8, byte);
        }
        self.text_init_vwf_state();

        let link_y = self.game_state.player.follower_link.y();
        let scroll_y = self.game_state.display.ppu_scroll_copy.bg2_v_copy2();
        let pos_idx = usize::from(link_y.wrapping_sub(scroll_y) < 0x78);
        self.messaging_state_mut()
            .set_text_msgbox_topleft(TEXT_POSITIONS[pos_idx]);
        self.messaging_state_mut()
            .set_text_tilemap_cur((0x387f & 0xff00) | 0x0180);

        self.text_load_character_buffer();

        // Clear the VWF message render buffer (0x000..0x7e0 = 1008 words).
        self.fill_messaging_render_buffer_word_range(0, 0x7e0 / 2, 0);
        self.messaging_state_mut().clear_dialogue_msg_read_pos();
        self.set_pending_nmi_subroutine(2);
        self.set_core_update_disable_flag(2);
    }

    /// ROM: `Text_InitVwfState`
    pub(super) fn text_init_vwf_state(&mut self) {
        self.set_vwf_current_line(0);
        self.clear_vwf_next_line_request();
        self.clear_vwf_glyph_cursor();
        self.set_vwf_line_render_offset(0);
    }

    fn text_decode_cmd(&self, a: u8, next: Option<u8>) -> (u8, u8, bool) {
        let decoded = crate::dialogue_ir::decode_dialogue_byte(self.dialogue_flags, a, next);
        (decoded.param, decoded.command, decoded.multibyte)
    }

    /// ROM: `Text_LoadCharacterBuffer`
    pub(super) fn text_load_character_buffer(&mut self) {
        let Some(dialogue_blk) = self.asset_memblk(94, self.dialogue_blk_index) else {
            return;
        };
        let dictionary = find_index_in_memblk(dialogue_blk, 0).ptr.to_vec();
        let dialogue = find_index_in_memblk(dialogue_blk, 1).ptr.to_vec();
        let text_index = self.game_state.messaging.dialogue_message_index.value() as usize;
        let text_str = find_index_in_memblk(MemBlk { ptr: &dialogue }, text_index)
            .ptr
            .to_vec();

        let mut src = 0usize;
        let mut decoded = Vec::new();
        // C's Text_WritePlayerName writes all 6 name chars (including trailing 0x59 blanks)
        // to the buffer, then returns a pointer advanced by only the effective length
        // (trimming trailing blanks). Subsequent text overwrites from effective_len onward,
        // leaving any blanks beyond that position in the buffer. Track each NAME command's
        // full 6-byte end so any trailing blanks not overwritten by later text are preserved.
        let mut name_full_ends = Vec::new();
        while src < text_str.len() {
            let c = text_str[src];
            src += 1;
            if c >= TEXT_DICT_BASE {
                let blk = find_index_in_memblk(
                    MemBlk { ptr: &dictionary },
                    (c - TEXT_DICT_BASE) as usize,
                );
                decoded.extend_from_slice(blk.ptr);
                continue;
            }
            let (param, cmd, multibyte) = self.text_decode_cmd(c, text_str.get(src).copied());
            match cmd {
                TEXT_CMD_NAME => {
                    let mut name = Vec::with_capacity(6);
                    let effective_len = self.text_write_player_name_vec_full(&mut name);
                    let full_end = decoded.len() + 6;
                    decoded.extend_from_slice(&name[..effective_len]);
                    name_full_ends.push(full_end);
                }
                TEXT_CMD_WINDOW => self.messaging_state_mut().set_text_render_state(param),
                TEXT_CMD_NUMBER => {
                    let v = self
                        .game_state
                        .messaging
                        .dialogue_number
                        .packed_digits((param >> 1) as usize);
                    decoded.push(0x34 + if param & 1 != 0 { v >> 4 } else { v & 0x0f });
                }
                TEXT_CMD_POSITION => {
                    self.messaging_state_mut()
                        .set_text_msgbox_topleft(TEXT_POSITIONS[param as usize & 1]);
                }
                TEXT_CMD_COLOR => {
                    let value = ((0x387f & 0xe300) | 0x180) | (((param as u16) << 10) & 0x3c00);
                    self.messaging_state_mut().set_text_tilemap_cur(value);
                }
                _ => {
                    decoded.push(c);
                    if multibyte {
                        if let Some(next) = text_str.get(src) {
                            decoded.push(*next);
                        }
                    }
                }
            }
            if multibyte {
                src += 1;
            }
        }
        let output_cursor = decoded.len();
        decoded.push(0x7f);
        for full_end in name_full_ends {
            let leftover = full_end.saturating_sub(decoded.len());
            decoded.extend(std::iter::repeat_n(0x59, leftover));
        }
        self.messaging_text_mut().load_decoded_dialogue(&decoded);
        self.messaging_state_mut()
            .set_dialogue_msg_read_pos(output_cursor as u16);
    }

    fn reset_choice_text_cursors(&mut self) {
        self.messaging_state_mut().clear_dialogue_msg_read_pos();
    }

    /// Build the 6-char player name buffer from SRAM (all 6 entries, including trailing 0x59
    /// blanks). Returns the effective length (trailing blanks trimmed) so the caller can
    /// replicate C's behaviour: C writes all 6 chars at p[0..6] then returns p+effective_len.
    fn text_write_player_name_vec_full(&self, decoded: &mut Vec<u8>) -> usize {
        let slot = self.selected_save_slot_byte();
        let offs = (((slot >> 1) as isize) - 1) * 0x500;
        let start = 0x3d9isize + offs;
        let mut name = [0u8; 6];
        for (i, ch) in name.iter_mut().enumerate() {
            let p = start + (i as isize) * 2;
            let a = if p >= 0 && (p as usize) + 1 < self.sram.len() {
                read_le_u16(&self.sram, p as usize)
            } else {
                0
            };
            *ch = self.text_filter_player_name_characters((a & 0x0f | (a >> 1) & 0xf0) as u8);
        }
        decoded.extend_from_slice(&name);
        let mut effective_len = name.len();
        while effective_len != 0 && name[effective_len - 1] == 0x59 {
            effective_len -= 1;
        }
        effective_len
    }

    pub(crate) fn text_write_player_name_vec(&self, decoded: &mut Vec<u8>) {
        let slot = self.selected_save_slot_byte();
        let offs = (((slot >> 1) as isize) - 1) * 0x500;
        let start = 0x3d9isize + offs;
        let mut name = [0u8; 6];
        for (i, ch) in name.iter_mut().enumerate() {
            let p = start + (i as isize) * 2;
            let a = if p >= 0 && (p as usize) + 1 < self.sram.len() {
                read_le_u16(&self.sram, p as usize)
            } else {
                0
            };
            *ch = self.text_filter_player_name_characters((a & 0x0f | (a >> 1) & 0xf0) as u8);
        }
        let mut len = name.len();
        while len != 0 && name[len - 1] == 0x59 {
            len -= 1;
        }
        decoded.extend_from_slice(&name[..len]);
    }

    /// ROM: `Text_FilterPlayerNameCharacters`
    pub(super) fn text_filter_player_name_characters(&self, mut a: u8) -> u8 {
        if a >= 0x5f {
            if a >= 0x76 {
                a = a.wrapping_sub(0x42);
            } else if a == 0x5f {
                a = 8;
            } else if a == 0x60 {
                a = 0x22;
            } else if a == 0x61 {
                a = 0x3e;
            }
        }
        a
    }

    /// ROM: `Text_Render`
    pub(super) fn text_render(&mut self) {
        match self.game_state.messaging.runtime.text_render_state() {
            0 => self.render_text_draw_border(),
            1 => self.render_text_draw_border_incremental(),
            2 => self.render_text_draw_character_tilemap(),
            3 => self.render_text_draw_message_characters_and_complete_call(),
            4 => self.render_text_draw_finish(),
            _ => {}
        }
    }

    /// ROM: `RenderText_Draw_Border`
    pub(super) fn render_text_draw_border(&mut self) {
        self.render_text_draw_border_initialize();
        let mut d = self.render_text_draw_border_row(0x1002, 0);
        for _ in 0..6 {
            d = self.render_text_draw_border_row(d, 6);
        }
        self.render_text_draw_border_row(d, 12);
        self.set_bg_vram_load_mode(1);
        self.messaging_state_mut().set_text_render_state(2);
    }

    /// ROM: `RenderText_Draw_BorderIncremental`
    pub(super) fn render_text_draw_border_incremental(&mut self) {
        self.set_bg_vram_load_mode(1);
        let mut a = self.game_state.messaging.runtime.text_incremental_state();
        let d = 0x1002;
        if a != 0 {
            a = if a < 7 { 1 } else { 2 };
        }
        match a {
            0 => {
                self.render_text_draw_border_initialize();
                self.render_text_draw_border_row(d, 0);
                self.messaging_state_mut()
                    .increment_text_incremental_state();
            }
            1 => {
                self.render_text_draw_border_row(d, 6);
                self.messaging_state_mut()
                    .increment_text_incremental_state();
            }
            2 => {
                self.messaging_state_mut().set_text_render_state(2);
                self.render_text_draw_border_row(d, 12);
                self.messaging_state_mut()
                    .increment_text_incremental_state();
            }
            _ => {}
        }
    }

    /// ROM: `RenderText_Draw_CharacterTilemap`
    pub(super) fn render_text_draw_character_tilemap(&mut self) {
        self.text_build_character_tilemap();
    }

    /// ROM: `RenderText_Draw_MessageCharacters`
    pub(super) fn render_text_draw_message_characters_and_complete_call(&mut self) {
        self.render_text_draw_message_characters();
        self.finish_dialogue_character_render_call();
    }

    pub(super) fn finish_dialogue_character_render_call(&mut self) {
        self.set_pending_nmi_subroutine(2);
        self.set_core_update_disable_flag(2);
    }

    fn render_text_draw_message_characters(&mut self) {
        loop {
            let read_pos = self.game_state.messaging.runtime.dialogue_msg_read_pos() as usize;
            let c = self.game_state.messaging.decoded_text.byte(read_pos);
            let (param, cmd, multibyte) = self.text_decode_cmd(
                c,
                self.game_state.messaging.decoded_text.next_byte(read_pos),
            );
            let mut command_done = false;
            let mut restart_if_zero_speed = false;
            match cmd {
                TEXT_CMD_IS_LETTER => {
                    if self.game_state.messaging.runtime.vwf_line_speed_cur() >= 2 {
                        self.messaging_state_mut().decrement_vwf_line_speed_cur();
                    } else {
                        let fast_forward =
                            self.game_state.messaging.runtime.vwf_line_speed_cur() == 0;
                        self.render_vwf_glyph(param, read_pos as u16);
                        command_done = true;
                        if fast_forward {
                            restart_if_zero_speed = true;
                        }
                    }
                }
                TEXT_CMD_NEXT_PIC => {
                    if self.game_state.frame.main_module == 20 {
                        self.PaletteFilterHistory();
                        command_done = self.game_state.display.palette_filter.countdown() == 0;
                    } else {
                        command_done = true;
                    }
                }
                TEXT_CMD_SCROLL_SPD => {
                    self.messaging_state_mut().set_dialogue_scroll_speed(param);
                    command_done = true;
                }
                TEXT_CMD_SCROLL => {
                    let group =
                        u16::from(self.game_state.messaging.runtime.dialogue_scroll_speed()) + 1;
                    if group == 5 {
                        let pixels = self.pacing.begin_dialogue_scroll();
                        let done = self.render_text_scroll_pixels(pixels);
                        if done {
                            self.pacing.clear_dialogue_scroll();
                            command_done = true;
                        }
                    } else {
                        command_done = self.render_text_scroll_pixels(group);
                    }
                }
                TEXT_CMD_1 | TEXT_CMD_2 | TEXT_CMD_3 => {
                    let idx = (cmd - TEXT_CMD_1) as usize;
                    self.set_vwf_current_line(VWF_ROW_POSITIONS[idx]);
                    self.request_vwf_next_line(1);
                    command_done = true;
                }
                TEXT_CMD_WAIT => {
                    let b_held = self.game_state.player.follower_link.joypad1l_last() & 0x80 != 0;
                    let wait = if b_held {
                        1
                    } else {
                        self.game_state.messaging.runtime.text_wait_countdown()
                    };
                    match wait {
                        0 => self.messaging_state_mut().set_text_wait_countdown(
                            TEXT_WAIT_DURATIONS[param as usize].wrapping_sub(1),
                        ),
                        1 => {
                            self.messaging_state_mut().clear_text_wait_countdown();
                            command_done = true;
                        }
                        _ => self
                            .messaging_state_mut()
                            .set_text_wait_countdown(wait.wrapping_sub(1)),
                    }
                }
                TEXT_CMD_SOUND => {
                    self.set_sound_effect_2(param);
                    command_done = true;
                }
                TEXT_CMD_SPEED => {
                    self.messaging_state_mut().set_vwf_line_speed(param);
                    self.messaging_state_mut().set_vwf_line_speed_cur(param);
                    command_done = true;
                }
                TEXT_CMD_CHOOSE => self.render_text_draw_choose2_low_or3(),
                TEXT_CMD_ITEM => self.render_text_draw_choose_item(),
                TEXT_CMD_SELCHG => self.render_text_draw_choose2_hi_or3(),
                TEXT_CMD_CHOOSE3 => self.render_text_draw_choose3(),
                TEXT_CMD_CHOOSE2 => self.render_text_draw_choose1_or2(),
                TEXT_CMD_WAITKEY | TEXT_CMD_END_MESSAGE => {
                    if self.game_state.messaging.runtime.text_wait_countdown2() != 0 {
                        self.messaging_state_mut().decrement_text_wait_countdown2();
                        if self.game_state.messaging.runtime.text_wait_countdown2() == 1 {
                            self.set_sound_effect_2(36);
                        }
                    } else if (self.game_state.player.follower_link.filtered_joypad_h()
                        | self.game_state.player.follower_link.filtered_joypad_l())
                        & if cmd == TEXT_CMD_WAITKEY { 0xc0 } else { 0xff }
                        != 0
                    {
                        self.messaging_state_mut().set_text_wait_countdown2(28);
                        command_done = cmd == TEXT_CMD_WAITKEY;
                        if cmd == TEXT_CMD_END_MESSAGE {
                            self.messaging_state_mut().set_text_render_state(4);
                        }
                    }
                }
                _ => {
                    panic!("RenderText_Draw_MessageCharacters unsupported cmd {cmd} param {param}")
                }
            }
            if command_done {
                self.messaging_state_mut().set_dialogue_msg_read_pos(
                    (read_pos as u16).wrapping_add(1 + u16::from(multibyte)),
                );
            }
            if !restart_if_zero_speed {
                break;
            }
        }
    }

    /// ROM: `RenderText_Draw_Finish`
    pub(super) fn render_text_draw_finish(&mut self) {
        self.render_text_draw_border_initialize();
        let top_left = self.game_state.messaging.runtime.text_msgbox_topleft_copy();
        self.write_vram_upload_buffer_word(0, top_left.swap_bytes());
        self.write_vram_upload_buffer_word(2, 0x2e42);
        self.write_vram_upload_buffer_word(4, 0x387f);
        self.write_vram_upload_buffer_word(6, 0xffff);
        self.set_bg_vram_load_mode(1);
        self.messaging_state_mut().clear_module();
        self.set_submodule(0);
        let saved_module = self.game_state.frame.saved_module_for_menu;
        self.set_main_module(saved_module);
    }

    fn render_vwf_glyph(&mut self, c: u8, dialogue_offset: u16) {
        if c != 0x59 {
            self.set_sound_effect_2(12);
        }
        let speed = self.game_state.messaging.runtime.vwf_line_speed();
        self.messaging_state_mut().set_vwf_line_speed_cur(speed);
        if self.game_state.messaging.vwf_render.next_line_requested() != 0 {
            let line = (self.game_state.messaging.vwf_render.current_line() >> 1) as usize;
            self.set_vwf_line_render_offset(VWF_RENDER_CHARACTER_RENDER_POS[line]);
            self.set_vwf_glyph_cursor(VWF_RENDER_CHARACTER_LINE_POSITIONS[line]);
            self.clear_vwf_next_line_request();
        }
        let Some(dialogue_font) = self.asset_memblk(95, self.dialogue_font_blk_index) else {
            return;
        };
        let font_data = find_index_in_memblk(dialogue_font, 0).ptr.to_vec();
        let widths = find_index_in_memblk(dialogue_font, 1).ptr.to_vec();
        let width = widths.get(c as usize).copied().unwrap_or(0);
        assert!(width <= 8);

        let i = self.game_state.messaging.vwf_render.glyph_cursor_usize();
        let arrval = self.vwf_glyph_advance_prefix_sum(i);
        self.set_vwf_next_glyph_advance_prefix_sum(i, arrval.wrapping_add(width));
        self.increment_vwf_glyph_cursor();

        let r10 = ((c as usize & 0x70) * 2) + (c as usize & 0x0f);
        let r0 = arrval as usize * 2;
        let line_ptr = self.game_state.messaging.vwf_render.line_render_offset() as usize;
        self.record_bg3_vwf_glyph_run(c, arrval, line_ptr, width, dialogue_offset);
        self.messaging_vwf_render_half(&font_data, r10, r0, line_ptr, width);
        self.messaging_vwf_render_half(&font_data, r10 + 16, r0, line_ptr + 0x150, width);
    }

    fn messaging_vwf_render_half(
        &mut self,
        font_data: &[u8],
        r10: usize,
        r0: usize,
        line_ptr: usize,
        width: u8,
    ) {
        let mut src = r10 * 16;
        for i in (0..16).step_by(2) {
            if src + 1 >= font_data.len() {
                return;
            }
            let mut r4 = u16::from_le_bytes([font_data[src], font_data[src + 1]]);
            src += 2;
            let y_base = r0 + line_ptr;
            let mut x = (y_base & 0xff0) + i;
            let mut y = (y_base >> 1) & 7;
            let mut r3 = width;
            while r3 != 0 {
                if r4 & 0x0080 != 0 {
                    self.xor_messaging_render_buffer_mask(x, VWF_RENDER_CHARACTER_SET_MASKS[y]);
                } else {
                    self.clear_messaging_render_buffer_mask(x, VWF_RENDER_CHARACTER_SET_MASKS[y]);
                }
                if r4 & 0x8000 != 0 {
                    self.xor_messaging_render_buffer_mask(x + 1, VWF_RENDER_CHARACTER_SET_MASKS[y]);
                } else {
                    self.clear_messaging_render_buffer_mask(
                        x + 1,
                        VWF_RENDER_CHARACTER_SET_MASKS[y],
                    );
                }
                r4 = (r4 & !0x8080) << 1;
                r3 -= 1;
                y += 1;
                if y == 8 {
                    break;
                }
            }
            x += 16;
            if r4 != 0 {
                self.set_messaging_render_buffer_word_at_byte_offset(x, r4);
            }
        }
    }

    /// ROM: `RenderText_Draw_Choose2LowOr3`
    pub(super) fn render_text_draw_choose2_low_or3(&mut self) {
        self.render_text_draw_choose2(1);
    }

    /// ROM: `RenderText_Draw_ChooseItem`
    pub(super) fn render_text_draw_choose_item(&mut self) {
        if self.game_state.messaging.runtime.text_wait_countdown2() != 0 {
            self.messaging_state_mut().decrement_text_wait_countdown2();
            if self.game_state.messaging.runtime.text_wait_countdown2() == 1 {
                self.render_text_find_y_button_item_next();
            }
        } else if (self.game_state.player.follower_link.filtered_joypad_h()
            | self.game_state.player.follower_link.filtered_joypad_l())
            & 0xc0
            != 0
        {
            self.messaging_state_mut().set_text_render_state(4);
        } else {
            if self.game_state.player.follower_link.filtered_joypad_h() & 5 != 0 {
                self.game_state.messaging.multiselect_choice.increment_value();
            } else if self.game_state.player.follower_link.filtered_joypad_h() & 10 != 0 {
                self.game_state.messaging.multiselect_choice.decrement_value();
                self.render_text_find_y_button_item_previous();
                self.render_text_refresh();
                return;
            }
            self.render_text_find_y_button_item_next();
            self.render_text_refresh();
        }
    }

    /// ROM: `RenderText_FindYItem_Previous`
    pub(super) fn render_text_find_y_button_item_previous(&mut self) {
        loop {
            let mut x = self.multiselect_choice().value();
            if (x as i8) < 0 {
                self.game_state.messaging.multiselect_choice.set_value(31);
                x = 31;
            }
            if x != 15
                && (self.read_wram_byte(LINK_ITEM_BOW + x as usize) != 0
                    || (x == 32 && self.read_wram_byte(LINK_ITEM_BOW + x as usize + 1) != 0))
            {
                break;
            }
            self.game_state.messaging.multiselect_choice.decrement_value();
        }
        self.render_text_draw_selected_y_button_item();
    }

    /// ROM: `RenderText_FindYItem_Next`
    pub(super) fn render_text_find_y_button_item_next(&mut self) {
        loop {
            let mut x = self.multiselect_choice().value();
            if x >= 32 {
                self.game_state.messaging.multiselect_choice.set_value(0);
                x = 0;
            }
            if x != 15
                && (self.read_wram_byte(LINK_ITEM_BOW + x as usize) != 0
                    || (x == 32 && self.read_wram_byte(LINK_ITEM_BOW + x as usize + 1) != 0))
            {
                break;
            }
            self.game_state.messaging.multiselect_choice.increment_value();
        }
        self.render_text_draw_selected_y_button_item();
    }

    /// ROM: `RenderText_DrawSelectedYItem`
    pub(super) fn render_text_draw_selected_y_button_item(&mut self) {
        let item = self.multiselect_choice().value();
        let variant = if item == 3 || item == 32 {
            1
        } else {
            self.read_wram_byte(LINK_ITEM_BOW + item as usize) as usize
        };
        let p = self.hud_get_item_box_table(item)[variant];
        self.set_vwf_tile_word_at_byte_offset(0x0c2, p[0]);
        self.set_vwf_tile_word_at_byte_offset(0x0c4, p[1]);
        self.set_vwf_tile_word_at_byte_offset(0x0ec, p[2]);
        self.set_vwf_tile_word_at_byte_offset(0x0ee, p[3]);
    }

    /// ROM: `RenderText_Draw_Choose2HiOr3`
    pub(super) fn render_text_draw_choose2_hi_or3(&mut self) {
        self.render_text_draw_choose2(11);
    }

    /// ROM: `RenderText_Draw_Choose2`
    fn render_text_draw_choose2(&mut self, message_base: u16) {
        if self.game_state.messaging.runtime.text_wait_countdown2() != 0 {
            self.messaging_state_mut().decrement_text_wait_countdown2();
            if self.game_state.messaging.runtime.text_wait_countdown2() == 1 {
                self.set_sound_effect_2(36);
            }
        } else if (self.game_state.player.follower_link.filtered_joypad_h()
            | self.game_state.player.follower_link.filtered_joypad_l())
            & 0xc0
            != 0
        {
            self.set_sound_effect_1(43);
            self.messaging_state_mut().set_text_render_state(4);
        } else if self.game_state.player.follower_link.filtered_joypad_h() & 12 != 0 {
            let t = if self.game_state.player.follower_link.filtered_joypad_h() & 8 != 0 {
                0
            } else {
                1
            };
            if self.multiselect_choice().value() == t {
                return;
            }
            self.game_state.messaging.multiselect_choice.set_value(t);
            self.set_sound_effect_2(32);
            self.game_state.messaging.dialogue_message_index
                .set_value(message_base + u16::from(t));
            self.text_load_character_buffer();
            self.reset_choice_text_cursors();
            self.text_init_vwf_state();
        }
    }

    /// ROM: `RenderText_Draw_Choose3`
    pub(super) fn render_text_draw_choose3(&mut self) {
        if self.game_state.messaging.runtime.text_wait_countdown2() != 0 {
            self.messaging_state_mut().decrement_text_wait_countdown2();
            if self.game_state.messaging.runtime.text_wait_countdown2() == 1 {
                self.set_sound_effect_2(36);
            }
            return;
        }
        let y = (self.game_state.player.follower_link.filtered_joypad_l() & 0xc0)
            | self.game_state.player.follower_link.filtered_joypad_h();
        if y & 0xd0 != 0 {
            self.set_sound_effect_1(43);
            self.messaging_state_mut().set_text_render_state(4);
        } else if y & 12 != 0 {
            let mut choice = self.multiselect_choice().value();
            choice = if y & 8 != 0 {
                if choice == 0 {
                    2
                } else {
                    choice - 1
                }
            } else if choice == 2 {
                0
            } else {
                choice + 1
            };
            self.game_state.messaging.multiselect_choice.set_value(choice);
            self.set_sound_effect_2(32);
            self.game_state.messaging.dialogue_message_index
                .set_value(u16::from(choice) + 6);
            self.text_load_character_buffer();
            self.reset_choice_text_cursors();
            self.text_init_vwf_state();
        }
    }

    /// ROM: `RenderText_Draw_Choose1Or2`
    pub(super) fn render_text_draw_choose1_or2(&mut self) {
        if self.game_state.messaging.runtime.text_wait_countdown2() != 0 {
            self.messaging_state_mut().decrement_text_wait_countdown2();
            if self.game_state.messaging.runtime.text_wait_countdown2() == 1 {
                self.set_sound_effect_2(36);
            }
            return;
        }
        let y = (self.game_state.player.follower_link.filtered_joypad_l() & 0xc0)
            | self.game_state.player.follower_link.filtered_joypad_h();
        if y & 0xd0 != 0 {
            self.set_sound_effect_1(43);
            self.messaging_state_mut().set_text_render_state(4);
        } else if y & 12 != 0 {
            let t = if y & 8 != 0 { 0 } else { 1 };
            if self.multiselect_choice().value() == t {
                return;
            }
            self.game_state.messaging.multiselect_choice.set_value(t);
            self.set_sound_effect_2(32);
            self.game_state.messaging.dialogue_message_index
                .set_value(u16::from(t) + 9);
            self.text_load_character_buffer();
            self.reset_choice_text_cursors();
            self.text_init_vwf_state();
        }
    }

    pub(super) fn render_text_scroll_pixels(&mut self, pixels: u16) -> bool {
        for _ in 0..pixels {
            for i in (0..0x7e0).step_by(16) {
                for j in 0..7 {
                    let value = self
                        .game_state
                        .messaging
                        .render_buffer
                        .word_at_byte_offset(i + (j + 1) * 2);
                    self.set_messaging_render_buffer_word_at_byte_offset(i + j * 2, value);
                }
                let value = self
                    .game_state
                    .messaging
                    .render_buffer
                    .word_at_byte_offset(i + 168 * 2);
                self.set_messaging_render_buffer_word_at_byte_offset(i + 7 * 2, value);
            }
            for column in (0..21).rev() {
                self.set_messaging_render_buffer_word_at_byte_offset(0x69e + column * 16, 0);
            }
            self.scroll_bg3_vwf_glyph_runs_up_one_pixel();
            let source_bank_offset = self
                .game_state.messaging.dialogue_source_offset
                .increment_bank_offset_low_nibble();
            if source_bank_offset & 0x0f == 0 {
                self.set_vwf_current_line(4);
                self.request_vwf_next_line(1);
                return true;
            }
        }
        false
    }

    /// ROM: `RenderText_DrawBorderInitialize`
    pub(super) fn render_text_draw_border_initialize(&mut self) {
        let top_left = self.game_state.messaging.runtime.text_msgbox_topleft();
        self.messaging_state_mut()
            .set_text_msgbox_topleft_copy(top_left);
    }

    /// ROM: `RenderText_DrawBorderRow`
    pub(super) fn render_text_draw_border_row(&mut self, mut d: usize, y: usize) -> usize {
        let y = y >> 1;
        let top_left = self.game_state.messaging.runtime.text_msgbox_topleft_copy();
        self.write_vram_upload_absolute_word(d, top_left.swap_bytes());
        d += 2;
        self.messaging_state_mut()
            .set_text_msgbox_topleft_copy(top_left.wrapping_add(0x20));
        self.write_vram_upload_absolute_word(d, 0x2f00);
        d += 2;
        self.write_vram_upload_absolute_word(d, TEXT_BORDER_TILES[y]);
        d += 2;
        for _ in 0..22 {
            self.write_vram_upload_absolute_word(d, TEXT_BORDER_TILES[y + 1]);
            d += 2;
        }
        self.write_vram_upload_absolute_word(d, TEXT_BORDER_TILES[y + 2]);
        d += 2;
        self.write_vram_upload_absolute_word(d, 0xffff);
        d
    }

    /// ROM: `Text_BuildCharacterTilemap`
    pub(super) fn text_build_character_tilemap(&mut self) {
        let mut tile = self.game_state.messaging.runtime.text_tilemap_cur();
        for i in 0..126 {
            self.set_vwf_tile_word_at_byte_offset(i * 2, tile);
            tile = tile.wrapping_add(1);
        }
        self.messaging_state_mut().set_text_tilemap_cur(tile);
        self.render_text_refresh();
        self.messaging_state_mut().increment_text_render_state();
    }

    /// ROM: `RenderText_Refresh`
    pub(super) fn render_text_refresh(&mut self) {
        self.render_text_draw_border_initialize();
        let top_left = self
            .game_state
            .messaging
            .runtime
            .text_msgbox_topleft_copy()
            .wrapping_add(0x21);
        self.messaging_state_mut()
            .set_text_msgbox_topleft_copy(top_left);
        let mut d = 0x1002usize;
        let mut s = 0usize; // offset into VWF_TILE_BUFFER
        for _ in 0..6 {
            let row_top_left = self.game_state.messaging.runtime.text_msgbox_topleft_copy();
            self.write_vram_upload_absolute_word(d, row_top_left.swap_bytes());
            d += 2;
            self.messaging_state_mut()
                .set_text_msgbox_topleft_copy(row_top_left.wrapping_add(0x20));
            self.write_vram_upload_absolute_word(d, 0x2900);
            d += 2;
            for _ in 0..21 {
                let tile = self
                    .game_state
                    .messaging
                    .vwf_render
                    .tile_word_at_byte_offset(s);
                self.write_vram_upload_absolute_word(d, tile);
                d += 2;
                s += 2;
            }
        }
        self.write_vram_upload_absolute_word(d, 0xffff);
        self.set_bg_vram_load_mode(1);
    }

    /// ROM: `Text_GenerateMessagePointers`
    pub(super) fn text_generate_message_pointers(&mut self) {
        let Some(dialogue_blk) = self.asset_memblk(94, self.dialogue_blk_index) else {
            return;
        };
        let dialogue = find_index_in_memblk(dialogue_blk, 1).ptr.to_vec();
        let mut p = 0x1c8000u32;
        for i in 0..398 {
            if i == 359 {
                p = 0x0edf40;
            }
            self.messaging_text_mut().set_dialogue_pointer(i, p);
            let entry = find_index_in_memblk(MemBlk { ptr: &dialogue }, i);
            p = p.wrapping_add(entry.ptr.len() as u32 + 1);
        }
    }

    /// ROM: `Death_PlayerSwoon`
    pub(super) fn death_player_swoon(&mut self) {
        let mut k = self.game_state.player.follower_link.item_action_step_var() as usize;
        self.follower_link_state_mut()
            .decrement_y_button_action_timer();
        if (self.game_state.player.follower_link.y_button_action_timer() as i8) < 0 {
            k += 1;
            if k == 15 {
                return;
            }
            if k == 14 {
                self.increment_submodule();
            }
            self.follower_link_state_mut()
                .set_item_action_step_var(k as u8);
            self.follower_link_state_mut()
                .set_y_button_action_step(DEATH_ANIM_CTR0[k]);
            self.follower_link_state_mut()
                .set_y_button_action_timer(DEATH_ANIM_CTR1[k]);
        }
        if k != 13 || self.game_state.player.follower_link.visibility_status() == 12 {
            return;
        }
        let y = (self
            .game_state
            .player
            .follower_link
            .y()
            .wrapping_add(16)
            .wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_v_copy2()))
            as u8;
        let x = (self
            .game_state
            .player
            .follower_link
            .x()
            .wrapping_add(7)
            .wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_h_copy2()))
            as u8;
        let flags = DEATH_SPR_FLAGS
            [self.game_state.player.follower_link.lower_level_state() as usize & 1]
            | 2;
        self.set_oam_plain(0x74, x, y, 0xaa, flags, 2);
    }

    /// ROM: `Death_PrepFaint`
    pub(super) fn death_prep_faint(&mut self) {
        self.follower_link_state_mut().set_facing(2);
        self.follower_link_state_mut().set_faint_animation_active(1);
        self.follower_link_state_mut().clear_item_action_step_var();
        self.follower_link_state_mut().set_y_button_action_step(0);
        self.follower_link_state_mut().set_y_button_action_timer(5);
        {
            let resources = &mut self.game_state.inventory.player_resources;
            resources.set_heart_filler(0);
            resources.set_current_health(0);
        }
        self.link_reset_properties_c();
        self.follower_link_state_mut()
            .clear_somaria_platform_state();
        self.follower_link_state_mut()
            .clear_water_ripple_or_grass_state();
        self.follower_link_state_mut().clear_bunny_mirror();
        self.follower_link_state_mut().clear_defense_flags();
        self.follower_link_state_mut().clear_ancilla_pickup_flag();
        self.follower_link_state_mut().clear_auxiliary_state();
        self.follower_link_state_mut().set_incapacitated_timer(0);
        self.follower_link_state_mut().clear_given_damage();
        self.follower_link_state_mut().clear_transforming();
        self.follower_link_state_mut().set_speed_setting(0);
        self.follower_link_state_mut()
            .clear_transform_poof_need_and_temp_bunny_timer();
        if self.game_state.inventory.items.has_moon_pearl() {
            self.follower_link_state_mut().clear_bunny_body_state();
        }
        if self
            .game_state
            .enhanced_features
            .has(PLAYER_RESET_MISC_BUG_FIXES_FLAG)
        {
            self.LoadActualGearPalettes();
        }
        let sfx = 0x27 | self.link_calculate_sfx_pan();
        self.set_sound_effect_1(sfx);
        for i in 0..4 {
            if self.game_state.inventory.items.bottle(i) == 6 {
                return;
            }
        }
        self.game_state.dungeon.object_tracking
            .clear_changeable_object_index(0);
        self.game_state.dungeon.object_tracking
            .clear_changeable_object_index(1);
    }

    pub(super) fn DisplaySelectMenu(&mut self) {
        self.game_state.messaging.multiselect_choice.save_backup();
        self.game_state.messaging.dialogue_message_index.set_value(0x0186);
        let bak = self.game_state.frame.main_module;
        self.main_show_text_message();
        self.set_main_module(bak);
        self.set_subsubmodule(0);
        self.set_submodule(11);
        self.save_main_module_for_menu();
        self.set_main_module(14);
    }

    pub(super) fn world_map_load_light_world_map(&mut self) {
        self.world_map_fill_tilemap_with_ef();
        self.set_main_screen_layers(0x11);
        self.set_sub_screen_layers(0);
        self.transfer_mode7_characters();
        self.world_map_setup_hdma();
        self.load_overworld_map_palette();
        self.load_actual_gear_palettes();
        self.increment_cgram_update_flag();
        self.set_pending_nmi_subroutine(7);
        self.set_screen_brightness(0);
        self.increment_core_update_disable_flag();
        self.increment_overworld_map_state();
    }

    pub(super) fn world_map_fill_tilemap_with_ef(&mut self) {
        for i in 0..0x4000 {
            self.ppu.vram[i] = (self.ppu.vram[i] & 0xff00) | 0x00ef;
        }
    }

    pub(super) fn transfer_mode7_characters(&mut self) {
        if let Some(gfx) = self.asset_raw(66).map(Vec::from) {
            for (word, gfx) in self.ppu.vram.iter_mut().zip(&gfx).take(0x4000) {
                *word = (*word & 0x00ff) | ((*gfx as u16) << 8);
            }
        }
    }

    pub(super) fn did_press_button_for_map(&self) -> bool {
        if self
            .game_state
            .inventory
            .save_progress
            .hud_current_item_slot(1)
            != 0
        {
            self.game_state.player.follower_link.filtered_joypad_h() & 0x20 != 0
        } else {
            self.game_state.player.follower_link.filtered_joypad_l() & 0x40 != 0
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::zelda_rtl::ZeldaState;

    #[test]
    fn dialogue_finish_publishes_only_its_owned_bytes() {
        let mut state = ZeldaState::new();
        state.set_main_module(14);
        state.set_submodule(2);
        state.game_state.frame.saved_module_for_menu = 9;
        state.write_wram_byte(0x010c, 9);
        state.messaging_state_mut().set_module(1);
        state.messaging_state_mut().set_text_msgbox_topleft(0x61a4);
        let before = state.ram.clone();

        state.render_text_draw_finish();
        assert_eq!(
            &state.ram[0x1002..0x100a],
            &[0x61, 0xa4, 0x42, 0x2e, 0x7f, 0x38, 0xff, 0xff]
        );
        assert_eq!(&state.ram[0x1cd0..0x1cd2], &0x61a4u16.to_le_bytes());
        assert_eq!(
            (
                state.read_wram_byte(0x10),
                state.read_wram_byte(0x11),
                state.ram[0x14],
                state.ram[0x1cd8],
            ),
            (9, 0, 1, 0)
        );
        for (address, (old, new)) in before.iter().zip(state.ram.iter()).enumerate() {
            if !matches!(
                address,
                0x10 | 0x11 | 0x14 | 0x1cd8 | 0x1cd0..=0x1cd1 | 0x1002..=0x1009
            ) {
                assert_eq!(old, new, "unexpected finish write at ${address:05x}");
            }
        }
    }

    #[test]
    fn dialogue_scroll_pacing_advances_across_three_frames_with_authentic_config() {
        let mut state = ZeldaState::new();
        state.pacing = crate::PacingState::new(crate::PacingConfig::authentic());
        state.messaging_state_mut().set_dialogue_scroll_speed(4);
        state.messaging_state_mut().clear_dialogue_msg_read_pos();
        // 0x73 = TEXT_CMD_SCROLL, 0x7f = TEXT_CMD_END_MESSAGE in US dialogue encoding.
        state.messaging_text_mut().load_decoded_dialogue(&[0x73, 0x7f]);

        // First scroll group: 2px immediately, then 2px + 1px via pacing.
        state.render_text_draw_message_characters_and_complete_call();
        assert!(state.pacing.is_dialogue_scrolling());
        assert_eq!(
            state
                .game_state
                .messaging
                .dialogue_source_offset
                .bank_offset_low_nibble(),
            2
        );
        assert_eq!(state.game_state.messaging.runtime.dialogue_msg_read_pos(), 0);

        let p1 = state.pacing.advance_dialogue_scroll().unwrap();
        assert_eq!(p1, 2);
        assert!(!state.render_text_scroll_pixels(p1));
        assert!(state.pacing.is_dialogue_scrolling());

        let p2 = state.pacing.advance_dialogue_scroll().unwrap();
        assert_eq!(p2, 1);
        assert!(!state.render_text_scroll_pixels(p2));
        assert!(!state.pacing.is_dialogue_scrolling());
        assert_eq!(
            state
                .game_state
                .messaging
                .dialogue_source_offset
                .bank_offset_low_nibble(),
            5
        );

        // Advance to the final pixel of the 16-pixel line (nibble 15 -> 0).
        assert!(!state.render_text_scroll_pixels(10));
        assert_eq!(
            state
                .game_state
                .messaging
                .dialogue_source_offset
                .bank_offset_low_nibble(),
            15
        );
        state.render_text_draw_message_characters_and_complete_call();
        assert!(!state.pacing.is_dialogue_scrolling());
        assert_eq!(state.game_state.messaging.runtime.dialogue_msg_read_pos(), 1);
        assert_eq!(state.game_state.messaging.vwf_render.current_line(), 4);
        assert_eq!(state.game_state.messaging.vwf_render.next_line_requested(), 1);
    }

    #[test]
    fn module0e_interface_after_run_adds_scroll_offsets() {
        let mut state = ZeldaState::new();
        state.set_bg2_x(0x0100);
        state.set_bg2_y(0x0200);
        state.set_bg1_x(0x0300);
        state.set_bg1_y(0x0400);
        state.set_bg1_x_offset(0x0015);
        state.set_bg1_y_offset(0x002a);

        state.complete_module0e_interface_after_run();
        let copy = &state.game_state.display.ppu_scroll_copy;
        assert_eq!(copy.bg2_h_copy(), 0x0115);
        assert_eq!(copy.bg2_v_copy(), 0x022a);
        assert_eq!(copy.bg1_h_copy(), 0x0315);
        assert_eq!(copy.bg1_v_copy(), 0x042a);
    }
}
