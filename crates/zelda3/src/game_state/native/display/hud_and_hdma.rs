//! HUD tilemap/runtime state, Link DMA slots, Water/Spotlight HDMA, and PPU scroll copies.

use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LinkDmaSourceSlot {
    BodyTop,
    BodyBottom,
    HeadTop,
    HeadBottom,
    HandLeft,
    HandRight,
    SwordUpper,
    SwordLower,
    ShieldUpper,
    ShieldLower,
    AuxUpper,
    AuxLower,
    PushUpper,
    PushLower,
    AnimatedTileUpper,
    AnimatedTileLower,
    HeadPointerUpper,
    HeadPointerLower,
    BodyPointerUpper,
    BodyPointerLower,
    TravelBirdUpper,
    TravelBirdLower,
}

impl LinkDmaSourceSlot {
    pub(super) fn index(self) -> usize {
        match self {
            Self::BodyTop => 0,
            Self::BodyBottom => 1,
            Self::HeadTop => 2,
            Self::HeadBottom => 3,
            Self::HandLeft => 4,
            Self::HandRight => 5,
            Self::SwordUpper => 6,
            Self::SwordLower => 7,
            Self::ShieldUpper => 8,
            Self::ShieldLower => 9,
            Self::AuxUpper => 10,
            Self::AuxLower => 11,
            Self::PushUpper => 12,
            Self::PushLower => 13,
            Self::AnimatedTileUpper => 14,
            Self::AnimatedTileLower => 15,
            Self::HeadPointerUpper => 16,
            Self::HeadPointerLower => 17,
            Self::BodyPointerUpper => 18,
            Self::BodyPointerLower => 19,
            Self::TravelBirdUpper => 20,
            Self::TravelBirdLower => 21,
        }
    }

    /// The authoritative WRAM word used by the original NMI DMA routine.
    pub(crate) fn ram_address(self) -> usize {
        match self {
            Self::BodyTop => DMA_SOURCE_ADDR_3,
            Self::BodyBottom => DMA_SOURCE_ADDR_0,
            Self::HeadTop => DMA_SOURCE_ADDR_4,
            Self::HeadBottom => DMA_SOURCE_ADDR_1,
            Self::HandLeft => DMA_SOURCE_ADDR_5,
            Self::HandRight => DMA_SOURCE_ADDR_2,
            Self::SwordUpper => DMA_SOURCE_ADDR_6,
            Self::SwordLower => DMA_SOURCE_ADDR_11,
            Self::ShieldUpper => DMA_SOURCE_ADDR_7,
            Self::ShieldLower => DMA_SOURCE_ADDR_12,
            Self::AuxUpper => DMA_SOURCE_ADDR_8,
            Self::AuxLower => DMA_SOURCE_ADDR_13,
            Self::PushUpper => DMA_SOURCE_ADDR_10,
            Self::PushLower => DMA_SOURCE_ADDR_15,
            Self::AnimatedTileUpper => DMA_SOURCE_ADDR_9,
            Self::AnimatedTileLower => DMA_SOURCE_ADDR_14,
            Self::HeadPointerUpper => DMA_SOURCE_ADDR_16,
            Self::HeadPointerLower => DMA_SOURCE_ADDR_18,
            Self::BodyPointerUpper => DMA_SOURCE_ADDR_17,
            Self::BodyPointerLower => DMA_SOURCE_ADDR_19,
            Self::TravelBirdUpper => DMA_SOURCE_ADDR_20,
            Self::TravelBirdLower => DMA_SOURCE_ADDR_21,
        }
    }
}

pub(super) const LINK_DMA_SOURCE_SLOTS: [LinkDmaSourceSlot; 22] = [
    LinkDmaSourceSlot::BodyTop,
    LinkDmaSourceSlot::BodyBottom,
    LinkDmaSourceSlot::HeadTop,
    LinkDmaSourceSlot::HeadBottom,
    LinkDmaSourceSlot::HandLeft,
    LinkDmaSourceSlot::HandRight,
    LinkDmaSourceSlot::SwordUpper,
    LinkDmaSourceSlot::SwordLower,
    LinkDmaSourceSlot::ShieldUpper,
    LinkDmaSourceSlot::ShieldLower,
    LinkDmaSourceSlot::AuxUpper,
    LinkDmaSourceSlot::AuxLower,
    LinkDmaSourceSlot::PushUpper,
    LinkDmaSourceSlot::PushLower,
    LinkDmaSourceSlot::AnimatedTileUpper,
    LinkDmaSourceSlot::AnimatedTileLower,
    LinkDmaSourceSlot::HeadPointerUpper,
    LinkDmaSourceSlot::HeadPointerLower,
    LinkDmaSourceSlot::BodyPointerUpper,
    LinkDmaSourceSlot::BodyPointerLower,
    LinkDmaSourceSlot::TravelBirdUpper,
    LinkDmaSourceSlot::TravelBirdLower,
];

pub(super) const HUD_INVENTORY_ORDER_CAPACITY: usize = 24;
pub(crate) const PALETTE_BANK_BYTES: usize = 512;
pub(crate) const PALETTE_VISIBLE_BYTES: usize = 256;
pub(crate) const VISIBLE_SUBPALETTE_CLEAR_START: usize = 32 * 2;
pub(crate) const VISIBLE_SUBPALETTE_CLEAR_LEN: usize = 192;
pub(crate) const SPRITE_SUBPALETTE_CLEAR_START: usize = 0x180;
pub(crate) const SPRITE_SUBPALETTE_CLEAR_LEN: usize = 0x80;
pub(super) const HUD_TILEMAP_BYTES: usize = MOVING_WALL_REPLACEMENT_BUFFER - HUD_TILE_INDICES_BUFFER;
pub(crate) const SPOTLIGHT_HDMA_WORD_COUNT: usize = 0xf0;
pub(crate) const SAVELOAD_HDMA_SCRATCH_LEN: usize = 0x1cd0 - SAVELOAD_HDMA_TABLE;
pub(super) const SAVELOAD_HDMA_SCRATCH_EXTRA: usize = 0x654;
pub(crate) const HDMA_DYNAMIC_TABLE_LEN: usize = SPOTLIGHT_HDMA_WORD_COUNT * 2;

pub(crate) struct GraphicsDecompressionScratch;

impl GraphicsDecompressionScratch {
    pub(crate) fn primary_buffer_offset() -> usize {
        PRIMARY_DECOMP_BUFFER_LOAD_GFX
    }

    pub(crate) fn secondary_buffer_offset() -> usize {
        SECONDARY_DECOMP_BUFFER_LOAD_GFX
    }

    pub(crate) fn primary_buffer(ram: &[u8], len: usize) -> Vec<u8> {
        ram[PRIMARY_DECOMP_BUFFER_LOAD_GFX..PRIMARY_DECOMP_BUFFER_LOAD_GFX + len].to_vec()
    }

    pub(crate) fn combined_buffers(ram: &[u8]) -> Vec<u8> {
        Self::primary_buffer(ram, 0x0c00)
    }

    pub(crate) fn copy_to_primary_buffer(ram: &mut [u8], data: &[u8]) {
        let len = data
            .len()
            .min(ram.len().saturating_sub(PRIMARY_DECOMP_BUFFER_LOAD_GFX));
        ram[PRIMARY_DECOMP_BUFFER_LOAD_GFX..PRIMARY_DECOMP_BUFFER_LOAD_GFX + len]
            .copy_from_slice(&data[..len]);
    }

    pub(crate) fn copy_to_buffer(ram: &mut [u8], dst: usize, data: &[u8]) -> usize {
        let len = data.len().min(ram.len().saturating_sub(dst));
        ram[dst..dst + len].copy_from_slice(&data[..len]);
        len
    }

    pub(crate) fn sprite_buffer_tail(ram: &[u8]) -> Vec<u8> {
        ram[SPRITE_DECOMP_BUFFER_LOAD_GFX..GRAPHICS_DECOMP_BUFFER_END].to_vec()
    }

    pub(crate) fn staged_bg_and_sprite_buffers(ram: &[u8]) -> Vec<u8> {
        ram[BG_DECOMP_BUFFER_LOAD_GFX..GRAPHICS_DECOMP_BUFFER_END].to_vec()
    }
}


#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct HudInventoryOrderState {
    pub(super) order: [u8; HUD_INVENTORY_ORDER_CAPACITY],
}

impl HudInventoryOrderState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        let mut order = [0; HUD_INVENTORY_ORDER_CAPACITY];
        for (index, value) in order.iter_mut().enumerate() {
            *value = ram_byte(ram, HUD_INVENTORY_ORDER + index);
        }
        Self { order }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        for (index, value) in self.order.iter().copied().enumerate() {
            ram.write_byte(HUD_INVENTORY_ORDER + index, value);
        }
    }

    pub(crate) fn is_custom(&self) -> bool {
        self.order[0] != 0
    }

    pub(crate) fn item(&self, index: usize) -> u8 {
        self.order.get(index).copied().unwrap_or(0)
    }

    pub(crate) fn initialize_default_order(&mut self, count: usize) {
        for index in 0..count.min(HUD_INVENTORY_ORDER_CAPACITY) {
            self.order[index] = index as u8 + 1;
        }
    }

    pub(crate) fn swap_items(&mut self, old_pos: usize, new_pos: usize) {
        if old_pos < HUD_INVENTORY_ORDER_CAPACITY && new_pos < HUD_INVENTORY_ORDER_CAPACITY {
            self.order.swap(old_pos, new_pos);
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct HudRuntimeState {
    pub(super) super_bomb_indicator_timer: u8,
    pub(super) super_bomb_indicator_counter: u8,
    pub(super) rupee_sfx_sound_delay: u8,
    pub(super) heart_animation_active: u8,
    pub(super) heart_refill_countdown: u8,
    pub(super) heart_refill_animation_subpixel: u8,
    pub(super) flashing_circle_timer: u8,
    pub(super) equipment_menu_exit_state: u8,
    pub(super) bottle_menu_row: u8,
    pub(super) module_tick_counter: u8,
}

impl HudRuntimeState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        Self {
            super_bomb_indicator_timer: ram_byte(ram, SUPER_BOMB_INDICATOR_TIMER),
            super_bomb_indicator_counter: ram_byte(ram, SUPER_BOMB_INDICATOR_COUNTER),
            rupee_sfx_sound_delay: ram_byte(ram, RUPEE_SFX_SOUND_DELAY),
            heart_animation_active: ram_byte(ram, IS_DOING_HEART_ANIMATION),
            heart_refill_countdown: ram_byte(ram, HEART_REFILL_COUNTDOWN),
            heart_refill_animation_subpixel: ram_byte(ram, HEART_REFILL_ANIM_SUBPOS),
            flashing_circle_timer: ram_byte(ram, FLASHING_CIRCLE_TIMER),
            equipment_menu_exit_state: ram_byte(ram, EQUIPMENT_MENU_EXIT_STATE),
            bottle_menu_row: ram_byte(ram, BOTTLE_MENU_ROW),
            module_tick_counter: ram_byte(ram, HUD_MODULE_TICK_COUNTER),
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_byte(SUPER_BOMB_INDICATOR_TIMER, self.super_bomb_indicator_timer);
        ram.write_byte(
            SUPER_BOMB_INDICATOR_COUNTER,
            self.super_bomb_indicator_counter,
        );
        ram.write_byte(RUPEE_SFX_SOUND_DELAY, self.rupee_sfx_sound_delay);
        ram.write_byte(IS_DOING_HEART_ANIMATION, self.heart_animation_active);
        ram.write_byte(HEART_REFILL_COUNTDOWN, self.heart_refill_countdown);
        ram.write_byte(
            HEART_REFILL_ANIM_SUBPOS,
            self.heart_refill_animation_subpixel,
        );
        ram.write_byte(FLASHING_CIRCLE_TIMER, self.flashing_circle_timer);
        // MENU_PREV_JOYPAD_H ($BD) is a ROM scratch word shared with
        // TileDetection_Execute and the 3bpp->4bpp converters; the menu reads
        // and writes it through RAM (see `ZeldaState::hud_normal_menu`).
        ram.write_byte(EQUIPMENT_MENU_EXIT_STATE, self.equipment_menu_exit_state);
        ram.write_byte(BOTTLE_MENU_ROW, self.bottle_menu_row);
        ram.write_byte(HUD_MODULE_TICK_COUNTER, self.module_tick_counter);
    }

    pub(crate) fn super_bomb_indicator_timer(&self) -> u8 {
        self.super_bomb_indicator_timer
    }

    pub(crate) fn super_bomb_indicator_counter(&self) -> u8 {
        self.super_bomb_indicator_counter
    }

    pub(crate) fn rupee_sfx_sound_delay(&self) -> u8 {
        self.rupee_sfx_sound_delay
    }

    pub(crate) fn is_doing_heart_animation(&self) -> bool {
        self.heart_animation_active != 0
    }

    pub(crate) fn is_doing_heart_animation_raw(&self) -> u8 {
        self.heart_animation_active
    }

    pub(crate) fn heart_refill_countdown(&self) -> u8 {
        self.heart_refill_countdown
    }

    pub(crate) fn heart_refill_anim_subpos(&self) -> u8 {
        self.heart_refill_animation_subpixel
    }

    pub(crate) fn flashing_circle_timer(&self) -> u8 {
        self.flashing_circle_timer
    }

    pub(crate) fn equipment_menu_exit_state(&self) -> u8 {
        self.equipment_menu_exit_state
    }

    pub(crate) fn bottle_menu_row(&self) -> u8 {
        self.bottle_menu_row
    }

    pub(crate) fn tick_counter(&self) -> u8 {
        self.module_tick_counter
    }

    pub(crate) fn set_super_bomb_indicator_timer(&mut self, value: u8) {
        self.super_bomb_indicator_timer = value;
    }

    pub(crate) fn set_super_bomb_indicator_counter(&mut self, value: u8) {
        self.super_bomb_indicator_counter = value;
    }

    pub(crate) fn set_rupee_sfx_sound_delay(&mut self, value: u8) {
        self.rupee_sfx_sound_delay = value;
    }

    pub(crate) fn set_heart_animation_active(&mut self, value: u8) {
        self.heart_animation_active = value;
    }

    pub(crate) fn clear_heart_animation_active(&mut self) {
        self.set_heart_animation_active(0);
    }

    pub(crate) fn set_heart_refill_countdown(&mut self, value: u8) {
        self.heart_refill_countdown = value;
    }

    pub(crate) fn set_heart_refill_animation_subpixel(&mut self, value: u8) {
        self.heart_refill_animation_subpixel = value;
    }

    pub(crate) fn set_flashing_circle_timer(&mut self, value: u8) {
        self.flashing_circle_timer = value;
    }

    pub(crate) fn set_equipment_menu_exit_state(&mut self, value: u8) {
        self.equipment_menu_exit_state = value;
    }

    pub(crate) fn set_bottle_menu_row(&mut self, value: u8) {
        self.bottle_menu_row = value;
    }

    pub(crate) fn decrement_bottle_menu_row(&mut self) -> u8 {
        self.bottle_menu_row = self.bottle_menu_row.wrapping_sub(1);
        self.bottle_menu_row
    }

    pub(crate) fn set_tick_counter(&mut self, value: u8) {
        self.module_tick_counter = value;
    }
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct HudTilemapState {
    pub(super) floor_changed_timer: u16,
    pub(super) tile_indices: Vec<u8>,
}

impl Default for HudTilemapState {
    fn default() -> Self {
        Self {
            floor_changed_timer: 0,
            tile_indices: vec![0; HUD_TILEMAP_BYTES],
        }
    }
}

impl HudTilemapState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        let mut tile_indices = vec![0; HUD_TILEMAP_BYTES];
        let available = ram
            .len()
            .saturating_sub(HUD_TILE_INDICES_BUFFER)
            .min(HUD_TILEMAP_BYTES);
        tile_indices[..available]
            .copy_from_slice(&ram[HUD_TILE_INDICES_BUFFER..HUD_TILE_INDICES_BUFFER + available]);
        Self {
            floor_changed_timer: read_le_u16(ram, HUD_FLOOR_CHANGED_TIMER),
            tile_indices,
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_word(HUD_FLOOR_CHANGED_TIMER, self.floor_changed_timer);
        ram.write_range(
            HUD_TILE_INDICES_BUFFER..HUD_TILE_INDICES_BUFFER + self.tile_indices.len(),
            &self.tile_indices,
        );
    }

    pub(crate) fn floor_changed_timer_low(&self) -> u8 {
        self.floor_changed_timer as u8
    }

    pub(crate) fn tile_word(&self, tile: usize) -> u16 {
        let offset = tile * 2;
        if offset + 1 >= self.tile_indices.len() {
            return 0;
        }
        u16::from(self.tile_indices[offset]) | (u16::from(self.tile_indices[offset + 1]) << 8)
    }

    pub(crate) fn set_floor_changed_timer(&mut self, value: u16) {
        self.floor_changed_timer = value;
    }

    pub(crate) fn clear_floor_changed_timer_low(&mut self) {
        self.floor_changed_timer &= 0xff00;
    }

    pub(crate) fn set_tile_word(&mut self, tile: usize, value: u16) {
        let offset = tile * 2;
        if offset + 1 < self.tile_indices.len() {
            self.tile_indices[offset] = value as u8;
            self.tile_indices[offset + 1] = (value >> 8) as u8;
        }
    }

}

pub(crate) struct HudStateRead<'a> {
    pub(super) runtime: &'a HudRuntimeState,
    pub(super) tilemap: &'a HudTilemapState,
}

impl<'a> HudStateRead<'a> {
    pub(crate) fn new(runtime: &'a HudRuntimeState, tilemap: &'a HudTilemapState) -> Self {
        Self { runtime, tilemap }
    }

    pub(crate) fn floor_changed_timer_low(&self) -> u8 {
        self.tilemap.floor_changed_timer_low()
    }

    pub(crate) fn super_bomb_indicator_timer(&self) -> u8 {
        self.runtime.super_bomb_indicator_timer()
    }

    pub(crate) fn super_bomb_indicator_counter(&self) -> u8 {
        self.runtime.super_bomb_indicator_counter()
    }

    pub(crate) fn rupee_sfx_sound_delay(&self) -> u8 {
        self.runtime.rupee_sfx_sound_delay()
    }

    pub(crate) fn is_doing_heart_animation(&self) -> bool {
        self.runtime.is_doing_heart_animation()
    }

    pub(crate) fn is_doing_heart_animation_raw(&self) -> u8 {
        self.runtime.is_doing_heart_animation_raw()
    }

    pub(crate) fn heart_refill_countdown(&self) -> u8 {
        self.runtime.heart_refill_countdown()
    }

    pub(crate) fn heart_refill_anim_subpos(&self) -> u8 {
        self.runtime.heart_refill_anim_subpos()
    }

    pub(crate) fn flashing_circle_timer(&self) -> u8 {
        self.runtime.flashing_circle_timer()
    }

    pub(crate) fn bottle_menu_row(&self) -> u8 {
        self.runtime.bottle_menu_row()
    }

    pub(crate) fn tick_counter(&self) -> u8 {
        self.runtime.tick_counter()
    }

    pub(crate) fn tile_word(&self, tile: usize) -> u16 {
        self.tilemap.tile_word(tile)
    }
}


#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct LinkDmaSources {
    pub(super) sources: [u16; LINK_DMA_SOURCE_SLOTS.len()],
}

impl LinkDmaSources {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        let mut sources = [0; LINK_DMA_SOURCE_SLOTS.len()];
        for slot in LINK_DMA_SOURCE_SLOTS {
            let address = slot.ram_address();
            sources[slot.index()] = if address + 1 < ram.len() {
                read_le_u16(ram, address)
            } else {
                0
            };
        }
        Self { sources }
    }

    pub(super) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        for slot in LINK_DMA_SOURCE_SLOTS {
            ram.write_word(slot.ram_address(), self.source(slot));
        }
    }

    pub(crate) fn source(&self, slot: LinkDmaSourceSlot) -> u16 {
        self.sources[slot.index()]
    }

    pub(super) fn set_source(&mut self, slot: LinkDmaSourceSlot, value: u16) {
        self.sources[slot.index()] = value;
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct WaterHdmaWindowState {
    pub(super) window_x: u16,
    pub(super) window_y: u16,
    pub(super) window_y_radius: u16,
    pub(super) window_x_radius: u16,
    /// The y radius the swamp drain steps toward (`water_hdma_var4`).
    pub(super) window_y_target: u16,
    /// The flood's alternate y radius (`water_hdma_var5`).
    pub(super) window_y_radius_alt: u16,
    pub(super) watergate_spotlight_y_upper: u16,
    pub(super) watergate_pointer: u8,
    pub(super) watergate_tilemap_pos_x2: u16,
}

impl WaterHdmaWindowState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        Self {
            window_x: read_le_u16(ram, WATER_HDMA_WINDOW_X),
            window_y: read_le_u16(ram, WATER_HDMA_WINDOW_Y),
            window_y_radius: read_le_u16(ram, WATER_HDMA_WINDOW_Y_RADIUS),
            window_x_radius: read_le_u16(ram, WATER_HDMA_WINDOW_X_RADIUS),
            window_y_target: read_le_u16(ram, WATER_HDMA_WINDOW_Y_TARGET),
            window_y_radius_alt: read_le_u16(ram, WATER_HDMA_WINDOW_Y_RADIUS_ALT),
            watergate_spotlight_y_upper: read_le_u16(ram, WATERGATE_SPOTLIGHT_Y_UPPER),
            watergate_pointer: ram_byte(ram, WATERGATE_POINTER),
            watergate_tilemap_pos_x2: read_le_u16(ram, WATERGATE_POS),
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_word(WATER_HDMA_WINDOW_X, self.window_x);
        ram.write_word(WATER_HDMA_WINDOW_Y, self.window_y);
        ram.write_word(WATER_HDMA_WINDOW_Y_RADIUS, self.window_y_radius);
        ram.write_word(WATER_HDMA_WINDOW_X_RADIUS, self.window_x_radius);
        // The y target and alternate y radius were never part of the master projection
        // (the dungeon environment only wrote them through its bridge); their setters
        // write through, which keeps the projected byte set unchanged.
        ram.write_word(
            WATERGATE_SPOTLIGHT_Y_UPPER,
            self.watergate_spotlight_y_upper,
        );
        ram.write_byte(WATERGATE_POINTER, self.watergate_pointer);
        ram.write_word(WATERGATE_POS, self.watergate_tilemap_pos_x2);
    }

    pub(crate) fn window_x(&self) -> u16 {
        self.window_x
    }

    pub(crate) fn window_y(&self) -> u16 {
        self.window_y
    }

    pub(crate) fn window_y_radius(&self) -> u16 {
        self.window_y_radius
    }

    pub(crate) fn window_x_radius(&self) -> u16 {
        self.window_x_radius
    }

    pub(crate) fn window_y_target(&self) -> u16 {
        self.window_y_target
    }

    pub(crate) fn window_y_radius_alt(&self) -> u16 {
        self.window_y_radius_alt
    }

    pub(crate) fn watergate_spotlight_y_upper(&self) -> u16 {
        self.watergate_spotlight_y_upper
    }

    pub(crate) fn watergate_pointer(&self) -> u8 {
        self.watergate_pointer
    }

    pub(crate) fn watergate_tilemap_pos_x2(&self) -> u16 {
        self.watergate_tilemap_pos_x2
    }

    pub(crate) fn decrement_watergate_spotlight_y_upper(&mut self) -> u16 {
        self.watergate_spotlight_y_upper = self.watergate_spotlight_y_upper.wrapping_sub(1);
        self.watergate_spotlight_y_upper
    }

    pub(crate) fn set_watergate_pointer(&mut self, value: u8) {
        self.watergate_pointer = value;
    }

    pub(crate) fn increment_watergate_pointer(&mut self) -> u8 {
        self.watergate_pointer = self.watergate_pointer.wrapping_add(1);
        self.watergate_pointer
    }

    pub(crate) fn set_watergate_tilemap_pos_x2(&mut self, value: u16) {
        self.watergate_tilemap_pos_x2 = value;
    }

    pub(crate) fn set_window_x(&mut self, value: u16) {
        self.window_x = value;
    }

    pub(crate) fn set_window_y(&mut self, value: u16) {
        self.window_y = value;
    }

    pub(crate) fn set_window_x_radius(&mut self, value: u16) {
        self.window_x_radius = value;
    }

    pub(crate) fn set_window_y_radius(&mut self, value: u16) {
        self.window_y_radius = value;
    }

    pub(crate) fn set_window_y_target(&mut self, value: u16) {
        self.window_y_target = value;
    }

    pub(crate) fn set_window_y_radius_alt(&mut self, value: u16) {
        self.window_y_radius_alt = value;
    }

    pub(crate) fn set_window_y_radius_byte(&mut self, value: u8) {
        self.window_y_radius = (self.window_y_radius & 0xff00) | u16::from(value);
    }

    pub(crate) fn increment_window_y_radius_byte(&mut self) -> u8 {
        let next = (self.window_y_radius as u8).wrapping_add(1);
        self.set_window_y_radius_byte(next);
        next
    }

    pub(crate) fn set_watergate_spotlight_y_upper(&mut self, value: u16) {
        self.watergate_spotlight_y_upper = value;
    }
}


#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct SpotlightHdmaState {
    pub(super) y_lower: u16,
    pub(super) y_upper: u16,
    pub(super) window_x_center: u16,
    pub(super) window_state: u16,
    pub(super) window_radius: u16,
    pub(super) window_y_buffer: u16,
    pub(super) dynamic_table: Vec<u16>,
}

impl Default for SpotlightHdmaState {
    fn default() -> Self {
        Self {
            y_lower: 0,
            y_upper: 0,
            window_x_center: 0,
            window_state: 0,
            window_radius: 0,
            window_y_buffer: 0,
            dynamic_table: vec![0; SPOTLIGHT_HDMA_WORD_COUNT],
        }
    }
}

impl SpotlightHdmaState {
    pub(crate) const SAVELOAD_SCRATCH_LEN: usize = SAVELOAD_HDMA_SCRATCH_LEN;
    pub(crate) const DYNAMIC_TABLE_LEN: usize = HDMA_DYNAMIC_TABLE_LEN;

    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        let mut dynamic_table = vec![0; SPOTLIGHT_HDMA_WORD_COUNT];
        for (index, value) in dynamic_table.iter_mut().enumerate() {
            *value = read_le_u16(ram, HDMA_TABLE_DYNAMIC + index * 2);
        }

        Self {
            y_lower: read_le_u16(ram, SPOTLIGHT_Y_LOWER),
            y_upper: read_le_u16(ram, SPOTLIGHT_Y_UPPER),
            window_x_center: read_le_u16(ram, SPOTLIGHT_WINDOW_X_CENTER),
            window_state: read_le_u16(ram, SPOTLIGHT_WINDOW_STATE),
            window_radius: read_le_u16(ram, SPOTLIGHT_WINDOW_RADIUS),
            window_y_buffer: read_le_u16(ram, SPOTLIGHT_WINDOW_Y_BUFFER),
            dynamic_table,
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_word(SPOTLIGHT_Y_LOWER, self.y_lower);
        ram.write_word(SPOTLIGHT_Y_UPPER, self.y_upper);
        ram.write_word(SPOTLIGHT_WINDOW_X_CENTER, self.window_x_center);
        ram.write_word(SPOTLIGHT_WINDOW_STATE, self.window_state);
        ram.write_word(SPOTLIGHT_WINDOW_RADIUS, self.window_radius);
        ram.write_word(SPOTLIGHT_WINDOW_Y_BUFFER, self.window_y_buffer);

        for index in 0..SPOTLIGHT_HDMA_WORD_COUNT {
            let value = self.dynamic_table.get(index).copied().unwrap_or(0);
            ram.write_word(HDMA_TABLE_DYNAMIC + index * 2, value);
        }
    }

    pub(crate) fn y_lower(&self) -> u16 {
        self.y_lower
    }

    pub(crate) fn y_upper(&self) -> u16 {
        self.y_upper
    }

    pub(crate) fn window_x_center(&self) -> u16 {
        self.window_x_center
    }

    pub(crate) fn window_state(&self) -> u16 {
        self.window_state
    }

    pub(crate) fn window_state_byte(&self) -> u8 {
        self.window_state as u8
    }

    pub(crate) fn window_radius(&self) -> u16 {
        self.window_radius
    }

    pub(crate) fn window_radius_byte(&self) -> u8 {
        self.window_radius as u8
    }

    pub(crate) fn window_y_buffer(&self) -> u16 {
        self.window_y_buffer
    }

    pub(crate) fn window_y_buffer_byte(&self) -> u8 {
        self.window_y_buffer as u8
    }

    pub(crate) fn hdma_table_dynamic_entry(&self, index: usize) -> u16 {
        self.dynamic_table.get(index).copied().unwrap_or(0)
    }

    pub(crate) fn saveload_scratch_bytes(ram: &[u8]) -> Vec<u8> {
        let mut out =
            ram[SAVELOAD_HDMA_TABLE..SAVELOAD_HDMA_TABLE + SAVELOAD_HDMA_SCRATCH_LEN].to_vec();
        out.push(ram[SAVELOAD_HDMA_SCRATCH_EXTRA]);
        out
    }

    pub(crate) fn restore_saveload_scratch_bytes(ram: &mut [u8], bytes: &[u8]) {
        let n = bytes.len().min(SAVELOAD_HDMA_SCRATCH_LEN);
        ram[SAVELOAD_HDMA_TABLE..SAVELOAD_HDMA_TABLE + n].copy_from_slice(&bytes[..n]);
        if bytes.len() > SAVELOAD_HDMA_SCRATCH_LEN {
            ram[SAVELOAD_HDMA_SCRATCH_EXTRA] = bytes[SAVELOAD_HDMA_SCRATCH_LEN];
        }
    }

    pub(crate) fn dynamic_table_bytes(ram: &[u8]) -> Vec<u8> {
        ram[HDMA_TABLE_DYNAMIC..HDMA_TABLE_DYNAMIC + HDMA_DYNAMIC_TABLE_LEN].to_vec()
    }

    pub(super) fn set_low_byte(word: &mut u16, value: u8) {
        *word = (*word & 0xff00) | u16::from(value);
    }

    pub(crate) fn set_y_lower(&mut self, value: u16) {
        self.y_lower = value;
    }

    pub(crate) fn set_y_upper(&mut self, value: u16) {
        self.y_upper = value;
    }

    pub(crate) fn set_window_x_center(&mut self, value: u16) {
        self.window_x_center = value;
    }

    pub(crate) fn set_window_state(&mut self, value: u16) {
        self.window_state = value;
    }

    pub(crate) fn set_window_radius(&mut self, value: u16) {
        self.window_radius = value;
    }

    pub(crate) fn set_window_y_buffer(&mut self, value: u16) {
        self.window_y_buffer = value;
    }

    pub(crate) fn decrement_window_y_buffer(&mut self) -> u16 {
        self.window_y_buffer = self.window_y_buffer.wrapping_sub(1);
        self.window_y_buffer
    }

    pub(crate) fn set_window_radius_byte(&mut self, value: u8) {
        Self::set_low_byte(&mut self.window_radius, value);
    }

    pub(crate) fn set_window_state_byte(&mut self, value: u8) {
        Self::set_low_byte(&mut self.window_state, value);
    }

    pub(crate) fn set_window_y_buffer_byte(&mut self, value: u8) {
        Self::set_low_byte(&mut self.window_y_buffer, value);
    }

    pub(crate) fn increment_window_y_buffer_byte(&mut self) {
        let next = self.window_y_buffer_byte().wrapping_add(1);
        Self::set_low_byte(&mut self.window_y_buffer, next);
    }

    pub(crate) fn shr_window_radius_byte(&mut self, shift: u8) {
        let next = self.window_radius_byte() >> shift;
        Self::set_low_byte(&mut self.window_radius, next);
    }

    pub(crate) fn add_window_radius_byte(&mut self, value: u8) {
        let next = self.window_radius_byte().wrapping_add(value);
        Self::set_low_byte(&mut self.window_radius, next);
    }

    #[track_caller]
    pub(crate) fn set_hdma_table_dynamic_entry(&mut self, index: usize, value: u16) {
        crate::types::ww_check(
            crate::game_state::constants::HDMA_TABLE_DYNAMIC + index * 2,
            2,
            "set_hdma_table_dynamic_entry",
            value as u32,
        );
        if let Some(entry) = self.dynamic_table.get_mut(index) {
            *entry = value;
        }
    }

    pub(crate) fn clear_hdma_table_dynamic(&mut self, count: usize) {
        self.clear_hdma_table_dynamic_range(0, count);
    }

    #[track_caller]
    pub(crate) fn clear_hdma_table_dynamic_range(&mut self, start: usize, count: usize) {
        let end = start.saturating_add(count).min(self.dynamic_table.len());
        crate::types::ww_check(
            crate::game_state::constants::HDMA_TABLE_DYNAMIC + start * 2,
            count * 2,
            "clear_hdma_table_dynamic_range",
            0,
        );
        for entry in &mut self.dynamic_table[start.min(end)..end] {
            *entry = 0;
        }
    }

    pub(crate) fn copy_hdma_table_dynamic_from_words(&mut self, words: &[u16]) {
        let len = words.len().min(self.dynamic_table.len());
        self.dynamic_table[..len].copy_from_slice(&words[..len]);
    }
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct PpuScrollCopyState {
    pub(super) bg1_h_copy: u16,
    pub(super) bg1_v_copy: u16,
    pub(super) bg2_h_copy: u16,
    pub(super) bg2_v_copy: u16,
    pub(super) bg1_h_copy2: u16,
    pub(super) bg1_v_copy2: u16,
    pub(super) bg2_h_copy2: u16,
    pub(super) bg2_v_copy2: u16,
    pub(super) bg3_h_copy2: u16,
    pub(super) bg3_v_copy2: u16,
    pub(super) bg2_h_copy2_cached: u16,
    pub(super) bg2_v_copy2_cached: u16,
    pub(super) map_backup_bg1_h_copy2: u16,
    pub(super) map_backup_bg2_h_copy2: u16,
    pub(super) map_backup_bg1_v_copy2: u16,
    pub(super) map_backup_bg2_v_copy2: u16,
    pub(super) special_exit_bg2_h_copy2: u16,
    pub(super) special_exit_bg2_v_copy2: u16,
    pub(super) exit_bg2_h_copy2: u16,
    pub(super) exit_bg2_v_copy2: u16,
    pub(super) mode7_center_x: u16,
    pub(super) mode7_center_y: u16,
    pub(super) bg1_h_subpixel: u16,
    pub(super) bg1_v_subpixel: u16,
    pub(super) mapbak_tm: u16,
    pub(super) mapbak_ts: u8,
    pub(super) mapbak_main_tile_theme_index: u8,
    pub(super) mapbak_sprite_graphics_index: u8,
    pub(super) mapbak_aux_tile_theme_index: u8,
    pub(super) mapbak_bg1_x_offset: u16,
    pub(super) mapbak_bg1_y_offset: u16,
    pub(super) mapbak_cgwsel: u16,
    pub(super) mapbak_hdmaen: u8,
}

impl Default for PpuScrollCopyState {
    fn default() -> Self {
        Self {
            bg1_h_copy: 0,
            bg1_v_copy: 0,
            bg2_h_copy: 0,
            bg2_v_copy: 0,
            bg1_h_copy2: 0,
            bg1_v_copy2: 0,
            bg2_h_copy2: 0,
            bg2_v_copy2: 0,
            bg3_h_copy2: 0,
            bg3_v_copy2: 0,
            bg2_h_copy2_cached: 0,
            bg2_v_copy2_cached: 0,
            map_backup_bg1_h_copy2: 0,
            map_backup_bg2_h_copy2: 0,
            map_backup_bg1_v_copy2: 0,
            map_backup_bg2_v_copy2: 0,
            special_exit_bg2_h_copy2: 0,
            special_exit_bg2_v_copy2: 0,
            exit_bg2_h_copy2: 0,
            exit_bg2_v_copy2: 0,
            mode7_center_x: 0,
            mode7_center_y: 0,
            bg1_h_subpixel: 0,
            bg1_v_subpixel: 0,
            mapbak_tm: 0,
            mapbak_ts: 0,
            mapbak_main_tile_theme_index: 0,
            mapbak_sprite_graphics_index: 0,
            mapbak_aux_tile_theme_index: 0,
            mapbak_bg1_x_offset: 0,
            mapbak_bg1_y_offset: 0,
            mapbak_cgwsel: 0,
            mapbak_hdmaen: 0,
        }
    }
}

impl PpuScrollCopyState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        Self {
            bg1_h_copy: read_le_u16(ram, BG1_H_SCROLL_COPY),
            bg1_v_copy: read_le_u16(ram, BG1_V_SCROLL_COPY),
            bg2_h_copy: read_le_u16(ram, BG2_H_SCROLL_COPY),
            bg2_v_copy: read_le_u16(ram, BG2_V_SCROLL_COPY),
            bg1_h_copy2: read_le_u16(ram, BG1_X_SCROLL),
            bg1_v_copy2: read_le_u16(ram, BG1_Y_SCROLL),
            bg2_h_copy2: read_le_u16(ram, BG2_X_SCROLL),
            bg2_v_copy2: read_le_u16(ram, BG2_Y_SCROLL),
            bg3_h_copy2: read_le_u16(ram, BG3_H_SCROLL_COPY2),
            bg3_v_copy2: read_le_u16(ram, BG3_V_SCROLL_COPY2),
            bg2_h_copy2_cached: read_le_u16(ram, BG2_H_SCROLL_COPY2_CACHED),
            bg2_v_copy2_cached: read_le_u16(ram, BG2_V_SCROLL_COPY2_CACHED),
            map_backup_bg1_h_copy2: read_le_u16(ram, MAP_BACKUP_BG1_H_SCROLL_COPY2),
            map_backup_bg2_h_copy2: read_le_u16(ram, MAP_BACKUP_BG2_H_SCROLL_COPY2),
            map_backup_bg1_v_copy2: read_le_u16(ram, MAP_BACKUP_BG1_V_SCROLL_COPY2),
            map_backup_bg2_v_copy2: read_le_u16(ram, MAP_BACKUP_BG2_V_SCROLL_COPY2),
            special_exit_bg2_h_copy2: read_le_u16(ram, BG2_H_SCROLL_COPY2_SPECIAL_EXIT),
            special_exit_bg2_v_copy2: read_le_u16(ram, BG2_V_SCROLL_COPY2_SPECIAL_EXIT),
            exit_bg2_h_copy2: read_le_u16(ram, BG2_H_SCROLL_COPY2_EXIT),
            exit_bg2_v_copy2: read_le_u16(ram, BG2_V_SCROLL_COPY2_EXIT),
            mode7_center_x: read_le_u16(ram, MODE7_CENTER_X_COPY),
            mode7_center_y: read_le_u16(ram, MODE7_CENTER_Y_COPY),
            bg1_h_subpixel: read_le_u16(ram, BG1_H_SCROLL_SUBPIXEL),
            bg1_v_subpixel: read_le_u16(ram, BG1_V_SCROLL_SUBPIXEL),
            mapbak_tm: read_le_u16(ram, MAPBAK_TM),
            mapbak_ts: ram_byte(ram, MAPBAK_TS),
            mapbak_main_tile_theme_index: ram_byte(ram, MAPBAK_MAIN_TILE_THEME_INDEX),
            mapbak_sprite_graphics_index: ram_byte(ram, MAPBAK_SPRITE_GRAPHICS_INDEX),
            mapbak_aux_tile_theme_index: ram_byte(ram, MAPBAK_AUX_TILE_THEME_INDEX),
            mapbak_bg1_x_offset: read_le_u16(ram, MAPBAK_BG1_X_OFFSET),
            mapbak_bg1_y_offset: read_le_u16(ram, MAPBAK_BG1_Y_OFFSET),
            mapbak_cgwsel: read_le_u16(ram, MAPBAK_CGWSEL),
            mapbak_hdmaen: ram_byte(ram, MAPBAK_HDMAEN),
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_word(BG1_H_SCROLL_COPY, self.bg1_h_copy);
        ram.write_word(BG1_V_SCROLL_COPY, self.bg1_v_copy);
        ram.write_word(BG2_H_SCROLL_COPY, self.bg2_h_copy);
        ram.write_word(BG2_V_SCROLL_COPY, self.bg2_v_copy);
        ram.write_word(BG1_X_SCROLL, self.bg1_h_copy2);
        ram.write_word(BG1_Y_SCROLL, self.bg1_v_copy2);
        ram.write_word(BG2_X_SCROLL, self.bg2_h_copy2);
        ram.write_word(BG2_Y_SCROLL, self.bg2_v_copy2);
        ram.write_word(BG3_H_SCROLL_COPY2, self.bg3_h_copy2);
        ram.write_word(BG3_V_SCROLL_COPY2, self.bg3_v_copy2);
        ram.write_word(BG2_H_SCROLL_COPY2_CACHED, self.bg2_h_copy2_cached);
        ram.write_word(BG2_V_SCROLL_COPY2_CACHED, self.bg2_v_copy2_cached);
        ram.write_word(MAP_BACKUP_BG1_H_SCROLL_COPY2, self.map_backup_bg1_h_copy2);
        ram.write_word(MAP_BACKUP_BG2_H_SCROLL_COPY2, self.map_backup_bg2_h_copy2);
        ram.write_word(MAP_BACKUP_BG1_V_SCROLL_COPY2, self.map_backup_bg1_v_copy2);
        ram.write_word(MAP_BACKUP_BG2_V_SCROLL_COPY2, self.map_backup_bg2_v_copy2);
        ram.write_word(
            BG2_H_SCROLL_COPY2_SPECIAL_EXIT,
            self.special_exit_bg2_h_copy2,
        );
        ram.write_word(
            BG2_V_SCROLL_COPY2_SPECIAL_EXIT,
            self.special_exit_bg2_v_copy2,
        );
        ram.write_word(BG2_H_SCROLL_COPY2_EXIT, self.exit_bg2_h_copy2);
        ram.write_word(BG2_V_SCROLL_COPY2_EXIT, self.exit_bg2_v_copy2);
        ram.write_word(MODE7_CENTER_X_COPY, self.mode7_center_x);
        ram.write_word(MODE7_CENTER_Y_COPY, self.mode7_center_y);
        ram.write_word(BG1_H_SCROLL_SUBPIXEL, self.bg1_h_subpixel);
        ram.write_word(BG1_V_SCROLL_SUBPIXEL, self.bg1_v_subpixel);
        ram.write_word(MAPBAK_TM, self.mapbak_tm);
        ram.write_byte(MAPBAK_TS, self.mapbak_ts);
        ram.write_byte(
            MAPBAK_MAIN_TILE_THEME_INDEX,
            self.mapbak_main_tile_theme_index,
        );
        ram.write_byte(
            MAPBAK_SPRITE_GRAPHICS_INDEX,
            self.mapbak_sprite_graphics_index,
        );
        ram.write_byte(
            MAPBAK_AUX_TILE_THEME_INDEX,
            self.mapbak_aux_tile_theme_index,
        );
        ram.write_word(MAPBAK_BG1_X_OFFSET, self.mapbak_bg1_x_offset);
        ram.write_word(MAPBAK_BG1_Y_OFFSET, self.mapbak_bg1_y_offset);
        ram.write_word(MAPBAK_CGWSEL, self.mapbak_cgwsel);
        ram.write_byte(MAPBAK_HDMAEN, self.mapbak_hdmaen);
        // MAPBAK_PALETTE (0x1dd80), the overworld/death palette backup, belongs to
        // PaletteBufferState; it is not scroll-copy state.
    }

    pub(crate) fn bg2_h_copy2_offset() -> usize {
        BG2_X_SCROLL
    }

    pub(crate) fn bg1_h_high(&self) -> u8 {
        (self.bg1_h_copy >> 8) as u8
    }

    pub(crate) fn bg1_h_copy(&self) -> u16 {
        self.bg1_h_copy
    }

    pub(crate) fn bg1_h_copy_low(&self) -> u8 {
        self.bg1_h_copy as u8
    }

    pub(crate) fn bg1_v_high(&self) -> u8 {
        (self.bg1_v_copy >> 8) as u8
    }

    pub(crate) fn bg1_v_copy(&self) -> u16 {
        self.bg1_v_copy
    }

    pub(crate) fn bg1_v_copy_low(&self) -> u8 {
        self.bg1_v_copy as u8
    }

    pub(crate) fn bg2_h_high(&self) -> u8 {
        (self.bg2_h_copy >> 8) as u8
    }

    pub(crate) fn bg2_h_copy(&self) -> u16 {
        self.bg2_h_copy
    }

    pub(crate) fn bg2_h_copy_low(&self) -> u8 {
        self.bg2_h_copy as u8
    }

    pub(crate) fn bg2_v_high(&self) -> u8 {
        (self.bg2_v_copy >> 8) as u8
    }

    pub(crate) fn bg2_v_copy(&self) -> u16 {
        self.bg2_v_copy
    }

    pub(crate) fn bg2_v_copy_low(&self) -> u8 {
        self.bg2_v_copy as u8
    }

    pub(crate) fn bg1_h_copy2(&self) -> u16 {
        self.bg1_h_copy2
    }

    pub(crate) fn bg1_v_copy2(&self) -> u16 {
        self.bg1_v_copy2
    }

    pub(crate) fn bg2_h_copy2(&self) -> u16 {
        self.bg2_h_copy2
    }

    pub(crate) fn bg2_v_copy2(&self) -> u16 {
        self.bg2_v_copy2
    }

    pub(crate) fn bg1_h_copy2_low(&self) -> u8 {
        self.bg1_h_copy2 as u8
    }

    pub(crate) fn bg1_v_copy2_low(&self) -> u8 {
        self.bg1_v_copy2 as u8
    }

    pub(crate) fn bg2_h_copy2_low(&self) -> u8 {
        self.bg2_h_copy2 as u8
    }

    pub(crate) fn bg2_v_copy2_low(&self) -> u8 {
        self.bg2_v_copy2 as u8
    }

    pub(crate) fn bg2_copy2_for_axis(&self, vertical: bool) -> u16 {
        if vertical {
            self.bg2_v_copy2()
        } else {
            self.bg2_h_copy2()
        }
    }

    pub(crate) fn bg3_h_high(&self) -> u8 {
        (self.bg3_h_copy2 >> 8) as u8
    }

    pub(crate) fn bg3_h_copy2_low(&self) -> u8 {
        self.bg3_h_copy2 as u8
    }

    pub(crate) fn bg3_v_high(&self) -> u8 {
        (self.bg3_v_copy2 >> 8) as u8
    }

    pub(crate) fn bg3_v_copy2(&self) -> u16 {
        self.bg3_v_copy2
    }

    pub(crate) fn bg3_v_copy2_low(&self) -> u8 {
        self.bg3_v_copy2 as u8
    }

    pub(crate) fn bg2_h_copy2_cached(&self) -> u16 {
        self.bg2_h_copy2_cached
    }

    pub(crate) fn bg2_v_copy2_cached(&self) -> u16 {
        self.bg2_v_copy2_cached
    }

    pub(crate) fn map_backup_bg1_h_copy2(&self) -> u16 {
        self.map_backup_bg1_h_copy2
    }

    pub(crate) fn mapbak_tm(&self) -> u8 {
        self.mapbak_tm as u8
    }

    pub(crate) fn map_backup_bg2_h_copy2(&self) -> u16 {
        self.map_backup_bg2_h_copy2
    }

    pub(crate) fn map_backup_bg1_v_copy2(&self) -> u16 {
        self.map_backup_bg1_v_copy2
    }

    pub(crate) fn map_backup_bg2_v_copy2(&self) -> u16 {
        self.map_backup_bg2_v_copy2
    }

    pub(crate) fn mode7_center_x_high(&self) -> u8 {
        (self.mode7_center_x >> 8) as u8
    }

    pub(crate) fn mode7_center_x(&self) -> u16 {
        self.mode7_center_x
    }

    pub(crate) fn mode7_center_y_high(&self) -> u8 {
        (self.mode7_center_y >> 8) as u8
    }

    pub(crate) fn mode7_center_y(&self) -> u16 {
        self.mode7_center_y
    }

    pub(crate) fn bg1_h_subpixel(&self) -> u16 {
        self.bg1_h_subpixel
    }

    pub(crate) fn bg1_v_subpixel(&self) -> u16 {
        self.bg1_v_subpixel
    }

    pub(crate) fn mapbak_main_tile_theme_index(&self) -> u8 {
        self.mapbak_main_tile_theme_index
    }

    pub(crate) fn mapbak_sprite_graphics_index(&self) -> u8 {
        self.mapbak_sprite_graphics_index
    }

    pub(crate) fn mapbak_aux_tile_theme_index(&self) -> u8 {
        self.mapbak_aux_tile_theme_index
    }

    pub(crate) fn mapbak_tm_word(&self) -> u16 {
        self.mapbak_tm
    }

    pub(crate) fn mapbak_ts(&self) -> u8 {
        self.mapbak_ts
    }

    pub(crate) fn mapbak_bg1_x_offset(&self) -> u16 {
        self.mapbak_bg1_x_offset
    }

    pub(crate) fn mapbak_bg1_y_offset(&self) -> u16 {
        self.mapbak_bg1_y_offset
    }

    pub(crate) fn mapbak_cgwsel_word(&self) -> u16 {
        self.mapbak_cgwsel
    }

    pub(crate) fn mapbak_hdmaen(&self) -> u8 {
        self.mapbak_hdmaen
    }

    pub(super) fn set_low_byte(word: &mut u16, value: u8) {
        *word = (*word & 0xff00) | u16::from(value);
    }

    pub(super) fn set_high_byte(word: &mut u16, value: u8) {
        *word = (*word & 0x00ff) | (u16::from(value) << 8);
    }

    pub(super) fn add_low_byte(word: &mut u16, value: u8) {
        Self::set_low_byte(word, (*word as u8).wrapping_add(value));
    }

    pub(super) fn subtract_low_byte(word: &mut u16, value: u8) {
        Self::set_low_byte(word, (*word as u8).wrapping_sub(value));
    }

    pub(crate) fn set_mapbak_tm(&mut self, value: u8) {
        self.mapbak_tm = (u16::from(self.mapbak_ts) << 8) | u16::from(value);
    }

    pub(crate) fn set_mapbak_ts(&mut self, value: u8) {
        self.mapbak_ts = value;
        Self::set_high_byte(&mut self.mapbak_tm, value);
    }

    pub(crate) fn set_mapbak_tm_word(&mut self, value: u16) {
        self.mapbak_tm = value;
        // mapbak_tm (u16) projects MAPBAK_TM:MAPBAK_TS as a word, but the separate
        // mapbak_ts (u8) projects MAPBAK_TS (0xc212) LAST and would clobber the word's high
        // byte with a stale value. Keep mapbak_ts in sync so the word write actually sticks.
        self.mapbak_ts = (value >> 8) as u8;
    }

    pub(crate) fn set_bg1_h_high(&mut self, value: u8) {
        Self::set_high_byte(&mut self.bg1_h_copy2, value);
    }

    pub(crate) fn set_bg1_h_copy(&mut self, value: u16) {
        self.bg1_h_copy = value;
    }

    pub(crate) fn set_bg1_v_copy(&mut self, value: u16) {
        self.bg1_v_copy = value;
    }

    pub(crate) fn set_bg2_h_copy(&mut self, value: u16) {
        self.bg2_h_copy = value;
    }

    pub(crate) fn set_bg2_v_copy(&mut self, value: u16) {
        self.bg2_v_copy = value;
    }

    pub(crate) fn set_bg1_h_copy2(&mut self, value: u16) {
        self.bg1_h_copy2 = value;
    }

    pub(crate) fn set_bg1_v_copy2(&mut self, value: u16) {
        self.bg1_v_copy2 = value;
    }

    pub(crate) fn set_bg2_h_copy2(&mut self, value: u16) {
        self.bg2_h_copy2 = value;
    }

    pub(crate) fn set_bg2_v_copy2(&mut self, value: u16) {
        self.bg2_v_copy2 = value;
    }

    pub(crate) fn set_bg3_h_copy2(&mut self, value: u16) {
        self.bg3_h_copy2 = value;
    }

    pub(crate) fn set_bg3_v_copy2(&mut self, value: u16) {
        self.bg3_v_copy2 = value;
    }

    pub(crate) fn set_bg3_v_copy2_low(&mut self, value: u8) {
        Self::set_low_byte(&mut self.bg3_v_copy2, value);
    }

    pub(crate) fn set_mode7_center_x(&mut self, value: u16) {
        self.mode7_center_x = value;
    }

    pub(crate) fn set_mode7_center_y(&mut self, value: u16) {
        self.mode7_center_y = value;
    }

    pub(crate) fn set_bg1_h_live_and_copy(&mut self, value: u16) {
        self.set_bg1_h_copy2(value);
        self.set_bg1_h_copy(value);
    }

    pub(crate) fn set_bg1_v_live_and_copy(&mut self, value: u16) {
        self.set_bg1_v_copy2(value);
        self.set_bg1_v_copy(value);
    }

    pub(crate) fn set_bg2_h_live_and_copy(&mut self, value: u16) {
        self.set_bg2_h_copy2(value);
        self.set_bg2_h_copy(value);
    }

    pub(crate) fn set_bg2_v_live_and_copy(&mut self, value: u16) {
        self.set_bg2_v_copy2(value);
        self.set_bg2_v_copy(value);
    }

    pub(crate) fn set_bg1_bg2_h_live_and_copy(&mut self, value: u16) {
        self.set_bg2_h_live_and_copy(value);
        self.set_bg1_h_live_and_copy(value);
    }

    pub(crate) fn set_bg1_bg2_v_live_and_copy(&mut self, value: u16) {
        self.set_bg2_v_live_and_copy(value);
        self.set_bg1_v_live_and_copy(value);
    }

    pub(crate) fn set_bg1_bg2_live_and_copy(
        &mut self,
        bg2_h: u16,
        bg2_v: u16,
        bg1_h: u16,
        bg1_v: u16,
    ) {
        self.set_bg2_h_live_and_copy(bg2_h);
        self.set_bg2_v_live_and_copy(bg2_v);
        self.set_bg1_h_live_and_copy(bg1_h);
        self.set_bg1_v_live_and_copy(bg1_v);
    }

    pub(crate) fn cache_bg2_live_scroll(&mut self) {
        self.bg2_h_copy2_cached = self.bg2_h_copy2;
        self.bg2_v_copy2_cached = self.bg2_v_copy2;
    }

    pub(crate) fn cache_bg2_live_scroll_from(&mut self, bg2_h: u16, bg2_v: u16) {
        self.bg2_h_copy2_cached = bg2_h;
        self.bg2_v_copy2_cached = bg2_v;
    }

    pub(crate) fn save_special_exit_bg2_live_scroll(&mut self) {
        self.special_exit_bg2_h_copy2 = self.bg2_h_copy2;
        self.special_exit_bg2_v_copy2 = self.bg2_v_copy2;
    }

    pub(crate) fn save_exit_bg2_live_scroll(&mut self) {
        self.exit_bg2_h_copy2 = self.bg2_h_copy2;
        self.exit_bg2_v_copy2 = self.bg2_v_copy2;
    }

    pub(crate) fn restore_special_exit_bg2_scroll_to_all_layers(&mut self) {
        self.set_all_layer_h_scrolls(self.special_exit_bg2_h_copy2);
        self.set_all_layer_v_scrolls(self.special_exit_bg2_v_copy2);
    }

    pub(crate) fn restore_exit_bg2_scroll_to_all_layers(&mut self) {
        self.set_all_layer_h_scrolls(self.exit_bg2_h_copy2);
        self.set_all_layer_v_scrolls(self.exit_bg2_v_copy2);
    }

    pub(crate) fn set_all_layer_h_scrolls(&mut self, value: u16) {
        self.set_bg2_h_copy2(value);
        self.set_bg2_h_copy(value);
        self.set_bg1_h_copy2(value);
        self.set_bg1_h_copy(value);
    }

    pub(crate) fn set_all_layer_v_scrolls(&mut self, value: u16) {
        self.set_bg2_v_copy2(value);
        self.set_bg2_v_copy(value);
        self.set_bg1_v_copy2(value);
        self.set_bg1_v_copy(value);
    }

    pub(crate) fn set_map_backup_scrolls(
        &mut self,
        bg1_h: u16,
        bg2_h: u16,
        bg1_v: u16,
        bg2_v: u16,
    ) {
        self.map_backup_bg1_h_copy2 = bg1_h;
        self.map_backup_bg2_h_copy2 = bg2_h;
        self.map_backup_bg1_v_copy2 = bg1_v;
        self.map_backup_bg2_v_copy2 = bg2_v;
    }

    pub(crate) fn add_bg1_h_copy_low(&mut self, value: u8) {
        Self::add_low_byte(&mut self.bg1_h_copy, value);
    }

    pub(crate) fn add_bg1_v_copy_low(&mut self, value: u8) {
        Self::add_low_byte(&mut self.bg1_v_copy, value);
    }

    pub(crate) fn add_bg2_v_copy_low(&mut self, value: u8) {
        Self::add_low_byte(&mut self.bg2_v_copy, value);
    }

    pub(crate) fn subtract_bg2_h_copy_low(&mut self, value: u8) {
        Self::subtract_low_byte(&mut self.bg2_h_copy, value);
    }

    pub(crate) fn add_bg2_h_copy2_signed(&mut self, value: i8) {
        self.bg2_h_copy2 = self.bg2_h_copy2.wrapping_add(value as i16 as u16);
    }

    pub(crate) fn add_bg2_v_copy2_signed(&mut self, value: i8) {
        self.bg2_v_copy2 = self.bg2_v_copy2.wrapping_add(value as i16 as u16);
    }

    pub(crate) fn add_bg3_v_copy2_signed(&mut self, value: i8) {
        self.bg3_v_copy2 = self.bg3_v_copy2.wrapping_add(value as i16 as u16);
    }

    pub(super) fn add_subpixel_scroll(subpixel: &mut u16, scroll: &mut u16, value: u32) {
        let current = u32::from(*subpixel) | (u32::from(*scroll) << 16);
        let next = current.wrapping_add(value);
        *subpixel = next as u16;
        *scroll = (next >> 16) as u16;
    }

    pub(super) fn subtract_subpixel_scroll(subpixel: &mut u16, scroll: &mut u16, value: u32) {
        let current = u32::from(*subpixel) | (u32::from(*scroll) << 16);
        let next = current.wrapping_sub(value);
        *subpixel = next as u16;
        *scroll = (next >> 16) as u16;
    }

    pub(crate) fn clear_bg1_scroll_subpixels(&mut self) {
        self.bg1_h_subpixel = 0;
        self.bg1_v_subpixel = 0;
    }

    pub(crate) fn add_bg1_h_live_subpixel(&mut self, subpixel: u16, scroll: u16) {
        Self::add_subpixel_scroll(
            &mut self.bg1_h_subpixel,
            &mut self.bg1_h_copy2,
            u32::from(subpixel) | (u32::from(scroll) << 16),
        );
    }

    pub(crate) fn add_bg1_v_live_subpixel(&mut self, subpixel: u16, scroll: u16) {
        Self::add_subpixel_scroll(
            &mut self.bg1_v_subpixel,
            &mut self.bg1_v_copy2,
            u32::from(subpixel) | (u32::from(scroll) << 16),
        );
    }

    pub(crate) fn subtract_bg1_v_live_subpixel(&mut self, value: u32) {
        Self::subtract_subpixel_scroll(&mut self.bg1_v_subpixel, &mut self.bg1_v_copy2, value);
    }

    pub(crate) fn add_bg1_h_copy2_subpixel(&mut self, subpixel: u16, scroll: u16) {
        self.add_bg1_h_live_subpixel(subpixel, scroll);
    }

    pub(crate) fn add_bg1_v_copy2_subpixel(&mut self, subpixel: u16, scroll: u16) {
        self.add_bg1_v_live_subpixel(subpixel, scroll);
    }

    pub(crate) fn subtract_bg1_v_copy2_subpixel(&mut self, subpixel: u16, scroll: u16) {
        Self::subtract_subpixel_scroll(
            &mut self.bg1_v_subpixel,
            &mut self.bg1_v_copy2,
            u32::from(subpixel) | (u32::from(scroll) << 16),
        );
    }

    pub(crate) fn set_bg1_h_subpixel(&mut self, value: u16) {
        self.bg1_h_subpixel = value;
    }

    pub(crate) fn set_bg1_v_subpixel(&mut self, value: u16) {
        self.bg1_v_subpixel = value;
    }

    pub(crate) fn step_bg2_h_copy2_toward_cached(&mut self) {
        if self.bg2_h_copy2 != self.bg2_h_copy2_cached {
            self.bg2_h_copy2 = if self.bg2_h_copy2 < self.bg2_h_copy2_cached {
                self.bg2_h_copy2.wrapping_add(1)
            } else {
                self.bg2_h_copy2.wrapping_sub(1)
            };
        }
    }

    pub(crate) fn step_bg2_v_copy2_toward_cached(&mut self) {
        if self.bg2_v_copy2 != self.bg2_v_copy2_cached {
            self.bg2_v_copy2 = if self.bg2_v_copy2 < self.bg2_v_copy2_cached {
                self.bg2_v_copy2.wrapping_add(1)
            } else {
                self.bg2_v_copy2.wrapping_sub(1)
            };
        }
    }

    pub(crate) fn add_bg2_h_copy2(&mut self, value: u16) {
        self.bg2_h_copy2 = self.bg2_h_copy2.wrapping_add(value);
    }

    pub(crate) fn add_bg2_v_copy2(&mut self, value: u16) {
        self.bg2_v_copy2 = self.bg2_v_copy2.wrapping_add(value);
    }

    pub(crate) fn add_bg2_copy2_for_axis_signed(&mut self, vertical: bool, value: i16) {
        if vertical {
            self.bg2_v_copy2 = self.bg2_v_copy2.wrapping_add_signed(value);
        } else {
            self.bg2_h_copy2 = self.bg2_h_copy2.wrapping_add_signed(value);
        }
    }

    pub(crate) fn copy_bg1_live_to_ppu_copy(&mut self) {
        self.bg1_h_copy = self.bg1_h_copy2;
        self.bg1_v_copy = self.bg1_v_copy2;
    }

    pub(crate) fn copy_bg2_live_to_ppu_copy(&mut self) {
        self.bg2_h_copy = self.bg2_h_copy2;
        self.bg2_v_copy = self.bg2_v_copy2;
    }

    pub(crate) fn copy_live_to_ppu_copy(&mut self) {
        self.copy_bg1_live_to_ppu_copy();
        self.copy_bg2_live_to_ppu_copy();
    }

    pub(crate) fn copy_bg2_live_to_bg1_live(&mut self) {
        self.bg1_h_copy2 = self.bg2_h_copy2;
        self.bg1_v_copy2 = self.bg2_v_copy2;
    }

    pub(crate) fn copy_bg2_h_live_to_bg1_h_live(&mut self) {
        self.bg1_h_copy2 = self.bg2_h_copy2;
    }

    pub(crate) fn set_mapbak_main_tile_theme_index(&mut self, value: u8) {
        self.mapbak_main_tile_theme_index = value;
    }

    pub(crate) fn set_mapbak_sprite_graphics_index(&mut self, value: u8) {
        self.mapbak_sprite_graphics_index = value;
    }

    pub(crate) fn set_mapbak_aux_tile_theme_index(&mut self, value: u8) {
        self.mapbak_aux_tile_theme_index = value;
    }

    pub(crate) fn set_mapbak_bg1_x_offset(&mut self, value: u16) {
        self.mapbak_bg1_x_offset = value;
    }

    pub(crate) fn set_mapbak_bg1_y_offset(&mut self, value: u16) {
        self.mapbak_bg1_y_offset = value;
    }

    #[cfg(test)]
    pub(crate) fn set_mapbak_cgwsel(&mut self, value: u8) {
        Self::set_low_byte(&mut self.mapbak_cgwsel, value);
    }

    pub(crate) fn set_mapbak_cgwsel_word(&mut self, value: u16) {
        self.mapbak_cgwsel = value;
    }

    pub(crate) fn set_mapbak_hdmaen(&mut self, value: u8) {
        self.mapbak_hdmaen = value;
    }
}

