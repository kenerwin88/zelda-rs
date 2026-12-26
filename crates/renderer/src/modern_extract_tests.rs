use super::*;
use crate::gpu_frame::GpuBg3VwfGlyphRun;
use crate::modern_assets::{ModernTileAtlasAsset, ModernTileAtlasEntry};
use crate::modern_index_atlas::ModernIndexTile;
use crate::modern_palette::snes_cgram_to_rgba;
use crate::test_support::test_gpu_frame;

#[test]
fn mapped_source_table_view_reads_slots_without_tuple_copy() {
    #[derive(Clone, Copy)]
    struct Entry {
        kind: u8,
        pack: u16,
        tile_off: u16,
    }

    let entries = [
        Entry {
            kind: 1,
            pack: 0x12,
            tile_off: 0x34,
        },
        Entry {
            kind: 1,
            pack: 0x12,
            tile_off: 0x35,
        },
    ];
    let view =
        MappedSourceTableView::new(&entries, |src: &Entry| (src.kind, src.pack, src.tile_off));

    assert_eq!(SourceTableView::get(&view, 0), (1, 0x12, 0x34));
    assert_eq!(SourceTableView::get(&view, 1), (1, 0x12, 0x35));
    assert_eq!(SourceTableView::get(&view, usize::MAX), (0, 0, 0));

    impl From<Entry> for (u8, u16, u16) {
        fn from(entry: Entry) -> Self {
            (entry.kind, entry.pack, entry.tile_off)
        }
    }

    let converted_view = MappedSourceTableView::from_entries(&entries);
    assert_eq!(SourceTableView::get(&converted_view, 0), (1, 0x12, 0x34));
    assert_eq!(SourceTableView::get(&converted_view, 1), (1, 0x12, 0x35));
    assert_eq!(SourceTableView::get(&converted_view, usize::MAX), (0, 0, 0));
}

#[test]
fn render_full_from_vram_returns_256x224x4_backdrop() {
    // The unified entry point must return a 256×224×4 RGBA buffer. With a
    // nonzero CGRAM[0] backdrop and no enabled layers, every pixel should be
    // the backdrop color (non-empty / not all-zero).
    let vram = vec![0u16; 0x8000];
    let mut cgram = vec![0u16; 0x100];
    cgram[0] = 0x7fff; // white backdrop (SNES BGR555)
    let oam = vec![0u16; 0x110];
    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.mode = 1;
    frame.screen_enabled = [0, 0];

    let rgba = render_modern_frame_full_from_vram(&frame);
    assert_eq!(rgba.len(), 256 * 224 * 4);
    // Backdrop is non-black; buffer is not all-zero.
    assert!(rgba.iter().any(|&b| b != 0), "frame buffer is empty");
    // Alpha channel is opaque.
    assert!(rgba.chunks_exact(4).all(|px| px[3] == 0xff));
}

#[test]
fn render_full_from_sources_matches_manual_extract_and_render() {
    use crate::modern_source_atlas::ModernSourceAtlas;

    let atlas = ModernSourceAtlas::from_keyed_cells_for_test(vec![], &[]);
    let table = |slot: usize| -> (u8, u16, u16) {
        if slot == 0x200 + 4 {
            (1, 5, 3)
        } else {
            (0, 0, 0)
        }
    };

    let mut vram = vec![0u16; 0x8000];
    let mut cgram = vec![0u16; 0x100];
    let oam = vec![0u16; 0x110];
    cgram[1] = 0x001f; // red in SNES BGR555
    vram[0] = 4; // BG1 tilemap entry: tile# 4
    vram[0x2040] = 0x0001; // live generic BG pixel at row0 x7 -> index 1
    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.mode = 1;
    frame.bg[0].tilemap_adr = 0;
    frame.bg[0].tile_adr = 0x2000;
    frame.screen_enabled = [0x01, 0x00];

    let (mut modern, bg_cells) = extract_modern_frame_from_sources(&frame, &table, &atlas);
    let (sprite_cells, sprites) = extract_modern_sprites_from_sources(&frame, &table, &atlas);
    modern.index_sprites = sprites;
    let ctx = crate::modern_hd_overrides::HdOverrideCtx::disabled();
    let manual = crate::modern_software::render_modern_frame_full_scaled(
        &modern,
        &bg_cells,
        &sprite_cells,
        &ctx,
        1,
    );
    let helper = render_modern_frame_full_scaled_from_sources(&frame, &table, &atlas, &ctx, 1);

    assert_eq!(helper, manual);
}

#[test]
fn extract_from_sources_emits_atlas_cell_for_injective_bg_tile() {
    use crate::modern_source_atlas::ModernSourceAtlas;
    // Only CHR_KIND_BG_STREAM (=6, content-hashed) resolves via the atlas; generic
    // CHR_KIND_BG (=1) and CHR_KIND_BG_ANIM (=5) decode from live VRAM. The
    // BG_STREAM key is RE-DERIVED from the tile's frame-end VRAM pixels
    // (content_hash32_slot), NOT the source-table tag's pack/tile_off — so the
    // source table below can report an arbitrary (pack, tile_off); the render
    // ignores it and keys by the hash. The atlas cell must be keyed by that hash.
    let cgram = vec![0u16; 0x100];
    let oam = vec![0u16; 0x110];

    // Source-table tag: BG CHR base tile_adr=0x2000 → slot base 0x200. Tile# 4 →
    // slot 0x204. The tag's pack/tile_off (5, 3) are intentionally ignored by the
    // re-key; only kind=CHR_KIND_BG_STREAM matters.
    let table = |slot: usize| -> (u8, u16, u16) {
        if slot == 0x200 + 4 {
            (CHR_KIND_BG_STREAM, 5, 3)
        } else {
            (0, 0, 0)
        }
    };

    // Give slot 0x204's CHR tile (VRAM words 0x2040..0x2050) distinctive pixels so
    // its content hash is non-trivial; key the atlas cell by that hash.
    let mut vram = vec![0u16; 0x8000];
    for (i, w) in vram[0x2040..0x2050].iter_mut().enumerate() {
        *w = 0x1000u16.wrapping_add(i as u16);
    }
    vram[0] = 4; // tile# 4, palette 0, no flip, at row0 col0
    let h = content_hash32_slot(&vram, 0x204);
    let indices = decode_snes_4bpp_tile_indices(&vram, 0x2000, 4);
    let cell = ModernIndexTile {
        id: 0,
        indices,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    };
    let atlas = ModernSourceAtlas::from_keyed_cells_for_test(
        vec![cell],
        &[(CHR_KIND_BG_STREAM, (h >> 16) as u16, (h & 0xffff) as u16, 0)],
    );

    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.mode = 1;
    frame.bg[0].tilemap_adr = 0;
    frame.bg[0].tile_adr = 0x2000;
    frame.screen_enabled = [0x01, 0x00];

    let (modern, cells) = extract_modern_frame_from_sources(&frame, &table, &atlas);
    assert_eq!(cells.len(), 1, "one cell emitted from the atlas source");
    assert_eq!(cells[0].indices, indices);
    let tiles = &modern.bg_layers[0].index_tiles;
    assert_eq!(tiles.len(), 1);
    assert_eq!(tiles[0].cell_id, 0);
    assert_eq!(
        tiles[0].source_key,
        crate::modern_source_atlas::modern_source_key(
            CHR_KIND_BG_STREAM,
            (h >> 16) as u16,
            (h & 0xffff) as u16,
        ),
        "atlas-backed BG draw instances carry their logical source key"
    );
    assert_eq!(tiles[0].screen_x, 0);
    // +1 vertical fetch offset, no scroll: (0-0-1).rem_euclid(256)=255 → -=256 → -1.
    assert_eq!(tiles[0].screen_y, -1);
    assert_eq!(tiles[0].palette, 0);
    // The source cell is accepted only when it is byte-exact for the frame-end
    // content hash.

    // A BG_STREAM tile whose content hash is NOT in the atlas must remain visible
    // by falling back to a live-VRAM indexed cell. This keeps existing assets
    // correct while regenerated source atlases catch up to new hash keys.
    let table_miss = |slot: usize| -> (u8, u16, u16) {
        if slot == 0x200 + 9 {
            (CHR_KIND_BG_STREAM, 5, 99)
        } else {
            (0, 0, 0)
        }
    };
    let mut vram2 = vec![0u16; 0x8000];
    for (i, w) in vram2[0x2090..0x20a0].iter_mut().enumerate() {
        *w = 0x7abcu16.wrapping_sub(i as u16); // distinct content → different hash
    }
    vram2[0] = 9; // tile# 9 → slot 0x209
    let mut frame2 = test_gpu_frame(&vram2, &cgram, &oam, 15, false);
    frame2.mode = 1;
    frame2.bg[0].tile_adr = 0x2000;
    frame2.screen_enabled = [0x01, 0x00];
    let (modern2, cells2) = extract_modern_frame_from_sources(&frame2, &table_miss, &atlas);
    assert_eq!(cells2.len(), 1, "missing hash falls back to live VRAM");
    assert_eq!(
        cells2[0].source_key,
        crate::modern_hd_overrides::NO_SOURCE_KEY,
        "live fallback cells remain unkeyed until the source atlas is regenerated"
    );
    assert_eq!(modern2.bg_layers[0].index_tiles.len(), 1);
}

#[test]
fn extract_from_sources_decodes_generic_bg_from_live_vram() {
    use crate::modern_source_atlas::ModernSourceAtlas;
    // Generic CHR_KIND_BG (=1) is NOT injective by `(pack, tile_off)` (the
    // theme-dependent high/low 3bpp→4bpp conversion is not encoded in the key),
    // so the off-VRAM path must decode it from LIVE VRAM to stay byte-exact with
    // the from-VRAM oracle — even when the source table reports a kind=1 tag and
    // the atlas holds a (stale) cell for that key. Here the atlas's kind=1 cell
    // (index 7) must be IGNORED in favour of either an exact content-hash source
    // hit or the live VRAM fallback.
    let mut stale = [0u8; 64];
    stale[0] = 7;
    let stale_cell = ModernIndexTile {
        id: 0,
        indices: stale,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    };
    let table = |slot: usize| -> (u8, u16, u16) {
        if slot == 0x200 + 4 {
            (1, 5, 3)
        } else {
            (0, 0, 0)
        }
    };

    let mut vram = vec![0u16; 0x8000];
    let cgram = vec![0u16; 0x100];
    // Zeroed OAM is not empty hardware state: it places every sprite at
    // the top-left and the SNES range limit admits the first 32. Keep this
    // BG-only fixture source-valid by moving all 128 entries off-screen.
    let mut oam = vec![0u16; 0x110];
    for sprite in 0..128usize {
        oam[sprite * 2] = 0xf000;
    }
    vram[0] = 4; // BG1 tilemap entry: tile# 4
                 // Live 4bpp CHR for tile#4 at chr_base 0x2000: tile_base = 0x2000 + 4*16 =
                 // 0x2040. Row 0 plane01 word: set pixel x=7 (bit 0x01) in plane0 → index 1.
    vram[0x2040] = 0x0001;
    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.mode = 1;
    frame.bg[0].tilemap_adr = 0;
    frame.bg[0].tile_adr = 0x2000;
    frame.screen_enabled = [0x01, 0x00];

    let h = content_hash32_slot(&vram, 0x200 + 4);
    let live_indices = decode_snes_4bpp_tile_indices(&vram, 0x2000, 4);
    let hash_cell = ModernIndexTile {
        id: 1,
        indices: live_indices,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    };
    let atlas = ModernSourceAtlas::from_keyed_cells_for_test(
        vec![stale_cell.clone(), hash_cell],
        &[
            (1, 5, 3, 0),
            (CHR_KIND_BG_STREAM, (h >> 16) as u16, (h & 0xffff) as u16, 1),
        ],
    );
    let (modern, cells) = extract_modern_frame_from_sources(&frame, &table, &atlas);
    assert_eq!(cells.len(), 1, "one exact content-hash cell emitted");
    // Live decode: pixel (row 0, x=7) = 1; the stale kind=1 atlas index 7 is NOT used.
    assert_eq!(cells[0].indices[7], 1, "generic BG used exact content hash");
    assert_eq!(cells[0].indices[0], 0);
    let tiles = &modern.bg_layers[0].index_tiles;
    assert_eq!(tiles.len(), 1);
    assert_eq!(tiles[0].cell_id, 0);
    assert_eq!(
        tiles[0].source_key,
        crate::modern_source_atlas::modern_source_key(
            CHR_KIND_BG_STREAM,
            (h >> 16) as u16,
            (h & 0xffff) as u16,
        )
    );

    let stale_only_atlas =
        ModernSourceAtlas::from_keyed_cells_for_test(vec![stale_cell], &[(1, 5, 3, 0)]);
    let (modern_fallback, fallback_cells) =
        extract_modern_frame_from_sources(&frame, &table, &stale_only_atlas);
    assert_eq!(
        fallback_cells.len(),
        1,
        "missing source identity is still represented for unsupported reporting"
    );
    assert_eq!(
        fallback_cells[0].source_key,
        crate::modern_hd_overrides::NO_SOURCE_KEY
    );
    assert_eq!(fallback_cells[0].indices[7], 1);
    assert_eq!(modern_fallback.bg_layers[0].index_tiles[0].source_key, 0);
    let strict_fallback =
        extract_asset_resolved_modern_frame_from_sources(&frame, &table, &stale_only_atlas);
    assert!(strict_fallback.has_unresolved_sources());
    assert_eq!(
        strict_fallback.unresolved_stats.unkeyed_bg12_fallback_draws,
        1
    );
    assert_eq!(strict_fallback.missing_source_count(), 1);
    assert_eq!(
        strict_fallback.missing_sources[0],
        MissingAssetSource {
            surface: MissingAssetSurface::Bg,
            layer_index: Some(0),
            cell_id: 0,
            screen_x: 0,
            screen_y: -1,
            palette: 0,
            instance_source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
            cell_source_key: Some(crate::modern_hd_overrides::NO_SOURCE_KEY),
            source_kind: Some(CHR_KIND_BG_STREAM),
            source_pack: Some((h >> 16) as u16),
            source_tile_off: Some((h & 0xffff) as u16),
            chr_slot: Some((0x200 + 4) as u32),
            tile_number: Some(4),
            tilemap_word: Some(4),
            pattern_hash: Some(index_pattern_hash32(&live_indices)),
        }
    );
    assert!(strict_fallback
        .missing_source_report(4)
        .contains("src=(kind=6,pack="));

    let exact_pattern_cell = ModernIndexTile {
        id: 2,
        indices: live_indices,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    };
    let exact_pattern_atlas =
        ModernSourceAtlas::from_keyed_cells_for_test(vec![exact_pattern_cell], &[(1, 7, 8, 0)]);
    let (modern_pattern, pattern_cells) =
        extract_modern_frame_from_sources(&frame, &table, &exact_pattern_atlas);
    assert_eq!(pattern_cells.len(), 1, "exact PNG source pattern emitted");
    assert_eq!(
        pattern_cells[0].source_key,
        crate::modern_source_atlas::modern_source_key(1, 7, 8),
        "exact PNG pattern match resolves to the asset identity"
    );
    assert_eq!(
        modern_pattern.bg_layers[0].index_tiles[0].source_key,
        crate::modern_source_atlas::modern_source_key(1, 7, 8)
    );
    let strict_pattern =
        extract_asset_resolved_modern_frame_from_sources(&frame, &table, &exact_pattern_atlas);
    assert!(!strict_pattern.has_unresolved_sources());
}

#[test]
fn flipped_bg_fallback_matches_atlas_by_unflipped_pattern() {
    use crate::modern_source_atlas::ModernSourceAtlas;
    // Route frame 732911 (dungeon map fade): tilemap entries 0x0b71 and
    // 0x8b71 reference the same room tile, the second V-flipped. The tile
    // has no atlas source key; the pixel-pattern fallback must look the
    // atlas up by the UNFLIPPED live pattern and apply the instance flip,
    // never match the flipped pattern and flip again. Whatever the atlas
    // holds, the effective drawn pattern must equal the flipped live tile.
    let mut vram = vec![0u16; 0x8000];
    let cgram = vec![0u16; 0x100];
    let mut oam = vec![0u16; 0x110];
    for sprite in 0..128usize {
        oam[sprite * 2] = 0xf000;
    }
    // Tile 4 at chr_base 0x2000: row 0 blank, rows 1..7 filled with index 1.
    for row in 1..8usize {
        vram[0x2040 + row] = 0x00ff;
    }
    vram[0] = 0x8004; // BG1 (0,0): tile 4, V-flip
    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.mode = 1;
    frame.bg[0].tilemap_adr = 0;
    frame.bg[0].tile_adr = 0x2000;
    frame.screen_enabled = [0x01, 0x00];
    let unflipped = decode_snes_4bpp_tile_indices(&vram, 0x2000, 4);
    let flipped = decode_snes_4bpp_tile_indices(&vram, 0x2000, 0x8004);
    assert_ne!(unflipped, flipped);
    let effective = |modern: &ModernFrame, cells: &[ModernIndexTile]| -> [u8; 64] {
        let tile = &modern.bg_layers[0].index_tiles[0];
        flip_index_pattern(
            &cells[tile.cell_id as usize].indices,
            tile.hflip,
            tile.vflip,
        )
    };
    let cell = |id: u32, indices: [u8; 64]| ModernIndexTile {
        id,
        indices,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    };
    let generic_table = |slot: usize| -> (u8, u16, u16) {
        if slot == 0x200 + 4 {
            (1, 5, 3)
        } else {
            (0, 0, 0)
        }
    };
    let stream_table = |slot: usize| -> (u8, u16, u16) {
        if slot == 0x200 + 4 {
            (CHR_KIND_BG_STREAM, 0x1234, 0x5678)
        } else {
            (0, 0, 0)
        }
    };
    // The atlas holds only a cell equal to the FLIPPED pattern (some other
    // authored tile happens to look like it): it must not be re-flipped.
    let flipped_only =
        ModernSourceAtlas::from_keyed_cells_for_test(vec![cell(0, flipped)], &[(1, 7, 8, 0)]);
    // The atlas holds the canonical unflipped cell: matched, then flipped.
    let canonical =
        ModernSourceAtlas::from_keyed_cells_for_test(vec![cell(0, unflipped)], &[(1, 7, 9, 0)]);
    for (label, table) in [
        ("generic", &generic_table as &dyn SourceTableView),
        ("stream", &stream_table as &dyn SourceTableView),
    ] {
        let (modern, cells) = extract_modern_frame_from_sources(&frame, table, &flipped_only);
        assert_eq!(
            effective(&modern, &cells),
            flipped,
            "{label}: flipped-pattern atlas cell must not be flipped again"
        );
        let (modern, cells) = extract_modern_frame_from_sources(&frame, table, &canonical);
        assert_eq!(
            effective(&modern, &cells),
            flipped,
            "{label}: canonical atlas cell is drawn with the instance flip"
        );
        assert_eq!(
            modern.bg_layers[0].index_tiles[0].source_key,
            crate::modern_source_atlas::modern_source_key(1, 7, 9),
            "{label}: the canonical cell resolves the asset identity"
        );
    }
}

#[test]
fn bg_decoder_cache_does_not_replace_raw_tilemap_vram() {
    use crate::modern_source_atlas::ModernSourceAtlas;

    let mut raw_vram = vec![0u16; 0x8000];
    raw_vram[0] = 4;
    raw_vram[0x2040] = 0x0001;
    let mut decoded_vram = raw_vram.clone();
    decoded_vram[0] = 5;
    decoded_vram[0x2040] = 0x0101;
    let cgram = vec![0u16; 0x100];
    let oam = vec![0u16; 0x110];
    let mut frame = test_gpu_frame(&raw_vram, &cgram, &oam, 15, false);
    frame.bg_vram = Some(&decoded_vram);
    frame.mode = 1;
    frame.bg[0].tilemap_adr = 0;
    frame.bg[0].tile_adr = 0x2000;
    frame.screen_enabled = [0x01, 0x00];

    let atlas = ModernSourceAtlas::from_keyed_cells_for_test(vec![], &[]);
    let table = |_slot: usize| (0, 0, 0);
    let (modern, cells) = extract_modern_frame_from_sources(&frame, &table, &atlas);
    let first = &modern.bg_layers[0].index_tiles[0];
    assert_eq!(
        cells[first.cell_id as usize].indices[7], 3,
        "raw tilemap selects tile 4 while its pattern pixels come from the decoded BG cache"
    );
}

#[test]
fn extract_from_sources_decodes_bg3_from_live_vram_palette_zero() {
    use crate::modern_source_atlas::ModernSourceAtlas;
    // BG3 source keys that were dropped as ambiguous are decoded from live VRAM,
    // with the BG3->CGRAM palette baked into the cell and rendered at instance
    // palette 0.
    let atlas = ModernSourceAtlas::from_keyed_cells_for_test(vec![], &[]);
    let table = |_slot: usize| -> (u8, u16, u16) { (0, 0, 0) };

    let mut vram = vec![0u16; 0x8000];
    let cgram = vec![0u16; 0x100];
    let oam = vec![0u16; 0x110];
    // BG3 tilemap at adr 0; entry = tile#7, palette 3 (bits 12:10 = 3 << 10).
    vram[0] = 7 | (3 << 10);
    // 2bpp CHR for tile#7 at chr_base 0x1000: tile_base = 0x1000 + 7*8 = 0x1038.
    // Row 0 word = bp0 | (bp1 << 8). Set pixel x=0 (bit 0x80) to pal_idx 2
    // (bp1 bit set, bp0 clear): word = 0x80 << 8 = 0x8000.
    vram[0x1038] = 0x8000;
    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.mode = 1;
    frame.bg[2].tilemap_adr = 0;
    frame.bg[2].tile_adr = 0x1000;
    frame.screen_enabled = [0x04, 0x00]; // BG3 main

    let (modern, cells) = extract_modern_frame_from_sources(&frame, &table, &atlas);
    assert_eq!(cells.len(), 1, "BG3 cell decoded from live VRAM");
    // Baked CGRAM index = palette*4 + pal_idx = 3*4 + 2 = 14.
    assert_eq!(cells[0].indices[0], 14);
    let tiles = &modern.bg_layers[2].index_tiles;
    assert_eq!(tiles.len(), 1);
    assert_eq!(tiles[0].cell_id, 0);
    // BG3 bakes CGRAM into the cell, so the instance palette is 0.
    assert_eq!(tiles[0].palette, 0);
    assert_eq!(
        tiles[0].source_key,
        crate::modern_hd_overrides::NO_SOURCE_KEY
    );
}

#[test]
fn asset_resolved_semantic_bg3_uses_live_keyed_cells_over_stale_source_hit() {
    use crate::gpu_frame::GpuBg3SourceTile;
    use crate::modern_source_atlas::ModernSourceAtlas;

    let stale_cell = ModernIndexTile {
        id: 0,
        indices: [0u8; 64],
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    };
    let source_pack = 7 | (6 << 10);
    let atlas = ModernSourceAtlas::from_keyed_cells_for_test(
        vec![stale_cell],
        &[(CHR_KIND_BG3, source_pack, 0, 0)],
    );
    let table = |_slot: usize| -> (u8, u16, u16) { (0, 0, 0) };

    let mut vram = vec![0u16; 0x8000];
    let mut cgram = vec![0u16; 0x100];
    let mut oam = vec![0u16; 0x110];
    for sprite in 0..128usize {
        oam[sprite * 2] = 0xf000;
    }
    cgram[25] = 0x3800;
    let tilemap_addr = 19 * 32 + 5;
    vram[tilemap_addr] = 7 | (6 << 10) | 0x2000;
    vram[7 * 8 + 1] = 0x0080; // local (0,1): pal_idx 1 -> baked CGRAM index 25.

    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.bg[2].tilemap_adr = 0;
    frame.bg[2].tile_adr = 0;
    frame.screen_enabled = [0x04, 0x00];
    for scanline in frame.scanlines.iter_mut() {
        scanline.screen_enabled_main = 0x04;
    }
    frame.dialogue_message_id = Some(0x1f);
    // The semantic renderer consumes the recorded CHR identity, not a
    // message-id inference. The pixels remain live because this runtime
    // BG3 slot changed after the committed atlas cell was authored.
    let source_tiles = [GpuBg3SourceTile {
        chr_base: 0,
        tile_number: 7,
        source_key: crate::modern_source_atlas::modern_source_key(CHR_KIND_BG3, source_pack, 0),
    }];
    frame.bg3_source_tiles = &source_tiles;

    let resolved = extract_asset_resolved_modern_frame_from_sources(&frame, &table, &atlas);
    assert!(
        !resolved.has_unresolved_sources(),
        "semantic BG3 live cells should stay keyed for the GPU path"
    );
    let source_rgba = crate::modern_software::render_modern_frame_full(
        &resolved.frame,
        &resolved.bg_cells,
        &resolved.sprite_cells,
    );
    let vram_rgba = render_modern_frame_full_from_vram(&frame);
    let offset = (152 * 256 + 40) * 4;
    assert_eq!(
        &source_rgba[offset..offset + 4],
        &vram_rgba[offset..offset + 4]
    );
    assert_eq!(&source_rgba[offset..offset + 3], &[0, 0, 115]);
}

#[test]
fn extract_from_sources_emits_source_key_for_injective_bg3_tile() {
    use crate::modern_source_atlas::{modern_source_key, ModernSourceAtlas};

    let mut baked = [0u8; 64];
    baked[0] = 14;
    let source_cell = ModernIndexTile {
        id: 0,
        indices: baked,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    };
    let source_pack = 7 | (3 << 10);
    let atlas = ModernSourceAtlas::from_keyed_cells_for_test(
        vec![source_cell],
        &[(CHR_KIND_BG3, source_pack, 0, 0)],
    );
    let table = |_slot: usize| -> (u8, u16, u16) { (0, 0, 0) };

    let mut vram = vec![0u16; 0x8000];
    let cgram = vec![0u16; 0x100];
    let oam = vec![0u16; 0x110];
    vram[0] = 7 | (3 << 10);
    vram[0x1038] = 0x8000;
    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.mode = 1;
    frame.bg[2].tilemap_adr = 0;
    frame.bg[2].tile_adr = 0x1000;
    frame.screen_enabled = [0x04, 0x00];

    let (modern, cells) = extract_modern_frame_from_sources(&frame, &table, &atlas);

    assert_eq!(cells.len(), 1, "BG3 source cell emitted");
    assert_eq!(cells[0].indices[0], 14);
    let tiles = &modern.bg_layers[2].index_tiles;
    assert_eq!(tiles.len(), 1);
    assert_eq!(tiles[0].palette, 0);
    assert_eq!(
        tiles[0].source_key,
        modern_source_key(CHR_KIND_BG3, source_pack, 0)
    );
}

#[test]
fn extract_from_sources_prefers_bg3_source_tile_sidecar_key() {
    use crate::gpu_frame::GpuBg3SourceTile;
    use crate::modern_source_atlas::{modern_source_key, ModernSourceAtlas};

    let atlas = ModernSourceAtlas::from_keyed_cells_for_test(vec![], &[]);
    let table = |_slot: usize| -> (u8, u16, u16) { (0, 0, 0) };

    let mut vram = vec![0u16; 0x8000];
    let cgram = vec![0u16; 0x100];
    let oam = vec![0u16; 0x110];
    vram[0] = 7 | (3 << 10);
    vram[0x1038] = 0x8000;
    let source_key = modern_source_key(10, 0x41, 3);
    let sidecar = [GpuBg3SourceTile {
        chr_base: 0x1000,
        tile_number: 7,
        source_key,
    }];
    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.mode = 1;
    frame.bg[2].tilemap_adr = 0;
    frame.bg[2].tile_adr = 0x1000;
    frame.screen_enabled = [0x04, 0x00];
    frame.bg3_source_tiles = &sidecar;

    let (modern, cells) = extract_modern_frame_from_sources(&frame, &table, &atlas);

    assert_eq!(cells.len(), 1, "BG3 live mask cell emitted");
    assert_eq!(cells[0].indices[0], 14);
    assert_eq!(cells[0].source_key, source_key);
    let tiles = &modern.bg_layers[2].index_tiles;
    assert_eq!(tiles.len(), 1);
    assert_eq!(tiles[0].palette, 0);
    assert_eq!(tiles[0].source_key, source_key);
}

#[test]
fn extract_from_sources_emits_content_source_key_for_dynamic_bg3_tile() {
    use crate::modern_source_atlas::{modern_source_key, ModernSourceAtlas};

    let mut baked = [0u8; 64];
    baked[0] = 14;
    let h = index_pattern_hash32(&baked);
    let source_cell = ModernIndexTile {
        id: 0,
        indices: baked,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    };
    let atlas = ModernSourceAtlas::from_keyed_cells_for_test(
        vec![source_cell],
        &[(
            CHR_KIND_BG3_CONTENT,
            (h >> 16) as u16,
            (h & 0xffff) as u16,
            0,
        )],
    );
    let table = |_slot: usize| -> (u8, u16, u16) { (0, 0, 0) };

    let mut vram = vec![0u16; 0x8000];
    let cgram = vec![0u16; 0x100];
    let oam = vec![0u16; 0x110];
    vram[0] = 7 | (3 << 10);
    vram[0x1038] = 0x8000;
    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.mode = 1;
    frame.bg[2].tilemap_adr = 0;
    frame.bg[2].tile_adr = 0x1000;
    frame.screen_enabled = [0x04, 0x00];

    let (modern, cells) = extract_modern_frame_from_sources(&frame, &table, &atlas);

    assert_eq!(cells.len(), 1, "BG3 content source cell emitted");
    let tile = &modern.bg_layers[2].index_tiles[0];
    assert_eq!(tile.palette, 0);
    assert_eq!(
        tile.source_key,
        modern_source_key(CHR_KIND_BG3_CONTENT, (h >> 16) as u16, (h & 0xffff) as u16)
    );
}

#[test]
fn perf_render_modern_frame_full_from_vram() {
    // Microbenchmark: time the unified live-VRAM render on a synthetic,
    // fully-populated full-screen frame (BG1+BG2 4bpp, BG3 2bpp HUD, 128 OAM
    // sprites). Reports ms/frame and whether it clears the 16.6ms (60fps) bar.
    let mut vram = vec![0u16; 0x8000];
    let mut cgram = vec![0u16; 0x100];
    let mut oam = vec![0u16; 0x110];
    // Fill CGRAM with a varied palette (avoid all-transparent).
    for (i, c) in cgram.iter_mut().enumerate() {
        *c = (i as u16).wrapping_mul(0x0421) | 0x0001;
    }
    // Fill CHR for a pool of 256 tiles with non-trivial bitplanes.
    for (i, w) in vram.iter_mut().enumerate() {
        *w = (i as u16).wrapping_mul(0x9E37) ^ 0x55AA;
    }
    // BG1 (4bpp) + BG2 (4bpp) + BG3 (2bpp) full 32×32 tilemaps, distinct CHR bases.
    for layer in 0..3usize {
        let base = layer * 0x400;
        for cell in 0..0x400usize {
            // nonzero tile# spread across the CHR pool, with a palette spread.
            vram[base + cell] = ((cell as u16 & 0xFF) | ((cell as u16 & 0x7) << 10)) | 0x0001;
        }
    }
    // 128 on-screen sprites (8×8) across the frame.
    for s in 0..128usize {
        let b = s * 2;
        let x = ((s * 2) % 248) as u16;
        let y = ((s * 13) % 216) as u16;
        oam[b] = (x & 0xFF) | (y << 8);
        oam[b + 1] = (s as u16 & 0xFF) | 0x0200; // tile# + palette/attr
    }

    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.mode = 1;
    for layer in 0..3usize {
        frame.bg[layer].tilemap_adr = (layer * 0x400) as u16;
        frame.bg[layer].tile_adr = 0x1000;
    }
    frame.screen_enabled = [0x17, 0x00]; // BG1|BG2|BG3|OBJ on main
    frame.obj.tile_adr1 = 0x4000;
    frame.obj.tile_adr2 = 0x5000;

    // Warm up, then time.
    let out = render_modern_frame_full_from_vram(&frame);
    assert_eq!(out.len(), 256 * 224 * 4);
    let iters = 50u32;
    let t0 = std::time::Instant::now();
    for _ in 0..iters {
        let buf = render_modern_frame_full_from_vram(&frame);
        std::hint::black_box(&buf);
    }
    let elapsed = t0.elapsed();
    let ms = elapsed.as_secs_f64() * 1000.0 / f64::from(iters);
    println!(
        "perf render_modern_frame_full_from_vram: {ms:.3} ms/frame ({}) [{} iters]",
        if ms < 16.6 {
            "<16.6ms OK for 60fps"
        } else {
            "OVER 16.6ms budget"
        },
        iters
    );
}

/// Same synthetic fully-populated frame as `perf_render_modern_frame_full_from_vram`
/// (BG1+BG2 4bpp, BG3 2bpp HUD, 128 OAM sprites), but pre-extracted to the
/// `ModernFrame` + cells the modern software compositor entries take directly, so
/// scaled-render perf tests don't pay VRAM-decode cost per iteration.
fn perf_fixture() -> (ModernFrame, Vec<ModernIndexTile>, Vec<ModernIndexTile>) {
    let mut vram = vec![0u16; 0x8000];
    let mut cgram = vec![0u16; 0x100];
    let mut oam = vec![0u16; 0x110];
    for (i, c) in cgram.iter_mut().enumerate() {
        *c = (i as u16).wrapping_mul(0x0421) | 0x0001;
    }
    for (i, w) in vram.iter_mut().enumerate() {
        *w = (i as u16).wrapping_mul(0x9E37) ^ 0x55AA;
    }
    for layer in 0..3usize {
        let base = layer * 0x400;
        for cell in 0..0x400usize {
            vram[base + cell] = ((cell as u16 & 0xFF) | ((cell as u16 & 0x7) << 10)) | 0x0001;
        }
    }
    for s in 0..128usize {
        let b = s * 2;
        let x = ((s * 2) % 248) as u16;
        let y = ((s * 13) % 216) as u16;
        oam[b] = (x & 0xFF) | (y << 8);
        oam[b + 1] = (s as u16 & 0xFF) | 0x0200;
    }

    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.mode = 1;
    for layer in 0..3usize {
        frame.bg[layer].tilemap_adr = (layer * 0x400) as u16;
        frame.bg[layer].tile_adr = 0x1000;
    }
    frame.screen_enabled = [0x17, 0x00];
    frame.obj.tile_adr1 = 0x4000;
    frame.obj.tile_adr2 = 0x5000;

    let (mut modern, bg_cells) = extract_modern_frame_from_vram(&frame);
    let (sprite_cells, sprites) = extract_modern_sprites_from_vram(&frame);
    modern.index_sprites = sprites;
    (modern, bg_cells, sprite_cells)
}

#[test]
fn perf_render_modern_frame_scaled() {
    // Reuse the same frame/cells construction as perf_render_modern_frame_full_from_vram.
    let (frame, bg_cells, sprite_cells) = perf_fixture();
    for scale in [2u32, 4] {
        let iters = 20;
        let start = std::time::Instant::now();
        let mut sink = 0usize;
        for _ in 0..iters {
            let out = crate::modern_software::render_modern_frame_full_scaled(
                &frame,
                &bg_cells,
                &sprite_cells,
                &crate::modern_hd_overrides::HdOverrideCtx::disabled(),
                scale,
            );
            sink = sink.wrapping_add(out.len());
        }
        let ms = start.elapsed().as_secs_f64() * 1000.0 / iters as f64;
        eprintln!("perf render_modern_frame_full_scaled x{scale}: {ms:.3} ms/frame ({sink})");
        assert!(ms < 16.6, "scale {scale} too slow: {ms:.3} ms");
    }
}

#[test]
fn dungeon_from_vram_wraps_scroll_modulo_tilemap_size() {
    // Regression for the BLACK dungeon room: a 64×64 (512px) tilemap with a
    // large scroll (h_scroll=640) must wrap modulo the BG pixel size so tiles
    // reappear on-screen instead of being pushed off (the SNES BG is a torus).
    // Tile at column tx=16, row ty=12 with h_scroll=640 wraps to screen_x=0:
    //   (16*8 - 640).rem_euclid(512) = (-512).rem_euclid(512) = 0.
    // Vertical: (12*8 - 0 - 1).rem_euclid(512) = 95.
    let mut vram = vec![0u16; 0x8000];
    let cgram = vec![0u16; 0x100];
    let oam = vec![0u16; 0x110];
    // within = (ty%32)*32 + (tx%32) = 12*32 + 16 = 400; nonzero entry → emitted.
    vram[400] = 1;
    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.mode = 1;
    frame.bg[0].tilemap_adr = 0;
    frame.bg[0].tile_adr = 0;
    frame.bg[0].tilemap_wider = true;
    frame.bg[0].tilemap_higher = true;
    frame.bg[0].h_scroll = 640;
    frame.bg[0].v_scroll = 0;
    frame.screen_enabled = [0x01, 0x00];

    let (modern, _cells) = extract_modern_dungeon_frame_from_vram(&frame);
    let tiles = &modern.bg_layers[0].index_tiles;
    assert_eq!(tiles.len(), 1, "exactly one nonzero tilemap entry emitted");
    assert_eq!(
        tiles[0].screen_x, 0,
        "h_scroll=640 on a 512px BG must wrap to screen_x=0, not -512"
    );
    assert_eq!(tiles[0].screen_y, 95, "vertical +1 offset, no wrap needed");
}

#[test]
fn decode_snes_tilemap_entry_splits_visual_fields() {
    let fields = decode_snes_tilemap_entry(0xed23);

    assert_eq!(fields.tile_number, 0x0123);
    assert_eq!(fields.palette, 3);
    assert!(fields.priority);
    assert!(fields.hflip);
    assert!(fields.vflip);
}

#[test]
fn extract_modern_frame_copies_frame_level_visual_state() {
    let vram = vec![0u16; 0x8000];
    let cgram = vec![0u16; 0x100];
    let oam = vec![0u16; 0x110];
    let frame = test_gpu_frame(&vram, &cgram, &oam, 9, true);

    let modern = extract_modern_frame(&frame);

    assert_eq!(modern.width, 256);
    assert_eq!(modern.height, 224);
    assert_eq!(modern.brightness, 9);
    assert!(modern.forced_blank);
}

#[test]
fn extract_modern_frame_maps_bg_tilemap_entry_to_atlas_tile() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let atlas = crate::modern_assets::load_modern_overworld_tile_atlas(&root)
        .expect("atlas should load");
    let mut vram = vec![0u16; 0x8000];
    let cgram = vec![0u16; 0x100];
    let oam = vec![0u16; 0x110];
    vram[0] = 2218;
    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.bg[0].tilemap_adr = 0;
    frame.bg[0].tile_adr = 0x2000;
    frame.screen_enabled = [0x01, 0x00];

    let modern = extract_modern_frame_with_atlas(&frame, &atlas);

    assert_eq!(modern.bg_layers[0].tiles.len(), 1);
    assert_eq!(modern.bg_layers[0].tiles[0].atlas_x_px, 1);
    // Real atlas entry is a 32px source cell at atlas_scale 4, so the on-screen
    // footprint downsamples to the true 8x8 tile size.
    assert_eq!(modern.bg_layers[0].tiles[0].atlas_width_px, 32);
    assert_eq!(modern.bg_layers[0].tiles[0].screen_width_px, 8);
    assert_eq!(modern.bg_layers[0].tiles[0].screen_height_px, 8);
    assert_eq!(modern.bg_layers[0].tiles[0].screen_x, 0);
    assert_eq!(modern.bg_layers[0].tiles[0].screen_y, 0);
}

/// Builds a minimal synthetic atlas with a single entry keyed by the given tilemap word.
fn synthetic_atlas(tilemap_entry: u16) -> ModernTileAtlasAsset {
    ModernTileAtlasAsset {
        tile_width_px: 8,
        tile_height_px: 8,
        atlas_scale: 1,
        width_px: 8,
        height_px: 8,
        rgba: vec![0u8; 8 * 8 * 4],
        entries: vec![ModernTileAtlasEntry {
            id: 0,
            atlas_x_px: 0,
            atlas_y_px: 0,
            atlas_width_px: 8,
            atlas_height_px: 8,
            tilemap_entry,
            tilemap_variants: vec![tilemap_entry],
        }],
    }
}

/// The atlas bakes flip into its cell pixels; re-applying the word's flip bits on the
/// emitted ModernTileInstance would double-flip asymmetric tiles.  Expect hflip==false
/// and vflip==false regardless of what the tilemap word's flip bits say.
#[test]
fn atlas_sourced_tile_does_not_re_apply_hflip() {
    let hflip_word: u16 = 0x4001; // bit 14 set = hflip
    let atlas = synthetic_atlas(hflip_word);
    let mut vram = vec![0u16; 0x8000];
    let cgram = vec![0u16; 0x100];
    let oam = vec![0u16; 0x110];
    vram[0] = hflip_word;
    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.bg[0].tilemap_adr = 0;
    frame.screen_enabled = [0x01, 0x00];

    let modern = extract_modern_frame_with_atlas(&frame, &atlas);

    assert_eq!(modern.bg_layers[0].tiles.len(), 1);
    assert!(
        !modern.bg_layers[0].tiles[0].hflip,
        "hflip must be false: atlas bakes flip, re-applying would double-flip"
    );
    assert!(
        !modern.bg_layers[0].tiles[0].vflip,
        "vflip must be false: atlas bakes flip"
    );
}

#[test]
fn atlas_sourced_tile_does_not_re_apply_vflip() {
    let vflip_word: u16 = 0x8001; // bit 15 set = vflip
    let atlas = synthetic_atlas(vflip_word);
    let mut vram = vec![0u16; 0x8000];
    let cgram = vec![0u16; 0x100];
    let oam = vec![0u16; 0x110];
    vram[0] = vflip_word;
    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.bg[0].tilemap_adr = 0;
    frame.screen_enabled = [0x01, 0x00];

    let modern = extract_modern_frame_with_atlas(&frame, &atlas);

    assert_eq!(modern.bg_layers[0].tiles.len(), 1);
    assert!(
        !modern.bg_layers[0].tiles[0].hflip,
        "hflip must be false: atlas bakes flip"
    );
    assert!(
        !modern.bg_layers[0].tiles[0].vflip,
        "vflip must be false: atlas bakes flip, re-applying would double-flip"
    );
}

/// WORD = 0x0C01: palette=3 (bits [12:10] = 3 = 0b011), tile=1 (bit 0 set), no flip.
/// graphics_key = 0x0C01 & 0xC3FF = 0x0001 (palette/priority bits stripped).
#[test]
fn extract_indexed_frame_emits_index_tile_and_populates_cgram_rgba() {
    // palette=3, tile=1 → word=0x0C01; graphics_key=0x0001
    const WORD: u16 = (3u16 << 10) | 1u16; // 0x0C01
    const GRAPHICS_KEY: u16 = WORD & 0xC3FF; // 0x0001

    let cell = ModernIndexTile {
        id: 0,
        indices: [0u8; 64],
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    };
    // Build an atlas that maps GRAPHICS_KEY → cell index 0
    let atlas = ModernIndexAtlas::from_keyed_cells_for_test(vec![cell], &[(GRAPHICS_KEY, 0)]);

    let mut vram = vec![0u16; 0x8000];
    // Set cgram[0]=0x001F (R=31 → [248,0,0,0xff]), cgram[1]=0x7C00 (B=31 → [0,0,248,0xff])
    let mut cgram = vec![0u16; 0x100];
    cgram[0] = 0x001F;
    cgram[1] = 0x7C00;
    let oam = vec![0u16; 0x110];

    vram[0] = WORD; // tilemap entry at row=0, col=0
    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.bg[0].tilemap_adr = 0;
    frame.screen_enabled = [0x01, 0x00]; // only BG0 enabled on main

    let modern = extract_modern_frame_with_index_atlas(&frame, &atlas);

    // One indexed tile on layer 0
    assert_eq!(modern.bg_layers[0].index_tiles.len(), 1);
    let inst = &modern.bg_layers[0].index_tiles[0];
    assert_eq!(inst.cell_id, 0);
    assert_eq!(inst.palette, 3);
    assert_eq!(inst.screen_x, 0);
    assert_eq!(inst.screen_y, 0);
    assert!(!inst.hflip);
    assert!(!inst.vflip);

    // No RGBA atlas tiles emitted
    assert!(modern.bg_layers[0].tiles.is_empty());

    // Layers 1 and 2 are disabled → no tiles
    assert!(modern.bg_layers[1].index_tiles.is_empty());
    assert!(modern.bg_layers[2].index_tiles.is_empty());

    // cgram_rgba populated from frame.cgram
    assert_eq!(modern.cgram_rgba[0], snes_cgram_to_rgba(0x001F)); // [248,0,0,0xff]
    assert_eq!(modern.cgram_rgba[1], snes_cgram_to_rgba(0x7C00)); // [0,0,248,0xff]
                                                                  // Slots beyond the supplied cgram default to black opaque
    assert_eq!(modern.cgram_rgba[255], [0, 0, 0, 0xff]);
}

/// WORD = (3<<10)|0x012 → palette=3, tile=0x12, no flip.
/// graphics_key = WORD & 0xC3FF = 0x0012 (palette bits stripped).
/// packed key  = ((THEME as u32)<<16) | 0x0012.
#[test]
fn extract_dungeon_frame_emits_index_tile_by_theme_and_populates_cgram_rgba() {
    const THEME: u16 = 4;
    const WORD: u16 = (3u16 << 10) | 0x012; // palette=3, tile=0x12 → 0x0C12
    const GKEY: u32 = ((THEME as u32) << 16) | ((WORD & 0xC3FF) as u32);

    let cell = ModernIndexTile {
        id: 42,
        indices: [0u8; 64],
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    };
    let atlas = crate::modern_dungeon_atlas::ModernDungeonIndexAtlas::from_keyed_cells_for_test(
        vec![cell],
        vec![(GKEY, 0)],
    );

    let mut vram = vec![0u16; 0x8000];
    let mut cgram = vec![0u16; 0x100];
    cgram[0] = 0x001F; // R=31 → [248, 0, 0, 255]
    cgram[1] = 0x7C00; // B=31 → [0, 0, 248, 255]
    let oam = vec![0u16; 0x110];

    vram[0] = WORD; // tilemap entry at row=0, col=0
    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.bg[0].tilemap_adr = 0;
    frame.screen_enabled = [0x01, 0x00]; // only BG0 on main

    let modern =
        crate::modern_extract::extract_modern_frame_with_dungeon_atlas(&frame, &atlas, THEME);

    // One indexed tile on layer 0
    assert_eq!(modern.bg_layers[0].index_tiles.len(), 1);
    let inst = &modern.bg_layers[0].index_tiles[0];
    assert_eq!(inst.cell_id, 42);
    assert_eq!(inst.palette, 3);
    assert_eq!(inst.screen_x, 0);
    assert_eq!(inst.screen_y, 0);
    assert!(!inst.hflip);
    assert!(!inst.vflip);

    // No RGBA atlas tiles emitted on any layer
    assert!(modern.bg_layers[0].tiles.is_empty());
    assert!(modern.bg_layers[1].index_tiles.is_empty());
    assert!(modern.bg_layers[2].index_tiles.is_empty());

    // cgram_rgba populated from frame.cgram
    assert_eq!(modern.cgram_rgba[0], snes_cgram_to_rgba(0x001F));
    assert_eq!(modern.cgram_rgba[1], snes_cgram_to_rgba(0x7C00));
    assert_eq!(modern.cgram_rgba[255], [0, 0, 0, 0xff]);

    // Wrong theme → zero tiles (key won't resolve)
    let modern_wrong_theme = crate::modern_extract::extract_modern_frame_with_dungeon_atlas(
        &frame,
        &atlas,
        THEME + 1,
    );
    assert!(
        modern_wrong_theme.bg_layers[0].index_tiles.is_empty(),
        "wrong theme must yield zero tiles"
    );
}

#[test]
fn decode_2bpp_tile_reads_two_bitplanes() {
    // tile#0 at chr_base 0: row0 word = planes 0 (low) + 1 (high). Set both bit7
    // (pixel x=0) → index 3; leave the rest 0.
    let mut vram = vec![0u16; 0x8000];
    vram[0] = 0x8080; // bp0 bit7 + bp1 bit7
    let out = decode_snes_2bpp_tile_indices(&vram, 0, 0);
    assert_eq!(out[0], 3, "pixel (0,0) = 2bpp index 3");
    assert_eq!(out[1], 0, "pixel (1,0) untouched");
    assert_eq!(out[8], 0, "pixel (0,1) untouched");
}

#[test]
fn extract_dungeon_from_vram_decodes_live_chr_and_backdrop() {
    // CHR base 0, tile#1 → tile_base 16. Set pixel (0,0) to 4bpp index 10
    // (planes 1 and 3 → w01 high byte + w23 high byte have bit7).
    let mut vram = vec![0u16; 0x8000];
    vram[16] = 0x8000; // w01: bp1 bit7  (plane 1)
    vram[24] = 0x8000; // w23: bp3 bit7  (plane 3)  => index 0b1010 = 10
    vram[0x1000] = (3u16 << 10) | 1; // tilemap entry: palette 3, tile 1, no flip

    let mut cgram = vec![0u16; 0x100];
    cgram[0] = 0x001F; // backdrop R=31 → [248,0,0,255]
    let oam = vec![0u16; 0x110];

    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.bg[0].tilemap_adr = 0x1000;
    frame.bg[0].tile_adr = 0;
    frame.screen_enabled = [0x01, 0x00]; // BG1 on main only

    let (modern, cells) = crate::modern_extract::extract_modern_dungeon_frame_from_vram(&frame);

    assert_eq!(modern.bg_layers[0].index_tiles.len(), 1);
    let inst = &modern.bg_layers[0].index_tiles[0];
    assert_eq!(inst.palette, 3);
    assert_eq!(inst.screen_x, 0);
    // SNES vertical +1 fetch offset (output line sy shows BG row sy+1), so the
    // tile at tilemap row 0 with v_scroll=0 lands at screen_y = -1.
    assert_eq!(inst.screen_y, -1);
    let cell = &cells[inst.cell_id as usize];
    assert_eq!(cell.indices[0], 10, "live-VRAM decoded index at (0,0)");
    assert_eq!(cell.indices[1], 0, "neighbour pixel transparent");
    // Backdrop comes from CGRAM[0] (the classic main color-math operand).
    assert_eq!(modern.backdrop_color_rgba, snes_cgram_to_rgba(0x001F));
    // BG3 (layer 2) is not enabled here (screen_enabled bit 2 clear) → no tiles.
    assert!(modern.bg_layers[2].index_tiles.is_empty());
}

/// BG3 (layer 2) is the 2bpp HUD layer: it must decode 2bpp (8 words/tile) and
/// bake the classic CGRAM mapping `palette*4 + pal_idx` into the cell, emitting
/// instance palette 0 so the compositor resolves `cgram_rgba[palette*4+idx]`.
#[test]
fn extract_dungeon_from_vram_decodes_bg3_as_2bpp_with_baked_palette() {
    let mut vram = vec![0u16; 0x8000];
    // BG3 CHR at base 0x2000, tile#2 → tile_base 0x2000 + 2*8 = 0x2010.
    // Row 0: bp0 bit7 + bp1 bit7 → pixel (0,0) = 2bpp index 3.
    vram[0x2010] = 0x8080;
    // BG3 tilemap at 0x3000: palette 5, tile 2, no flip.
    vram[0x3000] = (5u16 << 10) | 2;

    let cgram = vec![0u16; 0x100];
    let oam = vec![0u16; 0x110];
    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.bg[2].tilemap_adr = 0x3000;
    frame.bg[2].tile_adr = 0x2000;
    frame.screen_enabled = [0x04, 0x00]; // BG3 (bit 2) on main only

    let (modern, cells) = crate::modern_extract::extract_modern_dungeon_frame_from_vram(&frame);

    assert_eq!(modern.bg_layers[2].index_tiles.len(), 1);
    let inst = &modern.bg_layers[2].index_tiles[0];
    // Palette baked into cell → instance palette is 0.
    assert_eq!(inst.palette, 0);
    assert_eq!(inst.screen_x, 0);
    assert_eq!(inst.screen_y, -1); // +1 vertical fetch offset
    let cell = &cells[inst.cell_id as usize];
    // pixel (0,0): 2bpp index 3, palette 5 → baked cgram idx = 5*4 + 3 = 23.
    assert_eq!(
        cell.indices[0], 23,
        "BG3 baked cgram index = palette*4 + pal_idx"
    );
    assert_eq!(cell.indices[1], 0, "transparent neighbour stays 0");
}

/// The SNES OBJ Y space wraps mod 256: a high-Y sprite's lower tiles reappear
/// at the top of the screen. `obj_tile_screen_y` must reproduce that wrap so
/// `resolve_obj_pixels`-matching placement is preserved (the statue-tops bug).
#[test]
fn obj_tile_screen_y_wraps_high_y_objects_to_top() {
    // Normal on-screen sprite: unchanged.
    assert_eq!(obj_tile_screen_y(10, 0, 0), 10);
    assert_eq!(obj_tile_screen_y(10, 1, 0), 18);
    // Top-straddling sprite (yy==0 -> top_y==-1): unchanged (small negative).
    assert_eq!(obj_tile_screen_y(-1, 0, 0), -1);
    // High-Y wrap (yy==250 -> top_y==249, 16px sprite): tile0 -> -7, tile1 -> 1.
    assert_eq!(obj_tile_screen_y(249, 0, 0), -7);
    assert_eq!(obj_tile_screen_y(249, 1, 0), 1);
    // Boundary: exactly at the bottom edge wraps but stays off-screen (-32).
    assert_eq!(obj_tile_screen_y(224, 0, 0), -32);
    // Last on-screen row is not wrapped.
    assert_eq!(obj_tile_screen_y(223, 0, 0), 223);
    // A 239-line hardware surface cropped to 224 host lines translates
    // every OBJ tile into the returned surface's coordinate space.
    assert_eq!(obj_tile_screen_y(105, 0, 7), 98);
}

/// Craft an OAM with ONE 8×8 sprite and assert `extract_modern_sprites`
/// resolves it to a single instance with the right cell/palette/priority/pos.
/// For an 8×8 sprite, `effective_tile == oam1 & 0xff` (bank 0, single tile).
#[test]
fn extract_modern_sprites_decodes_one_8x8_sprite() {
    const CONTEXT: u64 = 21;
    const TILE: u16 = 5;
    let palette: u16 = 2;
    let priority: u16 = 1;
    let x: u16 = 40;
    let y: u16 = 50;

    let cell = ModernIndexTile {
        id: 99,
        indices: [0u8; 64],
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    };
    let atlas = ModernSpriteIndexAtlas::from_keyed_cells_for_test(
        vec![cell],
        vec![((CONTEXT, TILE), 0)],
    );

    let vram = vec![0u16; 0x8000];
    let cgram = vec![0u16; 0x100];
    let mut oam = vec![0u16; 0x110];
    oam[0] = (y << 8) | x;
    oam[1] = (palette << 9) | (priority << 12) | TILE;
    // hi-word (oam[0x100]) left 0 → size bit 0 (small=8), x-hi 0.

    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.obj.obj_size = 0; // SPRITE_SIZES[0] = [8, 16] → small = 8

    let sprites = extract_modern_sprites(&frame, &atlas, CONTEXT);

    assert_eq!(sprites.len(), 1);
    let s = &sprites[0];
    assert_eq!(s.cell_id, 99);
    assert_eq!(s.palette, 2);
    assert_eq!(s.priority, 1);
    assert_eq!(s.screen_x, 40);
    assert_eq!(s.screen_y, 50);
    assert!(!s.hflip);
    assert!(!s.vflip);

    frame.scanout_top_crop = 7;
    let cropped = extract_modern_sprites(&frame, &atlas, CONTEXT);
    assert_eq!(cropped.len(), 1);
    assert_eq!(cropped[0].screen_y, 43);
    assert_eq!(cropped[0].row_mask, 0xff);

    // Wrong context → no resolution.
    assert!(extract_modern_sprites(&frame, &atlas, CONTEXT + 1).is_empty());
}

/// hflip on an 8×8 sprite resolves the same single tile but propagates the flag.
#[test]
fn extract_modern_sprites_propagates_hflip() {
    const CONTEXT: u64 = 21;
    const TILE: u16 = 5;

    let cell = ModernIndexTile {
        id: 7,
        indices: [0u8; 64],
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    };
    let atlas = ModernSpriteIndexAtlas::from_keyed_cells_for_test(
        vec![cell],
        vec![((CONTEXT, TILE), 0)],
    );

    let vram = vec![0u16; 0x8000];
    let cgram = vec![0u16; 0x100];
    let mut oam = vec![0u16; 0x110];
    oam[0] = (50u16 << 8) | 40u16;
    oam[1] = 0x4000 | TILE; // bit 14 = hflip

    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.obj.obj_size = 0;

    let sprites = extract_modern_sprites(&frame, &atlas, CONTEXT);

    assert_eq!(sprites.len(), 1);
    assert_eq!(sprites[0].cell_id, 7);
    assert!(sprites[0].hflip);
    assert!(!sprites[0].vflip);
}

/// Live-VRAM sprite decode: an 8×8 sprite using tile T from CHR page
/// `tile_adr1 = B` must yield a cell whose pattern equals
/// `decode_snes_4bpp_tile_indices` for the same words, and one instance with
/// the matching cell_id/palette/screen position.
#[test]
fn extract_modern_sprites_from_vram_decodes_live_chr() {
    const B: usize = 0x1000; // CHR page word base (tile_adr1)
    const TILE: u16 = 3;
    let palette: u16 = 4;
    let priority: u16 = 2;
    let x: u16 = 40;
    let y: u16 = 50;

    let mut vram = vec![0u16; 0x8000];
    // Encode a known pattern for tile T at base B:
    //   row 0: bp0 = 0xFF → all 8 pixels index bit0 set (index 1)
    //   row 3: bp0/bp1 = 0xFF/0xFF → all 8 pixels index 3
    let tile_base = B + (TILE as usize) * 16;
    vram[tile_base] = 0x00FF; // y=0: bp0=0xFF, bp1=0x00
    vram[tile_base + 3] = 0xFFFF; // y=3: bp0=0xFF, bp1=0xFF

    let cgram = vec![0u16; 0x100];
    let mut oam = vec![0u16; 0x110];
    oam[0] = (y << 8) | x;
    oam[1] = (palette << 9) | (priority << 12) | TILE; // bank 0, no flip

    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.obj.obj_size = 0; // small = 8×8
    frame.obj.tile_adr1 = B as u16;
    frame.obj.tile_adr2 = 0;

    let (cells, sprites) = extract_modern_sprites_from_vram(&frame);

    assert_eq!(sprites.len(), 1, "one visible 8×8 sprite tile");
    let s = &sprites[0];
    assert_eq!(s.palette, 4);
    assert_eq!(s.priority, 2);
    assert_eq!(s.screen_x, 40);
    assert_eq!(s.screen_y, 50);
    assert!(!s.hflip);
    assert!(!s.vflip);

    // The referenced cell's pattern equals the unflipped decode of the words.
    let expected = decode_snes_4bpp_tile_indices(&vram, B, TILE);
    assert_ne!(expected, [0u8; 64], "pattern must be non-trivial");
    let cell = &cells[s.cell_id as usize];
    assert_eq!(cell.indices, expected);
    // Spot-check the crafted rows.
    assert!(cell.indices[0..8].iter().all(|&i| i == 1));
    assert!(cell.indices[24..32].iter().all(|&i| i == 3));
}

#[test]
fn extract_modern_sprites_uses_obj_generation_without_changing_bg_vram() {
    const B: usize = 0x1000;
    const TILE: u16 = 3;
    let visible_vram = vec![0u16; 0x8000];
    let mut obj_vram = visible_vram.clone();
    obj_vram[B + TILE as usize * 16] = 0x00ff;
    let cgram = vec![0u16; 0x100];
    let mut oam = vec![0u16; 0x110];
    oam[0] = (50u16 << 8) | 40;
    oam[1] = TILE;

    let mut frame = test_gpu_frame(&visible_vram, &cgram, &oam, 15, false);
    frame.obj_vram = Some(&obj_vram);
    frame.obj.tile_adr1 = B as u16;

    let (cells, sprites) = extract_modern_sprites_from_vram(&frame);

    assert_eq!(frame.vram[B + TILE as usize * 16], 0);
    assert_eq!(sprites.len(), 1);
    assert!(cells[sprites[0].cell_id as usize].indices[0..8]
        .iter()
        .all(|index| *index == 1));
}

/// hflip propagates as a flag; the decoded cell stays UNFLIPPED (so a second
/// hflipped sprite using the same tile dedups to the same cell).
#[test]
fn extract_modern_sprites_from_vram_propagates_hflip_keeps_cell_unflipped() {
    const B: usize = 0x2000;
    const TILE: u16 = 7;

    let mut vram = vec![0u16; 0x8000];
    let tile_base = B + (TILE as usize) * 16;
    vram[tile_base] = 0x00FF; // row 0 index 1

    let cgram = vec![0u16; 0x100];
    let mut oam = vec![0u16; 0x110];
    // Sprite 0: no flip. Sprite 1: hflip, same tile.
    oam[0] = (50u16 << 8) | 40u16;
    oam[1] = TILE;
    oam[2] = (60u16 << 8) | 80u16;
    oam[3] = 0x4000 | TILE; // bit 14 = hflip

    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.obj.obj_size = 0;
    frame.obj.tile_adr1 = B as u16;

    let (cells, sprites) = extract_modern_sprites_from_vram(&frame);

    assert_eq!(sprites.len(), 2);
    // Both reference the SAME (unflipped) cell — hflip is a per-instance flag.
    assert_eq!(sprites[0].cell_id, sprites[1].cell_id);
    assert_eq!(cells.len(), 1, "identical tiles dedup to one cell");
    assert!(!sprites[0].hflip);
    assert!(sprites[1].hflip);

    let expected = decode_snes_4bpp_tile_indices(&vram, B, TILE);
    assert_eq!(cells[sprites[1].cell_id as usize].indices, expected);
}

#[test]
fn extract_modern_sprites_from_sources_resolves_link_content_key() {
    use crate::modern_source_atlas::{modern_source_key, ModernSourceAtlas};

    const B: usize = 0x1000;
    const TILE: u16 = 3;
    let mut vram = vec![0u16; 0x8000];
    let tile_base = B + (TILE as usize) * 16;
    vram[tile_base] = 0x00ff;
    vram[tile_base + 3] = 0xffff;
    let h = content_hash32_slot(&vram, B / 16 + TILE as usize);

    let mut source_indices = [0u8; 64];
    source_indices[0] = 7;
    source_indices[63] = 5;
    let source_cell = ModernIndexTile {
        id: 0,
        indices: source_indices,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    };
    let atlas = ModernSourceAtlas::from_keyed_cells_for_test(
        vec![source_cell],
        &[(
            CHR_KIND_LINK_CONTENT,
            (h >> 16) as u16,
            (h & 0xffff) as u16,
            0,
        )],
    );
    let table = |slot: usize| -> (u8, u16, u16) {
        if slot == B / 16 + TILE as usize {
            (CHR_KIND_LINK, 0x12, 0x34)
        } else {
            (0, 0, 0)
        }
    };

    let cgram = vec![0u16; 0x100];
    let mut oam = vec![0u16; 0x110];
    for sprite in 0..128usize {
        oam[sprite * 2] = 0xf000;
    }
    oam[0] = (50u16 << 8) | 40u16;
    oam[1] = (4u16 << 9) | TILE;
    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.obj.obj_size = 0;
    frame.obj.tile_adr1 = B as u16;

    let (cells, sprites) = extract_modern_sprites_from_sources(&frame, &table, &atlas);

    assert_eq!(sprites.len(), 1);
    assert_eq!(cells.len(), 1);
    assert_eq!(cells[0].indices, source_indices);
    assert_eq!(
        cells[0].source_key,
        modern_source_key(CHR_KIND_LINK_CONTENT, (h >> 16) as u16, (h & 0xffff) as u16)
    );
    assert_eq!(sprites[0].cell_id, 0);
    assert_eq!(sprites[0].palette, 4);
}

#[test]
fn four_bpp_frame_cache_matches_direct_decode_and_does_not_cross_frames() {
    const BASE: usize = 0x2000;
    const TILE: u16 = 4;
    let mut vram = vec![0u16; 0x8000];
    let tile_base = BASE + usize::from(TILE) * 16;
    vram[tile_base] = 0x00ff;
    vram[tile_base + 8] = 0xff00;

    let slot = BASE / 16 + usize::from(TILE);
    let mut first_frame = FourBppFrameCache::default();
    assert_eq!(
        first_frame.content_hash(&vram, slot),
        content_hash32_slot(&vram, slot)
    );
    for entry in [TILE, TILE | 0x4000, TILE | 0x8000, TILE | 0xc000] {
        assert_eq!(
            first_frame.decode(&vram, BASE, entry),
            decode_snes_4bpp_tile_indices(&vram, BASE, entry)
        );
    }

    vram[tile_base] ^= 0xffff;
    let mut next_frame = FourBppFrameCache::default();
    assert_eq!(
        next_frame.content_hash(&vram, slot),
        content_hash32_slot(&vram, slot)
    );
    assert_ne!(
        next_frame.content_hash(&vram, slot),
        first_frame.content_hash(&vram, slot),
        "a new frame derives its cache from the new immutable VRAM snapshot"
    );
}

#[test]
fn extract_modern_sprites_from_sources_falls_back_for_missing_link_content() {
    use crate::modern_source_atlas::ModernSourceAtlas;

    const B: usize = 0x2000;
    const TILE: u16 = 7;
    let mut vram = vec![0u16; 0x8000];
    let tile_base = B + (TILE as usize) * 16;
    vram[tile_base] = 0x00ff;
    let atlas = ModernSourceAtlas::from_keyed_cells_for_test(vec![], &[]);
    let table = |slot: usize| -> (u8, u16, u16) {
        if slot == B / 16 + TILE as usize {
            (CHR_KIND_LINK, 0x55, 0x66)
        } else {
            (0, 0, 0)
        }
    };

    let cgram = vec![0u16; 0x100];
    let mut oam = vec![0u16; 0x110];
    for sprite in 0..128usize {
        oam[sprite * 2] = 0xf000;
    }
    oam[0] = (50u16 << 8) | 40u16;
    oam[1] = TILE;
    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.obj.obj_size = 0;
    frame.obj.tile_adr1 = B as u16;

    let (cells, sprites) = extract_modern_sprites_from_sources(&frame, &table, &atlas);

    assert_eq!(sprites.len(), 1);
    assert_eq!(cells.len(), 1);
    assert_eq!(
        cells[0].source_key,
        crate::modern_hd_overrides::NO_SOURCE_KEY,
        "missing regenerated Link content cells remain visible via live fallback"
    );
    assert_eq!(
        cells[0].indices,
        decode_snes_4bpp_tile_indices(&vram, B, TILE)
    );
    let strict = extract_asset_resolved_modern_frame_from_sources(&frame, &table, &atlas);
    assert!(strict.has_unresolved_sources());
    assert_eq!(strict.unresolved_stats.unkeyed_sprite_fallback_draws, 1);
    assert_eq!(strict.missing_source_count(), 1);
    assert_eq!(
        strict.missing_sources[0].surface,
        MissingAssetSurface::Sprite
    );
    assert_eq!(strict.missing_sources[0].cell_id, 0);
    assert_eq!(strict.missing_sources[0].screen_x, 40);
    assert_eq!(
        strict.missing_sources[0].cell_source_key,
        Some(crate::modern_hd_overrides::NO_SOURCE_KEY)
    );
}

#[test]
fn extract_modern_sprites_from_sources_keeps_unprovenanced_reset_tile_visible() {
    use crate::modern_source_atlas::ModernSourceAtlas;

    let mut vram = vec![0u16; 0x8000];
    vram[0] = 0x8000;
    vram[8] = 0x0001;
    let cgram = vec![0u16; 0x100];
    let mut oam = vec![0u16; 0x110];
    oam[0] = 0x5555;
    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.obj.obj_size = 0;
    frame.obj.tile_adr1 = 0;

    let atlas = ModernSourceAtlas::from_keyed_cells_for_test(vec![], &[]);
    let no_sources = |_slot: usize| (0, 0, 0);
    let (cells, sprites) = extract_modern_sprites_from_sources(&frame, &no_sources, &atlas);

    assert!(!sprites.is_empty());
    assert_eq!(cells.len(), 1, "all reset sprites share live tile zero");
    assert_eq!(
        cells[0].source_key,
        crate::modern_hd_overrides::NO_SOURCE_KEY
    );
    assert_eq!(cells[0].indices, decode_snes_4bpp_tile_indices(&vram, 0, 0));
}

#[test]
fn extract_modern_sprites_from_sources_rekeys_unknown_slot_to_canonical_asset() {
    use crate::modern_source_atlas::{modern_source_key, ModernSourceAtlas};

    let mut vram = vec![0u16; 0x8000];
    vram[0] = 0x8000;
    vram[8] = 0x0001;
    let indices = decode_snes_4bpp_tile_indices(&vram, 0, 0);
    let source_cell = ModernIndexTile {
        id: 0,
        indices,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    };
    let atlas =
        ModernSourceAtlas::from_keyed_cells_for_test(vec![source_cell], &[(2, 0x5e, 0x12, 0)]);
    let cgram = vec![0u16; 0x100];
    let mut oam = vec![0u16; 0x110];
    oam[0] = 0x5555;
    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.obj.obj_size = 0;
    frame.obj.tile_adr1 = 0;

    let no_sources = |_slot: usize| (0, 0, 0);
    let (cells, sprites) = extract_modern_sprites_from_sources(&frame, &no_sources, &atlas);

    assert!(!sprites.is_empty());
    assert_eq!(cells.len(), 1);
    assert_eq!(
        cells[0].source_key,
        modern_source_key(2, 0x5e, 0x12),
        "unprovenanced sprite pixels resolve to their canonical PNG source"
    );
}

#[test]
fn extract_modern_frame_from_sources_places_vwf_glyph_runs_in_screen_space() {
    use crate::modern_source_atlas::ModernSourceAtlas;

    let mut vram = vec![0u16; 0x8000];
    vram[0] = 0x3980; // BG3 tile number 0x180 at the VWF text-grid origin.
    let cgram = vec![0u16; 0x100];
    let oam = vec![0u16; 0x110];
    let runs = [GpuBg3VwfGlyphRun {
        glyph_code: 0x41,
        origin_tile_number: 0x180,
        x: 0,
        y: 0,
        width: 8,
        dialogue_offset: Some(0x12),
        dialogue_ir_kind: Some(zelda3_dialogue::DialogueIrKind::Glyph { code: 0x41 }),
    }];
    let dialogue_ir = vec![zelda3_dialogue::DialogueIrOp {
        offset: 0x12,
        raw: vec![0x41],
        command: zelda3_dialogue::TEXT_CMD_IS_LETTER,
        param: 0x41,
        multibyte: false,
        kind: zelda3_dialogue::DialogueIrKind::Glyph { code: 0x41 },
    }];
    let source_dialogue_ir = vec![zelda3_dialogue::DialogueIrOp {
        offset: 0,
        raw: vec![zelda3_dialogue::TEXT_COMMAND_START_US + zelda3_dialogue::TEXT_CMD_NAME],
        command: zelda3_dialogue::TEXT_CMD_NAME,
        param: 0,
        multibyte: false,
        kind: zelda3_dialogue::DialogueIrKind::PlayerName,
    }];
    let dialogue_layout = vec![zelda3_dialogue::DialogueGlyphPlacement {
        op_offset: 0x12,
        glyph_code: 0x41,
        line: 0,
        x: 0,
        y: 0,
        width: 8,
        color: Some(2),
    }];
    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.screen_enabled[0] = 1 << 2;
    frame.bg[2].tilemap_adr = 0;
    frame.bg[2].tile_adr = 0;
    frame.bg3_vwf_glyph_runs = &runs;
    frame.dialogue_message_id = Some(0x12);
    frame.source_dialogue_ir = &source_dialogue_ir;
    frame.dialogue_ir = &dialogue_ir;
    frame.dialogue_layout = &dialogue_layout;
    frame.dialogue_layout_origin_tile_number = Some(0x180);

    let table = |_slot: usize| (0, 0, 0);
    let atlas = ModernSourceAtlas::from_keyed_cells_for_test(vec![], &[]);
    let (modern, _) = extract_modern_frame_from_sources(&frame, &table, &atlas);

    assert_eq!(modern.bg3_vwf_glyph_runs.len(), 1);
    assert_eq!(modern.bg3_vwf_glyph_runs[0].glyph_code, 0x41);
    assert_eq!(modern.bg3_vwf_glyph_runs[0].screen_x, 0);
    // BG extraction applies the SNES BG vertical fetch offset (`-1`).
    assert_eq!(modern.bg3_vwf_glyph_runs[0].screen_y, -1);
    assert_eq!(modern.bg3_vwf_glyph_runs[0].width, 8);
    assert_eq!(modern.bg3_vwf_glyph_runs[0].dialogue_offset, Some(0x12));
    assert_eq!(
        modern.bg3_vwf_glyph_runs[0].dialogue_ir_kind,
        Some(zelda3_dialogue::DialogueIrKind::Glyph { code: 0x41 })
    );
    assert_eq!(modern.dialogue_layout_vwf_glyph_runs.len(), 1);
    assert_eq!(modern.dialogue_layout_vwf_glyph_runs[0].glyph_code, 0x41);
    assert_eq!(modern.dialogue_layout_vwf_glyph_runs[0].screen_x, 0);
    assert_eq!(modern.dialogue_layout_vwf_glyph_runs[0].screen_y, -1);
    assert_eq!(
        modern.dialogue_layout_vwf_glyph_runs[0].dialogue_ir_kind,
        Some(zelda3_dialogue::DialogueIrKind::Glyph { code: 0x41 })
    );
    assert_eq!(
        modern.dialogue_layout_vwf_glyph_runs[0].dialogue_color,
        Some(2)
    );
    assert_eq!(modern.dialogue_message_id, Some(0x12));
    assert_eq!(modern.source_dialogue_ir, source_dialogue_ir);
    assert_eq!(modern.dialogue_ir, dialogue_ir);
    assert_eq!(modern.dialogue_layout, dialogue_layout);
}

#[test]
fn semantic_vwf_layout_uses_source_glyph_when_live_glyph_label_differs() {
    use crate::modern_source_atlas::ModernSourceAtlas;

    let mut vram = vec![0u16; 0x8000];
    vram[0] = 0x3980;
    let cgram = vec![0u16; 0x100];
    let oam = vec![0u16; 0x110];
    let runs = [GpuBg3VwfGlyphRun {
        glyph_code: 0x40,
        origin_tile_number: 0x180,
        x: 0,
        y: 0,
        width: 8,
        dialogue_offset: Some(0),
        dialogue_ir_kind: Some(zelda3_dialogue::DialogueIrKind::Glyph { code: 0x40 }),
    }];
    let dialogue_ir = vec![zelda3_dialogue::DialogueIrOp {
        offset: 0,
        raw: vec![0x41],
        command: zelda3_dialogue::TEXT_CMD_IS_LETTER,
        param: 0x41,
        multibyte: false,
        kind: zelda3_dialogue::DialogueIrKind::Glyph { code: 0x41 },
    }];
    let dialogue_layout = vec![zelda3_dialogue::DialogueGlyphPlacement {
        op_offset: 0,
        glyph_code: 0x41,
        line: 0,
        x: 0,
        y: 0,
        width: 8,
        color: Some(3),
    }];
    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.screen_enabled[0] = 1 << 2;
    frame.bg[2].tilemap_adr = 0;
    frame.bg[2].tile_adr = 0;
    frame.bg3_vwf_glyph_runs = &runs;
    frame.dialogue_ir = &dialogue_ir;
    frame.dialogue_layout = &dialogue_layout;
    frame.dialogue_layout_origin_tile_number = Some(0x180);

    let table = |_slot: usize| (0, 0, 0);
    let atlas = ModernSourceAtlas::from_keyed_cells_for_test(vec![], &[]);
    let (modern, _) = extract_modern_frame_from_sources(&frame, &table, &atlas);

    assert_eq!(modern.bg3_vwf_glyph_runs[0].source_glyph_code(), 0x40);
    assert_eq!(modern.dialogue_layout_vwf_glyph_runs.len(), 1);
    assert_eq!(
        modern.dialogue_layout_vwf_glyph_runs[0].source_glyph_code(),
        0x41
    );
    assert_eq!(
        modern.dialogue_layout_vwf_glyph_runs[0].dialogue_color,
        Some(3)
    );
}

#[test]
fn semantic_vwf_layout_mismatch_does_not_fall_back_to_live_glyph_runs() {
    use crate::modern_source_atlas::ModernSourceAtlas;

    let mut vram = vec![0u16; 0x8000];
    vram[0] = 0x3980;
    let cgram = vec![0u16; 0x100];
    let oam = vec![0u16; 0x110];
    let runs = [GpuBg3VwfGlyphRun {
        glyph_code: 0x40,
        origin_tile_number: 0x180,
        x: 0,
        y: 0,
        width: 8,
        dialogue_offset: Some(0),
        dialogue_ir_kind: Some(zelda3_dialogue::DialogueIrKind::Glyph { code: 0x40 }),
    }];
    let dialogue_ir = vec![zelda3_dialogue::DialogueIrOp {
        offset: 0,
        raw: vec![0x41],
        command: zelda3_dialogue::TEXT_CMD_IS_LETTER,
        param: 0x41,
        multibyte: false,
        kind: zelda3_dialogue::DialogueIrKind::Glyph { code: 0x41 },
    }];
    let dialogue_layout = vec![zelda3_dialogue::DialogueGlyphPlacement {
        op_offset: 0,
        glyph_code: 0x41,
        line: 0,
        x: 0,
        y: 8,
        width: 8,
        color: None,
    }];
    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.screen_enabled[0] = 1 << 2;
    frame.bg[2].tilemap_adr = 0;
    frame.bg[2].tile_adr = 0;
    frame.bg3_vwf_glyph_runs = &runs;
    frame.dialogue_ir = &dialogue_ir;
    frame.dialogue_layout = &dialogue_layout;
    frame.dialogue_layout_origin_tile_number = Some(0x180);

    let table = |_slot: usize| (0, 0, 0);
    let atlas = ModernSourceAtlas::from_keyed_cells_for_test(vec![], &[]);
    let (modern, _) = extract_modern_frame_from_sources(&frame, &table, &atlas);

    assert!(modern.dialogue_layout_vwf_glyph_runs.is_empty());
    assert!(modern.vwf_glyph_runs_for_draw().is_empty());
}

#[test]
fn semantic_vwf_layout_waits_for_live_glyph_publication() {
    use crate::modern_source_atlas::ModernSourceAtlas;

    let mut vram = vec![0u16; 0x8000];
    vram[0] = 0x3980;
    let cgram = vec![0u16; 0x100];
    let oam = vec![0u16; 0x110];
    let dialogue_layout = vec![zelda3_dialogue::DialogueGlyphPlacement {
        op_offset: 0,
        glyph_code: 0x41,
        line: 0,
        x: 0,
        y: 0,
        width: 8,
        color: None,
    }];
    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.screen_enabled[0] = 1 << 2;
    frame.bg[2].tilemap_adr = 0;
    frame.bg[2].tile_adr = 0;
    frame.dialogue_layout = &dialogue_layout;
    frame.dialogue_layout_origin_tile_number = Some(0x180);

    let table = |_slot: usize| (0, 0, 0);
    let atlas = ModernSourceAtlas::from_keyed_cells_for_test(vec![], &[]);
    let (modern, _) = extract_modern_frame_from_sources(&frame, &table, &atlas);

    assert!(modern.dialogue_layout_vwf_glyph_runs.is_empty());
    assert!(modern.vwf_glyph_runs_for_draw().is_empty());
}

#[test]
fn semantic_vwf_culling_preserves_overlapping_dynamic_dialogue_border_tiles() {
    use crate::gpu_frame::GpuBg3VwfGlyphRun;
    use crate::modern_source_atlas::{modern_source_key, ModernSourceAtlas};

    let mut baked = [0u8; 64];
    baked[0] = 14;
    let content_hash = index_pattern_hash32(&baked);
    let source_pack = (content_hash >> 16) as u16;
    let source_tile = (content_hash & 0xffff) as u16;
    let source_cell = ModernIndexTile {
        id: 0,
        indices: baked,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    };
    let atlas = ModernSourceAtlas::from_keyed_cells_for_test(
        vec![source_cell],
        &[(CHR_KIND_BG3_CONTENT, source_pack, source_tile, 0)],
    );
    let table = |_slot: usize| -> (u8, u16, u16) { (0, 0, 0) };

    let mut vram = vec![0u16; 0x8000];
    let cgram = vec![0u16; 0x100];
    let oam = vec![0u16; 0x110];
    vram[0] = 0x180 | (3 << 10);
    // This adjacent message-border tile overlaps the semantic glyph's
    // 16x16 draw footprint, but is not part of the ROM's 0x180..0x1fd
    // VWF tile allocation and must remain in the BG3 draw list.
    vram[1] = 0x0c8 | (3 << 10);
    vram[0x1000 + 0x180 * 8] = 0x8000;
    vram[0x1000 + 0x0c8 * 8] = 0x8000;
    let runs = [GpuBg3VwfGlyphRun {
        glyph_code: 0x41,
        origin_tile_number: 0x180,
        x: 0,
        y: 0,
        width: 8,
        dialogue_offset: None,
        dialogue_ir_kind: None,
    }];
    let dialogue_ir = vec![zelda3_dialogue::DialogueIrOp {
        offset: 0,
        raw: vec![0x41],
        command: zelda3_dialogue::TEXT_CMD_IS_LETTER,
        param: 0x41,
        multibyte: false,
        kind: zelda3_dialogue::DialogueIrKind::Glyph { code: 0x41 },
    }];
    let dialogue_layout = vec![zelda3_dialogue::DialogueGlyphPlacement {
        op_offset: 0,
        glyph_code: 0x41,
        line: 0,
        x: 0,
        y: 0,
        width: 8,
        color: None,
    }];
    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.mode = 1;
    frame.bg[2].tilemap_adr = 0;
    frame.bg[2].tile_adr = 0x1000;
    frame.screen_enabled = [0x04, 0x00];
    frame.bg3_vwf_glyph_runs = &runs;
    frame.dialogue_ir = &dialogue_ir;
    frame.dialogue_layout = &dialogue_layout;
    frame.dialogue_layout_origin_tile_number = Some(0x180);

    let (modern, cells, missing_sources) =
        extract_modern_frame_from_sources_with_missing_sources(&frame, &table, &atlas);

    assert_eq!(cells.len(), 1, "dynamic BG3 content cell was decoded");
    assert_eq!(
        cells[0].source_key,
        modern_source_key(CHR_KIND_BG3_CONTENT, source_pack, source_tile)
    );
    assert_eq!(modern.bg_layers[2].index_tiles.len(), 1);
    assert_eq!(modern.bg_layers[2].index_tiles[0].screen_x, 8);
    assert_eq!(modern.bg_layers[2].index_tiles[0].screen_y, -1);
    assert!(missing_sources.is_empty());
    assert_eq!(modern.bg3_vwf_glyph_runs.len(), 1);
    assert_eq!(modern.bg3_vwf_glyph_runs[0].glyph_code, 0x41);
    assert_eq!(modern.dialogue_layout_vwf_glyph_runs.len(), 1);
}

#[test]
fn extract_from_sources_does_not_cull_dynamic_bg3_tiles_without_semantic_vwf_layout() {
    use crate::gpu_frame::GpuBg3VwfGlyphRun;
    use crate::modern_source_atlas::{modern_source_key, ModernSourceAtlas};

    let mut baked = [0u8; 64];
    baked[0] = 14;
    let content_hash = index_pattern_hash32(&baked);
    let source_pack = (content_hash >> 16) as u16;
    let source_tile = (content_hash & 0xffff) as u16;
    let source_cell = ModernIndexTile {
        id: 0,
        indices: baked,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    };
    let atlas = ModernSourceAtlas::from_keyed_cells_for_test(
        vec![source_cell],
        &[(CHR_KIND_BG3_CONTENT, source_pack, source_tile, 0)],
    );
    let table = |_slot: usize| -> (u8, u16, u16) { (0, 0, 0) };

    let mut vram = vec![0u16; 0x8000];
    let cgram = vec![0u16; 0x100];
    let oam = vec![0u16; 0x110];
    vram[0] = 7 | (3 << 10);
    vram[0x1038] = 0x8000;
    let runs = [GpuBg3VwfGlyphRun {
        glyph_code: 0x41,
        origin_tile_number: 7,
        x: 0,
        y: 0,
        width: 8,
        dialogue_offset: None,
        dialogue_ir_kind: None,
    }];
    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.mode = 1;
    frame.bg[2].tilemap_adr = 0;
    frame.bg[2].tile_adr = 0x1000;
    frame.screen_enabled = [0x04, 0x00];
    frame.bg3_vwf_glyph_runs = &runs;

    let (modern, cells, missing_sources) =
        extract_modern_frame_from_sources_with_missing_sources(&frame, &table, &atlas);

    assert_eq!(cells.len(), 1, "dynamic BG3 content cell was decoded");
    assert_eq!(
        cells[0].source_key,
        modern_source_key(CHR_KIND_BG3_CONTENT, source_pack, source_tile)
    );
    assert!(
        !modern.bg_layers[2].index_tiles.is_empty(),
        "live VWF runs alone must not cull dynamic BG3 text tiles"
    );
    assert!(modern.vwf_glyph_runs_for_draw().is_empty());
    assert!(missing_sources.is_empty());
}

#[test]
fn semantic_vwf_layout_requires_explicit_origin_tile() {
    use crate::gpu_frame::GpuBg3VwfGlyphRun;
    use crate::modern_source_atlas::{modern_source_key, ModernSourceAtlas};

    let mut baked = [0u8; 64];
    baked[0] = 14;
    let content_hash = index_pattern_hash32(&baked);
    let source_pack = (content_hash >> 16) as u16;
    let source_tile = (content_hash & 0xffff) as u16;
    let source_cell = ModernIndexTile {
        id: 0,
        indices: baked,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    };
    let atlas = ModernSourceAtlas::from_keyed_cells_for_test(
        vec![source_cell],
        &[(CHR_KIND_BG3_CONTENT, source_pack, source_tile, 0)],
    );
    let table = |_slot: usize| -> (u8, u16, u16) { (0, 0, 0) };

    let mut vram = vec![0u16; 0x8000];
    let cgram = vec![0u16; 0x100];
    let oam = vec![0u16; 0x110];
    vram[0] = 7 | (3 << 10);
    vram[0x1038] = 0x8000;
    let runs = [GpuBg3VwfGlyphRun {
        glyph_code: 0x41,
        origin_tile_number: 7,
        x: 0,
        y: 0,
        width: 8,
        dialogue_offset: Some(0),
        dialogue_ir_kind: Some(zelda3_dialogue::DialogueIrKind::Glyph { code: 0x41 }),
    }];
    let dialogue_ir = vec![zelda3_dialogue::DialogueIrOp {
        offset: 0,
        raw: vec![0x41],
        command: zelda3_dialogue::TEXT_CMD_IS_LETTER,
        param: 0x41,
        multibyte: false,
        kind: zelda3_dialogue::DialogueIrKind::Glyph { code: 0x41 },
    }];
    let dialogue_layout = vec![zelda3_dialogue::DialogueGlyphPlacement {
        op_offset: 0,
        glyph_code: 0x41,
        line: 0,
        x: 0,
        y: 0,
        width: 8,
        color: None,
    }];
    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.mode = 1;
    frame.bg[2].tilemap_adr = 0;
    frame.bg[2].tile_adr = 0x1000;
    frame.screen_enabled = [0x04, 0x00];
    frame.bg3_vwf_glyph_runs = &runs;
    frame.dialogue_ir = &dialogue_ir;
    frame.dialogue_layout = &dialogue_layout;

    let (modern, cells, missing_sources) =
        extract_modern_frame_from_sources_with_missing_sources(&frame, &table, &atlas);

    assert_eq!(cells.len(), 1);
    assert_eq!(
        cells[0].source_key,
        modern_source_key(CHR_KIND_BG3_CONTENT, source_pack, source_tile)
    );
    assert!(
        !modern.bg_layers[2].index_tiles.is_empty(),
        "semantic layout without an explicit origin must not borrow live VWF placement"
    );
    assert!(modern.vwf_glyph_runs_for_draw().is_empty());
    assert!(missing_sources.is_empty());
}

#[test]
fn extract_modern_frame_from_sources_places_vwf_glyph_runs_from_tilemap_offset() {
    use crate::modern_source_atlas::ModernSourceAtlas;

    let vram = vec![0u16; 0x8000];
    let cgram = vec![0u16; 0x100];
    let oam = vec![0u16; 0x110];
    let runs = [GpuBg3VwfGlyphRun {
        glyph_code: 0x18,
        origin_tile_number: 0x180,
        x: 7,
        y: 0,
        width: 7,
        dialogue_offset: None,
        dialogue_ir_kind: None,
    }];
    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.screen_enabled[0] = 1 << 2;
    frame.bg[2].h_scroll = 0;
    frame.bg[2].v_scroll = 0;
    frame.bg3_vwf_glyph_runs = &runs;

    let table = |_slot: usize| (0, 0, 0);
    let atlas = ModernSourceAtlas::from_keyed_cells_for_test(vec![], &[]);
    let (modern, _) = extract_modern_frame_from_sources(&frame, &table, &atlas);

    assert_eq!(modern.bg3_vwf_glyph_runs.len(), 1);
    assert_eq!(modern.bg3_vwf_glyph_runs[0].glyph_code, 0x18);
    assert_eq!(modern.bg3_vwf_glyph_runs[0].screen_x, 7);
    assert_eq!(modern.bg3_vwf_glyph_runs[0].screen_y, 95);
    assert_eq!(modern.bg3_vwf_glyph_runs[0].width, 7);
}

#[test]
fn obj_per_scanline_sprite_limit_drops_33rd_sprite() {
    // The SNES OBJ evaluator draws at most 32 sprites per scanline (range over);
    // `compute_obj_drawn_tiles` must reproduce that so the instance compositor
    // drops the same sprites the classic renderer does (frame 198300 regression).
    let vram = vec![0u16; 0x8000];
    let cgram = vec![0u16; 0x100];
    let mut oam = vec![0u16; 0x110];
    // 33 8×8 sprites, all overlapping scanline y=10 at distinct x.
    for s in 0..33usize {
        oam[s * 2] = (10u16 << 8) | (s as u16); // y=10, x=s
        oam[s * 2 + 1] = 0; // tile 0, palette 0, no flip
    }
    let frame = test_gpu_frame(&vram, &cgram, &oam, 15, false); // obj_size 0 → 8×8
    let drawn = compute_obj_drawn_tiles(&frame);
    // Line 11 (out_y=10) is where all 33 sprites are visible; only 32 survive.
    assert_eq!(
        drawn[10].len(),
        32,
        "per-scanline sprite limit should keep 32"
    );
    assert!(
        drawn[10].iter().all(|&(sn, _)| sn < 32),
        "the 33rd sprite (num 32) must be dropped"
    );
    // A scanline none of the sprites cover stays empty.
    assert!(drawn[50].is_empty());
}

#[test]
fn obj_time_over_counts_visible_tiles_like_snes9x() {
    // Route frame 1155743, scanline 108: seventeen 16x16 sprites fully on
    // screen (34 tiles) plus one at x=248 whose second tile would start
    // exactly at X=256. Snes9x counts that sprite as ONE visible tile
    // (`(256 - HPos + 7) >> 3`), so the line is over budget by one and the
    // first sprite keeps its first tile; counting the X=256 tile dropped
    // the whole first sprite instead.
    let vram = vec![0u16; 0x8000];
    let cgram = vec![0u16; 0x100];
    let mut oam = vec![0u16; 0x110];
    let mut place = |s: usize, x: u16| {
        oam[s * 2] = (10u16 << 8) | (x & 0xff);
        oam[s * 2 + 1] = 0;
        let idx = s * 2;
        let mut hi = oam[0x100 + idx / 16];
        hi |= 2 << (idx % 16); // large size (16x16 for obj_size 0)
        if x >= 256 {
            hi |= 1 << (idx % 16);
        }
        oam[0x100 + idx / 16] = hi;
    };
    for s in 0..17usize {
        place(s, (s as u16) * 12);
    }
    place(17, 248);
    for s in 18..128usize {
        oam[s * 2] = 0xf0u16 << 8; // off screen
    }
    let frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    let drawn = compute_obj_drawn_tiles(&frame);
    let line = &drawn[10];
    let tiles_of = |sn: u8| line.iter().filter(|&&(s, _)| s == sn).count();
    assert_eq!(
        tiles_of(0),
        1,
        "the boundary sprite keeps only its first tile"
    );
    assert_eq!(
        line.iter().find(|&&(s, _)| s == 0).map(|&(_, x)| x),
        Some(0)
    );
    for s in 1..17u8 {
        assert_eq!(tiles_of(s), 2, "sprite {s} draws both tiles");
    }
    assert_eq!(
        tiles_of(17),
        1,
        "the right-edge sprite draws its on-screen tile"
    );
    assert_eq!(line.len(), 34);

    // An OAM x=256 sprite (HPos -256) counts as HPos 0 for the budget but
    // draws nothing: with 17 full sprites it pushes the line two over, so
    // the first sprite is skipped whole and the x=256 sprite emits no tile.
    let mut oam2 = oam.clone();
    {
        let s = 17usize;
        let idx = s * 2;
        oam2[s * 2] = 10u16 << 8;
        oam2[0x100 + idx / 16] |= 1 << (idx % 16);
    }
    let frame2 = test_gpu_frame(&vram, &cgram, &oam2, 15, false);
    let drawn2 = compute_obj_drawn_tiles(&frame2);
    let line2 = &drawn2[10];
    assert!(
        line2.iter().all(|&(s, _)| s != 0),
        "first sprite skipped whole"
    );
    assert!(
        line2.iter().all(|&(s, _)| s != 17),
        "x=256 sprite draws nothing"
    );
    assert_eq!(line2.len(), 32);
}

#[test]
fn obj_row_mask_reflects_per_scanline_budget() {
    // A single sprite on an uncrowded line is fully visible (row_mask covers its
    // 8 rows within the screen).
    let vram = vec![0u16; 0x8000];
    let cgram = vec![0u16; 0x100];
    let mut oam = vec![0u16; 0x110];
    oam[0] = (10u16 << 8) | 20u16; // one sprite at y=10, x=20
    let frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    let drawn = compute_obj_drawn_tiles(&frame);
    let mask = obj_row_mask(&drawn, 0, 20, 10);
    assert_eq!(mask, 0xff, "an uncontended 8×8 sprite draws all 8 rows");
}

#[test]
fn mode7_bg_samples_affine_field_through_tilemap_and_palette() {
    // Identity Mode-7 transform: screen (0,0) samples texture (0,1) (the SNES
    // scanline+1 vertical offset). Prove the affine sample follows the tilemap
    // indirection (entry -> tile -> CHR texel) and resolves via CGRAM.
    let mut vram = vec![0u16; 0x8000];
    vram[0] = 0x0002; // tilemap entry (0,0): low byte = tile number 2
    vram[2 * 64 + 8] = 5u16 << 8; // tile 2, texel row1 col0: high byte = index 5
    let mut cgram = vec![0u16; 0x100];
    cgram[5] = 0x7C1F; // BGR555: R=31, G=0, B=31 (magenta)
    let oam = vec![0u16; 0x110];
    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.mode = 7;
    frame.screen_enabled = [0x01, 0]; // BG1 on main
    for sl in frame.scanlines.iter_mut() {
        sl.mode7_matrix = [256, 0, 0, 256, 0, 0, 0, 0]; // identity (8.8 fixed)
        sl.screen_enabled_main = 0x01; // per-scanline BG1 enable (TM)
    }
    let rgba = crate::modern_software::render_modern_mode7_frame(&frame);
    // Pixel (0,0) resolves to CGRAM[5] (magenta), NOT the black backdrop.
    assert_eq!(rgba[1], 0, "green channel of magenta");
    assert!(
        rgba[0] > 200 && rgba[2] > 200,
        "mode7 pixel (0,0) should be CGRAM[5] magenta via tile-2 affine sample, got {:?}",
        &rgba[0..4]
    );
    assert_eq!(rgba[3], 0xff);
}
