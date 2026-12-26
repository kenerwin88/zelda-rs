use crate::indexed_tile_sheet::IndexedTileSheet;

use std::collections::HashMap;
use std::fs;
use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::process;

use crate::developer_room_commands::load_developer_destination;
use crate::image_output::write_assets_index_png;
use crate::input_script::InputScript;
use crate::{
    apply_sram_to_game_or_exit, load_embedded_play_state, load_play_or_checkpoint, load_play_state,
    load_translated_replay_state, read_file_or_exit, PLAYER_IS_INDOORS,
};
use renderer::modern_extract::{decode_snes_2bpp_tile_indices, decode_snes_4bpp_tile_indices};
use renderer::modern_source_atlas::modern_source_key;
use serde::{Deserialize, Serialize};
use zelda3::{
    chr_content_hash32, ZeldaState, CHR_KIND_BG, CHR_KIND_BG3, CHR_KIND_BG_STREAM, CHR_KIND_LINK,
    CHR_KIND_LINK_CONTENT, CHR_KIND_NONE, CHR_KIND_SPRITE,
};

const CHR_KIND_BG3_CONTENT: u8 = 7;

#[derive(Debug)]
struct ScriptedDumpRoute {
    name: String,
    frames: u32,
    input_script: PathBuf,
    checkpoint_path: Option<PathBuf>,
    load_sram: Option<PathBuf>,
}

#[derive(Clone, Debug)]
struct ScriptedDumpCheckpoint {
    name: String,
    frame: u32,
    checkpoint_path: String,
    input_script: String,
}

#[derive(Debug)]
struct DumpAssetsBySourceOptions {
    max_frames: u32,
    merge_existing: bool,
    write_palette_usage: bool,
    only_window: Option<String>,
    window_frames: Option<u32>,
    developer_destination: Option<String>,
    input_script_path: Option<PathBuf>,
    load_sram: Option<PathBuf>,
    skip_startup: bool,
    skip_scripted: bool,
    skip_replay: bool,
    progress_interval: u32,
}

#[derive(Debug, Serialize)]
struct AssetsBySourceManifest {
    format: &'static str,
    cell_count: u32,
    cells: Vec<AssetsBySourceCell>,
}

#[derive(Debug, Serialize)]
struct AssetsBySourceCell {
    id: u32,
    key: u64,
    kind: u8,
    pack: u16,
    tile_off: u16,
}

#[derive(Debug, Deserialize)]
struct ExistingAssetsBySourceManifest {
    cells: Vec<ExistingAssetsBySourceCell>,
}

#[derive(Debug, Deserialize)]
struct ExistingAssetsBySourceCell {
    id: u32,
    key: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct PaletteUsageKey {
    source_kind: &'static str,
    asset: &'static str,
    pack: u16,
    tile: u16,
    bpp: u8,
    preview_palette: &'static str,
    preview_palette_row: u8,
}

#[derive(Debug, Serialize)]
struct PaletteUsageManifest {
    format: &'static str,
    entries: Vec<PaletteUsageEntry>,
}

#[derive(Debug, Serialize)]
struct PaletteUsageEntry {
    source_kind: &'static str,
    asset: &'static str,
    pack: u16,
    tile: u16,
    bpp: u8,
    preview_palette: &'static str,
    preview_palette_row: u8,
    evidence_count: u32,
}

fn palette_usage_key_from_chr_source(
    src: zelda3::LogicalChrSrc,
    preview_palette: &'static str,
    preview_palette_row: u8,
) -> Option<PaletteUsageKey> {
    let (source_kind, asset) = match src.kind {
        CHR_KIND_BG | CHR_KIND_BG_STREAM => ("bg", "kBgGfx"),
        CHR_KIND_SPRITE => ("sprite", "kSprGfx"),
        _ => return None,
    };
    Some(PaletteUsageKey {
        source_kind,
        asset,
        pack: src.pack,
        tile: src.tile_off,
        bpp: 3,
        preview_palette,
        preview_palette_row,
    })
}

fn record_palette_usage_count(
    counts: &mut HashMap<PaletteUsageKey, u32>,
    src: zelda3::LogicalChrSrc,
    preview_palette: &'static str,
    preview_palette_row: u8,
) {
    if let Some(key) = palette_usage_key_from_chr_source(src, preview_palette, preview_palette_row)
    {
        *counts.entry(key).or_insert(0) += 1;
    }
}

fn content_hash_source_key(vram: &[u16], slot: usize) -> Option<u64> {
    content_hash_source_key_for_kind(vram, slot, CHR_KIND_BG_STREAM)
}

fn content_hash_source_key_for_kind(vram: &[u16], slot: usize, kind: u8) -> Option<u64> {
    let base = slot.checked_mul(16)?;
    let end = base.checked_add(16)?;
    let words = vram.get(base..end)?;
    let h = chr_content_hash32(words);
    Some(modern_source_key(
        kind,
        (h >> 16) as u16,
        (h & 0xffff) as u16,
    ))
}

fn parse_dump_assets_by_source_options(args: &[String]) -> DumpAssetsBySourceOptions {
    let mut max_frames = 60_000;
    let mut max_frames_set = false;
    let mut merge_existing = false;
    let mut write_palette_usage = false;
    let mut only_window = None;
    let mut window_frames = None;
    let mut developer_destination = None;
    let mut input_script_path = None;
    let mut load_sram = None;
    let mut skip_startup = false;
    let mut skip_scripted = false;
    let mut skip_replay = false;
    let mut progress_interval = 100_000u32;
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--merge-existing" => {
                merge_existing = true;
                i += 1;
            }
            "--write-palette-usage" => {
                write_palette_usage = true;
                i += 1;
            }
            "--only-window" => {
                let Some(name) = args.get(i + 1) else {
                    eprintln!("--only-window requires an oracle window name");
                    process::exit(2);
                };
                only_window = Some(name.clone());
                i += 2;
            }
            "--window-frames" => {
                let Some(frames) = args.get(i + 1) else {
                    eprintln!("--window-frames requires a frame count");
                    process::exit(2);
                };
                window_frames = Some(frames.parse::<u32>().unwrap_or_else(|_| {
                    eprintln!("invalid --window-frames value: {frames}");
                    process::exit(2);
                }));
                i += 2;
            }
            "--developer-destination" => {
                let Some(id) = args.get(i + 1) else {
                    eprintln!("--developer-destination requires a destination id");
                    process::exit(2);
                };
                developer_destination = Some(id.clone());
                i += 2;
            }
            "--input-script" => {
                let Some(path) = args.get(i + 1) else {
                    eprintln!("--input-script requires a path");
                    process::exit(2);
                };
                input_script_path = Some(PathBuf::from(path));
                i += 2;
            }
            "--load-sram" => {
                let Some(path) = args.get(i + 1) else {
                    eprintln!("--load-sram requires a path");
                    process::exit(2);
                };
                load_sram = Some(PathBuf::from(path));
                i += 2;
            }
            "--skip-startup" => {
                skip_startup = true;
                i += 1;
            }
            "--skip-scripted" => {
                skip_scripted = true;
                i += 1;
            }
            "--skip-replay" => {
                skip_replay = true;
                i += 1;
            }
            "--progress" => {
                let Some(frames) = args.get(i + 1) else {
                    eprintln!("--progress requires a frame count");
                    process::exit(2);
                };
                progress_interval = frames.parse::<u32>().unwrap_or_else(|_| {
                    eprintln!("invalid --progress frame count: {frames}");
                    process::exit(2);
                });
                i += 2;
            }
            value if !value.starts_with("--") && !max_frames_set => {
                max_frames = value.parse::<u32>().unwrap_or_else(|_| {
                    eprintln!("invalid frame count: {value}");
                    process::exit(2);
                });
                max_frames_set = true;
                i += 1;
            }
            other => {
                eprintln!(
                    "usage: zelda3 --dump-assets-by-source [frames] [--merge-existing] [--write-palette-usage] [--only-window <name>] [--window-frames <n>] [--developer-destination <id>] [--input-script <path>] [--load-sram <path>] [--skip-startup] [--skip-scripted] [--skip-replay] [--progress <frames>]"
                );
                eprintln!("unknown --dump-assets-by-source argument: {other}");
                process::exit(2);
            }
        }
    }
    if developer_destination.is_some() && !max_frames_set {
        max_frames = 1;
    }
    if input_script_path.is_none() && load_sram.is_some() {
        eprintln!("--load-sram requires --input-script");
        process::exit(2);
    }
    DumpAssetsBySourceOptions {
        max_frames,
        merge_existing,
        write_palette_usage,
        only_window,
        window_frames,
        developer_destination,
        input_script_path,
        load_sram,
        skip_startup,
        skip_scripted,
        skip_replay,
        progress_interval,
    }
}

fn load_existing_assets_by_source(
    json_path: &Path,
    png_path: &Path,
) -> Result<Vec<(u64, [u8; 64])>, String> {
    let manifest_bytes = fs::read(json_path)
        .map_err(|e| format!("failed to read existing {}: {e}", json_path.display()))?;
    let manifest: ExistingAssetsBySourceManifest = serde_json::from_slice(&manifest_bytes)
        .map_err(|e| format!("failed to parse existing {}: {e}", json_path.display()))?;

    let file = fs::File::open(png_path)
        .map_err(|e| format!("failed to open existing {}: {e}", png_path.display()))?;
    let sheet = IndexedTileSheet::decode(std::io::BufReader::new(file), png_path)?;
    let mut cells = Vec::with_capacity(manifest.cells.len());
    for cell in manifest.cells {
        let id = cell.id as usize;
        let pattern = sheet.cell(id).ok_or_else(|| {
            format!(
                "{}: manifest cell {} is outside PNG grid {}x{}",
                json_path.display(),
                id,
                sheet.width,
                sheet.height
            )
        })?;
        cells.push((cell.key, pattern));
    }
    Ok(cells)
}

fn index_pattern_hash32(indices: &[u8; 64]) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for &b in indices {
        h ^= u32::from(b);
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}

fn bg3_content_source_key(indices: &[u8; 64]) -> u64 {
    let h = index_pattern_hash32(indices);
    modern_source_key(CHR_KIND_BG3_CONTENT, (h >> 16) as u16, (h & 0xffff) as u16)
}

fn palette_usage_entries_from_counts(
    counts: &HashMap<PaletteUsageKey, u32>,
) -> Vec<PaletteUsageEntry> {
    type PaletteTileKey = (&'static str, &'static str, u16, u16, u8);
    let mut best_by_tile: HashMap<PaletteTileKey, (PaletteUsageKey, u32)> = HashMap::new();
    for (&key, &count) in counts {
        let tile_key = (key.source_kind, key.asset, key.pack, key.tile, key.bpp);
        match best_by_tile.get(&tile_key) {
            Some((best_key, best_count))
                if count < *best_count
                    || (count == *best_count
                        && (key.preview_palette, key.preview_palette_row)
                            >= (best_key.preview_palette, best_key.preview_palette_row)) => {}
            _ => {
                best_by_tile.insert(tile_key, (key, count));
            }
        }
    }

    let mut entries: Vec<_> = best_by_tile
        .into_values()
        .map(|(key, evidence_count)| PaletteUsageEntry {
            source_kind: key.source_kind,
            asset: key.asset,
            pack: key.pack,
            tile: key.tile,
            bpp: key.bpp,
            preview_palette: key.preview_palette,
            preview_palette_row: key.preview_palette_row,
            evidence_count,
        })
        .collect();
    entries.sort_by_key(|entry| {
        (
            entry.source_kind,
            entry.asset,
            entry.pack,
            entry.tile,
            entry.bpp,
            entry.preview_palette,
            entry.preview_palette_row,
        )
    });
    entries
}

fn scripted_dump_checkpoints(repo_root: &Path) -> Vec<ScriptedDumpCheckpoint> {
    let path = repo_root.join("docs/porting/oracle_checkpoints.tsv");
    let Ok(text) = fs::read_to_string(&path) else {
        return Vec::new();
    };
    let mut checkpoints = Vec::new();
    for (line_no, line) in text.lines().enumerate() {
        if line_no == 0 || line.trim().is_empty() {
            continue;
        }
        let cols = line.split('\t').collect::<Vec<_>>();
        if cols.len() < 4 {
            continue;
        }
        let frame = cols[1].parse::<u32>().unwrap_or_else(|_| {
            eprintln!(
                "{}:{}: invalid checkpoint frame: {}",
                path.display(),
                line_no + 1,
                cols[1]
            );
            process::exit(2);
        });
        checkpoints.push(ScriptedDumpCheckpoint {
            name: cols[0].to_owned(),
            frame,
            checkpoint_path: cols[2].to_owned(),
            input_script: cols[3].to_owned(),
        });
    }
    checkpoints
}

fn scripted_dump_routes(repo_root: &Path, frame_cap: u32) -> Vec<ScriptedDumpRoute> {
    let path = repo_root.join("docs/porting/oracle_windows.tsv");
    let Ok(text) = fs::read_to_string(&path) else {
        eprintln!(
            "[warn] scripted source dump routes missing: {}",
            path.display()
        );
        return Vec::new();
    };
    let checkpoints = scripted_dump_checkpoints(repo_root);
    let mut routes = Vec::new();
    for (line_no, line) in text.lines().enumerate() {
        if line_no == 0 || line.trim().is_empty() {
            continue;
        }
        let cols = line.split('\t').collect::<Vec<_>>();
        if cols.len() < 4 || cols[1] != "pass" || cols[3].is_empty() {
            continue;
        }
        let input_script = cols[3].to_owned();
        let script_path = repo_root.join(&input_script);
        if script_path.with_extension("sram").is_file() {
            continue;
        }
        let frames = cols[2].parse::<u32>().unwrap_or_else(|_| {
            eprintln!(
                "{}:{}: invalid frame count for scripted dump route: {}",
                path.display(),
                line_no + 1,
                cols[2]
            );
            process::exit(2);
        });
        let checkpoint = checkpoints
            .iter()
            .filter(|checkpoint| {
                checkpoint.name == cols[0]
                    && checkpoint.input_script == input_script
                    && checkpoint.frame < frames
                    && repo_root.join(&checkpoint.checkpoint_path).is_file()
            })
            .max_by_key(|checkpoint| checkpoint.frame);
        let route_frames = checkpoint
            .map(|checkpoint| frames.saturating_sub(checkpoint.frame))
            .unwrap_or(frames)
            .min(frame_cap);
        routes.push(ScriptedDumpRoute {
            name: cols[0].to_owned(),
            frames: route_frames,
            input_script: PathBuf::from(input_script),
            checkpoint_path: checkpoint
                .map(|checkpoint| PathBuf::from(&checkpoint.checkpoint_path)),
            load_sram: None,
        });
    }
    routes
}

/// Walk the combined-route replay and dump an asset library keyed by the LOGICAL
/// CHR SOURCE (Milestone 2 of the animation-modeled asset renderer), NOT by VRAM
/// appearance.
///
/// At each frame the CHR tile slots actually USED that frame are enumerated by
/// walking the three BG tilemaps + OAM and mapping every referenced tile back to
/// its VRAM CHR slot (`tile_word_base / 16`). For each used slot the M1
/// bookkeeping table (`game.vram_chr_source()`) names the logical source that
/// filled it (`kind/pack/tile_off`); BG1/BG2 slots with no recorded source are
/// keyed by their frame-end content hash. Each unique logical source key
/// (`(kind<<24)|(pack<<8)|(tile_off&0xff)`) becomes one cell, whose 8x8 4bpp
/// palette-index pattern is decoded offline from live VRAM at that slot.
///
const ASSETS_BY_SOURCE_OUT_PNG: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/developer_tilesets/assets_by_source.png"
);
const ASSETS_BY_SOURCE_OUT_JSON: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/developer_tilesets/assets_by_source.json"
);
const PALETTE_USAGE_OUT_JSON: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../generated/zelda3_assets/atlas/palette_usage.json"
);
const ASSETS_DUMP_REPO_ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
const ASSETS_DUMP_ROM: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../saves/zelda3.sfc");
const ASSETS_DUMP_REPLAY: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../saves/zelda3-combined-route.sav"
);
const SPRITE_SIZES: [[i32; 2]; 8] = [
    [8, 16],
    [8, 32],
    [8, 64],
    [16, 32],
    [16, 64],
    [32, 64],
    [16, 32],
    [16, 32],
];

struct WatchPatternRecord {
    first_frame: u32,
    last_frame: u32,
    count: u32,
    slot: usize,
    module: u8,
    submodule: u8,
    indoor: u8,
    anim_pack: u16,
}

fn rekey_content_hash(vram: &[u16], slot: usize, src: zelda3::LogicalChrSrc) -> u64 {
    if src.kind == CHR_KIND_BG_STREAM {
        if let Some(key) = content_hash_source_key(vram, slot) {
            return key;
        }
    }
    modern_source_key(src.kind, src.pack, src.tile_off)
}

struct AssetSourceCollector {
    watch_key: Option<u64>,
    watch_patterns: std::collections::BTreeMap<u32, WatchPatternRecord>,
    cell_by_key: HashMap<u64, usize>,
    cells: Vec<[u8; 64]>,
    collisions: usize,
    collision_patterns: std::collections::HashSet<(u64, u32)>,
    palette_usage_counts: HashMap<PaletteUsageKey, u32>,
    ambiguous_keys: std::collections::HashSet<u64>,
}

impl AssetSourceCollector {
    fn new(watch_key: Option<u64>) -> Self {
        Self {
            watch_key,
            watch_patterns: std::collections::BTreeMap::new(),
            cell_by_key: HashMap::new(),
            cells: Vec::new(),
            collisions: 0,
            collision_patterns: std::collections::HashSet::new(),
            palette_usage_counts: HashMap::new(),
            ambiguous_keys: std::collections::HashSet::new(),
        }
    }

    fn seed_existing(&mut self, json_path: &Path, png_path: &Path) {
        match load_existing_assets_by_source(json_path, png_path) {
            Ok(existing_cells) => {
                for (key, pattern) in existing_cells {
                    if self.cell_by_key.contains_key(&key) {
                        continue;
                    }
                    let id = self.cells.len();
                    self.cell_by_key.insert(key, id);
                    self.cells.push(pattern);
                }
                eprintln!(
                    "[dump] seeded existing assets-by-source cells={}",
                    self.cells.len()
                );
            }
            Err(e) => {
                eprintln!("{e}");
                process::exit(1);
            }
        }
    }

    fn record_keyed(&mut self, key: u64, pattern: [u8; 64], dbg_slot: usize) {
        match self.cell_by_key.get(&key) {
            Some(&id) => {
                if self.cells[id] != pattern {
                    let pattern_hash = index_pattern_hash32(&pattern);
                    if self.collision_patterns.insert((key, pattern_hash)) {
                        self.collisions += 1;
                        self.ambiguous_keys.insert(key);
                        if self.collisions <= 10 {
                            eprintln!(
                                "[warn] key 0x{key:016x} decoded to a different pattern at \
                                 slot {dbg_slot:#x}; keeping first"
                            );
                        }
                    }
                }
            }
            None => {
                let id = self.cells.len();
                self.cell_by_key.insert(key, id);
                self.cells.push(pattern);
            }
        }
    }

    fn collect_used_slots(&mut self, game: &mut ZeldaState, cur_frame: u32) {
        // Use the same display-latched PPU snapshot as the live GPU presenter.
        // Inspecting `game.ppu` directly can discover a different OBJ set.
        game.with_display_snapshot(|game| {
            self.collect_bg_slots(game, cur_frame);
            self.collect_sprite_slots(game);
        });
    }

    fn collect_bg_slots(&mut self, game: &ZeldaState, cur_frame: u32) {
        let ppu = &game.ppu;
        for layer_index in 0..3usize {
            let bg = &ppu.bg_layer[layer_index];
            let base = bg.tilemap_adr as usize;
            let chr_base = bg.tile_adr as usize;
            if base == 0 && chr_base == 0 {
                continue;
            }
            let is_bg3 = layer_index == 2;
            let wide = bg.tilemap_wider;
            let tall = bg.tilemap_higher;
            let cols = if wide { 64usize } else { 32 };
            let rows = if tall { 64usize } else { 32 };
            for ty in 0..rows {
                for tx in 0..cols {
                    let q = (if wide && tx >= 32 { 1 } else { 0 })
                        + (if tall && ty >= 32 {
                            if wide {
                                2
                            } else {
                                1
                            }
                        } else {
                            0
                        });
                    let within = (ty % 32) * 32 + (tx % 32);
                    let addr = base + q * 0x400 + within;
                    let entry_word = ppu.vram.get(addr).copied().unwrap_or(0);
                    let tile_number = usize::from(entry_word & 0x03ff);
                    if is_bg3 {
                        if entry_word == 0 {
                            continue;
                        }
                        let palette = (entry_word >> 10) & 7;
                        let pack = (tile_number as u16) | (palette << 10);
                        let key = modern_source_key(CHR_KIND_BG3, pack, 0);
                        let raw = decode_snes_2bpp_tile_indices(
                            &ppu.vram,
                            chr_base,
                            entry_word & 0x03ff,
                        );
                        let mut baked = [0u8; 64];
                        for (b, &p) in baked.iter_mut().zip(raw.iter()) {
                            *b = if p == 0 { 0 } else { (palette as u8) * 4 + p };
                        }
                        self.record_keyed(key, baked, chr_base + tile_number * 8);
                        self.record_keyed(
                            bg3_content_source_key(&baked),
                            baked,
                            chr_base + tile_number * 8,
                        );
                        continue;
                    }
                    let slot = (chr_base + tile_number * 16) / 16;
                    let mut src = game.vram_chr_source().get(slot);
                    if src.kind == CHR_KIND_NONE {
                        let Some(key) = content_hash_source_key(&ppu.vram, slot) else {
                            continue;
                        };
                        src = zelda3::LogicalChrSrc {
                            kind: CHR_KIND_BG_STREAM,
                            pack: ((key >> 16) & 0xffff) as u16,
                            tile_off: (key & 0xffff) as u16,
                        };
                    }
                    let palette_row = ((entry_word >> 10) & 7) as u8;
                    let scene = renderer::ModernAssetFrameScene::from_player_indoors_flag(
                        game.wram_image().get(PLAYER_IS_INDOORS).copied().unwrap_or(0),
                    );
                    let preview_src = game.vram_chr_preview_source().get(slot);
                    let usage_src =
                        if src.kind == CHR_KIND_BG_STREAM && preview_src.kind == CHR_KIND_BG {
                            preview_src
                        } else {
                            src
                        };
                    record_palette_usage_count(
                        &mut self.palette_usage_counts,
                        usage_src,
                        scene.bg_palette_name(),
                        palette_row,
                    );
                    let key = rekey_content_hash(&ppu.vram, slot, src);
                    let pattern = decode_snes_4bpp_tile_indices(&ppu.vram, slot * 16, 0);
                    if self.watch_key == Some(key) {
                        let mut h: u32 = 0x811c_9dc5;
                        for &b in pattern.iter() {
                            h ^= b as u32;
                            h = h.wrapping_mul(0x0100_0193);
                        }
                        let module = game.wram_image().get(0x10).copied().unwrap_or(0);
                        let submodule = game.wram_image().get(0x11).copied().unwrap_or(0);
                        let indoor = game.wram_image().get(0x1b).copied().unwrap_or(0);
                        let anim_pack = game.animated_tile_pack;
                        let entry = self
                            .watch_patterns
                            .entry(h)
                            .or_insert(WatchPatternRecord {
                                first_frame: cur_frame,
                                last_frame: cur_frame,
                                count: 0,
                                slot,
                                module,
                                submodule,
                                indoor,
                                anim_pack,
                            });
                        entry.last_frame = cur_frame;
                        entry.count += 1;
                    }
                    self.record_keyed(key, pattern, slot);
                    if src.kind != CHR_KIND_BG_STREAM {
                        // The renderer rekeys non-injective BG1/BG2 source tags to the
                        // frame-end 4bpp content hash and resolves that exact key from the
                        // source atlas when present. Emit the same key here so generic BG
                        // draws can use PNG/source art instead of staying live-indexed.
                        if let Some(hash_key) = content_hash_source_key(&ppu.vram, slot) {
                            self.record_keyed(hash_key, pattern, slot);
                        }
                    }
                }
            }
        }
    }

    fn collect_sprite_slots(&mut self, game: &ZeldaState) {
        let ppu = &game.ppu;
        for sprite_num in 0..128usize {
            let idx = sprite_num * 2;
            let oam0 = ppu.oam.get(idx).copied().unwrap_or(0);
            let y_byte = ((oam0 >> 8) & 0xff) as i32;
            if y_byte == 0xf0 {
                continue;
            }
            let hi_word = ppu.oam.get(0x100 + idx / 16).copied().unwrap_or(0);
            let hi_bits = (hi_word >> (idx % 16)) as i32;
            let size = SPRITE_SIZES[(ppu.obj_size & 7) as usize][((hi_bits >> 1) & 1) as usize];
            let object_x = (oam0 & 0xff) as i32 + (hi_bits & 1) * 256;
            if object_x > 256 && object_x + size - 1 < 512 {
                continue;
            }
            let mut x = object_x;
            if x >= 256 {
                x -= 512;
            }
            if x <= -size {
                continue;
            }
            let oam1 = ppu.oam.get(idx + 1).copied().unwrap_or(0);
            let obj_addr = if oam1 & 0x0100 != 0 {
                ppu.obj_tile_adr2
            } else {
                ppu.obj_tile_adr1
            };
            let tile_row_base = ((oam1 & 0xff) >> 4) as i32;
            let tile_col_base = (oam1 & 0x0f) as i32;
            let tiles_per_side = size / 8;
            for sty in 0..tiles_per_side {
                for stx in 0..tiles_per_side {
                    let used_tile =
                        (((tile_row_base + sty) << 4) | ((tile_col_base + stx) & 0x0f)) as u16;
                    let tile_word_base =
                        obj_addr.wrapping_add(used_tile.wrapping_mul(16)) as usize & 0x7fff;
                    let slot = tile_word_base / 16;
                    let mut src = game.vram_chr_source().get(slot);
                    if src.kind == CHR_KIND_NONE {
                        let Some(key) =
                            content_hash_source_key_for_kind(&ppu.vram, slot, CHR_KIND_SPRITE)
                        else {
                            continue;
                        };
                        src = zelda3::LogicalChrSrc {
                            kind: CHR_KIND_SPRITE,
                            pack: ((key >> 16) & 0xffff) as u16,
                            tile_off: (key & 0xffff) as u16,
                        };
                    }
                    let preview_src = game.vram_chr_preview_source().get(slot);
                    let usage_src = if src.kind == CHR_KIND_BG_STREAM
                        && preview_src.kind == CHR_KIND_SPRITE
                    {
                        preview_src
                    } else {
                        src
                    };
                    let palette_row = ((oam1 >> 9) & 7) as u8;
                    record_palette_usage_count(
                        &mut self.palette_usage_counts,
                        usage_src,
                        renderer::ModernAssetFrameScene::SPRITE_PALETTE_NAME,
                        palette_row,
                    );
                    let key = if src.kind == CHR_KIND_LINK {
                        content_hash_source_key_for_kind(&ppu.vram, slot, CHR_KIND_LINK_CONTENT)
                            .unwrap_or_else(|| {
                                modern_source_key(src.kind, src.pack, src.tile_off)
                            })
                    } else {
                        rekey_content_hash(&ppu.vram, slot, src)
                    };
                    let pattern = decode_snes_4bpp_tile_indices(&ppu.vram, slot * 16, 0);
                    self.record_keyed(key, pattern, slot);
                }
            }
        }
    }

    fn walk_all(
        &mut self,
        options: &DumpAssetsBySourceOptions,
        startup_frames: u32,
    ) -> (u32, u32) {
        let repo_root = Path::new(ASSETS_DUMP_REPO_ROOT);
        let max_frames = options.max_frames;
        if let Some(destination_id) = options.developer_destination.as_deref() {
            return self.walk_developer_destination(destination_id, max_frames);
        }
        let scripted_routes = resolve_scripted_dump_routes(options, repo_root);
        let startup_walked = if options.skip_startup {
            0
        } else {
            self.walk_startup(startup_frames, options.progress_interval)
        };
        let scripted_walked =
            self.walk_scripted_routes(&scripted_routes, repo_root, options.progress_interval);
        let replay_frames = if options.skip_replay {
            0
        } else {
            self.walk_replay(max_frames, options.progress_interval)
        };
        (
            startup_walked
                .wrapping_add(scripted_walked)
                .wrapping_add(replay_frames),
            scripted_walked,
        )
    }

    fn walk_developer_destination(&mut self, destination_id: &str, max_frames: u32) -> (u32, u32) {
        let (mut game, start_frame) =
            load_developer_destination(destination_id).unwrap_or_else(|e| {
                eprintln!("failed to load developer destination {destination_id}: {e}");
                process::exit(1);
            });
        let mut frames = 0u32;
        while frames < max_frames {
            let step = panic::catch_unwind(AssertUnwindSafe(|| {
                game.zelda_run_frame(0);
            }));
            if step.is_err() {
                eprintln!(
                    "[warn] developer destination {destination_id} frame {frames} panicked; stopping walk early"
                );
                break;
            }
            frames = frames.wrapping_add(1);
            self.collect_used_slots(&mut game, start_frame.wrapping_add(frames));
        }
        (frames, frames)
    }

    fn walk_startup(&mut self, startup_frames: u32, progress_interval: u32) -> u32 {
        // Plain `cargo run` boots the embedded pack.  The startup coverage capture
        // must use that same state; using the separately generated disk pack can
        // produce different initial CHR and leave a live-only fatal gap.
        let mut startup_game = load_embedded_play_state();
        let mut startup_walked = 0u32;
        // The first presented display is the freshly initialized PPU/OAM state,
        // before the first emulation step.  Capture it as a normal source-backed
        // asset as well, rather than leaving live startup to a fallback path.
        self.collect_used_slots(&mut startup_game, startup_walked);
        while startup_walked < startup_frames {
            let step = panic::catch_unwind(AssertUnwindSafe(|| {
                startup_game.zelda_run_frame(0);
            }));
            if step.is_err() {
                eprintln!(
                    "[warn] startup frame {startup_walked} panicked; stopping startup walk early"
                );
                break;
            }
            startup_walked = startup_walked.wrapping_add(1);
            self.collect_used_slots(&mut startup_game, startup_walked);
            if progress_interval != 0 && startup_walked.is_multiple_of(progress_interval) {
                eprintln!("[dump] startup progress frames={startup_walked}");
            }
        }
        startup_walked
    }

    fn walk_scripted_routes(
        &mut self,
        scripted_routes: &[ScriptedDumpRoute],
        repo_root: &Path,
        progress_interval: u32,
    ) -> u32 {
        let mut scripted_walked = 0u32;
        for route in scripted_routes {
            let script_path = if route.input_script.is_absolute() {
                route.input_script.clone()
            } else {
                repo_root.join(&route.input_script)
            };
            let script = match InputScript::from_path(&script_path) {
                Ok(script) => script,
                Err(e) => {
                    eprintln!(
                        "[warn] failed to parse scripted source dump route {} ({}): {e}",
                        route.name,
                        script_path.display()
                    );
                    continue;
                }
            };
            let (mut game, start_frame) = match route.checkpoint_path.as_deref() {
                Some(checkpoint_path) => {
                    let checkpoint_path = if checkpoint_path.is_absolute() {
                        checkpoint_path.to_path_buf()
                    } else {
                        repo_root.join(checkpoint_path)
                    };
                    load_play_or_checkpoint(ASSETS_DUMP_ROM, Some(&checkpoint_path))
                }
                None => (load_play_state(ASSETS_DUMP_ROM), 0),
            };
            if let Some(path) = route.load_sram.as_deref() {
                let path = if path.is_absolute() {
                    path.to_path_buf()
                } else {
                    repo_root.join(path)
                };
                let sram = read_file_or_exit(&path, "SRAM");
                apply_sram_to_game_or_exit(&mut game, &path, &sram);
            }
            let mut frames = 0u32;
            while frames < route.frames {
                let absolute_frame = start_frame.wrapping_add(frames);
                let input = script.input_for_frame(absolute_frame);
                let step = panic::catch_unwind(AssertUnwindSafe(|| {
                    game.zelda_run_frame(input as i32);
                }));
                if step.is_err() {
                    eprintln!(
                        "[warn] scripted route {} frame {frames} panicked; stopping route walk early",
                        route.name
                    );
                    break;
                }
                frames = frames.wrapping_add(1);
                scripted_walked = scripted_walked.wrapping_add(1);
                self.collect_used_slots(&mut game, absolute_frame.wrapping_add(1));
                if progress_interval != 0 && scripted_walked.is_multiple_of(progress_interval) {
                    eprintln!(
                        "[dump] scripted progress frames={scripted_walked} route={}",
                        route.name
                    );
                }
            }
        }
        scripted_walked
    }

    fn walk_replay(&mut self, max_frames: u32, progress_interval: u32) -> u32 {
        let mut game = load_translated_replay_state(ASSETS_DUMP_ROM);
        if let Err(e) = game.replay_save_file(Path::new(ASSETS_DUMP_REPLAY)) {
            eprintln!("failed to load replay save {ASSETS_DUMP_REPLAY}: {e}");
            process::exit(1);
        }
        let mut frames = game.state_recorder.replay_frame_counter;
        while frames < max_frames && game.state_recorder.replay_mode {
            let step = panic::catch_unwind(AssertUnwindSafe(|| {
                game.zelda_run_frame_with_replay_input_override(0, None);
            }));
            if step.is_err() {
                eprintln!("[warn] replay frame {frames} panicked; stopping walk early");
                break;
            }
            frames = frames.wrapping_add(1);
            self.collect_used_slots(&mut game, frames);
            if progress_interval != 0 && frames.is_multiple_of(progress_interval) {
                eprintln!("[dump] replay progress frames={frames} max_frames={max_frames}");
            }
        }
        frames
    }

    fn log_watch_report(&self) {
        let Some(wk) = self.watch_key else {
            return;
        };
        eprintln!(
            "[WATCH] key 0x{wk:016x}: {} distinct pattern(s) over the route{}",
            self.watch_patterns.len(),
            if self.watch_patterns.len() > 1 {
                "  => AMBIGUOUS KEY (non-injective / collision)"
            } else {
                "  => injective (mismatch is elsewhere: stale tag or gap)"
            }
        );
        for (h, rec) in &self.watch_patterns {
            eprintln!(
                "[WATCH]   pattern 0x{h:08x}: frames {}..{} (x{}), first slot 0x{:03x} \
                 | @first: module=0x{:02x} submodule=0x{:02x} indoor={} anim_pack=0x{:04x}",
                rec.first_frame,
                rec.last_frame,
                rec.count,
                rec.slot,
                rec.module,
                rec.submodule,
                rec.indoor,
                rec.anim_pack,
            );
        }
    }

    fn write_outputs(
        &self,
        options: &DumpAssetsBySourceOptions,
        startup_frames: u32,
        frames_walked: u32,
        scripted_frames_walked: u32,
    ) {
        let mut bin = Vec::with_capacity(self.cells.len() * 64);
        let mut manifest_cells = Vec::with_capacity(self.cells.len());
        let mut count_bg = 0usize;
        let mut count_sprite = 0usize;
        let mut count_link = 0usize;
        let mut count_bg3 = 0usize;
        let mut dropped_bg3 = 0usize;
        let mut key_by_id = vec![0u64; self.cells.len()];
        for (&key, &id) in &self.cell_by_key {
            key_by_id[id] = key;
        }
        for (id, pattern) in self.cells.iter().enumerate() {
            let key = key_by_id[id];
            let (kind, pack, tile_off) = if key < (1u64 << 32) {
                (
                    CHR_KIND_LINK,
                    ((key >> 14) & 0x3ff) as u16,
                    (key & 0x3fff) as u16,
                )
            } else {
                (
                    (key >> 32) as u8,
                    ((key >> 16) & 0xffff) as u16,
                    (key & 0xffff) as u16,
                )
            };
            if kind == CHR_KIND_BG3 && self.ambiguous_keys.contains(&key) {
                dropped_bg3 += 1;
                continue;
            }
            let new_id = manifest_cells.len() as u32;
            bin.extend_from_slice(&pattern[..]);
            match kind {
                CHR_KIND_BG => count_bg += 1,
                CHR_KIND_SPRITE => count_sprite += 1,
                CHR_KIND_LINK => count_link += 1,
                CHR_KIND_LINK_CONTENT => count_link += 1,
                CHR_KIND_BG3 => count_bg3 += 1,
                _ => {}
            }
            manifest_cells.push(AssetsBySourceCell {
                id: new_id,
                key,
                kind,
                pack,
                tile_off,
            });
        }
        let cell_count = manifest_cells.len();
        let no_write = std::env::var("ZELDA3_DUMP_NO_WRITE").is_ok();

        if !no_write {
            if let Err(e) = write_assets_index_png(ASSETS_BY_SOURCE_OUT_PNG, &bin, cell_count) {
                eprintln!("failed to write assets index PNG {ASSETS_BY_SOURCE_OUT_PNG}: {e}");
                process::exit(1);
            }
        }

        let manifest = AssetsBySourceManifest {
            format: "zelda3_assets_by_source_v2_png",
            cell_count: cell_count as u32,
            cells: manifest_cells,
        };
        let json = match serde_json::to_vec_pretty(&manifest) {
            Ok(j) => j,
            Err(e) => {
                eprintln!("failed to serialize assets manifest: {e}");
                process::exit(1);
            }
        };
        if !no_write {
            if let Err(e) = fs::write(ASSETS_BY_SOURCE_OUT_JSON, &json) {
                eprintln!("failed to write assets manifest {ASSETS_BY_SOURCE_OUT_JSON}: {e}");
                process::exit(1);
            }
            if !options.merge_existing || options.write_palette_usage {
                let usage_manifest = PaletteUsageManifest {
                    format: "zelda3_palette_usage_v1",
                    entries: palette_usage_entries_from_counts(&self.palette_usage_counts),
                };
                let usage_json = match serde_json::to_vec_pretty(&usage_manifest) {
                    Ok(j) => j,
                    Err(e) => {
                        eprintln!("failed to serialize palette usage manifest: {e}");
                        process::exit(1);
                    }
                };
                if let Some(parent) = Path::new(PALETTE_USAGE_OUT_JSON).parent() {
                    if let Err(e) = fs::create_dir_all(parent) {
                        eprintln!(
                            "failed to create palette usage dir {}: {e}",
                            parent.display()
                        );
                        process::exit(1);
                    }
                }
                if let Err(e) = fs::write(PALETTE_USAGE_OUT_JSON, &usage_json) {
                    eprintln!(
                        "failed to write palette usage manifest {PALETTE_USAGE_OUT_JSON}: {e}"
                    );
                    process::exit(1);
                }
            }
        } else {
            eprintln!("[dump] ZELDA3_DUMP_NO_WRITE set - atlas files NOT written (diagnostic run)");
        }

        if self.collisions > 0 {
            eprintln!(
                "[warn] {} source->pattern collisions (kept first per key)",
                self.collisions
            );
        }
        println!(
            "dumped assets-by-source cells={cell_count} kind_counts(bg/sprite/link/bg3)={count_bg}/{count_sprite}/{count_link}/{count_bg3} dropped_bg3_ambiguous={dropped_bg3} palette_usage_entries={} frames={frames_walked} startup_frames={startup_frames} scripted_frames={scripted_frames_walked} replay_max_frames={}",
            palette_usage_entries_from_counts(&self.palette_usage_counts).len(),
            options.max_frames,
        );
    }
}

fn resolve_scripted_dump_routes(
    options: &DumpAssetsBySourceOptions,
    repo_root: &Path,
) -> Vec<ScriptedDumpRoute> {
    let mut scripted_routes = if options.skip_scripted {
        Vec::new()
    } else if let Some(input_script_path) = options.input_script_path.as_ref() {
        vec![ScriptedDumpRoute {
            name: input_script_path.display().to_string(),
            frames: options.max_frames,
            input_script: input_script_path.clone(),
            checkpoint_path: None,
            load_sram: options.load_sram.clone(),
        }]
    } else {
        scripted_dump_routes(repo_root, options.max_frames)
    };
    if options.window_frames.is_some() && options.only_window.is_none() {
        eprintln!("--window-frames requires --only-window");
        process::exit(2);
    }
    if let Some(only_window) = options.only_window.as_deref() {
        scripted_routes.retain(|route| route.name == only_window);
        if scripted_routes.is_empty() {
            eprintln!("--only-window did not match a passing oracle window: {only_window}");
            process::exit(2);
        }
        if let Some(window_frames) = options.window_frames {
            for route in &mut scripted_routes {
                route.frames = window_frames;
            }
        }
    }
    scripted_routes
}

/// Emits `developer_tilesets/assets_by_source.{bin,json}`.
pub(crate) fn run_dump_assets_by_source(args: &[String]) {
    let options = parse_dump_assets_by_source_options(args);
    let startup_frames = std::env::var("ZELDA3_DUMP_STARTUP_FRAMES")
        .ok()
        .map(|s| {
            s.parse::<u32>().unwrap_or_else(|_| {
                eprintln!("invalid ZELDA3_DUMP_STARTUP_FRAMES: {s}");
                process::exit(2);
            })
        })
        .unwrap_or(30_000);
    let watch_key: Option<u64> = std::env::var("ZELDA3_DUMP_WATCH_KEY")
        .ok()
        .and_then(|s| u64::from_str_radix(s.trim().trim_start_matches("0x"), 16).ok());

    let mut collector = AssetSourceCollector::new(watch_key);
    if options.merge_existing {
        collector.seed_existing(
            Path::new(ASSETS_BY_SOURCE_OUT_JSON),
            Path::new(ASSETS_BY_SOURCE_OUT_PNG),
        );
    }

    let original_hook = panic::take_hook();
    panic::set_hook(Box::new(|_| {}));
    let walk = panic::catch_unwind(AssertUnwindSafe(|| {
        collector.walk_all(&options, startup_frames)
    }));
    panic::set_hook(original_hook);

    let (frames_walked, scripted_frames_walked) = match walk {
        Ok(f) => f,
        Err(_) => {
            eprintln!("assets-by-source walk aborted by panic");
            process::exit(1);
        }
    };

    collector.log_watch_report();
    collector.write_outputs(&options, startup_frames, frames_walked, scripted_frames_walked);
}

#[cfg(test)]
mod palette_usage_tests {
    use super::*;

    #[test]
    fn developer_destination_dump_defaults_to_one_frame() {
        let args = vec![
            "--developer-destination".to_string(),
            "route-late-checkpoint".to_string(),
            "--merge-existing".to_string(),
        ];

        let options = parse_dump_assets_by_source_options(&args);

        assert_eq!(options.max_frames, 1);
        assert_eq!(
            options.developer_destination.as_deref(),
            Some("route-late-checkpoint")
        );
        assert!(options.merge_existing);
    }

    #[test]
    fn developer_destination_dump_accepts_explicit_frame_count() {
        let args = vec![
            "4".to_string(),
            "--developer-destination".to_string(),
            "preset-dev-sandbox".to_string(),
        ];

        let options = parse_dump_assets_by_source_options(&args);

        assert_eq!(options.max_frames, 4);
        assert_eq!(
            options.developer_destination.as_deref(),
            Some("preset-dev-sandbox")
        );
    }

    #[test]
    fn only_window_dump_accepts_explicit_local_frame_count() {
        let args = vec![
            "--only-window".to_string(),
            "coverage-branch-496311-pikit-shield-drop".to_string(),
            "--window-frames".to_string(),
            "10000".to_string(),
            "--merge-existing".to_string(),
        ];

        let options = parse_dump_assets_by_source_options(&args);

        assert_eq!(
            options.only_window.as_deref(),
            Some("coverage-branch-496311-pikit-shield-drop")
        );
        assert_eq!(options.window_frames, Some(10000));
        assert!(options.merge_existing);
    }

    #[test]
    fn route_start_dump_accepts_input_script_and_sram() {
        let args = vec![
            "274263".to_string(),
            "--input-script".to_string(),
            "scripts/inputs/tas-us-full-completion-smv.txt".to_string(),
            "--load-sram".to_string(),
            "scripts/inputs/tas-us-full-completion-smv.sram".to_string(),
            "--merge-existing".to_string(),
            "--skip-startup".to_string(),
            "--skip-scripted".to_string(),
            "--skip-replay".to_string(),
        ];

        let options = parse_dump_assets_by_source_options(&args);

        assert_eq!(options.max_frames, 274263);
        assert_eq!(
            options.input_script_path.as_deref(),
            Some(Path::new("scripts/inputs/tas-us-full-completion-smv.txt"))
        );
        assert_eq!(
            options.load_sram.as_deref(),
            Some(Path::new("scripts/inputs/tas-us-full-completion-smv.sram"))
        );
        assert!(options.merge_existing);
        assert!(options.skip_startup);
        assert!(options.skip_scripted);
        assert!(options.skip_replay);
    }

    #[test]
    fn raw_chr_sources_map_to_base_tile_usage_keys() {
        let bg = zelda3::LogicalChrSrc {
            kind: CHR_KIND_BG,
            pack: 5,
            tile_off: 17,
        };
        let sprite = zelda3::LogicalChrSrc {
            kind: CHR_KIND_SPRITE,
            pack: 12,
            tile_off: 3,
        };
        let streamed = zelda3::LogicalChrSrc {
            kind: CHR_KIND_BG_STREAM,
            pack: 0x1234,
            tile_off: 0x5678,
        };

        self::assert_palette_usage_key(
            palette_usage_key_from_chr_source(bg, "palette_dung_bg_main", 2),
            "bg",
            "kBgGfx",
            5,
            17,
            "palette_dung_bg_main",
            2,
        );
        self::assert_palette_usage_key(
            palette_usage_key_from_chr_source(sprite, "palette_main_spr", 6),
            "sprite",
            "kSprGfx",
            12,
            3,
            "palette_main_spr",
            6,
        );
        self::assert_palette_usage_key(
            palette_usage_key_from_chr_source(streamed, "palette_dung_bg_main", 1),
            "bg",
            "kBgGfx",
            0x1234,
            0x5678,
            "palette_dung_bg_main",
            1,
        );
    }

    #[test]
    fn content_hash_source_key_encodes_frame_end_tile_bytes() {
        let mut vram = vec![0u16; 0x40];
        for (i, word) in vram[0x20..0x30].iter_mut().enumerate() {
            *word = 0x1000u16.wrapping_add(i as u16);
        }
        let h = chr_content_hash32(&vram[0x20..0x30]);

        assert_eq!(
            content_hash_source_key(&vram, 2),
            Some(modern_source_key(
                CHR_KIND_BG_STREAM,
                (h >> 16) as u16,
                (h & 0xffff) as u16
            ))
        );
        assert_eq!(content_hash_source_key(&vram, 4), None);
    }

    #[test]
    fn content_hash_source_key_can_encode_link_content_kind() {
        let mut vram = vec![0u16; 0x40];
        for (i, word) in vram[0x20..0x30].iter_mut().enumerate() {
            *word = 0x2000u16.wrapping_add(i as u16);
        }
        let h = chr_content_hash32(&vram[0x20..0x30]);

        assert_eq!(
            content_hash_source_key_for_kind(&vram, 2, CHR_KIND_LINK_CONTENT),
            Some(modern_source_key(
                CHR_KIND_LINK_CONTENT,
                (h >> 16) as u16,
                (h & 0xffff) as u16
            ))
        );
    }

    #[test]
    fn bg3_content_source_key_uses_distinct_content_kind() {
        let mut indices = [0u8; 64];
        indices[0] = 14;
        indices[63] = 3;
        let h = index_pattern_hash32(&indices);

        assert_eq!(
            bg3_content_source_key(&indices),
            modern_source_key(CHR_KIND_BG3_CONTENT, (h >> 16) as u16, (h & 0xffff) as u16)
        );
    }

    fn assert_palette_usage_key(
        got: Option<PaletteUsageKey>,
        source_kind: &str,
        asset: &str,
        pack: u16,
        tile: u16,
        palette: &str,
        palette_row: u8,
    ) {
        let got = got.expect("expected usage key");
        assert_eq!(got.source_kind, source_kind);
        assert_eq!(got.asset, asset);
        assert_eq!(got.pack, pack);
        assert_eq!(got.tile, tile);
        assert_eq!(got.bpp, 3);
        assert_eq!(got.preview_palette, palette);
        assert_eq!(got.preview_palette_row, palette_row);
    }
}
