"""Check a continuous, controller-only replay against the verified credits run."""
import argparse
import gzip
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile

FIXTURES = Path(__file__).resolve().parent / "inputs" / "credits"
MOVIE_SHA256 = "cfac3d708ebd4e632ebcc1818f71c12a8c4371f7234865c23e56e7737de72992"
FRAMES = 1_536_722
INTERVAL = 10_000


def checkpoints():
    rows = [json.loads(line) for line in (FIXTURES / "states.jsonl").read_text().splitlines()]
    if [row["iteration"] for row in rows] != [*range(0, FRAMES, INTERVAL), FRAMES - 1]:
        raise SystemExit("FAIL [credits] incomplete checkpoint baseline")
    return rows


def compare(expected, output):
    lines = output.splitlines()
    for row, line in zip(expected, lines):
        if json.loads(line) != row:
            raise SystemExit(f"FAIL [credits] expected {row}, got {line}")
    if len(lines) != len(expected):
        raise SystemExit(f"FAIL [credits] expected {len(expected)} samples, got {len(lines)}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path, nargs="?", default=Path("target/parity/zelda3"))
    args = parser.parse_args()
    expected = checkpoints()
    data = gzip.decompress((FIXTURES / "credits.movie.gz").read_bytes())
    if hashlib.sha256(data).hexdigest() != MOVIE_SHA256:
        raise SystemExit("FAIL [credits] recording differs from the verified movie")

    with tempfile.TemporaryDirectory() as scratch:
        movie = Path(scratch) / "credits.movie"
        movie.write_bytes(data)
        result = subprocess.run(
            [args.binary.resolve(), "--replay-lagless", movie, "--renderless",
             "--state-hash-every", str(INTERVAL)],
            env=dict(os.environ, ZELDA3_SAVE_DIR=scratch),
            stdout=subprocess.PIPE, text=True, check=True,
        )
    compare(expected, result.stdout)
    print(f"  PASS [credits] {FRAMES} inputs, {len(expected)} samples, "
          f"final state {expected[-1]['state_v2']}")


if __name__ == "__main__":
    main()
