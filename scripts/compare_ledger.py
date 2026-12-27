"""Identify the earliest differing seed and print a dense replay command."""

import csv
import sys
from itertools import zip_longest


def compare(expected, actual):
    baseline = csv.DictReader(expected, delimiter="\t")
    run = csv.DictReader(actual, delimiter="\t")
    if not baseline.fieldnames or baseline.fieldnames != run.fieldnames:
        return "Ledger report header mismatch"
    count = 0
    for left, right in zip_longest(baseline, run):
        if left is None or right is None:
            return f"Ledger report length mismatch after {count} segments"
        if left != right:
            start = int(left["start"])
            changes = [
                f"  {key} expected {left[key]} got {right[key]}"
                for key in baseline.fieldnames if left[key] != right[key]
            ]
            return "\n".join([
                f"First divergent segment {count}, frames [{start}, {left['end_exclusive']})",
                *changes,
                "Replay with every frame rendered:",
                "ZELDA3_PALETTE_CGRAM_AUDIT=panic target/parity/zelda3 "
                "--smoke-full-ledger target/logical-ledger/full-v2 "
                f"--segment-start {start} --render-stride 1 --wgpu-sample-stride 0",
            ])
        count += 1
    if count != 749:
        return f"Expected 749 segments, got {count}"
    return None


if __name__ == "__main__":
    with open(sys.argv[1]) as expected, open(sys.argv[2]) as actual:
        error = compare(expected, actual)
    if error:
        sys.exit(error)
    print("  PASS [ledger] all 749 segment digests match")
