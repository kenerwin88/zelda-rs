//! Dungeon room parser, door setup, effects, items, stairs, torches, headers, and scratch words.

use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct DungeonRoomDoorSetupState {
    pub(super) adjacent_door_flags: u16,
    pub(super) adjacent_doors: [u16; DUNGEON_ADJACENT_DOOR_COUNT],
    pub(super) exit_door_count_x2: u16,
    pub(super) exit_door_addresses: [u16; DUNGEON_EXIT_DOOR_COUNT],
    pub(super) invisible_door_marker: u16,
    pub(super) active_room_load_ptr: u16,
    pub(super) active_room_load_ptr_bank: u8,
    pub(super) width_road_address: u16,
    pub(super) reset_xy_check_flags: u16,
}

impl DungeonRoomDoorSetupState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        let mut adjacent_doors = [0; DUNGEON_ADJACENT_DOOR_COUNT];
        for (index, door) in adjacent_doors.iter_mut().enumerate() {
            *door = read_le_u16(ram, ADJACENT_DOORS + index * 2);
        }

        let mut exit_door_addresses = [0; DUNGEON_EXIT_DOOR_COUNT];
        for (index, address) in exit_door_addresses.iter_mut().enumerate() {
            *address = read_le_u16(ram, DUNG_EXIT_DOOR_ADDRESSES + index * 2);
        }

        Self {
            adjacent_door_flags: read_le_u16(ram, ADJACENT_DOORS_FLAGS),
            adjacent_doors,
            exit_door_count_x2: read_le_u16(ram, DUNG_EXIT_DOOR_COUNT),
            exit_door_addresses,
            invisible_door_marker: read_le_u16(ram, INVISIBLE_DOOR_DIR_AND_INDEX_X2),
            active_room_load_ptr: read_le_u16(ram, DUNG_LOAD_PTR),
            active_room_load_ptr_bank: ram.get(DUNG_LOAD_PTR_BANK).copied().unwrap_or(0),
            width_road_address: read_le_u16(ram, DUNG_WIDTH_ROAD_ADDRESS),
            reset_xy_check_flags: read_le_u16(ram, RESET_XY_CHECK_FLAGS),
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_word(ADJACENT_DOORS_FLAGS, self.adjacent_door_flags);
        for (index, &door) in self.adjacent_doors.iter().enumerate() {
            ram.write_word(ADJACENT_DOORS + index * 2, door);
        }
        ram.write_word(DUNG_EXIT_DOOR_COUNT, self.exit_door_count_x2);
        for (index, &address) in self.exit_door_addresses.iter().enumerate() {
            ram.write_word(DUNG_EXIT_DOOR_ADDRESSES + index * 2, address);
        }
        ram.write_word(INVISIBLE_DOOR_DIR_AND_INDEX_X2, self.invisible_door_marker);
        ram.write_word(DUNG_LOAD_PTR, self.active_room_load_ptr);
        ram.write_byte(DUNG_LOAD_PTR_BANK, self.active_room_load_ptr_bank);
        ram.write_word(DUNG_WIDTH_ROAD_ADDRESS, self.width_road_address);
        ram.write_word(RESET_XY_CHECK_FLAGS, self.reset_xy_check_flags);
    }

    pub(crate) fn adjacent_door_flags(&self) -> u16 {
        self.adjacent_door_flags
    }

    pub(crate) fn adjacent_door(&self, index: usize) -> u16 {
        self.adjacent_doors.get(index).copied().unwrap_or(0xffff)
    }

    pub(crate) fn has_exit_door_address(&self, address: u16) -> bool {
        self.exit_door_addresses.contains(&address)
    }

    pub(crate) fn invisible_door_marker(&self) -> u16 {
        self.invisible_door_marker
    }

    pub(crate) fn active_room_load_ptr(&self) -> u16 {
        self.active_room_load_ptr
    }

    pub(crate) fn active_room_load_ptr_bank(&self) -> u8 {
        self.active_room_load_ptr_bank
    }

    pub(crate) fn width_road_address(&self) -> u16 {
        self.width_road_address
    }

    pub(crate) fn clear_width_road_address(&mut self) {
        self.width_road_address = 0;
    }

    pub(crate) fn reset_xy_check_flags(&self) -> u16 {
        self.reset_xy_check_flags
    }

    pub(crate) fn clear_invisible_door_marker(&mut self) {
        self.invisible_door_marker = 0xffff;
    }

    pub(crate) fn set_invisible_door_marker(&mut self, slot: usize, direction: u16) {
        self.invisible_door_marker = (((slot as u16) << 8) | direction) * 2;
    }

    pub(crate) fn clear_exit_door_count_and_flags(&mut self) {
        self.exit_door_count_x2 = 0;
        self.exit_door_addresses = [0; DUNGEON_EXIT_DOOR_COUNT];
    }

    pub(crate) fn append_exit_door_address(&mut self, address: u16) -> usize {
        let index = usize::from(self.exit_door_count_x2 >> 1);
        if let Some(slot) = self.exit_door_addresses.get_mut(index) {
            *slot = address;
        }
        self.exit_door_count_x2 = self.exit_door_count_x2.wrapping_add(2);
        index
    }

    pub(crate) fn set_active_room_load_ptr(&mut self, value: u16) {
        self.active_room_load_ptr = value;
    }

    pub(crate) fn set_active_room_load_ptr_bank(&mut self, value: u8) {
        self.active_room_load_ptr_bank = value;
    }

    pub(crate) fn add_reset_xy_check_flags(&mut self, value: u16) -> u16 {
        self.reset_xy_check_flags |= value;
        self.reset_xy_check_flags
    }

    pub(crate) fn clear_reset_xy_check_flags(&mut self) {
        self.reset_xy_check_flags = 0;
    }

    pub(crate) fn set_adjacent_door_flags(&mut self, value: u16) {
        self.adjacent_door_flags = value;
    }

    pub(crate) fn mark_adjacent_door_flag(&mut self, index: usize) -> u16 {
        self.adjacent_door_flags |= 0x8000u16 >> (index & 15);
        self.adjacent_door_flags
    }

    pub(crate) fn set_adjacent_door(&mut self, index: usize, value: u16) {
        if let Some(door) = self.adjacent_doors.get_mut(index) {
            *door = value;
        }
    }

    pub(crate) fn mark_no_adjacent_doors(&mut self) {
        self.set_adjacent_door(0, 0xffff);
    }

    pub(crate) fn load_adjacent_doors_from_room_info(&mut self, door_info: &[u8]) {
        for index in 0..DUNGEON_ADJACENT_DOOR_COUNT {
            let door = door_info_word(door_info, index * 2);
            self.set_adjacent_door(index, door);
            if door == 0xffff {
                break;
            }
            if (door & 0xff00) == 0x4000 || (door & 0xff00) < 0x0200 {
                self.mark_adjacent_door_flag(index);
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct DungeonRoomParserState {
    pub(super) star_switch_count_x2: u16,
    pub(super) star_switch_tilemap_positions: [u16; DUNGEON_ROOM_PARSER_SMALL_TABLE_COUNT],
    pub(super) toggle_floor_count_x2: u16,
    pub(super) toggle_palace_count_x2: u16,
    pub(super) toggle_floor_positions: [u16; DUNGEON_ROOM_TOGGLE_SLOT_COUNT],
    pub(super) toggle_palace_positions: [u16; DUNGEON_ROOM_TOGGLE_SLOT_COUNT],
    pub(super) floor_1_filler_tiles: u16,
    pub(super) floor_2_filler_tiles: u16,
    pub(super) room_layout_and_starting_quadrant: u16,
    pub(super) pot_reveal_masks: Vec<u16>,
    pub(super) tile_attributes: Vec<NativeTile>,
}

impl Default for DungeonRoomParserState {
    fn default() -> Self {
        Self {
            star_switch_count_x2: 0,
            star_switch_tilemap_positions: [0; DUNGEON_ROOM_PARSER_SMALL_TABLE_COUNT],
            toggle_floor_count_x2: 0,
            toggle_palace_count_x2: 0,
            toggle_floor_positions: [0; DUNGEON_ROOM_TOGGLE_SLOT_COUNT],
            toggle_palace_positions: [0; DUNGEON_ROOM_TOGGLE_SLOT_COUNT],
            floor_1_filler_tiles: 0,
            floor_2_filler_tiles: 0,
            room_layout_and_starting_quadrant: 0,
            pot_reveal_masks: vec![0; DUNGEON_POT_REVEAL_ROOM_COUNT],
            tile_attributes: vec![NativeTile::GROUND; 0x200],
        }
    }
}

impl DungeonRoomParserState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        let mut star_switch_tilemap_positions = [0; DUNGEON_ROOM_PARSER_SMALL_TABLE_COUNT];
        for (index, pos) in star_switch_tilemap_positions.iter_mut().enumerate() {
            *pos = read_le_u16(ram, STAR_SHAPED_SWITCHES_TILE_LOCAL + index * 2);
        }

        // DUNG_TOGGLE_FLOOR_POS (0x6c0) / DUNG_TOGGLE_PALACE_POS (0x6d0) are mode-reused with the
        // dungeon stair tables (DUNG_STAIRS_TABLE_1/2, owned by DungeonStairListsState). Only the
        // first `count` slots are live toggle positions; the rest are stair-table bytes. Load only
        // the live slots so projecting them back can't re-stamp a stale toggle position over the
        // stair table (f633081).
        let toggle_floor_count_x2 = read_le_u16(ram, DUNG_NUM_TOGGLE_FLOOR);
        let toggle_palace_count_x2 = read_le_u16(ram, DUNG_NUM_TOGGLE_PALACE);
        let mut toggle_floor_positions = [0; DUNGEON_ROOM_TOGGLE_SLOT_COUNT];
        let mut toggle_palace_positions = [0; DUNGEON_ROOM_TOGGLE_SLOT_COUNT];
        let toggle_floor_count = usize::from(toggle_floor_count_x2 / 2);
        for (index, position) in toggle_floor_positions
            .iter_mut()
            .enumerate()
            .take(toggle_floor_count)
        {
            *position = read_le_u16(ram, DUNG_TOGGLE_FLOOR_POS + index * 2);
        }
        let toggle_palace_count = usize::from(toggle_palace_count_x2 / 2);
        for (index, position) in toggle_palace_positions
            .iter_mut()
            .enumerate()
            .take(toggle_palace_count)
        {
            *position = read_le_u16(ram, DUNG_TOGGLE_PALACE_POS + index * 2);
        }

        let mut pot_reveal_masks = vec![0; DUNGEON_POT_REVEAL_ROOM_COUNT];
        for (room, mask) in pot_reveal_masks.iter_mut().enumerate() {
            *mask = read_le_u16(ram, POTS_REVEALED_IN_ROOM_DUNGEON_LOCAL + room * 2);
        }

        // ATTRIBUTES_FOR_TILE owns exactly 0x200 bytes (0xfe00..0x10000). A 0x400 array
        // overran the load/projection into 0x10000-0x101ff (BG_CHAR_BUFFER), re-stamping a
        // stale copy over the star-tile graphics written by Dungeon_RestoreStarTileChr.
        let mut tile_attributes = vec![NativeTile::GROUND; 0x200];
        let available = ram.len().saturating_sub(ATTRIBUTES_FOR_TILE_PLAYER);
        let len = tile_attributes.len().min(available);
        NativeTile::import_slice(
            &mut tile_attributes[..len],
            &ram[ATTRIBUTES_FOR_TILE_PLAYER..ATTRIBUTES_FOR_TILE_PLAYER + len],
        );

        Self {
            star_switch_count_x2: read_le_u16(ram, DUNG_NUM_STAR_SHAPED_SWITCHES_LOCAL),
            star_switch_tilemap_positions,
            toggle_floor_count_x2,
            toggle_palace_count_x2,
            toggle_floor_positions,
            toggle_palace_positions,
            floor_1_filler_tiles: read_le_u16(ram, FLOOR_1_FILLER_TILES),
            floor_2_filler_tiles: read_le_u16(ram, FLOOR_2_FILLER_TILES),
            room_layout_and_starting_quadrant: read_le_u16(ram, DUNG_LAYOUT_AND_STARTING_QUADRANT),
            pot_reveal_masks,
            tile_attributes,
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_word(
            DUNG_NUM_STAR_SHAPED_SWITCHES_LOCAL,
            self.star_switch_count_x2,
        );
        for (index, &pos) in self.star_switch_tilemap_positions.iter().enumerate() {
            ram.write_word(STAR_SHAPED_SWITCHES_TILE_LOCAL + index * 2, pos);
        }
        ram.write_word(DUNG_NUM_TOGGLE_FLOOR, self.toggle_floor_count_x2);
        ram.write_word(DUNG_NUM_TOGGLE_PALACE, self.toggle_palace_count_x2);
        // Project only the live toggle slots — the rest of 0x6c0/0x6d0 is the mode-reused stair
        // table owned by DungeonStairListsState; re-stamping stale toggle positions there clobbered
        // a fresh stair-table entry (f633081).
        for index in
            0..usize::from(self.toggle_floor_count_x2 / 2).min(DUNGEON_ROOM_TOGGLE_SLOT_COUNT)
        {
            ram.write_word(
                DUNG_TOGGLE_FLOOR_POS + index * 2,
                self.toggle_floor_positions[index],
            );
        }
        for index in
            0..usize::from(self.toggle_palace_count_x2 / 2).min(DUNGEON_ROOM_TOGGLE_SLOT_COUNT)
        {
            ram.write_word(
                DUNG_TOGGLE_PALACE_POS + index * 2,
                self.toggle_palace_positions[index],
            );
        }
        ram.write_word(FLOOR_1_FILLER_TILES, self.floor_1_filler_tiles);
        ram.write_word(FLOOR_2_FILLER_TILES, self.floor_2_filler_tiles);
        ram.write_word(
            DUNG_LAYOUT_AND_STARTING_QUADRANT,
            self.room_layout_and_starting_quadrant,
        );
        for (room, &mask) in self.pot_reveal_masks.iter().enumerate() {
            ram.write_word(POTS_REVEALED_IN_ROOM_DUNGEON_LOCAL + room * 2, mask);
        }
        let len = self
            .tile_attributes
            .len()
            .min(ram.len().saturating_sub(ATTRIBUTES_FOR_TILE_PLAYER));
        let mut bytes = vec![0u8; len];
        NativeTile::export_slice(&self.tile_attributes[..len], &mut bytes);
        ram.write_range(
            ATTRIBUTES_FOR_TILE_PLAYER..ATTRIBUTES_FOR_TILE_PLAYER + len,
            &bytes,
        );
    }

    pub(crate) fn pots_revealed_in_room(&self, room: usize) -> u16 {
        self.pot_reveal_masks.get(room).copied().unwrap_or(0)
    }

    pub(super) fn clear_pot_reveal_masks(&mut self) {
        self.pot_reveal_masks.fill(0);
    }

    pub(crate) fn toggle_floor_count_x2(&self) -> u16 {
        self.toggle_floor_count_x2
    }

    pub(crate) fn toggle_palace_count_x2(&self) -> u16 {
        self.toggle_palace_count_x2
    }

    pub(crate) fn toggle_floor_pos(&self, index: usize) -> u16 {
        self.toggle_floor_positions.get(index).copied().unwrap_or(0)
    }

    pub(crate) fn toggle_palace_pos(&self, index: usize) -> u16 {
        self.toggle_palace_positions
            .get(index)
            .copied()
            .unwrap_or(0)
    }

    pub(crate) fn star_switch_count_x2(&self) -> u16 {
        self.star_switch_count_x2
    }

    pub(crate) fn star_switch_tilemap_pos(&self, offset_x2: usize) -> u16 {
        self.star_switch_tilemap_positions
            .get(offset_x2 >> 1)
            .copied()
            .unwrap_or(0)
    }

    pub(crate) fn floor_1_filler_tile_source(&self) -> usize {
        usize::from(self.floor_1_filler_tiles)
    }

    pub(crate) fn floor_2_filler_tile_source(&self) -> usize {
        usize::from(self.floor_2_filler_tiles)
    }

    pub(super) fn append_star_switch_tile(&mut self, tilemap_pos: u16) -> usize {
        let index = usize::from(self.star_switch_count_x2) >> 1;
        self.star_switch_count_x2 = self.star_switch_count_x2.wrapping_add(2);
        if let Some(pos) = self.star_switch_tilemap_positions.get_mut(index) {
            *pos = tilemap_pos;
        }
        index
    }

    pub(super) fn mark_pot_revealed_in_room(&mut self, room: usize, mask: u16) -> u16 {
        let Some(revealed) = self.pot_reveal_masks.get_mut(room) else {
            return 0;
        };
        *revealed |= mask;
        *revealed
    }

    pub(super) fn append_toggle_palace_pos(&mut self, pos: u16) -> usize {
        let index = usize::from(self.toggle_palace_count_x2 >> 1);
        if let Some(slot) = self.toggle_palace_positions.get_mut(index) {
            *slot = pos;
        }
        self.toggle_palace_count_x2 = self.toggle_palace_count_x2.wrapping_add(2);
        index
    }

    pub(super) fn append_toggle_floor_pos(&mut self, pos: u16) -> usize {
        let index = usize::from(self.toggle_floor_count_x2 >> 1);
        if let Some(slot) = self.toggle_floor_positions.get_mut(index) {
            *slot = pos;
        }
        self.toggle_floor_count_x2 = self.toggle_floor_count_x2.wrapping_add(2);
        index
    }

    pub(crate) fn tile_definition(&self, ram: &[u8], tile: usize) -> NativeTile {
        let index = tile & 0x03ff;
        self.tile_attributes.get(index).copied().unwrap_or_else(|| {
            // The upper half aliases live BG character memory, not this catalog.
            NativeTile::from_cartridge(
                ram.get(ATTRIBUTES_FOR_TILE_PLAYER + index)
                    .copied()
                    .unwrap_or(0),
            )
        })
    }

    pub(super) fn copy_custom_tile_attrs(&mut self, attrs: &[u8]) {
        NativeTile::import_slice(&mut self.tile_attributes[0x140..0x1c0], attrs);
    }

    pub(super) fn copy_default_tile_attrs_tail(&mut self, attrs: &[u8]) {
        NativeTile::import_slice(&mut self.tile_attributes[0x1c0..0x200], attrs);
    }

    pub(super) fn copy_default_tile_attrs_head(&mut self, data: &[u8]) {
        NativeTile::import_slice(&mut self.tile_attributes[..0x140], &data[..0x140]);
    }

    pub(super) fn set_floor_1_filler_high(&mut self, value: u8) {
        self.floor_1_filler_tiles = (self.floor_1_filler_tiles & 0x00ff) | (u16::from(value) << 8);
    }

    pub(super) fn set_floor_2_filler_high(&mut self, value: u8) {
        self.floor_2_filler_tiles = (self.floor_2_filler_tiles & 0x00ff) | (u16::from(value) << 8);
    }

    pub(super) fn set_floor_1_filler_low(&mut self, value: u8) {
        self.floor_1_filler_tiles = (self.floor_1_filler_tiles & 0xff00) | u16::from(value);
    }

    pub(super) fn set_floor_2_filler_low(&mut self, value: u8) {
        self.floor_2_filler_tiles = (self.floor_2_filler_tiles & 0xff00) | u16::from(value);
    }

    pub(super) fn set_room_layout_and_starting_quadrant(&mut self, value: u16) {
        self.room_layout_and_starting_quadrant = value;
    }

    pub(crate) fn room_layout_and_starting_quadrant(&self) -> u16 {
        self.room_layout_and_starting_quadrant
    }
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct DungeonRoomEffectsState {
    pub(super) blast_wall_x_open: u8,
    pub(super) blast_wall_y_open: u8,
    pub(super) crush_wall_progress: u16,
    pub(super) blast_wall_door_index_x2: u16,
    pub(super) moving_wall_dot_pointer: u8,
    pub(super) moving_wall_write_point: u16,
    /// `SWYKPT` in the original: the star-switch floor phase, toggled by a
    /// pressed star tile and read to pick which half of the star CHR to restore.
    pub(super) star_tile_phase: u8,
    pub(super) fixed_color_plusminus: u8,
    pub(super) trap_trigger_latch: u8,
    pub(super) bomb_trap_activation: u8,
    pub(super) moving_wall_replacement_buffer: Vec<u16>,
}

impl Default for DungeonRoomEffectsState {
    fn default() -> Self {
        Self {
            blast_wall_x_open: 0,
            blast_wall_y_open: 0,
            crush_wall_progress: 0,
            blast_wall_door_index_x2: 0,
            moving_wall_dot_pointer: 0,
            moving_wall_write_point: 0,
            star_tile_phase: 0,
            fixed_color_plusminus: 0,
            trap_trigger_latch: 0,
            bomb_trap_activation: 0,
            moving_wall_replacement_buffer: vec![0; MOVING_WALL_REPLACEMENT_WORDS],
        }
    }
}

impl DungeonRoomEffectsState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        let mut moving_wall_replacement_buffer = vec![0; MOVING_WALL_REPLACEMENT_WORDS];
        for (index, value) in moving_wall_replacement_buffer.iter_mut().enumerate() {
            *value = read_le_u16(ram, MOVING_WALL_REPLACEMENT_BUFFER + index * 2);
        }
        Self {
            blast_wall_x_open: ram.get(DUNG_BLASTWALL_FLAG_X).copied().unwrap_or(0),
            blast_wall_y_open: ram.get(DUNG_BLASTWALL_FLAG_Y).copied().unwrap_or(0),
            crush_wall_progress: read_le_u16(ram, CRUSH_WALL_PROGRESS),
            blast_wall_door_index_x2: read_le_u16(ram, CRUSH_WALL_DOOR_INDEX_X2),
            moving_wall_dot_pointer: ram.get(MOVING_WALL_DOT_POINTER).copied().unwrap_or(0),
            moving_wall_write_point: read_le_u16(ram, MOVING_WALL_WRITE_POINT),
            star_tile_phase: ram.get(STAR_TILE_PHASE).copied().unwrap_or(0),
            fixed_color_plusminus: ram
                .get(OVERWORLD_FIXED_COLOR_PLUSMINUS)
                .copied()
                .unwrap_or(0),
            trap_trigger_latch: ram.get(DUNGEON_TRAP_TRIGGER_LATCH).copied().unwrap_or(0),
            bomb_trap_activation: ram.get(ACTIVATE_BOMB_TRAP_OVERLORD).copied().unwrap_or(0),
            moving_wall_replacement_buffer,
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_byte(DUNG_BLASTWALL_FLAG_X, self.blast_wall_x_open);
        ram.write_byte(DUNG_BLASTWALL_FLAG_Y, self.blast_wall_y_open);
        ram.write_word(CRUSH_WALL_PROGRESS, self.crush_wall_progress);
        ram.write_word(CRUSH_WALL_DOOR_INDEX_X2, self.blast_wall_door_index_x2);
        ram.write_byte(MOVING_WALL_DOT_POINTER, self.moving_wall_dot_pointer);
        ram.write_word(MOVING_WALL_WRITE_POINT, self.moving_wall_write_point);
        ram.write_byte(STAR_TILE_PHASE, self.star_tile_phase);
        ram.write_byte(OVERWORLD_FIXED_COLOR_PLUSMINUS, self.fixed_color_plusminus);
        ram.write_byte(DUNGEON_TRAP_TRIGGER_LATCH, self.trap_trigger_latch);
        ram.write_byte(ACTIVATE_BOMB_TRAP_OVERLORD, self.bomb_trap_activation);
        for (index, &value) in self.moving_wall_replacement_buffer.iter().enumerate() {
            ram.write_word(MOVING_WALL_REPLACEMENT_BUFFER + index * 2, value);
        }
    }

    pub(crate) fn blast_wall_x_open(&self) -> bool {
        self.blast_wall_x_open != 0
    }

    pub(crate) fn blast_wall_y_open(&self) -> bool {
        self.blast_wall_y_open != 0
    }

    pub(crate) fn crush_wall_progress(&self) -> u16 {
        self.crush_wall_progress
    }

    pub(crate) fn moving_wall_dot_pointer(&self) -> u8 {
        self.moving_wall_dot_pointer
    }

    pub(crate) fn moving_wall_dot_index(&self) -> usize {
        usize::from(self.moving_wall_dot_pointer >> 1) & 7
    }

    pub(crate) fn moving_wall_write_point(&self) -> u16 {
        self.moving_wall_write_point
    }

    pub(crate) fn fixed_color_plusminus(&self) -> u8 {
        self.fixed_color_plusminus
    }

    pub(crate) fn blast_wall_door_index_x2(&self) -> u16 {
        self.blast_wall_door_index_x2
    }

    pub(crate) fn trap_trigger_latch(&self) -> u8 {
        self.trap_trigger_latch
    }

    pub(crate) fn has_bomb_trap_activation(&self) -> bool {
        self.bomb_trap_activation != 0
    }

    pub(super) fn fill_moving_wall_replacement_buffer(&mut self, value: u16) {
        self.moving_wall_replacement_buffer.fill(value);
    }

    pub(super) fn set_moving_wall_write_point(&mut self, value: u16) {
        self.moving_wall_write_point = value;
    }

    pub(super) fn set_moving_wall_dot_pointer(&mut self, value: u8) {
        self.moving_wall_dot_pointer = value;
    }

    pub(super) fn set_fixed_color_plusminus(&mut self, value: u8) {
        self.fixed_color_plusminus = value;
    }

    pub(crate) fn star_tile_phase(&self) -> u8 {
        self.star_tile_phase
    }

    pub(super) fn toggle_star_tile_phase(&mut self) {
        self.star_tile_phase ^= 1;
    }

    pub(super) fn clear_star_tile_phase(&mut self) {
        self.star_tile_phase = 0;
    }

    pub(super) fn set_blast_wall_door_index_x2(&mut self, value: u16) {
        self.blast_wall_door_index_x2 = value;
    }

    pub(super) fn set_blast_wall_door_index(&mut self, door: usize) {
        self.set_blast_wall_door_index_x2((door * 2) as u16);
    }

    pub(super) fn clear_blast_wall_door_index(&mut self) {
        self.set_blast_wall_door_index_x2(0);
    }

    pub(super) fn mark_blast_wall_x_open(&mut self) {
        self.blast_wall_x_open = 1;
    }

    pub(super) fn mark_blast_wall_y_open(&mut self) {
        self.blast_wall_y_open = 1;
    }

    pub(super) fn clear_blast_wall_state(&mut self) {
        self.blast_wall_x_open = 0;
        self.blast_wall_y_open = 0;
        self.crush_wall_progress = 0;
        self.blast_wall_door_index_x2 = 0;
    }

    pub(super) fn set_crush_wall_progress(&mut self, value: u16) {
        self.crush_wall_progress = value;
    }

    pub(super) fn set_crush_wall_progress_low(&mut self, value: u8) {
        self.crush_wall_progress = (self.crush_wall_progress & 0xff00) | u16::from(value);
    }

    pub(super) fn increment_trap_trigger_latch(&mut self) {
        self.trap_trigger_latch = self.trap_trigger_latch.wrapping_add(1);
    }

    pub(super) fn mark_trap_trigger_latched(&mut self) {
        self.trap_trigger_latch = 1;
    }

    pub(crate) fn clear_trap_trigger_latch(&mut self) {
        self.trap_trigger_latch = 0;
    }

    pub(crate) fn set_activate_bomb_trap_overlord(&mut self, value: u8) {
        self.bomb_trap_activation = value;
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct DungeonRoomItemState {
    pub(super) num_chests_x2: u16,
    pub(super) num_big_key_locks_x2: u16,
    pub(super) replacement_tile_destination_x2: u16,
    pub(super) replacement_tile_source_x2: u16,
    pub(super) chest_locations: [u16; DUNGEON_CHEST_LOCATION_COUNT],
    pub(super) replacement_tilemap_quads: [[u16; 4]; DUNGEON_ROOM_ITEM_SLOT_COUNT],
}

impl DungeonRoomItemState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        let mut chest_locations = [0; DUNGEON_CHEST_LOCATION_COUNT];
        for (index, slot) in chest_locations.iter_mut().enumerate() {
            *slot = read_le_u16(ram, DUNG_CHEST_LOCATIONS + index * 2);
        }
        let mut replacement_tilemap_quads = [[0; 4]; DUNGEON_ROOM_ITEM_SLOT_COUNT];
        for (index, quad) in replacement_tilemap_quads.iter_mut().enumerate() {
            *quad = [
                read_le_u16(ram, REPLACEMENT_TILEMAP_UL + index * 2),
                read_le_u16(ram, REPLACEMENT_TILEMAP_LL + index * 2),
                read_le_u16(ram, REPLACEMENT_TILEMAP_UR + index * 2),
                read_le_u16(ram, REPLACEMENT_TILEMAP_LR + index * 2),
            ];
        }
        Self {
            num_chests_x2: read_le_u16(ram, DUNG_NUM_CHESTS_X2),
            num_big_key_locks_x2: read_le_u16(ram, DUNG_NUM_BIGKEY_LOCKS_X2),
            replacement_tile_destination_x2: read_le_u16(ram, DUNG_REPLACEMENT_TILE_DST_POS_X2),
            replacement_tile_source_x2: read_le_u16(ram, DUNG_REPLACEMENT_TILE_SRC_POS_X2),
            chest_locations,
            replacement_tilemap_quads,
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_word(DUNG_NUM_CHESTS_X2, self.num_chests_x2);
        ram.write_word(DUNG_NUM_BIGKEY_LOCKS_X2, self.num_big_key_locks_x2);
        ram.write_word(
            DUNG_REPLACEMENT_TILE_DST_POS_X2,
            self.replacement_tile_destination_x2,
        );
        ram.write_word(
            DUNG_REPLACEMENT_TILE_SRC_POS_X2,
            self.replacement_tile_source_x2,
        );
        for (index, &location) in self.chest_locations.iter().enumerate() {
            ram.write_word(DUNG_CHEST_LOCATIONS + index * 2, location);
        }
        for (index, quad) in self.replacement_tilemap_quads.iter().enumerate() {
            ram.write_word(REPLACEMENT_TILEMAP_UL + index * 2, quad[0]);
            ram.write_word(REPLACEMENT_TILEMAP_LL + index * 2, quad[1]);
            ram.write_word(REPLACEMENT_TILEMAP_UR + index * 2, quad[2]);
            ram.write_word(REPLACEMENT_TILEMAP_LR + index * 2, quad[3]);
        }
    }

    pub(crate) fn num_chests_x2(&self) -> u16 {
        self.num_chests_x2
    }

    pub(crate) fn clear_item_counts(&mut self) {
        self.num_chests_x2 = 0;
        self.num_big_key_locks_x2 = 0;
    }

    pub(crate) fn num_big_key_locks_x2(&self) -> u16 {
        self.num_big_key_locks_x2
    }

    pub(crate) fn chest_reveal_cursor_reached_end(&self, cursor_x2: u16) -> bool {
        cursor_x2 == self.num_chests_x2
    }

    pub(crate) fn replacement_tile_destination_x2(&self) -> u16 {
        self.replacement_tile_destination_x2
    }

    pub(crate) fn replacement_tile_source_pos(&self) -> u16 {
        self.replacement_tile_source_x2 >> 1
    }

    pub(crate) fn chest_location(&self, index: usize) -> u16 {
        self.chest_locations.get(index).copied().unwrap_or(0)
    }

    pub(crate) fn chest_location_for_cursor(&self, cursor_x2: u16) -> u16 {
        self.chest_location(usize::from(cursor_x2 >> 1))
    }

    pub(crate) fn chest_location_for_offset_x2(&self, offset_x2: usize) -> u16 {
        self.chest_location(offset_x2 >> 1)
    }

    pub(crate) fn replacement_tilemap_quad(&self, index: usize) -> [u16; 4] {
        self.replacement_tilemap_quads
            .get(index)
            .copied()
            .unwrap_or([0; 4])
    }

    pub(crate) fn set_num_chests_x2(&mut self, value: u16) {
        self.num_chests_x2 = value;
    }

    pub(crate) fn set_num_big_key_locks_x2(&mut self, value: u16) {
        self.num_big_key_locks_x2 = value;
    }

    pub(crate) fn append_chest_location_and_sync_big_key_count(&mut self, value: u16) -> usize {
        let index = self.advance_chest_and_big_key_counts();
        self.set_chest_location(index, value);
        index
    }

    pub(crate) fn advance_chest_and_big_key_counts(&mut self) -> usize {
        let index = usize::from(self.num_chests_x2) >> 1;
        let next = ((index + 1) * 2) as u16;
        self.set_num_chests_x2(next);
        self.set_num_big_key_locks_x2(next);
        index
    }

    pub(crate) fn advance_big_key_lock_count(&mut self) -> usize {
        let index = usize::from(self.num_big_key_locks_x2) >> 1;
        self.set_num_big_key_locks_x2(((index + 1) * 2) as u16);
        index
    }

    pub(crate) fn set_chest_location(&mut self, index: usize, value: u16) {
        if let Some(location) = self.chest_locations.get_mut(index) {
            *location = value;
        }
    }

    pub(crate) fn set_chest_location_for_offset_x2(&mut self, offset_x2: usize, value: u16) {
        self.set_chest_location(offset_x2 >> 1, value);
    }

    pub(crate) fn set_replacement_tile_destination_x2(&mut self, value: u16) {
        self.replacement_tile_destination_x2 = value;
    }

    pub(crate) fn set_replacement_tile_source_x2(&mut self, value: u16) {
        self.replacement_tile_source_x2 = value;
    }

    pub(crate) fn clear_replacement_tile_destination(&mut self) {
        self.set_replacement_tile_destination_x2(0);
    }

    pub(crate) fn clear_chest_location(&mut self, index: usize) {
        self.set_chest_location(index, 0);
    }

    pub(crate) fn set_replacement_tilemap_quad(&mut self, index: usize, quad: [u16; 4]) {
        if let Some(slot) = self.replacement_tilemap_quads.get_mut(index) {
            *slot = quad;
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct DungeonStairListsState {
    pub(super) counters: [u16; DUNGEON_STAIR_LIST_COUNT],
    pub(super) inter_staircases: [u16; DUNGEON_INTER_STAIRCASE_TABLE_WORDS],
    pub(super) stairs_table_1: [u16; DUNGEON_STAIR_TABLE_1_WORDS],
    pub(super) stairs_table_2: [u16; DUNGEON_STAIR_TABLE_2_WORDS],
}

impl DungeonStairListsState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        let mut counters = [0; DUNGEON_STAIR_LIST_COUNT];
        for list in ALL_DUNGEON_STAIR_LISTS {
            counters[stair_list_index(list)] = read_le_u16(ram, stair_list_counter_address(list));
        }

        let mut inter_staircases = [0; DUNGEON_INTER_STAIRCASE_TABLE_WORDS];
        for (index, position) in inter_staircases.iter_mut().enumerate() {
            *position = read_le_u16(ram, DUNG_INTER_STAIRCASES + index * 2);
        }

        let mut stairs_table_1 = [0; DUNGEON_STAIR_TABLE_1_WORDS];
        for (index, position) in stairs_table_1.iter_mut().enumerate() {
            *position = read_le_u16(ram, DUNG_STAIRS_TABLE_1 + index * 2);
        }

        let mut stairs_table_2 = [0; DUNGEON_STAIR_TABLE_2_WORDS];
        for (index, position) in stairs_table_2.iter_mut().enumerate() {
            *position = read_le_u16(ram, DUNG_STAIRS_TABLE_2 + index * 2);
        }

        Self {
            counters,
            inter_staircases,
            stairs_table_1,
            stairs_table_2,
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        for list in ALL_DUNGEON_STAIR_LISTS {
            ram.write_word(
                stair_list_counter_address(list),
                self.stair_list_count(list),
            );
        }

        for (index, position) in self.inter_staircases.iter().enumerate() {
            ram.write_word(DUNG_INTER_STAIRCASES + index * 2, *position);
        }

        for (index, position) in self.stairs_table_1.iter().enumerate() {
            ram.write_word(DUNG_STAIRS_TABLE_1 + index * 2, *position);
        }

        for (index, position) in self.stairs_table_2.iter().enumerate() {
            ram.write_word(DUNG_STAIRS_TABLE_2 + index * 2, *position);
        }
    }

    pub(crate) fn stair_list_count(&self, list: DungeonStairList) -> u16 {
        self.counters[stair_list_index(list)]
    }

    pub(crate) fn stair_list_tilemap_pos(&self, list: DungeonStairList, offset_x2: u16) -> u16 {
        let index = usize::from(offset_x2 >> 1);
        match stair_list_table(list) {
            DungeonStairTilemapTable::Stairs1 => {
                self.stairs_table_1.get(index).copied().unwrap_or(0)
            }
            DungeonStairTilemapTable::Stairs2 => {
                self.stairs_table_2.get(index).copied().unwrap_or(0)
            }
        }
    }

    pub(crate) fn inter_staircase_pos(&self, index: usize) -> u16 {
        self.inter_staircases.get(index).copied().unwrap_or(0)
    }

    pub(crate) fn set_stair_list_count(&mut self, list: DungeonStairList, value: u16) {
        self.counters[stair_list_index(list)] = value;
    }

    pub(crate) fn clear_all_counts(&mut self) {
        self.counters.fill(0);
    }

    pub(crate) fn sync_stair_list_counts(&mut self, lists: &[DungeonStairList], value: u16) {
        for &list in lists {
            self.set_stair_list_count(list, value);
        }
    }

    pub(crate) fn append_interroom_staircase(&mut self, list: DungeonStairList, tilemap_pos: u16) -> u16 {
        let index = usize::from(self.stair_list_count(list)) >> 1;
        if let Some(position) = self.inter_staircases.get_mut(index) {
            *position = tilemap_pos;
        }
        self.stair_list_count(list).wrapping_add(2)
    }

    pub(crate) fn append_bg1_stair_table_position(&mut self, list: DungeonStairList, tilemap_pos: u16) -> u16 {
        let index = usize::from(self.stair_list_count(list)) >> 1;
        if let Some(position) = self.stairs_table_1.get_mut(index) {
            *position = tilemap_pos;
        }
        let next = self.stair_list_count(list).wrapping_add(2);
        self.set_stair_list_count(list, next);
        next
    }

    pub(crate) fn append_stair_table_position(&mut self, list: DungeonStairList, tilemap_pos: u16) -> u16 {
        let index = usize::from(self.stair_list_count(list)) >> 1;
        match stair_list_table(list) {
            DungeonStairTilemapTable::Stairs1 => {
                if let Some(position) = self.stairs_table_1.get_mut(index) {
                    *position = tilemap_pos;
                }
            }
            DungeonStairTilemapTable::Stairs2 => {
                if let Some(position) = self.stairs_table_2.get_mut(index) {
                    *position = tilemap_pos;
                }
            }
        }
        let next = self.stair_list_count(list).wrapping_add(2);
        self.set_stair_list_count(list, next);
        next
    }

    pub(crate) fn promote_water_stairs_to_active(&mut self) {
        let north_stairs = self.stair_list_count(DungeonStairList::InRoomUpNorthWater);
        let active_ladders = self.stair_list_count(DungeonStairList::ActivatedWaterLadders);
        let south_stairs = self.stair_list_count(DungeonStairList::InRoomUpSouthWater);
        self.set_stair_list_count(DungeonStairList::InterPseudoUpNorth, north_stairs);
        self.set_stair_list_count(DungeonStairList::WaterSideStepSwitch, active_ladders);
        self.set_stair_list_count(DungeonStairList::ActivatedWaterLadders, 0);
        self.set_stair_list_count(DungeonStairList::InRoomUpNorthWater, 0);
        self.set_stair_list_count(DungeonStairList::WetStairs, south_stairs);
        self.set_stair_list_count(DungeonStairList::InRoomUpSouthWater, 0);
    }

    pub(crate) fn set_inter_staircase_pos(&mut self, index: usize, value: u16) {
        if let Some(position) = self.inter_staircases.get_mut(index) {
            *position = value;
        }
    }
}

pub(super) const ALL_DUNGEON_STAIR_LISTS: [DungeonStairList; DUNGEON_STAIR_LIST_COUNT] = [
    DungeonStairList::InterRoomUpNorth,
    DungeonStairList::InterRoomSouthDown,
    DungeonStairList::InRoomUpNorth,
    DungeonStairList::InRoomSouthDown,
    DungeonStairList::InterPseudoUpNorth,
    DungeonStairList::InRoomUpNorthWater,
    DungeonStairList::ActivatedWaterLadders,
    DungeonStairList::WetStairs,
    DungeonStairList::InRoomUpSouthWater,
    DungeonStairList::Stairs1,
    DungeonStairList::Stairs2,
    DungeonStairList::WaterLadders,
    DungeonStairList::WaterSideStepSwitch,
    DungeonStairList::WallUpNorthSpiral,
    DungeonStairList::WallDownNorthSpiral,
    DungeonStairList::WallUpNorthSpiralBg1,
    DungeonStairList::WallDownNorthSpiralBg1,
    DungeonStairList::InterRoomUpNorthStraight,
    DungeonStairList::InterRoomUpSouthStraight,
    DungeonStairList::InterRoomDownNorthStraight,
    DungeonStairList::InterRoomDownSouthStraight,
];

#[derive(Clone, Copy)]
pub(super) enum DungeonStairTilemapTable {
    Stairs1,
    Stairs2,
}

pub(super) fn stair_list_index(list: DungeonStairList) -> usize {
    match list {
        DungeonStairList::InterRoomUpNorth => 0,
        DungeonStairList::InterRoomSouthDown => 1,
        DungeonStairList::InRoomUpNorth => 2,
        DungeonStairList::InRoomSouthDown => 3,
        DungeonStairList::InterPseudoUpNorth => 4,
        DungeonStairList::InRoomUpNorthWater => 5,
        DungeonStairList::ActivatedWaterLadders => 6,
        DungeonStairList::WetStairs => 7,
        DungeonStairList::InRoomUpSouthWater => 8,
        DungeonStairList::Stairs1 => 9,
        DungeonStairList::Stairs2 => 10,
        DungeonStairList::WaterLadders => 11,
        DungeonStairList::WaterSideStepSwitch => 12,
        DungeonStairList::WallUpNorthSpiral => 13,
        DungeonStairList::WallDownNorthSpiral => 14,
        DungeonStairList::WallUpNorthSpiralBg1 => 15,
        DungeonStairList::WallDownNorthSpiralBg1 => 16,
        DungeonStairList::InterRoomUpNorthStraight => 17,
        DungeonStairList::InterRoomUpSouthStraight => 18,
        DungeonStairList::InterRoomDownNorthStraight => 19,
        DungeonStairList::InterRoomDownSouthStraight => 20,
    }
}

pub(super) fn stair_list_counter_address(list: DungeonStairList) -> usize {
    match list {
        DungeonStairList::InterRoomUpNorth => DUNG_NUM_INTER_ROOM_UPNORTH_STAIRS_LOCAL,
        DungeonStairList::InterRoomSouthDown => DUNG_NUM_INTER_ROOM_SOUTHDOWN_STAIRS_LOCAL,
        DungeonStairList::InRoomUpNorth => DUNG_NUM_INROOM_UPNORTH_STAIRS,
        DungeonStairList::InRoomSouthDown => DUNG_NUM_INROOM_SOUTHDOWN_STAIRS_LOCAL,
        DungeonStairList::InterPseudoUpNorth => DUNG_NUM_INTERPSEUDO_UPNORTH_STAIRS,
        DungeonStairList::InRoomUpNorthWater => DUNG_NUM_INROOM_UPNORTH_STAIRS_WATER,
        DungeonStairList::ActivatedWaterLadders => DUNG_NUM_ACTIVATED_WATER_LADDERS,
        DungeonStairList::WetStairs => DUNG_NUM_STAIRS_WET,
        DungeonStairList::InRoomUpSouthWater => DUNG_NUM_INROOM_UPSOUTH_STAIRS_WATER,
        DungeonStairList::Stairs1 => DUNG_NUM_STAIRS_1,
        DungeonStairList::Stairs2 => DUNG_NUM_STAIRS_2,
        DungeonStairList::WaterLadders => DUNG_NUM_WATER_LADDERS_LOCAL,
        DungeonStairList::WaterSideStepSwitch => WATER_SIDE_STEP_SWITCH,
        DungeonStairList::WallUpNorthSpiral => DUNG_NUM_WALL_UPNORTH_SPIRAL_STAIRS_LOCAL,
        DungeonStairList::WallDownNorthSpiral => DUNG_NUM_WALL_DOWNNORTH_SPIRAL_STAIRS_LOCAL,
        DungeonStairList::WallUpNorthSpiralBg1 => DUNG_NUM_WALL_UPNORTH_SPIRAL_STAIRS_2_LOCAL,
        DungeonStairList::WallDownNorthSpiralBg1 => DUNG_NUM_WALL_DOWNNORTH_SPIRAL_STAIRS_2_LOCAL,
        DungeonStairList::InterRoomUpNorthStraight => {
            DUNG_NUM_INTER_ROOM_UPNORTH_STRAIGHT_STAIRS_LOCAL
        }
        DungeonStairList::InterRoomUpSouthStraight => {
            DUNG_NUM_INTER_ROOM_UPSOUTH_STRAIGHT_STAIRS_LOCAL
        }
        DungeonStairList::InterRoomDownNorthStraight => {
            DUNG_NUM_INTER_ROOM_DOWNNORTH_STRAIGHT_STAIRS_LOCAL
        }
        DungeonStairList::InterRoomDownSouthStraight => {
            DUNG_NUM_INTER_ROOM_DOWNSOUTH_STRAIGHT_STAIRS_LOCAL
        }
    }
}

pub(super) fn stair_list_table(list: DungeonStairList) -> DungeonStairTilemapTable {
    match list {
        DungeonStairList::WetStairs
        | DungeonStairList::InRoomUpSouthWater
        | DungeonStairList::Stairs1
        | DungeonStairList::Stairs2 => DungeonStairTilemapTable::Stairs2,
        _ => DungeonStairTilemapTable::Stairs1,
    }
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct DungeonBg2AttributeState {
    pub(super) attrs: Vec<NativeTile>,
}

impl Default for DungeonBg2AttributeState {
    fn default() -> Self {
        Self {
            attrs: vec![NativeTile::GROUND; DUNGEON_BG2_ATTR_BUFFER_LEN],
        }
    }
}

impl DungeonBg2AttributeState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        let mut attrs = vec![NativeTile::GROUND; DUNGEON_BG2_ATTR_BUFFER_LEN];
        let available = ram.len().saturating_sub(DUNGEON_BG2_ATTR_TABLE);
        let len = attrs.len().min(available);
        NativeTile::import_slice(
            &mut attrs[..len],
            &ram[DUNGEON_BG2_ATTR_TABLE..DUNGEON_BG2_ATTR_TABLE + len],
        );
        Self { attrs }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        let available = ram.len().saturating_sub(DUNGEON_BG2_ATTR_TABLE);
        let len = self.attrs.len().min(available);
        let mut bytes = vec![0u8; len];
        NativeTile::export_slice(&self.attrs[..len], &mut bytes);
        ram.write_range(DUNGEON_BG2_ATTR_TABLE..DUNGEON_BG2_ATTR_TABLE + len, &bytes);
    }

    pub(crate) fn bg2_attr(&self, offset: usize) -> u8 {
        self.bg2_tile(offset).cartridge_attribute()
    }

    pub(crate) fn bg2_tiles(&self, offset: usize) -> crate::tile_definition::TilePair {
        crate::tile_definition::TilePair([self.bg2_tile(offset), self.bg2_tile(offset + 1)])
    }

    pub(crate) fn bg1_tiles(&self, offset: usize) -> crate::tile_definition::TilePair {
        crate::tile_definition::TilePair([self.bg1_tile(offset), self.bg1_tile(offset + 1)])
    }

    pub(crate) fn bg2_attr_word(&self, offset: usize) -> u16 {
        u16::from(self.bg2_attr(offset)) | (u16::from(self.bg2_attr(offset + 1)) << 8)
    }

    pub(crate) fn bg2_tile(&self, offset: usize) -> NativeTile {
        self.attrs.get(offset).copied().unwrap_or_default()
    }

    pub(crate) fn bg1_tile(&self, offset: usize) -> NativeTile {
        self.bg2_tile(DUNGEON_BG1_ATTR_BUFFER_OFFSET + offset)
    }

    pub(crate) fn bg2_attr_pair(&self, offset: usize) -> Option<(u8, u8)> {
        Some((
            self.attrs.get(offset)?.cartridge_attribute(),
            self.attrs
                .get(offset.wrapping_add(1))?
                .cartridge_attribute(),
        ))
    }

    #[cfg(test)]
    pub(crate) fn bg2_attr_slice(&self, start: usize, len: usize) -> Vec<u8> {
        self.attrs[start..start + len]
            .iter()
            .map(|tile| tile.cartridge_attribute())
            .collect()
    }

    pub(super) fn set_bg2_tile(&mut self, offset: usize, tile: NativeTile) {
        self.attrs[offset] = tile;
    }

    pub(super) fn set_bg2_tiles(&mut self, offset: usize, tiles: [NativeTile; 2]) {
        self.attrs[offset..offset + 2].copy_from_slice(&tiles);
    }

    pub(super) fn set_bg1_tiles(&mut self, offset: usize, tiles: [NativeTile; 2]) {
        self.set_bg2_tiles(DUNGEON_BG1_ATTR_BUFFER_OFFSET + offset, tiles);
    }

    #[cfg(test)]
    pub(super) fn set_bg2_attr(&mut self, offset: usize, value: u8) {
        self.set_bg2_tile(offset, NativeTile::from_cartridge(value));
    }

    // Overworld transitions reuse this bank for packed map graphics. Preserve
    // both byte identities without treating this as a gameplay tile edit.
    pub(super) fn import_aliased_map8_word(&mut self, offset: usize, value: u16) {
        self.set_bg2_tiles(offset, NativeTile::import_pair(value));
    }

    #[cfg(test)]
    pub(super) fn fill_bg2_attr_range(&mut self, start: usize, len: usize, value: u8) {
        self.attrs[start..start + len].fill(NativeTile::from_cartridge(value));
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct DungeonSavegameState {
    pub(super) state_bits: u16,
}

impl DungeonSavegameState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        Self {
            state_bits: read_le_u16(ram, DUNG_SAVEGAME_STATE_BITS),
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_word(DUNG_SAVEGAME_STATE_BITS, self.state_bits);
    }

    pub(crate) fn savegame_state_bits(&self) -> u16 {
        self.state_bits
    }

    pub(crate) fn set_savegame_state_bits(&mut self, value: u16) {
        self.state_bits = value;
    }

    pub(crate) fn clear_savegame_state_bits(&mut self) {
        self.state_bits = 0;
    }

    pub(crate) fn clear_savegame_state_high(&mut self) {
        self.state_bits &= 0x00ff;
    }

    pub(crate) fn clear_savegame_state_low(&mut self) {
        self.state_bits &= 0xff00;
    }

    pub(crate) fn set_savegame_state_high_bits(&mut self, mask: u8) {
        self.state_bits |= u16::from(mask) << 8;
    }

    pub(crate) fn or_savegame_state_bits(&mut self, mask: u16) -> u16 {
        self.state_bits |= mask;
        self.state_bits
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct DungeonTorchState {
    pub(super) timers: [u8; DUNGEON_TORCH_TIMER_COUNT],
    pub(super) target: NativeTile,
    pub(super) lit_torches: u8,
    pub(super) lights_out_request: u8,
    pub(super) lights_out_request_copy: u8,
    pub(super) dark_with_lantern: u8,
    pub(super) ganon_torch_count: u8,
    pub(super) torches_start_index: u16,
    pub(super) torch_index: u16,
    pub(super) torch_data_words: Vec<u16>,
}

impl DungeonTorchState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        let mut timers = [0; DUNGEON_TORCH_TIMER_COUNT];
        for (index, timer) in timers.iter_mut().enumerate() {
            *timer = ram.get(TORCH_TIMERS + index).copied().unwrap_or(0);
        }

        let mut torch_data_words = vec![0; DUNGEON_TORCH_DATA_SCAN_WORDS];
        for (index, word) in torch_data_words.iter_mut().enumerate() {
            *word = read_le_u16(ram, DUNGEON_TORCH_DATA + index * 2);
        }

        Self {
            timers,
            target: NativeTile::from_cartridge(ram.get(DUNGEON_TORCH_ATTR).copied().unwrap_or(0)),
            lit_torches: ram.get(DUNG_NUM_LIT_TORCHES).copied().unwrap_or(0),
            lights_out_request: ram.get(DUNG_WANT_LIGHTS_OUT).copied().unwrap_or(0),
            lights_out_request_copy: ram.get(DUNG_WANT_LIGHTS_OUT_COPY).copied().unwrap_or(0),
            dark_with_lantern: ram.get(HDR_DUNGEON_DARK_WITH_LANTERN).copied().unwrap_or(0),
            ganon_torch_count: ram.get(GANON_TORCH_COUNT).copied().unwrap_or(0),
            torches_start_index: read_le_u16(ram, DUNG_INDEX_OF_TORCHES_START),
            torch_index: read_le_u16(ram, DUNG_INDEX_OF_TORCHES),
            torch_data_words,
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_range(
            TORCH_TIMERS..TORCH_TIMERS + DUNGEON_TORCH_TIMER_COUNT,
            &self.timers,
        );
        ram.write_byte(DUNGEON_TORCH_ATTR, self.target.cartridge_attribute());
        ram.write_byte(DUNG_NUM_LIT_TORCHES, self.lit_torches);
        ram.write_byte(DUNG_WANT_LIGHTS_OUT, self.lights_out_request);
        ram.write_byte(DUNG_WANT_LIGHTS_OUT_COPY, self.lights_out_request_copy);
        ram.write_byte(HDR_DUNGEON_DARK_WITH_LANTERN, self.dark_with_lantern);
        ram.write_byte(GANON_TORCH_COUNT, self.ganon_torch_count);
        ram.write_word(DUNG_INDEX_OF_TORCHES_START, self.torches_start_index);
        ram.write_word(DUNG_INDEX_OF_TORCHES, self.torch_index);
        for (index, word) in self.torch_data_words.iter().enumerate() {
            ram.write_word(DUNGEON_TORCH_DATA + index * 2, *word);
        }
    }

    pub(crate) fn timer(&self, index: usize) -> u8 {
        self.timers.get(index).copied().unwrap_or(0)
    }

    /// Slot nibble of the targeted identity, as the original masked it.
    pub(crate) fn attr_index(&self) -> usize {
        self.target.object_slot()
    }

    /// The tile the torch logic was last pointed at; only a torch identity
    /// lights or extinguishes.
    pub(crate) fn target(&self) -> NativeTile {
        self.target
    }

    pub(crate) fn targets_torch(&self) -> bool {
        matches!(self.target.dungeon_role(), DungeonRole::Torch { .. })
    }

    pub(crate) fn lit_torches(&self) -> u8 {
        self.lit_torches
    }

    pub(crate) fn wants_lights_out(&self) -> u8 {
        self.lights_out_request
    }

    pub(crate) fn any_lights_out_request(&self) -> u8 {
        self.lights_out_request | self.lights_out_request_copy
    }

    pub(crate) fn dungeon_dark_with_lantern(&self) -> bool {
        self.dark_with_lantern != 0
    }

    pub(crate) fn dungeon_dark_with_lantern_raw(&self) -> u8 {
        self.dark_with_lantern
    }

    pub(crate) fn ganon_torch_count(&self) -> u8 {
        self.ganon_torch_count
    }

    pub(crate) fn torches_start_index(&self) -> u16 {
        self.torches_start_index
    }

    pub(crate) fn torch_index(&self) -> u16 {
        self.torch_index
    }

    pub(crate) fn torch_data_word_at_byte_offset(&self, byte_offset: usize) -> u16 {
        self.torch_data_words
            .get(byte_offset >> 1)
            .copied()
            .unwrap_or(0)
    }

    pub(super) fn clear_timer(&mut self, index: usize) {
        if let Some(timer) = self.timers.get_mut(index) {
            *timer = 0;
        }
    }

    pub(super) fn clear_timers(&mut self) {
        self.timers.fill(0);
    }

    pub(super) fn clear_torch_indices(&mut self) {
        self.torches_start_index = 0;
        self.torch_index = 0;
    }

    pub(super) fn set_timer(&mut self, index: usize, value: u8) {
        if let Some(timer) = self.timers.get_mut(index) {
            *timer = value;
        }
    }

    pub(super) fn clear_lit_torches(&mut self) {
        self.lit_torches = 0;
    }

    pub(super) fn increment_lit_torches(&mut self) -> u8 {
        self.lit_torches = self.lit_torches.wrapping_add(1);
        self.lit_torches
    }

    pub(super) fn decrement_lit_torches(&mut self) -> u8 {
        self.lit_torches = self.lit_torches.wrapping_sub(1);
        self.lit_torches
    }

    pub(super) fn set_lights_out_request(&mut self, value: u8) {
        self.lights_out_request = value;
    }

    pub(super) fn clear_lights_out_request(&mut self) {
        self.lights_out_request = 0;
    }

    pub(super) fn copy_lights_out_request(&mut self) {
        self.lights_out_request_copy = self.lights_out_request;
    }

    pub(super) fn clear_lights_out_requests(&mut self) {
        self.lights_out_request = 0;
        self.lights_out_request_copy = 0;
    }

    pub(super) fn set_dungeon_dark_with_lantern(&mut self) {
        self.dark_with_lantern = 1;
    }

    pub(super) fn set_dungeon_dark_with_lantern_raw(&mut self, value: u8) {
        self.dark_with_lantern = value;
    }

    pub(super) fn clear_dungeon_dark_with_lantern(&mut self) {
        self.dark_with_lantern = 0;
    }

    pub(super) fn set_torch_index_range_start(&mut self, value: u16) {
        self.torches_start_index = value;
    }

    pub(super) fn set_torch_index(&mut self, value: u16) {
        self.torch_index = value;
    }

    pub(super) fn set_torch_data_word_index(&mut self, index: usize, value: u16) {
        if let Some(word) = self.torch_data_words.get_mut(index) {
            *word = value;
        }
    }

    pub(super) fn set_target(&mut self, value: NativeTile) {
        self.target = value;
    }

    pub(super) fn clear_target(&mut self) {
        self.target = NativeTile::GROUND;
    }

    pub(super) fn set_ganon_torch_count(&mut self, value: u8) {
        self.ganon_torch_count = value;
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct DungeonEntranceBackupState {
    pub(super) exit_tile_themes: [u8; 4],
}

impl DungeonEntranceBackupState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        let mut exit_tile_themes = [0; 4];
        for (index, theme) in exit_tile_themes.iter_mut().enumerate() {
            *theme = ram
                .get(OVERWORLD_EXIT_TILE_THEME_INDEX + index)
                .copied()
                .unwrap_or(0);
        }
        Self { exit_tile_themes }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_range(
            OVERWORLD_EXIT_TILE_THEME_INDEX..OVERWORLD_EXIT_TILE_THEME_INDEX + 4,
            &self.exit_tile_themes,
        );
    }

    pub(crate) fn exit_tile_theme(&self, index: usize) -> u8 {
        self.exit_tile_themes.get(index).copied().unwrap_or(0)
    }

    pub(crate) fn cache_exit_tile_themes(&mut self, overworld: u8, main: u8, aux: u8, sprite: u8) {
        self.exit_tile_themes = [overworld, main, aux, sprite];
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct DungeonHeaderState {
    pub(super) tags: [u8; DUNGEON_HEADER_TAG_COUNT],
    pub(super) travel_destinations: [u8; DUNGEON_HEADER_TRAVEL_DESTINATION_COUNT],
    pub(super) plane_scratch: [u8; DUNGEON_HEADER_PLANE_SCRATCH_COUNT],
}

impl DungeonHeaderState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        let mut tags = [0; DUNGEON_HEADER_TAG_COUNT];
        for (index, tag) in tags.iter_mut().enumerate() {
            *tag = ram.get(DUNGEON_HEADER_TAG + index).copied().unwrap_or(0);
        }

        let mut travel_destinations = [0; DUNGEON_HEADER_TRAVEL_DESTINATION_COUNT];
        for (index, destination) in travel_destinations.iter_mut().enumerate() {
            *destination = ram
                .get(DUNGEON_HEADER_TRAVEL_DESTINATIONS + index)
                .copied()
                .unwrap_or(0);
        }

        let mut plane_scratch = [0; DUNGEON_HEADER_PLANE_SCRATCH_COUNT];
        for (index, plane) in plane_scratch.iter_mut().enumerate() {
            *plane = ram
                .get(DUNGEON_HEADER_HOLE_TELEPORTER_PLANE + index)
                .copied()
                .unwrap_or(0);
        }

        Self {
            tags,
            travel_destinations,
            plane_scratch,
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_range(
            DUNGEON_HEADER_TAG..DUNGEON_HEADER_TAG + DUNGEON_HEADER_TAG_COUNT,
            &self.tags,
        );
        ram.write_range(
            DUNGEON_HEADER_TRAVEL_DESTINATIONS
                ..DUNGEON_HEADER_TRAVEL_DESTINATIONS + DUNGEON_HEADER_TRAVEL_DESTINATION_COUNT,
            &self.travel_destinations,
        );
        ram.write_range(
            DUNGEON_HEADER_HOLE_TELEPORTER_PLANE
                ..DUNGEON_HEADER_HOLE_TELEPORTER_PLANE + DUNGEON_HEADER_PLANE_SCRATCH_COUNT,
            &self.plane_scratch,
        );
    }

    pub(crate) fn header_tag(&self, index: usize) -> u8 {
        self.tags.get(index).copied().unwrap_or(0)
    }

    pub(crate) fn primary_header_tag(&self) -> u8 {
        self.header_tag(0)
    }

    pub(crate) fn travel_destination(&self, index: usize) -> u8 {
        self.travel_destinations.get(index).copied().unwrap_or(0)
    }

    pub(crate) fn copy_travel_destinations_from_header(&mut self, header: &[u8]) {
        self.travel_destinations.copy_from_slice(&header[9..14]);
    }

    pub(crate) fn hole_teleporter_plane(&self, index: usize) -> u8 {
        self.plane_scratch.get(index).copied().unwrap_or(0)
    }

    pub(crate) fn staircase_plane(&self, index: usize) -> u8 {
        self.plane_scratch
            .get(DUNGEON_HEADER_STAIRCASE_PLANE - DUNGEON_HEADER_HOLE_TELEPORTER_PLANE + index)
            .copied()
            .unwrap_or(0)
    }

    pub(crate) fn set_hole_teleporter_planes(&mut self, packed: u8, extra: u8) {
        self.plane_scratch[0] = packed & 3;
        self.plane_scratch[1] = (packed >> 2) & 3;
        self.plane_scratch[2] = (packed >> 4) & 3;
        self.plane_scratch[3] = (packed >> 6) & 3;
        self.plane_scratch[4] = extra & 3;
    }

    pub(crate) fn set_header_tag(&mut self, index: usize, value: u8) {
        self.tags[index] = value;
    }

    pub(crate) fn clear_header_tag(&mut self, index: usize) {
        self.set_header_tag(index, 0);
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct DungeonScratchWordState {
    pub(super) r16: u16,
    pub(super) r18: u16,
}

impl DungeonScratchWordState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        Self {
            r16: read_le_u16(ram, DUNGEON_WORK_R16),
            r18: read_le_u16(ram, DUNGEON_WORK_R18),
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_word(DUNGEON_WORK_R16, self.r16);
        ram.write_word(DUNGEON_WORK_R18, self.r18);
    }

    pub(crate) fn high(&self) -> u8 {
        (self.r16 >> 8) as u8
    }

    pub(crate) fn word(&self) -> u16 {
        self.r16
    }

    pub(crate) fn minigame_previous_chest_choice(&self) -> u8 {
        self.r16 as u8
    }

    pub(crate) fn primary_word(&self) -> u16 {
        self.r16
    }

    pub(crate) fn secondary_word(&self) -> u16 {
        self.r18
    }

    pub(crate) fn primary_low(&self) -> u8 {
        self.r16 as u8
    }

    pub(crate) fn secondary_low(&self) -> u8 {
        self.r18 as u8
    }

    pub(crate) fn decrement_high(&mut self) -> u8 {
        let next = self.high().wrapping_sub(1);
        self.r16 = (self.r16 & 0x00ff) | (u16::from(next) << 8);
        next
    }

    pub(crate) fn set_word(&mut self, value: u16) {
        self.r16 = value;
    }

    pub(crate) fn set_liftable_tile_probe_position(&mut self, y: u16, x: u16) {
        self.r16 = y;
        self.r18 = x;
    }

    pub(crate) fn set_ganon_door_bounce_countdown(&mut self, value: u16) {
        self.set_word(value);
    }

    pub(crate) fn decrement_ganon_door_bounce_low(&mut self) -> u8 {
        let next = (self.r16 as u8).wrapping_sub(1);
        self.r16 = (self.r16 & 0xff00) | u16::from(next);
        next
    }

    pub(crate) fn clear_module_transition_counter(&mut self) {
        self.r16 &= 0xff00;
    }

    pub(crate) fn set_minigame_previous_chest_choice(&mut self, value: u8) {
        self.r16 = (self.r16 & 0xff00) | u16::from(value);
    }

    pub(crate) fn set_primary_word(&mut self, value: u16) {
        self.r16 = value;
    }

    pub(crate) fn set_secondary_word(&mut self, value: u16) {
        self.r18 = value;
    }

    pub(crate) fn clear_primary_word(&mut self) {
        self.set_primary_word(0);
    }

    pub(crate) fn set_primary_low(&mut self, value: u8) {
        self.r16 = (self.r16 & 0xff00) | u16::from(value);
    }

    pub(crate) fn decrement_primary_low(&mut self) -> u8 {
        let next = self.primary_low().wrapping_sub(1);
        self.set_primary_low(next);
        next
    }

    pub(crate) fn increment_secondary_low(&mut self) -> u8 {
        let next = self.secondary_low().wrapping_add(1);
        self.r18 = (self.r18 & 0xff00) | u16::from(next);
        next
    }
}

