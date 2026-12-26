use crate::gpu_work_item::GpuRenderPlan;
#[cfg(test)]
use crate::gpu_work_item::GpuWorkItemKind;
use crate::modern_assets::ModernTileAtlasAsset;
use crate::modern_bg_renderer::modern_frame_clear_op;
use crate::modern_finalizer::ModernGpuFinalizer;
use crate::modern_frame::ModernFrame;
#[cfg(test)]
use crate::modern_gpu_work_command::ModernGpuWorkCommandKind;
use crate::modern_gpu_work_command::{
    BgEffectMaterialGroup, EffectMaterial, EffectMaterialGroup, ModernGpuCommandLoad,
    ModernGpuWorkCommand, ModernGpuWorkItem, SpriteEffectMaterialGroup,
};
use crate::modern_index_atlas::ModernIndexTile;
use crate::modern_index_renderer::{
    build_index_atlas, ModernGpuIndexRenderer, INDEX_GRID_COLS, INDEX_INSTANCE_STRIDE,
};
use crate::modern_mode1_effect_plan::{
    Mode1EffectCommandSource, PreparedMode1EffectDrawWork, PreparedMode1EffectRenderCommand,
    PreparedMode1EffectRenderPlan,
};
#[cfg(test)]
use crate::modern_mode1_effect_plan::{
    PreparedMode1EffectRankRenderPlan, PreparedMode1EffectRenderCommandKind,
    PreparedMode1EffectRenderStepKind,
};
use crate::modern_screen_builder::ModernGpuScreenBuilder;
use crate::modern_software::in_cm_window;
#[cfg(test)]
use crate::modern_sprite_renderer::ModernGpuSpriteRenderer;
use crate::modern_variant_draw::main_layer_window_masks_pixel;
#[cfg(test)]
use crate::modern_variant_render_plan::headless_variant_render_path;
use crate::modern_variant_render_plan::{
    live_variant_render_path, ModernVariantRenderPath, PreparedModernVariantOutput,
    PreparedModernVariantRender, PreparedModernVariantStats,
};
use std::time::Instant;

pub use crate::modern_bg_renderer::ModernGpuRenderer;

pub struct ModernGpuVariantRenderer {
    atlas: crate::modern_variant_atlas::ModernVariantAtlas,
    source_entry_index: crate::modern_variant_atlas::SourceEntryIndex,
    renderer: ModernGpuRenderer,
    effect_renderer: ModernGpuVariantEffectRenderer,
    compositor: ModernGpuCompositor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModernGpuVariantLiveRender {
    pub stats: crate::modern_software::VariantAtlasRenderStats,
    pub rendered: bool,
}

struct PreparedModernVariantExecution<'p, 'frame> {
    prepared: &'p PreparedModernVariantRender<'frame>,
    render_path: ModernVariantRenderPath,
    mode1_effect_draw_work: PreparedMode1EffectDrawWork<'frame>,
    stats: PreparedModernVariantStats,
}

impl<'p, 'frame> PreparedModernVariantExecution<'p, 'frame> {
    fn new(
        prepared: &'p PreparedModernVariantRender<'frame>,
        output: PreparedModernVariantOutput,
    ) -> Self {
        Self {
            prepared,
            render_path: prepared.render_path(output),
            mode1_effect_draw_work: PreparedMode1EffectDrawWork::from_plan(
                prepared.plan(),
                prepared.frame().mode1_bg3_priority,
            ),
            stats: PreparedModernVariantStats::new(prepared),
        }
    }

    fn frame(&self) -> &'frame ModernFrame {
        self.prepared.frame()
    }

    fn bg_cells(&self) -> &'frame [ModernIndexTile] {
        self.prepared.bg_cells()
    }

    fn sprite_cells(&self) -> &'frame [ModernIndexTile] {
        self.prepared.sprite_cells()
    }

    fn plan(&self) -> &crate::modern_variant_draw::VariantDrawPlan<'frame> {
        self.prepared.plan()
    }

    fn variant_frame(&self) -> &ModernFrame {
        self.prepared.variant_frame()
    }

    fn render_path(&self) -> ModernVariantRenderPath {
        self.render_path
    }

    #[cfg(test)]
    fn mode1_effect_rank_dispatches(&self) -> &[Mode1EffectRankDispatch<'frame>] {
        self.mode1_effect_draw_work.rank_dispatches()
    }

    fn mode1_effect_render_plan<'work>(
        &'work self,
        atlas: &'work crate::modern_variant_atlas::ModernVariantAtlas,
    ) -> PreparedMode1EffectRenderPlan<'work, 'frame> {
        self.mode1_effect_draw_work.render_plan(self.frame(), atlas)
    }

    fn stats(&self) -> &PreparedModernVariantStats {
        &self.stats
    }

    fn stats_mut(&mut self) -> &mut PreparedModernVariantStats {
        &mut self.stats
    }

    fn finish(self) -> crate::modern_software::VariantAtlasRenderStats {
        self.stats.finish()
    }
}

struct LiveIndexVariantBase<'a> {
    frame: &'a ModernFrame,
    bg_cells: &'a [ModernIndexTile],
    sprite_cells: &'a [ModernIndexTile],
}

impl<'a> LiveIndexVariantBase<'a> {
    fn frame(&self) -> &'a ModernFrame {
        self.frame
    }

    fn bg_cells(&self) -> &'a [ModernIndexTile] {
        self.bg_cells
    }

    fn sprite_cells(&self) -> &'a [ModernIndexTile] {
        self.sprite_cells
    }
}

fn debug_variant_missing_key(key: &crate::modern_variant_atlas::VariantAtlasKey) {
    static PRINTED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let Ok(limit) = crate::debug_env::var!("ZELDA3_VARIANT_DEBUG_MISSING") else {
        return;
    };
    let limit = limit.parse::<usize>().unwrap_or(16);
    let printed = PRINTED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    if printed < limit {
        eprintln!(
            "variant_missing source_kind={} asset={} pack={} tile={} bpp={} palette={} row={}",
            key.source_kind, key.asset, key.pack, key.tile, key.bpp, key.palette, key.palette_row
        );
    }
}

impl ModernGpuVariantRenderer {
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        atlas: &crate::modern_variant_atlas::ModernVariantAtlas,
        format: wgpu::TextureFormat,
    ) -> Self {
        let atlas_asset = ModernTileAtlasAsset {
            tile_width_px: 8,
            tile_height_px: 8,
            atlas_scale: 1,
            width_px: atlas.width,
            height_px: atlas.height,
            rgba: atlas.rgba.clone(),
            entries: Vec::new(),
        };
        Self {
            atlas: atlas.clone(),
            source_entry_index: atlas.build_source_entry_index(),
            renderer: ModernGpuRenderer::new(device, queue, &atlas_asset, format),
            effect_renderer: ModernGpuVariantEffectRenderer::new(device, queue, atlas, format),
            compositor: ModernGpuCompositor::new(device, queue, format),
        }
    }

    pub fn render(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &ModernFrame,
        bg_cells: &[ModernIndexTile],
        sprite_cells: &[ModernIndexTile],
        bg_palette_name: &str,
        sprite_palette_name: &str,
        output_texture: &wgpu::Texture,
    ) -> ModernGpuVariantLiveRender {
        let prepared = self.prepare_variant_render(
            frame,
            bg_cells,
            sprite_cells,
            bg_palette_name,
            sprite_palette_name,
        );
        self.render_prepared_variant(device, queue, &prepared, output_texture)
    }

    fn render_prepared_variant(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        prepared: &PreparedModernVariantRender<'_>,
        output_texture: &wgpu::Texture,
    ) -> ModernGpuVariantLiveRender {
        let output_view = output_texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mut execution =
            PreparedModernVariantExecution::new(prepared, PreparedModernVariantOutput::Live);
        self.render_live_execution(device, queue, output_texture, &output_view, &mut execution);
        ModernGpuVariantLiveRender {
            stats: execution.finish(),
            rendered: true,
        }
    }

    fn render_live_execution(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        output_texture: &wgpu::Texture,
        output_view: &wgpu::TextureView,
        execution: &mut PreparedModernVariantExecution<'_, '_>,
    ) {
        // Semantic boot materials are composited by the shared screen builder
        // and finalizer. Variant-only presentation passes do not own that
        // final material, so route these frames through the same live-index
        // production compositor used by the oracle readback.
        if execution.frame().hardware_startup_transient.is_some() {
            let _ = self.compositor.render(
                device,
                queue,
                execution.frame(),
                execution.bg_cells(),
                execution.sprite_cells(),
                output_texture,
            );
            return;
        }
        match execution.render_path() {
            ModernVariantRenderPath::EffectMaterialMode1Order => {
                self.render_effect_material_mode1_order(device, queue, execution, output_view);
            }
            ModernVariantRenderPath::LiveIndexBaseWithOverlay => {
                self.render_live_index_base_with_overlay(device, queue, output_texture, execution);
            }
            ModernVariantRenderPath::EffectMaterialWithStableOverlay => {
                self.render_effect_material_with_stable_overlay(
                    device,
                    queue,
                    execution,
                    output_view,
                );
            }
            ModernVariantRenderPath::StableVariantFrame => {
                self.render_stable_variant_frame(device, queue, execution, output_view);
            }
        }
    }

    fn prepare_variant_render<'a>(
        &'a self,
        frame: &'a ModernFrame,
        bg_cells: &'a [ModernIndexTile],
        sprite_cells: &'a [ModernIndexTile],
        bg_palette_name: &str,
        sprite_palette_name: &str,
    ) -> PreparedModernVariantRender<'a> {
        let plan = crate::modern_variant_draw::compile_variant_draws_with_source_index(
            frame,
            bg_cells,
            sprite_cells,
            &self.atlas,
            Some(&self.source_entry_index),
            bg_palette_name,
            sprite_palette_name,
        );
        let variant_frame = self.build_variant_frame_from_plan(frame, &plan);
        PreparedModernVariantRender::new(frame, bg_cells, sprite_cells, plan, variant_frame)
    }

    fn validate_variant_stats(
        &self,
        frame: &ModernFrame,
        bg_cells: &[ModernIndexTile],
        sprite_cells: &[ModernIndexTile],
        bg_palette_name: &str,
        sprite_palette_name: &str,
    ) -> crate::modern_software::VariantAtlasRenderStats {
        crate::modern_variant_draw::compile_variant_draw_stats_with_source_index(
            frame,
            bg_cells,
            sprite_cells,
            &self.atlas,
            Some(&self.source_entry_index),
            bg_palette_name,
            sprite_palette_name,
        )
    }

    fn render_live_index_base_with_overlay(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        output_texture: &wgpu::Texture,
        execution: &mut PreparedModernVariantExecution<'_, '_>,
    ) {
        let frame = execution.frame();
        // A source-index packet without canonical PNG art still goes through the
        // GPU scene builder and finalizer. Rendering its indices straight to the
        // target would skip color math, windows, and master brightness.
        let _ = self.compositor.render(
            device,
            queue,
            frame,
            execution.bg_cells(),
            execution.sprite_cells(),
            output_texture,
        );
        let overlay = mixed_variant_overlay_bg_packets(frame, execution.plan());
        record_live_mixed_overlay_bg_effect_selection_stats(
            execution.stats_mut().as_mut(),
            &overlay,
        );
    }

    fn render_effect_material_with_stable_overlay(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        execution: &PreparedModernVariantExecution<'_, '_>,
        output_view: &wgpu::TextureView,
    ) {
        self.render_effect_material_mode1_order(device, queue, execution, output_view);
        if execution.stats().needs_live_stable_preview_overlay() {
            self.renderer
                .render_overlay(device, queue, execution.variant_frame(), output_view);
        }
    }

    fn render_stable_variant_frame(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        execution: &PreparedModernVariantExecution<'_, '_>,
        output_view: &wgpu::TextureView,
    ) {
        self.renderer
            .render(device, queue, execution.variant_frame(), output_view);
    }

    fn render_effect_material_mode1_order(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        execution: &PreparedModernVariantExecution<'_, '_>,
        output_view: &wgpu::TextureView,
    ) {
        let frame = execution.frame();
        let bg_cells = execution.bg_cells();
        let sprite_cells = execution.sprite_cells();
        let command_plan = execution
            .mode1_effect_render_plan(&self.atlas)
            .into_command_plan();
        command_plan.execute_with(|command| {
            self.render_mode1_effect_command(
                device,
                queue,
                frame,
                bg_cells,
                sprite_cells,
                output_view,
                command,
            );
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn render_mode1_effect_command(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &ModernFrame,
        bg_cells: &[ModernIndexTile],
        sprite_cells: &[ModernIndexTile],
        output_view: &wgpu::TextureView,
        command: PreparedMode1EffectRenderCommand<'_, '_>,
    ) {
        if let Mode1EffectCommandSource::Rank(rank_index) = command.source {
            debug_assert!(rank_index <= 9);
        }
        render_modern_gpu_work_command(
            &self.effect_renderer,
            device,
            queue,
            frame,
            bg_cells,
            sprite_cells,
            &self.atlas,
            Some(frame),
            output_view,
            command.command,
        );
    }

    fn build_variant_frame_from_plan(
        &self,
        frame: &ModernFrame,
        plan: &crate::modern_variant_draw::VariantDrawPlan<'_>,
    ) -> ModernFrame {
        let mut out = ModernFrame::empty();
        out.hardware_startup_transient = frame.hardware_startup_transient.clone();
        out.backdrop_color_rgba = frame.backdrop_color_rgba;
        out.forced_blank = frame.forced_blank;
        out.forced_blank_scanlines = frame.forced_blank_scanlines;
        out.forced_blank_from_scanline = frame.forced_blank_from_scanline;
        out.retain_active_display_history = frame.retain_active_display_history;
        out.mode1_bg3_priority = frame.mode1_bg3_priority;
        if frame.forced_blank {
            return out;
        }

        out.bg_layers[0].enabled_main = true;
        out.bg_layers[1].enabled_main = true;
        for packet in plan.material_packets() {
            match packet.draw() {
                crate::modern_variant_atlas::VariantAtlasDraw::Stable { entry } => {
                    let target_layer = match packet.surface() {
                        crate::modern_variant_draw::VariantDrawSurface::Bg => 0,
                        crate::modern_variant_draw::VariantDrawSurface::Sprite => 1,
                    };
                    // When Stable BG art is folded into the base + priority-ranked prefinal
                    // overlay, BG Stable packets leave the flat overlay entirely: the live-index
                    // base renders each cell authoritatively (priority/window/cgram-correct), and
                    // the prefinal overlay substitutes baked or cgram-mirror art where it applies
                    // (see `stable_prefinal_material`). Complex packets simply fall through to the
                    // base. Only sprite Stable art still rides the flat overlay.
                    if target_layer == 0 && stable_art_in_base_enabled() {
                        continue;
                    }
                    let (screen_x, screen_y) = packet.screen_origin();
                    let (hflip, vflip) = packet.source_flip_with_entry(entry);
                    out.bg_layers[target_layer]
                        .tiles
                        .push(variant_tile_instance(
                            entry, screen_x, screen_y, hflip, vflip,
                        ));
                }
                crate::modern_variant_atlas::VariantAtlasDraw::MaterialEffect { .. } => {}
                crate::modern_variant_atlas::VariantAtlasDraw::DynamicPalette { .. } => {}
                crate::modern_variant_atlas::VariantAtlasDraw::MissingArt => {
                    if let Some(key) = packet.key() {
                        debug_variant_missing_key(key);
                    }
                }
                crate::modern_variant_atlas::VariantAtlasDraw::Unkeyed => {}
            }
        }
        if crate::debug_env::var!("ZELDA3_STABLE_REJECT_STATS").is_ok() {
            let mut total = 0u32;
            let mut rejected = 0u32;
            for packet in plan.material_packets() {
                if let crate::modern_variant_atlas::VariantAtlasDraw::Stable { entry } =
                    packet.draw()
                {
                    if let Some((_, bg)) = packet.as_bg() {
                        total += 1;
                        if bg_stable_packet_reject(frame, bg, entry).is_some() {
                            rejected += 1;
                        }
                    }
                }
            }
            eprintln!("[STABLE_REJECT] stable_bg_total={total} stable_bg_rejected={rejected}");
        }

        self.append_vwf_glyph_runs_to_variant_frame(frame, &mut out);

        out
    }

    fn append_vwf_glyph_runs_to_variant_frame(&self, frame: &ModernFrame, out: &mut ModernFrame) {
        if !vwf_hd_glyph_overlay_enabled() {
            return;
        }
        let vwf_glyph_runs = frame.vwf_glyph_runs_for_draw();
        if vwf_glyph_runs.is_empty() {
            return;
        }
        out.bg_layers[1].enabled_main = true;
        for run in vwf_glyph_runs {
            let glyph_code = run.source_glyph_code();
            for quadrant in 0..4u16 {
                let Some(entry) = crate::modern_variant_atlas::dialogue_vwf_variant_entry(
                    &self.atlas,
                    glyph_code,
                    quadrant,
                    run.dialogue_color,
                ) else {
                    continue;
                };
                let qx = i16::from((quadrant & 1) as u8) * 8;
                let qy = i16::from((quadrant >> 1) as u8) * 8;
                out.bg_layers[1].tiles.push(variant_tile_instance(
                    entry,
                    run.screen_x + qx,
                    run.screen_y + qy,
                    false,
                    false,
                ));
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_modern_gpu_work_item(
    effect_renderer: &ModernGpuVariantEffectRenderer,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    frame: &ModernFrame,
    bg_cells: &[ModernIndexTile],
    sprite_cells: &[ModernIndexTile],
    atlas: &crate::modern_variant_atlas::ModernVariantAtlas,
    bg_effect_frame: Option<&ModernFrame>,
    output_view: &wgpu::TextureView,
    work_item: ModernGpuWorkItem<'_, '_>,
    bg_load: wgpu::LoadOp<wgpu::Color>,
) {
    match work_item {
        ModernGpuWorkItem::ClearBackdrop => {
            effect_renderer.render_bg(
                device,
                queue,
                bg_cells,
                atlas,
                &[],
                output_view,
                modern_frame_clear_op(frame),
            );
        }
        ModernGpuWorkItem::BgEffect(group) => {
            effect_renderer.render_bg_material_group(
                device,
                queue,
                bg_cells,
                bg_effect_frame,
                atlas,
                group,
                output_view,
                bg_load,
            );
        }
        ModernGpuWorkItem::SpriteEffects(sprite_groups) => {
            effect_renderer.render_sprite_material_groups(
                device,
                queue,
                sprite_cells,
                frame,
                atlas,
                &sprite_groups,
                output_view,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_modern_gpu_work_command(
    effect_renderer: &ModernGpuVariantEffectRenderer,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    frame: &ModernFrame,
    bg_cells: &[ModernIndexTile],
    sprite_cells: &[ModernIndexTile],
    atlas: &crate::modern_variant_atlas::ModernVariantAtlas,
    bg_effect_frame: Option<&ModernFrame>,
    output_view: &wgpu::TextureView,
    command: ModernGpuWorkCommand<'_, '_>,
) {
    let bg_load = match command.target_load {
        ModernGpuCommandLoad::ClearFrame => modern_frame_clear_op(frame),
        ModernGpuCommandLoad::Load => wgpu::LoadOp::Load,
    };
    render_modern_gpu_work_item(
        effect_renderer,
        device,
        queue,
        frame,
        bg_cells,
        sprite_cells,
        atlas,
        bg_effect_frame,
        output_view,
        command.work_item,
        bg_load,
    );
}


mod effect_and_prefinal;
mod headless_and_compositor;
mod overlay_planning;

pub use headless_and_compositor::{
    compare_modern_atlas_to_rgba, modern_gpu_path_fallback_reason,
    render_modern_atlas_compare_frame, render_modern_index_compare_frame,
    validate_modern_index_compare_frame, ModernAtlasCompareRender, ModernAtlasCompareResult,
    ModernGpuCompositor, ModernGpuHeadless, ModernGpuPathFallback,
    ModernGpuVariantHeadless, ModernGpuVariantValidation, ModernIndexCompareRender,
    ModernIndexCompareValidation, ModernIndexCompareValidationTimings,
};
pub use overlay_planning::{bg_effect_runtime_material_name, live_variant_render_path_name};
pub(crate) use overlay_planning::{mode1_effect_rank_dispatches, Mode1EffectRankDispatch, Mode1EffectRankRenderPlan};
use effect_and_prefinal::*;
use overlay_planning::*;

#[cfg(test)]
#[path = "modern_gpu_tests.rs"]
mod tests;
