#!/usr/bin/env python3
"""Draw each handled room ID with the Rust loader, then preview it using local ledger graphics."""

import base64
import io
import json
import os
from pathlib import Path
import struct
import subprocess
import tempfile

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "target/room-object-review"
SEEDS = ROOT / "target/logical-ledger/full-v2/seeds"
FAMILIES = {1: "Sized", 2: "Fixed", 3: "Extended", 4: "Door"}


def export(path):
    build = subprocess.check_output([
        "cargo", "build", "--profile", "parity", "--target-dir", "target",
        "-p", "zelda3-bin", "--message-format=json",
    ], cwd=ROOT, text=True)
    packs = [Path(event["out_dir"]) / "zelda3_assets.dat"
             for event in map(json.loads, build.splitlines())
             if event["reason"] == "build-script-executed" and "zelda3-bin" in event["package_id"]]
    pack, = packs
    subprocess.run([
        "cargo", "test", "-p", "zelda3", "--lib", "export_room_object_previews", "--", "--ignored",
    ], cwd=ROOT, check=True, env=dict(os.environ, ROOM_OBJECT_PACK=str(pack),
                                    ROOM_OBJECT_OUTPUT=str(path)))


def rooms():
    for seed in sorted(SEEDS.glob("iter-*.bin"), key=lambda p: int(p.stem[5:])):
        data = seed.read_bytes()
        if data[16:18] != bytes([7, 0]) or len(data) <= 0x32420:
            continue
        layers = json.loads(data[0x32420:])["bg_layer"]
        # BG2 precedes BG1 in the WRAM projection and in the Rust export.
        bases = [layers[i]["tile_adr"] * 2 for i in (1, 0)]
        yield seed.stem, data[0x2000:0x6000], data[0x20000:0x30200], bases


def contains(pattern, tilemap):
    """Match all nonzero words at a common origin, without wrapping rows."""
    x0, y0, first = pattern[0]
    anchor = struct.pack("<H", first)
    start = 0
    while (pos := tilemap.find(anchor, start)) >= 0:
        start = pos + 1
        if pos % 2:
            continue
        dx, dy = pos // 2 % 64 - x0, pos // 128 - y0
        if all(0 <= x + dx < 64 and 0 <= y + dy < 64 and
               struct.unpack_from("<H", tilemap, (y + dy) * 128 + 2 * (x + dx))[0] == word
               for x, y, word in pattern):
            return True
    return False


def picture(pattern, graphics, base):
    colors = struct.unpack_from("<128H", graphics, 65536)
    left = min(x for x, _, _ in pattern)
    top = min(y for _, y, _ in pattern)
    width = max(x for x, _, _ in pattern) + 1 - left
    height = max(y for _, y, _ in pattern) + 1 - top
    image = Image.new("RGBA", (width * 8, height * 8))
    for x, y, word in pattern:
        address = (base + 32 * (word & 1023)) % 65536
        palette = ((word >> 10) & 7) * 16
        for row in range(8):
            offset = address + 2 * (7 - row if word & 0x8000 else row)
            planes = [graphics[offset + i] for i in (0, 1, 16, 17)]
            for col in range(8):
                bit = col if word & 0x4000 else 7 - col
                pixel = sum(((plane >> bit) & 1) << i for i, plane in enumerate(planes))
                if pixel:
                    color = colors[palette + pixel]
                    rgb = tuple(((color >> shift) & 31) * 255 // 31 for shift in (0, 5, 10))
                    image.putpixel(((x-left)*8 + col, (y-top)*8 + row), rgb + (255,))
    return image


def footprint(pattern):
    """Show the written cells even when their graphics are transparent."""
    left = min(x for x, _, _ in pattern)
    top = min(y for _, y, _ in pattern)
    size = max(x for x, _, _ in pattern) - left + 1, max(y for _, y, _ in pattern) - top + 1
    image = Image.new("RGBA", (size[0] * 4, size[1] * 4))
    draw = ImageDraw.Draw(image)
    for x, y, _ in pattern:
        dx, dy = (x - left) * 4, (y - top) * 4
        draw.rectangle((dx, dy, dx + 2, dy + 2), fill="#a8dacf")
    return image


def preview(pattern, layer, snapshots):
    # Match on the same layer first. Many patterns are drawn on either layer.
    for plane in (layer, 1 - layer):
        for seed, maps, graphics, bases in snapshots:
            if contains(pattern, maps[plane*8192:(plane+1)*8192]):
                image = picture(pattern, graphics, bases[plane])
                if image.getbbox():
                    status = "pattern match" if plane == layer else "other layer match"
                    return image, seed, status

    # Choose a sample with as many distinct nonblank tiles as possible.
    indices = {word & 1023 for _, _, word in pattern}
    def score(snapshot):
        _, _, graphics, bases = snapshot
        addresses = ((bases[layer] + 32 * i) % 65536 for i in indices)
        return sum(graphics[a:a+32] != bytes(32) for a in addresses)

    best = max(snapshots, key=score)
    if score(best):
        seed, _, graphics, bases = best
        return picture(pattern, graphics, bases[layer]), seed, "sample tileset"
    return footprint(pattern), "", "transparent · layout only"


def catalog(path):
    snapshots = list(rooms())
    if not snapshots:
        raise SystemExit("No indoor ledger seeds found")
    cards = []
    rows = ["subtype\tid\tbehavior\tsource_or_door_word\tlayer\tseed\tpreview"]
    with path.open("rb") as data:
        for line in path.with_suffix(".tsv").read_text().splitlines():
            family, code, name, source = line.split("\t")
            subtype = int(family)
            if data.read(2) != bytes([subtype, int(code, 16)]):
                raise ValueError("Object export and labels differ")
            figures = []
            for layer in range(2):
                pattern = [(i % 64, i // 64, word)
                           for i, word in enumerate(struct.unpack("<4096H", data.read(8192))) if word]
                if not pattern:
                    continue
                image, seed, status = preview(pattern, layer, snapshots)
                label = f"BG{2-layer}"
                rows.append(f"{line}\t{label}\t{seed}\t{status}")
                caption = f"{label} · {status} · {seed}"
                png = io.BytesIO()
                image.save(png, format="PNG")
                src = base64.b64encode(png.getvalue()).decode()
                figures.append(f'<figure><img width="{image.width*3}" src="data:image/png;base64,{src}" alt="{name} {label}"><figcaption>{caption}</figcaption></figure>')
            if not figures:
                status = "no draw" if name == "Unused" else "empty in sample"
                if subtype == 4 and code == "06":
                    status = "unsupported entrance helper"
                rows.append(f"{line}\t-\t-\t{status}")
                figures.append(f"<p>{status}</p>")
            note = " · event enabled" if name == "ConditionalBlock8x8" else ""
            field = "room word" if subtype == 4 else "source"
            cards.append(f'<article data-family="{family}"><small>{FAMILIES[subtype]} · {family}/0x{code} · {field} 0x{source}{note}</small><h2>{name}</h2>{"".join(figures)}</article>')
        if data.read(1) or len(cards) != 408 + 38 * 4 * 2:
            raise ValueError("Incomplete object inventory")
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / "objects.tsv").write_text("\n".join(rows) + "\n")
    (OUT / "objects.html").write_text(PAGE.replace("<!--cards-->", "\n".join(cards)))
    print(OUT / "objects.html")


PAGE = """<!doctype html><meta charset="utf-8"><meta name="viewport" content="width=device-width">
<title>Dungeon object catalog</title>
<style>
body{background:#10181e;color:#f6f4ea;font:16px system-ui;margin:3vw}h1{letter-spacing:-1px}
nav{position:sticky;top:0;padding:12px 0;background:#10181e;display:flex;gap:10px;align-items:center;flex-wrap:wrap}
input,select{padding:10px;font:inherit;border-radius:6px;border:0}
main{display:grid;grid-template-columns:repeat(auto-fill,minmax(min(100%,275px),1fr));gap:14px}
article{background:#1e2c35;padding:16px;border-radius:10px;overflow-wrap:anywhere}
h2{font-size:18px;margin:6px 0 12px}figure{margin:8px 0;text-align:center;background:#111b21;padding:12px}
img{image-rendering:pixelated;max-width:100%;max-height:240px;object-fit:contain;cursor:zoom-in}
img.large{max-height:none;cursor:zoom-out}small,figcaption{font:12px monospace;color:#a8dacf}
p{max-width:80ch;line-height:1.5}figcaption{margin-top:8px}
</style>
<h1>Dungeon object catalog</h1>
<p>Each ID is drawn in isolation with size fields 0 and 1. Names describe behavior or geometry.
A pattern match locates the nonzero tile words in a recorded indoor layer.
Mint grids show the layout of transparent tiles. Sample tilesets are
illustrative and may show different graphics or colors. Source is the table offset.
Door samples use position 1 in every direction with the open flags cleared or set.
Some combinations never occur in rooms or ignore the flag. Code 0x06 is unsupported.
Layers are cropped independently. Click an image to expand tall previews.</p>
<nav><input type="search" aria-label="Filter objects" placeholder="Name, ID, source or seed">
<select aria-label="Encoding"><option value="">All encodings</option><option value="1">Sized</option>
<option value="2">Fixed</option><option value="3">Extended</option><option value="4">Door</option></select><output></output></nav>
<main><!--cards--></main>
<script>
const query=document.querySelector('input'),family=document.querySelector('select');
function filter(){
 let total=0;
 for(const card of document.querySelectorAll('article')){
  card.hidden=(family.value && card.dataset.family!==family.value)||
    !card.textContent.toLowerCase().includes(query.value.trim().toLowerCase());
  if(!card.hidden)total++;
 }
 document.querySelector('output').textContent=total+' of '+document.querySelectorAll('article').length;
}
query.oninput=family.onchange=filter;filter();
document.onclick=e=>{if(e.target.tagName==='IMG')e.target.classList.toggle('large')};
</script>"""


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as folder:
        output = Path(folder) / "objects.bin"
        export(output)
        catalog(output)
