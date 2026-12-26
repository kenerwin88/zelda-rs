use super::*;
use crate::modern_frame::{ModernBgLayer, ModernFrame, ModernTileInstance};
use crate::modern_software::{render_modern_frame_software, VariantAtlasRenderStats};

#[test]
fn variant_render_path_names_live_renderer_fallback_choices() {
    let empty = VariantAtlasRenderStats::default();
    assert_eq!(
        live_variant_render_path(&empty),
        ModernVariantRenderPath::EffectMaterialMode1Order
    );

    let stable_only = VariantAtlasRenderStats {
        stable_draws: 1,
        ..Default::default()
    };
    assert_eq!(
        live_variant_render_path(&stable_only),
        ModernVariantRenderPath::StableVariantFrame
    );

    let all_effect = VariantAtlasRenderStats {
        stable_draws: 1,
        effect_draws: 1,
        effect_material_draws: 1,
        ..Default::default()
    };
    assert_eq!(
        live_variant_render_path(&all_effect),
        ModernVariantRenderPath::EffectMaterialMode1Order
    );

    let mixed_stable_effect = VariantAtlasRenderStats {
        stable_draws: 2,
        effect_draws: 1,
        effect_material_draws: 1,
        ..Default::default()
    };
    assert_eq!(
        live_variant_render_path(&mixed_stable_effect),
        ModernVariantRenderPath::EffectMaterialWithStableOverlay
    );

    let live_index = VariantAtlasRenderStats {
        missing_art_draws: 1,
        ..Default::default()
    };
    assert_eq!(
        live_variant_render_path(&live_index),
        ModernVariantRenderPath::LiveIndexBaseWithOverlay
    );

    let live_cgram_material = VariantAtlasRenderStats {
        fallback_draws: 1,
        dynamic_material_draws: 1,
        dynamic_material_fallback_draws: 1,
        dynamic_material_fallback_missing_effect_draws: 1,
        ..Default::default()
    };
    assert_eq!(
        live_variant_render_path(&live_cgram_material),
        ModernVariantRenderPath::EffectMaterialMode1Order
    );

    let stable_with_live_cgram_material = VariantAtlasRenderStats {
        stable_draws: 1,
        fallback_draws: 1,
        dynamic_material_draws: 1,
        dynamic_material_fallback_draws: 1,
        dynamic_material_fallback_missing_effect_draws: 1,
        ..Default::default()
    };
    assert_eq!(
        live_variant_render_path(&stable_with_live_cgram_material),
        ModernVariantRenderPath::EffectMaterialWithStableOverlay
    );
}

#[test]
fn headless_gpu_variant_draws_vwf_glyph_runs_from_source_png_entries() {
    // The hi-res VWF glyph overlay is an opt-in enhancement (off at 1x parity); this test
    // exercises the enhancement path, so it enables the overlay explicitly.
    // SAFETY: this test sets the switch before any renderer thread reads the
    // environment; the test harness runs it on a single thread.
    unsafe { std::env::set_var("ZELDA3_VWF_HD_GLYPHS", "1") };
    use crate::modern_frame::ModernVwfGlyphRun;
    use crate::modern_variant_atlas::{
        dialogue_text_color_palette_name, dialogue_vwf_variant_key, DialogueVwfGlyphAtlas,
        DialogueVwfGlyphCell, ModernVariantAtlas, VariantAtlasEntry,
        DIALOGUE_TEXT_MAIN_PALETTE,
    };

    fn vwf_entry(code: u16, quadrant: u16, palette: &str, rect: [u32; 4]) -> VariantAtlasEntry {
        VariantAtlasEntry {
            id: format!("dialogue_vwf:kDialogueVwfGlyphs:pack{code}:tile{quadrant}:2bpp"),
            key: dialogue_vwf_variant_key(code, quadrant, palette),
            rect,
            sha1: format!("test:{quadrant}:{palette}"),
            duplicate_of: None,
            dynamic_policy: "stable".to_string(),
            runtime_material: None,
            runtime_colors_per_row: None,
            source_hflip: false,
            source_vflip: false,
        }
    }

    let mut rgba = vec![0u8; 16 * 16 * 4];
    let main_src = (3 * 16 + 2) * 4;
    rgba[main_src..main_src + 4].copy_from_slice(&[248, 248, 248, 255]);
    let color_src = (3 * 16 + 10) * 4;
    rgba[color_src..color_src + 4].copy_from_slice(&[248, 64, 64, 255]);
    let color_palette = dialogue_text_color_palette_name(7);
    let mut entries = (0..4)
        .map(|quadrant| {
            vwf_entry(
                0x41,
                quadrant,
                DIALOGUE_TEXT_MAIN_PALETTE,
                [
                    u32::from(quadrant & 1) * 8,
                    u32::from(quadrant >> 1) * 8,
                    8,
                    8,
                ],
            )
        })
        .collect::<Vec<_>>();
    entries.push(vwf_entry(0x41, 0, &color_palette, [8, 0, 8, 8]));
    let atlas = ModernVariantAtlas {
        width: 16,
        height: 16,
        rgba,
        entries,
        effects: Vec::new(),
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: Some(DialogueVwfGlyphAtlas {
            width: 16,
            height: 16,
            rgba: Vec::new(),
            glyphs: vec![DialogueVwfGlyphCell {
                code: 0x41,
                hex: "41".to_string(),
                width: 8,
                palette: DIALOGUE_TEXT_MAIN_PALETTE.to_string(),
                rect: [0, 0, 16, 16],
                indices: Vec::new(),
            }],
        }),
    };
    let mut frame = ModernFrame::empty();
    frame.bg3_vwf_glyph_runs.push(ModernVwfGlyphRun {
        glyph_code: 0xee,
        screen_x: 40,
        screen_y: 40,
        width: 8,
        dialogue_offset: None,
        dialogue_ir_kind: None,
        dialogue_color: None,
    });
    frame
        .dialogue_layout_vwf_glyph_runs
        .push(ModernVwfGlyphRun {
            glyph_code: 0x41,
            screen_x: 10,
            screen_y: 20,
            width: 8,
            dialogue_offset: Some(0x12),
            dialogue_ir_kind: Some(zelda3_dialogue::DialogueIrKind::Glyph { code: 0x41 }),
            dialogue_color: Some(7),
        });

    let renderer = ModernGpuVariantHeadless::new(&atlas);
    let (out, stats) = renderer.render_rgba(&frame, &[], &[], "unused", "unused");

    let dst = ((20 + 3) * 256 + (10 + 2)) * 4;
    assert_eq!(&out[dst..dst + 4], &[248, 64, 64, 255]);
    assert_eq!(stats.stable_preview_draws, 4);
    assert_eq!(stats.stable_draws, 4);
}

#[test]
fn variant_render_path_preserves_headless_empty_frame_path() {
    let empty = VariantAtlasRenderStats::default();
    assert_eq!(
        headless_variant_render_path(&empty),
        ModernVariantRenderPath::StableVariantFrame
    );

    let all_effect = VariantAtlasRenderStats {
        stable_draws: 1,
        effect_draws: 1,
        ..Default::default()
    };
    assert_eq!(
        headless_variant_render_path(&all_effect),
        ModernVariantRenderPath::EffectMaterialMode1Order
    );

    let live_index = VariantAtlasRenderStats {
        live_index_draws: 1,
        ..Default::default()
    };
    assert_eq!(
        headless_variant_render_path(&live_index),
        ModernVariantRenderPath::LiveIndexBaseWithOverlay
    );
}

#[test]
fn prepared_variant_render_selects_output_specific_path() {
    let frame = ModernFrame::empty();
    let stats = VariantAtlasRenderStats {
        stable_draws: 1,
        effect_draws: 1,
        effect_material_draws: 1,
        ..Default::default()
    };
    let prepared = PreparedModernVariantRender::new(
        &frame,
        &[],
        &[],
        crate::modern_variant_draw::VariantDrawPlan {
            bg: Vec::new(),
            sprites: Vec::new(),
            stats,
        },
        ModernFrame::empty(),
    );

    assert_eq!(
        prepared.render_path(PreparedModernVariantOutput::Live),
        ModernVariantRenderPath::EffectMaterialMode1Order
    );
    assert_eq!(
        prepared.render_path(PreparedModernVariantOutput::Headless),
        ModernVariantRenderPath::EffectMaterialMode1Order
    );
}

#[test]
fn prepared_variant_execution_carries_path_and_stats() {
    let frame = ModernFrame::empty();
    let stats = VariantAtlasRenderStats {
        stable_draws: 1,
        effect_draws: 1,
        effect_material_draws: 1,
        ..Default::default()
    };
    let prepared = PreparedModernVariantRender::new(
        &frame,
        &[],
        &[],
        crate::modern_variant_draw::VariantDrawPlan {
            bg: Vec::new(),
            sprites: Vec::new(),
            stats,
        },
        ModernFrame::empty(),
    );

    let mut execution =
        PreparedModernVariantExecution::new(&prepared, PreparedModernVariantOutput::Headless);
    assert_eq!(
        execution.render_path(),
        ModernVariantRenderPath::EffectMaterialMode1Order
    );

    execution.stats_mut().as_mut().gpu_prefinal_base_frames += 1;
    let finished = execution.finish();
    assert_eq!(finished.stable_draws, 1);
    assert_eq!(finished.effect_draws, 1);
    assert_eq!(finished.gpu_prefinal_base_frames, 1);
}

#[test]
fn prepared_variant_execution_prepares_mode1_effect_rank_dispatches() {
    use crate::modern_frame::{ModernIndexSpriteInstance, ModernIndexTileInstance};
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::{ModernVariantAtlas, VariantAtlasDraw};
    use crate::modern_variant_draw::{
        VariantBgDrawPacket, VariantDrawPlan, VariantSpriteDrawPacket,
    };

    let frame = ModernFrame::empty();
    let cell = ModernIndexTile {
        id: 0,
        indices: [1u8; 64],
        source_key: modern_source_key(1, 0, 0),
        hflip: false,
        vflip: false,
    };
    let bg3_low = ModernIndexTileInstance {
        cell_id: 0,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 0,
        hflip: false,
        vflip: false,
        priority: false,
    };
    let sprite_priority_two = ModernIndexSpriteInstance {
        cell_id: 0,
        screen_x: 0,
        screen_y: 0,
        palette: 0,
        priority: 2,
        hflip: false,
        vflip: false,
        row_mask: 0xff,
    };
    let stats = VariantAtlasRenderStats {
        effect_draws: 2,
        ..Default::default()
    };
    let prepared = PreparedModernVariantRender::new(
        &frame,
        &[],
        &[],
        VariantDrawPlan {
            bg: vec![VariantBgDrawPacket {
                layer_index: 2,
                cell: &cell,
                inst: &bg3_low,
                key: None,
                draw: VariantAtlasDraw::MissingArt,
            }],
            sprites: vec![VariantSpriteDrawPacket {
                cell: &cell,
                inst: &sprite_priority_two,
                key: None,
                draw: VariantAtlasDraw::MissingArt,
            }],
            stats,
        },
        ModernFrame::empty(),
    );

    let execution =
        PreparedModernVariantExecution::new(&prepared, PreparedModernVariantOutput::Live);
    let ranks = execution.mode1_effect_rank_dispatches();

    assert_eq!(ranks.len(), 10);
    assert_eq!(ranks[0].bg.len(), 1);
    assert_eq!(ranks[0].bg[0].layer_index, 2);
    assert_eq!(ranks[5].sprites.len(), 1);
    assert_eq!(ranks[5].sprites[0].inst.priority, 2);
    assert_eq!(ranks.iter().map(|rank| rank.bg.len()).sum::<usize>(), 1);
    assert_eq!(
        ranks.iter().map(|rank| rank.sprites.len()).sum::<usize>(),
        1
    );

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
    let render_plan = execution.mode1_effect_render_plan(&atlas);
    let rank_plans = render_plan.rank_plans();

    assert!(!render_plan.needs_empty_frame_fallback());
    assert_eq!(rank_plans.len(), 10);
    assert_eq!(rank_plans[0].rank_index(), 0);
    assert!(!rank_plans[0].rendered_before());
    assert_eq!(rank_plans[0].kinds(), vec![GpuWorkItemKind::BgEffect]);
    assert_eq!(rank_plans[1].rank_index(), 1);
    assert!(rank_plans[1].rendered_before());
    assert!(rank_plans[1].is_empty());
    assert_eq!(rank_plans[5].rank_index(), 5);
    assert!(rank_plans[5].rendered_before());
    assert!(rank_plans[5].is_empty());

    let steps = render_plan.steps();
    assert_eq!(steps.len(), 10);
    assert_eq!(
        steps[0],
        PreparedMode1EffectRenderStepKind::Rank {
            rank_index: 0,
            is_empty: false,
            rendered_before: false,
        }
    );
    assert_eq!(
        steps[1],
        PreparedMode1EffectRenderStepKind::Rank {
            rank_index: 1,
            is_empty: true,
            rendered_before: true,
        }
    );
    assert!(!steps
        .iter()
        .any(|step| matches!(step, PreparedMode1EffectRenderStepKind::EmptyFrameFallback)));
    assert_eq!(
        execution.mode1_effect_render_plan(&atlas).into_step_kinds(),
        steps
    );
    assert_eq!(
        execution
            .mode1_effect_render_plan(&atlas)
            .into_command_kinds(),
        vec![PreparedMode1EffectRenderCommandKind::Work {
            source: Mode1EffectCommandSource::Rank(0),
            command: ModernGpuWorkCommandKind {
                target_load: ModernGpuCommandLoad::ClearFrame,
                work_item: GpuWorkItemKind::BgEffect,
            },
        }]
    );
}

#[test]
fn prepared_variant_execution_prepares_mode1_empty_frame_fallback() {
    use crate::modern_variant_atlas::ModernVariantAtlas;
    use crate::modern_variant_draw::VariantDrawPlan;

    let frame = ModernFrame::empty();
    let stats = VariantAtlasRenderStats::default();
    let prepared = PreparedModernVariantRender::new(
        &frame,
        &[],
        &[],
        VariantDrawPlan {
            bg: Vec::new(),
            sprites: Vec::new(),
            stats,
        },
        ModernFrame::empty(),
    );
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

    let execution =
        PreparedModernVariantExecution::new(&prepared, PreparedModernVariantOutput::Live);
    let render_plan = execution.mode1_effect_render_plan(&atlas);

    assert!(render_plan.needs_empty_frame_fallback());
    assert_eq!(render_plan.rank_plans().len(), 10);
    assert!(render_plan.rank_plans().iter().all(|rank| rank.is_empty()));
    assert!(render_plan
        .rank_plans()
        .iter()
        .all(|rank| !rank.rendered_before()));
    let steps = render_plan.steps();
    assert_eq!(steps.len(), 11);
    assert_eq!(
        steps.last(),
        Some(&PreparedMode1EffectRenderStepKind::EmptyFrameFallback)
    );
    assert_eq!(
        execution.mode1_effect_render_plan(&atlas).into_step_kinds(),
        steps
    );
    assert_eq!(
        execution
            .mode1_effect_render_plan(&atlas)
            .into_command_kinds(),
        vec![PreparedMode1EffectRenderCommandKind::Work {
            source: Mode1EffectCommandSource::EmptyFrameFallback,
            command: ModernGpuWorkCommandKind {
                target_load: ModernGpuCommandLoad::ClearFrame,
                work_item: GpuWorkItemKind::ClearBackdrop,
            },
        }]
    );
}

#[test]
fn live_overlay_stats_helper_records_selection_counters_without_draws() {
    let mut stats = VariantAtlasRenderStats {
        mixed_overlay_bg_effect_draws: 3,
        ..Default::default()
    };
    let overlay = MixedVariantOverlayBgSelection {
        candidates: 4,
        culled_invisible_main: 1,
        reject_complex_frame: 2,
        reject_complex_brightness: 3,
        reject_complex_invalid_layer: 4,
        reject_complex_mosaic: 5,
        reject_complex_sub_window: 6,
        reject_complex_effect_bounds: 7,
        reject_complex_scanline_main: 8,
        reject_complex_layer_window: 9,
        reject_complex_color_math: 10,
        reject_complex_color_math_clip: 11,
        reject_complex_color_math_subscreen: 12,
        reject_complex_color_math_fixed_color: 13,
        reject_cgram_mismatch: 14,
        reject_overlap: 15,
        ..Default::default()
    };

    record_live_mixed_overlay_bg_effect_selection_stats(&mut stats, &overlay);

    assert_eq!(stats.mixed_overlay_bg_effect_draws, 3);
    assert_eq!(stats.mixed_overlay_bg_effect_candidates, 4);
    assert_eq!(stats.mixed_overlay_bg_effect_culled_invisible_main, 1);
    assert_eq!(stats.mixed_overlay_bg_effect_reject_complex_frame, 2);
    assert_eq!(stats.mixed_overlay_bg_effect_reject_complex_brightness, 3);
    assert_eq!(
        stats.mixed_overlay_bg_effect_reject_complex_invalid_layer,
        4
    );
    assert_eq!(stats.mixed_overlay_bg_effect_reject_complex_mosaic, 5);
    assert_eq!(stats.mixed_overlay_bg_effect_reject_complex_sub_window, 6);
    assert_eq!(
        stats.mixed_overlay_bg_effect_reject_complex_effect_bounds,
        7
    );
    assert_eq!(
        stats.mixed_overlay_bg_effect_reject_complex_scanline_main,
        8
    );
    assert_eq!(stats.mixed_overlay_bg_effect_reject_complex_layer_window, 9);
    assert_eq!(stats.mixed_overlay_bg_effect_reject_complex_color_math, 10);
    assert_eq!(
        stats.mixed_overlay_bg_effect_reject_complex_color_math_clip,
        11
    );
    assert_eq!(
        stats.mixed_overlay_bg_effect_reject_complex_color_math_subscreen,
        12
    );
    assert_eq!(
        stats.mixed_overlay_bg_effect_reject_complex_color_math_fixed_color,
        13
    );
    assert_eq!(stats.mixed_overlay_bg_effect_reject_cgram_mismatch, 14);
    assert_eq!(stats.mixed_overlay_bg_effect_reject_overlap, 15);
}

#[test]
fn modern_gpu_one_tile_matches_software() {
    pollster::block_on(async {
        let instance = crate::create_wgpu_instance();
        let (_adapter, device, queue) = crate::create_device_queue(&instance, None).await;

        // 8x8 atlas: one solid red opaque tile.
        let atlas_rgba: Vec<u8> = {
            let mut v = vec![0u8; 8 * 8 * 4];
            for px in v.chunks_exact_mut(4) {
                px.copy_from_slice(&[255, 0, 0, 0xff]);
            }
            v
        };
        let atlas_asset = ModernTileAtlasAsset {
            tile_width_px: 8,
            tile_height_px: 8,
            atlas_scale: 1,
            width_px: 8,
            height_px: 8,
            rgba: atlas_rgba.clone(),
            entries: Vec::new(),
        };

        // One tile at (0,0) on enabled main layer 0, opaque (no transparency).
        let mut frame = ModernFrame::empty();
        let mut layer = ModernBgLayer::new(0);
        layer.enabled_main = true;
        layer.tiles.push(ModernTileInstance {
            atlas_id: 0,
            atlas_x_px: 0,
            atlas_y_px: 0,
            atlas_width_px: 8,
            atlas_height_px: 8,
            screen_width_px: 8,
            screen_height_px: 8,
            screen_x: 0,
            screen_y: 0,
            palette: 0,
            priority: 0,
            hflip: false,
            vflip: false,
            transparent_color_zero: false,
        });
        frame.bg_layers[0] = layer;

        let renderer = ModernGpuRenderer::new(
            &device,
            &queue,
            &atlas_asset,
            wgpu::TextureFormat::Rgba8Unorm,
        );

        // Render target: exact game resolution, readable back.
        let width = 256u32;
        let height = 224u32;
        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("modern_gpu_test_target"),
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

        renderer.render(&device, &queue, &frame, &view);

        // Read back the rendered pixels. 256*4 = 1024 is already a multiple of
        // COPY_BYTES_PER_ROW_ALIGNMENT (256), so there is no row padding.
        let bytes_per_row = width * 4;
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("modern_gpu_test_readback"),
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

        let software_rgba = render_modern_frame_software(&frame, &atlas_rgba, 8, 8);

        assert_eq!(gpu_rgba, software_rgba);
    });
}

#[test]
fn modern_gpu_compositor_forced_blank_uses_screen_builder() {
    pollster::block_on(async {
        let instance = crate::create_wgpu_instance();
        let (_adapter, device, queue) = crate::create_device_queue(&instance, None).await;
        let compositor =
            ModernGpuCompositor::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("modern_gpu_forced_blank_screen_builder_test_target"),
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
        let mut frame = ModernFrame::empty();
        frame.forced_blank = true;

        assert!(compositor.render(&device, &queue, &frame, &[], &[], &target));
    });
}

#[test]
fn modern_gpu_downsampled_tile_matches_software() {
    pollster::block_on(async {
        let instance = crate::create_wgpu_instance();
        let (_adapter, device, queue) = crate::create_device_queue(&instance, None).await;

        // 32x32 atlas = 4x nearest upscale of a pixel-distinct 8x8 pattern.
        const SCALE: usize = 4;
        const SRC: usize = 8 * SCALE;
        let pattern = |x: usize, y: usize| -> [u8; 4] {
            [(x as u8) * 30 + 5, (y as u8) * 30 + 7, 100, 0xff]
        };
        let mut atlas_rgba = vec![0u8; SRC * SRC * 4];
        for ay in 0..SRC {
            for ax in 0..SRC {
                let px = pattern(ax / SCALE, ay / SCALE);
                let o = (ay * SRC + ax) * 4;
                atlas_rgba[o..o + 4].copy_from_slice(&px);
            }
        }
        let atlas_asset = ModernTileAtlasAsset {
            tile_width_px: 8,
            tile_height_px: 8,
            atlas_scale: SCALE as u16,
            width_px: SRC as u32,
            height_px: SRC as u32,
            rgba: atlas_rgba.clone(),
            entries: Vec::new(),
        };

        // One tile: 32x32 source rect downsampled into an 8x8 footprint.
        let mut frame = ModernFrame::empty();
        let mut layer = ModernBgLayer::new(0);
        layer.enabled_main = true;
        layer.tiles.push(ModernTileInstance {
            atlas_id: 0,
            atlas_x_px: 0,
            atlas_y_px: 0,
            atlas_width_px: SRC as u16,
            atlas_height_px: SRC as u16,
            screen_width_px: 8,
            screen_height_px: 8,
            screen_x: 0,
            screen_y: 0,
            palette: 0,
            priority: 0,
            hflip: false,
            vflip: false,
            transparent_color_zero: false,
        });
        frame.bg_layers[0] = layer;

        let renderer = ModernGpuRenderer::new(
            &device,
            &queue,
            &atlas_asset,
            wgpu::TextureFormat::Rgba8Unorm,
        );

        let width = 256u32;
        let height = 224u32;
        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("modern_gpu_downsample_test_target"),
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

        renderer.render(&device, &queue, &frame, &view);

        let bytes_per_row = width * 4;
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("modern_gpu_downsample_test_readback"),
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

        let software_rgba =
            render_modern_frame_software(&frame, &atlas_rgba, SRC as u16, SRC as u16);

        assert_eq!(gpu_rgba, software_rgba);
    });
}

#[test]
fn modern_gpu_indexed_matches_software() {
    use crate::modern_frame::ModernIndexTileInstance;
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_software::render_modern_frame_software_indexed;

    pollster::block_on(async {
        let instance = crate::create_wgpu_instance();
        let (_adapter, device, queue) = crate::create_device_queue(&instance, None).await;

        // Same synthetic cells + frame as the Task 5 software test.
        let mut indices = [0u8; 64];
        indices[0] = 1; // pixel (0,0)
        indices[1] = 2; // pixel (1,0)
        let cells = vec![ModernIndexTile {
            id: 0,
            indices,
            source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
            hflip: false,
            vflip: false,
        }];

        let mut frame = ModernFrame::empty();
        frame.backdrop_color_rgba = [0, 0, 0, 0xff];
        frame.cgram_rgba[3 * 16 + 1] = [10, 20, 30, 0xff];
        frame.cgram_rgba[3 * 16 + 2] = [40, 50, 60, 0xff];

        let mut layer = ModernBgLayer::new(0);
        layer.enabled_main = true;
        layer.index_tiles.push(ModernIndexTileInstance {
            cell_id: 0,
            source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
            screen_x: 0,
            screen_y: 0,
            palette: 3,
            hflip: false,
            vflip: false,
            priority: false,
        });
        frame.bg_layers[0] = layer;

        let renderer =
            ModernGpuIndexRenderer::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);

        let width = 256u32;
        let height = 224u32;
        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("modern_gpu_index_test_target"),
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

        renderer.render(&device, &queue, &cells, &frame, &view);

        let bytes_per_row = width * 4;
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("modern_gpu_index_test_readback"),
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

        let software_rgba = render_modern_frame_software_indexed(&frame, &cells);

        assert_eq!(gpu_rgba.len(), software_rgba.len());
        assert_eq!(gpu_rgba, software_rgba);
    });
}

#[test]
fn modern_gpu_compositor_matches_full_software_basic_bg_obj() {
    use crate::modern_frame::{
        ModernBgLayer, ModernIndexSpriteInstance, ModernIndexTileInstance,
    };
    use crate::modern_hd_overrides::NO_SOURCE_KEY;
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_software::render_modern_frame_full;

    let mut a = [0u8; 64];
    a[0] = 1;
    a[9] = 2;
    let mut b = [0u8; 64];
    b[63] = 3;
    let bg_cells = vec![
        ModernIndexTile {
            id: 0,
            indices: a,
            source_key: NO_SOURCE_KEY,
            hflip: false,
            vflip: false,
        },
        ModernIndexTile {
            id: 1,
            indices: b,
            source_key: NO_SOURCE_KEY,
            hflip: false,
            vflip: false,
        },
    ];

    let mut s0 = [0u8; 64];
    s0[0] = 4;
    let mut s1 = [0u8; 64];
    s1[7] = 5;
    let sprite_cells = vec![
        ModernIndexTile {
            id: 0,
            indices: s0,
            source_key: NO_SOURCE_KEY,
            hflip: false,
            vflip: false,
        },
        ModernIndexTile {
            id: 1,
            indices: s1,
            source_key: NO_SOURCE_KEY,
            hflip: false,
            vflip: false,
        },
    ];

    let mut frame = ModernFrame::empty();
    frame.backdrop_color_rgba = [0, 0, 0, 0xff];
    frame.cgram_rgba[3 * 16 + 1] = [10, 20, 30, 0xff];
    frame.cgram_rgba[3 * 16 + 2] = [40, 50, 60, 0xff];
    frame.cgram_rgba[3 * 16 + 3] = [70, 80, 90, 0xff];
    frame.cgram_rgba[0x80 + 16 + 4] = [100, 110, 120, 0xff];
    frame.cgram_rgba[0x80 + 16 + 5] = [130, 140, 150, 0xff];

    let mut layer = ModernBgLayer::new(0);
    layer.enabled_main = true;
    layer.index_tiles.push(ModernIndexTileInstance {
        cell_id: 0,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 3,
        hflip: false,
        vflip: false,
        priority: false,
    });
    layer.index_tiles.push(ModernIndexTileInstance {
        cell_id: 1,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 16,
        screen_y: 8,
        palette: 3,
        hflip: false,
        vflip: false,
        priority: false,
    });
    frame.bg_layers[0] = layer;

    frame.index_sprites.push(ModernIndexSpriteInstance {
        cell_id: 0,
        screen_x: 40,
        screen_y: 40,
        palette: 1,
        priority: 0,
        hflip: false,
        vflip: false,
        row_mask: 0xff,
    });
    frame.index_sprites.push(ModernIndexSpriteInstance {
        cell_id: 1,
        screen_x: 48,
        screen_y: 40,
        palette: 1,
        priority: 0,
        hflip: true,
        vflip: true,
        row_mask: 0xff,
    });
    frame.screen_enabled_main = 0x11; // BG1 + OBJ.
    frame.brightness = 15;

    let gpu = ModernGpuHeadless::new().render_rgba(&frame, &bg_cells, &sprite_cells);
    let software = render_modern_frame_full(&frame, &bg_cells, &sprite_cells);

    assert_eq!(gpu.len(), software.len());
    assert_eq!(
        gpu, software,
        "GPU compositor must match full CPU reference"
    );
}

#[test]
fn modern_gpu_screen_builder_resolves_obj_order_before_priority_slotting() {
    use crate::modern_frame::ModernIndexSpriteInstance;
    use crate::modern_hd_overrides::NO_SOURCE_KEY;
    use crate::modern_index_atlas::ModernIndexTile;

    let mut indices = [0u8; 64];
    indices[0] = 1;
    let sprite_cells = vec![ModernIndexTile {
        id: 0,
        indices,
        source_key: NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    }];

    let mut frame = ModernFrame::empty();
    frame.backdrop_color_rgba = [0, 0, 0, 0xff];
    frame.cgram_rgba[0x80 + 4 * 16 + 1] = [255, 0, 0, 0xff];
    frame.cgram_rgba[0x80 + 5 * 16 + 1] = [0, 255, 0, 0xff];
    frame.index_sprites.push(ModernIndexSpriteInstance {
        cell_id: 0,
        screen_x: 0,
        screen_y: 0,
        palette: 4,
        priority: 0,
        hflip: false,
        vflip: false,
        row_mask: 0xff,
    });
    frame.index_sprites.push(ModernIndexSpriteInstance {
        cell_id: 0,
        screen_x: 0,
        screen_y: 0,
        palette: 5,
        priority: 3,
        hflip: false,
        vflip: false,
        row_mask: 0xff,
    });
    frame.screen_enabled_main = 0x10;
    frame.brightness = 15;

    let gpu = ModernGpuHeadless::new().render_rgba(&frame, &[], &sprite_cells);
    let software = crate::modern_software::render_modern_frame_full(&frame, &[], &sprite_cells);

    assert_eq!(&software[0..3], &[255, 0, 0]);
    assert_eq!(
        &gpu[0..3],
        &[255, 0, 0],
        "GPU screen builder must resolve OBJ-vs-OBJ by OAM index before BG priority slotting"
    );
}

#[test]
fn modern_gpu_compositor_matches_full_software_color_math() {
    use crate::modern_frame::{ModernBgLayer, ModernIndexTileInstance};
    use crate::modern_hd_overrides::NO_SOURCE_KEY;
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_software::render_modern_frame_full;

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
    frame.cgram_rgba[1] = [20 << 3, 18 << 3, 16 << 3, 0xff];
    frame.cgram_rgba[16 + 1] = [10 << 3, 8 << 3, 6 << 3, 0xff];

    let mut main = ModernBgLayer::new(0);
    main.index_tiles.push(ModernIndexTileInstance {
        cell_id: 0,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 0,
        hflip: false,
        vflip: false,
        priority: false,
    });
    frame.bg_layers[0] = main;

    let mut sub = ModernBgLayer::new(1);
    sub.index_tiles.push(ModernIndexTileInstance {
        cell_id: 0,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 1,
        hflip: false,
        vflip: false,
        priority: false,
    });
    frame.bg_layers[1] = sub;

    frame.screen_enabled_main = 0x01; // BG1.
    frame.screen_enabled_sub = 0x02; // BG2.
    frame.math_enabled = 0x01; // Math on winning BG1.
    frame.add_subscreen = true;
    frame.half_color = true;
    frame.brightness = 11;

    let gpu = ModernGpuHeadless::new().render_rgba(&frame, &cells, &[]);
    let software = render_modern_frame_full(&frame, &cells, &[]);

    assert_eq!(gpu.len(), software.len());
    assert_eq!(
        &gpu[0..4],
        &software[0..4],
        "first pixel exercises sub-screen half-add plus brightness"
    );
    assert_eq!(gpu, software);
}

#[test]
fn modern_gpu_compositor_matches_full_software_layer_windows() {
    use crate::modern_frame::{
        ModernBgLayer, ModernIndexSpriteInstance, ModernIndexTileInstance,
    };
    use crate::modern_hd_overrides::NO_SOURCE_KEY;
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_software::render_modern_frame_full;

    let mut bg_indices = [0u8; 64];
    bg_indices[0] = 1;
    bg_indices[1] = 1;
    let bg_cells = vec![ModernIndexTile {
        id: 0,
        indices: bg_indices,
        source_key: NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    }];

    let mut sprite_indices = [0u8; 64];
    sprite_indices[0] = 1;
    sprite_indices[1] = 1;
    let sprite_cells = vec![ModernIndexTile {
        id: 0,
        indices: sprite_indices,
        source_key: NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    }];

    let mut frame = ModernFrame::empty();
    frame.backdrop_color_rgba = [0, 0, 0, 0xff];
    frame.cgram_rgba[1] = [80, 0, 0, 0xff];
    frame.cgram_rgba[16 + 1] = [0, 80, 0, 0xff];
    frame.cgram_rgba[0x80 + 16 + 1] = [0, 0, 80, 0xff];

    let mut main = ModernBgLayer::new(0);
    main.index_tiles.push(ModernIndexTileInstance {
        cell_id: 0,
        source_key: NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 0,
        hflip: false,
        vflip: false,
        priority: false,
    });
    frame.bg_layers[0] = main;

    let mut sub = ModernBgLayer::new(1);
    sub.index_tiles.push(ModernIndexTileInstance {
        cell_id: 0,
        source_key: NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 1,
        hflip: false,
        vflip: false,
        priority: false,
    });
    frame.bg_layers[1] = sub;

    frame.index_sprites.push(ModernIndexSpriteInstance {
        cell_id: 0,
        screen_x: 0,
        screen_y: 8,
        palette: 1,
        priority: 0,
        hflip: false,
        vflip: false,
        row_mask: 0xff,
    });

    frame.screen_enabled_main = 0x11; // BG1 + OBJ.
    frame.screen_enabled_sub = 0x02; // BG2.
    frame.math_enabled = 0x01;
    frame.add_subscreen = true;
    frame.brightness = 15;
    frame.windowsel = (0x2 << 4) | (0x2 << 16); // BG2 + OBJ W1 enabled.
    frame.screen_windowed_sub = 0x02;
    frame.screen_windowed_main = 0x10;
    frame.window_scanlines =
        vec![[0, 0, 0, 0]; usize::from(crate::modern_frame::MODERN_FRAME_HEIGHT)];

    let gpu = ModernGpuHeadless::new().render_rgba(&frame, &bg_cells, &sprite_cells);
    let software = render_modern_frame_full(&frame, &bg_cells, &sprite_cells);

    assert_eq!(&gpu[0..4], &software[0..4], "sub BG2 is masked at x=0");
    assert_eq!(&gpu[4..8], &software[4..8], "sub BG2 contributes at x=1");
    let sprite_row = 8usize * 256 * 4;
    assert_eq!(
        &gpu[sprite_row..sprite_row + 4],
        &software[sprite_row..sprite_row + 4],
        "OBJ is masked at x=0"
    );
    assert_eq!(
        &gpu[sprite_row + 4..sprite_row + 8],
        &software[sprite_row + 4..sprite_row + 8],
        "OBJ draws at x=1"
    );
    assert_eq!(gpu, software);
}

#[test]
fn modern_gpu_variant_headless_missing_tiles_fallback_matches_full_compositor() {
    use crate::modern_frame::{ModernBgLayer, ModernIndexTileInstance};
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::ModernVariantAtlas;

    let mut indices = [0u8; 64];
    indices[0] = 1;
    let cells = vec![ModernIndexTile {
        id: 0,
        indices,
        source_key: modern_source_key(1, 0, 0),
        hflip: false,
        vflip: false,
    }];

    let mut frame = ModernFrame::empty();
    frame.backdrop_color_rgba = [0, 0, 0, 0xff];
    frame.cgram_rgba[1] = [20 << 3, 18 << 3, 16 << 3, 0xff];
    frame.cgram_rgba[16 + 1] = [10 << 3, 8 << 3, 6 << 3, 0xff];

    let mut main = ModernBgLayer::new(0);
    main.enabled_main = true;
    main.index_tiles.push(ModernIndexTileInstance {
        cell_id: 0,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 0,
        hflip: false,
        vflip: false,
        priority: false,
    });
    frame.bg_layers[0] = main;

    let mut sub = ModernBgLayer::new(1);
    sub.index_tiles.push(ModernIndexTileInstance {
        cell_id: 0,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 1,
        hflip: false,
        vflip: false,
        priority: false,
    });
    frame.bg_layers[1] = sub;

    frame.screen_enabled_main = 0x01;
    frame.screen_enabled_sub = 0x02;
    frame.math_enabled = 0x01;
    frame.add_subscreen = true;
    frame.half_color = true;
    frame.brightness = 11;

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
    let full = ModernGpuHeadless::new().render_rgba(&frame, &cells, &[]);

    assert_eq!(stats.stable_draws, 0);
    assert_eq!(stats.fallback_draws, 1);
    assert_eq!(stats.dynamic_palette_draws, 0);
    assert_eq!(stats.missing_variant_draws, 1);
    assert_eq!(stats.stable_preview_draws, 0);
    assert_eq!(stats.stable_effect_draws, 0);
    assert_eq!(stats.dynamic_material_draws, 0);
    assert_eq!(stats.missing_art_draws, 1);
    assert_eq!(stats.unkeyed_fallback_draws, 0);
    assert_eq!(variant, full);
}

#[test]
fn modern_gpu_variant_headless_trace_does_not_change_render_output() {
    use crate::modern_frame::{ModernBgLayer, ModernIndexTileInstance};
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::ModernVariantAtlas;
    use crate::modern_variant_draw::{ModernDrawMaterial, VariantDrawSurface};

    let mut indices = [0u8; 64];
    indices[0] = 1;
    let cells = vec![ModernIndexTile {
        id: 0,
        indices,
        source_key: modern_source_key(1, 0, 0),
        hflip: false,
        vflip: false,
    }];

    let mut frame = ModernFrame::empty();
    frame.backdrop_color_rgba = [0, 0, 0, 0xff];
    frame.cgram_rgba[1] = [20 << 3, 18 << 3, 16 << 3, 0xff];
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
    frame.screen_enabled_main = 0x01;
    frame.brightness = 15;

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
    let headless = ModernGpuVariantHeadless::new(&atlas);
    let (untraced, untraced_stats) = headless.render_rgba(
        &frame,
        &cells,
        &[],
        "palette_dung_bg_main",
        "palette_main_spr",
    );
    let (traced, traced_stats, traces) = headless.render_rgba_with_live_index_base_and_trace(
        &frame,
        &cells,
        &[],
        &frame,
        &cells,
        &[],
        "palette_dung_bg_main",
        "palette_main_spr",
        Some((0, 0)),
    );

    assert_eq!(traced, untraced);
    assert_eq!(traced_stats, untraced_stats);
    assert_eq!(traces.len(), 1);
    let trace = &traces[0];
    assert_eq!(trace.surface, VariantDrawSurface::Bg);
    assert_eq!(trace.material, ModernDrawMaterial::MissingArt);
    assert_eq!(trace.cell_id, 0);
    assert_eq!(trace.palette_index, 1);
}

#[test]
fn modern_gpu_variant_headless_uses_live_cgram_for_sprite_effect_indices_outside_static_row() {
    use crate::modern_frame::ModernIndexSpriteInstance;
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::{
        ModernVariantAtlas, TileEffect, VariantAtlasEntry, VariantAtlasKey,
    };

    let mut sprite_indices = [0u8; 64];
    sprite_indices[0] = 9;
    let sprite_cells = vec![ModernIndexTile {
        id: 0,
        indices: sprite_indices,
        source_key: modern_source_key(2, 0, 0),
        hflip: false,
        vflip: false,
    }];
    let mut frame = ModernFrame::empty();
    frame.backdrop_color_rgba = [0, 0, 0, 0xff];
    frame.screen_enabled_main = 0x10;
    frame.cgram_rgba[0x80 + 16 + 9] = [248, 248, 248, 0xff];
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
    let atlas = ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: vec![0u8; 8 * 8 * 4],
        entries: vec![VariantAtlasEntry {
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
            sha1: "test".to_string(),
            duplicate_of: None,
            dynamic_policy: "stable".to_string(),
            runtime_material: Some("palette_lut".to_string()),
            runtime_colors_per_row: None,
            source_hflip: false,
            source_vflip: false,
        }],
        effects: vec![TileEffect {
            id: "palette_main_spr:8color:row1".to_string(),
            palette: "palette_main_spr".to_string(),
            palette_row: 1,
            colors_per_row: 8,
            index_to_rgba: vec![[0, 0, 0, 0xff]; 8],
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

    assert_eq!(stats.effect_draws, 1);
    assert_eq!(stats.effect_material_draws, 1);
    assert_eq!(stats.dynamic_material_draws, 1);
    assert_eq!(stats.fallback_draws, 0);
    assert_eq!(stats.gpu_prefinal_base_frames, 0);
    assert_eq!(stats.gpu_screen_builder_frames, 0);
    assert_eq!(stats.cpu_prefinal_composite_frames, 0);
    assert_eq!(&variant[0..4], &[255, 255, 255, 0xff]);
}

#[test]
fn modern_gpu_variant_headless_finalizes_all_material_sprite_pixels_when_color_window_clips() {
    use crate::modern_frame::ModernIndexSpriteInstance;
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::{
        ModernVariantAtlas, TileEffect, VariantAtlasEntry, VariantAtlasKey,
    };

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
    frame.screen_enabled_main = 0x10;
    frame.clip_mode = 3;
    frame.cgram_rgba[0x80 + 16 + 1] = [40, 180, 40, 0xff];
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
    let atlas = ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: vec![0u8; 8 * 8 * 4],
        entries: vec![VariantAtlasEntry {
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
            sha1: "test".to_string(),
            duplicate_of: None,
            dynamic_policy: "stable".to_string(),
            runtime_material: Some("palette_lut".to_string()),
            runtime_colors_per_row: None,
            source_hflip: false,
            source_vflip: false,
        }],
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

    let (variant, stats) = ModernGpuVariantHeadless::new(&atlas)
        .render_rgba_with_live_index_base(
            &frame,
            &[],
            &sprite_cells,
            &frame,
            &[],
            &sprite_cells,
            "palette_dung_bg_main",
            "palette_main_spr",
        );

    assert_eq!(stats.effect_draws, 1);
    assert_eq!(stats.effect_material_draws, 1);
    assert_eq!(stats.dynamic_material_draws, 1);
    assert_eq!(stats.fallback_draws, 0);
    assert_eq!(stats.gpu_prefinal_base_frames, 1);
    assert_eq!(stats.gpu_screen_builder_frames, 1);
    assert_eq!(stats.cpu_prefinal_composite_frames, 0);
    assert_eq!(&variant[0..4], &[0, 0, 0, 0xff]);
}

#[test]
fn effect_instance_packet_encodes_shared_gpu_layout() {
    let mut words = Vec::new();
    append_effect_instance_words(
        &mut words,
        EffectInstancePacket {
            cell_id: 2,
            screen_x: 12,
            screen_y: 20,
            row_mask: 0x7f,
            hflip: true,
            vflip: false,
            source_hflip: false,
            source_vflip: true,
            effect_row: 9,
        },
    );

    assert_eq!(words.len() as u64, INDEX_INSTANCE_STRIDE);
    let encoded: Vec<u32> = words
        .chunks_exact(4)
        .map(|chunk| u32::from_le_bytes(chunk.try_into().unwrap()))
        .collect();
    assert_eq!(encoded, vec![16, 0, 12, 20, 0x7f00 | 0b011, 9]);
}

#[test]
fn effect_material_packet_appends_instance_and_count() {
    let mut words = Vec::new();
    let mut count = 0;
    append_effect_material_packet_instance(
        &mut words,
        &mut count,
        EffectMaterialPacket {
            surface: EffectSurface::Sprite,
            material: EffectMaterial::LiveCgram,
            effect_row: 9,
            instance: EffectInstancePacket {
                cell_id: 2,
                screen_x: 12,
                screen_y: 20,
                row_mask: 0x7f,
                hflip: true,
                vflip: false,
                source_hflip: false,
                source_vflip: true,
                effect_row: 9,
            },
        },
        EffectSurface::Sprite,
        Some(EffectMaterial::LiveCgram),
    );

    assert_eq!(count, 1);
    assert_eq!(words.len() as u64, INDEX_INSTANCE_STRIDE);
    let encoded: Vec<u32> = words
        .chunks_exact(4)
        .map(|chunk| u32::from_le_bytes(chunk.try_into().unwrap()))
        .collect();
    assert_eq!(encoded, vec![16, 0, 12, 20, 0x7f00 | 0b011, 9]);
}

#[test]
fn effect_material_batch_tracks_flush_boundary() {
    let mut batch = EffectMaterialBatch::default();
    let static_packet = EffectMaterialPacket {
        surface: EffectSurface::Sprite,
        material: EffectMaterial::StaticEffect,
        effect_row: 2,
        instance: EffectInstancePacket {
            cell_id: 1,
            screen_x: 3,
            screen_y: 4,
            row_mask: 0xff,
            hflip: false,
            vflip: true,
            source_hflip: false,
            source_vflip: false,
            effect_row: 2,
        },
    };

    assert!(!batch.needs_flush_for(EffectMaterial::StaticEffect));
    batch.push(static_packet, EffectSurface::Sprite);

    assert_eq!(batch.material(), Some(EffectMaterial::StaticEffect));
    assert_eq!(batch.instance_count(), 1);
    assert_eq!(batch.instance_bytes().len() as u64, INDEX_INSTANCE_STRIDE);
    assert!(!batch.needs_flush_for(EffectMaterial::StaticEffect));
    assert!(batch.needs_flush_for(EffectMaterial::LiveCgram));

    batch.clear();

    assert_eq!(batch.material(), None);
    assert_eq!(batch.instance_count(), 0);
    assert!(batch.instance_bytes().is_empty());
    assert!(!batch.needs_flush_for(EffectMaterial::LiveCgram));

    batch.push(
        EffectMaterialPacket {
            surface: EffectSurface::Bg,
            material: EffectMaterial::LiveCgram,
            effect_row: 4,
            instance: EffectInstancePacket {
                cell_id: 2,
                screen_x: 5,
                screen_y: 6,
                row_mask: 0xff,
                hflip: true,
                vflip: false,
                source_hflip: true,
                source_vflip: false,
                effect_row: 4,
            },
        },
        EffectSurface::Bg,
    );

    assert_eq!(batch.material(), Some(EffectMaterial::LiveCgram));
    assert_eq!(batch.instance_count(), 1);
    assert_eq!(batch.instance_bytes().len() as u64, INDEX_INSTANCE_STRIDE);
}

#[test]
fn mode1_effect_rank_dispatches_partition_bg_and_sprites_once() {
    use crate::modern_frame::{ModernIndexSpriteInstance, ModernIndexTileInstance};
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::VariantAtlasDraw;
    use crate::modern_variant_draw::{
        VariantBgDrawPacket, VariantDrawPlan, VariantSpriteDrawPacket,
    };

    let cell = ModernIndexTile {
        id: 0,
        indices: [1u8; 64],
        source_key: modern_source_key(1, 0, 0),
        hflip: false,
        vflip: false,
    };
    let bg3_low = ModernIndexTileInstance {
        cell_id: 0,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 0,
        hflip: false,
        vflip: false,
        priority: false,
    };
    let bg1_high = ModernIndexTileInstance {
        priority: true,
        ..bg3_low
    };
    let unsupported_bg = ModernIndexTileInstance {
        priority: false,
        ..bg3_low
    };
    let sprite_priority_two = ModernIndexSpriteInstance {
        cell_id: 0,
        screen_x: 0,
        screen_y: 0,
        palette: 0,
        priority: 2,
        hflip: false,
        vflip: false,
        row_mask: 0xff,
    };
    let plan = VariantDrawPlan {
        bg: vec![
            VariantBgDrawPacket {
                layer_index: 2,
                cell: &cell,
                inst: &bg3_low,
                key: None,
                draw: VariantAtlasDraw::MissingArt,
            },
            VariantBgDrawPacket {
                layer_index: 0,
                cell: &cell,
                inst: &bg1_high,
                key: None,
                draw: VariantAtlasDraw::MissingArt,
            },
            VariantBgDrawPacket {
                layer_index: 3,
                cell: &cell,
                inst: &unsupported_bg,
                key: None,
                draw: VariantAtlasDraw::MissingArt,
            },
        ],
        sprites: vec![VariantSpriteDrawPacket {
            cell: &cell,
            inst: &sprite_priority_two,
            key: None,
            draw: VariantAtlasDraw::MissingArt,
        }],
        stats: Default::default(),
    };

    let ranks = mode1_effect_rank_dispatches(&plan, true);
    let frame = ModernFrame::empty();
    let rank0_bg_groups = ranks[0].bg_material_groups(&frame);
    let rank7_bg_groups = ranks[7].bg_material_groups(&frame);

    assert_eq!(ranks.len(), 10);
    assert_eq!(rank0_bg_groups.len(), 1);
    assert_eq!(rank0_bg_groups[0].material, EffectMaterial::StaticEffect);
    assert_eq!(rank0_bg_groups[0].packets[0].layer_index, 2);
    assert_eq!(ranks[5].sprites.len(), 1);
    assert_eq!(ranks[5].sprites[0].inst.priority, 2);
    assert_eq!(rank7_bg_groups.len(), 1);
    assert_eq!(rank7_bg_groups[0].material, EffectMaterial::StaticEffect);
    assert_eq!(rank7_bg_groups[0].packets[0].layer_index, 0);
    assert_eq!(
        ranks
            .iter()
            .flat_map(|rank| rank.bg_material_groups(&frame))
            .map(|group| group.packets.len())
            .sum::<usize>(),
        2
    );
    assert_eq!(
        ranks.iter().map(|rank| rank.sprites.len()).sum::<usize>(),
        1
    );
}

#[test]
fn overlay_bg_effect_dispatch_exposes_material_groups_in_render_order() {
    use crate::modern_frame::ModernIndexTileInstance;
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::VariantAtlasDraw;
    use crate::modern_variant_draw::VariantBgDrawPacket;

    let cell = ModernIndexTile {
        id: 0,
        indices: [1u8; 64],
        source_key: modern_source_key(1, 0, 0),
        hflip: false,
        vflip: false,
    };
    let static_inst = ModernIndexTileInstance {
        cell_id: 7,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 0,
        hflip: false,
        vflip: false,
        priority: false,
    };
    let live_inst = ModernIndexTileInstance {
        cell_id: 9,
        ..static_inst
    };
    let static_packet = VariantBgDrawPacket {
        layer_index: 0,
        cell: &cell,
        inst: &static_inst,
        key: None,
        draw: VariantAtlasDraw::MissingArt,
    };
    let live_packet = VariantBgDrawPacket {
        layer_index: 0,
        cell: &cell,
        inst: &live_inst,
        key: None,
        draw: VariantAtlasDraw::MissingArt,
    };
    let dispatch = OverlayBgEffectDispatch {
        static_bg: vec![static_packet],
        live_cgram_bg: vec![live_packet],
    };

    let groups = dispatch.material_groups().collect::<Vec<_>>();

    assert_eq!(groups.len(), 2);
    assert_eq!(groups[0].material, EffectMaterial::StaticEffect);
    assert_eq!(groups[0].packets[0].inst.cell_id, 7);
    assert_eq!(groups[1].material, EffectMaterial::LiveCgram);
    assert_eq!(groups[1].packets[0].inst.cell_id, 9);
    let render_plan = dispatch.render_plan();
    assert_eq!(render_plan.len(), 2);
    assert_eq!(
        render_plan.kinds(),
        vec![GpuWorkItemKind::BgEffect, GpuWorkItemKind::BgEffect]
    );
    assert!(matches!(
        &render_plan.work_items()[0],
        ModernGpuWorkItem::BgEffect(group)
            if group.material == EffectMaterial::StaticEffect
                && group.packets[0].inst.cell_id == 7
    ));
    assert!(matches!(
        &render_plan.work_items()[1],
        ModernGpuWorkItem::BgEffect(group)
            if group.material == EffectMaterial::LiveCgram
                && group.packets[0].inst.cell_id == 9
    ));
}

#[test]
fn bg_effect_material_packet_selects_static_or_live_rows() {
    use crate::modern_frame::ModernIndexTileInstance;
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::{
        ModernVariantAtlas, TileEffect, VariantAtlasDraw, VariantAtlasEntry, VariantAtlasKey,
    };
    use crate::modern_variant_draw::VariantBgDrawPacket;

    let entry = VariantAtlasEntry {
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
        sha1: "static".to_string(),
        duplicate_of: None,
        dynamic_policy: "stable".to_string(),
        runtime_material: Some("palette_lut".to_string()),
        runtime_colors_per_row: None,
        source_hflip: false,
        source_vflip: true,
    };
    let effect = TileEffect {
        id: "palette_dung_bg_main:8color:row2".to_string(),
        palette: "palette_dung_bg_main".to_string(),
        palette_row: 2,
        colors_per_row: 8,
        index_to_rgba: vec![[0, 0, 0, 0xff], [80, 0, 0, 0xff]],
        dynamic_policy: "stable".to_string(),
    };
    let atlas = ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: vec![0u8; 8 * 8 * 4],
        entries: vec![entry.clone()],
        effects: vec![effect.clone()],
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };
    let cell = ModernIndexTile {
        id: 0,
        indices: [1u8; 64],
        source_key: modern_source_key(1, 0, 0),
        hflip: true,
        vflip: false,
    };
    let inst = ModernIndexTileInstance {
        cell_id: 2,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 12,
        screen_y: 20,
        palette: 3,
        hflip: false,
        vflip: false,
        priority: false,
    };
    let static_packet = VariantBgDrawPacket {
        layer_index: 0,
        cell: &cell,
        inst: &inst,
        key: None,
        draw: VariantAtlasDraw::MaterialEffect {
            entry: &entry,
            effect: &effect,
        },
    };
    let static_material = static_bg_effect_material_packet(&atlas, &static_packet)
        .expect("static BG should produce a material packet");

    assert_eq!(static_material.material, EffectMaterial::StaticEffect);
    assert_eq!(static_material.surface, EffectSurface::Bg);
    assert_eq!(static_material.effect_row, 0);
    assert_eq!(
        static_material.instance,
        EffectInstancePacket {
            cell_id: 2,
            screen_x: 12,
            screen_y: 20,
            row_mask: 0xff,
            hflip: true,
            vflip: false,
            source_hflip: false,
            source_vflip: true,
            effect_row: 0,
        }
    );
    let mut static_words = Vec::new();
    append_effect_instance_words(&mut static_words, static_material.instance);
    assert_eq!(static_words.len() as u64, INDEX_INSTANCE_STRIDE);
    let static_encoded: Vec<u32> = static_words
        .chunks_exact(4)
        .map(|chunk| u32::from_le_bytes(chunk.try_into().unwrap()))
        .collect();
    assert_eq!(static_encoded, vec![16, 0, 12, 20, 0xff00 | 0b011, 0]);

    let live_packet = VariantBgDrawPacket {
        layer_index: 0,
        cell: &cell,
        inst: &inst,
        key: None,
        draw: VariantAtlasDraw::Stable { entry: &entry },
    };
    let live_material = live_cgram_bg_effect_material_packet(&live_packet)
        .expect("live BG should produce a material packet");

    assert_eq!(live_material.material, EffectMaterial::LiveCgram);
    assert_eq!(live_material.surface, EffectSurface::Bg);
    assert_eq!(live_material.effect_row, 3);

    let static_batch = bg_effect_material_batch(
        &atlas,
        BgEffectMaterialGroup {
            material: EffectMaterial::StaticEffect,
            packets: std::slice::from_ref(&static_packet),
        },
    );
    assert_eq!(static_batch.material(), Some(EffectMaterial::StaticEffect));
    assert_eq!(static_batch.instance_count(), 1);

    let live_batch = bg_effect_material_batch(
        &atlas,
        BgEffectMaterialGroup {
            material: EffectMaterial::LiveCgram,
            packets: std::slice::from_ref(&live_packet),
        },
    );
    assert_eq!(live_batch.material(), Some(EffectMaterial::LiveCgram));
    assert_eq!(live_batch.instance_count(), 1);

    let mut frame = ModernFrame::empty();
    frame.cgram_rgba[3 * 16 + 1] = [80, 0, 0, 0xff];
    let matching_groups =
        bg_effect_material_groups(&frame, std::slice::from_ref(&static_packet));
    assert_eq!(matching_groups.len(), 1);
    assert_eq!(matching_groups[0].material, EffectMaterial::StaticEffect);

    frame.cgram_rgba[3 * 16 + 1] = [0, 180, 0, 0xff];
    let live_groups = bg_effect_material_groups(&frame, std::slice::from_ref(&static_packet));
    assert_eq!(live_groups.len(), 1);
    assert_eq!(live_groups[0].material, EffectMaterial::LiveCgram);

    let dynamic_packet = VariantBgDrawPacket {
        layer_index: 0,
        cell: &cell,
        inst: &inst,
        key: None,
        draw: VariantAtlasDraw::DynamicPalette {
            entry: &entry,
            reason: crate::modern_variant_atlas::DynamicFallbackReason::MissingStableEffect,
        },
    };
    let dynamic_groups =
        bg_effect_material_groups(&frame, std::slice::from_ref(&dynamic_packet));
    assert_eq!(dynamic_groups.len(), 1);
    assert_eq!(dynamic_groups[0].material, EffectMaterial::LiveCgram);

    let dynamic_batch = bg_effect_material_batch(
        &atlas,
        BgEffectMaterialGroup {
            material: EffectMaterial::LiveCgram,
            packets: std::slice::from_ref(&dynamic_packet),
        },
    );
    assert_eq!(dynamic_batch.material(), Some(EffectMaterial::LiveCgram));
    assert_eq!(dynamic_batch.instance_count(), 1);
}

#[test]
fn sprite_effect_material_packet_selects_static_or_live_rows() {
    use crate::modern_frame::ModernIndexSpriteInstance;
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::{
        ModernVariantAtlas, TileEffect, VariantAtlasDraw, VariantAtlasEntry, VariantAtlasKey,
    };
    use crate::modern_variant_draw::VariantSpriteDrawPacket;

    let entry = VariantAtlasEntry {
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
        source_hflip: true,
        source_vflip: false,
    };
    let effect = TileEffect {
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
    };
    let atlas = ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: vec![0u8; 8 * 8 * 4],
        entries: vec![entry.clone()],
        effects: vec![effect.clone()],
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };
    let mut frame = ModernFrame::empty();
    frame.cgram_rgba[0x80 + 16 + 1] = [200, 20, 20, 0xff];
    frame.cgram_rgba[0x80 + 16 + 9] = [90, 91, 92, 0xff];

    let mut static_indices = [0u8; 64];
    static_indices[0] = 1;
    let static_cell = ModernIndexTile {
        id: 0,
        indices: static_indices,
        source_key: modern_source_key(2, 0, 0),
        hflip: false,
        vflip: false,
    };
    let static_inst = ModernIndexSpriteInstance {
        cell_id: 0,
        screen_x: 12,
        screen_y: 20,
        palette: 1,
        priority: 0,
        hflip: false,
        vflip: true,
        row_mask: 0x7f,
    };
    let static_packet = VariantSpriteDrawPacket {
        cell: &static_cell,
        inst: &static_inst,
        key: None,
        draw: VariantAtlasDraw::MaterialEffect {
            entry: &entry,
            effect: &effect,
        },
    };
    let static_material = sprite_effect_material_packet(&atlas, &frame, &static_packet)
        .expect("static sprite should produce a material packet");

    assert_eq!(static_material.material, EffectMaterial::StaticEffect);
    assert_eq!(static_material.surface, EffectSurface::Sprite);
    assert_eq!(static_material.effect_row, 0);
    assert_eq!(
        static_material.instance,
        EffectInstancePacket {
            cell_id: 0,
            screen_x: 12,
            screen_y: 20,
            row_mask: 0x7f,
            hflip: false,
            vflip: true,
            source_hflip: true,
            source_vflip: false,
            effect_row: 0,
        }
    );
    let mut static_words = Vec::new();
    append_effect_instance_words(&mut static_words, static_material.instance);
    assert_eq!(static_words.len() as u64, INDEX_INSTANCE_STRIDE);
    let static_encoded: Vec<u32> = static_words
        .chunks_exact(4)
        .map(|chunk| u32::from_le_bytes(chunk.try_into().unwrap()))
        .collect();
    assert_eq!(static_encoded, vec![0, 0, 12, 20, 0x7f00 | 0b011, 0]);

    let mut live_indices = [0u8; 64];
    live_indices[0] = 9;
    let live_cell = ModernIndexTile {
        id: 1,
        indices: live_indices,
        source_key: modern_source_key(2, 0, 1),
        hflip: false,
        vflip: false,
    };
    let live_inst = ModernIndexSpriteInstance {
        cell_id: 1,
        screen_x: 0,
        screen_y: 0,
        palette: 1,
        priority: 0,
        hflip: false,
        vflip: false,
        row_mask: 0xff,
    };
    let live_packet = VariantSpriteDrawPacket {
        cell: &live_cell,
        inst: &live_inst,
        key: None,
        draw: VariantAtlasDraw::MaterialEffect {
            entry: &entry,
            effect: &effect,
        },
    };
    let live_material = sprite_effect_material_packet(&atlas, &frame, &live_packet)
        .expect("live sprite should produce a material packet");

    assert_eq!(live_material.material, EffectMaterial::LiveCgram);
    assert_eq!(live_material.surface, EffectSurface::Sprite);
    assert_eq!(live_material.effect_row, 9);

    let dynamic_packet = VariantSpriteDrawPacket {
        cell: &live_cell,
        inst: &live_inst,
        key: None,
        draw: VariantAtlasDraw::DynamicPalette {
            entry: &entry,
            reason: crate::modern_variant_atlas::DynamicFallbackReason::MissingStableEffect,
        },
    };
    let dynamic_material = sprite_effect_material_packet(&atlas, &frame, &dynamic_packet)
        .expect("dynamic sprite should use live CGRAM material");
    assert_eq!(dynamic_material.material, EffectMaterial::LiveCgram);
    assert_eq!(dynamic_material.surface, EffectSurface::Sprite);
    assert_eq!(dynamic_material.effect_row, 9);
}

#[test]
fn sprite_effect_material_groups_preserve_contiguous_material_runs() {
    use crate::modern_frame::ModernIndexSpriteInstance;
    use crate::modern_index_atlas::ModernIndexTile;
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::{
        ModernVariantAtlas, TileEffect, VariantAtlasDraw, VariantAtlasEntry, VariantAtlasKey,
    };
    use crate::modern_variant_draw::VariantSpriteDrawPacket;

    let entry = VariantAtlasEntry {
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
    };
    let effect = TileEffect {
        id: "palette_main_spr:8color:row1".to_string(),
        palette: "palette_main_spr".to_string(),
        palette_row: 1,
        colors_per_row: 8,
        index_to_rgba: vec![[0, 0, 0, 0xff]; 8],
        dynamic_policy: "stable".to_string(),
    };
    let atlas = ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: vec![0u8; 8 * 8 * 4],
        entries: vec![entry.clone()],
        effects: vec![effect.clone()],
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };

    let mut static_indices = [0u8; 64];
    static_indices[0] = 1;
    let static_cell = ModernIndexTile {
        id: 0,
        indices: static_indices,
        source_key: modern_source_key(2, 0, 0),
        hflip: false,
        vflip: false,
    };
    let mut live_indices = [0u8; 64];
    live_indices[0] = 9;
    let live_cell = ModernIndexTile {
        id: 1,
        indices: live_indices,
        source_key: modern_source_key(2, 0, 1),
        hflip: false,
        vflip: false,
    };
    let static_a = ModernIndexSpriteInstance {
        cell_id: 0,
        screen_x: 0,
        screen_y: 0,
        palette: 1,
        priority: 0,
        hflip: false,
        vflip: false,
        row_mask: 0xff,
    };
    let live = ModernIndexSpriteInstance {
        cell_id: 1,
        ..static_a
    };
    let static_b = ModernIndexSpriteInstance {
        cell_id: 2,
        ..static_a
    };
    let packets = vec![
        VariantSpriteDrawPacket {
            cell: &static_cell,
            inst: &static_a,
            key: None,
            draw: VariantAtlasDraw::MaterialEffect {
                entry: &entry,
                effect: &effect,
            },
        },
        VariantSpriteDrawPacket {
            cell: &live_cell,
            inst: &live,
            key: None,
            draw: VariantAtlasDraw::MaterialEffect {
                entry: &entry,
                effect: &effect,
            },
        },
        VariantSpriteDrawPacket {
            cell: &static_cell,
            inst: &static_b,
            key: None,
            draw: VariantAtlasDraw::MaterialEffect {
                entry: &entry,
                effect: &effect,
            },
        },
    ];

    let frame = ModernFrame::empty();
    let groups = sprite_effect_material_groups(&frame, &atlas, &packets);

    assert_eq!(groups.len(), 3);
    assert_eq!(groups[0].material, EffectMaterial::StaticEffect);
    assert_eq!(groups[0].packets[0].inst.cell_id, 0);
    assert_eq!(groups[1].material, EffectMaterial::LiveCgram);
    assert_eq!(groups[1].packets[0].inst.cell_id, 1);
    assert_eq!(groups[2].material, EffectMaterial::StaticEffect);
    assert_eq!(groups[2].packets[0].inst.cell_id, 2);

    let sprite_only_rank = Mode1EffectRankDispatch {
        bg: Vec::new(),
        sprites: packets.clone(),
    };
    let frame = ModernFrame::empty();
    let first_rank_plan = sprite_only_rank.render_plan(&frame, &atlas, false);
    assert_eq!(first_rank_plan.len(), 2);
    assert_eq!(
        first_rank_plan.kinds(),
        vec![
            GpuWorkItemKind::ClearBackdrop,
            GpuWorkItemKind::SpriteEffects
        ]
    );
    assert!(matches!(
        first_rank_plan.work_items().first(),
        Some(ModernGpuWorkCommand {
            work_item: ModernGpuWorkItem::ClearBackdrop,
            ..
        })
    ));
    match &first_rank_plan.work_items()[1] {
        ModernGpuWorkCommand {
            work_item: ModernGpuWorkItem::SpriteEffects(groups),
            ..
        } => assert_eq!(groups.len(), 3),
        _ => panic!("sprite-only rank should submit sprite groups after clear"),
    }
    let prepared_first_rank = PreparedMode1EffectRenderPlan {
        rank_plans: vec![PreparedMode1EffectRankRenderPlan {
            rank_index: 0,
            rendered_before: false,
            render_plan: sprite_only_rank.render_plan(&frame, &atlas, false),
        }],
        needs_empty_frame_fallback: false,
    };
    assert_eq!(
        prepared_first_rank.into_command_kinds(),
        vec![
            PreparedMode1EffectRenderCommandKind::Work {
                source: Mode1EffectCommandSource::Rank(0),
                command: ModernGpuWorkCommandKind {
                    target_load: ModernGpuCommandLoad::ClearFrame,
                    work_item: GpuWorkItemKind::ClearBackdrop,
                },
            },
            PreparedMode1EffectRenderCommandKind::Work {
                source: Mode1EffectCommandSource::Rank(0),
                command: ModernGpuWorkCommandKind {
                    target_load: ModernGpuCommandLoad::Load,
                    work_item: GpuWorkItemKind::SpriteEffects,
                },
            },
        ]
    );
    let later_rank_plan = sprite_only_rank.render_plan(&frame, &atlas, true);
    assert_eq!(later_rank_plan.len(), 1);
    assert_eq!(
        later_rank_plan.kinds(),
        vec![GpuWorkItemKind::SpriteEffects]
    );
    assert!(matches!(
        later_rank_plan.work_items().first(),
        Some(ModernGpuWorkCommand {
            work_item: ModernGpuWorkItem::SpriteEffects(_),
            ..
        })
    ));
}


#[path = "modern_gpu_tests/headless_rendering.rs"]
mod headless_rendering;
#[path = "modern_gpu_tests/headless_prefinal.rs"]
mod headless_prefinal;
