#!/usr/bin/env python3
"""Build the sprite palette guide and match captured colors to Rust row names."""

from collections import Counter
from dataclasses import dataclass
from html import escape
from pathlib import Path
import re
import struct

from palette_json import bytes_from_palette, read_palette_json, rgb888_hex

ROOT = Path(__file__).resolve().parents[1]
SEEDS = ROOT / "target/logical-ledger/full-v2/seeds"
# Source asset, first color, row width, normal destination slots.
SOURCES = {
    "AreaPalette": ("sprite_aux1", 1, 7, (5, 6)),
    "MainPalette": ("main_spr", 1, 15, (1, 2, 3, 4)),
    "AccentPalette": ("sprite_aux3", 1, 7, (0, 7)),
    "EnvironmentPalette": ("misc_sprite_indoors", 9, 7, (0, 6, 7)),
}


@dataclass(frozen=True)
class Row:
    name: str
    first: int
    colors: tuple[int, ...]
    slots: tuple[int, ...]

    def matches(self, sprites, slot):
        start = slot * 16 + self.first
        return sprites[start : start + len(self.colors)] == self.colors


def catalog():
    """Keep the Rust discriminants authoritative and require complete asset coverage."""
    source = (ROOT / "crates/zelda3-palette/src/sprite.rs").read_text()
    for group, (asset, first, width, slots) in SOURCES.items():
        path = ROOT / f"assets/palettes/palette_{asset}.json"
        raw = bytes_from_palette(read_palette_json(path))
        rows = list(struct.iter_unpack(f"<{width}H", raw))
        body = source.split(f"pub enum {group} {{", 1)[1].split("}", 1)[0]
        entries = re.findall(r"^\s*(\w+)\s*=\s*(\d+),", body, re.M)
        if [int(i) for _, i in entries] != list(range(len(rows))):
            raise ValueError(f"{group} must name every row of {path.name} in order")
        for (variant, index), colors in zip(entries, rows):
            name = re.sub(r"(?<!^)([A-Z])", r" \1", variant).replace(" And ", " & ")
            if group == "MainPalette":
                name = name.replace(" ", " · ", 1)
                destinations = (slots[int(index) % 4],)
            else:
                destinations = slots
            yield group, int(index), Row(name, first, colors, destinations)


def matching_names(rows, sprites, slot, used):
    """Require an exact row and account for every opaque pixel in the part."""
    return [
        row.name
        for row in rows
        if slot in row.slots
        and used
        and used.issubset(range(row.first, row.first + len(row.colors)))
        and row.matches(sprites, slot)
    ]


def main():
    rows = list(catalog())
    counts = Counter()
    seeds = list(SEEDS.glob("iter-*.bin"))
    for seed in seeds:
        with seed.open("rb") as snapshot:
            snapshot.seek(0x30100)
            sprites = struct.unpack("<128H", snapshot.read(256))
        for _, _, row in rows:
            for slot in row.slots:
                if row.matches(sprites, slot):
                    counts[row, slot] += 1

    page = []
    for group, index, row in rows:
        if index == 0:
            asset, first, width, _ = SOURCES[group]
            page.append(
                f"<h2>{group.removesuffix('Palette')} colors</h2><p>palette_{asset}.json · Colors {first}–{first + width - 1}</p>"
            )
        active = "active" if group == "AreaPalette" and index == 3 else ""
        page.append(
            f'<article class="{active}"><span><small>{index:02d} &nbsp;</small> <b>{escape(row.name)}</b></span><div>'
        )
        for j, word in enumerate(row.colors, row.first):
            rgb = rgb888_hex(word)
            caption = f"{escape(row.name)} · color {j} · {rgb} · BGR555 0x{word:04x}"
            page.append(
                f'<button title="{caption}" aria-label="{caption}" style="background:{rgb}"></button>'
            )
        stats = (
            " &nbsp; ".join(f"Slot {slot} · {counts[row, slot]}" for slot in row.slots)
            if seeds
            else "No snapshots"
        )
        page.append(f"</div><small>{stats}</small></article>")
    template = Path(__file__).with_suffix(".html").read_text()
    out = ROOT / "target/sprite-review/palette-guide.html"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(
        template.replace("SEED_COUNT", str(len(seeds))).replace(
            "<!--ROWS-->", "\n".join(page)
        )
    )
    print(out)


if __name__ == "__main__":
    main()
