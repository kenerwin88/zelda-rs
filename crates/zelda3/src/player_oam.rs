// Generated mechanically from zelda3/src/player_oam.c static tables.

use super::*;

#[derive(Clone, Copy)]
struct LinkSpriteBody {
    y: i8,
    x: i8,
    tile: u8,
}

#[cfg(test)]
mod tests {
    use super::VisibleSwordOamSlotCursor;

    #[test]
    fn visible_sword_oam_slot_cursor_advances_only_for_emitted_tiles() {
        let mut slots = VisibleSwordOamSlotCursor::new(102);

        assert_eq!(slots.claim(0x1234), Some(102));
        assert_eq!(slots.claim(0xffff), None);
        assert_eq!(slots.claim(0x5678), Some(103));
        assert_eq!(slots.claim(0x9abc), Some(104));
    }
}

#[path = "player_oam/tables.rs"]
mod tables;
use tables::*;

struct SwordResult {
    r6: usize,
    r12: u8,
}

#[derive(Clone, Copy)]
struct LinkOamDrawCtx {
    r4loc: usize,
    xcoord: u8,
    ycoord: u8,
    scratch_0_var: bool,
    sort_sprites_offset_into_oam_buffer: u16,
    oam_priority_value: u16,
    link_palette_bits_of_oam: u16,
}

fn add_i8(v: u8, delta: i8) -> u8 {
    v.wrapping_add(delta as u8)
}

fn oam_addr(oam_pos: usize) -> usize {
    OAM_BUF + oam_pos * 4
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct VisibleSwordOamSlotCursor {
    next: usize,
}

impl VisibleSwordOamSlotCursor {
    fn new(next: usize) -> Self {
        Self { next }
    }

    fn claim(&mut self, tiledata: u16) -> Option<usize> {
        if tiledata == 0xffff {
            return None;
        }
        let claimed = self.next;
        self.next += 1;
        Some(claimed)
    }
}

fn read_u16_from_u8_table(table: &[u8], idx: usize) -> u16 {
    table[idx] as u16 | ((table[idx + 1] as u16) << 8)
}

impl ZeldaState {
    fn set_oam_word_xy(&mut self, oam_pos: usize, x: u8, y: u8) {
        let oam = oam_addr(oam_pos);
        self.oam_state_mut().set_entry_xy(oam, x, y);
    }

    fn set_oam_charnum(&mut self, oam_pos: usize, value: u16) {
        self.oam_state_mut()
            .set_entry_char_flags(oam_addr(oam_pos), value);
    }

    fn player_oam_want_invoke_sword(&self) -> bool {
        let state = self.game_state.player.follower_link.handler_state();
        if state != PLAYER_HANDLER_STATE_ETHER
            && state != PLAYER_HANDLER_STATE_BOMBOS
            && state != PLAYER_HANDLER_STATE_QUAKE
            && state != PLAYER_HANDLER_STATE_SPIN_ATTACKING
            && state != PLAYER_HANDLER_STATE_SPIN_ATTACK_MOTION
            && !self.game_state.player.follower_link.has_action_state()
            && self
                .game_state
                .player
                .follower_link
                .force_hold_sword_up_state()
                == 0
            && self.game_state.player.follower_link.electrocute_on_touch() == 0
        {
            if self.game_state.player.follower_link.item_in_hand_has(0x40) {
                return false;
            }
            if self.game_state.player.follower_link.position_mode_has(0x3d)
                || self.game_state.player.follower_link.item_in_hand_has(0x93)
            {
                return true;
            }
            if self.game_state.player.follower_link.button_mask_b_y() & 0x80 == 0 {
                return false;
            }
        }
        ((self.game_state.inventory.items.sword_type().wrapping_add(1)) & 0xfe) != 0
    }

    pub(super) fn calculate_sword_hit_box(&mut self) {
        let sword_type = self.game_state.inventory.items.sword_type();
        if sword_type == 0 || sword_type == 0xff {
            return;
        }
        if sword_type >= 2 && self.game_state.player.follower_link.button_b_frames() < 9 {
            let i = self.game_state.player.follower_link.button_b_frames_index()
                + self.game_state.player.follower_link.facing_index() * 9;
            if SWORD_TIP_SOMETHING[i] as u8 != 0xff {
                self.follower_link_state_mut()
                    .set_oam_y_offset(SWORD_OAM_Y_OFFS_GOOD[i] as u8);
                self.follower_link_state_mut()
                    .set_oam_x_offset(SWORD_OAM_X_OFFS_GOOD[i] as u8);
                return;
            }
        }
        let mut offs = self.game_state.player.follower_link.button_b_frames();
        if offs == 9 {
            return;
        }
        let mut y = 39usize;
        if offs >= 10 {
            offs = offs.wrapping_sub(10);
            y = 3;
        }
        let i = PLAYER_OAM_OTHER_OFFS[self.game_state.player.follower_link.facing_index() * 40 + y]
            as usize
            + offs as usize;
        self.follower_link_state_mut()
            .set_oam_y_offset(SWORD_OAM_Y_OFFS[i] as u8);
        self.follower_link_state_mut()
            .set_oam_x_offset(SWORD_OAM_X_OFFS[i] as u8);
    }

    pub(crate) fn link_oam_main(&mut self) {
        // `ZELDA3_DEBUG_LINK_OAM_BT=<frames>` (frame_ctr_dbg selection): one
        // backtrace per LinkOam_Main call, the fastest way to see which host
        // path ran it when a per-iteration side effect (the water/grass
        // timers) advanced more often than the oracle's.
        if crate::zelda_rtl::nmi::debug_frame_selection_env_matches(
            "ZELDA3_DEBUG_LINK_OAM_BT",
            self.frame_ctr_dbg,
        ) {
            eprintln!(
                "[LINK_OAM_BT] fc_dbg={} mod={:02x}/{:02x} timer={}\n{}",
                self.frame_ctr_dbg,
                self.game_state.frame.main_module,
                self.game_state.frame.submodule,
                self.game_state
                    .player
                    .follower_link
                    .primary_water_grass_timer(),
                std::backtrace::Backtrace::force_capture()
            );
        }

        let y_coord_backup = self.game_state.player.follower_link.y();
        let submodule = self.game_state.frame.submodule;

        if submodule == 18 || submodule == 19 {
            let mut t = if submodule == 18 { 0 } else { 12 };

            if self.game_state.dungeon.stair_movement.staircase_index() & 4 != 0 {
                t += 6;
            }
            if self.game_state.player.follower_link.animation_step() < 6 {
                t += self.game_state.player.follower_link.animation_step_index();
            }
            let y = y_coord_backup.wrapping_add(PLAYER_OAM_STAIRS_OFFS_Y[t] as i16 as u16);
            self.follower_link_state_mut().set_y(y);
        }

        let xcoord = self
            .game_state
            .player
            .follower_link
            .x()
            .wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_h_copy2())
            as u8;
        let ycoord = self
            .game_state
            .player
            .follower_link
            .y()
            .wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_v_copy2())
            as u8;
        self.follower_link_state_mut().disable_oam_offsets();
        let scratch_0_var = self
            .game_state
            .player
            .follower_link
            .water_ripple_or_grass_state()
            != 0;

        let mut oam_priority_value = PLAYER_OAM_FLOOR_OAM_PRIO
            [self.game_state.player.follower_link.lower_level_state() as usize];
        self.oam_state_mut().set_priority_word(oam_priority_value);
        let mut sort_sprites_offset_into_oam_buffer =
            PLAYER_OAM_SORT_SPRITES_OFFS[self.game_state.oam.sprite_sorting_offset_index()];
        self.oam_state_mut()
            .set_sort_sprites_offset(sort_sprites_offset_into_oam_buffer);

        let mut yt: u8;
        let mut rt: u8;
        let handler_state = self.game_state.player.follower_link.handler_state();

        if handler_state == PLAYER_HANDLER_STATE_ASLEEP_IN_BED
            && self.game_state.player.follower_link.opening_pose() != 2
        {
            yt = 0x1f;
            rt = self.game_state.player.follower_link.opening_pose();
        } else if self
            .game_state
            .player
            .follower_link
            .force_hold_sword_up_state()
            != 0
        {
            yt = 0x24;
            rt = 0;
            self.follower_link_state_mut().cache_facing_to_mirror();
        } else if self.game_state.player.follower_link.is_bunny_mirror() {
            yt = 0x21;
            rt = self.game_state.player.follower_link.animation_step() & 3;
            self.follower_link_state_mut().cache_facing_to_mirror();
        } else {
            yt = if self
                .game_state
                .player
                .follower_link
                .water_ripple_or_grass_state()
                != 0
            {
                10
            } else {
                0
            };

            if submodule == 14 && self.game_state.frame.main_module != 18 && {
                yt = 10;
                self.game_state.player.follower_link.actual_x_velocity() != 0
            } {
                if self.game_state.player.follower_link.facing() != 4
                    && self.game_state.player.follower_link.facing() != 6
                {
                    rt = PLAYER_OAM_TAB1
                        [self.game_state.player.follower_link.animation_step_index()]
                        as u8;
                    yt = if self.game_state.dungeon.stair_movement.staircase_index() & 4 != 0 {
                        0x1a
                    } else {
                        0x19
                    };
                } else {
                    rt = self.game_state.player.follower_link.animation_step();
                }
            } else if self.game_state.player.follower_link.grabbing_wall_has(3) {
                yt = 0x18;
                rt = self.game_state.player.follower_link.y_button_action_step();
            } else {
                if self.game_state.player.follower_link.defense_flags() & 0x0d != 0 {
                    yt = 0x16;
                    self.follower_link_state_mut()
                        .clear_animation_step_if_at_least(5);
                }
                rt = self.game_state.player.follower_link.animation_step();
            }
            self.follower_link_state_mut().cache_facing_to_mirror();

            if self.game_state.player.follower_link.deep_water_state() != 0 {
                oam_priority_value = 0x2000;
                self.oam_state_mut().set_priority_word(oam_priority_value);
            }

            if handler_state == PLAYER_HANDLER_STATE_SWIMMING {
                yt = 0x11;
                rt &= 1;
                if (submodule == 0
                    && self.game_state.player.follower_link.joypad1h_last() & 0x0f != 0)
                    || (self.game_state.player.swim_acceleration.acceleration(0)
                        | self.game_state.player.swim_acceleration.acceleration(2))
                        != 0
                {
                    yt = 0x13;
                    rt = self.game_state.player.follower_link.swim_stroke_anim_step();
                }
                if self.game_state.player.follower_link.swim_fast_state() != 0 {
                    yt = 0x12;
                    rt = self
                        .game_state
                        .player
                        .follower_link
                        .swim_fast_state()
                        .wrapping_sub(1);
                }
            } else if self.game_state.player.follower_link.item_hold_pose() != 0 {
                rt = 0;
                yt = if self.game_state.player.follower_link.item_hold_pose() != 2 {
                    0x1d
                } else {
                    0x1e
                };
            } else if self
                .game_state
                .player
                .follower_link
                .faint_animation_active()
                & 1
                != 0
            {
                yt = 0x1b;
                rt = self.game_state.player.follower_link.y_button_action_step();
            } else {
                let mut continue_after_set = false;
                let mut link_state_is_empty = false;

                if self
                    .game_state
                    .player
                    .follower_link
                    .is_in_auxiliary_state(4)
                {
                    yt = 0x13;
                    rt = SWIMMING_SPLASH_FRAME_BY_DIRECTION
                        [((self.game_state.frame.frame_counter & 0x18) >> 3) as usize];
                    continue_after_set = true;
                } else if self
                    .game_state
                    .player
                    .follower_link
                    .is_in_auxiliary_state(1)
                {
                    if handler_state == PLAYER_HANDLER_STATE_TURTLE_ROCK {
                        if self.game_state.oam.turtle_rock_priority_flag() == 0 {
                            oam_priority_value = 0x3000;
                            self.oam_state_mut().set_priority_word(oam_priority_value);
                        }
                        link_state_is_empty = true;
                    } else if handler_state != PLAYER_HANDLER_STATE_HOOKSHOT
                        && !self.game_state.player.follower_link.is_cape_active()
                    {
                        if self.game_state.player.follower_link.electrocute_on_touch() != 0 {
                            yt = 0x14;
                            rt = self.game_state.player.follower_link.action_handler_timer() & 3;
                        } else {
                            yt = 5;
                            rt = 0;
                        }
                        continue_after_set = true;
                    }
                }

                if !continue_after_set {
                    if !link_state_is_empty {
                        if self.game_state.player.follower_link.is_near_pit()
                            && !self.game_state.player.follower_link.near_pit_state_is(1)
                        {
                            if self.game_state.player.follower_link.near_pit_state_is(3) {
                                sort_sprites_offset_into_oam_buffer = 0;
                                self.oam_state_mut().clear_sort_sprites_offset();
                            }
                            yt = 4;
                            rt = self.game_state.player.follower_link.pit_data_index();

                            if rt >= 6 {
                                oam_priority_value |= 0x3000;
                                self.oam_state_mut().set_priority_word(oam_priority_value);
                            }
                            continue_after_set = true;
                        } else if self.game_state.player.follower_link.has_action_state() {
                            let bit = self.find_most_significant_bit(
                                self.game_state.player.follower_link.state_bits(),
                            ) as usize;
                            if bit < 6 {
                                self.follower_link_state_mut().set_facing_mirror(2);
                            }
                            yt = PLAYER_OAM_TAB4[bit] as u8;
                            let mut keep_selected_rt = false;
                            if yt >= 0x0d {
                                if self
                                    .game_state
                                    .player
                                    .follower_link
                                    .picking_throw_state_has(2)
                                {
                                    yt = yt.wrapping_add(1);
                                }
                                if self.game_state.player.follower_link.is_lift_throw_primed() {
                                    yt = 0x10;
                                } else if self
                                    .game_state
                                    .player
                                    .follower_link
                                    .is_lifting_or_carrying()
                                {
                                    keep_selected_rt = true;
                                }
                            }
                            if !keep_selected_rt {
                                rt = self.game_state.player.follower_link.y_button_action_step();
                            }
                            // Reaching $0D:A38C past the pit test: 46 (`BEQ` taken
                            // on state 0) or 40 + 38 (state 1). $0D:A38C-$0D:A38F
                            // `LDA $0308; BEQ` (48); $0D:A391-$0D:A396 (78 with
                            // `JSR FindMostSignificantBit` at 46; `BCS $0DA39D`
                            // taken +6 from bit 6, else the mirror store

                            continue_after_set = true;
                        }
                    }

                    if !continue_after_set {
                        // Reaching $0D:A3C6: the empty-state BRL from Turtle Rock
                        // was charged above; otherwise the pit skip (46 or 78) and
                        // `LDA $0308; BEQ $0DA3C6` taken (54).

                        let pull_action_state =
                            self.game_state.player.follower_link.pull_action_state();
                        if pull_action_state != 0 {
                            yt = 0x17;
                            rt = pull_action_state.wrapping_sub(1);
                        } else if self.game_state.player.follower_link.has_item_in_hand() {
                            yt = PLAYER_OAM_TAB2[self.find_most_significant_bit(
                                self.game_state.player.follower_link.item_in_hand(),
                            ) as usize] as u8;
                            rt = self.game_state.player.follower_link.action_handler_timer();
                        } else if self.game_state.player.follower_link.has_position_mode() {
                            yt = PLAYER_OAM_TAB3[self.find_most_significant_bit(
                                self.game_state.player.follower_link.position_mode(),
                            ) as usize] as u8;
                            rt = self.game_state.player.follower_link.action_handler_timer();
                        } else if handler_state == PLAYER_HANDLER_STATE_QUAKE
                            || handler_state == PLAYER_HANDLER_STATE_ETHER
                            || handler_state == PLAYER_HANDLER_STATE_BOMBOS
                        {
                            yt = 0x15;
                            rt = self.game_state.player.follower_link.state_for_spin_attack();
                        } else if handler_state == PLAYER_HANDLER_STATE_SPIN_ATTACK_MOTION
                            || handler_state == PLAYER_HANDLER_STATE_SPIN_ATTACKING
                        {
                            yt = 0x0f;
                            rt = self.game_state.player.follower_link.state_for_spin_attack();
                        } else if self.game_state.player.follower_link.button_mask_b_y() & 0x80 != 0
                        {
                            if self.game_state.player.follower_link.button_b_frames() == 9 {
                                yt = 2;
                            } else {
                                yt = 0x27;
                                rt = self.game_state.player.follower_link.button_b_frames();
                                if rt >= 9 {
                                    yt = 3;
                                    rt = rt.wrapping_sub(10);
                                }
                            }
                        }
                    }
                }
            }
        }

        self.oam_state_mut().set_player_oam_computed_value(yt);
        if yt != 5 {
            self.oam_state_mut()
                .set_priority_value_2(oam_priority_value);
        }
        self.tile_detect_position_mut()
            .set_interacting_tile(u16::from(rt));

        let dir = self.game_state.player.follower_link.facing_index();
        let r2 = PLAYER_OAM_OTHER_OFFS[dir * 40 + yt as usize] as usize + rt as usize;
        let r4loc = PLAYER_OAM_SPRITE_LOCS[r2] as usize;

        self.follower_link_state_mut()
            .set_palette_bits_of_oam_word(0x0e00);

        let link_palette_bits_of_oam =
            if self.game_state.sprites.follower_runtime.palette_swap_flag() != 0 {
                0
            } else {
                0x0e00
            };
        self.follower_link_state_mut()
            .set_palette_bits_of_oam_word(link_palette_bits_of_oam);
        self.follower_link_state_mut().clear_link_dma_sprite_banks();

        if let Some(xt) = PLAYER_OAM_TAB5.iter().position(|&v| v == yt) {
            let j = PLAYER_OAM_TAB6[xt + dir * 7] as usize + rt as usize;
            self.follower_link_state_mut()
                .set_link_sprite_index_scratch(j as u16);
            let bank1 = PLAYER_OAM_SPR1_BANK[j];

            if bank1 >= 0 {
                let bank1u = bank1 as usize;

                self.follower_link_state_mut()
                    .set_link_dma_left_sprite_bank_word((bank1u as u16) * 2);
                let oam_pos = ((if scratch_0_var {
                    PLAYER_OAM_TAB19_B[r4loc]
                } else {
                    PLAYER_OAM_TAB19_A[r4loc]
                } as u16
                    + sort_sprites_offset_into_oam_buffer)
                    >> 2) as usize;
                let zt = self.game_state.player.follower_link.z_for_oam();
                self.oam_state_mut().set_entry_y(
                    oam_addr(oam_pos),
                    add_i8(ycoord, PLAYER_OAM_SPR1_Y[j]).wrapping_sub(zt),
                );
                self.oam_state_mut()
                    .set_entry_x(oam_addr(oam_pos), add_i8(xcoord, PLAYER_OAM_SPR1_X[j]));
                let mut q = read_u16_from_u8_table(&PLAYER_OAM_PRIO, bank1u >> 1);
                if bank1u & 1 != 0 {
                    q <<= 4;
                }
                self.set_oam_charnum(
                    oam_pos,
                    (q & 0xc000) | oam_priority_value | link_palette_bits_of_oam | 4,
                );
                self.oam_state_mut().set_extended_byte(oam_pos, 0);
            }

            let bank2 = PLAYER_OAM_SPR2_BANK[j];

            if bank2 >= 0 {
                let bank2u = bank2 as usize;

                self.follower_link_state_mut()
                    .set_link_dma_right_sprite_bank_word((bank2u as u16) * 2);
                let oam_pos = ((if scratch_0_var {
                    PLAYER_OAM_TAB20_B[r4loc]
                } else {
                    PLAYER_OAM_TAB20_A[r4loc]
                } as u16
                    + sort_sprites_offset_into_oam_buffer)
                    >> 2) as usize;
                let zt = self.game_state.player.follower_link.z_for_oam();
                self.oam_state_mut().set_entry_y(
                    oam_addr(oam_pos),
                    add_i8(ycoord, PLAYER_OAM_SPR2_Y[j]).wrapping_sub(zt),
                );
                self.oam_state_mut()
                    .set_entry_x(oam_addr(oam_pos), add_i8(xcoord, PLAYER_OAM_SPR2_X[j]));
                let mut q = read_u16_from_u8_table(&PLAYER_OAM_PRIO, bank2u >> 1);
                if bank2u & 1 != 0 {
                    q <<= 4;
                }
                self.set_oam_charnum(
                    oam_pos,
                    (q & 0xc000) | oam_priority_value | link_palette_bits_of_oam | 0x14,
                );
                self.oam_state_mut().set_extended_byte(oam_pos, 0);
            }
        }

        let mut ctx = LinkOamDrawCtx {
            r4loc,
            xcoord,
            ycoord,
            scratch_0_var,
            sort_sprites_offset_into_oam_buffer,
            oam_priority_value,
            link_palette_bits_of_oam,
        };
        let mut sr = SwordResult { r6: 0, r12: 0 };
        self.link_oam_draw_sword(ctx, r2, &mut sr);
        self.link_oam_draw_shield(ctx, r2, &mut sr);
        ctx.r4loc = self.link_oam_draw_foot_or_shadow(ctx, handler_state);
        self.link_oam_draw_body_and_visibility(ctx, r2, submodule);

        if submodule == 18 || submodule == 19 {
            self.follower_link_state_mut().set_y(y_coord_backup);
        }
    }

    fn link_oam_draw_sword(&mut self, ctx: LinkOamDrawCtx, r2: usize, sr: &mut SwordResult) {
        if self
            .game_state
            .player
            .follower_link
            .picking_throw_state_has(4)
        {
            self.link_oam_unused_weapon_settings(ctx.r4loc, ctx.xcoord, ctx.ycoord);
            return;
        }
        if !self.player_oam_want_invoke_sword()
            || self.player_update().oam_set_weapon_vram_offsets(r2, sr)
        {
            return;
        }

        let zcoord = self.game_state.player.follower_link.z_for_oam();
        let mut oam_y = add_i8(ctx.ycoord, DRAW_SWORD_Y[r2]).wrapping_sub(zcoord);
        let mut oam_x = add_i8(ctx.xcoord, DRAW_SWORD_X[r2]);

        let update_sword_offsets = if self.game_state.player.follower_link.item_in_hand_has(2) {
            self.game_state.player.follower_link.action_handler_timer() == 2
                && self
                    .game_state
                    .player
                    .follower_link
                    .spin_attack_delay_timer()
                    == 15
        } else {
            !self.game_state.player.follower_link.item_in_hand_has(5)
        };
        if update_sword_offsets {
            self.follower_link_state_mut()
                .set_oam_y_offset(SWORD_OAM_Y_OFFS[r2] as u8);
            self.follower_link_state_mut()
                .set_oam_x_offset(SWORD_OAM_X_OFFS[r2] as u8);
        }
        let mut oam_pal = 0;
        if self.game_state.player.follower_link.item_in_hand_has(5) {
            oam_pal = (PLAYER_OAM_ROD[self
                .game_state
                .player
                .follower_link
                .selected_rod()
                .wrapping_sub(1) as usize] as u16)
                << 8;
        }
        if self.game_state.player.follower_link.position_mode_has(8)
            && self.game_state.player.follower_link.current_item_y() == 13
        {
            oam_pal = 0x400;
        }
        let oam_pos = ((if ctx.scratch_0_var {
            SWORD_STUFF_OAM_INDEX_PTRS_1[ctx.r4loc]
        } else {
            SWORD_STUFF_OAM_INDEX_PTRS_0[ctx.r4loc]
        } as u16
            + ctx.sort_sprites_offset_into_oam_buffer)
            >> 2) as usize;
        let oam_pos =
            self.link_oam_calculate_sword_sparkle_position(oam_pos, ctx.xcoord, ctx.ycoord);
        let mut oam_slots = VisibleSwordOamSlotCursor::new(oam_pos);
        let mut j = sr.r6 * 3;
        for i in 0..3 {
            let mut td = SWORD_TILEDATA[j];
            if let Some(oam_pos) = oam_slots.claim(td) {
                td = (td & !0x3000) | ctx.oam_priority_value;
                if (td & 0x0e00) != 0x0200 && ctx.link_palette_bits_of_oam == 0 {
                    td = (td & !0x0e00) | 0x0600;
                }
                if oam_pal != 0 {
                    td = (td & !0x0e00) | oam_pal;
                }
                self.set_oam_charnum(oam_pos, td);
                self.oam_state_mut()
                    .set_entry_xy(oam_addr(oam_pos), oam_x, oam_y);
                let xt = (ctx.xcoord as i16 - oam_x as i16).unsigned_abs();
                self.oam_state_mut()
                    .set_extended_byte(oam_pos, sr.r12 | u8::from(xt >= 0x80));
            }
            oam_x = oam_x.wrapping_add(8);
            if i == 1 {
                oam_x = oam_x.wrapping_sub(16);
                oam_y = oam_y.wrapping_add(8);
            }
            j += 1;
        }
    }

    fn link_oam_draw_shield(&mut self, ctx: LinkOamDrawCtx, r2: usize, sr: &mut SwordResult) {
        if self.game_state.inventory.items.shield_type() == 0
            || self.game_state.inventory.save_progress.progress_indicator() == 0
            || self.player_update().oam_set_equipment_vram_offsets(r2, sr)
        {
            return;
        }

        let zcoord = self.game_state.player.follower_link.z_for_oam();
        let mut oam_y = add_i8(ctx.ycoord, SHIELD_STUFF_Y[r2])
            .wrapping_sub(1)
            .wrapping_sub(zcoord);
        let mut oam_x = add_i8(ctx.xcoord, SHIELD_STUFF_X[r2]);
        self.link_oam_calculate_x_offset_relative_link(SHIELD_STUFF_X[r2] as u8);
        let oam_pal = if ctx.link_palette_bits_of_oam >> 8 != 0 {
            0x0a00
        } else {
            0x0600
        };

        let oam_pos = ((if ctx.scratch_0_var {
            SHIELD_STUFF_OAM_INDEX_PTRS_1[ctx.r4loc]
        } else {
            SHIELD_STUFF_OAM_INDEX_PTRS_0[ctx.r4loc]
        } as u16
            + ctx.sort_sprites_offset_into_oam_buffer)
            >> 2) as usize;
        let mut j = sr.r6 * 3;
        for i in 0..3 {
            let mut td = SHIELD_STUFF_OAM_DATA[j];
            if td != 0xffff {
                td = (td & 0xc1ff) | oam_pal | ctx.oam_priority_value;
                self.set_oam_charnum(oam_pos, td);
                self.set_oam_word_xy(oam_pos, oam_x, oam_y);
                let value = sr.r12 | self.game_state.player.follower_link.bit9_of_xcoord();
                self.oam_state_mut().set_extended_byte(oam_pos, value);
                oam_x = oam_x.wrapping_add(8);
                if i == 1 {
                    oam_x = oam_x.wrapping_sub(16);
                    oam_y = oam_y.wrapping_add(8);
                }
            }
            j += 1;
        }
    }

    fn link_oam_draw_foot_or_shadow(&mut self, ctx: LinkOamDrawCtx, handler_state: u8) -> usize {
        let mut r4loc = ctx.r4loc;
        if self.game_state.player.follower_link.visibility_status() == 12
            || handler_state == PLAYER_HANDLER_STATE_ASLEEP_IN_BED
        {
            return r4loc;
        }

        if self.game_state.oam.player_oam_computed_value() != 5
            && self
                .game_state
                .player
                .follower_link
                .water_ripple_or_grass_state()
                != 0
        {
            self.link_oam_draw_foot_object(r4loc, ctx.xcoord, ctx.ycoord);
        } else if !self
            .game_state
            .player
            .follower_link
            .is_in_auxiliary_state(4)
            && handler_state != PLAYER_HANDLER_STATE_SWIMMING
        {
            if self.game_state.player.follower_link.is_near_pit()
                && !self.game_state.player.follower_link.near_pit_state_is(1)
            {
                if self.game_state.player.follower_link.pit_data_index() >= 6 {
                    self.link_oam_draw_dungeon_fall_shadow(r4loc, ctx.xcoord);
                    r4loc = 2;
                }
            } else {
                let shadow_idx = usize::from(
                    self.game_state.player.follower_link.has_auxiliary_state()
                        && (!self
                            .game_state
                            .player
                            .follower_link
                            .is_in_auxiliary_state(1)
                            || !self.game_state.player.follower_link.is_cape_active()),
                );
                let oam_y = self
                    .game_state
                    .player
                    .follower_link
                    .y()
                    .wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_v_copy2())
                    .wrapping_add(
                        OFFS_TO_SHADOW_GIVEN_DIR_Y
                            [self.game_state.player.follower_link.facing_mirror_index()]
                            as i16 as u16,
                    );

                if oam_y < 256 {
                    let oam_x = add_i8(
                        ctx.xcoord,
                        OFFS_TO_SHADOW_GIVEN_DIR_X
                            [self.game_state.player.follower_link.facing_mirror_index()],
                    );
                    let oam_pos = ((if ctx.scratch_0_var {
                        SHADOW_OAM_INDEXES_1[r4loc]
                    } else {
                        SHADOW_OAM_INDEXES_0[r4loc]
                    } as u16
                        + ctx.sort_sprites_offset_into_oam_buffer)
                        >> 2) as usize;
                    let mut td = (LINK_SHADOWS_CHARDATA[shadow_idx * 2] & !0x3000)
                        | self.game_state.oam.priority_value_2();
                    if ctx.link_palette_bits_of_oam == 0 {
                        td = (td & !0x0e00) | 0x0600;
                    }
                    self.set_oam_charnum(oam_pos, td);
                    self.set_oam_charnum(oam_pos + 1, (td & !0xc000) | 0x4000);
                    self.set_oam_word_xy(oam_pos, oam_x, oam_y as u8);
                    self.set_oam_word_xy(oam_pos + 1, oam_x.wrapping_add(8), oam_y as u8);
                    self.oam_state_mut().set_extended_byte(oam_pos, 0);
                    self.oam_state_mut().set_extended_byte(oam_pos + 1, 0);
                }
            }
        }
        r4loc
    }

    fn link_oam_draw_body_and_visibility(
        &mut self,
        ctx: LinkOamDrawCtx,
        r2: usize,
        submodule: u8,
    ) {
        let j = LINK_DMA_GRAPHICS_INDICES[r2] as usize;
        self.follower_link_state_mut()
            .set_link_dma_graphics_index_word((j as u16) * 2);

        let oam_pos = ((if ctx.scratch_0_var {
            LINK_BODY_OAM_INDEX_1[ctx.r4loc]
        } else {
            LINK_BODY_OAM_INDEX_0[ctx.r4loc]
        } as u16
            + ctx.sort_sprites_offset_into_oam_buffer)
            >> 2) as usize;
        if self.game_state.player.follower_link.visibility_status() != 12 {
            let zcoord = self.game_state.player.follower_link.z_for_oam();
            let sp = LINK_SPRITE_BODYS[j];
            let oam_y = add_i8(ctx.ycoord, sp.y).wrapping_sub(zcoord);
            let oam_x = add_i8(ctx.xcoord, sp.x);
            let td = (sp.tile as u16) << 8;

            if (td & 0xf000) != 0xf000 {
                self.set_oam_charnum(
                    oam_pos,
                    (td & 0xf000) | ctx.oam_priority_value | ctx.link_palette_bits_of_oam,
                );
                self.set_oam_word_xy(oam_pos, oam_x, oam_y);
                self.oam_state_mut()
                    .set_extended_byte(oam_pos, 2 + u8::from(oam_x >= 0xf8));
            }
            if ((td << 4) & 0xf000) != 0xf000 {
                self.set_oam_charnum(
                    oam_pos + 1,
                    ((td << 4) & 0xf000)
                        | ctx.oam_priority_value
                        | ctx.link_palette_bits_of_oam
                        | 2,
                );
                self.set_oam_word_xy(
                    oam_pos + 1,
                    ctx.xcoord,
                    ctx.ycoord.wrapping_sub(zcoord).wrapping_add(8),
                );
                self.oam_state_mut().set_extended_byte(oam_pos + 1, 2);
            }
        }

        let mut hide_shadow = true;
        let door_x = self
            .game_state
            .player
            .follower_link
            .x()
            .wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_h_copy2());
        let door_y = self
            .game_state
            .player
            .follower_link
            .y()
            .wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_v_copy2());
        let hide = (self.game_state.player.follower_link.doorway_state() != 0
            && (!(4..252).contains(&door_x) || !(4..224).contains(&door_y)))
            || {
                hide_shadow = false;
                submodule == 0 && self.game_state.player.follower_link.blink_countdown() != 0 && {
                    self.follower_link_state_mut().decrement_blink_countdown();
                    self.game_state.player.follower_link.blink_countdown() >= 4
                        && (self.game_state.player.follower_link.blink_countdown() & 1) == 0
                }
            }
            || self.game_state.player.follower_link.visibility_status() == 12
            || self.game_state.player.follower_link.is_cape_active();

        if hide {
            let shadow_oam_pos =
                if !hide_shadow && self.game_state.player.follower_link.visibility_status() != 12 {
                    (if ctx.scratch_0_var {
                        SHADOW_OAM_INDEXES_1[ctx.r4loc]
                    } else {
                        SHADOW_OAM_INDEXES_0[ctx.r4loc]
                    } >> 2) as isize
                } else {
                    -10
                };
            if self
                .game_state
                .enhanced_features
                .has(FEATURES0_WIDESCREEN_VISUAL_FIXES)
            {
                let base = (ctx.sort_sprites_offset_into_oam_buffer >> 2) as usize;
                for i in 0..12 {
                    if (i as isize) < shadow_oam_pos || (i as isize) > shadow_oam_pos + 1 {
                        self.oam_state_mut().hide_entry(oam_addr(base + i));
                    }
                }
            } else {
                let base = (ctx.sort_sprites_offset_into_oam_buffer >> 2) as usize;
                for off in [0usize, 2, 4, 6, 8, 10] {
                    self.oam_state_mut().set_extended_word(base + off, 0x0101);
                }
                if shadow_oam_pos >= 0 {
                    self.oam_state_mut()
                        .set_extended_word(base + shadow_oam_pos as usize, 0);
                }
            }
        }
    }

    fn find_most_significant_bit(&self, mut v: u8) -> u8 {
        let mut i: i16 = 7;
        loop {
            if v & 0x80 != 0 {  break; }

            i -= 1;
            if i < 0 {
                break;
            }

            v <<= 1;
        }

        i as u8
    }

    #[rustfmt::skip]
    fn link_oam_calculate_sword_sparkle_position(&mut self, oam_pos: usize, oam_x: u8, oam_y: u8) -> usize {
        if self.game_state.player.follower_link.handler_state() | self.game_state.player.follower_link.speed_setting() != 0 {
            return oam_pos;
        }

        let sword_type = self.game_state.inventory.items.sword_type();
        if sword_type == 0 {
            return oam_pos;
        }

        if sword_type == 0xff {
            return oam_pos;
        }

        if sword_type == 1 {
            return oam_pos;
        }

        if self.game_state.player.follower_link.button_mask_b_y() & 0x80 == 0 {
            return oam_pos;
        }

        if self.game_state.player.follower_link.button_b_frames() >= 9 {
            return oam_pos;
        }

        let i = self.game_state.player.follower_link.facing_index() * 9 + self.game_state.player.follower_link.button_b_frames_index();
        let mut td = SWORD_TIP_SOMETHING[i];
        if td == 0xffff {
            return oam_pos;
        }

        td = (td & !0x3000) | self.game_state.oam.priority_word();
        if self.game_state.player.follower_link.palette_bits_of_oam_word() == 0 {
            td = (td & !0x0e00) | 0x0600;
        }

        self.set_oam_charnum(oam_pos, td);
        self.follower_link_state_mut().set_oam_x_offset(SWORD_OAM_X_OFFS_GOOD[i] as u8);
        self.follower_link_state_mut().set_oam_y_offset(SWORD_OAM_Y_OFFS_GOOD[i] as u8);
        let x = oam_x.wrapping_add(self.game_state.player.follower_link.oam_x_offset());
        let y = oam_y.wrapping_add(self.game_state.player.follower_link.oam_y_offset());
        self.oam_state_mut()
            .set_entry_xy(oam_addr(oam_pos), x, y);
        self.link_oam_calculate_x_offset_relative_link(self.game_state.player.follower_link.oam_x_offset());

        let value = self.game_state.player.follower_link.bit9_of_xcoord();
            self.oam_state_mut().set_extended_byte(oam_pos, value);

        oam_pos + 1
    }

    fn link_oam_unused_weapon_settings(&mut self, r4loc: usize, oam_x: u8, oam_y: u8) {
        let mut j = self.game_state.player.follower_link.throw_oam_state_index() as usize * 4;
        let mut oam_pos = ((if self
            .game_state
            .player
            .follower_link
            .water_ripple_or_grass_state()
            != 0
        {
            SWORD_STUFF_OAM_INDEX_PTRS_1[r4loc]
        } else {
            SWORD_STUFF_OAM_INDEX_PTRS_0[r4loc]
        } as u16
            + self.game_state.oam.sort_sprites_offset())
            >> 2) as usize;
        for _ in 0..4 {
            let st = PLAYER_OAM_DRAW_OAM_THROWING_STATE[j];
            if st != -1 {
                self.set_oam_charnum(
                    oam_pos,
                    (0x2609 & !0x3000) | self.game_state.oam.priority_word(),
                );
                self.oam_state_mut().set_entry_xy(
                    oam_addr(oam_pos),
                    add_i8(oam_x, PLAYER_OAM_DRAW_OAM_THROWING_X[j]),
                    add_i8(oam_y, PLAYER_OAM_DRAW_OAM_THROWING_Y[j]),
                );
                self.oam_state_mut().set_extended_byte(oam_pos, 0);
                oam_pos += 1;
            }
            j += 1;
        }
    }

    fn link_oam_draw_dungeon_fall_shadow(&mut self, r4loc: usize, mut xcoord: u8) {
        let yd = self
            .game_state
            .player
            .tile_detection
            .y()
            .wrapping_sub(12)
            .wrapping_sub(self.game_state.player.follower_link.y()) as u8;
        let mut yv = if yd >= 240 {
            0
        } else if yd >= 96 {
            2
        } else if yd >= 48 {
            1
        } else {
            0
        };
        xcoord = xcoord.wrapping_add(PLAYER_OAM_DRAW_OAM_2_X[yv]);
        let ycoord = self
            .game_state
            .player
            .tile_detection
            .y()
            .wrapping_sub(12)
            .wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_v_copy2())
            .wrapping_add(29) as u8;
        let mut oam_pos = ((if self
            .game_state
            .player
            .follower_link
            .water_ripple_or_grass_state()
            != 0
        {
            SHADOW_OAM_INDEXES_1[r4loc]
        } else {
            SHADOW_OAM_INDEXES_0[r4loc]
        } as u16
            + self.game_state.oam.sort_sprites_offset())
            >> 2) as usize;
        yv *= 2;
        for _ in 0..2 {
            let td = LINK_SHADOWS_CHARDATA[yv];
            if td != 0xffff {
                self.set_oam_charnum(
                    oam_pos,
                    (td & !0x3000) | self.game_state.oam.priority_value_2(),
                );
                self.set_oam_word_xy(oam_pos, xcoord, ycoord);
            }
            self.oam_state_mut().set_extended_byte(oam_pos, 0);
            xcoord = xcoord.wrapping_add(8);
            oam_pos += 1;
            yv += 1;
        }
    }

    fn link_oam_draw_foot_object(&mut self, r4loc: usize, mut oam_x: u8, mut oam_y: u8) {
        // $0D:AED1..AEDC

        let primary = self
            .game_state
            .player
            .follower_link
            .primary_water_grass_timer()
            .wrapping_add(1)
            & 0x0f;
        self.follower_link_state_mut()
            .set_primary_water_grass_timer(primary);
        if primary >= 9 {
            // $0D:AEDE..AEEC

            self.follower_link_state_mut()
                .set_primary_water_grass_timer(0);
            let secondary = self
                .game_state
                .player
                .follower_link
                .secondary_water_grass_timer()
                .wrapping_add(1)
                & 3;
            self.follower_link_state_mut()
                .set_secondary_water_grass_timer(secondary);
            if secondary == 3 {
                // $0D:AEEE

                self.follower_link_state_mut()
                    .set_secondary_water_grass_timer(0);
            } else {
                // BNE $AEF1 taken.

            }
        } else {
            // BCC $AEF1 taken.

        }
        // $0D:AEF1..AF2E. Every indexed table here ($AECD, $98DB, $98E7,
        // $A11C, the $A0FC shadow-index table) stays within its page.

        let i = self.game_state.player.follower_link.facing_mirror_index()
            + SHIELD_TYPE_TO_OFFS[self.game_state.inventory.items.shield_type() as usize] as usize;
        oam_x = add_i8(oam_x, OFFS_TO_SHADOW_GIVEN_DIR_X[i]);
        oam_y = add_i8(oam_y, OFFS_TO_SHADOW_GIVEN_DIR_Y[i]);
        let oam_pos = ((SHADOW_OAM_INDEXES_1[r4loc] as u16
            + self.game_state.oam.sort_sprites_offset())
            >> 2) as usize;
        let yv = if self
            .game_state
            .player
            .follower_link
            .water_ripple_or_grass_state()
            == 2
        {
            // $0D:AF30..AF3F scans the seven bytes at $AECA from Y=6 down
            // for $0354 and clears $8D on a match; $AF41 overwrites $8D
            // either way, so the translation only charges the scan.
            const FOOT_SCAN_TABLE: [u8; 7] = [0x0a, 0x02, 0x0e, 0x04, 0x04, 0x08, 0x08];
            let computed = self.game_state.oam.player_oam_computed_value();
            let _scan = match (0..7).rev().position(|y| FOOT_SCAN_TABLE[y] == computed) {
                // Unmatched passes: 80 + 6 (BNE) + 30 + 6 (BPL); match: 80 + 46.
                Some(misses) => 16 + misses as u64 * 122 + 126,
                // Seven misses, the last BPL falls through.
                None => 16 + 6 * 122 + 116,
            };
            let _step_cost = if self.game_state.player.follower_link.animation_step() >= 3 {
                30
            } else {
                6
            };

            let yv = if self.game_state.player.follower_link.animation_step() >= 3 {
                self.game_state
                    .player
                    .follower_link
                    .animation_step()
                    .wrapping_sub(3)
            } else {
                self.game_state.player.follower_link.animation_step()
            };
            self.region_mut().set_overlay_high(yv.wrapping_mul(4));
            yv.wrapping_add(8) as usize
        } else {
            // BNE $AF58 taken, $0D:AF58..AF5F.

            let timer = self
                .game_state
                .player
                .follower_link
                .secondary_water_grass_timer();
            self.region_mut().set_overlay_high(timer.wrapping_mul(4));
            5 + timer as usize
        };
        // $0D:AF60..AF9C

        if yv >= 11 {
            self.set_oam_charnum(oam_pos, self.game_state.oam.priority_value_2());
            self.set_oam_charnum(oam_pos + 1, 0x00ae | self.game_state.oam.priority_value_2());
        } else {
            self.set_oam_charnum(
                oam_pos,
                (LINK_SHADOWS_CHARDATA[yv * 2] & !0x3000) | self.game_state.oam.priority_value_2(),
            );
            self.set_oam_charnum(
                oam_pos + 1,
                LINK_SHADOWS_CHARDATA[yv * 2 + 1] | self.game_state.oam.priority_value_2(),
            );
        }
        self.oam_state_mut().set_entry_x(oam_addr(oam_pos), oam_x);
        self.oam_state_mut()
            .set_entry_x(oam_addr(oam_pos + 1), oam_x.wrapping_add(8));
        self.oam_state_mut().set_entry_y(oam_addr(oam_pos), oam_y);
        self.oam_state_mut()
            .set_entry_y(oam_addr(oam_pos + 1), oam_y);
        self.oam_state_mut().set_extended_word(oam_pos, 0);
    }

    fn link_oam_calculate_x_offset_relative_link(&mut self, x: u8) {
        let x = x as i8 as i32;
        let value = self.game_state.player.follower_link.x() as i32 + x
            - self.game_state.display.ppu_scroll_copy.bg2_h_copy2() as i32;
        self.follower_link_state_mut()
            .set_bit9_of_xcoord_word(((value >> 8) & 1) as u16);
    }
}

impl crate::zelda_rtl::PlayerUpdate<'_> {
    fn oam_set_weapon_vram_offsets(&mut self, r2: usize, sr: &mut SwordResult) -> bool {
        let j = PLAYER_OAM_MAIN_SWORD_STUFF_ARRAY1[r2];
        if j < 0 {
            sr.r6 = 0xff;
            return true;
        }

        let j = j as usize;
        sr.r6 = j;
        sr.r12 = PLAYER_OAM_MAIN_SWORD_STUFF_ARRAY2[j];
        let mut y = PLAYER_OAM_MAIN_SWORD_STUFF_ARRAY3[j];
        if j < 29 {
            self.follower_link_state_mut()
                .set_sword_dma_graphics_index(y);
        } else {
            if self.state.follower_link.item_in_hand_has(5) {
                y = PLAYER_OAM_MAIN_SWORD_STUFF_ARRAY4[j - 29];
            }

            self.follower_link_state_mut().set_link_dma_staging_index(y);
        }

        false
    }

    fn oam_set_equipment_vram_offsets(&mut self, r2: usize, sr: &mut SwordResult) -> bool {
        let j = PLAYER_OAM_SHIELD_STUFF_ARRAY1[r2];
        if j < 0 {
            sr.r6 = 0xff;
            return true;
        }

        let j = j as usize;
        sr.r6 = j;
        let mut y = PLAYER_OAM_SHIELD_STUFF_ARRAY2[j];
        if j >= 8 {
            if self.state.follower_link.item_in_hand_has(5) {
                y = PLAYER_OAM_SHIELD_STUFF_ARRAY3[j - 8];
            }

            self.follower_link_state_mut().set_link_dma_staging_index(y);
            sr.r12 = if y & 7 != 0 { 0 } else { 2 };
        } else {
            self.follower_link_state_mut()
                .set_shield_dma_graphics_index(y);
            sr.r12 = 2;
        }

        false
    }
}
