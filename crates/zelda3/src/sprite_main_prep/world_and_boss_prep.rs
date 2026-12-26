//! Haunted Grove, Digging Game, Shopkeeper, town NPCs, Chain Chomp, Hobo, Rollers, boss/item/Zelda prep.

use super::*;

impl ZeldaState {
    pub(in crate::zelda_rtl) fn sprite_prep_haunted_grove_animal(&mut self, k: usize) {
        let direction = self.sprite_is_right_of_link(k).a;
        self.sprite_slot_view_mut(k).set_direction(direction);
        self.sprite_prep_haunted_grove_ostritch(k);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_haunted_grove_ostritch(&mut self, k: usize) {
        if self.game_state.inventory.items.flute() >= 2 {
            self.sprite_slot_view_mut(k).set_state(0);
        }
        self.sprite_slot_view_mut(k).increment_ignore_projectile();
    }

    pub(in crate::zelda_rtl) fn sprite_prep_whirlpool(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).increment_ignore_projectile();
        self.sprite_slot_view_mut(k).set_a(1);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_bonk_item(&mut self, k: usize) {
        if self.game_state.world.location.is_outdoors() {
            self.sprite_slot_view_mut(k).set_graphics(2);
            return;
        }

        self.sprite_slot_view_mut(k).set_floor(2);
        if self.game_state.world.location.dungeon_room() == 0x0107 {
            if self.game_state.inventory.items.book() != 0 {
                self.sprite_slot_view_mut(k).set_state(0);
            } else {
                self.decode_animated_sprite_tile_variable(0x0e);
            }
        } else {
            let j = self.game_state.sprite_battle.item_drop_counter();
            self.game_state.sprite_battle.increment_item_drop_counter();
            self.sprite_slot_view_mut(k).set_die_action(j);
            if self.game_state.dungeon.savegame_state.savegame_state_bits()
                & SPRITE_PREP_BONK_ITEM_DASH_ITEM_MASK[j as usize]
                != 0
            {
                self.sprite_slot_view_mut(k).set_state(0);
            }
            self.sprite_slot_view_mut(k).increment_graphics();
            self.sprite_slot_view_mut(k).set_oam_flags(8);
            self.sprite_slot_view_mut(k).or_flags3(0x20);
        }
    }

    pub(in crate::zelda_rtl) fn sprite_prep_digging_game_guy_bounce(&mut self, k: usize) {
        if self.game_state.player.follower_link.y() < self.sprite_get_y(k) {
            self.sprite_slot_view_mut(k).set_ai_state(5);
            self.sprite_slot_view_mut(k).subtract_x_low(9);
            self.sprite_slot_view_mut(k).set_graphics(1);
        }
        self.sprite_slot_view_mut(k).increment_ignore_projectile();
    }

    pub(in crate::zelda_rtl) fn sprite_d5_dig_game_guy(&mut self, k: usize) {
        self.digging_game_guy_draw(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        self.sprite_behave_as_barrier(k);
        self.sprite_move_xy(k);
        self.sprite_slot_view_mut(k).set_x_velocity(0);

        match self.sprite_slot_view(k).ai_state() {
            0 => {
                if self.sprite_slot_view(k).y_low().wrapping_add(7)
                    < self.game_state.player.follower_link.y() as u8
                    && self.sprite_direction_to_face_link(k) == 2
                {
                    if self.game_state.sprites.follower_runtime.indicator() == 0 {
                        if self.sprite_show_solicited_message(k, 0x187) & 0x100 != 0 {
                            self.sprite_slot_view_mut(k).increment_ai_state();
                        }
                    } else {
                        self.sprite_show_solicited_message(k, 0x18c);
                    }
                }
            }
            1 => {
                let rupees = self.game_state.inventory.player_resources.rupees_goal();
                if self.multiselect_choice().value() == 0 && rupees >= 80 {
                    self.game_state.inventory.player_resources
                        .set_rupees_goal(rupees.wrapping_sub(80));
                    self.sprite_show_message_unconditional(0x188);
                    self.sprite_slot_view_mut(k).set_ai_state(2);
                    self.sprite_slot_view_mut(k).set_graphics(1);
                    self.sprite_slot_view_mut(k).set_delay_main(80);
                    self.game_state.effects.digging_game_prize.clear_prize_spawned();
                    self.lanmola_segment_motion_mut(1).set_z_offset(0);
                    self.sprite_slot_view_mut(k).set_delay_aux1(5);
                    self.sprite_initialize_secondary_item_minigame(1);
                    self.set_music_control(14);
                } else {
                    self.sprite_show_message_unconditional(0x189);
                    self.sprite_slot_view_mut(k).set_ai_state(0);
                }
            }
            2 => {
                if self.sprite_slot_view(k).delay_main() == 0 {
                    self.sprite_slot_view_mut(k).increment_ai_state();
                    self.sprite_slot_view_mut(k).set_graphics(1);
                } else if self.sprite_slot_view(k).delay_aux1() == 0 {
                    self.sprite_slot_view_mut(k).xor_graphics(3);
                    if self.sprite_slot_view(k).graphics() & 1 != 0 {
                        self.sprite_slot_view_mut(k).set_x_velocity((-16i8) as u8);
                    }
                    self.sprite_slot_view_mut(k).set_delay_aux1(5);
                }
            }
            3 => {
                self.sprite_slot_view_mut(k).increment_ai_state();
                self.set_super_bomb_indicator_counter(0);
                self.set_super_bomb_indicator_timer(30);
            }
            4 => {
                if (self.hud_state().super_bomb_indicator_timer() as i8) > 0
                    || self.game_state.player.follower_link.position_mode_has(1)
                {
                    return;
                }
                self.set_music_control(9);
                self.sprite_slot_view_mut(k).increment_ai_state();
                self.game_state.minigame.clear_is_archer_or_shovel_game();
                self.game_state.messaging.dialogue_message_index.set_value(0x18a);
                self.sprite_show_message_minimal_c();
                self.set_super_bomb_indicator_timer(254);
            }
            5 => {
                self.sprite_show_solicited_message(k, 0x18b);
            }
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn sprite_initialize_secondary_item_minigame(&mut self, what: u8) {
        self.game_state.minigame.set_is_archer_or_shovel_game(what);
        self.link_reset_properties_c();
        for k in (0..=4).rev() {
            match self.ancilla_slot_view(k).ancilla_type() {
                0x30 | 0x31 => self.ancilla_slot_view_mut(k).clear(),
                5 => {
                    self.game_state.minigame.clear_flag_boomerang_in_place();
                    self.ancilla_slot_view_mut(k).clear();
                }
                _ => {}
            }
        }
    }

    pub(in crate::zelda_rtl) fn sprite_prep_thieves_town_grate(&mut self, k: usize) {
        if self.game_state.world.overworld.event_info.event_info(0x58) & 0x20 != 0 {
            self.sprite_slot_view_mut(k).set_state(0);
        }
        self.sprite_slot_view_mut(k).increment_ignore_projectile();
        self.sprite_set_x(k, self.sprite_get_x(k).wrapping_sub(8));
    }

    pub(in crate::zelda_rtl) fn sprite_prep_rupee_pull(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).increment_ignore_projectile();
        self.sprite_set_x(k, self.sprite_get_x(k).wrapping_sub(8));
    }

    pub(in crate::zelda_rtl) fn sprite_prep_shopkeeper(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).increment_ignore_projectile();
        self.sprite_slot_view_mut(k).or_flags2(2);
        self.sprite_slot_view_mut(k).or_oam_flags(12);
        self.sprite_slot_view_mut(k).or_flags3(16);

        let room = self.game_state.world.location.dungeon_room_index();
        let j = SPRITE_PREP_SHOPKEEPER_SHOP_KEEPER_WHERE
            .iter()
            .position(|&candidate| candidate == room)
            .expect("SpritePrep_Shopkeeper room not in kShopKeeperWhere");
        match j {
            0 => {
                self.shop_keeper_spawn_shop_item(k, 0, 7);
                self.shop_keeper_spawn_shop_item(k, 1, 8);
                self.shop_keeper_spawn_shop_item(k, 2, 12);
            }
            1 => {
                self.shop_keeper_spawn_shop_item(k, 0, 9);
                self.shop_keeper_spawn_shop_item(k, 1, 13);
                self.shop_keeper_spawn_shop_item(k, 2, 11);
            }
            2 => {
                self.sprite_slot_view_mut(k).set_subtype2(4);
                self.game_state.minigame.set_credits(0xff);
            }
            3 => {
                self.sprite_slot_view_mut(k).set_subtype2(1);
                self.sprite_slot_view_mut(k).set_graphics(1);
                self.game_state.minigame.set_credits(0xff);
            }
            4 => {
                self.sprite_slot_view_mut(k).set_subtype2(3);
                self.game_state.minigame.set_credits(0xff);
            }
            5 | 7 | 8 => {
                self.shop_keeper_spawn_shop_item(k, 0, 7);
                self.shop_keeper_spawn_shop_item(k, 1, 10);
                self.shop_keeper_spawn_shop_item(k, 2, 12);
            }
            6 | 9 | 12 => self.sprite_slot_view_mut(k).set_subtype2(2),
            10 => self.sprite_slot_view_mut(k).set_subtype2(5),
            11 => self.sprite_slot_view_mut(k).set_subtype2(6),
            _ => unreachable!(),
        }
    }

    pub(in crate::zelda_rtl) fn shop_keeper_spawn_shop_item(&mut self, k: usize, pos: usize, what: u8) {
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically_ex(k, 0xbb, &mut info, 12);
        assert!(j >= 0);
        let j = j as usize;
        self.sprite_slot_view_mut(j).set_ignore_projectile(what);
        self.sprite_slot_view_mut(j).set_subtype2(what);
        self.sprite_set_x(
            j,
            info.r0_x
                .wrapping_add(SHOP_KEEPER_SPAWN_SHOP_ITEM_SHOP_KEEPER_ITEM_X[pos] as u16),
        );
        self.sprite_set_y(j, info.r2_y.wrapping_add(0x27));
        self.sprite_slot_view_mut(j).or_flags2(4);
    }

    pub(in crate::zelda_rtl) fn shop_keeper_rapid_terminate_receive_item(&mut self) {
        for i in (0..=4).rev() {
            if self.ancilla_slot_view(i).ancilla_type() == 0x22 {
                let value = 1;
                self.ancilla_slot_view_mut(i).set_aux_timer(value);
            }
        }
    }

    /// ROM: `Sprite_SpawnBatCrashCutscene`
    pub(in crate::zelda_rtl) fn sprite_spawn_bat_crash_cutscene(&mut self) {
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(0, 0x37, &mut info);
        if j >= 0 {
            let j = j as usize;
            self.sprite_slot_view_mut(j).set_y_velocity(0);
            self.sprite_slot_view_mut(j).set_b(0);
            self.sprite_slot_view_mut(j).set_direction(0);
            self.sprite_slot_view_mut(j).set_floor(0);
            self.sprite_slot_view_mut(j).set_subtype2(1);
            self.sprite_slot_view_mut(j).set_flags2(1);
            self.sprite_slot_view_mut(j).set_flags3(1);
            self.sprite_slot_view_mut(j).set_oam_flags(1);
            self.sprite_slot_view_mut(j).set_x_low(204);
            self.sprite_slot_view_mut(j).set_x_high(7);
            self.sprite_slot_view_mut(j).set_y_low(50);
            self.sprite_slot_view_mut(j).set_y_high(6);
            self.sprite_slot_view_mut(j).set_deflection_bits(128);
        }
    }

    pub(in crate::zelda_rtl) fn sprite_prep_storyteller(&mut self, k: usize) {
        let mut r = SPRITE_PREP_STORYTELLER_ROOMS
            .iter()
            .position(|&room| room == self.game_state.world.location.dungeon_room_index())
            .map_or(0xff, |idx| idx as u8);
        if r == 0 && self.sprite_slot_view(k).x_high() & 1 != 0 {
            r = 1;
        }
        self.sprite_slot_view_mut(k).set_subtype2(r);
        self.sprite_slot_view_mut(k).increment_ignore_projectile();
    }

    pub(in crate::zelda_rtl) fn sprite_prep_adults(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).increment_ignore_projectile();
        let dungeon_room = self.game_state.world.location.dungeon_room_index();
        let subtype2 = SPRITE_PREP_ADULTS_HUMAN_MULTI_TYPES
            .iter()
            .position(|&room| room == dungeon_room)
            .map_or(0xff, |idx| idx as u8);
        self.sprite_slot_view_mut(k).set_subtype2(subtype2);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_sage(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).increment_ignore_projectile();
        if self.game_state.world.location.dungeon_room_index() == 10 {
            self.sprite_slot_view_mut(k).increment_subtype2();
            self.sprite_slot_view_mut(k).set_oam_flags(11);
        }
    }

    pub(in crate::zelda_rtl) fn sprite_prep_kiki(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).increment_ignore_projectile();
        let screen = self.game_state.world.location.overworld_screen_index() as usize;
        if self
            .game_state
            .world
            .overworld
            .event_info
            .event_info(screen)
            & 0x20
            != 0
        {
            self.sprite_slot_view_mut(k).set_state(0);
        }
    }

    pub(in crate::zelda_rtl) fn sprite_prep_locksmith(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).increment_ignore_projectile();
        if self.game_state.sprites.follower_runtime.indicator() == 9 {
            self.sprite_slot_view_mut(k).set_state(0);
            return;
        }
        if self.game_state.sprites.follower_runtime.indicator() == 12 {
            self.sprite_slot_view_mut(k).set_ai_state(2);
        }
        if self
            .game_state
            .inventory
            .save_progress
            .progress_indicator_3()
            & 0x10
            != 0
        {
            self.sprite_slot_view_mut(k).set_ai_state(4);
        }
    }

    pub(in crate::zelda_rtl) fn sprite_prep_sick_kid(&mut self, k: usize) {
        if self.game_state.inventory.items.bug_net() != 0 {
            self.sprite_slot_view_mut(k).set_ai_state(3);
        }
        self.sprite_slot_view_mut(k).increment_ignore_projectile();
    }

    pub(in crate::zelda_rtl) fn sprite_prep_tektite(&mut self, k: usize) {
        let j = ((self.sprite_slot_view(k).x_low() >> 4) & 1) as usize;
        self.sprite_slot_view_mut(k).set_a(j as u8);
        self.sprite_slot_view_mut(k)
            .set_oam_flags(SPRITE_PREP_TEKTITE_OAM_FLAGS[j]);
        self.sprite_slot_view_mut(k)
            .set_health(SPRITE_PREP_TEKTITE_HEALTH_VALUES[j]);
        self.sprite_slot_view_mut(k)
            .set_bump_damage(SPRITE_PREP_TEKTITE_BUMP_DAMAGE_VALUES[j]);
        self.sprite_apply_speed_towards_link(k, 16);
        self.sprite_slot_view_mut(k).set_z_velocity(32);
        self.sprite_slot_view_mut(k).increment_ai_state();
    }

    pub(in crate::zelda_rtl) fn sprite_prep_chainchomp_bounce(&mut self, k: usize) {
        let mut i = k * 8;
        let cur_x = self.game_state.sprites.workspace.current_sprite_x();
        let cur_y = self.game_state.sprites.workspace.current_sprite_y();
        for _ in (0..=5).rev() {
            self.game_state.sprites.chain_chomp_history.set_x(i, cur_x);
            self.game_state.sprites.chain_chomp_history.set_y(i, cur_y);
            i += 1;
        }
        let x_low = self.sprite_slot_view(k).x_low();
        let x_high = self.sprite_slot_view(k).x_high();
        let y_low = self.sprite_slot_view(k).y_low();
        let y_high = self.sprite_slot_view(k).y_high();
        self.sprite_slot_view_mut(k).set_a(x_low);
        self.sprite_slot_view_mut(k).set_b(x_high);
        self.sprite_slot_view_mut(k).set_c(y_low);
        self.sprite_slot_view_mut(k).set_g(y_high);
    }

    pub(in crate::zelda_rtl) fn chain_chomp_move_chain(&mut self, k: usize) {
        let x = u16::from(self.sprite_slot_view(k).a())
            | (u16::from(self.sprite_slot_view(k).b()) << 8);
        let y = u16::from(self.sprite_slot_view(k).c())
            | (u16::from(self.sprite_slot_view(k).g()) << 8);
        let mut pos = k * 8;
        let x2 = self
            .game_state
            .sprites
            .chain_chomp_history
            .x(pos)
            .wrapping_sub(x);
        let y2 = self
            .game_state
            .sprites
            .chain_chomp_history
            .y(pos)
            .wrapping_sub(y);
        pos += 1;

        for _ in (0..=5).rev() {
            let mul = CHAIN_CHOMP_MOVE_CHAIN_MULS[(pos & 7) - 1];
            let x3 = x.wrapping_add_signed(chain_chomp_one_mult_prep(x2 as u8, mul) as i16);
            let y3 = y.wrapping_add_signed(chain_chomp_one_mult_prep(y2 as u8, mul) as i16);

            let old_x = self.game_state.sprites.chain_chomp_history.x(pos);
            let dx = old_x.wrapping_sub(x3);
            if dx != 0 {
                let new_x = if sign16(dx) {
                    old_x.wrapping_add(1)
                } else {
                    old_x.wrapping_sub(1)
                };
                self.game_state.sprites.chain_chomp_history.set_x(pos, new_x);
            }

            let old_y = self.game_state.sprites.chain_chomp_history.y(pos);
            let dy = old_y.wrapping_sub(y3);
            if dy != 0 {
                let new_y = if sign16(dy) {
                    old_y.wrapping_add(1)
                } else {
                    old_y.wrapping_sub(1)
                };
                self.game_state.sprites.chain_chomp_history.set_y(pos, new_y);
            }

            pos += 1;
        }
    }

    pub(in crate::zelda_rtl) fn chain_chomp_handle_leash(&mut self, k: usize) {
        let mut pos = k * 8;
        let cur_x = self.game_state.sprites.workspace.current_sprite_x();
        let cur_y = self.game_state.sprites.workspace.current_sprite_y();
        self.game_state.sprites.chain_chomp_history.set_x(pos, cur_x);
        self.game_state.sprites.chain_chomp_history.set_y(pos, cur_y);

        for _ in 0..6 {
            let x = self.game_state.sprites.chain_chomp_history.x(pos);
            let next_x = self.game_state.sprites.chain_chomp_history.x(pos + 1);
            let dx = x.wrapping_sub(next_x);
            if !sign16(dx.wrapping_sub(8)) {
                self.game_state.sprites.chain_chomp_history
                    .set_x(pos + 1, x.wrapping_sub(8));
            } else if sign16(dx.wrapping_add(8)) {
                self.game_state.sprites.chain_chomp_history
                    .set_x(pos + 1, x.wrapping_add(8));
            }

            let y = self.game_state.sprites.chain_chomp_history.y(pos);
            let next_y = self.game_state.sprites.chain_chomp_history.y(pos + 1);
            let dy = y.wrapping_sub(next_y);
            if !sign16(dy.wrapping_sub(8)) {
                self.game_state.sprites.chain_chomp_history
                    .set_y(pos + 1, y.wrapping_sub(8));
            } else if sign16(dy.wrapping_add(8)) {
                self.game_state.sprites.chain_chomp_history
                    .set_y(pos + 1, y.wrapping_add(8));
            }

            pos += 1;
        }
    }

    pub(in crate::zelda_rtl) fn sprite_prep_big_fairy(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).set_z(24);
        self.sprite_prep_move_down_8px_right8px(k);
        self.sprite_slot_view_mut(k).increment_ignore_projectile();
    }

    pub(in crate::zelda_rtl) fn sprite_prep_mrs_sahasrahla(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).add_y_low(8);
        self.sprite_prep_magic_bat(k);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_magic_bat(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).add_x_low(8);
        self.sprite_slot_view_mut(k).increment_ignore_projectile();
    }

    pub(in crate::zelda_rtl) fn sprite_prep_fortune_teller(&mut self, k: usize) {
        self.sprite_prep_incr_xy_low8(k);
        self.sprite_slot_view_mut(k).increment_ignore_projectile();
    }

    pub(in crate::zelda_rtl) fn sprite_prep_fairy_pond(&mut self, k: usize) {
        let j = ((self.sprite_slot_view(k).x_low() >> 4) & 1) as usize;
        self.sprite_slot_view_mut(k).set_a(j as u8);
        self.sprite_slot_view_mut(k)
            .set_oam_flags(SPRITE_PREP_FAIRY_POND_OAM_FLAGS[j]);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_hobo(&mut self, k: usize) {
        for _ in 1..=15 {
            self.sprite_prep_hobo_spawn_smoke(k);
        }
        for i in (1..=15).rev() {
            if self.sprite_slot_view(i).sprite_type() == 0x2b {
                self.sprite_slot_view_mut(i).set_state(0);
            }
        }
        self.sprite_prep_hobo_spawn_fire(k);
        if self
            .game_state
            .inventory
            .save_progress
            .progress_indicator_3()
            & 1
            != 0
        {
            self.sprite_slot_view_mut(0).set_ai_state(3);
        }
        self.sprite_slot_view_mut(0).set_ignore_projectile(1);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_hobo_spawn_smoke(&mut self, k: usize) {
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(k, 0x2b, &mut info);
        if j >= 0 {
            let j = j as usize;
            self.sprite_set_spawned_coordinates(j, &info);
            self.sprite_slot_view_mut(j).set_subtype2(0);
            self.sprite_slot_view_mut(j).set_ignore_projectile(0);
        }
    }

    pub(in crate::zelda_rtl) fn sprite_prep_hobo_spawn_fire(&mut self, k: usize) {
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(k, 0x2b, &mut info);
        if j >= 0 {
            let j = j as usize;
            self.sprite_set_x(j, 0x0194);
            self.sprite_set_y(j, 0x003f);
            self.sprite_slot_view_mut(j).set_subtype2(2);
            self.sprite_slot_view_mut(j).set_ignore_projectile(2);
            self.sprite_slot_view_mut(j).set_flags2(0);
            self.sprite_slot_view_mut(j).masked_or_oam_flags(!0x0e, 2);
        }
    }

    pub(in crate::zelda_rtl) fn hobo_spawn_bubble(&mut self, k: usize) -> i32 {
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(k, 0x2b, &mut info);
        if j >= 0 {
            let j_usize = j as usize;
            self.sprite_set_spawned_coordinates(j_usize, &info);
            self.sprite_slot_view_mut(j_usize).set_subtype2(1);
            self.sprite_slot_view_mut(j_usize).set_z_velocity(2);
            self.sprite_slot_view_mut(j_usize).set_delay_main(96);
            self.sprite_slot_view_mut(j_usize).set_delay_aux1(48);
            self.sprite_slot_view_mut(j_usize).set_ignore_projectile(48);
            self.sprite_slot_view_mut(j_usize).set_flags2(0);
        }
        j
    }

    pub(in crate::zelda_rtl) fn hobo_spawn_smoke(&mut self, k: usize) {
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(k, 0x2b, &mut info);
        if j >= 0 {
            let j = j as usize;
            self.sprite_set_spawned_coordinates(j, &info);
            self.sprite_set_y(j, info.r2_y.wrapping_sub(4));
            self.sprite_slot_view_mut(j).set_subtype2(3);
            self.sprite_slot_view_mut(j).set_z_velocity(7);
            self.sprite_slot_view_mut(j).set_delay_main(96);
            self.sprite_slot_view_mut(j).set_ignore_projectile(96);
            self.sprite_slot_view_mut(j).set_flags2(0);
        }
    }

    pub(in crate::zelda_rtl) fn sprite_prep_master_sword(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).add_x_low(6);
        self.sprite_slot_view_mut(k).add_y_low(6);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_roller_horizontal_right_first(&mut self, k: usize) {
        let ai_state = (!self.sprite_slot_view(k).x_low() & 16) >> 4;
        self.sprite_slot_view_mut(k).set_ai_state(ai_state);
        if self.sprite_slot_view(k).ai_state() != 0 {
            self.sprite_slot_view_mut(k).increment_flags4();
        }
        self.sprite_slot_view_mut(k).set_direction(0);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_roller_left_right(&mut self, k: usize) {
        let ai_state = (!self.sprite_slot_view(k).x_low() & 16) >> 4;
        self.sprite_slot_view_mut(k).set_ai_state(ai_state);
        if self.sprite_slot_view(k).ai_state() != 0 {
            self.sprite_slot_view_mut(k).increment_flags4();
        }
        self.sprite_slot_view_mut(k).set_direction(1);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_roller_vertical_down_first(&mut self, k: usize) {
        let ai_state = (self.sprite_slot_view(k).y_low() & 16) >> 4;
        self.sprite_slot_view_mut(k).set_ai_state(ai_state);
        if self.sprite_slot_view(k).ai_state() != 0 {
            self.sprite_slot_view_mut(k).increment_flags4();
        }
        self.sprite_slot_view_mut(k).set_direction(2);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_roller_up_down(&mut self, k: usize) {
        let ai_state = (self.sprite_slot_view(k).y_low() & 16) >> 4;
        self.sprite_slot_view_mut(k).set_ai_state(ai_state);
        if self.sprite_slot_view(k).ai_state() != 0 {
            self.sprite_slot_view_mut(k).increment_flags4();
        }
        self.sprite_slot_view_mut(k).set_direction(3);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_kodongo(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).add_x_low(4);
        self.sprite_set_y(k, self.sprite_get_y(k).wrapping_sub(5));
        self.sprite_slot_view_mut(k).decrement_subtype();
    }

    pub(in crate::zelda_rtl) fn sprite_prep_spark(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).decrement_subtype();
    }

    pub(in crate::zelda_rtl) fn sprite_prep_lost_woods_bird(&mut self, k: usize) {
        let z_velocity = (self.get_random_number() & 0x1f).wrapping_sub(0x10);
        self.sprite_slot_view_mut(k).set_z_velocity(z_velocity);
        self.sprite_slot_view_mut(k).set_z(64);
        self.sprite_prep_lost_woods_squirrel(k);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_lost_woods_squirrel(&mut self, k: usize) {
        let x_velocity = if self.sprite_is_right_of_link(k).a != 0 {
            (-16i8) as u8
        } else {
            16
        };
        self.sprite_slot_view_mut(k).set_x_velocity(x_velocity);
        let y_vel = if sign8(self.overworld_vertical_scroll_delta_low()) {
            4
        } else {
            (-4i8) as u8
        };
        self.sprite_slot_view_mut(k).set_y_velocity(y_vel);
        self.sprite_slot_view_mut(k).set_ignore_projectile(y_vel);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_antifairy(&mut self, k: usize) {
        let idx = ((self.sprite_slot_view(k).x_low() >> 4) & 1) as usize;
        self.sprite_slot_view_mut(k)
            .set_x_velocity(SPRITE_PREP_ANTIFAIRY_X_VELOCITIES[idx] as u8);
        self.sprite_slot_view_mut(k).set_y_velocity((-16i8) as u8);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_antifairy_circle(&mut self, k: usize) {
        self.sprite_set_x(k, self.sprite_get_x(k).wrapping_sub(10));
        self.sprite_slot_view_mut(k).set_y_velocity((-18i8) as u8);
        self.sprite_slot_view_mut(k).set_x_velocity(0);
        self.sprite_slot_view_mut(k).set_a(0);
        self.sprite_slot_view_mut(k).set_b(0);
        self.game_state.scratch_counter.set(2);
        loop {
            let i = self.game_state.scratch_counter.value() as usize;
            let mut info = SpriteSpawnInfo::default();
            let j = self.sprite_spawn_dynamically(k, 0x82, &mut info);
            if j >= 0 {
                let j = j as usize;
                self.sprite_set_x(
                    j,
                    info.r0_x
                        .wrapping_add(SPRITE_PREP_ANTIFAIRY_CIRCLE_X_OFFSETS[i] as u16),
                );
                self.sprite_set_y(
                    j,
                    info.r2_y
                        .wrapping_add(SPRITE_PREP_ANTIFAIRY_CIRCLE_Y_OFFSETS[i] as u16),
                );
                self.sprite_slot_view_mut(j)
                    .set_x_velocity(SPRITE_PREP_ANTIFAIRY_CIRCLE_X_VELOCITIES[i] as u8);
                self.sprite_slot_view_mut(j)
                    .set_y_velocity(SPRITE_PREP_ANTIFAIRY_CIRCLE_Y_VELOCITIES[i] as u8);
                self.sprite_slot_view_mut(j)
                    .set_a(SPRITE_PREP_ANTIFAIRY_CIRCLE_ATTRS[i]);
                self.sprite_slot_view_mut(j)
                    .set_b(SPRITE_PREP_ANTIFAIRY_CIRCLE_B[i]);
            }
            self.game_state.scratch_counter.decrement();
            if sign8(self.game_state.scratch_counter.value()) {
                break;
            }
        }
    }

    pub(in crate::zelda_rtl) fn sprite_prep_king_zora(&mut self, k: usize) {
        if self.game_state.inventory.items.flippers() != 0 {
            self.sprite_slot_view_mut(k).set_state(0);
        } else {
            self.sprite_slot_view_mut(k).increment_ignore_projectile();
        }
    }

    pub(in crate::zelda_rtl) fn sprite_prep_do_nothing_d(&mut self, _k: usize) {}

    pub(in crate::zelda_rtl) fn sprite_prep_octorok(&mut self, k: usize) {
        let j = self.game_state.world.region.dark_world_region_index() as usize;
        self.sprite_slot_view_mut(k)
            .set_health(SPRITE_PREP_OCTOROK_HEALTH_VALUES[j]);
        self.sprite_slot_view_mut(k)
            .set_bump_damage(SPRITE_PREP_OCTOROK_BUMP_DAMAGE_VALUES[j]);
        let delay_main = self.get_random_number() & 127;
        self.sprite_slot_view_mut(k).set_delay_main(delay_main);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_swimming_zora(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).set_delay_main(64);
        self.sprite_prep_geldman(k);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_geldman(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).add_x_low(8);
        self.sprite_prep_kyameron(k);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_kyameron(&mut self, k: usize) {
        let x_low = self.sprite_slot_view(k).x_low();
        let x_high = self.sprite_slot_view(k).x_high();
        let y_low = self.sprite_slot_view(k).y_low();
        let y_high = self.sprite_slot_view(k).y_high();
        self.sprite_slot_view_mut(k).set_a(x_low);
        self.sprite_slot_view_mut(k).set_b(x_high);
        self.sprite_slot_view_mut(k).set_c(y_low);
        self.sprite_slot_view_mut(k).set_head_direction(y_high);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_walking_zora(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).set_delay_main(96);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_talking_tree(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).increment_ignore_projectile();
        let x = self.sprite_get_x(k).wrapping_sub(8);
        self.sprite_set_x(k, x);
        self.sprite_prep_talking_tree_spawn_eyeball(k, 0);
        self.sprite_prep_talking_tree_spawn_eyeball(k, 1);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_talking_tree_spawn_eyeball(&mut self, k: usize, dir: usize) {
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(k, 0x25, &mut info);
        if j >= 0 {
            let j = j as usize;
            self.sprite_slot_view_mut(j).set_head_direction(dir as u8);
            let x = info.r0_x.wrapping_add(
                SPRITE_PREP_TALKING_TREE_SPAWN_EYEBALL_TALKING_TREE_SPAWN_X[dir] as u16,
            );
            let y = info.r2_y.wrapping_sub(11);
            self.sprite_set_x(j, x);
            self.sprite_set_y(j, y);
            self.sprite_slot_view_mut(j).set_a(x as u8);
            self.sprite_slot_view_mut(j).set_b((x >> 8) as u8);
            self.sprite_slot_view_mut(j).set_c(y as u8);
            self.sprite_slot_view_mut(j).set_e((y >> 8) as u8);
            self.sprite_slot_view_mut(j).set_subtype2(1);
        }
    }

    pub(in crate::zelda_rtl) fn sprite_prep_swamola(&mut self, k: usize) {
        self.sprite_prep_swamola_initialize_segments(k);
        self.sprite_prep_kyameron(k);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_swamola_initialize_segments(&mut self, k: usize) {
        let mut j = if self
            .game_state
            .enhanced_features
            .has(FEATURE_MISC_BUG_FIXES_PREP)
        {
            k * 32
        } else {
            SPRITE_PREP_SWAMOLA_INITIALIZE_SEGMENTS_BUGGY_SWAMOLA_LOOKUP[k]
        };
        let x = self.sprite_slot_view(k).x();
        let y = self.sprite_slot_view(k).y();
        for _ in 0..32 {
            self.swamola_history_mut(j).set_position(x, y);
            j += 1;
        }
    }

    pub(in crate::zelda_rtl) fn sprite_prep_flute_kid(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).increment_ignore_projectile();
        let subtype2 = (self.game_state.inventory.save_progress.dark_world_state() >> 6) & 1;
        self.sprite_slot_view_mut(k).set_subtype2(subtype2);
        let flute = self.game_state.inventory.items.flute();
        if self.sprite_slot_view(k).subtype2() != 0 {
            if self
                .game_state
                .inventory
                .save_progress
                .progress_indicator_3()
                & 8
                != 0
                || flute > 2
            {
                self.sprite_slot_view_mut(k).set_graphics(3);
                self.sprite_slot_view_mut(k).set_ai_state(5);
            } else if flute == 2 {
                self.sprite_slot_view_mut(k).set_graphics(1);
            }
            self.sprite_slot_view_mut(k).add_x_low(8);
            self.sprite_slot_view_mut(k).subtract_y_low(8);
        } else if flute >= 2 {
            self.sprite_slot_view_mut(k).set_state(0);
        } else {
            self.sprite_slot_view_mut(k).add_x_low(7);
        }
    }

    pub(in crate::zelda_rtl) fn sprite_prep_move_down_8px(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).add_y_low(8);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_zazakku(&mut self, _k: usize) {}

    pub(in crate::zelda_rtl) fn sprite_prep_pedestal_plaque(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).increment_ignore_projectile();
        if self.game_state.world.location.overworld_screen_index() == 48 {
            self.sprite_slot_view_mut(k).add_x_low(7);
        }
    }

    pub(in crate::zelda_rtl) fn sprite_prep_stalfos(&mut self, k: usize) {
        let subtype = self.sprite_slot_view(k).x_low() & 16;
        self.sprite_slot_view_mut(k).set_subtype(subtype);
        if self.sprite_slot_view(k).subtype() != 0 {
            self.sprite_slot_view_mut(k).set_oam_flags(7);
        }
    }

    pub(in crate::zelda_rtl) fn sprite_prep_moldorm(&mut self, k: usize) {
        if self.sprite_return_if_boss_finished(k) {
            return;
        }
        self.sprite_slot_view_mut(k).increment_ignore_projectile();
        self.sprite_initialized_segmented(k);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_lanmolas(&mut self, k: usize) {
        if self.sprite_return_if_boss_finished(k) {
            return;
        }
        self.sprite_slot_view_mut(k)
            .set_delay_main(SPRITE_PREP_LANMOLAS_INIT_DELAY[k]);
        self.sprite_slot_view_mut(k).set_z(0xff);
        for i in 0..64 {
            self.lanmola_segment_motion_mut(k * 0x40 + i)
                .set_z_offset(0xff);
        }
        let value = 7;
        self.garnish_slot_view_mut(k).set_y_low(value);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_bumper(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).increment_ignore_projectile();
        self.sprite_prep_move_down_8px_right8px(k);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_move_down_8px_right8px(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).add_x_low(8);
        self.sprite_slot_view_mut(k).add_y_low(8);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_hardhat_beetle(&mut self, k: usize) {
        let j = usize::from((self.sprite_slot_view(k).x_low() & 0x10) != 0);

        self.sprite_slot_view_mut(k)
            .set_oam_flags(SPRITE_PREP_HARDHAT_BEETLE_OAM_FLAGS[j]);
        self.sprite_slot_view_mut(k)
            .set_health(SPRITE_PREP_HARDHAT_BEETLE_HEALTH_VALUES[j]);
        self.sprite_slot_view_mut(k)
            .set_a(SPRITE_PREP_HARDHAT_BEETLE_ATTRS[j]);
        self.sprite_slot_view_mut(k)
            .set_ai_state(SPRITE_PREP_HARDHAT_BEETLE_STATE[j]);
        self.sprite_slot_view_mut(k)
            .set_flags5(SPRITE_PREP_HARDHAT_BEETLE_FLAGS5_VALUES[j]);
        self.sprite_slot_view_mut(k)
            .set_bump_damage(SPRITE_PREP_HARDHAT_BEETLE_BUMP_DAMAGE_VALUES[j]);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_mini_helmasaur(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).set_a(16);
        self.sprite_slot_view_mut(k).set_ai_state(1);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_fairy(&mut self, k: usize) {
        let a = self.get_random_number() & 1;
        self.sprite_slot_view_mut(k).set_a(a);
        self.sprite_slot_view_mut(k).set_direction(a ^ 1);
        self.sprite_prep_absorbable(k);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_falling_ice(&mut self, k: usize) {
        if self.sprite_return_if_boss_finished(k) {
            return;
        }
        self.sprite_slot_view_mut(k).increment_ignore_projectile();
    }

    pub(in crate::zelda_rtl) fn sprite_prep_armos_knight(&mut self, k: usize) {
        if self.sprite_return_if_boss_finished(k) {
            return;
        }
        self.sprite_slot_view_mut(k).set_delay_main(255);
        self.sprite_workspace_mut().increment_prep_shared_counter();
        self.sprite_prep_move_down_8px_right8px(k);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_desert_statue(&mut self, k: usize) {
        let limit_instance = self.game_state.sprites.system.limit_instance();
        self.sprite_slot_view_mut(k).set_a(limit_instance);
        self.sprite_system_mut().increment_limit_instance();
        self.sprite_prep_move_down_8px_right8px(k);
        let x_low = self.sprite_slot_view(k).x_low();
        let direction = if x_low < 0x30 {
            1
        } else if x_low < 0xe0 {
            3
        } else {
            2
        };
        self.sprite_slot_view_mut(k).set_direction(direction);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_big_spike(&mut self, k: usize) {
        self.sprite_prep_move_down_8px_right8px(k);
        self.sprite_prep_kyameron(k);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_crystal_switch(&mut self, k: usize) {
        let oam_flags = SPRITE_PREP_CRYSTAL_SWITCH_CRYSTAL_SWITCH_PAL[(self
            .game_state
            .dungeon
            .environment
            .orange_blue_barrier_state()
            & 1) as usize];
        self.sprite_slot_view_mut(k).or_oam_flags(oam_flags);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_kholdstare_shell(&mut self, k: usize) {
        if self.sprite_return_if_boss_finished(k) {
            return;
        }
        self.sprite_slot_view_mut(k).set_delay_aux1(192);
        self.sprite_prep_move_down_8px_right8px(k);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_kholdstare(&mut self, k: usize) {
        if self.sprite_return_if_boss_finished(k) {
            return;
        }
        self.sprite_slot_view_mut(k).set_ai_state(3);
        self.sprite_prep_ignore_projectiles(k);
        self.sprite_prep_move_down_8px_right8px(k);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_agahnim(&mut self, k: usize) {
        if self.sprite_return_if_boss_finished(k) {
            return;
        }
        self.sprite_slot_view_mut(k).set_graphics(0);
        self.sprite_slot_view_mut(k).set_direction(3);
        self.sprite_prep_move_down_8px_right8px(k);
        let oam_flags = SPRITE_PREP_AGAHNIM_OAM_FLAGS
            [self.game_state.world.region.dark_world_region_index() as usize];
        self.sprite_slot_view_mut(k).set_oam_flags(oam_flags);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_trinexx(&mut self, k: usize) {
        if self.sprite_return_if_boss_finished(k) {
            return;
        }
        self.trinexx_components_initialize(k);
        for i in (0..=15).rev() {
            self.alt_sprite_slot_mut(i).clear_state();
        }
    }

    pub(in crate::zelda_rtl) fn trinexx_components_initialize(&mut self, k: usize) {
        match self.sprite_slot_view(k).sprite_type() {
            0xcb => {
                self.sprite_slot_view_mut(k).add_x_low(8);
                self.sprite_slot_view_mut(k).add_y_low(16);
                self.trinexx_cache_position(k);
                self.overlord_slot_view_mut(2).set_x_low(0);
                self.overlord_slot_view_mut(3).set_x_low(0);
                self.overlord_slot_view_mut(5).set_x_low(0);
                self.overlord_slot_view_mut(7).set_x_low(0);
                self.overlord_slot_view_mut(0).set_x_high(0);
                self.overlord_slot_view_mut(6).set_x_low(255);
                self.trinexx_restore_xy(k);
            }
            0xcc => {
                self.sprite_slot_view_mut(k).set_graphics(3);
                self.sprite_slot_view_mut(k).set_delay_main(128);
                self.trinexx_initialize_alt_sprites(k);
            }
            0xcd => {
                self.sprite_slot_view_mut(k).set_delay_main(255);
                self.trinexx_initialize_alt_sprites(k);
            }
            _ => {}
        }
    }

    pub(super) fn trinexx_initialize_alt_sprites(&mut self, k: usize) {
        for j in (0..=0x1a).rev() {
            self.alt_sprite_slot_mut(j).initialize_trinexx_component();
        }
        self.sprite_slot_view_mut(k).set_subtype2(1);
        self.trinexx_cache_position(k);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_helmasaur_king(&mut self, k: usize) {
        if self.sprite_return_if_boss_finished(k) {
            return;
        }
        self.helmasaur_king_initialize(k);
        for i in 0..16 {
            self.alt_sprite_slot_mut(i).clear_state();
        }
    }

    pub(in crate::zelda_rtl) fn sprite_prep_absorbable(&mut self, k: usize) {
        if self.game_state.world.location.is_outdoors() {
            self.sprite_slot_view_mut(k).increment_e();
            self.sprite_slot_view_mut(k).increment_ignore_projectile();
        }
    }

    pub(in crate::zelda_rtl) fn sprite_prep_overworld_bonk_item(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).increment_e();
        self.sprite_slot_view_mut(k).increment_ignore_projectile();
    }

    pub(in crate::zelda_rtl) fn sprite_prep_shield_pickup(&mut self, _k: usize) {}

    pub(in crate::zelda_rtl) fn sprite_prep_nice_bee(&mut self, k: usize) {
        let or_bottle = self.game_state.inventory.items.bottle(0)
            | self.game_state.inventory.items.bottle(1)
            | self.game_state.inventory.items.bottle(2)
            | self.game_state.inventory.items.bottle(3);
        if or_bottle & 8 != 0 {
            self.sprite_slot_view_mut(k).set_state(0);
        }
        self.sprite_slot_view_mut(k).increment_e();
        self.sprite_slot_view_mut(k).increment_ignore_projectile();
    }

    pub(in crate::zelda_rtl) fn sprite_prep_do_nothing_g(&mut self, _k: usize) {}

    pub(in crate::zelda_rtl) fn sprite_prep_fire_bar(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).increment_b();

        self.sprite_slot_view_mut(k).increment_ignore_projectile();
    }

    pub(in crate::zelda_rtl) fn sprite_prep_spike(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).set_x_velocity(32);
        self.sprite_slot_view_mut(k).set_y_velocity((-16i8) as u8);
        // ROM $06:91E1
        self.sprite_move_y(k);
        self.sprite_slot_view_mut(k).set_y_velocity(0);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_rock_stal(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).set_y_velocity((-16i8) as u8);
        // ROM $06:91E1
        self.sprite_move_y(k);
        self.sprite_slot_view_mut(k).set_y_velocity(0);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_blob(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).set_graphics(4);
        self.sprite_prep_ignore_projectiles(k);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_arrghus(&mut self, k: usize) {
        if self.sprite_return_if_boss_finished(k) {
            return;
        }
        self.sprite_slot_view_mut(k).set_z(24);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_arrghi(&mut self, k: usize) {
        if self.sprite_return_if_boss_finished(k) {
            return;
        }
        let subtype2 = self.get_random_number();
        self.sprite_slot_view_mut(k).set_subtype2(subtype2);
        if k == 13 {
            self.overlord_slot_view_mut(2).set_x_low(0);
            self.overlord_slot_view_mut(3).set_x_low(0);
            self.arrghus_handle_puffs(0);
        }
        let puff_home = self.arrghus_puff_home_position(k);
        let x_low = puff_home.x_low();
        let x_high = puff_home.x_high();
        let y_low = puff_home.y_low();
        let y_high = puff_home.y_high();
        self.sprite_slot_view_mut(k).set_x_low(x_low);
        self.sprite_slot_view_mut(k).set_x_high(x_high);
        self.sprite_slot_view_mut(k).set_y_low(y_low);
        self.sprite_slot_view_mut(k).set_y_high(y_high);
    }

    pub(in crate::zelda_rtl) fn arrghus_handle_puffs(&mut self, k: usize) {
        // The orbit-phase accumulator is a 16-bit value at OVERLORD_X_LO that the C
        // reads/writes raw, spanning overlord slots 0 and 1's x_low bytes (NOT slot 0's
        // packed x_low|x_high). Use the adjacent-x-low-word accessor, exactly like
        // armos_coordinator_rotate, so we read/write the same bytes the C does.
        let base = self
            .overlord_slot_view(0)
            .adjacent_x_low_word()
            .wrapping_add(self.overlord_slot_view(4).x_low() as u16);
        self.overlord_slot_view_mut(0).set_adjacent_x_low_word(base);

        if self.game_state.frame.frame_counter & 3 == 0 {
            self.sprite_slot_view_mut(k).increment_a();
            if self.sprite_slot_view(k).a() == 13 {
                self.sprite_slot_view_mut(k).set_a(0);
            }
        }

        if self.game_state.frame.frame_counter & 7 == 0 {
            self.sprite_slot_view_mut(k).increment_b();
            if self.sprite_slot_view(k).b() == 13 {
                self.sprite_slot_view_mut(k).set_b(0);
            }
        }

        let sprite_x = self.sprite_get_x(k) as i32;
        let sprite_y = self.sprite_get_y(k) as i32;
        for i in 0..13 {
            let r0 = base.wrapping_add(ARRGHUS_HANDLE_PUFFS_PUFF_ORBIT_BASE_ANGLES[i])
                ^ ARRGHUS_HANDLE_PUFFS_PUFF_ORBIT_ANGLE_XOR_MASKS[i];
            let r14 = self
                .overlord_slot_view(2)
                .x_low()
                .wrapping_add(ARRGHUS_HANDLE_PUFFS_PUFF_ORBIT_PHASE_OFFSETS[i]);
            let sin_arg = r14.wrapping_add_signed(
                ARRGHUS_HANDLE_PUFFS_PUFF_ORBIT_WAVE_SHIFTS
                    [self.sprite_slot_view(k).a() as usize + i],
            );
            let cos_arg = r14.wrapping_add_signed(
                ARRGHUS_HANDLE_PUFFS_PUFF_ORBIT_WAVE_SHIFTS
                    [self.sprite_slot_view(k).b() as usize + i],
            );
            let sin_val = super::sprite_main_draw::arrgi_sin(r0, sin_arg) as i32;
            let cos_val = super::sprite_main_draw::arrgi_sin(r0.wrapping_add(0x80), cos_arg) as i32;
            if super::sprite_main_draw::SHARED_SINE_LOOKUP_TABLE[usize::from(r0 as u8)] >> 8 == 0 {
                {   }

            }

            if super::sprite_main_draw::SHARED_SINE_LOOKUP_TABLE[usize::from((r0 as u8).wrapping_add(0x80))] >> 8 == 0 {
                {   }

            }

            if r0.wrapping_add(0x80) & 0x100 == 0 {  }

            let tx = (sprite_x + sin_val) as u16;
            let ty = (sprite_y + cos_val - 0x10) as u16;
            self.armos_knight_home_position_mut(i).set_position(tx, ty);

        }

        self.game_state.scratch_counter.set(13);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_mothula(&mut self, k: usize) {
        if self.sprite_return_if_boss_finished(k) {
            return;
        }
        self.sprite_slot_view_mut(k).set_delay_main(80);
        self.sprite_slot_view_mut(k).increment_ignore_projectile();
        self.sprite_slot_view_mut(k).set_graphics(2);
        self.game_state.dungeon.moving_floor.increment_floor_move_flags();
        self.sprite_slot_view_mut(k).set_c(112);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_do_nothing_h(&mut self, _k: usize) {}

    pub(in crate::zelda_rtl) fn heart_upgrade_check_if_already_obtained(&mut self, k: usize) {
        if self.game_state.world.location.is_outdoors() {
            let screen = self.game_state.world.location.overworld_screen_index() as usize;
            if (screen == 0x3b
                && self.game_state.world.overworld.event_info.event_info(0x3b) & 0x20 == 0)
                || self
                    .game_state
                    .world
                    .overworld
                    .event_info
                    .event_info(screen)
                    & 0x40
                    != 0
            {
                self.sprite_slot_view_mut(k).set_state(0);
            }
        } else {
            let j = self.sprite_slot_view(k).x_high() & 1;
            let mask = if j != 0 { 0x2000 } else { 0x4000 };
            if self.game_state.dungeon.savegame_state.savegame_state_bits() & mask != 0 {
                self.sprite_slot_view_mut(k).set_state(0);
            }
        }
    }

    pub(in crate::zelda_rtl) fn heart_upgrade_set_obtained_flag(&mut self, k: usize) {
        if self.game_state.world.location.is_outdoors() {
            let screen = self.game_state.world.location.overworld_screen_index() as usize;
            self.set_overworld_event_bits(screen, 0x40);
        } else {
            let mask = if self.sprite_slot_view(k).x_high() & 1 != 0 {
                0x2000
            } else {
                0x4000
            };
            let bits = self.game_state.dungeon.savegame_state.savegame_state_bits() | mask;
            self.game_state.dungeon.savegame_state
                .set_savegame_state_bits(bits);
        }
    }

    pub(in crate::zelda_rtl) fn sprite_prep_heart_container(&mut self, k: usize) {
        self.heart_upgrade_check_if_already_obtained(k);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_heart_piece(&mut self, k: usize) {
        self.heart_upgrade_check_if_already_obtained(k);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_small_key(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).set_subtype(255);
        let j = self.game_state.sprite_battle.item_drop_counter();
        self.game_state.sprite_battle.increment_item_drop_counter();
        self.sprite_slot_view_mut(k).set_die_action(j);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_key_set_item_drop(&mut self, k: usize) {
        let die_action = self.game_state.sprite_battle.item_drop_counter();
        self.sprite_slot_view_mut(k).set_die_action(die_action);
        self.game_state.sprite_battle.increment_item_drop_counter();
    }

    pub(in crate::zelda_rtl) fn sprite_prep_big_key(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).add_x_low(8);
        self.sprite_slot_view_mut(k).set_subtype(0xff);
        self.sprite_prep_big_key_load_graphics(k);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_big_key_load_graphics(&mut self, k: usize) {
        self.decode_animated_sprite_tile_variable(0x22);
        self.sprite_prep_key_set_item_drop(k);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_incr_xy_low8(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).add_x_low(8);
        self.sprite_slot_view_mut(k).add_y_low(8);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_fake_sword(&mut self, _k: usize) {}

    pub(in crate::zelda_rtl) fn sprite_prep_old_man_bounce(&mut self, k: usize) {
        let Some(reset_follower_after_graphics) =
            self.sprite_prep_old_man_before_follower_graphics(k)
        else {
            return;
        };
        self.load_follower_graphics();
        self.sprite_prep_old_man_after_follower_graphics(reset_follower_after_graphics);
    }

    /// Execute `SpritePrep_OldMan` through the statement immediately before
    /// its synchronous `LoadFollowerGraphics` call. The return value records
    /// whether the source's post-call `follower_indicator = 0` remains.
    pub(in crate::zelda_rtl) fn sprite_prep_old_man_before_follower_graphics(
        &mut self,
        k: usize,
    ) -> Option<bool> {
        self.sprite_slot_view_mut(k).increment_ignore_projectile();
        if self.game_state.world.location.dungeon_room_index() == 0xe4 {
            self.sprite_slot_view_mut(k).set_subtype2(2);
            return None;
        }
        if self.game_state.sprites.follower_runtime.indicator() == 0 {
            if self.game_state.inventory.items.mirror() == 2 {
                self.sprite_slot_view_mut(k).set_state(0);
            }
            self.follower_state_mut().set_indicator(4);
            Some(true)
        } else {
            self.sprite_slot_view_mut(k).set_state(0);
            Some(false)
        }
    }

    pub(in crate::zelda_rtl) fn sprite_prep_old_man_after_follower_graphics(
        &mut self,
        reset_follower_after_graphics: bool,
    ) {
        if reset_follower_after_graphics {
            self.follower_state_mut().set_indicator(0);
        }
    }

    pub(in crate::zelda_rtl) fn sprite_prep_snitch_bounce_1(&mut self, k: usize) {
        self.sprite_prep_snitches(k);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_snitch_bounce_2(&mut self, k: usize) {
        self.sprite_prep_snitches(k);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_snitch_bounce_3(&mut self, k: usize) {
        self.sprite_prep_snitches(k);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_zelda_bounce(&mut self, k: usize) {
        let Some(saved_follower_indicator) = self.sprite_prep_zelda_before_follower_graphics(k)
        else {
            return;
        };
        self.load_follower_graphics();
        self.sprite_prep_zelda_after_follower_graphics(k, saved_follower_indicator);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_zelda_before_follower_graphics(&mut self, k: usize) -> Option<u8> {
        if self.game_state.inventory.items.sword_type() >= 2 {
            self.sprite_slot_view_mut(k).set_state(0);
            return None;
        }
        self.sprite_slot_view_mut(k).increment_ignore_projectile();
        let dir = self.sprite_direction_to_face_link(k) ^ 3;
        self.sprite_slot_view_mut(k).set_direction(dir);
        self.sprite_slot_view_mut(k).set_head_direction(dir);

        let follower = self.game_state.sprites.follower_runtime.indicator();
        self.follower_state_mut().set_indicator(1);
        Some(follower)
    }

    pub(in crate::zelda_rtl) fn sprite_prep_zelda_after_follower_graphics(
        &mut self,
        k: usize,
        saved_follower_indicator: u8,
    ) {
        self.follower_state_mut()
            .set_indicator(saved_follower_indicator);

        if self.game_state.world.location.dungeon_room_index() == 0x12 {
            self.sprite_slot_view_mut(k).set_subtype2(2);
            if self.game_state.inventory.save_progress.progress_flags() & 4 == 0 {
                self.sprite_slot_view_mut(k).set_state(0);
            } else {
                let x = self.sprite_get_x(k).wrapping_add(6);
                let y = self.sprite_get_y(k).wrapping_add(15);
                self.sprite_set_x(k, x);
                self.sprite_set_y(k, y);
                self.sprite_slot_view_mut(k).set_flags4(3);
            }
        } else {
            self.sprite_slot_view_mut(k).set_subtype2(0);
            if self.game_state.sprites.follower_runtime.indicator() == 1
                || self.game_state.inventory.save_progress.progress_flags() & 4 != 0
            {
                self.sprite_slot_view_mut(k).set_state(0);
            }
        }
    }

    pub(in crate::zelda_rtl) fn sprite_prep_medallion_table(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).increment_ignore_projectile();
        if self.game_state.world.location.overworld_screen_index() != 3 {
            self.sprite_slot_view_mut(k).add_x_low(8);
            if self.game_state.inventory.items.bombos() != 0 {
                self.sprite_slot_view_mut(k).set_graphics(4);
                self.sprite_slot_view_mut(k).set_ai_state(3);
            }
        } else if self.game_state.inventory.items.ether() != 0 {
            self.sprite_slot_view_mut(k).set_graphics(4);
            self.sprite_slot_view_mut(k).set_ai_state(3);
        }
    }

    pub(in crate::zelda_rtl) fn sprite_prep_eyegore(&mut self, k: usize) {
        let room = self.game_state.dungeon.room_tracking.room_index2();
        if room == 12 || room == 27 || room == 75 || room == 107 {
            self.sprite_slot_view_mut(k).increment_b();
            if self.sprite_slot_view(k).sprite_type() == 0x83 {
                self.sprite_slot_view_mut(k).set_deflection_bits(0);
            }
        }
    }

    pub(super) fn sprite_return_if_boss_finished(&mut self, k: usize) -> bool {
        if self.game_state.dungeon.savegame_state.savegame_state_bits() & 0x8000 != 0 {
            self.sprite_slot_view_mut(k).set_state(0);
            return true;
        }

        for j in (0..16).rev() {
            if SPRITE_INITIAL_BUMP_DAMAGE[self.sprite_slot_view(j).sprite_type() as usize] & 0x10
                == 0
            {
                self.sprite_slot_view_mut(j).set_state(0);
            }

        }

        false
    }

    pub(in crate::zelda_rtl) fn sprite_initialized_segmented(&mut self, k: usize) {
        let x = self.sprite_slot_view(k).x();
        let y = self.sprite_slot_view(k).y();
        for i in 0..128 {
            self.moldorm_history_mut(i).set_position(x, y);
        }
    }
}
