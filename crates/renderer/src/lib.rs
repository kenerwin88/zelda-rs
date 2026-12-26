//! wgpu-based renderer for zelda3-rs.
//!
//! Two renderers share the same blit pipeline:
//! - [`FrameRenderer`]: renders to a winit window surface (live display).
//! - [`OffscreenRenderer`]: renders to an offscreen texture and reads pixels
//!   back to CPU (headless replay, `--render-hash-log`, `--dump-frame`).
//!
//! Phase 1a — GPU tile atlas infrastructure:
//! - [`GpuFrame`]: zero-copy data bundle from `PpuState` to the renderer.
//! - [`TileAtlas`]: GPU texture of decoded 4bpp tile palette indices (512×256).
//! - [`CgramPalette`]: GPU texture of decoded CGRAM colours (256×1 RGBA).
//!
//! Phase 1b — BG layer rendering:
//! - [`BgLayerRenderer`]: single-layer BG pipeline (tilemap → atlas → CGRAM).

pub use zelda3_debug_env as debug_env;

pub mod fast_hash;
mod frame_compare;
pub mod gpu_frame;
mod gpu_work_item;
pub mod hd_authoring;
pub mod modern_assets;
mod modern_bg_renderer;
pub mod modern_dungeon_atlas;
pub mod modern_extract;
mod modern_finalizer;
pub mod modern_frame;
pub mod modern_gpu;
mod modern_gpu_work_command;
pub mod modern_hd_overrides;
pub mod modern_index_atlas;
mod modern_index_compare_stats;
mod modern_index_renderer;
mod modern_live_stats;
mod modern_mode1_effect_plan;
pub mod modern_palette;
mod modern_screen_builder;
pub mod modern_software;
pub mod modern_source_atlas;
pub mod modern_sprite_atlas;
#[cfg(test)]
mod modern_sprite_renderer;
pub mod modern_variant_atlas;
pub mod modern_variant_draw;
mod modern_variant_render_plan;
pub mod renderer_mode;
#[cfg(test)]
pub(crate) mod test_support;

pub use frame_compare::{
    compare_gpu_render_frame_bgra_to_rgba, gpu_render_hash_frame_rgba,
    render_fingerprint_leaf_bgra, render_hash_frame_bgra, render_hash_frame_rgba,
    render_hash_pair_bgra_rgba, GpuRenderComparison, GpuRenderDiff, GpuRenderFrameComparison,
    RenderFrameHashReport, RenderHashPair,
};
pub use gpu_frame::{
    BgLayerRegs, GpuBg3SourceTile, GpuBg3VwfGlyphRun, GpuFrame, GpuFrameCaptureInput,
    GpuFrameRegisterSnapshot, GpuFrameSource, Mode7Regs, ObjRegs, RawScanlineFrame,
    RawScanlineRegs, ScanlineRegs,
};
pub use modern_gpu::{
    ModernGpuCompositor, ModernGpuHeadless, ModernGpuVariantHeadless, ModernGpuVariantRenderer,
};
pub use modern_index_compare_stats::{
    ModernIndexCompareFrameOutputInput, ModernIndexCompareFrameReport,
    ModernIndexCompareOutputLine, ModernIndexCompareOutputLines, ModernIndexCompareOutputStream,
    ModernIndexCompareRunConfig, ModernIndexCompareRunConfigError, ModernIndexCompareStats,
};
pub use modern_live_stats::{ModernAssetLiveFrameReport, ModernAssetLiveStats};
pub use renderer_mode::{
    default_renderer_env_for_variant_setting, renderer_env_or_default, source_atlas_renderer_mode,
    variant_atlas_renderer_mode, EffectiveRendererMode, RendererMode,
};

pub fn source_table_from_entries<'a, T>(
    entries: &'a [T],
) -> impl modern_extract::SourceTableView + 'a
where
    T: Copy + Into<(u8, u16, u16)> + 'a,
{
    modern_extract::MappedSourceTableView::from_entries(entries)
}
use std::{
    collections::hash_map::DefaultHasher,
    env,
    hash::{Hash, Hasher},
    path::Path,
    sync::Arc,
};

use wgpu::util::DeviceExt;
use winit::dpi::PhysicalSize;
use winit::window::Window;

// ── Viewport ─────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy)]
struct Viewport {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ViewportScaleMode {
    Integer,
    Fit,
    Stretch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RendererViewportChoice {
    Integer,
    Fit,
    Stretch,
}

impl ViewportScaleMode {
    fn from_env() -> Self {
        let value = env::var("ZELDA3_VIEWPORT_SCALE")
            .ok()
            .or_else(|| env::var("ZELDA3_SCALE_MODE").ok());

        match value.map(|s| s.to_ascii_lowercase()) {
            Some(value) if matches!(value.as_str(), "fit" | "aspect-fit" | "aspect_fit") => {
                Self::Fit
            }
            Some(value) if matches!(value.as_str(), "stretch" | "fullscreen") => Self::Stretch,
            Some(value) if matches!(value.as_str(), "integer" | "pixel" | "pixel-perfect") => {
                Self::Integer
            }
            Some(_) => Self::Integer,
            None if env::var_os("ZELDA3_STEAMDECK").is_some() => Self::Fit,
            None => Self::Integer,
        }
    }

    fn from_runtime_choice(choice: RendererViewportChoice) -> Self {
        match choice {
            RendererViewportChoice::Integer => Self::Integer,
            RendererViewportChoice::Fit => Self::Fit,
            RendererViewportChoice::Stretch => Self::Stretch,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
enum PresentationMode {
    Off,
    Sharp,
    Crt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RendererPresentationChoice {
    Off,
    Sharp,
    Crt,
}

impl PresentationMode {
    fn from_env() -> Self {
        Self::from_value(env::var("ZELDA3_PRESENTATION").ok().as_deref())
    }

    fn from_value(value: Option<&str>) -> Self {
        match value.map(|s| s.to_ascii_lowercase()) {
            Some(value) if matches!(value.as_str(), "sharp" | "sharp-bilinear") => Self::Sharp,
            Some(value) if matches!(value.as_str(), "crt" | "scanline" | "scanlines") => Self::Crt,
            Some(value) if matches!(value.as_str(), "off" | "none" | "nearest") => Self::Off,
            Some(_) | None => Self::Off,
        }
    }

    fn next(self) -> Self {
        match self {
            Self::Off => Self::Sharp,
            Self::Sharp => Self::Crt,
            Self::Crt => Self::Off,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
enum LightingMode {
    Off,
    Ambient,
    Dynamic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RendererLightingChoice {
    Off,
    Ambient,
    Dynamic,
}

impl LightingMode {
    fn from_env() -> Self {
        Self::from_value(env::var("ZELDA3_LIGHTING").ok().as_deref())
    }

    fn from_value(value: Option<&str>) -> Self {
        match value.map(|s| s.to_ascii_lowercase()) {
            Some(value) if value == "ambient" => Self::Ambient,
            Some(value) if value == "dynamic" => Self::Dynamic,
            Some(value) if matches!(value.as_str(), "off" | "none") => Self::Off,
            Some(_) | None => Self::Off,
        }
    }

    fn next(self) -> Self {
        match self {
            Self::Off => Self::Ambient,
            Self::Ambient => Self::Dynamic,
            Self::Dynamic => Self::Off,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
enum ShadowMode {
    Off = 0,
    Raycast = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RendererShadowChoice {
    Off,
    Raycast,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RendererRuntimeSettings {
    pub presentation: RendererPresentationChoice,
    pub lighting: RendererLightingChoice,
    pub shadows: RendererShadowChoice,
    pub viewport: RendererViewportChoice,
}

impl ShadowMode {
    fn from_env() -> Self {
        Self::from_value(env::var("ZELDA3_SHADOWS").ok().as_deref())
    }

    fn from_value(value: Option<&str>) -> Self {
        match value.map(|s| s.to_ascii_lowercase()) {
            Some(value) if value == "raycast" => Self::Raycast,
            Some(value) if matches!(value.as_str(), "off" | "none") => Self::Off,
            Some(_) | None => Self::Off,
        }
    }

    fn next(self) -> Self {
        match self {
            Self::Off => Self::Raycast,
            Self::Raycast => Self::Off,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PresentationParams {
    presentation: PresentationMode,
    lighting: LightingMode,
    shadows: ShadowMode,
}

impl PresentationParams {
    fn from_env() -> Self {
        Self::new(
            PresentationMode::from_env(),
            LightingMode::from_env(),
            ShadowMode::from_env(),
        )
    }

    fn new(presentation: PresentationMode, lighting: LightingMode, shadows: ShadowMode) -> Self {
        Self {
            presentation,
            lighting,
            shadows,
        }
    }

    fn from_runtime_settings(settings: RendererRuntimeSettings) -> Self {
        Self::new(
            match settings.presentation {
                RendererPresentationChoice::Off => PresentationMode::Off,
                RendererPresentationChoice::Sharp => PresentationMode::Sharp,
                RendererPresentationChoice::Crt => PresentationMode::Crt,
            },
            match settings.lighting {
                RendererLightingChoice::Off => LightingMode::Off,
                RendererLightingChoice::Ambient => LightingMode::Ambient,
                RendererLightingChoice::Dynamic => LightingMode::Dynamic,
            },
            match settings.shadows {
                RendererShadowChoice::Off => ShadowMode::Off,
                RendererShadowChoice::Raycast => ShadowMode::Raycast,
            },
        )
    }

    fn cycle_presentation(&mut self) {
        self.presentation = self.presentation.next();
    }

    fn cycle_lighting(&mut self) {
        self.lighting = self.lighting.next();
    }

    fn cycle_shadows(&mut self) {
        self.shadows = self.shadows.next();
    }

    #[cfg(test)]
    fn as_words(&self) -> [u32; 4] {
        [
            self.presentation as u32,
            self.lighting as u32,
            self.shadows as u32,
            0,
        ]
    }
}

const PRESENTATION_NOTICE_FRAMES: u32 = 90;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct PresentationNotice {
    code: u32,
    frames_remaining: u32,
}

impl PresentationNotice {
    fn show_presentation(&mut self, mode: PresentationMode) {
        self.show(match mode {
            PresentationMode::Off => 1,
            PresentationMode::Sharp => 2,
            PresentationMode::Crt => 3,
        });
    }

    fn show_lighting(&mut self, mode: LightingMode) {
        self.show(match mode {
            LightingMode::Off => 10,
            LightingMode::Ambient => 11,
            LightingMode::Dynamic => 12,
        });
    }

    fn show_shadows(&mut self, mode: ShadowMode) {
        self.show(match mode {
            ShadowMode::Off => 20,
            ShadowMode::Raycast => 22,
        });
    }

    fn show_viewport(&mut self, mode: ViewportScaleMode) {
        self.show(match mode {
            ViewportScaleMode::Integer => 30,
            ViewportScaleMode::Fit => 31,
            ViewportScaleMode::Stretch => 32,
        });
    }

    fn show(&mut self, code: u32) {
        self.code = code;
        self.frames_remaining = PRESENTATION_NOTICE_FRAMES;
    }

    fn tick(&mut self) {
        self.frames_remaining = self.frames_remaining.saturating_sub(1);
        if self.frames_remaining == 0 {
            self.code = 0;
        }
    }

    fn code(&self) -> u32 {
        if self.frames_remaining == 0 {
            0
        } else {
            self.code
        }
    }

    fn frames_remaining(&self) -> u32 {
        self.frames_remaining
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuOverlayTab {
    Play,
    Video,
    Controls,
    DeveloperMap,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuOverlayThumbnail {
    RouteStart,
    FileSelect,
    Sanctuary,
    LateDungeon,
    DevRoom,
    LockedOverworld,
    LockedDungeon,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuOverlayModel {
    pub tab: MenuOverlayTab,
    pub selected_index: usize,
    pub lines: Vec<&'static str>,
    pub detail_lines: Vec<String>,
    pub thumbnail: Option<MenuOverlayThumbnail>,
}

impl MenuOverlayModel {
    fn resume_first_play_tab() -> Self {
        Self {
            tab: MenuOverlayTab::Play,
            selected_index: 0,
            lines: vec![
                "PLAY  VIDEO  CONTROLS  DEV MAP",
                "> RESUME QUEST",
                "  VIDEO & EFFECTS",
                "  CONTROLS",
                "DEVELOPER MAP",
                "  SAVE & QUIT",
            ],
            detail_lines: Vec::new(),
            thumbnail: None,
        }
    }
}

fn menu_overlay_lines(menu: &MenuOverlayModel) -> Vec<&'static str> {
    if !menu.lines.is_empty() {
        return menu.lines.clone();
    }
    match menu.tab {
        MenuOverlayTab::Play => MenuOverlayModel::resume_first_play_tab().lines,
        MenuOverlayTab::Video => vec![
            "PLAY  VIDEO  CONTROLS  DEV MAP",
            "> PRESENTATION",
            "  LIGHTING",
            "  SHADOWS",
            "  VIEWPORT",
        ],
        MenuOverlayTab::Controls => vec![
            "PLAY  VIDEO  CONTROLS  DEV MAP",
            "> KEYBOARD",
            "  GAMEPAD",
            "  RESET DEFAULTS",
        ],
        MenuOverlayTab::DeveloperMap => vec![
            "PLAY  VIDEO  CONTROLS  DEV MAP",
            "> CURATED PRESETS",
            "  ROUTE BOOKMARKS",
            "  LOCKED BROWSER",
        ],
    }
}

mod menu_overlay;
mod presentation;
pub use presentation::{PresentationContext, RenderError};
use menu_overlay::*;
use presentation::*;

// ── FrameRenderer ─────────────────────────────────────────────────────────────

/// Presents Zelda frames to a winit window surface.
///
/// The default live path is PNG-backed GPU asset rendering
/// (`assets-variant-gpu`). Classic and diagnostic modes may still upload
/// CPU-produced framebuffers explicitly.
pub struct FrameRenderer {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    pipeline: wgpu::RenderPipeline,
    game_texture: GameTexture,
    bind_group_layout: wgpu::BindGroupLayout,
    presentation_buf: wgpu::Buffer,
    upload_buf: Vec<u8>,
    game_width: u32,
    game_height: u32,
    scale_mode: ViewportScaleMode,
    presentation_params: PresentationParams,
    presentation_notice: PresentationNotice,
    viewport: Viewport,
    log_viewport: bool,
    /// Integer HD scale for source-backed modern asset presentation
    /// (`ZELDA3_HD_SCALE`, default 2), read once at construction.
    hd_scale: modern_hd_overrides::HdScale,
    /// Lazily built on first diagnostic `present_modern_gpu` call
    /// (`assets-anim-gpu` mode).
    modern_gpu: Option<ModernGpuCompositor>,
    /// Lazily built on first `present_modern_variant_gpu` call
    /// (`assets-variant-gpu`, the default modern asset path).
    modern_variant_gpu: Option<ModernGpuVariantRenderer>,
    /// Offscreen Rgba8Unorm 256x224 target the compositor renders into before
    /// it is sampled directly by the presentation blit.
    modern_gpu_target: Option<ModernGpuTarget>,
    /// Reusable transfer buffers for development A/V replay. Keeping
    /// copies in flight lets the CPU prepare subsequent frames while the GPU
    /// transfers earlier compositor results. The authoritative cold path does
    /// not use this pool.
    modern_gpu_readbacks: Option<ModernGpuReadbackPool>,
    modern_source_extraction_cache: Option<ModernSourceExtractionCache>,
    modern_source_extract_nanos: u128,
    modern_compositor_submit_nanos: u128,
    modern_history_submit_nanos: u128,
    modern_surface_present_nanos: u128,
}

const MODERN_GPU_READBACK_WIDTH: u32 = 256;
const MODERN_GPU_READBACK_HEIGHT: u32 = 224;
pub const MODERN_GPU_READBACK_PIPELINE_DEPTH: usize = 3;
const MODERN_GPU_READBACK_SLOTS: usize = MODERN_GPU_READBACK_PIPELINE_DEPTH;

/// Opaque, single-use ownership of one queued modern compositor readback.
#[derive(Debug)]
pub struct ModernGpuReadbackTicket {
    slot: usize,
    sequence: u64,
}

/// Borrowed view of a completed GPU readback. Consumers can hash the visible
/// rows directly without first allocating and copying a contiguous image.
pub struct ModernGpuReadbackView<'a> {
    bytes: &'a [u8],
    bytes_per_row: usize,
    visible_bytes_per_row: usize,
    width: u32,
    height: u32,
}

impl<'a> ModernGpuReadbackView<'a> {
    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn rows(&self) -> impl ExactSizeIterator<Item = &[u8]> + '_ {
        self.bytes
            .chunks_exact(self.bytes_per_row)
            .take(self.height as usize)
            .map(move |row| &row[..self.visible_bytes_per_row])
    }
}

struct ModernGpuReadbackPool {
    slots: Vec<ModernGpuReadbackSlot>,
    next_sequence: u64,
    bytes_per_row: u32,
}

struct ModernGpuReadbackSlot {
    buffer: wgpu::Buffer,
    state: ModernGpuReadbackSlotState,
}

enum ModernGpuReadbackSlotState {
    Available,
    Pending {
        sequence: u64,
        submission: wgpu::SubmissionIndex,
        completion: std::sync::mpsc::Receiver<Result<(), wgpu::BufferAsyncError>>,
    },
    Finishing,
}

impl ModernGpuReadbackPool {
    fn new(device: &wgpu::Device) -> Self {
        let visible_bytes_per_row = MODERN_GPU_READBACK_WIDTH * 4;
        let bytes_per_row =
            visible_bytes_per_row.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let size = u64::from(bytes_per_row * MODERN_GPU_READBACK_HEIGHT);
        let slots = (0..MODERN_GPU_READBACK_SLOTS)
            .map(|slot| ModernGpuReadbackSlot {
                buffer: device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some(match slot {
                        0 => "modern_gpu_readback_0",
                        1 => "modern_gpu_readback_1",
                        _ => "modern_gpu_readback_2",
                    }),
                    size,
                    usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                }),
                state: ModernGpuReadbackSlotState::Available,
            })
            .collect();
        Self {
            slots,
            next_sequence: 0,
            bytes_per_row,
        }
    }
}

#[derive(Debug, Default)]
pub enum ModernAssetFramePresentResult {
    Presented {
        via: &'static str,
        variant_stats: Option<modern_software::VariantAtlasRenderStats>,
    },
    Unsupported {
        via: &'static str,
        variant_stats: Option<modern_software::VariantAtlasRenderStats>,
    },
    #[default]
    Unhandled,
}

impl ModernAssetFramePresentResult {
    pub fn is_presented(&self) -> bool {
        matches!(self, Self::Presented { .. })
    }
}

pub struct ModernAssetFramePresentInput<'a, 'frame, T>
where
    T: Copy + Into<(u8, u16, u16)>,
{
    pub frame: &'a GpuFrame<'frame>,
    pub source_entries: &'a [T],
    pub resources: &'a ModernAssetFrameResources,
    pub player_indoors: u8,
}

pub struct ModernAssetFramePresentOutput {
    pub result: ModernAssetFramePresentResult,
    pub in_dungeon: bool,
}

pub struct ModernAssetFrameLivePresentInput<'a, 'frame, T>
where
    T: Copy + Into<(u8, u16, u16)>,
{
    pub frame: GpuFrameCaptureInput<'frame>,
    pub source_entries: &'a [T],
    pub resources: &'a ModernAssetFrameResources,
    pub stats: &'a mut ModernAssetLiveStats,
    pub player_indoors: u8,
}

/// Renderer-owned resource bundle for live modern-asset presentation.
///
/// `zelda3-bin` owns game state and runtime inputs; the renderer owns which
/// modern asset stores a mode requires and how those stores are routed.
pub struct ModernAssetFrameResources {
    source_atlas: Option<modern_source_atlas::ModernSourceAtlas>,
    variant_atlas: Option<modern_variant_atlas::ModernVariantAtlas>,
    variant_headless: Option<ModernGpuVariantHeadless>,
    gpu_asset_mode: bool,
    variant_gpu_mode: bool,
}

impl ModernAssetFrameResources {
    pub fn load_from_env(root: &Path) -> Result<Self, String> {
        Self::load_for_mode(EffectiveRendererMode::from_env(), root)
    }

    pub fn load_live_gpu_from_env(
        root: &Path,
    ) -> Result<(Self, EffectiveRendererMode<'static>), String> {
        let mode = EffectiveRendererMode::live_gpu_asset_from_env()?;
        let resources = Self::load_for_mode(mode, root)?;
        Ok((resources, mode))
    }

    pub fn load_for_mode(mode: EffectiveRendererMode<'_>, root: &Path) -> Result<Self, String> {
        let variant_atlas = if mode.uses_variant_atlas() {
            Some(modern_variant_atlas::load_modern_canonical_art_atlas(root)?)
        } else {
            None
        };
        let source_atlas = if mode.uses_variant_atlas() {
            Some(
                modern_source_atlas::load_modern_source_atlas(root)
                    .map_err(|e| format!("assets-by-source atlas missing: {e}"))?,
            )
        } else {
            None
        };

        let variant_headless = variant_atlas.as_ref().map(ModernGpuVariantHeadless::new);

        Ok(Self {
            source_atlas,
            variant_atlas,
            variant_headless,
            gpu_asset_mode: mode.uses_gpu_assets(),
            variant_gpu_mode: mode.uses_variant_atlas(),
        })
    }

    pub fn source_atlas(&self) -> Option<&modern_source_atlas::ModernSourceAtlas> {
        self.source_atlas.as_ref()
    }

    pub fn variant_atlas(&self) -> Option<&modern_variant_atlas::ModernVariantAtlas> {
        self.variant_atlas.as_ref()
    }

    pub fn variant_headless(&self) -> Option<&ModernGpuVariantHeadless> {
        self.variant_headless.as_ref()
    }

    pub fn mode7_source_chars(&self) -> Option<&[u8]> {
        self.variant_atlas_mode7_source_chars()
    }

    fn variant_atlas_mode7_source_chars(&self) -> Option<&[u8]> {
        self.variant_atlas
            .as_ref()
            .and_then(modern_variant_atlas::ModernVariantAtlas::mode7_source_chars)
    }

    fn has_mode7_source_art(&self) -> bool {
        self.variant_atlas
            .as_ref()
            .is_some_and(modern_variant_atlas::ModernVariantAtlas::has_mode7_source_art)
    }

    fn gpu_asset_mode(&self) -> bool {
        self.gpu_asset_mode
    }

    fn variant_gpu_mode(&self) -> bool {
        self.variant_gpu_mode
    }

    fn unhandled_gpu_asset_frame_line(&self) -> Option<&'static str> {
        self.gpu_asset_mode
            .then_some("modern asset renderer did not handle a GPU asset frame")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ModernIndexCompareResourcePlan {
    load_source_atlas: bool,
    load_variant_atlas: bool,
    load_gpu_headless: bool,
}

fn modern_index_compare_resource_plan(
    enabled: bool,
    mode: EffectiveRendererMode<'_>,
    allow_source_cpu_fallback: bool,
) -> ModernIndexCompareResourcePlan {
    if !enabled {
        return ModernIndexCompareResourcePlan {
            load_source_atlas: false,
            load_variant_atlas: false,
            load_gpu_headless: false,
        };
    }

    let source_gpu = mode.name() == "assets-anim-gpu";
    let source_cpu = allow_source_cpu_fallback && mode.name() == "assets-anim";
    let variant_gpu = mode.uses_variant_atlas();
    ModernIndexCompareResourcePlan {
        load_source_atlas: source_gpu || source_cpu || variant_gpu,
        load_variant_atlas: variant_gpu,
        load_gpu_headless: source_gpu || variant_gpu,
    }
}

/// Renderer-owned resource bundle for modern-index compare runs.
///
/// The binary decides whether a compare is requested and supplies the effective
/// renderer mode. The renderer owns which atlases and headless GPU helpers that
/// mode needs for modern-index rendering.
pub struct ModernIndexCompareResources {
    source_atlas: Option<modern_source_atlas::ModernSourceAtlas>,
    gpu_headless: Option<ModernGpuHeadless>,
    variant_headless: Option<ModernGpuVariantHeadless>,
}

pub struct ModernAssetReadbackFrame {
    pub rgba: Vec<u8>,
    pub via: &'static str,
    pub variant_stats: Option<modern_software::VariantAtlasRenderStats>,
}

fn source_backed_missing_art_is_resolvable(reason: &str, missing_source_count: usize) -> bool {
    reason == "missing-art" && missing_source_count == 0
}

pub struct ModernAssetValidationFrame {
    pub via: &'static str,
    pub timings: modern_gpu::ModernIndexCompareValidationTimings,
}

impl ModernIndexCompareResources {
    pub fn load_from_env(
        enabled: bool,
        root: &Path,
        allow_source_cpu_fallback: bool,
    ) -> Result<Self, String> {
        Self::load_for_mode(
            enabled,
            EffectiveRendererMode::from_env(),
            root,
            allow_source_cpu_fallback,
        )
    }

    pub fn load_live_gpu_from_env(enabled: bool, root: &Path) -> Result<Self, String> {
        Self::load_for_mode(
            enabled,
            EffectiveRendererMode::live_gpu_asset_from_env()?,
            root,
            false,
        )
    }

    pub fn load_for_mode(
        enabled: bool,
        mode: EffectiveRendererMode<'_>,
        root: &Path,
        allow_source_cpu_fallback: bool,
    ) -> Result<Self, String> {
        let plan = modern_index_compare_resource_plan(enabled, mode, allow_source_cpu_fallback);
        let source_atlas = if plan.load_source_atlas {
            Some(
                modern_source_atlas::load_modern_source_atlas(root)
                    .map_err(|e| format!("assets-by-source atlas load failed: {e}"))?,
            )
        } else {
            None
        };
        let variant_atlas = if plan.load_variant_atlas {
            Some(
                modern_variant_atlas::load_modern_canonical_art_atlas(root)
                    .map_err(|e| format!("canonical art atlas load failed: {e}"))?,
            )
        } else {
            None
        };
        let gpu_headless = plan.load_gpu_headless.then(ModernGpuHeadless::new);
        let variant_headless = variant_atlas.as_ref().map(ModernGpuVariantHeadless::new);

        Ok(Self {
            source_atlas,
            gpu_headless,
            variant_headless,
        })
    }

    /// CPU-only comparison resources: the source atlas without any GPU
    /// device. The compare-frame router renders via the software source
    /// compositor (and the CPU Mode-7 path); useful for GPU-free, parallel
    /// comparison runs.
    pub fn load_cpu_compare(root: &Path) -> Result<Self, String> {
        let source_atlas = Some(
            modern_source_atlas::load_modern_source_atlas(root)
                .map_err(|e| format!("assets-by-source atlas load failed: {e}"))?,
        );
        Ok(Self {
            source_atlas,
            gpu_headless: None,
            variant_headless: None,
        })
    }

    pub fn source_atlas(&self) -> Option<&modern_source_atlas::ModernSourceAtlas> {
        self.source_atlas.as_ref()
    }

    pub fn gpu_headless(&self) -> Option<&ModernGpuHeadless> {
        self.gpu_headless.as_ref()
    }

    pub fn variant_headless(&self) -> Option<&ModernGpuVariantHeadless> {
        self.variant_headless.as_ref()
    }

    pub fn variant_atlas(&self) -> Option<&modern_variant_atlas::ModernVariantAtlas> {
        self.variant_headless
            .as_ref()
            .map(ModernGpuVariantHeadless::atlas)
    }

    pub fn render_full_gpu_asset_rgba_from_entries<T>(
        &self,
        frame: &GpuFrame<'_>,
        source_entries: &[T],
        scene: ModernAssetFrameScene,
    ) -> Result<ModernAssetReadbackFrame, String>
    where
        T: Copy + Into<(u8, u16, u16)>,
    {
        if self.variant_headless.is_none() {
            return Err(
                "modern asset GPU readback requires canonical RGBA variant atlas".to_string(),
            );
        }
        let src_table = source_table_from_entries(source_entries);
        if frame.mode != 7 {
            let (rgba, variant_stats) = self
                .variant_headless()
                .expect("checked above")
                .render_live_gpu_rgba_from_sources(
                    frame,
                    &src_table,
                    self.source_atlas()
                        .expect("variant GPU readback requires source atlas"),
                    scene.bg_palette_name(),
                    scene.sprite_palette_name(),
                )?;
            return Ok(ModernAssetReadbackFrame {
                rgba,
                via: "variant-gpu",
                variant_stats: Some(variant_stats),
            });
        }
        let render = modern_gpu::render_modern_index_compare_frame(
            frame,
            Some(&src_table),
            self.source_atlas(),
            self.gpu_headless(),
            self.variant_headless(),
            None,
            scene,
            None,
            false,
        );
        if let Some(fallback) =
            modern_gpu::modern_gpu_path_fallback_reason(render.via, render.variant_stats.as_ref())
        {
            // A source-keyed tile without a pre-baked final-pixel variant is
            // still canonical modern art: the source atlas plus live palette
            // metadata resolves it exactly. This is the same source-backed
            // path accepted by the live presenter below. Only genuinely
            // unresolvable sources (or another fallback class) are unsupported.
            if source_backed_missing_art_is_resolvable(
                fallback.reason,
                render.missing_sources.len(),
            ) {
                return Ok(ModernAssetReadbackFrame {
                    rgba: render.rgba,
                    via: render.via,
                    variant_stats: render.variant_stats,
                });
            }
            let missing_report =
                modern_extract::format_missing_asset_source_report(&render.missing_sources, 4);
            let detail = if missing_report.is_empty() {
                String::new()
            } else {
                format!(" {missing_report}")
            };
            return Err(format!(
                "modern asset GPU readback unsupported via={} reason={} count={}",
                render.via, fallback.reason, fallback.count
            ) + &detail);
        }
        Ok(ModernAssetReadbackFrame {
            rgba: render.rgba,
            via: render.via,
            variant_stats: render.variant_stats,
        })
    }

    /// Render the same modern GPU route accepted by the production presenter.
    ///
    /// This intentionally differs from [`Self::render_full_gpu_asset_rgba_from_entries`]:
    /// the latter is a strict asset-coverage audit that rejects source-backed
    /// dynamic materials when they do not have a pre-baked final-pixel variant.
    /// Production renders those materials on the GPU from canonical source art
    /// plus live material inputs, so parity readback must accept them too. Truly
    /// missing/unkeyable sources and non-production routes remain errors.
    pub fn render_production_gpu_asset_rgba_from_entries<T>(
        &self,
        frame: &GpuFrame<'_>,
        source_entries: &[T],
        scene: ModernAssetFrameScene,
    ) -> Result<ModernAssetReadbackFrame, String>
    where
        T: Copy + Into<(u8, u16, u16)>,
    {
        if self.variant_headless.is_none() {
            return Err(
                "modern asset GPU readback requires canonical RGBA variant atlas".to_string(),
            );
        }
        let src_table = source_table_from_entries(source_entries);
        if frame.mode != 7 {
            let source_atlas = self.source_atlas().ok_or_else(|| {
                "modern production GPU readback requires a source atlas".to_string()
            })?;
            // Native play presents this exact source-keyed GPU compositor. Do
            // not send oracle readback through the separate variant planner:
            // its dynamic-material accounting describes pre-baked variant
            // availability, not the PNG/source GPU path that is actually on
            // screen.
            let resolved = modern_extract::extract_asset_resolved_modern_frame_from_sources(
                frame,
                &src_table,
                source_atlas,
            );
            if resolved.has_unresolved_sources() {
                let report = modern_extract::format_missing_asset_source_report(
                    &resolved.missing_sources,
                    4,
                );
                return Err(format!(
                    "modern production GPU readback has unresolved asset source(s): {report}"
                ));
            }
            let rgba = self
                .gpu_headless()
                .ok_or_else(|| {
                    "modern production GPU readback requires a source GPU compositor".to_string()
                })?
                .render_asset_resolved_gpu_rgba(
                    &resolved.frame,
                    &resolved.bg_cells,
                    &resolved.sprite_cells,
                )?;
            return Ok(ModernAssetReadbackFrame {
                rgba,
                via: "source-gpu",
                variant_stats: None,
            });
        }
        let render = modern_gpu::render_modern_index_compare_frame(
            frame,
            Some(&src_table),
            self.source_atlas(),
            self.gpu_headless(),
            self.variant_headless(),
            None,
            scene,
            None,
            false,
        );
        if let Some(fallback) =
            modern_gpu::modern_gpu_path_fallback_reason(render.via, render.variant_stats.as_ref())
        {
            let missing_report =
                modern_extract::format_missing_asset_source_report(&render.missing_sources, 4);
            let detail = if missing_report.is_empty() {
                String::new()
            } else {
                format!(" {missing_report}")
            };
            return Err(format!(
                "modern production GPU readback unsupported via={} reason={} count={}",
                render.via, fallback.reason, fallback.count,
            ) + &detail);
        }
        Ok(ModernAssetReadbackFrame {
            rgba: render.rgba,
            via: render.via,
            variant_stats: render.variant_stats,
        })
    }

    pub fn validate_full_gpu_asset_from_entries<T>(
        &self,
        frame: &GpuFrame<'_>,
        source_entries: &[T],
        scene: ModernAssetFrameScene,
    ) -> Result<ModernAssetValidationFrame, String>
    where
        T: Copy + Into<(u8, u16, u16)>,
    {
        if self.variant_headless.is_none() {
            return Err(
                "modern asset GPU validation requires canonical RGBA variant atlas".to_string(),
            );
        }
        let src_table = source_table_from_entries(source_entries);
        let render = modern_gpu::validate_modern_index_compare_frame(
            frame,
            Some(&src_table),
            self.source_atlas(),
            self.gpu_headless(),
            self.variant_headless(),
            None,
            scene,
            false,
        );
        if let Some(fallback) =
            modern_gpu::modern_gpu_path_fallback_reason(render.via, render.variant_stats.as_ref())
        {
            if source_backed_missing_art_is_resolvable(
                fallback.reason,
                render.missing_sources.len(),
            ) {
                return Ok(ModernAssetValidationFrame {
                    via: render.via,
                    timings: render.timings,
                });
            }
            let missing_report =
                modern_extract::format_missing_asset_source_report(&render.missing_sources, 4);
            let detail = if missing_report.is_empty() {
                String::new()
            } else {
                format!(" {missing_report}")
            };
            return Err(format!(
                "modern asset GPU validation unsupported via={} reason={} count={}",
                render.via, fallback.reason, fallback.count
            ) + &detail);
        }
        Ok(ModernAssetValidationFrame {
            via: render.via,
            timings: render.timings,
        })
    }

    pub fn validate_full_gpu_asset_from_resolved_frame(
        &self,
        modern_assets: &modern_extract::AssetResolvedModernFrame,
        scene: ModernAssetFrameScene,
    ) -> Result<ModernAssetValidationFrame, String> {
        let Some(variant_headless) = self.variant_headless() else {
            return Err(
                "modern asset GPU validation requires canonical RGBA variant atlas".to_string(),
            );
        };
        let validation = variant_headless.validate_asset_resolved_frame(
            modern_assets,
            scene.bg_palette_name(),
            scene.sprite_palette_name(),
        );
        let render = modern_gpu::ModernIndexCompareValidation {
            via: "variant-gpu",
            variant_stats: Some(validation.stats),
            missing_sources: validation.missing_sources,
            timings: validation.timings,
        };
        if let Some(fallback) =
            modern_gpu::modern_gpu_path_fallback_reason(render.via, render.variant_stats.as_ref())
        {
            if source_backed_missing_art_is_resolvable(
                fallback.reason,
                render.missing_sources.len(),
            ) {
                return Ok(ModernAssetValidationFrame {
                    via: render.via,
                    timings: render.timings,
                });
            }
            let missing_report =
                modern_extract::format_missing_asset_source_report(&render.missing_sources, 4);
            let detail = if missing_report.is_empty() {
                String::new()
            } else {
                format!(" {missing_report}")
            };
            return Err(format!(
                "modern asset GPU validation unsupported via={} reason={} count={}",
                render.via, fallback.reason, fallback.count
            ) + &detail);
        }
        Ok(ModernAssetValidationFrame {
            via: render.via,
            timings: render.timings,
        })
    }
}

/// Renderer-owned resource bundle for the legacy modern-atlas compare path.
///
/// The binary supplies only whether the diagnostic compare is requested. The
/// renderer owns which atlas that compare path needs.
pub struct ModernAtlasCompareResources {
    atlas: Option<modern_assets::ModernTileAtlasAsset>,
}

struct ModernAtlasCompareFrameInput<'a, 'frame> {
    pub frame: u32,
    pub gpu_frame: &'a GpuFrame<'frame>,
    pub classic_rgba: &'a [u8],
}

pub struct ModernAtlasCompareFrameReport {
    pub line: String,
    pub result: modern_gpu::ModernAtlasCompareResult,
}

impl ModernAtlasCompareResources {
    pub fn load(enabled: bool, root: &Path) -> Result<Self, String> {
        let atlas = if enabled {
            Some(
                modern_assets::load_modern_overworld_tile_atlas(root)
                    .map_err(|e| format!("modern atlas load failed: {e}"))?,
            )
        } else {
            None
        };
        Ok(Self { atlas })
    }

    pub fn atlas(&self) -> Option<&modern_assets::ModernTileAtlasAsset> {
        self.atlas.as_ref()
    }

    fn compare_frame(
        &self,
        input: ModernAtlasCompareFrameInput<'_, '_>,
    ) -> Option<ModernAtlasCompareFrameReport> {
        let atlas = self.atlas.as_ref()?;
        let result =
            modern_gpu::compare_modern_atlas_to_rgba(input.classic_rgba, input.gpu_frame, atlas);
        let line = modern_atlas_compare_frame_line(input.frame, &result);
        Some(ModernAtlasCompareFrameReport { line, result })
    }

    pub fn compare_frame_rgba(
        &self,
        frame: u32,
        gpu_frame: &GpuFrame<'_>,
        classic_rgba: &[u8],
    ) -> Option<ModernAtlasCompareFrameReport> {
        self.compare_frame(ModernAtlasCompareFrameInput {
            frame,
            gpu_frame,
            classic_rgba,
        })
    }
}

fn modern_atlas_compare_frame_line(
    frame: u32,
    result: &modern_gpu::ModernAtlasCompareResult,
) -> String {
    format!(
        "modern_render_compare frame={frame} old=0x{:08x} modern=0x{:08x} match={}",
        result.classic_hash, result.modern_hash, result.matches
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModernAssetFrameScene {
    in_dungeon: bool,
}

impl ModernAssetFrameScene {
    pub const DUNGEON_BG_PALETTE_NAME: &'static str = "palette_dung_bg_main";
    pub const OVERWORLD_BG_PALETTE_NAME: &'static str = "palette_overworld_bg_main";
    pub const SPRITE_PALETTE_NAME: &'static str = "palette_main_spr";

    pub const fn from_in_dungeon(in_dungeon: bool) -> Self {
        Self { in_dungeon }
    }

    pub const fn from_player_indoors_flag(player_indoors: u8) -> Self {
        Self {
            in_dungeon: player_indoors != 0,
        }
    }

    pub const fn in_dungeon(self) -> bool {
        self.in_dungeon
    }

    pub const fn bg_palette_name(self) -> &'static str {
        if self.in_dungeon {
            Self::DUNGEON_BG_PALETTE_NAME
        } else {
            Self::OVERWORLD_BG_PALETTE_NAME
        }
    }

    pub const fn sprite_palette_name(self) -> &'static str {
        Self::SPRITE_PALETTE_NAME
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ModernIndexCompareScene {
    mode_label: String,
    asset_scene: ModernAssetFrameScene,
}

impl ModernIndexCompareScene {
    pub fn from_main_module_and_player_indoors_flag(main_module: u8, player_indoors: u8) -> Self {
        let mode_label = match main_module {
            9 | 11 => "ow".to_string(),
            7 | 16 => "dungeon".to_string(),
            module => format!("mod{module}"),
        };
        Self {
            mode_label,
            asset_scene: ModernAssetFrameScene::from_player_indoors_flag(player_indoors),
        }
    }

    pub fn mode_label(&self) -> &str {
        &self.mode_label
    }

    pub const fn asset_scene(&self) -> ModernAssetFrameScene {
        self.asset_scene
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ModernAssetFramePresentRoute {
    Mode7SourceGpu,
    SourceVariantGpu,
    Unhandled,
}

fn modern_asset_frame_present_route(
    frame_mode: u8,
    has_src_table: bool,
    has_source_atlas: bool,
    has_variant_atlas: bool,
    has_mode7_source_chars: bool,
    has_mode7_source_art: bool,
    gpu_asset_mode: bool,
    variant_gpu_mode: bool,
) -> ModernAssetFramePresentRoute {
    if frame_mode == 7 {
        return if variant_gpu_mode {
            if gpu_asset_mode && has_mode7_source_chars && has_mode7_source_art {
                ModernAssetFramePresentRoute::Mode7SourceGpu
            } else {
                ModernAssetFramePresentRoute::Unhandled
            }
        } else if gpu_asset_mode && has_mode7_source_chars {
            ModernAssetFramePresentRoute::Mode7SourceGpu
        } else {
            ModernAssetFramePresentRoute::Unhandled
        };
    }

    if variant_gpu_mode {
        if gpu_asset_mode && has_src_table && has_source_atlas && has_variant_atlas {
            return ModernAssetFramePresentRoute::SourceVariantGpu;
        }
        return ModernAssetFramePresentRoute::Unhandled;
    }

    ModernAssetFramePresentRoute::Unhandled
}

impl FrameRenderer {
    fn snes9x_timings_enabled() -> bool {
        static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *ENABLED.get_or_init(|| crate::debug_env::var_os!("ZELDA3_SNES9X_TIMING").is_some())
    }

    pub async fn new(window: Arc<Window>, game_width: u32, game_height: u32) -> Self {
        let instance = create_wgpu_instance();
        let surface = instance.create_surface(Arc::clone(&window)).unwrap();
        let (adapter, device, queue) = create_device_queue(&instance, Some(&surface)).await;

        let caps = surface.get_capabilities(&adapter);

        // Prefer a non-sRGB format so SNES palette values aren't double-gamma'd.
        let surface_format = caps
            .formats
            .iter()
            .copied()
            .find(|f| {
                !f.is_srgb()
                    && matches!(
                        f,
                        wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Rgba8Unorm
                    )
            })
            .unwrap_or(caps.formats[0]);

        let size = window.inner_size();
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);

        let presentation_params = PresentationParams::from_env();
        let (texture, bind_group_layout, bind_group, presentation_buf) =
            create_game_texture_resources(&device, game_width, game_height, presentation_params);
        let game_texture = GameTexture {
            texture,
            bind_group,
            width: game_width,
            height: game_height,
        };
        let pipeline = create_blit_pipeline(&device, &bind_group_layout, surface_format);
        let scale_mode = ViewportScaleMode::from_env();
        let viewport = compute_viewport(
            config.width,
            config.height,
            game_width,
            game_height,
            scale_mode,
        );
        let upload_buf = vec![0u8; (game_width * game_height * 4) as usize];
        let hd_scale = modern_hd_overrides::HdScale::from_env();

        Self {
            surface,
            device,
            queue,
            config,
            pipeline,
            game_texture,
            bind_group_layout,
            presentation_buf,
            upload_buf,
            game_width,
            game_height,
            scale_mode,
            presentation_params,
            presentation_notice: PresentationNotice::default(),
            viewport,
            log_viewport: crate::debug_env::var_os!("ZELDA3_RENDER_VIEWPORT_LOG").is_some(),
            hd_scale,
            modern_gpu: None,
            modern_variant_gpu: None,
            modern_gpu_target: None,
            modern_gpu_readbacks: None,
            modern_source_extraction_cache: None,
            modern_source_extract_nanos: 0,
            modern_compositor_submit_nanos: 0,
            modern_history_submit_nanos: 0,
            modern_surface_present_nanos: 0,
        }
    }

    pub fn modern_source_gpu_timing_millis(&self) -> (u128, u128, u128, u128) {
        (
            self.modern_source_extract_nanos / 1_000_000,
            self.modern_compositor_submit_nanos / 1_000_000,
            self.modern_history_submit_nanos / 1_000_000,
            self.modern_surface_present_nanos / 1_000_000,
        )
    }

    /// Current live HD scale (`ZELDA3_HD_SCALE`, default 2), cached at
    /// construction. Callers that render the modern sources+overrides path
    /// themselves (see module docs on `hd_scale` field) use this so their
    /// finished RGBA uses the same configured scale as the live asset route.
    pub fn hd_scale(&self) -> u32 {
        self.hd_scale.get()
    }

    pub fn cycle_presentation_mode(&mut self) {
        self.presentation_params.cycle_presentation();
        self.presentation_notice
            .show_presentation(self.presentation_params.presentation);
        self.rebuild_presentation_bind_groups();
        self.write_cpu_presentation_params();
    }

    pub fn cycle_lighting_mode(&mut self) {
        self.presentation_params.cycle_lighting();
        self.presentation_notice
            .show_lighting(self.presentation_params.lighting);
        self.write_cpu_presentation_params();
    }

    pub fn cycle_shadow_mode(&mut self) {
        self.presentation_params.cycle_shadows();
        self.presentation_notice
            .show_shadows(self.presentation_params.shadows);
        self.write_cpu_presentation_params();
    }

    pub fn apply_runtime_settings(&mut self, settings: RendererRuntimeSettings) {
        let next_scale_mode = ViewportScaleMode::from_runtime_choice(settings.viewport);
        let next = PresentationParams::from_runtime_settings(settings);
        let presentation_changed = self.presentation_params.presentation != next.presentation;
        let lighting_changed = self.presentation_params.lighting != next.lighting;
        let shadows_changed = self.presentation_params.shadows != next.shadows;
        let viewport_changed = self.scale_mode != next_scale_mode;
        self.presentation_params = next;
        if presentation_changed {
            self.presentation_notice
                .show_presentation(self.presentation_params.presentation);
        } else if lighting_changed {
            self.presentation_notice
                .show_lighting(self.presentation_params.lighting);
        } else if shadows_changed {
            self.presentation_notice
                .show_shadows(self.presentation_params.shadows);
        } else if viewport_changed {
            self.presentation_notice.show_viewport(next_scale_mode);
        }
        if viewport_changed {
            self.scale_mode = next_scale_mode;
            self.viewport = compute_viewport(
                self.config.width,
                self.config.height,
                self.game_width,
                self.game_height,
                self.scale_mode,
            );
        }
        if presentation_changed {
            self.rebuild_presentation_bind_groups();
        }
        self.write_cpu_presentation_params();
    }

    fn write_cpu_presentation_params(&self) {
        let bytes = build_presentation_uniform_bytes_with_notice(
            self.presentation_params,
            PresentationContext::default(),
            &[],
            &[0; PRESENTATION_OCCLUDER_WORDS],
            self.presentation_notice,
        );
        self.queue.write_buffer(&self.presentation_buf, 0, &bytes);
    }

    fn tick_presentation_notice(&mut self) {
        self.presentation_notice.tick();
    }

    fn rebuild_presentation_bind_groups(&mut self) {
        let game_texture_view = self
            .game_texture
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let sampler = create_presentation_sampler(
            &self.device,
            self.presentation_params.presentation,
            "blit",
        );
        self.game_texture.bind_group = create_blit_bind_group(
            &self.device,
            &self.bind_group_layout,
            &game_texture_view,
            &sampler,
            &self.presentation_buf,
            "blit",
        );

        if let Some(target) = &mut self.modern_gpu_target {
            let modern_sampler = create_presentation_sampler(
                &self.device,
                self.presentation_params.presentation,
                "modern_gpu_blit",
            );
            target.bind_group = create_blit_bind_group(
                &self.device,
                &self.bind_group_layout,
                &target.view,
                &modern_sampler,
                &self.presentation_buf,
                "modern_gpu_blit",
            );
        }
    }

    pub fn resize(&mut self, new_size: PhysicalSize<u32>) {
        if new_size.width == 0 || new_size.height == 0 {
            return;
        }
        self.config.width = new_size.width;
        self.config.height = new_size.height;
        self.surface.configure(&self.device, &self.config);
        self.viewport = compute_viewport(
            new_size.width,
            new_size.height,
            self.game_width,
            self.game_height,
            self.scale_mode,
        );
    }

    pub fn wait_idle(&self) {
        let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
    }

    pub fn read_modern_gpu_target_rgba(&self) -> Option<Vec<u8>> {
        let target = self.modern_gpu_target.as_ref()?;
        let width = 256u32;
        let height = 224u32;
        let row_bytes = width * 4;
        let readback_bytes_per_row = row_bytes.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let readback = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("modern_gpu_live_target_readback"),
            size: (readback_bytes_per_row * height) as u64,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("modern_gpu_live_target_readback"),
            });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &target.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &readback,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(readback_bytes_per_row),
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
            .expect("GPU poll failed during live target readback");
        let mapped = slice.get_mapped_range();
        let mut out = Vec::with_capacity((row_bytes * height) as usize);
        let stride = readback_bytes_per_row as usize;
        let row_bytes = row_bytes as usize;
        for row in 0..height as usize {
            out.extend_from_slice(&mapped[row * stride..row * stride + row_bytes]);
        }
        drop(mapped);
        readback.unmap();
        Some(out)
    }

    /// Queue a copy of the current modern compositor target into one of three
    /// persistent readback buffers. The returned ticket must be finished in
    /// submission order before its slot can be reused.
    pub fn queue_modern_gpu_target_readback(&mut self) -> Result<ModernGpuReadbackTicket, String> {
        let target = self
            .modern_gpu_target
            .as_ref()
            .ok_or_else(|| "modern GPU target has not been rendered".to_string())?;
        let pool = self
            .modern_gpu_readbacks
            .get_or_insert_with(|| ModernGpuReadbackPool::new(&self.device));
        let slot_index = pool
            .slots
            .iter()
            .position(|slot| matches!(slot.state, ModernGpuReadbackSlotState::Available))
            .ok_or_else(|| {
                format!("all {MODERN_GPU_READBACK_SLOTS} modern GPU readback slots are in flight")
            })?;
        let sequence = pool.next_sequence;
        pool.next_sequence = pool.next_sequence.wrapping_add(1);
        let slot = &mut pool.slots[slot_index];
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("modern_gpu_pipelined_readback"),
            });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &target.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &slot.buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(pool.bytes_per_row),
                    rows_per_image: None,
                },
            },
            wgpu::Extent3d {
                width: MODERN_GPU_READBACK_WIDTH,
                height: MODERN_GPU_READBACK_HEIGHT,
                depth_or_array_layers: 1,
            },
        );
        let submission = self.queue.submit([encoder.finish()]);
        let (sender, completion) = std::sync::mpsc::sync_channel(1);
        slot.buffer
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |result| {
                let _ = sender.send(result);
            });
        slot.state = ModernGpuReadbackSlotState::Pending {
            sequence,
            submission,
            completion,
        };
        Ok(ModernGpuReadbackTicket {
            slot: slot_index,
            sequence,
        })
    }

    /// Wait only for `ticket`'s GPU submission, then expose its mapped rows to
    /// `consume`. The slot is unmapped and returned to the pool afterwards.
    pub fn finish_modern_gpu_target_readback<R>(
        &mut self,
        ticket: ModernGpuReadbackTicket,
        consume: impl FnOnce(ModernGpuReadbackView<'_>) -> R,
    ) -> Result<R, String> {
        let pool = self
            .modern_gpu_readbacks
            .as_mut()
            .ok_or_else(|| "modern GPU readback pool was not initialized".to_string())?;
        let slot = pool
            .slots
            .get_mut(ticket.slot)
            .ok_or_else(|| format!("invalid modern GPU readback slot {}", ticket.slot))?;
        let (submission, completion) =
            match std::mem::replace(&mut slot.state, ModernGpuReadbackSlotState::Finishing) {
                ModernGpuReadbackSlotState::Pending {
                    sequence,
                    submission,
                    completion,
                } if sequence == ticket.sequence => (submission, completion),
                state => {
                    slot.state = state;
                    return Err(format!(
                        "modern GPU readback ticket {} does not own slot {}",
                        ticket.sequence, ticket.slot
                    ));
                }
            };
        if let Err(error) = self.device.poll(wgpu::PollType::Wait {
            submission_index: Some(submission),
            timeout: None,
        }) {
            slot.state = ModernGpuReadbackSlotState::Available;
            return Err(format!(
                "GPU poll failed during pipelined readback: {error}"
            ));
        }
        match completion.recv() {
            Ok(Ok(())) => {}
            Ok(Err(error)) => {
                slot.state = ModernGpuReadbackSlotState::Available;
                return Err(format!("GPU map failed during pipelined readback: {error}"));
            }
            Err(error) => {
                slot.state = ModernGpuReadbackSlotState::Available;
                return Err(format!(
                    "GPU map callback closed during pipelined readback: {error}"
                ));
            }
        }
        let mapped = slot.buffer.slice(..).get_mapped_range();
        let result = consume(ModernGpuReadbackView {
            bytes: &mapped,
            bytes_per_row: pool.bytes_per_row as usize,
            visible_bytes_per_row: (MODERN_GPU_READBACK_WIDTH * 4) as usize,
            width: MODERN_GPU_READBACK_WIDTH,
            height: MODERN_GPU_READBACK_HEIGHT,
        });
        drop(mapped);
        slot.buffer.unmap();
        slot.state = ModernGpuReadbackSlotState::Available;
        Ok(result)
    }

    pub fn read_modern_gpu_screen_pixel(&self, x: u32, y: u32) -> Option<(u32, u32)> {
        self.modern_gpu
            .as_ref()?
            .read_screen_pixel(&self.device, &self.queue, x, y)
    }

    fn maybe_log_viewport(&mut self) {
        if !self.log_viewport {
            return;
        }
        eprintln!(
            "renderer viewport: mode={:?} surface={}x{} game={}x{} viewport={:.1},{:.1} {:.1}x{:.1}",
            self.scale_mode,
            self.config.width,
            self.config.height,
            self.game_width,
            self.game_height,
            self.viewport.x,
            self.viewport.y,
            self.viewport.w,
            self.viewport.h
        );
        self.log_viewport = false;
    }

    /// Upload one frame of pixels. `pixels` must be `game_width * game_height`
    /// packed `u32` values in PPU format `0xFF_RR_GG_BB`. Always native
    /// 256×224 (the classic path never runs at HD scale), but still routed
    /// through [`GameTexture::ensure_size`] so the texture shrinks back down
    /// if a prior modern HD frame grew it.
    pub fn upload_frame(&mut self, pixels: &[u32]) {
        self.game_texture.ensure_size(
            &self.device,
            &self.bind_group_layout,
            &self.presentation_buf,
            self.presentation_params.presentation,
            self.game_width,
            self.game_height,
        );
        upload_ppu_pixels(
            &self.queue,
            &self.game_texture.texture,
            pixels,
            &mut self.upload_buf,
            self.game_width,
            self.game_height,
        );
    }

    pub fn render_menu_overlay(&mut self, menu: &MenuOverlayModel) -> Result<(), RenderError> {
        let pixels = build_menu_overlay_pixels(menu, self.game_width, self.game_height);
        self.upload_frame(&pixels);
        self.render()
    }

    /// Upload an already-RGBA (R,G,B,A byte order) framebuffer straight into the
    /// `Rgba8Unorm` game texture — no BGR→RGB swap (unlike `upload_frame`, whose
    /// input is packed PPU `0xAARRGGBB` u32s). `rgba` must be `width * height * 4`
    /// bytes; the game texture is recreated first if `(width, height)` changed
    /// (e.g. the modern renderer's HD scale), via [`GameTexture::ensure_size`].
    pub fn upload_rgba8(&mut self, rgba: &[u8], width: u32, height: u32) {
        self.game_texture.ensure_size(
            &self.device,
            &self.bind_group_layout,
            &self.presentation_buf,
            self.presentation_params.presentation,
            width,
            height,
        );
        debug_assert_eq!(rgba.len(), (width * height * 4) as usize);
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.game_texture.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * 4),
                rows_per_image: None,
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
    }

    /// Present an already-composited modern frame built by the caller (the
    /// sources+overrides path in `zelda3-bin`'s live present loop, which holds
    /// the CHR-source table `FrameRenderer` can't reach. `width`/`height`
    /// should be `scale*256 × scale*224` for [`FrameRenderer::hd_scale`]; the
    /// game texture is recreated on size change via [`GameTexture::ensure_size`].
    pub fn present_modern_rgba(
        &mut self,
        rgba: &[u8],
        width: u32,
        height: u32,
    ) -> Result<(), RenderError> {
        self.upload_rgba8(rgba, width, height);
        self.render()
    }

    /// Modern source-atlas present path for callers that hold the live CHR
    /// source table. The caller supplies the source table and HD override
    /// context, while the renderer owns composition, scale selection, upload,
    /// and final presentation.
    pub fn present_modern_frame_from_sources<S: modern_extract::SourceTableView + ?Sized>(
        &mut self,
        frame: &GpuFrame<'_>,
        src_table: &S,
        atlas: &modern_source_atlas::ModernSourceAtlas,
        ctx: &modern_hd_overrides::HdOverrideCtx,
    ) -> Result<(), RenderError> {
        let scale = self.hd_scale.get();
        let rgba = modern_extract::render_modern_frame_full_scaled_from_sources(
            frame, src_table, atlas, ctx, scale,
        );
        self.present_modern_rgba(&rgba, 256 * scale, 224 * scale)
    }

    /// Present one live modern-asset frame using the route required by the
    /// active asset mode. The caller supplies game-owned inputs (source table
    /// and semantic scene state); this method owns the route and asset-palette
    /// choices across source-backed variant GPU and source-backed Mode 7.
    /// Indexed GPU diagnostics use lower-level renderer entry points instead.
    /// Frames without source/variant inputs are unhandled instead of falling
    /// back to indexed or live-VRAM rendering.
    pub fn present_modern_asset_frame<S: modern_extract::SourceTableView + ?Sized>(
        &mut self,
        frame: &GpuFrame<'_>,
        src_table: Option<&S>,
        resources: &ModernAssetFrameResources,
        scene: ModernAssetFrameScene,
    ) -> Result<ModernAssetFramePresentResult, RenderError> {
        self.render_modern_asset_frame(frame, src_table, resources, scene, true)
    }

    /// Render the production modern-asset route into its persistent 256x224
    /// GPU target without acquiring or presenting a native-window surface.
    /// This shares the exact scene builder, compositor, scanout history, and
    /// final target used by [`Self::present_modern_asset_frame`]; only the
    /// presentation blit is omitted so headless parity work is not paced by a
    /// display surface.
    pub fn render_modern_asset_frame_offscreen<S: modern_extract::SourceTableView + ?Sized>(
        &mut self,
        frame: &GpuFrame<'_>,
        src_table: Option<&S>,
        resources: &ModernAssetFrameResources,
        scene: ModernAssetFrameScene,
    ) -> Result<ModernAssetFramePresentResult, RenderError> {
        self.render_modern_asset_frame(frame, src_table, resources, scene, false)
    }

    fn render_modern_asset_frame<S: modern_extract::SourceTableView + ?Sized>(
        &mut self,
        frame: &GpuFrame<'_>,
        src_table: Option<&S>,
        resources: &ModernAssetFrameResources,
        _scene: ModernAssetFrameScene,
        present_surface: bool,
    ) -> Result<ModernAssetFramePresentResult, RenderError> {
        // Reset/startup material is an explicit modern-frame input, not Mode-7
        // game art.  The dedicated Mode-7 route uploads its own CPU result and
        // therefore cannot carry this material through its finalizer.  Route
        // it through the normal source compositor instead, which is the same
        // GPU finalizer used by every other source-backed frame.
        if frame.hardware_startup_transient.is_some() {
            self.present_modern_source_gpu_from_sources(
                frame,
                src_table.expect("startup material requires source table"),
                resources
                    .source_atlas()
                    .expect("startup material requires source atlas"),
                resources.variant_atlas(),
                present_surface,
            )?;
            return Ok(ModernAssetFramePresentResult::Presented {
                via: "source-gpu-startup-material",
                variant_stats: None,
            });
        }
        let mode7_source_chars = resources.mode7_source_chars();
        match modern_asset_frame_present_route(
            frame.mode,
            src_table.is_some(),
            resources.source_atlas().is_some(),
            resources.variant_atlas().is_some(),
            mode7_source_chars.is_some(),
            resources.has_mode7_source_art(),
            resources.gpu_asset_mode(),
            resources.variant_gpu_mode(),
        ) {
            ModernAssetFramePresentRoute::Mode7SourceGpu => {
                self.render_modern_mode7_source_gpu(
                    frame,
                    mode7_source_chars.expect("route requires Mode 7 source chars"),
                    present_surface,
                )?;
                Ok(ModernAssetFramePresentResult::Presented {
                    via: "mode7-source-gpu",
                    variant_stats: None,
                })
            }
            ModernAssetFramePresentRoute::SourceVariantGpu => {
                self.present_modern_source_gpu_from_sources(
                    frame,
                    src_table.expect("route requires source table"),
                    resources
                        .source_atlas()
                        .expect("route requires source atlas"),
                    resources.variant_atlas(),
                    present_surface,
                )?;
                Ok(ModernAssetFramePresentResult::Presented {
                    // Native window and oracle readback deliberately share
                    // this source-resolved compositor. Variant planning remains
                    // authoring/diagnostic-only until it can prove identical
                    // output for every live frame.
                    via: "source-gpu",
                    variant_stats: None,
                })
            }
            ModernAssetFramePresentRoute::Unhandled => Ok(ModernAssetFramePresentResult::Unhandled),
        }
    }

    pub fn present_modern_asset_frame_from_entries<T>(
        &mut self,
        input: ModernAssetFramePresentInput<'_, '_, T>,
    ) -> Result<ModernAssetFramePresentOutput, RenderError>
    where
        T: Copy + Into<(u8, u16, u16)>,
    {
        let src_table = source_table_from_entries(input.source_entries);
        let scene = ModernAssetFrameScene::from_player_indoors_flag(input.player_indoors);
        let result =
            self.present_modern_asset_frame(input.frame, Some(&src_table), input.resources, scene)?;
        Ok(ModernAssetFramePresentOutput {
            result,
            in_dungeon: scene.in_dungeon(),
        })
    }

    pub fn render_modern_asset_frame_offscreen_from_entries<T>(
        &mut self,
        input: ModernAssetFramePresentInput<'_, '_, T>,
    ) -> Result<ModernAssetFramePresentOutput, RenderError>
    where
        T: Copy + Into<(u8, u16, u16)>,
    {
        let src_table = source_table_from_entries(input.source_entries);
        let scene = ModernAssetFrameScene::from_player_indoors_flag(input.player_indoors);
        let result = self.render_modern_asset_frame_offscreen(
            input.frame,
            Some(&src_table),
            input.resources,
            scene,
        )?;
        Ok(ModernAssetFramePresentOutput {
            result,
            in_dungeon: scene.in_dungeon(),
        })
    }

    /// Present the semantic source atlas through the production GPU compositor.
    /// This is the single live route used both by the native window and by
    /// oracle readback; it does not decode a classic PPU frame or use a
    /// variant/fallback renderer.
    fn present_modern_source_gpu_from_sources<S: modern_extract::SourceTableView + ?Sized>(
        &mut self,
        frame: &GpuFrame<'_>,
        src_table: &S,
        atlas: &modern_source_atlas::ModernSourceAtlas,
        variant_atlas: Option<&modern_variant_atlas::ModernVariantAtlas>,
        present_surface: bool,
    ) -> Result<(), RenderError> {
        let timing_started = Self::snes9x_timings_enabled().then(std::time::Instant::now);
        let (mut modern, mut bg_cells) =
            modern_extract::extract_modern_frame_from_sources(frame, src_table, atlas);
        if let Some(glyph_atlas) =
            variant_atlas.and_then(|atlas| atlas.dialogue_vwf_glyph_atlas.as_ref())
        {
            let visible_runs = modern.vwf_glyph_runs_for_draw().to_vec();
            modern_extract::append_source_vwf_glyph_cells(
                &mut modern,
                &mut bg_cells,
                glyph_atlas,
                &visible_runs,
            );
        }
        let (sprite_cells, sprites) =
            modern_extract::extract_modern_sprites_from_sources(frame, src_table, atlas);
        modern.index_sprites = sprites;
        if let Some(started) = timing_started {
            self.modern_source_extract_nanos += started.elapsed().as_nanos();
        }
        self.render_modern_gpu(&modern, &bg_cells, &sprite_cells, present_surface)
    }

    /// Diagnostic GPU present of the indexed source-atlas path
    /// (`ZELDA3_RENDERER=assets-anim-gpu`).
    /// Renders the compositor into an offscreen 256x224 target, then samples
    /// that target directly in the presentation blit. No CPU readback.
    pub fn present_modern_gpu(
        &mut self,
        frame: &modern_frame::ModernFrame,
        bg_cells: &[modern_index_atlas::ModernIndexTile],
        sprite_cells: &[modern_index_atlas::ModernIndexTile],
    ) -> Result<(), RenderError> {
        self.render_modern_gpu(frame, bg_cells, sprite_cells, true)
    }

    fn render_modern_gpu(
        &mut self,
        frame: &modern_frame::ModernFrame,
        bg_cells: &[modern_index_atlas::ModernIndexTile],
        sprite_cells: &[modern_index_atlas::ModernIndexTile],
        present_surface: bool,
    ) -> Result<(), RenderError> {
        let timing_enabled = Self::snes9x_timings_enabled();
        let mut history_nanos = 0;
        let format = wgpu::TextureFormat::Rgba8Unorm;
        if self.modern_gpu.is_none() {
            self.modern_gpu = Some(ModernGpuCompositor::new(&self.device, &self.queue, format));
        }
        self.ensure_modern_gpu_target(format);

        let history_rows = active_display_history_rows(frame).filter(|_| {
            self.modern_gpu_target
                .as_ref()
                .is_some_and(|target| target.has_scanout_history)
        });
        if let Some((start_row, row_count)) = history_rows {
            let started = timing_enabled.then(std::time::Instant::now);
            let target = self.modern_gpu_target.as_ref().expect("target built above");
            copy_modern_gpu_target_rows(
                &self.device,
                &self.queue,
                &target.texture,
                &target.scanout_history_texture,
                start_row,
                row_count,
                "modern_gpu_save_active_scanout",
            );
            history_nanos += started.map_or(0, |started| started.elapsed().as_nanos());
        }

        let compositor = self.modern_gpu.as_ref().expect("compositor built above");
        let target = self.modern_gpu_target.as_ref().expect("target built above");
        let compositor_started = timing_enabled.then(std::time::Instant::now);
        compositor.render(
            &self.device,
            &self.queue,
            frame,
            bg_cells,
            sprite_cells,
            &target.texture,
        );
        let compositor_nanos = compositor_started.map_or(0, |started| started.elapsed().as_nanos());
        if let Some((start_row, row_count)) = history_rows {
            let started = timing_enabled.then(std::time::Instant::now);
            copy_modern_gpu_target_rows(
                &self.device,
                &self.queue,
                &target.scanout_history_texture,
                &target.texture,
                start_row,
                row_count,
                "modern_gpu_restore_active_scanout",
            );
            history_nanos += started.map_or(0, |started| started.elapsed().as_nanos());
        }
        self.modern_gpu_target
            .as_mut()
            .expect("target rendered above")
            .has_scanout_history = true;

        let surface_started = (timing_enabled && present_surface).then(std::time::Instant::now);
        let present_result = present_surface
            .then(|| self.present_modern_gpu_target_to_surface())
            .transpose();
        self.modern_compositor_submit_nanos += compositor_nanos;
        self.modern_history_submit_nanos += history_nanos;
        self.modern_surface_present_nanos +=
            surface_started.map_or(0, |started| started.elapsed().as_nanos());
        present_result?;
        Ok(())
    }

    /// Diagnostic GPU present of a VRAM-decoded modern frame. The default
    /// modern-asset path uses source-backed PNG/variant art instead.
    pub fn present_modern_gpu_from_vram(
        &mut self,
        frame: &GpuFrame<'_>,
    ) -> Result<(), RenderError> {
        debug_assert_ne!(frame.mode, 7);
        let (mut modern, bg_cells) = modern_extract::extract_modern_frame_from_vram(frame);
        let (sprite_cells, sprites) = modern_extract::extract_modern_sprites_from_vram(frame);
        modern.index_sprites = sprites;
        self.present_modern_gpu(&modern, &bg_cells, &sprite_cells)
    }

    /// Live GPU present of the PNG-atlas path from the source table boundary.
    /// The caller supplies the game-owned CHR source table; the renderer owns
    /// the Mode-1 scene build and GPU present, which keeps the binary out of
    /// the draw pipeline and gives this crate the replacement point for a
    /// future GPU scene builder.
    pub fn present_modern_gpu_from_sources<S: modern_extract::SourceTableView + ?Sized>(
        &mut self,
        frame: &GpuFrame<'_>,
        src_table: &S,
        atlas: &modern_source_atlas::ModernSourceAtlas,
    ) -> Result<(), RenderError> {
        debug_assert_ne!(frame.mode, 7);
        let (mut modern, bg_cells) =
            modern_extract::extract_modern_frame_from_sources(frame, src_table, atlas);
        let (sprite_cells, sprites) =
            modern_extract::extract_modern_sprites_from_sources(frame, src_table, atlas);
        modern.index_sprites = sprites;
        self.present_modern_gpu(&modern, &bg_cells, &sprite_cells)
    }

    /// Live GPU present of the compact RGBA canonical-art/effect atlas path
    /// (`ZELDA3_RENDERER=assets-variant-gpu`, also the default). This keeps the
    /// variant render and final presentation on the live renderer's GPU device:
    /// no headless readback and no CPU RGBA upload.
    pub fn present_modern_variant_gpu(
        &mut self,
        frame: &modern_frame::ModernFrame,
        bg_cells: &[modern_index_atlas::ModernIndexTile],
        sprite_cells: &[modern_index_atlas::ModernIndexTile],
        atlas: &modern_variant_atlas::ModernVariantAtlas,
        bg_palette_name: &str,
        sprite_palette_name: &str,
    ) -> Result<modern_gpu::ModernGpuVariantLiveRender, RenderError> {
        let format = wgpu::TextureFormat::Rgba8Unorm;
        if self.modern_variant_gpu.is_none() {
            self.modern_variant_gpu = Some(ModernGpuVariantRenderer::new(
                &self.device,
                &self.queue,
                atlas,
                format,
            ));
        }
        self.ensure_modern_gpu_target(format);

        let variant = self
            .modern_variant_gpu
            .as_ref()
            .expect("variant renderer built above");
        let target = self.modern_gpu_target.as_ref().expect("target built above");
        let render = variant.render(
            &self.device,
            &self.queue,
            frame,
            bg_cells,
            sprite_cells,
            bg_palette_name,
            sprite_palette_name,
            &target.texture,
        );
        if !render.rendered {
            return Ok(render);
        }

        self.modern_gpu_target
            .as_mut()
            .expect("target rendered above")
            .has_scanout_history = true;
        self.present_modern_gpu_target_to_surface()?;
        Ok(render)
    }

    fn ensure_modern_gpu_target(&mut self, format: wgpu::TextureFormat) {
        if self.modern_gpu_target.is_some() {
            return;
        }
        self.modern_gpu_target = Some(create_modern_gpu_target(
            &self.device,
            &self.bind_group_layout,
            &self.presentation_buf,
            self.presentation_params.presentation,
            format,
        ));
    }

    fn present_modern_gpu_target_to_surface(&mut self) -> Result<(), RenderError> {
        self.maybe_log_viewport();
        if self.presentation_notice.frames_remaining() > 0 {
            self.write_cpu_presentation_params();
        }
        let surface_texture = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t) => t,
            wgpu::CurrentSurfaceTexture::Suboptimal(t) => t,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                return Err(RenderError::SurfaceReconfigureNeeded);
            }
            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Validation => {
                return Err(RenderError::Fatal(
                    "wgpu validation error in get_current_texture".to_string(),
                ));
            }
        };

        let view = surface_texture
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("modern_gpu_target_blit"),
            });

        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("modern_gpu_target_blit"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            let target = self.modern_gpu_target.as_ref().expect("target built above");
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &target.bind_group, &[]);
            pass.set_viewport(
                self.viewport.x,
                self.viewport.y,
                self.viewport.w,
                self.viewport.h,
                0.0,
                1.0,
            );
            pass.draw(0..3, 0..1);
        }

        self.queue.submit([encoder.finish()]);
        surface_texture.present();
        self.tick_presentation_notice();
        Ok(())
    }

    fn modern_live_timings_enabled() -> bool {
        static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *ENABLED.get_or_init(|| crate::debug_env::var_os!("ZELDA3_RENDER_TIMINGS").is_some())
    }

    fn modern_live_timing_mark(last: &mut Option<std::time::Instant>) -> u128 {
        let Some(previous) = last else {
            return 0;
        };
        let elapsed = previous.elapsed().as_micros();
        *previous = std::time::Instant::now();
        elapsed
    }

    fn extract_asset_resolved_modern_frame_from_sources_cached<
        S: modern_extract::SourceTableView + ?Sized,
    >(
        &mut self,
        frame: &GpuFrame<'_>,
        src_table: &S,
        source_atlas: &modern_source_atlas::ModernSourceAtlas,
    ) -> modern_extract::AssetResolvedModernFrame {
        let Some(fingerprint) = modern_source_extraction_fingerprint(frame, src_table) else {
            self.modern_source_extraction_cache = None;
            return modern_extract::extract_asset_resolved_modern_frame_from_sources(
                frame,
                src_table,
                source_atlas,
            );
        };
        if let Some(cache) = &self.modern_source_extraction_cache {
            if cache.fingerprint == fingerprint {
                return cache.assets.clone();
            }
        }
        let assets = modern_extract::extract_asset_resolved_modern_frame_from_sources(
            frame,
            src_table,
            source_atlas,
        );
        self.modern_source_extraction_cache = Some(ModernSourceExtractionCache {
            fingerprint,
            assets: assets.clone(),
        });
        assets
    }

    /// Live GPU present of the compact RGBA canonical-art/effect atlas path
    /// from the source table boundary. This is the default renderer path's
    /// highest-level Mode-1 entry point: zelda3-bin provides current PPU state
    /// plus the CHR source table, and this crate owns extraction, variant
    /// planning, GPU rendering, and final presentation.
    pub fn present_modern_variant_gpu_from_sources<S: modern_extract::SourceTableView + ?Sized>(
        &mut self,
        frame: &GpuFrame<'_>,
        src_table: &S,
        source_atlas: &modern_source_atlas::ModernSourceAtlas,
        variant_atlas: &modern_variant_atlas::ModernVariantAtlas,
        _bg_palette_name: &str,
        _sprite_palette_name: &str,
    ) -> Result<modern_gpu::ModernGpuVariantLiveRender, RenderError> {
        debug_assert_ne!(frame.mode, 7);
        let timings_enabled = Self::modern_live_timings_enabled();
        let mut timing_last = timings_enabled.then(std::time::Instant::now);
        let mut modern_assets = self.extract_asset_resolved_modern_frame_from_sources_cached(
            frame,
            src_table,
            source_atlas,
        );
        if let Some(glyph_atlas) = &variant_atlas.dialogue_vwf_glyph_atlas {
            let visible_runs = modern_assets.frame.vwf_glyph_runs_for_draw().to_vec();
            modern_extract::append_source_vwf_glyph_cells(
                &mut modern_assets.frame,
                &mut modern_assets.bg_cells,
                glyph_atlas,
                &visible_runs,
            );
        }
        let extract_us = Self::modern_live_timing_mark(&mut timing_last);
        if modern_assets.has_unresolved_sources() {
            if timings_enabled {
                eprintln!(
                    "modern_live_timing rendered=false extract_us={extract_us} reason=unresolved_sources"
                );
            }
            return Ok(modern_gpu::ModernGpuVariantLiveRender {
                stats: modern_assets.unresolved_stats,
                rendered: false,
            });
        }
        let format = wgpu::TextureFormat::Rgba8Unorm;
        if self.modern_gpu.is_none() {
            self.modern_gpu = Some(ModernGpuCompositor::new(&self.device, &self.queue, format));
        }
        self.ensure_modern_gpu_target(format);
        let target = self.modern_gpu_target.as_ref().expect("target built above");
        let rendered = self
            .modern_gpu
            .as_ref()
            .expect("modern compositor built above")
            .render(
                &self.device,
                &self.queue,
                &modern_assets.frame,
                &modern_assets.bg_cells,
                &modern_assets.sprite_cells,
                &target.texture,
            );
        let render_us = Self::modern_live_timing_mark(&mut timing_last);
        // The live source-table route above renders the source-index frame
        // through ModernGpuCompositor. Variant-atlas planning is a separate
        // renderer and its missing/dynamic counters do not describe these
        // pixels. Reporting those counters here used to reject fully rendered
        // title/file-entry frames as fallback content.
        let mut stats = modern_software::VariantAtlasRenderStats::default();
        let stats_us = Self::modern_live_timing_mark(&mut timing_last);
        if rendered {
            stats.gpu_prefinal_base_frames += 1;
            stats.gpu_screen_builder_frames += 1;
            self.modern_gpu_target
                .as_mut()
                .expect("target rendered above")
                .has_scanout_history = true;
            self.present_modern_gpu_target_to_surface()?;
        }
        let present_us = Self::modern_live_timing_mark(&mut timing_last);
        if timings_enabled {
            eprintln!(
                "modern_live_timing rendered={rendered} bg_cells={} sprite_cells={} bg_tiles={} sprites={} extract_us={extract_us} render_us={render_us} stats_us={stats_us} present_us={present_us}",
                modern_assets.bg_cells.len(),
                modern_assets.sprite_cells.len(),
                modern_assets
                    .frame
                    .bg_layers
                    .iter()
                    .map(|layer| layer.index_tiles.len())
                    .sum::<usize>(),
                modern_assets.frame.index_sprites.len(),
            );
        }
        Ok(modern_gpu::ModernGpuVariantLiveRender { stats, rendered })
    }

    /// Present a source-backed Mode-7 frame through the live GPU PPU path, then
    /// GPU-copy the native 256x224 result into the standard presentation texture.
    pub fn present_modern_mode7_source_gpu(
        &mut self,
        frame: &GpuFrame<'_>,
        mode7_source_chars: &[u8],
    ) -> Result<(), RenderError> {
        self.render_modern_mode7_source_gpu(frame, mode7_source_chars, true)
    }

    fn render_modern_mode7_source_gpu(
        &mut self,
        frame: &GpuFrame<'_>,
        mode7_source_chars: &[u8],
        present_surface: bool,
    ) -> Result<(), RenderError> {
        self.present_modern_mode7_gpu_inner(
            frame,
            Some(mode7_source_chars),
            "modern_gpu_mode7_source_live",
            present_surface,
        )
    }

    /// Present a Mode-7 frame through the live GPU PPU path, then GPU-copy the
    /// native 256x224 result into the standard presentation texture. This is
    /// used by GPU atlas modes because Mode 7 is not a Mode-1 source-atlas
    /// tilemap, but it still has a real GPU renderer.
    pub fn present_modern_mode7_gpu(&mut self, frame: &GpuFrame<'_>) -> Result<(), RenderError> {
        self.present_modern_mode7_gpu_inner(frame, None, "modern_gpu_mode7_live", true)
    }

    fn present_modern_mode7_gpu_inner(
        &mut self,
        frame: &GpuFrame<'_>,
        mode7_source_chars: Option<&[u8]>,
        _encoder_label: &'static str,
        present_surface: bool,
    ) -> Result<(), RenderError> {
        debug_assert_eq!(frame.mode, 7);
        // Mode 7 is finalized before presentation, so publish its exact RGBA
        // result into the same sampled target used by the source compositor.
        // Native-window readback must observe this target: reading an older
        // compositor target here made the oracle compare a stale black frame
        // while the window sampled the newly uploaded game texture.
        let rgba = modern_mode7_cpu_rgba(frame, mode7_source_chars);
        let format = wgpu::TextureFormat::Rgba8Unorm;
        self.ensure_modern_gpu_target(format);
        let target = self
            .modern_gpu_target
            .as_ref()
            .expect("Mode 7 target allocated above");
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &target.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(256 * 4),
                rows_per_image: None,
            },
            wgpu::Extent3d {
                width: 256,
                height: 224,
                depth_or_array_layers: 1,
            },
        );
        self.modern_gpu_target
            .as_mut()
            .expect("target rendered above")
            .has_scanout_history = true;
        if present_surface {
            self.present_modern_gpu_target_to_surface()?;
        }
        Ok(())
    }

    pub fn render(&mut self) -> Result<(), RenderError> {
        self.maybe_log_viewport();
        if self.presentation_notice.frames_remaining() > 0 {
            self.write_cpu_presentation_params();
        }
        let surface_texture = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t) => t,
            wgpu::CurrentSurfaceTexture::Suboptimal(t) => t,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                return Err(RenderError::SurfaceReconfigureNeeded);
            }
            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Validation => {
                return Err(RenderError::Fatal(
                    "wgpu validation error in get_current_texture".to_string(),
                ));
            }
        };

        let view = surface_texture
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("blit"),
            });

        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("blit"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.game_texture.bind_group, &[]);
            pass.set_viewport(
                self.viewport.x,
                self.viewport.y,
                self.viewport.w,
                self.viewport.h,
                0.0,
                1.0,
            );
            pass.draw(0..3, 0..1);
        }

        self.queue.submit([encoder.finish()]);
        surface_texture.present();
        self.tick_presentation_notice();
        Ok(())
    }
}

/// Render a Mode-7 `GpuFrame` with the modern CPU compositor. When
/// `mode7_source_chars` is provided (the source-art route), the chars replace
/// the CHR bytes (high byte of each of the first 0x4000 VRAM words) exactly as
/// the retired GPU source-chars texture did; the tilemap low bytes stay live.
pub fn modern_mode7_cpu_rgba(frame: &GpuFrame<'_>, mode7_source_chars: Option<&[u8]>) -> Vec<u8> {
    match mode7_source_chars {
        None => crate::modern_software::render_modern_mode7_frame(frame),
        Some(chars) => {
            if crate::debug_env::var_os!("ZELDA3_DEBUG_MODE7_SOURCE_AUDIT").is_some() {
                let mismatches = frame
                    .vram
                    .iter()
                    .take(0x4000)
                    .zip(chars.iter())
                    .filter(|(word, source)| ((**word >> 8) as u8) != **source)
                    .count();
                if mismatches != 0 {
                    use std::io::Write;
                    if let Ok(mut trace) = std::fs::OpenOptions::new()
                        .append(true)
                        .create(true)
                        .open("/tmp/zelda3-mode7-source-audit.trace")
                    {
                        let first = frame
                            .vram
                            .iter()
                            .take(0x4000)
                            .zip(chars.iter())
                            .position(|(word, source)| ((word >> 8) as u8) != *source)
                            .unwrap_or(0);
                        let _ = writeln!(
                            trace,
                            "mismatches={mismatches} first={first:04x} live={:02x} source={:02x}",
                            (frame.vram[first] >> 8) as u8,
                            chars[first],
                        );
                    }
                }
            }
            let mut vram = frame.vram.to_vec();
            for (word, &ch) in vram.iter_mut().take(0x4000).zip(chars.iter()) {
                *word = (*word & 0x00ff) | (u16::from(ch) << 8);
            }
            let mut patched: GpuFrame<'_> = frame.clone();
            patched.vram = &vram;
            crate::modern_software::render_modern_mode7_frame(&patched)
        }
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
#[path = "renderer_tests.rs"]
mod tests;
