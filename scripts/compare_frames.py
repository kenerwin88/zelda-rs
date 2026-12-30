"""Verify ordered frame streams. Only the tracked manifest can authorize a pass."""

import csv
import hashlib
import struct
import sys
import tempfile
from pathlib import Path

# One little-endian record per completed frame in full_ledger_smoke.rs.
RECORD = struct.Struct("<H6B5Q")
FIELDS = ("pad", "module", "submodule", "dialogue", "spotlight", "hold", "poly",
          "wram", "sram", "pcm", "ppu", "rgba")
STREAMS = ("input_timing", *FIELDS[-5:])


def digests(data):
    words = memoryview(data).cast("Q")
    return {key: hashlib.sha256(words[i::len(STREAMS)].tobytes()).hexdigest()
            for i, key in enumerate(STREAMS)}


def first_difference(start, expected, actual):
    frames = zip(RECORD.iter_unpack(expected), RECORD.iter_unpack(actual))
    for offset, (left, right) in enumerate(frames):
        if left != right:
            changes = [f"{name} expected {a:#x} got {b:#x}"
                       for name, a, b in zip(FIELDS, left, right) if a != b]
            return f"frame {start + offset} (offset {offset}): " + ", ".join(changes)
    raise ValueError("digest mismatch with identical records")


def verify(manifest, report, cache):
    rows = csv.DictReader(manifest, delimiter="\t")
    if rows.fieldnames != ["start", "end_exclusive", *STREAMS]:
        raise ValueError("unexpected frame manifest header")
    cache.mkdir(parents=True, exist_ok=True)
    remaining = set(report.iterdir())
    end = 0
    for row in rows:
        start = int(row["start"])
        if start != end:
            raise ValueError(f"expected segment starting at {end}, got {start}")
        end = int(row["end_exclusive"])
        path = report / f"{start}.bin"
        if path not in remaining:
            raise ValueError(f"missing frame report {path}")
        remaining.remove(path)
        data = path.read_bytes()
        size = (end - start) * RECORD.size
        if size <= 0 or len(data) != size:
            raise ValueError(f"{path}: expected {size} bytes, got {len(data)}")

        expected = {name: row[name] for name in STREAMS}
        actual = digests(data)
        cached = cache / path.name
        if actual != expected:
            changed = ", ".join(k for k in STREAMS if actual[k] != expected[k])
            detail = "no verified frame cache available"
            if cached.is_file() and cached.stat().st_size == size:
                reference = cached.read_bytes()
                if digests(reference) == expected:
                    detail = first_difference(start, reference, data)
            raise ValueError(
                f"first divergent segment [{start}, {end}) in {changed}\n{detail}\n"
                "Replay with ZELDA3_PALETTE_CGRAM_AUDIT=panic target/parity/zelda3 "
                "--smoke-full-ledger target/logical-ledger/full-v2 "
                f"--segment-start {start} --frame-report target/repro-{start}"
            )
        # Cache verified bytes atomically, so concurrent runs never see partial data.
        if not cached.is_file() or cached.read_bytes() != data:
            with tempfile.NamedTemporaryFile(dir=cache, delete=False) as tmp:
                tmp.write(data)
            Path(tmp.name).replace(cached)
    if remaining or end == 0:
        raise ValueError(f"unexpected report coverage after frame {end}: {len(remaining)} extra files")
    return end


if __name__ == "__main__":
    try:
        with open(sys.argv[1]) as manifest:
            count = verify(manifest, Path(sys.argv[2]), Path(sys.argv[3]))
        if count != 1_473_123:
            raise ValueError(f"expected 1473123 frames, got {count}")
    except (OSError, ValueError) as error:
        sys.exit(f"FAIL [frames] {error}")
    print(f"  PASS [frames] {count} frames match across {', '.join(STREAMS)}")
