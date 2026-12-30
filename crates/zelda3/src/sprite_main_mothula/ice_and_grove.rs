//! Wizzbeam, Kyameron, Pengator, Haunted Grove animals, Kholdstare, Kodongo, and Mad Batter.

use super::*;

impl ZeldaState {
    pub(in crate::zelda_rtl) fn mothula_draw_marked(&mut self, k: usize) {
        self.mothula_draw(k);
    }

    pub(in crate::zelda_rtl) fn sprite_wizzbeam(&mut self, k: usize) {
        self.wizzbeam_draw(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.xor_oam_flags(6);
        sprite.increment_subtype2();
        if self.sprite_slot_view(k).ai_state() == 0 {
            self.sprite_check_damage_to_link(k);
        }
        self.sprite_move_xy(k);
        if self.sprite_check_tile_collision(k) != 0 {
            self.sprite_slot_view_mut(k).set_state(0);
        }
    }

    pub(in crate::zelda_rtl) fn sprite_9_b_wizzrobe(&mut self, k: usize) {
        const RELOCATE: u8 = 0;
        const APPEAR: u8 = 1;
        const ATTACK: u8 = 2;
        const DISAPPEAR: u8 = 3;

        if self.sprite_slot_view(k).c() != 0 {
            self.sprite_wizzbeam(k);
            return;
        }

        if self.sprite_slot_view(k).ai_state() == RELOCATE
            || ((self.sprite_slot_view(k).ai_state() & 1) != 0
                && (self.sprite_slot_view(k).delay_main() & 1) != 0)
        {
            self.sprite_prep_oam_coord(k);
        } else {
            self.wizzrobe_draw(k);
        }

        if self.sprite_return_if_inactive(k) {
            return;
        }
        if self.sprite_return_if_recoiling(k) {
            return;
        }
        self.sprite_slot_view_mut(k).set_ignore_projectile(1);

        match self.sprite_slot_view(k).ai_state() {
            RELOCATE => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_x_velocity(1);
                    sprite.set_y_velocity(1);
                    // ROM $1E:9D3D -> $1E:8B2E, $1E:9D8B -> $1E:8B2E -> $06:E496
                    if self.sprite_check_tile_collision(k) == 0 {
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.set_ai_state(APPEAR);
                        sprite.set_delay_main(63);
                        let j = self.sprite_direction_to_face_link(k);
                        self.sprite_slot_view_mut(k).set_direction(j);
                        self.sprite_slot_view_mut(k)
                            .set_graphics(WIZZROBE_CLOAK_GRAPHICS[usize::from(j)]);
                    } else {
                        self.sprite_slot_view_mut(k).set_state(0);
                    }
                }
            }
            APPEAR => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_ai_state(ATTACK);
                    sprite.set_delay_main(63);
                }
            }
            ATTACK => {
                self.sprite_slot_view_mut(k).set_ignore_projectile(0);
                self.sprite_check_damage_to_and_from_link(k);
                let j = self.sprite_slot_view(k).delay_main();
                if j == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_ai_state(DISAPPEAR);
                    sprite.set_delay_main(63);
                    return;
                }
                if j == 32 {
                    self.wizzrobe_fire_beam(k);
                }
                let value = WIZZROBE_ATTACK_GRAPHICS[usize::from(j >> 3)]
                    + WIZZROBE_ATTACK_DIRECTION_GRAPHICS
                        [usize::from(self.sprite_slot_view(k).direction())];
                self.sprite_slot_view_mut(k).set_graphics(value);
            }
            DISAPPEAR => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    if self.sprite_slot_view(k).b() != 0 {
                        self.sprite_slot_view_mut(k).set_state(0);
                    }
                    self.sprite_slot_view_mut(k).set_ai_state(RELOCATE);
                    // ROM Sprite_9B_Wizzrobe $1E:9E03: `JSL GetRandomNumber : AND : ADC` consumes the RNG carry-out (the C port drops it).
                    let delay = self.get_random_number_with_carry().masked_adc(31, 32);
                    self.sprite_slot_view_mut(k).set_delay_main(delay);
                }
            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn sprite_9_a_kyameron(&mut self, k: usize) {
        const WAIT: u8 = 0;
        const SURFACE: u8 = 1;
        const CHOOSE_DIRECTION: u8 = 2;
        const LEAP: u8 = 3;
        const SPLASH: u8 = 4;

        if self.sprite_slot_view(k).ai_state() == WAIT {
            self.sprite_prep_oam_coord(k);
        } else {
            self.kyameron_draw(k);
        }

        if self.sprite_return_if_inactive(k) {
            return;
        }
        if self.sprite_return_if_recoiling(k) {
            return;
        }
        self.sprite_slot_view_mut(k).set_ignore_projectile(1);

        match self.sprite_slot_view(k).ai_state() {
            WAIT => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.sprite_slot_view_mut(k).set_ai_state(SURFACE);
                    // ROM Sprite_9A_Kyameron $1E:9EAD: `JSL GetRandomNumber : AND : ADC` consumes the RNG carry-out (the C port drops it).
                    let delay = self.get_random_number_with_carry().masked_adc(63, 96);
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_delay_main(delay);
                    sprite.set_x_low(sprite.view().a());
                    sprite.set_x_high(sprite.view().b());
                    sprite.set_y_low(sprite.view().c());
                    sprite.set_y_high(sprite.view().head_direction());
                    sprite.set_subtype2(5);
                    sprite.set_graphics(8);
                }
            }
            SURFACE => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_delay_main(31);
                    sprite.set_ai_state(CHOOSE_DIRECTION);
                }
                self.sprite_slot_view_mut(k).decrement_subtype2();
                if sign8(self.sprite_slot_view(k).subtype2()) {
                    self.sprite_slot_view_mut(k).set_subtype2(5);
                    let value =
                        (self.sprite_slot_view(k).graphics().wrapping_add(1) & 3).wrapping_add(8);
                    self.sprite_slot_view_mut(k).set_graphics(value);
                }
            }
            CHOOSE_DIRECTION => {
                let j = self.sprite_slot_view(k).delay_main();
                if j == 0 {
                    self.sprite_slot_view_mut(k).set_ai_state(LEAP);
                    let idx = usize::from(
                        self.sprite_is_below_link(k).a * 2 + self.sprite_is_right_of_link(k).a,
                    );
                    self.sprite_slot_view_mut(k)
                        .set_x_velocity(KYAMERON_X_VELOCITIES[idx] as u8);
                    self.sprite_slot_view_mut(k)
                        .set_y_velocity(KYAMERON_Y_VELOCITIES[idx] as u8);
                } else {
                    if j == 7 {
                        self.sprite_set_y(k, self.sprite_get_y(k).wrapping_sub(29));
                    }
                    self.sprite_slot_view_mut(k)
                        .set_graphics(KYAMERON_COAGULATE_GRAPHICS[usize::from(j >> 2)]);
                }
            }
            LEAP => {
                self.sprite_slot_view_mut(k).set_ignore_projectile(0);
                let mut should_disperse = false;
                if !self.sprite_check_damage_to_and_from_link(k) {
                    self.sprite_move_xy(k);
                    let j = self.sprite_check_tile_collision(k);
                    if (j & 3) != 0 {
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.set_x_velocity((0u8).wrapping_sub(sprite.view().x_velocity()));
                        sprite.increment_anim_clock();
                    }
                    if (j & 12) != 0 {
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.set_y_velocity((0u8).wrapping_sub(sprite.view().y_velocity()));
                        sprite.increment_anim_clock();
                    }
                    if self.sprite_slot_view(k).anim_clock() >= 3 {
                        should_disperse = true;
                    }
                } else {
                    should_disperse = true;
                }
                if should_disperse {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_ai_state(SPLASH);
                    sprite.set_delay_main(15);
                    self.sprite_sfx_queue_sfx2_with_pan(k, 0x28);
                }
                self.sprite_slot_view_mut(k).increment_subtype2();
                let value = KYAMERON_MOVING_GRAPHICS
                    [usize::from((self.sprite_slot_view(k).subtype2() >> 3) & 3)];
                self.sprite_slot_view_mut(k).set_graphics(value);
                if (((k as u8) ^ self.game_state.frame.frame_counter) & 7) == 0 {
                    let x = u16::from(self.get_random_number() & 0x0f).wrapping_sub(4);
                    let y = u16::from(self.get_random_number() & 0x0f).wrapping_sub(4);
                    self.sprite_garnish_spawn_sparkle(k, x, y);
                }
            }
            SPLASH => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_anim_clock(0);
                    sprite.set_ai_state(WAIT);
                    sprite.set_z(0);
                    sprite.set_delay_main(64);
                } else {
                    let graphics = (self.sprite_slot_view(k).delay_main() >> 2) + 15;
                    self.sprite_slot_view_mut(k).set_graphics(graphics);
                }
            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn sprite_99_pengator(&mut self, k: usize) {
        if self.pengator_before_ai(k) {
            self.pengator_after_movement(k);
        }
    }

    pub(in crate::zelda_rtl) fn pengator_before_ai(&mut self, k: usize) -> bool {
        // $1E:A196..A1BA: graphics/draw call and collision-reset prefix.

        let value = self.sprite_slot_view(k).a().wrapping_add(
            PENGATOR_GRAPHICS_BY_DIRECTION[usize::from(self.sprite_slot_view(k).direction())],
        );
        self.sprite_slot_view_mut(k).set_graphics(value);
        self.pengator_draw(k);

        let _hit = self.sprite_slot_view(k).f() != 0;

        if self.sprite_slot_view(k).f() != 0
            || (self.sprite_slot_view(k).wall_collision() & 15) != 0
        {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_ai_state(0);
            sprite.set_x_velocity(0);
            sprite.set_y_velocity(0);
        }
        // $1E:A1BB..A1E1: full active control, calls own only their opcodes.

        if self.sprite_return_if_inactive(k) {
            return false;
        }

        if self.sprite_return_if_recoiling(k) {
            return false;
        }

        self.sprite_check_damage_to_and_from_link(k);

        self.sprite_move_xyz(k);

        self.sprite_slot_view_mut(k).subtract_z_velocity(2);
        if sign8(self.sprite_slot_view(k).z()) {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_z_velocity(0);
            sprite.set_z(0);
        }

        self.sprite_check_tile_collision(k);

        {
        }

        true
    }

    pub(in crate::zelda_rtl) fn pengator_after_movement(&mut self, k: usize) {
        const FACE_LINK: u8 = 0;
        const START_SLIDE: u8 = 1;
        const JUMP: u8 = 2;
        const SLIDE: u8 = 3;

        match self.sprite_slot_view(k).ai_state() {
            FACE_LINK => {
                let value = self.sprite_direction_to_face_link(k);

                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_direction(value);
                sprite.set_ai_state(START_SLIDE);
            }
            START_SLIDE => {
                if (((k as u8) ^ self.game_state.frame.frame_counter) & 3) == 0 {
                    let mut flag = false;
                    let j = usize::from(self.sprite_slot_view(k).direction());
                    if self.sprite_slot_view(k).x_velocity()
                        != FLUTE_BOY_ANIMAL_X_VELOCITIES[j] as u8
                    {
                        let value = self
                            .sprite_slot_view(k)
                            .x_velocity()
                            .wrapping_add(PENGATOR_AXIS_VELOCITIES[j] as u8);
                        self.sprite_slot_view_mut(k).set_x_velocity(value);
                        flag = true;
                    }

                    if self.sprite_slot_view(k).y_velocity() != ZAZAK_Y_VELOCITIES[j] as u8 {
                        let value = self
                            .sprite_slot_view(k)
                            .y_velocity()
                            .wrapping_add(PENGATOR_AXIS_VELOCITIES[j + 2] as u8);
                        self.sprite_slot_view_mut(k).set_y_velocity(value);
                        flag = true;
                    }

                    if !flag {
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.set_delay_main(15);
                        sprite.set_ai_state(JUMP);
                    }
                }

                let next_a = (self.game_state.frame.frame_counter & 4) >> 2;
                self.sprite_slot_view_mut(k).set_a(next_a);
            }
            JUMP => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.sprite_slot_view_mut(k).increment_ai_state();
                } else if self.sprite_slot_view(k).delay_main() == 5 {
                    self.sprite_slot_view_mut(k).set_z_velocity(24);
                }


                let value =
                    PENGATOR_JUMP_GRAPHICS[usize::from(self.sprite_slot_view(k).delay_main() >> 2)];
                self.sprite_slot_view_mut(k).set_a(value);
            }
            SLIDE => {
                if ((((k as u8) ^ self.game_state.frame.frame_counter) & 7)
                    | self.sprite_slot_view(k).z())
                    == 0
                {
                    let i = usize::from(self.sprite_slot_view(k).direction());
                    let base = usize::from(i >= 2) * 4;
                    let x_random = self.get_random_number();

                    let x = PENGATOR_GARNISH_X_OFFSETS[usize::from(x_random & 3) + base];
                    let y_random = self.get_random_number();

                    let y = PENGATOR_GARNISH_Y_OFFSETS[usize::from(y_random & 3) + base];
                    self.sprite_garnish_spawn_sparkle_limited(k, x as i16 as u16, y as i16 as u16);
                }

            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn sprite_9_e_haunted_grove_ostritch(&mut self, k: usize) {
        const WAIT_FOR_FLUTE: u8 = 0;
        const FLEE: u8 = 1;

        self.flute_boy_ostrich_draw(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }

        match self.sprite_slot_view(k).ai_state() {
            WAIT_FOR_FLUTE => {
                let value = if (self.game_state.frame.frame_counter & 0x18) != 0 {
                    3
                } else {
                    0
                };
                self.sprite_slot_view_mut(k).set_graphics(value);
                if self
                    .game_state
                    .sprites
                    .garnish_runtime
                    .haunted_grove_flute_event_latch()
                    != 0
                {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_ai_state(FLEE);
                    sprite.set_y_velocity((-8i8) as u8);
                    sprite.set_x_velocity((-16i8) as u8);
                }
            }
            FLEE => {
                self.sprite_move_xyz(k);
                self.sprite_slot_view_mut(k).subtract_z_velocity(2);
                if sign8(self.sprite_slot_view(k).z()) {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_z_velocity(32);
                    sprite.set_z(0);
                    sprite.set_subtype2(0);
                    sprite.set_a(0);
                }
                self.sprite_slot_view_mut(k).increment_subtype2();
                if (self.sprite_slot_view(k).subtype2() & 7) == 0
                    && self.sprite_slot_view(k).a() != 3
                {
                    self.sprite_slot_view_mut(k).add_a(1);
                }
                let graphics = FLUTE_BOY_OSTRICH_GRAPHICS[usize::from(self.sprite_slot_view(k).a())];
                self.sprite_slot_view_mut(k).set_graphics(graphics);
            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn sprite_9_f_haunted_grove_rabbit(&mut self, k: usize) {
        const WAIT_FOR_FLUTE: u8 = 0;
        const FLEE: u8 = 1;

        let value = (self.sprite_slot_view(k).oam_flags() & !0x40)
            | FLUTE_BOY_ANIMAL_OAM_FLAGS[usize::from(self.sprite_slot_view(k).direction())];
        self.sprite_slot_view_mut(k).set_oam_flags(value);
        // ROM $1E:9A7B JSL $06:DBF0
        self.sprite_draw_single_large(k);

        match self.sprite_slot_view(k).ai_state() {
            WAIT_FOR_FLUTE => {
                self.sprite_slot_view_mut(k).set_graphics(3);
                if self
                    .game_state
                    .sprites
                    .garnish_runtime
                    .haunted_grove_flute_event_latch()
                    != 0
                {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_ai_state(FLEE);
                    sprite.xor_direction(1);
                    let value = FLUTE_BOY_ANIMAL_X_VELOCITIES
                        [usize::from(self.sprite_slot_view(k).direction())]
                        as u8;
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_x_velocity(value);
                    sprite.set_y_velocity((-8i8) as u8);
                }
            }
            FLEE => {
                self.sprite_move_xyz(k);
                self.sprite_slot_view_mut(k).subtract_z_velocity(3);
                if sign8(self.sprite_slot_view(k).z()) {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_z_velocity(24);
                    sprite.set_z(0);
                    sprite.set_subtype2(0);
                    sprite.set_a(0);
                }
                self.sprite_slot_view_mut(k).increment_subtype2();
                if (self.sprite_slot_view(k).subtype2() & 3) == 0
                    && self.sprite_slot_view(k).a() != 2
                {
                    self.sprite_slot_view_mut(k).add_a(1);
                }
                let graphics = FLUTE_BOY_ANIMAL_GRAPHICS[usize::from(self.sprite_slot_view(k).a())];
                self.sprite_slot_view_mut(k).set_graphics(graphics);
            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn sprite_a0_haunted_grove_bird(&mut self, k: usize) {
        const WAIT_FOR_FLUTE: u8 = 0;
        const ASCEND: u8 = 1;
        const DESCEND: u8 = 2;

        if self.sprite_slot_view(k).graphics() == 3 {
            self.haunted_grove_bird_blink(k);
        }
        let value = (self.sprite_slot_view(k).oam_flags() & !0x40)
            | FLUTE_BOY_ANIMAL_OAM_FLAGS[usize::from(self.sprite_slot_view(k).direction())];
        self.sprite_slot_view_mut(k).set_oam_flags(value);
        let cur = self.game_state.oam.current_pointer();
        self.oam_state_mut()
            .set_current_pointer(cur.wrapping_add(4));
        let ext = self.game_state.oam.current_extended_pointer();
        self.oam_state_mut()
            .set_current_extended_pointer(ext.wrapping_add(1));
        self.sprite_slot_view_mut(k).subtract_flags2(1);
        // ROM $1E:9B15 JSL $06:DBF0
        self.sprite_draw_single_large(k);
        self.sprite_slot_view_mut(k).add_flags2(1);
        self.sprite_move_xyz(k);

        match self.sprite_slot_view(k).ai_state() {
            WAIT_FOR_FLUTE => {
                let value = if (self.game_state.frame.frame_counter & 0x18) != 0 {
                    0
                } else {
                    3
                };
                self.sprite_slot_view_mut(k).set_graphics(value);
                if self
                    .game_state
                    .sprites
                    .garnish_runtime
                    .haunted_grove_flute_event_latch()
                    != 0
                {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_ai_state(ASCEND);
                    sprite.xor_direction(1);
                    let value = FLUTE_BOY_ANIMAL_X_VELOCITIES
                        [usize::from(self.sprite_slot_view(k).direction())]
                        as u8;
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_x_velocity(value);
                    sprite.set_delay_main(32);
                    sprite.set_z_velocity(16);
                    sprite.set_y_velocity((-8i8) as u8);
                }
            }
            ASCEND => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.sprite_slot_view_mut(k).add_z_velocity(2);
                    if !sign8(self.sprite_slot_view(k).z_velocity().wrapping_sub(0x10)) {
                        self.sprite_slot_view_mut(k).set_ai_state(DESCEND);
                    }
                }
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.increment_subtype2();
                sprite.set_graphics(((sprite.view().subtype2() >> 1) & 1) + 1);
            }
            DESCEND => {
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_graphics(1);
                sprite.decrement_z_velocity();
                if sign8(self.sprite_slot_view(k).z_velocity().wrapping_add(15)) {
                    self.sprite_slot_view_mut(k).set_ai_state(ASCEND);
                }
            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn haunted_grove_bird_blink(&mut self, k: usize) {
        let Some((x, y, flags)) = self.sprite_prep_oam_coord_or_double_ret(k) else {
            return;
        };
        let oam = self.game_state.oam.current_pointer_usize();
        let j = usize::from(self.sprite_slot_view(k).direction());
        self.oam_state_mut().write_entry(
            oam,
            x.wrapping_add(FLUTE_BOY_BIRD_X_OFFSETS[j] as i16 as u16) as u8,
            y as u8,
            0xae,
            flags | FLUTE_BOY_ANIMAL_OAM_FLAGS[j],
        );
        self.sprite_correct_oam_entries(k, 0, 0);
    }

    pub(in crate::zelda_rtl) fn sprite_a4_falling_ice(&mut self, k: usize) {
        if self.sprite_slot_view(k).c() == 0 {
            if self.sprite_return_if_inactive(k) {
                return;
            }
            if self.sprite_slot_view(2).state() < 9
                && self.sprite_slot_view(3).state() < 9
                && self.sprite_slot_view(4).state() < 9
            {
                self.sprite_slot_view_mut(k).set_state(0);
            }
            self.generate_iceball(k);
            return;
        }

        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.set_ignore_projectile(1);
        sprite.set_object_priority(0x30);
        // ROM $1E:973D JSL $06:DBF0
        self.sprite_draw_single_large(k);
        if self.sprite_slot_view(k).ai_state() == 0 {
            self.sprite_slot_view_mut(k).xor_flags3(16);
        }
        if self.sprite_return_if_inactive(k) {
            return;
        }
        if self.sprite_slot_view(k).delay_main() != 0 {
            if self.sprite_slot_view(k).delay_main() == 1 {
                self.sprite_slot_view_mut(k).set_state(0);
            }
            let graphics = (self.sprite_slot_view(k).delay_main() >> 3) + 2;
            self.sprite_slot_view_mut(k).set_graphics(graphics);
            return;
        }

        // ROM $1E:9766
        self.sprite_move_xy(k);
        let mut hit_solid = false;
        if self.sprite_slot_view(k).ai_state() != 0 {
            self.sprite_check_damage_to_link(k);
            // ROM $1E:9771 -> $1E:8B2E -> $06:E496
            hit_solid = self.sprite_check_tile_collision(k) != 0;
        }
        if self.sprite_slot_view(k).ai_state() == 0 || !hit_solid {
            let old_z = self.sprite_slot_view(k).z();
            // ROM $1E:977A
            self.sprite_move_z(k);
            if !sign8(self.sprite_slot_view(k).z_velocity().wrapping_add(64)) {
                self.sprite_slot_view_mut(k).subtract_z_velocity(3);
            }
            if !(sign8(old_z ^ self.sprite_slot_view(k).z()) && sign8(self.sprite_slot_view(k).z()))
            {
                return;
            }
            self.sprite_slot_view_mut(k).set_z(0);
            if self.sprite_slot_view(k).ai_state() == 0 {
                self.sprite_slot_view_mut(k).set_state(0);
                self.ice_ball_split(k);
                return;
            }
        }
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.set_delay_main(15);
        sprite.set_oam_flags(4);
        if !self.game_state.system_signals.has_sound_effect_1() {
            self.sprite_sfx_queue_sfx2_with_pan(k, 0x1e);
            self.sprite_slot_view_mut(k).set_graphics(3);
        }
    }

    pub(in crate::zelda_rtl) fn sprite_a1_freezor(&mut self, k: usize) {
        const HIDDEN: u8 = 0;
        const EMERGE: u8 = 1;
        const ATTACK: u8 = 2;
        const MELT: u8 = 3;

        self.freezor_draw(k);
        if self.sprite_slot_view(k).state() != 9 {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_ai_state(MELT);
            sprite.set_delay_main(31);
            sprite.set_ignore_projectile(31);
            sprite.set_state(9);
            sprite.set_hit_timer(0);
        }
        if self.sprite_return_if_inactive(k) {
            return;
        }
        if self.sprite_slot_view(k).ai_state() != MELT && self.sprite_return_if_recoiling(k) {
            return;
        }

        match self.sprite_slot_view(k).ai_state() {
            HIDDEN => {
                self.sprite_slot_view_mut(k).increment_ignore_projectile();
                if self.sprite_is_right_of_link(k).b.wrapping_add(16) < 32 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_ai_state(EMERGE);
                    sprite.set_delay_main(32);
                }
            }
            EMERGE => {
                let projectile_flag = self.sprite_slot_view(k).delay_main();
                self.sprite_slot_view_mut(k).set_ignore_projectile(projectile_flag);
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.sprite_slot_view_mut(k).set_ai_state(ATTACK);
                    let x = self.sprite_get_x(k).wrapping_sub(5);
                    let y = self.sprite_get_y(k);
                    self.dungeon_update_tile_map_with_common_tile(x, y, 8);
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_delay_aux1(96);
                    sprite.set_direction(2);
                    sprite.set_delay_main(80);
                } else {
                    let value = if (self.sprite_slot_view(k).delay_main() & 1) != 0 {
                        (-16i8) as u8
                    } else {
                        16
                    };
                    self.sprite_slot_view_mut(k).set_x_velocity(value);
                    self.sprite_move_x(k);
                }
            }
            ATTACK => {
                self.sprite_check_damage_to_link(k);
                if self.sprite_check_damage_from_link(k) != 0 {
                    self.sprite_slot_view_mut(k).set_hit_timer(0);
                }
                if self.sprite_slot_view(k).delay_aux1() != 0
                    && (((k as u8) ^ self.game_state.frame.frame_counter) & 7) == 0
                {
                    let x = FREEZOR_SPARKLE_X_OFFSETS[usize::from(self.get_random_number() & 7)]
                        as i16 as u16;
                    self.sprite_garnish_spawn_sparkle(k, x, (-4i16) as u16);
                }
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let direction = self.sprite_direction_to_face_link(k);
                    self.sprite_slot_view_mut(k).set_direction(direction);
                }
                let j = usize::from(self.sprite_slot_view(k).direction());
                self.sprite_slot_view_mut(k)
                    .set_x_velocity(FREEZOR_X_VELOCITIES[j] as u8);
                self.sprite_slot_view_mut(k)
                    .set_y_velocity(FREEZOR_Y_VELOCITIES[j] as u8);
                if (self.sprite_slot_view(k).wall_collision() & 15) == 0 {
                    self.sprite_move_xy(k);
                }
                self.sprite_check_tile_collision(k);
                let value = FREEZOR_MOVING_GRAPHICS
                    [usize::from(((k as u8) ^ self.game_state.frame.frame_counter) >> 2 & 3)];
                self.sprite_slot_view_mut(k).set_graphics(value);
            }
            MELT => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.sprite_manually_set_death_flag_uw(k);
                    self.sprite_slot_view_mut(k).set_state(0);
                }
                let value = FREEZOR_MELTING_GRAPHICS
                    [usize::from(self.sprite_slot_view(k).delay_main() >> 3)];
                self.sprite_slot_view_mut(k).set_graphics(value);
            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn sprite_a3_kholdstare_shell(&mut self, k: usize) {
        if self.sprite_return_if_paused(k) {
            return;
        }
        let (_, pt) = self.sprite_direction_and_offset_to_face_link(k);
        if pt.x.wrapping_add(32) < 64 && pt.y.wrapping_add(32) < 64 {
            self.sprite_nullify_hookshot_drag();
            self.sprite_repel_dash();
        }
        // ROM $1E:9480 JSL $06:F2AA
        self.sprite_check_damage_from_link(k);
        if self.sprite_slot_view(k).ai_state() == 0 {
            if self.sprite_slot_view(k).state() == 6 {
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_flags3(0xc0);
                sprite.set_ai_state(1);
                sprite.set_state(9);
            } else if self.sprite_slot_view(k).hit_timer() != 0 {
                let x_offs = if (self.sprite_slot_view(k).hit_timer() & 2) != 0 {
                    0xffff
                } else {
                    1
                };
                self.game_state.dungeon.moving_floor.set_floor_x_offset(x_offs);
                self.game_state.dungeon.room_load
                    .set_header_collision_2_mirror(1);
            } else {
                self.game_state.dungeon.room_load
                    .set_header_collision_2_mirror(0);
            }
        } else {
            let state = self.sprite_slot_view(k).ai_state();
            self.sprite_slot_view_mut(k)
                .set_ai_state(state.wrapping_add(1));
            if state != 18 {
                self.kholdstare_shell_palette_filtering();
            } else {
                self.sprite_slot_view_mut(k).set_state(0);
                let mut slot = self.sprite_slot_view_mut(2);
                slot.set_ai_state(2);
                slot.set_delay_main(128);
            }
        }
    }

    pub(in crate::zelda_rtl) fn sprite_a2_kholdstare(&mut self, k: usize) {
        if self.kholdstare_before_ai(k) {
            self.kholdstare_after_movement(k);
        }
    }

    pub(in crate::zelda_rtl) fn kholdstare_before_ai(&mut self, k: usize) -> bool {
        self.kholdstare_draw(k);
        if self.sprite_return_if_inactive(k) {
            return false;
        }
        if self.sprite_slot_view(k).ai_state() < 2 {
            self.kholdstare_spawn_puff_cloud_garnish(k);
            if (self.game_state.frame.frame_counter & 7) == 0 {
                self.set_sound_effect_1(2);
            }
        }
        if self.sprite_return_if_recoiling(k) {
            return false;
        }

        self.sprite_slot_view_mut(k).decrement_subtype2();
        if sign8(self.sprite_slot_view(k).subtype2()) {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_subtype2(10);
            sprite.set_graphics(sprite.view().graphics().wrapping_add(1) & 3);
        }

        if (self.game_state.frame.frame_counter & 3) == 0 {
            let pt = self.sprite_project_speed_towards_link(k, 31);
            self.sprite_slot_view_mut(k)
                .set_a(ZeldaState::sprite_convert_velocity_to_angle(pt.x, pt.y, false));
        }

        self.sprite_move_xy(k);
        true
    }

    pub(in crate::zelda_rtl) fn kholdstare_after_movement(&mut self, k: usize) {
        const DRIFT: u8 = 0;
        const CHANGE_DIRECTION: u8 = 1;
        const SPLIT: u8 = 2;

        match self.sprite_slot_view(k).ai_state() {
            DRIFT => {
                self.sprite_check_damage_to_and_from_link(k);
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.sprite_slot_view_mut(k).set_ai_state(CHANGE_DIRECTION);
                    // ROM Sprite_A2_Kholdstare $1E:957A: `JSL GetRandomNumber : AND : ADC` consumes the RNG carry-out (the C port drops it).
                    let delay = self.get_random_number_with_carry().masked_adc(63, 32);
                    self.sprite_slot_view_mut(k).set_delay_main(delay);
                    return;
                }
                let x_delta = self
                    .sprite_slot_view(k)
                    .x_velocity()
                    .wrapping_sub(self.sprite_slot_view(k).z_velocity());
                if x_delta != 0 {
                    let value = self
                        .sprite_slot_view(k)
                        .x_velocity()
                        .wrapping_add(if sign8(x_delta) { 1 } else { 0xff });
                    self.sprite_slot_view_mut(k).set_x_velocity(value);
                }
                let y_delta = self
                    .sprite_slot_view(k)
                    .y_velocity()
                    .wrapping_sub(self.sprite_slot_view(k).z_subpixel());
                if y_delta != 0 {
                    let value = self
                        .sprite_slot_view(k)
                        .y_velocity()
                        .wrapping_add(if sign8(y_delta) { 1 } else { 0xff });
                    self.sprite_slot_view_mut(k).set_y_velocity(value);
                }
                self.kholdstare_check_collision_for_mothula(k);
            }
            CHANGE_DIRECTION => {
                self.sprite_check_damage_to_and_from_link(k);
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.sprite_slot_view_mut(k).set_ai_state(DRIFT);
                    // ROM Sprite_A2_Kholdstare $1E:95F0: `JSL GetRandomNumber : AND : ADC` consumes the RNG carry-out (the C port drops it).
                    let delay = self.get_random_number_with_carry().masked_adc(63, 96);
                    self.sprite_slot_view_mut(k).set_delay_main(delay);
                    let j = self.get_random_number();
                    if (j & 0x1c) == 0 {
                        let pt = self.sprite_project_speed_towards_link(k, 24);
                        let mut actor = self.sprite_slot_view_mut(k);
                        actor.set_z_velocity(pt.x);
                        actor.set_z_subpixel(pt.y);
                    } else {
                        let i = usize::from(j & 3);
                        self.sprite_slot_view_mut(k)
                            .set_z_velocity(KHOLDSTARE_TARGET_X_VELOCITIES[i] as u8);
                        self.sprite_slot_view_mut(k)
                            .set_z_subpixel(KHOLDSTARE_TARGET_Y_VELOCITIES[i] as u8);
                    }
                } else {
                    if self.sprite_slot_view(k).x_velocity() != 0 {
                        let value = self.sprite_slot_view(k).x_velocity().wrapping_add(
                            if sign8(self.sprite_slot_view(k).x_velocity()) {
                                1
                            } else {
                                0xff
                            },
                        );
                        self.sprite_slot_view_mut(k).set_x_velocity(value);
                    }
                    if self.sprite_slot_view(k).y_velocity() != 0 {
                        let value = self.sprite_slot_view(k).y_velocity().wrapping_add(
                            if sign8(self.sprite_slot_view(k).y_velocity()) {
                                1
                            } else {
                                0xff
                            },
                        );
                        self.sprite_slot_view_mut(k).set_y_velocity(value);
                    }
                    self.kholdstare_check_collision_for_mothula(k);
                }
            }
            SPLIT => {
                if self.sprite_slot_view(k).delay_main() == 1 {
                    self.sprite_slot_view_mut(k).set_state(0);
                    self.sprite_slot_view_mut(k + 1).set_state(0);
                    self.sprite_slot_view_mut(k + 2).set_state(0);
                    for i in (0..=2usize).rev() {
                        let mut info = crate::zelda_rtl::sprite::SpriteSpawnInfo::default();
                        let j = self.sprite_spawn_dynamically_ex(k, 0xa2, &mut info, 4);
                        if j >= 0 {
                            let j = j as usize;
                            self.sprite_set_spawned_coordinates(j, &info);
                            self.sprite_slot_view_mut(j)
                                .set_z_velocity(KHOLDSTARE_SHELL_FRAGMENT_Z_VELOCITIES[i] as u8);
                            self.sprite_slot_view_mut(j)
                                .set_z_subpixel(KHOLDSTARE_SHELL_FRAGMENT_Z_SUBPIXELS[i] as u8);
                            self.sprite_slot_view_mut(j).set_delay_main(32);
                        }
                    }
                    self.game_state.scratch_counter.set(0xff);
                } else {
                    self.sprite_slot_view_mut(k).or_hit_timer(0xe0);
                }
            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn sprite_86_kodongo(&mut self, k: usize) {
        const CHOOSE_DIRECTION: u8 = 0;
        const WALK: u8 = 1;
        const SPIT_FIRE: u8 = 2;

        // ROM $1E:C103 JSL $06:DBF0
        self.sprite_draw_single_large(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        if self.sprite_return_if_recoiling(k) {
            return;
        }
        self.sprite_check_damage_to_and_from_link(k);
        self.sprite_slot_view_mut(k).set_flags(0);

        match self.sprite_slot_view(k).ai_state() {
            CHOOSE_DIRECTION => {
                self.sprite_slot_view_mut(k).increment_ai_state();
                let direction = self.get_random_number() & 3;
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_direction(direction);
                sprite.set_flags(176);
                loop {
                    let j = usize::from(self.sprite_slot_view(k).direction());
                    self.sprite_slot_view_mut(k)
                        .set_x_velocity(KODONDO_X_VELOCITIES[j] as u8);
                    self.sprite_slot_view_mut(k)
                        .set_y_velocity(KODONDO_Y_VELOCITIES[j] as u8);
                    // ROM $1E:C148 -> $1E:8B2E -> $06:E496
                    if self.sprite_check_tile_collision(k) == 0 {
                        break;
                    }
                    let new_direction = self.sprite_slot_view(k).direction().wrapping_add(1) & 3;
                    self.sprite_slot_view_mut(k).set_direction(new_direction);
                }
                self.kodongo_set_direction(k);
            }
            WALK => {
                self.sprite_move_xy(k);
                // ROM $1E:C148 -> $1E:8B2E -> $06:E496
                if self.sprite_check_tile_collision(k) != 0 {
                    self.sprite_slot_view_mut(k).xor_direction(1);
                    self.kodongo_set_direction(k);
                }
                if (self.sprite_slot_view(k).x_low() & 0x1f) == 4
                    && (self.sprite_slot_view(k).y_low() & 0x1f) == 0x1b
                    && (self.get_random_number() & 3) == 0
                {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_delay_main(111);
                    sprite.set_ai_state(SPIT_FIRE);
                    sprite.set_a(0);
                }
                self.sprite_slot_view_mut(k).increment_subtype2();
                let j = usize::from(
                    (self.sprite_slot_view(k).subtype2() & 4)
                        | self.sprite_slot_view(k).direction(),
                );
                self.sprite_slot_view_mut(k)
                    .set_graphics(KODONDO_GRAPHICS[j]);
                let oam_flags = (self.sprite_slot_view(k).oam_flags() & !0x40) | KODONDO_OAM_FLAGS[j];
                self.sprite_slot_view_mut(k).set_oam_flags(oam_flags);
            }
            SPIT_FIRE => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.sprite_slot_view_mut(k).set_ai_state(CHOOSE_DIRECTION);
                }
                let j = u8::from(self.sprite_slot_view(k).delay_main().wrapping_sub(0x20) < 0x30);
                if j != 0 && (self.sprite_slot_view(k).delay_main() & 0x0f) == 0 {
                    self.kodongo_spawn_fire(k);
                }
                let value = KODONDO_FLAME_GRAPHICS
                    [usize::from(j * 4 + self.sprite_slot_view(k).direction())];
                self.sprite_slot_view_mut(k).set_graphics(value);
            }
            _ => {}
        }
    }

    pub(super) fn kholdstare_check_collision_for_mothula(&mut self, k: usize) {
        let j = self.sprite_check_tile_collision(k);
        if (j & 3) != 0 {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.negate_x_velocity();
            sprite.negate_z_velocity();
        }
        if (j & 12) != 0 {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.negate_y_velocity();
            sprite.negate_z_subpixel();
        }
    }

    pub(in crate::zelda_rtl) fn sprite_mad_batter_bolt(&mut self, k: usize) {
        if (self.sprite_slot_view(k).subtype2() & 16) != 0 {
            self.oam_allocate_from_region_b(4);
        }
        // ROM $1E:8AA3
        self.sprite_draw_single_small(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        if self.sprite_slot_view(k).ai_state() == 0 {
            // ROM $1E:8AAF
            self.sprite_move_xy(k);
            if self.sprite_slot_view(k).delay_main() == 0 {
                self.sprite_slot_view_mut(k).set_ai_state(1);
            }
        } else {
            self.sprite_slot_view_mut(k).increment_ai_state();
            if self.sprite_slot_view(k).ai_state() == 0 {
                self.sprite_slot_view_mut(k).set_state(0);
            }
            self.sprite_slot_view_mut(k).increment_subtype2();
            let j = self.sprite_slot_view(k).subtype2();
            if (j & 7) == 0 {
                self.set_sound_effect_2(48);
            }
            self.sprite_set_x(
                k,
                self.game_state
                    .player
                    .follower_link
                    .x()
                    .wrapping_add(MAD_BATTER_BOLT_X_OFFSETS[usize::from((j >> 2) & 7)]),
            );
            self.sprite_set_y(
                k,
                self.game_state
                    .player
                    .follower_link
                    .y()
                    .wrapping_add(MAD_BATTER_BOLT_Y_OFFSETS[usize::from((j >> 4) & 7)]),
            );
        }
    }

    pub(in crate::zelda_rtl) fn sprite_aa_pikit(&mut self, k: usize) {
        const CHOOSE_JUMP: u8 = 0;
        const HOP: u8 = 1;
        const EXTEND_TONGUE: u8 = 2;

        // Prefix through the local state dispatch; three state bodies remain
        // separate work. The far drawing and collision wrappers are children.

        self.pikit_draw(k);

        if self.sprite_return_if_inactive(k) {
            return;
        }

        if self.sprite_return_if_recoiling(k) {
            return;
        }

        self.sprite_check_damage_to_and_from_link(k);

        match self.sprite_slot_view(k).ai_state() {
            CHOOSE_JUMP => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.increment_ai_state();
                    sprite.add_c(1);
                    let j = if self.sprite_slot_view(k).c() == 4 {
                        self.sprite_slot_view_mut(k).set_c(0);
                        self.sprite_direction_to_face_link(k)
                    } else {
                        self.get_random_number() & 3
                    };
                    let j = usize::from(j);
                    self.sprite_slot_view_mut(k)
                        .set_x_velocity(FLUTE_BOY_ANIMAL_X_VELOCITIES[j] as u8);
                    self.sprite_slot_view_mut(k)
                        .set_y_velocity(ZAZAK_Y_VELOCITIES[j] as u8);
                    // ROM Sprite_AA_Pikit $1E:8C0B: `JSL GetRandomNumber : AND : ADC` consumes the RNG carry-out (the C port drops it).
                    let z_velocity = self.get_random_number_with_carry().masked_adc(7, 19);
                    self.sprite_slot_view_mut(k).set_z_velocity(z_velocity);
                }
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.increment_subtype2();
                sprite.set_graphics((sprite.view().subtype2() >> 3) & 1);
            }
            HOP => {
                self.sprite_move_xyz(k);
                self.sprite_check_tile_collision(k);
                self.sprite_slot_view_mut(k).subtract_z_velocity(2);
                if sign8(self.sprite_slot_view(k).z()) {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_z(0);
                    sprite.set_z_velocity(0);
                    let (_, pt) = self.sprite_direction_and_offset_to_face_link(k);
                    if pt.x.wrapping_add(48) < 96 && pt.y.wrapping_add(48) < 96 {
                        self.sprite_slot_view_mut(k).increment_ai_state();
                        let pp = self.sprite_project_speed_towards_link(k, 31);
                        self.sprite_slot_view_mut(k).set_direction(
                            ZeldaState::sprite_convert_velocity_to_angle(pp.x, pp.y, false) >> 1,
                        );
                        self.sprite_slot_view_mut(k).set_delay_main(95);
                        return;
                    }
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_ai_state(CHOOSE_JUMP);
                    sprite.set_delay_main(16);
                }
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.increment_subtype2();
                sprite.set_graphics((sprite.view().subtype2() >> 3) & 1);
            }
            EXTEND_TONGUE => {
                let mut j = self.sprite_slot_view(k).delay_main();
                if j == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_ai_state(CHOOSE_JUMP);
                    sprite.set_delay_main(16);
                    sprite.set_a(0);
                    sprite.set_b(0);
                    sprite.set_g(0);
                    return;
                }
                j >>= 2;
                self.sprite_slot_view_mut(k)
                    .set_graphics(PIKIT_GRAPHICS[usize::from(j)]);
                let dir = usize::from(self.sprite_slot_view(k).direction());
                let xo = PIKIT_TONGUE_XY_OFFSETS[usize::from(j + PIKIT_TONGUE_X_OFFSET_BASES[dir])];
                let yo = PIKIT_TONGUE_XY_OFFSETS[usize::from(j + PIKIT_TONGUE_Y_OFFSET_BASES[dir])];
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_a(xo as u8);
                sprite.set_b(yo as u8);
                let x_delta = self
                    .game_state
                    .sprites
                    .workspace
                    .current_sprite_x()
                    .wrapping_add(xo as i16 as u16)
                    .wrapping_sub(self.game_state.player.follower_link.x())
                    .wrapping_add(12);
                let y_delta = self
                    .game_state
                    .sprites
                    .workspace
                    .current_sprite_y()
                    .wrapping_add(yo as i16 as u16)
                    .wrapping_sub(self.game_state.player.follower_link.y())
                    .wrapping_add(12);
                if self.sprite_slot_view(k).g() == 0
                    && x_delta < 24
                    && y_delta < 32
                    && self.sprite_slot_view(k).delay_main() < 46
                {
                    let sfx = self.link_calculate_sfx_pan() | 0x26;
                    self.set_sound_effect_1(sfx);
                    let loot = (self.get_random_number() & 3) + 1;
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_g(loot);
                    sprite.set_e(loot);
                    match loot {
                        HOP => {
                            if self.game_state.inventory.player_resources.bombs() != 0 {
                                self.game_state.inventory.player_resources.decrement_bombs();
                            } else {
                                self.sprite_slot_view_mut(k).set_g(0);
                            }
                        }
                        EXTEND_TONGUE => {
                            if self.game_state.inventory.player_resources.arrows() != 0 {
                                self.game_state.inventory.player_resources.decrement_arrows();
                            } else {
                                self.sprite_slot_view_mut(k).set_g(0);
                            }
                        }
                        3 => {
                            let rupees = self.game_state.inventory.player_resources.rupees_goal();
                            if rupees != 0 {
                                self.game_state.inventory.player_resources.subtract_rupees_goal(1);
                            } else {
                                self.sprite_slot_view_mut(k).set_g(0);
                            }
                        }
                        _ => {
                            let subtype = self.game_state.inventory.items.shield_type();
                            self.sprite_slot_view_mut(k).set_subtype(subtype);
                            if self.game_state.inventory.items.shield_type() != 0
                                && self.game_state.inventory.items.shield_type() != 3
                            {
                                self.game_state.inventory.items.set_shield_type(0);
                            } else {
                                self.sprite_slot_view_mut(k).set_g(0);
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
}
