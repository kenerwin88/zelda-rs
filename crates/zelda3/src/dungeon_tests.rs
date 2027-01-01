use super::*;

#[test]
fn draw_completely_open_door_uses_inter_room_upnorth_count_before_wall_spirals() {
    let mut state = ZeldaState::new();
    let pos = 0x011eusize;

    state.dungeon_bg2_attributes_mut().fill_bg2_attr_range(
        pos + xy(1, 0),
        xy(1, 3) - xy(1, 0) + 2,
        0xf0,
    );
    state
        .game_state.dungeon.stair_lists
        .set_inter_staircase_pos(0, pos as u16);

    state
        .game_state.dungeon.stair_lists
        .set_stair_list_count(DungeonStairList::InterRoomUpNorth, 0);
    state.game_state.dungeon.stair_lists.sync_stair_list_counts(
        &[
            DungeonStairList::WallUpNorthSpiral,
            DungeonStairList::WallUpNorthSpiralBg1,
            DungeonStairList::InterRoomUpNorthStraight,
            DungeonStairList::InterRoomUpSouthStraight,
            DungeonStairList::InterRoomSouthDown,
            DungeonStairList::WallDownNorthSpiral,
            DungeonStairList::WallDownNorthSpiralBg1,
            DungeonStairList::InterPseudoUpNorth,
        ],
        2,
    );

    state.dungeon_update().draw_completely_open_door();

    assert_eq!(
        state
            .game_state
            .dungeon
            .bg2_attributes
            .bg2_attr_slice(pos + xy(1, 0), 2),
        &[0x5e, 0x5e]
    );
    assert_eq!(
        state
            .game_state
            .dungeon
            .bg2_attributes
            .bg2_attr_slice(pos + xy(1, 1), 2),
        &[0x30, 0x30]
    );
    assert_eq!(
        state
            .game_state
            .dungeon
            .bg2_attributes
            .bg2_attr_slice(pos + xy(1, 2), 2),
        &[0x00, 0x00]
    );
    assert_eq!(
        state
            .game_state
            .dungeon
            .bg2_attributes
            .bg2_attr_slice(pos + xy(1, 3), 2),
        &[0x00, 0x00]
    );
}

#[test]
fn room_draw_all_objects_clears_width_height_before_terminator() {
    let mut state = ZeldaState::new();
    state
        .game_state.dungeon.room_load
        .set_draw_dimensions_words(0x4000, 0x2000);
    write_le_u16(&mut state.ram, DUNG_LOAD_PTR_OFFS, 0);

    state.room_data_draw_objects_from(&[0xff, 0xff]);

    assert_eq!(
        state
            .game_state
            .dungeon
            .room_load
            .draw_width_indicator_word(),
        0
    );
    assert_eq!(
        state
            .game_state
            .dungeon
            .room_load
            .draw_height_indicator_word(),
        0
    );
}

#[test]
fn dungeon_load_room_resets_floor_velocity_words() {
    let mut state = ZeldaState::new();
    state.game_state.dungeon.moving_floor.set_floor_y_velocity(0x0002);
    state.game_state.dungeon.moving_floor.set_floor_x_velocity(0x0001);

    state.dungeon_load_room_reset_floor_velocity();

    assert_eq!(read_le_u16(&state.wram_image(), DUNG_FLOOR_Y_VEL_DUNGEON), 0);
    assert_eq!(read_le_u16(&state.wram_image(), DUNG_FLOOR_X_VEL), 0);
}

#[test]
fn room_tiles_cross_layers_before_reaching_graphics_scratch() {
    use crate::game_state::constants::{BG_DECOMP_BUFFER_LOAD_GFX, DUNG_BG1, DUNG_BG2};
    let mut game = ZeldaState::new();
    game.room_write_bg2(0xfff, 0x1111);
    game.room_write_bg2(0x1000, 0x2222);
    game.room_write_bg2(0x1fff, 0x3333);
    game.room_write_bg2(0x2000, 0x4444);
    assert_eq!(game.room_read_bg1(0), 0x2222);
    assert_eq!(game.room_read_bg1(0xfff), 0x3333);
    assert_eq!(game.room_read_bg1(0x1000), 0x4444);
    game.room_write_bg1(0x1000, 0x5555);
    assert_eq!(game.room_read_bg2(0x2000), 0x5555);
    // A bounded map update must never write into graphics scratch.
    game.dungeon_room_tilemaps_mut()
        .set_bg2_tile(0x2000, 0xffff);
    for (addr, word) in [
        (DUNG_BG2 + 0x1ffe, 0x1111),
        (DUNG_BG1, 0x2222),
        (DUNG_BG1 + 0x1ffe, 0x3333),
        (BG_DECOMP_BUFFER_LOAD_GFX, 0x5555),
    ] {
        assert_eq!(read_word_from_slice(&game.ram, addr), word);
    }
}

#[test]
fn tile_updates_leave_unrelated_backing_and_line_pointer_scratch_intact() {
    use crate::game_state::constants::{DUNGEON_WORK_R16, DUNG_BG1, DUNG_BG2};
    let mut game = ZeldaState::new();
    game.ram[DUNGEON_WORK_R16..DUNGEON_WORK_R16 + 4].fill(0xab);
    game.ram[DUNG_BG1..DUNG_BG1 + 8].fill(0xcd);
    let mut expected = game.ram.clone();
    for i in [0, 1, 64, 65] {
        let offset = DUNG_BG2 + 2 * i;
        expected[offset..offset + 2].copy_from_slice(&0x1234u16.to_le_bytes());
    }
    game.dungeon_room_tilemaps_mut()
        .fill_rect(TileLayer::Bg2, 0, 2, 2, 0x1234);
    assert!(game.ram == expected);
    game.dungeon_room_tilemaps_mut()
        .copy_bg1_draw_line_offsets();
    assert_eq!(&game.ram[DUNG_BG1..DUNG_BG1 + 8], &[0xcd; 8]);
}

#[test]
fn unaligned_line_pointer_writes_refresh_both_neighboring_tiles() {
    use crate::game_state::constants::DUNG_BG2;
    let mut game = ZeldaState::new();
    game.room_write_bg2(0, 0x1111);
    game.room_write_bg2(1, 0x2222);
    game.dungeon_room_tilemaps_mut()
        .set_room_tilemap_word(DUNG_BG2 + 1, 0, 0xabcd);
    assert_eq!(game.room_read_bg2(0), 0xcd11);
    assert_eq!(game.room_read_bg2(1), 0x22ab);
}
