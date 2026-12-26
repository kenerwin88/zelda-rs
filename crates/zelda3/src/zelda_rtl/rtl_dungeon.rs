//! Dungeon state accessors for `ZeldaState`.

use super::*;

impl ZeldaState {
    pub(crate) fn resident_song_bank_is_dungeon(&self) -> bool {
        self.game_state
            .system_signals
            .resident_song_bank_is_dungeon()
    }

    pub(crate) fn select_dungeon_song_bank(&mut self) {
        self.game_state.system_signals.select_dungeon_song_bank();
    }

    pub(crate) fn set_dungeon_room(&mut self, value: u16) {
        self.world_location_mut().set_dungeon_room(value);
    }

    pub(crate) fn set_dungeon_room_index(&mut self, value: u8) {
        self.world_location_mut().set_dungeon_room_index(value);
    }

    pub(crate) fn increment_dungeon_room_index_by(&mut self, value: u8) -> u8 {
        self.world_location_mut()
            .increment_dungeon_room_index_by(value)
    }

    pub(crate) fn decrement_dungeon_room_index_by(&mut self, value: u8) -> u8 {
        self.world_location_mut()
            .decrement_dungeon_room_index_by(value)
    }

    pub(crate) fn set_indoor_flag(&mut self, value: u8) {
        self.world_location_mut().set_indoor_flag(value);
    }

    pub(crate) fn set_room_transitioning_flags(&mut self, value: u8) {
        self.world_transient_mut()
            .set_room_transitioning_flags(value);
    }

    pub(crate) fn set_cached_room_bounds(
        &mut self,
        y_start: u16,
        y_end: u16,
        x_start: u16,
        x_end: u16,
    ) {
        self.world_transient_mut()
            .set_cached_room_bounds(y_start, y_end, x_start, x_end);
    }

    pub(crate) fn set_standing_in_doorway_cached(&mut self, value: u8) {
        self.world_transient_mut()
            .set_standing_in_doorway_cached(value);
    }

    pub(crate) fn apply_dungeon_layout_quadrant_fullsize(
        &mut self,
        layout_flags: u8,
        horizontal_mask: u8,
        vertical_mask: u8,
        blast_wall_x_open: bool,
        blast_wall_y_open: bool,
    ) {
        self.world_transient_mut()
            .apply_dungeon_layout_quadrant_fullsize(
                layout_flags,
                horizontal_mask,
                vertical_mask,
                blast_wall_x_open,
                blast_wall_y_open,
            );
    }

    pub(crate) fn apply_dungeon_layout_horizontal_fullsize(
        &mut self,
        layout_flags: u8,
        horizontal_mask: u8,
        blast_wall_x_open: bool,
    ) {
        self.world_transient_mut()
            .apply_dungeon_layout_horizontal_fullsize(
                layout_flags,
                horizontal_mask,
                blast_wall_x_open,
            );
    }

    pub(crate) fn apply_dungeon_layout_vertical_fullsize(
        &mut self,
        layout_flags: u8,
        vertical_mask: u8,
        blast_wall_y_open: bool,
    ) {
        self.world_transient_mut()
            .apply_dungeon_layout_vertical_fullsize(layout_flags, vertical_mask, blast_wall_y_open);
    }

    pub(crate) fn force_horizontal_fullsize_for_blast_wall(&mut self) {
        self.world_transient_mut()
            .force_horizontal_fullsize_for_blast_wall();
    }

    pub(crate) fn force_vertical_fullsize_for_blast_wall(&mut self) {
        self.world_transient_mut()
            .force_vertical_fullsize_for_blast_wall();
    }

    /// The chest reveal walks the overworld map-state word as its cursor; the
    /// word has one owner, the overworld map UI.
    pub(super) fn chest_reveal_cursor_x2(&self) -> u16 {
        self.overworld_map_state_word()
    }

    pub(super) fn set_chest_reveal_cursor_x2(&mut self, value: u16) {
        self.set_overworld_map_state_word(value);
    }


    pub(crate) fn dungeon_tile_definition(
        &self,
        tile: usize,
    ) -> crate::tile_definition::NativeTile {
        self.game_state
            .dungeon
            .room_parser
            .tile_definition(&self.ram, tile)
    }

    pub(crate) fn increment_dungeon_map_init_state(&mut self) {
        self.dungeon_map_mut().increment_dungmap_init_state();
    }

    pub(crate) fn clear_dungeon_map_init_state(&mut self) {
        self.dungeon_map_mut().clear_dungmap_init_state();
    }

    pub(crate) fn set_dungeon_map_current_floor(&mut self, value: u16) {
        self.dungeon_map_mut().set_dungmap_cur_floor(value);
    }

    pub(crate) fn decrement_dungeon_map_current_floor_byte(&mut self) {
        self.dungeon_map_mut().decrement_dungmap_cur_floor_byte();
    }

    pub(crate) fn set_dungeon_map_idx(&mut self, value: u16) {
        self.dungeon_map_mut().set_dungmap_idx(value);
    }

    pub(crate) fn clear_dungeon_map_idx(&mut self) {
        self.dungeon_map_mut().clear_dungmap_idx();
    }

    pub(crate) fn set_dungeon_map_player_marker_x(&mut self, value: u16) {
        self.dungeon_map_mut().set_dungmap_player_marker_x(value);
    }

    pub(crate) fn set_dungeon_map_player_marker_y(&mut self, value: u16) {
        self.dungeon_map_mut().set_dungmap_player_marker_y(value);
    }

    pub(crate) fn set_dungeon_map_location_marker_base_y(&mut self, value: u8) {
        self.dungeon_map_mut().set_location_marker_base_y(value);
    }

    pub(crate) fn reset_dungeon_map_marker_offsets(&mut self) {
        self.dungeon_map_mut().reset_marker_offsets();
    }

    pub(crate) fn shift_dungeon_map_marker_x_left(&mut self) -> u16 {
        self.dungeon_map_mut().shift_marker_x_left()
    }

    pub(crate) fn reset_dungeon_map_marker_x_and_shift_marker_y_low_up(&mut self) {
        self.dungeon_map_mut()
            .reset_marker_x_and_shift_marker_y_low_up();
    }

    pub(crate) fn set_dungeon_map_marker_y_offset(&mut self, value: u16) {
        self.dungeon_map_mut().set_marker_y_offset(value);
    }

    pub(crate) fn add_dungeon_map_marker_y_offset_signed(&mut self, value: i16) -> u16 {
        self.dungeon_map_mut().add_marker_y_offset_signed(value)
    }

    pub(crate) fn set_sp6r_indoors(&mut self, value: u8) {
        self.palette_buffer_mut().set_sp6r_indoors(value);
    }

    pub(crate) fn rotate_animated_dungeon_tile_planes(&mut self) {
        for i in 0..256 {
            let base = 0x9000 + i * 2;
            let x = read_le_u16(&self.ram, base + 0x1880);
            let a = read_le_u16(&self.ram, base + 0x1c80);
            let b = read_le_u16(&self.ram, base + 0x1e80);
            let c = read_le_u16(&self.ram, base + 0x1a80);
            write_le_u16(&mut self.ram, base + 0x1880, a);
            write_le_u16(&mut self.ram, base + 0x1c80, b);
            write_le_u16(&mut self.ram, base + 0x1e80, c);
            write_le_u16(&mut self.ram, base + 0x1a80, x);
        }
    }

    pub(crate) fn set_dungeon_line_pointer_row0(&mut self, index: usize, value: u16) {
        write_le_u16(&mut self.ram, DUNG_LINE_PTRS_ROW0 + index * 2, value);
    }

    pub(crate) fn bombos_blast_mut(&mut self, slot: usize) -> NativeBombosBlastBridgeMut<'_> {
        NativeBombosBlastBridgeMut::new(
            &mut self.game_state.effects.bombos_spell,
            &mut self.ram,
            slot,
        )
    }

    pub(crate) fn tower_seal_orbit_mut(
        &mut self,
        slot: usize,
    ) -> NativeTowerSealOrbitBridgeMut<'_> {
        NativeTowerSealOrbitBridgeMut::new(
            &mut self.game_state.effects.tower_seal,
            &mut self.ram,
            slot,
        )
    }

    pub(crate) fn tower_seal_sparkle_mut(
        &mut self,
        slot: usize,
    ) -> NativeTowerSealSparkleBridgeMut<'_> {
        NativeTowerSealSparkleBridgeMut::new(
            &mut self.game_state.effects.tower_seal,
            &mut self.ram,
            slot,
        )
    }

    pub(crate) fn blast_wall_explosion_mut(
        &mut self,
        slot: usize,
    ) -> NativeBlastWallExplosionBridgeMut<'_> {
        NativeBlastWallExplosionBridgeMut::new(
            &mut self.game_state.effects.entrance_effects,
            &mut self.ram,
            slot,
        )
    }

    pub(crate) fn blast_wall_fragment_mut(
        &mut self,
        slot: usize,
    ) -> NativeBlastWallFragmentBridgeMut<'_> {
        NativeBlastWallFragmentBridgeMut::new(
            &mut self.game_state.effects.entrance_effects,
            &mut self.ram,
            slot,
        )
    }

    pub(crate) fn blast_wall_fireball_mut(
        &mut self,
        slot: usize,
    ) -> NativeBlastWallFireballBridgeMut<'_> {
        NativeBlastWallFireballBridgeMut::new(
            &mut self.game_state.effects.entrance_effects,
            &mut self.ram,
            slot,
        )
    }

    pub(crate) fn blast_wall_direction(&self) -> u8 {
        self.game_state
            .effects
            .entrance_effects
            .blast_wall_direction()
    }

    pub(crate) fn skull_woods_fire_mut(
        &mut self,
        slot: usize,
    ) -> NativeSkullWoodsFireSlotBridgeMut<'_> {
        NativeSkullWoodsFireSlotBridgeMut::new(
            &mut self.game_state.effects.entrance_effects,
            &mut self.ram,
            slot,
        )
    }

    pub(crate) fn skull_woods_fire_has_started_entrance_opening(&self) -> bool {
        self.game_state
            .effects
            .entrance_effects
            .skull_woods_fire_has_started_entrance_opening()
    }

    pub(crate) fn skull_woods_fire_inner_x(&self) -> u16 {
        self.game_state
            .effects
            .entrance_effects
            .skull_woods_fire_inner_x()
    }

    pub(crate) fn swamola_target_mut(&mut self, slot: usize) -> NativeSwamolaTargetBridgeMut<'_> {
        NativeSwamolaTargetBridgeMut::new(
            &mut self.game_state.effects.sprite_histories,
            &mut self.ram,
            slot,
        )
    }

    pub(crate) fn swamola_history_mut(&mut self, slot: usize) -> NativeSwamolaHistoryBridgeMut<'_> {
        NativeSwamolaHistoryBridgeMut::new(
            &mut self.game_state.effects.sprite_histories,
            &mut self.ram,
            slot,
        )
    }

}
