//! Capture isolated sprite parts after NMI. Runs never cross a seed boundary.
use serde::Serialize;
use std::collections::HashMap;
use std::path::Path;
use zelda3::{zelda_rtl::sprite_trace, ZeldaState};

#[derive(Hash, PartialEq, Eq, Serialize)]
struct Part {
    index: usize,
    x: i8,
    y: i8,
    tile: u8,
    flags: u8,
    size: u8,
    colors: [u16; 16],
    tiles: Vec<u16>,
}

#[derive(Serialize, PartialEq, Eq)]
struct Pose {
    frame: usize,
    graphics: u8,
    direction: u8,
    state: u8,
    image: Option<usize>,
}

#[derive(Serialize)]
struct Run {
    table: &'static str,
    actor: u8,
    slot: usize,
    track: usize,
    start: usize,
    duration: usize,
    pose: Pose,
}

#[derive(Default)]
pub(super) struct Catalog {
    images: HashMap<Vec<Part>, usize>,
    runs: Vec<Run>,
    last: HashMap<(&'static str, usize, u8, usize), usize>,
}

impl Catalog {
    pub(super) fn new() -> Self {
        sprite_trace::enable();
        Self::default()
    }

    pub(super) fn capture(&mut self, game: &ZeldaState, tick: usize) {
        let ppu = &game.ppu;
        let vram = ppu.obj_vram_latch.as_deref().unwrap_or(&ppu.vram);
        sprite_trace::drain(|draw| {
            let parts: Vec<_> = draw
                .entries(game)
                .map(|(index, x, y, tile, flags, size)| {
                    let row = 128 + 16 * usize::from((flags >> 1) & 7);
                    let colors = ppu.cgram[row..row + 16].try_into().unwrap();
                    let bank = if flags & 1 == 0 {
                        ppu.obj_tile_adr1
                    } else {
                        ppu.obj_tile_adr2
                    };
                    let mut tiles = Vec::with_capacity(if size == 8 { 16 } else { 64 });
                    for v in 0..size / 8 {
                        for u in 0..size / 8 {
                            let number =
                                (tile.wrapping_add(16 * v) & 0xf0) | (tile.wrapping_add(u) & 15);
                            let start = (usize::from(bank) + 16 * usize::from(number)) & 0x7fff;
                            tiles.extend_from_slice(&vram[start..start + 16]);
                        }
                    }
                    Part {
                        index,
                        x,
                        y,
                        tile,
                        flags,
                        size,
                        colors,
                        tiles,
                    }
                })
                .collect();
            let image = (!parts.is_empty()).then(|| {
                let next = self.images.len();
                *self.images.entry(parts).or_insert(next)
            });
            let pose = Pose {
                frame: draw.frame,
                graphics: draw.graphics,
                direction: draw.direction,
                state: draw.state,
                image,
            };
            let key = (draw.table, draw.slot, draw.actor, draw.track);
            if let Some(&i) = self.last.get(&key) {
                let run = &mut self.runs[i];
                if run.start + run.duration == tick && run.pose == pose {
                    run.duration += 1;
                    return;
                }
            }
            self.last.insert(key, self.runs.len());
            self.runs.push(Run {
                table: draw.table,
                slot: draw.slot,
                track: draw.track,
                actor: draw.actor,
                start: tick,
                duration: 1,
                pose,
            });
        });
    }

    pub(super) fn save(self, dir: &Path, start: usize, end: usize) -> Result<(), String> {
        #[derive(Serialize)]
        struct Segment {
            start: usize,
            end: usize,
            images: Vec<Vec<Part>>,
            runs: Vec<Run>,
        }
        let mut images: Vec<_> = self.images.into_iter().collect();
        images.sort_unstable_by_key(|(_, i)| *i);
        let segment = Segment {
            start,
            end,
            images: images.into_iter().map(|(parts, _)| parts).collect(),
            runs: self.runs,
        };
        let json = serde_json::to_vec(&segment).map_err(|e| e.to_string())?;
        std::fs::write(dir.join(format!("{start}.json")), json).map_err(|e| e.to_string())
    }
}
