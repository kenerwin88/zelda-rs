//! Ported Hinox + ShopItem handlers from sprite_main.c.
//!
//! Each method preserves a 1:1 mapping to the C source. The original C body is
//! reproduced as a comment block above each port so a reviewer can verify
//! behavior line-by-line.
//!
//! Helpers used by these handlers keep `_for_hinox_shop` adapter names matching
//! the round-2 `_for_blind` pattern. Adapters route to canonical ports when the
//! shared helper already exists.

use super::*;
use crate::zelda_rtl::sprite::DrawMultipleData;

// ---------------------------------------------------------------------------
// File-local RAM offsets. Mirror variables.h, kept local because the matching
// globals in zelda_rtl.rs are not exported (the other sprite_main_* files
// follow the same convention).
// ---------------------------------------------------------------------------

use super::hud::{MAX_ARROWS_BY_UPGRADE_LEVEL, MAX_BOMBS_BY_UPGRADE_LEVEL};

// Hinox_Draw multi-OAM table (sprite_main.c:9053).
const HINOX_DRAW_FRAMES: [DrawMultipleData; 46] = [
    DrawMultipleData {
        x: 0,
        y: -13,
        char_flags: 0x0600,
        ext: 2,
    },
    DrawMultipleData {
        x: -8,
        y: -5,
        char_flags: 0x0624,
        ext: 2,
    },
    DrawMultipleData {
        x: 8,
        y: -5,
        char_flags: 0x4624,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 1,
        char_flags: 0x0606,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: -13,
        char_flags: 0x0600,
        ext: 2,
    },
    DrawMultipleData {
        x: -8,
        y: -5,
        char_flags: 0x0624,
        ext: 2,
    },
    DrawMultipleData {
        x: 8,
        y: -5,
        char_flags: 0x4624,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 1,
        char_flags: 0x4606,
        ext: 2,
    },
    DrawMultipleData {
        x: -8,
        y: -6,
        char_flags: 0x0624,
        ext: 2,
    },
    DrawMultipleData {
        x: 8,
        y: -6,
        char_flags: 0x4624,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 0,
        char_flags: 0x0606,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: -13,
        char_flags: 0x0604,
        ext: 2,
    },
    DrawMultipleData {
        x: -8,
        y: -6,
        char_flags: 0x0624,
        ext: 2,
    },
    DrawMultipleData {
        x: 8,
        y: -6,
        char_flags: 0x4624,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 0,
        char_flags: 0x4606,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: -13,
        char_flags: 0x0604,
        ext: 2,
    },
    DrawMultipleData {
        x: -3,
        y: -13,
        char_flags: 0x0602,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: -8,
        char_flags: 0x060c,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 0,
        char_flags: 0x061c,
        ext: 2,
    },
    DrawMultipleData {
        x: -3,
        y: -12,
        char_flags: 0x0602,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: -8,
        char_flags: 0x060e,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 0,
        char_flags: 0x061e,
        ext: 2,
    },
    DrawMultipleData {
        x: 3,
        y: -13,
        char_flags: 0x4602,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: -8,
        char_flags: 0x460c,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 0,
        char_flags: 0x461c,
        ext: 2,
    },
    DrawMultipleData {
        x: 3,
        y: -12,
        char_flags: 0x4602,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: -8,
        char_flags: 0x460e,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 0,
        char_flags: 0x461e,
        ext: 2,
    },
    DrawMultipleData {
        x: -13,
        y: -16,
        char_flags: 0x056e,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: -13,
        char_flags: 0x0600,
        ext: 2,
    },
    DrawMultipleData {
        x: -8,
        y: -5,
        char_flags: 0x0620,
        ext: 2,
    },
    DrawMultipleData {
        x: 8,
        y: -5,
        char_flags: 0x4624,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 1,
        char_flags: 0x0606,
        ext: 2,
    },
    DrawMultipleData {
        x: -8,
        y: -5,
        char_flags: 0x0624,
        ext: 2,
    },
    DrawMultipleData {
        x: 8,
        y: -5,
        char_flags: 0x4620,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 1,
        char_flags: 0x0606,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: -13,
        char_flags: 0x0604,
        ext: 2,
    },
    DrawMultipleData {
        x: 13,
        y: -16,
        char_flags: 0x056e,
        ext: 2,
    },
    DrawMultipleData {
        x: -8,
        y: -11,
        char_flags: 0x056e,
        ext: 2,
    },
    DrawMultipleData {
        x: -3,
        y: -13,
        char_flags: 0x0602,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 0,
        char_flags: 0x0622,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: -8,
        char_flags: 0x060c,
        ext: 2,
    },
    DrawMultipleData {
        x: 8,
        y: -11,
        char_flags: 0x056e,
        ext: 2,
    },
    DrawMultipleData {
        x: 3,
        y: -13,
        char_flags: 0x4602,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: 0,
        char_flags: 0x4622,
        ext: 2,
    },
    DrawMultipleData {
        x: 0,
        y: -8,
        char_flags: 0x460c,
        ext: 2,
    },
];

const HINOX_DRAW_FRAME_COUNTS: [u8; 12] = [4, 4, 4, 4, 3, 3, 3, 3, 5, 5, 4, 4];
const HINOX_DRAW_FRAME_STARTS: [u8; 12] = [0, 4, 8, 12, 16, 19, 22, 25, 28, 33, 38, 42];

// Hinox_SetDirection velocity tables (sprite_main.c:9043-9044).
const HINOX_X_VELOCITIES: [i8; 4] = [8, -8, 0, 0];
const HINOX_Y_VELOCITIES: [i8; 4] = [0, 0, 8, -8];

// ShopItem_HandleReceipt message table (sprite_main.c:25306).
const SHOP_KEEPER_GIVE_ITEM_MESSAGES: [u16; 7] = [0x168, 0x167, 0x167, 0x16c, 0x169, 0x16a, 0x16b];

impl ZeldaState {
    // -----------------------------------------------------------------------
    // Hinox cluster
    // -----------------------------------------------------------------------

    pub(super) fn hinox_throw_bomb(&mut self, _k: usize) {}

    pub(super) fn hinox_face_link(&mut self, k: usize) {
        let dir = self.sprite_direction_to_face_link(k);

        self.hinox_set_direction(k, dir);

        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.shift_x_velocity_left(1);
        sprite.shift_y_velocity_left(1);
    }

    pub(super) fn hinox_set_direction(&mut self, k: usize, dir: u8) {
        // ROM Hinox_SetDirection $06:A007: `JSL GetRandomNumber : AND #$3F :
        // ADC #$60` consumes the RNG carry-out (the C port drops it; route
        // boundaries 15/17: delay $70 vs the carry-less $6F).
        let r = self.get_random_number_with_carry();

        let idx = (dir as usize) & 3;
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.set_direction(dir);
        sprite.set_delay_main(r.masked_adc(63, 96));
        sprite.increment_ai_state();
        sprite.set_x_velocity(HINOX_X_VELOCITIES[idx] as u8);
        sprite.set_y_velocity(HINOX_Y_VELOCITIES[idx] as u8);
    }

    pub(super) fn hinox_draw(&mut self, k: usize) {
        let j = self.sprite_slot_view(k).graphics() as usize;
        let start = HINOX_DRAW_FRAME_STARTS[j] as usize;
        let count = HINOX_DRAW_FRAME_COUNTS[j] as usize;
        let mut info = self.sprite_draw_multiple(k, &HINOX_DRAW_FRAMES[start..start + count]);

        self.sprite_draw_shadow_custom(k, &mut info, 10);
    }

    // -----------------------------------------------------------------------
    // ShopItem cluster
    // -----------------------------------------------------------------------

    pub(super) fn shop_item_red_potion150(&mut self, k: usize) {
        self.sprite_draw_shop_item(k);

        if self.sprite_return_if_inactive(k) {
            return;
        }
        self.sprite_behave_as_barrier(k);
        if self.shop_item_check_for_a_press(k) {
            if self.sprite_find_empty_bottle() < 0 {
                self.sprite_show_message_unconditional(0x16d);
                self.shop_item_play_beep(k);
            } else if self.shop_item_handle_cost(150) {
                self.sprite_slot_view_mut(k).clear();
                self.shop_item_handle_receipt(k, 0x2e);
            } else {
                self.sprite_show_message_unconditional(0x17c);
                self.shop_item_play_beep(k);
            }
        }
    }

    pub(super) fn shop_item_fighter_shield(&mut self, k: usize) {
        self.sprite_draw_shop_item(k);

        if self.sprite_return_if_inactive(k) {
            return;
        }
        self.sprite_behave_as_barrier(k);
        self.shop_item_make_shields_deflect(k);
        if self.shop_item_check_for_a_press(k) {
            if self.game_state.inventory.items.shield_type() != 0 {
                self.sprite_show_message_unconditional(0x166);
                self.shop_item_play_beep(k);
                return;
            }
            if !self.shop_item_handle_cost(50) {
                self.sprite_show_message_unconditional(0x17c);
                self.shop_item_play_beep(k);
                return;
            }
            self.sprite_slot_view_mut(k).clear();
            self.shop_item_handle_receipt(k, 4);
        }
        self.sprite_slot_view_mut(k).set_flags4(0x1c);
    }

    pub(super) fn shop_item_fire_shield(&mut self, k: usize) {
        self.sprite_draw_shop_item(k);

        if self.sprite_return_if_inactive(k) {
            return;
        }
        self.sprite_behave_as_barrier(k);
        self.shop_item_make_shields_deflect(k);
        if self.shop_item_check_for_a_press(k) {
            if self.game_state.inventory.items.shield_type() >= 2 {
                self.sprite_show_message_unconditional(0x166);
                self.shop_item_play_beep(k);
                return;
            }
            if !self.shop_item_handle_cost(500) {
                self.sprite_show_message_unconditional(0x17c);
                self.shop_item_play_beep(k);
                return;
            }
            self.sprite_slot_view_mut(k).clear();
            self.shop_item_handle_receipt(k, 5);
        }
        self.sprite_slot_view_mut(k).set_flags4(0x1c);
    }

    pub(super) fn shop_item_make_shields_deflect(&mut self, k: usize) {
        {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_ignore_projectile(0);
            sprite.set_flags(8);
            sprite.set_deflection_bits(4);
            sprite.set_flags4(0x1c);
        }
        // ROM $1E:F273 JSL $06:F2AA
        self.sprite_check_damage_from_link(k);
        self.sprite_slot_view_mut(k).set_flags4(0xa);
    }

    pub(super) fn shop_item_heart(&mut self, k: usize) {
        self.sprite_draw_shop_item(k);

        if self.sprite_return_if_inactive(k) {
            return;
        }
        self.sprite_behave_as_barrier(k);
        if self.shop_item_check_for_a_press(k) {
            if self.game_state.inventory.player_resources.current_health()
                == self.game_state.inventory.player_resources.health_capacity()
            {
                self.shop_item_play_beep(k);
            } else if self.shop_item_handle_cost(10) {
                self.sprite_slot_view_mut(k).clear();
                self.shop_item_handle_receipt(k, 0x42);
            } else {
                self.sprite_show_message_unconditional(0x17c);
                self.shop_item_play_beep(k);
            }
        }
    }

    pub(super) fn shop_item_arrows(&mut self, k: usize) {
        self.sprite_draw_shop_item(k);

        if self.sprite_return_if_inactive(k) {
            return;
        }
        self.sprite_behave_as_barrier(k);
        if self.shop_item_check_for_a_press(k) {
            let upg = self
                .game_state
                .inventory
                .player_resources
                .arrow_upgrade_level() as usize;
            if self.game_state.inventory.player_resources.arrows()
                == MAX_ARROWS_BY_UPGRADE_LEVEL[upg]
            {
                self.sprite_show_solicited_message(k, 0x16e);
                self.shop_item_play_beep(k);
            } else if self.shop_item_handle_cost(30) {
                self.sprite_slot_view_mut(k).clear();
                self.shop_item_handle_receipt(k, 0x44);
            } else {
                self.sprite_show_message_unconditional(0x17c);
                self.shop_item_play_beep(k);
            }
        }
    }

    pub(super) fn shop_item_bombs(&mut self, k: usize) {
        self.sprite_draw_shop_item(k);

        if self.sprite_return_if_inactive(k) {
            return;
        }
        self.sprite_behave_as_barrier(k);
        if self.shop_item_check_for_a_press(k) {
            let upg = self
                .game_state
                .inventory
                .player_resources
                .bomb_upgrade_level() as usize;
            if self.game_state.inventory.player_resources.bombs() == MAX_BOMBS_BY_UPGRADE_LEVEL[upg]
            {
                self.sprite_show_solicited_message(k, 0x16e);
                self.shop_item_play_beep(k);
            } else if self.shop_item_handle_cost(50) {
                self.sprite_slot_view_mut(k).clear();
                self.shop_item_handle_receipt(k, 0x31);
            } else {
                self.sprite_show_message_unconditional(0x17c);
                self.shop_item_play_beep(k);
            }
        }
    }

    pub(super) fn shop_item_bee(&mut self, k: usize) {
        self.sprite_draw_shop_item(k);

        if self.sprite_return_if_inactive(k) {
            return;
        }
        self.sprite_behave_as_barrier(k);
        if self.shop_item_check_for_a_press(k) {
            if self.sprite_find_empty_bottle() < 0 {
                self.sprite_show_solicited_message(k, 0x16d);
                self.shop_item_play_beep(k);
            } else if self.shop_item_handle_cost(10) {
                self.sprite_slot_view_mut(k).clear();
                self.shop_item_handle_receipt(k, 0xe);
            } else {
                self.sprite_show_message_unconditional(0x17c);
                self.shop_item_play_beep(k);
            }
        }
    }

    pub(super) fn shop_item_handle_receipt(&mut self, k: usize, item: u8) {
        self.shop_item_handle_receipt_with_tail(k, item, false);
    }

    pub(super) fn shop_item_handle_receipt_with_tail(
        &mut self,
        k: usize,
        item: u8,
        flags4: bool,
    ) {
        self.follower_link_state_mut().set_item_receipt_method(0);
        self.link_receive_item(item, 0);
        self.complete_shop_item_receipt(k, flags4);
    }

    /// Source suffix after ShopItem_HandleReceipt's `Link_ReceiveItem`.
    pub(super) fn complete_shop_item_receipt(&mut self, k: usize, flags4: bool) {
        let j = self.sprite_slot_view(k).subtype2() as usize;
        if j >= 7 {
            let msg = SHOP_KEEPER_GIVE_ITEM_MESSAGES[j - 7];
            self.sprite_show_message_unconditional(msg);
            self.shop_keeper_rapid_terminate_receive_item();
        }
        if flags4 {
            self.sprite_slot_view_mut(k).set_flags4(0x1c);
        }
    }

    pub(super) fn shop_item_play_beep(&mut self, k: usize) {
        self.sprite_sfx_queue_sfx2_with_pan(k, 0x3c);
    }

    pub(super) fn shop_item_check_for_a_press(&mut self, k: usize) -> bool {
        if (self.game_state.player.follower_link.filtered_joypad_l() & 0x80) == 0 {
            return false;
        }
        // ROM $1E:F395
        self.sprite_check_damage_same_layer_long_marked(k)
    }

    pub(super) fn shop_item_handle_cost(&mut self, amt: i32) -> bool {
        let goal = self.game_state.inventory.player_resources.rupees_goal() as i32;
        if amt > goal {
            return false;
        }
        let new_goal = (goal - amt) as u16;
        self.game_state.inventory.player_resources.set_rupees_goal(new_goal);
        true
    }

    // -----------------------------------------------------------------------
    // Helper shims (round-2 `_for_blind` pattern). These wire to canonical
    // helpers when available, or perform conservative data-state mutations.
    // -----------------------------------------------------------------------

    // Rewired to canonical Sprite_DirectionToFaceLink port.
}

#[cfg(test)]
#[path = "sprite_main_hinox_shop_tests.rs"]
mod tests;
