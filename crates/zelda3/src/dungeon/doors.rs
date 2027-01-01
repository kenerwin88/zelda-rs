//! Door drawing, opening, key interactions, and exploding walls.

use super::*;
use crate::tile_definition::{DungeonRole, NativeTile, TilePair};

#[path = "doors/definitions.rs"]
mod definitions;
pub(super) use definitions::{Direction, DoorKind};
use Direction::*;
#[path = "doors/interaction.rs"]
mod interaction;

impl ZeldaState {
    pub(super) fn room_data_draw_object_door(&mut self, raw: u16) {
        use DoorKind::*;
        let kind = DoorKind::decode((raw >> 8) as u8);
        let side = Direction::decode(raw as u8);
        let position = usize::from((raw >> 4) & 15);
        let dsto = side.destination(position);
        match (kind, side) {
            (Entrance, _) => panic!("unsupported entrance door {side:?}"),
            (LayerSwitch | ThroneRoom, _) => {
                let marker = match side {
                    North => dsto.wrapping_sub(127),
                    South => dsto + 257,
                    West => dsto.wrapping_add(62),
                    East => dsto + 68,
                };
                if kind == LayerSwitch {
                    self.room_draw_mark_layer_toggle_door(marker)
                } else {
                    self.room_draw_mark_dungeon_toggle_door(marker)
                }
            }
            (OverworldExit, North | South) => self.room_draw_register_exit_door(dsto),
            (ExplodingWall, North) => self.room_draw_door_exploding_wall(position),
            (Slashable, North) => self.room_draw_north_curtain_door(dsto),
            (_, North) if kind.is_stair_mask() => self.door_up_stair_mask_locked(kind, dsto),
            (LargeEntrance | LayeredLargeEntrance | Cave | PriorityCave | LayeredCave, South) => {
                self.draw_south_entrance(kind, dsto)
            }
            _ => self.draw_passage(kind, side, position, dsto),
        }
    }

    fn draw_south_entrance(&mut self, kind: DoorKind, dsto: u16) {
        use DoorKind::*;
        match kind {
            LargeEntrance => {
                self.game_state.dungeon.resolve_door(South, kind, dsto);
                self.room_draw_some_big_decors(10, 0x2656, dsto.wrapping_sub(3 + 4 * 64));
            }
            LayeredLargeEntrance => {
                let mut dsto = dsto | 0x1000;
                self.game_state.dungeon.resolve_door(South, kind, dsto);
                dsto = dsto.wrapping_sub(3 + 4 * 64);
                self.room_draw_some_big_decors(10, 0x2656, dsto);
                dsto = dsto.wrapping_sub(0x1000).wrapping_add(7 * 64);
                for i in 0..10 {
                    let tile = self.room_read_bg1(dsto + i) | 0x2000;
                    self.room_write_bg2(dsto + i, tile);
                }
            }
            Cave | PriorityCave => {
                if kind == PriorityCave {
                    self.prioritize_passage(South, dsto + xy(0, 4) as u16, 7);
                }
                self.game_state.dungeon.resolve_door(South, kind, dsto);
                // RoomDraw_Door_South $01AA48: JMP RoomDraw_4x4 (shared tail).
                self.room_draw_4x4(0x26f6, dsto);
            }
            LayeredCave => {
                let high_dsto = dsto | 0x1000;
                self.prioritize_passage(South, high_dsto + xy(0, 4) as u16, 7);
                self.game_state.dungeon.resolve_door(South, kind, high_dsto);
                // RoomDraw_Door_South $01AA48: JMP RoomDraw_4x4 (shared tail).
                self.room_draw_4x4(0x26f6, high_dsto);
                for i in 0..4 {
                    let pos = dsto + i + xy(0, 3) as u16;
                    let tile = self.room_read_bg1(pos) | 0x2000;
                    self.room_write_bg2(pos, tile);
                }
            }

            _ => unreachable!(),
        }
    }

    fn draw_passage(&mut self, kind: DoorKind, side: Direction, position: usize, dst: u16) {
        if kind == DoorKind::PriorityPassage {
            match side {
                North => self.prioritize_passage(side, dst & (0xf07f / 2), 7),
                West => self.prioritize_passage(side, dst & !0x1f, 5),
                _ => {}
            }
        }
        // Interior doors register the reverse face in the upper eight slots first.
        if position >= 6
            && matches!(side, North | West)
            && !(side == North && kind == DoorKind::Warp)
        {
            let saved = self.game_state.dungeon.doors.current_door_index();
            self.game_state
                .dungeon
                .doors
                .set_current_door_index(saved | 0x10);
            let reverse = side.opposite();
            self.draw_face(kind, reverse, reverse.destination(position - 6));
            self.game_state.dungeon.doors.set_current_door_index(saved);
        }
        self.draw_face(kind, side, dst);
    }

    fn draw_face(&mut self, kind: DoorKind, side: Direction, dst: u16) {
        if kind == DoorKind::PriorityPassage {
            match side {
                South => self.prioritize_passage(side, dst + 4 * 64, 7),
                East => self.prioritize_passage(side, dst + 4, 5),
                _ => {}
            }
        }
        let resolved = self.game_state.dungeon.resolve_door(side, kind, dst);
        let lower = kind.is_lower();
        if let Some(resolved) = resolved {
            let facing = resolved.facing(side, lower);
            if facing != resolved {
                self.game_state
                    .dungeon
                    .room_rewrite_last_door_type(facing.code());
            }
            let src = side.sources().get(usize::from(facing.code() / 2)).copied();
            if lower {
                self.draw_split_door(side, kind, usize::from(src.unwrap_or(0)), dst);
            } else if let Some(src) = src {
                self.draw_door_tiles(side, DrawTarget::Current, src, dst);
            }
        }
        if kind == DoorKind::Waterfall {
            self.door_prioritize_cur_door();
        }
    }

    fn draw_door_tiles(&mut self, side: Direction, target: DrawTarget, src: u16, dst: u16) {
        let (offset, width, height) = match side {
            North => (0, 4, 3),
            South => (64, 4, 3),
            West => (0, 3, 4),
            East => (1, 3, 4),
        };
        self.draw_columns(target, usize::from(src), dst + offset, width, height);
    }

    fn draw_split_door(&mut self, side: Direction, kind: DoorKind, src: usize, dsto: u16) {
        match side {
            North => {
                for x in 0..4 {
                    let d = dsto + x;
                    self.room_write_bg2(d, self.tile_word(src, x as usize * 3));
                    self.room_write_bg1(d + 64, self.tile_word(src, x as usize * 3 + 1));
                    self.room_write_bg1(d + 128, self.tile_word(src, x as usize * 3 + 2));
                }
                if kind != DoorKind::Warp {
                    self.prioritize_to_edge(North, dsto);
                }
            }
            South => {
                for x in 0..4 {
                    let d = dsto + x;
                    self.room_write_bg1(d + 64, self.tile_word(src, x as usize * 3));
                    self.room_write_bg1(d + 128, self.tile_word(src, x as usize * 3 + 1));
                    self.room_write_bg2(d + 192, self.tile_word(src, x as usize * 3 + 2));
                }
                self.prioritize_to_edge(South, dsto + xy(0, 4) as u16);
            }
            West => {
                self.draw_columns(DrawTarget::Layer(TileLayer::Bg2), src, dsto, 1, 4);
                self.draw_columns(DrawTarget::Layer(TileLayer::Bg1), src + 8, dsto + 1, 2, 4);
                self.prioritize_to_edge(West, dsto);
            }
            East => {
                self.draw_columns(DrawTarget::Layer(TileLayer::Bg1), src, dsto + 1, 2, 4);
                self.draw_columns(DrawTarget::Layer(TileLayer::Bg2), src + 16, dsto + 3, 1, 4);
                self.prioritize_to_edge(East, dsto + xy(4, 0) as u16);
            }
        }
        self.door_prioritize_cur_door();
    }

    pub(super) fn room_draw_register_exit_door(&mut self, dsto: u16) {
        self.game_state
            .dungeon
            .door_setup
            .append_exit_door_address(dsto * 2);
    }

    /// ROM: `Door_Up_StairMaskLocked`
    pub(super) fn door_up_stair_mask_locked(&mut self, kind: DoorKind, dsto: u16) {
        let door = self.game_state.dungeon.doors.current_door_index() as usize >> 1;
        self.game_state
            .dungeon
            .doors
            .set_door_direction_word(door, 0);
        self.game_state
            .dungeon
            .doors
            .set_door_tilemap_address(door, dsto * 2);
        self.game_state
            .dungeon
            .doors
            .set_door_type_word(door, ((door as u16) << 8) | kind.code() as u16);
        if self
            .game_state
            .dungeon
            .doors
            .opened_doors_including_adjacent()
            & upper_bitmask(door & 7)
            != 0
        {
            let next = self
                .game_state
                .dungeon
                .doors
                .current_door_index()
                .wrapping_add(2);
            self.game_state.dungeon.doors.set_current_door_index(next);
            return;
        }
        if kind.code() < DOOR_TYPE_STAIR_MASK_LOCKED2 {
            self.draw_face(kind, North, dsto);
            return;
        }

        let t = self
            .game_state
            .dungeon
            .resolve_door(North, kind, dsto)
            .expect("stair mask")
            .code() as usize;
        let src = DOOR_TYPE_SRC_UP.get(t >> 1).copied().unwrap_or(0) as usize;
        self.draw_columns(DrawTarget::Layer(TileLayer::Bg1), src, dsto, 4, 3);
        self.door_prioritize_cur_door();
    }

    /// ROM: `RoomDraw_Door_ExplodingWall`
    pub(super) fn room_draw_door_exploding_wall(&mut self, pos_enum: usize) {
        let dsto = DOOR_BLAST_WALL_UP_DESTINATIONS
            .get(pos_enum)
            .copied()
            .unwrap_or(0)
            / 2;
        let door = self.game_state.dungeon.doors.current_door_index() as usize >> 1;
        self.game_state
            .dungeon
            .doors
            .set_door_tilemap_address(door, 2 * (dsto + 10));
        self.game_state
            .dungeon
            .doors
            .set_door_type_word(door, ((door as u16) << 8) | DOOR_TYPE_LG_EXPLOSION as u16);
        if self
            .game_state
            .dungeon
            .doors
            .opened_doors_including_adjacent()
            & upper_bitmask(door & 7)
            == 0
        {
            self.game_state
                .dungeon
                .doors
                .set_door_direction_word(door, 0);
            let next = self
                .game_state
                .dungeon
                .doors
                .current_door_index()
                .wrapping_add(2);
            self.game_state.dungeon.doors.set_current_door_index(next);
            return;
        }

        let slot = usize::from(
            self.game_state.dungeon.header.primary_header_tag() != 0x20
                && self.game_state.dungeon.header.primary_header_tag() != 0x25
                && self.game_state.dungeon.header.primary_header_tag() != 0x28,
        );
        self.game_state.dungeon.header.clear_header_tag(slot);
        self.force_vertical_fullsize_for_blast_wall();
        self.dungeon_room_effects_mut().mark_blast_wall_y_open();
        self.room_draw_exploding_wall_segment(DOOR_TYPE_SRC_DOWN[42] as usize, dsto);
        let next = self
            .game_state
            .dungeon
            .doors
            .current_door_index()
            .wrapping_add(2);
        self.game_state.dungeon.doors.set_current_door_index(next);
        self.game_state
            .dungeon
            .door_setup
            .add_reset_xy_check_flags(0x0200);
        self.room_draw_exploding_wall_segment(
            DOOR_TYPE_SRC_UP[42] as usize,
            dsto + xy(0, 6) as u16,
        );
    }

    /// ROM: `RoomDraw_ExplodingWallSegment`
    pub(super) fn room_draw_exploding_wall_segment(&mut self, mut src: usize, mut dsto: u16) {
        self.room_draw_exploding_wall_column(src, dsto);
        src += 24;
        dsto = dsto.wrapping_add(2);
        let fill = self.tile_word(src, 0);
        self.game_state
            .dungeon
            .room_load
            .set_draw_width_indicator_word(18);
        for x in 0..18u16 {
            for y in 0..6u16 {
                self.room_write_bg2(dsto + x + y * 64, fill);
            }
        }
        self.game_state
            .dungeon
            .room_load
            .set_draw_width_indicator_word(0);
        self.room_draw_exploding_wall_column(src + 2, dsto + 18);
    }

    /// ROM: `RoomDraw_ExplodingWallColumn`
    pub(super) fn room_draw_exploding_wall_column(&mut self, src: usize, dsto: u16) {
        for i in 0..6u16 {
            self.room_write_current(dsto + i * 64, self.tile_word(src, i as usize));
            self.room_write_current(dsto + 1 + i * 64, self.tile_word(src, (i + 6) as usize));
        }
    }

    /// ROM: `RoomDraw_MarkDungeonToggleDoor`
    pub(super) fn room_draw_mark_dungeon_toggle_door(&mut self, dsto: u16) {
        self.dungeon_room_parser_mut()
            .append_toggle_palace_pos(dsto);
    }

    /// ROM: `RoomDraw_MarkLayerToggleDoor`
    pub(super) fn room_draw_mark_layer_toggle_door(&mut self, dsto: u16) {
        self.dungeon_room_parser_mut().append_toggle_floor_pos(dsto);
    }

    fn room_draw_north_curtain_door(&mut self, dsto: u16) {
        let src = self
            .game_state
            .dungeon
            .resolve_door(North, DoorKind::Slashable, dsto)
            .and_then(|kind| North.sources().get(usize::from(kind.code() / 2)))
            .copied()
            .unwrap_or(0x078a);
        self.room_draw_4x4(usize::from(src), dsto);
    }

    fn door_prioritize_cur_door(&mut self) {
        let doors = &mut self.game_state.dungeon.doors;
        let index = usize::from(doors.current_door_index().wrapping_sub(2) / 2);
        if index < 16 {
            doors.set_door_tilemap_address(index, doors.door_tilemap_address(index) | 0x2000);
        }
    }

    // Each run is four tiles wide, perpendicular to the door's travel axis.
    fn prioritize_passage(&mut self, side: Direction, start: u16, length: u16) {
        let (along, across) = match side {
            North | South => (64, 1),
            West | East => (1, 64),
        };
        for step in 0..length {
            for lane in 0..4 {
                let pos = start + along * step + across * lane;
                self.room_write_bg2(pos, self.room_read_bg2(pos) | 0x2000);
            }
        }
    }

    fn prioritize_to_edge(&mut self, side: Direction, dst: u16) {
        let row = (dst >> 6) & 31;
        let column = dst & 31;
        let (start, length) = match side {
            North => (dst & !0x07c0, row),
            South => (dst, 32 - row),
            West => (dst & !31, column),
            East => (dst, 32 - column),
        };
        self.prioritize_passage(side, start, length);
    }

    pub(super) fn room_prioritize_throne_room_door_edge(&mut self) {
        for dsto in [0x0ede, 0x0f1e, 0x0f5e] {
            let tile = self.room_read_bg2(dsto);
            self.room_write_bg2(dsto, tile | 0x2000);
        }
    }

    pub(super) fn get_room_door_info(&self, room: usize) -> Option<&[u8]> {
        let offset = self.asset_u16(5, room) as usize;
        self.asset_raw(3)?.get(offset..)
    }

    pub(super) fn get_room_header_ptr(&self, room: usize) -> Option<&[u8]> {
        self.dungeon_room_header(room)
    }

    fn select_door(&mut self, door: usize) -> Direction {
        let dungeon = &mut self.game_state.dungeon;
        dungeon.doors.set_current_door_index_for_slot(door);
        dungeon.room_load.set_selected_key_door(door);
        Direction::decode(dungeon.doors.door_direction(door))
    }

    fn draw_door_frame(&mut self, side: Direction, door: usize, open_bit: usize, step: u8) {
        let dungeon = &self.game_state.dungeon;
        let kind = DoorKind::decode(dungeon.doors.door_type_and_slot(door) & 0xfe);
        let src = if matches!(step, 0 | 4) {
            let index = dungeon.get_door_graphics_index(door, open_bit);
            side.sources()[usize::from(index / 2)]
        } else {
            let alternate = kind.code() >= 0x42
                || (side == North && matches!(kind, DoorKind::StairMask2 | DoorKind::StairMask3));
            let frame =
                usize::from(step / 2) + 2 * usize::from(alternate) + usize::from(kind.is_shutter());
            side.animation()[frame]
        };
        let dst = dungeon.doors.door_tilemap_address(door) / 2;
        self.draw_door_tiles(side, DrawTarget::Layer(TileLayer::Bg2), src, dst);
    }

    pub(super) fn draw_door_opening_step1(&mut self, door: usize, mut dma_ptr: usize) -> usize {
        let side = self.select_door(door);
        let doors = &self.game_state.dungeon.doors;
        let pos = doors.door_tilemap_address(door);
        let step = doors.door_open_counter_low();
        let lower = (doors.door_type_and_slot(door) & 0xfe) >= 0x42;
        let vertical = if lower { 0x800 } else { 0x500 };
        let horizontal = if lower { 28 } else { 16 };
        let paired = match side {
            North if pos & 0x1fff >= DOOR_POSITION_UP[6] => Some(pos.wrapping_sub(vertical)),
            South if pos & 0x1fff < DOOR_POSITION_DOWN[9] => Some(pos.wrapping_add(vertical)),
            West if pos & 0x7ff >= DOOR_POSITION_LEFT[6] => Some(pos.wrapping_sub(horizontal)),
            East if pos & 0x7ff < DOOR_POSITION_RIGHT[6] => Some(pos.wrapping_add(horizontal)),
            _ => None,
        };
        if let Some(address) = paired {
            self.draw_door_frame(side.opposite(), door ^ 8, door & 7, step);
            dma_ptr = self.dungeon_prep_overlay_dma_next_prep(dma_ptr, address);
            self.dungeon_update()
                .dungeon_load_single_door_attribute(door ^ 8);
        }
        self.draw_door_frame(side, door, door & 7, step);
        dma_ptr
    }

    pub(super) fn draw_shutter_door_steps(&mut self, door: usize) {
        let side = self.select_door(door);
        self.draw_door_frame(
            side,
            door,
            door,
            self.game_state.dungeon.doors.door_open_counter_low(),
        );
    }

    pub(super) fn draw_eye_watch_door(&mut self, door: usize) {
        let side = self.select_door(door);
        self.draw_door_frame(side, door, door, 0);
    }

    /// ROM: `ClearExplodingWallFromTileMap_ClearOnePair`
    pub(super) fn clear_exploding_wall_from_tile_map_clear_one_pair(
        &mut self,
        mut dsto: u16,
        mut src: usize,
    ) {
        for _ in 0..2 {
            for j in 0..12u16 {
                self.room_write_bg2(dsto + j * 64, self.tile_word(src, j as usize));
            }
            dsto = dsto.wrapping_add(1);
            src += 24;
        }
    }

    /// ROM: `Door_BlastWallExploding_Draw`
    pub(super) fn door_blast_wall_exploding_draw(&mut self, dsto: usize) {
        let src = 0x31eausize;
        self.clear_exploding_wall_from_tile_map_clear_one_pair(dsto as u16, src);
        let mut dst = dsto as u16 + 2;
        let fill = self.tile_word(src, 24);
        let count = self
            .game_state
            .dungeon
            .room_effects
            .crush_wall_progress()
            .wrapping_sub(1);
        for _ in 0..count {
            for j in 0..12u16 {
                self.room_write_bg2(dst + j * 64, fill);
            }
            dst = dst.wrapping_add(1);
        }
        self.clear_exploding_wall_from_tile_map_clear_one_pair(dst, src + 50);
    }

    pub(super) fn clear_and_stripe_exploding_wall(&mut self, mut dsto: u16) {
        let mut r6 = 0x80u16;
        let mut r14 = 0u16;
        let mut r10 = self
            .game_state
            .dungeon
            .room_effects
            .crush_wall_progress()
            .wrapping_add(3);
        let mut r2 = 0u16;
        if r10 >= 8 {
            r2 = r10.wrapping_sub(6);
            r14 = 1;
            r10 = 3;
        }
        let door = self.game_state.dungeon.doors.current_door_index() as usize >> 1;
        if self.game_state.dungeon.doors.door_direction(door) & 2 == 0 {
            r6 = r6.wrapping_add(1);
        }

        let mut upload = UVRAM_DATA_DUNGEON;
        loop {
            let mut cols = r10;
            loop {
                let vram_addr = self.dungeon_map_vram_addr_no_swap(dsto);
                self.display_update()
                    .write_vram_upload_absolute_word(upload, vram_addr);
                self.display_update()
                    .write_vram_upload_absolute_word(upload + 2, r6 | 0x0a00);
                for y in 0..5u16 {
                    let tile = self.room_read_bg2(dsto + y * 64);
                    self.display_update()
                        .write_vram_upload_absolute_word(upload + 4 + y as usize * 2, tile);
                }
                self.display_update()
                    .write_vram_upload_absolute_word(upload + 14, vram_addr.wrapping_add(0x04a0));
                self.display_update()
                    .write_vram_upload_absolute_word(upload + 16, r6 | 0x0e00);
                for y in 0..7u16 {
                    let tile = self.room_read_bg2(dsto + (y + 5) * 64);
                    self.display_update()
                        .write_vram_upload_absolute_word(upload + 18 + y as usize * 2, tile);
                }
                dsto = dsto.wrapping_add(1);
                upload += 32;
                cols = cols.wrapping_sub(1);
                if cols == 0 {
                    break;
                }
            }
            if r14 == 0 {
                break;
            }
            r14 = r14.wrapping_sub(1);
            let tab_index = ((r2 >> 1) + if r6 & 1 != 0 { 0 } else { 8 } - 1) as usize;
            dsto = dsto.wrapping_add(
                CLEAR_AND_STRIPE_EXPLODING_WALL_BLAST_WALL_STRIPE_ROW_ADVANCES[tab_index] >> 1,
            );
            r10 = 3;
        }
        self.display_update()
            .write_vram_upload_absolute_word(upload, 0xffff);
    }
}
impl crate::game_state::DungeonState {
    pub(super) fn room_rewrite_last_door_type(&mut self, door_type: u8) {
        let index = (self.doors.current_door_index().wrapping_sub(2) >> 1) as usize;
        if index < 16 {
            self.doors
                .set_door_type_word(index, ((index as u16) << 8) | door_type as u16);
        }
    }

    /// Register the original type before resolving saved open flags. Curtains
    /// and waterfalls own their graphics and skip the standard tile draw.
    fn resolve_door(&mut self, side: Direction, kind: DoorKind, dst: u16) -> Option<DoorKind> {
        let slot = usize::from(self.doors.current_door_index() / 2);
        if slot < 16 {
            self.doors.set_door_direction_word(slot, side as u16);
            self.doors.set_door_tilemap_address(slot, dst * 2);
            self.doors
                .set_door_type_word(slot, ((slot as u16) << 8) | u16::from(kind.code()));
        }
        let bit = slot & 7;
        let opened =
            bit < 4 && self.doors.opened_doors_including_adjacent() & upper_bitmask(bit) != 0;
        let blocked = kind.is_shutter() && self.environment.trapdoors_down() != 0;
        let resolved = if opened && !blocked {
            if !kind.is_shutter()
                && kind.code() >= DOOR_TYPE_INVISIBLE_DOOR
                && !matches!(kind, DoorKind::LowerPassage | DoorKind::Warp)
            {
                self.doors.mark_door_opened(slot);
            }
            kind.opened()
        } else {
            kind
        };
        self.doors
            .set_current_door_index((slot as u16).wrapping_mul(2).wrapping_add(2));
        if matches!(resolved, DoorKind::Slashable | DoorKind::Waterfall) {
            return None;
        }
        if kind == DoorKind::Invisible {
            self.door_setup.set_invisible_door_marker(slot, side as u16);
            self.doors.set_opened_doors_including_adjacent(
                self.doors.opened_doors_including_adjacent() | upper_bitmask(slot),
            );
            return Some(DoorKind::Regular);
        }
        Some(resolved)
    }

    pub(super) fn room_plane_offset(&self) -> u16 {
        if self.room_tilemaps.first_line_pointer_row0() == 0x4000 {
            0x1000
        } else {
            0
        }
    }

    pub(super) fn room_plane_tilemap_bit(&self) -> u16 {
        if self.room_tilemaps.first_line_pointer_row0() == 0x4000 {
            0x2000
        } else {
            0
        }
    }

    pub(super) fn get_door_graphics_index(&self, door: usize, r4_door: usize) -> u8 {
        let mut door_type = self.doors.door_type_and_slot(door) & 0xfe;
        if self.doors.opened_doors_including_adjacent() & upper_bitmask(r4_door) != 0 {
            door_type = DOOR_TYPE_REMAP[door_type as usize >> 1];
        }
        door_type
    }
}

impl crate::zelda_rtl::DungeonUpdate<'_> {
    pub(super) fn draw_completely_open_door(&mut self) {
        let mut i = 0usize;
        let mut attr = TilePair::stair_landing(0);
        while i
            != self
                .state
                .stair_lists
                .stair_list_count(DungeonStairList::InterRoomUpNorth) as usize
        {
            i += 2;
            attr = attr.next_identity();
        }
        while i
            != self
                .state
                .stair_lists
                .stair_list_count(DungeonStairList::WallUpNorthSpiral) as usize
        {
            let pos = self.state.stair_lists.inter_staircase_pos(i >> 1) as usize;
            self.write_attr2(
                pos + xy(1, 0),
                TilePair::repeated(NativeTile::WALL_SPIRAL_STAIR_HEAD),
            );
            self.write_attr2(pos + xy(1, 1), attr);
            self.write_attr2(pos + xy(1, 2), TilePair::repeated(NativeTile::GROUND));
            self.write_attr2(pos + xy(1, 3), TilePair::repeated(NativeTile::GROUND));
            i += 2;
            attr = attr.next_identity();
        }
        while i
            != self
                .state
                .stair_lists
                .stair_list_count(DungeonStairList::WallUpNorthSpiralBg1) as usize
        {
            let pos = self.state.stair_lists.inter_staircase_pos(i >> 1) as usize;
            self.write_attr2(
                pos + xy(1, 0),
                TilePair::repeated(NativeTile::WALL_SPIRAL_STAIR_HEAD_2),
            );
            self.write_attr2(pos + xy(1, 1), attr);
            self.write_attr2(pos + xy(1, 2), TilePair::repeated(NativeTile::GROUND));
            self.write_attr2(pos + xy(1, 3), TilePair::repeated(NativeTile::GROUND));
            i += 2;
            attr = attr.next_identity();
        }
        while i
            != self
                .state
                .stair_lists
                .stair_list_count(DungeonStairList::InterRoomUpNorthStraight)
                as usize
        {
            i += 2;
            attr = attr.next_identity();
        }
        while i
            != self
                .state
                .stair_lists
                .stair_list_count(DungeonStairList::InterRoomUpSouthStraight)
                as usize
        {
            i += 2;
            attr = attr.next_identity();
        }

        attr = attr.descending_stair_sequence();

        while i
            != self
                .state
                .stair_lists
                .stair_list_count(DungeonStairList::InterRoomSouthDown) as usize
        {
            i += 2;
            attr = attr.next_identity();
        }
        while i
            != self
                .state
                .stair_lists
                .stair_list_count(DungeonStairList::WallDownNorthSpiral) as usize
        {
            let pos = self.state.stair_lists.inter_staircase_pos(i >> 1) as usize;
            self.write_attr2(
                pos + xy(1, 0),
                TilePair::repeated(NativeTile::WALL_SPIRAL_STAIR_HEAD),
            );
            self.write_attr2(pos + xy(1, 1), attr);
            self.write_attr2(pos + xy(1, 2), TilePair::repeated(NativeTile::GROUND));
            self.write_attr2(pos + xy(1, 3), TilePair::repeated(NativeTile::GROUND));
            i += 2;
            attr = attr.next_identity();
        }
        while i
            != self
                .state
                .stair_lists
                .stair_list_count(DungeonStairList::WallDownNorthSpiralBg1) as usize
        {
            let pos = self.state.stair_lists.inter_staircase_pos(i >> 1) as usize;
            self.write_attr2(
                pos + xy(1, 0),
                TilePair::repeated(NativeTile::WALL_SPIRAL_STAIR_HEAD_2),
            );
            self.write_attr2(pos + xy(1, 1), attr);
            self.write_attr2(pos + xy(1, 2), TilePair::repeated(NativeTile::GROUND));
            self.write_attr2(pos + xy(1, 3), TilePair::repeated(NativeTile::GROUND));
            i += 2;
            attr = attr.next_identity();
        }
    }
}
