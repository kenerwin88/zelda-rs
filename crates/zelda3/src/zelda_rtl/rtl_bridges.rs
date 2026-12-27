//! Typed state bridge accessors, canonical state hashing, and convenience mutators.

use super::*;

macro_rules! zelda_ppu_scroll_copy_methods {
    (
        $(
            fn $name:ident($($arg:ident: $ty:ty),*);
        )*
    ) => {
        $(
            pub(crate) fn $name(&mut self, $($arg: $ty),*) {
                self.ppu_scroll_copy_mut().$name($($arg),*);
            }
        )*
    };
}

macro_rules! zelda_world_camera_boundary_methods {
    (
        $(
            fn $name:ident($($arg:ident: $ty:ty),*) $(-> $ret:ty)?;
        )*
    ) => {
        $(
            pub(crate) fn $name(&mut self, $($arg: $ty),*) $(-> $ret)? {
                self.game_state.world.camera_boundaries.$name($($arg),*)
            }
        )*
    };
}

macro_rules! zelda_bridge_accessors {
    (
        $(
            $vis:vis fn $name:ident() -> $bridge:ident { $($target:tt)+ }
        )*
    ) => {
        $(
            $vis fn $name(&mut self) -> $bridge<'_> {
                $bridge::new(&mut self.$($target)+, &mut self.ram)
            }
        )*
    };
}


impl ZeldaState {
    /// Single definition of regression state (ledger schema 3, state domain v2).
    /// Hashes WRAM and SRAM, then explicit native owners/control fields using
    /// fixed-width little-endian bincode streamed into FNV-1a (no allocation).
    /// This is deliberately not a checkpoint or a hash of Rust memory layout.
    /// Excludes immutable assets/ROM, PPU/display queues, audio internals and
    /// most serde-skipped timing continuations. PCM is checked by the ledger.
    /// WRAM-backed native mirrors are excluded regardless of their refresh timing.
    pub fn canonical_state_hash(&self) -> u64 {
        struct Digest(u64);
        impl std::io::Write for Digest {
            fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
                for &byte in bytes {
                    self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(0x100000001b3);
                }
                Ok(bytes.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        use std::io::Write;
        let mut digest = Digest(0xcbf29ce484222325);
        digest.write_all(b"zelda3-state-v2").unwrap();
        digest.write_all(&self.wram_image()).unwrap();
        digest.write_all(&self.sram).unwrap();
        bincode::serialize_into(
            &mut digest,
            &(
                self.initialized,
                self.apply_links_movement_to_camera_called,
                self.wanted_zelda_features,
                self.previous_host_controller_input,
                self.dialogue_blk_index as u64,
                self.dialogue_font_blk_index as u64,
                self.dialogue_flags,
                &self.pacing,
                self.gloves_color,
            ),
        )
        .expect("regression state serialization");
        self.game_state.hash_non_wram_fields(&mut digest);
        digest.0
    }

    /// Player compatibility operations borrow only their remaining WRAM domain.
    pub(crate) fn follower_link_state_mut(&mut self) -> NativeFollowerLinkBridgeMut<'_> {
        NativeFollowerLinkBridgeMut::new(&mut self.game_state.player.follower_link, &mut self.ram)
    }

    zelda_bridge_accessors! {
pub(crate) fn special_exit_position_mut() -> NativeSpecialExitPositionBridgeMut {
            game_state.player.special_exit_position
        }
pub(crate) fn tile_detect_position_mut() -> NativeTileDetectionBridgeMut {
            game_state.player.tile_detection
        }
        pub(crate) fn ppu_scroll_copy_mut() -> NativePpuScrollCopyBridgeMut {
            game_state.display.ppu_scroll_copy
        }
        pub(crate) fn attract_scene_mut() -> NativeAttractSceneBridgeMut {
            game_state.ending.attract_scene
        }
pub(super) fn world_location_mut() -> NativeWorldLocationBridgeMut {
            game_state.world.location
        }
        pub(crate) fn world_scroll_mut() -> NativeWorldScrollBridgeMut {
            game_state.world.scroll
        }
pub(crate) fn world_transient_mut() -> NativeWorldTransientBridgeMut {
            game_state.world.transient
        }
pub(crate) fn overworld_scroll_delta_mut() -> NativeOverworldScrollDeltaBridgeMut {
            game_state.world.overworld.scroll_delta
        }
        pub(crate) fn overworld_entrance_mut() -> NativeOverworldEntranceBridgeMut {
            game_state.world.overworld.entrance
        }
        pub(crate) fn display_core_mut() -> NativeDisplayStateBridgeMut {
            game_state.display
        }
        pub(super) fn attract_vram_destination_bridge_mut() -> NativeAttractVramDestinationBridgeMut {
            game_state.display
        }
        pub(crate) fn messaging_text_mut() -> NativeDecodedMessageTextBridgeMut {
            game_state.messaging
        }
        pub(crate) fn palette_buffer_mut() -> NativePaletteBufferBridgeMut {
            game_state.display
        }
        pub(crate) fn palette_filter_mut() -> NativePaletteFilterBridgeMut {
            game_state.display
        }
        pub(crate) fn hud_mut() -> NativeHudStateBridgeMut {
            game_state.display
        }
pub(crate) fn intro_sword_mut() -> NativeIntroSwordBridgeMut {
            game_state.intro_sword
        }
        pub(crate) fn room_bounds_mut() -> NativeRoomBoundsBridgeMut {
            game_state.world.room_bounds
        }
        pub(super) fn vram_upload_mut() -> NativeVramUploadBufferBridgeMut {
            game_state.display
        }
pub(crate) fn effect_angle_scratch_mut() -> NativeEffectAngleScratchBridgeMut {
            game_state.effects.angle_scratch
        }
        pub(crate) fn quake_spell_scratch_mut() -> NativeQuakeSpellBridgeMut {
            game_state.effects.quake_spell
        }
        pub(crate) fn bombos_spell_scratch_mut() -> NativeBombosSpellBridgeMut {
            game_state.effects.bombos_spell
        }
        pub(crate) fn tower_seal_scratch_mut() -> NativeTowerSealBridgeMut {
            game_state.effects.tower_seal
        }
        pub(crate) fn blast_wall_scratch_mut() -> NativeBlastWallBridgeMut {
            game_state.effects.entrance_effects
        }
        pub(crate) fn skull_woods_fire_scratch_mut() -> NativeSkullWoodsFireBridgeMut {
            game_state.effects.entrance_effects
        }
        pub(crate) fn door_debris_mut() -> NativeDoorDebrisBridgeMut {
            game_state.sprites.ancilla_slots
        }
pub(crate) fn messaging_state_mut() -> NativeMessagingRuntimeBridgeMut {
            game_state.messaging
        }
pub(super) fn messaging_render_buffer_mut() -> NativeMessagingRenderBufferBridgeMut {
            game_state.messaging.render_buffer
        }
        pub(super) fn vwf_render_mut() -> NativeVwfRenderBridgeMut {
            game_state.messaging.vwf_render
        }
pub(super) fn select_file_menu_mut() -> NativeSelectFileMenuBridgeMut {
            game_state.messaging.select_file_menu
        }
        pub(crate) fn follower_state_mut() -> NativeFollowerRuntimeBridgeMut {
            game_state.sprites.follower_runtime
        }
pub(crate) fn ether_orbit_mut() -> NativeEtherOrbitBridgeMut {
            game_state.sprites.ether_orbit
        }
pub(crate) fn oam_state_mut() -> NativeOamStateBridgeMut {
            game_state.oam
        }
pub(crate) fn memorized_tile_mut() -> NativeMemorizedTileBridgeMut {
            game_state.memorized_tiles
        }
        pub(super) fn overworld_sprite_loaded_mut() -> NativeOverworldSpriteLoadedBridgeMut {
            game_state.sprites.overworld_sprite_loaded
        }
pub(crate) fn spotlight_hdma_mut() -> NativeSpotlightHdmaBridgeMut {
            game_state.display.spotlight_hdma
        }
        pub(crate) fn water_hdma_window_mut() -> NativeWaterHdmaWindowBridgeMut {
            game_state.display
        }
        pub(crate) fn overworld_map16_mut() -> NativeOverworldMap16BridgeMut {
            game_state.world.overworld.map16
        }
    }

    /// Observe the live magic owner at the original cost-check boundary.
    pub(crate) fn magic_consumption_level(&mut self) -> u8 {
        let magic = &mut self.game_state.inventory.player_resources.magic;
        magic.consumption_level()
    }

    pub(crate) fn set_ambient_sound_effect(&mut self, value: u8) {
        self.game_state.system_signals.set_ambient_sound_effect(value);
    }

    pub(crate) fn set_sound_effect_1(&mut self, value: u8) {
        crate::types::ww_check(0x12e, 1, "sound_effect_1", u32::from(value));
        self.game_state.system_signals.set_sound_effect_1(value);
    }

    pub(crate) fn set_sound_effect_2(&mut self, value: u8) {
        self.game_state.system_signals.set_sound_effect_2(value);
    }

    pub(crate) fn set_msu_volume(&mut self, value: u8) {
        self.game_state.system_signals.set_msu_volume(value);
    }

    pub(crate) fn set_sound_effect_1_word(&mut self, value: u16) {
        self.game_state.system_signals.set_sound_effect_1_word(value);
    }

    pub(crate) fn set_ambient_sound_effect_word(&mut self, value: u16) {
        self.game_state.system_signals
            .set_ambient_sound_effect_word(value);
    }

    pub(crate) fn clear_sound_effect_1(&mut self) {
        self.game_state.system_signals.clear_sound_effect_1();
    }

    pub(crate) fn clear_sound_effect_2(&mut self) {
        self.game_state.system_signals.clear_sound_effect_2();
    }

    pub(crate) fn clear_ambient_sound_effect(&mut self) {
        self.game_state.system_signals.clear_ambient_sound_effect();
    }

    pub(crate) fn increment_hud_update_flag(&mut self) -> u8 {
        self.game_state.system_signals.increment_hud_update_flag()
    }

    pub(crate) fn clear_hud_update_flag(&mut self) {
        self.game_state.system_signals.clear_hud_update_flag();
    }

    pub(crate) fn set_bugs_fixed(&mut self, value: u8) {
        self.game_state.system_signals.set_bugs_fixed(value);
    }

    pub(crate) fn clear_game_over_check_flag(&mut self) {
        self.game_state.system_signals.clear_game_over_check_flag();
    }

    pub(crate) fn clear_restart_check_flag(&mut self) {
        self.game_state.system_signals.clear_restart_check_flag();
    }

    pub(crate) fn set_restart_check_flag(&mut self, value: u8) {
        self.game_state.system_signals.set_restart_check_flag(value);
    }

    pub(crate) fn increment_game_over_check_flag(&mut self) {
        self.game_state.system_signals.increment_game_over_check_flag();
    }

    pub(super) fn set_compatibility_ram_byte(&mut self, offset: usize, value: u8) {
        self.write_wram_byte(offset, value);
    }

    /// Read the `$00BD` (`MENU_PREV_JOYPAD_H`) ROM scratch byte shared across
    /// HUD item menu gating, `Expand3To4High`, and `TileDetection_Execute`.
    pub(crate) fn menu_prev_joypad_h(&self) -> u8 {
        self.ram[crate::game_state::constants::MENU_PREV_JOYPAD_H]
    }

    /// Write the `$00BD..$00BE` (`MENU_PREV_JOYPAD_H`) ROM scratch word.
    pub(crate) fn set_menu_prev_joypad_scratch_word(&mut self, value: u16) {
        self.ram[crate::game_state::constants::MENU_PREV_JOYPAD_H] = value as u8;
        self.ram[crate::game_state::constants::MENU_PREV_JOYPAD_H + 1] = (value >> 8) as u8;
    }

    zelda_ppu_scroll_copy_methods! {
        fn set_mapbak_tm(value: u8);
        fn set_mapbak_ts(value: u8);
        fn set_mapbak_tm_word(value: u16);
        fn set_bg1_h_high(value: u8);
        fn set_bg1_h_copy(value: u16);
        fn set_bg1_v_copy(value: u16);
        fn set_bg2_h_copy(value: u16);
        fn set_bg2_v_copy(value: u16);
        fn set_bg1_h_copy2(value: u16);
        fn set_bg1_v_copy2(value: u16);
        fn set_bg2_h_copy2(value: u16);
        fn set_bg2_v_copy2(value: u16);
        fn set_bg3_h_copy2(value: u16);
        fn set_bg3_v_copy2(value: u16);
        fn set_bg3_v_copy2_low(value: u8);
        fn set_mode7_center_x(value: u16);
        fn set_mode7_center_y(value: u16);
        fn set_bg1_h_live_and_copy(value: u16);
        fn set_bg1_v_live_and_copy(value: u16);
        fn set_bg2_h_live_and_copy(value: u16);
        fn set_bg2_v_live_and_copy(value: u16);
        fn set_bg1_bg2_h_live_and_copy(value: u16);
        fn set_bg1_bg2_v_live_and_copy(value: u16);
        fn set_bg1_bg2_live_and_copy(bg2_h: u16, bg2_v: u16, bg1_h: u16, bg1_v: u16);
        fn cache_bg2_live_scroll_from(bg2_h: u16, bg2_v: u16);
        fn save_special_exit_bg2_live_scroll();
        fn save_exit_bg2_live_scroll();
        fn restore_special_exit_bg2_scroll_to_all_layers();
        fn restore_exit_bg2_scroll_to_all_layers();
        fn set_map_backup_scrolls(bg1_h: u16, bg2_h: u16, bg1_v: u16, bg2_v: u16);
        fn add_bg1_h_copy_low(value: u8);
        fn add_bg1_v_copy_low(value: u8);
        fn add_bg2_v_copy_low(value: u8);
        fn subtract_bg2_h_copy_low(value: u8);
        fn add_bg2_h_copy2_signed(value: i8);
        fn add_bg2_v_copy2_signed(value: i8);
        fn add_bg3_v_copy2_signed(value: i8);
        fn clear_bg1_scroll_subpixels();
        fn add_bg1_h_live_subpixel(subpixel: u16, scroll: u16);
        fn add_bg1_v_live_subpixel(subpixel: u16, scroll: u16);
        fn subtract_bg1_v_live_subpixel(value: u32);
        fn add_bg1_h_copy2_subpixel(subpixel: u16, scroll: u16);
        fn add_bg1_v_copy2_subpixel(subpixel: u16, scroll: u16);
        fn subtract_bg1_v_copy2_subpixel(subpixel: u16, scroll: u16);
        fn set_bg1_h_subpixel(value: u16);
        fn set_bg1_v_subpixel(value: u16);
        fn step_bg2_h_copy2_toward_cached();
        fn step_bg2_v_copy2_toward_cached();
        fn add_bg2_h_copy2(value: u16);
        fn add_bg2_v_copy2(value: u16);
        fn add_bg2_copy2_for_axis_signed(vertical: bool, value: i16);
        fn copy_bg1_live_to_ppu_copy();
        fn copy_live_to_ppu_copy();
        fn copy_bg2_live_to_bg1_live();
        fn copy_bg2_h_live_to_bg1_h_live();
        fn set_mapbak_main_tile_theme_index(value: u8);
        fn set_mapbak_sprite_graphics_index(value: u8);
        fn set_mapbak_aux_tile_theme_index(value: u8);
        fn set_mapbak_bg1_x_offset(value: u16);
        fn set_mapbak_bg1_y_offset(value: u16);
        fn set_mapbak_cgwsel_word(value: u16);
        fn set_mapbak_hdmaen(value: u8);
    }

    pub(crate) fn multiselect_choice(&self) -> MultiselectChoiceRead<'_> {
        MultiselectChoiceRead::new(
            &self.game_state.messaging.multiselect_choice,
            &self.game_state.messaging.runtime,
        )
    }

    pub(crate) fn inventory_item(&self, index: usize) -> u8 {
        match index {
            3 => self.game_state.inventory.player_resources.bombs(),
            15 => self
                .game_state
                .inventory
                .player_resources
                .equipped_bottle_index(),
            _ => self.game_state.inventory.items.inventory_item(index),
        }
    }

    pub(crate) fn set_main_module(&mut self, value: u8) {
        self.game_state.frame.set_main_module(value);
    }

    pub(crate) fn set_main_module_word(&mut self, value: u16) {
        self.game_state.frame.set_main_module_word(value);
    }

    pub(crate) fn set_submodule(&mut self, value: u8) {
        self.game_state.frame.set_submodule(value);
    }

    #[track_caller]
    pub(crate) fn increment_submodule(&mut self) {
        self.game_state.frame.increment_submodule();
    }

    #[track_caller]
    pub(crate) fn decrement_submodule(&mut self) {
        self.game_state.frame.decrement_submodule();
    }

    #[track_caller]
    pub(crate) fn set_subsubmodule(&mut self, value: u8) {
        self.game_state.frame.set_subsubmodule(value);
    }

    #[track_caller]
    pub(crate) fn increment_subsubmodule(&mut self) {
        self.game_state.frame.increment_subsubmodule();
    }

    #[track_caller]
    pub(crate) fn decrement_subsubmodule(&mut self) {
        self.game_state.frame.decrement_subsubmodule();
    }

    pub(crate) fn set_frame_counter(&mut self, value: u8) {
        self.game_state.frame.set_frame_counter(value);
    }

    pub(crate) fn increment_frame_counter(&mut self) {
        self.game_state.frame.increment_frame_counter();
    }

    pub(crate) fn clear_modal_pause_flag(&mut self) {
        self.game_state.frame.clear_modal_pause_flag();
    }

    pub(crate) fn set_modal_pause_flag(&mut self, value: u8) {
        self.game_state.frame.set_modal_pause_flag(value);
    }

    pub(crate) fn increment_modal_pause_flag(&mut self) -> u8 {
        self.game_state.frame.increment_modal_pause_flag()
    }

    zelda_world_camera_boundary_methods! {
        fn set_camera_y_coord_scroll_low(value: u16);
        fn set_camera_y_coord_scroll_hi(value: u16);
        fn set_camera_x_coord_scroll_low(value: u16);
        fn set_camera_x_coord_scroll_hi(value: u16);
        fn add_camera_scroll_for_axis(horizontal: bool, delta: i16) -> u16;
        fn set_camera_scroll_from_link_for_axis(horizontal: bool, value: u16);
        fn set_up_down_scroll_target(value: u16);
        fn set_up_down_scroll_target_end(value: u16);
        fn set_left_right_scroll_target(value: u16);
        fn set_left_right_scroll_target_end(value: u16);
        fn cache_scroll_targets();
        fn cache_camera_scroll();
        fn restore_scroll_targets_from_cached();
        fn set_overworld_scroll_up_counter(value: u16);
        fn set_overworld_scroll_down_counter(value: u16);
        fn set_overworld_scroll_left_counter(value: u16);
        fn set_overworld_scroll_right_counter(value: u16);
        fn set_overworld_scroll_counter_for_axis(ya: usize, value: u16);
        fn clear_opposed_scroll_counters(ya: usize);
        fn set_opposed_scroll_counter_pair(ya: usize, value: u16);
        fn set_special_exit_room_bounds(y_start: u16, y_end: u16, x_start: u16, x_end: u16);
        fn save_exit_room_bounds(y_start: u16, y_end: u16, x_start: u16, x_end: u16);
        fn copy_spexit_scroll_targets();
        fn copy_spexit_scroll_counters();
        fn restore_spexit_scroll_targets();
        fn restore_spexit_scroll_counters();
        fn copy_exit_scroll_targets();
        fn copy_exit_scroll_counters();
        fn restore_exit_scroll_targets();
        fn restore_exit_scroll_counters();
        fn save_spexit_camera_coords();
        fn save_exit_camera_coords();
        fn restore_exit_camera_scroll();
        fn restore_special_exit_camera_scroll();
        fn restore_camera_y_from_cached_indoor();
        fn restore_camera_x_from_cached_indoor();
        fn update_camera_hi_outdoor();
    }

    pub(crate) fn set_rng_seed(&mut self, value: u8) {
        self.game_state.world.region.set_rng_seed(value);
    }

    pub(crate) fn set_dark_world_region_index(&mut self, value: u8) {
        self.game_state.world.region.set_dark_world_region_index(value);
    }

    pub(crate) fn set_which_entrance(&mut self, value: u8) {
        self.game_state.world.region.set_which_entrance(value);
    }

    /// The ending's scene table stores `which_entrance` as a word; the high
    /// byte lands on the overworld hole-scan step, which has its own owner.
    pub(crate) fn set_which_entrance_word(&mut self, value: u16) {
        self.game_state.world.region.set_which_entrance(value as u8);
        self.world_transient_mut()
            .set_overworld_hole_scan_step((value >> 8) as u8);
    }

    pub(crate) fn clear_overlay_index_word(&mut self) {
        self.game_state.world.region.clear_overlay_index_word();
    }

    pub(crate) fn set_overlay_index_word(&mut self, value: u16) {
        self.game_state.world.region.set_overlay_index_word(value);
    }

    pub(crate) fn set_overlay_high(&mut self, value: u8) {
        self.game_state.world.region.set_overlay_high(value);
    }

    pub(crate) fn set_prev_screen_index_word(&mut self, value: u16) {
        self.game_state.world.region.set_prev_screen_index_word(value);
    }

    pub(crate) fn set_ow_entrance_value(&mut self, value: u16) {
        self.game_state.world.region.set_ow_entrance_value(value);
    }

    pub(crate) fn ow_entrance_value(&self) -> u16 {
        self.game_state.world.region.ow_entrance_value()
    }

    pub(crate) fn clear_custom_spell_animation(&mut self) {
        self.world_transient_mut().clear_custom_spell_animation();
    }

    pub(crate) fn set_custom_spell_animation_active(&mut self) {
        self.world_transient_mut()
            .set_custom_spell_animation_active();
    }

    pub(crate) fn set_flag_travel_bird(&mut self, value: u8) {
        // FLAG_TRAVEL_BIRD (0xaf4) is one byte but was modeled by TWO native fields:
        // world.travel_bird_flag (set here, no readers) and display.travel_bird_tile_offset
        // (read for the DMA tile source in misc.rs / has_travel_bird_tile_upload, and projected
        // LAST in GameState::write_to_ram). Writing world.travel_bird_flag let display's stale
        // copy re-project over the duck's per-frame cycling value (f533517, travel-bird duck).
        // Target the display field that actually owns the byte so the write survives.
        self.set_travel_bird_tile_offset(value);
    }

    pub(crate) fn clear_tile_interaction_shared_flag(&mut self) {
        self.world_transient_mut()
            .clear_tile_interaction_shared_flag();
    }

    pub(crate) fn clear_hud_floor_changed_timer(&mut self) {
        // HUD_FLOOR_CHANGED_TIMER (0x4a0) is owned by display.hud_tilemap (see
        // set_hud_floor_changed_timer / hud_floor_indicator), not world_transient. Clear the
        // low byte there so the write reaches RAM and is not re-clobbered by a stale projection.
        self.clear_floor_changed_timer_low();
    }

    pub(crate) fn cache_quadrant_fullsize_state(&mut self) {
        self.world_transient_mut().cache_quadrant_fullsize_state();
    }

    pub(crate) fn set_quadrant_fullsize_x(&mut self, value: u8) {
        self.world_transient_mut().set_quadrant_fullsize_x(value);
    }

    pub(crate) fn set_quadrant_fullsize_y(&mut self, value: u8) {
        self.world_transient_mut().set_quadrant_fullsize_y(value);
    }

    pub(crate) fn apply_reset_xy_quadrant_overrides(&mut self, reset_xy_flags: u16) {
        self.world_transient_mut()
            .apply_reset_xy_quadrant_overrides(reset_xy_flags);
    }

    pub(crate) fn set_overworld_map16_stripe_word(&mut self, index: usize, value: u16) {
        self.world_transient_mut()
            .set_overworld_map16_stripe_word(index, value);
    }

    pub(crate) fn birdtravel_status(&self) -> u8 {
        self.game_state.world.overworld.map_ui.birdtravel_status()
    }

    pub(crate) fn birdtravel_status_word(&self) -> u16 {
        self.game_state
            .world
            .overworld
            .map_ui
            .birdtravel_status_word()
    }

    pub(crate) fn set_birdtravel_status(&mut self, value: u8) {
        self.game_state.world.overworld.map_ui.set_birdtravel_status(value);
    }

    pub(crate) fn set_birdtravel_status_word(&mut self, value: u16) {
        self.game_state.world.overworld.map_ui
            .set_birdtravel_status_word(value);
    }

    pub(crate) fn and_birdtravel_status(&mut self, value: u8) {
        self.game_state.world.overworld.map_ui.and_birdtravel_status(value);
    }

    pub(crate) fn decrement_birdtravel_status(&mut self) {
        self.game_state.world.overworld.map_ui.decrement_birdtravel_status();
    }

    pub(crate) fn increment_birdtravel_status(&mut self) {
        self.game_state.world.overworld.map_ui.increment_birdtravel_status();
    }

    pub(crate) fn clear_bird_travel_stop_status(&mut self, slot: usize) {
        self.game_state.world.overworld.map_ui
            .clear_bird_travel_stop_status(slot);
    }

    pub(crate) fn increment_bird_travel_stop_status(&mut self, slot: usize) {
        self.game_state.world.overworld.map_ui
            .increment_bird_travel_stop_status(slot);
    }

    pub(crate) fn special_entrance_trigger(&self) -> u8 {
        self.game_state
            .world
            .overworld
            .entrance
            .special_entrance_trigger
    }

    pub(crate) fn set_special_entrance_trigger(&mut self, value: u8) {
        self.overworld_entrance_mut()
            .set_special_entrance_trigger(value);
    }

    pub(crate) fn clear_special_entrance_trigger(&mut self) {
        self.overworld_entrance_mut()
            .clear_special_entrance_trigger();
    }

    pub(crate) fn entrance_sequence_counter(&self) -> u8 {
        self.game_state.world.overworld.entrance.sequence_counter
    }

    pub(crate) fn set_entrance_sequence_counter(&mut self, value: u8) {
        self.overworld_entrance_mut().set_sequence_counter(value);
    }

    pub(crate) fn clear_entrance_sequence_counter(&mut self) {
        self.overworld_entrance_mut().clear_sequence_counter();
    }

    pub(crate) fn increment_entrance_sequence_counter(&mut self) -> u8 {
        self.overworld_entrance_mut().increment_sequence_counter()
    }

    pub(crate) fn decrement_entrance_sequence_counter(&mut self) -> u8 {
        self.overworld_entrance_mut().decrement_sequence_counter()
    }

    pub(crate) fn exit_screen_index(&self) -> u16 {
        self.game_state.world.overworld.exit.exit_screen
    }

    pub(crate) fn set_exit_screen_index(&mut self, value: u16) {
        self.game_state.world.overworld.exit.set_exit_screen(value);
    }

    pub(crate) fn special_exit_screen_index(&self) -> u16 {
        self.game_state.world.overworld.exit.special_exit_screen
    }

    pub(crate) fn set_special_exit_screen_index(&mut self, value: u16) {
        self.game_state.world.overworld.exit.set_special_exit_screen(value);
    }

    pub(crate) fn screen_transition_direction_bits(&self) -> u8 {
        self.game_state.world.overworld.transition.direction_bits()
    }

    pub(crate) fn screen_transition_direction_bits_word(&self) -> u16 {
        self.game_state
            .world
            .overworld
            .transition
            .direction_bits_word()
    }

    pub(crate) fn has_screen_transition_direction_bits(&self) -> bool {
        self.game_state
            .world
            .overworld
            .transition
            .has_direction_bits()
    }

    pub(crate) fn edge_transition_direction_bits(&self) -> u8 {
        self.game_state
            .world
            .overworld
            .transition
            .edge_direction_bits()
    }

    pub(crate) fn set_edge_transition_direction_bits(&mut self, value: u8) {
        self.game_state.world.overworld.transition
            .set_edge_direction_bits(value);
    }

    pub(crate) fn clear_edge_transition_direction_bits(&mut self) {
        self.game_state.world.overworld.transition.clear_edge_direction_bits();
    }

    pub(crate) fn set_screen_transition_direction_bits(&mut self, value: u8) {
        self.game_state.world.overworld.transition.set_direction_bits(value);
    }

    pub(crate) fn set_screen_transition_direction_bits_word(&mut self, value: u16) {
        self.game_state.world.overworld.transition
            .set_direction_bits_word(value);
    }

    pub(crate) fn clear_screen_transition_direction_bits(&mut self) {
        self.game_state.world.overworld.transition.clear_direction_bits();
    }

    pub(crate) fn clear_screen_transition_direction_bits_word(&mut self) {
        self.game_state.world.overworld.transition.clear_direction_bits_word();
    }

    pub(crate) fn and_screen_transition_direction_bits(&mut self, value: u8) {
        self.game_state.world.overworld.transition.and_direction_bits(value);
    }

    pub(crate) fn or_screen_transition_direction_bits(&mut self, value: u8) {
        self.game_state.world.overworld.transition.or_direction_bits(value);
    }

    pub(crate) fn transition_direction_enum(&self) -> u8 {
        self.game_state.world.overworld.transition.direction_enum()
    }

    pub(crate) fn set_transition_direction_enum(&mut self, value: u8) {
        self.game_state.world.overworld.transition.set_direction_enum(value);
    }

    pub(crate) fn screen_transition(&self) -> u8 {
        self.game_state
            .world
            .overworld
            .transition
            .screen_transition()
    }

    pub(crate) fn set_screen_transition(&mut self, value: u8) {
        self.game_state.world.overworld.transition.set_screen_transition(value);
    }

    pub(crate) fn set_screen_transition_word(&mut self, value: u16) {
        self.game_state.world.overworld.transition
            .set_screen_transition_word(value);
    }

    pub(crate) fn clear_screen_transition(&mut self) {
        self.game_state.world.overworld.transition.clear_screen_transition();
    }

    pub(crate) fn transition_counter(&self) -> u8 {
        self.game_state
            .world
            .overworld
            .transition
            .transition_counter
    }

    pub(crate) fn set_transition_counter(&mut self, value: u8) {
        self.game_state.world.overworld.transition
            .set_transition_counter(value);
    }

    pub(crate) fn increment_transition_counter(&mut self) -> u8 {
        self.game_state.world.overworld.transition
            .increment_transition_counter()
    }

    pub(crate) fn previous_screen_transition(&self) -> u8 {
        self.game_state
            .world
            .overworld
            .transition
            .previous_screen_transition
    }

    pub(crate) fn set_previous_screen_transition(&mut self, value: u8) {
        self.game_state.world.overworld.transition
            .set_previous_screen_transition(value);
    }

    pub(crate) fn set_screen_brightness(&mut self, value: u8) {
        self.display_core_mut().set_screen_brightness(value);
    }

    pub(crate) fn increment_screen_brightness(&mut self) -> u8 {
        self.display_core_mut().increment_screen_brightness()
    }

    pub(crate) fn decrement_screen_brightness(&mut self) -> u8 {
        self.display_core_mut().decrement_screen_brightness()
    }

    pub(crate) fn set_core_update_disable_flag(&mut self, value: u8) {
        self.display_core_mut().set_core_update_disable_flag(value);
    }

    pub(crate) fn set_core_update_disable_flag_word(&mut self, value: u16) {
        self.display_core_mut()
            .set_core_update_disable_flag_word(value);
    }

    pub(crate) fn clear_core_update_disable_flag(&mut self) {
        self.display_core_mut().clear_core_update_disable_flag();
    }

    pub(crate) fn increment_core_update_disable_flag(&mut self) -> u8 {
        self.display_core_mut().increment_core_update_disable_flag()
    }

    pub(crate) fn set_bg_mode(&mut self, value: u8) {
        self.display_core_mut().set_bg_mode(value);
    }

    pub(crate) fn set_main_screen_layers(&mut self, value: u8) {
        self.display_core_mut().set_main_screen_layers(value);
    }

    pub(crate) fn and_main_screen_layers(&mut self, value: u8) {
        self.display_core_mut().and_main_screen_layers(value);
    }

    pub(crate) fn or_main_screen_layers(&mut self, value: u8) {
        self.display_core_mut().or_main_screen_layers(value);
    }

    pub(crate) fn set_sub_screen_layers(&mut self, value: u8) {
        self.display_core_mut().set_sub_screen_layers(value);
    }

    pub(crate) fn clear_sub_screen_layers_word(&mut self) {
        self.display_core_mut().clear_sub_screen_layers_word();
    }

    pub(crate) fn and_sub_screen_layers(&mut self, value: u8) {
        self.display_core_mut().and_sub_screen_layers(value);
    }

    pub(crate) fn or_sub_screen_layers(&mut self, value: u8) {
        self.display_core_mut().or_sub_screen_layers(value);
    }

    pub(crate) fn set_layer_masks_word(&mut self, value: u16) {
        self.display_core_mut().set_layer_masks_word(value);
    }

    pub(crate) fn set_irq_control_flag(&mut self, value: u8) {
        self.display_core_mut().set_irq_control_flag(value);
    }

    pub(crate) fn set_vertical_irq_trigger(&mut self, value: u8) {
        self.display_core_mut().set_vertical_irq_trigger(value);
    }

    pub(crate) fn set_mosaic_copy(&mut self, value: u8) {
        self.display_core_mut().set_mosaic_copy(value);
    }

    pub(crate) fn set_mosaic_copy_from_level_or(&mut self, mask: u8) {
        self.display_core_mut().set_mosaic_copy_from_level_or(mask);
    }

    pub(crate) fn set_mosaic_level(&mut self, value: u8) {
        self.display_core_mut().set_mosaic_level(value);
    }

    pub(crate) fn clear_mosaic_level(&mut self) {
        self.display_core_mut().clear_mosaic_level();
    }

    pub(crate) fn clear_mosaic_level_word(&mut self) {
        self.display_core_mut().clear_mosaic_level_word();
    }

    pub(crate) fn increment_mosaic_level_by(&mut self, value: u8) -> u8 {
        self.display_core_mut().increment_mosaic_level_by(value)
    }

    pub(crate) fn decrement_mosaic_level_by(&mut self, value: u8) -> u8 {
        self.display_core_mut().decrement_mosaic_level_by(value)
    }

    pub(crate) fn set_mosaic_target_level(&mut self, value: u8) {
        self.display_core_mut().set_mosaic_target_level(value);
    }

    pub(crate) fn set_mosaic_target_level_word(&mut self, value: u16) {
        self.display_core_mut().set_mosaic_target_level_word(value);
    }

    pub(crate) fn clear_mosaic_target_level(&mut self) {
        self.display_core_mut().clear_mosaic_target_level();
    }

    pub(crate) fn clear_mosaic_target_level_word(&mut self) {
        self.display_core_mut().clear_mosaic_target_level_word();
    }

    pub(crate) fn set_mosaic_direction(&mut self, value: u8) {
        self.display_core_mut().set_mosaic_direction(value);
    }

    pub(crate) fn clear_mosaic_direction(&mut self) {
        self.display_core_mut().clear_mosaic_direction();
    }

    pub(crate) fn reset_bg_tile_animation_countdown(&mut self, value: u16) {
        self.display_core_mut()
            .reset_bg_tile_animation_countdown(value);
    }

    pub(crate) fn set_animated_tile_data_source_address(&mut self, value: u16) {
        self.display_core_mut()
            .set_animated_tile_data_source_address(value);
    }

    pub(crate) fn initialized_animated_tile_data_source(&self) -> bool {
        self.game_state.display.has_animated_tile_data_source()
    }

    pub(crate) fn sprite_workspace_mut(&mut self) -> NativeSpriteWorkspaceBridgeMut<'_> {
        NativeSpriteWorkspaceBridgeMut::new(
            &mut self.game_state.sprites.workspace,
            &mut self.game_state.sprites.overworld_sprite_presence,
            &mut self.ram,
        )
    }

    pub(super) fn clear_attract_low_work_area(&mut self) {
        self.flush_direct_native_states_to_ram();
        SystemWorkArea::clear_attract_low_work_area(&mut self.ram);
        self.reload_direct_native_states_from_ram();
        self.sync_native_game_state_from_ram();
    }

    pub(super) fn restore_link_safe_return_position(&mut self) {
        self.follower_link_state_mut()
            .restore_position_from_safe_return();
    }

    pub(super) fn set_link_z_coord_mirror_low_ff(&mut self) {
        self.follower_link_state_mut().force_z_mirror_low_ff();
    }

    pub(crate) fn set_travel_bird_tile_offset(&mut self, value: u8) {
        self.display_core_mut().set_travel_bird_tile_offset(value);
    }

    pub(crate) fn cache_exit_tile_themes(&mut self) {
        let overworld = self.game_state.world.palette_theme.overworld_tile_theme_index;
        let main = self.game_state.world.palette_theme.main_tile_theme_index();
        let aux = self.game_state.world.palette_theme.aux_tile_theme_index();
        let sprite = self.game_state.sprites.system.graphics_index();
        self.game_state
            .dungeon
            .entrance_backup
            .cache_exit_tile_themes(overworld, main, aux, sprite);
    }

    zelda_bridge_accessors! {
        pub(crate) fn dungeon_torch_mut() -> NativeDungeonTorchBridgeMut {
            game_state.dungeon.torch
        }
    }

    zelda_bridge_accessors! {
        pub(crate) fn dungeon_bg2_attributes_mut() -> NativeDungeonBg2AttributeBridgeMut {
            game_state.dungeon.bg2_attributes
        }
pub(crate) fn dungeon_environment_mut() -> NativeDungeonEnvironmentBridgeMut {
            game_state.dungeon.environment
        }
        pub(crate) fn dungeon_room_tilemaps_mut() -> NativeDungeonRoomTilemapBridgeMut {
            game_state.dungeon.room_tilemaps
        }
pub(crate) fn dungeon_room_effects_mut() -> NativeDungeonRoomEffectsBridgeMut {
            game_state.dungeon.room_effects
        }
        pub(crate) fn dungeon_room_parser_mut() -> NativeDungeonRoomParserBridgeMut {
            game_state.dungeon.room_parser
        }
pub(crate) fn scratch_word_mut() -> NativeDungeonScratchWordBridgeMut {
            game_state.dungeon.scratch_word
        }
        pub(crate) fn ending_scratch_mut() -> NativeDungeonScratchWordBridgeMut {
            game_state.dungeon.scratch_word
        }
    }

    pub(crate) fn dungeon_map_mut(&mut self) -> NativeDungeonMapDisplayBridgeMut<'_> {
        NativeDungeonMapDisplayBridgeMut::new(&mut self.game_state.dungeon_map_display, &mut self.ram, self.game_state.frame.main_module)
    }

    pub(crate) fn save_load_scratch_mut(&mut self) -> NativeSaveLoadTransferBridgeMut<'_> {
        NativeSaveLoadTransferBridgeMut::new(&mut self.game_state.save_load_transfer, &mut self.ram, self.game_state.frame.main_module)
    }

    /// Palette word read from ROM or a palette asset (baked constant data).
    pub(crate) fn set_main_color_asset(&mut self, index: usize, value: u16) {
        self.palette_buffer_mut().set_main_color_asset(index, value);
    }

    pub(crate) fn set_aux_color_asset(&mut self, index: usize, value: u16) {
        self.palette_buffer_mut().set_aux_color_asset(index, value);
    }

    /// Literal constant the game writes (0 clears, white fills, fixed colors).
    pub(crate) fn set_main_color_constant(&mut self, index: usize, value: u16) {
        self.palette_buffer_mut()
            .set_main_color_constant(index, value);
    }

    pub(crate) fn set_aux_color_constant(&mut self, index: usize, value: u16) {
        self.palette_buffer_mut()
            .set_aux_color_constant(index, value);
    }

    /// Copy one palette word between shadow banks, mirroring provenance.
    pub(crate) fn copy_color(
        &mut self,
        from: (zelda3_palette::Bank, usize),
        to: (zelda3_palette::Bank, usize),
    ) {
        self.palette_buffer_mut().copy_color(from, to);
    }

    /// Swap two palette words within one shadow bank, mirroring provenance.
    pub(crate) fn swap_colors(
        &mut self,
        a: (zelda3_palette::Bank, usize),
        b: (zelda3_palette::Bank, usize),
    ) {
        self.palette_buffer_mut().swap_colors(a, b);
    }

    /// Apply one of the game's pure palette transforms to a main-bank word
    /// range, updating shadow, RAM, and mirror with the same math.
    pub(crate) fn transform_main_range(
        &mut self,
        from_word: usize,
        to_word: usize,
        transform: crate::game_state::PaletteTransform,
    ) {
        self.palette_buffer_mut()
            .transform_main_range(from_word, to_word, transform);
    }

    pub(crate) fn clear_main_full(&mut self) {
        self.palette_buffer_mut().clear_main_full();
    }

    pub(crate) fn copy_aux_visible_from_tagged(
        &mut self,
        palette: &[u8],
        source: crate::game_state::PaletteSliceSource,
    ) {
        self.palette_buffer_mut()
            .copy_aux_visible_from_tagged(palette, source);
    }

    pub(crate) fn copy_aux_full_from_tagged(
        &mut self,
        palette: &[u8],
        source: crate::game_state::PaletteSliceSource,
    ) {
        self.palette_buffer_mut()
            .copy_aux_full_from_tagged(palette, source);
    }

    pub(crate) fn copy_main_full_from_tagged(
        &mut self,
        palette: &[u8],
        source: crate::game_state::PaletteSliceSource,
    ) {
        self.palette_buffer_mut()
            .copy_main_full_from_tagged(palette, source);
    }

    pub(crate) fn set_sp0l(&mut self, value: u8) {
        self.palette_buffer_mut().set_sp0l(value);
    }

    pub(crate) fn set_sp5l(&mut self, value: u8) {
        self.palette_buffer_mut().set_sp5l(value);
    }

    pub(crate) fn set_sp6l(&mut self, value: u8) {
        self.palette_buffer_mut().set_sp6l(value);
    }

    pub(crate) fn set_bg_tile_animation_countdown(&mut self, value: u16) {
        self.palette_buffer_mut()
            .set_bg_tile_animation_countdown(value);
    }

    pub(crate) fn set_countdown(&mut self, value: u8) {
        self.palette_filter_mut().set_countdown(value);
    }

    pub(crate) fn increment_countdown(&mut self) {
        self.palette_filter_mut().increment_countdown();
    }

    pub(crate) fn decrement_countdown(&mut self) {
        self.palette_filter_mut().decrement_countdown();
    }

    pub(crate) fn set_countdown_word(&mut self, value: u16) {
        self.palette_filter_mut().set_countdown_word(value);
    }

    pub(crate) fn set_darkening_or_lightening_screen(&mut self, value: u8) {
        self.palette_filter_mut()
            .set_darkening_or_lightening_screen(value);
    }

    pub(crate) fn xor_darkening_or_lightening_screen(&mut self, value: u8) {
        self.palette_filter_mut()
            .xor_darkening_or_lightening_screen(value);
    }

    pub(crate) fn set_darkening_or_lightening_screen_word(&mut self, value: u16) {
        self.palette_filter_mut()
            .set_darkening_or_lightening_screen_word(value);
    }

    pub(crate) fn set_color_math_control(&mut self, value: u8) {
        self.palette_filter_mut().set_color_math_control(value);
    }

    pub(crate) fn set_fixed_color_red(&mut self, value: u8) {
        self.palette_filter_mut().set_fixed_color_red(value);
    }

    pub(crate) fn or_fixed_color_red(&mut self, value: u8) {
        self.palette_filter_mut().or_fixed_color_red(value);
    }

    pub(crate) fn subtract_fixed_color_red(&mut self, value: u8) {
        self.palette_filter_mut().subtract_fixed_color_red(value);
    }

    pub(crate) fn set_fixed_color_green(&mut self, value: u8) {
        self.palette_filter_mut().set_fixed_color_green(value);
    }

    pub(crate) fn or_fixed_color_green(&mut self, value: u8) {
        self.palette_filter_mut().or_fixed_color_green(value);
    }

    pub(crate) fn subtract_fixed_color_green(&mut self, value: u8) {
        self.palette_filter_mut().subtract_fixed_color_green(value);
    }

    pub(crate) fn set_fixed_color_blue(&mut self, value: u8) {
        self.palette_filter_mut().set_fixed_color_blue(value);
    }

    pub(crate) fn or_fixed_color_blue(&mut self, value: u8) {
        self.palette_filter_mut().or_fixed_color_blue(value);
    }

    pub(crate) fn subtract_fixed_color_blue(&mut self, value: u8) {
        self.palette_filter_mut().subtract_fixed_color_blue(value);
    }

    pub(crate) fn or_fixed_color_component(&mut self, index: usize, value: u8) {
        self.palette_filter_mut()
            .or_fixed_color_component(index, value);
    }

    pub(crate) fn hud_state(&self) -> HudStateRead<'_> {
        HudStateRead::new(
            &self.game_state.display.hud_runtime,
            &self.game_state.display.hud_tilemap,
        )
    }

    pub(crate) fn set_super_bomb_indicator_timer(&mut self, value: u8) {
        self.hud_mut().set_super_bomb_indicator_timer(value);
    }

    pub(crate) fn set_super_bomb_indicator_counter(&mut self, value: u8) {
        self.hud_mut().set_super_bomb_indicator_counter(value);
    }

    pub(crate) fn set_is_doing_heart_animation(&mut self, value: u8) {
        self.hud_mut().set_is_doing_heart_animation(value);
    }

    pub(crate) fn clear_is_doing_heart_animation(&mut self) {
        self.hud_mut().clear_is_doing_heart_animation();
    }

    pub(crate) fn set_heart_refill_countdown(&mut self, value: u8) {
        self.hud_mut().set_heart_refill_countdown(value);
    }

    pub(crate) fn set_heart_refill_anim_subpos(&mut self, value: u8) {
        self.hud_mut().set_heart_refill_anim_subpos(value);
    }

    pub(crate) fn set_flashing_circle_timer(&mut self, value: u8) {
        self.hud_mut().set_flashing_circle_timer(value);
    }

    pub(crate) fn set_prev_joypad_h(&mut self, value: u8) {
        self.hud_mut().set_prev_joypad_h(value);
    }

    pub(crate) fn clear_prev_joypad_h(&mut self) {
        self.hud_mut().clear_prev_joypad_h();
    }

    pub(crate) fn set_equipment_menu_exit_state(&mut self, value: u8) {
        self.hud_mut().set_equipment_menu_exit_state(value);
    }

    pub(crate) fn set_bottle_menu_row(&mut self, value: u8) {
        self.hud_mut().set_bottle_menu_row(value);
    }

    pub(crate) fn decrement_bottle_menu_row(&mut self) -> u8 {
        self.hud_mut().decrement_bottle_menu_row()
    }

    pub(crate) fn set_tick_counter(&mut self, value: u8) {
        self.hud_mut().set_tick_counter(value);
    }

    pub(crate) fn set_hud_floor_changed_timer(&mut self, value: u16) {
        self.game_state
            .display
            .hud_tilemap
            .set_floor_changed_timer(value);
        write_le_u16(&mut self.ram, HUD_FLOOR_CHANGED_TIMER, value);
        self.debug_assert_hud_tilemap_matches_ram();
    }

    pub(crate) fn clear_floor_changed_timer_low(&mut self) {
        self.game_state
            .display
            .hud_tilemap
            .clear_floor_changed_timer_low();
        self.ram[HUD_FLOOR_CHANGED_TIMER] = 0;
        self.debug_assert_hud_tilemap_matches_ram();
    }

    pub(crate) fn set_hud_tile_word(&mut self, tile: usize, value: u16) {
        let offset = tile * 2;
        if offset + 1 < MOVING_WALL_REPLACEMENT_BUFFER - HUD_TILE_INDICES_BUFFER {
            self.game_state
                .display
                .hud_tilemap
                .set_tile_word(tile, value);
            write_le_u16(&mut self.ram, HUD_TILE_INDICES_BUFFER + offset, value);
            self.debug_assert_hud_tilemap_matches_ram();
        }
    }

    pub(crate) fn initialize_default_hud_inventory_order(&mut self, count: usize) {
        self.game_state
            .display
            .hud_inventory_order
            .initialize_default_order(count);
    }

    pub(crate) fn swap_hud_inventory_order_items(&mut self, old_pos: usize, new_pos: usize) {
        self.game_state
            .display
            .hud_inventory_order
            .swap_items(old_pos, new_pos);
    }

    pub(crate) fn pause_intro_triangle_motion(&mut self) {
        self.game_state.ending.intro_scene.pause_triangle_motion();
    }

    pub(crate) fn start_triforce_countdown(&mut self, value: u16) {
        self.game_state.ending.intro_scene.set_triforce_countdown(value);
    }

    pub(crate) fn decrement_triforce_countdown(&mut self) {
        self.game_state.ending.intro_scene.decrement_triforce_countdown();
    }

    pub(crate) fn clear_ending_palace_death_count_digit_step(&mut self) {
        self.game_state.ending.credits
            .clear_palace_death_count_digit_step();
    }

    pub(crate) fn advance_ending_palace_death_count_digit_step(&mut self) {
        self.game_state.ending.credits
            .advance_palace_death_count_digit_step();
    }

    pub(crate) fn set_ending_death_count_digit_tile_base(&mut self, value: u16) {
        self.game_state.ending.credits
            .set_death_count_digit_tile_base(value);
    }

    pub(crate) fn set_aux_bg_subset_pack(&mut self, index: usize, value: u8) {
        self.game_state
            .world
            .palette_theme
            .set_aux_bg_subset(index, value);
        self.ram[AUX_BG_SUBSET_0 + index] = value;
    }

    pub(crate) fn copy_to_primary_decompression_buffer(&mut self, data: &[u8]) {
        GraphicsDecompressionScratch::copy_to_primary_buffer(&mut self.ram, data);
    }

    pub(crate) fn animated_tile_dma_source_bytes(&self) -> &[u8] {
        self.game_state
            .display
            .animated_tile_dma_source_bytes(&self.ram)
    }

    pub(crate) fn secondary_stripe_upload_buffer(&self) -> &[u8] {
        self.game_state
            .display
            .secondary_stripe_upload_buffer(&self.ram)
    }

    pub(crate) fn background_character_buffer(&self) -> &[u8] {
        self.game_state
            .display
            .background_character_buffer(&self.ram)
    }

    pub(crate) fn background_character_secondary_buffer(&self) -> &[u8] {
        self.game_state
            .display
            .background_character_secondary_buffer(&self.ram)
    }

    pub(crate) fn background_character_half_buffer(&self) -> &[u8] {
        self.game_state
            .display
            .background_character_half_buffer(&self.ram)
    }

    pub(crate) fn intro_actor(&self, slot: usize) -> IntroActorRead<'_> {
        IntroActorRead::new(&self.game_state.ending.intro_actors, slot)
    }

    pub(crate) fn poly_runtime_mut(&mut self) -> &mut PolyRuntimeState {
        &mut self.game_state.poly.runtime
    }

    pub(crate) fn set_poly_bitmap_word(&mut self, offset: usize, value: u16) {
        crate::types::write_le_u16(&mut self.ram, offset, value);
    }

    pub(crate) fn blend_poly_bitmap_word(&mut self, offset: usize, color: u16, mask: u16) {
        let current = crate::types::read_le_u16(&self.ram, offset);
        crate::types::write_le_u16(&mut self.ram, offset, current ^ ((current ^ color) & mask));
    }

    pub(crate) fn clear_poly_buffer(&mut self) {
        let base = crate::game_state::constants::POLYHEDRAL_BUFFER;
        self.ram[base..base + 0x800].fill(0);
    }

    pub(crate) fn intro_actor_mut(&mut self, slot: usize) -> IntroActorMut<'_> {
        IntroActorMut::new(&mut self.game_state.ending.intro_actors, slot)
    }

    pub(crate) fn quake_bolt_mut(&mut self, slot: usize) -> NativeQuakeBoltBridgeMut<'_> {
        NativeQuakeBoltBridgeMut::new(
            &mut self.game_state.effects.quake_bolts,
            &mut self.ram,
            slot,
        )
    }

    pub(crate) fn happiness_pond_rupee_mut(
        &mut self,
        slot: usize,
    ) -> NativeHappinessPondRupeeBridgeMut<'_> {
        NativeHappinessPondRupeeBridgeMut::new(
            &mut self.game_state.effects.happiness_pond_rupees,
            &mut self.ram,
            slot,
        )
    }

    #[cfg(test)]
    pub(crate) fn bird_travel_destination(
        &self,
        slot: usize,
    ) -> crate::game_state::BirdTravelDestinationState {
        self.game_state
            .world
            .overworld
            .bird_travel_destinations
            .destination(slot)
    }

    pub(crate) fn set_bird_travel_destination(&mut self, slot: usize, x: u16, y: u16) {
        self.game_state
            .world
            .overworld
            .bird_travel_destinations
            .set_destination(slot, x, y);
    }

    pub(crate) fn clear_bird_travel_destination(&mut self, slot: usize) {
        self.game_state
            .world
            .overworld
            .bird_travel_destinations
            .clear_destination(slot);
    }

    pub(crate) fn moldorm_history_mut(&mut self, slot: usize) -> NativeMoldormHistoryBridgeMut<'_> {
        NativeMoldormHistoryBridgeMut::new(
            &mut self.game_state.effects.sprite_histories,
            &mut self.ram,
            slot,
        )
    }

    pub(crate) fn beamos_laser_history_mut(
        &mut self,
        slot: usize,
    ) -> NativeBeamosLaserHistoryBridgeMut<'_> {
        NativeBeamosLaserHistoryBridgeMut::new(
            &mut self.game_state.effects.sprite_histories,
            &mut self.ram,
            slot,
        )
    }

    pub(crate) fn lanmola_segment_motion_mut(
        &mut self,
        slot: usize,
    ) -> NativeLanmolaSegmentMotionBridgeMut<'_> {
        NativeLanmolaSegmentMotionBridgeMut::new(
            &mut self.game_state.effects.sprite_histories,
            &mut self.ram,
            slot,
        )
    }

    pub(crate) fn lanmola_flat_trail_entry(&self, slot: usize) -> LanmolaFlatTrailEntry {
        lanmola_flat_trail_entry_from_ram(&self.ram, slot)
    }

    pub(crate) fn draw_scratch_position_mut(
        &mut self,
    ) -> NativeSpriteDrawWorkPositionBridgeMut<'_> {
        NativeSpriteDrawWorkPositionBridgeMut::new(
            &mut self.game_state.sprites.draw_hitbox_work,
            &mut self.ram,
        )
    }

    pub(crate) fn hitbox_scratch_offset_mut(
        &mut self,
    ) -> NativeSpriteHitboxWorkOffsetBridgeMut<'_> {
        NativeSpriteHitboxWorkOffsetBridgeMut::new(
            &mut self.game_state.sprites.draw_hitbox_work,
            &mut self.ram,
        )
    }

    pub(crate) fn set_messaging_render_buffer_word(&mut self, index: usize, value: u16) {
        self.messaging_render_buffer_mut().set_word(index, value);
    }

    pub(crate) fn set_messaging_render_buffer_word_at_byte_offset(
        &mut self,
        byte_offset: usize,
        value: u16,
    ) {
        self.messaging_render_buffer_mut()
            .set_word_at_byte_offset(byte_offset, value);
    }

    pub(crate) fn xor_messaging_render_buffer_mask(&mut self, offset: usize, mask: u8) {
        self.messaging_render_buffer_mut().xor_mask(offset, mask);
    }

    pub(crate) fn clear_messaging_render_buffer_mask(&mut self, offset: usize, mask: u8) {
        self.messaging_render_buffer_mut().clear_mask(offset, mask);
    }

    pub(crate) fn fill_messaging_render_buffer_word_range(
        &mut self,
        start_index: usize,
        count: usize,
        value: u16,
    ) {
        self.messaging_render_buffer_mut()
            .fill_word_range(start_index, count, value);
    }

    pub(crate) fn arrghus_puff_home_position(&self, puff_slot: usize) -> BossHomePositionRead {
        // Puff homes reuse the overlord work bank, offset by seven slots.
        // Read the current bytes; BossHomePositionRead keeps a value snapshot.
        use crate::game_state::constants::{
            OVERLORD_GEN1, OVERLORD_GEN3, OVERLORD_X_LO, OVERLORD_Y_LO,
        };
        let s = puff_slot + 7;
        BossHomePositionRead::from_xy_bytes(
            self.ram[OVERLORD_X_LO + s],
            self.ram[OVERLORD_Y_LO + s],
            self.ram[OVERLORD_GEN1 + s],
            self.ram[OVERLORD_GEN3 + s],
        )
    }

    pub(crate) fn armos_knight_home_position(&self, slot: usize) -> BossHomePositionRead {
        // The coordinator and Arrghus puffs share the overlord work bytes.
        let slot_view = self.overlord_slot_view(slot);
        BossHomePositionRead::from_xy_bytes(
            slot_view.x_high(),
            slot_view.y_high(),
            slot_view.gen2(),
            slot_view.floor(),
        )
    }

    pub(crate) fn armos_knight_home_position_mut(
        &mut self,
        slot: usize,
    ) -> ArmosKnightHomePositionMut<'_> {
        ArmosKnightHomePositionMut::new(&mut self.ram, slot)
    }

/// Byte extent of the SAVELOAD_HDMA_TABLE scratch region (0x1b00..0x1cd0).
    /// This is a save-time scratch buffer: `save_snes_state` projects the live
    /// spotlight dynamic table into it so the loader can rebuild HDMA_TABLE_DYNAMIC.
    /// Outside a save it has no behavioral meaning, but the checkpoint stores
    /// whatever the projection wrote, so a resumed run's WRAM at 0x1b00 differs
    /// from a from-scratch run. Capturing/restoring the pristine bytes makes resume
    /// byte-faithful without affecting the dynamic-table reconstruction (which has
    /// already happened via restore_spotlight_hdma_from_saveload_buffer +
    /// sync_native_game_state_from_ram by the time we overwrite this region back).
    pub const SAVELOAD_HDMA_SCRATCH_LEN: usize = SpotlightHdmaState::SAVELOAD_SCRATCH_LEN;

    /// Byte extent of the live spotlight HDMA dynamic table (0x1dba0, 240 words).
    /// The C-style saveload reconstructs the native spotlight dynamic table from
    /// the LOSSY SAVELOAD_HDMA_TABLE projection (only 224 words round-trip, and the
    /// native sync re-derives entries), so a resumed run's native spotlight backing
    /// can differ from a continuous run. We capture the live table bytes and, on
    /// load, both restore them to RAM and re-sync the native model directly from
    /// them, making the spotlight backing byte-faithful.
    pub const HDMA_DYNAMIC_TABLE_LEN: usize = SpotlightHdmaState::DYNAMIC_TABLE_LEN;
}
