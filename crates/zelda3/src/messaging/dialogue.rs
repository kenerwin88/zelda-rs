//! VWF dialogue renderer, text command decoding, choice menus, and save-select prompt.

use super::*;
use crate::dialogue_ir::{
    decode_dialogue_byte, DialogueDecodedCommand, TEXT_CMD_1, TEXT_CMD_2, TEXT_CMD_3, TEXT_CMD_CHOOSE,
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

const PLAYER_NAME_SLOTS: usize = 6;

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
        self.messaging_update().text_init_vwf_state();

        let link_y = self.game_state.player.follower_link.y();
        let scroll_y = self.game_state.display.ppu_scroll_copy.bg2_v_copy2();
        let pos_idx = usize::from(link_y.wrapping_sub(scroll_y) < 0x78);
        self.messaging_state_mut()
            .set_text_msgbox_topleft(TEXT_POSITIONS[pos_idx]);
        self.messaging_state_mut()
            .set_text_tilemap_cur((0x387f & 0xff00) | 0x0180);

        self.text_load_character_buffer();

        // Clear the VWF message render buffer (0x000..0x7e0 = 1008 words).
        self.messaging_update()
            .fill_messaging_render_buffer_word_range(0, 0x7e0 / 2, 0);
        self.messaging_state_mut().clear_dialogue_msg_read_pos();
        self.set_pending_nmi_subroutine(2);
        self.set_core_update_disable_flag(2);
    }

    /// ROM: `Text_LoadCharacterBuffer`
    pub(in crate::zelda_rtl) fn text_load_character_buffer(&mut self) {
        let Some(asset) = self.assets.as_ref().and_then(|pack| pack.asset(94)) else {
            return;
        };
        let language = find_index_in_memblk(MemBlk { ptr: asset }, self.dialogue_blk_index);
        let dictionary = find_index_in_memblk(language, 0);
        let messages = find_index_in_memblk(language, 1);
        let index = self.game_state.messaging.dialogue_message_index.value() as usize;
        let text_str = find_index_in_memblk(messages, index).ptr;

        let mut src = 0usize;
        let mut decoded = Vec::with_capacity(text_str.len() + 1);
        // NAME writes six slots but advances only past non-blank text. Since the
        // cursor only moves forward, the last NAME covers any earlier padding.
        let mut name_end = 0;
        while src < text_str.len() {
            let c = text_str[src];
            src += 1;
            if c >= TEXT_DICT_BASE {
                let entry = find_index_in_memblk(dictionary, (c - TEXT_DICT_BASE) as usize);
                decoded.extend_from_slice(entry.ptr);
                continue;
            }
            let DialogueDecodedCommand { param, command, multibyte } =
                decode_dialogue_byte(self.dialogue_flags, c, text_str.get(src).copied());
            match command {
                TEXT_CMD_NAME => {
                    name_end = decoded.len() + PLAYER_NAME_SLOTS;
                    self.text_write_player_name_vec(&mut decoded);
                }
                TEXT_CMD_WINDOW => {
                    NativeMessagingRuntimeBridgeMut::new(&mut self.game_state.messaging, &mut self.ram)
                        .set_text_render_state(param);
                }
                TEXT_CMD_NUMBER => {
                    let v = self
                        .game_state
                        .messaging
                        .dialogue_number
                        .packed_digits((param >> 1) as usize);
                    decoded.push(0x34 + if param & 1 != 0 { v >> 4 } else { v & 0x0f });
                }
                TEXT_CMD_POSITION => {
                    NativeMessagingRuntimeBridgeMut::new(&mut self.game_state.messaging, &mut self.ram)
                        .set_text_msgbox_topleft(TEXT_POSITIONS[param as usize & 1]);
                }
                TEXT_CMD_COLOR => {
                    let color = (u16::from(param) << 10) & 0x3c00;
                    NativeMessagingRuntimeBridgeMut::new(&mut self.game_state.messaging, &mut self.ram)
                        .set_text_tilemap_cur((0x387f & 0xe300) | 0x180 | color);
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
        decoded.resize(decoded.len().max(name_end), 0x59);
        self.messaging_text_mut().load_decoded_dialogue(&decoded);
        self.messaging_state_mut()
            .set_dialogue_msg_read_pos(output_cursor as u16);
    }

    pub(super) fn reset_choice_text_cursors(&mut self) {
        self.messaging_state_mut().clear_dialogue_msg_read_pos();
    }

    pub(crate) fn text_write_player_name_vec(&self, decoded: &mut Vec<u8>) {
        let slot = self.selected_save_slot_byte();
        let offs = (((slot >> 1) as isize) - 1) * 0x500;
        let start = 0x3d9isize + offs;
        let mut name = [0u8; PLAYER_NAME_SLOTS];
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
        self.display_update().set_bg_vram_load_mode(1);
        self.messaging_state_mut().set_text_render_state(2);
    }

    /// ROM: `RenderText_Draw_BorderIncremental`
    pub(in crate::zelda_rtl) fn render_text_draw_border_incremental(&mut self) {
        self.display_update().set_bg_vram_load_mode(1);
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
            let command = decode_dialogue_byte(
                self.dialogue_flags,
                c,
                self.game_state.messaging.decoded_text.next_byte(read_pos),
            );
            let step = self.execute_dialogue_command(command.command, command.param, read_pos as u16);
            if step == DialogueStep::Stay {
                break;
            }
            self.messaging_state_mut().set_dialogue_msg_read_pos(
                (read_pos as u16).wrapping_add(1 + u16::from(command.multibyte)),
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
                    self.game_state.messaging.runtime.vwf_line_speed_cur = speed - 1;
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
                self.messaging_update()
                    .set_vwf_current_line(VWF_ROW_POSITIONS[usize::from(cmd - TEXT_CMD_1)]);
                self.request_vwf_next_line(1);
            }
            TEXT_CMD_WAIT => {
                let skip = self.game_state.player.follower_link.joypad1l_last() & 0x80 != 0;
                return self.game_state.messaging.step_dialogue_wait(param, skip);
            }
            TEXT_CMD_SOUND => self.signals_mut().set_sound_effect_2(param),
            TEXT_CMD_SPEED => {
                let runtime = &mut self.game_state.messaging.runtime;
                runtime.vwf_line_speed = param;
                runtime.vwf_line_speed_cur = param;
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

    fn tick_prompt_delay(&mut self, on_one: fn(&mut Self)) -> bool {
        match self.game_state.messaging.tick_prompt_delay() {
            PromptDelay::Ready => return false,
            PromptDelay::Cue => on_one(self),
            PromptDelay::Waiting => {}
        }
        true
    }

    fn prompt_input_blocked(&mut self) -> bool {
        self.tick_prompt_delay(|state| state.signals_mut().set_sound_effect_2(36))
    }

    fn step_dialogue_prompt(&mut self, end_message: bool) -> DialogueStep {
        if self.prompt_input_blocked() {
            return DialogueStep::Stay;
        }
        let input = &self.game_state.player.follower_link;
        let pressed = input.filtered_joypad_h() | input.filtered_joypad_l();
        let accepted = if end_message { 0xff } else { 0xc0 };
        if pressed & accepted == 0 {
            return DialogueStep::Stay;
        }
        self.game_state.messaging.runtime.text_wait_countdown2 = 28;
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
        self.display_update()
            .write_vram_upload_buffer_word(0, top_left.swap_bytes());
        self.display_update()
            .write_vram_upload_buffer_word(2, 0x2e42);
        self.display_update()
            .write_vram_upload_buffer_word(4, 0x387f);
        self.display_update()
            .write_vram_upload_buffer_word(6, 0xffff);
        self.display_update().set_bg_vram_load_mode(1);
        self.messaging_state_mut().clear_module();
        self.frame_mut().set_submodule(0);
        let saved_module = self.game_state.frame.saved_module_for_menu;
        self.frame_mut().set_main_module(saved_module);
    }

    pub(super) fn render_vwf_glyph(&mut self, c: u8, dialogue_offset: u16) {
        if c != 0x59 {
            self.signals_mut().set_sound_effect_2(12);
        }
        let speed = self.game_state.messaging.runtime.vwf_line_speed();
        self.game_state.messaging.runtime.vwf_line_speed_cur = speed;
        if self.game_state.messaging.vwf_render.next_line_requested() != 0 {
            let line = (self.game_state.messaging.vwf_render.current_line() >> 1) as usize;
            self.messaging_update()
                .set_vwf_line_render_offset(VWF_RENDER_CHARACTER_RENDER_POS[line]);
            self.set_vwf_glyph_cursor(VWF_RENDER_CHARACTER_LINE_POSITIONS[line]);
            self.messaging_update().clear_vwf_next_line_request();
        }
        let Some(dialogue_font) = self.asset_memblk(95, self.dialogue_font_blk_index) else {
            return;
        };
        let font = find_index_in_memblk(dialogue_font, 0).ptr;
        let widths = find_index_in_memblk(dialogue_font, 1).ptr;
        let width = widths.get(usize::from(c)).copied().unwrap_or(0);
        assert!(width <= 8);

        // Each row of 16 characters occupies two rows of tiles in the font.
        let top = usize::from(c & 0x70) * 2 + usize::from(c & 0x0f);
        let halves = [top, top + 16].map(|tile| font_tile_rows(font, tile));

        let cursor = self.game_state.messaging.vwf_render.glyph_cursor_usize();
        let advance = self.vwf_glyph_advance_prefix_sum(cursor);
        self.set_vwf_next_glyph_advance_prefix_sum(cursor, advance.wrapping_add(width));
        self.increment_vwf_glyph_cursor();

        let line = usize::from(self.game_state.messaging.vwf_render.line_render_offset());
        self.record_bg3_vwf_glyph_run(c, advance, line, width, dialogue_offset);
        self.messaging_render_buffer_mut().draw(|buffer| {
            let start = line + usize::from(advance) * 2;
            draw_font_tile(buffer, halves[0], start, width);
            draw_font_tile(buffer, halves[1], start + 0x150, width);
        });
    }

    /// ROM: `RenderText_Draw_Choose2LowOr3`
    pub(in crate::zelda_rtl) fn render_text_draw_choose2_low_or3(&mut self) {
        self.render_text_draw_choose2(1);
    }

    /// ROM: `RenderText_Draw_ChooseItem`
    pub(in crate::zelda_rtl) fn render_text_draw_choose_item(&mut self) {
        if self.tick_prompt_delay(Self::render_text_find_y_button_item_next) {
            return;
        }
        if (self.game_state.player.follower_link.filtered_joypad_h()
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
            let mut x = self.game_state.messaging.multiselect_choice().value();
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
            let mut x = self.game_state.messaging.multiselect_choice().value();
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
        let item = self.game_state.messaging.multiselect_choice().value();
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
        if self.prompt_input_blocked() {
            return;
        }
        if (self.game_state.player.follower_link.filtered_joypad_h()
            | self.game_state.player.follower_link.filtered_joypad_l())
            & 0xc0
            != 0
        {
            self.signals_mut().set_sound_effect_1(43);
            self.messaging_state_mut().set_text_render_state(4);
        } else if self.game_state.player.follower_link.filtered_joypad_h() & 12 != 0 {
            let t = if self.game_state.player.follower_link.filtered_joypad_h() & 8 != 0 {
                0
            } else {
                1
            };
            if self.game_state.messaging.multiselect_choice().value() == t {
                return;
            }
            self.game_state.messaging.multiselect_choice.set_value(t);
            self.signals_mut().set_sound_effect_2(32);
            self.game_state.messaging.dialogue_message_index
                .set_value(message_base + u16::from(t));
            self.text_load_character_buffer();
            self.reset_choice_text_cursors();
            self.messaging_update().text_init_vwf_state();
        }
    }

    /// ROM: `RenderText_Draw_Choose3`
    pub(in crate::zelda_rtl) fn render_text_draw_choose3(&mut self) {
        if self.prompt_input_blocked() {
            return;
        }
        let y = (self.game_state.player.follower_link.filtered_joypad_l() & 0xc0)
            | self.game_state.player.follower_link.filtered_joypad_h();
        if y & 0xd0 != 0 {
            self.signals_mut().set_sound_effect_1(43);
            self.messaging_state_mut().set_text_render_state(4);
        } else if y & 12 != 0 {
            let mut choice = self.game_state.messaging.multiselect_choice().value();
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
            self.signals_mut().set_sound_effect_2(32);
            self.game_state.messaging.dialogue_message_index
                .set_value(u16::from(choice) + 6);
            self.text_load_character_buffer();
            self.reset_choice_text_cursors();
            self.messaging_update().text_init_vwf_state();
        }
    }

    /// ROM: `RenderText_Draw_Choose1Or2`
    pub(in crate::zelda_rtl) fn render_text_draw_choose1_or2(&mut self) {
        if self.prompt_input_blocked() {
            return;
        }
        let y = (self.game_state.player.follower_link.filtered_joypad_l() & 0xc0)
            | self.game_state.player.follower_link.filtered_joypad_h();
        if y & 0xd0 != 0 {
            self.signals_mut().set_sound_effect_1(43);
            self.messaging_state_mut().set_text_render_state(4);
        } else if y & 12 != 0 {
            let t = if y & 8 != 0 { 0 } else { 1 };
            if self.game_state.messaging.multiselect_choice().value() == t {
                return;
            }
            self.game_state.messaging.multiselect_choice.set_value(t);
            self.signals_mut().set_sound_effect_2(32);
            self.game_state.messaging.dialogue_message_index
                .set_value(u16::from(t) + 9);
            self.text_load_character_buffer();
            self.reset_choice_text_cursors();
            self.messaging_update().text_init_vwf_state();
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
                    self.messaging_update()
                        .set_messaging_render_buffer_word_at_byte_offset(i + j * 2, value);
                }
                let value = self
                    .game_state
                    .messaging
                    .render_buffer
                    .word_at_byte_offset(i + 168 * 2);
                self.messaging_update()
                    .set_messaging_render_buffer_word_at_byte_offset(i + 7 * 2, value);
            }
            for column in (0..21).rev() {
                self.messaging_update()
                    .set_messaging_render_buffer_word_at_byte_offset(0x69e + column * 16, 0);
            }
            self.scroll_bg3_vwf_glyph_runs_up_one_pixel();
            let source_bank_offset = self
                .game_state.messaging.dialogue_source_offset
                .increment_bank_offset_low_nibble();
            if source_bank_offset & 0x0f == 0 {
                self.messaging_update().set_vwf_current_line(4);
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
        self.display_update()
            .write_vram_upload_absolute_word(d, top_left.swap_bytes());
        d += 2;
        self.messaging_state_mut()
            .set_text_msgbox_topleft_copy(top_left.wrapping_add(0x20));
        self.display_update()
            .write_vram_upload_absolute_word(d, 0x2f00);
        d += 2;
        self.display_update()
            .write_vram_upload_absolute_word(d, TEXT_BORDER_TILES[y]);
        d += 2;
        for _ in 0..22 {
            self.display_update()
                .write_vram_upload_absolute_word(d, TEXT_BORDER_TILES[y + 1]);
            d += 2;
        }
        self.display_update()
            .write_vram_upload_absolute_word(d, TEXT_BORDER_TILES[y + 2]);
        d += 2;
        self.display_update()
            .write_vram_upload_absolute_word(d, 0xffff);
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
            self.display_update()
                .write_vram_upload_absolute_word(d, row_top_left.swap_bytes());
            d += 2;
            self.messaging_state_mut()
                .set_text_msgbox_topleft_copy(row_top_left.wrapping_add(0x20));
            self.display_update()
                .write_vram_upload_absolute_word(d, 0x2900);
            d += 2;
            for _ in 0..21 {
                let tile = self
                    .game_state
                    .messaging
                    .vwf_render
                    .tile_word_at_byte_offset(s);
                self.display_update()
                    .write_vram_upload_absolute_word(d, tile);
                d += 2;
                s += 2;
            }
        }
        self.display_update()
            .write_vram_upload_absolute_word(d, 0xffff);
        self.display_update().set_bg_vram_load_mode(1);
    }

    /// ROM: `Text_GenerateMessagePointers`
    pub(in crate::zelda_rtl) fn text_generate_message_pointers(&mut self) {
        let Some(dialogue_blk) = self.asset_memblk(94, self.dialogue_blk_index) else {
            return;
        };
        let messages = find_index_in_memblk(dialogue_blk, 1);
        let pointers = dialogue_pointers(|index| find_index_in_memblk(messages, index).ptr.len());
        self.messaging_text_mut().set_dialogue_pointers(pointers);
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
                self.frame_mut().increment_submodule();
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
        self.oam_update().set_oam_plain(0x74, x, y, 0xaa, flags, 2);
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
        self.signals_mut().set_sound_effect_1(sfx);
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
        self.frame_mut().set_main_module(bak);
        self.frame_mut().set_subsubmodule(0);
        self.frame_mut().set_submodule(11);
        self.frame_mut().save_main_module_for_menu();
        self.frame_mut().set_main_module(14);
    }

    pub(in crate::zelda_rtl) fn world_map_load_light_world_map(&mut self) {
        self.world_map_fill_tilemap_with_ef();
        self.set_main_screen_layers(0x11);
        self.display_update().set_sub_screen_layers(0);
        self.transfer_mode7_characters();
        self.world_map_setup_hdma();
        self.load_overworld_map_palette();
        self.load_actual_gear_palettes();
        self.signals_mut().increment_cgram_update_flag();
        self.set_pending_nmi_subroutine(7);
        self.set_screen_brightness(0);
        self.increment_core_update_disable_flag();
        self.overworld_mut().map_ui.increment_map_state();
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

fn dialogue_pointers<const N: usize>(message_len: impl Fn(usize) -> usize) -> [u32; N] {
    let mut address = 0x1c8000u32;
    std::array::from_fn(|index| {
        // Message 359 starts a separate ROM bank.
        if index == 359 {
            address = 0x0edf40;
        }
        let start = address;
        address = address.wrapping_add(message_len(index) as u32 + 1); // Include terminator.
        start
    })
}

#[test]
fn dialogue_pointers_include_terminators_and_restart_at_the_bank_boundary() {
    let pointers: [u32; 361] = dialogue_pointers(|index| if index == 359 { 4 } else { 0 });
    assert_eq!(pointers[0], 0x1c8000);
    assert_eq!(pointers[358], 0x1c8000 + 358);
    assert_eq!(pointers[359], 0x0edf40);
    assert_eq!(pointers[360], 0x0edf45);
}

fn font_tile_rows(font: &[u8], tile: usize) -> [Option<u16>; 8] {
    std::array::from_fn(|row| {
        let offset = tile * 16 + row * 2;
        let bytes = font.get(offset..offset + 2)?;
        Some(u16::from_le_bytes([bytes[0], bytes[1]]))
    })
}

fn draw_font_tile(
    buffer: &mut crate::game_state::MessagingRenderBufferState,
    rows: [Option<u16>; 8],
    start: usize,
    width: u8,
) {
    let tile_offset = start & 0xff0;
    let first_pixel = (start >> 1) & 7;
    let masks = &VWF_RENDER_CHARACTER_SET_MASKS[first_pixel..];
    for (row, mut planes) in rows.into_iter().flatten().enumerate() {
        let offset = tile_offset + row * 2;
        for &mask in masks.iter().take(usize::from(width)) {
            for (byte, bit) in [(offset, 0x0080), (offset + 1, 0x8000)] {
                if planes & bit != 0 {
                    buffer.xor_mask(byte, mask);
                } else {
                    buffer.clear_mask(byte, mask);
                }
            }
            // Shift the two bitplanes independently.
            planes = (planes & !0x8080) << 1;
        }
        // Preserve the next tile when no pixels spill into it.
        if planes != 0 {
            buffer.set_word_at_byte_offset(offset + 16, planes);
        }
    }
}

#[test]
fn dialogue_glyph_crosses_a_tile_boundary_without_mixing_planes() {
    let mut state = ZeldaState::new();
    let rows = font_tile_rows(&[0xa0, 0x50, 0x80, 0, 0xff], 0);
    state.messaging_render_buffer_mut().draw(|buffer| {
        buffer.set_word(0, 0xffff);
        buffer.set_word(9, 0xabcd);
        buffer.set_word(2, 0x1234);
        draw_font_tile(buffer, rows, 12, 4);
    });
    let buffer = &state.game_state.messaging.render_buffer;
    assert_eq!(buffer.word(0), 0xfcfc);
    assert_eq!(buffer.word(8), 0x4080);
    assert_eq!(buffer.word(1), 0x0002);
    assert_eq!(buffer.word(9), 0xabcd);
    assert_eq!(buffer.word(2), 0x1234); // Incomplete font row.
}

impl crate::zelda_rtl::MessagingUpdate<'_> {
    /// ROM: `Text_InitVwfState`
    pub(in crate::zelda_rtl) fn text_init_vwf_state(&mut self) {
        self.set_vwf_current_line(0);
        self.clear_vwf_next_line_request();
        self.clear_vwf_glyph_cursor();
        self.set_vwf_line_render_offset(0);
    }
}

#[derive(Debug, PartialEq, Eq)]
enum PromptDelay {
    Ready,
    Waiting,
    Cue,
}

impl crate::game_state::MessagingState {
    fn step_dialogue_wait(&mut self, duration: u8, skip: bool) -> DialogueStep {
        let runtime = &mut self.runtime;
        let remaining = runtime.text_wait_countdown;
        if skip || remaining == 1 {
            // Skipping a long wait clears only the low byte.
            runtime.text_wait_countdown &= 0xff00;
            return DialogueStep::Advance;
        }
        let frames = if remaining == 0 {
            TEXT_WAIT_DURATIONS[usize::from(duration)]
        } else {
            remaining
        };
        runtime.text_wait_countdown = frames - 1;
        DialogueStep::Stay
    }

    // The tick that reaches zero still blocks input. The following tick accepts a press.
    fn tick_prompt_delay(&mut self) -> PromptDelay {
        let remaining = &mut self.runtime.text_wait_countdown2;
        if *remaining == 0 {
            return PromptDelay::Ready;
        }
        *remaining -= 1;
        if *remaining == 1 {
            PromptDelay::Cue
        } else {
            PromptDelay::Waiting
        }
    }
}

#[cfg(test)]
mod delay_tests {
    use super::*;
    use crate::game_state::MessagingState;

    #[test]
    fn cue_and_input_are_two_ticks_apart() {
        let mut text = MessagingState::default();
        text.runtime.text_wait_countdown2 = 2;
        assert_eq!(text.tick_prompt_delay(), PromptDelay::Cue);
        assert_eq!(text.tick_prompt_delay(), PromptDelay::Waiting);
        assert_eq!(text.tick_prompt_delay(), PromptDelay::Ready);
    }

    #[test]
    fn skipping_a_long_wait_preserves_the_high_byte() {
        let mut text = MessagingState::default();
        assert!(text.step_dialogue_wait(15, false) == DialogueStep::Stay);
        assert_eq!(text.runtime.text_wait_countdown, 499);
        assert!(text.step_dialogue_wait(15, true) == DialogueStep::Advance);
        assert_eq!(text.runtime.text_wait_countdown, 0x100);
    }
}
