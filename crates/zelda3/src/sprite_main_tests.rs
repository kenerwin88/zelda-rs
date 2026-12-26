use super::*;

#[test]
fn catfish_medallion_spawn_is_visible_before_its_graphics_decode() {
    let mut atomic = ZeldaState::new();
    atomic.set_main_module(9);
    atomic.set_submodule(0);
    atomic.oam_state_mut().set_current_pointer(OAM_BUF as u16);
    {
        let mut sprite = atomic.sprite_slot_view_mut(11);
        sprite.set_state(9);
        sprite.set_sprite_type(0xc0);
        sprite.set_ai_state(3);
        sprite.set_delay_main(80);
        sprite.set_x(0x40);
        sprite.set_y(0x50);
    }
    let mut staged = atomic.clone();
    atomic.catfish_big_fish(11);
    staged.catfish_before_medallion_graphics(11);
    assert_eq!(staged.sprite_slot_view(15).state(), 9);
    assert_eq!(staged.sprite_slot_view(15).x_velocity(), 24);
    assert_eq!(staged.sprite_slot_view(11).graphics(), 0);
    staged.complete_catfish_medallion_graphics(11);
    assert_eq!(staged.game_state, atomic.game_state);
    assert_eq!(*staged.wram_image(), *atomic.wram_image());
}

#[test]
fn catfish_splash_carry_controls_the_conversation_table_overread() {
    for (indoors, exhausted, expected) in [(false, false, 0xbd), (true, false, 0), (false, true, 0)]
    {
        let mut state = ZeldaState::new();
        state.set_main_module(9);
        state.set_submodule(0);
        state.set_indoor_flag(u8::from(indoors));
        state.oam_state_mut().set_current_pointer(OAM_BUF as u16);
        if exhausted {
            for slot in 0..16 {
                state.sprite_slot_view_mut(slot).set_state(9);
            }
        }
        {
            let mut sprite = state.sprite_slot_view_mut(11);
            sprite.set_state(9);
            sprite.set_sprite_type(0xc0);
            sprite.set_ai_state(3);
            sprite.set_delay_main(160);
            sprite.set_x(0x40);
            sprite.set_y(0x50);
        }
        state.catfish_big_fish(11);
        assert_eq!(state.sprite_slot_view(11).graphics(), expected);
        state.sprite_slot_view_mut(11).set_delay_main(159);
        state.catfish_big_fish(11);
        assert_eq!(state.sprite_slot_view(11).graphics(), 6);
    }
}

#[test]
fn kholdstare_damage_continuation_preserves_completed_movement() {
    let mut atomic = ZeldaState::new();
    atomic.set_main_module(9);
    atomic.set_frame_counter(1);
    atomic.oam_state_mut().set_current_pointer(OAM_BUF as u16);
    atomic.sprite_set_x(0, 0x40);
    atomic.sprite_set_y(0, 0x50);
    {
        let mut sprite = atomic.sprite_slot_view_mut(0);
        sprite.set_state(9);
        sprite.set_sprite_type(0xa2);
        sprite.set_ai_state(1);
        sprite.set_delay_main(20);
        sprite.set_subtype2(8);
        sprite.set_x_velocity(6);
        sprite.set_y_velocity(0xfa);
    }
    let mut staged = atomic.clone();
    atomic.sprite_a2_kholdstare(0);
    assert!(staged.kholdstare_before_ai(0));
    assert_eq!(staged.sprite_slot_view(0).subtype2(), 7);
    assert_eq!(staged.sprite_slot_view(0).x_subpixel(), 0x60);
    assert_eq!(staged.sprite_slot_view(0).y_subpixel(), 0xa0);
    assert_eq!(staged.sprite_slot_view(0).x_velocity(), 6);
    staged.kholdstare_after_movement(0);
    assert_eq!(staged.sprite_slot_view(0).subtype2(), 7);
    assert_eq!(*staged.wram_image(), *atomic.wram_image());
}

#[test]
fn antifairy_bounce_continuation_preserves_movement_and_animation_prefix() {
    let mut atomic = ZeldaState::new();
    atomic.set_main_module(9);
    atomic.oam_state_mut().set_current_pointer(OAM_BUF as u16);
    atomic.sprite_set_x(0, 0x40);
    atomic.sprite_set_y(0, 0x50);
    {
        let mut sprite = atomic.sprite_slot_view_mut(0);
        sprite.set_state(9);
        sprite.set_sprite_type(0x15);
        sprite.set_x_velocity(0xf0);
        sprite.set_y_velocity(0xf0);
    }
    let mut staged = atomic.clone();
    atomic.sprite_15_antifairy(0);
    assert!(staged.antifairy_before_bounce(0));
    assert_eq!(staged.sprite_slot_view(0).x_low(), 0x3f);
    assert_eq!(staged.sprite_slot_view(0).y_low(), 0x4f);
    assert_eq!(staged.sprite_slot_view(0).subtype2(), 1);
    staged.sprite_bounce_from_tile_collision(0);
    assert_eq!(staged.sprite_slot_view(0).subtype2(), 1);
    assert_eq!(*staged.wram_image(), *atomic.wram_image());
}

#[test]
fn pengator_slide_continuation_does_not_repeat_movement() {
    let mut atomic = ZeldaState::new();
    atomic.set_main_module(9);
    atomic.oam_state_mut().set_current_pointer(OAM_BUF as u16);
    atomic.sprite_set_x(6, 0x40);
    atomic.sprite_set_y(6, 0x50);
    {
        let mut sprite = atomic.sprite_slot_view_mut(6);
        sprite.set_state(9);
        sprite.set_sprite_type(0x99);
        sprite.set_ai_state(3);
        sprite.set_f(0);
        sprite.set_wall_collision(0);
        // Keep the fixture's tile collision from applying its one-pixel
        // position correction, so movement replay is directly observable.
        sprite.set_subtype(5);
        sprite.set_y_velocity(0xf0);
        sprite.set_z(32);
    }
    let mut staged = atomic.clone();
    atomic.sprite_99_pengator(6);
    assert!(staged.pengator_before_ai(6));
    assert_eq!(staged.sprite_slot_view(6).y_low(), 0x4f);
    assert_eq!(staged.sprite_slot_view(6).ai_state(), 3);
    staged.pengator_after_movement(6);
    assert_eq!(staged.sprite_slot_view(6).y_low(), 0x4f);
    assert_eq!(*staged.wram_image(), *atomic.wram_image());
}

#[test]
fn guard_body_packs_skipped_oam_and_hides_type_46_blank_tiles() {
    let graphics = (0..SOLDIER_DRAW2_CHAR.len() / 4)
        .find(|&graphics| {
            let emitted: Vec<_> = (0..=3)
                .rev()
                .filter_map(|i| {
                    let j = graphics * 4 + i;
                    if SOLDIER_DRAW2_BIG[j] == 0 || i == 3 && SOLDIER_DRAW2_CHAR[j] == 0x20 {
                        None
                    } else {
                        Some(j)
                    }
                })
                .collect();
            emitted.len() < 4 && emitted.iter().any(|&j| SOLDIER_DRAW2_CHAR[j] == 0x20)
        })
        .expect("soldier draw table should contain type-46 skipped blank body entries");
    let expected: Vec<_> = (0..=3)
        .rev()
        .filter_map(|i| {
            let j = graphics * 4 + i;
            if SOLDIER_DRAW2_BIG[j] == 0 || i == 3 && SOLDIER_DRAW2_CHAR[j] == 0x20 {
                None
            } else {
                Some(SOLDIER_DRAW2_CHAR[j])
            }
        })
        .collect();

    let mut s = ZeldaState::new();
    s.oam_state_mut().set_current_pointer(OAM_BUF as u16);
    for i in 0..4 {
        let base = OAM_BUF + i * 4;
        s.oam_state_mut().set_entry_y(base, 0xee);
        s.oam_state_mut().set_entry_char(base, 0xee);
    }
    let k = 0;
    s.sprite_slot_view_mut(k).set_sprite_type(0x46);
    s.sprite_slot_view_mut(k).set_graphics(graphics as u8);

    s.guard_animate_body(
        k,
        0,
        &PrepOamCoordsRet {
            x: 0x40,
            y: 0x50,
            r4: 0,
            flags: 0,
        },
    );

    for (slot, &charnum) in expected.iter().enumerate() {
        assert_eq!(s.ram[OAM_BUF + slot * 4 + 2], charnum);
        if charnum == 0x20 {
            assert_eq!(s.ram[OAM_BUF + slot * 4 + 1], 0xf0);
        }
    }
    assert_eq!(s.ram[OAM_BUF + expected.len() * 4 + 2], 0xee);
}
