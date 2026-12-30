//! Crystal Maiden, Princess Zelda, Uncle, and Sanctuary Mantle handlers.

use super::*;

impl ZeldaState {
    pub(in crate::zelda_rtl) fn uncle_passage_item_receipt_starts_this_main_slice(&self) -> bool {
        if self.game_state.frame.main_module != 7 || self.game_state.frame.submodule != 0 {
            return false;
        }
        (0..16).rev().any(|k| {
            let sprite = self.sprite_slot_view(k);
            sprite.sprite_type() == SPRITE_TYPE_UNCLE_AND_PRIEST
                && sprite.e() == 0
                && sprite.subtype2() != 0
                && sprite.ai_state() == 1
                && !self.sprite_return_if_inactive(k)
        })
    }

    pub(in crate::zelda_rtl) fn sprite_ab_crystal_maiden(&mut self, k: usize) {
        // $1E:CE03..CE20: runs inside SpriteActive3_Main's scope.

        let x = self
            .game_state
            .sprites
            .workspace
            .current_sprite_x()
            .wrapping_sub(self.game_state.dungeon.moving_floor.floor_x_offset());
        let y = self
            .game_state
            .sprites
            .workspace
            .current_sprite_y()
            .wrapping_sub(self.game_state.dungeon.moving_floor.floor_y_offset());
        self.sprite_workspace_mut().set_current_sprite_x(x);
        self.sprite_workspace_mut().set_current_sprite_y(y);

        if self.sprite_slot_view(k).ai_state() >= 3 {
            self.crystal_maiden_draw(k);
        } else {
            // BCC $CE26 taken.

        }
        // $1E:CE26..CE2E

        self.activate_nmi_thread();
        if crate::debug_env::var_os!("ZELDA3_DEBUG_POLY").is_some() {
            eprintln!(
                "[POLY] host={} maiden call: module={:02x}/{:02x} did_run_step={} e={:#x} ai={}",
                self.frame_ctr_dbg,
                self.game_state.frame.main_module,
                self.game_state.frame.submodule,
                self.game_state.ending.attract_scene.intro_did_run_step(),
                self.sprite_slot_view(k).e(),
                self.sprite_slot_view(k).ai_state(),
            );
        }
        if self.game_state.ending.attract_scene.intro_did_run_step() == 0 {
            self.crystal_maiden_run_cutscene(k);
            self.mark_poly_thread_go();
        } else {
            // BNE $CE38 taken, RTS.

        }
    }

    pub(in crate::zelda_rtl) fn crystal_maiden_run_cutscene(&mut self, k: usize) {
        const HIDE_BACKGROUND: u8 = 0;
        const SHOW_BACKGROUND: u8 = 1;
        const SHRINK_CRYSTAL: u8 = 2;
        const START_FILTER: u8 = 3;
        const FINISH_FILTER: u8 = 4;
        const TELL_STORY: u8 = 5;
        const ASK_TO_REPEAT: u8 = 6;
        const CHECK_ANSWER: u8 = 7;
        const EXIT_DUNGEON: u8 = 8;

        // $1E:CE39..CE47

        self.sprite_slot_view_mut(k).increment_e();
        self.poly_runtime_mut().add_angle_b(6);
        if self.game_state.frame.submodule != 0 {
            return;
        }

        // BEQ $CE4A taken, LDA $0D80,x, JSL JumpTableLocal; its PLY frame
        // owns 52 cycles. Every handler below ends in the RTS that leaves
        // this routine.

        match self.sprite_slot_view(k).ai_state() {
            HIDE_BACKGROUND => {
                // $1E:CE63 CrystalMaiden_DisableSubscreen.

                self.set_sub_screen_layers(0);
                self.sprite_slot_view_mut(k).increment_ai_state();
            }
            SHOW_BACKGROUND => {
                // $1E:CE69 CrystalMaiden_EnableSubscreen.

                self.set_sub_screen_layers(1);
                self.sprite_slot_view_mut(k).increment_ai_state();
            }
            SHRINK_CRYSTAL => {
                // $1E:CE71 CrystalMaiden_WaitForCrystalGrowth.

                if self.game_state.poly.runtime.config1() < 6 {
                    // $1E:CE78..CE7E

                    self.poly_runtime_mut().clear_config1();
                    self.sprite_slot_view_mut(k).increment_ai_state();
                } else {
                    // BCS $CE7F taken, $1E:CE7F..CE86.

                    self.poly_runtime_mut().subtract_config1(3);
                    if self.game_state.poly.runtime.config1() >= 64 {
                        self.ancilla_add_sword_charge_sparkle_from_ancilla(
                            self.sprite_slot_view(k).a() as usize,
                        );
                    } else {
                        // BCC $CE92 taken, RTS.

                    }
                }
            }
            START_FILTER => {
                self.sprite_slot_view_mut(k).increment_ai_state();
                self.crystal_maiden_palette_filter_step(k);
            }
            FINISH_FILTER => self.crystal_maiden_palette_filter_step(k),
            TELL_STORY => {
                // $1E:CECE CrystalMaiden_GiveSpeech: Y = $040C - $0A.

                let mut j =
                    i32::from(self.game_state.inventory.save_progress.palace_index_x2()) - 10;
                if j == 2
                    && self
                        .game_state
                        .inventory
                        .save_progress
                        .map_icons_indicator()
                        < 7
                {
                    self.game_state.inventory.save_progress.set_map_icons_indicator(7);
                }
                // $1E:CEE7..CEE9

                if j == 14
                    && (self.game_state.inventory.player_resources.crystal_flags() & 0x7f) != 0x7f
                {
                    j = 16;
                }

                self.sprite_show_message_unconditional(CRYSTAL_MAIDEN_MSGS[(j >> 1) as usize]);
                self.sprite_slot_view_mut(k).increment_ai_state();
                if (self.game_state.inventory.player_resources.crystal_flags() & 0x7f) == 0x7f {
                    self.game_state.inventory.save_progress.set_map_icons_indicator(8);
                } else {
                    // BNE $CF17 taken, RTS.

                }
            }
            ASK_TO_REPEAT => {
                // $1E:CF18 CrystalMaiden_DoYouUnderstand.

                self.sprite_show_message_unconditional(0x13a);
                self.sprite_slot_view_mut(k).increment_ai_state();
            }
            CHECK_ANSWER => {
                // $1E:CF24 CrystalMaiden_GoodLuckKid.

                if self.multiselect_choice().value() != 0 {
                    // $1E:CF29..CF2E

                    self.sprite_slot_view_mut(k).set_ai_state(TELL_STORY);
                } else {
                    // BEQ $CF2F taken, $1E:CF2F..CF3A.

                    self.sprite_show_message_unconditional(0x139);
                    self.sprite_slot_view_mut(k).increment_ai_state();
                }
            }
            EXIT_DUNGEON => {
                // $1E:CF3B CrystalMaiden_KickOutOfDungeon.

                self.set_sub_screen_layers(0);
                self.prepare_dungeon_exit_from_boss_fight();
                self.sprite_slot_view_mut(k).set_state(0);
            }
            _ => {}
        }
    }

    pub(super) fn crystal_maiden_palette_filter_step(&mut self, k: usize) {
        // $1E:CE96..CE9B

        if self.sprite_slot_view(k).e() & 1 == 0 {
            self.palette_filter_sp5f();
            if self.game_state.display.palette_filter.countdown() == 0 {
                self.sprite_slot_view_mut(k).increment_ai_state();
                self.follower_link_state_mut().immobilize();
                self.follower_link_state_mut().set_receive_item_index(0);
                self.follower_link_state_mut().clear_item_hold_pose();
                self.follower_link_state_mut().clear_animation_step();
                self.follower_link_state_mut().set_facing(0);
            } else {
                // BNE $CEBB taken, RTS.

            }
        } else {
            // BNE $CEBB taken, RTS.

        }
    }

    pub(in crate::zelda_rtl) fn sprite_76_zelda(&mut self, k: usize) {
        {
            self.sprite_76_zelda_main(k);

        }

    }

    pub(super) fn sprite_76_zelda_main(&mut self, k: usize) {
        self.crystal_maiden_draw(k);

        if self.sprite_return_if_inactive(k) {
            return;
        }

        self.sprite_behave_as_barrier(k);
        if self.sprite_track_body_to_head(k) {
            self.sprite_move_xy(k);
        }
        // LDA subtype2, JSL JumpTableLocal; its PLY frame owns52 cycles.

        match self.sprite_slot_view(k).subtype2() {
            0 => self.zelda_in_cell(k),
            1 => self.zelda_entering_sanctuary(k),
            2 => self.zelda_at_sanctuary(k),
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn zelda_in_cell(&mut self, k: usize) {
        const WAIT_FOR_LINK: u8 = 0;
        const LEAVE_CELL: u8 = 1;
        const EXPLAIN: u8 = 2;
        const CHECK_ANSWER: u8 = 3;
        const FOLLOW_LINK: u8 = 4;

        let dir = self.sprite_direction_to_face_link(k) ^ 3;
        self.sprite_slot_view_mut(k).set_head_direction(dir);
        match self.sprite_slot_view(k).ai_state() {
            WAIT_FOR_LINK => {
                if !self.sprite_check_damage_to_link_same_layer(k) {
                    return;
                }
                self.sprite_slot_view_mut(k).increment_ai_state();
                self.follower_link_state_mut().increment_immobilized_flag();
                let j = self.sprite_slot_view(k).head_direction() as usize;
                self.sprite_slot_view_mut(k)
                    .set_x_velocity(ZELDA_XVEL[j] as u8);
                self.sprite_slot_view_mut(k)
                    .set_y_velocity(ZELDA_YVEL[j] as u8);
                self.sprite_slot_view_mut(k).set_delay_main(16);
            }
            LEAVE_CELL => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.sprite_slot_view_mut(k).increment_ai_state();
                    self.sprite_show_message_unconditional(0x1c);
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_x_velocity(0);
                    sprite.set_y_velocity(0);
                    self.set_music_control(25);
                }
                let graphics = self.game_state.frame.frame_counter >> 3 & 1;
                self.sprite_slot_view_mut(k).set_graphics(graphics);
            }
            EXPLAIN => {
                self.sprite_slot_view_mut(k).increment_ai_state();
                self.sprite_show_message_unconditional(0x25);
            }
            CHECK_ANSWER => {
                if self.multiselect_choice().value() != 0 {
                    self.sprite_slot_view_mut(k).set_ai_state(EXPLAIN);
                } else {
                    self.sprite_slot_view_mut(k).increment_ai_state();
                    self.sprite_show_message_unconditional(0x24);
                }
            }
            FOLLOW_LINK => {
                self.follower_link_state_mut().clear_immobilized();
                self.game_state.inventory.save_progress.set_which_starting_point(2);
                self.save_palace_deaths();
                self.follower_state_mut().set_indicator(1);
                self.dungeon_flag_room_data_quadrants();
                self.sprite_become_follower(k);
                self.sprite_slot_view_mut(k).set_state(0);
                self.set_music_control(16);
            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn zelda_entering_sanctuary(&mut self, k: usize) {
        const WALK_IN: u8 = 0;
        const SPEAK: u8 = 1;
        const FOLLOW_UP: u8 = 2;

        match self.sprite_slot_view(k).ai_state() {
            WALK_IN => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    let j = self.sprite_slot_view(k).a() as usize;
                    if j >= 4 {
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.increment_ai_state();
                        sprite.set_head_direction(0);
                        sprite.set_direction(0);
                        sprite.set_x_velocity(0);
                        sprite.set_y_velocity(0);
                        return;
                    }
                    self.sprite_slot_view_mut(k)
                        .set_delay_main(ZELDA_ENTERING_SANCTUARY_DELAYS[j]);
                    let dir = ZELDA_ENTERING_SANCTUARY_DIRECTIONS[j];
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_direction(dir);
                    sprite.set_head_direction(dir);
                    sprite.increment_a();
                    self.sprite_slot_view_mut(k)
                        .set_x_velocity(ZELDA_XVEL[dir as usize] as u8);
                    self.sprite_slot_view_mut(k)
                        .set_y_velocity(ZELDA_YVEL[dir as usize] as u8);
                }
                let graphics = self.game_state.frame.frame_counter >> 3 & 1;
                self.sprite_slot_view_mut(k).set_graphics(graphics);
            }
            SPEAK => {
                self.sprite_show_message_unconditional(0x1d);
                self.sprite_slot_view_mut(k).increment_ai_state();
                self.follower_state_mut().set_zelda_rescue_cutscene_state(2);
                self.game_state.inventory.save_progress.set_which_starting_point(1);
                self.save_palace_deaths();
                self.game_state.inventory.save_progress.set_progress_indicator(2);
                self.sprite_load_graphics_properties_light_world_only();
            }
            FOLLOW_UP => {
                let dir = self.sprite_direction_to_face_link(k) ^ 3;
                self.sprite_slot_view_mut(k).set_head_direction(dir);
                let j = self.sprite_show_solicited_message(k, 0x1e);
                if j & 0x100 != 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_direction(j as u8);
                    sprite.set_head_direction(j as u8);
                }
            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn zelda_at_sanctuary(&mut self, k: usize) {
        let dir = self.sprite_direction_to_face_link(k) ^ 3;
        self.sprite_slot_view_mut(k).set_head_direction(dir);
        let msg = if self.game_state.inventory.player_resources.pendant_flags() & 7 == 7 {
            0x27
        } else if self
            .game_state
            .inventory
            .save_progress
            .map_icons_indicator()
            >= 3
        {
            0x26
        } else {
            0x1e
        };
        let j = self.sprite_show_solicited_message(k, msg);
        if j & 0x100 != 0 {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_direction(j as u8);
            sprite.set_head_direction(j as u8);
            self.game_state.inventory.player_resources.set_heart_filler(0xa0);
        }
    }

    // ----- Priest cluster -----------------------------------------------

    pub(in crate::zelda_rtl) fn sprite_73_uncle_and_priest(&mut self, k: usize) {
        {
            // Sprite_73_UncleAndPriest $05:DB86 (JSL target, m8 x8):

            {
                // Sprite_UncleAndSage $05:DB8E (JSR target): LDA $E90,x (32),
                // JSL JumpTableLocal (62 + 414) into the three-entry table at

                match self.sprite_slot_view(k).e() {
                    0 => self.sprite_uncle(k),
                    1 => self.sprite_priest(k),
                    2 => self.sprite_sanctuary_mantle(k),
                    _ => {}
                }
            }

        }

    }

    pub(in crate::zelda_rtl) fn sprite_uncle(&mut self, k: usize) {
        self.uncle_draw(k);

        if self.sprite_return_if_inactive(k) {
            return;
        }

        if self.sprite_slot_view(k).subtype2() == 0 {
            self.uncle_at_house(k);
        } else {
            self.uncle_in_passage(k);
        }
    }

    pub(in crate::zelda_rtl) fn uncle_at_house(&mut self, k: usize) {
        const OPENING_DIALOGUE: u8 = 0;
        const FADE_ROOM: u8 = 1;
        const FAREWELL: u8 = 2;
        const LEAVE_HOUSE: u8 = 3;
        const FINISH_SCENE: u8 = 4;

        // ROM $05:DE3E
        self.sprite_move_xy(k);

        match self.sprite_slot_view(k).ai_state() {
            OPENING_DIALOGUE => {
                // Uncle_TriggerTelepathy $05:DE52-DE71 (380; the JSL
                // Sprite_ShowMessageUnconditional callee charges itself).

                self.follower_link_state_mut()
                    .set_previous_position(0x0940, 0x215a);
                self.sprite_show_message_unconditional(0x1f);
                self.sprite_slot_view_mut(k).increment_ai_state();
            }
            FADE_ROOM => {
                // Uncle_AwakenLink $05:DE72-DE76 LDA $1A : AND #$03 : BNE
                // (56; taken +6 into the $05:DE82 RTS, 42).
                if (self.game_state.frame.frame_counter & 3) != 0 {
                    return;
                }
                if self.game_state.display.palette_filter.fixed_color_red() != 32 {
                    self.subtract_fixed_color_red(1);
                    self.subtract_fixed_color_green(1);
                    return;
                }
                // BEQ taken (+6) into $05:DE83-DE99 (314, RTS included).

                self.follower_link_state_mut().increment_opening_pose();
                self.follower_link_state_mut()
                    .increment_sleep_in_bed_state();
                self.follower_link_state_mut().set_y(0x2157);
                self.follower_link_state_mut().immobilize();
                self.sprite_slot_view_mut(k).increment_ai_state();
            }
            FAREWELL => {
                // Uncle_DeclareCurfew $05:DE9A-DEAF (290).

                self.sprite_show_message_unconditional(0x0d);
                self.set_music_control(3);
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_graphics(1);
                sprite.increment_ai_state();
            }
            LEAVE_HOUSE => {
                let graphics = (self.game_state.frame.frame_counter >> 3) & 1;
                // Uncle_Embark $05:DEB4 LDA $DF0,x : BNE (48; taken +6 into
                self.sprite_slot_view_mut(k).set_graphics(graphics);
                if self.sprite_slot_view(k).delay_main() == 0 {
                    // ROM Uncle_AtHouse ($85dec7..$85deed, Snes9x trace-verified):
                    // every delay expiry runs the step-write block — including
                    // the FINAL one, which reads one entry past the two-entry
                    // tables (delay=0x02, dir=0xBD) and the corrupt direction
                    // then reads far past the velocity tables (0x90/0x0D). The
                    // AI state additionally advances on that final expiry, so
                    // the despawn handler runs on the NEXT frame — after one
                    // Sprite_MoveXY step with the corrupt velocities has moved
                    // the slot (x 0x78->0x71). Reproducing the whole sequence
                    // keeps the retired slot's WRAM residue byte-identical with
                    // the oracle; room 0x0104 re-reads it at ~frame 14661.
                    let j = usize::from(self.sprite_slot_view(k).a());

                    self.sprite_slot_view_mut(k).increment_a();
                    if j == 0 {
                        let y_low = self.sprite_slot_view(k).y_low().wrapping_sub(2);
                        self.sprite_slot_view_mut(k).set_y_low(y_low);
                    }
                    self.sprite_slot_view_mut(k)
                        .set_delay_main(UNCLE_LEAVE_HOUSE_DELAYS[j]);
                    let dir = usize::from(UNCLE_LEAVE_HOUSE_DIRECTIONS[j]);
                    self.sprite_slot_view_mut(k).set_direction(dir as u8);
                    let (x_vel, y_vel) = match (
                        UNCLE_LEAVE_HOUSE_X_VELOCITIES.get(dir),
                        UNCLE_LEAVE_HOUSE_Y_VELOCITIES.get(dir),
                    ) {
                        (Some(&x), Some(&y)) => (x, y),
                        _ => (
                            UNCLE_LEAVE_HOUSE_OOB_X_VELOCITY,
                            UNCLE_LEAVE_HOUSE_OOB_Y_VELOCITY,
                        ),
                    };
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_x_velocity(x_vel as u8);
                    sprite.set_y_velocity(y_vel as u8);
                    if j == 2 {
                        self.sprite_slot_view_mut(k).increment_ai_state();
                    }
                }

            }
            FINISH_SCENE => {
                // Uncle_ApplyTelepathyFollower $05:DEF8-DF18 (360).

                self.follower_state_mut().set_indicator(5);
                self.start_shared_message_timer(0x0df3);
                self.game_state.inventory.save_progress.or_progress_flags(0x10);
                self.sprite_slot_view_mut(k).set_state(0);
                self.follower_link_state_mut().clear_immobilized();
            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn uncle_in_passage(&mut self, k: usize) {
        const TALK: u8 = 0;
        const GIVE_EQUIPMENT: u8 = 1;

        match self.sprite_slot_view(k).ai_state() {
            TALK => {
                if self.sprite_check_damage_to_link_same_layer(k) {
                    self.link_cancel_dash();
                }

                if (self.sprite_show_message_on_contact(k, 0x0e) & 0x100) != 0 {
                    self.follower_state_mut().set_indicator(0);
                    self.sprite_slot_view_mut(k).increment_ai_state();
                }
            }
            GIVE_EQUIPMENT => {
                self.follower_link_state_mut().set_item_receipt_method(0);
                self.link_receive_item(0, 0);
                self.complete_uncle_passage_item_receipt(k);
            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn complete_uncle_passage_item_receipt(&mut self, k: usize) {
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.increment_ai_state();
        sprite.set_graphics(1);
        self.game_state.inventory.save_progress.set_which_starting_point(3);
        self.game_state.inventory.save_progress.or_progress_flags(1);
        self.game_state.inventory.save_progress.set_progress_indicator(1);
    }

    pub(in crate::zelda_rtl) fn uncle_draw(&mut self, k: usize) {
        self.oam_allocate_from_region_b(0x18);
        let direction = self.sprite_slot_view(k).direction();
        let graphics = self.sprite_slot_view(k).graphics();

        let Some(plan) = uncle_draw_plan(direction, graphics) else {
            return;
        };
        self.follower_link_state_mut()
            .set_sword_dma_graphics_index(plan.equipment.sword);
        self.follower_link_state_mut()
            .set_shield_dma_graphics_index(plan.equipment.shield);
        let mut info = match plan.source {
            UncleDrawSource::PortedTable { frame } => self.sprite_draw_multiple(k, UNCLE_DRAW_FRAMES[frame]),
            UncleDrawSource::WrappedWram { address } => {
                // The final departure step gives the ROM direction 0xbd. Its
                // 16-bit table calculation wraps from $0d:d203 to low WRAM at
                // $18e3, so the generic routine consumes six live WRAM records.
                self.sprite_draw_multiple_from_wram_records::<6>(
                    k,
                    address
                )
            }
        };
        if direction != 0 && direction != 3 {
            // ROM $0D:D3E5
            self.sprite_draw_shadow_custom(k, &mut info, 10);
        } else if direction == 0 {
        }
    }

    pub(in crate::zelda_rtl) fn sprite_sanctuary_mantle(&mut self, k: usize) {
            const CHECK_PUSH: u8 = 0;
            const START_MOVING: u8 = 1;
            const SLIDE: u8 = 2;

        self.sage_mantle_draw(k);

        if self.sprite_return_if_inactive(k) {
            return;
        }

        let mut collision = false;
        if self.sprite_slot_view(k).c() != 0 {
            self.sprite_slot_view_mut(k).set_a(0x40);
            collision = true;
        // ROM $05:DBA6
        } else if self.sprite_check_damage_same_layer_long_marked(k) {
            self.sprite_nullify_hookshot_drag();
            self.follower_link_state_mut().set_speed_setting(0);
            self.sprite_repel_dash();
            self.sprite_slot_view_mut(k).set_delay_aux1(7);
            collision = true;
        } else if self.sprite_slot_view(k).delay_aux1() != 0 {
            // BCC taken (+6) into SageMantle_NoPlayerCollision $05:DBD3 LDA
            // $E00,x : BNE (48, taken +6) back into the shared $05:DBBB
            // block (212) and JumpTableLocal (414).

            self.sprite_slot_view_mut(k).set_subtype2(0);
            self.follower_link_state_mut().set_defense_flags(0x81);
            self.follower_link_state_mut().set_speed_setting(8);
            collision = true;
        } else {
            // No collision and no delay: $05:DBD8 LDA $E80,x, JSL
            // JumpTableLocal (94 + 414) into the two-entry table at
            // $05:DBDF.

        }

        if collision {
            if self.sprite_slot_view(k).c() == 0 {
                self.sprite_slot_view_mut(k).set_subtype2(0);
                self.follower_link_state_mut().set_defense_flags(0x81);
                self.follower_link_state_mut().set_speed_setting(8);
            }
            match self.sprite_slot_view(k).ai_state() {
                CHECK_PUSH => {
                    // Sprite_SanctuaryMantle_AttemptCutscene $05:DC00-DC20
                    // (440, the JSR Sprite_DirectionToFacePlayer__ included;
                    // ends CPY #$03 : BEQ, taken +6 for direction 3, else

                    let x = self.sprite_get_x(k);
                    self.sprite_set_x(k, x.wrapping_add(19));
                    let dir = self.sprite_direction_to_face_link(k);
                    self.sprite_set_x(k, x);

                    if dir == 1 || dir == 3 {
                        self.sprite_slot_view_mut(k).increment_a();
                        if self.sprite_slot_view(k).a() >= 64 {
                            self.sprite_slot_view_mut(k).increment_ai_state();
                            self.follower_link_state_mut().immobilize();
                        }
                    }

                }
                START_MOVING => {
                    // Sprite_SanctuaryMantle_InitializeSlide $05:DC39-DC51
                    // (334).

                    self.sprite_sfx_queue_sfx3_with_pan(k, 24);
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.increment_ai_state();
                    sprite.set_delay_main(168);
                    sprite.set_x_velocity(3);
                    sprite.set_delay_aux1(2);
                }
                SLIDE => {
                    // Sprite_SanctuaryMantle_SlideToTheRight $05:DC52-DC58
                    // JSR Sprite_Move_, LDA $DF0,x, BNE (94); an expired
                    // delay runs $05:DC5A-DC63 (150), else the BNE is taken
                    // (+6) into $05:DC64-DC69 (96).

                    self.sprite_move_xy(k);
                    if self.sprite_slot_view(k).delay_main() == 0 {
                        self.follower_link_state_mut().clear_immobilized();
                        let mut sprite = self.sprite_slot_view_mut(k);
                        sprite.set_x_velocity(0);
                        sprite.set_c(0);
                    } else {
                        self.sprite_slot_view_mut(k).set_delay_aux1(2);
                    }
                }
                _ => {}
            }
        } else {
            match self.sprite_slot_view(k).subtype2() {
                0 => {
                    self.sprite_slot_view_mut(k).set_a(0);
                    self.follower_link_state_mut().clear_defense_flags();
                    self.follower_link_state_mut().set_speed_setting(0);
                    self.sprite_slot_view_mut(k).increment_subtype2();
                }
                1 => {
                }
                _ => {}
            }
        }
    }
}
