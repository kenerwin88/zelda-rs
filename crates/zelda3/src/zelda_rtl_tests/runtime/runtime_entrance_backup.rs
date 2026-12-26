use super::*;
use crate::game_state::constants::{
    AUX_TILE_THEME_INDEX, MAIN_TILE_THEME_INDEX, OVERWORLD_TILE_THEME_INDEX, SPRITE_GRAPHICS_INDEX,
};

#[test]
fn overworld_restore_reads_the_entrance_backup_owner() {
    let mut state = ZeldaState::new();
    state
        .game_state.world.palette_theme
        .set_overworld_tile_theme_index(0x21);
    state
        .game_state.world.palette_theme
        .set_main_tile_theme_index(0x22);
    state
        .game_state.world.palette_theme
        .set_aux_tile_theme_index(0x23);
    state.sprite_system_mut().set_graphics_index(0x24);
    // Dungeon_LoadEntrance saves the live themes through the backup owner.
    state.cache_exit_tile_themes();
    // The dungeon then changes the live themes without any full re-import.
    state
        .game_state.world.palette_theme
        .set_overworld_tile_theme_index(0x31);
    state
        .game_state.world.palette_theme
        .set_main_tile_theme_index(0x32);
    state
        .game_state.world.palette_theme
        .set_aux_tile_theme_index(0x33);
    state.sprite_system_mut().set_graphics_index(0x34);

    state.load_cached_entrance_properties();

    let image = state.wram_image();
    assert_eq!(image[OVERWORLD_TILE_THEME_INDEX], 0x21);
    assert_eq!(image[MAIN_TILE_THEME_INDEX], 0x22);
    assert_eq!(image[AUX_TILE_THEME_INDEX], 0x23);
    assert_eq!(image[SPRITE_GRAPHICS_INDEX], 0x24);
    assert_eq!(
        state
            .game_state
            .world
            .palette_theme
            .overworld_tile_theme_index,
        0x21
    );
    assert_eq!(
        state.game_state.world.palette_theme.main_tile_theme_index(),
        0x22
    );
    assert_eq!(
        state.game_state.world.palette_theme.aux_tile_theme_index(),
        0x23
    );
    assert_eq!(state.game_state.sprites.system.graphics_index(), 0x24);
}
