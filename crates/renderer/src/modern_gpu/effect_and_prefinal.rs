use super::*;

impl ModernGpuVariantEffectRenderer {
    pub(super) fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        atlas: &crate::modern_variant_atlas::ModernVariantAtlas,
        format: wgpu::TextureFormat,
    ) -> Self {
        let effect_rows = atlas.effects.len().max(1) as u32;
        let effect_lut_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("modern_variant_effect_lut"),
            size: wgpu::Extent3d {
                width: EFFECT_LUT_WIDTH,
                height: effect_rows,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let mut lut_bytes = vec![0u8; (EFFECT_LUT_WIDTH * effect_rows * 4) as usize];
        for (row, effect) in atlas.effects.iter().enumerate() {
            for (index, color) in effect
                .index_to_rgba
                .iter()
                .enumerate()
                .take(EFFECT_LUT_WIDTH as usize)
            {
                let offset = (row * EFFECT_LUT_WIDTH as usize + index) * 4;
                lut_bytes[offset..offset + 4].copy_from_slice(color);
            }
        }
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &effect_lut_texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &lut_bytes,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(EFFECT_LUT_WIDTH * 4),
                rows_per_image: None,
            },
            wgpu::Extent3d {
                width: EFFECT_LUT_WIDTH,
                height: effect_rows,
                depth_or_array_layers: 1,
            },
        );
        let effect_lut_view =
            effect_lut_texture.create_view(&wgpu::TextureViewDescriptor::default());

        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("modern_variant_effect"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Uint,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                    },
                    count: None,
                },
            ],
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("modern_variant_effect"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../modern_bg.wgsl").into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("modern_variant_effect"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });
        let instance_layout = wgpu::VertexBufferLayout {
            array_stride: INDEX_INSTANCE_STRIDE,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &[
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Uint32x2,
                    offset: 0,
                    shader_location: 0,
                },
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Sint32x2,
                    offset: 8,
                    shader_location: 1,
                },
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Uint32,
                    offset: 16,
                    shader_location: 2,
                },
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Uint32,
                    offset: 20,
                    shader_location: 3,
                },
            ],
        };
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("modern_variant_effect"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_effect"),
                buffers: &[instance_layout],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_effect"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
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
        });

        Self {
            pipeline,
            bind_group_layout,
            effect_lut_texture,
            effect_lut_view,
        }
    }

    pub(super) fn render_bg(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        bg_cells: &[ModernIndexTile],
        atlas: &crate::modern_variant_atlas::ModernVariantAtlas,
        packets: &[crate::modern_variant_draw::VariantBgDrawPacket<'_>],
        output_view: &wgpu::TextureView,
        load: wgpu::LoadOp<wgpu::Color>,
    ) {
        self.render_bg_material_group(
            device,
            queue,
            bg_cells,
            None,
            atlas,
            BgEffectMaterialGroup {
                material: EffectMaterial::StaticEffect,
                packets,
            },
            output_view,
            load,
        );
    }

    pub(super) fn render_bg_material_group(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        bg_cells: &[ModernIndexTile],
        frame: Option<&ModernFrame>,
        atlas: &crate::modern_variant_atlas::ModernVariantAtlas,
        group: BgEffectMaterialGroup<'_, '_>,
        output_view: &wgpu::TextureView,
        load: wgpu::LoadOp<wgpu::Color>,
    ) {
        let material = group.material;
        let batch = bg_effect_material_batch(atlas, group);
        match material {
            EffectMaterial::StaticEffect => self.render_bg_effect_batch(
                device,
                queue,
                bg_cells,
                &self.effect_lut_view,
                &batch,
                output_view,
                load,
                "modern_variant_effect_index_atlas",
                "modern_variant_effect",
                "modern_variant_effect_instances",
            ),
            EffectMaterial::LiveCgram => {
                let frame = frame.expect("live CGRAM BG effect rendering needs frame CGRAM");
                let (_live_lut_texture, live_lut_view) =
                    build_live_effect_lut(device, queue, frame);
                self.render_bg_effect_batch(
                    device,
                    queue,
                    bg_cells,
                    &live_lut_view,
                    &batch,
                    output_view,
                    load,
                    "modern_variant_live_cgram_index_atlas",
                    "modern_variant_live_cgram_effect",
                    "modern_variant_live_cgram_effect_instances",
                );
            }
        }
    }

    pub(super) fn render_bg_effect_batch(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        bg_cells: &[ModernIndexTile],
        effect_lut_view: &wgpu::TextureView,
        batch: &EffectMaterialBatch,
        output_view: &wgpu::TextureView,
        load: wgpu::LoadOp<wgpu::Color>,
        index_atlas_label: &'static str,
        label: &'static str,
        instance_label: &'static str,
    ) {
        let (_index_atlas_texture, index_atlas_view) =
            build_index_atlas(device, queue, bg_cells, index_atlas_label);
        self.render_effect_instances(
            device,
            queue,
            &index_atlas_view,
            effect_lut_view,
            batch.instance_bytes(),
            batch.instance_count(),
            output_view,
            load,
            label,
            instance_label,
        );
    }

    pub(super) fn render_effect_instances(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        index_atlas_view: &wgpu::TextureView,
        effect_lut_view: &wgpu::TextureView,
        instance_bytes: &[u8],
        instance_count: u32,
        output_view: &wgpu::TextureView,
        load: wgpu::LoadOp<wgpu::Color>,
        label: &'static str,
        instance_label: &'static str,
    ) {
        debug_assert_eq!(
            instance_bytes.len() as u64,
            u64::from(instance_count) * INDEX_INSTANCE_STRIDE
        );
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(label),
            layout: &self.bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(index_atlas_view),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::TextureView(effect_lut_view),
                },
            ],
        });
        let instance_buffer = if instance_count > 0 {
            let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(instance_label),
                size: instance_bytes.len() as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            queue.write_buffer(&buffer, 0, instance_bytes);
            Some(buffer)
        } else {
            None
        };
        let mut encoder =
            device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some(label) });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some(label),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: output_view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if let Some(buffer) = &instance_buffer {
                pass.set_pipeline(&self.pipeline);
                pass.set_bind_group(0, &bind_group, &[]);
                pass.set_vertex_buffer(0, buffer.slice(..));
                pass.draw(0..6, 0..instance_count);
            }
        }
        queue.submit([encoder.finish()]);
    }

    pub(super) fn render_sprite_material_groups(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        sprite_cells: &[ModernIndexTile],
        frame: &ModernFrame,
        atlas: &crate::modern_variant_atlas::ModernVariantAtlas,
        groups: &[SpriteEffectMaterialGroup<'_, '_>],
        output_view: &wgpu::TextureView,
    ) {
        let (_index_atlas_texture, index_atlas_view) = build_index_atlas(
            device,
            queue,
            sprite_cells,
            "modern_variant_effect_sprite_index_atlas",
        );
        let mut live_lut: Option<(wgpu::Texture, wgpu::TextureView)> = None;
        for group in groups {
            let mut batch = EffectMaterialBatch::default();
            for packet in group.packets {
                let Some(material_packet) = sprite_effect_material_packet(atlas, frame, packet)
                else {
                    continue;
                };
                debug_assert_eq!(material_packet.material, group.material);
                batch.push(material_packet, EffectSurface::Sprite);
            }
            if batch.material().is_some() {
                self.render_sprite_effect_batch(
                    device,
                    queue,
                    frame,
                    &index_atlas_view,
                    &mut live_lut,
                    &batch,
                    output_view,
                );
            }
        }
    }

    pub(super) fn render_sprite_effect_batch(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &ModernFrame,
        index_atlas_view: &wgpu::TextureView,
        live_lut: &mut Option<(wgpu::Texture, wgpu::TextureView)>,
        batch: &EffectMaterialBatch,
        output_view: &wgpu::TextureView,
    ) {
        if batch.instance_count() == 0 {
            return;
        }
        debug_assert_eq!(
            batch.instance_bytes().len() as u64,
            u64::from(batch.instance_count()) * INDEX_INSTANCE_STRIDE
        );
        let material = batch
            .material()
            .expect("non-empty effect batch has material");
        let (effect_lut_view, label) = match material {
            EffectMaterial::StaticEffect => (&self.effect_lut_view, "modern_variant_effect_sprite"),
            EffectMaterial::LiveCgram => {
                let (_, view) =
                    live_lut.get_or_insert_with(|| build_live_effect_lut(device, queue, frame));
                (&*view, "modern_variant_live_cgram_sprite")
            }
        };
        self.render_effect_instances(
            device,
            queue,
            index_atlas_view,
            effect_lut_view,
            batch.instance_bytes(),
            batch.instance_count(),
            output_view,
            wgpu::LoadOp::Load,
            label,
            label,
        );
    }
}

#[derive(Default)]
pub(super) struct EffectMaterialBatch {
    pub(super) material: Option<EffectMaterial>,
    pub(super) instance_bytes: Vec<u8>,
    pub(super) instance_count: u32,
}

impl EffectMaterialBatch {
    pub(super) fn needs_flush_for(&self, material: EffectMaterial) -> bool {
        self.material.is_some_and(|current| current != material)
    }

    pub(super) fn push(&mut self, material_packet: EffectMaterialPacket, expected_surface: EffectSurface) {
        let material = material_packet.material;
        debug_assert!(!self.needs_flush_for(material));
        self.material = Some(material);
        append_effect_material_packet_instance(
            &mut self.instance_bytes,
            &mut self.instance_count,
            material_packet,
            expected_surface,
            Some(material),
        );
    }

    #[cfg(test)]
    pub(super) fn clear(&mut self) {
        self.material = None;
        self.instance_bytes.clear();
        self.instance_count = 0;
    }

    pub(super) fn material(&self) -> Option<EffectMaterial> {
        self.material
    }

    pub(super) fn instance_bytes(&self) -> &[u8] {
        &self.instance_bytes
    }

    pub(super) fn instance_count(&self) -> u32 {
        self.instance_count
    }
}

pub(super) fn sprite_effect_covers_cell(
    cell: &ModernIndexTile,
    effect: &crate::modern_variant_atlas::TileEffect,
) -> bool {
    cell.indices
        .iter()
        .copied()
        .filter(|index| *index != 0)
        .all(|index| {
            usize::from(index) < effect.colors_per_row as usize
                && usize::from(index) < effect.index_to_rgba.len()
        })
}

pub(super) fn sprite_effect_matches_live_cgram(
    cell: &ModernIndexTile,
    palette: u8,
    effect: &crate::modern_variant_atlas::TileEffect,
    frame: &ModernFrame,
) -> bool {
    let palette_base = 0x80 + usize::from(palette) * EFFECT_LUT_WIDTH as usize;
    for index in cell.indices {
        if index == 0 {
            continue;
        }
        let index = usize::from(index);
        if index >= effect.colors_per_row as usize || index >= effect.index_to_rgba.len() {
            return false;
        }
        let Some(live) = frame.cgram_rgba.get(palette_base + index) else {
            return false;
        };
        let effect_color = effect.index_to_rgba[index];
        if effect_color[0..3] != live[0..3] {
            return false;
        }
    }
    true
}

pub(super) fn sprite_packet_can_use_live_cgram(
    packet: &crate::modern_variant_draw::VariantSpriteDrawPacket<'_>,
    frame: &ModernFrame,
) -> bool {
    let palette_base = 0x80 + usize::from(packet.inst.palette) * EFFECT_LUT_WIDTH as usize;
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

pub(super) fn static_bg_effect_material_packet<'frame>(
    atlas: &'frame crate::modern_variant_atlas::ModernVariantAtlas,
    packet: &crate::modern_variant_draw::VariantBgDrawPacket<'frame>,
) -> Option<EffectMaterialPacket> {
    let (entry, effect) = packet.draw.material_effect()?;
    let effect_row = atlas.effect_row_for_effect(effect)?;
    Some(effect_material_packet(
        EffectSurface::Bg,
        EffectMaterial::StaticEffect,
        effect_row,
        EffectInstanceSource {
            cell_id: packet.inst.cell_id,
            screen_x: packet.inst.screen_x,
            screen_y: packet.inst.screen_y,
            row_mask: 0xff,
            hflip: packet.cell.hflip,
            vflip: packet.cell.vflip,
            source_hflip: entry.source_hflip,
            source_vflip: entry.source_vflip,
        },
    ))
}

pub(super) fn live_cgram_bg_effect_material_packet<'packet, 'frame>(
    packet: &'packet crate::modern_variant_draw::VariantBgDrawPacket<'frame>,
) -> Option<EffectMaterialPacket> {
    let entry = packet.draw.entry()?;
    let effect_row = u32::from(packet.inst.palette);
    Some(effect_material_packet(
        EffectSurface::Bg,
        EffectMaterial::LiveCgram,
        effect_row,
        EffectInstanceSource {
            cell_id: packet.inst.cell_id,
            screen_x: packet.inst.screen_x,
            screen_y: packet.inst.screen_y,
            row_mask: 0xff,
            hflip: packet.cell.hflip,
            vflip: packet.cell.vflip,
            source_hflip: entry.source_hflip,
            source_vflip: entry.source_vflip,
        },
    ))
}

pub(super) fn bg_effect_material_batch(
    atlas: &crate::modern_variant_atlas::ModernVariantAtlas,
    group: BgEffectMaterialGroup<'_, '_>,
) -> EffectMaterialBatch {
    let mut batch = EffectMaterialBatch::default();
    for packet in group.packets {
        let material_packet = match group.material {
            EffectMaterial::StaticEffect => static_bg_effect_material_packet(atlas, packet),
            EffectMaterial::LiveCgram => live_cgram_bg_effect_material_packet(packet),
        };
        let Some(material_packet) = material_packet else {
            continue;
        };
        debug_assert_eq!(material_packet.material, group.material);
        batch.push(material_packet, EffectSurface::Bg);
    }
    batch
}

pub(super) fn bg_effect_material_groups<'dispatch, 'frame>(
    frame: &ModernFrame,
    packets: &'dispatch [crate::modern_variant_draw::VariantBgDrawPacket<'frame>],
) -> Vec<BgEffectMaterialGroup<'dispatch, 'frame>> {
    let mut groups = Vec::new();
    let mut current_material = None;
    let mut current_start = 0;

    for (index, packet) in packets.iter().enumerate() {
        let packet_material = bg_effect_material_for_packet(frame, packet);
        match current_material {
            None => {
                current_material = Some(packet_material);
                current_start = index;
            }
            Some(material) if material == packet_material => {}
            Some(material) => {
                groups.push(EffectMaterialGroup {
                    material,
                    packets: &packets[current_start..index],
                });
                current_material = Some(packet_material);
                current_start = index;
            }
        }
    }

    if let Some(material) = current_material {
        groups.push(EffectMaterialGroup {
            material,
            packets: &packets[current_start..],
        });
    }

    groups
}

pub(super) fn sprite_effect_material_groups<'dispatch, 'frame>(
    frame: &ModernFrame,
    atlas: &crate::modern_variant_atlas::ModernVariantAtlas,
    packets: &'dispatch [crate::modern_variant_draw::VariantSpriteDrawPacket<'frame>],
) -> Vec<SpriteEffectMaterialGroup<'dispatch, 'frame>> {
    let mut groups = Vec::new();
    let mut current_material = None;
    let mut current_start = 0;

    for (index, packet) in packets.iter().enumerate() {
        let Some(material_packet) = sprite_effect_material_packet(atlas, frame, packet) else {
            continue;
        };
        match current_material {
            None => {
                current_material = Some(material_packet.material);
                current_start = index;
            }
            Some(material) if material == material_packet.material => {}
            Some(material) => {
                groups.push(EffectMaterialGroup {
                    material,
                    packets: &packets[current_start..index],
                });
                current_material = Some(material_packet.material);
                current_start = index;
            }
        }
    }

    if let Some(material) = current_material {
        groups.push(EffectMaterialGroup {
            material,
            packets: &packets[current_start..],
        });
    }

    groups
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct EffectInstanceSource {
    pub(super) cell_id: u32,
    pub(super) screen_x: i16,
    pub(super) screen_y: i16,
    pub(super) row_mask: u8,
    pub(super) hflip: bool,
    pub(super) vflip: bool,
    pub(super) source_hflip: bool,
    pub(super) source_vflip: bool,
}

pub(super) fn effect_material_packet(
    surface: EffectSurface,
    material: EffectMaterial,
    effect_row: u32,
    source: EffectInstanceSource,
) -> EffectMaterialPacket {
    EffectMaterialPacket {
        surface,
        material,
        effect_row,
        instance: EffectInstancePacket {
            cell_id: source.cell_id,
            screen_x: source.screen_x,
            screen_y: source.screen_y,
            row_mask: source.row_mask,
            hflip: source.hflip,
            vflip: source.vflip,
            source_hflip: source.source_hflip,
            source_vflip: source.source_vflip,
            effect_row,
        },
    }
}

pub(super) fn append_effect_material_packet_instance(
    out: &mut Vec<u8>,
    count: &mut u32,
    material_packet: EffectMaterialPacket,
    expected_surface: EffectSurface,
    expected_material: Option<EffectMaterial>,
) {
    debug_assert_eq!(material_packet.surface, expected_surface);
    if let Some(expected_material) = expected_material {
        debug_assert_eq!(material_packet.material, expected_material);
    }
    append_effect_instance_words(out, material_packet.instance);
    *count += 1;
}

pub(super) fn append_effect_instance_words(out: &mut Vec<u8>, packet: EffectInstancePacket) {
    let col = packet.cell_id % INDEX_GRID_COLS;
    let row = packet.cell_id / INDEX_GRID_COLS;
    out.extend_from_slice(&(col * 8).to_le_bytes());
    out.extend_from_slice(&(row * 8).to_le_bytes());
    out.extend_from_slice(&(i32::from(packet.screen_x)).to_le_bytes());
    out.extend_from_slice(&(i32::from(packet.screen_y)).to_le_bytes());
    let mut flags = u32::from(packet.row_mask) << 8;
    if packet.hflip ^ packet.source_hflip {
        flags |= 0b001;
    }
    if packet.vflip ^ packet.source_vflip {
        flags |= 0b010;
    }
    out.extend_from_slice(&flags.to_le_bytes());
    out.extend_from_slice(&packet.effect_row.to_le_bytes());
}

pub(super) fn sprite_effect_material_packet<'frame>(
    atlas: &'frame crate::modern_variant_atlas::ModernVariantAtlas,
    frame: &ModernFrame,
    packet: &crate::modern_variant_draw::VariantSpriteDrawPacket<'frame>,
) -> Option<EffectMaterialPacket> {
    let Some((entry, effect)) = packet.draw.material_effect() else {
        if !matches!(
            packet.draw,
            crate::modern_variant_atlas::VariantAtlasDraw::DynamicPalette { .. }
        ) {
            return None;
        }
        let entry = packet.draw.entry()?;
        if !sprite_packet_can_use_live_cgram(packet, frame) {
            return None;
        }
        return Some(effect_material_packet(
            EffectSurface::Sprite,
            EffectMaterial::LiveCgram,
            8 + u32::from(packet.inst.palette),
            EffectInstanceSource {
                cell_id: packet.inst.cell_id,
                screen_x: packet.inst.screen_x,
                screen_y: packet.inst.screen_y,
                row_mask: packet.inst.row_mask,
                hflip: packet.inst.hflip,
                vflip: packet.inst.vflip,
                source_hflip: entry.source_hflip,
                source_vflip: entry.source_vflip,
            },
        ));
    };
    let static_effect_row = atlas.effect_row_for_effect(effect);
    let uses_static_effect = static_effect_row.is_some_and(|_| {
        sprite_effect_covers_cell(packet.cell, effect)
            && sprite_effect_matches_live_cgram(packet.cell, packet.inst.palette, effect, frame)
    });
    let (material, effect_row) = if uses_static_effect {
        (
            EffectMaterial::StaticEffect,
            static_effect_row.expect("checked above"),
        )
    } else if sprite_packet_can_use_live_cgram(packet, frame) {
        (
            EffectMaterial::LiveCgram,
            8 + u32::from(packet.inst.palette),
        )
    } else {
        (EffectMaterial::StaticEffect, static_effect_row?)
    };
    Some(effect_material_packet(
        EffectSurface::Sprite,
        material,
        effect_row,
        EffectInstanceSource {
            cell_id: packet.inst.cell_id,
            screen_x: packet.inst.screen_x,
            screen_y: packet.inst.screen_y,
            row_mask: packet.inst.row_mask,
            hflip: packet.inst.hflip,
            vflip: packet.inst.vflip,
            source_hflip: entry.source_hflip,
            source_vflip: entry.source_vflip,
        },
    ))
}

pub(super) fn variant_tile_instance(
    entry: &crate::modern_variant_atlas::VariantAtlasEntry,
    screen_x: i16,
    screen_y: i16,
    hflip: bool,
    vflip: bool,
) -> crate::modern_frame::ModernTileInstance {
    crate::modern_frame::ModernTileInstance {
        atlas_id: 0,
        atlas_x_px: entry.rect[0] as u16,
        atlas_y_px: entry.rect[1] as u16,
        atlas_width_px: entry.rect[2] as u16,
        atlas_height_px: entry.rect[3] as u16,
        screen_width_px: 8,
        screen_height_px: 8,
        screen_x,
        screen_y,
        palette: 0,
        priority: 0,
        hflip,
        vflip,
        transparent_color_zero: true,
    }
}

pub(super) const EFFECT_LUT_WIDTH: u32 = 16;

pub(super) fn build_live_effect_lut(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    frame: &ModernFrame,
) -> (wgpu::Texture, wgpu::TextureView) {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("modern_variant_live_cgram_lut"),
        size: wgpu::Extent3d {
            width: EFFECT_LUT_WIDTH,
            height: 16,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let mut lut_bytes = Vec::with_capacity(16 * EFFECT_LUT_WIDTH as usize * 4);
    for color in &frame.cgram_rgba {
        lut_bytes.extend_from_slice(&final_live_cgram_rgba(*color, frame.scanout_brightness()));
    }
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        &lut_bytes,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(EFFECT_LUT_WIDTH * 4),
            rows_per_image: Some(16),
        },
        wgpu::Extent3d {
            width: EFFECT_LUT_WIDTH,
            height: 16,
            depth_or_array_layers: 1,
        },
    );
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    (texture, view)
}

pub(super) fn final_live_cgram_rgba(color: [u8; 4], brightness: u8) -> [u8; 4] {
    [
        expand_live_cgram_channel(color[0], brightness),
        expand_live_cgram_channel(color[1], brightness),
        expand_live_cgram_channel(color[2], brightness),
        color[3],
    ]
}

pub(super) fn expand_live_cgram_channel(component: u8, brightness: u8) -> u8 {
    crate::modern_frame::apply_master_brightness(component >> 3, brightness)
}

pub(super) fn u32s_to_le_bytes(words: &[u32]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(words.len() * 4);
    for word in words {
        bytes.extend_from_slice(&word.to_le_bytes());
    }
    bytes
}

pub(super) struct ModernGpuPrefinalOverlay {
    pub(super) pipeline: wgpu::ComputePipeline,
    pub(super) bind_group_layout: wgpu::BindGroupLayout,
}

impl ModernGpuPrefinalOverlay {
    pub(super) fn new(device: &wgpu::Device) -> Self {
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("modern_prefinal_overlay"),
            entries: &[
                storage_entry(0, false),
                storage_entry(1, true),
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("modern_prefinal_overlay"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../modern_prefinal_overlay.wgsl").into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("modern_prefinal_overlay"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("modern_prefinal_overlay"),
            layout: Some(&pipeline_layout),
            module: &shader,
            entry_point: Some("cs_main"),
            compilation_options: Default::default(),
            cache: None,
        });
        Self {
            pipeline,
            bind_group_layout,
        }
    }

    pub(super) fn render_into(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        main_buffer: &wgpu::Buffer,
        atlas: &crate::modern_variant_atlas::ModernVariantAtlas,
        frame: &ModernFrame,
        packets: &MixedVariantPrefinalPackets<'_>,
    ) {
        let (data_words, params) = modern_prefinal_overlay_data_words(atlas, frame, packets);
        let data_buffer =
            storage_buffer_with_words(device, queue, "modern_prefinal_overlay_data", &data_words);
        let params_buffer =
            uniform_buffer_with_words(device, queue, "modern_prefinal_overlay_params", &params);
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("modern_prefinal_overlay"),
            layout: &self.bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: main_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: data_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: params_buffer.as_entire_binding(),
                },
            ],
        });

        let pixel_count = u32::from(crate::modern_frame::MODERN_FRAME_WIDTH)
            * u32::from(crate::modern_frame::MODERN_FRAME_HEIGHT);
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("modern_prefinal_overlay"),
        });
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("modern_prefinal_overlay"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &bind_group, &[]);
            pass.dispatch_workgroups(pixel_count.div_ceil(64), 1, 1);
        }
        queue.submit([encoder.finish()]);
    }
}

pub(super) fn storage_entry(binding: u32, read_only: bool) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::COMPUTE,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Storage { read_only },
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

pub(super) fn storage_buffer_with_words(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    label: &str,
    words: &[u32],
) -> wgpu::Buffer {
    let bytes = u32s_to_le_bytes(if words.is_empty() { &[0] } else { words });
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: bytes.len() as u64,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    queue.write_buffer(&buffer, 0, &bytes);
    buffer
}

pub(super) fn uniform_buffer_with_words(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    label: &str,
    words: &[u32],
) -> wgpu::Buffer {
    let bytes = u32s_to_le_bytes(words);
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: bytes.len() as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    queue.write_buffer(&buffer, 0, &bytes);
    buffer
}

pub(super) fn modern_prefinal_overlay_data_words(
    atlas: &crate::modern_variant_atlas::ModernVariantAtlas,
    frame: &ModernFrame,
    packets: &MixedVariantPrefinalPackets<'_>,
) -> (Vec<u32>, [u32; 32]) {
    let mut data = Vec::new();
    let mut bg_packet_words = Vec::new();
    let mut sprite_packet_words = Vec::new();

    for bg_packet in packets.bg_material_packets() {
        let packet = &bg_packet.packet;
        let cell_offset = data.len() as u32;
        data.extend_from_slice(&modern_prefinal_overlay_bg_packet_pixels(
            atlas, frame, bg_packet,
        ));
        if let Some(rank) = packet.mode1_rank(frame.mode1_bg3_priority) {
            bg_packet_words.extend_from_slice(&[
                i32::from(packet.inst.screen_x) as u32,
                i32::from(packet.inst.screen_y) as u32,
                u32::from(rank),
                cell_offset,
                packet.layer_index as u32,
                0,
                0,
                0,
            ]);
        }
    }
    for priority in 0..=3u8 {
        for packet in packets
            .sprites
            .iter()
            .filter(|packet| packet.inst.priority == priority)
        {
            let Some(rank) = packet.mode1_rank() else {
                continue;
            };
            let cell_offset = data.len() as u32;
            data.extend_from_slice(&modern_prefinal_overlay_sprite_pixels(frame, packet));
            sprite_packet_words.extend_from_slice(&[
                i32::from(packet.inst.screen_x) as u32,
                i32::from(packet.inst.screen_y) as u32,
                u32::from(rank),
                cell_offset,
            ]);
        }
    }

    let bg_packets_offset = data.len() as u32;
    data.extend_from_slice(if bg_packet_words.is_empty() {
        &[0]
    } else {
        &bg_packet_words
    });
    let sprite_packets_offset = data.len() as u32;
    data.extend_from_slice(if sprite_packet_words.is_empty() {
        &[0]
    } else {
        &sprite_packet_words
    });
    let scroll_offset = data.len() as u32;
    data.extend_from_slice(&modern_prefinal_overlay_scroll_words(frame));
    let main_tm_offset = data.len() as u32;
    data.extend_from_slice(&modern_prefinal_overlay_main_tm_words(frame));
    let window_offset = data.len() as u32;
    data.extend_from_slice(&modern_prefinal_overlay_window_words(frame));

    let layer_params = |layer: usize| -> [u32; 4] {
        let Some(bg) = frame.bg_layers.get(layer) else {
            return [0, 0, 256, 224];
        };
        [
            u32::from(bg.scroll_x),
            u32::from(bg.scroll_y),
            u32::from(bg.wrap_w).max(256),
            u32::from(bg.wrap_h).max(224),
        ]
    };
    let p2 = layer_params(0);
    let p3 = layer_params(1);
    let p4 = layer_params(2);
    let scroll_mask = (0..3usize).fold(0u32, |mask, layer| {
        if modern_prefinal_overlay_layer_needs_scroll(frame, layer) {
            mask | (1u32 << layer)
        } else {
            mask
        }
    });

    (
        data,
        [
            u32::from(crate::modern_frame::MODERN_FRAME_WIDTH)
                * u32::from(crate::modern_frame::MODERN_FRAME_HEIGHT),
            (bg_packet_words.len() / 8) as u32,
            (sprite_packet_words.len() / 4) as u32,
            0,
            bg_packets_offset,
            sprite_packets_offset,
            scroll_offset,
            main_tm_offset,
            p2[0],
            p2[1],
            p2[2],
            p2[3],
            p3[0],
            p3[1],
            p3[2],
            p3[3],
            p4[0],
            p4[1],
            p4[2],
            p4[3],
            window_offset,
            scroll_mask,
            frame.windowsel,
            u32::from(frame.screen_enabled_main),
            u32::from(frame.screen_windowed_main),
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        ],
    )
}

pub(super) fn modern_prefinal_overlay_scroll_words(frame: &ModernFrame) -> Vec<u32> {
    let mut words = Vec::with_capacity(usize::from(crate::modern_frame::MODERN_FRAME_HEIGHT) * 8);
    for row in 0..usize::from(crate::modern_frame::MODERN_FRAME_HEIGHT) {
        let scanline = frame.bg_scroll_scanlines.get(row);
        for layer in 0..4usize {
            let base = [
                frame.bg_layers.get(layer).map_or(0, |bg| bg.scroll_x),
                frame.bg_layers.get(layer).map_or(0, |bg| bg.scroll_y),
            ];
            let scroll = scanline.map_or(base, |sl| sl[layer]);
            words.push(u32::from(scroll[0]));
            words.push(u32::from(scroll[1]));
        }
    }
    words
}

pub(super) fn modern_prefinal_overlay_main_tm_words(frame: &ModernFrame) -> Vec<u32> {
    (0..usize::from(crate::modern_frame::MODERN_FRAME_HEIGHT))
        .map(|row| u32::from(frame.main_tm_scanlines.get(row).copied().unwrap_or(0xff)))
        .collect()
}

pub(super) fn modern_prefinal_overlay_window_words(frame: &ModernFrame) -> Vec<u32> {
    let mut words = Vec::with_capacity(usize::from(crate::modern_frame::MODERN_FRAME_HEIGHT) * 4);
    for row in 0..usize::from(crate::modern_frame::MODERN_FRAME_HEIGHT) {
        words.extend(
            frame
                .window_scanlines
                .get(row)
                .copied()
                .unwrap_or([0u8; 4])
                .map(u32::from),
        );
    }
    words
}

pub(super) fn modern_prefinal_overlay_layer_needs_scroll(frame: &ModernFrame, layer: usize) -> bool {
    let Some(bg) = frame.bg_layers.get(layer) else {
        return false;
    };
    let varies = frame
        .bg_scroll_scanlines
        .iter()
        .any(|sl| sl[layer][0] != bg.scroll_x || sl[layer][1] != bg.scroll_y);
    varies || bg.scroll_x != 0 || bg.scroll_y != 0
}

pub(super) fn modern_prefinal_overlay_bg_packet_pixels(
    atlas: &crate::modern_variant_atlas::ModernVariantAtlas,
    frame: &ModernFrame,
    packet: &MixedVariantPrefinalBgPacket<'_>,
) -> [u32; 64] {
    match packet.material {
        PrefinalBgMaterial::StaticEffect => {
            modern_prefinal_overlay_static_bg_pixels(frame, &packet.packet)
        }
        PrefinalBgMaterial::LiveCgram => {
            modern_prefinal_overlay_live_bg_pixels(frame, &packet.packet)
        }
        PrefinalBgMaterial::Stable => {
            modern_prefinal_overlay_stable_bg_pixels(atlas, frame, &packet.packet)
        }
    }
}

/// Pack a Stable (baked PNG) BG packet's 8x8 pixels for the prefinal overlay: sample the
/// variant atlas at the entry rect (transparency comes from the baked alpha, index-0 → alpha 0).
pub(super) fn modern_prefinal_overlay_stable_bg_pixels(
    atlas: &crate::modern_variant_atlas::ModernVariantAtlas,
    frame: &ModernFrame,
    packet: &crate::modern_variant_draw::VariantBgDrawPacket<'_>,
) -> [u32; 64] {
    let Some(entry) = packet.draw.entry() else {
        return [0xffffffff; 64];
    };
    modern_prefinal_overlay_bg_pixels(frame, packet, |x, y| {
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
        crate::modern_variant_draw::atlas_entry_rgba(atlas, entry, source_x as u8, source_y as u8)
    })
}

pub(super) fn modern_prefinal_overlay_static_bg_pixels(
    frame: &ModernFrame,
    packet: &crate::modern_variant_draw::VariantBgDrawPacket<'_>,
) -> [u32; 64] {
    let Some((entry, effect)) = packet.draw.material_effect() else {
        return [0xffffffff; 64];
    };
    modern_prefinal_overlay_bg_pixels(frame, packet, |x, y| {
        let index = bg_effect_packet_index_at_local(packet, entry, x, y);
        if index == 0 {
            return None;
        }
        effect.index_to_rgba.get(usize::from(index)).copied()
    })
}

pub(super) fn modern_prefinal_overlay_live_bg_pixels(
    frame: &ModernFrame,
    packet: &crate::modern_variant_draw::VariantBgDrawPacket<'_>,
) -> [u32; 64] {
    let palette_base = usize::from(packet.inst.palette) * 16;
    modern_prefinal_overlay_bg_pixels(frame, packet, |x, y| {
        let index = packet.cell.indices[y * 8 + x];
        if index == 0 {
            return None;
        }
        frame
            .cgram_rgba
            .get(palette_base + usize::from(index))
            .copied()
    })
}

pub(super) fn modern_prefinal_overlay_bg_pixels(
    _frame: &ModernFrame,
    packet: &crate::modern_variant_draw::VariantBgDrawPacket<'_>,
    color_for_local: impl Fn(usize, usize) -> Option<[u8; 4]>,
) -> [u32; 64] {
    let mut pixels = [0xffffffffu32; 64];
    let Ok(math_bit) = u8::try_from(packet.layer_index) else {
        return pixels;
    };
    if math_bit >= 4 {
        return pixels;
    }
    for y in 0..8usize {
        for x in 0..8usize {
            let Some(rgba) = color_for_local(x, y) else {
                continue;
            };
            if rgba[3] == 0 {
                continue;
            }
            pixels[y * 8 + x] = pack_variant_prefinal_pixel(rgba, math_bit);
        }
    }
    pixels
}

pub(super) fn modern_prefinal_overlay_sprite_pixels(
    frame: &ModernFrame,
    packet: &crate::modern_variant_draw::VariantSpriteDrawPacket<'_>,
) -> [u32; 64] {
    let mut pixels = [0xffffffffu32; 64];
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
            if !sprite_packet_visible_on_main_at_pixel(frame, dst_x as u32, dst_y as usize) {
                continue;
            }
            let Some(rgba) = frame.cgram_rgba.get(palette_base + usize::from(index)) else {
                continue;
            };
            pixels[y * 8 + x] = pack_variant_prefinal_pixel(*rgba, math_bit);
        }
    }
    pixels
}
