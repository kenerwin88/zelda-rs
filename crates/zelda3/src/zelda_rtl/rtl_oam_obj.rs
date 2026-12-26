//! OAM and cached-sprite helpers for `ZeldaState`.

use super::*;

impl ZeldaState {
    pub(crate) fn reset_intro_sprite_oam_cursor(&mut self) {
        self.game_state.ending.intro_scene.set_sprite_oam_cursor(0x0800);
    }

    pub(crate) fn allocate_intro_sprite_oam_entries(&mut self, entry_count: usize) -> usize {
        self.game_state.ending.intro_scene
            .allocate_oam_entries(entry_count)
    }

    pub(crate) fn sprite_oam_shadow_buffer(&self) -> &[u8] {
        self.game_state.display.sprite_oam_shadow_buffer(&self.ram)
    }

    pub(crate) fn reset_weather_vane_oam_offset(&mut self) {
        self.game_state.world.overworld.weather_vane.reset_oam_offset();
    }

    pub(crate) fn advance_weather_vane_oam_offset(&mut self, value: u8) {
        self.game_state.world.overworld.weather_vane.advance_oam_offset(value);
    }

    pub(crate) fn cached_sprite_slot(&self, slot: usize) -> CachedSpriteRead {
        self.game_state.sprites.cached_sprites.slot(slot)
    }

    pub(crate) fn cached_sprite_slot_mut(
        &mut self,
        slot: usize,
    ) -> NativeCachedSpriteBridgeMut<'_> {
        NativeCachedSpriteBridgeMut::new(
            &mut self.game_state.sprites.cached_sprites,
            &mut self.game_state.sprites.sprite_slots,
            &mut self.game_state.sprites.system,
            &mut self.ram,
            slot,
        )
    }

    /// Select the sole owner of a cached-sprite interruption boundary.
    ///
    /// The legacy shadow CPU can still provide a coarse Sprite_Main boundary,
    /// but once the continuous timing authority is live it exclusively owns
    /// fine-grained `UncacheAndExecuteSprite` statement progress. This prevents
    /// the same source interruption from being armed first by a reconstructed
    /// raster envelope and then again by the host-call receipt.

    pub(super) fn clear_oam_buffer(&mut self) {

        for i in 0..128 {
            self.oam_state_mut().hide_sprite_row(i);
        }
    }

    pub(super) fn set_oam_helper0_at(
        &mut self,
        oam: usize,
        x: u16,
        y: u16,
        charnum: u8,
        flags: u8,
        big: u8,
    ) {
        self.oam_state_mut()
            .write_clipped_entry_with_extended(oam, x, y, charnum, flags, big);
    }

    pub(super) fn set_oam_helper1_at(
        &mut self,
        oam: usize,
        x: u16,
        y: u8,
        charnum: u8,
        flags: u8,
        big: u8,
    ) {
        self.oam_state_mut()
            .write_entry_with_extended(oam, x, y, charnum, flags, big);
    }

    pub(super) fn set_oam_plain(
        &mut self,
        index: usize,
        x: u8,
        y: u8,
        charnum: u8,
        flags: u8,
        big: u8,
    ) {
        self.oam_state_mut()
            .write_indexed_entry_with_extended(index, x, y, charnum, flags, big);
    }

    pub(super) fn set_oam_helper0_index(
        &mut self,
        index: usize,
        x: u16,
        y: u16,
        charnum: u8,
        flags: u8,
        big: u8,
    ) {
        self.oam_state_mut()
            .write_indexed_clipped_entry_with_extended(index, x, y, charnum, flags, big);
    }
}
