//! 3D polyhedral (Triforce / crystal) helpers for `ZeldaState`.

use super::*;

impl ZeldaState {
    pub(crate) fn request_polyhedral_nmi_update(&mut self) {
        self.display_core_mut().request_polyhedral_nmi_update();
    }

    pub(crate) fn clear_pending_polyhedral_update(&mut self) {
        self.display_core_mut().clear_pending_polyhedral_update();
    }

    pub(crate) fn polyhedral_tile_buffer(&self) -> &[u8] {
        self.game_state.display.polyhedral_tile_buffer(&self.ram)
    }

    /// Run one polyhedral rasterization step when the main thread has armed it.
    pub(super) fn zelda_run_poly_loop(&mut self) {
        if self.game_state.ending.attract_scene.intro_did_run_step() != 0
            && self.game_state.display.nmi_thread_active
            && !self.game_state.display.has_pending_polyhedral_update()
        {
            self.poly_run_frame();
            self.attract_scene_mut().clear_intro_did_run_step();
            self.request_polyhedral_nmi_update();
        }
    }

    pub(super) fn clear_poly_thread_work_area(&mut self) {
        SystemWorkArea::clear_poly_thread_work_area(&mut self.ram);
        self.game_state.poly = crate::game_state::PolyState::load_from_ram(&self.ram);
    }

    pub(super) fn write_poly_thread_init_bytes(&mut self) {
        SystemWorkArea::write_poly_thread_bootstrap_bytes(&mut self.ram);
    }

    pub(crate) fn mark_poly_thread_go(&mut self) {
        self.attract_scene_mut().mark_intro_did_run_step();
    }
}
