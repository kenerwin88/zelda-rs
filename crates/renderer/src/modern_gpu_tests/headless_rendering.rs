use super::*;

#[test]
fn modern_gpu_variant_headless_preserves_sprite_order_across_static_and_live_effect_batches() {
    use crate::modern_frame::ModernIndexSpriteInstance;
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::{
        ModernVariantAtlas, TileEffect, VariantAtlasEntry, VariantAtlasKey,
    };

    let mut static_indices = [0u8; 64];
    static_indices[0] = 1;
    let mut live_indices = [0u8; 64];
    live_indices[0] = 9;
    let sprite_cells = vec![
        ModernIndexTile {
            id: 0,
            indices: static_indices,
            source_key: modern_source_key(2, 0, 0),
            hflip: false,
            vflip: false,
        },
        ModernIndexTile {
            id: 1,
            indices: live_indices,
            source_key: modern_source_key(2, 0, 1),
            hflip: false,
            vflip: false,
        },
    ];
    let mut frame = ModernFrame::empty();
    frame.backdrop_color_rgba = [0, 0, 0, 0xff];
    frame.screen_enabled_main = 0x10;
    // Static-effect eligibility is deliberately checked against the live
    // CGRAM row. Model the same palette color instead of accidentally
    // forcing this packet onto the live-CGRAM fallback with black index 1.
    frame.cgram_rgba[0x80 + 16 + 1] = [200, 20, 20, 0xff];
    frame.cgram_rgba[0x80 + 16 + 9] = [9, 90, 9, 0xff];
    frame.index_sprites.push(ModernIndexSpriteInstance {
        cell_id: 0,
        screen_x: 0,
        screen_y: 0,
        palette: 1,
        priority: 0,
        hflip: false,
        vflip: false,
        row_mask: 0xff,
    });
    frame.index_sprites.push(ModernIndexSpriteInstance {
        cell_id: 1,
        screen_x: 0,
        screen_y: 0,
        palette: 1,
        priority: 0,
        hflip: false,
        vflip: false,
        row_mask: 0xff,
    });
    let atlas = ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: vec![0u8; 8 * 8 * 4],
        entries: vec![
            VariantAtlasEntry {
                id: "sprite:kSprGfx:pack0:tile0:3bpp:palette_main_spr:row1".to_string(),
                key: VariantAtlasKey {
                    source_kind: "sprite".to_string(),
                    asset: "kSprGfx".to_string(),
                    pack: 0,
                    tile: 0,
                    bpp: 3,
                    palette: "palette_main_spr".to_string(),
                    palette_row: 1,
                },
                rect: [0, 0, 8, 8],
                sha1: "static".to_string(),
                duplicate_of: None,
                dynamic_policy: "stable".to_string(),
                runtime_material: Some("palette_lut".to_string()),
                runtime_colors_per_row: None,
                source_hflip: false,
                source_vflip: false,
            },
            VariantAtlasEntry {
                id: "sprite:kSprGfx:pack0:tile1:3bpp:palette_main_spr:row1".to_string(),
                key: VariantAtlasKey {
                    source_kind: "sprite".to_string(),
                    asset: "kSprGfx".to_string(),
                    pack: 0,
                    tile: 1,
                    bpp: 3,
                    palette: "palette_main_spr".to_string(),
                    palette_row: 1,
                },
                rect: [0, 0, 8, 8],
                sha1: "live".to_string(),
                duplicate_of: None,
                dynamic_policy: "stable".to_string(),
                runtime_material: Some("palette_lut".to_string()),
                runtime_colors_per_row: None,
                source_hflip: false,
                source_vflip: false,
            },
        ],
        effects: vec![TileEffect {
            id: "palette_main_spr:8color:row1".to_string(),
            palette: "palette_main_spr".to_string(),
            palette_row: 1,
            colors_per_row: 8,
            index_to_rgba: vec![
                [0, 0, 0, 0xff],
                [200, 20, 20, 0xff],
                [2, 2, 2, 0xff],
                [3, 3, 3, 0xff],
                [4, 4, 4, 0xff],
                [5, 5, 5, 0xff],
                [6, 6, 6, 0xff],
                [7, 7, 7, 0xff],
            ],
            dynamic_policy: "stable".to_string(),
        }],
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };

    let (variant, stats) = ModernGpuVariantHeadless::new(&atlas).render_rgba(
        &frame,
        &[],
        &sprite_cells,
        "palette_dung_bg_main",
        "palette_main_spr",
    );

    assert_eq!(stats.effect_draws, 2);
    assert_eq!(stats.effect_material_draws, 2);
    assert_eq!(stats.dynamic_material_draws, 2);
    assert_eq!(stats.fallback_draws, 0);
    assert_eq!(&variant[0..4], &[200, 20, 20, 0xff]);
}

#[test]
fn modern_gpu_variant_headless_orders_effect_bg_and_sprites_by_mode1_priority() {
    use crate::modern_frame::{
        ModernBgLayer, ModernIndexSpriteInstance, ModernIndexTileInstance,
    };
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::{
        ModernVariantAtlas, TileEffect, VariantAtlasEntry, VariantAtlasKey,
    };

    let mut bg_indices = [0u8; 64];
    bg_indices[0] = 1;
    let bg_cells = vec![ModernIndexTile {
        id: 0,
        indices: bg_indices,
        source_key: modern_source_key(1, 0, 0),
        hflip: false,
        vflip: false,
    }];
    let mut sprite_indices = [0u8; 64];
    sprite_indices[0] = 1;
    let sprite_cells = vec![ModernIndexTile {
        id: 0,
        indices: sprite_indices,
        source_key: modern_source_key(2, 0, 0),
        hflip: false,
        vflip: false,
    }];

    let mut frame = ModernFrame::empty();
    frame.backdrop_color_rgba = [0, 0, 0, 0xff];
    frame.cgram_rgba[2 * 16 + 1] = [180, 40, 40, 0xff];
    frame.cgram_rgba[0x80 + 16 + 1] = [40, 180, 40, 0xff];
    let mut layer = ModernBgLayer::new(0);
    layer.enabled_main = true;
    layer.index_tiles.push(ModernIndexTileInstance {
        cell_id: 0,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 2,
        hflip: false,
        vflip: false,
        priority: true,
    });
    frame.bg_layers[0] = layer;
    frame.screen_enabled_main = 0x11;
    frame.index_sprites.push(ModernIndexSpriteInstance {
        cell_id: 0,
        screen_x: 0,
        screen_y: 0,
        palette: 1,
        priority: 2,
        hflip: false,
        vflip: false,
        row_mask: 0xff,
    });
    let atlas = ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: vec![0u8; 8 * 8 * 4],
        entries: vec![
            VariantAtlasEntry {
                id: "bg:kBgGfx:pack0:tile0:3bpp:palette_dung_bg_main:row2".to_string(),
                key: VariantAtlasKey {
                    source_kind: "bg".to_string(),
                    asset: "kBgGfx".to_string(),
                    pack: 0,
                    tile: 0,
                    bpp: 3,
                    palette: "palette_dung_bg_main".to_string(),
                    palette_row: 2,
                },
                rect: [0, 0, 8, 8],
                sha1: "bg".to_string(),
                duplicate_of: None,
                dynamic_policy: "stable".to_string(),
                runtime_material: Some("palette_lut".to_string()),
                runtime_colors_per_row: None,
                source_hflip: false,
                source_vflip: false,
            },
            VariantAtlasEntry {
                id: "sprite:kSprGfx:pack0:tile0:3bpp:palette_main_spr:row1".to_string(),
                key: VariantAtlasKey {
                    source_kind: "sprite".to_string(),
                    asset: "kSprGfx".to_string(),
                    pack: 0,
                    tile: 0,
                    bpp: 3,
                    palette: "palette_main_spr".to_string(),
                    palette_row: 1,
                },
                rect: [0, 0, 8, 8],
                sha1: "sprite".to_string(),
                duplicate_of: None,
                dynamic_policy: "stable".to_string(),
                runtime_material: Some("palette_lut".to_string()),
                runtime_colors_per_row: None,
                source_hflip: false,
                source_vflip: false,
            },
        ],
        effects: vec![
            TileEffect {
                id: "palette_dung_bg_main:8color:row2".to_string(),
                palette: "palette_dung_bg_main".to_string(),
                palette_row: 2,
                colors_per_row: 8,
                index_to_rgba: vec![
                    [0, 0, 0, 0xff],
                    [180, 40, 40, 0xff],
                    [2, 2, 2, 0xff],
                    [3, 3, 3, 0xff],
                    [4, 4, 4, 0xff],
                    [5, 5, 5, 0xff],
                    [6, 6, 6, 0xff],
                    [7, 7, 7, 0xff],
                ],
                dynamic_policy: "stable".to_string(),
            },
            TileEffect {
                id: "palette_main_spr:8color:row1".to_string(),
                palette: "palette_main_spr".to_string(),
                palette_row: 1,
                colors_per_row: 8,
                index_to_rgba: vec![
                    [0, 0, 0, 0xff],
                    [40, 180, 40, 0xff],
                    [2, 2, 2, 0xff],
                    [3, 3, 3, 0xff],
                    [4, 4, 4, 0xff],
                    [5, 5, 5, 0xff],
                    [6, 6, 6, 0xff],
                    [7, 7, 7, 0xff],
                ],
                dynamic_policy: "stable".to_string(),
            },
        ],
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };

    let (variant, stats) = ModernGpuVariantHeadless::new(&atlas).render_rgba(
        &frame,
        &bg_cells,
        &sprite_cells,
        "palette_dung_bg_main",
        "palette_main_spr",
    );

    assert_eq!(stats.effect_draws, 2);
    assert_eq!(stats.effect_material_draws, 2);
    assert_eq!(stats.dynamic_material_draws, 2);
    assert_eq!(stats.fallback_draws, 0);
    assert_eq!(&variant[0..4], &[181, 41, 41, 0xff]);
}

#[test]
fn modern_gpu_variant_headless_missing_tiles_use_live_fallback_cells() {
    use crate::modern_frame::{ModernBgLayer, ModernIndexTileInstance};
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::ModernVariantAtlas;

    let mut source_indices = [0u8; 64];
    source_indices[0] = 1;
    let source_cells = vec![ModernIndexTile {
        id: 0,
        indices: source_indices,
        source_key: modern_source_key(1, 0, 0),
        hflip: false,
        vflip: false,
    }];

    let mut fallback_indices = [0u8; 64];
    fallback_indices[0] = 1;
    let fallback_cells = vec![ModernIndexTile {
        id: 0,
        indices: fallback_indices,
        source_key: modern_source_key(1, 0, 0),
        hflip: false,
        vflip: false,
    }];

    let mut source_frame = ModernFrame::empty();
    source_frame.backdrop_color_rgba = [0, 0, 0, 0xff];
    source_frame.cgram_rgba[1] = [200, 0, 0, 0xff];
    let mut source_layer = ModernBgLayer::new(0);
    source_layer.enabled_main = true;
    source_layer.index_tiles.push(ModernIndexTileInstance {
        cell_id: 0,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 0,
        hflip: false,
        vflip: false,
        priority: false,
    });
    source_frame.bg_layers[0] = source_layer;
    source_frame.screen_enabled_main = 0x01;

    let mut fallback_frame = ModernFrame::empty();
    fallback_frame.backdrop_color_rgba = [0, 0, 0, 0xff];
    fallback_frame.brightness = 11;
    fallback_frame.cgram_rgba[1] = [0, 160, 80, 0xff];
    let mut fallback_layer = ModernBgLayer::new(0);
    fallback_layer.enabled_main = true;
    fallback_layer.index_tiles.push(ModernIndexTileInstance {
        cell_id: 0,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 0,
        hflip: false,
        vflip: false,
        priority: false,
    });
    fallback_frame.bg_layers[0] = fallback_layer;
    fallback_frame.screen_enabled_main = 0x01;

    let atlas = ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: vec![0u8; 8 * 8 * 4],
        entries: Vec::new(),
        effects: Vec::new(),
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };
    let (variant, stats) = ModernGpuVariantHeadless::new(&atlas)
        .render_rgba_with_live_index_base(
            &source_frame,
            &source_cells,
            &[],
            &fallback_frame,
            &fallback_cells,
            &[],
            "palette_dung_bg_main",
            "palette_main_spr",
        );
    let fallback = ModernGpuHeadless::new().render_rgba(&fallback_frame, &fallback_cells, &[]);

    assert_eq!(stats.stable_draws, 0);
    assert_eq!(stats.fallback_draws, 1);
    assert_eq!(stats.dynamic_palette_draws, 0);
    assert_eq!(stats.missing_variant_draws, 1);
    assert_eq!(stats.stable_preview_draws, 0);
    assert_eq!(stats.stable_effect_draws, 0);
    assert_eq!(stats.dynamic_material_draws, 0);
    assert_eq!(stats.missing_art_draws, 1);
    assert_eq!(stats.unkeyed_fallback_draws, 0);
    assert_eq!(stats.gpu_prefinal_base_frames, 1);
    assert_eq!(stats.cpu_prefinal_composite_frames, 0);
    assert_eq!(variant, fallback);
}

#[test]
fn modern_gpu_variant_headless_mixed_fallback_keeps_compositor_pixels() {
    use crate::modern_frame::{ModernBgLayer, ModernIndexTileInstance};
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::{
        ModernVariantAtlas, TileEffect, VariantAtlasEntry, VariantAtlasKey,
    };

    let mut stable_indices = [0u8; 64];
    stable_indices[0] = 1;
    let mut missing_indices = [0u8; 64];
    missing_indices[0] = 1;
    let source_cells = vec![
        ModernIndexTile {
            id: 0,
            indices: stable_indices,
            source_key: modern_source_key(1, 0, 0),
            hflip: false,
            vflip: false,
        },
        ModernIndexTile {
            id: 1,
            indices: missing_indices,
            source_key: modern_source_key(1, 9, 9),
            hflip: false,
            vflip: false,
        },
    ];
    let fallback_cells = source_cells.clone();

    let mut source_frame = ModernFrame::empty();
    source_frame.backdrop_color_rgba = [0, 0, 0, 0xff];
    let mut source_layer = ModernBgLayer::new(0);
    source_layer.enabled_main = true;
    source_layer.index_tiles.push(ModernIndexTileInstance {
        cell_id: 0,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 2,
        hflip: false,
        vflip: false,
        priority: false,
    });
    source_layer.index_tiles.push(ModernIndexTileInstance {
        cell_id: 1,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 8,
        screen_y: 0,
        palette: 0,
        hflip: false,
        vflip: false,
        priority: false,
    });
    source_frame.bg_layers[0] = source_layer;

    let mut fallback_frame = source_frame.clone();
    fallback_frame.cgram_rgba[1] = [0, 160, 80, 0xff];

    let mut atlas_rgba = vec![0u8; 8 * 8 * 4];
    for px in atlas_rgba.chunks_exact_mut(4) {
        px.copy_from_slice(&[180, 20, 40, 0xff]);
    }
    let atlas = ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: atlas_rgba,
        entries: vec![VariantAtlasEntry {
            id: "bg:kBgGfx:pack0:tile0:3bpp".to_string(),
            key: VariantAtlasKey {
                source_kind: "bg".to_string(),
                asset: "kBgGfx".to_string(),
                pack: 0,
                tile: 0,
                bpp: 3,
                palette: "palette_dung_bg_main".to_string(),
                palette_row: 2,
            },
            rect: [0, 0, 8, 8],
            sha1: "stable".to_string(),
            duplicate_of: None,
            dynamic_policy: "stable".to_string(),
            runtime_material: Some("palette_lut".to_string()),
            runtime_colors_per_row: None,
            source_hflip: false,
            source_vflip: false,
        }],
        effects: vec![TileEffect {
            id: "palette_dung_bg_main:8color:row2".to_string(),
            palette: "palette_dung_bg_main".to_string(),
            palette_row: 2,
            colors_per_row: 8,
            index_to_rgba: vec![
                [0, 0, 0, 0xff],
                [90, 100, 110, 0xff],
                [2, 2, 2, 0xff],
                [3, 3, 3, 0xff],
                [4, 4, 4, 0xff],
                [5, 5, 5, 0xff],
                [6, 6, 6, 0xff],
                [7, 7, 7, 0xff],
            ],
            dynamic_policy: "stable".to_string(),
        }],
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };

    let (variant, stats) = ModernGpuVariantHeadless::new(&atlas)
        .render_rgba_with_live_index_base(
            &source_frame,
            &source_cells,
            &[],
            &fallback_frame,
            &fallback_cells,
            &[],
            "palette_dung_bg_main",
            "palette_main_spr",
        );
    let fallback = ModernGpuHeadless::new().render_rgba(&fallback_frame, &fallback_cells, &[]);

    assert_eq!(stats.stable_draws, 0);
    assert_eq!(stats.effect_draws, 1);
    assert_eq!(stats.fallback_draws, 1);
    assert_eq!(stats.dynamic_palette_draws, 0);
    assert_eq!(stats.missing_variant_draws, 1);
    assert_eq!(stats.stable_preview_draws, 0);
    assert_eq!(stats.stable_effect_draws, 0);
    assert_eq!(stats.dynamic_material_draws, 1);
    assert_eq!(stats.missing_art_draws, 1);
    assert_eq!(stats.unkeyed_fallback_draws, 0);
    assert_eq!(&variant[0..4], &fallback[0..4]);
    let missing_offset = 8 * 4;
    assert_eq!(
        &variant[missing_offset..missing_offset + 4],
        &fallback[missing_offset..missing_offset + 4]
    );
}

#[test]
fn mixed_variant_overlay_selects_only_cgram_matching_disjoint_effect_bg_packets() {
    use crate::modern_frame::{ModernBgLayer, ModernIndexTileInstance};
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::{
        ModernVariantAtlas, TileEffect, VariantAtlasEntry, VariantAtlasKey,
    };

    let mut stable_indices = [0u8; 64];
    stable_indices[0] = 1;
    let mut fallback_indices = [0u8; 64];
    fallback_indices[0] = 1;
    let bg_cells = vec![
        ModernIndexTile {
            id: 0,
            indices: stable_indices,
            source_key: modern_source_key(1, 0, 0),
            hflip: false,
            vflip: false,
        },
        ModernIndexTile {
            id: 1,
            indices: fallback_indices,
            source_key: modern_source_key(1, 9, 9),
            hflip: false,
            vflip: false,
        },
        ModernIndexTile {
            id: 2,
            indices: stable_indices,
            source_key: modern_source_key(1, 0, 1),
            hflip: false,
            vflip: false,
        },
    ];

    let mut frame = ModernFrame::empty();
    frame.cgram_rgba[33] = [90, 100, 110, 0xff];
    frame.cgram_rgba[49] = [12, 34, 56, 0xff];
    let mut layer = ModernBgLayer::new(0);
    layer.enabled_main = true;
    layer.index_tiles.push(ModernIndexTileInstance {
        cell_id: 0,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 2,
        hflip: false,
        vflip: false,
        priority: false,
    });
    layer.index_tiles.push(ModernIndexTileInstance {
        cell_id: 1,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 16,
        screen_y: 0,
        palette: 0,
        hflip: false,
        vflip: false,
        priority: false,
    });
    layer.index_tiles.push(ModernIndexTileInstance {
        cell_id: 2,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 16,
        screen_y: 0,
        palette: 3,
        hflip: false,
        vflip: false,
        priority: false,
    });
    frame.bg_layers[0] = layer;

    let atlas = ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: vec![0u8; 8 * 8 * 4],
        entries: vec![
            VariantAtlasEntry {
                id: "bg:kBgGfx:pack0:tile0:3bpp".to_string(),
                key: VariantAtlasKey {
                    source_kind: "bg".to_string(),
                    asset: "kBgGfx".to_string(),
                    pack: 0,
                    tile: 0,
                    bpp: 3,
                    palette: "palette_dung_bg_main".to_string(),
                    palette_row: 2,
                },
                rect: [0, 0, 8, 8],
                sha1: "stable".to_string(),
                duplicate_of: None,
                dynamic_policy: "stable".to_string(),
                runtime_material: Some("palette_lut".to_string()),
                runtime_colors_per_row: None,
                source_hflip: false,
                source_vflip: false,
            },
            VariantAtlasEntry {
                id: "bg:kBgGfx:pack0:tile1:3bpp".to_string(),
                key: VariantAtlasKey {
                    source_kind: "bg".to_string(),
                    asset: "kBgGfx".to_string(),
                    pack: 0,
                    tile: 1,
                    bpp: 3,
                    palette: "palette_dung_bg_main".to_string(),
                    palette_row: 3,
                },
                rect: [0, 0, 8, 8],
                sha1: "stable2".to_string(),
                duplicate_of: None,
                dynamic_policy: "stable".to_string(),
                runtime_material: Some("palette_lut".to_string()),
                runtime_colors_per_row: None,
                source_hflip: false,
                source_vflip: false,
            },
        ],
        effects: vec![
            TileEffect {
                id: "palette_dung_bg_main:8color:row2".to_string(),
                palette: "palette_dung_bg_main".to_string(),
                palette_row: 2,
                colors_per_row: 8,
                index_to_rgba: vec![
                    [0, 0, 0, 0xff],
                    [90, 100, 110, 0xff],
                    [2, 2, 2, 0xff],
                    [3, 3, 3, 0xff],
                    [4, 4, 4, 0xff],
                    [5, 5, 5, 0xff],
                    [6, 6, 6, 0xff],
                    [7, 7, 7, 0xff],
                ],
                dynamic_policy: "stable".to_string(),
            },
            TileEffect {
                id: "palette_dung_bg_main:8color:row3".to_string(),
                palette: "palette_dung_bg_main".to_string(),
                palette_row: 3,
                colors_per_row: 8,
                index_to_rgba: vec![[90, 100, 110, 0xff]; 8],
                dynamic_policy: "stable".to_string(),
            },
        ],
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };
    let plan = crate::modern_variant_draw::compile_variant_draws(
        &frame,
        &bg_cells,
        &[],
        &atlas,
        "palette_dung_bg_main",
        "palette_main_spr",
    );

    let selection = mixed_variant_overlay_bg_packets(&frame, &plan);

    assert_eq!(selection.effects.static_bg_len(), 1);
    assert_eq!(selection.effects.static_bg_packets()[0].inst.cell_id, 0);
    assert_eq!(selection.candidates, 2);
    assert_eq!(selection.reject_complex_frame, 0);
    assert_eq!(selection.reject_cgram_mismatch, 0);
    assert_eq!(selection.reject_overlap, 1);

    let prefinal_packets = MixedVariantPrefinalPackets::from_all_overlay(&selection, &plan);
    assert_eq!(prefinal_packets.static_bg_len(), 1);
    assert_eq!(prefinal_packets.live_cgram_bg_len(), 0);
    assert_eq!(prefinal_packets.sprites.len(), 0);
    assert_eq!(prefinal_packets.bg_len(), 1);

    let prefinal_selection = mixed_variant_prefinal_bg_packets(&frame, &plan);
    let render_prefinal_packets =
        MixedVariantPrefinalPackets::from_overlay(&frame, &prefinal_selection, &plan);
    assert_eq!(
        render_prefinal_packets.bg_len(),
        0,
        "the headless render path only records selected BG packets that need prefinal color math"
    );

    let (_rgba, stats) = ModernGpuVariantHeadless::new(&atlas)
        .render_rgba_with_live_index_base(
            &frame,
            &bg_cells,
            &[],
            &frame,
            &bg_cells,
            &[],
            "palette_dung_bg_main",
            "palette_main_spr",
        );

    assert_eq!(stats.mixed_overlay_bg_effect_draws, 0);
    assert_eq!(stats.mixed_overlay_bg_effect_candidates, 2);
    assert_eq!(stats.mixed_overlay_bg_effect_reject_complex_frame, 0);
    assert_eq!(stats.mixed_overlay_bg_effect_reject_cgram_mismatch, 0);
    assert_eq!(stats.mixed_overlay_bg_effect_reject_overlap, 0);
}

#[test]
fn prefinal_bg_overlay_only_recolors_the_winning_layer() {
    use crate::modern_frame::{ModernFrame, ModernIndexTileInstance};
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_software::ModernCompositedScreens;
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::{
        TileEffect, VariantAtlasDraw, VariantAtlasEntry, VariantAtlasKey,
    };
    use crate::modern_variant_draw::VariantBgDrawPacket;

    let mut indices = [0u8; 64];
    indices[0] = 1;
    let cell = ModernIndexTile {
        id: 0,
        indices,
        source_key: modern_source_key(1, 0, 0),
        hflip: false,
        vflip: false,
    };
    let inst = ModernIndexTileInstance {
        cell_id: 0,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 0,
        hflip: false,
        vflip: false,
        priority: false,
    };
    let entry = VariantAtlasEntry {
        id: "bg:kBgGfx:pack0:tile0:3bpp".to_string(),
        key: VariantAtlasKey {
            source_kind: "bg".to_string(),
            asset: "kBgGfx".to_string(),
            pack: 0,
            tile: 0,
            bpp: 3,
            palette: "palette_dung_bg_main".to_string(),
            palette_row: 0,
        },
        rect: [0, 0, 8, 8],
        sha1: "stable".to_string(),
        duplicate_of: None,
        dynamic_policy: "stable".to_string(),
        runtime_material: Some("palette_lut".to_string()),
        runtime_colors_per_row: None,
        source_hflip: false,
        source_vflip: false,
    };
    let effect = TileEffect {
        id: "palette_dung_bg_main:8color:row0".to_string(),
        palette: "palette_dung_bg_main".to_string(),
        palette_row: 0,
        colors_per_row: 8,
        index_to_rgba: vec![[0, 0, 0, 0xff], [248, 0, 0, 0xff]],
        dynamic_policy: "stable".to_string(),
    };
    let packet = VariantBgDrawPacket {
        layer_index: 0,
        cell: &cell,
        inst: &inst,
        key: None,
        draw: VariantAtlasDraw::MaterialEffect {
            entry: &entry,
            effect: &effect,
        },
    };
    let frame = ModernFrame::empty();
    let original = pack_variant_prefinal_pixel([0, 0, 248, 0xff], 2);
    let replacement = pack_variant_prefinal_pixel([248, 0, 0, 0xff], 0);
    let mut screens = ModernCompositedScreens {
        width: 256,
        scale: 1,
        main: vec![original; 256 * 224],
    };

    overlay_mixed_variant_bg_packets_on_main_screen(
        &mut screens,
        &frame,
        &MixedVariantPrefinalPackets {
            bg: vec![MixedVariantPrefinalBgPacket {
                material: PrefinalBgMaterial::StaticEffect,
                packet: packet.clone(),
            }],
            sprites: Vec::new(),
        },
    );

    assert_eq!(screens.main[0], original);
    screens.main[0] = pack_variant_prefinal_pixel([0, 0, 248, 0xff], 0);
    overlay_mixed_variant_bg_packets_on_main_screen(
        &mut screens,
        &frame,
        &MixedVariantPrefinalPackets {
            bg: vec![MixedVariantPrefinalBgPacket {
                material: PrefinalBgMaterial::StaticEffect,
                packet: packet.clone(),
            }],
            sprites: Vec::new(),
        },
    );

    assert_eq!(screens.main[0], replacement);
}

#[test]
fn prefinal_overlay_data_words_preserve_material_packet_sources() {
    use crate::modern_frame::{ModernFrame, ModernIndexTileInstance};
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::{
        TileEffect, VariantAtlasDraw, VariantAtlasEntry, VariantAtlasKey,
    };
    use crate::modern_variant_draw::VariantBgDrawPacket;

    fn entry(id: &str, row: u8) -> VariantAtlasEntry {
        VariantAtlasEntry {
            id: id.to_string(),
            key: VariantAtlasKey {
                source_kind: "bg".to_string(),
                asset: "kBgGfx".to_string(),
                pack: 0,
                tile: u16::from(row),
                bpp: 3,
                palette: "palette_dung_bg_main".to_string(),
                palette_row: row,
            },
            rect: [0, 0, 8, 8],
            sha1: id.to_string(),
            duplicate_of: None,
            dynamic_policy: "stable".to_string(),
            runtime_material: Some("palette_lut".to_string()),
            runtime_colors_per_row: None,
            source_hflip: false,
            source_vflip: false,
        }
    }

    fn effect(id: &str, row: u8, rgba: [u8; 4]) -> TileEffect {
        TileEffect {
            id: id.to_string(),
            palette: "palette_dung_bg_main".to_string(),
            palette_row: row,
            colors_per_row: 8,
            index_to_rgba: vec![[0, 0, 0, 0xff], rgba],
            dynamic_policy: "stable".to_string(),
        }
    }

    let mut static_indices = [0u8; 64];
    static_indices[0] = 1;
    let static_cell = ModernIndexTile {
        id: 0,
        indices: static_indices,
        source_key: modern_source_key(1, 0, 0),
        hflip: false,
        vflip: false,
    };
    let static_inst = ModernIndexTileInstance {
        cell_id: 0,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 0,
        hflip: false,
        vflip: false,
        priority: false,
    };
    let static_entry = entry("static-bg", 0);
    let static_effect = effect("static-effect", 0, [248, 0, 0, 0xff]);
    let static_packet = VariantBgDrawPacket {
        layer_index: 0,
        cell: &static_cell,
        inst: &static_inst,
        key: None,
        draw: VariantAtlasDraw::MaterialEffect {
            entry: &static_entry,
            effect: &static_effect,
        },
    };

    let mut live_indices = [0u8; 64];
    live_indices[0] = 1;
    let live_cell = ModernIndexTile {
        id: 1,
        indices: live_indices,
        source_key: modern_source_key(1, 0, 1),
        hflip: false,
        vflip: false,
    };
    let live_inst = ModernIndexTileInstance {
        cell_id: 1,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 8,
        screen_y: 0,
        palette: 1,
        hflip: false,
        vflip: false,
        priority: false,
    };
    let live_entry = entry("live-bg", 1);
    let live_effect = effect("live-effect", 1, [0, 0, 248, 0xff]);
    let live_packet = VariantBgDrawPacket {
        layer_index: 1,
        cell: &live_cell,
        inst: &live_inst,
        key: None,
        draw: VariantAtlasDraw::MaterialEffect {
            entry: &live_entry,
            effect: &live_effect,
        },
    };

    let mut frame = ModernFrame::empty();
    frame.cgram_rgba[17] = [0, 248, 0, 0xff];
    let packets = MixedVariantPrefinalPackets {
        bg: vec![
            MixedVariantPrefinalBgPacket {
                material: PrefinalBgMaterial::StaticEffect,
                packet: static_packet,
            },
            MixedVariantPrefinalBgPacket {
                material: PrefinalBgMaterial::LiveCgram,
                packet: live_packet,
            },
        ],
        sprites: Vec::new(),
    };

    let atlas = crate::modern_variant_atlas::ModernVariantAtlas {
        width: 1,
        height: 1,
        rgba: vec![0u8; 4],
        entries: Vec::new(),
        effects: Vec::new(),
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };
    let (data_words, params) = modern_prefinal_overlay_data_words(&atlas, &frame, &packets);

    assert_eq!(params[1], 2);
    assert_eq!(params[2], 0);
    assert_eq!(params[4], 128);
    assert_eq!(params[5], 144);
    assert_eq!(params[6], 145);
    assert_eq!(
        data_words[0],
        pack_variant_prefinal_pixel([248, 0, 0, 0xff], 0)
    );
    assert_eq!(data_words[1], 0xffffffff,);
    assert_eq!(
        data_words[64],
        pack_variant_prefinal_pixel([0, 248, 0, 0xff], 1)
    );
    assert_eq!(
        &data_words[params[4] as usize..params[4] as usize + 8],
        &[0, 0, 5, 0, 0, 0, 0, 0]
    );
    assert_eq!(
        &data_words[params[4] as usize + 8..params[4] as usize + 16],
        &[8, 0, 4, 64, 1, 0, 0, 0]
    );
    assert_eq!(data_words[params[5] as usize], 0);
}

#[test]
fn mixed_variant_overlay_allows_subscreen_when_color_math_cannot_change_packet() {
    use crate::modern_frame::{ModernBgLayer, ModernIndexTileInstance};
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::{
        ModernVariantAtlas, TileEffect, VariantAtlasEntry, VariantAtlasKey,
    };

    let mut stable_indices = [0u8; 64];
    stable_indices[0] = 1;
    let bg_cells = vec![ModernIndexTile {
        id: 0,
        indices: stable_indices,
        source_key: modern_source_key(1, 0, 0),
        hflip: false,
        vflip: false,
    }];

    let mut frame = ModernFrame::empty();
    frame.screen_enabled_sub = 0x02;
    frame.cgram_rgba[33] = [90, 100, 110, 0xff];
    let mut layer = ModernBgLayer::new(0);
    layer.enabled_main = true;
    layer.index_tiles.push(ModernIndexTileInstance {
        cell_id: 0,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 2,
        hflip: false,
        vflip: false,
        priority: false,
    });
    frame.bg_layers[0] = layer;

    let atlas = ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: vec![0u8; 8 * 8 * 4],
        entries: vec![VariantAtlasEntry {
            id: "bg:kBgGfx:pack0:tile0:3bpp".to_string(),
            key: VariantAtlasKey {
                source_kind: "bg".to_string(),
                asset: "kBgGfx".to_string(),
                pack: 0,
                tile: 0,
                bpp: 3,
                palette: "palette_dung_bg_main".to_string(),
                palette_row: 2,
            },
            rect: [0, 0, 8, 8],
            sha1: "stable".to_string(),
            duplicate_of: None,
            dynamic_policy: "stable".to_string(),
            runtime_material: Some("palette_lut".to_string()),
            runtime_colors_per_row: None,
            source_hflip: false,
            source_vflip: false,
        }],
        effects: vec![TileEffect {
            id: "palette_dung_bg_main:8color:row2".to_string(),
            palette: "palette_dung_bg_main".to_string(),
            palette_row: 2,
            colors_per_row: 8,
            index_to_rgba: vec![
                [0, 0, 0, 0xff],
                [90, 100, 110, 0xff],
                [2, 2, 2, 0xff],
                [3, 3, 3, 0xff],
                [4, 4, 4, 0xff],
                [5, 5, 5, 0xff],
                [6, 6, 6, 0xff],
                [7, 7, 7, 0xff],
            ],
            dynamic_policy: "stable".to_string(),
        }],
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };
    let plan = crate::modern_variant_draw::compile_variant_draws(
        &frame,
        &bg_cells,
        &[],
        &atlas,
        "palette_dung_bg_main",
        "palette_main_spr",
    );

    let selection = mixed_variant_overlay_bg_packets(&frame, &plan);

    assert_eq!(selection.effects.static_bg_len(), 1);
    assert_eq!(selection.candidates, 1);
    assert_eq!(selection.reject_complex_frame, 0);
    assert_eq!(selection.reject_cgram_mismatch, 0);
    assert_eq!(selection.reject_overlap, 0);
}

#[test]
fn mixed_variant_overlay_counts_brightness_complex_rejects() {
    use crate::modern_frame::{ModernBgLayer, ModernIndexTileInstance};
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::{
        ModernVariantAtlas, TileEffect, VariantAtlasEntry, VariantAtlasKey,
    };

    let mut stable_indices = [0u8; 64];
    stable_indices[0] = 1;
    let bg_cells = vec![ModernIndexTile {
        id: 0,
        indices: stable_indices,
        source_key: modern_source_key(1, 0, 0),
        hflip: false,
        vflip: false,
    }];

    let mut frame = ModernFrame::empty();
    frame.brightness = 14;
    frame.cgram_rgba[33] = [90, 100, 110, 0xff];
    let mut layer = ModernBgLayer::new(0);
    layer.enabled_main = true;
    layer.index_tiles.push(ModernIndexTileInstance {
        cell_id: 0,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 2,
        hflip: false,
        vflip: false,
        priority: false,
    });
    frame.bg_layers[0] = layer;

    let atlas = ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: vec![0u8; 8 * 8 * 4],
        entries: vec![VariantAtlasEntry {
            id: "bg:kBgGfx:pack0:tile0:3bpp".to_string(),
            key: VariantAtlasKey {
                source_kind: "bg".to_string(),
                asset: "kBgGfx".to_string(),
                pack: 0,
                tile: 0,
                bpp: 3,
                palette: "palette_dung_bg_main".to_string(),
                palette_row: 2,
            },
            rect: [0, 0, 8, 8],
            sha1: "stable".to_string(),
            duplicate_of: None,
            dynamic_policy: "stable".to_string(),
            runtime_material: Some("palette_lut".to_string()),
            runtime_colors_per_row: None,
            source_hflip: false,
            source_vflip: false,
        }],
        effects: vec![TileEffect {
            id: "palette_dung_bg_main:8color:row2".to_string(),
            palette: "palette_dung_bg_main".to_string(),
            palette_row: 2,
            colors_per_row: 8,
            index_to_rgba: vec![
                [0, 0, 0, 0xff],
                [90, 100, 110, 0xff],
                [2, 2, 2, 0xff],
                [3, 3, 3, 0xff],
                [4, 4, 4, 0xff],
                [5, 5, 5, 0xff],
                [6, 6, 6, 0xff],
                [7, 7, 7, 0xff],
            ],
            dynamic_policy: "stable".to_string(),
        }],
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };
    let plan = crate::modern_variant_draw::compile_variant_draws(
        &frame,
        &bg_cells,
        &[],
        &atlas,
        "palette_dung_bg_main",
        "palette_main_spr",
    );

    let selection = mixed_variant_overlay_bg_packets(&frame, &plan);

    assert_eq!(selection.effects.static_bg_len(), 0);
    assert_eq!(selection.effects.live_cgram_bg_len(), 0);
    assert_eq!(selection.candidates, 1);
    assert_eq!(selection.reject_complex_frame, 1);
    assert_eq!(selection.reject_complex_brightness, 1);
}

#[test]
fn mixed_variant_overlay_counts_fixed_color_math_rejects() {
    use crate::modern_frame::{ModernBgLayer, ModernIndexTileInstance};
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::{
        ModernVariantAtlas, TileEffect, VariantAtlasEntry, VariantAtlasKey,
    };

    let mut stable_indices = [0u8; 64];
    stable_indices[0] = 1;
    let bg_cells = vec![ModernIndexTile {
        id: 0,
        indices: stable_indices,
        source_key: modern_source_key(1, 0, 0),
        hflip: false,
        vflip: false,
    }];

    let mut frame = ModernFrame::empty();
    frame.cgram_rgba[33] = [90, 100, 110, 0xff];
    frame.math_enabled = 0x01;
    frame.fixed_color_r = 1;
    let mut layer = ModernBgLayer::new(0);
    layer.enabled_main = true;
    layer.index_tiles.push(ModernIndexTileInstance {
        cell_id: 0,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 2,
        hflip: false,
        vflip: false,
        priority: false,
    });
    frame.bg_layers[0] = layer;

    let atlas = ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: vec![0u8; 8 * 8 * 4],
        entries: vec![VariantAtlasEntry {
            id: "bg:kBgGfx:pack0:tile0:3bpp".to_string(),
            key: VariantAtlasKey {
                source_kind: "bg".to_string(),
                asset: "kBgGfx".to_string(),
                pack: 0,
                tile: 0,
                bpp: 3,
                palette: "palette_dung_bg_main".to_string(),
                palette_row: 2,
            },
            rect: [0, 0, 8, 8],
            sha1: "stable".to_string(),
            duplicate_of: None,
            dynamic_policy: "stable".to_string(),
            runtime_material: Some("palette_lut".to_string()),
            runtime_colors_per_row: None,
            source_hflip: false,
            source_vflip: false,
        }],
        effects: vec![TileEffect {
            id: "palette_dung_bg_main:8color:row2".to_string(),
            palette: "palette_dung_bg_main".to_string(),
            palette_row: 2,
            colors_per_row: 8,
            index_to_rgba: vec![
                [0, 0, 0, 0xff],
                [90, 100, 110, 0xff],
                [2, 2, 2, 0xff],
                [3, 3, 3, 0xff],
                [4, 4, 4, 0xff],
                [5, 5, 5, 0xff],
                [6, 6, 6, 0xff],
                [7, 7, 7, 0xff],
            ],
            dynamic_policy: "stable".to_string(),
        }],
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };
    let plan = crate::modern_variant_draw::compile_variant_draws(
        &frame,
        &bg_cells,
        &[],
        &atlas,
        "palette_dung_bg_main",
        "palette_main_spr",
    );

    let selection = mixed_variant_overlay_bg_packets(&frame, &plan);

    assert_eq!(selection.reject_complex_frame, 1);
    assert_eq!(selection.reject_complex_color_math, 1);
    assert_eq!(selection.reject_complex_color_math_fixed_color, 1);
}

#[test]
fn mixed_variant_overlay_selects_live_cgram_when_static_effect_differs() {
    use crate::modern_frame::{ModernBgLayer, ModernIndexTileInstance};
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::{
        ModernVariantAtlas, TileEffect, VariantAtlasEntry, VariantAtlasKey,
    };

    let mut stable_indices = [0u8; 64];
    stable_indices[0] = 1;
    let bg_cells = vec![ModernIndexTile {
        id: 0,
        indices: stable_indices,
        source_key: modern_source_key(1, 0, 0),
        hflip: false,
        vflip: false,
    }];

    let mut frame = ModernFrame::empty();
    frame.screen_enabled_sub = 0x02;
    frame.cgram_rgba[33] = [90, 100, 110, 0xff];
    let mut layer = ModernBgLayer::new(0);
    layer.enabled_main = true;
    layer.index_tiles.push(ModernIndexTileInstance {
        cell_id: 0,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 2,
        hflip: false,
        vflip: false,
        priority: false,
    });
    frame.bg_layers[0] = layer;

    let atlas = ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: vec![0u8; 8 * 8 * 4],
        entries: vec![VariantAtlasEntry {
            id: "bg:kBgGfx:pack0:tile0:3bpp".to_string(),
            key: VariantAtlasKey {
                source_kind: "bg".to_string(),
                asset: "kBgGfx".to_string(),
                pack: 0,
                tile: 0,
                bpp: 3,
                palette: "palette_dung_bg_main".to_string(),
                palette_row: 2,
            },
            rect: [0, 0, 8, 8],
            sha1: "stable".to_string(),
            duplicate_of: None,
            dynamic_policy: "stable".to_string(),
            runtime_material: Some("palette_lut".to_string()),
            runtime_colors_per_row: None,
            source_hflip: false,
            source_vflip: false,
        }],
        effects: vec![TileEffect {
            id: "palette_dung_bg_main:8color:row2".to_string(),
            palette: "palette_dung_bg_main".to_string(),
            palette_row: 2,
            colors_per_row: 8,
            index_to_rgba: vec![[12, 34, 56, 0xff]; 8],
            dynamic_policy: "stable".to_string(),
        }],
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };
    let plan = crate::modern_variant_draw::compile_variant_draws(
        &frame,
        &bg_cells,
        &[],
        &atlas,
        "palette_dung_bg_main",
        "palette_main_spr",
    );

    let selection = mixed_variant_overlay_bg_packets(&frame, &plan);

    assert_eq!(selection.effects.static_bg_len(), 0);
    assert_eq!(selection.effects.live_cgram_bg_len(), 1);
    assert_eq!(
        bg_effect_runtime_material_name(&frame, &plan.bg[0]),
        "live_cgram"
    );
    assert_eq!(selection.candidates, 1);
    assert_eq!(selection.reject_complex_frame, 0);
    assert_eq!(selection.reject_cgram_mismatch, 0);
    assert_eq!(selection.reject_overlap, 0);
}

#[test]
fn mixed_variant_overlay_allows_rect_overlap_when_opaque_pixels_do_not_overlap() {
    use crate::modern_frame::{ModernBgLayer, ModernIndexTileInstance};
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::{
        ModernVariantAtlas, TileEffect, VariantAtlasEntry, VariantAtlasKey,
    };

    let mut stable_indices = [0u8; 64];
    stable_indices[0] = 1;
    let mut neighbor_indices = [0u8; 64];
    neighbor_indices[7] = 1;
    let bg_cells = vec![
        ModernIndexTile {
            id: 0,
            indices: stable_indices,
            source_key: modern_source_key(1, 0, 0),
            hflip: false,
            vflip: false,
        },
        ModernIndexTile {
            id: 1,
            indices: neighbor_indices,
            source_key: modern_source_key(1, 9, 9),
            hflip: false,
            vflip: false,
        },
    ];

    let mut frame = ModernFrame::empty();
    frame.cgram_rgba[33] = [90, 100, 110, 0xff];
    let mut layer = ModernBgLayer::new(0);
    layer.enabled_main = true;
    layer.index_tiles.push(ModernIndexTileInstance {
        cell_id: 0,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 2,
        hflip: false,
        vflip: false,
        priority: false,
    });
    layer.index_tiles.push(ModernIndexTileInstance {
        cell_id: 1,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 1,
        screen_y: 0,
        palette: 0,
        hflip: false,
        vflip: false,
        priority: false,
    });
    frame.bg_layers[0] = layer;

    let atlas = ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: vec![0u8; 8 * 8 * 4],
        entries: vec![VariantAtlasEntry {
            id: "bg:kBgGfx:pack0:tile0:3bpp".to_string(),
            key: VariantAtlasKey {
                source_kind: "bg".to_string(),
                asset: "kBgGfx".to_string(),
                pack: 0,
                tile: 0,
                bpp: 3,
                palette: "palette_dung_bg_main".to_string(),
                palette_row: 2,
            },
            rect: [0, 0, 8, 8],
            sha1: "stable".to_string(),
            duplicate_of: None,
            dynamic_policy: "stable".to_string(),
            runtime_material: Some("palette_lut".to_string()),
            runtime_colors_per_row: None,
            source_hflip: false,
            source_vflip: false,
        }],
        effects: vec![TileEffect {
            id: "palette_dung_bg_main:8color:row2".to_string(),
            palette: "palette_dung_bg_main".to_string(),
            palette_row: 2,
            colors_per_row: 8,
            index_to_rgba: vec![
                [0, 0, 0, 0xff],
                [90, 100, 110, 0xff],
                [2, 2, 2, 0xff],
                [3, 3, 3, 0xff],
                [4, 4, 4, 0xff],
                [5, 5, 5, 0xff],
                [6, 6, 6, 0xff],
                [7, 7, 7, 0xff],
            ],
            dynamic_policy: "stable".to_string(),
        }],
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };
    let plan = crate::modern_variant_draw::compile_variant_draws(
        &frame,
        &bg_cells,
        &[],
        &atlas,
        "palette_dung_bg_main",
        "palette_main_spr",
    );

    let selection = mixed_variant_overlay_bg_packets(&frame, &plan);

    assert_eq!(selection.effects.static_bg_len(), 1);
    assert_eq!(selection.candidates, 1);
    assert_eq!(selection.reject_overlap, 0);
}

#[test]
fn modern_gpu_variant_headless_unkeyed_tiles_are_live_index_not_missing() {
    use crate::modern_frame::{ModernBgLayer, ModernIndexTileInstance};
    use crate::modern_hd_overrides::NO_SOURCE_KEY;
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_variant_atlas::ModernVariantAtlas;

    let mut indices = [0u8; 64];
    indices[0] = 1;
    let cells = vec![ModernIndexTile {
        id: 0,
        indices,
        source_key: NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    }];

    let mut frame = ModernFrame::empty();
    frame.backdrop_color_rgba = [0, 0, 0, 0xff];
    frame.cgram_rgba[1] = [40, 80, 120, 0xff];
    let mut layer = ModernBgLayer::new(0);
    layer.enabled_main = true;
    layer.index_tiles.push(ModernIndexTileInstance {
        cell_id: 0,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 0,
        hflip: false,
        vflip: false,
        priority: false,
    });
    frame.bg_layers[0] = layer;

    let atlas = ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: vec![0u8; 8 * 8 * 4],
        entries: Vec::new(),
        effects: Vec::new(),
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };
    let (_variant, stats) = ModernGpuVariantHeadless::new(&atlas).render_rgba(
        &frame,
        &cells,
        &[],
        "palette_dung_bg_main",
        "palette_main_spr",
    );

    assert_eq!(stats.stable_draws, 0);
    assert_eq!(stats.fallback_draws, 0);
    assert_eq!(stats.live_index_draws, 1);
    assert_eq!(stats.live_index_bg_draws, 1);
    assert_eq!(stats.live_index_bg12_draws, 1);
    assert_eq!(stats.live_index_bg3_draws, 0);
    assert_eq!(stats.live_index_sprite_draws, 0);
    assert_eq!(stats.dynamic_palette_draws, 0);
    assert_eq!(stats.missing_variant_draws, 0);
    assert_eq!(stats.stable_preview_draws, 0);
    assert_eq!(stats.stable_effect_draws, 0);
    assert_eq!(stats.dynamic_material_draws, 0);
    assert_eq!(stats.missing_art_draws, 0);
    assert_eq!(stats.unkeyed_fallback_draws, 1);
    assert_eq!(stats.gpu_prefinal_base_frames, 1);
    assert_eq!(stats.gpu_screen_builder_frames, 1);
    assert_eq!(stats.cpu_prefinal_composite_frames, 0);
}

#[test]
fn modern_gpu_variant_headless_builds_prefinal_main_obj_sub_bg_on_gpu() {
    use crate::modern_frame::{
        ModernBgLayer, ModernIndexSpriteInstance, ModernIndexTileInstance,
    };
    use crate::modern_hd_overrides::NO_SOURCE_KEY;
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::ModernVariantAtlas;

    let mut bg_indices = [0u8; 64];
    bg_indices[0] = 1;
    let bg_cells = vec![ModernIndexTile {
        id: 0,
        indices: bg_indices,
        source_key: modern_source_key(1, 0, 0),
        hflip: false,
        vflip: false,
    }];
    let mut sprite_indices = [0u8; 64];
    sprite_indices[0] = 1;
    let sprite_cells = vec![ModernIndexTile {
        id: 0,
        indices: sprite_indices,
        source_key: NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    }];

    let mut frame = ModernFrame::empty();
    frame.screen_enabled_main = 0x10;
    frame.screen_enabled_sub = 0x01;
    frame.math_enabled = 0x10;
    frame.add_subscreen = true;
    frame.cgram_rgba[1] = [0, 80, 0, 0xff];
    frame.cgram_rgba[0x80 + 4 * 16 + 1] = [80, 0, 0, 0xff];

    let mut sub_layer = ModernBgLayer::new(0);
    sub_layer.enabled_sub = true;
    sub_layer.scroll_x = 1;
    sub_layer.index_tiles.push(ModernIndexTileInstance {
        cell_id: 0,
        source_key: NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 0,
        hflip: false,
        vflip: false,
        priority: false,
    });
    frame.bg_layers[0] = sub_layer;
    frame.bg_scroll_scanlines =
        vec![[[0u16; 2]; 4]; usize::from(crate::modern_frame::MODERN_FRAME_HEIGHT)];
    for row in &mut frame.bg_scroll_scanlines {
        row[0] = [1, 0];
    }
    frame.index_sprites.push(ModernIndexSpriteInstance {
        cell_id: 0,
        screen_x: 0,
        screen_y: 0,
        palette: 4,
        priority: 3,
        hflip: false,
        vflip: false,
        row_mask: 0xff,
    });

    let atlas = ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: vec![0u8; 8 * 8 * 4],
        entries: Vec::new(),
        effects: Vec::new(),
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };
    let (variant, stats) = ModernGpuVariantHeadless::new(&atlas).render_rgba(
        &frame,
        &bg_cells,
        &sprite_cells,
        "palette_dung_bg_main",
        "palette_main_spr",
    );
    let cpu =
        crate::modern_software::render_modern_frame_full(&frame, &bg_cells, &sprite_cells);

    assert_eq!(stats.gpu_prefinal_base_frames, 1);
    assert_eq!(stats.gpu_screen_builder_frames, 1);
    assert_eq!(stats.cpu_prefinal_composite_frames, 0);
    assert_eq!(variant, cpu);
}

#[test]
fn modern_gpu_variant_headless_short_scroll_table_stays_on_gpu() {
    use crate::modern_frame::{ModernBgLayer, ModernIndexTileInstance};
    use crate::modern_hd_overrides::NO_SOURCE_KEY;
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_variant_atlas::ModernVariantAtlas;

    let indices = [1u8; 64];
    let cells = vec![ModernIndexTile {
        id: 0,
        indices,
        source_key: NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    }];

    let mut frame = ModernFrame::empty();
    frame.screen_enabled_main = 0x01;
    frame.brightness = 15;
    frame.cgram_rgba[1] = [160, 0, 0, 0xff];
    frame.cgram_rgba[16 + 1] = [0, 160, 0, 0xff];

    let mut bg1 = ModernBgLayer::new(0);
    bg1.enabled_main = true;
    bg1.wrap_w = 256;
    bg1.wrap_h = 256;
    bg1.index_tiles.push(ModernIndexTileInstance {
        cell_id: 0,
        source_key: NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 0,
        hflip: false,
        vflip: false,
        priority: false,
    });
    bg1.index_tiles.push(ModernIndexTileInstance {
        cell_id: 0,
        source_key: NO_SOURCE_KEY,
        screen_x: 8,
        screen_y: 0,
        palette: 1,
        hflip: false,
        vflip: false,
        priority: false,
    });
    frame.bg_layers[0] = bg1;
    frame.bg_scroll_scanlines = vec![[[0u16; 2]; 4]];
    frame.bg_scroll_scanlines[0][0] = [8, 0];

    let atlas = ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: vec![0u8; 8 * 8 * 4],
        entries: Vec::new(),
        effects: Vec::new(),
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };
    let (variant, stats) = ModernGpuVariantHeadless::new(&atlas).render_rgba(
        &frame,
        &cells,
        &[],
        "palette_dung_bg_main",
        "palette_main_spr",
    );
    let cpu = crate::modern_software::render_modern_frame_full(&frame, &cells, &[]);

    assert_eq!(stats.gpu_prefinal_base_frames, 1);
    assert_eq!(stats.gpu_screen_builder_frames, 1);
    assert_eq!(stats.cpu_prefinal_composite_frames, 0);
    assert_eq!(variant, cpu);
}

#[test]
fn modern_gpu_variant_headless_mosaic_stays_on_gpu() {
    use crate::modern_frame::{ModernBgLayer, ModernIndexTileInstance};
    use crate::modern_hd_overrides::NO_SOURCE_KEY;
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_variant_atlas::ModernVariantAtlas;

    let mut indices = [0u8; 64];
    for (i, index) in indices.iter_mut().enumerate() {
        *index = (i + 1) as u8;
    }
    let cells = vec![ModernIndexTile {
        id: 0,
        indices,
        source_key: NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    }];

    let mut frame = ModernFrame::empty();
    frame.screen_enabled_main = 0x01;
    frame.brightness = 15;
    frame.mosaic_enabled = 0x01;
    frame.mosaic_size = 4;
    for i in 1..=64usize {
        let k = i as u8;
        frame.cgram_rgba[i] = [(k & 7) << 5, ((k >> 3) & 7) << 5, ((k >> 6) & 3) << 6, 0xff];
    }

    let mut bg1 = ModernBgLayer::new(0);
    bg1.enabled_main = true;
    bg1.index_tiles.push(ModernIndexTileInstance {
        cell_id: 0,
        source_key: NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 0,
        hflip: false,
        vflip: false,
        priority: false,
    });
    frame.bg_layers[0] = bg1;

    let atlas = ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: vec![0u8; 8 * 8 * 4],
        entries: Vec::new(),
        effects: Vec::new(),
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };
    let (variant, stats) = ModernGpuVariantHeadless::new(&atlas).render_rgba(
        &frame,
        &cells,
        &[],
        "palette_dung_bg_main",
        "palette_main_spr",
    );
    let cpu = crate::modern_software::render_modern_frame_full(&frame, &cells, &[]);

    assert_eq!(stats.gpu_prefinal_base_frames, 1);
    assert_eq!(stats.gpu_screen_builder_frames, 1);
    assert_eq!(stats.cpu_prefinal_composite_frames, 0);
    assert_eq!(variant, cpu);
}

#[test]
fn modern_gpu_variant_headless_short_bg_layers_stays_on_gpu() {
    use crate::modern_frame::{ModernBgLayer, ModernIndexTileInstance};
    use crate::modern_hd_overrides::NO_SOURCE_KEY;
    use crate::modern_index_atlas::ModernIndexTile;

    pollster::block_on(async {
        let instance = crate::create_wgpu_instance();
        let (_adapter, device, queue) = crate::create_device_queue(&instance, None).await;
        let compositor =
            ModernGpuCompositor::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);

        let indices = [1u8; 64];
        let cells = vec![ModernIndexTile {
            id: 0,
            indices,
            source_key: NO_SOURCE_KEY,
            hflip: false,
            vflip: false,
        }];

        let mut frame = ModernFrame::empty();
        frame.screen_enabled_main = 0x01;
        frame.brightness = 15;
        frame.cgram_rgba[1] = [160, 0, 0, 0xff];

        let mut bg1 = ModernBgLayer::new(0);
        bg1.enabled_main = true;
        bg1.index_tiles.push(ModernIndexTileInstance {
            cell_id: 0,
            source_key: NO_SOURCE_KEY,
            screen_x: 0,
            screen_y: 0,
            palette: 0,
            hflip: false,
            vflip: false,
            priority: false,
        });
        frame.bg_layers = vec![bg1];
        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("modern_gpu_short_bg_layers_screen_builder_test_target"),
            size: wgpu::Extent3d {
                width: 256,
                height: 224,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::COPY_SRC
                | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        assert!(compositor.render(&device, &queue, &frame, &cells, &[], &target));
    });
}

#[test]
fn modern_gpu_variant_headless_bg4_enabled_stays_on_gpu() {
    use crate::modern_frame::{ModernBgLayer, ModernIndexTileInstance};
    use crate::modern_hd_overrides::NO_SOURCE_KEY;
    use crate::modern_index_atlas::ModernIndexTile;

    pollster::block_on(async {
        let instance = crate::create_wgpu_instance();
        let (_adapter, device, queue) = crate::create_device_queue(&instance, None).await;
        let compositor =
            ModernGpuCompositor::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);

        let indices = [1u8; 64];
        let cells = vec![ModernIndexTile {
            id: 0,
            indices,
            source_key: NO_SOURCE_KEY,
            hflip: false,
            vflip: false,
        }];

        let mut frame = ModernFrame::empty();
        frame.screen_enabled_main = 0x08;
        frame.brightness = 15;
        frame.backdrop_color_rgba = [24, 32, 40, 0xff];
        frame.cgram_rgba[1] = [160, 0, 0, 0xff];

        let mut bg4 = ModernBgLayer::new(3);
        bg4.enabled_main = true;
        bg4.index_tiles.push(ModernIndexTileInstance {
            cell_id: 0,
            source_key: NO_SOURCE_KEY,
            screen_x: 0,
            screen_y: 0,
            palette: 0,
            hflip: false,
            vflip: false,
            priority: false,
        });
        frame.bg_layers[3] = bg4;
        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("modern_gpu_bg4_screen_builder_test_target"),
            size: wgpu::Extent3d {
                width: 256,
                height: 224,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::COPY_SRC
                | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        assert!(compositor.render(&device, &queue, &frame, &cells, &[], &target));
    });
}

#[test]
fn modern_gpu_variant_headless_forced_blank_fallback_stays_direct_gpu() {
    use crate::modern_frame::{ModernBgLayer, ModernIndexTileInstance};
    use crate::modern_hd_overrides::NO_SOURCE_KEY;
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_variant_atlas::ModernVariantAtlas;

    let mut indices = [0u8; 64];
    indices[0] = 1;
    let cells = vec![ModernIndexTile {
        id: 0,
        indices,
        source_key: NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    }];

    let mut source_frame = ModernFrame::empty();
    source_frame.cgram_rgba[1] = [248, 248, 248, 0xff];
    let mut layer = ModernBgLayer::new(0);
    layer.enabled_main = true;
    layer.index_tiles.push(ModernIndexTileInstance {
        cell_id: 0,
        source_key: NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 0,
        hflip: false,
        vflip: false,
        priority: false,
    });
    source_frame.bg_layers[0] = layer;
    source_frame.screen_enabled_main = 0x01;

    let mut fallback_frame = source_frame.clone();
    fallback_frame.forced_blank = true;

    let atlas = ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: vec![0u8; 8 * 8 * 4],
        entries: Vec::new(),
        effects: Vec::new(),
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };
    let (variant, stats) = ModernGpuVariantHeadless::new(&atlas)
        .render_rgba_with_live_index_base(
            &source_frame,
            &cells,
            &[],
            &fallback_frame,
            &cells,
            &[],
            "palette_dung_bg_main",
            "palette_main_spr",
        );

    assert_eq!(stats.fallback_draws, 0);
    assert_eq!(stats.live_index_draws, 1);
    assert_eq!(stats.live_index_bg_draws, 1);
    assert_eq!(stats.live_index_bg12_draws, 1);
    assert_eq!(stats.live_index_bg3_draws, 0);
    assert_eq!(stats.live_index_sprite_draws, 0);
    assert_eq!(stats.gpu_prefinal_base_frames, 1);
    assert_eq!(stats.cpu_prefinal_composite_frames, 0);
    assert_eq!(&variant[0..4], &[0, 0, 0, 0xff]);
}

#[test]
fn modern_gpu_variant_headless_nonoverlapping_bg_layers_stay_direct_gpu() {
    use crate::modern_frame::{ModernBgLayer, ModernIndexTileInstance};
    use crate::modern_hd_overrides::NO_SOURCE_KEY;
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_variant_atlas::ModernVariantAtlas;

    let mut indices = [0u8; 64];
    indices[0] = 1;
    let cells = vec![ModernIndexTile {
        id: 0,
        indices,
        source_key: NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    }];

    let mut frame = ModernFrame::empty();
    frame.cgram_rgba[1] = [80, 120, 160, 0xff];
    frame.brightness = 9;
    for layer_index in 0..2u8 {
        let mut layer = ModernBgLayer::new(layer_index);
        layer.enabled_main = true;
        layer.index_tiles.push(ModernIndexTileInstance {
            cell_id: 0,
            source_key: NO_SOURCE_KEY,
            screen_x: i16::from(layer_index) * 8,
            screen_y: 0,
            palette: 0,
            hflip: false,
            vflip: false,
            priority: layer_index == 1,
        });
        frame.bg_layers[layer_index as usize] = layer;
    }
    frame.screen_enabled_main = 0x03;

    let atlas = ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: vec![0u8; 8 * 8 * 4],
        entries: Vec::new(),
        effects: Vec::new(),
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };
    let (variant, stats) = ModernGpuVariantHeadless::new(&atlas).render_rgba(
        &frame,
        &cells,
        &[],
        "palette_dung_bg_main",
        "palette_main_spr",
    );
    let fallback = ModernGpuHeadless::new().render_rgba(&frame, &cells, &[]);

    assert_eq!(stats.fallback_draws, 0);
    assert_eq!(stats.live_index_draws, 2);
    assert_eq!(stats.live_index_bg_draws, 2);
    assert_eq!(stats.live_index_bg12_draws, 2);
    assert_eq!(stats.live_index_bg3_draws, 0);
    assert_eq!(stats.live_index_sprite_draws, 0);
    assert_eq!(stats.gpu_prefinal_base_frames, 1);
    assert_eq!(stats.cpu_prefinal_composite_frames, 0);
    assert_eq!(variant, fallback);
}

#[test]
fn modern_gpu_variant_headless_keeps_live_index_base_when_mixed_overlay_palette_diverges() {
    use crate::modern_frame::{ModernBgLayer, ModernIndexTileInstance};
    use crate::modern_hd_overrides::NO_SOURCE_KEY;
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::{
        ModernVariantAtlas, TileEffect, VariantAtlasEntry, VariantAtlasKey,
    };

    let source_key = modern_source_key(1, 0, 0);
    let mut material_indices = [0u8; 64];
    material_indices[0] = 1;
    let mut live_indices = [0u8; 64];
    live_indices[0] = 1;
    let cells = vec![
        ModernIndexTile {
            id: 0,
            indices: material_indices,
            source_key,
            hflip: false,
            vflip: false,
        },
        ModernIndexTile {
            id: 1,
            indices: live_indices,
            source_key: NO_SOURCE_KEY,
            hflip: false,
            vflip: false,
        },
    ];

    let mut source_frame = ModernFrame::empty();
    source_frame.screen_enabled_main = 0x01;
    source_frame.brightness = 15;
    source_frame.cgram_rgba[1] = [80, 0, 0, 0xff];
    let mut source_layer = ModernBgLayer::new(0);
    source_layer.enabled_main = true;
    source_layer.index_tiles.push(ModernIndexTileInstance {
        cell_id: 0,
        source_key: NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 0,
        hflip: false,
        vflip: false,
        priority: false,
    });
    source_layer.index_tiles.push(ModernIndexTileInstance {
        cell_id: 1,
        source_key: NO_SOURCE_KEY,
        screen_x: 8,
        screen_y: 0,
        palette: 0,
        hflip: false,
        vflip: false,
        priority: false,
    });
    source_frame.bg_layers[0] = source_layer;

    let mut live_index_frame = source_frame.clone();
    live_index_frame.cgram_rgba[1] = [40, 0, 0, 0xff];

    let atlas = ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: vec![0u8; 8 * 8 * 4],
        entries: vec![VariantAtlasEntry {
            id: "bg:kBgGfx:pack0:tile0:3bpp".to_string(),
            key: VariantAtlasKey {
                source_kind: "bg".to_string(),
                asset: "kBgGfx".to_string(),
                pack: 0,
                tile: 0,
                bpp: 3,
                palette: "palette_dung_bg_main".to_string(),
                palette_row: 0,
            },
            rect: [0, 0, 8, 8],
            sha1: "stable".to_string(),
            duplicate_of: None,
            dynamic_policy: "stable".to_string(),
            runtime_material: Some("palette_lut".to_string()),
            runtime_colors_per_row: None,
            source_hflip: false,
            source_vflip: false,
        }],
        effects: vec![TileEffect {
            id: "palette_dung_bg_main:8color:row0".to_string(),
            palette: "palette_dung_bg_main".to_string(),
            palette_row: 0,
            colors_per_row: 8,
            index_to_rgba: vec![
                [0, 0, 0, 0xff],
                [8, 0, 0, 0xff],
                [2, 2, 2, 0xff],
                [3, 3, 3, 0xff],
                [4, 4, 4, 0xff],
                [5, 5, 5, 0xff],
                [6, 6, 6, 0xff],
                [7, 7, 7, 0xff],
            ],
            dynamic_policy: "stable".to_string(),
        }],
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };

    let (variant, stats) = ModernGpuVariantHeadless::new(&atlas)
        .render_rgba_with_live_index_base(
            &source_frame,
            &cells,
            &[],
            &live_index_frame,
            &cells,
            &[],
            "palette_dung_bg_main",
            "palette_main_spr",
        );
    let fallback = ModernGpuHeadless::new().render_rgba(&live_index_frame, &cells, &[]);

    assert_eq!(stats.live_index_draws, 1);
    assert_eq!(stats.mixed_overlay_bg_effect_candidates, 1);
    assert_eq!(stats.mixed_overlay_bg_effect_draws, 0);
    assert_eq!(stats.gpu_prefinal_base_frames, 1);
    assert_eq!(stats.cpu_prefinal_composite_frames, 0);
    assert_eq!(&variant[0..4], &fallback[0..4]);
}


#[test]
fn modern_gpu_variant_headless_applies_subscreen_math_to_mixed_effect_bg() {
    use crate::modern_frame::{
        ModernBgLayer, ModernIndexSpriteInstance, ModernIndexTileInstance,
    };
    use crate::modern_hd_overrides::NO_SOURCE_KEY;
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::{
        ModernVariantAtlas, TileEffect, VariantAtlasEntry, VariantAtlasKey,
    };

    let mut main_indices = [0u8; 64];
    main_indices[0] = 1;
    let mut sub_indices = [0u8; 64];
    sub_indices[0] = 1;
    let bg_cells = vec![
        ModernIndexTile {
            id: 0,
            indices: main_indices,
            source_key: modern_source_key(1, 0, 0),
            hflip: false,
            vflip: false,
        },
        ModernIndexTile {
            id: 1,
            indices: sub_indices,
            source_key: modern_source_key(1, 9, 9),
            hflip: false,
            vflip: false,
        },
    ];
    let mut sprite_indices = [0u8; 64];
    sprite_indices[0] = 1;
    let sprite_cells = vec![ModernIndexTile {
        id: 0,
        indices: sprite_indices,
        source_key: NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    }];

    let mut frame = ModernFrame::empty();
    frame.screen_enabled_main = 0x11;
    frame.screen_enabled_sub = 0x02;
    frame.math_enabled = 0x01;
    frame.add_subscreen = true;
    frame.cgram_rgba[33] = [80, 0, 0, 0xff];
    frame.cgram_rgba[1] = [24, 0, 0, 0xff];
    frame.cgram_rgba[0x81] = [0, 80, 0, 0xff];

    let mut main_layer = ModernBgLayer::new(0);
    main_layer.enabled_main = true;
    main_layer.index_tiles.push(ModernIndexTileInstance {
        cell_id: 0,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 2,
        hflip: false,
        vflip: false,
        priority: false,
    });
    frame.bg_layers[0] = main_layer;

    let mut sub_layer = ModernBgLayer::new(1);
    sub_layer.enabled_sub = true;
    sub_layer.index_tiles.push(ModernIndexTileInstance {
        cell_id: 1,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 0,
        hflip: false,
        vflip: false,
        priority: false,
    });
    frame.bg_layers[1] = sub_layer;
    frame.index_sprites.push(ModernIndexSpriteInstance {
        cell_id: 0,
        screen_x: 32,
        screen_y: 32,
        palette: 0,
        priority: 0,
        hflip: false,
        vflip: false,
        row_mask: 0xff,
    });

    let mut fallback_frame = frame.clone();
    fallback_frame.cgram_rgba[33] = [40, 0, 0, 0xff];

    let atlas = ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: vec![0u8; 8 * 8 * 4],
        entries: vec![VariantAtlasEntry {
            id: "bg:kBgGfx:pack0:tile0:3bpp".to_string(),
            key: VariantAtlasKey {
                source_kind: "bg".to_string(),
                asset: "kBgGfx".to_string(),
                pack: 0,
                tile: 0,
                bpp: 3,
                palette: "palette_dung_bg_main".to_string(),
                palette_row: 2,
            },
            rect: [0, 0, 8, 8],
            sha1: "stable".to_string(),
            duplicate_of: None,
            dynamic_policy: "stable".to_string(),
            runtime_material: Some("palette_lut".to_string()),
            runtime_colors_per_row: None,
            source_hflip: false,
            source_vflip: false,
        }],
        effects: vec![TileEffect {
            id: "palette_dung_bg_main:8color:row2".to_string(),
            palette: "palette_dung_bg_main".to_string(),
            palette_row: 2,
            colors_per_row: 8,
            index_to_rgba: vec![
                [0, 0, 0, 0xff],
                [80, 0, 0, 0xff],
                [2, 2, 2, 0xff],
                [3, 3, 3, 0xff],
                [4, 4, 4, 0xff],
                [5, 5, 5, 0xff],
                [6, 6, 6, 0xff],
                [7, 7, 7, 0xff],
            ],
            dynamic_policy: "stable".to_string(),
        }],
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };

    let (rgba, stats) = ModernGpuVariantHeadless::new(&atlas).render_rgba_with_live_index_base(
        &frame,
        &bg_cells,
        &sprite_cells,
        &fallback_frame,
        &bg_cells,
        &sprite_cells,
        "palette_dung_bg_main",
        "palette_main_spr",
    );

    assert_eq!(&rgba[0..4], &[107, 0, 0, 0xff]);
    assert_eq!(stats.mixed_overlay_bg_effect_draws, 1);
    assert_eq!(
        stats.mixed_overlay_bg_effect_reject_complex_color_math_subscreen,
        0
    );
}

#[test]
fn modern_gpu_variant_headless_masks_scanline_disabled_effect_bg_pixels() {
    use crate::modern_frame::{
        ModernBgLayer, ModernIndexSpriteInstance, ModernIndexTileInstance,
    };
    use crate::modern_hd_overrides::NO_SOURCE_KEY;
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::{
        ModernVariantAtlas, TileEffect, VariantAtlasEntry, VariantAtlasKey,
    };

    let mut main_indices = [0u8; 64];
    main_indices[0] = 1;
    main_indices[8] = 1;
    let mut sub_indices = [0u8; 64];
    sub_indices[0] = 1;
    sub_indices[8] = 1;
    let bg_cells = vec![
        ModernIndexTile {
            id: 0,
            indices: main_indices,
            source_key: modern_source_key(1, 0, 0),
            hflip: false,
            vflip: false,
        },
        ModernIndexTile {
            id: 1,
            indices: sub_indices,
            source_key: modern_source_key(1, 9, 9),
            hflip: false,
            vflip: false,
        },
    ];
    let mut sprite_indices = [0u8; 64];
    sprite_indices[0] = 1;
    let sprite_cells = vec![ModernIndexTile {
        id: 0,
        indices: sprite_indices,
        source_key: NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    }];

    let mut frame = ModernFrame::empty();
    frame.screen_enabled_main = 0x11;
    frame.screen_enabled_sub = 0x02;
    frame.math_enabled = 0x01;
    frame.add_subscreen = true;
    frame.cgram_rgba[33] = [80, 0, 0, 0xff];
    frame.cgram_rgba[1] = [24, 0, 0, 0xff];
    frame.cgram_rgba[0x81] = [0, 80, 0, 0xff];
    frame.main_tm_scanlines[1] = 0x10;

    let mut main_layer = ModernBgLayer::new(0);
    main_layer.enabled_main = true;
    main_layer.index_tiles.push(ModernIndexTileInstance {
        cell_id: 0,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 2,
        hflip: false,
        vflip: false,
        priority: false,
    });
    frame.bg_layers[0] = main_layer;

    let mut sub_layer = ModernBgLayer::new(1);
    sub_layer.enabled_sub = true;
    sub_layer.index_tiles.push(ModernIndexTileInstance {
        cell_id: 1,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 0,
        hflip: false,
        vflip: false,
        priority: false,
    });
    frame.bg_layers[1] = sub_layer;
    frame.index_sprites.push(ModernIndexSpriteInstance {
        cell_id: 0,
        screen_x: 32,
        screen_y: 32,
        palette: 0,
        priority: 0,
        hflip: false,
        vflip: false,
        row_mask: 0xff,
    });

    let mut fallback_frame = frame.clone();
    fallback_frame.cgram_rgba[33] = [40, 0, 0, 0xff];

    let atlas = ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: vec![0u8; 8 * 8 * 4],
        entries: vec![VariantAtlasEntry {
            id: "bg:kBgGfx:pack0:tile0:3bpp".to_string(),
            key: VariantAtlasKey {
                source_kind: "bg".to_string(),
                asset: "kBgGfx".to_string(),
                pack: 0,
                tile: 0,
                bpp: 3,
                palette: "palette_dung_bg_main".to_string(),
                palette_row: 2,
            },
            rect: [0, 0, 8, 8],
            sha1: "stable".to_string(),
            duplicate_of: None,
            dynamic_policy: "stable".to_string(),
            runtime_material: Some("palette_lut".to_string()),
            runtime_colors_per_row: None,
            source_hflip: false,
            source_vflip: false,
        }],
        effects: vec![TileEffect {
            id: "palette_dung_bg_main:8color:row2".to_string(),
            palette: "palette_dung_bg_main".to_string(),
            palette_row: 2,
            colors_per_row: 8,
            index_to_rgba: vec![
                [0, 0, 0, 0xff],
                [80, 0, 0, 0xff],
                [2, 2, 2, 0xff],
                [3, 3, 3, 0xff],
                [4, 4, 4, 0xff],
                [5, 5, 5, 0xff],
                [6, 6, 6, 0xff],
                [7, 7, 7, 0xff],
            ],
            dynamic_policy: "stable".to_string(),
        }],
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };

    let (rgba, stats) = ModernGpuVariantHeadless::new(&atlas).render_rgba_with_live_index_base(
        &frame,
        &bg_cells,
        &sprite_cells,
        &fallback_frame,
        &bg_cells,
        &sprite_cells,
        "palette_dung_bg_main",
        "palette_main_spr",
    );

    let row1 = 256 * 4;
    assert_eq!(&rgba[0..4], &[107, 0, 0, 0xff]);
    assert_eq!(&rgba[row1..row1 + 4], &[0, 0, 0, 0xff]);
    assert_eq!(stats.mixed_overlay_bg_effect_draws, 1, "{stats:?}");
    assert_eq!(
        stats.mixed_overlay_bg_effect_reject_complex_scanline_main,
        0
    );
}

#[test]
fn modern_gpu_variant_headless_culls_fully_scanline_disabled_effect_bg_packets() {
    use crate::modern_frame::{
        ModernBgLayer, ModernIndexSpriteInstance, ModernIndexTileInstance,
    };
    use crate::modern_hd_overrides::NO_SOURCE_KEY;
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::{
        ModernVariantAtlas, TileEffect, VariantAtlasEntry, VariantAtlasKey,
    };

    let mut main_indices = [0u8; 64];
    main_indices[0] = 1;
    let bg_cells = vec![ModernIndexTile {
        id: 0,
        indices: main_indices,
        source_key: modern_source_key(1, 0, 0),
        hflip: false,
        vflip: false,
    }];
    let mut sprite_indices = [0u8; 64];
    sprite_indices[0] = 1;
    let sprite_cells = vec![ModernIndexTile {
        id: 0,
        indices: sprite_indices,
        source_key: NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    }];

    let mut frame = ModernFrame::empty();
    frame.screen_enabled_main = 0x11;
    frame.cgram_rgba[33] = [80, 0, 0, 0xff];
    frame.cgram_rgba[0x81] = [0, 80, 0, 0xff];
    frame.main_tm_scanlines[0] = 0x10;

    let mut main_layer = ModernBgLayer::new(0);
    main_layer.enabled_main = true;
    main_layer.index_tiles.push(ModernIndexTileInstance {
        cell_id: 0,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 2,
        hflip: false,
        vflip: false,
        priority: false,
    });
    frame.bg_layers[0] = main_layer;
    frame.index_sprites.push(ModernIndexSpriteInstance {
        cell_id: 0,
        screen_x: 32,
        screen_y: 32,
        palette: 0,
        priority: 0,
        hflip: false,
        vflip: false,
        row_mask: 0xff,
    });

    let fallback_frame = frame.clone();
    let atlas = ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: vec![0u8; 8 * 8 * 4],
        entries: vec![VariantAtlasEntry {
            id: "bg:kBgGfx:pack0:tile0:3bpp".to_string(),
            key: VariantAtlasKey {
                source_kind: "bg".to_string(),
                asset: "kBgGfx".to_string(),
                pack: 0,
                tile: 0,
                bpp: 3,
                palette: "palette_dung_bg_main".to_string(),
                palette_row: 2,
            },
            rect: [0, 0, 8, 8],
            sha1: "stable".to_string(),
            duplicate_of: None,
            dynamic_policy: "stable".to_string(),
            runtime_material: Some("palette_lut".to_string()),
            runtime_colors_per_row: None,
            source_hflip: false,
            source_vflip: false,
        }],
        effects: vec![TileEffect {
            id: "palette_dung_bg_main:8color:row2".to_string(),
            palette: "palette_dung_bg_main".to_string(),
            palette_row: 2,
            colors_per_row: 8,
            index_to_rgba: vec![
                [0, 0, 0, 0xff],
                [80, 0, 0, 0xff],
                [2, 2, 2, 0xff],
                [3, 3, 3, 0xff],
                [4, 4, 4, 0xff],
                [5, 5, 5, 0xff],
                [6, 6, 6, 0xff],
                [7, 7, 7, 0xff],
            ],
            dynamic_policy: "stable".to_string(),
        }],
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };

    let (_rgba, stats) = ModernGpuVariantHeadless::new(&atlas)
        .render_rgba_with_live_index_base(
            &frame,
            &bg_cells,
            &sprite_cells,
            &fallback_frame,
            &bg_cells,
            &sprite_cells,
            "palette_dung_bg_main",
            "palette_main_spr",
        );

    assert_eq!(stats.mixed_overlay_bg_effect_candidates, 1, "{stats:?}");
    assert_eq!(
        stats.mixed_overlay_bg_effect_culled_invisible_main, 1,
        "{stats:?}"
    );
    assert_eq!(stats.mixed_overlay_bg_effect_draws, 0, "{stats:?}");
    assert_eq!(
        stats.mixed_overlay_bg_effect_reject_complex_frame, 0,
        "{stats:?}"
    );
    assert_eq!(
        stats.mixed_overlay_bg_effect_reject_complex_scanline_main, 0,
        "{stats:?}"
    );
}

