//! Map16/Map32 decompression, bank 02 decompressor, Map16-to-Map8 conversion, and scroll stripe builders.

use super::*;

impl ZeldaState {
    pub(super) fn overworld_map_is_small(&self) -> bool {
        self.asset_u8(
            107,
            self.game_state.world.location.overworld_screen_index() as usize,
        ) != 0
    }

    pub(super) fn overworld_map16_stripe_source_word(&self, source_offset: u16) -> u16 {
        // $82:F3DB/$82:F4A5 use `LDA [$00],Y` with a $7E:2000 base.
        // The 65816 therefore keeps reading contiguous WRAM when the 16-bit
        // source offset passes the nominal $2000-byte BG2 map page. Those
        // adjacent words are intentional inputs to edge stripes; clamping to
        // the typed BG2 page changes the published tilemap.
        read_le_u16(&self.ram, DUNG_BG2 + usize::from(source_offset))
    }

    pub(super) fn overworld_map16_to_map8_word(&self, map8: &[u8], map16: u16, quarter: usize) -> u16 {
        read_word_from_slice(map8, ((map16 as usize) * 4 + quarter) * 2)
    }

    pub(super) fn store_overworld_map16_load_state(&mut self, state: OverworldMap16LoadState) {
        self.set_overworld_map16_load_state(state);
    }

    pub(super) fn store_overworld_prev_map16_load_state(&mut self, state: OverworldMap16LoadState) {
        self.set_overworld_prev_map16_load_state(state);
    }

    pub(super) fn store_overworld_spexit_map16_src_off(&mut self, src_off: u16) {
        self.set_overworld_spexit_map16_src_off(src_off);
    }

    pub(super) fn store_small_overworld_map16_scroll_backup(
        &mut self,
        state: SmallOverworldMap16ScrollBackupState,
    ) {
        self.set_small_overworld_map16_scroll_backup_state(state);
    }

    pub(super) fn overworld_map16_src_off(&self) -> u16 {
        self.game_state.world.overworld.map16.active_load.src_off
    }

    pub(super) fn overworld_map16_dst_off(&self) -> u16 {
        self.game_state.world.overworld.map16.active_load.dst_off
    }

    pub(super) fn overworld_map16_y_unit(&self) -> u16 {
        self.game_state.world.overworld.map16.active_load.y_unit
    }

    pub(super) fn set_overworld_map16_src_off(&mut self, src_off: u16) {
        let mut state = self.game_state.world.overworld.map16.active_load;
        state.src_off = src_off;
        self.store_overworld_map16_load_state(state);
    }

    pub(super) fn set_overworld_map16_dst_off(&mut self, dst_off: u16) {
        let mut state = self.game_state.world.overworld.map16.active_load;
        state.dst_off = dst_off;
        self.store_overworld_map16_load_state(state);
    }

    pub(super) fn set_overworld_map16_y_unit(&mut self, y_unit: u16) {
        let mut state = self.game_state.world.overworld.map16.active_load;
        state.y_unit = y_unit;
        self.store_overworld_map16_load_state(state);
    }

    /// ROM: `BufferAndBuildMap16Stripes_X`
    pub(in crate::zelda_rtl) fn buffer_and_build_map16_stripes_x(&mut self, dst: usize) -> usize {
        let map8 = self.get_map16_to_map8_table();
        for step in 0..164 {
            self.write_overworld_scroll_stripe_step(true, dst, step, &map8);
        }
        dst + 132
    }

    /// ROM: `BufferAndBuildMap16Stripes_Y`
    pub(in crate::zelda_rtl) fn buffer_and_build_map16_stripes_y(&mut self, dst: usize) -> usize {
        let map8 = self.get_map16_to_map8_table();
        for step in 0..162 {
            self.write_overworld_scroll_stripe_step(false, dst, step, &map8);
        }
        dst + 130
    }

    pub(super) fn write_overworld_scroll_stripe_step(&mut self, horizontal: bool, dst: usize, step: u16, map8: &[u8]) {
        let direction = self.screen_transition_direction_bits();
        if step < 32 {
            let (strip_index, stride, rotation) = if horizontal {
                (usize::from((direction >> 1) & 1), 0x80, self.overworld_map16_y_unit())
            } else {
                (1 + usize::from((direction >> 2) & 1), 2, self.overworld_map16_dst_off())
            };
            let pos = self.overworld_map16_src_off()
                .wrapping_sub(OVERWORLD_MAP16_STRIP_BACKTRACK_BY_DIRECTION[strip_index])
                .wrapping_add(step * stride);
            let value = self.overworld_map16_stripe_source_word(pos);
            self.set_overworld_map16_stripe_word(usize::from((rotation + step) & 31), value);
            return;
        }
        let half_steps = if horizontal { 66 } else { 65 };
        assert!(step < 32 + half_steps * 2);
        let half = usize::from((step - 32) / half_steps);
        let operation = usize::from((step - 32) % half_steps);
        let unit = if horizontal { self.overworld_map16_dst_off() } else { self.overworld_map16_y_unit() };
        let (scale, quadrant, span, headers) = if horizontal { (2, 0x400, 33, 2) } else { (64, 0x800, 32, 1) };
        let address = (unit & 15) * scale + if unit >= 16 { quadrant } else { 0 }
            + half as u16 * if horizontal { 0x800 } else { 0x400 };
        let output = dst + half * (if horizontal { 66 } else { 65 });
        if operation < headers {
            self.write_overworld_vram_word(output + operation * span, address + operation as u16);
        } else {
            let tile = (operation - headers) / 4;
            let quarter = (operation - headers) % 4;
            let (asset_quarter, offset) = if horizontal {
                (quarter, [0, 33, 1, 34][quarter])
            } else { ([0, 2, 1, 3][quarter], [0, 32, 1, 33][quarter]) };
            let map16 = self.game_state.world.transient.overworld_map16_stripe_word(half * 16 + tile);
            let value = self.overworld_map16_to_map8_word(map8, map16, asset_quarter);
            self.write_overworld_vram_word(output + 1 + tile * 2 + offset, value);
        }
    }

    /// ROM: `BuildFullStripeDuringTransition_North`
    pub(in crate::zelda_rtl) fn build_full_stripe_during_transition_north(&mut self, dst: usize) -> usize {

        // $02:F2F1..F310: header, child JSR, offsets and return.

        self.write_overworld_vram_word(dst, 0x0080);
        let dst = self.buffer_and_build_map16_stripes_y(dst + 1);
        let src = self.overworld_map16_src_off().wrapping_sub(0x80);
        self.set_overworld_map16_src_off(src);
        let y_unit = self.overworld_map16_y_unit().wrapping_sub(1) & 0x1f;
        self.set_overworld_map16_y_unit(y_unit);
        dst
    }

    /// ROM: `BuildFullStripeDuringTransition_South`
    pub(in crate::zelda_rtl) fn build_full_stripe_during_transition_south(&mut self, dst: usize) -> usize {

        // $02:F325..F344; conversion body belongs to F482/F50A.

        self.write_overworld_vram_word(dst, 0x0080);
        let dst = self.buffer_and_build_map16_stripes_y(dst + 1);
        let src = self.overworld_map16_src_off().wrapping_add(0x80);
        self.set_overworld_map16_src_off(src);
        let y_unit = self.overworld_map16_y_unit().wrapping_add(1) & 0x1f;
        self.set_overworld_map16_y_unit(y_unit);
        dst
    }

    /// ROM: `BuildFullStripeDuringTransition_West`
    pub(in crate::zelda_rtl) fn build_full_stripe_during_transition_west(&mut self, dst: usize) -> usize {

        // $02:F363..F37E; two actual DEC $84 instructions.

        self.write_overworld_vram_word(dst, 0x8040);
        let dst = self.buffer_and_build_map16_stripes_x(dst + 1);
        let src = self.overworld_map16_src_off().wrapping_sub(2);
        self.set_overworld_map16_src_off(src);
        let off = self.overworld_map16_dst_off().wrapping_sub(1) & 0x1f;
        self.set_overworld_map16_dst_off(off);
        dst
    }

    /// ROM: `BuildFullStripeDuringTransition_East`
    pub(in crate::zelda_rtl) fn build_full_stripe_during_transition_east(&mut self, dst: usize) -> usize {

        // $02:F39D..F3B8; two actual INC $84 instructions.

        self.write_overworld_vram_word(dst, 0x8040);
        let dst = self.buffer_and_build_map16_stripes_x(dst + 1);
        let src = self.overworld_map16_src_off().wrapping_add(2);
        self.set_overworld_map16_src_off(src);
        let off = self.overworld_map16_dst_off().wrapping_add(1) & 0x1f;
        self.set_overworld_map16_dst_off(off);
        dst
    }

    pub(in crate::zelda_rtl) fn overworld_transition_scroll_and_load_map(&mut self) {
        let dst = match self.screen_transition_direction_bits() {
            1 => self.build_full_stripe_during_transition_east(0),
            2 => self.build_full_stripe_during_transition_west(0),
            4 => self.build_full_stripe_during_transition_south(0),
            8 => self.build_full_stripe_during_transition_north(0),
            _ => {
                self.set_submodule(0);
                panic!(
                    "overworld_transition_scroll_and_load_map invalid direction {}",
                    self.screen_transition_direction_bits()
                );
            }
        };
        self.write_overworld_vram_word(dst, 0xffff);
        self.write_overworld_vram_word(dst + 1, 0xffff);
        if dst != 0 {
            self.set_pending_nmi_subroutine(3);
        }
    }

    pub(in crate::zelda_rtl) fn create_initial_new_screen_map_to_scroll(&mut self) {
        let dir = self.screen_transition_direction_bits();
        assert!(matches!(dir, 1 | 2 | 4 | 8), "invalid initial scroll direction {dir}");
        let small = self.overworld_map_is_small();
        let map = self.game_state.world.overworld.map16.active_load;
        if small {
            let (src_off, dst_off, y_unit) = match dir {
                8 => (map.src_off.wrapping_sub(0x700), map.dst_off, 10),
                4 => (map.src_off & 0xff, map.dst_off, 24),
                2 => (map.src_off.wrapping_sub(0x20), 8, map.y_unit),
                1 => (map.src_off.wrapping_sub(0x60), 0x18, map.y_unit),
                _ => unreachable!(),
            };
            self.store_small_overworld_map16_scroll_backup(SmallOverworldMap16ScrollBackupState {
                src_off,
                dst_off,
                y_unit,
            });
        }
        let src = match (small, dir) {
            (true, 8) => 0x1390,
            (true, 4) => 0x0790,
            (true, 2) => 0x044e,
            (true, 1) => 0x041e,
            (false, 8) => map.src_off.wrapping_add(0x380),
            (false, 4) => (map.src_off & 0x7f).wrapping_add(0x780),
            (false, 2) => map.src_off.wrapping_add(14),
            (false, 1) => map.src_off.wrapping_sub(0x60).wrapping_add(0x1e),
            _ => unreachable!(),
        };
        self.set_overworld_map16_src_off(src);
        let horizontal = dir < 4;
        let stripes: u16 = if matches!(dir, 1 | 4) { 8 } else { 7 };
        if horizontal {
            if small {
                self.set_overworld_map16_y_unit(0);
            }
            self.set_overworld_map16_dst_off(if dir == 1 { 7 } else { 31 });
        } else {
            if small {
                self.set_overworld_map16_dst_off(0);
            }
            self.set_overworld_map16_y_unit(if dir == 4 { 7 } else { 31 });
        }
        self.set_screen_transition_direction_bits(if horizontal { 2 } else { 8 });
        self.set_pending_nmi_subroutine(3);
        self.write_overworld_vram_word(0, if horizontal { 0x8040 } else { 0x0080 });

        let map8 = self.get_map16_to_map8_table();
        let stripe_steps: u16 = if horizontal { 167 } else { 164 };
        let stores: u16 = if horizontal { 164 } else { 162 };
        let span = if horizontal { 132 } else { 130 };
        for stripe in 0..stripes {
            for within in 0..stores {
                self.write_overworld_scroll_stripe_step(
                    horizontal,
                    1 + usize::from(stripe) * span,
                    within,
                    &map8,
                );
            }
            if horizontal {
                self.set_overworld_map16_src_off(self.overworld_map16_src_off().wrapping_sub(2));
                self.set_overworld_map16_dst_off(
                    self.overworld_map16_dst_off().wrapping_sub(1) & 31,
                );
            } else {
                self.set_overworld_map16_src_off(
                    self.overworld_map16_src_off().wrapping_sub(0x80),
                );
                self.set_overworld_map16_y_unit(
                    self.overworld_map16_y_unit().wrapping_sub(1) & 31,
                );
            }
        }
        let _ = stripe_steps;
        self.write_overworld_vram_word(1 + usize::from(stripes) * span, 0xffff);
        if stripes == 8 {
            if horizontal {
                self.set_overworld_map16_dst_off(
                    self.overworld_map16_dst_off().wrapping_add(9) & 31,
                );
                self.set_overworld_map16_src_off(
                    self.overworld_map16_src_off().wrapping_sub(0x2e),
                );
            } else {
                self.set_overworld_map16_y_unit(
                    self.overworld_map16_y_unit().wrapping_add(9) & 31,
                );
                self.set_overworld_map16_src_off(
                    self.overworld_map16_src_off().wrapping_sub(0xb80),
                );
            }
        }
    }

    pub(super) fn decompress_bank02_into(dst: &mut [u8], src: &[u8]) -> usize {
        let mut written = 0usize;
        let mut src_pos = 0usize;
        loop {
            let mut cmd = src[src_pos];
            src_pos += 1;
            if cmd == 0xff {
                return written;
            }

            let mut len;
            if cmd & 0xe0 != 0xe0 {
                len = (cmd & 0x1f) as usize + 1;
                cmd &= 0xe0;
            } else {
                let len_lo = src[src_pos];
                src_pos += 1;
                len = len_lo as usize + (((cmd & 3) as usize) << 8) + 1;
                cmd = (cmd << 3) & 0xe0;
            }

            if cmd == 0 {
                while len != 0 {
                    dst[written] = src[src_pos];
                    src_pos += 1;
                    written += 1;
                    len -= 1;
                }
            } else if cmd & 0x80 != 0 {
                let hi = src[src_pos] as usize;
                let lo = src[src_pos + 1] as usize;
                src_pos += 2;
                let mut offs = (hi << 8) | lo;
                while len != 0 {
                    dst[written] = dst[offs];
                    written += 1;
                    offs += 1;
                    len -= 1;
                }
            } else if cmd & 0x40 == 0 {
                let value = src[src_pos];
                src_pos += 1;
                while len != 0 {
                    dst[written] = value;
                    written += 1;
                    len -= 1;
                }
            } else if cmd & 0x20 == 0 {
                let lo = src[src_pos];
                let hi = src[src_pos + 1];
                src_pos += 2;
                while len != 0 {
                    dst[written] = lo;
                    written += 1;
                    len -= 1;
                    if len == 0 {
                        break;
                    }
                    dst[written] = hi;
                    written += 1;
                    len -= 1;
                }
            } else {
                let mut value = src[src_pos];
                src_pos += 1;
                while len != 0 {
                    dst[written] = value;
                    written += 1;
                    value = value.wrapping_add(1);
                    len -= 1;
                }
            }
        }
    }

    /// ROM: `Decompress_bank02`
    pub(in crate::zelda_rtl) fn decompress_bank02(&mut self, dst: usize, src: &[u8]) -> i32 {
        Self::decompress_bank02_into(&mut self.ram[dst..], src) as i32
    }

    /// ROM: `Overworld_DecompressAndDrawAllQuadrants`
    pub(in crate::zelda_rtl) fn overworld_decompress_and_draw_all_quadrants(&mut self) {
        let screen = i32::from(self.game_state.world.location.overworld_screen_index());
        for (dst, offset) in [(0x2000, 0), (0x2040, 1), (0x3000, 8), (0x3040, 9)] {
            self.overworld_decompress_and_draw_one_quadrant(dst, screen + offset);
        }
    }

    /// ROM: `Overworld_DecompressAndDrawOneQuadrant`
    pub(in crate::zelda_rtl) fn overworld_decompress_and_draw_one_quadrant(&mut self, dst: usize, screen: i32) {
        self.begin_overworld_quadrant_decode(screen);
        self.draw_overworld_quadrant_definitions(dst, 0, 256);
    }

    pub(in crate::zelda_rtl) fn begin_overworld_quadrant_decode(&mut self, screen: i32) {
        let hibytes = self.get_overworld_hibytes(screen);
        self.decompress_bank02(OVERWORLD_DECOMP_BUFFER, &hibytes);
        self.copy_overworld_map16_scratch_to_source_words_high(256);

        let lobytes = self.get_overworld_lobytes(screen);
        self.decompress_bank02(OVERWORLD_DECOMP_BUFFER, &lobytes);
        self.copy_overworld_map16_scratch_to_source_words_low(256);

        self.set_overworld_map16_decode_last(0xffff);
    }

    pub(in crate::zelda_rtl) fn draw_overworld_quadrant_definitions(
        &mut self,
        dst: usize,
        from_tile: u16,
        to_tile: u16,
    ) {
        assert!(from_tile <= to_tile && to_tile <= 256);
        for tile in from_tile..to_tile {
            let tile = usize::from(tile);
            let input = self
                .overworld_map16_decode()
                .source_word(tile * 2)
                .wrapping_mul(2);
            let tile_dst = dst + (tile / 16) * 256 + (tile % 16) * 4;
            self.overworld_parse_map32_definition(tile_dst, input);
        }
    }

    pub(super) fn fill_map16_decode_block(&mut self, dst: usize, table: &[u8], x: usize) {
        self.fill_overworld_map16_decode_block(dst, table, x);
    }

    /// ROM: `Overworld_ParseMap32Definition`
    pub(in crate::zelda_rtl) fn overworld_parse_map32_definition(&mut self, dst: usize, input: u16) {
        self.prepare_overworld_map32_definition(input);
        let idx = (input & 7) as usize;
        self.write_decoded_overworld_map32_to_bg2_tilemap(dst, idx);
    }

    pub(super) fn prepare_overworld_map32_definition(&mut self, input: u16) {
        let a = input & !7;
        if a != self.overworld_map16_decode().decode_last() {
            self.set_overworld_map16_decode_last(a);
            self.set_overworld_map16_decode_tmp(a >> 1);
            let x = (a >> 1) as usize + (a >> 2) as usize;
            let map0 = self
                .asset_raw(60)
                .expect("Overworld_ParseMap32Definition missing kMap32ToMap16_0 asset")
                .to_vec();
            let map1 = self
                .asset_raw(61)
                .expect("Overworld_ParseMap32Definition missing kMap32ToMap16_1 asset")
                .to_vec();
            let map2 = self
                .asset_raw(62)
                .expect("Overworld_ParseMap32Definition missing kMap32ToMap16_2 asset")
                .to_vec();
            let map3 = self
                .asset_raw(63)
                .expect("Overworld_ParseMap32Definition missing kMap32ToMap16_3 asset")
                .to_vec();
            self.fill_map16_decode_block(MAP16_DECODE_0_OVERWORLD, &map0, x);
            self.fill_map16_decode_block(MAP16_DECODE_1_OVERWORLD, &map1, x);
            self.fill_map16_decode_block(MAP16_DECODE_2_OVERWORLD, &map2, x);
            self.fill_map16_decode_block(MAP16_DECODE_3_OVERWORLD, &map3, x);
        }
    }

    /// ROM: `OverworldLoad_LoadSubOverlayMap32`
    pub(in crate::zelda_rtl) fn overworld_load_load_sub_overlay_map32(&mut self) {
        let si = self.game_state.world.location.overworld_screen_index() as i32;
        self.begin_overworld_quadrant_decode(si);
        self.draw_overworld_quadrant_definitions(0x4000, 0, 256);
    }

    pub(in crate::zelda_rtl) fn map16_to_map8(&mut self, source_page: OverworldMap16SourcePage, r20: i32) {
        let upload_base = r20 as u16;
        let map16_src = self.overworld_map16_src_off().wrapping_add(0x1000);
        self.set_overworld_map16_src_off(map16_src);

        let map8 = self.get_map16_to_map8_table();
        for row in 0..32usize {
            let output = row * 0x100;
            let header = WORD_7F4000_OVERWORLD + row * 4;
            for step in 0..162u16 {
                self.write_overworld_map8_row_step(
                    source_page,
                    upload_base,
                    output,
                    header,
                    step,
                    &map8,
                );
            }
            self.set_overworld_map16_src_off(self.overworld_map16_src_off().wrapping_sub(0x80));
            self.set_overworld_map16_y_unit(self.overworld_map16_y_unit().wrapping_sub(1) & 0x1f);
        }
    }

    pub(super) fn write_overworld_map8_row_step(
        &mut self,
        source_page: OverworldMap16SourcePage,
        upload_base: u16,
        output: usize,
        header: usize,
        step: u16,
        map8: &[u8],
    ) {
        if step < 32 {
            let yr = (self
                .overworld_map16_src_off()
                .wrapping_sub(0x410)
                .wrapping_add(step * 2)
                & 0x1fff) as usize;
            let xr = (usize::from(self.overworld_map16_dst_off()) + usize::from(step)) & 0x1f;
            let value = self
                .overworld_map16_decode()
                .source_page_word(source_page, yr);
            self.set_overworld_map16_stripe_word(xr, value);
            return;
        }
        assert!(step < 162);
        let half = usize::from((step - 32) / 65);
        let operation = usize::from((step - 32) % 65);
        if operation == 0 {
            let y = self.overworld_map16_y_unit();
            let destination = ((y & 15) * 64 + if y >= 16 { 0x800 } else { 0 })
                .wrapping_add(half as u16 * 0x400);
            self.write_vram_upload_absolute_word(header + half * 2, destination | upload_base);
        } else {
            let tile = (operation - 1) / 4;
            let quarter = [0, 2, 1, 3][(operation - 1) % 4];
            let offset = [0, 64, 2, 66][(operation - 1) % 4];
            let map16 = self
                .game_state
                .world
                .transient
                .overworld_map16_stripe_word(half * 16 + tile);
            let value = self.overworld_map16_to_map8_word(map8, map16, quarter);
            self.dungeon_bg2_attributes_mut()
                .import_aliased_map8_word(output + half * 128 + tile * 4 + offset, value);
        }
    }

    pub(in crate::zelda_rtl) fn some_tile_map_change(&mut self) {
        self.overworld_decompress_and_draw_all_quadrants();
        for i in 0..64 {
            self.dungeon_room_tilemaps_mut().set_bg1_tile(i, 0x0dc4);
        }
        self.overworld_handle_overlays_and_bomb_doors();
        self.increment_submodule();
    }

    /// ROM: `Module09_LoadNewMapAndGFX`
    pub(in crate::zelda_rtl) fn module09_load_new_map_and_gfx(&mut self) {
        self.set_overworld_peg_puzzle_progress(0);
        self.some_tile_map_change();
        self.increment_core_update_disable_flag();
        self.create_initial_new_screen_map_to_scroll();
        self.load_new_sprite_gfx_set();
    }

    /// ROM: `Overworld_DrawQuadrantsAndOverlays`
    pub(in crate::zelda_rtl) fn overworld_draw_quadrants_and_overlays(&mut self) {
        self.overworld_decompress_and_draw_all_quadrants();
        self.finish_overworld_draw_quadrants_and_overlays();
    }

    pub(in crate::zelda_rtl) fn finish_overworld_draw_quadrants_and_overlays(&mut self) {
        for i in 0..64 {
            self.dungeon_room_tilemaps_mut().set_bg1_tile(i, 0x0dc4);
        }
        let mut pos = self.game_state.world.region.ow_entrance_value();
        if pos != 0 && pos != 0xffff {
            if pos < 0x8000 {
                self.dungeon_room_tilemaps_mut()
                    .set_bg2_tile_by_byte_pos(pos, 0x0da4);
                self.overworld_memorize_map16_change(pos, 0x0da4);
                self.dungeon_room_tilemaps_mut()
                    .set_bg2_tile_by_byte_pos(pos.wrapping_add(2), 0x0da6);
                self.overworld_memorize_map16_change(pos.wrapping_add(2), 0x0da6);
            } else {
                pos &= 0x1fff;
                self.dungeon_room_tilemaps_mut()
                    .set_bg2_tile_by_byte_pos(pos, 0x0db4);
                self.overworld_memorize_map16_change(pos, 0x0db4);
                self.dungeon_room_tilemaps_mut()
                    .set_bg2_tile_by_byte_pos(pos.wrapping_add(2), 0x0db5);
                self.overworld_memorize_map16_change(pos.wrapping_add(2), 0x0db5);
            }
            self.set_ow_entrance_value(0);
        }
        self.overworld_handle_overlays_and_bomb_doors();
        let screen_byte = self.game_state.world.location.overworld_screen_index() as usize;
        if screen_byte < SECONDARY_OVERLAY_BY_OVERWORLD_SCREEN.len() {}
    }

    /// ROM: `MirrorBonk_RecoverChangedTiles`
    pub(in crate::zelda_rtl) fn mirror_bonk_recover_changed_tiles(&mut self) {
        let count = self.game_state.memorized_tiles.count() >> 1;
        for i in 0..count as usize {
            let memorized_tiles = &self.game_state.memorized_tiles;
            let pos = memorized_tiles.entry_addr(i);
            let value = memorized_tiles.entry_value(i);
            self.dungeon_room_tilemaps_mut()
                .set_bg2_tile_by_byte_pos(pos, value);
        }
    }

    /// ROM: `CheckForNewlyLoadedMapAreas_North`
    pub(in crate::zelda_rtl) fn check_for_newly_loaded_map_areas_north(&mut self, dst: usize) -> usize {
        // $02:F2C8/$F2CF JSR $F2DD; stripe construction is a separate child.


        let src = self.overworld_map16_src_off();
        if (src as i16).wrapping_sub(0x80) < 0 {


            return dst;
        }

        let mut dst = dst;
        if !self.overworld_map_is_small() {

            self.write_overworld_vram_word(dst, 0x0080);
            dst = self.buffer_and_build_map16_stripes_y(dst + 1);
        }

        self.set_overworld_map16_src_off(src.wrapping_sub(0x80));
        let y_unit = self.overworld_map16_y_unit().wrapping_sub(1) & 0x1f;
        self.set_overworld_map16_y_unit(y_unit);

        dst
    }

    /// ROM: `CheckForNewlyLoadedMapAreas_South`
    pub(in crate::zelda_rtl) fn check_for_newly_loaded_map_areas_south(&mut self, dst: usize) -> usize {
        // $02:F2B3/$F2BA JSR $F311; only this caller's executed instructions.


        let src = self.overworld_map16_src_off();
        if src >= 0x1800 {


            return dst;
        }

        let mut dst = dst;
        if !self.overworld_map_is_small() {

            self.write_overworld_vram_word(dst, 0x0080);
            dst = self.buffer_and_build_map16_stripes_y(dst + 1);
        }

        self.set_overworld_map16_src_off(src.wrapping_add(0x80));
        let y_unit = self.overworld_map16_y_unit().wrapping_add(1) & 0x1f;
        self.set_overworld_map16_y_unit(y_unit);

        dst
    }

    /// ROM: `CheckForNewlyLoadedMapAreas_West`
    pub(in crate::zelda_rtl) fn check_for_newly_loaded_map_areas_west(&mut self, dst: usize) -> usize {
        // $02:F2AC JSR $F345, including each executed normalization pass.


        let mut pos = self.overworld_map16_src_off();

        while pos >= 0x80 {

            pos = pos.wrapping_sub(0x80);

        }


        if pos == 0 {


            return dst;
        }

        let mut dst = dst;
        if !self.overworld_map_is_small() {

            self.write_overworld_vram_word(dst, 0x8040);
            dst = self.buffer_and_build_map16_stripes_x(dst + 1);
        }

        let src = self.overworld_map16_src_off().wrapping_sub(2);
        self.set_overworld_map16_src_off(src);
        let off = self.overworld_map16_dst_off().wrapping_sub(1) & 0x1f;
        self.set_overworld_map16_dst_off(off);

        dst
    }

    /// ROM: `CheckForNewlyLoadedMapAreas_East`
    pub(in crate::zelda_rtl) fn check_for_newly_loaded_map_areas_east(&mut self, dst: usize) -> usize {
        // $02:F2A5 JSR $F37F; the $F3B9 stripe child keeps its own cost.


        let mut pos = self.overworld_map16_src_off();

        while pos >= 0x80 {

            pos = pos.wrapping_sub(0x80);

        }


        if pos >= 0x60 {


            return dst;
        }

        let mut dst = dst;
        if !self.overworld_map_is_small() {

            self.write_overworld_vram_word(dst, 0x8040);
            dst = self.buffer_and_build_map16_stripes_x(dst + 1);
        }

        let src = self.overworld_map16_src_off().wrapping_add(2);
        self.set_overworld_map16_src_off(src);
        let off = self.overworld_map16_dst_off().wrapping_add(1) & 0x1f;
        self.set_overworld_map16_dst_off(off);

        dst
    }
}
