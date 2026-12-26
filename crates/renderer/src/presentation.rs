//! Presentation uniforms, viewport math, wgpu instance/target setup, and blit pipelines.

use super::*;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PresentationContext {
    pub in_dungeon: bool,
}

impl PresentationContext {
    pub(crate) fn scene_flags(&self) -> u32 {
        self.in_dungeon as u32
    }
}

pub(crate) const MAX_PRESENTATION_LIGHTS: usize = 8;
pub(crate) const PRESENTATION_LIGHT_MASK_GRID_W: usize = 16;
pub(crate) const PRESENTATION_LIGHT_MASK_GRID_H: usize = 14;
pub(crate) const PRESENTATION_LIGHT_MASK_CELLS: usize =
    PRESENTATION_LIGHT_MASK_GRID_W * PRESENTATION_LIGHT_MASK_GRID_H;
pub(crate) const PRESENTATION_LIGHT_MASK_VECS: usize = PRESENTATION_LIGHT_MASK_CELLS / 4;
pub(crate) const PRESENTATION_OCCLUDER_WORDS: usize = 8;
pub(crate) const PRESENTATION_UNIFORM_BYTES: usize = 32
    + MAX_PRESENTATION_LIGHTS * 16
    + PRESENTATION_OCCLUDER_WORDS * 4
    + PRESENTATION_LIGHT_MASK_VECS * 16;
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct PresentationLight {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) radius: f32,
    pub(crate) intensity: f32,
}

pub(crate) fn build_low_res_light_mask(lights: &[PresentationLight]) -> [f32; PRESENTATION_LIGHT_MASK_CELLS] {
    let mut mask = [0.0f32; PRESENTATION_LIGHT_MASK_CELLS];
    for cell_y in 0..PRESENTATION_LIGHT_MASK_GRID_H {
        for cell_x in 0..PRESENTATION_LIGHT_MASK_GRID_W {
            let uv = (
                (cell_x as f32 + 0.5) / PRESENTATION_LIGHT_MASK_GRID_W as f32,
                (cell_y as f32 + 0.5) / PRESENTATION_LIGHT_MASK_GRID_H as f32,
            );
            let mut lift = 0.0f32;
            for light in lights.iter().take(MAX_PRESENTATION_LIGHTS) {
                if light.radius <= 0.0 || light.intensity <= 0.0 {
                    continue;
                }
                let dx = uv.0 - light.x;
                let dy = uv.1 - light.y;
                let distance = (dx * dx + dy * dy).sqrt();
                let t = (1.0 - distance / light.radius).clamp(0.0, 1.0);
                let falloff = t * t * (3.0 - 2.0 * t);
                lift += falloff * light.intensity;
            }
            mask[cell_y * PRESENTATION_LIGHT_MASK_GRID_W + cell_x] = lift.min(1.0);
        }
    }
    mask
}

pub(crate) fn build_presentation_uniform_bytes(
    params: PresentationParams,
    context: PresentationContext,
    lights: &[PresentationLight],
    occluders: &[u32; PRESENTATION_OCCLUDER_WORDS],
) -> Vec<u8> {
    build_presentation_uniform_bytes_with_notice(
        params,
        context,
        lights,
        occluders,
        PresentationNotice::default(),
    )
}

pub(crate) fn build_presentation_uniform_bytes_with_notice(
    params: PresentationParams,
    context: PresentationContext,
    lights: &[PresentationLight],
    occluders: &[u32; PRESENTATION_OCCLUDER_WORDS],
    notice: PresentationNotice,
) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(PRESENTATION_UNIFORM_BYTES);
    let light_count = lights.len().min(MAX_PRESENTATION_LIGHTS) as u32;
    for word in [
        params.presentation as u32,
        params.lighting as u32,
        params.shadows as u32,
        light_count,
        context.scene_flags(),
        notice.code(),
        notice.frames_remaining(),
        0,
    ] {
        bytes.extend_from_slice(&word.to_ne_bytes());
    }
    for light in lights.iter().take(MAX_PRESENTATION_LIGHTS) {
        bytes.extend_from_slice(&light.x.to_ne_bytes());
        bytes.extend_from_slice(&light.y.to_ne_bytes());
        bytes.extend_from_slice(&light.radius.to_ne_bytes());
        bytes.extend_from_slice(&light.intensity.to_ne_bytes());
    }
    for _ in lights.len().min(MAX_PRESENTATION_LIGHTS)..MAX_PRESENTATION_LIGHTS {
        bytes.extend_from_slice(&[0u8; 16]);
    }
    for word in occluders {
        bytes.extend_from_slice(&word.to_ne_bytes());
    }
    for lift in build_low_res_light_mask(lights) {
        bytes.extend_from_slice(&lift.to_ne_bytes());
    }
    debug_assert_eq!(bytes.len(), PRESENTATION_UNIFORM_BYTES);
    bytes
}

/// Compute the centered game rect that fits in `surface`.
pub(crate) fn compute_viewport(
    surface_w: u32,
    surface_h: u32,
    game_w: u32,
    game_h: u32,
    mode: ViewportScaleMode,
) -> Viewport {
    match mode {
        ViewportScaleMode::Integer => {
            compute_integer_viewport(surface_w, surface_h, game_w, game_h)
        }
        ViewportScaleMode::Fit => compute_fit_viewport(surface_w, surface_h, game_w, game_h),
        ViewportScaleMode::Stretch => Viewport {
            x: 0.0,
            y: 0.0,
            w: surface_w as f32,
            h: surface_h as f32,
        },
    }
}

/// Compute the largest integer-scaled, centered game rect that fits in `surface`.
pub(crate) fn compute_integer_viewport(surface_w: u32, surface_h: u32, game_w: u32, game_h: u32) -> Viewport {
    let scale = (surface_w / game_w).min(surface_h / game_h).max(1);
    let scaled_w = game_w * scale;
    let scaled_h = game_h * scale;
    // saturating_sub: if scale=1 and the window is smaller than the game,
    // offset is 0 (no centering room) and the viewport is clamped to the surface.
    let x = surface_w.saturating_sub(scaled_w) / 2;
    let y = surface_h.saturating_sub(scaled_h) / 2;
    let w = scaled_w.min(surface_w);
    let h = scaled_h.min(surface_h);
    Viewport {
        x: x as f32,
        y: y as f32,
        w: w as f32,
        h: h as f32,
    }
}

/// Compute the largest aspect-preserving centered game rect that fits in `surface`.
pub(crate) fn compute_fit_viewport(surface_w: u32, surface_h: u32, game_w: u32, game_h: u32) -> Viewport {
    if surface_w == 0 || surface_h == 0 || game_w == 0 || game_h == 0 {
        return Viewport {
            x: 0.0,
            y: 0.0,
            w: surface_w as f32,
            h: surface_h as f32,
        };
    }

    let scale = (surface_w as f32 / game_w as f32).min(surface_h as f32 / game_h as f32);
    let w = game_w as f32 * scale;
    let h = game_h as f32 * scale;
    Viewport {
        x: (surface_w as f32 - w) * 0.5,
        y: (surface_h as f32 - h) * 0.5,
        w,
        h,
    }
}

// ── RenderError ───────────────────────────────────────────────────────────────

/// Errors returned by [`FrameRenderer::render`].
#[derive(Debug)]
pub enum RenderError {
    /// Surface was lost or became outdated; caller should call [`FrameRenderer::resize`].
    SurfaceReconfigureNeeded,
    /// Surface was temporarily unavailable; caller can skip this frame.
    SurfaceSkipped,
    /// Unrecoverable render error.
    Fatal(String),
}

// ── Shared GPU helpers ────────────────────────────────────────────────────────

pub(crate) fn create_wgpu_instance() -> wgpu::Instance {
    wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::all(),
        flags: wgpu::InstanceFlags::default(),
        memory_budget_thresholds: Default::default(),
        backend_options: Default::default(),
        display: None,
    })
}

pub(crate) async fn create_device_queue(
    instance: &wgpu::Instance,
    compatible_surface: Option<&wgpu::Surface<'_>>,
) -> (wgpu::Adapter, wgpu::Device, wgpu::Queue) {
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::default(),
            compatible_surface,
            force_fallback_adapter: false,
        })
        .await
        .expect("no suitable GPU adapter");
    let (device, queue) = adapter
        .request_device(&wgpu::DeviceDescriptor {
            label: None,
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits()),
            experimental_features: Default::default(),
            memory_hints: Default::default(),
            trace: Default::default(),
        })
        .await
        .expect("failed to create wgpu device");
    // Make GPU resource-load / validation / out-of-memory failures LOUD on the
    // offscreen devices (compare, validation, capture). wgpu's default
    // uncaptured-error behavior only logs and then hands back an "error resource"
    // that renders defined-but-garbage output; under GPU memory pressure (e.g. a
    // concurrent GPU process exhausting the shared pool) that silently corrupts a
    // single compare frame and surfaces as a nondeterministic parity mismatch with
    // no panic. Panicking converts any such failure into a hard, attributable
    // abort. The live windowed device (the only caller passing a surface) keeps
    // the default glitch-don't-crash behavior.
    if compatible_surface.is_none() {
        device.on_uncaptured_error(std::sync::Arc::new(|error: wgpu::Error| {
            panic!("wgpu uncaptured error on offscreen device: {error}");
        }));
    }
    (adapter, device, queue)
}

/// Creates the `Rgba8Unorm` (TEXTURE_BINDING | COPY_DST) game-frame input
/// texture at `(width, height)`. Shared by the initial construction
/// ([`create_game_texture_resources`]) and HD resize
/// ([`GameTexture::ensure_size`]), which recreate it at a new size.
pub(crate) fn create_game_texture(device: &wgpu::Device, width: u32, height: u32) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("game_frame"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    })
}

/// The game-frame texture + its bind group, size-tracked so callers only
/// recreate it when the uploaded frame's dimensions actually change (the
/// classic path always uploads native 256×224; the modern HD path uploads
/// `scale*256 × scale*224` and may change `scale` at runtime).
pub(crate) struct GameTexture {
    pub(crate) texture: wgpu::Texture,
    pub(crate) bind_group: wgpu::BindGroup,
    pub(crate) width: u32,
    pub(crate) height: u32,
}

impl GameTexture {
    /// Recreate the texture + bind group at `(width, height)` if they differ
    /// from the current size (the existing `bind_group_layout` and
    /// `presentation_buf` are reused — only the sized texture and its bind
    /// group change); returns whether it recreated. A same-size call is a
    /// cheap no-op, so this can run unconditionally every present.
    pub(crate) fn ensure_size(
        &mut self,
        device: &wgpu::Device,
        bind_group_layout: &wgpu::BindGroupLayout,
        presentation_buf: &wgpu::Buffer,
        presentation: PresentationMode,
        width: u32,
        height: u32,
    ) -> bool {
        if width == self.width && height == self.height {
            return false;
        }
        let texture = create_game_texture(device, width, height);
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let sampler = create_presentation_sampler(device, presentation, "blit");
        let bind_group = create_blit_bind_group(
            device,
            bind_group_layout,
            &view,
            &sampler,
            presentation_buf,
            "blit",
        );
        self.texture = texture;
        self.bind_group = bind_group;
        self.width = width;
        self.height = height;
        true
    }
}

pub(crate) struct ModernGpuTarget {
    pub(crate) texture: wgpu::Texture,
    pub(crate) scanout_history_texture: wgpu::Texture,
    pub(crate) view: wgpu::TextureView,
    pub(crate) bind_group: wgpu::BindGroup,
    pub(crate) has_scanout_history: bool,
}

pub(crate) struct ModernSourceExtractionCache {
    pub(crate) fingerprint: u64,
    pub(crate) assets: modern_extract::AssetResolvedModernFrame,
}

pub(crate) const MODERN_SOURCE_FINGERPRINT_SLOTS: usize = 4096;

pub(crate) fn modern_source_extraction_fingerprint<S: modern_extract::SourceTableView + ?Sized>(
    frame: &GpuFrame<'_>,
    src_table: &S,
) -> Option<u64> {
    if frame.dialogue_message_id.is_some()
        || frame.dialogue_layout_origin_tile_number.is_some()
        || !frame.bg3_vwf_glyph_runs.is_empty()
        || !frame.source_dialogue_ir.is_empty()
        || !frame.dialogue_ir.is_empty()
        || !frame.dialogue_layout.is_empty()
    {
        return None;
    }

    let mut hasher = DefaultHasher::new();
    frame.vram.hash(&mut hasher);
    // Sprite extraction can intentionally decode a renderer-only OBJ cache
    // generation while BG extraction continues to use the published raw VRAM.
    // Hash the effective OBJ source so latch-only publication cannot reuse
    // sprite cells extracted from the preceding frame.
    frame.obj_vram().hash(&mut hasher);
    // BG pattern extraction has the same split-generation contract: tilemap
    // words come from raw VRAM, while pattern fetches can come from the
    // explicitly published decoded BG cache. Include that effective source
    // in the cache identity so a BG-latch-only boundary cannot reuse cells
    // extracted from a different hardware generation.
    frame.bg_vram.unwrap_or(frame.vram).hash(&mut hasher);
    frame.cgram.hash(&mut hasher);
    frame.oam.hash(&mut hasher);
    frame.mode.hash(&mut hasher);
    frame.mode1_bg3_priority.hash(&mut hasher);
    for bg in frame.bg {
        bg.h_scroll.hash(&mut hasher);
        bg.v_scroll.hash(&mut hasher);
        bg.tilemap_wider.hash(&mut hasher);
        bg.tilemap_higher.hash(&mut hasher);
        bg.tilemap_adr.hash(&mut hasher);
        bg.tile_adr.hash(&mut hasher);
    }
    frame.obj.tile_adr1.hash(&mut hasher);
    frame.obj.tile_adr2.hash(&mut hasher);
    frame.obj.obj_size.hash(&mut hasher);
    frame.mosaic_enabled.hash(&mut hasher);
    frame.mosaic_size.hash(&mut hasher);
    frame.extra_left_right.hash(&mut hasher);
    frame.mode7.matrix.hash(&mut hasher);
    frame.mode7.large_field.hash(&mut hasher);
    frame.mode7.char_fill.hash(&mut hasher);
    frame.mode7.x_flip.hash(&mut hasher);
    frame.mode7.y_flip.hash(&mut hasher);
    frame.mode7.ext_bg_always_zero.hash(&mut hasher);
    frame.screen_enabled.hash(&mut hasher);
    frame.screen_windowed.hash(&mut hasher);
    frame.brightness.hash(&mut hasher);
    frame.scanout_top_crop.hash(&mut hasher);
    frame.forced_blank.hash(&mut hasher);
    frame.math_enabled.hash(&mut hasher);
    frame.subtract_color.hash(&mut hasher);
    frame.half_color.hash(&mut hasher);
    frame.fixed_color_r.hash(&mut hasher);
    frame.fixed_color_g.hash(&mut hasher);
    frame.fixed_color_b.hash(&mut hasher);
    frame.add_subscreen.hash(&mut hasher);
    frame.clip_mode.hash(&mut hasher);
    frame.prevent_math_mode.hash(&mut hasher);
    frame.windowsel_cm.hash(&mut hasher);
    frame.windowsel.hash(&mut hasher);
    for scanline in frame.scanlines.iter() {
        scanline.window1_left.hash(&mut hasher);
        scanline.window1_right.hash(&mut hasher);
        scanline.window2_left.hash(&mut hasher);
        scanline.window2_right.hash(&mut hasher);
        scanline.screen_enabled_main.hash(&mut hasher);
        scanline.bg_h_scroll.hash(&mut hasher);
        scanline.bg_v_scroll.hash(&mut hasher);
        scanline.mode7_matrix.hash(&mut hasher);
    }
    for tile in frame.bg3_source_tiles {
        tile.chr_base.hash(&mut hasher);
        tile.tile_number.hash(&mut hasher);
        tile.source_key.hash(&mut hasher);
    }
    if let Some(snapshot) = frame.cgram_provenance {
        snapshot.words.hash(&mut hasher);
        snapshot.known.hash(&mut hasher);
    } else {
        0u8.hash(&mut hasher);
    }
    for slot in 0..MODERN_SOURCE_FINGERPRINT_SLOTS {
        src_table.get(slot).hash(&mut hasher);
    }
    Some(hasher.finish())
}

pub(crate) fn create_modern_gpu_target(
    device: &wgpu::Device,
    bind_group_layout: &wgpu::BindGroupLayout,
    presentation_buf: &wgpu::Buffer,
    presentation: PresentationMode,
    format: wgpu::TextureFormat,
) -> ModernGpuTarget {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("modern_gpu_live_target"),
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
            | wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_SRC
            | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let scanout_history_texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("modern_gpu_scanout_history"),
        size: wgpu::Extent3d {
            width: 256,
            height: 224,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let sampler = create_presentation_sampler(device, presentation, "modern_gpu_blit");
    let bind_group = create_blit_bind_group(
        device,
        bind_group_layout,
        &view,
        &sampler,
        presentation_buf,
        "modern_gpu_blit",
    );
    ModernGpuTarget {
        texture,
        scanout_history_texture,
        view,
        bind_group,
        has_scanout_history: false,
    }
}

/// Rows that scanned out before an active-display forced-blank transition.
///
/// The NMI may replace VRAM/source state after these rows are already visible,
/// so they must retain the preceding physical surface instead of being
/// reconstructed from the post-NMI asset state.
pub(crate) fn active_display_history_rows(frame: &modern_frame::ModernFrame) -> Option<(u32, u32)> {
    if !frame.retain_active_display_history {
        return None;
    }
    // Pinned Snes9x leaves its host screen buffer untouched when the whole
    // completed scanout is force-blank. Preserve the entire preceding host
    // surface in that case; partial active-display transitions retain only
    // the interval which scanned out before the blanking edge.
    if frame.forced_blank || frame.forced_blank_scanlines >= 224 {
        return Some((0, 224));
    }
    let start = u32::from(frame.forced_blank_scanlines).min(224);
    let end = u32::from(frame.forced_blank_from_scanline?).min(224);
    (start < end).then_some((start, end - start))
}

pub(crate) fn copy_modern_gpu_target_rows(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    source: &wgpu::Texture,
    destination: &wgpu::Texture,
    start_row: u32,
    row_count: u32,
    label: &'static str,
) {
    let mut encoder =
        device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some(label) });
    encoder.copy_texture_to_texture(
        wgpu::TexelCopyTextureInfo {
            texture: source,
            mip_level: 0,
            origin: wgpu::Origin3d {
                x: 0,
                y: start_row,
                z: 0,
            },
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyTextureInfo {
            texture: destination,
            mip_level: 0,
            origin: wgpu::Origin3d {
                x: 0,
                y: start_row,
                z: 0,
            },
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::Extent3d {
            width: 256,
            height: row_count,
            depth_or_array_layers: 1,
        },
    );
    queue.submit([encoder.finish()]);
}

/// Creates the game-frame input texture, its bind group layout, and bind group.
///
/// The texture is `Rgba8Unorm` (TEXTURE_BINDING | COPY_DST). Callers upload
/// pixels via [`upload_ppu_pixels`]; the bind group wires it to the blit shader.
pub(crate) fn create_game_texture_resources(
    device: &wgpu::Device,
    game_width: u32,
    game_height: u32,
    params: PresentationParams,
) -> (
    wgpu::Texture,
    wgpu::BindGroupLayout,
    wgpu::BindGroup,
    wgpu::Buffer,
) {
    let game_texture = create_game_texture(device, game_width, game_height);

    let game_texture_view = game_texture.create_view(&wgpu::TextureViewDescriptor::default());

    let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("blit"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    multisampled: false,
                    view_dimension: wgpu::TextureViewDimension::D2,
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: wgpu::BufferSize::new(PRESENTATION_UNIFORM_BYTES as u64),
                },
                count: None,
            },
        ],
    });

    let sampler = create_presentation_sampler(device, params.presentation, "nearest");
    let params_buf = create_presentation_buffer(device, params, "blit_presentation_params");
    let bind_group = create_blit_bind_group(
        device,
        &bind_group_layout,
        &game_texture_view,
        &sampler,
        &params_buf,
        "blit",
    );

    (game_texture, bind_group_layout, bind_group, params_buf)
}

pub(crate) fn create_presentation_sampler(
    device: &wgpu::Device,
    mode: PresentationMode,
    label: &str,
) -> wgpu::Sampler {
    let filter = match mode {
        PresentationMode::Sharp => wgpu::FilterMode::Linear,
        PresentationMode::Off | PresentationMode::Crt => wgpu::FilterMode::Nearest,
    };
    device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some(label),
        address_mode_u: wgpu::AddressMode::ClampToEdge,
        address_mode_v: wgpu::AddressMode::ClampToEdge,
        address_mode_w: wgpu::AddressMode::ClampToEdge,
        mag_filter: filter,
        min_filter: filter,
        mipmap_filter: wgpu::MipmapFilterMode::Nearest,
        ..Default::default()
    })
}

pub(crate) fn create_presentation_buffer(
    device: &wgpu::Device,
    params: PresentationParams,
    label: &str,
) -> wgpu::Buffer {
    let bytes = build_presentation_uniform_bytes(
        params,
        PresentationContext::default(),
        &[],
        &[0; PRESENTATION_OCCLUDER_WORDS],
    );
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some(label),
        contents: &bytes,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    })
}

pub(crate) fn create_blit_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    texture_view: &wgpu::TextureView,
    sampler: &wgpu::Sampler,
    params_buf: &wgpu::Buffer,
    label: &str,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some(label),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(texture_view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: params_buf.as_entire_binding(),
            },
        ],
    })
}

pub(crate) fn create_blit_pipeline(
    device: &wgpu::Device,
    bind_group_layout: &wgpu::BindGroupLayout,
    output_format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("blit"),
        source: wgpu::ShaderSource::Wgsl(include_str!("blit.wgsl").into()),
    });
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("blit"),
        bind_group_layouts: &[Some(bind_group_layout)],
        immediate_size: 0,
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("blit"),
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            buffers: &[],
            compilation_options: Default::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_main"),
            targets: &[Some(wgpu::ColorTargetState {
                format: output_format,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: Default::default(),
        }),
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    })
}

/// Swap PPU pixels (0xFF_RR_GG_BB) to RGBA order and upload to the game texture.
///
/// Uses `staging` as a pre-allocated scratch buffer to avoid per-frame allocation.
pub(crate) fn upload_ppu_pixels(
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
    pixels: &[u32],
    staging: &mut [u8],
    width: u32,
    height: u32,
) {
    debug_assert_eq!(pixels.len(), (width * height) as usize);
    for (dst, &src) in staging.chunks_exact_mut(4).zip(pixels.iter()) {
        // PPU: 0xFF_RR_GG_BB  →  to_le_bytes() = [BB, GG, RR, FF]
        let [b, g, r, a] = src.to_le_bytes();
        dst[0] = r;
        dst[1] = g;
        dst[2] = b;
        dst[3] = a;
    }
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        staging,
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

