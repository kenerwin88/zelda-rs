// Methods ported from zelda3/src/overworld.c and included inside ZeldaState.

use super::*;
use crate::game_state::constants::DUNG_BG2;
use crate::types::{sign16, Point16U};

mod overworld_shared;
use overworld_shared::*;

const TURTLE_ROCK_ENTRANCE_DRAW_POSITIONS: [u16; 16] = [
    0x099e, 0x09a0, 0x09a2, 0x09a4, 0x0a1e, 0x0a20, 0x0a22, 0x0a24, 0x0a9e, 0x0aa0, 0x0aa2, 0x0aa4,
    0x0b1e, 0x0b20, 0x0b22, 0x0b24,
];
const MIRE_ENTRANCE_BODY_POSITIONS: [u16; 12] = [
    0x0622, 0x0624, 0x0626, 0x0628, 0x06a2, 0x06a4, 0x06a6, 0x06a8, 0x0722, 0x0724, 0x0726, 0x0728,
];
const MIRE_ENTRANCE_MASK_BITS: [u8; 26] = [
    0xff, 0xf7, 0xf7, 0xfb, 0xee, 0xee, 0xee, 0xee, 0xee, 0xee, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa,
    0xaa, 0x88, 0x88, 0x88, 0x88, 0x80, 0x80, 0x80, 0x80, 0x80,
];
const OVERWORLD_RAIN_X_OFFSETS: [u8; 4] = [1, 0, 1, 0];
const OVERWORLD_RAIN_Y_OFFSETS: [u8; 4] = [0, 17, 0, 17];
const OVERWORLD_SCREEN_TRANSITION_DIRECTION_BITS: [u8; 4] = [8, 4, 2, 1];
const OVERWORLD_SECRET_TILE_BY_TYPE: [u16; 4] = [0x0dcc, 0x0212, 0xffff, 0x0db4];
const LW_TURTLE_ROCK_PEG_POSITIONS: [u16; 3] = [0x0826, 0x05a0, 0x081a];
const PACKED_ENEMY_DAMAGE_SOURCE_BYTES: usize = 0x800;
const OVERWORLD_DOOR_ANIM_TILES: [u16; 56] = [
    0x0da8, 0x0da9, 0x0daa, 0x0dab, 0x0dac, 0x0dad, 0x0dae, 0x0daf, 0x0db0, 0x0db1, 0x0db2, 0x0db3,
    0x0db6, 0x0db7, 0x0db8, 0x0db9, 0x0dba, 0x0dbb, 0x0dbc, 0x0dbd, 0x0dcd, 0x0dce, 0x0dcf, 0x0dd0,
    0x0dd3, 0x0dd4, 0x0dd5, 0x0dd6, 0x0dd7, 0x0dd8, 0x0dd9, 0x0dda, 0x0dd1, 0x0dd2, 0x0dd3, 0x0dd4,
    0x0dd1, 0x0dd2, 0x0dd7, 0x0dd8, 0x0918, 0x0919, 0x091a, 0x091b, 0x0ddb, 0x0ddc, 0x0ddd, 0x0dde,
    0x0dd1, 0x0dd2, 0x0ddb, 0x0ddc, 0x0e21, 0x0e22, 0x0e23, 0x0e24,
];

impl ZeldaState {
    pub fn parity_probe_overworld_screen(&mut self, screen: u16) -> u16 {
        self.set_indoor_flag(0);
        self.set_overworld_area_index_word(screen);
        self.set_overworld_screen_word(screen);
        self.overworld_load_new_screen_properties();
        u16::from(self.game_state.world.location.overworld_screen_index())
    }

    pub fn parity_probe_overworld_screen_and_build_map(&mut self, screen: u16) -> u16 {
        self.set_indoor_flag(0);
        self.set_overworld_area_index_word(screen);
        self.set_overworld_screen_word(screen);
        self.overworld_load_new_screen_properties();
        let sc = self.game_state.world.location.overworld_screen_index();
        self.DecompressAnimatedOverworldTiles(0x5e);
        self.InitializeTilesets();
        self.OverworldLoadScreensPaletteSet();
        self.overworld_load_palettes(
            self.GetOverworldBgPalette(sc),
            self.overworld_config_table().sprite_palette(sc as usize),
        );
        self.palette_set_ow_bg_color();
        self.overworld_load_palettes_inner();
        for i in 0..0x100usize {
            self.ppu.cgram[i] = read_le_u16(&self.ram, MAIN_PALETTE_BUFFER + i * 2);
        }
        self.commit_palette_provenance_cgram();
        self.overworld_load_and_build_screen();
        u16::from(self.game_state.world.location.overworld_screen_index())
    }

    pub fn parity_probe_overworld_bg2_map8_entry(&self, tile_index: usize) -> u16 {
        self.game_state
            .dungeon
            .bg2_attributes
            .bg2_attr_word(tile_index * 2)
    }

    /// ROM: `Module08_OverworldLoad`
    pub(super) fn module08_overworld_load(&mut self) {
        match self.game_state.frame.submodule {
            0 => self.pre_overworld_load_properties(),
            1 => self.pre_overworld_load_overlays(),
            2 => self.module08_02_load_and_advance(),
            submodule => panic!("Module08_OverworldLoad invalid submodule_index: {submodule}"),
        }
    }

    /// ROM: `PreOverworld_LoadProperties`
    pub(super) fn pre_overworld_load_properties(&mut self) {
        if self.game_state.frame.main_module == 8 {
            self.pacing.arm_area_transition_hold();
        }
        self.set_color_window_selection(0x82);
        self.dungeon_environment_mut()
            .clear_somaria_block_bg_check_flag();
        self.AdjustLinkBunnyStatus();
        if self.game_state.frame.main_module == 8 {
            self.LoadOverworldFromDungeon();
        } else {
            self.LoadOverworldFromSpecialOverworld();
        }
        self.overworld_set_song_list();
        self.game_state.inventory.player_resources.set_keys(0xff);
        self.hud_refill_logic();

        let world_location = &self.game_state.world.location;
        let sc = world_location.overworld_screen_index();
        let dr = world_location.dungeon_room_index();
        let (xt, ow_anim_tiles) = pre_overworld_music_selection(
            sc,
            dr,
            self.game_state.system_signals.queued_music_control(),
            self.game_state.inventory.save_progress.progress_indicator(),
            self.game_state
                .world
                .transient
                .savegame_has_master_sword_flags(),
            self.game_state.inventory.save_progress.dark_world_state(),
            self.game_state.inventory.items.moon_pearl(),
        );

        self.set_queued_music_control(xt);
        self.DecompressAnimatedOverworldTiles(ow_anim_tiles);
        self.InitializeTilesets();
        self.OverworldLoadScreensPaletteSet();
        self.overworld_load_palettes(
            self.GetOverworldBgPalette(sc),
            self.overworld_config_table().sprite_palette(sc as usize),
        );
        self.palette_set_ow_bg_color();
        if self.game_state.frame.main_module == 8 {
            self.overworld_load_palettes_inner();
        } else {
            self.special_overworld_copy_palettes_to_cache();
        }
        self.overworld_set_fixed_col_and_scroll();
        self.set_overworld_fixed_color_adjustment(0);
        self.follower_initialize();

        if sc & 0x3f == 0 {
            self.decode_animated_sprite_tile_variable(0x1e);
        }
        self.set_saved_module_for_menu(9);
        self.sprite_begin_reload_all_overworld();
        self.sprite_finish_reload_all_overworld();
        if sc & 0x40 == 0 {
            self.sprite_initialize_mirror_portal();
        }
        let ambient_sound_effect =
            if self.game_state.inventory.save_progress.progress_indicator() < 2 {
                1
            } else {
                5
            };
        self.set_ambient_sound_effect(ambient_sound_effect);
        if self.game_state.sprites.follower_runtime.indicator() == 6 {
            self.follower_state_mut().set_indicator(0);
        }

        self.follower_link_state_mut().clear_doorway_state();
        self.follower_link_state_mut().set_button_mask_b_y(0);
        self.follower_link_state_mut().clear_button_b_frames();
        self.follower_link_state_mut().clear_direction_lock();
        self.follower_link_state_mut().set_speed_setting(0);
        self.follower_link_state_mut().clear_movement_velocity();
        self.follower_link_state_mut()
            .clear_water_ripple_or_grass_state();
        self.dungeon_reset_torch_background_and_player_inner();
        if self.game_state.inventory.items.moon_pearl() == 0
            && self.game_state.inventory.save_progress.dark_world_state() != 0
        {
            self.follower_link_state_mut().set_bunny_state(1);
            self.follower_link_state_mut().set_handler_state(23);
            self.load_gear_palettes_bunny();
        }
        self.set_bg_mode(9);
        self.dungeon_torch_mut().clear_lights_out_request();
        self.game_state.dungeon.room_load.set_header_collision(0);
        self.follower_link_state_mut().clear_lower_level_states();
        self.increment_submodule();
        self.increment_hud_update_flag();
        self.game_state.dungeon.savegame_state
            .clear_savegame_state_bits();
        self.LoadOWMusicIfNeeded();
    }

    pub(super) fn LoadOverworldFromDungeon(&mut self) {


        self.set_indoor_flag(0);
        self.dungeon_torch_mut().clear_dungeon_dark_with_lantern();
        self.set_overworld_fixed_color_adjustment(0);
        self.game_state.inventory.save_progress.set_palace_index_x2(0xff);
        self.memorized_tile_mut().clear_count();

        let room = self.game_state.world.location.dungeon_room();

        if room != 0x0104 && (0x0100..0x0180).contains(&room) {

            self.LoadCachedEntranceProperties();

        } else {

            let exit_screen = self
                .asset_raw(130)
                .expect("LoadOverworldFromDungeon missing kExitData_ScreenIndex asset")
                .to_vec();
            let exit_rooms = self
                .asset_raw(131)
                .expect("LoadOverworldFromDungeon missing kExitDataRooms asset")
                .to_vec();
            let exit_map16_src = self
                .asset_raw(132)
                .expect("LoadOverworldFromDungeon missing kExitData_Map16LoadSrcOff asset")
                .to_vec();
            let exit_scroll_x = self
                .asset_raw(133)
                .expect("LoadOverworldFromDungeon missing kExitData_ScrollX asset")
                .to_vec();
            let exit_scroll_y = self
                .asset_raw(134)
                .expect("LoadOverworldFromDungeon missing kExitData_ScrollY asset")
                .to_vec();
            let exit_x = self
                .asset_raw(135)
                .expect("LoadOverworldFromDungeon missing kExitData_XCoord asset")
                .to_vec();
            let exit_y = self
                .asset_raw(136)
                .expect("LoadOverworldFromDungeon missing kExitData_YCoord asset")
                .to_vec();
            let exit_camera_x = self
                .asset_raw(137)
                .expect("LoadOverworldFromDungeon missing kExitData_CameraXScroll asset")
                .to_vec();
            let exit_camera_y = self
                .asset_raw(138)
                .expect("LoadOverworldFromDungeon missing kExitData_CameraYScroll asset")
                .to_vec();
            let exit_normal_door = self
                .asset_raw(139)
                .expect("LoadOverworldFromDungeon missing kExitData_NormalDoor asset")
                .to_vec();
            let exit_fancy_door = self
                .asset_raw(140)
                .expect("LoadOverworldFromDungeon missing kExitData_FancyDoor asset")
                .to_vec();
            let exit_scroll_up_seed = self
                .asset_raw(141)
                .expect("LoadOverworldFromDungeon missing kExitData_Unk1 asset")
                .to_vec();
            let exit_scroll_left_seed = self
                .asset_raw(142)
                .expect("LoadOverworldFromDungeon missing kExitData_Unk3 asset")
                .to_vec();

            let k = (0..79)
                .rev()
                .find(|&k| {


                    let matched = read_word_from_slice(&exit_rooms, k * 2) == room;

                    matched
                })
                .unwrap_or_else(|| {
                    panic!("LoadOverworldFromDungeon missing exit data for room {room:#06x}")
                });


            for (_pc, _base) in [(0x02e4dd, 0xdf15), (0x02e4ea, 0xdfb3),
                (0x02e4f7, 0xe051), (0x02e4fc, 0xe0ef), (0x02e501, 0xde77),
                (0x02e51d, 0xe18d), (0x02e528, 0xe22b), (0x02e538, 0xe367),
                (0x02e53e, 0xe405)] {

            }
            for (_pc, _base) in [(0x02e549, 0xde28), (0x02e556, 0xe2c9)] {

            }


            let scroll_y = read_word_from_slice(&exit_scroll_y, k * 2);
            self.set_bg1_bg2_v_live_and_copy(scroll_y);
            let scroll_x = read_word_from_slice(&exit_scroll_x, k * 2);
            self.set_bg1_bg2_h_live_and_copy(scroll_x);

            let link_y = read_word_from_slice(&exit_y, k * 2);
            let link_x = read_word_from_slice(&exit_x, k * 2);
            self.follower_link_state_mut().set_y(link_y);
            self.follower_link_state_mut().set_x(link_x);

            let src = read_word_from_slice(&exit_map16_src, k * 2);
            self.set_overworld_map16_src_off(src);
            self.set_overworld_map16_y_unit((src.wrapping_sub(0x400) & 0x0f80) >> 7);
            self.set_overworld_map16_dst_off((src.wrapping_sub(0x10) & 0x003e) >> 1);

            let camera_y = read_word_from_slice(&exit_camera_y, k * 2);
            self.set_camera_y_coord_scroll_low(camera_y);
            self.set_camera_y_coord_scroll_hi(camera_y.wrapping_sub(2));
            let camera_x = read_word_from_slice(&exit_camera_x, k * 2);
            self.set_camera_x_coord_scroll_low(camera_x);
            self.set_camera_x_coord_scroll_hi(camera_x.wrapping_sub(2));

            // C does `write_le_u16(LINK_DIRECTION_FACING, 2)` — a 16-bit store to 0x2f that also
            // zeroes the high byte at 0x30 (= LINK_Y_VELOCITY, mode-reused). set_facing only writes
            // the 0x2f byte, so clear LINK_Y_VELOCITY too to match (else a stale Link Y-velocity
            // lingers through the special-area exit, f241475).
            self.follower_link_state_mut().set_facing(2);
            self.follower_link_state_mut().set_y_velocity(0);
            let entrance_value = read_word_from_slice(&exit_normal_door, k * 2);
            let big_rock_starting_address = read_word_from_slice(&exit_fancy_door, k * 2);
            self.set_ow_entrance_value(entrance_value);
            self.game_state.dungeon.object_tracking
                .set_big_rock_starting_address(big_rock_starting_address);
            let screen = exit_screen[k] as u16;
            self.set_overworld_area_index_word(screen);
            self.set_overworld_screen_word(screen);

            let scroll_up_seed = exit_scroll_up_seed[k] as i8 as i16 as u16;
            let scroll_left_seed = exit_scroll_left_seed[k] as i8 as i16 as u16;
            self.set_overworld_scroll_up_counter(scroll_up_seed);
            self.set_overworld_scroll_left_counter(scroll_left_seed);
            self.set_overworld_scroll_down_counter(scroll_up_seed.wrapping_neg());
            self.set_overworld_scroll_right_counter(scroll_left_seed.wrapping_neg());
        }

        self.overworld_load_new_screen_properties_from(true);
    }

    fn overworld_enter_special_area_before_palettes(&mut self) -> (u8, u8, u8) {
        self.memorized_tile_mut().clear_count();
        self.save_spexit_area_index();
        self.save_spexit_tm_copy();
        self.save_special_exit_bg2_live_scroll();
        self.special_exit_position_mut().store_from_player();
        self.save_spexit_camera_coords();
        let overworld_screen = self.game_state.world.location.overworld_screen();
        self.set_special_exit_screen_index(overworld_screen);
        let map16 = self.game_state.world.overworld.map16.active_load;
        self.store_overworld_spexit_map16_src_off(map16.src_off);
        let top = self.game_state.world.room_bounds.packed_top();
        let bottom = self.game_state.world.room_bounds.packed_bottom();
        let left = self.game_state.world.room_bounds.packed_left();
        let right = self.game_state.world.room_bounds.packed_right();
        self.set_special_exit_room_bounds(top, bottom, left, right);
        self.copy_spexit_scroll_targets();
        self.copy_spexit_scroll_counters();
        self.game_state.world.palette_theme
            .save_special_exit_tile_themes();
        self.sprite_system_mut().save_special_exit_graphics_index();

        self.LoadOverworldFromDungeon();
        if self.game_state.world.location.dungeon_room() == 0x1010 {
            self.set_dungeon_room(0x182);
        }

        let room_bak = self.game_state.world.location.dungeon_room_index();
        self.decrement_dungeon_room_index_by(0x80);
        let i = self.game_state.world.location.dungeon_room_index() as usize;
        self.follower_link_state_mut()
            .set_facing(SPECIAL_EXIT_DIRECTIONS[i]);
        self.reset_incremental_vram_upload_counter();
        self.sprite_system_mut()
            .set_graphics_index(SPECIAL_EXIT_SPRITE_GRAPHICS[i]);
        self.game_state.world.palette_theme
            .set_aux_tile_theme_index(SPECIAL_EXIT_AUX_GRAPHICS[i]);
        (
            room_bak,
            SPECIAL_EXIT_BG_PALETTES[i],
            SPECIAL_EXIT_SPRITE_PALETTES[i],
        )
    }

    fn overworld_enter_special_area_after_palettes(&mut self, room_bak: u8) {
        let j = (self.game_state.world.location.dungeon_room_index() & 0x3f) as usize;
        self.set_overworld_offset_base_y(SPECIAL_EXIT_TOP_BOUNDS[j]);
        self.set_overworld_offset_base_x(SPECIAL_EXIT_LEFT_EDGE_OF_MAP[j] >> 3);
        self.set_overworld_offset_mask_y(0x03f0);
        self.set_overworld_offset_mask_x(0x03f0 >> 3);

        let k = (self.game_state.world.location.dungeon_room_index() & 0x7f) as usize;
        self.room_bounds_mut().set_packed_bounds(
            SPECIAL_EXIT_TOP_BOUNDS[k],
            SPECIAL_EXIT_BOTTOM_BOUNDS[k],
            SPECIAL_EXIT_LEFT_BOUNDS[k],
            SPECIAL_EXIT_RIGHT_BOUNDS[k],
        );
        self.set_up_down_scroll_target(SPECIAL_EXIT_SCROLL_Y_START[k]);
        self.set_up_down_scroll_target_end(SPECIAL_EXIT_SCROLL_Y_END[k]);
        self.set_left_right_scroll_target(SPECIAL_EXIT_SCROLL_X_START[k]);
        self.set_left_right_scroll_target_end(SPECIAL_EXIT_SCROLL_X_END[k]);

        self.set_dungeon_room_index(room_bak);
        self.palette_special_ow();
    }

    /// ROM: `Overworld_EnterSpecialArea`
    pub(super) fn overworld_enter_special_area(&mut self) {
        let (room_bak, bg_palette, sprite_palette) =
            self.overworld_enter_special_area_before_palettes();
        self.overworld_load_palettes(bg_palette, sprite_palette);
        self.overworld_enter_special_area_after_palettes(room_bak);
    }

    pub(super) fn GetOverworldBgPalette(&self, idx: u8) -> u8 {
        self.asset_raw(109)
            .expect("GetOverworldBgPalette missing kOverworldBgPalettes asset")[idx as usize]
    }

    /// ROM: `Overworld_SetFixedColAndScroll`
    pub(super) fn overworld_set_fixed_col_and_scroll(&mut self) {
        self.set_sub_screen_layers(0);
        let si = self.game_state.world.location.overworld_screen_index() as u16;
        let mut p = 0x19c6;
        if si == 0x80 {
            if self.game_state.world.location.dungeon_room() == 0x181 {
                self.set_sub_screen_layers(1);
                p = if si & 0x40 != 0 { 0x2a32 } else { 0x2669 };
            }
        } else if si != 0x81 {
            p = 0;
            if si != 0x5b && (si & 0xbf) != 3 && (si & 0xbf) != 5 && (si & 0xbf) != 7 {
                p = if si & 0x40 != 0 { 0x2a32 } else { 0x2669 };
            }
        }
        self.set_main_color_constant(0, p);
        self.set_aux_color_constant(0, p);
        self.set_main_color_constant(32, p);
        self.set_aux_color_constant(32, p);
        self.set_fixed_color_red(0x20);
        self.set_fixed_color_green(0x40);
        self.set_fixed_color_blue(0x80);
        if si != 0 && si != 0x40 && si != 0x5b {
            if si == 0x70 {
                self.set_sub_screen_layers(1);
                self.increment_cgram_update_flag();
                return;
            }
            let cv = if si == 3 || si == 5 || si == 7 {
                0x8c4c26
            } else if si == 0x43 || si == 0x45 {
                0x874a26
            } else {
                self.increment_cgram_update_flag();
                return;
            };
            self.set_fixed_color_red(cv as u8);
            self.set_fixed_color_green((cv >> 8) as u8);
            self.set_fixed_color_blue((cv >> 16) as u8);
        }
        if self.game_state.frame.submodule != 4 {
            self.copy_bg2_live_to_bg1_live();
            if (si & 0x3f) == 0x1b {
                let bg2_hofs = self.game_state.display.ppu_scroll_copy.bg2_h_copy2();
                let y = (bg2_hofs.wrapping_sub(0x0778) as i16) >> 1;
                self.set_bg1_h_copy2(bg2_hofs.wrapping_sub(y as u16));

                let mut a = self.game_state.display.ppu_scroll_copy.bg1_v_copy2();
                if a >= 0x06c0 {
                    a = a.wrapping_sub(0x0600) & 0x03ff;
                    let value = if a < 0x0180 {
                        (a >> 1) | 0x0600
                    } else {
                        0x06c0
                    };
                    self.set_bg1_y(value);
                } else {
                    self.set_bg1_y(((a & 0x00ff) >> 1) | 0x0600);
                }
            }
        } else if (si & 0x3f) == 0x1b {
            let value = if self.edge_transition_direction_bits() != 8 {
                0x0838
            } else {
                self.game_state.display.ppu_scroll_copy.bg2_h_copy2()
            };
            self.set_bg1_x(value);
            self.set_bg1_y(0x06c0);
        }
        self.set_sub_screen_layers(1);
        self.increment_cgram_update_flag();
    }

    /// ROM: `Ancilla_TerminateWaterfallSplashes`
    pub(super) fn ancilla_terminate_waterfall_splashes(&mut self) {
        if self.game_state.world.location.overworld_screen_index() == 0x0f {
            for i in (0..=4).rev() {
                if self.ancilla_slot_view(i).ancilla_type() == 0x41 {
                    self.ancilla_slot_view_mut(i).clear();
                }
            }
        }
    }

    /// ROM: `Module09_LoadAuxGFX`
    pub(super) fn module09_load_aux_gfx(&mut self) {
        self.module09_load_aux_gfx_prefix();
        self.complete_module09_load_aux_gfx();
    }

    /// The synchronous writes `Module09_LoadAuxGFX` performs before its long
    /// decompression.
    fn module09_load_aux_gfx_prefix(&mut self) {
        // $02:AB88..ABAC: four event-bit read/mask/write triples.

        self.clear_overworld_event_bits(0x3b, 0x20);
        self.clear_overworld_event_bits(0x7b, 0x20);

        let saved267 = self.saved_room_flags(267) & !0x0080;
        let saved40 = self.saved_room_flags(40) & !0x0100;
        self.set_saved_room_flags(267, saved267);
        self.set_saved_room_flags(40, saved40);
    }

    pub(super) fn complete_module09_load_aux_gfx(&mut self) {
        // $02:ABB0..ABC5: two JSLs, request stores, submodule INC, RTS.

        self.LoadTransAuxGFX();
        self.PrepTransAuxGfx();
        self.set_core_update_disable_flag(9);
        self.set_pending_nmi_subroutine(9);
        self.increment_submodule();
    }

    /// The cheap prefix of `Overworld_LoadOverlays2`. Returns `true` when the
    /// source's special-area `getout` path already finished the whole call
    /// (sub-screen layers cleared, submodule advanced) so the caller must not
    /// run `finish_overworld_load_overlays` (route host 1568434: the credits'
    /// master-sword grove scene advanced the submodule twice).
    fn prepare_overworld_load_overlays(&mut self) -> bool {


        let overworld_screen = self.game_state.world.location.overworld_screen();
        self.set_prev_screen_index_word(overworld_screen);
        self.store_overworld_prev_map16_load_state(
            self.game_state.world.overworld.map16.active_load,
        );
        let screen_transition = self.screen_transition();
        self.set_previous_screen_transition(screen_transition);
        self.save_previous_screen_transition_direction_bits();

        self.clear_overlay_index_word();
        self.clear_bg1_scroll_subpixels();

        let si = u16::from(self.game_state.world.location.overworld_screen_index());
        let mut xv;
        if si >= 0x80 {

            xv = 0x97;
            let room = self.game_state.world.location.dungeon_room();
            if room == 0x0180 {

                if self.game_state.world.overworld.event_info.event_info(0x80) & 0x40 != 0 {

                    self.set_sub_screen_layers(0);
                    self.increment_submodule();
                    return true;
                }

            } else if room == 0x0181 {

                xv = 0x94;
            } else if room == 0x0189 {


                xv = 0x93;
            } else {


                if room == 0x0182 || room == 0x0183 {

                    self.set_ambient_sound_effect(1);
                }

                self.set_sub_screen_layers(0);
                self.increment_submodule();
                return true;
            }
        } else if (si & 0x3f) == 0 {

            if si & 0x40 != 0 {   }
            else {

                if self.game_state.world.overworld.event_info.event_info(0x80) & 0x40 != 0 {  }
            }
            xv = if (si & 0x40) == 0
                && self.game_state.world.overworld.event_info.event_info(0x80) & 0x40 != 0
            {
                0x9e
            } else {
                0x9d
            };
        } else if matches!(si, 0x03 | 0x05 | 0x07) {


            xv = 0x95;
        } else if matches!(si, 0x43 | 0x45 | 0x47) {

            for _pc in [0x02afc3, 0x02afcd, 0x02afd2, 0x02afd7] {  }

            xv = 0x9c;
        } else if si == 0x70 {

            for _pc in [0x02afc3, 0x02afcd, 0x02afd2, 0x02afd7, 0x02afdf, 0x02afe4, 0x02afe9, 0x02afee] {  }
            xv = 0x9c;
            if self.game_state.world.overworld.event_info.event_info(0x70) & 0x20 == 0 {

                xv = 0x9f;
            }
        } else {

            for _pc in [0x02afc3, 0x02afcd, 0x02afd2, 0x02afd7, 0x02afdf, 0x02afe4, 0x02afe9] {  }

            if self.game_state.inventory.save_progress.progress_indicator() < 2 {  }
            xv = if self.game_state.inventory.save_progress.progress_indicator() < 2 {
                0x9f
            } else {
                0x96
            };
        }


        self.set_overworld_map16_src_off(0x0390);
        self.set_overlay_index_word(xv);
        self.set_overworld_screen_word(xv);
        let src = self.overworld_map16_src_off();
        self.set_overworld_map16_y_unit((src.wrapping_sub(0x400) & 0x0f80) >> 7);
        self.set_overworld_map16_dst_off((src.wrapping_sub(0x10) & 0x003e) >> 1);
        self.clear_screen_transition();
        self.clear_edge_transition_direction_bits();
        self.clear_screen_transition_direction_bits_word();
        self.set_color_window_selection(0x82);
        self.set_main_screen_layers(0x16);
        self.set_sub_screen_layers(1);
        let ambient_sound_effect = self
            .overworld_config_table()
            .music(self.game_state.world.location.overworld_screen_index() as usize)
            >> 4;
        self.set_ambient_sound_effect(ambient_sound_effect);

        if matches!(xv, 0x97 | 0x94 | 0x93 | 0x9d | 0x9e | 0x9f) {
            let _branch = match xv { 0x97 => 0x02b054, 0x94 => 0x02b058, 0x93 => 0x02b05c,
                0x9d => 0x02b060, 0x9e => 0x02b064, _ => 0x02b068 };
            for _pc in [0x02b056, 0x02b05a, 0x02b05e, 0x02b062, 0x02b066] {

            }

            self.set_color_math_control(0x72);
        } else {
            for _pc in [0x02b056, 0x02b05a, 0x02b05e, 0x02b062, 0x02b066, 0x02b06a] {  }
            if xv == 0x95 {  }
            else {  if xv == 0x9c {  }
                else {

                    let _prev = self.game_state.world.region.prev_screen_index_byte();

                }
            }
            let prev = self.game_state.world.region.prev_screen_index_byte();
            if xv == 0x95
                || xv == 0x9c
                || prev == 0x5b
                || (prev == 0x1b
                    && (self.game_state.frame.submodule == 35
                        || self.game_state.frame.submodule == 44))
            {
                self.set_color_math_control(0x20);
            } else {
                self.set_sub_screen_layers(0);
                self.set_color_math_control(0x20);
            }
        }

        false
    }

    pub(super) fn finish_overworld_load_overlays(&mut self) {
        self.LoadOverworldOverlay();
        self.finish_overworld_load_overlays_suffix();
    }

    fn finish_overworld_load_overlays_suffix(&mut self) {


        if self.game_state.world.region.overlay_index() == 0x94 {

            let value = self.game_state.display.ppu_scroll_copy.bg1_v_copy2() | 0x0100;
            self.set_bg1_y(value);
        }


        let overworld_screen = self.game_state.world.region.prev_screen_index_word();
        self.set_overworld_screen_word(overworld_screen);
        self.store_overworld_map16_load_state(self.game_state.world.overworld.map16.previous_load);
        let screen_transition = self.previous_screen_transition();
        self.set_screen_transition(screen_transition);
        self.restore_previous_screen_transition_direction_bits();
    }

    /// ROM: `Overworld_LoadOverlays2`
    pub(super) fn overworld_load_overlays2(&mut self) {
        if self.prepare_overworld_load_overlays() {
            return;
        }
        self.finish_overworld_load_overlays();
    }

    /// ROM: `Overworld_LoadOverlays`
    pub(super) fn overworld_load_overlays(&mut self) {
        self.sprite_initialize_slots();
        self.sprite_reload_all_overworld();
        self.follower_link_state_mut().clear_state_bits();
        self.follower_link_state_mut().clear_picking_throw_state();
        self.set_ambient_sound_effect(5);
        self.overworld_load_overlays2();
    }

    /// ROM: `PreOverworld_LoadOverlays`
    pub(super) fn pre_overworld_load_overlays(&mut self) {
        self.set_ambient_sound_effect(5);
        if self.prepare_overworld_load_overlays() {
            return;
        }
        self.finish_overworld_load_overlays();
    }

    /// ROM: `Overworld_LoadAmbientOverlay`
    pub(super) fn overworld_load_ambient_overlay(&mut self, load_map_data: bool) {
        let saved_offsets = self.begin_overworld_ambient_overlay_map_position();
        if load_map_data {
            self.overworld_draw_quadrants_and_overlays();
        }
        self.finish_overworld_ambient_overlay_map8(saved_offsets);
    }

    pub(super) fn begin_overworld_ambient_overlay_map_position(&mut self) -> (u16, u16, u16) {
        let saved_offsets = (
            self.overworld_map16_src_off(),
            self.overworld_map16_dst_off(),
            self.overworld_map16_y_unit(),
        );
        if self.overworld_map_is_small() {
            self.set_small_overworld_mirror_map_position();
        }
        saved_offsets
    }

    pub(super) fn finish_overworld_ambient_overlay_map8(&mut self, saved_offsets: (u16, u16, u16)) {
        self.Map16ToMap8(OverworldMap16SourcePage::Main, 0);
        self.set_overworld_map16_y_unit(saved_offsets.2);
        self.set_overworld_map16_dst_off(saved_offsets.1);
        self.set_overworld_map16_src_off(saved_offsets.0);
        self.set_pending_nmi_subroutine(4);
        self.set_core_update_disable_flag(4);
        self.increment_submodule();
        self.set_screen_brightness(0);
    }

    /// ROM: `Overworld_LoadAmbientOverlayFalse`
    pub(super) fn overworld_load_ambient_overlay_false(&mut self) {
        self.overworld_load_ambient_overlay(false);
    }

    /// ROM: `Overworld_LoadAndBuildScreen`
    pub(super) fn overworld_load_and_build_screen(&mut self) {
        self.overworld_load_ambient_overlay(true);
    }

    pub(super) fn LoadOverworldOverlay(&mut self) {


        self.overworld_load_load_sub_overlay_map32();
        self.LoadOverworldOverlayAfterMap32();
    }

    fn LoadOverworldOverlayAfterMap32(&mut self) {


        self.Map16ToMap8(OverworldMap16SourcePage::Overlay, 0x1000);

        self.set_pending_nmi_subroutine(4);
        self.set_core_update_disable_flag(4);
        self.increment_submodule();
    }

    pub(super) fn GetMap16toMap8Table(&self) -> Vec<u8> {
        self.asset_raw(70)
            .expect("GetMap16toMap8Table missing kMap16ToMap8 asset")
            .to_vec()
    }

    pub(super) fn LookupInOwEntranceTab(&self, r0: u16, r2: u16) -> bool {
        for i in (0..OVERWORLD_ENTRANCE_PRIMARY_AREA_BY_INDEX.len()).rev() {
            if r0 == OVERWORLD_ENTRANCE_PRIMARY_AREA_BY_INDEX[i]
                && r2 == OVERWORLD_ENTRANCE_SECONDARY_AREA_BY_INDEX[i]
            {
                return true;
            }
        }
        false
    }

    pub(super) fn LookupInOwEntranceTab2(&self, pos: u16) -> i32 {
        let entrance_pos = self
            .asset_raw(125)
            .expect("LookupInOwEntranceTab2 missing kOverworld_Entrance_Pos asset");
        let entrance_area = self
            .asset_raw(124)
            .expect("LookupInOwEntranceTab2 missing kOverworld_Entrance_Area asset");
        for i in (0..=128).rev() {
            if pos == read_word_from_slice(entrance_pos, i * 2)
                && self.game_state.world.region.overworld_area_index_word()
                    == read_word_from_slice(entrance_area, i * 2)
            {
                return i as i32;
            }
        }
        -1
    }

    pub(super) fn CanEnterWithTagalong(&self, e: i32) -> bool {
        let t = self.game_state.sprites.follower_runtime.indicator();
        t == 0 || t == 5 || t == 14 || t == 1 || (t == 7 || t == 8) && e >= 59
    }

    /// ROM: `Module09_Overworld`
    pub(super) fn module09_overworld(&mut self) {
        match self.game_state.frame.submodule {
            0 => self.module09_00_player_control(),
            1 | 15 | 26 | 38 => self.module09_load_aux_gfx(),
            2 | 16 | 27 | 39 => self.overworld_finish_trans_gfx(),
            3 | 17 => self.module09_load_new_map_and_gfx(),
            4 | 18 => self.module09_load_new_sprites(),
            5 | 19 => self.overworld_start_scroll_transition(),
            6 | 20 => self.overworld_run_scroll_transition(),
            7 | 21 => self.overworld_ease_off_scroll_transition(),
            8 => self.overworld_finalize_entry_onto_screen(),
            9 => self.module09_09_open_big_door_from_exiting(),
            10 => self.module09_0a_walk_from_exiting_facing_down(),
            11 => self.module09_0b_walk_from_exiting_facing_up(),
            12 => self.module09_0c_open_big_door(),
            13 | 23 | 36 => self.overworld_start_mosaic_transition(),
            14 => self.pre_overworld_load_overlays(),
            22 | 41 => self.module09_fade_back_in_from_mosaic(),
            24 => self.overworld_func18(),
            25 => self.overworld_func19(),
            28 => self.overworld_func1c(),
            29 => self.overworld_func1d(),
            30 => self.overworld_func1e(),
            31 => self.overworld_func1f(),
            32 => self.overworld_load_overlays2(),
            33 => self.overworld_load_ambient_overlay_false(),
            34 => self.overworld_func22(),
            35 | 44 => self.module09_mirror_warp(),
            37 => self.overworld_load_overlays(),
            40 => self.overworld_load_and_build_screen(),
            42 => self.module09_2a_recover_from_drowning(),
            43 => self.overworld_func2b(),
            45 => self.overworld_weathervane_explosion(),
            46 => self.module09_2e_whirlpool(),
            47 => self.overworld_func2f(),
            submodule => panic!("Module09_Overworld invalid submodule_index: {submodule}"),
        }
        self.complete_module09_overworld_after_submodule();
    }

    pub(super) fn complete_module09_overworld_after_submodule(&mut self) {
        let bg2x = self.game_state.display.ppu_scroll_copy.bg2_h_copy2();
        let bg2y = self.game_state.display.ppu_scroll_copy.bg2_v_copy2();
        let bg1x = self.game_state.display.ppu_scroll_copy.bg1_h_copy2();
        let bg1y = self.game_state.display.ppu_scroll_copy.bg1_v_copy2();
        let offx = self.game_state.world.scroll.bg1_x_offset();
        let offy = self.game_state.world.scroll.bg1_y_offset();

        self.set_bg2_h_live_and_copy(bg2x.wrapping_add(offx));
        self.set_bg2_v_live_and_copy(bg2y.wrapping_add(offy));
        self.set_bg1_h_live_and_copy(bg1x.wrapping_add(offx));
        self.set_bg1_v_live_and_copy(bg1y.wrapping_add(offy));
        self.sprite_main();

        self.set_bg2_x(bg2x);
        self.set_bg2_y(bg2y);
        self.set_bg1_x(bg1x);
        self.set_bg1_y(bg1y);
        self.link_oam_main();
        self.hud_refill_logic();
        self.overworld_overlay_handle_rain();
    }

    /// ROM: `Module09_00_PlayerControl`
    pub(super) fn module09_00_player_control(&mut self) {
        if (self
            .game_state
            .world
            .transient
            .flag_custom_spell_anim_active()
            | self.game_state.player.follower_link.immobilized_flag()
            | self.game_state.player.follower_link.menu_block_flag()
            | self.special_entrance_trigger())
            == 0
        {
            if self.game_state.player.follower_link.filtered_joypad_h() & 0x10 != 0 {
                self.set_overworld_map_state(0);
                self.set_submodule(1);
                self.save_main_module_for_menu();
                self.set_main_module(14);
                return;
            }
            if self.DidPressButtonForMap() {
                self.set_overworld_map_state(0);
                self.set_submodule(7);
                self.save_main_module_for_menu();
                self.set_main_module(14);
                return;
            }
            if self.game_state.player.follower_link.joypad1h_last() & 0x20 != 0 {
                self.DisplaySelectMenu();
                return;
            }
            self.hud_handle_item_switch_inputs();
        }
        if self.special_entrance_trigger() != 0 {
            self.overworld_animate_entrance();
        }
        self.link_main();
        if self.hud_state().super_bomb_indicator_timer() != 0xff {
            self.hud_super_bomb_indicator();
        }
        let area = ((self.game_state.player.follower_link.y() & 0x1e00) >> 5)
            | ((self.game_state.player.follower_link.x() & 0x1e00) >> 8);
        self.set_current_area_of_player_word(area);
        self.graphics_load_chr_half_slot();
        self.overworld_operate_camera_scroll();
        if self.game_state.frame.main_module != 11 {
            self.overworld_use_entrance();
            self.overworld_dw_death_mountain_palette_animation();
            self.OverworldHandleTransitions();
        } else {
            self.ScrollAndCheckForSOWExit();
        }
    }

    /// ROM: `Overworld_UseEntrance`
    pub(super) fn overworld_use_entrance(&mut self) {
        let xc = self.game_state.player.follower_link.x() >> 3;
        let yc = self.game_state.player.follower_link.y().wrapping_add(7);
        let mut pos = ((yc.wrapping_sub(self.game_state.world.scroll.overworld_offset_base_y())
            & self.game_state.world.scroll.overworld_offset_mask_y())
            * 8)
        .wrapping_add(
            xc.wrapping_sub(self.game_state.world.scroll.overworld_offset_base_x())
                & self.game_state.world.scroll.overworld_offset_mask_x(),
        );

        let mut x = self
            .game_state
            .dungeon
            .room_tilemaps
            .bg2_tile_by_byte_pos(pos) as usize
            * 4;
        let map16_to_map8 = self
            .asset_raw(70)
            .expect("Overworld_UseEntrance missing kMap16ToMap8 asset")
            .to_vec();
        if self.game_state.player.follower_link.facing() == 0 {
            let mut a = read_word_from_slice(&map16_to_map8, (x + 1) * 2) & 0x41ff;
            if a == 0x00e9 {
                self.overworld_draw_map16_persist(pos, 0x0da4);
                self.overworld_draw_map16_persist(pos.wrapping_add(2), 0x0da6);
                self.set_sound_effect_2(21);
                self.set_bg_vram_load_mode(1);
                return;
            }
            if a != 0x0149 && a != 0x0169 {
                x = self
                    .game_state
                    .dungeon
                    .room_tilemaps
                    .bg2_tile(((pos >> 1) + 1) as usize) as usize
                    * 4;
                a = read_word_from_slice(&map16_to_map8, x * 2) & 0x41ff;
                if a == 0x40e9 {
                    pos = pos.wrapping_sub(2);
                    self.overworld_draw_map16_persist(pos, 0x0da4);
                    self.overworld_draw_map16_persist(pos.wrapping_add(2), 0x0da6);
                    self.set_sound_effect_2(21);
                    self.set_bg_vram_load_mode(1);
                    return;
                }
                if a == 0x4149 || a == 0x4169 {
                    pos = pos.wrapping_sub(2);
                } else {
                    a = 0;
                }
            }
            if a == 0x0149 || a == 0x0169 || a == 0x4149 || a == 0x4169 {
                self.game_state.dungeon.doors.clear_door_open_counter_low();
                if a & 0x20 != 0 {
                    if self.game_state.inventory.save_progress.progress_indicator() & 0x0f < 3 {
                        self.game_state.dungeon.doors.set_door_open_counter_low(24);
                        self.game_state.dungeon.object_tracking
                            .set_big_rock_starting_address(pos.wrapping_sub(0x80));
                        self.set_sound_effect_2(21);
                        self.set_subsubmodule(0);
                        self.game_state.dungeon.doors.set_door_animation_step_low(0);
                        self.set_submodule(12);
                        return;
                    }
                } else {
                    self.game_state.dungeon.object_tracking
                        .set_big_rock_starting_address(pos.wrapping_sub(0x80));
                    self.set_sound_effect_2(21);
                    self.set_subsubmodule(0);
                    self.game_state.dungeon.doors.set_door_animation_step_low(0);
                    self.set_submodule(12);
                    return;
                }
            }
        }

        if !self.LookupInOwEntranceTab(
            read_word_from_slice(&map16_to_map8, (x + 2) * 2) & 0x01ff,
            read_word_from_slice(&map16_to_map8, (x + 3) * 2) & 0x01ff,
        ) {
            self.set_big_key_door_message_triggered(0);
            return;
        }

        let lx = self.LookupInOwEntranceTab2(pos);
        if lx < 0 {
            return;
        }
        let entrance = self
            .asset_raw(126)
            .expect("Overworld_UseEntrance missing kOverworld_Entrance_Id asset")[lx as usize];
        if self.game_state.sprites.follower_runtime.dropped() == 0
            && (self.game_state.player.follower_link.item_hold_pose() == 1
                || !self.CanEnterWithTagalong(i32::from(entrance).wrapping_sub(1)))
        {
            if self
                .game_state
                .world
                .transient
                .big_key_door_message_triggered()
                == 0
            {
                self.set_big_key_door_message_triggered(1);
                self.game_state.messaging.dialogue_message_index.set_value(5);
                self.main_show_text_message();
            }
        } else {
            self.set_which_entrance(entrance);
            self.follower_link_state_mut().clear_auxiliary_state();
            self.follower_link_state_mut().set_incapacitated_timer(0);
            self.set_main_module(15);
            self.set_saved_module_for_menu(6);
            self.set_submodule(0);
            self.set_subsubmodule(0);
        }
    }

    /// ROM: `Overworld_AnimateEntrance`
    pub(super) fn overworld_animate_entrance(&mut self) {
        let j = self.special_entrance_trigger();
        self.follower_link_state_mut().set_immobilized_flag(j);
        self.set_modal_pause_flag(j);
        self.set_core_update_disable_flag(j);
        match j {
            1 => self.overworld_animate_entrance_palace_of_darkness(),
            2 => self.overworld_animate_entrance_skull(),
            3 => self.overworld_animate_entrance_mire(),
            4 => self.overworld_animate_entrance_turtle_rock(),
            5 => self.overworld_animate_entrance_ganons_tower(),
            _ => panic!("Overworld_AnimateEntrance invalid trigger_special_entrance: {j}"),
        }
    }

    fn entrance_counter_inc_is(&mut self, target: u8) -> bool {
        self.increment_entrance_sequence_counter();
        self.entrance_sequence_counter() == target
    }

    fn entrance_draw_tiles(&mut self, entries: &[(u16, u16)]) {
        for &(pos, tile) in entries {
            self.overworld_draw_map16_persist(pos, tile);
        }
        self.set_bg_vram_load_mode(1);
    }

    /// ROM: `OverworldEntrance_AdvanceAndBoom`
    pub(super) fn overworld_entrance_advance_and_boom(&mut self) {
        self.increment_subsubmodule();
        self.clear_entrance_sequence_counter();
        self.set_sound_effect_1(12);
        self.set_sound_effect_2(7);
    }

    /// ROM: `OverworldEntrance_PlayJingle`
    pub(super) fn overworld_entrance_play_jingle(&mut self) {
        self.set_sound_effect_2(27);
        self.clear_special_entrance_trigger();
        self.set_subsubmodule(0);
        self.clear_core_update_disable_flag();
        self.follower_link_state_mut().clear_immobilized();
        self.clear_modal_pause_flag();
        self.set_bg1_x_offset(0);
        self.set_bg1_y_offset(0);
    }

    /// ROM: `OverworldEntrance_DrawManyTR`
    pub(super) fn overworld_entrance_draw_many_tr(&mut self) {
        for (i, pos) in TURTLE_ROCK_ENTRANCE_DRAW_POSITIONS.into_iter().enumerate() {
            self.overworld_draw_map16_persist(pos, 0x0e78 + i as u16);
        }
        self.set_bg_vram_load_mode(1);
        self.set_core_update_disable_flag(1);
    }

    /// ROM: `Overworld_AnimateEntrance_PoD`
    pub(super) fn overworld_animate_entrance_palace_of_darkness(&mut self) {
        match self.game_state.frame.subsubmodule {
            0 => {
                if !self.entrance_counter_inc_is(0x40) {
                    return;
                }
                self.overworld_entrance_advance_and_boom();
                self.set_overworld_event_bits(0x5e, 0x20);
                self.entrance_draw_tiles(&[
                    (0x01e6, 0x0e31),
                    (0x02ea, 0x0e30),
                    (0x026a, 0x0e26),
                    (0x02ea, 0x0e27),
                ]);
            }
            1 => {
                if !self.entrance_counter_inc_is(0x20) {
                    return;
                }
                self.overworld_entrance_advance_and_boom();
                self.entrance_draw_tiles(&[(0x026a, 0x0e28), (0x02ea, 0x0e29)]);
            }
            2 => {
                if !self.entrance_counter_inc_is(0x20) {
                    return;
                }
                self.overworld_entrance_advance_and_boom();
                self.entrance_draw_tiles(&[(0x026a, 0x0e2a), (0x02ea, 0x0e2b), (0x036a, 0x0e2c)]);
            }
            3 => {
                if !self.entrance_counter_inc_is(0x20) {
                    return;
                }
                self.overworld_entrance_advance_and_boom();
                self.entrance_draw_tiles(&[(0x026a, 0x0e2d), (0x02ea, 0x0e2e), (0x036a, 0x0e2f)]);
            }
            4 => {
                if self.entrance_counter_inc_is(0x20) {
                    self.overworld_entrance_play_jingle();
                }
            }
            _ => {}
        }
    }

    /// ROM: `Overworld_AnimateEntrance_Skull`
    pub(super) fn overworld_animate_entrance_skull(&mut self) {
        let entries: &[(u16, u16)] = match self.game_state.frame.subsubmodule {
            0 => {
                if !self.entrance_counter_inc_is(4) {
                    return;
                }
                &[(0x409 * 2, 0x0e06), (0x40a * 2, 0x0e06)]
            }
            1 => {
                if !self.entrance_counter_inc_is(12) {
                    return;
                }
                &[
                    (0x3c8 * 2, 0x0e07),
                    (0x3c9 * 2, 0x0e08),
                    (0x3ca * 2, 0x0e09),
                    (0x3cb * 2, 0x0e0a),
                ]
            }
            2 => {
                if !self.entrance_counter_inc_is(12) {
                    return;
                }
                &[
                    (0x388 * 2, 0x0e07),
                    (0x389 * 2, 0x0e08),
                    (0x38a * 2, 0x0e09),
                    (0x38b * 2, 0x0e0a),
                ]
            }
            3 => {
                if !self.entrance_counter_inc_is(12) {
                    return;
                }
                &[
                    (0x2c8 * 2, 0x0e11),
                    (0x2cb * 2, 0x0e12),
                    (0x308 * 2, 0x0e0d),
                    (0x309 * 2, 0x0e0e),
                    (0x30a * 2, 0x0e0f),
                    (0x30b * 2, 0x0e10),
                    (0x349 * 2, 0x0e0b),
                    (0x34a * 2, 0x0e0c),
                ]
            }
            4 => {
                if !self.entrance_counter_inc_is(12) {
                    return;
                }
                &[
                    (0x2c8 * 2, 0x0e13),
                    (0x2cb * 2, 0x0e14),
                    (0x308 * 2, 0x0e15),
                    (0x309 * 2, 0x0e16),
                    (0x30a * 2, 0x0e17),
                    (0x30b * 2, 0x0e18),
                    (0x349 * 2, 0x0e19),
                    (0x34a * 2, 0x0e1a),
                ]
            }
            _ => return,
        };
        self.clear_entrance_sequence_counter();
        self.increment_subsubmodule();
        if self.game_state.frame.subsubmodule == 1 {
            let screen = self.game_state.world.location.overworld_screen_index() as usize;
            self.set_overworld_event_bits(screen, 0x20);
        }
        self.entrance_draw_tiles(entries);
        self.set_sound_effect_2(0x16);
        if self.game_state.frame.subsubmodule == 5 {
            self.overworld_entrance_play_jingle();
        }
    }

    fn draw_mire_body(&mut self, start: u16) {
        for (i, pos) in MIRE_ENTRANCE_BODY_POSITIONS.into_iter().enumerate() {
            self.overworld_draw_map16_persist(pos, start + i as u16);
        }
        self.set_bg_vram_load_mode(1);
    }

    fn draw_mire_row(&mut self, row: u16, start: u16) -> u16 {
        for i in 0..4 {
            self.overworld_draw_map16_persist(row + i * 2, start + i);
        }
        start + 4
    }

    /// ROM: `Overworld_AnimateEntrance_Mire`
    pub(super) fn overworld_animate_entrance_mire(&mut self) {
        if self.game_state.frame.subsubmodule >= 2 {
            let x = if self.game_state.frame.frame_counter & 1 != 0 {
                (-1i16) as u16
            } else {
                1
            };
            self.set_bg1_x_offset(x);
            self.set_bg1_y_offset(x.wrapping_neg());
        }

        match self.game_state.frame.subsubmodule {
            0 => {
                self.increment_entrance_sequence_counter();
                let mut j = self.entrance_sequence_counter() as u16;
                if j < 32 {
                    return;
                }
                j -= 32;
                if j == 207 {
                    self.set_subsubmodule(1);
                    self.clear_entrance_sequence_counter();
                }
                self.set_sub_screen_layers(u8::from(
                    MIRE_ENTRANCE_MASK_BITS[(j >> 3) as usize] & (0x80 >> (j & 7)) != 0,
                ));
            }
            1 | 2 => {
                self.increment_entrance_sequence_counter();
                let j = self.entrance_sequence_counter();
                if j == 16 {
                    self.increment_subsubmodule();
                    self.set_ambient_sound_effect(7);
                }
                if j == 72 {
                    self.overworld_entrance_advance_and_boom();
                    let screen = self.game_state.world.location.overworld_screen_index() as usize;
                    self.set_overworld_event_bits(screen, 0x20);
                    self.draw_mire_body(0x0e48);
                }
            }
            3 => {
                if self.entrance_counter_inc_is(72) {
                    self.overworld_entrance_advance_and_boom();
                    let j = self.draw_mire_row(0x05a2, 0x0e54);
                    self.draw_mire_body(j);
                }
            }
            4 => {
                if self.entrance_counter_inc_is(80) {
                    self.overworld_entrance_advance_and_boom();
                    let j = self.draw_mire_row(0x0522, 0x0e64);
                    let j = self.draw_mire_row(0x05a2, j);
                    self.draw_mire_body(j);
                }
            }
            5 => {
                if self.entrance_counter_inc_is(128) {
                    self.overworld_entrance_play_jingle();
                    self.set_ambient_sound_effect(5);
                }
            }
            _ => {}
        }
    }

    /// ROM: `Overworld_AnimateEntrance_TurtleRock`
    pub(super) fn overworld_animate_entrance_turtle_rock(&mut self) {
        let x = if self.game_state.frame.frame_counter & 1 != 0 {
            (-1i16) as u16
        } else {
            1
        };
        self.set_bg1_x_offset(x);
        self.set_bg1_y_offset(x.wrapping_neg());

        match self.game_state.frame.subsubmodule {
            0 => {
                let screen = self.game_state.world.location.overworld_screen_index() as usize;
                self.set_overworld_event_bits(screen, 0x20);
                self.dungeon_approach_fixed_color_variable(0);
                self.turtle_rock_vram_common(0x10);
            }
            1 => self.turtle_rock_vram_common(0x14),
            2 => self.turtle_rock_vram_common(0x18),
            3 => self.turtle_rock_vram_common(0x1c),
            4 => {
                for i in 0..8 {
                    self.set_main_color_constant(0x58 + i, 0);
                    self.set_aux_color_constant(0x68 + i, 0);
                }
                self.copy_bg2_live_to_bg1_live();
                self.increment_subsubmodule();
                self.increment_cgram_update_flag();
            }
            5 => {
                self.overworld_entrance_draw_many_tr();
                self.set_sub_screen_layers(1);
                self.set_color_window_selection(2);
                self.set_color_math_control(0x22);
                let end = self.game_state.display.vram_upload_cursor_usize();
                let mut off = 0usize;
                while off != end {
                    let v0 = self.vram_upload_buffer_word(off) | 0x10;
                    self.write_vram_upload_buffer_word(off, v0);
                    for word in [2usize, 3] {
                        let offset = off + word * 2;
                        if self.vram_upload_buffer_word(offset) == 0x08aa {
                            self.write_vram_upload_buffer_word(offset, 0x01e3);
                        }
                    }
                    off += 8;
                }
                self.clear_entrance_sequence_counter();
                self.increment_subsubmodule();
            }
            6 => {
                if self.game_state.frame.frame_counter & 1 == 0 {
                    if self.entrance_sequence_counter() & 7 == 0 {
                        self.palette_filter_restore_additive(0xb0, 0xc0);
                        self.palette_filter_restore_subtractive(0xd0, 0xe0);
                        self.increment_cgram_update_flag();
                        self.set_sound_effect_2(2);
                    }
                    self.decrement_entrance_sequence_counter();
                    if self.entrance_sequence_counter() == 0 {
                        self.set_entrance_sequence_counter(0x30);
                        self.increment_subsubmodule();
                    }
                }
            }
            7 => {
                if self.game_state.frame.frame_counter & 1 == 0
                    && self.entrance_sequence_counter() & 7 == 0
                {
                    self.set_sound_effect_2(2);
                }
                self.decrement_entrance_sequence_counter();
                if self.entrance_sequence_counter() == 0 {
                    self.overworld_entrance_draw_many_tr();
                    self.set_sub_screen_layers(0);
                    self.set_color_window_selection(0x82);
                    self.set_color_math_control(0x20);
                    self.increment_subsubmodule();
                    self.set_ambient_sound_effect(5);
                }
            }
            8 => self.overworld_entrance_play_jingle(),
            _ => {}
        }
    }

    fn turtle_rock_vram_common(&mut self, first: u16) {
        self.write_vram_upload_buffer_word(0, first);
        self.write_vram_upload_buffer_word(2, 0xfe47);
        self.write_vram_upload_buffer_word(4, 0x01e3);
        self.write_vram_upload_buffer_byte(6, 0xff);
        self.increment_subsubmodule();
        self.set_bg_vram_load_mode(1);
    }

    /// ROM: `Overworld_AnimateEntrance_GanonsTower`
    pub(super) fn overworld_animate_entrance_ganons_tower(&mut self) {
        match self.game_state.frame.subsubmodule {
            0 | 1 => {
                let screen = self.game_state.world.location.overworld_screen_index() as usize;
                self.set_overworld_event_bits(screen, 0x20);
                self.ganon_tower_entrance_func1();
            }
            2 => {
                self.ganon_tower_entrance_func1();
                if self.game_state.display.sub_screen_layers == 0 {
                    self.set_sub_screen_layers(1);
                    self.increment_entrance_sequence_counter();
                    if self.entrance_sequence_counter() == 3 {
                        self.clear_entrance_sequence_counter();
                        self.set_ambient_sound_effect(7);
                    } else {
                        self.set_subsubmodule(0);
                    }
                }
            }
            3 => self.ganon_tower_draw_after(
                48,
                &[
                    (0x045e, 0x0e88),
                    (0x0460, 0x0e89),
                    (0x04de, 0x0ea2),
                    (0x04e0, 0x0ea3),
                    (0x055e, 0x0e8a),
                    (0x0560, 0x0e8b),
                ],
            ),
            4 => self.ganon_tower_draw_after(
                48,
                &[
                    (0x045e, 0x0e8c),
                    (0x0460, 0x0e8d),
                    (0x04de, 0x0e8e),
                    (0x04e0, 0x0e8f),
                    (0x055e, 0x0e90),
                    (0x0560, 0x0e91),
                ],
            ),
            5 => self.ganon_tower_draw_after(
                52,
                &[
                    (0x045e, 0x0e92),
                    (0x0460, 0x0e93),
                    (0x04de, 0x0e94),
                    (0x04e0, 0x0e94),
                    (0x055e, 0x0e95),
                    (0x0560, 0x0e95),
                ],
            ),
            6 => self.ganon_tower_draw_after(
                32,
                &[
                    (0x045e, 0x0e96),
                    (0x0460, 0x0e97),
                    (0x04de, 0x0e98),
                    (0x04e0, 0x0e99),
                ],
            ),
            7 => self.ganon_tower_draw_after(32, &[(0x04de, 0x0e9a), (0x04e0, 0x0e9b)]),
            8 => self.ganon_tower_draw_after(
                32,
                &[
                    (0x04de, 0x0e9c),
                    (0x04e0, 0x0e9d),
                    (0x055e, 0x0e9e),
                    (0x0560, 0x0e9f),
                ],
            ),
            9 => self.ganon_tower_draw_after(32, &[(0x055e, 0x0e9a), (0x0560, 0x0e9b)]),
            10 => self.ganon_tower_draw_after(
                32,
                &[
                    (0x055e, 0x0e9c),
                    (0x0560, 0x0e9d),
                    (0x05de, 0x0ea0),
                    (0x05e0, 0x0ea1),
                ],
            ),
            11 => {
                if self.entrance_counter_inc_is(32) {
                    self.set_ambient_sound_effect(5);
                    self.overworld_entrance_advance_and_boom();
                    self.entrance_draw_tiles(&[(0x05de, 0x0e9a), (0x05e0, 0x0e9b)]);
                }
            }
            12 => {
                if self.entrance_counter_inc_is(72) {
                    self.overworld_entrance_play_jingle();
                    self.clear_entrance_sequence_counter();
                    self.set_music_control(13);
                    self.set_ambient_sound_effect(9);
                }
            }
            _ => {}
        }
    }

    fn ganon_tower_draw_after(&mut self, target: u8, entries: &[(u16, u16)]) {
        if self.entrance_counter_inc_is(target) {
            self.overworld_entrance_advance_and_boom();
            self.entrance_draw_tiles(entries);
        }
    }

    pub(super) fn DirToEnum(&self, mut dir: i32) -> i32 {
        let mut xx = 3;
        while dir & 1 == 0 {
            xx -= 1;
            dir >>= 1;
        }
        xx
    }

    pub(super) fn GetOverworldHibytes(&self, i: i32) -> Vec<u8> {
        self.asset_memblk(105, i as usize)
            .unwrap_or_else(|| panic!("GetOverworldHibytes missing block {i}"))
            .ptr
            .to_vec()
    }

    pub(super) fn GetOverworldLobytes(&self, i: i32) -> Vec<u8> {
        self.asset_memblk(106, i as usize)
            .unwrap_or_else(|| panic!("GetOverworldLobytes missing block {i}"))
            .ptr
            .to_vec()
    }

    pub(super) fn AdjustLinkBunnyStatus(&mut self) {
        if self.game_state.inventory.items.moon_pearl() != 0 {
            self.ForceNonbunnyStatus();
        }
    }

    pub(super) fn ForceNonbunnyStatus(&mut self) {
        self.follower_link_state_mut().set_handler_state(0);
        self.follower_link_state_mut().clear_temp_bunny_timer();
        self.follower_link_state_mut().clear_bunny_transform_flags();
        if self.game_state.enhanced_features.has(4) {
            self.follower_link_state_mut().clear_running();
        }
    }

    pub(super) fn RecoverPositionAfterDrowning(&mut self) {
        self.follower_link_state_mut()
            .restore_position_from_cached();
        let cached_bounds = (
            self.game_state.world.transient.cached_room_bounds_y_start(),
            self.game_state.world.transient.cached_room_bounds_y_end(),
            self.game_state.world.transient.cached_room_bounds_x_start(),
            self.game_state.world.transient.cached_room_bounds_x_end(),
        );
        self.room_bounds_mut()
            .restore_from_cached_safe_return_bounds(
                cached_bounds.0,
                cached_bounds.1,
                cached_bounds.2,
                cached_bounds.3,
            );

        self.restore_scroll_targets_from_cached();

        if self.game_state.world.location.is_indoors() {
            self.restore_camera_y_from_cached_indoor();
            self.restore_camera_x_from_cached_indoor();
        }
        self.restore_quadrant_fullsize_from_cached();
        self.follower_link_state_mut()
            .restore_quadrants_from_cached();
        if self.game_state.world.location.is_outdoors() {
            self.update_camera_hi_outdoor();
        }

        self.follower_link_state_mut().restore_facing_from_cached();
        self.follower_link_state_mut()
            .restore_lower_level_state_from_cached();
        let doorway_state = self
            .game_state
            .world
            .transient
            .is_standing_in_doorway_cached();
        self.follower_link_state_mut()
            .set_doorway_state(doorway_state);
        self.game_state.dungeon.stair_movement.restore_cached_floor();
        self.follower_link_state_mut().set_visibility_status(0);
        self.follower_link_state_mut().set_blink_countdown(0x90);
        self.dungeon_play_blip_and_cache_quadrant_visits();
        self.follower_link_state_mut()
            .clear_sprite_damage_disable_timer();
        self.link_reset_state_after_damaging_pit();
        self.follower_state_mut().set_appearance_none_flag(0);
        self.follower_initialize();
        self.dungeon_environment_mut()
            .clear_water_puzzle_state_changed();
        self.set_overworld_map_state(0);
        self.set_subsubmodule(0);
        self.clear_screen_transition();
        self.set_submodule(0);
        if self.game_state.inventory.player_resources.current_health() == 0 {
            let main_screen_layers = self.game_state.display.main_screen_layers;
            let sub_screen_layers = self.game_state.display.sub_screen_layers;
            // C: `mapbak_TM = TM_copy; mapbak_TS = TS_copy`. MAPBAK_TM/MAPBAK_TS are
            // owned by display.ppu_scroll_copy (the game-over restore reads them
            // from there and its bundle projects them on every scroll sync); a
            // separate world-transient copy re-stamped a stale subscreen mask over
            // this backup and the dungeon came back with BG1 on the subscreen
            // (f391181 scanline-0 gray).
            self.set_mapbak_tm(main_screen_layers);
            self.set_mapbak_ts(sub_screen_layers);
            self.save_main_module_for_menu();
            self.set_main_module(18);
            self.set_submodule(1);
            self.follower_link_state_mut().clear_blink_countdown();
        }
    }

    /// ROM: `Module09_2A_RecoverFromDrowning`
    pub(super) fn module09_2a_recover_from_drowning(&mut self) {
        match self.game_state.frame.subsubmodule {
            0 => self.module09_2a_00_scroll_to_land(),
            _ => self.RecoverPositionAfterDrowning(),
        }
    }

    /// ROM: `Module09_2A_00_ScrollToLand`
    pub(super) fn module09_2a_00_scroll_to_land(&mut self) {
        let cached_x = self.game_state.player.follower_link.cached_x();
        let cached_y = self.game_state.player.follower_link.cached_y();

        let mut x = self.game_state.player.follower_link.x();
        let mut xd = 0u16;
        if x != cached_x {
            let d = if x > cached_x { -1 } else { 1 };
            x = x.wrapping_add_signed(d);
            if x != cached_x {
                x = x.wrapping_add_signed(d);
            }
            xd = x.wrapping_sub(self.game_state.player.follower_link.x());
            self.follower_link_state_mut().set_x(x);
        }

        let mut y = self.game_state.player.follower_link.y();
        let mut yd = 0u16;
        if y != cached_y {
            let d = if y > cached_y { -1 } else { 1 };
            y = y.wrapping_add_signed(d);
            if y != cached_y {
                y = y.wrapping_add_signed(d);
            }
            yd = y.wrapping_sub(self.game_state.player.follower_link.y());
            self.follower_link_state_mut().set_y(y);
        }

        self.follower_link_state_mut()
            .set_movement_velocity_from_delta(xd, yd);
        if y == cached_y && x == cached_x {
            self.increment_subsubmodule();
            self.follower_link_state_mut().set_incapacitated_timer(0);
            self.game_state.sprite_battle.clear_damaging_enemies_timer();
        }
        self.overworld_operate_camera_scroll();
        if self.has_screen_transition_direction_bits() {
            self.OverworldHandleMapScroll();
        }
    }

    pub(super) fn TakeDamageFromPit(&mut self) {
        self.follower_link_state_mut().set_visibility_status(12);
        let submodule = if self.game_state.world.location.is_indoors() {
            20
        } else {
            42
        };
        self.set_submodule(submodule);
        let health = self.game_state.inventory.player_resources.decrement_current_health_by(8);
        if health >= 0xa8 {
            self.game_state.inventory.player_resources.set_current_health(0);
        }
    }

    /// ROM: `Overworld_GetPitDestination`
    pub(super) fn overworld_get_pit_destination(&mut self) {
        let x = self.game_state.player.follower_link.x() & !7;
        let y = self.game_state.player.follower_link.y() & !7;
        let ws = &self.game_state.world.scroll;
        let pos = ((y.wrapping_sub(ws.overworld_offset_base_y()) & ws.overworld_offset_mask_y())
            << 3)
            .wrapping_add(
                ((x >> 3).wrapping_sub(ws.overworld_offset_base_x()))
                    & ws.overworld_offset_mask_x(),
            );

        let fall_hole_area = self
            .asset_raw(127)
            .expect("Overworld_GetPitDestination missing kFallHole_Area asset");
        let fall_hole_pos = self
            .asset_raw(128)
            .expect("Overworld_GetPitDestination missing kFallHole_Pos asset");
        let fall_hole_entrances = self
            .asset_raw(129)
            .expect("Overworld_GetPitDestination missing kFallHole_Entrances asset");
        for i in (0..=18).rev() {
            if read_word_from_slice(fall_hole_pos, i * 2) == pos
                && read_word_from_slice(fall_hole_area, i * 2)
                    == self.game_state.world.region.overworld_area_index()
            {
                let entrance = fall_hole_entrances[i];
                self.set_which_entrance(entrance);
                self.set_overworld_hole_scan_step(0);
                return;
            }
        }

        self.game_state.inventory.save_progress.set_dark_world_state(0);
        self.set_which_entrance(130);
        self.set_overworld_hole_scan_step(0);
    }

    /// ROM: `Overworld_ToolAndTileInteraction`
    pub(super) fn overworld_tool_and_tile_interaction(&mut self, x: u16, y: u16) -> u16 {
        self.set_overworld_hole_tilemap_pos(0);
        self.tile_detect_position_mut().set_interacting_tile(0);

        let ws = &self.game_state.world.scroll;
        let pos = ((y.wrapping_sub(ws.overworld_offset_base_y()) & ws.overworld_offset_mask_y())
            .wrapping_mul(8))
        .wrapping_add(x.wrapping_sub(ws.overworld_offset_base_x()) & ws.overworld_offset_mask_x());
        let attr = self
            .game_state
            .dungeon
            .room_tilemaps
            .bg2_tile_by_byte_pos(pos);
        self.price_overworld_tool_tile_prefix(attr);
        // The selection prefix retains its early exits. This scope owns only
        // the mutation suffix; secret, packet and spawn children stay separate.


        let mut yv = 0u16;
        let mut check_secret = false;
        let mut memoize = false;

        let item_in_hand = self.game_state.player.follower_link.item_in_hand();
        let position_mode = self.game_state.player.follower_link.position_mode();
        if item_in_hand & 2 == 0 {
            if item_in_hand & 0x40 == 0 {
                if matches!(
                    attr,
                    0x034 | 0x071 | 0x035 | 0x10d | 0x10f | 0x0e1 | 0x0e2 | 0x0da | 0x0f8 | 0x10e
                ) {
                    if position_mode != 1 {
                        return attr;
                    }

                    if self.game_state.world.location.overworld_screen_index() == 0x2a
                    {

                        if pos == 0x0492 {  self.set_overworld_hole_tilemap_pos(pos); }
                    }

                    yv = 0x0dc9;
                    check_secret = true;
                    memoize = true;
                } else if attr == 0x037e {

                    if position_mode == 1 {

                        return attr;
                    }

                    self.tile_detect_position_mut()
                        .set_interaction_scratch_y(x.wrapping_mul(8).wrapping_sub(8));
                    self.tile_detect_position_mut()
                        .set_interaction_scratch_x(y.wrapping_sub(8) & !7);
                    self.tile_detect_position_mut().set_interacting_tile(3);
                    yv = 0x0dc5;
                    check_secret = true;
                    memoize = true;
                }
            }

            if !memoize {
                if attr == 0x036 || attr == 0x072a {

                    if position_mode != 1 {


                        self.tile_detect_position_mut()
                            .set_interaction_scratch_y((x & !1).wrapping_mul(8));
                        self.tile_detect_position_mut()
                            .set_interaction_scratch_x(y & !0x0f);
                        let terrain = if attr == 0x036 { 2 } else { 4 };
                        self.tile_detect_position_mut()
                            .set_interacting_tile(terrain);
                        yv = if attr == 0x072a { 0x0dc8 } else { 0x0dc7 };
                        check_secret = true;
                        memoize = true;
                    }
                } else {
                    return attr;
                }
            }
        } else if attr == 0x021b {
            self.set_sound_effect_1(17);
            self.HandlePegPuzzles(pos);
            yv = 0x0dcb;
            memoize = true;
        } else {
            self.overworld_pick_hammer_sfx(attr);
            return attr;
        }

        if memoize {
            if check_secret {

                let (secret, _carry) = self.overworld_reveal_secret_result(pos);


                if secret != 0 {
                    yv = secret;
                }
            }

            self.dungeon_room_tilemaps_mut()
                .set_bg2_tile_by_byte_pos(pos, yv);
            self.overworld_memorize_map16_change(pos, yv);

            self.overworld_draw_map16(pos, yv);

            self.set_bg_vram_load_mode(1);
        }


        let map8_index = attr as usize * 4 + (((y & 8) >> 2) | (x & 1)) as usize;
        let map16_to_map8 = self
            .asset_raw(70)
            .expect("Overworld_ToolAndTileInteraction missing kMap16ToMap8 asset");
        let tile_attrs = self
            .asset_raw(163)
            .expect("Overworld_ToolAndTileInteraction missing kMap8DataToTileAttr asset");
        let map8 = read_word_from_slice(map16_to_map8, map8_index * 2);
        let tile_attr = tile_attrs[(map8 & 0x01ff) as usize] as u16;
        let terrain = self.game_state.player.tile_detection.interacting_tile();
        if terrain != 0 {

            let sx = self
                .game_state
                .player
                .tile_detection
                .interaction_scratch_y();
            let sy = self
                .game_state
                .player
                .tile_detection
                .interaction_scratch_x();
            self.sprite_spawn_immediately_smashed_terrain(terrain as u8, sx, sy);

            self.ancilla_add_bush_poof(sx, sy);
        }

        tile_attr
    }

    // $1B:BD82..BE48 is the selection prefix, before any terrain mutation
    // or secret child. BF1A is owned only on the prefix's actual early exit.
    fn price_overworld_tool_tile_prefix(&self, attr: u16) {


        let hand = self.game_state.player.follower_link.item_in_hand();
        if hand & 2 != 0 {


            return;
        }

        if hand & 0x40 != 0 {


            return;
        }

        for (value, _pc, _branch) in [(0x34,0x1bbdef,0x1bbdf7),(0x71,0x1bbdf9,0x1bbdfc),
            (0x35,0x1bbdfe,0x1bbe01),(0x10d,0x1bbe03,0x1bbe06),(0x10f,0x1bbe08,0x1bbe0b),
            (0xe1,0x1bbe0d,0x1bbe10),(0xe2,0x1bbe12,0x1bbe15),(0xda,0x1bbe17,0x1bbe1a),
            (0xf8,0x1bbe1c,0x1bbe1f),(0x10e,0x1bbe21,0x1bbe24)] {

            if attr == value {

                if self.game_state.player.follower_link.position_mode() != 1 {

                }
                return;
            }
        }

        if attr == 0x37e {  return; }

        if attr == 0x36 {  return; }

        if attr == 0x72a {  return; }

    }

    /// ROM: `Overworld_PickHammerSfx`
    pub(super) fn overworld_pick_hammer_sfx(&mut self, a: u16) {
        let map16_to_map8 = self
            .asset_raw(70)
            .expect("Overworld_PickHammerSfx missing kMap16ToMap8 asset");
        let tile_attrs = self
            .asset_raw(163)
            .expect("Overworld_PickHammerSfx missing kMap8DataToTileAttr asset");
        let map8 = read_word_from_slice(map16_to_map8, a as usize * 8);
        let attr = tile_attrs[(map8 & 0x01ff) as usize];
        let sound_effect_1 = if attr < 0x50 {
            return;
        } else if attr < 0x52 {
            26
        } else if attr == 0x54 {
            // $1B:BF3C is `CMP #$54 : BEQ`, so only $54 takes $11.
            17
        } else if attr < 0x58 {
            5
        } else {
            return;
        };
        self.set_sound_effect_1(sound_effect_1);
    }

    /// ROM: `Overworld_HandleLiftableTiles`
    pub(super) fn overworld_handle_liftable_tiles(&mut self, pt_arg: &mut Point16U) -> u8 {
        let pos = self.overworld_get_link_map16_coords(pt_arg);
        let pt = *pt_arg;
        let a = self
            .game_state
            .dungeon
            .room_tilemaps
            .bg2_tile_by_byte_pos(pos);
        if matches!(a, 0x36d | 0x23b) {
            return self.smash_rock_pile_from_lift(a, pos, 0, pt);
        }
        if matches!(a, 0x36e | 0x23c) {
            return self.smash_rock_pile_from_lift(a, pos, 1, pt);
        }
        if matches!(a, 0x374 | 0x23d) {
            return self.smash_rock_pile_from_lift(a, pos, 2, pt);
        }
        if matches!(a, 0x375 | 0x23e) {
            return self.smash_rock_pile_from_lift(a, pos, 3, pt);
        }

        let y = match a {
            0x36 => Some(0x0dc7),
            0x72a => Some(0x0dc8),
            0x20f | 0x239 => Some(0x0dca),
            0x101 => Some(0x0dc6),
            _ => None,
        };
        if let Some(y) = y {
            return self.overworld_lifting_small_obj(a, pos, y, pt);
        }

        let t =
            a as usize * 4 + if pt.x & 8 != 0 { 2 } else { 0 } + if pt.y & 8 != 0 { 1 } else { 0 };
        let map16_to_map8 = self
            .asset_raw(70)
            .expect("Overworld_HandleLiftableTiles missing kMap16ToMap8 asset");
        let tile_attrs = self
            .asset_raw(163)
            .expect("Overworld_HandleLiftableTiles missing kMap8DataToTileAttr asset");
        let map8 = read_word_from_slice(map16_to_map8, t * 2);
        tile_attrs[(map8 & 0x01ff) as usize]
    }

    /// ROM: `Module10_00_OpenIris`
    pub(super) fn module10_00_open_iris(&mut self) {
        self.spotlight_open();
        self.increment_submodule();
    }

    /// ROM: `OverworldOverlay_HandleRain`
    pub(super) fn overworld_overlay_handle_rain(&mut self) {
        let screen = self.game_state.world.location.overworld_screen_index();
        if screen != 0x70
            && self.game_state.inventory.save_progress.progress_indicator() >= 2
        {
            return;
        }
        if self.game_state.world.overworld.event_info.event_info(0x70) & 0x20 != 0 {
            return;
        }
        match self.game_state.frame.frame_counter {
            3 | 88 => self.set_color_math_control(0x32),
            5 | 44 | 90 => self.set_color_math_control(0x72),
            36 => {
                self.set_sound_effect_1(0x36);
                self.set_color_math_control(0x32);
            }
            _ => {}
        }
        if self.game_state.frame.frame_counter & 3 != 0 {
            return;
        }
        let next = self
            .game_state
            .world
            .transient
            .move_overlay_counter
            .wrapping_add(1)
            & 3;
        self.world_transient_mut().set_move_overlay_ctr(next);
        let idx = usize::from(next);
        let bg1_x = self.game_state.display.ppu_scroll_copy.bg1_h_copy2();
        let high_x = ((bg1_x >> 8) as u8).wrapping_add(OVERWORLD_RAIN_X_OFFSETS[idx]);
        self.set_bg1_x((bg1_x & 0xff) | (u16::from(high_x) << 8));
        let bg1_y = self.game_state.display.ppu_scroll_copy.bg1_v_copy2();
        let high_y = ((bg1_y >> 8) as u8).wrapping_add(OVERWORLD_RAIN_Y_OFFSETS[idx]);
        self.set_bg1_y((bg1_y & 0xff) | (u16::from(high_y) << 8));
    }

    /// ROM: `Overworld_ResetMosaicDown`
    pub(super) fn overworld_reset_mosaic_down(&mut self) {
        if self.game_state.display.palette_filter.countdown() & 1 != 0 {
            self.decrement_mosaic_level_by(0x10);
        }
        self.set_bg_mode(9);
        self.set_mosaic_copy_from_level_or(7);
    }

    /// ROM: `Overworld_Func1D`
    pub(super) fn overworld_func1d(&mut self) {
        // Overworld_Func1D is an assert-only dispatch slot in the C port.
        panic!("Overworld_Func1D reached");
    }

    /// ROM: `Overworld_Func1E`
    pub(super) fn overworld_func1e(&mut self) {
        // Overworld_Func1E is an assert-only dispatch slot in the C port.
        panic!("Overworld_Func1E reached");
    }

    /// ROM: `Overworld_FinishTransGfx`
    pub(super) fn overworld_finish_trans_gfx(&mut self) {
        self.set_core_update_disable_flag(10);
        self.set_pending_nmi_subroutine(10);
        self.increment_submodule();
    }

    /// ROM: `Overworld_Func22`
    pub(super) fn overworld_func22(&mut self) {
        self.increment_screen_brightness();
        if self.game_state.display.screen_brightness == 15 {
            self.set_submodule(0);
            self.set_subsubmodule(0);
        }
    }

    /// ROM: `Overworld_Func18`
    pub(super) fn overworld_func18(&mut self) {
        self.follower_link_state_mut().clear_swim_fast_state();
        let module = self.game_state.frame.main_module;
        let submodule = self.game_state.frame.submodule;
        self.overworld_enter_special_area();
        self.overworld_load_overlays();
        self.set_submodule(submodule.wrapping_add(1));
        self.set_main_module(module);
    }

    /// ROM: `Overworld_Func19`
    pub(super) fn overworld_func19(&mut self) {
        let module = self.game_state.frame.main_module;
        let submodule = self.game_state.frame.submodule;
        self.module08_02_load_and_advance();
        self.set_submodule(submodule.wrapping_add(1));
        self.set_main_module(module);
    }

    /// ROM: `Overworld_Func2B`
    pub(super) fn overworld_func2b(&mut self) {
        self.palette_anim_get_master_sword();
    }

    /// ROM: `Overworld_WeathervaneExplosion`
    pub(super) fn overworld_weathervane_explosion(&mut self) {}

    pub(super) fn InitializeMirrorHDMA(&mut self) {
        // $02:B232 JSL $00:FDEE, M8/X8, DB=$00: initialize wave
        // scratch/channel registers and the ROM's 224-word table prefix.


        self.clear_hdma_enable_mask();

        self.game_state.inventory.mirror_warp.initialize_hdma_wave_state();

        self.hdma_set_transfer_only(0x42, 0x0d, 0x0f);

        let value = self.game_state.display.ppu_scroll_copy.bg2_h_copy2();
        // $00:FE3E..FE55: X=$3E down to zero, seven interleaved stores.
        for i in (0..32).rev() {

            for stripe in 0..7 {
                self.set_spotlight_hdma_table_dynamic_entry(i + stripe * 32, value);
            }

        }
        // Preserve native off-screen padding; it has no ROM instructions.
        for i in 224..240 {
            self.set_spotlight_hdma_table_dynamic_entry(i, value);
        }

        self.set_hdma_enable_mask(0xc0);

    }

    /// ROM: `MirrorWarp_BuildWavingHDMATable`
    pub(super) fn mirror_warp_build_waving_hdma_table(&mut self) {
        self.mirror_warp_run_animation_submodules();
        self.mirror_warp_build_waving_table_after_animation();
    }

    fn mirror_warp_build_waving_table_after_animation(&mut self) {
        if self.game_state.frame.frame_counter & 1 != 0 {
            return;
        }

        let mut y = 240usize - 8;
        loop {
            let value = self.spotlight_hdma_table_dynamic_entry(y - 8);
            for off in [0usize, 2, 4, 6] {
                self.set_spotlight_hdma_table_dynamic_entry(y + off, value);
            }
            y -= 8;
            if y == 0 {
                break;
            }
        }

        let mirror = &self.game_state.inventory.mirror_warp;
        let target = mirror.target_offset();
        let mut t = mirror.displacement().wrapping_add(mirror.velocity_delta());
        if !sign16(t.wrapping_sub(target) ^ target) {
            t = target;
            let mirror = &mut self.game_state.inventory.mirror_warp;
            mirror.reset_wave_and_subpixel();
            mirror.toggle_target_index();
        }

        self.game_state.inventory.mirror_warp.set_displacement(t);
        t = t.wrapping_add(self.game_state.inventory.mirror_warp.subpixel());
        self.game_state.inventory.mirror_warp.set_subpixel_low_from(t);
        if sign16(t) {
            t |= 0x00ff;
        } else {
            t &= !0x00ff;
        }

        t = self
            .game_state
            .inventory
            .mirror_warp
            .wave_offset()
            .wrapping_add(t.swap_bytes());
        self.game_state.inventory.mirror_warp.set_wave_offset(t);
        if self.game_state.display.palette_filter.countdown() >= 0x30 && (t & !7) == 0 {
            self.game_state.inventory.mirror_warp
                .shrink_target_offsets_for_dewaving();
            self.increment_subsubmodule();
            t = 0;
        }

        let value = t.wrapping_add(self.game_state.display.ppu_scroll_copy.bg2_h_copy2());
        for off in [0usize, 2, 4, 6] {
            self.set_spotlight_hdma_table_dynamic_entry(off, value);
        }
    }

    /// ROM: `MirrorWarp_BuildDewavingHDMATable`
    pub(super) fn mirror_warp_build_dewaving_hdma_table(&mut self) {
        self.mirror_warp_run_animation_submodules();
        self.mirror_warp_build_dewaving_table_after_animation();
    }

    fn mirror_warp_build_dewaving_table_after_animation(&mut self) {
        if self.game_state.frame.frame_counter & 1 != 0 {
            return;
        }

        let mut y = 240usize - 8;
        loop {
            let value = self.spotlight_hdma_table_dynamic_entry(y - 8);
            for off in [0usize, 2, 4, 6] {
                self.set_spotlight_hdma_table_dynamic_entry(y + off, value);
            }
            y -= 8;
            if y == 0 {
                break;
            }
        }

        let t = self.spotlight_hdma_table_dynamic_entry(0x0c0)
            | self.spotlight_hdma_table_dynamic_entry(0x0c8)
            | self.spotlight_hdma_table_dynamic_entry(0x0d0)
            | self.spotlight_hdma_table_dynamic_entry(0x0d8);
        if t == self.game_state.display.ppu_scroll_copy.bg2_h_copy2() {
            self.clear_hdma_enable_mask();
            self.increment_subsubmodule();
            self.overworld_set_fixed_col_and_scroll();

            if self.game_state.world.location.overworld_screen_index() & 0x3f != 0x1b {
                let bg2x = self.game_state.display.ppu_scroll_copy.bg2_h_copy2();
                let bg2y = self.game_state.display.ppu_scroll_copy.bg2_v_copy2();
                self.set_bg1_x(bg2x);
                self.set_bg1_h_copy(bg2x);
                self.set_bg2_h_copy(bg2x);
                self.set_bg1_y(bg2y);
                self.set_bg1_v_copy(bg2y);
                self.set_bg2_v_copy(bg2y);
            }
        }
    }

    /// ROM: `MirrorWarp_FinalizeAndLoadDestination`
    pub(super) fn mirror_warp_finalize_and_load_destination(&mut self) {
        self.hdma_retarget_channel7_window();
        self.iris_spotlight_reset_table();
        self.set_countdown_word(0);
        self.set_darkening_or_lightening_screen_word(0);
        self.ReloadPreviouslyLoadedSheets();
        self.complete_mirror_warp_finalize_after_reload();
    }

    fn complete_mirror_warp_finalize_after_reload(&mut self) {


        // $02:B297 follows the completed $B293 JSL, including on continuation.

        self.overworld_set_song_list();

        self.set_hdma_enable_mask(0x80);

        let screen = self.game_state.world.location.overworld_screen_index() as usize;
        let music = self.overworld_config_table().music(screen);
        self.set_music_control(music & 0x0f);
        self.set_ambient_sound_effect(music >> 4);
        if self.game_state.world.location.overworld_screen_index() < 0x40 {

        } else {

            if self.game_state.inventory.items.moon_pearl() != 0 {

            }
        }
        if self.game_state.world.location.overworld_screen_index() >= 0x40
            && self.game_state.inventory.items.moon_pearl() == 0
        {
            self.set_music_control(4);
        }


        self.save_submodule_for_menu();
        self.set_submodule(0);
        self.set_subsubmodule(0);
        self.set_overworld_map_state(0);
        self.clear_core_update_disable_flag();
    }

    /// ROM: `Module09_MirrorWarp`
    pub(super) fn module09_mirror_warp(&mut self) {
        // $02:B1FA JSL $B1FF (Module09/$23's $A453 table word). JumpTableLong pulls
        // its return: only STY/PLY remain in that child; the rest is this frame.


        {


        }

        self.increment_core_update_disable_flag();
        match self.game_state.frame.subsubmodule {
            0 => {

                if self.game_state.world.location.overworld_screen_index() >= 0x80 {

                    self.set_submodule(0);
                    self.set_subsubmodule(0);
                    self.set_overworld_map_state(0);
                    return;
                }


                self.set_music_control(8);
                self.set_flag_overworld_area_changed(8);
                self.follower_link_state_mut().set_blink_countdown(0x90);
                self.InitializeMirrorHDMA();

                self.game_state.inventory.save_progress.xor_dark_world_state(0x40);
                self.set_overworld_peg_puzzle_progress(0);
                let screen = (self.game_state.world.location.overworld_screen_index() & 0x3f)
                    | self.game_state.inventory.save_progress.dark_world_state();
                self.set_overworld_screen(screen);
                self.set_overworld_area_index(screen);
                self.set_overworld_map_state(0);
                self.palette_filter_initialize_white_filter();

                self.overworld_load_gfx_and_screen_size();

                self.increment_subsubmodule();
            }
            1 => {

                self.increment_subsubmodule();
                self.set_hdma_enable_mask(0xc0);
                self.mirror_warp_build_waving_hdma_table();
            }
            2 => self.mirror_warp_build_waving_hdma_table(),
            3 => self.mirror_warp_build_dewaving_hdma_table(),
            _ => self.mirror_warp_finalize_and_load_destination(),
        }
    }

    fn set_small_overworld_mirror_map_position(&mut self) {
        self.set_overworld_map16_src_off(0x0390);
        self.set_overworld_map16_y_unit((0x0390u16.wrapping_sub(0x0400) & 0x0f80) >> 7);
        self.set_overworld_map16_dst_off((0x0390u16.wrapping_sub(0x0010) & 0x003e) >> 1);
    }

    /// ROM: `Overworld_DrawScreenAtCurrentMirrorPosition`
    pub(super) fn overworld_draw_screen_at_current_mirror_position(&mut self) {
        let bak_src_off = self.overworld_map16_src_off();
        let bak_dst_off = self.overworld_map16_dst_off();
        let bak_y_unit = self.overworld_map16_y_unit();
        if self.overworld_map_is_small() {
            self.set_small_overworld_mirror_map_position();
        }
        self.overworld_draw_quadrants_and_overlays();
        if self.game_state.frame.submodule == 44 {
            self.mirror_bonk_recover_changed_tiles();
        }
        self.set_overworld_map16_y_unit(bak_y_unit);
        self.set_overworld_map16_dst_off(bak_dst_off);
        self.set_overworld_map16_src_off(bak_src_off);
    }

    /// `MirrorWarp_LoadSpritesAndColors` after its blink-countdown store: the
    /// Map16ToMap8 conversion, palette loads, sprite reset/reload, and portal.
    pub(super) fn mirror_warp_load_sprites_and_colors_after_blink(&mut self) {
        self.mirror_warp_load_sprites_map16_palettes_and_reset();
        self.mirror_warp_load_sprites_reload_and_portal();
    }

    /// The first phase: the fixed-size main-page conversion, the palette
    /// loads and colour constants, and `Sprite_ResetAll` (the wire clears the
    /// sprite table three hosts into the call at route host 211560).
    fn mirror_warp_load_sprites_map16_palettes_and_reset(&mut self) {
        let bak_src_off = self.overworld_map16_src_off();
        let bak_dst_off = self.overworld_map16_dst_off();
        let bak_y_unit = self.overworld_map16_y_unit();
        if self.overworld_map_is_small() {
            self.set_small_overworld_mirror_map_position();
        }
        self.Map16ToMap8(OverworldMap16SourcePage::Main, 0);
        self.set_overworld_map16_y_unit(bak_y_unit);
        self.set_overworld_map16_dst_off(bak_dst_off);
        self.set_overworld_map16_src_off(bak_src_off);

        self.OverworldLoadScreensPaletteSet();
        let sc = self.game_state.world.location.overworld_screen_index() as usize;
        self.overworld_load_palettes(
            self.GetOverworldBgPalette(sc as u8),
            self.overworld_config_table().sprite_palette(sc),
        );
        self.palette_special_ow();
        self.overworld_set_fixed_col_and_scroll();
        if self.game_state.world.location.overworld_screen_index() == 0x1b
            || self.game_state.world.location.overworld_screen_index() == 0x5b
        {
            self.set_sub_screen_layers(1);
        }
        for i in 0..16 * 6 {
            self.set_main_color_constant(32 + i, 0x7fff);
        }
        self.set_main_color_constant(0, 0x7fff);
        if u16::from(self.game_state.world.location.overworld_screen_index()) == 0x5b {
            self.set_main_color_constant(0, 0);
            self.set_main_color_constant(32, 0);
        }
        self.sprite_reset_all();
    }

    /// The second phase: the overworld sprite reload, Link's item reset, the
    /// torch/player reset, and the portal spawn.
    fn mirror_warp_load_sprites_reload_and_portal(&mut self) {
        self.sprite_reload_all_overworld();
        self.link_item_reset_from_overworld_things();
        self.dungeon_reset_torch_background_and_player_inner();
        self.follower_link_state_mut().set_handler_state(20);
        if self.game_state.world.location.overworld_screen_index() & 0x40 == 0 {
            self.sprite_initialize_mirror_portal();
        }
    }

    /// ROM: `Module09_2E_Whirlpool`
    pub(super) fn module09_2e_whirlpool(&mut self) {
        self.increment_core_update_disable_flag();
        match self.game_state.frame.subsubmodule {
            0 => {
                self.set_sound_effect_1(0x34);
                self.set_ambient_sound_effect(5);
                self.set_overworld_map_state(0);
                self.set_countdown(0);
                self.increment_subsubmodule();
            }
            1 => self.palette_filter_whirlpool_blue(),
            2 => self.palette_filter_isolate_whirlpool_blue(),
            3 => {
                self.set_fixed_color_blue(0x9f);
                self.clear_overworld_aux_or_main_offset();
                self.set_hud_palette(0);
                self.FindPartnerWhirlpoolExit();
                self.game_state.dungeon.room_load.set_draw_width_indicator(0);
                if !self.prepare_overworld_load_overlays() {
                    self.finish_overworld_load_overlays();
                    self.complete_module09_load_overlays_case_tail();
                }
            }
            4 | 6 => {
                self.set_pending_nmi_subroutine(13);
                self.increment_core_update_disable_flag();
                self.increment_subsubmodule();
            }
            5 => {
                self.overworld_load_overlay_and_map();
                self.set_pending_nmi_subroutine(12);
                self.set_screen_brightness(0x0f);
                self.increment_core_update_disable_flag();
                self.increment_subsubmodule();
            }
            7 => {
                self.module09_load_aux_gfx();
                self.decrement_submodule();
                self.increment_subsubmodule();
            }
            8 => {
                self.overworld_finish_trans_gfx();
                self.set_screen_brightness(0x0f);
                self.increment_core_update_disable_flag();
                self.decrement_submodule();
                self.increment_subsubmodule();
            }
            9 => {
                self.clear_overworld_aux_or_main_offset();
                self.palette_load_sprite_main();
                self.palette_load_sprite_environment_with_cycle_scope();
                self.palette_load_sp0l();
                self.palette_load_hud();
                self.palette_load_owbg_main();
                let sc = self.game_state.world.location.overworld_screen_index() as usize;
                self.overworld_load_palettes(
                    self.GetOverworldBgPalette(sc as u8),
                    self.overworld_config_table().sprite_palette(sc),
                );
                self.palette_set_ow_bg_color();
                self.overworld_set_fixed_col_and_scroll();
                self.LoadNewSpriteGFXSet();
                self.set_fixed_color_blue(0x80);
                self.set_screen_brightness(0x0f);
                self.increment_core_update_disable_flag();
                self.increment_subsubmodule();
            }
            10 => {
                self.palette_filter_whirlpool_restore_red_green();
                if self.game_state.display.palette_filter.countdown() != 0 {
                    self.palette_filter_whirlpool_restore_red_green();
                }
            }
            11 => {
                self.graphics_incremental_vram_upload();
                self.palette_filter_whirlpool_restore_blue();
            }
            12 => {
                self.follower_link_state_mut().set_blink_countdown(144);
                self.ReloadPreviouslyLoadedSheets();
                self.set_hdma_enable_mask(0x80);
                let music = self
                    .overworld_config_table()
                    .music(self.game_state.world.location.overworld_screen_index() as usize);
                self.set_ambient_sound_effect(music >> 4);
                let music_control =
                    if self.game_state.inventory.save_progress.dark_world_state() != 0 {
                        9
                    } else {
                        2
                    };
                self.set_music_control(music_control);
                self.set_submodule(0);
                self.set_subsubmodule(0);
                self.set_overworld_map_state(0);
                self.clear_core_update_disable_flag();
            }
            _ => {}
        }
    }

    fn complete_module09_load_overlays_case_tail(&mut self) {
        self.decrement_submodule();
        self.set_pending_nmi_subroutine(12);
        self.clear_cgram_update_flag();
        self.set_fixed_color_blue(0x80);
        self.set_screen_brightness(0x0f);
        self.increment_core_update_disable_flag();
        self.increment_subsubmodule();
    }

    /// ROM: `Spotlight_ConfigureTableAndControl`
    pub(super) fn spotlight_configure_table_and_control_without_caller_interruption(&mut self) {
        self.spotlight_configure_table_and_control();
    }

    pub(super) fn spotlight_configure_table_and_control(&mut self) {
        self.iris_spotlight_configure_table();
        self.deactivate_nmi_thread();
        self.clear_pending_polyhedral_update();
        if self.game_state.frame.submodule != 0 {
            return;
        }
        if self.game_state.frame.main_module == 6 {
            self.follower_link_state_mut()
                .restore_y_from_overworld_exit();
        }
        self.open_spotlight_next2();
    }

    /// ROM: `OpenSpotlight_Next2`
    pub(super) fn open_spotlight_next2(&mut self) {
        if self.game_state.frame.main_module != 9 {
            self.EnableForceBlank();
            self.link_item_reset_from_overworld_things();
        }

        if self.game_state.frame.main_module == 9 {
            if self.game_state.world.location.dungeon_room() != 0x20 {
                let submodule = if self.game_state.player.follower_link.has_facing() {
                    0x0a
                } else {
                    0x0b
                };
                self.set_submodule(submodule);
            }
            self.set_overworld_transition_countdown(16);
            let big_rock = self
                .game_state
                .dungeon
                .object_tracking
                .big_rock_starting_address();
            if (self.ow_entrance_value() as u8 | big_rock as u8) != 0 && big_rock & 0xff00 != 0 {
                self.game_state.dungeon.doors
                    .set_door_open_counter_low(if big_rock & 0x8000 != 0 { 0x18 } else { 0 });
                self.game_state.dungeon.object_tracking
                    .set_big_rock_starting_address(big_rock & 0x7fff);
                self.game_state.dungeon.doors.set_door_animation_step_low(0);
                self.set_submodule(9);
                self.set_subsubmodule(0);
                self.set_sound_effect_2(21);
            }
        }

        self.set_bg12_window_selection(0);
        self.set_bg34_window_selection(0);
        self.set_object_color_window_selection(0);
        self.set_main_screen_window_layers(0);
        self.set_sub_screen_window_layers(0);
        self.follower_link_state_mut().clear_force_hold_sword_up();

        match self.game_state.world.location.overworld_screen_index() {
            3 | 5 | 7 => {
                self.set_fixed_color_red(0x26);
                self.set_fixed_color_green(0x4c);
                self.set_fixed_color_blue(0x8c);
            }
            0x43 | 0x45 | 0x47 => {
                self.set_fixed_color_red(0x26);
                self.set_fixed_color_green(0x4a);
                self.set_fixed_color_blue(0x87);
            }
            _ => {}
        }
    }

    /// ROM: `Module10_SpotlightOpen`
    pub(super) fn module10_spotlight_open(&mut self) {
        self.sprite_main();
        if self.game_state.frame.submodule == 0 {
            self.pacing.reset_spotlight_phase();
            self.module10_00_open_iris();
        } else if self.pacing.should_step_spotlight() {
            self.spotlight_configure_table_and_control();
        }
        self.link_oam_main();
    }

    /// ROM: `Module0F_SpotlightClose`
    pub(super) fn module0f_spotlight_close(&mut self) {
        self.sprite_main();
        let stepped = if self.game_state.frame.submodule == 0 {
            self.pacing.reset_spotlight_phase();
            self.dungeon_prep_exit_with_spotlight();
            true
        } else if self.pacing.should_step_spotlight() {
            self.spotlight_configure_table_and_control();
            true
        } else {
            false
        };
        if stepped {
            self.module0f_spotlight_close_link_and_oam();
        } else {
            self.link_oam_main();
        }
    }

    pub(super) fn module0f_spotlight_close_link_and_oam(&mut self) {
        if self.game_state.world.location.is_outdoors() {
            if self.game_state.world.location.overworld_screen_index() == 0x0f {
                self.follower_link_state_mut()
                    .set_water_ripple_or_grass_state(1);
            }
            self.follower_link_state_mut().set_speed_setting(6);
            self.link_handle_velocity();
            self.follower_link_state_mut().clear_movement_velocity();
        }

        let mut i = self.game_state.player.follower_link.facing_index();
        if self.game_state.world.location.is_outdoors() {
            i = if self.game_state.world.region.which_entrance() == 0x43 {
                1
            } else {
                0
            };
        }

        let dir = OVERWORLD_SCREEN_TRANSITION_DIRECTION_BITS[i];
        self.follower_link_state_mut()
            .set_direction_and_last_direction(dir);
        self.link_handle_moving_animation_full_long_entry();
        self.link_oam_main();
    }

    /// ROM: `Dungeon_PrepExitWithSpotlight`
    pub(super) fn dungeon_prep_exit_with_spotlight(&mut self) {
        self.deactivate_nmi_thread();
        self.clear_pending_polyhedral_update();

        if self.game_state.world.location.is_outdoors() {
            self.ancilla_terminate_waterfall_splashes();
            self.follower_link_state_mut()
                .store_overworld_exit_y_from_current();
        }

        let mut m = self
            .zelda_get_entrance_music_track(self.game_state.world.region.which_entrance() as i32);
        if m != 3 || {
            m = self.game_state.inventory.save_progress.progress_indicator();
            m >= 2
        } {
            if m != 0xf2 {
                m = 0xf1;
            } else if self.game_state.system_signals.current_music_control() == 12 {
                m = 7;
            }
            self.set_music_control(m);
        }

        self.clear_hud_floor_changed_timer();
        self.hud_floor_indicator();
        self.increment_hud_update_flag();
        self.iris_spotlight_close();
        self.increment_submodule();
    }

    pub(super) fn SetTargetOverworldWarpToPyramid(&mut self) {
        if self.game_state.frame.main_module != 21 {
            return;
        }
        self.LoadOverworldFromDungeon();
        self.DecompressAnimatedOverworldTiles(0x5a);
        self.ResetAncillaAndCutscene();
    }

    pub(super) fn ResetAncillaAndCutscene(&mut self) {
        self.ancilla_terminate_select_interactives(0);
        self.follower_link_state_mut()
            .clear_sprite_damage_disable_timer();
        self.follower_link_state_mut().clear_button_b_frames();
        self.follower_link_state_mut().set_button_mask_b_y(0);
        self.follower_link_state_mut().clear_force_hold_sword_up();
        self.follower_link_state_mut().clear_immobilized();
    }

    pub(super) fn ConditionalMosaicControl(&mut self) {
        // $02:AE5E JSR $C2E4: conditional increment and the shared register tail.


        if self.game_state.display.palette_filter.countdown() & 1 != 0 {

            self.increment_mosaic_level_by(0x10);
        }

        self.set_bg_mode(9);
        self.set_mosaic_copy_from_level_or(7);
    }

    /// ROM: `Overworld_ResetMosaic_alwaysIncrease`
    pub(super) fn overworld_reset_mosaic_always_increase(&mut self) {
        self.increment_mosaic_level_by(0x10);
        self.set_bg_mode(9);
        self.set_mosaic_copy_from_level_or(7);
    }

    /// ROM: `FluteMenu_LoadTransport`
    pub(super) fn flute_menu_load_transport(&mut self) {
        self.memorized_tile_mut().clear_count();
        let k = self.birdtravel_status() as usize;
        let bird_travel_index_x2 = self.birdtravel_status_word() << 1;
        self.set_birdtravel_status_word(bird_travel_index_x2);
        self.overworld_load_bird_travel_pos(k);
    }

    /// ROM: `Overworld_LoadBirdTravelPos`
    pub(super) fn overworld_load_bird_travel_pos(&mut self, k: usize) {
        self.overworld_load_bird_travel_pos_prefix(k);
        self.sprite_reset_all();
        self.sprite_reload_all_overworld();
        self.complete_bird_travel_position_after_sprite_reload();
    }

    /// ROM: `FluteMenu_LoadTransportThroughInitialSpriteDisable`
    pub(super) fn flute_menu_load_transport_through_initial_sprite_disable(&mut self) {
        self.memorized_tile_mut().clear_count();
        let k = self.birdtravel_status() as usize;
        let bird_travel_index_x2 = self.birdtravel_status_word() << 1;
        self.set_birdtravel_status_word(bird_travel_index_x2);
        self.overworld_load_bird_travel_pos_prefix(k);
        self.sprite_disable_all();
    }

    pub(super) fn complete_bird_travel_initial_reset_and_begin_reload(&mut self) {
        self.sprite_reset_all_no_disable();
        self.sprite_disable_all();
    }

    pub(super) fn complete_bird_travel_reload_reset_before_presence(&mut self) {
        self.sprite_reset_all_no_disable();
    }

    pub(super) fn complete_bird_travel_position_after_sprite_reload(&mut self) {
        self.follower_link_state_mut().clear_doorway_state();
        self.dungeon_reset_torch_background_and_player_inner();
    }

    /// ROM: `Overworld_LoadBirdTravelPosPrefix`
    fn overworld_load_bird_travel_pos_prefix(&mut self, k: usize) {
        let screen_index = self
            .asset_raw(113)
            .expect("Overworld_LoadBirdTravelPos missing kBirdTravel_ScreenIndex asset")
            .to_vec();
        let map16_src = self
            .asset_raw(114)
            .expect("Overworld_LoadBirdTravelPos missing kBirdTravel_Map16LoadSrcOff asset")
            .to_vec();
        let scroll_x_table = self
            .asset_raw(115)
            .expect("Overworld_LoadBirdTravelPos missing kBirdTravel_ScrollX asset")
            .to_vec();
        let scroll_y_table = self
            .asset_raw(116)
            .expect("Overworld_LoadBirdTravelPos missing kBirdTravel_ScrollY asset")
            .to_vec();
        let link_x_table = self
            .asset_raw(117)
            .expect("Overworld_LoadBirdTravelPos missing kBirdTravel_LinkXCoord asset")
            .to_vec();
        let link_y_table = self
            .asset_raw(118)
            .expect("Overworld_LoadBirdTravelPos missing kBirdTravel_LinkYCoord asset")
            .to_vec();
        let camera_x_table = self
            .asset_raw(119)
            .expect("Overworld_LoadBirdTravelPos missing kBirdTravel_CameraXScroll asset")
            .to_vec();
        let camera_y_table = self
            .asset_raw(120)
            .expect("Overworld_LoadBirdTravelPos missing kBirdTravel_CameraYScroll asset")
            .to_vec();
        let scroll_up_seed_table = self
            .asset_raw(121)
            .expect("Overworld_LoadBirdTravelPos missing kBirdTravel_Unk1 asset")
            .to_vec();
        let scroll_left_seed_table = self
            .asset_raw(122)
            .expect("Overworld_LoadBirdTravelPos missing kBirdTravel_Unk3 asset")
            .to_vec();

        let scroll_y = read_word_from_slice(&scroll_y_table, k * 2);
        let scroll_x = read_word_from_slice(&scroll_x_table, k * 2);
        self.set_bg1_y(scroll_y);
        self.set_bg2_y(scroll_y);
        self.set_bg1_v_copy(scroll_y);
        self.set_bg2_v_copy(scroll_y);
        self.set_bg1_x(scroll_x);
        self.set_bg2_x(scroll_x);
        self.set_bg1_h_copy(scroll_x);
        self.set_bg2_h_copy(scroll_x);

        let link_y = read_word_from_slice(&link_y_table, k * 2);
        let link_x = read_word_from_slice(&link_x_table, k * 2);
        self.follower_link_state_mut().set_y(link_y);
        self.follower_link_state_mut().set_x(link_x);

        let scroll_up_seed = scroll_up_seed_table[k] as i8 as i16 as u16;
        let scroll_left_seed = scroll_left_seed_table[k] as i8 as i16 as u16;
        self.set_overworld_scroll_up_counter(scroll_up_seed);
        self.set_overworld_scroll_left_counter(scroll_left_seed);
        self.set_overworld_scroll_down_counter(scroll_up_seed.wrapping_neg());
        self.set_overworld_scroll_right_counter(scroll_left_seed.wrapping_neg());

        let screen = read_word_from_slice(&screen_index, k * 2);
        self.set_overworld_area_index_word(screen);
        self.set_overworld_screen_word(screen);

        let src = read_word_from_slice(&map16_src, k * 2);
        self.set_overworld_map16_src_off(src);
        self.set_overworld_map16_y_unit((src.wrapping_sub(0x400) & 0x0f80) >> 7);
        self.set_overworld_map16_dst_off((src.wrapping_sub(0x10) & 0x003e) >> 1);

        let camera_y = read_word_from_slice(&camera_y_table, k * 2);
        self.set_camera_y_coord_scroll_low(camera_y);
        self.set_camera_y_coord_scroll_hi(camera_y.wrapping_sub(2));
        let camera_x = read_word_from_slice(&camera_x_table, k * 2);
        self.set_camera_x_coord_scroll_low(camera_x);
        self.set_camera_x_coord_scroll_hi(camera_x.wrapping_sub(2));

        self.set_ow_entrance_value(0);
        self.game_state.dungeon.object_tracking
            .set_big_rock_starting_address(0);
        self.overworld_load_new_screen_properties();
    }

    /// ROM: `FluteMenu_LoadSelectedScreenPalettes`
    pub(super) fn flute_menu_load_selected_screen_palettes(&mut self) {
        self.OverworldLoadScreensPaletteSet();
        let sc = self.game_state.world.location.overworld_screen_index() as usize;
        let bg = self.GetOverworldBgPalette(sc as u8);
        let spr = self.overworld_config_table().sprite_palette(sc);
        self.overworld_load_palettes(bg, spr);
        self.palette_set_ow_bg_color();
        self.overworld_load_palettes_inner();
    }

    pub(super) fn FindPartnerWhirlpoolExit(&mut self) {
        if let Some(index) = self.partner_whirlpool_exit_index() {
            self.memorized_tile_mut().clear_count();
            self.overworld_load_bird_travel_pos(index + 9);
        }
    }

    fn partner_whirlpool_exit_index(&self) -> Option<usize> {
        let screen = u16::from(self.game_state.world.location.overworld_screen_index());
        let whirlpool_areas = self
            .asset_raw(123)
            .expect("FindPartnerWhirlpoolExit missing kWhirlpoolAreas asset")
            .to_vec();
        let count = whirlpool_areas.len() / 2;
        (0..count)
            .rev()
            .find(|&index| read_word_from_slice(&whirlpool_areas, index * 2) == screen)
    }

    /// Enter the interruptible second sprite reload inside the whirlpool's
    /// concrete `Overworld_LoadBirdTravelPos` caller. Its preceding
    /// `Sprite_ResetAll` has already produced the reset generation visible on
    /// ROM: `Overworld_LoadNewScreenProperties`
    pub(super) fn overworld_load_new_screen_properties(&mut self) {
        self.overworld_load_new_screen_properties_from(false);
    }

    fn overworld_load_new_screen_properties_from(&mut self, _priced_exit: bool) {


        self.tile_detect_position_mut()
            .set_location_calc_mask(!7u16);
        self.overworld_load_gfx_and_screen_size();

        self.set_overworld_right_bottom_bound_low(0xe4);
        self.clear_overworld_big_area_high();
        let big = self.overworld_is_big_area();

        let area = (self.game_state.world.location.overworld_screen_index() & 0x3f) as usize;

        self.overworld_set_camera_boundaries(if big { 1 } else { 0 }, area as i32);

        self.follower_link_state_mut().set_quadrants(0, 2);
        self.set_fullsize_overworld_quadrants();
        self.follower_link_state_mut().disable_oam_offsets();
        {
            self.follower_link_state_mut().reset_direction_masks();
            self.follower_link_state_mut().set_z_low(0xff);
            self.follower_link_state_mut().set_actual_z_velocity(0xff);
        }
    }

    pub(super) fn LoadCachedEntranceProperties(&mut self) {


        self.restore_exit_area_index();
        self.restore_exit_layer_masks();

        self.restore_exit_bg2_scroll_to_all_layers();

        self.follower_link_state_mut()
            .restore_position_from_overworld_exit();
        if self.game_state.world.location.dungeon_room() < 0x0124 {

            let link_y = self.game_state.player.follower_link.y().wrapping_sub(0x10);
            self.follower_link_state_mut().set_y(link_y);
        }

        self.follower_link_state_mut().set_facing(2);
        if self.game_state.world.region.ow_entrance_value() == 0xffff {

            let link_y = self.game_state.player.follower_link.y().wrapping_add(0x20);
            self.follower_link_state_mut().set_y(link_y);
            self.follower_link_state_mut().set_facing(0);
        }


        let overworld_screen = self.exit_screen_index();
        self.set_overworld_screen_word(overworld_screen);
        self.set_overworld_map16_src_off(self.overworld_exit_map16_src_off());
        let src = self.overworld_map16_src_off();
        self.set_overworld_map16_y_unit((src.wrapping_sub(0x400) & 0x0f80) >> 7);
        self.set_overworld_map16_dst_off((src.wrapping_sub(0x10) & 0x003e) >> 1);

        self.restore_exit_camera_scroll();

        let exit_room_bounds = {
            let bounds = &self.game_state.world.camera_boundaries;
            (
                bounds.exit_room_bound_y_start(),
                bounds.exit_room_bound_y_end(),
                bounds.exit_room_bound_x_start(),
                bounds.exit_room_bound_x_end(),
            )
        };
        self.room_bounds_mut().set_packed_bounds(
            exit_room_bounds.0,
            exit_room_bounds.1,
            exit_room_bounds.2,
            exit_room_bounds.3,
        );
        self.restore_exit_scroll_targets();
        self.restore_exit_scroll_counters();
        let backup = &self.game_state.dungeon.entrance_backup;
        let (overworld, main, aux, sprite_graphics) = (
            backup.exit_tile_theme(0),
            backup.exit_tile_theme(1),
            backup.exit_tile_theme(2),
            backup.exit_tile_theme(3),
        );
        self.game_state.world.palette_theme
            .restore_exit_tile_themes(overworld, main, aux);
        self.sprite_system_mut()
            .restore_exit_graphics_index(sprite_graphics);
    }

    pub(super) fn LoadOverworldFromSpecialOverworld(&mut self) {
        self.memorized_tile_mut().clear_count();
        self.restore_spexit_area_index();
        self.restore_spexit_layer_masks();

        self.restore_special_exit_bg2_scroll_to_all_layers();

        self.special_exit_position_mut().restore_player_position();
        let overworld_screen = self.special_exit_screen_index();
        self.set_overworld_screen_word(overworld_screen);
        self.set_overworld_map16_src_off(self.overworld_spexit_map16_src_off());
        let src = self.overworld_map16_src_off();
        self.set_overworld_map16_y_unit((src.wrapping_sub(0x400) & 0x0f80) >> 7);
        self.set_overworld_map16_dst_off((src.wrapping_sub(0x10) & 0x003e) >> 1);

        self.restore_special_exit_camera_scroll();

        let special_exit_room_bounds = {
            let bounds = &self.game_state.world.camera_boundaries;
            (
                bounds.spexit_room_bound_y_start(),
                bounds.spexit_room_bound_y_end(),
                bounds.spexit_room_bound_x_start(),
                bounds.spexit_room_bound_x_end(),
            )
        };
        self.room_bounds_mut().set_packed_bounds(
            special_exit_room_bounds.0,
            special_exit_room_bounds.1,
            special_exit_room_bounds.2,
            special_exit_room_bounds.3,
        );
        self.restore_spexit_scroll_targets();
        self.restore_spexit_scroll_counters();
        self.game_state.world.palette_theme
            .restore_special_exit_tile_themes();
        self.sprite_system_mut()
            .restore_special_exit_graphics_index();

        let sc = self.game_state.world.location.overworld_screen_index() as usize;
        self.overworld_load_palettes(
            self.GetOverworldBgPalette(sc as u8),
            self.overworld_config_table().sprite_palette(sc),
        );
        self.palette_special_ow();
        self.follower_link_state_mut().set_quadrants(0, 2);
        self.set_fullsize_overworld_quadrants();
        self.follower_link_state_mut().disable_oam_offsets();
        {
            self.follower_link_state_mut().reset_direction_masks();
            self.follower_link_state_mut().set_z_low(0xff);
            self.follower_link_state_mut().set_actual_z_velocity(0xff);
        }
        self.link_reset_swimming_state();
        self.overworld_load_gfx_and_screen_size();
        self.set_overworld_right_bottom_bound_low(228);
        self.clear_overworld_big_area_high();
    }

    /// ROM: `Overworld_LoadGFXAndScreenSize`
    pub(super) fn overworld_load_gfx_and_screen_size(&mut self) {
        let i = self.game_state.world.location.overworld_screen_index() as usize;
        self.reset_incremental_vram_upload_counter();
        let graphics_index = self.overworld_config_table().sprite_graphics(i);
        self.sprite_system_mut().set_graphics_index(graphics_index);
        let aux_tile_theme_index = self.asset_u8(108, i);
        self.game_state.world.palette_theme
            .set_aux_tile_theme_index(aux_tile_theme_index);
        self.backup_overworld_big_area_low();

        let small = self.asset_u8(107, i & 0x3f) != 0;
        self.set_overworld_big_area_low(if small { 0 } else { 0x20 });
        self.set_overworld_right_bottom_bound_high(if small { 1 } else { 3 });
        let is_dark_world_screen =
            self.game_state.world.location.overworld_screen_index() & 0x40 != 0;
        let main_tile_theme_index = if is_dark_world_screen { 0x21 } else { 0x20 };
        self.game_state.world.palette_theme
            .set_main_tile_theme_index(main_tile_theme_index);
        let packs = 6 + if is_dark_world_screen { 8 } else { 0 };
        self.game_state.world.palette_theme
            .set_misc_sprites_graphics_index(VARIOUS_PACKS_OVERWORLD[packs]);

        let j = (self.game_state.world.location.overworld_screen_index() & 0xbf) as usize;
        self.set_overworld_offset_base_y(overworld_offset_base_y_c_index(j));
        self.set_overworld_offset_base_x(overworld_offset_base_x_c_index(j) >> 3);
        let mask = if self.overworld_is_big_area() {
            0x03f0
        } else {
            0x01f0
        };
        self.set_overworld_offset_mask_y(mask);
        self.set_overworld_offset_mask_x(mask >> 3);
    }

    /// ROM: `Overworld_SetCameraBoundaries`
    pub(super) fn overworld_set_camera_boundaries(&mut self, big: i32, area: i32) {
        assert!(
            (0..64).contains(&area),
            "Overworld_SetCameraBoundaries area out of range: {area}"
        );
        assert!(
            (0..=1).contains(&big),
            "Overworld_SetCameraBoundaries big out of range: {big}"
        );
        let area = area as usize;
        let big = big as usize;
        let ystart = OVERWORLD_AREA_BASE_Y[area];
        let xstart = OVERWORLD_AREA_BASE_X[area];
        self.room_bounds_mut().set_packed_bounds(
            ystart,
            ystart.wrapping_add(OVERWORLD_AREA_HEIGHTS_BY_SIZE[big]),
            xstart,
            xstart.wrapping_add(OVERWORLD_AREA_WIDTHS_BY_SIZE[big]),
        );
        let up_down = OVERWORLD_VERTICAL_SCROLL_TARGETS[area];
        self.set_up_down_scroll_target(up_down);
        self.set_up_down_scroll_target_end(
            up_down.wrapping_add(OVERWORLD_VERTICAL_SCROLL_SPANS_BY_SIZE[big]),
        );
        let left_right = OVERWORLD_HORIZONTAL_SCROLL_TARGETS[area];
        self.set_left_right_scroll_target(left_right);
        self.set_left_right_scroll_target_end(
            left_right.wrapping_add(OVERWORLD_HORIZONTAL_SCROLL_SPANS_BY_SIZE[big]),
        );
    }

    fn overworld_map_is_small(&self) -> bool {
        self.asset_u8(
            107,
            self.game_state.world.location.overworld_screen_index() as usize,
        ) != 0
    }

    fn overworld_map16_stripe_source_word(&self, source_offset: u16) -> u16 {
        // $82:F3DB/$82:F4A5 use `LDA [$00],Y` with a $7E:2000 base.
        // The 65816 therefore keeps reading contiguous WRAM when the 16-bit
        // source offset passes the nominal $2000-byte BG2 map page. Those
        // adjacent words are intentional inputs to edge stripes; clamping to
        // the typed BG2 page changes the published tilemap.
        read_le_u16(&self.ram, DUNG_BG2 + usize::from(source_offset))
    }

    fn overworld_map16_to_map8_word(&self, map8: &[u8], map16: u16, quarter: usize) -> u16 {
        read_word_from_slice(map8, ((map16 as usize) * 4 + quarter) * 2)
    }

    fn store_overworld_map16_load_state(&mut self, state: OverworldMap16LoadState) {
        self.set_overworld_map16_load_state(state);
    }

    fn store_overworld_prev_map16_load_state(&mut self, state: OverworldMap16LoadState) {
        self.set_overworld_prev_map16_load_state(state);
    }

    fn store_overworld_spexit_map16_src_off(&mut self, src_off: u16) {
        self.set_overworld_spexit_map16_src_off(src_off);
    }

    fn store_small_overworld_map16_scroll_backup(
        &mut self,
        state: SmallOverworldMap16ScrollBackupState,
    ) {
        self.set_small_overworld_map16_scroll_backup_state(state);
    }

    fn overworld_map16_src_off(&self) -> u16 {
        self.game_state.world.overworld.map16.active_load.src_off
    }

    fn overworld_map16_dst_off(&self) -> u16 {
        self.game_state.world.overworld.map16.active_load.dst_off
    }

    fn overworld_map16_y_unit(&self) -> u16 {
        self.game_state.world.overworld.map16.active_load.y_unit
    }

    fn set_overworld_map16_src_off(&mut self, src_off: u16) {
        let mut state = self.game_state.world.overworld.map16.active_load;
        state.src_off = src_off;
        self.store_overworld_map16_load_state(state);
    }

    fn set_overworld_map16_dst_off(&mut self, dst_off: u16) {
        let mut state = self.game_state.world.overworld.map16.active_load;
        state.dst_off = dst_off;
        self.store_overworld_map16_load_state(state);
    }

    fn set_overworld_map16_y_unit(&mut self, y_unit: u16) {
        let mut state = self.game_state.world.overworld.map16.active_load;
        state.y_unit = y_unit;
        self.store_overworld_map16_load_state(state);
    }

    /// ROM: `BufferAndBuildMap16Stripes_X`
    pub(super) fn buffer_and_build_map16_stripes_x(&mut self, dst: usize) -> usize {
        let map8 = self.GetMap16toMap8Table();
        for step in 0..164 {
            self.write_overworld_scroll_stripe_step(true, dst, step, &map8);
        }
        dst + 132
    }

    /// ROM: `BufferAndBuildMap16Stripes_Y`
    pub(super) fn buffer_and_build_map16_stripes_y(&mut self, dst: usize) -> usize {
        let map8 = self.GetMap16toMap8Table();
        for step in 0..162 {
            self.write_overworld_scroll_stripe_step(false, dst, step, &map8);
        }
        dst + 130
    }

    fn write_overworld_scroll_stripe_step(&mut self, horizontal: bool, dst: usize, step: u16, map8: &[u8]) {
        let direction = self.screen_transition_direction_bits();
        if step < 32 {
            let (strip_index, stride, rotation) = if horizontal {
                (usize::from((direction >> 1) & 1), 0x80, self.overworld_map16_y_unit())
            } else {
                (1 + usize::from((direction >> 2) & 1), 2, self.overworld_map16_dst_off())
            };
            let pos = self.overworld_map16_src_off()
                .wrapping_sub(OVERWORLD_MAP16_STRIP_BACKTRACK_BY_DIRECTION[strip_index])
                .wrapping_add(step * stride);
            let value = self.overworld_map16_stripe_source_word(pos);
            self.set_overworld_map16_stripe_word(usize::from((rotation + step) & 31), value);
            return;
        }
        let half_steps = if horizontal { 66 } else { 65 };
        assert!(step < 32 + half_steps * 2);
        let half = usize::from((step - 32) / half_steps);
        let operation = usize::from((step - 32) % half_steps);
        let unit = if horizontal { self.overworld_map16_dst_off() } else { self.overworld_map16_y_unit() };
        let (scale, quadrant, span, headers) = if horizontal { (2, 0x400, 33, 2) } else { (64, 0x800, 32, 1) };
        let address = (unit & 15) * scale + if unit >= 16 { quadrant } else { 0 }
            + half as u16 * if horizontal { 0x800 } else { 0x400 };
        let output = dst + half * (if horizontal { 66 } else { 65 });
        if operation < headers {
            self.write_overworld_vram_word(output + operation * span, address + operation as u16);
        } else {
            let tile = (operation - headers) / 4;
            let quarter = (operation - headers) % 4;
            let (asset_quarter, offset) = if horizontal {
                (quarter, [0, 33, 1, 34][quarter])
            } else { ([0, 2, 1, 3][quarter], [0, 32, 1, 33][quarter]) };
            let map16 = self.game_state.world.transient.overworld_map16_stripe_word(half * 16 + tile);
            let value = self.overworld_map16_to_map8_word(map8, map16, asset_quarter);
            self.write_overworld_vram_word(output + 1 + tile * 2 + offset, value);
        }
    }

    /// ROM: `BuildFullStripeDuringTransition_North`
    pub(super) fn build_full_stripe_during_transition_north(&mut self, dst: usize) -> usize {

        // $02:F2F1..F310: header, child JSR, offsets and return.

        self.write_overworld_vram_word(dst, 0x0080);
        let dst = self.buffer_and_build_map16_stripes_y(dst + 1);
        let src = self.overworld_map16_src_off().wrapping_sub(0x80);
        self.set_overworld_map16_src_off(src);
        let y_unit = self.overworld_map16_y_unit().wrapping_sub(1) & 0x1f;
        self.set_overworld_map16_y_unit(y_unit);
        dst
    }

    /// ROM: `BuildFullStripeDuringTransition_South`
    pub(super) fn build_full_stripe_during_transition_south(&mut self, dst: usize) -> usize {

        // $02:F325..F344; conversion body belongs to F482/F50A.

        self.write_overworld_vram_word(dst, 0x0080);
        let dst = self.buffer_and_build_map16_stripes_y(dst + 1);
        let src = self.overworld_map16_src_off().wrapping_add(0x80);
        self.set_overworld_map16_src_off(src);
        let y_unit = self.overworld_map16_y_unit().wrapping_add(1) & 0x1f;
        self.set_overworld_map16_y_unit(y_unit);
        dst
    }

    /// ROM: `BuildFullStripeDuringTransition_West`
    pub(super) fn build_full_stripe_during_transition_west(&mut self, dst: usize) -> usize {

        // $02:F363..F37E; two actual DEC $84 instructions.

        self.write_overworld_vram_word(dst, 0x8040);
        let dst = self.buffer_and_build_map16_stripes_x(dst + 1);
        let src = self.overworld_map16_src_off().wrapping_sub(2);
        self.set_overworld_map16_src_off(src);
        let off = self.overworld_map16_dst_off().wrapping_sub(1) & 0x1f;
        self.set_overworld_map16_dst_off(off);
        dst
    }

    /// ROM: `BuildFullStripeDuringTransition_East`
    pub(super) fn build_full_stripe_during_transition_east(&mut self, dst: usize) -> usize {

        // $02:F39D..F3B8; two actual INC $84 instructions.

        self.write_overworld_vram_word(dst, 0x8040);
        let dst = self.buffer_and_build_map16_stripes_x(dst + 1);
        let src = self.overworld_map16_src_off().wrapping_add(2);
        self.set_overworld_map16_src_off(src);
        let off = self.overworld_map16_dst_off().wrapping_add(1) & 0x1f;
        self.set_overworld_map16_dst_off(off);
        dst
    }

    pub(super) fn OverworldTransitionScrollAndLoadMap(&mut self) {
        let dst = match self.screen_transition_direction_bits() {
            1 => self.build_full_stripe_during_transition_east(0),
            2 => self.build_full_stripe_during_transition_west(0),
            4 => self.build_full_stripe_during_transition_south(0),
            8 => self.build_full_stripe_during_transition_north(0),
            _ => {
                self.set_submodule(0);
                panic!(
                    "OverworldTransitionScrollAndLoadMap invalid direction {}",
                    self.screen_transition_direction_bits()
                );
            }
        };
        self.write_overworld_vram_word(dst, 0xffff);
        self.write_overworld_vram_word(dst + 1, 0xffff);
        if dst != 0 {
            self.set_pending_nmi_subroutine(3);
        }
    }

    pub(super) fn CreateInitialNewScreenMapToScroll(&mut self) {
        let dir = self.screen_transition_direction_bits();
        assert!(matches!(dir, 1 | 2 | 4 | 8), "invalid initial scroll direction {dir}");
        let small = self.overworld_map_is_small();
        let map = self.game_state.world.overworld.map16.active_load;
        if small {
            let (src_off, dst_off, y_unit) = match dir {
                8 => (map.src_off.wrapping_sub(0x700), map.dst_off, 10),
                4 => (map.src_off & 0xff, map.dst_off, 24),
                2 => (map.src_off.wrapping_sub(0x20), 8, map.y_unit),
                1 => (map.src_off.wrapping_sub(0x60), 0x18, map.y_unit),
                _ => unreachable!(),
            };
            self.store_small_overworld_map16_scroll_backup(SmallOverworldMap16ScrollBackupState {
                src_off,
                dst_off,
                y_unit,
            });
        }
        let src = match (small, dir) {
            (true, 8) => 0x1390,
            (true, 4) => 0x0790,
            (true, 2) => 0x044e,
            (true, 1) => 0x041e,
            (false, 8) => map.src_off.wrapping_add(0x380),
            (false, 4) => (map.src_off & 0x7f).wrapping_add(0x780),
            (false, 2) => map.src_off.wrapping_add(14),
            (false, 1) => map.src_off.wrapping_sub(0x60).wrapping_add(0x1e),
            _ => unreachable!(),
        };
        self.set_overworld_map16_src_off(src);
        let horizontal = dir < 4;
        let stripes: u16 = if matches!(dir, 1 | 4) { 8 } else { 7 };
        if horizontal {
            if small {
                self.set_overworld_map16_y_unit(0);
            }
            self.set_overworld_map16_dst_off(if dir == 1 { 7 } else { 31 });
        } else {
            if small {
                self.set_overworld_map16_dst_off(0);
            }
            self.set_overworld_map16_y_unit(if dir == 4 { 7 } else { 31 });
        }
        self.set_screen_transition_direction_bits(if horizontal { 2 } else { 8 });
        self.set_pending_nmi_subroutine(3);
        self.write_overworld_vram_word(0, if horizontal { 0x8040 } else { 0x0080 });

        let map8 = self.GetMap16toMap8Table();
        let stripe_steps: u16 = if horizontal { 167 } else { 164 };
        let stores: u16 = if horizontal { 164 } else { 162 };
        let span = if horizontal { 132 } else { 130 };
        for stripe in 0..stripes {
            for within in 0..stores {
                self.write_overworld_scroll_stripe_step(
                    horizontal,
                    1 + usize::from(stripe) * span,
                    within,
                    &map8,
                );
            }
            if horizontal {
                self.set_overworld_map16_src_off(self.overworld_map16_src_off().wrapping_sub(2));
                self.set_overworld_map16_dst_off(
                    self.overworld_map16_dst_off().wrapping_sub(1) & 31,
                );
            } else {
                self.set_overworld_map16_src_off(
                    self.overworld_map16_src_off().wrapping_sub(0x80),
                );
                self.set_overworld_map16_y_unit(
                    self.overworld_map16_y_unit().wrapping_sub(1) & 31,
                );
            }
        }
        let _ = stripe_steps;
        self.write_overworld_vram_word(1 + usize::from(stripes) * span, 0xffff);
        if stripes == 8 {
            if horizontal {
                self.set_overworld_map16_dst_off(
                    self.overworld_map16_dst_off().wrapping_add(9) & 31,
                );
                self.set_overworld_map16_src_off(
                    self.overworld_map16_src_off().wrapping_sub(0x2e),
                );
            } else {
                self.set_overworld_map16_y_unit(
                    self.overworld_map16_y_unit().wrapping_add(9) & 31,
                );
                self.set_overworld_map16_src_off(
                    self.overworld_map16_src_off().wrapping_sub(0xb80),
                );
            }
        }
    }

    fn decompress_bank02_into(dst: &mut [u8], src: &[u8]) -> usize {
        let mut written = 0usize;
        let mut src_pos = 0usize;
        loop {
            let mut cmd = src[src_pos];
            src_pos += 1;
            if cmd == 0xff {
                return written;
            }

            let mut len;
            if cmd & 0xe0 != 0xe0 {
                len = (cmd & 0x1f) as usize + 1;
                cmd &= 0xe0;
            } else {
                let len_lo = src[src_pos];
                src_pos += 1;
                len = len_lo as usize + (((cmd & 3) as usize) << 8) + 1;
                cmd = (cmd << 3) & 0xe0;
            }

            if cmd == 0 {
                while len != 0 {
                    dst[written] = src[src_pos];
                    src_pos += 1;
                    written += 1;
                    len -= 1;
                }
            } else if cmd & 0x80 != 0 {
                let hi = src[src_pos] as usize;
                let lo = src[src_pos + 1] as usize;
                src_pos += 2;
                let mut offs = (hi << 8) | lo;
                while len != 0 {
                    dst[written] = dst[offs];
                    written += 1;
                    offs += 1;
                    len -= 1;
                }
            } else if cmd & 0x40 == 0 {
                let value = src[src_pos];
                src_pos += 1;
                while len != 0 {
                    dst[written] = value;
                    written += 1;
                    len -= 1;
                }
            } else if cmd & 0x20 == 0 {
                let lo = src[src_pos];
                let hi = src[src_pos + 1];
                src_pos += 2;
                while len != 0 {
                    dst[written] = lo;
                    written += 1;
                    len -= 1;
                    if len == 0 {
                        break;
                    }
                    dst[written] = hi;
                    written += 1;
                    len -= 1;
                }
            } else {
                let mut value = src[src_pos];
                src_pos += 1;
                while len != 0 {
                    dst[written] = value;
                    written += 1;
                    value = value.wrapping_add(1);
                    len -= 1;
                }
            }
        }
    }

    /// ROM: `Decompress_bank02`
    pub(super) fn decompress_bank02(&mut self, dst: usize, src: &[u8]) -> i32 {
        Self::decompress_bank02_into(&mut self.ram[dst..], src) as i32
    }

    /// ROM: `Overworld_DecompressAndDrawAllQuadrants`
    pub(super) fn overworld_decompress_and_draw_all_quadrants(&mut self) {
        let screen = i32::from(self.game_state.world.location.overworld_screen_index());
        for (dst, offset) in [(0x2000, 0), (0x2040, 1), (0x3000, 8), (0x3040, 9)] {
            self.overworld_decompress_and_draw_one_quadrant(dst, screen + offset);
        }
    }

    /// ROM: `Overworld_DecompressAndDrawOneQuadrant`
    pub(super) fn overworld_decompress_and_draw_one_quadrant(&mut self, dst: usize, screen: i32) {
        self.begin_overworld_quadrant_decode(screen);
        self.draw_overworld_quadrant_definitions(dst, 0, 256);
    }

    pub(super) fn begin_overworld_quadrant_decode(&mut self, screen: i32) {
        let hibytes = self.GetOverworldHibytes(screen);
        self.decompress_bank02(OVERWORLD_DECOMP_BUFFER, &hibytes);
        self.copy_overworld_map16_scratch_to_source_words_high(256);

        let lobytes = self.GetOverworldLobytes(screen);
        self.decompress_bank02(OVERWORLD_DECOMP_BUFFER, &lobytes);
        self.copy_overworld_map16_scratch_to_source_words_low(256);

        self.set_overworld_map16_decode_last(0xffff);
    }

    pub(super) fn draw_overworld_quadrant_definitions(
        &mut self,
        dst: usize,
        from_tile: u16,
        to_tile: u16,
    ) {
        assert!(from_tile <= to_tile && to_tile <= 256);
        for tile in from_tile..to_tile {
            let tile = usize::from(tile);
            let input = self
                .overworld_map16_decode()
                .source_word(tile * 2)
                .wrapping_mul(2);
            let tile_dst = dst + (tile / 16) * 256 + (tile % 16) * 4;
            self.overworld_parse_map32_definition(tile_dst, input);
        }
    }

    fn fill_map16_decode_block(&mut self, dst: usize, table: &[u8], x: usize) {
        self.fill_overworld_map16_decode_block(dst, table, x);
    }

    /// ROM: `Overworld_ParseMap32Definition`
    pub(super) fn overworld_parse_map32_definition(&mut self, dst: usize, input: u16) {
        self.prepare_overworld_map32_definition(input);
        let idx = (input & 7) as usize;
        self.write_decoded_overworld_map32_to_bg2_tilemap(dst, idx);
    }

    fn prepare_overworld_map32_definition(&mut self, input: u16) {
        let a = input & !7;
        if a != self.overworld_map16_decode().decode_last() {
            self.set_overworld_map16_decode_last(a);
            self.set_overworld_map16_decode_tmp(a >> 1);
            let x = (a >> 1) as usize + (a >> 2) as usize;
            let map0 = self
                .asset_raw(60)
                .expect("Overworld_ParseMap32Definition missing kMap32ToMap16_0 asset")
                .to_vec();
            let map1 = self
                .asset_raw(61)
                .expect("Overworld_ParseMap32Definition missing kMap32ToMap16_1 asset")
                .to_vec();
            let map2 = self
                .asset_raw(62)
                .expect("Overworld_ParseMap32Definition missing kMap32ToMap16_2 asset")
                .to_vec();
            let map3 = self
                .asset_raw(63)
                .expect("Overworld_ParseMap32Definition missing kMap32ToMap16_3 asset")
                .to_vec();
            self.fill_map16_decode_block(MAP16_DECODE_0_OVERWORLD, &map0, x);
            self.fill_map16_decode_block(MAP16_DECODE_1_OVERWORLD, &map1, x);
            self.fill_map16_decode_block(MAP16_DECODE_2_OVERWORLD, &map2, x);
            self.fill_map16_decode_block(MAP16_DECODE_3_OVERWORLD, &map3, x);
        }
    }

    /// ROM: `OverworldLoad_LoadSubOverlayMap32`
    pub(super) fn overworld_load_load_sub_overlay_map32(&mut self) {
        let si = self.game_state.world.location.overworld_screen_index() as i32;
        self.begin_overworld_quadrant_decode(si);
        self.draw_overworld_quadrant_definitions(0x4000, 0, 256);
    }

    pub(super) fn Map16ToMap8(&mut self, source_page: OverworldMap16SourcePage, r20: i32) {
        let upload_base = r20 as u16;
        let map16_src = self.overworld_map16_src_off().wrapping_add(0x1000);
        self.set_overworld_map16_src_off(map16_src);

        let map8 = self.GetMap16toMap8Table();
        for row in 0..32usize {
            let output = row * 0x100;
            let header = WORD_7F4000_OVERWORLD + row * 4;
            for step in 0..162u16 {
                self.write_overworld_map8_row_step(
                    source_page,
                    upload_base,
                    output,
                    header,
                    step,
                    &map8,
                );
            }
            self.set_overworld_map16_src_off(self.overworld_map16_src_off().wrapping_sub(0x80));
            self.set_overworld_map16_y_unit(self.overworld_map16_y_unit().wrapping_sub(1) & 0x1f);
        }
    }

    fn write_overworld_map8_row_step(
        &mut self,
        source_page: OverworldMap16SourcePage,
        upload_base: u16,
        output: usize,
        header: usize,
        step: u16,
        map8: &[u8],
    ) {
        if step < 32 {
            let yr = (self
                .overworld_map16_src_off()
                .wrapping_sub(0x410)
                .wrapping_add(step * 2)
                & 0x1fff) as usize;
            let xr = (usize::from(self.overworld_map16_dst_off()) + usize::from(step)) & 0x1f;
            let value = self
                .overworld_map16_decode()
                .source_page_word(source_page, yr);
            self.set_overworld_map16_stripe_word(xr, value);
            return;
        }
        assert!(step < 162);
        let half = usize::from((step - 32) / 65);
        let operation = usize::from((step - 32) % 65);
        if operation == 0 {
            let y = self.overworld_map16_y_unit();
            let destination = ((y & 15) * 64 + if y >= 16 { 0x800 } else { 0 })
                .wrapping_add(half as u16 * 0x400);
            self.write_vram_upload_absolute_word(header + half * 2, destination | upload_base);
        } else {
            let tile = (operation - 1) / 4;
            let quarter = [0, 2, 1, 3][(operation - 1) % 4];
            let offset = [0, 64, 2, 66][(operation - 1) % 4];
            let map16 = self
                .game_state
                .world
                .transient
                .overworld_map16_stripe_word(half * 16 + tile);
            let value = self.overworld_map16_to_map8_word(map8, map16, quarter);
            self.dungeon_bg2_attributes_mut()
                .import_aliased_map8_word(output + half * 128 + tile * 4 + offset, value);
        }
    }

    pub(super) fn SomeTileMapChange(&mut self) {
        self.overworld_decompress_and_draw_all_quadrants();
        for i in 0..64 {
            self.dungeon_room_tilemaps_mut().set_bg1_tile(i, 0x0dc4);
        }
        self.overworld_handle_overlays_and_bomb_doors();
        self.increment_submodule();
    }

    /// ROM: `Module09_LoadNewMapAndGFX`
    pub(super) fn module09_load_new_map_and_gfx(&mut self) {
        self.set_overworld_peg_puzzle_progress(0);
        self.SomeTileMapChange();
        self.increment_core_update_disable_flag();
        self.CreateInitialNewScreenMapToScroll();
        self.LoadNewSpriteGFXSet();
    }

    /// ROM: `Overworld_DrawQuadrantsAndOverlays`
    pub(super) fn overworld_draw_quadrants_and_overlays(&mut self) {
        self.overworld_decompress_and_draw_all_quadrants();
        self.finish_overworld_draw_quadrants_and_overlays();
    }

    pub(super) fn finish_overworld_draw_quadrants_and_overlays(&mut self) {
        for i in 0..64 {
            self.dungeon_room_tilemaps_mut().set_bg1_tile(i, 0x0dc4);
        }
        let mut pos = self.game_state.world.region.ow_entrance_value();
        if pos != 0 && pos != 0xffff {
            if pos < 0x8000 {
                self.dungeon_room_tilemaps_mut()
                    .set_bg2_tile_by_byte_pos(pos, 0x0da4);
                self.overworld_memorize_map16_change(pos, 0x0da4);
                self.dungeon_room_tilemaps_mut()
                    .set_bg2_tile_by_byte_pos(pos.wrapping_add(2), 0x0da6);
                self.overworld_memorize_map16_change(pos.wrapping_add(2), 0x0da6);
            } else {
                pos &= 0x1fff;
                self.dungeon_room_tilemaps_mut()
                    .set_bg2_tile_by_byte_pos(pos, 0x0db4);
                self.overworld_memorize_map16_change(pos, 0x0db4);
                self.dungeon_room_tilemaps_mut()
                    .set_bg2_tile_by_byte_pos(pos.wrapping_add(2), 0x0db5);
                self.overworld_memorize_map16_change(pos.wrapping_add(2), 0x0db5);
            }
            self.set_ow_entrance_value(0);
        }
        self.overworld_handle_overlays_and_bomb_doors();
        let screen_byte = self.game_state.world.location.overworld_screen_index() as usize;
        if screen_byte < SECONDARY_OVERLAY_BY_OVERWORLD_SCREEN.len() {}
    }

    /// ROM: `MirrorBonk_RecoverChangedTiles`
    pub(super) fn mirror_bonk_recover_changed_tiles(&mut self) {
        let count = self.game_state.memorized_tiles.count() >> 1;
        for i in 0..count as usize {
            let memorized_tiles = &self.game_state.memorized_tiles;
            let pos = memorized_tiles.entry_addr(i);
            let value = memorized_tiles.entry_value(i);
            self.dungeon_room_tilemaps_mut()
                .set_bg2_tile_by_byte_pos(pos, value);
        }
    }

    /// ROM: `CheckForNewlyLoadedMapAreas_North`
    pub(super) fn check_for_newly_loaded_map_areas_north(&mut self, dst: usize) -> usize {
        // $02:F2C8/$F2CF JSR $F2DD; stripe construction is a separate child.


        let src = self.overworld_map16_src_off();
        if (src as i16).wrapping_sub(0x80) < 0 {


            return dst;
        }

        let mut dst = dst;
        if !self.overworld_map_is_small() {

            self.write_overworld_vram_word(dst, 0x0080);
            dst = self.buffer_and_build_map16_stripes_y(dst + 1);
        }

        self.set_overworld_map16_src_off(src.wrapping_sub(0x80));
        let y_unit = self.overworld_map16_y_unit().wrapping_sub(1) & 0x1f;
        self.set_overworld_map16_y_unit(y_unit);

        dst
    }

    /// ROM: `CheckForNewlyLoadedMapAreas_South`
    pub(super) fn check_for_newly_loaded_map_areas_south(&mut self, dst: usize) -> usize {
        // $02:F2B3/$F2BA JSR $F311; only this caller's executed instructions.


        let src = self.overworld_map16_src_off();
        if src >= 0x1800 {


            return dst;
        }

        let mut dst = dst;
        if !self.overworld_map_is_small() {

            self.write_overworld_vram_word(dst, 0x0080);
            dst = self.buffer_and_build_map16_stripes_y(dst + 1);
        }

        self.set_overworld_map16_src_off(src.wrapping_add(0x80));
        let y_unit = self.overworld_map16_y_unit().wrapping_add(1) & 0x1f;
        self.set_overworld_map16_y_unit(y_unit);

        dst
    }

    /// ROM: `CheckForNewlyLoadedMapAreas_West`
    pub(super) fn check_for_newly_loaded_map_areas_west(&mut self, dst: usize) -> usize {
        // $02:F2AC JSR $F345, including each executed normalization pass.


        let mut pos = self.overworld_map16_src_off();

        while pos >= 0x80 {

            pos = pos.wrapping_sub(0x80);

        }


        if pos == 0 {


            return dst;
        }

        let mut dst = dst;
        if !self.overworld_map_is_small() {

            self.write_overworld_vram_word(dst, 0x8040);
            dst = self.buffer_and_build_map16_stripes_x(dst + 1);
        }

        let src = self.overworld_map16_src_off().wrapping_sub(2);
        self.set_overworld_map16_src_off(src);
        let off = self.overworld_map16_dst_off().wrapping_sub(1) & 0x1f;
        self.set_overworld_map16_dst_off(off);

        dst
    }

    /// ROM: `CheckForNewlyLoadedMapAreas_East`
    pub(super) fn check_for_newly_loaded_map_areas_east(&mut self, dst: usize) -> usize {
        // $02:F2A5 JSR $F37F; the $F3B9 stripe child keeps its own cost.


        let mut pos = self.overworld_map16_src_off();

        while pos >= 0x80 {

            pos = pos.wrapping_sub(0x80);

        }


        if pos >= 0x60 {


            return dst;
        }

        let mut dst = dst;
        if !self.overworld_map_is_small() {

            self.write_overworld_vram_word(dst, 0x8040);
            dst = self.buffer_and_build_map16_stripes_x(dst + 1);
        }

        let src = self.overworld_map16_src_off().wrapping_add(2);
        self.set_overworld_map16_src_off(src);
        let off = self.overworld_map16_dst_off().wrapping_add(1) & 0x1f;
        self.set_overworld_map16_dst_off(off);

        dst
    }

    pub(super) fn OverworldHandleMapScroll(&mut self) {


        let dir = self.screen_transition_direction_bits();
        let _entry = match dir { 1 => 0x02f2a5, 2 => 0x02f2ac, 4 => 0x02f2b3,
            5 | 6 => 0x02f2ba, 8 => 0x02f2c8, 9 | 10 => 0x02f2cf, _ => 0 };


        let dst = match dir {
            1 => {
                let dst = self.check_for_newly_loaded_map_areas_east(0);
                self.clear_screen_transition_direction_bits();
                dst
            }
            2 => {
                let dst = self.check_for_newly_loaded_map_areas_west(0);
                self.clear_screen_transition_direction_bits();
                dst
            }
            4 => {
                let dst = self.check_for_newly_loaded_map_areas_south(0);
                self.clear_screen_transition_direction_bits();
                dst
            }
            5 | 6 => {
                let dst = self.check_for_newly_loaded_map_areas_south(0);
                self.and_screen_transition_direction_bits(3);
                dst
            }
            8 => {
                let dst = self.check_for_newly_loaded_map_areas_north(0);
                self.clear_screen_transition_direction_bits();
                dst
            }
            9 | 10 => {
                let dst = self.check_for_newly_loaded_map_areas_north(0);
                self.and_screen_transition_direction_bits(3);
                dst
            }
            _ => {
                self.set_submodule(0);
                panic!("OverworldHandleMapScroll invalid direction {dir}");
            }
        };
        self.write_overworld_vram_word(dst, 0xffff);
        self.write_overworld_vram_word(dst + 1, 0xffff);
        if dst != 0 {

            self.set_pending_nmi_subroutine(3);
        }

        let screen_transition = self.screen_transition_direction_bits();
        self.set_screen_transition(screen_transition);
    }

    /// ROM: `Overworld_RunScrollTransition`
    pub(super) fn overworld_run_scroll_transition(&mut self) {
        self.link_handle_moving_animation_full_long_entry();
        self.graphics_incremental_vram_upload();
        let rv = self.OverworldScrollTransition();
        if rv & 0x0f == 0 {
            let direction_bits = self.edge_transition_direction_bits();
            self.set_screen_transition_direction_bits(direction_bits);
            self.OverworldTransitionScrollAndLoadMap();
            self.clear_screen_transition_direction_bits();
        }
    }

    /// ROM: `Module09_LoadNewSprites`
    pub(super) fn module09_load_new_sprites(&mut self) {
        if self.screen_transition() == 1 {
            let bg2v = self
                .game_state
                .display
                .ppu_scroll_copy
                .bg2_v_copy2()
                .wrapping_add(2);
            self.set_bg2_y(bg2v);
            let link_y = self.game_state.player.follower_link.y().wrapping_add(2);
            self.follower_link_state_mut().set_y(link_y);
        }
        self.sprite_overworld_reload_all_just_load();
        self.memorized_tile_mut().clear_count();
        if self.game_state.inventory.save_progress.progress_indicator() >= 2
            && self.game_state.frame.submodule != 18
        {
            self.overworld_set_fixed_col_and_scroll();
        }
        self.overworld_start_scroll_transition();
    }

    /// ROM: `Overworld_StartScrollTransition`
    pub(super) fn overworld_start_scroll_transition(&mut self) {
        self.increment_submodule();
        if self.edge_transition_direction_bits() >= 4 {
            let direction_bits = self.edge_transition_direction_bits();
            self.set_screen_transition_direction_bits(direction_bits);
            self.OverworldTransitionScrollAndLoadMap();
            self.clear_screen_transition_direction_bits();
        }
    }

    /// ROM: `Overworld_EaseOffScrollTransition`
    pub(super) fn overworld_ease_off_scroll_transition(&mut self) {
        if self.overworld_map_is_small() {
            let direction_bits = self.edge_transition_direction_bits();
            self.set_screen_transition_direction_bits(direction_bits);
            self.OverworldTransitionScrollAndLoadMap();
            self.clear_screen_transition_direction_bits();
        }
        self.increment_subsubmodule();
        if self.game_state.frame.subsubmodule < 8 {
            return;
        }
        let dir = self.edge_transition_direction_bits();
        if (dir == 8 || dir == 2) && self.game_state.frame.subsubmodule < 9 {
            return;
        }

        self.set_subsubmodule(0);
        self.set_edge_transition_direction_bits(0);

        if self.overworld_map_is_small() {
            // RAM-resident backup (C reads orange_blue_barrier_state / word_7EC174 /
            // word_7EC176 live): a dungeon visit may legitimately have overwritten
            // the barrier-aliased src_off word.
            let backup = SmallOverworldMap16ScrollBackupState::load_from_ram(&self.ram);
            self.store_overworld_map16_load_state(OverworldMap16LoadState {
                src_off: backup.src_off,
                dst_off: backup.dst_off,
                y_unit: backup.y_unit,
            });
        }
        self.increment_submodule();
        self.follower_disable();
    }

    pub(super) fn OverworldHandleTransitions(&mut self) {
        // $02:A5E1 JSR $A9C4. Complete self body, excluding map scrolling,
        // edge eligibility, room reset, graphics and palette children.


        if self.has_screen_transition_direction_bits() {

            self.OverworldHandleMapScroll();
        }


        let current_area = self.game_state.world.region.current_area_of_player_word();
        let area_half = (self.game_state.world.region.current_area_of_player() >> 1) as usize;
        let bounds = self.overworld_right_bottom_scroll_bound();
        let mut transition: Option<(u8, usize)> = None;

        if self.game_state.player.follower_link.y_velocity() != 0 {

            let dir = self.game_state.player.follower_link.direction() & 12;
            let t = self
                .game_state
                .player
                .follower_link
                .y()
                .wrapping_sub(OVERWORLD_AREA_BASE_Y[area_half]);
            if t < 4 {

                transition = Some((dir, 3));
            } else {

                if t >= bounds {

                    transition = Some((dir, 2));
                }
            }
        }

        if transition.is_none() {

            if self.game_state.player.follower_link.x_velocity() != 0 {

                let dir = self.game_state.player.follower_link.direction() & 3;
                let t = self
                    .game_state
                    .player
                    .follower_link
                    .x()
                    .wrapping_sub(OVERWORLD_AREA_BASE_X[area_half]);
                if t < 6 {

                    transition = Some((dir, 1));
                } else {

                    if t >= bounds.wrapping_add(4) {
                        transition = Some((dir, 0));
                    }
                }
            }
        }

        let Some((dir, y_idx)) = transition else {
            // ROM $02:AA2E

            self.overworld_check_special_switch_area();

            return;
        };


        let expected_dir = [1u8, 2, 4, 8][y_idx];
        let rejected = if expected_dir != dir {
            true
        } else {


            let rejected = self.link_check_for_edge_screen_transition();


            rejected
        };
        if rejected {
            // ROM $02:AA2E
            // JSL/RTS have the same work in either incoming accumulator width.

            self.overworld_check_special_switch_area();

            return;
        }


        self.dungeon_reset_torch_background_and_player_inner();

        let mut map16 = self.overworld_map16_src_off();
        map16 &= SPECIAL_SWITCH_MAP16_MASKS[y_idx];
        let pushed = (current_area.wrapping_add_signed(SPECIAL_SWITCH_AREA_DELTAS[y_idx]) >> 1)
            as usize
            & 0x3f;
        let map16_add = SPECIAL_SWITCH_MAP16_OFFSETS[y_idx * 64 + pushed];
        map16 = map16.wrapping_add(map16_add);
        self.set_overworld_map16_src_off(map16);

        let old_screen = self.game_state.world.location.overworld_screen_index();
        if old_screen == 0x2a {

            self.set_ambient_sound_effect(0x80);
        }


        let new_area = OVERWORLD_AREA_TILEMAP_HEADS[pushed]
            | self.game_state.inventory.save_progress.dark_world_state();
        self.set_overworld_screen(new_area);
        self.set_overworld_area_index(new_area);
        let has_music = if self.game_state.inventory.save_progress.dark_world_state() == 0 {

            true
        } else {

            let has_pearl = self.game_state.inventory.items.moon_pearl() != 0;

            has_pearl
        };
        if has_music {

            let music = self.overworld_config_table().music(new_area as usize);
            if music & 0xf0 == 0 {

                self.set_ambient_sound_effect(5);
            }

            if !self.zelda_is_playing_music_track(music & 0x0f) {

                self.set_music_control(0xf1);
            }
        }


        self.overworld_load_gfx_and_screen_size();

        self.set_submodule(1);
        self.set_edge_transition_direction_bits(dir);
        self.set_screen_transition_direction_bits(dir);
        let dir_enum = self.DirToEnum(dir as i32) as u8;
        // $02:AAC7 shifts the actual direction until its first set bit.
        let mut remaining = dir;
        loop {

            if remaining & 1 != 0 { break; }

            remaining >>= 1;
        }

        self.set_transition_direction_enum(dir_enum);
        self.set_screen_transition(dir_enum);
        self.set_ow_entrance_value(0);
        // C clears only the LOW byte here (`dung_savegame_info[BIG_ROCK] = 0`, a u8 write),
        // leaving the high byte intact (e.g. 0x0100 stays 0x0100). Clearing the whole u16
        // would blank a live big-rock starting address and then re-project 0 over RAM.
        let big_rock = self
            .game_state
            .dungeon
            .object_tracking
            .big_rock_starting_address();
        self.game_state.dungeon.object_tracking
            .set_big_rock_starting_address(big_rock & 0xff00);
        self.set_transition_counter(0);

        let mosaic = if old_screen & 0x3f == 0 {

            true
        } else {

            let mosaic = self.game_state.world.location.overworld_screen_index() & 0xbf == 0;

            mosaic
        };
        if mosaic {

            self.set_subsubmodule(0);
            self.set_submodule(13);
            self.set_mosaic_copy(0);
            self.clear_mosaic_level();
        } else {

            let sc = self.game_state.world.location.overworld_screen_index() as usize;
            self.overworld_load_palettes(
                self.GetOverworldBgPalette(sc as u8),
                self.overworld_config_table().sprite_palette(sc),
            );

            self.overworld_copy_palettes_to_cache();

        }
    }

    /// ROM: `Overworld_OperateCameraScroll`
    pub(super) fn overworld_operate_camera_scroll(&mut self) {
        let z = if self.game_state.world.transient.allow_scroll_z() != 0
            && self.game_state.player.follower_link.z() != 0xffff
        {
            self.game_state.player.follower_link.z()
        } else {
            0
        };
        let y = self
            .game_state
            .player
            .follower_link
            .y()
            .wrapping_sub(z)
            .wrapping_add(12);

        let link_y_velocity = self.game_state.player.follower_link.y_velocity();
        if link_y_velocity != 0 {
            let vy = if (link_y_velocity as i8).is_negative() {
                -1
            } else {
                1
            };
            let mut av = if (link_y_velocity as i8).is_negative() {
                (!link_y_velocity).wrapping_add(1)
            } else {
                link_y_velocity
            };
            let mut r4 = 0u16;
            while av != 0 {
                if (link_y_velocity as i8).is_negative() {
                    if y <= self
                        .game_state
                        .world
                        .camera_boundaries
                        .camera_y_coord_scroll_low()
                    {
                        r4 = r4.wrapping_add(self.OverworldCameraBoundaryCheck(6, 0, vy, 0) as u16);
                    }
                } else if y
                    >= self
                        .game_state
                        .world
                        .camera_boundaries
                        .camera_y_coord_scroll_hi()
                {
                    r4 = r4.wrapping_add(self.OverworldCameraBoundaryCheck(6, 2, vy, 0) as u16);
                }
                av = av.wrapping_sub(1);
            }
            self.set_overworld_vertical_scroll_delta(r4);
            let oi = self.game_state.world.region.overlay_index();
            if oi != 0x97 && oi != 0x9d && r4 != 0 {
                let (subp, mut scroll) = if oi == 0xb5 || oi == 0xbe {
                    ((r4 & 3) << 14, r4 >> 2)
                } else {
                    ((r4 & 1) << 15, r4 >> 1)
                };
                if scroll
                    >= if oi == 0xb5 || oi == 0xbe {
                        0x3000
                    } else {
                        0x7000
                    }
                {
                    scroll |= 0xf000;
                }
                self.add_bg1_v_live_subpixel(subp, scroll);
                if self.game_state.world.location.overworld_screen_index() & 0x3f == 0x1b {
                    let bg1 = self.game_state.display.ppu_scroll_copy.bg1_v_copy2();
                    if bg1 <= 0x0600 {
                        self.set_bg1_y(0x0600);
                    } else if bg1 >= 0x06c0 {
                        self.set_bg1_y(0x06c0);
                    }
                }
            }
        }

        let x = self.game_state.player.follower_link.x().wrapping_add(8);
        let link_x_velocity = self.game_state.player.follower_link.x_velocity();
        if link_x_velocity != 0 {
            let vx = if (link_x_velocity as i8).is_negative() {
                -1
            } else {
                1
            };
            let mut ax = if (link_x_velocity as i8).is_negative() {
                (!link_x_velocity).wrapping_add(1)
            } else {
                link_x_velocity
            };
            let mut r4 = 0u16;
            while ax != 0 {
                if (link_x_velocity as i8).is_negative() {
                    if x <= self
                        .game_state
                        .world
                        .camera_boundaries
                        .camera_x_coord_scroll_low()
                    {
                        r4 = r4.wrapping_add(self.OverworldCameraBoundaryCheck(0, 4, vx, 4) as u16);
                    }
                } else if x
                    >= self
                        .game_state
                        .world
                        .camera_boundaries
                        .camera_x_coord_scroll_hi()
                {
                    r4 = r4.wrapping_add(self.OverworldCameraBoundaryCheck(0, 6, vx, 4) as u16);
                }
                ax = ax.wrapping_sub(1);
            }
            self.set_overworld_horizontal_scroll_delta(r4);
            let oi = self.game_state.world.region.overlay_index();
            if oi != 0x97 && oi != 0x9d && r4 != 0 {
                let (subp, mut scroll) = if oi == 0x95 || oi == 0x9e {
                    ((r4 & 3) << 14, r4 >> 2)
                } else {
                    ((r4 & 1) << 15, r4 >> 1)
                };
                if scroll
                    >= if oi == 0x95 || oi == 0x9e {
                        0x3000
                    } else {
                        0x7000
                    }
                {
                    scroll |= 0xf000;
                }
                self.add_bg1_h_live_subpixel(subp, scroll);
            }
        }

        if self.game_state.world.location.overworld_screen_index() != 0x47 {
            if self.game_state.world.region.overlay_index() == 0x9c {
                self.subtract_bg1_v_live_subpixel(0x2000);
                let scroll_delta = self.overworld_vertical_scroll_delta();
                let bg1_v = self
                    .game_state
                    .display
                    .ppu_scroll_copy
                    .bg1_v_copy2()
                    .wrapping_add(scroll_delta);
                self.set_bg1_y(bg1_v);
                self.copy_bg2_h_live_to_bg1_h_live();
            } else if self.game_state.world.region.overlay_index() == 0x97
                || self.game_state.world.region.overlay_index() == 0x9d
            {
                self.add_bg1_v_live_subpixel(0x2000, 0);
                self.add_bg1_h_live_subpixel(0x2000, 0);
            }
        }

        if self.game_state.world.location.dungeon_room() == 0x0181 {
            let bg2v = self.game_state.display.ppu_scroll_copy.bg2_v_copy2() | 0x0100;
            self.set_bg1_y(bg2v);
            self.copy_bg2_h_live_to_bg1_h_live();
        }
    }

    pub(super) fn OverworldCameraBoundaryCheck(
        &mut self,
        xa: i32,
        ya: i32,
        vd: i32,
        r8: i32,
    ) -> i32 {
        let ya = (ya >> 1) as usize;
        let r8 = (r8 >> 1) as usize;
        let vertical_axis = xa != 0;
        if self
            .game_state
            .display
            .ppu_scroll_copy
            .bg2_copy2_for_axis(vertical_axis)
            == self.game_state.world.room_bounds.packed_bound(ya)
        {
            self.clear_opposed_scroll_counters(ya);
            return 0;
        }
        self.add_bg2_copy2_for_axis_signed(vertical_axis, vd as i16);

        let horizontal = r8 != 0;
        self.add_camera_scroll_for_axis(horizontal, vd as i16);

        let mut value = self
            .game_state
            .world
            .camera_boundaries
            .overworld_scroll_counter_for_axis(ya)
            .wrapping_add(1);
        if (value.wrapping_sub(0x10) as i16) >= 0 {
            value = value.wrapping_sub(0x10);
            self.or_screen_transition_direction_bits(OVERWORLD_SCROLL_DIRECTION_BITS[ya] as u8);
        }
        self.set_opposed_scroll_counter_pair(ya, value);
        vd
    }

    pub(super) fn OverworldScrollTransition(&mut self) -> i32 {
        self.increment_transition_counter();
        let y = self.screen_transition() as usize;
        let d = OVERWORLD_TRANSITION_SCROLL_DELTAS[y];
        let rv;
        if y < 2 {
            self.set_overworld_vertical_scroll_delta_low(d as u8);
            rv = self
                .game_state
                .display
                .ppu_scroll_copy
                .bg2_v_copy2()
                .wrapping_add_signed(d);
            self.set_bg2_y(rv);
            if self.game_state.world.location.overworld_screen_index() != 0x1b
                && self.game_state.world.location.overworld_screen_index() != 0x5b
            {
                self.set_bg1_y(rv);
            }
            if self.transition_counter() >= OVERWORLD_TRANSITION_PLAYER_MOVE_FRAMES[y] {
                let link_y = self
                    .game_state
                    .player
                    .follower_link
                    .y()
                    .wrapping_add_signed(d);
                self.follower_link_state_mut().set_y(link_y);
            }
            if rv
                != self
                    .game_state
                    .world
                    .camera_boundaries
                    .up_down_scroll_target(y)
            {
                return rv as i32;
            }
            if y == 0 {
                let bg2 = self
                    .game_state
                    .display
                    .ppu_scroll_copy
                    .bg2_v_copy2()
                    .wrapping_sub(2);
                self.set_bg2_y(bg2);
            }
            let link_y = self.game_state.player.follower_link.y() & !7;
            self.follower_link_state_mut().set_y(link_y);
            let camera_hi = link_y
                .wrapping_add_signed(OVERWORLD_TRANSITION_CAMERA_OFFSETS[y])
                .wrapping_add(11);
            self.set_camera_scroll_from_link_for_axis(false, camera_hi);
            self.clear_opposed_scroll_counters(0);
        } else {
            self.set_overworld_horizontal_scroll_delta_low(d as u8);
            rv = self
                .game_state
                .display
                .ppu_scroll_copy
                .bg2_h_copy2()
                .wrapping_add_signed(d);
            self.set_bg2_x(rv);
            if self.game_state.world.location.overworld_screen_index() != 0x1b
                && self.game_state.world.location.overworld_screen_index() != 0x5b
            {
                self.set_bg1_x(rv);
            }
            if self.transition_counter() >= OVERWORLD_TRANSITION_PLAYER_MOVE_FRAMES[y] {
                let link_x = self
                    .game_state
                    .player
                    .follower_link
                    .x()
                    .wrapping_add_signed(d);
                self.follower_link_state_mut().set_x(link_x);
            }
            if rv
                != self
                    .game_state
                    .world
                    .camera_boundaries
                    .up_down_scroll_target(y)
            {
                return rv as i32;
            }
            let link_x = self.game_state.player.follower_link.x() & !7;
            self.follower_link_state_mut().set_x(link_x);
            let camera_hi = link_x
                .wrapping_add_signed(OVERWORLD_TRANSITION_CAMERA_OFFSETS[y])
                .wrapping_add(11);
            self.set_camera_scroll_from_link_for_axis(true, camera_hi);
            self.clear_opposed_scroll_counters(2);
        }

        let area = ((self.game_state.world.region.current_area_of_player_word() >> 1) as i16)
            + OVERWORLD_ADJACENT_AREA_DELTAS[y];
        self.overworld_set_camera_boundaries(
            if self.overworld_is_big_area() { 1 } else { 0 },
            area as i32,
        );
        self.set_flag_overworld_area_changed(1);
        self.increment_submodule();
        self.set_subsubmodule(0);
        self.set_transition_counter(0);
        self.sprite_initialize_slots();
        rv as i32
    }

    /// ROM: `Overworld_FinalizeEntryOntoScreen`
    pub(super) fn overworld_finalize_entry_onto_screen(&mut self) {
        self.link_handle_moving_animation_full_long_entry();
        let transition_dir = self.transition_direction_enum();
        let mut d: i16 = if transition_dir & 1 != 0 { 2 } else { -2 };
        if transition_dir & 2 != 0 {
            let link_x = self
                .game_state
                .player
                .follower_link
                .x()
                .wrapping_add_signed(d);
            self.follower_link_state_mut().set_x(link_x);
            d = link_x as i16;
        } else {
            let link_y = self
                .game_state
                .player
                .follower_link
                .y()
                .wrapping_add_signed(d);
            self.follower_link_state_mut().set_y(link_y);
            d = link_y as i16;
        }
        if (d & 0x00fe)
            == i16::from(OVERWORLD_ENTRY_SETTLE_COORDINATES[usize::from(transition_dir)])
        {
            self.set_submodule(0);
            self.set_subsubmodule(0);
            let m = self
                .overworld_config_table()
                .music(self.game_state.world.location.overworld_screen_index() as usize);
            self.set_ambient_sound_effect(m >> 4);
            if self.game_state.system_signals.current_music_control() == 0xf1 {
                self.set_music_control(m & 0x0f);
            }
        }
        self.overworld_operate_camera_scroll();
        if self.has_screen_transition_direction_bits() {
            self.OverworldHandleMapScroll();
        }
    }

    /// ROM: `Overworld_Func1F`
    pub(super) fn overworld_func1f(&mut self) {
        self.link_handle_moving_animation_full_long_entry();
        let transition_dir = self.transition_direction_enum();
        let vel: i8 = if transition_dir & 1 != 0 { 1 } else { -1 };
        if transition_dir & 2 != 0 {
            let link_x = self
                .game_state
                .player
                .follower_link
                .x()
                .wrapping_add_signed(vel as i16);
            self.follower_link_state_mut().set_x(link_x);
            self.follower_link_state_mut().set_x_velocity(vel as u8);
        } else {
            let link_y = self
                .game_state
                .player
                .follower_link
                .y()
                .wrapping_add_signed(vel as i16);
            self.follower_link_state_mut().set_y(link_y);
            self.follower_link_state_mut().set_y_velocity(vel as u8);
        }
        if self.decrement_overworld_transition_countdown() == 0 {
            self.set_main_module(9);
            self.set_subsubmodule(0);
            self.set_submodule(0);
        }
        self.overworld_operate_camera_scroll();
    }

    /// ROM: `Module08_02_LoadAndAdvance`
    pub(super) fn module08_02_load_and_advance(&mut self) {
        self.overworld_load_and_build_screen();
        self.set_main_module(16);
        self.set_submodule(0);
        self.set_subsubmodule(0);
    }

    /// ROM: `Palette_AnimGetMasterSword2`
    pub(super) fn palette_anim_get_master_sword2(&mut self) {
        let aux = self
            .game_state
            .display
            .palette_buffer
            .aux_full_slice()
            .to_vec();
        self.backup_overworld_palette_from_tagged(
            &aux,
            crate::game_state::PaletteSliceSource::MirrorBank(zelda3_palette::Bank::Aux),
        );
        for i in 0..256 {
            self.set_aux_color_constant(i, 0x7fff);
        }
        self.copy_color(
            (zelda3_palette::Bank::Main, 0),
            (zelda3_palette::Bank::Main, 32),
        );
        self.set_countdown(0);
        self.set_darkening_or_lightening_screen(2);
        self.increment_subsubmodule();
    }

    /// ROM: `Palette_AnimGetMasterSword`
    pub(super) fn palette_anim_get_master_sword(&mut self) {
        if self.game_state.frame.subsubmodule == 0 {
            self.palette_anim_get_master_sword2();
            return;
        }

        self.palette_filter_blinding_white();
        if self
            .game_state
            .display
            .palette_filter
            .darkening_or_lightening_screen()
            == 0xff
        {
            for i in 0..8 {
                self.set_main_color_constant(0x58 + i, 0);
                self.set_aux_color_constant(0x58 + i, 0);
            }
            self.set_countdown(0);
            self.set_darkening_or_lightening_screen(0);
            self.set_submodule(0);
        } else {
            self.palette_anim_get_master_sword3();
        }
    }

    /// ROM: `Palette_AnimGetMasterSword3`
    pub(super) fn palette_anim_get_master_sword3(&mut self) {
        if self
            .game_state
            .display
            .palette_filter
            .darkening_or_lightening_screen()
            != 0
            || self.game_state.display.palette_filter.countdown() != 31
        {
            return;
        }
        let mapbak = self
            .game_state
            .display
            .palette_buffer
            .overworld_palette_backup()
            .to_vec();
        self.copy_aux_full_from_tagged(
            &mapbak,
            crate::game_state::PaletteSliceSource::MirrorBank(zelda3_palette::Bank::Backup),
        );
        self.set_sub_screen_layers(0);
    }

    /// ROM: `Overworld_Memorize_Map16_Change`
    pub(super) fn overworld_memorize_map16_change(&mut self, pos: u16, value: u16) {


        if value == 0x0dc5 {   return; }

        if value == 0x0dc9 {   return; }

        self.memorized_tile_mut().append_entry(pos, value);

    }

    fn overworld_bg2_byte_pos(&self, x: u16, y: u16) -> u16 {
        (x.wrapping_sub(self.game_state.world.scroll.overworld_offset_base_x())
            & self.game_state.world.scroll.overworld_offset_mask_x())
            | ((y.wrapping_sub(self.game_state.world.scroll.overworld_offset_base_y())
                & self.game_state.world.scroll.overworld_offset_mask_y())
                << 3)
    }

    pub(super) fn overworld_reveal_secret(&mut self, pos: u16) -> u16 {
        self.overworld_reveal_secret_result(pos).0
    }

    // The caller's BCS observes the routine's SEC/CLC, independently of the
    // semantic replacement tile. A missing record and a low-kind record both
    // return no replacement but leave different carry values in the ROM.
    fn overworld_reveal_secret_result(&mut self, pos: u16) -> (u16, bool) {


        self.game_state.dungeon_secret.clear_pending_kind();

        let screen = u16::from(self.game_state.world.location.overworld_screen_index()) as usize;
        if screen >= 0x80 {

            self.adjust_secret_for_powder();

            return (0, false);
        }


        let secret_offsets = self
            .asset_raw(157)
            .expect("overworld_reveal_secret missing kOverworldSecrets_Offs asset")
            .to_vec();
        let secrets = self
            .asset_raw(158)
            .expect("overworld_reveal_secret missing kOverworldSecrets asset")
            .to_vec();
        let ptr = u16::from(secret_offsets[screen * 2])
            | (u16::from(secret_offsets[screen * 2 + 1]) << 8);
        let mut ptr = ptr as usize;
        loop {

            let x = u16::from(secrets[ptr]) | (u16::from(secrets[ptr + 1]) << 8);
            if x == 0xffff {

                self.adjust_secret_for_powder();

                return (0, false);
            }

            if x & 0x7fff == pos {
                break;
            }

            ptr += 3;
        }

        let data = secrets[ptr + 2];


        if data != 0 && data < 0x80 {
            self.game_state.dungeon_secret.or_pending_kind(data);
        }

        if data < 0x80 {

            self.adjust_secret_for_powder();

            return (0, true);
        }


        self.game_state.dungeon_secret.set_pending_kind(0xff);
        if data == 0x84 {  }
        else {

            if self.game_state.world.overworld.event_info.event_info(screen) & 2 != 0 {  }
            else {

                if screen != 0x5b {  }
                else {

                    if self.game_state.sprites.follower_runtime.indicator() != 13 {  }
                }
            }
        }
        if data != 0x84
            && self
                .game_state
                .world
                .overworld
                .event_info
                .event_info(screen)
                & 2
                == 0
        {
            if screen == 0x5b && self.game_state.sprites.follower_runtime.indicator() != 13 {

                self.adjust_secret_for_powder();

                return (0, false);
            }

            self.set_sound_effect_2(0x1b);
        } else if data == 0x82 && self.game_state.enhanced_features.has(4096) {
            self.set_sound_effect_2(0x1b);
        }


        self.adjust_secret_for_powder();

        (OVERWORLD_SECRET_TILE_BY_TYPE[((data & 0x0f) >> 1) as usize], false)
    }

    fn adjust_secret_for_powder(&mut self) {


        if self.game_state.player.follower_link.item_in_hand_has(0x40) {

            self.game_state.dungeon_secret.set_powder_pending_kind();
        }

    }

    pub(super) fn HandlePegPuzzles(&mut self, pos: u16) {
        if self.game_state.world.location.overworld_screen_index() == 7 {
            if self.game_state.world.overworld.event_info.event_info(7) & 0x20 != 0 {
                return;
            }
            let word = self
                .game_state
                .world
                .transient
                .overworld_peg_puzzle_progress();
            let idx = (word >> 1) as usize;
            if word != 0xffff && LW_TURTLE_ROCK_PEG_POSITIONS[idx] == pos {
                self.set_sound_effect_1_word(0x2d00);
                let next = word.wrapping_add(2);
                self.set_overworld_peg_puzzle_progress(next);
                if next == 6 {
                    self.set_sound_effect_1_word(0x1b00);
                    self.set_overworld_event_bits(7, 0x20);
                    self.set_submodule(47);
                }
            } else {
                self.set_sound_effect_1_word(0x003c);
                self.set_overworld_peg_puzzle_progress(0xffff);
            }
        } else if self.game_state.world.location.overworld_screen_index() == 98 {
            let next = self
                .game_state
                .world
                .transient
                .overworld_peg_puzzle_progress()
                .wrapping_add(1);
            self.set_overworld_peg_puzzle_progress(next);
            if next == 22 {
                self.set_overworld_event_bits(0x62, 0x20);
                self.set_sound_effect_2(27);
                self.game_state.dungeon.doors.set_door_open_counter(0x50);
                self.game_state.dungeon.object_tracking
                    .set_big_rock_starting_address(0x0d20);
                self.overworld_do_map_update32x32_b();
            }
        }
    }

    /// ROM: `GanonTowerEntrance_Func1`
    pub(super) fn ganon_tower_entrance_func1(&mut self) {
        if self.game_state.frame.subsubmodule == 0 {
            self.set_sound_effect_1(0x2e);
            self.palette_anim_get_master_sword2();
        } else {
            self.palette_filter_blinding_white();
            if self
                .game_state
                .display
                .palette_filter
                .darkening_or_lightening_screen()
                == 0xff
            {
                self.set_countdown(0xff);
                self.increment_subsubmodule();
            } else {
                self.palette_anim_get_master_sword3();
            }
        }
    }

    /// ROM: `Overworld_DwDeathMountainPaletteAnimation`
    pub(super) fn overworld_dw_death_mountain_palette_animation(&mut self) {
        // $0E:F582..F651, with the shared early RTL at $F581.


        if self.special_entrance_trigger() != 0 {

            return;
        }
        let sc = self.game_state.world.location.overworld_screen_index();


        if !matches!(sc, 0x43 | 0x45 | 0x47) {

            return;
        }

        let fc = self.game_state.frame.frame_counter;

        if fc == 3 {  }
        else {


        }
        if matches!(fc, 5 | 44 | 90) {

            for i in 1..8 {


                for base in [0x30, 0x38, 0x48, 0x70, 0x78] {
                    self.copy_color(
                        (zelda3_palette::Bank::Aux, base + i),
                        (zelda3_palette::Bank::Main, base + i),
                    );
                }
            }

        } else if matches!(fc, 3 | 36 | 88) {
            if fc == 36 {

                self.set_sound_effect_1(54);
            }

            for i in 1..8 {

                // The indexed effective address crosses the page for Y=8..12.


                self.set_main_color_asset(0x30 + i, DARK_WORLD_PALETTE_ANIMATION_PHASE1[i - 1]);
                self.set_main_color_asset(0x38 + i, DARK_WORLD_PALETTE_ANIMATION_PHASE1[i - 1 + 7]);
                self.set_main_color_asset(
                    0x48 + i,
                    DARK_WORLD_PALETTE_ANIMATION_PHASE1[i - 1 + 14],
                );
                self.set_main_color_asset(
                    0x70 + i,
                    DARK_WORLD_PALETTE_ANIMATION_PHASE1[i - 1 + 21],
                );
                self.set_main_color_asset(
                    0x78 + i,
                    DARK_WORLD_PALETTE_ANIMATION_PHASE1[i - 1 + 28],
                );
            }
        }


        self.increment_cgram_update_flag();
        let mut yy = 32usize;
        if sc == 0x43 || sc == 0x45 {


            if self.game_state.world.overworld.event_info.event_info(0x43) & 0x20 != 0 {

                return;
            }

            yy = ((self.game_state.frame.frame_counter & 0x0c) as usize) * 2;
        }
        for i in 0..8 {


            self.set_main_color_asset(0x68 + i, DARK_WORLD_PALETTE_ANIMATION_PHASE2[yy + i]);
        }

    }

    /// ROM: `Module09_FadeBackInFromMosaic`
    pub(super) fn module09_fade_back_in_from_mosaic(&mut self) {
        // Module09 table words $02:A439/$A45F select $B0D2. The local
        // dispatcher pulls its return; price the caller prefix before palettes.


        if self.game_state.display.palette_filter.countdown() & 1 != 0 {

        }

        // $C2F6 is a real child of this caller; the same native stores are
        // inline in Overworld_ResetMosaicDown, so give that child its scope.
        {


        }
        self.overworld_reset_mosaic_down();

        {


        }


        match self.game_state.frame.subsubmodule {
            0 => {

                let sc = self.game_state.world.location.overworld_screen_index() as usize;
                let bg = self.GetOverworldBgPalette(sc as u8);
                let spr = self.overworld_config_table().sprite_palette(sc);
                self.overworld_load_palettes(bg, spr);

                self.overworld_mosaic_transition_load_sprite_graphics_and_set_mosaic();
            }
            1 => {

                self.graphics_incremental_vram_upload();

                self.apply_palette_filter_bounce();

            }
            _ => {

                self.save_current_music_as_last();
                let _screen = self.game_state.world.location.overworld_screen_index();

                if self.game_state.world.location.overworld_screen_index() != 0x80
                    && self.game_state.world.location.overworld_screen_index() != 0x2a
                {
                    let m = self
                        .overworld_config_table()
                        .music(self.game_state.world.location.overworld_screen_index() as usize);


                    self.set_ambient_sound_effect(if m >> 4 != 0 { m >> 4 } else { 5 });
                    if !self.zelda_is_playing_music_track(m & 0x0f) {

                        self.set_music_control(m & 0x0f);
                    }
                }

                self.set_submodule(8);
                self.set_subsubmodule(0);
                if self.game_state.frame.main_module == 11 {

                    self.set_main_module(9);
                    self.set_submodule(31);
                    self.set_overworld_transition_countdown(12);
                }

            }
        }
    }

    /// ROM: `Overworld_Func1C`
    pub(super) fn overworld_func1c(&mut self) {


        if self.game_state.display.palette_filter.countdown() & 1 != 0 {

        }
        {


        }
        self.overworld_reset_mosaic_down();


        {


        }
        // JumpTableLocal's pulled-return tail belongs to this dispatch owner.


        match self.game_state.frame.subsubmodule {
            0 => self.overworld_mosaic_transition_load_sprite_graphics_and_set_mosaic(),
            1 => {

                self.graphics_incremental_vram_upload();

                self.apply_palette_filter_bounce();

            }
            _ => {

                if self.game_state.world.location.overworld_screen_index() < 0x80 {

                    if self.game_state.world.location.overworld_screen_index() & 0x3f != 0 {

                    }
                    let music_control =
                        if self.game_state.world.location.overworld_screen_index() & 0x3f != 0 {
                            2
                        } else {
                            5
                        };
                    self.set_music_control(music_control);
                }

                self.set_submodule(8);
                self.set_subsubmodule(0);
            }
        }
    }

    /// ROM: `Overworld_StartMosaicTransition`
    pub(super) fn overworld_start_mosaic_transition(&mut self) {
        // Module09/$0D table word $02:A427 selects $AE5E. The local jump
        // helper pulls its return; only its first STY/PLY is a child frame.


        self.ConditionalMosaicControl();

        {


        }


        match self.game_state.frame.subsubmodule {
            0 => {

                if self.game_state.world.location.overworld_screen_index() != 0x80 {

                    let music = self
                        .overworld_config_table()
                        .music(self.game_state.world.location.overworld_screen_index() as usize);
                    if !self.zelda_is_playing_music_track(music & 0x0f) {

                        self.set_music_control(0xf1);
                    }
                }

                // The tail's initial STZ is outside the already priced 8CAC body.

                self.reset_transition_props_and_advance_reset_interface();
            }
            1 => {

                self.apply_palette_filter_bounce();

            }
            _ => {
                self.set_screen_brightness(0x80);
                self.set_subsubmodule(0);
                if u16::from(self.game_state.world.location.overworld_screen_index()) & 0x3f == 0 {
                    self.decode_animated_sprite_tile_variable(0x1e);
                }
                self.complete_overworld_start_mosaic_after_animated_sprite_tile();
            }
        }
    }

    pub(super) fn complete_overworld_start_mosaic_after_animated_sprite_tile(&mut self) {
        if self.game_state.world.region.overworld_area_index() != 0
            && self.game_state.frame.main_module != 11
        {
            self.set_main_screen_layers(0x16);
            self.set_sub_screen_layers(1);
            self.set_color_window_selection(0x82);
            self.set_color_math_control(0x20);
            self.increment_submodule();
            return;
        }

        if self.game_state.frame.submodule == 36 {
            self.LoadOverworldFromSpecialOverworld();
            if u16::from(self.game_state.world.location.overworld_screen_index()) & 0x3f == 0 {
                self.decode_animated_sprite_tile_variable(0x1e);
            }
        }

        self.increment_submodule();
    }

    /// ROM: `OverworldMosaicTransition_LoadSpriteGraphicsAndSetMosaic`
    pub(super) fn overworld_mosaic_transition_load_sprite_graphics_and_set_mosaic(&mut self) {
        self.LoadNewSpriteGFXSet();
        self.set_screen_brightness(0x0f);
        self.set_hdma_enable_mask(0x80);
        let countdown = self.game_state.display.mosaic_target_level.wrapping_sub(1);
        self.set_countdown(countdown);
        self.clear_mosaic_target_level();
        self.set_darkening_or_lightening_screen(2);
        self.increment_subsubmodule();
    }

    /// ROM: `Overworld_SetSongList`
    pub(super) fn overworld_set_song_list(&mut self) {
        let mut r0 = 2;
        let mut y = 0xc0usize;
        if self.game_state.inventory.save_progress.progress_indicator() < 3 {
            y = 0x80;
            if self.game_state.inventory.items.sword_type() < 2 {
                r0 = 5;
                y = 0x40;
                if self.game_state.inventory.save_progress.progress_indicator() < 2 {
                    y = 0;
                }
            }
        }
        let music_sets = self
            .asset_raw(111)
            .expect("Overworld_SetSongList missing kOwMusicSets asset")
            .to_vec();
        self.copy_overworld_music_primary(&music_sets[y..y + 64]);
        let music_sets2 = self
            .asset_raw(112)
            .expect("Overworld_SetSongList missing kOwMusicSets2 asset")
            .to_vec();
        self.copy_overworld_music_secondary(&music_sets2);
        self.set_overworld_music(128, r0);
    }

    /// ROM: `Overworld_Func2F`
    pub(super) fn overworld_func2f(&mut self) {
        self.dungeon_room_tilemaps_mut()
            .set_bg2_tile_by_byte_pos(0x0720_u16, 0x0212);
        self.overworld_memorize_map16_change(0x0720, 0x0212);
        self.overworld_draw_map16(0x0720, 0x0212);
        self.set_bg_vram_load_mode(1);
        self.set_submodule(0);
    }

    /// ROM: `Overworld_CheckSpecialSwitchArea`
    pub(super) fn overworld_check_special_switch_area(&mut self) {
        let map8 = self.overworld_get_map16_of_link_mult8();
        let a = map8[0] & 0x01ff;
        for i in (0..4).rev() {
            if SPECIAL_SWITCH_AREA_TILE_IDS[i] != a {
                continue;
            }
            if SPECIAL_SWITCH_AREA_SCREENS[i]
                == u16::from(self.game_state.world.location.overworld_screen_index())
            {
                self.set_dungeon_room(SPECIAL_SWITCH_AREA_EXITS[i]);
                let direction = SPECIAL_SWITCH_AREA_DIRECTIONS[i];
                self.set_edge_transition_direction_bits(direction);
                self.set_screen_transition_direction_bits(direction);
                self.follower_link_state_mut().set_direction(direction);
                let trans = self.DirToEnum(direction as i32) as u16;
                self.set_screen_transition_word(trans);
                self.set_transition_direction_enum(trans as u8);
                self.set_submodule(23);
                self.set_main_module(11);
                break;
            }
        }
    }

    pub(super) fn ScrollAndCheckForSOWExit(&mut self) {


        if self.has_screen_transition_direction_bits() {

            self.OverworldHandleMapScroll();
        }

        self.overworld_check_special_overworld_exit();

    }

    fn overworld_check_special_overworld_exit(&mut self) {


        let map8 = self.overworld_get_map16_of_link_mult8();

        let a = map8[0] & 0x01ff;
        for i in (0..3).rev() {

            if SPECIAL_SWITCH_AREA_B_TILE_IDS[i] != a {  continue; }

            if SPECIAL_SWITCH_AREA_B_SCREENS[i] == u16::from(self.game_state.world.location.overworld_screen_index()) {

                let direction = SPECIAL_SWITCH_AREA_B_DIRECTIONS[i];
                self.follower_link_state_mut().set_direction(direction);
                // The ROM inlines the same direction scan twice, for 0418
                // and 069C. Neither loop is an additional semantic child.
                for (_head,_branch) in [(0x0edf12,0x0edf14),(0x0edf1e,0x0edf20)] {
                    let mut shift = direction;
                    loop {

                        if shift & 1 != 0 { break; }
                         shift >>= 1;
                    }

                }

                let trans = self.DirToEnum(direction as i32) as u16;
                self.set_screen_transition_word(trans);
                self.set_transition_direction_enum(trans as u8);
                self.set_submodule(36);
                self.set_subsubmodule(0);
                self.set_dungeon_room_index(0);
                return;
            }

        }

    }

    /// ROM: `Overworld_GetMap16OfLink_Mult8`
    pub(super) fn overworld_get_map16_of_link_mult8(&self) -> [u16; 4] {

        // $0E:DE9A..DECD enters M16/X16 from both callers. The
        // asset lookup below represents the caller's map8-table reads.

        let xc = self.game_state.player.follower_link.x().wrapping_add(8) >> 3;
        let yc = self.game_state.player.follower_link.y().wrapping_add(12);
        let pos = self.overworld_bg2_byte_pos(xc, yc);
        let map16 = self
            .game_state
            .dungeon
            .room_tilemaps
            .bg2_tile_by_byte_pos(pos) as usize
            * 4;
        let map8 = self
            .asset_raw(70)
            .expect("Overworld_GetMap16OfLink_Mult8 missing kMap16ToMap8 asset");
        [
            read_word_from_slice(map8, map16 * 2),
            read_word_from_slice(map8, (map16 + 1) * 2),
            read_word_from_slice(map8, (map16 + 2) * 2),
            read_word_from_slice(map8, (map16 + 3) * 2),
        ]
    }

    pub(super) fn overworld_get_link_map16_coords(&self, xy: &mut Point16U) -> u16 {
        let (pos, x, y) = self.overworld_get_link_map16_coords_result();
        xy.x = x;
        xy.y = y;
        pos
    }

    pub(super) fn overworld_lifting_small_obj(
        &mut self,
        a: u16,
        pos: u16,
        y: u16,
        pt: Point16U,
    ) -> u8 {
        self.overworld_lifting_small_obj_impl(a, pos, y, pt.x, pt.y)
    }

    pub(super) fn smash_rock_pile_from_lift(
        &mut self,
        a: u16,
        pos: u16,
        y: u16,
        pt: Point16U,
    ) -> u8 {
        self.smash_rock_pile_from_lift_impl(a, pos, y as usize, pt.x, pt.y)
    }

    pub(super) fn sprite_load_graphics_properties_light_world_only(&mut self) {
        let i = if self.game_state.inventory.save_progress.progress_indicator() < 2 {
            0
        } else if self.game_state.inventory.save_progress.progress_indicator() != 3 {
            1
        } else {
            2
        };
        let gfx = self
            .asset_raw(161)
            .expect(
                "Sprite_LoadGraphicsProperties_light_world_only missing kOverworldSpriteGfx asset",
            )
            .to_vec();
        let palettes = self
            .asset_raw(162)
            .expect(
                "Sprite_LoadGraphicsProperties_light_world_only missing kOverworldSpritePalettes asset",
            )
            .to_vec();
        self.copy_overworld_sprite_graphics_range(0, &gfx, i * 64, 64);
        self.copy_overworld_sprite_palette_range(0, &palettes, i * 64, 64);
    }

    pub(super) fn sprite_load_graphics_properties(&mut self) {
        let gfx = self
            .asset_raw(161)
            .expect("Sprite_LoadGraphicsProperties missing kOverworldSpriteGfx asset")
            .to_vec();
        let palettes = self
            .asset_raw(162)
            .expect("Sprite_LoadGraphicsProperties missing kOverworldSpritePalettes asset")
            .to_vec();
        self.copy_overworld_sprite_graphics_range(64, &gfx, 0xc0, 64);
        self.copy_overworld_sprite_palette_range(64, &palettes, 0xc0, 64);
        self.sprite_load_graphics_properties_light_world_only();
    }
}

impl ZeldaState {
    pub(super) fn decompress_enemy_damage_subclasses(&mut self) {
        let data = self
            .asset_raw(56)
            .expect("decompress_enemy_damage_subclasses missing kEnemyDamageData asset")
            .to_vec();
        self.copy_overworld_map16_decode_source_from(&data);
        let packed_damage =
            self.graphics_primary_decompression_buffer(PACKED_ENEMY_DAMAGE_SOURCE_BYTES);
        self.enemy_damage_subclass_table_mut()
            .load_from_packed_nibbles(&packed_damage);
    }

    pub(super) fn conditional_mosaic_control(&mut self) {
        if self.game_state.display.palette_filter.countdown() & 1 != 0 {
            self.increment_mosaic_level_by(0x10);
        }
        self.set_bg_mode(9);
        self.set_mosaic_copy_from_level_or(7);
    }

    pub(super) fn overworld_alter_weathervane(&mut self) {
        self.game_state.dungeon.doors.set_door_open_counter(0x68);
        self.game_state.dungeon.object_tracking
            .set_big_rock_starting_address(0x0c3e);
        self.overworld_do_map_update32x32_b();
        self.overworld_draw_map16_persist(0x0c42, 0x0e21);
        self.overworld_draw_map16_persist(0x0cc2, 0x0e25);

        self.set_overworld_event_bits(0x18, 0x20);
        self.set_bg_vram_load_mode(1);
    }

    /// ROM: `Overworld_DoMapUpdate32x32_B`
    pub(super) fn overworld_do_map_update32x32_b(&mut self) {
        self.overworld_do_map_update32x32();
        self.game_state.dungeon.doors.clear_door_open_counter_low();
    }

    /// `OpenGargoylesDomain` (overworld.c): the Thieves' Town grate opens the entrance.
    pub(super) fn OpenGargoylesDomain(&mut self) {
        self.overworld_draw_map16_persist(0x0d3e, 0x0e1b);
        self.overworld_draw_map16_persist(0x0d40, 0x0e1c);
        self.overworld_draw_map16_persist(0x0dbe, 0x0e1d);
        self.overworld_draw_map16_persist(0x0dc0, 0x0e1e);
        self.overworld_draw_map16_persist(0x0e3e, 0x0e1f);
        self.overworld_draw_map16_persist(0x0e40, 0x0e20);
        self.set_overworld_event_bits(0x58, 0x20);
        self.set_sound_effect_2(0x1b);
        self.set_bg_vram_load_mode(1);
    }

    /// `CreatePyramidHole` (overworld.c): the bat crash opens the pyramid's top.
    pub(super) fn CreatePyramidHole(&mut self) {
        self.overworld_draw_map16_persist(0x03bc, 0x0e3f);
        self.overworld_draw_map16_persist(0x03be, 0x0e40);
        self.overworld_draw_map16_persist(0x03c0, 0x0e41);
        self.overworld_draw_map16_persist(0x043c, 0x0e42);
        self.overworld_draw_map16_persist(0x043e, 0x0e43);
        self.overworld_draw_map16_persist(0x0440, 0x0e44);
        self.overworld_draw_map16_persist(0x04bc, 0x0e45);
        self.overworld_draw_map16_persist(0x04be, 0x0e46);
        self.overworld_draw_map16_persist(0x04c0, 0x0e47);
        self.set_ambient_sound_effect_word(0x3515);
        self.set_overworld_event_bits(0x5b, 0x20);
        self.set_sound_effect_2(3);
        self.set_bg_vram_load_mode(1);
    }

    /// ROM: `Overworld_DoMapUpdate32x32_conditional`
    pub(super) fn overworld_do_map_update32x32_conditional(&mut self) {
        if self.game_state.dungeon.doors.door_open_counter_low() & 7 != 0 {
            self.game_state.dungeon.doors.increment_door_open_counter_low();
        } else {
            self.overworld_do_map_update32x32();
        }
    }

    /// ROM: `Module09_09_OpenBigDoorFromExiting`
    pub(super) fn module09_09_open_big_door_from_exiting(&mut self) {
        if self.game_state.dungeon.doors.door_animation_step() != 3 {
            self.overworld_do_map_update32x32_conditional();
            return;
        }
        self.set_overworld_transition_countdown(36);
        self.clear_screen_transition_direction_bits();
        self.increment_submodule();
    }

    /// ROM: `Module09_0C_OpenBigDoor`
    pub(super) fn module09_0c_open_big_door(&mut self) {
        if self.game_state.dungeon.doors.door_animation_step() != 3 {
            self.overworld_do_map_update32x32_conditional();
            return;
        }
        self.set_submodule(0);
        self.set_subsubmodule(0);
        self.clear_screen_transition_direction_bits();
    }

    /// ROM: `Module09_0A_WalkFromExiting_FacingDown`
    pub(super) fn module09_0a_walk_from_exiting_facing_down(&mut self) {
        self.follower_link_state_mut().set_last_direction(4);
        self.link_handle_moving_animation_full_long_entry();
        let link_y = self.game_state.player.follower_link.y().wrapping_add(1);
        self.follower_link_state_mut().set_y(link_y);
        if self.decrement_overworld_transition_countdown() != 0 {
            return;
        }
        self.set_submodule(0);
        let link_y = self.game_state.player.follower_link.y().wrapping_add(3);
        self.follower_link_state_mut().set_y(link_y);
        self.follower_link_state_mut().set_y_velocity(3);
        self.overworld_operate_camera_scroll();
        if self.has_screen_transition_direction_bits() {
            self.OverworldHandleMapScroll();
        }
    }

    /// ROM: `Module09_0B_WalkFromExiting_FacingUp`
    pub(super) fn module09_0b_walk_from_exiting_facing_up(&mut self) {
        self.link_handle_moving_animation_full_long_entry();
        let link_y = self.game_state.player.follower_link.y().wrapping_sub(1);
        self.follower_link_state_mut().set_y(link_y);
        if self.decrement_overworld_transition_countdown() == 0 {
            self.set_submodule(0);
        }
    }

    fn overworld_do_map_update32x32(&mut self) {


        // Includes the four JSLs, excludes DrawMap16 and its VRAM-address child.

        let i = self.game_state.memorized_tiles.count() as usize;
        let j = (self.game_state.dungeon.doors.door_open_counter() >> 1) as usize;
        let base = self
            .game_state
            .dungeon
            .object_tracking
            .big_rock_starting_address();
        let entries = [
            (base, OVERWORLD_DOOR_ANIM_TILES[j]),
            (base.wrapping_add(2), OVERWORLD_DOOR_ANIM_TILES[j + 1]),
            (base.wrapping_add(0x80), OVERWORLD_DOOR_ANIM_TILES[j + 2]),
            (base.wrapping_add(0x82), OVERWORLD_DOOR_ANIM_TILES[j + 3]),
        ];
        for (n, (pos, tile)) in entries.into_iter().enumerate() {

            self.memorized_tile_mut().set_entry_addr(i + n * 2, pos);
            self.memorized_tile_mut().set_entry_value(i + n * 2, tile);
            self.dungeon_room_tilemaps_mut().set_bg2_tile_by_byte_pos(pos, tile);
            self.overworld_draw_map16_anywhere(pos, tile);
        }

        let upload = self.game_state.display.vram_upload_cursor_usize();
        self.write_vram_upload_buffer_word(upload, 0xffff);
        self.memorized_tile_mut().set_count((i + 8) as u16);
        let step = self
            .game_state
            .dungeon
            .doors
            .door_animation_step()
            .wrapping_add(if self.game_state.dungeon.doors.door_open_counter() == 32 {
                2
            } else {
                1
            });
        self.game_state.dungeon.doors.set_door_animation_step(step);
        if self.game_state.dungeon.doors.door_open_counter() == 32 {

        }

        self.set_bg_vram_load_mode(1);
        self.game_state.dungeon.doors.increment_door_open_counter_low();
    }

    pub(super) fn overworld_draw_map16_persist(&mut self, pos: u16, value: u16) {
        self.dungeon_room_tilemaps_mut()
            .set_bg2_tile_by_byte_pos(pos, value);
        self.overworld_draw_map16(pos, value);
    }

    pub(super) fn overworld_draw_map16(&mut self, pos: u16, value: u16) {

        // LDY #0 falls through into the shared M16/X16 body.

        self.overworld_draw_map16_anywhere(pos, value);
    }

    fn overworld_draw_map16_anywhere(&mut self, pos: u16, value: u16) {


        let vram_pos = self.overworld_find_map16_vram_address(pos);

        let dst = self.game_state.display.current_vram_upload_data_address();
        let src = value as usize * 4;
        let map8 = self
            .asset_raw(70)
            .expect("Overworld_DrawMap16 missing kMap16ToMap8 asset");
        let tile0 = u16::from(map8[src * 2]) | (u16::from(map8[src * 2 + 1]) << 8);
        let tile1 = u16::from(map8[(src + 1) * 2]) | (u16::from(map8[(src + 1) * 2 + 1]) << 8);
        let tile2 = u16::from(map8[(src + 2) * 2]) | (u16::from(map8[(src + 2) * 2 + 1]) << 8);
        let tile3 = u16::from(map8[(src + 3) * 2]) | (u16::from(map8[(src + 3) * 2 + 1]) << 8);
        self.write_vram_upload_map16_update_packet(dst, vram_pos, [tile0, tile1, tile2, tile3]);
        self.advance_vram_upload_cursor_by(16);
    }

    fn overworld_find_map16_vram_address(&self, addr: u16) -> u16 {


        (if addr & 0x3f >= 0x20 { 0x0400 } else { 0 })
            + (if addr & 0x0fff >= 0x0800 { 0x0800 } else { 0 })
            + (addr & 0x001f)
            + ((addr & 0x0780) >> 1)
    }

    pub(super) fn overworld_bomb_tiles32x32(&mut self, mut x: u16, mut y: u16) {
        x = x.wrapping_sub(23) & !7;
        y = y.wrapping_sub(20) & !7;

        for _ in (1..=3).rev() {
            let mut xt = x;
            for _ in (1..=3).rev() {
                self.overworld_bomb_tile(xt, y);
                xt = xt.wrapping_add(16);
            }
            y = y.wrapping_add(16);
        }
        self.set_overworld_bomb_tile_sweep_x(x);
        self.set_overworld_bomb_tile_sweep_y_end(y);
    }

    fn overworld_bomb_tile(&mut self, x: u16, y: u16) {
        let pos = self.overworld_bg2_byte_pos(x >> 3, y);

        if self.game_state.sprites.follower_runtime.indicator() != 13 {
            let a = self
                .game_state
                .dungeon
                .room_tilemaps
                .bg2_tile_by_byte_pos(pos);
            let (k, j) = if a == 0x0036 {
                (2, 0x0dc7)
            } else if a == 0x072a {
                (4, 0x0dc8)
            } else if a == 0x037e {
                (3, 0x0dc5)
            } else {
                self.overworld_bomb_tile_label_a(pos);
                return;
            };
            let mut a = self.overworld_reveal_secret(pos);
            if a == 0 {
                a = j;
            }
            self.dungeon_room_tilemaps_mut()
                .set_bg2_tile_by_byte_pos(pos, a);
            self.overworld_memorize_map16_change_for_smash(pos, a);
            self.overworld_draw_map16(pos, a);
            self.sprite_spawn_immediately_smashed_terrain(k, x & !7, y & !7);
            self.set_bg_vram_load_mode(1);
            return;
        }

        self.overworld_bomb_tile_label_a(pos);
    }

    fn overworld_bomb_tile_label_a(&mut self, pos: u16) {
        let a = self.overworld_reveal_secret(pos);
        if a == 0x0db4 {
            self.dungeon_room_tilemaps_mut()
                .set_bg2_tile_by_byte_pos(pos, a);
            self.overworld_memorize_map16_change_for_smash(pos, a);
            self.overworld_draw_map16(pos, a);

            self.dungeon_room_tilemaps_mut()
                .set_bg2_tile_by_byte_pos(pos.wrapping_add(2), 0x0db5);
            self.overworld_memorize_map16_change_for_smash(pos, 0x0db5);
            self.overworld_draw_map16(pos.wrapping_add(2), 0x0db5);
            self.set_bg_vram_load_mode(1);
            let screen = self.game_state.world.location.overworld_screen_index() as usize;
            self.set_overworld_event_bits(screen, 2);
        }
    }

    /// ROM: `Overworld_HandleOverlaysAndBombDoors`
    pub(super) fn overworld_handle_overlays_and_bomb_doors(&mut self) {
        let screen = u16::from(self.game_state.world.location.overworld_screen_index()) as usize;
        if screen == 0x33 {
            self.dungeon_room_tilemaps_mut().set_bg2_tile(340, 0x020f);
        } else if screen == 0x2f {
            self.dungeon_room_tilemaps_mut().set_bg2_tile(1497, 0x020f);
        }

        let screen_byte = self.game_state.world.location.overworld_screen_index() as usize;
        if screen_byte < 0x80
            && self
                .game_state
                .world
                .overworld
                .event_info
                .event_info(screen_byte)
                & 0x20
                != 0
        {
            self.overworld_load_event_overlay();
        }
        if self
            .game_state
            .world
            .overworld
            .event_info
            .event_info(screen_byte)
            & 2
            != 0
        {
            let pos = (SECONDARY_OVERLAY_BY_OVERWORLD_SCREEN[screen] >> 1) as usize;
            self.dungeon_room_tilemaps_mut().set_bg2_tile(pos, 0x0db4);
            self.dungeon_room_tilemaps_mut()
                .set_bg2_tile(pos + 1, 0x0db5);
        }
    }

    /// ROM: `Overworld_LoadEventOverlay`
    pub(super) fn overworld_load_event_overlay(&mut self) {
        match u16::from(self.game_state.world.location.overworld_screen_index()) {
            0..=2 => {
                for x in 11..=14 {
                    self.write_bg2_xy(x, 16, 0x0e32);
                }
                self.write_bg2_xy(11, 17, 0x0e32);
                self.write_bg2_xy(14, 17, 0x0e32);
                self.write_bg2_xy(12, 17, 0x0e33);
                self.write_bg2_xy(13, 17, 0x0e34);
                self.write_event_overlay_pairs(&[
                    (11, 18, 0x0e35),
                    (12, 18, 0x0e36),
                    (13, 18, 0x0e37),
                    (14, 18, 0x0e38),
                    (11, 19, 0x0e39),
                    (12, 19, 0x0e3a),
                    (13, 19, 0x0e3b),
                    (14, 19, 0x0e3c),
                    (12, 20, 0x0e3d),
                    (13, 20, 0x0e3e),
                ]);
            }
            3..=7 => self.write_bg2_xy(16, 14, 0x0212),
            8..=19 => self.write_event_overlay_2x2(3, 10),
            20 => self.write_event_overlay_pairs(&[
                (25, 10, 0x0dd1),
                (26, 10, 0x0dd2),
                (25, 11, 0x0dd7),
                (26, 11, 0x0dd8),
                (25, 12, 0x0dd9),
                (26, 12, 0x0dda),
            ]),
            21..=25 | 32 | 33 => self.write_event_overlay_pairs(&[
                (31, 24, 0x0e21),
                (33, 24, 0x0e21),
                (32, 24, 0x0e22),
                (31, 25, 0x0e23),
                (32, 25, 0x0e24),
                (33, 25, 0x0e25),
            ]),
            26..=28 | 35 | 36 => self.write_event_overlay_pairs(&[
                (30, 39, 0x0dc1),
                (31, 39, 0x0dc2),
                (30, 40, 0x0dbe),
                (31, 40, 0x0dbf),
                (32, 39, 0x0dc2),
                (33, 39, 0x0dc3),
                (32, 40, 0x0dbf),
                (33, 40, 0x0dc0),
            ]),
            29..=31 | 34 | 37..=43 | 107 => self.write_event_overlay_2x2(24, 6),
            44..=49 | 56 | 57 => self.write_event_overlay_2x2(44, 6),
            50..=55 | 119 => self.write_event_overlay_2x2(6, 8),
            58 => self.write_event_overlay_2x2(15, 20),
            59 | 123 => self.write_event_overlay_pairs(&[
                (22, 7, 0x0ddf),
                (18, 8, 0x0ddf),
                (16, 9, 0x0ddf),
                (15, 10, 0x0ddf),
                (14, 12, 0x0ddf),
                (26, 14, 0x0ddf),
                (23, 7, 0x0de0),
                (17, 9, 0x0de0),
                (24, 7, 0x0de1),
                (28, 8, 0x0de1),
                (29, 9, 0x0de1),
                (21, 11, 0x0de1),
                (29, 14, 0x0de1),
                (19, 8, 0x0de2),
                (20, 8, 0x0de2),
                (21, 8, 0x0de2),
                (25, 8, 0x0de2),
                (26, 8, 0x0de2),
                (27, 8, 0x0de2),
                (22, 8, 0x0de3),
                (18, 9, 0x0de3),
                (16, 10, 0x0de3),
                (15, 12, 0x0de3),
                (23, 8, 0x0de4),
                (19, 9, 0x0de4),
                (20, 9, 0x0de4),
                (24, 9, 0x0de4),
                (27, 9, 0x0de4),
                (17, 10, 0x0de4),
                (18, 10, 0x0de4),
                (19, 10, 0x0de4),
                (28, 10, 0x0de4),
                (16, 11, 0x0de4),
                (17, 11, 0x0de4),
                (18, 11, 0x0de4),
                (19, 11, 0x0de4),
                (16, 12, 0x0de4),
                (17, 12, 0x0de4),
                (15, 13, 0x0de4),
                (16, 13, 0x0de4),
                (15, 14, 0x0de4),
                (16, 14, 0x0de4),
                (19, 16, 0x0de4),
                (19, 17, 0x0de4),
                (20, 17, 0x0de4),
                (19, 18, 0x0de4),
                (24, 8, 0x0de5),
                (28, 9, 0x0de5),
                (20, 11, 0x0de5),
                (21, 12, 0x0de5),
                (21, 9, 0x0de6),
                (25, 9, 0x0de6),
                (20, 10, 0x0de6),
                (28, 11, 0x0de6),
                (21, 17, 0x0de6),
                (20, 18, 0x0de6),
                (22, 9, 0x0de7),
                (24, 10, 0x0de7),
                (15, 15, 0x0de7),
                (16, 15, 0x0de7),
                (19, 19, 0x0de7),
                (28, 19, 0x0de7),
                (23, 9, 0x0de8),
                (26, 9, 0x0de8),
                (27, 10, 0x0de8),
                (17, 15, 0x0de8),
                (18, 16, 0x0de8),
                (23, 10, 0x0de9),
                (26, 10, 0x0de9),
                (14, 15, 0x0de9),
                (17, 16, 0x0de9),
                (26, 18, 0x0de9),
                (27, 19, 0x0de9),
                (29, 10, 0x0dea),
                (28, 12, 0x0dea),
                (28, 13, 0x0dea),
                (29, 18, 0x0dea),
                (15, 11, 0x0deb),
                (27, 11, 0x0deb),
                (27, 12, 0x0deb),
                (14, 13, 0x0deb),
                (27, 13, 0x0deb),
                (14, 14, 0x0deb),
                (18, 17, 0x0deb),
                (18, 18, 0x0deb),
                (18, 12, 0x0dec),
                (17, 13, 0x0dec),
                (19, 12, 0x0ded),
                (20, 12, 0x0dee),
                (18, 13, 0x0def),
                (27, 15, 0x0def),
                (19, 13, 0x0df0),
                (19, 14, 0x0df0),
                (20, 14, 0x0df0),
                (21, 14, 0x0df0),
                (21, 15, 0x0df0),
                (27, 16, 0x0df0),
                (28, 16, 0x0df0),
                (20, 13, 0x0df1),
                (28, 15, 0x0df1),
                (21, 13, 0x0df2),
                (17, 14, 0x0df3),
                (18, 15, 0x0df3),
                (20, 16, 0x0df3),
                (18, 14, 0x0df4),
                (19, 15, 0x0df5),
                (20, 15, 0x0df6),
                (27, 17, 0x0df6),
                (26, 15, 0x0df7),
                (29, 15, 0x0df8),
                (21, 16, 0x0df9),
                (26, 16, 0x0dfa),
                (29, 16, 0x0dfb),
                (26, 17, 0x0dfc),
                (28, 17, 0x0dfd),
                (29, 17, 0x0dfe),
                (27, 18, 0x0dff),
                (28, 18, 0x0e00),
                (21, 10, 0x0e01),
                (25, 10, 0x0e01),
                (21, 18, 0x0e01),
                (29, 11, 0x0e02),
                (20, 19, 0x0e02),
                (29, 19, 0x0e02),
                (18, 19, 0x0e03),
                (27, 14, 0x0e04),
                (28, 14, 0x0e05),
            ]),
            60..=65 | 72 | 73 => self.write_event_overlay_pairs(&[
                (8, 11, 0x0e13),
                (11, 11, 0x0e14),
                (8, 12, 0x0e15),
                (9, 12, 0x0e16),
                (10, 12, 0x0e17),
                (11, 12, 0x0e18),
                (9, 13, 0x0e19),
                (10, 13, 0x0e1a),
                (9, 16, 0x0e06),
                (10, 16, 0x0e06),
                (8, 14, 0x0e07),
                (8, 15, 0x0e07),
                (9, 14, 0x0e08),
                (9, 15, 0x0e08),
                (10, 14, 0x0e09),
                (10, 15, 0x0e09),
                (11, 14, 0x0e0a),
                (11, 15, 0x0e0a),
            ]),
            66..=68 | 75 | 76 => self.write_event_overlay_pairs(&[
                (47, 8, 0x0e96),
                (48, 8, 0x0e97),
                (47, 9, 0x0e9c),
                (47, 10, 0x0e9c),
                (48, 9, 0x0e9d),
                (48, 10, 0x0e9d),
                (47, 11, 0x0e9a),
                (48, 11, 0x0e9b),
            ]),
            69 | 70 | 77 | 78 => self.write_event_overlay_2x2(52, 16),
            71 => self.write_event_overlay_pairs(&[
                (15, 19, 0x0e78),
                (16, 19, 0x0e79),
                (17, 19, 0x0e7a),
                (18, 19, 0x0e7b),
                (15, 20, 0x0e7c),
                (16, 20, 0x0e7d),
                (17, 20, 0x0e7e),
                (18, 20, 0x0e7f),
                (15, 21, 0x0e80),
                (16, 21, 0x0e81),
                (17, 21, 0x0e82),
                (18, 21, 0x0e83),
                (15, 22, 0x0e84),
                (16, 22, 0x0e85),
                (17, 22, 0x0e86),
                (18, 22, 0x0e87),
            ]),
            74 | 79..=89 | 96 | 97 => self.write_event_overlay_pairs(&[
                (31, 26, 0x0e1b),
                (32, 26, 0x0e1c),
                (31, 27, 0x0e1d),
                (32, 27, 0x0e1e),
                (31, 28, 0x0e1f),
                (32, 28, 0x0e20),
            ]),
            90..=92 | 99 | 100 => self.write_event_overlay_pairs(&[
                (30, 7, 0x0e3f),
                (31, 7, 0x0e40),
                (32, 7, 0x0e41),
                (30, 8, 0x0e42),
                (31, 8, 0x0e43),
                (32, 8, 0x0e44),
                (30, 9, 0x0e45),
                (31, 9, 0x0e46),
                (32, 9, 0x0e47),
            ]),
            93..=95 | 102 | 103 => self.write_event_overlay_pairs(&[
                (51, 3, 0x0e31),
                (53, 4, 0x0e2d),
                (53, 5, 0x0e2e),
                (53, 6, 0x0e2f),
            ]),
            98 => self.write_event_overlay_2x2(16, 26),
            101 | 104..=113 | 120 | 121 => self.write_event_overlay_pairs(&[
                (17, 10, 0x0e64),
                (18, 10, 0x0e65),
                (19, 10, 0x0e66),
                (20, 10, 0x0e67),
                (17, 11, 0x0e68),
                (18, 11, 0x0e69),
                (19, 11, 0x0e6a),
                (20, 11, 0x0e6b),
                (17, 12, 0x0e6c),
                (18, 12, 0x0e6d),
                (19, 12, 0x0e6e),
                (20, 12, 0x0e6f),
                (17, 13, 0x0e70),
                (18, 13, 0x0e71),
                (19, 13, 0x0e72),
                (20, 13, 0x0e73),
                (17, 14, 0x0e74),
                (18, 14, 0x0e75),
                (19, 14, 0x0e76),
                (20, 14, 0x0e77),
            ]),
            // C Overworld_LoadEventOverlay asserts for these invalid screens.
            114..=118 | 122 | 124..=127 => panic!("Overworld_LoadEventOverlay invalid screen"),
            _ => {}
        }
    }

    fn write_event_overlay_2x2(&mut self, x: usize, y: usize) {
        self.write_bg2_xy(x, y, 0x0918);
        self.write_bg2_xy(x + 1, y, 0x0919);
        self.write_bg2_xy(x, y + 1, 0x091a);
        self.write_bg2_xy(x + 1, y + 1, 0x091b);
    }

    fn write_event_overlay_pairs(&mut self, entries: &[(usize, usize, u16)]) {
        for &(x, y, value) in entries {
            self.write_bg2_xy(x, y, value);
        }
    }

    fn write_bg2_xy(&mut self, x: usize, y: usize, value: u16) {
        self.dungeon_room_tilemaps_mut()
            .set_bg2_tile(y * 64 + x, value);
    }
}

#[cfg(test)]
#[path = "overworld_tests.rs"]
mod tests;
