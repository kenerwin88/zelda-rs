//! ZeldaState runtime tests — items.
//! Split mechanically from the hub file; bodies unchanged.

use super::*;




#[test]
fn item_receipt_places_chest_item_with_c_offsets() {
    let mut state = ZeldaState::new();
    state.ram[ITEM_RECEIPT_METHOD] = 1;
    state
        .game_state.dungeon.room_load
        .set_loading_bg_offsets(0x1200, 0x3400);

    set_link_test_byte(&mut state, LINK_RECEIVEITEM_INDEX, 0);
    state.ancilla_add_item_receipt(0x22, 4, 0x0182);

    assert_eq!(state.read_wram_byte(ANCILLA_X_LO + 4), 0x0c);
    assert_eq!(state.read_wram_byte(ANCILLA_X_HI + 4), 0x12);
    assert_eq!(state.read_wram_byte(ANCILLA_Y_LO + 4), 0x13);
    assert_eq!(state.read_wram_byte(ANCILLA_Y_HI + 4), 0x34);
}

#[test]
fn receive_item_enters_hold_item_state_for_normal_receipts() {
    let mut state = ZeldaState::new();
    state.ram[ITEM_RECEIPT_METHOD] = 0;
    state.follower_link_state_mut().set_auxiliary_state(1);
    state.follower_link_state_mut().set_incapacitated_timer(7);
    state.ram[COUNTDOWN_FOR_BLINK] = 8;
    state.follower_link_state_mut().set_state_bits(0xff);
    state.follower_link_state_mut().set_button_mask_b_y(0xff);
    state
        .follower_link_state_mut()
        .set_y_button_action_flags(0xff);
    state.follower_link_state_mut().set_button_b_frames(0xff);
    state.follower_link_state_mut().set_speed_setting(0xff);
    set_link_test_byte(&mut state, LINK_CANT_CHANGE_DIRECTION, 0xff);
    state.follower_link_state_mut().set_item_in_hand(0xff);
    state.follower_link_state_mut().set_position_mode(0xff);
    state.ram[PLAYER_HANDLER_TIMER] = 0xff;
    set_link_test_byte(&mut state, LINK_DISABLE_SPRITE_DAMAGE, 0);

    state.link_receive_item(0x20, 0);

    assert_eq!(state.game_state.player.follower_link.auxiliary_state(), 0);
    assert_eq!(
        state.game_state.player.follower_link.incapacitated_timer(),
        0
    );
    assert_eq!(state.read_wram_byte(COUNTDOWN_FOR_BLINK), 0);
    assert_eq!(link_test_byte(&state, LINK_RECEIVEITEM_INDEX), 0x20);
    assert_eq!(link_test_byte(&state, LINK_ITEM_HOLDING_TIMER), 0x60);
    assert_eq!(state.game_state.player.follower_link.state_bits(), 0);
    assert_eq!(state.game_state.player.follower_link.button_mask_b_y(), 0);
    assert_eq!(
        state
            .game_state
            .player
            .follower_link
            .y_button_action_flags(),
        0
    );
    assert_eq!(state.game_state.player.follower_link.button_b_frames(), 0);
    assert_eq!(state.game_state.player.follower_link.speed_setting(), 0);
    assert_eq!(link_test_byte(&state, LINK_CANT_CHANGE_DIRECTION), 0);
    assert_eq!(state.game_state.player.follower_link.item_in_hand(), 0);
    assert_eq!(state.game_state.player.follower_link.position_mode(), 0);
    assert_eq!(state.read_wram_byte(PLAYER_HANDLER_TIMER), 0);
    assert_eq!(state.game_state.player.follower_link.handler_state(), 21);
    assert_eq!(link_test_byte(&state, LINK_POSE_FOR_ITEM), 2);
    assert_eq!(link_test_byte(&state, LINK_DISABLE_SPRITE_DAMAGE), 1);
}

#[test]
fn bottled_item_receipt_fills_first_open_bottle() {
    let mut state = ZeldaState::new();
    state.game_state.inventory.items.set_bottle(0, 2);
    state.game_state.inventory.items.set_bottle(1, 4);

    state
        .game_state
        .inventory
        .item_receipt_give_bottled_item(0x2f);

    assert_eq!(link_test_byte(&state, LINK_ITEM_BOTTLE_INFO), 4);
    assert_eq!(state.read_wram_byte(LINK_ITEM_BOTTLE_INFO + 1), 4);
}


#[test]
fn overworld_sprite_activation_receipt_executes_the_native_c_leaf() {
    let mut state = ZeldaState::new();
    state.game_state.sprites.garnish_runtime.set_sprcoll_x_base(0x0600);
    state.game_state.sprites.garnish_runtime.set_sprcoll_y_base(0x0400);
    state.set_overworld_sprite_presence_marker(0x0198, 0xad);
    state.sprite_mut(15).set_state(1);
    state.sprite_mut(14).set_state(1);

    state.overworld_load_proxima_sprite_if_alive(0x0198);

    let sprite = state.sprite(13);
    assert_eq!(sprite.n_word(), 0x0198);
    assert_eq!(sprite.sprite_type, 0xac);
    assert_eq!(sprite.state, 8);
    assert_eq!(sprite.x(), 0x0780);
    assert_eq!(sprite.y(), 0x0490);
}

