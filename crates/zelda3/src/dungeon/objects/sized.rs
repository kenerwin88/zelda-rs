use super::*;

impl ZeldaState {
    pub(in crate::zelda_rtl::dungeon) fn draw_sized_object(
        &mut self,
        id: u8,
        width: u8,
        height: u8,
        dsto: u16,
    ) {
        use SizedObject::*;
        // Most runs encode a 1–16 repeat count in the two dimension fields.
        let positions =
            |stride: u16| (0..size_1to16(width, height)).map(move |i| dsto + i * stride);
        let (kind, src) = SizedObject::decode(id)
            .unwrap_or_else(|| panic!("draw_sized_object unhandled object id {id:#04x}"));
        match kind {
            FullRow2x2 => {
                let count = size_1to15_or(width, height, 32);
                for i in 0..count {
                    self.room_draw_2x2_tiles(src, dsto + i * 2);
                }
            }
            FullRow2x4 => {
                let count = size_1to15_or(width, height, 26);
                for i in 0..count {
                    self.room_data_draw_object_nx4(src, dsto + i * 2, 2);
                }
            }
            Row2x4Both => {
                for dst in positions(2) {
                    self.room_data_draw_object_nx4_both_bgs(src, dst, 2);
                }
            }
            SpacedRow2x4 => {
                for dst in positions(6) {
                    self.room_data_draw_object_nx4(src, dst, 2);
                }
            }
            Row2x2 => {
                for dst in positions(2) {
                    self.room_draw_2x2_tiles(src, dst);
                }
            }
            RisingDiagonal => {
                let count = size_a_to_a_plus_15(width, height, 6);
                let mut dst = dsto;
                for _ in 0..count {
                    self.draw_columns(DrawTarget::Current, src, dst, 1, 5);
                    dst = dst.wrapping_sub(63);
                }
            }
            FallingDiagonal => {
                let count = size_a_to_a_plus_15(width, height, 6);
                let mut dst = dsto;
                for _ in 0..count {
                    self.draw_columns(DrawTarget::Current, src, dst, 1, 5);
                    dst = dst.wrapping_add(65);
                }
            }
            RisingDiagonalBoth => {
                let count = size_a_to_a_plus_15(width, height, 6);
                let mut dst = dsto;
                for _ in 0..count {
                    self.draw_columns(DrawTarget::Both, src, dst, 1, 5);
                    dst = dst.wrapping_sub(63);
                }
            }
            FallingDiagonalBoth => {
                let count = size_a_to_a_plus_15(width, height, 6);
                let mut dst = dsto;
                for _ in 0..count {
                    self.draw_columns(DrawTarget::Both, src, dst, 1, 5);
                    dst = dst.wrapping_add(65);
                }
            }
            CappedRow3 => self.draw_capped_row3(src, width, height, dsto),
            CornerRow => {
                let count = size_a_to_a_plus_15(width, height, 2);
                let preserve_corner = self.room_read_current(dsto) & 0x03ff == 0x00e2;
                if !preserve_corner {
                    self.room_write_current(dsto, self.tile_word(src, 0));
                }
                self.room_object_fill_row_advance(count, src + 2, dsto + 1);
                self.room_write_current(dsto + count + 1, self.tile_word(src, 2));
            }
            EndedRow => {
                let count = size_1to16(width, height);
                let tile = self.room_read_current(dsto) & 0x03ff;
                if !matches!(tile, 0x01db | 0x01a6 | 0x01dd | 0x01fc) {
                    self.room_write_current(dsto, self.tile_word(src, 0));
                }
                self.room_object_fill_row_advance(count, src + 2, dsto + 1);
                self.room_write_current(dsto + count + 1, self.tile_word(src, 2));
            }
            FilledRow => self.draw_filled_row(src, width, height, dsto),
            FramedRow => self.draw_framed_row(src, width, height, dsto),
            Unused => {}
            Row4x4 => {
                for dst in positions(4) {
                    self.room_draw_4x4(src, dst);
                }
            }
            TileRow => {
                let count = size_a_to_a_plus_15(width, height, 4);
                self.room_object_fill_row_width(count, src, dsto);
            }
            SpacedRow4x4 => {
                for dst in positions(6) {
                    self.room_draw_4x4(src, dst);
                }
            }
            StatueRow => {
                for dst in positions(4) {
                    self.room_draw_1x3_rightwards(src, dst, 2);
                }
            }
            WideRow4x3 => {
                for dst in positions(8) {
                    self.room_draw_1x3_rightwards(src, dst, 4);
                }
            }
            PairedRow2x2 => {
                let count = size_1to16(width, height);
                for i in 0..count {
                    let dst = dsto + i * 4;
                    self.room_draw_2x2_tiles(src, dst);
                    self.room_draw_2x2_tiles(src + 8, dst + 6 * 64);
                }
            }
            DistantRow2x2 => {
                for dst in positions(14) {
                    self.room_draw_2x2_tiles(src, dst);
                }
            }
            CappedRow5 => {
                let count = size_1to16(width, height) * 2;
                self.draw_columns(DrawTarget::Current, src, dsto, 1, 5);
                let mut dst = dsto + 1;
                for _ in 0..count {
                    self.draw_columns(DrawTarget::Current, src + 10, dst, 1, 5);
                    dst += 1;
                }
                self.draw_columns(DrawTarget::Current, src + 20, dst, 1, 5);
            }
            EdgedRow3 => self.draw_edged_row3(src, width, height, dsto),
            Row4x2 => {
                let count = size_1to16(width, height);
                self.room_draw_downwards4x2_variable_spacing(4, src, dsto, count);
            }
            Bar => {
                let count = size_1to16(width, height) * 2;
                self.draw_columns(DrawTarget::Current, src, dsto, 1, 3);
                let mut dst = dsto + 1;
                for _ in 0..count {
                    self.draw_columns(DrawTarget::Current, src + 6, dst, 1, 3);
                    dst += 1;
                }
                self.draw_columns(DrawTarget::Current, src + 12, dst, 1, 3);
            }
            Shelf => {
                let count = size_1to16(width, height);
                let mut dst = dsto;
                self.room_data_draw_object_nx4(src, dst, 1);
                dst += 1;
                for _ in 0..count {
                    self.room_data_draw_object_nx4(src + 8, dst, 2);
                    dst += 2;
                }
                self.room_draw_rightward_shelf_end(src + 24, dst);
            }
            ShortTileRow => {
                let count = size_a_to_a_plus_15(width, height, 2);
                self.object_fill_nx1(count, src, dsto);
            }
            PairedBar => self.draw_paired_bar(src, width, height, dsto),
            SpacedRow4x2 => {
                let count = size_1to16(width, height);
                self.room_draw_downwards4x2_variable_spacing(12, src, dsto, count);
            }
            WideBar => {
                let count = size_1to16(width, height) + 1;
                let mut dst = dsto;
                self.room_draw_1x3_rightwards(src, dst, 2);
                dst += 2;
                for _ in 0..count {
                    self.draw_columns(DrawTarget::Current, src + 12, dst, 1, 3);
                    dst += 1;
                }
                self.room_draw_1x3_rightwards(src + 18, dst, 2);
            }
            SpacedRow2x2 => {
                for dst in positions(4) {
                    self.room_draw_2x2_tiles(src, dst);
                }
            }
            LongCornerRow => {
                let count = size_a_to_a_plus_15(width, height, 21);
                let preserve_corner = self.room_read_current(dsto) & 0x03ff == 0x00e2;
                if !preserve_corner {
                    self.room_write_current(dsto, self.tile_word(src, 0));
                }
                self.room_object_fill_row_advance(count, src + 2, dsto + 1);
                self.room_write_current(dsto + count + 1, self.tile_word(src, 2));
            }
            FullColumn2x2 => {
                let count = size_1to15_or(width, height, 32);
                for i in 0..count {
                    self.room_draw_2x2_tiles(src, dsto + i * 64 * 2);
                }
            }
            FullColumn4x2 => {
                let count = size_1to15_or(width, height, 26);
                self.room_draw_downwards4x2_variable_spacing(2 * 64, src, dsto, count);
            }
            Column4x2Both => {
                for dst in positions(2 * 64) {
                    self.object_draw_4x2_both_bgs(src, dst);
                }
            }
            SpacedColumn4x2 => {
                let count = size_1to16(width, height);
                self.room_draw_downwards4x2_variable_spacing(6 * 64, src, dsto, count);
            }
            Column2x2 => {
                for dst in positions(2 * 64) {
                    self.room_draw_2x2_tiles(src, dst);
                }
            }
            CornerColumn => self.draw_corner_column(src, width, height, dsto),
            TileColumn => {
                let count = size_1to16(width, height);
                let tile = self.tile_word(src, 0);
                for i in 0..count {
                    self.room_write_current(dsto + i * 64, tile);
                }
            }
            FilledColumn => self.draw_filled_column(src, width, height, dsto),
            FramedColumn => self.draw_framed_column(src, width, height, dsto),
            Column4x4 => {
                for dst in positions(4 * 64) {
                    self.room_draw_4x4(src, dst);
                }
            }
            PlainColumn => {
                let count = size_a_to_a_plus_15(width, height, 4);
                let tile = self.tile_word(src, 0);
                for i in 0..count {
                    self.room_write_current(dsto + i * 64, tile);
                }
            }
            SpacedColumn4x4 => {
                for dst in positions(6 * 64) {
                    self.room_draw_4x4(src, dst);
                }
            }
            SpacedColumn2x4 => {
                for dst in positions(6 * 64) {
                    self.room_data_draw_object_nx4(src, dst, 2);
                }
            }
            WideColumn3x4 => {
                for dst in positions(8 * 64) {
                    self.room_data_draw_object_nx4(src, dst, 3);
                }
            }
            DistantColumn2x2 => {
                for dst in positions(14 * 64) {
                    self.room_draw_2x2_tiles(src, dst);
                }
            }
            ExtendedColumn => {
                let count = size_1to16(width, height) + 1;
                let tile = self.tile_word(src, 0);
                for i in 0..count {
                    self.room_write_current(dsto + i * 64, tile);
                }
            }
            DistantColumn2x4 => {
                for dst in positions(12 * 64) {
                    self.room_data_draw_object_nx4(src, dst, 2);
                }
            }
            SpacedColumn3x4 => {
                for dst in positions(6 * 64) {
                    self.room_data_draw_object_nx4(src, dst, 3);
                }
            }
            CappedColumn3 => {
                let count = size_1to16(width, height);
                let mut dst = dsto;
                self.object_draw_3x2(src, dst);
                dst = dst.wrapping_add(2 * 64);
                for _ in 1..count {
                    self.object_draw_3x2(src + 12, dst);
                    dst = dst.wrapping_add(2 * 64);
                }
                self.object_draw_3x2(src + 24, dst);
            }
            CappedColumn2 => self.draw_capped_column2(src, width, height, dsto),
            SpacedColumn2x2 => {
                for dst in positions(4 * 64) {
                    self.room_draw_2x2_tiles(src, dst);
                }
            }
            LongCornerColumn => self.draw_long_corner_column(src, width, height, dsto),
            LongTileColumn => {
                let count = size_a_to_a_plus_15(width, height, 8);
                let tile = self.tile_word(src, 0);
                for i in 0..count {
                    self.room_write_current(dsto + i * 64, tile);
                }
            }
            DoubleColumn => {
                let count = size_a_to_a_plus_15(width, height, 2) * 2;
                let mut dst = dsto;
                self.room_write_current(dst, self.tile_word(src, 0));
                self.room_write_current(dst + 1, self.tile_word(src, 1));
                for _ in 0..count {
                    self.room_write_current(dst + 64, self.tile_word(src, 2));
                    self.room_write_current(dst + 65, self.tile_word(src, 3));
                    dst = dst.wrapping_add(64);
                }
            }
            PotColumn => {
                let count = size_1to16(width, height);
                let mut pos = dsto;
                for _ in 0..count {
                    self.room_draw_single_pot(src, pos);
                    pos = pos.wrapping_add(2 * 64);
                }
            }
            HammerPegColumn => {
                let count = size_1to16(width, height);
                let mut pos = dsto;
                for _ in 0..count {
                    self.room_draw_hammer_peg_single(src, pos);
                    pos = pos.wrapping_add(2 * 64);
                }
            }
            TriangleTopLeft => {
                let mut count = size_a_to_a_plus_15(width, height, 4);
                let mut dst = dsto;
                while count != 0 {
                    self.room_object_fill_row_width(count, src, dst);
                    dst = dst.wrapping_add(64);
                    count -= 1;
                }
            }
            TriangleBottomLeft => {
                let count = size_a_to_a_plus_15(width, height, 4);
                for y in 0..count {
                    self.room_object_fill_row_a(y + 1, src, dsto + y * 64);
                }
            }
            TriangleTopRight => {
                let mut count = size_a_to_a_plus_15(width, height, 4);
                let mut dst = dsto;
                while count != 0 {
                    self.room_object_fill_row_width(count, src, dst);
                    dst = dst.wrapping_add(65);
                    count -= 1;
                }
            }
            TriangleBottomRight => {
                let mut count = size_a_to_a_plus_15(width, height, 4);
                let mut dst = dsto;
                while count != 0 {
                    self.room_object_fill_row_width(count, src, dst);
                    dst = dst.wrapping_sub(63);
                    count -= 1;
                }
            }
            Hole => self.object_hole(src, dsto, width, height),
            LongTileRow => {
                let count = size_a_to_a_plus_15(width, height, 8);
                self.object_fill_nx1(count, src, dsto);
            }
            Row2x4 => {
                for dst in positions(2) {
                    self.room_data_draw_object_nx4(src, dst, 2);
                }
            }
            PotRow => {
                let count = size_1to16(width, height);
                let mut pos = dsto;
                for _ in 0..count {
                    self.room_draw_single_pot(src, pos);
                    pos = pos.wrapping_add(2);
                }
            }
            HammerPegRow => {
                let count = size_1to16(width, height);
                let mut pos = dsto;
                for _ in 0..count {
                    self.room_draw_hammer_peg_single(src, pos);
                    pos = pos.wrapping_add(2);
                }
            }
            SolidArea4x4 => {
                let tile = self.tile_word(src, 0);
                for y in 0..=height as u16 {
                    for x in 0..=width as u16 {
                        self.room_fill_rect(dsto + y * 4 * 64 + x * 4, 4, 4, tile);
                    }
                }
            }
            FramedArea => self.draw_framed_area(src, width, height, dsto),
            SolidArea3x3 => {
                let count_x = width as u16 + 1;
                let count_y = height as u16 + 1;
                let tile = self.tile_word(src, 0);
                for y in 0..count_y {
                    for x in 0..count_x {
                        self.room_fill_rect(dsto + y * 3 * 64 + x * 3, 3, 3, tile);
                    }
                }
            }
            FloorTwo => self.draw_floor_two(width, height, dsto),
            FloorBlocks => {
                let count_x = width as u16 + 1;
                let count_y = height as u16 + 1;
                for y in 0..count_y {
                    self.draw_floor_blocks(count_x, src, dsto + y * 4 * 64);
                }
            }
            MovingWallRight => self.room_draw_moving_wall_right(width, height, dsto),
            MovingWallLeft => self.room_draw_moving_wall_left(width, height, dsto),
            WaterFloor => self.draw_water_floor(width, height, dsto),
            WaterRows => self.draw_water_rows(width, height, dsto),
            FloorOne => self.draw_floor_one(width, height, dsto),
            ChestPlatform => self.draw_chest_platform(width, height, dsto),
            Table => self.draw_table(src, width, height, dsto),
            Area2x2 => {
                let count_x = width as u16 + 1;
                let count_y = height as u16 + 1;
                for y in 0..count_y {
                    for x in 0..count_x {
                        self.room_draw_2x2_tiles(src, dsto + y * 2 * 64 + x * 2);
                    }
                }
            }
        }
    }

    fn draw_capped_row3(&mut self, src: usize, width: u8, height: u8, dsto: u16) {
        let mut count = (((width as u16) << 2) | height as u16) * 2 + 1;
        let mut dst = dsto;
        self.room_draw_1x3_rightwards(src, dst, 2);
        dst += 2;
        while count != 0 {
            self.room_draw_1x3_rightwards(src + 6, dst, 1);
            dst += 1;
            count -= 1;
        }
        self.room_draw_1x3_rightwards(src + 12, dst, 1);
    }

    fn draw_filled_row(&mut self, src: usize, width: u8, height: u8, dsto: u16) {
        let count = size_a_to_a_plus_15(width, height, 10);
        let fill = self.tile_word(src, 0);
        let mut dst = dsto;
        if self.room_read_current(dst) & 0x03ff != 0x00e2 {
            self.room_write_current(dst, self.tile_word(src, 1));
            self.room_write_current(dst + 1, self.tile_word(src, 2));
            self.room_write_current(dst + 64, fill);
            self.room_write_current(dst + 65, fill);
            dst += 2;
        }
        for _ in 0..count {
            self.room_write_current(dst, self.tile_word(src, 3));
            self.room_write_current(dst + 64, fill);
            dst += 1;
        }
        self.room_write_current(dst, self.tile_word(src, 4));
        self.room_write_current(dst + 1, self.tile_word(src, 5));
        self.room_write_current(dst + 64, fill);
        self.room_write_current(dst + 65, fill);
    }

    fn draw_framed_row(&mut self, src: usize, width: u8, height: u8, dsto: u16) {
        let count = size_a_to_a_plus_15(width, height, 10);
        let fill = self.tile_word(src, 0);
        let mut dst = dsto;
        if self.room_read_current(dst + 64) & 0x03ff != 0x00e2 {
            self.room_write_current(dst, fill);
            self.room_write_current(dst + 1, fill);
            self.room_write_current(dst + 64, self.tile_word(src, 1));
            self.room_write_current(dst + 65, self.tile_word(src, 2));
            dst += 2;
        }
        for _ in 0..count {
            self.room_write_current(dst, fill);
            self.room_write_current(dst + 64, self.tile_word(src, 3));
            dst += 1;
        }
        self.room_write_current(dst, fill);
        self.room_write_current(dst + 1, fill);
        self.room_write_current(dst + 64, self.tile_word(src, 4));
        self.room_write_current(dst + 65, self.tile_word(src, 5));
    }

    fn draw_edged_row3(&mut self, src: usize, width: u8, height: u8, dsto: u16) {
        let count = size_1to16(width, height) * 2;
        let mut dst = dsto;
        self.room_draw_1x3_rightwards(src, dst, 1);
        dst += 1;
        for _ in 0..count {
            self.room_write_current(dst, self.tile_word(src, 3));
            self.room_write_current(dst + 64, self.tile_word(src, 4));
            self.room_write_current(dst + 128, self.tile_word(src, 5));
            dst += 1;
        }
        self.room_draw_1x3_rightwards(src + 12, dst, 1);
    }

    fn draw_paired_bar(&mut self, src: usize, width: u8, height: u8, dsto: u16) {
        let mut count = size_1to16(width, height);
        let mut dst = dsto;
        self.room_draw_1x3_rightwards(src, dst, 2);
        dst += 2;
        while count > 1 {
            self.room_draw_1x3_rightwards(src + 12, dst, 2);
            dst += 2;
            count -= 1;
        }
        self.room_draw_1x3_rightwards(src + 24, dst, 2);
    }

    fn draw_corner_column(&mut self, src: usize, width: u8, height: u8, dsto: u16) {
        let count = size_a_to_a_plus_15(width, height, 2);
        let preserve_corner = self.room_read_current(dsto) & 0x03ff == 0x00e3;
        if !preserve_corner {
            self.room_write_current(dsto, self.tile_word(src, 0));
        }
        let tile = self.tile_word(src, 1);
        for i in 1..=count {
            self.room_write_current(dsto + i * 64, tile);
        }
        self.room_write_current(dsto + (count + 1) * 64, self.tile_word(src, 2));
    }

    fn draw_filled_column(&mut self, src: usize, width: u8, height: u8, dsto: u16) {
        let count = size_a_to_a_plus_15(width, height, 10);
        let fill = self.tile_word(src, 0);
        let mut dst = dsto;
        if self.room_read_current(dst) & 0x03ff != 0x00e3 {
            self.room_write_current(dst, self.tile_word(src, 1));
            self.room_write_current(dst + 64, self.tile_word(src, 2));
            self.room_write_current(dst + 1, fill);
            self.room_write_current(dst + 65, fill);
            dst += 128;
        }
        for _ in 0..count {
            self.room_write_current(dst, self.tile_word(src, 3));
            self.room_write_current(dst + 1, fill);
            dst += 64;
        }
        self.room_write_current(dst, self.tile_word(src, 4));
        self.room_write_current(dst + 64, self.tile_word(src, 5));
        self.room_write_current(dst + 1, fill);
        self.room_write_current(dst + 65, fill);
    }

    fn draw_framed_column(&mut self, src: usize, width: u8, height: u8, dsto: u16) {
        let count = size_a_to_a_plus_15(width, height, 10);
        let fill = self.tile_word(src, 0);
        let mut dst = dsto;
        if self.room_read_current(dst + 1) & 0x03ff != 0x00e3 {
            self.room_write_current(dst, fill);
            self.room_write_current(dst + 64, fill);
            self.room_write_current(dst + 1, self.tile_word(src, 1));
            self.room_write_current(dst + 65, self.tile_word(src, 2));
            dst += 128;
        }
        for _ in 0..count {
            self.room_write_current(dst, fill);
            self.room_write_current(dst + 1, self.tile_word(src, 3));
            dst += 64;
        }
        self.room_write_current(dst, fill);
        self.room_write_current(dst + 64, fill);
        self.room_write_current(dst + 1, self.tile_word(src, 4));
        self.room_write_current(dst + 65, self.tile_word(src, 5));
    }

    fn draw_capped_column2(&mut self, src: usize, width: u8, height: u8, dsto: u16) {
        let mut count = size_1to16(width, height);
        let mut dst = dsto;
        self.room_draw_2x2_tiles(src, dst);
        dst = dst.wrapping_add(2 * 64);
        let src = src + 8;
        while count != 0 {
            self.room_write_current(dst, self.tile_word(src, 0));
            self.room_write_current(dst + 1, self.tile_word(src, 1));
            dst = dst.wrapping_add(64);
            count -= 1;
        }
        self.room_draw_1x3_rightwards(src + 4, dst, 2);
    }

    fn draw_long_corner_column(&mut self, src: usize, width: u8, height: u8, dsto: u16) {
        let count = size_a_to_a_plus_15(width, height, 21);
        let preserve_corner = self.room_read_current(dsto) & 0x03ff == 0x00e3;
        if !preserve_corner {
            self.room_write_current(dsto, self.tile_word(src, 0));
        }
        let tile = self.tile_word(src, 1);
        for i in 1..=count {
            self.room_write_current(dsto + i * 64, tile);
        }
        self.room_write_current(dsto + (count + 1) * 64, self.tile_word(src, 2));
    }

    fn draw_framed_area(&mut self, src: usize, width: u8, height: u8, dsto: u16) {
        let width = width as u16 + 4;
        let height = height as u16 + 1;
        let mut src = src;
        let mut dst = dsto;
        self.room_draw_1x3_rightwards(src, dst, 3);
        src += 18;
        dst += 3;
        for _ in 0..width {
            self.room_draw_1x3_rightwards(src, dst, 2);
            dst += 2;
        }
        self.room_draw_1x3_rightwards(src + 12, dst, 3);
        src += 30;

        dst = dsto + 3 * 64;
        for _ in 0..height {
            let mut row = dst;
            self.object_draw_3x2(src, row);
            row += 3;
            for _ in 0..width {
                self.room_draw_2x2_tiles(src + 12, row);
                row += 2;
            }
            self.object_draw_3x2(src + 20, row);
            dst += 2 * 64;
        }

        let bottom_start = dst;
        src += 32;
        self.room_draw_1x3_rightwards(src, dst, 3);
        src += 18;
        dst += 3;
        for _ in 0..width {
            self.room_draw_1x3_rightwards(src, dst, 2);
            dst += 2;
        }
        self.room_draw_1x3_rightwards(src + 12, dst, 3);

        self.room_draw_2x2_tiles(
            0x0590,
            bottom_start
                .wrapping_add(width + 2)
                .wrapping_sub((height + 1) * 64),
        );
    }

    fn draw_floor_two(&mut self, width: u8, height: u8, dsto: u16) {
        let count_x = width as u16 + 1;
        let count_y = height as u16 + 1;
        let src = self
            .game_state
            .dungeon
            .room_parser
            .floor_2_filler_tile_source();
        for y in 0..count_y {
            self.draw_floor_blocks(count_x, src, dsto + y * 4 * 64);
        }
    }

    fn draw_water_floor(&mut self, width: u8, height: u8, dsto: u16) {
        let count_x = width as u16 + 2;
        let count_y = height as u16 + 2;
        self.water_hdma_window_mut()
            .set_window_x_radius(count_x << 4);
        self.water_hdma_window_mut()
            .set_window_y_radius(count_y << 4);
        self.water_hdma_window_mut()
            .set_window_y_target((count_y << 4).wrapping_sub(24));
        let hdma0 = ((dsto & 0x003f) << 3)
            .wrapping_add(count_x << 4)
            .wrapping_add(self.game_state.dungeon.room_load.loading_bg_offset_h());
        let hdma1 = ((dsto & 0x0fc0) >> 3)
            .wrapping_add(count_y << 4)
            .wrapping_add(self.game_state.dungeon.room_load.loading_bg_offset_v());
        self.water_hdma_window_mut()
            .set_window_position(hdma0, hdma1);
        if self.game_state.dungeon.savegame_state.savegame_state_bits() & 0x0800 != 0 {
            self.game_state.dungeon.header.clear_header_tag(1);
            self.game_state.dungeon.room_load.clear_bg2_properties();
            self.game_state
                .dungeon
                .stair_lists
                .promote_water_stairs_to_active();
            let water_dsto = dsto
                .wrapping_add((count_x - 1) << 1)
                .wrapping_add((count_y - 1) << 7);
            self.draw_water_thing_bg(water_dsto, 0x1438);
        } else {
            let mut dst = dsto;
            for _ in 0..count_y {
                self.draw_floor_blocks(count_x, 0x0110, dst);
                dst = dst.wrapping_add(4 * 64);
            }
        }
    }

    fn draw_water_rows(&mut self, width: u8, height: u8, dsto: u16) {
        let count_x = width as u16 + 2;
        let count_y = height as u16 + 2;
        self.water_hdma_window_mut()
            .set_window_x_radius((count_x << 4).wrapping_sub(24));
        self.water_hdma_window_mut()
            .set_window_y_target((count_y << 4).wrapping_sub(8));
        self.water_hdma_window_mut()
            .set_window_y_radius((count_y << 4).wrapping_sub(32));
        self.water_hdma_window_mut().set_window_y_radius_alt(0);
        let hdma0 = ((dsto & 0x003f) << 3)
            .wrapping_add(count_x << 4)
            .wrapping_add(self.game_state.dungeon.room_load.loading_bg_offset_h());
        let hdma1 = ((dsto & 0x0fc0) >> 3)
            .wrapping_add(count_y << 4)
            .wrapping_add(self.game_state.dungeon.room_load.loading_bg_offset_v())
            .wrapping_sub(8);
        self.water_hdma_window_mut()
            .set_window_position(hdma0, hdma1);
        if self.game_state.dungeon.savegame_state.savegame_state_bits() & 0x0800 != 0 {
            self.game_state.dungeon.header.clear_header_tag(1);
        } else {
            self.game_state.dungeon.room_load.clear_bg2_properties();
            self.game_state
                .dungeon
                .stair_lists
                .promote_water_stairs_to_active();
        }
        let mut dst = dsto;
        for _ in 0..(count_y * 2 - 1) {
            let row = dst;
            for _ in 0..count_x {
                for y in 0..2 {
                    for x in 0..4 {
                        self.room_write_current(
                            dst + y * 64 + x,
                            self.tile_word(0x0110, (y * 4 + x) as usize),
                        );
                    }
                }
                dst = dst.wrapping_add(4);
            }
            dst = row.wrapping_add(2 * 64);
        }
    }

    fn draw_floor_one(&mut self, width: u8, height: u8, dsto: u16) {
        let count_x = width as u16 + 1;
        let count_y = height as u16 + 1;
        let src = self
            .game_state
            .dungeon
            .room_parser
            .floor_1_filler_tile_source();
        for y in 0..count_y {
            self.draw_floor_blocks(count_x, src, dsto + y * 4 * 64);
        }
    }

    fn draw_chest_platform(&mut self, width: u8, height: u8, dsto: u16) {
        let mut dst = dsto
            | if self
                .game_state
                .dungeon
                .room_tilemaps
                .first_line_pointer_row0()
                == 0x4000
            {
                0x1000
            } else {
                0
            };
        let width = width as u16 + 1;
        let height = height as u16 * 2 + 5;
        for _ in 0..height {
            self.room_draw_chest_platform_row(0x0ab4, dst, width);
            dst += 64;
        }
        self.room_draw_chest_platform_row(0x0ab4 + 2, dst, width);
        dst += 64;
        self.room_draw_chest_platform_row(0x0ab4 + 4, dst, width);
    }

    fn draw_table(&mut self, src: usize, width: u8, height: u8, dsto: u16) {
        let width = width as u16 + 1;
        let height = height as u16 * 2 + 2;
        self.object_table_helper(src, dsto, width);

        for y in 1..height {
            self.object_table_helper(src + 8, dsto + y * 64, width);
        }

        self.object_table_helper(src + 16, dsto + height * 64, width);

        self.object_table_helper(src + 24, dsto + (height + 1) * 64, width);
    }
}
