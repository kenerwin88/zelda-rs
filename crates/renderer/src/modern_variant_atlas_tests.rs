use super::*;
use std::fs::File;
use std::io::BufWriter;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static TEMP_ROOT_COUNTER: AtomicU64 = AtomicU64::new(0);

fn unique_temp_root() -> std::path::PathBuf {
    let suffix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock before unix epoch")
        .as_nanos();
    let pid = std::process::id();
    let counter = TEMP_ROOT_COUNTER.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "zelda3-variant-atlas-test-{pid}-{suffix}-{counter}"
    ))
}

fn write_rgba_png(path: &Path, width: u32, height: u32, rgba: &[u8]) {
    let file = File::create(path).expect("create png");
    let writer = BufWriter::new(file);
    let mut encoder = png::Encoder::new(writer, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().expect("write png header");
    writer.write_image_data(rgba).expect("write png data");
}

fn solid_rgba(width: u32, height: u32, rgba: [u8; 4]) -> Vec<u8> {
    let mut pixels = Vec::with_capacity((width * height * 4) as usize);
    for _ in 0..(width * height) {
        pixels.extend_from_slice(&rgba);
    }
    pixels
}

fn bg_test_key_with_palette_row(palette_row: u8) -> VariantAtlasKey {
    VariantAtlasKey {
        source_kind: "bg".to_string(),
        asset: "kBgGfx".to_string(),
        pack: 0,
        tile: 0,
        bpp: 3,
        palette: "palette_dung_bg_main".to_string(),
        palette_row,
    }
}

fn bg_test_entry_with_palette_row(palette_row: u8) -> VariantAtlasEntry {
    VariantAtlasEntry {
        id: "bg:kBgGfx:pack0:tile0:3bpp".to_string(),
        key: bg_test_key_with_palette_row(palette_row),
        rect: [0, 0, 8, 8],
        sha1: "test".to_string(),
        duplicate_of: None,
        dynamic_policy: "stable".to_string(),
        runtime_material: Some("palette_lut".to_string()),
        runtime_colors_per_row: None,
        source_hflip: false,
        source_vflip: false,
    }
}

fn dialogue_vwf_test_entry(code: u16, quadrant: u16, palette: &str) -> VariantAtlasEntry {
    VariantAtlasEntry {
        id: format!("dialogue_vwf:kDialogueVwfGlyphs:pack{code}:tile{quadrant}:2bpp"),
        key: dialogue_vwf_variant_key(code, quadrant, palette),
        rect: if palette == DIALOGUE_TEXT_MAIN_PALETTE {
            [0, 0, 8, 8]
        } else {
            [8, 0, 8, 8]
        },
        sha1: palette.to_string(),
        duplicate_of: None,
        dynamic_policy: "stable".to_string(),
        runtime_material: None,
        runtime_colors_per_row: None,
        source_hflip: false,
        source_vflip: false,
    }
}

#[test]
fn bg3_source_key_maps_to_32_color_variant_key() {
    let key = variant_key_for_source_key(
        crate::modern_source_atlas::modern_source_key(4, 0x0407, 0),
        "palette_overworld_bg_main",
        0,
    )
    .expect("BG3 source key should resolve");

    assert_eq!(key.source_kind, "bg3");
    assert_eq!(key.asset, "kBg3Gfx");
    assert_eq!(key.pack, 0x0407);
    assert_eq!(key.tile, 0);
    assert_eq!(key.bpp, 5);
    assert_eq!(key.palette, "palette_overworld_bg_main");
    assert_eq!(key.palette_row, 0);

    let content_key = variant_key_for_source_key(
        crate::modern_source_atlas::modern_source_key(7, 0x1234, 0x5678),
        "palette_overworld_bg_main",
        0,
    )
    .expect("BG3 content source key should resolve");
    assert_eq!(content_key.source_kind, "bg3_dynamic");
    assert_eq!(content_key.asset, "kBg3TextGfx");
    assert_eq!(content_key.pack, 0x1234);
    assert_eq!(content_key.tile, 0x5678);
    assert_eq!(content_key.bpp, 5);
}

#[test]
fn dialogue_source_keys_map_to_fixed_text_palette_variant_keys() {
    let glyph_key = variant_key_for_source_key(
        crate::modern_source_atlas::modern_source_key(9, 103, 128),
        "palette_overworld_bg_main",
        3,
    )
    .expect("dialogue glyph source key should resolve");
    assert_eq!(glyph_key.source_kind, "dialogue_glyph");
    assert_eq!(glyph_key.asset, "kDialogueGlyphTiles");
    assert_eq!(glyph_key.pack, 103);
    assert_eq!(glyph_key.tile, 128);
    assert_eq!(glyph_key.bpp, 2);
    assert_eq!(glyph_key.palette, "palette_bg3_text_main");
    assert_eq!(glyph_key.palette_row, 0);

    let vwf_key = variant_key_for_source_key(
        crate::modern_source_atlas::modern_source_key(10, 0x41, 2),
        "palette_dung_bg_main",
        7,
    )
    .expect("dialogue VWF source key should resolve");
    assert_eq!(vwf_key.source_kind, "dialogue_vwf");
    assert_eq!(vwf_key.asset, "kDialogueVwfGlyphs");
    assert_eq!(vwf_key.pack, 0x41);
    assert_eq!(vwf_key.tile, 2);
    assert_eq!(vwf_key.bpp, 2);
    assert_eq!(vwf_key.palette, "palette_bg3_text_main");
    assert_eq!(vwf_key.palette_row, 0);
}

#[test]
fn dialogue_vwf_entry_prefers_semantic_color_palette_when_available() {
    let color_palette = dialogue_text_color_palette_name(7);
    let atlas = ModernVariantAtlas {
        width: 16,
        height: 8,
        rgba: vec![0; 16 * 8 * 4],
        entries: vec![
            dialogue_vwf_test_entry(0x41, 0, DIALOGUE_TEXT_MAIN_PALETTE),
            dialogue_vwf_test_entry(0x41, 0, &color_palette),
        ],
        effects: Vec::new(),
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };

    let entry = dialogue_vwf_variant_entry(&atlas, 0x41, 0, Some(7))
        .expect("colored VWF entry should resolve");

    assert_eq!(entry.key.palette, "palette_bg3_text_color_07");
    assert_eq!(entry.rect, [8, 0, 8, 8]);
}

#[test]
fn dialogue_vwf_entry_falls_back_to_main_palette_when_color_variant_is_missing() {
    let atlas = ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: vec![0; 8 * 8 * 4],
        entries: vec![dialogue_vwf_test_entry(0x41, 0, DIALOGUE_TEXT_MAIN_PALETTE)],
        effects: Vec::new(),
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };

    let entry = dialogue_vwf_variant_entry(&atlas, 0x41, 0, Some(7))
        .expect("main VWF entry should resolve as fallback");

    assert_eq!(entry.key.palette, DIALOGUE_TEXT_MAIN_PALETTE);
    assert_eq!(entry.rect, [0, 0, 8, 8]);
}

#[test]
fn link_content_source_key_maps_to_link_variant_key() {
    let key = variant_key_for_source_key(
        crate::modern_source_atlas::modern_source_key(8, 0x1234, 0x5678),
        "palette_main_spr",
        4,
    )
    .expect("Link content source key should resolve");

    assert_eq!(key.source_kind, "link");
    assert_eq!(key.asset, "kLinkGfx");
    assert_eq!(key.pack, 0x1234);
    assert_eq!(key.tile, 0x5678);
    assert_eq!(key.bpp, 3);
    assert_eq!(key.palette, "palette_main_spr");
    assert_eq!(key.palette_row, 4);
}

fn bg_test_effect_with_palette_row(palette_row: u8) -> TileEffect {
    TileEffect {
        id: format!("palette_dung_bg_main:8color:row{palette_row}"),
        palette: "palette_dung_bg_main".to_string(),
        palette_row,
        colors_per_row: 8,
        index_to_rgba: vec![[0, 0, 0, 255]; 8],
        dynamic_policy: "stable".to_string(),
    }
}

fn bg_runtime_effect_with_palette_row(palette_row: u8) -> TileEffect {
    TileEffect {
        id: format!("palette_dung_bg_main:16color:row{palette_row}"),
        palette: "palette_dung_bg_main".to_string(),
        palette_row,
        colors_per_row: 16,
        index_to_rgba: vec![[0, 0, 0, 255]; 16],
        dynamic_policy: "stable".to_string(),
    }
}

fn bg_test_atlas(entry_row: u8, effects: Vec<TileEffect>) -> ModernVariantAtlas {
    ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: solid_rgba(8, 8, [1, 2, 3, 255]),
        entries: vec![bg_test_entry_with_palette_row(entry_row)],
        effects,
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    }
}

#[test]
fn modern_variant_atlas_loads_rgba_png_and_manifest_entries() {
    let root = unique_temp_root();
    let atlas_dir = root.join("atlas");
    std::fs::create_dir_all(&atlas_dir).expect("create atlas dir");
    let rgba = vec![1, 2, 3, 255, 4, 5, 6, 255, 7, 8, 9, 255, 10, 11, 12, 255];
    write_rgba_png(&atlas_dir.join("tile_variants.png"), 2, 2, &rgba);
    std::fs::write(
        atlas_dir.join("tile_variants.json"),
        r#"{
          "format": "zelda3_rgba_variant_atlas_v1",
          "tile_width": 8,
          "tile_height": 8,
          "width": 2,
          "height": 2,
          "entry_count": 1,
          "entries": [{
            "id": "sprite:kSprGfx:pack12:tile37:3bpp:palette_main_spr:row3",
            "source_kind": "sprite",
            "asset": "kSprGfx",
            "pack": 12,
            "tile": 37,
            "bpp": 3,
            "palette": "palette_main_spr",
            "palette_row": 3,
            "rect": [0, 0, 8, 8],
            "sha1": "abc",
            "duplicate_of": null,
            "dynamic_policy": "stable"
          }]
        }"#,
    )
    .expect("write manifest");

    let atlas = load_modern_variant_atlas(&root).expect("load variant atlas");

    assert_eq!(atlas.width, 2);
    assert_eq!(atlas.height, 2);
    assert_eq!(atlas.rgba, rgba);
    assert_eq!(atlas.entries.len(), 1);
    assert_eq!(
        atlas.entries[0].id,
        "sprite:kSprGfx:pack12:tile37:3bpp:palette_main_spr:row3"
    );
    assert_eq!(atlas.entries[0].key.source_kind, "sprite");
    assert_eq!(atlas.entries[0].key.pack, 12);
    assert_eq!(atlas.entries[0].key.palette_row, 3);
    assert_eq!(atlas.entries[0].dynamic_policy, "stable");

    std::fs::remove_dir_all(root).expect("remove temp root");
}

#[test]
fn modern_canonical_art_atlas_requires_art_tiles() {
    let root = unique_temp_root();
    let atlas_dir = root.join("atlas");
    std::fs::create_dir_all(&atlas_dir).expect("create atlas dir");
    let rgba = solid_rgba(8, 8, [1, 2, 3, 255]);
    write_rgba_png(&atlas_dir.join("base_tiles.png"), 8, 8, &rgba);
    std::fs::write(
        atlas_dir.join("base_tiles.json"),
        r#"{
          "format": "zelda3_base_art_atlas_v1",
          "tile_width": 8,
          "tile_height": 8,
          "width": 8,
          "height": 8,
          "entry_count": 1,
          "entries": [{
            "id": "bg:kBgGfx:pack5:tile17:3bpp",
            "source_kind": "bg",
            "asset": "kBgGfx",
            "pack": 5,
            "tile": 17,
            "bpp": 3,
            "preview_palette": "palette_dung_bg_main",
            "preview_palette_row": 2,
            "preview_source": "palette_usage",
            "rect": [0, 0, 8, 8],
            "sha1": "abc",
            "duplicate_of": null
          }]
        }"#,
    )
    .expect("write manifest");

    let err = load_modern_canonical_art_atlas(&root).expect_err("reject base fallback");

    assert!(
        err.contains("canonical art atlas missing: expected"),
        "{err}"
    );

    std::fs::remove_dir_all(root).expect("remove temp root");
}

#[test]
fn modern_canonical_art_atlas_loads_source_refs() {
    let root = unique_temp_root();
    let atlas_dir = root.join("atlas");
    std::fs::create_dir_all(&atlas_dir).expect("create atlas dir");
    let rgba = solid_rgba(8, 8, [1, 2, 3, 255]);
    write_rgba_png(&atlas_dir.join("art_tiles.png"), 8, 8, &rgba);
    std::fs::write(
        atlas_dir.join("art_tiles.json"),
        r#"{
          "format": "zelda3_canonical_art_atlas_v1",
          "tile_width": 8,
          "tile_height": 8,
          "width": 8,
          "height": 8,
          "art_count": 1,
          "source_ref_count": 1,
          "arts": [{
            "art_id": "art:abc",
            "bpp": 3,
            "rect": [0, 0, 8, 8],
            "sha1_indices": "abc",
            "preview_palette": "palette_dung_bg_main",
            "preview_palette_row": 2,
            "preview_source": "palette_usage",
            "source_refs": [{
              "source_kind": "bg",
              "asset": "kBgGfx",
              "pack": 5,
              "tile": 17,
              "bpp": 3,
              "hflip": true,
              "vflip": false,
              "preview_palette": "palette_dung_bg_main",
              "preview_palette_row": 2,
              "preview_source": "palette_usage"
            }]
          }]
        }"#,
    )
    .expect("write manifest");

    let atlas = load_modern_canonical_art_atlas(&root).expect("load art atlas");

    assert_eq!(atlas.width, 8);
    assert_eq!(atlas.height, 8);
    assert_eq!(atlas.rgba, rgba);
    assert_eq!(atlas.entries.len(), 1);
    assert_eq!(atlas.entries[0].id, "bg:kBgGfx:pack5:tile17:3bpp");
    assert_eq!(atlas.entries[0].key.source_kind, "bg");
    assert_eq!(atlas.entries[0].key.pack, 5);
    assert_eq!(atlas.entries[0].key.tile, 17);
    assert_eq!(atlas.entries[0].key.palette, "palette_dung_bg_main");
    assert_eq!(atlas.entries[0].key.palette_row, 2);
    assert_eq!(atlas.entries[0].rect, [0, 0, 8, 8]);
    assert!(atlas.entries[0].source_hflip);
    assert!(!atlas.entries[0].source_vflip);
    assert_eq!(atlas.entries[0].dynamic_policy, "stable");

    std::fs::remove_dir_all(root).expect("remove temp root");
}

#[test]
fn modern_canonical_art_atlas_loads_dynamic_bg3_source_refs_without_runtime_png() {
    let root = unique_temp_root();
    let atlas_dir = root.join("atlas");
    std::fs::create_dir_all(&atlas_dir).expect("create atlas dir");
    let main_rgba = solid_rgba(8, 8, [1, 2, 3, 255]);
    write_rgba_png(&atlas_dir.join("art_tiles.png"), 8, 8, &main_rgba);
    std::fs::write(
        atlas_dir.join("art_tiles.json"),
        r#"{
          "format": "zelda3_canonical_art_atlas_v1",
          "tile_width": 8,
          "tile_height": 8,
          "width": 8,
          "height": 8,
          "art_count": 1,
          "source_ref_count": 1,
          "arts": [{
            "art_id": "art:main",
            "bpp": 3,
            "rect": [0, 0, 8, 8],
            "sha1_indices": "main",
            "preview_palette": "palette_dung_bg_main",
            "preview_palette_row": 0,
            "preview_source": "source_kind_default",
            "source_refs": [{
              "source_kind": "bg",
              "asset": "kBgGfx",
              "pack": 1,
              "tile": 2,
              "bpp": 3,
              "hflip": false,
              "vflip": false,
              "preview_palette": "palette_dung_bg_main",
              "preview_palette_row": 0,
              "preview_source": "source_kind_default"
            }]
          }]
        }"#,
    )
    .expect("write main manifest");
    std::fs::write(
        atlas_dir.join("dynamic_bg3_tiles.json"),
        r#"{
          "format": "zelda3_dynamic_bg3_art_atlas_v1",
          "tile_width": 8,
          "tile_height": 8,
          "width": 8,
          "height": 8,
          "art_count": 1,
          "source_ref_count": 1,
          "arts": [{
            "art_id": "art:dynamic",
            "bpp": 5,
            "rect": [0, 0, 8, 8],
            "sha1_indices": "dynamic",
            "preview_palette": "palette_overworld_bg_main",
            "preview_palette_row": 0,
            "preview_source": "source_kind_default",
            "source_refs": [{
              "source_kind": "bg3_dynamic",
              "asset": "kBg3TextGfx",
              "pack": 4660,
              "tile": 22136,
              "bpp": 5,
              "hflip": false,
              "vflip": false,
              "preview_palette": "palette_overworld_bg_main",
              "preview_palette_row": 0,
              "preview_source": "source_kind_default",
              "runtime_material": "palette_lut",
              "runtime_material_policy": "stable",
              "runtime_colors_per_row": 32
            }]
          }]
        }"#,
    )
    .expect("write dynamic manifest");

    let atlas = load_modern_canonical_art_atlas(&root).expect("load art atlas");

    assert_eq!(atlas.width, 8);
    assert_eq!(atlas.height, 8);
    assert_eq!(atlas.rgba, main_rgba);
    assert_eq!(atlas.entries.len(), 2);
    assert_eq!(atlas.entries[1].key.source_kind, "bg3_dynamic");
    assert_eq!(atlas.entries[1].key.asset, "kBg3TextGfx");
    assert_eq!(atlas.entries[1].key.pack, 0x1234);
    assert_eq!(atlas.entries[1].key.tile, 0x5678);
    assert_eq!(atlas.entries[1].rect, [0, 0, 8, 8]);
    assert_eq!(atlas.entries[1].dynamic_policy, "requires_live_palette");

    std::fs::remove_dir_all(root).expect("remove temp root");
}

#[test]
fn modern_canonical_art_atlas_loads_dialogue_source_assets() {
    let root = unique_temp_root();
    let atlas_dir = root.join("atlas");
    std::fs::create_dir_all(&atlas_dir).expect("create atlas dir");
    let art_rgba = solid_rgba(8, 8, [1, 2, 3, 255]);
    let glyph_rgba = solid_rgba(8, 8, [9, 8, 7, 255]);
    let vwf_glyph_rgba = solid_rgba(16, 16, [240, 240, 240, 255]);
    write_rgba_png(&atlas_dir.join("art_tiles.png"), 8, 8, &art_rgba);
    write_rgba_png(
        &atlas_dir.join("dialogue_glyph_tiles.png"),
        8,
        8,
        &glyph_rgba,
    );
    write_rgba_png(
        &atlas_dir.join("dialogue_vwf_glyphs.png"),
        16,
        32,
        &[vwf_glyph_rgba.clone(), vwf_glyph_rgba.clone()].concat(),
    );
    std::fs::write(
        atlas_dir.join("art_tiles.json"),
        r#"{
          "format": "zelda3_canonical_art_atlas_v1",
          "tile_width": 8,
          "tile_height": 8,
          "width": 8,
          "height": 8,
          "art_count": 1,
          "source_ref_count": 1,
          "arts": [{
            "art_id": "art:main",
            "bpp": 3,
            "rect": [0, 0, 8, 8],
            "sha1_indices": "main",
            "preview_palette": "palette_dung_bg_main",
            "preview_palette_row": 0,
            "preview_source": "source_kind_default",
            "source_refs": [{
              "source_kind": "bg",
              "asset": "kBgGfx",
              "pack": 1,
              "tile": 2,
              "bpp": 3,
              "hflip": false,
              "vflip": false,
              "preview_palette": "palette_dung_bg_main",
              "preview_palette_row": 0,
              "preview_source": "source_kind_default"
            }]
          }]
        }"#,
    )
    .expect("write art manifest");
    std::fs::write(
        atlas_dir.join("dialogue_glyph_tiles.json"),
        r#"{
          "format": "zelda3_dialogue_glyph_source_atlas_v1",
          "width": 8,
          "height": 8,
          "tile_count": 1,
          "tiles": [{
            "id": "1w-2d.DAT3N:tile0",
            "rect": [0, 0, 8, 8],
            "relative_tile": 0,
            "source_block": "1w-2d.DAT3N",
            "source_bpp": 2,
            "source_kind": "sprite",
            "source_pack": 103,
            "source_sheet": "1w-2d",
            "source_tile": 128
          }]
        }"#,
    )
    .expect("write glyph manifest");
    std::fs::write(
        atlas_dir.join("dialogue_vwf_font.json"),
        r#"{
          "format": "zelda3_dialogue_vwf_font_v1",
          "glyph_count": 1,
          "width_table_size": 1,
          "glyphs": [{
            "code": 0,
            "hex": "0x00",
            "width": 5,
            "top_row_offset": 0,
            "bottom_row_offset": 256,
            "top_row_bytes": "000102030405060708090a0b0c0d0e0f",
            "bottom_row_bytes": "101112131415161718191a1b1c1d1e1f"
          }]
        }"#,
    )
    .expect("write vwf manifest");
    let vwf_indices_hex = "01".repeat(16 * 16);
    std::fs::write(
        atlas_dir.join("dialogue_vwf_glyphs.json"),
        format!(
            r#"{{
          "format": "zelda3_dialogue_vwf_glyph_atlas_v1",
          "width": 16,
          "height": 32,
          "cell_width": 16,
          "cell_height": 16,
          "glyph_count": 2,
          "source_glyph_count": 1,
          "width_table_size": 1,
          "palette_variants": ["palette_bg3_text_main", "palette_bg3_text_color_07"],
          "glyphs": [{{
            "code": 0,
            "hex": "0x00",
            "width": 5,
            "palette": "palette_bg3_text_main",
            "rect": [0, 0, 16, 16],
            "indices_hex": "{vwf_indices_hex}"
          }}, {{
            "code": 0,
            "hex": "0x00",
            "width": 5,
            "palette": "palette_bg3_text_color_07",
            "rect": [0, 16, 16, 16],
            "indices_hex": "{vwf_indices_hex}"
          }}]
        }}"#
        ),
    )
    .expect("write VWF glyph atlas manifest");

    let atlas = load_modern_canonical_art_atlas(&root).expect("load art atlas");
    let glyph_atlas = atlas
        .dialogue_glyph_atlas
        .as_ref()
        .expect("dialogue glyph source atlas should load");
    let vwf_font = atlas
        .dialogue_vwf_font
        .as_ref()
        .expect("dialogue VWF metadata should load");
    let vwf_glyph_atlas = atlas
        .dialogue_vwf_glyph_atlas
        .as_ref()
        .expect("dialogue VWF glyph source atlas should load");

    assert_eq!(glyph_atlas.width, 8);
    assert_eq!(glyph_atlas.height, 8);
    assert_eq!(glyph_atlas.rgba, glyph_rgba);
    assert_eq!(glyph_atlas.tiles.len(), 1);
    assert_eq!(glyph_atlas.tiles[0].source_sheet, "1w-2d");
    assert_eq!(glyph_atlas.tiles[0].source_block, "1w-2d.DAT3N");
    assert_eq!(glyph_atlas.tiles[0].source_tile, 128);
    assert_eq!(vwf_font.glyph_count, 1);
    assert_eq!(vwf_font.width_table_size, 1);
    assert_eq!(vwf_font.glyphs[0].width, 5);
    assert_eq!(vwf_font.glyphs[0].top_row_bytes[15], 0x0f);
    assert_eq!(vwf_font.glyphs[0].bottom_row_bytes[0], 0x10);
    assert_eq!(vwf_glyph_atlas.width, 16);
    assert_eq!(vwf_glyph_atlas.height, 32);
    assert_eq!(
        vwf_glyph_atlas.rgba,
        [vwf_glyph_rgba.clone(), vwf_glyph_rgba.clone()].concat()
    );
    assert_eq!(vwf_glyph_atlas.glyphs.len(), 2);
    assert_eq!(vwf_glyph_atlas.glyphs[0].code, 0);
    assert_eq!(vwf_glyph_atlas.glyphs[0].width, 5);
    assert_eq!(
        vwf_glyph_atlas.glyphs[0].palette,
        DIALOGUE_TEXT_MAIN_PALETTE
    );
    assert_eq!(vwf_glyph_atlas.glyphs[0].rect, [0, 0, 16, 16]);
    assert_eq!(
        vwf_glyph_atlas.glyphs[1].palette,
        "palette_bg3_text_color_07"
    );
    assert_eq!(vwf_glyph_atlas.glyphs[1].rect, [0, 16, 16, 16]);
    assert_eq!(vwf_glyph_atlas.glyphs[0].indices.len(), 16 * 16);
    assert_eq!(vwf_glyph_atlas.glyphs[0].indices[0], 1);
    assert_eq!(atlas.width, 16);
    assert_eq!(atlas.height, 48);
    assert_eq!(
        atlas
            .entry_for_source_key(&VariantAtlasKey {
                source_kind: "dialogue_glyph".to_string(),
                asset: "kDialogueGlyphTiles".to_string(),
                pack: 103,
                tile: 128,
                bpp: 2,
                palette: "palette_bg3_text_main".to_string(),
                palette_row: 0,
            })
            .expect("dialogue source glyph tile should be in main atlas")
            .rect,
        [0, 8, 8, 8]
    );
    assert_eq!(
        atlas
            .entry_for_key(&dialogue_vwf_variant_key(0, 3, DIALOGUE_TEXT_MAIN_PALETTE))
            .expect("dialogue VWF glyph quadrant should be in main atlas")
            .rect,
        [8, 24, 8, 8]
    );
    assert_eq!(
        atlas
            .entry_for_key(&dialogue_vwf_variant_key(0, 3, "palette_bg3_text_color_07"))
            .expect("colored dialogue VWF glyph quadrant should be in main atlas")
            .rect,
        [8, 40, 8, 8]
    );

    std::fs::remove_dir_all(root).expect("remove temp root");
}

#[test]
fn modern_canonical_art_atlas_loads_mode7_source_refs() {
    let root = unique_temp_root();
    let atlas_dir = root.join("atlas");
    std::fs::create_dir_all(&atlas_dir).expect("create atlas dir");
    let rgba = solid_rgba(8, 8, [110, 110, 110, 255]);
    write_rgba_png(&atlas_dir.join("art_tiles.png"), 8, 8, &rgba);
    std::fs::write(
        atlas_dir.join("art_tiles.json"),
        r#"{
          "format": "zelda3_canonical_art_atlas_v1",
          "tile_width": 8,
          "tile_height": 8,
          "width": 8,
          "height": 8,
          "art_count": 1,
          "source_ref_count": 1,
          "arts": [{
            "art_id": "art:mode7",
            "bpp": 8,
            "indices_hex": "2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a",
            "rect": [0, 0, 8, 8],
            "sha1_indices": "mode7",
            "preview_palette": "palette_overworld_bg_main",
            "preview_palette_row": 0,
            "preview_source": "source_kind_default",
            "source_refs": [{
              "source_kind": "mode7",
              "asset": "kOverworldMapGfx",
              "pack": 0,
              "tile": 42,
              "bpp": 8,
              "hflip": false,
              "vflip": false,
              "preview_palette": "palette_overworld_bg_main",
              "preview_palette_row": 0,
              "preview_source": "source_kind_default",
              "runtime_material": "palette_lut",
              "runtime_material_policy": "stable",
              "runtime_colors_per_row": 128
            }]
          }]
        }"#,
    )
    .expect("write manifest");

    let atlas = load_modern_canonical_art_atlas(&root).expect("load art atlas");

    assert_eq!(atlas.entries.len(), 1);
    let entry = &atlas.entries[0];
    assert_eq!(entry.id, "mode7:kOverworldMapGfx:pack0:tile42:8bpp");
    assert_eq!(entry.key.source_kind, "mode7");
    assert_eq!(entry.key.asset, "kOverworldMapGfx");
    assert_eq!(entry.key.bpp, 8);
    assert_eq!(entry.runtime_material.as_deref(), Some("palette_lut"));
    assert_eq!(entry.runtime_colors_per_row, Some(128));
    assert_eq!(entry.dynamic_policy, "stable");
    assert!(atlas.has_mode7_source_art());
    let chars = atlas
        .mode7_source_chars()
        .expect("Mode 7 art indices should populate source chars");
    assert_eq!(chars.len(), 0x4000);
    assert!(chars[42 * 64..42 * 64 + 64]
        .iter()
        .all(|&index| index == 0x2a));

    std::fs::remove_dir_all(root).expect("remove temp root");
}

#[test]
fn mode7_source_art_requires_palette_lut_metadata() {
    let mut atlas = ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: solid_rgba(8, 8, [1, 2, 3, 255]),
        entries: vec![VariantAtlasEntry {
            id: "mode7:kOverworldMapGfx:pack0:tile1:8bpp".to_string(),
            key: VariantAtlasKey {
                source_kind: "mode7".to_string(),
                asset: "kOverworldMapGfx".to_string(),
                pack: 0,
                tile: 1,
                bpp: 8,
                palette: String::new(),
                palette_row: 0,
            },
            rect: [0, 0, 8, 8],
            sha1: "abc".to_string(),
            duplicate_of: None,
            dynamic_policy: "stable".to_string(),
            runtime_material: None,
            runtime_colors_per_row: Some(128),
            source_hflip: false,
            source_vflip: false,
        }],
        effects: Vec::new(),
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };

    assert!(!atlas.has_mode7_source_art());

    atlas.entries[0].runtime_material = Some("palette_lut".to_string());
    assert!(atlas.has_mode7_source_art());
}

#[test]
fn source_entry_lookup_ignores_live_palette_material() {
    let atlas = ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: solid_rgba(8, 8, [1, 2, 3, 255]),
        entries: vec![VariantAtlasEntry {
            id: "bg:kBgGfx:pack5:tile17:3bpp".to_string(),
            key: VariantAtlasKey {
                source_kind: "bg".to_string(),
                asset: "kBgGfx".to_string(),
                pack: 5,
                tile: 17,
                bpp: 3,
                palette: "palette_dung_bg_main".to_string(),
                palette_row: 2,
            },
            rect: [0, 0, 8, 8],
            sha1: "abc".to_string(),
            duplicate_of: None,
            dynamic_policy: "stable".to_string(),
            runtime_material: None,
            runtime_colors_per_row: None,
            source_hflip: false,
            source_vflip: false,
        }],
        effects: Vec::new(),
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };
    let live_key = VariantAtlasKey {
        source_kind: "bg".to_string(),
        asset: "kBgGfx".to_string(),
        pack: 5,
        tile: 17,
        bpp: 3,
        palette: "palette_dung_bg_main".to_string(),
        palette_row: 6,
    };

    assert!(
        atlas.entry_for_key(&live_key).is_none(),
        "strict variant lookup still includes palette material"
    );
    assert_eq!(
        atlas
            .entry_for_source_key(&live_key)
            .expect("source art should ignore palette row")
            .id,
        "bg:kBgGfx:pack5:tile17:3bpp"
    );
}

#[test]
fn effect_lookup_uses_live_palette_material() {
    let atlas = ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: solid_rgba(8, 8, [1, 2, 3, 255]),
        entries: vec![VariantAtlasEntry {
            id: "sprite:kSprGfx:pack0:tile7:3bpp".to_string(),
            key: VariantAtlasKey {
                source_kind: "sprite".to_string(),
                asset: "kSprGfx".to_string(),
                pack: 0,
                tile: 7,
                bpp: 3,
                palette: "palette_main_spr".to_string(),
                palette_row: 0,
            },
            rect: [0, 0, 8, 8],
            sha1: "abc".to_string(),
            duplicate_of: None,
            dynamic_policy: "stable".to_string(),
            runtime_material: None,
            runtime_colors_per_row: None,
            source_hflip: false,
            source_vflip: false,
        }],
        effects: vec![TileEffect {
            id: "palette_main_spr:8color:row4".to_string(),
            palette: "palette_main_spr".to_string(),
            palette_row: 4,
            colors_per_row: 8,
            index_to_rgba: vec![[0, 0, 0, 255]; 8],
            dynamic_policy: "stable".to_string(),
        }],
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };
    let live_key = VariantAtlasKey {
        source_kind: "sprite".to_string(),
        asset: "kSprGfx".to_string(),
        pack: 0,
        tile: 7,
        bpp: 3,
        palette: "palette_main_spr".to_string(),
        palette_row: 4,
    };

    assert!(
        atlas.effect_for_entry(&atlas.entries[0]).is_none(),
        "entry effect lookup still uses preview material"
    );
    assert_eq!(
        atlas
            .effect_for_key(&live_key)
            .expect("effect should use live palette row")
            .id,
        "palette_main_spr:8color:row4"
    );
}

#[test]
fn effect_lookup_uses_live_cgram_stride_for_runtime_bg_draws() {
    let atlas = bg_test_atlas(1, vec![bg_runtime_effect_with_palette_row(3)]);
    let live_key = bg_test_key_with_palette_row(3);

    let effect = atlas
        .effect_for_key(&live_key)
        .expect("runtime effect should use live CGRAM row stride");

    assert_eq!(effect.id, "palette_dung_bg_main:16color:row3");
    assert_eq!(effect.colors_per_row, 16);
}

#[test]
fn resolve_draw_returns_live_effect_for_source_art() {
    let atlas = bg_test_atlas(0, vec![bg_test_effect_with_palette_row(3)]);
    let live_key = bg_test_key_with_palette_row(3);

    match atlas.resolve_draw(Some(&live_key)) {
        VariantAtlasDraw::MaterialEffect { entry, effect } => {
            assert_eq!(entry.id, "bg:kBgGfx:pack0:tile0:3bpp");
            assert_eq!(effect.id, "palette_dung_bg_main:8color:row3");
            assert_eq!(
                atlas
                    .effect_row_for_effect(effect)
                    .expect("effect row should be resolvable"),
                0
            );
        }
        other => panic!("expected material effect draw, got {other:?}"),
    }
}

#[test]
fn resolve_draw_keeps_unmodeled_material_on_dynamic_fallback() {
    let atlas = bg_test_atlas(0, Vec::new());
    let live_key = bg_test_key_with_palette_row(3);

    match atlas.resolve_draw(Some(&live_key)) {
        VariantAtlasDraw::DynamicPalette { entry, reason } => {
            assert_eq!(entry.id, "bg:kBgGfx:pack0:tile0:3bpp");
            assert_eq!(reason, DynamicFallbackReason::MissingStableEffect);
        }
        other => panic!("expected dynamic fallback, got {other:?}"),
    }
}

#[test]
fn resolve_draw_keeps_requires_live_policy_dynamic() {
    let mut entry = bg_test_entry_with_palette_row(3);
    entry.dynamic_policy = "requires_live_palette".to_string();
    let atlas = ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: solid_rgba(8, 8, [1, 2, 3, 255]),
        entries: vec![entry],
        effects: Vec::new(),
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };
    let live_key = bg_test_key_with_palette_row(3);

    match atlas.resolve_draw(Some(&live_key)) {
        VariantAtlasDraw::DynamicPalette { reason, .. } => {
            assert_eq!(reason, DynamicFallbackReason::EntryRequiresLivePalette);
        }
        other => panic!("expected requires-live entry to stay dynamic, got {other:?}"),
    }
}

#[test]
fn resolve_draw_preserves_preview_material_fast_path() {
    let atlas = bg_test_atlas(3, Vec::new());
    let live_key = bg_test_key_with_palette_row(3);

    match atlas.resolve_draw(Some(&live_key)) {
        VariantAtlasDraw::Stable { entry } => {
            assert_eq!(entry.id, "bg:kBgGfx:pack0:tile0:3bpp");
        }
        other => panic!("expected preview-backed stable draw, got {other:?}"),
    }
}

#[test]
fn resolve_draw_prefers_matching_stable_art_over_untyped_effect() {
    let mut entry = bg_test_entry_with_palette_row(3);
    entry.runtime_material = None;
    let atlas = ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: solid_rgba(8, 8, [1, 2, 3, 255]),
        entries: vec![entry],
        effects: vec![bg_test_effect_with_palette_row(3)],
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };
    let live_key = bg_test_key_with_palette_row(3);

    match atlas.resolve_draw(Some(&live_key)) {
        VariantAtlasDraw::Stable { entry } => {
            assert_eq!(entry.id, "bg:kBgGfx:pack0:tile0:3bpp");
        }
        other => panic!("expected matching stable art draw, got {other:?}"),
    }
}

#[test]
fn resolve_draw_keeps_unknown_runtime_material_dynamic() {
    let mut entry = bg_test_entry_with_palette_row(3);
    entry.runtime_material = Some("shader_magic".to_string());
    let atlas = ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: solid_rgba(8, 8, [1, 2, 3, 255]),
        entries: vec![entry],
        effects: Vec::new(),
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };
    let live_key = bg_test_key_with_palette_row(3);

    match atlas.resolve_draw(Some(&live_key)) {
        VariantAtlasDraw::DynamicPalette { entry, reason } => {
            assert_eq!(entry.id, "bg:kBgGfx:pack0:tile0:3bpp");
            assert_eq!(reason, DynamicFallbackReason::UnsupportedMaterial);
        }
        other => panic!("expected unknown material to stay dynamic, got {other:?}"),
    }
}

#[test]
fn resolve_draw_reports_missing_and_unkeyed_separately() {
    let atlas = bg_test_atlas(0, Vec::new());
    let mut missing_key = bg_test_key_with_palette_row(0);
    missing_key.tile = 999;

    assert!(matches!(
        atlas.resolve_draw(Some(&missing_key)),
        VariantAtlasDraw::MissingArt
    ));
    assert!(matches!(
        atlas.resolve_draw(None),
        VariantAtlasDraw::Unkeyed
    ));
}

#[test]
fn canonical_art_source_kind_default_is_stable_when_effect_backed() {
    let root = unique_temp_root();
    let atlas_dir = root.join("atlas");
    std::fs::create_dir_all(&atlas_dir).expect("create atlas dir");
    let rgba = solid_rgba(8, 8, [1, 2, 3, 255]);
    write_rgba_png(&atlas_dir.join("art_tiles.png"), 8, 8, &rgba);
    std::fs::write(
        atlas_dir.join("art_tiles.json"),
        r#"{
          "format": "zelda3_canonical_art_atlas_v1",
          "tile_width": 8,
          "tile_height": 8,
          "width": 8,
          "height": 8,
          "art_count": 1,
          "source_ref_count": 1,
          "arts": [{
            "art_id": "art:abc",
            "bpp": 3,
            "rect": [0, 0, 8, 8],
            "sha1_indices": "abc",
            "preview_palette": "palette_main_spr",
            "preview_palette_row": 0,
            "preview_source": "source_kind_default",
            "source_refs": [{
              "source_kind": "sprite",
              "asset": "kSprGfx",
              "pack": 0,
              "tile": 7,
              "bpp": 3,
              "hflip": false,
              "vflip": false,
              "preview_palette": "palette_main_spr",
              "preview_palette_row": 0,
              "preview_source": "source_kind_default"
            }]
          }]
        }"#,
    )
    .expect("write manifest");
    std::fs::write(
        atlas_dir.join("tile_effects.json"),
        r#"{
          "format": "zelda3_tile_effect_table_v1",
          "strategy": "base_art_plus_shader_effects",
          "effects": [{
            "id": "palette_main_spr:8color:row0",
            "type": "palette_lut",
            "palette": "palette_main_spr",
            "palette_row": 0,
            "colors_per_row": 8,
            "index_to_rgb": [
              [0, 0, 0],
              [10, 20, 30],
              [40, 50, 60],
              [70, 80, 90],
              [100, 110, 120],
              [130, 140, 150],
              [160, 170, 180],
              [190, 200, 210]
            ],
            "dynamic_policy": "stable",
            "runtime": "shader_effect"
          }]
        }"#,
    )
    .expect("write effects");

    let atlas = load_modern_canonical_art_atlas(&root).expect("load art atlas");

    assert_eq!(atlas.entries.len(), 1);
    assert_eq!(atlas.entries[0].dynamic_policy, "stable");
    assert_eq!(
        atlas
            .effect_for_entry(&atlas.entries[0])
            .expect("resolve source-kind default effect")
            .id,
        "palette_main_spr:8color:row0"
    );

    std::fs::remove_dir_all(root).expect("remove temp root");
}

#[test]
fn canonical_art_runtime_material_policy_can_force_live_palette() {
    let root = unique_temp_root();
    let atlas_dir = root.join("atlas");
    std::fs::create_dir_all(&atlas_dir).expect("create atlas dir");
    let rgba = solid_rgba(8, 8, [1, 2, 3, 255]);
    write_rgba_png(&atlas_dir.join("art_tiles.png"), 8, 8, &rgba);
    std::fs::write(
        atlas_dir.join("art_tiles.json"),
        r#"{
          "format": "zelda3_canonical_art_atlas_v1",
          "tile_width": 8,
          "tile_height": 8,
          "width": 8,
          "height": 8,
          "art_count": 1,
          "source_ref_count": 1,
          "arts": [{
            "art_id": "art:abc",
            "bpp": 3,
            "rect": [0, 0, 8, 8],
            "sha1_indices": "abc",
            "preview_palette": "palette_main_spr",
            "preview_palette_row": 0,
            "preview_source": "source_kind_default",
            "source_refs": [{
              "source_kind": "sprite",
              "asset": "kSprGfx",
              "pack": 0,
              "tile": 7,
              "bpp": 3,
              "hflip": false,
              "vflip": false,
              "preview_palette": "palette_main_spr",
              "preview_palette_row": 0,
              "preview_source": "source_kind_default",
              "runtime_material": "palette_lut",
              "runtime_material_policy": "requires_live_palette",
              "runtime_colors_per_row": 8
            }]
          }]
        }"#,
    )
    .expect("write manifest");
    std::fs::write(
        atlas_dir.join("tile_effects.json"),
        r#"{
          "format": "zelda3_tile_effect_table_v1",
          "strategy": "base_art_plus_shader_effects",
          "effects": [{
            "id": "palette_main_spr:8color:row0",
            "type": "palette_lut",
            "palette": "palette_main_spr",
            "palette_row": 0,
            "colors_per_row": 8,
            "index_to_rgb": [
              [0, 0, 0],
              [10, 20, 30],
              [40, 50, 60],
              [70, 80, 90],
              [100, 110, 120],
              [130, 140, 150],
              [160, 170, 180],
              [190, 200, 210]
            ],
            "dynamic_policy": "stable",
            "runtime": "shader_effect"
          }]
        }"#,
    )
    .expect("write effects");

    let atlas = load_modern_canonical_art_atlas(&root).expect("load art atlas");
    let live_key = VariantAtlasKey {
        source_kind: "sprite".to_string(),
        asset: "kSprGfx".to_string(),
        pack: 0,
        tile: 7,
        bpp: 3,
        palette: "palette_main_spr".to_string(),
        palette_row: 0,
    };

    assert_eq!(atlas.entries.len(), 1);
    assert_eq!(atlas.entries[0].dynamic_policy, "requires_live_palette");
    match atlas.resolve_draw(Some(&live_key)) {
        VariantAtlasDraw::DynamicPalette { entry, reason } => {
            assert_eq!(entry.id, "sprite:kSprGfx:pack0:tile7:3bpp");
            assert_eq!(reason, DynamicFallbackReason::EntryRequiresLivePalette);
        }
        other => panic!("expected runtime policy to force dynamic draw, got {other:?}"),
    }

    std::fs::remove_dir_all(root).expect("remove temp root");
}

#[test]
fn canonical_art_runtime_colors_per_row_drives_draw_effect_lookup() {
    let root = unique_temp_root();
    let atlas_dir = root.join("atlas");
    std::fs::create_dir_all(&atlas_dir).expect("create atlas dir");
    let rgba = solid_rgba(8, 8, [1, 2, 3, 255]);
    write_rgba_png(&atlas_dir.join("art_tiles.png"), 8, 8, &rgba);
    std::fs::write(
        atlas_dir.join("art_tiles.json"),
        r#"{
          "format": "zelda3_canonical_art_atlas_v1",
          "tile_width": 8,
          "tile_height": 8,
          "width": 8,
          "height": 8,
          "art_count": 1,
          "source_ref_count": 1,
          "arts": [{
            "art_id": "art:abc",
            "bpp": 3,
            "rect": [0, 0, 8, 8],
            "sha1_indices": "abc",
            "preview_palette": "palette_dung_bg_main",
            "preview_palette_row": 3,
            "preview_source": "source_kind_default",
            "source_refs": [{
              "source_kind": "bg",
              "asset": "kBgGfx",
              "pack": 0,
              "tile": 0,
              "bpp": 3,
              "hflip": false,
              "vflip": false,
              "preview_palette": "palette_dung_bg_main",
              "preview_palette_row": 3,
              "preview_source": "source_kind_default",
              "runtime_material": "palette_lut",
              "runtime_material_policy": "stable",
              "runtime_colors_per_row": 8
            }]
          }]
        }"#,
    )
    .expect("write manifest");
    std::fs::write(
        atlas_dir.join("tile_effects.json"),
        r#"{
          "format": "zelda3_tile_effect_table_v1",
          "strategy": "base_art_plus_shader_effects",
          "effects": [{
            "id": "palette_dung_bg_main:16color:row3",
            "type": "palette_lut",
            "palette": "palette_dung_bg_main",
            "palette_row": 3,
            "colors_per_row": 16,
            "index_to_rgb": [
              [0, 0, 0],
              [1, 1, 1],
              [2, 2, 2],
              [3, 3, 3],
              [4, 4, 4],
              [5, 5, 5],
              [6, 6, 6],
              [7, 7, 7],
              [8, 8, 8],
              [9, 9, 9],
              [10, 10, 10],
              [11, 11, 11],
              [12, 12, 12],
              [13, 13, 13],
              [14, 14, 14],
              [15, 15, 15]
            ],
            "dynamic_policy": "stable",
            "runtime": "shader_effect"
          }, {
            "id": "palette_dung_bg_main:8color:row3",
            "type": "palette_lut",
            "palette": "palette_dung_bg_main",
            "palette_row": 3,
            "colors_per_row": 8,
            "index_to_rgb": [
              [0, 0, 0],
              [10, 20, 30],
              [40, 50, 60],
              [70, 80, 90],
              [100, 110, 120],
              [130, 140, 150],
              [160, 170, 180],
              [190, 200, 210]
            ],
            "dynamic_policy": "stable",
            "runtime": "shader_effect"
          }]
        }"#,
    )
    .expect("write effects");

    let atlas = load_modern_canonical_art_atlas(&root).expect("load art atlas");
    let live_key = bg_test_key_with_palette_row(3);

    match atlas.resolve_draw(Some(&live_key)) {
        VariantAtlasDraw::MaterialEffect { effect, .. } => {
            assert_eq!(effect.id, "palette_dung_bg_main:8color:row3");
        }
        other => panic!("expected declared material stride effect, got {other:?}"),
    }

    std::fs::remove_dir_all(root).expect("remove temp root");
}

#[test]
fn canonical_art_loader_rejects_manifest_count_drift() {
    let root = unique_temp_root();
    let atlas_dir = root.join("atlas");
    std::fs::create_dir_all(&atlas_dir).expect("create atlas dir");
    let rgba = solid_rgba(8, 8, [1, 2, 3, 255]);
    write_rgba_png(&atlas_dir.join("art_tiles.png"), 8, 8, &rgba);
    std::fs::write(
        atlas_dir.join("art_tiles.json"),
        r#"{
          "format": "zelda3_canonical_art_atlas_v1",
          "tile_width": 8,
          "tile_height": 8,
          "width": 8,
          "height": 8,
          "art_count": 2,
          "source_ref_count": 1,
          "arts": [{
            "art_id": "art:abc",
            "bpp": 3,
            "rect": [0, 0, 8, 8],
            "sha1_indices": "abc",
            "preview_palette": "palette_main_spr",
            "preview_palette_row": 0,
            "preview_source": "palette_usage",
            "source_refs": [{
              "source_kind": "sprite",
              "asset": "kSprGfx",
              "pack": 0,
              "tile": 7,
              "bpp": 3,
              "hflip": false,
              "vflip": false,
              "preview_palette": "palette_main_spr",
              "preview_palette_row": 0,
              "preview_source": "palette_usage"
            }]
          }]
        }"#,
    )
    .expect("write manifest");

    let err = load_modern_canonical_art_atlas(&root).expect_err("reject count drift");

    assert!(err.contains("art_count 2 does not match 1 arts"), "{err}");

    std::fs::remove_dir_all(root).expect("remove temp root");
}

#[test]
fn canonical_art_loader_rejects_out_of_bounds_rects() {
    let root = unique_temp_root();
    let atlas_dir = root.join("atlas");
    std::fs::create_dir_all(&atlas_dir).expect("create atlas dir");
    let rgba = solid_rgba(8, 8, [1, 2, 3, 255]);
    write_rgba_png(&atlas_dir.join("art_tiles.png"), 8, 8, &rgba);
    std::fs::write(
        atlas_dir.join("art_tiles.json"),
        r#"{
          "format": "zelda3_canonical_art_atlas_v1",
          "tile_width": 8,
          "tile_height": 8,
          "width": 8,
          "height": 8,
          "art_count": 1,
          "source_ref_count": 1,
          "arts": [{
            "art_id": "art:abc",
            "bpp": 3,
            "rect": [4, 0, 8, 8],
            "sha1_indices": "abc",
            "preview_palette": "palette_main_spr",
            "preview_palette_row": 0,
            "preview_source": "palette_usage",
            "source_refs": [{
              "source_kind": "sprite",
              "asset": "kSprGfx",
              "pack": 0,
              "tile": 7,
              "bpp": 3,
              "hflip": false,
              "vflip": false,
              "preview_palette": "palette_main_spr",
              "preview_palette_row": 0,
              "preview_source": "palette_usage"
            }]
          }]
        }"#,
    )
    .expect("write manifest");

    let err = load_modern_canonical_art_atlas(&root).expect_err("reject bad rect");

    assert!(
        err.contains("art rect [4, 0, 8, 8] for art:abc is outside PNG bounds 8x8"),
        "{err}"
    );

    std::fs::remove_dir_all(root).expect("remove temp root");
}
