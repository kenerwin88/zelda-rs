use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ModernScreenBuilderResult {
    Gpu,
}

pub(super) fn record_screen_builder_result(
    stats: &mut crate::modern_software::VariantAtlasRenderStats,
    result: ModernScreenBuilderResult,
) {
    match result {
        ModernScreenBuilderResult::Gpu => {
            stats.gpu_prefinal_base_frames += 1;
            stats.gpu_screen_builder_frames += 1;
        }
    }
}

/// GPU finalizer compositor for the PNG index-atlas path. The Mode-1 priority
/// MAIN/SUB screens are built through the same packed intermediate as the
/// byte-exact CPU renderer; the final color-math, windows, and master brightness
/// resolve runs as a compute pass into the caller's `Rgba8Unorm` texture.
pub struct ModernGpuCompositor {
    pub(super) finalizer: ModernGpuFinalizer,
    pub(super) screen_builder: ModernGpuScreenBuilder,
    pub(super) prefinal_overlay: ModernGpuPrefinalOverlay,
}

impl ModernGpuCompositor {
    pub fn new(device: &wgpu::Device, _queue: &wgpu::Queue, _format: wgpu::TextureFormat) -> Self {
        Self {
            finalizer: ModernGpuFinalizer::new(device),
            screen_builder: ModernGpuScreenBuilder::new(device),
            prefinal_overlay: ModernGpuPrefinalOverlay::new(device),
        }
    }

    /// Build the packed MAIN/SUB screens and resolve the final RGBA through the
    /// GPU finalizer into `output_texture`.
    pub fn render(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &ModernFrame,
        bg_cells: &[ModernIndexTile],
        sprite_cells: &[ModernIndexTile],
        output_texture: &wgpu::Texture,
    ) -> bool {
        matches!(
            self.render_with_screen_builder_status(
                device,
                queue,
                frame,
                bg_cells,
                sprite_cells,
                output_texture,
            ),
            ModernScreenBuilderResult::Gpu
        )
    }

    /// Read the packed MAIN/SUB inputs produced for one pixel by the persistent
    /// screen builder. This is a diagnostic boundary: comparing these words to
    /// the software compositor separates scene construction from final color
    /// math without changing either render path.
    pub fn read_screen_pixel(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        x: u32,
        y: u32,
    ) -> Option<(u32, u32)> {
        if x >= u32::from(crate::modern_frame::MODERN_FRAME_WIDTH)
            || y >= u32::from(crate::modern_frame::MODERN_FRAME_HEIGHT)
        {
            return None;
        }
        let staging = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("modern_screen_pixel_readback"),
            size: 8,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let source_offset = u64::from(y * 256 + x) * 4;
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("modern_screen_pixel_readback"),
        });
        encoder.copy_buffer_to_buffer(&self.finalizer.main_buffer, source_offset, &staging, 0, 4);
        encoder.copy_buffer_to_buffer(&self.finalizer.sub_buffer, source_offset, &staging, 4, 4);
        queue.submit([encoder.finish()]);

        let slice = staging.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("GPU poll failed during screen-pixel readback");
        let mapped = slice.get_mapped_range();
        let main = u32::from_le_bytes(mapped[0..4].try_into().unwrap());
        let sub = u32::from_le_bytes(mapped[4..8].try_into().unwrap());
        drop(mapped);
        staging.unmap();
        Some((main, sub))
    }

    pub(super) fn render_with_screen_builder_status(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &ModernFrame,
        bg_cells: &[ModernIndexTile],
        sprite_cells: &[ModernIndexTile],
        output_texture: &wgpu::Texture,
    ) -> ModernScreenBuilderResult {
        self.screen_builder.render_into(
            device,
            queue,
            frame,
            bg_cells,
            sprite_cells,
            &self.finalizer.main_buffer,
            &self.finalizer.sub_buffer,
        );
        self.finalizer.render_current_buffers_to_texture(
            device,
            queue,
            frame,
            u32::from(crate::modern_frame::MODERN_FRAME_WIDTH)
                * u32::from(crate::modern_frame::MODERN_FRAME_HEIGHT),
            u32::from(crate::modern_frame::MODERN_FRAME_WIDTH),
            1,
            output_texture,
        );
        ModernScreenBuilderResult::Gpu
    }

    pub(super) fn render_prefinal_overlay_screens_with_final_frame(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        inputs: PrefinalOverlayInputs<'_>,
        packets: &MixedVariantPrefinalPackets<'_>,
        output_texture: &wgpu::Texture,
    ) -> ModernScreenBuilderResult {
        self.screen_builder.render_into(
            device,
            queue,
            inputs.screen_frame,
            inputs.bg_cells,
            inputs.sprite_cells,
            &self.finalizer.main_buffer,
            &self.finalizer.sub_buffer,
        );
        self.prefinal_overlay.render_into(
            device,
            queue,
            &self.finalizer.main_buffer,
            inputs.atlas,
            inputs.overlay_frame,
            packets,
        );
        self.finalizer.render_current_buffers_to_texture(
            device,
            queue,
            inputs.final_frame,
            u32::from(crate::modern_frame::MODERN_FRAME_WIDTH)
                * u32::from(crate::modern_frame::MODERN_FRAME_HEIGHT),
            u32::from(crate::modern_frame::MODERN_FRAME_WIDTH),
            1,
            output_texture,
        );
        ModernScreenBuilderResult::Gpu
    }
}

pub(super) struct PrefinalOverlayInputs<'a> {
    pub(super) atlas: &'a crate::modern_variant_atlas::ModernVariantAtlas,
    pub(super) screen_frame: &'a ModernFrame,
    pub(super) final_frame: &'a ModernFrame,
    pub(super) overlay_frame: &'a ModernFrame,
    pub(super) bg_cells: &'a [ModernIndexTile],
    pub(super) sprite_cells: &'a [ModernIndexTile],
}

pub struct ModernIndexCompareRender {
    pub rgba: Vec<u8>,
    pub via: &'static str,
    pub variant_stats: Option<crate::modern_software::VariantAtlasRenderStats>,
    pub missing_sources: Vec<crate::modern_extract::MissingAssetSource>,
    pub variant_traces: Vec<crate::modern_variant_draw::VariantPixelTrace>,
}

pub struct ModernIndexCompareValidation {
    pub via: &'static str,
    pub variant_stats: Option<crate::modern_software::VariantAtlasRenderStats>,
    pub missing_sources: Vec<crate::modern_extract::MissingAssetSource>,
    pub timings: ModernIndexCompareValidationTimings,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ModernIndexCompareValidationTimings {
    pub bg_extract_nanos: u128,
    pub sprite_extract_nanos: u128,
    pub stats_nanos: u128,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModernGpuPathFallback {
    pub reason: &'static str,
    pub count: u32,
}

pub fn modern_gpu_path_fallback_reason(
    via: &str,
    stats: Option<&crate::modern_software::VariantAtlasRenderStats>,
) -> Option<ModernGpuPathFallback> {
    match via {
        "mode7-gpu" => {
            return Some(ModernGpuPathFallback {
                reason: "mode7-live-vram",
                count: 1,
            });
        }
        "mode7-missing-source" => {
            return Some(ModernGpuPathFallback {
                reason: "mode7-missing-source",
                count: 1,
            });
        }
        "vram-gpu" => {
            return Some(ModernGpuPathFallback {
                reason: "vram-live-gpu",
                count: 1,
            });
        }
        "surface" => {
            return Some(ModernGpuPathFallback {
                reason: "surface-not-presented",
                count: 1,
            });
        }
        "mode7-cpu" => {
            return Some(ModernGpuPathFallback {
                reason: "mode7-cpu",
                count: 1,
            });
        }
        "sources" => {
            return Some(ModernGpuPathFallback {
                reason: "sources-cpu",
                count: 1,
            });
        }
        "vram" => {
            return Some(ModernGpuPathFallback {
                reason: "vram-cpu",
                count: 1,
            });
        }
        _ => {}
    }

    let stats = stats?;
    let checks = [
        ("missing-art", stats.missing_art_draws),
        ("unsupported-material", stats.unsupported_material_draws),
        (
            "dynamic-material-instance-source",
            stats.dynamic_material_fallback_instance_source_draws,
        ),
        (
            "dynamic-material-brightness",
            stats.dynamic_material_fallback_brightness_draws,
        ),
        (
            "dynamic-material-policy",
            stats.dynamic_material_fallback_policy_draws,
        ),
        (
            "dynamic-material-missing-effect",
            stats.dynamic_material_fallback_missing_effect_draws,
        ),
        (
            "dynamic-material-unsupported",
            stats.dynamic_material_fallback_unsupported_draws,
        ),
        (
            "dynamic-material-fallback",
            stats.dynamic_material_fallback_draws,
        ),
        ("unkeyed-bg12-fallback", stats.unkeyed_bg12_fallback_draws),
        (
            "unkeyed-sprite-fallback",
            stats.unkeyed_sprite_fallback_draws,
        ),
        (
            "unkeyed-bg-fallback",
            stats
                .unkeyed_bg_fallback_draws
                .saturating_sub(stats.unkeyed_bg3_fallback_draws),
        ),
        (
            "unkeyed-fallback",
            stats
                .unkeyed_fallback_draws
                .saturating_sub(stats.unkeyed_bg3_fallback_draws),
        ),
        ("live-index-bg12", stats.live_index_bg12_draws),
        ("live-index-sprite", stats.live_index_sprite_draws),
        (
            "live-index-bg",
            stats
                .live_index_bg_draws
                .saturating_sub(stats.live_index_bg3_draws),
        ),
        (
            "live-index",
            stats
                .live_index_draws
                .saturating_sub(stats.live_index_bg3_draws),
        ),
        ("missing-variant", stats.missing_variant_draws),
        ("dynamic-palette", stats.dynamic_palette_draws),
        ("fallback-draw", stats.fallback_draws),
        ("prefinal-overlay-cpu", stats.cpu_prefinal_overlay_frames),
        (
            "prefinal-composite-cpu",
            stats.cpu_prefinal_composite_frames,
        ),
    ];
    checks
        .into_iter()
        .find(|(_, count)| *count != 0)
        .map(|(reason, count)| ModernGpuPathFallback { reason, count })
}

pub fn render_modern_index_compare_frame<S: crate::modern_extract::SourceTableView + ?Sized>(
    frame: &crate::gpu_frame::GpuFrame<'_>,
    src_table: Option<&S>,
    source_atlas: Option<&crate::modern_source_atlas::ModernSourceAtlas>,
    headless: Option<&ModernGpuHeadless>,
    variant_headless: Option<&ModernGpuVariantHeadless>,
    mode7_source_chars: Option<&[u8]>,
    scene: crate::ModernAssetFrameScene,
    trace_pixel: Option<(i16, i16)>,
    allow_source_cpu_fallback: bool,
) -> ModernIndexCompareRender {
    if let Some(variant_headless) = variant_headless {
        if frame.mode == 7 {
            let headless = headless.expect("mode7 helper allocated for variant compare");
            if let Some(chars) = variant_headless.mode7_source_chars() {
                return ModernIndexCompareRender {
                    rgba: headless.render_mode7_source_rgba(frame, chars),
                    via: "mode7-source-gpu",
                    variant_stats: None,
                    missing_sources: Vec::new(),
                    variant_traces: Vec::new(),
                };
            }
            return ModernIndexCompareRender {
                rgba: vec![0; 256 * 224 * 4],
                via: "mode7-missing-source",
                variant_stats: None,
                missing_sources: Vec::new(),
                variant_traces: Vec::new(),
            };
        }
        let atlas = source_atlas.expect("atlas loaded for gpu compare");
        let src_table = src_table.expect("source table loaded for gpu compare");
        let (rgba, stats, missing_sources, traces) = variant_headless
            .render_rgba_with_live_index_base_from_sources_traced(
                frame,
                src_table,
                atlas,
                scene.bg_palette_name(),
                scene.sprite_palette_name(),
                trace_pixel,
            );
        return ModernIndexCompareRender {
            rgba,
            via: "variant-gpu",
            variant_stats: Some(stats),
            missing_sources,
            variant_traces: traces,
        };
    }

    if let Some(headless) = headless {
        if frame.mode == 7 {
            if let Some(chars) = mode7_source_chars {
                return ModernIndexCompareRender {
                    rgba: headless.render_mode7_source_rgba(frame, chars),
                    via: "mode7-source-gpu",
                    variant_stats: None,
                    missing_sources: Vec::new(),
                    variant_traces: Vec::new(),
                };
            }
            return ModernIndexCompareRender {
                rgba: headless.render_mode7_rgba(frame),
                via: "mode7-gpu",
                variant_stats: None,
                missing_sources: Vec::new(),
                variant_traces: Vec::new(),
            };
        }
        let atlas = source_atlas.expect("atlas loaded for gpu compare");
        let src_table = src_table.expect("source table loaded for gpu compare");
        return ModernIndexCompareRender {
            rgba: headless.render_rgba_from_sources(frame, src_table, atlas),
            via: "gpu",
            variant_stats: None,
            missing_sources: Vec::new(),
            variant_traces: Vec::new(),
        };
    }

    if frame.mode == 7 {
        return ModernIndexCompareRender {
            rgba: crate::modern_software::render_modern_mode7_frame(frame),
            via: "mode7-cpu",
            variant_stats: None,
            missing_sources: Vec::new(),
            variant_traces: Vec::new(),
        };
    }

    if allow_source_cpu_fallback {
        if let (Some(atlas), Some(src_table)) = (source_atlas, src_table) {
            let ctx = crate::modern_hd_overrides::HdOverrideCtx::disabled();
            return ModernIndexCompareRender {
                rgba: crate::modern_extract::render_modern_frame_full_scaled_from_sources(
                    frame, src_table, atlas, &ctx, 1,
                ),
                via: "sources",
                variant_stats: None,
                missing_sources: Vec::new(),
                variant_traces: Vec::new(),
            };
        }
    }

    ModernIndexCompareRender {
        rgba: crate::modern_extract::render_modern_frame_full_from_vram(frame),
        via: "vram",
        variant_stats: None,
        missing_sources: Vec::new(),
        variant_traces: Vec::new(),
    }
}

pub fn validate_modern_index_compare_frame<S: crate::modern_extract::SourceTableView + ?Sized>(
    frame: &crate::gpu_frame::GpuFrame<'_>,
    src_table: Option<&S>,
    source_atlas: Option<&crate::modern_source_atlas::ModernSourceAtlas>,
    headless: Option<&ModernGpuHeadless>,
    variant_headless: Option<&ModernGpuVariantHeadless>,
    mode7_source_chars: Option<&[u8]>,
    scene: crate::ModernAssetFrameScene,
    allow_source_cpu_fallback: bool,
) -> ModernIndexCompareValidation {
    if let Some(variant_headless) = variant_headless {
        if frame.mode == 7 {
            return ModernIndexCompareValidation {
                via: if variant_headless.mode7_source_chars().is_some() {
                    "mode7-source-gpu"
                } else {
                    "mode7-missing-source"
                },
                variant_stats: None,
                missing_sources: Vec::new(),
                timings: ModernIndexCompareValidationTimings::default(),
            };
        }
        let atlas = source_atlas.expect("atlas loaded for gpu compare");
        let src_table = src_table.expect("source table loaded for gpu compare");
        let validation = variant_headless.validate_from_sources(
            frame,
            src_table,
            atlas,
            scene.bg_palette_name(),
            scene.sprite_palette_name(),
        );
        return ModernIndexCompareValidation {
            via: "variant-gpu",
            variant_stats: Some(validation.stats),
            missing_sources: validation.missing_sources,
            timings: validation.timings,
        };
    }

    if headless.is_some() {
        if frame.mode == 7 {
            return ModernIndexCompareValidation {
                via: if mode7_source_chars.is_some() {
                    "mode7-source-gpu"
                } else {
                    "mode7-gpu"
                },
                variant_stats: None,
                missing_sources: Vec::new(),
                timings: ModernIndexCompareValidationTimings::default(),
            };
        }
        return ModernIndexCompareValidation {
            via: "gpu",
            variant_stats: None,
            missing_sources: Vec::new(),
            timings: ModernIndexCompareValidationTimings::default(),
        };
    }

    if frame.mode == 7 {
        return ModernIndexCompareValidation {
            via: "mode7-cpu",
            variant_stats: None,
            missing_sources: Vec::new(),
            timings: ModernIndexCompareValidationTimings::default(),
        };
    }

    if allow_source_cpu_fallback && source_atlas.is_some() && src_table.is_some() {
        return ModernIndexCompareValidation {
            via: "sources",
            variant_stats: None,
            missing_sources: Vec::new(),
            timings: ModernIndexCompareValidationTimings::default(),
        };
    }

    ModernIndexCompareValidation {
        via: "vram",
        variant_stats: None,
        missing_sources: Vec::new(),
        timings: ModernIndexCompareValidationTimings::default(),
    }
}

pub struct ModernAtlasCompareRender {
    pub rgba: Vec<u8>,
    pub hash: u32,
    pub via: &'static str,
}

pub struct ModernAtlasCompareResult {
    pub classic_hash: u32,
    pub modern_hash: u32,
    pub matches: bool,
    pub render: ModernAtlasCompareRender,
}

pub fn render_modern_atlas_compare_frame(
    frame: &crate::gpu_frame::GpuFrame<'_>,
    atlas: &ModernTileAtlasAsset,
) -> ModernAtlasCompareRender {
    let modern = crate::modern_extract::extract_modern_frame_with_atlas(frame, atlas);
    let rgba = crate::modern_software::render_modern_frame_software(
        &modern,
        &atlas.rgba,
        atlas.width_px as u16,
        atlas.height_px as u16,
    );
    let hash = crate::frame_compare::render_frame_rgb_hash_rgba(&rgba);
    ModernAtlasCompareRender {
        rgba,
        hash,
        via: "atlas-software",
    }
}

pub fn compare_modern_atlas_to_rgba(
    classic_rgba: &[u8],
    frame: &crate::gpu_frame::GpuFrame<'_>,
    atlas: &ModernTileAtlasAsset,
) -> ModernAtlasCompareResult {
    let classic_hash = crate::frame_compare::render_frame_rgb_hash_rgba(classic_rgba);
    let render = render_modern_atlas_compare_frame(frame, atlas);
    ModernAtlasCompareResult {
        classic_hash,
        modern_hash: render.hash,
        matches: classic_hash == render.hash,
        render,
    }
}

/// Owns a headless wgpu device + a 256x224 offscreen `Rgba8Unorm` target + the
/// compositor. Construct once and reuse; device creation is expensive.
pub struct ModernGpuHeadless {
    pub(super) device: wgpu::Device,
    pub(super) queue: wgpu::Queue,
    pub(super) compositor: ModernGpuCompositor,
    pub(super) target: wgpu::Texture,
}

impl Default for ModernGpuHeadless {
    fn default() -> Self {
        Self::new()
    }
}

impl ModernGpuHeadless {
    pub fn new() -> Self {
        let instance = crate::create_wgpu_instance();
        let (_adapter, device, queue) =
            pollster::block_on(crate::create_device_queue(&instance, None));
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let compositor = ModernGpuCompositor::new(&device, &queue, format);
        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("modern_gpu_headless_target"),
            size: wgpu::Extent3d {
                width: 256,
                height: 224,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::COPY_SRC
                | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        Self {
            device,
            queue,
            compositor,
            target,
        }
    }

    pub fn render_rgba(
        &self,
        frame: &ModernFrame,
        bg_cells: &[ModernIndexTile],
        sprite_cells: &[ModernIndexTile],
    ) -> Vec<u8> {
        let _ = self.compositor.render(
            &self.device,
            &self.queue,
            frame,
            bg_cells,
            sprite_cells,
            &self.target,
        );

        self.read_target_rgba()
    }

    /// Render an already source-resolved frame through the same
    /// `ModernGpuCompositor` used by native presentation. Unlike the generic
    /// helper above, this reports a declined GPU frame instead of silently
    /// returning a readback from an unchanged target.
    pub fn render_asset_resolved_gpu_rgba(
        &self,
        frame: &ModernFrame,
        bg_cells: &[ModernIndexTile],
        sprite_cells: &[ModernIndexTile],
    ) -> Result<Vec<u8>, String> {
        if !self.compositor.render(
            &self.device,
            &self.queue,
            frame,
            bg_cells,
            sprite_cells,
            &self.target,
        ) {
            return Err("modern source GPU compositor declined the frame".to_string());
        }
        Ok(self.read_target_rgba())
    }

    pub fn render_rgba_from_sources<S: crate::modern_extract::SourceTableView + ?Sized>(
        &self,
        frame: &crate::gpu_frame::GpuFrame<'_>,
        src_table: &S,
        atlas: &crate::modern_source_atlas::ModernSourceAtlas,
    ) -> Vec<u8> {
        debug_assert_ne!(frame.mode, 7);
        let (mut modern, bg_cells) =
            crate::modern_extract::extract_modern_frame_from_sources(frame, src_table, atlas);
        let (sprite_cells, sprites) =
            crate::modern_extract::extract_modern_sprites_from_sources(frame, src_table, atlas);
        modern.index_sprites = sprites;
        self.render_rgba(&modern, &bg_cells, &sprite_cells)
    }

    pub fn render_mode7_rgba(&self, frame: &crate::gpu_frame::GpuFrame<'_>) -> Vec<u8> {
        debug_assert_eq!(frame.mode, 7);
        crate::modern_mode7_cpu_rgba(frame, None)
    }

    pub fn render_mode7_source_rgba(
        &self,
        frame: &crate::gpu_frame::GpuFrame<'_>,
        mode7_source_chars: &[u8],
    ) -> Vec<u8> {
        debug_assert_eq!(frame.mode, 7);
        crate::modern_mode7_cpu_rgba(frame, Some(mode7_source_chars))
    }

    pub(super) fn read_target_rgba(&self) -> Vec<u8> {
        let (width, height) = (256u32, 224u32);
        let bytes_per_row = width * 4;
        let readback = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("modern_gpu_headless_readback"),
            size: (bytes_per_row * height) as u64,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &self.target,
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
        self.queue.submit([encoder.finish()]);

        let slice = readback.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("GPU poll failed during readback");
        let mapped = slice.get_mapped_range();
        let out = mapped.to_vec();
        drop(mapped);
        readback.unmap();
        out
    }
}

pub struct ModernGpuVariantHeadless {
    pub(super) device: wgpu::Device,
    pub(super) queue: wgpu::Queue,
    pub(super) compositor: ModernGpuCompositor,
    pub(super) renderer: ModernGpuVariantRenderer,
    pub(super) target: wgpu::Texture,
    pub(super) target_view: wgpu::TextureView,
    /// Persistent index renderer (pipeline + bind-group layout only) reused every
    /// frame — recompiling its pipeline per frame was pure allocation churn.
    pub(super) index_renderer: ModernGpuIndexRenderer,
    /// Persistent 256x224 RGBA readback buffer, reused every `read_target_rgba`
    /// instead of allocating a fresh MAP_READ buffer per frame.
    pub(super) readback_buf: wgpu::Buffer,
}

impl ModernGpuVariantHeadless {
    pub fn atlas(&self) -> &crate::modern_variant_atlas::ModernVariantAtlas {
        &self.renderer.atlas
    }
}

pub struct ModernGpuVariantValidation {
    pub stats: crate::modern_software::VariantAtlasRenderStats,
    pub missing_sources: Vec<crate::modern_extract::MissingAssetSource>,
    pub timings: ModernIndexCompareValidationTimings,
}

impl ModernGpuVariantHeadless {
    pub fn new(atlas: &crate::modern_variant_atlas::ModernVariantAtlas) -> Self {
        let instance = crate::create_wgpu_instance();
        let (_adapter, device, queue) =
            pollster::block_on(crate::create_device_queue(&instance, None));
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let compositor = ModernGpuCompositor::new(&device, &queue, format);
        let renderer = ModernGpuVariantRenderer::new(&device, &queue, atlas, format);
        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("modern_gpu_variant_headless_target"),
            size: wgpu::Extent3d {
                width: 256,
                height: 224,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::COPY_SRC
                | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let target_view = target.create_view(&wgpu::TextureViewDescriptor::default());
        let index_renderer = ModernGpuIndexRenderer::new(&device, &queue, format);
        let readback_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("modern_gpu_variant_headless_readback"),
            size: (256 * 224 * 4) as u64,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            device,
            queue,
            compositor,
            renderer,
            target,
            target_view,
            index_renderer,
            readback_buf,
        }
    }

    pub fn mode7_source_chars(&self) -> Option<&[u8]> {
        self.renderer.atlas.mode7_source_chars()
    }

    pub fn render_rgba(
        &self,
        frame: &ModernFrame,
        bg_cells: &[ModernIndexTile],
        sprite_cells: &[ModernIndexTile],
        bg_palette_name: &str,
        sprite_palette_name: &str,
    ) -> (Vec<u8>, crate::modern_software::VariantAtlasRenderStats) {
        self.render_rgba_with_live_index_base(
            frame,
            bg_cells,
            sprite_cells,
            frame,
            bg_cells,
            sprite_cells,
            bg_palette_name,
            sprite_palette_name,
        )
    }

    pub fn render_rgba_with_live_index_base(
        &self,
        frame: &ModernFrame,
        bg_cells: &[ModernIndexTile],
        sprite_cells: &[ModernIndexTile],
        live_index_frame: &ModernFrame,
        live_index_bg_cells: &[ModernIndexTile],
        live_index_sprite_cells: &[ModernIndexTile],
        bg_palette_name: &str,
        sprite_palette_name: &str,
    ) -> (Vec<u8>, crate::modern_software::VariantAtlasRenderStats) {
        let (rgba, stats, _traces) = self.render_rgba_with_live_index_base_and_trace(
            frame,
            bg_cells,
            sprite_cells,
            live_index_frame,
            live_index_bg_cells,
            live_index_sprite_cells,
            bg_palette_name,
            sprite_palette_name,
            None,
        );
        (rgba, stats)
    }

    pub(super) fn render_rgba_with_live_index_base_and_trace(
        &self,
        frame: &ModernFrame,
        bg_cells: &[ModernIndexTile],
        sprite_cells: &[ModernIndexTile],
        live_index_frame: &ModernFrame,
        live_index_bg_cells: &[ModernIndexTile],
        live_index_sprite_cells: &[ModernIndexTile],
        bg_palette_name: &str,
        sprite_palette_name: &str,
        trace_pixel: Option<(i16, i16)>,
    ) -> (
        Vec<u8>,
        crate::modern_software::VariantAtlasRenderStats,
        Vec<crate::modern_variant_draw::VariantPixelTrace>,
    ) {
        let prepared = self.renderer.prepare_variant_render(
            frame,
            bg_cells,
            sprite_cells,
            bg_palette_name,
            sprite_palette_name,
        );
        let traces = trace_pixel
            .map(|(trace_x, trace_y)| {
                crate::modern_variant_draw::trace_variant_plan_pixel(
                    frame,
                    &self.renderer.atlas,
                    prepared.plan(),
                    trace_x,
                    trace_y,
                )
            })
            .unwrap_or_default();
        let live_index_base = LiveIndexVariantBase {
            frame: live_index_frame,
            bg_cells: live_index_bg_cells,
            sprite_cells: live_index_sprite_cells,
        };
        let (rgba, stats) = self.render_prepared_variant_rgba(&live_index_base, &prepared);
        (rgba, stats, traces)
    }

    pub fn render_rgba_with_live_index_base_from_sources<
        S: crate::modern_extract::SourceTableView + ?Sized,
    >(
        &self,
        frame: &crate::gpu_frame::GpuFrame<'_>,
        src_table: &S,
        atlas: &crate::modern_source_atlas::ModernSourceAtlas,
        bg_palette_name: &str,
        sprite_palette_name: &str,
    ) -> (Vec<u8>, crate::modern_software::VariantAtlasRenderStats) {
        let (rgba, stats, _missing_sources, _traces) = self
            .render_rgba_with_live_index_base_from_sources_traced(
                frame,
                src_table,
                atlas,
                bg_palette_name,
                sprite_palette_name,
                None,
            );
        (rgba, stats)
    }

    /// Render the exact Mode-1 GPU path used by the native window into this
    /// headless target. Unlike `render_rgba_with_live_index_base_from_sources`,
    /// this never constructs a VRAM-decoded base frame.
    pub fn render_live_gpu_rgba_from_sources<S: crate::modern_extract::SourceTableView + ?Sized>(
        &self,
        frame: &crate::gpu_frame::GpuFrame<'_>,
        src_table: &S,
        atlas: &crate::modern_source_atlas::ModernSourceAtlas,
        bg_palette_name: &str,
        sprite_palette_name: &str,
    ) -> Result<(Vec<u8>, crate::modern_software::VariantAtlasRenderStats), String> {
        let modern_assets = crate::modern_extract::extract_asset_resolved_modern_frame_from_sources(
            frame, src_table, atlas,
        );
        if modern_assets.has_unresolved_sources() {
            return Err(format!(
                "modern live GPU renderer has {} unresolved asset source(s)",
                modern_assets.missing_sources.len()
            ));
        }
        let render = self.renderer.render(
            &self.device,
            &self.queue,
            &modern_assets.frame,
            &modern_assets.bg_cells,
            &modern_assets.sprite_cells,
            bg_palette_name,
            sprite_palette_name,
            &self.target,
        );
        if !render.rendered {
            return Err("modern live GPU renderer declined the frame".to_string());
        }
        Ok((self.read_target_rgba(), render.stats))
    }

    pub fn render_rgba_with_live_index_base_from_sources_traced<
        S: crate::modern_extract::SourceTableView + ?Sized,
    >(
        &self,
        frame: &crate::gpu_frame::GpuFrame<'_>,
        src_table: &S,
        atlas: &crate::modern_source_atlas::ModernSourceAtlas,
        bg_palette_name: &str,
        sprite_palette_name: &str,
        trace_pixel: Option<(i16, i16)>,
    ) -> (
        Vec<u8>,
        crate::modern_software::VariantAtlasRenderStats,
        Vec<crate::modern_extract::MissingAssetSource>,
        Vec<crate::modern_variant_draw::VariantPixelTrace>,
    ) {
        let modern_assets = crate::modern_extract::extract_asset_resolved_modern_frame_from_sources(
            frame, src_table, atlas,
        );
        // Keep unresolved-source reporting strict, but still execute the
        // live-index base. Returning a transparent frame here hid valid SNES
        // pixels and made the diagnostics incapable of distinguishing a
        // missing asset identity from a broken renderer.
        let missing_sources = modern_assets.missing_sources.clone();

        let (rgba, stats, traces) = self.render_rgba_with_live_index_base_and_trace(
            &modern_assets.frame,
            &modern_assets.bg_cells,
            &modern_assets.sprite_cells,
            &modern_assets.frame,
            &modern_assets.bg_cells,
            &modern_assets.sprite_cells,
            bg_palette_name,
            sprite_palette_name,
            trace_pixel,
        );
        (rgba, stats, missing_sources, traces)
    }

    pub fn validate_from_sources<S: crate::modern_extract::SourceTableView + ?Sized>(
        &self,
        frame: &crate::gpu_frame::GpuFrame<'_>,
        src_table: &S,
        atlas: &crate::modern_source_atlas::ModernSourceAtlas,
        bg_palette_name: &str,
        sprite_palette_name: &str,
    ) -> ModernGpuVariantValidation {
        debug_assert_ne!(frame.mode, 7);
        let bg_extract_start = Instant::now();
        let modern_assets = crate::modern_extract::extract_asset_resolved_modern_frame_from_sources(
            frame, src_table, atlas,
        );
        let bg_extract_nanos = bg_extract_start.elapsed().as_nanos();
        let mut validation = self.validate_asset_resolved_frame(
            &modern_assets,
            bg_palette_name,
            sprite_palette_name,
        );
        validation.timings.bg_extract_nanos = bg_extract_nanos;
        validation
    }

    pub fn validate_asset_resolved_frame(
        &self,
        modern_assets: &crate::modern_extract::AssetResolvedModernFrame,
        bg_palette_name: &str,
        sprite_palette_name: &str,
    ) -> ModernGpuVariantValidation {
        if modern_assets.has_unresolved_sources() {
            return ModernGpuVariantValidation {
                stats: modern_assets.unresolved_stats,
                missing_sources: modern_assets.missing_sources.clone(),
                timings: ModernIndexCompareValidationTimings {
                    bg_extract_nanos: 0,
                    sprite_extract_nanos: 0,
                    stats_nanos: 0,
                },
            };
        }

        let stats_start = Instant::now();
        let stats = self.renderer.validate_variant_stats(
            &modern_assets.frame,
            &modern_assets.bg_cells,
            &modern_assets.sprite_cells,
            bg_palette_name,
            sprite_palette_name,
        );
        let stats_nanos = stats_start.elapsed().as_nanos();
        ModernGpuVariantValidation {
            stats,
            missing_sources: Vec::new(),
            timings: ModernIndexCompareValidationTimings {
                bg_extract_nanos: 0,
                sprite_extract_nanos: 0,
                stats_nanos,
            },
        }
    }

    pub(super) fn render_prepared_variant_rgba(
        &self,
        live_index_base: &LiveIndexVariantBase<'_>,
        prepared: &PreparedModernVariantRender<'_>,
    ) -> (Vec<u8>, crate::modern_software::VariantAtlasRenderStats) {
        let mut execution =
            PreparedModernVariantExecution::new(prepared, PreparedModernVariantOutput::Headless);
        self.render_headless_execution(live_index_base, &mut execution);
        (self.read_target_rgba(), execution.finish())
    }

    pub(super) fn render_headless_execution(
        &self,
        live_index_base: &LiveIndexVariantBase<'_>,
        execution: &mut PreparedModernVariantExecution<'_, '_>,
    ) {
        match execution.render_path() {
            ModernVariantRenderPath::EffectMaterialMode1Order => {
                self.render_effect_material_with_stable_overlay(live_index_base, execution);
            }
            ModernVariantRenderPath::LiveIndexBaseWithOverlay => {
                self.render_live_index_with_overlay(live_index_base, execution);
            }
            ModernVariantRenderPath::EffectMaterialWithStableOverlay => {
                self.render_effect_material_with_stable_overlay(live_index_base, execution);
            }
            ModernVariantRenderPath::StableVariantFrame => {
                self.render_stable_variant_frame(execution);
            }
        }
    }

    pub(super) fn render_stable_variant_frame(&self, execution: &PreparedModernVariantExecution<'_, '_>) {
        self.renderer.renderer.render(
            &self.device,
            &self.queue,
            execution.variant_frame(),
            &self.target_view,
        );
    }

    pub(super) fn render_live_index_with_overlay(
        &self,
        live_index_base: &LiveIndexVariantBase<'_>,
        execution: &mut PreparedModernVariantExecution<'_, '_>,
    ) {
        let frame = execution.frame();
        let plan = execution.plan();
        let overlay = mixed_variant_prefinal_bg_packets(frame, plan);
        let prefinal_packets = MixedVariantPrefinalPackets::from_overlay(frame, &overlay, plan);
        record_headless_live_index_overlay_stats(
            execution.stats_mut().as_mut(),
            frame,
            &overlay,
            &prefinal_packets,
        );
        self.render_live_index_prefinal_base(live_index_base, &prefinal_packets, execution);
    }

    pub(super) fn render_live_index_prefinal_base(
        &self,
        live_index_base: &LiveIndexVariantBase<'_>,
        prefinal_packets: &MixedVariantPrefinalPackets<'_>,
        execution: &mut PreparedModernVariantExecution<'_, '_>,
    ) {
        if prefinal_packets.is_bg_empty()
            && (live_index_base.frame().forced_blank
                || can_render_final_index_base_gpu(
                    live_index_base.frame(),
                    live_index_base.bg_cells(),
                ))
        {
            execution.stats_mut().as_mut().gpu_prefinal_base_frames += 1;
            let bg = &self.index_renderer;
            let mut final_live_index_frame = live_index_base.frame().clone();
            finalize_modern_frame_colors_for_direct_index(&mut final_live_index_frame);
            bg.render(
                &self.device,
                &self.queue,
                live_index_base.bg_cells(),
                &final_live_index_frame,
                &self.target_view,
            );
        } else if prefinal_packets.is_bg_empty() {
            let build_result = self.compositor.render_with_screen_builder_status(
                &self.device,
                &self.queue,
                live_index_base.frame(),
                live_index_base.bg_cells(),
                live_index_base.sprite_cells(),
                &self.target,
            );
            record_screen_builder_result(execution.stats_mut().as_mut(), build_result);
        } else {
            let build_result = self
                .compositor
                .render_prefinal_overlay_screens_with_final_frame(
                    &self.device,
                    &self.queue,
                    PrefinalOverlayInputs {
                        atlas: &self.renderer.atlas,
                        screen_frame: live_index_base.frame(),
                        final_frame: live_index_base.frame(),
                        overlay_frame: execution.frame(),
                        bg_cells: live_index_base.bg_cells(),
                        sprite_cells: live_index_base.sprite_cells(),
                    },
                    prefinal_packets,
                    &self.target,
                );
            record_screen_builder_result(execution.stats_mut().as_mut(), build_result);
        }
    }

    pub(super) fn render_effect_material_with_stable_overlay(
        &self,
        live_index_base: &LiveIndexVariantBase<'_>,
        execution: &mut PreparedModernVariantExecution<'_, '_>,
    ) {
        let frame = execution.frame();
        let plan = execution.plan();
        let has_material_bg_packets = plan
            .material_packets()
            .any(|packet| packet.as_bg().is_some());
        let prefinal_packets =
            MixedVariantPrefinalPackets::from_material_plan(&self.renderer.atlas, frame, plan);
        if prefinal_packets.is_empty() {
            if has_material_bg_packets {
                let build_result = self.compositor.render_with_screen_builder_status(
                    &self.device,
                    &self.queue,
                    live_index_base.frame(),
                    live_index_base.bg_cells(),
                    live_index_base.sprite_cells(),
                    &self.target,
                );
                record_screen_builder_result(execution.stats_mut().as_mut(), build_result);
            } else {
                self.render_effect_material_mode1_order(execution);
            }
            return;
        }
        let build_result = self.render_effect_material_with_prefinal_base(
            live_index_base,
            execution,
            &prefinal_packets,
        );
        record_screen_builder_result(execution.stats_mut().as_mut(), build_result);
        if execution.stats().needs_headless_stable_overlay() {
            self.renderer.renderer.render_overlay(
                &self.device,
                &self.queue,
                execution.variant_frame(),
                &self.target_view,
            );
        }
    }

    pub(super) fn render_effect_material_mode1_order(
        &self,
        execution: &PreparedModernVariantExecution<'_, '_>,
    ) {
        self.renderer.render_effect_material_mode1_order(
            &self.device,
            &self.queue,
            execution,
            &self.target_view,
        );
    }

    pub(super) fn render_effect_material_with_prefinal_base(
        &self,
        live_index_base: &LiveIndexVariantBase<'_>,
        execution: &mut PreparedModernVariantExecution<'_, '_>,
        prefinal_packets: &MixedVariantPrefinalPackets<'_>,
    ) -> ModernScreenBuilderResult {
        let frame = execution.frame();
        execution.stats_mut().as_mut().mixed_overlay_bg_effect_draws +=
            prefinal_packets.bg_len() as u32;
        self.compositor
            .render_prefinal_overlay_screens_with_final_frame(
                &self.device,
                &self.queue,
                PrefinalOverlayInputs {
                    atlas: &self.renderer.atlas,
                    screen_frame: live_index_base.frame(),
                    final_frame: live_index_base.frame(),
                    overlay_frame: frame,
                    bg_cells: live_index_base.bg_cells(),
                    sprite_cells: live_index_base.sprite_cells(),
                },
                prefinal_packets,
                &self.target,
            )
    }

    pub(super) fn read_target_rgba(&self) -> Vec<u8> {
        let (width, height) = (256u32, 224u32);
        let bytes_per_row = width * 4;
        let readback = &self.readback_buf;
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &self.target,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: readback,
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
        self.queue.submit([encoder.finish()]);

        let slice = readback.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("GPU poll failed during variant readback");
        let mapped = slice.get_mapped_range();
        let out = mapped.to_vec();
        drop(mapped);
        readback.unmap();
        out
    }
}

