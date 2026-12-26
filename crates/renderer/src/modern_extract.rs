use crate::gpu_frame::GpuFrame;
use crate::modern_assets::{atlas_entry_for_tilemap_entry, ModernTileAtlasAsset};
use crate::modern_frame::{
    ModernFrame, ModernIndexSpriteInstance, ModernIndexTileInstance, ModernTileInstance,
    ModernVwfGlyphRun,
};
use crate::modern_index_atlas::{index_cell_for_tilemap_entry, ModernIndexAtlas, ModernIndexTile};
use crate::modern_source_atlas::source_cell_by_indices;
use crate::modern_sprite_atlas::{sprite_index_cell, ModernSpriteIndexAtlas};
use std::collections::{HashMap, HashSet};

#[derive(Clone)]
pub struct AssetResolvedModernFrame {
    pub frame: ModernFrame,
    pub bg_cells: Vec<ModernIndexTile>,
    pub sprite_cells: Vec<ModernIndexTile>,
    pub unresolved_stats: crate::modern_software::VariantAtlasRenderStats,
    pub missing_sources: Vec<MissingAssetSource>,
}

impl AssetResolvedModernFrame {
    pub fn has_unresolved_sources(&self) -> bool {
        self.unresolved_stats.unkeyed_fallback_draws != 0
    }

    pub fn missing_source_count(&self) -> usize {
        self.missing_sources.len()
    }

    pub fn missing_source_report(&self, max_samples: usize) -> String {
        format_missing_asset_source_report(&self.missing_sources, max_samples)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MissingAssetSurface {
    Bg,
    Sprite,
}

impl MissingAssetSurface {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Bg => "bg",
            Self::Sprite => "sprite",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MissingAssetSource {
    pub surface: MissingAssetSurface,
    pub layer_index: Option<u8>,
    pub cell_id: u32,
    pub screen_x: i16,
    pub screen_y: i16,
    pub palette: u8,
    pub instance_source_key: u64,
    pub cell_source_key: Option<u64>,
    pub source_kind: Option<u8>,
    pub source_pack: Option<u16>,
    pub source_tile_off: Option<u16>,
    pub chr_slot: Option<u32>,
    pub tile_number: Option<u16>,
    pub tilemap_word: Option<u16>,
    pub pattern_hash: Option<u32>,
}

impl MissingAssetSource {
    pub fn describe(&self) -> String {
        let cell_key = self
            .cell_source_key
            .map(|key| format!("0x{key:016x}"))
            .unwrap_or_else(|| "missing-cell".to_string());
        match self.surface {
            MissingAssetSurface::Bg => {
                let mut out = format!(
                    "bg{} cell={} xy=({}, {}) pal={} inst_key=0x{:016x} cell_key={}",
                    self.layer_index.unwrap_or(0),
                    self.cell_id,
                    self.screen_x,
                    self.screen_y,
                    self.palette,
                    self.instance_source_key,
                    cell_key
                );
                if let (Some(kind), Some(pack), Some(tile_off)) =
                    (self.source_kind, self.source_pack, self.source_tile_off)
                {
                    out.push_str(&format!(
                        " src=(kind={kind},pack=0x{pack:04x},tile_off=0x{tile_off:04x})"
                    ));
                }
                if let Some(slot) = self.chr_slot {
                    out.push_str(&format!(" slot=0x{slot:03x}"));
                }
                if let Some(tile_number) = self.tile_number {
                    out.push_str(&format!(" tile=0x{tile_number:03x}"));
                }
                if let Some(tilemap_word) = self.tilemap_word {
                    out.push_str(&format!(" word=0x{tilemap_word:04x}"));
                }
                if let Some(pattern_hash) = self.pattern_hash {
                    out.push_str(&format!(" pattern_hash=0x{pattern_hash:08x}"));
                }
                out
            }
            MissingAssetSurface::Sprite => format!(
                "sprite cell={} xy=({}, {}) pal={} cell_key={}",
                self.cell_id, self.screen_x, self.screen_y, self.palette, cell_key
            ),
        }
    }
}

pub fn format_missing_asset_source_report(
    missing_sources: &[MissingAssetSource],
    max_samples: usize,
) -> String {
    if missing_sources.is_empty() || max_samples == 0 {
        return String::new();
    }
    let sample_count = missing_sources.len().min(max_samples);
    let mut report = format!("missing_sources={} samples=[", missing_sources.len());
    for (idx, missing) in missing_sources.iter().take(sample_count).enumerate() {
        if idx != 0 {
            report.push_str("; ");
        }
        report.push_str(&missing.describe());
    }
    if missing_sources.len() > sample_count {
        report.push_str("; ...");
    }
    report.push(']');
    report
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct MissingAssetCandidate {
    source_kind: u8,
    source_pack: u16,
    source_tile_off: u16,
    chr_slot: u32,
    tile_number: u16,
    tilemap_word: u16,
    pattern_hash: u32,
}

// Per SNES PPU OBSEL: maps obj_size (3-bit index) to [small_px, large_px].
// Copied from sprite_renderer::SPRITE_SIZES so the modern OAM enumeration matches
// the classic resolver's size selection exactly.
const SPRITE_SIZES: [[u8; 2]; 8] = [
    [8, 16],
    [8, 32],
    [8, 64],
    [16, 32],
    [16, 64],
    [32, 64],
    [16, 32],
    [16, 32],
];

/// Screen Y of an OBJ 8×8 tile, honoring the SNES 256-line OBJ-Y wrap. The classic
/// `resolve_obj_pixels` visibility test is `row = (line - yy) & 0xff < size`, i.e. a
/// sprite whose unwrapped top sits at/below the bottom edge (`top_y + sty*8 >= 224`)
/// reappears at the TOP via the mod-256 wrap (high-Y sprites — e.g. statue tops that
/// straddle scanline 0). Remapping such a tile's screen Y by `-256` reproduces that
/// wrap exactly: tiles in 249..262 become -7..6 (visible at top); 224..248 become
/// -32..-8 (off-screen either way). The per-pixel clip then handles the boundary.
fn obj_tile_screen_y(top_y: i32, sty: i32, top_crop: u8) -> i16 {
    let y = top_y + sty * 8;
    (if y >= 224 { y - 256 } else { y } - i32::from(top_crop)) as i16
}

/// Replicate the SNES per-scanline OBJ range/time-over limits (max 32 sprites and
/// 34 tile-columns per scanline) EXACTLY as `sprite_renderer::resolve_obj_pixels`
/// selects them, returning — per scanline 0..224 — the `(sprite_num, tile_left_x)`
/// tile-columns that survive the budget and are therefore actually drawn.
///
/// The modern OBJ compositor is instance-based (one instance per 8×8 tile) and
/// otherwise draws every sprite, so without this it renders sprites the real PPU
/// drops on crowded scanlines (e.g. frame 198300: 33 sprites on lines 118-119 →
/// classic drops sprite_num≥66, modern kept it → a 30px right-edge diff). Each
/// emitted instance is gated per-row against this table via `row_mask`.
fn compute_obj_drawn_tiles(frame: &GpuFrame<'_>) -> Vec<Vec<(u8, i16)>> {
    let oam = frame.oam;
    let obj = &frame.obj;
    let extra = frame.extra_left_right as i32;
    let right_edge = 256 + extra;
    let mut drawn: Vec<Vec<(u8, i16)>> = vec![Vec::new(); 224];

    let top_crop = i32::from(frame.scanout_top_crop);
    for line in (1 + top_crop)..=(224 + top_crop) {
        // +1 sentinel: 33 sprites → the 33rd sprite is the one that makes the
        // counter hit 0 and is NOT drawn (range over).
        let mut sprites_left = 33i32;
        // (sprite_num, draw_x, hpos, size, visible_tiles)
        let mut sprites: Vec<(usize, i32, i32, i32, i32)> = Vec::with_capacity(34);

        for sprite_num in 0..128usize {
            let idx = sprite_num * 2;
            let oam0 = oam.get(idx).copied().unwrap_or(0);
            let yy = (((oam0 >> 8) as i32) + 1) & 0xff;
            if yy == 0xf0 {
                continue;
            }
            let row = (line - yy) & 0xff;
            let hi_word = oam.get(0x100 + idx / 16).copied().unwrap_or(0);
            let hi_bits = (hi_word >> (idx % 16)) as i32;
            let sprite_size =
                SPRITE_SIZES[(obj.obj_size & 7) as usize][((hi_bits >> 1) & 1) as usize] as i32;
            if row >= sprite_size {
                continue;
            }
            let object_x = (oam0 & 0xff) as i32 + (hi_bits & 1) * 256;
            // Snes9x S9xSetupOBJ (normal FirstSprite case): OAM X 256..511 is
            // HPos -256..-1, and HPos == -256 counts as HPos 0 for the range
            // and tile budget while DrawOBJS still positions it at X = 256, so
            // it consumes its whole width without drawing a pixel.
            let hpos_raw = if object_x >= 256 {
                object_x - 512
            } else {
                object_x
            };
            let hpos = if hpos_raw == -256 { 0 } else { hpos_raw };
            if !(hpos > -(sprite_size + extra) && hpos <= right_edge) {
                continue;
            }
            sprites_left -= 1;
            if sprites_left == 0 {
                break;
            }
            // GFX.OBJVisibleTiles[S]: tiles whose left edge is left of the
            // right screen edge (a tile starting exactly at X = 256 does not
            // count), clipped on the left to the tiles reaching X >= -7.
            let visible_tiles = if hpos < -extra {
                (sprite_size + hpos + extra + 7) >> 3
            } else if hpos + sprite_size > right_edge - 1 {
                (right_edge - hpos + 7) >> 3
            } else {
                sprite_size >> 3
            };
            let draw_x = if hpos_raw == -256 { right_edge } else { hpos };
            sprites.push((sprite_num, draw_x, hpos, sprite_size, visible_tiles));
        }

        let out_y = (line - 1 - top_crop) as usize;
        // Snes9x DrawOBJS: `tiles` starts at 34 minus every in-range sprite's
        // visible tiles; each sprite in range order adds its count back and is
        // skipped whole while the running total stays <= 0. The boundary
        // sprite draws only while `--t >= 0`, where a column at X == 256 still
        // decrements `t` but draws nothing (route frames 141125 and 1155743).
        let total_tiles: i32 = sprites.iter().map(|s| s.4).sum();
        let mut running = 34 - total_tiles;
        for (sprite_num, draw_x, _hpos, sprite_size, visible_tiles) in sprites {
            running += visible_tiles;
            if running <= 0 {
                continue;
            }
            let mut t = running;
            let mut col = 0;
            while col < sprite_size {
                let x = draw_x + col;
                if x > right_edge {
                    break;
                }
                if x >= -7 - extra {
                    t -= 1;
                    if t >= 0 && x != right_edge {
                        drawn[out_y].push((sprite_num as u8, x as i16));
                    }
                }
                col += 8;
            }
        }
    }

    drawn
}

/// Per-row visibility mask (bit r = output row `screen_y + r` survives the OBJ
/// per-scanline budget) for a tile of `sprite_num` whose left edge is `screen_x`.
fn obj_row_mask(drawn: &[Vec<(u8, i16)>], sprite_num: usize, screen_x: i16, screen_y: i16) -> u8 {
    let mut mask = 0u8;
    for r in 0..8i32 {
        let dy = screen_y as i32 + r;
        if (0..224).contains(&dy)
            && drawn[dy as usize]
                .iter()
                .any(|&(sn, tx)| sn as usize == sprite_num && tx == screen_x)
        {
            mask |= 1 << r;
        }
    }
    mask
}

/// Decode OAM into palette-index sprite-tile instances, mirroring the per-sprite,
/// per-8×8-tile ENUMERATION of `sprite_renderer::resolve_obj_pixels` (NOT its
/// per-pixel resolver).
///
/// For each of the 128 OAM sprites: skip the off-screen sentinel (`y == 0xf0`),
/// derive size from `obj.obj_size` + the OAM hi-table, cull horizontally exactly
/// like the reference, then emit one `ModernIndexSpriteInstance` per 8×8 tile whose
/// UNFLIPPED pattern is present in `atlas` for `(context, effective_tile)`. The
/// instance carries the OAM palette/priority/flip; the renderer (Task 5) applies
/// `hflip`/`vflip` to the cell's 8×8 pixels.
pub fn extract_modern_sprites(
    frame: &GpuFrame<'_>,
    atlas: &ModernSpriteIndexAtlas,
    context: u64,
) -> Vec<ModernIndexSpriteInstance> {
    let oam = frame.oam;
    let obj = &frame.obj;
    let drawn = compute_obj_drawn_tiles(frame);
    let mut out = Vec::new();

    for sprite_num in 0..128usize {
        let idx = sprite_num * 2;
        let oam0 = oam.get(idx).copied().unwrap_or(0);

        // Off-screen sentinel: the game parks hidden sprites at y == 0xf0.
        let y_byte = ((oam0 >> 8) & 0xff) as i32;
        if y_byte == 0xf0 {
            continue;
        }
        // On-screen top row = ((Y+1)&0xff) - 1 (= Y for Y < 0xff), matching the
        // reference's `yy = ((oam0>>8)+1)&0xff` then `out_y = line - 1`.
        let top_y = ((y_byte + 1) & 0xff) - 1;

        let hi_word = oam.get(0x100 + idx / 16).copied().unwrap_or(0);
        let hi_bits = (hi_word >> (idx % 16)) as i32;
        let size = SPRITE_SIZES[(obj.obj_size & 7) as usize][((hi_bits >> 1) & 1) as usize] as i32;

        let object_x = (oam0 & 0xff) as i32 + (hi_bits & 1) * 256;
        // extra_left_right = 0: replicate the reference's horizontal cull.
        if object_x > 256 && object_x + size - 1 < 512 {
            continue;
        }
        let mut x = object_x;
        if x >= 256 {
            x -= 512;
        }
        if x <= -size {
            continue;
        }

        let oam1 = oam.get(idx + 1).copied().unwrap_or(0);
        let hflip = oam1 & 0x4000 != 0;
        let vflip = oam1 & 0x8000 != 0;
        let palette = ((oam1 & 0x0e00) >> 9) as u8;
        let priority = ((oam1 & 0x3000) >> 12) as u8;
        let bank: u16 = if oam1 & 0x0100 != 0 { 256 } else { 0 };
        let tile_row_base = ((oam1 & 0xff) >> 4) as i32;
        let tile_col_base = (oam1 & 0x0f) as i32;

        let tiles_per_side = size / 8;
        for sty in 0..tiles_per_side {
            for stx in 0..tiles_per_side {
                // Source tile honoring flip at TILE granularity (matches the
                // reference's used_col = hflip ? size-1-col : col, taken >> 3).
                let src_col_tile = if hflip { tiles_per_side - 1 - stx } else { stx };
                let src_row_tile = if vflip { tiles_per_side - 1 - sty } else { sty };
                let used_tile = (((tile_row_base + src_row_tile) << 4)
                    | ((tile_col_base + src_col_tile) & 0x0f))
                    as u16;
                let effective_tile = bank + used_tile;

                let screen_x = (x + stx * 8) as i16;
                let screen_y = obj_tile_screen_y(top_y, sty, frame.scanout_top_crop);
                let row_mask = obj_row_mask(&drawn, sprite_num, screen_x, screen_y);
                if row_mask == 0 {
                    continue; // fully dropped by the per-scanline OBJ budget
                }
                let Some(cell) = sprite_index_cell(atlas, context, effective_tile) else {
                    continue;
                };
                out.push(ModernIndexSpriteInstance {
                    cell_id: cell.id,
                    screen_x,
                    screen_y,
                    palette,
                    priority,
                    hflip,
                    vflip,
                    row_mask,
                });
            }
        }
    }

    out
}

/// Decode one SNES 4bpp 8×8 OBJ/BG tile from live VRAM into 64 palette indices
/// (row-major, 0–15). `chr_base_words` is the VRAM word base of the CHR page;
/// `tilemap_entry` carries the tile number in bits [9:0] and flip in bits 14/15.
///
/// Mirrors `decode_snes_4bpp_tile_indices` in the binary: each 8×8 tile occupies
/// 16 words (two bitplane words per row, planes 0+1 then 2+3), pixel x=0 is the
/// MSB. Call with NO flip bits to obtain the UNFLIPPED pattern (the renderer
/// applies hflip/vflip when sampling the cell).
pub fn decode_snes_4bpp_tile_indices(
    vram: &[u16],
    chr_base_words: usize,
    tilemap_entry: u16,
) -> [u8; 64] {
    let tile_number = usize::from(tilemap_entry & 0x03ff);
    let hflip = tilemap_entry & 0x4000 != 0;
    let vflip = tilemap_entry & 0x8000 != 0;
    let tile_base = chr_base_words + tile_number * 16;
    let mut out = [0u8; 64];
    for y in 0..8usize {
        let source_y = if vflip { 7 - y } else { y };
        let w01 = vram.get(tile_base + source_y).copied().unwrap_or(0);
        let w23 = vram.get(tile_base + 8 + source_y).copied().unwrap_or(0);
        let (bp0, bp1) = ((w01 & 0xff) as u8, (w01 >> 8) as u8);
        let (bp2, bp3) = ((w23 & 0xff) as u8, (w23 >> 8) as u8);
        for x in 0..8usize {
            let source_x = if hflip { x } else { 7 - x };
            let bit = 1u8 << source_x;
            out[y * 8 + x] = ((bp0 & bit != 0) as u8)
                | (((bp1 & bit != 0) as u8) << 1)
                | (((bp2 & bit != 0) as u8) << 2)
                | (((bp3 & bit != 0) as u8) << 3);
        }
    }
    out
}

/// Decode one SNES 2bpp 8×8 tile from live VRAM into 64 palette indices (0–3),
/// applying `tilemap_entry` flip. Each tile occupies 8 words (one word = two
/// bitplanes per row); pixel x=0 is the MSB. Used for BG3 in PPU mode 1 (the
/// dungeon HUD/message layer), which is 2bpp — decoding it as 4bpp reads adjacent
/// tile data as planes 2/3 and produces garbage indices.
pub fn decode_snes_2bpp_tile_indices(
    vram: &[u16],
    chr_base_words: usize,
    tilemap_entry: u16,
) -> [u8; 64] {
    let tile_number = usize::from(tilemap_entry & 0x03ff);
    let hflip = tilemap_entry & 0x4000 != 0;
    let vflip = tilemap_entry & 0x8000 != 0;
    let tile_base = chr_base_words + tile_number * 8;
    let mut out = [0u8; 64];
    for y in 0..8usize {
        let source_y = if vflip { 7 - y } else { y };
        let w01 = vram.get(tile_base + source_y).copied().unwrap_or(0);
        let (bp0, bp1) = ((w01 & 0xff) as u8, (w01 >> 8) as u8);
        for x in 0..8usize {
            let source_x = if hflip { x } else { 7 - x };
            let bit = 1u8 << source_x;
            out[y * 8 + x] = ((bp0 & bit != 0) as u8) | (((bp1 & bit != 0) as u8) << 1);
        }
    }
    out
}

/// Extract a dungeon `ModernFrame` whose BG tile patterns are decoded from LIVE
/// VRAM (not the static `dungeon_index_tiles` atlas), returning the decoded cell
/// set alongside.
///
/// The static dungeon atlas bakes each `(theme, tile#)` pattern from a snapshot of
/// CHR, but several dungeon BG tiles are ANIMATED — their CHR is re-DMA'd into VRAM
/// each frame (e.g. the animated floor tile #255, water/lava). A fixed atlas cannot
/// follow that, so those tiles render with a stale palette index. Because the
/// dungeon floor is composited as backdrop + BG1-subscreen color-math, a stale BG1
/// index shows up as a ~1-LSB-low blended floor versus the classic renderer (which
/// reads live VRAM). Decoding the BG CHR straight from `frame.vram` — exactly as
/// `extract_modern_sprites_from_vram` does for OBJ — makes BG byte-exact with the
/// classic PPU.
///
/// BG1/BG2 (4bpp) and BG3 (the 2bpp HUD/message layer in mode 1) are all decoded.
/// BG3 is decoded as 2bpp (8 words/tile) and its classic CGRAM mapping
/// (`cgram_idx = palette*4 + pal_idx`, low CGRAM, 4 colors/palette — see
/// `bg_layer.wgsl`) is BAKED into the cell indices, with the instance palette set
/// to 0 so the compositor's `cgram_rgba[palette*16 + index]` resolves to
/// `cgram_rgba[cgram_idx]` exactly like the classic renderer. This makes the
/// dungeon HUD (LIFE/hearts/magic/items) render correctly.
/// Geometry (64×64 four-quadrant tilemap, main||sub visibility, scroll) matches
/// [`extract_modern_frame_with_dungeon_atlas`]. Cells are deduplicated by
/// `(layer CHR base, tile# + flip, bpp)` and store the FLIP-BAKED 8×8 pattern (the
/// dungeon composite samples cells without re-applying flip). The backdrop is set
/// from CGRAM[0] (the classic main color-math operand for backdrop pixels).
pub fn extract_modern_dungeon_frame_from_vram(
    frame: &GpuFrame<'_>,
) -> (ModernFrame, Vec<ModernIndexTile>) {
    let mut modern = extract_modern_frame(frame);
    fill_modern_cgram_colors(&mut modern, frame, true);

    let mut cells: Vec<ModernIndexTile> = Vec::new();
    // key: (CHR word base, tilemap word masked to tile#+flip) -> cell id
    let mut cell_ids: crate::fast_hash::FxHashMap<(usize, u16), u32> =
        crate::fast_hash::FxHashMap::default();

    // BG1 (floor/statues, the subscreen color-math operand) and BG2 (walls) are
    // decoded as 4bpp; BG3 (the 2bpp HUD/message layer in mode 1) is decoded as
    // 2bpp with its CGRAM mapping baked into the cell (see below) so the dungeon
    // HUD renders correctly.
    for layer_index in 0..3usize {
        // BG3 in PPU mode 1 is 2bpp; BG1/BG2 are 4bpp.
        let is_2bpp = layer_index == 2;
        let enabled_main = frame.screen_enabled[0] & (1 << layer_index) != 0;
        let enabled_sub = frame.screen_enabled[1] & (1 << layer_index) != 0;
        let enabled = enabled_main || enabled_sub;
        modern.bg_layers[layer_index].enabled_main = enabled;
        modern.bg_layers[layer_index].enabled_sub = enabled_sub;
        modern.bg_layers[layer_index].scroll_x = frame.bg[layer_index].h_scroll;
        modern.bg_layers[layer_index].scroll_y = frame.bg[layer_index].v_scroll;
        if !enabled {
            continue;
        }
        let base = frame.bg[layer_index].tilemap_adr as usize;
        let chr_base = frame.bg[layer_index].tile_adr as usize;
        let h_scroll = frame.bg[layer_index].h_scroll;
        let v_scroll = frame.bg[layer_index].v_scroll;
        let wide = frame.bg[layer_index].tilemap_wider;
        let tall = frame.bg[layer_index].tilemap_higher;
        let cols = if wide { 64usize } else { 32 };
        let rows = if tall { 64usize } else { 32 };
        for ty in 0..rows {
            for tx in 0..cols {
                let q = (if wide && tx >= 32 { 1 } else { 0 })
                    + (if tall && ty >= 32 {
                        if wide {
                            2
                        } else {
                            1
                        }
                    } else {
                        0
                    });
                let within = (ty % 32) * 32 + (tx % 32);
                let addr = base + q * 0x400 + within;
                let entry_word = *frame.vram.get(addr).unwrap_or(&0);
                if entry_word == 0 {
                    continue;
                }
                // tile number (bits 0-9) + flip (bits 14/15); palette/priority dropped.
                let pattern_key = entry_word & 0xc3ff;
                let palette = ((entry_word >> 10) & 7) as u8;
                // For 2bpp BG3 the palette is baked into the cell, so the dedup
                // key includes palette bits. The 4bpp path keeps palette on the
                // instance and keys only on tile number plus flip.
                let (map_base, map_key) = if is_2bpp {
                    (chr_base | (1usize << 28), entry_word & 0xdfff)
                } else {
                    (chr_base, pattern_key)
                };
                let cell_id = *cell_ids.entry((map_base, map_key)).or_insert_with(|| {
                    let indices = if is_2bpp {
                        let raw = decode_snes_2bpp_tile_indices(
                            frame.bg_vram.unwrap_or(frame.vram),
                            chr_base,
                            pattern_key,
                        );
                        let mut baked = [0u8; 64];
                        for (b, &p) in baked.iter_mut().zip(raw.iter()) {
                            *b = if p == 0 { 0 } else { palette * 4 + p };
                        }
                        baked
                    } else {
                        decode_snes_4bpp_tile_indices(
                            frame.bg_vram.unwrap_or(frame.vram),
                            chr_base,
                            pattern_key,
                        )
                    };
                    let id = cells.len() as u32;
                    cells.push(ModernIndexTile {
                        id,
                        indices,
                        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
                        hflip: false,
                        vflip: false,
                    });
                    id
                });
                let bg_w = (cols * 8) as i32;
                let bg_h = (rows * 8) as i32;
                let mut sx = ((tx * 8) as i32 - h_scroll as i32).rem_euclid(bg_w);
                if sx >= 256 {
                    sx -= bg_w;
                }
                // Snes9x RenderLine stores `VOffset + 1`; bake that hardware
                // fetch offset into the instance before torus wrapping.
                let mut sy =
                    ((ty * 8) as i32 - v_scroll as i32 - 1 - i32::from(frame.scanout_top_crop))
                        .rem_euclid(bg_h);
                if sy >= 224 {
                    sy -= bg_h;
                }
                modern.bg_layers[layer_index]
                    .index_tiles
                    .push(ModernIndexTileInstance {
                        cell_id,
                        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
                        screen_x: sx as i16,
                        screen_y: sy as i16,
                        palette: if is_2bpp { 0 } else { palette },
                        hflip: false,
                        vflip: false,
                        priority: entry_word & 0x2000 != 0,
                    });
            }
        }
    }
    (modern, cells)
}

/// Live-VRAM BG decode for the OVERWORLD (PPU mode 1, main module 9).
///
/// The overworld uses the same SNES BG structure as the dungeon — BG1/BG2 are
/// 4bpp, BG3 is the 2bpp HUD/message layer, all addressed through
/// `frame.bg[layer].tilemap_adr` / `tile_adr` in `frame.vram` — so it shares the
/// dungeon's mode-agnostic live-VRAM decoder verbatim: live tilemap/CHR read, the
/// SNES +1 vertical fetch offset, scroll-wrap (torus) for wide/tall maps, the
/// `cgram_rgba` fill, BG3 2bpp CGRAM baking, and `enabled_main || enabled_sub`
/// visibility. This replaces the STATIC index atlas (which cannot follow the
/// overworld's per-frame animated CHR / palette), making the overworld BG
/// byte-exact with the classic PPU the same way the dungeon already is.
///
/// `extract_modern_dungeon_frame_from_vram` is genuinely mode-independent (it reads
/// only `frame.bg[]`/`frame.vram`/`frame.cgram`/`frame.screen_enabled`), so this is
/// a thin alias rather than a copy; both modes drive the same decode path.
pub fn extract_modern_frame_from_vram(frame: &GpuFrame<'_>) -> (ModernFrame, Vec<ModernIndexTile>) {
    extract_modern_dungeon_frame_from_vram(frame)
}

/// Decode OAM into palette-index sprite-tile instances AND their UNIQUE 8×8 tile
/// patterns decoded from LIVE VRAM, mirroring the per-sprite, per-8×8-tile
/// ENUMERATION of `extract_modern_sprites` (same culling, sizes, flip, bank, and
/// tile addressing).
///
/// Unlike the static-atlas variant, this resolves each sprite tile's pixels from
/// the current frame's sprite CHR (`frame.obj.tile_adr1` / `tile_adr2`, selected
/// by the OAM bank bit) in `frame.vram`. Sprite CHR is DMA'd per frame, so this is
/// the only way modern rendering can follow animations (Link's poses, dynamic
/// sprites) — a fixed `(context, tile)` atlas cannot.
///
/// Returns `(cells, instances)`: `cells` is the deduplicated set of UNFLIPPED 8×8
/// patterns (sequential ids, ready for `draw_modern_sprites_indexed`); each
/// instance references its pattern by `cell_id` and carries the OAM
/// palette/priority/flip and on-screen position. Fully transparent (all-zero)
/// patterns are skipped.
pub fn extract_modern_sprites_from_vram(
    frame: &GpuFrame<'_>,
) -> (Vec<ModernIndexTile>, Vec<ModernIndexSpriteInstance>) {
    use std::collections::HashMap;

    let oam = frame.oam;
    let obj = &frame.obj;
    let obj_vram = frame.obj_vram();
    let drawn = compute_obj_drawn_tiles(frame);
    let mut cells: Vec<ModernIndexTile> = Vec::new();
    let mut pattern_ids: HashMap<[u8; 64], u32> = HashMap::new();
    let mut out = Vec::new();

    for sprite_num in 0..128usize {
        let idx = sprite_num * 2;
        let oam0 = oam.get(idx).copied().unwrap_or(0);

        // Off-screen sentinel: the game parks hidden sprites at y == 0xf0.
        let y_byte = ((oam0 >> 8) & 0xff) as i32;
        if y_byte == 0xf0 {
            continue;
        }
        let top_y = ((y_byte + 1) & 0xff) - 1;

        let hi_word = oam.get(0x100 + idx / 16).copied().unwrap_or(0);
        let hi_bits = (hi_word >> (idx % 16)) as i32;
        let size = SPRITE_SIZES[(obj.obj_size & 7) as usize][((hi_bits >> 1) & 1) as usize] as i32;

        let object_x = (oam0 & 0xff) as i32 + (hi_bits & 1) * 256;
        if object_x > 256 && object_x + size - 1 < 512 {
            continue;
        }
        let mut x = object_x;
        if x >= 256 {
            x -= 512;
        }
        if x <= -size {
            continue;
        }

        let oam1 = oam.get(idx + 1).copied().unwrap_or(0);
        let hflip = oam1 & 0x4000 != 0;
        let vflip = oam1 & 0x8000 != 0;
        let palette = ((oam1 & 0x0e00) >> 9) as u8;
        let priority = ((oam1 & 0x3000) >> 12) as u8;
        // Decode from the correct CHR page directly (the OAM bank bit selects the
        // word base), so `used_tile` stays 0..255 within that page.
        let bank_base = if oam1 & 0x0100 != 0 {
            obj.tile_adr2
        } else {
            obj.tile_adr1
        };
        let tile_row_base = ((oam1 & 0xff) >> 4) as i32;
        let tile_col_base = (oam1 & 0x0f) as i32;

        let tiles_per_side = size / 8;
        for sty in 0..tiles_per_side {
            for stx in 0..tiles_per_side {
                let src_col_tile = if hflip { tiles_per_side - 1 - stx } else { stx };
                let src_row_tile = if vflip { tiles_per_side - 1 - sty } else { sty };
                let used_tile = (((tile_row_base + src_row_tile) << 4)
                    | ((tile_col_base + src_col_tile) & 0x0f))
                    as u16;

                // Decode the UNFLIPPED 8×8 pattern (no flip bits): the renderer
                // applies hflip/vflip per instance when sampling the cell.
                let indices =
                    decode_snes_4bpp_tile_indices(obj_vram, bank_base as usize, used_tile);

                // Skip fully transparent tiles to avoid cluttering the cell set.
                if indices.iter().all(|&i| i == 0) {
                    continue;
                }

                let screen_x = (x + stx * 8) as i16;
                let screen_y = obj_tile_screen_y(top_y, sty, frame.scanout_top_crop);
                let row_mask = obj_row_mask(&drawn, sprite_num, screen_x, screen_y);
                if row_mask == 0 {
                    continue; // fully dropped by the per-scanline OBJ budget
                }

                let cell_id = *pattern_ids.entry(indices).or_insert_with(|| {
                    let id = cells.len() as u32;
                    cells.push(ModernIndexTile {
                        id,
                        indices,
                        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
                        hflip: false,
                        vflip: false,
                    });
                    id
                });

                out.push(ModernIndexSpriteInstance {
                    cell_id,
                    screen_x,
                    screen_y,
                    palette,
                    priority,
                    hflip,
                    vflip,
                    row_mask,
                });
            }
        }
    }

    (cells, out)
}

/// Decoded visual fields from a single SNES BG tilemap entry (u16).
///
/// Bits [9:0]  → tile_number
/// Bits [12:10] → palette
/// Bit  13     → priority
/// Bit  14     → hflip
/// Bit  15     → vflip
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModernTileFields {
    pub tile_number: u16,
    pub palette: u8,
    pub priority: bool,
    pub hflip: bool,
    pub vflip: bool,
}

/// Decode one SNES BG tilemap entry word into its visual sub-fields.
pub fn decode_snes_tilemap_entry(entry: u16) -> ModernTileFields {
    ModernTileFields {
        tile_number: entry & 0x03ff,
        palette: ((entry >> 10) & 0x07) as u8,
        priority: entry & 0x2000 != 0,
        hflip: entry & 0x4000 != 0,
        vflip: entry & 0x8000 != 0,
    }
}

/// Extract frame-level visual state and BG tile instances from a `GpuFrame` into a `ModernFrame`,
/// mapping each tilemap entry to its atlas tile via `atlas_entry_for_tilemap_entry`.
///
/// Loops layers 0..3, gates on the main-screen enable bit, reads VRAM tilemap entries,
/// skips zeroes, looks up the atlas entry, and pushes a `ModernTileInstance` for each hit.
/// Screen position is `col*8 - h_scroll` / `row*8 - v_scroll`.
pub fn extract_modern_frame_with_atlas(
    frame: &GpuFrame<'_>,
    atlas: &ModernTileAtlasAsset,
) -> ModernFrame {
    let mut modern = extract_modern_frame(frame);
    for layer_index in 0..3usize {
        let enabled_main = frame.screen_enabled[0] & (1 << layer_index) != 0;
        modern.bg_layers[layer_index].enabled_main = enabled_main;
        modern.bg_layers[layer_index].enabled_sub =
            frame.screen_enabled[1] & (1 << layer_index) != 0;
        modern.bg_layers[layer_index].scroll_x = frame.bg[layer_index].h_scroll;
        modern.bg_layers[layer_index].scroll_y = frame.bg[layer_index].v_scroll;
        if !enabled_main {
            continue;
        }
        let base = frame.bg[layer_index].tilemap_adr as usize;
        for row in 0..32usize {
            for col in 0..32usize {
                let entry_word = *frame.vram.get(base + row * 32 + col).unwrap_or(&0);
                if entry_word == 0 {
                    continue;
                }
                let Some(atlas_entry) = atlas_entry_for_tilemap_entry(atlas, entry_word) else {
                    continue;
                };
                let fields = decode_snes_tilemap_entry(entry_word);
                let scale = atlas.atlas_scale.max(1);
                modern.bg_layers[layer_index]
                    .tiles
                    .push(ModernTileInstance {
                        atlas_id: atlas_entry.id,
                        atlas_x_px: atlas_entry.atlas_x_px,
                        atlas_y_px: atlas_entry.atlas_y_px,
                        atlas_width_px: atlas_entry.atlas_width_px,
                        atlas_height_px: atlas_entry.atlas_height_px,
                        screen_width_px: atlas_entry.atlas_width_px / scale,
                        screen_height_px: atlas_entry.atlas_height_px / scale,
                        screen_x: (col * 8) as i16 - frame.bg[layer_index].h_scroll as i16,
                        screen_y: (row * 8) as i16
                            - frame.bg[layer_index].v_scroll as i16
                            - i16::from(frame.scanout_top_crop),
                        palette: fields.palette,
                        priority: u8::from(fields.priority),
                        // atlas bakes the word's flip into the cell appearance; do not re-apply
                        // flip here — doing so would double-flip asymmetric tiles.
                        hflip: false,
                        vflip: false,
                        transparent_color_zero: true,
                    });
            }
        }
    }
    modern
}

/// Extract frame-level visual state and indexed BG tile instances from a `GpuFrame`
/// into a `ModernFrame`, using a palette-index atlas.
///
/// Sets `cgram_rgba` from `frame.cgram`. For layers 0..3 enabled on the main screen,
/// reads the 32×32 tilemap from `frame.bg[layer].tilemap_adr`, looks up each nonzero
/// word in the index atlas (by `word & 0xC3FF`), and pushes a `ModernIndexTileInstance`
/// with the per-word palette, screen position, and `hflip/vflip` fixed false (the atlas
/// index pattern already bakes flip).
pub fn extract_modern_frame_with_index_atlas(
    frame: &GpuFrame<'_>,
    atlas: &ModernIndexAtlas,
) -> ModernFrame {
    let mut modern = extract_modern_frame(frame);
    fill_modern_cgram_colors(&mut modern, frame, false);
    for layer_index in 0..3usize {
        let enabled_main = frame.screen_enabled[0] & (1 << layer_index) != 0;
        modern.bg_layers[layer_index].enabled_main = enabled_main;
        modern.bg_layers[layer_index].enabled_sub =
            frame.screen_enabled[1] & (1 << layer_index) != 0;
        modern.bg_layers[layer_index].scroll_x = frame.bg[layer_index].h_scroll;
        modern.bg_layers[layer_index].scroll_y = frame.bg[layer_index].v_scroll;
        if !enabled_main {
            continue;
        }
        let base = frame.bg[layer_index].tilemap_adr as usize;
        let h_scroll = frame.bg[layer_index].h_scroll;
        let v_scroll = frame.bg[layer_index].v_scroll;
        for row in 0..32usize {
            for col in 0..32usize {
                let entry_word = *frame.vram.get(base + row * 32 + col).unwrap_or(&0);
                if entry_word == 0 {
                    continue;
                }
                let Some(cell) = index_cell_for_tilemap_entry(atlas, entry_word) else {
                    continue;
                };
                modern.bg_layers[layer_index]
                    .index_tiles
                    .push(ModernIndexTileInstance {
                        cell_id: cell.id,
                        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
                        screen_x: (col * 8) as i16 - h_scroll as i16,
                        screen_y: (row * 8) as i16
                            - v_scroll as i16
                            - i16::from(frame.scanout_top_crop),
                        palette: ((entry_word >> 10) & 7) as u8,
                        hflip: false,
                        vflip: false,
                        priority: entry_word & 0x2000 != 0,
                    });
            }
        }
    }
    modern
}

/// Extract frame-level visual state and indexed BG tile instances from a `GpuFrame`
/// into a `ModernFrame`, using a dungeon palette-index atlas keyed by `(theme, graphics_key)`.
///
/// Sets `cgram_rgba` from `frame.cgram`. For layers 0..3 enabled on the main screen OR
/// subscreen (dungeon BG1 walls/statues use color-math / subscreen), reads the full SNES
/// tilemap honoring `tilemap_wider`/`tilemap_higher` (up to 64×64 tiles) with correct
/// four-quadrant VRAM addressing (each 32×32 block at base + quadrant × 0x400), looks up
/// each nonzero word in the dungeon atlas via `dungeon_index_cell(atlas, theme, word)`, and
/// pushes a `ModernIndexTileInstance` with the per-word palette, screen position, and
/// `hflip/vflip` fixed false (the atlas index pattern already bakes flip).
pub fn extract_modern_frame_with_dungeon_atlas(
    frame: &GpuFrame<'_>,
    atlas: &crate::modern_dungeon_atlas::ModernDungeonIndexAtlas,
    theme: u16,
) -> ModernFrame {
    let mut modern = extract_modern_frame(frame);
    fill_modern_cgram_colors(&mut modern, frame, false);
    for layer_index in 0..3usize {
        let enabled_main = frame.screen_enabled[0] & (1 << layer_index) != 0;
        let enabled_sub = frame.screen_enabled[1] & (1 << layer_index) != 0;
        // Render if enabled on main OR sub — dungeon BG1 (the room floor/walls) is on the
        // subscreen for color-math and is NOT set on the main screen. The simplified indexed
        // renderer only draws layers whose `enabled_main` is true, so persist the combined
        // (main || sub) visibility into `enabled_main`; otherwise the subscreen floor is
        // extracted but never drawn, leaving the room black behind the HUD.
        let enabled = enabled_main || enabled_sub;
        modern.bg_layers[layer_index].enabled_main = enabled;
        modern.bg_layers[layer_index].enabled_sub = enabled_sub;
        modern.bg_layers[layer_index].scroll_x = frame.bg[layer_index].h_scroll;
        modern.bg_layers[layer_index].scroll_y = frame.bg[layer_index].v_scroll;
        if !enabled {
            continue;
        }
        let base = frame.bg[layer_index].tilemap_adr as usize;
        let h_scroll = frame.bg[layer_index].h_scroll;
        let v_scroll = frame.bg[layer_index].v_scroll;
        // Dungeon BG tilemaps are 64×64 (four 32×32 quadrants at base+0x000/0x400/0x800/0xC00).
        // Quadrant index = (right_half ? 1 : 0) + (bottom_half ? (wide ? 2 : 1) : 0).
        let wide = frame.bg[layer_index].tilemap_wider;
        let tall = frame.bg[layer_index].tilemap_higher;
        let cols = if wide { 64usize } else { 32 };
        let rows = if tall { 64usize } else { 32 };
        for ty in 0..rows {
            for tx in 0..cols {
                let q = (if wide && tx >= 32 { 1 } else { 0 })
                    + (if tall && ty >= 32 {
                        if wide {
                            2
                        } else {
                            1
                        }
                    } else {
                        0
                    });
                let within = (ty % 32) * 32 + (tx % 32);
                let addr = base + q * 0x400 + within;
                let entry_word = *frame.vram.get(addr).unwrap_or(&0);
                if entry_word == 0 {
                    continue;
                }
                let Some(cell) =
                    crate::modern_dungeon_atlas::dungeon_index_cell(atlas, theme, entry_word)
                else {
                    continue;
                };
                modern.bg_layers[layer_index]
                    .index_tiles
                    .push(ModernIndexTileInstance {
                        cell_id: cell.id,
                        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
                        screen_x: (tx * 8) as i16 - h_scroll as i16,
                        screen_y: (ty * 8) as i16
                            - v_scroll as i16
                            - i16::from(frame.scanout_top_crop),
                        palette: ((entry_word >> 10) & 7) as u8,
                        hflip: false,
                        vflip: false,
                        priority: entry_word & 0x2000 != 0,
                    });
            }
        }
    }
    modern
}

/// Extract frame-level visual state from a `GpuFrame` into a `ModernFrame`.
///
/// `ZELDA3_FORBID_LIVE_CGRAM=compare` — report how far the provenance mirror
/// is from live CGRAM at extract time (the transitional M5 gate before any
/// LUT source is swapped).
fn forbid_live_cgram_compare_enabled() -> bool {
    forbid_live_cgram_mode() == ForbidLiveCgramMode::Compare
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ForbidLiveCgramMode {
    Off,
    /// Report resolved-vs-live divergence, keep rendering from live CGRAM
    /// where the mirror is incomplete.
    Compare,
    /// Zero-CGRAM enforcement: any modern-path fallback to live CGRAM panics.
    Enforce,
}

/// `ZELDA3_TRACE_BG_TILE` diagnostic gate, read once: the check sits inside the
/// per-tile BG extraction loop, where a `getenv` per tile cost ~28% of a
/// cached-av replay frame.
fn trace_bg_tile_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| crate::debug_env::var_os!("ZELDA3_TRACE_BG_TILE").is_some())
}

pub(crate) fn forbid_live_cgram_mode() -> ForbidLiveCgramMode {
    static MODE: std::sync::OnceLock<ForbidLiveCgramMode> = std::sync::OnceLock::new();
    *MODE.get_or_init(
        || match crate::debug_env::var!("ZELDA3_FORBID_LIVE_CGRAM").as_deref() {
            Ok("compare") => ForbidLiveCgramMode::Compare,
            Ok("1") | Ok("panic") | Ok("enforce") => ForbidLiveCgramMode::Enforce,
            _ => ForbidLiveCgramMode::Off,
        },
    )
}

static LIVE_CGRAM_FALLBACKS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Modern-path frames that had to read live CGRAM because the provenance
/// mirror was absent or incomplete. The zero-CGRAM end state is this staying
/// at 0 over the full route.
pub fn live_cgram_fallback_count() -> u64 {
    LIVE_CGRAM_FALLBACKS.load(std::sync::atomic::Ordering::Relaxed)
}

/// Record (and under enforcement, reject) a modern-path fallback to live
/// CGRAM.
pub(crate) fn note_live_cgram_fallback(
    context: &str,
    provenance: Option<&zelda3_palette::CgramProvenanceSnapshot>,
) {
    LIVE_CGRAM_FALLBACKS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    if forbid_live_cgram_mode() == ForbidLiveCgramMode::Enforce {
        let reason = match provenance {
            None => "no provenance snapshot attached to the frame".to_string(),
            Some(snapshot) => format!(
                "provenance incomplete: {} of {} words unknown",
                zelda3_palette::PALETTE_WORDS - snapshot.known_count(),
                zelda3_palette::PALETTE_WORDS
            ),
        };
        panic!("ZELDA3_FORBID_LIVE_CGRAM: modern path read live CGRAM ({context}); {reason}");
    }
}

fn report_cgram_provenance_compare(
    snapshot: &zelda3_palette::CgramProvenanceSnapshot,
    cgram: &[u16],
) {
    let mut mismatches = 0usize;
    let mut unknown = 0usize;
    for (index, word) in cgram.iter().enumerate().take(zelda3_palette::PALETTE_WORDS) {
        if !snapshot.known[index] {
            unknown += 1;
        } else if snapshot.words[index] != *word {
            mismatches += 1;
        }
    }
    use std::sync::atomic::{AtomicU64, Ordering};
    static LAST: AtomicU64 = AtomicU64::new(u64::MAX);
    let packed = ((mismatches as u64) << 32) | unknown as u64;
    if LAST.swap(packed, Ordering::Relaxed) != packed {
        eprintln!("cgram_provenance_compare mismatches={mismatches} unknown={unknown}");
    }
}

/// Fill `cgram_rgba` (and optionally the backdrop) for the modern path,
/// preferring the game's provenance-clean CGRAM mirror when it is COMPLETE
/// (every word known). `ModernFrame::cgram_rgba` is the single CGRAM-shaped
/// input of the whole modern path, so once the mirror is complete every
/// downstream consumer (effect LUTs, indexed fallbacks, screen composites)
/// becomes CGRAM-free through this one substitution point. Incomplete mirrors
/// fall back to live CGRAM (the M7 enforcement mode will forbid that).
pub(crate) fn fill_modern_cgram_colors(
    modern: &mut ModernFrame,
    frame: &GpuFrame<'_>,
    set_backdrop: bool,
) {
    let words: &[u16] = match frame.complete_provenance_words() {
        Some(words) => words,
        None => {
            note_live_cgram_fallback("cgram_rgba fill", frame.cgram_provenance);
            frame.cgram
        }
    };
    modern.cgram_rgba = crate::modern_palette::cgram_words_to_rgba256(words);
    if set_backdrop {
        modern.backdrop_color_rgba =
            crate::modern_palette::snes_cgram_to_rgba(*words.first().unwrap_or(&0));
    }
}

/// This function copies brightness and forced-blank from the GPU frame.
/// BG layer tile extraction will be added in a subsequent task.
pub fn extract_modern_frame(frame: &GpuFrame<'_>) -> ModernFrame {
    let mut modern = ModernFrame::empty();
    modern.hardware_startup_transient = frame.hardware_startup_transient.clone();
    modern.cgram_provenance = frame.cgram_provenance.cloned();
    modern.mode1_bg3_priority = frame.mode1_bg3_priority;
    if forbid_live_cgram_compare_enabled() {
        if let Some(snapshot) = frame.cgram_provenance {
            report_cgram_provenance_compare(snapshot, frame.cgram);
        }
    }
    modern.brightness = frame.brightness;
    modern.scanout_brightness_override = frame.scanout_brightness_override;
    modern.forced_blank_scanlines = frame
        .scanlines
        .iter()
        .take_while(|scanline| scanline.forced_blank)
        .count() as u8;
    modern.forced_blank_from_scanline = frame
        .scanlines
        .iter()
        .enumerate()
        .skip(usize::from(modern.forced_blank_scanlines))
        .find_map(|(line, scanline)| scanline.forced_blank.then_some(line as u8));
    modern.retain_active_display_history = frame.retain_active_display_history;
    modern.forced_blank = modern.forced_blank_scanlines as usize == frame.scanlines.len();
    if crate::debug_env::var_os!("ZELDA3_DEBUG_NMI_LATCH").is_some() && frame.forced_blank {
        eprintln!(
            "modern_blanking physical={} prefix={} from={:?} scan0={} scan1={}",
            frame.forced_blank,
            modern.forced_blank_scanlines,
            modern.forced_blank_from_scanline,
            frame.scanlines[0].forced_blank,
            frame.scanlines[1].forced_blank,
        );
    }
    // Raw screen-enable bits + color-math registers for the full software path.
    modern.screen_enabled_main = frame.screen_enabled[0];
    modern.screen_enabled_sub = frame.screen_enabled[1];
    modern.math_enabled = frame.math_enabled;
    modern.subtract_color = frame.subtract_color;
    modern.half_color = frame.half_color;
    modern.fixed_color_r = frame.fixed_color_r;
    modern.fixed_color_g = frame.fixed_color_g;
    modern.fixed_color_b = frame.fixed_color_b;
    modern.add_subscreen = frame.add_subscreen;
    // SNES mosaic ($2106): per-BG enable bits + block size, for the mosaic path in
    // the Mode-1 compositor (matches the classic bg_layer.wgsl source-snap).
    modern.mosaic_enabled = frame.mosaic_enabled;
    modern.mosaic_size = frame.mosaic_size;
    // Color-window registers + per-scanline boundaries for the full software path
    // (mirrors the GPU post-process color-math window gating).
    modern.clip_mode = frame.clip_mode;
    modern.prevent_math_mode = frame.prevent_math_mode;
    modern.windowsel_cm = frame.windowsel_cm;
    // Full per-layer window-select + main-screen window-enable (TMW) for the
    // Mode-1 compositor's main-screen window mask (mirrors bg_layer.wgsl /
    // sprite_pixels.wgsl `*_window_active`).
    modern.windowsel = frame.windowsel;
    modern.screen_windowed_main = frame.screen_windowed[0];
    modern.screen_windowed_sub = frame.screen_windowed[1];
    for (dst, sl) in modern
        .window_scanlines
        .iter_mut()
        .zip(frame.scanlines.iter())
    {
        *dst = [
            sl.window1_left,
            sl.window1_right,
            sl.window2_left,
            sl.window2_right,
        ];
    }
    for (dst, sl) in modern
        .main_tm_scanlines
        .iter_mut()
        .zip(frame.scanlines.iter())
    {
        *dst = sl.screen_enabled_main;
    }
    // Per-scanline BG scroll (HDMA), mirroring the classic GPU's `scanline_scroll`
    // uniform. Drives the per-output-row re-sample in the Mode-1 compositor for BG
    // layers whose scroll varies across scanlines (e.g. the pyramid HDMA wave).
    modern.bg_scroll_scanlines = frame
        .scanlines
        .iter()
        .map(|sl| {
            let mut per_layer = [[0u16; 2]; 4];
            for (l, slot) in per_layer.iter_mut().enumerate() {
                *slot = [sl.bg_h_scroll[l], sl.bg_v_scroll[l]];
            }
            per_layer
        })
        .collect();
    // Scroll-torus period per BG layer (256 for a 32-tile map, 512 for wide/tall),
    // used by the per-scanline-scroll wrap-sampler.
    for (l, layer) in modern.bg_layers.iter_mut().enumerate() {
        layer.wrap_w = if frame.bg[l].tilemap_wider { 512 } else { 256 };
        layer.wrap_h = if frame.bg[l].tilemap_higher { 512 } else { 256 };
    }
    modern
}

/// Unified live-VRAM modern frame render entry point.
///
/// One committed orchestration for the modern (software) path: decode the BG from
/// live VRAM (mode-agnostic — `extract_modern_frame_from_vram` aliases the dungeon
/// decoder, which reads only `frame.bg[]`/`frame.vram`/`frame.cgram`/
/// `frame.screen_enabled`), decode sprites from live VRAM, then composite BG +
/// sprites + SNES color-math + master brightness in a single
/// [`crate::modern_software::render_modern_frame_full`] call (mirrors the classic
/// post-process pipeline).
///
/// Returns a `256 * 224 * 4` RGBA buffer in R,G,B,A byte order (the same layout the
/// offscreen compare hashes against the classic renderer).
pub fn render_modern_frame_full_from_vram(frame: &GpuFrame<'_>) -> Vec<u8> {
    // Mode 7 (affine BG, e.g. the map screen) isn't a Mode-1 tilemap; the dedicated
    // CPU Mode-7 compositor handles it. This is the single live entry point
    // (`Renderer::render_modern_frame`) as well as the compare's `via=vram` path, so
    // branching here fixes both.
    if frame.mode == 7 {
        return crate::modern_software::render_modern_mode7_frame(frame);
    }
    let (mut modern, bg_cells) = extract_modern_frame_from_vram(frame);
    let (sprite_cells, sprites) = extract_modern_sprites_from_vram(frame);
    modern.index_sprites = sprites;
    crate::modern_software::render_modern_frame_full(&modern, &bg_cells, &sprite_cells)
}

pub fn render_modern_frame_full_scaled_from_sources<S: SourceTableView + ?Sized>(
    frame: &GpuFrame<'_>,
    src_table: &S,
    atlas: &ModernSourceAtlas,
    ctx: &crate::modern_hd_overrides::HdOverrideCtx,
    scale: u32,
) -> Vec<u8> {
    let scale = scale.clamp(1, 4);
    if frame.mode == 7 {
        let native = crate::modern_software::render_modern_mode7_frame(frame);
        return crate::modern_software::upscale_rgba_nearest(&native, 256, 224, scale as usize);
    }
    let (mut modern, bg_cells) = extract_modern_frame_from_sources(frame, src_table, atlas);
    let (sprite_cells, sprites) = extract_modern_sprites_from_sources(frame, src_table, atlas);
    modern.index_sprites = sprites;
    crate::modern_software::render_modern_frame_full_scaled(
        &modern,
        &bg_cells,
        &sprite_cells,
        ctx,
        scale,
    )
}

// ── Off-VRAM (logical-CHR-source) render path (Milestone 3) ──────────────────

use crate::modern_source_atlas::{source_cell, ModernSourceAtlas};

/// Content-hashed streamed CHR. BG and normal sprite tiles use this when the
/// logical source tag is not injective enough to identify the frame-end pixels.
const CHR_KIND_BG_STREAM: u8 = 6;

/// FNV-1a 32-bit hash of one 16-word (4bpp) CHR tile at `slot`, over its little-endian
/// bytes — byte-identical to `zelda3::chr_content_hash32`. Content-hashed source tags
/// (`CHR_KIND_BG_STREAM`) are re-derived from this at render time so they reflect the
/// FRAME-END pixels: sprite CHR is uploaded incrementally, so the tag the game wrote at
/// NMI/rehash time can desync from the pixels present when the frame is drawn. The
/// assets dump keys cells the same way, so the tag and the atlas cell stay consistent
/// (atlas[hash(W)] == decode(W) for the same 16 words W).
fn content_hash32_slot(vram: &[u16], slot: usize) -> u32 {
    let base = slot * 16;
    let mut h: u32 = 0x811c_9dc5;
    for off in 0..16 {
        let w = *vram.get(base + off).unwrap_or(&0);
        for b in [(w & 0xff) as u8, (w >> 8) as u8] {
            h ^= b as u32;
            h = h.wrapping_mul(0x0100_0193);
        }
    }
    h
}

/// Per-extraction memoization for immutable 4bpp CHR input. Tilemaps and OAM
/// routinely reference the same CHR slot many times in one frame; recomputing
/// its content hash and decoded pixels for every instance is redundant. The
/// cache is deliberately frame-local, so it cannot hide a later VRAM upload or
/// turn source provenance into cross-frame state.
#[derive(Default)]
struct FourBppFrameCache {
    content_hashes: crate::fast_hash::FxHashMap<usize, u32>,
    decoded_tiles: crate::fast_hash::FxHashMap<(usize, u16), [u8; 64]>,
}

impl FourBppFrameCache {
    fn content_hash(&mut self, vram: &[u16], slot: usize) -> u32 {
        *self
            .content_hashes
            .entry(slot)
            .or_insert_with(|| content_hash32_slot(vram, slot))
    }

    fn decode(&mut self, vram: &[u16], chr_base_words: usize, tilemap_entry: u16) -> [u8; 64] {
        let key = (chr_base_words, tilemap_entry & 0xc3ff);
        *self
            .decoded_tiles
            .entry(key)
            .or_insert_with(|| decode_snes_4bpp_tile_indices(vram, chr_base_words, tilemap_entry))
    }
}

fn index_pattern_hash32(indices: &[u8; 64]) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for &b in indices {
        h ^= u32::from(b);
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}

fn screen_tile_visible(screen_x: i32, screen_y: i32) -> bool {
    screen_x < 256 && screen_x + 7 >= 0 && screen_y < 224 && screen_y + 7 >= 0
}

fn bg_scroll_varies_by_scanline(frame: &GpuFrame<'_>, layer: usize) -> bool {
    let base_x = frame.bg[layer].h_scroll;
    let base_y = frame.bg[layer].v_scroll;
    frame.scanlines.iter().any(|scanline| {
        scanline.bg_h_scroll[layer] != base_x || scanline.bg_v_scroll[layer] != base_y
    })
}

/// BG3/HUD/message-layer cells. The source dump keys these by `(tile_number,
/// palette)` only when that baked 2bpp pattern is injective over the route; ambiguous
/// UI glyph slots are dropped and continue to decode from live VRAM.
const CHR_KIND_BG3: u8 = 4;
const CHR_KIND_BG3_CONTENT: u8 = 7;

/// Link source-identity CHR tag (mirrors `zelda3::CHR_KIND_LINK`). The raw identity is
/// not injective enough for rendering because pose source offsets are reused.
const CHR_KIND_LINK: u8 = 3;
/// Link tiles keyed by frame-end content hash. This lets Link resolve through
/// PNG/source art while avoiding the stale-pose source-identity key.
const CHR_KIND_LINK_CONTENT: u8 = 8;

/// A thin view over the M1 per-VRAM-slot logical CHR source table, returning
/// `(kind, pack, tile_off)` for a CHR tile slot (`word_addr / 16`). Defined in
/// the renderer crate so the off-VRAM path does not depend on the zelda3 crate;
/// the harness adapts `game.vram_chr_source()` into it (a copied slice or a
/// closure). Out-of-range slots return `(0, 0, 0)` = kind-none.
pub trait SourceTableView {
    fn get(&self, slot: usize) -> (u8, u16, u16);
}

impl<F: Fn(usize) -> (u8, u16, u16)> SourceTableView for F {
    fn get(&self, slot: usize) -> (u8, u16, u16) {
        self(slot)
    }
}

impl SourceTableView for [(u8, u16, u16)] {
    fn get(&self, slot: usize) -> (u8, u16, u16) {
        <[_]>::get(self, slot).copied().unwrap_or((0, 0, 0))
    }
}

#[derive(Clone, Copy)]
pub struct MappedSourceTableView<'a, T, F> {
    entries: &'a [T],
    map: F,
}

impl<'a, T, F> MappedSourceTableView<'a, T, F> {
    pub fn new(entries: &'a [T], map: F) -> Self {
        Self { entries, map }
    }
}

fn source_entry_tuple<T>(src: &T) -> (u8, u16, u16)
where
    T: Copy + Into<(u8, u16, u16)>,
{
    (*src).into()
}

impl<'a, T> MappedSourceTableView<'a, T, fn(&T) -> (u8, u16, u16)>
where
    T: Copy + Into<(u8, u16, u16)>,
{
    pub fn from_entries(entries: &'a [T]) -> Self {
        Self::new(entries, source_entry_tuple::<T>)
    }
}

impl<T, F> SourceTableView for MappedSourceTableView<'_, T, F>
where
    F: Fn(&T) -> (u8, u16, u16),
{
    fn get(&self, slot: usize) -> (u8, u16, u16) {
        match self.entries.get(slot) {
            Some(entry) => (self.map)(entry),
            None => (0, 0, 0),
        }
    }
}

/// Apply hflip/vflip to a 64-entry (8x8 row-major) index pattern.
fn flip_index_pattern(indices: &[u8; 64], hflip: bool, vflip: bool) -> [u8; 64] {
    if !hflip && !vflip {
        return *indices;
    }
    let mut out = [0u8; 64];
    for y in 0..8usize {
        let sy = if vflip { 7 - y } else { y };
        for x in 0..8usize {
            let sx = if hflip { 7 - x } else { x };
            out[y * 8 + x] = indices[sy * 8 + sx];
        }
    }
    out
}

/// Extract a BG `ModernFrame` whose tile patterns come ONLY from the asset atlas,
/// selected via the M1 logical CHR source table — never reading `frame.vram` CHR
/// pixel content. This is the off-VRAM animation-modeled render path.
///
/// For each enabled BG layer (main OR sub, mirroring the dungeon subscreen floor)
/// and each nonzero tilemap entry: the CHR tile slot is
/// `slot = tile_adr/16 + (entry & 0x3ff)`; its logical source `{kind, pack,
/// tile_off}` is read from `src_table`; the cell is resolved via `source_cell`.
/// Missing source (kind 0 / not in atlas) → the tile is skipped (a gap). The
/// atlas cells are UNFLIPPED (decoded with no flip in M2), and the index-tile
/// compositor ignores per-instance flip, so the tilemap word's flip bits are
/// BAKED into a per-(cell, flip) cell here; the emitted instance flip is false.
/// Geometry (64x64 four-quadrant tilemap, +1 vertical fetch offset, scroll-wrap
/// torus) matches [`extract_modern_dungeon_frame_from_vram`].
pub fn extract_modern_frame_from_sources<S: SourceTableView + ?Sized>(
    frame: &GpuFrame<'_>,
    src_table: &S,
    atlas: &ModernSourceAtlas,
) -> (ModernFrame, Vec<ModernIndexTile>) {
    let (modern, cells, _) =
        extract_modern_frame_from_sources_with_missing_sources(frame, src_table, atlas);
    (modern, cells)
}

fn extract_modern_frame_from_sources_with_missing_sources<S: SourceTableView + ?Sized>(
    frame: &GpuFrame<'_>,
    src_table: &S,
    atlas: &ModernSourceAtlas,
) -> (ModernFrame, Vec<ModernIndexTile>, Vec<MissingAssetSource>) {
    use std::collections::HashMap;
    let mut modern = extract_modern_frame(frame);
    fill_modern_cgram_colors(&mut modern, frame, true);

    let mut cells: Vec<ModernIndexTile> = Vec::new();
    let mut missing_sources = Vec::new();
    // Permanent env-gated diagnostic (ZELDA3_SRC_DEBUG): per BG1/BG2 tile, compare
    // the off-VRAM resolved atlas cell (unflipped) against the live-VRAM decode of
    // the same slot. wrong_cell>0 means a STALE/WRONG source tag; gap>0 means the
    // recorded key is absent from the atlas. Off when the var is unset (one getenv).
    let dbg = crate::debug_env::var!("ZELDA3_SRC_DEBUG").is_ok();
    let mut dbg_total = 0usize;
    let mut dbg_mismatch = 0usize;
    let mut dbg_gap = 0usize;
    let mut dbg_stale = 0usize;
    let mut dbg_samples: Vec<(usize, usize, u8, u16, u16)> = Vec::new();
    // key: (atlas cell id, hflip, vflip) -> local flip-baked cell id
    let mut cell_ids: crate::fast_hash::FxHashMap<(u32, bool, bool), u32> =
        crate::fast_hash::FxHashMap::default();
    let mut bg3_tile_screen_xy: HashMap<u16, (i16, i16)> = HashMap::new();
    let dialogue_vwf_tiles =
        DialogueVwfTileRegion::from_origin(frame.dialogue_layout_origin_tile_number);
    let mut dialogue_vwf_screen_tiles: HashSet<(i16, i16)> = HashSet::new();
    // BG3 (the HUD/message layer) is partly procedural: digit and item-icon glyphs can
    // be streamed into a small set of 2bpp CHR slots, so the same `(tile_number,
    // palette)` may hold different pixels across the route. The source dump keeps only
    // injective BG3 keys and drops ambiguous ones. Use kept source cells as PNG-backed
    // art; keep live decode for the dropped dynamic glyph slots.
    let mut bg3_cell_ids: crate::fast_hash::FxHashMap<(usize, u16), u32> =
        crate::fast_hash::FxHashMap::default();
    let mut bg3_bake_cache: crate::fast_hash::FxHashMap<(usize, u16, u8), ([u8; 64], u32)> =
        crate::fast_hash::FxHashMap::default();
    let mut four_bpp_cache = FourBppFrameCache::default();

    for layer_index in 0..3usize {
        let enabled_main = frame.screen_enabled[0] & (1 << layer_index) != 0;
        let enabled_sub = frame.screen_enabled[1] & (1 << layer_index) != 0;
        let enabled = enabled_main || enabled_sub;
        modern.bg_layers[layer_index].enabled_main = enabled;
        modern.bg_layers[layer_index].enabled_sub = enabled_sub;
        modern.bg_layers[layer_index].scroll_x = frame.bg[layer_index].h_scroll;
        modern.bg_layers[layer_index].scroll_y = frame.bg[layer_index].v_scroll;
        if !enabled {
            continue;
        }
        let base = frame.bg[layer_index].tilemap_adr as usize;
        let chr_slot_base = frame.bg[layer_index].tile_adr as usize / 16;
        let h_scroll = frame.bg[layer_index].h_scroll;
        let v_scroll = frame.bg[layer_index].v_scroll;
        let wide = frame.bg[layer_index].tilemap_wider;
        let tall = frame.bg[layer_index].tilemap_higher;
        let cols = if wide { 64usize } else { 32 };
        let rows = if tall { 64usize } else { 32 };
        let can_cull_to_base_scroll =
            !bg_scroll_varies_by_scanline(frame, layer_index) && frame.mosaic_enabled == 0;
        for ty in 0..rows {
            for tx in 0..cols {
                let q = (if wide && tx >= 32 { 1 } else { 0 })
                    + (if tall && ty >= 32 {
                        if wide {
                            2
                        } else {
                            1
                        }
                    } else {
                        0
                    });
                let within = (ty % 32) * 32 + (tx % 32);
                let addr = base + q * 0x400 + within;
                let entry_word = *frame.vram.get(addr).unwrap_or(&0);
                if entry_word == 0 {
                    continue;
                }
                let tile_number = (entry_word & 0x03ff) as usize;
                let hflip = entry_word & 0x4000 != 0;
                let vflip = entry_word & 0x8000 != 0;
                // BG3 (2bpp HUD/message) bakes the BG3->CGRAM palette into its cell, so
                // its instance renders with palette 0. BG1/BG2 (4bpp) resolve via the
                // per-slot CHR source table and keep the tilemap palette.
                let is_bg3 = layer_index == 2;
                let (cell_id, palette, source_key, missing_candidate) = if is_bg3 {
                    let pal = ((entry_word >> 10) & 7) as u8;
                    let chr_base = frame.bg[layer_index].tile_adr as usize;
                    let stable_pack = (tile_number as u16) | (u16::from(pal) << 10);
                    // Per-frame memo: the unflipped decode + palette bake +
                    // content hash depend only on (CHR base, tile, palette),
                    // and the HUD/message layer repeats a few tiles hundreds
                    // of times per frame.
                    let (baked, content_hash) = *bg3_bake_cache
                        .entry((chr_base, tile_number as u16, pal))
                        .or_insert_with(|| {
                            let raw = decode_snes_2bpp_tile_indices(
                                frame.bg_vram.unwrap_or(frame.vram),
                                chr_base,
                                entry_word & 0x03ff,
                            );
                            let mut baked = [0u8; 64];
                            for (b, &p) in baked.iter_mut().zip(raw.iter()) {
                                *b = if p == 0 { 0 } else { pal * 4 + p };
                            }
                            (baked, index_pattern_hash32(&baked))
                        });
                    let bg3_source_key = frame
                        .bg3_source_tiles
                        .iter()
                        .find(|tile| {
                            usize::from(tile.chr_base) == chr_base
                                && usize::from(tile.tile_number) == tile_number
                        })
                        .map(|tile| tile.source_key)
                        .filter(|&source_key| {
                            source_key != crate::modern_hd_overrides::NO_SOURCE_KEY
                        });
                    if let Some(source_key) = bg3_source_key {
                        let map_key = entry_word & 0xDFFF;
                        let id = *bg3_cell_ids.entry((chr_base, map_key)).or_insert_with(|| {
                            let baked = flip_index_pattern(&baked, hflip, vflip);
                            let id = cells.len() as u32;
                            cells.push(ModernIndexTile {
                                id,
                                indices: baked,
                                source_key,
                                hflip: false,
                                vflip: false,
                            });
                            id
                        });
                        (id, 0u8, source_key, None)
                    } else {
                        let mut source_hit = [
                            (CHR_KIND_BG3, stable_pack, 0),
                            (
                                CHR_KIND_BG3_CONTENT,
                                (content_hash >> 16) as u16,
                                (content_hash & 0xffff) as u16,
                            ),
                        ]
                        .into_iter()
                        .find_map(|(kind, pack, tile_off)| {
                            source_cell(atlas, kind, pack, tile_off).map(|src| {
                                (
                                    crate::modern_source_atlas::modern_source_key(
                                        kind, pack, tile_off,
                                    ),
                                    src,
                                )
                            })
                        });
                        // BG3 dialogue is composed at runtime.  A global
                        // pixel-pattern lookup is ambiguous here: a transient
                        // VWF tile can equal an unrelated authored PNG tile.
                        // Keep only the exact BG3 slot/content identities
                        // above, and only if the decoded source pixels still
                        // equal the tile being drawn. VWF glyphs are supplied
                        // through their explicit semantic run channel.
                        if source_hit.is_some_and(|(_, src)| src.indices != baked) {
                            source_hit = None;
                        }
                        match source_hit {
                            Some((source_key, src)) => {
                                let id =
                                    *cell_ids.entry((src.id, hflip, vflip)).or_insert_with(|| {
                                        let indices =
                                            flip_index_pattern(&src.indices, hflip, vflip);
                                        let id = cells.len() as u32;
                                        cells.push(ModernIndexTile {
                                            id,
                                            indices,
                                            source_key,
                                            hflip,
                                            vflip,
                                        });
                                        id
                                    });
                                (id, 0u8, source_key, None)
                            }
                            None => {
                                // Dedup key: chr_base + tile# + flip + palette (priority bit
                                // dropped). The fallback uses the exact baked live pattern, flipped
                                // to match the tilemap entry.
                                let map_key = entry_word & 0xDFFF;
                                let id =
                                    *bg3_cell_ids.entry((chr_base, map_key)).or_insert_with(|| {
                                        let baked = flip_index_pattern(&baked, hflip, vflip);
                                        let id = cells.len() as u32;
                                        cells.push(ModernIndexTile {
                                            id,
                                            indices: baked,
                                            source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
                                            hflip: false,
                                            vflip: false,
                                        });
                                        id
                                    });
                                (
                                    id,
                                    0u8,
                                    crate::modern_hd_overrides::NO_SOURCE_KEY,
                                    Some(MissingAssetCandidate {
                                        source_kind: CHR_KIND_BG3_CONTENT,
                                        source_pack: (content_hash >> 16) as u16,
                                        source_tile_off: (content_hash & 0xffff) as u16,
                                        chr_slot: (chr_base / 8 + tile_number) as u32,
                                        tile_number: tile_number as u16,
                                        tilemap_word: entry_word,
                                        pattern_hash: index_pattern_hash32(&baked),
                                    }),
                                )
                            }
                        }
                    }
                } else {
                    let slot = chr_slot_base + tile_number;
                    let bg_vram = frame.bg_vram.unwrap_or(frame.vram);
                    let (mut kind, mut pack, mut tile_off) = src_table.get(slot);
                    if kind == CHR_KIND_BG_STREAM {
                        // Re-derive the content-hash key from the FRAME-END pixels (see
                        // `content_hash32_slot`) so it matches how the assets dump keys.
                        let h = four_bpp_cache.content_hash(bg_vram, slot);
                        pack = (h >> 16) as u16;
                        tile_off = (h & 0xffff) as u16;
                    }
                    // The generic-BG CHR source key `(CHR_KIND_BG, pack, tile_off)` is
                    // NOT injective: an area's BG graphics pack is 3bpp ROM data expanded
                    // to 4bpp VRAM via either the "high" or "low" conversion, chosen per
                    // (slot, palette theme) in `load_background_graphics`, and the
                    // conversion variant is NOT encoded in the key — so the SAME
                    // `(pack, tile_off)` resolves to different pixels in different
                    // themes/areas. The assets-by-source dump keeps the first occurrence
                    // (it is processed in frame order), so areas that reuse a key with the
                    // other conversion render a stale cell (whole-screen shade shift in the
                    // overworld). For ambiguous/untagged BG slots, derive a frame-end
                    // content-hash key and use PNG-backed source art only when that exact
                    // 4bpp pattern exists in the atlas; otherwise retain the live-VRAM
                    // fallback.
                    let injective = kind == CHR_KIND_BG_STREAM;
                    if !injective {
                        let h = four_bpp_cache.content_hash(bg_vram, slot);
                        kind = CHR_KIND_BG_STREAM;
                        pack = (h >> 16) as u16;
                        tile_off = (h & 0xffff) as u16;
                    }
                    let mut source_hit = source_cell(atlas, kind, pack, tile_off).map(|src| {
                        (
                            crate::modern_source_atlas::modern_source_key(kind, pack, tile_off),
                            src,
                        )
                    });
                    if kind == CHR_KIND_BG_STREAM {
                        let live = four_bpp_cache.decode(
                            bg_vram,
                            frame.bg[layer_index].tile_adr as usize,
                            tile_number as u16,
                        );
                        if source_hit.is_some_and(|(_, src)| src.indices != live) {
                            source_hit = source_cell_by_indices(atlas, &live);
                        }
                    }
                    if injective || source_hit.is_some() {
                        if dbg && layer_index < 2 {
                            dbg_total += 1;
                            let live = four_bpp_cache.decode(
                                bg_vram,
                                frame.bg[layer_index].tile_adr as usize,
                                tile_number as u16,
                            );
                            match source_hit.map(|(_, src)| src) {
                                None => {
                                    dbg_gap += 1;
                                    if dbg_samples.len() < 24 {
                                        dbg_samples.push((slot, tile_number, kind, pack, tile_off));
                                    }
                                }
                                Some(s) if s.indices != live => {
                                    dbg_mismatch += 1;
                                    // Classify: STALE TAG (the source-table hash doesn't match
                                    // the LIVE pixels — the slot was re-loaded without re-tagging)
                                    // vs COLLISION (tag matches live, but the atlas stored another
                                    // area's cell under the same hash). Only meaningful for the
                                    // content-hash kind (6). FNV-1a 24-bit over the 16 live words.
                                    if kind == 6 {
                                        let mut h: u32 = 0x811c_9dc5;
                                        for off in 0..16 {
                                            let w = *bg_vram.get(slot * 16 + off).unwrap_or(&0);
                                            for b in [(w & 0xff) as u8, (w >> 8) as u8] {
                                                h ^= b as u32;
                                                h = h.wrapping_mul(0x0100_0193);
                                            }
                                        }
                                        let live_hash = h;
                                        let tag_hash = ((pack as u32) << 16) | (tile_off as u32);
                                        if live_hash != tag_hash {
                                            dbg_stale += 1;
                                        }
                                    }
                                    if dbg_samples.len() < 24 {
                                        dbg_samples.push((slot, tile_number, kind, pack, tile_off));
                                    }
                                }
                                _ => {}
                            }
                        }
                        match source_hit {
                            Some((source_key, src)) => {
                                let id =
                                    *cell_ids.entry((src.id, hflip, vflip)).or_insert_with(|| {
                                        let indices =
                                            flip_index_pattern(&src.indices, hflip, vflip);
                                        let id = cells.len() as u32;
                                        cells.push(ModernIndexTile {
                                            id,
                                            indices,
                                            source_key,
                                            hflip,
                                            vflip,
                                        });
                                        id
                                    });
                                (id, ((entry_word >> 10) & 7) as u8, source_key, None)
                            }
                            None => {
                                let pal = ((entry_word >> 10) & 7) as u8;
                                let chr_base = frame.bg[layer_index].tile_adr as usize;
                                let pattern_key = entry_word & 0xC3FF;
                                let indices = four_bpp_cache.decode(bg_vram, chr_base, pattern_key);
                                // Match the atlas by the UNFLIPPED live pattern: the
                                // canonical cell is stored unflipped and the instance
                                // flip is applied below. Matching the already-flipped
                                // pattern and flipping again drew a V-flipped dungeon-map
                                // room tile unflipped (route frame 732911).
                                let unflipped =
                                    four_bpp_cache.decode(bg_vram, chr_base, tile_number as u16);
                                if let Some((source_key, src)) =
                                    source_cell_by_indices(atlas, &unflipped)
                                {
                                    let id = *cell_ids
                                        .entry((src.id, hflip, vflip))
                                        .or_insert_with(|| {
                                            let indices =
                                                flip_index_pattern(&src.indices, hflip, vflip);
                                            let id = cells.len() as u32;
                                            cells.push(ModernIndexTile {
                                                id,
                                                indices,
                                                source_key,
                                                hflip,
                                                vflip,
                                            });
                                            id
                                        });
                                    (id, pal, source_key, None)
                                } else {
                                    let id = *cell_ids
                                        .entry((0x9000_0000 | u32::from(pattern_key), false, false))
                                        .or_insert_with(|| {
                                            let id = cells.len() as u32;
                                            cells.push(ModernIndexTile {
                                                id,
                                                indices,
                                                source_key:
                                                    crate::modern_hd_overrides::NO_SOURCE_KEY,
                                                hflip: false,
                                                vflip: false,
                                            });
                                            id
                                        });
                                    (
                                        id,
                                        pal,
                                        crate::modern_hd_overrides::NO_SOURCE_KEY,
                                        Some(MissingAssetCandidate {
                                            source_kind: kind,
                                            source_pack: pack,
                                            source_tile_off: tile_off,
                                            chr_slot: slot as u32,
                                            tile_number: tile_number as u16,
                                            tilemap_word: entry_word,
                                            pattern_hash: index_pattern_hash32(&indices),
                                        }),
                                    )
                                }
                            }
                        }
                    } else {
                        let pal = ((entry_word >> 10) & 7) as u8;
                        let chr_base = frame.bg[layer_index].tile_adr as usize;
                        let pattern_key = entry_word & 0xC3FF;
                        let indices = four_bpp_cache.decode(
                            frame.bg_vram.unwrap_or(frame.vram),
                            chr_base,
                            pattern_key,
                        );
                        // Unflipped pattern for the atlas match; see the note above.
                        let unflipped = four_bpp_cache.decode(
                            frame.bg_vram.unwrap_or(frame.vram),
                            chr_base,
                            tile_number as u16,
                        );
                        if let Some((source_key, src)) = source_cell_by_indices(atlas, &unflipped) {
                            let id = *cell_ids.entry((src.id, hflip, vflip)).or_insert_with(|| {
                                let indices = flip_index_pattern(&src.indices, hflip, vflip);
                                let id = cells.len() as u32;
                                cells.push(ModernIndexTile {
                                    id,
                                    indices,
                                    source_key,
                                    hflip,
                                    vflip,
                                });
                                id
                            });
                            (id, pal, source_key, None)
                        } else {
                            let id = *cell_ids
                                .entry((0x8000_0000 | u32::from(pattern_key), false, false))
                                .or_insert_with(|| {
                                    let id = cells.len() as u32;
                                    cells.push(ModernIndexTile {
                                        id,
                                        indices,
                                        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
                                        hflip: false,
                                        vflip: false,
                                    });
                                    id
                                });
                            (
                                id,
                                pal,
                                crate::modern_hd_overrides::NO_SOURCE_KEY,
                                Some(MissingAssetCandidate {
                                    source_kind: kind,
                                    source_pack: pack,
                                    source_tile_off: tile_off,
                                    chr_slot: slot as u32,
                                    tile_number: tile_number as u16,
                                    tilemap_word: entry_word,
                                    pattern_hash: index_pattern_hash32(&indices),
                                }),
                            )
                        }
                    }
                };

                let bg_w = (cols * 8) as i32;
                let bg_h = (rows * 8) as i32;
                let mut sx = ((tx * 8) as i32 - h_scroll as i32).rem_euclid(bg_w);
                if sx >= 256 {
                    sx -= bg_w;
                }
                let mut sy =
                    ((ty * 8) as i32 - v_scroll as i32 - 1 - i32::from(frame.scanout_top_crop))
                        .rem_euclid(bg_h);
                if sy >= 224 {
                    sy -= bg_h;
                }
                if trace_bg_tile_enabled() && layer_index == 1 && sx == 192 && sy == 159 {
                    eprintln!(
                        "TRACE_BG_TILE layer={layer_index} tx={tx} ty={ty} addr=0x{addr:04x} word=0x{entry_word:04x} cell={cell_id} cell_flip=({hflip},{vflip}) source=0x{source_key:016x}"
                    );
                }
                if layer_index == 2 {
                    bg3_tile_screen_xy
                        .entry(tile_number as u16)
                        .or_insert((sx as i16, sy as i16));
                    if dialogue_vwf_tiles.is_some_and(|region| region.contains(tile_number as u16))
                    {
                        dialogue_vwf_screen_tiles.insert((sx as i16, sy as i16));
                    }
                }
                if can_cull_to_base_scroll && !screen_tile_visible(sx, sy) {
                    continue;
                }
                modern.bg_layers[layer_index]
                    .index_tiles
                    .push(ModernIndexTileInstance {
                        cell_id,
                        source_key,
                        screen_x: sx as i16,
                        screen_y: sy as i16,
                        palette,
                        // Flip is baked into the cell above; the compositor ignores
                        // per-instance BG flip.
                        hflip: false,
                        vflip: false,
                        priority: entry_word & 0x2000 != 0,
                    });
                if source_key == crate::modern_hd_overrides::NO_SOURCE_KEY {
                    if let Some(candidate) = missing_candidate {
                        missing_sources.push(MissingAssetSource {
                            surface: MissingAssetSurface::Bg,
                            layer_index: Some(layer_index as u8),
                            cell_id,
                            screen_x: sx as i16,
                            screen_y: sy as i16,
                            palette,
                            instance_source_key: source_key,
                            cell_source_key: Some(crate::modern_hd_overrides::NO_SOURCE_KEY),
                            source_kind: Some(candidate.source_kind),
                            source_pack: Some(candidate.source_pack),
                            source_tile_off: Some(candidate.source_tile_off),
                            chr_slot: Some(candidate.chr_slot),
                            tile_number: Some(candidate.tile_number),
                            tilemap_word: Some(candidate.tilemap_word),
                            pattern_hash: Some(candidate.pattern_hash),
                        });
                    }
                }
            }
        }
    }
    modern.bg3_vwf_glyph_runs = frame
        .bg3_vwf_glyph_runs
        .iter()
        .filter_map(|run| {
            let (origin_x, origin_y) = bg3_tile_screen_xy
                .get(&run.origin_tile_number)
                .copied()
                .or_else(|| bg3_tilemap_offset_screen_xy(frame, run.origin_tile_number))?;
            Some(ModernVwfGlyphRun {
                glyph_code: run.glyph_code,
                screen_x: origin_x + run.x,
                screen_y: origin_y + run.y,
                width: run.width,
                dialogue_offset: run.dialogue_offset,
                dialogue_ir_kind: run.dialogue_ir_kind.clone(),
                dialogue_color: None,
            })
        })
        .collect();
    modern.dialogue_message_id = frame.dialogue_message_id;
    modern.source_dialogue_ir = frame.source_dialogue_ir.to_vec();
    modern.dialogue_ir = frame.dialogue_ir.to_vec();
    modern.dialogue_layout = frame.dialogue_layout.to_vec();
    modern.dialogue_layout_vwf_glyph_runs =
        semantic_dialogue_layout_vwf_glyph_runs(frame, &bg3_tile_screen_xy);
    modern.dialogue_box_tilemap_palette = frame
        .dialogue_layout_origin_tile_number
        .and_then(|origin| bg3_tilemap_entry_palette(frame, origin));
    cull_bg3_vwf_tiles_covered_by_semantic_glyphs(
        &mut modern,
        &mut missing_sources,
        &dialogue_vwf_screen_tiles,
        dialogue_vwf_tiles,
    );
    if dbg {
        eprintln!("[SRC_DEBUG] bg_tiles={dbg_total} wrong_cell={dbg_mismatch} gap={dbg_gap} stale_of_kind6={dbg_stale}");
        for (slot, tile, kind, pack, off) in &dbg_samples {
            eprintln!(
                "[SRC_DEBUG]   slot=0x{slot:03x} tile=0x{tile:03x} src=(kind={kind},pack=0x{pack:04x},off={off})"
            );
        }
    }
    (modern, cells, missing_sources)
}

/// The ROM maps the VWF render buffer as six rows of 21 sequential BG3 tiles.
/// Keeping that hardware-owned tile region explicit prevents semantic glyphs
/// from deleting adjacent dynamic BG3 art (notably the message-box border).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct DialogueVwfTileRegion {
    first_tile_number: u16,
    tile_count: u16,
}

impl DialogueVwfTileRegion {
    const TILE_NUMBER_MASK: u16 = 0x03ff;
    const TILE_COUNT: u16 = 6 * 21;

    fn from_origin(origin: Option<u16>) -> Option<Self> {
        origin.map(|first_tile_number| Self {
            first_tile_number: first_tile_number & Self::TILE_NUMBER_MASK,
            tile_count: Self::TILE_COUNT,
        })
    }

    fn contains(self, tile_number: u16) -> bool {
        (tile_number.wrapping_sub(self.first_tile_number) & Self::TILE_NUMBER_MASK)
            < self.tile_count
    }
}

fn cull_bg3_vwf_tiles_covered_by_semantic_glyphs(
    modern: &mut ModernFrame,
    missing_sources: &mut Vec<MissingAssetSource>,
    dialogue_vwf_screen_tiles: &HashSet<(i16, i16)>,
    dialogue_vwf_tiles: Option<DialogueVwfTileRegion>,
) {
    let vwf_glyph_runs = modern.vwf_glyph_runs_for_draw().to_vec();
    if vwf_glyph_runs.is_empty() || dialogue_vwf_screen_tiles.is_empty() {
        return;
    }
    let Some(bg3) = modern.bg_layers.get_mut(2) else {
        return;
    };
    bg3.index_tiles.retain(|inst| {
        !dialogue_vwf_screen_tiles.contains(&(inst.screen_x, inst.screen_y))
            || !vwf_glyph_runs.iter().any(|run| {
                rects_overlap(
                    inst.screen_x,
                    inst.screen_y,
                    8,
                    8,
                    run.screen_x,
                    run.screen_y,
                    16,
                    16,
                )
            })
    });
    missing_sources.retain(|missing| {
        missing.surface != MissingAssetSurface::Bg
            || missing.layer_index != Some(2)
            || !missing.tile_number.is_some_and(|tile_number| {
                dialogue_vwf_tiles.is_some_and(|region| region.contains(tile_number))
            })
            || !vwf_glyph_runs.iter().any(|run| {
                rects_overlap(
                    missing.screen_x,
                    missing.screen_y,
                    8,
                    8,
                    run.screen_x,
                    run.screen_y,
                    16,
                    16,
                )
            })
    });
}

fn semantic_dialogue_layout_vwf_glyph_runs(
    frame: &GpuFrame<'_>,
    bg3_tile_screen_xy: &HashMap<u16, (i16, i16)>,
) -> Vec<ModernVwfGlyphRun> {
    let Some(origin_tile_number) = frame.dialogue_layout_origin_tile_number else {
        return Vec::new();
    };
    let Some((origin_x, origin_y)) = bg3_tile_screen_xy
        .get(&origin_tile_number)
        .copied()
        .or_else(|| bg3_tilemap_offset_screen_xy(frame, origin_tile_number))
    else {
        return Vec::new();
    };
    let runs = frame
        .dialogue_layout
        .iter()
        .map(|placement| {
            let dialogue_ir_kind = frame
                .dialogue_ir
                .iter()
                .find(|op| op.offset == placement.op_offset)
                .map(|op| op.kind.clone());
            ModernVwfGlyphRun {
                glyph_code: u16::from(placement.glyph_code),
                screen_x: origin_x + placement.x,
                screen_y: origin_y + placement.y,
                width: placement.width,
                dialogue_offset: u16::try_from(placement.op_offset).ok(),
                dialogue_ir_kind,
                dialogue_color: placement.color,
            }
        })
        .collect::<Vec<_>>();
    let matches_live = semantic_vwf_layout_matches_live_runs(&runs, frame, bg3_tile_screen_xy);
    if crate::debug_env::var_os!("ZELDA3_DEBUG_VWF_SEMANTIC").is_some() && !runs.is_empty() {
        eprintln!(
            "vwf_semantic origin_tile={origin_tile_number:04x} origin_xy=({origin_x},{origin_y}) guard_matches_live={matches_live} semantic={:?} live={:?}",
            runs.iter()
                .map(|run| (run.glyph_code, run.screen_x, run.screen_y))
                .collect::<Vec<_>>(),
            frame
                .bg3_vwf_glyph_runs
                .iter()
                .map(|run| (run.glyph_code, run.origin_tile_number, run.x, run.y))
                .collect::<Vec<_>>(),
        );
    }
    if !matches_live {
        return Vec::new();
    }
    runs
}

fn semantic_vwf_layout_matches_live_runs(
    semantic_runs: &[ModernVwfGlyphRun],
    frame: &GpuFrame<'_>,
    bg3_tile_screen_xy: &HashMap<u16, (i16, i16)>,
) -> bool {
    semantic_runs.len() == frame.bg3_vwf_glyph_runs.len()
        && semantic_runs
            .iter()
            .zip(frame.bg3_vwf_glyph_runs.iter())
            .all(|(semantic, live)| {
                let Some((origin_x, origin_y)) = bg3_tile_screen_xy
                    .get(&live.origin_tile_number)
                    .copied()
                    .or_else(|| bg3_tilemap_offset_screen_xy(frame, live.origin_tile_number))
                else {
                    return false;
                };
                semantic.screen_x == origin_x + live.x
                    && semantic.screen_y == origin_y + live.y
                    && semantic.width == live.width
            })
}

fn rects_overlap(ax: i16, ay: i16, aw: i16, ah: i16, bx: i16, by: i16, bw: i16, bh: i16) -> bool {
    let ax0 = i32::from(ax);
    let ay0 = i32::from(ay);
    let bx0 = i32::from(bx);
    let by0 = i32::from(by);
    ax0 < bx0 + i32::from(bw)
        && bx0 < ax0 + i32::from(aw)
        && ay0 < by0 + i32::from(bh)
        && by0 < ay0 + i32::from(ah)
}

/// Palette row (bits 10-12) of the first BG3 tilemap entry that maps
/// `tile_number`. The message box uploads its text-cell mapping once, so the
/// origin tile's entry carries the palette row the ROM renders the whole box
/// through (verified against the Snes9x oracle's tilemap: the intro telepathy
/// box maps tiles 0x180.. with palette 6, ordinary boxes use 7).
fn bg3_tilemap_entry_palette(frame: &GpuFrame<'_>, tile_number: u16) -> Option<u8> {
    let layer = frame.bg.get(2)?;
    let base = usize::from(layer.tilemap_adr);
    let quadrants = 1
        + usize::from(layer.tilemap_wider)
        + usize::from(layer.tilemap_higher) * (1 + usize::from(layer.tilemap_wider));
    for q in 0..quadrants {
        for within in 0..0x400usize {
            let entry = frame.vram.get(base + q * 0x400 + within).copied()?;
            if entry & 0x03ff == tile_number {
                return Some(((entry >> 10) & 7) as u8);
            }
        }
    }
    None
}

fn bg3_tilemap_offset_screen_xy(frame: &GpuFrame<'_>, tilemap_offset: u16) -> Option<(i16, i16)> {
    let layer = frame.bg.get(2)?;
    let cols = if layer.tilemap_wider { 64usize } else { 32 };
    let rows = if layer.tilemap_higher { 64usize } else { 32 };
    let offset = usize::from(tilemap_offset);
    let tx = offset % 32;
    let ty = offset / 32;
    if tx >= cols || ty >= rows {
        return None;
    }
    let bg_w = (cols * 8) as i32;
    let bg_h = (rows * 8) as i32;
    let mut sx = ((tx * 8) as i32 - i32::from(layer.h_scroll)).rem_euclid(bg_w);
    if sx >= 256 {
        sx -= bg_w;
    }
    let mut sy =
        ((ty * 8) as i32 - i32::from(layer.v_scroll) - 1 - i32::from(frame.scanout_top_crop))
            .rem_euclid(bg_h);
    if sy >= 224 {
        sy -= bg_h;
    }
    Some((sx as i16, sy as i16))
}

/// Decode OAM into palette-index sprite-tile instances whose 8x8 patterns come
/// ONLY from the asset atlas via the M1 logical CHR source table — never reading
/// `frame.vram` CHR pixel content. Mirrors the per-sprite/per-8x8-tile
/// enumeration of [`extract_modern_sprites_from_vram`] (same culling, sizes,
/// flip-at-tile-granularity, bank selection, tile addressing).
///
/// The CHR tile slot is `slot = bank_base/16 + used_tile` (bank_base from the OAM
/// bank bit). Missing source (kind 0 / not in atlas) → the tile is skipped. The
/// sprite compositor applies per-instance hflip/vflip while sampling, so cells are
/// emitted UNFLIPPED and the instance carries the flip (matching the from-VRAM
/// variant). Returns `(cells, instances)` with cells re-indexed densely from 0.
pub fn extract_modern_sprites_from_sources<S: SourceTableView + ?Sized>(
    frame: &GpuFrame<'_>,
    src_table: &S,
    atlas: &ModernSourceAtlas,
) -> (Vec<ModernIndexTile>, Vec<ModernIndexSpriteInstance>) {
    let debug_pixel = crate::debug_env::var!("ZELDA3_DEBUG_MODERN_OBJ_PIXEL")
        .ok()
        .and_then(|value| {
            let (x, y) = value.split_once(',')?;
            Some((x.parse::<i16>().ok()?, y.parse::<i16>().ok()?))
        });
    let oam = frame.oam;
    let obj = &frame.obj;
    let obj_vram = frame.obj_vram();
    let drawn = compute_obj_drawn_tiles(frame);
    let mut four_bpp_cache = FourBppFrameCache::default();
    let mut cells: Vec<ModernIndexTile> = Vec::new();
    // atlas cell id -> local dense cell id
    let mut cell_ids: crate::fast_hash::FxHashMap<u32, u32> =
        crate::fast_hash::FxHashMap::default();
    let mut out = Vec::new();

    for sprite_num in 0..128usize {
        let idx = sprite_num * 2;
        let oam0 = oam.get(idx).copied().unwrap_or(0);

        let y_byte = ((oam0 >> 8) & 0xff) as i32;
        if y_byte == 0xf0 {
            continue;
        }
        let top_y = ((y_byte + 1) & 0xff) - 1;

        let hi_word = oam.get(0x100 + idx / 16).copied().unwrap_or(0);
        let hi_bits = (hi_word >> (idx % 16)) as i32;
        let size = SPRITE_SIZES[(obj.obj_size & 7) as usize][((hi_bits >> 1) & 1) as usize] as i32;

        let object_x = (oam0 & 0xff) as i32 + (hi_bits & 1) * 256;
        if object_x > 256 && object_x + size - 1 < 512 {
            continue;
        }
        let mut x = object_x;
        if x >= 256 {
            x -= 512;
        }
        if x <= -size {
            continue;
        }

        let oam1 = oam.get(idx + 1).copied().unwrap_or(0);
        let hflip = oam1 & 0x4000 != 0;
        let vflip = oam1 & 0x8000 != 0;
        let palette = ((oam1 & 0x0e00) >> 9) as u8;
        let priority = ((oam1 & 0x3000) >> 12) as u8;
        let bank_base = if oam1 & 0x0100 != 0 {
            obj.tile_adr2
        } else {
            obj.tile_adr1
        };
        let chr_slot_base = bank_base as usize / 16;
        let tile_row_base = ((oam1 & 0xff) >> 4) as i32;
        let tile_col_base = (oam1 & 0x0f) as i32;

        let tiles_per_side = size / 8;
        for sty in 0..tiles_per_side {
            for stx in 0..tiles_per_side {
                let src_col_tile = if hflip { tiles_per_side - 1 - stx } else { stx };
                let src_row_tile = if vflip { tiles_per_side - 1 - sty } else { sty };
                let used_tile = (((tile_row_base + src_row_tile) << 4)
                    | ((tile_col_base + src_col_tile) & 0x0f))
                    as usize;

                let screen_x = (x + stx * 8) as i16;
                let screen_y = obj_tile_screen_y(top_y, sty, frame.scanout_top_crop);
                let slot = chr_slot_base + used_tile;
                let row_mask = obj_row_mask(&drawn, sprite_num, screen_x, screen_y);
                if debug_pixel.is_some_and(|(debug_x, debug_y)| {
                    debug_x >= screen_x
                        && debug_x < screen_x + 8
                        && debug_y >= screen_y
                        && debug_y < screen_y + 8
                }) {
                    eprintln!(
                        "modern_obj_candidate target={:?} sprite={} tile_origin=({}, {}) size={} oam={:04x}/{:04x} used_tile={:02x} slot={:04x} row_mask={:02x}",
                        debug_pixel,
                        sprite_num,
                        screen_x,
                        screen_y,
                        size,
                        oam0,
                        oam1,
                        used_tile,
                        slot,
                        row_mask,
                    );
                }
                if row_mask == 0 {
                    continue; // fully dropped by the per-scanline OBJ budget
                }

                let (kind, mut pack, mut tile_off) = src_table.get(slot);
                if kind == CHR_KIND_BG_STREAM {
                    // Sprite CHR is content-hashed (kind BG_STREAM). Re-derive the key
                    // from the FRAME-END pixels so it matches the assets dump (the tag the
                    // game wrote at rehash time can desync from the drawn pixels because
                    // sprite CHR uploads incrementally). See `content_hash32_slot`.
                    let h = four_bpp_cache.content_hash(obj_vram, slot);
                    pack = (h >> 16) as u16;
                    tile_off = (h & 0xffff) as u16;
                }
                // Link (kind=3) uses a content key rather than the raw source identity:
                // pose DMA offsets are reused across poses, but the frame-end tile pixels
                // are injective enough to select the exact PNG/source cell.
                let content_key = if kind == CHR_KIND_LINK {
                    let h = four_bpp_cache.content_hash(obj_vram, slot);
                    Some((CHR_KIND_LINK_CONTENT, (h >> 16) as u16, (h & 0xffff) as u16))
                } else if kind == 0 {
                    // Reset-time OBJ has no logical upload record yet. Its
                    // pattern still has a deterministic PNG asset identity;
                    // use a content-addressed sprite key so the renderer
                    // selects canonical art instead of rendering VRAM bytes.
                    let h = four_bpp_cache.content_hash(obj_vram, slot);
                    Some((2, (h >> 16) as u16, (h & 0xffff) as u16))
                } else {
                    None
                };
                let resolved = content_key
                    .and_then(|(k, p, t)| source_cell(atlas, k, p, t).map(|src| (k, p, t, src)))
                    .or_else(|| {
                        if kind == CHR_KIND_LINK {
                            None
                        } else {
                            source_cell(atlas, kind, pack, tile_off)
                                .map(|src| (kind, pack, tile_off, src))
                        }
                    });
                let cell_id = if let Some((source_kind, source_pack, source_tile, src)) = resolved {
                    *cell_ids.entry(src.id).or_insert_with(|| {
                        let id = cells.len() as u32;
                        cells.push(ModernIndexTile {
                            id,
                            indices: src.indices,
                            source_key: crate::modern_source_atlas::modern_source_key(
                                source_kind,
                                source_pack,
                                source_tile,
                            ),
                            hflip: false,
                            vflip: false,
                        });
                        id
                    })
                } else {
                    // A logical source tag can be absent during reset and an
                    // incremental upload. Re-key the captured palette-index
                    // pattern to the matching canonical PNG cell before
                    // considering it unresolved. This is asset selection, not
                    // a VRAM render fallback: the emitted cell and source key
                    // both come from the source atlas.
                    let indices = four_bpp_cache.decode(obj_vram, slot * 16, 0);
                    if indices.iter().all(|index| *index == 0) {
                        continue;
                    }
                    if let Some((source_key, src)) = source_cell_by_indices(atlas, &indices) {
                        *cell_ids.entry(src.id).or_insert_with(|| {
                            let id = cells.len() as u32;
                            cells.push(ModernIndexTile {
                                id,
                                indices: src.indices,
                                source_key,
                                hflip: false,
                                vflip: false,
                            });
                            id
                        })
                    } else {
                        // The pattern is genuinely absent from the canonical
                        // asset set. Keep it visible for diagnostics, but mark
                        // it unresolved so the production GPU route fails
                        // rather than silently using a VRAM compositor.
                        if crate::debug_env::var_os!("ZELDA3_DEBUG_ASSET_COVERAGE").is_some() {
                            eprintln!(
                                "unresolved_sprite_source slot={slot:04x} source=({kind},{pack:04x},{tile_off:04x}) content_key={:08x} indices={}",
                                four_bpp_cache.content_hash(obj_vram, slot),
                                indices
                                    .iter()
                                    .map(|index| format!("{index:x}"))
                                    .collect::<String>(),
                            );
                        }
                        *cell_ids
                            .entry(0x8000_0000 | slot as u32)
                            .or_insert_with(|| {
                                let id = cells.len() as u32;
                                cells.push(ModernIndexTile {
                                    id,
                                    indices,
                                    source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
                                    hflip: false,
                                    vflip: false,
                                });
                                id
                            })
                    }
                };

                if debug_pixel.is_some_and(|(debug_x, debug_y)| {
                    debug_x >= screen_x
                        && debug_x < screen_x + 8
                        && debug_y >= screen_y
                        && debug_y < screen_y + 8
                }) {
                    let raw_indices = four_bpp_cache.decode(obj_vram, slot * 16, 0);
                    let resolved_cell = &cells[cell_id as usize];
                    let palette_start = 0x80 + usize::from(palette) * 16;
                    eprintln!(
                        "modern_obj_pixel target={:?} sprite={} tile_origin=({}, {}) size={} oam={:04x}/{:04x} used_tile={:02x} slot={:04x} source=({},{:04x},{:04x}) content_key={:?} cell_id={} cell_source={:016x} palette={} palette_words={:04x?} raw_indices={} resolved_indices={}",
                        debug_pixel,
                        sprite_num,
                        screen_x,
                        screen_y,
                        size,
                        oam0,
                        oam1,
                        used_tile,
                        slot,
                        kind,
                        pack,
                        tile_off,
                        content_key,
                        cell_id,
                        resolved_cell.source_key,
                        palette,
                        &frame.cgram[palette_start..palette_start + 16],
                        raw_indices
                            .iter()
                            .map(|index| format!("{index:x}"))
                            .collect::<String>(),
                        resolved_cell
                            .indices
                            .iter()
                            .map(|index| format!("{index:x}"))
                            .collect::<String>(),
                    );
                }

                out.push(ModernIndexSpriteInstance {
                    cell_id,
                    screen_x,
                    screen_y,
                    palette,
                    priority,
                    hflip,
                    vflip,
                    row_mask,
                });
            }
        }
    }

    (cells, out)
}

pub fn extract_asset_resolved_modern_frame_from_sources<S: SourceTableView + ?Sized>(
    frame: &GpuFrame<'_>,
    src_table: &S,
    atlas: &ModernSourceAtlas,
) -> AssetResolvedModernFrame {
    let (mut modern, bg_cells, mut rich_bg_missing_sources) =
        extract_modern_frame_from_sources_with_missing_sources(frame, src_table, atlas);
    let mut bg_cells = bg_cells;
    // A semantic BG3 replacement is valid only when the capture has an
    // explicit source-tile identity. Dialogue/VWF metadata alone must not
    // re-key its runtime-composed tiles from pixel patterns.
    if !frame.bg3_source_tiles.is_empty() {
        replace_bg3_with_live_keyed_cells(frame, atlas, &mut modern, &mut bg_cells);
        rich_bg_missing_sources.retain(|missing| missing.layer_index != Some(2));
    }
    let (sprite_cells, sprites) = extract_modern_sprites_from_sources(frame, src_table, atlas);
    modern.index_sprites = sprites;
    let (unresolved_stats, fallback_missing_sources) =
        unresolved_sources_for_modern_frame(&modern, &bg_cells, &sprite_cells);
    if rich_bg_missing_sources.is_empty() {
        rich_bg_missing_sources.extend(
            fallback_missing_sources
                .iter()
                .filter(|missing| missing.surface == MissingAssetSurface::Bg)
                .cloned(),
        );
    }
    rich_bg_missing_sources.extend(
        fallback_missing_sources
            .into_iter()
            .filter(|missing| missing.surface == MissingAssetSurface::Sprite),
    );
    AssetResolvedModernFrame {
        frame: modern,
        bg_cells,
        sprite_cells,
        unresolved_stats,
        missing_sources: rich_bg_missing_sources,
    }
}

/// Adds semantic VWF glyphs as ordinary indexed BG3 cells. The runtime BG3
/// chunks covered by these glyph runs are deliberately culled above; this is
/// their source-PNG replacement for the shared screen compositor.
pub fn append_source_vwf_glyph_cells(
    modern: &mut ModernFrame,
    bg_cells: &mut Vec<ModernIndexTile>,
    glyph_atlas: &crate::modern_variant_atlas::DialogueVwfGlyphAtlas,
    runs: &[ModernVwfGlyphRun],
) {
    let box_palette = modern.dialogue_box_tilemap_palette;
    let Some(bg3) = modern.bg_layers.get_mut(2) else {
        return;
    };
    for run in runs {
        let Some(glyph) = glyph_atlas
            .glyphs
            .iter()
            .find(|glyph| glyph.code == run.source_glyph_code() as u8)
        else {
            continue;
        };
        if glyph.indices.len() != 16 * 16 {
            continue;
        }
        // BG3's 2bpp colors occupy four CGRAM entries per palette. The row
        // comes from the box's own tilemap attribute (the intro telepathy box
        // maps its cells with palette 6, ordinary boxes with 7); an explicit
        // message color command still overrides it.
        let palette = run.dialogue_color.or(box_palette).unwrap_or(7) & 7;
        for quadrant in 0..4usize {
            let mut indices = [0u8; 64];
            let qx = (quadrant & 1) * 8;
            let qy = (quadrant >> 1) * 8;
            for y in 0..8 {
                for x in 0..8 {
                    let source = glyph.indices[(qy + y) * 16 + qx + x];
                    indices[y * 8 + x] = if source == 0 { 0 } else { palette * 4 + source };
                }
            }
            let screen_x = run.screen_x + (qx as i16);
            let screen_y = run.screen_y + (qy as i16);
            // The semantic glyph replaces a culled BG3 chunk, but its z-order
            // remains owned by the surrounding source scene. This preserves
            // the tilemap priority transition that Snes9x exposes during the
            // typewriter reveal without restoring the runtime pixel chunk.
            let priority = bg3
                .index_tiles
                .iter()
                .rev()
                .find(|instance| instance.screen_x == screen_x && instance.screen_y == screen_y)
                .map(|instance| instance.priority)
                .unwrap_or(true);
            let cell_id = bg_cells.len() as u32;
            bg_cells.push(ModernIndexTile {
                id: cell_id,
                indices,
                source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
                hflip: false,
                vflip: false,
            });
            bg3.index_tiles.push(ModernIndexTileInstance {
                cell_id,
                source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
                screen_x,
                screen_y,
                palette: 0,
                hflip: false,
                vflip: false,
                priority,
            });
        }
    }
}

fn replace_bg3_with_live_keyed_cells(
    frame: &GpuFrame<'_>,
    atlas: &ModernSourceAtlas,
    modern: &mut ModernFrame,
    bg_cells: &mut Vec<ModernIndexTile>,
) {
    let (vram_modern, vram_bg_cells) = extract_modern_frame_from_vram(frame);
    let Some(vram_bg3) = vram_modern.bg_layers.get(2) else {
        return;
    };
    let Some(modern_bg3) = modern.bg_layers.get_mut(2) else {
        return;
    };
    modern_bg3.enabled_main = vram_bg3.enabled_main;
    modern_bg3.enabled_sub = vram_bg3.enabled_sub;
    modern_bg3.scroll_x = vram_bg3.scroll_x;
    modern_bg3.scroll_y = vram_bg3.scroll_y;
    modern_bg3.wrap_w = vram_bg3.wrap_w;
    modern_bg3.wrap_h = vram_bg3.wrap_h;
    modern_bg3.tiles.clear();
    modern_bg3.index_tiles.clear();

    let mut remap = HashMap::<u32, (u32, u64)>::new();
    for inst in &vram_bg3.index_tiles {
        let (cell_id, source_key) = if let Some(mapped) = remap.get(&inst.cell_id).copied() {
            mapped
        } else {
            let Some(source_cell) = vram_bg_cells.get(inst.cell_id as usize) else {
                continue;
            };
            let source_key = source_cell_by_indices(atlas, &source_cell.indices)
                .map(|(key, _)| key)
                .unwrap_or_else(|| {
                    let hash = index_pattern_hash32(&source_cell.indices);
                    crate::modern_source_atlas::modern_source_key(
                        CHR_KIND_BG3_CONTENT,
                        (hash >> 16) as u16,
                        (hash & 0xffff) as u16,
                    )
                });
            let cell_id = bg_cells.len() as u32;
            let mut cell = source_cell.clone();
            cell.id = cell_id;
            cell.source_key = source_key;
            bg_cells.push(cell);
            remap.insert(inst.cell_id, (cell_id, source_key));
            (cell_id, source_key)
        };
        let mut inst = *inst;
        inst.cell_id = cell_id;
        inst.source_key = source_key;
        modern_bg3.index_tiles.push(inst);
    }
}

fn unresolved_sources_for_modern_frame(
    frame: &ModernFrame,
    bg_cells: &[ModernIndexTile],
    sprite_cells: &[ModernIndexTile],
) -> (
    crate::modern_software::VariantAtlasRenderStats,
    Vec<MissingAssetSource>,
) {
    let mut stats = crate::modern_software::VariantAtlasRenderStats::default();
    let mut missing_sources = Vec::new();
    for (layer_index, layer) in frame.bg_layers.iter().enumerate() {
        for inst in &layer.index_tiles {
            let instance_unkeyed = inst.source_key == crate::modern_hd_overrides::NO_SOURCE_KEY;
            let cell = bg_cells.get(inst.cell_id as usize);
            let cell_unkeyed = cell
                .is_none_or(|cell| cell.source_key == crate::modern_hd_overrides::NO_SOURCE_KEY);
            if instance_unkeyed || cell_unkeyed {
                stats.record_bg_draw(
                    layer_index,
                    &crate::modern_variant_atlas::VariantAtlasDraw::Unkeyed,
                );
                missing_sources.push(MissingAssetSource {
                    surface: MissingAssetSurface::Bg,
                    layer_index: Some(layer_index as u8),
                    cell_id: inst.cell_id,
                    screen_x: inst.screen_x,
                    screen_y: inst.screen_y,
                    palette: inst.palette,
                    instance_source_key: inst.source_key,
                    cell_source_key: cell.map(|cell| cell.source_key),
                    source_kind: None,
                    source_pack: None,
                    source_tile_off: None,
                    chr_slot: None,
                    tile_number: None,
                    tilemap_word: None,
                    pattern_hash: None,
                });
            }
        }
    }
    for inst in &frame.index_sprites {
        let cell = sprite_cells.get(inst.cell_id as usize);
        let cell_unkeyed =
            cell.is_none_or(|cell| cell.source_key == crate::modern_hd_overrides::NO_SOURCE_KEY);
        if cell_unkeyed {
            stats.record_sprite_draw(&crate::modern_variant_atlas::VariantAtlasDraw::Unkeyed);
            missing_sources.push(MissingAssetSource {
                surface: MissingAssetSurface::Sprite,
                layer_index: None,
                cell_id: inst.cell_id,
                screen_x: inst.screen_x,
                screen_y: inst.screen_y,
                palette: inst.palette,
                instance_source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
                cell_source_key: cell.map(|cell| cell.source_key),
                source_kind: None,
                source_pack: None,
                source_tile_off: None,
                chr_slot: None,
                tile_number: None,
                tilemap_word: None,
                pattern_hash: None,
            });
        }
    }
    (stats, missing_sources)
}

#[cfg(test)]
#[path = "modern_extract_tests.rs"]
mod tests;
