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
#   8. Parallel full-game 1,473,123-frame (749-segment) boot-to-credits playthrough
#      (pass --quick to skip the ~2m15s full-game ledger sweep)
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"

FULL_LEDGER_DIR="$REPO_ROOT/target/logical-ledger/full-v2"
QUICK=0
if [[ "${1:-}" == "--quick" ]]; then
  QUICK=1
elif [[ ! -f "$FULL_LEDGER_DIR/iterations.jsonl" || ! -d "$FULL_LEDGER_DIR/seeds" ]]; then
  echo "FAIL: full verification requires iterations.jsonl and seeds/ in $FULL_LEDGER_DIR" >&2
  exit 1
fi

echo "[1/7] Building parity binary (zelda3-bin)..."
cargo build --target-dir "$REPO_ROOT/target" --profile parity -p zelda3-bin --quiet
BIN="$REPO_ROOT/target/parity/zelda3"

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

echo "[2/7] Running 8,400-frame opening-to-overworld fidelity check (CPU RGBA + CGRAM audit)..."
OUT_8400="$(
  ZELDA3_PALETTE_CGRAM_AUDIT=panic \
  ZELDA3_COMPARE_VIDEO_CPU=1 \
  ZELDA3_SMOKE_RENDER_STRIDE=200 \
  ZELDA3_SMOKE_INPUT_SCRIPT=scripts/inputs/fidelity-opening-to-overworld.txt \
  "$BIN" --standalone-smoke 8400
)"
EXPECTED_8400="standalone smoke completed frames=8400 main_module=0x0e ram_fnv1a64=d6bb320ed5416aa6 sram_fnv1a64=741ac65529933e5d audio_fnv1a64=d2dfd2c6e2e77e0d ppu_fnv1a64=ace527264580f10b ppu_stream_fnv1a64=68587c45cec3475e rgba_fnv1a64=b42f6a544f38c0e7 rgba_stream_fnv1a64=75df7cce371c6237 rendered_frames=43"
assert_exact_output "opening-to-overworld 8400f" "$OUT_8400" "$EXPECTED_8400"

echo "[3/7] Running 19,520-frame deep Hyrule Castle fidelity check (CPU RGBA + Mode 7 + combat + stairs + CGRAM audit)..."
OUT_19520="$(
  ZELDA3_PALETTE_CGRAM_AUDIT=panic \
  ZELDA3_COMPARE_VIDEO_CPU=1 \
  ZELDA3_SMOKE_RENDER_STRIDE=200 \
  ZELDA3_SMOKE_INPUT_SCRIPT=scripts/inputs/fidelity-hyrule-castle-deep.txt \
  "$BIN" --standalone-smoke 19520
)"
EXPECTED_19520="standalone smoke completed frames=19520 main_module=0x07 ram_fnv1a64=0ba243df0bc85b73 sram_fnv1a64=741ac65529933e5d audio_fnv1a64=cdb497788ec2c7f8 ppu_fnv1a64=467ab337292c6f3b ppu_stream_fnv1a64=fc3a9b1d90bd4c14 rgba_fnv1a64=6adf75426aa36722 rgba_stream_fnv1a64=cd04315650049b7e rendered_frames=99"
assert_exact_output "hyrule-castle-deep 19520f" "$OUT_19520" "$EXPECTED_19520"

echo "[4/7] Validating production wgpu shader asset rendering across 19,520-frame gameplay route..."
OUT_WGPU="$(
  ZELDA3_PALETTE_CGRAM_AUDIT=panic \
  ZELDA3_SMOKE_RENDER_FROM=6800 \
  ZELDA3_SMOKE_RENDER_STRIDE=400 \
  ZELDA3_SMOKE_INPUT_SCRIPT=scripts/inputs/fidelity-hyrule-castle-deep.txt \
  "$BIN" --standalone-smoke 19520
)"
EXPECTED_WGPU_PREFIX="standalone smoke completed frames=19520 main_module=0x07 ram_fnv1a64=0ba243df0bc85b73 sram_fnv1a64=741ac65529933e5d audio_fnv1a64=cdb497788ec2c7f8 ppu_fnv1a64=467ab337292c6f3b ppu_stream_fnv1a64=fc3a9b1d90bd4c14 "
if [[ "$OUT_WGPU" != "$EXPECTED_WGPU_PREFIX"* || "$OUT_WGPU" != *"rendered_frames=33" ]]; then
  echo "FAIL [wgpu-production-19520f]: unexpected output: $OUT_WGPU" >&2
  exit 1
fi
echo "  PASS [wgpu-production-19520f]: $OUT_WGPU"

echo "[5/7] Running isolated SRAM persistence round-trip smoke check..."
TMP_SAVE_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_SAVE_DIR"' EXIT
ZELDA3_SAVE_DIR="$TMP_SAVE_DIR" "$BIN" --sram-smoke

echo "[6/7] Running multi-frame Ending Credits & Boss AI deterministic scenario tests..."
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

if [[ "$QUICK" -eq 1 ]]; then
  echo "[7/7] Skipping full 1,473,123-frame ledger sweep (--quick)."
  echo "Quick checks passed. Full fidelity remains unverified."
  exit 0
fi

echo "[7/7] Running parallel full-game 1,473,123-frame (749-segment) boot-to-credits playthrough..."
LEDGER_ARGS=(--smoke-full-ledger "$FULL_LEDGER_DIR" --segment-report "$TMP_SAVE_DIR/segments.tsv")
if [[ -n "${ZELDA3_SPRITE_TRACE_DIR:-}" ]]; then
  LEDGER_ARGS+=(--sprite-trace "$ZELDA3_SPRITE_TRACE_DIR")
fi
OUT_FULL="$(
  ZELDA3_PALETTE_CGRAM_AUDIT=panic \
  "$BIN" "${LEDGER_ARGS[@]}"
)"
EXPECTED_FULL="full ledger smoke completed segments=749 frames=1473123 active_audio_segments=742 rendered_frames=6654 wgpu_rendered=29/30 ram_fnv1a64=2ceb5421d3e2646d sram_fnv1a64=ee0a9cc1c31b0793 audio_fnv1a64=38a6e5f65f45c3da ppu_fnv1a64=399cd44f849df515 rgba_fnv1a64=a55f14177df998a7"
python3 scripts/compare_ledger.py scripts/inputs/full-ledger.tsv "$TMP_SAVE_DIR/segments.tsv"
assert_exact_output "full-game-ledger 1473123f (749 segments)" "$OUT_FULL" "$EXPECTED_FULL"

echo "All fidelity verification checks passed!"
