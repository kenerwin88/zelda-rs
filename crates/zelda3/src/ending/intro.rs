//! Module 00 Triforce intro, sword drop/flash animation, logo display, and intro sprite actors.

use super::*;

impl ZeldaState {
    pub(in crate::zelda_rtl) fn fade_music_and_reset_sram_mirror(&mut self) {
        self.set_irq_control_flag(0xff);
        self.set_main_screen_layers(0x15);
        self.display_update().set_sub_screen_layers(0);
        self.set_indoor_flag(0);
        self.signals_mut().set_music_control(0xf1);
        self.display_update().set_backdrop_color_black();
        self.follower_link_state_mut()
            .clear_link_state_block_for_ending();
        self.clear_live_save();
        self.frame_mut().set_main_module(1);
        self.signals_mut().set_restart_check_flag(1);
        self.frame_mut().set_submodule(0);
    }

    pub(in crate::zelda_rtl) fn load_triforce_sprite_palette(&mut self) {
        for (i, color) in POLYHEDRAL_PALETTE.iter().enumerate() {
            self.set_main_color_asset(0xd0 + i, *color);
        }
        self.signals_mut().increment_cgram_update_flag();
    }

    /// ROM: `Module00_Intro`
    pub(in crate::zelda_rtl) fn module00_intro(&mut self) {
        let skip_at = if self
            .game_state
            .enhanced_features
            .has(FEATURES0_SKIP_INTRO_ON_KEYPRESS)
        {
            4
        } else {
            8
        };

        if self.game_state.frame.submodule >= skip_at
            && (((self.game_state.player.follower_link.filtered_joypad_l() & 0xc0)
                | self.game_state.player.follower_link.filtered_joypad_h())
                & 0xd0)
                != 0
        {
            self.fade_music_and_reset_sram_mirror();
            return;
        }

        match self.game_state.frame.submodule {
            0 => self.intro_init(),
            1 => self.intro_init_continue(),
            2 | 10 => self.intro_initialize_triforce_poly_thread(),
            3 | 4 | 9 | 11 => self.intro_handle_all_triforce_animations(),
            5 => self.intro_zelda_fadein(),
            6 => self.intro_sword_coming_down(),
            7 => self.intro_fade_in_bg(),
            8 => self.intro_wait_player(),
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn intro_zelda_fadein(&mut self) {
        self.intro_handle_all_triforce_animations();
        if self.game_state.frame.frame_counter & 1 == 0 {
            return;
        }
        self.palette_fade_intro_one_step();
        if self.game_state.display.palette_filter.countdown() == 0 {
            self.frame_mut().set_subsubmodule(42);
            self.frame_mut().increment_submodule();
            self.intro_setup_sword_and_intro_flash();
        } else if self.game_state.display.palette_filter.countdown() == 13 {
            self.set_main_screen_layers(0x15);
            self.display_update().set_sub_screen_layers(0);
        }
    }

    pub(in crate::zelda_rtl) fn intro_setup_sword_and_intro_flash(&mut self) {
        self.intro_sword_mut().reset_sword_state();
        self.intro_periodic_sword_and_intro_flash();
    }

    pub(in crate::zelda_rtl) fn intro_sword_coming_down(&mut self) {
        self.intro_handle_all_triforce_animations();
        self.attract_scene_mut().clear_intro_did_run_step();
        self.deactivate_nmi_thread();
        self.intro_periodic_sword_and_intro_flash();
        self.frame_mut().decrement_subsubmodule();
        if self.game_state.frame.subsubmodule == 0 {
            self.frame_mut().increment_submodule();
            self.set_color_window_selection(2);
            self.set_color_math_control(0x22);
            self.set_countdown_word(31);
            self.display_update().set_sub_screen_layers(2);
        }
    }

    pub(in crate::zelda_rtl) fn intro_fade_in_bg(&mut self) {
        self.intro_periodic_sword_and_intro_flash();
        self.intro_handle_all_triforce_animations();
        if self.game_state.display.palette_filter.countdown() != 0 {
            if self.game_state.frame.frame_counter & 1 != 0 {
                self.palette_fade_intro2();
            }
        } else if (((self.game_state.player.follower_link.filtered_joypad_l() & 0xc0)
            | self.game_state.player.follower_link.filtered_joypad_h())
            & 0xd0)
            != 0
        {
            self.fade_music_and_reset_sram_mirror();
        } else {
            self.frame_mut().decrement_subsubmodule();
            if self.game_state.frame.subsubmodule == 0 {
                self.frame_mut().increment_submodule();
            }
        }
    }

    pub(in crate::zelda_rtl) fn intro_wait_player(&mut self) {
        self.intro_handle_all_triforce_animations();
        self.attract_scene_mut().clear_intro_did_run_step();
        self.deactivate_nmi_thread();
        self.intro_periodic_sword_and_intro_flash();
        self.frame_mut().decrement_subsubmodule();
        if self.game_state.frame.subsubmodule == 0 {
            self.frame_mut().increment_submodule();
            self.frame_mut().enter_module(20, 0);
            self.follower_link_state_mut().set_x(0);
        }
    }

    pub(in crate::zelda_rtl) fn intro_periodic_sword_and_intro_flash(&mut self) {
         // $0C:FE56..FE5C: bank and timer.
        if self.game_state.intro_sword.sparkle_timer() != 0 {
            self.intro_sword_mut().decrement_sparkle_timer();
        }
         // $0C:FE5F..FE62: separately owned backdrop call.
        self.display_update().set_backdrop_color_black();
         // $0C:FE63..FE67: flash guard.
        if self
            .game_state
            .ending
            .attract_scene
            .intro_palette_flash_count()
            != 0
        {
             // $0C:FE68..FE6B: flash cadence.
            if self
                .game_state
                .ending
                .attract_scene
                .intro_palette_flash_count()
                & 3
                != 0
            {
                 // $0C:FE6C..FE78: component update.
                let flash = if self
                    .game_state
                    .enhanced_features
                    .has(FEATURE_DIM_ENDING_FLASHES)
                {
                    0x05
                } else {
                    0x1f
                };
                let flash_component = self.game_state.intro_sword.flash_rgb_channel();

                self.or_fixed_color_component(flash_component, flash);
                self.intro_sword_mut().cycle_flash_rgb_channel();
            }
             // $0C:FE7D..FE7F: flash countdown.
            self.attract_scene_mut()
                .decrement_intro_palette_flash_count();
        }

         // $0C:FE80..FE81: ten sword objects.
        let sword_y = self.game_state.intro_sword.ypos();
        for j in (0..10).rev() {
             // $0C:FE82..FEAC: coordinates, attributes, clipping.
            let y = sword_y.wrapping_add(INTRO_PERIODIC_SWORD_AND_INTRO_FLASH_Y_OFFSETS[j]);

             // $0C:FEB0..FEBA: Y store and loop.

            let visible_y = if y & 0xff00 != 0 { 0xf8u8 } else { y as u8 }.wrapping_sub(8);
            self.oam_update().set_oam_plain(
                0x52 + j,
                INTRO_PERIODIC_SWORD_AND_INTRO_FLASH_X_OFFSETS[j],
                visible_y,
                INTRO_PERIODIC_SWORD_AND_INTRO_FLASH_CHARS[j],
                0x21,
                2,
            );
        }

         // $0C:FEBB..FEC3: sword landing guard.
        if sword_y != 30 {
            if sword_y == 0xffbe {
                self.signals_mut().set_sound_effect_1(1);
            } else {
                if sword_y == 14 {
                    self.intro_sword_mut().set_flash_rgb_channel_word(0);
                    self.attract_scene_mut().set_intro_palette_flash_count(0x20);
                    self.signals_mut().set_sound_effect_1(0x2c);
                }
            }
             // $0C:FEDC..FEE1: advance Y.
            self.intro_sword_mut().set_ypos(sword_y.wrapping_add(16));
        }

        match self.game_state.intro_sword.anim_phase() {
            0 => {
                if self
                    .game_state
                    .ending
                    .attract_scene
                    .intro_palette_flash_count()
                    == 0
                    && self.game_state.intro_sword.ypos() == 30
                {
                    self.intro_sword_mut().advance_anim_step();
                }
            }
            1 => {
                 // $0C:FF13..FF48: first sparkle countdown/draw.
                if self.game_state.intro_sword.sparkle_timer() == 0 {
                    if self
                        .intro_sword_mut()
                        .decrement_sparkle_step_check_negative()
                    {
                        self.intro_sword_mut().set_sparkle_step(0);
                        self.intro_sword_mut().set_sparkle_timer(2);
                        self.intro_sword_mut().advance_anim_step();
                        return;
                    }

                    let timer = INTRO_PERIODIC_SWORD_AND_INTRO_FLASH_INTRO_SWORD_SPARKLE_TIMERS
                        [self.game_state.intro_sword.sparkle_step() as usize];
                    self.intro_sword_mut().set_sparkle_timer(timer);
                }

                let tile_number = INTRO_PERIODIC_SWORD_AND_INTRO_FLASH_SPARKLE_CHARS
                        [self.game_state.intro_sword.sparkle_step() as usize];
                self.oam_update().set_oam_plain(
                    0x50,
                    0x44,
                    0x43,
                    tile_number,
                    0x25,
                    0,
                );
            }
            2 => {
                 // $0C:FF51..FFB0: descending sparkle pair.
                let k = self.game_state.intro_sword.sparkle_step() as usize;
                if k >= 7 {
                    return;
                }
                let y_base = self.game_state.intro_sword.sparkle_y_offset().min(0x4f);
                let y = y_base
                    .wrapping_add(self.game_state.intro_sword.ypos() as u8)
                    .wrapping_add(0x31);
                self.oam_update().set_oam_plain(
                    0x50,
                    0x42,
                    y,
                    INTRO_PERIODIC_SWORD_AND_INTRO_FLASH_SPARKLE_CHARS_2[k],
                    0x23,
                    0,
                );
                self.oam_update().set_oam_plain(
                    0x51,
                    0x42,
                    y.wrapping_add(8),
                    INTRO_PERIODIC_SWORD_AND_INTRO_FLASH_SPARKLE_CHARS_2[k + 1],
                    0x23,
                    0,
                );
                if self.game_state.intro_sword.sparkle_timer() == 0 {
                    self.intro_sword_mut().advance_sparkle_y_offset();
                    let _offset = self.game_state.intro_sword.sparkle_y_offset();

                    if matches!(
                        self.game_state.intro_sword.sparkle_y_offset(),
                        0x04 | 0x48 | 0x4c | 0x58
                    ) {
                        let step = self.game_state.intro_sword.sparkle_step().wrapping_add(2);
                        self.intro_sword_mut().set_sparkle_step(step);
                    }
                }

            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn intro_init(&mut self) {
        self.intro_setup_screen();
        self.set_screen_brightness(15);
        self.frame_mut().set_subsubmodule(0);
        self.signals_mut().increment_cgram_update_flag();
        self.frame_mut().increment_submodule();
        self.signals_mut().set_sound_effect_2(10);
        self.intro_init_continue();
    }

    pub(in crate::zelda_rtl) fn intro_setup_screen(&mut self) {
        self.set_core_update_disable_flag(0x80);
        self.enable_force_blank();
        self.set_main_screen_layers(16);
        self.display_update().set_sub_screen_layers(0);
        self.intro_initialize_background_settings();
        self.set_color_window_selection(0x20);
        self.zelda_ppu_write(0x2101, 0x02);
        self.set_chr_halfslot_request(20);
        self.graphics_load_chr_half_slot();
        self.clear_chr_halfslot_request();
        self.load_ow_music_if_needed();

        for i in 0..17 {
            self.display_update()
                .set_main_color_constant(144 + i, 0x7fff);
            self.ppu.vram[0x27f0 + i] = 0;
        }

        self.ending_scratch_mut().set_primary_word(0x1ffe);
        self.ending_scratch_mut().set_secondary_word(0x1bfe);
    }

    pub(in crate::zelda_rtl) fn intro_initialize_background_settings(&mut self) {
        self.zelda_ppu_write(0x2133, 0x00);
        self.display_update().set_bg_mode(9);
        self.display_update().set_mosaic_copy(0);
        self.zelda_ppu_write(0x2107, 0x13);
        self.zelda_ppu_write(0x2108, 0x03);
        self.zelda_ppu_write(0x2109, 0x63);
        self.zelda_ppu_write(0x210b, 0x22);
        self.zelda_ppu_write(0x210c, 0x07);
        self.set_color_math_control(32);
        self.display_update().set_fixed_color_red(32);
        self.display_update().set_fixed_color_green(64);
        self.display_update().set_fixed_color_blue(128);
    }

    pub(in crate::zelda_rtl) fn intro_init_continue(&mut self) {
        self.oam_update().intro_display_logo();
        let t = self.game_state.frame.subsubmodule;
        self.frame_mut().increment_subsubmodule();
        match t {
            0..=7 => self.intro_clear1kb_blocks_of_wram(),
            8 => self.intro_load_text_pointers_and_palettes(),
            9 => self.load_item_gfx_into_wram_4bpp_buffer(),
            10 => self.load_follower_graphics(),
            _ => {
                self.decrement_screen_brightness();
                if self.game_state.display.screen_brightness == 0 {
                    self.intro_initialize_memory_darken();
                }
            }
        }
    }

    pub(in crate::zelda_rtl) fn intro_load_text_pointers_and_palettes(&mut self) {
        self.text_generate_message_pointers();
        self.overworld_load_all_palettes();
    }

    pub(in crate::zelda_rtl) fn intro_initialize_memory_darken(&mut self) {
        self.enable_force_blank();
        self.erase_tile_maps_normal();
        self.zelda_ppu_write(0x2101, 0x02);
        self.game_state.world.palette_theme.set_main_tile_theme_index(35);
        self.sprite_system_mut().set_graphics_index(125);
        self.game_state.world.palette_theme.set_aux_tile_theme_index(81);
        self.game_state.world.palette_theme
            .set_misc_sprites_graphics_index(8);
        self.load_default_graphics();
        self.initialize_tilesets();
        self.decompress_animated_dungeon_tiles(0x5d);
        self.set_bg_tile_animation_countdown(2);
        self.set_overworld_screen(0);
        self.set_palette_main_indoors(0);
        self.set_overworld_palette_aux3_lo(0);
        self.ending_scratch_mut().set_primary_word(0);
        self.ending_scratch_mut().set_secondary_word(0);
        self.set_darkening_or_lightening_screen_word(2);
        self.set_countdown_word(31);
        self.clear_mosaic_target_level();
        self.frame_mut().increment_submodule();
    }

    pub(in crate::zelda_rtl) fn intro_initialize_triforce_poly_thread(&mut self) {
        self.game_state.world.palette_theme
            .set_misc_sprites_graphics_index(8);
        self.load_common_sprites();
        self.intro_init_gfx_helper();
        self.game_state.ending.intro_actor_mut(0).set_init_phase(1);
        self.game_state.ending.intro_actor_mut(1).set_init_phase(1);
        self.game_state.ending.intro_actor_mut(2).set_init_phase(1);
        self.game_state.ending.intro_actor_mut(0).set_subtype(0);
        self.game_state.ending.intro_actor_mut(1).set_subtype(0);
        self.game_state.ending.intro_actor_mut(2).set_subtype(0);
        self.game_state.ending.intro_actor_mut(4).set_init_phase(1);
        self.game_state.ending.intro_actor_mut(4).set_subtype(2);
        self.set_screen_brightness(15);
        self.frame_mut().increment_submodule();
    }

    pub(in crate::zelda_rtl) fn intro_init_gfx_helper(&mut self) {
        self.polyhedral_initialize_thread();
        self.load_triforce_sprite_palette();
        self.set_vertical_irq_trigger(0x90);
        self.game_state.poly.poly_runtime_mut().set_config1(0xff);
        self.game_state.poly.poly_runtime_mut().set_base_x(32);
        self.game_state.poly.poly_runtime_mut().set_base_y(32);
        self.game_state
            .poly
            .poly_runtime_mut()
            .set_shape_depth_bias_low(32);
        self.game_state.poly.poly_runtime_mut().set_angle_a(0xa0);
        self.game_state.poly.poly_runtime_mut().set_angle_b(0x60);
        self.game_state.poly.poly_runtime_mut().set_color_mode(1);
        self.game_state.poly.poly_runtime_mut().set_model(1);
        self.activate_nmi_thread();
        self.mark_poly_thread_go();
        self.attract_scene_mut().clear_intro_step_state_block();
        self.game_state.ending.intro_actors =
            crate::game_state::IntroActorState::load_from_ram(&self.ram);
    }

    /// ROM: `Polyhedral_InitializeThread`
    pub(in crate::zelda_rtl) fn polyhedral_initialize_thread(&mut self) {
        self.clear_poly_thread_work_area();
        self.set_nmi_thread_stack_pointer(0x1f31);
        self.write_poly_thread_init_bytes();
    }

    pub(in crate::zelda_rtl) fn intro_handle_all_triforce_animations(&mut self) {
        self.attract_scene_mut().increment_intro_frame_counter();
        self.intro_animate_triforce();
        self.scene_animate_every_sprite();
    }

    pub(in crate::zelda_rtl) fn intro_animate_triforce(&mut self) {
        self.activate_nmi_thread();
        if self.game_state.ending.attract_scene.intro_did_run_step() == 0 {
            self.intro_run_step();
            self.mark_poly_thread_go();
        }
    }

    pub(in crate::zelda_rtl) fn intro_run_step(&mut self) {
        // $0C:C448..C44E dispatches through the six-word inline table.
        // JumpTableLocal pops its call frame at $00:8783: its tail belongs
        // to this caller. Never decode the table as instructions.

        {
        }

        match self.game_state.ending.attract_scene.intro_step_index() {
            0 => {
                self.attract_scene_mut().increment_intro_step_timer();
                if self.game_state.ending.attract_scene.intro_step_timer() == 64 {
                    self.attract_scene_mut().increment_intro_step_index();
                }

                self.game_state.poly.poly_runtime_mut().add_angle_b(5);
                self.game_state.poly.poly_runtime_mut().add_angle_a(3);
            }
            1 => {
                if self.game_state.poly.runtime.config1() < 2 {
                    self.game_state.poly.poly_runtime_mut().clear_config1();
                    self.attract_scene_mut().increment_intro_step_index();
                    self.attract_scene_mut().set_intro_step_timer(64);
                    return;
                }

                self.game_state.poly.poly_runtime_mut().subtract_config1(2);
                self.game_state.poly.poly_runtime_mut().add_angle_b(5);
                self.game_state.poly.poly_runtime_mut().add_angle_a(3);
                if self.game_state.poly.runtime.config1() < 225 {
                    self.frame_mut().set_submodule(4);
                }

                if self.game_state.poly.runtime.config1() == 113 {
                    self.signals_mut().set_music_control(1);
                }

            }
            2 => {
                self.attract_scene_mut().decrement_intro_step_timer();
                if self.game_state.ending.attract_scene.intro_step_timer() == 0 {
                    self.attract_scene_mut().increment_intro_step_index();
                } else {
                    self.game_state.poly.poly_runtime_mut().add_angle_b(5);
                    self.game_state.poly.poly_runtime_mut().add_angle_a(3);
                }
            }
            3 => {
                if self.game_state.poly.runtime.angle_b() >= 250
                    && self.game_state.poly.runtime.angle_a() >= 252
                {
                    self.attract_scene_mut().increment_intro_step_index();
                    self.attract_scene_mut().set_intro_step_timer(32);
                } else {
                    self.game_state.poly.poly_runtime_mut().add_angle_b(5);
                    self.game_state.poly.poly_runtime_mut().add_angle_a(3);
                }
            }
            4 => {
                self.game_state.poly.poly_runtime_mut().set_angle_b(0);
                self.game_state.poly.poly_runtime_mut().set_angle_a(0);
                self.attract_scene_mut().decrement_intro_step_timer();
                if self.game_state.ending.attract_scene.intro_step_timer() == 0 {
                    self.attract_scene_mut().increment_intro_step_index();
                    self.game_state.ending.intro_actor_mut(5).set_init_phase(1);
                    self.game_state.ending.intro_actor_mut(5).set_subtype(3);
                    self.set_main_screen_layers(0x10);
                    self.display_update().set_sub_screen_layers(5);
                    self.set_color_window_selection(2);
                    self.set_color_math_control(0x31);
                    self.frame_mut().set_subsubmodule(0);
                    self.signals_mut().increment_cgram_update_flag();
                    self.request_background_stripes(BackgroundStripes::Intro);
                    self.frame_mut().increment_submodule();
                }

            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn scene_animate_every_sprite(&mut self) {
        self.reset_intro_sprite_oam_cursor();
        for k in (0..8).rev() {
            self.intro_anim_one_obj(k);

        }

    }

    pub(in crate::zelda_rtl) fn intro_anim_one_obj(&mut self, k: usize) {
        match self.game_state.ending.intro_actor(k).init_phase() {
            1 => match self.game_state.ending.intro_actor(k).subtype() {
                0 => self.game_state.ending.intro_sprite_type_a_0(k),
                1 => self.exit_0_cca90(k),
                2 => self.game_state.ending.initialize_scene_sprite_copyright(k),
                3 => self.game_state.ending.initialize_scene_sprite_sparkle(k),
                4..=6 => self
                    .game_state
                    .ending
                    .initialize_scene_sprite_triforce_room_triangle(k),
                7 => self
                    .game_state
                    .ending
                    .initialize_scene_sprite_credits_triangle(k),
                _ => {}
            },
            2 => match self.game_state.ending.intro_actor(k).subtype() {
                0 => self.intro_sprite_type_b_0(k),
                1 => self.exit_0_cca90(k),
                2 => self.animate_scene_sprite_copyright(k),
                3 => self.animate_scene_sprite_sparkle(k),
                4..=6 => self.intro_sprite_type_b_456(k),
                7 => self.animate_scene_sprite_credits_triangle(k),
                _ => {}
            },
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn intro_sprite_type_b_0(&mut self, k: usize) {
        self.animate_scene_sprite_draw_triangle(k);
        self.game_state.ending.animate_scene_sprite_move_triangle(k);
        if self.game_state.ending.attract_scene.intro_step_index() != 5 {
            if self.game_state.ending.attract_scene.intro_frame_counter() & 31 == 0 {
                self.game_state
                    .ending
                    .intro_actor_mut(k)
                    .add_x_velocity(INTRO_SPRITE_TYPE_A_0_X_VELOCITIES[k] as u8);
                self.game_state
                    .ending
                    .intro_actor_mut(k)
                    .add_y_velocity(INTRO_SPRITE_TYPE_A_0_Y_VELOCITIES[k] as u8);
            }
            if self.game_state.ending.intro_actor(k).x_low() == INTRO_SPRITE_TYPE_B_0_X_LIMITS[k] {
                self.game_state.ending.intro_actor_mut(k).set_x_velocity(0);
            }
            if self.game_state.ending.intro_actor(k).y_low() == INTRO_SPRITE_TYPE_B_0_Y_LIMITS[k] {
                self.game_state.ending.intro_actor_mut(k).set_y_velocity(0);
            }
        } else {
            self.game_state.ending.intro_actor_mut(k).set_x_velocity(0);
            self.game_state.ending.intro_actor_mut(k).set_y_velocity(0);
        }
    }

    pub(in crate::zelda_rtl) fn animate_scene_sprite_copyright(&mut self, k: usize) {
        self.animate_scene_sprite_add_objects_to_oam_buffer(
            k,
            &ANIMATE_SCENE_SPRITE_COPYRIGHT_SPRITE_ENTRIES,
        );
    }

    pub(in crate::zelda_rtl) fn animate_scene_sprite_sparkle(&mut self, k: usize) {
        let state = self.game_state.ending.intro_actor(k).state();
        if state < 4 {
            self.animate_scene_sprite_add_objects_to_oam_buffer(
                k,
                &ANIMATE_SCENE_SPRITE_SPARKLE_SPRITE_ENTRIES[state as usize..state as usize + 1],
            );
        }

        let next_state = ANIMATE_SCENE_SPRITE_SPARKLE_STATES
            [(self.game_state.ending.attract_scene.intro_frame_counter() >> 2 & 7) as usize];
        self.game_state
            .ending
            .intro_actor_mut(k)
            .set_state(next_state);
        let j = (self.game_state.ending.attract_scene.intro_frame_counter() >> 5 & 3) as usize;
        self.game_state
            .ending
            .intro_actor_mut(k)
            .set_x_low(INITIALIZE_SCENE_SPRITE_SPARKLE_X_OFFSETS[j]);
        self.game_state
            .ending
            .intro_actor_mut(k)
            .set_y_low(INITIALIZE_SCENE_SPRITE_SPARKLE_Y_OFFSETS[j]);
    }

    pub(in crate::zelda_rtl) fn animate_scene_sprite_draw_triangle(&mut self, k: usize) {
        self.animate_scene_sprite_add_objects_to_oam_buffer(
            k,
            if k == 2 {
                &ANIMATE_SCENE_SPRITE_DRAW_TRIANGLE_RIGHT_ENTRIES
            } else {
                &ANIMATE_SCENE_SPRITE_DRAW_TRIANGLE_LEFT_ENTRIES
            },
        );
    }
}

impl crate::game_state::EndingState {
    pub(in crate::zelda_rtl) fn intro_sprite_type_a_0(&mut self, k: usize) {
        self.write_intro_x(k, INTRO_SPRITE_TYPE_A_0_X_OFFSETS[k]);
        self.write_intro_y(k, INTRO_SPRITE_TYPE_A_0_Y_OFFSETS[k]);
        self.intro_actor_mut(k)
            .add_x_velocity(INTRO_SPRITE_TYPE_A_0_X_VELOCITIES[k] as u8);
        self.intro_actor_mut(k)
            .add_y_velocity(INTRO_SPRITE_TYPE_A_0_Y_VELOCITIES[k] as u8);
        self.intro_actor_mut(k).increment_init_phase();
    }

    pub(in crate::zelda_rtl) fn initialize_scene_sprite_copyright(&mut self, k: usize) {
        self.write_intro_x(k, 76);
        self.write_intro_y(k, 184);
        self.intro_actor_mut(k).increment_init_phase();
    }

    pub(in crate::zelda_rtl) fn initialize_scene_sprite_sparkle(&mut self, k: usize) {
        let j = (self.attract_scene.intro_frame_counter() >> 5 & 3) as usize;
        self.intro_actor_mut(k)
            .set_x_low(INITIALIZE_SCENE_SPRITE_SPARKLE_X_OFFSETS[j]);
        self.intro_actor_mut(k)
            .set_y_low(INITIALIZE_SCENE_SPRITE_SPARKLE_Y_OFFSETS[j]);
        self.intro_actor_mut(k).increment_init_phase();
    }

    pub(in crate::zelda_rtl) fn animate_scene_sprite_move_triangle(&mut self, k: usize) {
        if self.intro_actor(k).x_velocity() != 0 {
            self.intro_actor_mut(k).move_x();
        }
        if self.intro_actor(k).y_velocity() != 0 {
            self.intro_actor_mut(k).move_y();
        }
    }
}

impl crate::zelda_rtl::OamUpdate<'_> {
    pub(in crate::zelda_rtl) fn intro_display_logo(&mut self) {
        for i in 0..4 {
            self.set_oam_plain(
                i,
                INTRO_DISPLAY_LOGO_INTRO_LOGO_X[i],
                0x68,
                INTRO_DISPLAY_LOGO_INTRO_LOGO_TILE[i],
                0x32,
                2,
            );
        }
    }
}
