//! Flopping Fish, Hover, Chain Chomp, Boulders, and Babasu.

use super::*;

impl ZeldaState {
    pub(in crate::zelda_rtl) fn sprite_d2_flopping_fish(&mut self, k: usize) {
        const CHECK_WATER: u8 = 0;
        const FLOP: u8 = 1;
        const START_JUMP: u8 = 2;
        const JUMP: u8 = 3;
        const THROWN: u8 = 4;

        if self.game_state.sprites.system.chr_halfslot_state() < 3 {
            self.fish_draw(k);
        }
        if self.sprite_slot_view(k).state() == 10 {
            self.sprite_slot_view_mut(k).set_ai_state(THROWN);
            let graphics = ((self.game_state.frame.frame_counter >> 4) & 1) + 3;
            self.sprite_slot_view_mut(k).set_graphics(graphics);
        }
        if self.sprite_return_if_inactive(k) {
            return;
        }

        match self.sprite_slot_view(k).ai_state() {
            CHECK_WATER => {
                self.sprite_check_tile_collision(k);
                if self.game_state.sprites.workspace.tile() == NativeTile::DEEP_WATER {
                    self.sprite_slot_view_mut(k).set_state(0);
                } else {
                    self.sprite_slot_view_mut(k).set_ai_state(FLOP);
                }
            }
            FLOP => {
                self.sprite_check_if_lifted_permissive(k);
                self.sprite_bounce_from_tile_collision(k);
                self.sprite_move_xyz(k);
                self.sprite_slot_view_mut(k).subtract_z_velocity(2);
                if sign8(self.sprite_slot_view(k).z()) {
                    self.sprite_slot_view_mut(k).set_z(0);
                    if self.game_state.sprites.workspace.tile() == NativeTile::SHALLOW_WATER {
                        self.sprite_spawn_small_splash(k);
                    } else if self.game_state.sprites.workspace.tile() == NativeTile::DEEP_WATER {
                        self.sprite_slot_view_mut(k).set_state(0);
                        self.sprite_spawn_small_splash(k);
                    }
                    // ROM Sprite_D2_FloppingFish $1D:835F: `JSL GetRandomNumber : AND : ADC` consumes the RNG carry-out (the C port drops it).
                    let z_velocity = self.get_random_number_with_carry().masked_adc(15, 16);
                    self.sprite_slot_view_mut(k).set_z_velocity(z_velocity);
                    let j = usize::from(self.get_random_number() & 7);
                    self.sprite_slot_view_mut(k)
                        .set_x_velocity(FLOPPING_FISH_X_VELOCITIES[j] as u8);
                    self.sprite_slot_view_mut(k)
                        .set_y_velocity(FLOPPING_FISH_Y_VELOCITIES[j] as u8);
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.increment_direction();
                    sprite.set_subtype2(3);
                }
                self.sprite_slot_view_mut(k).increment_subtype2();
                if (self.sprite_slot_view(k).subtype2() & 7) == 0 {
                    let j = usize::from(self.sprite_slot_view(k).direction() & 1);
                    if self.sprite_slot_view(k).a() != FLOPPING_FISH_A_TARGET_BY_DIRECTION[j] {
                        let value = self.sprite_slot_view(k).a().wrapping_add(if j != 0 {
                            0xff
                        } else {
                            1
                        });
                        self.sprite_slot_view_mut(k).set_a(value);
                    }
                }
                let a = usize::from(self.sprite_slot_view(k).a());
                let value = FLOPPING_FISH_AIR_GRAPHICS[a]
                    + ((self.game_state.frame.frame_counter >> 3) & 1);
                self.sprite_slot_view_mut(k).set_graphics(value);
            }
            START_JUMP => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_ai_state(JUMP);
                    sprite.set_z_velocity(48);
                    self.sprite_spawn_small_splash(k);
                }
            }
            JUMP => {
                self.sprite_move_z(k);
                self.sprite_slot_view_mut(k).subtract_z_velocity(2);
                if self.sprite_slot_view(k).z_velocity() == 0 && self.sprite_slot_view(k).a() != 0 {
                    self.game_state.messaging.dialogue_message_index.set_value(0x176);
                    self.sprite_show_message_minimal_c();
                }
                if sign8(self.sprite_slot_view(k).z()) {
                    self.sprite_slot_view_mut(k).set_z(0);
                    self.sprite_spawn_small_splash(k);
                    if self.sprite_slot_view(k).a() != 0 {
                        let mut info = SpriteSpawnInfo::default();
                        let j = self.sprite_spawn_dynamically(k, 0xdb, &mut info);
                        if j >= 0 {
                            let j = j as usize;
                            self.sprite_set_spawned_coordinates(j, &info);
                            self.sprite_set_x(j, info.r0_x.wrapping_add(4));
                            let mut slot = self.sprite_slot_view_mut(j);
                            slot.set_stunned(255);
                            slot.set_z_velocity(48);
                            slot.set_delay_aux3(48);
                            self.sprite_apply_speed_towards_link(j, 16);
                        }
                    }
                    self.sprite_slot_view_mut(k).set_state(0);
                }
                self.sprite_slot_view_mut(k).increment_subtype2();
                let idx = usize::from(self.sprite_slot_view(k).subtype2() >> 2);
                self.sprite_slot_view_mut(k)
                    .set_graphics(FLOPPING_FISH_GROUND_GRAPHICS[idx]);
            }
            THROWN => {
                if self.sprite_slot_view(k).z() == 0 {
                    self.sprite_slot_view_mut(k).set_ai_state(FLOP);
                }
                self.sprite_move_xy(k);
                self.thrown_sprite_tile_and_sprite_interaction(k);
            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn sprite_81_hover(&mut self, k: usize) {
        const IDLE: u8 = 0;
        const MOVE: u8 = 1;

        // $1E:CC02..CC3F caller/guards and local dispatch only. Selected
        // CC47/CC89 handlers, FE78/FE9B and other child bodies stay separate.

        self.sprite_slot_view_mut(k).or_object_priority(48);
        // ROM $1E:CC0A JSL $06:DBF0
        self.sprite_draw_single_large(k);

        if self.sprite_return_if_inactive(k) {
            return;
        }

        if self.sprite_slot_view(k).f() != 0 {
            self.sprite_slot_view_mut(k).set_ai_state(IDLE);
        }

        if self.sprite_return_if_recoiling(k) {
            return;
        }

        self.sprite_check_damage_to_and_from_link(k);

        if self.sprite_slot_view(k).wall_collision() == 0 {
            // ROM $1E:CC24
            self.sprite_move_xy(k);
        }

        // ROM $1E:CC27 -> $1E:8B2E -> $06:E496
        self.sprite_check_tile_collision(k);

        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.increment_subtype2();
        sprite.set_graphics((sprite.view().subtype2() >> 3) & 2);

        {
           }

        match self.sprite_slot_view(k).ai_state() {
            IDLE => self.hover_idle(k),
            MOVE => self.hover_move(k),
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn hover_idle(&mut self, k: usize) {
        if self.sprite_slot_view(k).delay_main() == 0 {
            self.sprite_slot_view_mut(k).set_ai_state(1);
            let right = self.sprite_is_right_of_link(k).a;

            let below = self.sprite_is_below_link(k).a;

            let j = right + below * 2;
            self.sprite_slot_view_mut(k).set_direction(j);
            let flags = (self.sprite_slot_view(k).oam_flags() & !0x40) | HOVER_OAM_FLAGS[usize::from(j)];
            self.sprite_slot_view_mut(k).set_oam_flags(flags);
            let random = self.get_random_number_with_carry();

            self.sprite_slot_view_mut(k).set_delay_main(random.masked_adc(15, 12));
            self.sprite_zero_velocity_xy(k);
        }

    }

    pub(in crate::zelda_rtl) fn hover_move(&mut self, k: usize) {
        let j = usize::from(self.sprite_slot_view(k).direction());
        if self.sprite_slot_view(k).delay_main() != 0 {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.add_x_velocity(HOVER_PRIMARY_X_ACCELERATIONS[j] as u8);
            sprite.add_y_velocity(HOVER_PRIMARY_Y_ACCELERATIONS[j] as u8);
            sprite.set_graphics((sprite.view().subtype2() >> 3) & 1);
        } else {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.add_x_velocity(HOVER_SECONDARY_X_ACCELERATIONS[j] as u8);
            sprite.add_y_velocity(HOVER_SECONDARY_Y_ACCELERATIONS[j] as u8);
            if self.sprite_slot_view(k).y_velocity() == 0 {
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_ai_state(0);
                sprite.set_delay_main(64);
            }

        }
    }

    pub(in crate::zelda_rtl) fn sprite_ca_chain_chomp(&mut self, k: usize) {
        const CHOOSE_MOVE: u8 = 0;
        const HOP: u8 = 1;
        const LUNGE: u8 = 2;
        const RETURN: u8 = 3;

        self.chain_chomp_draw(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        self.sprite_check_damage_to_and_from_link(k);
        self.chain_chomp_handle_leash(k);
        if (((k as u8) ^ self.game_state.frame.frame_counter) & 3) == 0
            && (self.sprite_slot_view(k).x_velocity() | self.sprite_slot_view(k).y_velocity()) != 0
        {
            let value = ZeldaState::sprite_convert_velocity_to_angle(
                self.sprite_slot_view(k).x_velocity(),
                self.sprite_slot_view(k).y_velocity(),
                false,
            ) & 0x0f;
            self.sprite_slot_view_mut(k).set_direction(value);
        }
        self.sprite_move_xyz(k);
        self.sprite_slot_view_mut(k).subtract_z_velocity(2);
        if sign8(self.sprite_slot_view(k).z()) {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_z(0);
            sprite.set_z_velocity(0);
        }
        let cur_x = self.sprite_get_x(k);
        let cur_y = self.sprite_get_y(k);
        self.sprite_workspace_mut().set_current_sprite_x(cur_x);
        self.sprite_workspace_mut().set_current_sprite_y(cur_y);
        let x = u16::from(self.sprite_slot_view(k).a())
            | (u16::from(self.sprite_slot_view(k).b()) << 8);
        let y = u16::from(self.sprite_slot_view(k).c())
            | (u16::from(self.sprite_slot_view(k).g()) << 8);
        self.sprite_slot_view_mut(k).set_anim_clock(u8::from(
            cur_x.wrapping_sub(x).wrapping_add(48) < 96
                && cur_y.wrapping_sub(y).wrapping_add(48) < 96,
        ));

        match self.sprite_slot_view(k).ai_state() {
            CHOOSE_MOVE => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.sprite_slot_view_mut(k).increment_subtype2();
                    if self.sprite_slot_view(k).subtype2() == 4 {
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.set_subtype2(0);
                        sprite.set_ai_state(LUNGE);
                        let j = usize::from(self.get_random_number() & 15);
                        self.sprite_slot_view_mut(k)
                            .set_x_velocity((CHAIN_CHOMP_X_VELOCITIES[j] << 2) as u8);
                        self.sprite_slot_view_mut(k)
                            .set_y_velocity((CHAIN_CHOMP_Y_VELOCITIES[j] << 2) as u8);
                        self.get_random_number();
                        self.sprite_apply_speed_towards_link(k, 64);
                        self.sprite_sfx_queue_sfx3_with_pan(k, 0x4);
                    } else {
                        // ROM Sprite_CA_ChainChomp $1D:BF6F: `JSL GetRandomNumber : AND : ADC` consumes the RNG carry-out (the C port drops it).
                        let delay = self.get_random_number_with_carry().masked_adc(31, 16);
                        self.sprite_slot_view_mut(k).set_delay_main(delay);
                        let j = usize::from(self.get_random_number() & 15);
                        self.sprite_slot_view_mut(k)
                            .set_x_velocity(CHAIN_CHOMP_X_VELOCITIES[j] as u8);
                        self.sprite_slot_view_mut(k)
                            .set_y_velocity(CHAIN_CHOMP_Y_VELOCITIES[j] as u8);
                        self.sprite_slot_view_mut(k).set_ai_state(HOP);
                    }
                } else {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_x_velocity(0);
                    sprite.set_y_velocity(0);
                }
            }
            HOP => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_delay_main(32);
                    sprite.set_ai_state(CHOOSE_MOVE);
                }
                if (self.sprite_slot_view(k).delay_main() & 15) == 0 {
                    self.chain_chomp_move_chain(k);
                }
                if self.sprite_slot_view(k).z() == 0 {
                    self.sprite_slot_view_mut(k).set_z_velocity(16);
                }
                if self.sprite_slot_view(k).anim_clock() == 0 {
                    let x = u16::from(self.sprite_slot_view(k).a())
                        | (u16::from(self.sprite_slot_view(k).b()) << 8);
                    let y = u16::from(self.sprite_slot_view(k).c())
                        | (u16::from(self.sprite_slot_view(k).g()) << 8);
                    let pt = self.sprite_project_speed_towards_location(k, x, y, 16);
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_x_velocity(pt.x);
                    sprite.set_y_velocity(pt.y);
                    self.sprite_move_xy(k);
                    self.sprite_slot_view_mut(k).set_delay_main(12);
                }
            }
            LUNGE => {
                if self.sprite_slot_view(k).anim_clock() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.negate_x_velocity();
                    sprite.negate_y_velocity();
                    self.sprite_move_xy(k);
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_x_velocity(0);
                    sprite.set_y_velocity(0);
                    sprite.set_ai_state(RETURN);
                    sprite.set_delay_aux1(48);
                }
                self.chain_chomp_move_chain(k);
                self.chain_chomp_move_chain(k);
            }
            RETURN => {
                if self.sprite_slot_view(k).delay_aux1() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_ai_state(CHOOSE_MOVE);
                    sprite.set_delay_main(48);
                }
                self.chain_chomp_move_chain(k);
                self.chain_chomp_move_chain(k);
            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn sprite_c7_pokey(&mut self, k: usize) {
        const WAIT: u8 = 0;
        const HOP: u8 = 1;

        if self.sprite_slot_view(k).c() != 0 {
            // ROM $1D:C654 JSL $06:DBF0
            self.sprite_draw_single_large(k);
            if self.sprite_return_if_inactive(k) {
                return;
            }
            // $1D:C65B enters $1D:C211; complete two-call body.
            self.sprite_check_damage_to_and_from_link(k);
            self.sprite_move_xyz(k);
            self.sprite_slot_view_mut(k).subtract_z_velocity(2);
            if sign8(self.sprite_slot_view(k).z()) {
                let mut actor = self.sprite_slot_view_mut(k);
                actor.set_z_velocity(16);
                actor.set_z(0);
            }
            if self.sprite_bounce_from_tile_collision(k) != 0 {
                self.sprite_sfx_queue_sfx2_with_pan(k, 0x21);
            }
            if self.sprite_slot_view(k).g() >= 3 {
                let mut actor = self.sprite_slot_view_mut(k);
                actor.set_state(6);
                actor.set_delay_main(10);
                actor.set_flags5(0);
                self.sprite_sfx_queue_sfx2_with_pan(k, 0x1e);
            }
            return;
        }

        self.hokbok_draw(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        if self.sprite_slot_view(k).a() != 0 && self.sprite_slot_view(k).f() == 15 {
            self.sprite_slot_view_mut(k).set_f(6);
            let value = self
                .sprite_slot_view(k)
                .z()
                .wrapping_add(self.sprite_slot_view(k).b());
            let mut actor = self.sprite_slot_view_mut(k);
            actor.set_z(value);
            actor.subtract_a(1);
            if self.sprite_slot_view(k).a() == 0 {
                self.sprite_slot_view_mut(k).set_health(17);
            }
            let value = if sign8(self.sprite_slot_view(k).x_velocity()) {
                self.sprite_slot_view(k).x_velocity().wrapping_sub(4)
            } else {
                self.sprite_slot_view(k).x_velocity().wrapping_add(4)
            };
            self.sprite_slot_view_mut(k).set_x_velocity(value);
            let value = if sign8(self.sprite_slot_view(k).y_velocity()) {
                self.sprite_slot_view(k).y_velocity().wrapping_sub(4)
            } else {
                self.sprite_slot_view(k).y_velocity().wrapping_add(4)
            };
            self.sprite_slot_view_mut(k).set_y_velocity(value);

            let mut info = crate::zelda_rtl::sprite::SpriteSpawnInfo::default();
            let j = self.sprite_spawn_dynamically(k, 0xc7, &mut info);
            if j >= 0 {
                let j = j as usize;
                self.sprite_set_spawned_coordinates(j, &info);
                let mut slot = self.sprite_slot_view_mut(j);
                slot.set_c(1);
                slot.set_health(1);
                let x_velocity = self.sprite_slot_view(k).x_recoil();
                self.sprite_slot_view_mut(j).set_x_velocity(x_velocity);
                let y_velocity = self.sprite_slot_view(k).y_recoil();
                let mut slot = self.sprite_slot_view_mut(j);
                slot.set_y_velocity(y_velocity);
                slot.set_deflection_bits(64);
            }
        }
        if self.sprite_return_if_recoiling(k) {
            return;
        }
        // $1D:C70B enters $1D:C211; complete two-call body.
        self.sprite_check_damage_to_and_from_link(k);
        match self.sprite_slot_view(k).ai_state() {
            WAIT => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut actor = self.sprite_slot_view_mut(k);
                    actor.set_ai_state(HOP);
                    actor.set_z_velocity(16);
                } else {
                    let value = HOKBOK_SEGMENT_STATES
                        [usize::from(self.sprite_slot_view(k).delay_main() >> 1)];
                    self.sprite_slot_view_mut(k).set_b(value);
                }
            }
            HOP => {
                self.sprite_move_xyz(k);
                self.sprite_slot_view_mut(k).subtract_z_velocity(2);
                if sign8(self.sprite_slot_view(k).z()) {
                    let mut actor = self.sprite_slot_view_mut(k);
                    actor.set_z(0);
                    actor.set_ai_state(WAIT);
                    actor.set_delay_main(15);
                }
                self.sprite_bounce_from_tile_collision(k);
            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn sprite_c2_boulder(&mut self, k: usize) {
        if self.game_state.world.location.is_outdoors() {
            self.boulder_outdoors_main(k);
            return;
        }

        if self.game_state.sprites.system.chr_halfslot_state() < 3 {
            // ROM $1D:CFD6
            self.sprite_draw_single_small(k);
        }

        if self.sprite_return_if_inactive(k) {
            return;
        }

        let oam_flags = (self.game_state.frame.frame_counter << 2) & 0xc0;
        self.sprite_slot_view_mut(k).set_oam_flags(oam_flags);
        self.sprite_move_xyz(k);
        self.boulder_indoors_after_movement(k);
    }

    pub(super) fn boulder_indoors_after_movement(&mut self, k: usize) {
        if (((k as u8) ^ self.game_state.frame.frame_counter) & 3) != 0 {
            return;
        }
        let cur_x = self.game_state.sprites.workspace.current_sprite_x();
        let cur_y = self.game_state.sprites.workspace.current_sprite_y();
        let link_x = self.game_state.player.follower_link.x();
        let link_y = self.game_state.player.follower_link.y();
        let in_x = cur_x.wrapping_sub(link_x).wrapping_add(4) < 16;
        let in_y = cur_y.wrapping_sub(link_y).wrapping_sub(4) < 12;
        if in_x && in_y {
            self.sprite_attempt_damage_to_link_plus_recoil(k);
        }
        let collision = self.sprite_check_tile_collision(k);
        if collision != 0 {
            self.sprite_slot_view_mut(k).set_state(0);
        }
    }

    pub(in crate::zelda_rtl) fn boulder_outdoors_main(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).set_object_priority(0x30);
        self.boulder_draw(k);

        if self.sprite_return_if_inactive(k) {
            return;
        }

        let value = self
            .sprite_slot_view(k)
            .subtype2()
            .wrapping_sub(self.sprite_slot_view(k).direction());
        self.sprite_slot_view_mut(k).set_subtype2(value);
        self.sprite_check_damage_to_and_from_link(k);

        self.sprite_move_xyz(k);

        self.sprite_slot_view_mut(k).subtract_z_velocity(2);
        if sign8(self.sprite_slot_view(k).z()) {
            self.sprite_slot_view_mut(k).set_z(0);
            // ROM $1D:D053 -> $1D:8094 -> $06:E496
            let mut j = usize::from(self.sprite_check_tile_collision(k) != 0);

            self.sprite_slot_view_mut(k)
                .set_z_velocity(BOULDER_Z_VELOCITIES[j] as u8);
            self.sprite_slot_view_mut(k)
                .set_y_velocity(BOULDER_Y_VELOCITIES[j] as u8);
            let random = self.get_random_number() & 1;

            j += usize::from(random) * 2;

            self.sprite_slot_view_mut(k)
                .set_x_velocity(BOULDER_X_VELOCITIES[j] as u8);
            self.sprite_slot_view_mut(k)
                .set_direction(((j & 2) as u8).wrapping_sub(1));
            self.sprite_sfx_queue_sfx2_with_pan(k, 0xb);
        }

    }

    pub(in crate::zelda_rtl) fn sprite_9_c_zoro(&mut self, k: usize) {
        if self.sprite_slot_view(k).e() != 0 {
            self.zoro(k);
        } else {
            self.babasu(k);
        }
    }

    pub(in crate::zelda_rtl) fn babasu(&mut self, k: usize) {
        const HIDDEN: u8 = 0;
        const WAIT_TO_MOVE: u8 = 1;
        const START_MOVING: u8 = 2;
        const MOVE: u8 = 3;

        self.babusu_draw(k);

        if self.sprite_return_if_inactive(k) {
            return;
        }

        match self.sprite_slot_view(k).ai_state() {
            HIDDEN => {
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.increment_ai_state();
                sprite.set_delay_main(128);
                sprite.set_graphics(255);
            }
            WAIT_TO_MOVE => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.increment_ai_state();
                    sprite.set_delay_main(55);
                }

            }
            START_MOVING => {
                let j = self.sprite_slot_view(k).delay_main();
                let i = usize::from(self.sprite_slot_view(k).direction());
                if j == 0 {
                    self.sprite_slot_view_mut(k).set_ai_state(MOVE);
                    self.sprite_slot_view_mut(k)
                        .set_x_velocity(BABUSU_AXIS_VELOCITIES[i] as u8);
                    self.sprite_slot_view_mut(k)
                        .set_y_velocity(BABUSU_AXIS_VELOCITIES[i + 2] as u8);
                    self.sprite_slot_view_mut(k).set_delay_main(32);
                }

                if j >= 32 {
                    self.sprite_slot_view_mut(k).set_graphics(
                        BABUSU_GRAPHICS[usize::from((j - 32) >> 2)] + BABUSU_DIRECTION_GRAPHICS[i],
                    );
                } else {
                    self.sprite_slot_view_mut(k).set_graphics(0xff);
                }
            }
            MOVE => {
                self.sprite_check_damage_to_and_from_link(k);

                self.sprite_move_xy(k);

                let value = ((self.game_state.frame.frame_counter >> 1) & 1)
                    + BABUSU_SCURRY_GRAPHICS[usize::from(self.sprite_slot_view(k).direction())];
                self.sprite_slot_view_mut(k).set_graphics(value);
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let hit = self.sprite_check_tile_collision(k);

                    if hit != 0 {
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.xor_direction(1);
                        sprite.set_ai_state(HIDDEN);
                    }
                }

            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn sprite_draw_large_water_turbulence(&mut self, k: usize) {
        let bak = self.sprite_slot_view(k).oam_flags();
        let value = if ((self.sprite_slot_view(k).subtype2() >> 1) & 1) != 0 {
            0x44
        } else {
            4
        };
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.set_oam_flags(value);
        sprite.and_object_priority(!0x0f);
        self.oam_allocate_from_region_c(self.sprite_slot_view(k).object_priority());
        self.sprite_draw_multiple(k, LargeWaterTurbulencePose::Splash.frame());
        self.sprite_slot_view_mut(k).set_oam_flags(bak);
    }
}
