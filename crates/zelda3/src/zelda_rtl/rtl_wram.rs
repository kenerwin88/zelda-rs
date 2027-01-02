//! WRAM is a wire image. Only the ranges in this registry may be exported
//! from native owners; projecting all of GameState would revive stale mirrors
//! and mode-reused-byte clobbers. Add an owner only after its poison proof.
use super::{GameState, ZeldaState};
use crate::game_state::constants::TEXT_MSGBOX_TOPLEFT_COPY;
use std::borrow::Cow;

/// One exclusive native range, with inclusive cartridge addresses.
/// The codec must touch only this registered range in the whole image.
/// An owner's import callback must load only that owner's registered fields.
pub struct NativeOwnedWramRange {
    pub lo: usize,
    pub hi: usize,
    pub owner: &'static str,
    export_owned: fn(&ZeldaState, &mut [u8]),
    import_owned: fn(&mut ZeldaState, &[u8]),
}

/// Sorted, disjoint ranges whose bytes no longer live in ZeldaState::ram.
pub const NATIVE_OWNED_WRAM: &[NativeOwnedWramRange] = &[
    NativeOwnedWramRange { lo: 0x00010, hi: 0x00011, owner: "FrameState",
        export_owned: |s, image| s.game_state.frame.export_owned_range(image, 0x00010, 0x00011),
        import_owned: |s, image| s.game_state.frame.import_owned_range(image, 0x00010, 0x00011) },
    NativeOwnedWramRange { lo: 0x00015, hi: 0x00016, owner: "SystemSignalsState",
        export_owned: |s, image| s.game_state.system_signals.export_owned_range(image, 0x00015, 0x00016),
        import_owned: |s, image| s.game_state.system_signals.import_owned_range(image, 0x00015, 0x00016) },
    NativeOwnedWramRange { lo: 0x0001a, hi: 0x0001a, owner: "FrameState",
        export_owned: |s, image| s.game_state.frame.export_owned_range(image, 0x0001a, 0x0001a),
        import_owned: |s, image| s.game_state.frame.import_owned_range(image, 0x0001a, 0x0001a) },
    NativeOwnedWramRange { lo: 0x000b0, hi: 0x000b0, owner: "FrameState",
        export_owned: |s, image| s.game_state.frame.export_owned_range(image, 0x000b0, 0x000b0),
        import_owned: |s, image| s.game_state.frame.import_owned_range(image, 0x000b0, 0x000b0) },
    NativeOwnedWramRange { lo: 0x0010a, hi: 0x0010a, owner: "SystemSignalsState",
        export_owned: |s, image| s.game_state.system_signals.export_owned_range(image, 0x0010a, 0x0010a),
        import_owned: |s, image| s.game_state.system_signals.import_owned_range(image, 0x0010a, 0x0010a) },
    NativeOwnedWramRange { lo: 0x0010c, hi: 0x0010c, owner: "FrameState",
        export_owned: |s, image| s.game_state.frame.export_owned_range(image, 0x0010c, 0x0010c),
        import_owned: |s, image| s.game_state.frame.import_owned_range(image, 0x0010c, 0x0010c) },
    NativeOwnedWramRange { lo: 0x0012c, hi: 0x00133, owner: "SystemSignalsState",
        export_owned: |s, image| s.game_state.system_signals.export_owned_range(image, 0x0012c, 0x00133),
        import_owned: |s, image| s.game_state.system_signals.import_owned_range(image, 0x0012c, 0x00133) },
    NativeOwnedWramRange { lo: 0x00136, hi: 0x00136, owner: "SystemSignalsState",
        export_owned: |s, image| s.game_state.system_signals.export_owned_range(image, 0x00136, 0x00136),
        import_owned: |s, image| s.game_state.system_signals.import_owned_range(image, 0x00136, 0x00136) },
    NativeOwnedWramRange { lo: 0x00202, hi: 0x00204, owner: "SaveProgressState",
        export_owned: |s, image| s.game_state.inventory.export_owned_range(image, 0x00202, 0x00204),
        import_owned: |s, image| s.game_state.inventory.import_owned_range(image, 0x00202, 0x00204) },
    NativeOwnedWramRange { lo: 0x0040c, hi: 0x0040c, owner: "SaveProgressState",
        export_owned: |s, image| s.game_state.inventory.export_owned_range(image, 0x0040c, 0x0040c),
        import_owned: |s, image| s.game_state.inventory.import_owned_range(image, 0x0040c, 0x0040c) },
    NativeOwnedWramRange { lo: 0x004aa, hi: 0x004aa, owner: "SystemSignalsState",
        export_owned: |s, image| s.game_state.system_signals.export_owned_range(image, 0x004aa, 0x004aa),
        import_owned: |s, image| s.game_state.system_signals.import_owned_range(image, 0x004aa, 0x004aa) },
    NativeOwnedWramRange { lo: 0x004ca, hi: 0x004ca, owner: "PlayerResourcesState",
        export_owned: |s, image| s.game_state.inventory.export_owned_range(image, 0x004ca, 0x004ca),
        import_owned: |s, image| s.game_state.inventory.import_owned_range(image, 0x004ca, 0x004ca) },
    NativeOwnedWramRange { lo: 0x00648, hi: 0x00648, owner: "SystemSignalsState",
        export_owned: |s, image| s.game_state.system_signals.export_owned_range(image, 0x00648, 0x00648),
        import_owned: |s, image| s.game_state.system_signals.import_owned_range(image, 0x00648, 0x00648) },
    NativeOwnedWramRange { lo: 0x0064a, hi: 0x0064a, owner: "SystemSignalsState",
        export_owned: |s, image| s.game_state.system_signals.export_owned_range(image, 0x0064a, 0x0064a),
        import_owned: |s, image| s.game_state.system_signals.import_owned_range(image, 0x0064a, 0x0064a) },
    NativeOwnedWramRange { lo: 0x00654, hi: 0x00654, owner: "SystemSignalsState",
        export_owned: |s, image| s.game_state.system_signals.export_owned_range(image, 0x00654, 0x00654),
        import_owned: |s, image| s.game_state.system_signals.import_owned_range(image, 0x00654, 0x00654) },
    NativeOwnedWramRange { lo: 0x00656, hi: 0x00658, owner: "SaveProgressState",
        export_owned: |s, image| s.game_state.inventory.export_owned_range(image, 0x00656, 0x00658),
        import_owned: |s, image| s.game_state.inventory.import_owned_range(image, 0x00656, 0x00658) },
    NativeOwnedWramRange { lo: 0x00cf8, hi: 0x00cf8, owner: "SystemSignalsState",
        export_owned: |s, image| s.game_state.system_signals.export_owned_range(image, 0x00cf8, 0x00cf8),
        import_owned: |s, image| s.game_state.system_signals.import_owned_range(image, 0x00cf8, 0x00cf8) },
    NativeOwnedWramRange { lo: 0x00fc1, hi: 0x00fc1, owner: "FrameState",
        export_owned: |s, image| s.game_state.frame.export_owned_range(image, 0x00fc1, 0x00fc1),
        import_owned: |s, image| s.game_state.frame.import_owned_range(image, 0x00fc1, 0x00fc1) },
    NativeOwnedWramRange { lo: 0x0c227, hi: 0x0c228, owner: "SystemSignalsState",
        export_owned: |s, image| s.game_state.system_signals.export_owned_range(image, 0x0c227, 0x0c228),
        import_owned: |s, image| s.game_state.system_signals.import_owned_range(image, 0x0c227, 0x0c228) },
    NativeOwnedWramRange { lo: 0x0f000, hi: 0x0f27f, owner: "SaveProgressState",
        export_owned: |s, image| s.game_state.inventory.export_owned_range(image, 0x0f000, 0x0f27f),
        import_owned: |s, image| s.game_state.inventory.import_owned_range(image, 0x0f000, 0x0f27f) },
    NativeOwnedWramRange { lo: 0x0f340, hi: 0x0f377, owner: "InventoryItemsState + PlayerResourcesState",
        export_owned: |s, image| s.game_state.inventory.export_owned_range(image, 0x0f340, 0x0f377),
        import_owned: |s, image| s.game_state.inventory.import_owned_range(image, 0x0f340, 0x0f377) },
    NativeOwnedWramRange { lo: 0x0f379, hi: 0x0f37b, owner: "PlayerResourcesState",
        export_owned: |s, image| s.game_state.inventory.export_owned_range(image, 0x0f379, 0x0f37b),
        import_owned: |s, image| s.game_state.inventory.import_owned_range(image, 0x0f379, 0x0f37b) },
    NativeOwnedWramRange { lo: 0x0f3c5, hi: 0x0f3ca, owner: "SaveProgressState",
        export_owned: |s, image| s.game_state.inventory.export_owned_range(image, 0x0f3c5, 0x0f3ca),
        import_owned: |s, image| s.game_state.inventory.import_owned_range(image, 0x0f3c5, 0x0f3ca) },
    NativeOwnedWramRange { lo: 0x0f3e7, hi: 0x0f406, owner: "SaveProgressState",
        export_owned: |s, image| s.game_state.inventory.export_owned_range(image, 0x0f3e7, 0x0f406),
        import_owned: |s, image| s.game_state.inventory.import_owned_range(image, 0x0f3e7, 0x0f406) },
    NativeOwnedWramRange { lo: 0x0f4fe, hi: 0x0f4ff, owner: "SaveProgressState",
        export_owned: |s, image| s.game_state.inventory.export_owned_range(image, 0x0f4fe, 0x0f4ff),
        import_owned: |s, image| s.game_state.inventory.import_owned_range(image, 0x0f4fe, 0x0f4ff) },
    NativeOwnedWramRange { lo: 0x1db20, hi: 0x1db39, owner: "SystemSignalsState",
        export_owned: |s, image| s.game_state.system_signals.export_owned_range(image, 0x1db20, 0x1db39),
        import_owned: |s, image| s.game_state.system_signals.import_owned_range(image, 0x1db20, 0x1db39) },
    NativeOwnedWramRange { lo: 0x1db60, hi: 0x1db79, owner: "SystemSignalsState",
        export_owned: |s, image| s.game_state.system_signals.export_owned_range(image, 0x1db60, 0x1db79),
        import_owned: |s, image| s.game_state.system_signals.import_owned_range(image, 0x1db60, 0x1db79) },
];

// Keep transfer and snapshot ownership in one list, in WRAM write order.
// Transfers always carry every field. Only exports depend on the active mode.
macro_rules! direct_native_states {
    ($gs:ident, $image:ident; $( $op:ident $($field:ident).+ $(=> $export:block)? ; )*) => {
        fn export_direct_native_states($gs: &GameState, $image: &mut [u8]) {
            $(direct_native_states!(@write $gs.$($field).+, $image $(, $export)?);)*
        }

        fn move_direct_native_states(from: &mut GameState, to: &mut GameState) {
            $(to.$($field).+ = direct_native_states!(@$op from.$($field).+);)*
        }
    };
    (@write $field:expr, $image:ident) => { $field.write_to_ram($image) };
    (@write $field:expr, $image:ident, $export:block) => { $export };
    (@copy $field:expr) => { $field };
    (@take $field:expr) => { std::mem::take(&mut $field) };
}

impl ZeldaState {
    /// Complete cartridge-format WRAM with both registered and direct native owners.
    pub fn wram_image(&self) -> Cow<'_, [u8]> {
        let mut image = self.wram_image_with_registry(NATIVE_OWNED_WRAM).into_owned();
        Self::export_direct_native_states(&self.game_state, &mut image);
        Cow::Owned(image)
    }

    direct_native_states! {
        gs, image;
        copy inventory.mirror_warp => {
            if !gs.world.location.is_indoors() {
                gs.inventory.mirror_warp.write_to_ram(image);
            }
        };
        copy inventory.dungeon_key_slots;
        copy dungeon_secret;
        copy dungeon.entrance_backup;
        copy dungeon.savegame_state;
        copy dungeon.moving_floor;
        copy dungeon.room_tracking;
        copy dungeon.object_tracking;
        copy dungeon.room_runtime;
        take dungeon.movable_blocks;
        copy dungeon.stair_movement;
        copy dungeon.header;
        copy effects.digging_game_prize;
        copy sprites.garnish_runtime;
        copy messaging.runtime => {
            gs.messaging.runtime.write_dialogue_to_ram(image);
        };
        copy messaging.dialogue_message_index;
        copy messaging.multiselect_choice;
        copy messaging.dialogue_number;
        copy messaging.dialogue_source_offset;
        copy scratch_counter;
        copy minigame;
        copy archery_game;
        copy player.bg1_movement_accumulator;
        take poly.projected_vertices;
        take poly.face_coords;
        copy poly.raster_edge;
        take sprites.overworld_sprite_presence;
        take sprites.chain_chomp_history;
        copy sprites.prize_drop_cycle;
        copy sprites.maze_game_timer;
        copy world.palette_theme;
        copy world.region;
        take world.overworld.event_info;
        copy world.overworld.map_ui => {
            use crate::game_state::constants::ATTRACT_LEGEND_CTR as CTR;
            // Attract mode shares the map state word, but still needs the other UI fields.
            let legend = [image[CTR], image[CTR + 1]];
            gs.world.overworld.map_ui.write_to_ram(image);
            if gs.frame.main_module == 0x14 {
                image[CTR..CTR + 2].copy_from_slice(&legend);
            }
        };
        copy world.overworld.weather_vane;
        copy world.overworld.map_zoom;
        copy world.overworld.screen_size;
        copy world.overworld.exit;
        copy world.overworld.transition;
        copy display.overworld_palette_backup;
        copy dungeon.stair_lists => {
            if gs.world.location.is_indoors() {
                gs.dungeon.stair_lists.write_to_ram(image);
            }
        };
        copy dungeon.doors;
        copy dungeon.room_load;
        copy dungeon.room_items;
        copy dungeon.door_setup;
        copy ending.intro_scene;
        copy ending.credits => {
            if matches!(gs.frame.main_module, 0x19 | 0x1a) {
                gs.ending.credits.write_to_ram(image);
            }
        };
        copy messaging.shared_message_timer;
        copy sprite_battle;
        copy enhanced_features;
        copy player.pushed_block;
        copy player.swim_acceleration;
        copy sprites.dual_layer_tile_cache;
        take world.room_bounds;
        copy world.scroll;
        copy player.special_exit_position;
        copy world.camera_boundaries;
        take world.overworld.config_table;
        copy display.hud_inventory_order;
        copy display.trinexx_palette;
        take display.effect_rows;
        take sprites.enemy_damage_subclasses;
        copy world.overworld.bird_travel_destinations;
        take ending.intro_actors;
        copy poly.runtime;
    }

    /// Load all direct-native state structs (whose WRAM shadow bridges were retired)
    /// from an external cartridge WRAM image (e.g. reset, save-state load, import).
    pub(crate) fn import_direct_native_states(&mut self, image: &[u8]) {
        let mut loaded = GameState::load_from_ram(image);
        Self::move_direct_native_states(&mut loaded, &mut self.game_state);
    }

    // Registered fields have their own import path. Palette provenance has no WRAM codec.
    fn preserve_registered_state(from: &mut GameState, to: &mut GameState) {
        to.frame = from.frame;
        to.system_signals = from.system_signals;
        to.inventory.player_resources = from.inventory.player_resources;
        to.inventory.items = from.inventory.items;
        to.inventory.save_progress = std::mem::take(&mut from.inventory.save_progress);
        to.display.palette_provenance = std::mem::take(&mut from.display.palette_provenance);
    }

    #[cfg(test)]
    fn preserve_direct_native_states(from: &mut GameState, to: &mut GameState) {
        Self::preserve_registered_state(from, to);
        // These three addresses are shared with unrelated modes. Keep the
        // freshly loaded values while carrying the dialogue fields forward.
        let shared = to.messaging.runtime;
        Self::move_direct_native_states(from, to);
        let runtime = &mut to.messaging.runtime;
        runtime.menu_animation_timer = shared.menu_animation_timer;
        runtime.game_over_letter_cursor = shared.game_over_letter_cursor;
        runtime.message_or_sprite_state_cache = shared.message_or_sprite_state_cache;
    }

    pub(crate) fn reload_after_bulk_write(&mut self) {
        let mut loaded = GameState::load_from_ram(&self.ram);
        Self::preserve_registered_state(&mut self.game_state, &mut loaded);
        self.game_state = loaded;
    }

    pub(crate) fn flush_direct_native_states_to_ram(&mut self) {
        Self::export_direct_native_states(&self.game_state, &mut self.ram);
    }

    fn wram_image_with_registry(&self, registry: &[NativeOwnedWramRange]) -> Cow<'_, [u8]> {
        if registry.is_empty() {
            return Cow::Borrowed(&self.ram);
        }
        let mut image = self.ram.clone();
        // Each codec is narrow by contract and tested against its registry range.
        // One backing copy, with no per-range WRAM scratch copies.
        for range in registry {
            (range.export_owned)(self, &mut image);
        }
        Cow::Owned(image)
    }

    /// Adopt an external cartridge image. Unowned bytes go to backing storage;
    /// owned bytes go only to their native codec. Legacy mirrors retain their
    /// existing explicit refresh schedule; importing an image is not a frame.
    pub fn import_wram_image(&mut self, image: &[u8]) {
        self.import_wram_image_with_registry(image, NATIVE_OWNED_WRAM);
        self.import_direct_native_states(image);
    }

    /// Live source-bus read. Export at the access, rather than keeping a stale
    /// image across native callbacks or an NMI acceptance.
    pub(super) fn read_wram_image_word(&self, address: usize, width: u8) -> u16 {
        match width {
            1 => u16::from(self.read_wram_byte(address)),
            2 => u16::from_le_bytes([self.read_wram_byte(address), self.read_wram_byte(address + 1)]),
            _ => panic!("invalid WRAM bus read width {width}"),
        }
    }

    fn import_wram_image_with_registry(&mut self, image: &[u8], registry: &[NativeOwnedWramRange]) {
        assert_eq!(image.len(), self.ram.len(), "WRAM image length");
        let mut next = 0;
        for range in registry {
            assert!(next <= range.lo && range.lo <= range.hi && range.hi < image.len(),
                "owned WRAM ranges must be sorted, disjoint and in bounds");
            self.ram[next..range.lo].copy_from_slice(&image[next..range.lo]);
            (range.import_owned)(self, image);
            next = range.hi + 1;
        }
        self.ram[next..].copy_from_slice(&image[next..]);
    }

    pub(crate) fn read_wram_byte(&self, address: usize) -> u8 {
        use crate::game_state::constants::{LINK_KEYS_EARNED_PER_DUNGEON, OVERWORLD_EVENT_INFO};
        let offset = address.wrapping_sub(TEXT_MSGBOX_TOPLEFT_COPY);
        if offset < 32 {
            return self.game_state.messaging.msgbox_byte(offset).unwrap_or(self.ram[address]);
        }
        if (OVERWORLD_EVENT_INFO..OVERWORLD_EVENT_INFO + 160).contains(&address) {
            return self
                .game_state
                .world
                .overworld
                .event_info
                .event_info(address - OVERWORLD_EVENT_INFO);
        }
        if (LINK_KEYS_EARNED_PER_DUNGEON..LINK_KEYS_EARNED_PER_DUNGEON + 16).contains(&address) {
            return self
                .game_state
                .inventory
                .dungeon_key_slots
                .keys_earned_slot(address - LINK_KEYS_EARNED_PER_DUNGEON);
        }
        self.game_state
            .frame
            .owned_byte(address)
            .or_else(|| self.game_state.system_signals.owned_byte(address))
            .or_else(|| self.game_state.display.effect_rows.owned_byte(address))
            .or_else(|| self.game_state.inventory.owned_byte(address))
            .or_else(|| self.game_state.world.room_bounds.owned_byte(address))
            .or_else(|| self.game_state.world.scroll.owned_byte(address))
            .or_else(|| self.game_state.player.special_exit_position.owned_byte(address))
            .unwrap_or_else(|| self.ram[address])
    }

    pub(crate) fn write_wram_byte(&mut self, address: usize, value: u8) {
        use crate::game_state::constants::{LINK_KEYS_EARNED_PER_DUNGEON, OVERWORLD_EVENT_INFO};
        let offset = address.wrapping_sub(TEXT_MSGBOX_TOPLEFT_COPY);
        if offset < 32 {
            self.game_state.messaging.store_msgbox_byte(offset as u8, value);
            self.ram[address] = value;
            return;
        }
        if (OVERWORLD_EVENT_INFO..OVERWORLD_EVENT_INFO + 160).contains(&address) {
            self.game_state
                .world
                .overworld
                .event_info
                .set_event_info(address - OVERWORLD_EVENT_INFO, value);
            return;
        }
        if (LINK_KEYS_EARNED_PER_DUNGEON..LINK_KEYS_EARNED_PER_DUNGEON + 16).contains(&address) {
            self.game_state
                .inventory
                .dungeon_key_slots
                .set_keys_earned_slot(address - LINK_KEYS_EARNED_PER_DUNGEON, value);
            return;
        }
        if !self.game_state.frame.write_owned_byte(address, value)
            && !self
                .game_state
                .system_signals
                .write_owned_byte(address, value)
            && !self.game_state.display.effect_rows.write_owned_byte(address, value)
            && !self.game_state.inventory.write_owned_byte(address, value)
            && !self.game_state.world.room_bounds.write_owned_byte(address, value)
            && !self.game_state.world.scroll.write_owned_byte(address, value)
            && !self.game_state.player.special_exit_position.write_owned_byte(address, value)
        {
            self.game_state.player.follower_link.import_position_byte(address, value);
            self.ram[address] = value;
        }
    }

    #[track_caller]
    pub(crate) fn write_wram_word(&mut self, address: usize, value: u16) {
        for (byte, value) in value.to_le_bytes().into_iter().enumerate() {
            self.write_wram_byte(address + byte, value);
        }
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intro_clear_keeps_cleared_effect_rows_across_bulk_reload() {
        use crate::game_state::constants::HDMA_TABLE_DYNAMIC as BASE;
        let mut game = ZeldaState::new();
        game.restore_hdma_dynamic_table_bytes(&[0x55; 480]);
        // Clear just the first word in this column, leaving the next row intact.
        let column = (BASE % 0x2000) as u16;
        game.clear_intro_wram_block_columns(column, column - 2);
        assert_eq!(&game.wram_image()[BASE..BASE + 4], &[0, 0, 0x55, 0x55]);
    }

    #[test]
    fn effect_rows_survive_poison_refresh_partial_stores_and_restore() {
        use crate::game_state::constants::HDMA_TABLE_DYNAMIC as BASE;
        use crate::zelda_rtl::{EffectRows, ScreenEffect};
        const END: usize = BASE + EffectRows::BYTE_LEN;
        let mut game = ZeldaState::new();
        let mut image = game.wram_image().into_owned();
        image[BASE - 1..BASE + 2].copy_from_slice(&[11, 12, 13]);
        image[END - 2..=END].copy_from_slice(&[20, 21, 22]);
        game.import_wram_image(&image);
        game.ram[BASE..END].fill(0xa5);
        game.sync_native_game_state_from_ram();
        game.set_spotlight_window_radius(8);
        game.write_wram_byte(BASE + 1, 99);
        game.write_wram_byte(END - 2, 66);
        assert_eq!(game.read_wram_image_word(BASE, 2), u16::from_le_bytes([12, 99]));
        assert_eq!(game.read_wram_image_word(END - 2, 2), u16::from_le_bytes([66, 21]));
        game.set_screen_effect(ScreenEffect::Spotlight);
        game.set_hdma_enable_mask(0xc0);
        let row = game.screen_effects().scanlines[0];
        assert_eq!((row.window1_left, row.window1_right), (12, 99));
        let snapshot = game.wram_image().into_owned();
        assert_eq!(&snapshot[BASE - 1..BASE + 2], &[11, 12, 99]);
        assert_eq!(&snapshot[END - 2..=END], &[66, 21, 22]);
        game.restore_hdma_dynamic_table_bytes(&image[BASE..END]);
        assert_eq!(&game.wram_image()[BASE..END], &image[BASE..END]);
        game.flush_direct_native_states_to_ram();
        assert_eq!(&game.ram[BASE..END], &image[BASE..END]);
    }

    #[test]
    fn frame_queries_match_the_exported_image_after_import() {
        use crate::game_state::constants::{
            MAIN_MODULE, NMI_THREAD_ACTIVE, PLAYER_IS_INDOORS, POLY_THREAD_STACK, SUBMODULE,
        };
        let mut state = ZeldaState::new();
        let mut image = state.wram_image().into_owned();
        image[MAIN_MODULE] = 14;
        image[SUBMODULE] = 1;
        image[PLAYER_IS_INDOORS] = 2;
        for (active, stack, expected) in [
            (0, 0x1234u16, crate::RUN_MAIN),
            (1, 0x1f31, crate::RUN_MAIN),
            (1, 0x1f30, crate::RUN_POLY),
        ] {
            image[NMI_THREAD_ACTIVE] = active;
            image[POLY_THREAD_STACK..POLY_THREAD_STACK + 2].copy_from_slice(&stack.to_le_bytes());
            state.import_wram_image(&image);
            let exported = state.wram_image();
            assert_eq!(state.main_module(), exported[MAIN_MODULE]);
            assert_eq!(state.submodule(), exported[SUBMODULE]);
            assert_eq!(state.player_indoor_flag(), exported[PLAYER_IS_INDOORS]);
            assert_eq!(state.crash_replay_thread(), expected);
        }
    }

    #[test]
    fn in_place_refresh_matches_full_decode_with_native_owners_restored() {
        let mut state = ZeldaState::new();
        for seed in [0x17u8, 0x81, 0xff] {
            for (i, byte) in state.ram.iter_mut().enumerate() {
                *byte = seed.wrapping_add(i as u8).rotate_left((i % 7) as u32);
            }
            let mut previous = state.game_state.clone();
            let mut expected = GameState::load_from_ram(&state.ram);
            ZeldaState::preserve_direct_native_states(&mut previous, &mut expected);
            state.sync_native_game_state_from_ram();
            assert!(state.game_state == expected, "refresh mismatch for seed {seed}");
        }
    }

    #[test]
    fn movement_position_imports_partial_writes_without_reloading_the_other_byte() {
        use crate::game_state::constants::{LINK_X_COORD, LINK_Y_COORD};
        let mut state = ZeldaState::new();
        state.write_wram_word(LINK_X_COORD, 0x1234);
        state.write_wram_word(LINK_Y_COORD, 0xabcd);
        state.ram[LINK_X_COORD] = 0xee;
        state.ram[LINK_Y_COORD + 1] = 0xee;
        state.write_wram_byte(LINK_X_COORD + 1, 0x56);
        state.write_wram_byte(LINK_Y_COORD, 0x78);
        assert_eq!(state.game_state.player.follower_link.x(), 0x5634);
        assert_eq!(state.game_state.player.follower_link.y(), 0xab78);
    }

    #[test]
    fn dialogue_survives_poisoned_backing_and_imports_partial_writes() {
        use crate::game_state::constants::{MENU_ANIMATION_TIMER, TEXT_WAIT_COUNTDOWN};
        let mut state = ZeldaState::new();
        let start = TEXT_MSGBOX_TOPLEFT_COPY;
        let mut image = state.wram_image().into_owned();
        for i in 0..32 {
            image[start + i] = 0x40 + i as u8;
        }
        state.import_wram_image(&image);
        for i in 0..32 {
            if state.game_state.messaging.msgbox_byte(i).is_some() {
                state.ram[start + i] = 0xee;
            }
        }
        state.ram[MENU_ANIMATION_TIMER] = 0x81;
        state.sync_native_game_state_from_ram();
        state.messaging_state_mut().set_text_render_state(3);
        image[start + 4] = 3;
        assert_eq!(state.ram[TEXT_WAIT_COUNTDOWN], 0xee);
        assert_eq!(state.game_state.messaging.runtime.menu_animation_timer(), 0x81);
        assert_eq!(state.wram_image()[MENU_ANIMATION_TIMER], 0x81);
        for i in 0..32 {
            assert_eq!(state.read_wram_byte(start + i), image[start + i]);
        }
        state.write_wram_byte(TEXT_WAIT_COUNTDOWN, 0x22);
        image[TEXT_WAIT_COUNTDOWN] = 0x22;
        assert_eq!(state.game_state.messaging.runtime.text_wait_countdown(), 0x5122);
        assert_eq!(&state.wram_image()[start..start + 32], &image[start..start + 32]);
    }


    #[test]
    fn attract_mode_preserves_the_legend_word_but_still_exports_map_flags() {
        use crate::game_state::constants::{ATTRACT_LEGEND_CTR as CTR, OVERWORLD_MAP_FLAGS};
        let mut state = ZeldaState::new();
        state.ram[CTR..CTR + 2].fill(0xa5);
        state.game_state.frame.main_module = 0x14;
        state.game_state.world.overworld.map_ui.set_map_state_word(0x1234);
        state.game_state.world.overworld.map_ui.map_flags = 0x67;
        state.flush_direct_native_states_to_ram();
        assert_eq!(&state.ram[CTR..CTR + 2], &[0xa5, 0xa5]);
        assert_eq!(state.ram[OVERWORLD_MAP_FLAGS], 0x67);

        state.game_state.frame.main_module = 7;
        assert_eq!(&state.wram_image()[CTR..CTR + 2], &[0x34, 0x12]);
    }

    // A test-only owner exercises nonempty registry paths without claiming
    // that a production subsystem has passed the sole-ownership gate.
    const TEST_OWNER: &[NativeOwnedWramRange] = &[NativeOwnedWramRange {
        lo: 0x1a, hi: 0x1a, owner: "test frame counter",
        export_owned: |state, image| {
            image[0x1a] = state.game_state.frame.frame_counter;
        },
        import_owned: |state, image| { state.game_state.frame.frame_counter = image[0x1a]; },
    }];

    #[test]
    fn empty_registry_is_a_borrowed_identity_and_does_not_refresh_legacy_mirrors() {
        let mut state = ZeldaState::new();
        state.ram[0x1a] = 7;
        state.game_state.frame.frame_counter = 3;
        assert!(matches!(state.wram_image_with_registry(&[]), Cow::Borrowed(_)));
        assert_eq!(&*state.wram_image_with_registry(&[]), &state.ram);
        let mut image = state.ram.clone();
        image[0x1a] = 9;
        state.import_wram_image_with_registry(&image, &[]);
        assert_eq!(state.ram, image);
        assert_eq!(state.game_state.frame.frame_counter, 3);
    }

    #[test]
    fn owned_codec_ignores_poison_and_cannot_export_foreign_bytes() {
        let mut state = ZeldaState::new();
        state.ram[0x1a] = 0xa5;
        state.ram[0x1b] = 6;
        state.game_state.frame.frame_counter = 3;
        let mut image = state.wram_image_with_registry(TEST_OWNER).into_owned();
        assert_eq!((image[0x1a], image[0x1b]), (3, 6));
        assert_eq!(state.ram[0x1a], 0xa5);
        image[0x1a] = 9;
        image[0x1b] = 8;
        state.import_wram_image_with_registry(&image, TEST_OWNER);
        assert_eq!(state.game_state.frame.frame_counter, 9);
        assert_eq!((state.ram[0x1a], state.ram[0x1b]), (0xa5, 8));
        assert_eq!(&*state.wram_image_with_registry(TEST_OWNER), &image);
    }

    #[test]
    fn every_owned_codec_roundtrips_without_writing_foreign_bytes() {
        // Exercise the production registry as it grows, plus a nonempty pilot
        // registry so this contract is tested before any real owner is enabled.
        for registry in [NATIVE_OWNED_WRAM, TEST_OWNER] {
            for range in registry {
                for seed in [0u8, 0x5a, 0xff] {
                    let mut state = ZeldaState::new();
                    let source: Vec<u8> = (0..state.ram.len())
                        .map(|index| (index as u8).wrapping_mul(37).wrapping_add(seed))
                        .collect();
                    (range.import_owned)(&mut state, &source);
                    for sentinel in [0u8, 0xa5, 0xff] {
                        let mut image = vec![sentinel; source.len()];
                        (range.export_owned)(&state, &mut image);
                        assert_eq!(&image[range.lo..=range.hi], &source[range.lo..=range.hi],
                            "{} import/export", range.owner);
                        assert!(image[..range.lo].iter().chain(&image[range.hi + 1..])
                            .all(|&byte| byte == sentinel), "{} wrote foreign bytes", range.owner);
                    }
                }
            }
        }
    }

    #[test]
    fn state_v2_ignores_wram_mirror_refreshes_across_all_substates() {
        let mut state = ZeldaState::new();
        state.ram[0x1a] = 7;
        let before = state.canonical_state_hash();
        state.sync_native_game_state_from_ram();
        assert_eq!(before, state.canonical_state_hash());
        state.write_wram_byte(0x1a, 8);
        assert_ne!(before, state.canonical_state_hash());
    }

    #[test]
    #[should_panic(expected = "WRAM image length")]
    fn malformed_import_is_rejected_before_mutation() {
        ZeldaState::new().import_wram_image(&[0; 8]);
    }

    #[test]
    fn frame_owner_survives_poison_refresh_and_split_word_stores() {
        let mut state = ZeldaState::new();
        for address in [0x10, 0x11, 0x1a, 0xb0, 0x10c, 0xfc1] {
            state.ram[address] = 0xa5;
            state.write_wram_byte(address, 7);
        }
        state.write_wram_word(0x0f, 0x0903);
        state.write_wram_word(0x11, 0x5502);
        state.sync_native_game_state_from_ram();
        assert_eq!(state.game_state.frame.main_module_word(), 0x0209);
        assert_eq!((state.ram[0x0f], state.ram[0x12]), (3, 0x55));
        let image = state.wram_image();
        for address in [0x10, 0x11, 0x1a, 0xb0, 0x10c, 0xfc1] {
            assert_eq!(state.ram[address], 0xa5);
            assert_eq!(image[address], state.read_wram_byte(address));
        }
    }

    #[test]
    fn mode_gated_publishers_use_frame_owner_with_poisoned_backing() {
        for module in [0, 7] {
            let mut state = ZeldaState::new();
            state.frame_mut().set_main_module(module);
            state.ram[0x10] = 0xa5;
            state.ram[0..2].fill(0x55);
            state.save_load_scratch_mut().set_source_offset(0x1234);
            assert_eq!(&state.ram[0..2], if module == 7 { &[0x55, 0x55] } else { &[0x34, 0x12] });
            state.ram[0xfa8..0xfac].fill(0x55);
            state.dungeon_map_mut().reset_marker_offsets();
            assert_eq!(&state.ram[0xfa8..0xfac], if module == 7 { &[0x55; 4] } else { &[0x40, 0, 0x40, 0] });
        }
    }

    #[test]
    fn system_owner_preserves_partial_words_and_reserved_msu_bytes() {
        let mut state = ZeldaState::new();
        for range in NATIVE_OWNED_WRAM.iter().filter(|r| r.owner == "SystemSignalsState") {
            state.ram[range.lo..=range.hi].fill(0xa5);
        }
        state.write_wram_word(0x14, 0x0701);
        state.write_wram_word(0x16, 0x0905);
        state.write_wram_word(0x648, 0x1301);
        state.write_wram_word(0x1db39, 0x2207);
        state.write_wram_word(0x1db65, 0x4433);
        state.sync_native_game_state_from_ram();
        assert_eq!(state.read_wram_image_word(0x14, 2), 0x0701);
        assert_eq!(state.read_wram_image_word(0x16, 2), 0x0905);
        assert_eq!(state.game_state.system_signals.apui00(), 1);
        assert_eq!(state.ram[0x649], 0x13);
        assert_eq!(state.ram[0x1db3a], 0x22);
        assert_eq!(state.game_state.system_signals.msu_resume_info(
            crate::game_state::MsuResumeSlot::Primary).offset, 0x0044_3300);
        assert_eq!(state.game_state.system_signals.msu_resume_info(
            crate::game_state::MsuResumeSlot::Alternate).actual_track, 7);
        let before = state.canonical_state_hash();
        for range in NATIVE_OWNED_WRAM.iter().filter(|r| r.owner == "SystemSignalsState") {
            assert!(state.ram[range.lo..=range.hi].iter().all(|&b| b == 0xa5));
            state.ram[range.lo..=range.hi].fill(0x5a);
        }
        assert_eq!(before, state.canonical_state_hash());
        for (offset, address) in [(0x1b20, 0x1db20), (0x1b60, 0x1db60)] {
            state.write_wram_word(address, 0x1234);
            assert_eq!(state.clear_intro_wram_block_columns(offset, offset - 2), offset - 2);
            assert_eq!(state.read_wram_image_word(address, 2), 0);
            assert_eq!(&state.ram[address..address + 2], &[0x5a; 2]);
        }
    }

    #[test]
    fn live_save_transfer_retires_resources_at_each_source_word() {
        let mut state = ZeldaState::new();
        state.game_state.inventory.player_resources.set_bombs(7);
        state.game_state.inventory.player_resources.magic.set_magic_power(41);
        state.ram[0xf343] = 0xa5;
        state.ram[0xf36e] = 0xa5;
        state.write_live_save_word(0xf342, 0x0901);
        assert_eq!(state.game_state.inventory.player_resources.bombs(), 9);
        assert_eq!(state.game_state.inventory.player_resources.magic.amount(), 41);
        assert_eq!(state.wram_image()[0xf342..0xf344], [1, 9]);
        assert_eq!(state.ram[0xf343], 0xa5);
        state.clear_live_save();
        assert_eq!(state.game_state.inventory.player_resources.bombs(), 0);
        assert_eq!(state.game_state.inventory.player_resources.magic.amount(), 0);
        assert_eq!(state.ram[0xf36e], 0xa5);
    }
}
