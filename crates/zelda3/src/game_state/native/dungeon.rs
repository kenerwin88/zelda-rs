use crate::game_state::constants::{
    ACTIVATE_BOMB_TRAP_OVERLORD, ADJACENT_DOORS, ADJACENT_DOORS_FLAGS, ATTRIBUTES_FOR_TILE_PLAYER,
    BIG_ROCK_STARTING_ADDRESS, BLOCK_TRAP_CHECK_FLAG,
    CHANGEABLE_DUNGEON_OBJECT_INDEX, COMPOSITE_OF_LAYOUT_AND_QUADRANT, CRUSH_WALL_DOOR_INDEX_X2,
    CRUSH_WALL_PROGRESS, CURRENT_AREA_OF_PLAYER, DOOR_ANIMATION_STEP_INDICATOR_DUNGEON,
    DOOR_OPEN_CLOSED_COUNTER,
    DOOR_TYPE_AND_SLOT, DUNGEON_BG1_ATTR_TABLE, DUNGEON_BG2_ATTR_TABLE, DUNGEON_DOOR_DIRECTION,
    DUNGEON_FLOOR_X_VELOCITY, DUNGEON_FLOOR_Y_VELOCITY, DUNGEON_HEADER_COLLISION_2_MIRROR,
    DUNGEON_HEADER_HOLE_TELEPORTER_PLANE, DUNGEON_HEADER_STAIRCASE_PLANE, DUNGEON_HEADER_TAG,
    DUNGEON_HEADER_TRAVEL_DESTINATIONS, DUNGEON_REPLACEMENT_TILE_STATE, DUNGEON_TORCH_ATTR,
    DUNGEON_TORCH_DATA, DUNGEON_TRAP_TRIGGER_LATCH, DUNGEON_WORK_R16, DUNGEON_WORK_R18, DUNG_BG1,
    DUNG_BG2, DUNG_BLASTWALL_FLAG_X, DUNG_BLASTWALL_FLAG_Y, DUNG_CHEST_LOCATIONS,
    DUNG_CUR_DOOR_IDX, DUNG_CUR_DOOR_POS_DUNGEON, DUNG_CUR_FLOOR, DUNG_CUR_FLOOR_CACHED,
    DUNG_CUR_QUADRANT_UPLOAD, DUNG_DOOR_BARRIER_OR_SWITCH_FLAG, DUNG_DOOR_OPENED,
    DUNG_DOOR_OPENED_INCL_ADJACENT, DUNG_DOOR_SWITCH_TRIGGERED, DUNG_DOOR_TILEMAP_ADDRESS,
    DUNG_DRAW_HEIGHT_INDICATOR, DUNG_DRAW_WIDTH_INDICATOR, DUNG_EXIT_DOOR_ADDRESSES,
    DUNG_EXIT_DOOR_COUNT, DUNG_FLAG_MOVABLE_BLOCK_WAS_PUSHED, DUNG_FLAG_SOMARIA_BLOCK_SWITCH,
    DUNG_FLAG_STATECHANGE_WATERPUZZLE, DUNG_FLAG_TRAPDOORS_DOWN, DUNG_FLOOR_MOVE_FLAGS,
    DUNG_FLOOR_X_OFFS, DUNG_FLOOR_Y_OFFS, DUNG_HDR_BG2_PROPERTIES, DUNG_HDR_BG2_PROPERTIES_BACKUP,
    DUNG_HDR_COLLISION, DUNG_HDR_COLLISION_2, DUNG_INDEX_OF_TORCHES, DUNG_INDEX_OF_TORCHES_START,
    DUNG_INDEX_X3, DUNG_INTER_STAIRCASES, DUNG_LAYOUT_AND_STARTING_QUADRANT, DUNG_LINE_PTRS_ROW0,
    DUNG_LOADE_BGOFFS_H_COPY, DUNG_LOADE_BGOFFS_V_COPY, DUNG_LOAD_PTR, DUNG_LOAD_PTR_BANK,
    DUNG_LOAD_PTR_OFFS, DUNG_MISC_OBJS_INDEX, DUNG_NUM_ACTIVATED_WATER_LADDERS,
    DUNG_NUM_BIGKEY_LOCKS_X2, DUNG_NUM_CHESTS_X2, DUNG_NUM_INROOM_UPNORTH_STAIRS,
    DUNG_NUM_INROOM_UPNORTH_STAIRS_WATER, DUNG_NUM_INROOM_UPSOUTH_STAIRS_WATER,
    DUNG_NUM_INTERPSEUDO_UPNORTH_STAIRS, DUNG_NUM_LIT_TORCHES, DUNG_NUM_STAIRS_1,
    DUNG_NUM_STAIRS_2, DUNG_NUM_STAIRS_WET, DUNG_NUM_TOGGLE_FLOOR, DUNG_NUM_TOGGLE_PALACE,
    DUNG_OBJECT_POS_IN_OBJDATA, DUNG_OBJECT_TILEMAP_POS, DUNG_OVERLAY_TO_LOAD,
    DUNG_QUADRANTS_VISITED, DUNG_REPLACEMENT_TILE_DST_POS_X2, DUNG_REPLACEMENT_TILE_SRC_POS_X2,
    DUNG_SAVEGAME_STATE_BITS, DUNG_TOGGLE_FLOOR_POS, DUNG_TOGGLE_PALACE_POS,
    DUNG_TRANSITION_LANDING_CLASS, DUNG_WANT_LIGHTS_OUT, DUNG_WANT_LIGHTS_OUT_COPY,
    DUNG_WHICH_KEY_X2_DUNGEON, DUNG_WIDTH_ROAD_ADDRESS, FLAG_SKIP_CALL_TAG_ROUTINES,
    FLOOR_1_FILLER_TILES, FLOOR_2_FILLER_TILES, GANON_TORCH_COUNT, HDR_DUNGEON_DARK_WITH_LANTERN,
    INVISIBLE_DOOR_DIR_AND_INDEX_X2, MOVABLE_BLOCK_DATAS,
    MOVING_FLOOR_BG_CHECK_FLAGS, MOVING_WALL_DOT_POINTER, MOVING_WALL_REPLACEMENT_BUFFER,
    MOVING_WALL_WRITE_POINT, ORANGE_BLUE_BARRIER_STATE, STAR_TILE_PHASE,
    OVERWORLD_EXIT_TILE_THEME_INDEX, OVERWORLD_FIXED_COLOR_PLUSMINUS,
    REPLACEMENT_TILEMAP_LL, REPLACEMENT_TILEMAP_LR,
    REPLACEMENT_TILEMAP_UL, REPLACEMENT_TILEMAP_UR, RESERVED_GFX_CONFIG_WORD, RESET_XY_CHECK_FLAGS,
    SOMARIA_BLOCK_BG_CHECK_FLAG, TORCH_TIMERS,
    WATER_SIDE_STEP_SWITCH,
};
use crate::game_state::constants::{
    COUNTDOWN_TIMER_FOR_STAIRCASES, CUR_STAIRCASE_PLANE, KIND_OF_IN_ROOM_STAIRCASE,
    STAIRCASE_LOWER_LEVEL_STATUS, STAIRCASE_MOVE_COUNTER, STAIRCASE_TILEMAP_POS_X2,
    WHICH_STAIRCASE_INDEX,
};
use crate::game_state::constants::{
    DUNGEON_ROOM_HISTORY, DUNGEON_ROOM_INDEX2, DUNGEON_ROOM_INDEX_PREV,
};
use crate::game_state::native::ram_target::RamTarget;
use crate::tile_definition::{DungeonRole, NativeTile};
use crate::types::{read_le_u16, write_le_u16};

const DUNGEON_HEADER_TRAVEL_DESTINATION_COUNT: usize = 5;
const DUNGEON_HEADER_PLANE_SCRATCH_COUNT: usize = 5;
const DUNGEON_HEADER_TAG_COUNT: usize = 2;
const DUNGEON_TORCH_TIMER_COUNT: usize = 16;
const DUNGEON_TORCH_DATA_SCAN_BYTES: usize = 0x0120;
const DUNGEON_TORCH_DATA_SCAN_WORDS: usize = DUNGEON_TORCH_DATA_SCAN_BYTES / 2;
const DUNGEON_ROOM_HISTORY_COUNT: usize = 4;
const DUNGEON_OBJECT_SLOT_COUNT: usize = 16;
const DUNGEON_ROOM_ITEM_SLOT_COUNT: usize = 16;
// dung_chest_locations (0x6e0) is bounded by dung_stairs_table_2 (0x6ec) = 6 words; the
// game caps chests at 6 (CHEST_OPEN_MASKS). Sizing the native array to the shared
// SLOT_COUNT (16) made its write_to_ram project 0x6e0..0x700, clobbering stairs_table_2
// + toggle_floor on every chest sync (RoomDraw_Chest). Cap it to the C span.
const DUNGEON_CHEST_LOCATION_COUNT: usize = (DUNG_STAIRS_TABLE_2 - DUNG_CHEST_LOCATIONS) / 2;
const MOVING_WALL_REPLACEMENT_WORDS: usize = 64;
// star_shaped_switches_tile (0x6a0) is bounded by dung_inter_staircases (0x6b0): only
// 8 u16 slots (0x6a0..0x6b0). Modeling 16 made the parser's write_to_ram project
// 0x6a0..0x6bf, clobbering DungeonStairListsState's inter_staircases (0x6b0) and
// stairs_table_1 (0x6b8) every room-load sync (e.g. wiping a room's stair positions
// recorded the same frame — frame 7804 room 0x61).
const DUNGEON_ROOM_PARSER_SMALL_TABLE_COUNT: usize =
    (DUNG_INTER_STAIRCASES - STAR_SHAPED_SWITCHES_TILE_LOCAL) / 2;
const DUNGEON_ROOM_TOGGLE_SLOT_COUNT: usize = 8;
const DUNGEON_POT_REVEAL_ROOM_COUNT: usize = 0x140;
const DUNGEON_ADJACENT_DOOR_COUNT: usize = 9;
const DUNGEON_EXIT_DOOR_COUNT: usize = 4;
const DUNGEON_MOVABLE_BLOCK_RECORD_COUNT: usize = 0x018c / 4;
const CHANGEABLE_DUNGEON_OBJECT_SLOT_COUNT: usize = 2;
const DUNGEON_DOOR_SLOT_COUNT: usize = 16;
const DUNGEON_ROOM_TILEMAP_WORDS: usize = (DUNG_BG1 - DUNG_BG2) / 2;
const DUNGEON_DRAW_LINE_POINTER_BYTES: usize = 33;
const DUNGEON_BG2_ATTR_BUFFER_LEN: usize = (DUNGEON_BG1_ATTR_TABLE - DUNGEON_BG2_ATTR_TABLE) * 2;
const DUNGEON_BG1_ATTR_BUFFER_OFFSET: usize = DUNGEON_BG1_ATTR_TABLE - DUNGEON_BG2_ATTR_TABLE;
const DUNGEON_STAIR_LIST_COUNT: usize = 21;
const DUNGEON_INTER_STAIRCASE_TABLE_WORDS: usize =
    (DUNG_STAIRS_TABLE_1 - DUNG_INTER_STAIRCASES) / 2;
// dung_stairs_table_1 (0x6b8) is physically followed by dung_chest_locations
// (0x6e0) and then dung_stairs_table_2 (0x6ec) — a SNES byte-reuse: the nominal
// gap to stairs_table_2 spans OVER chest_locations. Sizing this table to that full
// gap made DungeonStairListsState project a stale 0x6e0..0x6eb over chest_locations
// on every stair sync (clobbering DungeonRoomItemState.chest_locations). Cap it at
// the chest_locations boundary so chest_locations stays the sole owner of 0x6e0+.
const DUNGEON_STAIR_TABLE_1_WORDS: usize = (DUNG_CHEST_LOCATIONS - DUNG_STAIRS_TABLE_1) / 2;
const DUNGEON_STAIR_TABLE_2_WORDS: usize = (DUNG_STAIRS_TABLE_2_END - DUNG_STAIRS_TABLE_2) / 2;

fn door_info_word(door_info: &[u8], offset: usize) -> u16 {
    u16::from(door_info.get(offset).copied().unwrap_or(0))
        | (u16::from(door_info.get(offset + 1).copied().unwrap_or(0)) << 8)
}

#[derive(Clone, Copy)]
pub(crate) enum DungeonStairList {
    InterRoomUpNorth,
    InterRoomSouthDown,
    InRoomUpNorth,
    InRoomSouthDown,
    InterPseudoUpNorth,
    InRoomUpNorthWater,
    ActivatedWaterLadders,
    WetStairs,
    InRoomUpSouthWater,
    Stairs1,
    Stairs2,
    WaterLadders,
    WaterSideStepSwitch,
    WallUpNorthSpiral,
    WallDownNorthSpiral,
    WallUpNorthSpiralBg1,
    WallDownNorthSpiralBg1,
    InterRoomUpNorthStraight,
    InterRoomUpSouthStraight,
    InterRoomDownNorthStraight,
    InterRoomDownSouthStraight,
}

const DUNG_NUM_INTER_ROOM_UPNORTH_STAIRS_LOCAL: usize = 0x0438;
const DUNG_NUM_INTER_ROOM_SOUTHDOWN_STAIRS_LOCAL: usize = 0x043a;
const DUNG_NUM_INROOM_SOUTHDOWN_STAIRS_LOCAL: usize = 0x043e;
const DUNG_NUM_WATER_LADDERS_LOCAL: usize = 0x0446;
const DUNG_NUM_WALL_UPNORTH_SPIRAL_STAIRS_LOCAL: usize = 0x047e;
const DUNG_NUM_WALL_DOWNNORTH_SPIRAL_STAIRS_LOCAL: usize = 0x0480;
const DUNG_NUM_WALL_UPNORTH_SPIRAL_STAIRS_2_LOCAL: usize = 0x0482;
const DUNG_NUM_WALL_DOWNNORTH_SPIRAL_STAIRS_2_LOCAL: usize = 0x0484;
const DUNG_NUM_INTER_ROOM_UPNORTH_STRAIGHT_STAIRS_LOCAL: usize = 0x04a2;
const DUNG_NUM_INTER_ROOM_UPSOUTH_STRAIGHT_STAIRS_LOCAL: usize = 0x04a4;
const DUNG_NUM_INTER_ROOM_DOWNNORTH_STRAIGHT_STAIRS_LOCAL: usize = 0x04a6;
const DUNG_NUM_INTER_ROOM_DOWNSOUTH_STRAIGHT_STAIRS_LOCAL: usize = 0x04a8;
const DUNG_NUM_STAR_SHAPED_SWITCHES_LOCAL: usize = 0x0432;
const STAR_SHAPED_SWITCHES_TILE_LOCAL: usize = 0x06a0;
const POTS_REVEALED_IN_ROOM_DUNGEON_LOCAL: usize = 0x0f580;
const DUNG_STAIRS_TABLE_1: usize = 0x06b8;
const DUNG_STAIRS_TABLE_2: usize = 0x06ec;
// dung_stairs_table_2 (0x6ec) ends at current_area_of_player (0x700) = 10 words.
// Extending past 0x700 into the C port's 0x728 gap overwrote 0x700..0x727 on export,
// clobbering current_area_of_player (0x700), overworld scroll masks (0x708..0x70f),
// NMI_DISABLE_CORE_UPDATES (0x710), overworld_area_is_big (0x712..0x717), and VWF state.
const DUNG_STAIRS_TABLE_2_END: usize = CURRENT_AREA_OF_PLAYER;

pub(crate) const DUNGEON_DRAW_OBJECT_OFFSETS_BG1: [u8; DUNGEON_DRAW_LINE_POINTER_BYTES] = [
    0, 0x20, 0x7e, 2, 0x20, 0x7e, 4, 0x20, 0x7e, 6, 0x20, 0x7e, 0x80, 0x20, 0x7e, 0x82, 0x20, 0x7e,
    0x84, 0x20, 0x7e, 0x86, 0x20, 0x7e, 0, 0x21, 0x7e, 0x80, 0x21, 0x7e, 0, 0x22, 0x7e,
];
pub(crate) const DUNGEON_DRAW_OBJECT_OFFSETS_BG2: [u8; DUNGEON_DRAW_LINE_POINTER_BYTES] = [
    0, 0x40, 0x7e, 2, 0x40, 0x7e, 4, 0x40, 0x7e, 6, 0x40, 0x7e, 0x80, 0x40, 0x7e, 0x82, 0x40, 0x7e,
    0x84, 0x40, 0x7e, 0x86, 0x40, 0x7e, 0, 0x41, 0x7e, 0x80, 0x41, 0x7e, 0, 0x42, 0x7e,
];

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct DungeonState {
    pub(crate) header: DungeonHeaderState,
    pub(crate) scratch_word: DungeonScratchWordState,
    pub(crate) entrance_backup: DungeonEntranceBackupState,
    pub(crate) torch: DungeonTorchState,
    pub(crate) savegame_state: DungeonSavegameState,
    pub(crate) bg2_attributes: DungeonBg2AttributeState,
    pub(crate) stair_lists: DungeonStairListsState,
    pub(crate) stair_movement: DungeonStairMovementState,
    pub(crate) moving_floor: DungeonMovingFloorState,
    pub(crate) room_tracking: DungeonRoomTrackingState,
    pub(crate) object_tracking: DungeonObjectTrackingState,
    pub(crate) doors: DungeonDoorState,
    pub(crate) room_load: DungeonRoomLoadState,
    pub(crate) environment: DungeonEnvironmentState,
    pub(crate) room_tilemaps: DungeonRoomTilemapState,
    pub(crate) room_items: DungeonRoomItemState,
    pub(crate) room_effects: DungeonRoomEffectsState,
    pub(crate) room_parser: DungeonRoomParserState,
    pub(crate) door_setup: DungeonRoomDoorSetupState,
    pub(crate) room_runtime: DungeonRoomRuntimeState,
    pub(crate) movable_blocks: DungeonMovableBlockState,
}

impl DungeonState {
    wram_fields! {
        ram;
        native {
            header: DungeonHeaderState::load_from_ram(ram),
            entrance_backup: DungeonEntranceBackupState::load_from_ram(ram),
            savegame_state: DungeonSavegameState::load_from_ram(ram),
            stair_lists: DungeonStairListsState::load_from_ram(ram),
            stair_movement: DungeonStairMovementState::load_from_ram(ram),
            moving_floor: DungeonMovingFloorState::load_from_ram(ram),
            room_tracking: DungeonRoomTrackingState::load_from_ram(ram),
            object_tracking: DungeonObjectTrackingState::load_from_ram(ram),
            doors: DungeonDoorState::load_from_ram(ram),
            room_load: DungeonRoomLoadState::load_from_ram(ram),
            room_items: DungeonRoomItemState::load_from_ram(ram),
            door_setup: DungeonRoomDoorSetupState::load_from_ram(ram),
            room_runtime: DungeonRoomRuntimeState::load_from_ram(ram),
            movable_blocks: DungeonMovableBlockState::load_from_ram(ram),
        }
        mixed {
            room_tilemaps: DungeonRoomTilemapState::load_from_ram(ram),
        }
        mirrors {
            scratch_word: DungeonScratchWordState::load_from_ram(ram),
            torch: DungeonTorchState::load_from_ram(ram),
            bg2_attributes: DungeonBg2AttributeState::load_from_ram(ram),
            environment: DungeonEnvironmentState::load_from_ram(ram),
            room_effects: DungeonRoomEffectsState::load_from_ram(ram),
            room_parser: DungeonRoomParserState::load_from_ram(ram),
        }
    }

    /// Leaf-level coherence drill-down (see GameState::report_incoherent_with_ram):
    /// returns "dungeon.<leaf>" for each sub-state that has drifted out of sync with RAM.
    pub(crate) fn report_incoherent_with_ram(&self, ram: &[u8]) -> Vec<&'static str> {
        let fresh = Self::load_from_ram(ram);
        let mut out = Vec::new();
        macro_rules! check {
            ($field:ident) => {
                if self.$field != fresh.$field {
                    out.push(concat!("dungeon.", stringify!($field)));
                }
            };
        }
        check!(header);
        // scratch_word (R16/R18) is write-through and shares its SNES bytes with code
        // that writes RAM directly (gfx converter, select-file), so the persisted native
        // legitimately lags RAM between bridge setters — not a coherence bug.
        check!(entrance_backup);
        check!(torch);
        check!(savegame_state);
        check!(bg2_attributes);
        check!(stair_lists);
        check!(stair_movement);
        check!(moving_floor);
        check!(room_tracking);
        check!(object_tracking);
        check!(doors);
        check!(room_load);
        check!(environment);
        check!(room_tilemaps);
        check!(room_items);
        check!(room_effects);
        check!(room_parser);
        check!(door_setup);
        check!(room_runtime);
        check!(movable_blocks);
        out
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        self.header.write_to_ram(ram);
        // NOTE: scratch_word (R16/R18, 0xc8-0xcb) is intentionally NOT bulk-projected
        // here. Those bytes are written directly by code that shares them (the gfx
        // converter's DUNG_LINE_PTRS_ROW0 scratch, select-file R17), so re-stamping the
        // native every frame would clobber that live value (e.g. the ending credits at
        // frame 1025036 and select-file at frame 1003). The scratch-word bridge is
        // write-through: each setter re-reads RAM, mutates, and writes only its own
        // bytes back (see NativeDungeonScratchWordBridgeMut).
        self.entrance_backup.write_to_ram(ram);
        self.torch.write_to_ram(ram);
        self.savegame_state.write_to_ram(ram);
        self.bg2_attributes.write_to_ram(ram);
    }
}

#[path = "dungeon/room_state.rs"]
mod room_state;
#[path = "dungeon/parser_and_effects.rs"]
mod parser_and_effects;
pub(crate) use parser_and_effects::*;
pub(crate) use room_state::*;

// R16/R18 (0xc8-0xcb) are shared SNES bytes that other code writes directly —
// notably the 3bpp->4bpp gfx converter, whose DUNG_LINE_PTRS_ROW0 (0xbf) scratch
// buffer overlaps them, and the select-file R17 clear. This native is NOT
// bulk-projected every frame (see DungeonState::write_to_ram), so re-read it from
// RAM before any mutation: byte/half-word setters then preserve the live RAM half
// (like C's `ram[R16]=v` byte store) instead of re-stamping a stale frame-start word.
adopting_bridge!(NativeDungeonScratchWordBridgeMut, scratch: DungeonScratchWordState);

impl<'a> NativeDungeonScratchWordBridgeMut<'a> {
    forward_synced! {
        scratch;
        fn decrement_high() -> u8;
        fn set_liftable_tile_probe_position(y: u16, x: u16);
        fn set_ganon_door_bounce_countdown(value: u16);
        fn decrement_ganon_door_bounce_low() -> u8;
        fn clear_module_transition_counter();
        fn set_minigame_previous_chest_choice(value: u8);
        fn set_primary_word(value: u16);
        fn set_secondary_word(value: u16);
        fn clear_primary_word();
        fn set_primary_low(value: u8);
        fn decrement_primary_low() -> u8;
        fn increment_secondary_low() -> u8;
    }
}

pub(crate) struct NativeDungeonBg2AttributeBridgeMut<'a> {
    state: &'a mut DungeonBg2AttributeState,
    ram: &'a mut [u8],
}

impl<'a> NativeDungeonBg2AttributeBridgeMut<'a> {
    pub(crate) fn new(state: &'a mut DungeonBg2AttributeState, ram: &'a mut [u8]) -> Self {
        Self { state, ram }
    }

    /// Encode the tiles at `offset..offset + count` and write exactly those bytes; this
    /// bridge is on the per-tile room draw path, so it neither adopts nor re-projects
    /// the whole table.
    fn publish(&mut self, offset: usize, count: usize) {
        let end = (offset + count).min(self.state.attrs.len());
        if offset >= end {
            return;
        }
        let mut bytes = vec![0u8; end - offset];
        NativeTile::export_slice(&self.state.attrs[offset..end], &mut bytes);
        self.ram[DUNGEON_BG2_ATTR_TABLE + offset..DUNGEON_BG2_ATTR_TABLE + end]
            .copy_from_slice(&bytes);
        self.debug_assert_matches_ram();
    }

    fn debug_assert_matches_ram(&self) {
        debug_assert_eq!(
            *self.state,
            DungeonBg2AttributeState::load_from_ram(self.ram)
        );
    }

    pub(crate) fn set_bg2_tile(&mut self, offset: usize, tile: NativeTile) {
        self.state.set_bg2_tile(offset, tile);
        self.publish(offset, 1);
    }

    pub(crate) fn set_bg2_tiles(&mut self, offset: usize, tiles: [NativeTile; 2]) {
        self.state.set_bg2_tiles(offset, tiles);
        self.publish(offset, 2);
    }

    pub(crate) fn set_bg1_tiles(&mut self, offset: usize, tiles: [NativeTile; 2]) {
        self.state.set_bg1_tiles(offset, tiles);
        self.publish(DUNGEON_BG1_ATTR_BUFFER_OFFSET + offset, 2);
    }

    pub(crate) fn import_aliased_map8_word(&mut self, offset: usize, value: u16) {
        self.state.import_aliased_map8_word(offset, value);
        self.publish(offset, 2);
    }

    #[cfg(test)]
    pub(crate) fn set_bg2_attr(&mut self, offset: usize, value: u8) {
        self.state.set_bg2_attr(offset, value);
        self.publish(offset, 1);
    }

    #[cfg(test)]
    pub(crate) fn fill_bg2_attr_range(&mut self, start: usize, len: usize, value: u8) {
        self.state.fill_bg2_attr_range(start, len, value);
        self.publish(start, len);
    }
}

adopting_bridge!(NativeDungeonEnvironmentBridgeMut, state: DungeonEnvironmentState);

impl<'a> NativeDungeonEnvironmentBridgeMut<'a> {
    forward_synced! {
        state;
        fn clear_water_puzzle_state_changed();
        fn set_water_puzzle_state_changed(value: u8);
        fn increment_water_puzzle_state_changed() -> u8;
        fn set_trapdoors_down(value: u16);
        fn clear_trapdoors_down();
        fn set_trapdoors_down_low(value: u8);
        fn increment_trapdoors_down_low() -> u8;
        fn clear_somaria_block_switch_counter();
        fn increment_somaria_block_switch_counter();
        fn increment_somaria_block_bg_check_flag();
        fn clear_somaria_block_bg_check_flag();
    }

    pub(crate) fn clear_orange_blue_barrier_state(&mut self) {
        self.state.clear_orange_blue_barrier_state();
        self.sync();
        // C clears ORANGE_BLUE_BARRIER_STATE with a 16-bit store (Dungeon_LoadEntrance),
        // zeroing the adjacent high byte 0xc173 too. That byte is unmodeled here and is
        // mode-reused as the overworld map16 src-offset backup, so leaving it stale leaks
        // into the overworld decode after a dungeon visit (divergence @rf 46000 → cascade).
        self.ram[ORANGE_BLUE_BARRIER_STATE + 1] = 0;
    }

    forward_synced! {
        state;
        fn toggle_orange_blue_barrier_state();
        fn clear_moving_floor_check_flags();
        fn or_moving_floor_check_flags(bits: u16) -> u16;
        fn clear_movable_block_was_pushed();
        fn toggle_movable_block_was_pushed();
        fn set_block_trap_related_tile(value: u16);
    }
}

pub(crate) struct NativeDungeonRoomTilemapBridgeMut<'a> {
    state: &'a mut DungeonRoomTilemapState,
    ram: &'a mut [u8],
}

impl<'a> NativeDungeonRoomTilemapBridgeMut<'a> {
    pub(crate) fn new(state: &'a mut DungeonRoomTilemapState, ram: &'a mut [u8]) -> Self {
        Self { state, ram }
    }

    fn store(&mut self, pos: TilePosition, value: u16) {
        self.state.set_tile(pos, value);
        write_le_u16(self.ram, pos.address(), value);
    }

    pub(crate) fn set_tile(&mut self, pos: TilePosition, value: u16) {
        self.store(pos, value);
        // The 33 line-pointer bytes overlap live scratch registers. Never stamp
        // the cache over those registers when changing tiles.
        self.state.reload_line_pointers_from_ram(self.ram);
    }

    pub(crate) fn write_tiles(
        &mut self,
        tiles: impl IntoIterator<Item = (TileLayer, usize, u16)>,
    ) {
        for (layer, index, value) in tiles {
            if let Some(pos) = layer.position(index) {
                self.store(pos, value);
            }
        }
        self.state.reload_line_pointers_from_ram(self.ram);
    }

    pub(crate) fn write_bg2_columns(&mut self, start: usize, height: usize, words: &[u16]) {
        self.write_tiles(words.iter().enumerate().map(|(i, &word)| {
            let index = start + i / height + (i % height) * 64;
            (TileLayer::Bg2, index, word)
        }));
    }

    pub(crate) fn set_bg2_tile(&mut self, index: usize, value: u16) {
        if let Some(pos) = TileLayer::Bg2.position(index) {
            self.set_tile(pos, value);
        }
    }

    pub(crate) fn set_bg2_tile_by_byte_pos(&mut self, pos: u16, value: u16) {
        self.set_bg2_tile(usize::from(pos / 2), value);
    }

    pub(crate) fn set_room_tilemap_word(&mut self, base: usize, dsto: u16, value: u16) {
        self.set_room_tilemap_words(base, [(usize::from(dsto) * 2, value)]);
    }

    pub(crate) fn set_room_tilemap_words(
        &mut self,
        base: usize,
        tiles: impl IntoIterator<Item = (usize, u16)>,
    ) {
        if let Some(layer) = TileLayer::from_base(base) {
            self.write_tiles(tiles.into_iter().map(|(offset, value)| (layer, offset / 2, value)));
        } else {
            // A raw line pointer can target unaligned or shared WRAM.
            for (byte_offset, value) in tiles {
                write_le_u16(self.ram, base + byte_offset, value);
            }
            self.state.refresh_mirrors(self.ram);
        }
    }

    pub(crate) fn fill_rect(
        &mut self,
        layer: TileLayer,
        start: usize,
        width: usize,
        height: usize,
        value: u16,
    ) {
        self.write_tiles((0..height).flat_map(|y| {
            (0..width).map(move |x| (layer, start + y * 64 + x, value))
        }));
    }

    pub(crate) fn copy_line_pointer_bytes(&mut self, offsets: &[u8]) {
        self.state.copy_line_pointer_bytes(offsets);
        self.state.write_line_pointers_to_ram(self.ram);
    }

    pub(crate) fn copy_bg2_draw_line_offsets(&mut self) {
        self.state.copy_bg2_draw_line_offsets();
        self.state.write_line_pointers_to_ram(self.ram);
    }

    pub(crate) fn copy_bg1_draw_line_offsets(&mut self) {
        self.state.copy_bg1_draw_line_offsets();
        self.state.write_line_pointers_to_ram(self.ram);
    }
}

adopting_bridge!(NativeDungeonRoomEffectsBridgeMut, state: DungeonRoomEffectsState);

impl<'a> NativeDungeonRoomEffectsBridgeMut<'a> {
    forward_synced! {
        state;
        fn fill_moving_wall_replacement_buffer(value: u16);
        fn set_moving_wall_write_point(value: u16);
        fn set_moving_wall_dot_pointer(value: u8);
        fn set_fixed_color_plusminus(value: u8);
    }

    /// Write the owned fixed-color byte through without re-projecting unrelated room-effect
    /// scratch that is reused by messaging and blast-wall code in other modes.
    pub(crate) fn set_fixed_color_plusminus_write_through(&mut self, value: u8) {
        self.state.set_fixed_color_plusminus(value);
        self.ram[OVERWORLD_FIXED_COLOR_PLUSMINUS] = value;
    }

    forward_synced! {
        state;
        fn toggle_star_tile_phase();
        fn clear_star_tile_phase();
        fn set_blast_wall_door_index(door: usize);
        fn clear_blast_wall_door_index();
        fn mark_blast_wall_x_open();
        fn mark_blast_wall_y_open();
        fn clear_blast_wall_state();
        fn set_crush_wall_progress(value: u16);
        fn set_crush_wall_progress_low(value: u8);
        fn increment_trap_trigger_latch();
        fn mark_trap_trigger_latched();
        fn clear_trap_trigger_latch();
        fn set_activate_bomb_trap_overlord(value: u8);
    }
}

adopting_bridge!(NativeDungeonRoomParserBridgeMut, state: DungeonRoomParserState);

impl<'a> NativeDungeonRoomParserBridgeMut<'a> {
    forward_synced! { state; fn append_star_switch_tile(tilemap_pos: u16) -> usize; }

    pub(crate) fn clear_room_parser_words(&mut self, offsets: &[usize]) {
        for &offset in offsets {
            write_le_u16(self.ram, offset, 0);
        }
        *self.state = DungeonRoomParserState::load_from_ram(self.ram);
        self.debug_assert_matches_ram();
    }

    forward_synced! {
        state;
        fn mark_pot_revealed_in_room(room: usize, mask: u16) -> u16;
        fn clear_pot_reveal_masks();
        fn append_toggle_palace_pos(pos: u16) -> usize;
        fn append_toggle_floor_pos(pos: u16) -> usize;
        fn copy_custom_tile_attrs(attrs: &[u8]);
        fn copy_default_tile_attrs_tail(attrs: &[u8]);
        fn copy_default_tile_attrs_head(data: &[u8]);
        fn set_floor_1_filler_high(value: u8);
        fn set_floor_2_filler_high(value: u8);
        fn set_floor_1_filler_low(value: u8);
        fn set_floor_2_filler_low(value: u8);
        fn set_room_layout_and_starting_quadrant(value: u16);
    }
}

pub(crate) struct NativeDungeonTorchBridgeMut<'a> {
    torch: &'a mut DungeonTorchState,
    ram: &'a mut [u8],
}

impl<'a> NativeDungeonTorchBridgeMut<'a> {
    pub(crate) fn new(torch: &'a mut DungeonTorchState, ram: &'a mut [u8]) -> Self {
        *torch = DungeonTorchState::load_from_ram(&*ram);
        Self { torch, ram }
    }

    fn debug_assert_matches_ram(&mut self) {
        debug_assert_eq!(*self.torch, DungeonTorchState::load_from_ram(self.ram));
    }

    fn sync(&mut self) {
        self.torch
            .write_to_ram(&mut crate::game_state::native::ram_target::DiffTarget::new(
                self.ram,
            ));
        self.debug_assert_matches_ram();
    }

    pub(crate) fn copy_torch_init_to_movable_blocks(&mut self, torch_init: &[u8]) {
        self.ram[MOVABLE_BLOCK_DATAS + 99 * 4..MOVABLE_BLOCK_DATAS + 99 * 4 + 116]
            .copy_from_slice(&torch_init[..116]);
    }

    /// Imports the cartridge torch table through WRAM: the copy lands in the
    /// bytes the state scans and in the bytes past them alike, then the state
    /// adopts the result.
    pub(crate) fn copy_torch_data_table(&mut self, torch_init: &[u8]) {
        self.ram[DUNGEON_TORCH_DATA..DUNGEON_TORCH_DATA + torch_init.len()]
            .copy_from_slice(torch_init);
        *self.torch = DungeonTorchState::load_from_ram(self.ram);
    }

    /// The bytes past the scanned torch table are not modelled; the copy
    /// lands in WRAM and the state re-adopts.
    pub(crate) fn copy_torch_junk(&mut self, torch_junk: &[u8]) {
        self.ram[DUNGEON_TORCH_DATA + 144 * 2..DUNGEON_TORCH_DATA + 144 * 2 + torch_junk.len()]
            .copy_from_slice(torch_junk);
        *self.torch = DungeonTorchState::load_from_ram(self.ram);
    }

    /// Reload the torch model from RAM after the room object parser has run
    /// (`RoomDraw_DrawAllObjectsCurrentRoom` writes torch-owned bytes directly,
    /// outside this bridge, so the native model must be resynced).
    pub(crate) fn resync_from_ram(&mut self) {
        *self.torch = DungeonTorchState::load_from_ram(self.ram);
    }

    forward_synced! {
        torch;
        fn clear_timer(index: usize);
        fn clear_timers();
        fn clear_torch_indices();
        fn set_timer(index: usize, value: u8);
        fn clear_lit_torches();
        fn increment_lit_torches() -> u8;
        fn decrement_lit_torches() -> u8;
        fn set_lights_out_request(value: u8);
        fn clear_lights_out_request();
        fn copy_lights_out_request();
        fn clear_lights_out_requests();
        fn set_dungeon_dark_with_lantern();
        fn set_dungeon_dark_with_lantern_raw(value: u8);
        fn clear_dungeon_dark_with_lantern();
        fn set_torch_index_range_start(value: u16);
        fn set_torch_index(value: u16);
        fn set_torch_data_word_index(index: usize, value: u16);
        fn set_target(value: NativeTile);
        fn set_ganon_torch_count(value: u8);
        fn clear_target();
    }
}

// State-v2 audit: cartridge fields (including targeted/mode-gated writes)
// are covered by wram_image; recurse only to classify native children.
non_wram_hash! { DungeonState {
    wram: [],
    children: [
        header, scratch_word, entrance_backup, torch, savegame_state, bg2_attributes,
        stair_lists, stair_movement, moving_floor, room_tracking, object_tracking, doors,
        room_load, environment, room_tilemaps, room_items, room_effects, room_parser,
        door_setup, room_runtime, movable_blocks,
    ],
    metadata: [],
} }
non_wram_hash! { DungeonMovableBlockState {
    wram: [records],
    children: [],
    metadata: [],
} }
non_wram_hash! { DungeonRoomRuntimeState {
    wram: [room_tag_skip_count, landing_class, room_index_x3, reserved_gfx_config_word],
    children: [],
    metadata: [],
} }
non_wram_hash! { DungeonRoomDoorSetupState {
    wram: [
        adjacent_door_flags, adjacent_doors, exit_door_count_x2, exit_door_addresses,
        invisible_door_marker, active_room_load_ptr, active_room_load_ptr_bank,
        width_road_address, reset_xy_check_flags,
    ],
    children: [],
    metadata: [],
} }
non_wram_hash! { DungeonRoomParserState {
    wram: [
        star_switch_count_x2, star_switch_tilemap_positions, toggle_floor_count_x2,
        toggle_palace_count_x2, toggle_floor_positions, toggle_palace_positions,
        floor_1_filler_tiles, floor_2_filler_tiles, room_layout_and_starting_quadrant,
        pot_reveal_masks, tile_attributes,
    ],
    children: [],
    metadata: [],
} }
non_wram_hash! { DungeonRoomEffectsState {
    wram: [
        blast_wall_x_open, blast_wall_y_open, crush_wall_progress, blast_wall_door_index_x2,
        moving_wall_dot_pointer, moving_wall_write_point, star_tile_phase,
        fixed_color_plusminus, trap_trigger_latch, bomb_trap_activation,
        moving_wall_replacement_buffer,
    ],
    children: [],
    metadata: [],
} }
non_wram_hash! { DungeonRoomItemState {
    wram: [
        num_chests_x2, num_big_key_locks_x2, replacement_tile_destination_x2,
        replacement_tile_source_x2, chest_locations, replacement_tilemap_quads,
    ],
    children: [],
    metadata: [],
} }
non_wram_hash! { DungeonRoomTilemapState {
    wram: [bg1_tiles, bg2_tiles, line_pointer_bytes],
    children: [],
    metadata: [],
} }
non_wram_hash! { DungeonEnvironmentState {
    wram: [
        water_puzzle_state_changed, trapdoors_down, somaria_block_switch_counter,
        somaria_block_bg_check_flag, orange_blue_barrier_state, moving_floor_check_flags,
        movable_block_was_pushed, block_trap_related_tile,
    ],
    children: [],
    metadata: [],
} }
non_wram_hash! { DungeonRoomLoadState {
    wram: [
        header_collision, header_collision_2, header_collision_2_mirror, bg2_properties,
        bg2_properties_backup, layout_quadrant_key, quadrants_visited, quadrant_upload_index,
        draw_width_indicator, draw_height_indicator, overlay_to_load, selected_key_door_x2,
        load_ptr_offset, loading_bg_offset_h, loading_bg_offset_v,
    ],
    children: [],
    metadata: [],
} }
non_wram_hash! { DungeonDoorState {
    wram: [
        opened_doors, opened_doors_including_adjacent, current_door_index, current_door_pos,
        animation_step, open_counter, door_tilemap_addresses, door_types, door_directions,
        switch_triggered, barrier_or_switch_flag,
    ],
    children: [],
    metadata: [],
} }
non_wram_hash! { DungeonObjectTrackingState {
    wram: [
        misc_object_index, replacement_tile_states, object_data_positions,
        object_tilemap_positions, changeable_object_indices, big_rock_starting_address,
    ],
    children: [],
    metadata: [],
} }
non_wram_hash! { DungeonRoomTrackingState {
    wram: [room_index2, previous_room_index, history],
    children: [],
    metadata: [],
} }
non_wram_hash! { DungeonMovingFloorState {
    wram: [y_velocity, x_velocity, x_offset, y_offset, move_flags],
    children: [],
    metadata: [],
} }
non_wram_hash! { DungeonStairMovementState {
    wram: [
        current_floor_word, cached_floor, staircase_index, move_counter, current_plane,
        lower_level_status, tilemap_pos_x2, in_room_kind, countdown,
    ],
    children: [],
    metadata: [],
} }
non_wram_hash! { DungeonStairListsState {
    wram: [counters, inter_staircases, stairs_table_1, stairs_table_2],
    children: [],
    metadata: [],
} }
non_wram_hash! { DungeonBg2AttributeState {
    wram: [attrs],
    children: [],
    metadata: [],
} }
non_wram_hash! { DungeonSavegameState {
    wram: [state_bits],
    children: [],
    metadata: [],
} }
non_wram_hash! { DungeonTorchState {
    wram: [
        timers, target, lit_torches, lights_out_request, lights_out_request_copy,
        dark_with_lantern, ganon_torch_count, torches_start_index, torch_index,
        torch_data_words,
    ],
    children: [],
    metadata: [],
} }
non_wram_hash! { DungeonEntranceBackupState {
    wram: [exit_tile_themes],
    children: [],
    metadata: [],
} }
non_wram_hash! { DungeonScratchWordState {
    wram: [r16, r18],
    children: [],
    metadata: [],
} }
non_wram_hash! { DungeonHeaderState {
    wram: [tags, travel_destinations, plane_scratch],
    children: [],
    metadata: [],
} }
