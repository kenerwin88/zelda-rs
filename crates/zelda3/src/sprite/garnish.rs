//! Garnish effect drawing, collision, spawning, and execution.

use super::*;

impl ZeldaState {
    pub(in crate::zelda_rtl) fn garnish_get_x(&self, k: usize) -> u16 {
        self.garnish_slot_view(k).x()
    }

    pub(in crate::zelda_rtl) fn garnish_get_y(&self, k: usize) -> u16 {
        self.garnish_slot_view(k).y()
    }

    pub(in crate::zelda_rtl) fn garnish_return_if_prep_fails(&mut self, k: usize, pt: &mut Point16U) -> bool {
        let x = self
            .garnish_get_x(k)
            .wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_h_copy2());
        let y = self
            .garnish_get_y(k)
            .wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_v_copy2());
        if x >= 256 || y >= 256 {
            self.garnish_slot_view_mut(k).set_garnish_type(0);
            return true;
        }
        pt.x = x;
        pt.y = y.wrapping_sub(16);
        false
    }

    pub(in crate::zelda_rtl) fn garnish_sparkle_common(&mut self, k: usize, shift: u8) {
        let t = usize::from(self.garnish_slot_view(k).countdown() >> shift);
        let mut pt = Point16U { x: 0, y: 0 };
        if self.garnish_return_if_prep_fails(k, &mut pt) {
            return;
        }
        let oam = self.game_state.oam.current_pointer_usize();
        let j = usize::from(self.garnish_slot_view(k).sprite());
        let flags = (self.sprite(j).oam_flags.bits()
            | self.sprite(j).object_priority)
            & 0xf0
            | 4;
        self.oam_update().set_oam_plain_at(
            oam,
            pt.x as u8,
            pt.y as u8,
            GARNISH_SPARKLE_COMMON_GARNISH_SPARKLE_CHAR[t],
            flags,
            0,
        );
    }

    pub(in crate::zelda_rtl) fn garnish_dust_common(&mut self, k: usize, shift: u8) {
        let counter = self.garnish_slot_view(k).countdown() >> shift;
        self.game_state.scratch_counter.set(counter);
        let mut pt = Point16U { x: 0, y: 0 };
        if self.garnish_return_if_prep_fails(k, &mut pt) {
            return;
        }
        let oam = self.game_state.oam.current_pointer_usize();
        let tile_number = GARNISH_DUST_COMMON_RUNNING_MAN_DUST_CHAR
                [usize::from(self.game_state.scratch_counter.value())];
        self.oam_update().set_oam_plain_at(
            oam,
            pt.x as u8,
            pt.y as u8,
            tile_number,
            0x24,
            0,
        );
    }

    pub(in crate::zelda_rtl) fn garnish12_sparkle(&mut self, k: usize) {
        self.garnish_sparkle_common(k, 2);
    }

    pub(in crate::zelda_rtl) fn garnish_simple_sparkle(&mut self, k: usize) {
        self.garnish_sparkle_common(k, 3);
    }

    pub(in crate::zelda_rtl) fn garnish14_kak_kid_dash_dust(&mut self, k: usize) {
        self.garnish_dust_common(k, 2);
    }

    pub(in crate::zelda_rtl) fn garnish_water_trail(&mut self, k: usize) {
        self.garnish_dust_common(k, 3);
    }

    pub(in crate::zelda_rtl) fn garnish04_laser_trail(&mut self, k: usize) {
        let mut pt = Point16U { x: 0, y: 0 };
        if self.garnish_return_if_prep_fails(k, &mut pt) {
            return;
        }

        let oam = self.game_state.oam.current_pointer_usize();
        let tile_number = GARNISH04_LASER_TRAIL_LASER_BEAM_TRAIL_CHAR
                [usize::from(self.garnish_slot_view(k).oam_flags())];
        self.oam_update().set_oam_plain_at(
            oam,
            pt.x as u8,
            pt.y as u8,
            tile_number,
            0x25,
            0,
        );
    }

    pub(in crate::zelda_rtl) fn garnish06_zoro_trail(&mut self, k: usize) {
        let mut pt = Point16U { x: 0, y: 0 };
        if self.garnish_return_if_prep_fails(k, &mut pt) {
            return;
        }

        let oam = self.game_state.oam.current_pointer_usize();
        let j = usize::from(self.garnish_slot_view(k).sprite());
        let tile_flags = self.sprite(j).oam_flags.bits() | self.sprite(j).object_priority;
        self.oam_update().set_oam_plain_at(
            oam,
            pt.x as u8,
            pt.y as u8,
            0x75,
            tile_flags,
            0,
        );
    }

    pub(in crate::zelda_rtl) fn garnish01_fire_snake_tail(&mut self, k: usize) {
        let mut pt = Point16U { x: 0, y: 0 };
        if self.garnish_return_if_prep_fails(k, &mut pt) {
            return;
        }

        let oam = self.game_state.oam.current_pointer_usize();
        let j = usize::from(self.garnish_slot_view(k).sprite());
        let tile_flags = self.sprite(j).oam_flags.bits() | self.sprite(j).object_priority;
        self.oam_update().set_oam_plain_at(
            oam,
            pt.x as u8,
            pt.y as u8,
            0x28,
            tile_flags,
            2,
        );
    }

    pub(in crate::zelda_rtl) fn garnish02_mothula_beam_trail(&mut self, k: usize) {
        let oam = self.game_state.oam.current_pointer_usize();
        let j = usize::from(self.garnish_slot_view(k).sprite());
        let screen_x = self
            .garnish_slot_view(k)
            .x_low()
            .wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_h_copy2_low());
        let screen_y = self
            .garnish_slot_view(k)
            .y_low()
            .wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_v_copy2_low());
        let tile_flags = self.sprite(j).oam_flags.bits() | self.sprite(j).object_priority;
        self.oam_update()
            .set_oam_plain_at(oam, screen_x, screen_y, 0xaa, tile_flags, 2);
    }

    /// `Garnish_CheckPlayerCollision` ($09:B459). The ROM chains 8-bit
    /// `SBC`/`ADC` without resetting the carry: the x test starts from the
    /// caller's carry (`carry_in`), each `SBC` borrows into the next, the
    /// `ADC #$0C` adds the final borrow flag, and the y test starts from the
    /// `CMP #$18` result (a passing x leaves the carry clear, so the y chain
    /// begins one lower). Route host 1555077: Ganon's bat flame at screen
    /// (0xa1, 0x7c) misses Link at (0xa3, 0x66) in the ROM (y chain yields
    /// 0xff), while the carry-free `link_y - bg - y + 22 < 28` form hits.
    pub(in crate::zelda_rtl) fn garnish_check_player_collision(
        &mut self,
        k: usize,
        x: i32,
        y: i32,
        carry_in: bool,
    ) {
        // $09:B459 is the shared executed tail of B429 and B306.

        let skipped = (((k as u8) ^ self.game_state.frame.frame_counter) & 7)
            | self.game_state.player.follower_link.blink_countdown()
            | self
                .game_state
                .player
                .follower_link
                .sprite_damage_disable_timer()
            != 0;

        if skipped {  return; }

        fn sbc8(a: u8, b: u8, carry: bool) -> (u8, bool) {
            let r = i32::from(a) - i32::from(b) - i32::from(!carry);
            (r as u8, r >= 0)
        }
        fn adc8(a: u8, b: u8, carry: bool) -> (u8, bool) {
            let r = u32::from(a) + u32::from(b) + u32::from(carry);
            (r as u8, r > 0xff)
        }

        let link_x = self.game_state.player.follower_link.x() as u8;
        let link_y = self.game_state.player.follower_link.y() as u8;
        let bg_x = self.game_state.display.ppu_scroll_copy.bg2_h_copy2() as u8;
        let bg_y = self.game_state.display.ppu_scroll_copy.bg2_v_copy2() as u8;
        let (dx, carry) = sbc8(link_x, bg_x, carry_in);
        let (dx, carry) = sbc8(dx, x as u8, carry);
        let (dx, _) = adc8(dx, 0x0c, carry);

        if dx >= 0x18 {  return; }
        // `CMP #$18` with dx < 0x18 clears the carry for the y chain.
        let (dy, carry) = sbc8(link_y, bg_y, false);
        let (dy, carry) = sbc8(dy, y as u8, carry);
        let (dy, _) = adc8(dy, 0x16, carry);

        if dy >= 0x1c {  return; }

        self.follower_link_state_mut().set_auxiliary_state(1);
        self.follower_link_state_mut().set_incapacitated_timer(16);
        self.follower_link_state_mut().set_given_damage(16);
        self.follower_link_state_mut().xor_actual_velocity_xy(255);
    }

    pub(in crate::zelda_rtl) fn garnish15_arrghus_splash(&mut self, k: usize) {
        let mut pt = Point16U { x: 0, y: 0 };
        if self.garnish_return_if_prep_fails(k, &mut pt) {
            return;
        }
        let mut oam = self.game_state.oam.current_pointer_usize();
        let g = usize::from((self.garnish_slot_view(k).countdown() >> 1) & 6);
        for i in (0..=1).rev() {
            let j = i + g;
            self.oam_update().set_oam_plain_at(
                oam,
                pt.x.wrapping_add(GARNISH15_ARRGHUS_SPLASH_ARRGHUS_SPLASH_X[j] as i16 as u16) as u8,
                pt.y.wrapping_add(GARNISH15_ARRGHUS_SPLASH_ARRGHUS_SPLASH_Y[j] as i16 as u16) as u8,
                GARNISH15_ARRGHUS_SPLASH_ARRGHUS_SPLASH_CHAR[j],
                GARNISH15_ARRGHUS_SPLASH_ARRGHUS_SPLASH_FLAGS[j],
                GARNISH15_ARRGHUS_SPLASH_ARRGHUS_SPLASH_EXT[j],
            );
            oam += 4;
        }
    }

    pub(in crate::zelda_rtl) fn garnish13_pyramid_debris(&mut self, k: usize) {
        let oam = self.game_state.oam.current_pointer_usize();

        let garnish = self.garnish_slot_view(k);
        let y = (i32::from(garnish.y_low()) << 8)
            + i32::from(garnish.y_subpixel())
            + ((garnish.y_velocity() as i8 as i32) << 4);
        self.garnish_slot_view_mut(k).set_y_subpixel(y as u8);
        self.garnish_slot_view_mut(k).set_y_low((y >> 8) as u8);

        let garnish = self.garnish_slot_view(k);
        let x = (i32::from(garnish.x_low()) << 8)
            + i32::from(garnish.x_subpixel())
            + ((garnish.x_velocity() as i8 as i32) << 4);
        self.garnish_slot_view_mut(k).set_x_subpixel(x as u8);
        self.garnish_slot_view_mut(k).set_x_low((x >> 8) as u8);

        let value = self.garnish_slot_view(k).y_velocity().wrapping_add(3);
        self.garnish_slot_view_mut(k).set_y_velocity(value);
        let t = self
            .garnish_slot_view(k)
            .x_low()
            .wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_h_copy2_low());
        if t >= 248 {
            self.garnish_slot_view_mut(k).set_garnish_type(0);
            return;
        }
        self.oam_state_mut().set_entry_x(oam, t);
        let t = self
            .garnish_slot_view(k)
            .y_low()
            .wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_v_copy2_low());
        if t >= 240 {
            self.garnish_slot_view_mut(k).set_garnish_type(0);
            return;
        }
        self.oam_state_mut().set_entry_y(oam, t);
        self.oam_state_mut().set_entry_char(oam, 0x5c);
        let flags = (self.game_state.frame.frame_counter << 3) & 0xc0 | 0x34;
        self.oam_state_mut().set_entry_flags(oam, flags);
        let ext_index = (oam - OAM_BUF) / 4;
        self.oam_state_mut().set_extended_byte(ext_index, 0);
    }

    pub(in crate::zelda_rtl) fn garnish11_withering_ganon_bat_flame(&mut self, k: usize) {
        if (self.game_state.frame.submodule | self.game_state.frame.modal_pause_flag) == 0 {
            let y = self.garnish_get_y(k).wrapping_sub(1);
            self.garnish_set_y(k, y);
        }
        let mut pt = Point16U { x: 0, y: 0 };
        if self.garnish_return_if_prep_fails(k, &mut pt) {
            return;
        }
        let oam = self.game_state.oam.current_pointer_usize();
        self.oam_update()
            .set_oam_plain_at(oam, pt.x as u8, pt.y as u8, 0xa4, 0x22, 0);
        self.oam_update().set_oam_plain_at(
            oam + 4,
            pt.x.wrapping_add(8) as u8,
            pt.y as u8,
            0xa5,
            0x22,
            0,
        );
    }

    pub(in crate::zelda_rtl) fn garnish10_ganon_bat_flame(&mut self, k: usize) {
        // $09:B110 dispatch -> B306; B33C jumps to the shared B459 tail.

        if self.garnish_slot_view(k).countdown() == 8 {
            self.garnish_slot_view_mut(k).set_garnish_type(0x11);
        }

        let mut pt = Point16U { x: 0, y: 0 };
        if self.garnish_return_if_prep_fails(k, &mut pt) {
            return;
        }

        let j = usize::from(
            GARNISH10_GANON_BAT_FLAME_GANON_BAT_FLAME_IDX
                [usize::from(self.garnish_slot_view(k).countdown() >> 3)],
        );
        let oam_address = self.game_state.oam.current_pointer_usize();
        self.oam_update().set_oam_plain_at(
            oam_address,
            pt.x as u8,
            pt.y as u8,
            GARNISH10_GANON_BAT_FLAME_GANON_BAT_FLAME_CHAR[j],
            GARNISH10_GANON_BAT_FLAME_GANON_BAT_FLAME_FLAGS[j] | 0x22,
            2,
        );
        // The ROM reaches the collision check with the carry left by the
        // `LSR A` x3 that indexed the frame table: bit 2 of the countdown.
        let carry_in = self.garnish_slot_view(k).countdown() & 0x04 != 0;
        self.garnish_check_player_collision(k, i32::from(pt.x), i32::from(pt.y), carry_in);
    }

    pub(in crate::zelda_rtl) fn garnish0_a_cannon_smoke(&mut self, k: usize) {
        let mut pt = Point16U { x: 0, y: 0 };
        if self.garnish_return_if_prep_fails(k, &mut pt) {
            return;
        }

        let j = usize::from(self.garnish_slot_view(k).sprite());
        let oam_address = self.game_state.oam.current_pointer_usize();
        let tile_number = GARNISH0_A_CANNON_SMOKE_GARNISH_CANNON_POOF_CHAR
            [usize::from(self.garnish_slot_view(k).countdown() >> 3)];
        self.oam_update().set_oam_plain_at(
            oam_address,
            pt.x as u8,
            pt.y as u8,
            tile_number,
            GARNISH0_A_CANNON_SMOKE_GARNISH_CANNON_POOF_FLAGS[j] | 4,
            2,
        );
    }

    pub(in crate::zelda_rtl) fn garnish0_c_trinexx_ice_breath(&mut self, k: usize) {
        if self.garnish_slot_view(k).countdown() == 0x50
            && (self.game_state.frame.submodule | self.game_state.frame.modal_pause_flag) == 0
        {
            self.dungeon_update_tile_map_with_common_tile(
                self.garnish_get_x(k),
                self.garnish_get_y(k).wrapping_sub(16),
                18,
            );
        }
        let mut pt = Point16U { x: 0, y: 0 };
        if self.garnish_return_if_prep_fails(k, &mut pt) {
            return;
        }
        let oam_address = self.game_state.oam.current_pointer_usize();
        let tile_number = GARNISH0_C_TRINEXX_ICE_BREATH_TRINEXX_ICE_CHAR
            [usize::from(self.garnish_slot_view(k).countdown() >> 4)];
        let tile_flags = GARNISH0_C_TRINEXX_ICE_BREATH_TRINEXX_ICE_FLAGS
            [usize::from((self.garnish_slot_view(k).countdown() >> 2) & 3)]
            | 0x35;
        self.oam_update().set_oam_plain_at(
            oam_address,
            pt.x as u8,
            pt.y as u8,
            tile_number,
            tile_flags,
            2,
        );
    }

    pub(in crate::zelda_rtl) fn garnish09_lightning_trail(&mut self, k: usize) {
        let mut pt = Point16U { x: 0, y: 0 };
        if self.garnish_return_if_prep_fails(k, &mut pt) {
            return;
        }

        let j = usize::from(self.garnish_slot_view(k).sprite());
        let room_offset = if self.game_state.dungeon.room_tracking.room_index2() == 0x20 {
            0x80
        } else {
            0
        };
        let _shifted = room_offset == 0;

        let oam_address = self.game_state.oam.current_pointer_usize();
        let tile_flags = (self.game_state.frame.frame_counter << 1) & 0x0e
            | GARNISH09_LIGHTNING_TRAIL_LIGHTNING_TRAIL_FLAGS[j];
        self.oam_update().set_oam_plain_at(
            oam_address,
            pt.x as u8,
            pt.y as u8,
            GARNISH09_LIGHTNING_TRAIL_LIGHTNING_TRAIL_CHAR[j].wrapping_sub(room_offset),
            tile_flags,
            2,
        );
        // The ROM reaches the collision check with the carry left by the
        // `ASL A` on the frame counter: its bit 7.
        let carry_in = self.game_state.frame.frame_counter & 0x80 != 0;
        self.garnish_check_player_collision(k, i32::from(pt.x), i32::from(pt.y), carry_in);
    }

    pub(in crate::zelda_rtl) fn garnish03_falling_tile(&mut self, k: usize) {
        let mut j = self.garnish_slot_view(k).countdown();
        if j == 0x1e {
            j = self.game_state.frame.submodule | self.game_state.frame.modal_pause_flag;
            if j == 0 {
                self.dungeon_update_tile_map_with_common_tile(
                    self.garnish_get_x(k),
                    self.garnish_get_y(k).wrapping_sub(16),
                    4,
                );
            }
        }
        let j = usize::from(j >> 3);
        let x = self
            .garnish_get_x(k)
            .wrapping_add(u16::from(GARNISH03_FALLING_TILE_CRUMBLE_TILE_XY[j]))
            .wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_h_copy2());
        let y = self
            .garnish_get_y(k)
            .wrapping_add(u16::from(GARNISH03_FALLING_TILE_CRUMBLE_TILE_XY[j]))
            .wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_v_copy2());
        if x < 256 && y < 256 {
            let oam_address = self.game_state.oam.current_pointer_usize();
            self.oam_update().set_oam_plain_at(
                oam_address,
                x as u8,
                y.wrapping_sub(16) as u8,
                GARNISH03_FALLING_TILE_CRUMBLE_TILE_CHAR[j],
                GARNISH03_FALLING_TILE_CRUMBLE_TILE_FLAGS[j],
                GARNISH03_FALLING_TILE_CRUMBLE_TILE_EXT[j],
            );
        }
    }

    pub(in crate::zelda_rtl) fn garnish07_babasu_flash(&mut self, k: usize) {
        let mut pt = Point16U { x: 0, y: 0 };
        if self.garnish_return_if_prep_fails(k, &mut pt) {
            return;
        }

        let j = usize::from(self.garnish_slot_view(k).countdown() >> 3);
        let oam_address = self.game_state.oam.current_pointer_usize();
        self.oam_update().set_oam_plain_at(
            oam_address,
            pt.x as u8,
            pt.y as u8,
            GARNISH07_BABASU_FLASH_BABUSU_FLASH_CHAR[j],
            GARNISH07_BABASU_FLASH_BABUSU_FLASH_FLAGS[j],
            2,
        );
    }

    pub(in crate::zelda_rtl) fn garnish08_kholdstare_trail(&mut self, k: usize) {
        let mut pt = Point16U { x: 0, y: 0 };
        if self.garnish_return_if_prep_fails(k, &mut pt) {
            return;
        }

        let i = usize::from(self.garnish_slot_view(k).countdown() >> 2);
        let j = usize::from(self.garnish_slot_view(k).sprite());
        let oam_address = self.game_state.oam.current_pointer_usize();
        let tile_flags = (self.sprite(j).oam_flags.bits() | self.sprite(j).object_priority) & !1;
        self.oam_update().set_oam_plain_at(
            oam_address,
            pt.x.wrapping_add(GARNISH08_KHOLDSTARE_TRAIL_GARNISH_NEBULE_XY[i] as i16 as u16) as u8,
            pt.y.wrapping_add(GARNISH08_KHOLDSTARE_TRAIL_GARNISH_NEBULE_XY[i] as i16 as u16) as u8,
            GARNISH08_KHOLDSTARE_TRAIL_GARNISH_NEBULE_CHAR[i],
            tile_flags,
            0,
        );
    }

    pub(in crate::zelda_rtl) fn garnish0_e_trinexx_fire_breath(&mut self, k: usize) {
        let mut pt = Point16U { x: 0, y: 0 };
        if self.garnish_return_if_prep_fails(k, &mut pt) {
            return;
        }
        let j = usize::from(self.garnish_slot_view(k).sprite());
        let oam_address = self.game_state.oam.current_pointer_usize();
        let tile_number = GARNISH0_E_TRINEXX_FIRE_BREATH_TRINEXX_LAVA_BUBBLE_CHAR
            [usize::from(self.garnish_slot_view(k).countdown() >> 3)];
        let tile_flags =
            (self.sprite(j).oam_flags.bits() | self.sprite(j).object_priority) & 0xf0 | 0x0e;
        self.oam_update().set_oam_plain_at(
            oam_address,
            pt.x as u8,
            pt.y as u8,
            tile_number,
            tile_flags,
            0,
        );
    }

    pub(in crate::zelda_rtl) fn garnish0_f_blind_laser_trail(&mut self, k: usize) {
        // $09:B591..B5B8 and the shared B5D6..B5DD writer return.
        // Prep owns its own failure/double-return path.

        let mut pt = Point16U { x: 0, y: 0 };
        if self.garnish_return_if_prep_fails(k, &mut pt) {
            return;
        }

        let j = usize::from(self.garnish_slot_view(k).sprite());
        let oam_address = self.game_state.oam.current_pointer_usize();
        let tile_number = GARNISH0_F_BLIND_LASER_TRAIL_BLIND_LASER_TRAIL_CHAR
            [usize::from(self.garnish_slot_view(k).oam_flags().wrapping_sub(7))];
        let tile_flags = self.sprite(j).oam_flags.bits() | self.sprite(j).object_priority;
        self.oam_update().set_oam_plain_at(
            oam_address,
            pt.x as u8,
            pt.y as u8,
            tile_number,
            tile_flags,
            0,
        );
    }

    pub(in crate::zelda_rtl) fn garnish_execute_upper_slots(&mut self) {
        self.handle_screen_flash();
        self.garnish_execute_upper_after_flash();
    }

    fn garnish_execute_upper_after_flash(&mut self) {
         // LDA active : BEQ after the actual flash return.
        if self.game_state.sprites.garnish_runtime.active_type() != 0 {
            for i in (15..=29).rev() {
                self.garnish_execute_single(i);
            }

        }

    }

    pub(in crate::zelda_rtl) fn garnish_execute_lower_slots(&mut self) {
        if self.game_state.sprites.garnish_runtime.active_type() != 0 {
            for i in (0..=14).rev() {
                self.garnish_execute_single(i);
            }

        }

    }

    pub(in crate::zelda_rtl) fn garnish_execute_single(&mut self, k: usize) {
        self.sprite_system_mut().set_cur_object_index(k as u8);
        let type_ = self.garnish_slot_view(k).garnish_type();
        if type_ == 0 {
            return;
        }

        self.garnish_execute_single_after_type(k,type_);
    }

    fn garnish_execute_single_after_type(&mut self, k: usize, type_: u8) {
        assert_ne!(type_, 0);
        let counts_down = type_ == 5
            || (self.game_state.frame.submodule | self.game_state.frame.modal_pause_flag) == 0;

        if counts_down && self.garnish_slot_view(k).countdown() != 0 {
            let value = self.garnish_slot_view(k).countdown().wrapping_sub(1);
            self.garnish_slot_view_mut(k).set_countdown(value);
            if self.garnish_slot_view(k).countdown() == 0 {
                self.garnish_slot_view_mut(k).set_garnish_type(0);
                return;
            }
        }

        let sprsize = GARNISH_EXECUTE_SINGLE_GARNISH_OAM_MEM_SIZE[usize::from(type_)];
        if self.game_state.oam.has_sprite_sorting() {
            if self.garnish_slot_view(k).floor() != 0 {
                self.oam_update().allocate(OamRegion::F, sprsize);
            } else {
                self.oam_update().allocate(OamRegion::D, sprsize);
            }
        } else {
            self.oam_update().allocate(OamRegion::A, sprsize);
        }

        self.garnish_execute_body(k,type_);
    }

    fn garnish_execute_body(&mut self,k:usize,type_:u8) {
        match type_ {
            1 => self.garnish01_fire_snake_tail(k),
            2 => self.garnish02_mothula_beam_trail(k),
            3 => self.garnish03_falling_tile(k),
            4 => self.garnish04_laser_trail(k),
            5 => self.garnish_simple_sparkle(k),
            6 => self.garnish06_zoro_trail(k),
            7 => self.garnish07_babasu_flash(k),
            8 => self.garnish08_kholdstare_trail(k),
            9 => self.garnish09_lightning_trail(k),
            10 => self.garnish0_a_cannon_smoke(k),
            11 => self.garnish_water_trail(k),
            12 => self.garnish0_c_trinexx_ice_breath(k),
            13 => {}
            14 => self.garnish0_e_trinexx_fire_breath(k),
            15 => self.garnish0_f_blind_laser_trail(k),
            16 => self.garnish10_ganon_bat_flame(k),
            17 => self.garnish11_withering_ganon_bat_flame(k),
            18 => self.garnish12_sparkle(k),
            19 => self.garnish13_pyramid_debris(k),
            20 => self.garnish14_kak_kid_dash_dust(k),
            21 => self.garnish15_arrghus_splash(k),
            22 => self.garnish16_thrown_item_debris(k),
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn sprite_spawn_simple_sparkle_garnish_ex(
        &mut self,
        k: usize,
        x: u16,
        y: u16,
        limit: i32,
    ) -> i32 {
        let j = self.garnish_alloc_limit(limit as usize);
        if j >= 0 {
            let j = j as usize;
            self.garnish_slot_view_mut(j).set_garnish_type(5);
            self.game_state.sprites.garnish_runtime.set_active_type(5);
            self.garnish_set_x(j, self.sprite(k).x().wrapping_add(x));
            self.garnish_set_y(
                j,
                self.sprite(k).y()
                    .wrapping_add(y)
                    .wrapping_sub(self.sprite(k).z as u16)
                    .wrapping_add(16),
            );
            self.garnish_slot_view_mut(j).set_countdown(31);
            self.garnish_slot_view_mut(j).set_sprite(k as u8);
            let value = self.sprite(k).floor;
            self.garnish_slot_view_mut(j).set_floor(value);
        }
        // The original parks the slot index in R15, the high byte of the
        // collision word; nothing reads it back.
        self.tile_detect_position_mut().set_last_garnish_index(j as u8);
        j
    }

    pub(in crate::zelda_rtl) fn sprite_garnish_spawn_sparkle_limited(&mut self, k: usize, x: u16, y: u16) {
        self.sprite_spawn_simple_sparkle_garnish_ex(k, x, y, 14);
    }

    pub(in crate::zelda_rtl) fn sprite_garnish_spawn_sparkle(&mut self, k: usize, x: u16, y: u16) -> i32 {
        self.sprite_spawn_simple_sparkle_garnish_ex(k, x, y, 29)
    }
}

impl crate::zelda_rtl::OamUpdate<'_> {
    pub(in crate::zelda_rtl) fn set_oam_plain_at(
        &mut self,
        oam: usize,
        x: u8,
        y: u8,
        charnum: u8,
        flags: u8,
        big: u8,
    ) {
        self.oam_state_mut().write_entry(oam, x, y, charnum, flags);
        let ext_index = (oam - OAM_BUF) / 4;
        self.oam_state_mut().set_extended_byte(ext_index, big);
    }
}
