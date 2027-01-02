# Private dungeon sources

Edit [rooms](rooms/) and [shared](shared/) here. The [index](world.json) maps
each room ID to its file. Keep these extracted sources private. The tracked
compatibility manifest preserves byte allocations and pins the local pack shell
by hash. The game still loads compiled assets. Editing JSON alone does not
change a running game.

## Prepare a fresh checkout

From the repository root, use the matching local base pack to restore the
ignored shell once. The shell contains the non-map assets. If needed, first
run `target/parity/zelda3 --dump-asset-pack target/map-base.dat` using a
stock build with the original local assets.

```sh
cargo build --profile parity -p zelda3-map-tools --bin dungeon-project
target/parity/dungeon-project export --base-pack target/map-base.dat --out target/maps-bootstrap
cp target/maps-bootstrap/compatibility/pack-shell.bin assets/maps/compatibility/
target/parity/dungeon-project validate --project assets/maps
```

Use a fresh export directory. Copy only the shell. Replacing the room or
shared files with an export would discard edits.

## Review and compile

```sh
target/parity/dungeon-project connections --project assets/maps > target/connections.tsv
target/parity/dungeon-project build --project assets/maps --out target/maps-edited.dat
```

Choose a new output filename for each build. See the
[editing guide](../../docs/assets/portable-dungeon-projects.md) for shared
records, door pairs, Tiled edits and allocation limits.
