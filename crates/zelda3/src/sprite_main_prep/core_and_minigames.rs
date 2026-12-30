//! Core enemy prep routines (soldiers, rats, Ganon, vultures, mini-moldorms) and archery minigame.

use super::*;

impl ZeldaState {
    pub(in crate::zelda_rtl) fn sprite_prep_throwable_scenery(&mut self, _k: usize) {}

    pub(in crate::zelda_rtl) fn sprite_module_initialize(&mut self, k: usize) {
        self.sprite_module_initialize_properties(k);

        {
           }

        self.sprite_module_initialize_after_properties(k);
    }

    pub(in crate::zelda_rtl) fn sprite_module_initialize_properties(&mut self, k: usize) {
        self.sprite_prep_load_properties(k);
        self.sprite_slot_view_mut(k).increment_state();
    }

    pub(in crate::zelda_rtl) fn sprite_module_initialize_properties_after_reset(&mut self, k: usize) {
        self.sprite_prep_load_properties_after_reset(k);
        self.sprite_slot_view_mut(k).increment_state();
    }

    pub(in crate::zelda_rtl) fn sprite_module_initialize_after_properties(&mut self, k: usize) {
        match self.sprite_slot_view(k).sprite_type() {
            0x00 => self.sprite_prep_raven(k),
            0x01 => self.sprite_prep_vulture(k),
            0x02 => self.sprite_prep_do_nothing_a(k),
            0x03 => {}
            0x04 => self.sprite_prep_switch(k),
            0x05 => self.sprite_prep_do_nothing_a(k),
            0x06 => self.sprite_prep_switch(k),
            0x07 => self.sprite_prep_switch_facing_up(k),
            0x08 => self.sprite_prep_octorok(k),
            0x09 => self.sprite_prep_moldorm(k),
            0x0a => self.sprite_prep_octorok(k),
            0x0b => self.sprite_prep_do_nothing_a(k),
            0x0c => self.sprite_prep_do_nothing_a(k),
            0x0d => self.sprite_prep_do_nothing_a(k),
            0x0e => self.sprite_prep_do_nothing_a(k),
            0x0f => self.sprite_prep_octoballoon(k),
            0x10 => self.sprite_prep_do_nothing_a(k),
            0x11 => self.sprite_prep_do_nothing_a(k),
            0x12 => self.sprite_prep_do_nothing_a(k),
            0x13 => self.sprite_prep_mini_helmasaur(k),
            0x14 => self.sprite_prep_thieves_town_grate(k),
            0x15 => self.sprite_prep_antifairy(k),
            0x16 => self.sprite_prep_sage(k),
            0x17 => self.sprite_prep_do_nothing_a(k),
            0x18 => self.sprite_prep_mini_moldorm_bounce(k),
            0x19 => self.sprite_prep_poe(k),
            0x1a => self.sprite_prep_smithy(k),
            0x1b => self.sprite_prep_do_nothing_a(k),
            0x1c => self.sprite_prep_statue(k),
            0x1d => self.sprite_prep_ignore_projectiles(k),
            0x1e => self.sprite_prep_crystal_switch(k),
            0x1f => self.sprite_prep_sick_kid(k),
            0x20 => self.sprite_prep_do_nothing_a(k),
            0x21 => self.sprite_prep_water_lever(k),
            0x22 => self.sprite_prep_do_nothing_a(k),
            0x23 => self.sprite_prep_bari(k),
            0x24 => self.sprite_prep_bari(k),
            0x25 => self.sprite_prep_talking_tree(k),
            0x26 => self.sprite_prep_hardhat_beetle(k),
            0x27 => self.sprite_prep_do_nothing_a(k),
            0x28 => self.sprite_prep_storyteller(k),
            0x29 => self.sprite_prep_adults(k),
            0x2a => self.sprite_prep_ignore_projectiles(k),
            0x2b => self.sprite_prep_hobo(k),
            0x2c => self.sprite_prep_magic_bat(k),
            0x2d => self.sprite_prep_ignore_projectiles(k),
            0x2e => self.sprite_prep_flute_kid(k),
            0x2f => self.sprite_prep_ignore_projectiles(k),
            0x30 => self.sprite_prep_ignore_projectiles(k),
            0x31 => self.sprite_prep_fortune_teller(k),
            0x32 => self.sprite_prep_ignore_projectiles(k),
            0x33 => self.sprite_prep_rupee_pull(k),
            0x34 => self.sprite_prep_snitch_bounce_2(k),
            0x35 => self.sprite_prep_snitch_bounce_3(k),
            0x36 => self.sprite_prep_ignore_projectiles(k),
            0x37 => self.sprite_prep_ignore_projectiles(k),
            0x38 => self.sprite_prep_do_nothing_a(k),
            0x39 => self.sprite_prep_locksmith(k),
            0x3a => self.sprite_prep_magic_bat(k),
            0x3b => self.sprite_prep_bonk_item(k),
            0x3c => self.sprite_prep_ignore_projectiles(k),
            0x3d => self.sprite_prep_snitch_bounce_1(k),
            0x3e => self.sprite_prep_do_nothing_a(k),
            0x3f => self.sprite_prep_do_nothing_a(k),
            0x40 => self.sprite_prep_agahnims_barrier(k),
            0x41 => self.sprite_prep_standard_guard(k),
            0x42 => self.sprite_prep_standard_guard(k),
            0x43 => self.sprite_prep_standard_guard(k),
            0x44 => self.sprite_prep_trooper_and_archer_soldier(k),
            0x45 => self.sprite_prep_trooper_and_archer_soldier(k),
            0x46 => self.sprite_prep_trooper_and_archer_soldier(k),
            0x47 => self.sprite_prep_trooper_and_archer_soldier(k),
            0x48 => self.sprite_prep_trooper_and_archer_soldier(k),
            0x49 => self.sprite_prep_trooper_and_archer_soldier(k),
            0x4a => self.sprite_prep_trooper_and_archer_soldier(k),
            0x4b => self.sprite_prep_weak_guard(k),
            0x4c => self.sprite_prep_geldman(k),
            0x4d => self.sprite_prep_kyameron(k),
            0x4e => self.sprite_prep_popo(k),
            0x4f => self.sprite_prep_popo2(k),
            0x50 => self.sprite_prep_do_nothing_a(k),
            0x51 => self.sprite_prep_do_nothing_d(k),
            0x52 => self.sprite_prep_king_zora(k),
            0x53 => self.sprite_prep_armos_knight(k),
            0x54 => self.sprite_prep_lanmolas(k),
            0x55 => self.sprite_prep_swimming_zora(k),
            0x56 => self.sprite_prep_walking_zora(k),
            0x57 => self.sprite_prep_desert_statue(k),
            0x58 => self.sprite_prep_do_nothing_a(k),
            0x59 => self.sprite_prep_lost_woods_bird(k),
            0x5a => self.sprite_prep_lost_woods_squirrel(k),
            0x5b => self.sprite_prep_spark(k),
            0x5c => self.sprite_prep_spark(k),
            0x5d => self.sprite_prep_roller_vertical_down_first(k),
            0x5e => self.sprite_prep_roller_up_down(k),
            0x5f => self.sprite_prep_roller_horizontal_right_first(k),
            0x60 => self.sprite_prep_roller_left_right(k),
            0x61 => self.sprite_prep_do_nothing_a(k),
            0x62 => self.sprite_prep_master_sword(k),
            0x63 => self.sprite_prep_debirando_pit(k),
            0x64 => self.sprite_prep_fire_debirando(k),
            0x65 => self.sprite_prep_arrow_game_bounce(k),
            0x66 => self.sprite_prep_wall_cannon(k),
            0x67 => self.sprite_prep_wall_cannon(k),
            0x68 => self.sprite_prep_wall_cannon(k),
            0x69 => self.sprite_prep_wall_cannon(k),
            0x6a => self.sprite_prep_do_nothing_a(k),
            0x6b => self.sprite_prep_do_nothing_a(k),
            0x6c => self.sprite_prep_do_nothing_a(k),
            0x6d => self.sprite_prep_rat(k),
            0x6e => self.sprite_prep_rope(k),
            0x6f => self.sprite_prep_keese(k),
            0x70 => self.sprite_prep_do_nothing_g(k),
            0x71 => self.sprite_prep_fairy_pond(k),
            0x72 => self.sprite_prep_ignore_projectiles(k),
            0x73 => self.sprite_prep_uncle_and_priest_bounce(k),
            0x74 => self.sprite_prep_running_man(k),
            0x75 => self.sprite_prep_ignore_projectiles(k),
            0x76 => self.sprite_prep_zelda_bounce(k),
            0x77 => self.sprite_prep_antifairy(k),
            0x78 => self.sprite_prep_mrs_sahasrahla(k),
            0x79 => self.sprite_prep_overworld_bonk_item(k),
            0x7a => self.sprite_prep_agahnim(k),
            0x7b => self.sprite_prep_do_nothing_g(k),
            0x7c => self.sprite_prep_green_stalfos(k),
            0x7d => self.sprite_prep_big_spike(k),
            0x7e => self.sprite_prep_fire_bar(k),
            0x7f => self.sprite_prep_fire_bar(k),
            0x80 => self.sprite_prep_do_nothing_g(k),
            0x81 => self.sprite_prep_do_nothing_g(k),
            0x82 => self.sprite_prep_antifairy_circle(k),
            0x83 => self.sprite_prep_eyegore(k),
            0x84 => self.sprite_prep_eyegore(k),
            0x85 => self.sprite_prep_do_nothing_g(k),
            0x86 => self.sprite_prep_kodongo(k),
            0x87 => self.sprite_prep_do_nothing_g(k),
            0x88 => self.sprite_prep_mothula(k),
            0x89 => self.sprite_prep_do_nothing_g(k),
            0x8a => self.sprite_prep_spike(k),
            0x8b => self.sprite_prep_do_nothing_g(k),
            0x8c => self.sprite_prep_arrghus(k),
            0x8d => self.sprite_prep_arrghi(k),
            0x8e => self.sprite_prep_do_nothing_g(k),
            0x8f => self.sprite_prep_blob(k),
            0x90 => self.sprite_prep_do_nothing_g(k),
            0x91 => self.sprite_prep_do_nothing_g(k),
            0x92 => self.sprite_prep_helmasaur_king(k),
            0x93 => self.sprite_prep_bumper(k),
            0x94 => self.sprite_prep_do_nothing_a(k),
            0x95 => self.sprite_prep_laser_eye_bounce(k),
            0x96 => self.sprite_prep_laser_eye_bounce(k),
            0x97 => self.sprite_prep_laser_eye_bounce(k),
            0x98 => self.sprite_prep_laser_eye_bounce(k),
            0x99 => self.sprite_prep_do_nothing_a(k),
            0x9a => self.sprite_prep_kyameron(k),
            0x9b => self.sprite_prep_do_nothing_a(k),
            0x9c => self.sprite_prep_zoro(k),
            0x9d => self.sprite_prep_babasu(k),
            0x9e => self.sprite_prep_haunted_grove_ostritch(k),
            0x9f => self.sprite_prep_haunted_grove_animal(k),
            0xa0 => self.sprite_prep_haunted_grove_animal(k),
            0xa1 => self.sprite_prep_move_down_8px(k),
            0xa2 => self.sprite_prep_kholdstare(k),
            0xa3 => self.sprite_prep_kholdstare_shell(k),
            0xa4 => self.sprite_prep_falling_ice(k),
            0xa5 => self.sprite_prep_zazakku(k),
            0xa6 => self.sprite_prep_zazakku(k),
            0xa7 => self.sprite_prep_stalfos(k),
            0xa8 => self.sprite_prep_bomber(k),
            0xa9 => self.sprite_prep_bomber(k),
            0xaa => self.sprite_prep_do_nothing_c(k),
            0xab => self.sprite_prep_do_nothing_h(k),
            0xac => self.sprite_prep_overworld_bonk_item(k),
            0xad => self.sprite_prep_old_man_bounce(k),
            0xae => self.sprite_prep_do_nothing_a(k),
            0xaf => self.sprite_prep_do_nothing_a(k),
            0xb0 => self.sprite_prep_do_nothing_a(k),
            0xb1 => self.sprite_prep_do_nothing_a(k),
            0xb2 => self.sprite_prep_nice_bee(k),
            0xb3 => self.sprite_prep_pedestal_plaque(k),
            0xb4 => self.sprite_prep_purple_chest(k),
            0xb5 => self.sprite_prep_bomb_shoppe(k),
            0xb6 => self.sprite_prep_kiki(k),
            0xb7 => self.sprite_prep_blind_maiden(k),
            0xb8 => self.sprite_prep_do_nothing_a(k),
            0xb9 => self.sprite_prep_bully_and_victim(k),
            0xba => self.sprite_prep_whirlpool(k),
            0xbb => self.sprite_prep_shopkeeper(k),
            0xbc => self.sprite_prep_ignore_projectiles(k),
            0xbd => self.sprite_prep_vitreous(k),
            0xbe => self.sprite_prep_mini_vitreous(k),
            0xbf => self.sprite_prep_do_nothing_a(k),
            0xc0 => self.sprite_prep_catfish(k),
            0xc1 => self.sprite_prep_cutscene_agahnim(k),
            0xc2 => self.sprite_prep_do_nothing_a(k),
            0xc3 => self.sprite_prep_gibo(k),
            0xc4 => self.sprite_prep_do_nothing_a(k),
            0xc5 => self.sprite_prep_ignore_projectiles(k),
            0xc6 => self.sprite_prep_ignore_projectiles(k),
            0xc7 => self.sprite_prep_pokey(k),
            0xc8 => self.sprite_prep_big_fairy(k),
            0xc9 => self.sprite_prep_tektite(k),
            0xca => self.sprite_prep_chainchomp_bounce(k),
            0xcb => self.sprite_prep_trinexx(k),
            0xcc => self.sprite_prep_trinexx(k),
            0xcd => self.sprite_prep_trinexx(k),
            0xce => self.sprite_prep_blind(k),
            0xcf => self.sprite_prep_swamola(k),
            0xd0 => self.sprite_prep_do_nothing_a(k),
            0xd1 => self.sprite_prep_do_nothing_a(k),
            0xd2 => self.sprite_prep_ignore_projectiles(k),
            0xd3 => self.sprite_prep_rock_stal(k),
            0xd4 => self.sprite_prep_ignore_projectiles(k),
            0xd5 => self.sprite_prep_digging_game_guy_bounce(k),
            0xd6 => self.sprite_prep_ganon(k),
            0xd7 => self.sprite_prep_ganon(k),
            0xd8 => self.sprite_prep_absorbable(k),
            0xd9 => self.sprite_prep_absorbable(k),
            0xda => self.sprite_prep_absorbable(k),
            0xdb => self.sprite_prep_absorbable(k),
            0xdc => self.sprite_prep_absorbable(k),
            0xdd => self.sprite_prep_absorbable(k),
            0xde => self.sprite_prep_absorbable(k),
            0xdf => self.sprite_prep_absorbable(k),
            0xe0 => self.sprite_prep_absorbable(k),
            0xe1 => self.sprite_prep_absorbable(k),
            0xe2 => self.sprite_prep_absorbable(k),
            0xe3 => self.sprite_prep_fairy(k),
            0xe4 => self.sprite_prep_small_key(k),
            0xe5 => self.sprite_prep_big_key(k),
            0xe6 => self.sprite_prep_shield_pickup(k),
            0xe7 => self.sprite_prep_mushroom(k),
            0xe8 => self.sprite_prep_fake_sword(k),
            0xe9 => self.sprite_prep_potion_shop(k),
            0xea => self.sprite_prep_heart_container(k),
            0xeb => self.sprite_prep_heart_piece(k),
            0xec => self.sprite_prep_throwable_scenery(k),
            0xed => self.sprite_prep_do_nothing_a(k),
            0xee => self.sprite_prep_mantle(k),
            0xef => self.sprite_prep_do_nothing_a(k),
            0xf0 => self.sprite_prep_do_nothing_a(k),
            0xf1 => self.sprite_prep_do_nothing_a(k),
            0xf2 => self.sprite_prep_medallion_table(k),
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn sprite_prep_standard_guard(&mut self, k: usize) {
        if self.sprite_prep_standard_guard_before_trooper(k) {
            self.sprite_prep_trooper_and_archer_soldier_body(k);
        }
    }

    /// Apply the source prefix of `SpritePrep_StandardGuard`. `true` means
    /// the shared trooper/archer helper is the next source call; `false`
    /// means the initializer returned through its indoor early exit.
    pub(super) fn sprite_prep_standard_guard_before_trooper(&mut self, k: usize) -> bool {
        let subtype = self.sprite_slot_view(k).subtype();
        if subtype != 0 {
            if (subtype & 7) >= 5 {
                let j = usize::from(if (subtype & 7) != 5 { 4 } else { 0 } + ((subtype >> 3) & 3));
                self.sprite_slot_view_mut(k)
                    .set_b(SPRITE_PREP_STANDARD_GUARD_GUARD_SUBTYPE_B_REMAP[j]);
                self.sprite_slot_view_mut(k).masked_or_flags(0x0f, 0x50);
                return true;
            }

            self.sprite_slot_view_mut(k)
                .set_direction(((subtype & 7).wrapping_sub(1)) ^ 1);
        }

        if self.game_state.world.location.is_indoors() {
            self.sprite_slot_view_mut(k).and_flags5(!0x80);
            return false;
        }

        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.set_ai_state(1);
        sprite.set_delay_main(112);
        let dir = self.sprite_direction_to_face_link(k);

        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.set_direction(dir);
        sprite.set_head_direction(dir);
        true
    }

    pub(in crate::zelda_rtl) fn sprite_prep_trooper_and_archer_soldier(&mut self, k: usize) {
        self.sprite_prep_trooper_and_archer_soldier_body(k);
    }

    pub(super) fn sprite_prep_trooper_and_archer_soldier_body(&mut self, k: usize) {
        let bak0 = self.sprite_prep_trooper_and_archer_soldier_prefix(k);
        self.sprite_active_main_jsr(k);

        self.sprite_active_main_jsr(k);
        self.sprite_prep_trooper_and_archer_soldier_suffix(k, bak0);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_trooper_and_archer_soldier_prefix(&mut self, k: usize) -> u8 {
        let bak0 = self.game_state.frame.submodule;
        self.set_submodule(0);
        let deflection_bits = (self.sprite_slot_view(k).deflection_bits() >> 1) | 0x80;
        self.sprite_slot_view_mut(k)
            .set_deflection_bits(deflection_bits);
        bak0
    }

    pub(in crate::zelda_rtl) fn sprite_prep_trooper_and_archer_soldier_suffix(&mut self, k: usize, bak0: u8) {
        let deflection_bits = self.sprite_slot_view(k).deflection_bits().wrapping_shl(1);
        self.sprite_slot_view_mut(k)
            .set_deflection_bits(deflection_bits);
        self.set_submodule(bak0);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_mantle(&mut self, k: usize) {
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.add_y_low(3);
        sprite.add_x_low(8);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_switch(&mut self, k: usize) {
        let room = self.game_state.dungeon.room_tracking.room_index2();
        if room == 0xce || room == 4 || room == 0x3f {
            self.sprite_slot_view_mut(k).set_oam_flags(0x0d);
        }
    }

    pub(in crate::zelda_rtl) fn sprite_prep_switch_facing_up(&mut self, _k: usize) {}

    pub(in crate::zelda_rtl) fn sprite_prep_do_nothing_a(&mut self, _k: usize) {}

    pub(in crate::zelda_rtl) fn sprite_prep_rat(&mut self, k: usize) {
        let j = self.game_state.world.region.dark_world_region_index() as usize;
        self.sprite_slot_view_mut(k)
            .set_bump_damage(SPRITE_PREP_RAT_BUMP_DAMAGE_VALUES[j]);
        self.sprite_slot_view_mut(k)
            .set_health(SPRITE_PREP_RAT_HEALTH_VALUES[j]);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_keese(&mut self, k: usize) {
        let j = self.game_state.world.region.dark_world_region_index() as usize;
        self.sprite_slot_view_mut(k)
            .set_bump_damage(SPRITE_PREP_KEESE_BUMP_DAMAGE_VALUES[j]);
        self.sprite_slot_view_mut(k)
            .set_health(SPRITE_PREP_KEESE_HEALTH_VALUES[j]);
        self.sprite_slot_view_mut(k)
            .set_flags5(SPRITE_PREP_KEESE_FLAGS5_VALUES[j]);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_rope(&mut self, k: usize) {
        let j = self.game_state.world.region.dark_world_region_index() as usize;
        self.sprite_slot_view_mut(k)
            .set_bump_damage(SPRITE_PREP_ROPE_BUMP_DAMAGE_VALUES[j]);
        self.sprite_slot_view_mut(k)
            .set_health(SPRITE_PREP_ROPE_HEALTH_VALUES[j]);
        self.sprite_slot_view_mut(k)
            .set_flags5(SPRITE_PREP_ROPE_FLAGS5_VALUES[j]);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_babasu(&mut self, k: usize) {
        self.sprite_prep_move_down_8px(k);
        self.sprite_prep_zoro(k);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_pokey(&mut self, k: usize) {
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.set_a(3);
        sprite.set_b(8);
        let j = (self.get_random_number() & 3) as usize;
        self.sprite_slot_view_mut(k)
            .set_x_velocity(SPRITE_PREP_POKEY_INITIAL_X_VELOCITIES[j] as u8);
        self.sprite_slot_view_mut(k)
            .set_y_velocity(SPRITE_PREP_POKEY_INITIAL_Y_VELOCITIES[j] as u8);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_gibo(&mut self, k: usize) {
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.set_z(16);
        sprite.set_g(8);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_octoballoon(&mut self, k: usize) {
        self.sprite_slot_view_mut(k)
            .set_delay_main(SPRITE_PREP_OCTOBALLOON_DELAYS[k & 3]);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_blind(&mut self, k: usize) {
        if self.sprite_return_if_boss_finished(k) {
            return;
        }
        self.sprite_prep_blind_prepare_battle(k);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_ganon(&mut self, k: usize) {
        if self.sprite_return_if_boss_finished(k) {
            return;
        }
        self.ganon_handle_animation_idle(k);
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.set_delay_main(128);
        sprite.set_room(2);
        self.set_music_control(0x1e);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_mini_vitreous(&mut self, k: usize) {
        self.sprite_return_if_boss_finished(k);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_agahnims_barrier(&mut self, k: usize) {
        let screen = self.game_state.world.location.overworld_screen_index() as usize;
        if self
            .game_state
            .world
            .overworld
            .event_info
            .event_info(screen)
            & 0x40
            != 0
        {
            self.sprite_slot_view_mut(k).set_graphics(4);
        }
        self.sprite_prep_move_down_8px_right8px(k);
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.subtract_y_low(12);
        sprite.increment_ignore_projectile();
    }

    pub(in crate::zelda_rtl) fn sprite_prep_catfish(&mut self, k: usize) {
        self.sprite_prep_move_down_8px_right8px(k);
        self.sprite_slot_view_mut(k).subtract_y_low(12);
        self.sprite_prep_ignore_projectiles(k);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_cutscene_agahnim(&mut self, k: usize) {
        if self.game_state.dungeon.savegame_state.savegame_state_bits() & 0x4000 != 0 {
            self.sprite_slot_view_mut(k).set_state(0);
        } else {
            self.cutscene_agahnim_spawn_zelda_on_altar(k);
            self.sprite_slot_view_mut(k).increment_ignore_projectile();
        }
    }

    pub(in crate::zelda_rtl) fn cutscene_agahnim_spawn_zelda_on_altar(&mut self, k: usize) {
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.add_x_low(8);
        sprite.add_y_low(6);
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(k, 0xc1, &mut info);
        let j = j as usize;
        let mut slot = self.sprite_slot_view_mut(j);
        slot.set_a(1);
        slot.set_ignore_projectile(1);
        self.sprite_set_spawned_coordinates(j, &info);
        self.sprite_slot_view_mut(j)
            .set_y_low((info.r2_y as u8).wrapping_add(40));
        let mut slot = self.sprite_slot_view_mut(j);
        slot.set_flags2(0);
        slot.set_oam_flags(12);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_vitreous(&mut self, k: usize) {
        if self.sprite_return_if_boss_finished(k) {
            return;
        }
        self.sprite_prep_move_down_8px_right8px(k);
        self.sprite_slot_view_mut(k).subtract_y_low(16);
        self.vitreous_spawn_smaller_eyes(k);
        self.sprite_slot_view_mut(k).increment_ignore_projectile();
    }

    pub(in crate::zelda_rtl) fn sprite_prep_raven(&mut self, k: usize) {
        let j = self.game_state.world.region.dark_world_region_index() as usize;
        self.sprite_slot_view_mut(k)
            .set_bump_damage(SPRITE_PREP_RAVEN_BUMP_DAMAGE_VALUES[j]);
        self.sprite_slot_view_mut(k)
            .set_health(SPRITE_PREP_RAVEN_HEALTH_VALUES[j]);
        self.sprite_slot_view_mut(k)
            .set_flags5(SPRITE_PREP_RAVEN_FLAGS5_VALUES[j]);
        self.sprite_prep_vulture(k);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_vulture(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).set_z(0);
        let a = (self.sprite_slot_view(k).x_low() & 16) >> 4;
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.set_a(a);
        sprite.set_subtype(254);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_poe(&mut self, k: usize) {
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.set_z(12);
        sprite.set_subtype(254);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_do_nothing_c(&mut self, _k: usize) {}

    pub(in crate::zelda_rtl) fn sprite_prep_blind_maiden(&mut self, k: usize) {
        if !self.sprite_prep_blind_maiden_before_follower_graphics(k) {
            return;
        }
        self.load_follower_graphics();
        self.sprite_prep_blind_maiden_after_follower_graphics();
    }

    pub(in crate::zelda_rtl) fn sprite_prep_blind_maiden_before_follower_graphics(&mut self, k: usize) -> bool {
        if self.saved_room_flags(0xac) & 0x0800 == 0 {
            self.sprite_slot_view_mut(k).increment_ignore_projectile();
            if self.game_state.sprites.follower_runtime.indicator() != 6 {
                self.follower_state_mut().set_indicator(6);
                self.follower_state_mut().set_dropped(0);
                self.follower_state_mut().set_appearance_none_flag(0);
                return true;
            }
        }
        self.sprite_slot_view_mut(k).set_state(0);
        false
    }

    pub(in crate::zelda_rtl) fn sprite_prep_blind_maiden_after_follower_graphics(&mut self) {
        self.follower_initialize();
        self.follower_state_mut().set_indicator(0);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_snitches(&mut self, k: usize) {
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.set_direction(2);
        sprite.set_head_direction(2);
        sprite.increment_ignore_projectile();
        let x_low = self.sprite_slot_view(k).x_low();
        let x_high = self.sprite_slot_view(k).x_high();
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.set_a(x_low);
        sprite.set_b(x_high);
        sprite.set_x_velocity((-9i8) as u8);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_running_man(&mut self, k: usize) {
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.set_head_direction(2);
        sprite.set_direction(2);
        sprite.increment_ignore_projectile();
    }

    pub(in crate::zelda_rtl) fn sprite_prep_arrow_game_bounce(&mut self, k: usize) {
        self.game_state.archery_game.clear_hit_counter();
        self.sprite_slot_view_mut(k).subtract_y_low(9);
        let link_x_high = (self.game_state.player.follower_link.x() >> 8) as u8;
        let link_y_high = (self.game_state.player.follower_link.y() >> 8) as u8;
        let link_floor = self.game_state.player.follower_link.lower_level_state();
        for i in (1..=7).rev() {
            let mut slot = self.sprite_slot_view_mut(i);
            slot.set_sprite_type(0x65);
            slot.set_state(9);
            self.sprite_prep_load_properties(i);
            self.sprite_slot_view_mut(i).set_x_high(link_x_high);
            self.sprite_slot_view_mut(i)
                .set_x_low(SPRITE_PREP_ARROW_GAME_BOUNCE_X_OFFSETS[i]);
            self.sprite_slot_view_mut(i).set_y_high(link_y_high);
            self.sprite_slot_view_mut(i)
                .set_y_low(SPRITE_PREP_ARROW_GAME_BOUNCE_Y_OFFSETS[i]);
            self.sprite_slot_view_mut(i)
                .set_a(SPRITE_PREP_ARROW_GAME_BOUNCE_ATTRS[i]);
            let j = (SPRITE_PREP_ARROW_GAME_BOUNCE_ATTRS[i] - 1) as usize;
            self.sprite_slot_view_mut(i).set_graphics(j as u8);
            self.sprite_slot_view_mut(i)
                .set_x_velocity(SPRITE_PREP_ARROW_GAME_BOUNCE_X_VELOCITIES[j] as u8);
            self.sprite_slot_view_mut(i)
                .set_flags4(SPRITE_PREP_ARROW_GAME_BOUNCE_FLAGS4_VALUES[j]);
            let mut slot = self.sprite_slot_view_mut(i);
            slot.set_oam_flags(13);
            slot.set_floor(link_floor);
            let subtype2 = self.get_random_number();
            self.sprite_slot_view_mut(i).set_subtype2(subtype2);
        }
        self.sprite_slot_view_mut(k).increment_ignore_projectile();
        let arrows = self.game_state.inventory.player_resources.arrows();
        self.sprite_slot_view_mut(k).set_subtype(arrows);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_mushroom(&mut self, k: usize) {
        if self.game_state.inventory.items.mushroom() >= 2 {
            self.sprite_slot_view_mut(k).set_state(0);
        } else {
            let mut sprite = self.sprite_slot_view_mut(k);
            sprite.set_graphics(0);
            sprite.or_oam_flags(8);
            sprite.increment_ignore_projectile();
        }
    }

    pub(in crate::zelda_rtl) fn sprite_prep_potion_shop(&mut self, k: usize) {
        self.magic_shop_assistant_spawn_powder(k);
        self.magic_shop_assistant_spawn_green_cauldron(k);
        self.magic_shop_assistant_spawn_blue_cauldron(k);
        self.magic_shop_assistant_spawn_red_cauldron(k);
        self.sprite_slot_view_mut(k).increment_ignore_projectile();
    }

    pub(in crate::zelda_rtl) fn magic_shop_assistant_spawn_powder(&mut self, k: usize) {
        if !self.game_state.world.region.flag_overworld_area_changed()
            || self.game_state.inventory.items.mushroom() == 2
        {
            return;
        }
        if self.saved_room_flags(0x109) & 0x80 != 0 {
            self.magic_shop_assistant_spawn_item(k, 1, -16, 0);
        }
    }

    pub(in crate::zelda_rtl) fn magic_shop_assistant_spawn_green_cauldron(&mut self, k: usize) {
        self.magic_shop_assistant_spawn_item(k, 2, -40, -72);
    }

    pub(in crate::zelda_rtl) fn magic_shop_assistant_spawn_blue_cauldron(&mut self, k: usize) {
        self.magic_shop_assistant_spawn_item(k, 3, 8, -72);
    }

    pub(in crate::zelda_rtl) fn magic_shop_assistant_spawn_red_cauldron(&mut self, k: usize) {
        self.magic_shop_assistant_spawn_item(k, 4, -88, -72);
    }

    pub(super) fn magic_shop_assistant_spawn_item(&mut self, k: usize, subtype: u8, x_off: i16, y_off: i16) {
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(k, 0xe9, &mut info);
        assert!(
            j >= 0,
            "MagicShopAssistant spawn expected Sprite_SpawnDynamically to succeed"
        );
        let j = j as usize;
        self.sprite_slot_view_mut(j).set_subtype2(subtype);
        self.sprite_set_x(j, info.r0_x.wrapping_add(x_off as u16));
        self.sprite_set_y(j, info.r2_y.wrapping_add(y_off as u16));
        let mut slot = self.sprite_slot_view_mut(j);
        slot.set_flags4(3);
        slot.or_deflection_bits(0x20);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_mini_moldorm_bounce(&mut self, k: usize) {
        // $1D:F277..F2A4: complete entry only. CPU-boundary store-range
        // resumes keep their independent instruction ownership.


        self.sprite_prep_mini_moldorm_bounce_prefix(k, 128);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_mini_moldorm_bounce_prefix(
        &mut self,
        k: usize,
        completed_stores: u8,
    ) {
        self.sprite_prep_mini_moldorm_bounce_store_range(k, 0, completed_stores);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_mini_moldorm_bounce_from(&mut self, k: usize, completed_stores: u8) {
        self.sprite_prep_mini_moldorm_bounce_store_range(k, completed_stores, 128);
    }

    pub(super) fn sprite_prep_mini_moldorm_bounce_store_range(
        &mut self,
        k: usize,
        start_store: u8,
        end_store: u8,
    ) {
        assert!(start_store <= end_store && end_store <= 128);
        let x = self.sprite_slot_view(k).x();
        let y = self.sprite_slot_view(k).y();
        for store in start_store..end_store {
            let history_slot = 32 * k + usize::from(store / 4);
            self.moldorm_history_mut(history_slot)
                .set_position_component(store & 3, x, y);
        }
    }

    pub(in crate::zelda_rtl) fn sprite_prep_bomber(&mut self, k: usize) {
        let mut sprite = self.sprite_slot_view_mut(k);
        sprite.set_z(16);
        sprite.set_subtype(254);
    }

    pub(in crate::zelda_rtl) fn sprite_prep_bomb_shoppe(&mut self, k: usize) {
        self.sprite_slot_view_mut(k).increment_ignore_projectile();

        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(k, 0xb5, &mut info);
        if j >= 0 {
            let j = j as usize;
            self.sprite_set_x(j, info.r0_x.wrapping_sub(24));
            self.sprite_set_y(j, info.r2_y.wrapping_sub(24));
            let mut slot = self.sprite_slot_view_mut(j);
            slot.set_subtype2(1);
            slot.set_ignore_projectile(1);
        }

        if self.game_state.inventory.player_resources.crystal_flags() & 5 == 5
            && self
                .game_state
                .inventory
                .save_progress
                .progress_indicator_3()
                & 32
                != 0
        {
            let mut info = SpriteSpawnInfo::default();
            let j = self.sprite_spawn_dynamically(k, 0xb5, &mut info);
            if j >= 0 {
                let j = j as usize;
                self.sprite_set_x(j, info.r0_x.wrapping_sub(56));
                self.sprite_set_y(j, info.r2_y.wrapping_sub(24));
                let mut slot = self.sprite_slot_view_mut(j);
                slot.set_subtype2(2);
                slot.set_ignore_projectile(2);
            }
        }
    }

    pub(in crate::zelda_rtl) fn bomb_shop_clerk_exhalation(&mut self, k: usize) {
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(k, 0xb5, &mut info);
        if j >= 0 {
            let j = j as usize;
            self.sprite_set_x(j, info.r0_x.wrapping_add(4));
            self.sprite_set_y(j, info.r2_y.wrapping_add(16));
            let mut slot = self.sprite_slot_view_mut(j);
            slot.set_subtype2(3);
            slot.set_ignore_projectile(3);
            slot.set_z(4);
            slot.set_z_velocity((-12i8) as u8);
            slot.set_delay_main(23);
            slot.and_flags3(!0x11u8);
        }
    }

    pub(in crate::zelda_rtl) fn archery_game_guy_show_msg(&mut self, k: usize, msg: i32) {
        self.game_state.messaging.dialogue_message_index.set_value(msg as u16);
        self.sprite_show_message_minimal_c();
        self.sprite_slot_view_mut(k).set_delay_main(0);
    }

    pub(in crate::zelda_rtl) fn sprite_65_archery_game(&mut self, k: usize) {
        let arrows = self.sprite_slot_view(k).subtype();
        self.game_state.inventory.player_resources.set_arrows(arrows);
        if self.sprite_slot_view(k).a() == 0 {
            self.archery_game_host(k);
        } else {
            self.sprite_good_or_bad_archery_target(k);
        }
    }

    pub(in crate::zelda_rtl) fn archery_game_host(&mut self, k: usize) {
        const OFFER_GAME: u8 = 0;
        const CHECK_PAYMENT: u8 = 1;
        const RUN_GAME: u8 = 2;
        const CHECK_REPLAY: u8 = 3;

        if self.game_state.archery_game.arrows_left() == 0 {
            self.game_state.archery_game.increment_out_of_arrows();
        }
        self.archery_game_guy_draw(k);
        if self.sprite_return_if_inactive(k) {
            return;
        }
        self.sprite_slot_view_mut(k).set_flags4(0);
        if self.sprite_check_damage_to_link_same_layer(k) {
            self.sprite_nullify_hookshot_drag();
            self.follower_link_state_mut().set_speed_setting(0);
            self.link_cancel_dash();
        }
        if self.sprite_slot_view(k).delay_main() != 0 {
            if self.sprite_slot_view(k).delay_main() & 7 == 0 {
                self.sprite_sfx_queue_sfx2_with_pan(k, 0x11);
            }
            let graphics = (self.sprite_slot_view(k).delay_main() & 4) >> 2;
            self.sprite_slot_view_mut(k).set_graphics(graphics);
        } else {
            let idx = if self.sprite_slot_view(k).ai_state() != OFFER_GAME {
                ((self.game_state.frame.frame_counter >> 5) & 3) as usize
            } else {
                0
            };
            self.sprite_slot_view_mut(k)
                .set_graphics(ARCHERY_GAME_HOST_IDLE_GRAPHICS[idx]);
        }

        match self.sprite_slot_view(k).ai_state() {
            OFFER_GAME => {
                self.sprite_slot_view_mut(k).set_flags4(10);
                if self.sprite_check_damage_to_link_same_layer(k)
                    && self.game_state.player.follower_link.filtered_joypad_l() & 0x80 != 0
                {
                    self.sprite_slot_view_mut(k).set_ai_state(CHECK_PAYMENT);
                    self.archery_game_guy_show_msg(k, 0x85);
                }
            }
            CHECK_PAYMENT | CHECK_REPLAY => {
                if self.multiselect_choice().value() == 0
                    && self.game_state.inventory.player_resources.rupees_goal() >= 20
                {
                    self.sprite_slot_view_mut(k).set_head_direction(0);
                    self.game_state.archery_game.clear_hit_counter();
                    self.sprite_slot_view_mut(k).set_ai_state(RUN_GAME);
                    self.archery_game_guy_show_msg(k, 0x86);
                } else {
                    self.sprite_slot_view_mut(k).set_ai_state(OFFER_GAME);
                    self.archery_game_guy_show_msg(k, 0x87);
                }
            }
            RUN_GAME => self.archery_game_host_proctor_game(k),
            _ => {}
        }
    }

    pub(in crate::zelda_rtl) fn archery_game_host_proctor_game(&mut self, k: usize) {
        if self.sprite_slot_view(k).head_direction() == 0 {
            self.game_state.archery_game.set_arrows_left(5);
            self.sprite_initialize_secondary_item_minigame(2);
            self.sprite_slot_view_mut(k).set_delay_aux1(39);
            let rupees = self.game_state.inventory.player_resources.rupees_goal();
            self.game_state.inventory.player_resources
                .set_rupees_goal(rupees.wrapping_sub(20));
            self.sprite_slot_view_mut(k).increment_head_direction();
        }

        self.oam_allocate_from_region_a(0x34);
        let Some((info_x, info_y, _flags)) = self.sprite_prep_oam_coord_or_double_ret(k) else {
            return;
        };
        let count = if self.sprite_slot_view(k).delay_aux1() != 0 {
            ARCHERY_GAME_HOST_PROCTOR_GAME_SPRITE_COUNTS
                [(self.sprite_slot_view(k).delay_aux1() >> 3) as usize]
        } else {
            self.game_state.archery_game.arrows_left()
        };
        let mut i = (count as i32) * 2 + 7;
        let mut oam = self.game_state.oam.current_pointer_usize();
        while i >= 0 {
            let idx = i as usize;
            self.set_oam_plain_at(
                oam,
                info_x
                    .wrapping_sub(20)
                    .wrapping_add(ARCHERY_GAME_HOST_PROCTOR_GAME_X_OFFSETS[idx] as i16 as u16)
                    .wrapping_add(1) as u8,
                info_y
                    .wrapping_sub(48)
                    .wrapping_add(ARCHERY_GAME_HOST_PROCTOR_GAME_Y_OFFSETS[idx] as i16 as u16)
                    .wrapping_add(1) as u8,
                ARCHERY_GAME_HOST_PROCTOR_GAME_CHARS[idx],
                ARCHERY_GAME_HOST_PROCTOR_GAME_OAM_FLAGS[idx],
                0,
            );
            oam += 4;
            i -= 1;
        }

        let ancillas_active = (0..=4).any(|i| self.ancilla_slot_view(i).is_active());
        if self.game_state.archery_game.arrows_left()
            | self.sprite_slot_view(k).delay_aux4()
            | u8::from(ancillas_active)
            != 0
        {
            return;
        }
        self.sprite_slot_view_mut(k).set_flags4(0x0a);
        // ROM $05:836E
        if self.sprite_check_damage_same_layer_long_marked(k)
            && self.game_state.player.follower_link.filtered_joypad_l() & 0x80 != 0
        {
            self.archery_game_guy_show_msg(k, 0x88);
            self.sprite_slot_view_mut(k).set_ai_state(3);
        }
    }

    pub(in crate::zelda_rtl) fn sprite_good_or_bad_archery_target(&mut self, k: usize) {
        if self.sprite_slot_view(k).a() == 1 {
            if self.sprite_slot_view(k).g() >= 5 {
                self.sprite_slot_view_mut(k).set_b(6);
            }
            self.sprite_slot_view_mut(k).and_flags2(!0x1f);
            let j = if self.sprite_slot_view(k).delay_aux2() != 0 {
                self.sprite_slot_view(k).delay_aux2()
            } else {
                self.sprite_slot_view(k).subtype2() >> 3
            };
            self.sprite_slot_view_mut(k)
                .masked_or_oam_flags(!0x40, (j & 4) << 4);
            self.sprite_workspace_mut().subtract_current_sprite_y_low(3);
            self.sprite_draw_single_large(k);
            if self.sprite_slot_view(k).delay_aux2() != 0 {
                if self.sprite_slot_view(k).delay_aux2() == 96
                    && self.game_state.frame.submodule == 0
                {
                    self.sprite_slot_view_mut(0).set_delay_main(112);
                    let prize = SPRITE_GOOD_OR_BAD_ARCHERY_TARGET_CASH_PRIZE
                        [self.sprite_slot_view(k).b().wrapping_sub(1) as usize]
                        as u16;
                    let rupees = self
                        .game_state
                        .inventory
                        .player_resources
                        .rupees_goal()
                        .wrapping_add(prize);
                    self.game_state.inventory.player_resources.set_rupees_goal(rupees);
                }
                self.sprite_slot_view_mut(k).or_flags2(5);
                self.archery_game_draw_prize(k);
            }
        } else {
            self.sprite_slot_view_mut(k).and_flags2(!0x1f);
            self.sprite_workspace_mut().add_current_sprite_y_low(3);
            self.sprite_draw_single_large(k);
        }
        if self.sprite_return_if_inactive(k) {
            return;
        }

        if self.sprite_slot_view(k).delay_aux3() == 1 {
            self.set_sound_effect_1(0x3c);
        }
        self.sprite_slot_view_mut(k).increment_subtype2();
        self.sprite_move_x(k);
        if self.sprite_slot_view(k).delay_aux1() == 0 {
            let delay_main = self.sprite_slot_view(k).delay_main();
            self.sprite_slot_view_mut(k)
                .set_ignore_projectile(delay_main);
            if self.sprite_slot_view(k).delay_main() == 0 {
                if self.sprite_check_tile_collision(k) != 0 {
                    let mut sprite = self.sprite_slot_view_mut(k);
                    sprite.set_delay_main(16);
                    sprite.set_delay_aux2(0);
                }
            } else if self.sprite_slot_view(k).delay_main() == 1 {
                let graphics = self.sprite_slot_view(k).graphics() as usize;
                let link_x_high = (self.game_state.player.follower_link.x() >> 8) as u8;
                self.sprite_slot_view_mut(k)
                    .set_x_low(ARCHERY_TARGET_RESET_X_LOWS[graphics]);
                let mut sprite = self.sprite_slot_view_mut(k);
                sprite.set_x_high(link_x_high);
                sprite.set_delay_aux1(32);
                sprite.set_g(0);
            }
        }
    }

    pub(in crate::zelda_rtl) fn sprite_prep_bully_and_victim(&mut self, k: usize) {
        self.spawn_bully(k);
        self.sprite_slot_view_mut(k).increment_ignore_projectile();
    }

    pub(in crate::zelda_rtl) fn spawn_bully(&mut self, k: usize) {
        let mut info = SpriteSpawnInfo::default();
        let j = self.sprite_spawn_dynamically(k, 0xb9, &mut info);
        if j >= 0 {
            let j = j as usize;
            self.sprite_set_spawned_coordinates(j, &info);
            let mut slot = self.sprite_slot_view_mut(j);
            slot.set_subtype2(2);
            slot.set_head_direction(k as u8);
            slot.set_ignore_projectile(1);
        }
    }

    pub(in crate::zelda_rtl) fn ball_guy_play_bounce_noise(&mut self, k: usize) {
        self.sprite_sfx_queue_sfx3_with_pan(k, 0x32);
    }
}
