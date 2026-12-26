use super::*;

#[test]
fn modern_gpu_variant_headless_applies_subscreen_math_to_mixed_live_cgram_bg() {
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
    main_indices[7] = 2;
    let mut sub_indices = [0u8; 64];
    sub_indices[0] = 1;
    let bg_cells = vec![
        ModernIndexTile {
            id: 0,
            indices: main_indices,
            source_key: modern_source_key(1, 0, 0),
            hflip: true,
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
    frame.cgram_rgba[34] = [160, 0, 0, 0xff];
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
                [10, 0, 0, 0xff],
                [20, 0, 0, 0xff],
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
fn modern_gpu_variant_headless_falls_back_atomically_for_unrepresentable_front_overlap() {
    use crate::modern_frame::{ModernBgLayer, ModernIndexTileInstance};
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::{
        ModernVariantAtlas, TileEffect, VariantAtlasEntry, VariantAtlasKey,
    };

    let mut stable_indices = [0u8; 64];
    stable_indices[0] = 1;
    let mut overlap_indices = [0u8; 64];
    overlap_indices[0] = 1;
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
            indices: overlap_indices,
            source_key: modern_source_key(1, 9, 9),
            hflip: false,
            vflip: false,
        },
    ];

    let mut frame = ModernFrame::empty();
    frame.screen_enabled_main = 0x01;
    frame.screen_enabled_sub = 0x02;
    frame.math_enabled = 0x01;
    frame.add_subscreen = true;
    frame.cgram_rgba[33] = [80, 0, 0, 0xff];
    frame.cgram_rgba[1] = [24, 0, 0, 0xff];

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
    main_layer.index_tiles.push(ModernIndexTileInstance {
        cell_id: 1,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 0,
        hflip: false,
        vflip: false,
        priority: false,
    });
    main_layer.index_tiles.push(ModernIndexTileInstance {
        cell_id: 0,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 8,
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
        &[],
        &frame,
        &bg_cells,
        &[],
        "palette_dung_bg_main",
        "palette_main_spr",
    );

    assert_eq!(&rgba[0..4], &[49, 0, 0, 0xff]);
    assert_eq!(stats.mixed_overlay_bg_effect_candidates, 2);
    assert_eq!(stats.mixed_overlay_bg_effect_draws, 0);
    assert_eq!(
        stats.mixed_overlay_bg_effect_reject_complex_color_math_subscreen,
        0
    );
    assert_eq!(
        stats.mixed_overlay_bg_effect_reject_complex_color_math_prefinal_overlap,
        1
    );
    assert_eq!(
        stats.mixed_overlay_bg_effect_reject_complex_color_math_prefinal_overlap_bg,
        1
    );
    assert_eq!(
        stats
            .mixed_overlay_bg_effect_reject_complex_color_math_prefinal_overlap_bg_unrepresentable_front,
        1
    );
    assert_eq!(
        stats
            .mixed_overlay_bg_effect_reject_complex_color_math_prefinal_overlap_bg_unrepresentable_front_no_effect,
        1
    );
    assert_eq!(
        stats.mixed_overlay_bg_effect_reject_complex_color_math_prefinal_overlap_obj,
        0
    );
}

#[test]
fn modern_gpu_variant_headless_applies_prefinal_bg_over_behind_overlap() {
    use crate::modern_frame::{ModernBgLayer, ModernIndexTileInstance};
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::{
        ModernVariantAtlas, TileEffect, VariantAtlasEntry, VariantAtlasKey,
    };

    let mut target_indices = [0u8; 64];
    target_indices[0] = 1;
    let mut behind_indices = [0u8; 64];
    behind_indices[0] = 1;
    let bg_cells = vec![
        ModernIndexTile {
            id: 0,
            indices: target_indices,
            source_key: modern_source_key(1, 0, 0),
            hflip: false,
            vflip: false,
        },
        ModernIndexTile {
            id: 1,
            indices: behind_indices,
            source_key: modern_source_key(1, 9, 9),
            hflip: false,
            vflip: false,
        },
    ];

    let mut frame = ModernFrame::empty();
    frame.screen_enabled_main = 0x01;
    frame.screen_enabled_sub = 0x02;
    frame.math_enabled = 0x01;
    frame.add_subscreen = true;
    frame.cgram_rgba[33] = [80, 0, 0, 0xff];
    frame.cgram_rgba[1] = [24, 0, 0, 0xff];

    let mut main_layer = ModernBgLayer::new(0);
    main_layer.enabled_main = true;
    main_layer.index_tiles.push(ModernIndexTileInstance {
        cell_id: 1,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 0,
        hflip: false,
        vflip: false,
        priority: false,
    });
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
        &[],
        &fallback_frame,
        &bg_cells,
        &[],
        "palette_dung_bg_main",
        "palette_main_spr",
    );

    assert_eq!(&rgba[0..4], &[107, 0, 0, 0xff]);
    assert_eq!(stats.mixed_overlay_bg_effect_draws, 1);
    assert_eq!(
        stats.mixed_overlay_bg_effect_reject_complex_color_math_subscreen,
        0
    );
    assert_eq!(
        stats.mixed_overlay_bg_effect_reject_complex_color_math_prefinal_overlap,
        0
    );
    assert_eq!(stats.gpu_screen_builder_frames, 1);
    assert_eq!(stats.cpu_prefinal_composite_frames, 0);
    assert_eq!(stats.cpu_prefinal_overlay_frames, 0);
}

#[test]
fn modern_gpu_variant_headless_applies_ordered_prefinal_bg_group() {
    use crate::modern_frame::{
        ModernBgLayer, ModernIndexSpriteInstance, ModernIndexTileInstance,
    };
    use crate::modern_hd_overrides::NO_SOURCE_KEY;
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::{
        ModernVariantAtlas, TileEffect, VariantAtlasEntry, VariantAtlasKey,
    };

    let mut behind_indices = [0u8; 64];
    behind_indices[0] = 1;
    let mut front_indices = [0u8; 64];
    front_indices[0] = 2;
    let mut sub_indices = [0u8; 64];
    sub_indices[0] = 1;
    let bg_cells = vec![
        ModernIndexTile {
            id: 0,
            indices: behind_indices,
            source_key: modern_source_key(1, 0, 0),
            hflip: false,
            vflip: false,
        },
        ModernIndexTile {
            id: 1,
            indices: front_indices,
            source_key: modern_source_key(1, 0, 1),
            hflip: false,
            vflip: false,
        },
        ModernIndexTile {
            id: 2,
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
    frame.cgram_rgba[33] = [40, 0, 0, 0xff];
    frame.cgram_rgba[34] = [80, 0, 0, 0xff];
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
    main_layer.index_tiles.push(ModernIndexTileInstance {
        cell_id: 1,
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
        cell_id: 2,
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
    fallback_frame.cgram_rgba[33] = [8, 0, 0, 0xff];
    fallback_frame.cgram_rgba[34] = [16, 0, 0, 0xff];

    let atlas = ModernVariantAtlas {
        width: 16,
        height: 8,
        rgba: vec![0u8; 16 * 8 * 4],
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
                sha1: "behind".to_string(),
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
                    palette_row: 2,
                },
                rect: [8, 0, 8, 8],
                sha1: "front".to_string(),
                duplicate_of: None,
                dynamic_policy: "stable".to_string(),
                runtime_material: Some("palette_lut".to_string()),
                runtime_colors_per_row: None,
                source_hflip: false,
                source_vflip: false,
            },
        ],
        effects: vec![TileEffect {
            id: "palette_dung_bg_main:8color:row2".to_string(),
            palette: "palette_dung_bg_main".to_string(),
            palette_row: 2,
            colors_per_row: 8,
            index_to_rgba: vec![
                [0, 0, 0, 0xff],
                [40, 0, 0, 0xff],
                [80, 0, 0, 0xff],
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
    assert_eq!(stats.mixed_overlay_bg_effect_draws, 2);
    assert_eq!(
        stats.mixed_overlay_bg_effect_reject_complex_color_math_prefinal_overlap,
        0
    );
    assert_eq!(
        stats.mixed_overlay_bg_effect_reject_complex_color_math_prefinal_overlap_bg,
        0
    );
    assert_eq!(stats.gpu_screen_builder_frames, 1);
    assert_eq!(stats.cpu_prefinal_composite_frames, 0);
    assert_eq!(stats.cpu_prefinal_overlay_frames, 0);
}

#[test]
fn modern_gpu_variant_headless_ignores_scanline_disabled_front_bg_for_prefinal_group() {
    use crate::modern_frame::{
        ModernBgLayer, ModernIndexSpriteInstance, ModernIndexTileInstance,
    };
    use crate::modern_hd_overrides::NO_SOURCE_KEY;
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::{
        ModernVariantAtlas, TileEffect, VariantAtlasEntry, VariantAtlasKey,
    };

    let mut target_indices = [0u8; 64];
    target_indices[0] = 2;
    let mut front_indices = [0u8; 64];
    front_indices[0] = 3;
    let mut sub_indices = [0u8; 64];
    sub_indices[0] = 1;
    let bg_cells = vec![
        ModernIndexTile {
            id: 0,
            indices: target_indices,
            source_key: modern_source_key(1, 0, 0),
            hflip: false,
            vflip: false,
        },
        ModernIndexTile {
            id: 1,
            indices: front_indices,
            source_key: modern_source_key(1, 0, 1),
            hflip: false,
            vflip: false,
        },
        ModernIndexTile {
            id: 2,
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
    frame.screen_enabled_main = 0x13;
    frame.screen_enabled_sub = 0x04;
    frame.math_enabled = 0x02;
    frame.add_subscreen = true;
    frame.cgram_rgba[34] = [80, 0, 0, 0xff];
    frame.cgram_rgba[35] = [120, 0, 0, 0xff];
    frame.cgram_rgba[1] = [24, 0, 0, 0xff];
    frame.cgram_rgba[0x81] = [0, 80, 0, 0xff];
    frame.main_tm_scanlines[0] = 0x12;

    let mut front_layer = ModernBgLayer::new(0);
    front_layer.enabled_main = true;
    front_layer.index_tiles.push(ModernIndexTileInstance {
        cell_id: 1,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 2,
        hflip: false,
        vflip: false,
        priority: false,
    });
    frame.bg_layers[0] = front_layer;

    let mut target_layer = ModernBgLayer::new(1);
    target_layer.enabled_main = true;
    target_layer.index_tiles.push(ModernIndexTileInstance {
        cell_id: 0,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 2,
        hflip: false,
        vflip: false,
        priority: false,
    });
    frame.bg_layers[1] = target_layer;

    let mut sub_layer = ModernBgLayer::new(2);
    sub_layer.enabled_sub = true;
    sub_layer.index_tiles.push(ModernIndexTileInstance {
        cell_id: 2,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 0,
        hflip: false,
        vflip: false,
        priority: false,
    });
    frame.bg_layers[2] = sub_layer;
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
    fallback_frame.cgram_rgba[34] = [16, 0, 0, 0xff];
    fallback_frame.cgram_rgba[35] = [32, 0, 0, 0xff];

    let atlas = ModernVariantAtlas {
        width: 16,
        height: 8,
        rgba: vec![0u8; 16 * 8 * 4],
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
                sha1: "behind".to_string(),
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
                    palette_row: 2,
                },
                rect: [8, 0, 8, 8],
                sha1: "front".to_string(),
                duplicate_of: None,
                dynamic_policy: "stable".to_string(),
                runtime_material: Some("palette_lut".to_string()),
                runtime_colors_per_row: None,
                source_hflip: false,
                source_vflip: false,
            },
        ],
        effects: vec![TileEffect {
            id: "palette_dung_bg_main:8color:row2".to_string(),
            palette: "palette_dung_bg_main".to_string(),
            palette_row: 2,
            colors_per_row: 8,
            index_to_rgba: vec![
                [0, 0, 0, 0xff],
                [40, 0, 0, 0xff],
                [80, 0, 0, 0xff],
                [120, 0, 0, 0xff],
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
    assert_eq!(stats.mixed_overlay_bg_effect_draws, 1, "{stats:?}");
    assert_eq!(stats.mixed_overlay_bg_effect_culled_invisible_main, 1);
    assert_eq!(
        stats.mixed_overlay_bg_effect_reject_complex_scanline_main,
        0
    );
    assert_eq!(
        stats
            .mixed_overlay_bg_effect_reject_complex_color_math_prefinal_overlap_bg_unrepresentable_front_complex,
        0
    );
}

#[test]
fn modern_gpu_variant_headless_counts_prefinal_deeper_bg_chain_reject() {
    use crate::modern_frame::{
        ModernBgLayer, ModernIndexSpriteInstance, ModernIndexTileInstance,
    };
    use crate::modern_hd_overrides::NO_SOURCE_KEY;
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::{
        ModernVariantAtlas, TileEffect, VariantAtlasEntry, VariantAtlasKey,
    };

    let mut behind_indices = [0u8; 64];
    behind_indices[0] = 1;
    let mut middle_indices = [0u8; 64];
    middle_indices[0] = 2;
    let mut front_indices = [0u8; 64];
    front_indices[0] = 3;
    let mut sub_indices = [0u8; 64];
    sub_indices[0] = 1;
    let bg_cells = vec![
        ModernIndexTile {
            id: 0,
            indices: behind_indices,
            source_key: modern_source_key(1, 0, 0),
            hflip: false,
            vflip: false,
        },
        ModernIndexTile {
            id: 1,
            indices: middle_indices,
            source_key: modern_source_key(1, 0, 1),
            hflip: false,
            vflip: false,
        },
        ModernIndexTile {
            id: 2,
            indices: front_indices,
            source_key: modern_source_key(1, 0, 2),
            hflip: false,
            vflip: false,
        },
        ModernIndexTile {
            id: 3,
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
    frame.cgram_rgba[33] = [40, 0, 0, 0xff];
    frame.cgram_rgba[34] = [80, 0, 0, 0xff];
    frame.cgram_rgba[35] = [120, 0, 0, 0xff];
    frame.cgram_rgba[1] = [24, 0, 0, 0xff];
    frame.cgram_rgba[0x81] = [0, 80, 0, 0xff];

    let mut main_layer = ModernBgLayer::new(0);
    main_layer.enabled_main = true;
    for cell_id in 0..3 {
        main_layer.index_tiles.push(ModernIndexTileInstance {
            cell_id,
            source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
            screen_x: 0,
            screen_y: 0,
            palette: 2,
            hflip: false,
            vflip: false,
            priority: false,
        });
    }
    frame.bg_layers[0] = main_layer;

    let mut sub_layer = ModernBgLayer::new(1);
    sub_layer.enabled_sub = true;
    sub_layer.index_tiles.push(ModernIndexTileInstance {
        cell_id: 3,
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

    let atlas = ModernVariantAtlas {
        width: 24,
        height: 8,
        rgba: vec![0u8; 24 * 8 * 4],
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
                sha1: "behind".to_string(),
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
                    palette_row: 2,
                },
                rect: [8, 0, 8, 8],
                sha1: "middle".to_string(),
                duplicate_of: None,
                dynamic_policy: "stable".to_string(),
                runtime_material: Some("palette_lut".to_string()),
                runtime_colors_per_row: None,
                source_hflip: false,
                source_vflip: false,
            },
            VariantAtlasEntry {
                id: "bg:kBgGfx:pack0:tile2:3bpp".to_string(),
                key: VariantAtlasKey {
                    source_kind: "bg".to_string(),
                    asset: "kBgGfx".to_string(),
                    pack: 0,
                    tile: 2,
                    bpp: 3,
                    palette: "palette_dung_bg_main".to_string(),
                    palette_row: 2,
                },
                rect: [16, 0, 8, 8],
                sha1: "front".to_string(),
                duplicate_of: None,
                dynamic_policy: "stable".to_string(),
                runtime_material: Some("palette_lut".to_string()),
                runtime_colors_per_row: None,
                source_hflip: false,
                source_vflip: false,
            },
        ],
        effects: vec![TileEffect {
            id: "palette_dung_bg_main:8color:row2".to_string(),
            palette: "palette_dung_bg_main".to_string(),
            palette_row: 2,
            colors_per_row: 8,
            index_to_rgba: vec![
                [0, 0, 0, 0xff],
                [40, 0, 0, 0xff],
                [80, 0, 0, 0xff],
                [120, 0, 0, 0xff],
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
            &frame,
            &bg_cells,
            &sprite_cells,
            "palette_dung_bg_main",
            "palette_main_spr",
        );

    assert_eq!(
        stats.mixed_overlay_bg_effect_reject_complex_color_math_prefinal_overlap_bg, 1,
        "{stats:?}"
    );
    assert_eq!(
        stats
            .mixed_overlay_bg_effect_reject_complex_color_math_prefinal_overlap_bg_deeper_chain,
        1
    );
}

#[test]
fn modern_gpu_variant_headless_counts_prefinal_mixed_static_live_order_reject() {
    use crate::modern_frame::{
        ModernBgLayer, ModernIndexSpriteInstance, ModernIndexTileInstance,
    };
    use crate::modern_hd_overrides::NO_SOURCE_KEY;
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::{
        ModernVariantAtlas, TileEffect, VariantAtlasEntry, VariantAtlasKey,
    };

    let mut behind_live_indices = [0u8; 64];
    behind_live_indices[0] = 1;
    let mut front_static_indices = [0u8; 64];
    front_static_indices[0] = 2;
    let mut sub_indices = [0u8; 64];
    sub_indices[0] = 1;
    let bg_cells = vec![
        ModernIndexTile {
            id: 0,
            indices: behind_live_indices,
            source_key: modern_source_key(1, 0, 0),
            hflip: false,
            vflip: false,
        },
        ModernIndexTile {
            id: 1,
            indices: front_static_indices,
            source_key: modern_source_key(1, 0, 1),
            hflip: false,
            vflip: false,
        },
        ModernIndexTile {
            id: 2,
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
    frame.cgram_rgba[33] = [44, 0, 0, 0xff];
    frame.cgram_rgba[34] = [80, 0, 0, 0xff];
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
    main_layer.index_tiles.push(ModernIndexTileInstance {
        cell_id: 1,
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
        cell_id: 2,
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

    let atlas = ModernVariantAtlas {
        width: 16,
        height: 8,
        rgba: vec![0u8; 16 * 8 * 4],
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
                sha1: "behind-live".to_string(),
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
                    palette_row: 2,
                },
                rect: [8, 0, 8, 8],
                sha1: "front-static".to_string(),
                duplicate_of: None,
                dynamic_policy: "stable".to_string(),
                runtime_material: Some("palette_lut".to_string()),
                runtime_colors_per_row: None,
                source_hflip: false,
                source_vflip: false,
            },
        ],
        effects: vec![TileEffect {
            id: "palette_dung_bg_main:8color:row2".to_string(),
            palette: "palette_dung_bg_main".to_string(),
            palette_row: 2,
            colors_per_row: 8,
            index_to_rgba: vec![
                [0, 0, 0, 0xff],
                [40, 0, 0, 0xff],
                [80, 0, 0, 0xff],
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
            &frame,
            &bg_cells,
            &sprite_cells,
            "palette_dung_bg_main",
            "palette_main_spr",
        );

    assert_eq!(
        stats.mixed_overlay_bg_effect_reject_complex_color_math_prefinal_overlap_bg,
        1
    );
    assert_eq!(
        stats
            .mixed_overlay_bg_effect_reject_complex_color_math_prefinal_overlap_bg_mixed_static_live_order,
        1
    );
}

#[test]
fn bg_packet_prefinal_material_classifies_cgram_mismatch() {
    use crate::modern_frame::ModernIndexTileInstance;
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::{
        TileEffect, VariantAtlasDraw, VariantAtlasEntry, VariantAtlasKey,
    };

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
        palette: 16,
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
            palette_row: 2,
        },
        rect: [0, 0, 8, 8],
        sha1: "stable-effect".to_string(),
        duplicate_of: None,
        dynamic_policy: "stable".to_string(),
        runtime_material: Some("palette_lut".to_string()),
        runtime_colors_per_row: None,
        source_hflip: false,
        source_vflip: false,
    };
    let effect = TileEffect {
        id: "palette_dung_bg_main:8color:row2".to_string(),
        palette: "palette_dung_bg_main".to_string(),
        palette_row: 2,
        colors_per_row: 8,
        index_to_rgba: vec![
            [0, 0, 0, 0xff],
            [40, 0, 0, 0xff],
            [80, 0, 0, 0xff],
            [3, 3, 3, 0xff],
            [4, 4, 4, 0xff],
            [5, 5, 5, 0xff],
            [6, 6, 6, 0xff],
            [7, 7, 7, 0xff],
        ],
        dynamic_policy: "stable".to_string(),
    };
    let packet = crate::modern_variant_draw::VariantBgDrawPacket {
        layer_index: 0,
        cell: &cell,
        inst: &inst,
        key: None,
        draw: VariantAtlasDraw::MaterialEffect {
            entry: &entry,
            effect: &effect,
        },
    };

    let mut frame = ModernFrame::empty();
    frame.cgram_rgba[1] = [40, 0, 0, 0xff];

    assert_eq!(
        bg_packet_prefinal_material(&frame, &packet),
        Err(PrefinalBgMaterialRejectReason::CgramMismatch)
    );
}

#[test]
fn modern_gpu_variant_headless_restores_front_obj_over_prefinal_bg() {
    use crate::modern_frame::{
        ModernBgLayer, ModernIndexSpriteInstance, ModernIndexTileInstance,
    };
    use crate::modern_hd_overrides::NO_SOURCE_KEY;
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
        cell_id: 0,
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
        screen_x: 0,
        screen_y: 0,
        palette: 0,
        priority: 3,
        hflip: false,
        vflip: false,
        row_mask: 0xff,
    });

    let mut fallback_frame = frame.clone();
    fallback_frame.cgram_rgba[33] = [40, 0, 0, 0xff];
    fallback_frame.cgram_rgba[0x81] = [0, 40, 0, 0xff];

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

    assert_eq!(&rgba[0..4], &[0, 82, 0, 0xff]);
    assert_eq!(stats.mixed_overlay_bg_effect_draws, 1, "{stats:?}");
    assert_eq!(stats.mixed_overlay_bg_effect_candidates, 1);
    assert_eq!(
        stats.mixed_overlay_bg_effect_reject_complex_color_math_subscreen,
        0
    );
    assert_eq!(
        stats.mixed_overlay_bg_effect_reject_complex_color_math_prefinal_overlap,
        0
    );
    assert_eq!(
        stats.mixed_overlay_bg_effect_reject_complex_color_math_prefinal_overlap_bg,
        0
    );
    assert_eq!(
        stats.mixed_overlay_bg_effect_reject_complex_color_math_prefinal_overlap_obj,
        0
    );
    assert_eq!(stats.gpu_screen_builder_frames, 1);
    assert_eq!(stats.cpu_prefinal_composite_frames, 0);
    assert_eq!(stats.cpu_prefinal_overlay_frames, 0);
}

#[test]
fn modern_gpu_variant_headless_allows_prefinal_bg_over_behind_obj_overlap() {
    use crate::modern_frame::{
        ModernBgLayer, ModernIndexSpriteInstance, ModernIndexTileInstance,
    };
    use crate::modern_hd_overrides::NO_SOURCE_KEY;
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
        cell_id: 0,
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
        screen_x: 0,
        screen_y: 0,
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
    assert_eq!(stats.mixed_overlay_bg_effect_draws, 1, "{stats:?}");
    assert_eq!(
        stats.mixed_overlay_bg_effect_reject_complex_color_math_prefinal_overlap_obj,
        0
    );
    assert_eq!(stats.gpu_screen_builder_frames, 1);
    assert_eq!(stats.cpu_prefinal_composite_frames, 0);
    assert_eq!(stats.cpu_prefinal_overlay_frames, 0);
}

#[test]
fn modern_gpu_mode7_matches_modern_software_oracle() {
    let mut vram = vec![0u16; 0x8000];
    vram[0] = 0x0002; // tilemap entry (0,0): low byte = tile number 2
    vram[2 * 64 + 8] = 5u16 << 8; // tile 2, texel row1 col0: high byte = index 5
    let mut cgram = vec![0u16; 0x100];
    cgram[5] = 0x7c1f; // BGR555 magenta
    let oam = vec![0u16; 0x110];
    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.mode = 7;
    frame.screen_enabled = [0x01, 0];
    for sl in frame.scanlines.iter_mut() {
        sl.mode7_matrix = [256, 0, 0, 256, 0, 0, 0, 0];
        sl.screen_enabled_main = 0x01;
    }

    let gpu = ModernGpuHeadless::new().render_mode7_rgba(&frame);
    let software = crate::modern_software::render_modern_mode7_frame(&frame);

    assert_eq!(gpu.len(), software.len());
    assert_eq!(gpu, software);
}

#[test]
fn modern_gpu_mode7_source_chars_replace_live_vram_pixels() {
    let mut source_chars = vec![0u8; 0x4000];
    source_chars[2 * 64 + 8] = 5;

    let mut vram = vec![0u16; 0x8000];
    vram[0] = 0x0002; // tilemap entry (0,0): low byte = tile number 2
    let mut expected_vram = vram.clone();
    expected_vram[2 * 64 + 8] = 5u16 << 8;
    let mut cgram = vec![0u16; 0x100];
    cgram[5] = 0x7c1f; // BGR555 magenta
    let oam = vec![0u16; 0x110];
    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.mode = 7;
    frame.screen_enabled = [0x01, 0];
    for sl in frame.scanlines.iter_mut() {
        sl.mode7_matrix = [256, 0, 0, 256, 0, 0, 0, 0];
        sl.screen_enabled_main = 0x01;
    }
    let mut expected_frame = test_gpu_frame(&expected_vram, &cgram, &oam, 15, false);
    expected_frame.mode = frame.mode;
    expected_frame.screen_enabled = frame.screen_enabled;
    expected_frame.scanlines = frame.scanlines.clone();

    let gpu = ModernGpuHeadless::new().render_mode7_source_rgba(&frame, &source_chars);
    let software = crate::modern_software::render_modern_mode7_frame(&expected_frame);

    assert_eq!(gpu, software);
}

#[test]
fn modern_index_compare_frame_selects_cpu_mode7_without_gpu_helpers() {
    let vram = vec![0u16; 0x8000];
    let cgram = vec![0u16; 0x100];
    let oam = vec![0u16; 0x110];
    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.mode = 7;

    let render = render_modern_index_compare_frame(
        &frame,
        None::<&dyn crate::modern_extract::SourceTableView>,
        None,
        None,
        None,
        None,
        crate::ModernAssetFrameScene::from_in_dungeon(true),
        None,
        false,
    );

    assert_eq!(render.via, "mode7-cpu");
    assert_eq!(render.rgba.len(), 256 * 224 * 4);
    assert!(render.variant_stats.is_none());
    assert!(render.variant_traces.is_empty());
}

#[test]
fn modern_index_compare_frame_tags_source_backed_mode7_gpu() {
    let mut source_chars = vec![0u8; 0x4000];
    source_chars[2 * 64 + 8] = 5;
    let mut vram = vec![0u16; 0x8000];
    vram[0] = 0x0002;
    let mut cgram = vec![0u16; 0x100];
    cgram[5] = 0x7c1f;
    let oam = vec![0u16; 0x110];
    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.mode = 7;
    frame.screen_enabled = [0x01, 0];
    for sl in frame.scanlines.iter_mut() {
        sl.mode7_matrix = [256, 0, 0, 256, 0, 0, 0, 0];
        sl.screen_enabled_main = 0x01;
    }
    let headless = ModernGpuHeadless::new();

    let render = render_modern_index_compare_frame(
        &frame,
        None::<&dyn crate::modern_extract::SourceTableView>,
        None,
        Some(&headless),
        None,
        Some(&source_chars),
        crate::ModernAssetFrameScene::from_in_dungeon(true),
        None,
        false,
    );

    assert_eq!(render.via, "mode7-source-gpu");
    assert_eq!(render.rgba.len(), 256 * 224 * 4);
    assert!(render.variant_stats.is_none());
    assert!(render.variant_traces.is_empty());
}

#[test]
fn modern_index_compare_frame_uses_variant_atlas_mode7_source_chars() {
    let mut atlas_chars = vec![0u8; 0x4000];
    atlas_chars[2 * 64 + 8] = 5;
    let mut caller_chars = vec![0u8; 0x4000];
    caller_chars[2 * 64 + 8] = 1;
    let mut vram = vec![0u16; 0x8000];
    vram[0] = 0x0002;
    let mut cgram = vec![0u16; 0x100];
    cgram[1] = 0x03e0; // green if caller chars leak through
    cgram[5] = 0x7c1f; // magenta from canonical atlas chars
    let oam = vec![0u16; 0x110];
    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.mode = 7;
    frame.screen_enabled = [0x01, 0];
    for sl in frame.scanlines.iter_mut() {
        sl.mode7_matrix = [256, 0, 0, 256, 0, 0, 0, 0];
        sl.screen_enabled_main = 0x01;
    }
    let source_headless = ModernGpuHeadless::new();
    let expected = source_headless.render_mode7_source_rgba(&frame, &atlas_chars);
    let variant_atlas = crate::modern_variant_atlas::ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: vec![0; 8 * 8 * 4],
        entries: Vec::new(),
        effects: Vec::new(),
        mode7_source_chars: Some(atlas_chars),
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };
    let variant_headless = ModernGpuVariantHeadless::new(&variant_atlas);

    let render = render_modern_index_compare_frame(
        &frame,
        None::<&dyn crate::modern_extract::SourceTableView>,
        None,
        Some(&source_headless),
        Some(&variant_headless),
        Some(&caller_chars),
        crate::ModernAssetFrameScene::from_in_dungeon(true),
        None,
        false,
    );

    assert_eq!(render.via, "mode7-source-gpu");
    assert_eq!(render.rgba, expected);
    assert!(render.variant_stats.is_none());
    assert!(render.variant_traces.is_empty());
}

#[test]
fn modern_index_compare_frame_requires_source_backed_mode7_for_variant_gpu() {
    let mut caller_chars = vec![0u8; 0x4000];
    caller_chars[2 * 64 + 8] = 5;
    let vram = vec![0u16; 0x8000];
    let cgram = vec![0u16; 0x100];
    let oam = vec![0u16; 0x110];
    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.mode = 7;
    let source_headless = ModernGpuHeadless::new();
    let variant_atlas = crate::modern_variant_atlas::ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: vec![0; 8 * 8 * 4],
        entries: Vec::new(),
        effects: Vec::new(),
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };
    let variant_headless = ModernGpuVariantHeadless::new(&variant_atlas);

    let render = render_modern_index_compare_frame(
        &frame,
        None::<&dyn crate::modern_extract::SourceTableView>,
        None,
        Some(&source_headless),
        Some(&variant_headless),
        Some(&caller_chars),
        crate::ModernAssetFrameScene::from_in_dungeon(true),
        None,
        false,
    );

    assert_eq!(render.via, "mode7-missing-source");
    assert_eq!(render.rgba, vec![0; 256 * 224 * 4]);
    assert!(render.variant_stats.is_none());
    assert!(render.variant_traces.is_empty());
}

#[test]
fn modern_index_compare_frame_preserves_source_cpu_fallback_toggle() {
    let vram = vec![0u16; 0x8000];
    let cgram = vec![0u16; 0x100];
    let oam = vec![0u16; 0x110];
    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.mode = 1;
    let atlas = crate::modern_source_atlas::ModernSourceAtlas::from_keyed_cells_for_test(
        Vec::new(),
        &[],
    );
    let table = |_: usize| (0, 0, 0);

    let source_render = render_modern_index_compare_frame(
        &frame,
        Some(&table),
        Some(&atlas),
        None,
        None,
        None,
        crate::ModernAssetFrameScene::from_in_dungeon(true),
        None,
        true,
    );
    let vram_render = render_modern_index_compare_frame(
        &frame,
        Some(&table),
        Some(&atlas),
        None,
        None,
        None,
        crate::ModernAssetFrameScene::from_in_dungeon(true),
        None,
        false,
    );

    assert_eq!(source_render.via, "sources");
    assert_eq!(vram_render.via, "vram");
    assert_eq!(source_render.rgba.len(), 256 * 224 * 4);
    assert_eq!(vram_render.rgba.len(), 256 * 224 * 4);
}

#[test]
fn modern_atlas_compare_frame_owns_legacy_extract_and_software_render() {
    let atlas = ModernTileAtlasAsset {
        tile_width_px: 8,
        tile_height_px: 8,
        atlas_scale: 1,
        width_px: 8,
        height_px: 8,
        rgba: vec![0x44; 8 * 8 * 4],
        entries: vec![crate::modern_assets::ModernTileAtlasEntry {
            id: 0,
            atlas_x_px: 0,
            atlas_y_px: 0,
            atlas_width_px: 8,
            atlas_height_px: 8,
            tilemap_entry: 0x0001,
            tilemap_variants: vec![0x0001],
        }],
    };
    let mut vram = vec![0u16; 0x8000];
    let cgram = vec![0u16; 0x100];
    let oam = vec![0u16; 0x110];
    vram[0] = 0x0001;
    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.bg[0].tilemap_adr = 0;
    frame.screen_enabled = [0x01, 0x00];

    let render = render_modern_atlas_compare_frame(&frame, &atlas);
    let modern = crate::modern_extract::extract_modern_frame_with_atlas(&frame, &atlas);
    let manual = crate::modern_software::render_modern_frame_software(
        &modern,
        &atlas.rgba,
        atlas.width_px as u16,
        atlas.height_px as u16,
    );

    assert_eq!(render.via, "atlas-software");
    assert_eq!(render.rgba, manual);
    assert_eq!(
        render.hash,
        crate::frame_compare::render_frame_rgb_hash_rgba(&manual)
    );
}

#[test]
fn modern_atlas_compare_owns_hash_and_match_assembly() {
    let atlas = ModernTileAtlasAsset {
        tile_width_px: 8,
        tile_height_px: 8,
        atlas_scale: 1,
        width_px: 8,
        height_px: 8,
        rgba: vec![0x44; 8 * 8 * 4],
        entries: vec![crate::modern_assets::ModernTileAtlasEntry {
            id: 0,
            atlas_x_px: 0,
            atlas_y_px: 0,
            atlas_width_px: 8,
            atlas_height_px: 8,
            tilemap_entry: 0x0001,
            tilemap_variants: vec![0x0001],
        }],
    };
    let mut vram = vec![0u16; 0x8000];
    let cgram = vec![0u16; 0x100];
    let oam = vec![0u16; 0x110];
    vram[0] = 0x0001;
    let mut frame = test_gpu_frame(&vram, &cgram, &oam, 15, false);
    frame.bg[0].tilemap_adr = 0;
    frame.screen_enabled = [0x01, 0x00];

    let expected = render_modern_atlas_compare_frame(&frame, &atlas);
    let compare = compare_modern_atlas_to_rgba(&expected.rgba, &frame, &atlas);

    assert_eq!(
        compare.classic_hash,
        crate::frame_compare::render_frame_rgb_hash_rgba(&expected.rgba)
    );
    assert_eq!(compare.modern_hash, compare.render.hash);
    assert_eq!(compare.modern_hash, expected.hash);
    assert!(compare.matches);
}

#[test]
fn modern_gpu_path_fallback_reason_accepts_gpu_routes() {
    assert_eq!(modern_gpu_path_fallback_reason("gpu", None), None);
    assert_eq!(
        modern_gpu_path_fallback_reason("mode7-source-gpu", None),
        None
    );

    let stats = VariantAtlasRenderStats {
        gpu_prefinal_base_frames: 1,
        gpu_screen_builder_frames: 1,
        ..Default::default()
    };

    assert_eq!(
        modern_gpu_path_fallback_reason("variant-gpu", Some(&stats)),
        None
    );

    let dynamic_bg3_stats = VariantAtlasRenderStats {
        live_index_draws: 2,
        live_index_bg_draws: 2,
        live_index_bg3_draws: 2,
        unkeyed_fallback_draws: 2,
        unkeyed_bg_fallback_draws: 2,
        unkeyed_bg3_fallback_draws: 2,
        ..Default::default()
    };
    assert_eq!(
        modern_gpu_path_fallback_reason("variant-gpu", Some(&dynamic_bg3_stats)),
        None,
        "procedural BG3 cells remain an intentional GPU live-index material"
    );
}

#[test]
fn modern_gpu_path_fallback_reason_reports_first_cpu_route_or_blocker() {
    assert_eq!(
        modern_gpu_path_fallback_reason("mode7-gpu", None),
        Some(ModernGpuPathFallback {
            reason: "mode7-live-vram",
            count: 1,
        })
    );
    assert_eq!(
        modern_gpu_path_fallback_reason("mode7-missing-source", None),
        Some(ModernGpuPathFallback {
            reason: "mode7-missing-source",
            count: 1,
        })
    );
    assert_eq!(
        modern_gpu_path_fallback_reason("vram-gpu", None),
        Some(ModernGpuPathFallback {
            reason: "vram-live-gpu",
            count: 1,
        })
    );
    assert_eq!(
        modern_gpu_path_fallback_reason("surface", None),
        Some(ModernGpuPathFallback {
            reason: "surface-not-presented",
            count: 1,
        })
    );
    assert_eq!(
        modern_gpu_path_fallback_reason("mode7-cpu", None),
        Some(ModernGpuPathFallback {
            reason: "mode7-cpu",
            count: 1,
        })
    );
    assert_eq!(
        modern_gpu_path_fallback_reason("sources", None),
        Some(ModernGpuPathFallback {
            reason: "sources-cpu",
            count: 1,
        })
    );
    assert_eq!(
        modern_gpu_path_fallback_reason("vram", None),
        Some(ModernGpuPathFallback {
            reason: "vram-cpu",
            count: 1,
        })
    );

    let stats = VariantAtlasRenderStats {
        cpu_prefinal_overlay_frames: 2,
        cpu_prefinal_composite_frames: 1,
        ..Default::default()
    };

    assert_eq!(
        modern_gpu_path_fallback_reason("variant-gpu", Some(&stats)),
        Some(ModernGpuPathFallback {
            reason: "prefinal-overlay-cpu",
            count: 2,
        })
    );
}

#[test]
fn modern_gpu_path_fallback_reason_reports_source_art_gaps_before_cpu_blockers() {
    let stats = VariantAtlasRenderStats {
        missing_art_draws: 3,
        unsupported_material_draws: 2,
        live_index_draws: 1,
        cpu_prefinal_overlay_frames: 4,
        ..Default::default()
    };

    assert_eq!(
        modern_gpu_path_fallback_reason("variant-gpu", Some(&stats)),
        Some(ModernGpuPathFallback {
            reason: "missing-art",
            count: 3,
        })
    );

    let stats = VariantAtlasRenderStats {
        live_index_sprite_draws: 5,
        live_index_draws: 5,
        ..Default::default()
    };

    assert_eq!(
        modern_gpu_path_fallback_reason("variant-gpu", Some(&stats)),
        Some(ModernGpuPathFallback {
            reason: "live-index-sprite",
            count: 5,
        })
    );
}

fn test_gpu_frame<'a>(
    vram: &'a [u16],
    cgram: &'a [u16],
    oam: &'a [u16],
    brightness: u8,
    forced_blank: bool,
) -> crate::gpu_frame::GpuFrame<'a> {
    crate::gpu_frame::GpuFrame {
        hardware_startup_transient: None,
        vram,
        obj_vram: None,
        bg_vram: None,
        cgram,
        oam,
        mode: 1,
        mode1_bg3_priority: false,
        bg: Default::default(),
        obj: Default::default(),
        mosaic_enabled: 0,
        mosaic_size: 0,
        extra_left_right: 0,
        mode7: Default::default(),
        screen_enabled: [0, 0],
        screen_windowed: [0, 0],
        brightness,
        scanout_brightness_override: None,
        scanout_top_crop: 0,
        forced_blank,
        retain_active_display_history: false,
        math_enabled: 0,
        subtract_color: false,
        half_color: false,
        fixed_color_r: 0,
        fixed_color_g: 0,
        fixed_color_b: 0,
        add_subscreen: false,
        clip_mode: 0,
        prevent_math_mode: 0,
        windowsel_cm: 0,
        windowsel: 0,
        scanlines: Box::new(
            [crate::gpu_frame::ScanlineRegs {
                forced_blank,
                ..crate::gpu_frame::ScanlineRegs::default()
            }; 224],
        ),
        bg3_source_tiles: &[],
        bg3_vwf_glyph_runs: &[],
        dialogue_message_id: None,
        source_dialogue_ir: &[],
        dialogue_ir: &[],
        dialogue_layout: &[],
        dialogue_layout_origin_tile_number: None,
        cgram_provenance: None,
    }
}

/// Render the BG index pass then the sprite pass on the GPU, reading back the
/// composited 256x224 RGBA target.
async fn gpu_bg_then_sprites(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    frame: &ModernFrame,
    bg_cells: &[ModernIndexTile],
    sprite_cells: &[ModernIndexTile],
) -> Vec<u8> {
    let bg = ModernGpuIndexRenderer::new(device, queue, wgpu::TextureFormat::Rgba8Unorm);
    let spr = ModernGpuSpriteRenderer::new(device, queue, wgpu::TextureFormat::Rgba8Unorm);

    let width = 256u32;
    let height = 224u32;
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("modern_gpu_sprite_test_target"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());

    bg.render(device, queue, bg_cells, frame, &view);
    spr.render(device, queue, sprite_cells, frame, &view);

    let bytes_per_row = width * 4;
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("modern_gpu_sprite_test_readback"),
        size: (bytes_per_row * height) as u64,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut encoder =
        device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &target,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bytes_per_row),
                rows_per_image: None,
            },
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
    queue.submit([encoder.finish()]);

    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("GPU poll failed during readback");
    let mapped = slice.get_mapped_range();
    let gpu_rgba = mapped.to_vec();
    drop(mapped);
    readback.unmap();
    gpu_rgba
}

#[test]
fn modern_gpu_variant_atlas_bg_tile_matches_software_variant() {
    use crate::modern_frame::{ModernBgLayer, ModernIndexTileInstance};
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_software::render_modern_frame_software_variant_atlas;
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::{
        ModernVariantAtlas, TileEffect, VariantAtlasEntry, VariantAtlasKey,
    };

    pollster::block_on(async {
        let instance = crate::create_wgpu_instance();
        let (_adapter, device, queue) = crate::create_device_queue(&instance, None).await;

        let mut atlas_rgba = vec![0u8; 8 * 8 * 4];
        for px in atlas_rgba.chunks_exact_mut(4) {
            px.copy_from_slice(&[180, 20, 40, 0xff]);
        }
        let atlas = ModernVariantAtlas {
            width: 8,
            height: 8,
            rgba: atlas_rgba,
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
                    sha1: "test".to_string(),
                    duplicate_of: None,
                    dynamic_policy: "stable".to_string(),
                    runtime_material: Some("palette_lut".to_string()),
                    runtime_colors_per_row: None,
                    source_hflip: false,
                    source_vflip: false,
                },
                VariantAtlasEntry {
                    id: "sprite:kSprGfx:pack0:tile0:3bpp:palette_main_spr:row4".to_string(),
                    key: VariantAtlasKey {
                        source_kind: "sprite".to_string(),
                        asset: "kSprGfx".to_string(),
                        pack: 0,
                        tile: 0,
                        bpp: 3,
                        palette: "palette_main_spr".to_string(),
                        palette_row: 4,
                    },
                    rect: [0, 0, 8, 8],
                    sha1: "test-sprite".to_string(),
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
                    id: "palette_main_spr:8color:row4".to_string(),
                    palette: "palette_main_spr".to_string(),
                    palette_row: 4,
                    colors_per_row: 8,
                    index_to_rgba: vec![
                        [0, 0, 0, 0xff],
                        [1, 1, 1, 0xff],
                        [2, 2, 2, 0xff],
                        [120, 130, 140, 0xff],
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

        let cells = vec![ModernIndexTile {
            id: 0,
            indices: [1u8; 64],
            source_key: modern_source_key(1, 0, 0),
            hflip: false,
            vflip: false,
        }];
        let mut sprite_indices = [0u8; 64];
        sprite_indices[0] = 3;
        let sprite_cells = vec![ModernIndexTile {
            id: 0,
            indices: sprite_indices,
            source_key: modern_source_key(2, 0, 0),
            hflip: false,
            vflip: false,
        }];
        let mut frame = ModernFrame::empty();
        frame.backdrop_color_rgba = [0, 0, 0, 0xff];
        frame.screen_enabled_main = 0x11;
        frame.cgram_rgba[2 * 16 + 1] = [90, 100, 110, 0xff];
        // The sprite palette effect is valid only when its authored row
        // agrees with the live SNES CGRAM row used by the fallback path.
        frame.cgram_rgba[0x80 + 4 * 16 + 3] = [120, 130, 140, 0xff];
        let mut layer = ModernBgLayer::new(0);
        layer.enabled_main = true;
        layer.index_tiles.push(ModernIndexTileInstance {
            cell_id: 0,
            source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
            screen_x: 3,
            screen_y: 5,
            palette: 2,
            hflip: false,
            vflip: false,
            priority: false,
        });
        frame.bg_layers[0] = layer;
        frame
            .index_sprites
            .push(crate::modern_frame::ModernIndexSpriteInstance {
                cell_id: 0,
                screen_x: 0,
                screen_y: 0,
                palette: 4,
                hflip: false,
                vflip: false,
                priority: 0,
                row_mask: 0xff,
            });

        let renderer = ModernGpuVariantRenderer::new(
            &device,
            &queue,
            &atlas,
            wgpu::TextureFormat::Rgba8Unorm,
        );
        let width = 256u32;
        let height = 224u32;
        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("modern_gpu_variant_test_target"),
            size: wgpu::Extent3d {
                width,
                height,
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

        let live_render = renderer.render(
            &device,
            &queue,
            &frame,
            &cells,
            &sprite_cells,
            "palette_dung_bg_main",
            "palette_main_spr",
            &target,
        );
        assert!(live_render.rendered);

        let bytes_per_row = width * 4;
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("modern_gpu_variant_test_readback"),
            size: (bytes_per_row * height) as u64,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut encoder =
            device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &target,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &readback,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(bytes_per_row),
                    rows_per_image: None,
                },
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        queue.submit([encoder.finish()]);

        let slice = readback.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("GPU poll failed during readback");
        let mapped = slice.get_mapped_range();
        let gpu_rgba = mapped.to_vec();
        drop(mapped);
        readback.unmap();

        let (software_rgba, software_stats) = render_modern_frame_software_variant_atlas(
            &frame,
            &cells,
            &sprite_cells,
            &atlas,
            "palette_dung_bg_main",
            "palette_main_spr",
        );

        assert_eq!(live_render.stats.stable_draws, 0);
        assert_eq!(live_render.stats.effect_draws, 2);
        assert_eq!(live_render.stats.dynamic_material_draws, 2);
        assert_eq!(live_render.stats.fallback_draws, 0);
        assert_eq!(live_render.stats, software_stats);
        if gpu_rgba != software_rgba {
            let mismatch = gpu_rgba
                .chunks_exact(4)
                .zip(software_rgba.chunks_exact(4))
                .enumerate()
                .find(|(_, (gpu, software))| gpu != software)
                .expect("framebuffers differ but no pixel mismatch was found");
            let pixel = mismatch.0;
            panic!(
                "first GPU/software variant mismatch at ({}, {}): gpu={:?} software={:?}",
                pixel % width as usize,
                pixel / width as usize,
                mismatch.1 .0,
                mismatch.1 .1
            );
        }
    });
}

#[test]
fn modern_gpu_variant_live_renders_live_index_base_through_finalizer() {
    use crate::modern_frame::{ModernBgLayer, ModernIndexTileInstance};
    use crate::modern_hd_overrides::NO_SOURCE_KEY;
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_variant_atlas::ModernVariantAtlas;

    pollster::block_on(async {
        let instance = crate::create_wgpu_instance();
        let (_adapter, device, queue) = crate::create_device_queue(&instance, None).await;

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
        let renderer = ModernGpuVariantRenderer::new(
            &device,
            &queue,
            &atlas,
            wgpu::TextureFormat::Rgba8Unorm,
        );
        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("modern_gpu_variant_refuse_live_index_target"),
            size: wgpu::Extent3d {
                width: 256,
                height: 224,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        let live_render = renderer.render(
            &device,
            &queue,
            &frame,
            &cells,
            &[],
            "palette_dung_bg_main",
            "palette_main_spr",
            &target,
        );

        assert!(live_render.rendered);
        assert_eq!(live_render.stats.live_index_draws, 1);
        assert_eq!(live_render.stats.unkeyed_fallback_draws, 1);
        assert_eq!(live_render.stats.gpu_prefinal_base_frames, 0);
    });
}

#[test]
fn modern_gpu_sprite_matches_software() {
    use crate::modern_frame::ModernIndexSpriteInstance;
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_software::{
        draw_modern_sprites_indexed, render_modern_frame_software_indexed,
    };

    pollster::block_on(async {
        let instance = crate::create_wgpu_instance();
        let (_adapter, device, queue) = crate::create_device_queue(&instance, None).await;

        // ── Case 1: no flip ────────────────────────────────────────────────
        let mut indices = [0u8; 64];
        indices[0] = 1; // pixel (0,0) → index 1
        let sprite_cells = vec![ModernIndexTile {
            id: 0,
            indices,
            source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
            hflip: false,
            vflip: false,
        }];

        let mut frame = ModernFrame::empty();
        frame.backdrop_color_rgba = [0, 0, 0, 0xff];
        frame.cgram_rgba[0x80 + 3 * 16 + 1] = [200, 10, 20, 0xff];
        frame.index_sprites.push(ModernIndexSpriteInstance {
            cell_id: 0,
            screen_x: 5,
            screen_y: 7,
            palette: 3,
            priority: 0,
            hflip: false,
            vflip: false,
            row_mask: 0xff,
        });

        let gpu_rgba = gpu_bg_then_sprites(&device, &queue, &frame, &[], &sprite_cells).await;
        let mut software_rgba = render_modern_frame_software_indexed(&frame, &[]);
        draw_modern_sprites_indexed(&mut software_rgba, &frame, &sprite_cells);
        assert_eq!(gpu_rgba.len(), software_rgba.len());
        assert_eq!(gpu_rgba, software_rgba, "no-flip sprite gpu==software");

        // ── Case 2: hflip ──────────────────────────────────────────────────
        let mut indices2 = [0u8; 64];
        indices2[7] = 2; // pixel (7,0) → index 2; hflip lands it at screen x=0
        let sprite_cells2 = vec![ModernIndexTile {
            id: 0,
            indices: indices2,
            source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
            hflip: false,
            vflip: false,
        }];

        let mut frame2 = ModernFrame::empty();
        frame2.backdrop_color_rgba = [0, 0, 0, 0xff];
        frame2.cgram_rgba[0x80 + 3 * 16 + 2] = [9, 99, 199, 0xff];
        frame2.index_sprites.push(ModernIndexSpriteInstance {
            cell_id: 0,
            screen_x: 5,
            screen_y: 7,
            palette: 3,
            priority: 0,
            hflip: true,
            vflip: false,
            row_mask: 0xff,
        });

        let gpu_rgba2 =
            gpu_bg_then_sprites(&device, &queue, &frame2, &[], &sprite_cells2).await;
        let mut software_rgba2 = render_modern_frame_software_indexed(&frame2, &[]);
        draw_modern_sprites_indexed(&mut software_rgba2, &frame2, &sprite_cells2);
        // The flipped pixel must land at screen_x (5,7).
        let px = (7usize * 256 + 5) * 4;
        assert_eq!(
            &software_rgba2[px..px + 4],
            &[9, 99, 199, 0xff],
            "hflip software pixel at x=5"
        );
        assert_eq!(gpu_rgba2, software_rgba2, "hflip sprite gpu==software");
    });
}
