//! Module 1a ending credits overworld/dungeon scenes, sprite casting, and camera scroll control.

use super::*;

impl ZeldaState {
    pub(in crate::zelda_rtl) fn module1_a_credits(&mut self) {
        self.oam_state_mut().init_credits_region_base();
        match self.game_state.frame.submodule {
            0 | 4 | 6 | 8 | 10 | 12 | 14 | 16 | 18 | 24 | 26 | 28 | 30 => {
                self.credits_load_next_scene_overworld()
            }
            2 | 20 | 22 => self.credits_load_next_scene_dungeon(),
            1 | 5 | 7 | 9 | 11 | 13 | 15 | 17 | 19 | 25 | 27 | 29 | 31 => {
                self.credits_scroll_scene_overworld()
            }
            3 | 21 | 23 => self.credits_scroll_scene_dungeon(),
            32 => self.end_sequence_32(),
            33 => self.credits_brighten_triangles(),
            34 => self.credits_fade_color_and_begin_animating(),
            35 => self.credits_stop_credits_scroll(),
            36 => self.credits_fade_and_disperse_triangles(),
            37 => self.credits_fade_in_the_end(),
            38 => self.credits_hang_forever(),
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn credits_load_next_scene_overworld(&mut self) {
        match self.game_state.frame.subsubmodule {
            0 => self.credits_load_scene_overworld_prep_gfx(),
            1 => self.credits_load_scene_overworld_overlay(),
            2 => self.credits_load_scene_overworld_load_map(),
            _ => {}
        }
        self.credits_add_ending_sequence_text();
    }

    pub(in crate::zelda_rtl) fn credits_load_next_scene_dungeon(&mut self) {
        self.credits_load_scene_dungeon();
        self.credits_add_ending_sequence_text();
    }

    pub(in crate::zelda_rtl) fn credits_prep_and_load_sprites(&mut self) {
        for k in (0..16).rev() {
            self.sprite_prep_reset_properties(k);
            self.sprite_slot_view_mut(k).set_state(0);
            self.sprite_slot_view_mut(k).set_flags5(0);
            self.sprite_slot_view_mut(k).set_deflection_bits(0);
        }
        let scene = (self.game_state.frame.submodule >> 1) as usize;
        match scene {
            2 => {
                self.sprite_slot_view_mut(6).set_y_velocity((-16i8) as u8);
                self.init_ending_sprites_overworld(scene);
            }
            3 => {
                self.sprite_slot_view_mut(5).set_a(22);
                self.sprite_slot_view_mut(0).set_y_velocity((-16i8) as u8);
                self.sprite_slot_view_mut(1).set_y_velocity(16);
                self.sprite_slot_view_mut(1).set_head_direction(1);
                for j in (0..=2).rev() {
                    self.sprite_slot_view_mut(2 + j).set_sprite_type(0x57);
                    self.sprite_slot_view_mut(2 + j).set_oam_flags(0x31);
                }
                self.init_ending_sprites_overworld(scene);
            }
            6 => {
                self.sprite_slot_view_mut(0).set_delay_main(255);
                self.sprite_slot_view_mut(1).set_delay_main(255);
                self.sprite_slot_view_mut(2).set_delay_main(255);
                self.init_ending_sprites_overworld(scene);
            }
            7 => {
                self.sprite_slot_view_mut(1).set_delay_main(255);
                self.init_ending_sprites_overworld(scene);
            }
            9 => {
                for j in (0..=4).rev() {
                    self.sprite_slot_view_mut(j).set_delay_main((j * 19) as u8);
                    self.sprite_slot_view_mut(j).set_state(0);
                }
                self.sprite_slot_view_mut(5).set_sprite_type(0x2e);
                for j in (0..=1).rev() {
                    self.sprite_slot_view_mut(7 + j).set_sprite_type(0x9f);
                    self.sprite_slot_view_mut(9 + j).set_sprite_type(0xa0);
                    self.sprite_slot_view_mut(7 + j).set_flags2(1);
                    self.sprite_slot_view_mut(9 + j).set_flags2(2);
                    self.sprite_slot_view_mut(7 + j).set_flags3(0x10);
                    self.sprite_slot_view_mut(9 + j).set_flags3(0x10);
                }
                self.init_ending_sprites_overworld(scene);
            }
            10 => {
                self.sprite_slot_view_mut(1).set_delay_main(0x10);
                self.sprite_slot_view_mut(2).set_delay_main(0x20);
                self.sprite_slot_view_mut(3).set_oam_flags(8);
                self.sprite_slot_view_mut(4).set_oam_flags(8);
                self.init_ending_sprites_dungeon(scene);
            }
            11 => {
                self.sprite_slot_view_mut(4).set_oam_flags(0x79);
                self.sprite_slot_view_mut(5).set_oam_flags(0x39);
                self.sprite_slot_view_mut(1).set_direction(1);
                self.sprite_slot_view_mut(1).set_a(4);
                self.init_ending_sprites_dungeon(scene);
            }
            12 => {
                for j in (0..=1).rev() {
                    self.sprite_slot_view_mut(j + 3).set_oam_flags(0x39);
                    self.sprite_slot_view_mut(j + 3).set_sprite_type(0x0b);
                    self.sprite_slot_view_mut(j + 3).set_flags3(0x10);
                    self.sprite_slot_view_mut(j + 3).set_flags2(1);
                }
                self.sprite_slot_view_mut(5).set_sprite_type(0x2a);
                self.sprite_slot_view_mut(6).set_sprite_type(0x79);
                self.sprite_slot_view_mut(6).set_ai_state(1);
                self.sprite_slot_view_mut(6).set_z(5);
                self.init_ending_sprites_overworld(scene);
            }
            14 => {
                self.sprite_slot_view_mut(5).set_y_velocity((-16i8) as u8);
                self.sprite_slot_view_mut(6).set_y_velocity(16);
                self.sprite_slot_view_mut(6).set_head_direction(1);
                self.sprite_slot_view_mut(0).set_a(8);
                for j in (0..=3).rev() {
                    self.sprite_slot_view_mut(1 + j).set_y_velocity(4);
                }
                self.init_ending_sprites_overworld(scene);
            }
            15 => {
                self.sprite_slot_view_mut(4).set_c(2);
                self.sprite_slot_view_mut(5).set_y_velocity(8);
                self.sprite_slot_view_mut(1).set_delay_main(0x13);
                self.sprite_slot_view_mut(4).set_delay_main(0x40);
                self.init_ending_sprites_overworld(scene);
            }
            0 | 4 | 5 | 8 | 13 => self.init_ending_sprites_overworld(scene),
            1 => self.init_ending_sprites_dungeon(scene),
            _ => {}
        }
    }

    pub(super) fn init_ending_sprites_overworld(&mut self, scene: usize) {
        let idx = ENDING_SCENE_SPRITE_RANGES[scene];
        let num = ENDING_SCENE_SPRITE_RANGES[scene + 1] - idx;
        let area = self.game_state.world.region.overworld_area_index();
        let base_x = area.wrapping_shl(9) & 0x0f00;
        let base_y = area.wrapping_shl(6) & 0x0e00;
        for k in (0..num).rev() {
            self.game_state.sprites.garnish_runtime.set_sprcoll_x_size(0xffff);
            self.game_state.sprites.garnish_runtime.set_sprcoll_y_size(0xffff);
            let x = base_x.wrapping_add(ENDING_SPRITE_X_OFFSETS[idx + k]);
            let y = base_y.wrapping_add(ENDING_SPRITE_Y_OFFSETS[idx + k]);
            self.sprite_slot_view_mut(k).set_x_low(x as u8);
            self.sprite_slot_view_mut(k).set_x_high((x >> 8) as u8);
            self.sprite_slot_view_mut(k).set_y_low(y as u8);
            self.sprite_slot_view_mut(k).set_y_high((y >> 8) as u8);
        }
    }

    pub(super) fn init_ending_sprites_dungeon(&mut self, scene: usize) {
        let idx = ENDING_SCENE_SPRITE_RANGES[scene];
        let num = ENDING_SCENE_SPRITE_RANGES[scene + 1] - idx;
        let room = self.game_state.dungeon.room_tracking.room_index2_word();
        self.sprite_workspace_mut()
            .set_room_origin_y_high(((room >> 3) as u8) & 0xfe);
        self.sprite_workspace_mut()
            .set_room_origin_x_high(((room & 15) << 1) as u8);
        for k in (0..num).rev() {
            self.game_state.sprites.garnish_runtime.set_sprcoll_x_size(0xffff);
            self.game_state.sprites.garnish_runtime.set_sprcoll_y_size(0xffff);
            let x = ((self.game_state.sprites.workspace.room_origin_x_high() as u16) << 8)
                .wrapping_add(ENDING_SPRITE_X_OFFSETS[idx + k]);
            let y = ((self.game_state.sprites.workspace.room_origin_y_high() as u16) << 8)
                .wrapping_add(ENDING_SPRITE_Y_OFFSETS[idx + k]);
            self.sprite_slot_view_mut(k).set_x_low(x as u8);
            self.sprite_slot_view_mut(k).set_x_high((x >> 8) as u8);
            self.sprite_slot_view_mut(k).set_y_low(y as u8);
            self.sprite_slot_view_mut(k).set_y_high((y >> 8) as u8);
        }
    }

    pub(in crate::zelda_rtl) fn credits_scroll_scene_overworld(&mut self) {
        for k in (0..16).rev() {
            if self.sprite_slot_view(k).delay_main() != 0 {
                let delay = self.sprite_slot_view(k).delay_main().wrapping_sub(1);
                self.sprite_slot_view_mut(k).set_delay_main(delay);
            }
        }
        let i = (self.game_state.frame.submodule >> 1) as usize;
        self.follower_link_state_mut().clear_movement_velocity();
        let r16 = self.game_state.dungeon.scratch_word.primary_word();
        if r16 >= 0x40 && r16 & 1 == 0 {
            if self.game_state.display.ppu_scroll_copy.bg2_v_copy2()
                != ENDING_SCENE_SCROLL_TARGET_Y[i]
            {
                self.follower_link_state_mut()
                    .set_y_velocity(ENDING_SCENE_SCROLL_Y_VELOCITIES[i] as u8);
            }
            if self.game_state.display.ppu_scroll_copy.bg2_h_copy2()
                != ENDING_SCENE_SCROLL_TARGET_X[i]
            {
                self.follower_link_state_mut()
                    .set_x_velocity(ENDING_SCENE_SCROLL_X_VELOCITIES[i] as u8);
            }
        }
        self.credits_operate_scrolling_and_tile_map();
        self.credits_handle_scene_fade();
    }

    pub(in crate::zelda_rtl) fn credits_scroll_scene_dungeon(&mut self) {
        for k in (0..16).rev() {
            if self.sprite_slot_view(k).delay_main() != 0 {
                let delay = self.sprite_slot_view(k).delay_main().wrapping_sub(1);
                self.sprite_slot_view_mut(k).set_delay_main(delay);
            }
        }
        let i = (self.game_state.frame.submodule >> 1) as usize;
        let r16 = self.game_state.dungeon.scratch_word.primary_word();
        if r16 >= 0x40 && r16 & 1 == 0 {
            if self.game_state.display.ppu_scroll_copy.bg2_v_copy2()
                != ENDING_SCENE_SCROLL_TARGET_Y[i]
            {
                self.add_bg2_v_copy2_signed(ENDING_SCENE_SCROLL_Y_VELOCITIES[i]);
            }
            if self.game_state.display.ppu_scroll_copy.bg2_h_copy2()
                != ENDING_SCENE_SCROLL_TARGET_X[i]
            {
                self.add_bg2_h_copy2_signed(ENDING_SCENE_SCROLL_X_VELOCITIES[i]);
            }
        }
        self.credits_handle_scene_fade();
    }

    pub(in crate::zelda_rtl) fn credits_handle_scene_fade(&mut self) {
        let i = (self.game_state.frame.submodule >> 1) as usize;
        let r16 = self.game_state.dungeon.scratch_word.primary_word();
        match i {
            0..=4 => self.credits_fade_scenes_0_to_4(i, r16),
            5..=8 => self.credits_fade_scenes_5_to_8(i, r16),
            9..=11 => self.credits_fade_scenes_9_to_11(i, r16),
            12..=15 => self.credits_fade_scenes_12_to_15(i, r16),
            _ => {}
        }

        let k = (self.game_state.frame.submodule >> 1) as usize;
        let r16 = self.game_state.dungeon.scratch_word.primary_word();
        if r16 >= CREDITS_HANDLE_SCENE_FADE_CREDITS_SCENE_FADE_SCROLL_LIMITS[k] {
            if r16 & 1 == 0 {
                self.decrement_screen_brightness();
                if self.game_state.display.screen_brightness == 0 {
                    self.increment_submodule();
                } else {
                    self.ending_scratch_mut()
                        .set_primary_word(r16.wrapping_add(1));
                }
            } else {
                self.ending_scratch_mut()
                    .set_primary_word(r16.wrapping_add(1));
            }
        } else {
            if r16 & 1 == 0 && self.game_state.display.screen_brightness != 15 {
                self.increment_screen_brightness();
            }
            self.ending_scratch_mut()
                .set_primary_word(r16.wrapping_add(1));
        }
        self.copy_live_to_ppu_copy();
    }

    fn credits_fade_scenes_0_to_4(&mut self, i: usize, r16: u16) {
        match i {
            0 => {
                for k in (8..=11).rev() {
                    self.sprite_slot_view_mut(k)
                        .set_oam_flags(CREDITS_HANDLE_SCENE_FADE_CASE0_OAM_FLAGS[k]);
                    self.credits_sprite_draw_single(
                        k,
                        CREDITS_HANDLE_SCENE_FADE_CREDITS_CASE0_SPRITE_GFX[k],
                        CREDITS_HANDLE_SCENE_FADE_CREDITS_CASE0_SPRITE_CHARS[k],
                    );
                }
                for k in (2..=7).rev() {
                    let oam_flags = CREDITS_HANDLE_SCENE_FADE_CASE0_OAM_FLAGS[k]
                        | ((self.game_state.frame.frame_counter << 2) & 0x40);
                    self.sprite_slot_view_mut(k).set_oam_flags(oam_flags);
                    self.credits_sprite_draw_single(
                        k,
                        CREDITS_HANDLE_SCENE_FADE_CREDITS_CASE0_SPRITE_GFX[k],
                        CREDITS_HANDLE_SCENE_FADE_CREDITS_CASE0_SPRITE_CHARS[k],
                    );
                }
                for k in (0..=1).rev() {
                    self.sprite_slot_view_mut(k)
                        .set_oam_flags(CREDITS_HANDLE_SCENE_FADE_CASE0_OAM_FLAGS[k]);
                    self.credits_sprite_draw_single(
                        k,
                        CREDITS_HANDLE_SCENE_FADE_CREDITS_CASE0_SPRITE_GFX[k],
                        CREDITS_HANDLE_SCENE_FADE_CREDITS_CASE0_SPRITE_CHARS[k],
                    );
                }
            }
            1 => {
                self.credits_sprite_draw_single(0, 3, 12);
                self.credits_sprite_draw_draw_shadow(0);
                let k = 1;
                self.sprite_slot_view_mut(k).set_sprite_type(0x73);
                self.sprite_slot_view_mut(k).set_oam_flags(0x27);
                self.sprite_slot_view_mut(k).set_e(2);
                self.credits_sprite_draw_preexisting_sprite_draw(k, 16);
            }
            2 => {
                let bird_frame_idx = ((self.game_state.frame.frame_counter >> 2) & 1) as usize;
                self.set_flag_travel_bird(
                    CREDITS_HANDLE_SCENE_FADE_CREDITS_CASE2_BIRD_FLAG_FRAMES[bird_frame_idx],
                );
                let mut k = 6usize;
                let j = ((self.sprite_slot_view(k).x_velocity() >> 7) & 1) as usize;
                let oam_flags = self.sprite_slot_view(k).x_velocity().wrapping_add(
                    CREDITS_HANDLE_SCENE_FADE_CREDITS_CASE2_BIRD_OAM_VELOCITY_OFFSETS[j] as u8,
                ) >> 1
                    & 0x40
                    | 0x32;
                self.sprite_slot_view_mut(k).set_oam_flags(oam_flags);
                self.credits_sprite_draw_single(k, 2, 0x24);
                self.credits_sprite_draw_circling_birds(k);
                k -= 1;
                self.sprite_slot_view_mut(k).set_oam_flags(0x31);
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let j = self.sprite_slot_view(k).a() as usize;
                    let a = self.sprite_slot_view(k).a() ^ 1;
                    self.sprite_slot_view_mut(k).set_a(a);
                    self.sprite_slot_view_mut(k)
                        .set_delay_main(CREDITS_HANDLE_SCENE_FADE_CASE2_DELAYS[j]);
                    let graphics = self.sprite_slot_view(k).graphics().wrapping_add(1) & 3;
                    self.sprite_slot_view_mut(k).set_graphics(graphics);
                }
                self.credits_sprite_draw_single(k, 2, 0x26);
                k -= 1;
                loop {
                    if self.game_state.frame.frame_counter & 15 == 0 {
                        let graphics = self.sprite_slot_view(k).graphics() ^ 1;
                        self.sprite_slot_view_mut(k).set_graphics(graphics);
                    }
                    self.sprite_slot_view_mut(k).set_oam_flags(0x31);
                    self.credits_sprite_draw_single(
                        k,
                        CREDITS_HANDLE_SCENE_FADE_CREDITS_CASE2_SPRITE_GFX[k],
                        CREDITS_HANDLE_SCENE_FADE_CREDITS_CASE2_SPRITE_CHARS[k],
                    );
                    self.end_sequence_draw_shadow2(k);
                    if k == 0 {
                        break;
                    }
                    k -= 1;
                }
            }
            3 => {
                let mut k = 0usize;
                while k < 5 {
                    if k < 2 {
                        self.sprite_slot_view_mut(k).set_sprite_type(1);
                        self.sprite_slot_view_mut(k).set_oam_flags(0x0b);
                        self.credits_sprite_draw_set_shadow_prop(k, 2);
                        self.sprite_slot_view_mut(k).set_z(48);
                        let j = ((self.game_state.frame.frame_counter.wrapping_add(if k != 0 {
                            0x5f
                        } else {
                            0x7d
                        })) >> 2
                            & 3) as usize;
                        self.sprite_slot_view_mut(k)
                            .set_graphics(CREDITS_HANDLE_SCENE_FADE_CASE3_GRAPHICS[j]);
                        self.credits_sprite_draw_circling_birds(k);
                        self.credits_sprite_draw_preexisting_sprite_draw(k, 12);
                    } else {
                        self.credits_sprite_draw_preexisting_sprite_draw(k, 16);
                    }
                    k += 1;
                }
                self.credits_sprite_draw_single(k, 2, 0x38);
                self.ending_func2(k, 0x30);
                k += 1;
                self.credits_sprite_draw_single(k, 3, 0x3a);
            }
            4 => {
                let mut k = 2usize;
                self.sprite_slot_view_mut(k).set_oam_flags(0x35);
                self.credits_sprite_draw_single(k, 1, 0x3c);
                k -= 1;
                loop {
                    let oam_flags =
                        self.sprite_slot_view(k).x_velocity().wrapping_sub(1) >> 1 & 0x40 ^ 0x71;
                    self.sprite_slot_view_mut(k).set_oam_flags(oam_flags);
                    let graphics = self.game_state.frame.frame_counter >> 3 & 1;
                    self.sprite_slot_view_mut(k).set_graphics(graphics);
                    if r16 >= CREDITS_HANDLE_SCENE_FADE_CASE4_COUNTERS[k]
                        && self.sprite_slot_view(k).delay_main() == 0
                    {
                        let a = CREDITS_HANDLE_SCENE_FADE_CASE4_DELAY_VELOCITIES
                            [self.sprite_slot_view(k).a() as usize];
                        self.sprite_slot_view_mut(k).set_delay_main(a & 0xf8);
                        self.sprite_slot_view_mut(k).set_y_velocity(
                            CREDITS_HANDLE_SCENE_FADE_CASE4_XY_VELOCITIES[((a & 7) + 2) as usize]
                                as u8,
                        );
                        self.sprite_slot_view_mut(k).set_x_velocity(
                            CREDITS_HANDLE_SCENE_FADE_CASE4_XY_VELOCITIES[(a & 7) as usize] as u8,
                        );
                        self.sprite_slot_view_mut(k).increment_a();
                    }
                    self.credits_sprite_draw_single(
                        k,
                        CREDITS_HANDLE_SCENE_FADE_CREDITS_CASE4_SPRITE_GFX[k],
                        CREDITS_HANDLE_SCENE_FADE_CREDITS_CASE4_SPRITE_CHARS[k],
                    );
                    self.end_sequence_draw_shadow2(k);
                    self.sprite_move_xy(k);
                    if k == 0 {
                        break;
                    }
                    k -= 1;
                }
            }
            _ => {}
        }
    }

    fn credits_fade_scenes_5_to_8(&mut self, i: usize, r16: u16) {
        match i {
            5 => {
                if r16 == 0x200 {
                    self.set_sound_effect_1(1);
                } else if r16 == 0x208 {
                    self.set_sound_effect_1(0x2c);
                }
                if r16.wrapping_sub(0x208) < 0x30 {
                    self.credits_sprite_draw_add_sparkle(2, 10, r16.wrapping_sub(0x208) as u8);
                }
                let mut k = 3usize;
                if r16 >= 0x200 {
                    self.sprite_slot_view_mut(k).set_graphics(1);
                }
                self.sprite_slot_view_mut(k).set_oam_flags(0x31);
                self.credits_sprite_draw_single(k, 4, 8);
                self.end_sequence_draw_shadow2(k);
                let j = self.sprite_slot_view(k).graphics() as usize;
                k -= 1;
                self.sprite_slot_view_mut(k).set_graphics(j as u8);
                {
                    self.follower_link_state_mut()
                        .set_sword_dma_graphics_index(0);
                    self.follower_link_state_mut()
                        .set_shield_dma_graphics_index(
                            CREDITS_HANDLE_SCENE_FADE_CREDITS_CASE5_SHIELD_DMA_GFX[j],
                        );
                }
                self.sprite_slot_view_mut(k).set_oam_flags(0x30);
                self.follower_link_state_mut()
                    .set_link_dma_graphics_index_word(
                        CREDITS_HANDLE_SCENE_FADE_CREDITS_CASE5_LINK_DMA_GFX[j],
                    );
                self.credits_sprite_draw_single(
                    k,
                    5,
                    CREDITS_HANDLE_SCENE_FADE_CREDITS_CASE5_SPRITE_CHARS[j],
                );
                self.end_sequence_draw_shadow2(k);
            }
            6 => {
                let idx = ENDING_SCENE_SPRITE_RANGES[i];
                let num = ENDING_SCENE_SPRITE_RANGES[i + 1] - idx;
                for k in (0..num).rev() {
                    self.sprite_system_mut().set_cur_object_index(k as u8);
                    self.sprite_slot_view_mut(k)
                        .set_sprite_type(CREDITS_HANDLE_SCENE_FADE_SPRITE_TYPES[k]);
                    self.oam_allocate_from_region_a(CREDITS_HANDLE_SCENE_FADE_OAM_SIZES[k]);
                    self.sprite_slot_view_mut(k)
                        .set_ai_state(CREDITS_HANDLE_SCENE_FADE_STATES[k]);
                    let j = if r16 >= 0x26f { k + 3 } else { k };
                    if r16 == 0x26f {
                        self.set_sound_effect_2(0x21);
                    }
                    self.sprite_slot_view_mut(k)
                        .set_graphics(CREDITS_HANDLE_SCENE_FADE_GRAPHICS[j]);
                    self.sprite_slot_view_mut(k).set_oam_flags(0x33);
                    self.sprite_get16_bit_coords(k);
                    self.sprite_active_main_long(k);
                }
            }
            7 => {
                let mut k = 1usize;
                self.credits_sprite_draw_set_shadow_prop(k, 2);
                self.sprite_slot_view_mut(k).set_sprite_type(0xe9);
                self.oam_allocate_from_region_a(0x0c);
                self.sprite_slot_view_mut(k).set_oam_flags(0x37);
                self.sprite_get16_bit_coords(k);
                if self.game_state.frame.frame_counter & 15 == 0 {
                    let graphics = self.sprite_slot_view(k).graphics() ^ 1;
                    self.sprite_slot_view_mut(k).set_graphics(graphics);
                }
                self.sprite_active_main_long(k);
                if r16 >= 0x180 {
                    self.sprite_slot_view_mut(k).set_y_velocity(4);
                    if self.sprite_slot_view(k).y_low() != 0x7c {
                        self.sprite_move_xy(k);
                    }
                }
                k -= 1;
                self.sprite_slot_view_mut(k).set_sprite_type(0x36);
                self.oam_allocate_from_region_a(0x18);
                self.sprite_slot_view_mut(k).set_oam_flags(0x39);
                self.sprite_get16_bit_coords(k);
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.sprite_slot_view_mut(k).set_delay_main(4);
                    let graphics = self.sprite_slot_view(k).graphics().wrapping_add(
                        CREDITS_HANDLE_SCENE_FADE_GRAPHICS_STEPS[((r16 >> 9) & 1) as usize] as u8,
                    ) & 7;
                    self.sprite_slot_view_mut(k).set_graphics(graphics);
                }
                self.sprite_active_main_long(k);
            }
            8 => {
                let k = 0usize;
                self.sprite_slot_view_mut(k).set_sprite_type(0x2c);
                self.oam_allocate_from_region_a(0x2c);
                self.sprite_slot_view_mut(k).set_oam_flags(0x3b);
                self.sprite_get16_bit_coords(k);
                let graphics = if r16 < 0x1c0 {
                    ((r16 >> 5) & 1) as u8
                } else {
                    2
                };
                self.sprite_slot_view_mut(k).set_graphics(graphics);
                self.sprite_active_main_long(k);
            }
            _ => {}
        }
    }

    fn credits_fade_scenes_9_to_11(&mut self, i: usize, r16: u16) {
        match i {
            9 => {
                let mut k = 0usize;
                while k < 5 {
                    if self.sprite_slot_view(k).delay_main() == 0 {
                        self.sprite_slot_view_mut(k).set_delay_main(96);
                        self.sprite_slot_view_mut(k).set_state(96);
                        self.sprite_slot_view_mut(k).set_x_velocity(0);
                        self.sprite_slot_view_mut(k).set_x_low(238);
                        self.sprite_slot_view_mut(k).set_x_high(4);
                        self.sprite_slot_view_mut(k).set_y_low(24);
                        self.sprite_slot_view_mut(k).set_y_high(11);
                    }
                    if self.sprite_slot_view(k).state() != 0 {
                        self.sprite_slot_view_mut(k).set_y_velocity((-8i8) as u8);
                        self.sprite_move_xy(k);
                        if self.game_state.frame.frame_counter & 1 == 0 {
                            let delta = if ((self.game_state.frame.frame_counter >> 5) ^ k as u8)
                                & 1
                                != 0
                            {
                                -1i8
                            } else {
                                1i8
                            };
                            self.sprite_slot_view_mut(k).add_x_velocity(delta as u8);
                        }
                        self.credits_sprite_draw_single(k, 1, 0x10);
                    }
                    k += 1;
                }
                loop {
                    if self.sprite_slot_view(k).delay_main() == 0 {
                        let a = self.sprite_slot_view(k).a() as usize;
                        let delay = if k == 5 {
                            CREDITS_HANDLE_SCENE_FADE_DELAYS1[a]
                        } else {
                            CREDITS_HANDLE_SCENE_FADE_DELAYS2[a]
                        };
                        self.sprite_slot_view_mut(k).set_delay_main(delay);
                        let next_a = self.sprite_slot_view(k).a().wrapping_add(1) & 3;
                        self.sprite_slot_view_mut(k).set_a(next_a);
                        let graphics = self.sprite_slot_view(k).graphics() ^ 1;
                        self.sprite_slot_view_mut(k).set_graphics(graphics);
                    }
                    if k == 5 {
                        self.sprite_slot_view_mut(k).set_oam_flags(0x31);
                        self.credits_sprite_draw_preexisting_sprite_draw(k, 0x10);
                        k += 1;
                    } else {
                        self.credits_sprite_draw_single(k, 2, 0x12);
                        k += 1;
                        break;
                    }
                }
                while k != 11 {
                    self.sprite_slot_view_mut(k)
                        .set_oam_flags(CREDITS_HANDLE_SCENE_FADE_OAM_FLAGS[k - 7]);
                    self.sprite_slot_view_mut(k)
                        .set_direction(CREDITS_HANDLE_SCENE_FADE_DIRECTIONS[k - 7]);
                    self.credits_sprite_draw_activate_and_run_sprite(
                        k,
                        CREDITS_HANDLE_SCENE_FADE_CREDITS_CASE8_RUN_SPRITE_CHARS[k - 7],
                    );
                    k += 1;
                }
            }
            10 => {
                let k = 5usize;
                self.sprite_get16_bit_coords(k);
                if self.sprite_slot_view(k).pause() == 0 {
                    let xb = CREDITS_HANDLE_SCENE_FADE_WISH_POND_X_OFFSETS
                        [(self.get_random_number() & 7) as usize]
                        .wrapping_add(self.game_state.sprites.workspace.current_sprite_x() as u8);
                    let yb = CREDITS_HANDLE_SCENE_FADE_WISH_POND_Y_OFFSETS
                        [(self.get_random_number() & 7) as usize]
                        .wrapping_add(self.game_state.sprites.workspace.current_sprite_y() as u8);
                    self.credits_sprite_draw_add_sparkle(3, xb, yb);
                }
                for k in 3..5 {
                    if self.sprite_slot_view(k).delay_aux1() != 0 {
                        let delay = self.sprite_slot_view(k).delay_aux1().wrapping_sub(1);
                        self.sprite_slot_view_mut(k).set_delay_aux1(delay);
                    }
                    self.sprite_slot_view_mut(k).set_sprite_type(0xe3);
                    self.credits_sprite_draw_set_shadow_prop(k, 1);
                    self.credits_sprite_draw_activate_and_run_sprite(k, 8);
                }
                self.sprite_slot_view_mut(k).set_sprite_type(0x72);
                self.sprite_slot_view_mut(k).set_oam_flags(0x3b);
                self.sprite_slot_view_mut(k).set_state(9);
                self.sprite_slot_view_mut(k).set_b(9);
                self.credits_sprite_draw_preexisting_sprite_draw(k, 0x30);
            }
            11 => {
                if r16 >= 0x170 {
                    for k in 4..6 {
                        self.credits_sprite_draw_single(k, 1, 0x3e);
                    }
                    let k = 0usize;
                    self.sprite_slot_view_mut(k).set_oam_flags(0x39);
                    if r16 < 0x1c0 {
                        self.sprite_slot_view_mut(k).set_graphics(2);
                    } else if self.sprite_slot_view(k).delay_main() == 0 {
                        self.sprite_slot_view_mut(k).set_delay_main(0x20);
                        let graphics = (self.sprite_slot_view(k).graphics() ^ 1) & 1;
                        self.sprite_slot_view_mut(k).set_graphics(graphics);
                    }
                    self.credits_sprite_draw_single(k, 4, 6);
                } else {
                    for k in 0..2 {
                        self.sprite_slot_view_mut(k).set_sprite_type(0x1a);
                        self.sprite_slot_view_mut(k).set_oam_flags(0x39);
                        self.credits_sprite_draw_set_shadow_prop(k, 2);
                        let bak0 = self.game_state.frame.main_module;
                        self.credits_sprite_draw_activate_and_run_sprite(k, 0x0c);
                        self.set_main_module(bak0);
                        if self.sprite_slot_view(k).b() == 15 && self.sprite_slot_view(k).a() == 4 {
                            self.sprite_slot_view_mut(k + 2).set_delay_main(15);
                        }
                        let j = self.sprite_slot_view(k + 2).delay_main();
                        if j != 0 {
                            self.sprite_slot_view_mut(k + 2).set_oam_flags(2);
                            self.sprite_slot_view_mut(k + 2)
                                .set_graphics(CREDITS_HANDLE_SCENE_FADE_GRAPHICS_2[j as usize]);
                            self.credits_sprite_draw_single(k + 2, 2, 0x36);
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn credits_fade_scenes_12_to_15(&mut self, i: usize, r16: u16) {
        match i {
            12 => {
                let mut k = 6usize;
                let graphics = self.game_state.frame.frame_counter & 1;
                self.sprite_slot_view_mut(k).set_graphics(graphics);
                if self.sprite_slot_view(k).graphics() == 0 {
                    let x_delta = if sign8(self.sprite_slot_view(k).x_low().wrapping_sub(0x80)) {
                        1
                    } else {
                        0xff
                    };
                    let y_delta = if sign8(self.sprite_slot_view(k).y_low().wrapping_sub(0xb0)) {
                        1
                    } else {
                        0xff
                    };
                    self.sprite_slot_view_mut(k).add_x_velocity(x_delta);
                    self.sprite_slot_view_mut(k).add_y_velocity(y_delta);
                    self.sprite_move_xy(k);
                }
                let oam_flags = (self.sprite_slot_view(k).x_velocity() >> 1 & 0x40) ^ 0x7e;
                self.sprite_slot_view_mut(k).set_oam_flags(oam_flags);
                self.sprite_slot_view_mut(k).set_flags2(1);
                self.sprite_slot_view_mut(k).set_flags3(0x30);
                self.sprite_slot_view_mut(k).set_z(16);
                self.credits_sprite_draw_preexisting_sprite_draw(k, 8);
                k -= 1;
                self.sprite_slot_view_mut(k).set_oam_flags(0x37);
                self.credits_sprite_draw_set_shadow_prop(k, 2);
                self.credits_sprite_draw_activate_and_run_sprite(k, 12);
                k -= 1;
                self.credits_sprite_draw_activate_and_run_sprite(k, 8);
                k -= 1;
                self.credits_sprite_draw_activate_and_run_sprite(k, 8);
                k -= 1;
                loop {
                    self.credits_sprite_draw_single(
                        k,
                        CREDITS_HANDLE_SCENE_FADE_CREDITS_CASE12_SPRITE_GFX[k],
                        (k * 2) as u8,
                    );
                    if k == 0 {
                        self.ending_func2(k, 0x30);
                    } else if k & !1 != 0 {
                        let graphics = self.game_state.frame.frame_counter >> 3 & 1;
                        self.sprite_slot_view_mut(k).set_graphics(graphics);
                    } else {
                        let j = (self.game_state.frame.frame_counter & 0x1f) as usize;
                        if j < 0x0f {
                            self.sprite_slot_view_mut(k)
                                .set_z(CREDITS_HANDLE_SCENE_FADE_Z_OFFSETS[j]);
                        }
                        self.sprite_slot_view_mut(k)
                            .set_graphics(if j < 0x0f { 1 } else { 0 });
                        self.credits_sprite_draw_draw_shadow(k);
                    }
                    if k == 0 {
                        break;
                    }
                    k -= 1;
                }
            }
            13 => {
                let k = 0usize;
                if r16 == 0x200 {
                    self.sprite_slot_view_mut(k).set_x_velocity((-4i8) as u8);
                }
                let graphics = self.game_state.frame.frame_counter >> 4 & 1;
                self.sprite_slot_view_mut(k).set_graphics(graphics);
                if self.sprite_slot_view(k).x_low() == 56 {
                    self.sprite_slot_view_mut(k).set_x_velocity(0);
                    let graphics = self.sprite_slot_view(k).graphics().wrapping_add(2);
                    self.sprite_slot_view_mut(k).set_graphics(graphics);
                }
                self.credits_sprite_draw_single(k, 3, 0x34);
                self.sprite_move_xy(k);
            }
            14 => {
                let mut k = 6usize;
                while k != 0 {
                    if k >= 5 {
                        self.sprite_slot_view_mut(k).set_sprite_type(0);
                        self.credits_sprite_draw_set_shadow_prop(k, 1);
                        let graphics =
                            (self.game_state.frame.frame_counter.wrapping_add(0x4a) & 8) >> 3;
                        self.sprite_slot_view_mut(k).set_graphics(graphics);
                        self.sprite_slot_view_mut(k).set_z(32);
                        self.credits_sprite_draw_circling_birds(k);
                        let oam_flags = (self.sprite_slot_view(k).x_velocity() >> 1 & 0x40) ^ 0x0f;
                        self.sprite_slot_view_mut(k).set_oam_flags(oam_flags);
                        self.credits_sprite_draw_preexisting_sprite_draw(k, 8);
                    } else {
                        self.sprite_slot_view_mut(k).set_sprite_type(0x0d);
                        if k == 1 {
                            self.sprite_slot_view_mut(k).set_head_direction(0x0d);
                        }
                        self.credits_sprite_draw_set_shadow_prop(k, 3);
                        self.sprite_slot_view_mut(k).set_oam_flags(0x2b);
                        let mut a = self.sprite_slot_view(k).delay_main();
                        if a == 0 {
                            a = 0xc0;
                            self.sprite_slot_view_mut(k).set_delay_main(a);
                        }
                        a >>= 1;
                        if a == 0 {
                            self.sprite_slot_view_mut(k).set_y_velocity(0);
                            self.sprite_slot_view_mut(k).set_x_velocity(0);
                        } else if a < CREDITS_HANDLE_SCENE_FADE_CREDITS_CASE14_TIMING_THRESHOLDS[k]
                            && self.game_state.frame.frame_counter & 3 == 0
                            && self.sprite_slot_view(k).y_velocity() != 0
                        {
                            let mut v = self.sprite_slot_view(k).y_velocity().wrapping_sub(1);
                            self.sprite_slot_view_mut(k).set_y_velocity(v);
                            v = v.wrapping_sub(4);
                            if k < 3 {
                                v = (0u8).wrapping_sub(v);
                            }
                            self.sprite_slot_view_mut(k).set_x_velocity(v);
                        }
                        self.sprite_move_xy(k);
                        let graphics = CREDITS_HANDLE_SCENE_FADE_CREDITS_CASE14_BIRD_GFX_FRAMES
                            [((self.game_state.frame.frame_counter >> 3) & 3) as usize];
                        self.sprite_slot_view_mut(k).set_graphics(graphics);
                        self.credits_sprite_draw_preexisting_sprite_draw(k, 16);
                    }
                    k -= 1;
                }
                self.credits_sprite_draw_single(k, 3, 0x18);
                self.ending_func2(k, 0x20);
            }
            15 => {
                let sparkle_table = self
                    .asset_raw(73)
                    .unwrap_or_else(|| panic!("missing ending asset 73"));
                let sparkle_idx = sparkle_table[self.game_state.frame.frame_counter as usize] & 3;
                self.credits_sprite_draw_add_sparkle(
                    2,
                    CREDITS_HANDLE_SCENE_FADE_X_OFFSETS[sparkle_idx as usize],
                    CREDITS_HANDLE_SCENE_FADE_Y_OFFSETS[sparkle_idx as usize],
                );
                let mut k = 2usize;
                self.sprite_slot_view_mut(k).set_sprite_type(0x62);
                self.sprite_slot_view_mut(k).set_oam_flags(0x39);
                self.credits_sprite_draw_preexisting_sprite_draw(k, 0x18);
                let mut j = 1u8;
                loop {
                    k += 1;
                    if self.sprite_slot_view(k).delay_aux1() != 0 {
                        let delay = self.sprite_slot_view(k).delay_aux1().wrapping_sub(1);
                        self.sprite_slot_view_mut(k).set_delay_aux1(delay);
                    }
                    let oam_flags = (self.sprite_slot_view(k).x_velocity() >> 1 & 0x40)
                        ^ CREDITS_HANDLE_SCENE_FADE_OAM_FLAGS_2[j as usize];
                    self.sprite_slot_view_mut(k).set_oam_flags(oam_flags);
                    if self.sprite_slot_view(k).delay_main() == 0 {
                        self.sprite_slot_view_mut(k).set_delay_main(128);
                        self.sprite_slot_view_mut(k).set_a(0);
                    }
                    if self.sprite_slot_view(k).a() == 0 {
                        let graphics = (self.game_state.frame.frame_counter >> 2 & 1) + 2;
                        self.sprite_slot_view_mut(k).set_graphics(graphics);
                        self.credits_sprite_draw_move_squirrel(k);
                    } else if self.sprite_slot_view(k).delay_aux1() == 0 {
                        if self.sprite_slot_view(k).b() == 8 {
                            self.sprite_slot_view_mut(k).set_b(0);
                        }
                        let b = self.sprite_slot_view(k).b() & 7;
                        self.sprite_slot_view_mut(k)
                            .set_delay_aux1(CREDITS_HANDLE_SCENE_FADE_DELAYS[b as usize]);
                        let graphics = (self.sprite_slot_view(k).graphics() & 1) ^ 1;
                        self.sprite_slot_view_mut(k).set_graphics(graphics);
                        let b = self.sprite_slot_view(k).b().wrapping_add(1);
                        self.sprite_slot_view_mut(k).set_b(b);
                    }
                    self.credits_sprite_draw_single(k, 1, 20);
                    self.end_sequence_draw_shadow2(k);
                    if j == 0 {
                        break;
                    }
                    j -= 1;
                }
                self.credits_sprite_draw_walk_link_away_from_pedestal(k + 1);
            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn credits_sprite_draw_draw_shadow(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).set_oam_flags(0x30);
        self.credits_sprite_draw_set_shadow_prop(k, 0);
        self.oam_allocate_from_region_a(4);
        let mut info = self.ending_coords;
        // ROM $0E:A608
        self.sprite_draw_shadow_custom(k, &mut info, 10);
        self.ending_coords = info;
    }

    pub(in crate::zelda_rtl) fn end_sequence_draw_shadow2(&mut self, k: usize) {
        self.credits_sprite_draw_set_shadow_prop(k, 0);
        self.oam_allocate_from_region_a(4);
        let mut info = self.ending_coords;
        // ROM $0E:A608
        self.sprite_draw_shadow_custom(k, &mut info, 10);
        self.ending_coords = info;
    }

    pub(in crate::zelda_rtl) fn ending_func2(&mut self, k: usize, ain: u8) {
        self.sprite_slot_view_mut(k).set_oam_flags(ain);
        self.end_sequence_draw_shadow2(k);
        let mut j = self.sprite_slot_view(k).a();
        if self.sprite_slot_view(k).delay_main() == 0 {
            j = j.wrapping_add(1);
            if j == 8 {
                j = 6;
            } else if j == 22 {
                j = 21;
            } else if j == 28 {
                j = 27;
            }
            self.sprite_slot_view_mut(k).set_a(j);
            self.sprite_slot_view_mut(k)
                .set_delay_main(ENDING_FUNC2_DELAYS[j.wrapping_sub(1) as usize]);
        }
        let a = ENDING_FUNC2_ENDING_SPRITE_ANIMATION_STEPS[j as usize];
        let graphics = if a == -1 {
            self.game_state.frame.frame_counter >> 3 & 1
        } else {
            a as u8
        };
        self.sprite_slot_view_mut(k).set_graphics(graphics);
        if (j < 5 || (10..15).contains(&j)) && self.game_state.frame.frame_counter & 1 == 0 {
            let y_low = self.sprite_slot_view(k).y_low().wrapping_add(1);
            self.sprite_slot_view_mut(k).set_y_low(y_low);
        }
    }

    pub(in crate::zelda_rtl) fn credits_sprite_draw_activate_and_run_sprite(&mut self, k: usize, a: u8) {
        self.sprite_system_mut().set_cur_object_index(k as u8);
        self.oam_allocate_from_region_a(a);
        self.sprite_get16_bit_coords(k);
        let bak0 = self.game_state.frame.submodule;
        self.set_submodule(0);
        self.sprite_slot_view_mut(k).set_state(9);
        self.sprite_active_main_long(k);
        self.set_submodule(bak0);
    }

    pub(in crate::zelda_rtl) fn credits_sprite_draw_preexisting_sprite_draw(&mut self, k: usize, a: u8) {
        self.oam_allocate_from_region_a(a);
        self.sprite_system_mut().set_cur_object_index(k as u8);
        self.sprite_get16_bit_coords(k);
        self.sprite_active_main_long(k);
    }

    pub(in crate::zelda_rtl) fn credits_sprite_draw_single(&mut self, k: usize, a: u8, j: u8) {
        self.oam_allocate_from_region_a(a.wrapping_mul(4));
        self.sprite_get16_bit_coords(k);
        let entries = END_SEQUENCE_DRAW_FRAME_SETS[(j >> 1) as usize];
        let frame = entries[usize::from(self.sprite_slot_view(k).graphics())];
        debug_assert_eq!(frame.parts.len(), usize::from(a));
        let info = self.sprite_draw_multiple(k, frame);
        self.ending_coords = info;
    }

    pub(in crate::zelda_rtl) fn credits_sprite_draw_set_shadow_prop(&mut self, k: usize, a: u8) {
        self.sprite_slot_view_mut(k).set_flags2(a);
        self.sprite_slot_view_mut(k).set_flags3(16);
    }

    pub(in crate::zelda_rtl) fn credits_sprite_draw_add_sparkle(&mut self, j_count: usize, xb: u8, yb: u8) {
        self.sprite_slot_view_mut(0).set_c(j_count as u8);
        for k in 0..j_count {
            let mut j = self.sprite_slot_view(k).graphics();
            if self.sprite_slot_view(k).delay_main() == 0 {
                j = j.wrapping_add(1);
                if j >= 6 {
                    self.sprite_slot_view_mut(k).set_x_low(xb);
                    self.sprite_slot_view_mut(k).set_y_low(yb);
                    j = 0;
                }
                self.sprite_slot_view_mut(k).set_graphics(j);
                self.sprite_slot_view_mut(k)
                    .set_delay_main(CREDITS_SPRITE_DRAW_ADD_SPARKLE_DELAYS[j as usize]);
            }
            if j != 0 {
                self.credits_sprite_draw_single(k, 1, 0x1c);
            }
        }
    }

    pub(in crate::zelda_rtl) fn credits_sprite_draw_walk_link_away_from_pedestal(&mut self, k: usize) {
        if self.sprite_slot_view(k).delay_main() == 0 {
            let graphics = self.sprite_slot_view(k).graphics().wrapping_add(1) & 7;
            self.sprite_slot_view_mut(k).set_graphics(graphics);
            self.sprite_slot_view_mut(k).set_delay_main(4);
        }
        let dma = CREDITS_SPRITE_DRAW_WALK_LINK_AWAY_FROM_PEDESTAL_DMA_SOURCES
            [self.sprite_slot_view(k).graphics() as usize];
        self.follower_link_state_mut()
            .set_link_dma_graphics_index_word(dma);
        self.sprite_slot_view_mut(k).set_oam_flags(32);
        self.credits_sprite_draw_single(k, 2, 26);
        self.end_sequence_draw_shadow2(k);
        self.sprite_move_xy(k);
    }

    pub(in crate::zelda_rtl) fn credits_sprite_draw_move_squirrel(&mut self, k: usize) {
        if self.sprite_slot_view(k).delay_main() < 64 {
            let c = self.sprite_slot_view(k).c().wrapping_add(1) & 3;
            self.sprite_slot_view_mut(k).set_c(c);
            self.sprite_slot_view_mut(k).increment_a();
        } else {
            let j = self.sprite_slot_view(k).c() as usize;
            self.sprite_slot_view_mut(k)
                .set_x_velocity(CREDITS_SPRITE_DRAW_MOVE_SQUIRREL_X_VELOCITIES[j] as u8);
            self.sprite_slot_view_mut(k)
                .set_y_velocity(CREDITS_SPRITE_DRAW_MOVE_SQUIRREL_Y_VELOCITIES[j] as u8);
            self.sprite_move_xy(k);
        }
    }

    pub(in crate::zelda_rtl) fn credits_sprite_draw_circling_birds(&mut self, k: usize) {
        let j = self.sprite_slot_view(k).direction() & 1;
        let x_velocity = self
            .sprite_slot_view(k)
            .x_velocity()
            .wrapping_add(if j != 0 { 0xff } else { 1 });
        self.sprite_slot_view_mut(k).set_x_velocity(x_velocity);
        if self.sprite_slot_view(k).x_velocity()
            == CREDITS_SPRITE_DRAW_CIRCLING_BIRDS_TARGET_X_OFFSETS[j as usize] as u8
        {
            self.sprite_slot_view_mut(k).increment_direction();
        }
        if self.game_state.frame.frame_counter & 1 == 0 {
            let j = self.sprite_slot_view(k).head_direction() & 1;
            let y_velocity = self
                .sprite_slot_view(k)
                .y_velocity()
                .wrapping_add(if j != 0 { 0xff } else { 1 });
            self.sprite_slot_view_mut(k).set_y_velocity(y_velocity);
            if self.sprite_slot_view(k).y_velocity()
                == CREDITS_SPRITE_DRAW_CIRCLING_BIRDS_TARGET_Y_OFFSETS[j as usize] as u8
            {
                let head_direction = self.sprite_slot_view(k).head_direction().wrapping_add(1);
                self.sprite_slot_view_mut(k)
                    .set_head_direction(head_direction);
            }
        }
        self.sprite_move_xy(k);
    }

    pub(in crate::zelda_rtl) fn credits_handle_camera_scroll_control(&mut self) {
        if self.game_state.player.follower_link.y_velocity() != 0 {
            let y_vel = self.game_state.player.follower_link.y_velocity_signed();
            self.add_bg2_v_copy2_signed(y_vel);
            let which_axis = if y_vel < 0 { 0 } else { 1 };
            let other_axis = if y_vel < 0 { 1 } else { 0 };
            let mut value = self
                .game_state
                .world
                .camera_boundaries
                .overworld_scroll_counter_for_axis(which_axis)
                .wrapping_add(y_vel.unsigned_abs() as u16);
            if (value as i16).wrapping_sub(0x10) >= 0 {
                value = value.wrapping_sub(0x10);
                let bits =
                    self.screen_transition_direction_bits_word() | if y_vel < 0 { 8 } else { 4 };
                self.set_screen_transition_direction_bits_word(bits);
            }
            self.set_overworld_scroll_counter_for_axis(which_axis, value);
            self.set_overworld_scroll_counter_for_axis(other_axis, 0u16.wrapping_sub(value));
            let mut r4 = y_vel as i16 as u16;
            self.set_overworld_vertical_scroll_delta(r4);
            let oi = self.game_state.world.region.overlay_index();
            if oi != 0x97 && oi != 0x9d {
                let subp;
                if oi == 0xb5 || oi == 0xbe {
                    subp = (r4 & 3) << 14;
                    r4 = ((r4 as i16) >> 2) as u16;
                } else {
                    subp = (r4 & 1) << 15;
                    r4 = ((r4 as i16) >> 1) as u16;
                }
                self.add_bg1_v_copy2_subpixel(subp, r4);
            }
        }
        if self.game_state.player.follower_link.x_velocity() != 0 {
            let x_vel = self.game_state.player.follower_link.x_velocity_signed();
            self.add_bg2_h_copy2_signed(x_vel);
            let which_axis = if x_vel < 0 { 2 } else { 3 };
            let other_axis = if x_vel < 0 { 3 } else { 2 };
            let mut value = self
                .game_state
                .world
                .camera_boundaries
                .overworld_scroll_counter_for_axis(which_axis)
                .wrapping_add(x_vel.unsigned_abs() as u16);
            if (value as i16).wrapping_sub(0x10) >= 0 {
                value = value.wrapping_sub(0x10);
                let bits =
                    self.screen_transition_direction_bits_word() | if x_vel < 0 { 2 } else { 1 };
                self.set_screen_transition_direction_bits_word(bits);
            }
            self.set_overworld_scroll_counter_for_axis(which_axis, value);
            self.set_overworld_scroll_counter_for_axis(other_axis, 0u16.wrapping_sub(value));
            let mut r4 = x_vel as i16 as u16;
            self.set_overworld_horizontal_scroll_delta(r4);
            let oi = self.game_state.world.region.overlay_index();
            if oi != 0x97 && oi != 0x9d && r4 != 0 {
                let subp;
                if oi == 0x95 || oi == 0x9e {
                    subp = (r4 & 3) << 14;
                    r4 = ((r4 as i16) >> 2) as u16;
                } else {
                    subp = (r4 & 1) << 15;
                    r4 = ((r4 as i16) >> 1) as u16;
                }
                self.add_bg1_h_copy2_subpixel(subp, r4);
            }
        }
        if self.game_state.world.region.overlay_index() == 0x9c {
            self.subtract_bg1_v_copy2_subpixel(0x2000, 0);
            let bg1v = self
                .game_state
                .display
                .ppu_scroll_copy
                .bg1_v_copy2()
                .wrapping_add(self.overworld_vertical_scroll_delta());
            self.set_bg1_y(bg1v);
            self.copy_bg2_h_live_to_bg1_h_live();
        } else if self.game_state.world.region.overlay_index() == 0x97
            || self.game_state.world.region.overlay_index() == 0x9d
        {
            self.add_bg1_v_copy2_subpixel(0x2000, 0);
            self.add_bg1_h_copy2_subpixel(0x2000, 0);
        }
        if self.game_state.world.location.dungeon_room() == 0x181 {
            let bg2v = self.game_state.display.ppu_scroll_copy.bg2_v_copy2() | 0x100;
            self.set_bg1_y(bg2v);
            self.copy_bg2_h_live_to_bg1_h_live();
        }
    }
}
