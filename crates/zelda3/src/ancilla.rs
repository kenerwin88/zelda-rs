//! Ancilla dispatch, shared tables, subsystem modules, and regression tests.
// Methods ported from zelda3/src/ancilla.c and included inside ZeldaState.

use super::*;

#[macro_use]
mod ancilla_shared;
use ancilla_shared::*;

#[path = "ancilla/spawn.rs"]
mod spawn;
#[path = "ancilla/bombs.rs"]
mod bombs;
#[path = "ancilla/weapons.rs"]
mod weapons;
#[path = "ancilla/magic.rs"]
mod magic;
#[path = "ancilla/items.rs"]
mod items;
#[path = "ancilla/effects.rs"]
mod effects;
#[path = "ancilla/helpers.rs"]
mod helpers;

use crate::types::{sign8};

impl ZeldaState {
    pub(super) fn ancilla_main(&mut self) {
        self.ancilla_weapon_tink();
        self.ancilla_execute_all();
    }

    fn ancilla_weapon_tink(&mut self) {
        if self.game_state.sprites.garnish_runtime.repulsespark_timer() == 0 {
            return;
        }

        self.ancilla_weapon_tink_after_guard();
    }

    fn ancilla_weapon_tink_after_guard(&mut self) {
        self.sprite_system_mut().set_alert_flag(2);
        let anim_delay = self.game_state.sprites.garnish_runtime.decrement_repulsespark_anim_delay();
        if sign8(anim_delay) {
            self.game_state.sprites.garnish_runtime.decrement_repulsespark_timer();
            self.game_state.sprites.garnish_runtime.set_repulsespark_anim_delay(1);
        }

        if self.game_state.oam.has_sprite_sorting() {
            if self
                .game_state
                .sprites
                .garnish_runtime
                .repulsespark_floor_status()
                != 0
            {
                self.oam_allocate_from_region_f(0x10);
            } else {
                self.oam_allocate_from_region_d(0x10);
            }
        } else {
            self.oam_allocate_from_region_a(0x10);
        }

        let x = self
            .game_state
            .sprites
            .garnish_runtime
            .repulsespark_x_lo()
            .wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_h_copy2_low());
        let y = self
            .game_state
            .sprites
            .garnish_runtime
            .repulsespark_y_lo()
            .wrapping_sub(self.game_state.display.ppu_scroll_copy.bg2_v_copy2_low());
        if x >= 0xf8 {
        } else if y >= 0xf0 {
        }
        if x >= 0xf8 || y >= 0xf0 {
            self.game_state.sprites.garnish_runtime.clear_repulsespark_timer();
            return;
        }

        let oam = self.game_state.oam.current_pointer_usize();
        let oam_idx = (oam - OAM_BUF) / 4;

        let flags = ANCILLA_WEAPON_TINK_REPULSE_SPARK_FLAGS[self
            .game_state
            .sprites
            .garnish_runtime
            .repulsespark_floor_status()
            as usize];
        if self.game_state.sprites.garnish_runtime.repulsespark_timer() >= 3 {
            self.set_oam_plain(
                oam_idx,
                x,
                y,
                if self.game_state.sprites.garnish_runtime.repulsespark_timer() < 9 {
                    0x92
                } else {
                    0x80
                },
                flags,
                0,
            );
            return;
        }

        let c = ANCILLA_WEAPON_TINK_REPULSE_SPARK_CHAR
            [self.game_state.sprites.garnish_runtime.repulsespark_timer() as usize];
        self.set_oam_plain(oam_idx, x.wrapping_sub(4), y.wrapping_sub(4), c, flags, 0);
        self.set_oam_plain(
            oam_idx + 1,
            x.wrapping_add(4),
            y.wrapping_sub(4),
            c,
            flags | 0x40,
            0,
        );
        self.set_oam_plain(
            oam_idx + 2,
            x.wrapping_sub(4),
            y.wrapping_add(4),
            c,
            flags | 0x80,
            0,
        );
        self.set_oam_plain(
            oam_idx + 3,
            x.wrapping_add(4),
            y.wrapping_add(4),
            c,
            flags | 0xc0,
            0,
        );
    }

    fn ancilla_empty(&mut self, _k: usize) {}

    fn ancilla_unused_14(&mut self, _k: usize) {
        // Ancilla_Unused_14 is an assert-only dispatch slot in the C port.
        panic!("Ancilla_Unused_14");
    }

    fn ancilla_unused_25(&mut self, _k: usize) {
        // Ancilla_Unused_25 is an assert-only dispatch slot in the C port.
        panic!("Ancilla_Unused_25");
    }

    fn ancilla_execute_all(&mut self) {
        self.ancilla_execute_slots_below(10);
    }

    pub(super) fn ancilla_execute_slots_below(&mut self, from: usize) {
        for i in (0..from).rev() {
            self.sprite_system_mut().set_cur_object_index(i as u8);
            let ty = self.ancilla_slot_view(i).ancilla_type();

            if ty != 0 {
                let ancilla = self.ancilla_slot_view(i);
                self.replay_trace_ram_watch(&format!(
                    "ancilla-before-execute-one ancilla={i} type=0x{:02x} timer=0x{:02x} item=0x{:02x} work3=0x{:02x} floor=0x{:02x} num={}",
                    ty,
                    ancilla.timer(),
                    ancilla.item_to_link(),
                    ancilla.work_byte_3(),
                    ancilla.floor(),
                    ancilla.num_sprites(),
                ));
                self.ancilla_execute_one(ty, i);
                let ancilla = self.ancilla_slot_view(i);
                self.replay_trace_ram_watch(&format!(
                    "ancilla-after-execute-one ancilla={i} type=0x{:02x} timer=0x{:02x} item=0x{:02x} work3=0x{:02x} floor=0x{:02x} num={}",
                    self.ancilla_slot_view(i).ancilla_type(),
                    ancilla.timer(),
                    ancilla.item_to_link(),
                    ancilla.work_byte_3(),
                    ancilla.floor(),
                    ancilla.num_sprites(),
                ));
            }
        }

    }

    fn ancilla_execute_one(&mut self, ty: u8, k: usize) {
        if k < 6 {
            let num_sprites = self.ancilla_slot_view(k).num_sprites();
            let idx = self.ancilla_allocate_oam_from_region_a_or_d_or_f(k, num_sprites);
            self.ancilla_slot_view_mut(k).set_oam_index(idx as u8);
        }

        if self.game_state.frame.submodule != 0 {
        } else if self.ancilla_slot_view(k).timer() != 0 {
        }
        if self.game_state.frame.submodule == 0 && self.ancilla_slot_view(k).timer() != 0 {
            self.ancilla_slot_view_mut(k).tick_timer();
        }

        self.ancilla_execute_body(ty,k);
    }

    fn ancilla_execute_body(&mut self, ty: u8, k: usize) {
        match ty {
            0x01 => self.ancilla01_somaria_bullet(k),
            0x02 => self.ancilla02_fire_rod_shot(k),
            0x03 => self.ancilla_empty(k),
            0x04 => self.ancilla04_beam_hit(k),
            0x05 => self.ancilla05_boomerang(k),
            0x06 => self.ancilla06_wall_hit(k),
            0x07 => self.ancilla07_bomb(k),
            0x08 => self.ancilla08_door_debris(k),
            0x09 => self.ancilla09_arrow(k),
            0x0a => self.ancilla0_a_arrow_in_the_wall(k),
            0x0b => self.ancilla0_b_ice_rod_shot(k),
            0x0c => self.ancilla_sword_beam(k),
            0x0d => self.ancilla0_d_spin_attack_full_charge_spark(k),
            0x0e..=0x10 => self.ancilla33_blast_wall_explosion(k),
            0x11 => self.ancilla11_ice_rod_wall_hit(k),
            0x12 => self.ancilla33_blast_wall_explosion(k),
            0x13 => self.ancilla13_ice_rod_sparkle(k),
            0x14 => self.ancilla_unused_14(k),
            0x15 => self.ancilla15_jump_splash(k),
            0x16 => self.ancilla16_hit_stars(k),
            0x17 => self.ancilla17_shovel_dirt(k),
            0x18 => self.ancilla18_ether_spell(k),
            0x19 => self.ancilla19_bombos_spell(k),
            0x1a => self.ancilla1_a_powder_dust(k),
            0x1b => self.ancilla_sword_wall_hit(k),
            0x1c => self.ancilla1_c_quake_spell(k),
            0x1d => self.ancilla1_d_screen_shake(k),
            0x1e => self.ancilla1_e_dash_dust(k),
            0x1f => self.ancilla1_f_hookshot(k),
            0x20 => self.ancilla20_blanket(k),
            0x21 => self.ancilla21_snore(k),
            0x22 => self.ancilla22_item_receipt(k),
            0x23 => self.ancilla23_link_poof(k),
            0x24 => self.ancilla24_gravestone(k),
            0x25 => self.ancilla_unused_25(k),
            0x26 => self.ancilla26_sword_swing_sparkle(k),
            0x27 => self.ancilla27_duck(k),
            0x28 => self.ancilla28_wish_pond_item(k),
            0x29 => self.ancilla29_milestone_item_receipt(k),
            0x2a => self.ancilla2_a_spin_attack_sparkle_a(k),
            0x2b => self.ancilla2_b_spin_attack_sparkle_b(k),
            0x2c => self.ancilla2_c_somaria_block(k),
            0x2d => self.ancilla2_d_somaria_block_fizz(k),
            0x2e => self.ancilla2_e_somaria_block_fission(k),
            0x2f => self.ancilla2_f_lamp_flame(k),
            0x30 => self.ancilla30_byrna_windup_spark(k),
            0x31 => self.ancilla31_byrna_spark(k),
            0x32 => self.ancilla32_blast_wall_fireball(k),
            0x33 => self.ancilla33_blast_wall_explosion(k),
            0x34 => self.ancilla34_skull_woods_fire(k),
            0x35 => self.ancilla35_master_sword_receipt(k),
            0x36 => self.ancilla36_flute(k),
            0x37 => self.ancilla37_weathervane_explosion(k),
            0x39 => self.ancilla39_somaria_platform_poof(k),
            0x38 => self.ancilla38_cutscene_duck(k),
            0x3a => self.ancilla3_a_big_bomb_explosion(k),
            0x3b => self.ancilla3_b_sword_up_sparkle(k),
            0x3c => self.ancilla3_c_spin_attack_charge_sparkle(k),
            0x3d => self.ancilla3_d_item_splash(k),
            0x3e => self.ancilla_rising_crystal(k),
            0x3f => self.ancilla3_f_bush_poof(k),
            0x40 => self.ancilla40_dwarf_poof(k),
            0x41 => self.ancilla41_waterfall_splash(k),
            0x42 => self.ancilla42_happiness_pond_rupees(k),
            0x43 => self.ancilla43_ganons_tower_cutscene(k),
            _ => {}
        }
    }

}

#[cfg(test)]
#[path = "ancilla_tests.rs"]
mod tests;

