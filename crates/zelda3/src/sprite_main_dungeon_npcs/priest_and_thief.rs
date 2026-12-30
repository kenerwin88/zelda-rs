//! Sanctuary Priest, Quarrel Bros, Thief, and Nice Thief handlers.

use super::*;

impl ZeldaState {
    pub(in crate::zelda_rtl) fn sprite_priest(&mut self, k: usize) {
        if self.sprite_slot_view(k).a() == 0 {
            self.priest_draw(k);
        }

        if self.sprite_return_if_inactive(k) {
            return;
        }

        self.sprite_behave_as_barrier(k);

        if self.sprite_track_body_to_head(k) {
            // ROM $05:DCFA
            self.sprite_move_xy(k);
        }

        match self.sprite_slot_view(k).subtype2() {
            0 => self.priest_dying(k),
            1 => self.priest_run_rescue_cutscene(k),
            2 => self.priest_chillin(k),
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn priest_spawn_mantle(&mut self, k: usize) {
        let marker_state = self.sprite_slot_view(15).state().wrapping_add(1);
        self.sprite_slot_view_mut(15).set_state(marker_state);
        let j = self.spawn_sprite_dynamically(k, 0x73).map(|(j, _)| j);
        self.sprite_slot_view_mut(15).set_state(0);
        let j = j.expect("Priest_SpawnMantle expected Sprite_SpawnDynamically to succeed");
        let mut slot = self.sprite_slot_view_mut(j);
        slot.masked_or_flags2(0xf0, 0x3);
        slot.set_x_low(0xF0);
        slot.set_x_high(4);
        slot.set_y_low(0x37);
        slot.set_y_high(2);
        slot.set_e(2);
        slot.set_flags4(11);
        slot.or_deflection_bits(0x20);
        slot.set_subtype2(1);
        let link_y = self.game_state.player.follower_link.y();
        if link_y < self.sprite_get_y(j) {
            self.sprite_slot_view_mut(j).set_c(1);
        }
    }

    pub(in crate::zelda_rtl) fn priest_dying(&mut self, k: usize) {
        const LAST_WORDS: u8 = 0;
        const FADE: u8 = 1;
        const DISAPPEAR: u8 = 2;

        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.set_head_direction(4);
        sprite.set_direction(4);
        match self.sprite_slot_view(k).ai_state() {
            LAST_WORDS => {
                // Priest_LyingOnGround $05:DD1F-DD27 LDA #$1B, LDY #0, JSL
                // Sprite_ShowSolicitedMessage, BCC (110); a shown message
                // runs $05:DD29-DD3D (254), else the BCC is taken (+6);

                if (self.sprite_show_solicited_message(k, 0x1b) & 0x100) != 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.increment_ai_state();
                    sprite.increment_graphics();
                    self.game_state.inventory.save_progress.or_progress_flags(0x2);
                    self.sprite_slot_view_mut(k).set_delay_aux2(128);
                }
            }
            FADE => {
                // Priest_FinalWords $05:DD3F-DD45 STZ $DC0,x, LDA $E10,x, BNE
                // (86); an expired timer runs $05:DD47 INC $D80,x (52), else
                // the BNE is taken (+6). $05:DD4A-DD56 (142) ends BNE $DD5E:
                // every eighth tick runs $05:DD58 LDA #$33, JSL
                // SpriteSfx_QueueSfx2WithPan (78), else it is taken (+6).
                self.sprite_slot_view_mut(k).set_graphics(0);
                if self.sprite_slot_view(k).delay_aux2() == 0 {
                    self.sprite_slot_view_mut(k).increment_ai_state();
                }
                let a = self.game_state.frame.frame_counter & 2;
                self.sprite_slot_view_mut(k).set_a(a);
                if (self.sprite_slot_view(k).delay_aux2() & 7) == 0 {
                    self.sprite_sfx_queue_sfx2_with_pan(k, 0x33);
                }
            }
            DISAPPEAR => {
                // Priest_Die $05:DD5F-DD62 STZ $DD0,x : RTS (80).

                self.sprite_slot_view_mut(k).set_state(0);
            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn priest_run_rescue_cutscene(&mut self, k: usize) {
        const GREET: u8 = 0;
        const EXPLAIN: u8 = 1;
        const CHECK_ANSWER: u8 = 2;
        const FOLLOW_UP: u8 = 3;

        match self.sprite_slot_view(k).ai_state() {
            GREET => {
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_head_direction(0);
                sprite.set_direction(0);
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.sprite_show_message_unconditional(0x17);
                    self.sprite_slot_view_mut(k).increment_ai_state();
                    self.follower_state_mut().set_zelda_rescue_cutscene_state(1);
                    self.priest_spawn_rescued_princess();
                    self.follower_link_state_mut().immobilize();
                    self.game_state.inventory.save_progress.set_map_icons_indicator(1);
                }
            }
            EXPLAIN => {
                if self
                    .game_state
                    .sprites
                    .follower_runtime
                    .zelda_rescue_cutscene_state()
                    == 2
                {
                    self.sprite_show_message_unconditional(0x18);
                    self.sprite_slot_view_mut(k).increment_ai_state();
                }
            }
            CHECK_ANSWER => {
                if self.multiselect_choice().value_word() == 0 {
                    self.sprite_slot_view_mut(k).increment_ai_state();
                    self.follower_link_state_mut().clear_immobilized();
                } else {
                    self.sprite_slot_view_mut(k).set_ai_state(EXPLAIN);
                }
            }
            FOLLOW_UP => {
                let head_direction = self.sprite_direction_to_face_link(k) ^ 3;
                self.sprite_slot_view_mut(k)
                    .set_head_direction(head_direction);
                let j = self.sprite_show_solicited_message(k, 0x16);
                if (j & 0x100) != 0 {
                    let v = j as u8;
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_direction(v);
                    sprite.set_head_direction(v);
                }
            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn priest_chillin(&mut self, k: usize) {
        let head_direction = self.sprite_direction_to_face_link(k) ^ 3;
        self.sprite_slot_view_mut(k)
            .set_head_direction(head_direction);
        let m: u16 = if (self.game_state.inventory.player_resources.pendant_flags() & 7) == 7 {
            0x1a
        } else if self
            .game_state
            .inventory
            .save_progress
            .map_icons_indicator()
            >= 3
        {
            0x19
        } else {
            0x16
        };

        let j = self.sprite_show_solicited_message(k, m);
        if (j & 0x100) != 0 {
            let v = j as u8;
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_direction(v);
            sprite.set_head_direction(v);
            self.game_state.inventory.player_resources.set_heart_filler(0xa0);
        }
    }

    pub(in crate::zelda_rtl) fn sprite_quarrel_bros(&mut self, k: usize) {
        self.quarrel_bros_draw(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        self.sprite_track_body_to_head(k);
        let head_direction = self.sprite_direction_to_face_link(k) ^ 3;
        self.sprite_slot_view_mut(k)
            .set_head_direction(head_direction);
        if (self.game_state.world.location.dungeon_room_index() & 1) == 0 {
            self.sprite_show_solicited_message(k, 0x131);
        } else if (self.game_state.dungeon.doors.opened_doors() & 0xff00) == 0 {
            self.sprite_show_solicited_message(k, 0x12f);
        } else {
            self.sprite_show_solicited_message(k, 0x130);
        }
        self.sprite_behave_as_barrier(k);
    }

    pub(in crate::zelda_rtl) fn priest_spawn_rescued_princess(&mut self) {
        let Some((k, _)) = self.spawn_sprite_dynamically(0, 0x76) else {
            return;
        };
        let tag_idx = self.game_state.sprites.follower_runtime.data_index() as usize;
        let layer_bits = self.tagalong_slot(tag_idx).direction();
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.set_direction(layer_bits);
        sprite.set_head_direction(layer_bits);
        let lx = self.game_state.player.follower_link.x();
        let ly = self.game_state.player.follower_link.y();
        self.sprite_set_x(k, lx);
        self.sprite_set_y(k, ly);
        self.sprite_slot_view_mut(k).set_subtype2(1);
        self.follower_state_mut().set_indicator(0);
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.increment_ignore_projectile();
        sprite.set_flags4(3);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_uncle_and_priest_bounce(&mut self, k: usize) {
        let room = self.game_state.world.location.dungeon_room_index();
        if room == 18 {
            self.priest_spawn_mantle(k);
            if self.game_state.inventory.save_progress.progress_indicator() >= 3 {
                self.game_state.inventory.save_progress.or_progress_flags(2);
            }
            if self.game_state.inventory.save_progress.progress_flags() & 2 != 0 {
                self.sprite_slot_view_mut(k).set_state(0);
                return;
            }
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_e(1);
            sprite.masked_or_flags2(0xf0, 0x2);
            sprite.set_flags4(3);
            let j: usize;
            if self.game_state.inventory.items.sword_type() >= 2 {
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_direction(4);
                sprite.set_graphics(0);
                j = 0;
            } else {
                let v = self.sprite_direction_to_face_link(k) ^ 3;
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_direction(v);
                sprite.set_head_direction(v);
                if self.game_state.sprites.follower_runtime.indicator() == 1 {
                    self.game_state.inventory.save_progress.or_progress_flags(0x4);
                    self.set_overworld_event_bits(0x1b, 0x20);
                    self.sprite_slot_view_mut(k).set_delay_main(170);
                    j = 1;
                } else {
                    j = 2;
                }
            }
            self.sprite_slot_view_mut(k).set_subtype2(j as u8);
            let x = self.sprite_get_x(k);
            self.sprite_set_x(k, x.wrapping_sub(6));
            let y = self.sprite_get_y(k);
            let dy = UNCLE_AND_SAGE_Y[j] as u16;
            self.sprite_set_y(k, y.wrapping_add(dy));
            self.sprite_slot_view_mut(k).increment_ignore_projectile();
            self.follower_state_mut().set_zelda_rescue_cutscene_state(0);
        } else if room == 4 {
            if (self.game_state.inventory.save_progress.progress_flags() & 0x10) == 0 {
                let x_low = self.sprite_slot_view(k).x_low().wrapping_add(8);
                self.sprite_slot_view_mut(k).set_x_low(x_low);
            } else {
                self.sprite_slot_view_mut(k).set_state(0);
            }
        } else if (self.game_state.inventory.save_progress.progress_flags() & 1) == 0 {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_direction(3);
            sprite.set_subtype2(1);
        } else {
            self.sprite_slot_view_mut(k).set_state(0);
        }
    }

    pub(in crate::zelda_rtl) fn priest_draw(&mut self, k: usize) {
        let j = (self.sprite_slot_view(k).direction() as usize) * 2
            + self.sprite_slot_view(k).graphics() as usize;
        let mut info = self.sprite_draw_multiple_player_deferred(k, PRIEST_DRAW_FRAMES[j]);
        self.sprite_draw_shadow_custom(k, &mut info, 10);
    }

    // ----- Thief cluster ------------------------------------------------

    pub(in crate::zelda_rtl) fn sprite_c4_thief(&mut self, k: usize) {
        const WATCH_LINK: u8 = 0;
        const FACE_LINK: u8 = 1;
        const CHASE: u8 = 2;
        const STEAL: u8 = 3;

        self.thief_draw(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        if self.sprite_return_if_recoiling(k) {
            return;
        }
        // ROM $1D:C8E2 JSL $06:F2AA
        self.sprite_check_damage_from_link(k);
        if self.sprite_slot_view(k).ai_state() != STEAL {
            let j = self.sprite_direction_to_face_link(k);
            self.sprite_slot_view_mut(k).set_head_direction(j);
            if (j ^ self.sprite_slot_view(k).direction()) == 1 {
                self.sprite_slot_view_mut(k).set_direction(j);
            }
        }

        match self.sprite_slot_view(k).ai_state() {
            WATCH_LINK => {
                self.thief_check_collision_with_link(k);
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let link_x = self.game_state.player.follower_link.x();
                    let link_y = self.game_state.player.follower_link.y();
                    let cur_x = self.game_state.sprites.workspace.current_sprite_x();
                    let cur_y = self.game_state.sprites.workspace.current_sprite_y();
                    if link_x.wrapping_sub(cur_x).wrapping_add(0x50) < 0xa0
                        && link_y.wrapping_sub(cur_y).wrapping_add(0x50) < 0xa0
                    {
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.increment_ai_state();
                        sprite.set_delay_main(16);
                    }
                }
                let graphics = THIEF_GFX[usize::from(self.sprite_slot_view(k).direction())];
                self.sprite_slot_view_mut(k).set_graphics(graphics);
            }
            FACE_LINK => {
                self.thief_check_collision_with_link(k);
                let dir = self.sprite_direction_to_face_link(k);
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_direction(dir);
                sprite.set_head_direction(dir);
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_ai_state(CHASE);
                    sprite.set_delay_main(32);
                }
                self.thief_common(k);
            }
            CHASE => {
                self.sprite_apply_speed_towards_link(k, 18);
                if self.sprite_slot_view(k).wall_collision() == 0 {
                    self.sprite_move_xy(k);
                }
                self.sprite_check_tile_collision(k);
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let link_x = self.game_state.player.follower_link.x();
                    let link_y = self.game_state.player.follower_link.y();
                    let cur_x = self.game_state.sprites.workspace.current_sprite_x();
                    let cur_y = self.game_state.sprites.workspace.current_sprite_y();
                    if link_x.wrapping_sub(cur_x).wrapping_add(0x50) >= 0xa0
                        || link_y.wrapping_sub(cur_y).wrapping_add(0x50) >= 0xa0
                    {
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.set_ai_state(WATCH_LINK);
                        sprite.set_delay_main(128);
                    }
                }
                if self.sprite_check_damage_to_link(k) {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.increment_ai_state();
                    sprite.set_delay_main(32);
                    self.thief_spill_items(k);
                    self.sprite_sfx_queue_sfx2_with_pan(k, 0xb);
                }
                self.thief_common(k);
            }
            STEAL => self.thief_stealing(k),
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn thief_stealing(&mut self, k: usize) {
        // $1D:C9DF..CA23: complete state-three self; animation, scan,
        // collision, movement and direction children stay separate.

        self.thief_check_collision_with_link(k);

        let j = self.thief_scan_for_booty(k);

        if self.sprite_slot_view(k).delay_main() == 0 {
            self.sprite_slot_view_mut(k).increment_subtype2();
            let i = 4 + self
                .sprite_slot_view(k)
                .direction()
                .wrapping_add(self.sprite_slot_view(k).subtype2() & 4);
            self.sprite_slot_view_mut(k)
                .set_graphics(THIEF_GFX[usize::from(i)]);

            if self.sprite_slot_view(k).wall_collision() == 0 {
                self.sprite_move_xy(k);
            }

            self.sprite_check_tile_collision(k);

            let direction = self.sprite_slot_view(k).head_direction();
            self.sprite_slot_view_mut(k).set_direction(direction);
        }

        if (((k as u8) ^ self.game_state.frame.frame_counter) & 3) == 0 {
            let j = usize::from(j);
            // No booty returns Y=$FF; the caller still reads that raw index.
            let target_x = self.sprite_get_x(j);
            let target_y = self.sprite_get_y(j);
            let head_direction =
                self.sprite_direction_to_face_location(k, target_x, target_y);

            self.sprite_slot_view_mut(k)
                .set_head_direction(head_direction);
        }

    }

    pub(super) fn thief_common(&mut self, k: usize) {
        if (self.game_state.frame.frame_counter & 31) == 0 {
            let direction = self.sprite_slot_view(k).head_direction();
            self.sprite_slot_view_mut(k).set_direction(direction);
        }
        self.sprite_slot_view_mut(k).increment_subtype2();
        let i = 4 + self
            .sprite_slot_view(k)
            .direction()
            .wrapping_add(self.sprite_slot_view(k).subtype2() & 4);
        self.sprite_slot_view_mut(k)
            .set_graphics(THIEF_GFX[usize::from(i)]);
    }

    pub(in crate::zelda_rtl) fn thief_scan_for_booty(&mut self, k: usize) -> u8 {
        for j in (0..=15usize).rev() {
            if self.sprite_slot_view(j).state() != 0 {
                let t = self.sprite_slot_view(j).sprite_type();

                if t == 0xdc || t == 0xe1 || t == 0xd9 {
                    self.thief_target_booty(k, j);

                    return j as u8;
                }
            }

        }

        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.set_ai_state(0);
        sprite.set_delay_main(64);
        0xff
    }

    pub(in crate::zelda_rtl) fn thief_target_booty(&mut self, k: usize, j_in: usize) {
        let fc = self.game_state.frame.frame_counter as usize;
        if (k ^ fc) & 3 == 0 {
            let tx = self.sprite_get_x(j_in);
            let ty = self.sprite_get_y(j_in);
            // ROM $1D:CA69
            let pt = self.sprite_project_speed_towards_location_long_marked(k, tx, ty, 19);

            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_x_velocity(pt.x);
            sprite.set_y_velocity(pt.y);
        }

        for j in (0..=15usize).rev() {
            // Note: C uses `!((j ^ fc) & 3 | sprite_delay_aux4[j])` — `|` has
            // lower precedence than `&`, so the parens evaluate to
            // `((j^fc)&3) | aux4[j]`.
            let cond = (((j ^ fc) & 3) as u8) | self.sprite_slot_view(j).delay_aux4();
            if cond != 0 {  }
            else {
                if self.sprite_slot_view(j).state() == 0 {  }
                else {
                    let _t = self.sprite_slot_view(j).sprite_type();

                }
            }
            if cond == 0 && self.sprite_slot_view(j).state() != 0 {
                let t = self.sprite_slot_view(j).sprite_type();
                if t == 0xdc || t == 0xe1 || t == 0xd9 {
                    self.thief_grab_booty(k, j);
                }
            }

        }

    }

    pub(in crate::zelda_rtl) fn thief_grab_booty(&mut self, k: usize, j: usize) {
        let cur_x = self.game_state.sprites.workspace.current_sprite_x();
        let cur_y = self.game_state.sprites.workspace.current_sprite_y();
        let dx = self.sprite_get_x(j).wrapping_sub(cur_x).wrapping_add(8);
        let dy = self.sprite_get_y(j).wrapping_sub(cur_y).wrapping_add(12);

        if dx < 16 && dy < 24 {
            self.sprite_slot_view_mut(j).set_state(0);
            let t = self.sprite_slot_view(j).sprite_type().wrapping_sub(0xd8) as usize;
            // Original passes `t` (item index) to QueueSfx3WithPan; the
            // helper uses it to index `sprite_x_lo` for panning — we keep
            // the same semantics by passing the slot index `t`.
            self.sprite_sfx_queue_sfx3_with_pan(t, ABSORPTION_SFX[t]);

            self.sprite_slot_view_mut(k).set_delay_main(14);
        }

    }

    pub(in crate::zelda_rtl) fn thief_check_collision_with_link(&mut self, k: usize) {
        // ROM $1D:CAF2
        if self.sprite_check_damage_same_layer_long_marked(k) {
            let pt = self.sprite_project_speed_towards_link(k, 32);
            self.follower_link_state_mut()
                .set_actual_velocity_xy(pt.x, pt.y);
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_y_recoil(pt.y ^ 0xff);
            sprite.set_x_recoil(pt.x ^ 0xff);
            self.follower_link_state_mut().set_incapacitated_timer(4);
            self.sprite_slot_view_mut(k).set_f(12);
            self.sprite_sfx_queue_sfx2_with_pan(k, 0xb);
        }
    }

    pub(in crate::zelda_rtl) fn thief_spill_items(&mut self, k: usize) {
        // $1D:CB30..CBD5, M8/X8; RNG and spawn calls charge only their opcodes here.

        self.game_state.scratch_counter.set(5);
        loop {
            let pick = self.get_random_number() & 3;

            self.sprite_workspace_mut().set_shared_scratch_a(pick);
            let count: u16 = if pick == 1 {
                self.game_state.inventory.player_resources.arrows() as u16
            } else if pick == 2 {
                self.game_state.inventory.player_resources.bombs() as u16
            } else {
                self.game_state.inventory.player_resources.rupees_goal()
            };

            if count == 0 {
                return;
            }

            let spawned = self.spawn_sprite_dynamically_ex(k, THIEF_SPAWN_ITEMS[pick as usize], 7);

            let Some((j, _)) = spawned else {
                return;
            };

            if pick == 1 {
                self.game_state.inventory.player_resources.decrement_arrows();
            } else if pick == 2 {
                self.game_state.inventory.player_resources.decrement_bombs();
            } else {
                let cur = self.game_state.inventory.player_resources.rupees_goal();
                self.game_state.inventory.player_resources
                    .set_rupees_goal(cur.wrapping_sub(1));
            }

            let lx = self.game_state.player.follower_link.x();
            let ly = self.game_state.player.follower_link.y();
            self.sprite_set_x(j, lx);
            self.sprite_set_y(j, ly);
            self.sprite_slot_view_mut(j).set_z_velocity(0x18);
            let tc = self.game_state.scratch_counter.value() as usize;
            self.sprite_slot_view_mut(j)
                .set_x_velocity(THIEF_SPAWN_XVEL[tc] as u8);
            self.sprite_slot_view_mut(j)
                .set_y_velocity(THIEF_SPAWN_YVEL[tc] as u8);
            let mut slot = self.sprite_slot_view_mut(j);
            slot.set_delay_aux4(32);
            slot.set_head_direction(1);
            slot.set_stunned(255);
            // `--tmp_counter` then `!sign8(...)` continues while non-negative.
            let new_tc = self.game_state.scratch_counter.decrement();
            if (new_tc as i8) < 0 {
                break;
            }

        }

    }

    pub(in crate::zelda_rtl) fn thief_draw(&mut self, k: usize) {
        // $1D:CC9E..CCDA; $8549 and shadow remain separately owned children.

        let gfx = self.sprite_slot_view(k).graphics() as usize;
        let mut info = self.sprite_draw_multiple(k, THIEF_DRAW_FRAMES[gfx]);

        if self.sprite_slot_view(k).pause() == 0 {
            self.thief_draw_apply_head_overrides_for_dn(k);
            // ROM $1D:CCD5
            self.sprite_draw_shadow_custom(k, &mut info, 10);
        }

    }

    pub(in crate::zelda_rtl) fn nice_thief_animate(&mut self, k: usize) {
        if (self.game_state.frame.frame_counter & 3) == 0 {
            self.sprite_slot_view_mut(k).set_graphics(2);
            let dir = self.sprite_direction_to_face_link(k);
            self.sprite_slot_view_mut(k)
                .set_head_direction(if dir == 3 { 2 } else { dir });
        }
        self.oam_allocate_defer_to_player(k);
        self.thief_draw(k);
    }

    // ----- Kiki cluster -------------------------------------------------
}
