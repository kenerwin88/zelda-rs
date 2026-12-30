//! Magic Bat, Happiness Pond, Beamos laser, Lumberjacks, Debirando, Wall Cannon, Purple Chest, and Smithy prep.

use super::*;

impl ZeldaState {
    pub(in crate::zelda_rtl) fn sprite_3_a_magic_bat(&mut self, k: usize) {
        const WAIT_FOR_LINK: u8 = 0;
        const FLY: u8 = 1;
        const CAST_LIGHTNING: u8 = 2;
        const EXPLAIN_MAGIC: u8 = 3;
        const DISAPPEAR: u8 = 4;

        if self.sprite_slot_view(k).head_direction() != 0 {
            self.sprite_mad_batter_bolt(k);
            return;
        }

        if self.sprite_slot_view(k).ai_state() != WAIT_FOR_LINK {
            self.sprite_draw_single_large(k);
        }
        if self.sprite_return_if_inactive(k) {
            return;
        }
        self.sprite_move_xy(k);
        self.sprite_move_z(k);

        match self.sprite_slot_view(k).ai_state() {
            WAIT_FOR_LINK => {
                if self
                    .game_state
                    .inventory
                    .player_resources
                    .magic_consumption_level()
                    >= 2
                    || !self.sprite_check_damage_to_link_same_layer(k)
                {
                    return;
                }
                for i in (0..=4).rev() {
                    if self.ancilla_slot_view(i).ancilla_type() == 0x1a {
                        self.sprite_spawn_superficial_bomb_blast(k);
                        self.sprite_sfx_queue_sfx1_with_pan(k, 0x0d);
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.increment_ai_state();
                        sprite.set_a(20);
                        self.follower_link_state_mut().immobilize();
                        self.sprite_slot_view_mut(k).or_oam_flags(32);
                        return;
                    }
                }
            }
            FLY => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.sprite_slot_view_mut(k).decrement_a();
                    let delay_main = self.sprite_slot_view(k).a();
                    self.sprite_slot_view_mut(k).set_delay_main(delay_main);
                    if self.sprite_slot_view(k).delay_main() != 1 {
                        let z_velocity = self.sprite_slot_view(k).delay_main() >> 2;
                        self.sprite_slot_view_mut(k).set_z_velocity(z_velocity);
                        let idx = (self.sprite_slot_view(k).a() & 1) as usize;
                        self.sprite_slot_view_mut(k)
                            .add_x_velocity(MAGIC_BAT_RISING_UP_X_ACCELERATIONS[idx] as u8);
                        self.sprite_slot_view_mut(k).xor_graphics(1);
                    } else {
                        self.sprite_show_message_unconditional(0x110);
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.increment_ai_state();
                        sprite.set_graphics(0);
                        sprite.set_z_velocity(0);
                        sprite.set_x_velocity(0);
                        sprite.set_delay_main(255);
                    }
                }
            }
            CAST_LIGHTNING => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.increment_ai_state();
                    sprite.set_delay_aux1(64);
                }
                let idx = ((self.sprite_slot_view(k).delay_main() >> 1) & 7) as usize;
                self.sprite_slot_view_mut(k)
                    .masked_or_oam_flags(!0x0e, MAGIC_BAT_LIGHTNING_OAM_FLAG_SEQUENCE[idx]);
                if self.sprite_slot_view(k).delay_main() == 240 {
                    self.sprite_magic_bat_spawn_lightning(k);
                }
            }
            EXPLAIN_MAGIC => {
                if self.sprite_slot_view(k).delay_aux1() == 0 {
                    self.sprite_show_message_unconditional(0x111);
                    self.palette_restore_bg_and_hud();
                    self.increment_cgram_update_flag();
                    self.sprite_slot_view_mut(k).increment_ai_state();
                    self.game_state.inventory.player_resources.set_magic_consumption_level(1);
                    self.hud_refresh_icon();
                } else if self.sprite_slot_view(k).delay_aux1() == 0x10 {
                    self.attract_scene_mut().set_intro_palette_flash_count(0x10);
                }
            }
            DISAPPEAR => {
                self.sprite_spawn_dummy_death_animation(k);
                self.sprite_slot_view_mut(k).set_state(0);
                self.follower_link_state_mut().clear_immobilized();
            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn sprite_72_fairy_pond(&mut self, k: usize) {
        // The entry conditions and ordinary pond handoff only. Sparkle and
        // queen suffixes retain their existing, separate pricing boundary.

        if self.sprite_slot_view(k).a() != 0 {
            self.sprite_slot_view_mut(k).decrement_c();
            if self.sprite_slot_view(k).c() == 0 {
                self.sprite_slot_view_mut(k).set_state(0);
            }
            let graphics = self.sprite_slot_view(k).c() >> 3;
            self.sprite_slot_view_mut(k).set_graphics(graphics);
            self.oam_allocate_from_region_c(4);
            // ROM $06:C3A7
            self.sprite_draw_single_small(k);
            return;
        }

        if self.sprite_slot_view(k).b() != 0 {
            self.faerie_queen_draw(k);
            let graphics = self.game_state.frame.frame_counter >> 4 & 1;
            self.sprite_slot_view_mut(k).set_graphics(graphics);
            if self.game_state.frame.frame_counter & 15 != 0 {
                return;
            }
            let mut info = SpriteSpawnInfo::default();
            let j = self.sprite_spawn_dynamically(k, 0x72, &mut info);
            if j >= 0 {
                let j = j as usize;
                let xoff =
                    WISH_POND_SPARKLE_X_OFFSETS[(self.get_random_number() & 7) as usize] as u16;
                let yoff =
                    WISH_POND_SPARKLE_Y_OFFSETS[(self.get_random_number() & 7) as usize] as u16;
                self.sprite_set_x(j, info.r0_x.wrapping_add(xoff));
                self.sprite_set_y(j, info.r2_y.wrapping_add(yoff));
                let mut slot = self.sprite_slot_view_mut(j);
                slot.set_c(31);
                slot.set_a(31);
                slot.set_flags2(0);
                slot.set_flags3(0x48);
                slot.set_oam_flags(0x48 & 0x0f);
                slot.set_b(1);
            }
            return;
        }

        // $E41A is the safe wrapper: an offscreen double return consumes
        // that wrapper's frame and still reaches this caller's JMP $C41D.
        let _ = self.sprite_prep_oam_coord_or_double_ret(k);

        self.sprite_wish_pond2(k);
    }

    /// Source suffix after Sprite_HappinessPond case 9's
    /// `Link_ReceiveItem(gfx, 0)` (ROM `$86c44c`): nothing observable remains
    /// (the AI-state advance precedes the call in the ROM).
    pub(in crate::zelda_rtl) fn complete_happiness_pond_item_receipt(&mut self, k: usize) {
        debug_assert_eq!(self.sprite_slot_view(k).ai_state(), 10);
    }

    pub(in crate::zelda_rtl) fn sprite_wish_pond2(&mut self, k: usize) {
        self.wish_pond2_draw(k);

        if self.sprite_return_if_inactive(k) {
            return;
        }
        if self.game_state.world.location.dungeon_room() as u8 != 21 {
            self.sprite_wish_pond3(k);
        } else {
            self.sprite_happiness_pond(k);
        }
    }

    pub(in crate::zelda_rtl) fn sprite_wish_pond3(&mut self, k: usize) {
        const OFFER_WISH: u8 = 0;
        const CHECK_ANSWER: u8 = 1;
        const THROW_ITEM: u8 = 2;
        const SUMMON_FAIRY: u8 = 3;
        const FADE_IN: u8 = 4;
        const CHECK_HONESTY: u8 = 5;
        const UPGRADE_ITEM: u8 = 6;
        const RETURN_ITEM: u8 = 7;
        const FADE_OUT: u8 = 8;
        const RESTORE_PALETTE: u8 = 9;
        const RESET: u8 = 10;
        const ASK_AGAIN: u8 = 11;
        const CHECK_SECOND_ANSWER: u8 = 12;
        const RETURN_UNCHANGED: u8 = 13;

        match self.sprite_slot_view(k).ai_state() {
            OFFER_WISH => {
                self.follower_link_state_mut().clear_immobilized();
                if self.sprite_slot_view(k).delay_main() != 0 || self.sprite_check_if_link_is_busy()
                {
                    return;
                }
                if self.sprite_show_message_on_contact(k, 0x14a) & 0x100 != 0 {
                    self.sprite_slot_view_mut(k).set_ai_state(CHECK_ANSWER);
                    self.link_reset_properties_a();
                    self.follower_link_state_mut().set_facing(0);
                    self.sprite_slot_view_mut(k).set_head_direction(0);
                }
            }
            CHECK_ANSWER => {
                if self.multiselect_choice().value() == 0 {
                    self.sprite_show_message_unconditional(0x8a);
                    self.sprite_slot_view_mut(k).set_ai_state(THROW_ITEM);
                    self.follower_link_state_mut().immobilize();
                } else {
                    self.sprite_show_message_unconditional(0x14b);
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_ai_state(OFFER_WISH);
                    sprite.set_delay_main(255);
                }
            }
            THROW_ITEM => {
                self.sprite_slot_view_mut(k).set_ai_state(SUMMON_FAIRY);
                let j = self.multiselect_choice().value() as usize;
                self.sprite_slot_view_mut(k).set_c(j as u8);
                // C reads/clears raw ram[LINK_ITEM_BOW + j]. j (multiselect choice) can be 28-32,
                // beyond the 28-slot native item model, where inventory_item(j)/set_inventory_item(j)
                // silently return 0 / no-op. Use raw RAM for the read and the >=28 clear (the
                // wish-pond grant `t` is derived from this item value, so it diverged).
                let item = self.read_wram_byte(crate::game_state::constants::LINK_ITEM_BOW + j);
                // Route the clear to the right native owner so its projection doesn't undo it:
                // bombs (idx 3) -> PlayerResources; items 0..28 -> item_slots; bottles 28..32
                // (LINK_BOTTLE_INFO = LINK_ITEM_BOW+28) -> bottles model; beyond -> raw RAM.
                let value = 0u8;
                if j == 3 {
                    self.game_state.inventory.player_resources.set_bombs(value);
                } else if j < 28 {
                    self.game_state.inventory.items.set_inventory_item(j, value);
                } else if j < 32 {
                    self.game_state.inventory.items.set_bottle(j - 28, value);
                } else {
                    self.write_wram_byte(crate::game_state::constants::LINK_ITEM_BOW + j, value);
                }
                let item_idx = if j == 3 || j == 32 { 1 } else { item };
                let data_idx = WISH_POND_ITEM_DATA_OFFSETS[j]
                    .wrapping_add(item_idx)
                    .wrapping_sub(1) as usize;
                let t = WISH_POND_ITEM_DATA[data_idx];
                self.ancilla_add_tossed_pond_item(0x28, t, 4);
                self.hud_refresh_icon();
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_graphics(t);
                sprite.set_direction(item);
                sprite.set_delay_main(255);
            }
            SUMMON_FAIRY => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut info = SpriteSpawnInfo::default();
                    let j = self.sprite_spawn_dynamically(k, 0x72, &mut info);
                    if j >= 0 {
                        let j = j as usize;
                        self.sprite_set_x(j, info.r0_x);
                        self.sprite_set_y(j, info.r2_y.wrapping_sub(80));
                        self.set_music_control(0x1b);
                        self.set_last_music_control(0);
                        self.sprite_slot_view_mut(j).set_b(1);
                        self.palette_assert_translucency_swap();
                        self.palette_filter_wish_ponds();
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.set_e(j as u8);
                        sprite.set_ai_state(FADE_IN);
                        sprite.set_delay_main(255);
                    }
                }
            }
            FADE_IN => {
                if self.game_state.frame.frame_counter & 7 == 0 {
                    self.palette_filter_sp5f();
                    if self.game_state.display.palette_filter.countdown() == 0 {
                        self.sprite_show_message_unconditional(0x8b);
                        self.palette_revert_translucency_swap();
                        self.set_sub_screen_layers(0);
                        self.set_color_math_control(0x20);
                        self.increment_cgram_update_flag();
                        self.sprite_slot_view_mut(k).set_ai_state(CHECK_HONESTY);
                    }
                }
            }
            CHECK_HONESTY => {
                let ai_state = if self.multiselect_choice().value() == 0 {
                    UPGRADE_ITEM
                } else {
                    ASK_AGAIN
                };
                self.sprite_slot_view_mut(k).set_ai_state(ai_state);
            }
            UPGRADE_ITEM => {
                self.sprite_slot_view_mut(k).set_ai_state(RETURN_ITEM);
                if self.game_state.inventory.save_progress.dark_world_state() == 0 {
                    match self.sprite_slot_view(k).graphics() {
                        CHECK_SECOND_ANSWER => {
                            let mut sprite = self.sprite_slot_view_mut(k);
                            sprite.set_graphics(42);
                            sprite.set_head_direction(1);
                        }
                        FADE_IN => {
                            let mut sprite = self.sprite_slot_view_mut(k);
                            sprite.set_graphics(5);
                            sprite.set_head_direction(2);
                        }
                        22 => {
                            let mut sprite = self.sprite_slot_view_mut(k);
                            sprite.set_graphics(44);
                            sprite.set_head_direction(3);
                        }
                        _ => {
                            self.sprite_show_message_unconditional(0x14d);
                            return;
                        }
                    }
                } else {
                    match self.sprite_slot_view(k).graphics() {
                        58 => {
                            let mut sprite = self.sprite_slot_view_mut(k);
                            sprite.set_graphics(59);
                            sprite.set_head_direction(4);
                            self.sprite_show_message_unconditional(0x14f);
                            return;
                        }
                        THROW_ITEM => {
                            let mut sprite = self.sprite_slot_view_mut(k);
                            sprite.set_graphics(3);
                            sprite.set_head_direction(5);
                        }
                        22 => {
                            let mut sprite = self.sprite_slot_view_mut(k);
                            sprite.set_graphics(44);
                            sprite.set_head_direction(3);
                        }
                        _ => {
                            self.sprite_show_message_unconditional(0x14d);
                            return;
                        }
                    }
                }
                self.sprite_show_message_unconditional(0x8c);
            }
            RETURN_ITEM => {
                if self.sprite_slot_view(k).c() == 3 {
                    let value = self.sprite_slot_view(k).direction();
                    self.game_state.inventory.player_resources.set_bombs(value);
                }
                self.palette_assert_translucency_swap();
                self.set_sub_screen_layers(2);
                self.set_color_math_control(0x30);
                self.increment_cgram_update_flag();
                self.sprite_slot_view_mut(k).set_ai_state(FADE_OUT);
            }
            FADE_OUT => {
                if self.game_state.frame.frame_counter & 7 == 0 {
                    self.palette_filter_sp5f();
                    if self.game_state.display.palette_filter.countdown() == 30 {
                        let j = self.sprite_slot_view(k).e() as usize;
                        self.sprite_slot_view_mut(j).set_state(0);
                    } else if self.game_state.display.palette_filter.countdown() == 0 {
                        self.sprite_slot_view_mut(k).set_ai_state(RESTORE_PALETTE);
                    }
                }
            }
            RESTORE_PALETTE => {
                self.palette_filter_restore_sp5f();
                self.palette_revert_translucency_swap();
                self.follower_link_state_mut().set_item_receipt_method(2);
                // The ROM advances the pond's AI state BEFORE calling
                // Link_ReceiveItem: the oracle already reads $0A while the
                // item graphics decompression is suspended (route host
                // 182366); the C port's statement order is a reordering.
                self.sprite_slot_view_mut(k).set_ai_state(RESET);
                let item = self.sprite_slot_view(k).graphics();
                self.link_receive_item(item, 0);
                self.complete_happiness_pond_item_receipt(k);
            }
            RESET => {
                let head = self.sprite_slot_view(k).head_direction();
                if head != 0 {
                    self.sprite_show_message_unconditional(
                        HAPPINESS_POND_REWARD_MESSAGES[head.wrapping_sub(1) as usize],
                    );
                }
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_ai_state(OFFER_WISH);
                sprite.set_delay_main(255);
            }
            ASK_AGAIN => {
                self.sprite_show_message_unconditional(0x8d);
                self.sprite_slot_view_mut(k).set_ai_state(CHECK_SECOND_ANSWER);
            }
            CHECK_SECOND_ANSWER => {
                let ai_state = if self.multiselect_choice().value() == 0 {
                    RETURN_UNCHANGED
                } else {
                    UPGRADE_ITEM
                };
                self.sprite_slot_view_mut(k).set_ai_state(ai_state);
            }
            RETURN_UNCHANGED => {
                self.sprite_show_message_unconditional(0x8e);
                self.sprite_slot_view_mut(k).set_ai_state(RETURN_ITEM);
            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn sprite_happiness_pond_before_rupee_graphics(&mut self, k: usize) -> bool {
        assert_eq!(self.sprite_slot_view(k).a(), 0);
        assert_eq!(self.sprite_slot_view(k).b(), 0);
        assert_eq!(self.sprite_slot_view(k).ai_state(), 3);
        let _ = self.sprite_prep_oam_coord_or_double_ret(k);
        self.wish_pond2_draw(k);
        assert!(!self.sprite_return_if_inactive(k));
        self.happiness_pond_pay_rupees(k);
        self.add_happiness_pond_rupees_before_graphics()
    }

    pub(in crate::zelda_rtl) fn complete_happiness_pond_rupee_graphics(&mut self, k: usize) {
        self.decode_animated_sprite_tile_variable(0x24);
        self.add_happiness_pond_rupees_after_graphics(self.sprite_slot_view(k).head_direction());
        self.happiness_pond_after_rupees(k);
    }

    pub(super) fn happiness_pond_pay_rupees(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).set_delay_main(80);
        let i = self.sprite_slot_view(k).direction();
        let rupees = self
            .game_state
            .inventory
            .player_resources
            .rupees_goal()
            .wrapping_sub(i as u16);
        self.game_state.inventory.player_resources.set_rupees_goal(rupees);
        self.game_state.inventory.player_resources.add_rupees_to_pond(i);
    }

    pub(super) fn happiness_pond_after_rupees(&mut self, k: usize) {
        let pond = self.game_state.inventory.player_resources.rupees_in_pond();
        if pond >= 100 {
            self.game_state.inventory.player_resources.subtract_pond_reward_threshold();
            self.sprite_slot_view_mut(k).set_ai_state(5);
            return;
        }
        let pond = self.game_state.inventory.player_resources.rupees_in_pond();
        self.game_state.messaging.dialogue_number
            .set_low_pair((pond / 10) * 16 + (pond % 10));
        self.sprite_slot_view_mut(k).set_ai_state(4);
    }

    pub(in crate::zelda_rtl) fn sprite_happiness_pond(&mut self, k: usize) {
        const OFFER_DONATION: u8 = 0;
        const CHOOSE_AMOUNT: u8 = 1;
        const CHECK_FUNDS: u8 = 2;
        const PAY: u8 = 3;
        const SHOW_THANKS: u8 = 4;
        const SUMMON_FAIRY: u8 = 5;
        const FADE_IN: u8 = 6;
        const CHOOSE_UPGRADE: u8 = 7;
        const UPGRADE_BOMBS: u8 = 8;
        const START_FADE: u8 = 9;
        const FADE_OUT: u8 = 10;
        const RESTORE_PALETTE: u8 = 11;
        const UPGRADE_ARROWS: u8 = 12;
        const SHOW_FORTUNE: u8 = 13;
        const ROLL_LUCK: u8 = 14;

        match self.sprite_slot_view(k).ai_state() {
            OFFER_DONATION => {
                self.follower_link_state_mut().clear_immobilized();
                if self.sprite_slot_view(k).delay_main() != 0 || self.sprite_check_if_link_is_busy()
                {
                    return;
                }
                if self.sprite_show_message_on_contact(k, 0x89) & 0x100 != 0 {
                    self.sprite_slot_view_mut(k).set_ai_state(CHOOSE_AMOUNT);
                    self.link_reset_properties_a();
                    self.ancilla_terminate_sparkle_objects();
                    self.follower_link_state_mut().set_facing(0);
                }
            }
            CHOOSE_AMOUNT => {
                if self.multiselect_choice().value() == 0 {
                    let i = u8::from(
                        self.game_state
                            .inventory
                            .player_resources
                            .has_bomb_or_arrow_upgrade(),
                    );
                    self.sprite_slot_view_mut(k).set_graphics(i * 2);
                    let cost_index = (i * 2) as usize;
                    self.game_state.messaging.dialogue_number.set_packed_digits(
                        SPRITE_HAPPINESS_POND_COST_HEX_VALUES[cost_index],
                        SPRITE_HAPPINESS_POND_COST_HEX_VALUES[cost_index + 1],
                    );
                    self.sprite_show_message_unconditional(0x14e);
                    self.sprite_slot_view_mut(k).set_ai_state(CHECK_FUNDS);
                    self.follower_link_state_mut().immobilize();
                } else {
                    self.happiness_pond_show_later(k);
                }
            }
            CHECK_FUNDS => {
                let i = self
                    .sprite_slot_view(k)
                    .graphics()
                    .wrapping_add(self.multiselect_choice().value());
                self.game_state.messaging.dialogue_number
                    .set_high_pair(SPRITE_HAPPINESS_POND_COST_HEX_VALUES[i as usize]);
                if self.game_state.inventory.player_resources.rupees_goal()
                    < SPRITE_HAPPINESS_POND_COSTS[i as usize] as u16
                {
                    self.happiness_pond_show_later(k);
                } else {
                    self.sprite_slot_view_mut(k)
                        .set_direction(SPRITE_HAPPINESS_POND_COSTS[i as usize]);
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_head_direction(i);
                    sprite.set_ai_state(PAY);
                }
            }
            PAY => {
                self.happiness_pond_pay_rupees(k);
                self.add_happiness_pond_rupees(self.sprite_slot_view(k).head_direction());
                self.happiness_pond_after_rupees(k);
            }
            SHOW_THANKS => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.sprite_show_message_unconditional(0x94);
                    self.sprite_slot_view_mut(k).set_ai_state(SHOW_FORTUNE);
                }
            }
            SUMMON_FAIRY => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut info = SpriteSpawnInfo::default();
                    let j = self.sprite_spawn_dynamically(k, 0x72, &mut info);
                    assert!(
                        j >= 0,
                        "Sprite_HappinessPond expected Sprite_SpawnDynamically to succeed"
                    );
                    let j = j as usize;
                    self.sprite_set_x(j, info.r0_x);
                    self.sprite_set_y(j, info.r2_y.wrapping_sub(80));
                    self.set_music_control(0x1b);
                    self.set_last_music_control(0);
                    self.sprite_slot_view_mut(j).set_b(1);
                    self.palette_assert_translucency_swap();
                    self.palette_filter_wish_ponds();
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_e(j as u8);
                    sprite.set_ai_state(FADE_IN);
                    sprite.set_delay_main(255);
                }
            }
            FADE_IN => {
                if self.game_state.frame.frame_counter & 7 == 0 {
                    self.palette_filter_sp5f();
                    if self.game_state.display.palette_filter.countdown() == 0 {
                        self.sprite_show_message_unconditional(0x95);
                        self.palette_revert_translucency_swap();
                        self.set_sub_screen_layers(0);
                        self.set_color_math_control(0x20);
                        self.increment_cgram_update_flag();
                        self.sprite_slot_view_mut(k).set_ai_state(CHOOSE_UPGRADE);
                    }
                }
            }
            CHOOSE_UPGRADE => {
                let ai_state = if self.multiselect_choice().value() == 0 {
                    UPGRADE_BOMBS
                } else {
                    UPGRADE_ARROWS
                };
                self.sprite_slot_view_mut(k).set_ai_state(ai_state);
            }
            UPGRADE_BOMBS => {
                let i = self
                    .game_state
                    .inventory
                    .player_resources
                    .next_bomb_upgrade_level();
                if i != 8 {
                    let filler = HAPPINESS_POND_MAX_BOMBS_HEX[i as usize];
                    {
                        let resources = &mut self.game_state.inventory.player_resources;
                        resources.set_bomb_upgrade_level(i);
                        resources.set_bomb_filler(filler);
                    }
                    self.game_state.messaging.dialogue_number.set_low_pair(filler);
                    self.sprite_show_message_unconditional(0x96);
                } else {
                    let rupees = self
                        .game_state
                        .inventory
                        .player_resources
                        .rupees_goal()
                        .wrapping_add(100);
                    self.game_state.inventory.player_resources.set_rupees_goal(rupees);
                    self.sprite_show_message_unconditional(0x98);
                }
                self.sprite_slot_view_mut(k).set_ai_state(START_FADE);
            }
            START_FADE => {
                self.palette_assert_translucency_swap();
                self.set_sub_screen_layers(2);
                self.set_color_math_control(0x30);
                self.increment_cgram_update_flag();
                self.sprite_slot_view_mut(k).set_ai_state(FADE_OUT);
            }
            FADE_OUT => {
                if self.game_state.frame.frame_counter & 7 == 0 {
                    self.palette_filter_sp5f();
                    if self.game_state.display.palette_filter.countdown() == 30 {
                        let j = self.sprite_slot_view(k).e() as usize;
                        self.sprite_slot_view_mut(j).set_state(0);
                    } else if self.game_state.display.palette_filter.countdown() == 0 {
                        self.sprite_slot_view_mut(k).set_ai_state(RESTORE_PALETTE);
                    }
                }
            }
            RESTORE_PALETTE => {
                self.palette_filter_restore_sp5f();
                self.palette_revert_translucency_swap();
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_ai_state(OFFER_DONATION);
                sprite.set_delay_main(255);
            }
            UPGRADE_ARROWS => {
                let i = self
                    .game_state
                    .inventory
                    .player_resources
                    .next_arrow_upgrade_level();
                if i != 8 {
                    let filler = HAPPINESS_POND_ARROW_REFILL_AMOUNTS[i as usize];
                    {
                        let resources = &mut self.game_state.inventory.player_resources;
                        resources.set_arrow_upgrade_level(i);
                        resources.set_arrow_filler(filler);
                    }
                    self.game_state.messaging.dialogue_number.set_low_pair(filler);
                    self.sprite_show_message_unconditional(0x97);
                } else {
                    let rupees = self
                        .game_state
                        .inventory
                        .player_resources
                        .rupees_goal()
                        .wrapping_add(100);
                    self.game_state.inventory.player_resources.set_rupees_goal(rupees);
                    self.sprite_show_message_unconditional(0x98);
                }
                self.sprite_slot_view_mut(k).set_ai_state(START_FADE);
            }
            SHOW_FORTUNE => {
                self.sprite_show_message_unconditional(0x154);
                self.sprite_slot_view_mut(k).set_ai_state(ROLL_LUCK);
            }
            ROLL_LUCK => {
                let i = (self.get_random_number() & 3) as usize;
                self.game_state.sprite_battle
                    .set_item_drop_luck(HAPPINESS_POND_LUCK_VALUES[i]);
                self.game_state.sprite_battle.clear_luck_kill_counter();
                self.sprite_show_message_unconditional(HAPPINESS_POND_LUCK_MESSAGES[i]);
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_ai_state(OFFER_DONATION);
                sprite.set_delay_main(255);
            }
            _ => {}
        }
    }

    pub(super) fn happiness_pond_show_later(&mut self, k: usize) {
        self.sprite_show_message_unconditional(0x14c);
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.set_ai_state(0);
        sprite.set_delay_main(255);
    }

    pub(in crate::zelda_rtl) fn wish_pond2_draw(&mut self, k: usize) {
        if self.game_state.world.location.dungeon_room() as u8 == 21 {
            return;
        }
        let t = self.sprite_slot_view(k).ai_state();

        if !matches!(t, 5 | 6 | 11 | 12) {
            return;
        }

        let g = self.sprite_slot_view(k).graphics() as usize;
        let mut f = WISH_POND_ITEM_OAM_FLAGS[g];
        if f == 0xff {
            f = 5;
        }

        self.sprite_slot_view_mut(k).set_oam_flags((f & 7) * 2);
        let frame = usize::from(RECEIVE_ITEM_PREP_DRAW_FRAME_START_BYTES[g] >> 1);
        self.sprite_draw_multiple(k, WISH_POND2_DRAW_WISH_POND_ITEM_DRAW_FRAMES[frame]);

    }

    pub(in crate::zelda_rtl) fn pink_ball_handle_deceleration(&mut self, k: usize) {
        if self.sprite_slot_view(k).x_velocity() != 0 {
            let x_velocity = self.sprite_slot_view(k).x_velocity();
            let delta = if sign8(x_velocity) {
                2
            } else {
                0u8.wrapping_sub(2)
            };
            self.sprite_slot_view_mut(k).add_x_velocity(delta);
        }
        if self.sprite_slot_view(k).y_velocity() != 0 {
            let y_velocity = self.sprite_slot_view(k).y_velocity();
            let delta = if sign8(y_velocity) {
                2
            } else {
                0u8.wrapping_sub(2)
            };
            self.sprite_slot_view_mut(k).add_y_velocity(delta);
        }
    }

    pub(in crate::zelda_rtl) fn pink_ball_distress(&mut self, k: usize) {
        let Some((x, y, _flags)) = self.sprite_prep_oam_coord_or_double_ret(k) else {
            return;
        };
        self.sprite_draw_distress_custom(x, y, self.game_state.frame.frame_counter);
    }

    pub(in crate::zelda_rtl) fn spawn_apple(&mut self, k: usize) {
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(k, 0xac, &mut info);
        if j < 0 {
            return;
        }

        let j = j as usize;
        self.sprite_set_spawned_coordinates(j, &info);
        let mut slot = self.sprite_slot_view_mut(j);
        slot.set_ai_state(1);
        slot.set_a(255);
        slot.set_z(8);
        slot.set_z_velocity(22);
        let x = (info.r0_x & !0xff).wrapping_add(u16::from(self.get_random_number()));
        let y = (info.r2_y & !0xff).wrapping_add(u16::from(self.get_random_number()));
        // ROM $1E:F56B
        let pt = self.sprite_project_speed_towards_location_long_marked(k, x, y, 10);
        let mut slot = self.sprite_slot_view_mut(j);
        slot.set_x_velocity(pt.x);
        slot.set_y_velocity(pt.y);
    }

    pub(in crate::zelda_rtl) fn sprite_transmute_to_bomb(&mut self, k: usize) {
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.set_sprite_type(0x4a);
        sprite.set_c(1);
        sprite.set_delay_aux1(255);
        sprite.set_flags3(0x18);
        sprite.set_oam_flags(8);
        sprite.set_health(0);
    }

    pub(in crate::zelda_rtl) fn beamos_fire_laser(&mut self, k: usize) {
        if self.game_state.sprites.system.limit_instance() >= 4 {
            return;
        }

        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(k, 0x61, &mut info);
        if j < 0 {
            return;
        }

        let j = j as usize;
        self.sprite_sfx_queue_sfx3_with_pan(k, 0x19);
        self.sprite_set_x(
            j,
            info.r0_x.wrapping_add_signed(i16::from(
                self.game_state.sprites.draw_hitbox_work.x_low() as i8,
            )),
        );
        self.sprite_set_y(
            j,
            info.r2_y.wrapping_add_signed(i16::from(
                self.game_state.sprites.draw_hitbox_work.y_low() as i8,
            )),
        );
        self.sprite_apply_speed_towards_link(j, 0x20);
        let mut slot = self.sprite_slot_view_mut(j);
        slot.set_flags2(0x3f);
        slot.set_flags4(0x54);
        slot.set_c(1);
        slot.set_deflection_bits(0x48);
        slot.set_oam_flags(3);
        slot.set_bump_damage(4);
        slot.set_delay_aux1(12);
        let t = self.game_state.sprites.system.limit_instance() as usize;
        self.sprite_slot_view_mut(j).set_graphics(t as u8);
        self.sprite_system_mut().increment_limit_instance();

        let x = self.sprite_slot_view(j).x();
        let y = self.sprite_slot_view(j).y();
        for i in 0..32 {
            let o = t * 32 + i;
            self.beamos_laser_history_mut(o).set_position(x, y);
        }
    }

    pub(in crate::zelda_rtl) fn octoballoon_find(&mut self) -> bool {
        (0..16).rev().any(|i| {
            self.sprite_slot_view(i).state() != 0 && self.sprite_slot_view(i).sprite_type() == 0x10
        })
    }

    pub(in crate::zelda_rtl) fn potion_cauldron_go_beep(&mut self, k: usize) {
        self.sprite_sfx_queue_sfx2_with_pan(k, 0x3c);
    }

    pub(in crate::zelda_rtl) fn potion_cauldron_check_bottles(&mut self) -> bool {
        (self.game_state.inventory.items.bottle(0)
            | self.game_state.inventory.items.bottle(1)
            | self.game_state.inventory.items.bottle(2)
            | self.game_state.inventory.items.bottle(3))
            >= 2
    }

    pub(in crate::zelda_rtl) fn dark_world_hint_npc_handle_payment(&mut self) -> bool {
        let rupees_goal = self.game_state.inventory.player_resources.rupees_goal();
        if rupees_goal < 20 {
            return false;
        }
        self.game_state.inventory.player_resources.subtract_rupees_goal(20);
        true
    }

    pub(in crate::zelda_rtl) fn dark_world_hint_npc_idle(&mut self, k: usize) {
        if self.sprite_show_solicited_message(k, 0xfe) & 0x100 != 0 {
            self.sprite_slot_view_mut(k).set_ai_state(1);
        }
    }

    pub(in crate::zelda_rtl) fn fairy_check_if_touchable(&mut self, k: usize) {
        // $06:D011..D02F: both message compares and the width-independent return.

        let msg = self.game_state.messaging.dialogue_message_index.value();

        if self.game_state.frame.submodule == 2 && (msg == 0xc9 || msg == 0xca) {
            self.sprite_slot_view_mut(k).set_delay_aux4(40);
        }

    }

    pub(in crate::zelda_rtl) fn buzzblob_select_new_direction(&mut self, k: usize) {
        // $06:D906..D91F: RNG call and the three actual table reads.

        let j = (self.get_random_number() & 7) as usize;

        self.sprite_slot_view_mut(k)
            .set_x_velocity(BUZZBLOB_SELECT_NEW_DIRECTION_X_VELOCITIES[j] as u8);
        self.sprite_slot_view_mut(k)
            .set_y_velocity(BUZZBLOB_SELECT_NEW_DIRECTION_Y_VELOCITIES[j] as u8);
        self.sprite_slot_view_mut(k)
            .set_delay_main(BUZZBLOB_SELECT_NEW_DIRECTION_DELAYS[j]);
    }

    pub(in crate::zelda_rtl) fn lumberjack_check_proximity(&mut self, _k: usize, j: usize) -> bool {
        let cur_x = self.game_state.sprites.workspace.current_sprite_x();
        let cur_y = self.game_state.sprites.workspace.current_sprite_y();
        let link_x = self.game_state.player.follower_link.x();
        let link_y = self.game_state.player.follower_link.y();
        cur_x
            .wrapping_sub(link_x)
            .wrapping_add(LUMBERJACK_CHECK_PROXIMITY_X_OFFSETS[j])
            < LUMBERJACK_CHECK_PROXIMITY_WIDTHS[j]
            && cur_y
                .wrapping_sub(link_y)
                .wrapping_add(LUMBERJACK_CHECK_PROXIMITY_Y_OFFSETS[j])
                < LUMBERJACK_CHECK_PROXIMITY_HEIGHTS[j]
    }

    pub(in crate::zelda_rtl) fn blind_laser_spawn_trail_garnish(&mut self, j: usize) {
        let k = self.garnish_alloc_overwrite_old_marked(0x1da0b8);

        self.garnish_slot_view_mut(k).set_garnish_type(15);
        self.game_state.sprites.garnish_runtime.set_active_type(15);
        let value = self.sprite_slot_view(j).graphics();
        self.garnish_slot_view_mut(k).set_oam_flags(value);
        self.garnish_slot_view_mut(k).set_sprite(j as u8);
        let value = self.sprite_slot_view(j).x_low();
        self.garnish_slot_view_mut(k).set_x_low(value);
        let value = self.sprite_slot_view(j).x_high();
        self.garnish_slot_view_mut(k).set_x_high(value);
        self.garnish_set_y(k, self.sprite_get_y(j).wrapping_add(16));
        self.garnish_slot_view_mut(k).set_countdown(10);

    }

    pub(in crate::zelda_rtl) fn running_boy_spawn_dust_garnish(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).increment_die_action();
        if self.sprite_slot_view(k).die_action() & 0x0f != 0 {
            return;
        }
        let j = self.garnish_alloc_force() as usize;
        self.garnish_slot_view_mut(j).set_garnish_type(20);
        self.game_state.sprites.garnish_runtime.set_active_type(20);
        self.garnish_set_x(j, self.sprite_get_x(k).wrapping_add(4));
        self.garnish_set_y(j, self.sprite_get_y(k).wrapping_add(28));
        self.garnish_slot_view_mut(j).set_countdown(10);
    }

    pub(in crate::zelda_rtl) fn sprite_cd_spawn_garnish(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).increment_subtype2();
        if self.sprite_slot_view(k).subtype2() & 7 != 0 {
            return;
        }
        self.sprite_sfx_queue_sfx3_with_pan(k, 0x14);
        let j = self.garnish_alloc_overwrite_old() as usize;
        self.garnish_slot_view_mut(j).set_garnish_type(0x0c);
        self.game_state.sprites.garnish_runtime.set_active_type(0x0c);
        self.garnish_slot_view_mut(j).set_sprite(k as u8);
        self.garnish_set_x(j, self.sprite_get_x(k));
        self.garnish_set_y(j, self.sprite_get_y(k).wrapping_add(16));
        self.garnish_slot_view_mut(j).set_countdown(127);
    }

    pub(in crate::zelda_rtl) fn dark_world_hint_npc_restore_health(&mut self, k: usize) {
        self.game_state.inventory.player_resources.set_heart_filler(0xa0);
        self.sprite_slot_view_mut(k).set_ai_state(0);
    }

    pub(in crate::zelda_rtl) fn pipe_validate_entry(&mut self) -> bool {
        for k in (0..=4).rev() {
            if self.ancilla_slot_view(k).ancilla_type() == 0x31 {
                self.follower_link_state_mut().clear_position_mode();
                self.follower_link_state_mut().clear_direction_lock();
                self.ancilla_slot_view_mut(k).clear();
                break;
            }
        }
        self.game_state
            .player
            .follower_link
            .is_lifting_or_carrying()
            || self.game_state.player.follower_link.has_auxiliary_state()
    }

    pub(in crate::zelda_rtl) fn sprite_prep_zoro(&mut self, k: usize) {
        let direction = self.sprite_slot_view(k).sprite_type().wrapping_sub(0x9c) << 1;
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.set_direction(direction);
        sprite.decrement_graphics();
    }

    pub(in crate::zelda_rtl) fn sprite_prep_popo(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).set_b(7);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_popo2(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).set_b(15);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_statue(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).add_y_low(7);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_bari(&mut self, k: usize) {
        self.sprite_prep_bari_before_random(k);
        self.sprite_prep_bari_after_random_boundary(k);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_bari_before_random(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).set_z(6);
        if self.game_state.dungeon.room_tracking.room_index2() == 206 {
            self.sprite_slot_view_mut(k).decrement_c();
        }
    }

    pub(in crate::zelda_rtl) fn sprite_prep_bari_after_random_boundary(&mut self, k: usize) {
        // ROM $86:8B1C: JSL GetRandomNumber / AND #$3F / ADC #$80 keeps the
        // carry GetRandomNumber leaves set (route hosts 357284 and 583864:
        // Blue/Red Bari aux1 0x90 vs a carry-dropped 0x8f).
        let delay_aux1 = self.get_random_number_with_carry().masked_adc(63, 128);
        self.sprite_slot_view_mut(k).set_delay_aux1(delay_aux1);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_green_stalfos(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).set_z(9);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_water_lever(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).add_y_low(5);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_fire_debirando(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).set_sprite_type(0x63);
        self.sprite_prep_load_properties(k);
        self.sprite_prep_fire_debirando_after_property_reload(k);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_fire_debirando_after_property_reload(&mut self, k: usize) {
        self.sprite_prep_fire_debirando_after_property_reload_before_spawn(k);
        self.sprite_prep_debirando_pit_after_before_spawn(k);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_fire_debirando_after_property_reload_before_spawn(
        &mut self,
        k: usize,
    ) {
        self.sprite_slot_view_mut(k).decrement_g();
        self.sprite_prep_debirando_pit_before_spawn(k);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_debirando_pit(&mut self, k: usize) {
        self.sprite_prep_debirando_pit_before_spawn(k);
        self.sprite_prep_debirando_pit_after_before_spawn(k);
    }

    pub(super) fn sprite_prep_debirando_pit_before_spawn(&mut self, k: usize) {
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.increment_g();
        sprite.set_delay_main(0);
        sprite.set_graphics(6);
        self.sprite_prep_ignore_projectiles(k);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_debirando_pit_after_before_spawn(&mut self, k: usize) {
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(k, 0x64, &mut info);
        if j >= 0 {
            self.sprite_prep_debirando_pit_after_spawn(k, j as usize, &info);
        }
    }

    pub(in crate::zelda_rtl) fn sprite_prep_debirando_pit_after_spawn(
        &mut self,
        k: usize,
        j: usize,
        info: &SpriteSpawnInfo,
    ) {
        self.sprite_set_spawned_coordinates(j, info);
        self.sprite_slot_view_mut(j).set_delay_main(96);
        self.sprite_slot_view_mut(k).set_head_direction(j as u8);
        let g = self.sprite_slot_view(k).g();
        self.sprite_slot_view_mut(j).set_g(g);
        self.sprite_slot_view_mut(j)
            .set_oam_flags(SPRITE_PREP_DEBIRANDO_PIT_DEBIRANDO_OAM_FLAGS[g as usize]);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_weak_guard(&mut self, k: usize) {
        let dir = self.get_random_number() & 3;
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.set_direction(dir);
        sprite.set_head_direction(dir);
        sprite.set_delay_main(16);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_laser_eye_bounce(&mut self, k: usize) {
        let t = self.sprite_slot_view(k).sprite_type();
        self.sprite_slot_view_mut(k)
            .set_direction(t.wrapping_sub(0x95));
        if t >= 0x97 {
            self.sprite_slot_view_mut(k).add_x_low(8);
            let head_direction = (self.sprite_slot_view(k).x_low() & 16) ^ 16;
            self.sprite_slot_view_mut(k)
                .set_head_direction(head_direction);
            if self.sprite_slot_view(k).head_direction() == 0 {
                let y_low = self
                    .sprite_slot_view(k)
                    .y_low()
                    .wrapping_add(if (t & 1) != 0 { (-8i8) as u8 } else { 8 });
                self.sprite_slot_view_mut(k).set_y_low(y_low);
            }
        } else {
            let head_direction = self.sprite_slot_view(k).y_low() & 16;
            self.sprite_slot_view_mut(k)
                .set_head_direction(head_direction);
            if self.sprite_slot_view(k).head_direction() == 0 {
                let x_low = self
                    .sprite_slot_view(k)
                    .x_low()
                    .wrapping_add(if (t & 1) != 0 { (-8i8) as u8 } else { 8 });
                self.sprite_slot_view_mut(k).set_x_low(x_low);
            }
        }
    }

    pub(in crate::zelda_rtl) fn sprite_prep_wall_cannon(&mut self, k: usize) {
        let direction = self.sprite_slot_view(k).sprite_type().wrapping_sub(0x66);
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.set_direction(direction);
        sprite.set_a(direction & 2);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_purple_chest(&mut self, k: usize) {
        if self.game_state.sprites.follower_runtime.indicator() != 12
            && self
                .game_state
                .inventory
                .save_progress
                .progress_indicator_3()
                & 16
                == 0
            && self
                .game_state
                .inventory
                .save_progress
                .progress_indicator_3()
                & 32
                != 0
        {
            self.sprite_slot_view_mut(k).increment_ignore_projectile();
        } else {
            self.sprite_slot_view_mut(k).set_state(0);
        }
    }

    pub(in crate::zelda_rtl) fn sprite_prep_smithy(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).increment_ignore_projectile();
        if self.game_state.inventory.save_progress.dark_world_state() & 64 != 0 {
            if self
                .game_state
                .inventory
                .save_progress
                .progress_indicator_3()
                & 32
                != 0
                || self.game_state.sprites.follower_runtime.indicator() != 0
            {
                self.sprite_slot_view_mut(k).set_state(0);
            } else {
                self.sprite_slot_view_mut(k).set_subtype2(2);
            }
            return;
        }

        self.sprite_prep_smithy_spawn_dumb_barrier_sprite(k);
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.add_x_low(2);
        sprite.subtract_y_low(3);
        if self
            .game_state
            .inventory
            .save_progress
            .progress_indicator_3()
            & 32
            == 0
        {
            return;
        }

        let j = self.sprite_prep_smithy_spawn_dwarf_pal(k);
        let j = j as usize;
        self.sprite_prep_smithy_spawn_dumb_barrier_sprite(j);
        self.sprite_slot_view_mut(j).set_e(k as u8);
        self.sprite_slot_view_mut(k).set_e(j as u8);

        if self
            .game_state
            .inventory
            .save_progress
            .progress_indicator_3()
            & 0x80
            != 0
        {
            self.sprite_slot_view_mut(k).set_ai_state(5);
            self.sprite_slot_view_mut(j).set_ai_state(5);
        }
    }

    pub(super) fn sprite_prep_smithy_spawn_dwarf_pal(&mut self, k: usize) -> i32 {
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(k, 0x1a, &mut info);
        if j < 0 {
            return j;
        }
        let j = j as usize;
        self.sprite_set_x(j, info.r0_x);
        self.sprite_set_y(j, info.r2_y);
        let mut slot = self.sprite_slot_view_mut(j);
        slot.add_x_low(0x2c);
        slot.set_direction(1);
        slot.set_a(4);
        slot.set_ignore_projectile(4);
        j as i32
    }

    pub(super) fn sprite_prep_smithy_spawn_dumb_barrier_sprite(&mut self, k: usize) {
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(k, 0x31, &mut info);
        if j < 0 {
            return;
        }
        let j = j as usize;
        self.sprite_set_x(j, info.r0_x);
        self.sprite_set_y(j, info.r2_y);
        let mut slot = self.sprite_slot_view_mut(j);
        slot.set_subtype2(1);
        slot.set_flags4(0);
        slot.set_ignore_projectile(1);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_ignore_projectiles(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).increment_ignore_projectile();
    }
}
