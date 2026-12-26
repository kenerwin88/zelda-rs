//! NMI latch, upload request, and thread-control helpers for `ZeldaState`.

use super::*;

impl ZeldaState {
    pub(crate) fn latch_nmi_update(&mut self) {
        self.display_core_mut().latch_nmi_update();
    }

    pub(crate) fn clear_nmi_update_latch(&mut self) {
        self.display_core_mut().clear_nmi_update_latch();
    }

    pub(crate) fn set_pending_nmi_subroutine(&mut self, value: u8) {
        self.display_core_mut().set_pending_nmi_subroutine(value);
    }

    pub(crate) fn clear_pending_nmi_subroutine(&mut self) {
        self.display_core_mut().clear_pending_nmi_subroutine();
    }

    pub(crate) fn take_pending_nmi_subroutine(&mut self) -> u8 {
        self.display_core_mut().take_pending_nmi_subroutine()
    }

    pub(crate) fn set_nmi_copy_packets_request(&mut self, value: u8) {
        self.display_core_mut().set_nmi_copy_packets_request(value);
    }

    pub(crate) fn request_nmi_copy_packets(&mut self) {
        self.display_core_mut().request_nmi_copy_packets();
    }

    pub(crate) fn clear_nmi_copy_packets_request(&mut self) {
        self.display_core_mut().clear_nmi_copy_packets_request();
    }

    pub(crate) fn activate_nmi_thread(&mut self) {
        self.display_core_mut().activate_nmi_thread();
    }

    pub(crate) fn deactivate_nmi_thread(&mut self) {
        self.display_core_mut().deactivate_nmi_thread();
    }

    pub(crate) fn set_nmi_thread_stack_pointer(&mut self, value: u16) {
        self.display_core_mut().set_nmi_thread_stack_pointer(value);
    }

    pub(crate) fn set_nmi_load_target_page(&mut self, value: u8) {
        self.display_core_mut().set_nmi_load_target_page(value);
    }

    pub(crate) fn set_nmi_load_target_address(&mut self, value: u16) {
        self.display_core_mut().set_nmi_load_target_address(value);
    }

    pub(crate) fn nmi_vram_packet_buffer(&self) -> &[u8] {
        self.game_state.display.nmi_vram_packet_buffer(&self.ram)
    }

    pub(crate) fn weather_vane_music_latch(&self) -> u8 {
        self.game_state.world.overworld.weather_vane.music_latch
    }

    pub(crate) fn set_weather_vane_music_latch(&mut self, value: u8) {
        self.game_state.world.overworld.weather_vane.set_music_latch(value);
    }
}
