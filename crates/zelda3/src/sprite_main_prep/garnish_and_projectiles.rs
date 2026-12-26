//! Garnish allocators, sparkle/fireball/bomb-blast garnish spawns, Moblin spear, Pink Ball, and Laser Eye beam.

use super::*;

impl ZeldaState {
    pub(in crate::zelda_rtl) fn garnish_alloc_force(&mut self) -> i32 {
        (0..30)
            .rev()
            .find(|&k| self.garnish_slot_view(k).is_empty())
            .unwrap_or(0) as i32
    }

    pub(in crate::zelda_rtl) fn garnish_alloc(&mut self) -> i32 {
        (0..30)
            .rev()
            .find(|&k| self.garnish_slot_view(k).is_empty())
            .map_or(-1, |k| k as i32)
    }

    pub(in crate::zelda_rtl) fn garnish_alloc_low(&mut self) -> i32 {
        (0..15)
            .rev()
            .find(|&k| self.garnish_slot_view(k).is_empty())
            .map_or(-1, |k| k as i32)
    }

    pub(in crate::zelda_rtl) fn garnish_alloc_limit(&mut self, k: usize) -> i32 {
        (0..=k)
            .rev()
            .find(|&k| self.garnish_slot_view(k).is_empty())
            .map_or(-1, |k| k as i32)
    }

    pub(in crate::zelda_rtl) fn garnish_alloc_overwrite_old_low(&mut self) -> i32 {
        if let Some(k) = (0..15)
            .rev()
            .find(|&k| self.garnish_slot_view(k).is_empty())
        {
            return k as i32;
        }
        self.sprite_workspace_mut().decrement_prep_shared_counter();
        if sign8(self.game_state.sprites.workspace.prep_shared_counter()) {
            self.sprite_workspace_mut().set_prep_shared_counter(14);
        }
        self.game_state.sprites.workspace.prep_shared_counter() as i32
    }

    pub(in crate::zelda_rtl) fn garnish_alloc_overwrite_old(&mut self) -> i32 {
        if let Some(k) = (0..30)
            .rev()
            .find(|&k| self.garnish_slot_view(k).is_empty())
        {
            return k as i32;
        }
        self.sprite_workspace_mut().decrement_prep_shared_counter();
        if sign8(self.game_state.sprites.workspace.prep_shared_counter()) {
            self.sprite_workspace_mut().set_prep_shared_counter(29);
        }
        self.game_state.sprites.workspace.prep_shared_counter() as i32
    }

    // The allocation prefix is instruction-identical at $1D:E475, $1E:A488
    // and $1D:A0B8.
    // `entry` identifies ROM instructions, never a scene or a fitted price.
    pub(super) fn garnish_alloc_overwrite_old_marked(&mut self, _entry: u32) -> usize {
        for k in (0..30).rev() {
            if self.garnish_slot_view(k).is_empty() {
                return k;
            }

        }

        self.sprite_workspace_mut().decrement_prep_shared_counter();
        if sign8(self.game_state.sprites.workspace.prep_shared_counter()) {
            self.sprite_workspace_mut().set_prep_shared_counter(29);
        }

        self.game_state.sprites.workspace.prep_shared_counter() as usize
    }

    pub(in crate::zelda_rtl) fn garnish_set_x(&mut self, k: usize, x: u16) {
        let value = x as u8;
        self.garnish_slot_view_mut(k).set_x_low(value);
        let value = (x >> 8) as u8;
        self.garnish_slot_view_mut(k).set_x_high(value);
    }

    pub(in crate::zelda_rtl) fn garnish_set_y(&mut self, k: usize, y: u16) {
        let value = y as u8;
        self.garnish_slot_view_mut(k).set_y_low(value);
        let value = (y >> 8) as u8;
        self.garnish_slot_view_mut(k).set_y_high(value);
    }

    pub(in crate::zelda_rtl) fn sprite_spawn_sparkle_garnish(&mut self, k: usize) {
        if (self.game_state.frame.frame_counter & 3) != 0 {
            return;
        }
        let j = self.garnish_alloc_force() as usize;
        let value = 0x12;
        self.garnish_slot_view_mut(j).set_garnish_type(value);
        self.game_state.sprites.garnish_runtime.set_active_type(0x12);
        let x = self.sprite_get_x(k).wrapping_add(
            SPRITE_SPAWN_SPARKLE_GARNISH_COORD_OFFSETS[usize::from(self.get_random_number() & 3)]
                as i16 as u16,
        );
        let y = self.sprite_get_y(k).wrapping_add(
            SPRITE_SPAWN_SPARKLE_GARNISH_COORD_OFFSETS[usize::from(self.get_random_number() & 3)]
                as i16 as u16,
        );
        self.garnish_set_x(j, x);
        self.garnish_set_y(j, y);
        let value = k as u8;
        self.garnish_slot_view_mut(j).set_sprite(value);
        let value = 15;
        self.garnish_slot_view_mut(j).set_countdown(value);
    }

    pub(in crate::zelda_rtl) fn sprite_spawn_dummy_death_animation(&mut self, k: usize) {
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(k, 0x0b, &mut info);
        if j >= 0 {
            let j = j as usize;
            self.sprite_set_spawned_coordinates(j, &info);
            self.sprite_slot_view_mut(j).set_state(6);
            self.sprite_slot_view_mut(j).set_delay_main(15);
            self.sprite_sfx_queue_sfx2_with_pan(k, 0x14);
            self.sprite_slot_view_mut(j).set_floor(2);
        }
    }

    pub(in crate::zelda_rtl) fn sprite_magic_bat_spawn_lightning(&mut self, k: usize) {
        for _ in 0..4 {
            let mut info = SpriteSpawnInfo::default();
            let j = self.sprite_spawn_dynamically(k, 0x3a, &mut info);
            if j >= 0 {
                let j = j as usize;
                self.sprite_sfx_queue_sfx3_with_pan(k, 1);
                self.sprite_set_spawned_coordinates(j, &info);
                self.sprite_set_x(j, info.r0_x.wrapping_add(4));
                self.sprite_set_y(
                    j,
                    info.r2_y
                        .wrapping_add(12)
                        .wrapping_sub(u16::from(self.sprite_slot_view(k).z())),
                );
                self.sprite_slot_view_mut(j).set_z(0);
                self.sprite_slot_view_mut(j).set_y_velocity(24);
                self.sprite_slot_view_mut(j).set_head_direction(24);
                self.sprite_slot_view_mut(j).set_ignore_projectile(24);
                self.sprite_slot_view_mut(j).set_flags2(0x80);
                self.sprite_slot_view_mut(j).set_flags3(3);
                self.sprite_slot_view_mut(j).set_oam_flags(3);
                self.sprite_slot_view_mut(j).set_delay_main(32);
                self.sprite_slot_view_mut(j).set_graphics(2);
                let i = usize::from(self.sprite_slot_view(k).g());
                self.sprite_slot_view_mut(j)
                    .set_x_velocity(SPRITE_MAGIC_BAT_SPAWN_LIGHTNING_X_VELOCITIES[i] as u8);
                self.sprite_slot_view_mut(j)
                    .set_subtype2(SPRITE_MAGIC_BAT_SPAWN_LIGHTNING_STATE2_VALUES[i]);
                self.sprite_slot_view_mut(j).set_floor(2);
                self.sprite_slot_view_mut(k).increment_g();
            }
        }
    }

    pub(in crate::zelda_rtl) fn garnish_spawn_pyramid_debris(&mut self, x: i8, y: i8, xvel: i8, yvel: i8) {
        let k = self.garnish_alloc_force() as usize;
        self.set_sound_effect_2(3);
        self.set_sound_effect_1(31);
        self.set_ambient_sound_effect(5);
        let value = 19;
        self.garnish_slot_view_mut(k).set_garnish_type(value);
        self.game_state.sprites.garnish_runtime.set_active_type(19);
        let value = 232u8.wrapping_add_signed(x);
        self.garnish_slot_view_mut(k).set_x_low(value);
        let value = 96u8.wrapping_add_signed(y);
        self.garnish_slot_view_mut(k).set_y_low(value);
        let value = xvel as u8;
        self.garnish_slot_view_mut(k).set_x_velocity(value);
        let value = yvel as u8;
        self.garnish_slot_view_mut(k).set_y_velocity(value);
        // ROM Garnish15_ArrghusSplash countdown $09:B201: `JSL GetRandomNumber : AND : ADC` consumes the RNG carry-out (the C port drops it).
        let value = self.get_random_number_with_carry().masked_adc(31, 48);
        self.garnish_slot_view_mut(k).set_countdown(value);
    }

    pub(in crate::zelda_rtl) fn kholdstare_spawn_puff_cloud_garnish(&mut self, k: usize) {
        if (k as u8 ^ self.game_state.frame.frame_counter) & 3 != 0 {
            return;
        }
        let j = self.garnish_alloc_low();
        if j < 0 {
            return;
        }
        let j = j as usize;
        let value = 7;
        self.garnish_slot_view_mut(j).set_garnish_type(value);
        self.game_state.sprites.garnish_runtime.set_active_type(7);
        let value = 31;
        self.garnish_slot_view_mut(j).set_countdown(value);
        let x = self
            .game_state
            .sprites
            .workspace
            .current_sprite_x()
            .wrapping_add_signed(i16::from(
                KHOLDSTARE_SPAWN_PUFF_CLOUD_GARNISH_XY_OFFSETS
                    [(self.get_random_number() & 7) as usize],
            ));
        let y = self
            .game_state
            .sprites
            .workspace
            .current_sprite_y()
            .wrapping_add_signed(
                i16::from(
                    KHOLDSTARE_SPAWN_PUFF_CLOUD_GARNISH_XY_OFFSETS
                        [(self.get_random_number() & 7) as usize],
                ) + 16,
            );
        self.garnish_set_x(j, x);
        self.garnish_set_y(j, y);
        let value = 0;
        self.garnish_slot_view_mut(j).set_floor(value);
    }

    pub(in crate::zelda_rtl) fn garnish_flame_trail(&mut self, k: usize, is_low: bool) -> i32 {
        let j = if is_low {
            self.garnish_alloc_overwrite_old_low()
        } else {
            self.garnish_alloc_overwrite_old()
        };
        let j_usize = j as usize;
        let value = 0x10;
        self.garnish_slot_view_mut(j_usize).set_garnish_type(value);
        self.game_state.sprites.garnish_runtime.set_active_type(0x10);
        let value = k as u8;
        self.garnish_slot_view_mut(j_usize).set_sprite(value);
        self.garnish_set_x(j_usize, self.sprite_get_x(k));
        self.garnish_set_y(j_usize, self.sprite_get_y(k).wrapping_add(16));
        let value = 127;
        self.garnish_slot_view_mut(j_usize).set_countdown(value);
        j
    }

    pub(in crate::zelda_rtl) fn fire_bat_animate(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).increment_subtype2();
        let i = ((self.sprite_slot_view(k).subtype2() >> 2) & 3) as usize;
        self.sprite_slot_view_mut(k)
            .set_graphics(FIRE_BAT_ANIMATE_GRAPHICS[i]);
    }

    pub(in crate::zelda_rtl) fn fire_bat_move(&mut self, k: usize) {
        self.fire_bat_animate(k);
        self.sprite_move_xy(k);

        if self.sprite_slot_view(k).subtype2() & 7 != 0 {
            return;
        }

        let j = self.garnish_flame_trail(k, true) as usize;
        let countdown = if self.sprite_slot_view(k).anim_clock() == 5 {
            0x2f
        } else {
            0x4f
        };
        self.garnish_slot_view_mut(j).set_countdown(countdown);
    }

    pub(in crate::zelda_rtl) fn fireball_spawn_trail_garnish(&mut self, k: usize) {
        // $09:B020..B06D: the allocation scan is inline in the ROM.

        if (k as u8 ^ self.game_state.frame.frame_counter) & 3 != 0 {
            return;
        }
        let j = self.garnish_alloc();
        if j < 0 {
            return;
        }

        let j = j as usize;
        let value = 8;
        self.garnish_slot_view_mut(j).set_garnish_type(value);
        self.game_state.sprites.garnish_runtime.set_active_type(8);
        let value = 11;
        self.garnish_slot_view_mut(j).set_countdown(value);
        let x = self.game_state.sprites.workspace.current_sprite_x();
        let y = self
            .game_state
            .sprites
            .workspace
            .current_sprite_y()
            .wrapping_add(16);
        self.garnish_set_x(j, x);
        self.garnish_set_y(j, y);
        let value = k as u8;
        self.garnish_slot_view_mut(j).set_sprite(value);
    }

    pub(in crate::zelda_rtl) fn firesnake_spawn_fireball(&mut self, j: usize) {
        // $1E:D239..D28C: allocation scan is inline source work; garnish_alloc is unpriced.

        if ((j as u8) ^ self.game_state.frame.frame_counter) & 7 != 0 {
            return;
        }
        let k = self.garnish_alloc();
        if k < 0 {
            return;
        }

        let k = k as usize;
        let value = 1;
        self.garnish_slot_view_mut(k).set_garnish_type(value);
        self.game_state.sprites.garnish_runtime.set_active_type(1);
        let value = self.sprite_slot_view(j).x_low();
        self.garnish_slot_view_mut(k).set_x_low(value);
        let value = self.sprite_slot_view(j).x_high();
        self.garnish_slot_view_mut(k).set_x_high(value);
        self.garnish_set_y(k, self.sprite_get_y(j).wrapping_add(16));
        let value = 32;
        self.garnish_slot_view_mut(k).set_countdown(value);
        let value = j as u8;
        self.garnish_slot_view_mut(k).set_sprite(value);
        let value = self.sprite_slot_view(j).floor();
        self.garnish_slot_view_mut(k).set_floor(value);
    }

    pub(in crate::zelda_rtl) fn catfish_spawn_plop(&mut self, k: usize) {
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(k, 0xec, &mut info);
        if j >= 0 {
            let j = j as usize;
            self.sprite_set_spawned_coordinates(j, &info);
            self.sprite_slot_view_mut(j).set_state(3);
            self.sprite_slot_view_mut(j).set_delay_main(15);
            self.sprite_slot_view_mut(j).set_ai_state(0);
            self.sprite_slot_view_mut(j).set_flags2(3);
            self.sprite_sfx_queue_sfx2_with_pan(k, 0x28);
        }
    }

    pub(in crate::zelda_rtl) fn catfish_regurgitate_medallion(&mut self, k: usize) {
        if self.catfish_regurgitate_medallion_before_graphics(k) {
            self.decode_animated_sprite_tile_variable(0x1c);
        }
    }

    pub(in crate::zelda_rtl) fn catfish_regurgitate_medallion_before_graphics(&mut self, k: usize) -> bool {
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(k, 0xc0, &mut info);
        if j >= 0 {
            let j = j as usize;
            self.sprite_set_spawned_coordinates(j, &info);
            self.sprite_slot_view_mut(j).set_x_velocity(24);
            self.sprite_slot_view_mut(j).set_z_velocity(48);
            self.sprite_slot_view_mut(j).set_a(17);
            self.sprite_sfx_queue_sfx2_with_pan(j, 0x20);
            self.sprite_slot_view_mut(j).set_flags2(0x83);
            self.sprite_slot_view_mut(j).set_flags3(0x58);
            self.sprite_slot_view_mut(j).set_oam_flags(0x58 & 0x0f);
            return true;
        }
        false
    }

    pub(in crate::zelda_rtl) fn sprite_spawn_water_splash(&mut self, k: usize) -> i32 {
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(k, 0xc0, &mut info);
        if j >= 0 {
            let j_usize = j as usize;
            self.sprite_set_spawned_coordinates(j_usize, &info);
            self.sprite_slot_view_mut(j_usize).set_a(0x80);
            self.sprite_slot_view_mut(j_usize).set_flags2(2);
            self.sprite_slot_view_mut(j_usize).set_ignore_projectile(2);
            self.sprite_slot_view_mut(j_usize).set_oam_flags(4);
            self.sprite_slot_view_mut(j_usize).set_delay_main(31);
        }
        j
    }

    pub(in crate::zelda_rtl) fn sprite_spawn_small_splash(&mut self, k: usize) -> i32 {
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically_ex(k, 0xec, &mut info, 14);
        if j >= 0 {
            let j_usize = j as usize;
            self.sprite_set_spawned_coordinates(j_usize, &info);
            self.set_sound_effect_1(0);
            self.sprite_sfx_queue_sfx2_with_pan(k, 0x28);
            self.sprite_slot_view_mut(j_usize).set_state(3);
            self.sprite_slot_view_mut(j_usize).set_delay_main(15);
            self.sprite_slot_view_mut(j_usize).set_ai_state(0);
            self.sprite_slot_view_mut(j_usize).set_flags2(3);
        }
        j
    }

    pub(in crate::zelda_rtl) fn sprite_spawn_dust_cloud(&mut self, k: usize) -> i32 {
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(k, 0xf2, &mut info);
        if j >= 0 {
            let y_off = u16::from(self.get_random_number() & 15);
            let x_off = i16::from(self.get_random_number() & 15) - 8;
            info.r2_y = info.r2_y.wrapping_add(y_off);
            info.r0_x = info.r0_x.wrapping_add_signed(x_off);
            let j_usize = j as usize;
            self.sprite_set_spawned_coordinates(j_usize, &info);
            self.sprite_slot_view_mut(j_usize).set_subtype2(1);
        }
        j
    }

    pub(in crate::zelda_rtl) fn sprite_spawn_superficial_bomb_blast(&mut self, k: usize) -> i32 {
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(k, 0x4a, &mut info);
        if j >= 0 {
            let j_usize = j as usize;
            self.sprite_slot_view_mut(j_usize).set_state(6);
            self.sprite_slot_view_mut(j_usize).set_delay_aux1(31);
            self.sprite_slot_view_mut(j_usize).set_c(3);
            self.sprite_slot_view_mut(j_usize).set_flags2(3);
            self.sprite_slot_view_mut(j_usize).set_oam_flags(4);
            self.sprite_sfx_queue_sfx2_with_pan(k, 0x15);
            self.sprite_set_spawned_coordinates(j_usize, &info);
        }
        j
    }

    pub(in crate::zelda_rtl) fn sprite_spawn_bomb(&mut self, k: usize) -> i32 {
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(k, 0x4a, &mut info);
        if j >= 0 {
            let j_usize = j as usize;
            self.sprite_set_spawned_coordinates(j_usize, &info);
            self.sprite_slot_view_mut(j_usize).set_sprite_type(0x4a);
            self.sprite_slot_view_mut(j_usize).set_c(1);
            self.sprite_slot_view_mut(j_usize).set_delay_aux1(255);
            self.sprite_slot_view_mut(j_usize).set_flags3(0x18);
            self.sprite_slot_view_mut(j_usize).set_oam_flags(8);
            self.sprite_slot_view_mut(j_usize).set_health(0);
            self.sprite_slot_view_mut(j_usize).set_delay_aux1(80);
            self.sprite_slot_view_mut(j_usize).set_x_velocity(24);
            self.sprite_slot_view_mut(j_usize).set_z_velocity(48);
        }
        j
    }

    pub(in crate::zelda_rtl) fn spawn_boss_poof(&mut self, k: usize) -> i32 {
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(k, 0xce, &mut info);
        let j_usize = j as usize;
        self.sprite_set_x(j_usize, info.r0_x.wrapping_add(16));
        self.sprite_set_y(j_usize, info.r2_y.wrapping_add(40));
        self.sprite_slot_view_mut(j_usize).set_graphics(0x0f);
        self.sprite_slot_view_mut(j_usize).set_a(1);
        self.sprite_slot_view_mut(j_usize).set_delay_main(47);
        self.sprite_slot_view_mut(j_usize).set_flags2(9);
        self.sprite_slot_view_mut(j_usize).set_ignore_projectile(9);
        self.set_sound_effect_1(12);
        j
    }

    pub(in crate::zelda_rtl) fn sprite_spawn_fireball(&mut self, k: usize) -> i32 {
        let mut info = SpriteSpawnInfo::default();
        self.sprite_sfx_queue_sfx3_with_pan(k, 0x19);
        let j = self.sprite_spawn_dynamically_ex(k, 0x55, &mut info, 13);
        if j < 0 {
            return j;
        }

        let j_usize = j as usize;
        self.sprite_set_x(j_usize, info.r0_x.wrapping_add(4));
        self.sprite_set_y(
            j_usize,
            info.r2_y.wrapping_add(4).wrapping_sub(u16::from(info.r4_z)),
        );
        self.sprite_slot_view_mut(j_usize)
            .masked_or_flags3(0xfe, 0x40);
        self.sprite_slot_view_mut(j_usize).set_oam_flags(6);
        self.sprite_slot_view_mut(j_usize).set_flags4(0x54);
        self.sprite_slot_view_mut(j_usize).set_e(0x54);
        self.sprite_slot_view_mut(j_usize).set_flags2(0x20);
        self.sprite_apply_speed_towards_link(j_usize, 0x20);
        self.sprite_slot_view_mut(j_usize).set_delay_main(20);
        self.sprite_slot_view_mut(j_usize).set_delay_aux1(16);
        self.sprite_slot_view_mut(j_usize).set_flags5(0);
        self.sprite_slot_view_mut(j_usize).set_deflection_bits(0x48);
        j
    }

    pub(in crate::zelda_rtl) fn sprite_spawn_fire_phlegm(&mut self, k: usize) -> i32 {
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(k, 0xa5, &mut info);
        if j >= 0 {
            let j_usize = j as usize;
            self.sprite_sfx_queue_sfx3_with_pan(k, 5);
            self.sprite_set_spawned_coordinates(j_usize, &info);
            let i = self.sprite_slot_view(k).direction() as usize;
            self.sprite_set_x(
                j_usize,
                info.r0_x
                    .wrapping_add_signed(i16::from(SPRITE_SPAWN_FIRE_PHLEGM_X_OFFSETS[i])),
            );
            self.sprite_set_y(
                j_usize,
                info.r2_y
                    .wrapping_add_signed(i16::from(SPRITE_SPAWN_FIRE_PHLEGM_Y_OFFSETS[i])),
            );
            self.sprite_slot_view_mut(j_usize)
                .set_x_velocity(SPRITE_SPAWN_FIRE_PHLEGM_X_VELOCITIES[i] as u8);
            self.sprite_slot_view_mut(j_usize)
                .set_y_velocity(SPRITE_SPAWN_FIRE_PHLEGM_Y_VELOCITIES[i] as u8);
            self.sprite_slot_view_mut(j_usize).or_flags3(0x40);
            self.sprite_slot_view_mut(j_usize).set_deflection_bits(0x40);
            self.sprite_slot_view_mut(j_usize).set_flags2(0x21);
            self.sprite_slot_view_mut(j_usize).set_b(0x21);
            self.sprite_slot_view_mut(j_usize).set_oam_flags(2);
            self.sprite_slot_view_mut(j_usize).set_flags4(0x14);
            self.sprite_slot_view_mut(j_usize).set_ignore_projectile(20);
            self.sprite_slot_view_mut(j_usize).set_bump_damage(37);
            if self.game_state.inventory.items.shield_type() >= 3 {
                self.sprite_slot_view_mut(j_usize).set_flags5(0x20);
            }
        }
        j
    }

    pub(in crate::zelda_rtl) fn lumberjack_tree_spawn_leaves(&mut self, k: usize) -> i32 {
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(k, 0x3b, &mut info);
        assert!(
            j >= 0,
            "LumberjackTree_SpawnLeaves expected Sprite_SpawnDynamically to succeed"
        );
        let j = j as usize;
        self.sprite_slot_view_mut(j).set_graphics(2);
        let z_velocity = self.sprite_slot_view(k).z_velocity();
        self.sprite_slot_view_mut(j).set_z_velocity(z_velocity);
        self.sprite_slot_view_mut(j).set_subtype2(1);
        self.sprite_slot_view_mut(j).set_ai_state(2);
        self.sprite_slot_view_mut(j).set_delay_main(8);
        self.sprite_set_spawned_coordinates(j, &info);
        j as i32
    }

    pub(in crate::zelda_rtl) fn sprite_spawn_poof_garnish(&mut self, j: usize) {
        let k = self.garnish_alloc_force() as usize;
        let value = 10;
        self.garnish_slot_view_mut(k).set_garnish_type(value);
        self.game_state.sprites.garnish_runtime.set_active_type(10);
        let value = self.sprite_slot_view(j).x_low();
        self.garnish_slot_view_mut(k).set_x_low(value);
        let value = self.sprite_slot_view(j).x_high();
        self.garnish_slot_view_mut(k).set_x_high(value);
        let y = self.sprite_get_y(j).wrapping_add(16);
        let value = y as u8;
        self.garnish_slot_view_mut(k).set_y_low(value);
        let value = (y >> 8) as u8;
        self.garnish_slot_view_mut(k).set_y_high(value);
        let native_floor = self.sprite_slot_view(j).floor();
        let value = native_floor;
        self.garnish_slot_view_mut(k).set_sprite(value);
        let value = 15;
        self.garnish_slot_view_mut(k).set_countdown(value);
    }

    pub(in crate::zelda_rtl) fn octorok_fire_loogie(&mut self, k: usize) {
        let mut info = SpriteSpawnInfo::default();
        self.sprite_sfx_queue_sfx2_with_pan(k, 7);

        let j = self.sprite_spawn_dynamically(k, 0x0c, &mut info);

        if j >= 0 {
            let j = j as usize;
            let i = self.sprite_slot_view(k).direction() as usize;
            self.sprite_set_x(
                j,
                info.r0_x
                    .wrapping_add_signed(i16::from(OCTOROK_FIRE_LOOGIE_X_OFFSETS[i])),
            );
            self.sprite_set_y(
                j,
                info.r2_y
                    .wrapping_add_signed(i16::from(OCTOROK_FIRE_LOOGIE_Y_OFFSETS[i])),
            );
            self.sprite_slot_view_mut(j)
                .set_x_velocity(OCTOROK_FIRE_LOOGIE_X_VELOCITIES[i] as u8);
            self.sprite_slot_view_mut(j)
                .set_y_velocity(OCTOROK_FIRE_LOOGIE_Y_VELOCITIES[i] as u8);
        }

    }

    pub(in crate::zelda_rtl) fn moblin_materialize_spear(&mut self, k: usize) {
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(k, 0x1b, &mut info);
        if j >= 0 {
            let j = j as usize;
            let i = self.sprite_slot_view(k).direction() as usize;
            self.sprite_slot_view_mut(j).set_a(3);
            self.sprite_slot_view_mut(j).set_direction(i as u8);
            self.sprite_set_x(
                j,
                info.r0_x
                    .wrapping_add_signed(i16::from(MOBLIN_MATERIALIZE_SPEAR_X_OFFSETS[i])),
            );
            self.sprite_set_y(
                j,
                info.r2_y
                    .wrapping_add_signed(i16::from(MOBLIN_MATERIALIZE_SPEAR_Y_OFFSETS[i])),
            );
            self.sprite_slot_view_mut(j)
                .set_x_velocity(MOBLIN_MATERIALIZE_SPEAR_X_VELOCITIES[i] as u8);
            self.sprite_slot_view_mut(j)
                .set_y_velocity(MOBLIN_MATERIALIZE_SPEAR_Y_VELOCITIES[i] as u8);
        }
    }

    pub(in crate::zelda_rtl) fn snitch_spawn_guard(&mut self, k: usize) {
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically_ex(k, 0x45, &mut info, 0);
        if j < 0 {
            return;
        }

        let j = j as usize;
        let i = match self.sprite_slot_view(k).sprite_type() {
            0x3d => 0,
            0x35 => 1,
            _ => 2,
        };
        let x_base = self.game_state.sprites.garnish_runtime.sprcoll_x_word() & 0xff00;
        let y_base = self.game_state.sprites.garnish_runtime.sprcoll_y_word() & 0xff00;
        self.sprite_set_x(j, SNITCH_SPAWN_GUARD_X_OFFSETS[i].wrapping_add(x_base));
        self.sprite_set_y(j, SNITCH_SPAWN_GUARD_Y_OFFSETS[i].wrapping_add(y_base));
        self.sprite_slot_view_mut(j).set_floor(0);
        self.sprite_slot_view_mut(j).set_health(4);
        self.sprite_slot_view_mut(j).set_deflection_bits(0x80);
        self.sprite_slot_view_mut(j).set_flags5(0x90);
        self.sprite_slot_view_mut(j).set_oam_flags(0x0b);
    }

    pub(in crate::zelda_rtl) fn ancilla_terminate_sparkle_objects(&mut self) {
        for i in (0..=4).rev() {
            let t = self.ancilla_slot_view(i).ancilla_type();
            if matches!(t, 0x2a | 0x2b | 0x30 | 0x31 | 0x18 | 0x19 | 0x0c) {
                self.ancilla_slot_view_mut(i).clear();
            }
        }
    }

    pub(in crate::zelda_rtl) fn kodongo_set_direction(&mut self, k: usize) {
        let j = self.sprite_slot_view(k).direction() as usize;
        self.sprite_slot_view_mut(k)
            .set_x_velocity(KODONGO_SET_DIRECTION_X_VELOCITIES[j] as u8);
        self.sprite_slot_view_mut(k)
            .set_y_velocity(KODONGO_SET_DIRECTION_Y_VELOCITIES[j] as u8);
    }

    pub(in crate::zelda_rtl) fn kodongo_spawn_fire(&mut self, k: usize) {
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically_ex(k, 0x87, &mut info, 13);
        if j >= 0 {
            let j = j as usize;
            let i = self.sprite_slot_view(k).direction() as usize;
            self.sprite_set_x(
                j,
                info.r0_x
                    .wrapping_add_signed(i16::from(KODONGO_SPAWN_FIRE_X_OFFSETS[i])),
            );
            self.sprite_set_y(
                j,
                info.r2_y
                    .wrapping_add_signed(i16::from(KODONGO_SPAWN_FIRE_Y_OFFSETS[i])),
            );
            self.sprite_slot_view_mut(j)
                .set_x_velocity(KODONGO_SPAWN_FIRE_X_VELOCITIES[i] as u8);
            self.sprite_slot_view_mut(j)
                .set_y_velocity(KODONGO_SPAWN_FIRE_Y_VELOCITIES[i] as u8);
            self.sprite_slot_view_mut(j).set_ignore_projectile(1);
        }
    }

    pub(in crate::zelda_rtl) fn create_six_blue_balls(&mut self, k: usize) {
        self.sprite_sfx_queue_sfx3_with_pan(k, 0x36);
        self.game_state.scratch_counter.set(5);
        loop {
            let mut info = SpriteSpawnInfo::default();
            let j = self.sprite_spawn_dynamically(k, 0x55, &mut info);
            if j >= 0 {
                let j = j as usize;
                let i = self.game_state.scratch_counter.value() as usize;
                self.sprite_set_x(j, info.r0_x.wrapping_add(4));
                self.sprite_set_y(j, info.r2_y.wrapping_add(4));
                self.sprite_slot_view_mut(j).masked_or_flags3(!1, 0x40);
                self.sprite_slot_view_mut(j).set_oam_flags(4);
                self.sprite_slot_view_mut(j).set_delay_aux1(4);
                self.sprite_slot_view_mut(j).set_flags4(20);
                self.sprite_slot_view_mut(j).set_c(20);
                self.sprite_slot_view_mut(j).set_e(20);
                self.sprite_slot_view_mut(j)
                    .set_x_velocity(CREATE_SIX_BLUE_BALLS_X_VELOCITIES[i] as u8);
                self.sprite_slot_view_mut(j)
                    .set_y_velocity(CREATE_SIX_BLUE_BALLS_Y_VELOCITIES[i] as u8);
            }

            self.game_state.scratch_counter.decrement();
            if sign8(self.game_state.scratch_counter.value()) {
                break;
            }
        }
        self.game_state.scratch_counter.set(0);
    }

    pub(in crate::zelda_rtl) fn lanmola_spawn_shrapnel(&mut self, k: usize) {
        let state_sum = self
            .sprite_slot_view(0)
            .state()
            .wrapping_add(self.sprite_slot_view(1).state())
            .wrapping_add(self.sprite_slot_view(2).state());
        let shrapnel_countdown = if state_sum < 10 { 7 } else { 3 };
        self.game_state.scratch_counter.set(shrapnel_countdown);

        // The ROM's coordinate stores are `ADC #$04` with NO preceding CLC
        // ($1A:F9A2/$1A:F9A8; the C port patches the ROM to hide this). The
        // countdown selection's `CMP #$0A : BCS` leaves carry = (state sum
        // >= 10), and nothing on the indoor spawn path
        // (Sprite_SpawnDynamically, Sprite_SetSpawnedCoordinates,
        // SpritePrep_LoadProperties) touches carry, so the first spawn adds
        // it; every later spawn adds the previous GetRandomNumber's
        // final-LSR carry, and y_lo chains the x_lo add's carry-out (route
        // frame 148432).
        let mut carry = state_sum >= 10;
        loop {
            let mut info = SpriteSpawnInfo::default();
            let j = self.sprite_spawn_dynamically(k, 0xc2, &mut info);
            if j >= 0 {
                let j = j as usize;
                let i = self.game_state.scratch_counter.value() as usize;
                self.sprite_set_spawned_coordinates(j, &info);
                let x_sum = u16::from(info.r0_x as u8) + 4 + u16::from(carry as u8);
                self.sprite_slot_view_mut(j).set_x_low(x_sum as u8);
                let y_sum = u16::from(info.r2_y as u8) + 4 + u16::from(x_sum > 0xff);
                self.sprite_slot_view_mut(j).set_y_low(y_sum as u8);
                self.sprite_slot_view_mut(j).set_ignore_projectile(1);
                self.sprite_slot_view_mut(j).set_bump_damage(1);
                self.sprite_slot_view_mut(j).set_flags4(1);
                self.sprite_slot_view_mut(j).set_z(0);
                self.sprite_slot_view_mut(j).set_flags2(0x20);
                self.sprite_slot_view_mut(j)
                    .set_x_velocity(LANMOLA_SPAWN_SHRAPNEL_X_VELOCITIES[i] as u8);
                self.sprite_slot_view_mut(j)
                    .set_y_velocity(LANMOLA_SPAWN_SHRAPNEL_Y_VELOCITIES[i] as u8);
                let random = self.get_random_number_with_carry();
                self.sprite_slot_view_mut(j)
                    .set_graphics(random.value() & 1);
                carry = random.carry();
            }

            self.game_state.scratch_counter.decrement();
            if sign8(self.game_state.scratch_counter.value()) {
                break;
            }
        }
    }

    pub(in crate::zelda_rtl) fn octoballoon_form_babby(&mut self, k: usize) {
        self.sprite_sfx_queue_sfx2_with_pan(k, 0x0c);
        for i in (0..=5).rev() {
            let mut info = SpriteSpawnInfo::default();
            let j = self.sprite_spawn_dynamically(k, 0x10, &mut info);
            if j >= 0 {
                let j = j as usize;
                self.sprite_set_spawned_coordinates(j, &info);
                self.sprite_slot_view_mut(j)
                    .set_x_velocity(OCTOBALLOON_FORM_BABBY_X_VELOCITIES[i] as u8);
                self.sprite_slot_view_mut(j)
                    .set_y_velocity(OCTOBALLOON_FORM_BABBY_Y_VELOCITIES[i] as u8);
                self.sprite_slot_view_mut(j).set_z_velocity(48);
                self.sprite_slot_view_mut(j).set_subtype2(255);
            }
        }
    }

    pub(in crate::zelda_rtl) fn pink_ball_handle_message(&mut self, k: usize) {
        if self.sprite_slot_view(k).delay_aux4() != 0 {
            return;
        }
        let msg = if self.game_state.inventory.items.moon_pearl() & 1 != 0 {
            0x15c
        } else {
            0x15b
        };
        if self.sprite_show_message_on_contact(k, msg) & 0x100 != 0 {
            self.sprite_slot_view_mut(k).xor_x_velocity(255);
            self.sprite_slot_view_mut(k).xor_y_velocity(255);
            if self.sprite_slot_view(k).e() != 0 {
                self.ball_guy_play_bounce_noise(k);
            }
            self.sprite_slot_view_mut(k).set_delay_aux4(64);
        }
    }

    pub(in crate::zelda_rtl) fn bully_handle_message(&mut self, k: usize) {
        if self.sprite_slot_view(k).delay_aux4() != 0 {
            return;
        }
        let msg = if self.game_state.inventory.items.moon_pearl() & 1 != 0 {
            0x15e
        } else {
            0x15d
        };
        if self.sprite_show_message_on_contact(k, msg) & 0x100 != 0 {
            self.sprite_slot_view_mut(k).xor_x_velocity(255);
            self.sprite_slot_view_mut(k).xor_y_velocity(255);
            self.sprite_slot_view_mut(k).set_delay_aux4(64);
        }
    }

    pub(in crate::zelda_rtl) fn rupee_pull_spawn_prize(&mut self, k: usize) {
        if self.game_state.sprite_battle.sprites_killed() != 0 {
            let shared_scratch_a = if self.game_state.sprite_battle.sprites_killed() < 4 {
                0
            } else if self.game_state.sprite_battle.times_hurt_by_sprites() != 0 {
                1
            } else {
                2
            };
            self.sprite_workspace_mut()
                .set_shared_scratch_a(shared_scratch_a);
            self.game_state.scratch_counter.set(3);
            loop {
                let mut info = SpriteSpawnInfo::default();
                let what = RUPEE_PULL_SPAWN_PRIZE_TYPES
                    [self.game_state.sprites.workspace.shared_scratch_a() as usize];
                let j = self.sprite_spawn_dynamically(k, what, &mut info);
                if j < 0 {
                    break;
                }

                let j = j as usize;
                let i = self.game_state.scratch_counter.value() as usize;
                self.sprite_set_spawned_coordinates(j, &info);
                self.sprite_slot_view_mut(j)
                    .set_x_velocity(RUPEE_PULL_SPAWN_PRIZE_X_VELOCITIES[i] as u8);
                self.sprite_slot_view_mut(j)
                    .set_y_velocity(RUPEE_PULL_SPAWN_PRIZE_Y_VELOCITIES[i] as u8);
                self.sprite_slot_view_mut(j).set_stunned(255);
                self.sprite_slot_view_mut(j).set_delay_aux4(32);
                let value = 32;
                self.sprite_slot_view_mut(j).set_delay_aux3(value);
                self.sprite_slot_view_mut(j).set_z_velocity(32);

                self.game_state.scratch_counter.decrement();
                if sign8(self.game_state.scratch_counter.value()) {
                    break;
                }
            }
        }
        self.game_state.sprite_battle.clear_sprites_killed();
        self.game_state.sprite_battle.clear_times_hurt_by_sprites();
    }

    pub(in crate::zelda_rtl) fn sluggula_drop_bomb(&mut self, k: usize) {
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically_ex(k, 0x4a, &mut info, 11);
        if j >= 0 {
            let j_usize = j as usize;
            self.sprite_set_spawned_coordinates(j_usize, &info);
            self.sprite_slot_view_mut(j_usize).set_sprite_type(0x4a);
            self.sprite_slot_view_mut(j_usize).set_c(1);
            self.sprite_slot_view_mut(j_usize).set_delay_aux1(255);
            self.sprite_slot_view_mut(j_usize).set_flags3(0x18);
            self.sprite_slot_view_mut(j_usize).set_oam_flags(8);
            self.sprite_slot_view_mut(j_usize).set_health(0);
        }
    }

    pub(in crate::zelda_rtl) fn talking_tree_spawn_bomb(&mut self, k: usize) {
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(k, 0x4a, &mut info);
        if j >= 0 {
            let j_usize = j as usize;
            self.sprite_slot_view_mut(j_usize).set_sprite_type(0x4a);
            self.sprite_slot_view_mut(j_usize).set_c(1);
            self.sprite_slot_view_mut(j_usize).set_delay_aux1(255);
            self.sprite_slot_view_mut(j_usize).set_flags3(0x18);
            self.sprite_slot_view_mut(j_usize).set_oam_flags(8);
            self.sprite_slot_view_mut(j_usize).set_health(0);
            self.sprite_set_spawned_coordinates(j_usize, &info);
            self.sprite_slot_view_mut(j_usize).set_delay_aux1(64);
            self.sprite_slot_view_mut(j_usize).set_y_velocity(24);
            self.sprite_slot_view_mut(j_usize).set_z_velocity(18);
        }
    }

    pub(in crate::zelda_rtl) fn pirogusu_spawn_splash(&mut self, k: usize) {
        if (k as u8 ^ self.game_state.frame.frame_counter) & 3 != 0 {
            return;
        }
        let x =
            PIROGUSU_SPAWN_SPLASH_SPLASH_JITTER_OFFSETS[(self.get_random_number() & 3) as usize];
        let y =
            PIROGUSU_SPAWN_SPLASH_SPLASH_JITTER_OFFSETS[(self.get_random_number() & 3) as usize];
        let j = self.garnish_alloc_low();
        if j >= 0 {
            let j_usize = j as usize;
            let value = 11;
            self.garnish_slot_view_mut(j_usize).set_garnish_type(value);
            self.game_state.sprites.garnish_runtime.set_active_type(11);
            self.garnish_set_x(j_usize, self.sprite_get_x(k).wrapping_add(u16::from(x)));
            self.garnish_set_y(
                j_usize,
                self.sprite_get_y(k)
                    .wrapping_add(u16::from(y))
                    .wrapping_add(16),
            );
            let value = 15;
            self.garnish_slot_view_mut(j_usize).set_countdown(value);
        }
    }

    pub(in crate::zelda_rtl) fn lightning_spawn_garnish(&mut self, k: usize) {
        let j = self.garnish_alloc_overwrite_old_marked(0x1de475);

        let value = 9;
        self.garnish_slot_view_mut(j).set_garnish_type(value);
        self.game_state.sprites.garnish_runtime.set_active_type(9);
        let value = self.sprite_slot_view(k).a();
        self.garnish_slot_view_mut(j).set_sprite(value);
        let value = self.sprite_slot_view(k).x_low();
        self.garnish_slot_view_mut(j).set_x_low(value);
        let value = self.sprite_slot_view(k).x_high();
        self.garnish_slot_view_mut(j).set_x_high(value);
        self.garnish_set_y(j, self.sprite_get_y(k).wrapping_add(16));
        let value = 32;
        self.garnish_slot_view_mut(j).set_countdown(value);
    }

    pub(in crate::zelda_rtl) fn laser_beam_build_up_garnish(&mut self, k: usize) {
        let j = self.garnish_alloc_overwrite_old_marked(0x1ea488);

        let value = 4;
        self.garnish_slot_view_mut(j).set_garnish_type(value);
        self.game_state.sprites.garnish_runtime.set_active_type(4);
        self.garnish_set_x(j, self.sprite_get_x(k));
        self.garnish_set_y(j, self.sprite_get_y(k).wrapping_add(16));
        let value = 16;
        self.garnish_slot_view_mut(j).set_countdown(value);
        let value = self.sprite_slot_view(k).graphics();
        self.garnish_slot_view_mut(j).set_oam_flags(value);
        let value = k as u8;
        self.garnish_slot_view_mut(j).set_sprite(value);
        let value = self.sprite_slot_view(k).floor();
        self.garnish_slot_view_mut(j).set_floor(value);
    }

    pub(in crate::zelda_rtl) fn laser_eye_fire_beam(&mut self, k: usize) {
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(k, 0x95, &mut info);
        if j >= 0 {
            let j = j as usize;
            let i = self.sprite_slot_view(k).direction() as usize;
            self.sprite_slot_view_mut(j)
                .set_graphics((i as u8 & 2) >> 1);
            self.sprite_set_x(
                j,
                info.r0_x
                    .wrapping_add_signed(i16::from(LASER_EYE_FIRE_BEAM_SPAWN_XY[i])),
            );
            self.sprite_set_y(
                j,
                info.r2_y
                    .wrapping_add_signed(i16::from(LASER_EYE_FIRE_BEAM_SPAWN_XY[i + 2])),
            );
            self.sprite_slot_view_mut(j)
                .set_x_velocity(LASER_EYE_FIRE_BEAM_SPAWN_XYVEL[i] as u8);
            self.sprite_slot_view_mut(j)
                .set_y_velocity(LASER_EYE_FIRE_BEAM_SPAWN_XYVEL[i + 2] as u8);
            self.sprite_slot_view_mut(j).set_flags2(0x20);
            self.sprite_slot_view_mut(j).set_a(0x20);
            self.sprite_slot_view_mut(j).set_oam_flags(5);
            self.sprite_slot_view_mut(j).set_deflection_bits(0x48);
            self.sprite_slot_view_mut(j).set_ignore_projectile(0x48);
            self.sprite_slot_view_mut(j).set_delay_main(5);
            if self.game_state.inventory.items.shield_type() == 3 {
                self.sprite_slot_view_mut(j).set_flags5(32);
            }
            self.sprite_sfx_queue_sfx3_with_pan(k, 0x19);
        }
    }

    pub(in crate::zelda_rtl) fn get_position_relative_to_the_great_overlord_ganon(&mut self, k: usize) {
        let j = self.sprite_slot_view(0).direction() as usize;
        let home = self.armos_knight_home_position(k);
        let x = home.x();
        let y = home.y();
        self.sprite_set_x(
            k,
            x.wrapping_add_signed(i16::from(
                GET_POSITION_RELATIVE_TO_THE_GREAT_OVERLORD_GANON_X_OFFSETS[j],
            )),
        );
        self.sprite_set_y(
            k,
            y.wrapping_add_signed(i16::from(
                GET_POSITION_RELATIVE_TO_THE_GREAT_OVERLORD_GANON_Y_OFFSETS[j],
            )),
        );
    }

    pub(in crate::zelda_rtl) fn sasha_idle(&mut self, k: usize) {
        let inventory = &self.game_state.inventory.items;
        let resources = &self.game_state.inventory.player_resources;
        if resources.pendant_flags() & 4 == 0 {
            if self.sprite_show_solicited_message(k, 0x32) & 0x100 != 0 {
                self.sprite_slot_view_mut(k).set_ai_state(1);
            }
        } else if !inventory.has_boots() {
            let m = if self
                .game_state
                .inventory
                .save_progress
                .map_icons_indicator()
                >= 3
            {
                0x38
            } else {
                0x39
            };
            if self.sprite_show_solicited_message(k, m) & 0x100 != 0 {
                self.sprite_slot_view_mut(k).set_ai_state(2);
            }
        } else if inventory.ice_rod() == 0 {
            self.sprite_show_solicited_message(k, 0x37);
        } else if resources.pendant_flags() & 7 != 7 {
            self.sprite_show_solicited_message(k, 0x34);
        } else if inventory.sword_type() < 2 {
            self.sprite_show_solicited_message(k, 0x30);
        } else {
            self.sprite_show_solicited_message(k, 0x31);
        }
        let graphics = self.game_state.frame.frame_counter >> 5 & 1;
        self.sprite_slot_view_mut(k).set_graphics(graphics);
    }

    pub(in crate::zelda_rtl) fn old_man_revert_to_sprite(&mut self, k: usize) {
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(k, 0xad, &mut info);
        if j < 0 {
            return;
        }
        let j = j as usize;
        let tagalong = self.tagalong_slot(k);
        let direction = tagalong.direction();
        let y = tagalong.y();
        let x = tagalong.x();
        self.sprite_slot_view_mut(j).set_direction(direction);
        self.sprite_slot_view_mut(j).set_head_direction(direction);
        let floor = self.game_state.player.follower_link.lower_level_state();
        self.sprite_set_y(j, y.wrapping_add(2));
        self.sprite_set_x(j, x.wrapping_add(2));
        self.sprite_slot_view_mut(j).set_floor(floor);
        self.sprite_slot_view_mut(j).set_ignore_projectile(1);
        self.sprite_slot_view_mut(j).set_subtype2(1);
        self.old_man_enable_cutscene();
        self.follower_state_mut().set_indicator(0);
        self.follower_link_state_mut().set_speed_setting(0);
    }

    /// ROM: `OldMan_EnableCutscene`
    pub(in crate::zelda_rtl) fn old_man_enable_cutscene(&mut self) {
        self.follower_link_state_mut().immobilize();
        self.follower_link_state_mut()
            .set_sprite_damage_disable_timer(1);
    }

    /// Source suffix after Sprite_OldMan's `Link_ReceiveItem(0x1a, 0)`:
    /// the starting point, cutscene enable, and the shuffle-away velocities.
    pub(in crate::zelda_rtl) fn complete_old_man_mirror_item_receipt(&mut self, k: usize) {
        self.game_state.inventory.save_progress.set_which_starting_point(1);
        self.old_man_enable_cutscene();
        self.sprite_slot_view_mut(k).set_delay_main(48);
        self.sprite_slot_view_mut(k).set_x_velocity(8);
        self.sprite_slot_view_mut(k).set_y_velocity(4);
        self.sprite_slot_view_mut(k).set_direction(3);
        self.sprite_slot_view_mut(k).set_head_direction(3);
    }

    pub(in crate::zelda_rtl) fn sprite_ad_old_man(&mut self, k: usize) {
        self.old_mountain_man_draw(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }

        match self.sprite_slot_view(k).subtype2() {
            0 => match self.sprite_slot_view(k).ai_state() {
                0 => {
                    self.sprite_track_body_to_head(k);
                    let dir = self.sprite_direction_to_face_link(k) ^ 3;
                    self.sprite_slot_view_mut(k).set_head_direction(dir);
                    let j = self.sprite_show_message_on_contact(k, 0x9c);
                    if j & 0x100 != 0 {
                        self.sprite_slot_view_mut(k).set_direction(j as u8);
                        self.sprite_slot_view_mut(k).set_head_direction(j as u8);
                        self.sprite_slot_view_mut(k).set_ai_state(1);
                    }
                }
                1 => {
                    self.follower_state_mut().set_indicator(4);
                    self.sprite_become_follower(k);
                    self.game_state.inventory.save_progress.set_which_starting_point(5);
                    self.sprite_slot_view_mut(k).set_state(0);
                    self.cache_camera_properties();
                }
                _ => {}
            },
            1 => {
                self.sprite_move_xy(k);
                match self.sprite_slot_view(k).ai_state() {
                    0 => {
                        self.sprite_slot_view_mut(k).increment_ai_state();
                        self.follower_link_state_mut().set_item_receipt_method(0);
                        self.link_receive_item(0x1a, 0);
                        self.complete_old_man_mirror_item_receipt(k);
                    }
                    1 => {
                        self.old_man_enable_cutscene();
                        if self.sprite_slot_view(k).delay_main() == 0 {
                            self.sprite_slot_view_mut(k).increment_ai_state();
                        }
                        let graphics = ((k as u8) ^ self.game_state.frame.frame_counter) >> 3 & 1;
                        self.sprite_slot_view_mut(k).set_graphics(graphics);
                    }
                    2 => {
                        self.sprite_slot_view_mut(k).set_head_direction(0);
                        self.sprite_slot_view_mut(k).set_direction(0);
                        let j = self
                            .game_state
                            .sprites
                            .garnish_runtime
                            .active_overlord_index() as usize;
                        let overlord = self.overlord_slot_view(j);
                        let x = overlord.x();
                        let y = overlord.y();
                        if y >= self.sprite_get_y(k) {
                            self.sprite_slot_view_mut(k).increment_ai_state();
                            self.sprite_slot_view_mut(k).set_y_velocity(0);
                            self.sprite_slot_view_mut(k).set_x_velocity(0);
                        } else {
                            let pt = self.sprite_project_speed_towards_location(k, x, y, 8);
                            self.sprite_slot_view_mut(k).set_y_velocity(pt.y);
                            self.sprite_slot_view_mut(k).set_x_velocity(pt.x);
                            let graphics =
                                ((k as u8) ^ self.game_state.frame.frame_counter) >> 3 & 1;
                            self.sprite_slot_view_mut(k).set_graphics(graphics);
                            self.old_man_enable_cutscene();
                        }
                    }
                    3 => {
                        self.sprite_slot_view_mut(k).set_state(0);
                        self.follower_link_state_mut().clear_immobilized();
                        self.follower_link_state_mut()
                            .clear_sprite_damage_disable_timer();
                    }
                    _ => {}
                }
            }
            2 => {
                self.sprite_behave_as_barrier(k);
                if self.sprite_slot_view(k).ai_state() != 0 {
                    self.game_state.inventory.player_resources.set_heart_filler(160);
                    self.sprite_slot_view_mut(k).set_ai_state(0);
                }
                let j = if self.game_state.inventory.save_progress.progress_indicator() >= 3 {
                    2
                } else {
                    self.game_state.inventory.items.moon_pearl() as usize
                };
                if self.sprite_show_solicited_message(k, SPRITE_AD_OLD_MAN_OLD_MOUNTAIN_MAN_MSGS[j])
                    & 0x100
                    != 0
                {
                    self.sprite_slot_view_mut(k).increment_ai_state();
                }
            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn sprite_39_locksmith(&mut self, k: usize) {
        self.middle_aged_man_draw(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        self.sprite_behave_as_barrier(k);

        match self.sprite_slot_view(k).ai_state() {
            0 => {
                self.sprite_show_solicited_message(k, 0x107);
                let bak = self.sprite_slot_view(k).x_low();
                self.sprite_slot_view_mut(k).subtract_x_low(16);
                self.sprite_get16_bit_coords(k);
                self.sprite_slot_view_mut(k).set_x_velocity(1);
                self.sprite_slot_view_mut(k).set_y_velocity(1);
                // ROM $06:BCE6 JSL $06:E496
                if self.sprite_check_tile_collision(k) == 0 {
                    self.sprite_slot_view_mut(k).increment_ai_state();
                    if self.game_state.sprites.follower_runtime.indicator() != 0 {
                        self.sprite_slot_view_mut(k).set_ai_state(5);
                    }
                }
                self.sprite_slot_view_mut(k).set_x_low(bak);
            }
            1 => {
                self.follower_state_mut().set_indicator(9);
                self.follower_state_mut().set_appearance_none_flag(0);
                self.load_follower_graphics();
                self.follower_initialize();
                self.start_shared_message_timer(0x40);
                self.sprite_slot_view_mut(k).set_state(0);
            }
            2 => {
                if self.sprite_check_if_link_is_busy() {
                    return;
                }
                let j = if self.game_state.sprites.follower_runtime.dropped() != 0 {
                    self.sprite_show_solicited_message(k, 0x109)
                } else {
                    self.sprite_show_message_on_contact(k, 0x109)
                };
                if j & 0x100 != 0 {
                    self.sprite_slot_view_mut(k).set_ai_state(3);
                }
            }
            3 => {
                if self.multiselect_choice().value() == 0 {
                    if self.game_state.sprites.follower_runtime.dropped() != 0 {
                        self.sprite_show_message_unconditional(0x10c);
                        self.sprite_slot_view_mut(k).set_ai_state(2);
                    } else {
                        self.follower_link_state_mut().set_item_receipt_method(0);
                        self.link_receive_item(0x16, 0);
                        self.game_state.inventory.save_progress.or_progress_indicator_3(0x10);
                        self.sprite_slot_view_mut(k).set_ai_state(4);
                        self.follower_state_mut().set_indicator(0);
                    }
                } else {
                    self.sprite_show_message_unconditional(0x10a);
                    self.sprite_slot_view_mut(k).set_ai_state(2);
                }
            }
            4 => {
                self.sprite_show_solicited_message(k, 0x10b);
            }
            5 => {
                self.sprite_show_solicited_message(k, 0x107);
            }
            _ => {}
        }
    }
}
