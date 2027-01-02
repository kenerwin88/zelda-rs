//! Iris/spotlight HDMA table accessors for `ZeldaState`.

use super::*;

impl ZeldaState {
    pub(crate) fn set_spotlight_window_state(&mut self, value: u16) {
        self.spotlight_hdma_mut().set_window_state(value);
    }

    pub(crate) fn set_spotlight_window_radius(&mut self, value: u16) {
        self.spotlight_hdma_mut().set_window_radius(value);
    }

    pub(crate) fn set_spotlight_window_y_buffer(&mut self, value: u16) {
        self.spotlight_hdma_mut().set_window_y_buffer(value);
    }

    pub(crate) fn decrement_spotlight_window_y_buffer(&mut self) -> u16 {
        self.spotlight_hdma_mut().decrement_window_y_buffer()
    }

    pub(crate) fn set_spotlight_window_radius_byte(&mut self, value: u8) {
        self.spotlight_hdma_mut().set_window_radius_byte(value);
    }

    pub(crate) fn set_spotlight_window_state_byte(&mut self, value: u8) {
        self.spotlight_hdma_mut().set_window_state_byte(value);
    }

    pub(crate) fn set_spotlight_window_y_buffer_byte(&mut self, value: u8) {
        self.spotlight_hdma_mut().set_window_y_buffer_byte(value);
    }

    pub(crate) fn increment_spotlight_window_y_buffer_byte(&mut self) {
        self.spotlight_hdma_mut().increment_window_y_buffer_byte();
    }

    pub(crate) fn shr_spotlight_window_radius_byte(&mut self, shift: u8) {
        self.spotlight_hdma_mut().shr_window_radius_byte(shift);
    }

    pub(crate) fn add_spotlight_window_radius_byte(&mut self, value: u8) {
        self.spotlight_hdma_mut().add_window_radius_byte(value);
    }
}

impl crate::zelda_rtl::DisplayUpdate<'_> {
    pub(crate) fn set_spotlight_y_lower(&mut self, value: u16) {
        self.spotlight_hdma_mut().set_y_lower(value);
    }

    pub(crate) fn set_spotlight_y_upper(&mut self, value: u16) {
        self.spotlight_hdma_mut().set_y_upper(value);
    }

    pub(crate) fn set_spotlight_window_x_center(&mut self, value: u16) {
        self.spotlight_hdma_mut().set_window_x_center(value);
    }
}
