//! Room tag dispatch, puzzles, switches, and moving walls.

use super::*;
use crate::game_state::ObjectRecord;
use crate::tile_definition::{DungeonRole, NativeTile, TilePair};

#[derive(Clone, Copy)]
enum TriggerArea {
    NorthWest,
    NorthEast,
    SouthWest,
    SouthEast,
    West,
    East,
    North,
    South,
    Anywhere,
}

impl TriggerArea {
    fn contains(self, x: u16, y: u16) -> bool {
        let east = x & 0x100 != 0;
        let south = y & 0x100 != 0;
        match self {
            Self::NorthWest => !east && !south,
            Self::NorthEast => east && !south,
            Self::SouthWest => !east && south,
            Self::SouthEast => east && south,
            Self::West => !east,
            Self::East => east,
            Self::North => !south,
            Self::South => south,
            Self::Anywhere => true,
        }
    }
}

#[derive(Clone, Copy)]
enum TriggerAction {
    OpenShutters,
    FollowBlock,
    RevealChest,
}

#[derive(Clone, Copy)]
enum WallDirection {
    East,
    West,
}

impl WallDirection {
    fn reached(self, offset: u16, index: usize) -> bool {
        match self {
            Self::East => offset < EAST_WALL_TARGETS[index],
            Self::West => offset >= WEST_WALL_TARGETS[index],
        }
    }

    fn upload_address(self, origin: u16, offset: u16) -> u16 {
        match self {
            Self::East => origin.wrapping_sub((offset.wrapping_neg() & 0x01f8) >> 3) & 0x141f,
            Self::West => {
                let target = origin.wrapping_add((offset & 0x01f8) >> 3);
                if target & 0x1020 != 0 {
                    (target & 0x1020) ^ 0x0420
                } else {
                    target
                }
            }
        }
    }
}

impl ZeldaState {
    fn start_room_overlay(&mut self, overlay: u8) {
        self.game_state.dungeon.room_load.set_overlay_to_load(overlay);
        self.game_state.dungeon.room_load.set_load_ptr_offset(0);
        self.frame_mut().set_subsubmodule(0);
        self.signals_mut().set_sound_effect_2(0x1b);
        self.frame_mut().set_submodule(3);
    }

    fn chest_overlay(&mut self, slot: usize, overlay: u8) {
        if self.game_state.dungeon.savegame_state.savegame_state_bits() & 0x0100 != 0 {
            self.game_state.dungeon.header.clear_header_tag(slot);
            self.start_room_overlay(overlay);
        }
    }

    fn star_switch_overlay(&mut self, base: u8) {
        self.game_state.dungeon.room_load.set_overlay_to_load_if_empty(base);
        let Some(untoggled) = self.room_tag_check_for_pressed_switch() else { return };
        let overlay = base.wrapping_add(u8::from(untoggled));
        if overlay != self.game_state.dungeon.room_load.overlay_to_load() {
            self.start_room_overlay(overlay);
            self.dungeon_room_effects_mut().toggle_star_tile_phase();
            self.dungeon_restore_star_tile_chr();
        }
    }

    fn room_tag_holes2(&mut self, slot: usize) {
        if self.room_tag_check_for_pressed_switch().is_some() {
            self.game_state.dungeon.header.clear_header_tag(slot);
            self.start_room_overlay(5);
        }
    }

    fn run_area_trigger(&mut self, slot: usize, area: TriggerArea, action: TriggerAction) {
        let player = &self.game_state.player.follower_link;
        if !area.contains(player.x(), player.y()) {
            return;
        }
        match action {
            TriggerAction::OpenShutters => {
                if self.sprite_check_if_screen_is_clear() {
                    self.dung_tag_routine_trapdoors_up();
                }
            }
            TriggerAction::RevealChest => {
                if self.sprite_check_if_screen_is_clear() {
                    self.room_tag_operate_chest_reveal(slot);
                }
            }
            TriggerAction::FollowBlock => {
                let environment = &self.game_state.dungeon.environment;
                let down = environment.movable_block_was_not_pushed_flag();
                if down != environment.trapdoors_down_low() {
                    self.dungeon_environment_mut().set_trapdoors_down_low(down);
                    self.signals_mut().set_sound_effect_2(37);
                    self.frame_mut().set_submodule(5);
                    self.game_state.dungeon.doors.clear_current_door_pos();
                    self.game_state.dungeon.doors.clear_door_animation_step();
                }
            }
        }
    }

    /// ROM: `RoomTag_RekillableBoss`
    pub(super) fn room_tag_rekillable_boss(&mut self, k: usize) {
        if self.sprite_check_if_room_is_clear() {
            self.follower_link_state_mut().clear_menu_block();
            self.game_state.dungeon.header.clear_header_tag(k);
        }
    }

    /// ROM: `RoomTag_RoomTrigger_BlockDoor`
    pub(super) fn room_tag_room_trigger_block_door(&mut self, _k: usize) {
        if self
            .game_state
            .dungeon
            .environment
            .water_puzzle_state_changed()
            != 0
            && self.game_state.dungeon.environment.trapdoors_down() != 0
        {
            self.dungeon_environment_mut().clear_trapdoors_down();
            self.game_state.dungeon.doors.clear_current_door_pos();
            self.game_state.dungeon.doors.clear_door_animation_step();
            self.frame_mut().set_submodule(5);
        }
    }

    /// ROM: `RoomTag_PrizeTriggerDoorDoor`
    pub(super) fn room_tag_prize_trigger_door_door(&mut self, k: usize) {
        let prizes = if self.game_state.inventory.save_progress.dark_world_state() != 0 {
            self.game_state.inventory.player_resources.crystal_flags()
        } else {
            self.game_state.inventory.player_resources.pendant_flags()
        };
        let palace = (self.game_state.inventory.save_progress.palace_index_x2() >> 1) as usize;
        if prizes & DUNGEON_CRYSTAL_PENDANT_BITS[palace] != 0 {
            self.dungeon_environment_mut().clear_trapdoors_down();
            self.game_state.dungeon.doors.clear_current_door_pos();
            self.game_state.dungeon.doors.clear_door_animation_step();
            self.frame_mut().set_submodule(5);
            self.game_state.dungeon.header.clear_header_tag(k);
        }
    }

    /// ROM: `RoomTag_TorchPuzzleDoor`
    pub(super) fn room_tag_torch_puzzle_door(&mut self, _k: usize) {
        let mut lit = 0;
        for i in 0..16 {
            if self
                .game_state
                .dungeon
                .object_tracking
                .object_tilemap_pos(i)
                & 0x8000
                != 0
            {
                lit += 1;
            }
        }
        let down = u16::from(lit < 4);
        if down != self.game_state.dungeon.environment.trapdoors_down() {
            self.dungeon_environment_mut().set_trapdoors_down(down);
            self.game_state.dungeon.doors.clear_current_door_pos();
            self.game_state.dungeon.doors.clear_door_animation_step();
            self.signals_mut().set_sound_effect_2(0x1b);
            self.frame_mut().set_submodule(5);
        }
    }

    /// ROM: `RoomTag_Switch_ExplodingWall`
    pub(super) fn room_tag_switch_exploding_wall(&mut self, k: usize) {
        if self.room_tag_maybe_check_shutters().is_some() {
            self.dung_tag_routine_blast_wall_stuff(k);
        }
    }

    /// ROM: `RoomTag_PullSwitchExplodingWall`
    pub(super) fn room_tag_pull_switch_exploding_wall(&mut self, k: usize) {
        if self
            .game_state
            .dungeon
            .environment
            .water_puzzle_state_changed()
            != 0
        {
            self.dung_tag_routine_blast_wall_stuff(k);
        }
    }

    /// ROM: `Dung_TagRoutine_BlastWallStuff`
    pub(super) fn dung_tag_routine_blast_wall_stuff(&mut self, k: usize) {
        self.game_state.dungeon.header.clear_header_tag(k);

        let mut door = 0usize;
        while self.game_state.dungeon.doors.door_type_and_slot(door) & !1 != 0x30 {
            door += 1;
        }
        self.dungeon_room_effects_mut()
            .set_blast_wall_door_index(door);

        let mut i = (((self.game_state.player.follower_link.y() >> 8) & 1) + 1) * 2;
        if self.game_state.dungeon.doors.door_direction(door) & 2 != 0 {
            i = (self.game_state.player.follower_link.x() >> 8) & 1;
        }

        self.blast_wall_scratch_mut().set_direction(
            DUNG_TAG_ROUTINE_BLAST_WALL_STUFF_BLAST_WALL_MESSAGE_DIRECTION_BY_QUADRANT[i as usize],
        );
        let pos = self
            .game_state
            .dungeon
            .doors
            .door_tilemap_address(door)
            .wrapping_add(
                DUNG_TAG_ROUTINE_BLAST_WALL_STUFF_BLAST_WALL_DOOR_TILEMAP_OFFSETS[i as usize],
            );
        let x = ((pos & 0x007e) << 2)
            .wrapping_add(self.game_state.dungeon.room_load.loading_bg_offset_h());
        let y = ((pos & 0x1f80) >> 4)
            .wrapping_add(self.game_state.dungeon.room_load.loading_bg_offset_v());
        self.blast_wall_scratch_mut().set_center(x, y);
        self.signals_mut().set_sound_effect_2(27);
        self.dungeon_room_effects_mut()
            .set_crush_wall_progress_low(1);
        self.ancilla_add_blast_wall();
    }

    /// `Dungeon_DeleteRupeeTile` (dungeon.c): the rupee tile Link touched becomes floor.
    /// ROM: `Dungeon_DeleteRupeeTile`
    pub(in crate::zelda_rtl) fn dungeon_delete_rupee_tile(&mut self, x: u16, y: u16) {
        let pos = ((y & 0x01f8) * 8) | ((x & 0x01f8) >> 3);
        let dst = self.game_state.display.current_vram_upload_data_address();
        self.display_update()
            .write_vram_upload_absolute_word(dst + 4, 0x190f);
        self.display_update()
            .write_vram_upload_absolute_word(dst + 10, 0x190f);
        self.dungeon_room_tilemaps_mut()
            .set_bg2_tile(pos as usize, 0x190f);
        self.dungeon_room_tilemaps_mut()
            .set_bg2_tile((pos + 64) as usize, 0x190f);
        let attr = [self.dungeon_tile_definition(0x190f); 2];
        let vram0 = self.dungeon_map_vram_addr(pos);
        let vram1 = self.dungeon_map_vram_addr(pos + 64);
        self.dungeon_bg2_attributes_mut()
            .set_bg2_tiles(pos as usize, attr);
        self.dungeon_bg2_attributes_mut()
            .set_bg2_tiles((pos + 64) as usize, attr);
        self.display_update()
            .write_vram_upload_absolute_word(dst, vram0);
        self.display_update()
            .write_vram_upload_absolute_word(dst + 6, vram1);
        self.display_update()
            .write_vram_upload_absolute_word(dst + 2, 0x0100);
        self.display_update()
            .write_vram_upload_absolute_word(dst + 8, 0x0100);
        self.display_update()
            .write_vram_upload_absolute_word(dst + 12, 0xffff);
        self.advance_vram_upload_cursor_by(24);
        self.game_state.dungeon.savegame_state
            .set_savegame_state_high_bits(0x10);
        self.request_background_stripes(BackgroundStripes::UploadBuffer);
    }

    /// ROM: `RoomTag_WaterOn`
    pub(super) fn room_tag_water_on(&mut self, _k: usize) {
        if self
            .game_state
            .dungeon
            .environment
            .water_puzzle_state_changed()
            != 0
        {
            self.signals_mut().set_sound_effect_2(0x1b);
            self.signals_mut().set_sound_effect_1(0x2f);
            self.frame_mut().set_submodule(12);
            self.frame_mut().set_subsubmodule(0);
            self.game_state.dungeon.moving_floor.set_water_transition_counter(1);
            self.game_state.dungeon.header.clear_header_tag(1);
            let save_bits = self.game_state.dungeon.savegame_state.savegame_state_bits() | 0x0800;
            self.game_state.dungeon.savegame_state
                .set_savegame_state_bits(save_bits);
            self.dungeon_environment_mut()
                .clear_water_puzzle_state_changed();
            self.game_state.dungeon.room_load.clear_quadrant_upload_index();
        }
    }

    /// ROM: `RoomTag_WaterOff`
    pub(super) fn room_tag_water_off(&mut self, _k: usize) {
        if self
            .game_state
            .dungeon
            .environment
            .water_puzzle_state_changed()
            == 0
        {
            return;
        }

        self.display_update().set_window_layer_masks(3, 0, 0, 22, 1);
        self.game_state.dungeon.moving_floor
            .set_water_transition_counter(1);
        self.display_update().adjust_water_hdma_window();
        self.frame_mut().set_submodule(11);
        self.set_countdown(0);
        self.set_darkening_or_lightening_screen(0);
        self.set_mosaic_target_level(31);
        self.signals_mut().increment_cgram_update_flag();
        self.game_state.dungeon.header.clear_header_tag(1);
        let save_bits = self.game_state.dungeon.savegame_state.savegame_state_bits() | 0x0800;
        self.game_state.dungeon.savegame_state
            .set_savegame_state_bits(save_bits);
        self.dungeon_environment_mut()
            .clear_water_puzzle_state_changed();

        let dsto = ((self.game_state.display.water_hdma_window.window_y() & 0x01ff)
            .wrapping_sub(0x10)
            << 3)
            | ((self.game_state.display.water_hdma_window.window_x() & 0x01ff).wrapping_sub(0x10)
                >> 3);
        self.draw_water_thing(dsto, 0x1438);
        self.dungeon_prep_overlay_dma_next_prep(0, dsto.wrapping_mul(2));
        self.signals_mut().set_sound_effect_2(0x1b);
        self.signals_mut().set_sound_effect_1(0x2e);
        self.request_nmi_copy_packets();
    }

    /// ROM: `RoomTag_WaterGate`
    pub(super) fn room_tag_water_gate(&mut self, _k: usize) {
        if self.game_state.dungeon.savegame_state.savegame_state_bits() & 0x0800 != 0
            || self
                .game_state
                .dungeon
                .environment
                .water_puzzle_state_changed()
                == 0
        {
            return;
        }

        self.frame_mut().set_submodule(13);
        self.frame_mut().set_subsubmodule(0);
        self.game_state.dungeon.header.clear_header_tag(1);
        let save_bits = self.game_state.dungeon.savegame_state.savegame_state_bits() | 0x0800;
        self.game_state.dungeon.savegame_state
            .set_savegame_state_bits(save_bits);
        self.dungeon_environment_mut()
            .clear_water_puzzle_state_changed();
        self.water_hdma_window_mut().set_window_y_radius_byte(0);
        self.set_spotlight_window_y_buffer_byte(0);
        self.display_update()
            .set_window_layer_masks(3, 0, 0, 0x16, 1);
        self.set_color_window_selection(2);
        self.set_color_math_control(0x62);
        self.overworld_mut().event_info.set_event_bits(0x3b, 0x20);
        self.overworld_mut().event_info.set_event_bits(0x7b, 0x20);
        let dung_info = self.saved_room_flags(0x28) | 0x0100;
        self.set_saved_room_flags(0x28, dung_info);

        self.room_tag_operate_water_flooring();
        let watergate_pos = self
            .game_state
            .display
            .water_hdma_window
            .watergate_tilemap_pos_x2();
        let hdma0 = ((watergate_pos & 0x007e) << 2)
            .wrapping_add(u16::from(self.game_state.dungeon.room_load.draw_width_indicator()) * 16)
            .wrapping_add(self.game_state.dungeon.room_load.loading_bg_offset_h())
            .wrapping_add(40);
        self.water_hdma_window_mut().set_window_x(hdma0);
        let y = (watergate_pos & 0x1f80) >> 4;
        self.water_hdma_window_mut()
            .set_watergate_spotlight_y_upper(y);
        self.display_update().set_spotlight_y_upper(y);
        let hdma1 = y.wrapping_add(self.game_state.dungeon.room_load.loading_bg_offset_v());
        self.water_hdma_window_mut().set_window_y(hdma1);
        self.water_hdma_window_mut().set_window_x_radius(0);
        self.signals_mut().set_sound_effect_2(0x1b);
        self.signals_mut().set_sound_effect_1(0x2f);
    }

    /// ROM: `RoomTag_OperateWaterFlooring`
    pub(super) fn room_tag_operate_water_flooring(&mut self) {
        self.game_state.dungeon.room_load.set_load_ptr_offset(0);
        let mut layout = 0usize;
        loop {
            self.game_state.dungeon.room_load
                .set_draw_width_indicator_word(0);
            self.game_state.dungeon.room_load
                .set_draw_height_indicator_word(0);
            let t = u16::from(WATERGATE_LAYOUT_BYTES[layout])
                | (u16::from(WATERGATE_LAYOUT_BYTES[layout + 1]) << 8);
            if t == 0xffff {
                break;
            }
            self.game_state.dungeon.room_load
                .set_draw_dimensions_words((t & 3) + 1, ((t >> 8) & 3) + 1);
            let load = self
                .game_state
                .dungeon
                .room_load
                .load_ptr_offset()
                .wrapping_add(3);
            self.game_state.dungeon.room_load.set_load_ptr_offset(load);
            layout += 3;

            let mut dsto2 = ((t & 0x00fc) >> 2) | ((t >> 10) << 6);
            let mut height = self
                .game_state
                .dungeon
                .room_load
                .draw_height_indicator_word();
            while height != 0 {
                let mut dsto = dsto2;
                let mut width = self
                    .game_state
                    .dungeon
                    .room_load
                    .draw_width_indicator_word();
                while width != 0 {
                    for _ in 0..2 {
                        for y in 0..2u16 {
                            for x in 0..4u16 {
                                let tile = self.tile_word(0x0110, (y * 4 + x) as usize);
                                self.room_write_bg1(dsto + x + y * 64, tile);
                            }
                        }
                        dsto = dsto.wrapping_add(xy(0, 2) as u16);
                    }
                    dsto = dsto
                        .wrapping_add(xy(4, 0) as u16)
                        .wrapping_sub(xy(0, 4) as u16);
                    width -= 1;
                }
                dsto2 = dsto2.wrapping_add(xy(0, 4) as u16);
                height -= 1;
            }
        }
    }

    /// ROM: `RoomTag_GetHeartForPrize`
    pub(in crate::zelda_rtl) fn room_tag_get_heart_for_prize(&mut self, k: usize) {
        if self.game_state.dungeon.savegame_state.savegame_state_bits() & 0x8000 == 0 {
            return;
        }
        let prizes = if self.game_state.inventory.save_progress.dark_world_state() != 0 {
            self.game_state.inventory.player_resources.crystal_flags()
        } else {
            self.game_state.inventory.player_resources.pendant_flags()
        };
        let palace = (self.game_state.inventory.save_progress.palace_index_x2() >> 1) as usize;
        if prizes & DUNGEON_CRYSTAL_PENDANT_BITS[palace] == 0 {
            self.world_transient_mut()
                .begin_boss_prize_graphics_countdown();
            if self.ancilla_spawn_falling_prize(
                ROOM_TAG_GET_HEART_FOR_PRIZE_BOSS_FINISHED_FALLING_ITEM[palace],
            ) < 0
            {
                return;
            }
        }
        self.game_state.dungeon.header.clear_header_tag(k);
    }

    /// ROM: `RoomTag_Agahnim`
    pub(super) fn room_tag_agahnim(&mut self, _k: usize) {
        if self.game_state.world.overworld.event_info.event_info(0x5b) & 0x20 == 0
            && self.game_state.dungeon.savegame_state.savegame_state_bits() & 0x8000 != 0
        {
            self.palette_revert_translucency_swap();
            self.game_state.dungeon.header.clear_header_tag(0);
            self.prepare_dungeon_exit_from_boss_fight();
        }
    }

    /// ROM: `RoomTag_GanonDoor`
    pub(super) fn room_tag_ganon_door(&mut self, _tagidx: usize) {
        for k in (0..16).rev() {
            let sprite = self.sprite(k);
            if sprite.state == 4 || (sprite.flags4 & 64 == 0 && sprite.state != 0) {
                return;
            }
        }

        if self.game_state.player.follower_link.handler_state() != 1 {
            self.follower_link_state_mut().set_immobilized_flag(26);
            self.frame_mut().set_submodule(26);
            self.frame_mut().set_subsubmodule(0);
            self.game_state.dungeon.header.clear_header_tag(0);
            self.follower_link_state_mut().force_hold_sword_up();
            self.follower_link_state_mut().set_button_mask_b_y(0);
            self.follower_link_state_mut().clear_button_b_frames();
            self.scratch_word_mut()
                .set_ganon_door_bounce_countdown(0x0364);
        }
    }

    /// ROM: `RoomTag_SwitchTrigger_HoldDoor`
    pub(super) fn room_tag_switch_trigger_hold_door(&mut self, _k: usize) {
        let mut i = 0usize;
        let end = self.game_state.dungeon.torch.torches_start_index() as usize;
        let down = loop {
            if i == end {
                break u16::from(
                    self.game_state
                        .dungeon
                        .environment
                        .somaria_block_switch_counter()
                        == 0
                        && self
                            .game_state
                            .dungeon
                            .environment
                            .water_puzzle_state_changed()
                            == 0
                        && self.room_tag_check_for_pressed_switch().is_none(),
                );
            }
            if self
                .game_state
                .dungeon
                .object_tracking
                .object_record(i >> 1)
                == ObjectRecord::RESTING_ON_PLATE
            {
                let value = self
                    .game_state
                    .dungeon
                    .environment
                    .block_trap_related_tile();
                if value != 0xffff {
                    break value;
                }
                break u16::from(
                    self.game_state
                        .dungeon
                        .environment
                        .somaria_block_switch_counter()
                        == 0
                        && self
                            .game_state
                            .dungeon
                            .environment
                            .water_puzzle_state_changed()
                            == 0
                        && self.room_tag_check_for_pressed_switch().is_none(),
                );
            }
            i += 2;
        };

        if down != self.game_state.dungeon.environment.trapdoors_down() {
            self.dungeon_environment_mut().set_trapdoors_down(down);
            self.game_state.dungeon.doors.clear_current_door_pos();
            self.game_state.dungeon.doors.clear_door_animation_step();
            if down == 0 {
                self.signals_mut().set_sound_effect_2(0x25);
            }
            self.frame_mut().set_submodule(5);
        }
    }

    /// ROM: `RoomTag_SwitchTrigger_ToggleDoor`
    pub(super) fn room_tag_switch_trigger_toggle_door(&mut self, _k: usize) {
        if !self.game_state.dungeon.doors.door_switch_triggered() {
            if let Some(switch) = self.room_tag_maybe_check_shutters() {
                self.game_state.dungeon.doors.clear_current_door_pos();
                self.game_state.dungeon.doors.clear_door_animation_step();
                self.signals_mut().set_sound_effect_2(0x25);
                self.push_pressure_plate(switch);
                let down = self.game_state.dungeon.environment.trapdoors_down() ^ 1;
                self.dungeon_environment_mut().set_trapdoors_down(down);
                self.game_state.dungeon.doors.mark_door_switch_triggered();
            }
        } else if self.room_tag_maybe_check_shutters().is_none() {
            self.game_state.dungeon.doors.clear_door_switch_triggered();
        }
    }

    pub(super) fn push_pressure_plate(&mut self, switch: NativeTile) {
        self.frame_mut().set_submodule(5);
        if switch == NativeTile::PRESSURE_PLATE
            || self
                .game_state
                .dungeon
                .room_items
                .replacement_tile_destination_x2()
                == 0
        {
            return;
        }
        self.frame_mut().save_submodule_for_menu();
        self.frame_mut().set_submodule(23);
        self.frame_mut().set_subsubmodule(32);
        let link_y = self.game_state.player.follower_link.y().wrapping_add(2);
        self.follower_link_state_mut().set_y(link_y);

        let mut pos = self
            .game_state
            .dungeon
            .room_items
            .replacement_tile_destination_x2();
        // The held switch's second cell must sit at the destination.
        if !matches!(
            self.game_state
                .dungeon
                .bg2_attributes
                .bg2_tiles(pos as usize)
                .0[1]
                .dungeon_role(),
            DungeonRole::FloorSwitch { variant: 1 | 2 }
        ) {
            pos = pos.wrapping_add(1);
            self.game_state.dungeon.room_items
                .set_replacement_tile_destination_x2(pos);
        }
        self.dungeon_update_tile_map_with_common_tile(
            (pos & 0x003f) << 3,
            (pos >> 3) & 0x01f8,
            0x10,
        );
    }

    /// ROM: `RoomTag_KillRoomBlock`
    pub(super) fn room_tag_kill_room_block(&mut self, k: usize) {
        if self.game_state.player.follower_link.x() & 0x0100 != 0
            && self.game_state.player.follower_link.y() & 0x0100 != 0
            && self.sprite_check_if_screen_is_clear()
        {
            self.signals_mut().set_sound_effect_2(0x1b);
            self.game_state.dungeon.header.clear_header_tag(k);
        }
    }

    /// ROM: `RoomTag_PushBlockForChest`
    pub(super) fn room_tag_push_block_for_chest(&mut self, k: usize) {
        if !self.game_state.display.has_background_stripes()
            && self
                .game_state
                .dungeon
                .environment
                .movable_block_was_pushed()
                != 0
        {
            self.room_tag_operate_chest_reveal(k);
        }
    }

    /// ROM: `RoomTag_TriggerChest`
    pub(super) fn room_tag_trigger_chest(&mut self, k: usize) {
        if self.game_state.player.follower_link.blink_countdown() == 0
            && self.room_tag_maybe_check_shutters().is_some()
        {
            self.room_tag_operate_chest_reveal(k);
        }
    }

    /// ROM: `RoomTag_TorchPuzzleChest`
    pub(super) fn room_tag_torch_puzzle_chest(&mut self, k: usize) {
        let mut lit = 0;
        for i in 0..16 {
            if self
                .game_state
                .dungeon
                .object_tracking
                .object_tilemap_pos(i)
                & 0x8000
                != 0
            {
                lit += 1;
            }
        }
        if lit >= 4 {
            self.room_tag_operate_chest_reveal(k);
        }
    }

    /// ROM: `RoomTag_OperateChestReveal`
    pub(super) fn room_tag_operate_chest_reveal(&mut self, k: usize) {
        self.game_state.dungeon.header.clear_header_tag(k);
        self.clear_vram_upload_cursor();
        self.set_chest_reveal_cursor_x2(0);

        let mut attr = NativeTile::import_pair(0x5858);
        loop {
            let yy = self.chest_reveal_cursor_x2();
            let pos = (self
                .game_state
                .dungeon
                .room_items
                .chest_location_for_cursor(yy)
                >> 1)
                & 0x1fff;

            self.dungeon_bg2_attributes_mut()
                .set_bg2_tiles(pos as usize, attr);
            self.dungeon_bg2_attributes_mut()
                .set_bg2_tiles((pos + 64) as usize, attr);
            attr = NativeTile::next_pair_identity(attr);

            let src = 0x149c;
            let tiles = [
                self.tile_word(src, 0),
                self.tile_word(src, 1),
                self.tile_word(src, 2),
                self.tile_word(src, 3),
            ];
            let positions = [pos, pos + 64, pos + 1, pos + 65];
            for (&tile_pos, &tile) in positions.iter().zip(tiles.iter()) {
                self.dungeon_room_tilemaps_mut()
                    .set_bg2_tile(tile_pos as usize, tile);
            }

            let dst = self.game_state.display.current_vram_upload_data_address();
            for (i, (&offset, &tile)) in [0u16, 128, 2, 130].iter().zip(tiles.iter()).enumerate() {
                let stripe = self
                    .game_state
                    .dungeon
                    .room_tag_build_chest_stripes(offset, yy);
                let base = dst + i * 6;
                self.display_update()
                    .write_vram_upload_single_tile_stripe_packet(base, stripe, tile);
            }
            self.write_vram_upload_tile_stripe_sentinel(dst + 24);
            self.advance_vram_upload_cursor_by(24);

            let next = yy.wrapping_add(2);
            self.set_chest_reveal_cursor_x2(next);
            if self
                .game_state
                .dungeon
                .room_items
                .chest_reveal_cursor_reached_end(next)
            {
                break;
            }
        }

        self.set_chest_reveal_cursor_x2(0);
        self.signals_mut().set_sound_effect_2(26);
        self.request_background_stripes(BackgroundStripes::UploadBuffer);
    }

    /// The pressure plate or first held switch under the player, when its
    /// whole 2x2 cell agrees.
    /// ROM: `RoomTag_MaybeCheckShutters`
    pub(in crate::zelda_rtl) fn room_tag_maybe_check_shutters(&mut self) -> Option<NativeTile> {
        self.room_tag_find_switch(|role| {
            matches!(role, DungeonRole::FloorSwitch { variant: 0 | 1 })
        })
    }

    fn room_tag_find_switch(
        &mut self,
        accepts: impl Fn(DungeonRole) -> bool,
    ) -> Option<NativeTile> {
        self.game_state.dungeon.room_items
            .clear_replacement_tile_destination();
        if self.game_state.player.follower_link.is_immobilized()
            || self.game_state.player.follower_link.has_auxiliary_state()
        {
            return None;
        }

        let p = self.game_state.player.room_tag_get_tilemap_coords() as u16;
        let checks = [p, p.wrapping_add(64), p.wrapping_add(1), p.wrapping_add(65)];
        for &q in &checks {
            let pair = self.game_state.dungeon.bg2_attributes.bg2_tiles(q as usize);
            let Some(switch) = pair.uniform().filter(|tile| accepts(tile.dungeon_role())) else {
                continue;
            };
            if pair
                != self
                    .game_state
                    .dungeon
                    .bg2_attributes
                    .bg2_tiles((q + 64) as usize)
            {
                return None;
            }
            self.game_state.dungeon.room_items
                .set_replacement_tile_destination_x2(q);
            return Some(switch);
        }
        None
    }

    /// The pressure plate or star switch under the player; `Some(true)`
    /// names an untoggled star switch.
    /// ROM: `RoomTag_CheckForPressedSwitch`
    pub(in crate::zelda_rtl) fn room_tag_check_for_pressed_switch(&mut self) -> Option<bool> {
        self.room_tag_find_switch(|role| {
            matches!(
                role,
                DungeonRole::FloorSwitch { variant: 0 } | DungeonRole::StarSwitch { .. }
            )
        })
        .map(|switch| switch == NativeTile::STAR_SWITCH)
    }

    /// ROM: `Dungeon_SetAttrForActivatedWaterOff`
    pub(super) fn dungeon_set_attr_for_activated_water_off(&mut self) {
        self.set_color_window_selection(2);
        self.set_color_math_control(0x32);
        // ROM $01:EF9D `STZ $212D`: the routine disables the subscreen on the
        // live PPU immediately, before clearing the TS copy, so the pool's
        // drained floor is visible in the same frame (route f489892). The C
        // port only writes the copy, which reaches the register one NMI later.
        self.zelda_ppu_write(0x212d, 0);
        self.display_update().set_sub_screen_layers(0);
        self.set_bg12_window_selection(0);
        self.game_state.dungeon.room_load.set_header_collision(0);
        self.clear_window_main_sub_masks();

        let mut j = 0;
        while j
            != self
                .game_state
                .dungeon
                .stair_lists
                .stair_list_count(DungeonStairList::InRoomUpNorthWater)
        {
            let dsto = self
                .game_state
                .dungeon
                .stair_lists
                .stair_list_tilemap_pos(DungeonStairList::InRoomUpNorthWater, j);
            self.dungeon_update().write_attr2(
                dsto as usize + xy(1, 1),
                TilePair::repeated(NativeTile::IN_ROOM_STAIR_PSEUDO_UP_NORTH),
            );
            self.dungeon_update().write_attr2(
                dsto as usize + xy(1, 2),
                TilePair::repeated(NativeTile::IN_ROOM_STAIR_PSEUDO_UP_NORTH),
            );
            j += 2;
        }

        let mut j = 0;
        while j
            != self
                .game_state
                .dungeon
                .stair_lists
                .stair_list_count(DungeonStairList::InRoomUpSouthWater)
        {
            let dsto = self
                .game_state
                .dungeon
                .stair_lists
                .stair_list_tilemap_pos(DungeonStairList::InRoomUpSouthWater, j);
            self.dungeon_update().write_attr2(
                dsto as usize + xy(1, 1),
                TilePair::repeated(NativeTile::IN_ROOM_STAIR_PSEUDO_UP_NORTH),
            );
            self.dungeon_update().write_attr2(
                dsto as usize + xy(1, 2),
                TilePair::repeated(NativeTile::IN_ROOM_STAIR_PSEUDO_UP_NORTH),
            );
            j += 2;
        }

        self.signals_mut().increment_cgram_update_flag();
        self.frame_mut().increment_subsubmodule();
    }

    /// ROM: `Dungeon_SetAttrForActivatedWater`
    pub(super) fn dungeon_set_attr_for_activated_water(&mut self) {
        self.clear_window_main_sub_masks();

        let mut j = 0;
        while j
            != self
                .game_state
                .dungeon
                .stair_lists
                .stair_list_count(DungeonStairList::InterPseudoUpNorth)
        {
            let dsto = self
                .game_state
                .dungeon
                .stair_lists
                .stair_list_tilemap_pos(DungeonStairList::InterPseudoUpNorth, j)
                as usize;
            self.dungeon_update()
                .write_attr2(dsto, TilePair([NativeTile::LAYER_WALL, NativeTile::GROUND]));
            self.dungeon_update().write_attr2(
                dsto + 2,
                TilePair([NativeTile::GROUND, NativeTile::LAYER_WALL]),
            );
            self.dungeon_update().write_attr1(
                dsto,
                TilePair([NativeTile::LAYER_WALL, NativeTile::LAYER_LANDING]),
            );
            self.dungeon_update().write_attr1(
                dsto + 2,
                TilePair([NativeTile::LAYER_LANDING, NativeTile::LAYER_WALL]),
            );
            self.dungeon_update()
                .write_attr2(dsto + xy(0, 1), TilePair::repeated(NativeTile::DEEP_WATER));
            self.dungeon_update()
                .write_attr2(dsto + xy(2, 1), TilePair::repeated(NativeTile::DEEP_WATER));
            self.dungeon_update()
                .write_attr1(dsto + xy(0, 1), TilePair::repeated(NativeTile::DEEP_WATER));
            self.dungeon_update()
                .write_attr1(dsto + xy(2, 1), TilePair::repeated(NativeTile::DEEP_WATER));
            self.dungeon_update()
                .write_attr1(dsto + xy(0, 2), TilePair::repeated(NativeTile::DEEP_WATER));
            self.dungeon_update()
                .write_attr1(dsto + xy(2, 2), TilePair::repeated(NativeTile::DEEP_WATER));
            self.dungeon_update()
                .write_attr1(dsto + xy(0, 3), TilePair::repeated(NativeTile::DEEP_WATER));
            self.dungeon_update()
                .write_attr1(dsto + xy(2, 3), TilePair::repeated(NativeTile::DEEP_WATER));
            j += 2;
        }

        let mut j = 0;
        while j
            != self
                .game_state
                .dungeon
                .stair_lists
                .stair_list_count(DungeonStairList::WetStairs)
        {
            let dsto = self
                .game_state
                .dungeon
                .stair_lists
                .stair_list_tilemap_pos(DungeonStairList::WetStairs, j)
                as usize;
            self.dungeon_update().write_attr2(
                dsto + xy(0, 3),
                TilePair([NativeTile::LAYER_WALL, NativeTile::GROUND]),
            );
            self.dungeon_update().write_attr2(
                dsto + xy(2, 3),
                TilePair([NativeTile::GROUND, NativeTile::LAYER_WALL]),
            );
            self.dungeon_update().write_attr1(
                dsto + xy(0, 3),
                TilePair([NativeTile::LAYER_WALL, NativeTile::LAYER_LANDING]),
            );
            self.dungeon_update().write_attr1(
                dsto + xy(2, 3),
                TilePair([NativeTile::LAYER_LANDING, NativeTile::LAYER_WALL]),
            );
            self.dungeon_update()
                .write_attr2(dsto + xy(0, 2), TilePair::repeated(NativeTile::DEEP_WATER));
            self.dungeon_update()
                .write_attr2(dsto + xy(2, 2), TilePair::repeated(NativeTile::DEEP_WATER));
            self.dungeon_update()
                .write_attr1(dsto, TilePair::repeated(NativeTile::DEEP_WATER));
            self.dungeon_update()
                .write_attr1(dsto + 2, TilePair::repeated(NativeTile::DEEP_WATER));
            self.dungeon_update()
                .write_attr1(dsto + xy(0, 1), TilePair::repeated(NativeTile::DEEP_WATER));
            self.dungeon_update()
                .write_attr1(dsto + xy(2, 1), TilePair::repeated(NativeTile::DEEP_WATER));
            self.dungeon_update()
                .write_attr1(dsto + xy(0, 2), TilePair::repeated(NativeTile::DEEP_WATER));
            self.dungeon_update()
                .write_attr1(dsto + xy(2, 2), TilePair::repeated(NativeTile::DEEP_WATER));
            j += 2;
        }

        self.frame_mut().set_submodule(0);
        self.clear_nmi_update_latch();
        self.frame_mut().set_subsubmodule(0);
    }

    /// ROM: `Sprite_HandlePushedBlocks_One`
    pub(super) fn sprite_handle_pushed_blocks_one(&mut self, i: usize) {
        self.sprite_dungeon_draw_single_push_block(i * 2);
    }

    fn move_room_wall(&mut self, slot: usize, direction: WallDirection) {
        let velocity = if self.game_state.dungeon.moving_floor.floor_move_flags() == 0 {
            self.room_tag_moving_wall_torches_check(slot);
            0
        } else {
            self.frame_mut().set_modal_pause_flag(1);
            self.room_tag_moving_wall_shake_it_up(slot);
            self.moving_wall_move_slightly()
        };
        let floor = &mut self.game_state.dungeon.moving_floor;
        floor.set_floor_x_velocity(velocity);
        let offset = match direction {
            WallDirection::East => floor.sub_floor_x_offset(velocity),
            WallDirection::West => floor.add_floor_x_offset(velocity),
        };
        let bg1 = self.game_state.display.ppu_scroll_copy.bg2_h_copy2().wrapping_add(offset);
        self.ppu_scroll_mut().set_bg1_h_copy2(bg1);
        if velocity == 0 {
            return;
        }

        // Advancing also changes collision and layers. Only advance after the first threshold.
        let current = self.game_state.dungeon.room_effects.moving_wall_dot_index();
        if direction.reached(offset, current) {
            let next = usize::from(self.room_tag_advance_gigantic_wall(slot) >> 1) & 7;
            if direction.reached(offset, next) {
                self.finish_moving_wall_tag(slot);
            }
        }
        self.request_graphics_upload(GraphicsUpload::Wall);
        let origin = self.game_state.dungeon.room_effects.moving_wall_write_point();
        self.set_nmi_load_target_address(direction.upload_address(origin, offset));
    }

    /// ROM: `RoomTag_MovingWallShakeItUp`
    pub(super) fn room_tag_moving_wall_shake_it_up(&mut self, k: usize) {
        let x = if self.game_state.frame.frame_counter & 1 != 0 {
            -1i16
        } else {
            1
        };
        self.scroll_mut().set_bg1_x_offset(x as u16);
        self.scroll_mut().set_bg1_y_offset((-x) as u16);
        if self.game_state.dungeon.header.header_tag(k) == 0 {
            self.scroll_mut().set_bg1_offsets(0, 0);
        }
    }

    fn finish_moving_wall_tag(&mut self, k: usize) {
        self.signals_mut().set_sound_effect_2(0x1b);
        self.signals_mut().set_ambient_sound_effect(5);
        self.game_state.dungeon.header.clear_header_tag(k);
        self.follower_link_state_mut().clear_immobilized();
        self.frame_mut().clear_modal_pause_flag();
        self.scroll_mut().set_bg1_offsets(0, 0);
    }

    /// ROM: `RoomTag_MovingWallTorchesCheck`
    pub(super) fn room_tag_moving_wall_torches_check(&mut self, k: usize) {

        if u16::from(
            self.game_state
                .dungeon
                .environment
                .water_puzzle_state_changed(),
        ) == 0
        {

            let mut count = 0;
            for i in 0..16 {

                count += u8::from(
                    self.game_state
                        .dungeon
                        .object_tracking
                        .object_tilemap_pos(i)
                        & 0x8000
                        != 0,
                );
            }

            if count < 4 {

                return;
            }
        }

        let flags = self
            .game_state
            .dungeon
            .moving_floor
            .floor_move_flags()
            .wrapping_add(1);
        self.game_state.dungeon.moving_floor.set_floor_move_flags(flags);
        self.dungeon_environment_mut()
            .clear_water_puzzle_state_changed();
        let save_bits =
            self.game_state.dungeon.savegame_state.savegame_state_bits() | (0x1000 >> k);
        self.game_state.dungeon.savegame_state
            .set_savegame_state_bits(save_bits);
        self.signals_mut().set_ambient_sound_effect(7);
        self.follower_link_state_mut().immobilize();
        self.frame_mut().set_modal_pause_flag(1);

    }

    /// ROM: `MovingWall_MoveALittle`
    pub(super) fn moving_wall_move_slightly(&mut self) -> u16 {
        let t = self.game_state.player.bg1_movement_accumulator.advance_x_subpixel(0x22);
        t >> 8
    }

    /// ROM: `RoomTag_AdvanceGiganticWall`
    pub(super) fn room_tag_advance_gigantic_wall(&mut self, k: usize) -> u8 {
        let mut i = self
            .game_state
            .dungeon
            .room_effects
            .moving_wall_dot_pointer();
        if self.game_state.dungeon.header.header_tag(k) < 0x20 {
            self.game_state.dungeon.room_load.set_header_collision(0);
            self.set_main_screen_layers(0x16);
            i = i.wrapping_add(8);
        }
        i
    }

    pub(in crate::zelda_rtl) fn dungeon_handle_room_tags(&mut self) {

        if !self.game_state.dungeon.room_runtime.should_run_room_tags() {
            self.game_state.dungeon.room_runtime.clear_room_tag_skip();
            return;
        }
        self.dungeon_detect_staircase();
        if self
            .game_state
            .enhanced_features
            .has(FEATURE_MISC_BUG_FIXES_DUNGEON)
            && self.game_state.frame.submodule != 0
        {
            return;
        }

        // Preserve the high byte of collision_bits. The first tag may change the second.
        for slot in 0..2 {
            self.tile_detect_position_mut().set_collision_bits_low_byte(slot);
            self.dungeon_run_tag_routine(usize::from(slot));
        }
        self.game_state.dungeon.room_runtime.clear_room_tag_skip();
    }

    fn dungeon_run_tag_routine(&mut self, k: usize) {
        use TriggerAction::*;
        use TriggerArea::*;
        const AREAS: [TriggerArea; 9] = [
            NorthWest,
    NorthEast,
    SouthWest,
    SouthEast,
    West,
    East,
    North,
    South,
    Anywhere,
        ];
        let tag = self.game_state.dungeon.header.header_tag(k);
        match tag {
            0x00 | 0x1b => {}
            0x01..=0x09 => self.run_area_trigger(k, AREAS[usize::from(tag - 0x01)], OpenShutters),
            0x0b..=0x13 => self.run_area_trigger(k, AREAS[usize::from(tag - 0x0b)], FollowBlock),
            0x29..=0x31 => self.run_area_trigger(k, AREAS[usize::from(tag - 0x29)], RevealChest),
            0x0a | 0x32 => {
                if self.sprite_check_if_room_is_clear() {
                    if tag == 0x0a {
                        self.dung_tag_routine_trapdoors_up();
                    } else {
                        self.room_tag_operate_chest_reveal(k);
                    }
                }
            }
            0x14 => self.room_tag_room_trigger_block_door(k),
            0x15 => self.room_tag_prize_trigger_door_door(k),
            0x16 => self.room_tag_switch_trigger_hold_door(k),
            0x17 => self.room_tag_switch_trigger_toggle_door(k),
            0x18 => self.room_tag_water_off(k),
            0x19 => self.room_tag_water_on(k),
            0x1a => self.room_tag_water_gate(k),
            0x1c => self.move_room_wall(k, WallDirection::East),
            0x1d => self.move_room_wall(k, WallDirection::West),
            0x1e | 0x1f => self.room_tag_moving_wall_torches_check(k),
            0x20 => self.room_tag_switch_exploding_wall(k),
            0x21 => self.star_switch_overlay(1),
            0x22 => self.chest_overlay(k, 0),
            0x23 => self.star_switch_overlay(3),
            0x24 => self.room_tag_holes2(k),
            0x25 => self.room_tag_get_heart_for_prize(k),
            0x26 => self.room_tag_kill_room_block(k),
            0x27 => self.room_tag_trigger_chest(k),
            0x28 => self.room_tag_pull_switch_exploding_wall(k),
            0x33 => self.room_tag_torch_puzzle_door(k),
            0x34 => self.star_switch_overlay(6),
            0x35 => self.star_switch_overlay(8),
            0x36 => self.star_switch_overlay(10),
            0x37 => self.star_switch_overlay(12),
            0x38 => self.room_tag_agahnim(k),
            0x39 => self.star_switch_overlay(14),
            0x3a => self.star_switch_overlay(16),
            0x3b => self.chest_overlay(k, 0x12),
            0x3c => self.room_tag_push_block_for_chest(k),
            0x3d => self.room_tag_ganon_door(k),
            0x3e => self.room_tag_torch_puzzle_chest(k),
            0x3f => self.room_tag_rekillable_boss(k),
            _ => {}
        }
    }
}

impl crate::game_state::DungeonState {
    /// ROM: `RoomTag_BuildChestStripes`
    pub(super) fn room_tag_build_chest_stripes(&self, pos: u16, y: u16) -> u16 {
        let loc = self.room_items.chest_location_for_cursor(y);
        let pos = pos.wrapping_add(loc);
        (((pos & 0x0040) << 4) | ((pos & 0x303f) >> 1) | ((pos & 0x0f80) >> 2)).swap_bytes()
    }
}

impl crate::game_state::PlayerState {
    /// ROM: `RoomTag_GetTilemapCoords`
    pub(in crate::zelda_rtl) fn room_tag_get_tilemap_coords(&self) -> i32 {
        let pos = ((self.follower_link.x().wrapping_sub(1) & 0x01f8) >> 3)
            | ((self.follower_link.y().wrapping_add(14) & 0x01f8) << 3)
            | self.follower_link.lower_level_tilemap_offset();
        i32::from(pos)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn room_trigger_boundaries_repeat_every_two_screens() {
        use TriggerArea::*;
        for (area, mask) in [
            (NorthWest, 1), (NorthEast, 2), (SouthWest, 4), (SouthEast, 8),
            (West, 5), (East, 10), (North, 3), (South, 12), (Anywhere, 15),
        ] {
            for base in [0, 0x200, 0xfe00] {
                for quadrant in 0..4 {
                    let x = base + 255 + (quadrant & 1);
                    let y = base + 255 + (quadrant >> 1);
                    assert_eq!(area.contains(x, y), mask & (1 << quadrant) != 0);
                }
            }
        }
    }

    #[test]
    fn moving_wall_thresholds_and_upload_wrap_are_directional() {
        use WallDirection::*;
        for i in 0..8 {
            let east = EAST_WALL_TARGETS[i];
            let west = WEST_WALL_TARGETS[i];
            assert!(East.reached(east - 1, i));
            assert!(!East.reached(east, i));
            assert!(!West.reached(west - 1, i));
            assert!(West.reached(west, i));
        }
        assert_eq!(East.upload_address(0, 0xfff8), 0x141f);
        assert_eq!(West.upload_address(31, 8), 0x0400);
    }
}
