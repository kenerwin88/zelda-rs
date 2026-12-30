//! Octoroks, Moblins, Lynels, Hinox, and other overworld enemies.

use crate::zelda_rtl::sprite::{PrepOamCoordsRet, SpriteSpawnInfo};
use super::*;
use crate::tile_definition::NativeTile;
use crate::types::sign8;

use crate::zelda_rtl::sprite_main_hinox_shop::HinoxPose;

impl HinoxPose {
    fn walk(direction: u8, phase: u8) -> Self {
        use HinoxPose::*;
        let steps = [
            [WalkRightA, WalkRightB],
            [WalkLeftA, WalkLeftB],
            [WalkDownA, WalkDownB],
            [WalkUpA, WalkUpB],
        ];
        steps[usize::from(direction)][usize::from(phase & 1)]
    }

    fn bomb(direction: u8, delay: u8) -> Self {
        use HinoxPose::*;
        if delay < 32 {
            return Self::walk(direction, 1);
        }
        [HoldBombRight, HoldBombLeft, HoldBombDown, HoldBombUp][usize::from(direction)]
    }
}

impl ZeldaState {
    pub(in crate::zelda_rtl) fn zazak_draw_marked(&mut self, k: usize) {
        self.zazak_draw(k);
    }

    // -----------------------------------------------------------------------
    pub(in crate::zelda_rtl) fn sprite_draw_zirro_bomb(&mut self, k: usize) {
        if self.sprite_slot_view(k).delay_main() == 0 {
            self.sprite_slot_view_mut(k).set_state(0);
        }
        let frame = (self.sprite_slot_view(k).delay_main() >> 2) as usize;
        self.sprite_draw_multiple(k, BOMBER_PELLET_DRAW_FRAMES[frame]);
    }

    // -----------------------------------------------------------------------
    pub(super) fn sprite_draw_pikit_tongue(&mut self, k: usize, info: &PrepOamCoordsRet) {
        if self.sprite_slot_view(k).ai_state() != 2 {
            return;
        }

        if self.sprite_slot_view(k).pause() != 0 {
            return;
        }



        let oam = self.game_state.oam.current_pointer_usize();
        let x = info.x.wrapping_add(4) as u8;
        let y = info.y.wrapping_add(3) as u8;
        // oam[5]: 20 byte offset from oam base.
        let head_x = x.wrapping_add(self.sprite_slot_view(k).a());
        let head_y = y.wrapping_add(self.sprite_slot_view(k).b());
        let mut oam_view = self.oam_state_mut();
        oam_view.write_entry(oam + 5 * 4, x, y, 0xfe, info.flags);
        // oam[0]:
        oam_view.write_entry(oam, head_x, head_y, 0xfe, info.flags);
        // oam++; loop over i=3..=0 starting at oam[1].
        let mut cur = oam + 4;
        let g = self.sprite_slot_view(k).direction() as usize;
        let mut i: i32 = 3;
        loop {
            {
            }


            {
            }


            let sa = self.sprite_slot_view(k).a() as i8 as i32;
            let sb = self.sprite_slot_view(k).b() as i8 as i32;
            let xv = x as i32 + (sa * PIKIT_TONGUE_LENGTH_MULTIPLIERS[i as usize] as i32) / 256;
            let yv = y as i32 + (sb * PIKIT_TONGUE_LENGTH_MULTIPLIERS[i as usize] as i32) / 256;
            self.oam_state_mut().write_entry(
                cur,
                xv as u8,
                yv as u8,
                PIKIT_TONGUE_DRAW_CHARS[g],
                PIKIT_TONGUE_DRAW_FLAGS[g] | info.flags,
            );
            cur += 4;
            i -= 1;

            if i < 0 {
                break;
            }
        }

        self.sprite_correct_oam_entries_long(k, 5, 0);

    }

    // -----------------------------------------------------------------------
    pub(super) fn sprite_draw_pikit_loot(&mut self, k: usize, _info: &PrepOamCoordsRet) {
        if self.sprite_slot_view(k).g() == 0 {
            return;
        }

        let mut g = (self.sprite_slot_view(k).g() as usize) - 1;
        if g == 3 {
            g = (self.sprite_slot_view(k).subtype() as usize) + 2;
        }

        self.oam_allocate_from_region_c(0x10);

        let mut oam = self.game_state.oam.current_pointer_usize();
        let tmp_x = self.game_state.scratch_counter.value();
        let tmp_y = self.game_state.sprites.workspace.shared_scratch_a();
        let mut i: i32 = 3;
        loop {
            let j = g * 4 + i as usize;
            self.oam_state_mut().write_entry(
                oam,
                tmp_x.wrapping_add(PIKIT_GRABBED_ITEM_X_OFFSETS[j] as u8),
                tmp_y.wrapping_add(PIKIT_GRABBED_ITEM_Y_OFFSETS[j] as u8),
                PIKIT_GRABBED_ITEM_CHARS[j],
                PIKIT_GRABBED_ITEM_FLAGS[g],
            );
            oam += 4;
            i -= 1;

            if i < 0 {
                break;
            }
        }

        self.sprite_correct_oam_entries_long(k, 3, 0);

    }

    // -----------------------------------------------------------------------
    pub(super) fn octorock_draw(&mut self, k: usize) {
        // $06:D54A..D5B8: inline mouth writer and caller opcodes only.
        // Coordinate preparation and DC13's body retain their own prices.

        let Some((x, y, flags)) = self.sprite_prep_oam_coord_or_double_ret(k) else {
            return;
        };
        let mut info = PrepOamCoordsRet { x, y, r4: 0, flags };

        if self.sprite_slot_view(k).direction() != 3 {
            let oam = self.game_state.oam.current_pointer_usize();
            let j = (self.sprite_slot_view(k).c() as usize) * 3
                + self.sprite_slot_view(k).direction() as usize;

            self.set_oam_helper0_at(
                oam,
                x.wrapping_add(OCTOROCK_DRAW_X_OFFSETS[j] as i16 as u16),
                y.wrapping_add(OCTOROCK_DRAW_Y_OFFSETS[j] as i16 as u16),
                OCTOROCK_DRAW_CHARS[j],
                OCTOROCK_DRAW_FLAGS[j] | flags,
                0,
            );
        }

        let cur = self.game_state.oam.current_pointer();
        self.oam_state_mut()
            .set_current_pointer(cur.wrapping_add(4));
        let ext = self.game_state.oam.current_extended_pointer();
        self.oam_state_mut()
            .set_current_extended_pointer(ext.wrapping_add(1));
        self.sprite_slot_view_mut(k).subtract_flags2(1);
        self.sprite_prep_and_draw_single_large_no_prep(k, &mut info);

        self.sprite_slot_view_mut(k).add_flags2(1);
    }

    // -----------------------------------------------------------------------
    pub(in crate::zelda_rtl) fn boulder_draw(&mut self, k: usize) {
        let frame = ((self.sprite_slot_view(k).subtype2() >> 3) & 3) as usize;
        self.sprite_draw_multiple(k, BOULDER_DRAW_FRAMES[frame]);

        self.sprite_draw_large_shadow2(k);

    }

    // -----------------------------------------------------------------------
    fn zazak_draw(&mut self, k: usize) {
        let mut info = self.draw_animation_frame(k, &ZAZAK_DRAW_FRAMES);
        if self.sprite_slot_view(k).pause() != 0 {
            return;
        }
        let i = (self.sprite_slot_view(k).head_direction() as usize)
            + if self.sprite_slot_view(k).delay_aux1() == 0 {
                0
            } else {
                4
            };
        let oam = self.game_state.oam.current_pointer_usize();
        self.oam_state_mut()
            .set_entry_char(oam, ZAZAK_DRAW_CHARS[i]);
        self.oam_state_mut()
            .merge_entry_flags(oam, !0x40, ZAZAK_DRAW_FLAGS[i]);
        self.sprite_draw_shadow_custom(k, &mut info, 10);
    }

    // -----------------------------------------------------------------------
    pub(super) fn leever_draw(&mut self, k: usize) {
        // $06:CE45..CEBF: caller and inline writer; coordinate child is separate.

        let Some((x, y, flags)) = self.sprite_prep_oam_coord_or_double_ret(k) else {
            return;
        };

        let mut oam = self.game_state.oam.current_pointer_usize();
        let d = (self.sprite_slot_view(k).graphics() as usize).min(13);
        for i in (0..=LEEVER_DRAW_COUNTS[d] as usize).rev() {
            let j = d * 4 + i;
            let charnum = LEEVER_DRAW_CHARS[j];

            let mut f = flags;

            if charnum >= 0x60 || charnum == 0x28 || charnum == 0x38 {
                f &= 0xf0;
            }

            self.set_oam_helper0_at(
                oam,
                x.wrapping_add(LEEVER_DRAW_X_OFFSETS[j] as i16 as u16),
                y.wrapping_add(LEEVER_DRAW_Y_OFFSETS[j] as i16 as u16),
                charnum,
                LEEVER_DRAW_FLAGS[j] | f,
                LEEVER_DRAW_SIZES[j],
            );
            oam += 4;
        }

    }

    // -----------------------------------------------------------------------
    pub(in crate::zelda_rtl) fn bomber_draw(&mut self, k: usize) {
        let mut info = self.draw_animation_frame(k, &BOMBER_DRAW_FRAMES);

        // ROM $0D:D588
        self.sprite_draw_shadow_custom(k, &mut info, 10);

    }

    // -----------------------------------------------------------------------
    pub(super) fn sprite_d0_lynel(&mut self, k: usize) {
        const PICK_TARGET: u8 = 0;
        const MOVE_TO_TARGET: u8 = 1;
        const BREATHE_FIRE: u8 = 2;

        self.lynel_draw(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        if self.sprite_return_if_recoiling(k) {
            return;
        }
        let direction = self.sprite_direction_to_face_link(k);
        self.sprite_slot_view_mut(k).set_direction(direction);
        self.sprite_check_damage_to_and_from_link(k);

        match self.sprite_slot_view(k).ai_state() {
            PICK_TARGET => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let j = usize::from(self.sprite_slot_view(k).direction());
                    let x = self
                        .game_state
                        .player
                        .follower_link
                        .x()
                        .wrapping_add(SPRITE_D0_LYNEL_X_TARGETS[j] as i16 as u16);
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_a(x as u8);
                    sprite.set_b((x >> 8) as u8);
                    let y = self
                        .game_state
                        .player
                        .follower_link
                        .y()
                        .wrapping_add(SPRITE_D0_LYNEL_Y_TARGETS[j] as i16 as u16);
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_c(y as u8);
                    sprite.set_e((y >> 8) as u8);
                    sprite.add_ai_state(1);
                    sprite.set_delay_main(80);
                }
                let idx = usize::from(
                    (self.sprite_slot_view(k).subtype2() & 4)
                        | self.sprite_slot_view(k).direction(),
                );
                self.sprite_slot_view_mut(k).set_graphics(SPRITE_D0_LYNEL_LOCAL_GRAPHICS[idx]);
            }
            MOVE_TO_TARGET => {
                if self.sprite_slot_view(k).delay_main() != 0 {
                    if (((k as u8) ^ self.game_state.frame.frame_counter) & 3) == 0 {
                        let x = u16::from(self.sprite_slot_view(k).a())
                            | (u16::from(self.sprite_slot_view(k).b()) << 8);
                        let y = u16::from(self.sprite_slot_view(k).c())
                            | (u16::from(self.sprite_slot_view(k).e()) << 8);
                        if x.wrapping_sub(self.game_state.sprites.workspace.current_sprite_x())
                            .wrapping_add(5)
                            < 10
                            && y.wrapping_sub(self.game_state.sprites.workspace.current_sprite_y())
                                .wrapping_add(5)
                                < 10
                        {
                            self.lynel_increment_state(k);
                            return;
                        }
                        let pt = self.sprite_project_speed_towards_location(k, x, y, 24);
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.set_x_velocity(pt.x);
                        sprite.set_y_velocity(pt.y);
                    }
                    self.sprite_move_xy(k);
                    if self.sprite_check_tile_collision(k) != 0 {
                        self.lynel_increment_state(k);
                        return;
                    }
                    self.sprite_slot_view_mut(k).add_subtype2(1);
                    let idx = usize::from(
                        (self.sprite_slot_view(k).subtype2() & 4)
                            | self.sprite_slot_view(k).direction(),
                    );
                    self.sprite_slot_view_mut(k).set_graphics(SPRITE_D0_LYNEL_LOCAL_GRAPHICS[idx]);
                } else {
                    self.lynel_increment_state(k);
                }
            }
            BREATHE_FIRE => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    // ROM Sprite_D0_Lynel $1D:8745: `JSL GetRandomNumber : AND : ADC` consumes the RNG carry-out (the C port drops it).
                    let delay = self.get_random_number_with_carry().masked_adc(15, 16);
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_delay_main(delay);
                    sprite.set_ai_state(PICK_TARGET);
                    return;
                }
                if self.sprite_slot_view(k).delay_main() == 16 {
                    let j = self.sprite_spawn_fire_phlegm(k);
                    if j >= 0 && self.game_state.inventory.items.shield_type() != 3 {
                        let value = 0;
                        self.sprite_slot_view_mut(j as usize).set_flags5(value);
                    }
                }
                let value =
                    SPRITE_D0_LYNEL_ATTACK_GFX[self.sprite_slot_view(k).direction() as usize];
                self.sprite_slot_view_mut(k).set_graphics(value);
                self.sprite_check_tile_collision(k);
            }
            _ => {}
        }
    }

    fn lynel_increment_state(&mut self, k: usize) {
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.add_ai_state(1);
        sprite.set_delay_main(32);
    }

    // -----------------------------------------------------------------------
    pub(super) fn buzz_blob_draw(&mut self, k: usize) {
        // $06:D953..D9BF; the DC66 shadow body remains separately owned.

        let Some((info_x, info_y, info_flags)) = self.sprite_prep_oam_coord_or_double_ret(k) else {
            return;
        };

        let mut info = PrepOamCoordsRet {
            x: info_x,
            y: info_y,
            r4: 0,
            flags: info_flags,
        };
        let mut oam = self.game_state.oam.current_pointer_usize();
        let g = usize::from(self.sprite_slot_view(k).graphics());
        for i in (0..3).rev() {
            let ch = BUZZ_BLOB_DRAW_CHARS[g * 3 + i];

            self.set_oam_helper0_at(
                oam,
                info_x.wrapping_add(BUZZ_BLOB_DRAW_X_OFFSETS[i]),
                info_y.wrapping_add(BUZZ_BLOB_DRAW_Y_OFFSETS[i] as u16),
                ch,
                BUZZ_BLOB_DRAW_FL[g * 3 + i] | info_flags,
                BUZZ_BLOB_DRAW_EXT[i],
            );
            if ch == 0 {
                self.oam_state_mut().hide_entry(oam);
            }
            oam += 4;
        }

         // JMP's LDA #10 prefix; DC66 is already priced.
        self.sprite_draw_shadow_custom(k, &mut info, 10);
    }

    // -----------------------------------------------------------------------
    pub(super) fn cukeman_draw(&mut self, k: usize) {
        self.draw_animation_frame(k, &CUKEMAN_DRAW_FRAMES);
    }

    // -----------------------------------------------------------------------
    pub(in crate::zelda_rtl) fn hokbok_draw(&mut self, k: usize) {
        let Some((info_x, mut y, info_flags)) = self.sprite_prep_oam_coord_or_double_ret(k) else {
            return;
        };
        let mut info = PrepOamCoordsRet {
            x: info_x,
            y,
            r4: 0,
            flags: info_flags,
        };
        let mut oam = self.game_state.oam.current_pointer_usize() + 12;
        let d = self.sprite_slot_view(k).b();
        for i in (0..=self.sprite_slot_view(k).a()).rev() {
            let ch =
                (if i == 0 { 0xa2u8 } else { 0xa0u8 }).wrapping_sub(if d < 7 { 0x20 } else { 0 });
            self.set_oam_helper0_at(oam, info_x, y, ch, info_flags, 2);
            y = y.wrapping_sub(u16::from(d));
            oam = oam.wrapping_sub(4);
        }
        // ROM $1D:C7E6
        self.sprite_draw_shadow_custom(k, &mut info, 10);
    }

    // -----------------------------------------------------------------------
    pub(super) fn snap_dragon_draw(&mut self, k: usize) {
        // $06:9E02..9E1E and the actual DC64 selector; DC66 stays separate.

        let mut info = self.draw_animation_frame(k, &SNAP_DRAGON_DRAW_FRAMES);

        self.sprite_draw_shadow_custom(k, &mut info, 10);
    }

    // -----------------------------------------------------------------------
    pub(super) fn lynel_draw(&mut self, k: usize) {
        let mut info = self.draw_animation_frame(k, &LYNEL_DRAW_FRAMES);
        // ROM $1D:889C
        self.sprite_draw_shadow_custom(k, &mut info, 10);
    }

    // -----------------------------------------------------------------------
    pub(super) fn sprite_17_hoarder(&mut self, k: usize) {
        if self.sprite_slot_view(k).ai_state() != 0 {
            self.sprite_hoarder_frantic(k);
        } else {
            self.sprite_hoarder_covered(k);
        }
    }

    // -----------------------------------------------------------------------
    pub(super) fn sprite_hoarder_covered(&mut self, k: usize) {
        self.covered_rupee_crab_draw(k);

        if self.sprite_return_if_inactive(k) {
            return;
        }

        self.sprite_slot_view_mut(k).set_graphics(0);
        let (dir, pt) = self.sprite_direction_and_offset_to_face_link(k);

        let dir = usize::from(dir);
        if self.sprite_slot_view(k).delay_main()!=0 {  }
        else {
            if pt.y.wrapping_add(0x30)>=0x60 {  }
            else {
                if pt.x.wrapping_add(0x20)>=0x40 {  }
            }
        }
        if self.sprite_slot_view(k).delay_main() != 0
            || (pt.y.wrapping_add(0x30) < 0x60 && pt.x.wrapping_add(0x20) < 0x40)
        {
            if self.sprite_slot_view(k).delay_main() == 0 {
                self.sprite_slot_view_mut(k).set_delay_main(32);
            }
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_x_velocity(SPRITE_HOARDER_COVERED_LOCAL_X_VELOCITIES[dir] as u8);
            sprite.set_y_velocity(SPRITE_HOARDER_COVERED_LOCAL_Y_VELOCITIES[dir] as u8);
            if self.sprite_slot_view(k).wall_collision() == 0 {
                // ROM $06:A8AD
                self.sprite_move_xy(k);
            }

            self.sprite_check_tile_collision2(k);

            self.sprite_check_damage_from_link(k);

            self.sprite_slot_view_mut(k).add_subtype2(1);
            let value = SPRITE_HOARDER_COVERED_LOCAL_GRAPHICS
                [usize::from(self.sprite_slot_view(k).subtype2() >> 1) & 3];
            self.sprite_slot_view_mut(k).set_graphics(value);
        }

        if self.sprite_slot_view(k).sprite_type()!=0x3e {  }
        else {  if self.game_state.inventory.items.gloves()<1 {  } }
        if self.sprite_slot_view(k).sprite_type() != 0x3e
            || self.game_state.inventory.items.gloves() >= 1
        {
            self.sprite_check_if_lifted_permissive(k);
        }

        if self.sprite_slot_view(k).state() != 9 {

            let value = if self.sprite_slot_view(k).sprite_type() == 0x17 {
                2
            } else {
                1
            };
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_c(value);
            sprite.set_sprite_type(0xec);
            sprite.and_oam_flags(!1);
            sprite.set_graphics(0);
            let mut info = SpriteSpawnInfo::default();
            let j = self.sprite_spawn_dynamically(k, 0x3e, &mut info);

            if j >= 0 {
                let j = j as usize;
                self.sprite_set_spawned_coordinates(j, &info);

                let mut slot = self.sprite_slot_view_mut(j);
                slot.and_flags2(!0x80);
                slot.set_delay_aux2(128);
                slot.set_oam_flags(9);
                slot.set_ai_state(9);
            }
        }

    }

    // -----------------------------------------------------------------------
    pub(super) fn sprite_hoarder_frantic(&mut self, k: usize) {
        self.sprite_draw_single_large(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        if self.sprite_return_if_recoiling(k) {
            return;
        }
        self.sprite_check_damage_from_link(k);
        if self.sprite_slot_view(k).delay_aux2() == 0 {
            self.sprite_check_damage_to_link(k);
        }
        self.sprite_slot_view_mut(k).add_subtype2(1);
        let mut j = usize::from(self.sprite_slot_view(k).subtype2() >> 1) & 3;
        self.sprite_slot_view_mut(k).set_graphics(SPRITE_HOARDER_FRANTIC_LOCAL_GRAPHICS[j]);
        let value =
            (self.sprite_slot_view(k).oam_flags() & !0x40) | SPRITE_HOARDER_FRANTIC_OAM_FLAGS[j];
        self.sprite_slot_view_mut(k).set_oam_flags(value);
        if self.sprite_slot_view(k).wall_collision() != 0 {
            self.sprite_slot_view_mut(k).set_delay_aux4(16);
            j = usize::from(self.get_random_number() & 3);
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_x_velocity(SPRITE_HOARDER_FRANTIC_LOCAL_X_VELOCITIES[j] as u8);
            sprite.set_y_velocity(SPRITE_HOARDER_FRANTIC_LOCAL_Y_VELOCITIES[j] as u8);
        } else {
            // ROM $06:A96B
            self.sprite_move_xy(k);
        }
        self.sprite_check_tile_collision2(k);
        if self.sprite_slot_view(k).delay_aux4() == 0
            && (((k as u8) ^ self.game_state.frame.frame_counter) & 31) == 0
        {
            let pt = self.sprite_project_speed_towards_link(k, 16);
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_y_velocity(pt.y.wrapping_neg());
            sprite.set_x_velocity(pt.x.wrapping_neg());
        }
        if (self.game_state.frame.frame_counter & 1) != 0 {
            return;
        }

        self.sprite_slot_view_mut(k).add_g(1);
        let (end, typ) = if self.sprite_slot_view(k).g() == 192 {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_delay_main(15);
            sprite.set_state(6);
            sprite.add_flags2(4);
            (1, 0xd9)
        } else {
            if (self.sprite_slot_view(k).g() & 15) != 0 {
                return;
            }
            (
                0,
                if self.sprite_slot_view(k).head_direction() == 6 {
                    0xdb
                } else {
                    0xd9
                },
            )
        };
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically_ex(k, typ, &mut info, end);
        if j >= 0 {
            let j = j as usize;
            self.sprite_slot_view_mut(k).add_head_direction(1);
            self.sprite_set_spawned_coordinates(j, &info);
            self.sprite_set_x(j, info.r0_x.wrapping_add(8));
            let mut slot = self.sprite_slot_view_mut(j);
            slot.set_z_velocity(32);
            slot.set_delay_aux4(16);
            let pt = self.sprite_project_speed_towards_link(j, 16);
            let mut slot = self.sprite_slot_view_mut(j);
            slot.set_y_velocity(!pt.y);
            slot.set_x_velocity(!pt.x);
            self.sprite_sfx_queue_sfx3_with_pan(k, 0x30);
        }
    }

    // -----------------------------------------------------------------------
    pub(super) fn sprite_ec_thrown_item(&mut self, k: usize) {
        if self.game_state.sprites.system.chr_halfslot_state() < 3 {
            if !self.game_state.oam.has_sprite_sorting() {  }
            else {  if self.sprite_slot_view(k).floor() == 0 {  } }
            if self.game_state.oam.has_sprite_sorting() && self.sprite_slot_view(k).floor() != 0 {
                let spr_slot = 0x2c + (k & 3);
                self.oam_state_mut()
                    .set_current_pointer((0x0800 + spr_slot * 4) as u16);
                self.oam_state_mut()
                    .set_current_extended_pointer((0x0a20 + spr_slot) as u16);
            }

            let projectile_flag = self.sprite_slot_view(k).state();
            self.sprite_slot_view_mut(k).set_ignore_projectile(projectile_flag);
            if self.sprite_slot_view(k).c() >= 6 {
                self.sprite_draw_thrown_item_gigantic(k);

            } else {
                self.sprite_draw_single_large(k);

                let oam = self.game_state.oam.current_pointer_usize();
                let t = self
                    .game_state
                    .world
                    .location
                    .indoor_flag
                    .wrapping_add(self.game_state.world.region.dark_world_region_index());
                let j = usize::from(self.sprite_slot_view(k).c());

                let charnum = THROWABLE_SCENERY_CHARS[j + if t >= 2 { 6 } else { 0 }];
                self.oam_state_mut().set_entry_char(oam, charnum);
                self.oam_state_mut()
                    .merge_entry_flags(oam, 0xf0, THROWABLE_SCENERY_FLAGS[j]);
                let value = (self.sprite_slot_view(k).oam_flags() & 0xc0)
                    | (self.game_state.oam.entry_flags(oam) & 0x0f);
                self.sprite_slot_view_mut(k).set_oam_flags(value);
            }
        }

        if self.sprite_slot_view(k).state() == 9 {
            if self.sprite_return_if_inactive(k) {
                return;
            }

            self.throwable_scenery_interact_with_sprites_and_tiles(k);
        }

    }

    // -----------------------------------------------------------------------
    pub(super) fn covered_rupee_crab_draw(&mut self, k: usize) {
        let Some((info_x, info_y, info_flags)) = self.sprite_prep_oam_coord_or_double_ret(k) else {
            return;
        };

        if self.game_state.sprites.system.chr_halfslot_state() >= 3 {
            return;
        }

        let mut oam = self.game_state.oam.current_pointer_usize();
        let r7 = if self.sprite_slot_view(k).sprite_type() == 0x17 {
            2
        } else {
            0
        };

        let r6 = usize::from(self.sprite_slot_view(k).graphics()) * 2;
        for i in (0..2).rev() {
            let j = i + r6;

            let ch = COVERED_RUPEE_CRAB_DRAW_CHARS[j];

            self.set_oam_helper0_at(
                oam,
                info_x,
                info_y.wrapping_add(COVERED_RUPEE_CRAB_DRAW_Y_OFFSETS[j] as i16 as u16),
                ch.wrapping_add(if ch == 0x44 { r7 } else { 0 }),
                (info_flags & !1) | COVERED_RUPEE_CRAB_DRAW_FL[j],
                2,
            );
            oam += 4;
        }

    }

    // -----------------------------------------------------------------------
    pub(super) fn sprite_0_f_octoballoon(&mut self, k: usize) {
        let value =
            SPRITE_0_F_OCTOBALLOON_Z[usize::from((self.sprite_slot_view(k).subtype2() >> 3) & 7)];

        self.sprite_slot_view_mut(k).set_z(value);
        self.octoballoon_draw(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        if self.sprite_slot_view(k).delay_main() == 0 {
            self.sprite_slot_view_mut(k).set_delay_main(3);
            if !self.octoballoon_find() {
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_state(6);
                sprite.set_hit_timer(0);
                sprite.set_delay_main(15);
                return;
            }
        }
        if self.sprite_return_if_recoiling(k) {
            return;
        }
        self.sprite_slot_view_mut(k).add_subtype2(1);
        if ((k as u8) ^ self.game_state.frame.frame_counter) & 15 == 0 {
            let pt = self.sprite_project_speed_towards_link(k, 4);
            let dx = self.sprite_slot_view(k).x_velocity().wrapping_sub(pt.x);
            if dx != 0 {
                let value = self
                    .sprite_slot_view(k)
                    .x_velocity()
                    .wrapping_add(if sign8(dx) { 1 } else { 0xff });
                self.sprite_slot_view_mut(k).set_x_velocity(value);
            }
            let dy = self.sprite_slot_view(k).y_velocity().wrapping_sub(pt.y);
            if dy != 0 {
                let value = self
                    .sprite_slot_view(k)
                    .y_velocity()
                    .wrapping_add(if sign8(dy) { 1 } else { 0xff });
                self.sprite_slot_view_mut(k).set_y_velocity(value);
            }
        }
        // ROM $06:D716
        self.sprite_move_xy(k);
        if self.sprite_check_damage_to_link(k) {
            self.octoballoon_recoil_link(k);
        }
        self.sprite_check_damage_from_link(k);
        let _ = self.sprite_check_tile_collision(k);
        self.sprite_bounce_off_wall(k);
    }

    // -----------------------------------------------------------------------
    pub(super) fn sprite_10_octoballoon_baby(&mut self, k: usize) {
        if self.sprite_slot_view(k).subtype2() == 0 {
            self.sprite_slot_view_mut(k).set_state(0);
        }
        if self.sprite_slot_view(k).subtype2() >= 64
            || (self.sprite_slot_view(k).subtype2() & 1) == 0
        {
            // ROM $06:D863
            self.sprite_draw_single_small(k);
        }
        if self.sprite_return_if_inactive(k) {
            return;
        }
        self.sprite_slot_view_mut(k).subtract_subtype2(1);
        // ROM $06:D86C JSR $06:FF78; the nonzero body stays unpriced.
        if self.sprite_return_if_recoiling(k) {
            return;
        }
        self.sprite_slot_view_mut(k).subtract_z_velocity(1);
        // ROM $06:D872
        self.sprite_move_z(k);
        if sign8(self.sprite_slot_view(k).z()) {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_z(0);
            sprite.set_z_velocity(16);
        }
        // ROM $06:D882
        self.sprite_move_xy(k);
        let _ = self.sprite_check_tile_collision(k);
        self.sprite_bounce_off_wall(k);
        self.sprite_check_damage_to_and_from_link(k);
    }

    // -----------------------------------------------------------------------
    pub(in crate::zelda_rtl) fn sprite_0_d_buzzblob(&mut self, k: usize) {
        // $06:D89A..D8E4: prefix ends at the MoveXY call. A suspended
        // X-subpixel child resumes at buzzblob_after_movement, without this prefix.

        if self.sprite_slot_view(k).delay_aux1() != 0 {
            let value = (self.sprite_slot_view(k).object_priority() & 0xf1)
                | SPRITE_0_D_BUZZBLOB_OBJ_PRIO
                    [usize::from((self.sprite_slot_view(k).delay_aux1() >> 1) & 3)];
            self.sprite_slot_view_mut(k).set_object_priority(value);
        }

        self.sprite_cukeman(k);

        self.buzz_blob_draw(k);


        let value = SPRITE_0_D_BUZZBLOB_LOCAL_GRAPHICS
            [usize::from((self.sprite_slot_view(k).subtype2() >> 3) & 3)]
            + if self.sprite_slot_view(k).delay_aux1() != 0 {
                3
            } else {
                0
            };
        self.sprite_slot_view_mut(k).set_graphics(value);
        if self.sprite_return_if_inactive(k) {
            return;
        }

        if self.sprite_return_if_recoiling(k) {
            return;
        }

        self.sprite_slot_view_mut(k).add_subtype2(1);
        if self.sprite_slot_view(k).delay_main() == 0 {
            self.buzzblob_select_new_direction(k);
        }

        if self.sprite_slot_view(k).delay_aux1() == 0 {
            self.sprite_move_xy(k);
        }
        self.buzzblob_after_movement(k);
    }

    pub(in crate::zelda_rtl) fn buzzblob_after_movement(&mut self, k: usize) {
        let _ = self.sprite_check_tile_collision(k);

        self.sprite_bounce_off_wall(k);

        self.sprite_check_damage_to_and_from_link(k);
    }

    // -----------------------------------------------------------------------
    pub(super) fn sprite_08_octorok(&mut self, k: usize) {
        let mut j = self.sprite_slot_view(k).direction();
        if self.sprite_slot_view(k).delay_aux1() != 0 {
            self.sprite_slot_view_mut(k).set_direction(SPRITE_08_OCTOROK_DIRECTIONS[usize::from(j)]);
        }


        let value = (self.sprite_slot_view(k).oam_flags() & !0x40)
            | SPRITE_08_OCTOROK_OAM_FLAGS[usize::from(j)]
            | if self.sprite_slot_view(k).graphics() == 7 {
                0x40
            } else {
                0
            };
        self.sprite_slot_view_mut(k).set_oam_flags(value);
        self.octorock_draw(k);

        self.sprite_slot_view_mut(k).set_direction(j);

        if self.sprite_return_if_inactive(k) {
            return;
        }

        if self.sprite_return_if_recoiling(k) {
            return;
        }

        // ROM $06:D3AD
        self.sprite_move_xy(k);

        self.sprite_check_damage_to_and_from_link(k);

        if (self.sprite_slot_view(k).ai_state() & 1) == 0 {
            self.sprite_slot_view_mut(k).add_subtype2(1);
            let value = ((self.sprite_slot_view(k).subtype2() >> 3) & 3)
                | ((self.sprite_slot_view(k).direction() & 2) << 1);
            self.sprite_slot_view_mut(k).set_graphics(value);
            if self.sprite_slot_view(k).delay_main() == 0 {
                self.sprite_slot_view_mut(k).add_ai_state(1);
                let value = if self.sprite_slot_view(k).sprite_type() == 8 {
                    60
                } else {
                    160
                };
                self.sprite_slot_view_mut(k).set_delay_main(value);
            } else {
                j = self.sprite_slot_view(k).direction();
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_x_velocity(SPRITE_08_OCTOROK_LOCAL_X_VELOCITIES[usize::from(j)] as u8);
                sprite.set_y_velocity(SPRITE_08_OCTOROK_LOCAL_Y_VELOCITIES[usize::from(j)] as u8);
                let collision = self.sprite_check_tile_collision(k);

                if collision != 0 {
                    self.sprite_slot_view_mut(k).xor_direction(1);
                }
            }
            return;
        }

        {
             self.sprite_zero_velocity_xy(k);
        }

        if self.sprite_slot_view(k).delay_main() == 0 {
            let _old_direction = self.sprite_slot_view(k).direction();
            self.sprite_slot_view_mut(k).add_ai_state(1);
            // ROM $86D416: `AND #$3F : ADC #$30` inherits the RNG routine's
            // final LSR carry (oracle sample 0x8D/C=1 wrote 0x3E at route
            // frame 71350).
            let delay = self.get_random_number_with_carry().masked_adc(0x3f, 48);
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_delay_main(delay);
            sprite.set_direction(sprite.view().delay_main() & 3);

            // EOR after a non-equal CMP cannot be zero; $D430 is unreachable.

        } else {
            match self.sprite_slot_view(k).sprite_type() {
                8 => {
                    j = self.sprite_slot_view(k).delay_main();
                    if j == 28 {
                        self.octorok_fire_loogie(k);

                    }

                    self.sprite_slot_view_mut(k).set_c(OCTOROK_SPIT_POSE_BY_DELAY[usize::from(j >> 3)]);
                }
                10 => {
                    j = self.sprite_slot_view(k).delay_main();
                    if j < 128 {
                        if (j & 15) == 0 {
                            let value = SPRITE_08_OCTOROK_NEXT_DIR
                                [usize::from(self.sprite_slot_view(k).direction())];
                            self.sprite_slot_view_mut(k).set_direction(value);
                        }

                        if (j & 15) == 8 {
                            self.octorok_fire_loogie(k);
                        }
                    }

                    self.sprite_slot_view_mut(k).set_c(FOUR_WAY_OCTOROK_SPIT_POSE_BY_DELAY[usize::from(j >> 4)]);
                }
                _ => {}
            }
        }
    }

    // -----------------------------------------------------------------------
    pub(super) fn sprite_0_c_octorok_stone(&mut self, k: usize) {
        if self.sprite_slot_view(k).state() == 6 {
            self.sprite_draw_octorok_stone_crumbling(k);

            if self.sprite_return_if_paused(k) {
                return;
            }

            if self.sprite_slot_view(k).delay_main() == 30 {
                self.sprite_sfx_queue_sfx2_with_pan(k, 0x1f);
            }

        } else {
            self.sprite_draw_single_large(k);

            if self.sprite_return_if_inactive(k) {
                return;
            }

            self.sprite_check_damage_to_link(k);
            // ROM $06:D5DD

            self.sprite_move_xy(k);

            if (((k as u8) ^ self.game_state.frame.frame_counter) & 3) == 0 {
                let collided = self.sprite_check_tile_collision(k) != 0;

                if collided {  self.sprite_func3(k); }
            }

        }
    }

    // -----------------------------------------------------------------------
    pub(super) fn sprite_0_e_snapdragon(&mut self, k: usize) {
        const CHOOSE_DIRECTION: u8 = 0;
        const HOP: u8 = 1;

        let value = self.sprite_slot_view(k).b().wrapping_add(
            SPRITE_0_E_SNAPDRAGON_LOCAL_GRAPHICS[usize::from(self.sprite_slot_view(k).direction())],
        );

        self.sprite_slot_view_mut(k).set_graphics(value);
        self.snap_dragon_draw(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        if self.sprite_return_if_recoiling(k) {
            return;
        }
        self.sprite_check_damage_to_and_from_link(k);
        self.sprite_slot_view_mut(k).set_b(0);
        match self.sprite_slot_view(k).ai_state() {
            CHOOSE_DIRECTION => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.sprite_slot_view_mut(k).add_ai_state(1);
                    let value = SPRITE_0_E_SNAPDRAGON_DELAY
                        [usize::from((self.get_random_number() & 12) >> 2)];
                    self.sprite_slot_view_mut(k).set_delay_main(value);
                    let new_a = self.sprite_slot_view(k).a().wrapping_sub(1);
                    self.sprite_slot_view_mut(k).set_a(new_a);
                    if sign8(new_a) {
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.set_a(3);
                        sprite.set_delay_main(96);
                        sprite.add_c(1);
                        let value =
                            self.sprite_is_below_link(k).a * 2 + self.sprite_is_right_of_link(k).a;
                        self.sprite_slot_view_mut(k).set_direction(value);
                    } else {
                        let direction = self.get_random_number() & 3;
                        self.sprite_slot_view_mut(k).set_direction(direction);
                    }
                } else if (self.sprite_slot_view(k).delay_main() & 0x18) != 0 {
                    self.sprite_slot_view_mut(k).add_b(1);
                }
            }
            HOP => {
                self.sprite_slot_view_mut(k).add_b(1);
                self.sprite_move_xy(k);
                if self.sprite_check_tile_collision(k) != 0 {
                    self.sprite_slot_view_mut(k).xor_direction(3);
                }
                let j = usize::from(
                    self.sprite_slot_view(k).direction()
                        + if self.sprite_slot_view(k).c() != 0 {
                            4
                        } else {
                            0
                        },
                );
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_x_velocity(SPRITE_0_E_SNAPDRAGON_LOCAL_X_VELOCITIES[j] as u8);
                sprite.set_y_velocity(SPRITE_0_E_SNAPDRAGON_LOCAL_Y_VELOCITIES[j] as u8);
                self.sprite_move_z(k);
                self.sprite_slot_view_mut(k).subtract_z_velocity(4);
                if sign8(self.sprite_slot_view(k).z()) {
                    self.sprite_slot_view_mut(k).set_z(0);
                    if self.sprite_slot_view(k).delay_main() == 0 {
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.set_ai_state(CHOOSE_DIRECTION);
                        sprite.set_c(0);
                        sprite.set_delay_main(63);
                    } else {
                        self.sprite_slot_view_mut(k).set_z_velocity(20);
                    }
                }
            }
            _ => {}
        }
    }

    // -----------------------------------------------------------------------
    pub(super) fn sprite_11_hinox(&mut self, k: usize) {
        const CHOOSE_ACTION: u8 = 0;
        const WALK: u8 = 1;
        const THROW_BOMB: u8 = 2;

        self.hinox_draw(k);

        if self.sprite_return_if_inactive(k) {
            return;
        }

        if self.sprite_slot_view(k).f() != 0 {
            self.hinox_face_link(k);

            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_ai_state(THROW_BOMB);
            sprite.set_delay_main(48);
        }

        if self.sprite_return_if_recoiling(k) {
            return;
        }

        self.sprite_check_damage_to_and_from_link(k);


        match self.sprite_slot_view(k).ai_state() {
            CHOOSE_ACTION => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let random = self.get_random_number();

                    if (random & 3) == 0 {
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.set_ai_state(THROW_BOMB);
                        sprite.set_delay_main(64);
                    } else {
                        self.sprite_slot_view_mut(k).add_c(1);
                        if self.sprite_slot_view(k).c() == 4 {
                            self.sprite_slot_view_mut(k).set_c(0);
                            self.hinox_face_link(k);
                        } else {
                            let random = self.get_random_number();

                            let idx = usize::from(
                                self.sprite_slot_view(k).direction() * 2
                                    + (random & 1),
                            );
                            self.hinox_set_direction(k, HINOX_RANDOM_DIRECTIONS[idx]);
                        }
                    }
                }
            }
            WALK => {
                if self.sprite_slot_view(k).delay_main() != 0 {
                    let new_a = self.sprite_slot_view(k).a().wrapping_sub(1);
                    self.sprite_slot_view_mut(k).set_a(new_a);
                    if sign8(new_a) {
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.set_a(11);
                        sprite.increment_subtype2();
                    }

                    self.sprite_move_xy(k);

                    self.sprite_check_tile_collision2(k);
                    let collision = self.sprite_slot_view(k).wall_collision();

                    if collision == 0 {
                        let actor = self.sprite_slot_view(k);
                        let pose = HinoxPose::walk(actor.direction(), actor.subtype2());
                        self.sprite_slot_view_mut(k).set_pose(pose);
                        return;
                    }

                }

                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_delay_main(16);
                sprite.set_ai_state(CHOOSE_ACTION);
            }
            THROW_BOMB => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_ai_state(CHOOSE_ACTION);
                    sprite.set_delay_main(2);
                    return;
                }

                if self.sprite_slot_view(k).delay_main() == 32 {
                    let mut info = SpriteSpawnInfo::default();
                    let j = self.sprite_spawn_dynamically(k, 0x4a, &mut info);

                    if j >= 0 {
                        let j = j as usize;
                        self.sprite_transmute_to_bomb(j);

                        self.sprite_slot_view_mut(j).set_delay_aux1(64);
                        let i = usize::from(self.sprite_slot_view(k).direction());
                        self.sprite_set_x(
                            j,
                            info.r0_x
                                .wrapping_add_signed(i16::from(HINOX_BOMB_X_OFFSETS[i])),
                        );
                        self.sprite_set_y(
                            j,
                            info.r2_y
                                .wrapping_add_signed(i16::from(HINOX_BOMB_Y_OFFSETS[i])),
                        );
                        let mut slot = self.sprite_slot_view_mut(j);
                        slot.set_x_velocity(HINOX_BOMB_X_VELOCITIES[i] as u8);
                        slot.set_y_velocity(HINOX_BOMB_Y_VELOCITIES[i] as u8);
                        slot.set_z_velocity(40);
                    }

                } else {
                    let actor = self.sprite_slot_view(k);
                    let pose = HinoxPose::bomb(actor.direction(), actor.delay_main());
                    self.sprite_slot_view_mut(k).set_pose(pose);
                }
            }
            _ => {}
        }
    }

    // -----------------------------------------------------------------------
    pub(super) fn sprite_4_e_popo(&mut self, k: usize) {
        const REST: u8 = 0;
        const CHOOSE_VELOCITY: u8 = 1;
        const MOVE: u8 = 2;

        self.bot_draw(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        if self.sprite_return_if_recoiling(k) {
            return;
        }
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.add_subtype2(1);
        sprite.set_a((sprite.view().subtype2() >> 4) & 3);
        self.sprite_check_damage_to_and_from_link(k);
        match self.sprite_slot_view(k).ai_state() {
            REST => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_ai_state(CHOOSE_VELOCITY);
                    sprite.set_delay_main(105);
                }
            }
            CHOOSE_VELOCITY => {
                self.sprite_slot_view_mut(k).add_subtype2(1);
                if self.sprite_slot_view(k).delay_main() == 0 {
                    // ROM $85B84B: `AND #$3F : ADC #$80` inherits the RNG
                    // routine's final LSR carry (oracle sample 0x43/C=1 wrote
                    // 0x84 at route frame 84855).
                    let delay = self.get_random_number_with_carry().masked_adc(63, 128);
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_delay_main(delay);
                    sprite.add_ai_state(1);
                    let j = usize::from(self.get_random_number() & 15);
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_x_velocity(((i16::from(CUCCO_CALM_CIRCLE_X_VELOCITIES[j])) << 2) as u8);
                    sprite.set_y_velocity(((i16::from(CUCCO_CALM_CIRCLE_Y_VELOCITIES[j])) << 2) as u8);
                }
            }
            MOVE => {
                self.sprite_slot_view_mut(k).add_subtype2(1);
                if self.sprite_slot_view(k).delay_main() != 0 {
                    if (((k as u8) ^ self.game_state.frame.frame_counter)
                        & self.sprite_slot_view(k).b())
                        != 0
                    {
                        // ROM $05:B88D JSL $06:E496
                        let _ = self.sprite_check_tile_collision(k);
                        return;
                    }
                    // ROM $05:B885
                    self.sprite_move_xy(k);
                    if self.sprite_slot_view(k).wall_collision() == 0 {
                        // ROM $05:B88D JSL $06:E496
                        let _ = self.sprite_check_tile_collision(k);
                        return;
                    }
                }
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_ai_state(REST);
                sprite.set_delay_main(80);
            }
            _ => {}
        }
    }

    // -----------------------------------------------------------------------
    pub(super) fn sprite_4_d_toppo(&mut self, k: usize) {
        const PICK_TILE: u8 = 0;
        const STIR: u8 = 1;
        const EMERGE: u8 = 2;
        const LEAP: u8 = 3;
        const HIDE: u8 = 4;
        const FLUSTERED: u8 = 5;

        if self.sprite_slot_view(k).ai_state() != PICK_TILE {
            self.sprite_slot_view_mut(k).or_object_priority(0x30);
            self.toppo_draw(k);
        }
        if self.sprite_return_if_inactive(k) {
            return;
        }
        match self.sprite_slot_view(k).ai_state() {
            PICK_TILE => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_ai_state(STIR);
                    sprite.set_delay_main(8);
                    let j = usize::from(self.get_random_number() & 3);
                    let x = u16::from(self.sprite_slot_view(k).a())
                        | (u16::from(self.sprite_slot_view(k).b()) << 8);
                    let y = u16::from(self.sprite_slot_view(k).c())
                        | (u16::from(self.sprite_slot_view(k).head_direction()) << 8);
                    self.sprite_set_x(k, x.wrapping_add(SPRITE_4_D_TOPPO_X_OFFS[j] as i16 as u16));
                    self.sprite_set_y(k, y.wrapping_add(SPRITE_4_D_TOPPO_Y_OFFS[j] as i16 as u16));
                }
            }
            STIR => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_ai_state(EMERGE);
                    sprite.set_delay_main(16);
                } else {
                    let graphics = (self.sprite_slot_view(k).delay_main() >> 2) & 1;
                    self.sprite_slot_view_mut(k).set_graphics(graphics);
                    self.toppo_verify_tile(k);
                }
            }
            EMERGE => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_ai_state(LEAP);
                    sprite.set_z_velocity(64);
                }
                self.sprite_slot_view_mut(k).set_graphics(2);
                self.toppo_verify_tile(k);
            }
            LEAP => {
                self.sprite_check_damage_to_and_from_link(k);
                self.sprite_move_z(k);
                self.sprite_slot_view_mut(k).subtract_z_velocity(2);
                if sign8(self.sprite_slot_view(k).z()) {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_z(0);
                    sprite.set_ai_state(HIDE);
                    sprite.set_delay_main(16);
                    self.toppo_verify_tile(k);
                }
            }
            HIDE => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_ai_state(PICK_TILE);
                    sprite.set_delay_main(32);
                } else {
                    let graphics = (self.sprite_slot_view(k).delay_main() >> 2) & 1;
                    self.sprite_slot_view_mut(k).set_graphics(graphics);
                }
                self.toppo_verify_tile(k);
            }
            FLUSTERED => self.toppo_flustered(k),
            _ => {}
        }
    }

    // -----------------------------------------------------------------------
    pub(super) fn toppo_verify_tile(&mut self, k: usize) {
        let x = self.sprite_get_x(k);
        let y = self.sprite_get_y(k);
        // ROM $05:BB88 JSL $06:E87B
        if self.probe_entity_tile_long(0, x, y).0 != NativeTile::GRASS {
            self.sprite_slot_view_mut(k).set_ai_state(5);
        }
    }

    // -----------------------------------------------------------------------
    pub(super) fn toppo_draw(&mut self, k: usize) {
        let Some((info_x, info_y, info_flags)) = self.sprite_prep_oam_coord_or_double_ret(k) else {
            return;
        };
        let mut oam = self.game_state.oam.current_pointer_usize();
        let g = usize::from(self.sprite_slot_view(k).graphics());
        let ybase = self
            .sprite_get_y(k)
            .wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_v_copy2());
        for i in (0..=2).rev() {
            let j = i + g * 3;
            let big = TOPPO_DRAW_BIG[j];
            let mut flags = TOPPO_DRAW_FLAGS[j] | info_flags;
            if big == 0 {
                flags = (flags & !0x0f) | 2;
            }
            let base_y = if big != 0 { info_y } else { ybase };
            self.set_oam_helper0_at(
                oam,
                info_x.wrapping_add(TOPPO_DRAW_X_OFFSETS[j] as i16 as u16),
                base_y.wrapping_add(TOPPO_DRAW_Y_OFFSETS[j] as i16 as u16),
                TOPPO_DRAW_CHARS[j],
                flags,
                big,
            );
            oam += 4;
        }
    }

    // -----------------------------------------------------------------------
    pub(super) fn toppo_flustered(&mut self, k: usize) {
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.set_flags2(130);
        sprite.set_ignore_projectile(130);
        sprite.set_flags3(73);
        if self.sprite_slot_view(k).subtype() == 0 {
            if self.sprite_check_damage_to_link(k) {
                self.game_state.messaging.dialogue_message_index.set_value(0x174);
                self.sprite_show_message_minimal_c();
                self.sprite_slot_view_mut(k).set_subtype(1);
            }
        } else if self.sprite_slot_view(k).subtype() < 16 {
            self.sprite_slot_view_mut(k).add_subtype(1);
        } else if self.sprite_slot_view(k).subtype() == 16 {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_flags5(0);
            sprite.set_state(6);
            sprite.set_delay_main(15);
            sprite.add_flags2(4);
            self.sprite_sfx_queue_sfx2_with_pan(k, 0x15);
            let mut info = SpriteSpawnInfo::default();
            let j = self.sprite_spawn_dynamically(k, 0x4d, &mut info);
            if j >= 0 {
                let j = j as usize;
                self.sprite_set_spawned_coordinates(j, &info);
                self.force_prize_drop(j, 6, 6);
            }
            self.sprite_slot_view_mut(k).add_subtype(1);
        }
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.add_subtype2(1);
        sprite.set_graphics(((sprite.view().subtype2() & 4) >> 2) + 3);
    }

    // -----------------------------------------------------------------------
    pub(super) fn sprite_4_c_geldman(&mut self, k: usize) {
        const REMEMBER_ORIGIN: u8 = 0;
        const POSITION: u8 = 1;
        const EMERGE: u8 = 2;
        const CHARGE: u8 = 3;
        const SUBMERGE: u8 = 4;

        if self.sprite_slot_view(k).ai_state() < EMERGE {
            self.sprite_prep_oam_coord(k);
        } else {
            self.gerudo_man_draw(k);
        }
        if self.sprite_return_if_inactive(k) {
            return;
        }
        if self.sprite_return_if_recoiling(k) {
            return;
        }
        self.sprite_slot_view_mut(k).set_ignore_projectile(1);
        match self.sprite_slot_view(k).ai_state() {
            REMEMBER_ORIGIN => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_x_low(sprite.view().a());
                    sprite.set_x_high(sprite.view().b());
                    sprite.set_y_low(sprite.view().c());
                    sprite.set_y_high(sprite.view().head_direction());
                    sprite.set_ai_state(POSITION);
                }
            }
            POSITION => {
                if (((k as u8) ^ self.game_state.frame.frame_counter) & 7) == 0
                    && self
                        .game_state
                        .player
                        .follower_link
                        .x()
                        .wrapping_sub(self.game_state.sprites.workspace.current_sprite_x())
                        .wrapping_add(0x30)
                        < 0x60
                    && self
                        .game_state
                        .player
                        .follower_link
                        .y()
                        .wrapping_sub(self.game_state.sprites.workspace.current_sprite_y())
                        .wrapping_add(0x30)
                        < 0x60
                {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_ai_state(EMERGE);
                    sprite.set_delay_main(31);
                }
            }
            EMERGE => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_ai_state(CHARGE);
                    sprite.set_delay_main(96);
                    self.sprite_apply_speed_towards_link(k, 16);
                } else {
                    let value = SPRITE_4_C_GELDMAN_EMERGE_GFX
                        [usize::from(self.sprite_slot_view(k).delay_main() >> 2)];
                    self.sprite_slot_view_mut(k).set_graphics(value);
                }
            }
            CHARGE => {
                self.sprite_slot_view_mut(k).set_ignore_projectile(0);
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_ai_state(SUBMERGE);
                    sprite.set_delay_main(8);
                } else {
                    let value = SPRITE_4_C_GELDMAN_PURSUE_GFX
                        [usize::from((self.sprite_slot_view(k).delay_main() >> 2) & 1)];
                    self.sprite_slot_view_mut(k).set_graphics(value);
                    self.sprite_check_damage_to_and_from_link(k);
                    self.sprite_move_xy(k);
                }
            }
            SUBMERGE => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_ai_state(REMEMBER_ORIGIN);
                    sprite.set_delay_main(16);
                } else {
                    let value = SPRITE_4_C_GELDMAN_SUBMERGE_GFX
                        [usize::from(self.sprite_slot_view(k).delay_main() >> 1)];
                    self.sprite_slot_view_mut(k).set_graphics(value);
                }
            }
            _ => {}
        }
    }

    // -----------------------------------------------------------------------
    pub(super) fn sprite_71_leever(&mut self, k: usize) {
        const BURROW: u8 = 0;
        const EMERGE: u8 = 1;
        const MOVE: u8 = 2;
        const SUBMERGE: u8 = 3;

        // Complete entry through the inactive child; AI/recoil suffix is
        // deliberately outside this prefix's instruction ownership.

        if self.sprite_slot_view(k).ai_state() != BURROW {
            self.leever_draw(k);

        } else {
            self.sprite_prep_oam_coord(k);
        }

        if self.sprite_slot_view(k).pause() != 0 {
            self.sprite_slot_view_mut(k).set_state(8);
        }

        if self.sprite_return_if_inactive(k) {
            return;
        }
        if self.sprite_return_if_recoiling(k) {
            return;
        }
        match self.sprite_slot_view(k).ai_state() {
            BURROW => {
                let projectile_flag = self.sprite_slot_view(k).delay_main();
                self.sprite_slot_view_mut(k).set_ignore_projectile(projectile_flag);
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_ai_state(EMERGE);
                    sprite.set_delay_main(127);
                } else {
                    self.sprite_apply_speed_towards_link(k, 16);
                    self.sprite_move_xy(k);
                    self.sprite_check_tile_collision2(k);
                }
            }
            EMERGE => {
                let projectile_flag = self.sprite_slot_view(k).delay_main();
                self.sprite_slot_view_mut(k).set_ignore_projectile(projectile_flag);
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.sprite_slot_view_mut(k).add_ai_state(1);
                    // ROM `AND #63 : ADC #160` inherits GetRandomInt's
                    // final-LSR carry (route frame 125288).
                    let delay = self.get_random_number_with_carry().masked_adc(63, 160);
                    self.sprite_slot_view_mut(k).set_delay_main(delay);
                    self.sprite_zero_velocity_xy(k);
                } else {
                    let value = SPRITE_71_LEEVER_EMERGE_GFX
                        [usize::from(self.sprite_slot_view(k).delay_main() >> 3)];
                    self.sprite_slot_view_mut(k).set_graphics(value);
                }
            }
            MOVE => {
                self.sprite_check_damage_to_and_from_link(k);
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.add_ai_state(1);
                    sprite.set_delay_main(127);
                } else {
                    if (self.sprite_slot_view(k).subtype2() & 7) == 0 {
                        self.sprite_apply_speed_towards_link(
                            k,
                            SPRITE_71_LEEVER_ATTACK_SPD[usize::from(self.sprite_slot_view(k).a())],
                        );
                    }
                    self.sprite_move_xy(k);
                    if self.sprite_check_tile_collision(k) != 0 {
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.increment_ai_state();
                        sprite.set_delay_main(127);
                    } else {
                        self.sprite_slot_view_mut(k).increment_subtype2();
                        let value = SPRITE_71_LEEVER_ATTACK_GFX
                            [usize::from((self.sprite_slot_view(k).subtype2() >> 2) & 3)];
                        self.sprite_slot_view_mut(k).set_graphics(value);
                    }
                }
            }
            SUBMERGE => {
                let projectile_flag = self.sprite_slot_view(k).delay_main();
                self.sprite_slot_view_mut(k).set_ignore_projectile(projectile_flag);
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.sprite_slot_view_mut(k).set_ai_state(BURROW);
                    // ROM `AND #31 : ADC #64` inherits GetRandomInt's
                    // final-LSR carry.
                    let delay = self.get_random_number_with_carry().masked_adc(31, 64);
                    self.sprite_slot_view_mut(k).set_delay_main(delay);
                } else {
                    let value = SPRITE_71_LEEVER_SUBMERGE_GFX
                        [usize::from((self.sprite_slot_view(k).delay_main() >> 3) ^ 15)];
                    self.sprite_slot_view_mut(k).set_graphics(value);
                }
            }
            _ => {}
        }
    }

    // -----------------------------------------------------------------------
    pub(super) fn sprite_12_moblin(&mut self, k: usize) {
        if !self.moblin_before_tile_collision(k) {
            return;
        }
        let _ = self.sprite_check_tile_collision(k);
        self.moblin_after_tile_collision(k);
    }

    pub(super) fn moblin_before_tile_collision(&mut self, k: usize) -> bool {
        self.moblin_draw(k);
        if self.sprite_return_if_inactive(k) {
            return false;
        }
        if self.sprite_return_if_recoiling(k) {
            return false;
        }
        self.sprite_check_damage_to_and_from_link(k);
        self.sprite_move_xy(k);
        true
    }

    pub(in crate::zelda_rtl) fn moblin_after_tile_collision(&mut self, k: usize) {
        const CHOOSE_DIRECTION: u8 = 0;
        const WALK: u8 = 1;
        const THROW_SPEAR: u8 = 2;

        match self.sprite_slot_view(k).ai_state() {
            CHOOSE_DIRECTION => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let delay = SPRITE_12_MOBLIN_DELAY[usize::from(self.get_random_number() & 3)];
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_delay_main(delay);
                    sprite.add_ai_state(1);
                    sprite.set_direction(sprite.view().head_direction());
                    let j = usize::from(self.sprite_slot_view(k).head_direction());
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_x_velocity(SPRITE_12_MOBLIN_LOCAL_X_VELOCITIES[j] as u8);
                    sprite.set_y_velocity(SPRITE_12_MOBLIN_LOCAL_Y_VELOCITIES[j] as u8);
                }
            }
            WALK => {
                let value = (self.sprite_slot_view(k).subtype2() & 1)
                    + SPRITE_12_MOBLIN_LOCAL_GRAPHICS
                        [usize::from(self.sprite_slot_view(k).direction())];
                self.sprite_slot_view_mut(k).set_graphics(value);
                if self.sprite_slot_view(k).wall_collision() == 0 {
                    if self.sprite_slot_view(k).delay_main() != 0 {
                        let new_e = self.sprite_slot_view(k).e().wrapping_sub(1);
                        self.sprite_slot_view_mut(k).set_e(new_e);
                        if sign8(new_e) {
                            let mut sprite = self.sprite_slot_view_mut(k);
                            sprite.set_e(11);
                            sprite.increment_subtype2();
                        }
                        return;
                    }
                    if self.sprite_slot_view(k).direction()
                        == self.sprite_direction_to_face_link(k)
                    {
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.increment_ai_state();
                        sprite.set_delay_main(32);
                        self.sprite_zero_velocity_xy(k);
                        self.sprite_slot_view_mut(k).set_z_velocity(0);
                        return;
                    }
                    self.sprite_slot_view_mut(k).set_delay_main(0x10);
                } else {
                    self.sprite_slot_view_mut(k).set_delay_main(0x0c);
                }
                let dir_idx = usize::from(
                    (self.sprite_slot_view(k).direction() << 1) | (self.get_random_number() & 1),
                );
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_head_direction(SPRITE_12_MOBLIN_DIRS[dir_idx]);
                sprite.set_ai_state(0);
                sprite.add_c(1);
                if self.sprite_slot_view(k).c() == 4 {
                    self.sprite_slot_view_mut(k).set_c(0);
                    let head_direction = self.sprite_direction_to_face_link(k);
                    self.sprite_slot_view_mut(k).set_head_direction(head_direction);
                }
                self.sprite_zero_velocity_xy(k);
                self.sprite_slot_view_mut(k).set_z_velocity(0);
            }
            THROW_SPEAR => {
                let mut j = self.sprite_slot_view(k).direction();
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.sprite_slot_view_mut(k).set_ai_state(CHOOSE_DIRECTION);
                }
                if self.sprite_slot_view(k).delay_main() < 16 {
                    if self.sprite_slot_view(k).delay_main() == 15 {
                        self.moblin_materialize_spear(k);
                        self.sprite_slot_view_mut(k).set_delay_aux1(32);
                    }
                    j = j.wrapping_add(4);
                }
                self.sprite_slot_view_mut(k).set_graphics(SPRITE_12_MOBLIN_SECONDARY_GRAPHICS[usize::from(j)]);
            }
            _ => {}
        }
    }

    // -----------------------------------------------------------------------
    pub(super) fn sprite_cukeman(&mut self, k: usize) {
        if self.sprite_slot_view(k).head_direction() == 0 {
            return;
        }

        let cur_x = self.game_state.sprites.workspace.current_sprite_x();
        let cur_y = self.game_state.sprites.workspace.current_sprite_y();
        let link_x = self.game_state.player.follower_link.x();
        let link_y = self.game_state.player.follower_link.y();

        let message = if self.sprite_slot_view(k).state() != 9 {  false }
        else {
            if (self.game_state.frame.submodule | self.game_state.frame.modal_pause_flag) != 0 {  false }
            else {
                if cur_x.wrapping_sub(link_x).wrapping_add(0x18) >= 0x30 {  false }
                else {
                    if link_y.wrapping_sub(cur_y).wrapping_add(0x20) >= 0x30 {  false }
                    else {
                        (self.game_state.player.follower_link.filtered_joypad_l() & 0x80) != 0
                    }
                }
            }
        };
        if message {
            let subtype = self.sprite_slot_view(k).subtype();
            self.game_state.messaging.dialogue_message_index
                .set_value(0x017a + u16::from(subtype & 1));
            self.sprite_slot_view_mut(k).set_subtype(subtype.wrapping_add(1));
            self.sprite_show_message_minimal_c();
        }

        let old = self.sprite_slot_view(k).oam_flags() & 0xf0;
        self.sprite_slot_view_mut(k).set_oam_flags(old | 8);
        self.cukeman_draw(k);

        self.sprite_slot_view_mut(k).set_oam_flags(old | 0x0d);
        self.oam_allocate_from_region_a(0x10);

    }

    // -----------------------------------------------------------------------
    pub(super) fn octoballoon_draw(&mut self, k: usize) {
        let mut d = 0usize;
        if self.sprite_slot_view(k).state() == 6 {
            if self.sprite_slot_view(k).delay_main() == 6 && self.game_state.frame.submodule == 0 {
                self.octoballoon_form_babby(k);
            }
            d = usize::from((self.sprite_slot_view(k).delay_main() >> 1) & 4) + 4;
        }
        let Some((info_x, info_y, info_flags)) = self.sprite_prep_oam_coord_or_double_ret(k) else {
            return;
        };
        let mut info = PrepOamCoordsRet {
            x: info_x,
            y: info_y,
            r4: 0,
            flags: info_flags,
        };
        let mut oam = self.game_state.oam.current_pointer_usize();
        for i in (0..4).rev() {
            let j = d + i;
            self.set_oam_helper0_at(
                oam,
                info_x.wrapping_add(OCTOBALLOON_DRAW_X_OFFSETS[j] as i16 as u16),
                info_y.wrapping_add(OCTOBALLOON_DRAW_Y_OFFSETS[j] as i16 as u16),
                OCTOBALLOON_DRAW_CHARS[j],
                OCTOBALLOON_DRAW_FL[j] | info_flags,
                2,
            );
            oam += 4;
        }
        self.sprite_draw_shadow_custom(k, &mut info, 10);
    }

    // -----------------------------------------------------------------------
    pub(super) fn octoballoon_recoil_link(&mut self, k: usize) {
        if self.game_state.player.follower_link.incapacitated_timer() == 0 {
            self.follower_link_state_mut().set_incapacitated_timer(4);
            self.sprite_apply_recoil_to_link(k, 16);
            self.sprite_invert_speed_xy(k);
        }
    }

    pub(in crate::zelda_rtl) fn pikit_draw(&mut self, k: usize) {
        let Some((x, y, flags)) = self.sprite_prep_oam_coord_or_double_ret(k) else {
            return;
        };

        self.pikit_draw_body(k,x,y,flags);

    }

    fn pikit_draw_body(&mut self, k: usize, x: u16, y: u16, flags: u8) {
        let info = PrepOamCoordsRet { x, y, r4: 0, flags };
        self.sprite_draw_pikit_tongue(k, &info);

        let oam = self.game_state.oam.current_pointer_usize();

        let oam_byte = self.game_state.oam.entry_x(oam);
        self.game_state.scratch_counter.set(oam_byte);
        let shared_scratch_a = self.game_state.oam.entry_y(oam);
        self.sprite_workspace_mut()
            .set_shared_scratch_a(shared_scratch_a);
        self.oam_state_mut()
            .set_current_pointer((oam as u16).wrapping_add(24));
        let ext = self.game_state.oam.current_extended_pointer();
        self.oam_state_mut()
            .set_current_extended_pointer(ext.wrapping_add(6));
        let mut shadow_info = self.draw_animation_frame(k, &PIKIT_DRAW_FRAMES);

        let bak = self.sprite_slot_view(k).flags2();
        self.sprite_slot_view_mut(k).subtract_flags2(6);
        // ROM $0D:D72C
        self.sprite_draw_shadow_custom(k, &mut shadow_info, 10);

        self.sprite_slot_view_mut(k).set_flags2(bak);
        self.sprite_draw_pikit_loot(k, &info);

    }

    pub(super) fn moblin_draw(&mut self, k: usize) {
        // $06:9BC4..9C1F plus DC64's selector; shared drawing/shadow stay separate.

        let gfx = usize::from(self.sprite_slot_view(k).graphics());
        let mut info = self.sprite_draw_multiple(k, MOBLIN_DRAW_FRAMES[gfx]);

        if self.sprite_slot_view(k).pause() != 0 {
            return;
        }

        let mut oam = self.game_state.oam.current_pointer_usize();
        if self.sprite_slot_view(k).delay_aux1() != 0 {
            for _ in 0..4 {
                let ext_index = (oam - OAM_BUF) / 4;
                if self.game_state.oam.extended_byte(ext_index) & 2 == 0 {
                    self.oam_state_mut().hide_entry(oam);
                }

                oam += 4;
            }
        }

        let oam = self.game_state.oam.current_pointer_usize()
            + usize::from(MOBLIN_DRAW_OBJ_OFFS[gfx.min(MOBLIN_DRAW_OBJ_OFFS.len() - 1)]) * 4;
        // ($90),Y tests the unwrapped base-low + head-byte offset.
        let j = usize::from(self.sprite_slot_view(k).head_direction() & 3);
        self.oam_state_mut()
            .set_entry_char(oam, MOBLIN_DRAW_HEAD_CHAR[j]);
        self.oam_state_mut()
            .merge_entry_flags(oam, !0x40, ALTAR_ZELDA_HEAD_FLAGS[j]);

        self.sprite_draw_shadow_custom(k, &mut info, 10);
    }

    pub(in crate::zelda_rtl) fn tektite_draw(&mut self, k: usize) {
        let mut info = self.draw_animation_frame(k, &TEKTITE_DRAW_FRAMES);
        // ROM $1D:C40D
        self.sprite_draw_shadow_custom(k, &mut info, 10);
    }
}

#[test]
fn hinox_bomb_recovery_reuses_the_second_walking_pose() {
    for direction in 0..4 {
        let index = usize::from(direction);
        let first = [6, 4, 0, 2][index];
        assert_eq!(HinoxPose::walk(direction, 0) as u8, first);
        assert_eq!(HinoxPose::walk(direction, 255) as u8, first + 1);
        assert_eq!(HinoxPose::bomb(direction, 31) as u8, first + 1);
        assert_eq!(HinoxPose::bomb(direction, 32) as u8, [11, 10, 8, 9][index]);
    }
}
