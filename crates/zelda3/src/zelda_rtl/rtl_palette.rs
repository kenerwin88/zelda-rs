//! `ZeldaState` methods split out of `zelda_rtl.rs` by topic (palette).
//! Mechanical move: bodies are unchanged; private methods became
//! `pub(super)` so the parent module and its siblings can call them.

use super::*;

impl ZeldaState {
    /// Audit the mirror's committed CGRAM image (what the renderer substitutes) against the live
    /// PPU CGRAM. Used at render-capture points to catch a stale committed image between upload
    /// commits (the main-vs-shadow audit cannot see it).
    pub fn audit_cgram_mirror(&self, ppu_cgram: &[u16]) -> zelda3_palette::BankAudit {
        self.game_state
            .display
            .palette_provenance
            .0
            .audit_cgram(ppu_cgram)
    }

    /// Diagnostic: compact per-bank source-tag histogram of the provenance mirror. Confirms a
    /// checkpoint-restored mirror carries its true derivation tags (asset/constant/computed)
    /// rather than an all-`Copied` shadow reconstitution.
    pub fn palette_mirror_tag_histogram(&self) -> String {
        self.game_state
            .display
            .palette_provenance
            .0
            .tag_histogram_line()
    }

    /// Snapshot the palette-provenance mirror at a CGRAM upload (the mirror's
    /// equivalent of `memcpy(cgram, main_palette_buffer)`), and under
    /// `ZELDA3_PALETTE_PROVENANCE_CHECK=1|panic` audit the mirror's main bank
    /// against the WRAM shadow the upload actually read. The audit line is
    /// rate-limited to changes in the (mismatch, unknown) counts.
    pub(crate) fn commit_palette_provenance_cgram(&mut self) {
        self.game_state.display.palette_provenance.0.commit_cgram();
        let Some(mode) = crate::game_state::palette_provenance_check_mode() else {
            return;
        };
        let shadow = &self.ram[crate::game_state::constants::MAIN_PALETTE_BUFFER
            ..crate::game_state::constants::MAIN_PALETTE_BUFFER + 0x200];
        let audit = self
            .game_state
            .display
            .palette_provenance
            .0
            .audit_bank(zelda3_palette::Bank::Main, shadow);
        // Also audit the committed CGRAM image (what the renderer actually consumes) against the
        // live PPU CGRAM. The main-vs-shadow audit alone provably misses a stale CGRAM image (a
        // restore that bulk-loads ppu.cgram without a following upload — see
        // `reconstitute_palette_mirror_from_shadow`). At an upload commit these agree by
        // construction; the audit guards the upload/restore paths against regressing.
        let cgram_audit = self
            .game_state
            .display
            .palette_provenance
            .0
            .audit_cgram(&self.ppu.cgram);
        use std::sync::atomic::{AtomicU64, Ordering};
        static LAST: AtomicU64 = AtomicU64::new(u64::MAX);
        let packed = ((audit.mismatches.len() as u64) << 48)
            | ((audit.unknown.len() as u64) << 32)
            | ((cgram_audit.mismatches.len() as u64) << 16)
            | cgram_audit.unknown.len() as u64;
        if LAST.swap(packed, Ordering::Relaxed) != packed {
            let first_mismatch = audit.mismatches.first().map(|w| {
                format!(
                    " first_mismatch=idx{}:mirror={:04x}:actual={:04x}",
                    w.index,
                    w.mirror.unwrap_or(0),
                    w.actual
                )
            });
            let first_unknown = audit
                .unknown
                .first()
                .map(|w| format!(" first_unknown=idx{}", w.index));
            eprintln!(
                "palette_provenance_coherence frame={} mismatches={} unknown={} cgram_mismatches={} cgram_unknown={}{}{}",
                self.frame_ctr_dbg,
                audit.mismatches.len(),
                audit.unknown.len(),
                cgram_audit.mismatches.len(),
                cgram_audit.unknown.len(),
                first_mismatch.unwrap_or_default(),
                first_unknown.unwrap_or_default(),
            );
        }
        if mode == crate::game_state::ProvenanceCheckMode::Panic
            && (!audit.is_clean() || !cgram_audit.is_clean())
        {
            panic!(
                "palette provenance mirror diverged at frame {} (main: mismatches={} unknown={}; \
                 cgram: mismatches={} unknown={})",
                self.frame_ctr_dbg,
                audit.mismatches.len(),
                audit.unknown.len(),
                cgram_audit.mismatches.len(),
                cgram_audit.unknown.len(),
            );
        }
    }

    pub(crate) fn palette_swap_enabled(&self) -> bool {
        self.game_state.sprites.follower_runtime.palette_swap_flag() != 0
    }

    pub(crate) fn increment_cgram_update_flag(&mut self) -> u8 {
        self.game_state.system_signals.increment_cgram_update_flag()
    }

    pub(crate) fn clear_cgram_update_flag(&mut self) {
        self.game_state.system_signals.clear_cgram_update_flag();
    }

    pub(crate) fn copy_overworld_sprite_palette_range(
        &mut self,
        dst: usize,
        data: &[u8],
        src: usize,
        len: usize,
    ) {
        self.game_state.world.overworld.config_table
            .copy_sprite_palette_range(dst, data, src, len);
    }

    pub(crate) fn clear_aux_visible_subpalettes(&mut self) {
        self.palette_buffer_mut().clear_aux_visible_subpalettes();
    }

    pub(crate) fn clear_main_visible_subpalettes(&mut self) {
        self.palette_buffer_mut().clear_main_visible_subpalettes();
    }

    pub(crate) fn clear_aux_sprite_subpalettes(&mut self) {
        self.palette_buffer_mut().clear_aux_sprite_subpalettes();
    }

    pub(crate) fn select_overworld_aux_palette_offset(&mut self) {
        self.palette_buffer_mut()
            .select_overworld_aux_palette_offset();
    }

    pub(crate) fn initialize_palette_mirror_from_buffers(&mut self) {
        self.palette_buffer_mut()
            .initialize_mirror_from_buffers();
    }

    pub(crate) fn copy_main_palette_bytes_tagged(
        &mut self,
        src: &[u8],
        len: usize,
        source: crate::game_state::PaletteSliceSource,
    ) {
        self.palette_buffer_mut()
            .copy_main_palette_bytes_tagged(src, len, source);
    }

    pub(crate) fn set_palette_main_indoors(&mut self, value: u8) {
        self.palette_buffer_mut().set_palette_main_indoors(value);
    }

    pub(crate) fn set_hud_palette(&mut self, value: u8) {
        self.palette_buffer_mut().set_hud_palette(value);
    }

    pub(crate) fn set_overworld_palette_aux2_hi(&mut self, value: u8) {
        self.palette_buffer_mut()
            .set_overworld_palette_aux2_hi(value);
    }

    pub(crate) fn set_overworld_palette_aux3_lo(&mut self, value: u8) {
        self.palette_buffer_mut()
            .set_overworld_palette_aux3_lo(value);
    }

    pub(crate) fn set_overworld_palette_mode(&mut self, value: u8) {
        self.palette_buffer_mut().set_overworld_palette_mode(value);
    }

    pub(crate) fn clear_agahnim_palette_settings(&mut self, len: usize) {
        self.ram[AGAHNIM_PAL_SETTING..AGAHNIM_PAL_SETTING + len].fill(0);
    }

    pub(crate) fn agahnim_palette_word(&self, index: usize) -> u16 {
        read_le_u16(&self.ram, AGAHNIM_PAL_SETTING + index * 2)
    }

    pub(crate) fn set_agahnim_palette_word(&mut self, index: usize, value: u16) {
        write_le_u16(&mut self.ram, AGAHNIM_PAL_SETTING + index * 2, value);
    }

    pub(crate) fn set_trinexx_red_shell_palette_delay(&mut self, value: u8) {
        self.game_state
            .display
            .trinexx_palette
            .set_red_shell_delay(value);
    }

    pub(crate) fn set_trinexx_blue_shell_palette_delay(&mut self, value: u8) {
        self.game_state
            .display
            .trinexx_palette
            .set_blue_shell_delay(value);
    }

    pub(crate) fn set_trinexx_red_shell_palette_step(&mut self, value: u8) {
        self.game_state
            .display
            .trinexx_palette
            .set_red_shell_step(value);
    }

    pub(crate) fn set_trinexx_blue_shell_palette_step(&mut self, value: u8) {
        self.game_state
            .display
            .trinexx_palette
            .set_blue_shell_step(value);
    }

    pub(crate) fn decrement_trinexx_red_shell_palette_delay(&mut self) {
        self.game_state
            .display
            .trinexx_palette
            .decrement_red_shell_delay();
    }

    pub(crate) fn decrement_trinexx_blue_shell_palette_delay(&mut self) {
        self.game_state
            .display
            .trinexx_palette
            .decrement_blue_shell_delay();
    }

    pub(crate) fn increment_trinexx_red_shell_palette_step(&mut self) -> u8 {
        self.game_state
            .display
            .trinexx_palette
            .increment_red_shell_step()
    }

    pub(crate) fn increment_trinexx_blue_shell_palette_step(&mut self) -> u8 {
        self.game_state
            .display
            .trinexx_palette
            .increment_blue_shell_step()
    }

    /// Capture CGRAM after running all active HDMA channels for the first scanline.
    ///
    /// ALttP loads dungeon floor palette entries via HDMA per-scanline. The pre-render
    /// CGRAM is black for these entries because HDMA hasn't run yet. Running one HDMA
    /// line gives a CGRAM representative of the visible screen area.
    ///
    /// Runs all 8 HDMA channels (not just 6+7) because CGRAM writes can come from
    /// any channel depending on the room. Saves and restores all PPU state modified
    /// by HDMA so the actual render call (`zelda_draw_ppu_frame`) is unaffected.
    pub fn cgram_after_first_hdma_line(&mut self) -> Vec<u16> {
        let mut channels = self.dma.channel;
        for (index, channel) in channels.iter_mut().enumerate() {
            channel.hdma_active = self.game_state.display.is_hdma_channel_enabled(index);
        }

        let saved_cgram = self.ppu.cgram.clone();
        let saved_cgram_pointer = self.ppu.cgram_pointer;
        let saved_cgram_second_write = self.ppu.cgram_second_write;
        let saved_cgram_buffer = self.ppu.cgram_buffer;
        let saved_forced_blank = self.ppu.forced_blank;
        let saved_brightness = self.ppu.brightness;
        let saved_screen_enabled = self.ppu.screen_enabled;
        let saved_window1_left = self.ppu.window1_left;
        let saved_window1_right = self.ppu.window1_right;
        let saved_window2_left = self.ppu.window2_left;
        let saved_window2_right = self.ppu.window2_right;
        let saved_scroll_prev = self.ppu.scroll_prev;
        let saved_scroll_prev2 = self.ppu.scroll_prev2;
        let saved_bg_scrolls: [(u16, u16); 4] =
            std::array::from_fn(|i| (self.ppu.bg_layer[i].h_scroll, self.ppu.bg_layer[i].v_scroll));
        let saved_m7_matrix = self.ppu.m7_matrix;
        let saved_m7_prev = self.ppu.m7_prev;

        let mut hdma: [SimpleHdma; 8] = Default::default();
        for i in 0..8 {
            self.simple_hdma_init(&mut hdma[i], &channels[i]);
        }
        for channel in hdma.iter_mut() {
            self.simple_hdma_do_line(channel);
        }

        let result = self.ppu.cgram.clone();

        self.ppu.cgram = saved_cgram;
        self.ppu.cgram_pointer = saved_cgram_pointer;
        self.ppu.cgram_second_write = saved_cgram_second_write;
        self.ppu.cgram_buffer = saved_cgram_buffer;
        self.ppu.forced_blank = saved_forced_blank;
        self.ppu.brightness = saved_brightness;
        self.ppu.screen_enabled = saved_screen_enabled;
        self.ppu.window1_left = saved_window1_left;
        self.ppu.window1_right = saved_window1_right;
        self.ppu.window2_left = saved_window2_left;
        self.ppu.window2_right = saved_window2_right;
        self.ppu.scroll_prev = saved_scroll_prev;
        self.ppu.scroll_prev2 = saved_scroll_prev2;
        for (i, &(h_scroll, v_scroll)) in saved_bg_scrolls.iter().enumerate() {
            self.ppu.bg_layer[i].h_scroll = h_scroll;
            self.ppu.bg_layer[i].v_scroll = v_scroll;
        }
        self.ppu.m7_matrix = saved_m7_matrix;
        self.ppu.m7_prev = saved_m7_prev;

        result
    }

    /// Simulate 224 HDMA scanlines and capture a full CGRAM snapshot per scanline.
    pub fn ppu_scanline_cgram(&mut self) -> Vec<Vec<u16>> {
        for i in 0..8 {
            self.dma.channel[i].hdma_active = self.game_state.display.is_hdma_channel_enabled(i);
        }
        let saved_cgram = self.ppu.cgram.clone();
        let saved_cgram_pointer = self.ppu.cgram_pointer;
        let saved_cgram_second_write = self.ppu.cgram_second_write;
        let saved_cgram_buffer = self.ppu.cgram_buffer;
        let saved_forced_blank = self.ppu.forced_blank;
        let saved_brightness = self.ppu.brightness;
        let saved_screen_enabled = self.ppu.screen_enabled;
        let saved_window1_left = self.ppu.window1_left;
        let saved_window1_right = self.ppu.window1_right;
        let saved_window2_left = self.ppu.window2_left;
        let saved_window2_right = self.ppu.window2_right;
        let saved_fcr = self.ppu.fixed_color_r;
        let saved_fcg = self.ppu.fixed_color_g;
        let saved_fcb = self.ppu.fixed_color_b;

        let channels: [_; 8] = std::array::from_fn(|i| self.dma.channel[i]);
        let mut hdma: [SimpleHdma; 8] = Default::default();
        for i in 0..8 {
            self.simple_hdma_init(&mut hdma[i], &channels[i]);
        }

        let mut result = Vec::with_capacity(224);
        for _ in 0..224 {
            for channel in hdma.iter_mut() {
                self.simple_hdma_do_line(channel);
            }
            result.push(self.ppu.cgram.clone());
        }

        self.ppu.cgram = saved_cgram;
        self.ppu.cgram_pointer = saved_cgram_pointer;
        self.ppu.cgram_second_write = saved_cgram_second_write;
        self.ppu.cgram_buffer = saved_cgram_buffer;
        self.ppu.forced_blank = saved_forced_blank;
        self.ppu.brightness = saved_brightness;
        self.ppu.screen_enabled = saved_screen_enabled;
        self.ppu.window1_left = saved_window1_left;
        self.ppu.window1_right = saved_window1_right;
        self.ppu.window2_left = saved_window2_left;
        self.ppu.window2_right = saved_window2_right;
        self.ppu.fixed_color_r = saved_fcr;
        self.ppu.fixed_color_g = saved_fcg;
        self.ppu.fixed_color_b = saved_fcb;
        result
    }

    /// Rebuild the palette-provenance mirror from the restored palette shadow
    /// after a full-state snapshot load. Each word is tagged `Copied` with its
    /// restored value, so the mirror equals the shadow (coherence check clean,
    /// no `Unknown`) and the renderer's mirror substitution stays valid. Only
    /// used at snapshot-restore boundaries, where the shadow is the authority.
    pub(super) fn reconstitute_palette_mirror_from_shadow(&mut self) {
        use zelda3_palette::{Bank, MirrorWord, SourceTag, PALETTE_WORDS};
        // The committed CGRAM image the renderer consumes tracks what the PPU holds, which the
        // restore bulk-loads directly; capture it before borrowing the mirror.
        let cgram: Vec<u16> = self.ppu.cgram.to_vec();
        let pb = &self.game_state.display.palette_buffer;
        let main: Vec<u16> = (0..PALETTE_WORDS).map(|i| pb.main_color(i)).collect();
        let aux: Vec<u16> = (0..PALETTE_WORDS).map(|i| pb.aux_color(i)).collect();
        let backup = pb.overworld_palette_backup().to_vec();
        let mirror = &mut self.game_state.display.palette_provenance.0;
        for i in 0..PALETTE_WORDS {
            mirror.bank_mut(Bank::Main)[i] = MirrorWord::Known(main[i], SourceTag::Copied);
            mirror.bank_mut(Bank::Aux)[i] = MirrorWord::Known(aux[i], SourceTag::Copied);
            let off = i * 2;
            let bv = u16::from(backup.get(off).copied().unwrap_or(0))
                | (u16::from(backup.get(off + 1).copied().unwrap_or(0)) << 8);
            mirror.bank_mut(Bank::Backup)[i] = MirrorWord::Known(bv, SourceTag::Copied);
        }
        // A restore also bulk-loads ppu.cgram; the committed CGRAM image is otherwise only
        // refreshed at upload commits (which may not run for many frames during a fade), so
        // reconstitute it here too or the renderer substitutes a stale palette.
        mirror.reconstitute_cgram(&cgram);
    }

    pub(super) fn palette_asset_word_snes(&self, addr: u32) -> Option<u16> {
        for &(base, asset) in PALETTE_ASSET_SNES_RANGES {
            let Some(byte_offset) = addr.checked_sub(base).map(|offset| offset as usize) else {
                continue;
            };
            let data = self.asset_raw(asset)?;
            if byte_offset + 1 < data.len() {
                return Some(read_word_from_slice(data, byte_offset));
            }
        }
        None
    }
}
