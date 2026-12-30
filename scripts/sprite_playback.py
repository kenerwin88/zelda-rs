"""Assemble sprite clips from per-segment ledger draw records."""

import csv
from collections import defaultdict
import json
from pathlib import Path
import struct

from chr_editable_sheets import decode_planar_tile_indices
from sprite_palettes import catalog, matching_names

LEDGER = Path(__file__).resolve().parent / "inputs/full-ledger.tsv"


def segments(directory, ledger=LEDGER):
    """Reject partial or accidentally combined traces before reporting coverage."""
    with ledger.open() as source:
        expected = {
            int(row["start"]): int(row["end_exclusive"])
            for row in csv.DictReader(source, delimiter="\t")
        }
    paths = {int(p.stem): p for p in directory.glob("*.json")}
    if paths.keys() != expected.keys():
        raise ValueError(
            f"Expected {len(expected)} ledger segments, found {len(paths)} in {directory}"
        )
    for start, end in expected.items():
        segment = json.loads(paths[start].read_bytes())
        if (segment["start"], segment["end"]) != (start, end):
            raise ValueError(f"Wrong segment range in {paths[start]}")
        yield segment


def decode_part(part, rows):
    size, flags = part["size"], part["flags"]
    words = part["tiles"]
    tiles = decode_planar_tile_indices(struct.pack(f"<{len(words)}H", *words), 4)
    indices = []
    for y in range(size):
        v = size - 1 - y if flags & 128 else y
        for x in range(size):
            u = size - 1 - x if flags & 64 else x
            tile = tiles[(v // 8) * (size // 8) + u // 8]
            indices.append(tile[(v % 8) * 8 + u % 8])
    slot = (flags >> 1) & 7
    colors = part["colors"]
    names = matching_names(
        rows, tuple([0] * (16 * slot) + colors), slot, set(indices) - {0}
    )
    rgb = [
        "#" + "".join(f"{((color >> s) & 31) * 255 // 31:02x}" for s in (0, 5, 10))
        for color in colors
    ]
    return dict(
        index=part["index"],
        tile=f"0x{part['tile']:02X}",
        x=part["x"],
        y=part["y"],
        size=size,
        flags=flags,
        palette=slot,
        paletteNames=names,
        pixels=[rgb[i] if i else None for i in indices],
    )


def add_playback(tables, source):
    rows = [row for _, _, row in catalog()]
    image_ids = defaultdict(dict)
    for data in tables.values():
        data.update(
            clips=[],
            images=[],
            seen=[0] * len(data["sequence"]),
            examples=[None] * len(data["sequence"]),
        )
    for segment in source:
        # Slot numbers are reused across seeds. Never splice separate appearances.
        active = {}
        cache = {}
        for run in segment["runs"]:
            name = run["table"]
            data = tables[name]
            pose = run["pose"]
            frame = pose["frame"]
            tick = run["start"]
            duration = run["duration"]
            if (
                duration <= 0
                or not segment["start"] <= tick < tick + duration <= segment["end"]
            ):
                raise ValueError(f"Invalid run for {name} at {tick}")
            data["seen"][frame] += duration
            image = pose["image"]
            if image is None:
                continue
            if (name, image) not in cache:
                raw = segment["images"][image]
                key = json.dumps(raw, separators=(",", ":"))
                ids = image_ids[name]
                if key not in ids:
                    ids[key] = len(ids)
                    data["images"].append([decode_part(p, rows) for p in raw])
                cache[name, image] = ids[key]
            image = cache[name, image]
            parts = data["images"][image]
            ids = data["poses"][data["sequence"][frame]]
            if any(p["index"] >= len(ids) for p in parts):
                raise ValueError(f"Unexpected part for {name} at {tick}")
            prev = data["examples"][frame]
            if prev is None or len(parts) > len(data["images"][prev["image"]]):
                data["examples"][frame] = dict(
                    image=image,
                    tick=tick,
                    actor=run["actor"],
                    slot=run["slot"],
                    track=run["track"],
                )
            actor, slot = run["actor"], run["slot"]
            key = name, actor, slot, run["track"]
            clip = active.get(key)
            if clip is None or clip["start"] + clip["duration"] != tick:
                clip = dict(
                    start=tick,
                    actor=actor,
                    slot=slot,
                    track=run["track"],
                    duration=0,
                    runs=[],
                )
                data["clips"].append(clip)
                active[key] = clip
            clip["runs"].append(
                [
                    duration,
                    frame,
                    image,
                    pose["graphics"],
                    pose["direction"],
                    pose["state"],
                ]
            )
            clip["duration"] += duration

    for data in tables.values():
        # Lead with a varied continuous example. Keep every other take selectable.
        data["clips"].sort(
            key=lambda c: (-len({r[1] for r in c["runs"]}), -c["duration"], c["start"])
        )
        by_id = {p["id"]: p for p in data["parts"]}
        for frame, example in enumerate(data["examples"]):
            if example is None:
                continue
            ids = data["poses"][data["sequence"][frame]]
            for p in data["images"][example["image"]]:
                part = by_id[ids[p["index"]]]
                if not part["pixels"] and (part["tile"], part["size"]) == (
                    p["tile"],
                    p["size"],
                ):
                    for k in ("pixels", "flags", "palette", "paletteNames"):
                        part[k] = p[k]


def write_coverage(tables, path):
    with path.open("w", newline="") as out:
        writer = csv.writer(out, delimiter="\t")
        writer.writerow(
            [
                "table",
                "frame",
                "pose",
                "name",
                "draw_calls",
                "sample_tick",
                "actor",
                "slot",
                "track",
                "parts_captured",
                "parts_declared",
            ]
        )
        for name, data in tables.items():
            for i, pose in enumerate(data["sequence"]):
                example = data["examples"][i]
                sample = (
                    [
                        example["tick"],
                        f"0x{example['actor']:02X}",
                        example["slot"],
                        example["track"],
                        len(data["images"][example["image"]]),
                    ]
                    if example
                    else ["", "", "", "", 0]
                )
                writer.writerow(
                    [
                        name,
                        i,
                        pose + 1,
                        data["names"][i],
                        data["seen"][i],
                        *sample,
                        len(data["poses"][pose]),
                    ]
                )
