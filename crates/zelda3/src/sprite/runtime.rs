//! Sprite main dispatch, slot execution, timers, and OAM allocation.

use super::*;

impl ZeldaState {
    pub(in crate::zelda_rtl) fn sprite_main(&mut self) {
        if self.game_state.world.location.is_outdoors() {
            for j in 0..5 {
                self.ancilla_slot_view_mut(j).set_floor(0);
            }
            self.sprite_proximity_activation();
        }
        let dark_world = u8::from(self.game_state.inventory.save_progress.dark_world_state() != 0);
        self.set_dark_world_region_index(dark_world);
        if self.game_state.frame.submodule == 0 {
            self.follower_link_state_mut().set_drag_player_x(0);
            self.follower_link_state_mut().set_drag_player_y(0);
        }
        self.oam_reset_region_bases();
        self.replay_trace_ram_watch("sprite-after-oam-reset");
        self.garnish_execute_upper_slots();
        self.replay_trace_ram_watch("sprite-after-garnish-upper");
        self.follower_main();
        self.replay_trace_ram_watch("sprite-after-follower");
        let pickup_slot_cache = self.game_state.player.follower_link.sprite_pickup_flag();
        self.sprite_workspace_mut()
            .set_pickup_slot_cache(pickup_slot_cache);
        self.follower_link_state_mut().clear_sprite_pickup_flag();
        self.hitbox_scratch_offset_mut().set_x_high_offset(0x80);
        self.game_state.sprite_battle.tick_damaging_enemies_timer();
        self.follower_link_state_mut()
            .clear_player_pose_draw_counter();
        self.follower_link_state_mut().set_pull_action_state(0);
        self.follower_link_state_mut().clear_prevent_movement();
        if self.game_state.sprites.system.alert_flag() != 0 {
            self.sprite_system_mut().decrement_alert_flag();
        }
        self.ancilla_main();
        self.replay_trace_ram_watch("sprite-after-ancilla");
        self.overlord_main();
        self.replay_trace_ram_watch("sprite-after-overlord");
        self.game_state.archery_game.clear_out_of_arrows();

        let trace_sprite_slots = ZeldaState::parse_trace_env_u32("ZELDA3_REPLAY_RAM_WATCH_FRAME")
            .is_some_and(|frame| self.trace_frame_matches(frame));
        for k in (0..16usize).rev() {
            self.sprite_system_mut().set_cur_object_index(k as u8);
            self.sprite_execute_single(k);
            if trace_sprite_slots {
                self.replay_trace_ram_watch(&format!("sprite-after-execute-single slot={k}"));
            }
        }

        self.garnish_execute_lower_slots();
        self.clear_overworld_vertical_scroll_delta_low();
        self.set_overworld_horizontal_scroll_delta_low(0);
        self.execute_cached_sprites();
        if self.game_state.display.has_chr_halfslot_request() {
            let chr_halfslot_request = self.game_state.display.chr_halfslot_request;
            self.sprite_system_mut()
                .set_chr_halfslot_state(chr_halfslot_request);
        }
    }

    pub(in crate::zelda_rtl) fn sprite_execute_single(&mut self, k: usize) {
        let st = self.sprite_slot_view(k).state();
        if st != 0 {
            self.sprite_timers_and_oam(k);
        }
        match st {
            0 => self.sprite_inactive_sprite(k),
            1 => self.sprite_module_fall1(k),
            2 => self.sprite_module_poof(k),
            3 => self.sprite_module_drown(k),
            4 => self.sprite_module_explode(k),
            5 => self.sprite_module_fall2(k),
            6 => self.sprite_module_die(k),
            7 => self.sprite_module_burn(k),
            8 => self.sprite_module_initialize(k),
            9 => self.sprite_active_main(k),
            10 => self.sprite_module_carried(k),
            11 => self.sprite_module_stunned(k),
            _ => self.sprite_active_main(k),
        }
    }

    pub(in crate::zelda_rtl) fn oam_allocate_from_region_a(&mut self, num: u8) -> u16 {
        self.oam_get_buffer_position(num, 0)
    }

    pub(in crate::zelda_rtl) fn oam_allocate_from_region_b(&mut self, num: u8) -> u16 {
        self.oam_get_buffer_position(num, 2)
    }

    pub(in crate::zelda_rtl) fn oam_allocate_from_region_c(&mut self, num: u8) -> u16 {
        self.oam_get_buffer_position(num, 4)
    }

    pub(in crate::zelda_rtl) fn oam_allocate_from_region_d(&mut self, num: u8) -> u16 {
        self.oam_get_buffer_position(num, 6)
    }

    pub(in crate::zelda_rtl) fn oam_allocate_from_region_e(&mut self, num: u8) -> u16 {
        self.oam_get_buffer_position(num, 8)
    }

    pub(in crate::zelda_rtl) fn oam_allocate_from_region_f(&mut self, num: u8) -> u16 {
        self.oam_get_buffer_position(num, 10)
    }

    pub(in crate::zelda_rtl) fn sprite_timers_and_oam(&mut self, k: usize) {
        self.sprite_get16_bit_coords(k);
        self.allocate_sprite_oam(k);
        if self.game_state.frame.submodule == 0 && self.game_state.frame.modal_pause_flag == 0 {
            self.sprite_slot_view_mut(k).tick_delays_before_hit();
            self.tick_sprite_hit(k);
            // Damage handlers can replace aux4 before its countdown.
            self.sprite_slot_view_mut(k).tick_delay_after_hit();
        }
        self.apply_sprite_floor_priority(k);
    }

    fn allocate_sprite_oam(&mut self, k: usize) {
        let num = ((self.sprite_slot_view(k).flags2() & 0x1f).wrapping_add(1)).wrapping_mul(4);
        if self.game_state.oam.has_sprite_sorting() {
            if self.sprite_slot_view(k).floor() != 0 {
                self.oam_allocate_from_region_f(num);
            } else {
                self.oam_allocate_from_region_d(num);
            }
        } else {
            self.oam_allocate_from_region_a(num);
        }
    }

    fn tick_sprite_hit(&mut self, k: usize) {
        let timer = self.sprite_slot_view(k).hit_timer() & 0x7f;
        if timer == 0 {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_hit_timer(0);
            sprite.set_object_priority(0);
            return;
        }

        if self.sprite_slot_view(k).state() >= 9 {
            match timer {
                31 => self.sprite_hit_timer31(k),
                24 => self.sprite_mini_moldorm_recoil(k),
                _ => {}
            }
        }
        self.update_sprite_hit_flash(k);
    }

    fn update_sprite_hit_flash(&mut self, k: usize) {
        // Read the full timer again after damage, including the high bit.
        let timer = self.sprite_slot_view(k).hit_timer();
        if self.sprite_slot_view(k).incoming_damage() < 251 {
            self.sprite_slot_view_mut(k).set_object_priority((timer << 1) & 0x0e);
        }
        self.sprite_slot_view_mut(k).set_hit_timer(timer.wrapping_sub(1));
    }

    fn apply_sprite_floor_priority(&mut self, k: usize) {
        let mut floor = self.game_state.player.follower_link.lower_level_state() as usize;
        if floor != 3 {
            floor = self.sprite_slot_view(k).floor() as usize;
        }
        let value = (self.sprite_slot_view(k).object_priority() & 0xcf)
            | SPRITE_TIMERS_AND_OAM_SPRITE_PRIOS[floor];
        self.sprite_slot_view_mut(k).set_object_priority(value);
    }

    pub(in crate::zelda_rtl) fn oam_get_buffer_position(&mut self, num: u8, y: u8) -> u16 {
        let region = (y >> 1) as usize;
        let mut pstart = self.game_state.oam.region_base_word(region);
        let p = pstart.wrapping_add(num as u16);
        if p >= OAM_GET_BUFFER_POSITION_LIMITS[region] {
            let alloc = self.game_state.oam.region_alloc_counter(region);
            let j = alloc & 7;
            self.oam_state_mut()
                .set_region_alloc_counter(region, alloc.wrapping_add(1));
            pstart = OAM_GET_BUFFER_POSITION_FALLBACKS[region * 8 + j as usize];
        } else {
            self.oam_state_mut().set_region_base_word(region, p);
        }
        let oam = 0x0800 + pstart;
        self.oam_state_mut()
            .set_current_extended_pointer(0x0a20 + (pstart >> 2));
        self.oam_state_mut().set_current_pointer(oam);
        oam
    }
}
