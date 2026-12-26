//! `ZeldaState` methods split out of `zelda_rtl.rs` by topic (dialogue).
//! Mechanical move: bodies are unchanged; private methods became
//! `pub(super)` so the parent module and its siblings can call them.

use super::*;

impl ZeldaState {
    pub(crate) fn set_big_key_door_message_triggered(&mut self, value: u16) {
        self.world_transient_mut()
            .set_big_key_door_message_triggered(value);
    }

    pub(crate) fn set_message_dma_destination_address(&mut self, value: u16) {
        self.display_core_mut()
            .set_message_dma_destination_address(value);
    }

    pub(crate) fn set_message_dma_tile_base(&mut self, value: u16) {
        self.display_core_mut().set_message_dma_tile_base(value);
    }

    pub(crate) fn set_message_dma_tile_limit(&mut self, value: u16) {
        self.display_core_mut().set_message_dma_tile_limit(value);
    }

    pub(crate) fn set_message_dma_tile_sentinel(&mut self, value: u16) {
        self.display_core_mut().set_message_dma_tile_sentinel(value);
    }

    pub(crate) fn start_shared_message_timer(&mut self, value: u16) {
        self.game_state.messaging.shared_message_timer.start(value);
    }

    pub(crate) fn clear_shared_message_timer(&mut self) {
        self.game_state.messaging.shared_message_timer.clear();
    }

    pub(crate) fn tick_shared_message_timer(&mut self) -> u16 {
        self.game_state.messaging.shared_message_timer.tick()
    }

    pub(crate) fn copy_graphics_message_rows(
        &mut self,
        dst: usize,
        src0: usize,
        src1: usize,
        len: usize,
    ) {
        self.messaging_render_buffer_mut()
            .copy_rows_from_ram(dst, src0, src1, len);
    }

    pub(crate) fn copy_peg_tile_graphics_to_message_buffer(&mut self, first: usize, second: usize) {
        for i in 0..64 {
            let color = read_le_u16(&self.ram, PEG_TILE_GFX_BUFFER + (first >> 1) * 2 + i * 2);
            write_le_u16(&mut self.ram, MESSAGING_BUF_LOAD_GFX + i * 2, color);
        }
        for i in 0..64 {
            let color = read_le_u16(&self.ram, PEG_TILE_GFX_BUFFER + (second >> 1) * 2 + i * 2);
            write_le_u16(&mut self.ram, MESSAGING_BUF_LOAD_GFX + (64 + i) * 2, color);
        }
    }

    pub(crate) fn message_dma_tile_indices(&self) -> &[u8] {
        self.game_state.display.message_dma_tile_indices(&self.ram)
    }

    pub(crate) fn game_over_text_tile_buffer(&self) -> &[u8] {
        self.game_state
            .display
            .game_over_text_tile_buffer(&self.ram)
    }

    pub(crate) fn game_over_text_tail_tile_buffer(&self) -> &[u8] {
        self.game_state
            .display
            .game_over_text_tail_tile_buffer(&self.ram)
    }

    pub(crate) fn set_vwf_next_glyph_advance_prefix_sum(&mut self, index: usize, value: u8) {
        self.vwf_render_mut()
            .set_next_glyph_advance_prefix_sum(index, value);
        // C writes `vwf_arr[index + 1] = value` as raw g_ram, even past the modeled buffer
        // (the credits render lines whose glyph cursor runs beyond it). For those overflow
        // bytes the native Vec projection above does not reach RAM, so write them directly.
        let buf_len = self
            .game_state
            .messaging
            .vwf_render
            .glyph_advance_buffer_len();
        let addr = VWF_ARR + index + 1;
        if index + 1 >= buf_len && addr < self.ram.len() {
            self.ram[addr] = value;
        }
    }

    /// C: `arrval = vwf_arr[index]` — raw g_ram. In-bounds indices read the modeled buffer
    /// (kept RAM-coherent); indices past it read RAM directly, matching C's unbounded access.
    pub(crate) fn vwf_glyph_advance_prefix_sum(&self, index: usize) -> u8 {
        let vwf = &self.game_state.messaging.vwf_render;
        if index < vwf.glyph_advance_buffer_len() {
            vwf.glyph_advance_prefix_sum(index)
        } else {
            self.ram.get(VWF_ARR + index).copied().unwrap_or(0)
        }
    }

    pub(crate) fn set_vwf_glyph_cursor(&mut self, value: u16) {
        self.vwf_render_mut().set_glyph_cursor(value);
    }

    pub(crate) fn clear_vwf_glyph_cursor(&mut self) {
        self.vwf_render_mut().clear_glyph_cursor();
    }

    pub(crate) fn increment_vwf_glyph_cursor(&mut self) -> u16 {
        self.vwf_render_mut().increment_glyph_cursor()
    }

    pub(crate) fn request_vwf_next_line(&mut self, value: u16) {
        self.vwf_render_mut().request_next_line(value);
    }

    pub(crate) fn clear_vwf_next_line_request(&mut self) {
        self.vwf_render_mut().clear_next_line_request();
    }

    pub(crate) fn set_vwf_current_line(&mut self, value: u16) {
        self.vwf_render_mut().set_current_line(value);
    }

    pub(crate) fn set_vwf_line_render_offset(&mut self, value: u16) {
        self.vwf_render_mut().set_line_render_offset(value);
    }

    pub(crate) fn set_vwf_tile_word_at_byte_offset(&mut self, byte_offset: usize, value: u16) {
        self.vwf_render_mut()
            .set_tile_word_at_byte_offset(byte_offset, value);
    }

    /// Build Module05's Message-interface publication from the exact source
    /// return at `$0f:fdc3`. This replaces the former decompression-count
    /// estimate: only the typed receipt may expose module 14/submodule 2 or
    /// advance the frozen continuation.

    pub fn bg3_vwf_glyph_runs(&self) -> &[Bg3VwfGlyphRun] {
        &self.bg3_vwf_glyph_runs
    }

    pub fn published_bg3_vwf_glyph_runs(&self) -> &[Bg3VwfGlyphRun] {
        &self.published_bg3_vwf_glyph_runs
    }

    pub fn bg3_vwf_glyph_run_dialogue_offsets(&self) -> &[u16] {
        &self.bg3_vwf_glyph_run_dialogue_offsets
    }

    pub fn published_bg3_vwf_glyph_run_dialogue_offsets(&self) -> &[u16] {
        &self.published_bg3_vwf_glyph_run_dialogue_offsets
    }

    pub fn published_dialogue_message_id(&self) -> u16 {
        self.published_dialogue_message_id
    }

    pub fn dialogue_ir_for_decoded_bytes(
        &self,
        decoded: &[u8],
    ) -> Vec<crate::dialogue_ir::DialogueIrOp> {
        zelda3_compat::legacy_dialogue_ir(self.dialogue_flags, decoded)
    }

    pub fn current_dialogue_ir(&self) -> Vec<crate::dialogue_ir::DialogueIrOp> {
        zelda3_compat::legacy_dialogue_ir(
            self.dialogue_flags,
            self.game_state.messaging.decoded_text.as_slice(),
        )
    }

    pub fn current_dialogue_message_id(&self) -> u16 {
        self.game_state.messaging.dialogue_message_index.value()
    }

    /// Whether BG3 is currently owned by the dialogue renderer.
    ///
    /// The selected message id and decoded glyph state intentionally survive
    /// after a box closes, so neither is a valid presentation signal by itself.
    pub fn is_dialogue_display_active(&self) -> bool {
        self.game_state.messaging.runtime.module() != 0
    }

    pub fn set_current_dialogue_message_id(&mut self, message_id: u16) {
        self.game_state.messaging.dialogue_message_index.set_value(message_id);
    }

    pub fn current_source_dialogue_ir(&self) -> Vec<crate::dialogue_ir::DialogueIrOp> {
        self.source_dialogue_ir_for_message(self.current_dialogue_message_id())
            .unwrap_or_default()
    }

    pub fn current_dialogue_runtime_substitutions(
        &self,
    ) -> crate::dialogue_ir::DialogueRuntimeSubstitutions {
        let mut player_name = Vec::new();
        self.text_write_player_name_vec(&mut player_name);
        crate::dialogue_ir::DialogueRuntimeSubstitutions {
            player_name,
            number_pairs: [
                self.game_state.messaging.dialogue_number.packed_digits(0),
                self.game_state.messaging.dialogue_number.packed_digits(1),
            ],
        }
    }

    pub fn current_source_render_dialogue_ir(&self) -> Vec<crate::dialogue_ir::DialogueIrOp> {
        let source_ir = self.current_source_dialogue_ir();
        if source_ir.is_empty() {
            return Vec::new();
        }
        crate::dialogue_ir::expand_runtime_dialogue_ir(
            &source_ir,
            &self.current_dialogue_runtime_substitutions(),
        )
    }

    pub fn current_visible_source_render_dialogue_ir(
        &self,
    ) -> Vec<crate::dialogue_ir::DialogueIrOp> {
        let source_ir = self.current_source_dialogue_ir();
        if source_ir.is_empty() {
            return Vec::new();
        }
        let render_ir = crate::dialogue_ir::expand_runtime_render_dialogue_ir(
            &source_ir,
            &self.current_dialogue_runtime_substitutions(),
        );
        crate::dialogue_ir::visible_dialogue_ir_prefix(
            &render_ir,
            usize::from(self.game_state.messaging.runtime.dialogue_msg_read_pos()),
        )
    }

    /// Dialogue render IR that is actually on screen right now.
    ///
    /// Returns empty unless the text engine is currently handling a message
    /// (`MESSAGING_MODULE != 0`). The message id, read position, cached layout, and even the
    /// game's live BG3 glyph-run list all persist after a message closes, so a renderer keying off
    /// any of those would paint phantom glyphs over a closed box. The messaging module is the
    /// game's own "message open/rendering" state — what classic's BG3 content reflects — so gating
    /// on it keeps the hi-res VWF overlay in step with what the box actually shows.
    pub fn current_displayed_source_render_dialogue_ir(
        &self,
    ) -> Vec<crate::dialogue_ir::DialogueIrOp> {
        if !self.is_dialogue_display_active() {
            return Vec::new();
        }
        self.current_visible_source_render_dialogue_ir()
    }

    /// Source dialogue semantics corresponding to the BG3 generation most
    /// recently committed by NMI_UploadBG3Text.
    pub fn published_displayed_source_render_dialogue_ir(
        &self,
    ) -> Vec<crate::dialogue_ir::DialogueIrOp> {
        if !self.is_dialogue_display_active() || self.published_bg3_vwf_glyph_runs.is_empty() {
            return Vec::new();
        }
        let Some(source_ir) =
            self.source_dialogue_ir_for_message(self.published_dialogue_message_id)
        else {
            return Vec::new();
        };
        let render_ir = crate::dialogue_ir::expand_runtime_render_dialogue_ir(
            &source_ir,
            &self.current_dialogue_runtime_substitutions(),
        );
        crate::dialogue_ir::visible_dialogue_ir_prefix(
            &render_ir,
            usize::from(self.published_dialogue_msg_read_pos),
        )
    }

    pub fn source_dialogue_ir_for_message(
        &self,
        message_id: u16,
    ) -> Option<Vec<crate::dialogue_ir::DialogueIrOp>> {
        self.assets
            .as_ref()
            .and_then(|assets| assets.source_dialogue_ir_for_message(message_id))
    }

    pub fn dialogue_vwf_widths(&self) -> Option<Vec<u8>> {
        let dialogue_font = self.asset_memblk(95, self.dialogue_font_blk_index)?;
        Some(find_index_in_memblk(dialogue_font, 1).ptr.to_vec())
    }

    pub fn dialogue_vwf_origin_tile_number(&self) -> u16 {
        self.game_state
            .messaging
            .vwf_render
            .tile_word_at_byte_offset(0)
            & 0x03ff
    }

    pub fn bg3_vwf_glyph_run_dialogue_ir(
        &self,
        run_index: usize,
    ) -> Option<crate::dialogue_ir::DialogueIrOp> {
        zelda3_compat::legacy_glyph_run_dialogue_ir(
            self.dialogue_flags,
            self.game_state.messaging.decoded_text.as_slice(),
            &self.bg3_vwf_glyph_run_dialogue_offsets,
            run_index,
        )
    }

    pub fn published_bg3_vwf_glyph_run_dialogue_ir(
        &self,
        run_index: usize,
    ) -> Option<crate::dialogue_ir::DialogueIrOp> {
        let offset = *self
            .published_bg3_vwf_glyph_run_dialogue_offsets
            .get(run_index)?;
        if offset == zelda3_compat::UNKNOWN_DIALOGUE_OFFSET {
            return None;
        }
        self.published_displayed_source_render_dialogue_ir()
            .into_iter()
            .find(|op| op.offset == usize::from(offset))
    }

    pub fn restore_bg3_vwf_glyph_runs(&mut self, runs: Vec<Bg3VwfGlyphRun>) {
        self.bg3_vwf_glyph_runs = runs;
        self.bg3_vwf_glyph_run_dialogue_offsets =
            vec![zelda3_compat::UNKNOWN_DIALOGUE_OFFSET; self.bg3_vwf_glyph_runs.len()];
    }

    pub(crate) fn clear_bg3_vwf_glyph_runs(&mut self) {
        self.bg3_vwf_glyph_runs.clear();
        self.bg3_vwf_glyph_run_dialogue_offsets.clear();
    }

    pub(crate) fn publish_bg3_vwf_glyph_runs(&mut self) {
        self.published_bg3_vwf_glyph_runs
            .clone_from(&self.bg3_vwf_glyph_runs);
        self.published_bg3_vwf_glyph_run_dialogue_offsets
            .clone_from(&self.bg3_vwf_glyph_run_dialogue_offsets);
        self.published_dialogue_msg_read_pos =
            self.game_state.messaging.runtime.dialogue_msg_read_pos();
        self.published_dialogue_message_id = self.bg3_vwf_glyph_run_dialogue_message_id;
    }

    pub(crate) fn record_bg3_vwf_glyph_run(
        &mut self,
        glyph_code: u8,
        glyph_x: u8,
        line_ptr: usize,
        width: u8,
        dialogue_offset: u16,
    ) {
        const TEXT_TILE_ROW_BYTES: usize = 0x150;
        const TILE_PIXEL_WIDTH: usize = 8;

        if width == 0 {
            return;
        }

        self.bg3_vwf_glyph_run_dialogue_message_id = self.current_dialogue_message_id();

        let tile_row = line_ptr / TEXT_TILE_ROW_BYTES;
        let origin_tile_number = self
            .game_state
            .messaging
            .vwf_render
            .tile_word_at_byte_offset(0)
            & 0x03ff;
        self.bg3_vwf_glyph_runs.push(Bg3VwfGlyphRun {
            glyph_code: u16::from(glyph_code),
            origin_tile_number,
            x: i16::from(glyph_x),
            y: (tile_row * TILE_PIXEL_WIDTH) as i16,
            width,
        });
        self.bg3_vwf_glyph_run_dialogue_offsets
            .push(dialogue_offset);
    }

    pub(crate) fn scroll_bg3_vwf_glyph_runs_up_one_pixel(&mut self) {
        for run in &mut self.bg3_vwf_glyph_runs {
            run.y -= 1;
        }
        let mut next_runs = Vec::with_capacity(self.bg3_vwf_glyph_runs.len());
        let mut next_offsets = Vec::with_capacity(self.bg3_vwf_glyph_run_dialogue_offsets.len());
        for (index, run) in self.bg3_vwf_glyph_runs.iter().copied().enumerate() {
            if run.y > -16 {
                next_runs.push(run);
                next_offsets.push(
                    self.bg3_vwf_glyph_run_dialogue_offsets
                        .get(index)
                        .copied()
                        .unwrap_or(zelda3_compat::UNKNOWN_DIALOGUE_OFFSET),
                );
            }
        }
        self.bg3_vwf_glyph_runs = next_runs;
        self.bg3_vwf_glyph_run_dialogue_offsets = next_offsets;
    }
}
