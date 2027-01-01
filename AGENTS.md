# Working in zelda3-rs

Prefer readable, modern Rust. Preserve how the game feels, especially dialogue
speed, transitions, animation and input response. Avoid recreating incidental
hardware slowdown. Keep behavior changes separate from mechanical cleanup.

## Start here

- Check `git status -sb` and `git worktree list`. Preserve unrelated edits.
  Limit formatting to changed code. Broad rustfmt passes can obscure a small fix.
- If the repo root contains `.codegraph/`, use `codegraph_explore` or
  `codegraph explore "symbol or question"` before grep, find or reading code
  to locate or understand it. For stale or unindexed results, check current
  files and callers directly. Without that directory, skip CodeGraph.
- Check older instructions against the current manifests, CLI and scripts.
  Some older docs still refer to absent tools such as
  `scripts/full_parity.py` or the removed `audio-oracle` feature.

## Required verification for each batch

Group related refactors into substantial batches, typically 5–10 changes
when they fit together. Run focused tests while iterating. Run
`./scripts/verify_fidelity.sh` once from the repo root on the combined result
before committing or reporting completion. Rerun if code changes afterward.
The default runs the complete parallel ledger every batch. It adds the
continuous credits replay every five commits, on the first run and when
history is unavailable. The local marker in `target/credits-last-pass` counts
a dirty working tree as one pending commit. Use `./scripts/verify_fidelity.sh --full`
before pushing and for changes to timing, save/restore, input, transitions,
state ownership or broad gameplay dispatch. Report a deferred replay explicitly.
Test scheduling changes with `bash scripts/test_credits_schedule.sh`.
`--quick` is for iteration only. Neither CI nor `.githooks/pre-commit` runs
this full gate. The hook's standalone smoke defaults to just 500 frames.

1. Check for `target/logical-ledger/full-v2/iterations.jsonl` and its sibling
   `seeds/`. These local fixtures can be absent in a fresh worktree. Preserve
   them, especially when freeing disk space. Avoid `cargo clean` on this target.
2. Use the real local assets and default Cargo target directory. The script
   pins the parity build to `target/`. Keep synthetic CI asset
   overrides out of fidelity runs.
3. Confirm step 7 passes the **parallel** ledger with the palette audit enabled,
   all 749 segments, 1,473,123 frames and all five golden hashes matching.
   Report failures or missing coverage. Never refresh goldens just to pass.
   Use the script's expected output as the baseline.
4. When due or forced, confirm step 8 passes the adapted boot-to-credits movie, all 155 state
   samples through input 1,536,722 and final state `41bf9b926555448d`.
   Run `python3 scripts/verify_credits.py` with a current parity binary to
   isolate this check. Keep the compressed regression fixture and baseline
   under `scripts/inputs/credits/`. Leave raw traces and working movies local.
5. If a check fails, record the failing stage and expected versus actual output.
   Isolate the first changed behavior with the same inputs and a focused test.
   Keep the original failure visible when reporting the fix.

### What a pass establishes

`zelda3-bin/src/full_ledger_smoke.rs` restores each segment independently.
Every frame contributes input, module, submodule, pacing phases, WRAM,
SRAM, stereo PCM, PPU identity and CPU-rendered RGBA to the ordered streams
in `scripts/inputs/frame-ledger.tsv`. The 6,654 rendered frames in the legacy
summary still count only the stride-250 and final-frame samples used for
`scripts/inputs/full-ledger.tsv`. Keep both checks. Step 4 pins 33 GPU frames.
Step 7 checks 29 readbacks and the known unresolved-source error at frame
1,281,999 against `scripts/inputs/gpu-ledger.tsv`.

The runner streams iterations.jsonl and checks iteration order. Frame k
uses the next iteration's bit-reversed joypad value. Frames are zero-based.
The comparator verifies each stream against the tracked digest. It can name
the exact first changed frame and fields using verified records cached in
`target/verified-frames/`. With no trusted cache it reports the first segment
and changed streams. Run the gate on a known-good revision to populate the
cache. Use the printed replay command with a fresh output directory.

Step 8 uses the stock renderless player with adapted inputs from boot.
It includes in-game saves and retries. It checks sampled state through the
verified ending. It does not compare every pixel, sound or optional event
on this route. See `scripts/inputs/credits/README.md` for coverage gaps.

`./scripts/verify_fidelity.sh --continuous` is a separate original-input diagnostic.
It loads only the boot seed, checks module and submodule against later seeds
without restoring them and requires the credits module at the end. The
recorded route already diverges at the first checkpoint before frame 730
(recorded 01/01, Rust 00/05). Report this separately. A seeded pass cannot
establish uninterrupted completion, emulator equivalence, wall-clock frame
pacing, hardware latency or subjective feel.

## Where to work

Paths below are relative to `crates/zelda3/src/` unless qualified.

- **Frame execution** — Follow `ZeldaState::zelda_run_frame` in
  `zelda_rtl/rtl_recorder.rs` through replay and input handling in
  `rtl_diagnostics.rs` to `run_frame_internal` in `rtl_runtime.rs`.
  Preserve poly, main and NMI order. Transition holds still run NMI.
- **Timing** — Start with `pacing.rs` and `PacingConfig::authentic()`.
  Check the consumers in `messaging/dialogue.rs` and `zelda_rtl/`.
  Use frame counters. Test immediately before, at and after a transition,
  including input and audio consequences where relevant.
- **Graphics** — Trace tile and palette changes through `load_gfx/`, `nmi.rs`
  and the VRAM and palette helpers in `zelda_rtl/`. Keep CHR source metadata
  and palette mirrors coherent on normal writes, bulk clears and seed restore.
  Inspect `zelda3-bin/src/gpu_capture.rs` for capture and `crates/renderer/`
  for rendering. Check both CPU output and the production GPU path.
- **Audio** — Start in `audio.rs`, `modern_audio.rs` and `zelda_rtl/rtl_audio.rs`.
  For replay-only differences, inspect `seed_from_foreign_image` and audio
  restoration before changing synthesis.
- **Assets** — Check `zelda3-bin/build.rs` for source precedence. Edit tracked
  inputs such as `assets/dialogue/messages.toml` and `assets/chr/`. Keep ROMs,
  generated packs, saves, scratch route captures and local caches out of commits.

### Review dungeon objects

`dungeon/room_load.rs` decodes the room record. The three ID spaces are
sized, fixed and extended. In `dungeon/objects/definitions.rs`, each entry
groups IDs with the same behavior and lists each ID's source offset. Keep
numeric dispatch there and handle the named variants exhaustively in
`sized.rs`, `fixed.rs` or `extended.rs`. Use geometry names for uncertain
identities. Preserve explicit no-ops and reject unsupported IDs.

Run `python3 scripts/room_object_review.py` with Pillow and local ledger seeds.
It builds the current asset pack and runs the ignored Rust export test.
Open `target/room-object-review/objects.html` or inspect `objects.tsv`. The
catalog uses isolated draws, representative size fields and cropped layers.
A tile pattern match suggests a suitable tileset. Sample tilesets may be
unrelated to the intended room. Confirm identity in gameplay before renaming.

Door definitions live in `dungeon/doors/definitions.rs`. The catalog draws each
even code through 0x4a at position 1 in four directions with open flags clear
and set. These are isolated probes. Some combinations never appear in rooms.
The legacy entrance code 0x06 asserts in the loader and has no preview.
Check paired slots, shutter orientation and layer priority when changing doors.

### Review sprite animations

Use `sprite_frames!` for multi-part sprite tables. Each `PoseName => [parts]`
row defines both a Rust enum variant and its review label. Declaration order
sets the graphics byte. Keep repeated frames distinct and preserve OAM order.
Use `UnknownN` for unverified poses, with N equal to the zero-based index.
Prefer `set_pose` for known poses and keep the delay beside each pose in
timed sequences. Check whether a graphics byte is a phase or sentinel before
converting it. A table index can serve several actions. Check the
caller and recorded state before naming it. Run `python3 scripts/test_sprite_review.py`
after changing table syntax or playback.

To capture all tables during the required full gate, use a fresh directory
under an existing parent. Then build the local HTML and TSV from that run.

```sh
trace="target/sprite-trace-$(date +%s)"
ZELDA3_SPRITE_TRACE_DIR="$trace" ./scripts/verify_fidelity.sh &&
  python3 scripts/sprite_review.py --trace "$trace"
```

Open `target/sprite-review/animations.html`. The viewer isolates uploaded
parts and plays consecutive ticks within each seed at 60 Hz. Scene effects
and separately drawn overlays are excluded. Check `animations.tsv` for
missing images. A zero draw count only describes this route.

## State ownership and WRAM

- Prefer the existing domain owner in `game_state/native/` and its bridge.
  Use source-backed names. Preserve byte widths, wrapping arithmetic and
  write order where observable. Trace an address with
  `python3 scripts/whoowns.py 0x0710` and confirm ownership in code.
- WRAM is a compatibility image. Use `wram_image()` for a complete snapshot.
  Raw backing bytes can be stale. Some addresses have different owners by
  game mode. Write only the active owner's bytes and avoid broad projections.
- For migrations, inspect `zelda_rtl/rtl_wram.rs` for both registered ranges
  and direct native states. Check export, import, move and restore together.
  Follow its poison tests to prove stale backing bytes cannot override native
  state and neighboring bytes survive. Exercise overlapping modes explicitly.

## Fast feedback before the full gate

Run the narrowest relevant tests first. Check that the filter actually ran
tests. The gameplay integration tests live in `zelda_rtl_tests/runtime/`.

```sh
cargo test -p zelda3 --lib chr_half_slot_uploads
cargo test -p zelda3 --lib
cargo test -p zelda3-bin --bin zelda3
python3 scripts/check_ram_readability.py
git diff --check
```

For a manual optimized repro, use `cargo build --profile parity -p zelda3-bin`.
Default features include `parity-debug`. Check `--no-default-features` too
when changing diagnostic or packaging boundaries. For a short route repro,
copy the relevant stage's input script, frame count and environment from
`scripts/verify_fidelity.sh`. Use a temporary `ZELDA3_SAVE_DIR` for save tests.
