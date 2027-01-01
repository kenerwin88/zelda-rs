use super::*;
use crate::game_state::ObjectRecord;

impl ZeldaState {
    pub(in crate::zelda_rtl::dungeon) fn draw_extended_object(&mut self, id: u8, dsto: u16) {
        use ExtendedObject::*;
        let (kind, src) = ExtendedObject::decode(id)
            .unwrap_or_else(|| panic!("draw_extended_object unhandled object id {id:#04x}"));
        match kind {
            WaterBarrier => self.draw_water_barrier(src, dsto),
            WaterBarrierFive => self.room_draw_water_holding_object(5, src, dsto),
            WaterBarrierSeven => self.room_draw_water_holding_object(7, src, dsto),
            SomariaCheck => {
                self.dungeon_environment_mut()
                    .increment_somaria_block_bg_check_flag();
                self.room_write_current(dsto, self.tile_word(src, 0));
            }
            SingleTile => self.room_write_current(dsto, self.tile_word(src, 0)),
            PrisonCell => self.room_draw_prison_cell(dsto),
            Block2x2 => self.room_draw_2x2_tiles(src, dsto),
            ConditionalPosts => self.draw_conditional_posts(src, dsto),
            Block4x3 => self.room_draw_1x3_rightwards(src, dsto, 4),
            ConditionalDecor => {
                if self.game_state.dungeon.savegame_state.savegame_state_bits() & 0x8000 == 0 {
                    self.room_draw_some_big_decors(10, src, dsto);
                }
            }
            HammerPeg => self.room_draw_hammer_peg_single(src, dsto),
            CellLock => self.room_draw_cell_lock(dsto),
            Chest => self.room_draw_chest(dsto),
            StairsOne => {
                self.game_state
                    .dungeon
                    .stair_lists
                    .append_stair_table_position(DungeonStairList::Stairs1, dsto);
                self.room_data_draw_object_nx4_both_bgs(src, dsto, 4);
            }
            StairsTwo => {
                // $01:A31C..A369: list append and four inline dual-plane columns.

                self.game_state
                    .dungeon
                    .stair_lists
                    .append_stair_table_position(DungeonStairList::Stairs2, dsto);
                self.room_data_draw_object_nx4_both_bgs(src, dsto, 4);
            }
            WetStairs => {
                self.game_state
                    .dungeon
                    .stair_lists
                    .append_stair_table_position(DungeonStairList::WetStairs, dsto);
                // RoomDraw_AutoStairs_South_MultiLayer_C $01A37D: JMP RoomDraw_4x4.
                self.room_draw_4x4(src, dsto);
            }
            StraightUpNorth => self.draw_straight_up_north(src, dsto),
            StraightDownNorth => self.draw_straight_down_north(src, dsto),
            StraightUpSouth => self.draw_straight_up_south(src, dsto),
            StraightDownSouth => self.draw_straight_down_south(src, dsto),
            LowerDoorUpNorth => self.room_draw_lower_door_stairs_up(src, dsto, true),
            LowerDoorUpSouth => self.room_draw_lower_door_stairs_up(src, dsto, false),
            LowerDoorDownNorth => self.room_draw_lower_door_stairs_down(src, dsto, true),
            LowerDoorDownSouth => self.room_draw_lower_door_stairs_down(src, dsto, false),
            LampCones => {
                self.room_draw_single_lamp_cone(0x0514, 0x16dc);

                self.room_draw_single_lamp_cone(0x0554, 0x17f6);

                self.room_draw_single_lamp_cone(0x1514, 0x1914);

                self.room_draw_single_lamp_cone(0x1554, 0x1a2a);
            }
            LiftableBlock => self.draw_big_gray_segment(ObjectRecord::liftable(0), src, dsto),
            BigRock => self.draw_big_rock(dsto),
            AgahnimAltar => self.room_draw_agahnim_altar(dsto),
            AgahnimWindows => self.room_draw_agahnims_windows(dsto),
            Pot => self.room_draw_single_pot(src, dsto),
            LiftableBlockAlt => self.draw_big_gray_segment(ObjectRecord::liftable(2), src, dsto),
            BigChest => self.draw_big_chest(dsto),
            ConditionalWetStairs => self.draw_conditional_wet_stairs(src, dsto),
            StackedDecor => {
                self.room_draw_1x3_rightwards(src, dsto, 4);
                self.room_draw_1x3_rightwards(src + 24, dsto + 3 * 64, 4);
            }
            Block6x4 => self.room_data_draw_object_nx4(src, dsto, 6),
            BombableFloor => self.room_draw_bombable_floor(dsto),
            Block4x4 => self.room_draw_4x4(src, dsto),
            Block8x3 => self.room_draw_1x3_rightwards(src, dsto, 8),
            DecorSix => self.room_draw_some_big_decors(6, src, dsto),
            Block6x3 => self.room_draw_1x3_rightwards(src, dsto, 6),
            FortuneTellerRoom => self.room_draw_fortune_teller_room(dsto),
            Decor3x5 => self.draw_decor3x5(src, dsto),
            WaterBarrierTwo => self.room_draw_water_holding_object(2, src, dsto),
            Block3x6 => {
                self.room_draw_1x3_rightwards(src, dsto, 3);
                self.room_draw_1x3_rightwards(src + 18, dsto + 3 * 64, 3);
            }
            LargeBg1Decor => self.draw_large_bg1_decor(dsto),
            SolidWallDecor => self.room_data_draw_object_nx4(src, dsto, 3),
            LightBeam => {
                self.room_draw_4x4(src, dsto);
                self.room_draw_4x4(0x2376, dsto + 2 * 64);
                // RoomDraw_LightBeamOnFloor $01A7D0: the third 4x4 is a JMP.
                self.room_draw_4x4(0x2396, dsto + 6 * 64);
            }
            ConditionalBlock8x8 => {
                if self.saved_room_flags(101) & 0x0100 != 0 {
                    self.object_draw8x8(src, dsto);
                }
            }
            ConditionalLargeDecor => {
                if self.game_state.dungeon.savegame_state.savegame_state_bits() & 0x8000 == 0 {
                    self.room_draw_some_big_decors(10, src, dsto);
                }
            }
            FloorChunks => self.room_draw_floor_chunks(
                self.game_state
                    .dungeon
                    .room_tilemaps
                    .first_line_pointer_row0() as usize,
                0x00e0,
            ),
            Block8x8 => self.object_draw8x8(src, dsto),
            StackedBlocks => {
                self.room_draw_4x4(src, dsto);
                self.room_draw_4x4(src + 32, dsto.wrapping_sub(2).wrapping_add(4 * 64));
                // RoomDraw_GanonTriforceFloorDecor $01A806: the third 4x4 is a JMP.
                self.room_draw_4x4(src + 32, dsto + 2 + 4 * 64);
            }
            VitreousGoo => {
                // RoomDraw_VitreousGooDamage $01A809: LDA #5, JSR
                // RoomDraw_A_Many32x32Blocks (one scoped call of five blocks),
                // then LDA #5, JMP RoomDraw_A_Many32x32Blocks (the body only).
                self.draw_floor_blocks(5, src, dsto);
                self.draw_floor_blocks(5, src, dsto + 4 * 64);
            }
        }
    }

    fn draw_water_barrier(&mut self, src: usize, dsto: u16) {
        if self.game_state.dungeon.header.header_tag(1) == 27 {
            let room = self.game_state.world.location.dungeon_room() as usize;
            if self.saved_room_flags(room) & 0x0100 != 0 {
                self.room_draw_water_holding_object(5, 0x162c, dsto);
                return;
            }
        } else if self.game_state.dungeon.header.header_tag(1) == 25
            && self.game_state.dungeon.savegame_state.savegame_state_bits() & 0x0800 != 0
        {
            self.room_draw_water_holding_object(5, 0x162c, dsto);
            return;
        }
        self.game_state
            .dungeon
            .room_items
            .set_replacement_tile_source_x2(dsto * 2);
        self.room_draw_water_holding_object(3, src, dsto);
    }

    fn draw_conditional_posts(&mut self, src: usize, dsto: u16) {
        if self.game_state.dungeon.savegame_state.savegame_state_bits() & 0x1000 == 0 {
            let dst = dsto | self.game_state.dungeon.room_plane_offset();

            for i in 0..3 {
                let col = i * 2;
                self.room_write_bg2(dst + col, self.tile_word(src, 0));
                self.room_write_bg2(dst + col + 3 * 64, self.tile_word(src, 0));
                self.room_write_bg2(dst + col + 6 * 64, self.tile_word(src, 0));
                self.room_write_bg2(dst + col + 64, self.tile_word(src, 1));
                self.room_write_bg2(dst + col + 4 * 64, self.tile_word(src, 1));
                self.room_write_bg2(dst + col + 7 * 64, self.tile_word(src, 1));
            }
        }
    }

    fn draw_straight_up_north(&mut self, src: usize, dsto: u16) {
        let next = self
            .game_state
            .dungeon
            .stair_lists
            .append_interroom_staircase(DungeonStairList::InterRoomUpNorthStraight, dsto);
        self.game_state.dungeon.stair_lists.sync_stair_list_counts(
            &[
                DungeonStairList::InterRoomUpNorthStraight,
                DungeonStairList::InterRoomUpSouthStraight,
                DungeonStairList::InterRoomSouthDown,
                DungeonStairList::WallDownNorthSpiral,
                DungeonStairList::WallDownNorthSpiralBg1,
                DungeonStairList::InterRoomDownNorthStraight,
                DungeonStairList::InterRoomDownSouthStraight,
            ],
            next,
        );
        self.room_draw_4x4(src, dsto);
    }

    fn draw_straight_down_north(&mut self, src: usize, dsto: u16) {
        let next = self
            .game_state
            .dungeon
            .stair_lists
            .append_interroom_staircase(DungeonStairList::InterRoomDownNorthStraight, dsto);
        self.game_state.dungeon.stair_lists.sync_stair_list_counts(
            &[
                DungeonStairList::InterRoomDownNorthStraight,
                DungeonStairList::InterRoomDownSouthStraight,
            ],
            next,
        );
        self.room_draw_4x4(src, dsto);
    }

    fn draw_straight_up_south(&mut self, src: usize, dsto: u16) {
        let next = self
            .game_state
            .dungeon
            .stair_lists
            .append_interroom_staircase(DungeonStairList::InterRoomUpSouthStraight, dsto);
        self.game_state.dungeon.stair_lists.sync_stair_list_counts(
            &[
                DungeonStairList::InterRoomUpSouthStraight,
                DungeonStairList::InterRoomSouthDown,
                DungeonStairList::WallDownNorthSpiral,
                DungeonStairList::WallDownNorthSpiralBg1,
                DungeonStairList::InterRoomDownNorthStraight,
                DungeonStairList::InterRoomDownSouthStraight,
            ],
            next,
        );
        self.room_draw_4x4(src, dsto);
    }

    fn draw_straight_down_south(&mut self, src: usize, dsto: u16) {
        let next = self
            .game_state
            .dungeon
            .stair_lists
            .append_interroom_staircase(DungeonStairList::InterRoomDownSouthStraight, dsto);
        self.game_state
            .dungeon
            .stair_lists
            .set_stair_list_count(DungeonStairList::InterRoomDownSouthStraight, next);
        self.room_draw_4x4(src, dsto);
    }

    fn draw_big_rock(&mut self, dsto: u16) {
        self.draw_big_gray_segment(ObjectRecord::big_rock_segment(0), 0x0e62, dsto);
        self.draw_big_gray_segment(
            ObjectRecord::big_rock_segment(1),
            0x0e6a,
            dsto + xy(2, 0) as u16,
        );
        self.draw_big_gray_segment(
            ObjectRecord::big_rock_segment(2),
            0x0e72,
            dsto + xy(0, 2) as u16,
        );
        self.draw_big_gray_segment(
            ObjectRecord::big_rock_segment(3),
            0x0e7a,
            dsto + xy(2, 2) as u16,
        );
    }

    fn draw_big_chest(&mut self, dsto: u16) {
        let loc = (dsto * 2) | 0x8000 | self.game_state.dungeon.room_plane_tilemap_bit();
        let chest = self
            .game_state
            .dungeon
            .room_items
            .append_chest_location_and_sync_big_key_count(loc);
        if chest < DUNGEON_CHEST_OPEN_MASKS.len()
            && self.game_state.dungeon.savegame_state.savegame_state_bits()
                & DUNGEON_CHEST_OPEN_MASKS[chest]
                != 0
        {
            self.game_state
                .dungeon
                .room_items
                .clear_chest_location(chest);
            self.room_draw_1x3_rightwards(0x14c4, dsto, 4);
        } else {
            self.room_draw_1x3_rightwards(0x14ac, dsto, 4);
        }
    }

    fn draw_conditional_wet_stairs(&mut self, src: usize, dsto: u16) {
        if self.game_state.dungeon.header.header_tag(1) == 27 {
            let room = self.game_state.world.location.dungeon_room() as usize;
            if self.saved_room_flags(room) & 0x0100 == 0 {
                self.game_state.dungeon.room_load.clear_bg2_properties();
                self.game_state
                    .dungeon
                    .stair_lists
                    .append_stair_table_position(DungeonStairList::WetStairs, dsto);
            } else {
                self.set_color_window_selection(2);
                self.set_color_math_control(0x62);
                self.game_state
                    .dungeon
                    .stair_lists
                    .append_stair_table_position(DungeonStairList::InRoomUpSouthWater, dsto);
            }
        } else {
            self.game_state
                .dungeon
                .stair_lists
                .append_stair_table_position(DungeonStairList::InRoomUpSouthWater, dsto);
        }
        // RoomDraw_AutoStairs_South_MergedLayer $01A3AB: JMP RoomDraw_4x4.
        self.room_draw_4x4(src, dsto);
    }

    fn draw_decor3x5(&mut self, src: usize, dsto: u16) {
        // $01:A194..A1D0: three direct rows between top and bottom.

        for x in 0..3 {
            self.room_write_current(dsto + x, self.tile_word(src, x as usize));
        }
        for y in 1..=3 {
            for x in 0..3 {
                self.room_write_current(dsto + y * 64 + x, self.tile_word(src, (3 + x) as usize));
            }
        }

        for x in 0..3 {
            self.room_write_current(dsto + x + 4 * 64, self.tile_word(src, (6 + x) as usize));
        }
    }

    fn draw_large_bg1_decor(&mut self, dsto: u16) {
        let mut dst = dsto;
        let mut s = 0x20f6;
        for _ in 0..22 {
            for y in 0..11 {
                self.room_write_bg1(dst + y * 64, self.tile_word(s, y as usize));
            }
            dst += 1;
            s += 22;
        }
        dst -= 22;
        s = 0x22da;
        for i in 0..3 {
            self.room_write_bg1(dst + 9 + 11 * 64, self.tile_word(s, i));
            self.room_write_bg1(dst + 9 + 12 * 64, self.tile_word(s, i + 3));
            dst += 1;
        }
    }
}
