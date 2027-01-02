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
        read_le_u16(&self.ram, DUNG_BG2 + usize::from(source_offset))
    }

    /// Map8 tile words in asset order, including palette and flip flags.
    pub(super) fn map8_quarters(&self, map16: u16) -> [u16; 4] {
        let table = self.asset_raw(70).expect("missing kMap16ToMap8 asset");
        let start = usize::from(map16) * 8;
        std::array::from_fn(|i| read_word_from_slice(table, start + i * 2))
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

    pub(in crate::zelda_rtl) fn buffer_and_build_map16_stripes_x(&mut self, dst: usize) -> usize {
        let direction = self.overworld().transition.direction_bits();
        self.buffer_map16_stripe(
            usize::from((direction >> 1) & 1),
            0x80,
            self.game_state.world.overworld_map16_y_unit(),
        );

        let column = self.overworld_map16_dst_off();
        let base = (column & 15) * 2 + if column >= 16 { 0x400 } else { 0 };
        for half in 0..2 {
            // Each column has its own address followed by 32 tile words.
            let output = dst + half * 66;
            let address = base + half as u16 * 0x800;
            self.write_overworld_vram_word(output, address);
            self.write_overworld_vram_word(output + 33, address + 1);
            for tile in 0..16 {
                let [tl, tr, bl, br] = self.stripe_tile(half, tile);
                let left = output + 1 + tile * 2;
                self.write_overworld_vram_word(left, tl);
                self.write_overworld_vram_word(left + 33, tr);
                self.write_overworld_vram_word(left + 1, bl);
                self.write_overworld_vram_word(left + 34, br);
            }
        }
        dst + 132
    }

    pub(in crate::zelda_rtl) fn buffer_and_build_map16_stripes_y(&mut self, dst: usize) -> usize {
        let direction = self.overworld().transition.direction_bits();
        self.buffer_map16_stripe(1 + usize::from((direction >> 2) & 1), 2, self.overworld_map16_dst_off());

        for half in 0..2 {
            // The two rows share a single address and occupy 64 tile words.
            let output = dst + half * 65;
            self.write_overworld_vram_word(output, self.game_state.world.map8_row_address(half));
            for tile in 0..16 {
                let [tl, tr, bl, br] = self.stripe_tile(half, tile);
                let top = output + 1 + tile * 2;
                self.write_overworld_vram_word(top, tl);
                self.write_overworld_vram_word(top + 32, bl);
                self.write_overworld_vram_word(top + 1, tr);
                self.write_overworld_vram_word(top + 33, br);
            }
        }
        dst + 130
    }

    fn buffer_map16_stripe(&mut self, strip_index: usize, stride: u16, rotation: u16) {
        let start = self.overworld_map16_src_off()
            .wrapping_sub(OVERWORLD_MAP16_STRIP_BACKTRACK_BY_DIRECTION[strip_index]);
        for step in 0..32 {
            let pos = start.wrapping_add(step * stride);
            let value = self.overworld_map16_stripe_source_word(pos);
            self.set_overworld_map16_stripe_word(usize::from((rotation + step) & 31), value);
        }
    }

    fn stripe_tile(&self, half: usize, tile: usize) -> [u16; 4] {
        let map16 = self.game_state.world.transient.overworld_map16_stripe_word(half * 16 + tile);
        self.map8_quarters(map16)
    }

    fn advance_stripe(&mut self, direction: ScrollDirection) {
        let step = direction.step();
        let stride = if direction.horizontal() { 2 } else { 0x80 };
        self.set_overworld_map16_src_off(self.overworld_map16_src_off().wrapping_add_signed(step * stride));
        if direction.horizontal() {
            self.set_overworld_map16_dst_off(self.overworld_map16_dst_off().wrapping_add_signed(step) & 31);
        } else {
            self.set_overworld_map16_y_unit(
                self.game_state
                    .world
                    .overworld_map16_y_unit()
                    .wrapping_add_signed(step)
                    & 31,
            );
        }
    }

    fn build_scroll_stripe(&mut self, direction: ScrollDirection) -> usize {
        // The builder reads the current offsets. Advance only after the final VRAM store.
        let end = if direction.horizontal() {
            self.write_overworld_vram_word(0, 0x8040);
            self.buffer_and_build_map16_stripes_x(1)
        } else {
            self.write_overworld_vram_word(0, 0x0080);
            self.buffer_and_build_map16_stripes_y(1)
        };
        self.advance_stripe(direction);
        end
    }

    pub(super) fn scroll_new_map_area(&mut self, direction: ScrollDirection) -> usize {
        if !direction.can_scroll(self.overworld_map16_src_off()) {
            return 0;
        }
        if self.overworld_map_is_small() {
            self.advance_stripe(direction);
            return 0;
        }
        self.build_scroll_stripe(direction)
    }

    pub(in crate::zelda_rtl) fn overworld_transition_scroll_and_load_map(&mut self) {
        let bits = self.overworld().transition.direction_bits();
        let Some(direction) = ScrollDirection::from_bits(bits) else {
            self.frame_mut().set_submodule(0);
            panic!("overworld_transition_scroll_and_load_map invalid direction {bits}");
        };
        let dst = self.build_scroll_stripe(direction);
        self.write_overworld_vram_word(dst, 0xffff);
        self.write_overworld_vram_word(dst + 1, 0xffff);
        if dst != 0 {
            self.request_graphics_upload(GraphicsUpload::OverworldScroll);
        }
    }

    pub(in crate::zelda_rtl) fn create_initial_new_screen_map_to_scroll(&mut self) {
        use ScrollDirection::*;
        let bits = self.overworld().transition.direction_bits();
        let dir = ScrollDirection::from_bits(bits)
            .unwrap_or_else(|| panic!("invalid initial scroll direction {bits}"));
        let small = self.overworld_map_is_small();
        let map = self.game_state.world.overworld.map16.active_load;
        if small {
            let (src_off, dst_off, y_unit) = match dir {
                North => (map.src_off.wrapping_sub(0x700), map.dst_off, 10),
                South => (map.src_off & 0xff, map.dst_off, 24),
                West => (map.src_off.wrapping_sub(0x20), 8, map.y_unit),
                East => (map.src_off.wrapping_sub(0x60), 0x18, map.y_unit),
            };
            self.store_small_overworld_map16_scroll_backup(SmallOverworldMap16ScrollBackupState {
                src_off,
                dst_off,
                y_unit,
            });
        }
        let src = match (small, dir) {
            (true, North) => 0x1390,
            (true, South) => 0x0790,
            (true, West) => 0x044e,
            (true, East) => 0x041e,
            (false, North) => map.src_off.wrapping_add(0x380),
            (false, South) => (map.src_off & 0x7f).wrapping_add(0x780),
            (false, West) => map.src_off.wrapping_add(14),
            (false, East) => map.src_off.wrapping_sub(0x60).wrapping_add(0x1e),
        };
        self.set_overworld_map16_src_off(src);
        let horizontal = dir.horizontal();
        let stripes: u16 = if matches!(dir, East | South) { 8 } else { 7 };
        if horizontal {
            if small {
                self.set_overworld_map16_y_unit(0);
            }
            self.set_overworld_map16_dst_off(if dir == East { 7 } else { 31 });
        } else {
            if small {
                self.set_overworld_map16_dst_off(0);
            }
            self.set_overworld_map16_y_unit(if dir == South { 7 } else { 31 });
        }
        let scan = if horizontal { West } else { North };
        self.overworld_mut().transition.set_direction_bits(scan.bits());
        self.request_graphics_upload(GraphicsUpload::OverworldScroll);
        self.write_overworld_vram_word(0, if horizontal { 0x8040 } else { 0x0080 });

        let mut dst = 1;
        for _ in 0..stripes {
            dst = if horizontal {
                self.buffer_and_build_map16_stripes_x(dst)
            } else {
                self.buffer_and_build_map16_stripes_y(dst)
            };
            self.advance_stripe(scan);
        }
        self.write_overworld_vram_word(dst, 0xffff);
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
                    self.game_state
                        .world
                        .overworld_map16_y_unit()
                        .wrapping_add(9)
                        & 31,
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

    fn decompress_quadrant_plane(&mut self, asset: usize, screen: i32) {
        let source = self.assets.as_ref()
            .and_then(|pack| pack.memblk(asset, screen as usize))
            .unwrap_or_else(|| panic!("missing quadrant plane {asset} for screen {screen}"));
        Self::decompress_bank02_into(&mut self.ram[OVERWORLD_DECOMP_BUFFER..], source.ptr);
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
        self.decompress_quadrant_plane(105, screen);
        self.copy_overworld_map16_scratch_to_source_words_high(256);

        self.decompress_quadrant_plane(106, screen);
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

    /// ROM: `Overworld_ParseMap32Definition`
    pub(in crate::zelda_rtl) fn overworld_parse_map32_definition(&mut self, dst: usize, input: u16) {
        self.prepare_overworld_map32_definition(input);
        let idx = (input & 7) as usize;
        self.write_decoded_overworld_map32_to_bg2_tilemap(dst, idx);
    }

    pub(super) fn prepare_overworld_map32_definition(&mut self, input: u16) {
        // Four consecutive Map32 entries share a six-byte block per quadrant.
        let group = input & !7;
        if group == self.overworld_map16_decode().decode_last() {
            return;
        }
        self.set_overworld_map16_decode_last(group);
        self.set_overworld_map16_decode_tmp(group >> 1);
        let offset = usize::from(group / 8) * 6;
        let assets = self.assets.as_ref().expect("missing overworld assets");
        for (asset, dst) in [
            (60, MAP16_DECODE_0_OVERWORLD),
            (61, MAP16_DECODE_1_OVERWORLD),
            (62, MAP16_DECODE_2_OVERWORLD),
            (63, MAP16_DECODE_3_OVERWORLD),
        ] {
            let table = assets.asset(asset)
                .unwrap_or_else(|| panic!("missing Map32 quadrant table {asset}"));
            OverworldMap16DecodeScratch::decode_block_fill(&mut self.ram, dst, table, offset);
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

        for row in 0..32 {
            let start = self.overworld_map16_src_off().wrapping_sub(0x410);
            let rotation = usize::from(self.overworld_map16_dst_off());
            for step in 0..32u16 {
                let offset = usize::from(start.wrapping_add(step * 2) & 0x1fff);
                let value = self.overworld_map16_decode().source_page_word(source_page, offset);
                self.set_overworld_map16_stripe_word((rotation + usize::from(step)) & 31, value);
            }

            for half in 0..2 {
                let header = WORD_7F4000_OVERWORLD + row * 4 + half * 2;
                let row_address = self.game_state.world.map8_row_address(half) | upload_base;
                self.display_update()
                    .write_vram_upload_absolute_word(header, row_address);
                for tile in 0..16 {
                    let [tl, tr, bl, br] = self.stripe_tile(half, tile);
                    // Unlike the VRAM stripe, aliased attributes use byte offsets.
                    let top = row * 0x100 + half * 128 + tile * 4;
                    let mut attrs = self.dungeon_bg2_attributes_mut();
                    attrs.import_aliased_map8_word(top, tl);
                    attrs.import_aliased_map8_word(top + 64, bl);
                    attrs.import_aliased_map8_word(top + 2, tr);
                    attrs.import_aliased_map8_word(top + 66, br);
                }
            }
            self.advance_stripe(ScrollDirection::North);
        }
    }

    pub(in crate::zelda_rtl) fn some_tile_map_change(&mut self) {
        self.overworld_decompress_and_draw_all_quadrants();
        self.dungeon_room_tilemaps_mut()
            .fill_rect(crate::game_state::TileLayer::Bg1, 0, 64, 1, 0x0dc4);
        self.overworld_handle_overlays_and_bomb_doors();
        self.frame_mut().increment_submodule();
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
        self.dungeon_room_tilemaps_mut()
            .fill_rect(crate::game_state::TileLayer::Bg1, 0, 64, 1, 0x0dc4);
        let mut pos = self.game_state.world.region.ow_entrance_value();
        if pos != 0 && pos != 0xffff {
            if pos < 0x8000 {
                self.dungeon_room_tilemaps_mut()
                    .set_bg2_tile_by_byte_pos(pos, 0x0da4);
                self.memorized_tiles_update()
                    .overworld_memorize_map16_change(pos, 0x0da4);
                self.dungeon_room_tilemaps_mut()
                    .set_bg2_tile_by_byte_pos(pos.wrapping_add(2), 0x0da6);
                self.memorized_tiles_update()
                    .overworld_memorize_map16_change(pos.wrapping_add(2), 0x0da6);
            } else {
                pos &= 0x1fff;
                self.dungeon_room_tilemaps_mut()
                    .set_bg2_tile_by_byte_pos(pos, 0x0db4);
                self.memorized_tiles_update()
                    .overworld_memorize_map16_change(pos, 0x0db4);
                self.dungeon_room_tilemaps_mut()
                    .set_bg2_tile_by_byte_pos(pos.wrapping_add(2), 0x0db5);
                self.memorized_tiles_update()
                    .overworld_memorize_map16_change(pos.wrapping_add(2), 0x0db5);
            }
            self.region_mut().set_ow_entrance_value(0);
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
}

#[test]
fn overworld_stripe_offsets_wrap_only_on_the_active_axis() {
    use ScrollDirection::*;
    let mut state = ZeldaState::new();
    for (dir, start, src, col, row) in [
        (North, 0, 0xff80, 0, 31),
        (South, 31, 0x80, 31, 0),
        (West, 0, 0xfffe, 31, 0),
        (East, 31, 2, 0, 31),
    ] {
        state.set_overworld_map16_src_off(0);
        state.set_overworld_map16_dst_off(start);
        state.set_overworld_map16_y_unit(start);
        state.advance_stripe(dir);
        assert_eq!(state.overworld_map16_src_off(), src);
        assert_eq!(state.overworld_map16_dst_off(), col);
        assert_eq!(state.game_state.world.overworld_map16_y_unit(), row);
    }
    assert!(!North.can_scroll(0x7e) && North.can_scroll(0x80));
    assert!(South.can_scroll(0x17fe) && !South.can_scroll(0x1800));
    assert!(!West.can_scroll(0x180) && West.can_scroll(0x182));
    assert!(East.can_scroll(0x1de) && !East.can_scroll(0x1e0));
}

impl crate::game_state::WorldState {
    pub(super) fn overworld_map16_y_unit(&self) -> u16 {
        self.overworld.map16.active_load.y_unit
    }

    fn map8_row_address(&self, half: usize) -> u16 {
        let row = self.overworld_map16_y_unit();
        (row & 15) * 64 + if row >= 16 { 0x800 } else { 0 } + half as u16 * 0x400
    }
}
