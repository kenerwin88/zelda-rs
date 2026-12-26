//! Display metadata types shared with the modern renderer.

/// Dynamic BG3 VWF glyph placement in message-buffer pixel space.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Bg3VwfGlyphRun {
    pub glyph_code: u16,
    pub origin_tile_number: u16,
    pub x: i16,
    pub y: i16,
    pub width: u8,
}

pub struct LoadFuncState<'a> {
    pub(crate) p: &'a [u8],
    pub(crate) pos: usize,
}

impl<'a> LoadFuncState<'a> {
    pub fn new(p: &'a [u8]) -> Self {
        Self { p, pos: 0 }
    }

    pub fn remaining(&self) -> usize {
        self.p.len().saturating_sub(self.pos)
    }
}
