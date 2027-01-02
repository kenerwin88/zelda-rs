//! CHR/tileset decompression, 3bpp-to-4bpp conversion, follower/mirror-warp sheets, and incremental VRAM uploads.

use super::*;
use zelda3_palette::sprite::EnvironmentPalette;

const TILE_BYTES_3BPP: usize = 24;
const TILE_BYTES_4BPP: usize = 32;

#[derive(Clone, Copy)]
enum PaletteHalf {
    Low,
    High,
}

/// The first two planes are interleaved. The third follows all eight rows.
/// In the upper palette half, only nontransparent pixels get the fourth bit.
fn expanded_tile_rows(
    data: &[u8],
    offset: usize,
    palette: PaletteHalf,
) -> impl Iterator<Item = [u8; 4]> + '_ {
    let byte = move |i: usize| data.get(offset + i).copied().unwrap_or(0);
    (0..8).map(move |row| {
        let lo = byte(row * 2);
        let hi = byte(row * 2 + 1);
        let upper = byte(16 + row);
        let mask = match palette {
            PaletteHalf::Low => 0,
            PaletteHalf::High => lo | hi | upper,
        };
        [lo, hi, upper, mask]
    })
}

impl ZeldaState {
    pub(in crate::zelda_rtl) fn load_item_gfx_into_wram_4bpp_buffer(&mut self) {
        let mut dst = 0x9480;
        dst = self.load_item_animation_gfx_one(dst, 7, 0, false);
        dst = self.load_item_animation_gfx_one(dst, 7, 1, false);
        dst = self.load_item_animation_gfx_one(dst, 3, 2, false);

        self.decompress_sprite_graphics_fixed_buffer(95, false);
        dst = self.load_item_animation_gfx_one(dst, 4, 3, true);
        dst = self.load_item_animation_gfx_one(dst, 3, 4, true);
        dst = self.load_item_animation_gfx_one(dst, 1, 5, true);
        dst = self.load_item_animation_gfx_one(dst, 4, 6, false);

        self.decompress_sprite_graphics_fixed_buffer(96, false);
        dst = self.load_item_animation_gfx_one(dst, 14, 7, true);
        dst = self.load_item_animation_gfx_one(dst, 7, 8, true);

        self.decompress_sprite_graphics_fixed_buffer(95, false);
        self.load_item_animation_gfx_one(dst, 2, 9, true);
        self.decompress_sprite_graphics_fixed_buffer(84, false);

        let tmp = self.graphics_primary_decompression_buffer(0x600);
        self.expand3_to_4_high_from_slice(0xa480, &tmp, 0, 0, 8);
        self.expand3_to_4_high_from_slice(0xa580, &tmp, 0x180, 0, 8);

        self.decompress_sprite_graphics_fixed_buffer(96, false);
        let tmp = self.graphics_primary_decompression_buffer(0x600);
        self.expand3_to_4_high_from_slice(0xb280, &tmp, 0, 0, 3);
        self.expand3_to_4_high_from_slice(0xb2e0, &tmp, 0x180, 0, 3);

        self.load_item_gfx_auxiliary();
    }

    pub(in crate::zelda_rtl) fn load_item_animation_gfx_one(
        &mut self,
        dst: usize,
        num: usize,
        r12: usize,
        from_temp: bool,
    ) -> usize {
        let Some(source) = (if from_temp {
            Some(self.graphics_primary_decompression_buffer(0x600))
        } else {
            self.asset_bytes(64, 0).map(Vec::from)
        }) else {
            return dst + 0x40 * num;
        };

        let src = ITEM_ANIMATION_GFX_SOURCE_GROUPS[r12] * 24;
        self.expand3_to_4_high_from_slice(dst, &source, src, 0, num);
        self.expand3_to_4_high_from_slice(dst + 0x20 * num, &source, src + 0x180, 0, num);
        dst + 0x40 * num
    }

    pub(in crate::zelda_rtl) fn load_item_gfx_auxiliary(&mut self) {
        self.decompress_background_graphics_fixed_buffer(0x0f);
        let tmp = self.graphics_primary_decompression_buffer(0x600);
        self.do3_to_4_low_16bit_from_slice(PEG_TILE_GFX_BUFFER, &tmp, 0, 16);

        self.decompress_sprite_graphics_fixed_buffer(0x58, false);
        let tmp = self.graphics_primary_decompression_buffer(0x600);
        self.do3_to_4_low_16bit_from_slice(0xb540, &tmp, 0, 32);

        self.decompress_background_graphics_fixed_buffer(0x05);
        let tmp = self.graphics_primary_decompression_buffer(0x600);
        self.do3_to_4_low_16bit_from_slice(0xbdc0, &tmp, 0x480, 2);
    }

    pub(in crate::zelda_rtl) fn load_follower_graphics(&mut self) {
        let first_sheet = self.game_state.sprites.follower_graphics_first_sheet();
        self.decompress_sprite_graphics_fixed_buffer(first_sheet, true);
        self.decompress_sprite_graphics_fixed_buffer(0x65, false);
        self.finish_follower_graphics_conversion();
    }

    pub(in crate::zelda_rtl) fn finish_follower_graphics_conversion(&mut self) {
        let follower = self.game_state.sprites.follower_runtime.indicator() as usize;
        let tmp = self.graphics_combined_decompression_buffers();
        let offset = FOLLOWER_GFX_DECOMPRESSION_OFFSETS
            .get(follower)
            .copied()
            .unwrap_or(0);
        self.do3_to_4_low_16bit_from_slice(0xb940, &tmp, offset, 0x20);
    }

    pub(in crate::zelda_rtl) fn decompress_sword_graphics(&mut self) {
        self.replay_trace_ram_watch("loadgfx-before-decompress-sword");
        self.decompress_sprite_graphics_fixed_buffer(0x5f, true);
        self.decompress_sprite_graphics_fixed_buffer(0x5e, false);
        let tmp = self.graphics_primary_decompression_buffer(0x600);
        let sword = self.game_state.inventory.items.sword_type() as usize;
        let src = SWORD_TYPE_TO_GFX_OFFSETS.get(sword).copied().unwrap_or(0);
        self.expand3_to_4_high_from_slice(0x9000, &tmp, src, 0, 12);
        self.expand3_to_4_high_from_slice(0x9180, &tmp, src + 0x180, 0, 12);
        self.replay_trace_ram_watch("loadgfx-after-decompress-sword");
    }

    pub(in crate::zelda_rtl) fn decompress_shield_graphics(&mut self) {
        self.replay_trace_ram_watch("loadgfx-before-decompress-shield");
        self.decompress_sprite_graphics_fixed_buffer(0x5f, true);
        self.decompress_sprite_graphics_fixed_buffer(0x5e, false);
        let tmp = self.graphics_combined_decompression_buffers();
        let shield = self.game_state.inventory.items.shield_type() as usize;
        let src = SHIELD_TYPE_TO_GFX_OFFSETS
            .get(shield)
            .copied()
            .unwrap_or(0x660);
        self.expand3_to_4_high_from_slice(0x9300, &tmp, src, 0, 6);
        self.expand3_to_4_high_from_slice(0x93c0, &tmp, src + 0x180, 0, 6);
        self.replay_trace_ram_watch("loadgfx-after-decompress-shield");
    }

    /// ROM: `EraseTileMaps_normal`
    pub(in crate::zelda_rtl) fn erase_tile_maps_normal(&mut self) {
        self.erase_tile_maps_words(0x01ec, 0x007f);
    }

    pub(in crate::zelda_rtl) fn erase_tile_maps_triforce(&mut self) {
        self.erase_tile_maps_words(0x007f, 0x00a9);
    }

    pub(super) fn erase_tile_maps_words(&mut self, bg_word: u16, bg3_word: u16) {
        self.ppu.vram[0x0000..0x2000].fill(bg_word);
        self.ppu.vram[0x6000..0x6800].fill(bg3_word);
    }

    pub(in crate::zelda_rtl) fn load_default_graphics(&mut self) {
        let Some(source) = self.asset_bytes(64, 0).map(Vec::from) else {
            return;
        };
        self.do3_to_4_high_to_vram(0x4000, &source, chr_source::CHR_KIND_SPRITE, 0);
        if crate::debug_env::var_os!("ZELDA3_DEBUG_DEFAULT_GFX").is_some() {
            eprintln!(
                "default_gfx source_len={} vram40b0={:04x} vram40b1={:04x} vram40b2={:04x} vram40b3={:04x}",
                source.len(),
                self.ppu.vram[0x40b0],
                self.ppu.vram[0x40b1],
                self.ppu.vram[0x40b2],
                self.ppu.vram[0x40b3],
            );
        }
        self.decompress_and_upload_2bpp(0x7000, 0x6a);
        self.decompress_and_upload_2bpp(0x7400, 0x6b);
        self.decompress_and_upload_2bpp(0x7800, 0x69);
    }

    pub(in crate::zelda_rtl) fn transfer_font_to_vram(&mut self) {
        let Some(font_pack) = self.asset_memblk(95, 0) else {
            return;
        };
        let font = find_index_in_memblk(font_pack, 0).ptr.to_vec();
        for i in 0..0x800 {
            self.ppu.vram[0x7000 + i] = read_word_from_slice(&font, i * 2);
        }
    }

    pub(in crate::zelda_rtl) fn decompress_and_upload_2bpp(&mut self, dst: usize, pack: usize) {
        let Some(data) = self.decompressed_sprite_graphics_data(pack) else {
            return;
        };
        self.copy_to_primary_decompression_buffer(&data);
        for i in 0..0x400 {
            self.ppu.vram[dst + i] = read_word_from_slice(&data, i * 2);
        }
    }

    pub(in crate::zelda_rtl) fn initialize_tilesets(&mut self) {
        self.load_common_sprites();
        let sprite =
            load_gfx_sprite_tileset(self.game_state.sprites.system.graphics_index() as usize);
        for (slot, pack) in sprite.into_iter().enumerate() {
            if pack != 0 {
                self.set_sprite_gfx_subset(slot, pack);
            }
            let selected = self.sprite_gfx_subset(slot) as usize;
            self.load_sprite_graphics(0x5000 + slot * 0x400, selected, 0x7800 + slot * 0x600);
        }

        let main = load_gfx_main_tileset(
            self.game_state.world.palette_theme.main_tile_theme_index() as usize,
        );
        let aux = load_gfx_aux_tileset(
            self.game_state.world.palette_theme.aux_tile_theme_index() as usize,
        );
        for slot in 0..4 {
            let pack = if aux[slot] != 0 {
                aux[slot]
            } else {
                main[slot + 3]
            };
            self.game_state.world.palette_theme.set_aux_bg_subset(slot, pack);
        }
        for (slot, &main_pack) in main.iter().enumerate() {
            let pack = if (3..7).contains(&slot) {
                self.game_state.world.palette_theme.aux_bg_subset(slot - 3)
            } else {
                main_pack
            };
            let buf = if (3..7).contains(&slot) {
                0x6000 + (slot - 3) * 0x600
            } else {
                GraphicsDecompressionScratch::primary_buffer_offset()
            };
            self.load_background_graphics(0x2000 + slot * 0x400, pack as usize, 7 - slot, buf);
        }
    }

    pub(in crate::zelda_rtl) fn load_common_sprites(&mut self) {
        let misc = self
            .game_state
            .world
            .palette_theme
            .misc_sprites_graphics_index();
        if let Some(source) = self.asset_bytes(64, misc as usize).map(Vec::from) {
            self.do3_to_4_high_to_vram(
                0x4400,
                &source,
                chr_source::CHR_KIND_SPRITE,
                u16::from(misc),
            );
        }
        if self.game_state.frame.main_module == 1 {
            let primary = GraphicsDecompressionScratch::primary_buffer_offset();
            self.load_sprite_graphics(0x4800, 0x5e, primary);
            self.load_sprite_graphics(0x4c00, 0x5f, primary);
        } else {
            if let Some(s6) = self.asset_bytes(64, 6).map(Vec::from) {
                self.do3_to_4_low_to_vram(0x4800, &s6, chr_source::CHR_KIND_SPRITE, 6);
            }
            if let Some(s7) = self.asset_bytes(64, 7).map(Vec::from) {
                self.do3_to_4_low_to_vram(0x4c00, &s7, chr_source::CHR_KIND_SPRITE, 7);
            }
        }
    }

    pub(in crate::zelda_rtl) fn load_sprite_graphics(
        &mut self,
        dst: usize,
        gfx_pack: usize,
        decompression_buffer_offset: usize,
    ) {
        let Some(stream) = self.sprite_graphics_decompression_stream(gfx_pack) else {
            return;
        };
        let data = decompress_asset(&stream);
        self.copy_decompressed_graphics_to(decompression_buffer_offset, &data);
        let buf = self.ram[decompression_buffer_offset..decompression_buffer_offset + 0x600]
            .to_vec();
        let high = matches!(gfx_pack, 0x52 | 0x53 | 0x5a | 0x5b | 0x5c | 0x5e | 0x5f);
        self.convert_3_to_4_to_vram(
            dst,
            &buf,
            chr_source::CHR_KIND_SPRITE,
            gfx_pack as u16,
            high,
        );
    }

    /// The first twelve sheets are contiguous raw 3bpp art. When a caller
    /// passes one to Decomp_spr, it is interpreted as a command stream and
    /// may read into the following raw sheet before reaching the terminator.
    /// Reassemble that native asset window instead of truncating at a tile
    /// sheet boundary.
    pub(super) fn sprite_graphics_decompression_stream(&self, sheet: usize) -> Option<Vec<u8>> {
        let mut stream = self.asset_bytes(64, sheet)?.to_vec();
        if sheet < 12 {
            for next in sheet + 1..12 {
                stream.extend_from_slice(self.asset_bytes(64, next)?);
            }
        }
        Some(stream)
    }

    pub(in crate::zelda_rtl) fn load_background_graphics(
        &mut self,
        dst: usize,
        gfx_pack: usize,
        slot: usize,
        decompression_buffer_offset: usize,
    ) {
        let Some(stream) = self.asset_bytes(65, gfx_pack) else {
            return;
        };
        let data = decompress_asset(stream);
        self.copy_decompressed_graphics_to(decompression_buffer_offset, &data);
        let buf = self.ram[decompression_buffer_offset..decompression_buffer_offset + 0x600]
            .to_vec();
        let theme = self.game_state.world.palette_theme.main_tile_theme_index();
        let high = if theme < 0x20 {
            slot >= 4
        } else {
            matches!(slot, 2 | 3 | 4 | 7)
        };
        self.convert_3_to_4_to_vram(dst, &buf, chr_source::CHR_KIND_BG, gfx_pack as u16, high);
    }

    pub(in crate::zelda_rtl) fn decompress_animated_dungeon_tiles(&mut self, pack: usize) {
        self.decompress_background_graphics_fixed_buffer(pack);
        let tmp = self.graphics_primary_decompression_buffer(0x600);
        self.do3_to_4_low_16bit_from_slice(0xa680, &tmp, 0, 48);

        self.decompress_background_graphics_fixed_buffer(0x5c);
        let tmp = self.graphics_primary_decompression_buffer(0x600);
        self.do3_to_4_low_16bit_from_slice(0xac80, &tmp, 0, 48);

        self.rotate_animated_dungeon_tile_planes();

        self.set_animated_tile_vram_destination_address(
            DUNGEON_ANIMATED_BG_VRAM_DESTINATION as u16,
        );
    }

    pub(in crate::zelda_rtl) fn decompress_sprite_graphics_to_buffer(
        &mut self,
        dst: usize,
        mut gfx: usize,
    ) -> usize {
        if gfx < 12 {
            gfx = 12;
        }
        let Some(data) = self.decompressed_sprite_graphics_data(gfx) else {
            return 0;
        };
        self.copy_decompressed_graphics_to(dst, &data)
    }

    pub(super) fn decompress_sprite_graphics_fixed_buffer(&mut self, gfx: usize, secondary: bool) -> usize {
        let dst = if secondary {
            GraphicsDecompressionScratch::secondary_buffer_offset()
        } else {
            GraphicsDecompressionScratch::primary_buffer_offset()
        };
        self.decompress_sprite_graphics_to_buffer(dst, gfx)
    }

    pub(in crate::zelda_rtl) fn decompress_background_graphics_to_buffer(
        &mut self,
        dst: usize,
        gfx: usize,
    ) -> usize {
        let Some(data) = self.decompressed_background_graphics_data(gfx) else {
            return 0;
        };
        self.copy_decompressed_graphics_to(dst, &data)
    }

    pub(super) fn decompress_background_graphics_fixed_buffer(&mut self, gfx: usize) -> usize {
        self.decompress_background_graphics_to_buffer(
            GraphicsDecompressionScratch::primary_buffer_offset(),
            gfx,
        )
    }

    pub(in crate::zelda_rtl) fn decompressed_sprite_graphics_data(&self, gfx: usize) -> Option<Vec<u8>> {
        let data = self.asset_bytes(64, gfx)?;
        if gfx < 103 && data.len() == 0x600 {
            Some(data.to_vec())
        } else {
            Some(decompress_asset(data))
        }
    }

    pub(in crate::zelda_rtl) fn decompressed_background_graphics_data(&self, gfx: usize) -> Option<Vec<u8>> {
        Some(decompress_asset(self.asset_bytes(65, gfx)?))
    }

    pub(in crate::zelda_rtl) fn expand3_to_4_high_from_slice(
        &mut self,
        mut dst: usize,
        data: &[u8],
        mut src: usize,
        base: usize,
        num: usize,
    ) {
        for _tile in 0..num {
            for [lo, hi, upper, mask] in expanded_tile_rows(data, src, PaletteHalf::High) {
                crate::types::ww_check(
                    crate::game_state::constants::MENU_PREV_JOYPAD_H,
                    2,
                    "Expand3To4High scratch",
                    u32::from(upper),
                );
                self.set_menu_prev_joypad_scratch_word(u16::from(upper));
                self.write_expanded_graphics_tile_row(dst, lo, hi, upper, mask);
                dst += 2;
            }
            dst += 16;
            src += TILE_BYTES_3BPP;
            if (src.wrapping_sub(base) & 0x78) == 0 {
                src += 0x180;
            }
        }
    }

    #[track_caller]
    pub(in crate::zelda_rtl) fn do3_to_4_high_16bit_from_slice(
        &mut self,
        dst: usize,
        data: &[u8],
        src: usize,
        num: usize,
    ) {
        self.expand_tiles_to_wram(dst, data, src, num, PaletteHalf::High);
    }

    pub(in crate::zelda_rtl) fn do3_to_4_low_16bit_from_slice(
        &mut self,
        dst: usize,
        data: &[u8],
        src: usize,
        num: usize,
    ) {
        self.expand_tiles_to_wram(dst, data, src, num, PaletteHalf::Low);
    }

    fn expand_tiles_to_wram(
        &mut self,
        dst: usize,
        data: &[u8],
        src: usize,
        count: usize,
        palette: PaletteHalf,
    ) {
        for tile in 0..count {
            let rows = expanded_tile_rows(data, src + tile * TILE_BYTES_3BPP, palette);
            let base = dst + tile * TILE_BYTES_4BPP;
            for (row, [lo, hi, upper, mask]) in rows.enumerate() {
                self.write_expanded_graphics_tile_row(base + row * 2, lo, hi, upper, mask);
            }
        }
    }

    pub(in crate::zelda_rtl) fn do3_to_4_high_to_vram(
        &mut self,
        dst: usize,
        data: &[u8],
        chr_kind: u8,
        chr_pack: u16,
    ) {
        self.convert_3_to_4_to_vram(dst, data, chr_kind, chr_pack, true);
    }

    pub(in crate::zelda_rtl) fn do3_to_4_low_to_vram(
        &mut self,
        dst: usize,
        data: &[u8],
        chr_kind: u8,
        chr_pack: u16,
    ) {
        self.convert_3_to_4_to_vram(dst, data, chr_kind, chr_pack, false);
    }

    pub(super) fn convert_3_to_4_to_vram(
        &mut self,
        dst: usize,
        data: &[u8],
        chr_kind: u8,
        chr_pack: u16,
        high: bool,
    ) {
        self.vram_chr_source.record_tiles(dst, 64, chr_kind, chr_pack);
        self.vram_chr_preview_source
            .record_tiles(dst, 64, chr_kind, chr_pack);
        let palette = if high { PaletteHalf::High } else { PaletteHalf::Low };
        for tile in 0..64 {
            let rows = expanded_tile_rows(data, tile * TILE_BYTES_3BPP, palette);
            let base = dst + tile * 16;
            for (row, [lo, hi, p2, p3]) in rows.enumerate() {
                self.ppu.vram[base + row] = u16::from_le_bytes([lo, hi]);
                self.ppu.vram[base + 8 + row] = u16::from_le_bytes([p2, p3]);
            }
        }
        if matches!(
            chr_kind,
            chr_source::CHR_KIND_BG | chr_source::CHR_KIND_SPRITE
        ) {
            self.tag_stream_content_hash(dst, 64);
        }
    }

    /// ROM: `Graphics_LoadChrHalfSlot`
    pub(in crate::zelda_rtl) fn graphics_load_chr_half_slot(&mut self) {
        let request = self.game_state.display.chr_halfslot_request;
        if request == 0 {
            return;
        }
        let index = usize::from(request - 1);
        if let Some(sp6) = GRAPHICS_LOAD_SP6[index] {
            self.set_sp6r_indoors(sp6 as u8);
            self.select_overworld_aux_palette_offset();
            if request == 1 {
                self.set_sp6r_indoors(EnvironmentPalette::AmberAndClay as u8);
                self.palette_load_sprite_environment_with_cycle_scope();
            } else {
                self.palette_load_sprite_environment_dungeon_with_cycle_scope();
            }
            self.signals_mut().increment_cgram_update_flag();
        }

        // Odd requests start a pair. Even requests finish it on the next call.
        let finishing_pair = request & 1 == 0;
        self.increment_chr_halfslot_request();
        if finishing_pair {
            self.clear_chr_halfslot_request();
        }
        if request == 2 {
            self.clear_custom_spell_animation();
        }

        // Request 18 repeats the first half, including its destination page.
        let (target_page, source_offset) = if finishing_pair && request != 18 {
            (0x46, 0x300)
        } else {
            (0x44, 0)
        };
        self.set_nmi_load_target_page(target_page);
        self.request_graphics_upload(GraphicsUpload::HalfSheet);

        let pack = match GRAPHICS_HALF_SLOT_PACKS[index] {
            1 => self
                .game_state
                .world
                .palette_theme
                .misc_sprites_graphics_index(),
            pack => pack,
        };
        self.load_chr_half_slot_pack(usize::from(pack), source_offset);
    }

    fn load_chr_half_slot_pack(&mut self, pack: usize, source_offset: usize) {
        let Some(data) = self
            .asset_bytes(64, pack)
            .and_then(|bytes| bytes.get(source_offset..))
        else {
            return;
        };
        // Stage only this half before mutating WRAM. Ignore any incomplete final tile.
        let mut half = [0; 0x300];
        let len = data.len().min(half.len());
        half[..len].copy_from_slice(&data[..len]);
        self.expand_tiles_to_wram(
            NMI_BG_CHAR_HALF_BUFFER,
            &half[..len],
            0,
            len / TILE_BYTES_3BPP,
            PaletteHalf::High,
        );
    }

    pub(in crate::zelda_rtl) fn recover_peg_gfx_from_mapping(&mut self) {
        if self
            .game_state
            .dungeon
            .environment
            .orange_blue_barrier_state()
            != 0
        {
            self.dungeon_update_peg_gfx_buffer(0x180, 0);
        } else {
            self.dungeon_update_peg_gfx_buffer(0, 0x180);
        }
    }

    /// ROM: `EraseTileMaps_dungeonmap`
    pub(in crate::zelda_rtl) fn erase_tile_maps_dungeonmap(&mut self) {
        self.erase_tile_maps_words(0x0300, 0x007f);
    }

    pub(in crate::zelda_rtl) fn decompress_animated_overworld_tiles(&mut self, a: u8) {
        self.decompress_background_graphics_fixed_buffer(a as usize);
        let tmp = self.graphics_primary_decompression_buffer(0x600);
        self.do3_to_4_low_16bit_from_slice(0xa680, &tmp, 0, 64);

        self.decompress_background_graphics_fixed_buffer(a.wrapping_add(1) as usize);
        let tmp = self.graphics_primary_decompression_buffer(0x600);
        self.do3_to_4_low_16bit_from_slice(0xae80, &tmp, 0, 32);
        self.set_animated_tile_vram_destination_address(
            OVERWORLD_ANIMATED_BG_VRAM_DESTINATION as u16,
        );
        self.animated_tile_pack = a as u16;
    }

    /// ROM: `WriteTo4BPPBuffer_at_7F4000`
    pub(in crate::zelda_rtl) fn write_to4_bpp_buffer_at_7f4000(&mut self, a: u8) {
        let src = ANIMATED_SPRITE_TILE_SOURCE_OFFSETS
            .get(a as usize)
            .copied()
            .unwrap_or(0);
        let tmp = self.graphics_combined_decompression_buffers();
        self.expand3_to_4_high_from_slice(0xbd40, &tmp, src, 0, 2);
        self.expand3_to_4_high_from_slice(0xbd80, &tmp, src + 0x180, 0, 2);
    }

    /// ROM: `DecodeAnimatedSpriteTile_variable`
    pub(in crate::zelda_rtl) fn decode_animated_sprite_tile_variable(&mut self, a: u8) {
        self.replay_trace_ram_watch("loadgfx-before-decode-animated-sprite-tile");
        let secondary_sheet = animated_sprite_tile_secondary_sheet(a);
        self.decompress_sprite_graphics_fixed_buffer(secondary_sheet.into(), true);
        self.decompress_sprite_graphics_fixed_buffer(0x5a, false);
        self.write_to4_bpp_buffer_at_7f4000(a);
        self.replay_trace_ram_watch("loadgfx-after-decode-animated-sprite-tile");
    }

    /// ROM: `LoadTransAuxGFX`
    pub(in crate::zelda_rtl) fn load_trans_aux_gfx(&mut self) {
        let p = load_gfx_aux_tileset(
            self.game_state.world.palette_theme.aux_tile_theme_index() as usize
        );
        for (i, pack) in p.iter().copied().enumerate() {
            if pack != 0 {
                self.set_aux_bg_subset_pack(i, pack);
                assert_eq!(
                    self.decompress_background_graphics_to_buffer(
                        0x6000 + 0x600 * i,
                        pack as usize
                    ),
                    0x600
                );
            }
        }
        self.gfx_load_sprites_inner(0x7800);
    }

    /// ROM: `LoadTransAuxGFX_sprite`
    pub(in crate::zelda_rtl) fn load_trans_aux_gfx_sprite(&mut self) {
        self.gfx_load_sprites_inner(0x7800);
    }

    /// ROM: `Gfx_LoadSpritesInner`
    pub(in crate::zelda_rtl) fn gfx_load_sprites_inner(&mut self, dst: usize) {
        let p = load_gfx_sprite_tileset(self.game_state.sprites.system.graphics_index() as usize);
        for (i, pack) in p.iter().copied().enumerate() {
            if pack != 0 {
                self.set_sprite_gfx_subset(i, pack);
            }
            assert_eq!(
                self.decompress_sprite_graphics_to_buffer(
                    dst + 0x600 * i,
                    self.sprite_gfx_subset(i) as usize
                ),
                0x600
            );
        }
        self.reset_incremental_vram_upload_counter();
    }

    pub(in crate::zelda_rtl) fn reload_previously_loaded_sheets(&mut self) {
        self.decompress_background_graphics_to_buffer(
            0x6000,
            self.game_state.world.palette_theme.aux_bg_subset(0) as usize,
        );
        self.decompress_background_graphics_to_buffer(
            0x6600,
            self.game_state.world.palette_theme.aux_bg_subset(1) as usize,
        );
        self.decompress_background_graphics_to_buffer(
            0x6c00,
            self.game_state.world.palette_theme.aux_bg_subset(2) as usize,
        );
        self.decompress_background_graphics_to_buffer(
            0x7200,
            self.game_state.world.palette_theme.aux_bg_subset(3) as usize,
        );
        self.decompress_sprite_graphics_to_buffer(
            0x7800,
            self.game_state.sprites.workspace.graphics_subset(0) as usize,
        );
        self.decompress_sprite_graphics_to_buffer(
            0x7e00,
            self.game_state.sprites.workspace.graphics_subset(1) as usize,
        );
        self.decompress_sprite_graphics_to_buffer(
            0x8400,
            self.game_state.sprites.workspace.graphics_subset(2) as usize,
        );
        self.decompress_sprite_graphics_to_buffer(
            0x8a00,
            self.game_state.sprites.workspace.graphics_subset(3) as usize,
        );
        self.reset_incremental_vram_upload_counter();
    }

    /// ROM: `Attract_DecompressStoryGFX`
    pub(in crate::zelda_rtl) fn attract_decompress_story_gfx(&mut self) {
        self.decompress_sprite_graphics_to_buffer(
            GraphicsDecompressionScratch::primary_buffer_offset(),
            0x67,
        );
        self.decompress_sprite_graphics_to_buffer(0x14800, 0x68);
    }

    pub(in crate::zelda_rtl) fn animate_mirror_warp(&mut self) {
        let st = self.overworld().map_ui.map_state() as usize;
        self.overworld_mut().map_ui.increment_map_state();
        let upload = match st {
            1 => GraphicsUpload::BackgroundPage0,
            2 => GraphicsUpload::BackgroundPage1,
            3 => GraphicsUpload::BackgroundPage2,
            4 => GraphicsUpload::BackgroundPage3,
            11 => GraphicsUpload::SpriteHalfPage,
            12 => GraphicsUpload::SpritePage2,
            13 => GraphicsUpload::SpritePage3,
            _ => GraphicsUpload::Idle,
        };
        self.request_graphics_upload(upload);
        // The mirror transition also stores the request byte in the core latch.
        self.set_core_update_disable_flag(upload.into());
        let xt = if self.game_state.world.location.overworld_screen_index() & 0x40 != 0 {
            8
        } else {
            0
        };

        match st {
            0 => {
                if self.game_state.inventory.mirror_warp.increment_load_step_counter() != 32 {
                    self.overworld_mut().map_ui.set_map_state(0);
                } else {
                    self.set_target_overworld_warp_to_pyramid();
                }
            }
            1 => {
                self.animate_mirror_warp_decompress_new_tile_sets();
                self.decompress_background_graphics_to_buffer(
                    GraphicsDecompressionScratch::primary_buffer_offset(),
                    MIRROR_WARP_BG_PACK_SEQUENCE[xt] as usize,
                );
                self.decompress_background_graphics_to_buffer(
                    GraphicsDecompressionScratch::secondary_buffer_offset(),
                    MIRROR_WARP_BG_PACK_SEQUENCE[xt + 1] as usize,
                );
                let tmp = self.graphics_combined_decompression_buffers();
                self.do3_to_4_high_16bit_from_slice(LOAD_GFX_MESSAGING_BUF_LOAD_GFX, &tmp, 0, 64);
                self.do3_to_4_low_16bit_from_slice(NMI_BG_CHAR_BUFFER_1, &tmp, 0x600, 64);
            }
            2 => {
                self.decompress_background_graphics_to_buffer(
                    GraphicsDecompressionScratch::primary_buffer_offset(),
                    MIRROR_WARP_BG_PACK_SEQUENCE[xt + 2] as usize,
                );
                self.decompress_background_graphics_to_buffer(
                    GraphicsDecompressionScratch::secondary_buffer_offset(),
                    MIRROR_WARP_BG_PACK_SEQUENCE[xt + 3] as usize,
                );
                let tmp = self.graphics_combined_decompression_buffers();
                self.do3_to_4_low_16bit_from_slice(LOAD_GFX_MESSAGING_BUF_LOAD_GFX, &tmp, 0, 64);
                self.do3_to_4_high_16bit_from_slice(NMI_BG_CHAR_BUFFER_1, &tmp, 0x600, 64);
            }
            3 => {
                self.decompress_background_graphics_to_buffer(
                    GraphicsDecompressionScratch::primary_buffer_offset(),
                    self.game_state.world.palette_theme.aux_bg_subset(1) as usize,
                );
                self.decompress_background_graphics_to_buffer(
                    GraphicsDecompressionScratch::secondary_buffer_offset(),
                    self.game_state.world.palette_theme.aux_bg_subset(2) as usize,
                );
                let tmp = self.graphics_combined_decompression_buffers();
                self.do3_to_4_high_16bit_from_slice(LOAD_GFX_MESSAGING_BUF_LOAD_GFX, &tmp, 0, 128);
            }
            4 => {
                self.decompress_background_graphics_to_buffer(
                    GraphicsDecompressionScratch::primary_buffer_offset(),
                    MIRROR_WARP_BG_PACK_SEQUENCE[xt + 4] as usize,
                );
                self.decompress_background_graphics_to_buffer(
                    GraphicsDecompressionScratch::secondary_buffer_offset(),
                    MIRROR_WARP_BG_PACK_SEQUENCE[xt + 5] as usize,
                );
                let tmp = self.graphics_combined_decompression_buffers();
                self.do3_to_4_low_16bit_from_slice(LOAD_GFX_MESSAGING_BUF_LOAD_GFX, &tmp, 0, 128);
            }
            5 => {
                self.pre_overworld_load_overlays();
                if matches!(
                    self.game_state.world.location.overworld_screen_index(),
                    27 | 91
                ) {
                    self.display_update().set_sub_screen_layers(1);
                }
                self.frame_mut().decrement_submodule();
                self.request_graphics_upload(GraphicsUpload::OverlaySecondHalf);
                self.set_core_update_disable_flag(12);
            }
            6 | 9 => {
                self.request_graphics_upload(GraphicsUpload::OverlayFirstHalf);
                self.set_core_update_disable_flag(13);
            }
            7 => {
                self.overworld_draw_screen_at_current_mirror_position();
                self.increment_core_update_disable_flag();
            }
            8 => {
                self.follower_link_state_mut().set_blink_countdown(0x90);
                self.mirror_warp_load_sprites_and_colors_after_blink();
                self.request_graphics_upload(GraphicsUpload::OverlaySecondHalf);
                self.set_core_update_disable_flag(12);
            }
            10 => {
                let t = self.game_state.world.location.overworld_screen_index() & 0xbf;
                self.decompress_animated_overworld_tiles(if matches!(t, 3 | 5 | 7) {
                    0x58
                } else {
                    0x5a
                });
            }
            11 => {
                let t = self.game_state.world.location.overworld_screen_index();
                self.display_update().set_sub_screen_layers(matches!(
                    t,
                    0 | 0x70 | 0x40 | 0x5b | 3 | 5 | 7 | 0x43 | 0x45 | 0x47
                ) as u8);
                let Some(data) = self
                    .asset_bytes(64, MIRROR_WARP_BG_PACK_SEQUENCE[xt + 6] as usize)
                    .map(Vec::from)
                else {
                    return;
                };
                self.do3_to_4_high_16bit_from_slice(LOAD_GFX_MESSAGING_BUF_LOAD_GFX, &data, 0, 64);
            }
            12 => {
                self.decompress_sprite_graphics_to_buffer(
                    GraphicsDecompressionScratch::primary_buffer_offset(),
                    self.game_state.sprites.workspace.graphics_subset(0) as usize,
                );
                self.decompress_sprite_graphics_to_buffer(
                    GraphicsDecompressionScratch::secondary_buffer_offset(),
                    self.game_state.sprites.workspace.graphics_subset(1) as usize,
                );
                let tmp = self.graphics_combined_decompression_buffers();
                if matches!(
                    self.game_state.sprites.workspace.graphics_subset(0),
                    0x52 | 0x53 | 0x5a | 0x5b
                ) {
                    self.do3_to_4_high_16bit_from_slice(
                        LOAD_GFX_MESSAGING_BUF_LOAD_GFX,
                        &tmp,
                        0,
                        64,
                    );
                } else {
                    self.do3_to_4_low_16bit_from_slice(
                        LOAD_GFX_MESSAGING_BUF_LOAD_GFX,
                        &tmp,
                        0,
                        64,
                    );
                }
                self.do3_to_4_low_16bit_from_slice(NMI_BG_CHAR_BUFFER_1, &tmp, 0x600, 64);
            }
            13 => {
                self.decompress_sprite_graphics_to_buffer(
                    GraphicsDecompressionScratch::primary_buffer_offset(),
                    self.game_state.sprites.workspace.graphics_subset(2) as usize,
                );
                self.decompress_sprite_graphics_to_buffer(
                    GraphicsDecompressionScratch::secondary_buffer_offset(),
                    self.game_state.sprites.workspace.graphics_subset(3) as usize,
                );
                let tmp = self.graphics_combined_decompression_buffers();
                self.do3_to_4_low_16bit_from_slice(LOAD_GFX_MESSAGING_BUF_LOAD_GFX, &tmp, 0, 128);
                self.handle_followers_after_mirroring();
            }
            14 => {
                self.overworld_mut().map_ui.set_map_state(14);
            }
            _ => {}
        }
    }

    /// ROM: `AnimateMirrorWarp_DecompressNewTileSets`
    pub(in crate::zelda_rtl) fn animate_mirror_warp_decompress_new_tile_sets(&mut self) {
        let main_tile_set = load_gfx_main_tileset(
            self.game_state.world.palette_theme.main_tile_theme_index() as usize,
        );
        let aux_tile_set = load_gfx_aux_tileset(
            self.game_state.world.palette_theme.aux_tile_theme_index() as usize,
        );
        self.game_state.world.palette_theme.set_aux_bg_subset(
            0,
            if aux_tile_set[0] != 0 {
                aux_tile_set[0]
            } else {
                main_tile_set[3]
            },
        );
        self.game_state.world.palette_theme.set_aux_bg_subset(
            1,
            if aux_tile_set[1] != 0 {
                aux_tile_set[1]
            } else {
                main_tile_set[4]
            },
        );
        self.game_state.world.palette_theme.set_aux_bg_subset(
            2,
            if aux_tile_set[2] != 0 {
                aux_tile_set[2]
            } else {
                main_tile_set[5]
            },
        );
        self.game_state.world.palette_theme.set_aux_bg_subset(
            3,
            if aux_tile_set[3] != 0 {
                aux_tile_set[3]
            } else {
                main_tile_set[6]
            },
        );

        let p = load_gfx_sprite_tileset(self.game_state.sprites.system.graphics_index() as usize);
        for (i, pack) in p.iter().copied().enumerate() {
            if pack != 0 {
                self.set_sprite_gfx_subset(i, pack);
            }
        }
    }

    /// ROM: `Graphics_IncrementalVRAMUpload`
    pub(in crate::zelda_rtl) fn graphics_incremental_vram_upload(&mut self) {

        let k = self
            .game_state
            .display
            .incremental_vram_upload_counter_usize();
        if k == 16 {

            return;
        }

        self.queue_tilemap_update(
            INCREMENTAL_VRAM_UPLOAD_DESTINATIONS[k],
            INCREMENTAL_VRAM_UPLOAD_SOURCES[k],
        );
        // Tag the per-frame animated-sprite CHR with an INJECTIVE logical source.
        // This streams the 4 per-area sprite gfx subsets (64 tiles each) to VRAM
        // 0x5000-0x5fff, 16 tiles per frame: chunk `k` fills VRAM page (0x50+k)
        // with subset `k/4`, sub-chunk `k%4`. `initialize_tilesets` already tagged
        // this region once via `load_sprite_graphics`, but with a possibly-stale /
        // zero `graphics_subset` (e.g. pack=0 when a subset was never set), while
        // the real animated content is re-DMA'd here every frame — leaving the
        // logical key (sprite, pack=0, tile_off) non-injective. Re-tag with the
        // LIVE subset pack so `(kind, pack, tile_off)` maps 1:1 to the pixels.
        let subset = k / 4;
        let pack = self.sprite_gfx_subset(subset) as u16;
        let dst_word = (INCREMENTAL_VRAM_UPLOAD_DESTINATIONS[k] as usize) << 8;
        let base_off = ((k % 4) * 16) as u16;
        self.vram_chr_source.record_tiles_from(
            dst_word,
            16,
            chr_source::CHR_KIND_SPRITE,
            pack,
            base_off,
        );
        self.vram_chr_preview_source.record_tiles_from(
            dst_word,
            16,
            chr_source::CHR_KIND_SPRITE,
            pack,
            base_off,
        );
        self.increment_vram_upload_counter();

    }

    pub(in crate::zelda_rtl) fn prep_trans_aux_gfx(&mut self) {
        let tmp = self.staged_bg_and_sprite_decompression_buffers();
        self.do3_to_4_high_16bit_from_slice(LOAD_GFX_MESSAGING_BUF_LOAD_GFX, &tmp, 0, 0x40);
        if self.game_state.world.palette_theme.aux_tile_theme_index() >= 32 {
            self.do3_to_4_high_16bit_from_slice(NMI_BG_CHAR_BUFFER_1, &tmp, 0x600, 0x80);
            self.do3_to_4_low_16bit_from_slice(0x11800, &tmp, 0x1200, 0x40);
        } else {
            self.do3_to_4_low_16bit_from_slice(NMI_BG_CHAR_BUFFER_1, &tmp, 0x600, 0xc0);
        }
    }

    /// ROM: `LoadNewSpriteGFXSet`
    pub(in crate::zelda_rtl) fn load_new_sprite_gfx_set(&mut self) {
        let tmp = self.graphics_sprite_decompression_buffer_tail();
        self.do3_to_4_low_16bit_from_slice(LOAD_GFX_MESSAGING_BUF_LOAD_GFX, &tmp, 0, 0xc0);
        if matches!(
            self.game_state.sprites.workspace.graphics_subset(3),
            0x52 | 0x53 | 0x5a | 0x5b
        ) {
            self.do3_to_4_high_16bit_from_slice(0x11800, &tmp, 0x1200, 0x40);
        } else {
            self.do3_to_4_low_16bit_from_slice(0x11800, &tmp, 0x1200, 0x40);
        }
    }

    /// ROM: `Attract_LoadBG3GFX`
    pub(in crate::zelda_rtl) fn attract_load_bg3_gfx(&mut self) {
        self.decompress_and_upload_2bpp(0x7800, 0x67);
    }

    /// Reconstruct logical CHR source tags from live `GameState` theme and subset
    /// mirrors after seeding a foreign machine snapshot (pure metadata; never alters VRAM).
    pub(crate) fn reconstitute_vram_chr_sources_from_state(&mut self) {
        self.vram_chr_source = chr_source::VramChrSourceTable::new();
        self.vram_chr_preview_source = chr_source::VramChrSourceTable::new();

        self.vram_chr_source
            .record_tiles(0x4000, 64, chr_source::CHR_KIND_SPRITE, 0);
        self.vram_chr_preview_source
            .record_tiles(0x4000, 64, chr_source::CHR_KIND_SPRITE, 0);

        let misc = u16::from(self.game_state.world.palette_theme.misc_sprites_graphics_index());
        self.vram_chr_source
            .record_tiles(0x4400, 64, chr_source::CHR_KIND_SPRITE, misc);
        self.vram_chr_preview_source
            .record_tiles(0x4400, 64, chr_source::CHR_KIND_SPRITE, misc);

        let (pack_48, pack_4c) = if self.game_state.frame.main_module == 1 {
            (0x5e, 0x5f)
        } else {
            (6, 7)
        };
        self.vram_chr_source
            .record_tiles(0x4800, 64, chr_source::CHR_KIND_SPRITE, pack_48);
        self.vram_chr_preview_source
            .record_tiles(0x4800, 64, chr_source::CHR_KIND_SPRITE, pack_48);
        self.vram_chr_source
            .record_tiles(0x4c00, 64, chr_source::CHR_KIND_SPRITE, pack_4c);
        self.vram_chr_preview_source
            .record_tiles(0x4c00, 64, chr_source::CHR_KIND_SPRITE, pack_4c);

        for slot in 0..4 {
            let pack = u16::from(self.sprite_gfx_subset(slot));
            let dst = 0x5000 + slot * 0x400;
            self.vram_chr_source
                .record_tiles(dst, 64, chr_source::CHR_KIND_SPRITE, pack);
            self.vram_chr_preview_source
                .record_tiles(dst, 64, chr_source::CHR_KIND_SPRITE, pack);
        }

        let main = load_gfx_main_tileset(
            self.game_state.world.palette_theme.main_tile_theme_index() as usize,
        );
        for (slot, &main_pack) in main.iter().enumerate() {
            let pack = if (3..7).contains(&slot) {
                self.game_state.world.palette_theme.aux_bg_subset(slot - 3)
            } else {
                main_pack
            };
            let dst = 0x2000 + slot * 0x400;
            self.vram_chr_source
                .record_tiles(dst, 64, chr_source::CHR_KIND_BG, u16::from(pack));
            self.vram_chr_preview_source
                .record_tiles(dst, 64, chr_source::CHR_KIND_BG, u16::from(pack));
        }

        self.animated_tile_pack = if !self.game_state.world.location.is_indoors() {
            let area = self.game_state.world.location.overworld_screen_index() & 0x3f;
            if matches!(area, 0x03 | 0x05 | 0x07) {
                0x5a
            } else {
                0x58
            }
        } else {
            0x5b
        };
    }
}

impl crate::game_state::SpriteState {
    pub(super) fn follower_graphics_first_sheet(&self) -> usize {
        let follower = self.follower_runtime.indicator() as usize;
        let mut yv = 0x64;
        if follower != 1 {
            yv = 0x66;
            if follower >= 9 {
                yv = 0x59;
                if follower >= 12 {
                    yv = 0x58;
                }
            }
        }
        yv
    }
}

#[cfg(test)]
mod tile_tests {
    use super::*;

    #[test]
    fn expanded_rows_preserve_transparency_and_pad_missing_planes() {
        let mut data = [0; 18];
        data[1..3].copy_from_slice(&[0x80, 0x40]);
        data[17] = 0x20;
        let mut high = expanded_tile_rows(&data, 1, PaletteHalf::High);
        assert_eq!(high.next(), Some([0x80, 0x40, 0x20, 0xe0]));
        assert_eq!(high.count(), 7);
        let low = expanded_tile_rows(&data, 1, PaletteHalf::Low).next();
        assert_eq!(low, Some([0x80, 0x40, 0x20, 0]));
        let partial = expanded_tile_rows(&data[..2], 1, PaletteHalf::High).next();
        assert_eq!(partial, Some([0x80, 0, 0, 0x80]));
        assert!(expanded_tile_rows(&[], 0, PaletteHalf::High).all(|row| row == [0; 4]));
    }
}
