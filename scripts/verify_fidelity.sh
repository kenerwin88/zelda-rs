#!/usr/bin/env bash
# End-to-end deterministic fidelity verification gate for zelda3-rs.
#
# Locks bit-for-bit golden hashes across:
#   1. WRAM compatibility wire image (ram_fnv1a64)
#   2. Save-RAM state (sram_fnv1a64) + --sram-smoke round-trip persistence
#   3. Synthesized stereo PCM music & sound effects (audio_fnv1a64)
#   4. PPU / Display capture identity (ppu_fnv1a64 + every-frame ppu_stream_fnv1a64)
#   5. Rendered RGBA pixels (rgba_fnv1a64 + rgba_stream_fnv1a64 across Mode 1 & Mode 7)
#   6. Production wgpu shader asset coverage across live gameplay checkpoints
#   7. Multi-frame Ending Credits & Ganon/Agahnim Boss AI deterministic tests
#   8. Parallel 1,473,123-frame (749-segment) seeded replay
#      with every-frame CPU pixels, state, timing, PCM and sampled GPU pixels
#   9. Continuous boot-to-credits replay using the adapted controller recording
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"

FULL_LEDGER_DIR="$REPO_ROOT/target/logical-ledger/full-v2"
QUICK=0
case "${1:-}" in
  --quick) QUICK=1 ;;
  ""|--full|--continuous) ;;
  *) echo "usage: $0 [--quick|--full|--continuous]" >&2; exit 2 ;;
esac
if [[ "$QUICK" -eq 0 && (! -f "$FULL_LEDGER_DIR/iterations.jsonl" || ! -d "$FULL_LEDGER_DIR/seeds") ]]; then
  echo "FAIL: full verification requires iterations.jsonl and seeds/ in $FULL_LEDGER_DIR" >&2
  exit 1
fi

source scripts/credits_schedule.sh
STAMP="$REPO_ROOT/target/credits-last-pass"
CURRENT_HEAD=$(git rev-parse HEAD 2>/dev/null || true)
CURRENT_PENDING=0
if [[ -n "$CURRENT_HEAD" && -n "$(git status --porcelain)" ]]; then
  CURRENT_PENDING=1
fi

echo "[1/8] Building parity binary (zelda3-bin)..."
cargo build --target-dir "$REPO_ROOT/target" --profile parity -p zelda3-bin --quiet
BIN="$REPO_ROOT/target/parity/zelda3"

# Independent diagnostic. Never silently reseed after the boot snapshot.
if [[ "${1:-}" == "--continuous" ]]; then
  exec env ZELDA3_PALETTE_CGRAM_AUDIT=panic "$BIN" --smoke-full-ledger "$FULL_LEDGER_DIR" --continuous
fi

assert_exact_output() {
  local label="$1"
  local actual="$2"
  local expected="$3"
  if [[ "$actual" != "$expected" ]]; then
    echo "FAIL [$label]: golden hash mismatch!" >&2
    echo "  expected: $expected" >&2
    echo "  actual:   $actual" >&2
    exit 1
  fi
  echo "  PASS [$label]: $actual"
}

echo "[2/8] Running 8,400-frame opening-to-overworld fidelity check (CPU RGBA + CGRAM audit)..."
OUT_8400="$(
  ZELDA3_PALETTE_CGRAM_AUDIT=panic \
  ZELDA3_COMPARE_VIDEO_CPU=1 \
  ZELDA3_SMOKE_RENDER_STRIDE=200 \
  ZELDA3_SMOKE_INPUT_SCRIPT=scripts/inputs/fidelity-opening-to-overworld.txt \
  "$BIN" --standalone-smoke 8400
)"
EXPECTED_8400="standalone smoke completed frames=8400 main_module=0x0e ram_fnv1a64=d6bb320ed5416aa6 sram_fnv1a64=741ac65529933e5d audio_fnv1a64=d2dfd2c6e2e77e0d ppu_fnv1a64=ace527264580f10b ppu_stream_fnv1a64=68587c45cec3475e rgba_fnv1a64=b42f6a544f38c0e7 rgba_stream_fnv1a64=75df7cce371c6237 rendered_frames=43"
assert_exact_output "opening-to-overworld 8400f" "$OUT_8400" "$EXPECTED_8400"

echo "[3/8] Running 19,520-frame deep Hyrule Castle fidelity check (CPU RGBA + Mode 7 + combat + stairs + CGRAM audit)..."
OUT_19520="$(
  ZELDA3_PALETTE_CGRAM_AUDIT=panic \
  ZELDA3_COMPARE_VIDEO_CPU=1 \
  ZELDA3_SMOKE_RENDER_STRIDE=200 \
  ZELDA3_SMOKE_INPUT_SCRIPT=scripts/inputs/fidelity-hyrule-castle-deep.txt \
  "$BIN" --standalone-smoke 19520
)"
EXPECTED_19520="standalone smoke completed frames=19520 main_module=0x07 ram_fnv1a64=0ba243df0bc85b73 sram_fnv1a64=741ac65529933e5d audio_fnv1a64=cdb497788ec2c7f8 ppu_fnv1a64=467ab337292c6f3b ppu_stream_fnv1a64=2a069f4a31447049 rgba_fnv1a64=6adf75426aa36722 rgba_stream_fnv1a64=cd04315650049b7e rendered_frames=99"
assert_exact_output "hyrule-castle-deep 19520f" "$OUT_19520" "$EXPECTED_19520"

echo "[4/8] Validating production wgpu shader asset rendering across 19,520-frame gameplay route..."
OUT_WGPU="$(
  ZELDA3_PALETTE_CGRAM_AUDIT=panic \
  ZELDA3_SMOKE_RENDER_FROM=6800 \
  ZELDA3_SMOKE_RENDER_STRIDE=400 \
  ZELDA3_SMOKE_INPUT_SCRIPT=scripts/inputs/fidelity-hyrule-castle-deep.txt \
  "$BIN" --standalone-smoke 19520
)"
EXPECTED_WGPU="standalone smoke completed frames=19520 main_module=0x07 ram_fnv1a64=0ba243df0bc85b73 sram_fnv1a64=741ac65529933e5d audio_fnv1a64=cdb497788ec2c7f8 ppu_fnv1a64=467ab337292c6f3b ppu_stream_fnv1a64=2a069f4a31447049 rgba_fnv1a64=6adf75426aa36722 rgba_stream_fnv1a64=e34e9e3763853beb rendered_frames=33"
assert_exact_output "wgpu-production-19520f" "$OUT_WGPU" "$EXPECTED_WGPU"

echo "[5/8] Running isolated SRAM persistence round-trip smoke check..."
TMP_SAVE_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_SAVE_DIR"' EXIT
ZELDA3_SAVE_DIR="$TMP_SAVE_DIR" "$BIN" --sram-smoke

echo "[6/8] Checking the inventory, ending credits, bosses and timing..."
OUT_MENU="$(ZELDA3_SAVE_DIR="$TMP_SAVE_DIR" cargo test -p zelda3-bin --bin zelda3 \
  tests::item_menu_scrolls_as_one_layer_after_name_entry -- --ignored --exact)" || {
  echo "$OUT_MENU" >&2
  exit 1
}
if [[ "$OUT_MENU" != *"1 passed; 0 failed"* ]]; then
  echo "FAIL [item-menu]: test did not run" >&2
  exit 1
fi
echo "  PASS [item-menu]: keyboard split, inventory scroll and GPU bottom edges"

OUT_CREDITS="$(cargo test -p zelda3-bin --bin zelda3 tests::ending_credits_multi_scene_fidelity_is_deterministic -- --exact --test-threads=1)"
if [[ "$OUT_CREDITS" != *"1 passed; 0 failed"* ]]; then
  echo "FAIL [ending-credits-fidelity]: test did not execute cleanly:" >&2
  echo "$OUT_CREDITS" >&2
  exit 1
fi
echo "  PASS [ending-credits-fidelity]: 1 passed"

OUT_BOSSES="$(cargo test -p zelda3-bin --bin zelda3 tests::boss_ganon_and_agahnim_live_combat_fidelity_is_deterministic -- --exact --test-threads=1)"
if [[ "$OUT_BOSSES" != *"1 passed; 0 failed"* ]]; then
  echo "FAIL [boss-combat-fidelity]: test did not execute cleanly:" >&2
  echo "$OUT_BOSSES" >&2
  exit 1
fi
echo "  PASS [boss-combat-fidelity]: 1 passed"

python3 scripts/test_compare_frames.py
TIMING_TESTS=(
  authentic_dialogue_scroll_totals_five_pixels_across_three_frames
  dialogue_scroll_pacing_advances_across_three_frames_with_authentic_config
  spotlight_open_and_close_follow_declarative_pacing_divider
  transition_hold_defers_scroll_but_services_audio_on_every_nmi
  joypad_edges_follow_nmi_latching_through_transition_hold
  poly_rotation_advances_every_other_frame_in_authentic_mode
  moving_animation_dash_advances_dash_cycle
  sprite_move_xyz_updates_z_then_x_then_y_subpixels
)
OUT_TIMING="$(cargo test -p zelda3 --lib -- --test-threads=1 "${TIMING_TESTS[@]}")" || {
  echo "$OUT_TIMING" >&2
  exit 1
}
for test_name in "${TIMING_TESTS[@]}"; do
  if [[ "$OUT_TIMING" != *"::$test_name ... ok"* ]]; then
    echo "FAIL [timing] missing test $test_name" >&2
    echo "$OUT_TIMING" >&2
    exit 1
  fi
done
echo "  PASS [timing] ${#TIMING_TESTS[@]} timing tests"

if [[ "$QUICK" -eq 1 ]]; then
  echo "[7/8] Skipping full 1,473,123-frame ledger sweep (--quick)."
  echo "[8/8] Skipping continuous credits replay (--quick)."
  echo "Quick checks passed. Full fidelity remains unverified."
  exit 0
fi

echo "[7/8] Running parallel seeded replay with CPU pixels on all 1,473,123 frames (749 segments)..."
LEDGER_ARGS=(--smoke-full-ledger "$FULL_LEDGER_DIR" --segment-report "$TMP_SAVE_DIR/segments.tsv"
             --frame-report "$TMP_SAVE_DIR/frames" --gpu-report "$TMP_SAVE_DIR/gpu.tsv")
if [[ -n "${ZELDA3_SPRITE_TRACE_DIR:-}" ]]; then
  LEDGER_ARGS+=(--sprite-trace "$ZELDA3_SPRITE_TRACE_DIR")
fi
OUT_FULL="$(
  ZELDA3_PALETTE_CGRAM_AUDIT=panic \
  "$BIN" "${LEDGER_ARGS[@]}"
)"
EXPECTED_FULL="full ledger smoke completed segments=749 frames=1473123 active_audio_segments=742 rendered_frames=6654 wgpu_rendered=29/30 ram_fnv1a64=2ceb5421d3e2646d sram_fnv1a64=ee0a9cc1c31b0793 audio_fnv1a64=38a6e5f65f45c3da ppu_fnv1a64=167507283545f40f rgba_fnv1a64=ffb850d7526b2ca2"
python3 scripts/compare_frames.py scripts/inputs/frame-ledger.tsv "$TMP_SAVE_DIR/frames" target/verified-frames
diff -u scripts/inputs/gpu-ledger.tsv "$TMP_SAVE_DIR/gpu.tsv"
python3 scripts/compare_ledger.py scripts/inputs/full-ledger.tsv "$TMP_SAVE_DIR/segments.tsv"
assert_exact_output "full-game-ledger 1473123f (749 segments)" "$OUT_FULL" "$EXPECTED_FULL"

if [[ "${1:-}" != --full ]] && ! credits_due "$STAMP"; then
  echo "[8/8] Seeded checks passed. Credits replay deferred until the fifth commit (force with --full)."
  exit 0
fi

# A failed or interrupted full run must never be followed by an automatic skip.
rm -f "$STAMP"
echo "[8/8] Running continuous boot-to-credits replay (1,536,722 inputs)..."
python3 scripts/verify_credits.py "$BIN"
if [[ -n "$CURRENT_HEAD" && "$CURRENT_HEAD" == "$(git rev-parse HEAD)" ]]; then
  printf '%s %s\n' "$CURRENT_HEAD" "$CURRENT_PENDING" > "$STAMP"
fi
echo "Seeded fidelity and continuous credits replay passed."
