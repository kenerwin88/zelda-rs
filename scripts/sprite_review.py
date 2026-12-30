#!/usr/bin/env python3
"""Build a local identification sheet for a fixed-width NPC draw table.

Run python3 scripts/sprite_review.py for Flute Boy. For another actor supply
--table, --width, --seed and --oam for its first visible frame in OAM.
Only standard 8/16 px objects in area-specific sprite packs are supported.
"""

import argparse
import json
from pathlib import Path
import re
import struct

from sprite_palettes import SEEDS, catalog, matching_names
from chr_editable_sheets import decode_planar_tile_indices, read_editable_chr_sheet

ROOT = Path(__file__).resolve().parents[1]
TABLES = ROOT / "crates/zelda3/src/sprite_main_draw_shared/npcs.rs"


def parse_part(line, masks=None):
    part = re.fullmatch(
        r"(small|large)_sprite\((-?\d+), (-?\d+), (0x\w+)\)(.*?),?", line.strip()
    )
    if not part:
        raise ValueError(f"Unsupported draw entry: {line}")
    size, x, y, tile, rest = part.groups()
    mask = 0
    while rest:
        modifier = re.match(
            r"\.(flip_x|flip_y|toggle_bank|xor_priority|xor_palette)\((\w*)\)", rest
        )
        if not modifier:
            raise ValueError(f"Unknown modifier: {rest}")
        shift = dict(flip_x=6, flip_y=7, toggle_bank=0, xor_priority=4, xor_palette=1)
        operand = (masks or {}).get(modifier[2], modifier[2] or 1)
        mask ^= int(operand) << shift[modifier[1]]
        rest = rest[modifier.end() :]
    return int(x), int(y), int(tile, 16), mask, 16 if size == "large" else 8


def names(array):
    if not array.startswith("[") or not array.endswith("]"):
        raise ValueError(f"Expected an array of names: {array}")
    return [name.strip() for name in array[1:-1].rstrip(",").split(",")]


def read_frames(table, width):
    """Return ordered frames and any labels defined by the table's local bindings."""
    source = TABLES.read_text()
    named = re.search(
        rf"const {re.escape(table)}:\s*\[\[DrawMultipleData;\s*(\d+)\];\s*(\d+)\]\s*=\s*\{{(.*?)\}};",
        source,
        re.S,
    )
    if named:
        parts, poses, masks = {}, {}, {}
        *bindings, order = re.sub(r"//[^\n]*", "", named[3]).split(";")
        for binding in bindings:
            match = re.fullmatch(r"\s*let\s+(\w+)\s*=\s*(.*?)\s*", binding, re.S)
            if not match:
                raise ValueError(f"Unsupported binding: {binding}")
            key, value = match.groups()
            if value.isdecimal():
                masks[key] = int(value)
            elif value.startswith("["):
                poses[key] = [parts[name] for name in names(value)]
            else:
                parts[key] = parse_part(value, masks)
        frames = [poses[name] for name in names(order.strip())]
        if (
            width != int(named[1])
            or len(frames) != int(named[2])
            or any(len(frame) != width for frame in frames)
        ):
            raise ValueError("Named frame dimensions do not match")
        return frames, {
            part: name.replace("_", " ").capitalize() for name, part in parts.items()
        }

    match = re.search(
        rf"const {re.escape(table)}:\s*\[DrawMultipleData;\s*(\d+)\]\s*=\s*\[(.*?)\];",
        source,
        re.S,
    )
    if not match or width < 1 or int(match[1]) % width:
        raise ValueError("Expected a fixed-width NPC draw table")
    entries = [parse_part(line) for line in match[2].strip().splitlines()]
    if len(entries) != int(match[1]):
        raise ValueError("Table size mismatch")
    return [entries[i : i + width] for i in range(0, len(entries), width)], {}


def match_oam(oam, start, frame):
    """Recover inherited flags and verify every draw, including its size."""
    if start < 0 or start + len(frame) > 128:
        raise ValueError("OAM range outside sprite memory")
    x, y, _, mask, _ = frame[0]
    ox, oy, _, flags = oam[start * 4 : start * 4 + 4]
    inherited = flags ^ mask
    for i, (dx, dy, tile, toggle, size) in enumerate(frame, start):
        high = oam[512 + i // 4] >> (2 * (i % 4)) & 3
        expected = (ox + dx - x, oy + dy - y, tile, inherited ^ toggle)
        if (
            tuple(oam[4 * i : 4 * i + 4]) != expected
            or high != (2 if size == 16 else 0)
            or not 0 <= expected[1] < 224
        ):
            raise ValueError(f"Visible frame mismatch at OAM entry {i}")
    return inherited


def check_pack(pack, tiles):
    for path in sorted((ROOT / "assets/chr").glob("*.json")):
        for block in json.loads(path.read_text())["blocks"]:
            if (block["source_kind"], block["source_pack"]) != ("sprite", pack):
                continue
            sheet = read_editable_chr_sheet(path.with_suffix(".png"), path)
            start = block["tile_start"]
            mask = (1 << block["source_bpp"]) - 1
            if [bytes(v & mask for v in t) for t in tiles] != sheet.tiles[
                start : start + 64
            ]:
                raise ValueError(f"VRAM differs from sprite pack {pack}")
            return path.with_suffix(".png").name
    raise ValueError(f"Missing CHR pack {pack}")


def build_review(table, width, seed, start):
    frames, labels = read_frames(table, width)
    data = seed.read_bytes()
    ppu = json.loads(data[0x32420:])
    if (ppu["obj_size"], ppu["obj_tile_adr2"], ppu["brightness"]) != (0, 0x5000, 15):
        raise ValueError("Expected 8/16 px objects at bank $5000 and full brightness")
    inherited = match_oam(data[0x30200:0x30420], start, frames[0])
    colors = struct.unpack_from("<256H", data, 0x30000)
    rows = [row for _, _, row in catalog()]
    rgb = [
        "#" + "".join(f"{((c >> s) & 31) * 255 // 31:02x}" for s in (0, 5, 10))
        for c in colors
    ]
    parts, packs, poses = {}, {}, []
    for frame in frames:
        ids = []
        for entry in frame:
            x, y, tile, mask, size = entry
            flags = inherited ^ mask
            slot, index = divmod(tile, 64)
            if not flags & 1 or (size == 16 and (index >= 48 or index % 16 == 15)):
                raise ValueError("Expected an area sprite within one pack")
            if slot not in packs:
                addr = 0x20000 + 2 * 0x5000 + slot * 2048
                tiles = decode_planar_tile_indices(data[addr : addr + 2048], 4)
                pack = data[0xC2FC + slot]
                packs[slot] = tiles, pack, check_pack(pack, tiles)
            tiles, pack, sheet = packs[slot]
            palette = (flags >> 1) & 7
            pixels = []
            used = set()
            for row in range(size):
                v = size - 1 - row if flags & 128 else row
                for col in range(size):
                    u = size - 1 - col if flags & 64 else col
                    value = tiles[index + 16 * (v // 8) + u // 8][8 * (v % 8) + u % 8]
                    if value:
                        used.add(value)
                    pixels.append(rgb[128 + 16 * palette + value] if value else None)
            if entry not in parts:
                parts[entry] = dict(
                    id=chr(65 + len(parts)),
                    label=labels.get(entry, ""),
                    tile=f"0x{tile:02X}",
                    x=x,
                    y=y,
                    size=size,
                    flags=flags,
                    palette=palette,
                    paletteNames=matching_names(rows, colors[128:], palette, used),
                    pixels=pixels,
                    sheet=sheet,
                    pack=pack,
                )
            ids.append(parts[entry]["id"])
        if ids not in poses:
            poses.append(ids)
    return dict(
        table=table,
        seed=seed.name,
        start=start,
        poses=poses,
        parts=list(parts.values()),
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--table", default="FLUTE_BOY_DRAW_FRAMES")
    parser.add_argument("--width", type=int, default=4)
    parser.add_argument("--seed", type=Path, default=SEEDS / "iter-474000.bin")
    parser.add_argument("--oam", type=int, default=116)
    parser.add_argument("--out", type=Path)
    args = parser.parse_args()
    review = build_review(args.table, args.width, args.seed, args.oam)
    out = args.out or ROOT / "target/sprite-review" / (args.table.lower() + ".html")
    out.parent.mkdir(parents=True, exist_ok=True)
    template = Path(__file__).with_suffix(".html").read_text()
    out.write_text(
        template.replace("__REVIEW__", json.dumps(review).replace("<", r"\u003c"))
    )
    print(out, review["poses"])


if __name__ == "__main__":
    main()
