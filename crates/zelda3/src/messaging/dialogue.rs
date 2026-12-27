//! VWF dialogue renderer, text command decoding, choice menus, and save-select prompt.

use super::*;
use crate::dialogue_ir::{
    TEXT_CMD_1, TEXT_CMD_2, TEXT_CMD_3, TEXT_CMD_CHOOSE,
    TEXT_CMD_CHOOSE2, TEXT_CMD_CHOOSE3, TEXT_CMD_COLOR, TEXT_CMD_END_MESSAGE,
    TEXT_CMD_IS_LETTER, TEXT_CMD_ITEM, TEXT_CMD_NAME, TEXT_CMD_NEXT_PIC,
    TEXT_CMD_NUMBER, TEXT_CMD_POSITION, TEXT_CMD_SCROLL, TEXT_CMD_SCROLL_SPD,
    TEXT_CMD_SELCHG, TEXT_CMD_SOUND, TEXT_CMD_SPEED, TEXT_CMD_WAIT,
    TEXT_CMD_WAITKEY, TEXT_CMD_WINDOW,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum DialogueStep {
    Stay,
    Advance,
    AdvanceImmediately,
}

impl ZeldaState {
    pub(in crate::zelda_rtl) fn render_text(&mut self) {
        match self.game_state.messaging.runtime.module() {
            0 => self.text_initialize(),
            1 => self.text_render(),
            2 => self.render_text_post_death_save_options(),
            _ => {}
        }
    }

    /// ROM: `RenderText_PostDeathSaveOptions`
    pub(in crate::zelda_rtl) fn render_text_post_death_save_options(&mut self) {
        self.game_state.messaging.dialogue_message_index.set_value(3);
        self.text_initialize_init_module_state_loop();
        self.messaging_state_mut().set_text_msgbox_topleft(0x61e8);
        self.messaging_state_mut().set_text_render_state(2);
        for _ in 0..5 {
            self.text_render();
        }
    }

    /// ROM: `Text_Initialize`
    pub(in crate::zelda_rtl) fn text_initialize(&mut self) {
        if self.game_state.frame.main_module == 20 {
            self.reset_hud_palettes_4_and_5();
        }
        self.attract_decompress_story_gfx();
        self.text_initialize_init_module_state_loop();
    }

    /// ROM: `Text_Initialize_initModuleStateLoop`
    pub(in crate::zelda_rtl) fn text_initialize_init_module_state_loop(&mut self) {
        self.clear_bg3_vwf_glyph_runs();
        for (i, &byte) in TEXT_INITIALIZATION_DATA.iter().enumerate() {
            self.messaging_state_mut()
                .initialize_msgbox_byte(i as u8, byte);
        }
        self.text_init_vwf_state();

        let link_y = self.game_state.player.follower_link.y();
        let scroll_y = self.game_state.display.ppu_scroll_copy.bg2_v_copy2();
        let pos_idx = usize::from(link_y.wrapping_sub(scroll_y) < 0x78);
        self.messaging_state_mut()
            .set_text_msgbox_topleft(TEXT_POSITIONS[pos_idx]);
        self.messaging_state_mut()
            .set_text_tilemap_cur((0x387f & 0xff00) | 0x0180);

        self.text_load_character_buffer();

        // Clear the VWF message render buffer (0x000..0x7e0 = 1008 words).
        self.fill_messaging_render_buffer_word_range(0, 0x7e0 / 2, 0);
        self.messaging_state_mut().clear_dialogue_msg_read_pos();
        self.set_pending_nmi_subroutine(2);
        self.set_core_update_disable_flag(2);
    }

    /// ROM: `Text_InitVwfState`
    pub(in crate::zelda_rtl) fn text_init_vwf_state(&mut self) {
        self.set_vwf_current_line(0);
        self.clear_vwf_next_line_request();
        self.clear_vwf_glyph_cursor();
        self.set_vwf_line_render_offset(0);
    }

    pub(super) fn text_decode_cmd(&self, a: u8, next: Option<u8>) -> (u8, u8, bool) {
        let decoded = crate::dialogue_ir::decode_dialogue_byte(self.dialogue_flags, a, next);
        (decoded.param, decoded.command, decoded.multibyte)
    }

    /// ROM: `Text_LoadCharacterBuffer`
    pub(in crate::zelda_rtl) fn text_load_character_buffer(&mut self) {
        let Some(dialogue_blk) = self.asset_memblk(94, self.dialogue_blk_index) else {
            return;
        };
        let dictionary = find_index_in_memblk(dialogue_blk, 0).ptr.to_vec();
        let dialogue = find_index_in_memblk(dialogue_blk, 1).ptr.to_vec();
        let text_index = self.game_state.messaging.dialogue_message_index.value() as usize;
        let text_str = find_index_in_memblk(MemBlk { ptr: &dialogue }, text_index)
            .ptr
            .to_vec();

        let mut src = 0usize;
        let mut decoded = Vec::new();
        // C's Text_WritePlayerName writes all 6 name chars (including trailing 0x59 blanks)
        // to the buffer, then returns a pointer advanced by only the effective length
        // (trimming trailing blanks). Subsequent text overwrites from effective_len onward,
        // leaving any blanks beyond that position in the buffer. Track each NAME command's
        // full 6-byte end so any trailing blanks not overwritten by later text are preserved.
        let mut name_full_ends = Vec::new();
        while src < text_str.len() {
            let c = text_str[src];
            src += 1;
            if c >= TEXT_DICT_BASE {
                let blk = find_index_in_memblk(
                    MemBlk { ptr: &dictionary },
                    (c - TEXT_DICT_BASE) as usize,
                );
                decoded.extend_from_slice(blk.ptr);
                continue;
            }
            let (param, cmd, multibyte) = self.text_decode_cmd(c, text_str.get(src).copied());
            match cmd {
                TEXT_CMD_NAME => {
                    let mut name = Vec::with_capacity(6);
                    let effective_len = self.text_write_player_name_vec_full(&mut name);
                    let full_end = decoded.len() + 6;
                    decoded.extend_from_slice(&name[..effective_len]);
                    name_full_ends.push(full_end);
                }
                TEXT_CMD_WINDOW => self.messaging_state_mut().set_text_render_state(param),
                TEXT_CMD_NUMBER => {
                    let v = self
                        .game_state
                        .messaging
                        .dialogue_number
                        .packed_digits((param >> 1) as usize);
                    decoded.push(0x34 + if param & 1 != 0 { v >> 4 } else { v & 0x0f });
                }
                TEXT_CMD_POSITION => {
                    self.messaging_state_mut()
                        .set_text_msgbox_topleft(TEXT_POSITIONS[param as usize & 1]);
                }
                TEXT_CMD_COLOR => {
                    self.messaging_state_mut().set_text_tilemap_cur(((0x387f & 0xe300) | 0x180) | (((param as u16) << 10) & 0x3c00));
                }
                _ => {
                    decoded.push(c);
                    if multibyte {
                        if let Some(next) = text_str.get(src) {
                            decoded.push(*next);
                        }
                    }
                }
            }
            if multibyte {
                src += 1;
            }
        }
        let output_cursor = decoded.len();
        decoded.push(0x7f);
        for full_end in name_full_ends {
            let leftover = full_end.saturating_sub(decoded.len());
            decoded.extend(std::iter::repeat_n(0x59, leftover));
        }
        self.messaging_text_mut().load_decoded_dialogue(&decoded);
        self.messaging_state_mut()
            .set_dialogue_msg_read_pos(output_cursor as u16);
    }

    pub(super) fn reset_choice_text_cursors(&mut self) {
        self.messaging_state_mut().clear_dialogue_msg_read_pos();
    }

    /// Build the 6-char player name buffer from SRAM (all 6 entries, including trailing 0x59
    /// blanks). Returns the effective length (trailing blanks trimmed) so the caller can
    /// replicate C's behaviour: C writes all 6 chars at p[0..6] then returns p+effective_len.
    pub(super) fn text_write_player_name_vec_full(&self, decoded: &mut Vec<u8>) -> usize {
        let slot = self.selected_save_slot_byte();
        let offs = (((slot >> 1) as isize) - 1) * 0x500;
        let start = 0x3d9isize + offs;
        let mut name = [0u8; 6];
        for (i, ch) in name.iter_mut().enumerate() {
            let p = start + (i as isize) * 2;
            let a = if p >= 0 && (p as usize) + 1 < self.sram.len() {
                read_le_u16(&self.sram, p as usize)
            } else {
                0
            };
            *ch = self.text_filter_player_name_characters((a & 0x0f | (a >> 1) & 0xf0) as u8);
        }
        decoded.extend_from_slice(&name);
        let mut effective_len = name.len();
        while effective_len != 0 && name[effective_len - 1] == 0x59 {
            effective_len -= 1;
        }
        effective_len
    }

    pub(crate) fn text_write_player_name_vec(&self, decoded: &mut Vec<u8>) {
        let slot = self.selected_save_slot_byte();
        let offs = (((slot >> 1) as isize) - 1) * 0x500;
        let start = 0x3d9isize + offs;
        let mut name = [0u8; 6];
        for (i, ch) in name.iter_mut().enumerate() {
            let p = start + (i as isize) * 2;
            let a = if p >= 0 && (p as usize) + 1 < self.sram.len() {
                read_le_u16(&self.sram, p as usize)
            } else {
                0
            };
            *ch = self.text_filter_player_name_characters((a & 0x0f | (a >> 1) & 0xf0) as u8);
        }
        let mut len = name.len();
        while len != 0 && name[len - 1] == 0x59 {
            len -= 1;
        }
        decoded.extend_from_slice(&name[..len]);
    }

    /// ROM: `Text_FilterPlayerNameCharacters`
    pub(in crate::zelda_rtl) fn text_filter_player_name_characters(&self, mut a: u8) -> u8 {
        if a >= 0x5f {
            if a >= 0x76 {
                a = a.wrapping_sub(0x42);
            } else if a == 0x5f {
                a = 8;
            } else if a == 0x60 {
                a = 0x22;
            } else if a == 0x61 {
                a = 0x3e;
            }
        }
        a
    }

    /// ROM: `Text_Render`
    pub(in crate::zelda_rtl) fn text_render(&mut self) {
        match self.game_state.messaging.runtime.text_render_state() {
            0 => self.render_text_draw_border(),
            1 => self.render_text_draw_border_incremental(),
            2 => self.render_text_draw_character_tilemap(),
            3 => self.render_text_draw_message_characters_and_complete_call(),
            4 => self.render_text_draw_finish(),
            _ => {}
        }
    }

    /// ROM: `RenderText_Draw_Border`
    pub(in crate::zelda_rtl) fn render_text_draw_border(&mut self) {
        self.render_text_draw_border_initialize();
        let mut d = self.render_text_draw_border_row(0x1002, 0);
        for _ in 0..6 {
            d = self.render_text_draw_border_row(d, 6);
        }
        self.render_text_draw_border_row(d, 12);
        self.set_bg_vram_load_mode(1);
        self.messaging_state_mut().set_text_render_state(2);
    }

    /// ROM: `RenderText_Draw_BorderIncremental`
    pub(in crate::zelda_rtl) fn render_text_draw_border_incremental(&mut self) {
        self.set_bg_vram_load_mode(1);
        let mut a = self.game_state.messaging.runtime.text_incremental_state();
        let d = 0x1002;
        if a != 0 {
            a = if a < 7 { 1 } else { 2 };
        }
        match a {
            0 => {
                self.render_text_draw_border_initialize();
                self.render_text_draw_border_row(d, 0);
                self.messaging_state_mut()
                    .increment_text_incremental_state();
            }
            1 => {
                self.render_text_draw_border_row(d, 6);
                self.messaging_state_mut()
                    .increment_text_incremental_state();
            }
            2 => {
                self.messaging_state_mut().set_text_render_state(2);
                self.render_text_draw_border_row(d, 12);
                self.messaging_state_mut()
                    .increment_text_incremental_state();
            }
            _ => {}
        }
    }

    /// ROM: `RenderText_Draw_CharacterTilemap`
    pub(in crate::zelda_rtl) fn render_text_draw_character_tilemap(&mut self) {
        self.text_build_character_tilemap();
    }

    /// ROM: `RenderText_Draw_MessageCharacters`
    pub(in crate::zelda_rtl) fn render_text_draw_message_characters_and_complete_call(&mut self) {
        self.render_text_draw_message_characters();
        self.finish_dialogue_character_render_call();
    }

    pub(in crate::zelda_rtl) fn finish_dialogue_character_render_call(&mut self) {
        self.set_pending_nmi_subroutine(2);
        self.set_core_update_disable_flag(2);
    }

    pub(super) fn render_text_draw_message_characters(&mut self) {
        loop {
            let read_pos = self.game_state.messaging.runtime.dialogue_msg_read_pos() as usize;
            let c = self.game_state.messaging.decoded_text.byte(read_pos);
            let (param, cmd, multibyte) = self.text_decode_cmd(
                c,
                self.game_state.messaging.decoded_text.next_byte(read_pos),
            );
            let step = self.execute_dialogue_command(cmd, param, read_pos as u16);
            if step == DialogueStep::Stay {
                break;
            }
            self.messaging_state_mut().set_dialogue_msg_read_pos(
                (read_pos as u16).wrapping_add(1 + u16::from(multibyte)),
            );
            if step != DialogueStep::AdvanceImmediately {
                break;
            }
        }
    }

    fn execute_dialogue_command(&mut self, cmd: u8, param: u8, read_pos: u16) -> DialogueStep {
        match cmd {
            TEXT_CMD_IS_LETTER => {
                let speed = self.game_state.messaging.runtime.vwf_line_speed_cur();
                if speed >= 2 {
                    self.messaging_state_mut().decrement_vwf_line_speed_cur();
                    return DialogueStep::Stay;
                }
                self.render_vwf_glyph(param, read_pos);
                if speed == 0 {
                    return DialogueStep::AdvanceImmediately;
                }
            }
            TEXT_CMD_NEXT_PIC => {
                if self.game_state.frame.main_module == 20 {
                    self.palette_filter_history();
                    if self.game_state.display.palette_filter.countdown() != 0 {
                        return DialogueStep::Stay;
                    }
                }
            }
            TEXT_CMD_SCROLL_SPD => self.messaging_state_mut().set_dialogue_scroll_speed(param),
            TEXT_CMD_SCROLL => return self.start_dialogue_scroll_group(),
            TEXT_CMD_1 | TEXT_CMD_2 | TEXT_CMD_3 => {
                self.set_vwf_current_line(VWF_ROW_POSITIONS[usize::from(cmd - TEXT_CMD_1)]);
                self.request_vwf_next_line(1);
            }
            TEXT_CMD_WAIT => return self.step_dialogue_wait(param),
            TEXT_CMD_SOUND => self.set_sound_effect_2(param),
            TEXT_CMD_SPEED => {
                self.messaging_state_mut().set_vwf_line_speed(param);
                self.messaging_state_mut().set_vwf_line_speed_cur(param);
            }
            TEXT_CMD_WAITKEY | TEXT_CMD_END_MESSAGE => {
                return self.step_dialogue_prompt(cmd == TEXT_CMD_END_MESSAGE);
            }
            // Choice handlers manage their own cursor and can replace the message.
            TEXT_CMD_CHOOSE => {
                self.render_text_draw_choose2_low_or3();
                return DialogueStep::Stay;
            }
            TEXT_CMD_ITEM => {
                self.render_text_draw_choose_item();
                return DialogueStep::Stay;
            }
            TEXT_CMD_SELCHG => {
                self.render_text_draw_choose2_hi_or3();
                return DialogueStep::Stay;
            }
            TEXT_CMD_CHOOSE3 => {
                self.render_text_draw_choose3();
                return DialogueStep::Stay;
            }
            TEXT_CMD_CHOOSE2 => {
                self.render_text_draw_choose1_or2();
                return DialogueStep::Stay;
            }
            _ => panic!("unsupported dialogue command {cmd} parameter {param}"),
        }
        DialogueStep::Advance
    }

    fn start_dialogue_scroll_group(&mut self) -> DialogueStep {
        let rows = u16::from(self.game_state.messaging.runtime.dialogue_scroll_speed()) + 1;
        let pixels = if rows == 5 {
            self.pacing.begin_dialogue_scroll()
        } else {
            rows
        };
        if !self.render_text_scroll_pixels(pixels) {
            return DialogueStep::Stay;
        }
        if rows == 5 {
            self.pacing.clear_dialogue_scroll();
        }
        DialogueStep::Advance
    }

    fn step_dialogue_wait(&mut self, duration: u8) -> DialogueStep {
        let skip = self.game_state.player.follower_link.joypad1l_last() & 0x80 != 0;
        let remaining = self.game_state.messaging.runtime.text_wait_countdown();
        if skip || remaining == 1 {
            self.messaging_state_mut().clear_text_wait_countdown();
            return DialogueStep::Advance;
        }
        let frames = if remaining == 0 {
            TEXT_WAIT_DURATIONS[usize::from(duration)]
        } else {
            remaining
        };
        self.messaging_state_mut().set_text_wait_countdown(frames - 1);
        DialogueStep::Stay
    }

    fn step_dialogue_prompt(&mut self, end_message: bool) -> DialogueStep {
        if self.game_state.messaging.runtime.text_wait_countdown2() != 0 {
            self.messaging_state_mut().decrement_text_wait_countdown2();
            if self.game_state.messaging.runtime.text_wait_countdown2() == 1 {
                self.set_sound_effect_2(36);
            }
            return DialogueStep::Stay;
        }
        let input = &self.game_state.player.follower_link;
        let pressed = input.filtered_joypad_h() | input.filtered_joypad_l();
        let accepted = if end_message { 0xff } else { 0xc0 };
        if pressed & accepted == 0 {
            return DialogueStep::Stay;
        }
        self.messaging_state_mut().set_text_wait_countdown2(28);
        if end_message {
            self.messaging_state_mut().set_text_render_state(4);
            DialogueStep::Stay
        } else {
            DialogueStep::Advance
        }
    }

    /// ROM: `RenderText_Draw_Finish`
    pub(in crate::zelda_rtl) fn render_text_draw_finish(&mut self) {
        self.render_text_draw_border_initialize();
        let top_left = self.game_state.messaging.runtime.text_msgbox_topleft_copy();
        self.write_vram_upload_buffer_word(0, top_left.swap_bytes());
        self.write_vram_upload_buffer_word(2, 0x2e42);
        self.write_vram_upload_buffer_word(4, 0x387f);
        self.write_vram_upload_buffer_word(6, 0xffff);
        self.set_bg_vram_load_mode(1);
        self.messaging_state_mut().clear_module();
        self.set_submodule(0);
        let saved_module = self.game_state.frame.saved_module_for_menu;
        self.set_main_module(saved_module);
    }

    pub(super) fn render_vwf_glyph(&mut self, c: u8, dialogue_offset: u16) {
        if c != 0x59 {
            self.set_sound_effect_2(12);
        }
        let speed = self.game_state.messaging.runtime.vwf_line_speed();
        self.messaging_state_mut().set_vwf_line_speed_cur(speed);
        if self.game_state.messaging.vwf_render.next_line_requested() != 0 {
            let line = (self.game_state.messaging.vwf_render.current_line() >> 1) as usize;
            self.set_vwf_line_render_offset(VWF_RENDER_CHARACTER_RENDER_POS[line]);
            self.set_vwf_glyph_cursor(VWF_RENDER_CHARACTER_LINE_POSITIONS[line]);
            self.clear_vwf_next_line_request();
        }
        let Some(dialogue_font) = self.asset_memblk(95, self.dialogue_font_blk_index) else {
            return;
        };
        let font_data = find_index_in_memblk(dialogue_font, 0).ptr.to_vec();
        let widths = find_index_in_memblk(dialogue_font, 1).ptr.to_vec();
        let width = widths.get(c as usize).copied().unwrap_or(0);
        assert!(width <= 8);

        let i = self.game_state.messaging.vwf_render.glyph_cursor_usize();
        let arrval = self.vwf_glyph_advance_prefix_sum(i);
        self.set_vwf_next_glyph_advance_prefix_sum(i, arrval.wrapping_add(width));
        self.increment_vwf_glyph_cursor();

        let r10 = ((c as usize & 0x70) * 2) + (c as usize & 0x0f);
        let r0 = arrval as usize * 2;
        let line_ptr = self.game_state.messaging.vwf_render.line_render_offset() as usize;
        self.record_bg3_vwf_glyph_run(c, arrval, line_ptr, width, dialogue_offset);
        self.messaging_vwf_render_half(&font_data, r10, r0, line_ptr, width);
        self.messaging_vwf_render_half(&font_data, r10 + 16, r0, line_ptr + 0x150, width);
    }

    pub(super) fn messaging_vwf_render_half(
        &mut self,
        font_data: &[u8],
        r10: usize,
        r0: usize,
        line_ptr: usize,
        width: u8,
    ) {
        let mut src = r10 * 16;
        for i in (0..16).step_by(2) {
            if src + 1 >= font_data.len() {
                return;
            }
            let mut r4 = u16::from_le_bytes([font_data[src], font_data[src + 1]]);
            src += 2;
            let y_base = r0 + line_ptr;
            let mut x = (y_base & 0xff0) + i;
            let mut y = (y_base >> 1) & 7;
            let mut r3 = width;
            while r3 != 0 {
                if r4 & 0x0080 != 0 {
                    self.xor_messaging_render_buffer_mask(x, VWF_RENDER_CHARACTER_SET_MASKS[y]);
                } else {
                    self.clear_messaging_render_buffer_mask(x, VWF_RENDER_CHARACTER_SET_MASKS[y]);
                }
                if r4 & 0x8000 != 0 {
                    self.xor_messaging_render_buffer_mask(x + 1, VWF_RENDER_CHARACTER_SET_MASKS[y]);
                } else {
                    self.clear_messaging_render_buffer_mask(
                        x + 1,
                        VWF_RENDER_CHARACTER_SET_MASKS[y],
                    );
                }
                r4 = (r4 & !0x8080) << 1;
                r3 -= 1;
                y += 1;
                if y == 8 {
                    break;
                }
            }
            x += 16;
            if r4 != 0 {
                self.set_messaging_render_buffer_word_at_byte_offset(x, r4);
            }
        }
    }

    /// ROM: `RenderText_Draw_Choose2LowOr3`
    pub(in crate::zelda_rtl) fn render_text_draw_choose2_low_or3(&mut self) {
        self.render_text_draw_choose2(1);
    }

    /// ROM: `RenderText_Draw_ChooseItem`
    pub(in crate::zelda_rtl) fn render_text_draw_choose_item(&mut self) {
        if self.game_state.messaging.runtime.text_wait_countdown2() != 0 {
            self.messaging_state_mut().decrement_text_wait_countdown2();
            if self.game_state.messaging.runtime.text_wait_countdown2() == 1 {
                self.render_text_find_y_button_item_next();
            }
        } else if (self.game_state.player.follower_link.filtered_joypad_h()
            | self.game_state.player.follower_link.filtered_joypad_l())
            & 0xc0
            != 0
        {
            self.messaging_state_mut().set_text_render_state(4);
        } else {
            if self.game_state.player.follower_link.filtered_joypad_h() & 5 != 0 {
                self.game_state.messaging.multiselect_choice.increment_value();
            } else if self.game_state.player.follower_link.filtered_joypad_h() & 10 != 0 {
                self.game_state.messaging.multiselect_choice.decrement_value();
                self.render_text_find_y_button_item_previous();
                self.render_text_refresh();
                return;
            }
            self.render_text_find_y_button_item_next();
            self.render_text_refresh();
        }
    }

    /// ROM: `RenderText_FindYItem_Previous`
    pub(in crate::zelda_rtl) fn render_text_find_y_button_item_previous(&mut self) {
        loop {
            let mut x = self.multiselect_choice().value();
            if (x as i8) < 0 {
                self.game_state.messaging.multiselect_choice.set_value(31);
                x = 31;
            }
            if x != 15
                && (self.read_wram_byte(LINK_ITEM_BOW + x as usize) != 0
                    || (x == 32 && self.read_wram_byte(LINK_ITEM_BOW + x as usize + 1) != 0))
            {
                break;
            }
            self.game_state.messaging.multiselect_choice.decrement_value();
        }
        self.render_text_draw_selected_y_button_item();
    }

    /// ROM: `RenderText_FindYItem_Next`
    pub(in crate::zelda_rtl) fn render_text_find_y_button_item_next(&mut self) {
        loop {
            let mut x = self.multiselect_choice().value();
            if x >= 32 {
                self.game_state.messaging.multiselect_choice.set_value(0);
                x = 0;
            }
            if x != 15
                && (self.read_wram_byte(LINK_ITEM_BOW + x as usize) != 0
                    || (x == 32 && self.read_wram_byte(LINK_ITEM_BOW + x as usize + 1) != 0))
            {
                break;
            }
            self.game_state.messaging.multiselect_choice.increment_value();
        }
        self.render_text_draw_selected_y_button_item();
    }

    /// ROM: `RenderText_DrawSelectedYItem`
    pub(in crate::zelda_rtl) fn render_text_draw_selected_y_button_item(&mut self) {
        let item = self.multiselect_choice().value();
        let variant = if item == 3 || item == 32 {
            1
        } else {
            self.read_wram_byte(LINK_ITEM_BOW + item as usize) as usize
        };
        let p = self.hud_get_item_box_table(item)[variant];
        self.set_vwf_tile_word_at_byte_offset(0x0c2, p[0]);
        self.set_vwf_tile_word_at_byte_offset(0x0c4, p[1]);
        self.set_vwf_tile_word_at_byte_offset(0x0ec, p[2]);
        self.set_vwf_tile_word_at_byte_offset(0x0ee, p[3]);
    }

    /// ROM: `RenderText_Draw_Choose2HiOr3`
    pub(in crate::zelda_rtl) fn render_text_draw_choose2_hi_or3(&mut self) {
        self.render_text_draw_choose2(11);
    }

    /// ROM: `RenderText_Draw_Choose2`
    pub(super) fn render_text_draw_choose2(&mut self, message_base: u16) {
        if self.game_state.messaging.runtime.text_wait_countdown2() != 0 {
            self.messaging_state_mut().decrement_text_wait_countdown2();
            if self.game_state.messaging.runtime.text_wait_countdown2() == 1 {
                self.set_sound_effect_2(36);
            }
        } else if (self.game_state.player.follower_link.filtered_joypad_h()
            | self.game_state.player.follower_link.filtered_joypad_l())
            & 0xc0
            != 0
        {
            self.set_sound_effect_1(43);
            self.messaging_state_mut().set_text_render_state(4);
        } else if self.game_state.player.follower_link.filtered_joypad_h() & 12 != 0 {
            let t = if self.game_state.player.follower_link.filtered_joypad_h() & 8 != 0 {
                0
            } else {
                1
            };
            if self.multiselect_choice().value() == t {
                return;
            }
            self.game_state.messaging.multiselect_choice.set_value(t);
            self.set_sound_effect_2(32);
            self.game_state.messaging.dialogue_message_index
                .set_value(message_base + u16::from(t));
            self.text_load_character_buffer();
            self.reset_choice_text_cursors();
            self.text_init_vwf_state();
        }
    }

    /// ROM: `RenderText_Draw_Choose3`
    pub(in crate::zelda_rtl) fn render_text_draw_choose3(&mut self) {
        if self.game_state.messaging.runtime.text_wait_countdown2() != 0 {
            self.messaging_state_mut().decrement_text_wait_countdown2();
            if self.game_state.messaging.runtime.text_wait_countdown2() == 1 {
                self.set_sound_effect_2(36);
            }
            return;
        }
        let y = (self.game_state.player.follower_link.filtered_joypad_l() & 0xc0)
            | self.game_state.player.follower_link.filtered_joypad_h();
        if y & 0xd0 != 0 {
            self.set_sound_effect_1(43);
            self.messaging_state_mut().set_text_render_state(4);
        } else if y & 12 != 0 {
            let mut choice = self.multiselect_choice().value();
            choice = if y & 8 != 0 {
                if choice == 0 {
                    2
                } else {
                    choice - 1
                }
            } else if choice == 2 {
                0
            } else {
                choice + 1
            };
            self.game_state.messaging.multiselect_choice.set_value(choice);
            self.set_sound_effect_2(32);
            self.game_state.messaging.dialogue_message_index
                .set_value(u16::from(choice) + 6);
            self.text_load_character_buffer();
            self.reset_choice_text_cursors();
            self.text_init_vwf_state();
        }
    }

    /// ROM: `RenderText_Draw_Choose1Or2`
    pub(in crate::zelda_rtl) fn render_text_draw_choose1_or2(&mut self) {
        if self.game_state.messaging.runtime.text_wait_countdown2() != 0 {
            self.messaging_state_mut().decrement_text_wait_countdown2();
            if self.game_state.messaging.runtime.text_wait_countdown2() == 1 {
                self.set_sound_effect_2(36);
            }
            return;
        }
        let y = (self.game_state.player.follower_link.filtered_joypad_l() & 0xc0)
            | self.game_state.player.follower_link.filtered_joypad_h();
        if y & 0xd0 != 0 {
            self.set_sound_effect_1(43);
            self.messaging_state_mut().set_text_render_state(4);
        } else if y & 12 != 0 {
            let t = if y & 8 != 0 { 0 } else { 1 };
            if self.multiselect_choice().value() == t {
                return;
            }
            self.game_state.messaging.multiselect_choice.set_value(t);
            self.set_sound_effect_2(32);
            self.game_state.messaging.dialogue_message_index
                .set_value(u16::from(t) + 9);
            self.text_load_character_buffer();
            self.reset_choice_text_cursors();
            self.text_init_vwf_state();
        }
    }

    pub(in crate::zelda_rtl) fn render_text_scroll_pixels(&mut self, pixels: u16) -> bool {
        for _ in 0..pixels {
            for i in (0..0x7e0).step_by(16) {
                for j in 0..7 {
                    let value = self
                        .game_state
                        .messaging
                        .render_buffer
                        .word_at_byte_offset(i + (j + 1) * 2);
                    self.set_messaging_render_buffer_word_at_byte_offset(i + j * 2, value);
                }
                let value = self
                    .game_state
                    .messaging
                    .render_buffer
                    .word_at_byte_offset(i + 168 * 2);
                self.set_messaging_render_buffer_word_at_byte_offset(i + 7 * 2, value);
            }
            for column in (0..21).rev() {
                self.set_messaging_render_buffer_word_at_byte_offset(0x69e + column * 16, 0);
            }
            self.scroll_bg3_vwf_glyph_runs_up_one_pixel();
            let source_bank_offset = self
                .game_state.messaging.dialogue_source_offset
                .increment_bank_offset_low_nibble();
            if source_bank_offset & 0x0f == 0 {
                self.set_vwf_current_line(4);
                self.request_vwf_next_line(1);
                return true;
            }
        }
        false
    }

    /// ROM: `RenderText_DrawBorderInitialize`
    pub(in crate::zelda_rtl) fn render_text_draw_border_initialize(&mut self) {
        let top_left = self.game_state.messaging.runtime.text_msgbox_topleft();
        self.messaging_state_mut()
            .set_text_msgbox_topleft_copy(top_left);
    }

    /// ROM: `RenderText_DrawBorderRow`
    pub(in crate::zelda_rtl) fn render_text_draw_border_row(&mut self, mut d: usize, y: usize) -> usize {
        let y = y >> 1;
        let top_left = self.game_state.messaging.runtime.text_msgbox_topleft_copy();
        self.write_vram_upload_absolute_word(d, top_left.swap_bytes());
        d += 2;
        self.messaging_state_mut()
            .set_text_msgbox_topleft_copy(top_left.wrapping_add(0x20));
        self.write_vram_upload_absolute_word(d, 0x2f00);
        d += 2;
        self.write_vram_upload_absolute_word(d, TEXT_BORDER_TILES[y]);
        d += 2;
        for _ in 0..22 {
            self.write_vram_upload_absolute_word(d, TEXT_BORDER_TILES[y + 1]);
            d += 2;
        }
        self.write_vram_upload_absolute_word(d, TEXT_BORDER_TILES[y + 2]);
        d += 2;
        self.write_vram_upload_absolute_word(d, 0xffff);
        d
    }

    /// ROM: `Text_BuildCharacterTilemap`
    pub(in crate::zelda_rtl) fn text_build_character_tilemap(&mut self) {
        let mut tile = self.game_state.messaging.runtime.text_tilemap_cur();
        for i in 0..126 {
            self.set_vwf_tile_word_at_byte_offset(i * 2, tile);
            tile = tile.wrapping_add(1);
        }
        self.messaging_state_mut().set_text_tilemap_cur(tile);
        self.render_text_refresh();
        self.messaging_state_mut().increment_text_render_state();
    }

    /// ROM: `RenderText_Refresh`
    pub(in crate::zelda_rtl) fn render_text_refresh(&mut self) {
        self.render_text_draw_border_initialize();
        let top_left = self
            .game_state
            .messaging
            .runtime
            .text_msgbox_topleft_copy()
            .wrapping_add(0x21);
        self.messaging_state_mut()
            .set_text_msgbox_topleft_copy(top_left);
        let mut d = 0x1002usize;
        let mut s = 0usize; // offset into VWF_TILE_BUFFER
        for _ in 0..6 {
            let row_top_left = self.game_state.messaging.runtime.text_msgbox_topleft_copy();
            self.write_vram_upload_absolute_word(d, row_top_left.swap_bytes());
            d += 2;
            self.messaging_state_mut()
                .set_text_msgbox_topleft_copy(row_top_left.wrapping_add(0x20));
            self.write_vram_upload_absolute_word(d, 0x2900);
            d += 2;
            for _ in 0..21 {
                let tile = self
                    .game_state
                    .messaging
                    .vwf_render
                    .tile_word_at_byte_offset(s);
                self.write_vram_upload_absolute_word(d, tile);
                d += 2;
                s += 2;
            }
        }
        self.write_vram_upload_absolute_word(d, 0xffff);
        self.set_bg_vram_load_mode(1);
    }

    /// ROM: `Text_GenerateMessagePointers`
    pub(in crate::zelda_rtl) fn text_generate_message_pointers(&mut self) {
        let Some(dialogue_blk) = self.asset_memblk(94, self.dialogue_blk_index) else {
            return;
        };
        let dialogue = find_index_in_memblk(dialogue_blk, 1).ptr.to_vec();
        let mut p = 0x1c8000u32;
        for i in 0..398 {
            if i == 359 {
                p = 0x0edf40;
            }
            self.messaging_text_mut().set_dialogue_pointer(i, p);
            let entry = find_index_in_memblk(MemBlk { ptr: &dialogue }, i);
            p = p.wrapping_add(entry.ptr.len() as u32 + 1);
        }
    }

    /// ROM: `Death_PlayerSwoon`
    pub(in crate::zelda_rtl) fn death_player_swoon(&mut self) {
        let mut k = self.game_state.player.follower_link.item_action_step_var() as usize;
        self.follower_link_state_mut()
            .decrement_y_button_action_timer();
        if (self.game_state.player.follower_link.y_button_action_timer() as i8) < 0 {
            k += 1;
            if k == 15 {
                return;
            }
            if k == 14 {
                self.increment_submodule();
            }
            self.follower_link_state_mut()
                .set_item_action_step_var(k as u8);
            self.follower_link_state_mut()
                .set_y_button_action_step(DEATH_ANIM_CTR0[k]);
            self.follower_link_state_mut()
                .set_y_button_action_timer(DEATH_ANIM_CTR1[k]);
        }
        if k != 13 || self.game_state.player.follower_link.visibility_status() == 12 {
            return;
        }
        let y = (self
            .game_state
            .player
            .follower_link
            .y()
            .wrapping_add(16)
            .wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_v_copy2()))
            as u8;
        let x = (self
            .game_state
            .player
            .follower_link
            .x()
            .wrapping_add(7)
            .wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_h_copy2()))
            as u8;
        let flags = DEATH_SPR_FLAGS
            [self.game_state.player.follower_link.lower_level_state() as usize & 1]
            | 2;
        self.set_oam_plain(0x74, x, y, 0xaa, flags, 2);
    }

    /// ROM: `Death_PrepFaint`
    pub(in crate::zelda_rtl) fn death_prep_faint(&mut self) {
        self.follower_link_state_mut().set_facing(2);
        self.follower_link_state_mut().set_faint_animation_active(1);
        self.follower_link_state_mut().clear_item_action_step_var();
        self.follower_link_state_mut().set_y_button_action_step(0);
        self.follower_link_state_mut().set_y_button_action_timer(5);
        {
            let resources = &mut self.game_state.inventory.player_resources;
            resources.set_heart_filler(0);
            resources.set_current_health(0);
        }
        self.link_reset_properties_c();
        self.follower_link_state_mut()
            .clear_somaria_platform_state();
        self.follower_link_state_mut()
            .clear_water_ripple_or_grass_state();
        self.follower_link_state_mut().clear_bunny_mirror();
        self.follower_link_state_mut().clear_defense_flags();
        self.follower_link_state_mut().clear_ancilla_pickup_flag();
        self.follower_link_state_mut().clear_auxiliary_state();
        self.follower_link_state_mut().set_incapacitated_timer(0);
        self.follower_link_state_mut().clear_given_damage();
        self.follower_link_state_mut().clear_transforming();
        self.follower_link_state_mut().set_speed_setting(0);
        self.follower_link_state_mut()
            .clear_transform_poof_need_and_temp_bunny_timer();
        if self.game_state.inventory.items.has_moon_pearl() {
            self.follower_link_state_mut().clear_bunny_body_state();
        }
        if self
            .game_state
            .enhanced_features
            .has(PLAYER_RESET_MISC_BUG_FIXES_FLAG)
        {
            self.load_actual_gear_palettes();
        }
        let sfx = 0x27 | self.link_calculate_sfx_pan();
        self.set_sound_effect_1(sfx);
        for i in 0..4 {
            if self.game_state.inventory.items.bottle(i) == 6 {
                return;
            }
        }
        self.game_state.dungeon.object_tracking
            .clear_changeable_object_index(0);
        self.game_state.dungeon.object_tracking
            .clear_changeable_object_index(1);
    }

    pub(in crate::zelda_rtl) fn display_select_menu(&mut self) {
        self.game_state.messaging.multiselect_choice.save_backup();
        self.game_state.messaging.dialogue_message_index.set_value(0x0186);
        let bak = self.game_state.frame.main_module;
        self.main_show_text_message();
        self.set_main_module(bak);
        self.set_subsubmodule(0);
        self.set_submodule(11);
        self.save_main_module_for_menu();
        self.set_main_module(14);
    }

    pub(in crate::zelda_rtl) fn world_map_load_light_world_map(&mut self) {
        self.world_map_fill_tilemap_with_ef();
        self.set_main_screen_layers(0x11);
        self.set_sub_screen_layers(0);
        self.transfer_mode7_characters();
        self.world_map_setup_hdma();
        self.load_overworld_map_palette();
        self.load_actual_gear_palettes();
        self.increment_cgram_update_flag();
        self.set_pending_nmi_subroutine(7);
        self.set_screen_brightness(0);
        self.increment_core_update_disable_flag();
        self.increment_overworld_map_state();
    }

    pub(in crate::zelda_rtl) fn world_map_fill_tilemap_with_ef(&mut self) {
        for i in 0..0x4000 {
            self.ppu.vram[i] = (self.ppu.vram[i] & 0xff00) | 0x00ef;
        }
    }

    pub(in crate::zelda_rtl) fn transfer_mode7_characters(&mut self) {
        if let Some(gfx) = self.asset_raw(66).map(Vec::from) {
            for (word, gfx) in self.ppu.vram.iter_mut().zip(&gfx).take(0x4000) {
                *word = (*word & 0x00ff) | ((*gfx as u16) << 8);
            }
        }
    }

    pub(in crate::zelda_rtl) fn did_press_button_for_map(&self) -> bool {
        if self
            .game_state
            .inventory
            .save_progress
            .hud_current_item_slot(1)
            != 0
        {
            self.game_state.player.follower_link.filtered_joypad_h() & 0x20 != 0
        } else {
            self.game_state.player.follower_link.filtered_joypad_l() & 0x40 != 0
        }
    }
}
