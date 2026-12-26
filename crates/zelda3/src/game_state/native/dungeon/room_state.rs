//! Dungeon room tilemaps, environment, doors, floors, stairs, movable blocks, and object tracking.

use super::*;

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct DungeonRoomTilemapState {
    pub(super) bg1_tiles: Vec<u16>,
    pub(super) bg2_tiles: Vec<u16>,
    pub(super) line_pointer_bytes: Vec<u8>,
}

impl Default for DungeonRoomTilemapState {
    fn default() -> Self {
        Self {
            bg1_tiles: vec![0; DUNGEON_ROOM_TILEMAP_WORDS],
            bg2_tiles: vec![0; DUNGEON_ROOM_TILEMAP_WORDS],
            line_pointer_bytes: vec![0; DUNGEON_DRAW_LINE_POINTER_BYTES],
        }
    }
}

impl DungeonRoomTilemapState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        let mut state = Self::default();
        for index in 0..DUNGEON_ROOM_TILEMAP_WORDS {
            state.bg1_tiles[index] = read_le_u16(ram, DUNG_BG1 + index * 2);
            state.bg2_tiles[index] = read_le_u16(ram, DUNG_BG2 + index * 2);
        }
        for (index, byte) in state.line_pointer_bytes.iter_mut().enumerate() {
            *byte = ram.get(DUNG_LINE_PTRS_ROW0 + index).copied().unwrap_or(0);
        }
        state
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        self.write_tilemaps_to_ram(ram);
        self.write_line_pointers_to_ram(ram);
    }

    /// Project only the BG1/BG2 tilemaps. The line-pointer buffer
    /// (`DUNG_LINE_PTRS_ROW0` = 0xbf, 33 bytes → 0xbf-0xdf) overlaps the dungeon
    /// work registers R16/R18 (0xc8-0xcb) and the intro-sword bytes by SNES byte
    /// reuse, so it must NOT be re-stamped on every tile write — that would
    /// clobber the live scratch a lifted-tile/probe just set.
    pub(crate) fn write_tilemaps_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        for (index, tile) in self.bg1_tiles.iter().enumerate() {
            ram.write_word(DUNG_BG1 + index * 2, *tile);
        }
        for (index, tile) in self.bg2_tiles.iter().enumerate() {
            ram.write_word(DUNG_BG2 + index * 2, *tile);
        }
    }

    /// Project the line-pointer buffer (0xbf-0xdf). C writes these bytes only
    /// when room draw actually computes line pointers, so only the dedicated
    /// line-pointer setters call this — matching the C site that overwrites the
    /// overlapping work registers at exactly that moment.
    pub(crate) fn write_line_pointers_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        for (index, byte) in self.line_pointer_bytes.iter().enumerate() {
            ram.write_byte(DUNG_LINE_PTRS_ROW0 + index, *byte);
        }
    }

    /// Re-read the line-pointer cache from RAM so it tracks whatever currently
    /// occupies the overlapping scratch bytes. Used after a tilemap-only sync to
    /// keep the native cache coherent with RAM without writing the bytes back.
    pub(crate) fn reload_line_pointers_from_ram(&mut self, ram: &[u8]) {
        for (index, byte) in self.line_pointer_bytes.iter_mut().enumerate() {
            *byte = ram.get(DUNG_LINE_PTRS_ROW0 + index).copied().unwrap_or(0);
        }
    }

    /// Mirror the four words written by an overworld map32 decode (`dst`,
    /// `dst+2`, `dst+128`, `dst+130`) from RAM back into the live bg2 cache.
    ///
    /// The overworld map16 decode writes the BG2 tilemap as raw RAM, bypassing
    /// this cache. Without mirroring, the cache (loaded at frame start) stays
    /// stale: overworld readers (`overworld_bg2_word`) would read pre-decode
    /// tiles and the frame-end projection would clobber the decoded RAM.
    pub(crate) fn mirror_decoded_map32_from_ram(&mut self, ram: &[u8], dst: usize) {
        for offset in [0usize, 2, 128, 130] {
            let addr = dst + offset;
            if addr >= DUNG_BG2 && addr + 1 < DUNG_BG2 + DUNGEON_ROOM_TILEMAP_WORDS * 2 {
                self.bg2_tiles[(addr - DUNG_BG2) / 2] = read_le_u16(ram, addr);
            }
        }
    }

    pub(crate) fn bg1_tile(&self, index: usize) -> u16 {
        self.bg1_tiles.get(index).copied().unwrap_or(0)
    }

    pub(crate) fn bg2_tile(&self, index: usize) -> u16 {
        // Mirror set_bg2_tile's spill: an index past the BG2 word count reads the contiguous
        // BG1 span (C reads dung_bg2[index] flat).
        if index < DUNGEON_ROOM_TILEMAP_WORDS {
            self.bg2_tiles.get(index).copied().unwrap_or(0)
        } else {
            self.bg1_tiles
                .get(index - DUNGEON_ROOM_TILEMAP_WORDS)
                .copied()
                .unwrap_or(0)
        }
    }

    /// Tile source for the basic-attribute fill, which scans 0x2000 words. C
    /// reads `dung_bg2[index]`; dung_bg2 (0x2000) and dung_bg1 (0x4000) are
    /// contiguous in WRAM, so for index >= the BG2 tilemap length it actually
    /// reads the BG1 tilemap — that is how the BG1 attribute table's half is
    /// generated (the Rust buffers are separate, so fall through explicitly).
    pub(crate) fn attr_source_tile(&self, index: usize) -> u16 {
        if index < DUNGEON_ROOM_TILEMAP_WORDS {
            self.bg2_tile(index)
        } else {
            self.bg1_tile(index - DUNGEON_ROOM_TILEMAP_WORDS)
        }
    }

    pub(crate) fn bg2_tile_by_byte_pos(&self, pos: u16) -> u16 {
        self.bg2_tile((pos >> 1) as usize)
    }

    pub(crate) fn line_pointer_row0(&self, index: usize) -> u16 {
        self.line_pointer_word(index * 2)
    }

    pub(crate) fn first_line_pointer_row0(&self) -> u16 {
        self.line_pointer_row0(0)
    }

    pub(crate) fn room_tilemap_word(&self, base: usize, dsto: u16) -> u16 {
        self.tile_at_abs(base + dsto as usize * 2)
    }

    pub(crate) fn room_tilemap_word_by_byte_offset(&self, base: usize, byte_offset: usize) -> u16 {
        self.tile_at_abs(base + byte_offset)
    }

    /// Read a tilemap word by absolute WRAM byte offset, mirroring the raw-RAM
    /// semantics: a BG2 access whose offset overruns the BG2 span (the `0x1000`
    /// lower-level bit on a door position) spills into the contiguous BG1 span,
    /// exactly as `base + dsto*2` does against flat RAM.
    pub(super) fn tile_at_abs(&self, abs: usize) -> u16 {
        let span = DUNGEON_ROOM_TILEMAP_WORDS * 2;
        if abs >= DUNG_BG2 && abs < DUNG_BG2 + span {
            self.bg2_tile((abs - DUNG_BG2) / 2)
        } else if abs >= DUNG_BG1 && abs < DUNG_BG1 + span {
            self.bg1_tile((abs - DUNG_BG1) / 2)
        } else {
            0
        }
    }

    pub(super) fn set_tile_at_abs(&mut self, abs: usize, value: u16) {
        let span = DUNGEON_ROOM_TILEMAP_WORDS * 2;
        if abs >= DUNG_BG2 && abs < DUNG_BG2 + span {
            self.set_bg2_tile((abs - DUNG_BG2) / 2, value);
        } else if abs >= DUNG_BG1 && abs < DUNG_BG1 + span {
            self.set_bg1_tile((abs - DUNG_BG1) / 2, value);
        }
    }

    pub(super) fn line_pointer_word(&self, byte_offset: usize) -> u16 {
        let lo = self
            .line_pointer_bytes
            .get(byte_offset)
            .copied()
            .unwrap_or(0);
        let hi = self
            .line_pointer_bytes
            .get(byte_offset + 1)
            .copied()
            .unwrap_or(0);
        u16::from(lo) | (u16::from(hi) << 8)
    }

    pub(super) fn set_bg1_tile(&mut self, index: usize, value: u16) {
        if let Some(tile) = self.bg1_tiles.get_mut(index) {
            *tile = value;
        }
    }

    pub(super) fn set_bg2_tile(&mut self, index: usize, value: u16) {
        // dung_bg2 (0x2000) and dung_bg1 (0x4000) are contiguous in WRAM; C writes
        // `dung_bg2[index]` flat, so an index past the BG2 word count addresses the BG1 span
        // (e.g. a lifted/opened 2x2 object beyond the lower-level boundary). Spill into BG1
        // instead of dropping the OOB write. (set_tile_at_abs only calls this with index <
        // the word count, so this never recurses.)
        if index < DUNGEON_ROOM_TILEMAP_WORDS {
            if let Some(tile) = self.bg2_tiles.get_mut(index) {
                *tile = value;
            }
        } else if let Some(tile) = self.bg1_tiles.get_mut(index - DUNGEON_ROOM_TILEMAP_WORDS) {
            *tile = value;
        }
    }

    pub(super) fn set_bg2_tile_by_byte_pos(&mut self, pos: u16, value: u16) {
        self.set_bg2_tile((pos >> 1) as usize, value);
    }

    pub(super) fn set_room_tilemap_word(&mut self, base: usize, dsto: u16, value: u16) {
        self.set_tile_at_abs(base + dsto as usize * 2, value);
    }

    pub(super) fn set_room_tilemap_word_by_byte_offset(
        &mut self,
        base: usize,
        byte_offset: usize,
        value: u16,
    ) {
        self.set_tile_at_abs(base + byte_offset, value);
    }

    pub(super) fn copy_line_pointer_bytes(&mut self, offsets: &[u8]) {
        let len = offsets.len().min(self.line_pointer_bytes.len());
        self.line_pointer_bytes[..len].copy_from_slice(&offsets[..len]);
    }

    pub(super) fn copy_bg2_draw_line_offsets(&mut self) {
        self.copy_line_pointer_bytes(&DUNGEON_DRAW_OBJECT_OFFSETS_BG2);
    }

    pub(super) fn copy_bg1_draw_line_offsets(&mut self) {
        self.copy_line_pointer_bytes(&DUNGEON_DRAW_OBJECT_OFFSETS_BG1);
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct DungeonEnvironmentState {
    pub(super) water_puzzle_state_changed: u8,
    pub(super) trapdoors_down: u16,
    pub(super) somaria_block_switch_counter: u8,
    pub(super) somaria_block_bg_check_flag: u8,
    pub(super) orange_blue_barrier_state: u8,
    pub(super) moving_floor_check_flags: u16,
    pub(super) movable_block_was_pushed: u8,
    pub(super) block_trap_related_tile: u16,
}

impl DungeonEnvironmentState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        Self {
            water_puzzle_state_changed: ram
                .get(DUNG_FLAG_STATECHANGE_WATERPUZZLE)
                .copied()
                .unwrap_or(0),
            trapdoors_down: read_le_u16(ram, DUNG_FLAG_TRAPDOORS_DOWN),
            somaria_block_switch_counter: ram
                .get(DUNG_FLAG_SOMARIA_BLOCK_SWITCH)
                .copied()
                .unwrap_or(0),
            somaria_block_bg_check_flag: ram.get(SOMARIA_BLOCK_BG_CHECK_FLAG).copied().unwrap_or(0),
            orange_blue_barrier_state: ram.get(ORANGE_BLUE_BARRIER_STATE).copied().unwrap_or(0),
            moving_floor_check_flags: read_le_u16(ram, MOVING_FLOOR_BG_CHECK_FLAGS),
            movable_block_was_pushed: ram
                .get(DUNG_FLAG_MOVABLE_BLOCK_WAS_PUSHED)
                .copied()
                .unwrap_or(0),
            block_trap_related_tile: read_le_u16(ram, BLOCK_TRAP_CHECK_FLAG),
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_byte(
            DUNG_FLAG_STATECHANGE_WATERPUZZLE,
            self.water_puzzle_state_changed,
        );
        ram.write_word(DUNG_FLAG_TRAPDOORS_DOWN, self.trapdoors_down);
        ram.write_byte(
            DUNG_FLAG_SOMARIA_BLOCK_SWITCH,
            self.somaria_block_switch_counter,
        );
        ram.write_byte(
            SOMARIA_BLOCK_BG_CHECK_FLAG,
            self.somaria_block_bg_check_flag,
        );
        ram.write_byte(ORANGE_BLUE_BARRIER_STATE, self.orange_blue_barrier_state);
        ram.write_word(MOVING_FLOOR_BG_CHECK_FLAGS, self.moving_floor_check_flags);
        ram.write_byte(
            DUNG_FLAG_MOVABLE_BLOCK_WAS_PUSHED,
            self.movable_block_was_pushed,
        );
        ram.write_word(BLOCK_TRAP_CHECK_FLAG, self.block_trap_related_tile);
    }

    pub(crate) fn water_puzzle_state_changed(&self) -> u8 {
        self.water_puzzle_state_changed
    }

    pub(crate) fn trapdoors_down(&self) -> u16 {
        self.trapdoors_down
    }

    pub(crate) fn trapdoors_down_low(&self) -> u8 {
        self.trapdoors_down as u8
    }

    pub(crate) fn somaria_block_switch_counter(&self) -> u8 {
        self.somaria_block_switch_counter
    }

    pub(crate) fn somaria_block_bg_check_flag(&self) -> u8 {
        self.somaria_block_bg_check_flag
    }

    pub(crate) fn orange_blue_barrier_state(&self) -> u8 {
        self.orange_blue_barrier_state
    }

    pub(crate) fn moving_floor_check_flags(&self) -> u16 {
        self.moving_floor_check_flags
    }

    pub(crate) fn movable_block_was_pushed(&self) -> u8 {
        self.movable_block_was_pushed
    }

    pub(crate) fn movable_block_was_not_pushed_flag(&self) -> u8 {
        self.movable_block_was_pushed ^ 1
    }

    pub(crate) fn block_trap_related_tile(&self) -> u16 {
        self.block_trap_related_tile
    }

    pub(super) fn clear_water_puzzle_state_changed(&mut self) {
        self.water_puzzle_state_changed = 0;
    }

    pub(super) fn set_water_puzzle_state_changed(&mut self, value: u8) {
        self.water_puzzle_state_changed = value;
    }

    pub(super) fn increment_water_puzzle_state_changed(&mut self) -> u8 {
        self.water_puzzle_state_changed = self.water_puzzle_state_changed.wrapping_add(1);
        self.water_puzzle_state_changed
    }

    pub(super) fn set_trapdoors_down(&mut self, value: u16) {
        self.trapdoors_down = value;
    }

    pub(super) fn clear_trapdoors_down(&mut self) {
        self.trapdoors_down = 0;
    }

    pub(super) fn set_trapdoors_down_low(&mut self, value: u8) {
        self.trapdoors_down = (self.trapdoors_down & 0xff00) | u16::from(value);
    }

    pub(super) fn increment_trapdoors_down_low(&mut self) -> u8 {
        let value = self.trapdoors_down_low().wrapping_add(1);
        self.set_trapdoors_down_low(value);
        value
    }

    pub(crate) fn clear_somaria_block_switch_counter(&mut self) {
        self.somaria_block_switch_counter = 0;
    }

    pub(super) fn increment_somaria_block_switch_counter(&mut self) {
        self.somaria_block_switch_counter = self.somaria_block_switch_counter.wrapping_add(1);
    }

    pub(super) fn increment_somaria_block_bg_check_flag(&mut self) {
        self.somaria_block_bg_check_flag = self.somaria_block_bg_check_flag.wrapping_add(1);
    }

    pub(super) fn clear_somaria_block_bg_check_flag(&mut self) {
        self.somaria_block_bg_check_flag = 0;
    }

    pub(super) fn clear_orange_blue_barrier_state(&mut self) {
        self.orange_blue_barrier_state = 0;
    }

    pub(super) fn toggle_orange_blue_barrier_state(&mut self) {
        self.orange_blue_barrier_state ^= 1;
    }

    pub(super) fn clear_moving_floor_check_flags(&mut self) {
        self.moving_floor_check_flags = 0;
    }

    pub(super) fn or_moving_floor_check_flags(&mut self, bits: u16) -> u16 {
        self.moving_floor_check_flags |= bits;
        self.moving_floor_check_flags
    }

    pub(super) fn clear_movable_block_was_pushed(&mut self) {
        self.movable_block_was_pushed = 0;
    }

    pub(super) fn toggle_movable_block_was_pushed(&mut self) {
        self.movable_block_was_pushed ^= 1;
    }

    pub(super) fn set_block_trap_related_tile(&mut self, value: u16) {
        self.block_trap_related_tile = value;
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct DungeonRoomLoadState {
    pub(super) header_collision: u8,
    pub(super) header_collision_2: u8,
    pub(super) header_collision_2_mirror: u16,
    pub(super) bg2_properties: u8,
    pub(super) bg2_properties_backup: u8,
    // NOTE: dung_layout_and_starting_quadrant (0x40e) is NOT owned here — it is a
    // uint16 owned solely by DungeonRoomParserState.room_layout_and_starting_quadrant.
    pub(super) layout_quadrant_key: u8,
    pub(super) quadrants_visited: u16,
    pub(super) quadrant_upload_index: u8,
    pub(super) draw_width_indicator: u16,
    pub(super) draw_height_indicator: u16,
    pub(super) overlay_to_load: u8,
    pub(super) selected_key_door_x2: u16,
    pub(super) load_ptr_offset: u16,
    pub(super) loading_bg_offset_h: u16,
    pub(super) loading_bg_offset_v: u16,
}

impl DungeonRoomLoadState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        Self {
            header_collision: ram.get(DUNG_HDR_COLLISION).copied().unwrap_or(0),
            header_collision_2: ram.get(DUNG_HDR_COLLISION_2).copied().unwrap_or(0),
            header_collision_2_mirror: read_le_u16(ram, DUNGEON_HEADER_COLLISION_2_MIRROR),
            bg2_properties: ram.get(DUNG_HDR_BG2_PROPERTIES).copied().unwrap_or(0),
            bg2_properties_backup: ram
                .get(DUNG_HDR_BG2_PROPERTIES_BACKUP)
                .copied()
                .unwrap_or(0),
            layout_quadrant_key: ram
                .get(COMPOSITE_OF_LAYOUT_AND_QUADRANT)
                .copied()
                .unwrap_or(0),
            quadrants_visited: read_le_u16(ram, DUNG_QUADRANTS_VISITED),
            quadrant_upload_index: ram.get(DUNG_CUR_QUADRANT_UPLOAD).copied().unwrap_or(0),
            draw_width_indicator: read_le_u16(ram, DUNG_DRAW_WIDTH_INDICATOR),
            draw_height_indicator: read_le_u16(ram, DUNG_DRAW_HEIGHT_INDICATOR),
            overlay_to_load: ram.get(DUNG_OVERLAY_TO_LOAD).copied().unwrap_or(0),
            selected_key_door_x2: read_le_u16(ram, DUNG_WHICH_KEY_X2_DUNGEON),
            load_ptr_offset: read_le_u16(ram, DUNG_LOAD_PTR_OFFS),
            loading_bg_offset_h: read_le_u16(ram, DUNG_LOADE_BGOFFS_H_COPY),
            loading_bg_offset_v: read_le_u16(ram, DUNG_LOADE_BGOFFS_V_COPY),
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_byte(DUNG_HDR_COLLISION, self.header_collision);
        ram.write_byte(DUNG_HDR_COLLISION_2, self.header_collision_2);
        ram.write_word(
            DUNGEON_HEADER_COLLISION_2_MIRROR,
            self.header_collision_2_mirror,
        );
        ram.write_byte(DUNG_HDR_BG2_PROPERTIES, self.bg2_properties);
        ram.write_byte(DUNG_HDR_BG2_PROPERTIES_BACKUP, self.bg2_properties_backup);
        ram.write_byte(COMPOSITE_OF_LAYOUT_AND_QUADRANT, self.layout_quadrant_key);
        ram.write_word(DUNG_QUADRANTS_VISITED, self.quadrants_visited);
        ram.write_byte(DUNG_CUR_QUADRANT_UPLOAD, self.quadrant_upload_index);
        ram.write_word(DUNG_DRAW_WIDTH_INDICATOR, self.draw_width_indicator);
        ram.write_word(DUNG_DRAW_HEIGHT_INDICATOR, self.draw_height_indicator);
        ram.write_byte(DUNG_OVERLAY_TO_LOAD, self.overlay_to_load);
        ram.write_word(DUNG_WHICH_KEY_X2_DUNGEON, self.selected_key_door_x2);
        ram.write_word(DUNG_LOAD_PTR_OFFS, self.load_ptr_offset);
        ram.write_word(DUNG_LOADE_BGOFFS_H_COPY, self.loading_bg_offset_h);
        ram.write_word(DUNG_LOADE_BGOFFS_V_COPY, self.loading_bg_offset_v);
    }

    pub(crate) fn header_collision(&self) -> u8 {
        self.header_collision
    }

    pub(crate) fn header_collision_2(&self) -> u8 {
        self.header_collision_2
    }

    pub(crate) fn header_collision_2_mirror(&self) -> u8 {
        self.header_collision_2_mirror as u8
    }

    pub(crate) fn bg2_properties(&self) -> u8 {
        self.bg2_properties
    }

    pub(crate) fn layout_quadrant_key(&self) -> u8 {
        self.layout_quadrant_key
    }

    pub(crate) fn quadrants_visited(&self) -> u16 {
        self.quadrants_visited
    }

    pub(crate) fn quadrant_upload_index(&self) -> u8 {
        self.quadrant_upload_index
    }

    pub(crate) fn draw_width_indicator(&self) -> u8 {
        self.draw_width_indicator as u8
    }

    pub(crate) fn draw_width_indicator_word(&self) -> u16 {
        self.draw_width_indicator
    }

    pub(crate) fn draw_height_indicator(&self) -> u8 {
        self.draw_height_indicator as u8
    }

    pub(crate) fn draw_height_indicator_word(&self) -> u16 {
        self.draw_height_indicator
    }

    pub(crate) fn overlay_to_load(&self) -> u8 {
        self.overlay_to_load
    }

    pub(crate) fn load_ptr_offset(&self) -> u16 {
        self.load_ptr_offset
    }

    pub(crate) fn loading_bg_offset_h(&self) -> u16 {
        self.loading_bg_offset_h
    }

    pub(crate) fn loading_bg_offset_v(&self) -> u16 {
        self.loading_bg_offset_v
    }

    pub(crate) fn set_header_collision(&mut self, value: u8) {
        self.header_collision = value;
    }

    pub(crate) fn set_header_collision_2(&mut self, value: u8) {
        self.header_collision_2 = value;
    }

    pub(crate) fn clear_header_collision_2(&mut self) {
        self.header_collision_2 = 0;
    }

    pub(crate) fn set_header_collision_2_mirror(&mut self, value: u8) {
        self.header_collision_2_mirror =
            (self.header_collision_2_mirror & 0xff00) | u16::from(value);
    }

    pub(crate) fn set_header_collision_2_mirror_high(&mut self, value: u8) {
        self.header_collision_2_mirror =
            (self.header_collision_2_mirror & 0x00ff) | (u16::from(value) << 8);
    }

    pub(crate) fn increment_header_collision_2_mirror(&mut self) -> u8 {
        let value = self.header_collision_2_mirror().wrapping_add(1);
        self.set_header_collision_2_mirror(value);
        value
    }

    pub(crate) fn copy_header_collision_2_to_mirror(&mut self) {
        self.set_header_collision_2_mirror(self.header_collision_2);
    }

    pub(crate) fn set_bg2_properties(&mut self, value: u8) {
        self.bg2_properties = value;
    }

    pub(crate) fn clear_bg2_properties(&mut self) {
        self.bg2_properties = 0;
    }

    pub(crate) fn set_bg2_properties_backup(&mut self, value: u8) {
        self.bg2_properties_backup = value;
    }

    pub(crate) fn set_layout_quadrant_key(&mut self, value: u8) {
        self.layout_quadrant_key = value;
    }

    pub(crate) fn update_layout_quadrant_key(&mut self, layout: u8, quadrant_y: u8, quadrant_x: u8) -> u8 {
        let key = layout | quadrant_y | quadrant_x;
        self.set_layout_quadrant_key(key);
        key
    }

    pub(crate) fn set_quadrants_visited(&mut self, value: u16) {
        self.quadrants_visited = value;
    }

    pub(crate) fn or_quadrants_visited(&mut self, value: u16) -> u16 {
        self.quadrants_visited |= value;
        self.quadrants_visited
    }

    pub(crate) fn clear_quadrant_upload_index(&mut self) {
        self.quadrant_upload_index = 0;
    }

    pub(crate) fn advance_quadrant_upload_index_by(&mut self, value: u8) -> u8 {
        self.quadrant_upload_index = self.quadrant_upload_index.wrapping_add(value);
        self.quadrant_upload_index
    }

    pub(crate) fn set_draw_width_indicator(&mut self, value: u8) {
        self.draw_width_indicator = (self.draw_width_indicator & 0xff00) | u16::from(value);
    }

    pub(crate) fn set_draw_width_indicator_word(&mut self, value: u16) {
        self.draw_width_indicator = value;
    }

    pub(crate) fn set_draw_height_indicator(&mut self, value: u8) {
        self.draw_height_indicator = (self.draw_height_indicator & 0xff00) | u16::from(value);
    }

    pub(crate) fn set_draw_height_indicator_word(&mut self, value: u16) {
        self.draw_height_indicator = value;
    }

    pub(crate) fn set_draw_dimensions_words(&mut self, width: u16, height: u16) {
        self.draw_width_indicator = width;
        self.draw_height_indicator = height;
    }

    pub(crate) fn set_overlay_to_load(&mut self, value: u8) {
        self.overlay_to_load = value;
    }

    pub(crate) fn set_overlay_to_load_if_empty(&mut self, value: u8) {
        if self.overlay_to_load == 0 {
            self.overlay_to_load = value;
        }
    }

    pub(crate) fn clear_overlay_to_load(&mut self) {
        self.overlay_to_load = 0;
    }

    pub(crate) fn set_selected_key_door(&mut self, door: usize) {
        self.selected_key_door_x2 = (door * 2) as u16;
    }

    pub(crate) fn set_load_ptr_offset(&mut self, value: u16) {
        self.load_ptr_offset = value;
    }

    pub(crate) fn set_loading_bg_offsets(&mut self, horizontal: u16, vertical: u16) {
        self.loading_bg_offset_h = horizontal;
        self.loading_bg_offset_v = vertical;
    }
}

/// One dungeon object's replacement record. The room draw registers the
/// object's kind (a liftable kind, a segment of a big rock or bombable
/// floor, a hammer peg); a push block instead counts through named phases.
/// The word layout is the original's, so a record survives WRAM and
/// checkpoints unchanged; the queries keep the original's masks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ObjectRecord(u16);

impl ObjectRecord {
    pub(crate) const IDLE_PUSH_BLOCK: Self = Self(0);
    pub(crate) const PUSHED: Self = Self(1);
    pub(crate) const SLIDING: Self = Self(2);
    pub(crate) const ARRIVED: Self = Self(3);
    pub(crate) const FALLING: Self = Self(4);
    pub(crate) const RESTING_ON_PLATE: Self = Self(5);
    /// A block that dropped through a hole; the handler's next advance wraps
    /// it back to idle, as the original's increment did.
    pub(crate) const VANISHED: Self = Self(0xffff);
    pub(crate) const HAMMER_PEG: Self = Self(0x4040);
    pub(crate) const POT: Self = Self::liftable(1);

    pub(crate) const fn liftable(kind: usize) -> Self {
        Self(0x1010 + (kind as u16 & 0x0f) * 0x0101)
    }

    pub(crate) const fn big_rock_segment(segment: usize) -> Self {
        Self(0x2020 + (segment as u16 & 0x0f) * 0x0101)
    }

    pub(crate) const fn bombable_floor_segment(segment: usize) -> Self {
        Self(0x3030 + (segment as u16 & 0x0f) * 0x0101)
    }

    pub(crate) const fn from_word(word: u16) -> Self {
        Self(word)
    }

    pub(crate) const fn word(self) -> u16 {
        self.0
    }

    pub(crate) fn liftable_kind(self) -> Option<usize> {
        (self.0 & 0xf0f0 == 0x1010).then_some(self.kind_index())
    }

    pub(crate) fn big_rock_segment_index(self) -> Option<usize> {
        (self.0 & 0xf0f0 == 0x2020).then_some(self.kind_index())
    }

    pub(crate) fn is_hammer_peg(self) -> bool {
        self.0 & 0xf0f0 == 0x4040
    }

    /// The kind or segment nibble, read without a family check where the
    /// original did not check one.
    pub(crate) const fn kind_index(self) -> usize {
        (self.0 & 0x0f) as usize
    }

    /// Room attribute loading skips bombable floor segments; the original
    /// tests only the low byte here.
    pub(crate) fn skips_room_attribute(self) -> bool {
        self.0 & 0x00f0 == 0x0030
    }

    pub(crate) fn is_idle(self) -> bool {
        self.0 == 0
    }

    pub(crate) fn advanced(self) -> Self {
        Self(self.0.wrapping_add(1))
    }

    /// The falling animation's end clears only the low byte.
    pub(crate) fn settled(self) -> Self {
        Self(self.0 & 0xff00)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct DungeonObjectTrackingState {
    pub(super) misc_object_index: u16,
    pub(super) replacement_tile_states: [u16; DUNGEON_OBJECT_SLOT_COUNT],
    pub(super) object_data_positions: [u16; DUNGEON_OBJECT_SLOT_COUNT],
    pub(super) object_tilemap_positions: [u16; DUNGEON_OBJECT_SLOT_COUNT],
    pub(super) changeable_object_indices: [u8; CHANGEABLE_DUNGEON_OBJECT_SLOT_COUNT],
    pub(super) big_rock_starting_address: u16,
}

impl DungeonObjectTrackingState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        let mut replacement_tile_states = [0; DUNGEON_OBJECT_SLOT_COUNT];
        for (index, state) in replacement_tile_states.iter_mut().enumerate() {
            *state = read_le_u16(ram, DUNGEON_REPLACEMENT_TILE_STATE + index * 2);
        }

        let mut object_data_positions = [0; DUNGEON_OBJECT_SLOT_COUNT];
        for (index, position) in object_data_positions.iter_mut().enumerate() {
            *position = read_le_u16(ram, DUNG_OBJECT_POS_IN_OBJDATA + index * 2);
        }

        let mut object_tilemap_positions = [0; DUNGEON_OBJECT_SLOT_COUNT];
        for (index, position) in object_tilemap_positions.iter_mut().enumerate() {
            *position = read_le_u16(ram, DUNG_OBJECT_TILEMAP_POS + index * 2);
        }

        let mut changeable_object_indices = [0; CHANGEABLE_DUNGEON_OBJECT_SLOT_COUNT];
        for (index, object_index) in changeable_object_indices.iter_mut().enumerate() {
            *object_index = ram
                .get(CHANGEABLE_DUNGEON_OBJECT_INDEX + index)
                .copied()
                .unwrap_or(0);
        }

        Self {
            misc_object_index: read_le_u16(ram, DUNG_MISC_OBJS_INDEX),
            replacement_tile_states,
            object_data_positions,
            object_tilemap_positions,
            changeable_object_indices,
            big_rock_starting_address: read_le_u16(ram, BIG_ROCK_STARTING_ADDRESS),
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_word(DUNG_MISC_OBJS_INDEX, self.misc_object_index);
        for (index, state) in self.replacement_tile_states.iter().enumerate() {
            ram.write_word(DUNGEON_REPLACEMENT_TILE_STATE + index * 2, *state);
        }
        for (index, position) in self.object_data_positions.iter().enumerate() {
            ram.write_word(DUNG_OBJECT_POS_IN_OBJDATA + index * 2, *position);
        }
        for (index, position) in self.object_tilemap_positions.iter().enumerate() {
            ram.write_word(DUNG_OBJECT_TILEMAP_POS + index * 2, *position);
        }
        for (index, object_index) in self.changeable_object_indices.iter().enumerate() {
            ram.write_byte(CHANGEABLE_DUNGEON_OBJECT_INDEX + index, *object_index);
        }
        ram.write_word(BIG_ROCK_STARTING_ADDRESS, self.big_rock_starting_address);
    }

    pub(crate) fn misc_object_index(&self) -> u16 {
        self.misc_object_index
    }

    pub(crate) fn object_record(&self, index: usize) -> ObjectRecord {
        ObjectRecord::from_word(
            self.replacement_tile_states
                .get(index)
                .copied()
                .unwrap_or(0),
        )
    }

    pub(crate) fn object_pos_in_objdata(&self, index: usize) -> u16 {
        self.object_data_positions.get(index).copied().unwrap_or(0)
    }

    pub(crate) fn object_tilemap_pos(&self, index: usize) -> u16 {
        self.object_tilemap_positions
            .get(index)
            .copied()
            .unwrap_or(0)
    }

    pub(crate) fn changeable_object_index(&self, index: usize) -> u8 {
        self.changeable_object_indices
            .get(index)
            .copied()
            .unwrap_or(0)
    }

    pub(crate) fn big_rock_starting_address(&self) -> u16 {
        self.big_rock_starting_address
    }

    pub(crate) fn set_misc_object_index(&mut self, value: u16) {
        self.misc_object_index = value;
    }

    pub(crate) fn clear_misc_object_index(&mut self) {
        self.misc_object_index &= 0xff00;
    }

    pub(crate) fn clear_replacement_tile_states(&mut self) {
        self.replacement_tile_states.fill(0);
    }

    pub(crate) fn clear_object_data_positions(&mut self) {
        self.object_data_positions.fill(0);
    }

    pub(crate) fn set_object_record(&mut self, index: usize, record: ObjectRecord) {
        if let Some(state) = self.replacement_tile_states.get_mut(index) {
            *state = record.word();
        }
    }

    pub(crate) fn advance_object_record(&mut self, index: usize) {
        let record = self.object_record(index).advanced();
        self.set_object_record(index, record);
    }

    pub(crate) fn settle_object_record(&mut self, index: usize) {
        let record = self.object_record(index).settled();
        self.set_object_record(index, record);
    }

    pub(crate) fn set_object_data_pos(&mut self, index: usize, value: u16) {
        if let Some(position) = self.object_data_positions.get_mut(index) {
            *position = value;
        }
    }

    pub(crate) fn set_object_tilemap_pos(&mut self, index: usize, value: u16) {
        if let Some(position) = self.object_tilemap_positions.get_mut(index) {
            *position = value;
        }
    }

    pub(crate) fn set_changeable_object_index(&mut self, index: usize, value: u8) {
        if let Some(object_index) = self.changeable_object_indices.get_mut(index) {
            *object_index = value;
        }
    }

    pub(crate) fn clear_changeable_object_index(&mut self, index: usize) {
        self.set_changeable_object_index(index, 0);
    }

    pub(crate) fn set_big_rock_starting_address(&mut self, value: u16) {
        self.big_rock_starting_address = value;
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct DungeonDoorState {
    pub(super) opened_doors: u16,
    pub(super) opened_doors_including_adjacent: u16,
    pub(super) current_door_index: u16,
    pub(super) current_door_pos: u16,
    pub(super) animation_step: u16,
    pub(super) open_counter: u16,
    pub(super) door_tilemap_addresses: [u16; DUNGEON_DOOR_SLOT_COUNT],
    pub(super) door_types: [u16; DUNGEON_DOOR_SLOT_COUNT],
    pub(super) door_directions: [u16; DUNGEON_DOOR_SLOT_COUNT],
    pub(super) switch_triggered: u8,
    pub(super) barrier_or_switch_flag: u16,
}

impl DungeonDoorState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        let mut door_tilemap_addresses = [0; DUNGEON_DOOR_SLOT_COUNT];
        for (door, address) in door_tilemap_addresses.iter_mut().enumerate() {
            *address = read_le_u16(ram, DUNG_DOOR_TILEMAP_ADDRESS + door * 2);
        }

        let mut door_types = [0; DUNGEON_DOOR_SLOT_COUNT];
        for (door, door_type) in door_types.iter_mut().enumerate() {
            *door_type = read_le_u16(ram, DOOR_TYPE_AND_SLOT + door * 2);
        }

        let mut door_directions = [0; DUNGEON_DOOR_SLOT_COUNT];
        for (door, direction) in door_directions.iter_mut().enumerate() {
            *direction = read_le_u16(ram, DUNGEON_DOOR_DIRECTION + door * 2);
        }

        Self {
            opened_doors: read_le_u16(ram, DUNG_DOOR_OPENED),
            opened_doors_including_adjacent: read_le_u16(ram, DUNG_DOOR_OPENED_INCL_ADJACENT),
            current_door_index: read_le_u16(ram, DUNG_CUR_DOOR_IDX),
            current_door_pos: read_le_u16(ram, DUNG_CUR_DOOR_POS_DUNGEON),
            animation_step: read_le_u16(ram, DOOR_ANIMATION_STEP_INDICATOR_DUNGEON),
            open_counter: read_le_u16(ram, DOOR_OPEN_CLOSED_COUNTER),
            door_tilemap_addresses,
            door_types,
            door_directions,
            switch_triggered: ram.get(DUNG_DOOR_SWITCH_TRIGGERED).copied().unwrap_or(0),
            barrier_or_switch_flag: read_le_u16(ram, DUNG_DOOR_BARRIER_OR_SWITCH_FLAG),
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_word(DUNG_DOOR_OPENED, self.opened_doors);
        ram.write_word(
            DUNG_DOOR_OPENED_INCL_ADJACENT,
            self.opened_doors_including_adjacent,
        );
        ram.write_word(DUNG_CUR_DOOR_IDX, self.current_door_index);
        ram.write_word(DUNG_CUR_DOOR_POS_DUNGEON, self.current_door_pos);
        ram.write_word(DOOR_ANIMATION_STEP_INDICATOR_DUNGEON, self.animation_step);
        ram.write_word(DOOR_OPEN_CLOSED_COUNTER, self.open_counter);
        for (door, address) in self.door_tilemap_addresses.iter().enumerate() {
            ram.write_word(DUNG_DOOR_TILEMAP_ADDRESS + door * 2, *address);
        }
        for (door, door_type) in self.door_types.iter().enumerate() {
            ram.write_word(DOOR_TYPE_AND_SLOT + door * 2, *door_type);
        }
        for (door, direction) in self.door_directions.iter().enumerate() {
            ram.write_word(DUNGEON_DOOR_DIRECTION + door * 2, *direction);
        }
        ram.write_byte(DUNG_DOOR_SWITCH_TRIGGERED, self.switch_triggered);
        ram.write_word(
            DUNG_DOOR_BARRIER_OR_SWITCH_FLAG,
            self.barrier_or_switch_flag,
        );
    }

    pub(crate) fn opened_doors(&self) -> u16 {
        self.opened_doors
    }

    pub(crate) fn opened_doors_including_adjacent(&self) -> u16 {
        self.opened_doors_including_adjacent
    }

    pub(crate) fn door_tilemap_address(&self, door: usize) -> u16 {
        self.door_tilemap_addresses.get(door).copied().unwrap_or(0)
    }

    pub(crate) fn door_type_and_slot(&self, door: usize) -> u8 {
        self.door_type_word(door) as u8
    }

    pub(crate) fn door_type_word(&self, door: usize) -> u16 {
        self.door_types.get(door).copied().unwrap_or(0)
    }

    pub(crate) fn door_direction(&self, door: usize) -> u8 {
        self.door_direction_word(door) as u8
    }

    pub(crate) fn door_direction_word(&self, door: usize) -> u16 {
        self.door_directions.get(door).copied().unwrap_or(0)
    }

    pub(crate) fn current_door_index(&self) -> u16 {
        self.current_door_index
    }

    pub(crate) fn current_door_pos(&self) -> u16 {
        self.current_door_pos
    }

    pub(crate) fn door_animation_step(&self) -> u16 {
        self.animation_step
    }

    pub(crate) fn door_animation_step_low(&self) -> u8 {
        self.animation_step as u8
    }

    pub(crate) fn door_open_counter(&self) -> u16 {
        self.open_counter
    }

    pub(crate) fn door_open_counter_low(&self) -> u8 {
        self.open_counter as u8
    }

    pub(crate) fn door_switch_triggered(&self) -> bool {
        self.switch_triggered != 0
    }

    pub(crate) fn set_opened_doors(&mut self, value: u16) {
        self.opened_doors = value;
    }

    pub(crate) fn or_opened_doors(&mut self, mask: u16) -> u16 {
        self.opened_doors |= mask;
        self.opened_doors
    }

    pub(crate) fn mark_door_opened(&mut self, door: usize) -> u16 {
        self.or_opened_doors(0x8000u16 >> (door & 15))
    }

    pub(crate) fn set_opened_doors_including_adjacent(&mut self, value: u16) {
        self.opened_doors_including_adjacent = value;
    }

    pub(crate) fn clear_door_tilemap_addresses(&mut self) {
        self.door_tilemap_addresses.fill(0);
    }

    pub(crate) fn set_door_tilemap_address(&mut self, door: usize, value: u16) {
        if let Some(address) = self.door_tilemap_addresses.get_mut(door) {
            *address = value;
        }
    }

    pub(crate) fn load_room_door_tilemap_addresses_from_info(&mut self, door_info: &[u8]) {
        for door in 0..DUNGEON_DOOR_SLOT_COUNT {
            let address = door_info_word(door_info, door * 2);
            if address == 0xffff {
                self.set_door_tilemap_address(door, 0);
                return;
            }
            self.set_door_tilemap_address(door, address);
        }
    }

    pub(crate) fn clear_door_tables(&mut self) {
        self.door_types.fill(0);
        self.door_directions.fill(0);
    }

    pub(crate) fn set_door_type_word(&mut self, door: usize, value: u16) {
        if let Some(door_type) = self.door_types.get_mut(door) {
            *door_type = value;
        }
    }

    pub(crate) fn set_door_direction_word(&mut self, door: usize, value: u16) {
        if let Some(direction) = self.door_directions.get_mut(door) {
            *direction = value;
        }
    }

    pub(crate) fn set_current_door_index(&mut self, value: u16) {
        self.current_door_index = value;
    }

    pub(crate) fn set_current_door_index_for_slot(&mut self, door: usize) {
        self.current_door_index = (door * 2) as u16;
    }

    pub(crate) fn set_current_door_pos(&mut self, value: u16) {
        self.current_door_pos = value;
    }

    pub(crate) fn clear_current_door_pos(&mut self) {
        self.current_door_pos = 0;
    }

    pub(crate) fn clear_current_door_pos_low_byte(&mut self) {
        self.current_door_pos &= 0xff00;
    }

    pub(crate) fn clear_door_animation_step(&mut self) {
        self.animation_step = 0;
    }

    pub(crate) fn set_door_animation_step(&mut self, value: u16) {
        self.animation_step = value;
    }

    pub(crate) fn set_door_animation_step_low(&mut self, value: u8) {
        self.animation_step = (self.animation_step & 0xff00) | u16::from(value);
    }

    pub(crate) fn set_door_open_counter(&mut self, value: u16) {
        self.open_counter = value;
    }

    pub(crate) fn set_door_open_counter_low(&mut self, value: u8) {
        self.open_counter = (self.open_counter & 0xff00) | u16::from(value);
    }

    pub(crate) fn clear_door_open_counter_low(&mut self) {
        self.open_counter &= 0xff00;
    }

    pub(crate) fn increment_door_open_counter_low(&mut self) -> u8 {
        let value = self.door_open_counter_low().wrapping_add(1);
        self.set_door_open_counter_low(value);
        value
    }

    pub(crate) fn mark_door_switch_triggered(&mut self) {
        self.switch_triggered = 1;
    }

    pub(crate) fn clear_door_switch_triggered(&mut self) {
        self.switch_triggered = 0;
    }

    pub(crate) fn clear_door_barrier_or_switch_flag(&mut self) {
        self.barrier_or_switch_flag = 0;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct DungeonRoomTrackingState {
    pub(super) room_index2: u16,
    pub(super) previous_room_index: u16,
    pub(super) history: [u16; DUNGEON_ROOM_HISTORY_COUNT],
}

impl Default for DungeonRoomTrackingState {
    fn default() -> Self {
        Self {
            room_index2: 0,
            previous_room_index: 0,
            history: [0xffff; DUNGEON_ROOM_HISTORY_COUNT],
        }
    }
}

impl DungeonRoomTrackingState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        let mut history = [0xffff; DUNGEON_ROOM_HISTORY_COUNT];
        for (index, entry) in history.iter_mut().enumerate() {
            *entry = read_le_u16(ram, DUNGEON_ROOM_HISTORY + index * 2);
        }

        Self {
            room_index2: read_le_u16(ram, DUNGEON_ROOM_INDEX2),
            previous_room_index: read_le_u16(ram, DUNGEON_ROOM_INDEX_PREV),
            history,
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_word(DUNGEON_ROOM_INDEX2, self.room_index2);
        ram.write_word(DUNGEON_ROOM_INDEX_PREV, self.previous_room_index);
        for (index, entry) in self.history.iter().enumerate() {
            ram.write_word(DUNGEON_ROOM_HISTORY + index * 2, *entry);
        }
    }

    pub(crate) fn room_index2(&self) -> u8 {
        self.room_index2 as u8
    }

    pub(crate) fn room_index2_word(&self) -> u16 {
        self.room_index2
    }

    pub(crate) fn previous_room_index(&self) -> usize {
        usize::from(self.previous_room_index)
    }

    pub(crate) fn previous_room_index_word(&self) -> u16 {
        self.previous_room_index
    }

    pub(crate) fn room_history_entry(&self, index: usize) -> u16 {
        self.history.get(index).copied().unwrap_or(0xffff)
    }

    pub(crate) fn set_room_index2(&mut self, value: u8) {
        self.room_index2 = (self.room_index2 & 0xff00) | u16::from(value);
    }

    pub(crate) fn set_room_index2_word(&mut self, value: u16) {
        self.room_index2 = value;
    }

    pub(crate) fn set_room_index_prev(&mut self, value: u8) {
        self.previous_room_index = (self.previous_room_index & 0xff00) | u16::from(value);
    }

    pub(crate) fn set_previous_room_index_word(&mut self, value: u16) {
        self.previous_room_index = value;
    }

    pub(crate) fn set_room_history_entry(&mut self, index: usize, value: u16) {
        if let Some(entry) = self.history.get_mut(index) {
            *entry = value;
        }
    }

    pub(crate) fn reset_room_history(&mut self) {
        self.history.fill(0xffff);
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct DungeonMovingFloorState {
    pub(super) y_velocity: u16,
    pub(super) x_velocity: u16,
    pub(super) x_offset: u16,
    pub(super) y_offset: u16,
    pub(super) move_flags: u16,
}

impl DungeonMovingFloorState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        Self {
            y_velocity: read_le_u16(ram, DUNGEON_FLOOR_Y_VELOCITY),
            x_velocity: read_le_u16(ram, DUNGEON_FLOOR_X_VELOCITY),
            x_offset: read_le_u16(ram, DUNG_FLOOR_X_OFFS),
            y_offset: read_le_u16(ram, DUNG_FLOOR_Y_OFFS),
            move_flags: read_le_u16(ram, DUNG_FLOOR_MOVE_FLAGS),
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_word(DUNGEON_FLOOR_Y_VELOCITY, self.y_velocity);
        ram.write_word(DUNGEON_FLOOR_X_VELOCITY, self.x_velocity);
        ram.write_word(DUNG_FLOOR_X_OFFS, self.x_offset);
        ram.write_word(DUNG_FLOOR_Y_OFFS, self.y_offset);
        ram.write_word(DUNG_FLOOR_MOVE_FLAGS, self.move_flags);
    }

    pub(crate) fn floor_y_velocity(&self) -> u16 {
        self.y_velocity
    }

    pub(crate) fn floor_y_velocity_low(&self) -> u8 {
        self.y_velocity as u8
    }

    pub(crate) fn floor_x_velocity(&self) -> u16 {
        self.x_velocity
    }

    pub(crate) fn floor_x_velocity_low(&self) -> u8 {
        self.x_velocity as u8
    }

    pub(crate) fn floor_x_offset(&self) -> u16 {
        self.x_offset
    }

    pub(crate) fn floor_y_offset(&self) -> u16 {
        self.y_offset
    }

    /// `turn_on_off_water_ctr` in the original: the water-toggle rooms count
    /// their transition in the low byte of the floor offset word, which no
    /// moving floor uses in those rooms.
    pub(crate) fn water_transition_counter(&self) -> u8 {
        self.y_offset as u8
    }

    pub(crate) fn floor_move_flags(&self) -> u16 {
        self.move_flags
    }

    pub(crate) fn set_floor_y_velocity_high(&mut self, value: u8) {
        self.y_velocity = (self.y_velocity & 0x00ff) | (u16::from(value) << 8);
    }

    pub(crate) fn set_floor_y_velocity(&mut self, value: u16) {
        self.y_velocity = value;
    }

    pub(crate) fn set_floor_x_velocity(&mut self, value: u16) {
        self.x_velocity = value;
    }

    pub(crate) fn set_floor_x_offset(&mut self, value: u16) {
        self.x_offset = value;
    }

    pub(crate) fn set_floor_y_offset(&mut self, value: u16) {
        self.y_offset = value;
    }

    pub(super) fn set_floor_y_offset_low(&mut self, value: u8) {
        self.y_offset = (self.y_offset & 0xff00) | u16::from(value);
    }

    pub(crate) fn set_water_transition_counter(&mut self, value: u8) {
        self.set_floor_y_offset_low(value);
    }

    pub(crate) fn increment_water_transition_counter(&mut self) -> u8 {
        let value = self.water_transition_counter().wrapping_add(1);
        self.set_floor_y_offset_low(value);
        value
    }

    pub(crate) fn decrement_water_transition_counter(&mut self) -> u8 {
        let value = self.water_transition_counter().wrapping_sub(1);
        self.set_floor_y_offset_low(value);
        value
    }

    pub(crate) fn set_floor_offsets(&mut self, x: u16, y: u16) {
        self.x_offset = x;
        self.y_offset = y;
    }

    pub(crate) fn add_floor_x_offset(&mut self, delta: u16) -> u16 {
        self.x_offset = self.x_offset.wrapping_add(delta);
        self.x_offset
    }

    pub(crate) fn sub_floor_x_offset(&mut self, delta: u16) -> u16 {
        self.x_offset = self.x_offset.wrapping_sub(delta);
        self.x_offset
    }

    pub(crate) fn clear_floor_offsets(&mut self) {
        self.set_floor_offsets(0, 0);
    }

    pub(crate) fn clear_floor_move_flags(&mut self) {
        self.move_flags = 0;
    }

    pub(crate) fn set_floor_move_flags(&mut self, value: u16) {
        self.move_flags = value;
    }

    pub(crate) fn increment_floor_move_flags(&mut self) {
        self.move_flags = self.move_flags.wrapping_add(1);
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct DungeonStairMovementState {
    pub(super) current_floor_word: u16,
    pub(super) cached_floor: u8,
    pub(super) staircase_index: u16,
    pub(super) move_counter: u8,
    pub(super) current_plane: u8,
    pub(super) lower_level_status: u8,
    pub(super) tilemap_pos_x2: u16,
    pub(super) in_room_kind: u16,
    pub(super) countdown: u8,
}

impl DungeonStairMovementState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        Self {
            current_floor_word: read_le_u16(ram, DUNG_CUR_FLOOR),
            cached_floor: ram.get(DUNG_CUR_FLOOR_CACHED).copied().unwrap_or(0),
            staircase_index: read_le_u16(ram, WHICH_STAIRCASE_INDEX),
            move_counter: ram.get(STAIRCASE_MOVE_COUNTER).copied().unwrap_or(0),
            current_plane: ram.get(CUR_STAIRCASE_PLANE).copied().unwrap_or(0),
            lower_level_status: ram.get(STAIRCASE_LOWER_LEVEL_STATUS).copied().unwrap_or(0),
            tilemap_pos_x2: read_le_u16(ram, STAIRCASE_TILEMAP_POS_X2),
            in_room_kind: read_le_u16(ram, KIND_OF_IN_ROOM_STAIRCASE),
            countdown: ram
                .get(COUNTDOWN_TIMER_FOR_STAIRCASES)
                .copied()
                .unwrap_or(0),
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_word(DUNG_CUR_FLOOR, self.current_floor_word);
        ram.write_byte(DUNG_CUR_FLOOR_CACHED, self.cached_floor);
        ram.write_word(WHICH_STAIRCASE_INDEX, self.staircase_index);
        ram.write_byte(STAIRCASE_MOVE_COUNTER, self.move_counter);
        ram.write_byte(CUR_STAIRCASE_PLANE, self.current_plane);
        ram.write_byte(STAIRCASE_LOWER_LEVEL_STATUS, self.lower_level_status);
        ram.write_word(STAIRCASE_TILEMAP_POS_X2, self.tilemap_pos_x2);
        ram.write_word(KIND_OF_IN_ROOM_STAIRCASE, self.in_room_kind);
        ram.write_byte(COUNTDOWN_TIMER_FOR_STAIRCASES, self.countdown);
    }

    pub(crate) fn current_floor(&self) -> u8 {
        self.current_floor_word as u8
    }

    pub(crate) fn current_floor_word(&self) -> u16 {
        self.current_floor_word
    }

    pub(crate) fn current_staircase_plane(&self) -> u8 {
        self.current_plane
    }

    pub(crate) fn staircase_lower_level_status(&self) -> u8 {
        self.lower_level_status
    }

    pub(crate) fn staircase_index(&self) -> u8 {
        self.staircase_index as u8
    }

    pub(crate) fn staircase_move_counter(&self) -> u8 {
        self.move_counter
    }

    pub(crate) fn kind_of_in_room_staircase(&self) -> u8 {
        self.in_room_kind as u8
    }

    pub(crate) fn staircase_tilemap_pos_x2(&self) -> u16 {
        self.tilemap_pos_x2
    }

    pub(crate) fn set_current_floor(&mut self, value: u8) {
        self.current_floor_word = (self.current_floor_word & 0xff00) | u16::from(value);
    }

    pub(crate) fn decrement_current_floor(&mut self) -> u8 {
        let next = self.current_floor().wrapping_sub(1);
        self.set_current_floor(next);
        next
    }

    pub(crate) fn increment_current_floor(&mut self) -> u8 {
        let next = self.current_floor().wrapping_add(1);
        self.set_current_floor(next);
        next
    }

    pub(crate) fn cache_current_floor(&mut self) {
        self.cached_floor = self.current_floor();
    }

    pub(crate) fn restore_cached_floor(&mut self) {
        self.set_current_floor(self.cached_floor);
    }

    pub(crate) fn set_staircase_tilemap_pos_x2(&mut self, value: u16) {
        self.tilemap_pos_x2 = value;
    }

    pub(crate) fn set_current_staircase_plane(&mut self, value: u8) {
        self.current_plane = value;
    }

    pub(crate) fn set_staircase_lower_level_status(&mut self, value: u8) {
        self.lower_level_status = value;
    }

    pub(crate) fn set_staircase_countdown(&mut self, value: u8) {
        self.countdown = value;
    }

    pub(crate) fn decrement_staircase_countdown_underflowed(&mut self) -> bool {
        let value = self.countdown.wrapping_sub(1);
        let underflowed = (value as i8).is_negative();
        self.countdown = if underflowed { 0 } else { value };
        underflowed
    }

    pub(crate) fn set_staircase_index(&mut self, value: u8) {
        self.staircase_index = (self.staircase_index & 0xff00) | u16::from(value);
    }

    pub(crate) fn set_staircase_index_high(&mut self, value: u8) {
        self.staircase_index = (self.staircase_index & 0x00ff) | (u16::from(value) << 8);
    }

    pub(crate) fn set_staircase_move_counter(&mut self, value: u8) {
        self.move_counter = value;
    }

    pub(crate) fn decrement_staircase_move_counter(&mut self) -> u8 {
        self.move_counter = self.move_counter.wrapping_sub(1);
        self.move_counter
    }

    pub(crate) fn set_kind_of_in_room_staircase_word(&mut self, value: u16) {
        self.in_room_kind = value;
    }
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct DungeonMovableBlockState {
    pub(super) records: Vec<[u16; 2]>,
}

impl Default for DungeonMovableBlockState {
    fn default() -> Self {
        Self {
            records: vec![[0; 2]; DUNGEON_MOVABLE_BLOCK_RECORD_COUNT],
        }
    }
}

impl DungeonMovableBlockState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        let mut records = vec![[0; 2]; DUNGEON_MOVABLE_BLOCK_RECORD_COUNT];
        for (index, record) in records.iter_mut().enumerate() {
            let base = MOVABLE_BLOCK_DATAS + index * 4;
            record[0] = read_le_u16(ram, base);
            record[1] = read_le_u16(ram, base + 2);
        }
        Self { records }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        for (index, record) in self.records.iter().enumerate() {
            let base = MOVABLE_BLOCK_DATAS + index * 4;
            ram.write_word(base, record[0]);
            ram.write_word(base + 2, record[1]);
        }
    }

    pub(crate) fn movable_block_room_for_offset(&self, offset: usize) -> u16 {
        self.records
            .get(offset / 4)
            .map(|record| record[0])
            .unwrap_or(0)
    }

    pub(crate) fn movable_block_tilemap_for_offset(&self, offset: usize) -> u16 {
        self.records
            .get(offset / 4)
            .map(|record| record[1])
            .unwrap_or(0)
    }

    pub(crate) fn set_movable_block_record(&mut self, index: usize, room: u16, tilemap: u16) {
        if let Some(record) = self.records.get_mut(index) {
            *record = [room, tilemap];
        }
    }

    pub(crate) fn copy_records_from_bytes(&mut self, data: &[u8]) {
        for (index, record) in self.records.iter_mut().enumerate() {
            let base = index * 4;
            if base + 3 >= data.len() {
                break;
            }
            record[0] = read_le_u16(data, base);
            record[1] = read_le_u16(data, base + 2);
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct DungeonRoomRuntimeState {
    pub(super) room_tag_skip_count: u8,
    pub(super) landing_class: u8,
    pub(super) room_index_x3: u16,
    pub(super) reserved_gfx_config_word: u16,
}

impl DungeonRoomRuntimeState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        Self {
            room_tag_skip_count: ram.get(FLAG_SKIP_CALL_TAG_ROUTINES).copied().unwrap_or(0),
            landing_class: ram.get(DUNG_TRANSITION_LANDING_CLASS).copied().unwrap_or(0),
            room_index_x3: read_le_u16(ram, DUNG_INDEX_X3),
            reserved_gfx_config_word: read_le_u16(ram, RESERVED_GFX_CONFIG_WORD),
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_byte(FLAG_SKIP_CALL_TAG_ROUTINES, self.room_tag_skip_count);
        ram.write_byte(DUNG_TRANSITION_LANDING_CLASS, self.landing_class);
        ram.write_word(DUNG_INDEX_X3, self.room_index_x3);
        ram.write_word(RESERVED_GFX_CONFIG_WORD, self.reserved_gfx_config_word);
    }

    pub(crate) fn landing_class(&self) -> u8 {
        self.landing_class
    }

    pub(crate) fn landing_class_is_pit(&self) -> bool {
        // C (Dungeon_IntraRoomTrans_State5): `byte_7E004E == 2 || == 4`, NOT a
        // bitmask — `& 2 != 0` wrongly matches 3/6/7 and misses 4.
        self.landing_class == 2 || self.landing_class == 4
    }

    pub(crate) fn should_run_room_tags(&self) -> bool {
        self.room_tag_skip_count == 0
    }

    pub(crate) fn set_room_index_x3(&mut self, value: u16) {
        self.room_index_x3 = value;
    }

    pub(crate) fn clear_reserved_gfx_config(&mut self) {
        self.reserved_gfx_config_word = 0;
    }
    pub(crate) fn skip_room_tags_once(&mut self) {
        self.room_tag_skip_count = self.room_tag_skip_count.wrapping_add(1);
    }

    pub(crate) fn clear_room_tag_skip(&mut self) {
        self.room_tag_skip_count = 0;
    }

    pub(crate) fn set_landing_class(&mut self, value: u8) {
        self.landing_class = value;
    }

    pub(crate) fn clear_landing_class(&mut self) {
        self.landing_class = 0;
    }
}

