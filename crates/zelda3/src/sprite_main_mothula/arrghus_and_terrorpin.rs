//! Arrghus, Arrghi puff clouds, and Terrorpin.

use super::*;

impl ZeldaState {
    pub(in crate::zelda_rtl) fn sprite_8_c_arrghus(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).or_object_priority(0x30);
        self.arrghus_draw(k);

        if self.sprite_slot_view(k).state()!=9 {  }
        else {
            if self.sprite_slot_view(k).z()>=96 {  }
        }
        if (self.sprite_slot_view(k).state() != 9 || self.sprite_slot_view(k).z() < 96)
            && self.sprite_return_if_inactive(k)
        {
            return;
        }

        self.arrghus_handle_puffs(k);

        self.overlord_slot_view_mut(4).set_x_low(1);
        if (self.sprite_slot_view(k).hit_timer() & 127) == 2 {
            self.arrghus_set_state3(k);

            self.sprite_slot_view_mut(k).set_flags3(64);
        }

        if self.sprite_return_if_recoiling(k) {
            return;
        }

        self.sprite_check_damage_to_link(k);

        self.sprite_slot_view_mut(k).increment_subtype2();
        if ((self.sprite_slot_view(k).subtype2().wrapping_sub(1)) & 3) == 0 {
            self.sprite_slot_view_mut(k).add_g(1);
            if self.sprite_slot_view(k).g() == 9 {
                self.sprite_slot_view_mut(k).set_g(0);
            }

            let graphics = ARRGHUS_GRAPHICS_BY_STEP[usize::from(self.sprite_slot_view(k).g())];
            self.sprite_slot_view_mut(k).set_graphics(graphics);
        }

        // ROM $1E:B48E -> $1E:8B2E -> $06:E496

        let collision = self.sprite_check_tile_collision(k);

        if collision != 0 {
            if self.sprite_slot_view(k).ai_state() == 5 {
                if (collision & 3) != 0 {
                    let x_velocity = (0u8).wrapping_sub(self.sprite_slot_view(k).x_velocity());
                    self.sprite_slot_view_mut(k).set_x_velocity(x_velocity);
                } else {
                    let y_velocity = (0u8).wrapping_sub(self.sprite_slot_view(k).y_velocity());
                    self.sprite_slot_view_mut(k).set_y_velocity(y_velocity);
                }
            } else {
                self.sprite_zero_velocity_xy(k);
            }
        }


        self.arrghus_state(k);
    }

    pub(in crate::zelda_rtl) fn arrghus_state(&mut self, k: usize) {
        const DRIFT: u8 = 0;
        const WAIT: u8 = 1;
        const SPREAD_PUFFS: u8 = 2;
        const RISE: u8 = 3;
        const DROP: u8 = 4;
        const BOUNCE: u8 = 5;

        let state = self.sprite_slot_view(k).ai_state();
        let _owner = match state {0=>0x1eb593,1=>0x1eb5c8,2=>0x1eb63d,3=>0x1eb4ca,4=>0x1eb4ef,5=>0x1eb532,_=>return};

        match self.sprite_slot_view(k).ai_state() {
            DRIFT => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut actor = self.sprite_slot_view_mut(k);
                    actor.set_ai_state(WAIT);
                    actor.set_delay_main(48);
                }

                self.sprite_move_xy(k);

                let x=self.sprite_slot_view(k).x_velocity();let tx=self.sprite_slot_view(k).head_direction();
                if x==tx {  }
                else {  if sign8(x.wrapping_sub(tx)) {  } }

                let y=self.sprite_slot_view(k).y_velocity();let ty=self.sprite_slot_view(k).direction();
                if y==ty {  }
                else {  if sign8(y.wrapping_sub(ty)) {  } }

                self.sprite_approach_target_speed(
                    k,
                    self.sprite_slot_view(k).head_direction(),
                    self.sprite_slot_view(k).direction(),
                );
            }
            WAIT => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.sprite_slot_view_mut(k).set_ai_state(DRIFT);
                    let clear=self.sprite_check_if_screen_is_clear();

                    if !clear {
                        self.overlord_slot_view_mut(3).add_x_low(1);
                        if self.overlord_slot_view(3).x_low() == 4 {
                            self.overlord_slot_view_mut(3).set_x_low(0);
                            let mut actor = self.sprite_slot_view_mut(k);
                            actor.set_ai_state(SPREAD_PUFFS);
                            actor.set_delay_main(176);
                        } else {
                            // ROM Sprite_8C_Arrghus $1E:B5FD: `JSL GetRandomNumber : AND : ADC` consumes the RNG carry-out (the C port drops it).
                            let value = self.get_random_number_with_carry().masked_adc(63, 48);

                            self.sprite_slot_view_mut(k).set_delay_main(value);
                            let speed = (self.sprite_slot_view(k).delay_main() & 3).wrapping_add(8);
                            let pt = self.sprite_project_speed_towards_link_long_marked(k, speed);

                            let mut actor = self.sprite_slot_view_mut(k);
                            actor.set_head_direction(pt.x);
                            actor.set_direction(pt.y);
                        }
                    } else {
                        self.arrghus_set_state3(k);
                    }
                } else {
                    self.sprite_move_xy(k);

                    let x=self.sprite_slot_view(k).x_velocity();
                    if x==0 {  }
                    else {  if sign8(x) {  } }

                    let y=self.sprite_slot_view(k).y_velocity();
                    if y==0 {  }
                    else {  if sign8(y) {  } }

                    self.sprite_approach_target_speed(k, 0, 0);
                }
            }
            SPREAD_PUFFS => {
                self.overlord_slot_view_mut(4).set_x_low(8);
                if self.sprite_slot_view(k).delay_main() < 32 {
                    self.overlord_slot_view_mut(2).subtract_x_low(1);
                    if sign8(self.overlord_slot_view(2).x_low()) {
                        self.overlord_slot_view_mut(2).set_x_low(0);
                        let mut actor = self.sprite_slot_view_mut(k);
                        actor.set_ai_state(WAIT);
                        actor.set_delay_main(112);
                    }
                } else if self.sprite_slot_view(k).delay_main() < 96 {
                    self.overlord_slot_view_mut(2).add_x_low(1);
                } else if self.sprite_slot_view(k).delay_main() == 96 {
                    self.sprite_sfx_queue_sfx3_with_pan(k, 0x26);

                } else if (self.sprite_slot_view(k).delay_main() & 0x0f) == 0 {
                    self.sprite_sfx_queue_sfx3_with_pan(k, 0x06);

                }
            }
            RISE => {
                self.sprite_slot_view_mut(k).set_z_velocity(120);
                // ROM $1E:B4CF
                self.sprite_move_z(k);

                if self.sprite_slot_view(k).z() >= 224 {
                    let mut actor = self.sprite_slot_view_mut(k);
                    actor.set_delay_main(64);
                    actor.set_ai_state(DROP);
                    actor.set_z_velocity(0);
                    let new_x_low = self.game_state.player.follower_link.x() as u8;
                    self.sprite_slot_view_mut(k).set_x_low(new_x_low);
                    let new_y_low = self.game_state.player.follower_link.y() as u8;
                    self.sprite_slot_view_mut(k).set_y_low(new_y_low);
                }

            }
            DROP => {
                let mut a = self.sprite_slot_view(k).delay_main();
                if a == 0 {
                    self.sprite_slot_view_mut(k).set_z_velocity(144);
                    let old_z = self.sprite_slot_view(k).z();
                    // ROM $1E:B4CF
                    self.sprite_move_z(k);

                    a = old_z ^ self.sprite_slot_view(k).z();
                    if sign8(a) {
                        a = self.sprite_slot_view(k).z();
                        if sign8(a) {
                            self.sprite_slot_view_mut(k).set_z(0);
                            self.sprite_spawn_big_splash(k);

                            let mut actor = self.sprite_slot_view_mut(k);
                            actor.set_ai_state(BOUNCE);
                            actor.set_delay_main(32);
                            self.sprite_sfx_queue_sfx3_with_pan(k, 0x03);

                            let mut actor = self.sprite_slot_view_mut(k);
                            actor.set_x_velocity(32);
                            actor.set_y_velocity(32);
                        }
                    }
                }

                if a == 1 {
                    self.sprite_sfx_queue_sfx2_with_pan(k, 0x20);

                }
            }
            BOUNCE => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.sprite_slot_view_mut(k).set_flags3(0);
                    self.sprite_move_xy(k);

                    self.sprite_check_damage_from_link(k);

                    if (self.game_state.frame.frame_counter & 7) == 0 {
                        self.sprite_sfx_queue_sfx2_with_pan(k, 0x28);

                        let limit=if sign8(self.sprite_slot_view(k).y_velocity()) {  29 } else {  14 };
                        for i in (0..=limit).rev() {
                            if self.garnish_slot_view(i).is_empty() { break; }

                        }
                        let j = self.garnish_alloc_limit(
                            if sign8(self.sprite_slot_view(k).y_velocity()) {
                                29
                            } else {
                                14
                            },
                        );
                        if j >= 0 {
                            let j = j as usize;
                            let sprite = self.sprite_slot_view(k);
                            let x_low = sprite.x_low();
                            let x_high = sprite.x_high();
                            let y_low = sprite.y_low().wrapping_add(24);
                            let y_high = sprite.y_high();
                            {
                                let mut garnish = self.garnish_slot_view_mut(j);
                                garnish.set_garnish_type(21);
                                garnish.set_x_low(x_low);
                                garnish.set_x_high(x_high);
                                garnish.set_y_low(y_low);
                                garnish.set_y_high(y_high);
                                garnish.set_countdown(15);
                            }
                            self.game_state.sprites.garnish_runtime.set_active_type(21);
                        }
                    }
                }
            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn arrghus_set_state3(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).set_ai_state(3);
        self.sprite_sfx_queue_sfx3_with_pan(k,0x32);

        self.sprite_slot_view_mut(k).set_subtype2(0);
    }

    pub(in crate::zelda_rtl) fn arrghus_draw(&mut self, k: usize) {
        self.sprite_draw_multiple(k, ArrghusPose::Body.frame());

        let oam = self.game_state.oam.current_pointer_usize();
        let chr = self.sprite_slot_view(k).graphics().wrapping_mul(2);
        for i in 0..4 {
            let addr = oam + i * 4;
            let charnum = self.game_state.oam.entry_char(addr).wrapping_add(chr);
            self.oam_state_mut().set_entry_char(addr, charnum);
        }

        if self.sprite_slot_view(k).ai_state() == 5 {
            self.oam_state_mut().hide_entry(oam + 4 * 4);
        }

        if (self.sprite_slot_view(k).subtype2() & 8) != 0 {
            self.oam_state_mut().or_entry_flags(oam + 4 * 4, 0x40);
        }

        if self.sprite_slot_view(k).ai_state() != 5 {
            let cur = self.game_state.oam.current_pointer();
            self.oam_state_mut()
                .set_current_pointer(cur.wrapping_add(4));
            let ext = self.game_state.oam.current_extended_pointer();
            self.oam_state_mut()
                .set_current_extended_pointer(ext.wrapping_add(1));
            if self.sprite_slot_view(k).z() < 0xa0 {
                let bak = self.sprite_slot_view(k).oam_flags();
                self.sprite_slot_view_mut(k).and_oam_flags(!1);
                self.sprite_draw_big_shadow(k, 0);

                self.sprite_slot_view_mut(k).set_oam_flags(bak);
            }

        } else {
            self.sprite_draw_large_water_turbulence(k);

        }
    }

    pub(in crate::zelda_rtl) fn sprite_8_d_arrghi(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).or_object_priority(0x30);
        // ROM $1E:B8CC JSL $06:DBF0
        self.sprite_draw_single_large(k);

        if self.sprite_return_if_inactive(k) {
            return;
        }

        self.sprite_slot_view_mut(k).increment_subtype2();
        let value =
            ARRGHI_GRAPHICS_BY_STEP[usize::from((self.sprite_slot_view(k).subtype2() >> 3) & 7)];
        self.sprite_slot_view_mut(k).set_graphics(value);

        if self.sprite_slot_view(k).b() != 0 {
            let j = usize::from(self.sprite_slot_view(k).b() - 1);
            if self.ancilla_slot_view(j).ancilla_type() != 0 {
                let (x_low, x_high, y_low, y_high) = {
                    let ancilla = self.ancilla_slot_view(j);
                    (
                        ancilla.x_low(),
                        ancilla.x_high(),
                        ancilla.y_low(),
                        ancilla.y_high(),
                    )
                };
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_x_low(x_low);
                sprite.set_x_high(x_high);
                sprite.set_y_low(y_low);
                sprite.set_y_high(y_high);
                sprite.set_oam_flags(5);
                sprite.and_flags3(!0x40);
                return;
            }

            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_ai_state(1);
            sprite.set_b(0);
            sprite.set_delay_main(32);
        }

        if self.sprite_slot_view(k).delay_main() == 0 {
            self.sprite_check_damage_to_link(k);
        }

        if self.sprite_slot_view(k).ai_state() == 0 {
            let home = self.arrghus_puff_home_position(k);
            let x_low = home.x_low();
            let x_high = home.x_high();
            let y_low = home.y_low();
            let y_high = home.y_high();
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_x_low(x_low);
            sprite.set_x_high(x_high);
            sprite.set_y_low(y_low);
            sprite.set_y_high(y_high);
            return;
        }

        // ROM $1E:B94A JSL $06:F2AA
        self.sprite_check_damage_from_link(k);

        if (((k as u8) ^ self.game_state.frame.frame_counter) & 3) == 0 {
            let home = self.arrghus_puff_home_position(k);
            let x = home.x();
            let y = home.y();
            let x_low = home.x_low();
            let y_low = home.y_low();
            // ROM $1E:B96B
            let pt = self.sprite_project_speed_towards_location_long_marked(k, x, y, 4);

            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_y_velocity(pt.y);
            sprite.set_x_velocity(pt.x);
            let _close_x = self.sprite_slot_view(k).x_low().wrapping_sub(x_low).wrapping_add(8) < 16;
            let _close_y = self.sprite_slot_view(k).y_low().wrapping_sub(y_low).wrapping_add(8) < 16;

            if self
                .sprite_slot_view(k)
                .x_low()
                .wrapping_sub(x_low)
                .wrapping_add(8)
                < 16
                && self
                    .sprite_slot_view(k)
                    .y_low()
                    .wrapping_sub(y_low)
                    .wrapping_add(8)
                    < 16
            {
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_ai_state(0);
                sprite.set_oam_flags(0x0d);
                sprite.or_flags3(0x40);
            }
        }

        // ROM $1E:B9A5
        self.sprite_move_xy(k);

    }

    pub(in crate::zelda_rtl) fn sprite_8_f_blob(&mut self, k: usize) {
        const WAIT_FOR_LINK: u8 = 0;
        const PREPARE_JUMP: u8 = 1;
        const JUMP: u8 = 2;
        const PURSUE: u8 = 3;

        // $1E:B002..B04C and all four B055..B1C0 state tails.
        // Only self instructions and the local-dispatch stack tail; children stay separate.

        if self.sprite_slot_view(k).state() != 9 {  }
        else {
            if self.sprite_slot_view(k).e() == 0 {  }
        }
        if self.sprite_slot_view(k).state() == 9 && self.sprite_slot_view(k).e() != 0 {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_e(0);
            sprite.set_x_velocity(1);
            // ROM $1E:B016 -> $1E:8B2E -> $06:E496
            let collided = self.sprite_check_tile_collision(k);

            self.sprite_slot_view_mut(k).set_x_velocity(0);
            if collided != 0 {
                self.sprite_slot_view_mut(k).set_state(0);
                return;
            }

            self.sprite_sfx_queue_sfx2_with_pan(k, 0x20);
        }

        if self.sprite_slot_view(k).c() != 0 {
            self.sprite_slot_view_mut(k).set_object_priority(0x30);
        }

        self.zol_draw(k);

        if self.sprite_return_if_inactive(k) {
            return;
        }

        if self.sprite_slot_view(k).ai_state() >= JUMP {
            // ROM $1E:B03F JSL $06:F2AA
            self.sprite_check_damage_from_link(k);
        }

        if self.sprite_return_if_recoiling(k) {
            return;
        }


        match self.sprite_slot_view(k).ai_state() {
            WAIT_FOR_LINK => {
                let bak = self.sprite_slot_view(k).flags4();
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.or_flags4(9);
                sprite.or_flags2(0x80);
                let hit_link = self.sprite_check_damage_to_link(k);

                self.sprite_slot_view_mut(k).set_flags4(bak);
                if hit_link {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.increment_ai_state();
                    sprite.set_delay_main(127);
                    sprite.and_flags2(!0x80);
                    self.sprite_set_x(k, self.game_state.player.follower_link.x());
                    self.sprite_set_y(k, self.game_state.player.follower_link.y().wrapping_add(8));
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_delay_aux4(48);
                    sprite.set_ignore_projectile(0);
                }

            }
            PREPARE_JUMP => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.increment_ai_state();
                    sprite.set_z_velocity(32);
                    self.sprite_apply_speed_towards_link(k, 16);

                    self.sprite_sfx_queue_sfx3_with_pan(k, 0x30);

                } else {
                    let value = BLOB_POPPING_OUT_GRAPHICS
                        [usize::from(self.sprite_slot_view(k).delay_main() >> 3)];
                    self.sprite_slot_view_mut(k).set_graphics(value);
                }
            }
            JUMP => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    // ROM $1E:B03F JSL $06:F2AA
                    self.sprite_check_damage_from_link(k);

                    self.sprite_move_xy(k);

                    // ROM $1E:B016 -> $1E:8B2E -> $06:E496
                    self.sprite_check_tile_collision(k);

                    let old_z = self.sprite_slot_view(k).z();
                    self.sprite_move_z(k);

                    if !sign8(self.sprite_slot_view(k).z_velocity().wrapping_add(64)) {
                        self.sprite_slot_view_mut(k).subtract_z_velocity(2);
                    }

                    if !sign8(self.sprite_slot_view(k).z() ^ old_z) {  }
                    else {
                        if !sign8(self.sprite_slot_view(k).z()) {  }
                    }
                    if sign8(self.sprite_slot_view(k).z() ^ old_z)
                        && sign8(self.sprite_slot_view(k).z())
                    {
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.set_z_velocity(0);
                        sprite.set_z(0);
                        sprite.set_c(0);
                        sprite.set_delay_main(31);
                        sprite.set_head_direction(8);
                    }

                } else if self.sprite_slot_view(k).delay_main() == 1 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_delay_main(32);
                    sprite.increment_ai_state();
                    sprite.set_graphics(0);
                } else {
                    let value = BLOB_FALLING_GRAPHICS
                        [usize::from((self.sprite_slot_view(k).delay_main() - 1) >> 4)];
                    self.sprite_slot_view_mut(k).set_graphics(value);
                    let value = BLOB_FALLING_X_VELOCITIES
                        [usize::from((self.game_state.frame.frame_counter >> 1) & 1)]
                        as u8;
                    self.sprite_slot_view_mut(k).set_x_velocity(value);
                    self.sprite_move_x(k);

                }
            }
            PURSUE => {
                self.sprite_check_damage_to_link(k);

                if self.sprite_slot_view(k).delay_aux1() == 0 {
                    self.sprite_apply_speed_towards_link(k, 48);

                    let value = self.get_random_number();

                    self.sprite_slot_view_mut(k).set_delay_aux1((value & 63) | 96);
                    let value = (self.sprite_slot_view(k).oam_flags() & 0x3f)
                        | if sign8(self.sprite_slot_view(k).x_velocity()) {
                            0x40
                        } else {
                            0
                        };
                    self.sprite_slot_view_mut(k).set_oam_flags(value);
                }

                if self.sprite_slot_view(k).delay_aux2() == 0 {
                    self.sprite_slot_view_mut(k).increment_subtype2();
                    if ((self.sprite_slot_view(k).subtype2() & 14)
                        | self.sprite_slot_view(k).wall_collision())
                        == 0
                    {
                        self.sprite_move_xy(k);

                        self.sprite_slot_view_mut(k).add_g(1);
                        if self.sprite_slot_view(k).g() == self.sprite_slot_view(k).head_direction()
                        {
                            self.sprite_slot_view_mut(k).set_g(0);
                            // ROM Sprite_8F_Blob $1E:B190: `JSL GetRandomNumber : AND : ADC` consumes the RNG carry-out (the C port drops it).
                            let value = self.get_random_number_with_carry().masked_adc(31, 64);

                            self.sprite_slot_view_mut(k).set_delay_aux2(value);
                            let value = self.get_random_number() & 31;

                            self.sprite_slot_view_mut(k).set_head_direction(value | 16);
                        }
                    }

                    // ROM $1E:B016 -> $1E:8B2E -> $06:E496
                    self.sprite_check_tile_collision(k);

                    let graphics = (self.sprite_slot_view(k).subtype2() & 8) >> 3;
                    self.sprite_slot_view_mut(k).set_graphics(graphics);
                } else {

                    let value = if (self.sprite_slot_view(k).delay_aux2() & 0x10) != 0 {
                        1
                    } else {
                        0
                    };
                    self.sprite_slot_view_mut(k).set_graphics(value);
                }
            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn sprite_8_e_terrorpin(&mut self, k: usize) {
        // ROM $1E:B26F JSL $06:DBF0
        self.sprite_draw_single_large(k);

        // ROM $1E:B273 -> $1E:8B2E -> $06:E496
        self.sprite_check_tile_collision(k);

        if self.sprite_return_if_inactive(k) {
            return;
        }

        if self.sprite_return_if_recoiling(k) {
            return;
        }

        if self.sprite_slot_view(k).delay_aux2() == 0 {
            // ROM $1E:B281 JSL $06:F2AA
            self.sprite_check_damage_from_link(k);
        }

        self.terrorpin_check_for_hammer(k);

        self.sprite_move_xyz(k);


        match self.sprite_slot_view(k).b() {
            0 => {
                if self.sprite_slot_view(k).delay_aux4() == 0 {
                    // ROM Sprite_8E_Terrorpin $1E:B2AC: `JSL GetRandomNumber : AND : ADC` consumes the RNG carry-out (the C port drops it).
                    let value = self.get_random_number_with_carry().masked_adc(31, 32);

                    self.sprite_slot_view_mut(k).set_delay_aux4(value);
                    let value = self.sprite_direction_to_face_link(k);

                    self.sprite_slot_view_mut(k).set_direction(value);
                }

                let j = usize::from(
                    self.sprite_slot_view(k)
                        .direction()
                        .wrapping_add(self.sprite_slot_view(k).g()),
                );
                self.sprite_slot_view_mut(k)
                    .set_x_velocity(TERRORPIN_X_VELOCITIES[j] as u8);
                self.sprite_slot_view_mut(k)
                    .set_y_velocity(TERRORPIN_Y_VELOCITIES[j] as u8);
                self.sprite_slot_view_mut(k).subtract_z_velocity(2);
                if sign8(self.sprite_slot_view(k).z()) {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_z(0);
                    sprite.set_z_velocity(0);
                }


                let value = (self.game_state.frame.frame_counter
                    >> if self.sprite_slot_view(k).g() != 0 {
                        2
                    } else {
                        3
                    })
                    & 1;
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_graphics(value);
                sprite.or_flags3(64);
                sprite.set_deflection_bits(4);
                self.sprite_check_damage_to_link(k);

            }
            1 => {
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.and_flags3(191);
                sprite.set_deflection_bits(0);
                if self.sprite_slot_view(k).delay_aux4() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_b(0);
                    sprite.set_z_velocity(32);
                    sprite.set_delay_aux4(64);
                    return;
                }

                self.sprite_slot_view_mut(k).subtract_z_velocity(2);
                if sign8(self.sprite_slot_view(k).z()) {
                    self.sprite_slot_view_mut(k).set_z(0);
                    let t = (0u8).wrapping_sub(self.sprite_slot_view(k).z_velocity()) >> 1;

                    self.sprite_slot_view_mut(k)
                        .set_z_velocity(if t < 9 { 0 } else { t });
                    let x_velocity = (self.sprite_slot_view(k).x_velocity() as i8 >> 1) as u8;
                    self.sprite_slot_view_mut(k).set_x_velocity(x_velocity);
                    if self.sprite_slot_view(k).x_velocity() == 0xff {
                        self.sprite_slot_view_mut(k).set_x_velocity(0);
                    }

                    let y_velocity = (self.sprite_slot_view(k).y_velocity() as i8 >> 1) as u8;
                    self.sprite_slot_view_mut(k).set_y_velocity(y_velocity);
                    if self.sprite_slot_view(k).y_velocity() == 0xff {
                        self.sprite_slot_view_mut(k).set_y_velocity(0);
                    }
                }

                if self.sprite_slot_view(k).delay_aux4() < 64 {
                    let value = TERRORPIN_OVERTURNED_X_VELOCITIES
                        [usize::from((self.sprite_slot_view(k).delay_aux4() >> 1) & 1)]
                        as u8;
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_x_velocity(value);
                    sprite.increment_subtype2();
                }

                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_graphics(2);
                sprite.increment_subtype2();
                let value = (self.sprite_slot_view(k).oam_flags() & !0x40)
                    | TERRORPIN_OAM_FLAGS
                        [usize::from((self.sprite_slot_view(k).subtype2() >> 3) & 1)];
                self.sprite_slot_view_mut(k).set_oam_flags(value);
            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn terrorpin_check_for_hammer(&mut self, k: usize) {
        let grounded = self.sprite_slot_view(k).z() | self.sprite_slot_view(k).delay_aux2() == 0;
        if !grounded {  }
        else {
            if self.sprite_slot_view(k).floor() != self.game_state.player.follower_link.lower_level_state() {  }
            else {
                if self.game_state.player.follower_link.has_disabled_oam_offsets() {  }
                else {  if !self.game_state.player.follower_link.item_in_hand_has(0x0a) {  } }
            }
        }
        if (self.sprite_slot_view(k).z() | self.sprite_slot_view(k).delay_aux2()) == 0
            && self.sprite_slot_view(k).floor()
                == self.game_state.player.follower_link.lower_level_state()
            && !self
                .game_state
                .player
                .follower_link
                .has_disabled_oam_offsets()
            && self.game_state.player.follower_link.item_in_hand_has(0x0a)
        {
            let mut hb = SpriteHitBox {
                r0_xlo: 0,
                r8_xhi: 0,
                r1_ylo: 0,
                r9_yhi: 0,
                r2: 0,
                r3: 0,
                r4_spr_xlo: 0,
                r10_spr_xhi: 0,
                r5_spr_ylo: 0,
                r11_spr_yhi: 0,
                r6_spr_xsize: 0,
                r7_spr_ysize: 0,
            };
            self.player_setup_action_hit_box(&mut hb);

            self.terrorpin_set_up_hammer_hit_box(k, &mut hb);

            let overlap = self.check_if_hit_boxes_overlap(&hb);

            if overlap {
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_x_velocity((0u8).wrapping_sub(sprite.view().x_velocity()));
                sprite.set_y_velocity((0u8).wrapping_sub(sprite.view().y_velocity()));
                sprite.set_delay_aux2(32);
                sprite.set_z_velocity(32);
                sprite.set_g(4);
                sprite.xor_b(1);
                let value = if self.sprite_slot_view(k).b() != 0 {
                    0xff
                } else {
                    0x40
                };

                self.sprite_slot_view_mut(k).set_delay_aux4(value);
            }
        }

        self.sprite_slot_view_mut(k).set_head_direction(0);
    }

    pub(in crate::zelda_rtl) fn terrorpin_set_up_hammer_hit_box(&self, k: usize, hb: &mut SpriteHitBox) {
        let x = self.sprite_get_x(k).wrapping_sub(16);
        let y = self.sprite_get_y(k).wrapping_sub(16);
        hb.r4_spr_xlo = x as u8;
        hb.r10_spr_xhi = (x >> 8) as u8;
        hb.r5_spr_ylo = y as u8;
        hb.r11_spr_yhi = (y >> 8) as u8;
        hb.r6_spr_xsize = 48;
        hb.r7_spr_ysize = 48;
    }

    pub(in crate::zelda_rtl) fn sprite_8_b_gibdo(&mut self, k: usize) {
        const CHOOSE_DIRECTION: u8 = 0;
        const WALK: u8 = 1;

        self.gibdo_draw(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        if self.sprite_return_if_recoiling(k) {
            return;
        }
        self.sprite_check_damage_to_and_from_link(k);
        match self.sprite_slot_view(k).ai_state() {
            CHOOSE_DIRECTION => {
                let graphics = GIBDO_GRAPHICS[self.sprite_slot_view(k).direction() as usize];
                self.sprite_slot_view_mut(k).set_graphics(graphics);
                if (self.game_state.frame.frame_counter & 7) == 0 {
                    let j = self.sprite_slot_view(k).a() as usize;
                    let delta = self
                        .sprite_slot_view(k)
                        .direction()
                        .wrapping_sub(GIBDO_DIRECTION_TARGETS[j]);
                    if delta != 0 {
                        let value = self
                            .sprite_slot_view(k)
                            .direction()
                            .wrapping_add(if sign8(delta) { 1 } else { 0xff });
                        self.sprite_slot_view_mut(k).set_direction(value);
                    } else {
                        // ROM Sprite_8B_Gibdo $1E:B9F1: `JSL GetRandomNumber : AND : ADC` consumes the RNG carry-out (the C port drops it).
                        let delay = self.get_random_number_with_carry().masked_adc(31, 48);
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.set_delay_main(delay);
                        sprite.set_ai_state(WALK);
                    }
                }
            }
            WALK => {
                let j = self.sprite_slot_view(k).direction() as usize;
                self.sprite_slot_view_mut(k)
                    .set_x_velocity(GIBDO_AXIS_VELOCITIES[j + 2] as u8);
                self.sprite_slot_view_mut(k)
                    .set_y_velocity(GIBDO_AXIS_VELOCITIES[j] as u8);
                self.sprite_move_xy(k);
                self.sprite_check_tile_collision(k);
                let mut turned = false;
                if self.sprite_slot_view(k).delay_main() == 0
                    || self.sprite_slot_view(k).wall_collision() != 0
                {
                    let face = self.sprite_direction_to_face_link(k);
                    if face != self.sprite_slot_view(k).a() {
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.set_a(face);
                        sprite.set_ai_state(CHOOSE_DIRECTION);
                        turned = true;
                    }
                }
                if !turned {
                    self.sprite_slot_view_mut(k).subtract_b(1);
                    if sign8(self.sprite_slot_view(k).b()) {
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.set_b(14);
                        sprite.increment_subtype2();
                    }
                    let idx = (((self.sprite_slot_view(k).subtype2() & 1) << 2)
                        | self.sprite_slot_view(k).a()) as usize;
                    self.sprite_slot_view_mut(k)
                        .set_graphics(GIBDO_ALT_GRAPHICS[idx]);
                }
            }
            _ => {}
        }
    }
}
