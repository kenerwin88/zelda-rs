//! Kiki the monkey, Cucco/Chicken Avenger, and Dwarven Smithy handlers.

use super::*;

impl ZeldaState {
    pub(in crate::zelda_rtl) fn kiki_lying_inwait(&mut self, k: usize) {
        self.sprite_prep_oam_coord(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        let gate = u8::from(self.game_state.player.follower_link.is_bunny_mirror())
            | self
                .game_state
                .player
                .follower_link
                .sprite_damage_disable_timer()
            | self.game_state.player.follower_link.blink_countdown();
        if gate != 0 || self.game_state.sprites.follower_runtime.indicator() == 10 {
            return;
        }
        let scr = self.game_state.world.location.overworld_screen_index() as usize;
        if (self.game_state.world.overworld.event_info.event_info(scr) & 0x20) != 0 {
            return;
        }
        if self.sprite_check_damage_to_link_same_layer(k) {
            let features = self.game_state.enhanced_features.bits();
            if features & FEATURES0_MISC_BUG_FIXES != 0 {
                self.follower_state_mut().set_dropped(0);
            }
            self.follower_state_mut().set_indicator(10);
            self.follower_state_mut().set_appearance_none_flag(0);
            self.load_follower_graphics();
            self.follower_initialize();
        }
    }

    pub(in crate::zelda_rtl) fn kiki_flee(&mut self, k: usize) {
        let mut flag = self.kiki_draw(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        let cx = self.game_state.sprites.workspace.current_sprite_x();
        let cy = self.game_state.sprites.workspace.current_sprite_y();
        if self.sprite_slot_view(k).z() == 0
            && cx.wrapping_sub(0xc98) < 0xd0
            && cy.wrapping_sub(0x6a5) < 0xd0
        {
            flag = true;
        }
        if flag {
            self.sprite_slot_view_mut(k).set_state(0);
        }
        self.sprite_slot_view_mut(k).subtract_z_velocity(2);
        self.sprite_move_xyz(k);
        if (self.sprite_slot_view(k).z() as i8) < 0 {
            self.sprite_slot_view_mut(k).set_z(0);
            let z_velocity = (self.get_random_number() & 15) | 16;
            self.sprite_slot_view_mut(k).set_z_velocity(z_velocity);
        }
        // ROM $1E:E361
        let pt = self.sprite_project_speed_towards_location_long_marked(k, 0xcf5, 0x6fe, 16);
        self.sprite_slot_view_mut(k)
            .set_x_velocity(pt.x.wrapping_shl(1));
        self.sprite_slot_view_mut(k)
            .set_y_velocity(pt.y.wrapping_shl(1));
        self.follower_state_mut().and_event_flags(!3);
        let mut px = pt.x as i8;
        let mut py = pt.y as i8;
        if px < 0 {
            px = px.wrapping_neg();
        }
        if py < 0 {
            py = py.wrapping_neg();
        }
        let d = if (px as u8) >= (py as u8) {
            (self.sprite_slot_view(k).x_velocity() >> 7) ^ 3
        } else {
            (self.sprite_slot_view(k).y_velocity() >> 7) ^ 1
        };
        self.sprite_slot_view_mut(k).set_direction(d);
        let graphics = (self.game_state.frame.frame_counter >> 3) & 1;
        self.sprite_slot_view_mut(k).set_graphics(graphics);
    }

    pub(in crate::zelda_rtl) fn kiki_offer_initial_service(&mut self, k: usize) {
        const OFFER_SERVICE: u8 = 0;
        const CHECK_PAYMENT: u8 = 1;
        const RUN_AWAY: u8 = 2;
        const JUMP: u8 = 3;
        const LAND: u8 = 4;

        // `!sign8(s-2)` <=> `(s - 2) as i8 >= 0` <=> `s >= 2 && s < 0x82`.
        // Since ai_state is u8 and the value is small in practice, a direct
        // signed-byte compare matches the C semantics.
        let s = self.sprite_slot_view(k).ai_state();
        if (s.wrapping_sub(2) as i8) >= 0 {
            self.kiki_draw(k);
        }
        if self.sprite_return_if_inactive(k) {
            return;
        }
        self.sprite_move_xyz(k);
        self.sprite_slot_view_mut(k).decrement_z_velocity();
        if (self.sprite_slot_view(k).z() as i8) < 0 {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_z_velocity(0);
            sprite.set_z(0);
        }
        let graphics = (self.game_state.frame.frame_counter >> 3) & 1;
        self.sprite_slot_view_mut(k).set_graphics(graphics);
        match self.sprite_slot_view(k).ai_state() {
            OFFER_SERVICE => {
                self.sprite_show_message_unconditional(0x11e);
                self.sprite_slot_view_mut(k).increment_ai_state();
            }
            CHECK_PAYMENT => {
                let choice = self.multiselect_choice().value_word();
                if choice == 0 && self.shop_item_handle_cost(10) {
                    self.sprite_show_message_unconditional(0x11f);
                    self.follower_state_mut().or_event_flags(3);
                    self.sprite_slot_view_mut(k).set_state(0);
                } else {
                    self.sprite_show_message_unconditional(0x120);
                    self.follower_state_mut().and_event_flags(!3);
                    self.follower_state_mut().set_indicator(0);
                    self.sprite_slot_view_mut(k).increment_ai_state();
                    self.follower_link_state_mut().increment_immobilized_flag();
                }
            }
            RUN_AWAY => {
                self.sprite_slot_view_mut(k).increment_ai_state();
                let pt = self.sprite_project_speed_towards_location(k, 0xc45, 0x6fe, 9);
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_y_velocity(pt.y);
                sprite.set_x_velocity(pt.x);
                sprite.set_direction((pt.x >> 7) ^ 3);
                sprite.set_delay_main(32);
            }
            JUMP => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.increment_ai_state();
                    sprite.set_z_velocity(16);
                    sprite.set_delay_main(16);
                }
            }
            LAND => {
                if self.sprite_slot_view(k).delay_main() == 0 && self.sprite_slot_view(k).z() == 0 {
                    self.sprite_slot_view_mut(k).set_state(0);
                    self.follower_link_state_mut().clear_immobilized();
                }
            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn kiki_offer_entrance_service(&mut self, k: usize) {
        const OFFER_SERVICE: u8 = 0;
        const CHECK_PAYMENT: u8 = 1;
        const RUN_FIRST_LEG: u8 = 2;
        const FIRST_JUMP: u8 = 3;
        const RUN_SECOND_LEG: u8 = 4;
        const SECOND_JUMP: u8 = 5;
        const RUN_FINAL_LEG: u8 = 6;
        const OPEN_ENTRANCE: u8 = 7;
        const PREPARE_HOP: u8 = 8;
        const HOP_AWAY: u8 = 9;
        const DONE: u8 = 10;

        self.kiki_draw(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        self.sprite_move_xyz(k);
        self.sprite_slot_view_mut(k).decrement_z_velocity();
        if (self.sprite_slot_view(k).z() as i8) < 0 {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_z_velocity(0);
            sprite.set_z(0);
        }
        match self.sprite_slot_view(k).ai_state() {
            OFFER_SERVICE => {
                self.sprite_show_message_unconditional(0x11b);
                self.sprite_slot_view_mut(k).increment_ai_state();
            }
            CHECK_PAYMENT => {
                let choice = self.multiselect_choice().value_word();
                if choice != 0 || !self.shop_item_handle_cost(100) {
                    self.sprite_show_message_unconditional(0x11c);
                    self.sprite_slot_view_mut(k).set_subtype2(3);
                } else {
                    self.sprite_show_message_unconditional(0x11d);
                    self.follower_link_state_mut().increment_immobilized_flag();
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.increment_ai_state();
                    sprite.set_direction(0);
                }
            }
            s @ (RUN_FIRST_LEG | RUN_SECOND_LEG | RUN_FINAL_LEG) => {
                let graphics = (self.game_state.frame.frame_counter >> 3) & 1;
                self.sprite_slot_view_mut(k).set_graphics(graphics);
                let j = ((s >> 1) - 1) as usize;
                let dx = KIKI_LEAVE_X[j]
                    .wrapping_sub(self.sprite_slot_view(k).x_low() as u16)
                    .wrapping_add(2) as u8;
                let dy = KIKI_LEAVE_Y[j]
                    .wrapping_sub(self.sprite_slot_view(k).y_low() as u16)
                    .wrapping_add(2) as u8;
                if dx < 4 && dy < 4 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.increment_ai_state();
                    sprite.set_x_velocity(0);
                    sprite.set_y_velocity(0);
                    sprite.set_delay_aux1(32);
                    self.sprite_sfx_queue_sfx2_with_pan(k, 0x21);
                    return;
                }
                let pt = self.sprite_project_speed_towards_location(
                    k,
                    KIKI_LEAVE_X[j],
                    KIKI_LEAVE_Y[j],
                    9,
                );
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_x_velocity(pt.x);
                sprite.set_y_velocity(pt.y);
            }
            s @ (FIRST_JUMP | SECOND_JUMP) => {
                if self.sprite_slot_view(k).delay_aux1() == 0 {
                    let old = s;
                    let new_state = old.wrapping_add(1);
                    self.sprite_slot_view_mut(k).set_ai_state(new_state);
                    // `sprite_ai_state[k]++ >> 1 & 1` reads the *pre-increment*
                    // value; reproduce that ordering exactly.
                    self.sprite_slot_view_mut(k)
                        .set_z_velocity(KIKI_ZVEL[((old >> 1) & 1) as usize]);
                    self.sprite_sfx_queue_sfx2_with_pan(k, 0x20);
                    self.sprite_slot_view_mut(k)
                        .set_direction(((new_state >> 1) & 1) | 4);
                } else {
                    self.sprite_slot_view_mut(k)
                        .set_direction(((s >> 1) & 1) | 6);
                    let graphics = (self.game_state.frame.frame_counter >> 3) & 1;
                    self.sprite_slot_view_mut(k).set_graphics(graphics);
                }
            }
            OPEN_ENTRANCE => {
                let graphics = (self.game_state.frame.frame_counter >> 3) & 1;
                self.sprite_slot_view_mut(k).set_graphics(graphics);
                if self.sprite_slot_view(k).z() != 0 || self.sprite_slot_view(k).delay_main() != 0 {
                    return;
                }
                let j = self.sprite_slot_view(k).a() as usize;
                self.sprite_slot_view_mut(k).increment_a();
                let t = KIKI_LEAVE_Y_ACCELERATION_BY_TARGET[j];
                if t >= 0 {
                    self.sprite_slot_view_mut(k).set_direction(t as u8);
                    self.sprite_slot_view_mut(k)
                        .set_delay_main(KIKI_FINAL_LEAVE_HOP_DELAYS[j]);
                    self.sprite_slot_view_mut(k)
                        .set_x_velocity(KIKI_XVEL7[t as usize] as u8);
                    self.sprite_slot_view_mut(k)
                        .set_y_velocity(KIKI_YVEL7[t as usize] as u8);
                } else {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.increment_ai_state();
                    sprite.set_x_velocity(0);
                    sprite.set_y_velocity(0);
                    self.set_special_entrance_trigger(1);
                    self.set_subsubmodule(0);
                    self.clear_entrance_sequence_counter();
                    self.sprite_slot_view_mut(k).set_direction(0);
                    self.follower_link_state_mut().clear_immobilized();
                }
            }
            PREPARE_HOP => {
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_direction(8);
                sprite.set_graphics(0);
                // ROM Kiki_OfferEntranceService $1E:E648: `JSL GetRandomNumber : AND : ADC` consumes the RNG carry-out (the C port drops it).
                let z_velocity = self.get_random_number_with_carry().masked_adc(15, 16);
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_z_velocity(z_velocity);
                sprite.increment_ai_state();
            }
            HOP_AWAY => {
                if (self.sprite_slot_view(k).z_velocity() as i8) < 0
                    && self.sprite_slot_view(k).z() == 0
                {
                    self.sprite_slot_view_mut(k).increment_ai_state();
                    self.sprite_sfx_queue_sfx3_with_pan(k, 0x25);
                }
            }
            DONE => {}
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn kiki_draw(&mut self, k: usize) -> bool {
        let mut info = if self.sprite_slot_view(k).direction() < 8 {
            let j = (self.sprite_slot_view(k).direction() as usize) * 2
                + self.sprite_slot_view(k).graphics() as usize;
            self.set_sprite_dma_head_pointer(KIKI_DMA[j * 2]);
            self.set_sprite_dma_body_pointer(KIKI_DMA[j * 2 + 1]);
            self.sprite_draw_multiple(k, KIKI_DRAW_FRAMES1[j])
        } else {
            let gfx = self.sprite_slot_view(k).graphics() as usize;
            self.sprite_draw_multiple(k, KIKI_DRAW_FRAMES2[gfx])
        };
        if self.sprite_slot_view(k).pause() == 0 {
            // ROM $1E:E88D, $1E:E8B1
            self.sprite_draw_shadow_custom(k, &mut info, 10);
        }
        ((info.x | info.y) & 0xff00) != 0
    }

    // ----- Cucco cluster (retry: Sprite_ReturnIfLifted etc. now exist) --

    pub(in crate::zelda_rtl) fn cucco_calm(&mut self, k: usize) {
        if self.sprite_slot_view(k).delay_main() == 0 {
            let j = (self.get_random_number() & 0xf) as usize;

            self.sprite_slot_view_mut(k)
                .set_x_velocity(CUCCO_CALM_CIRCLE_X_VELOCITIES[j] as u8);
            self.sprite_slot_view_mut(k)
                .set_y_velocity(CUCCO_CALM_CIRCLE_Y_VELOCITIES[j] as u8);
            // ROM $06:a69d calls GetRandomNumber, then executes AND #$1f;
            // ADC #$10 without clearing carry. AND preserves the carry left by
            // the RNG routine, so consume the full typed RNG result here.
            let delay = self.get_random_number_with_carry().masked_adc(0x1f, 0x10);

            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_delay_main(delay);
            sprite.increment_ai_state();
        }

        self.sprite_slot_view_mut(k).set_graphics(0);

        if !self.sprite_return_if_lifted(k) {  }
    }

    pub(in crate::zelda_rtl) fn chicken_hopping(&mut self, k: usize) {
        if ((k as u8) ^ self.game_state.frame.frame_counter) & 1 != 0 {
            let collision = self.cucco_do_movement_xy(k);
            if collision != 0 {
                self.sprite_slot_view_mut(k).set_ai_state(0);
            }
        }
        self.sprite_move_z(k);
        self.sprite_slot_view_mut(k).subtract_z_velocity(2);
        if (self.sprite_slot_view(k).z() as i8) < 0 {
            self.sprite_slot_view_mut(k).set_z(0);
            if self.sprite_slot_view(k).delay_main() == 0 {
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_delay_main(32);
                sprite.set_ai_state(0);
            }
            self.sprite_slot_view_mut(k).set_z_velocity(10);
        }
        self.chicken_incr_subtype2_for_draw(k, 4);
    }

    pub(in crate::zelda_rtl) fn cucco_flee(&mut self, k: usize) {
        let _ = self.sprite_return_if_lifted(k);
        self.cucco_do_movement_xy(k);
        self.sprite_slot_view_mut(k).set_z(0);
        let fc = self.game_state.frame.frame_counter as usize;
        if (k ^ fc) & 0x1f == 0 {
            let pt = self.sprite_project_speed_towards_link(k, 16);
            self.sprite_slot_view_mut(k)
                .set_x_velocity(pt.x.wrapping_neg());
            self.sprite_slot_view_mut(k)
                .set_y_velocity(pt.y.wrapping_neg());
        }
        self.chicken_incr_subtype2_for_draw(k, 5);
        self.cucco_draw_panic(k);
    }

    pub(in crate::zelda_rtl) fn cucco_carried(&mut self, k: usize) {
        self.sprite_move_z(k);
        if self.cucco_do_movement_xy(k) != 0 {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.negate_x_velocity();
            sprite.negate_y_velocity();
            self.sprite_move_xy(k);
            self.sprite_halve_speed_xy(k);
            self.sprite_halve_speed_xy(k);
            self.bawk_bawk(k);
        }
        self.sprite_slot_view_mut(k).decrement_z_velocity();
        if (self.sprite_slot_view(k).z() as i8) < 0 {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_z(0);
            sprite.set_ai_state(2);
            let pt = self.sprite_project_speed_towards_link(k, 16);
            self.sprite_slot_view_mut(k)
                .set_x_velocity(pt.x.wrapping_neg());
            self.sprite_slot_view_mut(k)
                .set_y_velocity(pt.y.wrapping_neg());
            self.chicken_incr_subtype2_for_draw(k, 5);
            self.cucco_draw_panic(k);
        } else {
            self.chicken_incr_subtype2_for_draw(k, 4);
        }
    }

    pub(in crate::zelda_rtl) fn cucco_summon_avenger(&mut self, k: usize) {
        let fc = self.game_state.frame.frame_counter as usize;
        // Original uses `|` (bitwise OR) — preserve early exit semantics.
        if ((k ^ fc) & 0xf) as u8 | self.game_state.world.location.indoor_flag() != 0 {
            return;
        }
        let Some((j, _)) = self.spawn_sprite_dynamically_ex(k, 0xB, 10) else {
            return;
        };
        self.sprite_sfx_queue_sfx3_with_pan(j, 0x1e);
        self.sprite_slot_view_mut(j).set_c(1);
        let random = self.get_random_number_with_carry();
        let (x, y) = cucco_avenger_spawn_coordinates(
            random,
            self.game_state.display.ppu_scroll_copy.bg2_h_copy2(),
            self.game_state.display.ppu_scroll_copy.bg2_v_copy2(),
        );
        self.sprite_set_x(j, x);
        self.sprite_set_y(j, y);
        self.sprite_apply_speed_towards_link(j, 32);
        self.bawk_bawk(k);
    }

    // Helper: void BawkBawk(int k) {  // sprite_main.c:9466
    //   SpriteSfx_QueueSfx2WithPan(k, 0x30);
    // }
    pub(in crate::zelda_rtl) fn bawk_bawk(&mut self, k: usize) {
        self.sprite_sfx_queue_sfx2_with_pan(k, 0x30);
    }

    // Helper: uint8 Cucco_DoMovement_XY(int k) {  // sprite_main.c:9439
    //   Sprite_MoveXY(k);
    //   return Sprite_CheckTileCollision(k);
    // }
    pub(in crate::zelda_rtl) fn cucco_do_movement_xy(&mut self, k: usize) -> u8 {
        // $06:A6B7/$A6FF/$A7B8 fallthrough: complete three-instruction body.

        self.sprite_move_xy(k);
        // ROM $06:A7BE JSL $06:E496

        

        self.sprite_check_tile_collision(k)
    }

    // ----- Smithy cluster -----------------------------------------------

    pub(in crate::zelda_rtl) fn sprite_1_a_smithy(&mut self, k: usize) {
        match self.sprite_slot_view(k).subtype2() {
            0 => self.smithy_main(k),
            1 => self.smithy_spark(k),
            2 => self.smithy_frog(k),
            3 => self.smithy_homecoming(k),
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn smithy_homecoming(&mut self, k: usize) {
        const WALK_HOME: u8 = 0;
        const GREET: u8 = 1;

        self.returning_smithy_draw(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        match self.sprite_slot_view(k).ai_state() {
            WALK_HOME => {
                // ROM $06:B21B
                self.sprite_move_xy(k);
                let graphics = (self.game_state.frame.frame_counter >> 3) & 1;
                self.sprite_slot_view_mut(k).set_graphics(graphics);
                if self.sprite_slot_view(k).delay_main() != 0 {
                    return;
                }
                let idx = self.sprite_slot_view(k).a() as usize;
                self.sprite_slot_view_mut(k).increment_a();
                self.sprite_slot_view_mut(k)
                    .set_delay_main(RETURNING_SMITHY_DELAY[idx] as u8);
                let dir = RETURNING_SMITHY_DIR[idx];
                if dir >= 0 {
                    let j = dir as usize;
                    self.sprite_slot_view_mut(k).set_direction(dir as u8);
                    self.sprite_slot_view_mut(k)
                        .set_x_velocity(RETURNING_SMITHY_XVEL[j] as u8);
                    self.sprite_slot_view_mut(k)
                        .set_y_velocity(RETURNING_SMITHY_YVEL[j] as u8);
                } else {
                    self.sprite_slot_view_mut(k).set_ai_state(GREET);
                }
            }
            GREET => {
                self.sprite_behave_as_barrier(k);
                self.sprite_show_solicited_message(k, 0xe3);
                self.follower_link_state_mut().clear_immobilized();
                self.sprite_slot_view_mut(k).set_direction(1);
                self.game_state.inventory.save_progress.or_progress_indicator_3(32);
            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn smithy_frog(&mut self, k: usize) {
        self.smithy_frog_draw(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        self.sprite_behave_as_barrier(k);
        self.sprite_slot_view_mut(k).subtract_z_velocity(2);
        // ROM $06:B284
        self.sprite_move_z(k);
        if (self.sprite_slot_view(k).z() as i8) < 0 {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_z(0);
            sprite.set_z_velocity(16);
        }
        if self.sprite_slot_view(k).ai_state() == 0 {
            self.sprite_slot_view_mut(k).set_direction(1);
            if (self.sprite_show_solicited_message(k, 0xe1) & 0x100) != 0 {
                self.sprite_slot_view_mut(k).set_ai_state(1);
            }
        } else {
            self.follower_state_mut().set_indicator(7);
            self.load_follower_graphics();
            self.sprite_become_follower_after_graphics_load();
            self.sprite_slot_view_mut(k).set_state(0);
        }
    }

    pub(in crate::zelda_rtl) fn returning_smithy_draw(&mut self, k: usize) {
        let j = (self.sprite_slot_view(k).direction() as usize) * 2
            + self.sprite_slot_view(k).graphics() as usize;
        self.set_sprite_dma_body_pointer(RETURNING_SMITHY_DMA[j]);
        let mut info = self.sprite_draw_multiple_player_deferred(k, RETURNING_SMITHY_DRAW_FRAMES[j]);
        self.sprite_draw_shadow_custom(k, &mut info, 10);
    }

    pub(in crate::zelda_rtl) fn smithy_main(&mut self, k: usize) {
        const IDLE: u8 = 0;
        const CHECK_OFFER: u8 = 1;
        const CHECK_SWORD: u8 = 2;
        const CHECK_PAYMENT: u8 = 3;
        const HAMMER: u8 = 4;
        const HAMMER_TOGETHER: u8 = 5;
        const RETURN_SWORD: u8 = 6;
        const WAIT_START: u8 = 7;
        const WAIT_END: u8 = 9;
        const SPAWN_EFFECT: u8 = 10;
        const TALK: u8 = 11;

        self.smithy_draw(k);
        self.sprite_slot_view_mut(k).subtract_z_velocity(2);
        // ROM $06:B357
        self.sprite_move_z(k);
        if (self.sprite_slot_view(k).z() as i8) < 0 {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_z(0);
            sprite.set_z_velocity(0);
        }
        if self.sprite_return_if_inactive(k) {
            return;
        }
        let e_idx = self.sprite_slot_view(k).e() as usize;
        let other = self.sprite_slot_view(e_idx).ai_state();
        let me = self.sprite_slot_view(k).ai_state();
        if (other == 5
            || other == 7
            || other == 9
            || me == 5
            || me == 7
            || me == 9
            || (me | other) == 0)
            && {
                let old = self.sprite_slot_view(k).b();
                self.sprite_slot_view_mut(k).set_b(old.wrapping_sub(1));
                old == 0
            }
        {
            let idx = self.sprite_slot_view(k).a() as usize;
            self.sprite_slot_view_mut(k)
                .set_a(((idx as u8).wrapping_add(1)) & 7);
            self.sprite_slot_view_mut(k).set_graphics(SMITHY_GFX[idx]);
            self.sprite_slot_view_mut(k)
                .set_b(SMITHY_FRAME_DURATIONS[idx]);
            if idx == 1 {
                self.sprite_slot_view_mut(k).set_z_velocity(16);
            }
            if idx == 3 {
                self.smithy_spawn_spark(k);
                self.sprite_sfx_queue_sfx2_with_pan(k, 0x5);
            }
        }
        match self.sprite_slot_view(k).ai_state() {
            IDLE => {
                self.sprite_slot_view_mut(k).set_c(0);
                if self.game_state.sprites.follower_runtime.indicator() != 8 {
                    if self.smithy_listen_for_hammer(k) {
                        self.sprite_show_message_unconditional(0xe4);
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.set_delay_aux1(96);
                        sprite.increment_c();
                    } else if (self
                        .game_state
                        .inventory
                        .save_progress
                        .progress_indicator_3()
                        & 0x20)
                        != 0
                    {
                        if (self.sprite_show_solicited_message(k, 0xd8) & 0x100) != 0 {
                            let mut sprite = self.sprite_slot_view_mut(k);
                            sprite.increment_ai_state();
                            sprite.increment_c();
                        }
                    } else {
                        self.sprite_show_solicited_message(k, 0xdf);
                    }
                } else if (self.game_state.player.follower_link.y() as u8) < 0xc2 {
                    self.sprite_show_message_unconditional(0xe0);
                    self.sprite_slot_view_mut(k).set_ai_state(SPAWN_EFFECT);
                    self.follower_link_state_mut().increment_immobilized_flag();
                }
            }
            CHECK_OFFER => {
                if self.multiselect_choice().value_word() == 0 {
                    self.sprite_show_message_unconditional(0xd9);
                    self.sprite_slot_view_mut(k).set_ai_state(CHECK_SWORD);
                } else {
                    self.sprite_show_message_unconditional(0xdc);
                    self.sprite_slot_view_mut(k).set_ai_state(IDLE);
                }
            }
            CHECK_SWORD => {
                if self.multiselect_choice().value_word() == 0 {
                    if self.game_state.inventory.items.sword_type() < 3 {
                        self.sprite_show_message_unconditional(0xda);
                        self.sprite_slot_view_mut(k).set_ai_state(CHECK_PAYMENT);
                    } else {
                        self.sprite_show_message_unconditional(0xdb);
                        self.sprite_slot_view_mut(k).set_ai_state(IDLE);
                    }
                } else {
                    self.sprite_show_message_unconditional(0xdc);
                    self.sprite_slot_view_mut(k).set_ai_state(IDLE);
                }
            }
            CHECK_PAYMENT => {
                let choice = self.multiselect_choice().value_word();
                let rupees = self.game_state.inventory.player_resources.rupees_goal();
                if choice != 0 || rupees < 10 {
                    self.sprite_show_message_unconditional(0xdc);
                    self.sprite_slot_view_mut(k).set_ai_state(IDLE);
                } else {
                    self.game_state.inventory.player_resources
                        .set_rupees_goal(rupees.wrapping_sub(10));
                    self.sprite_show_message_unconditional(0xdd);
                    let e_idx = self.sprite_slot_view(k).e() as usize;
                    self.sprite_slot_view_mut(e_idx).set_ai_state(HAMMER_TOGETHER);
                    self.sprite_slot_view_mut(k).set_ai_state(HAMMER_TOGETHER);
                    self.clear_flag_overworld_area_changed();
                    self.game_state.inventory.items.set_sword_type(255);
                    self.game_state.inventory.save_progress.or_progress_indicator_3(128);
                }
            }
            HAMMER | HAMMER_TOGETHER => {
                self.sprite_slot_view_mut(k).set_c(0);
                if self.smithy_listen_for_hammer(k) {
                    self.sprite_show_message_unconditional(0xe4);
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_delay_aux1(96);
                    sprite.increment_c();
                } else if self.game_state.world.region.flag_overworld_area_changed() {
                    if (self.sprite_show_solicited_message(k, 0xde) & 0x100) != 0 {
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.increment_ai_state();
                        sprite.set_graphics(4);
                    }
                } else {
                    self.sprite_show_solicited_message(k, 0xe2);
                }
            }
            RETURN_SWORD => {
                self.sprite_slot_view_mut(k).set_ai_state(IDLE);
                let e_idx = self.sprite_slot_view(k).e() as usize;
                self.sprite_slot_view_mut(e_idx).set_ai_state(IDLE);
                self.follower_link_state_mut().set_item_receipt_method(0);
                self.link_receive_item(2, 0);
                self.complete_smithy_tempered_sword_receipt();
            }
            WAIT_START..=WAIT_END => {}
            SPAWN_EFFECT => {
                if let Some((j, _)) = self.spawn_sprite_dynamically(k, 0x1a) {
                    let lx = self.game_state.player.follower_link.x();
                    let ly = self.game_state.player.follower_link.y();
                    self.sprite_set_x(j, lx);
                    self.sprite_set_y(j, ly);
                    let mut slot = self.sprite_slot_view_mut(j);
                    slot.set_subtype2(3);
                    slot.set_ignore_projectile(3);
                }
                self.sprite_slot_view_mut(k).set_ai_state(TALK);
                self.follower_state_mut().set_indicator(0);
                self.sprite_slot_view_mut(k).set_graphics(4);
            }
            TALK => {
                self.sprite_show_solicited_message(k, 0xe3);
            }
            _ => {}
        }
    }

    /// Source suffix after Smithy_GiveTemperedSword's `Link_ReceiveItem(2, 0)`.
    pub(in crate::zelda_rtl) fn complete_smithy_tempered_sword_receipt(&mut self) {
        self.game_state.inventory.save_progress
            .clear_progress_indicator_3_bits(0x80);
    }

    pub(in crate::zelda_rtl) fn smithy_listen_for_hammer(&mut self, k: usize) -> bool {
        if self.sprite_slot_view(k).delay_aux1() != 0 {
            return false;
        }
        if self.game_state.inventory.save_progress.hud_current_item() != HUD_ITEM_HAMMER {
            return false;
        }
        if !self.game_state.player.follower_link.item_in_hand_has(2) {
            return false;
        }
        if self.game_state.player.follower_link.action_handler_timer() != 2 {
            return false;
        }
        self.sprite_check_damage_to_link_same_layer(k)
    }

    pub(in crate::zelda_rtl) fn smithy_spawn_dwarf_pal(&mut self, k: usize) -> i32 {
        let Some((j, _)) = self.spawn_sprite_dynamically(k, 0x1a) else {
            return -1;
        };
        let (rx, ry) = self.spawn_info_for_dn();
        self.sprite_set_x(j, rx);
        self.sprite_set_y(j, ry);
        let x_low = self.sprite_slot_view(j).x_low().wrapping_add(0x2C);
        let mut slot = self.sprite_slot_view_mut(j);
        slot.set_x_low(x_low);
        slot.set_direction(1);
        slot.set_a(4);
        slot.set_ignore_projectile(4);
        j as i32
    }

    pub(in crate::zelda_rtl) fn smithy_draw(&mut self, k: usize) {
        let frame = usize::from(self.sprite_slot_view(k).graphics()) * 2 + usize::from(self.sprite_slot_view(k).direction());
        let mut info = self.sprite_draw_multiple_player_deferred(k, SMITHY_DRAW_FRAMES[frame]);
        self.sprite_draw_shadow_custom(k, &mut info, 10);
    }

    pub(in crate::zelda_rtl) fn smithy_spark(&mut self, k: usize) {
        self.smithy_spark_draw(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        if self.sprite_slot_view(k).delay_main() != 0 {
            return;
        }
        let j = self.sprite_slot_view(k).a() as usize;
        self.sprite_slot_view_mut(k)
            .set_a(((j as u8).wrapping_add(1)) & 7);
        let g = SMITHY_SPARK_GFX[j];
        if g < 0 {
            self.sprite_slot_view_mut(k).set_state(0);
            return;
        }
        self.sprite_slot_view_mut(k).set_graphics(g as u8);
        self.sprite_slot_view_mut(k)
            .set_delay_main(SMITHY_SPARK_DELAY[j] as u8);
    }

    pub(in crate::zelda_rtl) fn smithy_spawn_spark(&mut self, k: usize) {
        if let Some((j, _)) = self.spawn_sprite_dynamically(k, 0x1a) {
            let (rx, ry) = self.spawn_info_for_dn();
            self.sprite_set_x(j, rx);
            self.sprite_set_y(j, ry);
            let delta: i8 = if self.sprite_slot_view(k).direction() != 0 {
                -15
            } else {
                15
            };
            let x_low = (self.sprite_slot_view(j).x_low() as i8).wrapping_add(delta) as u8;
            let y_low = self.sprite_slot_view(j).y_low().wrapping_add(2);
            let mut slot = self.sprite_slot_view_mut(j);
            slot.set_x_low(x_low);
            slot.set_y_low(y_low);
            slot.set_subtype2(1);
        }
    }

    pub(super) fn spawn_info_for_dn(&self) -> (u16, u16) {
        (
            self.game_state.sprites.workspace.current_sprite_x(),
            self.game_state.sprites.workspace.current_sprite_y(),
        )
    }

    pub(super) fn thief_draw_apply_head_overrides_for_dn(&mut self, k: usize) {
        let oam = self.game_state.oam.current_pointer_usize();
        let j = self.sprite_slot_view(k).head_direction() as usize;
        self.oam_state_mut().set_entry_char(oam, THIEF_DRAW_CHAR[j]);
        self.oam_state_mut()
            .merge_entry_flags(oam, !0x40, THIEF_DRAW_FLAGS[j]);
    }
}
