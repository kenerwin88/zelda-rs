// Native NMI / vblank graphics, palette, OAM, audio, and joypad update pass.

use super::*;
use crate::game_output::{AudioSfxBank, EngineAudioCommand};

// DMA channel 0 is reused throughout the NMI handler. Most transfer sites
// program both mode and B-bus address, while the HUD upload inherits the
// channel 0 target selected by the preceding transfer.
const LINK_GRAPHICS_ASSET: usize = 57;
const DMA_MODE_ONE_REGISTER: u8 = 0;
const DMA_MODE_TWO_REGISTERS: u8 = 1;
const PPU_BBUS_OAM_DATA: u8 = 0x04;
const PPU_BBUS_VRAM_DATA_LOW: u8 = 0x18;
const PPU_BBUS_CGRAM_DATA: u8 = 0x22;

const DMA_BBUS_OFFSETS: [[u8; 4]; 8] = [
    [0, 0, 0, 0],
    [0, 1, 0, 1],
    [0, 0, 0, 0],
    [0, 0, 1, 1],
    [0, 1, 2, 3],
    [0, 1, 0, 1],
    [0, 0, 0, 0],
    [0, 0, 1, 1],
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum NmiVramCopyDirection {
    Horizontal,
    Vertical,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct NmiVramCopyPacket<'a> {
    pub(super) destination: usize,
    pub(super) direction: NmiVramCopyDirection,
    pub(super) data: &'a [u8],
}

/// Decode the packet stream consumed by `NMI_CopyPackets`.
pub(super) fn nmi_vram_copy_packets(data: &[u8]) -> Vec<NmiVramCopyPacket<'_>> {
    let mut packets = Vec::new();
    let mut pos = 0usize;
    while pos + 4 <= data.len() && read_word_from_slice(data, pos) != 0xffff {
        let destination = read_word_from_slice(data, pos) as usize;
        let vmain = data[pos + 2];
        let len = data[pos + 3] as usize;
        pos += 4;
        if pos + len > data.len() {
            break;
        }
        let direction = match vmain {
            0x80 => NmiVramCopyDirection::Horizontal,
            0x81 => NmiVramCopyDirection::Vertical,
            _ => panic!("invalid NMI packet vmain {vmain:#04x}"),
        };
        packets.push(NmiVramCopyPacket {
            destination,
            direction,
            data: &data[pos..pos + len],
        });
        pos += len;
    }
    packets
}

/// Whether `frame` matches a comma-separated frame selection (`N`, `N-M`)
/// held in `env_name`. Absent or empty env -> no match.
pub(crate) fn debug_frame_selection_env_matches(env_name: &str, frame: u32) -> bool {
    let Some(selection) = crate::debug_env::var_os(env_name) else {
        return false;
    };
    selection.to_string_lossy().split(',').any(|part| {
        let part = part.trim();
        if let Some((start, end)) = part.split_once('-') {
            return start.trim().parse::<u32>().ok().is_some_and(|start| {
                end.trim()
                    .parse::<u32>()
                    .ok()
                    .is_some_and(|end| start <= frame && frame <= end)
            });
        }
        part.parse::<u32>().ok() == Some(frame)
    })
}

impl ZeldaState {
    pub(super) fn program_dma0_ppu_target(&mut self, mode: u8, b_adr: u8) {
        self.program_dma_ppu_target(0, mode, b_adr);
    }

    fn program_dma_ppu_target(&mut self, index: usize, mode: u8, b_adr: u8) {
        let channel = &mut self.dma.channel[index];
        channel.mode = mode & 7;
        channel.b_adr = b_adr;
        channel.fixed = mode & 8 != 0;
        channel.decrement = false;
        channel.indirect = false;
        channel.from_b = false;
        channel.unused_bit = false;
    }

    /// Execute the HUD DMA using channel 0 as currently configured.
    pub(super) fn complete_hud_dma_from_persistent_channel0(
        &mut self,
        source: &[u8],
        dst_word: usize,
    ) {
        let len = HUD_TILEMAP_NMI_WORDS * 2;
        assert!(
            source.len() >= len,
            "HUD DMA source is shorter than its payload"
        );

        self.ppu.write(0x15, 0x80);
        self.ppu.write(0x16, dst_word as u8);
        self.ppu.write(0x17, (dst_word >> 8) as u8);
        {
            let channel = &mut self.dma.channel[0];
            channel.a_bank = 0x7e;
            channel.a_adr = HUD_TILE_INDICES_BUFFER as u16;
            channel.size = len as u16;
            channel.dma_active = true;
            channel.off_index = 0;
        }

        let channel = self.dma.channel[0];
        let mode = usize::from(channel.mode & 7);
        for (index, &value) in source[..len].iter().enumerate() {
            let b_adr = channel
                .b_adr
                .wrapping_add(DMA_BBUS_OFFSETS[mode][index & 3]);
            self.ppu.write(b_adr, value);
        }

        {
            let channel = &mut self.dma.channel[0];
            if !channel.fixed {
                channel.a_adr = if channel.decrement {
                    channel.a_adr.wrapping_sub(len as u16)
                } else {
                    channel.a_adr.wrapping_add(len as u16)
                };
            }
            channel.size = 0;
            channel.dma_active = false;
            channel.off_index = 0;
        }
        self.dma.dma_busy = false;
    }

    /// Run one complete vblank update pass for the current frame.
    pub(super) fn interrupt_nmi(&mut self, input: u16) {
        self.interrupt_nmi_audio_parts();

        if !self.game_state.display.nmi_update_is_latched() {
            self.latch_nmi_update();
            self.nmi_do_updates();
            self.player_update().nmi_read_joypads(input);
        }

        if self.game_state.display.nmi_thread_active {
            self.nmi_update_irqgfx();
            let stack = self.game_state.display.nmi_thread_stack_pointer;
            self.set_nmi_thread_stack_pointer(if stack != 0x1f31 { 0x1f31 } else { 0x01f2 });
        }

        self.write_ppu_registers();
        self.rehash_streamed_obj_sources();
    }

    pub(super) fn interrupt_nmi_audio_parts(&mut self) {
        self.audio
            .capture_lagless_nmi_latches(&self.game_state.system_signals);

        let music_control = self.game_state.system_signals.music_control();
        if music_control != 0 && !self.zelda_is_playing_music_track_with_bug(music_control) {
            self.retain_accepted_music_request();
            self.signals_mut().set_last_music_control(music_control);
            self.zelda_play_msu_audio_track(music_control);
            if music_control < 0xf2 {
                self.signals_mut().set_current_music_control(music_control);
            }
            self.signals_mut().set_music_control(0);
        }

        let ambient_sound_effect = self.game_state.system_signals.ambient_sound_effect();
        if ambient_sound_effect != 0 {
            self.signals_mut().save_ambient_sound_effect_as_last();
            self.zelda_emit_audio_command(EngineAudioCommand::from_sfx_port_value(
                AudioSfxBank::Ambient,
                ambient_sound_effect,
            ));
            self.signals_mut().clear_ambient_sound_effect();
        } else if self.zelda_audio_command_acknowledged(EngineAudioCommand::from_sfx_port_value(
            AudioSfxBank::Ambient,
            self.game_state.system_signals.last_ambient_sound_effect(),
        )) {
            self.zelda_emit_audio_command(EngineAudioCommand::ClearSfx {
                bank: AudioSfxBank::Ambient,
            });
        }

        self.zelda_emit_audio_command(EngineAudioCommand::from_sfx_port_value(
            AudioSfxBank::Effect1,
            self.game_state.system_signals.sound_effect_1(),
        ));
        self.zelda_emit_audio_command(EngineAudioCommand::from_sfx_port_value(
            AudioSfxBank::Effect2,
            self.game_state.system_signals.sound_effect_2(),
        ));
        self.signals_mut().clear_sound_effect_1();
        self.signals_mut().clear_sound_effect_2();
    }

    pub(super) fn nmi_do_updates(&mut self) {
        if !self.game_state.display.core_updates_are_disabled() {
            self.nmi_core_link_graphics_update();
            self.nmi_core_animated_bg_update();
        }

        if self.game_state.system_signals.should_update_hud() {
            let dst = self
                .game_state
                .display
                .message_dma_destination_address_usize();
            let hud_buf = self.message_dma_tile_indices().to_vec();
            self.complete_hud_dma_from_persistent_channel0(&hud_buf, dst);
        }

        if self.game_state.system_signals.should_update_cgram() {
            self.program_dma0_ppu_target(DMA_MODE_ONE_REGISTER, PPU_BBUS_CGRAM_DATA);
            for i in 0..0x100 {
                self.ppu.cgram[i] = read_le_u16(&self.ram, MAIN_PALETTE_BUFFER + i * 2);
            }
            self.commit_palette_provenance_cgram();
        }

        self.signals_mut().clear_hud_update_flag();
        self.signals_mut().clear_cgram_update_flag();

        let oam_buf = self.sprite_oam_shadow_buffer().to_vec();
        self.complete_oam_dma_from_source(&oam_buf);

        if self.game_state.display.has_bg_vram_load() {
            match self.game_state.display.bg_vram_load_mode {
                1 => {
                    let stripes = self.vram_upload_buffer_remaining().to_vec();
                    self.handle_stripes14_slice(&stripes);
                }
                2 => {
                    let stripes = self.tilemap_upload_stripe_buffer().to_vec();
                    self.handle_stripes14_slice(&stripes);
                }
                3 => {
                    if let Some(stripes) = self
                        .assets
                        .as_ref()
                        .and_then(|assets| assets.asset(99))
                        .map(Vec::from)
                    {
                        self.handle_stripes14_slice(&stripes);
                    }
                }
                4 => {
                    let stripes = self.secondary_stripe_upload_buffer().to_vec();
                    self.handle_stripes14_slice(&stripes);
                }
                5..=9 => {
                    let asset = 95 + self.game_state.display.bg_vram_load_mode as usize;
                    if let Some(stripes) = self
                        .assets
                        .as_ref()
                        .and_then(|assets| assets.asset(asset))
                        .map(Vec::from)
                    {
                        self.handle_stripes14_slice(&stripes);
                    }
                }
                _ => panic!(
                    "invalid nmi_load_bg_from_vram {}",
                    self.game_state.display.bg_vram_load_mode
                ),
            }
            if self.game_state.display.bg_vram_load_mode == 1 {
                self.clear_vram_upload_cursor();
            }
            self.clear_bg_vram_load_mode();
        }

        if self.game_state.display.has_pending_tilemap_update() {
            let dst = self
                .game_state
                .display
                .pending_tilemap_update_vram_destination();
            let src_data = self.pending_tilemap_update_source_data().to_vec();
            if src_data.len() >= 0x200 {
                self.copy_to_vram_slice(dst, &src_data, 0x200);
            }
            self.clear_pending_tilemap_update_destination();
        }

        if self.game_state.display.has_nmi_copy_packets_request() {
            self.nmi_copy_packets();
            self.clear_nmi_copy_packets_request();
            self.clear_core_update_disable_flag();
        }

        let nmi_subroutine_index = self.take_pending_nmi_subroutine();
        match nmi_subroutine_index {
            0 => self.nmi_upload_tilemap_do_nothing(),
            1 => self.nmi_upload_tilemap(),
            2 => self.nmi_upload_bg3_text(),
            3 => self.nmi_update_ow_scroll(),
            4 => self.nmi_update_subscreen_overlay(),
            5 => self.nmi_update_bg1_wall(),
            6 => self.nmi_tile_map_nothing(),
            7 => self.nmi_update_load_light_world_map(),
            8 => self.nmi_update_bg2_left(),
            9 => self.nmi_update_bg_char3and4(),
            10 => self.nmi_update_bg_char5and6(),
            11 => self.nmi_update_bg_char_half(),
            12 => self.nmi_upload_subscreen_overlay_latter(),
            13 => self.nmi_upload_subscreen_overlay_former(),
            14 => self.nmi_update_bg_char0(),
            15 => self.nmi_update_bg_char1(),
            16 => self.nmi_update_bg_char2(),
            17 => self.nmi_update_bg_char3(),
            18 => self.nmi_update_obj_char0(),
            19 => self.nmi_update_obj_char2(),
            20 => self.nmi_update_obj_char3(),
            21 => self.nmi_upload_dark_world_map(),
            22 => self.nmi_upload_game_over_text(),
            23 => self.nmi_update_peg_tiles(),
            24 => self.nmi_update_star_tiles(),
            _ => panic!("invalid nmi_subroutine_index {nmi_subroutine_index}"),
        }
    }

    pub(super) fn nmi_core_animated_bg_update(&mut self) {
        let src_addr = self.game_state.display.animated_tile_data_source_usize();
        let dst = self
            .game_state
            .display
            .animated_tile_vram_destination_usize();
        let data = self.animated_tile_dma_source_bytes().to_vec();
        if dst + 0x200 > self.ppu.vram.len() || data.len() < 0x400 {
            return;
        }
        self.program_dma0_ppu_target(DMA_MODE_TWO_REGISTERS, PPU_BBUS_VRAM_DATA_LOW);
        for i in 0..0x200 {
            self.ppu.vram[dst + i] = read_word_from_slice(&data, i * 2);
        }

        const ANIMATED_TILE_BUFFER_BASE: usize = 0xa680;
        if dst == 0x3c00 && src_addr >= ANIMATED_TILE_BUFFER_BASE {
            let base_off = ((src_addr - ANIMATED_TILE_BUFFER_BASE) / 32) as u16;
            self.vram_chr_source.record_tiles_from(
                dst,
                0x20,
                crate::chr_source::CHR_KIND_BG_ANIM,
                self.animated_tile_pack,
                base_off,
            );
        } else if dst != 0x3c00 {
            for t in 0..0x20usize {
                let word0 = dst + t * 16;
                if word0 + 16 <= self.ppu.vram.len() {
                    let hash =
                        crate::chr_source::chr_content_hash32(&self.ppu.vram[word0..word0 + 16]);
                    self.vram_chr_source.record_tile_content_hash(
                        dst / 16 + t,
                        crate::chr_source::CHR_KIND_BG_STREAM,
                        hash,
                    );
                }
            }
        }
    }

    pub(super) fn complete_oam_dma_from_source(&mut self, source: &[u8]) {
        assert!(
            source.len() >= self.ppu.oam.len() * 2,
            "OAM DMA source is shorter than the hardware OAM payload"
        );
        self.program_dma0_ppu_target(DMA_MODE_ONE_REGISTER, PPU_BBUS_OAM_DATA);
        for i in 0..self.ppu.oam.len() {
            self.ppu.oam[i] = read_word_from_slice(source, i * 2);
        }
    }

    pub(super) fn nmi_upload_tilemap(&mut self) {
        let Some((target, word_count)) =
            full_tilemap_nmi_vram_region(self.game_state.display.nmi_load_target_page())
        else {
            return;
        };
        if target + word_count <= self.ppu.vram.len() {
            self.program_dma0_ppu_target(DMA_MODE_TWO_REGISTERS, PPU_BBUS_VRAM_DATA_LOW);
            let buf = self.tilemap_upload_stripe_buffer().to_vec();
            for i in 0..word_count {
                self.ppu.vram[target + i] = read_word_from_slice(&buf, i * 2);
            }
        }
        self.clear_vram_upload_cursor();
        self.clear_core_update_disable_flag();
    }

    pub(super) fn nmi_upload_tilemap_do_nothing(&mut self) {}

    pub(super) fn nmi_update_ow_scroll(&mut self) {
        let data = self.nmi_vram_packet_buffer().to_vec();
        if data.len() < 2 {
            return;
        }
        self.program_dma0_ppu_target(DMA_MODE_TWO_REGISTERS, PPU_BBUS_VRAM_DATA_LOW);
        let f = read_word_from_slice(&data, 0);
        let step = if f & 0x8000 != 0 { 32 } else { 1 };
        let len = (f & 0x3fff) as usize;
        let words = len >> 1;
        let mut pos = 2usize;
        loop {
            if pos + 2 + len > data.len() {
                break;
            }
            let mut dst = read_word_from_slice(&data, pos) as usize;
            pos += 2;
            for i in 0..words {
                if dst < self.ppu.vram.len() {
                    self.ppu.vram[dst] = read_word_from_slice(&data, pos + i * 2);
                }
                dst += step;
            }
            pos += len;
            if pos + 1 >= data.len() || data[pos + 1] & 0x80 != 0 {
                break;
            }
        }
        self.clear_core_update_disable_flag();
    }

    pub(super) fn nmi_update_subscreen_overlay(&mut self) {
        let data = self.dungeon_bg2_attribute_table().to_vec();
        self.nmi_handle_arbitrary_tile_map_addr_data(&data, 0, 0x80);
    }

    pub(super) fn nmi_upload_subscreen_overlay_former(&mut self) {
        let data = self.dungeon_bg2_attribute_table().to_vec();
        self.nmi_handle_arbitrary_tile_map_addr_data(&data, 0, 0x40);
    }

    pub(super) fn nmi_upload_subscreen_overlay_latter(&mut self) {
        let data = self.dungeon_bg1_attribute_table().to_vec();
        self.nmi_handle_arbitrary_tile_map_addr_data(&data, 0x40, 0x80);
    }

    pub(super) fn nmi_handle_arbitrary_tile_map_addr_data(
        &mut self,
        src_data: &[u8],
        mut i: usize,
        i_end: usize,
    ) {
        let mut offset = 0usize;
        loop {
            let dst = self.arbitrary_tilemap_destination(i >> 1) as usize;
            if offset + 0x80 <= src_data.len() {
                self.copy_to_vram_slice(dst, &src_data[offset..], 0x80);
            }
            offset += 0x80;
            i += 2;
            if i == i_end {
                break;
            }
        }
        self.clear_core_update_disable_flag();
    }

    pub(super) fn nmi_update_bg1_wall(&mut self) {
        let target = self.game_state.display.nmi_load_target_address as usize;
        let top_buf = self.bg1_wall_top_tilemap_buffer().to_vec();
        let bottom_buf = self.bg1_wall_bottom_tilemap_buffer().to_vec();
        self.copy_to_vram_vertical_slice(target, &top_buf, 0x40);
        self.copy_to_vram_vertical_slice(target + 0x800, &bottom_buf, 0x40);
    }

    pub(super) fn nmi_tile_map_nothing(&mut self) {}

    pub(super) fn nmi_update_bg2_left(&mut self) {
        let buf = self.background_character_buffer().to_vec();
        let buf1 = self.background_character_secondary_buffer().to_vec();
        self.copy_to_vram_slice(0, &buf, 0x800);
        self.copy_to_vram_slice(0x800, &buf1, 0x800);
    }

    pub(super) fn nmi_update_bg_char3and4(&mut self) {
        let buf = self.background_character_buffer().to_vec();
        self.copy_to_vram_slice(0x2c00, &buf, 0x1000);
        if self.game_state.world.location.indoor_flag() != 0 {
            self.tag_stream_content_hash(0x2c00, 0x80);
        } else {
            self.tag_stream_generic(0x2c00, 0x80);
        }
        self.clear_core_update_disable_flag();
    }

    pub(super) fn nmi_update_bg_char5and6(&mut self) {
        let buf = self.background_character_half_buffer().to_vec();
        self.copy_to_vram_slice(0x3400, &buf, 0x1000);
        if self.game_state.world.location.indoor_flag() == 0 {
            let theme = self.game_state.world.palette_theme.aux_tile_theme_index() as u16;
            self.vram_chr_source.record_tiles(
                0x3400,
                0x80,
                crate::chr_source::CHR_KIND_BG,
                0x8000 | theme,
            );
        } else {
            self.tag_stream_content_hash(0x3400, 0x80);
        }
        self.clear_core_update_disable_flag();
    }

    pub(super) fn nmi_update_bg_char0(&mut self) {
        self.nmi_run_tile_map_update_dma(0x2000);
    }

    pub(super) fn nmi_update_bg_char1(&mut self) {
        self.nmi_run_tile_map_update_dma(0x2800);
    }

    pub(super) fn nmi_update_bg_char2(&mut self) {
        self.nmi_run_tile_map_update_dma(0x3000);
    }

    pub(super) fn nmi_update_bg_char3(&mut self) {
        self.nmi_run_tile_map_update_dma(0x3800);
    }

    /// Content-hash the non-Link OBJ CHR region (VRAM 0x4240..0x6000) so the
    /// modern asset renderer resolves live streamed sprites accurately.
    pub(super) fn rehash_streamed_obj_sources(&mut self) {
        const OBJ_START: usize = 0x4240;
        const OBJ_END: usize = 0x6000;
        self.tag_stream_content_hash(OBJ_START, (OBJ_END - OBJ_START) / 16);
    }

    pub(super) fn tag_stream_generic(&mut self, dst_word: usize, tiles: usize) {
        self.vram_chr_source
            .record_tiles(dst_word, tiles, crate::chr_source::CHR_KIND_BG, 0);
    }

    pub(super) fn tag_stream_content_hash(&mut self, dst_word: usize, tiles: usize) {
        for t in 0..tiles {
            let word0 = dst_word + t * 16;
            if word0 + 16 <= self.ppu.vram.len() {
                let hash = crate::chr_source::chr_content_hash32(&self.ppu.vram[word0..word0 + 16]);
                self.vram_chr_source.record_tile_content_hash(
                    dst_word / 16 + t,
                    crate::chr_source::CHR_KIND_BG_STREAM,
                    hash,
                );
            }
        }
    }

    pub(super) fn nmi_update_obj_char0(&mut self) {
        let buf = self.background_character_buffer().to_vec();
        self.copy_to_vram_slice(0x4400, &buf, 0x800);
        self.tag_stream_content_hash(0x4400, 0x40);
        self.clear_core_update_disable_flag();
    }

    pub(super) fn nmi_update_obj_char2(&mut self) {
        self.nmi_run_tile_map_update_dma(0x5000);
    }

    pub(super) fn nmi_update_obj_char3(&mut self) {
        self.nmi_run_tile_map_update_dma(0x5800);
    }

    pub(super) fn nmi_run_tile_map_update_dma(&mut self, dst: usize) {
        let buf = self.background_character_buffer().to_vec();
        self.copy_to_vram_slice(dst, &buf, 0x1000);
        if dst >= 0x4000 || self.game_state.world.location.indoor_flag() != 0 {
            self.tag_stream_content_hash(dst, 0x80);
        } else {
            self.tag_stream_generic(dst, 0x80);
        }
        self.clear_core_update_disable_flag();
    }

    pub(super) fn nmi_upload_dark_world_map(&mut self) {
        let data = self.tilemap_upload_stripe_buffer().to_vec();
        let mut src = 0usize;
        let mut dst = 0x810usize;
        for _ in 0..0x20 {
            self.copy_to_vram_low_slice(&data[src..], dst, 0x20);
            src += 0x20;
            dst += 0x80;
        }
    }

    pub(super) fn nmi_upload_game_over_text(&mut self) {
        let buf = self.game_over_text_tile_buffer().to_vec();
        let tail_buf = self.game_over_text_tail_tile_buffer().to_vec();
        self.copy_to_vram_slice(0x7800, &buf, 0x800);
        self.copy_to_vram_slice(0x7d00, &tail_buf, 0x600);
    }

    pub(super) fn nmi_update_peg_tiles(&mut self) {
        let buf = self.background_character_buffer().to_vec();
        self.copy_to_vram_slice(0x3d00, &buf, 0x100);
    }

    pub(super) fn nmi_update_star_tiles(&mut self) {
        let buf = self.background_character_buffer().to_vec();
        self.copy_to_vram_slice(0x3ed0, &buf, 0x40);
    }

    pub(super) fn nmi_copy_packets(&mut self) {
        let data = self.nmi_vram_packet_buffer().to_vec();
        for packet in nmi_vram_copy_packets(&data) {
            match packet.direction {
                NmiVramCopyDirection::Horizontal => {
                    self.copy_to_vram_slice(packet.destination, packet.data, packet.data.len());
                }
                NmiVramCopyDirection::Vertical => {
                    self.copy_to_vram_vertical_slice(
                        packet.destination,
                        packet.data,
                        packet.data.len(),
                    );
                }
            }
        }
    }

    pub(super) fn nmi_core_link_graphics_update(&mut self) {
        let link_pack = self
            .game_state
            .player
            .follower_link
            .link_dma_graphics_index_word()
            >> 1;

        if self.asset_raw(LINK_GRAPHICS_ASSET).is_some() {
            for (dst, source, len) in [
                (0x4100, LinkDmaSourceSlot::BodyBottom, 0x40),
                (0x4120, LinkDmaSourceSlot::HeadBottom, 0x40),
                (0x4140, LinkDmaSourceSlot::HandRight, 0x20),
                (0x4000, LinkDmaSourceSlot::BodyTop, 0x40),
                (0x4020, LinkDmaSourceSlot::HeadTop, 0x40),
                (0x4040, LinkDmaSourceSlot::HandLeft, 0x20),
            ] {
                let src_addr = self.live_link_dma_source(source);
                let base_off = (src_addr.saturating_sub(0x8000) >> 5) as u16;
                self.copy_link_tiles_to_vram(dst, src_addr, len);
                self.vram_chr_source.record_tiles_from(
                    dst,
                    (len / 2).div_ceil(16),
                    crate::chr_source::CHR_KIND_LINK,
                    link_pack,
                    base_off,
                );
            }
        }

        let copy_tagged_ram =
            |state: &mut Self, dst: usize, source: LinkDmaSourceSlot, len: usize| {
                let src_addr = state.live_link_dma_source(source);
                let base_off = crate::chr_source::CHR_LINK_SRC_RAM_FLAG | ((src_addr >> 5) as u16);
                state.copy_ram_bytes_to_vram(dst, src_addr, len);
                state.vram_chr_source.record_tiles_from(
                    dst,
                    (len / 2).div_ceil(16),
                    crate::chr_source::CHR_KIND_LINK,
                    link_pack,
                    base_off,
                );
            };

        for (dst, source, len) in [
            (0x4050, LinkDmaSourceSlot::SwordUpper, 0x40),
            (0x4070, LinkDmaSourceSlot::ShieldUpper, 0x40),
            (0x4090, LinkDmaSourceSlot::AuxUpper, 0x40),
            (0x40b0, LinkDmaSourceSlot::AnimatedTileUpper, 0x20),
            (0x40c0, LinkDmaSourceSlot::PushUpper, 0x40),
            (0x4150, LinkDmaSourceSlot::SwordLower, 0x40),
            (0x4170, LinkDmaSourceSlot::ShieldLower, 0x40),
            (0x4190, LinkDmaSourceSlot::AuxLower, 0x40),
            (0x41b0, LinkDmaSourceSlot::AnimatedTileLower, 0x20),
            (0x41c0, LinkDmaSourceSlot::PushLower, 0x40),
        ] {
            copy_tagged_ram(self, dst, source, len);
        }

        copy_tagged_ram(self, 0x4200, LinkDmaSourceSlot::HeadPointerUpper, 0x40);
        copy_tagged_ram(self, 0x4220, LinkDmaSourceSlot::BodyPointerUpper, 0x40);
        self.copy_ram_bytes_to_vram_absolute(
            0x4240,
            LINK_DMA_EXPANDED_HIGH_PLANES_START,
            LINK_DMA_EXPANDED_HIGH_PLANES_HALF_LEN,
        );

        for (dst, source) in [
            (0x4300, LinkDmaSourceSlot::HeadPointerLower),
            (0x4320, LinkDmaSourceSlot::BodyPointerLower),
        ] {
            let src_addr = self.live_link_dma_source(source);
            self.copy_ram_bytes_to_vram(dst, src_addr, 0x40);
        }
        self.copy_ram_bytes_to_vram_absolute(
            0x4340,
            LINK_DMA_EXPANDED_HIGH_PLANES_START + LINK_DMA_EXPANDED_HIGH_PLANES_HALF_LEN,
            LINK_DMA_EXPANDED_HIGH_PLANES_HALF_LEN,
        );

        if self.game_state.display.has_travel_bird_tile_upload() {
            for (dst, source) in [
                (0x40e0, LinkDmaSourceSlot::TravelBirdUpper),
                (0x41e0, LinkDmaSourceSlot::TravelBirdLower),
            ] {
                let src_addr = self.live_link_dma_source(source);
                self.copy_ram_bytes_to_vram(dst, src_addr, 0x40);
            }
        }
    }

    pub(super) fn copy_to_vram_slice(&mut self, dstv: usize, src: &[u8], len: usize) {
        if let Some(bytes) = src.get(..len) {
            self.transfer_vram_bytes(dstv, len, |_, i| bytes[i]);
        }
    }

    fn live_link_dma_source(&self, slot: LinkDmaSourceSlot) -> usize {
        usize::from(self.game_state.display.link_dma_source(slot))
    }

    pub(super) fn copy_to_vram_vertical_slice(&mut self, mut dstv: usize, src: &[u8], len: usize) {
        assert_eq!(len & 1, 0);
        self.program_dma0_ppu_target(DMA_MODE_TWO_REGISTERS, PPU_BBUS_VRAM_DATA_LOW);
        let words = len >> 1;
        for i in 0..words {
            if dstv < self.ppu.vram.len() && i * 2 + 1 < src.len() {
                self.ppu.vram[dstv] = read_word_from_slice(src, i * 2);
            }
            dstv += 32;
        }
    }

    pub(super) fn copy_to_vram_low_slice(&mut self, src: &[u8], addr: usize, num: usize) {
        self.program_dma0_ppu_target(DMA_MODE_ONE_REGISTER, PPU_BBUS_VRAM_DATA_LOW);
        for i in 0..num {
            if addr + i < self.ppu.vram.len() && i < src.len() {
                self.ppu.vram[addr + i] = (self.ppu.vram[addr + i] & !0xff) | src[i] as u16;
            }
        }
    }

    fn copy_link_tiles_to_vram(&mut self, dst_word: usize, source_addr: usize, len: usize) {
        if source_addr < 0x2000 && len <= 0x2000 - source_addr {
            self.copy_ram_bytes_to_vram_absolute(dst_word, source_addr, len);
            return;
        }
        let Some(offset) = source_addr.checked_sub(0x8000) else {
            return;
        };
        // Stage at most two tiles so the asset borrow ends before updating the PPU.
        let mut tiles = [0; 0x40];
        let Some(bytes) = self.asset_raw(LINK_GRAPHICS_ASSET)
            .and_then(|data| data.get(offset..offset + len))
        else {
            return;
        };
        tiles[..len].copy_from_slice(bytes);
        self.copy_to_vram_slice(dst_word, &tiles, len);
    }

    pub(super) fn copy_ram_bytes_to_vram(
        &mut self,
        dst_word: usize,
        source_addr: usize,
        len: usize,
    ) {
        self.copy_ram_bytes_to_vram_absolute(dst_word, source_addr, len);
    }

    pub(super) fn copy_ram_bytes_to_vram_absolute(
        &mut self,
        dst_word: usize,
        source_addr: usize,
        len: usize,
    ) {
        if len > self.ram.len().saturating_sub(source_addr) {
            return;
        }
        self.transfer_vram_bytes(dst_word, len, |state, i| state.read_wram_byte(source_addr + i));
    }

    fn transfer_vram_bytes(
        &mut self,
        dst_word: usize,
        len: usize,
        read: impl Fn(&Self, usize) -> u8,
    ) {
        if dst_word > self.ppu.vram.len() || len.div_ceil(2) > self.ppu.vram.len() - dst_word {
            return;
        }
        self.program_dma0_ppu_target(DMA_MODE_TWO_REGISTERS, PPU_BBUS_VRAM_DATA_LOW);
        for word in 0..len / 2 {
            let offset = word * 2;
            self.ppu.vram[dst_word + word] = u16::from_le_bytes([read(self, offset), read(self, offset + 1)]);
        }
        if len & 1 != 0 {
            let last = dst_word + len / 2;
            self.ppu.vram[last] = (self.ppu.vram[last] & 0xff00) | u16::from(read(self, len - 1));
        }
    }

    pub(super) fn nmi_update_irqgfx(&mut self) {
        if self.game_state.display.has_pending_polyhedral_update() {
            self.program_dma0_ppu_target(DMA_MODE_TWO_REGISTERS, PPU_BBUS_VRAM_DATA_LOW);
            let poly_buf = self.polyhedral_tile_buffer().to_vec();
            for i in 0..0x400 {
                self.ppu.vram[0x5800 + i] = read_word_from_slice(&poly_buf, i * 2);
            }
            self.clear_pending_polyhedral_update();
        }
    }

    pub(super) fn nmi_update_bg_char_half(&mut self) {
        let dst = self.game_state.display.nmi_load_target_page() as usize * 256;
        let buf = self.background_character_half_buffer().to_vec();
        self.program_dma0_ppu_target(DMA_MODE_TWO_REGISTERS, PPU_BBUS_VRAM_DATA_LOW);
        for i in 0..0x200 {
            self.ppu.vram[dst + i] = read_word_from_slice(&buf, i * 2);
        }
        if dst < 0x4000 {
            if self.game_state.world.location.indoor_flag() != 0 {
                self.tag_stream_content_hash(dst, 0x20);
            } else {
                self.tag_stream_generic(dst, 0x20);
            }
        }
    }

    pub(super) fn nmi_upload_bg3_text(&mut self) {
        let buf = self.background_character_buffer().to_vec();
        self.program_dma0_ppu_target(DMA_MODE_TWO_REGISTERS, PPU_BBUS_VRAM_DATA_LOW);
        for i in 0..0x3f0 {
            self.ppu.vram[0x7c00 + i] = read_word_from_slice(&buf, i * 2);
        }
        self.publish_bg3_vwf_glyph_runs();
        self.clear_core_update_disable_flag();
    }

    pub(super) fn nmi_update_load_light_world_map(&mut self) {
        const LIGHT_WORLD_TILEMAP_DSTS: [usize; 4] = [0, 0x20, 0x1000, 0x1020];
        if let Some(tilemap) = self.asset_raw(67).map(Vec::from) {
            self.program_dma0_ppu_target(DMA_MODE_ONE_REGISTER, PPU_BBUS_VRAM_DATA_LOW);
            let mut src = 0usize;
            for dst_base in LIGHT_WORLD_TILEMAP_DSTS {
                let mut dst = dst_base;
                for _ in 0..0x20 {
                    for i in 0..0x20 {
                        if src + i < tilemap.len() {
                            self.ppu.vram[dst + i] =
                                (self.ppu.vram[dst + i] & 0xff00) | tilemap[src + i] as u16;
                        }
                    }
                    src += 0x20;
                    dst += 0x80;
                }
            }
        }
    }

    pub(super) fn handle_stripes14_slice(&mut self, mut stripes: &[u8]) {
        while stripes.first().copied().unwrap_or(0x80) & 0x80 == 0 {
            if stripes.len() < 4 {
                return;
            }
            let vmem_addr = ((stripes[0] as u16) << 8) | stripes[1] as u16;
            let vertical = stripes[2] & 0x80 != 0;
            let is_memset = stripes[2] & 0x40 != 0;
            let len = ((((stripes[2] as u16) << 8) | stripes[3] as u16) & 0x3fff) as usize + 1;

            stripes = &stripes[4..];
            self.program_dma_ppu_target(
                1,
                if is_memset { 8 } else { DMA_MODE_TWO_REGISTERS },
                PPU_BBUS_VRAM_DATA_LOW + u8::from(is_memset),
            );

            if !vertical {
                if is_memset {
                    if stripes.len() < 2 {
                        return;
                    }
                    let value = stripes[0] as u16 | ((stripes[1] as u16) << 8);
                    for i in 0..((len + 1) >> 1) {
                        self.ppu.vram[vmem_addr as usize + i] = value;
                    }
                    stripes = &stripes[2..];
                } else {
                    if stripes.len() < len {
                        return;
                    }
                    for (i, byte) in stripes[..len].iter().enumerate() {
                        self.write_vram_byte(vmem_addr as usize * 2 + i, *byte);
                    }
                    stripes = &stripes[len..];
                }
            } else if is_memset {
                if stripes.len() < 2 {
                    return;
                }
                let value = stripes[0] as u16 | ((stripes[1] as u16) << 8);
                for i in 0..((len + 1) >> 1) {
                    self.ppu.vram[vmem_addr as usize + i * 32] = value;
                }
                stripes = &stripes[2..];
            } else {
                assert_eq!(len & 1, 0);
                let words = len >> 1;
                if stripes.len() < words * 2 {
                    return;
                }
                for i in 0..words {
                    self.ppu.vram[vmem_addr as usize + i * 32] =
                        read_word_from_slice(stripes, i * 2);
                }
                stripes = &stripes[words * 2..];
            }
        }
    }

    pub(super) fn write_ppu_registers(&mut self) {
        self.zelda_ppu_write(0x2123, self.game_state.display.bg12_window_selection);
        self.zelda_ppu_write(0x2124, self.game_state.display.bg34_window_selection);
        self.zelda_ppu_write(
            0x2125,
            self.game_state.display.object_color_window_selection,
        );
        self.zelda_ppu_write(
            0x2130,
            self.game_state
                .display
                .palette_filter
                .color_window_selection(),
        );
        self.zelda_ppu_write(
            0x2131,
            self.game_state.display.palette_filter.color_math_control(),
        );
        self.zelda_ppu_write(
            0x2132,
            self.game_state.display.palette_filter.fixed_color_red(),
        );
        self.zelda_ppu_write(
            0x2132,
            self.game_state.display.palette_filter.fixed_color_green(),
        );
        self.zelda_ppu_write(
            0x2132,
            self.game_state.display.palette_filter.fixed_color_blue(),
        );
        self.zelda_ppu_write(0x212c, self.game_state.display.main_screen_layers);
        self.zelda_ppu_write(0x212d, self.game_state.display.sub_screen_layers);
        self.zelda_ppu_write(0x212e, self.game_state.display.main_screen_window_layers);
        self.zelda_ppu_write(0x212f, self.game_state.display.sub_screen_window_layers);
        self.zelda_ppu_write(
            0x210d,
            self.game_state.display.ppu_scroll_copy.bg1_h_copy_low(),
        );
        self.zelda_ppu_write(0x210d, self.game_state.display.ppu_scroll_copy.bg1_h_high());
        self.zelda_ppu_write(
            0x210e,
            self.game_state.display.ppu_scroll_copy.bg1_v_copy_low(),
        );
        self.zelda_ppu_write(0x210e, self.game_state.display.ppu_scroll_copy.bg1_v_high());
        self.zelda_ppu_write(
            0x210f,
            self.game_state.display.ppu_scroll_copy.bg2_h_copy_low(),
        );
        self.zelda_ppu_write(0x210f, self.game_state.display.ppu_scroll_copy.bg2_h_high());
        self.zelda_ppu_write(
            0x2110,
            self.game_state.display.ppu_scroll_copy.bg2_v_copy_low(),
        );
        self.zelda_ppu_write(0x2110, self.game_state.display.ppu_scroll_copy.bg2_v_high());
        self.zelda_ppu_write(
            0x2111,
            self.game_state.display.ppu_scroll_copy.bg3_h_copy2_low(),
        );
        self.zelda_ppu_write(0x2111, self.game_state.display.ppu_scroll_copy.bg3_h_high());
        self.zelda_ppu_write(
            0x2112,
            self.game_state.display.ppu_scroll_copy.bg3_v_copy2_low(),
        );
        self.zelda_ppu_write(0x2112, self.game_state.display.ppu_scroll_copy.bg3_v_high());
        self.zelda_ppu_write(0x2100, self.game_state.display.screen_brightness);
        self.zelda_ppu_write(0x2106, self.game_state.display.mosaic_copy);
        self.zelda_ppu_write(0x2105, self.game_state.display.bg_mode);
        if self.game_state.display.bg_mode & 7 == 7 {
            self.zelda_ppu_write(0x211c, 0);
            self.zelda_ppu_write(0x211c, 0);
            self.zelda_ppu_write(0x211d, 0);
            self.zelda_ppu_write(0x211d, 0);
            self.zelda_ppu_write(
                0x211f,
                self.game_state.display.ppu_scroll_copy.mode7_center_x() as u8,
            );
            self.zelda_ppu_write(
                0x211f,
                self.game_state
                    .display
                    .ppu_scroll_copy
                    .mode7_center_x_high(),
            );
            self.zelda_ppu_write(
                0x2120,
                self.game_state.display.ppu_scroll_copy.mode7_center_y() as u8,
            );
            self.zelda_ppu_write(
                0x2120,
                self.game_state
                    .display
                    .ppu_scroll_copy
                    .mode7_center_y_high(),
            );
        }
        self.zelda_ppu_write(0x210b, 0x22);
        self.zelda_ppu_write(0x210c, 0x07);
    }

    pub(super) fn write_vram_byte(&mut self, byte_offset: usize, value: u8) {
        let word = byte_offset >> 1;
        if word >= self.ppu.vram.len() {
            return;
        }
        let current = self.ppu.vram[word];
        self.ppu.vram[word] = if byte_offset & 1 == 0 {
            (current & 0xff00) | value as u16
        } else {
            (current & 0x00ff) | ((value as u16) << 8)
        };
    }

}

#[cfg(test)]
#[path = "nmi_tests.rs"]
mod tests;

impl crate::zelda_rtl::PlayerUpdate<'_> {
    pub(super) fn nmi_read_joypads(&mut self, joypad_input: u16) {
        let reversed = joypad_input.reverse_bits();
        let r0 = reversed as u8;
        let r1 = (reversed >> 8) as u8;

        let last2_l = self.state.follower_link.joypad1l_last2();
        let filtered_joypad_l = (r0 ^ last2_l) & r0;
        self.follower_link_state_mut().set_joypad1l_last(r0);
        self.follower_link_state_mut()
            .set_filtered_joypad_l(filtered_joypad_l);
        self.follower_link_state_mut().set_joypad1l_last2(r0);

        let last2_h = self.state.follower_link.joypad1h_last2();
        let filtered_joypad_h = (r1 ^ last2_h) & r1;
        self.follower_link_state_mut().set_joypad1h_last(r1);
        self.follower_link_state_mut()
            .set_filtered_joypad_h(filtered_joypad_h);
        self.follower_link_state_mut().set_joypad1h_last2(r1);
    }
}
