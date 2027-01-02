use super::ram_byte;
use crate::game_state::constants::messaging::{
    MESSAGE_DMA_DST_ADDR, MESSAGE_DMA_TILE_BASE, MESSAGE_DMA_TILE_LIMIT, MESSAGE_DMA_TILE_SENTINEL,
};
use crate::game_state::constants::*;
use crate::game_state::native::ram_target::RamTarget;
use crate::types::{read_le_u16, write_le_u16};

#[path = "display/hud_and_hdma.rs"]
mod hud_and_hdma;
mod effect_rows;
mod uploads;
pub(crate) use uploads::{BackgroundStripes, GraphicsUpload};
pub(crate) use effect_rows::{EffectRows, WindowSpan};
#[path = "display/palette.rs"]
mod palette;
#[path = "display/bridges.rs"]
mod bridges;
pub(crate) use bridges::*;
pub(crate) use hud_and_hdma::*;
pub(crate) use palette::*;

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct DisplayState {
    pub(crate) screen_brightness: u8,
    pub(crate) nmi_update_latch: u8,
    pub(crate) core_update_disable_flag: u8,
    #[serde(rename = "pending_nmi_subroutine")]
    pub(crate) pending_graphics_upload: GraphicsUpload,
    #[serde(rename = "bg_vram_load_mode")]
    pub(crate) background_stripes: BackgroundStripes,
    pub(crate) pending_tilemap_update_destination_page: u8,
    pub(crate) pending_tilemap_update_source_offset: u16,
    pub(crate) bg_mode: u8,
    pub(crate) main_screen_layers: u8,
    pub(crate) sub_screen_layers: u8,
    pub(crate) bg12_window_selection: u8,
    pub(crate) bg34_window_selection: u8,
    pub(crate) object_color_window_selection: u8,
    pub(crate) main_screen_window_layers: u8,
    pub(crate) sub_screen_window_layers: u8,
    pub(crate) nmi_copy_packets_request: u8,
    pub(crate) pending_polyhedral_update: u8,
    pub(crate) chr_halfslot_request: u8,
    pub(crate) nmi_thread_active: bool,
    pub(crate) nmi_thread_stack_pointer: u16,
    pub(crate) irq_control_flag: u8,
    pub(crate) vertical_irq_trigger: u8,
    pub(crate) crystal_rotation_counter: u8,
    pub(crate) sprite_dma_head_pointer: u8,
    pub(crate) sprite_dma_body_pointer: u8,
    pub(crate) hdma_enable_mask: u8,
    pub(crate) mosaic_copy: u8,
    pub(crate) mosaic_level: u8,
    pub(crate) mosaic_target_level: u8,
    pub(crate) mosaic_direction: u8,
    pub(crate) nmi_load_target_address: u16,
    pub(crate) vram_upload_cursor: u16,
    pub(crate) incremental_vram_upload_counter: u8,
    pub(crate) link_dma_sources: LinkDmaSources,
    pub(crate) bg_tile_animation_countdown: u16,
    pub(crate) message_dma_destination_address: u16,
    pub(crate) message_dma_tile_base: u16,
    pub(crate) message_dma_tile_limit: u16,
    pub(crate) message_dma_tile_sentinel: u16,
    pub(crate) travel_bird_tile_offset: u8,
    pub(crate) animated_tile_data_source_address: u16,
    pub(crate) animated_tile_vram_destination_address: u16,
    pub(crate) attract_vram_destination_address: u16,
    pub(crate) palette_buffer: PaletteBufferState,
    pub(crate) palette_filter: PaletteFilterState,
    pub(crate) trinexx_palette: TrinexxPaletteState,
    pub(crate) hud_runtime: HudRuntimeState,
    pub(crate) hud_tilemap: HudTilemapState,
    pub(crate) hud_inventory_order: HudInventoryOrderState,
    pub(crate) water_hdma_window: WaterHdmaWindowState,
    pub(crate) overworld_palette_backup: OverworldPaletteBackupState,
    pub(crate) ppu_scroll_copy: PpuScrollCopyState,
    pub(crate) spotlight_hdma: SpotlightHdmaState,
    pub(crate) effect_rows: EffectRows,
    #[serde(skip)]
    pub(crate) palette_provenance: PaletteProvenance,
}

impl DisplayState {
    wram_fields! {
        ram;
        native {
            effect_rows: EffectRows::load_from_ram(ram),
            trinexx_palette: TrinexxPaletteState::load_from_ram(ram),
            hud_inventory_order: HudInventoryOrderState::load_from_ram(ram),
            overworld_palette_backup: OverworldPaletteBackupState::load_from_ram(ram),
            palette_provenance: PaletteProvenance::default(),
        }
        mirrors {
            screen_brightness: ram_byte(ram, INIDISP_COPY),
            nmi_update_latch: ram_byte(ram, NMI_BOOLEAN),
            core_update_disable_flag: ram_byte(ram, NMI_DISABLE_CORE_UPDATES),
            pending_graphics_upload: ram_byte(ram, NMI_SUBROUTINE_INDEX).into(),
            background_stripes: ram_byte(ram, NMI_LOAD_BG_FROM_VRAM).into(),
            pending_tilemap_update_destination_page: ram_byte(ram, NMI_UPDATE_TILEMAP_DST),
            pending_tilemap_update_source_offset: read_le_u16(ram, NMI_UPDATE_TILEMAP_SRC),
            bg_mode: ram_byte(ram, BGMODE_COPY),
            main_screen_layers: ram_byte(ram, TM_COPY),
            sub_screen_layers: ram_byte(ram, TS_COPY),
            bg12_window_selection: ram_byte(ram, W12SEL_COPY),
            bg34_window_selection: ram_byte(ram, W34SEL_COPY),
            object_color_window_selection: ram_byte(ram, WOBJSEL_COPY),
            main_screen_window_layers: ram_byte(ram, TMW_COPY),
            sub_screen_window_layers: ram_byte(ram, TSW_COPY),
            nmi_copy_packets_request: ram_byte(ram, NMI_COPY_PACKETS_FLAG),
            pending_polyhedral_update: ram_byte(ram, NMI_FLAG_UPDATE_POLYHEDRAL),
            chr_halfslot_request: ram_byte(ram, LOAD_CHR_HALFSLOT_EVEN_ODD),
            nmi_thread_active: ram_byte(ram, NMI_THREAD_ACTIVE) != 0,
            nmi_thread_stack_pointer: read_le_u16(ram, POLY_THREAD_STACK),
            irq_control_flag: ram_byte(ram, IRQ_FLAG),
            vertical_irq_trigger: ram_byte(ram, VIRQ_TRIGGER),
            crystal_rotation_counter: ram_byte(ram, CRYSTAL_ROTATION_COUNTER),
            sprite_dma_head_pointer: ram_byte(ram, DMA_HEAD_POINTER),
            sprite_dma_body_pointer: ram_byte(ram, DMA_BODY_POINTER),
            hdma_enable_mask: ram_byte(ram, HDMAEN_COPY),
            mosaic_copy: ram_byte(ram, MOSAIC_COPY),
            mosaic_level: ram_byte(ram, MOSAIC_LEVEL),
            mosaic_target_level: ram_byte(ram, MOSAIC_TARGET_LEVEL),
            mosaic_direction: ram_byte(ram, MOSAIC_INC_OR_DEC),
            nmi_load_target_address: read_le_u16(ram, NMI_LOAD_TARGET_ADDR),
            vram_upload_cursor: read_le_u16(ram, VRAM_UPLOAD_OFFSET),
            incremental_vram_upload_counter: ram_byte(ram, INCREMENTAL_COUNTER_FOR_VRAM),
            link_dma_sources: LinkDmaSources::load_from_ram(ram),
            bg_tile_animation_countdown: read_le_u16(ram, BG_TILE_ANIMATION_COUNTDOWN),
            message_dma_destination_address: read_le_u16(ram, MESSAGE_DMA_DST_ADDR),
            message_dma_tile_base: read_le_u16(ram, MESSAGE_DMA_TILE_BASE),
            message_dma_tile_limit: read_le_u16(ram, MESSAGE_DMA_TILE_LIMIT),
            message_dma_tile_sentinel: read_le_u16(ram, MESSAGE_DMA_TILE_SENTINEL),
            travel_bird_tile_offset: ram_byte(ram, FLAG_TRAVEL_BIRD),
            animated_tile_data_source_address: read_le_u16(ram, ANIMATED_TILE_DATA_SRC),
            animated_tile_vram_destination_address: read_le_u16(ram, ANIMATED_TILE_VRAM_ADDR),
            attract_vram_destination_address: read_le_u16(ram, ATTRACT_VRAM_DST),
            palette_buffer: PaletteBufferState::load_from_ram(ram),
            palette_filter: PaletteFilterState::load_from_ram(ram),
            hud_runtime: HudRuntimeState::load_from_ram(ram),
            hud_tilemap: HudTilemapState::load_from_ram(ram),
            water_hdma_window: WaterHdmaWindowState::load_from_ram(ram),
            ppu_scroll_copy: PpuScrollCopyState::load_from_ram(ram),
            spotlight_hdma: SpotlightHdmaState::load_from_ram(ram),
        }
    }

    #[track_caller]
    pub(crate) fn write_core_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_byte(INIDISP_COPY, self.screen_brightness);
        crate::types::ww_check(
            NMI_BOOLEAN,
            1,
            "display-core-projection",
            self.nmi_update_latch.into(),
        );
        ram.write_byte(NMI_BOOLEAN, self.nmi_update_latch);
        ram.write_byte(NMI_DISABLE_CORE_UPDATES, self.core_update_disable_flag);
        ram.write_byte(NMI_SUBROUTINE_INDEX, self.pending_graphics_upload.into());
        ram.write_byte(NMI_LOAD_BG_FROM_VRAM, self.background_stripes.into());
        ram.write_byte(
            NMI_UPDATE_TILEMAP_DST,
            self.pending_tilemap_update_destination_page,
        );
        ram.write_word(
            NMI_UPDATE_TILEMAP_SRC,
            self.pending_tilemap_update_source_offset,
        );
        ram.write_byte(BGMODE_COPY, self.bg_mode);
        ram.write_byte(TM_COPY, self.main_screen_layers);
        ram.write_byte(TS_COPY, self.sub_screen_layers);
        ram.write_byte(W12SEL_COPY, self.bg12_window_selection);
        ram.write_byte(W34SEL_COPY, self.bg34_window_selection);
        ram.write_byte(WOBJSEL_COPY, self.object_color_window_selection);
        ram.write_byte(TMW_COPY, self.main_screen_window_layers);
        ram.write_byte(TSW_COPY, self.sub_screen_window_layers);
        ram.write_byte(NMI_COPY_PACKETS_FLAG, self.nmi_copy_packets_request);
        ram.write_byte(NMI_FLAG_UPDATE_POLYHEDRAL, self.pending_polyhedral_update);
        ram.write_byte(LOAD_CHR_HALFSLOT_EVEN_ODD, self.chr_halfslot_request);
        ram.write_byte(NMI_THREAD_ACTIVE, u8::from(self.nmi_thread_active));
        ram.write_word(POLY_THREAD_STACK, self.nmi_thread_stack_pointer);
        ram.write_byte(IRQ_FLAG, self.irq_control_flag);
        ram.write_byte(VIRQ_TRIGGER, self.vertical_irq_trigger);
        ram.write_byte(CRYSTAL_ROTATION_COUNTER, self.crystal_rotation_counter);
        ram.write_byte(DMA_HEAD_POINTER, self.sprite_dma_head_pointer);
        ram.write_byte(DMA_BODY_POINTER, self.sprite_dma_body_pointer);
        ram.write_byte(HDMAEN_COPY, self.hdma_enable_mask);
        ram.write_byte(MOSAIC_COPY, self.mosaic_copy);
        ram.write_byte(MOSAIC_LEVEL, self.mosaic_level);
        ram.write_byte(MOSAIC_TARGET_LEVEL, self.mosaic_target_level);
        ram.write_byte(MOSAIC_INC_OR_DEC, self.mosaic_direction);
        ram.write_word(NMI_LOAD_TARGET_ADDR, self.nmi_load_target_address);
        // NOTE: VRAM_UPLOAD_OFFSET (0x1000) is intentionally NOT projected here.
        // The cursor field is kept RAM-coherent at every mutation (set_vram_upload_cursor /
        // advance_vram_upload_cursor_by all write ram.read_byte(0x1000) directly), so this bulk
        // projection is redundant. It is also harmful: 0x1000 is mode-reused as word 0 of the
        // tilemap upload buffer during room draw (write_vram_upload_tilemap_word), and
        // re-stamping the stale cursor (0) here clobbered that data before upload_tilemap_now
        // read it — diverging VRAM word 0 of every tilemap quadrant vs the reference clone.
        ram.write_byte(
            INCREMENTAL_COUNTER_FOR_VRAM,
            self.incremental_vram_upload_counter,
        );
        self.link_dma_sources.write_to_ram(ram);
        ram.write_word(
            BG_TILE_ANIMATION_COUNTDOWN,
            self.bg_tile_animation_countdown,
        );
        ram.write_word(MESSAGE_DMA_DST_ADDR, self.message_dma_destination_address);
        ram.write_word(MESSAGE_DMA_TILE_BASE, self.message_dma_tile_base);
        ram.write_word(MESSAGE_DMA_TILE_LIMIT, self.message_dma_tile_limit);
        ram.write_word(MESSAGE_DMA_TILE_SENTINEL, self.message_dma_tile_sentinel);
        ram.write_byte(FLAG_TRAVEL_BIRD, self.travel_bird_tile_offset);
        ram.write_word(
            ANIMATED_TILE_DATA_SRC,
            self.animated_tile_data_source_address,
        );
        ram.write_word(
            ANIMATED_TILE_VRAM_ADDR,
            self.animated_tile_vram_destination_address,
        );
        // ATTRACT_VRAM_DST (0x30) overlaps LINK_Y/X_VELOCITY (0x30/0x31) during gameplay.
        // It is written only by the attract VRAM-upload bridge (targeted set_address/etc.);
        // bulk-projecting it here clobbers Link's velocity to 0 every frame.
    }

    pub(super) fn owned_core_ram_state_for_coherence(&self, ram: &[u8]) -> Self {
        let mut ram_state = Self::load_from_ram(ram);

        // Core fields below are passive mirrors or mode-reused RAM. They are still kept
        // in DisplayState for readers and targeted bridges, but the frame-wide display
        // coherence check must not treat their live RAM bytes as display-owned.
        //
        // Targeted bridge methods keep these exact when display owns a mutation; this
        // normalization applies only to the broad frame-entry/frame-exit core check.
        ram_state.vram_upload_cursor = self.vram_upload_cursor;
        ram_state.attract_vram_destination_address = self.attract_vram_destination_address;

        ram_state
    }

    pub(crate) fn debug_assert_core_matches_ram(&self, ram: &[u8]) {
        let ram_state = self.owned_core_ram_state_for_coherence(ram);
        debug_assert_eq!(self.screen_brightness, ram_state.screen_brightness);
        debug_assert_eq!(self.nmi_update_latch, ram_state.nmi_update_latch);
        debug_assert_eq!(
            self.core_update_disable_flag,
            ram_state.core_update_disable_flag
        );
        debug_assert_eq!(
            self.pending_graphics_upload,
            ram_state.pending_graphics_upload
        );
        debug_assert_eq!(self.background_stripes, ram_state.background_stripes);
        debug_assert_eq!(
            self.pending_tilemap_update_destination_page,
            ram_state.pending_tilemap_update_destination_page
        );
        debug_assert_eq!(
            self.pending_tilemap_update_source_offset,
            ram_state.pending_tilemap_update_source_offset
        );
        debug_assert_eq!(self.bg_mode, ram_state.bg_mode);
        debug_assert_eq!(self.main_screen_layers, ram_state.main_screen_layers);
        debug_assert_eq!(self.sub_screen_layers, ram_state.sub_screen_layers);
        debug_assert_eq!(self.bg12_window_selection, ram_state.bg12_window_selection);
        debug_assert_eq!(self.bg34_window_selection, ram_state.bg34_window_selection);
        debug_assert_eq!(
            self.object_color_window_selection,
            ram_state.object_color_window_selection
        );
        debug_assert_eq!(
            self.main_screen_window_layers,
            ram_state.main_screen_window_layers
        );
        debug_assert_eq!(
            self.sub_screen_window_layers,
            ram_state.sub_screen_window_layers
        );
        debug_assert_eq!(
            self.nmi_copy_packets_request,
            ram_state.nmi_copy_packets_request
        );
        debug_assert_eq!(
            self.pending_polyhedral_update,
            ram_state.pending_polyhedral_update
        );
        debug_assert_eq!(self.chr_halfslot_request, ram_state.chr_halfslot_request);
        debug_assert_eq!(self.nmi_thread_active, ram_state.nmi_thread_active);
        debug_assert_eq!(
            self.nmi_thread_stack_pointer,
            ram_state.nmi_thread_stack_pointer
        );
        debug_assert_eq!(self.irq_control_flag, ram_state.irq_control_flag);
        debug_assert_eq!(self.vertical_irq_trigger, ram_state.vertical_irq_trigger);
        debug_assert_eq!(
            self.crystal_rotation_counter,
            ram_state.crystal_rotation_counter
        );
        debug_assert_eq!(
            self.sprite_dma_head_pointer,
            ram_state.sprite_dma_head_pointer
        );
        debug_assert_eq!(
            self.sprite_dma_body_pointer,
            ram_state.sprite_dma_body_pointer
        );
        debug_assert_eq!(self.hdma_enable_mask, ram_state.hdma_enable_mask);
        debug_assert_eq!(self.mosaic_copy, ram_state.mosaic_copy);
        debug_assert_eq!(self.mosaic_level, ram_state.mosaic_level);
        debug_assert_eq!(self.mosaic_target_level, ram_state.mosaic_target_level);
        debug_assert_eq!(self.mosaic_direction, ram_state.mosaic_direction);
        debug_assert_eq!(
            self.nmi_load_target_address,
            ram_state.nmi_load_target_address
        );
        debug_assert_eq!(self.vram_upload_cursor, ram_state.vram_upload_cursor);
        debug_assert_eq!(
            self.incremental_vram_upload_counter,
            ram_state.incremental_vram_upload_counter
        );
        debug_assert_eq!(self.link_dma_sources, ram_state.link_dma_sources);
        debug_assert_eq!(
            self.bg_tile_animation_countdown,
            ram_state.bg_tile_animation_countdown
        );
        debug_assert_eq!(
            self.message_dma_destination_address,
            ram_state.message_dma_destination_address
        );
        debug_assert_eq!(self.message_dma_tile_base, ram_state.message_dma_tile_base);
        debug_assert_eq!(
            self.message_dma_tile_limit,
            ram_state.message_dma_tile_limit
        );
        debug_assert_eq!(
            self.message_dma_tile_sentinel,
            ram_state.message_dma_tile_sentinel
        );
        debug_assert_eq!(
            self.travel_bird_tile_offset,
            ram_state.travel_bird_tile_offset
        );
        debug_assert_eq!(
            self.animated_tile_data_source_address,
            ram_state.animated_tile_data_source_address
        );
        debug_assert_eq!(
            self.animated_tile_vram_destination_address,
            ram_state.animated_tile_vram_destination_address
        );
        debug_assert_eq!(
            self.attract_vram_destination_address,
            ram_state.attract_vram_destination_address
        );
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        self.write_core_to_ram(ram);
        self.palette_buffer.write_to_ram(ram);
        self.palette_filter.write_to_ram(ram);
        self.trinexx_palette.write_to_ram(ram);
        self.hud_runtime.write_to_ram(ram);
        self.hud_tilemap.write_to_ram(ram);
        self.hud_inventory_order.write_to_ram(ram);
        self.water_hdma_window.write_to_ram(ram);
        self.overworld_palette_backup.write_to_ram(ram);
        self.ppu_scroll_copy.write_to_ram(ram);
        self.spotlight_hdma.write_to_ram(ram);
        self.effect_rows.write_to_ram(ram);
    }

    pub(crate) fn nmi_update_is_latched(&self) -> bool {
        self.nmi_update_latch != 0
    }

    pub(crate) fn core_updates_are_disabled(&self) -> bool {
        self.core_update_disable_flag != 0
    }

    pub(crate) fn has_background_stripes(&self) -> bool {
        self.background_stripes != BackgroundStripes::Idle
    }

    pub(crate) fn screen_brightness(&self) -> u8 {
        self.screen_brightness
    }

    pub(crate) fn set_screen_brightness(&mut self, value: u8) {
        self.screen_brightness = value;
    }

    pub(crate) fn increment_screen_brightness(&mut self) -> u8 {
        self.screen_brightness = self.screen_brightness.wrapping_add(1);
        self.screen_brightness
    }

    pub(crate) fn decrement_screen_brightness(&mut self) -> u8 {
        self.screen_brightness = self.screen_brightness.wrapping_sub(1);
        self.screen_brightness
    }

    pub(crate) fn latch_nmi_update(&mut self) {
        self.nmi_update_latch = 1;
    }

    pub(crate) fn clear_nmi_update_latch(&mut self) {
        self.nmi_update_latch = 0;
    }

    pub(crate) fn set_core_update_disable_flag(&mut self, value: u8) {
        self.core_update_disable_flag = value;
    }

    pub(crate) fn set_core_update_disable_flag_word(&mut self, value: u16) {
        self.core_update_disable_flag = value as u8;
    }

    pub(crate) fn clear_core_update_disable_flag(&mut self) {
        self.core_update_disable_flag = 0;
    }

    pub(crate) fn increment_core_update_disable_flag(&mut self) -> u8 {
        self.core_update_disable_flag = self.core_update_disable_flag.wrapping_add(1);
        self.core_update_disable_flag
    }

    pub(crate) fn request_graphics_upload(&mut self, value: GraphicsUpload) {
        self.pending_graphics_upload = value;
    }

    pub(crate) fn clear_pending_graphics_upload(&mut self) {
        self.pending_graphics_upload = GraphicsUpload::Idle;
    }

    pub(crate) fn take_pending_graphics_upload(&mut self) -> GraphicsUpload {
        std::mem::take(&mut self.pending_graphics_upload)
    }

    pub(crate) fn request_background_stripes(&mut self, value: BackgroundStripes) {
        self.background_stripes = value;
    }

    pub(crate) fn clear_background_stripes(&mut self) {
        self.background_stripes = BackgroundStripes::Idle;
    }

    pub(crate) fn has_pending_tilemap_update(&self) -> bool {
        self.pending_tilemap_update_destination_page != 0
    }

    pub(crate) fn queue_tilemap_update(&mut self, destination_page: u8, source_offset: u16) {
        self.pending_tilemap_update_destination_page = destination_page;
        self.pending_tilemap_update_source_offset = source_offset;
    }

    pub(crate) fn clear_pending_tilemap_update_destination(&mut self) {
        self.pending_tilemap_update_destination_page = 0;
    }

    pub(crate) fn pending_tilemap_update_vram_destination(&self) -> usize {
        usize::from(self.pending_tilemap_update_destination_page) * 256
    }

    pub(crate) fn pending_tilemap_update_source_address(&self) -> usize {
        crate::game_state::constants::nmi::BG_CHAR_BUFFER
            + usize::from(self.pending_tilemap_update_source_offset)
    }

    pub(crate) fn pending_tilemap_update_source_data<'a>(&self, ram: &'a [u8]) -> &'a [u8] {
        &ram[self.pending_tilemap_update_source_address().min(ram.len())..]
    }

    pub(crate) fn layer_masks_word(&self) -> u16 {
        u16::from(self.main_screen_layers) | (u16::from(self.sub_screen_layers) << 8)
    }

    pub(crate) fn set_bg_mode(&mut self, value: u8) {
        self.bg_mode = value;
    }

    pub(crate) fn set_main_screen_layers(&mut self, value: u8) {
        self.main_screen_layers = value;
    }

    pub(crate) fn and_main_screen_layers(&mut self, value: u8) {
        self.main_screen_layers &= value;
    }

    pub(crate) fn or_main_screen_layers(&mut self, value: u8) {
        self.main_screen_layers |= value;
    }

    pub(crate) fn set_sub_screen_layers(&mut self, value: u8) {
        self.sub_screen_layers = value;
    }

    pub(crate) fn and_sub_screen_layers(&mut self, value: u8) {
        self.sub_screen_layers &= value;
    }

    pub(crate) fn or_sub_screen_layers(&mut self, value: u8) {
        self.sub_screen_layers |= value;
    }

    pub(crate) fn set_layer_masks_word(&mut self, value: u16) {
        self.main_screen_layers = value as u8;
        self.sub_screen_layers = (value >> 8) as u8;
    }

    pub(crate) fn clear_sub_screen_layers_word_alias(&mut self) {
        self.sub_screen_layers = 0;
        self.main_screen_window_layers = 0;
    }

    pub(crate) fn set_bg12_window_selection(&mut self, value: u8) {
        self.bg12_window_selection = value;
    }

    pub(crate) fn set_bg34_window_selection(&mut self, value: u8) {
        self.bg34_window_selection = value;
    }

    pub(crate) fn set_object_color_window_selection(&mut self, value: u8) {
        self.object_color_window_selection = value;
    }

    pub(crate) fn set_main_screen_window_layers(&mut self, value: u8) {
        self.main_screen_window_layers = value;
    }

    pub(crate) fn set_sub_screen_window_layers(&mut self, value: u8) {
        self.sub_screen_window_layers = value;
    }

    pub(crate) fn set_window_layer_masks(
        &mut self,
        bg12_window_selection: u8,
        bg34_window_selection: u8,
        object_color_window_selection: u8,
        main_screen_window_layers: u8,
        sub_screen_window_layers: u8,
    ) {
        self.bg12_window_selection = bg12_window_selection;
        self.bg34_window_selection = bg34_window_selection;
        self.object_color_window_selection = object_color_window_selection;
        self.main_screen_window_layers = main_screen_window_layers;
        self.sub_screen_window_layers = sub_screen_window_layers;
    }

    pub(crate) fn clear_window_layer_masks(&mut self) {
        self.set_window_layer_masks(0, 0, 0, 0, 0);
    }

    pub(crate) fn clear_window_main_sub_masks(&mut self) {
        self.main_screen_window_layers = 0;
        self.sub_screen_window_layers = 0;
    }

    pub(crate) fn set_nmi_copy_packets_request(&mut self, value: u8) {
        self.nmi_copy_packets_request = value;
    }

    pub(crate) fn request_nmi_copy_packets(&mut self) {
        self.nmi_copy_packets_request = 1;
    }

    pub(crate) fn clear_nmi_copy_packets_request(&mut self) {
        self.nmi_copy_packets_request = 0;
    }

    pub(crate) fn has_nmi_copy_packets_request(&self) -> bool {
        self.nmi_copy_packets_request != 0
    }

    pub(crate) fn has_pending_polyhedral_update(&self) -> bool {
        self.pending_polyhedral_update != 0
    }

    pub(crate) fn request_polyhedral_nmi_update(&mut self) {
        self.pending_polyhedral_update = 0xff;
    }

    pub(crate) fn clear_pending_polyhedral_update(&mut self) {
        self.pending_polyhedral_update = 0;
    }

    pub(crate) fn has_chr_halfslot_request(&self) -> bool {
        self.chr_halfslot_request != 0
    }

    pub(crate) fn set_chr_halfslot_request(&mut self, value: u8) {
        self.chr_halfslot_request = value;
    }

    pub(crate) fn clear_chr_halfslot_request(&mut self) {
        self.chr_halfslot_request = 0;
    }

    pub(crate) fn increment_chr_halfslot_request(&mut self) -> u8 {
        self.chr_halfslot_request = self.chr_halfslot_request.wrapping_add(1);
        self.chr_halfslot_request
    }

    pub(crate) fn nmi_thread_uses_poly_stack(&self) -> bool {
        self.nmi_thread_active && self.nmi_thread_stack_pointer != 0x1f31
    }

    pub(crate) fn activate_nmi_thread(&mut self) {
        self.nmi_thread_active = true;
    }

    pub(crate) fn deactivate_nmi_thread(&mut self) {
        self.nmi_thread_active = false;
    }

    pub(crate) fn set_nmi_thread_stack_pointer(&mut self, value: u16) {
        self.nmi_thread_stack_pointer = value;
    }

    pub(crate) fn has_irq_control_flag(&self) -> bool {
        self.irq_control_flag != 0
    }

    pub(crate) fn irq_control_has_vcounter_marker(&self) -> bool {
        self.irq_control_flag & 0x80 != 0
    }

    pub(crate) fn set_irq_control_flag(&mut self, value: u8) {
        self.irq_control_flag = value;
    }

    pub(crate) fn clear_irq_control_flag(&mut self) {
        self.irq_control_flag = 0;
    }

    pub(crate) fn set_vertical_irq_trigger(&mut self, value: u8) {
        self.vertical_irq_trigger = value;
    }

    pub(crate) fn advance_crystal_rotation_counter(&mut self, amount: u8) -> bool {
        let total = u16::from(self.crystal_rotation_counter).wrapping_add(u16::from(amount));
        self.crystal_rotation_counter = total as u8;
        total > 0xff
    }

    pub(crate) fn copy_watergate_spotlight_to_spotlight_upper(&mut self) -> u16 {
        let value = self.water_hdma_window.watergate_spotlight_y_upper();
        self.spotlight_hdma.set_y_upper(value);
        value
    }

    pub(crate) fn advance_watergate_window_y_radius(&mut self) -> u8 {
        self.copy_watergate_spotlight_to_spotlight_upper();
        self.spotlight_hdma.increment_window_y_buffer_byte();
        let x_radius_minus_margin =
            (self.water_hdma_window.window_x_radius() as u8).wrapping_sub(8);
        let value = self
            .spotlight_hdma
            .window_y_buffer_byte()
            .wrapping_add(x_radius_minus_margin);
        self.water_hdma_window.set_window_y_radius_byte(value);
        value
    }

    pub(crate) fn set_sprite_dma_head_pointer(&mut self, value: u8) {
        self.sprite_dma_head_pointer = value;
    }

    pub(crate) fn set_sprite_dma_body_pointer(&mut self, value: u8) {
        self.sprite_dma_body_pointer = value;
    }

    pub(crate) fn set_hdma_enable_mask(&mut self, value: u8) {
        self.hdma_enable_mask = value;
    }

    pub(crate) fn clear_hdma_enable_mask(&mut self) {
        self.set_hdma_enable_mask(0);
    }

    pub(crate) fn is_hdma_channel_enabled(&self, channel: usize) -> bool {
        self.hdma_enable_mask & (1 << channel) != 0
    }

    pub(crate) fn sprite_oam_shadow_buffer<'a>(&self, ram: &'a [u8]) -> &'a [u8] {
        &ram[OAM_BUF..]
    }

    #[cfg(test)]
    pub(crate) fn mosaic_target_level_word(&self) -> u16 {
        u16::from(self.mosaic_target_level)
    }

    pub(crate) fn set_mosaic_copy(&mut self, value: u8) {
        self.mosaic_copy = value;
    }

    pub(crate) fn set_mosaic_copy_from_level_or(&mut self, mask: u8) {
        self.mosaic_copy = self.mosaic_level | mask;
    }

    pub(crate) fn set_mosaic_level(&mut self, value: u8) {
        self.mosaic_level = value;
    }

    pub(crate) fn clear_mosaic_level(&mut self) {
        self.mosaic_level = 0;
    }

    pub(crate) fn clear_mosaic_level_word_alias(&mut self) {
        self.mosaic_level = 0;
    }

    pub(crate) fn increment_mosaic_level_by(&mut self, value: u8) -> u8 {
        self.mosaic_level = self.mosaic_level.wrapping_add(value);
        self.mosaic_level
    }

    pub(crate) fn decrement_mosaic_level_by(&mut self, value: u8) -> u8 {
        self.mosaic_level = self.mosaic_level.wrapping_sub(value);
        self.mosaic_level
    }

    pub(crate) fn set_mosaic_target_level(&mut self, value: u8) {
        self.mosaic_target_level = value;
    }

    pub(crate) fn set_mosaic_target_level_word(&mut self, value: u16) {
        self.mosaic_target_level = value as u8;
    }

    pub(crate) fn clear_mosaic_target_level(&mut self) {
        self.mosaic_target_level = 0;
    }

    pub(crate) fn clear_mosaic_target_level_word_alias(&mut self) {
        self.mosaic_target_level = 0;
    }

    pub(crate) fn set_mosaic_direction(&mut self, value: u8) {
        self.mosaic_direction = value;
    }

    pub(crate) fn clear_mosaic_direction(&mut self) {
        self.mosaic_direction = 0;
    }

    pub(crate) fn nmi_load_target_page(&self) -> u8 {
        self.nmi_load_target_address as u8
    }

    pub(crate) fn set_nmi_load_target_page(&mut self, value: u8) {
        self.nmi_load_target_address = (self.nmi_load_target_address & 0xff00) | u16::from(value);
    }

    pub(crate) fn set_nmi_load_target_address(&mut self, value: u16) {
        self.nmi_load_target_address = value;
    }

    pub(crate) fn vram_upload_cursor_usize(&self) -> usize {
        usize::from(self.vram_upload_cursor)
    }

    pub(crate) fn vram_upload_buffer_base(&self) -> usize {
        VRAM_UPLOAD_DATA
    }

    pub(crate) fn vram_upload_buffer_address(&self, offset: usize) -> usize {
        self.vram_upload_buffer_base() + offset
    }

    pub(crate) fn vram_upload_buffer_word(&self, ram: &[u8], offset: usize) -> u16 {
        let address = self.vram_upload_buffer_address(offset);
        if address + 1 < ram.len() {
            read_le_u16(ram, address)
        } else {
            0
        }
    }

    pub(crate) fn vram_upload_tilemap_word(&self, ram: &[u8], offset: usize) -> u16 {
        let address = VRAM_UPLOAD_OFFSET + offset;
        if address + 1 < ram.len() {
            read_le_u16(ram, address)
        } else {
            0
        }
    }

    pub(crate) fn vram_upload_buffer_byte(&self, ram: &[u8], offset: usize) -> u8 {
        ram.get(self.vram_upload_buffer_address(offset))
            .copied()
            .unwrap_or(0)
    }

    pub(crate) fn link_dma_source(&self, slot: LinkDmaSourceSlot) -> u16 {
        self.link_dma_sources.source(slot)
    }

    pub(crate) fn vram_upload_buffer_remaining<'a>(&self, ram: &'a [u8]) -> &'a [u8] {
        &ram[self.vram_upload_buffer_base()..]
    }

    pub(crate) fn nmi_vram_packet_buffer<'a>(&self, ram: &'a [u8]) -> &'a [u8] {
        &ram[crate::game_state::constants::nmi::VRAM_UPLOAD_TILE_BUF..]
    }

    pub(crate) fn overworld_tile_attribute_word(&self, ram: &[u8], index: usize) -> u16 {
        let address = crate::game_state::constants::nmi::OVERWORLD_TILE_ATTR_BUFFER + index * 2;
        if address + 1 < ram.len() {
            read_le_u16(ram, address)
        } else {
            0
        }
    }

    pub(crate) fn overworld_tile_upload_word(&self, ram: &[u8], index: usize) -> u16 {
        let address = crate::game_state::constants::nmi::VRAM_UPLOAD_TILE_BUF + index * 2;
        if address + 1 < ram.len() {
            read_le_u16(ram, address)
        } else {
            0
        }
    }

    pub(crate) fn tilemap_upload_stripe_buffer<'a>(&self, ram: &'a [u8]) -> &'a [u8] {
        &ram[crate::game_state::constants::nmi::TILEMAP_UPLOAD_BUFFER..]
    }

    pub(crate) fn secondary_stripe_upload_buffer<'a>(&self, ram: &'a [u8]) -> &'a [u8] {
        &ram[crate::game_state::constants::nmi::STRIPE_BUFFER_021B..]
    }

    pub(crate) fn background_character_buffer<'a>(&self, ram: &'a [u8]) -> &'a [u8] {
        &ram[crate::game_state::constants::nmi::BG_CHAR_BUFFER..]
    }

    pub(crate) fn background_character_secondary_buffer<'a>(&self, ram: &'a [u8]) -> &'a [u8] {
        &ram[crate::game_state::constants::nmi::BG_CHAR_BUFFER_1..]
    }

    pub(crate) fn background_character_half_buffer<'a>(&self, ram: &'a [u8]) -> &'a [u8] {
        &ram[crate::game_state::constants::nmi::BG_CHAR_HALF_BUFFER..]
    }

    pub(crate) fn bg1_wall_top_tilemap_buffer<'a>(&self, ram: &'a [u8]) -> &'a [u8] {
        &ram[crate::game_state::constants::nmi::BG1_WALL_TOP_BUFFER..]
    }

    pub(crate) fn bg1_wall_bottom_tilemap_buffer<'a>(&self, ram: &'a [u8]) -> &'a [u8] {
        &ram[crate::game_state::constants::nmi::BG1_WALL_BOTTOM_BUFFER..]
    }

    pub(crate) fn game_over_text_tile_buffer<'a>(&self, ram: &'a [u8]) -> &'a [u8] {
        &ram[crate::game_state::constants::nmi::GAME_OVER_TEXT_BUFFER..]
    }

    pub(crate) fn game_over_text_tail_tile_buffer<'a>(&self, ram: &'a [u8]) -> &'a [u8] {
        &ram[crate::game_state::constants::nmi::GAME_OVER_TEXT_TAIL_BUFFER..]
    }

    pub(crate) fn polyhedral_tile_buffer<'a>(&self, ram: &'a [u8]) -> &'a [u8] {
        &ram[POLYHEDRAL_BUFFER..]
    }

    pub(crate) fn arbitrary_tilemap_destination(&self, ram: &[u8], slot: usize) -> u16 {
        read_le_u16(
            ram,
            crate::game_state::constants::nmi::ARBITRARY_TILEMAP_DST_BUFFER + slot * 2,
        )
    }

    pub(crate) fn dungeon_bg2_attribute_table<'a>(&self, ram: &'a [u8]) -> &'a [u8] {
        &ram[DUNGEON_BG2_ATTR_TABLE..]
    }

    pub(crate) fn dungeon_bg1_attribute_table<'a>(&self, ram: &'a [u8]) -> &'a [u8] {
        &ram[DUNGEON_BG1_ATTR_TABLE..]
    }

    pub(crate) fn vram_dma_source_bytes<'a>(
        &self,
        ram: &'a [u8],
        source_addr: usize,
        len: usize,
    ) -> &'a [u8] {
        let start = source_addr.min(ram.len());
        let end = source_addr.saturating_add(len).min(ram.len());
        &ram[start..end]
    }

    pub(crate) fn current_vram_upload_data_address(&self) -> usize {
        self.vram_upload_buffer_address(self.vram_upload_cursor_usize())
    }

    pub(crate) fn incremental_vram_upload_counter_usize(&self) -> usize {
        usize::from(self.incremental_vram_upload_counter)
    }

    pub(crate) fn set_vram_upload_cursor(&mut self, value: u16) {
        self.vram_upload_cursor = value;
    }

    pub(crate) fn clear_vram_upload_cursor(&mut self) {
        self.vram_upload_cursor = 0;
    }

    pub(crate) fn apply_tilemap_upload_prefix_to_vram_cursor(&mut self, bytes: &[u8]) -> u16 {
        match bytes {
            [] => {}
            [lo] => {
                self.vram_upload_cursor = (self.vram_upload_cursor & 0xff00) | u16::from(*lo);
            }
            [lo, hi, ..] => {
                self.vram_upload_cursor = u16::from(*lo) | (u16::from(*hi) << 8);
            }
        }
        self.vram_upload_cursor
    }

    pub(crate) fn advance_vram_upload_cursor_by(&mut self, value: u16) -> u16 {
        self.vram_upload_cursor = self.vram_upload_cursor.wrapping_add(value);
        self.vram_upload_cursor
    }

    pub(crate) fn reset_incremental_vram_upload_counter(&mut self) {
        self.incremental_vram_upload_counter = 0;
    }

    pub(crate) fn increment_vram_upload_counter(&mut self) -> u8 {
        self.incremental_vram_upload_counter = self.incremental_vram_upload_counter.wrapping_add(1);
        self.incremental_vram_upload_counter
    }

    pub(crate) fn set_link_dma_source(&mut self, slot: LinkDmaSourceSlot, value: u16) {
        self.link_dma_sources.set_source(slot, value);
    }

    pub(crate) fn reset_bg_tile_animation_countdown(&mut self, value: u16) {
        self.bg_tile_animation_countdown = value;
    }


    pub(crate) fn set_message_dma_destination_address(&mut self, value: u16) {
        self.message_dma_destination_address = value;
    }

    pub(crate) fn set_message_dma_tile_base(&mut self, value: u16) {
        self.message_dma_tile_base = value;
    }

    pub(crate) fn set_message_dma_tile_limit(&mut self, value: u16) {
        self.message_dma_tile_limit = value;
    }

    pub(crate) fn set_message_dma_tile_sentinel(&mut self, value: u16) {
        self.message_dma_tile_sentinel = value;
    }

    pub(crate) fn message_dma_destination_address_usize(&self) -> usize {
        usize::from(self.message_dma_destination_address)
    }

    pub(crate) fn message_dma_tile_indices<'a>(&self, ram: &'a [u8]) -> &'a [u8] {
        &ram[HUD_TILE_INDICES_BUFFER..]
    }

    pub(crate) fn has_travel_bird_tile_upload(&self) -> bool {
        self.travel_bird_tile_offset != 0
    }

    pub(crate) fn set_travel_bird_tile_offset(&mut self, value: u8) {
        self.travel_bird_tile_offset = value;
    }

    pub(crate) fn animated_tile_data_source_usize(&self) -> usize {
        usize::from(self.animated_tile_data_source_address)
    }

    pub(crate) fn set_animated_tile_data_source_address(&mut self, value: u16) {
        self.animated_tile_data_source_address = value;
    }

    pub(crate) fn animated_tile_dma_source_bytes<'a>(&self, ram: &'a [u8]) -> &'a [u8] {
        &ram[self.animated_tile_data_source_usize().min(ram.len())..]
    }

    pub(crate) fn has_animated_tile_data_source(&self) -> bool {
        self.animated_tile_data_source_address != 0
    }

    pub(crate) fn animated_tile_vram_destination_usize(&self) -> usize {
        usize::from(self.animated_tile_vram_destination_address)
    }

    pub(crate) fn set_animated_tile_vram_destination_address(&mut self, value: u16) {
        self.animated_tile_vram_destination_address = value;
    }

    pub(crate) fn attract_vram_destination_high_is_clear(&self) -> bool {
        self.attract_vram_destination_address < 0x0100
    }

    pub(crate) fn attract_vram_destination_page_offset(&self) -> u8 {
        self.attract_vram_destination_address as u8
    }

    pub(crate) fn set_attract_vram_destination_address(&mut self, value: u16) {
        self.attract_vram_destination_address = value;
    }

    pub(crate) fn clear_attract_vram_destination_address(&mut self) {
        self.set_attract_vram_destination_address(0);
    }

    pub(crate) fn set_attract_vram_destination_page_offset(&mut self, value: u8) {
        self.attract_vram_destination_address =
            (self.attract_vram_destination_address & 0xff00) | u16::from(value);
    }

    pub(crate) fn decrement_attract_vram_destination_page_offset(&mut self) -> u8 {
        let next = self.attract_vram_destination_page_offset().wrapping_sub(1);
        self.set_attract_vram_destination_page_offset(next);
        next
    }

    pub(crate) fn decrement_attract_vram_destination_address(&mut self) -> u16 {
        self.attract_vram_destination_address =
            self.attract_vram_destination_address.wrapping_sub(1);
        self.attract_vram_destination_address
    }
}


// State-v2 audit: cartridge fields (including targeted/mode-gated writes)
// are covered by wram_image; recurse only to classify native children.
non_wram_hash! { DisplayState {
    wram: [
        screen_brightness, nmi_update_latch, core_update_disable_flag, pending_graphics_upload,
        background_stripes, pending_tilemap_update_destination_page,
        pending_tilemap_update_source_offset, bg_mode, main_screen_layers, sub_screen_layers,
        bg12_window_selection, bg34_window_selection, object_color_window_selection,
        main_screen_window_layers, sub_screen_window_layers, nmi_copy_packets_request,
        pending_polyhedral_update, chr_halfslot_request, nmi_thread_active,
        nmi_thread_stack_pointer, irq_control_flag, vertical_irq_trigger,
        crystal_rotation_counter, sprite_dma_head_pointer, sprite_dma_body_pointer,
        hdma_enable_mask, mosaic_copy, mosaic_level, mosaic_target_level, mosaic_direction,
        nmi_load_target_address, vram_upload_cursor, incremental_vram_upload_counter,
        bg_tile_animation_countdown, message_dma_destination_address, message_dma_tile_base,
        effect_rows, message_dma_tile_limit, message_dma_tile_sentinel, travel_bird_tile_offset,
        animated_tile_data_source_address, animated_tile_vram_destination_address,
        attract_vram_destination_address,
    ],
    children: [
        link_dma_sources, palette_buffer, palette_filter, trinexx_palette, hud_runtime,
        hud_tilemap, hud_inventory_order, water_hdma_window, overworld_palette_backup,
        ppu_scroll_copy, spotlight_hdma,
    ],
    metadata: [palette_provenance],
} }
non_wram_hash! { SpotlightHdmaState {
    wram: [
        y_lower, y_upper, window_x_center, window_state, window_radius, window_y_buffer,
    ],
    children: [],
    metadata: [],
} }
non_wram_hash! { PpuScrollCopyState {
    wram: [
        bg1_h_copy, bg1_v_copy, bg2_h_copy, bg2_v_copy, bg1_h_copy2, bg1_v_copy2, bg2_h_copy2,
        bg2_v_copy2, bg3_h_copy2, bg3_v_copy2, bg2_h_copy2_cached, bg2_v_copy2_cached,
        map_backup_bg1_h_copy2, map_backup_bg2_h_copy2, map_backup_bg1_v_copy2,
        map_backup_bg2_v_copy2, special_exit_bg2_h_copy2, special_exit_bg2_v_copy2,
        exit_bg2_h_copy2, exit_bg2_v_copy2, mode7_center_x, mode7_center_y, bg1_h_subpixel,
        bg1_v_subpixel, mapbak_tm, mapbak_ts, mapbak_main_tile_theme_index,
        mapbak_sprite_graphics_index, mapbak_aux_tile_theme_index, mapbak_bg1_x_offset,
        mapbak_bg1_y_offset, mapbak_cgwsel, mapbak_hdmaen,
    ],
    children: [],
    metadata: [],
} }
non_wram_hash! { OverworldPaletteBackupState {
    wram: [main_indoors, aux3_bg_palette_7, main_indoors_copy],
    children: [],
    metadata: [],
} }
non_wram_hash! { WaterHdmaWindowState {
    wram: [
        window_x, window_y, window_y_radius, window_x_radius, window_y_target,
        window_y_radius_alt, watergate_spotlight_y_upper, watergate_pointer,
        watergate_tilemap_pos_x2,
    ],
    children: [],
    metadata: [],
} }
non_wram_hash! { HudInventoryOrderState {
    wram: [order],
    children: [],
    metadata: [],
} }
non_wram_hash! { HudTilemapState {
    wram: [floor_changed_timer, tile_indices],
    children: [],
    metadata: [],
} }
non_wram_hash! { HudRuntimeState {
    wram: [
        super_bomb_indicator_timer, super_bomb_indicator_counter, rupee_sfx_sound_delay,
        heart_animation_active, heart_refill_countdown, heart_refill_animation_subpixel,
        flashing_circle_timer, equipment_menu_exit_state, bottle_menu_row, module_tick_counter,
    ],
    children: [],
    metadata: [],
} }
non_wram_hash! { TrinexxPaletteState {
    wram: [red_shell_delay, blue_shell_delay, red_shell_step, blue_shell_step],
    children: [],
    metadata: [],
} }
non_wram_hash! { PaletteFilterState {
    wram: [
        countdown, countdown_high, darkening_or_lightening_screen,
        darkening_or_lightening_screen_high, color_window_selection, color_math_control,
        fixed_color_red, fixed_color_green, fixed_color_blue,
    ],
    children: [],
    metadata: [],
} }
non_wram_hash! { PaletteBufferState {
    wram: [
        main, aux, overworld_backup, overworld_aux_or_main_offset, sprite_palette_0_left,
        sprite_palette_5_left, sprite_palette_6_left, main_palette_indoors, hud_palette,
        sprite_palette_6_right_indoors, overworld_aux2_bg_palettes_5_to_7_high,
        overworld_aux3_bg_palette_7_low, overworld_palette_mode,
    ],
    children: [],
    metadata: [],
} }
non_wram_hash! { LinkDmaSources {
    wram: [sources],
    children: [],
    metadata: [],
} }
