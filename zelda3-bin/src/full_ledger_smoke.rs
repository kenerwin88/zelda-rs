//! Parallel full-game fidelity verification across all recorded ledger segments.
//!
//! Exercises every segment (`iter-*.bin`) of a full boot-to-credits playthrough
//! concurrently across worker threads, hashing:
//! - Gameplay WRAM (`ram_fnv1a64`) and SRAM (`sram_fnv1a64`)
//! - Every-frame stereo 44.1 kHz PCM music & sound effects (`audio_fnv1a64`)
//! - Video PPU capture identity & CGRAM palette provenance (`ppu_fnv1a64`)
//! - Rendered 256x224 RGBA pixels across Mode 1, Mode 7, sprites, and HDMA (`rgba_fnv1a64`)
//! - Sampled production `wgpu` shader asset rendering (`wgpu_frames`)

#[cfg(feature = "parity-debug")]
#[path = "sprite_catalog.rs"]
mod sprite_catalog;

use std::fs::{self, File};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use crate::gpu_capture::{
    capture_gpu_frame_from_game, capture_identity_fnv1a64, load_cpu_compare_resources,
    render_capture_cpu_rgba, LiveGpuFrameCapture, ModernAssetGpuReadbackRenderer,
};
use crate::{fnv1a64, fnv1a64_extend, load_romless_play_state};
use zelda3::ZeldaState;

const WRAM_BYTES: usize = 0x2_0000;
const VRAM_BYTES: usize = 0x1_0000;
const CGRAM_BYTES: usize = 0x0200;
const OAM_BYTES: usize = 0x0220;
const SRAM_BYTES: usize = 0x2000;
const MIN_SEED_BYTES: usize = WRAM_BYTES + VRAM_BYTES + CGRAM_BYTES + OAM_BYTES + SRAM_BYTES;
const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;

#[derive(Clone, Debug)]
struct LedgerSegment {
    start: usize,
    end: usize,
    seed_path: PathBuf,
}

#[derive(Clone, Copy, Default)]
struct SegmentDigest {
    frames: u64,
    rendered_frames: u64,
    has_active_audio: bool,
    ram_hash: u64,
    sram_hash: u64,
    audio_hash: u64,
    ppu_hash: u64,
    rgba_hash: u64,
}

pub(crate) fn run_smoke_full_ledger(args: &[String]) {
    let usage = "usage: zelda3 --smoke-full-ledger <ledger-dir> [--render-stride <N>] [--threads <N>] [--wgpu-sample-stride <K>] [--segment-stride <S>] [--segment-start <frame>] [--segment-report <new-file>] [--frame-report <new-directory>] [--gpu-report <new-file>] [--continuous] [--sprite-trace <new-directory>]";
    let Some(ledger_arg) = args.first() else {
        eprintln!("{usage}");
        process::exit(2);
    };
    let ledger_dir = PathBuf::from(ledger_arg);
    let mut render_stride: usize = 250;
    let mut threads: usize = std::thread::available_parallelism()
        .map(usize::from)
        .unwrap_or(4)
        .max(1);
    let mut wgpu_sample_stride: usize = 25;
    let mut segment_stride: usize = 1;

    let mut segment_start = None;
    #[cfg(feature = "parity-debug")]
    let mut trace_dir = None;
    let mut continuous = false;
    let mut gpu_report = None;
    let mut frame_dir = None;
    let mut report_path = None;
    let mut i = 1usize;
    while i < args.len() {
        let flag = args[i].as_str();
        if flag == "--continuous" {
            continuous = true;
            i += 1;
            continue;
        }
        let Some(val) = args.get(i + 1) else {
            eprintln!("missing value for {flag}\n{usage}");
            process::exit(2);
        };
        match flag {
            #[cfg(feature = "parity-debug")]
            "--sprite-trace" => trace_dir = Some(Path::new(val)),
            "--gpu-report" => gpu_report = Some(Path::new(val)),
            "--frame-report" => frame_dir = Some(Path::new(val)),
            "--segment-report" => report_path = Some(Path::new(val)),
            "--segment-start" => {
                segment_start = Some(val.parse::<usize>().unwrap_or_else(|_| {
                    eprintln!("invalid segment start: {val}");
                    process::exit(2);
                }));
            }
            "--render-stride" => {
                render_stride = val.parse::<usize>().unwrap_or_else(|_| {
                    eprintln!("invalid --render-stride: {val}");
                    process::exit(2);
                });
                if render_stride == 0 {
                    eprintln!("--render-stride must be >= 1");
                    process::exit(2);
                }
            }
            "--threads" => {
                threads = val
                    .parse::<usize>()
                    .unwrap_or_else(|_| {
                        eprintln!("invalid --threads: {val}");
                        process::exit(2);
                    })
                    .max(1);
            }
            "--wgpu-sample-stride" => {
                wgpu_sample_stride = val.parse::<usize>().unwrap_or_else(|_| {
                    eprintln!("invalid --wgpu-sample-stride: {val}");
                    process::exit(2);
                });
            }
            "--segment-stride" => {
                segment_stride = val
                    .parse::<usize>()
                    .unwrap_or_else(|_| {
                        eprintln!("invalid --segment-stride: {val}");
                        process::exit(2);
                    })
                    .max(1);
            }
            _ => {
                eprintln!("unknown --smoke-full-ledger option: {flag}\n{usage}");
                process::exit(2);
            }
        }
        i += 2;
    }

    let inputs = load_ledger_inputs(&ledger_dir).unwrap_or_else(|e| {
        eprintln!("failed to load ledger inputs from {}: {e}", ledger_dir.display());
        process::exit(1);
    });
    let all_segments = discover_segments(&ledger_dir, inputs.len()).unwrap_or_else(|e| {
        eprintln!("failed to discover ledger segments in {}: {e}", ledger_dir.display());
        process::exit(1);
    });
    if continuous && (segment_start.is_some() || segment_stride != 1) {
        eprintln!("continuous replay requires the entire route");
        process::exit(2);
    }
    if let Some(dir) = frame_dir {
        fs::create_dir(dir).unwrap_or_else(|e| {
            eprintln!("cannot create frame report {}: {e}", dir.display());
            process::exit(1);
        });
    }
    let mut segments: Vec<LedgerSegment> = all_segments
        .iter()
        .step_by(segment_stride)
        .filter(|seg| segment_start.is_none_or(|start| start == seg.start))
        .cloned()
        .collect();
    if continuous && segments.len() < 2 {
        eprintln!("continuous replay requires reference checkpoints");
        process::exit(2);
    }
    if continuous {
        segments.truncate(1);
        segments[0].end = inputs.len();
        wgpu_sample_stride = 0;
    }
    if segments.is_empty() {
        eprintln!("no matching seed for segment start {segment_start:?}");
        process::exit(2);
    }

    #[cfg(feature = "parity-debug")]
    if let Some(path) = trace_dir {
        fs::create_dir(path).unwrap_or_else(|e| {
            eprintln!("cannot create sprite trace directory {}: {e}", path.display());
            process::exit(1);
        });
    }
    let cpu_resources = load_cpu_compare_resources().unwrap_or_else(|e| {
        eprintln!("failed to load CPU compare rendering resources: {e}");
        process::exit(1);
    });
    let source_atlas = cpu_resources.source_atlas();

    let verification = Verification {
        render_stride,
        frame_dir,
        checkpoints: if continuous { &all_segments[1..] } else { &[] },
    };
    let digests: Mutex<Vec<Option<SegmentDigest>>> = Mutex::new(vec![None; segments.len()]);
    let sampled_captures: Mutex<Vec<(usize, LiveGpuFrameCapture)>> = Mutex::new(Vec::new());
    let next_index = AtomicUsize::new(0);
    let worker_count = threads.min(segments.len());

    std::thread::scope(|scope| {
        for _ in 0..worker_count {
            scope.spawn(|| {
                while let Some(seg_idx) = {
                    let idx = next_index.fetch_add(1, Ordering::Relaxed);
                    (idx < segments.len()).then_some(idx)
                } {
                    let seg = &segments[seg_idx];
                    let sample_wgpu =
                        wgpu_sample_stride > 0 && seg_idx % wgpu_sample_stride == 0;
                    let (digest, maybe_capture) = execute_segment(
                        seg,
                        &inputs[seg.start..seg.end],
                        &verification,
                        source_atlas,
                        sample_wgpu,
                        #[cfg(feature = "parity-debug")]
                        trace_dir,
                    )
                    .unwrap_or_else(|e| {
                        eprintln!(
                            "full-ledger segment {seg_idx} ({}..{}) failed: {e}",
                            seg.start, seg.end
                        );
                        process::exit(1);
                    });
                    digests.lock().unwrap()[seg_idx] = Some(digest);
                    if let Some(capture) = maybe_capture {
                        sampled_captures.lock().unwrap().push((seg_idx, capture));
                    }
                }
            });
        }
    });

    let mut gpu_rows = String::from("frame\trgba_fnv1a64\n");
    let mut wgpu_frames: u64 = 0;
    let mut wgpu_supported: u64 = 0;
    if wgpu_sample_stride > 0 {
        let mut captures = sampled_captures.into_inner().unwrap();
        captures.sort_by_key(|(idx, _)| *idx);
        let wgpu_renderer = ModernAssetGpuReadbackRenderer::load_from_env().unwrap_or_else(|e| {
            eprintln!("failed to initialize wgpu renderer for full-ledger check: {e}");
            process::exit(1);
        });
        for (seg_idx, capture) in &captures {
            wgpu_frames += 1;
            let frame = segments[*seg_idx].end - 1;
            match wgpu_renderer.render_capture_rgba(capture) {
                Ok(readback) => {
                    wgpu_supported += 1;
                    let hash = fnv1a64(readback.as_slice());
                    gpu_rows.push_str(&format!("{frame}\t{hash:016x}\n"));
                }
                Err(err) => {
                    let reason = fnv1a64(err.as_bytes());
                    gpu_rows.push_str(&format!("{frame}\terror-{reason:016x}\n"));
                    if std::env::var_os("ZELDA3_SMOKE_TRACE").is_some() {
                        eprintln!(
                            "wgpu skipped seg_idx={seg_idx} start={}: {err}",
                            segments[*seg_idx].start
                        );
                    }
                }
            }
        }
    }

    if let Some(path) = gpu_report {
        File::create_new(path)
            .and_then(|mut file| file.write_all(gpu_rows.as_bytes()))
            .unwrap_or_else(|e| {
                eprintln!("cannot write {}: {e}", path.display());
                process::exit(1);
            });
    }
    let ordered = digests.into_inner().unwrap();
    if let Some(path) = report_path {
        let result = File::create_new(path).and_then(|mut file| {
            writeln!(file, "start\tend_exclusive\tram\tsram\taudio\tppu\trgba")?;
            for (segment, digest) in segments.iter().zip(&ordered) {
                let d = digest.expect("worker did not produce a segment digest");
                writeln!(
                    file,
                    "{}\t{}\t{:016x}\t{:016x}\t{:016x}\t{:016x}\t{:016x}",
                    segment.start, segment.end, d.ram_hash, d.sram_hash,
                    d.audio_hash, d.ppu_hash, d.rgba_hash
                )?;
            }
            Ok(())
        });
        if let Err(error) = result {
            eprintln!("cannot write {}: {error}", path.display());
            process::exit(1);
        }
    }
    let mut total_frames: u64 = 0;
    let mut total_rendered: u64 = 0;
    let mut active_audio_segments: u64 = 0;
    let mut agg_ram = FNV_OFFSET_BASIS;
    let mut agg_sram = FNV_OFFSET_BASIS;
    let mut agg_audio = FNV_OFFSET_BASIS;
    let mut agg_ppu = FNV_OFFSET_BASIS;
    let mut agg_rgba = FNV_OFFSET_BASIS;

    for (idx, slot) in ordered.into_iter().enumerate() {
        let d = slot.unwrap_or_else(|| {
            eprintln!("missing digest for segment {idx}");
            process::exit(1);
        });
        total_frames += d.frames;
        total_rendered += d.rendered_frames;
        if d.has_active_audio {
            active_audio_segments += 1;
        }
        agg_ram = fnv1a64_extend(agg_ram, &d.ram_hash.to_le_bytes());
        agg_sram = fnv1a64_extend(agg_sram, &d.sram_hash.to_le_bytes());
        agg_audio = fnv1a64_extend(agg_audio, &d.audio_hash.to_le_bytes());
        agg_ppu = fnv1a64_extend(agg_ppu, &d.ppu_hash.to_le_bytes());
        agg_rgba = fnv1a64_extend(agg_rgba, &d.rgba_hash.to_le_bytes());
    }

    println!(
        "full ledger smoke completed segments={} frames={total_frames} active_audio_segments={active_audio_segments} rendered_frames={total_rendered} wgpu_rendered={wgpu_supported}/{wgpu_frames} ram_fnv1a64={agg_ram:016x} sram_fnv1a64={agg_sram:016x} audio_fnv1a64={agg_audio:016x} ppu_fnv1a64={agg_ppu:016x} rgba_fnv1a64={agg_rgba:016x}",
        segments.len()
    );
}

struct Verification<'a> {
    render_stride: usize,
    frame_dir: Option<&'a Path>,
    checkpoints: &'a [LedgerSegment],
}

fn restore_segment(seg: &LedgerSegment) -> Result<ZeldaState, String> {
    let seed_bytes = fs::read(&seg.seed_path)
        .map_err(|e| format!("read {}: {e}", seg.seed_path.display()))?;
    if seed_bytes.len() < MIN_SEED_BYTES {
        return Err(format!(
            "seed {} too short ({} bytes)",
            seg.seed_path.display(),
            seed_bytes.len()
        ));
    }
    let (wram, rest) = seed_bytes.split_at(WRAM_BYTES);
    let (vram, rest) = rest.split_at(VRAM_BYTES);
    let (cgram_raw, rest) = rest.split_at(CGRAM_BYTES);
    let (oam, rest) = rest.split_at(OAM_BYTES);
    let (sram, ppu_json) = rest.split_at(SRAM_BYTES);
    let cgram: Vec<u16> = cgram_raw
        .chunks_exact(2)
        .map(|w| u16::from_le_bytes([w[0], w[1]]))
        .collect();

    let ppu_override = if ppu_json.is_empty() {
        None
    } else {
        Some(
            serde_json::from_slice::<snes::PpuState>(ppu_json)
                .map_err(|e| format!("parse PPU JSON in {}: {e}", seg.seed_path.display()))?,
        )
    };
    let dma_path = seg.seed_path.with_extension("dma.json");
    let dma_override = if dma_path.is_file() {
        let bytes =
            fs::read(&dma_path).map_err(|e| format!("read {}: {e}", dma_path.display()))?;
        Some(
            serde_json::from_slice::<snes::DmaState>(&bytes)
                .map_err(|e| format!("parse DMA JSON in {}: {e}", dma_path.display()))?,
        )
    } else {
        None
    };

    let mut game = load_romless_play_state();
    game.seed_from_foreign_image(zelda3::zelda_rtl::ForeignMachineSeed {
        wram,
        vram,
        sram,
        cgram: &cgram,
        oam,
        ppu_override,
        dma_override,
    })?;
    Ok(game)
}

// Little-endian records in input order. See RECORD in scripts/compare_frames.py.
const FRAME_BYTES: usize = 48;

fn append_frame(
    bytes: &mut Vec<u8>,
    game: &ZeldaState,
    input: u16,
    pcm: u64,
    ppu: u64,
    rgba: u64,
) {
    let ram = game.wram_image();
    let pacing = &game.pacing;
    bytes.extend(input.to_le_bytes());
    bytes.extend([
        ram[0x10],
        ram[0x11],
        pacing.dialogue_scroll_phase.unwrap_or(255),
        pacing.spotlight_frame_phase,
        pacing.transition_hold_remaining,
        pacing.poly_frame_phase,
    ]);
    for hash in [fnv1a64(&ram), fnv1a64(&game.sram), pcm, ppu, rgba] {
        bytes.extend(hash.to_le_bytes());
    }
}

fn execute_segment(
    seg: &LedgerSegment,
    seg_inputs: &[u16],
    verification: &Verification,
    source_atlas: Option<&renderer::modern_source_atlas::ModernSourceAtlas>,
    retain_final_capture: bool,
    #[cfg(feature = "parity-debug")] trace_dir: Option<&Path>,
) -> Result<(SegmentDigest, Option<LiveGpuFrameCapture>), String> {
    let mut game = restore_segment(seg)?;
    let mut audio = [0i16; 735 * 2];
    let mut audio_hash = FNV_OFFSET_BASIS;
    let mut ppu_hash = FNV_OFFSET_BASIS;
    let mut rgba_hash = FNV_OFFSET_BASIS;
    let mut rendered_frames: u64 = 0;
    let mut has_active_audio = false;
    let mut final_capture = None;

    #[cfg(feature = "parity-debug")]
    let mut catalog = trace_dir.map(|dir| (dir, sprite_catalog::Catalog::new()));

    let mut mismatches = 0;
    let mut checkpoints = verification.checkpoints.iter().peekable();
    let mut records = verification
        .frame_dir
        .map(|_| Vec::with_capacity(seg_inputs.len() * FRAME_BYTES));
    for (offset, &input) in seg_inputs.iter().enumerate() {
        game.zelda_run_frame(i32::from(input));
        #[cfg(feature = "parity-debug")]
        if let Some((_, catalog)) = &mut catalog {
            catalog.capture(&game, seg.start + offset);
        }
        game.zelda_render_audio(&mut audio, 735, 2);
        let mut pcm = FNV_OFFSET_BASIS;
        for &sample in &audio {
            pcm = fnv1a64_extend(pcm, &sample.to_le_bytes());
            if sample != 0 {
                has_active_audio = true;
            }
            audio_hash = fnv1a64_extend(audio_hash, &sample.to_le_bytes());
        }
        game.zelda_discard_unused_audio_frames();

        let is_last = offset + 1 == seg_inputs.len();
        let frame = seg.start + offset;
        // Inspect the next seed without loading it into the running game.
        if let Some(next) = checkpoints.next_if(|next| next.start == frame + 1) {
            let seed = fs::read(&next.seed_path).map_err(|e| e.to_string())?;
            let expected = seed.get(0x10..=0x11).ok_or("short checkpoint seed")?;
            let actual = &game.wram_image()[0x10..=0x11];
            if actual != expected {
                if mismatches == 0 {
                    eprintln!(
                        "first continuous module/submodule mismatch before frame {}: expected {expected:02x?}, got {actual:02x?}",
                        next.start
                    );
                }
                mismatches += 1;
            }
        }
        // Keep the original sparse hashes independent of the dense report.
        let sample = offset % verification.render_stride == 0 || is_last;
        if sample || records.is_some() {
            let capture = capture_gpu_frame_from_game(&mut game);
            let p_hash = capture_identity_fnv1a64(&capture);
            let rgba = render_capture_cpu_rgba(&capture, source_atlas);
            let r_hash = fnv1a64(&rgba);
            if sample {
                ppu_hash = fnv1a64_extend(ppu_hash, &p_hash.to_le_bytes());
                rgba_hash = fnv1a64_extend(rgba_hash, &r_hash.to_le_bytes());
                rendered_frames += 1;
            }
            if let Some(bytes) = &mut records {
                append_frame(bytes, &game, input, pcm, p_hash, r_hash);
            }
            if is_last && retain_final_capture {
                final_capture = Some(capture);
            }
        }
    }

    #[cfg(feature = "parity-debug")]
    if let Some((dir, catalog)) = catalog {
        catalog.save(dir, seg.start, seg.end)?;
    }
    if let (Some(dir), Some(bytes)) = (verification.frame_dir, records) {
        let path = dir.join(format!("{}.bin", seg.start));
        File::create_new(&path)
            .and_then(|mut file| file.write_all(&bytes))
            .map_err(|e| format!("write {}: {e}", path.display()))?;
    }
    let wram_out = game.wram_image();
    if !verification.checkpoints.is_empty() {
        let module = wram_out[0x10];
        eprintln!(
            "continuous replay frames={} mismatched_checkpoints={mismatches}/{} final_module={module:#04x}",
            seg_inputs.len(), verification.checkpoints.len()
        );
        if mismatches != 0 || module != 0x1a {
            return Err("continuous route did not match the recorded path to credits".into());
        }
    }
    let digest = SegmentDigest {
        frames: seg_inputs.len() as u64,
        rendered_frames,
        has_active_audio,
        ram_hash: fnv1a64(&wram_out),
        sram_hash: fnv1a64(&game.sram),
        audio_hash,
        ppu_hash,
        rgba_hash,
    };
    Ok((digest, final_capture))
}

fn discover_segments(ledger_dir: &Path, total_inputs: usize) -> Result<Vec<LedgerSegment>, String> {
    let seeds_dir = ledger_dir.join("seeds");
    let entries = fs::read_dir(&seeds_dir)
        .map_err(|e| format!("read seeds directory {}: {e}", seeds_dir.display()))?;
    let mut raw: Vec<(usize, PathBuf)> = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if let Some(num_str) = name
            .strip_prefix("iter-")
            .and_then(|s| s.strip_suffix(".bin"))
        {
            let start = num_str
                .parse::<usize>()
                .map_err(|e| format!("invalid seed filename {name}: {e}"))?;
            if start < total_inputs {
                raw.push((start, path));
            }
        }
    }
    raw.sort_by_key(|(start, _)| *start);
    raw.dedup_by_key(|(start, _)| *start);
    if raw.is_empty() {
        return Err("no iter-<N>.bin seed files found".into());
    }
    if raw[0].0 != 0 {
        return Err(format!("expected first seed at iter-0.bin, got iter-{}.bin", raw[0].0));
    }

    let mut segments = Vec::with_capacity(raw.len());
    for i in 0..raw.len() {
        let start = raw[i].0;
        let end = raw.get(i + 1).map_or(total_inputs, |(next, _)| *next);
        segments.push(LedgerSegment {
            start,
            end,
            seed_path: raw[i].1.clone(),
        });
    }
    Ok(segments)
}

fn load_ledger_inputs(ledger_dir: &Path) -> Result<Vec<u16>, String> {
    let jsonl_path = ledger_dir.join("iterations.jsonl");
    let reader = BufReader::with_capacity(
        1024 * 1024,
        File::open(&jsonl_path).map_err(|e| format!("open {}: {e}", jsonl_path.display()))?,
    );
    read_inputs(reader)
}

#[derive(serde::Deserialize)]
struct Iteration {
    index: usize,
    joypad: u16,
}

// Stream the source on every run. File length cannot distinguish same-size edits.
fn read_inputs(reader: impl BufRead) -> Result<Vec<u16>, String> {
    let mut inputs = Vec::new();
    for (index, line) in reader.lines().enumerate() {
        let line = line.map_err(|e| format!("read iteration {index}: {e}"))?;
        let row: Iteration = serde_json::from_str(&line)
            .map_err(|e| format!("invalid iteration {index}: {e}"))?;
        if row.index != index {
            return Err(format!("expected iteration {index}, got {}", row.index));
        }
        // Main precedes pad sampling: frame k consumes iteration k+1's pad.
        if index != 0 {
            inputs.push(row.joypad.reverse_bits());
        }
    }
    if inputs.is_empty() {
        return Err("logical ledger has fewer than 2 iterations".into());
    }
    inputs.push(0);
    Ok(inputs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ledger_reads_current_inputs_and_preserves_frame_alignment() {
        let source = r#"{"index":0,"joypad":4}
{"index":1,"joypad":1}"#;
        assert_eq!(read_inputs(source.as_bytes()).unwrap(), [0x8000, 0]);
        let edited = source.replace("joypad\":1", "joypad\":2");
        assert_eq!(read_inputs(edited.as_bytes()).unwrap(), [0x4000, 0]);
        assert!(read_inputs(source.replace("index\":1", "index\":2").as_bytes()).is_err());
    }
}
