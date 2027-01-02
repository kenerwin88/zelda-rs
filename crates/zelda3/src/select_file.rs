// Methods ported from zelda3/src/select_file.c and included inside ZeldaState.

use super::*;

mod select_file_shared;
use select_file_shared::*;

pub(super) const SELECT_FILE_CHECKERBOARD_TILE_COUNT: usize = 1024;

struct FileSelectNameRow {
    vram_word_address: u16,
    leading_tiles: &'static [u16],
}

fn file_select_name_stripes() -> Vec<u8> {
    const ROW_TILE_COUNT: usize = 19;
    const FILL_TILE: u16 = 0x18a9;
    const END_OF_STRIPES: u8 = 0xff;
    // Two tile rows per save slot. Tile words include their palette attributes.
    const ROWS: [FileSelectNameRow; 6] = [
        FileSelectNameRow {
            vram_word_address: 0x6129,
            leading_tiles: &[0x18e7],
        },
        FileSelectNameRow {
            vram_word_address: 0x6149,
            leading_tiles: &[0x18f7, 0x1891],
        },
        FileSelectNameRow {
            vram_word_address: 0x61a9,
            leading_tiles: &[0x18e8],
        },
        FileSelectNameRow {
            vram_word_address: 0x61c9,
            leading_tiles: &[0x18f8, 0x1891],
        },
        FileSelectNameRow {
            vram_word_address: 0x6229,
            leading_tiles: &[0x18e9],
        },
        FileSelectNameRow {
            vram_word_address: 0x6249,
            leading_tiles: &[0x18f9, 0x1891],
        },
    ];

    let mut data = Vec::with_capacity(ROWS.len() * (4 + ROW_TILE_COUNT * 2) + 1);
    for row in ROWS {
        // apply_background_stripes reads the destination and length-minus-one
        // big-endian. With no control flags, this is a horizontal literal row.
        data.extend_from_slice(&row.vram_word_address.to_be_bytes());
        data.extend_from_slice(&(ROW_TILE_COUNT as u16 * 2 - 1).to_be_bytes());
        for column in 0..ROW_TILE_COUNT {
            let tile = row.leading_tiles.get(column).copied().unwrap_or(FILL_TILE);
            data.extend_from_slice(&tile.to_le_bytes());
        }
    }
    data.push(END_OF_STRIPES);
    data
}

fn kill_file_target_stripes() -> Vec<u8> {
    let mut data = Vec::with_capacity(253);
    for &(addr_hi, addr_lo, first, second) in &[
        (0x61, 0xa7, 0xe7, None),
        (0x61, 0xc7, 0xf7, Some(0x91)),
        (0x62, 0x07, 0xe8, None),
        (0x62, 0x27, 0xf8, Some(0x91)),
        (0x62, 0x67, 0xe9, None),
        (0x62, 0x87, 0xf9, Some(0x91)),
    ] {
        data.extend_from_slice(&[addr_hi, addr_lo, 0, 0x25, first, 0x18]);
        let mut remaining = 18;
        if let Some(second) = second {
            data.extend_from_slice(&[second, 0x18]);
            remaining -= 1;
        }
        for _ in 0..remaining {
            data.extend_from_slice(&[0xa9, 0x18]);
        }
    }
    data.push(0xff);
    debug_assert_eq!(data.len(), 253);
    data
}

fn read_name_player_tab1_byte_word(tab: &[i16; 26], offs: usize) -> u16 {
    let lo = tab[offs / 2].to_le_bytes()[offs & 1] as u16;
    let hi = tab[offs.div_ceil(2)].to_le_bytes()[(offs + 1) & 1] as u16;
    lo | (hi << 8)
}

impl ZeldaState {
    pub(super) fn module01_file_select(&mut self) {
        self.ppu_scroll_mut().set_bg3_live(0, 0);
        match self.game_state.frame.submodule {
            0 => self.module_select_file_0(),
            1 => self.file_select_re_init_save_flags_and_erase_triforce(),
            2 => self.module_erase_file_1(),
            3 => self.file_select_trigger_stripes_and_advance(),
            4 => self.file_select_trigger_name_stripes_and_advance(),
            5 => self.file_select_main(),
            _ => {}
        }
    }

    pub(super) fn module_select_file_0(&mut self) {
        self.enable_force_blank();
        self.deactivate_nmi_thread();
        self.clear_pending_polyhedral_update();
        self.signals_mut().set_music_control(11);
        self.frame_mut().increment_submodule();
        self.select_overworld_aux_palette_offset();
        self.set_palette_main_indoors(6);
        self.set_core_update_disable_flag(6);
        self.palette_load_dungeon_set();
        self.palette_load_ow_bg3();
        self.set_hud_palette(0);
        self.palette_load_hud();
        self.game_state.inventory.save_progress.set_hud_current_item(0);
        self.game_state.world.palette_theme
            .set_misc_sprites_graphics_index(1);
        self.game_state.world.palette_theme.set_main_tile_theme_index(35);
        self.game_state.world.palette_theme.set_aux_tile_theme_index(81);
        self.load_default_graphics();
        self.initialize_tilesets();
        self.load_file_select_graphics();
        self.intro_validate_sram();
        self.decompress_enemy_damage_subclasses();
    }

    pub(super) fn load_file_select_graphics(&mut self) {
        self.zelda_ppu_write(0x2101, 0x02);
        let data = self
            .decompressed_sprite_graphics_data(0x5e)
            .expect("file select sprite sheet 0x5e must decompress");
        self.copy_to_primary_decompression_buffer(&data);
        self.do3_to_4_high_to_vram(0x5000, &data, crate::chr_source::CHR_KIND_SPRITE, 0x5e);

        let data = self
            .decompressed_sprite_graphics_data(0x5f)
            .expect("file select sprite sheet 0x5f must decompress");
        self.copy_to_primary_decompression_buffer(&data);
        self.do3_to_4_high_to_vram(0x5400, &data, crate::chr_source::CHR_KIND_SPRITE, 0x5f);

        self.transfer_font_to_vram();

        let data = self
            .decompressed_sprite_graphics_data(0x6b)
            .expect("file select sprite sheet 0x6b must decompress");
        self.copy_to_primary_decompression_buffer(&data);

        for i in 0..0x300 {
            self.ppu.vram[0x7800 + i] = read_word_from_slice(&data, i * 2);
        }
    }

    pub(super) fn intro_validate_sram(&mut self) {
        for i in 0..3 {
            let slot = i * 0x500;
            let backup = slot + 0x0f00;
            if !Self::intro_check_cksum_slice(&self.sram[slot..slot + 0x500]) {
                if Self::intro_check_cksum_slice(&self.sram[backup..backup + 0x500]) {
                    let backup_data = self.sram[backup..backup + 0x500].to_vec();
                    self.sram[slot..slot + 0x500].copy_from_slice(&backup_data);
                } else {
                    self.sram[slot..slot + 0x500].fill(0);
                    self.sram[backup..backup + 0x500].fill(0);
                }
            }
        }

        self.sprite_system_mut().clear_live_table_pages();
    }

    fn intro_check_cksum_slice(bytes: &[u8]) -> bool {
        let mut sum = 0u16;
        for i in 0..0x280 {
            sum = sum.wrapping_add(read_word_from_slice(bytes, i * 2));
        }
        sum == 0x5a5a
    }

    pub(super) fn file_select_re_init_save_flags_and_erase_triforce(&mut self) {
        self.clear_select_file_save_slot_flags();
        self.file_select_erase_triforce();
    }

    pub(super) fn file_select_erase_triforce(&mut self) {
        self.set_core_update_disable_flag(0x80);
        self.enable_force_blank();
        self.erase_tile_maps_triforce();
        self.palette_load_for_file_select();
        self.signals_mut().increment_cgram_update_flag();
        self.frame_mut().increment_submodule();
    }

    pub(super) fn module_erase_file_1(&mut self) {
        let mut dst = self.display_update().select_file_func1();
        let upload_base = self.game_state.display.vram_upload_buffer_base();
        self.copy_vram_upload_buffer_bytes(
            dst - upload_base,
            &MODULE_ERASE_FILE_1_SELECT_FILE_GFX0,
        );
        dst += MODULE_ERASE_FILE_1_SELECT_FILE_GFX0.len();

        let mut t = 0x1103u16;
        for _ in 0..18 {
            self.display_update()
                .write_vram_upload_absolute_word(dst, t.swap_bytes());
            dst += 2;
            self.display_update()
                .write_vram_upload_absolute_word(dst, 0x3240);
            dst += 2;
            self.display_update()
                .write_vram_upload_absolute_word(dst, 0x347f);
            dst += 2;
            t = t.wrapping_add(0x20);
        }
        self.write_vram_upload_absolute_byte(dst, 0xff);
        self.frame_mut().increment_submodule();
        self.request_background_stripes(BackgroundStripes::UploadBuffer);
    }

    pub(super) fn file_select_trigger_stripes_and_advance(&mut self) {
        self.restore_select_file_remembered_cursor();
        self.frame_mut().increment_submodule();
        self.request_background_stripes(BackgroundStripes::FileSelect);
    }

    pub(super) fn file_select_trigger_name_stripes_and_advance(&mut self) {
        let data = file_select_name_stripes();
        self.copy_vram_upload_buffer_bytes(0, &data);
        self.set_screen_brightness(0x0f);
        self.clear_core_update_disable_flag();
        self.frame_mut().increment_submodule();
        self.request_background_stripes(BackgroundStripes::FileSelect);
    }

    pub(super) fn file_select_main(&mut self) {
        if self.game_state.messaging.select_file_menu.cursor() < 3 {
            self.remember_select_file_cursor();
        }

        for k in 0..3 {
            if read_le_u16(&self.sram, k * 0x500 + 0x03e5) == 0x55aa {
                self.mark_select_file_save_slot_present(k);
                self.select_file_func5_draw_oams(k);
                self.select_file_func6_draw_oams2(k);
                self.select_file_func17(k);
            }
        }

        let y = FILE_SELECT_MAIN_FAIRY_Y_OFFSETS
            [self.game_state.messaging.select_file_menu.cursor_usize()];
        self.file_select_draw_fairy(0x1c, y);
        self.request_background_stripes(BackgroundStripes::UploadBuffer);

        let a = (self.game_state.player.follower_link.filtered_joypad_l() & 0xc0
            | self.game_state.player.follower_link.filtered_joypad_h())
            & 0xfc;
        if a & 0x2c != 0 {
            self.signals_mut().set_sound_effect_2(0x20);
            if a & 8 != 0 {
                self.decrement_select_file_cursor();
                if self.game_state.messaging.select_file_menu.cursor() & 0x80 != 0 {
                    self.set_select_file_cursor(4);
                }
            } else {
                self.increment_select_file_cursor();
                if self.game_state.messaging.select_file_menu.cursor() == 5 {
                    self.clear_select_file_cursor();
                }
            }
        } else if a != 0 {
            self.signals_mut().set_sound_effect_1(0x2c);
            if self.game_state.messaging.select_file_menu.cursor() < 3 {
                self.clear_select_file_transition_scratch();
                if self
                    .game_state
                    .messaging
                    .select_file_menu
                    .save_slot_flag(self.game_state.messaging.select_file_menu.cursor_usize())
                    == 0
                {
                    self.frame_mut().enter_module(4, 0);
                    self.frame_mut().set_subsubmodule(0);
                } else {
                    self.signals_mut().set_music_control(0xf1);
                    let slot = self
                        .game_state
                        .messaging
                        .select_file_menu
                        .cursor()
                        .wrapping_mul(2)
                        .wrapping_add(2);
                    self.set_selected_save_slot_x2(slot as u16);
                    let save_offset =
                        self.game_state.messaging.select_file_menu.cursor() as u16 * 0x500;
                    self.save_load_scratch_mut().set_source_offset(save_offset);
                    self.copy_save_to_wram();
                }
            } else if self
                .game_state
                .messaging
                .select_file_menu
                .any_save_slot_flag()
            {
                let main_module = if self.game_state.messaging.select_file_menu.cursor() == 3 {
                    2
                } else {
                    3
                };
                self.frame_mut().set_main_module(main_module);
                self.clear_select_file_cursor();
                self.frame_mut().set_submodule(0);
                self.frame_mut().set_subsubmodule(0);
            } else {
                self.signals_mut().set_sound_effect_1(0x3c);
            }
        }
    }

    pub(super) fn file_select_draw_fairy(&mut self, x: u8, y: u8) {
        let charnum = if self.game_state.frame.frame_counter & 8 != 0 {
            0xaa
        } else {
            0xa8
        };
        self.oam_update().set_oam_plain(0, x, y, charnum, 0x7e, 2);
    }

    pub(super) fn select_file_func5_draw_oams(&mut self, k: usize) {
        self.follower_link_state_mut()
            .set_link_dma_graphics_index_word(0x116 * 2);
        let sram_base = k * 0x500;
        let oam = SELECT_FILE_FUNC5_DRAW_OAMS_OAM_INDICES[k] / 4;
        let x = 0x34u8;
        let y = SELECT_FILE_FUNC5_DRAW_OAMS_Y_OFFSETS[k];

        let sword = self.sram[sram_base + KSRM_OFFS_SWORD].wrapping_sub(1);
        let sword_char = SELECT_FILE_FUNC5_DRAW_OAMS_SWORD_CHARS
            [if sword & 0x80 != 0 { 0 } else { sword as usize }];
        self.oam_update().set_oam_plain(
            oam,
            x.wrapping_add(0x0c),
            y.wrapping_sub(5),
            sword_char,
            SELECT_FILE_FUNC5_DRAW_OAMS_OAM_FLAGS[k],
            0,
        );
        self.oam_update().set_oam_plain(
            oam + 1,
            x.wrapping_add(0x0c),
            y.wrapping_add(3),
            sword_char.wrapping_add(16),
            SELECT_FILE_FUNC5_DRAW_OAMS_OAM_FLAGS[k],
            0,
        );
        if sword & 0x80 != 0 {
            self.oam_state_mut().hide_sprite_row(oam);
            self.oam_state_mut().hide_sprite_row(oam + 1);
        }

        let shield = self.sram[sram_base + KSRM_OFFS_SHIELD].wrapping_sub(1);
        let shield_char = SELECT_FILE_FUNC5_DRAW_OAMS_SHIELD_CHARS[if shield & 0x80 != 0 {
            0
        } else {
            shield as usize
        }];
        self.oam_update().set_oam_plain(
            oam + 2,
            x.wrapping_sub(5),
            y.wrapping_add(10),
            shield_char,
            SELECT_FILE_FUNC5_DRAW_OAMS_OAM_FLAGS2[k],
            2,
        );
        if shield & 0x80 != 0 {
            self.oam_state_mut().hide_sprite_row(oam + 2);
        }
        self.oam_update().set_oam_plain(
            oam + 3,
            x,
            y,
            0,
            SELECT_FILE_FUNC5_DRAW_OAMS_OAM_FLAGS3[k],
            2,
        );
        self.oam_update().set_oam_plain(
            oam + 4,
            x,
            y.wrapping_add(8),
            2,
            SELECT_FILE_FUNC5_DRAW_OAMS_OAM_FLAGS3[k] | 0x40,
            2,
        );
    }

    pub(super) fn select_file_func6_draw_oams2(&mut self, k: usize) {
        let sram_base = k * 0x500;
        let mut died_ctr = read_le_u16(&self.sram, sram_base + KSRM_OFFS_DIED_COUNTER);
        if died_ctr == 0xffff {
            return;
        }
        if died_ctr > 999 {
            died_ctr = 999;
        }
        let digits = [
            (died_ctr % 10) as u8,
            ((died_ctr / 10) % 10) as u8,
            (died_ctr / 100) as u8,
        ];
        let mut i = if digits[2] != 0 {
            2usize
        } else if digits[1] != 0 {
            1
        } else {
            0
        };
        let mut oam = SELECT_FILE_FUNC6_DRAW_OAMS2_OAM_INDICES[k] / 4;
        loop {
            self.oam_update().set_oam_plain(
                oam,
                0x34u8.wrapping_add(SELECT_FILE_FUNC6_DRAW_OAMS2_X_OFFSETS[i] as u8),
                SELECT_FILE_FUNC6_DRAW_OAMS2_Y_OFFSETS[k].wrapping_add(0x10),
                SELECT_FILE_FUNC6_DRAW_OAMS2_DIGIT_CHARS[digits[i] as usize],
                0x3c,
                0,
            );
            if i == 0 {
                break;
            }
            oam += 1;
            i -= 1;
        }
    }

    pub(super) fn select_file_func17(&mut self, k: usize) {
        let sram_base = k * 0x500;

        let mut dst = self
            .game_state
            .display
            .vram_upload_buffer_address(SELECT_FILE_FUNC17_NAME_VRAM_OFFS[k]);
        for i in 0..6 {
            let t =
                read_le_u16(&self.sram, sram_base + KSRM_OFFS_NAME + i * 2).wrapping_add(0x1800);
            self.display_update()
                .write_vram_upload_absolute_word(dst, t);
            self.display_update()
                .write_vram_upload_absolute_word(dst + 42, t.wrapping_add(0x10));
            dst += 2;
        }

        let mut health = self.sram[sram_base + KSRM_OFFS_HEALTH] >> 3;
        let mut dst = self
            .game_state
            .display
            .vram_upload_buffer_address(SELECT_FILE_FUNC17_HEALTH_VRAM_OFFS[k]);
        let dst_org = dst;
        let mut row = 10u8;
        loop {
            self.display_update()
                .write_vram_upload_absolute_word(dst, 0x0520);
            dst += 2;
            row = row.wrapping_sub(1);
            if row == 0 {
                dst = dst_org + 42;
            }
            health = health.wrapping_sub(1);
            if health == 0 {
                break;
            }
        }
    }

    pub(super) fn select_file_func16(&mut self) {
        self.file_select_draw_fairy(
            0x1c,
            SELECT_FILE_FUNC16_FAIRY_Y_OFFSETS
                [self.game_state.messaging.select_file_menu.cursor_usize()],
        );

        let mut k = self.game_state.messaging.select_file_menu.cursor();
        if self.game_state.player.follower_link.filtered_joypad_h() & 0x2c != 0 {
            k = if self.game_state.player.follower_link.filtered_joypad_h() & 0x24 != 0 {
                k.wrapping_add(1)
            } else {
                k.wrapping_sub(1)
            };
            self.set_select_file_cursor(k & 1);
            self.signals_mut().set_sound_effect_2(0x20);
        }

        let a = (self.game_state.player.follower_link.filtered_joypad_l() & 0xc0
            | self.game_state.player.follower_link.filtered_joypad_h())
            & 0xd0;
        if a != 0 {
            self.signals_mut().set_sound_effect_1(0x2c);
            if self.game_state.messaging.select_file_menu.cursor() == 0 {
                self.signals_mut().set_sound_effect_2(0x22);
                self.signals_mut().set_sound_effect_1(0);
                let k = self.game_state.frame.subsubmodule as usize;
                self.clear_select_file_save_slot_flag(k);
                let base = k * 0x500;
                self.sram[base..base + 0x500].fill(0);
                self.sram[base + 0x0f00..base + 0x1400].fill(0);
                self.zelda_write_sram();
            }
            self.return_to_file_select();
            self.frame_mut().set_subsubmodule(0);
        }
    }

    pub(super) fn module02_copy_file(&mut self) {
        self.clear_select_file_remembered_cursor();
        match self.game_state.frame.submodule {
            0 => self.file_select_erase_triforce(),
            1 => self.module_erase_file_1(),
            2 => self.module_copy_file_2(),
            3 => self.copy_file_choose_selection(),
            4 => self.copy_file_choose_target(),
            5 => self.copy_file_confirm_selection(),
            _ => {}
        }
    }

    pub(super) fn module_copy_file_2(&mut self) {
        self.request_background_stripes(BackgroundStripes::CopyFile);
        self.frame_mut().increment_submodule();
        self.set_screen_brightness(0x0f);
        self.clear_core_update_disable_flag();
        let mut i = 0usize;
        while self.game_state.messaging.select_file_menu.save_slot_flag(i) == 0 {
            i += 1;
        }
        self.set_select_file_cursor(i as u8);
    }

    pub(super) fn copy_file_choose_selection(&mut self) {
        self.copy_file_selection_and_blinker();
        if self.game_state.frame.submodule == 3 && self.game_state.frame.frame_counter & 0x30 == 0 {
            self.display_update().file_picker_delete_header_stripe();
        }
        self.request_background_stripes(BackgroundStripes::UploadBuffer);
    }

    pub(super) fn copy_file_choose_target(&mut self) {
        self.copy_file_target_selection_and_blink();
        if self.game_state.frame.submodule == 4 && self.game_state.frame.frame_counter & 0x30 == 0 {
            self.display_update().file_picker_delete_header_stripe();
        }
        self.request_background_stripes(BackgroundStripes::UploadBuffer);
    }

    pub(super) fn copy_file_confirm_selection(&mut self) {
        self.copy_file_handle_confirmation();
        self.request_background_stripes(BackgroundStripes::UploadBuffer);
    }

    pub(super) fn copy_file_selection_and_blinker(&mut self) {
        self.display_update().set_vram_upload_cursor(0x00ac);
        self.copy_vram_upload_buffer_bytes(
            0,
            &COPY_FILE_SELECTION_AND_BLINKER_COPY_SOURCE_SELECTION_STRIPE,
        );

        for (k, &destination) in COPY_FILE_SELECTION_AND_BLINKER_DESTINATIONS
            .iter()
            .enumerate()
        {
            if self.game_state.messaging.select_file_menu.save_slot_flag(k) & 1 != 0 {
                let mut dst = self
                    .game_state
                    .display
                    .vram_upload_buffer_address(destination);
                for i in 0..6 {
                    let t = read_le_u16(&self.sram, k * 0x500 + KSRM_OFFS_NAME + i * 2)
                        .wrapping_add(0x1800);
                    self.display_update()
                        .write_vram_upload_absolute_word(dst, t);
                    self.display_update()
                        .write_vram_upload_absolute_word(dst + 20, t.wrapping_add(0x10));
                    dst += 2;
                }
            }
        }
        let r16 = self.game_state.messaging.select_file_menu.cursor_usize();
        self.file_select_draw_fairy(
            COPY_FILE_SELECTION_AND_BLINKER_FAIRY_X_OFFSETS[r16],
            COPY_FILE_SELECTION_AND_BLINKER_FAIRY_Y_OFFSETS[r16],
        );

        let a = (self.game_state.player.follower_link.filtered_joypad_l() & 0xc0
            | self.game_state.player.follower_link.filtered_joypad_h())
            & 0xfc;
        if a & 0x2c != 0 {
            let mut k = self.game_state.messaging.select_file_menu.cursor();
            if a & 8 != 0 {
                loop {
                    k = k.wrapping_sub(1);
                    if k & 0x80 != 0 {
                        k = 3;
                        break;
                    }
                    if self
                        .game_state
                        .messaging
                        .select_file_menu
                        .save_slot_flag(k as usize)
                        != 0
                    {
                        break;
                    }
                }
            } else {
                loop {
                    k = k.wrapping_add(1);
                    if k >= 4 {
                        k = 0;
                    }
                    if k == 3
                        || self
                            .game_state
                            .messaging
                            .select_file_menu
                            .save_slot_flag(k as usize)
                            != 0
                    {
                        break;
                    }
                }
            }
            self.set_select_file_cursor(k);
            self.signals_mut().set_sound_effect_2(0x20);
        } else if a != 0 {
            self.signals_mut().set_sound_effect_1(0x2c);
            if self.game_state.messaging.select_file_menu.cursor() == 3 {
                self.return_to_file_select();
                return;
            }
            let r16 = self.game_state.messaging.select_file_menu.cursor();
            self.set_select_file_copy_source_slot(r16);
            self.copy_vram_upload_buffer_bytes(
                52,
                &COPY_FILE_SELECTION_AND_BLINKER_COPY_TARGET_HEADER_STRIPE,
            );
            if self.game_state.messaging.select_file_menu.cursor() != 2 {
                let dst = self.game_state.display.vram_upload_buffer_address(
                    self.game_state.messaging.select_file_menu.cursor_usize() * 12,
                );
                self.display_update()
                    .write_vram_upload_absolute_word(dst + 52, 0x2762);
                self.display_update()
                    .write_vram_upload_absolute_word(dst + 58, 0x4762);
            }
            self.frame_mut().increment_submodule();
            self.clear_select_file_cursor();
        }
    }

    pub(super) fn copy_file_target_selection_and_blink(&mut self) {
        let mut k = 1usize;
        let mut t = 4i32;
        loop {
            if t as u16
                != self
                    .game_state
                    .messaging
                    .select_file_menu
                    .copy_source_slot_x2()
            {
                self.set_select_file_choice(k, t as u8);
                k = k.wrapping_sub(1);
            }
            t -= 2;
            if t < 0 {
                break;
            }
        }

        self.copy_vram_upload_buffer_bytes(
            0,
            &COPY_FILE_TARGET_SELECTION_AND_BLINK_COPY_TARGET_SELECTION_STRIPE,
        );
        let mut j = 0usize;
        for (k, &blank_tile) in COPY_FILE_TARGET_SELECTION_AND_BLINK_COPY_TARGET_SLOT_BLANK_TILES
            .iter()
            .enumerate()
        {
            if k * 2
                == self
                    .game_state
                    .messaging
                    .select_file_menu
                    .copy_source_slot_x2() as usize
            {
                continue;
            }
            let mut dst = self
                .game_state
                .display
                .vram_upload_buffer_address(COPY_FILE_TARGET_SELECTION_AND_BLINK_DESTINATIONS[j]);
            j += 1;
            self.display_update()
                .write_vram_upload_absolute_word(dst, blank_tile);
            self.display_update()
                .write_vram_upload_absolute_word(dst + 20, blank_tile.wrapping_add(0x10));
            dst += 4;
            if self.game_state.messaging.select_file_menu.save_slot_flag(k) != 0 {
                for i in 0..6 {
                    let t = read_le_u16(&self.sram, k * 0x500 + KSRM_OFFS_NAME + i * 2)
                        .wrapping_add(0x1800);
                    self.display_update()
                        .write_vram_upload_absolute_word(dst, t);
                    self.display_update()
                        .write_vram_upload_absolute_word(dst + 20, t.wrapping_add(0x10));
                    dst += 2;
                }
            }
        }
        self.display_update().set_vram_upload_cursor(132);
        let r16 = self.game_state.messaging.select_file_menu.cursor_usize();
        self.file_select_draw_fairy(
            COPY_FILE_TARGET_SELECTION_AND_BLINK_FAIRY_X_OFFSETS[r16],
            COPY_FILE_TARGET_SELECTION_AND_BLINK_FAIRY_Y_OFFSETS[r16],
        );

        let a = (self.game_state.player.follower_link.filtered_joypad_l() & 0xc0
            | self.game_state.player.follower_link.filtered_joypad_h())
            & 0xfc;
        if a & 0x2c != 0 {
            let mut k = self.game_state.messaging.select_file_menu.cursor();
            if a & 8 != 0 {
                k = k.wrapping_sub(1);
                if k & 0x80 != 0 {
                    k = 2;
                }
            } else {
                k = k.wrapping_add(1);
                if k >= 3 {
                    k = 0;
                }
            }
            self.set_select_file_cursor(k);
            self.signals_mut().set_sound_effect_2(0x20);
        } else if a != 0 {
            self.signals_mut().set_sound_effect_1(0x2c);
            if self.game_state.messaging.select_file_menu.cursor() == 2 {
                self.return_to_file_select();
                self.clear_select_file_cursor();
                return;
            }
            let r16 = self.game_state.messaging.select_file_menu.cursor_usize();
            let target = self.game_state.messaging.select_file_menu.choice(r16) as u16;
            self.set_select_file_target_word(target);
            self.copy_vram_upload_buffer_bytes(
                52,
                &COPY_FILE_TARGET_SELECTION_AND_BLINK_COPY_TARGET_CONFIRM_STRIPE,
            );
            if self.game_state.messaging.select_file_menu.cursor() == 0 {
                self.display_update()
                    .write_vram_upload_buffer_word(52, 0x1462);
                self.display_update()
                    .write_vram_upload_buffer_word(58, 0x3462);
            }
            self.frame_mut().increment_submodule();
            self.clear_select_file_cursor();
        }
    }

    pub(super) fn copy_file_handle_confirmation(&mut self) {
        self.file_select_draw_fairy(
            0x1c,
            COPY_FILE_HANDLE_CONFIRMATION_FAIRY_Y_OFFSETS
                [self.game_state.messaging.select_file_menu.cursor_usize()],
        );

        let a = (self.game_state.player.follower_link.filtered_joypad_l() & 0xc0
            | self.game_state.player.follower_link.filtered_joypad_h())
            & 0xfc;
        if a & 0x2c != 0 {
            self.signals_mut().set_sound_effect_2(0x20);
            if a & 0x24 != 0 {
                self.increment_select_file_cursor();
                if self.game_state.messaging.select_file_menu.cursor() >= 2 {
                    self.clear_select_file_cursor();
                }
            } else {
                self.decrement_select_file_cursor();
                if self.game_state.messaging.select_file_menu.cursor() & 0x80 != 0 {
                    self.set_select_file_cursor(1);
                }
            }
        } else if a != 0 {
            self.signals_mut().set_sound_effect_1(0x2c);
            if self.game_state.messaging.select_file_menu.cursor() == 0 {
                let dst_slot =
                    (self.game_state.messaging.select_file_menu.target_word() >> 1) as usize;
                let src_slot = self
                    .game_state
                    .messaging
                    .select_file_menu
                    .copy_source_slot();
                let src = self.sram[src_slot * 0x500..src_slot * 0x500 + 0x500].to_vec();
                self.sram[dst_slot * 0x500..dst_slot * 0x500 + 0x500].copy_from_slice(&src);
                self.mark_select_file_save_slot_present(dst_slot);
                self.zelda_write_sram();
            }
            self.return_to_file_select();
            self.clear_select_file_cursor();
        }
    }

    pub(super) fn module03_kill_file(&mut self) {
        match self.game_state.frame.submodule {
            0 => self.file_select_erase_triforce(),
            1 => self.module_erase_file_1(),
            2 => self.kill_file_set_up(),
            3 => self.kill_file_handle_selection(),
            4 => self.kill_file_handle_confirmation(),
            _ => {}
        }
    }

    pub(super) fn kill_file_set_up(&mut self) {
        self.request_background_stripes(BackgroundStripes::EraseFile);
        self.frame_mut().increment_submodule();
        self.set_screen_brightness(0x0f);
        self.clear_core_update_disable_flag();
        let mut i = 0usize;
        while self.game_state.messaging.select_file_menu.save_slot_flag(i) == 0 {
            i += 1;
        }
        self.set_select_file_cursor(i as u8);
    }

    pub(super) fn kill_file_handle_selection(&mut self) {
        if self.game_state.messaging.select_file_menu.cursor() < 3 {
            self.remember_select_file_cursor();
        }
        self.kill_file_choose_target();
        self.request_background_stripes(BackgroundStripes::UploadBuffer);
    }

    pub(super) fn kill_file_handle_confirmation(&mut self) {
        self.select_file_func16();
        self.request_background_stripes(BackgroundStripes::UploadBuffer);
    }

    pub(super) fn kill_file_choose_target(&mut self) {
        let data = kill_file_target_stripes();
        self.copy_vram_upload_buffer_bytes(0, &data);
        for k in 0..3 {
            if self.game_state.messaging.select_file_menu.save_slot_flag(k) != 0 {
                self.select_file_func17(k);
            }
        }

        let r16 = self.game_state.messaging.select_file_menu.cursor_usize();
        self.file_select_draw_fairy(
            KILL_FILE_CHOOSE_TARGET_FAIRY_X_OFFSETS[r16],
            KILL_FILE_CHOOSE_TARGET_FAIRY_Y_OFFSETS[r16],
        );

        let mut k = self.game_state.messaging.select_file_menu.cursor();
        if self.game_state.player.follower_link.filtered_joypad_h() & 0x2c != 0 {
            if self.game_state.player.follower_link.filtered_joypad_h() & 0x24 == 0 {
                loop {
                    k = k.wrapping_sub(1);
                    if k & 0x80 != 0 {
                        k = 3;
                        break;
                    }
                    if self
                        .game_state
                        .messaging
                        .select_file_menu
                        .save_slot_flag(k as usize)
                        != 0
                    {
                        break;
                    }
                }
            } else {
                loop {
                    k = k.wrapping_add(1);
                    if k >= 4 {
                        k = 0;
                    }
                    if k == 3
                        || self
                            .game_state
                            .messaging
                            .select_file_menu
                            .save_slot_flag(k as usize)
                            != 0
                    {
                        break;
                    }
                }
            }
            self.signals_mut().set_sound_effect_2(0x20);
        }
        self.set_select_file_cursor(k);

        let a = (self.game_state.player.follower_link.filtered_joypad_l() & 0xc0
            | self.game_state.player.follower_link.filtered_joypad_h())
            & 0xd0;
        if a != 0 {
            self.signals_mut().set_sound_effect_1(0x2c);
            if k == 3 {
                self.return_to_file_select();
                return;
            }
            self.copy_vram_upload_buffer_bytes(
                0,
                &KILL_FILE_CHOOSE_TARGET_KILL_FILE_CONFIRM_STRIPE,
            );
            self.frame_mut().increment_submodule();
            if self.game_state.messaging.select_file_menu.cursor() != 2 {
                let dst = self.game_state.display.vram_upload_buffer_address(
                    self.game_state.messaging.select_file_menu.cursor_usize() * 12,
                );
                self.display_update()
                    .write_vram_upload_absolute_word(dst, 0x6762);
                self.display_update()
                    .write_vram_upload_absolute_word(dst + 6, 0x8762);
            }
            let subsubmodule = self.game_state.messaging.select_file_menu.cursor();
            self.frame_mut().set_subsubmodule(subsubmodule);
            self.clear_select_file_cursor();
        }
    }

    pub(super) fn module04_name_file(&mut self) {
        match self.game_state.frame.submodule {
            0 => self.name_file_erase_save(),
            1 => self.module_name_player_1(),
            2 => self.module_name_player_2(),
            3 => self.name_file_do_the_naming(),
            _ => {}
        }
    }

    pub(super) fn name_file_erase_save(&mut self) {
        self.file_select_erase_triforce();
        self.set_irq_control_flag(1);
        self.clear_select_file_name_entry_state();
        self.ppu_scroll_mut().set_bg3_h_copy2(0);

        let offs = self.game_state.messaging.select_file_menu.cursor_usize() * 0x500;
        self.attract_scene_mut().set_legend_ctr(offs as u16);
        self.sram[offs..offs + 0x500].fill(0);
        for i in 0..6 {
            write_le_u16(&mut self.sram, offs + KSRM_OFFS_NAME + i * 2, 0x00a9);
        }
    }

    pub(super) fn module_name_player_1(&mut self) {
        self.display_update().select_file_func1();
        let dst = self.game_state.display.vram_upload_buffer_base()
            + 4
            + SELECT_FILE_CHECKERBOARD_TILE_COUNT * 2;
        self.display_update()
            .write_vram_upload_absolute_word(dst, 0xffff);
        self.request_background_stripes(BackgroundStripes::UploadBuffer);
        self.frame_mut().increment_submodule();
    }

    pub(super) fn module_name_player_2(&mut self) {
        self.request_background_stripes(BackgroundStripes::NameEntry);
        self.frame_mut().increment_submodule();
        self.set_screen_brightness(0x0f);
        self.clear_core_update_disable_flag();
    }

    pub(super) fn name_file_do_the_naming(&mut self) {
        loop {
            let mut j = self
                .game_state
                .messaging
                .select_file_menu
                .name_scroll_x_step();
            if j == 0 {
                self.name_file_check_for_scroll_input_x();
                break;
            }
            if j != 0x31 {
                self.advance_select_file_name_scroll_x_step_by(4);
            }
            j = j.wrapping_sub(1);
            let target = NAME_FILE_DO_THE_NAMING_NAME_PLAYER_VRAM_SETUP_WORDS[self
                .game_state
                .messaging
                .select_file_menu
                .name_column_usize()];
            if target == self.game_state.messaging.select_file_menu.name_scroll_x() {
                let step = if self.game_state.player.follower_link.joypad1h_last() & 3 != 0 {
                    0x30
                } else {
                    0
                };
                self.set_select_file_name_scroll_x_step(step);
                self.name_file_check_for_scroll_input_x();
                continue;
            }
            if self
                .game_state
                .messaging
                .select_file_menu
                .name_scroll_x_direction()
                == 0
            {
                j = j.wrapping_add(2);
            }
            let delta = read_name_player_tab1_byte_word(
                &NAME_FILE_DO_THE_NAMING_NAME_PLAYER_CURSOR_X_DELTAS,
                j as usize,
            );
            let next = self
                .game_state
                .messaging
                .select_file_menu
                .name_scroll_x()
                .wrapping_add(delta)
                & 0x01ff;
            self.set_select_file_name_scroll_x(next);
            break;
        }

        loop {
            if self
                .game_state
                .messaging
                .select_file_menu
                .name_scroll_y_step()
                == 0
            {
                self.name_file_check_for_scroll_input_y();
                break;
            }
            let target_y = NAME_FILE_DO_THE_NAMING_NAME_PLAYER_ROW_TILE_BASES
                [self.game_state.messaging.select_file_menu.name_row_usize()];
            if self.step_select_file_name_cursor_y_toward(target_y) {
                break;
            }
            self.clear_select_file_name_scroll_y_step();
            self.name_file_check_for_scroll_input_y();
        }

        for i in 0..26 {
            let screen_y = self.game_state.messaging.select_file_menu.name_cursor_y();
            self.oam_update().set_oam_plain(
                i,
                0x18u8.wrapping_add((i as u8).wrapping_mul(8)),
                screen_y,
                0x2e,
                0x3c,
                0,
            );
        }
        let screen_x = NAME_FILE_DO_THE_NAMING_NAME_PLAYER_X_OFFSETS
                [self.game_state.messaging.select_file_menu.name_slot_usize()];
        self.oam_update().set_oam_plain(
            26,
            screen_x,
            0x58,
            0x29,
            0x0c,
            0,
        );

        if self
            .game_state
            .messaging
            .select_file_menu
            .is_name_scrolling()
        {
            return;
        }

        if self.game_state.player.follower_link.filtered_joypad_h() & 0x10 == 0 {
            if (self.game_state.player.follower_link.filtered_joypad_h() & 0xc0
                | self.game_state.player.follower_link.filtered_joypad_l() & 0xc0)
                == 0
            {
                return;
            }

            self.signals_mut().set_sound_effect_1(0x2b);
            let table_index = self
                .game_state
                .messaging
                .select_file_menu
                .name_column_usize()
                + self.game_state.messaging.select_file_menu.name_row_usize() * 0x20;
            let t = NAME_FILE_DO_THE_NAMING_NAME_PLAYER_CHAR_TILE_BY_CURSOR[table_index];
            if t == 0x5a {
                self.move_select_file_name_slot_left_wrapped();
                return;
            } else if t == 0x44 {
                self.move_select_file_name_slot_right_wrapped();
                return;
            } else if t != 0x6f {
                let name_slot = self.game_state.messaging.select_file_menu.name_slot_usize();
                let p = name_slot * 2 + self.game_state.ending.attract_scene.legend_ctr() as usize;
                let chr = ((t as u16 & 0xfff0) * 2) + (t as u16 & 0x0f);
                write_le_u16(&mut self.sram, p + KSRM_OFFS_NAME, chr);
                self.display_update()
                    .name_file_draw_selected_character(name_slot, chr);
                self.move_select_file_name_slot_right_wrapped();
                return;
            }
        }

        let name_base = self.game_state.ending.attract_scene.legend_ctr() as usize;
        if (0..6).all(|i| read_le_u16(&self.sram, name_base + KSRM_OFFS_NAME + i * 2) == 0x00a9) {
            self.signals_mut().set_sound_effect_1(0x3c);
            return;
        }

        let cursor = self.game_state.messaging.select_file_menu.cursor();
        let slot_base = usize::from(cursor) * 0x500;
        self.set_selected_save_slot_from_cursor(cursor);
        write_le_u16(&mut self.sram, slot_base + 0x03e5, 0x55aa);
        write_le_u16(&mut self.sram, slot_base + 0x020c, 0xf000);
        write_le_u16(&mut self.sram, slot_base + 0x020e, 0xf000);
        write_le_u16(&mut self.sram, slot_base + KSRM_OFFS_DIED_COUNTER, 0xffff);

        self.sram[slot_base + 0x340..slot_base + 0x340 + NAME_FILE_INITIAL_SAVE.len()]
            .copy_from_slice(&NAME_FILE_INITIAL_SAVE);
        self.intro_fix_cksum(slot_base);
        self.zelda_write_sram();
        self.return_to_file_select();
        self.set_irq_control_flag(0xff);
        self.signals_mut().set_sound_effect_1(0x2c);
    }

    pub(super) fn name_file_check_for_scroll_input_x(&mut self) {
        let a = self.game_state.player.follower_link.joypad1h_last() & 3;
        if a != 0 {
            let k = a.wrapping_sub(1);
            let table_index = k as usize * 2;
            self.set_select_file_name_scroll_x_direction(k);
            self.advance_select_file_name_scroll_x_step_by(1);
            let add = read_word_from_slice(
                &NAME_FILE_CHECK_FOR_SCROLL_INPUT_X_NAME_ENTRY_X_SCROLL_WORDS,
                table_index,
            );
            let cmp = read_word_from_slice(
                &NAME_FILE_CHECK_FOR_SCROLL_INPUT_X_NAME_ENTRY_X_SCROLL_WORDS,
                4 + table_index,
            );
            let set = read_word_from_slice(
                &NAME_FILE_CHECK_FOR_SCROLL_INPUT_X_NAME_ENTRY_X_SCROLL_WORDS,
                8 + table_index,
            );
            let mut t = u16::from(self.game_state.messaging.select_file_menu.name_column())
                .wrapping_add(add);
            if t == cmp {
                t = set;
            }
            self.set_select_file_name_column(t as u8);
        }
    }

    pub(super) fn name_file_check_for_scroll_input_y(&mut self) {
        let mut a = self.game_state.player.follower_link.joypad1h_last() & 0x0c;
        if a != 0 {
            let row = self.game_state.messaging.select_file_menu.name_row();
            if ((a << 1) | row) == 0x10 || ((a << 2) | row) == 0x13 {
                self.set_select_file_choice(1, a);
                return;
            }
            a >>= 2;
            let k = a.wrapping_sub(1) as usize;
            let mut t =
                row.wrapping_add(NAME_FILE_CHECK_FOR_SCROLL_INPUT_Y_NAME_ENTRY_Y_SCROLL_STEPS[k]);
            if t == NAME_FILE_CHECK_FOR_SCROLL_INPUT_Y_NAME_ENTRY_Y_SCROLL_STEPS[2 + k] {
                t = NAME_FILE_CHECK_FOR_SCROLL_INPUT_Y_NAME_ENTRY_Y_SCROLL_STEPS[4 + k];
            }
            self.set_select_file_name_row(t);
            self.increment_select_file_name_scroll_y_step();
            self.set_select_file_choice(1, a);
        } else {
            self.set_select_file_choice(0, 0);
        }
    }

    pub(super) fn intro_fix_cksum(&mut self, slot_base: usize) {
        let bytes = &mut self.sram[slot_base..slot_base + 0x500];
        let mut sum = 0u16;
        for i in 0..0x27f {
            sum = sum.wrapping_add(read_word_from_slice(bytes, i * 2));
        }
        write_le_u16(bytes, 0x27f * 2, 0x5a5au16.wrapping_sub(sum));
    }

    pub(super) fn return_to_file_select(&mut self) {
        self.frame_mut().enter_module(1, 1);
        self.frame_mut().set_subsubmodule(0);
        self.clear_select_file_cursor();
    }
}

impl crate::zelda_rtl::DisplayUpdate<'_> {
    pub(super) fn select_file_func1(&mut self) -> usize {
        let mut dst = self.state.vram_upload_buffer_base();
        self.write_vram_upload_absolute_word(dst, 0x0010);
        dst += 2;
        self.write_vram_upload_absolute_word(dst, 0xff07);
        dst += 2;
        for i in 0..SELECT_FILE_CHECKERBOARD_TILE_COUNT {
            self.write_vram_upload_absolute_word(
                dst,
                SELECT_FILE_FUNC1_BACKGROUND_CHECKERBOARD_TILES[((i & 0x20) >> 4) + (i & 1)],
            );
            dst += 2;
        }

        dst
    }

    pub(super) fn file_picker_delete_header_stripe(&mut self) {
        for j in (0..2).rev() {
            let dst = self
                .state
                .vram_upload_buffer_address(FILE_PICKER_DELETE_HEADER_STRIPE_DESTINATIONS[j]);
            for i in 0..11 {
                self.write_vram_upload_absolute_word(dst + i * 2, 0x00a9);
            }
        }
    }

    pub(super) fn name_file_draw_selected_character(&mut self, k: usize, chr: u16) {
        let a = NAME_FILE_DRAW_SELECTED_CHARACTER_NAME_ENTRY_CHAR_VRAM_ADDRS[k] | 0x6100;
        self.write_vram_upload_buffer_word(0, a.swap_bytes());
        self.write_vram_upload_buffer_word(2, 0x0100);
        self.write_vram_upload_buffer_word(4, 0x1800 | chr);
        self.write_vram_upload_buffer_word(6, a.wrapping_add(0x20).swap_bytes());
        self.write_vram_upload_buffer_word(8, 0x0100);
        self.write_vram_upload_buffer_word(10, (0x1800 | chr).wrapping_add(0x10));
        self.terminate_vram_upload_buffer_at(12);
        self.request_background_stripes(BackgroundStripes::UploadBuffer);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_stripes_match_expected_upload_bytes() {
        const EXPECTED: [u8; 253] = [
            0x61, 0x29, 0x00, 0x25, 0xe7, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18,
            0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18,
            0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18,
            0x61, 0x49, 0x00, 0x25, 0xf7, 0x18, 0x91, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18,
            0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18,
            0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18,
            0x61, 0xa9, 0x00, 0x25, 0xe8, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18,
            0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18,
            0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18,
            0x61, 0xc9, 0x00, 0x25, 0xf8, 0x18, 0x91, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18,
            0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18,
            0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18,
            0x62, 0x29, 0x00, 0x25, 0xe9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18,
            0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18,
            0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18,
            0x62, 0x49, 0x00, 0x25, 0xf9, 0x18, 0x91, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18,
            0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18,
            0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18, 0xa9, 0x18,
            0xff,
        ];
        assert_eq!(file_select_name_stripes(), EXPECTED);
    }

    #[test]
    fn name_entry_vertical_scroll_down_from_top_row_matches_c() {
        let mut state = ZeldaState::new();
        state.set_select_file_name_row(0);
        state.follower_link_state_mut().set_joypad1h_last(0x04);

        state.name_file_check_for_scroll_input_y();

        assert_eq!(state.game_state.messaging.select_file_menu.name_row(), 1);
        assert_eq!(
            state
                .game_state
                .messaging
                .select_file_menu
                .name_scroll_y_step(),
            1
        );
        assert_eq!(state.game_state.messaging.select_file_menu.choice(1), 1);
    }

    #[test]
    fn name_entry_vertical_scroll_down_released_settles_on_next_row() {
        let mut state = ZeldaState::new();
        state.set_select_file_name_row(0);
        state.set_select_file_name_cursor_y(0x83);
        state.follower_link_state_mut().set_joypad1h_last(0x04);

        state.name_file_check_for_scroll_input_y();
        state.follower_link_state_mut().set_joypad1h_last(0);

        for _ in 0..9 {
            state.name_file_do_the_naming();
        }

        assert_eq!(state.game_state.messaging.select_file_menu.name_row(), 1);
        assert_eq!(
            state.game_state.messaging.select_file_menu.name_cursor_y(),
            0x93
        );
        assert_eq!(
            state
                .game_state
                .messaging
                .select_file_menu
                .name_scroll_y_step(),
            0
        );
    }
}
