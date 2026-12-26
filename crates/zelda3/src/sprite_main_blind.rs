//! Ported Blind-boss handlers from sprite_main.c.
use super::*;

mod sprite_main_blind_shared;
use sprite_main_blind_shared::*;

impl ZeldaState {
    pub(super) fn sprite_ce_blind(&mut self, k: usize) {
        let sprite = self.sprite_slot_view(k);
        if (sprite.a() as i8).is_negative() {
            self.sprite_blind_laser(k);
        } else if sprite.a() == 2 {
            self.sprite_blind_head(k);
        } else {
            self.sprite_blind_blind_blind(k);
        }
    }

    pub(super) fn sprite_blind_laser(&mut self, k: usize) {
        // $1D:A268..A2CA: laser caller only; collision/drawing/trail
        // children retain independent ownership. Tables stay in-page.

        let j = (self.sprite_slot_view(k).head_direction() & 15) as usize;
        {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_graphics(BLIND_LASER_GRAPHICS_BY_HEAD_DIR[j]);
            sprite.set_oam_flags(BLIND_LASER_OAM_FLAGS_BY_HEAD_DIR[j] | 3);
        }
        self.sprite_prep_oam_coord(k);

        if self.sprite_return_if_inactive(k) {
            return;
        }

        if self.sprite_slot_view(k).delay_main() != 0 {
            if self.sprite_slot_view(k).delay_main() == 1 {
                self.sprite_slot_view_mut(k).clear();
            }

            return;
        }

        // ROM $1D:A28D
        self.sprite_check_damage_same_layer_long_marked(k);

        if self.sprite_slot_view(k).x_velocity() & 0x80 != 0 {  }

        if self.sprite_slot_view(k).y_velocity() & 0x80 != 0 {  }

        let x = self
            .sprite_get_x(k)
            .wrapping_add_signed(i16::from(self.sprite_slot_view(k).x_velocity() as i8));
        let y = self
            .sprite_get_y(k)
            .wrapping_add_signed(i16::from(self.sprite_slot_view(k).y_velocity() as i8));
        self.sprite_set_x(k, x);
        self.sprite_set_y(k, y);
        // ROM $1D:A2BD -> $1D:8094 -> $06:E496
        let wall = self.sprite_check_tile_collision(k);

        if wall != 0 {
            self.sprite_slot_view_mut(k).set_delay_main(12);
        }

        self.blind_laser_spawn_trail_garnish(k);

    }

    pub(super) fn sprite_prep_blind_prepare_battle(&mut self, k: usize) {
        let dung_state = self.game_state.dungeon.savegame_state.savegame_state_bits();
        if self.game_state.sprites.follower_runtime.indicator() != 6 && (dung_state & 0x2000) != 0 {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_delay_aux2(96);
            sprite.set_c(1);
            sprite.set_direction(2);
            sprite.set_head_direction(4);
            sprite.set_graphics(7);
            self.sprite_system_mut().set_blind_head_anim_counter(0);
        } else {
            self.sprite_slot_view_mut(k).clear();
        }
    }

    pub(super) fn sprite_blind_head(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).or_object_priority_bits(48);
        // ROM $1D:A120 JSL $06:DBF0
        self.sprite_draw_single_large(k);
        // OamEnt *oam = GetOamCurPtr(); oam->charnum = ...; oam->flags = ...;
        self.blind_head_apply_oam_for_blind(k);

        if self.sprite_return_if_inactive(k) {
            return;
        }
        if self.sprite_slot_view(k).f() == 14 {
            self.sprite_slot_view_mut(k).set_f(8);
        }
        if self.sprite_return_if_recoiling(k) {
            return;
        }
        let new_sub = self.sprite_slot_view(k).subtype().wrapping_sub(1);
        self.sprite_slot_view_mut(k).set_subtype(new_sub);
        if (new_sub as i8) < 0 {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_subtype(2);
            sprite.increment_head_direction_mod16();
        }
        if self.sprite_slot_view(k).delay_main() != 0 {
            return;
        }
        self.sprite_check_damage_to_and_from_link(k);
        self.sprite_slot_view_mut(k).increment_subtype2();
        let j_ret = self.blind_spit_fireball(k, 0x1f);
        if j_ret >= 0 {
            let zsub = self.sprite_slot_view_mut(k).decrement_z_subpixel();
            if (zsub as i8) < 0 {
                self.sprite_slot_view_mut(k).set_z_subpixel(4);
                let pt = self.sprite_project_speed_towards_link(k, 32);
                let j = j_ret as usize;
                let mut fireball = self.sprite_slot_view_mut(j);
                fireball.set_x_velocity(pt.x);
                fireball.set_y_velocity(pt.y);
            }
        }
        let mut j = (self.sprite_slot_view(k).g() & 1) as usize;
        if self.sprite_slot_view(k).x_velocity() != BLIND_HEAD_X_VELOCITY_LIMITS[j] as u8 {
            let delta: i8 = if j != 0 { -1 } else { 1 };
            self.sprite_slot_view_mut(k).add_x_velocity(delta as u8);
        }
        if (self.sprite_slot_view(k).x_low() & !1) == BLIND_HEAD_X_POSITION_LIMITS[j] {
            self.sprite_slot_view_mut(k).increment_g();
        }
        j = (self.sprite_slot_view(k).anim_clock() & 1) as usize;
        if self.sprite_slot_view(k).y_velocity() != BLIND_HEAD_Y_VELOCITY_LIMITS[j] as u8 {
            let delta: i8 = if j != 0 { -1 } else { 1 };
            self.sprite_slot_view_mut(k).add_y_velocity(delta as u8);
        }
        if (self.sprite_slot_view(k).y_low() & !1) == BLIND_HEAD_Y_POSITION_LIMITS[j] {
            self.sprite_slot_view_mut(k).increment_anim_clock();
        }
        if self.sprite_slot_view(k).f() == 0 {
            self.sprite_move_xy(k);
        }
    }

    pub(super) fn blind_spawn_head(&mut self, k: usize) {
        if let Some((j, info)) = self.spawn_sprite_dynamically(k, 0xce) {
            self.sprite_set_spawned_coordinates(j, &info);
            let mut sprite = self.sprite_slot_view_mut(j);
            sprite.set_flags3(0x5b);
            sprite.set_oam_flags(0x5b & 15);
            sprite.set_deflection_bits(4);
            sprite.set_a(2);
            sprite.set_flags2(1);
            sprite.set_flags4(0);
            sprite.set_flags(0);
            sprite.set_z(23);
            sprite.set_y_low(23u16.wrapping_add(info.r2_y) as u8);
            sprite.set_g(((info.r0_x >> 7) & 1) as u8);
            sprite.set_anim_clock(((info.r2_y >> 7) & 1) as u8);
            sprite.set_delay_main(48);
        }
    }

    pub(super) fn sprite_blind_blind_blind(&mut self, k: usize) {
        // sprite_obj_prio[k] |= 0x30;
        // Blind_Draw(k);
        // sprite_oam_flags[k] = 1;
        // if (Sprite_ReturnIfInactive(k)) return;
        // uint8 a = sprite_F[k]; if (a) sprite_F[k]--;
        self.sprite_slot_view_mut(k).or_object_priority_bits(0x30);
        self.blind_draw(k);
        self.sprite_slot_view_mut(k).set_oam_flags(1);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        let a = self.sprite_slot_view(k).f();
        if a != 0 {
            self.sprite_slot_view_mut(k).decrement_f();
        }

        // if (a == 11) { ... }
        if a == 11 {
            {
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_hit_timer(0);
                sprite.set_wall_collision(0);
            }
            if self.sprite_slot_view(k).delay_aux4() == 0 {
                let new_zsub = {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_health(128);
                    sprite.set_delay_aux4(48);
                    sprite.and_oam_flags(1);
                    sprite.increment_z_subpixel()
                };
                if new_zsub < 3 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_wall_collision(96);
                    sprite.set_subtype(1);
                } else {
                    self.sprite_slot_view_mut(k).set_z_subpixel(0);
                    let new_limit = self
                        .game_state
                        .sprites
                        .system
                        .limit_instance()
                        .wrapping_add(1);
                    self.sprite_system_mut().set_limit_instance(new_limit);
                    if new_limit == 3 {
                        self.sprite_kill_friends();
                        {
                            let mut sprite = self.sprite_slot_view_mut(k);
                            sprite.set_state(4);
                            sprite.set_a(0);
                            sprite.set_delay_main(255);
                            sprite.set_hit_timer(255);
                        }
                        self.follower_link_state_mut().increment_menu_block_flag();
                        self.sprite_sfx_queue_sfx3_with_pan(k, 0x22);
                        return;
                    }
                    {
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.set_y_velocity(0);
                        sprite.set_x_velocity(0);
                        sprite.set_c(6);
                        sprite.set_delay_aux2(255);
                        sprite.set_ignore_projectile(255);
                    }
                    self.blind_spawn_head(k);
                }
            }
        }

        // if (sprite_A[k]) { ... return; }
        if self.sprite_slot_view(k).a() != 0 {
            if self.sprite_slot_view(k).delay_main() == 0 {
                self.sprite_slot_view_mut(k).clear();
            }
            let idx = (self.sprite_slot_view(k).delay_main() >> 3) as usize;
            self.sprite_slot_view_mut(k)
                .set_graphics(BLIND_DEFEAT_GRAPHICS_SEQUENCE[idx.min(6)]);
            return;
        }
        // if (!(++sprite_subtype2[k] & 1)) sprite_delay_main[k]++;
        self.sprite_slot_view_mut(k).increment_subtype2();
        let new_sub2 = self.sprite_slot_view(k).subtype2();
        if (new_sub2 & 1) == 0 {
            self.sprite_slot_view_mut(k).increment_delay_main();
        }

        // if (sprite_delay_aux1[k]) { ... return; }
        if self.sprite_slot_view(k).delay_aux1() != 0 {
            self.sprite_slot_view_mut(k).set_ai_state(0);
            if self.sprite_slot_view(k).delay_aux1() == 8 {
                self.blind_spawn_laser(k);
            }
            self.blind_check_bump_damage(k);
            return;
        }
        // BLIND_HEAD_ANIM_COUNTER++;
        self.sprite_system_mut().increment_blind_head_anim_counter();
        // stunned/ai_state branch
        if self.sprite_slot_view(k).stunned() == 0 {
            if self.sprite_slot_view(k).ai_state() != 0 {
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_delay_aux1(16);
                sprite.set_stunned(128);
                sprite.set_ai_state(0);
            }
        } else {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.decrement_stunned();
            sprite.set_ai_state(0);
        }
        // sprite_x_hi[k] = HIBYTE(link_x_coord); sprite_y_hi[k] = HIBYTE(link_y_coord);
        let link_x_high = self.game_state.player.follower_link.x_high();
        let link_y_high = self.game_state.player.follower_link.y_high();
        {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_x_high(link_x_high);
            sprite.set_y_high(link_y_high);
        }

        match self.sprite_slot_view(k).c() {
            0 => {
                // blinded
                self.set_sprite_dma_head_pointer(0);
                self.set_sprite_dma_body_pointer(0xA0);
                if self.sprite_slot_view(k).delay_aux2() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.increment_c();
                    sprite.set_delay_aux2(96);
                } else if self.sprite_slot_view(k).delay_aux2() == 80 {
                    self.game_state.messaging.dialogue_message_index.set_value(0x123);
                    self.sprite_show_message_minimal_c();
                } else if self.sprite_slot_view(k).delay_aux2() == 24 {
                    self.spawn_boss_poof(k);
                }
            }
            1 => {
                // retreat to back wall
                self.blind_check_bump_damage(k);
                self.sprite_slot_view_mut(k).set_graphics(9);
                if self.sprite_slot_view(k).delay_aux2() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.increment_c();
                    sprite.set_delay_main(255);
                    sprite.set_ignore_projectile(0);
                } else if self.sprite_slot_view(k).delay_aux2() < 64 {
                    self.sprite_slot_view_mut(k).set_y_velocity((-8i8) as u8);
                    self.sprite_move_axis(k, false);
                }
                self.blind_animate(k);
                self.sprite_slot_view_mut(k).set_head_direction(4);
            }
            2 => {
                // oscillate

                self.blind_check_bump_damage(k);
                self.blind_animate(k);
                let sub2 = self.sprite_slot_view(k).subtype2();
                let below_a = self.sprite_is_below_link(k).a;
                let sprite = self.sprite_slot_view(k);
                let cond1 = (sub2 & 127) == 0 && below_a.wrapping_add(2) != sprite.direction();
                let cond2 = sprite.delay_main() == 0;
                if (cond1 || cond2) && sprite.x_low() < 0x78 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.increment_c();
                    sprite.and_y_velocity(!1);
                    sprite.and_x_velocity(!1);
                    sprite.set_delay_aux2(0x30);
                    return;
                }
                let mut j = (self.sprite_slot_view(k).b() & 1) as usize;
                let delta: i8 = if j != 0 { -1 } else { 1 };
                self.sprite_slot_view_mut(k).add_y_velocity(delta as u8);
                if self.sprite_slot_view(k).y_velocity()
                    == BLIND_OSCILLATION_Y_VELOCITY_TARGETS[j] as u8
                {
                    self.sprite_slot_view_mut(k).increment_b();
                }
                j = (self.sprite_slot_view(k).g() & 1) as usize;
                if self.sprite_slot_view(k).x_velocity()
                    != BLIND_OSCILLATION_X_VELOCITY_TARGETS[j] as u8
                {
                    let delta: i8 = if j != 0 { -1 } else { 1 };
                    self.sprite_slot_view_mut(k).add_x_velocity(delta as u8);
                }
                if (self.sprite_slot_view(k).x_low() & !1)
                    == BLIND_OSCILLATION_X_POSITION_TARGETS[j]
                {
                    self.sprite_slot_view_mut(k).increment_g();
                }
                self.sprite_move_xy(k);
                if self.sprite_slot_view(k).wall_collision() != 0 {
                    let wc = self.sprite_slot_view(k).wall_collision();
                    self.blind_fireball_flurry(k, wc);
                } else if (self.sprite_slot_view(k).subtype2() & 7) == 0 {
                    let hd = self.sprite_slot_view(k).head_direction() << 2;
                    self.sprite_spawn_probe_always(k, hd);
                }
            }
            3 => {
                // switch walls
                self.blind_check_bump_damage(k);
                if self.sprite_slot_view(k).delay_aux2() != 0 {
                    self.blind_decelerate_x(k);
                    self.sprite_move_x(k);
                    self.blind_decelerate_y(k);
                } else {
                    let j = (self.sprite_slot_view(k).direction().wrapping_sub(2)) as usize;
                    if self.sprite_slot_view(k).y_velocity()
                        != BLIND_SWITCH_WALL_Y_VELOCITY_TARGETS[j] as u8
                    {
                        let delta: i8 = if j != 0 { -2 } else { 2 };
                        self.sprite_slot_view_mut(k).add_y_velocity(delta as u8);
                    }
                    if (self.sprite_slot_view(k).y_low() & !3)
                        == BLIND_SWITCH_WALL_Y_POSITION_TARGETS[j]
                    {
                        let b = self.sprite_slot_view(k).direction().wrapping_sub(1);
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.increment_c();
                        sprite.set_b(b);
                    }
                    self.sprite_move_xy(k);
                    self.blind_decelerate_x(k);
                }
            }
            4 => {
                // whirl around
                self.blind_check_bump_damage(k);
                if (self.sprite_slot_view(k).subtype2() & 7) == 0 {
                    let j = (self.sprite_slot_view(k).direction().wrapping_sub(2)) as usize;
                    if self.sprite_slot_view(k).graphics() == BLIND_WHIRL_AROUND_GRAPHICS_TARGETS[j]
                    {
                        let g = self.sprite_slot_view(k).x_low() >> 7;
                        let direction = self.sprite_slot_view(k).direction() ^ 1;
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.set_delay_main(254);
                        sprite.set_c(2);
                        sprite.set_direction(direction);
                        sprite.set_g(g);
                    } else {
                        let delta: i8 = if j != 0 { 1 } else { -1 };
                        let graphics = self
                            .sprite_slot_view(k)
                            .graphics()
                            .wrapping_add(delta as u8);
                        self.sprite_slot_view_mut(k).set_graphics(graphics);
                    }
                }
                self.blind_decelerate_y(k);
            }
            5 => {
                // fireball reprisal
                self.blind_fireball_flurry(k, 0x65);
            }
            6 => {
                // behind the curtain
                {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_hit_timer(0);
                    sprite.set_head_direction(12);
                }
                let aux2 = self.sprite_slot_view(k).delay_aux2();
                if aux2 == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.increment_c();
                    sprite.set_delay_aux2(39);
                    self.sprite_sfx_queue_sfx1_with_pan(k, 0x13);
                } else if aux2 >= 224 {
                    self.sprite_slot_view_mut(k)
                        .set_graphics(BLIND_BEHIND_CURTAIN_GRAPHICS[((aux2 - 224) >> 3) as usize]);
                } else {
                    self.sprite_slot_view_mut(k).set_graphics(14);
                }
            }
            7 => {
                // rerobe
                if self.sprite_slot_view(k).delay_aux2() == 0 {
                    let direction = (self.sprite_slot_view(k).y_low() >> 7).wrapping_add(2);
                    let g = (self.sprite_slot_view(k).x_low() << 2)
                        | (self.sprite_slot_view(k).x_low() >> 7);
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_c(2);
                    sprite.set_delay_main(128);
                    sprite.set_direction(direction);
                    sprite.set_g(g);
                    sprite.set_x_velocity(0);
                    sprite.set_y_velocity(0);
                    sprite.set_ignore_projectile(0);
                } else {
                    let idx = (self.sprite_slot_view(k).delay_aux2() >> 3) as usize;
                    self.sprite_slot_view_mut(k)
                        .set_graphics(BLIND_REROBE_GRAPHICS[idx.min(4)]);
                }
            }
            _ => {}
        }
    }

    pub(super) fn blind_animate_robes(&mut self, k: usize) {
        // $1D:A729..A744: complete self body; no callees or legacy scalar.

        let sprite = self.sprite_slot_view(k);
        let s2 = (sprite.subtype2() >> 3) & 3;
        let d_minus_2 = (sprite.direction() as i8).wrapping_sub(2);
        let idx = (s2 as i32) + ((d_minus_2 as i32) << 2);
        self.sprite_slot_view_mut(k)
            .set_graphics(BLIND_ROBE_ANIMATION_GRAPHICS[(idx as usize) & 7]);
    }

    pub(super) fn blind_fireball_flurry(&mut self, k: usize, a: u8) {
        // $1D:A465..A49C: self prefix, falling through to the separately
        // priced A49D fireball caller. Robe animation remains a child.

        let new_e = {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.decrement_wall_collision();
            sprite.set_oam_flags((a & 7).wrapping_mul(2).wrapping_add(1));
            sprite.decrement_e()
        };
        if (new_e as i8) < 0 {
            let subtype = self.sprite_slot_view(k).subtype();
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_e(subtype);
            sprite.increment_head_direction_mod16();
        }

        let sprite = self.sprite_slot_view(k);
        if (sprite.subtype2() & 31) != 0 {  }
        else {
            if sprite.subtype() == 5 {  }
            else {
                self.sprite_slot_view_mut(k).increment_subtype();
            }
        }

        self.blind_animate_robes(k);

        let _ = self.blind_spit_fireball(k, 0xf);
    }

    pub(super) fn blind_spit_fireball(&mut self, k: usize, a: u8) -> i32 {
        // $1D:A49D..A4C5: complete caller only; spawn, sound and the
        // inline native Fireball_Configure child keep separate ownership.

        if (self.sprite_slot_view(k).subtype2() & a) != 0 {
            return -1;
        }

        let j = self.sprite_spawn_fireball(k);

        match j {
            j if j >= 0 => {
                let j = j as usize;
                self.sprite_sfx_queue_sfx3_with_pan(k, 0x19);

                let i = self.sprite_slot_view(k).head_direction() as usize;
                let mut fireball = self.sprite_slot_view_mut(j);
                fireball.set_x_velocity(BLIND_FIREBALL_X_VELOCITIES_BY_HEAD_DIR[i] as u8);
                fireball.set_y_velocity(BLIND_FIREBALL_Y_VELOCITIES_BY_HEAD_DIR[i] as u8);
                fireball.or_deflection_bits(8);
                fireball.set_bump_damage(4);

                j as i32
            }
            _ => {   -1 },
        }
    }

    pub(super) fn blind_decelerate_x(&mut self, k: usize) {
        if self.sprite_slot_view(k).x_velocity() != 0 {
            let delta: i8 = if (self.sprite_slot_view(k).x_velocity() as i8) < 0 {
                2
            } else {
                -2
            };
            self.sprite_slot_view_mut(k).add_x_velocity(delta as u8);
        }
        self.blind_animate_robes(k);
        if self.sprite_slot_view(k).wall_collision() != 0 {
            let wc = self.sprite_slot_view(k).wall_collision();
            self.blind_fireball_flurry(k, wc);
        }
    }

    pub(super) fn blind_decelerate_y(&mut self, k: usize) {
        if self.sprite_slot_view(k).y_velocity() != 0 {
            let delta: i8 = if (self.sprite_slot_view(k).y_velocity() as i8) < 0 {
                4
            } else {
                -4
            };
            self.sprite_slot_view_mut(k).add_y_velocity(delta as u8);
        }
        self.sprite_move_axis(k, false);
        if self.sprite_slot_view(k).wall_collision() != 0 {
            let wc = self.sprite_slot_view(k).wall_collision();
            self.blind_fireball_flurry(k, wc);
        }
    }

    pub(super) fn blind_check_bump_damage(&mut self, k: usize) {
        let sprite = self.sprite_slot_view(k);
        if (sprite.delay_aux4() | sprite.f()) == 0 {
            self.sprite_check_damage_to_and_from_link(k);
        }
        let link_x = self.game_state.player.follower_link.x();
        let cur_x = self.game_state.sprites.workspace.current_sprite_x();
        let link_y = self.game_state.player.follower_link.y();
        let cur_y = self.game_state.sprites.workspace.current_sprite_y();
        let dx = link_x.wrapping_sub(cur_x).wrapping_add(14);
        let dy = link_y.wrapping_sub(cur_y);
        let blink_or_disable = self.game_state.player.follower_link.blink_countdown()
            | self
                .game_state
                .player
                .follower_link
                .sprite_damage_disable_timer();
        if dx < 28 && dy < 28 && blink_or_disable == 0 {
            self.follower_link_state_mut().set_given_damage(8);
            self.follower_link_state_mut().set_auxiliary_state(1);
            self.follower_link_state_mut().set_incapacitated_timer(16);
            self.follower_link_state_mut().xor_actual_velocity_xy(255);
        }
    }

    pub(super) fn blind_animate(&mut self, k: usize) {
        if self.sprite_slot_view(k).wall_collision() == 0 {
            let lx = self.game_state.player.follower_link.x() as u8;
            let t1_raw = BLIND_HEAD_FRAME_BY_DISTANCE[(lx >> 5) as usize] as i32;
            let direction = self.sprite_slot_view(k).direction();
            let t1 = if direction == 3 { -t1_raw } else { t1_raw };
            let t0 = (direction as i32 - 2) * 8;
            let b = self.game_state.sprites.system.blind_head_anim_counter() as i32;
            let idx = ((b >> 3) & 7) + ((b >> 2) & 1) + t0;
            // C reads kBlind_HeadDir[idx]; idx can be 0..16 (17 entries).
            let head_dir = BLIND_HEAD_DIRECTION_BASES[(idx as usize) & 0xff] as i32;
            self.sprite_slot_view_mut(k)
                .set_head_direction(((head_dir + t1) & 15) as u8);
        }
        self.blind_animate_robes(k);
    }

    pub(super) fn blind_spawn_laser(&mut self, k: usize) {
        if let Some((j, info)) = self.spawn_sprite_dynamically(k, 0xce) {
            let sfx = self.sprite_calculate_sfx_pan(k) | 0x26;
            self.set_sound_effect_2(sfx);
            self.sprite_set_spawned_coordinates(j, &info);
            let i = self.sprite_slot_view(k).head_direction();
            let i_idx = i as usize;
            let mut laser = self.sprite_slot_view_mut(j);
            laser.set_x_low(info.r0_x.wrapping_add(4) as u8);
            laser.set_head_direction(i);
            laser.set_x_velocity(BLIND_LASER_X_VELOCITIES_BY_HEAD_DIR[i_idx] as u8);
            laser.set_y_velocity(BLIND_LASER_Y_VELOCITIES_BY_HEAD_DIR[i_idx] as u8);
            laser.set_a(128);
            laser.set_ignore_projectile(128);
            laser.set_flags2(0x40);
            laser.set_flags4(0x14);
        }
    }

    pub(super) fn blind_draw(&mut self, k: usize) {
        if self.sprite_slot_view(k).graphics() >= 15 {
            let j = (self.sprite_slot_view(k).graphics() - 15) as usize;
            let start = BLIND_POOF_DRAW_FRAME_STARTS[j] as usize;
            let count =
                (BLIND_POOF_DRAW_FRAME_STARTS[j + 1] - BLIND_POOF_DRAW_FRAME_STARTS[j]) as usize;
            self.sprite_draw_multiple(k, &BLIND_POOF_DRAW_FRAMES[start..start + count]);
            return;
        }
        let gfx = self.sprite_slot_view(k).graphics() as usize;
        self.sprite_draw_multiple(k, &BLIND_DRAW_FRAMES[gfx * 7..gfx * 7 + 7]);

        if self.sprite_slot_view(k).wall_collision() == 0 {
            if self.sprite_slot_view(k).c() == 6 {
                // oam[6].y = 0xf0;
                self.blind_draw_patch_oam_y_for_blind(k, 6, 0xf0);
                return;
            }
            if self.sprite_slot_view(k).c() == 4 {
                return;
            }
        }
        if self.sprite_slot_view(k).graphics() >= 10 {
            return;
        }

        let oam_off =
            BLIND_HEAD_OAM_OFFSETS_BY_GRAPHICS[self.sprite_slot_view(k).graphics() as usize];
        let j = self.sprite_slot_view(k).head_direction() as usize;
        self.blind_draw_patch_oam_head_for_blind(
            k,
            oam_off,
            BLIND_HEAD_DRAW_CHARS[j & 15],
            BLIND_HEAD_DRAW_FLAGS[j & 15],
        );
    }

    // -----------------------------------------------------------------
    // Local helper adapters (named with `_for_blind` suffix to avoid colliding
    // with canonical Sprite_* helpers). Prefer the canonical helper whenever it
    // is available, keeping only the draw/presentation shims local.
    // -----------------------------------------------------------------

    fn blind_head_apply_oam_for_blind(&mut self, k: usize) {
        let oam = self.game_state.oam.current_pointer_usize();
        let j = (self.sprite_slot_view(k).head_direction() & 15) as usize;
        self.oam_state_mut()
            .set_entry_char(oam, BLIND_HEAD_DRAW_CHARS[j]);
        self.oam_state_mut()
            .merge_entry_flags(oam, 0x3f, BLIND_HEAD_DRAW_FLAGS[j]);
    }

    fn blind_draw_patch_oam_y_for_blind(&mut self, _k: usize, oam_idx: usize, y: u8) {
        let oam = self.game_state.oam.current_pointer_usize() + oam_idx * 4;
        self.oam_state_mut().set_entry_y(oam, y);
    }

    fn blind_draw_patch_oam_head_for_blind(
        &mut self,
        _k: usize,
        oam_idx: u8,
        charnum: u8,
        flags: u8,
    ) {
        let oam = self.game_state.oam.current_pointer_usize() + oam_idx as usize * 4;
        self.oam_state_mut().set_entry_char(oam, charnum);
        self.oam_state_mut().merge_entry_flags(oam, 0x3f, flags);
    }
}

#[cfg(test)]
#[path = "sprite_main_blind_tests.rs"]
mod tests;
