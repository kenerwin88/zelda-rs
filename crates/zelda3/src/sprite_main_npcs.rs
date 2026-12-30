//! Ported NPC handlers from sprite_main.c — Bee / Cucco / vendor clusters.

//!
//! Each method preserves a 1:1 mapping to the C source (sprite_main.c lines
//! 1426, 9367..10286, 12877, 13269, 23975..24166). The original C body is
//! reproduced as a comment block immediately above each port so a reviewer
//! can verify behavior line-by-line.
//!
//! Functions whose helper graph reaches outside the currently-ported subset
//! (e.g. full draw/move-Z pipelines, hit-box damage checks, follower spawning
//! chains) are deliberately not ported here. They are listed near the bottom
//! with a one-line skip note so the signature-drift scoreboard tells the truth.

use super::*;
use crate::types::{Point16U, SpriteHitBox};
use crate::zelda_rtl::sprite::{large_sprite, DrawMultipleData, SpriteSpawnInfo};

// kSpriteDistress_X / kSpriteDistress_Y from sprite.c:435/436 — used by
// Sprite_DrawDistress_custom, which Cucco_DrawPANIC calls.
const BEE_SPAWN_INITIAL_DELAYS: [u8; 4] = [64, 64, 255, 255];
const BEE_SPAWN_INITIAL_VELOCITIES: [i8; 8] = [15, 5, -5, -15, 20, 10, -10, -20];
const BEE_RELEASE_VELOCITY_CHOICES: [i8; 8] = [8, 2, -2, -8, 10, 5, -5, -10];
const GOOD_BEE_HEAD_ANIMATION_LIMITS: [u8; 2] = [0x0a, 0x14];
const BOTTLE_MERCHANT_FISH_REWARD_TYPES: [u8; 5] = [0xdb, 0xe0, 0xde, 0xe2, 0xd9];
const BOTTLE_MERCHANT_REWARD_X_VELOCITIES: [i8; 5] = [-6, -3, 0, 4, 7];
const BOTTLE_MERCHANT_REWARD_Y_VELOCITIES: [i8; 5] = [11, 14, 16, 14, 11];
const DAMAGE_FROM_PLAYER_NONZERO_MASK: u8 = 2;
const SRAM_PROGRESS_INDICATOR_3_NPCS: usize = 0x0f3c9;
sprite_frames! {
    const BOTTLE_VENDOR_DRAW_FRAMES: [[DrawMultipleData; 2]; 2] = BottleVendorPose {
        Idle => [large_sprite(0, -7, 0xac), large_sprite(0, 0, 0x88)],
        Glance => [large_sprite(0, -6, 0xac), large_sprite(0, 0, 0xa2)],
    };
}

impl ZeldaState {
    // ----- Bee cluster ---------------------------------------------------

    pub(super) fn sprite_79_bee(&mut self, k: usize) {
        const DORMANT: u8 = 0;
        const FLY: u8 = 1;
        const BOTTLE: u8 = 2;


        match self.sprite_slot_view(k).ai_state() {
            DORMANT => self.bee_dormant_hive(k),
            FLY => self.bee_main(k),
            BOTTLE => self.bee_put_in_bottle(k),
            _ => {}
        }
    }

    pub(super) fn bee_dormant_hive(&mut self, k: usize) {
        if self.sprite_slot_view(k).e() != 0 {
            return;
        }

        self.sprite_slot_view_mut(k).clear();
        for _i in (0..=11).rev() {
            self.spawn_bee_from_hive(k);

        }

    }

    pub(super) fn spawn_bee_from_hive(&mut self, k: usize) {
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(k, 0x79, &mut info);
        if j >= 0 {
            let ju = j as usize;
            self.sprite_set_spawned_coordinates(ju, &info);
            self.initialize_spawned_bee(ju);
        }
    }

    pub(super) fn initialize_spawned_bee(&mut self, k: usize) {
        let delay = BEE_SPAWN_INITIAL_DELAYS[k & 3];
        let x_velocity =
            BEE_SPAWN_INITIAL_VELOCITIES[(self.get_random_number() & 7) as usize] as u8;
        let y_velocity =
            BEE_SPAWN_INITIAL_VELOCITIES[(self.get_random_number() & 7) as usize] as u8;
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.set_ai_state(1);
        sprite.set_delay_main(delay);
        sprite.set_a(delay);
        sprite.set_delay_aux4(96);
        sprite.set_x_velocity(x_velocity);
        sprite.set_y_velocity(y_velocity);
    }

    pub(super) fn release_bee_from_bottle(&mut self, x_value: usize) -> i32 {
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(x_value, 0xb2, &mut info);
        if j >= 0 {
            let ju = j as usize;
            let floor = self.game_state.player.follower_link.lower_level_state();
            self.sprite_slot_view_mut(ju).set_floor(floor);
            self.sprite_set_x(ju, self.game_state.player.follower_link.x().wrapping_add(8));
            self.sprite_set_y(
                ju,
                self.game_state.player.follower_link.y().wrapping_add(16),
            );
            let bottle = self
                .game_state
                .inventory
                .player_resources
                .equipped_bottle_index()
                .wrapping_sub(1) as usize;
            if self.game_state.inventory.items.bottle(bottle) == 8 {
                self.sprite_slot_view_mut(ju).set_head_direction(1);
            }
            self.initialize_spawned_bee(ju);
            let x_velocity =
                BEE_RELEASE_VELOCITY_CHOICES[(self.get_random_number() & 7) as usize] as u8;
            let y_velocity =
                BEE_RELEASE_VELOCITY_CHOICES[(self.get_random_number() & 7) as usize] as u8;
            let mut sprite = self.sprite_slot_view_mut(ju);
            sprite.set_x_velocity(x_velocity);
            sprite.set_y_velocity(y_velocity);
            sprite.set_delay_main(64);
            sprite.set_a(64);
        }
        j
    }

    pub(super) fn bee_main(&mut self, k: usize) {
        self.bee_handle_z(k);
        // ROM $1E:DD48
        self.sprite_draw_single_small(k);
        self.bee_handle_interactions(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        if self.sprite_return_if_recoiling(k) {
            return;
        }
        if self.sprite_slot_view(k).head_direction() != 0 {
            self.sprite_spawn_sparkle_garnish(k);
        }
        self.bee_bzzt(k);
        // ROM $1E:DD61
        self.sprite_move_xy(k);
        let graphics = (((k as u8) ^ self.game_state.frame.frame_counter) >> 1) & 1;
        self.sprite_slot_view_mut(k).set_graphics(graphics);
        if self.sprite_slot_view(k).delay_aux4() == 0 {
            self.sprite_check_damage_to_link(k);
            // ROM $1E:DD75 JSL $06:F2AA
            if (self.sprite_check_damage_from_link(k) & DAMAGE_FROM_PLAYER_NONZERO_MASK)
                != 0
            {
                self.sprite_show_message_unconditional(0xc8);
                self.sprite_slot_view_mut(k).set_ai_state(2);
                return;
            }
        }

        if self.game_state.frame.frame_counter == 0 && self.sprite_slot_view(k).a() != 16 {
            let a = self.sprite_slot_view(k).a().wrapping_sub(8);
            self.sprite_slot_view_mut(k).set_a(a);
        }

        if self.sprite_slot_view(k).delay_main() == 0 {
            let x = self
                .game_state
                .player
                .follower_link
                .x()
                .wrapping_add(u16::from(self.get_random_number() & 3) * 5);
            let y = self
                .game_state
                .player
                .follower_link
                .y()
                .wrapping_add(u16::from(self.get_random_number() & 3) * 5);
            // ROM $1E:DDC9
            let pt = self.sprite_project_speed_towards_location_long_marked(k, x, y, 20);
            let oam_flags = self.sprite_slot_view(k).oam_flags();
            let delay = (k as u8).wrapping_add(self.sprite_slot_view(k).a());
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_y_velocity(pt.y);
            sprite.set_x_velocity(pt.x);
            sprite.set_oam_flags((oam_flags & !0x40) | if (pt.x as i8) < 0 { 0 } else { 0x40 });
            sprite.set_delay_main(delay);
        }
    }

    pub(super) fn bee_handle_z(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).set_z(16);
        if self.sprite_slot_view(k).head_direction() != 0 {
            let palette = (((self.game_state.frame.frame_counter >> 4) & 3).wrapping_add(1)) << 1;
            let oam_flags = self.sprite_slot_view(k).oam_flags();
            self.sprite_slot_view_mut(k)
                .set_oam_flags((oam_flags & 0xf1) | palette);
        }
    }

    pub(super) fn player_bee_hone_in_on_target(&mut self, j: usize, k: usize) {
        let target = self.sprite_slot_view(j);
        if target.sprite_type() != 0x88 && (target.flags() & 2) != 0 {
            return;
        }
        let x = self.sprite_get_x(j);
        let y = self.sprite_get_y(j);
        let cur_x = self.game_state.sprites.workspace.current_sprite_x();
        let cur_y = self.game_state.sprites.workspace.current_sprite_y();
        if cur_x.wrapping_sub(x).wrapping_add(16) >= 24
            || cur_y.wrapping_sub(y).wrapping_sub(8) >= 24
        {
            return;
        }
        if self.sprite_slot_view(j).sprite_type() == 0x75 {
            self.sprite_slot_view_mut(j)
                .set_e((k as u8).wrapping_add(1));
            return;
        }
        self.ancilla_check_damage_to_sprite_preset(j, 1);
        let source = self.sprite_slot_view(k);
        let x_recoil = source.x_velocity().wrapping_shl(1);
        let y_recoil = source.y_velocity().wrapping_shl(1);
        {
            let mut target = self.sprite_slot_view_mut(j);
            target.set_f(15);
            target.set_x_recoil(x_recoil);
            target.set_y_recoil(y_recoil);
        }
        self.sprite_slot_view_mut(k).increment_b();
    }

    pub(super) fn player_bee_find_target(&mut self, k: usize, pt: &mut Point16U) -> bool {
        let mut n: i32 = 16;
        let mut j: usize = (k * 4) & 0xf;
        loop {
            // C `continue` body — evaluate filter; if it passes, return.
            let source = self.sprite_slot_view(k);
            let target = self.sprite_slot_view(j);
            let skip = j == k || target.state() < 9 || target.pause() != 0;
            let inner_skip = if !skip {
                if target.flags2() & 0x80 == 0 {
                    source.floor() != target.floor()
                        || target.flags4() & 0x40 != 0
                        || target.ignore_projectile() != 0
                } else {
                    source.head_direction() == 0 || (target.bump_damage() & 0x40) == 0
                }
            } else {
                true
            };
            if !inner_skip {
                self.player_bee_hone_in_on_target(j, k);
                let r1 = (self.get_random_number() & 3) as u16 * 5;
                let r2 = (self.get_random_number() & 3) as u16 * 5;
                pt.x = self.sprite_get_x(j).wrapping_add(r1);
                pt.y = self.sprite_get_y(j).wrapping_add(r2);
                return true;
            }
            // C `while (j = (j - 1) & 0xf, --n);` — decrement n; loop while n != 0.
            j = j.wrapping_sub(1) & 0xf;
            n -= 1;
            if n == 0 {
                break;
            }
        }
        false
    }

    pub(super) fn bee_handle_interactions(&mut self, k: usize) {
        let dmi = self.game_state.messaging.dialogue_message_index.value();
        if self.game_state.frame.submodule == 2 && (dmi == 0xc8 || dmi == 0xca) {
            self.sprite_slot_view_mut(k).set_delay_aux4(40);
        }
    }

    pub(super) fn sprite_b2_player_bee(&mut self, k: usize) {
        const RELEASE: u8 = 0;
        const FLY: u8 = 1;
        const BOTTLE: u8 = 2;

        match self.sprite_slot_view(k).ai_state() {
            RELEASE => {
                if self.sprite_slot_view(k).e() == 0 {
                    self.sprite_slot_view_mut(k).clear();
                    let or_bottle = self.game_state.inventory.items.bottle(0)
                        | self.game_state.inventory.items.bottle(1)
                        | self.game_state.inventory.items.bottle(2)
                        | self.game_state.inventory.items.bottle(3);
                    if (or_bottle & 8) == 0 {
                        self.gold_bee_spawn_self(k);
                    }
                }
            }
            FLY => {
                self.sprite_slot_view_mut(k).set_ignore_projectile(1);
                self.bee_handle_z(k);
                self.sprite_draw_single_small(k);
                self.bee_handle_interactions(k);
                if self.sprite_return_if_inactive(k) {
                    return;
                }
                self.bee_bzzt(k);
                self.sprite_move_xy(k);
                let graphics = (((k as u8) ^ self.game_state.frame.frame_counter) >> 1) & 1;
                self.sprite_slot_view_mut(k).set_graphics(graphics);
                if self.sprite_slot_view(k).head_direction() != 0 {
                    self.sprite_spawn_sparkle_garnish(k);
                }
                let sprite = self.sprite_slot_view(k);
                let head = (sprite.head_direction() & 1) as usize;
                if sprite.b() >= GOOD_BEE_HEAD_ANIMATION_LIMITS[head] {
                    self.sprite_slot_view_mut(k).set_deflection_bits(64);
                    return;
                }
                if self.sprite_slot_view(k).delay_aux4() != 0 {
                    return;
                }
                if (self.sprite_check_damage_from_link(k)
                    & DAMAGE_FROM_PLAYER_NONZERO_MASK)
                    != 0
                {
                    self.sprite_show_message_unconditional(0xc8);
                    self.sprite_slot_view_mut(k).increment_ai_state();
                    return;
                }
                if (((k as u8) ^ self.game_state.frame.frame_counter) & 3) != 0 {
                    return;
                }
                let mut pt2 = Point16U { x: 0, y: 0 };
                if !self.player_bee_find_target(k, &mut pt2) {
                    pt2.x = self
                        .game_state
                        .player
                        .follower_link
                        .x()
                        .wrapping_add(u16::from(self.get_random_number() & 3) * 5);
                    pt2.y = self
                        .game_state
                        .player
                        .follower_link
                        .y()
                        .wrapping_add(u16::from(self.get_random_number() & 3) * 5);
                }
                if (((k as u8) ^ self.game_state.frame.frame_counter) & 7) != 0 {
                    return;
                }
                let pt = self.sprite_project_speed_towards_location(k, pt2.x, pt2.y, 32);
                let oam_flags = self.sprite_slot_view(k).oam_flags();
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_x_velocity(pt.x);
                sprite.set_y_velocity(pt.y);
                sprite.set_oam_flags((oam_flags & !0x40) | if (pt.x as i8) < 0 { 0 } else { 0x40 });
            }
            BOTTLE => self.bee_put_in_bottle(k),
            _ => {}
        }
    }

    pub(super) fn gold_bee_spawn_self(&mut self, k: usize) {
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(k, 0x79, &mut info);
        if j >= 0 {
            let ju = j as usize;
            self.sprite_set_spawned_coordinates(ju, &info);
            let x_velocity =
                BEE_SPAWN_INITIAL_VELOCITIES[(self.get_random_number() & 7) as usize] as u8;
            let y_velocity =
                BEE_SPAWN_INITIAL_VELOCITIES[(self.get_random_number() & 7) as usize] as u8;
            let mut sprite = self.sprite_slot_view_mut(ju);
            sprite.set_ai_state(1);
            sprite.set_delay_main(64);
            sprite.set_a(64);
            sprite.set_delay_aux4(96);
            sprite.set_head_direction(1);
            sprite.set_x_velocity(x_velocity);
            sprite.set_y_velocity(y_velocity);
        }
    }

    pub(super) fn bee_bzzt(&mut self, k: usize) {
        if (((k as u8) ^ self.game_state.frame.frame_counter) & 31) == 0 {
            self.sprite_sfx_queue_sfx3_with_pan(k, 0x2c);
        }
    }

    pub(super) fn bee_put_in_bottle(&mut self, k: usize) {
        self.bee_handle_interactions(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        if self.multiselect_choice().value() == 0 {
            let j = self.sprite_find_empty_bottle();
            if j >= 0 {
                let value = 7u8.wrapping_add(self.sprite_slot_view(k).head_direction());
                self.game_state.inventory.items.set_bottle(j as usize, value);
                self.hud_refresh_icon();
                self.sprite_slot_view_mut(k).clear();
                return;
            }
            self.sprite_show_message_unconditional(0xca);
        }
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.set_delay_aux4(64);
        sprite.set_ai_state(1);
    }

    pub(super) fn sprite_find_empty_bottle(&self) -> i32 {
        for i in 0..4 {
            if self.game_state.inventory.items.bottle(i) == 2 {
                return i as i32;
            }
        }
        -1
    }

    pub(super) fn sprite_bottle_vendor(&mut self, k: usize) {
        const OFFER_BOTTLE: u8 = 0;
        const CHECK_PURCHASE: u8 = 1;
        const GIVE_BOTTLE: u8 = 2;
        const OFFER_TRADE: u8 = 3;
        const TRADE_BEE_OR_FISH: u8 = 4;

        let draw_state = self.bottle_vendor_draw(k);
        self.sprite_slot_view_mut(k).set_a(draw_state);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        self.bottle_merchant_detect_fish(k);
        self.sprite_behave_as_barrier(k);
        if self.sprite_check_if_link_is_busy() {
            return;
        }
        if self.get_random_number() == 0 {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_delay_main(20);
            sprite.set_pose(BottleVendorPose::Glance);
        } else if self.sprite_slot_view(k).delay_main() == 0 {
            self.sprite_slot_view_mut(k).set_pose(BottleVendorPose::Idle);
        }
        match self.sprite_slot_view(k).ai_state() {
            OFFER_BOTTLE => {
                let sprite = self.sprite_slot_view(k);
                if sprite.a() == 0 && sprite.e() != 0 {
                    self.sprite_slot_view_mut(k).set_ai_state(OFFER_TRADE);
                } else if (self
                    .game_state
                    .inventory
                    .save_progress
                    .progress_indicator_3()
                    & 2)
                    != 0
                {
                    self.sprite_show_solicited_message(k, 0xd4);
                } else if (self.sprite_show_solicited_message(k, 0xd1) & 0x100) != 0 {
                    self.sprite_slot_view_mut(k).set_ai_state(CHECK_PURCHASE);
                }
            }
            CHECK_PURCHASE => {
                if self.multiselect_choice().value() == 0
                    && self.game_state.inventory.player_resources.rupees_goal() >= 100
                {
                    self.sprite_show_message_unconditional(0xd2);
                    self.sprite_slot_view_mut(k).set_ai_state(GIVE_BOTTLE);
                } else {
                    self.sprite_show_message_unconditional(0xd3);
                    self.sprite_slot_view_mut(k).set_ai_state(OFFER_BOTTLE);
                }
            }
            GIVE_BOTTLE => {
                self.follower_link_state_mut().set_item_receipt_method(0);
                self.link_receive_item(0x16, 0);
                self.complete_bottle_vendor_item_receipt(k);
            }
            OFFER_TRADE => {
                if (self.sprite_slot_view(k).e() as i8) >= 0 {
                    self.sprite_show_message_unconditional(0xd5);
                } else {
                    self.sprite_show_message_unconditional(0xd6);
                }
                self.sprite_slot_view_mut(k).set_ai_state(TRADE_BEE_OR_FISH);
            }
            TRADE_BEE_OR_FISH => {
                let j = self.sprite_slot_view(k).e();
                if (j as i8) >= 0 {
                    self.sprite_slot_view_mut(j as usize - 1).clear();
                    self.bottle_merchant_buy_bee(k);
                } else {
                    self.sprite_slot_view_mut((j & 0x0f) as usize).clear();
                    self.bottle_merchant_buy_fish(k);
                }
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_e(0);
                sprite.set_ai_state(OFFER_BOTTLE);
            }
            _ => {}
        }
    }

    /// Source suffix after BottleVendor's synchronous `Link_ReceiveItem` call.
    /// Keeping it as one semantic unit lets the live timing authority suspend
    /// the call without publishing any of these writes early.
    pub(super) fn complete_bottle_vendor_item_receipt(&mut self, k: usize) {
        self.game_state.inventory.save_progress.or_progress_indicator_3(2);
        let rupees = self
            .game_state
            .inventory
            .player_resources
            .rupees_goal()
            .wrapping_sub(100);
        self.game_state.inventory.player_resources.set_rupees_goal(rupees);
        self.sprite_slot_view_mut(k).set_ai_state(0);
    }

    pub(super) fn bottle_vendor_draw(&mut self, k: usize) -> u8 {
        let mut info = self.draw_animation_frame_deferred(k, &BOTTLE_VENDOR_DRAW_FRAMES);
        // ROM $05:EBC2
        self.sprite_draw_shadow_custom(k, &mut info, 10);
        ((info.x | info.y) >> 8) as u8
    }

    pub(super) fn bottle_merchant_detect_fish(&mut self, k: usize) {
        for i in (0..=15usize).rev() {
            let sprite = self.sprite_slot_view(i);
            if sprite.state() != 0 && sprite.sprite_type() == 0xd2 {
                let vendor = self.sprite_slot_view(k);
                let mut hb = SpriteHitBox {
                    r0_xlo: vendor.x_low(),
                    r8_xhi: vendor.x_high(),
                    r1_ylo: vendor.y_low(),
                    r9_yhi: vendor.y_high(),
                    r2: 16,
                    r3: 16,
                    r4_spr_xlo: 0,
                    r10_spr_xhi: 0,
                    r5_spr_ylo: 0,
                    r11_spr_yhi: 0,
                    r6_spr_xsize: 0,
                    r7_spr_ysize: 0,
                };
                self.sprite_setup_hit_box(i, &mut hb);
                if self.check_if_hit_boxes_overlap(&hb) {
                    self.sprite_slot_view_mut(k).set_e(0x80 | i as u8);
                }
                return;
            }
        }
    }

    pub(super) fn bottle_merchant_buy_fish(&mut self, k: usize) {
        self.sprite_sfx_queue_sfx3_with_pan(k, 0x13);
        self.game_state.scratch_counter.set(4);
        loop {
            let i = self.game_state.scratch_counter.value() as usize;
            let mut info = SpriteSpawnInfo::default();
            let j =
                self.sprite_spawn_dynamically(k, BOTTLE_MERCHANT_FISH_REWARD_TYPES[i], &mut info);
            if j < 0 {
                return;
            }
            self.initialize_bottle_merchant_reward(
                j as usize,
                &info,
                BOTTLE_MERCHANT_REWARD_X_VELOCITIES[i],
                BOTTLE_MERCHANT_REWARD_Y_VELOCITIES[i],
            );
            self.game_state.scratch_counter.decrement();
            if (self.game_state.scratch_counter.value() as i8) < 0 {
                break;
            }
        }
    }

    pub(super) fn bottle_merchant_buy_bee(&mut self, k: usize) {
        self.sprite_sfx_queue_sfx3_with_pan(k, 0x13);
        self.game_state.scratch_counter.set(4);
        loop {
            let i = self.game_state.scratch_counter.value() as usize;
            let mut info = SpriteSpawnInfo::default();
            let j = self.sprite_spawn_dynamically(k, 0xdb, &mut info);
            if j >= 0 {
                self.initialize_bottle_merchant_reward(
                    j as usize,
                    &info,
                    BOTTLE_MERCHANT_REWARD_X_VELOCITIES[i],
                    BOTTLE_MERCHANT_REWARD_Y_VELOCITIES[i],
                );
            }
            self.game_state.scratch_counter.decrement();
            if (self.game_state.scratch_counter.value() as i8) < 0 {
                break;
            }
        }
    }

    fn initialize_bottle_merchant_reward(
        &mut self,
        j: usize,
        info: &SpriteSpawnInfo,
        xvel: i8,
        yvel: i8,
    ) {
        self.sprite_set_spawned_coordinates(j, info);
        let mut sprite = self.sprite_slot_view_mut(j);
        sprite.add_x_low(4);
        sprite.set_stunned(0xff);
        sprite.set_x_velocity(xvel as u8);
        sprite.set_y_velocity(yvel as u8);
        sprite.set_z_velocity(32);
        sprite.set_delay_aux4(32);
    }

    // ----- Cucco cluster -------------------------------------------------

    pub(super) fn cucco_draw_panic(&mut self, k: usize) {
        let Some(info) = self.sprite_prep_oam_coord_or_double_ret(k) else {
            return;
        };

        let time = self.game_state.frame.frame_counter;
        self.sprite_draw_distress_custom(info.0, info.1, time);

    }

    // ----- Internal helpers ported to back the above handlers -----------

    // ----- Skipped functions (helpers too complex / not yet ported) -----
    //
    // The following sprite_main.c entries from the Bee / Cucco / vendor
    // cluster are intentionally NOT ported in this file. Each depends on a
    // helper chain that has not yet landed in the Rust port. Reviving them
    // requires porting the listed helper(s) first.
    //
    //   Cucco_Calm                    — needs Sprite_ReturnIfLifted.
    //   Cucco_Flee                    — needs Sprite_ReturnIfLifted,
    //                                   Cucco_DoMovement_XY, Chicken_IncrSubtype2.
    //   Cucco_Carried                 — needs Sprite_MoveZ, Sprite_HalveSpeed_XY,
    //                                   Cucco_DoMovement_XY, Chicken_IncrSubtype2.
    //   Cucco_SummonAvenger           — needs Sprite_SpawnDynamicallyEx,
    //                                   Sprite_ApplySpeedTowardsLink.
    //
    // Note: the Bee state machines are ported above. Draw/damage/garnish
    // edges still use explicit local shims until those shared helpers land.
}

#[cfg(test)]
#[path = "sprite_main_npcs_tests.rs"]
mod tests;
