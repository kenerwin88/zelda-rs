//! Sprite coordinate preparation, OAM correction, multi-draw, single-draw, and shadows.

use super::*;

impl ZeldaState {

    // void Oam_ResetRegionBases() {  // 8683d3
    //   memcpy(oam_region_base, kOam_ResetRegionBases, 12);
    // }
    pub(in crate::zelda_rtl) fn oam_reset_region_bases(&mut self) {
        // Cycle ledger: Oam_ResetRegionBases $06:83D3 (entry m8 x8). LDY #0 :
        // REP #$20 (38), six passes (Y = 0..10) of LDA abs,y STA abs,y INY
        // INY CPY #$0b BCC (146, no page crossing) with the BCC taken five
        // times, then SEP #$20 : RTS (64): 38 + 6 x 146 + 5 x 6 + 64 = 1,008.

        for (i, value) in OAM_RESET_REGION_BASES_OAM_RESET_REGION_BASES
            .into_iter()
            .enumerate()
        {
            self.oam_state_mut().set_region_base_word(i, value);
        }
    }

    // void Sprite_CorrectOamEntries(int k, int n, uint8 islarge) {  // 86febc
    //   OamEnt *oam = GetOamCurPtr();
    //   uint8 *extp = &g_ram[oam_ext_cur_ptr];
    //   uint16 spr_x = Sprite_GetX(k);
    //   uint16 spr_y = Sprite_GetY(k);
    //   uint8 scrollx = spr_x - BG2HOFS_copy2;
    //   uint8 scrolly = spr_y - BG2VOFS_copy2;
    //   do {
    //     uint16 x = spr_x + (int8)(oam->x - scrollx);
    //     uint16 y = spr_y + (int8)(oam->y - scrolly);
    //     uint8 ext = sign8(islarge) ? (*extp & 2) : islarge;
    //     *extp = ext + ((uint16)(x - BG2HOFS_copy2) >= 0x100);
    //     if ((uint16)(y + 0x10 - BG2VOFS_copy2) >= 0x100)
    //       oam->y = 0xf0;
    //   } while (oam++, extp++, --n >= 0);
    // }
    pub(in crate::zelda_rtl) fn sprite_correct_oam_entries(&mut self, k: usize, n: i32, islarge: u8) {

         // $FEBC..FEC8, including coordinate JSR
        // Sprite_GetScreenRelativeCoords, $FF26..FF48, fixed 8-bit slot reads.

        let mut oam = self.game_state.oam.current_pointer_usize();
        let mut extp = self.game_state.oam.current_extended_pointer_usize();
        let spr_x = self.sprite_get_x(k);
        let spr_y = self.sprite_get_y(k);
        let scrollx =
            spr_x.wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_h_copy2()) as u8;
        let scrolly =
            spr_y.wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_v_copy2()) as u8;
        for _index in 0..=n {
             // $FECA..FED2
            let x = spr_x.wrapping_add(
                self.game_state.oam.entry_x(oam).wrapping_sub(scrollx) as i8 as i16 as u16,
            );
            let y = spr_y.wrapping_add(
                self.game_state.oam.entry_y(oam).wrapping_sub(scrolly) as i8 as i16 as u16,
            );
            // $FED4..FEE2: sign-extend the tile's relative X displacement.

            let _offscreen_x = x.wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_h_copy2()) >= 0x100;
             // $FEE3..FEF4
             // $FF49..FF55
             // $FEF6..FF03
            let _offscreen_y = y.wrapping_add(0x10).wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_v_copy2()) >= 0x100;
             // $FF04..FF15
             // $FF56..FF6C
            let ext = if sign8(islarge) {
                self.game_state.oam.extended_byte_at(extp) & 2
            } else {
                islarge
            };
            let value = ext
                + u8::from(
                    x.wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_h_copy2()) >= 0x100,
                );
            self.oam_state_mut().set_extended_byte_at(extp, value);
            if y.wrapping_add(0x10)
                .wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_v_copy2())
                >= 0x100
            {
                self.oam_state_mut().hide_entry(oam);
            }
            oam += 4;
            extp += 1;
             // $FF17..FF20
        }
         // $FF22..FF25
    }

    pub(in crate::zelda_rtl) fn sprite_correct_oam_entries_long(&mut self, k: usize, n: i32, islarge: u8) {
        // $06:FEB4..FEBB: bank wrapper, including JSR of the shared body.


        self.sprite_correct_oam_entries(k, n, islarge);

    }

    pub(in crate::zelda_rtl) fn sprite_prep_oam_coord_or_double_ret(
        &mut self,
        k: usize,
    ) -> Option<(u16, u16, u8)> {
        let (ret, out) = self.sprite_prep_oam_coord_or_double_ret_body(k);
        if out {
            None
        } else {
            Some((ret.x, ret.y, ret.flags))
        }
    }

    pub(in crate::zelda_rtl) fn sprite_prep_oam_coord_or_double_ret_with_out_flag(
        &mut self,
        k: usize,
    ) -> ((u16, u16, u8), bool) {
        let (ret, out) = self.sprite_prep_oam_coord_or_double_ret_body(k);
        ((ret.x, ret.y, ret.flags), out)
    }

    pub(in crate::zelda_rtl) fn sprite_prep_oam_coord(&mut self, k: usize) -> PrepOamCoordsRet {
        self.sprite_prep_oam_coord_or_double_ret_body(k).0
    }

    pub(super) fn sprite_prep_oam_coord_or_double_ret_raw(
        &mut self,
        k: usize,
    ) -> (PrepOamCoordsRet, bool) {
        self.sprite_prep_oam_coord_or_double_ret_body(k)
    }

    fn sprite_prep_oam_coord_or_double_ret_body(&mut self, k: usize) -> (PrepOamCoordsRet, bool) {
        let (out, needs_kill) = self.sprite_prep_oam_coord_prefix(k);
        if needs_kill {
            self.sprite_kill_self(k);
        }
        self.sprite_prep_oam_coord_suffix(k, out)
    }

    /// Coordinates and pause precede KillSelf; draw scratch belongs to the
    /// shared return path and must remain unpublished while that call is parked.
    fn sprite_prep_oam_coord_prefix(&mut self, k: usize) -> (bool, bool) {
        // Cycle ledger: Sprite_PrepOamCoordOrDoubleRet $06:E41E (entry m8 x8,
        // X <= 15 so no abs,x page crossing). The blocks are charged where
        // the bounds test resolves, below.
        let value = 0;
        self.sprite_slot_view_mut(k).set_pause(value);
        let cur_x = self.game_state.sprites.workspace.current_sprite_x();
        let cur_y = self.game_state.sprites.workspace.current_sprite_y();
        let x = cur_x.wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_h_copy2());
        let y = cur_y.wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_v_copy2());
        let xt = if self
            .game_state
            .enhanced_features
            .has(FEATURES0_EXTEND_SCREEN64_SPRITE)
        {
            0x40
        } else {
            0
        };
        // $06:E41E-E434 STZ $f00,x, REP, LDA $0fd8 SEC SBC $e2 STA $00 CLC ADC
        // #$40 CMP #$170 SEP, BCS (278). The ROM has no extended-screen
        // margin; with the feature off these tests are the ROM's, and with it
        // on the ROM cost of the same outcome is charged.
        let x_out_of_bounds = x.wrapping_add(0x40 + xt) >= 0x170 + xt * 2;
        let _y_out_of_bounds = y.wrapping_add(0x40) >= 0x170;
        let _flags4_keeps_offscreen = self.sprite_slot_view(k).flags4() & 0x20 != 0;
        let height_operand = if x_out_of_bounds {
            // BCS skips $E436..E43B. The later 16-bit SBC $04 consumes
            // the word left by the preceding caller, not this sprite's Z.
            self.sprite_workspace_mut().oam_prep_scratch_word()
        } else {
            let height = self.sprite_slot_view(k).z();
            self.sprite_workspace_mut().set_oam_prep_height(height);
            u16::from(height)
        };
        self.sprite_workspace_mut().set_oam_prep_coords(x, y.wrapping_sub(height_operand));

        let out = x.wrapping_add(0x40 + xt) >= 0x170 + xt * 2
            || (y.wrapping_add(0x40) >= 0x170 && self.sprite_slot_view(k).flags4() & 0x20 == 0);
        if out {
            // $06:E485-E48B INC $f00,x LDA $caa,x BMI (100): a deflecting
            // sprite takes the BMI (+6), else $06:E48D JSL Sprite_KillSelf
            // (62; the callee charges its own body). Then $06:E491-E494 PLA
            // PLA SEC BRA (92; BRA's 22 already includes the taken cycles)
            // into the shared exit.

            let value = self.sprite_slot_view(k).pause().wrapping_add(1);
            self.sprite_slot_view_mut(k).set_pause(value);
            if (self.sprite_slot_view(k).deflection_bits() & 0x80) == 0 {

                return (true, true);
            }
        }
        (out, false)
    }

    fn sprite_prep_oam_coord_suffix(&mut self, k: usize, out: bool) -> (PrepOamCoordsRet, bool) {

        // $06:E45F-E475 LDA $f50,x EOR $b89,x STA $05 STZ $04 LDA $00 STA
        // $0fa8 LDA $02 STA $0fa9 LDY #0 RTS (282), both paths.

        let ret_x = self.game_state.sprites.workspace.oam_prep_x();
        let ret_y = self.game_state.sprites.workspace.oam_prep_y();
        let ret = PrepOamCoordsRet {
            x: ret_x,
            y: ret_y,
            r4: 0,
            flags: self.sprite_slot_view(k).oam_flags()
                ^ self.sprite_slot_view(k).object_priority(),
        };
        self.sprite_workspace_mut().set_oam_prep_flags(ret.flags);
        self.draw_scratch_position_mut()
            .set_low_position(ret_x as u8, ret_y as u8);
        (ret, out)
    }

    /// Bank-5 draw wrapper suspended inside its shared off-screen KillSelf call.
    pub(in crate::zelda_rtl) fn sprite_prep_oam_coord_bank5_until_kill_self(&mut self, k: usize) {


        assert_eq!(self.sprite_prep_oam_coord_prefix(k), (true, true));
    }

    pub(in crate::zelda_rtl) fn sprite_prep_oam_coord_bank5_complete_kill_self(&mut self, k: usize) {
        {

            {

                {


                    self.sprite_kill_self(k);
                    self.sprite_prep_oam_coord_suffix(k, true);
                }

            }

        }

    }

    // void Sprite_DrawMultiple(int k, const DrawMultipleData *src, int n,
    //                          PrepOamCoordsRet *info)
    //   See sprite.c:900.
    /// Draw the entries relative to the sprite and return the prepared OAM
    /// coordinates. The original always stores them, even when the sprite is
    /// off screen and nothing is drawn, so callers can position extra parts.
    pub(in crate::zelda_rtl) fn sprite_draw_multiple(
        &mut self,
        k: usize,
        src: &[DrawMultipleData],
    ) -> PrepOamCoordsRet {
        let (prepared, drawable) = self.sprite_prepare_draw_multiple(k);
        self.sprite_draw_multiple_body(
            k,
            src.iter().map(|record| DrawMultipleWordData {
                x: record.x as i16 as u16,
                y: record.y as i16 as u16,
                char_flags: record.char_flags,
                ext: record.ext,
            }),
            drawable,
        );
        prepared
    }

    fn sprite_draw_multiple_body(
        &mut self,
        k: usize,
        src: impl IntoIterator<Item = DrawMultipleWordData>,
        drawable: Option<(u16, u16, u8)>,
    ) {
        let Some(info) = drawable else {
            return;
        };

        self.sprite_draw_multiple_words_with_info_charged(k, src, info);
    }

    fn sprite_prepare_draw_multiple(
        &mut self,
        k: usize,
    ) -> (PrepOamCoordsRet, Option<(u16, u16, u8)>) {
        self.sprite_prepare_draw_multiple_from(k, false)
    }

    fn sprite_prepare_draw_multiple_from(
        &mut self,
        k: usize,
        deferred: bool,
    ) -> (PrepOamCoordsRet, Option<(u16, u16, u8)>) {
        if deferred {
            self.oam_allocate_defer_to_player(k);
        }

        let (prepped, out_of_bounds) = self.sprite_prep_oam_coord_or_double_ret_body(k);
        let prepared = PrepOamCoordsRet {
            x: prepped.x,
            y: prepped.y,
            r4: 0,
            flags: prepped.flags,
        };
        let drawable = (!out_of_bounds).then_some((prepped.x, prepped.y, prepped.flags));
        (prepared, drawable)
    }

    pub(in crate::zelda_rtl) fn sprite_draw_multiple_from_encoded_records(
        &mut self,
        k: usize,
        records: &[[u8; 8]],
    ) -> PrepOamCoordsRet {
        let (prepared, drawable) = self.sprite_prepare_draw_multiple(k);
        self.sprite_draw_multiple_body(
            k,
            records.iter().map(|bytes| DrawMultipleWordData {
                x: u16::from_le_bytes([bytes[0], bytes[1]]),
                y: u16::from_le_bytes([bytes[2], bytes[3]]),
                char_flags: u16::from_le_bytes([bytes[4], bytes[5]]),
                ext: bytes[7],
            }),
            drawable,
        );
        prepared
    }

    pub(in crate::zelda_rtl) fn sprite_draw_multiple_from_wram_records<const N: usize>(
        &mut self,
        k: usize,
        source: u16,
    ) -> PrepOamCoordsRet {
        let mut cursor = source;
        let entries: [DrawMultipleWordData; N] = std::array::from_fn(|_| {
            let word = |address: u16| {
                u16::from(self.ram[usize::from(address)])
                    | (u16::from(self.ram[usize::from(address.wrapping_add(1))]) << 8)
            };
            let entry = DrawMultipleWordData {
                x: word(cursor),
                y: word(cursor.wrapping_add(2)),
                char_flags: word(cursor.wrapping_add(4)),
                ext: self.ram[usize::from(cursor.wrapping_add(7))],
            };
            cursor = cursor.wrapping_add(8);
            entry
        });
        let (prepared, drawable) = self.sprite_prepare_draw_multiple(k);
        self.sprite_draw_multiple_body(k, entries, drawable);
        prepared
    }

    pub(in crate::zelda_rtl) fn sprite_draw_multiple_with_info(
        &mut self,
        k: usize,
        src: &[DrawMultipleData],
        info: (u16, u16, u8),
    ) {
        self.sprite_draw_multiple_words_with_info_charged(
            k,
            src.iter().map(|entry| DrawMultipleWordData {
                x: entry.x as i16 as u16,
                y: entry.y as i16 as u16,
                char_flags: entry.char_flags,
                ext: entry.ext,
            }),
            info,
        );
    }

    pub(in crate::zelda_rtl) fn sprite_draw_multiple_prepared_marked(
        &mut self,
        k: usize,
        src: &[DrawMultipleData],
        info: (u16, u16, u8),
    ) {
        self.sprite_draw_multiple_with_info(k, src, info);
    }

    fn sprite_draw_multiple_words_with_info_charged(
        &mut self,
        k: usize,
        src: impl IntoIterator<Item = DrawMultipleWordData>,
        info: (u16, u16, u8),
    ) {

        let (info_x, info_y, info_flags) = info;
        // r4 is always 0 in C's Sprite_PrepOamCoordOrDoubleRet (sprite.c:1843).
        let info_r4: u8 = 0;
        self.sprite_workspace_mut().clear_draw_priority_override();
        let mut a = self.sprite_slot_view(k).state();
        if a == 10 {
            a = self.sprite_slot_view(k).draw_work_byte_4();
        }
        if a == 11 {
            let priority = self.sprite_slot_view(k).draw_work_byte_5();
            self.sprite_workspace_mut()
                .set_draw_priority_override_low(priority);
        }
        let mut oam = self.game_state.oam.current_pointer_usize();
        let combined_flags = (u16::from(info_flags) << 8) | u16::from(info_r4);
        for entry in src {
            let mut d = entry.char_flags ^ combined_flags;
            let override_active =
                self.game_state.sprites.workspace.draw_priority_override() >= 1;
            if override_active {
                d = (d & !0x0e00) | 0x0400;
            }
            let x = info_x.wrapping_add(entry.x);
            let y = info_y.wrapping_add(entry.y);
            self.set_oam_helper0_at(oam, x, y, d as u8, (d >> 8) as u8, entry.ext);
            oam += 4;
        }
    }

    // void Sprite_DrawMultiplePlayerDeferred(int k, ...) {
    //   Oam_AllocateDeferToPlayer(k);
    //   Sprite_DrawMultiple(k, src, n, info);
    // }
    pub(in crate::zelda_rtl) fn sprite_draw_multiple_player_deferred(
        &mut self,
        k: usize,
        src: &[DrawMultipleData],
    ) -> PrepOamCoordsRet {
        // Cycle ledger: Sprite_DrawMultiplePlayerDeferred $05:DF75 (JSL
        // target): JSR Sprite_DrawMultiple_prep_oam_deferred (46), whose
        // prologue allocates the deferred OAM region before the shared
        // coordinate prep, then the shared $05:DF78 tail.


        let (prepared, drawable) = self.sprite_prepare_draw_multiple_from(k, true);
        self.sprite_draw_multiple_body(
            k,
            src.iter().map(|record| DrawMultipleWordData {
                x: record.x as i16 as u16,
                y: record.y as i16 as u16,
                char_flags: record.char_flags,
                ext: record.ext,
            }),
            drawable,
        );
        prepared
    }

    fn sprite_single_draw_char(&self, k: usize) -> u8 {
        let base = SINGLE_LARGE_SPRITE_CHAR_BASE_BY_TYPE
            .get(usize::from(self.sprite_slot_view(k).sprite_type()))
            .copied()
            .unwrap_or(0);
        SINGLE_LARGE_SPRITE_CHAR_BY_BASE_AND_GFX
            .get(usize::from(base) + usize::from(self.sprite_slot_view(k).graphics()))
            .copied()
            .unwrap_or(0)
    }

    // void SpriteDraw_SingleLarge(int k) {  // 86dc10
    //   PrepOamCoordsRet info;
    //   if (Sprite_PrepOamCoordOrDoubleRet(k, &info))
    //     return;
    //   Sprite_PrepAndDrawSingleLargeNoPrep(k, &info);
    // }
    pub(in crate::zelda_rtl) fn sprite_draw_single_large(&mut self, k: usize) {
        let (mut info, out) = self.sprite_prep_oam_coord_or_double_ret_body(k);
        if out {
            return;
        }
        self.sprite_prep_and_draw_single_large_no_prep(k, &mut info);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_and_draw_single_large_no_prep(
        &mut self,
        k: usize,
        info: &mut PrepOamCoordsRet,
    ) {
        let oam = self.game_state.oam.current_pointer_usize();
        let ext = self.game_state.oam.current_extended_pointer_usize();
        self.oam_state_mut().set_entry_x(oam, info.x as u8);
        self.oam_state_mut()
            .set_extended_byte_at(ext, 2 | u8::from((info.x >> 8) >= 1));
        if info.y.wrapping_add(16) < 256 {
            let slot = self.sprite_slot_view(k);
            let base = SINGLE_LARGE_SPRITE_CHAR_BASE_BY_TYPE
                .get(usize::from(slot.sprite_type()))
                .copied()
                .unwrap_or(0);
            let index = usize::from(base.wrapping_add(slot.graphics()));
            let chr = SINGLE_LARGE_SPRITE_CHAR_BY_BASE_AND_GFX
                .get(index)
                .copied()
                .or_else(|| {
                    index
                        .checked_sub(SINGLE_LARGE_SPRITE_CHAR_BY_BASE_AND_GFX.len())
                        .and_then(|i| SINGLE_LARGE_SPRITE_CHAR_BASE_BY_TYPE.get(i).copied())
                })
                .unwrap_or(0);
            let mut oam_state = self.oam_state_mut();
            oam_state.set_entry_y(oam, info.y as u8);
            oam_state.set_entry_char(oam, chr);
            oam_state.set_entry_flags(oam, info.flags);
        }
        if self.sprite_slot_view(k).flags3() & 0x10 != 0 {
            self.sprite_draw_shadow_custom(k, info, 10);
        }
    }

    pub(in crate::zelda_rtl) fn sprite_draw_shadow_custom(
        &mut self,
        k: usize,
        info: &mut PrepOamCoordsRet,
        a: u8,
    ) {
        let world_y = self.sprite_get_y(k).wrapping_add(u16::from(a));
        info.y = world_y;
        {
            let mut workspace = self.sprite_workspace_mut();
            workspace.set_oam_prep_scratch_byte(2, world_y as u8);
            workspace.set_oam_prep_scratch_byte(3, (world_y >> 8) as u8);
        }
        let slot = self.sprite_slot_view(k);
        if slot.pause() != 0 || (slot.state() == 10 && slot.draw_work_byte_3() == 3) {
            return;
        }
        let screen_y = world_y.wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_v_copy2());
        info.y = screen_y;
        {
            let mut workspace = self.sprite_workspace_mut();
            workspace.set_oam_prep_scratch_byte(2, screen_y as u8);
            workspace.set_oam_prep_scratch_byte(3, (screen_y >> 8) as u8);
        }
        if screen_y.wrapping_add(16) >= 256 {
            return;
        }
        let slot = self.sprite_slot_view(k);
        let slot_offset = usize::from(slot.flags2() & 31);
        let large = (slot.flags3() & 32) == 0;
        let oam_base = self.game_state.oam.current_pointer_usize() + slot_offset * 4;
        let ext_addr = self.game_state.oam.current_extended_pointer_usize() + slot_offset;
        let (y_byte, chr) = if large {
            (screen_y as u8, 0x6c)
        } else {
            ((screen_y as u8).wrapping_add(1), 0x38)
        };
        let flags = (info.flags & 0x30) | 8;
        let ext_val = ((info.x >> 8) as u8 & 1) | if large { 2 } else { 0 };
        let mut oam_state = self.oam_state_mut();
        oam_state.write_entry(oam_base, info.x as u8, y_byte, chr, flags);
        oam_state.set_extended_byte_at(ext_addr, ext_val);
    }

    pub(in crate::zelda_rtl) fn sprite_draw_single_small(&mut self, k: usize) {
        let Some((x, y, flags)) = self.sprite_prep_oam_coord_or_double_ret(k) else {
            return;
        };
        let oam = self.game_state.oam.current_pointer_usize();
        self.oam_state_mut().set_entry_x(oam, x as u8);
        let ext_index = (oam - OAM_BUF) / 4;
        let value = u8::from(x >= 256);
        self.oam_state_mut().set_extended_byte(ext_index, value);
        if y.wrapping_add(0x10) < 0x100 {
            let chr = self.sprite_single_draw_char(k);
            let mut oam_state = self.oam_state_mut();
            oam_state.set_entry_y(oam, y as u8);
            oam_state.set_entry_char(oam, chr);
            oam_state.set_entry_flags(oam, flags);
        }
        if self.sprite_slot_view(k).flags3() & 0x10 != 0 {
            let mut info = PrepOamCoordsRet { x, y, r4: 0, flags };
            self.sprite_draw_shadow_custom(k, &mut info, 2);
        }
    }

    pub(in crate::zelda_rtl) fn sprite_draw_thin_and_tall(&mut self, k: usize) {
        let Some((x, y, flags)) = self.sprite_prep_oam_coord_or_double_ret(k) else {
            return;
        };
        let oam = self.game_state.oam.current_pointer_usize();
        let chr = self.sprite_single_draw_char(k);
        self.set_oam_helper0_at(oam, x, y, chr, flags, 0);
        self.set_oam_helper0_at(
            oam + 4,
            x,
            y.wrapping_add(8),
            chr.wrapping_add(0x10),
            flags,
            0,
        );
        if self.sprite_slot_view(k).flags3() & 0x10 != 0 {
            let mut info = PrepOamCoordsRet { x, y, r4: 0, flags };
            self.sprite_draw_shadow_custom(k, &mut info, 10);
        }
    }

    pub(in crate::zelda_rtl) fn sprite_fall_draw(&mut self, k: usize, info: &mut PrepOamCoordsRet) {
        let oam = self.game_state.oam.current_pointer_usize();
        let idx = usize::from(self.sprite_slot_view(k).delay_main() >> 2);
        self.oam_state_mut().write_entry(
            oam,
            info.x.wrapping_add(4) as u8,
            info.y.wrapping_add(4) as u8,
            SPRITE_FALL_DRAW_SPRITE_FALL_CHAR[idx],
            (info.flags & 0x30) | 0x04,
        );
        self.sprite_correct_oam_entries(k, 0, 0);
    }

    pub(in crate::zelda_rtl) fn sprite_draw_distress_custom(
        &mut self,
        xin: u16,
        yin: u16,
        time: u8,
    ) {
        self.oam_allocate_from_region_a(0x10);

        if (time & 0x18) == 0 {
            return;
        }

        let mut oam = self.game_state.oam.current_pointer_usize();
        for i in (0..4).rev() {
            self.set_oam_helper0_at(
                oam,
                xin.wrapping_add(SPRITE_DRAW_DISTRESS_CUSTOM_X_OFFSETS[i] as i16 as u16),
                yin.wrapping_add(SPRITE_DRAW_DISTRESS_CUSTOM_Y_OFFSETS[i] as i16 as u16),
                0x83,
                0x22,
                0,
            );
            oam += 4;
        }


    }

    // void SpriteDraw_FallingHelmaBeetle(int k) {  // 86fd17
    //   ...see sprite.c...
    // }
    pub(in crate::zelda_rtl) fn sprite_draw_falling_helma_beetle(&mut self, k: usize) {
        let mut base = usize::from(self.sprite_slot_view(k).graphics()).min(5);
        if self.sprite_slot_view(k).sprite_type() == 0x13 {
            base += 6;
        }
        self.sprite_draw_multiple(
            k,
            &SPRITE_DRAW_FALLING_HELMA_BEETLE_FALL0[base..base + 1],
        );
    }

    // void SpriteDraw_FallingHumanoid(int k) {  // 86fe5b
    //   ...see sprite.c...
    // }
    pub(in crate::zelda_rtl) fn sprite_draw_falling_humanoid(&mut self, k: usize) {
        // $06:FE5B..FEB3: selection, inline writer and correction call only.


        let Some((x, y, flags)) = self.sprite_prep_oam_coord_or_double_ret(k) else {
            return;
        };
        let q = usize::from(self.sprite_slot_view(k).graphics());
        let mut oam = self.game_state.oam.current_pointer_usize();


        let n = if q < 12 && (q & 3) == 0 { 3 } else { 0 };
        for n_cur in (0..=n).rev() {
            let i = q * 4 + n_cur;

            for (_low, _pc) in [(0x43, 0x06fe7f), (0x7b, 0x06fe87),
                (0xb3, 0x06fe8d), (0xeb, 0x06fe93), (0x23, 0x06fea0)] {

            }

            self.set_oam_plain_at(
                oam,
                x.wrapping_add(SPRITE_DRAW_FALLING_HUMANOID_X_OFFSETS[i] as i16 as u16) as u8,
                y.wrapping_add(SPRITE_DRAW_FALLING_HUMANOID_Y_OFFSETS[i] as i16 as u16) as u8,
                SPRITE_DRAW_FALLING_HUMANOID_CHARS[i],
                flags ^ SPRITE_DRAW_FALLING_HUMANOID_FLAGS[i],
                SPRITE_DRAW_FALLING_HUMANOID_EXT_SIZES[i],
            );
            oam += 4;
        }

        self.sprite_correct_oam_entries(k, n as i32, 0xff);

    }

    // void ScatterDebris_Draw(int k, Point16U pt) {  // 89f198
    //   ...see sprite.c...
    // }
    pub(in crate::zelda_rtl) fn scatter_debris_draw(&mut self, k: usize, pt: Point16U) {
        // $09:F198..F1F7: the three inline OAM entries; no child call.


        if self.garnish_slot_view(k).countdown() == 16 {

            let value = 0;
            self.garnish_slot_view_mut(k).set_garnish_type(value);
        }

        let mut oam = self.game_state.oam.current_pointer_usize();
        let base = usize::from(((self.garnish_slot_view(k).countdown() & 0x0f) >> 2) * 3);
        for i in (0..=2usize).rev() {


            let j = base + i;
            self.set_oam_helper1_at(
                oam,
                pt.x.wrapping_add(SCATTER_DEBRIS_DRAW_X_OFFSETS[j] as i16 as u16),
                pt.y.wrapping_add(SCATTER_DEBRIS_DRAW_Y_OFFSETS[j] as i16 as u16) as u8,
                SCATTER_DEBRIS_DRAW_CHARS[j],
                SCATTER_DEBRIS_DRAW_FLAGS[j] | 0x22,
                0,
            );
            oam += 4;
        }

    }

    // void Garnish16_ThrownItemDebris(int k) {  // 89f0cb
    pub(in crate::zelda_rtl) fn garnish16_thrown_item_debris(&mut self, k: usize) {
        // $09:B110 RTS-dispatch -> F0CB. F198 scatter and prep remain children.


        let mut pt = Point16U { x: 0, y: 0 };
        if self.garnish_return_if_prep_fails(k, &mut pt) {
            return;
        }

        let r5 = self.garnish_slot_view(k).oam_flags();
        if self.game_state.sprites.system.chr_halfslot_state() >= 3 {
              return;
        }

        if self.garnish_slot_view(k).sprite() == 3 {

            self.scatter_debris_draw(k, pt);
             return;
        }

        let garnish_sprite = self.garnish_slot_view(k).sprite();
        self.game_state.scratch_counter.set(garnish_sprite);
        let mut base = ((self.garnish_slot_view(k).countdown() >> 2) ^ 7) << 2;
        if self.game_state.scratch_counter.value() == 4
            || (self.game_state.scratch_counter.value() == 2
                && self.game_state.world.location.is_outdoors())
        {
            base = base.wrapping_add(0x20);
        }
        if garnish_sprite == 4 {   }
        else {

            if garnish_sprite != 2 {  }
            else {

                if self.game_state.world.location.is_indoors() {  }
            }
        }

        let mut oam = self.game_state.oam.current_pointer_usize();
        for i in (0..=3usize).rev() {
            let j = usize::from(base) + i;


            if self.game_state.scratch_counter.value() == 0 {  }
            else {

                if self.game_state.scratch_counter.value() < 0x80 {  }
            }

            let chr = if self.game_state.scratch_counter.value() == 0 {
                0x4e
            } else if self.game_state.scratch_counter.value() >= 0x80 {
                0xf2
            } else {
                GARNISH16_THROWN_ITEM_DEBRIS_CHARS[j]
            };
            self.set_oam_helper1_at(
                oam,
                pt.x.wrapping_add(GARNISH16_THROWN_ITEM_DEBRIS_X_OFFSETS[j] as u16),
                pt.y.wrapping_add(GARNISH16_THROWN_ITEM_DEBRIS_Y_OFFSETS[j] as i16 as u16) as u8,
                chr,
                GARNISH16_THROWN_ITEM_DEBRIS_FLAGS[j] | r5,
                0,
            );
            oam += 4;
        }

    }

    // void Oam_AllocateDeferToPlayer(int k) — sprite.c:2920
    pub(in crate::zelda_rtl) fn oam_allocate_defer_to_player(&mut self, k: usize) {


        if self.sprite_slot_view(k).floor()
            != self.game_state.player.follower_link.lower_level_state()
        {

            return;
        }

        let right = self.sprite_is_right_of_link(k);
        // Lag-free predicates price their own ROM blocks; the legacy path
        // still needs its caller-owned scalar charge.

        if right.b.wrapping_add(0x10) >= 0x20 {

            return;
        }

        let below = self.sprite_is_below_link(k);

        if below.b.wrapping_add(0x20) >= 0x48 {

            return;
        }

        let nslots = ((self.sprite_slot_view(k).flags2() & 0x1f) + 1) << 2;
        if below.a != 0 {

            self.oam_allocate_from_region_c(nslots);
        } else {

            self.oam_allocate_from_region_b(nslots);
        }
    }
}
