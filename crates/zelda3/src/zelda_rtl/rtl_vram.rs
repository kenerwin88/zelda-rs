//! `ZeldaState` methods split out of `zelda_rtl.rs` by topic (vram).
//! Mechanical move: bodies are unchanged; private methods became
//! `pub(super)` so the parent module and its siblings can call them.

use super::*;

impl ZeldaState {
    pub(crate) fn set_overworld_hole_tilemap_pos(&mut self, value: u16) {
        self.world_transient_mut()
            .set_overworld_hole_tilemap_pos(value);
    }

    pub(crate) fn attract_vram_destination_high_is_clear(&self) -> bool {
        self.game_state
            .display
            .attract_vram_destination_high_is_clear()
    }

    pub(crate) fn attract_vram_destination_page_offset(&self) -> u8 {
        self.game_state
            .display
            .attract_vram_destination_page_offset()
    }

    pub(crate) fn attract_vram_destination_address(&self) -> u16 {
        self.game_state.display.attract_vram_destination_address
    }

    pub(crate) fn set_attract_vram_destination_address(&mut self, value: u16) {
        self.attract_vram_destination_bridge_mut()
            .set_address(value);
    }

    pub(crate) fn clear_attract_vram_destination_address(&mut self) {
        self.attract_vram_destination_bridge_mut().clear_address();
    }

    pub(crate) fn set_attract_vram_destination_page_offset(&mut self, value: u8) {
        self.attract_vram_destination_bridge_mut()
            .set_page_offset(value);
    }

    pub(crate) fn decrement_attract_vram_destination_page_offset(&mut self) {
        self.attract_vram_destination_bridge_mut()
            .decrement_page_offset();
    }

    pub(crate) fn decrement_attract_vram_destination_address(&mut self) -> u16 {
        self.attract_vram_destination_bridge_mut()
            .decrement_address()
    }

    #[track_caller]
    pub(crate) fn set_bg_vram_load_mode(&mut self, value: u8) {
        self.display_core_mut().set_bg_vram_load_mode(value);
    }

    pub(crate) fn queue_tilemap_update(&mut self, destination_page: u8, source_offset: u16) {
        self.display_core_mut()
            .queue_tilemap_update(destination_page, source_offset);
    }

    pub(crate) fn clear_pending_tilemap_update_destination(&mut self) {
        self.display_core_mut()
            .clear_pending_tilemap_update_destination();
    }

    #[track_caller]
    pub(crate) fn clear_bg_vram_load_mode(&mut self) {
        self.display_core_mut().clear_bg_vram_load_mode();
    }

    pub(crate) fn set_chr_halfslot_request(&mut self, value: u8) {
        self.display_core_mut().set_chr_halfslot_request(value);
    }

    pub(crate) fn clear_chr_halfslot_request(&mut self) {
        self.display_core_mut().clear_chr_halfslot_request();
    }

    pub(crate) fn increment_chr_halfslot_request(&mut self) -> u8 {
        self.display_core_mut().increment_chr_halfslot_request()
    }

    pub(crate) fn reset_incremental_vram_upload_counter(&mut self) {
        self.display_core_mut()
            .reset_incremental_vram_upload_counter();
    }

    pub(crate) fn increment_vram_upload_counter(&mut self) -> u8 {
        self.display_core_mut().increment_vram_upload_counter()
    }

    pub(crate) fn set_animated_tile_vram_destination_address(&mut self, value: u16) {
        self.display_core_mut()
            .set_animated_tile_vram_destination_address(value);
    }

    pub(crate) fn copy_tilemap_upload_stripe_bytes(&mut self, bytes: &[u8]) {
        let start = crate::game_state::constants::nmi::TILEMAP_UPLOAD_BUFFER;
        let len = bytes.len().min(self.ram.len().saturating_sub(start));
        self.ram[start..start + len].copy_from_slice(&bytes[..len]);
        let cursor = self
            .game_state
            .display
            .apply_tilemap_upload_prefix_to_vram_cursor(&bytes[..len]);
        write_le_u16(
            &mut self.ram,
            crate::game_state::constants::nmi::VRAM_UPLOAD_OFFSET,
            cursor,
        );
        debug_assert_eq!(
            self.game_state.display.vram_upload_cursor,
            read_le_u16(
                &self.ram,
                crate::game_state::constants::nmi::VRAM_UPLOAD_OFFSET
            )
        );
    }

    pub(crate) fn copy_overworld_sprite_graphics_range(
        &mut self,
        dst: usize,
        data: &[u8],
        src: usize,
        len: usize,
    ) {
        self.game_state.world.overworld.config_table
            .copy_sprite_graphics_range(dst, data, src, len);
    }

    pub(super) fn debug_assert_hud_tilemap_matches_ram(&self) {
        debug_assert_eq!(
            self.game_state.display.hud_tilemap,
            HudTilemapState::load_from_ram(&self.ram)
        );
    }

    pub(crate) fn graphics_primary_decompression_buffer(&self, len: usize) -> Vec<u8> {
        GraphicsDecompressionScratch::primary_buffer(&self.ram, len)
    }

    pub(crate) fn graphics_combined_decompression_buffers(&self) -> Vec<u8> {
        GraphicsDecompressionScratch::combined_buffers(&self.ram)
    }

    pub(crate) fn copy_decompressed_graphics_to(&mut self, dst: usize, data: &[u8]) -> usize {
        GraphicsDecompressionScratch::copy_to_buffer(&mut self.ram, dst, data)
    }

    #[track_caller]
    pub(crate) fn write_expanded_graphics_tile_row(
        &mut self,
        dst: usize,
        low_plane: u8,
        high_plane: u8,
        upper_plane: u8,
        composite_plane: u8,
    ) {
        crate::types::ww_check(dst, 2, "expand_gfx_tile_row[lo/hi]", low_plane as u32);
        crate::types::ww_check(
            dst + 0x10,
            2,
            "expand_gfx_tile_row[up/comp]",
            upper_plane as u32,
        );
        self.ram[dst] = low_plane;
        self.ram[dst + 1] = high_plane;
        self.ram[dst + 0x10] = upper_plane;
        self.ram[dst + 0x11] = composite_plane;
    }

    pub(crate) fn graphics_sprite_decompression_buffer_tail(&self) -> Vec<u8> {
        GraphicsDecompressionScratch::sprite_buffer_tail(&self.ram)
    }

    pub(crate) fn write_decoded_overworld_map32_to_bg2_tilemap(&mut self, dst: usize, idx: usize) {
        OverworldMap16DecodeScratch::write_decoded_map32_to_bg2_tilemap(&mut self.ram, dst, idx);
        // The decode wrote the BG2 tilemap as raw RAM, bypassing the live
        // dungeon tilemap cache. Mirror the four written words back so overworld
        // readers and the frame-end projection stay coherent with RAM.
        self.game_state
            .dungeon
            .room_tilemaps
            .mirror_decoded_map32_from_ram(&self.ram, dst);
    }

    pub(crate) fn vram_upload_buffer_word(&self, offset: usize) -> u16 {
        self.game_state
            .display
            .vram_upload_buffer_word(&self.ram, offset)
    }

    pub(crate) fn vram_upload_tilemap_word(&self, offset: usize) -> u16 {
        self.game_state
            .display
            .vram_upload_tilemap_word(&self.ram, offset)
    }

    pub(crate) fn vram_upload_buffer_byte(&self, offset: usize) -> u8 {
        self.game_state
            .display
            .vram_upload_buffer_byte(&self.ram, offset)
    }

    pub(crate) fn vram_upload_buffer_remaining(&self) -> &[u8] {
        self.game_state
            .display
            .vram_upload_buffer_remaining(&self.ram)
    }

    pub(crate) fn vram_upload_buffer_remaining_len(&self) -> usize {
        self.ram
            .len()
            .saturating_sub(self.game_state.display.vram_upload_buffer_base())
    }

    pub(crate) fn tilemap_upload_stripe_buffer(&self) -> &[u8] {
        self.game_state
            .display
            .tilemap_upload_stripe_buffer(&self.ram)
    }

    pub(crate) fn pending_tilemap_update_source_data(&self) -> &[u8] {
        self.game_state
            .display
            .pending_tilemap_update_source_data(&self.ram)
    }

    pub(crate) fn arbitrary_tilemap_destination(&self, slot: usize) -> u16 {
        self.game_state
            .display
            .arbitrary_tilemap_destination(&self.ram, slot)
    }

    pub(crate) fn bg1_wall_top_tilemap_buffer(&self) -> &[u8] {
        self.game_state
            .display
            .bg1_wall_top_tilemap_buffer(&self.ram)
    }

    pub(crate) fn bg1_wall_bottom_tilemap_buffer(&self) -> &[u8] {
        self.game_state
            .display
            .bg1_wall_bottom_tilemap_buffer(&self.ram)
    }

    pub(crate) fn vram_dma_source_bytes(&self, source_addr: usize, len: usize) -> Vec<u8> {
        let start = source_addr.min(self.ram.len());
        let end = source_addr.saturating_add(len).min(self.ram.len());
        (start..end).map(|address| self.read_wram_byte(address)).collect()
    }

    #[track_caller]
    pub(crate) fn write_vram_upload_buffer_byte(&mut self, offset: usize, value: u8) {
        self.vram_upload_mut().write_buffer_byte(offset, value);
    }

    #[track_caller]
    pub(crate) fn write_vram_upload_buffer_word(&mut self, offset: usize, value: u16) {
        self.vram_upload_mut().write_buffer_word(offset, value);
    }

    #[track_caller]
    pub(crate) fn write_vram_upload_tilemap_word(&mut self, offset: usize, value: u16) {
        self.vram_upload_mut().write_tilemap_word(offset, value);
    }

    pub(crate) fn write_overworld_vram_word(&mut self, word_index: usize, value: u16) {
        self.vram_upload_mut()
            .write_overworld_vram_word(word_index, value);
    }

    #[track_caller]
    pub(crate) fn write_vram_upload_absolute_byte(&mut self, address: usize, value: u8) {
        self.vram_upload_mut().write_absolute_byte(address, value);
    }

    #[track_caller]
    pub(crate) fn write_vram_upload_absolute_word(&mut self, address: usize, value: u16) {
        self.vram_upload_mut().write_absolute_word(address, value);
    }

    pub(crate) fn copy_vram_upload_buffer_bytes(&mut self, offset: usize, data: &[u8]) {
        self.vram_upload_mut().copy_buffer_bytes(offset, data);
    }

    pub(crate) fn terminate_vram_upload_buffer_at(&mut self, offset: usize) {
        self.vram_upload_mut().terminate_buffer_at(offset);
    }

    pub(crate) fn write_vram_upload_level_label_tiles(
        &mut self,
        left: &[u8; 14],
        right: &[u8; 14],
    ) {
        self.vram_upload_mut().write_level_label_tiles(left, right);
    }

    pub(crate) fn write_vram_upload_map16_update_packet(
        &mut self,
        address: usize,
        vram_pos: u16,
        tiles: [u16; 4],
    ) {
        self.vram_upload_mut()
            .write_map16_update_packet(address, vram_pos, tiles);
    }

    pub(crate) fn write_vram_upload_single_tile_stripe_packet(
        &mut self,
        address: usize,
        stripe: u16,
        tile: u16,
    ) {
        self.vram_upload_mut()
            .write_single_tile_stripe_packet(address, stripe, tile);
    }

    pub(crate) fn write_vram_upload_tile_stripe_sentinel(&mut self, address: usize) {
        self.vram_upload_mut().write_tile_stripe_sentinel(address);
    }

    pub(crate) fn set_vram_upload_cursor(&mut self, value: u16) {
        self.vram_upload_mut().set_offset(value);
    }

    pub(crate) fn clear_vram_upload_cursor(&mut self) {
        self.vram_upload_mut().clear_offset();
    }

    pub(crate) fn advance_vram_upload_cursor_by(&mut self, value: u16) -> u16 {
        self.vram_upload_mut().advance_offset_by(value)
    }

    /// Publish the CPU/OAM generation authored after an atomic item-graphics
    /// caller returns.  The source-authoritative terminal chest path and the
    /// legacy measured completion share this postlude, but own their interrupt
    /// and common suffix at different dispatch layers.

    pub fn vram(&self) -> &[u16] {
        &self.ppu.vram
    }

    /// Read-only access to the per-VRAM-slot logical CHR source table
    /// (animation-modeled asset renderer M1 bookkeeping).
    pub fn vram_chr_source(&self) -> &crate::chr_source::VramChrSourceTable {
        &self.vram_chr_source
    }

    /// Read-only access to the raw per-VRAM-slot CHR source table used by
    /// authoring/preview tooling. This table preserves sprite pack/tile identity
    /// even when the render source table is content-hashed for correctness.
    pub fn vram_chr_preview_source(&self) -> &crate::chr_source::VramChrSourceTable {
        &self.vram_chr_preview_source
    }

    pub fn vram_mut(&mut self) -> &mut [u16] {
        &mut self.ppu.vram
    }

    pub fn apply_link_graphics(&mut self, file: &[u8]) -> bool {
        if file.len() < 27 || &file[0..4] != b"ZSPR" {
            return false;
        }

        let Ok(pixel_offs) = read_le_u32(file, 9).map(|v| v as usize) else {
            return false;
        };
        let pixel_length = read_le_u16(file, 13) as usize;
        let Ok(palette_offs) = read_le_u32(file, 15).map(|v| v as usize) else {
            return false;
        };
        let palette_length = read_le_u16(file, 19) as usize;
        let pixel_end = match pixel_offs.checked_add(pixel_length) {
            Some(end) => end,
            None => return false,
        };
        let palette_end = match palette_offs.checked_add(palette_length) {
            Some(end) => end,
            None => return false,
        };
        if pixel_end > file.len() || palette_end > file.len() || pixel_length != 0x7000 {
            return false;
        }

        let Some(assets) = self.assets.as_mut() else {
            return false;
        };
        if assets.asset(57).map(|asset| asset.len()) != Some(0x7000)
            || assets.asset(81).map(|asset| asset.len()) != Some(150)
        {
            return false;
        }

        let Some(link_graphics) = assets.asset_mut(57) else {
            return false;
        };
        link_graphics.copy_from_slice(&file[pixel_offs..pixel_offs + 0x7000]);

        if palette_length >= 120 {
            let Some(armor_and_gloves) = assets.asset_mut(81) else {
                return false;
            };
            armor_and_gloves[..120].copy_from_slice(&file[palette_offs..palette_offs + 120]);
        }
        if palette_length >= 124 {
            self.gloves_color = [
                read_word_from_slice(file, palette_offs + 120),
                read_word_from_slice(file, palette_offs + 122),
            ];
        }

        true
    }
}
