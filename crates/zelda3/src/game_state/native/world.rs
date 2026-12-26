use super::ram_byte;
use crate::game_state::constants::*;
use crate::game_state::native::ram_target::RamTarget;
use crate::types::{read_le_u16, write_le_u16};

const BIRD_TRAVEL_DESTINATION_SLOTS: usize = 16;
const BIRD_TRAVEL_STATUS_SLOTS: usize = 16;
const OVERWORLD_EVENT_INFO_SCREENS: usize = 160;
const OVERWORLD_CONFIG_SCREENS: usize = 160;
const OVERWORLD_SPRITE_GFX_SCREENS: usize =
    OVERWORLD_SPRITE_PALETTE_TABLE - OVERWORLD_SPRITE_GFX_TABLE;
const ROOM_BOUND_COUNT: usize = 4;
const SCROLL_TARGET_COUNT: usize = 4;
const SCROLL_COUNTER_COUNT: usize = 4;
/// The overworld map16 stripe scratch. C walks it as `d = (d + 1) & 0x1f`
/// over the dungeon replacement table's first 32 words, so this window is
/// all the overworld owns of that bank.
pub(crate) const OVERWORLD_MAP16_STRIPE_WORDS: usize = 0x20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OverworldMap16SourcePage {
    Main,
    Overlay,
}

impl OverworldMap16SourcePage {
    fn base_address(self) -> usize {
        match self {
            Self::Main => 0x2000,
            Self::Overlay => 0x4000,
        }
    }
}

pub(crate) struct OverworldMap16Decode<'a> {
    ram: &'a [u8],
}

impl<'a> OverworldMap16Decode<'a> {
    pub(crate) fn new(ram: &'a [u8]) -> Self {
        Self { ram }
    }

    pub(crate) fn source_word(&self, index: usize) -> u16 {
        read_le_u16(self.ram, OVERWORLD_MAP16_DECODE_SRC + index)
    }

    pub(crate) fn source_page_word(&self, page: OverworldMap16SourcePage, offset: usize) -> u16 {
        read_le_u16(self.ram, page.base_address() + offset)
    }

    pub(crate) fn decode_last(&self) -> u16 {
        read_le_u16(self.ram, MAP16_DECODE_LAST)
    }
}

pub(crate) struct OverworldMap16DecodeScratch;

impl OverworldMap16DecodeScratch {
    pub(crate) fn copy_source_from(ram: &mut [u8], data: &[u8]) {
        ram[OVERWORLD_MAP16_DECODE_SRC..OVERWORLD_MAP16_DECODE_SRC + data.len()]
            .copy_from_slice(data);
    }

    pub(crate) fn copy_scratch_to_source_words_high(ram: &mut [u8], len: usize) {
        for i in 0..len {
            ram[OVERWORLD_MAP16_DECODE_SRC + 1 + i * 2] = ram[OVERWORLD_DECOMP_BUFFER + i];
        }
    }

    pub(crate) fn copy_scratch_to_source_words_low(ram: &mut [u8], len: usize) {
        for i in 0..len {
            ram[OVERWORLD_MAP16_DECODE_SRC + i * 2] = ram[OVERWORLD_DECOMP_BUFFER + i];
        }
    }

    pub(crate) fn decode_block_fill(ram: &mut [u8], dst: usize, table: &[u8], x: usize) {
        ram[dst] = table[x];
        ram[dst + 2] = table[x + 1];
        ram[dst + 4] = table[x + 2];
        ram[dst + 6] = table[x + 3];
        let packed0 = table[x + 4];
        let packed1 = table[x + 5];
        ram[dst + 1] = packed0 >> 4;
        ram[dst + 3] = packed0 & 0x0f;
        ram[dst + 5] = packed1 >> 4;
        ram[dst + 7] = packed1 & 0x0f;
    }

    pub(crate) fn set_decode_last(ram: &mut [u8], value: u16) {
        write_le_u16(ram, MAP16_DECODE_LAST, value);
    }

    pub(crate) fn set_decode_tmp(ram: &mut [u8], value: u16) {
        write_le_u16(ram, MAP16_DECODE_WORK_WORD, value);
    }

    pub(crate) fn write_decoded_map32_to_bg2_tilemap<R: RamTarget + ?Sized>(
        ram: &mut R,
        dst: usize,
        idx: usize,
    ) {
        let v0 = ram.read_word(MAP16_DECODE_0 + idx);
        let v1 = ram.read_word(MAP16_DECODE_1 + idx);
        let v2 = ram.read_word(MAP16_DECODE_2 + idx);
        let v3 = ram.read_word(MAP16_DECODE_3 + idx);
        ram.write_word(dst, v0);
        ram.write_word(dst + 128, v2);
        ram.write_word(dst + 2, v1);
        ram.write_word(dst + 130, v3);
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct WorldLocationState {
    pub(crate) dungeon_room: u16,
    pub(crate) overworld_screen: u16,
    pub(crate) indoor_flag: u8,
}

impl WorldLocationState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        Self {
            dungeon_room: ram.read_word(DUNGEON_ROOM),
            overworld_screen: ram.read_word(OVERWORLD_SCREEN_INDEX),
            indoor_flag: ram_byte(ram, PLAYER_IS_INDOORS),
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_word(DUNGEON_ROOM, self.dungeon_room);
        ram.write_word(OVERWORLD_SCREEN_INDEX, self.overworld_screen);
        ram.write_byte(PLAYER_IS_INDOORS, self.indoor_flag);
    }

    pub(crate) fn dungeon_room(&self) -> u16 {
        self.dungeon_room
    }

    pub(crate) fn dungeon_room_index(&self) -> u8 {
        self.dungeon_room as u8
    }

    pub(crate) fn overworld_screen(&self) -> u16 {
        self.overworld_screen
    }

    pub(crate) fn overworld_screen_index(&self) -> u8 {
        self.overworld_screen as u8
    }

    pub(crate) fn indoor_flag(&self) -> u8 {
        self.indoor_flag
    }

    pub(crate) fn is_indoors(&self) -> bool {
        self.indoor_flag != 0
    }

    pub(crate) fn is_outdoors(&self) -> bool {
        !self.is_indoors()
    }

    pub(crate) fn set_dungeon_room(&mut self, value: u16) {
        self.dungeon_room = value;
    }

    pub(crate) fn set_dungeon_room_index(&mut self, value: u8) {
        self.dungeon_room = (self.dungeon_room & 0xff00) | u16::from(value);
    }

    pub(crate) fn increment_dungeon_room_index_by(&mut self, value: u8) -> u8 {
        let next = self.dungeon_room_index().wrapping_add(value);
        self.set_dungeon_room_index(next);
        next
    }

    pub(crate) fn decrement_dungeon_room_index_by(&mut self, value: u8) -> u8 {
        let next = self.dungeon_room_index().wrapping_sub(value);
        self.set_dungeon_room_index(next);
        next
    }

    pub(crate) fn set_overworld_screen(&mut self, value: u8) {
        self.overworld_screen = (self.overworld_screen & 0xff00) | u16::from(value);
    }

    pub(crate) fn set_overworld_screen_word(&mut self, value: u16) {
        self.overworld_screen = value;
    }

    pub(crate) fn set_indoor_flag(&mut self, value: u8) {
        self.indoor_flag = value;
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct WorldScrollState {
    // BG scroll copy2 (0xe0/0xe2/0xe6/0xe8) now lives solely in PpuScrollCopyState.
    pub(crate) bg1_x_offset: u16,
    pub(crate) bg1_y_offset: u16,
    // camera_x/camera_y (0x61c/0x618) now live solely in WorldCameraBoundariesState
    // (camera_x_coord_scroll_low/camera_y_coord_scroll_low), the authoritative
    // owner written by the dungeon/overworld camera logic.
    pub(crate) overworld_offset_base_x: u16,
    pub(crate) overworld_offset_base_y: u16,
    pub(crate) overworld_offset_mask_x: u16,
    pub(crate) overworld_offset_mask_y: u16,
}

impl WorldScrollState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        Self {
            bg1_x_offset: ram.read_word(BG1_X_OFFSET),
            bg1_y_offset: ram.read_word(BG1_Y_OFFSET),
            overworld_offset_base_x: ram.read_word(OVERWORLD_OFFSET_BASE_X),
            overworld_offset_base_y: ram.read_word(OVERWORLD_OFFSET_BASE_Y),
            overworld_offset_mask_x: ram.read_word(OVERWORLD_OFFSET_MASK_X),
            overworld_offset_mask_y: ram.read_word(OVERWORLD_OFFSET_MASK_Y),
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_word(BG1_X_OFFSET, self.bg1_x_offset);
        ram.write_word(BG1_Y_OFFSET, self.bg1_y_offset);
        ram.write_word(OVERWORLD_OFFSET_BASE_X, self.overworld_offset_base_x);
        ram.write_word(OVERWORLD_OFFSET_BASE_Y, self.overworld_offset_base_y);
        ram.write_word(OVERWORLD_OFFSET_MASK_X, self.overworld_offset_mask_x);
        ram.write_word(OVERWORLD_OFFSET_MASK_Y, self.overworld_offset_mask_y);
        // The camera boundary words (0x602-0x606, C's `ow_scroll_vars0`) belong to
        // RoomBoundsState; this state neither models nor projects them.
    }

    pub(crate) fn bg1_x_offset(&self) -> u16 {
        self.bg1_x_offset
    }

    pub(crate) fn bg1_y_offset(&self) -> u16 {
        self.bg1_y_offset
    }

    #[cfg(test)]
    pub(crate) fn bg1_offset_mask(&self) -> u16 {
        self.bg1_x_offset | self.bg1_y_offset
    }

    pub(crate) fn overworld_offset_base_x(&self) -> u16 {
        self.overworld_offset_base_x
    }

    pub(crate) fn overworld_offset_base_y(&self) -> u16 {
        self.overworld_offset_base_y
    }

    pub(crate) fn overworld_offset_mask_x(&self) -> u16 {
        self.overworld_offset_mask_x
    }

    pub(crate) fn overworld_offset_mask_y(&self) -> u16 {
        self.overworld_offset_mask_y
    }

    pub(crate) fn set_bg1_x_offset(&mut self, value: u16) {
        self.bg1_x_offset = value;
    }

    pub(crate) fn set_bg1_y_offset(&mut self, value: u16) {
        self.bg1_y_offset = value;
    }

    pub(crate) fn set_bg1_offsets(&mut self, x: u16, y: u16) {
        self.bg1_x_offset = x;
        self.bg1_y_offset = y;
    }

    #[cfg(test)]
    pub(crate) fn clear_bg1_offsets(&mut self) {
        self.set_bg1_offsets(0, 0);
    }

    pub(crate) fn set_overworld_offset_base_y(&mut self, value: u16) {
        self.overworld_offset_base_y = value;
    }

    pub(crate) fn set_overworld_offset_base_x(&mut self, value: u16) {
        self.overworld_offset_base_x = value;
    }

    pub(crate) fn set_overworld_offset_mask_y(&mut self, value: u16) {
        self.overworld_offset_mask_y = value;
    }

    pub(crate) fn set_overworld_offset_mask_x(&mut self, value: u16) {
        self.overworld_offset_mask_x = value;
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct WorldCameraBoundariesState {
    pub(crate) camera_y_low: u16,
    pub(crate) camera_y_hi: u16,
    pub(crate) camera_x_low: u16,
    pub(crate) camera_x_hi: u16,
    pub(crate) scroll_targets: [u16; SCROLL_TARGET_COUNT],
    pub(crate) cached_scroll_targets: [u16; SCROLL_TARGET_COUNT],
    pub(crate) special_exit_scroll_targets: [u16; SCROLL_TARGET_COUNT],
    pub(crate) exit_scroll_targets: [u16; SCROLL_TARGET_COUNT],
    pub(crate) scroll_counters: [u16; SCROLL_COUNTER_COUNT],
    pub(crate) special_exit_scroll_counters: [u16; SCROLL_COUNTER_COUNT],
    pub(crate) exit_scroll_counters: [u16; SCROLL_COUNTER_COUNT],
    pub(crate) special_exit_camera_y_low: u16,
    pub(crate) special_exit_camera_x_low: u16,
    pub(crate) exit_camera_y_low: u16,
    pub(crate) exit_camera_x_low: u16,
    pub(crate) cached_camera_y_low: u16,
    pub(crate) cached_camera_x_low: u16,
    pub(crate) exit_room_bounds_y_start: u16,
    pub(crate) exit_room_bounds_y_end: u16,
    pub(crate) exit_room_bounds_x_start: u16,
    pub(crate) exit_room_bounds_x_end: u16,
    pub(crate) special_exit_room_bounds_y_start: u16,
    pub(crate) special_exit_room_bounds_y_end: u16,
    pub(crate) special_exit_room_bounds_x_start: u16,
    pub(crate) special_exit_room_bounds_x_end: u16,
}

impl WorldCameraBoundariesState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        Self {
            camera_y_low: ram.read_word(CAMERA_Y_COORD_SCROLL_LOW),
            camera_y_hi: ram.read_word(CAMERA_Y_COORD_SCROLL_HI),
            camera_x_low: ram.read_word(CAMERA_X_COORD_SCROLL_LOW),
            camera_x_hi: ram.read_word(CAMERA_X_COORD_SCROLL_HI),
            scroll_targets: read_scroll_targets(ram, UP_DOWN_SCROLL_TARGET),
            cached_scroll_targets: [
                ram.read_word(UP_DOWN_SCROLL_TARGET_CACHED),
                ram.read_word(UP_DOWN_SCROLL_TARGET_END_CACHED),
                ram.read_word(LEFT_RIGHT_SCROLL_TARGET_CACHED),
                ram.read_word(LEFT_RIGHT_SCROLL_TARGET_END_CACHED),
            ],
            special_exit_scroll_targets: read_scroll_targets(ram, UP_DOWN_SCROLL_TARGET_SPEXIT),
            exit_scroll_targets: read_scroll_targets(ram, UP_DOWN_SCROLL_TARGET_EXIT),
            scroll_counters: read_scroll_counters(ram, OVERWORLD_SCROLL_UP_COUNTER),
            special_exit_scroll_counters: read_scroll_counters(
                ram,
                OVERWORLD_SCROLL_UP_COUNTER_SPEXIT,
            ),
            exit_scroll_counters: read_scroll_counters(ram, OVERWORLD_SCROLL_UP_COUNTER_EXIT),
            special_exit_camera_y_low: ram.read_word(CAMERA_Y_COORD_SCROLL_LOW_SPEXIT),
            special_exit_camera_x_low: ram.read_word(CAMERA_X_COORD_SCROLL_LOW_SPEXIT),
            exit_camera_y_low: ram.read_word(CAMERA_Y_COORD_SCROLL_LOW_EXIT),
            exit_camera_x_low: ram.read_word(CAMERA_X_COORD_SCROLL_LOW_EXIT),
            cached_camera_y_low: ram.read_word(CAMERA_Y_COORD_SCROLL_LOW_CACHED),
            cached_camera_x_low: ram.read_word(CAMERA_X_COORD_SCROLL_LOW_CACHED),
            exit_room_bounds_y_start: ram.read_word(OW_SCROLL_VARS0_EXIT),
            exit_room_bounds_y_end: ram.read_word(OW_SCROLL_VARS0_EXIT + 2),
            exit_room_bounds_x_start: ram.read_word(OW_SCROLL_VARS0_EXIT + 4),
            exit_room_bounds_x_end: ram.read_word(OW_SCROLL_VARS0_EXIT + 6),
            special_exit_room_bounds_y_start: ram.read_word(SPECIAL_EXIT_ROOM_BOUNDS_Y_START),
            special_exit_room_bounds_y_end: ram.read_word(SPECIAL_EXIT_ROOM_BOUNDS_Y_END),
            special_exit_room_bounds_x_start: ram.read_word(SPECIAL_EXIT_ROOM_BOUNDS_X_START),
            special_exit_room_bounds_x_end: ram.read_word(SPECIAL_EXIT_ROOM_BOUNDS_X_END),
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_word(CAMERA_Y_COORD_SCROLL_LOW, self.camera_y_low);
        ram.write_word(CAMERA_Y_COORD_SCROLL_HI, self.camera_y_hi);
        ram.write_word(CAMERA_X_COORD_SCROLL_LOW, self.camera_x_low);
        ram.write_word(CAMERA_X_COORD_SCROLL_HI, self.camera_x_hi);
        write_scroll_targets(ram, UP_DOWN_SCROLL_TARGET, self.scroll_targets);
        ram.write_word(UP_DOWN_SCROLL_TARGET_CACHED, self.cached_scroll_targets[0]);
        ram.write_word(
            UP_DOWN_SCROLL_TARGET_END_CACHED,
            self.cached_scroll_targets[1],
        );
        ram.write_word(
            LEFT_RIGHT_SCROLL_TARGET_CACHED,
            self.cached_scroll_targets[2],
        );
        ram.write_word(
            LEFT_RIGHT_SCROLL_TARGET_END_CACHED,
            self.cached_scroll_targets[3],
        );
        write_scroll_targets(
            ram,
            UP_DOWN_SCROLL_TARGET_SPEXIT,
            self.special_exit_scroll_targets,
        );
        write_scroll_targets(ram, UP_DOWN_SCROLL_TARGET_EXIT, self.exit_scroll_targets);
        write_scroll_counters(ram, OVERWORLD_SCROLL_UP_COUNTER, self.scroll_counters);
        write_scroll_counters(
            ram,
            OVERWORLD_SCROLL_UP_COUNTER_SPEXIT,
            self.special_exit_scroll_counters,
        );
        write_scroll_counters(
            ram,
            OVERWORLD_SCROLL_UP_COUNTER_EXIT,
            self.exit_scroll_counters,
        );
        ram.write_word(
            CAMERA_Y_COORD_SCROLL_LOW_SPEXIT,
            self.special_exit_camera_y_low,
        );
        ram.write_word(
            CAMERA_X_COORD_SCROLL_LOW_SPEXIT,
            self.special_exit_camera_x_low,
        );
        ram.write_word(CAMERA_Y_COORD_SCROLL_LOW_EXIT, self.exit_camera_y_low);
        ram.write_word(CAMERA_X_COORD_SCROLL_LOW_EXIT, self.exit_camera_x_low);
        ram.write_word(CAMERA_Y_COORD_SCROLL_LOW_CACHED, self.cached_camera_y_low);
        ram.write_word(CAMERA_X_COORD_SCROLL_LOW_CACHED, self.cached_camera_x_low);
        ram.write_word(OW_SCROLL_VARS0_EXIT, self.exit_room_bounds_y_start);
        ram.write_word(OW_SCROLL_VARS0_EXIT + 2, self.exit_room_bounds_y_end);
        ram.write_word(OW_SCROLL_VARS0_EXIT + 4, self.exit_room_bounds_x_start);
        ram.write_word(OW_SCROLL_VARS0_EXIT + 6, self.exit_room_bounds_x_end);
        ram.write_word(
            SPECIAL_EXIT_ROOM_BOUNDS_Y_START,
            self.special_exit_room_bounds_y_start,
        );
        ram.write_word(
            SPECIAL_EXIT_ROOM_BOUNDS_Y_END,
            self.special_exit_room_bounds_y_end,
        );
        ram.write_word(
            SPECIAL_EXIT_ROOM_BOUNDS_X_START,
            self.special_exit_room_bounds_x_start,
        );
        ram.write_word(
            SPECIAL_EXIT_ROOM_BOUNDS_X_END,
            self.special_exit_room_bounds_x_end,
        );
    }

    pub(crate) fn camera_y_coord_scroll_low(&self) -> u16 {
        self.camera_y_low
    }

    pub(crate) fn camera_y_coord_scroll_hi(&self) -> u16 {
        self.camera_y_hi
    }

    pub(crate) fn camera_x_coord_scroll_low(&self) -> u16 {
        self.camera_x_low
    }

    pub(crate) fn camera_x_coord_scroll_hi(&self) -> u16 {
        self.camera_x_hi
    }

    pub(crate) fn up_down_scroll_target(&self, index: usize) -> u16 {
        self.scroll_targets[index]
    }

    pub(crate) fn overworld_scroll_counter_for_axis(&self, ya: usize) -> u16 {
        self.scroll_counters[ya]
    }

    #[cfg(test)]
    pub(crate) fn spexit_camera_y_scroll_low(&self) -> u16 {
        self.special_exit_camera_y_low
    }

    #[cfg(test)]
    pub(crate) fn spexit_camera_x_scroll_low(&self) -> u16 {
        self.special_exit_camera_x_low
    }

    pub(crate) fn spexit_room_bound_y_start(&self) -> u16 {
        self.special_exit_room_bounds_y_start
    }

    pub(crate) fn spexit_room_bound_y_end(&self) -> u16 {
        self.special_exit_room_bounds_y_end
    }

    pub(crate) fn spexit_room_bound_x_start(&self) -> u16 {
        self.special_exit_room_bounds_x_start
    }

    pub(crate) fn spexit_room_bound_x_end(&self) -> u16 {
        self.special_exit_room_bounds_x_end
    }

    pub(crate) fn exit_room_bound_y_start(&self) -> u16 {
        self.exit_room_bounds_y_start
    }

    pub(crate) fn exit_room_bound_y_end(&self) -> u16 {
        self.exit_room_bounds_y_end
    }

    pub(crate) fn exit_room_bound_x_start(&self) -> u16 {
        self.exit_room_bounds_x_start
    }

    pub(crate) fn exit_room_bound_x_end(&self) -> u16 {
        self.exit_room_bounds_x_end
    }

    pub(crate) fn set_camera_y_coord_scroll_low(&mut self, value: u16) {
        self.camera_y_low = value;
    }

    pub(crate) fn set_camera_y_coord_scroll_hi(&mut self, value: u16) {
        self.camera_y_hi = value;
    }

    pub(crate) fn set_camera_x_coord_scroll_low(&mut self, value: u16) {
        self.camera_x_low = value;
    }

    pub(crate) fn set_camera_x_coord_scroll_hi(&mut self, value: u16) {
        self.camera_x_hi = value;
    }

    pub(crate) fn add_camera_scroll_for_axis(&mut self, horizontal: bool, delta: i16) -> u16 {
        if horizontal {
            self.camera_x_hi = self.camera_x_hi.wrapping_add_signed(delta);
            self.camera_x_low = self.camera_x_hi.wrapping_add(2);
            self.camera_x_hi
        } else {
            self.camera_y_hi = self.camera_y_hi.wrapping_add_signed(delta);
            self.camera_y_low = self.camera_y_hi.wrapping_add(2);
            self.camera_y_hi
        }
    }

    pub(crate) fn set_camera_scroll_from_link_for_axis(&mut self, horizontal: bool, value: u16) {
        if horizontal {
            self.camera_x_hi = value;
            self.camera_x_low = value.wrapping_add(2);
        } else {
            self.camera_y_hi = value;
            self.camera_y_low = value.wrapping_add(2);
        }
    }

    pub(crate) fn set_scroll_target(&mut self, index: usize, value: u16) {
        self.scroll_targets[index] = value;
    }

    pub(crate) fn set_up_down_scroll_target(&mut self, value: u16) {
        self.set_scroll_target(0, value);
    }

    pub(crate) fn set_up_down_scroll_target_end(&mut self, value: u16) {
        self.set_scroll_target(1, value);
    }

    pub(crate) fn set_left_right_scroll_target(&mut self, value: u16) {
        self.set_scroll_target(2, value);
    }

    pub(crate) fn set_left_right_scroll_target_end(&mut self, value: u16) {
        self.set_scroll_target(3, value);
    }

    pub(crate) fn cache_scroll_targets(&mut self) {
        self.cached_scroll_targets = self.scroll_targets;
    }

    pub(crate) fn cache_camera_scroll(&mut self) {
        self.cached_camera_y_low = self.camera_y_low;
        self.cached_camera_x_low = self.camera_x_low;
    }

    pub(crate) fn restore_scroll_targets_from_cached(&mut self) {
        self.scroll_targets = self.cached_scroll_targets;
    }

    pub(crate) fn set_overworld_scroll_counter_for_axis(&mut self, ya: usize, value: u16) {
        self.scroll_counters[ya] = value;
    }

    pub(crate) fn set_overworld_scroll_up_counter(&mut self, value: u16) {
        self.set_overworld_scroll_counter_for_axis(0, value);
    }

    pub(crate) fn set_overworld_scroll_down_counter(&mut self, value: u16) {
        self.set_overworld_scroll_counter_for_axis(1, value);
    }

    pub(crate) fn set_overworld_scroll_left_counter(&mut self, value: u16) {
        self.set_overworld_scroll_counter_for_axis(2, value);
    }

    pub(crate) fn set_overworld_scroll_right_counter(&mut self, value: u16) {
        self.set_overworld_scroll_counter_for_axis(3, value);
    }

    pub(crate) fn clear_opposed_scroll_counters(&mut self, ya: usize) {
        self.scroll_counters[ya] = 0;
        self.scroll_counters[ya ^ 1] = 0;
    }

    pub(crate) fn set_opposed_scroll_counter_pair(&mut self, ya: usize, value: u16) {
        self.scroll_counters[ya] = value;
        self.scroll_counters[ya ^ 1] = (0u16).wrapping_sub(value);
    }

    pub(crate) fn set_special_exit_room_bounds(
        &mut self,
        y_start: u16,
        y_end: u16,
        x_start: u16,
        x_end: u16,
    ) {
        self.special_exit_room_bounds_y_start = y_start;
        self.special_exit_room_bounds_y_end = y_end;
        self.special_exit_room_bounds_x_start = x_start;
        self.special_exit_room_bounds_x_end = x_end;
    }

    pub(crate) fn save_exit_room_bounds(
        &mut self,
        y_start: u16,
        y_end: u16,
        x_start: u16,
        x_end: u16,
    ) {
        self.exit_room_bounds_y_start = y_start;
        self.exit_room_bounds_y_end = y_end;
        self.exit_room_bounds_x_start = x_start;
        self.exit_room_bounds_x_end = x_end;
    }

    pub(crate) fn copy_spexit_scroll_targets(&mut self) {
        self.special_exit_scroll_targets = self.scroll_targets;
    }

    pub(crate) fn copy_spexit_scroll_counters(&mut self) {
        self.special_exit_scroll_counters = self.scroll_counters;
    }

    pub(crate) fn restore_spexit_scroll_targets(&mut self) {
        self.scroll_targets = self.special_exit_scroll_targets;
    }

    pub(crate) fn restore_spexit_scroll_counters(&mut self) {
        self.scroll_counters = self.special_exit_scroll_counters;
    }

    pub(crate) fn copy_exit_scroll_targets(&mut self) {
        self.exit_scroll_targets = self.scroll_targets;
    }

    pub(crate) fn copy_exit_scroll_counters(&mut self) {
        self.exit_scroll_counters = self.scroll_counters;
    }

    pub(crate) fn restore_exit_scroll_targets(&mut self) {
        self.scroll_targets = self.exit_scroll_targets;
    }

    pub(crate) fn restore_exit_scroll_counters(&mut self) {
        self.scroll_counters = self.exit_scroll_counters;
    }

    pub(crate) fn save_spexit_camera_coords(&mut self) {
        self.special_exit_camera_y_low = self.camera_y_low;
        self.special_exit_camera_x_low = self.camera_x_low;
    }

    pub(crate) fn save_exit_camera_coords(&mut self) {
        self.exit_camera_y_low = self.camera_y_low;
        self.exit_camera_x_low = self.camera_x_low;
    }

    pub(crate) fn restore_exit_camera_scroll(&mut self) {
        self.camera_y_low = self.exit_camera_y_low;
        self.camera_y_hi = self.exit_camera_y_low.wrapping_sub(2);
        self.camera_x_low = self.exit_camera_x_low;
        self.camera_x_hi = self.exit_camera_x_low.wrapping_sub(2);
    }

    pub(crate) fn restore_special_exit_camera_scroll(&mut self) {
        self.camera_y_low = self.special_exit_camera_y_low;
        self.camera_y_hi = self.special_exit_camera_y_low.wrapping_sub(2);
        self.camera_x_low = self.special_exit_camera_x_low;
        self.camera_x_hi = self.special_exit_camera_x_low.wrapping_sub(2);
    }

    pub(crate) fn restore_camera_y_from_cached_indoor(&mut self) {
        self.camera_y_low = self.cached_camera_y_low;
        self.camera_y_hi = self.cached_camera_y_low.wrapping_add(2);
    }

    pub(crate) fn restore_camera_x_from_cached_indoor(&mut self) {
        self.camera_x_low = self.cached_camera_x_low;
        self.camera_x_hi = self.cached_camera_x_low.wrapping_add(2);
    }

    pub(crate) fn update_camera_hi_outdoor(&mut self) {
        self.camera_y_hi = self.camera_y_low.wrapping_sub(2);
        self.camera_x_hi = self.camera_x_low.wrapping_sub(2);
    }
}

fn read_scroll_targets(ram: &[u8], base: usize) -> [u16; SCROLL_TARGET_COUNT] {
    [
        ram.read_word(base),
        ram.read_word(base + 2),
        ram.read_word(base + 4),
        ram.read_word(base + 6),
    ]
}

fn write_scroll_targets<R: RamTarget + ?Sized>(
    ram: &mut R,
    base: usize,
    targets: [u16; SCROLL_TARGET_COUNT],
) {
    for (index, value) in targets.iter().enumerate() {
        ram.write_word(base + index * 2, *value);
    }
}

fn read_scroll_counters(ram: &[u8], base: usize) -> [u16; SCROLL_COUNTER_COUNT] {
    [
        ram.read_word(base),
        ram.read_word(base + 2),
        ram.read_word(base + 4),
        ram.read_word(base + 6),
    ]
}

fn write_scroll_counters<R: RamTarget + ?Sized>(
    ram: &mut R,
    base: usize,
    counters: [u16; SCROLL_COUNTER_COUNT],
) {
    for (index, value) in counters.iter().enumerate() {
        ram.write_word(base + index * 2, *value);
    }
}

const AUX_BG_SUBSET_COUNT: usize = 4;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct WorldPaletteThemeState {
    pub(crate) last_light_vs_dark_world: u8,
    pub(crate) aux_bg_subset: [u8; AUX_BG_SUBSET_COUNT],
    pub(crate) overworld_palette_aux1_hi: u8,
    pub(crate) palette_main_indoors_copy: u8,
    pub(crate) misc_sprites_graphics_index: u8,
    pub(crate) overworld_tile_theme_index: u8,
    pub(crate) main_tile_theme_index: u8,
    pub(crate) aux_tile_theme_index: u8,
    pub(crate) special_exit_overworld_tile_theme_index: u8,
    pub(crate) special_exit_main_tile_theme_index: u8,
    pub(crate) special_exit_aux_tile_theme_index: u8,
}

impl WorldPaletteThemeState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        let mut aux_bg_subset = [0; AUX_BG_SUBSET_COUNT];
        for (index, subset) in aux_bg_subset.iter_mut().enumerate() {
            *subset = ram_byte(ram, AUX_BG_SUBSET_0 + index);
        }
        Self {
            last_light_vs_dark_world: ram_byte(ram, LAST_LIGHT_VS_DARK_WORLD),
            aux_bg_subset,
            overworld_palette_aux1_hi: ram_byte(ram, OVERWORLD_PALETTE_AUX1_BP2TO4_HI),
            palette_main_indoors_copy: ram_byte(ram, PALETTE_MAIN_INDOORS_COPY),
            misc_sprites_graphics_index: ram_byte(ram, MISC_SPRITES_GRAPHICS_INDEX),
            overworld_tile_theme_index: ram_byte(ram, OVERWORLD_TILE_THEME_INDEX),
            main_tile_theme_index: ram_byte(ram, MAIN_TILE_THEME_INDEX),
            aux_tile_theme_index: ram_byte(ram, AUX_TILE_THEME_INDEX),
            special_exit_overworld_tile_theme_index: ram_byte(
                ram,
                OVERWORLD_SPECIAL_TILE_THEME_INDEX,
            ),
            special_exit_main_tile_theme_index: ram_byte(ram, MAIN_TILE_THEME_INDEX_SPEXIT),
            special_exit_aux_tile_theme_index: ram_byte(ram, AUX_TILE_THEME_INDEX_SPEXIT),
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_byte(LAST_LIGHT_VS_DARK_WORLD, self.last_light_vs_dark_world);
        for (index, subset) in self.aux_bg_subset.iter().enumerate() {
            ram.write_byte(AUX_BG_SUBSET_0 + index, *subset);
        }
        ram.write_byte(
            OVERWORLD_PALETTE_AUX1_BP2TO4_HI,
            self.overworld_palette_aux1_hi,
        );
        ram.write_byte(PALETTE_MAIN_INDOORS_COPY, self.palette_main_indoors_copy);
        ram.write_byte(
            MISC_SPRITES_GRAPHICS_INDEX,
            self.misc_sprites_graphics_index,
        );
        ram.write_byte(OVERWORLD_TILE_THEME_INDEX, self.overworld_tile_theme_index);
        ram.write_byte(MAIN_TILE_THEME_INDEX, self.main_tile_theme_index);
        ram.write_byte(AUX_TILE_THEME_INDEX, self.aux_tile_theme_index);
        ram.write_byte(
            OVERWORLD_SPECIAL_TILE_THEME_INDEX,
            self.special_exit_overworld_tile_theme_index,
        );
        ram.write_byte(
            MAIN_TILE_THEME_INDEX_SPEXIT,
            self.special_exit_main_tile_theme_index,
        );
        ram.write_byte(
            AUX_TILE_THEME_INDEX_SPEXIT,
            self.special_exit_aux_tile_theme_index,
        );
        // The dungeon entrance backup (0xc164-0xc167) belongs to
        // DungeonEntranceBackupState; the overworld restore reads it from there.
    }

    pub(crate) fn aux_bg_subset(&self, index: usize) -> u8 {
        self.aux_bg_subset.get(index).copied().unwrap_or(0)
    }

    pub(crate) fn last_light_vs_dark_world(&self) -> u8 {
        self.last_light_vs_dark_world
    }

    pub(crate) fn overworld_palette_aux1_hi(&self) -> u8 {
        self.overworld_palette_aux1_hi
    }

    pub(crate) fn palette_main_indoors_copy(&self) -> u8 {
        self.palette_main_indoors_copy
    }

    pub(crate) fn misc_sprites_graphics_index(&self) -> u8 {
        self.misc_sprites_graphics_index
    }

    pub(crate) fn main_tile_theme_index(&self) -> u8 {
        self.main_tile_theme_index
    }

    pub(crate) fn aux_tile_theme_index(&self) -> u8 {
        self.aux_tile_theme_index
    }

    pub(crate) fn set_last_light_vs_dark_world(&mut self, value: u8) {
        self.last_light_vs_dark_world = value;
    }

    pub(crate) fn set_aux_bg_subset(&mut self, index: usize, value: u8) {
        if let Some(subset) = self.aux_bg_subset.get_mut(index) {
            *subset = value;
        }
    }

    pub(crate) fn set_overworld_palette_aux1_hi(&mut self, value: u8) {
        self.overworld_palette_aux1_hi = value;
    }

    pub(crate) fn set_overworld_tile_theme_index(&mut self, value: u8) {
        self.overworld_tile_theme_index = value;
    }

    pub(crate) fn set_main_tile_theme_index(&mut self, value: u8) {
        self.main_tile_theme_index = value;
    }

    pub(crate) fn set_aux_tile_theme_index(&mut self, value: u8) {
        self.aux_tile_theme_index = value;
    }

    pub(crate) fn set_misc_sprites_graphics_index(&mut self, value: u8) {
        self.misc_sprites_graphics_index = value;
    }

    /// Restore the themes saved at the dungeon entrance; the caller passes the
    /// entrance backup owner's values.
    pub(crate) fn restore_exit_tile_themes(&mut self, overworld: u8, main: u8, aux: u8) {
        self.overworld_tile_theme_index = overworld;
        self.main_tile_theme_index = main;
        self.aux_tile_theme_index = aux;
    }

    pub(crate) fn save_special_exit_tile_themes(&mut self) {
        self.special_exit_overworld_tile_theme_index = self.overworld_tile_theme_index;
        self.special_exit_main_tile_theme_index = self.main_tile_theme_index;
        self.special_exit_aux_tile_theme_index = self.aux_tile_theme_index;
    }

    pub(crate) fn restore_special_exit_tile_themes(&mut self) {
        self.overworld_tile_theme_index = self.special_exit_overworld_tile_theme_index;
        self.main_tile_theme_index = self.special_exit_main_tile_theme_index;
        self.aux_tile_theme_index = self.special_exit_aux_tile_theme_index;
    }
}

#[path = "world/overworld_state.rs"]
mod overworld_state;
pub use overworld_state::{OverworldMap16LoadState, SmallOverworldMap16ScrollBackupState};
pub(crate) use overworld_state::*;

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct WorldState {
    pub(crate) location: WorldLocationState,
    pub(crate) scroll: WorldScrollState,
    pub(crate) camera_boundaries: WorldCameraBoundariesState,
    pub(crate) palette_theme: WorldPaletteThemeState,
    pub(crate) region: WorldRegionState,
    pub(crate) transient: WorldTransientState,
    pub(crate) overworld: OverworldState,
    pub(crate) room_bounds: RoomBoundsState,
}

impl WorldState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        Self {
            location: WorldLocationState::load_from_ram(ram),
            scroll: WorldScrollState::load_from_ram(ram),
            camera_boundaries: WorldCameraBoundariesState::load_from_ram(ram),
            palette_theme: WorldPaletteThemeState::load_from_ram(ram),
            region: WorldRegionState::load_from_ram(ram),
            transient: WorldTransientState::load_from_ram(ram),
            overworld: OverworldState::load_from_ram(ram),
            room_bounds: RoomBoundsState::load_from_ram(ram),
        }
    }

    /// Leaf-level coherence drill-down (see GameState::report_incoherent_with_ram):
    /// returns "world.<leaf>" for each sub-state that has drifted out of sync with RAM.
    pub(crate) fn report_incoherent_with_ram(&self, ram: &[u8], main_module: u8) -> Vec<&'static str> {
        let fresh = Self::load_from_ram(ram);
        let mut out = Vec::new();
        macro_rules! check {
            ($field:ident) => {
                if self.$field != fresh.$field {
                    out.push(concat!("world.", stringify!($field)));
                }
            };
        }
        check!(location);
        check!(scroll);
        check!(camera_boundaries);
        check!(palette_theme);
        check!(region);
        if self.transient != fresh.transient {
            out.extend(self.transient.report_incoherent_with_ram(ram, main_module));
        }
        check!(overworld);
        check!(room_bounds);
        out
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        self.location.write_to_ram(ram);
        self.scroll.write_to_ram(ram);
        self.camera_boundaries.write_to_ram(ram);
        self.palette_theme.write_to_ram(ram);
        self.region.write_to_ram(ram);
        self.transient.write_to_ram(ram);
        self.overworld.write_to_ram(ram);
        self.room_bounds.write_to_ram(ram);
    }
}

adopting_bridge!(NativeWorldScrollBridgeMut, state: WorldScrollState);

impl<'a> NativeWorldScrollBridgeMut<'a> {
    forward_synced! {
        state;
        fn set_bg1_x_offset(value: u16);
        fn set_bg1_y_offset(value: u16);
        fn set_overworld_offset_base_y(value: u16);
        fn set_overworld_offset_base_x(value: u16);
        fn set_overworld_offset_mask_y(value: u16);
        fn set_overworld_offset_mask_x(value: u16);
    }
}

pub(crate) struct NativeWorldTransientBridgeMut<'a> {
    state: &'a mut WorldTransientState,
    ram: &'a mut [u8],
}

impl<'a> NativeWorldTransientBridgeMut<'a> {
    pub(crate) fn new(state: &'a mut WorldTransientState, ram: &'a mut [u8]) -> Self {
        Self { state, ram }
    }

    fn sync(&mut self) {
        self.state.write_scalar_fields_to_ram(self.ram);
        self.debug_assert_matches_ram();
    }

    fn debug_assert_matches_ram(&self) {
        let mut loaded = WorldTransientState::load_from_ram(self.ram);
        loaded.overworld_map16_stripe = self.state.overworld_map16_stripe;
        debug_assert_eq!(*self.state, loaded);
    }

    /// The prize ancilla counts this byte down mid-frame, so both mutations write only
    /// their own byte instead of re-projecting the rest of the transient.
    pub(crate) fn begin_boss_prize_graphics_countdown(&mut self) {
        self.state.begin_boss_prize_graphics_countdown();
        self.ram[BOSS_PRIZE_GRAPHICS_COUNTDOWN] = self.state.boss_prize_graphics_countdown();
        self.debug_assert_matches_ram();
    }

    pub(crate) fn decrement_boss_prize_graphics_countdown(&mut self) {
        self.state.decrement_boss_prize_graphics_countdown();
        self.ram[BOSS_PRIZE_GRAPHICS_COUNTDOWN] = self.state.boss_prize_graphics_countdown();
        self.debug_assert_matches_ram();
    }

    pub(crate) fn set_cached_room_bounds(
        &mut self,
        y_start: u16,
        y_end: u16,
        x_start: u16,
        x_end: u16,
    ) {
        self.state
            .set_cached_room_bounds(y_start, y_end, x_start, x_end);
        self.sync();
    }

    pub(crate) fn apply_dungeon_layout_quadrant_fullsize(
        &mut self,
        layout_flags: u8,
        horizontal_mask: u8,
        vertical_mask: u8,
        blast_wall_x_open: bool,
        blast_wall_y_open: bool,
    ) {
        self.state.apply_dungeon_layout_quadrant_fullsize(
            layout_flags,
            horizontal_mask,
            vertical_mask,
            blast_wall_x_open,
            blast_wall_y_open,
        );
        self.sync();
    }

    pub(crate) fn apply_dungeon_layout_horizontal_fullsize(
        &mut self,
        layout_flags: u8,
        horizontal_mask: u8,
        blast_wall_x_open: bool,
    ) {
        self.state.apply_dungeon_layout_horizontal_fullsize(
            layout_flags,
            horizontal_mask,
            blast_wall_x_open,
        );
        self.sync();
    }

    pub(crate) fn apply_dungeon_layout_vertical_fullsize(
        &mut self,
        layout_flags: u8,
        vertical_mask: u8,
        blast_wall_y_open: bool,
    ) {
        self.state.apply_dungeon_layout_vertical_fullsize(
            layout_flags,
            vertical_mask,
            blast_wall_y_open,
        );
        self.sync();
    }

    pub(crate) fn set_overworld_map16_stripe_word(&mut self, index: usize, value: u16) {
        self.state.set_overworld_map16_stripe_word(index, value);
        write_le_u16(self.ram, DUNG_REPLACEMENT_TILE_STATE + index * 2, value);
        self.debug_assert_matches_ram();
    }

    forward_synced! {
        state;
        fn set_room_transitioning_flags(value: u8);
        fn clear_custom_spell_animation();
        fn set_custom_spell_animation_active();
        fn set_allow_scroll_z(value: u8);
        fn set_standing_in_doorway_cached(value: u8);
        fn clear_tile_interaction_shared_flag();
        fn cache_quadrant_fullsize_state();
        fn restore_quadrant_fullsize_from_cached();
        fn set_quadrant_fullsize_x(value: u8);
        fn set_quadrant_fullsize_y(value: u8);
        fn set_fullsize_overworld_quadrants();
        fn apply_reset_xy_quadrant_overrides(reset_xy_flags: u16);
        fn force_horizontal_fullsize_for_blast_wall();
        fn force_vertical_fullsize_for_blast_wall();
        fn save_spexit_tm_copy(layer_masks: u16);
        fn save_exit_tm_copy(layer_masks: u16);
        fn set_move_overlay_ctr(value: u8);
        fn set_overworld_hole_scan_step(value: u8);
        fn set_overworld_peg_puzzle_progress(value: u16);
        fn set_overworld_hole_tilemap_pos(value: u16);
        fn set_overworld_bomb_tile_sweep_x(value: u16);
        fn set_overworld_bomb_tile_sweep_y_end(value: u16);
        fn set_big_key_door_message_triggered(value: u16);
    }
}

adopting_bridge!(NativeRoomBoundsBridgeMut, state: RoomBoundsState);

impl<'a> NativeRoomBoundsBridgeMut<'a> {
    forward_synced! {
        state;
        fn set_y_bound(index: usize, value: u16);
        fn set_x_bound(index: usize, value: u16);
        fn set_packed_bounds(top: u16, bottom: u16, left: u16, right: u16);
    }

    pub(crate) fn restore_from_cached_safe_return_bounds(
        &mut self,
        y_start: u16,
        y_end: u16,
        x_start: u16,
        x_end: u16,
    ) {
        self.state
            .restore_from_cached_safe_return_bounds(y_start, y_end, x_start, x_end);
        self.sync();
    }

    forward_synced! {
        state;
        fn add_y_bounds_a(value: u16);
        fn add_y_bounds_b(value: u16);
        fn add_x_bounds_a(value: u16);
        fn add_x_bounds_b(value: u16);
    }
}

adopting_bridge!(NativeWorldLocationBridgeMut, world_location: WorldLocationState);

impl<'a> NativeWorldLocationBridgeMut<'a> {
    forward_synced! {
        world_location;
        fn set_dungeon_room(value: u16);
        fn set_dungeon_room_index(value: u8);
        fn increment_dungeon_room_index_by(value: u8) -> u8;
        fn decrement_dungeon_room_index_by(value: u8) -> u8;
        fn set_overworld_screen(value: u8);
        fn set_overworld_screen_word(value: u16);
        fn set_indoor_flag(value: u8);
    }
}

#[cfg(test)]
#[path = "world_tests.rs"]
mod tests;

adopting_bridge!(NativeBirdTravelDestinationBridgeMut, destinations: BirdTravelDestinationsState);

impl<'a> NativeBirdTravelDestinationBridgeMut<'a> {
    forward_synced! { destinations; fn set_destination(slot: usize, x: u16, y: u16); }

    pub(crate) fn clear_destination(&mut self, slot: usize) {
        self.set_destination(slot, 0, 0);
    }
}

pub(crate) struct NativeOverworldScrollDeltaBridgeMut<'a> {
    scroll_delta: &'a mut OverworldScrollDeltaState,
    ram: &'a mut [u8],
}

impl<'a> NativeOverworldScrollDeltaBridgeMut<'a> {
    pub(crate) fn new(scroll_delta: &'a mut OverworldScrollDeltaState, ram: &'a mut [u8]) -> Self {
        *scroll_delta = OverworldScrollDeltaState::load_from_ram(&*ram);
        Self { scroll_delta, ram }
    }

    fn debug_assert_matches_ram(&self) {
        // Only the two owned bytes (0x69e/0x69f) are projected; 0x6a0 is foreign
        // mode-reused scratch (MIRROR_VARS) and is written through separately, so compare
        // only the owned region.
        debug_assert_eq!(
            self.scroll_delta.vertical_delta_word(),
            OverworldScrollDeltaState::load_from_ram(self.ram).vertical_delta_word()
        );
    }

    fn sync(&mut self) {
        self.scroll_delta.write_to_ram(
            &mut crate::game_state::native::ram_target::DiffTarget::new(self.ram),
        );
        self.debug_assert_matches_ram();
    }

    forward_synced! {
        scroll_delta;
        fn set_vertical_delta_low_byte(value: u8);
        fn set_horizontal_delta_low_byte(value: u8);
        fn set_vertical_delta_word(value: u16);
    }

    pub(crate) fn set_horizontal_delta_word(&mut self, value: u16) {
        self.scroll_delta.set_horizontal_delta_word(value);
        // C's write_le_u16(OVERWORLD_SCROLL_DELTA + 1, value) lands the high byte in 0x6a0
        // (mode-reused MIRROR_VARS scratch). write_to_ram no longer owns it, so write it
        // through here before the sync's coherence check.
        self.ram[OVERWORLD_SCROLL_DELTA + 2] = (value >> 8) as u8;
        self.sync();
    }

    forward_synced! { scroll_delta; fn clear_vertical_delta_low_byte(); }
}

adopting_bridge!(NativeOverworldMap16BridgeMut, map16: OverworldMap16State);

impl<'a> NativeOverworldMap16BridgeMut<'a> {
    pub(crate) fn sync_from_ram(&mut self) {
        *self.map16 = OverworldMap16State::load_from_ram(self.ram);
        self.debug_assert_matches_ram();
    }

    pub(crate) fn set_active_load(&mut self, state: OverworldMap16LoadState) {
        self.map16.active_load = state;
        self.sync();
    }

    pub(crate) fn set_previous_load(&mut self, state: OverworldMap16LoadState) {
        self.map16.previous_load = state;
        self.sync();
    }

    pub(crate) fn set_special_exit_src_off(&mut self, src_off: u16) {
        self.map16.special_exit_src_off = src_off;
        self.sync();
    }

    pub(crate) fn set_exit_src_off(&mut self, src_off: u16) {
        self.map16.exit_src_off = src_off;
        self.sync();
    }

    pub(crate) fn set_small_scroll_backup(&mut self, state: SmallOverworldMap16ScrollBackupState) {
        // Write-through: the backup is RAM-resident (see the note on the struct).
        state.write_to_ram(self.ram);
    }
}

pub(crate) struct NativeOverworldEntranceBridgeMut<'a> {
    entrance: &'a mut OverworldEntranceState,
    ram: &'a mut [u8],
}

impl<'a> NativeOverworldEntranceBridgeMut<'a> {
    pub(crate) fn new(entrance: &'a mut OverworldEntranceState, ram: &'a mut [u8]) -> Self {
        Self { entrance, ram }
    }

    fn debug_assert_matches_ram(&self) {
        debug_assert_eq!(
            *self.entrance,
            OverworldEntranceState::load_from_ram(self.ram)
        );
    }

    fn sync(&mut self) {
        // Write-through BOTH fields: write_to_ram skips the reused 0xc8 byte, so the bridge
        // writes it here (matching C, which writes 0xc8 exactly when entrance code runs).
        self.entrance.write_to_ram(self.ram);
        self.entrance.write_sequence_counter_to_ram(self.ram);
        self.debug_assert_matches_ram();
    }

    forward_synced! {
        entrance;
        fn set_special_entrance_trigger(value: u8);
        fn clear_special_entrance_trigger();
        fn set_sequence_counter(value: u8);
        fn clear_sequence_counter();
        fn increment_sequence_counter() -> u8;
        fn decrement_sequence_counter() -> u8;
    }
}

// State-v2 audit: cartridge fields (including targeted/mode-gated writes)
// are covered by wram_image; recurse only to classify native children.
non_wram_hash! { WorldState {
    wram: [],
    children: [
        location, scroll, camera_boundaries, palette_theme, region, transient, overworld,
        room_bounds,
    ],
    metadata: [],
} }
non_wram_hash! { RoomBoundsState {
    wram: [y_bounds, x_bounds],
    children: [],
    metadata: [],
} }
non_wram_hash! { OverworldState {
    wram: [],
    children: [
        event_info, config_table, map_ui, weather_vane, bird_travel_destinations, map_zoom,
        screen_size, scroll_delta, map16, entrance, exit, transition,
    ],
    metadata: [],
} }
non_wram_hash! { OverworldTransitionState {
    wram: [
        edge_direction_bits, direction_bits, direction_enum, screen_transition,
        transition_counter, countdown, previous_direction_bits, previous_direction_bits2,
        previous_screen_transition,
    ],
    children: [],
    metadata: [],
} }
non_wram_hash! { OverworldExitState {
    wram: [exit_screen, special_exit_screen],
    children: [],
    metadata: [],
} }
non_wram_hash! { OverworldEntranceState {
    wram: [special_entrance_trigger, sequence_counter],
    children: [],
    metadata: [],
} }
non_wram_hash! { OverworldMap16State {
    wram: [special_exit_src_off, exit_src_off],
    children: [active_load, previous_load],
    metadata: [],
} }
non_wram_hash! { OverworldMap16LoadState {
    wram: [src_off, dst_off, y_unit],
    children: [],
    metadata: [],
} }
non_wram_hash! { OverworldScrollDeltaState {
    wram: [bytes],
    children: [],
    metadata: [],
} }
non_wram_hash! { OverworldScreenSizeState {
    wram: [big_area, big_area_backup, right_bottom_scroll_bound],
    children: [],
    metadata: [],
} }
non_wram_hash! { OverworldMapZoomState {
    wram: [step_counter, timer],
    children: [],
    metadata: [],
} }
non_wram_hash! { BirdTravelDestinationsState {
    wram: [slots],
    children: [],
    metadata: [],
} }
non_wram_hash! { WeatherVaneState {
    wram: [countdown, music_latch, source_slot, oam_offset],
    children: [],
    metadata: [],
} }
non_wram_hash! { OverworldMapUiState {
    wram: [map_state, map_flags],
    children: [bird_travel_statuses],
    metadata: [],
} }
non_wram_hash! { BirdTravelStatusesState {
    wram: [slots],
    children: [],
    metadata: [],
} }
non_wram_hash! { OverworldConfigTableState {
    wram: [music, sprite_palette, sprite_graphics],
    children: [],
    metadata: [],
} }
non_wram_hash! { OverworldEventInfoState {
    wram: [info],
    children: [],
    metadata: [],
} }
non_wram_hash! { WorldTransientState {
    wram: [
        custom_spell_animation_flag, allow_scroll_z, boss_prize_graphics_countdown,
        big_key_door_message_triggered, savegame_master_sword_flags, standing_in_doorway_cached,
        cached_room_bounds_y_start, cached_room_bounds_y_end, cached_room_bounds_x_start,
        cached_room_bounds_x_end, overworld_peg_puzzle_progress,
        overworld_hole_tilemap_position, overworld_bomb_tile_sweep_x,
        overworld_bomb_tile_sweep_y_end, room_transitioning_flags, tile_interaction_shared_flag,
        quadrant_fullsize_x, quadrant_fullsize_y, cached_quadrant_fullsize_x,
        cached_quadrant_fullsize_y, special_exit_tilemap_layer_copy, exit_tilemap_layer_copy,
        move_overlay_counter, overworld_hole_scan_step, overworld_map16_stripe,
    ],
    children: [],
    metadata: [],
} }
non_wram_hash! { WorldRegionState {
    wram: [
        current_area_of_player, overworld_area_index, special_exit_area_index, exit_area_index,
        previous_screen_index, overlay_index, rng_seed, dark_world_region_index,
        area_changed_flag, entrance_id, overworld_entrance_value,
    ],
    children: [],
    metadata: [],
} }
non_wram_hash! { WorldPaletteThemeState {
    wram: [
        last_light_vs_dark_world, aux_bg_subset, overworld_palette_aux1_hi,
        palette_main_indoors_copy, misc_sprites_graphics_index, overworld_tile_theme_index,
        main_tile_theme_index, aux_tile_theme_index, special_exit_overworld_tile_theme_index,
        special_exit_main_tile_theme_index, special_exit_aux_tile_theme_index,
    ],
    children: [],
    metadata: [],
} }
non_wram_hash! { WorldCameraBoundariesState {
    wram: [
        camera_y_low, camera_y_hi, camera_x_low, camera_x_hi, scroll_targets,
        cached_scroll_targets, special_exit_scroll_targets, exit_scroll_targets,
        scroll_counters, special_exit_scroll_counters, exit_scroll_counters,
        special_exit_camera_y_low, special_exit_camera_x_low, exit_camera_y_low,
        exit_camera_x_low, cached_camera_y_low, cached_camera_x_low, exit_room_bounds_y_start,
        exit_room_bounds_y_end, exit_room_bounds_x_start, exit_room_bounds_x_end,
        special_exit_room_bounds_y_start, special_exit_room_bounds_y_end,
        special_exit_room_bounds_x_start, special_exit_room_bounds_x_end,
    ],
    children: [],
    metadata: [],
} }
non_wram_hash! { WorldScrollState {
    wram: [
        bg1_x_offset, bg1_y_offset, overworld_offset_base_x, overworld_offset_base_y,
        overworld_offset_mask_x, overworld_offset_mask_y,
    ],
    children: [],
    metadata: [],
} }
non_wram_hash! { WorldLocationState {
    wram: [dungeon_room, overworld_screen, indoor_flag],
    children: [],
    metadata: [],
} }
