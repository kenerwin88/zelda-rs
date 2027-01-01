//! Live door interactions, switches, keys and destruction.
use super::*;

impl ZeldaState {
    pub(in crate::zelda_rtl::dungeon) fn operate_shutter_doors(&mut self) {
        let mut anim_dst = 0usize;
        let mut y = 2u8;

        let step = self
            .game_state
            .dungeon
            .doors
            .door_animation_step()
            .wrapping_add(1);
        self.game_state.dungeon.doors.set_door_animation_step(step);
        if step != 4 {
            y = if self.game_state.dungeon.environment.trapdoors_down_low() != 0 {
                0
            } else {
                4
            };
            if step != 8 {
                if self.game_state.dungeon.doors.door_animation_step_low() != 0x10 {
                    return;
                }
                self.frame_mut().set_submodule(0);
                self.clear_nmi_copy_packets_request();
                return;
            }
        }
        self.game_state
            .dungeon
            .doors
            .set_door_open_counter(y as u16);

        let mut cur = 0usize;
        while cur != 0x18 {
            self.game_state
                .dungeon
                .doors
                .set_current_door_pos(cur as u16);
            let j = cur >> 1;
            let door_type = self.game_state.dungeon.doors.door_type_and_slot(j) & 0xfe;
            if DoorKind::decode(door_type).is_shutter() {
                let mask = upper_bitmask(j);
                let mut should_draw = true;
                let mut opened = self
                    .game_state
                    .dungeon
                    .doors
                    .opened_doors_including_adjacent();
                if self.game_state.dungeon.environment.trapdoors_down_low() == 0 {
                    if opened & mask != 0 {
                        should_draw = false;
                    } else if step == 8 {
                        self.signals_mut().set_sound_effect_2(21);
                        opened ^= mask;
                        self.game_state
                            .dungeon
                            .doors
                            .set_opened_doors_including_adjacent(opened);
                    }
                } else if opened & mask == 0 {
                    should_draw = false;
                } else if step == 8 {
                    self.signals_mut().set_sound_effect_2(22);
                    opened ^= mask;
                    self.game_state
                        .dungeon
                        .doors
                        .set_opened_doors_including_adjacent(opened);
                }

                if should_draw {
                    self.draw_shutter_door_steps(j);
                    let addr = self.game_state.dungeon.doors.door_tilemap_address(j);
                    anim_dst = self.dungeon_prep_overlay_dma_next_prep(anim_dst, addr);
                    if step == 8 {
                        self.dungeon_load_toggle_door_attr_other_entry(j as i32);
                    }
                }
            }
            cur += 2;
        }
        self.game_state.dungeon.doors.set_current_door_pos(0x16);

        if anim_dst != 0 {
            self.set_core_update_disable_flag(1);
            self.request_nmi_copy_packets();
            if self.game_state.dungeon.doors.door_animation_step_low() != 0x10 {
                return;
            }
        }
        self.frame_mut().set_submodule(0);
        self.clear_nmi_copy_packets_request();
    }

    pub(in crate::zelda_rtl::dungeon) fn open_cracked_door(&mut self) {
        self.dungeon_opening_locked_door_combined(true);
    }

    /// ROM: `Dungeon_OpeningLockedDoor_Combined`
    pub(in crate::zelda_rtl::dungeon) fn dungeon_opening_locked_door_combined(
        &mut self,
        skip_anim: bool,
    ) {
        let mut ctr = 2u8;
        let step;
        if skip_anim {
            self.game_state.dungeon.doors.set_door_animation_step(16);
            step = 16;
        } else {
            step = self
                .game_state
                .dungeon
                .doors
                .door_animation_step()
                .wrapping_add(1);
            self.game_state.dungeon.doors.set_door_animation_step(step);
            if step != 4 && step != 12 {
                if step == 16 {
                    self.finish_locked_door_opening();
                }
                return;
            }
        }

        if step == 12 || skip_anim {
            let cur = self.game_state.dungeon.doors.current_door_pos() as usize;
            let mask = upper_bitmask(
                self.game_state
                    .dungeon
                    .bg2_attributes
                    .bg2_tile(cur)
                    .object_slot()
                    & 7,
            );
            let opened_adj = self
                .game_state
                .dungeon
                .doors
                .opened_doors_including_adjacent()
                | mask;
            self.game_state
                .dungeon
                .doors
                .set_opened_doors_including_adjacent(opened_adj);
            self.game_state.dungeon.doors.or_opened_doors(mask);
            ctr = 4;
        }

        self.game_state.dungeon.doors.set_door_open_counter_low(ctr);
        let cur = self.game_state.dungeon.doors.current_door_pos() as usize;
        let k = self
            .game_state
            .dungeon
            .bg2_attributes
            .bg2_tile(cur)
            .object_slot();
        let dma_ptr = self.draw_door_opening_step1(k, 0);
        let addr = self.game_state.dungeon.doors.door_tilemap_address(k);
        self.dungeon_prep_overlay_dma_next_prep(dma_ptr, addr);
        self.signals_mut().set_sound_effect_2(21);
        self.request_nmi_copy_packets();

        if step == 16 {
            self.finish_locked_door_opening();
        }
    }

    fn finish_locked_door_opening(&mut self) {
        let cur = self.game_state.dungeon.doors.current_door_pos() as usize;
        let door = self.game_state.dungeon.bg2_attributes.bg2_tile(cur);
        let k = door.object_slot();
        self.dungeon_load_toggle_door_attr_other_entry(k as i32);
        if matches!(door.dungeon_role(), DungeonRole::ClosedDoor { .. }) {
            let door_type = self.game_state.dungeon.doors.door_type_and_slot(k);
            if (DOOR_TYPE_STAIR_MASK_LOCKED0..=DOOR_TYPE_STAIR_MASK_LOCKED3).contains(&door_type) {
                self.dungeon_update().draw_completely_open_door();
            }
        }
        self.frame_mut().set_submodule(0);
    }

    /// `$01:CE70..CE98`: the timer scan is conditional CPU work, before the
    /// door checks. Its frame gate, each timer branch, and the expiry call
    /// belong to the native statements that execute them.
    pub(in crate::zelda_rtl::dungeon) fn dungeon_process_torch_timers(&mut self) {
        // LDA $1A : AND #3 : BNE.

        if self.game_state.frame.frame_counter & 3 != 0 {
            return;
        }
        // LDA $0112 : BNE.

        if self
            .game_state
            .world
            .transient
            .flag_custom_spell_anim_active()
            != 0
        {
            return;
        }
        // LDX #0.
        self.dungeon_process_torch_timers_from(0);
    }

    fn dungeon_process_torch_timers_from(&mut self, start: usize) {
        for i in start..16 {
            let timer = self.game_state.dungeon.torch.timer(i);
            // LDA $04F0,X : BEQ.
            if timer == 0 {
            } else {
                let next = timer.wrapping_sub(1);
                // DEC $04F0,X : BNE.
                self.dungeon_torch_mut().set_timer(i, next);
                if next != 0 {
                } else {
                    // PHX : TXA : ORA #$C0 : STA $0333 : JSL.

                    self.dungeon_torch_mut().set_target(NativeTile::torch(i));
                    self.dungeon_extinguish_torch();
                    // PLX after the callee returns.
                }
            }
            // INX : CPX #$10 : BNE (the table never crosses a page).
        }
    }

    pub(in crate::zelda_rtl::dungeon) fn dungeon_process_torches_and_doors(&mut self) {
        self.dungeon_process_torch_timers();
        self.dungeon_process_doors_after_timers();
    }

    fn dungeon_process_doors_after_timers(&mut self) {
        if !self.game_state.player.follower_link.is_immobilized() {
            let dir = self.game_state.player.follower_link.facing_index();
            let link_y = self.game_state.player.follower_link.y() as i32;
            let link_x = self.game_state.player.follower_link.x() as i32;
            let mut pos = (((link_y + DUNGEON_PROCESS_TORCHES_AND_DOORS_LINK_Y_OFFSETS[dir])
                & 0x01f8)
                << 3) as usize
                | (((link_x + DUNGEON_PROCESS_TORCHES_AND_DOORS_LINK_X_OFFSETS[dir]) & 0x01f8) >> 3)
                    as usize
                | usize::from(
                    self.game_state
                        .player
                        .follower_link
                        .lower_level_tilemap_offset(),
                );

            let closed_door = |state: &Self, pos: usize| match state
                .game_state
                .dungeon
                .bg2_attributes
                .bg2_tile(pos)
                .dungeon_role()
            {
                DungeonRole::ClosedDoor { slot } => Some(slot),
                _ => None,
            };
            let mut openable = closed_door(self, pos);
            if openable.is_none() {
                pos += DUNGEON_PROCESS_TORCHES_AND_DOORS_LINK_POSITION_OFFSETS[dir];
                openable = closed_door(self, pos);
            }

            if let Some(k) = openable {
                if self.dungeon_process_key_door_at_position(k, pos) {
                    return;
                }
            } else {
                self.set_big_key_door_message_triggered(0);
            }
        }

        self.dungeon_process_eye_and_slash_doors();
    }

    fn dungeon_process_key_door_at_position(&mut self, k: usize, pos: usize) -> bool {
        let dir = self.game_state.player.follower_link.facing_index();

        self.game_state.dungeon.room_load.set_selected_key_door(k);

        let doors = &self.game_state.dungeon.doors;
        if doors.door_direction(k) & 3 != dir as u8 {
            self.set_big_key_door_message_triggered(0);
            return false;
        }
        match DoorKind::decode(doors.door_type_and_slot(k) & 0xfe) {
            DoorKind::BreakableWall => self.try_dash_through_wall(k, pos),
            DoorKind::BigKey => self.try_big_key(k, pos),
            DoorKind::SmallKey
            | DoorKind::StairMask0
            | DoorKind::StairMask1
            | DoorKind::StairMask2
            | DoorKind::StairMask3 => self.dungeon_try_small_key_door(k, pos),
            _ => false,
        }
    }

    fn try_dash_through_wall(&mut self, k: usize, pos: usize) -> bool {
        let running = self.game_state.player.follower_link.is_running();

        // The source compares the full word at $02F1: its high
        // byte is owned by the follower event flags at $02F2.
        let dash_word = u16::from(self.game_state.player.follower_link.dash_counter())
            | (u16::from(self.game_state.sprites.follower_runtime.event_flags()) << 8);
        if running && dash_word < 63 {
            self.game_state
                .dungeon
                .doors
                .set_current_door_pos(pos as u16);

            let db = self.ancilla_add_door_debris();

            if db >= 0 {
                let db = db as usize;
                let direction = self.game_state.dungeon.doors.door_direction(k) & 3;
                self.door_debris_mut().set_direction(db, direction);
                let addr = self.game_state.dungeon.doors.door_tilemap_address(k);
                let door_x = self
                    .game_state
                    .dungeon
                    .room_load
                    .loading_bg_offset_h()
                    .wrapping_add((addr & 0x007e) << 2);
                let door_y = self
                    .game_state
                    .dungeon
                    .room_load
                    .loading_bg_offset_v()
                    .wrapping_add((addr & 0x1f80) >> 4);
                self.door_debris_mut().set_x_word(db, door_x);
                self.door_debris_mut().set_y_word(db, door_y);
            }

            self.signals_mut().set_sound_effect_2(27);
            self.frame_mut().set_submodule(9);
            self.sprite_repel_dash();

            return true;
        }

        false
    }

    fn try_big_key(&mut self, k: usize, pos: usize) -> bool {
        self.game_state.dungeon.doors.clear_door_animation_step();
        self.game_state
            .dungeon
            .doors
            .set_current_door_pos(pos as u16);
        let palace = (self
            .game_state
            .inventory
            .save_progress
            .palace_index_x2_word()
            >> 1) as usize;
        if self
            .game_state
            .inventory
            .player_resources
            .has_big_key_mask(upper_bitmask(palace))
        {
            self.dungeon_publish_key_door_open(k, pos);
            return true;
        }

        if self
            .game_state
            .world
            .transient
            .big_key_door_message_triggered()
            == 0
        {
            self.set_big_key_door_message_triggered(1);
            self.game_state
                .messaging
                .dialogue_message_index
                .set_value(0x007a);
            self.main_show_text_message();
        }

        false
    }

    fn dungeon_process_eye_and_slash_doors(&mut self) {
        let invisible = self.game_state.dungeon.door_setup.invisible_door_marker();
        if invisible & 0x80 != 0 {
            self.dungeon_process_slash_doors();
        } else {
            self.dungeon_process_eye_door_after_marker(invisible);
        }
    }

    fn dungeon_process_eye_door_after_marker(&mut self, invisible: u16) {
        let eye_door = {
            if self.game_state.player.follower_link.doorway_state() != 0 {
                false
            } else {
                self.game_state.player.follower_link.x() >> 8 == 0x000c
            }
        };
        if eye_door {
            let dir = invisible as u8;
            let j = ((invisible >> 8) >> 1) as usize;
            let mut opened = self
                .game_state
                .dungeon
                .doors
                .opened_doors_including_adjacent();
            if dir == self.game_state.player.follower_link.facing() {
                opened &= !upper_bitmask(j);
            } else {
                if (dir ^ 2) == self.game_state.player.follower_link.facing() {
                    opened |= upper_bitmask(j);
                } else {
                    opened &= !upper_bitmask(j);
                }
            }

            if opened
                != self
                    .game_state
                    .dungeon
                    .doors
                    .opened_doors_including_adjacent()
            {
                self.game_state
                    .dungeon
                    .doors
                    .set_opened_doors_including_adjacent(opened);
                {
                    self.draw_eye_watch_door(j);
                }
                let addr = self.game_state.dungeon.doors.door_tilemap_address(j);

                {
                    self.dungeon_prep_overlay_dma_next_prep(0, addr);
                }

                {
                    self.dungeon_load_toggle_door_attr_other_entry(j as i32);
                }

                self.request_nmi_copy_packets();
                self.signals_mut().set_sound_effect_2(21);
                return;
            }
        }

        self.dungeon_process_slash_doors();
    }

    fn dungeon_process_slash_doors(&mut self) {
        if self.game_state.player.follower_link.button_mask_b_y() & 0x80 == 0 {
            return;
        }
        if self.game_state.player.follower_link.button_b_frames() != 4 {
            return;
        }

        let link_y =
            self.game_state.player.follower_link.y().wrapping_add(
                self.game_state.player.follower_link.oam_y_offset_signed() as i16 as u16,
            );
        let link_x =
            self.game_state.player.follower_link.x().wrapping_add(
                self.game_state.player.follower_link.oam_x_offset_signed() as i16 as u16,
            );
        let origin = (((link_y & 0x01f8) << 3) | ((link_x & 0x01f8) >> 3)) as usize;
        // The first curtain or door in row order wins, even for a non-slashable door.
        let role = |pos| {
            self.game_state
                .dungeon
                .bg2_attributes
                .bg2_tile(pos)
                .dungeon_role()
        };
        let Some(offset) = [0, 1, 64, 65].into_iter().find(|&offset| {
            matches!(
                role(origin + offset),
                DungeonRole::Curtain { .. } | DungeonRole::ClosedDoor { .. }
            )
        }) else {
            return;
        };
        let mut pos = origin + offset;
        let addr;
        match role(pos) {
            DungeonRole::Curtain { mut panel } => {
                // Recover the top left panel by checking above, then left.
                for stride in [64, 1] {
                    if offset & stride == 0 {
                        if let DungeonRole::Curtain { panel: adjacent } = role(pos - stride) {
                            pos -= stride;
                            panel = adjacent;
                        }
                    }
                }
                self.dungeon_update()
                    .write_attr2(pos + xy(0, 0), TilePair::repeated(NativeTile::SOLID_WALL));
                self.dungeon_update()
                    .write_attr2(pos + xy(0, 1), TilePair::repeated(NativeTile::SOLID_WALL));
                addr = ((pos - xy(1, 1)) * 2) as u16;
                self.room_draw_object_nx4_bg2(
                    4,
                    DUNGEON_PROCESS_TORCHES_AND_DOORS_SOURCE_TILES1[panel] as usize,
                    addr >> 1,
                );
            }
            DungeonRole::ClosedDoor { slot: k } => {
                self.game_state
                    .dungeon
                    .doors
                    .set_current_door_pos(pos as u16);

                if self.game_state.dungeon.doors.door_type_and_slot(k) & 0xfe != DOOR_TYPE_SLASHABLE
                {
                    return;
                }

                self.signals_mut().set_sound_effect_2(27);
                addr = self.game_state.dungeon.doors.door_tilemap_address(k);
                let opened_adj = self
                    .game_state
                    .dungeon
                    .doors
                    .opened_doors_including_adjacent()
                    | upper_bitmask(k);
                self.game_state
                    .dungeon
                    .doors
                    .set_opened_doors_including_adjacent(opened_adj);
                self.game_state.dungeon.doors.mark_door_opened(k);
                self.game_state.dungeon.doors.set_door_open_counter(0);
                self.game_state
                    .dungeon
                    .doors
                    .set_current_door_index_for_slot(k);
                self.game_state.dungeon.room_load.set_selected_key_door(k);
                self.room_draw_object_nx4_bg2(4, DOOR_TYPE_SRC_UP[0x56 / 2] as usize, addr >> 1);

                self.dungeon_load_toggle_door_attr_other_entry(k as i32);
            }
            _ => unreachable!("filtered by the slash probe"),
        }
        self.dungeon_prep_overlay_dma_next_prep(0, addr);

        let sound_effect_1 = 30 | {
            self.game_state
                .display
                .calculate_sfx_pan_arbitrary(((addr & 0x007f) * 2) as u8)
        };

        self.signals_mut().set_sound_effect_1(sound_effect_1);
        self.request_nmi_copy_packets();
    }

    fn dungeon_try_small_key_door(&mut self, door: usize, pos: usize) -> bool {
        if self.game_state.inventory.player_resources.keys() == 0 {
            return false;
        }

        self.game_state.inventory.player_resources.decrement_keys();
        self.dungeon_publish_key_door_open(door, pos);
        true
    }

    fn dungeon_publish_key_door_open(&mut self, door: usize, pos: usize) {
        // Shared $01:CF6B..CF8D publication and RTL.
        self.game_state.dungeon.doors.clear_door_animation_step();
        self.game_state
            .dungeon
            .doors
            .set_current_door_pos(pos as u16);
        self.frame_mut().set_submodule(4);
        let pan = DUNGEON_PROCESS_TORCHES_AND_DOORS_OPEN_DOOR_PANNING
            [(self.game_state.dungeon.doors.door_direction(door) & 3) as usize];
        self.signals_mut().set_sound_effect_2(20 | pan);
    }

    pub(in crate::zelda_rtl::dungeon) fn dungeon_clear_away_exploding_wall(&mut self) {
        self.follower_link_state_mut().set_immobilized_flag(6);
        self.frame_mut().set_modal_pause_flag(6);
        if self
            .game_state
            .effects
            .entrance_effects
            .blast_wall_explosion_slot(0)
            .phase()
            != 6
        {
            return;
        }

        self.game_state
            .dungeon
            .doors
            .clear_door_barrier_or_switch_flag();
        self.tile_detect_position_mut().clear_slope_collision_bits();
        self.game_state.dungeon.doors.clear_door_animation_step();
        let blast_door_x2 = self
            .game_state
            .dungeon
            .room_effects
            .blast_wall_door_index_x2();
        self.game_state
            .dungeon
            .doors
            .set_current_door_index(blast_door_x2);

        let door = usize::from(blast_door_x2 >> 1);
        let addr = self
            .game_state
            .dungeon
            .doors
            .door_tilemap_address(door)
            .wrapping_sub(2);
        self.game_state
            .dungeon
            .doors
            .set_door_tilemap_address(door, addr);
        let dsto = usize::from(addr >> 1);

        self.door_blast_wall_exploding_draw(dsto);
        self.clear_and_stripe_exploding_wall(dsto as u16);

        self.set_core_update_disable_flag_word(0xffff);
        let walls2 = self
            .game_state
            .dungeon
            .room_effects
            .crush_wall_progress()
            .wrapping_add(2);
        self.dungeon_room_effects_mut()
            .set_crush_wall_progress(walls2);

        if walls2 == 21 {
            let mask = upper_bitmask(door);
            let opened_adj = self
                .game_state
                .dungeon
                .doors
                .opened_doors_including_adjacent()
                | mask;
            self.game_state
                .dungeon
                .doors
                .set_opened_doors_including_adjacent(opened_adj);
            self.game_state.dungeon.doors.or_opened_doors(mask);

            if self.game_state.dungeon.doors.door_direction(door) & 2 != 0 {
                self.dungeon_room_effects_mut().mark_blast_wall_x_open();
                self.force_horizontal_fullsize_for_blast_wall();
            } else {
                self.dungeon_room_effects_mut().mark_blast_wall_y_open();
                self.force_vertical_fullsize_for_blast_wall();
            }
            self.cache_quadrant_fullsize_state();
            self.dungeon_update().door_load_blast_wall_attr(door);
            self.dungeon_room_effects_mut().set_crush_wall_progress(0);
            self.dungeon_room_effects_mut()
                .clear_blast_wall_door_index();
            self.dungeon_flag_room_data_quadrants();
            self.follower_link_state_mut().clear_immobilized();
            self.frame_mut().clear_modal_pause_flag();
        }
        self.set_nmi_copy_packets_request(3);
    }
}
