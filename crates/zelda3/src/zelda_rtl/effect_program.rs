//! Scene choices and the row values they supply. Save files retain channel
//! addresses, so resolve the source from the live channel on each capture.
use super::*;

#[derive(Clone, Copy)]
pub(super) enum ScreenEffect {
    AttractWindows,
    Spotlight,
    PrayerIris,
    CreditsScroll,
    NearMap,
    FarMap,
    DynamicPerspective,
    VerticalPerspective,
    MirrorScroll,
    RestoreWindow,
}

#[derive(Clone, Copy)]
pub(super) enum RowSource {
    OuterWindow,
    InnerWindow,
    Credits,
    Spotlight,
    Prayer,
    Near,
    Far,
    Dynamic,
}

use RowSource::*;

impl RowSource {
    const ALL: [Self; 8] = [
        OuterWindow,
        InnerWindow,
        Credits,
        Spotlight,
        Prayer,
        Near,
        Far,
        Dynamic,
    ];

    pub(super) fn from_address(address: u32) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|source| source.address() == address)
    }

    fn address(self) -> u32 {
        match self {
            OuterWindow => 0x0cfa87,
            InnerWindow => 0x0cfa94,
            Credits => 0x0ebd53,
            Spotlight => 0x00f2fb,
            Prayer => 0x02c80c,
            Near => 0x0abdcf,
            Far => 0x0abdd6,
            Dynamic => 0x0abddd,
        }
    }

    fn bank(self) -> u8 {
        match self {
            Near | Far => 10,
            _ => 0,
        }
    }

    pub(super) fn accepts(self, mode: u8, bank: Option<u8>) -> bool {
        match self {
            OuterWindow | InnerWindow => mode == 1 && bank.is_none(),
            _ => matches!(mode, 1 | 2 | 6) && bank == Some(self.bank()),
        }
    }

    /// Value and first row at which it must be refreshed. Keep repeated
    /// writes at the original boundaries because the two tracks share latches.
    pub(super) fn sample(self, game: &ZeldaState, y: usize) -> (u16, usize) {
        let closed = u16::from_le_bytes([255, 0]);
        match self {
            OuterWindow => match y {
                0..32 => (closed, 32),
                32..112 => (u16::from_le_bytes([24, 224]), 112),
                112..192 => (u16::from_le_bytes([24, 224]), 192),
                _ => (closed, 224),
            },
            InnerWindow => match y {
                0..72 => (closed, 72),
                72..120 => (u16::from_le_bytes([48, 216]), 120),
                _ => (closed, 224),
            },
            Credits => {
                let scroll = || read_le_u16(&game.ram, PpuScrollCopyState::bg2_h_copy2_offset());
                let bound = |index: usize| game.read_wram_image_word(0x600 + index * 2, 2);
                match y {
                    0..82 => (bound(0), 82),
                    82..90 => (scroll(), 90),
                    90..98 => (bound(1), 98),
                    98..103 => (bound(2), 103),
                    103..119 => (bound(3), 119),
                    _ => (scroll(), 224),
                }
            }
            Near => (MAP_MODE_PERSPECTIVE_ZOOMS_NEAR[y], y + 1),
            Far => (MAP_MODE_PERSPECTIVE_ZOOMS_FAR[y], y + 1),
            Spotlight | Prayer | Dynamic => {
                (read_le_u16(&game.ram, HDMA_TABLE_DYNAMIC + 2 * y), y + 1)
            }
        }
    }
}

impl ZeldaState {
    pub(super) fn set_screen_effect(&mut self, effect: ScreenEffect) {
        use ScreenEffect::*;
        const BG1_X: u8 = 0x0d;
        const BG2_X: u8 = 0x0f;
        const SCALE_X: u8 = 0x1b;
        const SCALE_Y: u8 = 0x1e;
        const WINDOW_1: u8 = 0x26;
        const WINDOW_2: u8 = 0x28;

        match effect {
            AttractWindows => {
                self.set_row_source(6, OuterWindow, WINDOW_1);
                self.set_row_source(7, InnerWindow, WINDOW_2);
            }
            ScreenEffect::Spotlight => {
                self.set_row_source(6, RowSource::Spotlight, WINDOW_1);
                self.set_row_source(7, RowSource::Spotlight, WINDOW_1);
            }
            PrayerIris => self.set_row_source(7, Prayer, WINDOW_1),
            CreditsScroll => self.set_row_source(7, Credits, BG2_X),
            NearMap => self.set_perspective(Near, SCALE_X, SCALE_Y),
            FarMap => self.set_perspective(Far, SCALE_X, SCALE_Y),
            DynamicPerspective => self.set_perspective(Dynamic, SCALE_X, SCALE_Y),
            VerticalPerspective => self.set_row_source(7, Dynamic, SCALE_Y),
            // $00:FE2E keeps both previous sources, even after the world map.
            MirrorScroll => {
                self.retarget_rows(6, 0x42, BG1_X);
                self.retarget_rows(7, 0x42, BG2_X);
            }
            RestoreWindow => self.retarget_rows(7, 0x41, WINDOW_1),
        }
    }

    fn set_perspective(&mut self, source: RowSource, x: u8, y: u8) {
        self.set_row_source(6, source, x);
        self.set_row_source(7, source, y);
    }

    fn set_row_source(&mut self, index: usize, source: RowSource, target: u8) {
        let transfer = match source {
            OuterWindow | InnerWindow => 1,
            Spotlight | Prayer => 0x41,
            Credits | Near | Far | Dynamic => 0x42,
        };
        self.retarget_rows(index, transfer, target);
        let channel = &mut self.dma.channel[index];
        channel.a_adr = source.address() as u16;
        channel.a_bank = (source.address() >> 16) as u8;
        channel.ind_bank = source.bank();
    }

    fn retarget_rows(&mut self, index: usize, transfer: u8, target: u8) {
        self.dma
            .write_register(0x4300 + (index as u16 * 16), transfer);
        self.dma.channel[index].b_adr = target;
    }
}
