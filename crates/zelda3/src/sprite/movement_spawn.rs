//! Sprite properties, movement, dynamic spawning, terrain, messages, and room-clear helpers.

use super::*;

impl ZeldaState {
    pub(in crate::zelda_rtl) fn sprite_project_speed_towards_location_long_marked(
        &self, k: usize, x: u16, y: u16, vel: u8,
    ) -> ProjectSpeedRet {
        let result = self.sprite_project_speed_towards_location_marked(k, x, y, vel);

        result
    }

    pub(in crate::zelda_rtl) fn sprite_project_speed_towards_location_marked(
        &self, k: usize, x: u16, y: u16, vel: u8,
    ) -> ProjectSpeedRet {
        // $06:EA2D..EA9F; EA2A is its zero-speed return. Location predicates
        // own their called bodies; these markers own only this routine.

        if vel == 0 {
            ProjectSpeedRet::ZERO
        } else {
            let below = self.sprite_is_below_location(k, y);
            let right = self.sprite_is_right_of_location(k, x);

            let ym = (below.b as i8).unsigned_abs();
            let xm = (right.b as i8).unsigned_abs();
            let swapped = xm < ym;

            let (minor, major) = if swapped { (xm, ym) } else { (ym, xm) };
            let mut remainder = 0u8;
            for _i in 0..vel {
                remainder = remainder.wrapping_add(minor);
                if remainder < major {  }
                else {  remainder = remainder.wrapping_sub(major); }

            }

            project_speed_from_differences(vel, below, right)
        }
    }

    pub(in crate::zelda_rtl) fn sprite_move_z(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).move_z();
    }

    pub(in crate::zelda_rtl) fn sprite_where_in_room_mask(&self, room: u16) -> u16 {
        self.game_state
            .sprites
            .workspace
            .where_in_room(usize::from(room))
    }

    pub(in crate::zelda_rtl) fn set_sprite_where_in_room_mask(&mut self, room: u16, mask: u16) {
        self.sprite_workspace_mut()
            .set_where_in_room(usize::from(room), mask);
    }

    pub(in crate::zelda_rtl) fn prepare_apply_rumble_to_sprites(&mut self) {
        let j = self.game_state.player.follower_link.facing_index();
        let x = self
            .game_state
            .player
            .follower_link
            .x()
            .wrapping_add(PREPARE_APPLY_RUMBLE_TO_SPRITES_APPLY_RUMBLE_X[j] as i16 as u16);
        let y = self
            .game_state
            .player
            .follower_link
            .y()
            .wrapping_add(PREPARE_APPLY_RUMBLE_TO_SPRITES_APPLY_RUMBLE_Y[j] as i16 as u16);
        let mut hb = SpriteHitBox {
            r0_xlo: x as u8,
            r1_ylo: y as u8,
            r2: PREPARE_APPLY_RUMBLE_TO_SPRITES_APPLY_RUMBLE_WH[j],
            r3: PREPARE_APPLY_RUMBLE_TO_SPRITES_APPLY_RUMBLE_WH[j + 2],
            r4_spr_xlo: 0,
            r10_spr_xhi: 0,
            r5_spr_ylo: 0,
            r11_spr_yhi: 0,
            r6_spr_xsize: 0,
            r7_spr_ysize: 0,
            r8_xhi: (x >> 8) as u8,
            r9_yhi: (y >> 8) as u8,
        };
        self.entity_apply_rumble_to_sprites(&mut hb);
    }

    pub(in crate::zelda_rtl) fn sprite_spawn_immediately_smashed_terrain(&mut self, what: u8, x: u16, y: u16) {
        let bak1 = self.game_state.player.follower_link.sprite_pickup_flag();
        let bak2 = self.game_state.sprites.workspace.pickup_slot_cache();
        let k = self.sprite_spawn_throwable_terrain_silently(what, x, y);
        if k >= 0 {
            self.throwable_scenery_transmute_to_debris(k as usize);
        }
        self.sprite_workspace_mut().set_pickup_slot_cache(bak2);
        self.follower_link_state_mut().set_sprite_pickup_flag(bak1);
    }

    pub(in crate::zelda_rtl) fn sprite_spawn_throwable_terrain(&mut self, what: u8, x: u16, y: u16) {
        self.set_sound_effect_1_with_link_pan(29);
        self.sprite_spawn_throwable_terrain_silently(what, x, y);
    }

    pub(in crate::zelda_rtl) fn sprite_spawn_throwable_terrain_silently(
        &mut self,
        what: u8,
        x: u16,
        y: u16,
    ) -> i32 {
        let Some(k) = (0..16)
            .rev()
            .find(|&k| self.sprite_slot_view(k).state() == 0)
        else {
            return -1;
        };

        let value = 10;
        self.sprite_slot_view_mut(k).set_state(value);
        let value = 0xec;
        self.sprite_slot_view_mut(k).set_sprite_type(value);
        self.sprite_set_x(k, x);
        self.sprite_set_y(k, y);
        self.sprite_prep_load_properties(k);
        let value = self.game_state.player.follower_link.lower_level_state();
        self.sprite_slot_view_mut(k).set_floor(value);
        let value = what;
        self.sprite_slot_view_mut(k).set_c(value);
        if what >= 6 {
            let value = 0xa6;
            self.sprite_slot_view_mut(k).set_flags2(value);
        }

        let mut flags =
            SPRITE_SPAWN_THROWABLE_TERRAIN_SILENTLY_THROWABLE_SCENERY_OAM_FLAGS[what as usize];
        if what == 2 && self.game_state.world.location.is_indoors() {
            let value = 0x80;
            self.sprite_slot_view_mut(k).set_oam_flags(value);
            flags = 0x50;
        }
        let value = flags;
        self.sprite_slot_view_mut(k).set_oam_flags(value);
        let value = 9;
        self.sprite_slot_view_mut(k).set_draw_work_byte_4(value);
        self.follower_link_state_mut().set_sprite_pickup_flag(2);
        self.sprite_workspace_mut().set_pickup_slot_cache(2);
        let value = 16;
        self.sprite_slot_view_mut(k).set_delay_main(value);
        let value = self.game_state.player.follower_link.lower_level_state();
        self.sprite_slot_view_mut(k).set_floor(value);
        let value = 0;
        self.sprite_slot_view_mut(k).set_graphics(value);

        if self.game_state.dungeon_secret.is_available() {
            if (self.game_state.dungeon_secret.pending_kind()
                | self.game_state.world.location.indoor_flag())
                == 0
                && self.sprite_slot_view(k).c().wrapping_sub(2) < 2
            {
                self.overworld_substitute_alternate_secret();
            }
            if let Some(value) = self.game_state.dungeon_secret.graphics_kind() {
                self.sprite_slot_view_mut(k).set_graphics(value);
                self.game_state.dungeon_secret.clear_pending_kind();
            }
            self.sprite_spawn_secret(k);
        }

        k as i32
    }

    pub(in crate::zelda_rtl) fn overworld_substitute_alternate_secret(&mut self) {
        if self.get_random_number() & 1 != 0 {
            return;
        }

        let mut n = 0;
        for j in (0..16).rev() {
            if self.sprite_slot_view(j).state() != 0
                && self.sprite_slot_view(j).sprite_type() != 0x6c
            {
                n += 1;
            }
        }
        if n >= 4 || self.game_state.inventory.save_progress.progress_indicator() < 2 {
            return;
        }

        let j = ((self.game_state.dungeon_secret.overworld_subst_counter() & 7)
            + if self.game_state.world.region.is_in_dark_world() {
                8
            } else {
                0
            }) as usize;
        self.game_state.dungeon_secret
            .increment_overworld_subst_counter();
        let area = (self.game_state.world.region.overworld_area_low() & 0x3f) as usize;
        if OVERWORLD_SUBSTITUTE_ALTERNATE_SECRET_SECRET_SUBSTITUTION_ITEMS[area]
            & OVERWORLD_SUBSTITUTE_ALTERNATE_SECRET_SECRET_SUBSTITUTION_VERTICAL_OFFSETS[j]
            == 0
        {
            self.game_state.dungeon_secret.set_pending_kind(
                OVERWORLD_SUBSTITUTE_ALTERNATE_SECRET_SECRET_SUBSTITUTION_HORIZONTAL_OFFSETS[j],
            );
        }
    }

    pub(in crate::zelda_rtl) fn sprite_nullify_hookshot_drag(&mut self) {
        for i in (0..5).rev() {
            if self.ancilla_slot_view(i).ancilla_type() & 0x1f == 0
                && self
                    .game_state
                    .player
                    .follower_link
                    .has_hookshot_interlock()
            {
                self.follower_link_state_mut().clear_hookshot_interlock();
                break;
            }
        }
        self.follower_link_state_mut()
            .cache_safe_return_high_from_current();
        self.follower_link_state_mut()
            .restore_position_from_previous();
        self.handle_indoor_camera_and_doors();
    }

    pub(in crate::zelda_rtl) fn sprite_prep_reset_properties(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).clear_prep_runtime_state();
    }

    pub(in crate::zelda_rtl) fn sprite_prep_reset_properties_prefix(&mut self, k: usize, completed_stores: u8) {
        self.sprite_slot_view_mut(k)
            .clear_prep_runtime_state_prefix(completed_stores);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_reset_properties_from(&mut self, k: usize, completed_stores: u8) {
        self.sprite_slot_view_mut(k)
            .clear_prep_runtime_state_from(completed_stores);
    }

    /// ROM: `SpritePrep_LoadProperties`
    pub(in crate::zelda_rtl) fn sprite_prep_load_properties(&mut self, k: usize) {
        // $0D:B818..B870, M8/X8. ResetProperties retains its own body.

        self.sprite_prep_reset_properties(k);

        let _ty = u16::from(self.sprite_slot_view(k).sprite_type());
        for (_pc, _base) in [(0x0db823, 0xb080u16), (0x0db829, 0xb173),
            (0x0db82f, 0xb44c), (0x0db835, 0xb632), (0x0db83b, 0xb725),
            (0x0db841, 0xb266), (0x0db847, 0xb53f), (0x0db863, 0xb359)] {
        }
        if self.game_state.world.location.is_outdoors() {  }

        self.sprite_prep_load_properties_after_reset(k);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_load_properties_after_reset(&mut self, k: usize) {
        self.sprite_prep_load_properties_after_reset_prefix(k, 10);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_load_properties_after_reset_prefix(
        &mut self,
        k: usize,
        completed_stores: u8,
    ) {
        assert!(completed_stores <= 10);
        for store in 0..completed_stores {
            self.sprite_prep_load_property_store(k, store);
        }
    }

    fn sprite_prep_load_property_store(&mut self, k: usize, store: u8) {
        let ty = self.sprite_slot_view(k).sprite_type();
        match store {
            0 => {
                let value = sprite_init_value(SPRITE_INIT_FLAGS2_TABLE, ty);
                self.sprite_slot_view_mut(k).set_flags2(value);
            }
            1 => {
                let value = sprite_init_value(SPRITE_INIT_HEALTH_TABLE, ty);
                self.sprite_slot_view_mut(k).set_health(value);
            }
            2 => {
                let value = sprite_init_value(SPRITE_INIT_FLAGS4_TABLE, ty);
                self.sprite_slot_view_mut(k).set_flags4(value);
            }
            3 => {
                let value = sprite_init_value(SPRITE_INIT_FLAGS5_TABLE, ty);
                self.sprite_slot_view_mut(k).set_flags5(value);
            }
            4 => {
                let value = sprite_init_value(SPRITE_INIT_DEFL_BITS_TABLE, ty);
                self.sprite_slot_view_mut(k).set_deflection_bits(value);
            }
            5 => {
                let value = sprite_init_value(SPRITE_INIT_BUMP_DAMAGE_TABLE, ty);
                self.sprite_slot_view_mut(k).set_bump_damage(value);
            }
            6 => {
                let value = sprite_init_value(SPRITE_INIT_FLAGS_TABLE, ty);
                self.sprite_slot_view_mut(k).set_flags(value);
            }
            7 => {
                let value = if self.game_state.world.location.is_indoors() {
                    self.game_state.dungeon.room_tracking.room_index2_word() as u8
                } else {
                    self.game_state.world.region.overworld_area() as u8
                };
                self.sprite_slot_view_mut(k).set_room(value);
            }
            8 => {
                let value = sprite_init_value(SPRITE_INIT_FLAGS3_TABLE, ty);
                self.sprite_slot_view_mut(k).set_flags3(value);
            }
            9 => {
                let value = sprite_init_value(SPRITE_INIT_FLAGS3_TABLE, ty) & 0x0f;
                self.sprite_slot_view_mut(k).set_oam_flags(value);
            }
            _ => unreachable!("property-store cursor was validated above"),
        }
    }

    pub(in crate::zelda_rtl) fn sprite_prep_load_palette(&mut self, k: usize) {
        let flags3 = sprite_init_value(
            SPRITE_INIT_FLAGS3_TABLE,
            self.sprite_slot_view(k).sprite_type(),
        );
        let value = flags3;
        self.sprite_slot_view_mut(k).set_flags3(value);
        let value = flags3 & 0x0f;
        self.sprite_slot_view_mut(k).set_oam_flags(value);
    }

    pub(in crate::zelda_rtl) fn ancilla_spawn_falling_prize(&mut self, item: u8) -> i32 {
        self.ancilla_add_falling_prize(0x29, item, 4)
    }

    /// ROM: `Sprite_SetX`
    pub(in crate::zelda_rtl) fn sprite_set_x(&mut self, k: usize, x: u16) {
        self.sprite_slot_view_mut(k).set_x(x);
    }

    /// ROM: `Sprite_SetY`
    pub(in crate::zelda_rtl) fn sprite_set_y(&mut self, k: usize, y: u16) {
        self.sprite_slot_view_mut(k).set_y(y);
    }

    pub(in crate::zelda_rtl) fn sprite_add_xy(&mut self, k: usize, xv: i32, yv: i32) {
        self.sprite_set_x(k, self.sprite_get_x(k).wrapping_add(xv as i16 as u16));
        self.sprite_set_y(k, self.sprite_get_y(k).wrapping_add(yv as i16 as u16));
    }

    pub(in crate::zelda_rtl) fn sprite_fall_adjust_position(&mut self, k: usize) {
        self.sprite_add_xy(
            k,
            self.game_state.dungeon.moving_floor.floor_x_velocity() as i16 as i32,
            self.game_state.dungeon.moving_floor.floor_y_velocity() as i16 as i32,
        );
    }

    pub(in crate::zelda_rtl) fn sprite_get_x(&self, k: usize) -> u16 {
        self.sprite_slot_view(k).x()
    }

    pub(in crate::zelda_rtl) fn sprite_get_y(&self, k: usize) -> u16 {
        self.sprite_slot_view(k).y()
    }

    pub(in crate::zelda_rtl) fn sprite_is_right_of_location(&self, k: usize, x: u16) -> PairU8 {
        let xv = x.wrapping_sub(self.sprite_get_x(k));
        if sign16(xv) {  }

        PairU8 {
            a: u8::from((xv as i16).is_negative()),
            b: xv as u8,
        }
    }

    pub(in crate::zelda_rtl) fn sprite_is_below_location(&self, k: usize, y: u16) -> PairU8 {
        let yv = y.wrapping_sub(self.sprite_get_y(k));
        if sign16(yv) {  }

        PairU8 {
            a: u8::from((yv as i16).is_negative()),
            b: yv as u8,
        }
    }

    pub(in crate::zelda_rtl) fn sprite_direction_to_face_location(&mut self, k: usize, x: u16, y: u16) -> u8 {
        let below = self.sprite_is_below_location(k, y);
        let right = self.sprite_is_right_of_location(k, x);
        let ym = if sign8(below.b) {
            below.b.wrapping_neg()
        } else {
            below.b
        };
        self.game_state.scratch_counter.set(ym);
        let xm = if sign8(right.b) {
            right.b.wrapping_neg()
        } else {
            right.b
        };
        if xm >= ym {
            right.a
        } else {
            below.a + 2
        }
    }

    pub(in crate::zelda_rtl) fn sprite_is_right_of_link(&self, k: usize) -> PairU8 {
        // $06:EAD1..EAE3, M8/X8: complete signed X-difference predicate.

        let x = self
            .game_state
            .player
            .follower_link
            .x()
            .wrapping_sub(self.sprite_get_x(k));
        if sign16(x) {  }

        PairU8 {
            a: u8::from(sign16(x)),
            b: x as u8,
        }
    }

    pub(in crate::zelda_rtl) fn sprite_is_right_of_link_bank1d(&self, k: usize) -> PairU8 {
        self.sprite_is_right_of_link(k)
    }

    pub(in crate::zelda_rtl) fn sprite_is_below_link(&self, k: usize) -> PairU8 {
        // $06:EAE8..EB09, M8/X8: complete Y/Z predicate and PHP/PLP carries.

        let link_y = self.game_state.player.follower_link.y();
        let t = (link_y as u8) as i32 + 8;
        let u = (t & 0xff) + self.sprite_slot_view(k).z() as i32;
        let v = (u & 0xff) - self.sprite_slot_view(k).y_low() as i32;
        let w = (link_y >> 8) as i32 - self.sprite_slot_view(k).y_high() as i32 - i32::from(v < 0);
        let y = ((w & 0xff) + (t >> 8) + (u >> 8)) as u8;
        if (y as i8).is_negative() {  }

        PairU8 {
            a: u8::from((y as i8).is_negative()),
            b: v as u8,
        }
    }

    pub(in crate::zelda_rtl) fn sprite_project_speed_towards_link(&self, k: usize, vel: u8) -> ProjectSpeedRet {
        if vel == 0 {
            return ProjectSpeedRet::ZERO;
        }
        let below = self.sprite_is_below_link(k);
        let right = self.sprite_is_right_of_link(k);
        project_speed_from_differences(vel, below, right)
    }

    pub(in crate::zelda_rtl) fn sprite_project_speed_towards_location(
        &self,
        k: usize,
        x: u16,
        y: u16,
        vel: u8,
    ) -> ProjectSpeedRet {
        if vel == 0 {
            return ProjectSpeedRet::ZERO;
        }
        let below = self.sprite_is_below_location(k, y);
        let right = self.sprite_is_right_of_location(k, x);
        project_speed_from_differences(vel, below, right)
    }

    pub(in crate::zelda_rtl) fn sprite_approach_target_speed(&mut self, k: usize, x: u8, y: u8) {
        let mut sprite = self.sprite_slot_view_mut(k);
        let x_diff = sprite.x_velocity().wrapping_sub(x);
        if x_diff != 0 {
            sprite.add_x_velocity(if sign8(x_diff) { 1 } else { 0xff });
        }
        let y_diff = sprite.y_velocity().wrapping_sub(y);
        if y_diff != 0 {
            sprite.add_y_velocity(if sign8(y_diff) { 1 } else { 0xff });
        }
    }

    pub(in crate::zelda_rtl) fn sprite_move_xy(&mut self, k: usize) {
        self.sprite_move_x(k);
        self.sprite_move_y(k);
    }

    pub(in crate::zelda_rtl) fn sprite_move_xyz(&mut self, k: usize) {
        self.sprite_move_z(k);
        self.sprite_move_x(k);
        self.sprite_move_y(k);
    }

    pub(in crate::zelda_rtl) fn sprite_move_x(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).move_x();
    }

    pub(in crate::zelda_rtl) fn sprite_move_y(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).move_y();
    }

    pub(in crate::zelda_rtl) fn sprite_move_axis(&mut self, k: usize, horizontal: bool) {
        if horizontal {
            self.sprite_slot_view_mut(k).move_x();
        } else {
            self.sprite_slot_view_mut(k).move_y();
        }
    }

    // ----- Common sprite-AI helpers (round-3 agent) -----
    // Direct 1:1 ports of the small Sprite_* helpers that are widely shared by
    // sprite-AI handlers. Bodies preserved verbatim modulo Rust-isms.

    pub(in crate::zelda_rtl) fn alloc_overlord(&self) -> i32 {
        let mut i = 7i32;
        while i >= 0 && self.overlord_slot_view(i as usize).overlord_type() != 0 {
            i -= 1;
        }
        i
    }

    pub(in crate::zelda_rtl) fn overworld_alloc_sprite(&self, type_: u8) -> i32 {
        let mut i = if type_ == 0x58 {
            4
        } else if type_ == 0xd0 {
            5
        } else if type_ == 0xeb || type_ == 0x53 || type_ == 0xf3 {
            14
        } else {
            13
        };
        while i >= 0 {
            let k = i as usize;
            if self.sprite_slot_view(k).state() == 0
                || (self.sprite_slot_view(k).sprite_type() == 0x41
                    && self.sprite_slot_view(k).c() != 0)
            {
                break;
            }
            i -= 1;
        }
        i
    }

    pub(in crate::zelda_rtl) fn sprite_return_if_lifted(&mut self, k: usize) -> bool {
        // $06:F228..F22F: three loads/ORs and the first branch.

        if self.game_state.frame.submodule != 0
            || self.game_state.player.follower_link.button_b_frames() != 0
            || self.game_state.frame.modal_pause_flag != 0
        {
            return false;
        }
        // $06:F231..F236: floor comparison, then the actual descending scan.

        if self.sprite_slot_view(k).floor()
            != self.game_state.player.follower_link.lower_level_state() {
            return false;
        }
         // $F238 LDY.
        for j in (0..=15usize).rev() {
            if self.sprite_slot_view(j).state() == 10 {
                return false;
            }

        }
        if self.sprite_slot_view(k).sprite_type() != 0xb
            && self.sprite_slot_view(k).sprite_type() != 0x4a
            && (self.sprite_slot_view(k).x_velocity() | self.sprite_slot_view(k).y_velocity()) != 0
        {
            return false;
        }
        self.sprite_return_if_lifted_body(k)
    }

    pub(in crate::zelda_rtl) fn sprite_return_if_lifted_permissive(&mut self, k: usize) -> bool {
        self.sprite_return_if_lifted_body(k)
    }

    fn sprite_return_if_lifted_body(&mut self, k: usize) -> bool {
        // $06:F257..F263 is a fallthrough of F228, or a direct F257 call.

        if self.game_state.player.follower_link.is_running() {
            return false;
        }

        if self
            .game_state
            .player
            .follower_link
            .sprite_pickup_flag_cached()
            .wrapping_sub(1)
            != self.game_state.sprites.system.cur_object_index()
        {
            let mut hb = SpriteHitBox {
                r0_xlo: 0,
                r8_xhi: 0,
                r1_ylo: 0,
                r9_yhi: 0,
                r2: 0,
                r3: 0,
                r4_spr_xlo: 0,
                r10_spr_xhi: 0,
                r5_spr_ylo: 0,
                r11_spr_yhi: 0,
                r6_spr_xsize: 0,
                r7_spr_ysize: 0,
            };
            self.link_setup_hit_box_conditional(&mut hb);
            self.sprite_setup_hit_box(k, &mut hb);
            if self.check_if_hit_boxes_overlap(&hb) {
                let v = (k as u8).wrapping_add(1);
                self.sprite_workspace_mut().set_pickup_slot_cache(v);
                self.follower_link_state_mut().set_sprite_pickup_flag(v);
            }
            false
        } else {
            self.follower_link_state_mut().set_filtered_joypad_l(0);
            let value = 0;
            self.sprite_slot_view_mut(k).set_e(value);
            self.sprite_sfx_queue_sfx2_with_pan(k, 0x1d);
            let value = self.sprite_slot_view(k).state();
            self.sprite_slot_view_mut(k).set_draw_work_byte_4(value);
            let value = 10;
            self.sprite_slot_view_mut(k).set_state(value);
            let value = 16;
            self.sprite_slot_view_mut(k).set_delay_main(value);
            let value = 0;
            self.sprite_slot_view_mut(k).set_draw_work_byte_3(value);
            let value = 0;
            self.sprite_slot_view_mut(k).set_draw_i(value);
            let dir = self.sprite_direction_to_face_link(k) as usize;
            self.follower_link_state_mut().set_facing(
                SPRITE_RETURN_IF_LIFTED_PERMISSIVE_LIFTED_SPRITE_PLAYER_FACING_BY_DIRECTION
                    [dir & 3],
            );
            true
        }
    }

    pub(in crate::zelda_rtl) fn sprite_check_if_lifted_permissive(&mut self, k: usize) {
        {
            if !self.sprite_return_if_lifted_permissive(k) {  }
        }

    }

    pub(in crate::zelda_rtl) fn sprite_direction_to_face_link(&mut self, k: usize) -> u8 {
        self.sprite_direction_and_offset_to_face_link(k).0
    }

    /// The bank-5 JSR entry, including its real long-call trampoline.
    pub(in crate::zelda_rtl) fn sprite_direction_and_offset_to_face_link_bank5(&mut self, k: usize) -> (u8, PointU8) {
        self.sprite_direction_and_offset_to_face_link(k)
    }

    /// The direction the sprite must face to look at Link, and the sprite's
    /// signed byte offset from Link (positive when the sprite is right of or
    /// below Link).
    pub(in crate::zelda_rtl) fn sprite_direction_and_offset_to_face_link(&mut self, k: usize) -> (u8, PointU8) {
        // $06:EAA4..EACC: self body only; EAD1 and EAE8 own their work.

        let below = self.sprite_is_below_link(k);
        let right = self.sprite_is_right_of_link(k);

        if sign8(right.b) {  }

        if sign8(below.b) {  }

        let ym = if sign8(below.b) {
            0u8.wrapping_sub(below.b)
        } else {
            below.b
        };
        self.game_state.scratch_counter.set(ym);
        let xm = if sign8(right.b) {
            0u8.wrapping_sub(right.b)
        } else {
            right.b
        };
        let offset = PointU8 {
            x: right.b,
            y: below.b,
        };

        (if xm >= ym { right.a } else { below.a + 2 }, offset)
    }

    pub(in crate::zelda_rtl) fn sprite_spawn_dynamically(
        &mut self,
        k: usize,
        what: u8,
        info: &mut SpriteSpawnInfo,
    ) -> i32 {
        self.sprite_spawn_dynamically_ex(k, what, info, 15)
    }

    /// `Sprite_SpawnDynamically` with the original's negative "no free slot" result
    /// folded into `None`. The spawn record carries the parent's x, y, and z for
    /// `sprite_set_spawned_coordinates`.
    pub(in crate::zelda_rtl) fn spawn_sprite_dynamically(
        &mut self,
        k: usize,
        what: u8,
    ) -> Option<(usize, SpriteSpawnInfo)> {
        self.spawn_sprite_dynamically_ex(k, what, 15)
    }

    /// `Sprite_SpawnDynamicallyEx`: the search for a free slot starts at `j_in`.
    pub(in crate::zelda_rtl) fn spawn_sprite_dynamically_ex(
        &mut self,
        k: usize,
        what: u8,
        j_in: i32,
    ) -> Option<(usize, SpriteSpawnInfo)> {
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically_ex(k, what, &mut info, j_in);
        (j >= 0).then_some((j as usize, info))
    }

    pub(in crate::zelda_rtl) fn sprite_spawn_dynamically_ex(
        &mut self,
        k: usize,
        what: u8,
        info: &mut SpriteSpawnInfo,
        j_in: i32,
    ) -> i32 {
        let mut j = j_in;
        loop {
            if j >= 0 && self.sprite_slot_view(j as usize).state() == 0 {
                let ju = j as usize;
                self.sprite_slot_view_mut(ju).set_sprite_type(what);
                self.sprite_slot_view_mut(ju).set_state(9);
                info.r0_x = self.sprite_get_x(k);
                info.r2_y = self.sprite_get_y(k);
                info.r4_z = self.sprite_slot_view(k).z();
                info.r5_overlord_x = self.overlord_slot_view(k).x();
                info.r7_overlord_y = self.overlord_slot_view(k).y();
                self.sprite_prep_load_properties(ju);
                if self.game_state.world.location.is_outdoors() {
                    self.sprite_slot_view_mut(ju).set_n_word(0xffff);
                } else {
                    self.sprite_slot_view_mut(ju).set_n(0xff);
                }
                let floor = self.sprite_slot_view(k).floor();
                self.sprite_slot_view_mut(ju).set_floor(floor);
                let direction = self.sprite_slot_view(k).direction();
                self.sprite_slot_view_mut(ju).set_direction(direction);
                self.sprite_slot_view_mut(ju).set_die_action(0);
                self.sprite_slot_view_mut(ju).set_subtype(0);
                break;
            }
            j -= 1;
            if j < 0 {
                break;
            }
        }
        j
    }

    pub(in crate::zelda_rtl) fn release_fairy(&mut self) -> i32 {
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(0, 0xe3, &mut info);
        if j >= 0 {
            let ju = j as usize;
            let value = self.game_state.player.follower_link.lower_level_state();
            self.sprite_slot_view_mut(ju).set_floor(value);
            self.sprite_set_x(ju, self.game_state.player.follower_link.x().wrapping_add(8));
            self.sprite_set_y(
                ju,
                self.game_state.player.follower_link.y().wrapping_add(16),
            );
            let value = 0;
            self.sprite_slot_view_mut(ju).set_direction(value);
            let value = 96;
            self.sprite_slot_view_mut(ju).set_delay_aux4(value);
        }
        j
    }

    pub(in crate::zelda_rtl) fn sprite_show_solicited_message(&mut self, k: usize, msg: u16) -> u16 {
        // $05:E1A7..E1EF: self instructions only; damage, busy, direction
        // and unconditional-message children retain their separate ownership.

        self.game_state.messaging.dialogue_message_index.set_value(msg);
        let contact = self.sprite_check_damage_same_layer_long_marked(k);

        let rejected = if !contact {
            true
        } else {
            let busy = self.sprite_check_if_link_is_busy();

            if busy {
                true
            } else {
                if (self.game_state.player.follower_link.filtered_joypad_l() & 0x80) == 0 {
                    true
                } else {
                    if self.sprite_slot_view(k).delay_aux4() != 0 {
                        true
                    } else {
                        if self.game_state.player.follower_link.is_in_auxiliary_state(2) {
                            true
                        } else { false }
                    }
                }
            }
        };
        if rejected {
            return u16::from(self.sprite_slot_view(k).direction());
        }

        let dir = self.sprite_direction_to_face_link(k);

        if self.game_state.player.follower_link.facing()
            != SPRITE_SHOW_SOLICITED_MESSAGE_MESSAGE_FACING_BY_DIRECTION[(dir & 3) as usize]
        {
            return u16::from(self.sprite_slot_view(k).direction());
        }

        let msg_index = self.game_state.messaging.dialogue_message_index.value();
        self.sprite_show_message_unconditional(msg_index);

        let value = 64;
        self.sprite_slot_view_mut(k).set_delay_aux4(value);
        u16::from(dir) ^ 0x103
    }

    pub(in crate::zelda_rtl) fn sprite_show_message_on_contact(&mut self, k: usize, msg: u16) -> u16 {
        self.game_state.messaging.dialogue_message_index.set_value(msg);
        // ROM $05:E1F6
        if !self.sprite_check_damage_same_layer_long_marked(k)
            || self
                .game_state
                .player
                .follower_link
                .is_in_auxiliary_state(2)
        {
            return u16::from(self.sprite_slot_view(k).direction());
        }
        let msg_index = self.game_state.messaging.dialogue_message_index.value();
        self.sprite_show_message_unconditional(msg_index);
        u16::from(self.sprite_direction_to_face_link(k)) ^ 0x103
    }

    pub(in crate::zelda_rtl) fn sprite_tutorial_guard_show_message_on_contact(
        &mut self,
        k: usize,
        msg: u16,
    ) -> bool {
        self.game_state.messaging.dialogue_message_index.set_value(msg);
        let bak2 = self.sprite_slot_view(k).flags2();
        let bak4 = self.sprite_slot_view(k).flags4();
        let value = 0x80;
        self.sprite_slot_view_mut(k).set_flags2(value);
        let value = 0x07;
        self.sprite_slot_view_mut(k).set_flags4(value);
        // ROM $05:FA71
        let rv = self.sprite_check_damage_same_layer_long_marked(k);
        let value = bak2;
        self.sprite_slot_view_mut(k).set_flags2(value);
        let value = bak4;
        self.sprite_slot_view_mut(k).set_flags4(value);
        if !rv {
            return false;
        }
        self.sprite_nullify_hookshot_drag();
        self.follower_link_state_mut().clear_running();
        self.follower_link_state_mut().set_speed_setting(0);
        if !self.game_state.player.follower_link.has_auxiliary_state() {
            self.sprite_show_message_minimal_c();
        }
        true
    }

    pub(in crate::zelda_rtl) fn sprite_show_message_unconditional(&mut self, msg: u16) {
        self.game_state.messaging.dialogue_message_index.set_value(msg);
        self.clear_tile_interaction_shared_flag();
        self.messaging_state_mut().clear_module();
        let main_module = self.game_state.frame.main_module;
        self.set_submodule(2);
        self.set_saved_module_for_menu(main_module);
        self.set_main_module(14);
        self.sprite_nullify_hookshot_drag();
        self.follower_link_state_mut().set_speed_setting(0);
        self.link_cancel_dash();
        self.follower_link_state_mut().clear_auxiliary_state();
        self.follower_link_state_mut().set_incapacitated_timer(0);
        if self.game_state.player.follower_link.handler_state()
            == SPRITE_SHOW_MESSAGE_UNCONDITIONAL_PLAYER_HANDLER_STATE_RECOIL_WALL_LOCAL
        {
            self.follower_link_state_mut().set_handler_state(
                SPRITE_SHOW_MESSAGE_UNCONDITIONAL_PLAYER_HANDLER_STATE_GROUND_LOCAL,
            );
        }
    }

    pub(in crate::zelda_rtl) fn sprite_show_message_minimal_c(&mut self) {
        self.clear_tile_interaction_shared_flag();
        self.messaging_state_mut().clear_module();
        let main_module = self.game_state.frame.main_module;
        self.set_submodule(2);
        self.set_saved_module_for_menu(main_module);
        self.set_main_module(14);
    }

    pub(in crate::zelda_rtl) fn sprite_apply_conveyor(&mut self, k: usize, idx: usize) {
        if (self.game_state.frame.frame_counter & 1) == 0 {
            return;
        }
        self.sprite_set_x(
            k,
            self.sprite_get_x(k)
                .wrapping_add(SPRITE_APPLY_CONVEYOR_CONVEYOR_TILE_X_ADJUSTMENTS[idx] as i16 as u16),
        );
        self.sprite_set_y(
            k,
            self.sprite_get_y(k)
                .wrapping_add(SPRITE_APPLY_CONVEYOR_CONVEYOR_TILE_Y_ADJUSTMENTS[idx] as i16 as u16),
        );
    }

    pub(in crate::zelda_rtl) fn sprite_bounce_from_tile_collision(&mut self, k: usize) -> u8 {
        let j = self.sprite_check_tile_collision(k);
        if (j & 3) != 0 {
            let value = self.sprite_slot_view(k).x_velocity().wrapping_neg();
            self.sprite_slot_view_mut(k).set_x_velocity(value);
            self.sprite_slot_view_mut(k).increment_g();
        }
        if (j & 12) != 0 {
            let value = self.sprite_slot_view(k).y_velocity().wrapping_neg();
            self.sprite_slot_view_mut(k).set_y_velocity(value);
            self.sprite_slot_view_mut(k).increment_g();
            return self.sprite_slot_view(k).g();
        }
        0
    }

    pub(in crate::zelda_rtl) fn sprite_halt_all_movement(&mut self) {
        self.sprite_nullify_hookshot_drag();
        self.follower_link_state_mut().set_speed_setting(0);
        self.link_cancel_dash();
    }

    pub(in crate::zelda_rtl) fn sprite_behave_as_barrier(&mut self, k: usize) {
        // $1E:F4F3..F507: preserve/restore flags and call opcodes only.
        // Damage and movement-halt children retain their separate ownership.

        let bak = self.sprite_slot_view(k).flags4();
        let value = 0;
        self.sprite_slot_view_mut(k).set_flags4(value);
        // ROM $1E:F4FA
        let hit = self.sprite_check_damage_same_layer_long_marked(k);

        if hit {
            self.sprite_halt_all_movement();
        }

        let value = bak;
        self.sprite_slot_view_mut(k).set_flags4(value);
    }

    pub(in crate::zelda_rtl) fn sprite_check_if_screen_is_clear(&self) -> bool {
         // $AF32..$AF33: PHX, LDX #15.
        for i in (0..=15usize).rev() {
             // $AF35..$AF38: state and BEQ.
            if self.sprite_slot_view(i).state() == 0 {
                 // $AF38: taken BEQ.
            } else {
                 // $AF3A..$AF3F: flags and BNE.
                if self.sprite_slot_view(i).flags4() & 0x40 != 0 {
                     // $AF3F: taken BNE.
                }
            }
            if self.sprite_slot_view(i).state() != 0
                && (self.sprite_slot_view(i).flags4() & 0x40) == 0
            {
                let x = self
                    .sprite_get_x(i)
                    .wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_h_copy2());
                let y = self
                    .sprite_get_y(i)
                    .wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_v_copy2());
                 // $AF41..$AF4B: X subtraction and BNE.
                if x >= 256 {
                     // $AF4B: taken BNE skips Y.
                } else {
                     // $AF4D..$AF57: Y subtraction and BNE.
                    if y >= 256 {
                         // $AF57: taken BNE.
                    }
                }
                if x < 256 && y < 256 {
                     // $AF59..$AF5B: restore X, CLC, RTL.
                    return false;
                }
            }
             // $AF5C..$AF5D: DEX, BPL.
        }
         // $AF5F: BRA, sharing this caller's saved X.
        self.sprite_check_if_overlords_clear()
    }

    pub(in crate::zelda_rtl) fn sprite_check_if_room_is_clear(&self) -> bool {
        for i in (0..=15usize).rev() {
            if self.sprite_slot_view(i).state() != 0
                && (self.sprite_slot_view(i).flags4() & 0x40) == 0
            {
                return false;
            }
        }
        self.sprite_check_if_overlords_clear()
    }

    pub(in crate::zelda_rtl) fn sprite_check_if_overlords_clear(&self) -> bool {
        // Screen/room checks branch here with X already saved on their stack.
         // $AF76: LDX #7.
        for i in (0..=7usize).rev() {
             // $AF78..$AF7D: type and first comparison.
            if self.overlord_slot_view(i).overlord_type() != 0x14 {
                 // $AF7F..$AF81: second comparison.
            }
            if self.overlord_slot_view(i).overlord_type() == 0x14
                || self.overlord_slot_view(i).overlord_type() == 0x18
            {
                 // Taken BEQ, $AF70..$AF72 return.
                return false;
            }
             // $AF83..$AF84: DEX, BPL.
        }
         // $AF86..$AF88: restore X, SEC, RTL.
        true
    }

    pub(in crate::zelda_rtl) fn sprite_manually_set_death_flag_uw(&mut self, k: usize) {
        if self.game_state.world.location.is_outdoors()
            || (self.sprite_slot_view(k).deflection_bits() & 1) != 0
            || sign8(self.sprite_slot_view(k).n())
        {
            return;
        }
        let room = self.game_state.dungeon.room_tracking.room_index2_word();
        let bit = 1u16 << self.sprite_slot_view(k).n();
        let mask = self.sprite_where_in_room_mask(room) | bit;
        self.set_sprite_where_in_room_mask(room, mask);
    }

    pub(in crate::zelda_rtl) fn sprite_convert_velocity_to_angle(x: u8, y: u8, _marked: bool) -> u8 {
        // $1D:F614..F65C: whole far-call body, M8/X8.

        let mut x = x;
        let mut y = y;
        let s = (((y >> 7) + (x >> 7) * 2) * 8) as usize;
        if sign8(x) {
            x = x.wrapping_neg();
        }

        if sign8(y) {
            y = y.wrapping_neg();
        }

        // Both lookups index the contiguous ROM region: a magnitude past 31
        // runs off its 8-entry quadrant block into the following bytes, as
        // the ROM does (route host 1310660 read x-dominant index 39).
        let result = if x >= y {
            sprite_convert_velocity_to_angle_rom_byte(((y >> 2) as usize) + s)
        } else {
            sprite_convert_velocity_to_angle_rom_byte(32 + ((x >> 2) as usize) + s)
        };

        result
    }

    // -----------------------------------------------------------------
    // `_for_helpers` adapters used by the canonical message helpers above.
    // -----------------------------------------------------------------

}

