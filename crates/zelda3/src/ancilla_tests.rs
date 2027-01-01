use super::*;

#[test]
fn dash_dust_motive_expires_out_of_range_frame() {
    let mut state = ZeldaState::new();
    state.ancilla_mut(0).set_ancilla_type(0x1e);
    state.ancilla_mut(0).set_timer(1);
    state.ancilla_mut(0).set_item_to_link(3);

    state.dash_dust_motive(0);

    assert_eq!(state.ancilla(0).ancilla_type, 0);
}

#[test]
fn sword_wall_hit_does_not_write_terminal_animation_counter() {
    let mut state = ZeldaState::new();
    state.ancilla_mut(4).set_ancilla_type(0x1b);
    state.ancilla_mut(4).set_item_to_link(7);
    state.ancilla_mut(4).set_aux_timer(0);

    state.ancilla_sword_wall_hit(4);

    let slot = state.ancilla(4);
    assert_eq!(slot.ancilla_type, 0);
    assert_eq!(slot.item_to_link, 7);
    assert_eq!(slot.aux_timer().remaining(), 0xff);
}


#[test]
fn blast_wall_fireball_uses_the_extra_entry_before_slot_nine() {
    let mut state = ZeldaState::new();
    state.spawn_blast_wall_fireball(0);
    let first = state.ancilla(0);
    assert_eq!(first.step, 0x32);
    assert_eq!(first.x(), 8);
    assert_eq!(first.y_high, 16);
    assert_eq!(first.x_velocity, BLAST_WALL_FIREBALL_VELOCITY[0].y as u8);
    assert_eq!(first.y_subpixel, BLAST_WALL_FIREBALL_VELOCITY[0].x as u8);
    assert!(!state.ancilla(9).is_active());

    state.spawn_blast_wall_fireball(0);
    let next = state.ancilla(9);
    assert_eq!(next.ancilla_type, 0x32);
    assert_eq!((next.x(), next.y()), (16, 8));
}
