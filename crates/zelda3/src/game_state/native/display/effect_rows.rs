//! Shared scanline data. A mirror warp can reuse a perspective or window
//! source, so the active effect determines how to interpret the same bits.
use super::*;

const VISIBLE: usize = 224;
const ROWS: usize = 240;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct WindowSpan {
    pub left: u8,
    pub right: u8,
}

impl WindowSpan {
    pub const FULL: Self = Self {
        left: 0,
        right: 255,
    };
    pub const CLOSED: Self = Self {
        left: 255,
        right: 0,
    };

    pub fn clipped(left: u8, right: u8) -> Self {
        if left == 255 && right == 255 {
            Self::CLOSED
        } else {
            Self { left, right }
        }
    }

    fn word(self) -> u16 {
        u16::from_le_bytes([self.left, self.right])
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct EffectRows([u16; ROWS]);

impl Default for EffectRows {
    fn default() -> Self {
        Self([0; ROWS])
    }
}

// Retain the length-prefixed sequence used by older binary checkpoints.
impl serde::Serialize for EffectRows {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.as_slice().serialize(serializer)
    }
}

impl<'de> serde::Deserialize<'de> for EffectRows {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let words = Vec::<u16>::deserialize(deserializer)?;
        words
            .try_into()
            .map(Self)
            .map_err(|_: Vec<u16>| serde::de::Error::custom("expected 240 effect rows"))
    }
}

impl EffectRows {
    pub(crate) const BYTE_LEN: usize = ROWS * 2;

    pub(crate) fn owned_byte(&self, address: usize) -> Option<u8> {
        let offset = address.checked_sub(HDMA_TABLE_DYNAMIC)?;
        Some(self.0.get(offset / 2)?.to_le_bytes()[offset % 2])
    }

    pub(crate) fn write_owned_byte(&mut self, address: usize, value: u8) -> bool {
        let offset = address.wrapping_sub(HDMA_TABLE_DYNAMIC);
        let Some(word) = self.0.get_mut(offset / 2) else {
            return false;
        };
        let mut bytes = word.to_le_bytes();
        bytes[offset % 2] = value;
        *word = u16::from_le_bytes(bytes);
        true
    }

    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        Self(std::array::from_fn(|y| {
            read_le_u16(ram, HDMA_TABLE_DYNAMIC + y * 2)
        }))
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        self.project(ram, HDMA_TABLE_DYNAMIC, ROWS);
    }

    fn project<R: RamTarget + ?Sized>(&self, ram: &mut R, base: usize, count: usize) {
        for (y, &word) in self.0[..count].iter().enumerate() {
            ram.write_word(base + y * 2, word);
        }
    }

    pub(crate) fn backup_visible(&self, ram: &mut [u8]) {
        self.project(ram, SAVELOAD_HDMA_TABLE, VISIBLE);
    }

    pub(crate) fn restore_visible_before_import(ram: &mut [u8]) {
        // Preserve the loaded snapshot's last 16 rows, including nonzero padding.
        ram.copy_within(
            SAVELOAD_HDMA_TABLE..SAVELOAD_HDMA_TABLE + VISIBLE * 2,
            HDMA_TABLE_DYNAMIC,
        );
    }

    pub(crate) fn restore_checkpoint(&mut self, bytes: &[u8]) {
        for (word, pair) in self.0.iter_mut().zip(bytes.chunks_exact(2)) {
            *word = u16::from_le_bytes([pair[0], pair[1]]);
        }
    }

    pub(crate) fn finish_spotlight(&mut self, ram: &mut [u8]) {
        self.0[VISIBLE..].fill(0);
        self.project(ram, RESERVED_HDMA_TABLE, VISIBLE);
    }

    pub(crate) fn sample(&self, y: usize) -> u16 {
        self.0[y]
    }

    pub(crate) fn compatibility_bytes(&self, start: usize) -> Vec<u8> {
        self.0[start..]
            .iter()
            .flat_map(|word| word.to_le_bytes())
            .collect()
    }

    pub(crate) fn set_window(&mut self, y: usize, span: WindowSpan) {
        if let Some(word) = self.0.get_mut(y) {
            *word = span.word();
        }
    }

    pub(crate) fn fill_window(&mut self, span: WindowSpan) {
        self.0.fill(span.word());
    }

    pub(crate) fn set_map_zoom(&mut self, bases: &[u16; ROWS], zoom: u16) {
        for (word, &base) in self.0.iter_mut().zip(bases) {
            *word = ((u32::from(base) * u32::from(zoom)) >> 8) as u16;
        }
    }

    pub(crate) fn start_mirror(&mut self, scroll_x: u16) {
        self.0.fill(scroll_x);
    }

    pub(crate) fn set_wave_band(&mut self, start: usize, scroll_x: u16) {
        // The alternating rows retain their original scroll.
        for y in (start..start + 8).step_by(2) {
            self.0[y] = scroll_x;
        }
    }

    pub(crate) fn advance_wave(&mut self) {
        for start in (8..ROWS).step_by(8).rev() {
            self.set_wave_band(start, self.0[start - 8]);
        }
    }

    pub(crate) fn wave_tail(&self) -> u16 {
        self.0[192] | self.0[200] | self.0[208] | self.0[216]
    }
}
