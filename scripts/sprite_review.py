#!/usr/bin/env python3
"""Build an offline sprite reviewer from Rust animation tables.

Use --all for automatic OAM matching and layout previews. The single-table
mode also checks area sprite tiles against the editable CHR sheet.
"""

from collections import defaultdict
import argparse
import json
from pathlib import Path
import re
import struct

from sprite_playback import add_playback, segments, write_coverage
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


def array_items(value):
    """Split one Rust array, preserving nested arrays and constructor arguments."""
    value = value.removeprefix("&")
    if not value.startswith("[") or not value.endswith("]"):
        raise ValueError(f"Expected an array: {value}")
    depth, start = 0, 1
    for i, char in enumerate(value[1:], 1):
        if char == "," and not depth or i == len(value) - 1:
            item = value[start:i].strip()
            if item:
                yield item
            start = i + 1
        elif char in "([":
            depth += 1
        elif char in ")]":
            depth -= 1
    if depth:
        raise ValueError("Unbalanced frame expression")


FRAME_TABLE = re.compile(
    r"const (\w+DRAW_FRAMES\w*):\s*\[(?:\[DrawMultipleData;\s*(\d+)\]|&\[DrawMultipleData\]);\s*(\d+)\]\s*=\s*\w+\s*\{(.*?)\}\s*;",
    re.S,
)


def animation_tables():
    for path in sorted((ROOT / "crates/zelda3/src").rglob("*.rs")):
        for match in FRAME_TABLE.finditer(path.read_text()):
            yield match[1], match


def named_rows(match):
    """Read shared part declarations and ordered pose names from sprite_frames!."""
    rows = re.sub(r"//[^\n]*", "", match[4]).strip()
    bindings = []
    if rows.startswith("@parts"):
        shared, rows = rows.split("}", 1)
        bindings = shared.partition("{")[2].strip().rstrip(";").split(";")
    poses = {}
    for item in array_items("[" + rows + "]"):
        name, separator, value = item.partition("=>")
        name = name.strip()
        if not separator or not name.isidentifier() or name in poses:
            raise ValueError(f"Invalid pose in {match[1]}: {item}")
        poses[name] = value.strip()
    return bindings, poses


def frame_names(match):
    _, poses = named_rows(match)
    return [
        "unidentified"
        if name.startswith("Unknown")
        else re.sub(r"(?<!^)(?=[A-Z])", " ", name.removesuffix("Repeat")).lower()
        for name in poses
    ]


def parse_animation(match, width=None):
    table, fixed, count, _ = match.groups()
    bindings, rows = named_rows(match)
    parts, poses, masks = {}, {}, {}

    def pose(value):
        if value in poses:
            return poses[value]
        return [
            parts[item] if item in parts else parse_part(item, masks)
            for item in array_items(value)
        ]

    for binding in bindings:
        assignment = re.fullmatch(
            r"\s*(?:let|const)\s+(\w+)(?:: (?:&\[DrawMultipleData\]|DrawMultipleData))?\s*=\s*(.*?)\s*",
            binding,
            re.S,
        )
        if not assignment:
            raise ValueError(f"Unsupported binding: {binding}")
        key, value = assignment.groups()
        if value.isdecimal():
            masks[key] = int(value)
        elif value.startswith(("[", "&[")):
            poses[key] = pose(value)
        else:
            parts[key] = parse_part(value, masks)
    frames = [pose(item) for item in rows.values()]
    if len(frames) != int(count) or any(
        not frame
        or (fixed and len(frame) != int(fixed))
        or (width is not None and len(frame) != width)
        for frame in frames
    ):
        raise ValueError(f"Frame dimensions do not match {table}")
    return frames, {
        part: name.replace("_", " ").capitalize() for name, part in parts.items()
    }


def read_frames(table, width=None):
    for name, match in animation_tables():
        if name == table:
            return parse_animation(match, width)

    # Older flat NPC tables still require an explicit width.
    source = TABLES.read_text()
    match = re.search(
        rf"const {re.escape(table)}:\s*\[DrawMultipleData;\s*(\d+)\]\s*=\s*\[(.*?)\];",
        source,
        re.S,
    )
    if not match or not width or width < 1 or int(match[1]) % width:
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


def standard_objects(data):
    ppu = json.loads(data[0x32420:])
    return (
        ppu["obj_size"],
        ppu["obj_tile_adr1"],
        ppu["obj_tile_adr2"],
        ppu["brightness"],
    ) == (0, 0x4000, 0x5000, 15)


def captured_parts(data, inherited, strict):
    """Resolve parts against the same VRAM and CGRAM for every pose."""
    colors = struct.unpack_from("<256H", data, 0x30000)
    rows = [row for _, _, row in catalog()]
    rgb = [
        "#" + "".join(f"{((c >> s) & 31) * 255 // 31:02x}" for s in (0, 5, 10))
        for c in colors
    ]
    banks, sheets = {}, {}

    def resolve(tile, mask, size):
        flags = inherited ^ mask
        bank = 0x5000 if flags & 1 else 0x4000
        if bank not in banks:
            addr = 0x20000 + 2 * bank
            banks[bank] = decode_planar_tile_indices(data[addr : addr + 8192], 4)
        tiles = banks[bank]
        pack, sheet = None, f"VRAM ${bank:04X}"
        if strict:
            slot, index = divmod(tile, 64)
            if bank != 0x5000 or (size == 16 and (index >= 48 or index % 16 == 15)):
                raise ValueError("Expected an area sprite within one pack")
            pack = data[0xC2FC + slot]
            if slot not in sheets:
                sheets[slot] = check_pack(pack, tiles[slot * 64 : (slot + 1) * 64])
            sheet = sheets[slot]
        palette = (flags >> 1) & 7
        pixels = []
        used = set()
        for row in range(size):
            v = size - 1 - row if flags & 128 else row
            for col in range(size):
                u = size - 1 - col if flags & 64 else col
                # The two nibbles of a sprite tile number wrap independently.
                index = ((tile + 16 * (v // 8)) & 0xF0) | ((tile + u // 8) & 15)
                value = tiles[index][8 * (v % 8) + u % 8]
                if value:
                    used.add(value)
                pixels.append(rgb[128 + 16 * palette + value] if value else None)
        return dict(
            flags=flags,
            palette=palette,
            paletteNames=matching_names(rows, colors[128:], palette, used),
            pixels=pixels,
            sheet=sheet,
            pack=pack,
        )

    return resolve


def review_data(
    table, frames, labels, seed=None, start=None, matched=None, strict=False
):
    resolve = None
    if seed is not None:
        data = seed.read_bytes()
        if not standard_objects(data):
            raise ValueError("Expected standard 8/16 px objects and full brightness")
        if matched is None or not 0 <= matched < len(frames) or start is None:
            raise ValueError("Expected a valid frame and OAM index")
        inherited = match_oam(data[0x30200:0x30420], start, frames[matched])
        resolve = captured_parts(data, inherited, strict)
    parts, poses, sequence = {}, [], []
    for frame in frames:
        ids = []
        for entry in frame:
            if entry not in parts:
                x, y, tile, mask, size = entry
                part = dict(
                    id=chr(65 + len(parts))
                    if len(parts) < 26
                    else f"P{len(parts) + 1}",
                    label=labels.get(entry, ""),
                    tile=f"0x{tile:02X}",
                    x=x,
                    y=y,
                    size=size,
                    mask=mask,
                    flags=None,
                    palette=None,
                    paletteNames=[],
                    pixels=[],
                    sheet=None,
                    pack=None,
                )
                if resolve:
                    part.update(resolve(tile, mask, size))
                parts[entry] = part
            ids.append(parts[entry]["id"])
        if ids not in poses:
            poses.append(ids)
        sequence.append(poses.index(ids))
    return dict(
        table=table,
        seed=seed.name if seed else None,
        start=start,
        matched=matched,
        sequence=sequence,
        poses=poses,
        parts=list(parts.values()),
    )


def build_review(table, width, seed, start, frame=0):
    frames, labels = read_frames(table, width)
    return review_data(table, frames, labels, seed, start, frame, strict=True)


def all_reviews():
    animations = {}
    by_tile = defaultdict(list)
    for name, match in animation_tables():
        if name in animations:
            raise ValueError(f"Duplicate animation table {name}")
        frames, labels = parse_animation(match)
        animations[name] = (frames, labels)
        for i, frame in enumerate(frames):
            # A single tile is too ambiguous for automatic discovery.
            if len(set(frame)) >= 2:
                by_tile[frame[0][2]].append((name, i, frame))
    hits = {}
    for path in sorted(SEEDS.glob("iter-*.bin")):
        data = path.read_bytes()
        if not standard_objects(data):
            continue
        oam = data[0x30200:0x30420]
        for start in range(128):
            if oam[start * 4 + 1] >= 224:
                continue
            for name, i, frame in by_tile[oam[start * 4 + 2]]:
                if name in hits:
                    continue
                try:
                    match_oam(oam, start, frame)
                except ValueError:
                    continue
                hits[name] = (path, start, i)
    return {
        name: review_data(name, *animations[name], *hits.get(name, ()))
        for name in sorted(animations)
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--all", action="store_true", help="Browse every typed animation table"
    )
    parser.add_argument(
        "--trace",
        type=Path,
        help="Full --sprite-trace directory from the parallel ledger",
    )
    parser.add_argument("--table", default="FLUTE_BOY_DRAW_FRAMES")
    parser.add_argument("--width", type=int)
    parser.add_argument("--frame", type=int, default=0)
    parser.add_argument("--seed", type=Path, default=SEEDS / "iter-474000.bin")
    parser.add_argument("--oam", type=int, default=116)
    parser.add_argument("--out", type=Path)
    args = parser.parse_args()
    if args.trace:
        review = {
            name: dict(review_data(name, *parse_animation(m)), names=frame_names(m))
            for name, m in sorted(animation_tables())
        }
        add_playback(review, segments(args.trace))
        print(
            sum(bool(t["clips"]) for t in review.values()),
            "of",
            len(review),
            "tables with playback",
        )
    elif args.all:
        review = all_reviews()
        print(
            sum(bool(item["seed"]) for item in review.values()),
            "of",
            len(review),
            "tables matched OAM",
        )
    else:
        review = build_review(args.table, args.width, args.seed, args.oam, args.frame)
    filename = "animations" if args.all or args.trace else args.table.lower()
    out = args.out or ROOT / "target/sprite-review" / (filename + ".html")
    out.parent.mkdir(parents=True, exist_ok=True)
    if args.trace:
        write_coverage(review, out.with_suffix(".tsv"))
    template = Path(__file__).with_suffix(".html").read_text()
    out.write_text(
        template.replace(
            "__REVIEW__",
            json.dumps(review, separators=(",", ":")).replace("<", r"\u003c"),
        )
    )
    print(out)


if __name__ == "__main__":
    main()
