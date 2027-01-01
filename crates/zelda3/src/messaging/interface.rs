//! Module 0e interface dispatch, potions, desert prayer HDMA, save menu, and spawn select.

use super::*;

impl ZeldaState {
    /// ROM: `Module0E_Interface`
    pub(in crate::zelda_rtl) fn module0e_interface(&mut self) {
        let submodule = self.game_state.frame.submodule;
        let skip_run = if self.game_state.world.location.is_indoors() {
            if submodule == 3 {
                !matches!(self.overworld().map_ui.map_state(), 0 | 7)
            } else {
                self.dungeon_push_block_handler();
                false
            }
        } else {
            (submodule == 7 || submodule == 10) && self.overworld().map_ui.map_state() != 0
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
        self.run_interface();
        self.replay_trace_ram_watch("module0e-after-run-interface");
        self.complete_module0e_interface_after_run();
    }

    pub(in crate::zelda_rtl) fn complete_module0e_interface_after_run(&mut self) {
        let scroll = &self.game_state.display.ppu_scroll_copy;
        let bg2_h = scroll.bg2_h_copy2();
        let bg2_v = scroll.bg2_v_copy2();
        let bg1_h = scroll.bg1_h_copy2();
        let bg1_v = scroll.bg1_v_copy2();
        let x_off = self.game_state.world.scroll.bg1_x_offset();
        let y_off = self.game_state.world.scroll.bg1_y_offset();
        self.ppu_scroll_mut().set_bg2_h_copy(bg2_h.wrapping_add(x_off));
        self.ppu_scroll_mut().set_bg2_v_copy(bg2_v.wrapping_add(y_off));
        self.ppu_scroll_mut().set_bg1_h_copy(bg1_h.wrapping_add(x_off));
        self.ppu_scroll_mut().set_bg1_v_copy(bg1_v.wrapping_add(y_off));
        self.replay_trace_ram_watch("module0e-after-scroll-copy");
    }

    /// ROM: `Module_Messaging_0`
    pub(in crate::zelda_rtl) fn module_messaging_0(&mut self) {
        // C Module_Messaging_0 is an assert(0) dispatch slot.
        panic!("Module_Messaging_0 hit unsupported C assert(0) path");
    }

    pub(in crate::zelda_rtl) fn run_interface(&mut self) {
        match self.game_state.frame.submodule {
            0 => self.module_messaging_0(),
            1 => self.hud_module_run(),
            2 => self.render_text(),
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
            submodule => panic!("run_interface invalid submodule {submodule}"),
        }
    }

    /// ROM: `Module_Messaging_6`
    pub(in crate::zelda_rtl) fn module_messaging_6(&mut self) {
        // C Module_Messaging_6 is an assert(0) dispatch slot.
        panic!("Module_Messaging_6 hit unsupported C assert(0) path");
    }

    pub(in crate::zelda_rtl) fn get_dungmap_floor_layout(&self) -> Vec<u8> {
        let idx = (self.game_state.inventory.save_progress.palace_index_x2() >> 1) as usize;
        self.asset_memblk(97, idx)
            .map(|blk| blk.ptr.to_vec())
            .unwrap_or_default()
    }

    pub(in crate::zelda_rtl) fn get_other_dungmap_info(&self, count: usize) -> u8 {
        let idx = (self.game_state.inventory.save_progress.palace_index_x2() >> 1) as usize;
        self.asset_memblk(98, idx)
            .and_then(|blk| blk.ptr.get(count).copied())
            .unwrap_or(0)
    }

    /// ROM: `Module0E_05_DesertPrayer`
    pub(in crate::zelda_rtl) fn module0e_05_desert_prayer(&mut self) {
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
    pub(in crate::zelda_rtl) fn module0e_04_red_potion(&mut self) {
        if self.hud_refill_health() {
            self.finish_potion_refill();
        }
    }

    /// ROM: `Module0E_08_GreenPotion`
    pub(in crate::zelda_rtl) fn module0e_08_green_potion(&mut self) {
        if self.game_state.inventory.hud_refill_magic_power() {
            self.finish_potion_refill();
        }
    }

    /// ROM: `Module0E_09_BluePotion`
    pub(in crate::zelda_rtl) fn module0e_09_blue_potion(&mut self) {
        if self.hud_refill_health() {
            self.frame_mut().set_submodule(8);
        }
        if self.game_state.inventory.hud_refill_magic_power() {
            self.frame_mut().set_submodule(4);
        }
    }

    pub(super) fn finish_potion_refill(&mut self) {
        self.follower_link_state_mut()
            .clear_button_mask_b_y_bits(0x40);
        self.signals_mut().increment_hud_update_flag();
        self.frame_mut().set_submodule(0);
        let saved_module = self.game_state.frame.saved_module_for_menu;
        self.frame_mut().set_main_module(saved_module);
    }

    /// ROM: `Module0E_0B_SaveMenu`
    pub(in crate::zelda_rtl) fn module0e_0b_save_menu(&mut self) {
        if self.game_state.world.location.is_outdoors() {
            self.overworld_dw_death_mountain_palette_animation();
        }
        self.render_text();
        self.signals_mut().clear_hud_update_flag();
        self.clear_core_update_disable_flag();
        if self.game_state.frame.subsubmodule < 3 {
            self.frame_mut().increment_subsubmodule();
        } else {
            self.clear_bg_vram_load_mode();
        }
        if self.game_state.frame.submodule == 0 {
            self.frame_mut().set_subsubmodule(0);
            self.display_update().set_bg_vram_load_mode(1);
            if self.game_state.messaging.multiselect_choice().value() != 0 {
                self.signals_mut().set_ambient_sound_effect(15);
                self.frame_mut().enter_module(23, 1);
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
    pub(in crate::zelda_rtl) fn module1b_spawn_select(&mut self) {
        self.render_text();
        if self.game_state.frame.submodule != 0 {
            return;
        }
        self.clear_bg_vram_load_mode();
        self.enable_force_blank();
        self.erase_tile_maps_normal();
        let bak = self
            .game_state
            .inventory
            .save_progress
            .which_starting_point();
        let choice = self.game_state.messaging.multiselect_choice().value();
        self.game_state.inventory.save_progress
            .set_which_starting_point(LOCATION_MENU_START_POSITIONS[choice as usize]);
        self.frame_mut().set_subsubmodule(0);
        self.load_dungeon_room_rebuild_hud();
        self.game_state.inventory.save_progress.set_which_starting_point(bak);
    }

    pub(in crate::zelda_rtl) fn clean_up_and_prep_desert_prayer_hdma(&mut self) {
        self.hdma_setup(0, 0x02c80c, 0x41, 0, 0x26, 0);
        let main_layers = self.game_state.display.main_screen_layers;
        let sub_layers = self.game_state.display.sub_screen_layers;
        self.display_update()
            .set_window_layer_masks(0x33, 3, 0x33, main_layers, sub_layers);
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
    pub(in crate::zelda_rtl) fn desert_prayer_initialize_iris_hdma(&mut self) {
        self.clean_up_and_prep_desert_prayer_hdma();
        self.set_spotlight_window_radius_byte(0x26);
        self.set_spotlight_window_state_byte(0);
        self.desert_prayer_build_complete_iris_hdma_table();
        self.frame_mut().increment_subsubmodule();
    }

    /// ROM: `DesertPrayer_BuildIrisHDMATable`
    pub(in crate::zelda_rtl) fn desert_prayer_build_complete_iris_hdma_table(&mut self) {
        let r14 = self
            .game_state
            .player
            .follower_link
            .y()
            .wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_v_copy2())
            .wrapping_add(12);
        let radius = self.game_state.display.spotlight_hdma.window_radius_byte();
        let mut spotlight_y_lower = r14.wrapping_sub(u16::from(radius));
        self.display_update()
            .set_spotlight_y_lower(spotlight_y_lower);
        let mut r4 = if sign16(spotlight_y_lower) {
            spotlight_y_lower
        } else {
            0
        };
        let spotlight_y_upper = spotlight_y_lower.wrapping_add(u16::from(radius) * 2);
        self.display_update()
            .set_spotlight_y_upper(spotlight_y_upper);
        let spotlight_x_center = self
            .game_state
            .player
            .follower_link
            .x()
            .wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_h_copy2())
            .wrapping_add(8);
        self.display_update()
            .set_spotlight_window_x_center(spotlight_x_center);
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
                self.display_update().set_spotlight_y_lower(0);
                r4 = spotlight_y_upper;
                if r4 >= 225 {
                    break;
                }
                r4.wrapping_sub(1)
            } else {
                let window = &self.game_state.display.spotlight_hdma;
                let y = window.window_y_buffer_byte();
                let radius = window.window_radius_byte();
                let opening = window.window_state_byte() != 0;
                if let Some(width) = prayer_iris_half_width(y, radius, opening) {
                    r2 = spotlight_x_center.wrapping_add(width);
                    r0 = spotlight_x_center.wrapping_sub(width);
                } else {
                    spotlight_y_lower = 0;
                    self.display_update().set_spotlight_y_lower(0);
                }
                r14.wrapping_sub(u16::from(y)).wrapping_sub(1)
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
                self.display_update().set_spotlight_hdma_table_dynamic_entry(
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
                    self.display_update().set_spotlight_hdma_table_dynamic_entry(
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
                self.signals_mut().set_music_control(0xf3);
                self.signals_mut().set_ambient_sound_effect(0);
                self.frame_mut().clear_modal_pause_flag();
                self.follower_link_state_mut().set_y_button_action_step(0);
                self.follower_link_state_mut().set_button_mask_b_y(0);
                self.follower_link_state_mut().clear_state_bits();
                self.follower_link_state_mut().clear_direction_lock_bits(1);
                self.frame_mut().set_subsubmodule(0);
                self.frame_mut().set_submodule(0);
                let saved_module = self.game_state.frame.saved_module_for_menu;
                self.frame_mut().set_main_module(saved_module);
                self.clear_window_layer_masks();
                self.display_update().iris_spotlight_reset_table();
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

    /// ROM: `OverworldMap_SetupHdma`
    pub(in crate::zelda_rtl) fn overworld_map_setup_hdma(&mut self) {
        let addr = PRAYING_IRIS_HDMA_SOURCE_ADDRS[self.overworld_map_flags() as usize];
        self.hdma_setup(addr, addr, 0x42, 0x1b, 0x1e, 10);
    }

    pub(in crate::zelda_rtl) fn save_game_file(&mut self) {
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
}

/// A zero table entry ends the iris. A nonzero entry can round to zero pixels.
fn prayer_iris_half_width(y: u8, radius: u8, opening: bool) -> Option<u16> {
    let radius = u16::from(radius.max(1));
    let index = usize::from((u16::from(y) * 128 / radius).min(128));
    let scale = if opening {
        PRAYING_IRIS_OPEN_RADIUS_LOOKUP[index]
    } else {
        PRAYING_IRIS_CLOSED_RADIUS_LOOKUP[index]
    };
    let width = u16::from(scale) * radius / 256;
    (scale != 0).then_some(if opening { width * 2 } else { width })
}

#[test]
fn prayer_iris_matches_fixed_point_rounding_for_every_scanline() {
    for radius in 0..=255u8 {
        for y in 0..=255u8 {
            let r = u16::from(radius.max(1));
            let index = usize::from(((u16::from(y) << 8) / r) >> 1).min(128);
            for opening in [false, true] {
                let table = if opening {
                    &PRAYING_IRIS_OPEN_RADIUS_LOOKUP
                } else {
                    &PRAYING_IRIS_CLOSED_RADIUS_LOOKUP
                };
                let scale = u16::from(table[index]);
                let expected = (scale != 0).then_some(((scale * r) >> 8) << u16::from(opening));
                assert_eq!(prayer_iris_half_width(y, radius, opening), expected);
            }
        }
    }
}
