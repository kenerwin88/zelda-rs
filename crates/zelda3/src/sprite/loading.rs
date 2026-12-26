//! Sprite slot initialization, overworld proximity loading, dungeon loading, and room caching.

use super::*;



impl ZeldaState {

    // void Sprite_InitializeSlots() {  // 89afd6
    //   for (int k = 15; k >= 0; k--) {
    //     uint8 st = sprite_state[k], ty = sprite_type[k];
    //     if (st != 0) {
    //       if (st == 10) {
    //         if (ty != 0xec && ty != 0xd2) {
    //           link_picking_throw_state = 0;
    //           link_state_bits = 0;
    //           sprite_state[k] = 0;
    //         }
    //       } else {
    //         if (ty != 0x6c && sprite_room[k] != BYTE(overworld_area_index))
    //           sprite_state[k] = 0;
    //       }
    //     }
    //   }
    //   for (int k = 7; k >= 0; k--) {
    //     if (overlord_type[k] && overlord_spawned_in_area[k] != BYTE(overworld_area_index))
    //       overlord_type[k] = 0;
    //   }
    // }
    pub(in crate::zelda_rtl) fn sprite_initialize_slots(&mut self) {
        let area = self.game_state.world.region.overworld_area_low();
        for k in (0..=15usize).rev() {
            let st = self.sprite_slot_view(k).state();
            let ty = self.sprite_slot_view(k).sprite_type();
            if st == 0 {
                continue;
            }
            if st == 10 {
                if ty != 0xec && ty != 0xd2 {
                    self.follower_link_state_mut().clear_picking_throw_state();
                    self.follower_link_state_mut().clear_state_bits();
                    let value = 0;
                    self.sprite_slot_view_mut(k).set_state(value);
                }
            } else if ty != 0x6c && self.sprite_slot_view(k).room() != area {
                let value = 0;
                self.sprite_slot_view_mut(k).set_state(value);
            }
        }
        for k in (0..=7usize).rev() {
            if self.overlord_slot_view(k).overlord_type() != 0
                && self.overlord_slot_view(k).spawned_area() != area
            {
                self.overlord_slot_view_mut(k).clear();
            }
        }
    }

    // void Sprite_InitializeMirrorPortal() {  // 89af89
    //   for (int k = 15; k >= 0; k--) {
    //     if (sprite_state[k] && sprite_type[k] == 0x6c)
    //       sprite_state[k] = 0;
    //   }
    //   SpriteSpawnInfo info;
    //   int j = Sprite_SpawnDynamically(0xff, 0x6c, &info);
    //   if (j < 0)
    //     j = 0;
    //   Sprite_SetX(j, bird_travel_x_hi[15] << 8 | bird_travel_x_lo[15]);
    //   Sprite_SetY(j, (bird_travel_y_hi[15] << 8 | bird_travel_y_lo[15]) + 8);
    //   sprite_floor[j] = 0;
    //   sprite_ignore_projectile[j] = 1;
    // }
    pub(in crate::zelda_rtl) fn sprite_initialize_mirror_portal(&mut self) {
        self.sprite_remove_mirror_portals();
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(0xff, 0x6c, &mut info).max(0) as usize;
        self.sprite_finish_mirror_portal(j);
    }

    fn sprite_remove_mirror_portals(&mut self) {
        for k in (0..=15usize).rev() {
            if self.sprite_slot_view(k).state() != 0
                && self.sprite_slot_view(k).sprite_type() == 0x6c
            {
                let value = 0;
                self.sprite_slot_view_mut(k).set_state(value);
            }
        }
    }

    fn sprite_finish_mirror_portal(&mut self, ju: usize) {
        let bird = self
            .game_state
            .world
            .overworld
            .bird_travel_destinations
            .destination(15);
        let x = bird.x;
        let y = bird.y.wrapping_add(8);
        self.sprite_set_x(ju, x);
        self.sprite_set_y(ju, y);
        let value = 0;
        self.sprite_slot_view_mut(ju).set_floor(value);
        let value = 1;
        self.sprite_slot_view_mut(ju).set_ignore_projectile(value);
    }

    // void Sprite_ResetAll() {  // 89c44e
    //   Sprite_DisableAll();
    //   Sprite_ResetAll_noDisable();
    // }
    pub(in crate::zelda_rtl) fn sprite_reset_all(&mut self) {

         // $09:C44E JSL DisableAll.
        self.sprite_disable_all();
        // $09:C452 falls through in C44E's call frame, rather than calling
        // the separately callable no-disable entry below.
        self.sprite_reset_all_no_disable_fixed_prefix();
        self.sprite_reset_all_no_disable_after_fixed_prefix();
    }

    // void Sprite_DisableAll() {  // 89c22f
    //   ...see sprite.c...
    // }
    /// Sprite_Main's caller stores publish through the same owners as its
    /// ordinary entry, without running any later caller or child work early.
    pub(crate) fn native_sprite_main_store(&mut self, address: u32, value: u16, width: u8) -> bool {
        match address {
            0xae8 => {
                assert_eq!(width, 1);
                self.set_sprite_dma_head_pointer(value as u8);
                return true;
            }
            0xaea => {
                assert_eq!(width, 1);
                self.set_sprite_dma_body_pointer(value as u8);
                return true;
            }
            0xfb7 => {
                assert_eq!(width,1);
                self.game_state.sprites.system.set_ranged_based_toggler(value as u8);
                self.ram[SPR_RANGED_BASED_TOGGLER]=value as u8;return true;
            }
            0xfb5 => {assert_eq!(width,1);self.game_state.scratch_counter.set(value as u8);return true;}
            0x223 => {
                assert_eq!((width, value), (1, 0));
                self.clear_tile_interaction_shared_flag();
                return true;
            }
            0x1cd8 => {
                assert_eq!(width, 1);
                self.messaging_state_mut().set_module(value as u8);
                return true;
            }
            0x1cf0 | 0x1cf1 => {
                assert!(width == 1 || (address == 0x1cf0 && width == 2));
                let old = self.game_state.messaging.dialogue_message_index.value();
                let shift = (address & 1) * 8;
                self.game_state.messaging.dialogue_message_index.set_value(if width == 2 { value }
                    else { (old & !(255 << shift)) | ((value & 255) << shift) });
                return true;
            }
            0x10c => {
                assert_eq!(width, 1);
                self.set_saved_module_for_menu(value as u8);
                return true;
            }
            _ => {}
        }
        if matches!(address, 0x20..=0x23 | 0x40..=0x41 | 0x46 | 0x4d | 0x5e | 0x68..=0x69 | 0xb7c..=0xb7f | 0xfc2..=0xfc5) {
            assert!(width == 1 || (width == 2 && matches!(address,0x20|0x22|0xb7c|0xb7e|0xfc2|0xfc4)));
            for byte in 0..usize::from(width) {
                let address = address as usize + byte;
                let value = (value >> (byte * 8)) as u8;
                assert!(self.game_state.player.follower_link.write_sprite_player_byte(address, value));
                self.write_wram_byte(address, value);
            }
            return true;
        }
        if (0xcfe..0xd00).contains(&address) {
            assert!(address + u32::from(width) <= 0xd00);
            for byte in 0..usize::from(width) {
                let address = address as usize + byte;
                let value = (value >> (byte * 8)) as u8;
                self.game_state.sprites.workspace.write_draw_priority_byte(address == 0xcff, value);
                self.write_wram_byte(address, value);
            }
            return true;
        }
        if (0xfa8..0xfac).contains(&address) {
            assert!(address + u32::from(width) <= 0xfac);
            for byte in 0..usize::from(width) {
                let address = address as usize + byte;
                let value = (value >> (byte * 8)) as u8;
                self.game_state.sprites.draw_hitbox_work.write_instruction_byte(address, value);
                self.write_wram_byte(address, value);
            }
            return true;
        }
        if self.game_state.sprites.sprite_slots.write_instruction_store(&mut self.ram, address as usize, value, width) {
            return true;
        }
        if (0xfd8..0xfdc).contains(&address) {
            assert!(address + u32::from(width) <= 0xfdc);
            for byte in 0..usize::from(width) {
                let address = address as usize + byte;
                let shift = (address & 1) * 8;
                let old = read_le_u16(&self.ram, address & !1);
                let word = (old & !(255 << shift)) | (((value >> (byte * 8)) & 255) << shift);
                if address < 0xfda { self.sprite_workspace_mut().set_current_sprite_x(word); }
                else { self.sprite_workspace_mut().set_current_sprite_y(word); }
            }
            return true;
        }
        if (0xfe0..0xff8).contains(&address) {
            assert_eq!((width, address & 1), (2, 0));
            if address < 0xfec {
                self.oam_state_mut().set_region_base_word((address as usize - 0xfe0) / 2, value);
            } else {
                self.oam_state_mut().set_region_alloc_counter((address as usize - 0xfec) / 2, value);
            }
            return true;
        }
        if !matches!(address, 0x47 | 0x314 | 0x377 | 0x379 | 0x69e | 0x69f | 0xb7b | 0xb9a | 0xfa0 | 0xfab | 0xfb2 | 0xfc6 | 0xfdc | 0xffa | 0xfff) {
            return false;
        }
        assert_eq!(width, 1);
        let value = value as u8;
        match address {
            0xffa => self.sprite_system_mut().set_alt_sprites_flag(value),
            0xfff => self.set_dark_world_region_index(value),
            0xfb2 => self.sprite_workspace_mut().set_pickup_slot_cache(value),
            0xfab => self.hitbox_scratch_offset_mut().set_x_high_offset(value),
            0xfa0 => self.sprite_system_mut().set_cur_object_index(value),
            0xfc6 => self.sprite_system_mut().set_chr_halfslot_state(value),
            0xfdc => self.sprite_system_mut().set_alert_flag(value),
            0x47 => self.game_state.sprite_battle.set_damaging_enemies_timer(value),
            0x314 => self.follower_link_state_mut().set_sprite_pickup_flag(value),
            0x377 => self.follower_link_state_mut().set_pull_action_state(value),
            0x379 => { assert_eq!(value, 0); self.follower_link_state_mut().clear_player_pose_draw_counter(); }
            0xb7b => { assert_eq!(value, 0); self.follower_link_state_mut().clear_prevent_movement(); }
            0xb9a => { assert_eq!(value, 0); self.game_state.archery_game.clear_out_of_arrows(); }
            0x69e => { assert_eq!(value, 0); self.clear_overworld_vertical_scroll_delta_low(); }
            0x69f => self.set_overworld_horizontal_scroll_delta_low(value),
            _ => unreachable!(),
        }
        true
    }

    /// Record loading keeps its live pointer, coordinate temporaries and slot
    /// stores through nested sprite and overlord children. Publish the retired
    /// bytes directly to their owners without refreshing unrelated slot state.
    pub(crate) fn native_sprite_record_store(&mut self, address: u32, value: u16, width: u8) -> bool {
        let address = if (0x7e0000..0x800000).contains(&address) {
            address as usize - 0x7e0000
        } else { address as usize };
        if address == 0 {
            assert_eq!(width, 2);
            for (index, byte) in value.to_le_bytes().into_iter().enumerate() {
                assert!(self.game_state.sprites.write_record_byte(index, byte));
            }
        } else {
            if (0x100..=0x1ff).contains(&address) { return false; }
            assert_eq!(width, 1);
            let byte = value as u8;
            if !self.game_state.sprites.write_record_byte(address, byte) {
                match address {
                    // The record-stream cursor at $04 has no separate scalar
                    // owner; its native continuation reads the live RAM byte.
                    4 => {}
                    0xfb3 => self.game_state.oam.set_sprite_sorting_setting(byte),
                    0xfb5 => self.game_state.scratch_counter.set(byte),
                    0xb00..=0xb47 => {
                        let mut slot = self.overlord_slot_view_mut((address - 0xb00) & 7);
                        match (address - 0xb00) / 8 {
                            0 => slot.set_overlord_type(byte),
                            1 => slot.set_x_low(byte),
                            2 => slot.set_x_high(byte),
                            3 => slot.set_y_low(byte),
                            4 => slot.set_y_high(byte),
                            5 => slot.set_gen1(byte),
                            6 => slot.set_gen2(byte),
                            7 => slot.set_gen3(byte),
                            8 => slot.set_floor(byte),
                            _ => unreachable!(),
                        }
                    }
                    0xcca..=0xcd1 => self.overlord_slot_view_mut(address - 0xcca).set_spawned_area(byte),
                    _ => return false,
                }
            }
        }
        for byte in 0..usize::from(width) { self.write_wram_byte(address + byte, value.to_le_bytes()[byte]); }
        true
    }

    /// The reset caller publishes collision bounds and history before loading
    /// new records. Its evicted-room store shares the presence-bank views.
    pub(crate) fn native_sprite_reset_parent_store(&mut self, address: u32, value: u16, width: u8) -> bool {
        let address = if (0x7e0000..0x800000).contains(&address) {
            address as usize - 0x7e0000
        } else { address as usize };
        match address {
            0 => {
                assert_eq!(width, 2);
                for (index, byte) in value.to_le_bytes().into_iter().enumerate() {
                    self.game_state.sprites.workspace.write_zero_page_byte(index, byte);
                }
            }
            0x308 | 0x309 => {
                assert_eq!(width, 1);
                self.game_state.player.follower_link.write_sprite_reset_parent_byte(address, value as u8);
            }
            0xfb8 | 0xfba | 0xb80..=0xb86 | 0x1df80..=0x1ef7e => {
                assert_eq!(width, 2);
                assert_eq!(address & 1, 0);
                match address {
                    0xfb8 => self.game_state.sprites.garnish_runtime.set_sprcoll_x_size(value),
                    0xfba => self.game_state.sprites.garnish_runtime.set_sprcoll_y_size(value),
                    _ => for (index, byte) in value.to_le_bytes().into_iter().enumerate() {
                        if address < 0x1df80 {
                            self.game_state.dungeon.room_tracking.write_history_byte(address + index - 0xb80, byte);
                        } else {
                            assert!(self.game_state.sprites.write_reset_suffix_byte(address + index, byte));
                        }
                    },
                }
            }
            _ => return false,
        }
        for byte in 0..usize::from(width) { self.write_wram_byte(address + byte, value.to_le_bytes()[byte]); }
        true
    }

    /// Outgoing cache stores retain both cached slot aliases and system flags
    /// while the continuation walks the live sprite fields in source order.
    pub(crate) fn native_sprite_cache_store(&mut self, address: u32, value: u16, width: u8) -> bool {
        let address = if (0x7e0000..0x800000).contains(&address) {
            address as usize - 0x7e0000
        } else { address as usize };
        assert_eq!(width, 1);
        if !self.game_state.sprites.write_cache_byte(address, value as u8) { return false; }
        self.write_wram_byte(address, value as u8);
        true
    }

    /// Reset suffix stores follow the completed disable child. Keep the long
    /// descending clears and byte-wise history reset visible to native owners.
    pub(crate) fn native_sprite_reset_suffix_store(&mut self, address: u32, value: u16, width: u8) -> bool {
        let address = if (0x7e0000..0x800000).contains(&address) {
            address as usize - 0x7e0000
        } else { address as usize };
        if !matches!(address, 0x2f0 | 0x4b4 | 0xb6a | 0xb80..=0xb87 | 0xfb3 | 0xfc6 |
            0xfdc | 0xfdd | 0xffd | 0x1df80..=0x1f17f) { return false; }
        assert_eq!(width, 1);
        let byte = value as u8;
        if !self.game_state.sprites.write_reset_suffix_byte(address, byte) {
            match address {
                0x2f0 => self.game_state.messaging.runtime.message_or_sprite_state_cache = byte,
                0x4b4 => self.game_state.display.hud_runtime.set_super_bomb_indicator_timer(byte),
                0xb80..=0xb87 => self.game_state.dungeon.room_tracking.write_history_byte(address - 0xb80, byte),
                0xfb3 => self.game_state.oam.set_sprite_sorting_setting(byte),
                _ => unreachable!("unowned sprite-reset suffix byte {address:05x}"),
            }
        }
        self.write_wram_byte(address, byte);
        true
    }

    /// Retire one Sprite_DisableAll store through its native actor owner. The
    /// continuation retains the descending slot cursors and conditional guards.
    pub(crate) fn native_sprite_disable_store(&mut self, address: u32, value: u16, width: u8) -> bool {
        let address = if (0x7e0000..0x800000).contains(&address) {
            address as usize - 0x7e0000
        } else { address as usize };
        if !matches!(address, 0x2ec | 0x3fc | 0xb00..=0xb07 | 0xb6a | 0xb88 | 0xb99 |
            0xb9b | 0xb9e | 0xc4a..=0xc53 | 0xcf4 | 0xdd0..=0xddf | 0xfb4 | 0xfc6 |
            0xff8 | 0xff9 | 0xffb..=0xffd | 0x1f800..=0x1f81d) { return false; }
        assert_eq!((width, value), (1, 0));
        if !self.game_state.sprites.write_disable_byte(address, value as u8)
            && !self.game_state.player.follower_link.write_sprite_disable_byte(address, value as u8) {
            match address {
                0xb00..=0xb07 => self.overlord_slot_view_mut(address - 0xb00).clear(),
                0x1f800..=0x1f81d => self.garnish_slot_view_mut(address - 0x1f800).set_garnish_type(0),
                0x3fc => self.game_state.minigame.clear_is_archer_or_shovel_game(),
                0xb88 => self.game_state.archery_game.clear_hit_counter(),
                0xb99 => self.game_state.archery_game.set_arrows_left(0),
                0xb9b => self.game_state.sprite_battle.clear_item_drop_counter(),
                0xb9e => self.game_state.dungeon.room_effects.clear_trap_trigger_latch(),
                0xcf4 => self.game_state.dungeon.room_effects.set_activate_bomb_trap_overlord(0),
                0xff9 => self.game_state.ending.attract_scene.intro_palette_flash_count = 0,
                _ => unreachable!("unowned sprite-disable byte {address:05x}"),
            }
        }
        self.write_wram_byte(address, value as u8);
        true
    }

    pub(in crate::zelda_rtl) fn sprite_disable_all(&mut self) {
        // $09:C22F..C28F complete entry. Partial reset continuations below
        // bypass this entry and retain their own instruction-work ownership.


        for k in (0..16).rev() {

            if self.sprite_slot_view(k).state() == 0 {

            } else {

                if self.game_state.world.location.is_indoors() {


                } else {

                    if self.sprite_slot_view(k).sprite_type() == 0x6c {

                    }
                }
            }


        }

        for _k in (0..10).rev() {


        }

        for _k in (0..8).rev() {


        }

        for _k in (0..30).rev() {


        }

        self.apply_sprite_disable_actions_through(
            None,
            DungeonSpriteDisableCpuProgress::SpriteLimitInstanceCleared,
        );
        self.sprite_disable_all_after_limit_instance();
    }

    /// Publish only Sprite_DisableAll's early live-slot state clears while a
    /// later overworld reload generation remains deferred. The surrounding
    /// reset side effects already ran in the provisional loader body.
    pub(in crate::zelda_rtl) fn sprite_disable_live_slots_before_deferred_overworld_reload(&mut self) {
        for k in (0..=15usize).rev() {
            if self.sprite_slot_view(k).state() != 0
                && (self.game_state.world.location.is_indoors()
                    || self.sprite_slot_view(k).sprite_type() != 0x6c)
            {
                self.sprite_slot_view_mut(k).set_state(0);
            }
        }
    }

    pub(in crate::zelda_rtl) fn apply_sprite_disable_actions_through(
        &mut self,
        completed: Option<DungeonSpriteDisableCpuProgress>,
        target: DungeonSpriteDisableCpuProgress,
    ) {
        let start = completed
            .map(DungeonSpriteDisableCpuProgress::source_ordinal)
            .map_or(0, |ordinal| ordinal + 1);
        let target = target.source_ordinal();
        assert!(
            start <= target,
            "Sprite_DisableAll semantic progress moved backwards",
        );
        for ordinal in start..=target {
            match ordinal {
                0..=15 => {
                    let k = usize::from(15 - ordinal);
                    if self.sprite_slot_view(k).state() != 0
                        && (self.game_state.world.location.is_indoors()
                            || self.sprite_slot_view(k).sprite_type() != 0x6c)
                    {
                        self.sprite_slot_view_mut(k).set_state(0);
                    }
                }
                16..=25 => {
                    let k = usize::from(9 - (ordinal - 16));
                    self.ancilla_slot_view_mut(k).clear();
                }
                26 => self.follower_link_state_mut().clear_ancilla_pickup_flag(),
                27 => self.sprite_system_mut().set_limit_instance(0),
                _ => unreachable!("Sprite_DisableAll action ordinal is bounded"),
            }
        }
    }

    pub(in crate::zelda_rtl) fn complete_sprite_disable_after_states(&mut self, slot: u8) {
        self.apply_sprite_disable_actions_through(
            Some(DungeonSpriteDisableCpuProgress::SpriteStatesThrough { slot }),
            DungeonSpriteDisableCpuProgress::SpriteLimitInstanceCleared,
        );
        self.sprite_disable_all_after_limit_instance();
    }

    fn sprite_disable_all_after_limit_instance(&mut self) {
        self.sprite_disable_all_before_garnish_clear();
        self.complete_sprite_disable_garnish_clear(30);
    }

    pub(in crate::zelda_rtl) fn sprite_disable_all_before_garnish_clear(&mut self) {
        self.game_state.sprite_battle.clear_item_drop_counter();
        self.game_state.archery_game.clear_hit_counter();
        self.game_state.archery_game.set_arrows_left(0);
        self.game_state.sprites.garnish_runtime.clear_active_type();
        self.dungeon_room_effects_mut().clear_trap_trigger_latch();
        self.dungeon_room_effects_mut()
            .set_activate_bomb_trap_overlord(0);
        self.attract_scene_mut().clear_intro_palette_flash_count();
        self.sprite_workspace_mut().set_reset_scratch_a(0);
        self.sprite_workspace_mut().set_reset_scratch_b(0);
        self.follower_link_state_mut().clear_menu_block();
        self.game_state.sprites.garnish_runtime.clear_boulder_trap_count();
        self.sprite_system_mut().set_chr_halfslot_state(0);
        self.game_state.minigame.clear_is_archer_or_shovel_game();
        for k in (0..8).rev() {
            self.overlord_slot_view_mut(k).clear();
        }
    }

    pub(in crate::zelda_rtl) fn complete_sprite_disable_garnish_clear(&mut self, remaining: u8) {
        assert!(remaining <= 30);
        for k in (0..usize::from(remaining)).rev() {
            let value = 0;
            self.garnish_slot_view_mut(k).set_garnish_type(value);
        }
    }

    // void Sprite_ResetAll_noDisable() {  // 89c452
    //   haunted_grove_flute_event_latch = 0;
    //   sprite_alert_flag = 0;
    //   overworld_boulder_trap_count = 0;
    //   MESSAGE_OR_SPRITE_STATE_CACHE = 0;
    //   sprite_chr_halfslot_state = 0;
    //   sprite_limit_instance = 0;
    //   sort_sprites_setting = 0;
    //   if (follower_indicator != 13)
    //     super_bomb_indicator_unk2 = 0xfe;
    //   memset(sprite_where_in_room, 0, 0x1000);
    //   memset(overworld_sprite_was_loaded, 0, 0x200);
    //   memset(dungeon_room_history, 0xff, 8);
    // }
    pub(in crate::zelda_rtl) fn sprite_reset_all_no_disable(&mut self) {
        self.sprite_reset_all_no_disable_fixed_prefix();
        self.sprite_reset_all_no_disable_after_fixed_prefix();
    }

    pub(in crate::zelda_rtl) fn sprite_reset_all_no_disable_fixed_prefix(&mut self) {
        self.game_state.sprites.garnish_runtime
            .clear_haunted_grove_flute_event_latch();
        self.sprite_system_mut().set_alert_flag(0);
        self.game_state.sprites.garnish_runtime.clear_boulder_trap_count();
        self.messaging_state_mut()
            .clear_message_or_sprite_state_cache();
        self.sprite_system_mut().set_chr_halfslot_state(0);
        self.sprite_system_mut().set_limit_instance(0);
        self.oam_state_mut().clear_sprite_sorting_setting();
        if self.game_state.sprites.follower_runtime.indicator() != 13 {
            self.set_super_bomb_indicator_timer(0xfe);
        }
    }

    pub(in crate::zelda_rtl) fn sprite_reset_all_no_disable_after_fixed_prefix(&mut self) {
        self.sprite_workspace_mut().clear_where_in_room();
        self.sprite_reset_all_after_room_mask_clear();
    }

    pub(super) fn sprite_reset_all_after_room_mask_clear(&mut self) {
        self.clear_all_overworld_sprite_loaded_masks();
        self.game_state.dungeon.room_tracking.reset_room_history();
    }

    pub(in crate::zelda_rtl) fn sprite_reload_all_overworld(&mut self) {
        self.sprite_disable_all();
        self.sprite_overworld_reload_all_just_load();
    }

    pub(in crate::zelda_rtl) fn sprite_begin_reload_all_overworld(&mut self) {
        self.sprite_disable_all();
        self.sprite_reset_all_no_disable();
    }

    pub(in crate::zelda_rtl) fn sprite_overworld_reload_all_just_load(&mut self) {
        self.sprite_reset_all_no_disable();
        self.overworld_load_sprites();
        self.sprite_activate_all_proxima();
    }

    pub(in crate::zelda_rtl) fn sprite_finish_reload_all_overworld(&mut self) {
        self.overworld_load_sprites();
        self.sprite_activate_all_proxima();
    }

    pub(in crate::zelda_rtl) fn overworld_load_sprites(&mut self) -> usize {
        let area = self.game_state.world.region.overworld_area();
        let area_lo = self.game_state.world.region.overworld_area_low() as usize;
        self.game_state.sprites.garnish_runtime.set_sprcoll_x_base((area & 7) << 9);
        self.game_state.sprites.garnish_runtime
            .set_sprcoll_y_base((((area & 0x3f) >> 2) & 0x0e) << 8);
        let size = u16::from(OVERWORLD_AREA_SPRCOLL_SIZES[area_lo]) << 8;
        self.game_state.sprites.garnish_runtime.set_sprcoll_x_size(size);
        self.game_state.sprites.garnish_runtime.set_sprcoll_y_size(size);

        let base = match self.game_state.inventory.save_progress.progress_indicator() {
            3 => 2,
            2 => 1,
            _ => 0,
        };
        let Some(offsets) = self.asset_raw(159).map(Vec::from) else {
            return 0;
        };
        let Some(sprites) = self.asset_raw(160).map(Vec::from) else {
            return 0;
        };
        let offs_idx = (area as usize + base * 144) * 2;
        if offs_idx + 1 >= offsets.len() {
            return 0;
        }
        let mut src = read_word_from_slice(&offsets, offs_idx) as usize;
        let mut sprite_records = 0usize;
        while src < sprites.len() && sprites[src] != 0xff {
            if src + 2 >= sprites.len() {
                break;
            }
            sprite_records += 1;
            if sprites[src + 2] == 0xf4 {
                self.game_state.sprites.garnish_runtime.increment_boulder_trap_count();
                src += 3;
                continue;
            }

            let r2 = (sprites[src] >> 4) << 2;
            let r6 = (sprites[src + 1] >> 4).wrapping_add(r2);
            let r5 = (sprites[src + 1] & 0x0f) | (sprites[src] << 4);
            let idx = usize::from(r5) | (usize::from(r6) << 8);
            let value = sprites[src + 2].wrapping_add(1);
            self.set_overworld_sprite_presence_marker(idx, value);
            src += 3;
        }
        sprite_records
    }

    pub(in crate::zelda_rtl) fn sprite_activate_all_proxima(&mut self) -> usize {
        let saved_bg2_h = self.game_state.display.ppu_scroll_copy.bg2_h_copy2();
        let saved_scroll_delta = self.overworld_horizontal_scroll_delta_low();
        self.set_overworld_horizontal_scroll_delta_low(0xff);
        let extension: u16 = if self
            .game_state
            .enhanced_features
            .has(FEATURES0_EXTEND_SCREEN64_SPRITE)
        {
            0x40
        } else {
            0
        };
        self.set_bg2_x(saved_bg2_h.wrapping_sub(extension));
        let columns = 22 + (extension >> 3);
        let mut in_bounds_proximity_checks = 0usize;
        for _ in 0..columns {
            let x = self
                .game_state
                .display
                .ppu_scroll_copy
                .bg2_h_copy2()
                .wrapping_sub(0x10)
                .wrapping_sub(extension);
            let mut y = self
                .game_state
                .display
                .ppu_scroll_copy
                .bg2_v_copy2()
                .wrapping_sub(0x30);
            for _ in 0..22 {
                in_bounds_proximity_checks +=
                    usize::from(self.sprite_overworld_proximity_motivated_load(x, y));
                y = y.wrapping_add(16);
            }
            let bg2_h = self
                .game_state
                .display
                .ppu_scroll_copy
                .bg2_h_copy2()
                .wrapping_add(16);
            self.set_bg2_x(bg2_h);
        }
        self.set_overworld_horizontal_scroll_delta_low(saved_scroll_delta);
        self.set_bg2_x(saved_bg2_h);
        in_bounds_proximity_checks
    }

    pub(in crate::zelda_rtl) fn sprite_proximity_activation(&mut self) {
        if self.game_state.frame.submodule != 0 {
            self.sprite_activate_when_proximal();
            self.sprite_activate_when_proximal_big();
        } else {
            if self.game_state.sprites.system.ranged_based_toggler() & 1 == 0 {
                self.sprite_activate_when_proximal();
            }
            if self.game_state.sprites.system.ranged_based_toggler() & 1 != 0 {
                self.sprite_activate_when_proximal_big();
            }
            self.sprite_system_mut().increment_ranged_based_toggler();
        }
    }

    pub(in crate::zelda_rtl) fn sprite_activate_when_proximal(&mut self) -> usize {
        if self.overworld_horizontal_scroll_delta_low() == 0 {
            return 0;
        }
        let xt: u16 = if self
            .game_state
            .enhanced_features
            .has(FEATURES0_EXTEND_SCREEN64_SPRITE)
        {
            0x40
        } else {
            0
        };
        let x = self
            .game_state
            .display
            .ppu_scroll_copy
            .bg2_h_copy2()
            .wrapping_add(if sign8(self.overworld_horizontal_scroll_delta_low()) {
                0u16.wrapping_sub(0x10).wrapping_sub(xt)
            } else {
                0x110u16.wrapping_add(xt)
            });
        let mut y = self
            .game_state
            .display
            .ppu_scroll_copy
            .bg2_v_copy2()
            .wrapping_sub(0x30);
        let mut in_bounds_proximity_checks = 0usize;
        for _ in (0..=21).rev() {
            in_bounds_proximity_checks +=
                usize::from(self.sprite_overworld_proximity_motivated_load(x, y));
            y = y.wrapping_add(16);
        }
        in_bounds_proximity_checks
    }

    pub(in crate::zelda_rtl) fn sprite_activate_when_proximal_big(&mut self) {
        if self.overworld_vertical_scroll_delta_low() == 0 {
            return;
        }
        let xt: u16 = if self
            .game_state
            .enhanced_features
            .has(FEATURES0_EXTEND_SCREEN64_SPRITE)
        {
            0x40
        } else {
            0
        };
        let mut x = self
            .game_state
            .display
            .ppu_scroll_copy
            .bg2_h_copy2()
            .wrapping_sub(0x30)
            .wrapping_sub(xt);
        let y = self
            .game_state
            .display
            .ppu_scroll_copy
            .bg2_v_copy2()
            .wrapping_add(if sign8(self.overworld_vertical_scroll_delta_low()) {
                0u16.wrapping_sub(0x10)
            } else {
                0x110
            });
        for _ in (0..=(21 + (xt >> 3))).rev() {
            self.sprite_overworld_proximity_motivated_load(x, y);
            x = x.wrapping_add(16);
        }
    }

    pub(in crate::zelda_rtl) fn sprite_overworld_proximity_motivated_load(&mut self, x: u16, y: u16) -> bool {

        let sprcoll_x_base = self.game_state.sprites.garnish_runtime.sprcoll_x_word();
        let sprcoll_y_base = self.game_state.sprites.garnish_runtime.sprcoll_y_word();
        let xt = x.wrapping_sub(sprcoll_x_base);
        let yt = y.wrapping_sub(sprcoll_y_base);

        // $09:C6F5..C700: REP and X bound, entering M8/X8.

        if xt >= self.game_state.sprites.garnish_runtime.sprcoll_x_size() {

            // $09:C72E SEP has two incoming M widths. Keep its exact scalar
            // until the marker format can express that contract; no alias.


            return false;
        }
        // $09:C702..C70E: the Y bound executes only after the X guard.

        if yt >= self.game_state.sprites.garnish_runtime.sprcoll_y_size() {


            return false;
        }
        // $09:C710..C72A owns only the child JSR, never Proxima's body.

        let r1 = (((yt >> 8) * 4) | (xt >> 8)) as u8;
        let r0 = ((y & 0x00f0) | ((x >> 4) & 0x000f)) as u8;
        self.overworld_load_proxima_sprite_if_alive((u16::from(r1) << 8) | u16::from(r0));
         // PLX after the actual child return.
         // $09:C72E SEP #$20.

        true
    }

    pub(in crate::zelda_rtl) fn overworld_load_proxima_sprite_if_alive(&mut self, blk: u16) {

        // $09:C739..C74B, M8/X8; the shared C76F RTS belongs here.

        let sprite_to_spawn = self
            .game_state
            .sprites
            .overworld_sprite_presence
            .marker(blk as usize);
        if sprite_to_spawn == 0 {

            return;
        }

        let loadedmask = 0x80u8 >> (blk & 7);
        // $09:C74D..C76A, no C731,Y page crossing for Y=0..7.

        if self
            .game_state
            .sprites
            .overworld_sprite_loaded
            .is_loaded(blk, loadedmask)
        {

            return;
        }

         // $09:C76C JSR only.

        if sprite_to_spawn >= 0xf4 {
            let k = self.alloc_overlord();
            if k < 0 {
                return;
            }
            let k = k as usize;
            self.set_overworld_sprite_loaded_mask(blk, loadedmask);
            self.overlord_slot_view_mut(k).set_sprite_block_pos(blk);
            self.overlord_slot_view_mut(k)
                .set_overlord_type(sprite_to_spawn.wrapping_sub(0xf3));
            let x_low = ((blk << 4) & 0x00f0) as u8
                + if self.overlord_slot_view(k).overlord_type() == 1 {
                    8
                } else {
                    0
                };
            let x_high = (((blk >> 8) & 3) as u8).wrapping_add(
                (self.game_state.sprites.garnish_runtime.sprcoll_x_word() >> 8) as u8,
            );
            self.overlord_slot_view_mut(k)
                .set_x(u16::from(x_low) | (u16::from(x_high) << 8));
            let y_low = (blk & 0x00f0) as u8;
            let y_high = ((blk >> 10) as u8).wrapping_add(
                (self.game_state.sprites.garnish_runtime.sprcoll_y_word() >> 8) as u8,
            );
            self.overlord_slot_view_mut(k)
                .set_y(u16::from(y_low) | (u16::from(y_high) << 8));
            self.overlord_slot_view_mut(k).set_floor(0);
            let area = self.game_state.world.region.overworld_area_low();
            self.overlord_slot_view_mut(k).set_spawned_area(area);
            self.overlord_slot_view_mut(k).set_gen2(0);
            self.overlord_slot_view_mut(k).set_gen1(0);
            self.overlord_slot_view_mut(k).set_gen3(0);
        } else {
            let k = self.overworld_alloc_sprite(sprite_to_spawn);
            if k < 0 {
                return;
            }
            let k = k as usize;
            self.set_overworld_sprite_loaded_mask(blk, loadedmask);
            self.sprite_slot_view_mut(k).set_n_word(blk);
            let value = sprite_to_spawn.wrapping_sub(1);
            self.sprite_slot_view_mut(k).set_sprite_type(value);
            let value = 8;
            self.sprite_slot_view_mut(k).set_state(value);
            let value = ((blk << 4) & 0x00f0) as u8;
            self.sprite_slot_view_mut(k).set_x_low(value);
            let value = (blk & 0x00f0) as u8;
            self.sprite_slot_view_mut(k).set_y_low(value);
            let value = (((blk >> 8) & 3) as u8).wrapping_add(
                (self.game_state.sprites.garnish_runtime.sprcoll_x_word() >> 8) as u8,
            );
            self.sprite_slot_view_mut(k).set_x_high(value);
            let value = ((blk >> 10) as u8).wrapping_add(
                (self.game_state.sprites.garnish_runtime.sprcoll_y_word() >> 8) as u8,
            );
            self.sprite_slot_view_mut(k).set_y_high(value);
            let value = 0;
            self.sprite_slot_view_mut(k).set_floor(value);
            let value = 0;
            self.sprite_slot_view_mut(k).set_subtype(value);
            let value = 0;
            self.sprite_slot_view_mut(k).set_die_action(value);
        }
    }

    pub(in crate::zelda_rtl) fn dungeon_reset_sprites(&mut self) {
        self.dungeon_reset_sprites_before_room_load();
        self.dungeon_load_sprites();
    }

    pub(in crate::zelda_rtl) fn dungeon_reset_sprites_through_cpu_progress(
        &mut self,
        progress: DungeonResetSpritesCpuProgress,
    ) {
        match progress {
            DungeonResetSpritesCpuProgress::Cache { slot, field } => {
                self.dungeon_cache_trans_sprites_through_cpu_progress(slot, field);
            }
            DungeonResetSpritesCpuProgress::Disable(progress) => {
                if self.game_state.world.location.is_indoors() {
                    self.dungeon_cache_trans_sprites();
                }
                self.follower_link_state_mut().clear_picking_throw_state();
                self.follower_link_state_mut().clear_state_bits();
                self.apply_sprite_disable_actions_through(None, progress);
            }
            DungeonResetSpritesCpuProgress::SpritesDisabled => {
                self.dungeon_reset_sprites_through_sprite_disable_all();
            }
            DungeonResetSpritesCpuProgress::GarnishTypesThrough { slot } => {
                assert!(slot < 30);
                if self.game_state.world.location.is_indoors() {
                    self.dungeon_cache_trans_sprites();
                }
                self.follower_link_state_mut().clear_picking_throw_state();
                self.follower_link_state_mut().clear_state_bits();
                self.apply_sprite_disable_actions_through(
                    None, DungeonSpriteDisableCpuProgress::SpriteLimitInstanceCleared,
                );
                self.sprite_disable_all_before_garnish_clear();
                for k in (usize::from(slot)..30).rev() {
                    self.garnish_slot_view_mut(k).set_garnish_type(0);
                }
            }
            DungeonResetSpritesCpuProgress::CollisionXSizeSet => {
                self.dungeon_reset_sprites_through_sprite_disable_all();
                self.game_state.sprites.garnish_runtime.set_sprcoll_x_size(0xffff);
            }
            DungeonResetSpritesCpuProgress::RoomHistorySearchStarted => {
                self.dungeon_reset_sprites_through_sprite_disable_all();
                self.dungeon_reset_sprites_set_collision_sizes();
            }
            DungeonResetSpritesCpuProgress::Load(progress) => {
                self.dungeon_reset_sprites_before_room_load();
                self.dungeon_load_sprites_through_cpu_progress(progress);
            }
            DungeonResetSpritesCpuProgress::LoadStarted => {
                self.dungeon_reset_sprites_before_room_load();
                self.dungeon_load_sprites_prefix();
            }
            DungeonResetSpritesCpuProgress::LoadBeforeOrigin => {
                self.dungeon_reset_sprites_before_room_load();
            }
        }
    }

    pub(in crate::zelda_rtl) fn dungeon_resume_reset_sprites_after_cpu_progress(
        &mut self,
        progress: DungeonResetSpritesCpuProgress,
    ) {
        match progress {
            DungeonResetSpritesCpuProgress::Cache { slot, field } => {
                self.dungeon_resume_cache_trans_sprites_after_cpu_progress(slot, field);
                self.dungeon_reset_sprites_after_cache_before_room_load();
                self.dungeon_load_sprites();
            }
            DungeonResetSpritesCpuProgress::Disable(progress) => {
                if progress != DungeonSpriteDisableCpuProgress::SpriteLimitInstanceCleared {
                    self.apply_sprite_disable_actions_through(
                        Some(progress),
                        DungeonSpriteDisableCpuProgress::SpriteLimitInstanceCleared,
                    );
                }
                self.sprite_disable_all_after_limit_instance();
                self.dungeon_reset_sprites_after_sprite_disable_before_room_load();
                self.dungeon_load_sprites();
            }
            DungeonResetSpritesCpuProgress::SpritesDisabled => {
                self.dungeon_reset_sprites_after_sprite_disable_before_room_load();
                self.dungeon_load_sprites();
            }
            DungeonResetSpritesCpuProgress::GarnishTypesThrough { slot } => {
                assert!(slot < 30);
                self.complete_sprite_disable_garnish_clear(slot);
                self.dungeon_reset_sprites_after_sprite_disable_before_room_load();
                self.dungeon_load_sprites();
            }
            DungeonResetSpritesCpuProgress::CollisionXSizeSet => {
                self.game_state.sprites.garnish_runtime.set_sprcoll_y_size(0xffff);
                self.dungeon_reset_sprites_after_collision_sizes_before_room_load();
                self.dungeon_load_sprites();
            }
            DungeonResetSpritesCpuProgress::RoomHistorySearchStarted => {
                self.dungeon_reset_sprites_after_collision_sizes_before_room_load();
                self.dungeon_load_sprites();
            }
            DungeonResetSpritesCpuProgress::Load(progress) => {
                self.dungeon_resume_load_sprites_after_cpu_progress(progress);
            }
            DungeonResetSpritesCpuProgress::LoadStarted => {
                if let Some((sprites, start)) = self.dungeon_sprite_records() {
                    self.dungeon_load_sprite_records(&sprites, start);
                }
            }
            DungeonResetSpritesCpuProgress::LoadBeforeOrigin => self.dungeon_load_sprites(),
        }
    }

    /// Advance an already-applied source prefix to a later receipt from the
    /// next timing-authority host call. This is deliberately narrow: the only
    /// cross-host refinements are within `Sprite_DisableAll`,
    /// `Dungeon_CacheTransSprites`, and `Dungeon_LoadSprites`.
    pub(in crate::zelda_rtl) fn dungeon_advance_reset_sprites_cpu_progress(
        &mut self,
        completed: DungeonResetSpritesCpuProgress,
        target: DungeonResetSpritesCpuProgress,
    ) -> bool {
        match (completed, target) {
            (
                DungeonResetSpritesCpuProgress::LoadBeforeOrigin,
                DungeonResetSpritesCpuProgress::LoadBeforeOrigin,
            )
            | (
                DungeonResetSpritesCpuProgress::LoadStarted,
                DungeonResetSpritesCpuProgress::LoadStarted,
            ) => true,
            (
                DungeonResetSpritesCpuProgress::Disable(completed),
                DungeonResetSpritesCpuProgress::Disable(target),
            ) if completed.source_ordinal() <= target.source_ordinal() => {
                if completed != target {
                    self.apply_sprite_disable_actions_through(Some(completed), target);
                }
                true
            }
            (
                DungeonResetSpritesCpuProgress::Cache {
                    slot: completed_slot,
                    field: completed_field,
                },
                DungeonResetSpritesCpuProgress::Cache {
                    slot: target_slot,
                    field: target_field,
                },
            ) if target_slot < completed_slot
                || (target_slot == completed_slot && completed_field <= target_field) =>
            {
                // The C caching loop walks slots 15..0 with the fields of
                // each slot in source order; apply only the delta between
                // the two checkpoints (route host 133571 refined slot 15's
                // `I` to `IgnoreProjectile` at its accepting NMI).
                assert!(target_field <= self.dungeon_cache_last_field(usize::from(target_slot)));
                if target_slot == completed_slot {
                    if completed_field != target_field {
                        self.dungeon_cache_trans_sprite_fields(
                            usize::from(target_slot),
                            Some(completed_field),
                            target_field,
                        );
                    }
                } else {
                    let completed_slot = usize::from(completed_slot);
                    self.dungeon_cache_trans_sprite_fields(
                        completed_slot,
                        Some(completed_field),
                        self.dungeon_cache_last_field(completed_slot),
                    );
                    for k in (usize::from(target_slot) + 1..completed_slot).rev() {
                        self.dungeon_cache_trans_sprite_fields(
                            k,
                            None,
                            self.dungeon_cache_last_field(k),
                        );
                    }
                    self.dungeon_cache_trans_sprite_fields(
                        usize::from(target_slot),
                        None,
                        target_field,
                    );
                }
                true
            }
            (
                DungeonResetSpritesCpuProgress::SpritesDisabled,
                DungeonResetSpritesCpuProgress::CollisionXSizeSet,
            ) => {
                self.game_state.sprites.garnish_runtime.set_sprcoll_x_size(0xffff);
                true
            }
            (
                DungeonResetSpritesCpuProgress::SpritesDisabled,
                DungeonResetSpritesCpuProgress::RoomHistorySearchStarted,
            ) => {
                self.dungeon_reset_sprites_set_collision_sizes();
                true
            }
            (
                DungeonResetSpritesCpuProgress::CollisionXSizeSet,
                DungeonResetSpritesCpuProgress::RoomHistorySearchStarted,
            ) => {
                self.game_state.sprites.garnish_runtime.set_sprcoll_y_size(0xffff);
                true
            }
            (
                DungeonResetSpritesCpuProgress::Load(completed),
                DungeonResetSpritesCpuProgress::Load(target),
            ) => self.dungeon_advance_load_sprites_cpu_progress(completed, target),
            _ => false,
        }
    }

    fn dungeon_advance_load_sprites_cpu_progress(
        &mut self,
        completed: DungeonLoadSpritesCpuProgress,
        target: DungeonLoadSpritesCpuProgress,
    ) -> bool {
        if target.normal_load_ordinal < completed.normal_load_ordinal
            || (target.normal_load_ordinal == completed.normal_load_ordinal
                && target.checkpoint < completed.checkpoint)
        {
            return false;
        }
        if target == completed {
            return true;
        }
        let Some((sprites, start)) = self.dungeon_sprite_records() else {
            return false;
        };
        let mut k = 0usize;
        let mut src = start + 1;
        let mut normal_load_ordinal = 0u16;
        let mut completed_reached = false;
        while src + 2 < sprites.len() && sprites[src] != 0xff {
            let y = sprites[src];
            let x = sprites[src + 1];
            let sprite_type = sprites[src + 2];
            let loads_normal_slot =
                self.dungeon_sprite_record_loads_normal_slot(k, y, x, sprite_type);
            if !completed_reached {
                if loads_normal_slot && normal_load_ordinal == completed.normal_load_ordinal {
                    if k as u8 != completed.slot {
                        return false;
                    }
                    if target.normal_load_ordinal == completed.normal_load_ordinal {
                        if target.slot != completed.slot {
                            return false;
                        }
                        self.dungeon_load_single_sprite_fields(
                            k,
                            y,
                            x,
                            sprite_type,
                            Some(completed.checkpoint),
                            target.checkpoint,
                        );
                        return true;
                    }
                    self.dungeon_load_single_sprite_fields(
                        k,
                        y,
                        x,
                        sprite_type,
                        Some(completed.checkpoint),
                        DungeonSpriteLoadCheckpoint::Complete,
                    );
                    completed_reached = true;
                    k += 1;
                    normal_load_ordinal = normal_load_ordinal.saturating_add(1);
                } else {
                    if Self::dungeon_sprite_record_advances_slot(y, x, sprite_type) {
                        k += 1;
                    }
                    if loads_normal_slot {
                        normal_load_ordinal = normal_load_ordinal.saturating_add(1);
                    }
                }
            } else if loads_normal_slot && normal_load_ordinal == target.normal_load_ordinal {
                if k as u8 != target.slot {
                    return false;
                }
                self.dungeon_load_single_sprite_fields(
                    k,
                    y,
                    x,
                    sprite_type,
                    None,
                    target.checkpoint,
                );
                return true;
            } else {
                k = (self.dungeon_load_single_sprite(k, y, x, sprite_type) + 1) as usize;
                if loads_normal_slot {
                    normal_load_ordinal = normal_load_ordinal.saturating_add(1);
                }
            }
            src += 3;
        }
        false
    }

    pub(in crate::zelda_rtl) fn dungeon_reset_sprites_before_room_load(&mut self) {
        self.dungeon_reset_sprites_through_sprite_disable_all();
        self.dungeon_reset_sprites_after_sprite_disable_before_room_load();
    }

    fn dungeon_reset_sprites_through_sprite_disable_all(&mut self) {
        if self.game_state.world.location.is_indoors() {
            self.dungeon_cache_trans_sprites();
        }
        self.dungeon_reset_sprites_after_cache_through_sprite_disable_all();
    }

    fn dungeon_reset_sprites_after_cache_through_sprite_disable_all(&mut self) {
        {
            self.follower_link_state_mut().clear_picking_throw_state();
            self.follower_link_state_mut().clear_state_bits();
        }
        self.sprite_disable_all();
    }

    fn dungeon_reset_sprites_after_sprite_disable_before_room_load(&mut self) {
        self.dungeon_reset_sprites_set_collision_sizes();
        self.dungeon_reset_sprites_after_collision_sizes_before_room_load();
    }

    fn dungeon_reset_sprites_set_collision_sizes(&mut self) {
        self.game_state.sprites.garnish_runtime.set_sprcoll_x_size(0xffff);
        self.game_state.sprites.garnish_runtime.set_sprcoll_y_size(0xffff);
    }

    fn dungeon_reset_sprites_after_collision_sizes_before_room_load(&mut self) {
        let room = self.game_state.dungeon.room_tracking.room_index2_word();
        let seen =
            (0..4).any(|i| self.game_state.dungeon.room_tracking.room_history_entry(i) == room);
        if !seen {
            let dropped = self.game_state.dungeon.room_tracking.room_history_entry(3);
            for i in (1..4).rev() {
                let prev = self
                    .game_state
                    .dungeon
                    .room_tracking
                    .room_history_entry(i - 1);
                self.game_state.dungeon.room_tracking
                    .set_room_history_entry(i, prev);
            }
            self.game_state.dungeon.room_tracking
                .set_room_history_entry(0, room);
            if dropped != 0xffff {
                self.set_sprite_where_in_room_mask(dropped, 0);
            }
        }
    }

    fn dungeon_reset_sprites_after_cache_before_room_load(&mut self) {
        self.dungeon_reset_sprites_after_cache_through_sprite_disable_all();
        self.dungeon_reset_sprites_after_sprite_disable_before_room_load();
    }

    pub(in crate::zelda_rtl) fn dungeon_load_sprites(&mut self) {

        // $09:C290..C2BE: complete room-list entry, including pointer setup.
        // Partial reset publications bypass this complete-entry marker.

        if let Some((sprites, start)) = self.dungeon_load_sprites_prefix() {
            self.dungeon_load_sprite_records(&sprites, start);
        }
    }

    fn dungeon_load_sprites_prefix(&mut self) -> Option<(Vec<u8>, usize)> {
        let (sprites, start) = self.dungeon_sprite_records()?;
        let room = self.game_state.dungeon.room_tracking.room_index2_word() as usize;

        self.sprite_workspace_mut()
            .set_room_origin_y_high(((room >> 3) & 0xfe) as u8);
        self.sprite_workspace_mut()
            .set_room_origin_x_high(((room & 0x0f) << 1) as u8);
        self.oam_state_mut()
            .set_sprite_sorting_setting(sprites[start]);
        Some((sprites, start))
    }

    fn dungeon_load_sprite_records(&mut self, sprites: &[u8], start: usize) {
        let mut k = 0isize;
        let mut src = start + 1;
        while src < sprites.len() {
            if sprites[src] == 0xff {
                break;
            }
            if src + 2 >= sprites.len() {
                break;
            }
            k = self.dungeon_load_single_sprite(
                k as usize,
                sprites[src],
                sprites[src + 1],
                sprites[src + 2],
            );
            k += 1;
            src += 3;
        }
    }

    fn dungeon_sprite_records(&self) -> Option<(Vec<u8>, usize)> {
        let sprites = self.asset_raw(58).map(Vec::from)?;
        let offsets = self.asset_raw(59).map(Vec::from)?;
        let room = self.game_state.dungeon.room_tracking.room_index2_word() as usize;
        let start = read_word_from_slice(&offsets, room * 2) as usize;
        (start < sprites.len()).then_some((sprites, start))
    }

    /// Resolve the semantic load ordinal from native room records and the
    /// native death mask. Markers, overlords and suppressed records do not
    /// publish a normal sprite; a CPU slot is not a normal-load ordinal.
    pub(in crate::zelda_rtl) fn dungeon_load_progress_for_slot(
        &self,
        slot: u8,
        checkpoint: DungeonSpriteLoadCheckpoint,
    ) -> DungeonLoadSpritesCpuProgress {
        assert!(slot < 16);
        let (sprites, start) = self.dungeon_sprite_records()
            .expect("interrupted room sprite load requires native room records");
        let mut k = 0usize;
        let mut normal_load_ordinal = 0u16;
        let mut src = start + 1;
        while src + 2 < sprites.len() && sprites[src] != 0xff {
            let (y, x, sprite_type) = (sprites[src], sprites[src + 1], sprites[src + 2]);
            if self.dungeon_sprite_record_loads_normal_slot(k, y, x, sprite_type) {
                if k == usize::from(slot) {
                    return DungeonLoadSpritesCpuProgress { normal_load_ordinal, slot, checkpoint };
                }
                normal_load_ordinal += 1;
            }
            if Self::dungeon_sprite_record_advances_slot(y, x, sprite_type) {
                k += 1;
            }
            src += 3;
        }
        panic!("interrupted sprite slot {slot} is not a native normal room load");
    }

    fn dungeon_load_sprites_through_cpu_progress(
        &mut self,
        progress: DungeonLoadSpritesCpuProgress,
    ) {
        let Some((sprites, start)) = self.dungeon_sprite_records() else {
            return;
        };
        let room = self.game_state.dungeon.room_tracking.room_index2_word() as usize;
        self.sprite_workspace_mut()
            .set_room_origin_y_high(((room >> 3) & 0xfe) as u8);
        self.sprite_workspace_mut()
            .set_room_origin_x_high(((room & 0x0f) << 1) as u8);
        self.oam_state_mut()
            .set_sprite_sorting_setting(sprites[start]);

        let mut k = 0isize;
        let mut src = start + 1;
        let mut normal_load_ordinal = 0u16;
        while src + 2 < sprites.len() && sprites[src] != 0xff {
            let y = sprites[src];
            let x = sprites[src + 1];
            let sprite_type = sprites[src + 2];
            let loads_normal_slot =
                self.dungeon_sprite_record_loads_normal_slot(k as usize, y, x, sprite_type);
            if loads_normal_slot && normal_load_ordinal == progress.normal_load_ordinal {
                assert_eq!(
                    k as u8, progress.slot,
                    "translated room sprite slot disagrees with the ROM checkpoint",
                );
                self.dungeon_load_single_sprite_fields(
                    k as usize,
                    y,
                    x,
                    sprite_type,
                    None,
                    progress.checkpoint,
                );
                return;
            }
            k = self.dungeon_load_single_sprite(k as usize, y, x, sprite_type);
            k += 1;
            if loads_normal_slot {
                normal_load_ordinal = normal_load_ordinal.saturating_add(1);
            }
            src += 3;
        }
        panic!(
            "ROM room-load checkpoint normal-load ordinal {} is outside the room sprite list",
            progress.normal_load_ordinal,
        );
    }

    fn dungeon_resume_load_sprites_after_cpu_progress(
        &mut self,
        progress: DungeonLoadSpritesCpuProgress,
    ) {
        let Some((sprites, start)) = self.dungeon_sprite_records() else {
            return;
        };
        let mut k = 0usize;
        let mut src = start + 1;
        let mut normal_load_ordinal = 0u16;
        let mut target_reached = false;
        while src + 2 < sprites.len() && sprites[src] != 0xff {
            let y = sprites[src];
            let x = sprites[src + 1];
            let sprite_type = sprites[src + 2];
            let loads_normal_slot =
                self.dungeon_sprite_record_loads_normal_slot(k, y, x, sprite_type);
            if target_reached {
                k = (self.dungeon_load_single_sprite(k, y, x, sprite_type) + 1) as usize;
            } else if loads_normal_slot && normal_load_ordinal == progress.normal_load_ordinal {
                assert_eq!(
                    k as u8, progress.slot,
                    "translated room sprite slot disagrees with the ROM checkpoint",
                );
                self.dungeon_load_single_sprite_fields(
                    k,
                    y,
                    x,
                    sprite_type,
                    Some(progress.checkpoint),
                    DungeonSpriteLoadCheckpoint::Complete,
                );
                k += 1;
                normal_load_ordinal = normal_load_ordinal.saturating_add(1);
                target_reached = true;
            } else {
                if Self::dungeon_sprite_record_advances_slot(y, x, sprite_type) {
                    k += 1;
                }
                if loads_normal_slot {
                    normal_load_ordinal = normal_load_ordinal.saturating_add(1);
                }
            }
            src += 3;
        }
        assert!(
            target_reached,
            "ROM room-load checkpoint normal-load ordinal {} is outside the room sprite list",
            progress.normal_load_ordinal,
        );
    }

    fn dungeon_sprite_record_advances_slot(y: u8, x: u8, sprite_type: u8) -> bool {
        if sprite_type == 0xe4 && (y == 0xfe || y == 0xfd) {
            return false;
        }
        if sprite_type != 0xe4 && x >= 0xe0 {
            return false;
        }
        true
    }

    fn dungeon_sprite_record_loads_normal_slot(
        &self,
        k: usize,
        y: u8,
        x: u8,
        sprite_type: u8,
    ) -> bool {
        Self::dungeon_sprite_record_advances_slot(y, x, sprite_type)
            && (sprite_init_value(SPRITE_INIT_DEFL_BITS_TABLE, sprite_type) & 1 != 0
                || self.sprite_where_in_room_mask(
                    self.game_state.dungeon.room_tracking.room_index2_word(),
                ) & (1 << k)
                    == 0)
    }

    pub(in crate::zelda_rtl) fn dungeon_load_single_sprite(
        &mut self,
        k: usize,
        y: u8,
        x: u8,
        sprite_type: u8,
    ) -> isize {
        if sprite_type == 0xe4 {
            if y == 0xfe || y == 0xfd {
                if k != 0 {
                    let value = if y == 0xfe { 1 } else { 2 };
                    self.sprite_slot_view_mut(k - 1).set_die_action(value);
                }
                return k as isize - 1;
            }
        } else if x >= 0xe0 {
            self.dungeon_load_single_overlord(&[y, x, sprite_type]);
            return k as isize - 1;
        }

        if sprite_init_value(SPRITE_INIT_DEFL_BITS_TABLE, sprite_type) & 1 == 0
            && self
                .sprite_where_in_room_mask(self.game_state.dungeon.room_tracking.room_index2_word())
                & (1 << k)
                != 0
        {
            return k as isize;
        }

        self.dungeon_load_single_sprite_fields(
            k,
            y,
            x,
            sprite_type,
            None,
            DungeonSpriteLoadCheckpoint::Complete,
        );
        k as isize
    }

    fn dungeon_load_single_sprite_fields(
        &mut self,
        k: usize,
        y: u8,
        x: u8,
        sprite_type: u8,
        completed: Option<DungeonSpriteLoadCheckpoint>,
        through: DungeonSpriteLoadCheckpoint,
    ) {
        let should_apply = |checkpoint| {
            completed.is_none_or(|completed| checkpoint > completed) && checkpoint <= through
        };
        if should_apply(DungeonSpriteLoadCheckpoint::State) {
            self.sprite_slot_view_mut(k).set_state(8);
        }
        if should_apply(DungeonSpriteLoadCheckpoint::TempY) {
            self.game_state.scratch_counter.set(y);
        }
        if should_apply(DungeonSpriteLoadCheckpoint::Floor) {
            self.sprite_slot_view_mut(k).set_floor(y >> 7);
        }
        let y_coord = (((y as u16) << 4) & 0x01ff)
            + ((self.game_state.sprites.workspace.room_origin_y_high() as u16) << 8);
        if should_apply(DungeonSpriteLoadCheckpoint::YLow) {
            self.sprite_slot_view_mut(k).set_y_low(y_coord as u8);
        }
        if should_apply(DungeonSpriteLoadCheckpoint::YHigh) {
            self.sprite_slot_view_mut(k)
                .set_y_high((y_coord >> 8) as u8);
        }
        if should_apply(DungeonSpriteLoadCheckpoint::SharedX) {
            self.sprite_workspace_mut().set_shared_scratch_a(x);
        }
        let x_coord = (((x as u16) << 4) & 0x01ff)
            + ((self.game_state.sprites.workspace.room_origin_x_high() as u16) << 8);
        if should_apply(DungeonSpriteLoadCheckpoint::XLow) {
            self.sprite_slot_view_mut(k).set_x_low(x_coord as u8);
        }
        if should_apply(DungeonSpriteLoadCheckpoint::XHigh) {
            self.sprite_slot_view_mut(k)
                .set_x_high((x_coord >> 8) as u8);
        }
        if should_apply(DungeonSpriteLoadCheckpoint::Type) {
            self.sprite_slot_view_mut(k).set_sprite_type(sprite_type);
        }
        if should_apply(DungeonSpriteLoadCheckpoint::SubtypeClear) {
            self.sprite_slot_view_mut(k).set_subtype(0);
        }
        if should_apply(DungeonSpriteLoadCheckpoint::TempSubtype) {
            let counter = (self.game_state.scratch_counter.value() & 0x60) >> 2;
            self.game_state.scratch_counter.set(counter);
        }
        if should_apply(DungeonSpriteLoadCheckpoint::SubtypeFinal) {
            let subtype = self.game_state.scratch_counter.value() | (x >> 5);
            self.sprite_slot_view_mut(k).set_subtype(subtype);
        }
        if should_apply(DungeonSpriteLoadCheckpoint::SpawnIndex) {
            self.sprite_slot_view_mut(k).set_n(k as u8);
        }
        if should_apply(DungeonSpriteLoadCheckpoint::Complete) {
            self.sprite_slot_view_mut(k).set_die_action(0);
        }
    }

    // void Dungeon_LoadSingleOverlord(const uint8 *src) {  // 89c3e8
    //   int k = AllocOverlord();
    //   if (k < 0)
    //     return;
    //   uint8 y = src[0], x = src[1], type = src[2];
    //   overlord_type[k] = type;
    //   overlord_floor[k] = (y >> 7);
    //   int t = ((y << 4) & 0x1ff) + (SPRITE_ROOM_ORIGIN_Y_HI << 8);
    //   overlord_y_lo[k] = t;
    //   overlord_y_hi[k] = t >> 8;
    //   t = ((x << 4) & 0x1ff) + (SPRITE_ROOM_ORIGIN_X_HI << 8);
    //   overlord_x_lo[k] = t;
    //   overlord_x_hi[k] = t >> 8;
    //   overlord_spawned_in_area[k] = overworld_area_index;
    //   overlord_gen2[k] = 0;
    //   overlord_gen1[k] = 0;
    //   overlord_gen3[k] = 0;
    //   if (overlord_type[k] == 10 || overlord_type[k] == 11) {
    //     overlord_gen2[k] = 160;
    //   } else if (overlord_type[k] == 3) {
    //     overlord_gen2[k] = 255;
    //     overlord_x_lo[k] -= 8;
    //   }
    // }
    pub(in crate::zelda_rtl) fn dungeon_load_single_overlord(&mut self, src: &[u8]) {
        let k = self.alloc_overlord();
        if k < 0 || src.len() < 3 {
            return;
        }
        let k = k as usize;
        let y = src[0];
        let x = src[1];
        let type_ = src[2];
        self.overlord_slot_view_mut(k).set_overlord_type(type_);
        self.overlord_slot_view_mut(k).set_floor(y >> 7);
        let mut t = (((y as u16) << 4) & 0x01ff)
            + ((self.game_state.sprites.workspace.room_origin_y_high() as u16) << 8);
        self.overlord_slot_view_mut(k).set_y(t);
        t = (((x as u16) << 4) & 0x01ff)
            + ((self.game_state.sprites.workspace.room_origin_x_high() as u16) << 8);
        self.overlord_slot_view_mut(k).set_x(t);
        let area = self.game_state.world.region.overworld_area_low();
        self.overlord_slot_view_mut(k).set_spawned_area(area);
        self.overlord_slot_view_mut(k).set_gen2(0);
        self.overlord_slot_view_mut(k).set_gen1(0);
        self.overlord_slot_view_mut(k).set_gen3(0);
        if self.overlord_slot_view(k).overlord_type() == 10
            || self.overlord_slot_view(k).overlord_type() == 11
        {
            self.overlord_slot_view_mut(k).set_gen2(160);
        } else if self.overlord_slot_view(k).overlord_type() == 3 {
            self.overlord_slot_view_mut(k).set_gen2(255);
            self.overlord_slot_view_mut(k).subtract_x_low(8);
        }
    }

    // void ExecuteCachedSprites() {  // 9de9da
    //   ...see sprite.c...
    // }
    pub(in crate::zelda_rtl) fn execute_cached_sprites(&mut self) {
        if self.game_state.world.location.is_outdoors()
            || self.game_state.frame.submodule == 0
            || self.game_state.frame.submodule == 14
            || self.game_state.sprites.system.alt_sprites_flag() == 0
        {
            self.sprite_system_mut().clear_alt_sprites_flag();
            return;
        }
        for i in (0..16).rev() {
            self.sprite_system_mut().set_cur_object_index(i as u8);
            if self.cached_sprite_slot(i).is_active() {
                self.uncache_and_execute_sprite(i);
            }
        }
    }

    pub(in crate::zelda_rtl) fn uncache_and_execute_sprite(&mut self, k: usize) {
        let mut bak = [0u8; 24];
        self.cached_sprite_slot_mut(k).load_cached_into_live(&mut bak);
        self.sprite_execute_single(k);
        if self.sprite_slot_view(k).pause() != 0 {
            self.cached_sprite_slot_mut(k).clear_state();
        }
        self.cached_sprite_slot_mut(k)
            .restore_live_from_backup(&bak);
    }

    // void Dungeon_CacheTransSprites() {  // 89c176
    //   ...see sprite.c...
    // }
    pub(in crate::zelda_rtl) fn dungeon_cache_trans_sprites(&mut self) {


        // $09:C176..C22E, M8/X8: complete cache loop, excluding no children.

        if self.game_state.world.location.is_outdoors() {


            return;
        }

        let value = self.game_state.world.location.indoor_flag();
        self.sprite_system_mut().set_alt_sprites_flag(value);
        for k in (0..16usize).rev() {

            if self.sprite_slot_view(k).pause() != 0 {

            } else {

                if self.sprite_slot_view(k).state() == 4 {

                } else {

                    if self.sprite_slot_view(k).state() == 10 {  }
                }
            }
            self.dungeon_cache_trans_sprite_fields(k, None, self.dungeon_cache_last_field(k));


        }

    }

    fn dungeon_cache_trans_sprites_through_cpu_progress(
        &mut self,
        target_slot: u8,
        through: CachedSpriteCacheField,
    ) {
        assert!(self.game_state.world.location.is_indoors());
        let indoor_flag = self.game_state.world.location.indoor_flag();
        self.sprite_system_mut().set_alt_sprites_flag(indoor_flag);
        for k in (usize::from(target_slot)..16).rev() {
            if k == usize::from(target_slot) {
                assert!(through <= self.dungeon_cache_last_field(k));
                self.dungeon_cache_trans_sprite_fields(k, None, through);
                return;
            }
            self.dungeon_cache_trans_sprite_fields(k, None, self.dungeon_cache_last_field(k));
        }
        unreachable!("cache checkpoint slot is outside the 16-slot C loop");
    }

    fn dungeon_resume_cache_trans_sprites_after_cpu_progress(
        &mut self,
        target_slot: u8,
        completed: CachedSpriteCacheField,
    ) {
        assert!(self.game_state.world.location.is_indoors());
        let target_slot = usize::from(target_slot);
        assert!(completed <= self.dungeon_cache_last_field(target_slot));
        self.dungeon_cache_trans_sprite_fields(
            target_slot,
            Some(completed),
            self.dungeon_cache_last_field(target_slot),
        );
        for k in (0..target_slot).rev() {
            self.dungeon_cache_trans_sprite_fields(k, None, self.dungeon_cache_last_field(k));
        }
    }

    fn dungeon_cache_last_field(&self, k: usize) -> CachedSpriteCacheField {
        let slot = self.sprite_slot_view(k);
        if slot.pause() != 0 || matches!(slot.state(), 4 | 10) {
            CachedSpriteCacheField::YHigh
        } else {
            CachedSpriteCacheField::IgnoreProjectile
        }
    }

    fn dungeon_cache_trans_sprite_fields(
        &mut self,
        k: usize,
        completed: Option<CachedSpriteCacheField>,
        through: CachedSpriteCacheField,
    ) {
        for field in CachedSpriteCacheField::C_SOURCE_ORDER {
            if completed.is_none_or(|completed| field > completed) && field <= through {
                self.cached_sprite_slot_mut(k).cache_field_from_live(field);
            }
        }
    }
}
