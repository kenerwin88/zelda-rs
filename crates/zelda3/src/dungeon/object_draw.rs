//! Room object drawing primitives, tilemap access, and lookup bytes.

use super::*;
use crate::game_state::ObjectRecord;
use crate::tile_definition::{DungeonRole, NativeTile};
use crate::types::Point16U;

#[derive(Clone, Copy)]
pub(super) enum DrawTarget {
    Current,
    Layer(TileLayer),
    Both,
}

impl ZeldaState {
    fn draw_pattern_tile(&mut self, target: DrawTarget, dst: u16, tile: u16) {
        match target {
            DrawTarget::Current => self.room_write_current(dst, tile),
            DrawTarget::Layer(layer) => self.write_layer_tile(layer, dst, tile),
            DrawTarget::Both => {
                self.room_write_bg2(dst, tile);
                self.room_write_bg1(dst, tile);
            }
        }
    }

    /// Source words are consecutive down a column, then across to the next.
    pub(super) fn draw_columns(
        &mut self,
        target: DrawTarget,
        src: usize,
        dst: u16,
        width: u16,
        height: u16,
    ) {
        for x in 0..width {
            for y in 0..height {
                let tile = self.tile_word(src, usize::from(x * height + y));
                self.draw_pattern_tile(target, dst.wrapping_add(x + y * 64), tile);
            }
        }
    }

    fn draw_rows(&mut self, target: DrawTarget, src: usize, dst: u16, width: u16, height: u16) {
        for y in 0..height {
            for x in 0..width {
                let tile = self.tile_word(src, usize::from(y * width + x));
                self.draw_pattern_tile(target, dst.wrapping_add(x + y * 64), tile);
            }
        }
    }

    /// ROM: `RoomDraw_1x3_rightwards`
    pub(super) fn room_draw_1x3_rightwards(&mut self, src: usize, dsto: u16, columns: u16) {
        self.draw_columns(DrawTarget::Current, src, dsto, columns, 3);
    }

    /// ROM: `Object_Draw_5x4`
    pub(super) fn object_draw_5x4(&mut self, src: usize, dsto: u16) {
        self.draw_rows(DrawTarget::Current, src, dsto, 4, 5);
    }

    /// ROM: `RoomDraw_RightwardShelfEnd`
    pub(super) fn room_draw_rightward_shelf_end(&mut self, src: usize, dsto: u16) {
        self.draw_columns(DrawTarget::Current, src, dsto, 1, 4);
    }

    /// ROM: `RoomDraw_Downwards4x2VariableSpacing`
    pub(super) fn room_draw_downwards4x2_variable_spacing(
        &mut self,
        increment: u16,
        src: usize,
        dsto: u16,
        count: u16,
    ) {
        let base = self.game_state.dungeon.room_tilemaps.first_line_pointer_row0() as usize;
        for block in 0..count {
            let block_dst = dsto.wrapping_add(block.wrapping_mul(increment));
            for field in 0..8u16 {
                let dst = block_dst.wrapping_add(field % 4 + (field / 4) * 64);
                self.room_write_bg(base, dst, self.tile_word(src, usize::from(field)));
            }
        }
        self.game_state.dungeon.room_load.set_draw_width_indicator(0);
    }

    /// ROM: `Object_Table_Helper`
    pub(super) fn object_table_helper(&mut self, src: usize, dsto: u16, width: u16) {
        self.room_write_current(dsto, self.tile_word(src, 0));
        for segment in 0..width {
            let dst = dsto + 1 + segment * 2;
            self.room_write_current(dst, self.tile_word(src, 1));
            self.room_write_current(dst + 1, self.tile_word(src, 2));
        }
        self.room_write_current(dsto + 1 + width * 2, self.tile_word(src, 3));
    }

    /// ROM: `RoomDraw_CheckIfWallIsMoved`
    pub(super) fn room_draw_check_if_wall_is_moved(&mut self) -> bool {
        self.game_state.player.bg1_movement_accumulator.set_buffer(0);
        self.game_state.dungeon.moving_floor.clear_floor_move_flags();

        let tag0 = self.game_state.dungeon.header.primary_header_tag();
        let tag1 = self.game_state.dungeon.header.header_tag(1);
        let i = if (0x1c..0x20).contains(&tag0) {
            Some(0usize)
        } else if (0x1c..0x20).contains(&tag1) {
            Some(1usize)
        } else {
            None
        };

        if let Some(i) = i {
            if self.game_state.dungeon.savegame_state.savegame_state_bits() & (0x1000 >> i) != 0 {
                self.game_state.dungeon.room_load.set_header_collision(0);
                self.game_state.dungeon.header.clear_header_tag(i);
                self.game_state.dungeon.room_load.clear_bg2_properties();
                return false;
            }
        }

        true
    }

    /// ROM: `RoomDraw_MovingWallRight`
    pub(super) fn room_draw_moving_wall_right(&mut self, width: u8, height: u8, dsto: u16) {
        if !self.room_draw_check_if_wall_is_moved() {
            return;
        }

        self.game_state.dungeon.room_load
            .increment_header_collision_2_mirror();
        let size0 = MOVING_WALL_SIZE_TABLE0[width as usize];
        let size1 = MOVING_WALL_SIZE_TABLE1[height as usize];
        self.dungeon_room_effects_mut()
            .set_moving_wall_dot_pointer(height.wrapping_mul(2));

        let fill_src = 0x03d8;
        let mut dst1 = dsto.wrapping_sub(size1);
        for _column in 0..size1 {
            let mut dst2 = dst1;
            self.room_write_current(dst2, self.tile_word(fill_src, 0));
            for _row in 0..(size0 * 2 + 4) {
                self.room_write_current(dst2 + 64, self.tile_word(fill_src, 1));
                dst2 += 64;
            }
            self.room_write_current(dst2 + 64, self.tile_word(fill_src, 2));
            dst1 += 1;
        }

        self.dungeon_update()
            .moving_wall_fill_replacement_buffer(dsto.wrapping_sub(size1).wrapping_sub(1));

        let src = 0x072a;
        let mut dst = dsto;
        self.room_draw_1x3_rightwards(src, dst, 3);

        dst += 3 * 64;
        for _row in 0..size0 {
            self.object_draw_3x2(src + 18, dst);
            dst += 2 * 64;
        }

        self.room_draw_1x3_rightwards(src + 30, dst, 3);
    }

    /// ROM: `RoomDraw_MovingWallLeft`
    pub(super) fn room_draw_moving_wall_left(&mut self, width: u8, height: u8, dsto: u16) {
        if !self.room_draw_check_if_wall_is_moved() {
            return;
        }
        self.game_state.dungeon.room_load
            .increment_header_collision_2_mirror();
        let size1 = MOVING_WALL_SIZE_TABLE1[height as usize];
        let size0 = MOVING_WALL_SIZE_TABLE0[width as usize];
        self.dungeon_room_effects_mut()
            .set_moving_wall_dot_pointer(height.wrapping_mul(2));
        self.dungeon_update()
            .moving_wall_fill_replacement_buffer(dsto.wrapping_add(3).wrapping_add(size1));

        let src = 0x075a;
        let mut dst = dsto;
        self.room_draw_1x3_rightwards(src, dst, 3);
        dst += 3 * 64;
        for _ in 0..size0 {
            self.object_draw_3x2(src + 18, dst);
            dst += 2 * 64;
        }
        self.room_draw_1x3_rightwards(src + 30, dst, 3);

        let fill_src = 0x03d8;
        let mut dst1 = dsto + 3;
        for _ in 0..size1 {
            let mut dst2 = dst1;
            self.room_write_current(dst2, self.tile_word(fill_src, 0));
            for _ in 0..(size0 * 2 + 4) {
                self.room_write_current(dst2 + 64, self.tile_word(fill_src, 1));
                dst2 += 64;
            }
            self.room_write_current(dst2 + 64, self.tile_word(fill_src, 2));
            dst1 += 1;
        }
    }

    /// ROM: `Object_DrawNx3_BothBgs`
    pub(super) fn object_draw_nx3_both_bgs(&mut self, n: u16, src: usize, dsto: u16) {
        self.draw_columns(DrawTarget::Both, src, dsto, n, 3);
    }

    pub(in crate::zelda_rtl) fn bomb_check_for_destructibles(&mut self, x: u16, y: u16, r14: u8) {
        if self.game_state.frame.main_module != 7 {
            self.overworld_bomb_tiles32x32(x, y);
            return;
        }

        let mut k = (((y & 0x01f8) << 3) | ((x & 0x01f8) >> 3)).wrapping_sub(0x0082) as usize;
        for _ in (0..=2).rev() {
            for step in 0..3 {
                let role = self
                    .game_state
                    .dungeon
                    .bg2_attributes
                    .bg2_tile(k)
                    .dungeon_role();
                if role == DungeonRole::BombableFloor {
                    if self.game_state.world.location.dungeon_room() == 0x65 {
                        let bits =
                            self.game_state.dungeon.savegame_state.savegame_state_bits() | 0x1000;
                        self.game_state.dungeon.savegame_state
                            .set_savegame_state_bits(bits);
                    }
                    let mut pt = Point16U { x: 0, y: 0 };
                    self.thieves_attic_draw_lightened_hole(0, 0, &mut pt);
                    self.signals_mut().set_sound_effect_2(0x1b);
                    return;
                }
                if let DungeonRole::ClosedDoor { slot: j } = role {
                    let ty = self.game_state.dungeon.doors.door_type_and_slot(j) & 0xfe;
                    if ty != DOOR_TYPE_BREAKABLE_WALL && ty != 0x2a && ty != 0x2e {
                        return;
                    }
                    self.game_state.dungeon.doors.set_current_door_pos(k as u16);
                    let addr = self.game_state.dungeon.doors.door_tilemap_address(j);
                    let door_x = ((addr & 0x007e) << 2)
                        .wrapping_add(self.game_state.dungeon.room_load.loading_bg_offset_h());
                    let door_y = ((addr & 0x1f80) >> 4)
                        .wrapping_add(self.game_state.dungeon.room_load.loading_bg_offset_v());
                    let r14 = r14 as usize;
                    self.door_debris_mut().set_x_word(r14, door_x);
                    self.door_debris_mut().set_y_word(r14, door_y);
                    let direction = self.game_state.dungeon.doors.door_direction(j) & 3;
                    self.door_debris_mut().set_direction(r14, direction);
                    self.signals_mut().set_sound_effect_2(0x1b);
                    self.frame_mut().set_submodule(9);
                    return;
                }
                if step != 2 {
                    k = k.wrapping_add(2);
                }
            }
            k = k.wrapping_add(0x7c);
        }
    }

    pub(in crate::zelda_rtl) fn prepare_dungeon_exit_from_boss_fight(&mut self) {
        self.game_state.inventory.save_palace_deaths();
        self.game_state.inventory.save_dungeon_keys_misc();
        let bits = self.game_state.dungeon.savegame_state.savegame_state_bits() | 0x8000;
        self.game_state.dungeon.savegame_state
            .set_savegame_state_bits(bits);
        self.dungeon_flag_room_data_quadrants();

        let room = self.game_state.world.location.dungeon_room_index();
        let j = DUNGEON_EXIT_SOURCE_ROOMS
            .iter()
            .position(|&from| from == room)
            .expect("dungeon room must have a boss-exit mapping");
        self.set_dungeon_room_index(DUNGEON_EXIT_TARGET_ROOMS[j]);
        if self.game_state.world.location.dungeon_room_index() == 0x20 {
            self.game_state.inventory.save_progress.set_progress_indicator(3);
            self.overworld_mut().event_info.set_event_bits(2, 0x20);
            self.game_state.inventory.save_progress.xor_dark_world_state(0x40);
            self.sprite_load_graphics_properties_light_world_only();
            self.ancilla_terminate_select_interactives(0);
            self.follower_link_state_mut()
                .clear_sprite_damage_disable_timer();
            self.follower_link_state_mut().clear_button_b_frames();
            self.follower_link_state_mut().set_button_mask_b_y(0);
            self.follower_link_state_mut().clear_force_hold_sword_up();
            self.follower_link_state_mut().immobilize();
            self.frame_mut().set_saved_module_for_menu(8);
            self.frame_mut().enter_module(21, 0);
            self.frame_mut().set_subsubmodule(0);
        } else if self.game_state.world.location.dungeon_room_index() == 0x0d {
            self.frame_mut().enter_module(24, 0);
            self.overworld_mut().map_ui.set_map_state(0);
            self.set_color_math_control(0x20);
        } else {
            if j >= 3 {
                self.signals_mut().set_music_control(0xf1);
                self.signals_mut().set_current_music_control(0xf1);
                self.frame_mut().set_main_module(22);
            } else {
                self.frame_mut().set_main_module(19);
            }
            self.frame_mut().set_saved_module_for_menu(8);
            self.frame_mut().set_submodule(0);
            self.frame_mut().set_subsubmodule(0);
        }
    }

    /// ROM: `Object_BombableFloorHelper`
    pub(super) fn object_bombable_floor_helper(
        &mut self,
        record: ObjectRecord,
        src: usize,
        src_below: usize,
        dsto: u16,
    ) {
        let index = self.game_state.dungeon.object_tracking.misc_object_index() as usize >> 1;
        self.game_state.dungeon.object_tracking
            .set_object_record(index, record);
        let next = self
            .game_state
            .dungeon
            .object_tracking
            .misc_object_index()
            .wrapping_add(2);
        self.game_state.dungeon.object_tracking
            .set_misc_object_index(next);
        let load_ptr = self.game_state.dungeon.room_load.load_ptr_offset();
        self.game_state.dungeon.object_tracking
            .set_object_data_pos(index, load_ptr);
        let tilemap_pos = (dsto * 2) | self.game_state.dungeon.room_plane_tilemap_bit();
        let below = [
            self.tile_word(src_below, 0),
            self.tile_word(src_below, 1),
            self.tile_word(src_below, 2),
            self.tile_word(src_below, 3),
        ];
        self.game_state.dungeon.object_tracking
            .set_object_tilemap_pos(index, tilemap_pos);
        self.game_state.dungeon.room_items
            .set_replacement_tilemap_quad(index, below);
        self.room_draw_2x2_tiles(src, dsto);
    }

    /// ROM: `RoomDraw_BombableFloor`
    pub(super) fn room_draw_bombable_floor(&mut self, dsto: u16) {
        if self.game_state.world.location.dungeon_room() == 101
            && self.game_state.dungeon.savegame_state.savegame_state_bits() & 0x1000 != 0
        {
            self.game_state.dungeon.room_load.set_draw_width_indicator(0);
            self.game_state.dungeon.room_load.set_draw_height_indicator(0);
            self.object_hole(0x05aa, dsto, 0, 0);
            return;
        }

        let src = 0x0220;
        let src_below = 0x05ba;
        self.object_bombable_floor_helper(
            ObjectRecord::bombable_floor_segment(0),
            src,
            src_below,
            dsto,
        );
        self.object_bombable_floor_helper(
            ObjectRecord::bombable_floor_segment(1),
            src + 8,
            src_below + 8,
            dsto + xy(2, 0) as u16,
        );
        self.object_bombable_floor_helper(
            ObjectRecord::bombable_floor_segment(2),
            src + 16,
            src_below + 16,
            dsto + xy(0, 2) as u16,
        );
        self.object_bombable_floor_helper(
            ObjectRecord::bombable_floor_segment(3),
            src + 24,
            src_below + 24,
            dsto + xy(2, 2) as u16,
        );
    }

    /// ROM: `RoomDraw_HammerPegSingle`
    pub(super) fn room_draw_hammer_peg_single(&mut self, src: usize, dsto: u16) {
        let index = self.game_state.dungeon.object_tracking.misc_object_index() as usize >> 1;
        let next = self
            .game_state
            .dungeon
            .object_tracking
            .misc_object_index()
            .wrapping_add(2);
        self.game_state.dungeon.object_tracking
            .set_misc_object_index(next);
        self.game_state.dungeon.object_tracking
            .set_object_record(index, ObjectRecord::HAMMER_PEG);
        let load_ptr = self.game_state.dungeon.room_load.load_ptr_offset();
        self.game_state.dungeon.object_tracking
            .set_object_data_pos(index, load_ptr);
        let plane = if self
            .game_state
            .dungeon
            .room_tilemaps
            .first_line_pointer_row0()
            != 0x4000
        {
            0
        } else {
            0x2000
        };
        self.game_state.dungeon.object_tracking
            .set_object_tilemap_pos(index, (dsto * 2) | plane);
        self.game_state.dungeon.room_items
            .set_replacement_tilemap_quad(index, [0x19d8, 0x19d9, 0x59d8, 0x59d9]);
        self.room_draw_2x2_tiles(src, dsto);
    }

    pub(super) fn draw_water_thing(&mut self, dsto: u16, src: usize) {
        for y in 0..4 {
            for x in 0..4 {
                self.room_write_current(
                    dsto + y * 64 + x,
                    self.tile_word(src, (y * 4 + x) as usize),
                );
            }
        }
    }

    pub(super) fn draw_water_thing_bg(&mut self, dsto: u16, src: usize) {
        self.draw_rows(DrawTarget::Layer(TileLayer::Bg1), src, dsto, 4, 4);
    }

    /// ROM: `RoomDraw_FortuneTellerRoom`
    pub(super) fn room_draw_fortune_teller_room(&mut self, dsto: u16) {
        let src_org = 0x202eusize;
        let mut src = src_org;
        let mut d = dsto;

        for _ in 0..6 {
            let tile0 = self.tile_word(src, 0);
            self.room_write_bg2(d + xy(1, 0) as u16, tile0);
            self.room_write_bg2(d + xy(2, 0) as u16, tile0);
            self.room_write_bg2(d + xy(1, 1) as u16, tile0);
            self.room_write_bg2(d + xy(2, 1) as u16, tile0);
            let tile1 = self.tile_word(src, 1);
            self.room_write_bg2(d + xy(1, 2) as u16, tile1);
            self.room_write_bg2(d + xy(2, 2) as u16, tile1 | 0x4000);
            d = d.wrapping_add(xy(2, 0) as u16);
        }
        d = d.wrapping_sub((xy(2, 0) * 6) as u16);

        for _ in 0..3 {
            let tile2 = self.tile_word(src, 2);
            for &off in &[xy(0, 3), xy(2, 3), xy(10, 3), xy(12, 3)] {
                self.room_write_bg2(d + off as u16, tile2);
            }
            for &off in &[xy(1, 3), xy(3, 3), xy(11, 3), xy(13, 3)] {
                self.room_write_bg2(d + off as u16, tile2 | 0x4000);
            }
            let tile5 = self.tile_word(src, 5);
            for &off in &[xy(4, 3), xy(6, 3), xy(8, 3)] {
                self.room_write_bg2(d + off as u16, tile5);
            }
            for &off in &[xy(5, 3), xy(7, 3), xy(9, 3)] {
                self.room_write_bg2(d + off as u16, tile5 | 0x4000);
            }
            src += 2;
            d = d.wrapping_add(xy(0, 1) as u16);
        }
        d = d.wrapping_sub((xy(0, 1) * 3) as u16);

        let tile5 = self.tile_word(src, 5);
        self.room_write_bg2(d + xy(0, 0) as u16, tile5);
        self.room_write_bg2(d + xy(0, 1) as u16, tile5);
        self.room_write_bg2(d + xy(13, 0) as u16, tile5 | 0x4000);
        self.room_write_bg2(d + xy(13, 1) as u16, tile5 | 0x4000);
        let tile6 = self.tile_word(src, 6);
        self.room_write_bg2(d + xy(0, 2) as u16, tile6);
        self.room_write_bg2(d + xy(13, 2) as u16, tile6 | 0x4000);

        src = src_org;
        for _ in 0..4 {
            let tile10 = self.tile_word(src, 10);
            self.room_write_bg2(d + xy(3, 10) as u16, tile10);
            self.room_write_bg2(d + xy(10, 10) as u16, tile10 ^ 0x4000);
            let tile14 = self.tile_word(src, 14);
            self.room_write_bg2(d + xy(4, 10) as u16, tile14);
            self.room_write_bg2(d + xy(9, 10) as u16, tile14 ^ 0x4000);
            let tile18 = self.tile_word(src, 18);
            self.room_write_bg2(d + xy(5, 10) as u16, tile18);
            self.room_write_bg2(d + xy(8, 10) as u16, tile18 ^ 0x4000);
            let tile22 = self.tile_word(src, 22);
            self.room_write_bg2(d + xy(6, 10) as u16, tile22);
            self.room_write_bg2(d + xy(7, 10) as u16, tile22 ^ 0x4000);
            src += 2;
            d = d.wrapping_add(xy(0, 1) as u16);
        }
    }

    /// ROM: `RoomDraw_PrisonCell`
    pub(super) fn room_draw_prison_cell(&mut self, dsto: u16) {
        let src = 0x1488;
        let dsto = dsto | self.game_state.dungeon.room_plane_offset();
        for i in 0..5 {
            let d = dsto + i;
            self.room_write_bg2(d + xy(2, 0) as u16, self.tile_word(src, 1));
            self.room_write_bg2(d + xy(9, 0) as u16, self.tile_word(src, 1));
            self.room_write_bg2(d + xy(2, 1) as u16, self.tile_word(src, 2));
            self.room_write_bg2(d + xy(9, 1) as u16, self.tile_word(src, 2) | 0x4000);
            self.room_write_bg2(d + xy(2, 2) as u16, self.tile_word(src, 4));
            self.room_write_bg2(d + xy(9, 2) as u16, self.tile_word(src, 4) | 0x4000);
            self.room_write_bg2(d + xy(2, 3) as u16, self.tile_word(src, 5));
            self.room_write_bg2(d + xy(9, 3) as u16, self.tile_word(src, 5) | 0x4000);
        }
        self.room_write_bg2(dsto, self.tile_word(src, 0));
        self.room_write_bg2(
            dsto + xy(15, 0) as u16,
            self.tile_word(src, 0) | 0x4000,
        );
        for offset in [xy(1, 0), xy(7, 0), xy(8, 0), xy(14, 0)] {
            self.room_write_bg2(dsto + offset as u16, self.tile_word(src, 1));
        }
        self.room_write_bg2(dsto + xy(1, 2) as u16, self.tile_word(src, 3));
        self.room_write_bg2(
            dsto + xy(14, 2) as u16,
            self.tile_word(src, 3) | 0x4000,
        );
    }

    /// ROM: `RoomDraw_CellLock`
    pub(super) fn room_draw_cell_lock(&mut self, dsto: u16) {
        let index = self.game_state.dungeon.room_items.advance_big_key_lock_count();
        if index < DUNGEON_CHEST_OPEN_MASKS.len()
            && self.game_state.dungeon.savegame_state.savegame_state_bits()
                & DUNGEON_CHEST_OPEN_MASKS[index]
                == 0
        {
            self.game_state.dungeon.room_items
                .set_chest_location(index, dsto * 2);
            self.room_draw_2x2_tiles(0x1494, dsto);
        } else if index < 6 {
            self.game_state.dungeon.room_items.clear_chest_location(index);
        }
    }

    /// ROM: `RoomDraw_LowerDoorStairsUp`
    pub(super) fn room_draw_lower_door_stairs_up(
        &mut self,
        mut src: usize,
        mut dsto: u16,
        from_upnorth: bool,
    ) {
        let stair_list = if from_upnorth {
            DungeonStairList::InterRoomUpNorthStraight
        } else {
            DungeonStairList::InterRoomDownNorthStraight
        };
        let plane = self.game_state.dungeon.room_plane_offset();
        let next = self
            .game_state.dungeon.stair_lists
            .append_interroom_staircase(stair_list, dsto | plane);
        if from_upnorth {
            self.game_state.dungeon.stair_lists.sync_stair_list_counts(
                &[
                    DungeonStairList::InterRoomUpNorthStraight,
                    DungeonStairList::InterRoomUpSouthStraight,
                    DungeonStairList::InterRoomSouthDown,
                    DungeonStairList::WallDownNorthSpiral,
                    DungeonStairList::WallDownNorthSpiralBg1,
                    DungeonStairList::InterRoomDownNorthStraight,
                    DungeonStairList::InterRoomDownSouthStraight,
                ],
                next,
            );
        } else {
            self.game_state.dungeon.stair_lists.sync_stair_list_counts(
                &[
                    DungeonStairList::InterRoomDownNorthStraight,
                    DungeonStairList::InterRoomDownSouthStraight,
                ],
                next,
            );
        }

        for _ in 0..4 {
            self.room_write_bg1(dsto, self.tile_word(src, 0));
            self.room_write_bg2(dsto, self.tile_word(src, 0));
            self.room_write_bg1(dsto + 64, self.tile_word(src, 1));
            self.room_write_bg1(dsto + 2 * 64, self.tile_word(src, 2));
            self.room_write_bg1(dsto + 3 * 64, self.tile_word(src, 3));
            src += 8;
            dsto = dsto.wrapping_add(1);
        }
        let priority = dsto.wrapping_sub(4).wrapping_sub(4 * 64);
        self.room_draw_lower_door_bg2_priority(priority);
    }

    /// ROM: `RoomDraw_LowerDoorStairsDown`
    pub(super) fn room_draw_lower_door_stairs_down(
        &mut self,
        mut src: usize,
        mut dsto: u16,
        from_upsouth: bool,
    ) {
        let stair_list = if from_upsouth {
            DungeonStairList::InterRoomUpSouthStraight
        } else {
            DungeonStairList::InterRoomDownSouthStraight
        };
        let plane = self.game_state.dungeon.room_plane_offset();
        let next = self
            .game_state.dungeon.stair_lists
            .append_interroom_staircase(stair_list, dsto | plane);
        if from_upsouth {
            self.game_state.dungeon.stair_lists.sync_stair_list_counts(
                &[
                    DungeonStairList::InterRoomUpSouthStraight,
                    DungeonStairList::InterRoomSouthDown,
                    DungeonStairList::WallDownNorthSpiral,
                    DungeonStairList::WallDownNorthSpiralBg1,
                    DungeonStairList::InterRoomDownNorthStraight,
                    DungeonStairList::InterRoomDownSouthStraight,
                ],
                next,
            );
        } else {
            self.game_state.dungeon.stair_lists
                .set_stair_list_count(DungeonStairList::InterRoomDownSouthStraight, next);
        }

        for _ in 0..4 {
            self.room_write_bg1(dsto, self.tile_word(src, 0));
            self.room_write_bg1(dsto + 64, self.tile_word(src, 1));
            self.room_write_bg1(dsto + 2 * 64, self.tile_word(src, 2));
            self.room_write_bg1(dsto + 3 * 64, self.tile_word(src, 3));
            self.room_write_bg2(dsto + 3 * 64, self.tile_word(src, 3));
            src += 8;
            dsto = dsto.wrapping_add(1);
        }
        let priority = dsto.wrapping_sub(4).wrapping_add(4 * 64);
        self.room_draw_lower_door_bg2_priority(priority);
    }

    /// ROM: `RoomDraw_LowerDoorBg2Priority`
    pub(super) fn room_draw_lower_door_bg2_priority(&mut self, dsto: u16) {
        for y in 0..4 {
            let pos = dsto + y * 64;
            let tile = self.room_read_bg2(pos) | 0x2000;
            self.room_write_bg2(pos, tile);
        }
    }

    /// ROM: `RoomDraw_Chest`
    pub(super) fn room_draw_chest(&mut self, dsto: u16) {
        if self.game_state.frame.main_module == 26 {
            return;
        }
        let index = self
            .game_state.dungeon.room_items
            .advance_chest_and_big_key_counts();
        if index >= DUNGEON_CHEST_OPEN_MASKS.len() {
            return;
        }
        let location = 2 * (dsto | self.game_state.dungeon.room_plane_offset());
        self.game_state.dungeon.room_items
            .set_chest_location(index, location);
        let tag_slot = self.game_state.dungeon.chest_tag_gate_slot();
        if self.game_state.dungeon.savegame_state.savegame_state_bits()
            & DUNGEON_CHEST_OPEN_MASKS[index]
            == 0
        {
            if let Some(slot) = tag_slot {
                if self.game_state.dungeon.savegame_state.savegame_state_bits()
                    & DUNGEON_CHEST_OPEN_MASKS[slot]
                    == 0
                {
                    return;
                }
                self.game_state.dungeon.header.clear_header_tag(slot);
            }
            self.room_draw_2x2_tiles(0x149c, dsto);
        } else {
            self.game_state.dungeon.room_items.clear_chest_location(index);
            if let Some(slot) = tag_slot {
                self.game_state.dungeon.header.clear_header_tag(slot);
            }
            self.room_draw_2x2_tiles(0x14a4, dsto);
        }
    }

    /// ROM: `RoomDraw_SinglePot`
    pub(super) fn room_draw_single_pot(&mut self, src: usize, dsto: u16) {
        let index = self.game_state.dungeon.object_tracking.misc_object_index() as usize >> 1;
        self.game_state.dungeon.object_tracking
            .set_misc_object_index(((index + 1) * 2) as u16);
        self.game_state.dungeon.object_tracking
            .set_object_record(index, ObjectRecord::POT);
        let load_ptr = self.game_state.dungeon.room_load.load_ptr_offset();
        self.game_state.dungeon.object_tracking
            .set_object_data_pos(index, load_ptr);
        let plane_bit = self.game_state.dungeon.room_plane_tilemap_bit();
        self.game_state.dungeon.object_tracking
            .set_object_tilemap_pos(index, (dsto * 2) | plane_bit);
        self.game_state.dungeon.room_items
            .set_replacement_tilemap_quad(index, [0x0d0e, 0x0d1e, 0x4d0e, 0x4d1e]);
        let src = if self.game_state.inventory.save_progress.dark_world_state() != 0 {
            0x0e92
        } else {
            src
        };
        self.room_draw_2x2_tiles(src, dsto);
    }

    /// ROM: `Object_Draw_4x2_BothBgs`
    pub(super) fn object_draw_4x2_both_bgs(&mut self, src: usize, dsto: u16) {
        self.draw_rows(DrawTarget::Both, src, dsto, 4, 2);
    }

    /// ROM: `RoomDraw_Chest_platform_row`
    pub(super) fn room_draw_chest_platform_row(&mut self, src: usize, dsto: u16, width: u16) {
        self.room_write_bg2(dsto, self.tile_word(src, 0));
        let left_fill = self.tile_word(src, 3);
        for x in 0..width {
            self.room_write_bg2(dsto + 1 + x, left_fill);
        }
        self.room_write_bg2(dsto + 1 + width, self.tile_word(src, 6));

        let middle_fill = self.tile_word(src, 9);
        for x in 0..4 {
            self.room_write_bg2(dsto + 2 + width + x, middle_fill);
        }
        self.room_write_bg2(dsto + 6 + width, self.tile_word(src, 12));

        let right_fill = self.tile_word(src, 15);
        for x in 0..width {
            self.room_write_bg2(dsto + 7 + width + x, right_fill);
        }
        self.room_write_bg2(dsto + 7 + width * 2, self.tile_word(src, 18));
    }

    /// ROM: `RoomDraw_4x4`
    pub(super) fn room_draw_4x4(&mut self, src: usize, dsto: u16) {
        self.room_data_draw_object_nx4(src, dsto, 4);
    }

    /// ROM: `Object_Draw8x8`
    pub(super) fn object_draw8x8(&mut self, src: usize, dsto: u16) {
        self.room_draw_4x4(src, dsto);
        self.room_draw_4x4(src + 32, dsto + 4);
        self.room_draw_4x4(src + 64, dsto + 4 * 64);
        self.room_draw_4x4(src + 96, dsto + 4 + 4 * 64);
    }

    /// ROM: `Object_Draw_3x2`
    pub(super) fn object_draw_3x2(&mut self, src: usize, dsto: u16) {
        self.draw_rows(DrawTarget::Current, src, dsto, 3, 2);
    }

    /// ROM: `RoomDraw_WaterHoldingObject`
    pub(super) fn room_draw_water_holding_object(&mut self, n: u16, src: usize, dsto: u16) {
        for y in 0..n {
            for x in 0..4 {
                self.room_write_current(
                    dsto + y * 64 + x,
                    self.tile_word(src, (y * 4 + x) as usize),
                );
            }
        }
    }

    /// ROM: `RoomDraw_SomeBigDecors`
    pub(super) fn room_draw_some_big_decors(&mut self, n: u16, src: usize, dsto: u16) {
        let mut dst = dsto | self.game_state.dungeon.room_plane_offset();
        for y in 0..8 {
            for x in 0..n {
                self.room_write_bg2(dst + x, self.tile_word(src, (y * n + x) as usize));
            }
            dst += 64;
        }
    }

    /// ROM: `RoomDraw_SingleLampCone`
    pub(super) fn room_draw_single_lamp_cone(&mut self, a: u16, y: usize) {
        self.draw_rows(DrawTarget::Layer(TileLayer::Bg1), y, a / 2, 12, 12);
    }

    /// ROM: `RoomDraw_AgahnimsWindows`
    pub(super) fn room_draw_agahnims_windows(&mut self, dsto: u16) {
        let mut d = dsto;
        let mut src = 0x1bf2;
        for _ in 0..6 {
            for x in [7, 13, 19] {
                for y in 0..4 {
                    self.room_write_bg2(d + xy(x, 4 + y) as u16, self.tile_word(src, y));
                }
            }
            src += 8;
            d += 1;
        }
        d -= 6;

        src = 0x1c22;
        for _ in 0..5 {
            let tile = self.tile_word(src, 0);
            for (x, y) in [(2, 10), (3, 9), (4, 8), (5, 7), (6, 6), (7, 5), (8, 4)] {
                self.room_write_bg2(d + xy(x, y) as u16, tile);
            }
            for (x, y) in [
                (23, 4),
                (24, 5),
                (25, 6),
                (26, 7),
                (27, 8),
                (28, 9),
                (29, 10),
            ] {
                self.room_write_bg2(d + xy(x, y) as u16, tile | 0x4000);
            }
            src += 2;
            d += 64;
        }
        d -= 64 * 5;

        src = 0x1c2c;
        for _ in 0..6 {
            for k in 0..4 {
                let tile = self.tile_word(src, k);
                for y in [11, 17, 23] {
                    self.room_write_bg2(d + xy(2 + k, y) as u16, tile);
                    self.room_write_bg2(d + xy(29 - k, y) as u16, tile | 0x4000);
                }
            }
            src += 8;
            d += 64;
        }
        d -= 64 * 6;

        src = 0x1c5c;
        for _ in 0..6 {
            let top = self.tile_word(src, 0);
            let bottom = self.tile_word(src, 6);
            self.room_write_bg2(d + xy(12, 9) as u16, top);
            self.room_write_bg2(d + xy(18, 9) as u16, top);
            self.room_write_bg2(d + xy(12, 10) as u16, bottom);
            self.room_write_bg2(d + xy(18, 10) as u16, bottom);
            src += 2;
            d += 1;
        }
        d -= 6;

        src = 0x1c74;
        for _ in 0..6 {
            self.room_write_bg2(d + xy(7, 14) as u16, self.tile_word(src, 0));
            self.room_write_bg2(d + xy(7, 20) as u16, self.tile_word(src, 0));
            self.room_write_bg2(d + xy(8, 14) as u16, self.tile_word(src, 1));
            self.room_write_bg2(d + xy(8, 20) as u16, self.tile_word(src, 1));
            src += 4;
            d += 64;
        }
        d -= 64 * 6;

        src = 0x1c8c;
        for _ in 0..5 {
            for y in 0..5 {
                self.room_write_bg2(d + xy(7, 9 + y) as u16, self.tile_word(src, y));
            }
            src += 10;
            d += 1;
        }
        d -= 5;

        for _ in 0..4 {
            let pos0 = d + xy(14, 28) as u16;
            let pos1 = d + xy(14, 29) as u16;
            let tile0 = self.room_read_bg2(pos0) | 0x2000;
            let tile1 = self.room_read_bg2(pos1) | 0x2000;
            self.room_write_bg2(pos0, tile0);
            self.room_write_bg2(pos1, tile1);
            d += 1;
        }
    }

    /// ROM: `RoomDraw_AgahnimAltar`
    pub(super) fn room_draw_agahnim_altar(&mut self, dsto: u16) {
        for y in 0..14 {
            let row = dsto + y * 64;
            let src = 0x1b4a + y as usize * 2;
            let tile0 = self.tile_word(src, 0);
            self.room_write_bg2(row, tile0);
            self.room_write_bg2(row + 13, tile0 | 0x4000);

            let tile1 = self.tile_word(src, 14);
            self.room_write_bg2(row + 1, tile1);
            self.room_write_bg2(row + 2, tile1);
            self.room_write_bg2(row + 11, tile1 ^ 0x4000);
            self.room_write_bg2(row + 12, tile1 ^ 0x4000);

            for x in 3..=6 {
                let tile = self.tile_word(src, (x - 1) * 14);
                self.room_write_bg2(row + x as u16, tile);
                self.room_write_bg2(row + (13 - x) as u16, tile ^ 0x4000);
            }
        }
    }

    /// ROM: `RoomDraw_A_Many32x32Blocks`
    pub(super) fn draw_floor_blocks(&mut self, count: u16, src: usize, mut dst: u16) {
        for _ in 0..count {
            self.draw_rows(DrawTarget::Current, src, dst, 4, 2);
            self.draw_rows(DrawTarget::Current, src, dst.wrapping_add(128), 4, 2);
            dst = dst.wrapping_add(4);
        }
    }

    /// ROM: `RoomData_DrawObject_nx4`
    pub(super) fn room_data_draw_object_nx4(&mut self, src: usize, dsto: u16, columns: u16) {
        self.draw_columns(DrawTarget::Current, src, dsto, columns, 4);
    }

    /// ROM: `RoomDraw_Object_Nx4_Bg2`
    pub(super) fn room_draw_object_nx4_bg2(&mut self, n: u16, src: usize, dsto: u16) {
        self.draw_columns(DrawTarget::Layer(TileLayer::Bg2), src, dsto, n, 4);
    }

    /// ROM: `RoomData_DrawObject_nx4_both_bgs`
    pub(super) fn room_data_draw_object_nx4_both_bgs(&mut self, src: usize, dsto: u16, columns: u16) {
        self.draw_columns(DrawTarget::Both, src, dsto, columns, 4);
    }

    pub(super) fn room_draw_2x2_tiles(&mut self, src: usize, dsto: u16) {
        self.draw_columns(DrawTarget::Current, src, dsto, 2, 2);
    }

    pub(super) fn draw_big_gray_segment(
        &mut self,
        record: ObjectRecord,
        src: usize,
        dsto: u16,
    ) {
        let index = self.game_state.dungeon.object_tracking.misc_object_index() as usize >> 1;
        self.game_state.dungeon.object_tracking
            .set_object_record(index, record);
        let next = self
            .game_state
            .dungeon
            .object_tracking
            .misc_object_index()
            .wrapping_add(2);
        self.game_state.dungeon.object_tracking
            .set_misc_object_index(next);
        let load_ptr = self.game_state.dungeon.room_load.load_ptr_offset();
        self.game_state.dungeon.object_tracking
            .set_object_data_pos(index, load_ptr);
        let plane = if self
            .game_state
            .dungeon
            .room_tilemaps
            .first_line_pointer_row0()
            != 0x4000
        {
            0
        } else {
            0x2000
        };
        self.game_state.dungeon.object_tracking
            .set_object_tilemap_pos(index, dsto.wrapping_mul(2) | plane);
        let ul = self.room_read_current(dsto);
        let ll = self.room_read_current(dsto + 64);
        let ur = self.room_read_current(dsto + 1);
        let lr = self.room_read_current(dsto + 65);
        self.game_state.dungeon.room_items
            .set_replacement_tilemap_quad(index, [ul, ll, ur, lr]);
        self.room_draw_2x2_tiles(src, dsto);
    }

    /// ROM: `DrawObjects_PushableBlock`
    pub(super) fn draw_objects_pushable_block(&mut self, dsto_x2: u16, slot: u16) {
        let x = self.game_state.dungeon.object_tracking.misc_object_index() as usize >> 1;
        let next = self
            .game_state
            .dungeon
            .object_tracking
            .misc_object_index()
            .wrapping_add(2);
        self.game_state.dungeon.object_tracking
            .set_misc_object_index(next);
        self.game_state.dungeon.object_tracking
            .set_object_record(x, ObjectRecord::IDLE_PUSH_BLOCK);
        self.game_state.dungeon.object_tracking
            .set_object_data_pos(x, slot);
        self.game_state.dungeon.object_tracking
            .set_object_tilemap_pos(x, dsto_x2);
        let dsto = (dsto_x2 >> 1) & 0x1fff;
        let ul = self.room_read_current(dsto);
        let ll = self.room_read_current(dsto + 64);
        let ur = self.room_read_current(dsto + 1);
        let lr = self.room_read_current(dsto + 65);
        self.game_state.dungeon.room_items
            .set_replacement_tilemap_quad(x, [ul, ll, ur, lr]);
        self.room_draw_2x2_tiles(0x0e52, dsto);
    }

    /// ROM: `DrawObjects_LightableTorch`
    pub(super) fn draw_objects_lightable_torch(&mut self, dsto_x2: u16, slot: u16) {
        let x = self.game_state.dungeon.torch.torch_index() as usize >> 1;
        let next = self.game_state.dungeon.torch.torch_index().wrapping_add(2);
        self.dungeon_torch_mut().set_torch_index(next);
        self.game_state.dungeon.object_tracking
            .set_object_tilemap_pos(x, dsto_x2);
        self.game_state.dungeon.object_tracking
            .set_object_data_pos(x, slot);
        let mut src_img = 0x0ec2;
        let dsto = (dsto_x2 >> 1) & 0x1fff;
        if dsto_x2 & 0x8000 != 0 {
            src_img = 0x0eca;
            if self.game_state.dungeon.torch.lit_torches() < 3 {
                self.dungeon_torch_mut().increment_lit_torches();
            }
        }
        self.room_draw_2x2_tiles(src_img, dsto);
    }

    #[track_caller]
    /// ROM: `Object_Fill_Nx1`
    pub(super) fn object_fill_nx1(&mut self, count: u16, src: usize, dsto: u16) {
        let tile = self.tile_word(src, 0);
        for i in 0..count {
            self.room_write_current(dsto + i, tile);
        }
    }

    /// $01:8E6D/$8E9B/$8EAF JSR $B2CE, M16/X16.
    pub(super) fn room_object_fill_row_width(&mut self, count: u16, src: usize, dsto: u16) {
        self.room_object_fill_row_body(count, src, dsto);
    }

    /// $01:8E85 JSR $B2D0, M16/X16: count arrives in A, not $B2.
    pub(super) fn room_object_fill_row_a(&mut self, count: u16, src: usize, dsto: u16) {
        self.room_object_fill_row_body(count, src, dsto);
    }

    /// $01:8F03/$8F81 JSR $B2CA, M16/X16: advance X/Y before the shared fill.
    /// Native callers supply the already advanced source/destination.
    pub(super) fn room_object_fill_row_advance(&mut self, count: u16, src: usize, dsto: u16) {
        self.room_object_fill_row_body(count, src, dsto);
    }

    fn room_object_fill_row_body(&mut self, count: u16, src: usize, dsto: u16) {
        let tile = self.tile_word(src, 0);
        for i in 0..count {
            self.room_write_current(dsto + i, tile);

        }

    }

    /// ROM: `Object_Hole`
    pub(super) fn object_hole(&mut self, src: usize, dsto: u16, width: u8, height: u8) {
        // $01:8200 subtype-1 table word $8348 selects $8DDC, M16/X16.
        // Price the complete square/edge builder, excluding real size/fill JSRs.

        self.game_state.dungeon.room_load.set_draw_width_indicator(width);
        self.game_state.dungeon.room_load
            .set_draw_height_indicator(height);
        self.game_state.dungeon.object_size_ato_aplus15(4);
        let width = self.game_state.dungeon.room_load.draw_width_indicator() as u16;
        for y in 0..width {
            self.room_object_fill_row_width(width, src, dsto + y * 64);

        }

        let edge_src = 0x063c;
        for row in 0..2u16 {
            let dst = dsto + if row == 0 { 0 } else { (width - 1) * 64 };
            let src = edge_src + usize::from(row) * 6;
            self.room_write_current(dst, self.tile_word(src, 0));
            for i in 0..width - 2 {
                self.room_write_current(dst + i + 1, self.tile_word(src, 1));

            }

            self.room_write_current(dst + width - 1, self.tile_word(src, 2));

        }

        // Source $8E4B..8E64 traverses each complete vertical edge in turn.
        for side in 0..2u16 {
            for y in 1..width - 1 {
                self.room_write_current(dsto + side * (width - 1) + y * 64,
                    self.tile_word(0x0648, usize::from(side)));

            }

        }

    }

    #[track_caller]
    pub(super) fn room_fill_rect(&mut self, dsto: u16, width: u16, height: u16, tile: u16) {
        for y in 0..height {
            for x in 0..width {
                self.room_write_current(dsto + x + y * 64, tile);
            }
        }
    }

    #[track_caller]
    pub(super) fn room_write_current(&mut self, dsto: u16, tile: u16) {
        self.room_write_bg(
            self.game_state
                .dungeon
                .room_tilemaps
                .first_line_pointer_row0() as usize,
            dsto,
            tile,
        );
    }

    pub(super) fn room_read_current(&self, dsto: u16) -> u16 {
        let base = self
            .game_state
            .dungeon
            .room_tilemaps
            .first_line_pointer_row0() as usize;
        self.game_state
            .dungeon
            .room_tilemaps
            .room_tilemap_word(base, dsto)
    }

    // Room drawers can address graphics scratch past the end of BG1. Direct
    // tilemap operations instead stop at the end of the two maps.
    fn read_layer_tile(&self, layer: TileLayer, dst: u16) -> u16 {
        let index = usize::from(dst);
        match layer.position(index) {
            Some(pos) => self.game_state.dungeon.room_tilemaps.tile(pos),
            None => read_word_from_slice(&self.ram, layer.base() + 2 * index),
        }
    }

    fn write_layer_tile(&mut self, layer: TileLayer, dst: u16, tile: u16) {
        let index = usize::from(dst);
        if let Some(pos) = layer.position(index) {
            self.dungeon_room_tilemaps_mut().set_tile(pos, tile);
        } else {
            GraphicsDecompressionScratch::copy_to_buffer(
                &mut self.ram, layer.base() + 2 * index, &tile.to_le_bytes(),
            );
        }
    }

    pub(super) fn room_read_bg1(&self, dsto: u16) -> u16 {
        self.read_layer_tile(TileLayer::Bg1, dsto)
    }

    pub(super) fn room_read_bg2(&self, dsto: u16) -> u16 {
        self.read_layer_tile(TileLayer::Bg2, dsto)
    }

    fn room_write_bg(&mut self, base: usize, dsto: u16, tile: u16) {
        if let Some(layer) = TileLayer::from_base(base) {
            self.write_layer_tile(layer, dsto, tile);
        } else {
            self.dungeon_room_tilemaps_mut().set_room_tilemap_word(base, dsto, tile);
        }
    }

    pub(super) fn room_write_bg1(&mut self, dsto: u16, tile: u16) {
        self.write_layer_tile(TileLayer::Bg1, dsto, tile);
    }

    pub(super) fn room_write_bg2(&mut self, dsto: u16, tile: u16) {
        self.write_layer_tile(TileLayer::Bg2, dsto, tile);
    }

    pub(in crate::zelda_rtl) fn tile_word(&self, src: usize, index: usize) -> u16 {
        read_word_from_slice(
            self.asset_raw(69)
                .expect("missing predefined dungeon tile asset"),
            src + index * 2,
        )
    }

    /// ROM: `RoomDraw_FloorChunks`
    pub(super) fn room_draw_floor_chunks(&mut self, base: usize, src_offset: usize) {
        let Some(data) = self.asset_raw(69) else { return };
        let pattern = std::array::from_fn(|i| read_word_from_slice(data, src_offset + i * 2));
        for &quadrant in &DUNGEON_QUADRANT_OFFSETS {
            for row in 0..8 {
                let dst = quadrant + xy(0, row * 4) * 2;
                self.dungeon_update().room_draw_many_32x32_blocks(base, &pattern, dst);
            }
        }
    }

    /// ROM: `Dungeon_DrawRoomOverlay`
    pub(super) fn dungeon_draw_room_overlay(&mut self, src: &[u8]) {
        let mut offset = usize::from(self.game_state.dungeon.room_load.load_ptr_offset());
        loop {
            self.game_state.dungeon.room_load
                .set_draw_width_indicator_word(0);
            self.game_state.dungeon.room_load
                .set_draw_height_indicator_word(0);
            let marker = src[offset] as u16 | ((src[offset + 1] as u16) << 8);
            if marker == 0xffff {
                break;
            }

            self.dungeon_draw_overlay_one(&src[offset..]);
            offset += 3;
            self.game_state.dungeon.room_load.set_load_ptr_offset(offset as u16);

        }
    }

    fn dungeon_draw_overlay_one(&mut self, src: &[u8]) {
        let p = (src[0] as u16 >> 2) | ((src[1] as u16 >> 2) << 6);
        let kind = src[2];
        if kind == 0xa4 {
            let mid = self.tile_word(0x05aa, 0);
            let top = self.tile_word(0x063c, 1);
            let bottom = self.tile_word(0x0642, 1);
            for x in 0..4u16 {
                self.dungeon_room_tilemaps_mut()
                    .set_bg2_tile((p + x) as usize, top);
                self.dungeon_room_tilemaps_mut()
                    .set_bg2_tile((p + x + 64) as usize, mid);
                self.dungeon_room_tilemaps_mut()
                    .set_bg2_tile((p + x + 128) as usize, mid);
                self.dungeon_room_tilemaps_mut()
                    .set_bg2_tile((p + x + 192) as usize, bottom);
            }
        } else {
            let floor = self
                .game_state
                .dungeon
                .room_parser
                .floor_2_filler_tile_source() as u16 as usize;
            for y in 0..4u16 {
                for x in 0..4u16 {
                    let idx = match (x & 1, y & 1) {
                        (0, 0) => 0,
                        (1, 0) => 1,
                        (0, 1) => 4,
                        _ => 5,
                    };
                    let tile = self.tile_word(floor, idx);
                    self.room_write_bg2(p + x + y * 64, tile);
                }
            }
        }
    }

}

impl crate::game_state::DungeonState {
    /// ROM: `Object_SizeAtoAplus15`
    pub(super) fn object_size_ato_aplus15(&mut self, a: u8) {
        let draw_width = (self.room_load.draw_width_indicator() << 2
            | self.room_load.draw_height_indicator())
        .wrapping_add(a);
        self.room_load.set_draw_width_indicator(draw_width);
        self.room_load.set_draw_height_indicator(0);
    }

    pub(super) fn chest_tag_gate_slot(&self) -> Option<usize> {
        for slot in 0..2 {
            let tag = self.header.header_tag(slot);
            if tag == 0x27 || tag == 0x3c || tag == 0x3e || (0x29..0x33).contains(&tag) {
                return Some(slot);
            }
        }
        None
    }
}

impl crate::zelda_rtl::DungeonUpdate<'_> {
    /// ROM: `MovingWall_FillReplacementBuffer`
    pub(super) fn moving_wall_fill_replacement_buffer(&mut self, dsto: u16) {
        self.dungeon_room_effects_mut()
            .fill_moving_wall_replacement_buffer(0x01ec);
        let value = (dsto & 0x001f) | if dsto & 0x0020 != 0 { 0x0400 } else { 0 } | 0x1000;
        self.dungeon_room_effects_mut()
            .set_moving_wall_write_point(value);
    }

    pub(super) fn room_draw_many_32x32_blocks(
        &mut self,
        base: usize,
        pattern: &[u16; 8],
        dst: usize,
    ) {
        // Eight adjacent 4x4 blocks, each repeating the same two source rows.
        let tiles = (0..8).flat_map(|block| {
            (0..16).map(move |tile| {
                let offset = dst + xy(block * 4 + tile % 4, tile / 4) * 2;
                (offset, pattern[tile % 8])
            })
        });
        self.dungeon_room_tilemaps_mut().set_room_tilemap_words(base, tiles);
    }

    /// ROM: `Dungeon_DrawRoomOverlay_Apply`
    pub(super) fn dungeon_draw_room_overlay_apply(&mut self, mut p: usize) {
        for _row in 0..4 {
            for i in 0..4 {
                let t = self.state.room_tilemaps.bg2_tile(p + i) & 0x03fe;

                let attr = if t == 0x00ee || t == 0x00fe {
                    NativeTile::GROUND
                } else {
                    NativeTile::PIT
                };
                self.dungeon_bg2_attributes_mut().set_bg2_tile(p + i, attr);
            }

            p += 64;
        }
    }
}

#[test]
fn floor_blocks_repeat_two_rows_and_preserve_neighboring_tiles() {
    use crate::game_state::constants::{DUNG_BG1, DUNG_BG2};
    let mut game = ZeldaState::new();
    let source = [1, 2, 3, 4, 5, 6, 7, 8];
    for base in [DUNG_BG1, DUNG_BG2] {
        let mut expected = game.wram_image().into_owned();
        for y in 0..4 {
            for x in 0..32 {
                let pos = base + 2 * xy(x + 1, y);
                let tile = 1 + (y % 2) * 4 + x % 4;
                expected[pos..pos + 2].copy_from_slice(&(tile as u16).to_le_bytes());
            }
        }
        game.dungeon_update().room_draw_many_32x32_blocks(base, &source, 2);
        assert!(game.wram_image().as_ref() == expected.as_slice());
    }
}
