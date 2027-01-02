//! Palette animations, secret reveals, peg puzzles, mosaic fade-in, 32x32 map updates, bombable tiles, and event overlays.

use super::*;

impl ZeldaState {
    /// ROM: `Palette_AnimGetMasterSword2`
    pub(in crate::zelda_rtl) fn palette_anim_get_master_sword2(&mut self) {
        let aux = self
            .game_state
            .display
            .palette_buffer
            .aux_full_slice()
            .to_vec();
        self.display_update().backup_overworld_palette_from_tagged(
            &aux,
            crate::game_state::PaletteSliceSource::MirrorBank(zelda3_palette::Bank::Aux),
        );
        for i in 0..256 {
            self.display_update().set_aux_color_constant(i, 0x7fff);
        }
        self.display_update().copy_color(
            (zelda3_palette::Bank::Main, 0),
            (zelda3_palette::Bank::Main, 32),
        );
        self.set_countdown(0);
        self.set_darkening_or_lightening_screen(2);
        self.frame_mut().increment_subsubmodule();
    }

    /// ROM: `Palette_AnimGetMasterSword`
    pub(in crate::zelda_rtl) fn palette_anim_get_master_sword(&mut self) {
        if self.game_state.frame.subsubmodule == 0 {
            self.palette_anim_get_master_sword2();
            return;
        }

        self.palette_filter_blinding_white();
        if self
            .game_state
            .display
            .palette_filter
            .darkening_or_lightening_screen()
            == 0xff
        {
            for i in 0..8 {
                self.display_update().set_main_color_constant(0x58 + i, 0);
                self.display_update().set_aux_color_constant(0x58 + i, 0);
            }
            self.set_countdown(0);
            self.set_darkening_or_lightening_screen(0);
            self.frame_mut().set_submodule(0);
        } else {
            self.display_update().palette_anim_get_master_sword3();
        }
    }

    pub(in crate::zelda_rtl) fn overworld_reveal_secret(&mut self, pos: u16) -> u16 {
        self.overworld_reveal_secret_result(pos).0
    }

    // The caller's BCS observes the routine's SEC/CLC, independently of the
    // semantic replacement tile. A missing record and a low-kind record both
    // return no replacement but leave different carry values in the ROM.
    pub(super) fn overworld_reveal_secret_result(&mut self, pos: u16) -> (u16, bool) {
        self.game_state.dungeon_secret.clear_pending_kind();

        let screen = u16::from(self.game_state.world.location.overworld_screen_index()) as usize;
        if screen >= 0x80 {
            self.adjust_secret_for_powder();

            return (0, false);
        }

        let secret_offsets = self
            .asset_raw(157)
            .expect("overworld_reveal_secret missing kOverworldSecrets_Offs asset")
            .to_vec();
        let secrets = self
            .asset_raw(158)
            .expect("overworld_reveal_secret missing kOverworldSecrets asset")
            .to_vec();
        let ptr = u16::from(secret_offsets[screen * 2])
            | (u16::from(secret_offsets[screen * 2 + 1]) << 8);
        let mut ptr = ptr as usize;
        loop {
            let x = u16::from(secrets[ptr]) | (u16::from(secrets[ptr + 1]) << 8);
            if x == 0xffff {
                self.adjust_secret_for_powder();

                return (0, false);
            }

            if x & 0x7fff == pos {
                break;
            }

            ptr += 3;
        }

        let data = secrets[ptr + 2];

        if data != 0 && data < 0x80 {
            self.game_state.dungeon_secret.or_pending_kind(data);
        }

        if data < 0x80 {
            self.adjust_secret_for_powder();

            return (0, true);
        }

        self.game_state.dungeon_secret.set_pending_kind(0xff);
        if data == 0x84 {  }
        else {
            if self.game_state.world.overworld.event_info.event_info(screen) & 2 != 0 {  }
            else {
                if screen != 0x5b {  }
                else {
                    if self.game_state.sprites.follower_runtime.indicator() != 13 {  }
                }
            }
        }
        if data != 0x84
            && self
                .game_state
                .world
                .overworld
                .event_info
                .event_info(screen)
                & 2
                == 0
        {
            if screen == 0x5b && self.game_state.sprites.follower_runtime.indicator() != 13 {
                self.adjust_secret_for_powder();

                return (0, false);
            }

            self.signals_mut().set_sound_effect_2(0x1b);
        } else if data == 0x82 && self.game_state.enhanced_features.has(4096) {
            self.signals_mut().set_sound_effect_2(0x1b);
        }

        self.adjust_secret_for_powder();

        (OVERWORLD_SECRET_TILE_BY_TYPE[((data & 0x0f) >> 1) as usize], false)
    }

    pub(super) fn adjust_secret_for_powder(&mut self) {
        if self.game_state.player.follower_link.item_in_hand_has(0x40) {
            self.game_state.dungeon_secret.set_powder_pending_kind();
        }

    }

    pub(in crate::zelda_rtl) fn handle_peg_puzzles(&mut self, pos: u16) {
        if self.game_state.world.location.overworld_screen_index() == 7 {
            if self.game_state.world.overworld.event_info.event_info(7) & 0x20 != 0 {
                return;
            }
            let word = self
                .game_state
                .world
                .transient
                .overworld_peg_puzzle_progress();
            let idx = (word >> 1) as usize;
            if word != 0xffff && LW_TURTLE_ROCK_PEG_POSITIONS[idx] == pos {
                self.signals_mut().set_sound_effect_1_word(0x2d00);
                let next = word.wrapping_add(2);
                self.set_overworld_peg_puzzle_progress(next);
                if next == 6 {
                    self.signals_mut().set_sound_effect_1_word(0x1b00);
                    self.overworld_mut().event_info.set_event_bits(7, 0x20);
                    self.frame_mut().set_submodule(47);
                }
            } else {
                self.signals_mut().set_sound_effect_1_word(0x003c);
                self.set_overworld_peg_puzzle_progress(0xffff);
            }
        } else if self.game_state.world.location.overworld_screen_index() == 98 {
            let next = self
                .game_state
                .world
                .transient
                .overworld_peg_puzzle_progress()
                .wrapping_add(1);
            self.set_overworld_peg_puzzle_progress(next);
            if next == 22 {
                self.overworld_mut().event_info.set_event_bits(0x62, 0x20);
                self.signals_mut().set_sound_effect_2(27);
                self.game_state.dungeon.doors.set_door_open_counter(0x50);
                self.game_state.dungeon.object_tracking
                    .set_big_rock_starting_address(0x0d20);
                self.overworld_do_map_update32x32_b();
            }
        }
    }

    /// ROM: `GanonTowerEntrance_Func1`
    pub(in crate::zelda_rtl) fn ganon_tower_entrance_func1(&mut self) {
        if self.game_state.frame.subsubmodule == 0 {
            self.signals_mut().set_sound_effect_1(0x2e);
            self.palette_anim_get_master_sword2();
        } else {
            self.palette_filter_blinding_white();
            if self
                .game_state
                .display
                .palette_filter
                .darkening_or_lightening_screen()
                == 0xff
            {
                self.set_countdown(0xff);
                self.frame_mut().increment_subsubmodule();
            } else {
                self.display_update().palette_anim_get_master_sword3();
            }
        }
    }

    /// ROM: `Overworld_DwDeathMountainPaletteAnimation`
    pub(in crate::zelda_rtl) fn overworld_dw_death_mountain_palette_animation(&mut self) {
        if self.special_entrance_trigger() != 0 {
            return;
        }
        let sc = self.game_state.world.location.overworld_screen_index();

        if !matches!(sc, 0x43 | 0x45 | 0x47) {
            return;
        }

        let fc = self.game_state.frame.frame_counter;

        
        
        if matches!(fc, 5 | 44 | 90) {
            for i in 1..8 {
                for base in [0x30, 0x38, 0x48, 0x70, 0x78] {
                    self.display_update().copy_color(
                        (zelda3_palette::Bank::Aux, base + i),
                        (zelda3_palette::Bank::Main, base + i),
                    );
                }
            }

        } else if matches!(fc, 3 | 36 | 88) {
            if fc == 36 {
                self.signals_mut().set_sound_effect_1(54);
            }

            for i in 1..8 {
                // The indexed effective address crosses the page for Y=8..12.

                self.set_main_color_asset(0x30 + i, DARK_WORLD_PALETTE_ANIMATION_PHASE1[i - 1]);
                self.set_main_color_asset(0x38 + i, DARK_WORLD_PALETTE_ANIMATION_PHASE1[i - 1 + 7]);
                self.set_main_color_asset(
                    0x48 + i,
                    DARK_WORLD_PALETTE_ANIMATION_PHASE1[i - 1 + 14],
                );
                self.set_main_color_asset(
                    0x70 + i,
                    DARK_WORLD_PALETTE_ANIMATION_PHASE1[i - 1 + 21],
                );
                self.set_main_color_asset(
                    0x78 + i,
                    DARK_WORLD_PALETTE_ANIMATION_PHASE1[i - 1 + 28],
                );
            }
        }

        self.signals_mut().increment_cgram_update_flag();
        let mut yy = 32usize;
        if sc == 0x43 || sc == 0x45 {
            if self.game_state.world.overworld.event_info.event_info(0x43) & 0x20 != 0 {
                return;
            }

            yy = ((self.game_state.frame.frame_counter & 0x0c) as usize) * 2;
        }
        for i in 0..8 {
            self.set_main_color_asset(0x68 + i, DARK_WORLD_PALETTE_ANIMATION_PHASE2[yy + i]);
        }

    }

    /// ROM: `Module09_FadeBackInFromMosaic`
    pub(in crate::zelda_rtl) fn module09_fade_back_in_from_mosaic(&mut self) {
        // Module09 table words $02:A439/$A45F select $B0D2. The local
        // dispatcher pulls its return; price the caller prefix before palettes.

        // $C2F6 is a real child of this caller; the same native stores are
        // inline in Overworld_ResetMosaicDown, so give that child its scope.
        {
        }
        self.display_update().overworld_reset_mosaic_down();

        {
        }

        match self.game_state.frame.subsubmodule {
            0 => {
                let sc = self.game_state.world.location.overworld_screen_index() as usize;
                let bg = self.get_overworld_bg_palette(sc as u8);
                let spr = self
                    .game_state
                    .world
                    .overworld_config_table()
                    .sprite_palette(sc);
                self.overworld_load_palettes(bg, spr);

                self.overworld_mosaic_transition_load_sprite_graphics_and_set_mosaic();
            }
            1 => {
                self.graphics_incremental_vram_upload();

                self.apply_palette_filter_bounce();

            }
            _ => {
                self.signals_mut().save_current_music_as_last();
                let _screen = self.game_state.world.location.overworld_screen_index();

                if self.game_state.world.location.overworld_screen_index() != 0x80
                    && self.game_state.world.location.overworld_screen_index() != 0x2a
                {
                    let m = self
                        .game_state
                        .world
                        .overworld_config_table()
                        .music(self.game_state.world.location.overworld_screen_index() as usize);

                    self.signals_mut().set_ambient_sound_effect(if m >> 4 != 0 {
                        m >> 4
                    } else {
                        5
                    });
                    if !self.zelda_is_playing_music_track(m & 0x0f) {
                        self.signals_mut().set_music_control(m & 0x0f);
                    }
                }

                self.frame_mut().set_submodule(8);
                self.frame_mut().set_subsubmodule(0);
                if self.game_state.frame.main_module == 11 {
                    self.frame_mut().enter_module(9, 31);
                    self.overworld_mut().transition.set_countdown(12);
                }

            }
        }
    }

    /// ROM: `Overworld_Func1C`
    pub(in crate::zelda_rtl) fn overworld_func1c(&mut self) {
        {
        }
        self.display_update().overworld_reset_mosaic_down();

        {
        }
        // JumpTableLocal's pulled-return tail belongs to this dispatch owner.

        match self.game_state.frame.subsubmodule {
            0 => self.overworld_mosaic_transition_load_sprite_graphics_and_set_mosaic(),
            1 => {
                self.graphics_incremental_vram_upload();

                self.apply_palette_filter_bounce();

            }
            _ => {
                if self.game_state.world.location.overworld_screen_index() < 0x80 {
                    let music_control =
                        if self.game_state.world.location.overworld_screen_index() & 0x3f != 0 {
                            2
                        } else {
                            5
                        };
                    self.signals_mut().set_music_control(music_control);
                }

                self.frame_mut().set_submodule(8);
                self.frame_mut().set_subsubmodule(0);
            }
        }
    }

    /// ROM: `Overworld_StartMosaicTransition`
    pub(in crate::zelda_rtl) fn overworld_start_mosaic_transition(&mut self) {
        // Module09/$0D table word $02:A427 selects $AE5E. The local jump
        // helper pulls its return; only its first STY/PLY is a child frame.

        self.display_update().conditional_mosaic_control();

        {
        }

        match self.game_state.frame.subsubmodule {
            0 => {
                if self.game_state.world.location.overworld_screen_index() != 0x80 {
                    let music = self
                        .game_state
                        .world
                        .overworld_config_table()
                        .music(self.game_state.world.location.overworld_screen_index() as usize);
                    if !self.zelda_is_playing_music_track(music & 0x0f) {
                        self.signals_mut().set_music_control(0xf1);
                    }
                }

                // The tail's initial STZ is outside the already priced 8CAC body.

                self.reset_transition_props_and_advance_reset_interface();
            }
            1 => {
                self.apply_palette_filter_bounce();

            }
            _ => {
                self.set_screen_brightness(0x80);
                self.frame_mut().set_subsubmodule(0);
                if u16::from(self.game_state.world.location.overworld_screen_index()) & 0x3f == 0 {
                    self.decode_animated_sprite_tile_variable(0x1e);
                }
                self.complete_overworld_start_mosaic_after_animated_sprite_tile();
            }
        }
    }

    pub(in crate::zelda_rtl) fn complete_overworld_start_mosaic_after_animated_sprite_tile(&mut self) {
        if self.game_state.world.region.overworld_area_index() != 0
            && self.game_state.frame.main_module != 11
        {
            self.set_main_screen_layers(0x16);
            self.display_update().set_sub_screen_layers(1);
            self.set_color_window_selection(0x82);
            self.set_color_math_control(0x20);
            self.frame_mut().increment_submodule();
            return;
        }

        if self.game_state.frame.submodule == 36 {
            self.load_overworld_from_special_overworld();
            if u16::from(self.game_state.world.location.overworld_screen_index()) & 0x3f == 0 {
                self.decode_animated_sprite_tile_variable(0x1e);
            }
        }

        self.frame_mut().increment_submodule();
    }

    /// ROM: `OverworldMosaicTransition_LoadSpriteGraphicsAndSetMosaic`
    pub(in crate::zelda_rtl) fn overworld_mosaic_transition_load_sprite_graphics_and_set_mosaic(&mut self) {
        self.load_new_sprite_gfx_set();
        self.set_screen_brightness(0x0f);
        self.set_hdma_enable_mask(0x80);
        let countdown = self.game_state.display.mosaic_target_level.wrapping_sub(1);
        self.set_countdown(countdown);
        self.clear_mosaic_target_level();
        self.set_darkening_or_lightening_screen(2);
        self.frame_mut().increment_subsubmodule();
    }

    /// ROM: `Overworld_SetSongList`
    pub(in crate::zelda_rtl) fn overworld_set_song_list(&mut self) {
        let mut r0 = 2;
        let mut y = 0xc0usize;
        if self.game_state.inventory.save_progress.progress_indicator() < 3 {
            y = 0x80;
            if self.game_state.inventory.items.sword_type() < 2 {
                r0 = 5;
                y = 0x40;
                if self.game_state.inventory.save_progress.progress_indicator() < 2 {
                    y = 0;
                }
            }
        }
        let music_sets = self
            .asset_raw(111)
            .expect("Overworld_SetSongList missing kOwMusicSets asset")
            .to_vec();
        self.overworld_mut().config_table.copy_music_primary(&music_sets[y..y + 64]);
        let music_sets2 = self
            .asset_raw(112)
            .expect("Overworld_SetSongList missing kOwMusicSets2 asset")
            .to_vec();
        self.overworld_mut().config_table.copy_music_secondary(&music_sets2);
        self.overworld_mut().config_table.set_music(128, r0);
    }

    /// ROM: `Overworld_Func2F`
    pub(in crate::zelda_rtl) fn overworld_func2f(&mut self) {
        self.dungeon_room_tilemaps_mut()
            .set_bg2_tile_by_byte_pos(0x0720_u16, 0x0212);
        self.memorized_tiles_update()
            .overworld_memorize_map16_change(0x0720, 0x0212);
        self.overworld_draw_map16(0x0720, 0x0212);
        self.request_background_stripes(BackgroundStripes::UploadBuffer);
        self.frame_mut().set_submodule(0);
    }

    /// ROM: `Overworld_CheckSpecialSwitchArea`
    pub(in crate::zelda_rtl) fn overworld_check_special_switch_area(&mut self) {
        let map8 = self.overworld_get_map16_of_link_mult8();
        let a = map8[0] & 0x01ff;
        for i in (0..4).rev() {
            if SPECIAL_SWITCH_AREA_TILE_IDS[i] != a {
                continue;
            }
            if SPECIAL_SWITCH_AREA_SCREENS[i]
                == u16::from(self.game_state.world.location.overworld_screen_index())
            {
                self.set_dungeon_room(SPECIAL_SWITCH_AREA_EXITS[i]);
                let direction = SPECIAL_SWITCH_AREA_DIRECTIONS[i];
                self.overworld_mut().transition.set_edge_direction_bits(direction);
                self.overworld_mut().transition.set_direction_bits(direction);
                self.follower_link_state_mut().set_direction(direction);
                let trans = ScrollDirection::from_bits(direction)
                    .expect("special switch exit must be cardinal") as u16;
                self.overworld_mut().transition.set_screen_transition_word(trans);
                self.overworld_mut().transition.set_direction_enum(trans as u8);
                self.frame_mut().set_submodule(23);
                self.frame_mut().set_main_module(11);
                break;
            }
        }
    }

    pub(in crate::zelda_rtl) fn scroll_and_check_for_sow_exit(&mut self) {
        if self.overworld().transition.has_direction_bits() {
            self.overworld_handle_map_scroll();
        }

        self.overworld_check_special_overworld_exit();

    }

    pub(super) fn overworld_check_special_overworld_exit(&mut self) {
        let map8 = self.overworld_get_map16_of_link_mult8();

        let a = map8[0] & 0x01ff;
        for i in (0..3).rev() {
            if SPECIAL_SWITCH_AREA_B_TILE_IDS[i] != a {  continue; }

            if SPECIAL_SWITCH_AREA_B_SCREENS[i] == u16::from(self.game_state.world.location.overworld_screen_index()) {
                let direction = SPECIAL_SWITCH_AREA_B_DIRECTIONS[i];
                self.follower_link_state_mut().set_direction(direction);
                let trans = ScrollDirection::from_bits(direction)
                    .expect("special switch exit must be cardinal") as u16;
                self.overworld_mut().transition.set_screen_transition_word(trans);
                self.overworld_mut().transition.set_direction_enum(trans as u8);
                self.frame_mut().set_submodule(36);
                self.frame_mut().set_subsubmodule(0);
                self.set_dungeon_room_index(0);
                return;
            }

        }

    }

    /// ROM: `Overworld_GetMap16OfLink_Mult8`
    pub(in crate::zelda_rtl) fn overworld_get_map16_of_link_mult8(&self) -> [u16; 4] {
        // $0E:DE9A..DECD enters M16/X16 from both callers. The
        // asset lookup below represents the caller's map8-table reads.

        let xc = self.game_state.player.follower_link.x().wrapping_add(8) >> 3;
        let yc = self.game_state.player.follower_link.y().wrapping_add(12);
        let pos = self.game_state.world.overworld_bg2_byte_pos(xc, yc);
        let map16 = self
            .game_state
            .dungeon
            .room_tilemaps
            .bg2_tile_by_byte_pos(pos);
        self.map8_quarters(map16)
    }

    pub(in crate::zelda_rtl) fn overworld_get_link_map16_coords(&self, xy: &mut Point16U) -> u16 {
        let (pos, x, y) = self.overworld_get_link_map16_coords_result();
        xy.x = x;
        xy.y = y;
        pos
    }

    pub(in crate::zelda_rtl) fn overworld_lifting_small_obj(
        &mut self,
        a: u16,
        pos: u16,
        y: u16,
        pt: Point16U,
    ) -> u8 {
        self.overworld_lifting_small_obj_impl(a, pos, y, pt.x, pt.y)
    }

    pub(in crate::zelda_rtl) fn smash_rock_pile_from_lift(
        &mut self,
        a: u16,
        pos: u16,
        y: u16,
        pt: Point16U,
    ) -> u8 {
        self.smash_rock_pile_from_lift_impl(a, pos, y as usize, pt.x, pt.y)
    }

    pub(in crate::zelda_rtl) fn sprite_load_graphics_properties_light_world_only(&mut self) {
        let i = if self.game_state.inventory.save_progress.progress_indicator() < 2 {
            0
        } else if self.game_state.inventory.save_progress.progress_indicator() != 3 {
            1
        } else {
            2
        };
        let gfx = self
            .asset_raw(161)
            .expect(
                "Sprite_LoadGraphicsProperties_light_world_only missing kOverworldSpriteGfx asset",
            )
            .to_vec();
        let palettes = self
            .asset_raw(162)
            .expect(
                "Sprite_LoadGraphicsProperties_light_world_only missing kOverworldSpritePalettes asset",
            )
            .to_vec();
        self.game_state
            .world
            .copy_overworld_sprite_graphics_range(0, &gfx, i * 64, 64);
        self.game_state
            .world
            .copy_overworld_sprite_palette_range(0, &palettes, i * 64, 64);
    }

    pub(in crate::zelda_rtl) fn sprite_load_graphics_properties(&mut self) {
        let gfx = self
            .asset_raw(161)
            .expect("Sprite_LoadGraphicsProperties missing kOverworldSpriteGfx asset")
            .to_vec();
        let palettes = self
            .asset_raw(162)
            .expect("Sprite_LoadGraphicsProperties missing kOverworldSpritePalettes asset")
            .to_vec();
        self.game_state
            .world
            .copy_overworld_sprite_graphics_range(64, &gfx, 0xc0, 64);
        self.game_state
            .world
            .copy_overworld_sprite_palette_range(64, &palettes, 0xc0, 64);
        self.sprite_load_graphics_properties_light_world_only();
    }
    pub(in crate::zelda_rtl) fn decompress_enemy_damage_subclasses(&mut self) {
        let data = self
            .asset_raw(56)
            .expect("decompress_enemy_damage_subclasses missing kEnemyDamageData asset")
            .to_vec();
        self.copy_overworld_map16_decode_source_from(&data);
        let packed_damage =
            self.graphics_primary_decompression_buffer(PACKED_ENEMY_DAMAGE_SOURCE_BYTES);
        self.game_state
            .sprites
            .enemy_damage_subclasses
            .load_from_packed_nibbles(&packed_damage);
    }

    pub(in crate::zelda_rtl) fn overworld_alter_weathervane(&mut self) {
        self.game_state.dungeon.doors.set_door_open_counter(0x68);
        self.game_state.dungeon.object_tracking
            .set_big_rock_starting_address(0x0c3e);
        self.overworld_do_map_update32x32_b();
        self.overworld_draw_map16_persist(0x0c42, 0x0e21);
        self.overworld_draw_map16_persist(0x0cc2, 0x0e25);

        self.overworld_mut().event_info.set_event_bits(0x18, 0x20);
        self.request_background_stripes(BackgroundStripes::UploadBuffer);
    }

    /// ROM: `Overworld_DoMapUpdate32x32_B`
    pub(in crate::zelda_rtl) fn overworld_do_map_update32x32_b(&mut self) {
        self.overworld_do_map_update32x32();
        self.game_state.dungeon.doors.clear_door_open_counter_low();
    }

    /// `OpenGargoylesDomain` (overworld.c): the Thieves' Town grate opens the entrance.
    pub(in crate::zelda_rtl) fn open_gargoyles_domain(&mut self) {
        self.overworld_draw_map16_persist(0x0d3e, 0x0e1b);
        self.overworld_draw_map16_persist(0x0d40, 0x0e1c);
        self.overworld_draw_map16_persist(0x0dbe, 0x0e1d);
        self.overworld_draw_map16_persist(0x0dc0, 0x0e1e);
        self.overworld_draw_map16_persist(0x0e3e, 0x0e1f);
        self.overworld_draw_map16_persist(0x0e40, 0x0e20);
        self.overworld_mut().event_info.set_event_bits(0x58, 0x20);
        self.signals_mut().set_sound_effect_2(0x1b);
        self.request_background_stripes(BackgroundStripes::UploadBuffer);
    }

    /// `CreatePyramidHole` (overworld.c): the bat crash opens the pyramid's top.
    pub(in crate::zelda_rtl) fn create_pyramid_hole(&mut self) {
        self.overworld_draw_map16_persist(0x03bc, 0x0e3f);
        self.overworld_draw_map16_persist(0x03be, 0x0e40);
        self.overworld_draw_map16_persist(0x03c0, 0x0e41);
        self.overworld_draw_map16_persist(0x043c, 0x0e42);
        self.overworld_draw_map16_persist(0x043e, 0x0e43);
        self.overworld_draw_map16_persist(0x0440, 0x0e44);
        self.overworld_draw_map16_persist(0x04bc, 0x0e45);
        self.overworld_draw_map16_persist(0x04be, 0x0e46);
        self.overworld_draw_map16_persist(0x04c0, 0x0e47);
        self.signals_mut().set_ambient_sound_effect_word(0x3515);
        self.overworld_mut().event_info.set_event_bits(0x5b, 0x20);
        self.signals_mut().set_sound_effect_2(3);
        self.request_background_stripes(BackgroundStripes::UploadBuffer);
    }

    /// ROM: `Overworld_DoMapUpdate32x32_conditional`
    pub(in crate::zelda_rtl) fn overworld_do_map_update32x32_conditional(&mut self) {
        if self.game_state.dungeon.doors.door_open_counter_low() & 7 != 0 {
            self.game_state.dungeon.doors.increment_door_open_counter_low();
        } else {
            self.overworld_do_map_update32x32();
        }
    }

    /// ROM: `Module09_09_OpenBigDoorFromExiting`
    pub(in crate::zelda_rtl) fn module09_09_open_big_door_from_exiting(&mut self) {
        if self.game_state.dungeon.doors.door_animation_step() != 3 {
            self.overworld_do_map_update32x32_conditional();
            return;
        }
        self.overworld_mut().transition.set_countdown(36);
        self.overworld_mut().transition.clear_direction_bits();
        self.frame_mut().increment_submodule();
    }

    /// ROM: `Module09_0C_OpenBigDoor`
    pub(in crate::zelda_rtl) fn module09_0c_open_big_door(&mut self) {
        if self.game_state.dungeon.doors.door_animation_step() != 3 {
            self.overworld_do_map_update32x32_conditional();
            return;
        }
        self.frame_mut().set_submodule(0);
        self.frame_mut().set_subsubmodule(0);
        self.overworld_mut().transition.clear_direction_bits();
    }

    /// ROM: `Module09_0A_WalkFromExiting_FacingDown`
    pub(in crate::zelda_rtl) fn module09_0a_walk_from_exiting_facing_down(&mut self) {
        self.follower_link_state_mut().set_last_direction(4);
        self.link_handle_moving_animation_full_long_entry();
        let link_y = self.game_state.player.follower_link.y().wrapping_add(1);
        self.follower_link_state_mut().set_y(link_y);
        if self.overworld_mut().transition.decrement_countdown() != 0 {
            return;
        }
        self.frame_mut().set_submodule(0);
        let link_y = self.game_state.player.follower_link.y().wrapping_add(3);
        self.follower_link_state_mut().set_y(link_y);
        self.follower_link_state_mut().set_y_velocity(3);
        self.overworld_operate_camera_scroll();
        if self.overworld().transition.has_direction_bits() {
            self.overworld_handle_map_scroll();
        }
    }

    /// ROM: `Module09_0B_WalkFromExiting_FacingUp`
    pub(in crate::zelda_rtl) fn module09_0b_walk_from_exiting_facing_up(&mut self) {
        self.link_handle_moving_animation_full_long_entry();
        let link_y = self.game_state.player.follower_link.y().wrapping_sub(1);
        self.follower_link_state_mut().set_y(link_y);
        if self.overworld_mut().transition.decrement_countdown() == 0 {
            self.frame_mut().set_submodule(0);
        }
    }

    pub(super) fn overworld_do_map_update32x32(&mut self) {
        // Includes the four JSLs, excludes DrawMap16 and its VRAM-address child.

        let i = self.game_state.memorized_tiles.count() as usize;
        let j = (self.game_state.dungeon.doors.door_open_counter() >> 1) as usize;
        let base = self
            .game_state
            .dungeon
            .object_tracking
            .big_rock_starting_address();
        let entries = [
            (base, OVERWORLD_DOOR_ANIM_TILES[j]),
            (base.wrapping_add(2), OVERWORLD_DOOR_ANIM_TILES[j + 1]),
            (base.wrapping_add(0x80), OVERWORLD_DOOR_ANIM_TILES[j + 2]),
            (base.wrapping_add(0x82), OVERWORLD_DOOR_ANIM_TILES[j + 3]),
        ];
        for (n, (pos, tile)) in entries.into_iter().enumerate() {
            self.memorized_tile_mut().set_entry_addr(i + n * 2, pos);
            self.memorized_tile_mut().set_entry_value(i + n * 2, tile);
            self.dungeon_room_tilemaps_mut().set_bg2_tile_by_byte_pos(pos, tile);
            self.overworld_draw_map16_anywhere(pos, tile);
        }

        let upload = self.game_state.display.vram_upload_cursor_usize();
        self.display_update()
            .write_vram_upload_buffer_word(upload, 0xffff);
        self.memorized_tile_mut().set_count((i + 8) as u16);
        let step = self
            .game_state
            .dungeon
            .doors
            .door_animation_step()
            .wrapping_add(if self.game_state.dungeon.doors.door_open_counter() == 32 {
                2
            } else {
                1
            });
        self.game_state.dungeon.doors.set_door_animation_step(step);

        self.request_background_stripes(BackgroundStripes::UploadBuffer);
        self.game_state.dungeon.doors.increment_door_open_counter_low();
    }

    pub(in crate::zelda_rtl) fn overworld_draw_map16_persist(&mut self, pos: u16, value: u16) {
        self.dungeon_room_tilemaps_mut()
            .set_bg2_tile_by_byte_pos(pos, value);
        self.overworld_draw_map16(pos, value);
    }

    pub(in crate::zelda_rtl) fn overworld_draw_map16(&mut self, pos: u16, value: u16) {
        // LDY #0 falls through into the shared M16/X16 body.

        self.overworld_draw_map16_anywhere(pos, value);
    }

    pub(super) fn overworld_draw_map16_anywhere(&mut self, pos: u16, value: u16) {
        let vram_pos = self.overworld_find_map16_vram_address(pos);

        let dst = self.game_state.display.current_vram_upload_data_address();
        let src = value as usize * 4;
        let map8 = self
            .asset_raw(70)
            .expect("Overworld_DrawMap16 missing kMap16ToMap8 asset");
        let tile0 = u16::from(map8[src * 2]) | (u16::from(map8[src * 2 + 1]) << 8);
        let tile1 = u16::from(map8[(src + 1) * 2]) | (u16::from(map8[(src + 1) * 2 + 1]) << 8);
        let tile2 = u16::from(map8[(src + 2) * 2]) | (u16::from(map8[(src + 2) * 2 + 1]) << 8);
        let tile3 = u16::from(map8[(src + 3) * 2]) | (u16::from(map8[(src + 3) * 2 + 1]) << 8);
        self.display_update().write_vram_upload_map16_update_packet(
            dst,
            vram_pos,
            [tile0, tile1, tile2, tile3],
        );
        self.advance_vram_upload_cursor_by(16);
    }

    pub(super) fn overworld_find_map16_vram_address(&self, addr: u16) -> u16 {
        (if addr & 0x3f >= 0x20 { 0x0400 } else { 0 })
            + (if addr & 0x0fff >= 0x0800 { 0x0800 } else { 0 })
            + (addr & 0x001f)
            + ((addr & 0x0780) >> 1)
    }

    pub(in crate::zelda_rtl) fn overworld_bomb_tiles32x32(&mut self, mut x: u16, mut y: u16) {
        x = x.wrapping_sub(23) & !7;
        y = y.wrapping_sub(20) & !7;

        for _ in (1..=3).rev() {
            let mut xt = x;
            for _ in (1..=3).rev() {
                self.overworld_bomb_tile(xt, y);
                xt = xt.wrapping_add(16);
            }
            y = y.wrapping_add(16);
        }
        self.set_overworld_bomb_tile_sweep_x(x);
        self.set_overworld_bomb_tile_sweep_y_end(y);
    }

    pub(super) fn overworld_bomb_tile(&mut self, x: u16, y: u16) {
        let pos = self.game_state.world.overworld_bg2_byte_pos(x >> 3, y);

        if self.game_state.sprites.follower_runtime.indicator() != 13 {
            let a = self
                .game_state
                .dungeon
                .room_tilemaps
                .bg2_tile_by_byte_pos(pos);
            let (k, j) = if a == 0x0036 {
                (2, 0x0dc7)
            } else if a == 0x072a {
                (4, 0x0dc8)
            } else if a == 0x037e {
                (3, 0x0dc5)
            } else {
                self.overworld_bomb_tile_label_a(pos);
                return;
            };
            let mut a = self.overworld_reveal_secret(pos);
            if a == 0 {
                a = j;
            }
            self.dungeon_room_tilemaps_mut()
                .set_bg2_tile_by_byte_pos(pos, a);
            self.memorized_tiles_update()
                .overworld_memorize_map16_change_for_smash(pos, a);
            self.overworld_draw_map16(pos, a);
            self.sprite_spawn_immediately_smashed_terrain(k, x & !7, y & !7);
            self.request_background_stripes(BackgroundStripes::UploadBuffer);
            return;
        }

        self.overworld_bomb_tile_label_a(pos);
    }

    pub(super) fn overworld_bomb_tile_label_a(&mut self, pos: u16) {
        let a = self.overworld_reveal_secret(pos);
        if a == 0x0db4 {
            self.dungeon_room_tilemaps_mut()
                .set_bg2_tile_by_byte_pos(pos, a);
            self.memorized_tiles_update()
                .overworld_memorize_map16_change_for_smash(pos, a);
            self.overworld_draw_map16(pos, a);

            self.dungeon_room_tilemaps_mut()
                .set_bg2_tile_by_byte_pos(pos.wrapping_add(2), 0x0db5);
            self.memorized_tiles_update()
                .overworld_memorize_map16_change_for_smash(pos, 0x0db5);
            self.overworld_draw_map16(pos.wrapping_add(2), 0x0db5);
            self.request_background_stripes(BackgroundStripes::UploadBuffer);
            let screen = self.game_state.world.location.overworld_screen_index() as usize;
            self.overworld_mut().event_info.set_event_bits(screen, 2);
        }
    }

    /// ROM: `Overworld_HandleOverlaysAndBombDoors`
    pub(in crate::zelda_rtl) fn overworld_handle_overlays_and_bomb_doors(&mut self) {
        let screen = u16::from(self.game_state.world.location.overworld_screen_index()) as usize;
        if screen == 0x33 {
            self.dungeon_room_tilemaps_mut().set_bg2_tile(340, 0x020f);
        } else if screen == 0x2f {
            self.dungeon_room_tilemaps_mut().set_bg2_tile(1497, 0x020f);
        }

        let screen_byte = self.game_state.world.location.overworld_screen_index() as usize;
        if screen_byte < 0x80
            && self
                .game_state
                .world
                .overworld
                .event_info
                .event_info(screen_byte)
                & 0x20
                != 0
        {
            self.overworld_load_event_overlay();
        }
        if self
            .game_state
            .world
            .overworld
            .event_info
            .event_info(screen_byte)
            & 2
            != 0
        {
            let pos = (SECONDARY_OVERLAY_BY_OVERWORLD_SCREEN[screen] >> 1) as usize;
            self.dungeon_room_tilemaps_mut().set_bg2_tile(pos, 0x0db4);
            self.dungeon_room_tilemaps_mut()
                .set_bg2_tile(pos + 1, 0x0db5);
        }
    }

    /// ROM: `Overworld_LoadEventOverlay`
    pub(in crate::zelda_rtl) fn overworld_load_event_overlay(&mut self) {
        match u16::from(self.game_state.world.location.overworld_screen_index()) {
            0..=2 => {
                for x in 11..=14 {
                    self.dungeon_update().write_bg2_xy(x, 16, 0x0e32);
                }
                self.dungeon_update().write_bg2_xy(11, 17, 0x0e32);
                self.dungeon_update().write_bg2_xy(14, 17, 0x0e32);
                self.dungeon_update().write_bg2_xy(12, 17, 0x0e33);
                self.dungeon_update().write_bg2_xy(13, 17, 0x0e34);
                self.dungeon_update().write_event_overlay_pairs(&[
                    (11, 18, 0x0e35),
                    (12, 18, 0x0e36),
                    (13, 18, 0x0e37),
                    (14, 18, 0x0e38),
                    (11, 19, 0x0e39),
                    (12, 19, 0x0e3a),
                    (13, 19, 0x0e3b),
                    (14, 19, 0x0e3c),
                    (12, 20, 0x0e3d),
                    (13, 20, 0x0e3e),
                ]);
            }
            3..=7 => self.dungeon_update().write_bg2_xy(16, 14, 0x0212),
            8..=19 => self.dungeon_update().write_event_overlay_2x2(3, 10),
            20 => self.dungeon_update().write_event_overlay_pairs(&[
                (25, 10, 0x0dd1),
                (26, 10, 0x0dd2),
                (25, 11, 0x0dd7),
                (26, 11, 0x0dd8),
                (25, 12, 0x0dd9),
                (26, 12, 0x0dda),
            ]),
            21..=25 | 32 | 33 => self.dungeon_update().write_event_overlay_pairs(&[
                (31, 24, 0x0e21),
                (33, 24, 0x0e21),
                (32, 24, 0x0e22),
                (31, 25, 0x0e23),
                (32, 25, 0x0e24),
                (33, 25, 0x0e25),
            ]),
            26..=28 | 35 | 36 => self.dungeon_update().write_event_overlay_pairs(&[
                (30, 39, 0x0dc1),
                (31, 39, 0x0dc2),
                (30, 40, 0x0dbe),
                (31, 40, 0x0dbf),
                (32, 39, 0x0dc2),
                (33, 39, 0x0dc3),
                (32, 40, 0x0dbf),
                (33, 40, 0x0dc0),
            ]),
            29..=31 | 34 | 37..=43 | 107 => self.dungeon_update().write_event_overlay_2x2(24, 6),
            44..=49 | 56 | 57 => self.dungeon_update().write_event_overlay_2x2(44, 6),
            50..=55 | 119 => self.dungeon_update().write_event_overlay_2x2(6, 8),
            58 => self.dungeon_update().write_event_overlay_2x2(15, 20),
            59 | 123 => self.dungeon_update().write_event_overlay_pairs(&[
                (22, 7, 0x0ddf),
                (18, 8, 0x0ddf),
                (16, 9, 0x0ddf),
                (15, 10, 0x0ddf),
                (14, 12, 0x0ddf),
                (26, 14, 0x0ddf),
                (23, 7, 0x0de0),
                (17, 9, 0x0de0),
                (24, 7, 0x0de1),
                (28, 8, 0x0de1),
                (29, 9, 0x0de1),
                (21, 11, 0x0de1),
                (29, 14, 0x0de1),
                (19, 8, 0x0de2),
                (20, 8, 0x0de2),
                (21, 8, 0x0de2),
                (25, 8, 0x0de2),
                (26, 8, 0x0de2),
                (27, 8, 0x0de2),
                (22, 8, 0x0de3),
                (18, 9, 0x0de3),
                (16, 10, 0x0de3),
                (15, 12, 0x0de3),
                (23, 8, 0x0de4),
                (19, 9, 0x0de4),
                (20, 9, 0x0de4),
                (24, 9, 0x0de4),
                (27, 9, 0x0de4),
                (17, 10, 0x0de4),
                (18, 10, 0x0de4),
                (19, 10, 0x0de4),
                (28, 10, 0x0de4),
                (16, 11, 0x0de4),
                (17, 11, 0x0de4),
                (18, 11, 0x0de4),
                (19, 11, 0x0de4),
                (16, 12, 0x0de4),
                (17, 12, 0x0de4),
                (15, 13, 0x0de4),
                (16, 13, 0x0de4),
                (15, 14, 0x0de4),
                (16, 14, 0x0de4),
                (19, 16, 0x0de4),
                (19, 17, 0x0de4),
                (20, 17, 0x0de4),
                (19, 18, 0x0de4),
                (24, 8, 0x0de5),
                (28, 9, 0x0de5),
                (20, 11, 0x0de5),
                (21, 12, 0x0de5),
                (21, 9, 0x0de6),
                (25, 9, 0x0de6),
                (20, 10, 0x0de6),
                (28, 11, 0x0de6),
                (21, 17, 0x0de6),
                (20, 18, 0x0de6),
                (22, 9, 0x0de7),
                (24, 10, 0x0de7),
                (15, 15, 0x0de7),
                (16, 15, 0x0de7),
                (19, 19, 0x0de7),
                (28, 19, 0x0de7),
                (23, 9, 0x0de8),
                (26, 9, 0x0de8),
                (27, 10, 0x0de8),
                (17, 15, 0x0de8),
                (18, 16, 0x0de8),
                (23, 10, 0x0de9),
                (26, 10, 0x0de9),
                (14, 15, 0x0de9),
                (17, 16, 0x0de9),
                (26, 18, 0x0de9),
                (27, 19, 0x0de9),
                (29, 10, 0x0dea),
                (28, 12, 0x0dea),
                (28, 13, 0x0dea),
                (29, 18, 0x0dea),
                (15, 11, 0x0deb),
                (27, 11, 0x0deb),
                (27, 12, 0x0deb),
                (14, 13, 0x0deb),
                (27, 13, 0x0deb),
                (14, 14, 0x0deb),
                (18, 17, 0x0deb),
                (18, 18, 0x0deb),
                (18, 12, 0x0dec),
                (17, 13, 0x0dec),
                (19, 12, 0x0ded),
                (20, 12, 0x0dee),
                (18, 13, 0x0def),
                (27, 15, 0x0def),
                (19, 13, 0x0df0),
                (19, 14, 0x0df0),
                (20, 14, 0x0df0),
                (21, 14, 0x0df0),
                (21, 15, 0x0df0),
                (27, 16, 0x0df0),
                (28, 16, 0x0df0),
                (20, 13, 0x0df1),
                (28, 15, 0x0df1),
                (21, 13, 0x0df2),
                (17, 14, 0x0df3),
                (18, 15, 0x0df3),
                (20, 16, 0x0df3),
                (18, 14, 0x0df4),
                (19, 15, 0x0df5),
                (20, 15, 0x0df6),
                (27, 17, 0x0df6),
                (26, 15, 0x0df7),
                (29, 15, 0x0df8),
                (21, 16, 0x0df9),
                (26, 16, 0x0dfa),
                (29, 16, 0x0dfb),
                (26, 17, 0x0dfc),
                (28, 17, 0x0dfd),
                (29, 17, 0x0dfe),
                (27, 18, 0x0dff),
                (28, 18, 0x0e00),
                (21, 10, 0x0e01),
                (25, 10, 0x0e01),
                (21, 18, 0x0e01),
                (29, 11, 0x0e02),
                (20, 19, 0x0e02),
                (29, 19, 0x0e02),
                (18, 19, 0x0e03),
                (27, 14, 0x0e04),
                (28, 14, 0x0e05),
            ]),
            60..=65 | 72 | 73 => self.dungeon_update().write_event_overlay_pairs(&[
                (8, 11, 0x0e13),
                (11, 11, 0x0e14),
                (8, 12, 0x0e15),
                (9, 12, 0x0e16),
                (10, 12, 0x0e17),
                (11, 12, 0x0e18),
                (9, 13, 0x0e19),
                (10, 13, 0x0e1a),
                (9, 16, 0x0e06),
                (10, 16, 0x0e06),
                (8, 14, 0x0e07),
                (8, 15, 0x0e07),
                (9, 14, 0x0e08),
                (9, 15, 0x0e08),
                (10, 14, 0x0e09),
                (10, 15, 0x0e09),
                (11, 14, 0x0e0a),
                (11, 15, 0x0e0a),
            ]),
            66..=68 | 75 | 76 => self.dungeon_update().write_event_overlay_pairs(&[
                (47, 8, 0x0e96),
                (48, 8, 0x0e97),
                (47, 9, 0x0e9c),
                (47, 10, 0x0e9c),
                (48, 9, 0x0e9d),
                (48, 10, 0x0e9d),
                (47, 11, 0x0e9a),
                (48, 11, 0x0e9b),
            ]),
            69 | 70 | 77 | 78 => self.dungeon_update().write_event_overlay_2x2(52, 16),
            71 => self.dungeon_update().write_event_overlay_pairs(&[
                (15, 19, 0x0e78),
                (16, 19, 0x0e79),
                (17, 19, 0x0e7a),
                (18, 19, 0x0e7b),
                (15, 20, 0x0e7c),
                (16, 20, 0x0e7d),
                (17, 20, 0x0e7e),
                (18, 20, 0x0e7f),
                (15, 21, 0x0e80),
                (16, 21, 0x0e81),
                (17, 21, 0x0e82),
                (18, 21, 0x0e83),
                (15, 22, 0x0e84),
                (16, 22, 0x0e85),
                (17, 22, 0x0e86),
                (18, 22, 0x0e87),
            ]),
            74 | 79..=89 | 96 | 97 => self.dungeon_update().write_event_overlay_pairs(&[
                (31, 26, 0x0e1b),
                (32, 26, 0x0e1c),
                (31, 27, 0x0e1d),
                (32, 27, 0x0e1e),
                (31, 28, 0x0e1f),
                (32, 28, 0x0e20),
            ]),
            90..=92 | 99 | 100 => self.dungeon_update().write_event_overlay_pairs(&[
                (30, 7, 0x0e3f),
                (31, 7, 0x0e40),
                (32, 7, 0x0e41),
                (30, 8, 0x0e42),
                (31, 8, 0x0e43),
                (32, 8, 0x0e44),
                (30, 9, 0x0e45),
                (31, 9, 0x0e46),
                (32, 9, 0x0e47),
            ]),
            93..=95 | 102 | 103 => self.dungeon_update().write_event_overlay_pairs(&[
                (51, 3, 0x0e31),
                (53, 4, 0x0e2d),
                (53, 5, 0x0e2e),
                (53, 6, 0x0e2f),
            ]),
            98 => self.dungeon_update().write_event_overlay_2x2(16, 26),
            101 | 104..=113 | 120 | 121 => self.dungeon_update().write_event_overlay_pairs(&[
                (17, 10, 0x0e64),
                (18, 10, 0x0e65),
                (19, 10, 0x0e66),
                (20, 10, 0x0e67),
                (17, 11, 0x0e68),
                (18, 11, 0x0e69),
                (19, 11, 0x0e6a),
                (20, 11, 0x0e6b),
                (17, 12, 0x0e6c),
                (18, 12, 0x0e6d),
                (19, 12, 0x0e6e),
                (20, 12, 0x0e6f),
                (17, 13, 0x0e70),
                (18, 13, 0x0e71),
                (19, 13, 0x0e72),
                (20, 13, 0x0e73),
                (17, 14, 0x0e74),
                (18, 14, 0x0e75),
                (19, 14, 0x0e76),
                (20, 14, 0x0e77),
            ]),
            // C Overworld_LoadEventOverlay asserts for these invalid screens.
            114..=118 | 122 | 124..=127 => panic!("Overworld_LoadEventOverlay invalid screen"),
            _ => {}
        }
    }

}

impl crate::game_state::WorldState {
    pub(super) fn overworld_bg2_byte_pos(&self, x: u16, y: u16) -> u16 {
        (x.wrapping_sub(self.scroll.overworld_offset_base_x())
            & self.scroll.overworld_offset_mask_x())
            | ((y.wrapping_sub(self.scroll.overworld_offset_base_y())
                & self.scroll.overworld_offset_mask_y())
                << 3)
    }
}

impl crate::zelda_rtl::DisplayUpdate<'_> {
    /// ROM: `Palette_AnimGetMasterSword3`
    pub(in crate::zelda_rtl) fn palette_anim_get_master_sword3(&mut self) {
        if self.state.palette_filter.darkening_or_lightening_screen() != 0
            || self.state.palette_filter.countdown() != 31
        {
            return;
        }
        let mapbak = self
            .state
            .palette_buffer
            .overworld_palette_backup()
            .to_vec();
        self.copy_aux_full_from_tagged(
            &mapbak,
            crate::game_state::PaletteSliceSource::MirrorBank(zelda3_palette::Bank::Backup),
        );
        self.set_sub_screen_layers(0);
    }

    pub(in crate::zelda_rtl) fn conditional_mosaic_control(&mut self) {
        if self.state.palette_filter.countdown() & 1 != 0 {
            self.increment_mosaic_level_by(0x10);
        }
        self.set_bg_mode(9);
        self.set_mosaic_copy_from_level_or(7);
    }
}

impl crate::zelda_rtl::DungeonUpdate<'_> {
    pub(super) fn write_event_overlay_2x2(&mut self, x: usize, y: usize) {
        self.write_bg2_xy(x, y, 0x0918);
        self.write_bg2_xy(x + 1, y, 0x0919);
        self.write_bg2_xy(x, y + 1, 0x091a);
        self.write_bg2_xy(x + 1, y + 1, 0x091b);
    }

    pub(super) fn write_event_overlay_pairs(&mut self, entries: &[(usize, usize, u16)]) {
        for &(x, y, value) in entries {
            self.write_bg2_xy(x, y, value);
        }
    }

    pub(super) fn write_bg2_xy(&mut self, x: usize, y: usize, value: u16) {
        self.dungeon_room_tilemaps_mut()
            .set_bg2_tile(y * 64 + x, value);
    }
}

impl crate::zelda_rtl::MemorizedTileUpdate<'_> {
    /// ROM: `Overworld_Memorize_Map16_Change`
    pub(in crate::zelda_rtl) fn overworld_memorize_map16_change(&mut self, pos: u16, value: u16) {
        if value == 0x0dc5 {
            return;
        }

        if value == 0x0dc9 {
            return;
        }

        self.memorized_tile_mut().append_entry(pos, value);
    }
}
