//! Visible display state shared by gameplay and rendering.
pub type ScanlineFrame = [ScanlineRegs; 224];

/// One visible row, in capture digest order. Row zero is the top of the screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ScanlineRegs {
    /// Window 1 left boundary (column index, inclusive).
    pub window1_left: u8,
    /// Window 1 right boundary (column index, inclusive).
    pub window1_right: u8,
    /// Window 2 left boundary (column index, inclusive).
    pub window2_left: u8,
    /// Window 2 right boundary (column index, inclusive).
    pub window2_right: u8,
    /// Main-screen layer-enable register (TM/$212C) for this scanline.
    /// Bits: 0=BG1, 1=BG2, 2=BG3, 3=BG4, 4=OBJ.
    pub screen_enabled_main: u8,
    /// Per-BG horizontal scroll for this scanline.
    pub bg_h_scroll: [u16; 4],
    /// Per-BG vertical scroll for this scanline.
    pub bg_v_scroll: [u16; 4],
    /// Mode 7 matrix for this scanline.
    pub mode7_matrix: [i16; 8],
    /// INIDISP was still forced blank when this visible scanline began.
    pub forced_blank: bool,
}
