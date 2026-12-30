//! Mothula boss, Pirogusu, Laser Eye, Stalfos Knight, Wallmaster, Big Spike, and Giant Moldorm.

use crate::zelda_rtl::sprite_main_draw::StalfosKnightPose;
use super::*;

impl ZeldaState {
    pub(in crate::zelda_rtl) fn sprite_89_mothula_beam(&mut self, k: usize) {
        // ROM $1E:BB42 JSL $06:DBF0
        self.sprite_draw_single_large(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        self.sprite_check_damage_to_link(k);
        if (self.game_state.frame.frame_counter & 1) == 0 {
            self.sprite_slot_view_mut(k).xor_oam_flags(0x80);
        }
        // ROM $1E:BB5A
        self.sprite_move_xy(k);
        // ROM $1E:BB62 -> $1E:8B2E -> $06:E496
        if self.sprite_slot_view(k).delay_main() == 0 && self.sprite_check_tile_collision(k) != 0 {
            self.sprite_slot_view_mut(k).set_state(0);
        }
        if (((k as u8) ^ self.game_state.frame.frame_counter) & 3) != 0 {
            return;
        }
        for i in (0..=14usize).rev() {
            if self.garnish_slot_view(i).is_empty() {
                let sprite = self.sprite_slot_view(k);
                let x_low = sprite.x_low();
                let x_high = sprite.x_high();
                let y_low = sprite.y_low();
                let y_high = sprite.y_high();
                let sprite_floor = sprite.floor();
                {
                    let mut garnish = self.garnish_slot_view_mut(i);
                    garnish.set_garnish_type(2);
                    garnish.set_x_low(x_low);
                    garnish.set_x_high(x_high);
                    garnish.set_y_low(y_low);
                    garnish.set_y_high(y_high);
                    garnish.set_countdown(16);
                    garnish.set_sprite(k as u8);
                    garnish.set_floor(sprite_floor);
                }
                self.game_state.sprites.garnish_runtime.set_active_type(2);
                break;
            }
        }
    }

    pub(in crate::zelda_rtl) fn sprite_94_tile(&mut self, k: usize) {
        const POSITION: u8 = 0;
        const LIFT_OFF: u8 = 1;
        const FLY_AT_LINK: u8 = 2;

        self.sprite_slot_view_mut(k).set_object_priority(0x30);
        self.flying_tile_draw(k);
        if self.sprite_return_if_paused(k) {
            return;
        }
        if self.sprite_slot_view(k).hit_timer() != 0 {
            self.sprite_94_tile_break(k);
            return;
        }
        self.sprite_slot_view_mut(k).set_ignore_projectile(1);
        match self.sprite_slot_view(k).ai_state() {
            POSITION => {
                let y = u16::from(self.sprite_slot_view(k).y_low().wrapping_add(8))
                    | (u16::from(self.sprite_slot_view(k).y_high()) << 8);
                self.dungeon_update_tile_map_with_common_tile(
                    self.sprite_get_x(k),
                    y,
                    6,
                );
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_ai_state(LIFT_OFF);
                sprite.set_delay_main(128);
            }
            LIFT_OFF => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_ai_state(FLY_AT_LINK);
                    sprite.set_delay_main(16);
                    self.sprite_apply_speed_towards_link(k, 32);
                } else {
                    if self.sprite_slot_view(k).delay_main() >= 0x40 {
                        self.sprite_slot_view_mut(k).set_z_velocity(4);
                        self.sprite_move_z(k);
                    }
                    self.sprite_94_tile_animate(k);
                }
            }
            FLY_AT_LINK => {
                self.sprite_slot_view_mut(k).set_ignore_projectile(0);
                if self.sprite_slot_view(k).delay_main() != 0
                    && (self.sprite_slot_view(k).delay_main() & 3) == 0
                {
                    self.sprite_apply_speed_towards_link(k, 32);
                }
                if !self.sprite_check_damage_to_and_from_link(k) {
                    self.sprite_move_xy(k);
                    let cy = self
                        .game_state
                        .sprites
                        .workspace
                        .current_sprite_y()
                        .wrapping_sub(u16::from(self.sprite_slot_view(k).z()));
                    self.sprite_workspace_mut().set_current_sprite_y(cy);
                    if self.sprite_check_tile_collision(k) == 0 {
                        self.sprite_94_tile_animate(k);
                        return;
                    }
                }
                self.sprite_94_tile_break(k);
            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn sprite_94_pirogusu(&mut self, k: usize) {
        const WAIT: u8 = 0;
        const SURFACE: u8 = 1;
        const SWIM: u8 = 2;
        const ATTACK: u8 = 3;

        if self.sprite_slot_view(k).e() != 0 {
            self.sprite_94_tile(k);
            return;
        }
        self.sprite_slot_view_mut(k).or_object_priority(0x30);
        self.pirogusu_draw(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        match self.sprite_slot_view(k).ai_state() {
            WAIT => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_ai_state(SURFACE);
                    sprite.set_delay_main(31);
                }
                let projectile_flag = self.sprite_slot_view(k).delay_main();
                self.sprite_slot_view_mut(k).set_ignore_projectile(projectile_flag);
                let value =
                    PIROGUSU_DIRECTION_LOOKUP[self.sprite_slot_view(k).direction() as usize];
                self.sprite_slot_view_mut(k).set_a(value);
            }
            SURFACE => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_ai_state(SWIM);
                    sprite.set_delay_main(32);
                    sprite.set_ignore_projectile(0);
                    self.sprite_zero_velocity_xy(k);
                } else {
                    let j = self.sprite_slot_view(k).direction() as usize;
                    let idx =
                        ((self.sprite_slot_view(k).delay_main() >> 3) & 1) as usize | (j << 1);
                    self.sprite_slot_view_mut(k)
                        .set_a(PIROGUSU_GRAPHICS_LOOKUP[idx]);
                    self.sprite_slot_view_mut(k)
                        .set_x_velocity(PIROGUSU_AXIS_VELOCITIES[j + 2] as u8);
                    self.sprite_slot_view_mut(k)
                        .set_y_velocity(PIROGUSU_AXIS_VELOCITIES[j] as u8);
                    self.sprite_move_xy(k);
                }
            }
            SWIM => {
                self.sprite_check_damage_to_and_from_link(k);
                self.sprite_move_xy(k);
                let j = self.sprite_slot_view(k).direction() as usize;
                let value = self
                    .sprite_slot_view(k)
                    .x_velocity()
                    .wrapping_add(PIROGUSU_COLLISION_AXIS_VELOCITIES[j] as u8);
                self.sprite_slot_view_mut(k).set_x_velocity(value);
                let value = self
                    .sprite_slot_view(k)
                    .y_velocity()
                    .wrapping_add(PIROGUSU_COLLISION_AXIS_VELOCITIES[j + 2] as u8);
                self.sprite_slot_view_mut(k).set_y_velocity(value);
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.sprite_spawn_small_splash(k);
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_delay_aux1(16);
                    sprite.set_ai_state(ATTACK);
                }
                let idx = ((self.game_state.frame.frame_counter >> 2) & 1) as usize | (j << 1);
                self.sprite_slot_view_mut(k)
                    .set_a(PIROGUSU_ANIMATION_STATE_LOOKUP[idx]);
            }
            ATTACK => {
                if self.sprite_return_if_recoiling(k) {
                    return;
                }
                self.sprite_check_damage_to_and_from_link(k);
                let j = self.sprite_slot_view(k).direction() as usize;
                let idx = ((self.game_state.frame.frame_counter >> 2) & 1) as usize | (j << 1);
                self.sprite_slot_view_mut(k)
                    .set_a(PIROGUSU_ANIMATION_STATE_LOOKUP[idx].wrapping_add(8));
                if self.sprite_slot_view(k).delay_aux1() == 0 {
                    self.pirogusu_spawn_splash(k);
                    self.sprite_move_xy(k);
                    if (self.sprite_check_tile_collision(k) & 15) != 0 {
                        let rnd = self.get_random_number() & 1;
                        self.sprite_slot_view_mut(k)
                            .set_direction(PIROGUSU_DIRECTIONS[(j << 1) | rnd as usize]);
                    }
                    let j = self.sprite_slot_view(k).direction() as usize;
                    self.sprite_slot_view_mut(k)
                        .set_x_velocity(PIROGUSU_FAST_AXIS_VELOCITIES[j] as u8);
                    self.sprite_slot_view_mut(k)
                        .set_y_velocity(PIROGUSU_FAST_AXIS_VELOCITIES[j + 2] as u8);
                }
            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn sprite_laser_beam(&mut self, k: usize) {
        // $1E:A462..A487: complete self caller, excluding all children.

        // ROM $1E:A462
        self.sprite_draw_single_small(k);

        if self.sprite_return_if_inactive(k) {
            return;
        }

        self.laser_beam_build_up_garnish(k);

        // ROM $1E:A46C
        self.sprite_move_xy(k);

        // ROM $1E:A46F
        self.sprite_check_damage_same_layer_long_marked(k);

        if self.sprite_slot_view(k).delay_main() != 0 {
        } else {
            let collision = self.sprite_check_tile_collision(k);

            if collision != 0 {
                self.sprite_slot_view_mut(k).set_state(0);
                self.sprite_sfx_queue_sfx3_with_pan(k, 0x26);
            }

        }

    }

    pub(in crate::zelda_rtl) fn laser_eye_reconnaissance(&mut self, k: usize) {
        // $1E:A55E..A5AF: complete state-zero body; no drawing/caller work.

        let facing = self.game_state.player.follower_link.facing_index() & 3;
        if self.sprite_slot_view(k).head_direction() == 0
            && self.sprite_slot_view(k).direction() != LASER_EYE_DIRECTIONS[facing]
        {
            self.sprite_slot_view_mut(k).set_graphics(0);
        } else {
            let j = if self.sprite_slot_view(k).direction() < 2 {
                self.game_state
                    .player
                    .follower_link
                    .y()
                    .wrapping_sub(self.game_state.sprites.workspace.current_sprite_y())
            } else {
                self.game_state
                    .player
                    .follower_link
                    .x()
                    .wrapping_sub(self.game_state.sprites.workspace.current_sprite_x())
            };

            if j.wrapping_add(16) < 32 {

                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_delay_main(32);
                sprite.set_ai_state(1);
            } else {
                self.sprite_slot_view_mut(k).set_graphics(0);
            }
        }
    }

    pub(in crate::zelda_rtl) fn sprite_95_laser_eye_left(&mut self, k: usize) {
        if self.sprite_95_laser_eye_until_draw_prologue(k) {
            self.sprite_95_laser_eye_after_draw_prologue(k);
        }
    }

    /// `Sprite_95_LaserEyeLeft` through `LaserEye_Draw`'s prologue stores;
    /// returns `false` when the slot ran the beam variant instead.
    pub(in crate::zelda_rtl) fn sprite_95_laser_eye_until_draw_prologue(&mut self, k: usize) -> bool {
        if self.sprite_slot_view(k).a() != 0 {
            self.sprite_laser_beam(k);
            return false;
        }
        self.laser_eye_draw_prologue(k);
        true
    }

    /// `Sprite_95_LaserEyeLeft` from `LaserEye_Draw`'s `Sprite_DrawMultiple`.
    pub(in crate::zelda_rtl) fn sprite_95_laser_eye_after_draw_prologue(&mut self, k: usize) {
        const SCAN: u8 = 0;
        const FIRE_BEAM: u8 = 1;

        self.laser_eye_draw_multiple(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        match self.sprite_slot_view(k).ai_state() {
            SCAN => self.laser_eye_reconnaissance(k),
            FIRE_BEAM => {
                self.sprite_slot_view_mut(k).set_graphics(1);
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.sprite_slot_view_mut(k).set_ai_state(SCAN);
                    self.laser_eye_fire_beam(k);
                    self.sprite_slot_view_mut(k).set_delay_aux4(12);
                }
            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn sprite_91_stalfos_knight(&mut self, k: usize) {
        const WAIT_FOR_LINK: u8 = 0;
        const DROP: u8 = 1;
        const STAND: u8 = 2;
        const TRACK_LINK: u8 = 3;
        const WIND_UP: u8 = 4;
        const JUMP: u8 = 5;
        const CRUMBLE: u8 = 6;
        const REASSEMBLE: u8 = 7;

        if self.sprite_slot_view(k).ai_state() == WAIT_FOR_LINK {
            let _ = self.sprite_prep_oam_coord_or_double_ret(k);
        } else {
            self.stalfos_knight_draw(k);
        }
        if self.sprite_return_if_inactive(k) {
            return;
        }
        if (self.sprite_slot_view(k).hit_timer() & 127) == 1 {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_hit_timer(0);
            sprite.set_ai_state(CRUMBLE);
            sprite.set_delay_main(255);
            sprite.set_x_velocity(0);
            sprite.set_y_velocity(0);
            self.game_state
                .sprites
                .enemy_damage_subclasses
                .set_entry(0x918, 2);
        }
        if self.sprite_return_if_recoiling(k) {
            return;
        }
        match self.sprite_slot_view(k).ai_state() {
            WAIT_FOR_LINK => {
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_flags4(9);
                sprite.set_ignore_projectile(9);
                let bak0 = self.sprite_slot_view(k).flags2();
                self.sprite_slot_view_mut(k).or_flags2(128);
                let flag = self.sprite_check_damage_to_link(k);
                self.sprite_slot_view_mut(k).set_flags2(bak0);
                if flag {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_z(144);
                    sprite.set_ai_state(DROP);
                    sprite.set_head_direction(2);
                    sprite.set_pose(StalfosKnightPose::SwordDiagonal);
                    self.sprite_sfx_queue_sfx2_with_pan(k, 0x20);
                }
            }
            DROP => {
                let old_z = self.sprite_slot_view(k).z();
                self.sprite_move_z(k);
                if !sign8(self.sprite_slot_view(k).z_velocity().wrapping_add(64)) {
                    self.sprite_slot_view_mut(k).subtract_z_velocity(3);
                }
                if sign8(old_z ^ self.sprite_slot_view(k).z())
                    && sign8(self.sprite_slot_view(k).z())
                {
                    self.stalfos_knight_set_to_ground(k);
                }
            }
            STAND => {
                self.game_state
                .sprites
                .enemy_damage_subclasses
                .set_entry(0x918, 0);
                self.sprite_check_damage_to_and_from_link(k);
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.sprite_slot_view_mut(k).set_ai_state(TRACK_LINK);
                    let next_b = self.get_random_number() & 63;
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_b(next_b);
                    sprite.set_delay_main(127);
                } else {
                    let gfx = STALFOS_KNIGHT_CASE2_GRAPHICS
                        [(self.sprite_slot_view(k).delay_main() >> 5) as usize];
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_c(gfx.index());
                    sprite.set_pose(gfx);
                    sprite.set_head_direction(2);
                }
            }
            TRACK_LINK => {
                self.sprite_check_damage_to_and_from_link(k);
                if self.sprite_slot_view(k).delay_main() == self.sprite_slot_view(k).b() {
                    let head_direction = self.sprite_is_right_of_link(k).a;
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_head_direction(head_direction);
                    sprite.set_ai_state(WIND_UP);
                    sprite.set_delay_main(32);
                } else {
                    let value = STALFOS_KNIGHT_CASE2_DIRECTIONS
                        [(self.sprite_slot_view(k).delay_main() >> 3) as usize];
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_head_direction(value);
                    sprite.set_c(0);
                    sprite.set_pose(StalfosKnightPose::SwordUp);
                }
            }
            WIND_UP => {
                self.sprite_check_damage_to_and_from_link(k);
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_ai_state(JUMP);
                    sprite.set_delay_main(255);
                    sprite.set_delay_aux1(32);
                }
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_c(1);
                sprite.set_pose(StalfosKnightPose::SwordOut);
            }
            JUMP => {
                self.sprite_check_damage_to_and_from_link(k);
                if self.sprite_slot_view(k).delay_aux1() == 0 {
                    self.sprite_move_xyz(k);
                    self.sprite_check_tile_collision(k);
                    if !sign8(self.sprite_slot_view(k).z_velocity().wrapping_add(64)) {
                        self.sprite_slot_view_mut(k).subtract_z_velocity(2);
                    }
                    if sign8(self.sprite_slot_view(k).z().wrapping_sub(1)) {
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.set_z(0);
                        sprite.set_z_velocity(0);
                        if self.sprite_slot_view(k).delay_main() == 0 {
                            self.stalfos_knight_set_to_ground(k);
                            return;
                        }
                        self.sprite_slot_view_mut(k).set_delay_aux1(16);
                    }
                    let value = if sign8(self.sprite_slot_view(k).z_velocity().wrapping_sub(24)) {
                        StalfosKnightPose::SwordDiagonal
                    } else {
                        StalfosKnightPose::SwordUp
                    };
                    self.sprite_slot_view_mut(k).set_pose(value);
                } else {
                    if self.sprite_slot_view(k).delay_aux1() == 1 {
                        self.sprite_slot_view_mut(k).set_z_velocity(48);
                        self.sprite_apply_speed_towards_link(k, 16);
                        let head_direction = self.sprite_is_right_of_link(k).a;
                        self.sprite_slot_view_mut(k).set_head_direction(head_direction);
                        self.sprite_sfx_queue_sfx3_with_pan(k, 0x13);
                    }
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_c(1);
                    sprite.set_pose(StalfosKnightPose::SwordOut);
                }
            }
            CRUMBLE => {
                self.stalfos_knight_crumble(k);
            }
            REASSEMBLE => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.stalfos_knight_set_to_ground(k);
                } else {
                    let value = STALFOS_KNIGHT_CASE7_GRAPHICS
                        [((self.sprite_slot_view(k).delay_main() >> 2) & 1) as usize];
                    self.sprite_slot_view_mut(k).set_pose(value);
                }
            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn stalfos_knight_crumble(&mut self, k: usize) {
        self.sprite_move_xyz(k);

        self.sprite_check_tile_collision(k);

        if !sign8(self.sprite_slot_view(k).z_velocity().wrapping_add(64)) {
            self.sprite_slot_view_mut(k).subtract_z_velocity(2);
        }

        if sign8(self.sprite_slot_view(k).z().wrapping_sub(1)) {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_z(0);
            sprite.set_z_velocity(0);
        }

        let j = self.sprite_slot_view(k).delay_main();
        if j == 0 {
            let random = self.get_random_number();

            if (random & 1) != 0 {
                self.stalfos_knight_set_to_ground(k);
            } else {
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_ai_state(7);
                sprite.set_delay_main(80);
            }
        } else {
            if j >= 224
                && (j & 3) == 0 {
                    self.sprite_sfx_queue_sfx3_with_pan(k, 0x14);
                }

            self.sprite_slot_view_mut(k)
                .set_c(STALFOS_KNIGHT_CASE6_STATES[(j >> 3) as usize]);
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_pose(StalfosKnightPose::CrumbleStart);
            sprite.set_head_direction(2);
        }
    }

    pub(in crate::zelda_rtl) fn sprite_90_wallmaster(&mut self, k: usize) {
        match self.sprite_90_wallmaster_through_send_decision(k) {
            WallmasterMainPrefixOutcome::Return => return,
            WallmasterMainPrefixOutcome::SendPlayer => {
                self.wall_master_send_player_to_last_entrance();
                self.link_initialize();
                return;
            }
            WallmasterMainPrefixOutcome::Continue => {}
        }
        self.sprite_90_wallmaster_after_send_decision(k);
    }

    pub(in crate::zelda_rtl) fn sprite_90_wallmaster_through_send_decision(
        &mut self,
        k: usize,
    ) -> WallmasterMainPrefixOutcome {
        self.sprite_slot_view_mut(k).or_object_priority(0x30);
        self.wall_master_draw(k);
        if self.sprite_slot_view(k).state() != 9 {
            self.follower_link_state_mut().clear_immobilized();
            self.follower_link_state_mut()
                .clear_sprite_damage_disable_timer();
        }
        if self.sprite_return_if_inactive(k) {
            return WallmasterMainPrefixOutcome::Return;
        }
        if self.sprite_slot_view(k).a() != 0 {
            let link_x = self.sprite_get_x(k);
            let link_y = self
                .sprite_get_y(k)
                .wrapping_sub(u16::from(self.sprite_slot_view(k).z()))
                .wrapping_add(3);
            self.follower_link_state_mut().set_x(link_x);
            self.follower_link_state_mut().set_y(link_y);
            self.follower_link_state_mut().immobilize();
            self.follower_link_state_mut()
                .set_sprite_damage_disable_timer(1);
            self.follower_link_state_mut().set_incapacitated_timer(0);
            self.follower_link_state_mut().set_actual_velocity_xy(0, 0);
            self.follower_link_state_mut().clear_movement_velocity();
            if link_y
                .wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_v_copy2())
                .wrapping_sub(16)
                >= 0x100
            {
                self.follower_link_state_mut().clear_immobilized();
                self.follower_link_state_mut()
                    .clear_sprite_damage_disable_timer();
                return WallmasterMainPrefixOutcome::SendPlayer;
            }
        } else {
            self.sprite_check_damage_from_link(k);
        }
        WallmasterMainPrefixOutcome::Continue
    }

    pub(in crate::zelda_rtl) fn sprite_90_wallmaster_after_send_decision(&mut self, k: usize) {
        const DROP: u8 = 0;
        const GRAB: u8 = 1;
        const RISE: u8 = 2;

        match self.sprite_slot_view(k).ai_state() {
            DROP => {
                let old_z = self.sprite_slot_view(k).z();
                self.sprite_move_z(k);
                if !sign8(self.sprite_slot_view(k).z_velocity().wrapping_add(64)) {
                    self.sprite_slot_view_mut(k).subtract_z_velocity(3);
                }
                if sign8(old_z ^ self.sprite_slot_view(k).z())
                    && sign8(self.sprite_slot_view(k).z())
                {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_ai_state(GRAB);
                    sprite.set_z(0);
                    sprite.set_z_velocity(0);
                    sprite.set_delay_main(63);
                }
            }
            GRAB => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.sprite_slot_view_mut(k).set_ai_state(RISE);
                }
                let value = if (self.sprite_slot_view(k).delay_main() & 0x20) != 0 {
                    0
                } else {
                    1
                };
                self.sprite_slot_view_mut(k).set_graphics(value);
                if self.sprite_check_damage_to_link(k) {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_a(1);
                    sprite.set_flags3(64);
                    self.sprite_sfx_queue_sfx3_with_pan(k, 0x2a);
                }
            }
            RISE => {
                let old_z = self.sprite_slot_view(k).z();
                self.sprite_move_z(k);
                if sign8(self.sprite_slot_view(k).z_velocity().wrapping_sub(64)) {
                    self.sprite_slot_view_mut(k).add_z_velocity(2);
                }
                if sign8(old_z ^ self.sprite_slot_view(k).z())
                    && !sign8(self.sprite_slot_view(k).z())
                {
                    self.sprite_slot_view_mut(k).set_state(0);
                }
            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn sprite_8_a_spike_block(&mut self, k: usize) {
        if self.sprite_slot_view(k).e() == 0 {
            // ROM $1E:BCED, $1E:BD29 JSL $06:DBF0
            self.sprite_draw_single_large(k);

            if self.sprite_return_if_inactive(k) {
                return;
            }

            // $1E:BCF4 enters $1E:C267; complete two-call body.
            self.sprite_check_damage_to_and_from_link(k);

            // ROM $1E:BCF7, $1E:BDAE, $1E:BDE4
            self.sprite_move_xy(k);

            // ROM $1E:BCFA -> $1E:8B2E, $1E:BDBA -> $1E:8B2E -> $06:E496
            self.sprite_check_tile_collision(k);

            let reverse = if self.sprite_slot_view(k).delay_main() != 0 {  false }
                else {
                    let statue = self.spike_block_check_statue_collision(k);

                    if !statue {  true }
                    else {
                        self.sprite_slot_view(k).wall_collision() & 0x0f != 0
                    }
                };
            if reverse {
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_delay_main(4);
                sprite.set_x_velocity((0u8).wrapping_sub(sprite.view().x_velocity()));
                self.sprite_sfx_queue_sfx2_with_pan(k, 0x05);
            }

            return;
        }

        self.oam_allocate_from_region_b(4);

        // ROM $1E:BCED, $1E:BD29 JSL $06:DBF0
        self.sprite_draw_single_large(k);

        if self.sprite_return_if_inactive(k) {
            return;
        }

        // $1E:BD30 enters $1E:C267; complete two-call body.
        self.sprite_check_damage_to_and_from_link(k);

        if self.sprite_slot_view(k).ai_state() == 0 {
            self.dungeon_update_tile_map_with_common_tile(
                self.sprite_get_x(k),
                self.sprite_get_y(k),
                0,
            );

            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_ai_state(1);
            sprite.set_delay_main(64);
            sprite.set_delay_aux1(105);
        } else if self.sprite_slot_view(k).delay_main() != 0 {
            if self.sprite_slot_view(k).delay_main() == 1 {
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_x_low(sprite.view().a());
                sprite.set_y_low(sprite.view().b());
            } else {
                let value = if ((self.sprite_slot_view(k).delay_main() >> 1) & 1) != 0 {
                    (-8i8) as u8
                } else {
                    8
                };
                self.sprite_slot_view_mut(k).set_x_velocity(value);
                self.sprite_move_x(k);

                self.sprite_slot_view_mut(k).set_x_velocity(0);
            }
        } else if self.sprite_slot_view(k).ai_state() == 1 {
            let j = self.sprite_slot_view(k).direction() as usize;
            if self.sprite_slot_view(k).x_velocity()
                != SPIKE_BLOCK_ATTACK_X_VELOCITY_TARGETS[j] as u8
            {
                let value = self
                    .sprite_slot_view(k)
                    .x_velocity()
                    .wrapping_add(SPIKE_BLOCK_ATTACK_X_VELOCITY_DELTAS[j] as u8);
                self.sprite_slot_view_mut(k).set_x_velocity(value);
            }

            if self.sprite_slot_view(k).y_velocity()
                != SPIKE_BLOCK_ATTACK_Y_VELOCITY_TARGETS[j] as u8
            {
                let value = self
                    .sprite_slot_view(k)
                    .y_velocity()
                    .wrapping_add(SPIKE_BLOCK_ATTACK_Y_VELOCITY_DELTAS[j] as u8);
                self.sprite_slot_view_mut(k).set_y_velocity(value);
            }

            // ROM $1E:BCF7, $1E:BDAE, $1E:BDE4
            self.sprite_move_xy(k);

            if self.sprite_slot_view(k).delay_aux1() == 0 {
                self.sprite_get16_bit_coords(k);

                // ROM $1E:BCFA -> $1E:8B2E, $1E:BDBA -> $1E:8B2E -> $06:E496
                let collision = self.sprite_check_tile_collision(k);

                if collision != 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_ai_state(2);
                    sprite.set_delay_aux1(64);
                }
            }

        } else if self.sprite_slot_view(k).delay_aux1() == 0 {
            let j = self.sprite_slot_view(k).direction() as usize;
            self.sprite_slot_view_mut(k)
                .set_x_velocity(SPIKE_BLOCK_RETURN_X_VELOCITIES[j] as u8);
            self.sprite_slot_view_mut(k)
                .set_y_velocity(SPIKE_BLOCK_RETURN_Y_VELOCITIES[j] as u8);
            // ROM $1E:BCF7, $1E:BDAE, $1E:BDE4
            self.sprite_move_xy(k);

            if self.sprite_slot_view(k).x_low() != self.sprite_slot_view(k).a() {  }
            else {  if self.sprite_slot_view(k).y_low() != self.sprite_slot_view(k).b() {  } }
            if self.sprite_slot_view(k).x_low() == self.sprite_slot_view(k).a()
                && self.sprite_slot_view(k).y_low() == self.sprite_slot_view(k).b()
            {
                self.sprite_slot_view_mut(k).set_state(0);
                self.dungeon_update_tile_map_with_common_tile(
                    self.sprite_get_x(k),
                    self.sprite_get_y(k),
                    2,
                );
            }

        }
    }

    pub(in crate::zelda_rtl) fn sprite_7_d_big_spike(&mut self, k: usize) {
        self.spike_trap_draw(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        self.sprite_check_damage_to_and_from_link(k);
        if self.sprite_slot_view(k).ai_state() == 0 {
            let (direction, pt) = self.sprite_direction_and_offset_to_face_link(k);
            let j = usize::from(direction);
            self.sprite_slot_view_mut(k).set_direction(j as u8);
            if pt.x.wrapping_add(16) < 32 || pt.y.wrapping_add(16) < 32 {
                self.sprite_slot_view_mut(k)
                    .set_delay_main(BIG_SPIKE_ATTACK_DELAYS[j]);
                self.sprite_slot_view_mut(k).set_ai_state(1);
                self.sprite_slot_view_mut(k)
                    .set_x_velocity(BIG_SPIKE_ATTACK_X_VELOCITIES[j] as u8);
                self.sprite_slot_view_mut(k)
                    .set_y_velocity(BIG_SPIKE_ATTACK_Y_VELOCITIES[j] as u8);
            }
        } else if self.sprite_slot_view(k).ai_state() == 1 {
            // ROM $1E:CF9E -> $1E:8B2E -> $06:E496
            if self.sprite_check_tile_collision(k) != 0
                || self.sprite_slot_view(k).delay_main() == 0
            {
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_ai_state(2);
                sprite.set_delay_main(96);
            }
            // ROM $1E:CFB0, $1E:CFC8
            self.sprite_move_xy(k);
        } else if self.sprite_slot_view(k).delay_main() == 0 {
            let j = usize::from(self.sprite_slot_view(k).direction());
            self.sprite_slot_view_mut(k)
                .set_x_velocity(BIG_SPIKE_RETURN_X_VELOCITIES[j] as u8);
            self.sprite_slot_view_mut(k)
                .set_y_velocity(BIG_SPIKE_RETURN_Y_VELOCITIES[j] as u8);
            // ROM $1E:CFB0, $1E:CFC8
            self.sprite_move_xy(k);
            if self.sprite_slot_view(k).x_low() == self.sprite_slot_view(k).a()
                && self.sprite_slot_view(k).y_low() == self.sprite_slot_view(k).c()
            {
                self.sprite_slot_view_mut(k).set_ai_state(0);
            }
        }
    }

    pub(in crate::zelda_rtl) fn sprite_88_mothula(&mut self, k: usize) {
        if self
            .game_state
            .enhanced_features
            .has(FEATURE_MISC_BUG_FIXES_MOTHULA)
        {
            let damage_data = &mut self.game_state.sprites.enemy_damage_subclasses;
            damage_data.set_entry(0x884, 1);
            damage_data.set_entry(0x885, 1);
        }
        self.mothula_main(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        self.mothula_handle_spikes(k);
    }

    pub(super) fn mothula_draw(&mut self, k: usize) {
        self.oam_state_mut().set_current_pointer(0x920);
        self.oam_state_mut().set_current_extended_pointer(0xa68);
        let g = self.sprite_slot_view(k).graphics() as usize;
        let info = self.sprite_draw_multiple(k, MOTHULA_DRAW_FRAMES[g]);
        let (info_x, info_y) = (info.x, info.y);
        if self.sprite_slot_view(k).pause() != 0 {
            return;
        }
        let info_y = info_y.wrapping_add(self.sprite_slot_view(k).z() as u16);
        let oam_base = self.game_state.oam.current_pointer_usize();
        for step in 0..=8 {
            let i = 8 - step;
            let oam = oam_base + (10 + step) * 4;
            let x = info_x.wrapping_add(MOTHULA_DRAW_X_OFFSETS[g * 9 + i] as i16 as u16);
            let y = info_y.wrapping_add(16);
            self.set_oam_helper0_at(oam, x, y, 0x6c, 0x24, 2);
        }
    }

    pub(in crate::zelda_rtl) fn mothula_main(&mut self, k: usize) {
        const WAIT: u8 = 0;
        const LIFT_OFF: u8 = 1;
        const FLAP_WINGS: u8 = 2;
        const ATTACK: u8 = 3;

        // ROM $1AFDB0 JSR $1A:FDB5 THROUGH $1A:FDAD
        self.mothula_draw_marked(k);
        if self.sprite_slot_view(k).state() == 11 {
            self.sprite_slot_view_mut(k).set_ai_state(WAIT);
        }
        if self.sprite_return_if_inactive(k) {
            return;
        }
        self.sprite_slot_view_mut(k).set_flags3(0);
        if self.sprite_slot_view(k).delay_aux3() != 0 {
            self.sprite_slot_view_mut(k).set_flags3(64);
        }
        if (self.sprite_slot_view(k).f() & 127) == 6 {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_f(0);
            sprite.set_delay_aux3(32);
            sprite.set_ai_state(FLAP_WINGS);
            sprite.set_delay_main(0);
            sprite.set_g(64);
        }
        if self.sprite_return_if_recoiling(k) {
            return;
        }
        match self.sprite_slot_view(k).ai_state() {
            WAIT => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.sprite_slot_view_mut(k).set_ai_state(LIFT_OFF);
                }
            }
            LIFT_OFF => {
                self.sprite_slot_view_mut(k).set_z_velocity(8);
                self.sprite_move_z(k);
                self.sprite_slot_view_mut(k).set_z_velocity(0);
                if self.sprite_slot_view(k).z() >= 24 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_g(128);
                    sprite.set_ai_state(FLAP_WINGS);
                    sprite.set_ignore_projectile(0);
                    sprite.set_delay_main(64);
                }
                self.mothula_flap_wings(k);
            }
            FLAP_WINGS => {
                if self.sprite_slot_view(k).g() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_delay_main(63);
                    sprite.set_ai_state(ATTACK);
                    return;
                }
                self.sprite_slot_view_mut(k).decrement_g();
                self.mothula_flap_wings(k);
                let j = (self.sprite_slot_view(k).a() & 1) as usize;
                // sprite_z_vel[k] += j ? -1 : 1
                let delta: i8 = if j != 0 { -1 } else { 1 };
                let value = self
                    .sprite_slot_view(k)
                    .z_velocity()
                    .wrapping_add(delta as u8);
                self.sprite_slot_view_mut(k).set_z_velocity(value);
                // limit = (uint8)(j ? -16 : 16)
                let limit: u8 = if j != 0 { (-16i8) as u8 } else { 16 };
                if self.sprite_slot_view(k).z_velocity() == limit {
                    self.sprite_slot_view_mut(k).add_a(1);
                }
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.sprite_slot_view_mut(k).add_c(1);
                    if self.sprite_slot_view(k).c() == 7 {
                        self.sprite_slot_view_mut(k).set_c(0);
                        self.sprite_apply_speed_towards_link(k, 32);
                        self.sprite_slot_view_mut(k).set_delay_main(128);
                    } else {
                        let j2 = (self.get_random_number() & 7) as usize;
                        self.sprite_slot_view_mut(k)
                            .set_x_velocity(MOTHULA_AXIS_VELOCITIES[j2 + 2] as u8);
                        self.sprite_slot_view_mut(k)
                            .set_y_velocity(MOTHULA_AXIS_VELOCITIES[j2] as u8);
                        // ROM Mothula_Main $1E:BF66: `JSL GetRandomNumber : AND : ADC` consumes the RNG carry-out (the C port drops it).
                        let delay = self.get_random_number_with_carry().masked_adc(31, 64);
                        self.sprite_slot_view_mut(k).set_delay_main(delay);
                    }
                }
                if self.sprite_slot_view(k).wall_collision() == 0 {
                    self.sprite_move_xy(k);
                }
                self.sprite_move_z(k);
                if self.sprite_check_tile_collision(k) != 0 {
                    self.sprite_slot_view_mut(k).set_delay_main(0);
                }
                self.sprite_check_damage_to_and_from_link(k);
                self.sprite_slot_view_mut(k).add_subtype2(2);
            }
            ATTACK => {
                self.sprite_check_damage_to_and_from_link(k);
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.sprite_slot_view_mut(k).decrement_ai_state();
                    let next_g = (self.get_random_number() & 31) | 64;
                    self.sprite_slot_view_mut(k).set_g(next_g);
                } else {
                    if self.sprite_slot_view(k).delay_main() == 0x20 {
                        self.mothula_spawn_beams(k);
                    }
                    self.mothula_flap_wings(k);
                }
            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn mothula_flap_wings(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).increment_subtype2();
        let j = ((self.sprite_slot_view(k).subtype2() >> 2) & 3) as usize;
        if j == 0 {
            self.sprite_sfx_queue_sfx3_with_pan(k, 0x2);
        }
        self.sprite_slot_view_mut(k)
            .set_graphics(MOTHULA_WING_FLAP_GRAPHICS[j]);
    }

    pub(in crate::zelda_rtl) fn mothula_spawn_beams(&mut self, k: usize) {
        self.sprite_sfx_queue_sfx3_with_pan(k, 0x36);
        for i in (0..=2usize).rev() {
            if let Some((j, info)) = self.spawn_sprite_dynamically(k, 0x89)
            {
                self.sprite_set_spawned_coordinates(j, &info);
                self.sprite_slot_view_mut(j)
                    .set_y_low((info.r2_y as u8).wrapping_sub(info.r4_z).wrapping_add(3));
                let mut slot = self.sprite_slot_view_mut(j);
                slot.set_delay_main(16);
                slot.set_ignore_projectile(16);
                self.sprite_slot_view_mut(j)
                    .set_x_low((info.r0_x as u8).wrapping_add(MOTHULA_BEAM_X_VELOCITIES[i] as u8));
                self.sprite_slot_view_mut(j)
                    .set_x_velocity(MOTHULA_BEAM_X_VELOCITIES[i] as u8);
                self.sprite_slot_view_mut(j)
                    .set_y_velocity(MOTHULA_BEAM_Y_VELOCITIES[i] as u8);
                self.sprite_slot_view_mut(j).set_z(0);
            }
        }
        self.game_state.scratch_counter.set(0xff);
    }

    pub(in crate::zelda_rtl) fn mothula_handle_spikes(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).decrement_head_direction();
        if self.sprite_slot_view(k).head_direction() != 0 {
            return;
        }
        self.sprite_slot_view_mut(k).set_head_direction(0x40);
        let Some((j, _info)) = self.spawn_sprite_dynamically(k, 0x8a)
        else {
            return;
        };
        let mut i = (self.get_random_number() & 0x1f) as usize;
        if i >= 30 {
            i -= 30;
        }
        self.sprite_slot_view_mut(j).set_a(MOTHULA_SPIKE_X_LOW[i]);
        self.sprite_slot_view_mut(j)
            .set_x_low(MOTHULA_SPIKE_X_LOW[i]);
        self.sprite_slot_view_mut(j)
            .set_b(MOTHULA_SPIKE_Y_LOW[i].wrapping_sub(1));
        self.sprite_slot_view_mut(j)
            .set_y_low(MOTHULA_SPIKE_Y_LOW[i].wrapping_sub(1));
        self.sprite_slot_view_mut(j)
            .set_direction(MOTHULA_SPIKE_DIRECTIONS[i]);
        self.sprite_slot_view_mut(j).set_e(1);
        let value = self
            .game_state
            .sprites
            .workspace
            .room_origin_x_high()
            .wrapping_add(1);
        self.sprite_slot_view_mut(j).set_x_high(value);
        let value = self
            .game_state
            .sprites
            .workspace
            .room_origin_y_high()
            .wrapping_add(1);
        let mut slot = self.sprite_slot_view_mut(j);
        slot.set_y_high(value);
        slot.set_x_velocity(1);
        self.sprite_get16_bit_coords(j);
        // ROM $1E:C0E0
        self.sprite_check_tile_collision(j);
        let mut slot = self.sprite_slot_view_mut(j);
        slot.set_x_velocity(0);
        slot.set_x_low(slot.view().a());
        slot.set_y_low(slot.view().b());
        if self.sprite_slot_view(j).wall_collision() == 0 {
            self.sprite_slot_view_mut(j).set_state(0);
            self.sprite_slot_view_mut(k).set_head_direction(1);
        }
    }

    pub(in crate::zelda_rtl) fn sprite_53_armos_knight(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).or_object_priority(0x30);
        self.armos_knight_draw(k);
        if self.sprite_return_if_paused(k) {
            return;
        }
        if self.sprite_slot_view(k).state() != 9 {
            if self.sprite_slot_view(k).delay_main() != 0 {
                let value = ARMOS_KNIGHT_WAKE_GRAPHICS
                    [(self.sprite_slot_view(k).delay_main() >> 3) as usize];
                self.sprite_slot_view_mut(k).set_graphics(value);
                return;
            }
            if self
                .sprite_workspace_mut()
                .decrement_armos_knight_remaining_count()
                == 1
            {
                for j in (0..=5usize).rev() {
                    let mut slot = self.sprite_slot_view_mut(j);
                    slot.set_health(48);
                    slot.set_x_velocity(0);
                    slot.set_y_velocity(0);
                    slot.set_z_velocity(0);
                }
            }
            self.sprite_slot_view_mut(k).set_state(0);
            if self.sprite_check_if_screen_is_clear() {
                let mut info = SpriteSpawnInfo::default();
                let j = self.sprite_spawn_dynamically(k, 0xea, &mut info);
                if j >= 0 {
                    let ju = j as usize;
                    self.sprite_set_spawned_coordinates(ju, &info);
                    let mut slot = self.sprite_slot_view_mut(ju);
                    slot.set_z_velocity(32);
                    slot.set_a(1);
                }
            }
            return;
        }

        // ROM $05:A098
        self.sprite_move_xy(k);
        self.sprite_move_z(k);
        self.sprite_slot_view_mut(k).subtract_z_velocity(4);
        if sign8(self.sprite_slot_view(k).z()) {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_z_velocity(0);
            sprite.set_z(0);
            if self
                .game_state
                .sprites
                .workspace
                .armos_knight_remaining_count()
                != 1
                && self.sprite_slot_view(k).a() != 0
            {
                self.sprite_slot_view_mut(k).set_z_velocity(48);
                self.sprite_sfx_queue_sfx3_with_pan(k, 0x16);
            }
        }
        if self.sprite_slot_view(k).f() != 0 {
            self.sprite_zero_velocity_xy(k);
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_ai_state(0);
            sprite.set_g(0);
        }
        if self.sprite_return_if_recoiling(k) {
            return;
        }

        if self.sprite_slot_view(k).a() == 0 {
            if self.sprite_slot_view(k).delay_main() == 0 {
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.add_a(1);
                sprite.set_flags2((sprite.view().flags2() & 0x7f).wrapping_sub(2));
                sprite.and_deflection_bits(!4);
                sprite.and_flags3(!0x40);
            } else {
                if self.sprite_slot_view(k).delay_main() == 64 {
                    self.set_sound_effect_1(0x35);
                } else if self.sprite_slot_view(k).delay_main() < 64 {
                    let j = (((self.sprite_slot_view(k).delay_main() >> 1) ^ k as u8) & 1) as usize;
                    self.sprite_slot_view_mut(k)
                        .set_x_velocity(ARMOS_KNIGHT_CHARGE_X_VELOCITIES[j] as u8);
                    // ROM $05:A11A
                    self.sprite_move_x(k);
                    self.sprite_slot_view_mut(k).set_x_velocity(0);
                }
                // ROM $05:A120 JSL $06:F2AA
                self.sprite_check_damage_from_link(k);
                // ROM $05:A124
                if self.sprite_check_damage_same_layer_long_marked(k) {
                    self.sprite_nullify_hookshot_drag();
                    self.sprite_repel_dash();
                }
            }
        } else if self
            .game_state
            .sprites
            .workspace
            .armos_knight_remaining_count()
            == 1
        {
            self.sprite_armos_crusher(k);
        } else {
            self.sprite_check_damage_to_and_from_link(k);
            if self.sprite_slot_view(k).ai_state() == 0 {
                let home = self.armos_knight_home_position(k);
                let x = home.x();
                let y = home.y();
                let pt = self.sprite_project_speed_towards_location(k, x, y, 16);
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_x_velocity(pt.x);
                sprite.set_y_velocity(pt.y);
                let cur_x = u16::from(self.sprite_slot_view(k).x_low())
                    | (u16::from(self.sprite_slot_view(k).x_high()) << 8);
                let cur_y = u16::from(self.sprite_slot_view(k).y_low())
                    | (u16::from(self.sprite_slot_view(k).y_high()) << 8);
                self.sprite_workspace_mut().set_current_sprite_x(cur_x);
                self.sprite_workspace_mut().set_current_sprite_y(cur_y);
                if x.wrapping_sub(cur_x).wrapping_add(2) < 4
                    && y.wrapping_sub(cur_y).wrapping_add(2) < 4
                {
                    self.sprite_slot_view_mut(k).set_ai_state(1);
                }
            } else {
                let home = self.armos_knight_home_position(k);
                let x_low = home.x_low();
                let x_high = home.x_high();
                let y_low = home.y_low();
                let y_high = home.y_high();
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_x_low(x_low);
                sprite.set_x_high(x_high);
                sprite.set_y_low(y_low);
                sprite.set_y_high(y_high);
            }
        }
    }

    pub(in crate::zelda_rtl) fn giant_moldorm_incremental_segment_explosion(&mut self, k: usize) {
        let aux4 = self.sprite_slot_view(k).delay_aux4();
        if self.sprite_slot_view(k).state() == 9
            && aux4 != 0
            && aux4 < 80
            && ((aux4 & 15)
                | self.game_state.frame.submodule
                | self.game_state.frame.modal_pause_flag)
                == 0
        {
            self.sprite_slot_view_mut(k).add_b(1);
            self.sprite_make_boss_explosion(k);
        }

    }

    pub(in crate::zelda_rtl) fn sprite_armos_crusher(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).set_oam_flags(7);
        let aux4 = self.sprite_slot_view(k).delay_aux4();
        let bg1_y = if aux4 == 0 {
            0
        } else if aux4 & 1 != 0 {
            0xffff
        } else {
            1
        };
        self.set_bg1_y_offset(bg1_y);

        match self.sprite_slot_view(k).g() {
            0 => {
                self.sprite_check_damage_to_and_from_link(k);
                if (self.sprite_slot_view(k).delay_main() | self.sprite_slot_view(k).z()) == 0 {
                    self.sprite_apply_speed_towards_link(k, 32);
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_z_velocity(32);
                    sprite.add_g(1);
                    let link_x = self.game_state.player.follower_link.x();
                    let link_y = self.game_state.player.follower_link.y();
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_b(link_x as u8);
                    sprite.set_c((link_x >> 8) as u8);
                    sprite.set_e(link_y as u8);
                    self.sprite_slot_view_mut(k)
                        .set_head_direction((link_y >> 8) as u8);
                    self.sprite_sfx_queue_sfx2_with_pan(k, 0x20);
                }
            }
            1 => {
                self.sprite_slot_view_mut(k).add_z_velocity(3);
                let mut advance = self.sprite_check_tile_collision(k) != 0;
                if !advance {
                    let cur_x = u16::from(self.sprite_slot_view(k).x_low())
                        | (u16::from(self.sprite_slot_view(k).x_high()) << 8);
                    let cur_y = u16::from(self.sprite_slot_view(k).y_low())
                        | (u16::from(self.sprite_slot_view(k).y_high()) << 8);
                    self.sprite_workspace_mut().set_current_sprite_x(cur_x);
                    self.sprite_workspace_mut().set_current_sprite_y(cur_y);
                    let x = u16::from(self.sprite_slot_view(k).b())
                        | (u16::from(self.sprite_slot_view(k).c()) << 8);
                    let y = u16::from(self.sprite_slot_view(k).e())
                        | (u16::from(self.sprite_slot_view(k).head_direction()) << 8);
                    advance = x.wrapping_sub(cur_x).wrapping_add(16) < 32
                        && y.wrapping_sub(cur_y).wrapping_add(16) < 32;
                }
                if advance {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.add_g(1);
                    sprite.set_delay_main(16);
                    sprite.set_x_velocity(0);
                    sprite.set_y_velocity(0);
                }
            }
            2 => {
                self.sprite_slot_view_mut(k).set_z_velocity(0);
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.sprite_slot_view_mut(k).add_g(1);
                }
            }
            3 => {
                self.sprite_slot_view_mut(k).set_z_velocity((-104i8) as u8);
                if !sign8(self.sprite_slot_view(k).z()) {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_delay_main(32);
                    sprite.set_delay_aux4(32);
                    sprite.set_g(0);
                    self.sprite_sfx_queue_sfx2_with_pan(k, 0x0c);
                }
            }
            _ => {}
        }
    }

    // -----------------------------------------------------------------
    // Minimal local helpers (named with `_for_mothula` suffix to avoid
    // colliding with future canonical Sprite_* helpers). These mirror
    // the data-mutating effects of the C helpers that Mothula reaches
    // for, but defer the heavy OAM/collision pipelines until those
    // canonical ports land.
    // -----------------------------------------------------------------

    pub(super) fn sprite_94_tile_animate(&mut self, k: usize) {
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.increment_subtype2();
        sprite.set_graphics((sprite.view().subtype2() >> 2) & 1);
        if (((k as u8) ^ self.game_state.frame.frame_counter) & 7) == 0 {
            self.sprite_sfx_queue_sfx2_with_pan(k, 0x07);
        }
    }

    pub(super) fn sprite_94_tile_break(&mut self, k: usize) {
        self.sprite_sfx_queue_sfx2_with_pan(k, 0x1f);
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.set_state(6);
        sprite.set_delay_main(31);
        sprite.set_sprite_type(0xec);
        sprite.set_hit_timer(0);
        sprite.set_c(0x80);
    }

    pub(super) fn stalfos_knight_set_to_ground(&mut self, k: usize) {
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.set_ai_state(2);
        sprite.set_ignore_projectile(0);
        sprite.set_z(0);
        sprite.set_z_velocity(0);
        sprite.set_delay_main(63);
    }
}
