//! Short-lived access to one native subsystem and its compatibility writes.
//! Rules that need no WRAM writes live on the native type itself.

use super::*;

// Keep the raw compatibility image private to this module. Gameplay code
// can only publish changes through the corresponding typed writers.
macro_rules! define_updates {
    ($($update:ident, $state:ident, $borrow:ident, $field:ident;)+) => {
        $(
            pub(crate) struct $update<'a> {
                pub(super) state: &'a mut crate::game_state::$state,
                ram: &'a mut [u8],
            }
        )+
        impl ZeldaState {
            $(
                pub(crate) fn $borrow(&mut self) -> $update<'_> {
                    $update { state: &mut self.game_state.$field, ram: &mut self.ram }
                }
            )+
        }
    }
}

define_updates! {
    DisplayUpdate, DisplayState, display_update, display;
    DungeonUpdate, DungeonState, dungeon_update, dungeon;
    EndingUpdate, EndingState, ending_update, ending;
    MemorizedTileUpdate, MemorizedTileState, memorized_tiles_update, memorized_tiles;
    MessagingUpdate, MessagingState, messaging_update, messaging;
    OamUpdate, OamState, oam_update, oam;
    PlayerUpdate, PlayerState, player_update, player;
    SpriteUpdate, SpriteState, sprite_update, sprites;
    WorldUpdate, WorldState, world_update, world;
}

impl DisplayUpdate<'_> {
    pub(super) fn display_core_mut(&mut self) -> NativeDisplayStateBridgeMut<'_> {
        NativeDisplayStateBridgeMut::new(self.state, self.ram)
    }

    pub(super) fn palette_buffer_mut(&mut self) -> NativePaletteBufferBridgeMut<'_> {
        NativePaletteBufferBridgeMut::new(self.state, self.ram)
    }

    pub(super) fn palette_filter_mut(&mut self) -> NativePaletteFilterBridgeMut<'_> {
        NativePaletteFilterBridgeMut::new(self.state, self.ram)
    }

    pub(super) fn spotlight_hdma_mut(&mut self) -> NativeSpotlightHdmaBridgeMut<'_> {
        NativeSpotlightHdmaBridgeMut::new(&mut self.state.spotlight_hdma, self.ram)
    }

    pub(super) fn vram_upload_mut(&mut self) -> NativeVramUploadBufferBridgeMut<'_> {
        NativeVramUploadBufferBridgeMut::new(self.state, self.ram)
    }

    pub(super) fn water_hdma_window_mut(&mut self) -> NativeWaterHdmaWindowBridgeMut<'_> {
        NativeWaterHdmaWindowBridgeMut::new(self.state, self.ram)
    }
}

impl DungeonUpdate<'_> {
    pub(super) fn dungeon_bg2_attributes_mut(&mut self) -> NativeDungeonBg2AttributeBridgeMut<'_> {
        NativeDungeonBg2AttributeBridgeMut::new(&mut self.state.bg2_attributes, self.ram)
    }

    pub(super) fn dungeon_room_effects_mut(&mut self) -> NativeDungeonRoomEffectsBridgeMut<'_> {
        NativeDungeonRoomEffectsBridgeMut::new(&mut self.state.room_effects, self.ram)
    }

    pub(super) fn dungeon_room_tilemaps_mut(&mut self) -> NativeDungeonRoomTilemapBridgeMut<'_> {
        NativeDungeonRoomTilemapBridgeMut::new(&mut self.state.room_tilemaps, self.ram)
    }

    pub(super) fn dungeon_torch_mut(&mut self) -> NativeDungeonTorchBridgeMut<'_> {
        NativeDungeonTorchBridgeMut::new(&mut self.state.torch, self.ram)
    }
}

impl EndingUpdate<'_> {
    pub(super) fn attract_scene_mut(&mut self) -> NativeAttractSceneBridgeMut<'_> {
        NativeAttractSceneBridgeMut::new(&mut self.state.attract_scene, self.ram)
    }
}

impl MemorizedTileUpdate<'_> {
    pub(super) fn memorized_tile_mut(&mut self) -> NativeMemorizedTileBridgeMut<'_> {
        NativeMemorizedTileBridgeMut::new(self.state, self.ram)
    }
}

impl MessagingUpdate<'_> {
    pub(super) fn messaging_render_buffer_mut(
        &mut self,
    ) -> NativeMessagingRenderBufferBridgeMut<'_> {
        NativeMessagingRenderBufferBridgeMut::new(&mut self.state.render_buffer, self.ram)
    }

    pub(super) fn vwf_render_mut(&mut self) -> NativeVwfRenderBridgeMut<'_> {
        NativeVwfRenderBridgeMut::new(&mut self.state.vwf_render, self.ram)
    }
}

/// Declaration order matches the region bases, limits and fallback tables.
#[derive(Clone, Copy)]
pub(crate) enum OamRegion {
    A,
    B,
    C,
    D,
    E,
    F,
}

impl OamUpdate<'_> {
    pub(super) fn oam_state_mut(&mut self) -> NativeOamStateBridgeMut<'_> {
        NativeOamStateBridgeMut::new(self.state, self.ram)
    }
}

impl PlayerUpdate<'_> {
    pub(super) fn follower_link_state_mut(&mut self) -> NativeFollowerLinkBridgeMut<'_> {
        NativeFollowerLinkBridgeMut::new(&mut self.state.follower_link, self.ram)
    }

    pub(super) fn tile_detect_position_mut(&mut self) -> NativeTileDetectionBridgeMut<'_> {
        NativeTileDetectionBridgeMut::new(&mut self.state.tile_detection, self.ram)
    }
}

impl SpriteUpdate<'_> {
    pub(super) fn ancilla(&self, slot: usize) -> AncillaRef<'_> {
        self.state.ancilla_slots.slot(slot)
    }

    pub(super) fn ancilla_mut(&mut self, slot: usize) -> AncillaMut<'_> {
        self.state.ancilla_slots.slot_mut(self.ram, slot)
    }

    pub(super) fn cached_sprite_slot_mut(
        &mut self,
        slot: usize,
    ) -> NativeCachedSpriteBridgeMut<'_> {
        NativeCachedSpriteBridgeMut::new(
            &mut self.state.cached_sprites,
            &mut self.state.sprite_slots,
            &mut self.state.system,
            self.ram,
            slot,
        )
    }

    pub(super) fn draw_scratch_position_mut(
        &mut self,
    ) -> NativeSpriteDrawWorkPositionBridgeMut<'_> {
        NativeSpriteDrawWorkPositionBridgeMut::new(&mut self.state.draw_hitbox_work, self.ram)
    }

    pub(super) fn follower_state_mut(&mut self) -> NativeFollowerRuntimeBridgeMut<'_> {
        NativeFollowerRuntimeBridgeMut::new(&mut self.state.follower_runtime, self.ram)
    }

    pub(super) fn sprite(&self, slot: usize) -> SpriteRef<'_> {
        self.state.sprite_slots.slot(slot)
    }

    pub(super) fn sprite_mut(&mut self, slot: usize) -> SpriteMut<'_> {
        self.state.sprite_slots.slot_mut(self.ram, slot)
    }

    pub(super) fn sprite_system_mut(&mut self) -> NativeSpriteSystemBridgeMut<'_> {
        NativeSpriteSystemBridgeMut::new(
            &mut self.state.system,
            &mut self.state.sprite_slots,
            self.ram,
        )
    }

    pub(super) fn sprite_workspace_mut(&mut self) -> NativeSpriteWorkspaceBridgeMut<'_> {
        NativeSpriteWorkspaceBridgeMut::new(
            &mut self.state.workspace,
            &mut self.state.overworld_sprite_presence,
            self.ram,
        )
    }
}

impl WorldUpdate<'_> {
    pub(super) fn world_transient_mut(&mut self) -> NativeWorldTransientBridgeMut<'_> {
        NativeWorldTransientBridgeMut::new(&mut self.state.transient, self.ram)
    }
}
