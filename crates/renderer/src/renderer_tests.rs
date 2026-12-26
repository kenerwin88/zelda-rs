use super::*;
use std::path::PathBuf;
use std::{fs, process};

#[test]
fn modern_source_fingerprint_distinguishes_obj_latch_only_publication() {
    let vram = vec![0u16; 0x8000];
    let mut decoded_obj = vram.clone();
    decoded_obj[0x4020] = 1;
    let cgram = vec![0u16; 0x100];
    let oam = vec![0u16; 0x110];
    let raw_scanlines = [(0, 0, 0, 0, 0, [0; 4], [0; 4], [0; 8], false); 224];
    let registers = GpuFrameRegisterSnapshot {
        vram: &vram,
        oam: &oam,
        mode: 1,
        mode1_bg3_priority: false,
        bg: [BgLayerRegs::default(); 4],
        obj: ObjRegs::default(),
        mosaic_enabled: 0,
        mosaic_size: 0,
        extra_left_right: 0,
        mode7: Mode7Regs::default(),
        screen_enabled: [0; 2],
        screen_windowed: [0; 2],
        brightness: 15,
        scanout_brightness_override: None,
        scanout_top_crop: 0,
        forced_blank: false,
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
        windowsel: 0,
    };
    let capture = |obj_vram| {
        GpuFrame::from_capture_input(GpuFrameCaptureInput {
            hardware_startup_transient: None,
            registers,
            obj_vram,
            bg_vram: None,
            cgram: &cgram,
            raw_scanlines: &raw_scanlines,
            bg3_source_tiles: &[],
            bg3_vwf_glyph_runs: &[],
            dialogue_message_id: None,
            source_dialogue_ir: &[],
            dialogue_ir: &[],
            dialogue_layout: &[],
            dialogue_layout_origin_tile_number: None,
            cgram_provenance: None,
        })
    };
    let source_table = |_: usize| (0, 0, 0);

    let raw = modern_source_extraction_fingerprint(&capture(None), &source_table).unwrap();
    let latched = modern_source_extraction_fingerprint(
        &capture(Some(decoded_obj.as_slice())),
        &source_table,
    )
    .unwrap();

    assert_ne!(raw, latched);
}

#[test]
fn modern_source_fingerprint_distinguishes_bg_latch_only_publication() {
    let vram = vec![0u16; 0x8000];
    let mut decoded_bg = vram.clone();
    decoded_bg[0x3b20] = 1;
    let cgram = vec![0u16; 0x100];
    let oam = vec![0u16; 0x110];
    let raw_scanlines = [(0, 0, 0, 0, 0, [0; 4], [0; 4], [0; 8], false); 224];
    let registers = GpuFrameRegisterSnapshot {
        vram: &vram,
        oam: &oam,
        mode: 1,
        mode1_bg3_priority: false,
        bg: [BgLayerRegs::default(); 4],
        obj: ObjRegs::default(),
        mosaic_enabled: 0,
        mosaic_size: 0,
        extra_left_right: 0,
        mode7: Mode7Regs::default(),
        screen_enabled: [0; 2],
        screen_windowed: [0; 2],
        brightness: 15,
        scanout_brightness_override: None,
        scanout_top_crop: 0,
        forced_blank: false,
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
        windowsel: 0,
    };
    let capture = |bg_vram| {
        GpuFrame::from_capture_input(GpuFrameCaptureInput {
            hardware_startup_transient: None,
            registers,
            obj_vram: None,
            bg_vram,
            cgram: &cgram,
            raw_scanlines: &raw_scanlines,
            bg3_source_tiles: &[],
            bg3_vwf_glyph_runs: &[],
            dialogue_message_id: None,
            source_dialogue_ir: &[],
            dialogue_ir: &[],
            dialogue_layout: &[],
            dialogue_layout_origin_tile_number: None,
            cgram_provenance: None,
        })
    };
    let source_table = |_: usize| (0, 0, 0);

    let raw = modern_source_extraction_fingerprint(&capture(None), &source_table).unwrap();
    let latched = modern_source_extraction_fingerprint(
        &capture(Some(decoded_bg.as_slice())),
        &source_table,
    )
    .unwrap();

    assert_ne!(raw, latched);
}

#[test]
fn active_display_history_rows_preserve_only_the_visible_gap() {
    let mut frame = modern_frame::ModernFrame::empty();
    frame.forced_blank_scanlines = 2;
    frame.forced_blank_from_scanline = Some(7);
    frame.retain_active_display_history = true;

    assert_eq!(active_display_history_rows(&frame), Some((2, 5)));
}

#[test]
fn active_display_history_rows_preserve_the_whole_snes9x_force_blank_surface() {
    let mut frame = modern_frame::ModernFrame::empty();
    frame.forced_blank = true;
    frame.forced_blank_scanlines = 224;
    frame.retain_active_display_history = true;

    assert_eq!(active_display_history_rows(&frame), Some((0, 224)));
}

#[test]
fn active_display_history_rows_require_nmi_memory_publication() {
    let mut frame = modern_frame::ModernFrame::empty();
    assert_eq!(active_display_history_rows(&frame), None);

    frame.forced_blank_scanlines = 2;
    frame.forced_blank_from_scanline = Some(7);
    assert_eq!(active_display_history_rows(&frame), None);

    frame.retain_active_display_history = true;
    frame.forced_blank_scanlines = 7;
    frame.forced_blank_from_scanline = Some(7);
    assert_eq!(active_display_history_rows(&frame), None);
}

fn temp_modern_asset_root(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("z3rs-{name}-{}", process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("create temp root");
    root
}

#[test]
fn source_backed_tiles_do_not_become_missing_art_without_a_baked_variant() {
    assert!(source_backed_missing_art_is_resolvable("missing-art", 0));
    assert!(!source_backed_missing_art_is_resolvable("missing-art", 1));
    assert!(!source_backed_missing_art_is_resolvable("cpu-fallback", 0));
}

fn test_variant_atlas_with_mode7_chars(
    chars: Option<Vec<u8>>,
) -> modern_variant_atlas::ModernVariantAtlas {
    modern_variant_atlas::ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: vec![0u8; 8 * 8 * 4],
        entries: Vec::new(),
        effects: Vec::new(),
        mode7_source_chars: chars,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    }
}

#[test]
fn modern_asset_resources_skip_classic_atlases() {
    let root = temp_modern_asset_root("modern-asset-classic");

    let resources = ModernAssetFrameResources::load_for_mode(
        EffectiveRendererMode::from_name("classic"),
        &root,
    )
    .expect("classic loads no modern asset atlases");

    assert!(resources.source_atlas().is_none());
    assert!(resources.variant_atlas().is_none());
    assert!(resources.unhandled_gpu_asset_frame_line().is_none());

    fs::remove_dir_all(root).expect("remove temp root");
}

#[test]
fn modern_asset_resources_own_unhandled_gpu_asset_failure_line() {
    let resources = ModernAssetFrameResources {
        source_atlas: None,
        variant_atlas: None,
        variant_headless: None,
        gpu_asset_mode: true,
        variant_gpu_mode: true,
    };

    assert_eq!(
        resources.unhandled_gpu_asset_frame_line(),
        Some("modern asset renderer did not handle a GPU asset frame")
    );
}

#[test]
fn unsupported_asset_present_result_is_not_presented() {
    let result = ModernAssetFramePresentResult::Unsupported {
        via: "variant-gpu",
        variant_stats: Some(modern_software::VariantAtlasRenderStats {
            live_index_draws: 1,
            ..Default::default()
        }),
    };

    assert!(!result.is_presented());
}

#[test]
fn variant_gpu_mode7_chars_come_from_canonical_atlas() {
    let atlas_chars = vec![7u8; 0x4000];
    let resources = ModernAssetFrameResources {
        source_atlas: None,
        variant_atlas: Some(test_variant_atlas_with_mode7_chars(Some(atlas_chars))),
        variant_headless: None,
        gpu_asset_mode: true,
        variant_gpu_mode: true,
    };

    let resolved = resources
        .mode7_source_chars()
        .expect("variant atlas chars should resolve");

    assert_eq!(resolved[0], 7);
}

#[test]
fn variant_gpu_mode7_chars_do_not_fall_back_to_capture_bytes() {
    let resources = ModernAssetFrameResources {
        source_atlas: None,
        variant_atlas: Some(test_variant_atlas_with_mode7_chars(None)),
        variant_headless: None,
        gpu_asset_mode: true,
        variant_gpu_mode: true,
    };

    assert!(resources.mode7_source_chars().is_none());
}

#[test]
fn explicit_indexed_gpu_mode7_does_not_use_asset_resource_chars() {
    let resources = ModernAssetFrameResources {
        source_atlas: None,
        variant_atlas: None,
        variant_headless: None,
        gpu_asset_mode: true,
        variant_gpu_mode: false,
    };

    assert!(resources.mode7_source_chars().is_none());
}

#[test]
fn modern_asset_resources_require_canonical_art_atlas_for_variant_gpu() {
    let root = temp_modern_asset_root("modern-asset-variant-missing");

    let err = match ModernAssetFrameResources::load_for_mode(
        EffectiveRendererMode::from_name("assets-variant-gpu"),
        &root,
    ) {
        Ok(_) => panic!("variant GPU requires canonical art atlas"),
        Err(err) => err,
    };

    assert!(err.contains("canonical art atlas missing"), "{err}");

    fs::remove_dir_all(root).expect("remove temp root");
}

#[test]
fn modern_asset_resources_skip_indexed_gpu_atlases() {
    let root = temp_modern_asset_root("modern-asset-indexed-gpu");

    let resources = ModernAssetFrameResources::load_for_mode(
        EffectiveRendererMode::from_name("assets-anim-gpu"),
        &root,
    )
    .expect("indexed GPU is diagnostic-only for modern asset resources");

    assert!(resources.source_atlas().is_none());
    assert!(resources.variant_atlas().is_none());

    fs::remove_dir_all(root).expect("remove temp root");
}

#[test]
fn modern_index_compare_resources_skip_when_compare_disabled() {
    let root = temp_modern_asset_root("modern-index-disabled");

    let resources = ModernIndexCompareResources::load_for_mode(
        false,
        EffectiveRendererMode::from_name("assets-variant-gpu"),
        &root,
        false,
    )
    .expect("disabled compare loads no resources");

    assert!(resources.source_atlas().is_none());
    assert!(resources.gpu_headless().is_none());
    assert!(resources.variant_headless().is_none());

    fs::remove_dir_all(root).expect("remove temp root");
}

#[test]
fn full_gpu_asset_readback_requires_variant_atlas_resources() {
    let resources = ModernIndexCompareResources {
        source_atlas: None,
        gpu_headless: None,
        variant_headless: None,
    };
    let vram = vec![0u16; 0x8000];
    let cgram = vec![0u16; 0x100];
    let oam = vec![0u16; 0x110];
    let frame = GpuFrame {
        hardware_startup_transient: None,
        vram: &vram,
        obj_vram: None,
        bg_vram: None,
        cgram: &cgram,
        oam: &oam,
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
        brightness: 15,
        scanout_brightness_override: None,
        scanout_top_crop: 0,
        forced_blank: false,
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
        scanlines: Box::new([gpu_frame::ScanlineRegs::default(); 224]),
        bg3_source_tiles: &[],
        bg3_vwf_glyph_runs: &[],
        dialogue_message_id: None,
        source_dialogue_ir: &[],
        dialogue_ir: &[],
        dialogue_layout: &[],
        dialogue_layout_origin_tile_number: None,
        cgram_provenance: None,
    };
    let entries: [(u8, u16, u16); 0] = [];

    let err = match resources.render_full_gpu_asset_rgba_from_entries(
        &frame,
        &entries,
        ModernAssetFrameScene::from_in_dungeon(false),
    ) {
        Ok(_) => panic!("full asset readback must not use indexed GPU resources"),
        Err(err) => err,
    };

    assert!(
        err.contains("requires canonical RGBA variant atlas"),
        "{err}"
    );
}

#[test]
fn full_gpu_asset_validation_requires_variant_atlas_resources() {
    let resources = ModernIndexCompareResources {
        source_atlas: None,
        gpu_headless: None,
        variant_headless: None,
    };
    let vram = vec![0u16; 0x8000];
    let cgram = vec![0u16; 0x100];
    let oam = vec![0u16; 0x110];
    let frame = GpuFrame {
        hardware_startup_transient: None,
        vram: &vram,
        obj_vram: None,
        bg_vram: None,
        cgram: &cgram,
        oam: &oam,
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
        brightness: 15,
        scanout_brightness_override: None,
        scanout_top_crop: 0,
        forced_blank: false,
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
        scanlines: Box::new([gpu_frame::ScanlineRegs::default(); 224]),
        bg3_source_tiles: &[],
        bg3_vwf_glyph_runs: &[],
        dialogue_message_id: None,
        source_dialogue_ir: &[],
        dialogue_ir: &[],
        dialogue_layout: &[],
        dialogue_layout_origin_tile_number: None,
        cgram_provenance: None,
    };
    let entries: [(u8, u16, u16); 0] = [];

    let err = match resources.validate_full_gpu_asset_from_entries(
        &frame,
        &entries,
        ModernAssetFrameScene::from_in_dungeon(false),
    ) {
        Ok(_) => panic!("full asset validation must not use indexed GPU resources"),
        Err(err) => err,
    };

    assert!(
        err.contains("requires canonical RGBA variant atlas"),
        "{err}"
    );
}

#[test]
fn modern_atlas_compare_resources_skip_when_compare_disabled() {
    let root = temp_modern_asset_root("modern-atlas-disabled");

    let resources = ModernAtlasCompareResources::load(false, &root)
        .expect("disabled atlas compare loads no resources");

    assert!(resources.atlas().is_none());

    fs::remove_dir_all(root).expect("remove temp root");
}

#[test]
fn modern_atlas_compare_frame_line_matches_legacy_output() {
    let result = modern_gpu::ModernAtlasCompareResult {
        classic_hash: 0x1234_abcd,
        modern_hash: 0x5678_ef90,
        matches: false,
        render: modern_gpu::ModernAtlasCompareRender {
            rgba: Vec::new(),
            hash: 0x5678_ef90,
            via: "atlas-software",
        },
    };

    assert_eq!(
        modern_atlas_compare_frame_line(42, &result),
        "modern_render_compare frame=42 old=0x1234abcd modern=0x5678ef90 match=false"
    );
}

#[test]
fn modern_index_compare_resource_plan_covers_gpu_and_cpu_routes() {
    assert_eq!(
        modern_index_compare_resource_plan(
            true,
            EffectiveRendererMode::from_name("assets-anim-gpu"),
            false,
        ),
        ModernIndexCompareResourcePlan {
            load_source_atlas: true,
            load_variant_atlas: false,
            load_gpu_headless: true,
        }
    );
    assert_eq!(
        modern_index_compare_resource_plan(
            true,
            EffectiveRendererMode::from_name("assets-variant-gpu"),
            false,
        ),
        ModernIndexCompareResourcePlan {
            load_source_atlas: true,
            load_variant_atlas: true,
            load_gpu_headless: true,
        }
    );
    assert_eq!(
        modern_index_compare_resource_plan(
            true,
            EffectiveRendererMode::from_name("assets-anim"),
            true,
        ),
        ModernIndexCompareResourcePlan {
            load_source_atlas: true,
            load_variant_atlas: false,
            load_gpu_headless: false,
        }
    );
    assert_eq!(
        modern_index_compare_resource_plan(
            true,
            EffectiveRendererMode::from_name("assets-anim"),
            false,
        ),
        ModernIndexCompareResourcePlan {
            load_source_atlas: false,
            load_variant_atlas: false,
            load_gpu_headless: false,
        }
    );
}

#[test]
fn modern_asset_frame_scene_owns_palette_names() {
    let overworld = ModernAssetFrameScene::from_in_dungeon(false);
    assert!(!overworld.in_dungeon());
    assert_eq!(overworld.bg_palette_name(), "palette_overworld_bg_main");
    assert_eq!(overworld.sprite_palette_name(), "palette_main_spr");

    let dungeon = ModernAssetFrameScene::from_in_dungeon(true);
    assert!(dungeon.in_dungeon());
    assert_eq!(dungeon.bg_palette_name(), "palette_dung_bg_main");
    assert_eq!(dungeon.sprite_palette_name(), "palette_main_spr");

    assert!(!ModernAssetFrameScene::from_player_indoors_flag(0).in_dungeon());
    assert!(ModernAssetFrameScene::from_player_indoors_flag(2).in_dungeon());
}

#[test]
fn modern_index_compare_scene_owns_route_labels_and_asset_scene() {
    let overworld = ModernIndexCompareScene::from_main_module_and_player_indoors_flag(9, 0);
    assert_eq!(overworld.mode_label(), "ow");
    assert!(!overworld.asset_scene().in_dungeon());

    let overworld_alt =
        ModernIndexCompareScene::from_main_module_and_player_indoors_flag(11, 0);
    assert_eq!(overworld_alt.mode_label(), "ow");

    let dungeon = ModernIndexCompareScene::from_main_module_and_player_indoors_flag(7, 1);
    assert_eq!(dungeon.mode_label(), "dungeon");
    assert!(dungeon.asset_scene().in_dungeon());

    let dungeon_alt = ModernIndexCompareScene::from_main_module_and_player_indoors_flag(16, 1);
    assert_eq!(dungeon_alt.mode_label(), "dungeon");

    let fallback = ModernIndexCompareScene::from_main_module_and_player_indoors_flag(3, 0);
    assert_eq!(fallback.mode_label(), "mod3");
}

#[test]
fn modern_asset_frame_route_keeps_default_paths_on_gpu() {
    assert_eq!(
        modern_asset_frame_present_route(7, true, true, true, true, true, true, true),
        ModernAssetFramePresentRoute::Mode7SourceGpu
    );
    assert_eq!(
        modern_asset_frame_present_route(7, true, true, true, true, false, true, true),
        ModernAssetFramePresentRoute::Unhandled
    );
    assert_eq!(
        modern_asset_frame_present_route(7, true, true, true, false, true, true, true),
        ModernAssetFramePresentRoute::Unhandled
    );
    assert_eq!(
        modern_asset_frame_present_route(1, true, true, true, false, false, true, true),
        ModernAssetFramePresentRoute::SourceVariantGpu
    );
    assert_eq!(
        modern_asset_frame_present_route(1, true, true, true, false, false, false, true),
        ModernAssetFramePresentRoute::Unhandled
    );
    assert_eq!(
        modern_asset_frame_present_route(1, true, true, false, false, false, true, true),
        ModernAssetFramePresentRoute::Unhandled
    );
    assert_eq!(
        modern_asset_frame_present_route(1, false, false, false, false, false, true, true),
        ModernAssetFramePresentRoute::Unhandled
    );
}

#[test]
fn modern_asset_frame_route_preserves_source_backed_mode7_path() {
    assert_eq!(
        modern_asset_frame_present_route(7, true, true, false, false, false, true, false),
        ModernAssetFramePresentRoute::Unhandled
    );
    assert_eq!(
        modern_asset_frame_present_route(7, true, true, false, true, false, true, false),
        ModernAssetFramePresentRoute::Mode7SourceGpu
    );
    assert_eq!(
        modern_asset_frame_present_route(1, true, true, false, false, false, true, false),
        ModernAssetFramePresentRoute::Unhandled
    );
    assert_eq!(
        modern_asset_frame_present_route(1, true, true, true, false, false, true, false),
        ModernAssetFramePresentRoute::Unhandled
    );
    assert_eq!(
        modern_asset_frame_present_route(1, false, false, false, false, false, true, false),
        ModernAssetFramePresentRoute::Unhandled
    );
}

#[test]
fn modern_asset_frame_route_rejects_non_gpu_asset_fallbacks() {
    assert_eq!(
        modern_asset_frame_present_route(1, true, true, false, false, false, false, false),
        ModernAssetFramePresentRoute::Unhandled
    );
    assert_eq!(
        modern_asset_frame_present_route(7, true, true, false, true, false, false, false),
        ModernAssetFramePresentRoute::Unhandled
    );
    assert_eq!(
        modern_asset_frame_present_route(7, true, true, true, true, true, false, true),
        ModernAssetFramePresentRoute::Unhandled
    );
    assert_eq!(
        modern_asset_frame_present_route(1, false, false, false, false, false, false, false),
        ModernAssetFramePresentRoute::Unhandled
    );
}

fn assert_near(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() < 0.05,
        "expected {actual} to be near {expected}"
    );
}

#[test]
fn viewport_exact_fit() {
    let vp = compute_viewport(768, 672, 256, 224, ViewportScaleMode::Integer);
    assert_eq!(vp.x, 0.0);
    assert_eq!(vp.y, 0.0);
    assert_eq!(vp.w, 768.0);
    assert_eq!(vp.h, 672.0);
}

#[test]
fn viewport_letterbox_wide() {
    // scale = min(1000/256, 672/224) = min(3, 3) = 3; x-bar = (1000-768)/2 = 116
    let vp = compute_viewport(1000, 672, 256, 224, ViewportScaleMode::Integer);
    assert_eq!(vp.x, 116.0);
    assert_eq!(vp.y, 0.0);
    assert_eq!(vp.w, 768.0);
    assert_eq!(vp.h, 672.0);
}

#[test]
fn viewport_letterbox_tall() {
    // scale = 3; y-bar = (800-672)/2 = 64
    let vp = compute_viewport(768, 800, 256, 224, ViewportScaleMode::Integer);
    assert_eq!(vp.x, 0.0);
    assert_eq!(vp.y, 64.0);
    assert_eq!(vp.w, 768.0);
    assert_eq!(vp.h, 672.0);
}

#[test]
fn viewport_scale_one_when_surface_smaller_than_game() {
    // scale clamps to 1; viewport is clamped to surface size, offset is 0
    let vp = compute_viewport(100, 100, 256, 224, ViewportScaleMode::Integer);
    assert_eq!(vp.x, 0.0);
    assert_eq!(vp.y, 0.0);
    assert_eq!(vp.w, 100.0);
    assert_eq!(vp.h, 100.0);
}

#[test]
fn viewport_scale_limited_by_height() {
    // scale = min(1280/256, 720/224) = min(5, 3) = 3
    let vp = compute_viewport(1280, 720, 256, 224, ViewportScaleMode::Integer);
    assert_eq!(vp.w, 768.0);
    assert_eq!(vp.h, 672.0);
}

#[test]
fn viewport_fit_fills_steam_deck_height_without_cropping() {
    let vp = compute_viewport(1280, 800, 256, 224, ViewportScaleMode::Fit);
    assert_near(vp.x, 182.86);
    assert_eq!(vp.y, 0.0);
    assert_near(vp.w, 914.29);
    assert_eq!(vp.h, 800.0);
}

#[test]
fn viewport_stretch_uses_full_surface() {
    let vp = compute_viewport(1280, 800, 256, 224, ViewportScaleMode::Stretch);
    assert_eq!(vp.x, 0.0);
    assert_eq!(vp.y, 0.0);
    assert_eq!(vp.w, 1280.0);
    assert_eq!(vp.h, 800.0);
}

#[test]
fn presentation_mode_defaults_to_off() {
    assert_eq!(PresentationMode::from_value(None), PresentationMode::Off);
    assert_eq!(
        PresentationMode::from_value(Some("bogus")),
        PresentationMode::Off
    );
}

#[test]
fn presentation_mode_accepts_named_shader_presets() {
    assert_eq!(
        PresentationMode::from_value(Some("sharp")),
        PresentationMode::Sharp
    );
    assert_eq!(
        PresentationMode::from_value(Some("crt")),
        PresentationMode::Crt
    );
    assert_eq!(
        PresentationMode::from_value(Some("soft")),
        PresentationMode::Off
    );
}

#[test]
fn presentation_mode_cycles_through_runtime_hotkey_order() {
    assert_eq!(PresentationMode::Off.next(), PresentationMode::Sharp);
    assert_eq!(PresentationMode::Sharp.next(), PresentationMode::Crt);
    assert_eq!(PresentationMode::Crt.next(), PresentationMode::Off);
}

#[test]
fn presentation_enhancement_modes_default_to_off() {
    assert_eq!(LightingMode::from_value(None), LightingMode::Off);
    assert_eq!(
        LightingMode::from_value(Some("ambient")),
        LightingMode::Ambient
    );
    assert_eq!(
        LightingMode::from_value(Some("dynamic")),
        LightingMode::Dynamic
    );
    assert_eq!(LightingMode::from_value(Some("bogus")), LightingMode::Off);

    assert_eq!(ShadowMode::from_value(None), ShadowMode::Off);
    assert_eq!(ShadowMode::from_value(Some("soft")), ShadowMode::Off);
    assert_eq!(ShadowMode::from_value(Some("raycast")), ShadowMode::Raycast);
    assert_eq!(ShadowMode::from_value(Some("bogus")), ShadowMode::Off);
}

#[test]
fn lighting_and_shadow_modes_cycle_through_runtime_hotkey_order() {
    assert_eq!(LightingMode::Off.next(), LightingMode::Ambient);
    assert_eq!(LightingMode::Ambient.next(), LightingMode::Dynamic);
    assert_eq!(LightingMode::Dynamic.next(), LightingMode::Off);

    assert_eq!(ShadowMode::Off.next(), ShadowMode::Raycast);
    assert_eq!(ShadowMode::Raycast.next(), ShadowMode::Off);
}

#[test]
fn presentation_params_pack_shader_mode_words() {
    assert_eq!(
        PresentationParams::new(PresentationMode::Off, LightingMode::Off, ShadowMode::Off)
            .as_words(),
        [0, 0, 0, 0]
    );
    assert_eq!(
        PresentationParams::new(
            PresentationMode::Crt,
            LightingMode::Dynamic,
            ShadowMode::Raycast,
        )
        .as_words(),
        [2, 2, 2, 0]
    );
}

#[test]
fn runtime_settings_map_to_renderer_presentation_params() {
    let settings = RendererRuntimeSettings {
        presentation: RendererPresentationChoice::Crt,
        lighting: RendererLightingChoice::Dynamic,
        shadows: RendererShadowChoice::Raycast,
        viewport: RendererViewportChoice::Integer,
    };
    let params = PresentationParams::from_runtime_settings(settings);
    assert_eq!(params.presentation, PresentationMode::Crt);
    assert_eq!(params.lighting, LightingMode::Dynamic);
    assert_eq!(params.shadows, ShadowMode::Raycast);
}

#[test]
fn menu_overlay_lines_use_resume_first_play_tab() {
    let menu = MenuOverlayModel::resume_first_play_tab();
    let lines = menu_overlay_lines(&menu);
    assert_eq!(lines[0], "PLAY  VIDEO  CONTROLS  DEV MAP");
    assert_eq!(lines[1], "> RESUME QUEST");
    assert!(lines.contains(&"DEVELOPER MAP"));
}

#[test]
fn menu_overlay_pixels_include_panel_border_and_text() {
    let menu = MenuOverlayModel::resume_first_play_tab();
    let pixels = build_menu_overlay_pixels(&menu, 256, 224);
    assert_eq!(pixels.len(), 256 * 224);
    assert!(pixels.contains(&MENU_COLOR_PANEL));
    assert!(pixels.contains(&MENU_COLOR_BORDER));
    assert!(pixels.contains(&MENU_COLOR_TEXT));
}

#[test]
fn developer_menu_overlay_paints_thumbnail_and_detail_panel() {
    let menu = MenuOverlayModel {
        tab: MenuOverlayTab::DeveloperMap,
        selected_index: 0,
        lines: vec![
            "PLAY  VIDEO  CONTROLS  DEV MAP",
            "> SANCTUARY",
            "  FILE SELECT",
        ],
        detail_lines: vec![
            "SANCTUARY".to_string(),
            "ROOM 0050".to_string(),
            "VERIFIED".to_string(),
        ],
        thumbnail: Some(MenuOverlayThumbnail::Sanctuary),
    };

    let pixels = build_menu_overlay_pixels(&menu, 256, 224);
    assert!(pixels.contains(&MENU_COLOR_THUMB_STONE));
    assert!(pixels.contains(&MENU_COLOR_THUMB_LIGHT));
    assert!(pixels.contains(&MENU_COLOR_TEXT));
}

#[test]
fn every_developer_thumbnail_variant_paints_preview_pixels() {
    let thumbnails = [
        MenuOverlayThumbnail::RouteStart,
        MenuOverlayThumbnail::FileSelect,
        MenuOverlayThumbnail::Sanctuary,
        MenuOverlayThumbnail::LateDungeon,
        MenuOverlayThumbnail::DevRoom,
        MenuOverlayThumbnail::LockedOverworld,
        MenuOverlayThumbnail::LockedDungeon,
    ];

    for thumbnail in thumbnails {
        let mut pixels = vec![0u32; 80 * 50];
        draw_thumbnail(&mut pixels, 80, 50, 10, 8, thumbnail);
        assert!(pixels.contains(&MENU_COLOR_BORDER));
        assert!(
            pixels
                .iter()
                .any(|pixel| *pixel != 0 && *pixel != MENU_COLOR_BORDER),
            "{thumbnail:?} did not draw distinct thumbnail pixels"
        );
    }
}

#[test]
fn presentation_params_cycle_one_runtime_dimension_at_a_time() {
    let mut params =
        PresentationParams::new(PresentationMode::Off, LightingMode::Off, ShadowMode::Off);

    params.cycle_presentation();
    assert_eq!(
        params,
        PresentationParams::new(PresentationMode::Sharp, LightingMode::Off, ShadowMode::Off)
    );

    params.cycle_lighting();
    assert_eq!(
        params,
        PresentationParams::new(
            PresentationMode::Sharp,
            LightingMode::Ambient,
            ShadowMode::Off,
        )
    );

    params.cycle_shadows();
    assert_eq!(
        params,
        PresentationParams::new(
            PresentationMode::Sharp,
            LightingMode::Ambient,
            ShadowMode::Raycast,
        )
    );
}

#[test]
fn presentation_notice_codes_track_hotkey_result_and_expire() {
    let mut notice = PresentationNotice::default();

    notice.show_presentation(PresentationMode::Crt);
    assert_eq!(notice.code(), 3);
    assert_eq!(notice.frames_remaining(), PRESENTATION_NOTICE_FRAMES);

    for _ in 0..PRESENTATION_NOTICE_FRAMES {
        notice.tick();
    }
    assert_eq!(notice.code(), 0);
    assert_eq!(notice.frames_remaining(), 0);

    notice.show_lighting(LightingMode::Dynamic);
    assert_eq!(notice.code(), 12);
    notice.show_shadows(ShadowMode::Raycast);
    assert_eq!(notice.code(), 22);
    notice.show_viewport(ViewportScaleMode::Fit);
    assert_eq!(notice.code(), 31);
}

#[test]
fn presentation_shader_applies_bloom_color_grade_only_after_enhanced_sampling() {
    let shader = include_str!("blit.wgsl");

    assert!(shader.contains("fn apply_bloom_color_grade("));
    assert!(shader.contains("color = apply_bloom_color_grade(color, in.uv);"));
    assert!(shader.contains("if params.presentation == 1u"));
    assert!(shader.contains("} else {\n        color = textureSample(t_game, s_nearest, in.uv).rgb;\n    }\n    if params.presentation != 0u"));
}

#[test]
fn presentation_shader_renders_hotkey_notice_text() {
    let shader = include_str!("blit.wgsl");

    assert!(shader.contains("notice_code: u32"));
    assert!(shader.contains("fn notice_char_code("));
    assert!(shader.contains("fn apply_notice_overlay("));
    assert!(shader.contains("color = apply_notice_overlay(color, in.pos.xy);"));
}

#[test]
fn raycast_shadow_shader_softens_occlusion_with_multiple_ray_taps() {
    let shader = include_str!("blit.wgsl");

    assert!(shader.contains("fn soft_ray_shadow("));
    assert!(shader.contains("ray_shadow(light, uv + normal * 0.004)"));
    assert!(shader.contains("ray_shadow(light, uv - normal * 0.004)"));
    assert!(shader.contains(
        "ray_shadow_amount = max(ray_shadow_amount, soft_ray_shadow(params.lights[i], uv));"
    ));
    assert!(shader.contains("if params.shadows == 2u && params.lighting == 2u"));
}

#[test]
fn dynamic_lighting_shader_samples_low_res_light_mask() {
    let shader = include_str!("blit.wgsl");

    assert!(shader.contains("light_mask: array<vec4<f32>, 56>"));
    assert!(shader.contains("fn sample_light_mask("));
    assert!(shader.contains("fn light_mask_cell("));
    assert!(shader.contains("let lift = sample_light_mask(uv);"));
    assert!(shader.contains("let warm_lift = vec3<f32>(1.0, 0.86, 0.58) * lift * 0.18;"));
    assert!(shader.contains("return color * (ambient + lift * 0.20) + warm_lift;"));
}

#[test]
fn presentation_uniform_bytes_include_light_count_and_vectors() {
    let params = PresentationParams::new(
        PresentationMode::Crt,
        LightingMode::Dynamic,
        ShadowMode::Raycast,
    );
    let light = PresentationLight {
        x: 0.25,
        y: 0.5,
        radius: 0.2,
        intensity: 0.4,
    };

    let bytes = build_presentation_uniform_bytes(
        params,
        PresentationContext::default(),
        &[light],
        &[0; PRESENTATION_OCCLUDER_WORDS],
    );

    assert_eq!(bytes.len(), PRESENTATION_UNIFORM_BYTES);
    assert_eq!(u32::from_ne_bytes(bytes[0..4].try_into().unwrap()), 2);
    assert_eq!(u32::from_ne_bytes(bytes[4..8].try_into().unwrap()), 2);
    assert_eq!(u32::from_ne_bytes(bytes[8..12].try_into().unwrap()), 2);
    assert_eq!(u32::from_ne_bytes(bytes[12..16].try_into().unwrap()), 1);
    assert_eq!(u32::from_ne_bytes(bytes[16..20].try_into().unwrap()), 0);
    assert_eq!(f32::from_ne_bytes(bytes[32..36].try_into().unwrap()), 0.25);
    assert_eq!(f32::from_ne_bytes(bytes[36..40].try_into().unwrap()), 0.5);
    assert_eq!(f32::from_ne_bytes(bytes[40..44].try_into().unwrap()), 0.2);
    assert_eq!(f32::from_ne_bytes(bytes[44..48].try_into().unwrap()), 0.4);
}

#[test]
fn low_res_light_mask_uses_soft_radial_falloff() {
    let light = PresentationLight {
        x: 0.5,
        y: 0.5,
        radius: 0.25,
        intensity: 0.6,
    };

    let mask = build_low_res_light_mask(&[light]);
    let center = mask[(PRESENTATION_LIGHT_MASK_GRID_H / 2) * PRESENTATION_LIGHT_MASK_GRID_W
        + PRESENTATION_LIGHT_MASK_GRID_W / 2];
    let corner = mask[0];

    assert_eq!(mask.len(), PRESENTATION_LIGHT_MASK_CELLS);
    assert!(center > 0.45, "center lift was {center}");
    assert_eq!(corner, 0.0);
}

#[test]
fn presentation_uniform_packs_low_res_light_mask_after_occluders() {
    let params = PresentationParams::new(
        PresentationMode::Crt,
        LightingMode::Dynamic,
        ShadowMode::Off,
    );
    let light = PresentationLight {
        x: 0.5,
        y: 0.5,
        radius: 0.25,
        intensity: 0.6,
    };

    let bytes = build_presentation_uniform_bytes(
        params,
        PresentationContext::default(),
        &[light],
        &[0; PRESENTATION_OCCLUDER_WORDS],
    );
    let mask_offset = 32 + MAX_PRESENTATION_LIGHTS * 16 + PRESENTATION_OCCLUDER_WORDS * 4;
    let mask = &bytes[mask_offset..];
    let center_index = (PRESENTATION_LIGHT_MASK_GRID_H / 2) * PRESENTATION_LIGHT_MASK_GRID_W
        + PRESENTATION_LIGHT_MASK_GRID_W / 2;
    let center_offset = center_index * 4;
    let center = f32::from_ne_bytes(mask[center_offset..center_offset + 4].try_into().unwrap());

    assert_eq!(bytes.len(), PRESENTATION_UNIFORM_BYTES);
    assert_eq!(mask.len(), PRESENTATION_LIGHT_MASK_VECS * 16);
    assert!(center > 0.45, "center mask lift was {center}");
}

#[test]
fn presentation_uniform_marks_dungeon_context() {
    let params = PresentationParams::new(
        PresentationMode::Off,
        LightingMode::Ambient,
        ShadowMode::Off,
    );
    let context = PresentationContext { in_dungeon: true };

    let bytes = build_presentation_uniform_bytes(
        params,
        context,
        &[],
        &[0; PRESENTATION_OCCLUDER_WORDS],
    );

    assert_eq!(u32::from_ne_bytes(bytes[16..20].try_into().unwrap()), 1);
}

#[test]
fn upload_frame_swaps_bgr_to_rgb() {
    // PPU pixel 0xFF_10_20_30 (R=0x10, G=0x20, B=0x30)
    // to_le_bytes → [0x30, 0x20, 0x10, 0xFF]
    // after swap  → [0x10, 0x20, 0x30, 0xFF] (RGBA for Rgba8Unorm)
    let pixels = [0xFF_10_20_30u32];
    let mut buf = vec![0u8; 4];
    for (dst, &src) in buf.chunks_exact_mut(4).zip(pixels.iter()) {
        let [b, g, r, a] = src.to_le_bytes();
        dst[0] = r;
        dst[1] = g;
        dst[2] = b;
        dst[3] = a;
    }
    assert_eq!(buf, [0x10, 0x20, 0x30, 0xFF]);
}

#[test]
fn offscreen_readback_row_alignment() {
    // 256px wide: 256*4=1024, already a multiple of 256
    assert_eq!(
        (256u32 * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT),
        1024
    );
    // 100px wide: 100*4=400, next multiple of 256 is 512
    assert_eq!(
        (100u32 * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT),
        512
    );
    // 64px wide: 64*4=256, already aligned
    assert_eq!(
        (64u32 * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT),
        256
    );
}

// `FrameRenderer` itself needs a live winit window (real `wgpu::Surface`), so
// it can't be constructed in a headless test; exercise the size-aware
// texture-recreation logic it delegates to (`GameTexture::ensure_size`)
// directly against a device/queue, the same headless pattern
// `render_test_bg_with_rgba_override` uses for `GpuFrameRenderer`.
#[test]
fn game_texture_recreates_only_on_size_change() {
    let instance = create_wgpu_instance();
    let (_adapter, device, queue) = pollster::block_on(create_device_queue(&instance, None));
    let presentation_params = PresentationParams::from_env();
    let (texture, bind_group_layout, bind_group, presentation_buf) =
        create_game_texture_resources(&device, 256, 224, presentation_params);
    let mut game_texture = GameTexture {
        texture,
        bind_group,
        width: 256,
        height: 224,
    };
    assert_eq!(game_texture.texture.size().width, 256);
    assert_eq!(game_texture.texture.size().height, 224);

    // A live 2× HD frame (`render_modern_frame_full_scaled(…, 2)`) is
    // 512×448 — the size the texture must grow to.
    let hd_rgba = crate::modern_software::render_modern_frame_full_scaled(
        &crate::modern_frame::ModernFrame::empty(),
        &[],
        &[],
        &crate::modern_hd_overrides::HdOverrideCtx::disabled(),
        2,
    );
    assert_eq!(hd_rgba.len(), 512 * 448 * 4);

    let recreated = game_texture.ensure_size(
        &device,
        &bind_group_layout,
        &presentation_buf,
        presentation_params.presentation,
        512,
        448,
    );
    assert!(recreated, "texture must recreate when the frame size grows");
    assert_eq!(game_texture.texture.size().width, 512);
    assert_eq!(game_texture.texture.size().height, 448);
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &game_texture.texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        &hd_rgba,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(512 * 4),
            rows_per_image: None,
        },
        wgpu::Extent3d {
            width: 512,
            height: 448,
            depth_or_array_layers: 1,
        },
    );

    // Guard: re-requesting the SAME size must not recreate (no per-frame churn).
    let recreated_again = game_texture.ensure_size(
        &device,
        &bind_group_layout,
        &presentation_buf,
        presentation_params.presentation,
        512,
        448,
    );
    assert!(
        !recreated_again,
        "unchanged size must not recreate the texture"
    );
}
