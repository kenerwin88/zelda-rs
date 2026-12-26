use super::*;

pub(super) struct ModernGpuVariantEffectRenderer {
    pub(super) pipeline: wgpu::RenderPipeline,
    pub(super) bind_group_layout: wgpu::BindGroupLayout,
    #[allow(dead_code)]
    pub(super) effect_lut_texture: wgpu::Texture,
    pub(super) effect_lut_view: wgpu::TextureView,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum EffectSurface {
    Bg,
    Sprite,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct EffectMaterialPacket {
    pub(super) surface: EffectSurface,
    pub(super) material: EffectMaterial,
    pub(super) effect_row: u32,
    pub(super) instance: EffectInstancePacket,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct EffectInstancePacket {
    pub(super) cell_id: u32,
    pub(super) screen_x: i16,
    pub(super) screen_y: i16,
    pub(super) row_mask: u8,
    pub(super) hflip: bool,
    pub(super) vflip: bool,
    pub(super) source_hflip: bool,
    pub(super) source_vflip: bool,
    pub(super) effect_row: u32,
}

#[derive(Clone, Debug)]
pub(crate) struct Mode1EffectRankDispatch<'a> {
    pub(crate) bg: Vec<crate::modern_variant_draw::VariantBgDrawPacket<'a>>,
    pub(crate) sprites: Vec<crate::modern_variant_draw::VariantSpriteDrawPacket<'a>>,
}

pub(crate) type Mode1EffectRankRenderPlan<'rank, 'frame> =
    GpuRenderPlan<ModernGpuWorkCommand<'rank, 'frame>>;

impl<'a> Mode1EffectRankDispatch<'a> {
    pub(super) fn empty() -> Self {
        Self {
            bg: Vec::new(),
            sprites: Vec::new(),
        }
    }

    pub(super) fn bg_material_groups(&self, frame: &ModernFrame) -> Vec<BgEffectMaterialGroup<'_, 'a>> {
        bg_effect_material_groups(frame, &self.bg)
    }

    pub(super) fn sprite_material_groups(
        &self,
        frame: &ModernFrame,
        atlas: &crate::modern_variant_atlas::ModernVariantAtlas,
    ) -> Vec<SpriteEffectMaterialGroup<'_, 'a>> {
        sprite_effect_material_groups(frame, atlas, &self.sprites)
    }

    pub(crate) fn render_plan(
        &self,
        frame: &ModernFrame,
        atlas: &crate::modern_variant_atlas::ModernVariantAtlas,
        rendered_any: bool,
    ) -> Mode1EffectRankRenderPlan<'_, 'a> {
        let bg_groups = self.bg_material_groups(frame);
        let sprite_groups = self.sprite_material_groups(frame, atlas);
        let clear_before_sprites =
            !rendered_any && bg_groups.is_empty() && !sprite_groups.is_empty();
        let mut work_items = Vec::new();
        if clear_before_sprites {
            work_items.push(ModernGpuWorkItem::ClearBackdrop);
        }
        work_items.extend(bg_groups.into_iter().map(ModernGpuWorkItem::BgEffect));
        if !sprite_groups.is_empty() {
            work_items.push(ModernGpuWorkItem::SpriteEffects(sprite_groups));
        }
        let mut rendered_any = rendered_any;
        let commands = work_items
            .into_iter()
            .map(|work_item| {
                let target_load = if rendered_any {
                    ModernGpuCommandLoad::Load
                } else {
                    ModernGpuCommandLoad::ClearFrame
                };
                rendered_any = true;
                ModernGpuWorkCommand {
                    target_load,
                    work_item,
                }
            })
            .collect();
        GpuRenderPlan::new(commands)
    }
}

pub(crate) fn mode1_effect_rank_dispatches<'a>(
    plan: &crate::modern_variant_draw::VariantDrawPlan<'a>,
    bg3_priority: bool,
) -> Vec<Mode1EffectRankDispatch<'a>> {
    let mut ranks = (0..=9)
        .map(|_| Mode1EffectRankDispatch::empty())
        .collect::<Vec<_>>();
    for packet in plan.material_packets() {
        let Some(rank) = packet.mode1_rank(bg3_priority) else {
            continue;
        };
        match packet {
            crate::modern_variant_draw::VariantDrawPacket::Bg { packet, .. } => {
                ranks[usize::from(rank)].bg.push(packet.clone());
            }
            crate::modern_variant_draw::VariantDrawPacket::Sprite { packet, .. } => {
                ranks[usize::from(rank)].sprites.push(packet.clone());
            }
        }
    }
    ranks
}

#[derive(Default)]
pub(super) struct OverlayBgEffectDispatch<'a> {
    pub(super) static_bg: Vec<crate::modern_variant_draw::VariantBgDrawPacket<'a>>,
    pub(super) live_cgram_bg: Vec<crate::modern_variant_draw::VariantBgDrawPacket<'a>>,
}

impl<'a> OverlayBgEffectDispatch<'a> {
    pub(super) fn material_groups(&self) -> impl Iterator<Item = BgEffectMaterialGroup<'_, 'a>> {
        [
            EffectMaterialGroup {
                material: EffectMaterial::StaticEffect,
                packets: &self.static_bg,
            },
            EffectMaterialGroup {
                material: EffectMaterial::LiveCgram,
                packets: &self.live_cgram_bg,
            },
        ]
        .into_iter()
        .filter(|group| !group.packets.is_empty())
    }

    #[cfg(test)]
    pub(super) fn render_plan(&self) -> GpuRenderPlan<ModernGpuWorkItem<'_, 'a>> {
        GpuRenderPlan::new(
            self.material_groups()
                .map(ModernGpuWorkItem::BgEffect)
                .collect(),
        )
    }

    #[cfg(test)]
    pub(super) fn static_bg_len(&self) -> usize {
        self.material_group_len(EffectMaterial::StaticEffect)
    }

    #[cfg(test)]
    pub(super) fn live_cgram_bg_len(&self) -> usize {
        self.material_group_len(EffectMaterial::LiveCgram)
    }

    #[cfg(test)]
    pub(super) fn static_bg_packets(&self) -> &[crate::modern_variant_draw::VariantBgDrawPacket<'a>] {
        self.material_group_packets(EffectMaterial::StaticEffect)
    }

    #[cfg(test)]
    pub(super) fn material_group_len(&self, material: EffectMaterial) -> usize {
        self.material_groups()
            .find(|group| group.material == material)
            .map_or(0, |group| group.packets.len())
    }

    #[cfg(test)]
    pub(super) fn material_group_packets(
        &self,
        material: EffectMaterial,
    ) -> &[crate::modern_variant_draw::VariantBgDrawPacket<'a>] {
        self.material_groups()
            .find(|group| group.material == material)
            .map_or(&[], |group| group.packets)
    }

    pub(super) fn prefinal_bg_packets(
        &self,
        mut include: impl FnMut(&crate::modern_variant_draw::VariantBgDrawPacket<'a>) -> bool,
    ) -> Vec<MixedVariantPrefinalBgPacket<'a>> {
        let mut packets = Vec::new();
        for group in self.material_groups() {
            let material = PrefinalBgMaterial::from_effect_material(group.material);
            packets.extend(
                group
                    .packets
                    .iter()
                    .filter(|packet| include(packet))
                    .cloned()
                    .map(|packet| MixedVariantPrefinalBgPacket { material, packet }),
            );
        }
        packets
    }
}

impl PrefinalBgMaterial {
    pub(super) fn from_effect_material(material: EffectMaterial) -> Self {
        match material {
            EffectMaterial::StaticEffect => Self::StaticEffect,
            EffectMaterial::LiveCgram => Self::LiveCgram,
        }
    }
}

#[derive(Default)]
pub(super) struct MixedVariantOverlayBgSelection<'a> {
    pub(super) effects: OverlayBgEffectDispatch<'a>,
    pub(super) candidates: u32,
    pub(super) culled_invisible_main: u32,
    pub(super) reject_complex_frame: u32,
    pub(super) reject_complex_brightness: u32,
    pub(super) reject_complex_invalid_layer: u32,
    pub(super) reject_complex_mosaic: u32,
    pub(super) reject_complex_sub_window: u32,
    pub(super) reject_complex_effect_bounds: u32,
    pub(super) reject_complex_scanline_main: u32,
    pub(super) reject_complex_layer_window: u32,
    pub(super) reject_complex_color_math: u32,
    pub(super) reject_complex_color_math_clip: u32,
    pub(super) reject_complex_color_math_subscreen: u32,
    pub(super) reject_complex_color_math_fixed_color: u32,
    pub(super) reject_cgram_mismatch: u32,
    pub(super) reject_overlap: u32,
    pub(super) reject_overlap_bg: u32,
    pub(super) reject_overlap_obj: u32,
    pub(super) reject_overlap_bg_deeper_chain: u32,
    pub(super) reject_overlap_bg_unrepresentable_front: u32,
    pub(super) reject_overlap_bg_mixed_static_live_order: u32,
    pub(super) reject_overlap_bg_unrepresentable_front_no_effect: u32,
    pub(super) reject_overlap_bg_unrepresentable_front_complex: u32,
    pub(super) reject_overlap_bg_unrepresentable_front_cgram_mismatch: u32,
}

pub(super) fn record_live_mixed_overlay_bg_effect_selection_stats(
    stats: &mut crate::modern_software::VariantAtlasRenderStats,
    overlay: &MixedVariantOverlayBgSelection<'_>,
) {
    stats.mixed_overlay_bg_effect_candidates += overlay.candidates;
    stats.mixed_overlay_bg_effect_culled_invisible_main += overlay.culled_invisible_main;
    stats.mixed_overlay_bg_effect_reject_complex_frame += overlay.reject_complex_frame;
    stats.mixed_overlay_bg_effect_reject_complex_brightness += overlay.reject_complex_brightness;
    stats.mixed_overlay_bg_effect_reject_complex_invalid_layer +=
        overlay.reject_complex_invalid_layer;
    stats.mixed_overlay_bg_effect_reject_complex_mosaic += overlay.reject_complex_mosaic;
    stats.mixed_overlay_bg_effect_reject_complex_sub_window += overlay.reject_complex_sub_window;
    stats.mixed_overlay_bg_effect_reject_complex_effect_bounds +=
        overlay.reject_complex_effect_bounds;
    stats.mixed_overlay_bg_effect_reject_complex_scanline_main +=
        overlay.reject_complex_scanline_main;
    stats.mixed_overlay_bg_effect_reject_complex_layer_window +=
        overlay.reject_complex_layer_window;
    stats.mixed_overlay_bg_effect_reject_complex_color_math += overlay.reject_complex_color_math;
    stats.mixed_overlay_bg_effect_reject_complex_color_math_clip +=
        overlay.reject_complex_color_math_clip;
    stats.mixed_overlay_bg_effect_reject_complex_color_math_subscreen +=
        overlay.reject_complex_color_math_subscreen;
    stats.mixed_overlay_bg_effect_reject_complex_color_math_fixed_color +=
        overlay.reject_complex_color_math_fixed_color;
    stats.mixed_overlay_bg_effect_reject_cgram_mismatch += overlay.reject_cgram_mismatch;
    stats.mixed_overlay_bg_effect_reject_overlap += overlay.reject_overlap;
}

pub(super) fn record_headless_live_index_overlay_stats(
    stats: &mut crate::modern_software::VariantAtlasRenderStats,
    frame: &ModernFrame,
    overlay: &MixedVariantOverlayBgSelection<'_>,
    prefinal_packets: &MixedVariantPrefinalPackets<'_>,
) {
    let prefinal_color_math = prefinal_packets
        .bg_packets()
        .filter_map(|packet| bg_packet_prefinal_color_math_reason(frame, packet))
        .collect::<Vec<_>>();
    let accepted_prefinal_color_math = prefinal_color_math.len() as u32;
    let accepted_prefinal_color_math_clip = prefinal_color_math
        .iter()
        .filter(|reason| **reason == MixedOverlayComplexRejectReason::ColorMathClip)
        .count() as u32;
    let accepted_prefinal_color_math_subscreen = prefinal_color_math
        .iter()
        .filter(|reason| **reason == MixedOverlayComplexRejectReason::ColorMathSubscreen)
        .count() as u32;
    let accepted_prefinal_color_math_fixed_color = prefinal_color_math
        .iter()
        .filter(|reason| **reason == MixedOverlayComplexRejectReason::ColorMathFixedColor)
        .count() as u32;
    stats.mixed_overlay_bg_effect_draws += prefinal_packets.bg_len() as u32;
    stats.mixed_overlay_bg_effect_candidates += overlay.candidates;
    stats.mixed_overlay_bg_effect_culled_invisible_main += overlay.culled_invisible_main;
    stats.mixed_overlay_bg_effect_reject_complex_frame += overlay
        .reject_complex_frame
        .saturating_sub(accepted_prefinal_color_math);
    stats.mixed_overlay_bg_effect_reject_complex_brightness += overlay.reject_complex_brightness;
    stats.mixed_overlay_bg_effect_reject_complex_invalid_layer +=
        overlay.reject_complex_invalid_layer;
    stats.mixed_overlay_bg_effect_reject_complex_mosaic += overlay.reject_complex_mosaic;
    stats.mixed_overlay_bg_effect_reject_complex_sub_window += overlay.reject_complex_sub_window;
    stats.mixed_overlay_bg_effect_reject_complex_effect_bounds +=
        overlay.reject_complex_effect_bounds;
    stats.mixed_overlay_bg_effect_reject_complex_scanline_main +=
        overlay.reject_complex_scanline_main;
    stats.mixed_overlay_bg_effect_reject_complex_layer_window +=
        overlay.reject_complex_layer_window;
    stats.mixed_overlay_bg_effect_reject_complex_color_math += overlay
        .reject_complex_color_math
        .saturating_sub(accepted_prefinal_color_math);
    stats.mixed_overlay_bg_effect_reject_complex_color_math_clip += overlay
        .reject_complex_color_math_clip
        .saturating_sub(accepted_prefinal_color_math_clip);
    stats.mixed_overlay_bg_effect_reject_complex_color_math_subscreen += overlay
        .reject_complex_color_math_subscreen
        .saturating_sub(accepted_prefinal_color_math_subscreen);
    stats.mixed_overlay_bg_effect_reject_complex_color_math_fixed_color += overlay
        .reject_complex_color_math_fixed_color
        .saturating_sub(accepted_prefinal_color_math_fixed_color);
    stats.mixed_overlay_bg_effect_reject_complex_color_math_prefinal_cgram_mismatch +=
        overlay.reject_cgram_mismatch;
    stats.mixed_overlay_bg_effect_reject_complex_color_math_prefinal_overlap +=
        overlay.reject_overlap;
    stats.mixed_overlay_bg_effect_reject_complex_color_math_prefinal_overlap_bg +=
        overlay.reject_overlap_bg;
    stats.mixed_overlay_bg_effect_reject_complex_color_math_prefinal_overlap_obj +=
        overlay.reject_overlap_obj;
    stats.mixed_overlay_bg_effect_reject_complex_color_math_prefinal_overlap_bg_deeper_chain +=
        overlay.reject_overlap_bg_deeper_chain;
    stats
        .mixed_overlay_bg_effect_reject_complex_color_math_prefinal_overlap_bg_unrepresentable_front +=
        overlay.reject_overlap_bg_unrepresentable_front;
    stats
        .mixed_overlay_bg_effect_reject_complex_color_math_prefinal_overlap_bg_mixed_static_live_order +=
        overlay.reject_overlap_bg_mixed_static_live_order;
    stats
        .mixed_overlay_bg_effect_reject_complex_color_math_prefinal_overlap_bg_unrepresentable_front_no_effect +=
        overlay.reject_overlap_bg_unrepresentable_front_no_effect;
    stats
        .mixed_overlay_bg_effect_reject_complex_color_math_prefinal_overlap_bg_unrepresentable_front_complex +=
        overlay.reject_overlap_bg_unrepresentable_front_complex;
    stats
        .mixed_overlay_bg_effect_reject_complex_color_math_prefinal_overlap_bg_unrepresentable_front_cgram_mismatch +=
        overlay.reject_overlap_bg_unrepresentable_front_cgram_mismatch;
    stats.mixed_overlay_bg_effect_reject_cgram_mismatch += overlay.reject_cgram_mismatch;
    stats.mixed_overlay_bg_effect_reject_overlap += overlay.reject_overlap;
}

#[derive(Clone, Debug, Default)]
pub(super) struct MixedVariantPrefinalPackets<'a> {
    pub(super) bg: Vec<MixedVariantPrefinalBgPacket<'a>>,
    pub(super) sprites: Vec<crate::modern_variant_draw::VariantSpriteDrawPacket<'a>>,
}

#[derive(Clone, Debug)]
pub(super) struct MixedVariantPrefinalBgPacket<'a> {
    pub(super) material: PrefinalBgMaterial,
    pub(super) packet: crate::modern_variant_draw::VariantBgDrawPacket<'a>,
}

impl<'a> MixedVariantPrefinalPackets<'a> {
    pub(super) fn from_overlay(
        frame: &ModernFrame,
        overlay: &MixedVariantOverlayBgSelection<'a>,
        plan: &crate::modern_variant_draw::VariantDrawPlan<'a>,
    ) -> Self {
        Self {
            bg: overlay
                .effects
                .prefinal_bg_packets(|packet| bg_packet_needs_prefinal_color_math(frame, packet)),
            sprites: plan.sprites.clone(),
        }
    }

    #[cfg(test)]
    pub(super) fn from_all_overlay(
        overlay: &MixedVariantOverlayBgSelection<'a>,
        plan: &crate::modern_variant_draw::VariantDrawPlan<'a>,
    ) -> Self {
        Self {
            bg: overlay.effects.prefinal_bg_packets(|_| true),
            sprites: plan.sprites.clone(),
        }
    }

    pub(super) fn from_material_plan(
        atlas: &crate::modern_variant_atlas::ModernVariantAtlas,
        frame: &ModernFrame,
        plan: &crate::modern_variant_draw::VariantDrawPlan<'a>,
    ) -> Self {
        let mut bg = Vec::new();
        let mut saw_bg_material_packet = false;
        for packet in plan
            .material_packets()
            .filter_map(|packet| packet.as_bg().map(|(_, packet)| packet))
        {
            saw_bg_material_packet = true;
            let material = if let crate::modern_variant_atlas::VariantAtlasDraw::Stable { entry } =
                packet.draw
            {
                if !stable_art_in_base_enabled() {
                    // Legacy: Stable art is drawn by the flat overlay.
                    continue;
                }
                match stable_prefinal_material(atlas, frame, packet, entry) {
                    Some(material) => material,
                    None => continue, // base renders this tile authoritatively
                }
            } else {
                match bg_packet_prefinal_material(frame, packet) {
                    Ok(material) => material,
                    Err(_) => continue,
                }
            };
            bg.push(MixedVariantPrefinalBgPacket {
                material,
                packet: packet.clone(),
            });
        }
        let sprites =
            if !saw_bg_material_packet && frame_needs_material_sprite_prefinal_finalizer(frame) {
                plan.sprites.clone()
            } else {
                Vec::new()
            };
        Self { bg, sprites }
    }

    #[cfg(test)]
    pub(super) fn static_bg_len(&self) -> usize {
        self.bg
            .iter()
            .filter(|packet| packet.material == PrefinalBgMaterial::StaticEffect)
            .count()
    }

    #[cfg(test)]
    pub(super) fn live_cgram_bg_len(&self) -> usize {
        self.bg
            .iter()
            .filter(|packet| packet.material == PrefinalBgMaterial::LiveCgram)
            .count()
    }

    pub(super) fn is_bg_empty(&self) -> bool {
        self.bg.is_empty()
    }

    pub(super) fn is_empty(&self) -> bool {
        self.bg.is_empty() && self.sprites.is_empty()
    }

    pub(super) fn bg_len(&self) -> usize {
        self.bg.len()
    }

    pub(super) fn bg_packets(
        &self,
    ) -> impl Iterator<Item = &crate::modern_variant_draw::VariantBgDrawPacket<'a>> {
        self.bg.iter().map(|packet| &packet.packet)
    }

    pub(super) fn bg_material_packets(&self) -> impl Iterator<Item = &MixedVariantPrefinalBgPacket<'a>> {
        self.bg.iter()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MixedOverlayComplexRejectReason {
    Brightness,
    InvalidLayer,
    Mosaic,
    SubWindow,
    EffectBounds,
    InvisibleMain,
    LayerWindow,
    ColorMathClip,
    ColorMathSubscreen,
    ColorMathFixedColor,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MixedOverlayOverlapRejectReason {
    Bg,
    BgDeeperChain,
    BgUnrepresentableFront,
    BgUnrepresentableFrontNoEffect,
    BgUnrepresentableFrontComplex,
    BgUnrepresentableFrontCgramMismatch,
    BgMixedStaticLiveOrder,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PrefinalBgMaterial {
    StaticEffect,
    LiveCgram,
    /// Baked PNG art (VariantAtlasDraw::Stable) composited through the priority-ranked
    /// prefinal overlay instead of the flat top overlay, so BG layer priority/occlusion,
    /// per-scanline main-screen TM, windows, and index-0 transparency all apply. Gated by
    /// [`stable_art_in_base_enabled`]; packets that would need a transform the prefinal
    /// path cannot represent stay on the flat overlay (see [`bg_stable_packet_reject`]).
    Stable,
}

/// Whether the hi-res VWF dialogue-glyph overlay is composited on top of the base frame.
///
/// The overlay is an *enhancement*: it substitutes hi-res variable-width-font glyph art for the
/// game's bitmap dialogue text, so it deliberately does not match the classic PPU pixel-for-pixel.
/// It is therefore OFF by default — at the default/1x-parity configuration the live-index base
/// renders dialogue text (already pixel-exact vs classic), and `--modern-index-compare` measures
/// true parity. Opt in with `ZELDA3_VWF_HD_GLYPHS=1`.
///
/// This is a dedicated flag rather than a tie to `ZELDA3_HD_SCALE`: `HdScale` is process-global and
/// defaults to 2 even for the 256x224 parity-compare headless renderer (which never consults it),
/// so gating on `HdScale > 1` would wrongly enable the overlay while measuring parity.
pub(super) fn vwf_hd_glyph_overlay_enabled() -> bool {
    matches!(
        std::env::var("ZELDA3_VWF_HD_GLYPHS").ok().as_deref(),
        Some("1") | Some("true")
    )
}

/// Whether Stable (baked PNG) BG art is folded into the priority-ranked prefinal overlay
/// (default) rather than drawn by the flat post-finalize overlay. `ZELDA3_STABLE_ART_IN_BASE=0`
/// restores the legacy flat overlay for A/B comparison.
pub(crate) fn stable_art_in_base_enabled() -> bool {
    use std::sync::OnceLock;
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| {
        !matches!(
            std::env::var("ZELDA3_STABLE_ART_IN_BASE").ok().as_deref(),
            Some("0") | Some("false")
        )
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PrefinalBgMaterialRejectReason {
    NoEffect,
    Complex,
    CgramMismatch,
}

impl<'a> MixedVariantOverlayBgSelection<'a> {
    pub(super) fn record_complex_reject(&mut self, reason: MixedOverlayComplexRejectReason) {
        if reason == MixedOverlayComplexRejectReason::InvisibleMain {
            self.culled_invisible_main += 1;
            return;
        }
        self.reject_complex_frame += 1;
        match reason {
            MixedOverlayComplexRejectReason::Brightness => self.reject_complex_brightness += 1,
            MixedOverlayComplexRejectReason::InvalidLayer => {
                self.reject_complex_invalid_layer += 1;
            }
            MixedOverlayComplexRejectReason::Mosaic => self.reject_complex_mosaic += 1,
            MixedOverlayComplexRejectReason::SubWindow => self.reject_complex_sub_window += 1,
            MixedOverlayComplexRejectReason::EffectBounds => {
                self.reject_complex_effect_bounds += 1;
            }
            MixedOverlayComplexRejectReason::InvisibleMain => unreachable!(),
            MixedOverlayComplexRejectReason::LayerWindow => {
                self.reject_complex_layer_window += 1;
            }
            MixedOverlayComplexRejectReason::ColorMathClip => {
                self.reject_complex_color_math += 1;
                self.reject_complex_color_math_clip += 1;
            }
            MixedOverlayComplexRejectReason::ColorMathSubscreen => {
                self.reject_complex_color_math += 1;
                self.reject_complex_color_math_subscreen += 1;
            }
            MixedOverlayComplexRejectReason::ColorMathFixedColor => {
                self.reject_complex_color_math += 1;
                self.reject_complex_color_math_fixed_color += 1;
            }
        }
    }

    pub(super) fn record_overlap_reject(&mut self, reason: MixedOverlayOverlapRejectReason) {
        self.reject_overlap += 1;
        match reason {
            MixedOverlayOverlapRejectReason::Bg => self.reject_overlap_bg += 1,
            MixedOverlayOverlapRejectReason::BgDeeperChain => {
                self.reject_overlap_bg += 1;
                self.reject_overlap_bg_deeper_chain += 1;
            }
            MixedOverlayOverlapRejectReason::BgUnrepresentableFront => {
                self.reject_overlap_bg += 1;
                self.reject_overlap_bg_unrepresentable_front += 1;
            }
            MixedOverlayOverlapRejectReason::BgUnrepresentableFrontNoEffect => {
                self.reject_overlap_bg += 1;
                self.reject_overlap_bg_unrepresentable_front += 1;
                self.reject_overlap_bg_unrepresentable_front_no_effect += 1;
            }
            MixedOverlayOverlapRejectReason::BgUnrepresentableFrontComplex => {
                self.reject_overlap_bg += 1;
                self.reject_overlap_bg_unrepresentable_front += 1;
                self.reject_overlap_bg_unrepresentable_front_complex += 1;
            }
            MixedOverlayOverlapRejectReason::BgUnrepresentableFrontCgramMismatch => {
                self.reject_overlap_bg += 1;
                self.reject_overlap_bg_unrepresentable_front += 1;
                self.reject_overlap_bg_unrepresentable_front_cgram_mismatch += 1;
            }
            MixedOverlayOverlapRejectReason::BgMixedStaticLiveOrder => {
                self.reject_overlap_bg += 1;
                self.reject_overlap_bg_mixed_static_live_order += 1;
            }
        }
    }
}

pub(super) fn mixed_variant_overlay_bg_packets<'a>(
    frame: &ModernFrame,
    plan: &crate::modern_variant_draw::VariantDrawPlan<'a>,
) -> MixedVariantOverlayBgSelection<'a> {
    mixed_variant_overlay_bg_packets_with_policy(frame, plan, false)
}

pub(super) fn mixed_variant_prefinal_bg_packets<'a>(
    frame: &ModernFrame,
    plan: &crate::modern_variant_draw::VariantDrawPlan<'a>,
) -> MixedVariantOverlayBgSelection<'a> {
    mixed_variant_overlay_bg_packets_with_policy(frame, plan, true)
}

pub(super) fn mixed_variant_overlay_bg_packets_with_policy<'a>(
    frame: &ModernFrame,
    plan: &crate::modern_variant_draw::VariantDrawPlan<'a>,
    allow_color_math: bool,
) -> MixedVariantOverlayBgSelection<'a> {
    let mut out = MixedVariantOverlayBgSelection::default();
    let candidates = plan
        .material_packets()
        .filter_map(|packet| packet.as_bg())
        .filter(|(_, packet)| packet.draw.material_effect().is_some())
        .count() as u32;
    out.candidates = candidates;
    let pixel_index = PlanPixelIndex::new(plan);

    for (packet_index, packet) in plan.material_packets().filter_map(|packet| packet.as_bg()) {
        let Some((entry, effect)) = packet.draw.material_effect() else {
            continue;
        };
        if let Some(reason) =
            bg_effect_packet_complex_reject_reason(frame, packet, entry, effect, allow_color_math)
        {
            out.record_complex_reject(reason);
            continue;
        }
        let overlap_reject = if allow_color_math {
            bg_packet_prefinal_overlap_reject_reason(
                frame,
                packet_index,
                packet,
                plan,
                &pixel_index,
            )
        } else if bg_packet_overlaps_other_packets(frame, packet_index, packet, plan, &pixel_index)
        {
            Some(MixedOverlayOverlapRejectReason::Bg)
        } else {
            None
        };
        if let Some(reason) = overlap_reject {
            out.record_overlap_reject(reason);
            continue;
        }
        if bg_effect_matches_live_cgram(packet.cell, packet.inst.palette, effect, frame) {
            out.effects.static_bg.push(packet.clone());
            continue;
        }
        if bg_packet_can_use_live_cgram(packet, frame) {
            out.effects.live_cgram_bg.push(packet.clone());
            continue;
        } else {
            out.reject_cgram_mismatch += 1;
        }
    }
    if allow_color_math && out.reject_overlap_bg_unrepresentable_front_no_effect != 0 {
        // A partial prefinal overlay is unsafe when one overlap chain depends on a
        // front packet that only the live-index base can represent. Keep the whole
        // frame on that authoritative base instead of mixing incompatible ordering.
        out.effects = OverlayBgEffectDispatch::default();
    }
    out
}

pub(super) fn bg_effect_packet_complex_reject_reason(
    frame: &ModernFrame,
    packet: &crate::modern_variant_draw::VariantBgDrawPacket<'_>,
    entry: &crate::modern_variant_atlas::VariantAtlasEntry,
    effect: &crate::modern_variant_atlas::TileEffect,
    allow_color_math: bool,
) -> Option<MixedOverlayComplexRejectReason> {
    if frame.scanout_brightness() != 15 {
        return Some(MixedOverlayComplexRejectReason::Brightness);
    }
    let Ok(layer) = u8::try_from(packet.layer_index) else {
        return Some(MixedOverlayComplexRejectReason::InvalidLayer);
    };
    if layer >= 4 {
        return Some(MixedOverlayComplexRejectReason::InvalidLayer);
    }
    let layer_bit = 1u8 << layer;
    if frame.mosaic_size > 1 && (frame.mosaic_enabled & layer_bit) != 0 {
        return Some(MixedOverlayComplexRejectReason::Mosaic);
    }
    if frame.screen_windowed_sub != 0 {
        return Some(MixedOverlayComplexRejectReason::SubWindow);
    }

    let mut saw_visible_pixel = false;
    let mut saw_scanline_disabled_pixel = false;
    let mut saw_layer_window_pixel = false;
    for y in 0..8usize {
        for x in 0..8usize {
            let src_x = if packet.cell.hflip ^ entry.source_hflip {
                7 - x
            } else {
                x
            };
            let src_y = if packet.cell.vflip ^ entry.source_vflip {
                7 - y
            } else {
                y
            };
            let index = packet.cell.indices[src_y * 8 + src_x];
            if index == 0 {
                continue;
            }
            let dst_x = packet.inst.screen_x + x as i16;
            let dst_y = packet.inst.screen_y + y as i16;
            if dst_x < 0 || dst_y < 0 || dst_x >= 256 || dst_y >= 224 {
                continue;
            }
            let sx = dst_x as u32;
            let sy = dst_y as usize;
            if frame.screen_enabled_main != 0 && frame.screen_enabled_main & layer_bit == 0 {
                saw_scanline_disabled_pixel = true;
                continue;
            }
            if frame
                .main_tm_scanlines
                .get(sy)
                .is_some_and(|tm| tm & layer_bit == 0)
            {
                saw_scanline_disabled_pixel = true;
                continue;
            }
            if main_layer_window_masks_pixel(frame, layer, sx, sy) {
                saw_layer_window_pixel = true;
                continue;
            }
            saw_visible_pixel = true;
            if usize::from(index) >= effect.colors_per_row as usize
                || usize::from(index) >= effect.index_to_rgba.len()
            {
                return Some(MixedOverlayComplexRejectReason::EffectBounds);
            }
            if let Some(reason) = bg_packet_pixel_math_reject_reason(frame, layer, sx, sy) {
                if allow_color_math
                    && matches!(
                        reason,
                        MixedOverlayComplexRejectReason::ColorMathClip
                            | MixedOverlayComplexRejectReason::ColorMathSubscreen
                            | MixedOverlayComplexRejectReason::ColorMathFixedColor
                    )
                {
                    continue;
                }
                return Some(reason);
            }
        }
    }

    if !saw_visible_pixel {
        if saw_scanline_disabled_pixel {
            return Some(MixedOverlayComplexRejectReason::InvisibleMain);
        }
        if saw_layer_window_pixel {
            return Some(MixedOverlayComplexRejectReason::LayerWindow);
        }
    }

    None
}

pub(super) fn bg_packet_pixel_math_reject_reason(
    frame: &ModernFrame,
    layer: u8,
    sx: u32,
    sy: usize,
) -> Option<MixedOverlayComplexRejectReason> {
    if frame.clip_mode == 0
        && frame.prevent_math_mode == 3
        && frame.windowsel_cm == 0
        && frame.math_enabled & (1u8 << layer) == 0
    {
        return None;
    }

    let win = frame.window_scanlines.get(sy).copied().unwrap_or([0u8; 4]);
    let cm_window = in_cm_window(sx, win, frame.windowsel_cm);
    if !bg_packet_color_window_bit(cm_window, frame.clip_mode) {
        return Some(MixedOverlayComplexRejectReason::ColorMathClip);
    }
    if frame.math_enabled & (1u8 << layer) == 0 {
        return None;
    }
    if !bg_packet_color_window_bit(cm_window, frame.prevent_math_mode) {
        return None;
    }
    if frame.add_subscreen {
        return Some(MixedOverlayComplexRejectReason::ColorMathSubscreen);
    }
    if frame.fixed_color_r == 0
        && frame.fixed_color_g == 0
        && frame.fixed_color_b == 0
        && !frame.half_color
    {
        None
    } else {
        Some(MixedOverlayComplexRejectReason::ColorMathFixedColor)
    }
}

pub(super) fn bg_packet_color_window_bit(in_window: bool, mode: u8) -> bool {
    const MASKS: [u32; 8] = [0x00, 0xff, 0xff, 0x00, 0xff, 0x00, 0xff, 0x00];
    let w = if in_window { 0xffu32 } else { 0 };
    let m = mode as usize & 7;
    ((w & MASKS[m]) ^ MASKS[m + 4]) != 0
}

pub(super) fn frame_uses_direct_final_index_math(frame: &ModernFrame) -> bool {
    frame.screen_enabled_sub == 0
        && frame.math_enabled == 0
        && !frame.subtract_color
        && !frame.half_color
        && frame.fixed_color_r == 0
        && frame.fixed_color_g == 0
        && frame.fixed_color_b == 0
        && !frame.add_subscreen
        && frame.clip_mode == 0
        && frame.prevent_math_mode == 0
        && frame.windowsel_cm == 0
}

pub(super) fn can_render_final_index_base_gpu(frame: &ModernFrame, bg_cells: &[ModernIndexTile]) -> bool {
    if frame.forced_blank
        // The direct-index pass bakes palette colors before it rasterizes.
        // Master brightness must instead be resolved after final color math,
        // so fades always use the common GPU screen-builder/finalizer path.
        || frame.scanout_brightness() != 15
        || !frame_uses_direct_final_index_math(frame)
        || frame.windowsel != 0
        || frame.screen_windowed_main != 0
        || frame.screen_windowed_sub != 0
        || frame.mosaic_enabled != 0
        || frame.mosaic_size > 1
        || !frame.bg_scroll_scanlines.is_empty()
        || !frame.index_sprites.is_empty()
    {
        return false;
    }

    let enabled_layers = frame
        .bg_layers
        .iter()
        .filter(|layer| layer.enabled_main)
        .collect::<Vec<_>>();
    if enabled_layers.is_empty() {
        return false;
    }
    let enabled_mask = enabled_layers
        .iter()
        .fold(0u8, |mask, layer| mask | (1u8 << layer.index));
    if frame.screen_enabled_main != enabled_mask {
        return false;
    }
    if frame
        .main_tm_scanlines
        .iter()
        .any(|tm| (tm & enabled_mask) != enabled_mask)
    {
        return false;
    }

    enabled_layers
        .iter()
        .all(|layer| layer.scroll_x == 0 && layer.scroll_y == 0)
        && bg_layers_have_no_opaque_overlap(&enabled_layers, bg_cells)
}

pub(super) fn bg_layers_have_no_opaque_overlap(
    layers: &[&crate::modern_frame::ModernBgLayer],
    bg_cells: &[ModernIndexTile],
) -> bool {
    let mut occupied = vec![
        false;
        usize::from(crate::modern_frame::MODERN_FRAME_WIDTH)
            * usize::from(crate::modern_frame::MODERN_FRAME_HEIGHT)
    ];
    let width = usize::from(crate::modern_frame::MODERN_FRAME_WIDTH);
    for layer in layers {
        for inst in &layer.index_tiles {
            let Some(cell) = bg_cells.get(inst.cell_id as usize) else {
                continue;
            };
            for y in 0..8usize {
                for x in 0..8usize {
                    if cell.indices[y * 8 + x] == 0 {
                        continue;
                    }
                    let dst_x = inst.screen_x + x as i16;
                    let dst_y = inst.screen_y + y as i16;
                    if dst_x < 0 || dst_y < 0 || dst_x >= 256 || dst_y >= 224 {
                        continue;
                    }
                    let offset = dst_y as usize * width + dst_x as usize;
                    if occupied[offset] {
                        return false;
                    }
                    occupied[offset] = true;
                }
            }
        }
    }
    true
}

pub(super) fn finalize_snes_5bit_channel(channel: u8, brightness: u8) -> u8 {
    crate::modern_frame::apply_master_brightness(channel >> 3, brightness)
}

pub(super) fn finalize_modern_frame_colors_for_direct_index(frame: &mut ModernFrame) {
    let scanout_brightness = frame.scanout_brightness();
    for color in &mut frame.cgram_rgba {
        color[0] = finalize_snes_5bit_channel(color[0], scanout_brightness);
        color[1] = finalize_snes_5bit_channel(color[1], scanout_brightness);
        color[2] = finalize_snes_5bit_channel(color[2], scanout_brightness);
    }
    frame.backdrop_color_rgba[0] =
        finalize_snes_5bit_channel(frame.backdrop_color_rgba[0], scanout_brightness);
    frame.backdrop_color_rgba[1] =
        finalize_snes_5bit_channel(frame.backdrop_color_rgba[1], scanout_brightness);
    frame.backdrop_color_rgba[2] =
        finalize_snes_5bit_channel(frame.backdrop_color_rgba[2], scanout_brightness);
    frame.brightness = 15;
    frame.scanout_brightness_override = None;
}

pub(super) fn bg_effect_matches_live_cgram(
    cell: &ModernIndexTile,
    palette: u8,
    effect: &crate::modern_variant_atlas::TileEffect,
    frame: &ModernFrame,
) -> bool {
    let palette_base = usize::from(palette) * 16;
    for index in cell.indices {
        if index == 0 {
            continue;
        }
        let index = usize::from(index);
        if index >= effect.colors_per_row as usize || index >= effect.index_to_rgba.len() {
            return false;
        }
        let cgram_index = palette_base + index;
        let Some(live) = frame.cgram_rgba.get(cgram_index) else {
            return false;
        };
        let effect_color = effect.index_to_rgba[index];
        if effect_color[0..3] != live[0..3] {
            return false;
        }
    }
    true
}

pub(super) fn bg_packet_can_use_live_cgram(
    packet: &crate::modern_variant_draw::VariantBgDrawPacket<'_>,
    frame: &ModernFrame,
) -> bool {
    let palette_base = usize::from(packet.inst.palette) * EFFECT_LUT_WIDTH as usize;
    for index in packet.cell.indices {
        if index == 0 {
            continue;
        }
        if usize::from(index) >= EFFECT_LUT_WIDTH as usize {
            return false;
        }
        if frame
            .cgram_rgba
            .get(palette_base + usize::from(index))
            .is_none()
        {
            return false;
        }
    }
    true
}

pub(super) fn bg_effect_material_for_packet(
    frame: &ModernFrame,
    packet: &crate::modern_variant_draw::VariantBgDrawPacket<'_>,
) -> EffectMaterial {
    let Some((_, effect)) = packet.draw.material_effect() else {
        if matches!(
            packet.draw,
            crate::modern_variant_atlas::VariantAtlasDraw::DynamicPalette { .. }
        ) && bg_packet_can_use_live_cgram(packet, frame)
        {
            return EffectMaterial::LiveCgram;
        }
        return EffectMaterial::StaticEffect;
    };
    if bg_effect_matches_live_cgram(packet.cell, packet.inst.palette, effect, frame) {
        return EffectMaterial::StaticEffect;
    }
    if bg_packet_can_use_live_cgram(packet, frame) {
        return EffectMaterial::LiveCgram;
    }
    EffectMaterial::StaticEffect
}

/// Diagnostic name for the material the live GPU path will actually bind for a BG packet.
///
/// A packet's atlas classification (`palette_effect` / `dynamic_palette`) is not necessarily
/// the runtime material: dynamic palette state can make the renderer switch it to live CGRAM.
/// Keeping this accessor on the production selector prevents pixel traces from reimplementing
/// and drifting away from the real decision.
pub fn bg_effect_runtime_material_name(
    frame: &ModernFrame,
    packet: &crate::modern_variant_draw::VariantBgDrawPacket<'_>,
) -> &'static str {
    match bg_effect_material_for_packet(frame, packet) {
        EffectMaterial::StaticEffect => "static_effect",
        EffectMaterial::LiveCgram => "live_cgram",
    }
}

/// Diagnostic name for the live renderer path selected from variant-plan statistics.
pub fn live_variant_render_path_name(
    stats: &crate::modern_software::VariantAtlasRenderStats,
) -> &'static str {
    match live_variant_render_path(stats) {
        ModernVariantRenderPath::EffectMaterialMode1Order => "effect_material_mode1_order",
        ModernVariantRenderPath::LiveIndexBaseWithOverlay => "live_index_base_with_overlay",
        ModernVariantRenderPath::EffectMaterialWithStableOverlay => {
            "effect_material_with_stable_overlay"
        }
        ModernVariantRenderPath::StableVariantFrame => "stable_variant_frame",
    }
}

#[cfg(test)]
pub(super) fn overlay_mixed_variant_bg_packets_on_main_screen(
    screens: &mut crate::modern_software::ModernCompositedScreens,
    frame: &ModernFrame,
    packets: &MixedVariantPrefinalPackets<'_>,
) {
    debug_assert_eq!(screens.scale, 1);
    let mut bg_overlay_ranks = vec![u8::MAX; screens.main.len()];
    for bg_packet in packets.bg_material_packets() {
        match bg_packet.material {
            PrefinalBgMaterial::StaticEffect => overlay_mixed_variant_bg_packet_on_main_screen(
                screens,
                frame,
                &bg_packet.packet,
                &mut bg_overlay_ranks,
                |index| {
                    let (_, effect) = bg_packet.packet.draw.material_effect()?;
                    effect.index_to_rgba.get(usize::from(index)).copied()
                },
            ),
            PrefinalBgMaterial::LiveCgram => {
                overlay_mixed_variant_live_cgram_bg_packet_on_main_screen(
                    screens,
                    frame,
                    &bg_packet.packet,
                    &mut bg_overlay_ranks,
                )
            }
            // Stable (baked-atlas) packets are composited on the GPU prefinal path, which is
            // authoritative for them; this CPU reference is not exercised with Stable material.
            PrefinalBgMaterial::Stable => {}
        }
    }
    overlay_front_variant_sprite_packets_on_main_screen(
        screens,
        frame,
        &packets.sprites,
        &bg_overlay_ranks,
    );
}

pub(super) fn bg_packet_needs_prefinal_color_math(
    frame: &ModernFrame,
    packet: &crate::modern_variant_draw::VariantBgDrawPacket<'_>,
) -> bool {
    bg_packet_prefinal_color_math_reason(frame, packet).is_some()
}

pub(super) fn frame_needs_material_sprite_prefinal_finalizer(frame: &ModernFrame) -> bool {
    if frame.scanout_brightness() != 15 || frame.clip_mode != 0 {
        return true;
    }
    if frame.math_enabled == 0 {
        return false;
    }
    frame.add_subscreen
        || frame.half_color
        || frame.fixed_color_r != 0
        || frame.fixed_color_g != 0
        || frame.fixed_color_b != 0
        || frame.windowsel_cm != 0
        || frame.prevent_math_mode != 3
        || frame.math_enabled & 0x10 != 0
}

pub(super) fn bg_packet_prefinal_color_math_reason(
    frame: &ModernFrame,
    packet: &crate::modern_variant_draw::VariantBgDrawPacket<'_>,
) -> Option<MixedOverlayComplexRejectReason> {
    let (entry, _) = packet.draw.material_effect()?;
    let Ok(layer) = u8::try_from(packet.layer_index) else {
        return None;
    };
    if layer >= 4 {
        return None;
    }
    for y in 0..8usize {
        for x in 0..8usize {
            if bg_effect_packet_index_at_local(packet, entry, x, y) == 0 {
                continue;
            }
            let dst_x = packet.inst.screen_x + x as i16;
            let dst_y = packet.inst.screen_y + y as i16;
            if dst_x < 0 || dst_y < 0 || dst_x >= 256 || dst_y >= 224 {
                continue;
            }
            let reason =
                bg_packet_pixel_math_reject_reason(frame, layer, dst_x as u32, dst_y as usize);
            if matches!(
                reason,
                Some(
                    MixedOverlayComplexRejectReason::ColorMathClip
                        | MixedOverlayComplexRejectReason::ColorMathSubscreen
                        | MixedOverlayComplexRejectReason::ColorMathFixedColor
                )
            ) {
                return reason;
            }
        }
    }
    None
}

#[cfg(test)]
pub(super) fn overlay_mixed_variant_bg_packet_on_main_screen(
    screens: &mut crate::modern_software::ModernCompositedScreens,
    frame: &ModernFrame,
    packet: &crate::modern_variant_draw::VariantBgDrawPacket<'_>,
    bg_overlay_ranks: &mut [u8],
    color_for_index: impl Fn(u8) -> Option<[u8; 4]>,
) {
    let Some(entry) = packet.draw.entry() else {
        return;
    };
    let Some(bg_rank) = packet.mode1_rank(frame.mode1_bg3_priority) else {
        return;
    };
    let Ok(math_bit) = u8::try_from(packet.layer_index) else {
        return;
    };
    if math_bit >= 4 {
        return;
    }
    for y in 0..8usize {
        for x in 0..8usize {
            let index = bg_effect_packet_index_at_local(packet, entry, x, y);
            if index == 0 {
                continue;
            }
            let Some(rgba) = color_for_index(index) else {
                continue;
            };
            if rgba[3] == 0 {
                continue;
            }
            let dst_x = packet.inst.screen_x + x as i16;
            let dst_y = packet.inst.screen_y + y as i16;
            if dst_x < 0 || dst_y < 0 || dst_x >= 256 || dst_y >= 224 {
                continue;
            }
            if !bg_packet_visible_on_main_at_pixel(frame, packet, dst_x as u32, dst_y as usize) {
                continue;
            }
            let offset = dst_y as usize * screens.width + dst_x as usize;
            if let Some(pixel) = screens.main.get_mut(offset) {
                if packed_variant_prefinal_math_bit(*pixel) != math_bit {
                    continue;
                }
                *pixel = pack_variant_prefinal_pixel(rgba, math_bit);
                if let Some(rank) = bg_overlay_ranks.get_mut(offset) {
                    *rank = bg_rank;
                }
            }
        }
    }
}

#[cfg(test)]
pub(super) fn overlay_mixed_variant_live_cgram_bg_packet_on_main_screen(
    screens: &mut crate::modern_software::ModernCompositedScreens,
    frame: &ModernFrame,
    packet: &crate::modern_variant_draw::VariantBgDrawPacket<'_>,
    bg_overlay_ranks: &mut [u8],
) {
    let Some(bg_rank) = packet.mode1_rank(frame.mode1_bg3_priority) else {
        return;
    };
    let Ok(math_bit) = u8::try_from(packet.layer_index) else {
        return;
    };
    if math_bit >= 4 {
        return;
    }
    let palette_base = usize::from(packet.inst.palette) * 16;
    for y in 0..8usize {
        for x in 0..8usize {
            let index = packet.cell.indices[y * 8 + x];
            if index == 0 {
                continue;
            }
            let Some(rgba) = frame.cgram_rgba.get(palette_base + usize::from(index)) else {
                continue;
            };
            let dst_x = packet.inst.screen_x + x as i16;
            let dst_y = packet.inst.screen_y + y as i16;
            if dst_x < 0 || dst_y < 0 || dst_x >= 256 || dst_y >= 224 {
                continue;
            }
            if !bg_packet_visible_on_main_at_pixel(frame, packet, dst_x as u32, dst_y as usize) {
                continue;
            }
            let offset = dst_y as usize * screens.width + dst_x as usize;
            if let Some(pixel) = screens.main.get_mut(offset) {
                if packed_variant_prefinal_math_bit(*pixel) != math_bit {
                    continue;
                }
                *pixel = pack_variant_prefinal_pixel(*rgba, math_bit);
                if let Some(rank) = bg_overlay_ranks.get_mut(offset) {
                    *rank = bg_rank;
                }
            }
        }
    }
}

#[cfg(test)]
pub(super) fn overlay_front_variant_sprite_packets_on_main_screen(
    screens: &mut crate::modern_software::ModernCompositedScreens,
    frame: &ModernFrame,
    sprite_packets: &[crate::modern_variant_draw::VariantSpriteDrawPacket<'_>],
    bg_overlay_ranks: &[u8],
) {
    debug_assert_eq!(screens.scale, 1);
    if frame.screen_enabled_main != 0 && frame.screen_enabled_main & 0x10 == 0 {
        return;
    }
    for priority in 0..=3u8 {
        for packet in sprite_packets
            .iter()
            .filter(|packet| packet.inst.priority == priority)
        {
            let Some(sprite_rank) = packet.mode1_rank() else {
                continue;
            };
            let palette_base = 0x80 + usize::from(packet.inst.palette) * 16;
            let math_bit = if packet.inst.palette < 4 { 6 } else { 4 };
            for y in 0..8usize {
                if packet.inst.row_mask & (1 << y) == 0 {
                    continue;
                }
                for x in 0..8usize {
                    let src_x = if packet.inst.hflip { 7 - x } else { x };
                    let src_y = if packet.inst.vflip { 7 - y } else { y };
                    let index = packet.cell.indices[src_y * 8 + src_x];
                    if index == 0 {
                        continue;
                    }
                    let dst_x = packet.inst.screen_x + x as i16;
                    let dst_y = packet.inst.screen_y + y as i16;
                    if dst_x < 0 || dst_y < 0 || dst_x >= 256 || dst_y >= 224 {
                        continue;
                    }
                    if !sprite_packet_visible_on_main_at_pixel(frame, dst_x as u32, dst_y as usize)
                    {
                        continue;
                    }
                    let offset = dst_y as usize * screens.width + dst_x as usize;
                    let Some(&bg_rank) = bg_overlay_ranks.get(offset) else {
                        continue;
                    };
                    if bg_rank == u8::MAX || sprite_rank < bg_rank {
                        continue;
                    }
                    let Some(rgba) = frame.cgram_rgba.get(palette_base + usize::from(index)) else {
                        continue;
                    };
                    if let Some(pixel) = screens.main.get_mut(offset) {
                        *pixel = pack_variant_prefinal_pixel(*rgba, math_bit);
                    }
                }
            }
        }
    }
}

pub(super) fn pack_variant_prefinal_pixel(rgba: [u8; 4], math_bit: u8) -> u32 {
    u32::from(rgba[0] >> 3)
        | (u32::from(rgba[1] >> 3) << 5)
        | (u32::from(rgba[2] >> 3) << 10)
        | (u32::from(math_bit) << 15)
        | (1u32 << 18)
}

#[cfg(test)]
pub(super) fn packed_variant_prefinal_math_bit(pixel: u32) -> u8 {
    ((pixel >> 15) & 0x07) as u8
}

/// Per-plan acceleration for the mixed-overlay overlap classifiers.
///
/// The overlap rejects ask, per candidate pixel, "does any other packet cover
/// this pixel?". Without an index every query re-walks the whole plan (and
/// re-classifies each walked packet's prefinal material), which is quadratic
/// in on-screen packets and dominated whole-route oracle comparisons. Buckets
/// hold packet indices per 8x8 screen cell in plan order, so a bucket walk
/// sees the same packets in the same relative order as a full plan walk and
/// first-match semantics are preserved exactly.
pub(super) struct PlanPixelIndex {
    pub(super) bg_buckets: Vec<Vec<u32>>,
    pub(super) sprite_buckets: Vec<Vec<u32>>,
    /// A sprite packet with no mode-1 rank makes `front_sprite_packet_blocks_
    /// bg_packet` return "blocked" the moment the walk reaches it, regardless
    /// of pixel overlap — so its presence anywhere in the plan means every
    /// query answers true.
    pub(super) any_sprite_rank_none: bool,
    pub(super) bg_material:
        std::cell::RefCell<Vec<Option<Result<PrefinalBgMaterial, PrefinalBgMaterialRejectReason>>>>,
}

pub(super) const PLAN_PIXEL_INDEX_GRID_W: usize = 32;
pub(super) const PLAN_PIXEL_INDEX_GRID_H: usize = 28;

impl PlanPixelIndex {
    pub(super) fn new(plan: &crate::modern_variant_draw::VariantDrawPlan<'_>) -> Self {
        let mut bg_buckets = vec![Vec::new(); PLAN_PIXEL_INDEX_GRID_W * PLAN_PIXEL_INDEX_GRID_H];
        let mut sprite_buckets =
            vec![Vec::new(); PLAN_PIXEL_INDEX_GRID_W * PLAN_PIXEL_INDEX_GRID_H];
        for (index, packet) in plan.bg.iter().enumerate() {
            Self::insert(
                &mut bg_buckets,
                index,
                packet.inst.screen_x,
                packet.inst.screen_y,
            );
        }
        let mut any_sprite_rank_none = false;
        for (index, packet) in plan.sprites.iter().enumerate() {
            any_sprite_rank_none |= packet.mode1_rank().is_none();
            Self::insert(
                &mut sprite_buckets,
                index,
                packet.inst.screen_x,
                packet.inst.screen_y,
            );
        }
        Self {
            bg_buckets,
            sprite_buckets,
            any_sprite_rank_none,
            bg_material: std::cell::RefCell::new(vec![None; plan.bg.len()]),
        }
    }

    pub(super) fn insert(buckets: &mut [Vec<u32>], index: usize, screen_x: i16, screen_y: i16) {
        let (min_x, max_x) = (screen_x, screen_x + 7);
        let (min_y, max_y) = (screen_y, screen_y + 7);
        if max_x < 0 || min_x > 255 || max_y < 0 || min_y > 223 {
            return;
        }
        let cx0 = (min_x.max(0) as usize) >> 3;
        let cx1 = (max_x.min(255) as usize) >> 3;
        let cy0 = (min_y.max(0) as usize) >> 3;
        let cy1 = (max_y.min(223) as usize) >> 3;
        for cy in cy0..=cy1 {
            for cx in cx0..=cx1 {
                buckets[cy * PLAN_PIXEL_INDEX_GRID_W + cx].push(index as u32);
            }
        }
    }

    pub(super) fn bucket(buckets: &[Vec<u32>], screen_x: i16, screen_y: i16) -> &[u32] {
        if !(0..256).contains(&screen_x) || !(0..224).contains(&screen_y) {
            return &[];
        }
        &buckets[(screen_y as usize >> 3) * PLAN_PIXEL_INDEX_GRID_W + (screen_x as usize >> 3)]
    }

    pub(super) fn bg_bucket(&self, screen_x: i16, screen_y: i16) -> &[u32] {
        Self::bucket(&self.bg_buckets, screen_x, screen_y)
    }

    pub(super) fn sprite_bucket(&self, screen_x: i16, screen_y: i16) -> &[u32] {
        Self::bucket(&self.sprite_buckets, screen_x, screen_y)
    }

    /// `bg_packet_prefinal_material` is pure in (frame, packet); memoize it per
    /// plan packet so per-pixel overlap walks stop re-classifying the same
    /// packets.
    pub(super) fn bg_material_for(
        &self,
        frame: &ModernFrame,
        plan: &crate::modern_variant_draw::VariantDrawPlan<'_>,
        packet_index: usize,
    ) -> Result<PrefinalBgMaterial, PrefinalBgMaterialRejectReason> {
        let mut memo = self.bg_material.borrow_mut();
        if let Some(cached) = memo[packet_index] {
            return cached;
        }
        let material = bg_packet_prefinal_material(frame, &plan.bg[packet_index]);
        memo[packet_index] = Some(material);
        material
    }
}

pub(super) fn bg_packet_overlaps_other_packets(
    frame: &ModernFrame,
    packet_index: usize,
    packet: &crate::modern_variant_draw::VariantBgDrawPacket<'_>,
    plan: &crate::modern_variant_draw::VariantDrawPlan<'_>,
    index: &PlanPixelIndex,
) -> bool {
    let Some(entry) = packet.draw.entry() else {
        return false;
    };
    for y in 0..8usize {
        for x in 0..8usize {
            if bg_effect_packet_index_at_local(packet, entry, x, y) == 0 {
                continue;
            }
            let screen_x = packet.inst.screen_x + x as i16;
            let screen_y = packet.inst.screen_y + y as i16;
            if screen_x < 0 || screen_y < 0 || screen_x >= 256 || screen_y >= 224 {
                continue;
            }
            if other_packet_has_opaque_bg_pixel(packet_index, plan, index, screen_x, screen_y)
                || front_sprite_packet_blocks_bg_packet(
                    frame, packet, plan, index, screen_x, screen_y,
                )
            {
                return true;
            }
        }
    }
    false
}

pub(super) fn bg_packet_prefinal_overlap_reject_reason(
    frame: &ModernFrame,
    packet_index: usize,
    packet: &crate::modern_variant_draw::VariantBgDrawPacket<'_>,
    plan: &crate::modern_variant_draw::VariantDrawPlan<'_>,
    index: &PlanPixelIndex,
) -> Option<MixedOverlayOverlapRejectReason> {
    let entry = packet.draw.entry()?;
    for y in 0..8usize {
        for x in 0..8usize {
            if bg_effect_packet_index_at_local(packet, entry, x, y) == 0 {
                continue;
            }
            let screen_x = packet.inst.screen_x + x as i16;
            let screen_y = packet.inst.screen_y + y as i16;
            if screen_x < 0 || screen_y < 0 || screen_x >= 256 || screen_y >= 224 {
                continue;
            }
            if let Some(reason) = front_or_same_bg_packet_blocks_prefinal_group(
                frame,
                packet_index,
                packet,
                plan,
                index,
                screen_x,
                screen_y,
            ) {
                return Some(reason);
            }
        }
    }
    None
}

pub(super) fn bg_effect_packet_index_at_local(
    packet: &crate::modern_variant_draw::VariantBgDrawPacket<'_>,
    entry: &crate::modern_variant_atlas::VariantAtlasEntry,
    x: usize,
    y: usize,
) -> u8 {
    let src_x = if packet.cell.hflip ^ entry.source_hflip {
        7 - x
    } else {
        x
    };
    let src_y = if packet.cell.vflip ^ entry.source_vflip {
        7 - y
    } else {
        y
    };
    packet.cell.indices[src_y * 8 + src_x]
}

pub(super) fn front_or_same_bg_packet_has_opaque_pixel(
    bg3_priority: bool,
    packet_index: usize,
    packet: &crate::modern_variant_draw::VariantBgDrawPacket<'_>,
    plan: &crate::modern_variant_draw::VariantDrawPlan<'_>,
    index: &PlanPixelIndex,
    screen_x: i16,
    screen_y: i16,
) -> bool {
    let Some(packet_rank) = packet.mode1_rank(bg3_priority) else {
        return true;
    };
    for &other_index in index.bg_bucket(screen_x, screen_y) {
        let other_index = other_index as usize;
        if other_index == packet_index {
            continue;
        }
        let other_packet = crate::modern_variant_draw::VariantDrawPacket::Bg {
            packet_index: other_index,
            packet: &plan.bg[other_index],
        };
        let Some(other_rank) = other_packet.mode1_rank(bg3_priority) else {
            continue;
        };
        if other_rank < packet_rank || (other_rank == packet_rank && other_index < packet_index) {
            continue;
        }
        let Some(index) = other_packet.overlap_index_at_screen(screen_x, screen_y) else {
            continue;
        };
        if index != 0 {
            return true;
        }
    }
    false
}

pub(super) fn front_or_same_bg_packet_blocks_prefinal_group(
    frame: &ModernFrame,
    packet_index: usize,
    packet: &crate::modern_variant_draw::VariantBgDrawPacket<'_>,
    plan: &crate::modern_variant_draw::VariantDrawPlan<'_>,
    index: &PlanPixelIndex,
    screen_x: i16,
    screen_y: i16,
) -> Option<MixedOverlayOverlapRejectReason> {
    let Some(packet_rank) = packet.mode1_rank(frame.mode1_bg3_priority) else {
        return Some(MixedOverlayOverlapRejectReason::BgUnrepresentableFront);
    };
    let packet_material = index.bg_material_for(frame, plan, packet_index).ok();
    for &other_index in index.bg_bucket(screen_x, screen_y) {
        let other_index = other_index as usize;
        if other_index == packet_index {
            continue;
        }
        let other = &plan.bg[other_index];
        let other_packet = crate::modern_variant_draw::VariantDrawPacket::Bg {
            packet_index: other_index,
            packet: other,
        };
        let Some(other_rank) = other_packet.mode1_rank(frame.mode1_bg3_priority) else {
            continue;
        };
        if other_rank < packet_rank || (other_rank == packet_rank && other_index < packet_index) {
            continue;
        }
        let Some(overlap_index) = other_packet.overlap_index_at_screen(screen_x, screen_y) else {
            continue;
        };
        if overlap_index == 0 {
            continue;
        }
        if !bg_packet_visible_on_main_at_pixel(frame, other, screen_x as u32, screen_y as usize) {
            continue;
        }
        if front_or_same_bg_packet_has_opaque_pixel(
            frame.mode1_bg3_priority,
            other_index,
            other,
            plan,
            index,
            screen_x,
            screen_y,
        ) {
            return Some(MixedOverlayOverlapRejectReason::BgDeeperChain);
        }
        let other_material = match index.bg_material_for(frame, plan, other_index) {
            Ok(material) => material,
            Err(reason) => {
                return Some(match reason {
                    PrefinalBgMaterialRejectReason::NoEffect => {
                        MixedOverlayOverlapRejectReason::BgUnrepresentableFrontNoEffect
                    }
                    PrefinalBgMaterialRejectReason::Complex => {
                        MixedOverlayOverlapRejectReason::BgUnrepresentableFrontComplex
                    }
                    PrefinalBgMaterialRejectReason::CgramMismatch => {
                        MixedOverlayOverlapRejectReason::BgUnrepresentableFrontCgramMismatch
                    }
                });
            }
        };
        if matches!(
            (packet_material, other_material),
            (
                Some(PrefinalBgMaterial::LiveCgram),
                PrefinalBgMaterial::StaticEffect
            )
        ) {
            return Some(MixedOverlayOverlapRejectReason::BgMixedStaticLiveOrder);
        }
        return None;
    }
    None
}

pub(super) fn bg_packet_visible_on_main_at_pixel(
    frame: &ModernFrame,
    packet: &crate::modern_variant_draw::VariantBgDrawPacket<'_>,
    sx: u32,
    sy: usize,
) -> bool {
    let Ok(layer) = u8::try_from(packet.layer_index) else {
        return false;
    };
    if layer >= 4 {
        return false;
    }
    let layer_bit = 1u8 << layer;
    if frame.screen_enabled_main != 0 && frame.screen_enabled_main & layer_bit == 0 {
        return false;
    }
    if frame
        .main_tm_scanlines
        .get(sy)
        .is_some_and(|tm| tm & layer_bit == 0)
    {
        return false;
    }
    !main_layer_window_masks_pixel(frame, layer, sx, sy)
}

pub(super) fn sprite_packet_visible_on_main_at_pixel(frame: &ModernFrame, sx: u32, sy: usize) -> bool {
    if frame.screen_enabled_main != 0 && frame.screen_enabled_main & 0x10 == 0 {
        return false;
    }
    if frame
        .main_tm_scanlines
        .get(sy)
        .is_some_and(|tm| tm & 0x10 == 0)
    {
        return false;
    }
    !main_layer_window_masks_pixel(frame, 4, sx, sy)
}

/// Reasons a Stable (baked PNG) BG packet cannot be represented by the prefinal overlay
/// (so it stays on the flat overlay). Mirrors [`bg_effect_packet_complex_reject_reason`] but
/// drops the effect-LUT bounds check (Stable art is raw RGBA) and does NOT reject on color
/// math — the finalizer applies CGADSUB to the composited pixel exactly as the classic PPU
/// does, which the post-finalize flat overlay never could.
pub(super) fn bg_stable_packet_reject(
    frame: &ModernFrame,
    packet: &crate::modern_variant_draw::VariantBgDrawPacket<'_>,
    entry: &crate::modern_variant_atlas::VariantAtlasEntry,
) -> Option<MixedOverlayComplexRejectReason> {
    if frame.scanout_brightness() != 15 {
        return Some(MixedOverlayComplexRejectReason::Brightness);
    }
    let layer = u8::try_from(packet.layer_index)
        .ok()
        .filter(|&l| l < 4)?
        .min(3);
    let layer_bit = 1u8 << layer;
    if frame.mosaic_size > 1 && (frame.mosaic_enabled & layer_bit) != 0 {
        return Some(MixedOverlayComplexRejectReason::Mosaic);
    }
    if frame.screen_windowed_sub != 0 {
        return Some(MixedOverlayComplexRejectReason::SubWindow);
    }

    let mut saw_visible_pixel = false;
    let mut saw_scanline_disabled_pixel = false;
    let mut saw_layer_window_pixel = false;
    for y in 0..8usize {
        for x in 0..8usize {
            if bg_effect_packet_index_at_local(packet, entry, x, y) == 0 {
                continue;
            }
            let dst_x = packet.inst.screen_x + x as i16;
            let dst_y = packet.inst.screen_y + y as i16;
            if dst_x < 0 || dst_y < 0 || dst_x >= 256 || dst_y >= 224 {
                continue;
            }
            let sx = dst_x as u32;
            let sy = dst_y as usize;
            if frame.screen_enabled_main != 0 && frame.screen_enabled_main & layer_bit == 0 {
                saw_scanline_disabled_pixel = true;
                continue;
            }
            if frame
                .main_tm_scanlines
                .get(sy)
                .is_some_and(|tm| tm & layer_bit == 0)
            {
                saw_scanline_disabled_pixel = true;
                continue;
            }
            if main_layer_window_masks_pixel(frame, layer, sx, sy) {
                saw_layer_window_pixel = true;
                continue;
            }
            saw_visible_pixel = true;
        }
    }

    if !saw_visible_pixel {
        if saw_scanline_disabled_pixel {
            return Some(MixedOverlayComplexRejectReason::InvisibleMain);
        }
        if saw_layer_window_pixel {
            return Some(MixedOverlayComplexRejectReason::LayerWindow);
        }
    }

    None
}

/// True when a Stable packet's baked atlas colors match the mirror palette (`cgram_rgba`) for
/// every visible pixel — i.e. the baked PNG art is already palette-correct, so it can be composited
/// as-is. Mirrors [`bg_effect_matches_live_cgram`] but reads the baked color from the atlas.
pub(super) fn stable_matches_live_cgram(
    atlas: &crate::modern_variant_atlas::ModernVariantAtlas,
    frame: &ModernFrame,
    packet: &crate::modern_variant_draw::VariantBgDrawPacket<'_>,
    entry: &crate::modern_variant_atlas::VariantAtlasEntry,
) -> bool {
    let palette_base = usize::from(packet.inst.palette) * 16;
    for y in 0..8usize {
        for x in 0..8usize {
            let index = bg_effect_packet_index_at_local(packet, entry, x, y);
            if index == 0 {
                continue;
            }
            let source_x = if packet.cell.hflip ^ entry.source_hflip {
                7 - x
            } else {
                x
            };
            let source_y = if packet.cell.vflip ^ entry.source_vflip {
                7 - y
            } else {
                y
            };
            let Some(baked) = crate::modern_variant_draw::atlas_entry_rgba(
                atlas,
                entry,
                source_x as u8,
                source_y as u8,
            ) else {
                return false;
            };
            let Some(live) = frame.cgram_rgba.get(palette_base + usize::from(index)) else {
                return false;
            };
            if baked[0..3] != live[0..3] {
                return false;
            }
        }
    }
    true
}

/// Classify a Stable (baked PNG) BG packet for the prefinal overlay. `None` means "drop it": the
/// priority-ranked base (raw-VRAM tile + mirror palette) already renders that tile exactly like the
/// classic PPU, so leaving the packet out lets the correct base pixel show through. Returns:
/// - `Stable` when the baked art is palette-correct (composite the PNG art as-is);
/// - `LiveCgram` when the baked art is palette-wrong but the cell indices can be recolored through
///   the mirror palette (the same fallback effect materials use);
/// - `None` when the packet is complex (base handles it) or its indices can't drive the mirror
///   palette (e.g. dialogue-glyph cells) — the base render is authoritative.
pub(super) fn stable_prefinal_material(
    atlas: &crate::modern_variant_atlas::ModernVariantAtlas,
    frame: &ModernFrame,
    packet: &crate::modern_variant_draw::VariantBgDrawPacket<'_>,
    entry: &crate::modern_variant_atlas::VariantAtlasEntry,
) -> Option<PrefinalBgMaterial> {
    if bg_stable_packet_reject(frame, packet, entry).is_some() {
        return None;
    }
    if stable_matches_live_cgram(atlas, frame, packet, entry) {
        return Some(PrefinalBgMaterial::Stable);
    }
    if bg_packet_can_use_live_cgram(packet, frame) {
        return Some(PrefinalBgMaterial::LiveCgram);
    }
    None
}

pub(super) fn bg_packet_prefinal_material(
    frame: &ModernFrame,
    packet: &crate::modern_variant_draw::VariantBgDrawPacket<'_>,
) -> Result<PrefinalBgMaterial, PrefinalBgMaterialRejectReason> {
    // Stable (baked PNG) BG packets are classified by `stable_prefinal_material` (which needs the
    // atlas to compare baked colors against the mirror palette); this function stays effect-only so
    // the color-math overlap callers keep their existing behavior.
    let Some((entry, effect)) = packet.draw.material_effect() else {
        return Err(PrefinalBgMaterialRejectReason::NoEffect);
    };
    if bg_effect_packet_complex_reject_reason(frame, packet, entry, effect, true).is_some() {
        return Err(PrefinalBgMaterialRejectReason::Complex);
    }
    if bg_effect_matches_live_cgram(packet.cell, packet.inst.palette, effect, frame) {
        return Ok(PrefinalBgMaterial::StaticEffect);
    }
    if bg_packet_can_use_live_cgram(packet, frame) {
        Ok(PrefinalBgMaterial::LiveCgram)
    } else {
        Err(PrefinalBgMaterialRejectReason::CgramMismatch)
    }
}

pub(super) fn other_packet_has_opaque_bg_pixel(
    packet_index: usize,
    plan: &crate::modern_variant_draw::VariantDrawPlan<'_>,
    index: &PlanPixelIndex,
    screen_x: i16,
    screen_y: i16,
) -> bool {
    for &other_index in index.bg_bucket(screen_x, screen_y) {
        let other_index = other_index as usize;
        if other_index == packet_index {
            continue;
        }
        let other_packet = crate::modern_variant_draw::VariantDrawPacket::Bg {
            packet_index: other_index,
            packet: &plan.bg[other_index],
        };
        let Some(overlap_index) = other_packet.overlap_index_at_screen(screen_x, screen_y) else {
            continue;
        };
        if overlap_index != 0 {
            return true;
        }
    }
    false
}

pub(super) fn front_sprite_packet_blocks_bg_packet(
    frame: &ModernFrame,
    packet: &crate::modern_variant_draw::VariantBgDrawPacket<'_>,
    plan: &crate::modern_variant_draw::VariantDrawPlan<'_>,
    index: &PlanPixelIndex,
    screen_x: i16,
    screen_y: i16,
) -> bool {
    let Some(bg_rank) = packet.mode1_rank(frame.mode1_bg3_priority) else {
        return true;
    };
    if frame.screen_enabled_main != 0 && frame.screen_enabled_main & 0x10 == 0 {
        return false;
    }
    if index.any_sprite_rank_none {
        // The full plan walk returns "blocked" as soon as it reaches a rankless
        // sprite packet, whatever pixel is being queried.
        return true;
    }
    for &other_index in index.sprite_bucket(screen_x, screen_y) {
        let other_index = other_index as usize;
        let other_packet = crate::modern_variant_draw::VariantDrawPacket::Sprite {
            packet_index: other_index,
            packet: &plan.sprites[other_index],
        };
        let Some(sprite_rank) = other_packet.mode1_rank(false) else {
            return true;
        };
        if sprite_rank < bg_rank {
            continue;
        }
        if other_packet
            .overlap_index_at_screen(screen_x, screen_y)
            .is_none_or(|overlap_index| overlap_index == 0)
        {
            continue;
        }
        if !sprite_packet_visible_on_main_at_pixel(frame, screen_x as u32, screen_y as usize) {
            continue;
        }
        return true;
    }
    false
}

