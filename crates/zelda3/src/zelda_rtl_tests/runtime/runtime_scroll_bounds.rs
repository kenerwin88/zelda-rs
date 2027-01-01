use super::*;

#[test]
fn ppu_side_space_reads_the_room_bounds_owner() {
    let mut state = ZeldaState::new();
    state.set_main_module(9);
    state.set_submodule(0);
    state.set_indoor_flag(0);
    state.ppu_scroll_copy_mut().set_bg2_h_copy2(0x0210);
    state.ppu_scroll_copy_mut().set_bg2_v_copy2(0x0420);
    state
        .room_bounds_mut()
        .set_packed_bounds(0x0400, 0x0428, 0x0200, 0x0218);
    state.configure_ppu_side_space();
    assert_eq!(state.ppu.extra_left_cur, 0x10);
    assert_eq!(state.ppu.extra_right_cur, 0x08);
    assert_eq!(state.ppu.extra_bottom_cur, 0x08);
}

#[test]
fn room_bounds_ignore_stale_backing_across_refresh_bus_access_and_hdma() {
    use crate::game_state::constants::ROOM_BOUNDS;

    let mut state = ZeldaState::new();
    let range = ROOM_BOUNDS..ROOM_BOUNDS + 16;
    let mut image = state.wram_image().into_owned();
    image[range.clone()].copy_from_slice(&[
        0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88,
        0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff, 0x10,
    ]);
    state.import_wram_image(&image);
    state.ram[range.clone()].fill(0xed);
    state.sync_native_game_state_from_ram();
    assert_eq!(state.game_state.world.room_bounds.packed_top(), 0x2211);
    assert_eq!(state.game_state.world.room_bounds.x_bound(3), 0x10ff);

    state.room_bounds_mut().set_y_bound(1, 0x1234);
    state.write_wram_byte(ROOM_BOUNDS + 3, 0x56);
    state.write_wram_word(ROOM_BOUNDS + 7, 0xabcd);
    image[ROOM_BOUNDS + 2..ROOM_BOUNDS + 4].copy_from_slice(&[0x34, 0x56]);
    image[ROOM_BOUNDS + 7..ROOM_BOUNDS + 9].copy_from_slice(&[0xcd, 0xab]);
    for address in range.clone() {
        assert_eq!(state.read_wram_byte(address), image[address]);
        assert_eq!(state.ram[address], 0xed);
    }
    for address in (ROOM_BOUNDS..ROOM_BOUNDS + 8).step_by(2) {
        assert_eq!(state.simple_hdma_get_ptr(address as u32).unwrap(), image[address..address + 2]);
    }
    let neighbors = ROOM_BOUNDS - 1..ROOM_BOUNDS + 17;
    assert_eq!(state.wram_image()[neighbors.clone()], image[neighbors]);
    state.flush_direct_native_states_to_ram();
    assert_eq!(state.ram[range.clone()], image[range]);
}
