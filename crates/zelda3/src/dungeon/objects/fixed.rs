use super::*;

impl ZeldaState {
    pub(in crate::zelda_rtl::dungeon) fn draw_fixed_object(&mut self, id: u8, dsto: u16) {
        use FixedObject::*;
        let (kind, src) = FixedObject::decode(id)
            .unwrap_or_else(|| panic!("draw_fixed_object unhandled object id {id:#04x}"));
        match kind {
            Block4x4 => {
                // The subtype-2 table points straight at RoomDraw_4x4 $0197ED, so
                // the `JMP ($0E)` dispatch enters it without a JSR.
                self.room_draw_4x4(src, dsto);
            }
            Block4x4Both => self.room_data_draw_object_nx4_both_bgs(src, dsto, 4),
            Block3x4Both => self.room_data_draw_object_nx4_both_bgs(src, dsto, 3),
            Block4x3Both => self.object_draw_nx3_both_bgs(4, src, dsto),
            Block2x2 => self.room_draw_2x2_tiles(src, dsto),
            Block2x3 => self.room_draw_1x3_rightwards(src, dsto, 2),
            StarSwitch => {
                let plane = self.game_state.dungeon.room_plane_offset();
                self.dungeon_room_parser_mut()
                    .append_star_switch_tile(dsto | plane);
                self.room_draw_2x2_tiles(src, dsto);
            }
            LitTorch => {
                self.dungeon_torch_mut().increment_lit_torches();
                self.room_draw_2x2_tiles(src, dsto);
            }
            Block5x4 => self.object_draw_5x4(src, dsto),
            Block4x3 => self.room_draw_1x3_rightwards(src, dsto, 4),
            Block4x2 => {
                self.game_state
                    .dungeon
                    .room_load
                    .set_draw_width_indicator(1);
                self.room_draw_downwards4x2_variable_spacing(1, src, dsto, 1);
            }
            Block6x3 => self.room_draw_1x3_rightwards(src, dsto, 6),
            InterRoomStairsUp => self.draw_inter_room_stairs_up(src, dsto),
            InterRoomStairsDown => self.draw_inter_room_stairs_down(src, dsto),
            SouthDownStairs => self.draw_south_down_stairs(src, dsto),
            NorthUpStairs => self.draw_north_up_stairs(src, dsto),
            WaterStairs => self.draw_water_stairs(src, dsto),
            WaterLadderSwitch => self.draw_water_ladder_switch(src, dsto),
            WaterLadder => self.draw_water_ladder(src, dsto),
            WaterGate => self.draw_water_gate(src, dsto),
            SpiralUpBg2 => self.draw_spiral_up_bg2(src, dsto),
            SpiralDownBg2 => self.draw_spiral_down_bg2(src, dsto),
            SpiralUpBg1 => self.draw_spiral_up_bg1(src, dsto),
            SpiralDownBg1 => self.draw_spiral_down_bg1(src, dsto),
            MirroredColumns => self.draw_mirrored_columns(src, dsto),
            Block8x7Bg2 => {
                let mut dst = dsto | self.game_state.dungeon.room_plane_offset();
                let mut s = src;
                for _ in 0..8 {
                    for y in 0..7 {
                        self.room_write_bg2(dst + y * 64, self.tile_word(s, y as usize));
                    }
                    dst += 1;
                    s += 14;
                }
            }
        }
    }

    fn draw_inter_room_stairs_up(&mut self, src: usize, dsto: u16) {
        let plane = self.game_state.dungeon.room_plane_offset();
        let next = self
            .game_state
            .dungeon
            .stair_lists
            .append_interroom_staircase(DungeonStairList::InterRoomUpNorth, dsto | plane);
        self.game_state.dungeon.stair_lists.sync_stair_list_counts(
            &[
                DungeonStairList::InterRoomUpNorth,
                DungeonStairList::WallUpNorthSpiral,
                DungeonStairList::WallUpNorthSpiralBg1,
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
        // RoomDraw_InterRoomFatStairsUp $01A455: JMP RoomDraw_4x4.
        self.room_draw_4x4(src, dsto);
    }

    fn draw_inter_room_stairs_down(&mut self, src: usize, dsto: u16) {
        let plane = self.game_state.dungeon.room_plane_offset();
        let next = self
            .game_state
            .dungeon
            .stair_lists
            .append_interroom_staircase(DungeonStairList::InterRoomSouthDown, dsto | plane);
        self.game_state.dungeon.stair_lists.sync_stair_list_counts(
            &[
                DungeonStairList::InterRoomSouthDown,
                DungeonStairList::WallDownNorthSpiral,
                DungeonStairList::WallDownNorthSpiralBg1,
                DungeonStairList::InterRoomDownNorthStraight,
                DungeonStairList::InterRoomDownSouthStraight,
            ],
            next,
        );
        // RoomDraw_InterRoomFatStairsDown_A/_B $01A483/$01A4B1: JMP RoomDraw_4x4.
        self.room_draw_4x4(src, dsto);
    }

    fn draw_south_down_stairs(&mut self, src: usize, dsto: u16) {
        let next = self
            .game_state
            .dungeon
            .stair_lists
            .append_bg1_stair_table_position(DungeonStairList::InRoomSouthDown, dsto);
        self.game_state.dungeon.stair_lists.sync_stair_list_counts(
            &[
                DungeonStairList::WaterLadders,
                DungeonStairList::WaterSideStepSwitch,
            ],
            next,
        );
        self.room_data_draw_object_nx4_both_bgs(src, dsto, 4);
    }

    fn draw_north_up_stairs(&mut self, src: usize, dsto: u16) {
        let next = self
            .game_state
            .dungeon
            .stair_lists
            .append_bg1_stair_table_position(DungeonStairList::InterPseudoUpNorth, dsto);
        self.game_state.dungeon.stair_lists.sync_stair_list_counts(
            &[
                DungeonStairList::WaterLadders,
                DungeonStairList::WaterSideStepSwitch,
            ],
            next,
        );
        self.room_draw_4x4(src, dsto); // RoomDraw_AutoStairs_North_MergedLayer_A $01A2DC: JMP RoomDraw_4x4
    }

    fn draw_water_stairs(&mut self, src: usize, dsto: u16) {
        let room = self.game_state.world.location.dungeon_room() as usize;
        if self.game_state.dungeon.header.header_tag(1) == 27
            && self.saved_room_flags(room) & 0x0100 == 0
        {
            self.game_state.dungeon.room_load.clear_bg2_properties();
            let next = self
                .game_state
                .dungeon
                .stair_lists
                .append_bg1_stair_table_position(DungeonStairList::InterPseudoUpNorth, dsto);
            self.game_state.dungeon.stair_lists.sync_stair_list_counts(
                &[
                    DungeonStairList::WaterLadders,
                    DungeonStairList::WaterSideStepSwitch,
                ],
                next,
            );
            // RoomDraw_AutoStairs_North_MergedLayer_B $01A309: JMP RoomDraw_4x4.
            self.room_draw_4x4(src, dsto);
        } else {
            let next = self
                .game_state
                .dungeon
                .stair_lists
                .append_bg1_stair_table_position(DungeonStairList::InRoomUpNorthWater, dsto);
            self.game_state
                .dungeon
                .stair_lists
                .set_stair_list_count(DungeonStairList::ActivatedWaterLadders, next);
            // RoomDraw_AutoStairs_North_MergedLayer_B $01A309: JMP RoomDraw_4x4.
            self.room_draw_4x4(src, dsto);
        }
    }

    fn draw_water_ladder_switch(&mut self, src: usize, dsto: u16) {
        let room = self.game_state.world.location.dungeon_room() as usize;
        if self.game_state.dungeon.header.header_tag(1) == 27
            && self.saved_room_flags(room) & 0x0100 == 0
        {
            let next = self
                .game_state
                .dungeon
                .stair_lists
                .append_bg1_stair_table_position(DungeonStairList::WaterLadders, dsto);
            self.game_state
                .dungeon
                .stair_lists
                .set_stair_list_count(DungeonStairList::WaterSideStepSwitch, next);
            self.object_draw_4x2_both_bgs(src, dsto);
        } else {
            self.game_state
                .dungeon
                .stair_lists
                .append_bg1_stair_table_position(DungeonStairList::ActivatedWaterLadders, dsto);
            self.game_state
                .dungeon
                .room_load
                .set_draw_width_indicator(1);
            self.room_draw_downwards4x2_variable_spacing(1, src, dsto, 1);
        }
    }

    fn draw_water_ladder(&mut self, src: usize, dsto: u16) {
        let next = self
            .game_state
            .dungeon
            .stair_lists
            .append_bg1_stair_table_position(DungeonStairList::WaterLadders, dsto);
        self.game_state
            .dungeon
            .stair_lists
            .set_stair_list_count(DungeonStairList::WaterSideStepSwitch, next);
        self.object_draw_4x2_both_bgs(src, dsto);
    }

    fn draw_water_gate(&mut self, src: usize, dsto: u16) {
        if self.game_state.dungeon.savegame_state.savegame_state_bits() & 0x0800 == 0 {
            self.room_data_draw_object_nx4(src, dsto, 10);
            self.water_hdma_window_mut().set_watergate_pointer(0x0f);
            self.water_hdma_window_mut()
                .set_watergate_tilemap_pos_x2(dsto * 2);
        } else {
            self.room_data_draw_object_nx4(0x13e8, dsto, 10);
            let load_ptr = self.game_state.dungeon.door_setup.active_room_load_ptr();
            let load_ptr_offs = self.game_state.dungeon.room_load.load_ptr_offset();
            let load_ptr_bank = self
                .game_state
                .dungeon
                .door_setup
                .active_room_load_ptr_bank();
            self.room_tag_operate_water_flooring();
            self.game_state
                .dungeon
                .door_setup
                .set_active_room_load_ptr_bank(load_ptr_bank);
            self.game_state
                .dungeon
                .room_load
                .set_load_ptr_offset(load_ptr_offs);
            self.game_state
                .dungeon
                .door_setup
                .set_active_room_load_ptr(load_ptr);
        }
    }

    fn draw_spiral_up_bg2(&mut self, src: usize, dsto: u16) {
        let plane = self.game_state.dungeon.room_plane_offset();
        // $01:A4B4..A4F4: actual plane branch and list stores.

        let next = self
            .game_state
            .dungeon
            .stair_lists
            .append_interroom_staircase(
                DungeonStairList::WallUpNorthSpiral,
                dsto.wrapping_sub(0x40) | plane,
            );
        self.game_state.dungeon.stair_lists.sync_stair_list_counts(
            &[
                DungeonStairList::WallUpNorthSpiral,
                DungeonStairList::WallUpNorthSpiralBg1,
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

        self.room_draw_1x3_rightwards(src, dsto, 4);

        let left = self.room_read_bg2(dsto.wrapping_sub(1)) | 0x2000;
        self.room_write_bg2(dsto.wrapping_sub(1), left);
        let right = self.room_read_bg2(dsto + 4) | 0x2000;
        self.room_write_bg2(dsto + 4, right);
    }

    fn draw_spiral_down_bg2(&mut self, src: usize, dsto: u16) {
        let plane = self.game_state.dungeon.room_plane_offset();
        let next = self
            .game_state
            .dungeon
            .stair_lists
            .append_interroom_staircase(
                DungeonStairList::WallDownNorthSpiral,
                dsto.wrapping_sub(0x40) | plane,
            );
        self.game_state.dungeon.stair_lists.sync_stair_list_counts(
            &[
                DungeonStairList::WallDownNorthSpiral,
                DungeonStairList::WallDownNorthSpiralBg1,
                DungeonStairList::InterRoomDownNorthStraight,
                DungeonStairList::InterRoomDownSouthStraight,
            ],
            next,
        );
        self.room_draw_1x3_rightwards(src, dsto, 4);
        let left = self.room_read_bg2(dsto.wrapping_sub(1)) | 0x2000;
        self.room_write_bg2(dsto.wrapping_sub(1), left);
        let right = self.room_read_bg2(dsto + 4) | 0x2000;
        self.room_write_bg2(dsto + 4, right);
    }

    fn draw_spiral_up_bg1(&mut self, src: usize, dsto: u16) {
        let plane = self.game_state.dungeon.room_plane_offset();
        let next = self
            .game_state
            .dungeon
            .stair_lists
            .append_interroom_staircase(
                DungeonStairList::WallUpNorthSpiralBg1,
                dsto.wrapping_sub(0x40) | plane,
            );
        self.game_state.dungeon.stair_lists.sync_stair_list_counts(
            &[
                DungeonStairList::WallUpNorthSpiralBg1,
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
        self.room_draw_1x3_rightwards(src, dsto, 4);
        let left = self.room_read_bg1(dsto.wrapping_sub(1)) | 0x2000;
        self.room_write_bg1(dsto.wrapping_sub(1), left);
        let right = self.room_read_bg1(dsto + 4) | 0x2000;
        self.room_write_bg1(dsto + 4, right);
    }

    fn draw_spiral_down_bg1(&mut self, src: usize, dsto: u16) {
        let plane = self.game_state.dungeon.room_plane_offset();
        // $01:A584..A5D1: plane branch, list stores, child, edge flags.

        let next = self
            .game_state
            .dungeon
            .stair_lists
            .append_interroom_staircase(
                DungeonStairList::WallDownNorthSpiralBg1,
                dsto.wrapping_sub(0x40) | plane,
            );
        self.game_state.dungeon.stair_lists.sync_stair_list_counts(
            &[
                DungeonStairList::WallDownNorthSpiralBg1,
                DungeonStairList::InterRoomDownNorthStraight,
                DungeonStairList::InterRoomDownSouthStraight,
            ],
            next,
        );
        self.room_draw_1x3_rightwards(src, dsto, 4);

        let left = self.room_read_bg1(dsto.wrapping_sub(1)) | 0x2000;
        self.room_write_bg1(dsto.wrapping_sub(1), left);
        let right = self.room_read_bg1(dsto + 4) | 0x2000;
        self.room_write_bg1(dsto + 4, right);
    }

    fn draw_mirrored_columns(&mut self, src: usize, dsto: u16) {
        let mut dst = dsto;
        let mut s = src;
        for _ in 0..6 {
            let tile0 = self.tile_word(s, 0);
            let tile6 = self.tile_word(s, 6);
            for x in [0, 4, 8, 14, 18, 22] {
                self.room_write_bg2(dst + x, tile0);
            }
            for x in [1, 5, 9, 15, 19, 23] {
                self.room_write_bg2(dst + x, tile0 | 0x4000);
            }
            for x in [2, 6, 16, 20] {
                self.room_write_bg2(dst + x, tile6);
            }
            for x in [3, 7, 17, 21] {
                self.room_write_bg2(dst + x, tile6 | 0x4000);
            }
            dst += 64;
            s += 2;
        }
        self.room_draw_1x3_rightwards(src + 24, dsto + 10, 4);
    }
}
