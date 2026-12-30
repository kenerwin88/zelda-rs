//! Optional per-worker draw events. Keep diagnostics outside emulated state.
use super::DrawMultipleData;
use super::{ZeldaState, OAM_BUF};
use std::cell::RefCell;

#[derive(Clone, Copy)]
pub struct Draw {
    pub table: &'static str,
    pub frame: usize,
    pub slot: usize,
    pub actor: u8,
    pub graphics: u8,
    pub direction: u8,
    pub state: u8,
    pub track: usize,
    start: usize,
    overwritten: u128,
    parts: &'static [DrawMultipleData],
    pub x: u16,
    pub y: u16,
}

thread_local! {
    static DRAWS: RefCell<Option<Vec<Draw>>> = const { RefCell::new(None) };
}

pub fn enable() {
    DRAWS.with_borrow_mut(|draws| *draws = Some(Vec::new()));
}

pub fn drain(mut visit: impl FnMut(Draw)) {
    DRAWS.with_borrow_mut(|draws| {
        if let Some(draws) = draws {
            // Later named draws own any OAM entries they reused, even if
            // the final position and tile happen to match an earlier pose.
            let mut written = 0u128;
            for draw in draws.iter_mut().rev() {
                draw.overwritten = written;
                for i in (draw.start..128).take(draw.parts.len()) {
                    written |= 1u128 << i;
                }
            }
            draws.drain(..).for_each(&mut visit);
        }
    });
}

pub(super) fn record(
    game: &ZeldaState,
    slot: usize,
    table: &'static str,
    frame: usize,
    parts: &'static [DrawMultipleData],
    (x, y, _): (u16, u16, u8),
) {
    DRAWS.with_borrow_mut(|draws| {
        let Some(draws) = draws else { return };
        let sprite = game.sprite_slot_view(slot);
        let start = game
            .game_state
            .oam
            .current_pointer_usize()
            .wrapping_sub(OAM_BUF)
            / 4;
        let actor = sprite.sprite_type();
        let track = draws
            .iter()
            .filter(|draw| draw.table == table && draw.slot == slot && draw.actor == actor)
            .count();
        draws.push(Draw {
            track,
            overwritten: 0,
            table,
            frame,
            slot,
            actor,
            graphics: sprite.graphics(),
            direction: sprite.direction(),
            state: sprite.ai_state(),
            start,
            parts,
            x,
            y,
        });
    });
}

impl Draw {
    /// Read back only entries submitted to the PPU at the expected position.
    /// Actors may patch tiles, palettes, or Y offsets after the shared draw.
    pub fn entries(
        self,
        game: &ZeldaState,
    ) -> impl Iterator<Item = (usize, i8, i8, u8, u8, u8)> + '_ {
        let oam = &game.game_state.oam;
        let ppu = &game.ppu;
        self.parts
            .iter()
            .enumerate()
            .filter_map(move |(part, source)| {
                let i = self.start + part;
                if i >= 128
                    || self.overwritten & (1u128 << i) != 0
                    || ppu.obj_size != 0
                    || ppu.forced_blank
                    || ppu.brightness == 0
                {
                    return None;
                }
                let addr = OAM_BUF + i * 4;
                let [x, y] = ppu.oam[2 * i].to_le_bytes();
                let [tile, flags] = ppu.oam[2 * i + 1].to_le_bytes();
                let ext = (ppu.oam[0x100 + i / 8] >> (2 * (i % 8))) & 3;
                let size = if ext & 2 == 0 { 8 } else { 16 };
                let screen_x = i16::from(x) - ((ext & 1) as i16) * 256;
                let dx = (x.wrapping_sub(self.x as u8)) as i8;
                let dy = (y.wrapping_sub(self.y as u8)) as i8;
                if screen_x <= -i16::from(size)
                    || y >= 224
                    || dx != source.x
                    || (dy != source.y && tile != source.tile)
                    || [x, y, tile, flags]
                        != [
                            oam.entry_x(addr),
                            oam.entry_y(addr),
                            oam.entry_char(addr),
                            oam.entry_flags(addr),
                        ]
                {
                    return None;
                }
                Some((part, dx, dy, tile, flags, size))
            })
    }
}
