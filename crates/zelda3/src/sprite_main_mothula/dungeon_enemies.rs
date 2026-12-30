//! Stalfos, Zazak, Eyegore, Green Zirro, Medusa, Gibo, and Tektite.

use crate::zelda_rtl::sprite_main_draw::{EyegorePose, TektitePose};
use super::*;

impl ZeldaState {
    pub(in crate::zelda_rtl) fn sprite_a7_stalfos(&mut self, k: usize) {
        if self.sprite_slot_view(k).a() != 0 {
            self.sprite_stalfos_bone(k);
            return;
        }
        if self.sprite_slot_view(k).e() == 0 {
            self.stalfos_skellington(k);
            return;
        }
        if self.sprite_slot_view(k).delay_main() == 0 {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_x_velocity(1);
            sprite.set_y_velocity(1);
            // ROM $1E:8FF3 -> $1E:8B2E, $1E:9086 -> $1E:8B2E, $1E:9160 -> $1E:8B2E, $1E:91B8 -> $1E:8B2E, $1E:921B -> $1E:8B2E -> $06:E496
            if self.sprite_check_tile_collision(k) != 0 {
                self.sprite_slot_view_mut(k).set_state(0);
                return;
            }
            self.sprite_slot_view_mut(k).set_e(0);
            self.sprite_sfx_queue_sfx2_with_pan(k, 0x15);
            self.sprite_spawn_poof_garnish(k);
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_delay_aux2(8);
            sprite.set_delay_main(64);
            sprite.set_y_velocity(0);
            sprite.set_x_velocity(0);
        }
        self.sprite_prep_oam_coord(k);
    }

    pub(in crate::zelda_rtl) fn stalfos_skellington(&mut self, k: usize) {
        if self.sprite_slot_view(k).state() == 9
            && self
                .game_state
                .player
                .follower_link
                .x()
                .wrapping_sub(self.game_state.sprites.workspace.current_sprite_x())
                .wrapping_add(40)
                < 80
            && self
                .game_state
                .player
                .follower_link
                .y()
                .wrapping_sub(self.game_state.sprites.workspace.current_sprite_y())
                .wrapping_add(48)
                < 80
            && !self
                .game_state
                .player
                .follower_link
                .has_disabled_oam_offsets()
            && (self.sprite_slot_view(k).z() | self.sprite_slot_view(k).pause()) == 0
            && self.sprite_slot_view(k).floor()
                == self.game_state.player.follower_link.lower_level_state()
        {
            let dir = self.sprite_direction_to_face_link(k);
            let mut should_jump = false;
            let mut may_check_dir = true;
            if !self.game_state.player.follower_link.is_running() {
                if self.game_state.player.follower_link.button_b_frames() >= 0x90 {
                    should_jump = true;
                } else if !sign8(
                    self.game_state
                        .player
                        .follower_link
                        .button_b_frames()
                        .wrapping_sub(9),
                ) {
                    may_check_dir = false;
                }
            }
            let facing = self.game_state.player.follower_link.facing_index() & 3;
            if may_check_dir && (should_jump || dir != STALFOS_CHECK_DIRECTIONS[facing]) {
                self.sprite_slot_view_mut(k).set_direction(dir);
                let pt = self.sprite_project_speed_towards_link(k, 32);
                self.sprite_slot_view_mut(k)
                    .set_x_velocity(pt.x.wrapping_neg());
                self.sprite_slot_view_mut(k)
                    .set_y_velocity(pt.y.wrapping_neg());
                self.sprite_slot_view_mut(k).set_z_velocity(32);
                self.sprite_sfx_queue_sfx3_with_pan(k, 0x13);
                self.sprite_slot_view_mut(k).add_z(1);
            }
        }

        if self.sprite_slot_view(k).z() == 0 {
            self.sprite_zazak_main(k);
            return;
        }
        let value =
            STALFOS_DIRECTION_ANIMATION_STATES[usize::from(self.sprite_slot_view(k).direction())];
        self.sprite_slot_view_mut(k).set_graphics(value);
        self.stalfos_draw(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        if self.sprite_slot_view(k).f() != 0 {
            self.sprite_slot_view_mut(k).set_z_velocity(0);
        }
        if self.sprite_return_if_recoiling(k) {
            return;
        }
        self.sprite_check_damage_to_and_from_link(k);
        // ROM $1E:9160 -> $1E:8B2E, $1E:91B8 -> $1E:8B2E, $1E:921B -> $1E:8B2E -> $06:E496
        let t = self.sprite_check_tile_collision(k);
        if (t & 3) != 0 {
            self.sprite_slot_view_mut(k).set_x_velocity(0);
        }
        if (t & 12) != 0 {
            self.sprite_slot_view_mut(k).set_y_velocity(0);
        }
        self.sprite_move_xyz(k);
        self.sprite_slot_view_mut(k).subtract_z_velocity(2);
        if sign8(self.sprite_slot_view(k).z().wrapping_sub(1)) {
            self.sprite_slot_view_mut(k).set_z(0);
            self.sprite_zero_velocity_xy(k);
            self.sprite_sfx_queue_sfx2_with_pan(k, 0x21);
            if self.sprite_slot_view(k).subtype() != 0 {
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_delay_aux3(16);
                sprite.set_subtype2(0);
            }
        }
    }

    pub(in crate::zelda_rtl) fn sprite_zazak_main(&mut self, k: usize) {
        if !self.sprite_zazak_before_graphics_boundary_body(k, true) {
            return;
        }
        self.sprite_zazak_after_graphics_boundary_body(k, true);
    }

    pub(super) fn sprite_zazak_before_graphics_boundary_body(&mut self, k: usize, _marked: bool) -> bool {
        if self.sprite_slot_view(k).b() != 0 {
            self.fire_phlegm_draw(k);

            if self.sprite_return_if_inactive(k) {
                return false;
            }

            let graphics = (self.game_state.frame.frame_counter >> 1) & 1;
            self.sprite_slot_view_mut(k).set_graphics(graphics);
            self.sprite_check_damage_to_link(k);

            self.sprite_move_xy(k);

            let wall = self.sprite_check_tile_collision(k);

            if wall != 0 {
                self.sprite_slot_view_mut(k).set_state(0);
                self.sprite_place_rupulse_spark_2(k);
            }

            return false;
        }

        let t = self.sprite_slot_view(k).delay_aux3();
        if t != 0 {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_ai_state(0);
            sprite.set_delay_main(32);
            self.sprite_zero_velocity_xy(k);

            let face = self.sprite_direction_to_face_link(k);

            self.sprite_slot_view_mut(k).set_head_direction(face);
        }

        if t == 1 {
            self.stalfos_throw_bone(k);

            self.sprite_slot_view_mut(k).set_subtype2(1);
        }

        let value = STALFOS_PRIMARY_ANIMATION_STATES[usize::from(
            (self.sprite_slot_view(k).subtype2() & 1) * 4 + self.sprite_slot_view(k).direction(),
        )];
        self.sprite_slot_view_mut(k).set_graphics(value);
        true
    }

    pub(super) fn sprite_zazak_after_graphics_boundary_body(&mut self, k: usize, _marked: bool) {
        const CHOOSE_DIRECTION: u8 = 0;
        const MOVE: u8 = 1;
        const SPIT_FIRE: u8 = 2;

        if self.sprite_slot_view(k).sprite_type() == 0xa7 {
            self.stalfos_draw(k);

        } else {
            // ROM $1E920B JSL $0D:C0A6
            self.zazak_draw_marked(k);

        }
        if self.sprite_return_if_inactive(k) {
            return;
        }

        if self.sprite_return_if_recoiling(k) {
            return;
        }

        self.sprite_check_damage_to_and_from_link(k);

        self.sprite_move_xy(k);

        self.sprite_check_tile_collision(k);

        {
        }
        // The first stack pop closes JumpTableLocal's frame; its tail belongs to the caller.

        match self.sprite_slot_view(k).ai_state() {
            CHOOSE_DIRECTION => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let rng = self.get_random_number();

                    self.sprite_slot_view_mut(k)
                        .set_delay_main(STALFOS_HOP_DELAYS[usize::from(rng & 3)]);
                    self.sprite_slot_view_mut(k).set_ai_state(MOVE);
                    let j = usize::from(self.sprite_slot_view(k).head_direction());
                    self.sprite_slot_view_mut(k).set_direction(j as u8);
                    self.sprite_slot_view_mut(k)
                        .set_x_velocity(FLUTE_BOY_ANIMAL_X_VELOCITIES[j] as u8);
                    self.sprite_slot_view_mut(k)
                        .set_y_velocity(ZAZAK_Y_VELOCITIES[j] as u8);
                }

            }
            MOVE => {
                if self.sprite_slot_view(k).wall_collision() != 0 {
                    self.sprite_slot_view_mut(k).set_delay_main(16);
                } else if self.sprite_slot_view(k).delay_main() != 0 {
                    self.sprite_slot_view_mut(k).decrement_g();
                    if sign8(self.sprite_slot_view(k).g()) {
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.set_g(11);
                        sprite.increment_subtype2();
                    }

                    return;
                } else if self.sprite_slot_view(k).sprite_type() == 0xa6
                    && self.sprite_slot_view(k).direction()
                        == self.sprite_direction_to_face_link(k)
                    && self.sprite_slot_view(k).floor()
                        == self.game_state.player.follower_link.lower_level_state()
                {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_ai_state(SPIT_FIRE);
                    sprite.set_delay_main(48);
                    sprite.set_delay_aux1(48);
                    sprite.set_y_velocity(0);
                    sprite.set_x_velocity(0);
                    return;
                } else {
                    self.sprite_slot_view_mut(k).set_delay_main(32);
                }

                let rng = self.get_random_number();

                let rng_bit = rng & 1;
                let value = ZAZAK_ALT_DIRECTIONS
                    [usize::from(self.sprite_slot_view(k).direction() * 2 + rng_bit)];
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_head_direction(value);
                sprite.set_ai_state(CHOOSE_DIRECTION);
                sprite.add_c(1);
                if self.sprite_slot_view(k).c() == 4 {
                    self.sprite_slot_view_mut(k).set_c(0);
                    let face = self.sprite_direction_to_face_link(k);

                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_head_direction(face);
                    sprite.set_delay_main(24);
                }

                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_y_velocity(0);
                sprite.set_x_velocity(0);
            }
            SPIT_FIRE => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.sprite_slot_view_mut(k).set_ai_state(CHOOSE_DIRECTION);
                } else if self.sprite_slot_view(k).delay_main() == 24 {
                    self.sprite_spawn_fire_phlegm(k);

                }
            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn sprite_83_green_eyegore(&mut self, k: usize) {
        if self.sprite_slot_view(k).b() == 0 {
            self.eyegore_main(k);
            return;
        }

        self.goriya_draw(k);

        if self.sprite_return_if_inactive(k) {
            return;
        }

        if self.sprite_return_if_recoiling(k) {
            return;
        }

        if self.sprite_slot_view(k).delay_aux1() == 0 {  }
        else {
            if self.sprite_slot_view(k).delay_aux1() != 8 {  }
        }
        if self.sprite_slot_view(k).delay_aux1() == 8 {
            self.sprite_spawn_fire_phlegm(k);
        }

        if self.game_state.player.follower_link.defense_flags() != 0 {  }
        else {
            if self.game_state.player.follower_link.joypad1h_last() & 0x0f == 0 {  }
        }
        if self.game_state.player.follower_link.defense_flags() != 0
            || (self.game_state.player.follower_link.joypad1h_last() & 0x0f) == 0
        {
            self.sprite_slot_view_mut(k).set_a(0);
            // $1E:C794 enters $1E:C267; complete two-call body.
            self.sprite_check_damage_to_and_from_link(k);
            // ROM $1E:C7EE -> $1E:8B2E, $1E:C797 -> $1E:8B2E -> $06:E496

            self.sprite_check_tile_collision(k);

            return;
        }


        let j = usize::from(
            (self.game_state.player.follower_link.joypad1h_last() & 0x0f)
                | if self.sprite_slot_view(k).sprite_type() == 0x84 {
                    16
                } else {
                    0
                },
        );
        self.sprite_slot_view_mut(k)
            .set_direction(GORIYA_DIRECTIONS[j]);
        self.sprite_slot_view_mut(k)
            .set_x_velocity(GORIYA_X_VELOCITIES[j] as u8);
        self.sprite_slot_view_mut(k)
            .set_y_velocity(GORIYA_Y_VELOCITIES[j] as u8);
        if self.sprite_slot_view(k).wall_collision() == 0 {
            // ROM $1E:C7E8
            self.sprite_move_xy(k);
        }

        // $1E:C7EB enters $1E:C267; complete two-call body.
        self.sprite_check_damage_to_and_from_link(k);
        // ROM $1E:C7EE -> $1E:8B2E, $1E:C797 -> $1E:8B2E -> $06:E496

        self.sprite_check_tile_collision(k);

        let gfx_idx = usize::from(
            self.sprite_slot_view(k).subtype2().wrapping_add(1) & 12
                | self.sprite_slot_view(k).direction(),
        );
        self.sprite_slot_view_mut(k).increment_subtype2();
        self.sprite_slot_view_mut(k)
            .set_graphics(GORIYA_GRAPHICS[gfx_idx]);

        if self.sprite_slot_view(k).sprite_type() == 0x84 {
            let (dir, pt) = self.sprite_direction_and_offset_to_face_link(k);

            if (pt.x.wrapping_add(8) < 16 || pt.y.wrapping_add(8) < 16)
                && self.sprite_slot_view(k).direction() == dir
            {
                if self.sprite_slot_view(k).a() & 0x1f == 0 {
                    self.sprite_slot_view_mut(k).set_delay_aux1(16);
                }

                self.sprite_slot_view_mut(k).add_a(1);
                return;
            }
        }

        self.sprite_slot_view_mut(k).set_a(0);
    }

    pub(in crate::zelda_rtl) fn eyegore_main(&mut self, k: usize) {
        const DORMANT: u8 = 0;
        const OPEN_EYE: u8 = 1;
        const CHASE: u8 = 2;
        const CLOSE_EYE: u8 = 3;

        self.eyegore_draw(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        if self.sprite_return_if_recoiling(k) {
            return;
        }
        self.sprite_check_damage_to_and_from_link(k);
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.or_flags3(64);
        sprite.or_deflection_bits(4);

        match self.sprite_slot_view(k).ai_state() {
            DORMANT => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let (_, pt) = self.sprite_direction_and_offset_to_face_link(k);
                    if pt.x.wrapping_add(48) < 96 && pt.y.wrapping_add(48) < 96 {
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.set_ai_state(OPEN_EYE);
                        sprite.set_delay_main(63);
                    }
                }
            }
            OPEN_EYE => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let direction = self.sprite_direction_to_face_link(k);
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_direction(direction);
                    sprite.set_ai_state(CHASE);
                    let delay = EYEGORE_OPENING_DELAYS[usize::from(self.get_random_number() & 3)];
                    self.sprite_slot_view_mut(k).set_delay_main(delay);
                } else {
                    let value = EYEGORE_OPENING_GRAPHICS
                        [usize::from(self.sprite_slot_view(k).delay_main() >> 3)];
                    self.sprite_slot_view_mut(k).set_pose(value);
                }
            }
            CHASE => {
                self.sprite_slot_view_mut(k).and_flags3(!0x40);
                if self.sprite_slot_view(k).sprite_type() != 0x84 {
                    self.sprite_slot_view_mut(k).and_deflection_bits(!4);
                }
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_delay_main(63);
                    sprite.set_ai_state(CLOSE_EYE);
                    sprite.set_pose(EyegorePose::EyeClosed);
                } else {
                    if ((k as u8) ^ self.game_state.frame.frame_counter) & 31 == 0 {
                        let direction = self.sprite_direction_to_face_link(k);
                        self.sprite_slot_view_mut(k).set_direction(direction);
                    }
                    let j = usize::from(self.sprite_slot_view(k).direction());
                    self.sprite_slot_view_mut(k)
                        .set_x_velocity(FLUTE_BOY_ANIMAL_X_VELOCITIES[j] as u8);
                    self.sprite_slot_view_mut(k)
                        .set_y_velocity(ZAZAK_Y_VELOCITIES[j] as u8);
                    if self.sprite_slot_view(k).wall_collision() == 0 {
                        self.sprite_move_xy(k);
                    }
                    self.sprite_check_tile_collision(k);
                    let gfx_idx = usize::from(
                        self.sprite_slot_view(k).subtype2().wrapping_add(1) & 12
                            | self.sprite_slot_view(k).direction(),
                    );
                    self.sprite_slot_view_mut(k).increment_subtype2();
                    self.sprite_slot_view_mut(k)
                        .set_pose(EYEGORE_CHASING_GRAPHICS[gfx_idx]);
                }
            }
            CLOSE_EYE => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_ai_state(DORMANT);
                    sprite.set_delay_main(96);
                } else {
                    let value = EYEGORE_CLOSING_GRAPHICS
                        [usize::from(self.sprite_slot_view(k).delay_main() >> 3)];
                    self.sprite_slot_view_mut(k).set_pose(value);
                }
            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn sprite_a8_green_zirro(&mut self, k: usize) {
        const CHOOSE_DIRECTION: u8 = 0;
        const FLY: u8 = 1;
        const EVADE: u8 = 2;

        // Dispatch and Bomber_Main's call prefix only. Pellet states and the
        // movement/attack suffix retain their unpriced ownership.

        self.sprite_slot_view_mut(k).set_object_priority(0x30);
        if self.sprite_slot_view(k).a() != 0 {
            const FALLING_BOMB: u8 = 0;
            const DETONATE: u8 = 1;

            match self.sprite_slot_view(k).ai_state() {
                FALLING_BOMB => {
                    // ROM $1E:8DE7
                    self.sprite_draw_single_small(k);
                    if self.sprite_return_if_inactive(k) {
                        return;
                    }
                    // ROM $1E:8DEE
                    self.sprite_move_xy(k);
                    // ROM $1E:8DF1, $1E:8E7C
                    self.sprite_move_z(k);
                    self.sprite_slot_view_mut(k).subtract_z_velocity(2);
                    if sign8(self.sprite_slot_view(k).z()) {
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.set_z(0);
                        sprite.increment_ai_state();
                        sprite.set_delay_main(19);
                        sprite.add_flags2(1);
                        self.sprite_sfx_queue_sfx2_with_pan(k, 0x0c);
                    }
                }
                DETONATE => {
                    self.sprite_draw_zirro_bomb(k);
                    if self.sprite_return_if_inactive(k) {
                        return;
                    }
                    if (self.game_state.frame.frame_counter & 3) == 0 {
                        self.sprite_slot_view_mut(k).add_delay_main(1);
                    }
                    self.sprite_check_damage_to_link(k);
                }
                _ => {}
            }
            return;
        }

        if self.sprite_slot_view(k).delay_aux1() != 0 {
            let value =
                BOMBER_GRAPHICS_BY_DIRECTION[usize::from(self.sprite_slot_view(k).direction())];
            self.sprite_slot_view_mut(k).set_graphics(value);
        }

        self.sprite_slot_view_mut(k).or_object_priority(0x30);
        self.bomber_draw(k);

        if self.sprite_return_if_inactive(k) {
            return;
        }

        if self.sprite_return_if_recoiling(k) {
            return;
        }

        if self.sprite_slot_view(k).delay_aux1() == 8 {
            self.zirro_drop_bomb(k);
        }

        self.sprite_check_damage_to_and_from_link(k);
        if (self.game_state.frame.frame_counter & 1) == 0 {
            let j = self.sprite_slot_view(k).g() & 1;
            let value = self
                .sprite_slot_view(k)
                .z_velocity()
                .wrapping_add(if j != 0 { 0xff } else { 1 });
            self.sprite_slot_view_mut(k).set_z_velocity(value);
            if self.sprite_slot_view(k).z_velocity() == if j != 0 { (-8i8) as u8 } else { 8 } {
                self.sprite_slot_view_mut(k).add_g(1);
            }
        }
        // ROM $1E:8DF1, $1E:8E7C
        self.sprite_move_z(k);
        let (_, pt) = self.sprite_direction_and_offset_to_face_link(k);
        if pt.x.wrapping_add(40) < 80
            && pt.y.wrapping_add(40) < 80
            && !self
                .game_state
                .player
                .follower_link
                .has_disabled_oam_offsets()
            && (self.game_state.player.follower_link.is_running()
                || sign8(
                    self.game_state
                        .player
                        .follower_link
                        .button_b_frames()
                        .wrapping_sub(9),
                ))
        {
            let pp = self.sprite_project_speed_towards_link(k, 0x30);
            self.sprite_slot_view_mut(k)
                .set_x_velocity(pp.x.wrapping_neg());
            self.sprite_slot_view_mut(k)
                .set_y_velocity(pp.y.wrapping_neg());
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_delay_main(8);
            sprite.set_ai_state(EVADE);
        }

        match self.sprite_slot_view(k).ai_state() {
            CHOOSE_DIRECTION => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.increment_ai_state();
                    sprite.add_b(1);
                    let j = if self.sprite_slot_view(k).b() == 3 {
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.set_b(0);
                        sprite.set_delay_main(48);
                        BOMBER_SHOT_GRAPHICS_BY_DIRECTION
                            [usize::from(self.sprite_direction_to_face_link(k))]
                    } else {
                        let r = self.get_random_number();
                        self.sprite_slot_view_mut(k)
                            .set_delay_main((r & 0x1f) | 0x20);
                        r & 7
                    };
                    self.sprite_slot_view_mut(k)
                        .set_x_velocity(BOMBER_X_VELOCITIES[usize::from(j)] as u8);
                    self.sprite_slot_view_mut(k)
                        .set_y_velocity(BOMBER_Y_VELOCITIES[usize::from(j)] as u8);
                }
                self.green_zirro_set_dir_for_mothula(k);
            }
            FLY => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_ai_state(CHOOSE_DIRECTION);
                    sprite.set_delay_main(10);
                    if self.sprite_slot_view(k).sprite_type() == 0xa8 {
                        self.sprite_slot_view_mut(k).set_delay_aux1(16);
                    }
                } else {
                    // ROM $1E:8DEE
                    self.sprite_move_xy(k);
                    self.green_zirro_set_dir_for_mothula(k);
                }
            }
            EVADE => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.sprite_slot_view_mut(k).set_ai_state(CHOOSE_DIRECTION);
                }
                self.sprite_slot_view_mut(k).add_subtype2(2);
                // ROM $1E:8DEE
                self.sprite_move_xy(k);
                self.green_zirro_set_dir_for_mothula(k);
            }
            _ => {}
        }
    }

    pub(super) fn green_zirro_set_dir_for_mothula(&mut self, k: usize) {
        let direction = self.sprite_direction_to_face_link(k);
        self.sprite_slot_view_mut(k).set_direction(direction);
        let value = (self.sprite_slot_view(k).direction() << 1)
            | ((self.sprite_slot_view(k).subtype2().wrapping_add(1) >> 3) & 1);
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.set_graphics(value);
        sprite.increment_subtype2();
    }

    pub(in crate::zelda_rtl) fn zirro_drop_bomb(&mut self, k: usize) {
        let mut info = crate::zelda_rtl::sprite::SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(k, 0xa8, &mut info);
        if j >= 0 {
            let j = j as usize;
            self.sprite_sfx_queue_sfx2_with_pan(k, 0x20);
            self.sprite_slot_view_mut(j).set_z(info.r4_z);
            let i = usize::from(self.sprite_slot_view(j).direction());
            self.sprite_set_x(
                j,
                info.r0_x
                    .wrapping_add(BOMBER_PELLET_X_OFFSETS[i] as i16 as u16),
            );
            self.sprite_set_y(
                j,
                info.r2_y
                    .wrapping_add(BOMBER_PELLET_Y_OFFSETS[i] as i16 as u16),
            );
            self.sprite_slot_view_mut(j)
                .set_x_velocity(FLUTE_BOY_ANIMAL_X_VELOCITIES[i] as u8);
            self.sprite_slot_view_mut(j)
                .set_y_velocity(ZAZAK_Y_VELOCITIES[i] as u8);
            let mut slot = self.sprite_slot_view_mut(j);
            slot.set_a(1);
            slot.set_ignore_projectile(1);
            slot.set_flags4(9);
            slot.set_flags3(0x33);
            slot.set_oam_flags(0x33 & 15);
        }
    }

    pub(in crate::zelda_rtl) fn sprite_c5_medusa(&mut self, k: usize) {
        self.sprite_prep_oam_coord(k);
        if self.game_state.world.location.is_outdoors() {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_x_velocity(255);
            sprite.set_subtype(255);
            if self.sprite_check_tile_collision(k) == 0 {
                return;
            }
            if self.sprite_return_if_inactive(k) {
                return;
            }
            self.sprite_slot_view_mut(k).set_sprite_type(0x19);
            self.sprite_prep_load_properties(k);
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.add_e(1);
            sprite.add_x_low(8);
            sprite.subtract_y_low(8);
            self.sprite_sfx_queue_sfx3_with_pan(k, 0x19);
            self.sprite_slot_view_mut(k).set_deflection_bits(0x80);
        } else {
            if self.sprite_return_if_inactive(k) {
                return;
            }
            self.sprite_slot_view_mut(k).increment_subtype2();
            if (self.sprite_slot_view(k).subtype2() & 0x7f) == 0
                && self.sprite_slot_view(k).floor()
                    == self.game_state.player.follower_link.lower_level_state()
            {
                let j = self.sprite_spawn_fireball(k);
                if j >= 0 {
                    let j = j as usize;
                    let mut slot = self.sprite_slot_view_mut(j);
                    slot.or_deflection_bits(8);
                    slot.set_bump_damage(4);
                }
            }
        }
    }

    pub(in crate::zelda_rtl) fn sprite_c6_4_way_shooter(&mut self, k: usize) {
        self.sprite_prep_oam_coord(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        if self.sprite_slot_view(k).delay_main() == 24 {
            let j = self.sprite_spawn_fireball(k);
            if j >= 0 {
                let j = j as usize;
                let mut slot = self.sprite_slot_view_mut(j);
                slot.or_deflection_bits(8);
                slot.set_bump_damage(4);
                let i = usize::from(self.sprite_direction_to_face_link(j));
                self.sprite_slot_view_mut(j)
                    .set_x_velocity(FIREBALL_JUNCTION_AXIS_VELOCITIES[i + 2] as u8);
                self.sprite_slot_view_mut(j)
                    .set_y_velocity(FIREBALL_JUNCTION_AXIS_VELOCITIES[i] as u8);
                self.sprite_set_x(
                    j,
                    self.sprite_get_x(j)
                        .wrapping_add(FIREBALL_JUNCTION_X_OFFSETS[i] as i16 as u16),
                );
                self.sprite_set_y(
                    j,
                    self.sprite_get_y(j)
                        .wrapping_add(FIREBALL_JUNCTION_Y_OFFSETS[i] as i16 as u16),
                );
            }
        } else if self.sprite_slot_view(k).delay_main() == 0
            && self.game_state.player.follower_link.button_b_frames() != 0
            && self.sprite_slot_view(k).floor()
                == self.game_state.player.follower_link.lower_level_state()
        {
            self.sprite_slot_view_mut(k).set_delay_main(32);
        }
    }

    pub(in crate::zelda_rtl) fn sprite_c3_gibo(&mut self, k: usize) {
        const RELEASE_NUCLEUS: u8 = 0;
        const WAIT: u8 = 1;
        const CHASE_NUCLEUS: u8 = 2;

        if self.sprite_slot_view(k).b() != 0 {
            // ROM $1D:CCE6 JSL $06:DBF0
            self.sprite_draw_single_large(k);
            if self.sprite_return_if_inactive(k) {
                return;
            }
            self.sprite_check_damage_to_and_from_link(k);
            self.sprite_slot_view_mut(k).increment_subtype2();
            let value = (self.sprite_slot_view(k).oam_flags() & 0x3f)
                | GIBO_OAM_FLAGS[usize::from((self.sprite_slot_view(k).subtype2() >> 2) & 3)];
            self.sprite_slot_view_mut(k).set_oam_flags(value);
            if self.sprite_slot_view(k).delay_main() != 0 {
                self.sprite_move_xy(k);
                self.sprite_bounce_from_tile_collision(k);
            }
            return;
        }

        self.gibo_draw(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        self.sprite_slot_view_mut(k).increment_anim_clock();
        let mut j = usize::from(self.sprite_slot_view(k).head_direction());
        if self.sprite_slot_view(j).state() == 6 {
            let new_state = self.sprite_slot_view(j).state();
            self.sprite_slot_view_mut(k).set_state(new_state);
            let delay = self.sprite_slot_view(j).delay_main();
            let mut actor = self.sprite_slot_view_mut(k);
            actor.set_delay_main(delay);
            actor.add_flags2(4);
            return;
        }
        let subtype2 = (self.game_state.frame.frame_counter >> 3) & 3;
        self.sprite_slot_view_mut(k).set_subtype2(subtype2);
        // ROM $9D:CD1B loads Y with the head slot and never reloads it before
        // the state-2 target reads ($9D:CDF2 `LDA $0D10,Y` ...). Two calls in
        // between overwrite Y: Sprite_IsRightOfPlayer every 64th frame
        // (Y = its 0/1 result, route host 707202) and the damage check's
        // table lookups. The C port's `j` hides this ("original destroys y").
        let mut rom_y_register = self.sprite_slot_view(k).head_direction();
        if (self.game_state.frame.frame_counter & 63) == 0 {
            let right = self.sprite_is_right_of_link(k);
            self.sprite_slot_view_mut(k).set_direction(right.a << 2);
            rom_y_register = right.a;
        }
        self.rom_damage_check_y_register = None;
        self.sprite_check_damage_to_link(k);
        if let Some(y) = self.rom_damage_check_y_register.take() {
            rom_y_register = y;
        }

        match self.sprite_slot_view(k).ai_state() {
            RELEASE_NUCLEUS => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut actor = self.sprite_slot_view_mut(k);
                    actor.increment_ai_state();
                    actor.set_delay_main(48);
                    actor.add_a(1);
                    let mut info = crate::zelda_rtl::sprite::SpriteSpawnInfo::default();
                    let spawned = self.sprite_spawn_dynamically(k, 0xc3, &mut info);
                    if spawned >= 0 {
                        j = spawned as usize;
                        self.sprite_set_spawned_coordinates(j, &info);
                        self.sprite_slot_view_mut(k).set_head_direction(j as u8);
                        let mut target_slot = self.sprite_slot_view_mut(j);
                        target_slot.set_flags2(1);
                        target_slot.set_b(1);
                        target_slot.set_flags3(16);
                        let health = self.sprite_slot_view(k).g();
                        let mut target_slot = self.sprite_slot_view_mut(j);
                        target_slot.set_health(health);
                        target_slot.set_oam_flags(7);
                        target_slot.set_delay_main(48);
                        self.sprite_slot_view_mut(k).add_c(1);
                        let i = if self.sprite_slot_view(k).c() == 3 {
                            self.sprite_slot_view_mut(k).set_c(0);
                            self.sprite_direction_to_face_link(k)
                        } else {
                            self.get_random_number() & 7
                        };
                        let i = usize::from(i);
                        self.sprite_slot_view_mut(j)
                            .set_x_velocity(GIBO_X_VELOCITIES[i] as u8);
                        self.sprite_slot_view_mut(j)
                            .set_y_velocity(GIBO_Y_VELOCITIES[i] as u8);
                    }
                } else if self.sprite_slot_view(k).delay_main() == 32 {
                    self.sprite_slot_view_mut(k).set_delay_aux1(32);
                }
            }
            WAIT => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.sprite_slot_view_mut(k).increment_ai_state();
                }
            }
            CHASE_NUCLEUS => {
                if (((k as u8) ^ self.game_state.frame.frame_counter) & 3) == 0 {
                    let (x, y) = self.gibo_rom_pursuit_target(rom_y_register);
                    if self
                        .game_state
                        .sprites
                        .workspace
                        .current_sprite_x()
                        .wrapping_sub(x)
                        .wrapping_add(2)
                        < 4
                        && self
                            .game_state
                            .sprites
                            .workspace
                            .current_sprite_y()
                            .wrapping_sub(y)
                            .wrapping_add(2)
                            < 4
                    {
                        j = usize::from(self.sprite_slot_view(k).head_direction());
                        self.sprite_slot_view_mut(j).set_state(0);
                        let mut actor = self.sprite_slot_view_mut(k);
                        actor.set_a(0);
                        actor.set_ai_state(RELEASE_NUCLEUS);
                        let next_g = self.sprite_slot_view(j).health();
                        self.sprite_slot_view_mut(k).set_g(next_g);
                        // ROM Sprite_C3_Gibo $1D:CE3C: `JSL GetRandomNumber : AND : ADC` consumes the RNG carry-out (the C port drops it).
                        let delay = self.get_random_number_with_carry().masked_adc(31, 32);
                        self.sprite_slot_view_mut(k).set_delay_main(delay);
                        return;
                    }
                    let pt = self.sprite_project_speed_towards_location(k, x, y, 16);
                    let mut actor = self.sprite_slot_view_mut(k);
                    actor.set_x_velocity(pt.x);
                    actor.set_y_velocity(pt.y);
                }
                self.sprite_move_xy(k);
            }
            _ => {}
        }
    }

    /// The pursuit target Sprite_C3_Gibo reads through its stale Y register
    /// ($9D:CDF2-CE04: `LDA $0D10,Y / $0D30,Y / $0D00,Y / $0D20,Y`). Indexes
    /// past the sixteen slots alias the neighbouring sprite tables exactly as
    /// the ROM's flat WRAM layout does.
    pub(super) fn gibo_rom_pursuit_target(&self, y_register: u8) -> (u16, u16) {
        let j = usize::from(y_register);
        if j < 16 {
            return (self.sprite_get_x(j), self.sprite_get_y(j));
        }
        assert!(
            j < 32,
            "Sprite_C3_Gibo stale Y index {j} escapes the sprite coordinate tables"
        );
        let slot = j - 16;
        // $0D10+j -> sprite_y_hi[slot]; $0D30+j -> sprite_y_vel[slot]
        let x = u16::from(self.sprite_slot_view(slot).y_high())
            | (u16::from(self.sprite_slot_view(slot).y_velocity()) << 8);
        // $0D00+j -> sprite_x_lo[slot]; $0D20+j -> sprite_x_hi[slot]
        let y = u16::from(self.sprite_slot_view(slot).x_low())
            | (u16::from(self.sprite_slot_view(slot).x_high()) << 8);
        (x, y)
    }

    pub(in crate::zelda_rtl) fn sprite_tektite(&mut self, k: usize) {
        const GROUNDED: u8 = 0;
        const JUMP: u8 = 1;
        const BOUNCE: u8 = 2;

        if self.sprite_slot_view(k).delay_aux1() != 0 {
            self.sprite_slot_view_mut(k).set_pose(TektitePose::LegsSpread);
        }
        self.tektite_draw(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        if self.sprite_return_if_recoiling(k) {
            return;
        }
        self.sprite_check_damage_to_and_from_link(k);
        self.sprite_move_xyz(k);
        self.sprite_bounce_from_tile_collision(k);
        self.sprite_slot_view_mut(k).decrement_z_velocity();
        if sign8(self.sprite_slot_view(k).z()) {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_z(0);
            sprite.set_z_velocity(0);
        }

        match self.sprite_slot_view(k).ai_state() {
            GROUNDED => {
                let (mut j, pt) = self.sprite_direction_and_offset_to_face_link(k);
                if pt.x.wrapping_add(40) < 80
                    && pt.y.wrapping_add(40) < 80
                    && !self
                        .game_state
                        .player
                        .follower_link
                        .has_disabled_oam_offsets()
                    && (self.sprite_slot_view(k).z() | self.sprite_slot_view(k).pause()) == 0
                    && self.game_state.player.follower_link.lower_level_state()
                        == self.sprite_slot_view(k).floor()
                    && j != TEKITE_DIRECTIONS[self.game_state.player.follower_link.facing_index()]
                {
                    let pt = self.sprite_project_speed_towards_link(k, 32);
                    self.sprite_slot_view_mut(k)
                        .set_x_velocity(pt.x.wrapping_neg());
                    self.sprite_slot_view_mut(k)
                        .set_y_velocity(pt.y.wrapping_neg());
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_z_velocity(16);
                    sprite.set_ai_state(JUMP);
                    return;
                }
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_ai_state(JUMP);
                    sprite.add_b(1);
                    if self.sprite_slot_view(k).b() == 4 {
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.set_b(0);
                        sprite.set_ai_state(BOUNCE);
                        // ROM Sprite_Tektite $1D:C340: `JSL GetRandomNumber : AND : ADC` consumes the RNG carry-out (the C port drops it).
                        let delay = self.get_random_number_with_carry().masked_adc(63, 48);
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.set_delay_main(delay);
                        sprite.set_z_velocity(12);
                        j = self.sprite_is_below_link(k).a * 2 + self.sprite_is_right_of_link(k).a;
                    } else {
                        // ROM Sprite_Tektite $1D:C35F: `JSL GetRandomNumber : AND : ADC` consumes the RNG carry-out (the C port drops it).
                        let z_velocity = self.get_random_number_with_carry().masked_adc(7, 24);
                        self.sprite_slot_view_mut(k).set_z_velocity(z_velocity);
                        j = self.get_random_number() & 3;
                    }
                    self.sprite_slot_view_mut(k)
                        .set_x_velocity(TEKITE_X_VELOCITIES[usize::from(j)] as u8);
                    self.sprite_slot_view_mut(k)
                        .set_y_velocity(TEKITE_Y_VELOCITIES[usize::from(j)] as u8);
                } else {
                    let pose = if self.sprite_slot_view(k).delay_main() & 16 == 0 {
                        TektitePose::LegsSpread
                    } else {
                        TektitePose::LegsRaised
                    };
                    self.sprite_slot_view_mut(k).set_pose(pose);
                }
            }
            JUMP => {
                if self.sprite_slot_view(k).z() == 0 {
                    self.sprite_slot_view_mut(k).set_ai_state(GROUNDED);
                    // ROM Sprite_Tektite $1D:C390: `JSL GetRandomNumber : AND : ADC` consumes the RNG carry-out (the C port drops it).
                    let delay = self.get_random_number_with_carry().masked_adc(63, 72);
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_delay_main(delay);
                    sprite.set_y_velocity(0);
                    sprite.set_x_velocity(0);
                } else {
                    self.sprite_slot_view_mut(k).set_pose(TektitePose::LegsTucked);
                }
            }
            BOUNCE => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.sprite_slot_view_mut(k).set_ai_state(GROUNDED);
                    let delay = (self.get_random_number() & 63).wrapping_add(72);
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_delay_main(delay);
                    sprite.set_y_velocity(0);
                    sprite.set_x_velocity(0);
                    return;
                }
                if self.sprite_slot_view(k).z() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_z_velocity(12);
                    sprite.add_z(1);
                    sprite.set_delay_aux1(8);
                }
                self.sprite_slot_view_mut(k).set_pose(TektitePose::LegsTucked);
            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn sprite_c9_tektite(&mut self, k: usize) {
        let j = self.sprite_slot_view(k).anim_clock();
        if j != 0 {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_ignore_projectile(j);
            sprite.set_object_priority(0x30);
        }
        match j {
            0 => self.sprite_tektite(k),
            1 => self.sprite_phantom_ganon(k),
            2 => self.sprite_ganon_trident(k),
            3 => self.sprite_spiral_fire_bat(k),
            4 => self.sprite_fire_bat_launched(k),
            5 => self.sprite_fire_bat_trailer(k),
            _ => {}
        }
    }
}
