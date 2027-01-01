//! Overworld event flags, config tables, map UI, bird travel, zoom, scroll delta, map16, and transitions.

use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct WeatherVaneState {
    pub(crate) countdown: u16,
    pub(crate) music_latch: u8,
    pub(crate) source_slot: u8,
    pub(crate) oam_offset: u8,
}

impl WeatherVaneState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        Self {
            countdown: ram.read_word(WEATHERVANE_COUNTDOWN),
            music_latch: ram_byte(ram, WEATHERVANE_MUSIC_LATCH),
            source_slot: ram_byte(ram, WEATHERVANE_SOURCE_SLOT),
            oam_offset: ram_byte(ram, WEATHERVANE_OAM_OFFSET),
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_word(WEATHERVANE_COUNTDOWN, self.countdown);
        ram.write_byte(WEATHERVANE_MUSIC_LATCH, self.music_latch);
        ram.write_byte(WEATHERVANE_SOURCE_SLOT, self.source_slot);
        ram.write_byte(WEATHERVANE_OAM_OFFSET, self.oam_offset);
    }

    pub(crate) fn tick_countdown(&mut self) -> u16 {
        self.countdown = self.countdown.wrapping_sub(1);
        self.countdown
    }

    pub(crate) fn reset_oam_offset(&mut self) {
        self.oam_offset = 0;
    }

    pub(crate) fn advance_oam_offset(&mut self, value: u8) {
        self.oam_offset = self.oam_offset.wrapping_add(value);
    }

    pub(crate) fn set_countdown(&mut self, value: u16) {
        self.countdown = value;
    }

    pub(crate) fn set_music_latch(&mut self, value: u8) {
        self.music_latch = value;
    }

    pub(crate) fn set_source_slot(&mut self, value: u8) {
        self.source_slot = value;
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct BirdTravelStatusesState {
    pub(super) slots: [u8; BIRD_TRAVEL_STATUS_SLOTS],
}

impl BirdTravelStatusesState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        let mut slots = [0; BIRD_TRAVEL_STATUS_SLOTS];
        for (slot, status) in slots.iter_mut().enumerate() {
            *status = ram_byte(ram, BIRD_TRAVEL_STATUS + slot);
        }
        Self { slots }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        for (slot, status) in self.slots.iter().enumerate() {
            ram.write_byte(BIRD_TRAVEL_STATUS + slot, *status);
        }
    }

    pub(crate) fn status(&self, slot: usize) -> u8 {
        self.slots.get(slot).copied().unwrap_or_default()
    }

    pub(crate) fn set_status(&mut self, slot: usize, value: u8) {
        self.slots[slot] = value;
    }

    pub(crate) fn clear_status(&mut self, slot: usize) {
        self.set_status(slot, 0);
    }

    pub(crate) fn increment_status(&mut self, slot: usize) {
        self.set_status(slot, self.status(slot).wrapping_add(1));
    }

    pub(crate) fn status_word(&self) -> u16 {
        u16::from(self.status(0)) | (u16::from(self.status(1)) << 8)
    }

    pub(crate) fn set_status_word(&mut self, value: u16) {
        self.set_status(0, value as u8);
        self.set_status(1, (value >> 8) as u8);
    }
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct OverworldEventInfoState {
    pub(super) info: Vec<u8>,
}

impl OverworldEventInfoState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        let mut info = vec![0; OVERWORLD_EVENT_INFO_SCREENS];
        for (screen, value) in info.iter_mut().enumerate() {
            *value = ram_byte(ram, OVERWORLD_EVENT_INFO + screen);
        }
        Self { info }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        for (screen, value) in self.info.iter().enumerate() {
            ram.write_byte(OVERWORLD_EVENT_INFO + screen, *value);
        }
    }

    pub(crate) fn event_info(&self, screen: usize) -> u8 {
        self.info.get(screen).copied().unwrap_or_default()
    }

    #[cfg(test)]
    pub(crate) fn has_event_bits(&self, screen: usize, mask: u8) -> bool {
        self.event_info(screen) & mask != 0
    }

    pub(crate) fn set_event_info(&mut self, screen: usize, value: u8) {
        self.info[screen] = value;
    }

    pub(crate) fn set_event_bits(&mut self, screen: usize, mask: u8) {
        self.info[screen] |= mask;
    }

    pub(crate) fn clear_event_bits(&mut self, screen: usize, mask: u8) {
        self.info[screen] &= !mask;
    }
}

impl Default for OverworldEventInfoState {
    fn default() -> Self {
        Self {
            info: vec![0; OVERWORLD_EVENT_INFO_SCREENS],
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct OverworldConfigTableState {
    pub(super) music: Vec<u8>,
    pub(super) sprite_palette: Vec<u8>,
    pub(super) sprite_graphics: Vec<u8>,
}

impl OverworldConfigTableState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        let mut music = vec![0; OVERWORLD_CONFIG_SCREENS];
        let mut sprite_palette = vec![0; OVERWORLD_CONFIG_SCREENS];
        let mut sprite_graphics = vec![0; OVERWORLD_SPRITE_GFX_SCREENS];
        for screen in 0..OVERWORLD_CONFIG_SCREENS {
            music[screen] = ram_byte(ram, OVERWORLD_MUSIC_TABLE + screen);
            sprite_palette[screen] = ram_byte(ram, OVERWORLD_SPRITE_PALETTE_TABLE + screen);
            if screen < OVERWORLD_SPRITE_GFX_SCREENS {
                sprite_graphics[screen] = ram_byte(ram, OVERWORLD_SPRITE_GFX_TABLE + screen);
            }
        }
        Self {
            music,
            sprite_palette,
            sprite_graphics,
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        for screen in 0..OVERWORLD_CONFIG_SCREENS {
            ram.write_byte(OVERWORLD_MUSIC_TABLE + screen, self.music(screen));
            ram.write_byte(
                OVERWORLD_SPRITE_PALETTE_TABLE + screen,
                self.sprite_palette(screen),
            );
            if screen < OVERWORLD_SPRITE_GFX_SCREENS {
                ram.write_byte(
                    OVERWORLD_SPRITE_GFX_TABLE + screen,
                    self.sprite_graphics(screen),
                );
            }
        }
    }

    pub(crate) fn music(&self, screen: usize) -> u8 {
        self.music.get(screen).copied().unwrap_or_default()
    }

    pub(crate) fn sprite_palette(&self, screen: usize) -> u8 {
        self.sprite_palette.get(screen).copied().unwrap_or_default()
    }

    pub(crate) fn sprite_graphics(&self, screen: usize) -> u8 {
        if screen < OVERWORLD_SPRITE_GFX_SCREENS {
            self.sprite_graphics
                .get(screen)
                .copied()
                .unwrap_or_default()
        } else {
            self.sprite_palette(screen - OVERWORLD_SPRITE_GFX_SCREENS)
        }
    }

    pub(crate) fn set_music(&mut self, screen: usize, value: u8) {
        self.music[screen] = value;
    }

    pub(crate) fn copy_music_primary(&mut self, data: &[u8]) {
        self.music[..64].copy_from_slice(&data[..64]);
    }

    pub(crate) fn copy_music_secondary(&mut self, data: &[u8]) {
        self.music[64..160].copy_from_slice(&data[..96]);
    }

    pub(crate) fn copy_sprite_graphics_range(
        &mut self,
        dst: usize,
        data: &[u8],
        src: usize,
        len: usize,
    ) {
        self.sprite_graphics[dst..dst + len].copy_from_slice(&data[src..src + len]);
    }

    pub(crate) fn copy_sprite_palette_range(
        &mut self,
        dst: usize,
        data: &[u8],
        src: usize,
        len: usize,
    ) {
        self.sprite_palette[dst..dst + len].copy_from_slice(&data[src..src + len]);
    }
}

impl Default for OverworldConfigTableState {
    fn default() -> Self {
        Self {
            music: vec![0; OVERWORLD_CONFIG_SCREENS],
            sprite_palette: vec![0; OVERWORLD_CONFIG_SCREENS],
            sprite_graphics: vec![0; OVERWORLD_SPRITE_GFX_SCREENS],
        }
    }
}

pub(crate) struct OverworldConfigTableRead<'a> {
    pub(super) config_table: &'a OverworldConfigTableState,
    pub(super) current_screen: usize,
}

impl<'a> OverworldConfigTableRead<'a> {
    pub(crate) fn new(config_table: &'a OverworldConfigTableState, current_screen: usize) -> Self {
        Self {
            config_table,
            current_screen,
        }
    }

    pub(crate) fn music(&self, screen: usize) -> u8 {
        self.config_table.music(screen)
    }

    pub(crate) fn current_music(&self) -> u8 {
        self.music(self.current_screen)
    }

    pub(crate) fn sprite_palette(&self, screen: usize) -> u8 {
        self.config_table.sprite_palette(screen)
    }

    pub(crate) fn sprite_graphics(&self, screen: usize) -> u8 {
        self.config_table.sprite_graphics(screen)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct OverworldMapUiState {
    pub(crate) map_state: u16,
    pub(crate) map_flags: u8,
    pub(crate) bird_travel_statuses: BirdTravelStatusesState,
}

impl OverworldMapUiState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        Self {
            map_state: ram.read_word(OVERWORLD_MAP_STATE),
            map_flags: ram_byte(ram, OVERWORLD_MAP_FLAGS),
            bird_travel_statuses: BirdTravelStatusesState::load_from_ram(ram),
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_word(OVERWORLD_MAP_STATE, self.map_state);
        ram.write_byte(OVERWORLD_MAP_FLAGS, self.map_flags);
        self.bird_travel_statuses.write_to_ram(ram);
    }

    pub(crate) fn map_state(&self) -> u8 {
        self.map_state as u8
    }

    pub(crate) fn map_state_word(&self) -> u16 {
        self.map_state
    }

    pub(crate) fn birdtravel_status(&self) -> u8 {
        self.bird_travel_statuses.status(0)
    }

    pub(crate) fn birdtravel_status_word(&self) -> u16 {
        self.bird_travel_statuses.status_word()
    }

    pub(crate) fn set_map_state(&mut self, value: u8) {
        self.map_state = (self.map_state & 0xff00) | u16::from(value);
    }

    pub(crate) fn set_map_state_word(&mut self, value: u16) {
        self.map_state = value;
    }

    pub(crate) fn increment_map_state(&mut self) {
        self.set_map_state(self.map_state().wrapping_add(1));
    }

    pub(crate) fn set_map_flags(&mut self, value: u8) {
        self.map_flags = value;
    }

    pub(crate) fn and_map_flags(&mut self, value: u8) {
        self.map_flags &= value;
    }

    pub(crate) fn or_map_flags(&mut self, value: u8) {
        self.map_flags |= value;
    }

    pub(crate) fn set_birdtravel_status(&mut self, value: u8) {
        self.bird_travel_statuses.set_status(0, value);
    }

    pub(crate) fn set_birdtravel_status_word(&mut self, value: u16) {
        self.bird_travel_statuses.set_status_word(value);
    }

    pub(crate) fn and_birdtravel_status(&mut self, value: u8) {
        self.set_birdtravel_status(self.birdtravel_status() & value);
    }

    pub(crate) fn decrement_birdtravel_status(&mut self) {
        self.set_birdtravel_status(self.birdtravel_status().wrapping_sub(1));
    }

    pub(crate) fn increment_birdtravel_status(&mut self) {
        self.set_birdtravel_status(self.birdtravel_status().wrapping_add(1));
    }

    pub(crate) fn clear_bird_travel_stop_status(&mut self, slot: usize) {
        self.bird_travel_statuses.clear_status(slot);
    }

    pub(crate) fn increment_bird_travel_stop_status(&mut self, slot: usize) {
        self.bird_travel_statuses.increment_status(slot);
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct BirdTravelDestinationState {
    pub(crate) x: u16,
    pub(crate) y: u16,
}

impl BirdTravelDestinationState {
    pub(crate) fn is_empty(&self) -> bool {
        self.x == 0 && self.y == 0
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct BirdTravelDestinationsState {
    pub(super) slots: [BirdTravelDestinationState; BIRD_TRAVEL_DESTINATION_SLOTS],
}

impl BirdTravelDestinationsState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        let mut slots = [BirdTravelDestinationState::default(); BIRD_TRAVEL_DESTINATION_SLOTS];
        for (slot, destination) in slots.iter_mut().enumerate() {
            destination.x = u16::from(ram_byte(ram, BIRD_TRAVEL_X_LO + slot))
                | (u16::from(ram_byte(ram, BIRD_TRAVEL_X_HI + slot)) << 8);
            destination.y = u16::from(ram_byte(ram, BIRD_TRAVEL_Y_LO + slot))
                | (u16::from(ram_byte(ram, BIRD_TRAVEL_Y_HI + slot)) << 8);
        }
        Self { slots }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        for (slot, destination) in self.slots.iter().enumerate() {
            ram.write_byte(BIRD_TRAVEL_X_LO + slot, destination.x as u8);
            ram.write_byte(BIRD_TRAVEL_X_HI + slot, (destination.x >> 8) as u8);
            ram.write_byte(BIRD_TRAVEL_Y_LO + slot, destination.y as u8);
            ram.write_byte(BIRD_TRAVEL_Y_HI + slot, (destination.y >> 8) as u8);
        }
    }

    pub(crate) fn destination(&self, slot: usize) -> BirdTravelDestinationState {
        self.slots
            .get(slot)
            .copied()
            .unwrap_or_else(BirdTravelDestinationState::default)
    }

    pub(crate) fn destination_mut(&mut self, slot: usize) -> &mut BirdTravelDestinationState {
        &mut self.slots[slot]
    }

    pub(crate) fn set_destination(&mut self, slot: usize, x: u16, y: u16) {
        *self.destination_mut(slot) = BirdTravelDestinationState { x, y };
    }

    pub(crate) fn clear_destination(&mut self, slot: usize) {
        self.set_destination(slot, 0, 0);
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct OverworldMapZoomState {
    pub(crate) step_counter: u8,
    pub(crate) timer: u8,
}

impl OverworldMapZoomState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        Self {
            step_counter: ram_byte(ram, MODE7_ZOOM_STEP_COUNTER),
            timer: ram_byte(ram, TIMER_FOR_MODE7_ZOOM),
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_byte(MODE7_ZOOM_STEP_COUNTER, self.step_counter);
        ram.write_byte(TIMER_FOR_MODE7_ZOOM, self.timer);
    }

    pub(crate) fn set_step_counter(&mut self, value: u8) {
        self.step_counter = value;
    }

    pub(crate) fn set_timer(&mut self, value: u8) {
        self.timer = value;
    }

    pub(crate) fn decrement_timer(&mut self) -> u8 {
        self.timer = self.timer.wrapping_sub(1);
        self.timer
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct OverworldScreenSizeState {
    pub(crate) big_area: u16,
    pub(crate) big_area_backup: u8,
    pub(crate) right_bottom_scroll_bound: u16,
}

impl OverworldScreenSizeState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        Self {
            big_area: ram.read_word(OVERWORLD_AREA_IS_BIG),
            big_area_backup: ram_byte(ram, OVERWORLD_AREA_IS_BIG_BACKUP),
            right_bottom_scroll_bound: ram.read_word(OVERWORLD_RIGHT_BOTTOM_SCROLL_BOUND),
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_word(OVERWORLD_AREA_IS_BIG, self.big_area);
        ram.write_byte(OVERWORLD_AREA_IS_BIG_BACKUP, self.big_area_backup);
        ram.write_word(
            OVERWORLD_RIGHT_BOTTOM_SCROLL_BOUND,
            self.right_bottom_scroll_bound,
        );
    }

    pub(crate) fn is_big_area_word(&self) -> u16 {
        self.big_area
    }

    pub(crate) fn is_big_area(&self) -> bool {
        self.is_big_area_word() != 0
    }

    pub(crate) fn right_bottom_bound_word(&self) -> u16 {
        self.right_bottom_scroll_bound
    }

    pub(crate) fn clear_big_area_high(&mut self) {
        self.big_area &= 0x00ff;
    }

    pub(crate) fn set_big_area_low(&mut self, value: u8) {
        self.big_area = (self.big_area & 0xff00) | u16::from(value);
    }

    pub(crate) fn backup_big_area_low(&mut self) {
        self.big_area_backup = self.big_area as u8;
    }

    pub(crate) fn set_right_bottom_bound_low(&mut self, value: u8) {
        self.right_bottom_scroll_bound =
            (self.right_bottom_scroll_bound & 0xff00) | u16::from(value);
    }

    pub(crate) fn set_right_bottom_bound_high(&mut self, value: u8) {
        self.right_bottom_scroll_bound =
            (self.right_bottom_scroll_bound & 0x00ff) | (u16::from(value) << 8);
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct OverworldScrollDeltaState {
    pub(super) bytes: [u8; 3],
}

impl OverworldScrollDeltaState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        Self {
            bytes: [
                ram_byte(ram, OVERWORLD_SCROLL_DELTA),
                ram_byte(ram, OVERWORLD_SCROLL_DELTA + 1),
                ram_byte(ram, OVERWORLD_SCROLL_DELTA + 2),
            ],
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        // Owns only the two scroll-delta bytes at 0x69e/0x69f. The horizontal delta's high
        // byte lands in 0x6a0 = MIRROR_VARS (mode-reused scratch); C writes it ONLY
        // transiently inside Overworld_ScrollMap (write_le_u16(OVERWORLD_SCROLL_DELTA + 1)),
        // never as a frame-end projection. Re-projecting bytes[2] here would clobber the
        // mirror-warp target index (f296375). The horizontal-word setters write 0x6a0
        // through explicitly instead — same write-through pattern as the 0xc8 sequence
        // counter.
        ram.write_byte(OVERWORLD_SCROLL_DELTA, self.bytes[0]);
        ram.write_byte(OVERWORLD_SCROLL_DELTA + 1, self.bytes[1]);
    }

    pub(crate) fn vertical_delta_low_byte(&self) -> u8 {
        self.bytes[0]
    }

    pub(crate) fn horizontal_delta_low_byte(&self) -> u8 {
        self.bytes[1]
    }

    pub(crate) fn vertical_delta_word(&self) -> u16 {
        u16::from(self.bytes[0]) | (u16::from(self.bytes[1]) << 8)
    }

    #[cfg(test)]
    pub(crate) fn horizontal_delta_word(&self) -> u16 {
        u16::from(self.bytes[1]) | (u16::from(self.bytes[2]) << 8)
    }

    pub(crate) fn set_vertical_delta_low_byte(&mut self, value: u8) {
        self.bytes[0] = value;
    }

    pub(crate) fn set_horizontal_delta_low_byte(&mut self, value: u8) {
        self.bytes[1] = value;
    }

    pub(crate) fn set_vertical_delta_word(&mut self, value: u16) {
        self.bytes[0] = value as u8;
        self.bytes[1] = (value >> 8) as u8;
    }

    pub(crate) fn set_horizontal_delta_word(&mut self, value: u16) {
        self.bytes[1] = value as u8;
        self.bytes[2] = (value >> 8) as u8;
    }

    pub(crate) fn clear_vertical_delta_low_byte(&mut self) {
        self.set_vertical_delta_low_byte(0);
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct OverworldMap16LoadState {
    pub src_off: u16,
    pub dst_off: u16,
    pub y_unit: u16,
}

impl OverworldMap16LoadState {
    pub(super) fn load_from_ram_at(ram: &[u8], src_off: usize, dst_off: usize, y_unit: usize) -> Self {
        Self {
            src_off: ram.read_word(src_off),
            dst_off: ram.read_word(dst_off),
            y_unit: ram.read_word(y_unit),
        }
    }

    pub(super) fn write_to_ram_at<R: RamTarget + ?Sized>(
        &self,
        ram: &mut R,
        src_off: usize,
        dst_off: usize,
        y_unit: usize,
    ) {
        ram.write_word(src_off, self.src_off);
        ram.write_word(dst_off, self.dst_off);
        ram.write_word(y_unit, self.y_unit);
    }

    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        Self::load_from_ram_at(
            ram,
            MAP16_LOAD_SRC_OFF,
            MAP16_LOAD_DST_OFF,
            MAP16_LOAD_Y_UNIT,
        )
    }

    pub(crate) fn load_previous_from_ram(ram: &[u8]) -> Self {
        Self::load_from_ram_at(
            ram,
            MAP16_LOAD_SRC_OFF_PREV,
            MAP16_LOAD_DST_OFF_PREV,
            MAP16_LOAD_Y_UNIT_PREV,
        )
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        self.write_to_ram_at(
            ram,
            MAP16_LOAD_SRC_OFF,
            MAP16_LOAD_DST_OFF,
            MAP16_LOAD_Y_UNIT,
        );
    }

    pub(crate) fn write_previous_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        self.write_to_ram_at(
            ram,
            MAP16_LOAD_SRC_OFF_PREV,
            MAP16_LOAD_DST_OFF_PREV,
            MAP16_LOAD_Y_UNIT_PREV,
        );
    }
}

/// The small-overworld scroll backup lives ONLY in RAM, exactly like C: its
/// src_off word IS `orange_blue_barrier_state` (0xc172), which dungeon
/// crystal-switch code writes as its own variable (mode reuse). A persistent
/// native mirror here re-stamped stale backups over the live barrier word, so
/// this is a transient view: load on read, write through on store.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SmallOverworldMap16ScrollBackupState {
    pub src_off: u16,
    pub dst_off: u16,
    pub y_unit: u16,
}

impl SmallOverworldMap16ScrollBackupState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        Self {
            src_off: ram.read_word(ORANGE_BLUE_BARRIER_STATE),
            dst_off: ram.read_word(SMALL_OW_SCROLL_BACKUP_MAP16_DST_OFF),
            y_unit: ram.read_word(SMALL_OW_SCROLL_BACKUP_MAP16_Y_UNIT),
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_word(ORANGE_BLUE_BARRIER_STATE, self.src_off);
        ram.write_word(SMALL_OW_SCROLL_BACKUP_MAP16_DST_OFF, self.dst_off);
        ram.write_word(SMALL_OW_SCROLL_BACKUP_MAP16_Y_UNIT, self.y_unit);
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct OverworldMap16State {
    pub(crate) active_load: OverworldMap16LoadState,
    pub(crate) previous_load: OverworldMap16LoadState,
    pub(crate) special_exit_src_off: u16,
    pub(crate) exit_src_off: u16,
}

impl OverworldMap16State {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        Self {
            active_load: OverworldMap16LoadState::load_from_ram(ram),
            previous_load: OverworldMap16LoadState::load_previous_from_ram(ram),
            special_exit_src_off: ram.read_word(MAP16_LOAD_SRC_OFF_SPEXIT),
            exit_src_off: ram.read_word(MAP16_LOAD_SRC_OFF_EXIT),
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        self.active_load.write_to_ram(ram);
        self.previous_load.write_previous_to_ram(ram);
        ram.write_word(MAP16_LOAD_SRC_OFF_SPEXIT, self.special_exit_src_off);
        ram.write_word(MAP16_LOAD_SRC_OFF_EXIT, self.exit_src_off);
        // small_scroll_backup (0xc172/0xc174/0xc176) is deliberately NOT part of
        // this model: 0xc172-73 doubles as the dungeon crystal-switch barrier
        // word. Stores write through and reads load from RAM, like C.
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct OverworldEntranceState {
    pub(crate) special_entrance_trigger: u8,
    pub(crate) sequence_counter: u8,
}

impl OverworldEntranceState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        Self {
            special_entrance_trigger: ram_byte(ram, TRIGGER_SPECIAL_ENTRANCE),
            sequence_counter: ram_byte(ram, OVERWORLD_ENTRANCE_SEQUENCE_COUNTER),
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_byte(TRIGGER_SPECIAL_ENTRANCE, self.special_entrance_trigger);
        // OVERWORLD_ENTRANCE_SEQUENCE_COUNTER (0xc8) is a five-way mode-reused scratch byte
        // (R16 / intro-sword / menu-timer / overworld-entrance / select-file cursor). Bulk-
        // projecting our persisted copy every frame re-stamped a stale value over whatever
        // the active mode (e.g. the dungeon R16 scratch during an overworld load) had
        // written, blanking it. It is written through by the bridge instead (see
        // write_sequence_counter_to_ram), so it reaches RAM exactly when entrance code
        // changes it — matching C — without the every-frame stale re-stamp.
    }

    /// Write the (reused) 0xc8 entrance-sequence byte. Called only from the entrance bridge's
    /// write-through sync, never from the bulk write_to_ram, so it lands exactly when C does.
    pub(crate) fn write_sequence_counter_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_byte(OVERWORLD_ENTRANCE_SEQUENCE_COUNTER, self.sequence_counter);
    }

    pub(crate) fn set_special_entrance_trigger(&mut self, value: u8) {
        self.special_entrance_trigger = value;
    }

    pub(crate) fn clear_special_entrance_trigger(&mut self) {
        self.set_special_entrance_trigger(0);
    }

    pub(crate) fn set_sequence_counter(&mut self, value: u8) {
        self.sequence_counter = value;
    }

    pub(crate) fn clear_sequence_counter(&mut self) {
        self.set_sequence_counter(0);
    }

    pub(crate) fn increment_sequence_counter(&mut self) -> u8 {
        self.sequence_counter = self.sequence_counter.wrapping_add(1);
        self.sequence_counter
    }

    pub(crate) fn decrement_sequence_counter(&mut self) -> u8 {
        self.sequence_counter = self.sequence_counter.wrapping_sub(1);
        self.sequence_counter
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct OverworldExitState {
    pub(crate) exit_screen: u16,
    pub(crate) special_exit_screen: u16,
}

impl OverworldExitState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        Self {
            exit_screen: ram.read_word(OVERWORLD_SCREEN_INDEX_EXIT),
            special_exit_screen: ram.read_word(OVERWORLD_SCREEN_INDEX_SPEXIT),
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_word(OVERWORLD_SCREEN_INDEX_EXIT, self.exit_screen);
        ram.write_word(OVERWORLD_SCREEN_INDEX_SPEXIT, self.special_exit_screen);
    }

    pub(crate) fn set_exit_screen(&mut self, value: u16) {
        self.exit_screen = value;
    }

    pub(crate) fn set_special_exit_screen(&mut self, value: u16) {
        self.special_exit_screen = value;
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct OverworldTransitionState {
    pub(crate) edge_direction_bits: u16,
    pub(crate) direction_bits: u16,
    pub(crate) direction_enum: u8,
    pub(crate) screen_transition: u16,
    pub(crate) transition_counter: u8,
    pub(crate) countdown: u8,
    pub(crate) previous_direction_bits: u16,
    pub(crate) previous_direction_bits2: u16,
    pub(crate) previous_screen_transition: u8,
}

impl OverworldTransitionState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        Self {
            edge_direction_bits: ram.read_word(OVERWORLD_SCREEN_TRANS_DIR_BITS),
            direction_bits: ram.read_word(OVERWORLD_SCREEN_TRANS_DIR_BITS2),
            direction_enum: ram_byte(ram, OVERWORLD_TRANSITION_DIR),
            screen_transition: ram.read_word(OVERWORLD_SCREEN_TRANSITION),
            transition_counter: ram_byte(ram, TRANSITION_COUNTER),
            countdown: ram_byte(ram, OW_COUNTDOWN_TRANSITION),
            previous_direction_bits: ram.read_word(OVERWORLD_SCREEN_TRANS_DIR_BITS_PREV),
            previous_direction_bits2: ram.read_word(OVERWORLD_SCREEN_TRANS_DIR_BITS2_PREV),
            previous_screen_transition: ram_byte(ram, OVERWORLD_SCREEN_TRANSITION_PREV),
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_word(OVERWORLD_SCREEN_TRANS_DIR_BITS, self.edge_direction_bits);
        ram.write_word(OVERWORLD_SCREEN_TRANS_DIR_BITS2, self.direction_bits);
        ram.write_byte(OVERWORLD_TRANSITION_DIR, self.direction_enum);
        ram.write_word(OVERWORLD_SCREEN_TRANSITION, self.screen_transition);
        ram.write_byte(TRANSITION_COUNTER, self.transition_counter);
        ram.write_byte(OW_COUNTDOWN_TRANSITION, self.countdown);
        ram.write_word(
            OVERWORLD_SCREEN_TRANS_DIR_BITS_PREV,
            self.previous_direction_bits,
        );
        ram.write_word(
            OVERWORLD_SCREEN_TRANS_DIR_BITS2_PREV,
            self.previous_direction_bits2,
        );
        ram.write_byte(
            OVERWORLD_SCREEN_TRANSITION_PREV,
            self.previous_screen_transition,
        );
    }

    pub(crate) fn edge_direction_bits(&self) -> u8 {
        self.edge_direction_bits as u8
    }

    pub(crate) fn direction_bits(&self) -> u8 {
        self.direction_bits as u8
    }

    pub(crate) fn direction_bits_word(&self) -> u16 {
        self.direction_bits
    }

    pub(crate) fn direction_enum(&self) -> u8 {
        self.direction_enum
    }

    pub(crate) fn has_direction_bits(&self) -> bool {
        self.direction_bits() != 0
    }

    pub(crate) fn screen_transition(&self) -> u8 {
        self.screen_transition as u8
    }

    #[cfg(test)]
    pub(crate) fn screen_transition_word(&self) -> u16 {
        self.screen_transition
    }

    pub(crate) fn countdown(&self) -> u8 {
        self.countdown
    }

    pub(crate) fn set_direction_bits(&mut self, value: u8) {
        self.direction_bits = (self.direction_bits & 0xff00) | u16::from(value);
    }

    pub(crate) fn set_direction_bits_word(&mut self, value: u16) {
        self.direction_bits = value;
    }

    pub(crate) fn clear_direction_bits(&mut self) {
        self.set_direction_bits(0);
    }

    pub(crate) fn clear_direction_bits_word(&mut self) {
        self.set_direction_bits_word(0);
    }

    pub(crate) fn and_direction_bits(&mut self, value: u8) {
        self.set_direction_bits(self.direction_bits() & value);
    }

    pub(crate) fn or_direction_bits(&mut self, value: u8) {
        self.set_direction_bits(self.direction_bits() | value);
    }

    pub(crate) fn or_direction_bits_word(&mut self, value: u16) -> u16 {
        let next = self.direction_bits_word() | value;
        self.set_direction_bits_word(next);
        next
    }

    pub(crate) fn set_edge_direction_bits(&mut self, value: u8) {
        self.edge_direction_bits = (self.edge_direction_bits & 0xff00) | u16::from(value);
    }

    pub(crate) fn set_edge_direction_bits_word(&mut self, value: u16) {
        self.edge_direction_bits = value;
    }

    pub(crate) fn clear_edge_direction_bits(&mut self) {
        self.set_edge_direction_bits(0);
    }

    pub(crate) fn set_direction_enum(&mut self, value: u8) {
        self.direction_enum = value;
    }

    pub(crate) fn set_screen_transition(&mut self, value: u8) {
        self.screen_transition = (self.screen_transition & 0xff00) | u16::from(value);
    }

    pub(crate) fn set_screen_transition_word(&mut self, value: u16) {
        self.screen_transition = value;
    }

    pub(crate) fn clear_screen_transition(&mut self) {
        self.set_screen_transition(0);
    }

    pub(crate) fn set_transition_counter(&mut self, value: u8) {
        self.transition_counter = value;
    }

    pub(crate) fn increment_transition_counter(&mut self) -> u8 {
        self.transition_counter = self.transition_counter.wrapping_add(1);
        self.transition_counter
    }

    pub(crate) fn set_countdown(&mut self, value: u8) {
        self.countdown = value;
    }

    pub(crate) fn decrement_countdown(&mut self) -> u8 {
        self.countdown = self.countdown.wrapping_sub(1);
        self.countdown
    }

    pub(crate) fn save_previous_direction_bits(&mut self) {
        self.previous_direction_bits = u16::from(self.edge_direction_bits());
        self.previous_direction_bits2 = self.direction_bits_word();
    }

    pub(crate) fn restore_previous_direction_bits(&mut self) {
        self.set_edge_direction_bits_word(self.previous_direction_bits);
        self.set_direction_bits_word(self.previous_direction_bits2);
    }

    pub(crate) fn set_previous_screen_transition(&mut self, value: u8) {
        self.previous_screen_transition = value;
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct OverworldState {
    pub(crate) event_info: OverworldEventInfoState,
    pub(crate) config_table: OverworldConfigTableState,
    pub(crate) map_ui: OverworldMapUiState,
    pub(crate) weather_vane: WeatherVaneState,
    pub(crate) bird_travel_destinations: BirdTravelDestinationsState,
    pub(crate) map_zoom: OverworldMapZoomState,
    pub(crate) screen_size: OverworldScreenSizeState,
    pub(crate) scroll_delta: OverworldScrollDeltaState,
    pub(crate) map16: OverworldMap16State,
    pub(crate) entrance: OverworldEntranceState,
    pub(crate) exit: OverworldExitState,
    pub(crate) transition: OverworldTransitionState,
}

impl OverworldState {
    wram_fields! {
        ram;
        native {
            event_info: OverworldEventInfoState::load_from_ram(ram),
            config_table: OverworldConfigTableState::load_from_ram(ram),
            map_ui: OverworldMapUiState::load_from_ram(ram),
            weather_vane: WeatherVaneState::load_from_ram(ram),
            bird_travel_destinations: BirdTravelDestinationsState::load_from_ram(ram),
            map_zoom: OverworldMapZoomState::load_from_ram(ram),
            screen_size: OverworldScreenSizeState::load_from_ram(ram),
            exit: OverworldExitState::load_from_ram(ram),
            transition: OverworldTransitionState::load_from_ram(ram),
        }
        mirrors {
            scroll_delta: OverworldScrollDeltaState::load_from_ram(ram),
            map16: OverworldMap16State::load_from_ram(ram),
            entrance: OverworldEntranceState::load_from_ram(ram),
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        self.event_info.write_to_ram(ram);
        self.config_table.write_to_ram(ram);
        self.map_ui.write_to_ram(ram);
        self.weather_vane.write_to_ram(ram);
        self.bird_travel_destinations.write_to_ram(ram);
        self.map_zoom.write_to_ram(ram);
        self.screen_size.write_to_ram(ram);
        self.scroll_delta.write_to_ram(ram);
        self.map16.write_to_ram(ram);
        self.entrance.write_to_ram(ram);
        self.exit.write_to_ram(ram);
        self.transition.write_to_ram(ram);
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct WorldRegionState {
    pub(crate) current_area_of_player: u16,
    pub(crate) overworld_area_index: u16,
    pub(crate) special_exit_area_index: u16,
    pub(crate) exit_area_index: u16,
    pub(crate) previous_screen_index: u16,
    pub(crate) overlay_index: u16,
    pub(crate) rng_seed: u8,
    pub(crate) dark_world_region_index: u8,
    pub(crate) area_changed_flag: u8,
    pub(crate) entrance_id: u8,
    pub(crate) overworld_entrance_value: u16,
}

impl WorldRegionState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        Self {
            current_area_of_player: ram.read_word(CURRENT_AREA_OF_PLAYER),
            overworld_area_index: ram.read_word(OVERWORLD_AREA_INDEX),
            special_exit_area_index: ram.read_word(OVERWORLD_AREA_INDEX_SPEXIT),
            exit_area_index: ram.read_word(OVERWORLD_AREA_INDEX_EXIT),
            previous_screen_index: ram.read_word(OVERWORLD_SCREEN_INDEX_PREV),
            overlay_index: ram.read_word(OVERLAY_INDEX),
            rng_seed: ram_byte(ram, RNG_SEED),
            dark_world_region_index: ram_byte(ram, IS_IN_DARK_WORLD_FLAG),
            area_changed_flag: ram_byte(ram, FLAG_OVERWORLD_AREA_CHANGED),
            entrance_id: ram_byte(ram, WHICH_ENTRANCE),
            overworld_entrance_value: ram.read_word(OW_ENTRANCE_VALUE),
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_word(CURRENT_AREA_OF_PLAYER, self.current_area_of_player);
        ram.write_word(OVERWORLD_AREA_INDEX, self.overworld_area_index);
        ram.write_word(OVERWORLD_AREA_INDEX_SPEXIT, self.special_exit_area_index);
        ram.write_word(OVERWORLD_AREA_INDEX_EXIT, self.exit_area_index);
        ram.write_word(OVERWORLD_SCREEN_INDEX_PREV, self.previous_screen_index);
        ram.write_word(OVERLAY_INDEX, self.overlay_index);
        ram.write_byte(RNG_SEED, self.rng_seed);
        ram.write_byte(IS_IN_DARK_WORLD_FLAG, self.dark_world_region_index);
        ram.write_byte(FLAG_OVERWORLD_AREA_CHANGED, self.area_changed_flag);
        ram.write_byte(WHICH_ENTRANCE, self.entrance_id);
        ram.write_word(OW_ENTRANCE_VALUE, self.overworld_entrance_value);
    }

    pub(crate) fn current_area_of_player(&self) -> u8 {
        self.current_area_of_player as u8
    }

    pub(crate) fn current_area_of_player_word(&self) -> u16 {
        self.current_area_of_player
    }

    pub(crate) fn overworld_area(&self) -> u16 {
        self.overworld_area_index
    }

    pub(crate) fn overworld_area_low(&self) -> u8 {
        self.overworld_area_index as u8
    }

    pub(crate) fn overworld_area_index(&self) -> u16 {
        self.overworld_area_index
    }

    pub(crate) fn overworld_area_index_word(&self) -> u16 {
        self.overworld_area_index
    }

    #[cfg(test)]
    pub(crate) fn spexit_area_index(&self) -> u16 {
        self.special_exit_area_index
    }

    pub(crate) fn prev_screen_index_word(&self) -> u16 {
        self.previous_screen_index
    }

    pub(crate) fn prev_screen_index_byte(&self) -> u8 {
        self.previous_screen_index as u8
    }

    pub(crate) fn overlay_index(&self) -> u8 {
        self.overlay_index as u8
    }

    pub(crate) fn rng_seed(&self) -> u8 {
        self.rng_seed
    }

    pub(crate) fn dark_world_region_index(&self) -> u8 {
        self.dark_world_region_index
    }

    pub(crate) fn is_in_dark_world(&self) -> bool {
        self.dark_world_region_index != 0
    }

    pub(crate) fn flag_overworld_area_changed(&self) -> bool {
        self.area_changed_flag != 0
    }

    pub(crate) fn which_entrance(&self) -> u8 {
        self.entrance_id
    }

    pub(crate) fn ow_entrance_value(&self) -> u16 {
        self.overworld_entrance_value
    }

    pub(crate) fn set_rng_seed(&mut self, value: u8) {
        self.rng_seed = value;
    }

    pub(crate) fn set_dark_world_region_index(&mut self, value: u8) {
        self.dark_world_region_index = value;
    }

    pub(crate) fn set_which_entrance(&mut self, value: u8) {
        self.entrance_id = value;
    }

    pub(crate) fn set_overworld_area_index(&mut self, value: u8) {
        self.overworld_area_index = (self.overworld_area_index & 0xff00) | u16::from(value);
    }

    pub(crate) fn set_overworld_area_index_word(&mut self, value: u16) {
        self.overworld_area_index = value;
    }

    pub(crate) fn set_current_area_of_player_word(&mut self, value: u16) {
        self.current_area_of_player = value;
    }

    pub(crate) fn set_flag_overworld_area_changed(&mut self, value: u8) {
        self.area_changed_flag = value;
    }

    pub(crate) fn clear_flag_overworld_area_changed(&mut self) {
        self.area_changed_flag = 0;
    }

    pub(crate) fn clear_overlay_index_word(&mut self) {
        self.overlay_index = 0;
    }

    pub(crate) fn set_overlay_index_word(&mut self, value: u16) {
        self.overlay_index = value;
    }

    pub(crate) fn set_overlay_high(&mut self, value: u8) {
        self.overlay_index = (self.overlay_index & 0x00ff) | (u16::from(value) << 8);
    }

    pub(crate) fn set_prev_screen_index_word(&mut self, value: u16) {
        self.previous_screen_index = value;
    }

    pub(crate) fn save_spexit_area_index(&mut self) {
        self.special_exit_area_index = self.overworld_area_index;
    }

    pub(crate) fn restore_spexit_area_index(&mut self) {
        self.overworld_area_index = self.special_exit_area_index;
    }

    pub(crate) fn save_exit_area_index(&mut self) {
        self.exit_area_index = self.overworld_area_index;
    }

    pub(crate) fn restore_exit_area_index(&mut self) {
        self.overworld_area_index = self.exit_area_index;
    }

    pub(crate) fn set_ow_entrance_value(&mut self, value: u16) {
        self.overworld_entrance_value = value;
    }
}

/// `RoomTag_GetHeartForPrize` stores 128 into `byte_7E04C2` when the prize starts falling.
pub(crate) const BOSS_PRIZE_GRAPHICS_COUNTDOWN_FRAMES: u8 = 128;

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct WorldTransientState {
    pub(crate) custom_spell_animation_flag: u8,
    pub(crate) allow_scroll_z: u8,
    pub(crate) boss_prize_graphics_countdown: u8,
    pub(crate) big_key_door_message_triggered: u16,
    pub(crate) savegame_master_sword_flags: u16,
    pub(crate) standing_in_doorway_cached: u8,
    pub(crate) cached_room_bounds_y_start: u16,
    pub(crate) cached_room_bounds_y_end: u16,
    pub(crate) cached_room_bounds_x_start: u16,
    pub(crate) cached_room_bounds_x_end: u16,
    pub(crate) overworld_peg_puzzle_progress: u16,
    pub(crate) overworld_hole_tilemap_position: u16,
    pub(crate) overworld_bomb_tile_sweep_x: u16,
    pub(crate) overworld_bomb_tile_sweep_y_end: u16,
    pub(crate) room_transitioning_flags: u8,
    pub(crate) tile_interaction_shared_flag: u8,
    pub(crate) quadrant_fullsize_x: u8,
    pub(crate) quadrant_fullsize_y: u8,
    pub(crate) cached_quadrant_fullsize_x: u8,
    pub(crate) cached_quadrant_fullsize_y: u8,
    pub(crate) special_exit_tilemap_layer_copy: u16,
    pub(crate) exit_tilemap_layer_copy: u16,
    pub(crate) move_overlay_counter: u8,
    pub(crate) overworld_hole_scan_step: u8,
    pub(crate) overworld_map16_stripe: [u16; OVERWORLD_MAP16_STRIPE_WORDS],
}

impl Default for WorldTransientState {
    fn default() -> Self {
        Self {
            custom_spell_animation_flag: 0,
            allow_scroll_z: 0,
            boss_prize_graphics_countdown: 0,
            big_key_door_message_triggered: 0,
            savegame_master_sword_flags: 0,
            standing_in_doorway_cached: 0,
            cached_room_bounds_y_start: 0,
            cached_room_bounds_y_end: 0,
            cached_room_bounds_x_start: 0,
            cached_room_bounds_x_end: 0,
            overworld_peg_puzzle_progress: 0,
            overworld_hole_tilemap_position: 0,
            overworld_bomb_tile_sweep_x: 0,
            overworld_bomb_tile_sweep_y_end: 0,
            room_transitioning_flags: 0,
            tile_interaction_shared_flag: 0,
            quadrant_fullsize_x: 0,
            quadrant_fullsize_y: 0,
            cached_quadrant_fullsize_x: 0,
            cached_quadrant_fullsize_y: 0,
            special_exit_tilemap_layer_copy: 0,
            exit_tilemap_layer_copy: 0,
            move_overlay_counter: 0,
            overworld_hole_scan_step: 0,
            overworld_map16_stripe: [0; OVERWORLD_MAP16_STRIPE_WORDS],
        }
    }
}

impl WorldTransientState {
    pub(crate) fn report_incoherent_with_ram(&self, ram: &[u8], main_module: u8) -> Vec<&'static str> {
        let fresh = Self::load_from_ram(ram);
        let mut out = Vec::new();
        macro_rules! check {
            ($field:ident) => {
                if self.$field != fresh.$field {
                    out.push(concat!("world.transient.", stringify!($field)));
                }
            };
        }
        check!(custom_spell_animation_flag);
        check!(allow_scroll_z);
        check!(boss_prize_graphics_countdown);
        check!(big_key_door_message_triggered);
        check!(savegame_master_sword_flags);
        check!(standing_in_doorway_cached);
        check!(cached_room_bounds_y_start);
        check!(cached_room_bounds_y_end);
        check!(cached_room_bounds_x_start);
        check!(cached_room_bounds_x_end);
        check!(overworld_peg_puzzle_progress);
        check!(overworld_hole_tilemap_position);
        check!(overworld_bomb_tile_sweep_x);
        check!(overworld_bomb_tile_sweep_y_end);
        check!(room_transitioning_flags);
        check!(tile_interaction_shared_flag);
        check!(quadrant_fullsize_x);
        check!(quadrant_fullsize_y);
        check!(cached_quadrant_fullsize_x);
        check!(cached_quadrant_fullsize_y);
        check!(special_exit_tilemap_layer_copy);
        check!(exit_tilemap_layer_copy);
        check!(move_overlay_counter);
        check!(overworld_hole_scan_step);
        // In the dungeon module the window is the object replacement table,
        // owned by DungeonObjectTrackingState; the stripe copy is stale there.
        if main_module != 7
            && self.overworld_map16_stripe != fresh.overworld_map16_stripe
        {
            out.push("world.transient.overworld_map16_stripe");
        }
        out
    }

    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        let mut overworld_map16_stripe = [0; OVERWORLD_MAP16_STRIPE_WORDS];
        for (index, tile) in overworld_map16_stripe.iter_mut().enumerate() {
            *tile = ram.read_word(DUNG_REPLACEMENT_TILE_STATE + index * 2);
        }
        Self {
            custom_spell_animation_flag: ram_byte(ram, FLAG_CUSTOM_SPELL_ANIM_ACTIVE),
            allow_scroll_z: ram_byte(ram, ALLOW_SCROLL_Z),
            boss_prize_graphics_countdown: ram_byte(ram, BOSS_PRIZE_GRAPHICS_COUNTDOWN),
            big_key_door_message_triggered: ram.read_word(BIG_KEY_DOOR_MESSAGE_TRIGGERED),
            savegame_master_sword_flags: ram.read_word(SAVEGAME_HAS_MASTER_SWORD_FLAGS),
            standing_in_doorway_cached: ram_byte(ram, IS_STANDING_IN_DOORWAY_CACHED),
            cached_room_bounds_y_start: ram.read_word(CACHED_ROOM_BOUNDS_Y_START),
            cached_room_bounds_y_end: ram.read_word(CACHED_ROOM_BOUNDS_Y_END),
            cached_room_bounds_x_start: ram.read_word(CACHED_ROOM_BOUNDS_X_START),
            cached_room_bounds_x_end: ram.read_word(CACHED_ROOM_BOUNDS_X_END),
            overworld_peg_puzzle_progress: ram.read_word(OVERWORLD_PEG_PUZZLE_PROGRESS),
            overworld_hole_tilemap_position: ram.read_word(OVERWORLD_HOLE_TILEMAP_POS),
            overworld_bomb_tile_sweep_x: ram.read_word(OVERWORLD_BOMB_TILE_SWEEP_X),
            overworld_bomb_tile_sweep_y_end: ram.read_word(OVERWORLD_BOMB_TILE_SWEEP_Y_END),
            room_transitioning_flags: ram_byte(ram, ROOM_TRANSITIONING_FLAGS),
            tile_interaction_shared_flag: ram_byte(ram, TILE_INTERACTION_SHARED_FLAG),
            quadrant_fullsize_x: ram_byte(ram, QUADRANT_FULLSIZE_X),
            quadrant_fullsize_y: ram_byte(ram, QUADRANT_FULLSIZE_Y),
            cached_quadrant_fullsize_x: ram_byte(ram, QUADRANT_FULLSIZE_X_CACHED),
            cached_quadrant_fullsize_y: ram_byte(ram, QUADRANT_FULLSIZE_X_CACHED + 1),
            special_exit_tilemap_layer_copy: ram.read_word(TM_COPY_SPEXIT),
            exit_tilemap_layer_copy: ram.read_word(TM_COPY_EXIT),
            move_overlay_counter: ram_byte(ram, MOVE_OVERLAY_CTR),
            overworld_hole_scan_step: ram_byte(ram, OVERWORLD_HOLE_SCAN_STEP),
            overworld_map16_stripe,
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        // 0x0500 is the dungeon object's replacement-tile table in module 7 and
        // the overworld map16 scratch table elsewhere. DungeonObjectTrackingState
        // is the sole owner while the dungeon module is active; projecting the
        // stale overworld copy here clobbers the dungeon table on every frame.
        // dung_replacement_tile_state (0x500) is NOT projected here at all. The bridge
        // setter already writes each word straight to RAM, and debug_assert_matches_ram
        // excludes the Vec, so the projection was pure redundancy -- and harmful: C's
        // overworld stripe loop walks `d = (d + 1) & 0x1f`, which deliberately overruns the
        // 16-word array into dung_object_pos_in_objdata (0x520), but C only writes there
        // DURING a stripe build. Re-stamping the window every frame pushed stale zeros over
        // that table (caught by ZELDA3_ASSERT_SCRATCH_CONFLICTS at 0x520/0x522/0x524).
        // Before being bounded to the stripe window this loop covered 0x400 words and wrote
        // 0x500..0xd00, straight through the sprite and overlord tables.
        self.write_scalar_fields_to_ram(ram);
    }

    /// Push the write-through stripe window. Only round-trip tests use this;
    /// production writes go straight to RAM in the bridge setter.
    #[cfg(test)]
    pub(crate) fn write_overworld_map16_stripe_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        for (index, tile) in self.overworld_map16_stripe.iter().enumerate() {
            ram.write_word(DUNG_REPLACEMENT_TILE_STATE + index * 2, *tile);
        }
    }

    pub(crate) fn write_scalar_fields_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_byte(
            FLAG_CUSTOM_SPELL_ANIM_ACTIVE,
            self.custom_spell_animation_flag,
        );
        ram.write_byte(ALLOW_SCROLL_Z, self.allow_scroll_z);
        ram.write_byte(
            BOSS_PRIZE_GRAPHICS_COUNTDOWN,
            self.boss_prize_graphics_countdown,
        );
        ram.write_word(
            BIG_KEY_DOOR_MESSAGE_TRIGGERED,
            self.big_key_door_message_triggered,
        );
        ram.write_word(
            SAVEGAME_HAS_MASTER_SWORD_FLAGS,
            self.savegame_master_sword_flags,
        );
        ram.write_byte(
            IS_STANDING_IN_DOORWAY_CACHED,
            self.standing_in_doorway_cached,
        );
        ram.write_word(CACHED_ROOM_BOUNDS_Y_START, self.cached_room_bounds_y_start);
        ram.write_word(CACHED_ROOM_BOUNDS_Y_END, self.cached_room_bounds_y_end);
        ram.write_word(CACHED_ROOM_BOUNDS_X_START, self.cached_room_bounds_x_start);
        ram.write_word(CACHED_ROOM_BOUNDS_X_END, self.cached_room_bounds_x_end);
        ram.write_word(
            OVERWORLD_PEG_PUZZLE_PROGRESS,
            self.overworld_peg_puzzle_progress,
        );
        ram.write_word(
            OVERWORLD_HOLE_TILEMAP_POS,
            self.overworld_hole_tilemap_position,
        );
        ram.write_word(
            OVERWORLD_BOMB_TILE_SWEEP_X,
            self.overworld_bomb_tile_sweep_x,
        );
        ram.write_word(
            OVERWORLD_BOMB_TILE_SWEEP_Y_END,
            self.overworld_bomb_tile_sweep_y_end,
        );
        ram.write_byte(ROOM_TRANSITIONING_FLAGS, self.room_transitioning_flags);
        ram.write_byte(
            TILE_INTERACTION_SHARED_FLAG,
            self.tile_interaction_shared_flag,
        );
        ram.write_byte(QUADRANT_FULLSIZE_X, self.quadrant_fullsize_x);
        ram.write_byte(QUADRANT_FULLSIZE_Y, self.quadrant_fullsize_y);
        ram.write_byte(QUADRANT_FULLSIZE_X_CACHED, self.cached_quadrant_fullsize_x);
        ram.write_byte(
            QUADRANT_FULLSIZE_X_CACHED + 1,
            self.cached_quadrant_fullsize_y,
        );
        // TM_COPY/TS_COPY (0x1c-0x1d) belong to DisplayState; only the exit
        // backups of the layer masks live here.
        ram.write_word(TM_COPY_SPEXIT, self.special_exit_tilemap_layer_copy);
        ram.write_word(TM_COPY_EXIT, self.exit_tilemap_layer_copy);
        ram.write_byte(MOVE_OVERLAY_CTR, self.move_overlay_counter);
        ram.write_byte(OVERWORLD_HOLE_SCAN_STEP, self.overworld_hole_scan_step);
    }

    pub(crate) fn flag_custom_spell_anim_active(&self) -> u8 {
        self.custom_spell_animation_flag
    }

    pub(crate) fn allow_scroll_z(&self) -> u8 {
        self.allow_scroll_z
    }

    /// Frames left before the falling boss prize swaps in its item graphics.
    pub(crate) fn boss_prize_graphics_countdown(&self) -> u8 {
        self.boss_prize_graphics_countdown
    }

    pub(crate) fn big_key_door_message_triggered(&self) -> u16 {
        self.big_key_door_message_triggered
    }

    pub(crate) fn savegame_has_master_sword_flags(&self) -> u16 {
        self.savegame_master_sword_flags
    }

    pub(crate) fn is_standing_in_doorway_cached(&self) -> u8 {
        self.standing_in_doorway_cached
    }

    pub(crate) fn cached_room_bounds_y_start(&self) -> u16 {
        self.cached_room_bounds_y_start
    }

    pub(crate) fn cached_room_bounds_y_end(&self) -> u16 {
        self.cached_room_bounds_y_end
    }

    pub(crate) fn cached_room_bounds_x_start(&self) -> u16 {
        self.cached_room_bounds_x_start
    }

    pub(crate) fn cached_room_bounds_x_end(&self) -> u16 {
        self.cached_room_bounds_x_end
    }

    pub(crate) fn room_transitioning_flags(&self) -> u8 {
        self.room_transitioning_flags
    }

    pub(crate) fn overworld_peg_puzzle_progress(&self) -> u16 {
        self.overworld_peg_puzzle_progress
    }

    pub(crate) fn overworld_hole_tilemap_pos(&self) -> u16 {
        self.overworld_hole_tilemap_position
    }

    pub(crate) fn quadrant_fullsize_x(&self) -> u8 {
        self.quadrant_fullsize_x
    }

    pub(crate) fn quadrant_fullsize_y(&self) -> u8 {
        self.quadrant_fullsize_y
    }

    pub(crate) fn horizontal_room_bounds_base_index(&self) -> usize {
        (self.quadrant_fullsize_x >> 1) as usize
    }

    pub(crate) fn vertical_room_bounds_base_index(&self) -> usize {
        (self.quadrant_fullsize_y >> 1) as usize
    }

    pub(crate) fn dungeon_quadrant_visit_index(
        &self,
        player_quadrant_y: u8,
        player_quadrant_x: u8,
    ) -> usize {
        ((self.quadrant_fullsize_y as usize) << 2)
            + ((self.quadrant_fullsize_x as usize) << 1)
            + player_quadrant_y as usize
            + player_quadrant_x as usize
    }

    pub(crate) fn overworld_map16_stripe_word(&self, index: usize) -> u16 {
        self.overworld_map16_stripe[index]
    }

    pub(crate) fn set_room_transitioning_flags(&mut self, value: u8) {
        self.room_transitioning_flags = value;
    }

    pub(crate) fn clear_custom_spell_animation(&mut self) {
        self.custom_spell_animation_flag = 0;
    }

    pub(crate) fn set_custom_spell_animation_active(&mut self) {
        self.custom_spell_animation_flag = 1;
    }

    pub(crate) fn set_allow_scroll_z(&mut self, value: u8) {
        self.allow_scroll_z = value;
    }

    pub(crate) fn set_cached_room_bounds(
        &mut self,
        y_start: u16,
        y_end: u16,
        x_start: u16,
        x_end: u16,
    ) {
        self.cached_room_bounds_y_start = y_start;
        self.cached_room_bounds_y_end = y_end;
        self.cached_room_bounds_x_start = x_start;
        self.cached_room_bounds_x_end = x_end;
    }

    pub(crate) fn set_standing_in_doorway_cached(&mut self, value: u8) {
        self.standing_in_doorway_cached = value;
    }

    pub(crate) fn clear_tile_interaction_shared_flag(&mut self) {
        self.tile_interaction_shared_flag = 0;
    }

    pub(crate) fn cache_quadrant_fullsize_state(&mut self) {
        self.cached_quadrant_fullsize_x = self.quadrant_fullsize_x;
        self.cached_quadrant_fullsize_y = self.quadrant_fullsize_y;
    }

    pub(crate) fn restore_quadrant_fullsize_from_cached(&mut self) {
        self.quadrant_fullsize_x = self.cached_quadrant_fullsize_x;
        self.quadrant_fullsize_y = self.cached_quadrant_fullsize_y;
    }

    pub(crate) fn set_quadrant_fullsize_x(&mut self, value: u8) {
        self.quadrant_fullsize_x = value;
    }

    pub(crate) fn set_quadrant_fullsize_y(&mut self, value: u8) {
        self.quadrant_fullsize_y = value;
    }

    pub(crate) fn set_fullsize_overworld_quadrants(&mut self) {
        self.quadrant_fullsize_x = 2;
        self.quadrant_fullsize_y = 2;
    }

    pub(crate) fn apply_dungeon_layout_quadrant_fullsize(
        &mut self,
        layout_flags: u8,
        horizontal_mask: u8,
        vertical_mask: u8,
        blast_wall_x_open: bool,
        blast_wall_y_open: bool,
    ) {
        self.apply_dungeon_layout_horizontal_fullsize(
            layout_flags,
            horizontal_mask,
            blast_wall_x_open,
        );
        self.apply_dungeon_layout_vertical_fullsize(layout_flags, vertical_mask, blast_wall_y_open);
    }

    pub(crate) fn apply_dungeon_layout_horizontal_fullsize(
        &mut self,
        layout_flags: u8,
        horizontal_mask: u8,
        blast_wall_x_open: bool,
    ) {
        self.quadrant_fullsize_x = if blast_wall_x_open || layout_flags & horizontal_mask == 0 {
            2
        } else {
            0
        };
    }

    pub(crate) fn apply_dungeon_layout_vertical_fullsize(
        &mut self,
        layout_flags: u8,
        vertical_mask: u8,
        blast_wall_y_open: bool,
    ) {
        self.quadrant_fullsize_y = if blast_wall_y_open || layout_flags & vertical_mask == 0 {
            2
        } else {
            0
        };
    }

    pub(crate) fn apply_reset_xy_quadrant_overrides(&mut self, reset_xy_flags: u16) {
        if reset_xy_flags as u8 != 0 {
            self.quadrant_fullsize_x = reset_xy_flags as u8;
        }
        if (reset_xy_flags >> 8) as u8 != 0 {
            self.quadrant_fullsize_y = (reset_xy_flags >> 8) as u8;
        }
    }

    pub(crate) fn force_horizontal_fullsize_for_blast_wall(&mut self) {
        self.quadrant_fullsize_x = 2;
    }

    pub(crate) fn force_vertical_fullsize_for_blast_wall(&mut self) {
        self.quadrant_fullsize_y = 2;
    }

    /// Save the display's live layer masks as the special-exit backup.
    pub(crate) fn save_spexit_tm_copy(&mut self, layer_masks: u16) {
        self.special_exit_tilemap_layer_copy = layer_masks;
    }

    pub(crate) fn special_exit_layer_masks(&self) -> u16 {
        self.special_exit_tilemap_layer_copy
    }

    /// Save the display's live layer masks as the dungeon-exit backup.
    pub(crate) fn save_exit_tm_copy(&mut self, layer_masks: u16) {
        self.exit_tilemap_layer_copy = layer_masks;
    }

    pub(crate) fn exit_layer_masks(&self) -> u16 {
        self.exit_tilemap_layer_copy
    }

    pub(crate) fn set_move_overlay_ctr(&mut self, value: u8) {
        self.move_overlay_counter = value;
    }

    pub(crate) fn set_overworld_hole_scan_step(&mut self, value: u8) {
        self.overworld_hole_scan_step = value;
    }

    pub(crate) fn set_overworld_peg_puzzle_progress(&mut self, value: u16) {
        self.overworld_peg_puzzle_progress = value;
    }

    pub(crate) fn set_overworld_hole_tilemap_pos(&mut self, value: u16) {
        self.overworld_hole_tilemap_position = value;
    }

    pub(crate) fn set_overworld_bomb_tile_sweep_x(&mut self, value: u16) {
        self.overworld_bomb_tile_sweep_x = value;
    }

    pub(crate) fn set_overworld_bomb_tile_sweep_y_end(&mut self, value: u16) {
        self.overworld_bomb_tile_sweep_y_end = value;
    }

    pub(crate) fn set_big_key_door_message_triggered(&mut self, value: u16) {
        self.big_key_door_message_triggered = value;
    }

    pub(crate) fn set_overworld_map16_stripe_word(&mut self, index: usize, value: u16) {
        self.overworld_map16_stripe[index] = value;
    }

    /// The boss room tag starts the prize's graphics countdown at 128 frames.
    pub(crate) fn begin_boss_prize_graphics_countdown(&mut self) {
        self.boss_prize_graphics_countdown = BOSS_PRIZE_GRAPHICS_COUNTDOWN_FRAMES;
    }

    pub(crate) fn decrement_boss_prize_graphics_countdown(&mut self) {
        self.boss_prize_graphics_countdown = self.boss_prize_graphics_countdown.wrapping_sub(1);
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct RoomBoundsState {
    pub(super) y_bounds: [u16; ROOM_BOUND_COUNT],
    pub(super) x_bounds: [u16; ROOM_BOUND_COUNT],
}

impl RoomBoundsState {
    // Four Y words followed by four X words. Overworld packed bounds alias
    // the Y words. A partial store must preserve the native sibling byte.
    pub(crate) fn owned_byte(&self, address: usize) -> Option<u8> {
        let offset = address.wrapping_sub(ROOM_BOUNDS);
        let axes = [&self.y_bounds, &self.x_bounds];
        let word = axes.get(offset / 8)?[(offset / 2) % ROOM_BOUND_COUNT];
        Some(word.to_le_bytes()[offset % 2])
    }

    pub(crate) fn write_owned_byte(&mut self, address: usize, value: u8) -> bool {
        let offset = address.wrapping_sub(ROOM_BOUNDS);
        let mut axes = [&mut self.y_bounds, &mut self.x_bounds];
        let Some(axis) = axes.get_mut(offset / 8) else {
            return false;
        };
        let word = &mut axis[(offset / 2) % ROOM_BOUND_COUNT];
        let mut bytes = word.to_le_bytes();
        bytes[offset % 2] = value;
        *word = u16::from_le_bytes(bytes);
        true
    }

    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        let mut y_bounds = [0; ROOM_BOUND_COUNT];
        let mut x_bounds = [0; ROOM_BOUND_COUNT];
        for index in 0..ROOM_BOUND_COUNT {
            y_bounds[index] = ram.read_word(ROOM_BOUNDS + index * 2);
            x_bounds[index] = ram.read_word(ROOM_BOUNDS + 8 + index * 2);
        }
        Self { y_bounds, x_bounds }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        for index in 0..ROOM_BOUND_COUNT {
            ram.write_word(ROOM_BOUNDS + index * 2, self.y_bounds[index]);
            ram.write_word(ROOM_BOUNDS + 8 + index * 2, self.x_bounds[index]);
        }
    }

    pub(crate) fn y_bound(&self, index: usize) -> u16 {
        self.y_bounds.get(index).copied().unwrap_or(0)
    }

    pub(crate) fn x_bound(&self, index: usize) -> u16 {
        self.x_bounds.get(index).copied().unwrap_or(0)
    }

    pub(crate) fn packed_bound(&self, index: usize) -> u16 {
        self.y_bound(index)
    }

    pub(crate) fn packed_top(&self) -> u16 {
        self.packed_bound(0)
    }

    pub(crate) fn packed_bottom(&self) -> u16 {
        self.packed_bound(1)
    }

    pub(crate) fn packed_left(&self) -> u16 {
        self.packed_bound(2)
    }

    pub(crate) fn packed_right(&self) -> u16 {
        self.packed_bound(3)
    }

    pub(crate) fn set_y_bound(&mut self, index: usize, value: u16) {
        if let Some(bound) = self.y_bounds.get_mut(index) {
            *bound = value;
        }
    }

    pub(crate) fn set_x_bound(&mut self, index: usize, value: u16) {
        if let Some(bound) = self.x_bounds.get_mut(index) {
            *bound = value;
        }
    }

    pub(crate) fn set_packed_bounds(&mut self, top: u16, bottom: u16, left: u16, right: u16) {
        self.y_bounds = [top, bottom, left, right];
    }

    pub(crate) fn restore_from_cached_safe_return_bounds(
        &mut self,
        y_start: u16,
        y_end: u16,
        x_start: u16,
        x_end: u16,
    ) {
        self.set_y_bound(0, y_start);
        self.set_y_bound(2, y_end);
        self.set_x_bound(0, x_start);
        self.set_x_bound(2, x_end);
    }

    pub(crate) fn add_y_bounds_a(&mut self, value: u16) {
        for index in [0, 2] {
            self.y_bounds[index] = self.y_bounds[index].wrapping_add(value);
        }
    }

    pub(crate) fn add_y_bounds_b(&mut self, value: u16) {
        for index in [1, 3] {
            self.y_bounds[index] = self.y_bounds[index].wrapping_add(value);
        }
    }

    pub(crate) fn add_x_bounds_a(&mut self, value: u16) {
        for index in [0, 2] {
            self.x_bounds[index] = self.x_bounds[index].wrapping_add(value);
        }
    }

    pub(crate) fn add_x_bounds_b(&mut self, value: u16) {
        for index in [1, 3] {
            self.x_bounds[index] = self.x_bounds[index].wrapping_add(value);
        }
    }
}

