//! Ported HelmasaurKing-boss handlers from sprite_main.c.
//!
//! Each method preserves a 1:1 mapping to the C source (sprite_main.c lines
//! 19275..19584). The original C body is reproduced as a comment block
//! immediately above each port so a reviewer can verify behaviour line-by-line.
//!
//! Some helpers reached from these handlers (Sprite_PrepOamCoordOrDoubleRet
//! plus the KingHelmasaur_*/SpriteDraw_KingHelmasaur_* draw helpers) are still
//! wrapped behind local `_for_helmasaur_king` shims until their canonical OAM
//! paths are ported.

use super::sprite::PrepOamCoordsRet;
use super::*;
use crate::types::{sign8, SpriteHitBox};

// kHelmasaur_Tab0 from sprite_main.c:390 — 32-entry triangle wave used by
// HelmasaurKing_Reinitialize to write overlord_x_lo[0..4].
const HELMASAUR_MASK_X_OFFSETS: [u8; 32] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 7, 6, 5, 4, 3, 2, 1,
];

// kFluteBoyAnimal_Xvel from sprite_main.c:16 — used by HelmasaurKing_SwingTail.
const HELMASAUR_TAIL_SWING_X_VELOCITY_TARGETS: [i8; 4] = [16, -16, 0, 0];

// State-machine and debris tables promoted from C-local statics.
const HELMASAUR_MASK_DAMAGE_STAGE_BY_HEALTH: [u8; 13] = [3, 3, 3, 3, 3, 3, 3, 3, 2, 2, 1, 1, 0];
const HELMASAUR_KING_PATROL_X_VELOCITIES: [i8; 8] = [-12, -12, -4, 0, 4, 12, 12, 0];
const HELMASAUR_KING_PATROL_Y_VELOCITIES: [i8; 8] = [0, 4, 12, 12, 12, 4, 0, 12];
const HELMASAUR_FIREBALL_TRI_SPLIT_X_VELOCITIES: [i8; 3] = [0, 28, -28];
const HELMASAUR_FIREBALL_TRI_SPLIT_Y_VELOCITIES: [i8; 3] = [-32, 24, 24];
const HELMASAUR_FIREBALL_TRI_SPLIT_DELAYS: [u8; 6] = [32, 80, 128, 32, 80, 128];
const HELMASAUR_FIREBALL_QUAD_SPLIT_X_VELOCITIES: [i8; 4] = [32, 32, -32, -32];
const HELMASAUR_FIREBALL_QUAD_SPLIT_Y_VELOCITIES: [i8; 4] = [-32, 32, -32, 32];
const HELMASAUR_MASK_DEBRIS_X_OFFSETS: [i8; 10] = [-16, 0, 16, -16, 0, 16, -8, 8, -16, 16];
const HELMASAUR_MASK_DEBRIS_Y_OFFSETS: [i8; 10] = [24, 27, 24, 24, 27, 24, 27, 27, 24, 24];
const HELMASAUR_MASK_DEBRIS_Z_OFFSETS: [i8; 10] = [29, 32, 29, 13, 16, 13, 0, 0, 13, 13];
const HELMASAUR_MASK_DEBRIS_X_VELOCITIES: [i8; 10] = [-16, -4, 14, -12, 4, 18, -2, 2, -12, 18];
const HELMASAUR_MASK_DEBRIS_Y_VELOCITIES: [i8; 10] = [-8, -4, -6, 4, 2, 7, 6, 8, 4, 7];
const HELMASAUR_MASK_DEBRIS_Z_VELOCITIES: [i8; 10] = [32, 40, 36, 37, 39, 34, 30, 33, 37, 34];
const HELMASAUR_MASK_DEBRIS_OAM_FLAGS: [u8; 10] = [0, 0, 0x40, 0, 0, 0x40, 0, 0x40, 0, 0x40];
const HELMASAUR_MASK_DEBRIS_GRAPHICS: [u8; 10] = [0, 1, 0, 2, 3, 2, 4, 4, 5, 5];

impl ZeldaState {
    pub(super) fn helmasaur_king_initialize(&mut self, k: usize) {
        self.overlord_slot_view_mut(7).set_gen1(0x30);
        self.overlord_slot_view_mut(5).set_gen1(0x80);
        self.overlord_slot_view_mut(6).set_gen1(0);
        self.overlord_slot_view_mut(0).set_gen2(0);
        self.overlord_slot_view_mut(3).set_gen2(0);
        self.overlord_slot_view_mut(1).set_gen2(0);
        self.overlord_slot_view_mut(2).set_gen2(0);
        self.helmasaur_king_reinitialize(k);
    }

    pub(super) fn helmasaur_king_reinitialize(&mut self, k: usize) {
        let t = self.sprite_slot_view(k).subtype2() as usize;
        for i in (0..=3usize).rev() {
            let idx = (t.wrapping_add(i.wrapping_mul(8))) & 0x1f;
            self.overlord_slot_view_mut(i)
                .set_x_low(HELMASAUR_MASK_X_OFFSETS[idx]);

        }

    }

    pub(super) fn sprite_92_helmasaur_king(&mut self, k: usize) {
        if sign8(self.sprite_slot_view(k).c()) {
            if self.sprite_slot_view(k).delay_main() == 0 {  }
            else {
                if self.sprite_slot_view(k).delay_main() != 1 {  }
            }
            if self.sprite_slot_view(k).delay_main() == 1 {
                self.sprite_slot_view_mut(k).clear();
            }

            // ROM $1E:8049 JSL $06:DBF0
            self.sprite_draw_single_large(k);

            if self.sprite_return_if_inactive(k) {
                return;
            }

            if ((self.game_state.frame.frame_counter & 7) | self.sprite_slot_view(k).delay_aux1())
                == 0
            {
                self.sprite_slot_view_mut(k).xor_oam_flags(0x40);
            }

            self.sprite_move_xyz(k);

            self.sprite_slot_view_mut(k).subtract_z_velocity(2);
            if sign8(self.sprite_slot_view(k).z()) {
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_z(0);
                sprite.set_delay_main(12);
                sprite.set_z_velocity(24);
                sprite.set_graphics(6);
            }

            return;
        }

        if self.sprite_slot_view(k).c() < 3 {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.clear_object_priority_bits(0x0e);
            sprite.set_flags(0x0a);
        } else {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_flags4(0x1f);
            sprite.set_flags(2);
        }

        self.helmasaur_king_draw(k);

        if self.sprite_slot_view(k).state() == 6 {
            let t = self.sprite_slot_view(k).delay_main();
            if t == 0 {
                self.sprite_schedule_boss_for_death(k);
                return;
            }

            self.sprite_slot_view_mut(k).set_hit_timer(t | 0xf0);
            let j = self.overlord_slot_view(3).gen2();

            if t < 128 && (t & 7) == 0 && j != 0x10 {
                if sign8(self.overlord_slot_view(5+usize::from(j)).x_low()) {  }

                if sign8(self.overlord_slot_view(5+usize::from(j)).y_low()) {  }

                self.overlord_slot_view_mut(3).add_gen2(1);
                let j = j as usize;
                let x = self
                    .sprite_get_x(k)
                    .wrapping_add(self.overlord_slot_view(5 + j).x_low() as i8 as i16 as u16);
                let y = self
                    .sprite_get_y(k)
                    .wrapping_add(self.overlord_slot_view(5 + j).y_low() as i8 as i16 as u16);
                self.sprite_workspace_mut().set_current_sprite_x(x);
                self.sprite_workspace_mut().set_current_sprite_y(y);
                self.sprite_make_boss_explosion(k);
            }

            return;
        }

        if self.sprite_return_if_inactive(k) {
            return;
        }

        let t = HELMASAUR_MASK_DAMAGE_STAGE_BY_HEALTH
            [(self.sprite_slot_view(k).health() >> 2) as usize];
        self.sprite_slot_view_mut(k).set_c(t);
        if t == 3 {
            if t != self.sprite_slot_view(k).e() {
                self.sprite_slot_view_mut(k).set_hit_timer(0);
                self.helmasaur_king_explode_mask(k);

            }
        } else {
            if t != self.sprite_slot_view(k).e() {
                 self.helmasaur_king_chip_away_at_mask(k);
            }
        }

        let c = self.sprite_slot_view(k).c();
        self.sprite_slot_view_mut(k).set_e(c);

        // ROM $1E:8145 JSL $06:F2AA
        self.sprite_check_damage_from_link(k);

        self.helmasaur_king_swing_tail(k);

        self.helmasaur_king_attempt_damage(k);

        self.helmasaur_king_check_mask_damage_from_hammer(k);

        if self.sprite_slot_view(k).delay_aux1() == 0 {
            if self.sprite_slot_view(k).delay_aux2() != 0 {
                if self.sprite_slot_view(k).delay_aux2() == 0x40 {
                    self.helmasaur_king_spit_fireball(k);

                    if self.sprite_slot_view(k).c() >= 3 {
                        self.helmasaur_king_begin_anim_clock(k);
                    }
                }

                return;
            }

        } else {
            if self.sprite_slot_view(k).delay_aux1() == 96 {
                self.helmasaur_king_begin_anim_clock(k);

            }
            return;
        }

        {   }

        match self.sprite_slot_view(k).ai_state() {
            0 => {
                if self.sprite_slot_view(k).hit_timer()!=0 {  }
                else {  if self.sprite_slot_view(k).delay_main()!=0 {  } }
                let sprite = self.sprite_slot_view(k);
                if sprite.hit_timer() != 0 || sprite.delay_main() == 0 {
                  if !self.helmasaur_king_maybe_fireball(k) {
                    let j = (self.get_random_number() & 7) as usize;

                    let damaged_mask = self.sprite_slot_view(k).c() >= 3;
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_x_velocity(HELMASAUR_KING_PATROL_X_VELOCITIES[j] as u8);
                    sprite.set_y_velocity(HELMASAUR_KING_PATROL_Y_VELOCITIES[j] as u8);
                    sprite.set_delay_main(64);
                    if damaged_mask {
                        sprite.shift_x_velocity_left(1);
                        sprite.shift_y_velocity_left(1);
                        sprite.halve_delay_main();
                    }

                    sprite.increment_ai_state();

                  }
                }
            }
            1 => {
                self.helmasaur_king_handle_movement(k);

                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_delay_main(32);
                    sprite.increment_ai_state();
                }

            }
            2 => {
                if self.sprite_slot_view(k).hit_timer()!=0 {  }
                else {  if self.sprite_slot_view(k).delay_main()!=0 {  } }
                let sprite = self.sprite_slot_view(k);
                if sprite.hit_timer() != 0 || sprite.delay_main() == 0 {
                  if !self.helmasaur_king_maybe_fireball(k) {
                    let damaged_mask = self.sprite_slot_view(k).e() >= 3;
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_delay_main(64);
                    if damaged_mask {
                        sprite.halve_delay_main();
                    }

                    sprite.negate_x_velocity();
                    sprite.negate_y_velocity();
                    sprite.increment_ai_state();

                  }
                }
            }
            3 => {
                self.helmasaur_king_handle_movement(k);

                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_ai_state(0);
                    sprite.set_delay_main(64);
                }

            }
            _ => {}
        }
    }

    fn helmasaur_king_begin_anim_clock(&mut self, k: usize) {
        if self.sprite_slot_view(k).anim_clock() == 0 {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.increment_anim_clock();
            sprite.set_delay_aux3(32);
        }
    }

    pub(super) fn helmasaur_king_handle_movement(&mut self, k: usize) {
        self.helmasaur_king_step_animation(k);

        if self.game_state.frame.frame_counter & 3 == 0 {
             self.helmasaur_king_step_animation(k);
        }

        if self.sprite_slot_view(k).c() >= 3 {
             self.helmasaur_king_step_animation(k);
        }

        // ROM $1E:81FC
        self.sprite_move_xy(k);

    }

    fn helmasaur_king_step_animation(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).increment_subtype2();
        if self.sprite_slot_view(k).subtype2() & 15 == 0 {
             self.set_sound_effect_1(0x21);
        }

    }

    pub(super) fn helmasaur_king_maybe_fireball(&mut self, k: usize) -> bool {
        self.sprite_slot_view_mut(k).increment_subtype();
        if self.sprite_slot_view(k).subtype() != 4 {
            return false;
        }

        self.sprite_slot_view_mut(k).set_subtype(0);
        let random = self.get_random_number();

        if (random & 1) != 0 {
            self.sprite_slot_view_mut(k).set_delay_aux2(127);
            self.sprite_sfx_queue_sfx3_with_pan(k, 0x2a);

        } else {
            self.sprite_slot_view_mut(k).set_delay_aux1(160);

        }
        true
    }

    pub(super) fn helmasaur_fireball_tri_split(&mut self, k: usize) {
        self.sprite_sfx_queue_sfx3_with_pan(k, 0x36);

        self.sprite_slot_view_mut(k).clear();
        let random = self.get_random_number();

        self.sprite_workspace_mut().set_shared_scratch_a(random);
        for i in (0..=2usize).rev() {
            let mut info = crate::zelda_rtl::sprite::SpriteSpawnInfo::default();
            let j = self.sprite_spawn_dynamically(k, 0x70, &mut info);

            if j >= 0 {
                let j = j as usize;
                self.sprite_set_spawned_coordinates(j, &info);

                let delay = HELMASAUR_FIREBALL_TRI_SPLIT_DELAYS
                    [((self.game_state.sprites.workspace.shared_scratch_a() & 3) as usize) + i];
                let mut sprite = self.sprite_slot_view_mut(j);
                sprite.set_x_velocity(HELMASAUR_FIREBALL_TRI_SPLIT_X_VELOCITIES[i] as u8);
                sprite.set_y_velocity(HELMASAUR_FIREBALL_TRI_SPLIT_Y_VELOCITIES[i] as u8);
                sprite.set_ai_state(3);
                sprite.set_ignore_projectile(3);
                sprite.set_delay_main(delay);
                sprite.set_head_direction(0);
                sprite.set_graphics(1);
            }

        }

        self.game_state.scratch_counter.set(0xff);
    }

    pub(super) fn helmasaur_fireball_quad_split(&mut self, k: usize) {
        self.sprite_sfx_queue_sfx3_with_pan(k, 0x36);

        self.sprite_slot_view_mut(k).clear();
        for i in (0..=3usize).rev() {
            let mut info = crate::zelda_rtl::sprite::SpriteSpawnInfo::default();
            let j = self.sprite_spawn_dynamically(k, 0x70, &mut info);

            if j >= 0 {
                let j = j as usize;
                self.sprite_set_spawned_coordinates(j, &info);

                let mut sprite = self.sprite_slot_view_mut(j);
                sprite.set_x_velocity(HELMASAUR_FIREBALL_QUAD_SPLIT_X_VELOCITIES[i] as u8);
                sprite.set_y_velocity(HELMASAUR_FIREBALL_QUAD_SPLIT_Y_VELOCITIES[i] as u8);
                sprite.set_ai_state(4);
                sprite.set_ignore_projectile(4);
            }

        }

        self.game_state.scratch_counter.set(0xff);
    }

    pub(super) fn helmasaur_king_swing_tail(&mut self, k: usize) {
        self.overlord_slot_view_mut(4).add_x_low(1);
        self.helmasaur_king_reinitialize(k);

        let mask: u8 = if self.sprite_slot_view(k).anim_clock() != 0 {
            0
        } else {
            1
        };

        if (self.game_state.frame.frame_counter & mask) == 0 {
            let j = (self.sprite_slot_view(k).direction() & 1) as usize;
            // overlord_gen2[0] += j ? -1 : 1
            let delta: u8 = if j != 0 { 0xffu8 } else { 1u8 };
            self.overlord_slot_view_mut(0).add_gen2(delta);
            if self.overlord_slot_view(0).gen2() == HELMASAUR_TAIL_SWING_X_VELOCITY_TARGETS[j] as u8
            {
                self.sprite_slot_view_mut(k).increment_direction();
            }

            if sign8(self.overlord_slot_view(0).gen2()) {  }

            // WORD(overlord_gen1[5]) += (int8)overlord_gen2[0]
            let delta_w = (self.overlord_slot_view(0).gen2() as i8) as i16 as u16;
            self.overlord_slot_view_mut(5).add_gen1_word(delta_w);
        }

        if self.sprite_slot_view(k).anim_clock() == 0 {
            return;
        }

        if self.overlord_slot_view(0).gen2() == 0 {
            self.sprite_sfx_queue_sfx3_with_pan(k, 0x6);
        }

        if self.sprite_slot_view(k).anim_clock() == 2 {
            let j = self.sprite_slot_view(k).head_direction();
            let dw: u16 = if j != 0 { (-4i16) as u16 } else { 4u16 };
            self.overlord_slot_view_mut(1).add_gen2_word(dw);
            let cmp = if j != 0 { (-124i8) as u8 } else { 124u8 };
            if self.overlord_slot_view(1).gen2() == cmp {
                self.sprite_slot_view_mut(k).set_anim_clock(3);
            }

            self.overlord_slot_view_mut(7).add_gen1(3);
        } else {
          if self.sprite_slot_view(k).anim_clock() == 3 {
            let j = self.sprite_slot_view(k).head_direction() ^ 1;
            let dw: u16 = if j != 0 { (-4i16) as u16 } else { 4u16 };
            self.overlord_slot_view_mut(1).add_gen2_word(dw);
            if self.overlord_slot_view(1).gen2() == 0 {
                self.sprite_slot_view_mut(k).set_anim_clock(0);
            }

            self.overlord_slot_view_mut(7).subtract_gen1(3);

        } else {
            if (self.overlord_slot_view(0).gen2() | self.sprite_slot_view(k).delay_aux3()) == 0 {
                let head_direction = self.overlord_slot_view(6).gen1() & 1;
                self.sprite_slot_view_mut(k)
                    .set_head_direction(head_direction);

                let dir = self.sprite_is_right_of_link(k).a ^ 1;
                if dir == self.sprite_slot_view(k).head_direction() {
                    self.sprite_slot_view_mut(k).set_anim_clock(2);
                    let sfx = self.sprite_calculate_sfx_pan(k) | 0x26;

                    self.set_sound_effect_2(sfx);
                }

            }
          }
        }
    }

    pub(super) fn helmasaur_king_check_mask_damage_from_hammer(&mut self, k: usize) {
        if self.sprite_slot_view(k).c() >= 3
            || !self.game_state.player.follower_link.item_in_hand_has(10)
            || self
                .game_state
                .player
                .follower_link
                .has_disabled_oam_offsets()
        {
            return;
        }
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
        let bak = self.sprite_slot_view(k).y_low();
        self.sprite_slot_view_mut(k).add_y_low(8);
        self.sprite_setup_hit_box(k, &mut hb);
        self.sprite_slot_view_mut(k).set_y_low(bak);
        if self.check_if_hit_boxes_overlap(&hb) {
            self.sprite_slot_view_mut(k).decrement_health();
            self.set_sound_effect_2(0x21);
            let pt = self.sprite_project_speed_towards_link(k, 0x30);
            self.follower_link_state_mut()
                .set_actual_velocity_xy(pt.x, pt.y);
            self.follower_link_state_mut().set_incapacitated_timer(8);
            if self.game_state.sprites.garnish_runtime.repulsespark_timer() == 0 {
                let garnish = &mut self.game_state.sprites.garnish_runtime;
                garnish.set_repulsespark_x_lo(pt.y);
                garnish.set_repulsespark_y_lo(pt.x);
                garnish.set_repulsespark_timer(5);
            }
            self.sprite_sfx_queue_sfx2_with_pan(k, 0x5);
        }
    }

    pub(super) fn helmasaur_king_attempt_damage(&mut self, k: usize) {
        if (self.game_state.frame.frame_counter & 7) != 0 {
            return;
        }
        let link_x = self.game_state.player.follower_link.x();
        let link_y = self.game_state.player.follower_link.y();
        let cur_x = self.game_state.sprites.workspace.current_sprite_x();
        let cur_y = self.game_state.sprites.workspace.current_sprite_y();
        if link_x.wrapping_sub(cur_x).wrapping_add(36) < 72
            && link_y.wrapping_sub(cur_y).wrapping_add(40) < 64
        {
            self.sprite_attempt_damage_to_link_plus_recoil(k);
        }
    }

    pub(super) fn helmasaur_king_chip_away_at_mask(&mut self, k: usize) {
        let counter = self.sprite_slot_view(k).c().wrapping_add(7);
        self.game_state.scratch_counter.set(counter);
        self.helmasaur_king_spawn_mask_debris(k);
        self.sprite_sfx_queue_sfx2_with_pan(k, 0x1f);
    }

    pub(super) fn helmasaur_king_explode_mask(&mut self, k: usize) {
        for j in 1..16 {
            self.sprite_slot_view_mut(j).clear();
        }
        self.game_state.scratch_counter.set(7);
        loop {
            self.helmasaur_king_spawn_mask_debris(k);
            self.game_state.scratch_counter.decrement();
            if (self.game_state.scratch_counter.value() as i8) < 0 {
                break;
            }
        }
        self.sprite_sfx_queue_sfx2_with_pan(k, 0x1f);
    }

    pub(super) fn helmasaur_king_spawn_mask_debris(&mut self, k: usize) {
        if let Some((j, info)) = self.spawn_sprite_dynamically(k, 0x92) {
            let i = self.game_state.scratch_counter.value() as usize;
            self.sprite_set_x(
                j,
                info.r0_x.wrapping_add(HELMASAUR_MASK_DEBRIS_X_OFFSETS[i] as i16 as u16),
            );
            self.sprite_set_y(
                j,
                info.r2_y.wrapping_add(HELMASAUR_MASK_DEBRIS_Y_OFFSETS[i] as i16 as u16),
            );
            let tmp_counter = self.game_state.scratch_counter.value();
            let mut sprite = self.sprite_slot_view_mut(j);
            sprite.set_z(HELMASAUR_MASK_DEBRIS_Z_OFFSETS[i] as u8);
            sprite.set_x_velocity(HELMASAUR_MASK_DEBRIS_X_VELOCITIES[i] as u8);
            sprite.set_y_velocity(HELMASAUR_MASK_DEBRIS_Y_VELOCITIES[i] as u8);
            sprite.set_z_velocity(HELMASAUR_MASK_DEBRIS_Z_VELOCITIES[i] as u8);
            sprite.set_oam_flags(HELMASAUR_MASK_DEBRIS_OAM_FLAGS[i] | 13);
            sprite.set_graphics(HELMASAUR_MASK_DEBRIS_GRAPHICS[i]);
            sprite.set_c(128);
            sprite.set_flags2(0);
            sprite.set_delay_aux1(12);
            sprite.set_ignore_projectile(12);
            sprite.set_subtype(tmp_counter);
        }
    }

    pub(super) fn helmasaur_king_spit_fireball(&mut self, k: usize) {
        if let Some((j, info)) = self.spawn_sprite_dynamically(k, 0x70) {
            self.sprite_set_spawned_coordinates(j, &info);
            self.sprite_set_y(j, info.r2_y.wrapping_add(28));
            let mut sprite = self.sprite_slot_view_mut(j);
            sprite.set_delay_main(32);
            sprite.set_ignore_projectile(32);
        }
    }

    pub(super) fn helmasaur_king_draw(&mut self, k: usize) {
        self.oam_state_mut().set_current_pointer(0x89c);
        self.oam_state_mut().set_current_extended_pointer(0xa47);
        let Some(mut info) = self.sprite_prep_oam_coord_or_double_ret_for_helmasaur_king(k) else {
            return;
        };

        self.king_helmasaur_operate_tail(k, &mut info);

        self.sprite_draw_king_helmasaur_eyes(k, &info);

        self.king_helmasaur_mask(k, &mut info);

        self.sprite_draw_king_helmasaur_body(k, &mut info);

        self.sprite_draw_king_helmasaur_legs(k, &mut info);

        self.sprite_draw_king_helmasaur_mouth(k, &info);

    }

    pub(super) fn sprite_schedule_boss_for_death(&mut self, k: usize) {
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.set_state(4);
        sprite.set_a(0);
        sprite.set_delay_main(224);
    }

    pub(super) fn sprite_make_boss_explosion(&mut self, k: usize) {
        self.sprite_sfx_queue_sfx2_with_pan(k, 0x0c);
        self.sprite_make_boss_death_explosion_no_sound(k);
    }

    pub(super) fn sprite_make_boss_death_explosion_no_sound(&mut self, k: usize) {
        let mut info = crate::zelda_rtl::sprite::SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(k, 0x00, &mut info);
        if j < 0 {
            return;
        }
        self.sprite_make_boss_death_explosion_after_spawn(j as usize);
    }

    /// `Sprite_MakeBossDeathExplosion_NoSound` after its dynamic spawn
    /// selected slot `j`: the explosion's graphics request and slot setup.
    pub(super) fn sprite_make_boss_death_explosion_after_spawn(&mut self, j: usize) {
        self.set_chr_halfslot_request(11);
        {
            let mut sprite = self.sprite_slot_view_mut(j);
            sprite.set_state(4);
            sprite.set_flags2(3);
            sprite.set_oam_flags(12);
        }
        self.sprite_set_x(j, self.game_state.sprites.workspace.current_sprite_x());
        self.sprite_set_y(j, self.game_state.sprites.workspace.current_sprite_y());
        let mut sprite = self.sprite_slot_view_mut(j);
        sprite.set_delay_main(31);
        sprite.set_a(31);
        sprite.set_floor(2);
    }

    // -----------------------------------------------------------------
    // Local helper adapters that keep split-module call signatures while
    // routing through canonical helper implementations.
    // -----------------------------------------------------------------

    fn sprite_prep_oam_coord_or_double_ret_for_helmasaur_king(
        &mut self,
        k: usize,
    ) -> Option<PrepOamCoordsRet> {
        self.sprite_prep_oam_coord_or_double_ret(k)
            .map(PrepOamCoordsRet::from_tuple)
    }

}

#[cfg(test)]
#[path = "sprite_main_helmasaur_king_tests.rs"]
mod tests;
