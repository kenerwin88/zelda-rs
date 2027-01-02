//! zelda3-rs native Rust binary.
//!
//! Runs the standalone native ALttP engine from the embedded asset pack:
//! steps `ZeldaState`, presents modern GPU frames, renders audio, and saves SRAM.

mod asset_palette_commands;
mod asset_source_dump_commands;
mod audio_trace;
mod developer_destinations;
#[cfg(test)]
mod developer_modern_map;
mod developer_room_commands;
mod frame_dump_commands;
mod full_ledger_smoke;
mod gpu_capture;
mod hd_authoring_commands;
mod image_output;
mod index_dump_commands;
mod index_source_keys;
mod indexed_tile_sheet;
mod input_script;
mod lagless_replay;
mod live_input_recording;
mod overworld_dump_commands;
mod play_commands;
mod play_renderer;
mod render_diagnostics;
mod sheet_dump_commands;

use std::backtrace::Backtrace;
use std::env;
use std::fs;
use std::io::Write;
use std::panic::{self, AssertUnwindSafe, PanicHookInfo};
use std::path::{Path, PathBuf};
use std::process;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use asset_palette_commands::run_dump_reference_palette;
use asset_source_dump_commands::run_dump_assets_by_source;
use developer_room_commands::{run_dump_developer_destination, run_dump_developer_tileset};
use frame_dump_commands::{
    run_dump_frame, run_dump_overworld_screen, run_dump_replay_checkpoint_ppu,
    run_scan_replay_checkpoints, run_smoke_asset_gpu,
};
use gpu_capture::ModernAssetGpuReadbackRenderer;
use hd_authoring_commands::{run_dump_hd_capture, run_slice_hd_cells};
use index_dump_commands::{run_dump_dungeon_index_tiles, run_dump_sprite_index_tiles};
use overworld_dump_commands::{run_dump_unique_overworld_cells, run_dump_unique_overworld_tiles};
use play_commands::{run_frontend_smoke, run_play};
use render_diagnostics::format_render_ppu_summary;
use serde::{Deserialize, Serialize};
use sheet_dump_commands::{run_dump_dungeon_sheet_png, run_dump_sprite_sheet_png};
use snes::consts::PPU_EXTRA_LEFT_RIGHT;
use zelda3::{config::parse_config_file_context, ZeldaState};

/// Positional-bincode checkpoint layout/ownership version. Bump the trailing number
/// whenever a serialized `ZeldaState` field is added, removed or reordered;
/// older `rust.z3state` files are then rejected with a clear message instead
/// of failing mid-decode. 06 (2026-09-08): save progress owns named fields
/// and dungeon-room records instead of an overlapping 0x500-byte save bank.
/// 08 (2026-09-09): the world transient owns a 32-word overworld map16 stripe
/// instead of a 0x400-word mirror of the dungeon replacement bank. 09
/// (2026-09-09): the scroll copy no longer shadows the palette backup bank.
/// 10 (2026-09-09): the palette theme and sprite system no longer mirror the
/// dungeon entrance backup. 11 (2026-09-09): the world transient no longer
/// duplicates the HUD item slot, the travel-bird byte, or the layer masks,
/// and the entrance id is its original byte. 12 (2026-09-09): the world
/// scroll state no longer mirrors the room-bound words. 13 (2026-09-09): the
/// world transient dropped its two dead HUD timer fields. 18 (2026-09-10):
/// the sprite workspace holds two zero-page words, not sixteen bytes. 19
/// (2026-09-10): the display state no longer mirrors the star-tile phase. 20
/// (2026-09-10): the attract scene no longer mirrors the mode-7 zoom timer and
/// the dungeon room items no longer mirror the map-state word. 21
/// (2026-09-10): the dungeon environment no longer mirrors the water counter.
/// 23 (2026-10-23): inventory resources/equipment are authoritative owners;
/// older checkpoints can contain native fields saved before deferred adoption.
/// 24 (2026-10-23): save-progress records/runtime bytes are authoritative too.
const PLAY_CRASH_CHECKPOINT_MAGIC: &[u8; 8] = b"Z3RSPC27";
pub(crate) const TRACE_MAIN_MODULE_INDEX: usize = 0x10;
pub(crate) const TRACE_SUBMODULE_INDEX: usize = 0x11;
pub(crate) const TRACE_SUBSUBMODULE_INDEX: usize = 0xb0;
pub(crate) const TRACE_JOYPAD1H_LAST: usize = 0x0f0;
pub(crate) const TRACE_JOYPAD1L_LAST: usize = 0x0f2;
pub(crate) const TRACE_FILTERED_JOYPAD_H: usize = 0x0f4;
pub(crate) const TRACE_FILTERED_JOYPAD_L: usize = 0x0f6;
pub(crate) const TRACE_SELECTFILE_VAR3: usize = 0x0b10;
pub(crate) const TRACE_SELECTFILE_VAR7: usize = 0x0b11;
pub(crate) const TRACE_SELECTFILE_VAR9: usize = 0x0b13;
pub(crate) const TRACE_SELECTFILE_VAR11: usize = 0x0b14;
pub(crate) const TRACE_SELECTFILE_VAR5: usize = 0x0b15;
pub(crate) const TRACE_SELECTFILE_VAR10: usize = 0x0b16;
pub(crate) const TRACE_SELECTFILE_ARR2_1: usize = 0x0cb;
pub(crate) const PLAYER_IS_INDOORS: usize = 0x001b;
const EMBEDDED_ASSETS: &[u8] = include_bytes!(env!("ZELDA3_EMBEDDED_ASSETS"));

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.get(1).map(String::as_str) == Some("--standalone-smoke") {
        run_standalone_smoke(&args[2..]);
        return;
    }
    if args.get(1).map(String::as_str) == Some("--sram-smoke") {
        run_sram_smoke();
        return;
    }
    if args.get(1).map(String::as_str) == Some("--frontend-smoke") {
        run_frontend_smoke(&args[2..]);
        return;
    }
    if args.get(1).map(String::as_str) == Some("--smoke-asset-gpu") {
        run_smoke_asset_gpu(&args[2..]);
        return;
    }
    if args.get(1).map(String::as_str) == Some("--smoke-full-ledger") {
        full_ledger_smoke::run_smoke_full_ledger(&args[2..]);
        return;
    }
    if args.get(1).map(String::as_str) == Some("--dump-frame") {
        run_dump_frame(&args[2..]);
        return;
    }
    if args.get(1).map(String::as_str) == Some("--dump-developer-destination") {
        run_dump_developer_destination(&args[2..]);
        return;
    }
    if args.get(1).map(String::as_str) == Some("--dump-overworld-screen") {
        run_dump_overworld_screen(&args[2..]);
        return;
    }
    if args.get(1).map(String::as_str) == Some("--scan-replay-checkpoints") {
        run_scan_replay_checkpoints(&args[2..]);
        return;
    }
    if args.get(1).map(String::as_str) == Some("--dump-replay-checkpoint-ppu") {
        run_dump_replay_checkpoint_ppu(&args[2..]);
        return;
    }
    if args.get(1).map(String::as_str) == Some("--dump-developer-tileset") {
        run_dump_developer_tileset(&args[2..]);
        return;
    }
    if args.get(1).map(String::as_str) == Some("--dump-unique-overworld-cells") {
        run_dump_unique_overworld_cells(&args[2..]);
        return;
    }
    if args.get(1).map(String::as_str) == Some("--dump-unique-overworld-tiles") {
        run_dump_unique_overworld_tiles(&args[2..]);
        return;
    }
    if args.get(1).map(String::as_str) == Some("--dump-dungeon-index-tiles") {
        run_dump_dungeon_index_tiles(&args[2..]);
        return;
    }
    if args.get(1).map(String::as_str) == Some("--dump-sprite-index-tiles") {
        run_dump_sprite_index_tiles(&args[2..]);
        return;
    }
    if args.get(1).map(String::as_str) == Some("--dump-sprite-sheet-png") {
        run_dump_sprite_sheet_png(&args[2..]);
        return;
    }
    if args.get(1).map(String::as_str) == Some("--dump-dungeon-sheet-png") {
        run_dump_dungeon_sheet_png(&args[2..]);
        return;
    }
    if args.get(1).map(String::as_str) == Some("--dump-assets-by-source") {
        run_dump_assets_by_source(&args[2..]);
        return;
    }
    if args.get(1).map(String::as_str) == Some("--dump-asset-pack") {
        run_dump_asset_pack(&args[2..]);
        return;
    }
    if args.get(1).map(String::as_str) == Some("--bless-chr") {
        run_bless_chr(&args[2..]);
        return;
    }
    if args.get(1).map(String::as_str) == Some("--dump-reference-palette") {
        run_dump_reference_palette(&args[2..]);
        return;
    }
    if args.get(1).map(String::as_str) == Some("--dump-hd-capture") {
        run_dump_hd_capture(&args[2..]);
        return;
    }
    if args.get(1).map(String::as_str) == Some("--slice-hd-cells") {
        run_slice_hd_cells(&args[2..]);
        return;
    }
    if args.get(1).map(String::as_str) == Some("--replay-crash") {
        run_replay_crash(&args[2..]);
        return;
    }
    if matches!(args.get(1).map(String::as_str), Some("--replay-lagless" | "--convert-lagless")) {
        lagless_replay::run(&args[2..], args[1] == "--convert-lagless");
        return;
    }
    if args.get(1).map(String::as_str) == Some("--record-lagless") {
        let dir = args.get(2).filter(|_| args.len() == 3).unwrap_or_else(|| {
            eprintln!("usage: zelda3 --record-lagless SESSION_DIRECTORY");
            process::exit(2);
        });
        play_commands::run_record_lagless(Path::new(dir));
        return;
    }
    // Launch the native game from the embedded asset pack.
    run_play();
}

/// Write the embedded, source-authoritative asset pack to disk. This is the
/// canonical way to (re)generate the on-disk `zelda3_assets.dat` that the
/// replay/parity flows load via `find_asset_pack`. Since the pack is embedded
/// at build time (build.rs), the emitted file is byte-identical to what this
/// binary runs with — including the required `kDialogueSourceSemantic` sidecar
/// that older restool packs lack. Defaults to `zelda3_assets.dat` in the cwd.
fn run_dump_asset_pack(args: &[String]) {
    let out = args
        .first()
        .map(String::as_str)
        .unwrap_or("zelda3_assets.dat");
    if let Err(e) = fs::write(out, EMBEDDED_ASSETS) {
        eprintln!("failed to write asset pack {out}: {e}");
        process::exit(1);
    }
    println!("wrote {} bytes to {out}", EMBEDDED_ASSETS.len());
}

/// Regenerate the CHR parity lock from the tracked editable sheets. This is the
/// "accept my edits" step: after changing a sheet PNG, the build fails until the
/// lock is refreshed to match. Usage: `zelda3 --bless-chr [<sheets-dir> <lock-path>]`.
/// Defaults the sheets dir to the repo's `assets/chr` and the lock to
/// `<sheets-dir>/chr.sha1`.
fn run_bless_chr(args: &[String]) {
    let default_sheets_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("zelda3-bin lives under the workspace root")
        .join("assets/chr");
    let sheets_dir = args
        .first()
        .map(std::path::PathBuf::from)
        .unwrap_or(default_sheets_dir);
    if !sheets_dir.is_dir() {
        eprintln!(
            "CHR sheets directory {} does not exist; pass a sheets dir or create the tracked assets/chr",
            sheets_dir.display()
        );
        process::exit(1);
    }
    let lock_path = args
        .get(1)
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| sheets_dir.join("chr.sha1"));

    let sheets = zelda3_chr::read_sheets_dir(&sheets_dir).unwrap_or_else(|e| {
        eprintln!(
            "failed to read CHR sheets from {}: {e}",
            sheets_dir.display()
        );
        process::exit(1);
    });
    let lock = zelda3_chr::generate_sha_lock(&sheets);
    if let Err(e) = fs::write(&lock_path, &lock) {
        eprintln!("failed to write {}: {e}", lock_path.display());
        process::exit(1);
    }
    let block_count: usize = sheets.iter().map(|sheet| sheet.blocks.len()).sum();
    println!(
        "blessed {} CHR sheets ({block_count} blocks): {} -> {}",
        sheets.len(),
        sheets_dir.display(),
        lock_path.display()
    );
}

pub(crate) fn read_le_u16(bytes: &[u8], index: usize) -> u16 {
    u16::from_le_bytes([bytes[index], bytes[index + 1]])
}

pub(crate) fn write_le_u16(bytes: &mut [u8], index: usize, value: u16) {
    let [lo, hi] = value.to_le_bytes();
    bytes[index] = lo;
    bytes[index + 1] = hi;
}

fn parse_u16_auto(value: &str) -> Option<u16> {
    value
        .strip_prefix("0x")
        .or_else(|| value.strip_prefix("0X"))
        .map(|hex| u16::from_str_radix(hex, 16).ok())
        .unwrap_or_else(|| value.parse::<u16>().ok())
}


fn run_standalone_smoke(args: &[String]) {
    let frames: u32 = args.first().map(|s| s.parse().unwrap_or(2)).unwrap_or(2);
    // `ZELDA3_SMOKE_INPUT_PULSE=<mask>` presses the joypad mask for eight of
    // every sixteen frames, enough to walk the build from the title
    // through the file select into the game.
    let pulse: u16 = env::var("ZELDA3_SMOKE_INPUT_PULSE")
        .ok()
        .and_then(|v| u16::from_str_radix(v.trim_start_matches("0x"), 16).ok())
        .unwrap_or(0);
    let input_script = env::var_os("ZELDA3_SMOKE_INPUT_SCRIPT").map(|path| {
        crate::input_script::InputScript::from_path(Path::new(&path)).unwrap_or_else(|e| {
            eprintln!("failed to load ZELDA3_SMOKE_INPUT_SCRIPT {path:?}: {e}");
            process::exit(2);
        })
    });
    let mut game = load_romless_play_state();
    if env::var_os("ZELDA3_SMOKE_KEEP_SRAM").is_none() {
        game.sram.fill(0);
    }
    if let Some(path) = env::var_os("ZELDA3_SMOKE_SRAM") {
        let sram = fs::read(&path).unwrap_or_else(|e| {
            eprintln!("failed to read {path:?}: {e}");
            process::exit(2);
        });
        let len = sram.len().min(game.sram.len());
        game.sram[..len].copy_from_slice(&sram[..len]);
    }
    let mut audio = vec![0i16; 735 * 2];
    let mut audio_hash: u64 = 0xcbf29ce484222325;
    let mut ppu_stream_hash: u64 = 0xcbf29ce484222325;
    let mut last_ppu_hash: u64 = 0;
    let render_stride = env::var("ZELDA3_SMOKE_RENDER_STRIDE")
        .ok()
        .and_then(|s| s.parse::<u32>().ok())
        .filter(|&n| n > 0);
    let render_from = env::var("ZELDA3_SMOKE_RENDER_FROM")
        .ok()
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(0);
    let gpu_renderer = render_stride.map(|_| {
        crate::gpu_capture::ModernAssetGpuReadbackRenderer::load_from_env().unwrap_or_else(|e| {
            eprintln!("failed to initialize GPU readback renderer for smoke verification: {e}");
            process::exit(2);
        })
    });
    let mut rgba_stream_hash: u64 = 0xcbf29ce484222325;
    let mut last_rgba_hash: Option<u64> = None;
    let mut rendered_frames: u32 = 0;

    for frame in 0..frames {
        let input = if let Some(script) = input_script.as_ref() {
            script.input_for_frame(frame)
        } else if pulse != 0 && frame % 16 < 8 {
            pulse
        } else {
            0
        };
        game.zelda_run_frame(i32::from(input));
        game.zelda_render_audio(&mut audio, 735, 2);
        for &sample in &audio {
            audio_hash = fnv1a64_extend(audio_hash, &sample.to_le_bytes());
        }
        game.zelda_discard_unused_audio_frames();
        let display = crate::gpu_capture::capture_gpu_frame_from_game(&game);
        last_ppu_hash = crate::gpu_capture::capture_identity_fnv1a64(&display);
        ppu_stream_hash = fnv1a64_extend(ppu_stream_hash, &last_ppu_hash.to_le_bytes());

        let mut frame_rgba_hash = None;
        if let (Some(stride), Some(renderer)) = (render_stride, gpu_renderer.as_ref()) {
            let is_checkpoint =
                frame >= render_from && (frame % stride == 0 || frame + 1 == frames);
            if is_checkpoint {
                let rgba = renderer.render_capture_rgba(&display).unwrap_or_else(|e| {
                    eprintln!("smoke frame={frame} GPU RGBA readback failed: {e}");
                    process::exit(1);
                });
                let h = fnv1a64(rgba.as_slice());
                rgba_stream_hash = fnv1a64_extend(rgba_stream_hash, &h.to_le_bytes());
                last_rgba_hash = Some(h);
                frame_rgba_hash = Some(h);
                rendered_frames += 1;
            }
        }

        if frame % 100 == 0 && env::var_os("ZELDA3_SMOKE_TRACE").is_some() {
            let wram = game.wram_image();
            let rgba_suffix = frame_rgba_hash
                .map(|h| format!(" rgba_fnv1a64={h:016x}"))
                .unwrap_or_default();
            eprintln!(
                "smoke frame={frame} main={:#04x} sub={:#04x} indoors={} room={:#06x} area={:#04x} x={} y={} hp={} sword={} ram_fnv1a64={:016x} audio_fnv1a64={audio_hash:016x} ppu_fnv1a64={last_ppu_hash:016x}{rgba_suffix}",
                wram[0x10],
                wram[0x11],
                wram[0x1b],
                read_le_u16(&wram, 0x00a0),
                wram[0x008a],
                read_le_u16(&wram, 0x22),
                read_le_u16(&wram, 0x20),
                wram[0xf36d],
                wram[0xf359],
                fnv1a64(&wram)
            );
        }
    }

    let wram = game.wram_image();
    let rgba_summary = last_rgba_hash
        .map(|h| {
            format!(
                " rgba_fnv1a64={h:016x} rgba_stream_fnv1a64={rgba_stream_hash:016x} rendered_frames={rendered_frames}"
            )
        })
        .unwrap_or_default();
    println!(
        "standalone smoke completed frames={frames} main_module={:#04x} ram_fnv1a64={:016x} sram_fnv1a64={:016x} audio_fnv1a64={audio_hash:016x} ppu_fnv1a64={last_ppu_hash:016x} ppu_stream_fnv1a64={ppu_stream_hash:016x}{rgba_summary}",
        wram[0x10],
        fnv1a64(&wram),
        fnv1a64(&game.sram)
    );
}

fn run_sram_smoke() {
    if env::var_os("ZELDA3_SAVE_DIR").is_none() {
        eprintln!("--sram-smoke requires ZELDA3_SAVE_DIR so it cannot touch a real user save");
        process::exit(2);
    }

    let mut writer = ZeldaState::new();
    writer.sram[..8].copy_from_slice(b"Z3SRAMOK");
    writer.zelda_write_sram();

    let mut reader = ZeldaState::new();
    reader.zelda_read_sram();
    if &reader.sram[..8] != b"Z3SRAMOK" {
        eprintln!("sram smoke failed: read-back bytes did not match");
        process::exit(1);
    }

    println!("sram smoke completed");
}


fn write_asset_gpu_missing_report_or_exit(
    path: &Path,
    command: &str,
    frame: u32,
    input: u16,
    error: &str,
) {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        if let Err(e) = fs::create_dir_all(parent) {
            eprintln!(
                "failed to create missing-assets output directory {}: {e}",
                parent.display()
            );
            process::exit(2);
        }
    }
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap_or_else(|e| {
            eprintln!(
                "failed to open missing-assets output {}: {e}",
                path.display()
            );
            process::exit(2);
        });
    let record = serde_json::json!({
        "command": command,
        "frame": frame,
        "input": format!("0x{input:04x}"),
        "error": error,
    });
    writeln!(file, "{record}").unwrap_or_else(|e| {
        eprintln!(
            "failed to write missing-assets output {}: {e}",
            path.display()
        );
        process::exit(2);
    });
}



// Trailer appended after the C-style state-recorder checkpoint to make resume
// byte-identical to a from-scratch run. The state-recorder save only round-trips
// the audio *sequencer variables* (lossily, resetting timer_cycles + the APU
// queue) and re-derives the rest, so the first resumed frame's audio diverges.
// This trailer carries the exact live audio runtime state.
const AUDIO_TRAILER_MAGIC: [u8; 8] = *b"Z3FAITH3";

fn read_trailer_blob<R: std::io::Read>(file: &mut R) -> std::io::Result<Vec<u8>> {
    let mut len_bytes = [0u8; 8];
    file.read_exact(&mut len_bytes)?;
    let len = u64::from_le_bytes(len_bytes) as usize;
    let mut buf = vec![0u8; len];
    file.read_exact(&mut buf)?;
    Ok(buf)
}


fn read_optional_trailer_blob<R: std::io::Read>(file: &mut R) -> std::io::Result<Option<Vec<u8>>> {
    match read_trailer_blob(file) {
        Ok(blob) => Ok(Some(blob)),
        Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => Ok(None),
        Err(e) => Err(e),
    }
}

pub(crate) fn load_replay_save_checkpoint(
    game: &mut ZeldaState,
    path: &Path,
) -> std::io::Result<()> {
    use std::io::Read;
    let mut file = fs::File::open(path)?;
    let mut state_recorder = std::mem::take(&mut game.state_recorder);
    game.state_recorder_load(&mut state_recorder, &mut file, false);
    game.state_recorder = state_recorder;
    // Optional faithfulness trailer (older checkpoints won't have it):
    //   [audio snapshot blob][SAVELOAD_HDMA scratch blob]
    let mut magic = [0u8; 8];
    if file.read_exact(&mut magic).is_ok() && magic == AUDIO_TRAILER_MAGIC {
        let audio = read_trailer_blob(&mut file)?;
        if let Err(e) = game.zelda_audio_restore_from_bytes(&audio) {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, e));
        }
        // Restore the live spotlight HDMA dynamic table + re-sync the native model,
        // overriding the lossy reconstruction done inside state_recorder_load.
        let hdma_dyn = read_trailer_blob(&mut file)?;
        game.restore_hdma_dynamic_table_bytes(&hdma_dyn);
        // Restore the pristine SAVELOAD scratch (0x1b00 + 0x654) for WRAM fidelity.
        let hdma_scratch = read_trailer_blob(&mut file)?;
        game.restore_saveload_hdma_scratch_bytes(&hdma_scratch);
        if let Some(bg3_vwf_glyph_runs) = read_optional_trailer_blob(&mut file)? {
            let runs: Vec<zelda3::Bg3VwfGlyphRun> = bincode::deserialize(&bg3_vwf_glyph_runs)
                .map_err(|e| {
                    std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        format!("invalid BG3 VWF glyph-run checkpoint trailer: {e}"),
                    )
                })?;
            game.restore_bg3_vwf_glyph_runs(runs);
        }
        // Optional provenance-mirror trailer (newest checkpoints only): restore the
        // palette mirror exactly as-derived — true source tags, no live-CGRAM read at
        // the boundary — overwriting the shadow reconstitution done in state_recorder_load.
        // Absent (older checkpoints) leaves the reconstituted mirror in place.
        if let Some(mirror_bytes) = read_optional_trailer_blob(&mut file)? {
            game.restore_palette_mirror_from_bytes(&mirror_bytes)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        }
    }
    Ok(())
}




#[derive(Serialize, Deserialize)]
struct PlayCrashCheckpoint {
    magic: [u8; 8],
    host_frame: u32,
    input: u16,
    run_what: u8,
    game: ZeldaState,
}

#[derive(Clone, Debug)]
pub(crate) struct CapturedPanic {
    message: String,
    location: String,
    backtrace: String,
}

pub(crate) fn install_crash_panic_hook() -> Arc<Mutex<Option<CapturedPanic>>> {
    let last_panic = Arc::new(Mutex::new(None));
    let hook_slot = last_panic.clone();
    let default_hook = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        let captured = capture_panic_info(info);
        if let Ok(mut slot) = hook_slot.lock() {
            *slot = Some(captured);
        }
        default_hook(info);
    }));
    last_panic
}

fn capture_panic_info(info: &PanicHookInfo<'_>) -> CapturedPanic {
    CapturedPanic {
        message: panic_message_from_payload(info.payload()),
        location: info
            .location()
            .map(|location| {
                format!(
                    "{}:{}:{}",
                    location.file(),
                    location.line(),
                    location.column()
                )
            })
            .unwrap_or_else(|| "unknown".to_string()),
        backtrace: Backtrace::force_capture().to_string(),
    }
}

pub(crate) fn captured_panic_from(
    last_panic: Arc<Mutex<Option<CapturedPanic>>>,
    payload: Box<dyn std::any::Any + Send>,
) -> CapturedPanic {
    if let Ok(mut slot) = last_panic.lock() {
        if let Some(captured) = slot.take() {
            return captured;
        }
    }
    CapturedPanic {
        message: panic_message_from_payload(payload.as_ref()),
        location: "unknown".to_string(),
        backtrace: Backtrace::force_capture().to_string(),
    }
}

fn panic_message_from_payload(payload: &(dyn std::any::Any + Send)) -> String {
    if let Some(message) = payload.downcast_ref::<&str>() {
        (*message).to_string()
    } else if let Some(message) = payload.downcast_ref::<String>() {
        message.clone()
    } else {
        "<non-string panic payload>".to_string()
    }
}

pub(crate) fn write_play_crash_report(
    game: &ZeldaState,
    pre_frame_game: Option<&ZeldaState>,
    host_frame: u32,
    input: u16,
    run_what: u8,
    crash_stage: &str,
    panic_info: Option<&CapturedPanic>,
) -> PathBuf {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    let stem = format!("zelda3-rs-crash-{}-{seconds}", process::id());
    let report_path = env::temp_dir().join(format!("{stem}.txt"));
    let state_path = env::temp_dir().join(format!("{stem}.z3play"));
    // Without a snapshot, the state may be partially advanced by the failed
    // frame. It is useful diagnostics, but must never be offered for replay.
    let game = pre_frame_game.unwrap_or(game);
    let (diagnostic_state, checkpoint_state, checkpoint_path) = if pre_frame_game.is_some() {
        (
            "before_crashing_frame",
            "before_crashing_frame",
            state_path.display().to_string(),
        )
    } else {
        ("after_panic", "unavailable", "disabled".to_string())
    };
    let ram = game.wram_image();
    let trace = TraceState::from_ram(&ram, input, run_what);
    let panic_message = panic_info
        .map(|info| info.message.as_str())
        .unwrap_or("unknown");
    let panic_location = panic_info
        .map(|info| info.location.as_str())
        .unwrap_or("unknown");
    let backtrace = panic_info.map(|info| info.backtrace.as_str()).unwrap_or("");
    let report = format!(
        "zelda3-rs playable crash\n\
         host_frame={host_frame}\n\
         crash_stage={crash_stage}\n\
         diagnostic_state={diagnostic_state}\n\
         checkpoint_state={checkpoint_state}\n\
         panic={panic_message}\n\
         panic_location={panic_location}\n\
         frame_ctr_dbg={}\n\
         ram_fnv1a64={:016x}\n\
         sram_fnv1a64={:016x}\n\
         ppu_mode={}\n\
         ppu_screen={:02x}/{:02x}\n\
         forced_blank={}\n\
         brightness={}\n\
         trace={trace}\n\
         link_dma={}\n\
         checkpoint={}\n",
        game.frame_ctr_dbg,
        fnv1a64(&ram),
        fnv1a64(&game.sram),
        game.ppu.bg_mode(),
        game.ppu.screen_enabled[0],
        game.ppu.screen_enabled[1],
        game.ppu.forced_blank,
        game.ppu.brightness,
        format_link_dma_trace(&ram),
        checkpoint_path,
    );
    let report = if backtrace.is_empty() {
        report
    } else {
        format!("{report}backtrace:\n{backtrace}\n")
    };
    if let Err(e) = fs::write(&report_path, report) {
        eprintln!(
            "failed to write crash report {}: {e}",
            report_path.display()
        );
    }
    if let Some(info) = panic_info {
        eprintln!("zelda3-rs panic: {}", info.message);
        eprintln!("zelda3-rs panic location: {}", info.location);
    }
    eprintln!("zelda3-rs crash report: {}", report_path.display());
    let Some(game) = pre_frame_game else {
        eprintln!("include the report text when reporting the crash");
        eprintln!("to capture a replay checkpoint, launch with ZELDA3_DEBUG_CRASH_SNAPSHOT=1 (requires parity-debug)");
        return report_path;
    };
    let checkpoint = PlayCrashCheckpoint {
        magic: *PLAY_CRASH_CHECKPOINT_MAGIC,
        host_frame,
        input,
        run_what,
        game: game.clone(),
    };
    match bincode::serialize(&checkpoint) {
        Ok(bytes) => {
            if let Err(e) = fs::write(&state_path, bytes) {
                eprintln!(
                    "failed to write crash checkpoint {}: {e}",
                    state_path.display()
                );
            }
        }
        Err(e) => eprintln!(
            "failed to encode crash checkpoint {}: {e}",
            state_path.display()
        ),
    }
    eprintln!("zelda3-rs crash checkpoint: {}", state_path.display());
    eprintln!(
        "replay with: cargo run -p zelda3-bin -- --replay-crash <rom.sfc> {}",
        state_path.display()
    );
    eprintln!("include the report text and checkpoint path when reporting the crash");
    report_path
}

pub(crate) fn load_play_state(rom_path: &str) -> ZeldaState {
    if rom_path == "-" {
        let mut game = load_romless_play_state();
        if env::var_os("ZELDA3_SMOKE_KEEP_SRAM").is_none() {
            game.sram.fill(0);
        }
        return game;
    }
    load_game_state(rom_path)
}

/// Load the playable native game state from the embedded extracted asset pack.
pub(crate) fn load_romless_play_state() -> ZeldaState {
    let mut game = ZeldaState::new();
    apply_startup_audio_phase_override(&mut game);
    if let Err(e) = game.set_assets(EMBEDDED_ASSETS) {
        eprintln!("fatal: failed to load embedded extracted asset pack: {e}");
        process::exit(1);
    }
    configure_game_runtime_defaults(&mut game);
    game.zelda_read_sram();
    game
}

pub(crate) fn load_embedded_play_state() -> ZeldaState {
    load_romless_play_state()
}

pub(crate) fn load_translated_replay_state(rom_path: &str) -> ZeldaState {
    load_game_state(rom_path)
}

pub(crate) fn load_embedded_asset_replay_state(rom_path: &str) -> Result<ZeldaState, String> {
    let rom = fs::read(rom_path).map_err(|e| format!("failed to read {rom_path}: {e}"))?;

    let mut game = ZeldaState::new();
    game.set_rom(&rom);
    game.set_assets(EMBEDDED_ASSETS)
        .map_err(|e| format!("failed to load embedded zelda3_assets.dat: {e}"))?;
    configure_game_runtime_defaults(&mut game);
    game.zelda_read_sram();
    Ok(game)
}

fn load_game_state(rom_path: &str) -> ZeldaState {
    let rom = match fs::read(rom_path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("failed to read {rom_path}: {e}");
            process::exit(1);
        }
    };
    let asset_path = match find_asset_pack(rom_path) {
        Some(path) => path,
        None => {
            eprintln!(
                "failed to find zelda3_assets.dat next to the ROM or in the current directory"
            );
            process::exit(1);
        }
    };
    let assets = match fs::read(&asset_path) {
        Ok(data) => data,
        Err(e) => {
            eprintln!("failed to read {}: {e}", asset_path.display());
            process::exit(1);
        }
    };

    let mut game = ZeldaState::new();
    apply_startup_audio_phase_override(&mut game);
    game.set_rom(&rom);
    if let Err(e) = game.set_assets(&assets) {
        eprintln!("failed to load {}: {e}", asset_path.display());
        process::exit(1);
    }
    configure_game_runtime_defaults(&mut game);
    game.zelda_read_sram();
    game
}

fn configure_game_runtime_defaults(game: &mut ZeldaState) {
    let cfg = parse_config_file_context(None).config;
    game.ppu.extra_left_right =
        (cfg.extended_aspect_ratio as usize).min(PPU_EXTRA_LEFT_RIGHT) as u8;
    let mut audio_freq = cfg.audio_freq as u32;
    if !(11025..=48000).contains(&audio_freq) {
        audio_freq = 44100;
    }
    game.zelda_configure_audio(
        audio_freq,
        cfg.msuvolume,
        cfg.resume_msu,
        cfg.msu_path.clone(),
    );
    game.zelda_enable_msu(cfg.enable_msu);
    game.zelda_set_language(cfg.language.as_deref());
}

pub(crate) fn load_play_or_checkpoint(
    rom_path: &str,
    load_state: Option<&Path>,
) -> (ZeldaState, u32) {
    if let Some(path) = load_state {
        if let Ok(checkpoint) = load_play_crash_checkpoint(path) {
            let game = checkpoint.game;
            return (game, checkpoint.host_frame);
        }
        // Fall back to the replay-save state_recorder checkpoint format
        // (written by --replay-save --save-state and the replay-bisect cache).
        // These are a different on-disk format than the bincode play-crash
        // checkpoint above, so accept them here too for parity probes.
        let mut game = load_play_state(rom_path);
        match load_replay_save_checkpoint(&mut game, path) {
            Ok(()) => {
                let frame = game.state_recorder.replay_frame_counter;
                return (game, frame);
            }
            Err(state_recorder_err) => {
                eprintln!(
                    "failed to load checkpoint {} (not a play-crash or replay-save checkpoint): {state_recorder_err}",
                    path.display()
                );
                process::exit(1);
            }
        }
    }
    (load_play_state(rom_path), 0)
}

fn apply_startup_audio_phase_override(game: &mut ZeldaState) {
    let sfx_timer = env::var("ZELDA3_STARTUP_SFX_TIMER")
        .ok()
        .and_then(|value| value.parse::<u8>().ok());
    let timer_cycles = env::var("ZELDA3_STARTUP_TIMER_CYCLES")
        .ok()
        .and_then(|value| value.parse::<u8>().ok());
    if sfx_timer.is_some() || timer_cycles.is_some() {
        game.zelda_set_spc_startup_phase(sfx_timer.unwrap_or(72), timer_cycles.unwrap_or(0));
    }
}

fn run_replay_crash(args: &[String]) {
    let rom_path = match args.first() {
        Some(p) => p,
        None => {
            eprintln!("usage: zelda3 --replay-crash <path-to-rom.sfc> <crash.z3play> [frames]");
            process::exit(2);
        }
    };
    let crash_path = match args.get(1) {
        Some(p) => Path::new(p),
        None => {
            eprintln!("usage: zelda3 --replay-crash <path-to-rom.sfc> <crash.z3play> [frames]");
            process::exit(2);
        }
    };
    let frames: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(1);
    let checkpoint = match load_play_crash_checkpoint(crash_path) {
        Ok(checkpoint) => checkpoint,
        Err(e) => {
            eprintln!(
                "failed to load crash checkpoint {}: {e}",
                crash_path.display()
            );
            process::exit(1);
        }
    };
    let _ = load_play_state(rom_path);
    let last_panic = install_crash_panic_hook();
    let mut game = checkpoint.game;
    let gpu_readback = match ModernAssetGpuReadbackRenderer::load_from_env() {
        Ok(readback) => readback,
        Err(e) => {
            eprintln!("failed to initialize replay-crash asset GPU renderer: {e}");
            process::exit(1);
        }
    };
    let visible_ppu = game.with_display_snapshot(|display| format_render_ppu_summary(display));
    eprintln!(
        "replaying crash checkpoint {} from host_frame {}; trace={}; live_ppu={}; visible_ppu={}",
        crash_path.display(),
        checkpoint.host_frame,
        TraceState::from_ram(&game.wram_image(), checkpoint.input, checkpoint.run_what),
        format_render_ppu_summary(&game),
        visible_ppu,
    );
    for local_frame in 0..frames {
        let input = if local_frame == 0 {
            checkpoint.input
        } else {
            0
        };
        let run_what = if local_frame == 0 {
            checkpoint.run_what
        } else {
            game.crash_replay_thread()
        };
        let host_frame = checkpoint.host_frame.wrapping_add(local_frame);
        let pre_frame_game = game.clone();
        let result = panic::catch_unwind(AssertUnwindSafe(|| -> Result<(), String> {
            game.run_frame_internal(input, run_what);
            game.zelda_push_apu_state();
            gpu_readback.render_game_rgba(&mut game).map(|_| ())
        }));
        match result {
            Ok(Ok(())) => {}
            Ok(Err(e)) => {
                eprintln!("failed to replay crash frame via asset GPU renderer: {e}");
                process::exit(1);
            }
            Err(payload) => {
                let panic_info = captured_panic_from(last_panic.clone(), payload);
                write_play_crash_report(
                    &game,
                    Some(&pre_frame_game),
                    host_frame,
                    input,
                    run_what,
                    "replay_asset_gpu_frame",
                    Some(&panic_info),
                );
                process::exit(101);
            }
        }
    }
    println!(
        "replay completed {frames} frame(s) from host_frame {}; ram_fnv1a64={:016x}",
        checkpoint.host_frame,
        fnv1a64(&game.wram_image())
    );
}



pub(crate) fn read_file_or_exit(path: &Path, label: &str) -> Vec<u8> {
    match fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) => {
            eprintln!("failed to read {label} {}: {e}", path.display());
            process::exit(1);
        }
    }
}

pub(crate) fn apply_sram_to_game_or_exit(game: &mut ZeldaState, path: &Path, sram: &[u8]) {
    let expected = game.sram.len();
    if sram.len() < expected {
        eprintln!(
            "failed to load SRAM {}: expected at least {} bytes, got {}",
            path.display(),
            expected,
            sram.len()
        );
        process::exit(1);
    }
    game.sram.copy_from_slice(&sram[..expected]);
}









fn format_link_dma_trace(ram: &[u8]) -> String {
    let dma_graphics = u16::from_le_bytes([ram[0x100], ram[0x101]]);
    let dma_var1 = u16::from_le_bytes([ram[0x102], ram[0x103]]);
    let dma_var2 = u16::from_le_bytes([ram[0x104], ram[0x105]]);
    let dma_var3 = ram[0x107];
    let dma_var4 = ram[0x108];
    let dma_var5 = ram[0x109];
    format!(
        "raw=[graphics=${dma_graphics:04X},var1=${dma_var1:04X},var2=${dma_var2:04X},var3=${dma_var3:02X},var4=${dma_var4:02X},var5=${dma_var5:02X}] \
         index=[graphics={},var1={},var2={},var3={},var4={},var5={},var5_group={}] \
         table_lens=[sources3=27,sources4=8,sources5=3,sources6=128,sources7=16]",
        dma_graphics >> 1,
        dma_var1 >> 1,
        dma_var2 >> 1,
        dma_var3 >> 1,
        dma_var4 >> 1,
        dma_var5,
        dma_var5 >> 3
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct TraceState {
    input: u16,
    run_what: u8,
    main: u8,
    sub: u8,
    subsub: u8,
    joy_h: u8,
    joy_l: u8,
    filtered_h: u8,
    filtered_l: u8,
    inidisp: u8,
    music_control: u8,
    sound_effect_ambient: u8,
    sound_effect_1: u8,
    sound_effect_2: u8,
    music_unk1: u8,
    sound_effect_ambient_last: u8,
    queued_music_control: u8,
    last_music_control: u8,
    attract_state: u8,
    attract_sequence: u8,
    dungeon_room: u16,
    dung_load_ptr: u16,
    dung_line_ptr: u16,
    dung_layout: u16,
    messaging_module: u8,
    text_render_state: u8,
    menu_state: u8,
    bg3_v_scroll_copy2: u16,
    nmi_subroutine_index: u8,
    nmi_load_target_address: u16,
    nmi_core_update_disable: u8,
    animated_link_tile_dma_source: u16,
    link_tile_animation_countdown: u16,
    vram_upload_tilemap_hash: u64,
    dialogue_read_pos: u16,
    text_wait2: u8,
    text_byte: u8,
    select_r16: u8,
    select_var3: u8,
    select_var4: u8,
    select_var5: u8,
    select_var7: u8,
    select_var8: u16,
    select_var9: u8,
    select_var10: u8,
    select_var11: u8,
    link_x: u16,
    link_y: u16,
    link_z: u16,
    link_y_vel: u8,
    link_x_vel: u8,
    link_direction: u8,
    link_direction_last: u8,
    link_direction_facing: u8,
    link_subpixel_z: u8,
    link_vel_z: u8,
    link_handler: u8,
    link_aux: u8,
    link_incapacitated_timer: u8,
    link_state_bits: u8,
    tile_action: u8,
    a_button_bits: u8,
    button_b_frames: u8,
    button_mask_b_y: u8,
    link_ability_flags: u8,
    lift_x1: u8,
    lift_x2: u8,
    sprite_pickup: u8,
    sprite_pickup_cached: u8,
    ancilla_pickup: u8,
    hand_item: u8,
    position_mode: u8,
    picking_throw_state: u8,
    player_timer: u8,
    r12: u16,
    r14: u16,
    tile_read: u16,
    tile_chest: u16,
    tile_misc: u16,
    tile_var1: u16,
    tile_diag: u16,
    moving_against_diag: u8,
    moving_deadlocked: u8,
    dir_mask_a: u8,
    dir_mask_b: u8,
    ortho_dirs: u8,
    tile_below: u8,
    standing_in_doorway: u8,
    safe_y: u16,
    safe_x: u16,
    bg2_x: u16,
    bg2_y: u16,
    sort_sprites: u8,
    sort_oam: u16,
    oam_cur: u16,
    oam_ext: u16,
    link_pose: u8,
    link_dma: [u8; 6],
    oam0: [u8; 16],
    sprite_types: [u8; 16],
    sprite_states: [u8; 16],
    sprite_oam_flags: [u8; 16],
    sprite_graphics: [u8; 16],
    uncle_ai: u8,
    uncle_d: u8,
    uncle_graphics: u8,
    uncle_x: u16,
    uncle_y: u16,
    sprite0_type: u8,
    sprite0_state: u8,
    sprite0_room: u8,
    sprite0_flags: u8,
    sprite0_flags2: u8,
    sprite0_flags3: u8,
    sprite0_flags4: u8,
    sprite0_flags5: u8,
    sprite0_defl: u8,
    sprite0_health: u8,
    sprite0_oam_flags: u8,
    sprite0_ai: u8,
    sprite0_d: u8,
    sprite0_graphics: u8,
    sprite0_x: u16,
    sprite0_y: u16,
}

impl TraceState {
    fn from_ram(ram: &[u8], input: u16, run_what: u8) -> Self {
        Self {
            input,
            run_what,
            main: ram[0x10],
            sub: ram[0x11],
            subsub: ram[0xb0],
            joy_h: ram[0xf0],
            joy_l: ram[0xf2],
            filtered_h: ram[0xf4],
            filtered_l: ram[0xf6],
            inidisp: ram[0x13],
            music_control: ram[0x12c],
            sound_effect_ambient: ram[0x12d],
            sound_effect_1: ram[0x12e],
            sound_effect_2: ram[0x12f],
            music_unk1: ram[0x130],
            sound_effect_ambient_last: ram[0x131],
            queued_music_control: ram[0x132],
            last_music_control: ram[0x133],
            attract_state: ram[0x22],
            attract_sequence: ram[0x23],
            dungeon_room: u16::from_le_bytes([ram[0xa0], ram[0xa1]]),
            dung_load_ptr: u16::from_le_bytes([ram[0xba], ram[0xbb]]),
            dung_line_ptr: u16::from_le_bytes([ram[0xbf], ram[0xc0]]),
            dung_layout: u16::from_le_bytes([ram[0x40e], ram[0x40f]]),
            messaging_module: ram[0x1cd8],
            text_render_state: ram[0x1cd4],
            menu_state: ram[0x0200],
            bg3_v_scroll_copy2: u16::from_le_bytes([ram[0x00ea], ram[0x00eb]]),
            nmi_subroutine_index: ram[0x0017],
            nmi_load_target_address: u16::from_le_bytes([ram[0x0116], ram[0x0117]]),
            // Exact state consumed by the decomp's NMI_DoUpdates animated
            // Link-tile upload at VRAM word 0x40b0.
            nmi_core_update_disable: ram[0x0710],
            animated_link_tile_dma_source: u16::from_le_bytes([ram[0x0ae0], ram[0x0ae1]]),
            link_tile_animation_countdown: u16::from_le_bytes([ram[0xc013], ram[0xc014]]),
            vram_upload_tilemap_hash: fnv1a64(&ram[0x1000..0x1800]),
            dialogue_read_pos: u16::from_le_bytes([ram[0x1cd9], ram[0x1cda]]),
            text_wait2: ram[0x1ce9],
            text_byte: {
                let pos = u16::from_le_bytes([ram[0x1cd9], ram[0x1cda]]) as usize;
                ram.get(0x11200 + pos).copied().unwrap_or(0)
            },
            select_r16: ram[0xc8],
            select_var3: ram[0x0b10],
            select_var4: ram[0x0b12],
            select_var5: ram[0x0b15],
            select_var7: ram[0x0b11],
            select_var8: u16::from_le_bytes([ram[0x630], ram[0x631]]),
            select_var9: ram[0x0b13],
            select_var10: ram[0x0b16],
            select_var11: ram[0x0b14],
            link_x: u16::from_le_bytes([ram[0x22], ram[0x23]]),
            link_y: u16::from_le_bytes([ram[0x20], ram[0x21]]),
            link_z: u16::from_le_bytes([ram[0x24], ram[0x25]]),
            link_y_vel: ram[0x30],
            link_x_vel: ram[0x31],
            link_direction: ram[0x67],
            link_direction_last: ram[0x26],
            link_direction_facing: ram[0x2f],
            link_subpixel_z: ram[0x2c],
            link_vel_z: ram[0x29],
            link_handler: ram[0x5d],
            link_aux: ram[0x4d],
            link_incapacitated_timer: ram[0x46],
            link_state_bits: ram[0x308],
            tile_action: ram[0x36c],
            a_button_bits: ram[0x3b],
            button_b_frames: ram[0x3c],
            button_mask_b_y: ram[0x3a],
            link_ability_flags: ram[0xf379],
            lift_x1: ram[0x368],
            lift_x2: ram[0x36a],
            sprite_pickup: ram[0x314],
            sprite_pickup_cached: ram[0x2f4],
            ancilla_pickup: ram[0x2ec],
            hand_item: ram[0x301],
            position_mode: ram[0x37a],
            picking_throw_state: ram[0x309],
            player_timer: ram[0x300],
            r12: u16::from_le_bytes([ram[0x0c], ram[0x0d]]),
            r14: u16::from_le_bytes([ram[0x0e], ram[0x0f]]),
            tile_read: u16::from_le_bytes([ram[0x366], ram[0x367]]),
            tile_chest: u16::from_le_bytes([ram[0x2e5], ram[0x2e6]]),
            tile_misc: u16::from_le_bytes([ram[0x2f6], ram[0x2f7]]),
            tile_var1: u16::from_le_bytes([ram[0x62], ram[0x63]]),
            tile_diag: u16::from_le_bytes([ram[0x6e], ram[0x6f]]),
            moving_against_diag: ram[0x6b],
            moving_deadlocked: ram[0x6d],
            dir_mask_a: ram[0x42],
            dir_mask_b: ram[0x43],
            ortho_dirs: ram[0x6a],
            tile_below: ram[0x0fa5],
            standing_in_doorway: ram[0x6c],
            safe_y: u16::from_le_bytes([ram[0x3e], ram[0x40]]),
            safe_x: u16::from_le_bytes([ram[0x3f], ram[0x41]]),
            bg2_x: u16::from_le_bytes([ram[0xe2], ram[0xe3]]),
            bg2_y: u16::from_le_bytes([ram[0xe8], ram[0xe9]]),
            sort_sprites: ram[0x294],
            sort_oam: u16::from_le_bytes([ram[0x352], ram[0x353]]),
            oam_cur: u16::from_le_bytes([ram[0x90], ram[0x91]]),
            oam_ext: u16::from_le_bytes([ram[0x92], ram[0x93]]),
            link_pose: ram[0x37d],
            link_dma: [
                ram[0x100], ram[0x102], ram[0x104], ram[0x107], ram[0x108], ram[0x109],
            ],
            oam0: ram[0x800..0x810].try_into().unwrap(),
            sprite_types: ram[0x0e20..0x0e30].try_into().unwrap(),
            sprite_states: ram[0x0dd0..0x0de0].try_into().unwrap(),
            sprite_oam_flags: ram[0x0f50..0x0f60].try_into().unwrap(),
            sprite_graphics: ram[0x0dc0..0x0dd0].try_into().unwrap(),
            uncle_ai: ram[0xd80],
            uncle_d: ram[0xde0],
            uncle_graphics: ram[0xdc0],
            uncle_x: u16::from_le_bytes([ram[0xd10], ram[0xd30]]),
            uncle_y: u16::from_le_bytes([ram[0xd00], ram[0xd20]]),
            sprite0_type: ram[0x0e20],
            sprite0_state: ram[0x0dd0],
            sprite0_room: ram[0x0c9a],
            sprite0_flags: ram[0x0b6b],
            sprite0_flags2: ram[0x0e40],
            sprite0_flags3: ram[0x0e60],
            sprite0_flags4: ram[0x0f60],
            sprite0_flags5: ram[0x0be0],
            sprite0_defl: ram[0x0caa],
            sprite0_health: ram[0x0e50],
            sprite0_oam_flags: ram[0x0f50],
            sprite0_ai: ram[0x0d80],
            sprite0_d: ram[0x0de0],
            sprite0_graphics: ram[0x0dc0],
            sprite0_x: u16::from_le_bytes([ram[0x0d10], ram[0x0d30]]),
            sprite0_y: u16::from_le_bytes([ram[0x0d00], ram[0x0d20]]),
        }
    }
}

impl std::fmt::Display for TraceState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "input=${:04X} run={} main={} sub={} subsub={} joyH=${:02X} joyL=${:02X} filtH=${:02X} filtL=${:02X} inidisp=${:02X} music=ctrl:{:02X}/amb:{:02X}/sfx:{:02X},{:02X}/unk:{:02X}/amb_last:{:02X}/queued:{:02X}/last:{:02X} attract_state={} attract_sequence={} room=${:04X} load_ptr=${:04X} line_ptr=${:04X} layout=${:04X} msg={} text_state={} menu=(state={} bg3v=${:04X} nmi={:02X} target=${:04X} core_disable={:02X} link_tile=(src=${:04X} countdown=${:04X}) upload={:016X}) read_pos=${:04X} wait2={} text_byte=${:02X} select=(r16={} grid_col={} name_col={} row={} scroll=${:04X} y={} v9={} v10={} v11={}) link=(${:04X},{:04X},z={:04X}/vel={:02X},{:02X}/dir={:02X}/last={:02X}/face={:02X}/sub={:02X}/vz={:02X}/h={}/aux={}/timer={}/state={:02X}) action=(tile={}/abit={:02X}/bframes={}/bmask={:02X}/ability={:02X}/lift={},{} pickup=s{:02X}/c{:02X}/a{:02X}/hand={:02X}/pos={:02X}/throw={:02X}/ptimer={}) coll=(r12={:04X}/r14={:04X}/read={:04X}/chest={:04X}/misc={:04X}/var1={:04X}/diag={:04X}/mad={:02X}/dead={:02X}/mask={:02X},{:02X}/orth={}/tile={:02X}/door={}/safe={:04X},{:04X}) bg2=({:04X},{:04X}) pose={} sort={} sort_oam=${:04X} oam=(${:04X},${:04X}) dma=[{:02X},{:02X},{:02X},{:02X},{:02X},{:02X}] oam0={:02X?} spr_t={:02X?} spr_st={:02X?} spr_oam={:02X?} spr_gfx={:02X?} uncle=(ai={} d={} gfx={} xy={:04X},{:04X}) sprite0=(type={:02X} st={:02X} room={:02X} flags={:02X}/{:02X}/{:02X}/{:02X}/{:02X} defl={:02X} hp={:02X} oam={:02X} ai={:02X} d={:02X} gfx={:02X} xy={:04X},{:04X})",
            self.input,
            self.run_what,
            self.main,
            self.sub,
            self.subsub,
            self.joy_h,
            self.joy_l,
            self.filtered_h,
            self.filtered_l,
            self.inidisp,
            self.music_control,
            self.sound_effect_ambient,
            self.sound_effect_1,
            self.sound_effect_2,
            self.music_unk1,
            self.sound_effect_ambient_last,
            self.queued_music_control,
            self.last_music_control,
            self.attract_state,
            self.attract_sequence,
            self.dungeon_room,
            self.dung_load_ptr,
            self.dung_line_ptr,
            self.dung_layout,
            self.messaging_module,
            self.text_render_state,
            self.menu_state,
            self.bg3_v_scroll_copy2,
            self.nmi_subroutine_index,
            self.nmi_load_target_address,
            self.nmi_core_update_disable,
            self.animated_link_tile_dma_source,
            self.link_tile_animation_countdown,
            self.vram_upload_tilemap_hash,
            self.dialogue_read_pos,
            self.text_wait2,
            self.text_byte,
            self.select_r16,
            self.select_var3,
            self.select_var4,
            self.select_var5,
            self.select_var8,
            self.select_var7,
            self.select_var9,
            self.select_var10,
            self.select_var11,
            self.link_x,
            self.link_y,
            self.link_z,
            self.link_y_vel,
            self.link_x_vel,
            self.link_direction,
            self.link_direction_last,
            self.link_direction_facing,
            self.link_subpixel_z,
            self.link_vel_z,
            self.link_handler,
            self.link_aux,
            self.link_incapacitated_timer,
            self.link_state_bits,
            self.tile_action,
            self.a_button_bits,
            self.button_b_frames,
            self.button_mask_b_y,
            self.link_ability_flags,
            self.lift_x1,
            self.lift_x2,
            self.sprite_pickup,
            self.sprite_pickup_cached,
            self.ancilla_pickup,
            self.hand_item,
            self.position_mode,
            self.picking_throw_state,
            self.player_timer,
            self.r12,
            self.r14,
            self.tile_read,
            self.tile_chest,
            self.tile_misc,
            self.tile_var1,
            self.tile_diag,
            self.moving_against_diag,
            self.moving_deadlocked,
            self.dir_mask_a,
            self.dir_mask_b,
            self.ortho_dirs,
            self.tile_below,
            self.standing_in_doorway,
            self.safe_x,
            self.safe_y,
            self.bg2_x,
            self.bg2_y,
            self.link_pose,
            self.sort_sprites,
            self.sort_oam,
            self.oam_cur,
            self.oam_ext,
            self.link_dma[0],
            self.link_dma[1],
            self.link_dma[2],
            self.link_dma[3],
            self.link_dma[4],
            self.link_dma[5],
            self.oam0,
            self.sprite_types,
            self.sprite_states,
            self.sprite_oam_flags,
            self.sprite_graphics,
            self.uncle_ai,
            self.uncle_d,
            self.uncle_graphics,
            self.uncle_x,
            self.uncle_y,
            self.sprite0_type,
            self.sprite0_state,
            self.sprite0_room,
            self.sprite0_flags,
            self.sprite0_flags2,
            self.sprite0_flags3,
            self.sprite0_flags4,
            self.sprite0_flags5,
            self.sprite0_defl,
            self.sprite0_health,
            self.sprite0_oam_flags,
            self.sprite0_ai,
            self.sprite0_d,
            self.sprite0_graphics,
            self.sprite0_x,
            self.sprite0_y
        )
    }
}

fn fnv1a64(bytes: &[u8]) -> u64 {
    fnv1a64_extend(0xcbf29ce484222325, bytes)
}

fn fnv1a64_extend(mut h: u64, bytes: &[u8]) -> u64 {
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}



fn find_asset_pack(rom_path: &str) -> Option<PathBuf> {
    find_asset_pack_with_override(
        rom_path,
        std::env::var_os("ZELDA3_ASSET_PACK").map(PathBuf::from),
    )
}

fn find_asset_pack_with_override(
    rom_path: &str,
    explicit_asset: Option<PathBuf>,
) -> Option<PathBuf> {
    if explicit_asset.is_some() {
        return explicit_asset;
    }

    let rom_dir_asset = Path::new(rom_path).with_file_name("zelda3_assets.dat");
    if rom_dir_asset.is_file() {
        return Some(rom_dir_asset);
    }

    let cwd_asset = PathBuf::from("zelda3_assets.dat");
    if cwd_asset.is_file() {
        return Some(cwd_asset);
    }

    let repo_asset = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("zelda3_assets.dat");
    repo_asset.is_file().then_some(repo_asset)
}

pub(crate) fn load_play_crash_checkpoint(
    path: &Path,
) -> Result<PlayCrashCheckpoint, Box<dyn std::error::Error>> {
    let bytes = fs::read(path)?;
    if bytes.len() < PLAY_CRASH_CHECKPOINT_MAGIC.len() {
        return Err("not a zelda3-rs playable crash checkpoint".into());
    }
    // bincode 1 encodes the leading `[u8; 8]` field as eight raw bytes with no
    // length prefix, so the layout version is readable before the full decode.
    let magic = &bytes[..PLAY_CRASH_CHECKPOINT_MAGIC.len()];
    if magic != PLAY_CRASH_CHECKPOINT_MAGIC {
        return Err(format!(
            "checkpoint layout {:?} does not match this binary's {:?}; re-create it with the current binary",
            String::from_utf8_lossy(magic),
            String::from_utf8_lossy(PLAY_CRASH_CHECKPOINT_MAGIC)
        )
        .into());
    }
    let checkpoint: PlayCrashCheckpoint = bincode::deserialize(&bytes)?;
    Ok(checkpoint)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires GPU readback and isolated saves, run by verify_fidelity.sh"]
    fn item_menu_scrolls_as_one_layer_after_name_entry() {
        let mut game = load_romless_play_state();
        game.sram.fill(0);
        let script = crate::input_script::InputScript::from_path(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../scripts/inputs/fidelity-hyrule-castle-deep.txt"
        ))
        .unwrap();

        for frame in 0..=8531 {
            game.zelda_run_frame(i32::from(script.input_for_frame(frame)));
            if frame == 2400 {
                // Only the keyboard should scroll horizontally during name entry.
                let lines = game.screen_effects().scanlines;
                assert_eq!((lines[126].bg_h_scroll[2], lines[127].bg_h_scroll[2]), (0, 0x1f0));
            }
            if !(8421..=8530).contains(&frame) {
                continue;
            }
            assert_eq!((game.main_module(), game.submodule()), (0x0e, 1));
            let bg = game.ppu.bg_layer[2];
            for (y, line) in game.screen_effects().scanlines.iter().enumerate() {
                assert_eq!(
                    (line.bg_h_scroll[2], line.bg_v_scroll[2]),
                    (bg.h_scroll, bg.v_scroll),
                    "BG3 split at frame {frame}, row {y}"
                );
            }
            if frame == 8469 {
                assert_eq!(bg.v_scroll, 0u16.wrapping_sub(29 * 8));

                // Both bottom panels must reach the screen, even if the scroll
                // registers are correct but the renderer clips the layer.
                let pixels = crate::gpu_capture::render_live_game_gpu_frame_rgba(&mut game, 256, 224)
                    .expect("read back the open inventory");
                for x in (16..152).chain(176..240) {
                    let offset = (211 * 256 + x) * 4;
                    assert_eq!(&pixels[offset..offset + 4], &[255; 4], "bottom edge at x={x}");
                }
            }
        }
        assert_eq!(game.ppu.bg_layer[2].v_scroll, 0);
    }

    #[test]
    fn checkpoint_rejects_pre_ownership_resource_mirrors() {
        let path = std::env::temp_dir().join(format!(
            "zelda3-pre-ownership-checkpoint-{}", std::process::id()));
        fs::write(&path, b"Z3RSPC22").unwrap();
        let error = match load_play_crash_checkpoint(&path) {
            Ok(_) => panic!("pre-ownership checkpoint was accepted"),
            Err(error) => error.to_string(),
        };
        let _ = fs::remove_file(path);
        assert!(error.contains("re-create it with the current binary"), "{error}");
    }

    #[test]
    fn play_crash_report_only_writes_replay_checkpoint_with_pre_frame_snapshot() {
        let mut game = ZeldaState::new();
        game.frame_ctr_dbg = 41;
        let pre_frame_game = game.clone();
        game.frame_ctr_dbg = 42;
        game.ram[0x20] = 7;
        let panic_info = CapturedPanic {
            message: "test frame panic".to_string(),
            location: "test.rs:1:1".to_string(),
            backtrace: "test backtrace".to_string(),
        };

        for snapshot in [None, Some(&pre_frame_game)] {
            let report_path = write_play_crash_report(
                &game,
                snapshot,
                41,
                0x80,
                1,
                "run_frame",
                Some(&panic_info),
            );
            let state_path = report_path.with_extension("z3play");
            let report = fs::read_to_string(&report_path).unwrap();
            assert!(report.contains("host_frame=41\n"));
            assert!(report.contains("crash_stage=run_frame\n"));
            assert!(report.contains("panic=test frame panic\n"));
            assert!(report.contains("panic_location=test.rs:1:1\n"));
            assert!(report.contains("test backtrace"));
            assert!(report.contains(&format!(
                "trace={}",
                TraceState::from_ram(&snapshot.unwrap_or(&game).wram_image(), 0x80, 1)
            )));
            if snapshot.is_some() {
                assert!(report.contains("checkpoint_state=before_crashing_frame\n"));
                assert!(report.contains("diagnostic_state=before_crashing_frame\n"));
                let checkpoint = load_play_crash_checkpoint(&state_path).unwrap();
                assert_eq!(checkpoint.host_frame, 41);
                assert_eq!(checkpoint.input, 0x80);
                assert_eq!(checkpoint.run_what, 1);
                assert_eq!(checkpoint.game.frame_ctr_dbg, 41);
                assert_eq!(checkpoint.game.wram_image(), pre_frame_game.wram_image());
                fs::remove_file(state_path).unwrap();
            } else {
                assert!(report.contains("diagnostic_state=after_panic\n"));
                assert!(report.contains("checkpoint_state=unavailable\n"));
                assert!(report.contains("checkpoint=disabled\n"));
                assert!(report.contains("frame_ctr_dbg=42\n"));
                assert!(!state_path.exists());
            }
            fs::remove_file(report_path).unwrap();
        }
    }




    #[test]
    fn explicit_asset_pack_wins_over_rom_neighbor_discovery() {
        let explicit = PathBuf::from("current-modern-assets.dat");
        assert_eq!(
            find_asset_pack_with_override("oracle/zelda3.sfc", Some(explicit.clone())),
            Some(explicit)
        );
    }

    fn step_fidelity_frames(game: &mut ZeldaState, frames: u32) -> (u64, u64, u64, i16) {
        let mut audio = vec![0i16; 735 * 2];
        let mut audio_hash: u64 = 0xcbf29ce484222325;
        let mut ppu_stream_hash: u64 = 0xcbf29ce484222325;
        let mut peak_sample: i16 = 0;
        for _ in 0..frames {
            game.zelda_run_frame(0);
            game.zelda_render_audio(&mut audio, 735, 2);
            for &sample in &audio {
                peak_sample = peak_sample.max(sample.saturating_abs());
                audio_hash = fnv1a64_extend(audio_hash, &sample.to_le_bytes());
            }
            game.zelda_discard_unused_audio_frames();
            let display = crate::gpu_capture::capture_gpu_frame_from_game(game);
            let ppu_hash = crate::gpu_capture::capture_identity_fnv1a64(&display);
            ppu_stream_hash = fnv1a64_extend(ppu_stream_hash, &ppu_hash.to_le_bytes());
        }
        let ram_hash = fnv1a64(&game.wram_image());
        (ram_hash, audio_hash, ppu_stream_hash, peak_sample)
    }

    #[test]
    fn ending_credits_multi_scene_fidelity_is_deterministic() {
        let run_once = || {
            let mut game = load_romless_play_state();
            game.sram.fill(0);
            // Warm up 1200 frames so boot init + Title Screen SPC synthesis are active,
            // then run Module 0x1a (Ending Credits overworld + dungeon scene fades).
            let mut warmup_audio = vec![0i16; 735 * 2];
            for _ in 0..1200 {
                game.zelda_run_frame(0);
                game.zelda_render_audio(&mut warmup_audio, 735, 2);
                game.zelda_discard_unused_audio_frames();
            }
            let mut wram = game.wram_image().into_owned();
            wram[0x0010] = 0x1a; // MAIN_MODULE = Ending Credits
            wram[0x0011] = 0x00;
            wram[0x00b0] = 0x00;
            wram[0x001b] = 0x00;
            game.import_wram_image(&wram);

            let (ram_hash, audio_hash, ppu_stream_hash, peak_sample) =
                step_fidelity_frames(&mut game, 1500);
            let end_wram = game.wram_image();
            assert_eq!(end_wram[0x0010], 0x1a);
            assert!(
                end_wram[0x0011] >= 2,
                "Credits must advance through overworld & dungeon scene fades, got sub={:#04x}",
                end_wram[0x0011]
            );
            assert!(peak_sample > 500, "Credits music must render active PCM audio");
            (ram_hash, audio_hash, ppu_stream_hash)
        };

        let first = run_once();
        let second = run_once();
        assert_eq!(first, second, "Ending Credits fidelity hashes must be deterministic");
    }

    #[test]
    fn boss_ganon_and_agahnim_live_combat_fidelity_is_deterministic() {
        let run_boss = |sprite_id: u8, ai_state: u8, delay: u8, room: u16| {
            let mut game = load_romless_play_state();
            game.sram.fill(0);
            for _ in 0..120 {
                game.zelda_run_frame(0);
            }
            let mut wram = game.wram_image().into_owned();
            wram[0x0010] = 0x07; // Dungeon module
            wram[0x0011] = 0x00;
            wram[0x001b] = 0x01; // Indoors
            wram[0x00a0..0x00a2].copy_from_slice(&room.to_le_bytes());
            wram[0x0022..0x0024].copy_from_slice(&0x0078u16.to_le_bytes()); // Link X
            wram[0x0020..0x0022].copy_from_slice(&0x00b0u16.to_le_bytes()); // Link Y
            wram[0xf36c] = 0x50; // Max HP
            wram[0xf36d] = 0x50; // Current HP
            wram[0xf359] = 0x02; // Master Sword
            // Spawn active boss in sprite slot 0:
            wram[0x0dd0] = 0x09; // SPRITE_STATE = active
            wram[0x0e20] = sprite_id; // SPRITE_TYPE
            wram[0x0d10] = 0x78; // SPRITE_X_LO
            wram[0x0d30] = 0x00; // SPRITE_X_HI
            wram[0x0d00] = 0x60; // SPRITE_Y_LO
            wram[0x0d20] = 0x00; // SPRITE_Y_HI
            wram[0x0d80] = ai_state; // SPRITE_AI_STATE
            wram[0x0df0] = delay; // SPRITE_DELAY_MAIN
            wram[0x0e50] = 0xff; // SPRITE_HEALTH
            wram[0x0403] = 0x02; // Ganon lit torches
            game.import_wram_image(&wram);

            let (ram_hash, audio_hash, ppu_stream_hash, _) = step_fidelity_frames(&mut game, 360);
            let after_wram = game.wram_image();
            assert_eq!(after_wram[0x0dd0], 0x09, "boss slot 0 should remain active");
            (ram_hash, audio_hash, ppu_stream_hash)
        };

        let ganon_a = run_boss(0xd6, 1, 80, 0x0000);
        let ganon_b = run_boss(0xd6, 1, 80, 0x0000);
        assert_eq!(ganon_a, ganon_b, "Ganon multi-phase combat must be deterministic");

        let agahnim_a = run_boss(0x7a, 2, 16, 0x0020);
        let agahnim_b = run_boss(0x7a, 2, 16, 0x0020);
        assert_eq!(agahnim_a, agahnim_b, "Agahnim multi-phase combat must be deterministic");
        assert_ne!(ganon_a, agahnim_a);
    }
}
