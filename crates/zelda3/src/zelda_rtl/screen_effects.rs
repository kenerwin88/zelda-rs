//! Resolve display effects without writing to live PPU or DMA state.
use super::effect_program::RowSource;
use super::{PpuState, ZeldaState};
use zelda3_display::{ScanlineFrame, ScanlineRegs};

pub struct ScreenEffects {
    pub palette: Vec<u16>,
    pub scanlines: Box<ScanlineFrame>,
}

enum EffectTrack {
    Native {
        source: RowSource,
        target: u8,
        paired: bool,
        next_row: usize,
    },
    Compatibility(ByteTrack),
}

impl EffectTrack {
    fn new(game: &ZeldaState, index: usize) -> Option<Self> {
        if !game.game_state.display.is_hdma_channel_enabled(index) {
            return None;
        }
        let channel = game.dma.channel[index];
        let address = u32::from(channel.a_bank) << 16 | u32::from(channel.a_adr);
        let bank = channel.indirect.then_some(channel.ind_bank);
        if let Some(source) =
            RowSource::from_address(address).filter(|s| s.accepts(channel.mode, bank))
        {
            return Some(Self::Native {
                source,
                target: channel.b_adr,
                paired: channel.mode == 1,
                next_row: 0,
            });
        }
        ByteTrack::new(game, index).map(Self::Compatibility)
    }

    fn changes(&mut self, game: &ZeldaState, y: usize, mut apply: impl FnMut(u8, u8)) -> usize {
        match self {
            Self::Native {
                source,
                target,
                paired,
                next_row,
            } => {
                if *next_row == y {
                    let (word, end) = source.sample(game, y);
                    let [lo, hi] = word.to_le_bytes();
                    apply(*target, lo);
                    apply(target.wrapping_add(u8::from(*paired)), hi);
                    *next_row = end;
                }
                *next_row
            }
            Self::Compatibility(track) => {
                track.changes(game, y, apply);
                track.next_row
            }
        }
    }
}

// Decode the existing direct and indirect tables into row changes. A span
// either holds its first value or consumes a new value on each row.
struct ByteTrack {
    table: std::vec::IntoIter<u8>,
    indirect_bank: Option<u8>,
    indirect: std::vec::IntoIter<u8>,
    target: u8,
    offsets: &'static [u8],
    next_row: usize,
    span_end: usize,
}

impl ByteTrack {
    fn new(game: &ZeldaState, index: usize) -> Option<Self> {
        if !game.game_state.display.is_hdma_channel_enabled(index) {
            return None;
        }
        let channel = game.dma.channel[index];
        let address = u32::from(channel.a_bank) << 16 | u32::from(channel.a_adr);
        let table = game.simple_hdma_get_ptr(address)?;
        let offsets: &[u8] = match channel.mode & 7 {
            0 => &[0],
            1 => &[0, 1],
            2 | 6 => &[0, 0],
            3 | 7 => &[0, 0, 1, 1],
            4 => &[0, 1, 2, 3],
            5 => &[0, 1, 0, 1],
            _ => unreachable!(),
        };
        Some(Self {
            table: table.into_iter(),
            indirect_bank: channel.indirect.then_some(channel.ind_bank),
            indirect: Vec::new().into_iter(),
            target: channel.b_adr,
            offsets,
            next_row: 0,
            span_end: 0,
        })
    }

    fn changes(&mut self, game: &ZeldaState, y: usize, mut apply: impl FnMut(u8, u8)) {
        if self.next_row != y {
            return;
        }
        if y == self.span_end {
            // A terminator or truncated pointer leaves the last value in place.
            self.next_row = usize::MAX;
            let span = self.table.next().unwrap_or(0);
            if span == 0 {
                return;
            }
            if let Some(bank) = self.indirect_bank {
                let (Some(lo), Some(hi)) = (self.table.next(), self.table.next()) else {
                    return;
                };
                let address = u32::from_le_bytes([lo, hi, bank, 0]);
                self.indirect = game
                    .simple_hdma_get_ptr(address)
                    .unwrap_or_default()
                    .into_iter();
            }
            // 0x80 encodes a single value held for 128 rows.
            self.span_end = y + usize::from(if span == 0x80 { 128 } else { span & 0x7f });
            self.next_row = if span > 0x80 { y + 1 } else { self.span_end };
        } else {
            self.next_row += 1;
        }
        let data = if self.indirect_bank.is_some() {
            &mut self.indirect
        } else {
            &mut self.table
        };
        for &offset in self.offsets {
            apply(self.target.wrapping_add(offset), data.next().unwrap_or(0));
        }
    }
}

impl ZeldaState {
    pub fn screen_effects(&self) -> ScreenEffects {
        // Any channel may supply the initial palette. Only 6 and 7 drive
        // the visible rows. Decode their first transfers just once.
        let mut palette = Palette::new(&self.ppu);
        for mut track in (0..6).filter_map(|i| EffectTrack::new(self, i)) {
            track.changes(self, 0, |target, value| palette.apply(target, value));
        }
        let mut tracks = [EffectTrack::new(self, 6), EffectTrack::new(self, 7)];
        let mut display = RowEffects::new(&self.ppu);
        let mut scanlines = Box::new([display.row; 224]);
        let inventory = (self.main_module(), self.submodule()) == (0x0e, 1);
        let keyboard = self.game_state.display.has_irq_control_flag() && !inventory;
        const KEYBOARD_TOP: usize = 127;
        let mut y = 0;
        while y < scanlines.len() {
            let mut end = scanlines.len();
            for track in tracks.iter_mut().flatten() {
                let next = track.changes(self, y, |target, value| {
                    if y == 0 {
                        palette.apply(target, value);
                    }
                    display.apply(target, value);
                });
                end = end.min(next);
            }
            // The keyboard starts at hardware line 128 (visible row 127).
            if keyboard && y < KEYBOARD_TOP {
                end = end.min(KEYBOARD_TOP);
            } else if keyboard && y == KEYBOARD_TOP {
                display.keyboard_scroll(self.game_state.messaging.select_file_menu.name_scroll_x());
            }
            scanlines[y..end].fill(display.row);
            y = end;
        }
        // Explicit partial blanking supersedes the full-screen blank bit.
        let top = usize::from(self.ppu.forced_blank_scanlines);
        let bottom = self.ppu.forced_blank_from_scanline.map(usize::from);
        if top != 0 || bottom.is_some() {
            for (y, row) in scanlines.iter_mut().enumerate() {
                row.forced_blank = y < top || bottom.is_some_and(|start| y >= start);
            }
        }
        ScreenEffects {
            palette: palette.colors,
            scanlines,
        }
    }
}

// Compatibility tables can supply single bytes as well as complete words.
// Keep their byte history local to this frame, shared across both channels.
struct RowEffects {
    row: ScanlineRegs,
    previous: u8,
    previous_horizontal: u8,
    previous_matrix: u8,
}

impl RowEffects {
    fn new(ppu: &PpuState) -> Self {
        Self {
            row: ScanlineRegs {
                window1_left: ppu.window1_left,
                window1_right: ppu.window1_right,
                window2_left: ppu.window2_left,
                window2_right: ppu.window2_right,
                screen_enabled_main: ppu.screen_enabled[0],
                bg_h_scroll: std::array::from_fn(|i| ppu.bg_layer[i].h_scroll),
                bg_v_scroll: std::array::from_fn(|i| ppu.bg_layer[i].v_scroll),
                mode7_matrix: ppu.m7_matrix,
                forced_blank: ppu.forced_blank,
            },
            previous: ppu.scroll_prev,
            previous_horizontal: ppu.scroll_prev2,
            previous_matrix: ppu.m7_prev,
        }
    }

    fn keyboard_scroll(&mut self, x: u16) {
        self.row.bg_h_scroll[2] = x;
        self.row.bg_v_scroll[2] = 0;
        self.previous_horizontal = x.to_le_bytes()[1];
        self.previous = 0;
    }

    fn matrix(&mut self, index: usize, value: u8) {
        let word = i16::from_le_bytes([self.previous_matrix, value]);
        self.row.mode7_matrix[index] = if index < 4 { word } else { word & 0x1fff };
        self.previous_matrix = value;
    }

    fn apply(&mut self, address: u8, value: u8) {
        match address {
            0x00 => self.row.forced_blank = value & 0x80 != 0,
            0x0d..=0x14 => {
                let offset = (address - 0x0d) as usize;
                if offset < 2 {
                    self.matrix(6 + offset, value);
                }
                let layer = offset / 2;
                if offset.is_multiple_of(2) {
                    let low = (self.previous & 0xf8) | (self.previous_horizontal & 7);
                    self.row.bg_h_scroll[layer] = u16::from_le_bytes([low, value]);
                    self.previous_horizontal = value;
                } else {
                    self.row.bg_v_scroll[layer] = u16::from_le_bytes([self.previous, value]);
                }
                self.previous = value;
            }
            0x1b..=0x20 => self.matrix((address - 0x1b) as usize, value),
            0x26 => self.row.window1_left = value,
            0x27 => self.row.window1_right = value,
            0x28 => self.row.window2_left = value,
            0x29 => self.row.window2_right = value,
            0x2c => self.row.screen_enabled_main = value,
            _ => {} // No corresponding per-row field.
        }
    }
}

struct Palette {
    colors: Vec<u16>,
    index: u8,
    low: Option<u8>,
}

impl Palette {
    fn new(ppu: &PpuState) -> Self {
        Self {
            colors: ppu.cgram.clone(),
            index: ppu.cgram_pointer,
            low: ppu.cgram_second_write.then_some(ppu.cgram_buffer),
        }
    }

    fn apply(&mut self, address: u8, value: u8) {
        match address {
            0x21 => {
                self.index = value;
                self.low = None;
            }
            0x22 => match self.low.take() {
                Some(low) => {
                    self.colors[self.index as usize] = u16::from_le_bytes([low, value]);
                    self.index = self.index.wrapping_add(1);
                }
                None => self.low = Some(value),
            },
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::ScreenEffect;

    #[test]
    fn native_effects_match_original_transfers_on_every_visible_row() {
        use ScreenEffect::*;
        let mut game = ZeldaState::new();
        game.set_hdma_enable_mask(0xc0);
        for (i, byte) in game.ram[super::super::HDMA_TABLE_DYNAMIC..][..480]
            .iter_mut()
            .enumerate()
        {
            *byte = (i as u8).wrapping_mul(13);
        }
        for effect in [
            AttractWindows,
            Spotlight,
            PrayerIris,
            CreditsScroll,
            NearMap,
            MirrorScroll,
            RestoreWindow,
            FarMap,
            DynamicPerspective,
            VerticalPerspective,
        ] {
            game.set_screen_effect(effect);
            for index in [6, 7] {
                let mut native = EffectTrack::new(&game, index).unwrap();
                assert!(matches!(native, EffectTrack::Native { .. }));
                let mut original = ByteTrack::new(&game, index).unwrap();
                for y in 0..224 {
                    let mut actual = Vec::new();
                    let mut expected = Vec::new();
                    native.changes(&game, y, |a, b| actual.push((a, b)));
                    original.changes(&game, y, |a, b| expected.push((a, b)));
                    assert_eq!(actual, expected, "channel {index}, row {y}");
                }
            }
        }
    }

    use super::*;

    #[test]
    fn row_changes_match_ppu_byte_order_and_shared_latches() {
        let mut game = ZeldaState::new();
        let ppu = &mut game.ppu;
        ppu.scroll_prev = 0x35;
        ppu.scroll_prev2 = 0x42;
        ppu.m7_prev = 0x79;
        let mut display = RowEffects::new(ppu);
        for byte in [0xff, 0x1c, 0x83, 0] {
            for target in (0x0d..=0x14)
                .chain(0x1b..=0x20)
                .chain([0, 0x26, 0x27, 0x28, 0x29, 0x2c])
            {
                display.apply(target, byte);
                ppu.write(target, byte);
                assert_eq!(display.row, RowEffects::new(ppu).row);
            }
        }
        display.keyboard_scroll(0x1f0);
        for (target, byte) in [(0x11, 0xf0), (0x11, 1), (0x12, 0), (0x12, 0), (0x0f, 45)] {
            ppu.write(target, byte);
        }
        display.apply(0x0f, 45);
        assert_eq!(display.row, RowEffects::new(ppu).row);
    }

    #[test]
    fn palette_resumes_partial_writes_and_wraps_at_last_color() {
        let mut game = ZeldaState::new();
        let ppu = &mut game.ppu;
        ppu.write(0x21, 255);
        ppu.write(0x22, 0x34);
        let mut palette = Palette::new(ppu);
        for (target, byte) in [
            (0x22, 0x12),
            (0x22, 56),
            (0x22, 78),
            (0x22, 1),
            (0x21, 9),
            (0x22, 2),
            (0x22, 3),
        ] {
            ppu.write(target, byte);
            palette.apply(target, byte);
            assert_eq!(palette.colors, ppu.cgram);
        }
    }

    #[test]
    fn held_and_indirect_rows_obey_span_boundaries() {
        let mut game = ZeldaState::new();
        game.set_hdma_enable_mask(0xc0);
        game.set_screen_effect(ScreenEffect::AttractWindows);
        let rows = game.screen_effects().scanlines;
        assert_eq!((rows[31].window1_left, rows[32].window1_left), (255, 24));
        assert_eq!((rows[71].window2_right, rows[72].window2_right), (0, 216));

        game.set_screen_effect(ScreenEffect::NearMap);
        let rows = game.screen_effects().scanlines;
        for (row, &zoom) in rows
            .iter()
            .zip(&super::super::MAP_MODE_PERSPECTIVE_ZOOMS_NEAR)
        {
            assert_eq!(row.mode7_matrix[0], zoom as i16);
            assert_eq!(row.mode7_matrix[3], zoom as i16);
        }
    }

    #[test]
    fn partial_blank_overrides_full_blank_at_both_edges() {
        let mut game = ZeldaState::new();
        game.ppu.forced_blank = true;
        game.ppu.forced_blank_scanlines = 3;
        game.ppu.forced_blank_from_scanline = Some(220);
        for (y, row) in game.screen_effects().scanlines.iter().enumerate() {
            assert_eq!(row.forced_blank, !(3..220).contains(&y));
        }
    }
}
