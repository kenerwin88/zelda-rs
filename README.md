# zelda3-rs

Rust port of [zelda3](https://github.com/snesrev/zelda3) -- a
reverse-engineered re-implementation of *The Legend of Zelda: A Link to the
Past* in C.

Parity checks are Rust-first and Snes9x-anchored.
The repo does not require a live external oracle checkout for parity.

This repository does not include a ROM, generated game assets, or packaged
binaries. Builders must provide their own legally obtained USA ROM when running
asset generation, lockstep, replay, or oracle commands.

Clone with submodules:

```bash
git clone --recurse-submodules <repo-url>
cd zelda3-rs
```

## Status

See [PROGRESS.md](PROGRESS.md) for what's built, what's stubbed, and where to
pick up next session.

See [docs/PORTING_MAP.md](docs/PORTING_MAP.md) for the C-to-Rust module/function
ledger used to work through the remaining port systematically.

See [GOALS.md](GOALS.md) for the rewrite plan and the approach (hybrid:
faithful port first to keep the byte-for-byte verification oracle working,
then refactor toward idiomatic Rust once each piece is verified green).

## Quick start

```bash
cargo fmt --all -- --check
cargo check -p snes -p zelda3 -p platform -p renderer -p assets
cargo test -p snes -p zelda3 -p platform -p renderer -p assets
python3 scripts/create_ci_assets.py --out-dir "$PWD/target/ci-assets/zelda3_assets"
ZELDA3_ASSETS_DIR="$PWD/target/ci-assets/zelda3_assets" cargo check -p zelda3-bin
ZELDA3_ROM=/path/to/zelda3.sfc cargo build -p zelda3-bin --release
./target/release/zelda3         # the game: lagless, no ROM needed at runtime
./target/release/zelda3 --rom-timing [<path-to-zelda3.sfc>]  # cartridge frame timing (parity oracle)
```

CI runs ROM-free package checks and builds `zelda3-bin` against generated
placeholder assets. Those placeholder assets only prove the binary build and
smoke path; playable asset generation and parity checks still need a local ROM
and saved route artifacts.

## Generated Assets

The [private dungeon sources](assets/maps/README.md) live in `assets/maps/`.
The Rust [portable dungeon project workflow](docs/assets/portable-dungeon-projects.md)
exports 320 named room files, shared resources and a room index. Inspect door
pairs with `dungeon-project connections` and rebuild byte-exact stock packs
without the original map data. Use `dungeon-project --help`
after building `zelda3-map-tools`.

For standard Tiled `.tmj` dungeon maps with byte-exact vanilla compilation,
see [Tiled dungeon maps](docs/assets/tiled-dungeon-maps.md). Build the standalone
Rust tools with `cargo build -p zelda3-map-tools`; run `target/debug/dungeon-tiled`
or `target/debug/dungeon-room` with `--help` for commands.
The optional `--features preview` build adds room artwork and collision overlays.
The [native map migration plan](docs/assets/native-map-format.md) describes how
modern room definitions will become the canonical sources and runtime model.

For the experimental lossless dungeon-room exporter/compiler and isolated
playtest workflow, see [Dungeon room authoring](docs/assets/dungeon-room-authoring.md).
Its first version supports position edits within existing room allocations.

The playable binary embeds the split files under `generated/zelda3_assets/`.
That directory is gitignored, so every builder must provide their own USA ROM
when creating the binary.

Generate the assets explicitly:

```bash
python3 scripts/extract_assets.py --rom /path/to/zelda3.sfc
cargo build -p zelda3-bin --release
```

Or let Cargo generate them during the binary build:

```bash
ZELDA3_ROM=/path/to/zelda3.sfc cargo build -p zelda3-bin --release
```

The extractor writes:

```text
generated/zelda3_assets/
  manifest.json
  asset_signature.bin
  asset_key_signature.bin
  assets/
    000-kSoundBank_intro.bin
    001-kSoundBank_indoor.bin
    ...
    164-kSomeTileAttr.bin
  images/
    057-kLinkGraphics.png
    064-kSprGfx.png
    065-kBgGfx.png
    066-kOverworldMapGfx.png
    ...
```

Cargo repacks those split files into a temporary asset blob under `target/`
while compiling, then embeds that blob in the executable. The generated folder
does not contain `zelda3_assets.dat`. The `.bin` files are the runtime assets;
the PNG files are previews for graphics assets and are not used by the runtime.

For CI or fresh-clone build checks without a ROM, create placeholder assets:

```bash
python3 scripts/create_ci_assets.py --out-dir "$PWD/target/ci-assets/zelda3_assets"
ZELDA3_ASSETS_DIR="$PWD/target/ci-assets/zelda3_assets" cargo check -p zelda3-bin
ZELDA3_ASSETS_DIR="$PWD/target/ci-assets/zelda3_assets" cargo run -p zelda3-bin -- --standalone-smoke 2
```

These files are zero-filled fixtures for build coverage. They are not playable
assets and should stay under `target/`.

The extractor writes a manifest with the source ROM SHA-1, per-asset sizes, and
per-asset SHA-1 values, plus the generated preview image list. It delegates
extraction to an external extractor compatible with `assets/restool.py`; pass
`--asset-source /path/to/extractor-root` if your source tree is in a
non-default location.

## Automatic Parity

Run the combined behavior/render/audio oracle driver:

```bash
python3 scripts/full_parity.py --rom /path/to/zelda3.sfc
```

For the complete 155,384-frame Snes9x route, its proof contract, and local
checkpoint retention policy, see
[docs/parity/canonical-route.md](docs/parity/canonical-route.md).

The default driver runs the Rust lockstep behavior/render and waveform checks against
the provided ROM path.

For the live external-emulator check, pass `--with-snes9x`. On macOS arm64,
this downloads the Snes9x Libretro core into `external/snes9x-libretro/local/`
if no core is found. Override it with
`SNES9X_LIBRETRO_CORE=/path/to/snes9x_libretro.dylib`, `--snes9x-core`, or
`--no-install-snes9x`. The gate feeds the same controller word to Snes9x and
the Rust engine once per game frame, scans the full requested route, and writes
a replayable receipt under `target/parity/snes9x-session/`. It also runs an
exact local-APU waveform companion gate; use `--no-snes9x-exact-apu` only when
you intentionally want the production timing comparison alone.

To turn a manual failure into a deterministic route, record a normal play
session and replay it through both engines:

```bash
ZELDA3_RECORD_INPUT_SESSION="$PWD/target/manual-pot-route" \
  cargo run -p zelda3-bin -- --rom-timing /path/to/zelda3.sfc

python3 scripts/replay_snes9x_session.py \
  target/manual-pot-route \
  --rom /path/to/zelda3.sfc
```

The capture flushes `live_inputs.jsonl` while the game is running and writes
the compact `input.txt`, initial SRAM, and initial Rust state when play ends.
The Snes9x replay records core/ROM hashes, core version, every audio callback
boundary, cumulative waveform hashes, video mismatch ranges, initial/final
Snes9x states, and a `replay.sh`. The replay refuses a ROM or core whose SHA-256
no longer matches the capture. It never performs moving or per-frame alignment.

The optional Mesen2 runner expects the local app under
`external/mesen2-oracle/local/` unless `--mesen-runner` is supplied.

The no-argument binary path uses embedded generated assets and does not read a ROM
at runtime. Explicit ROM, replay, and compare commands still load the ROM and look
for `zelda3_assets.dat` next to the ROM or in the current working directory.
so parity work can keep comparing against original-ROM behavior.

## Steam Deck Packaging

Build a Deck-ready Linux package on Steam Deck, SteamOS, or another Linux x86_64
machine:

```bash
ZELDA3_ROM=/path/to/zelda3.sfc scripts/package_steamdeck.sh
```

The script builds `zelda3-bin`, verifies the embedded no-ROM runtime with
`--standalone-smoke`, verifies SRAM write/read behavior with `--sram-smoke`, and
writes `dist/zelda3-steamdeck/` plus `dist/zelda3-steamdeck.tar.gz`. The package
includes `zelda3`, `run-zelda3.sh`, `install-to-desktop-mode.sh`,
`verify-on-deck.sh`, `zelda3-rs.desktop`, `zelda3-rs.svg`, `README.txt`,
`package-manifest.txt`, and `CHECKSUMS.sha256`.

Add `dist/zelda3-steamdeck/zelda3-rs.desktop` as a Non-Steam Game, or launch
`run-zelda3.sh` directly. The wrapper enables `ZELDA3_STEAMDECK=1`,
`ZELDA3_FULLSCREEN=1`, defaults `ZELDA3_VIEWPORT_SCALE=fit` and
`WGPU_BACKEND=vulkan`, and stores SRAM under
`${XDG_DATA_HOME:-$HOME/.local/share}/zelda3-rs/saves` unless
`ZELDA3_SAVE_DIR` is set.

On a Deck, `install-to-desktop-mode.sh` copies the package to
`${XDG_DATA_HOME:-$HOME/.local/share}/zelda3-rs/app` and writes
`${XDG_DATA_HOME:-$HOME/.local/share}/applications/zelda3-rs.desktop`; add that
desktop entry as a Non-Steam Game.

The native host supports keyboard input and gamepad input. Deck controls map to
SNES controls as: A/B/X/Y to A/B/X/Y, D-pad and left stick to movement, Menu to
Start, View to Select, and L1/R1/L2/R2 to L/R. Set `ZELDA3_DISABLE_GAMEPAD=1` to
force keyboard-only input.

Optional presentation effects run after the fixed 256x224 game render and do
not change the offscreen parity/readback path. They default to off. Set
`ZELDA3_PRESENTATION=sharp` or `crt` to change the final surface blit.
Enhanced presentation modes also add a subtle bright-pass bloom and color grade.
Set `ZELDA3_LIGHTING=ambient|dynamic` for presentation-only darkening; dynamic
mode adds dungeon-aware ambient darkness plus a small capped point-light list
from visible flame/spark/magic-like OBJ tiles, falling back to bright OBJ
palettes for unclassified effects, and composites those lights through a coarse
16x14 radial light mask. Set `ZELDA3_SHADOWS=raycast` for presentation-only
vignette shadowing that samples a coarse 16x14 occluder mask derived from
high-priority BG tile metadata and softens ray edges with multi-tap sampling.
Leaving these unset preserves the vanilla presentation.
During native play, F6 cycles presentation mode, F7 cycles lighting mode, and F8
cycles shadow mode. The changed mode is shown briefly in the top-left corner.

Normal play writes a text crash report with the panic, backtrace, frame, input,
failing stage, and state diagnostics without copying the game state every frame.
For a reproducible pre-frame crash checkpoint, opt in with
`ZELDA3_DEBUG_CRASH_SNAPSHOT=1 cargo run --release -p zelda3-bin`.
This adds a full state copy each frame and requires the `parity-debug` feature
(enabled by default). Without it, state diagnostics describe the state after
the panic and are not a replay checkpoint.

### Host Menu

The native frontend opens an LTTP-styled host menu before the game starts.
During play, press `ESC` to pause the game and open the same menu. Gameplay
state stops advancing while the menu is open; currently playing music continues
softly. The Video tab cycles presentation, lighting, shadows, and viewport
scaling. The Controls tab shows keyboard/gamepad references and can reset all
runtime presentation settings to defaults. F6/F7/F8 remain shortcuts for
presentation, lighting, and shadows.

The Developer Map starts with verified route bookmarks and curated presets.
Verified route bookmarks load the combined route save and return control at the
bookmark frame. Unverified overworld screens and dungeon rooms are shown as
locked until their initialization paths are tested.

Art sidecars are opt-in with `ZELDA3_ART_SIDECARS=/path/to/manifest.json`.
`rgba` entries are decoded, packed, and uploaded into a presentation-side
override atlas texture that can replace matching BG tile pixels; `normal` and
`depth` entries are decoded for the later enhanced-material path.
The manifest declares per-tile sidecar paths:

```json
{
  "tiles": [
    {
      "tile": 42,
      "normal": "normals/002a.png",
      "depth": "depth/002a.png",
      "rgba": "rgba/002a.png"
    }
  ]
}
```

Leaving `ZELDA3_ART_SIDECARS` unset keeps the palette-index renderer and
presentation path unchanged.

To validate an existing package folder:

```bash
scripts/verify_steamdeck_package.sh dist/zelda3-steamdeck
```

On Linux this runs the packaged launcher's embedded-runtime smoke test, SRAM
write/read smoke test, verifies `CHECKSUMS.sha256`, and captures `ldd` output in
`dist/zelda3-steamdeck/ldd.txt`. Set `STEAMDECK_FRONTEND_SMOKE=1` on a Deck or
SteamOS desktop session to also open the native frontend for a bounded render
smoke.

From macOS, use Docker Desktop or Colima to run the Linux x86_64 package flow:

```bash
scripts/verify_steamdeck_linux_container.sh
```

That script builds inside a current stable `linux/amd64` Rust container,
installs the Linux `libudev`, ALSA, and Opus build dependencies needed by the
gamepad, audio, and codec dependency stack, runs
`scripts/package_steamdeck.sh` with the release profile, and writes the package
under `target/steamdeck-linux-container/`. Set `PROFILE=debug` only when you
want a faster diagnostic package.

If the Deck is reachable over SSH, copy the tarball and run the on-device smoke
suite with:

```bash
STEAMDECK_HOST=deck@steamdeck scripts/verify_steamdeck_remote.sh
```

On the Deck, enable SSH from Desktop Mode with:

```bash
passwd
sudo systemctl enable --now sshd
hostname -I
```

Then use the reported IP if `steamdeck` does not resolve from the development
machine:

```bash
STEAMDECK_HOST=deck@192.168.x.y scripts/verify_steamdeck_remote.sh
```

Set `STEAMDECK_SSH_OPTS='-o ConnectTimeout=10'` to pass extra `ssh`/`scp`
options through the verifier.

The remote verifier extracts the package on the Deck and runs
`./verify-on-deck.sh`, which records system details, verifies package checksums,
the no-ROM runtime smoke, the SRAM smoke, and the frontend smoke when a
graphical session is available. The Deck-side verifier also tries to discover
the logged-in Wayland or X11 session from SSH, so Desktop Mode verification can
exercise the native frontend even when `WAYLAND_DISPLAY`/`DISPLAY` were not
inherited by the SSH shell.

## Local Git Hooks

Install the tracked hooks when your checkout has the local parity dependencies:

```bash
scripts/install_hooks.sh
```

The pre-commit hook runs RAM readability guardrails, builds the parity replay
binary, runs a standalone smoke, checks Rust output against the committed
`parity-golden` Merkle/rollup fingerprints, and runs a self-ratcheting
Snes9x parity gate against `routes/clean` by default.

Set `ZELDA3_PRECOMMIT_SKIP_SNES9X=1` to skip the Snes9x gate (for quick
local commits). Tune the ratchet with `ZELDA3_PRECOMMIT_STEP`,
`ZELDA3_PRECOMMIT_INITIAL_CHECK`, and `ZELDA3_PRECOMMIT_MAX_FRAMES`.

## Fixtures

The repository tracks two non-ROM binary fixtures used by parity checks:

- `saves/zelda3-combined-route.sav`
- `scripts/inputs/tas-us-full-completion-smv.sram`

See [docs/fixtures.md](docs/fixtures.md) for what those files are and which
local build artifacts should stay out of git.

## License

This project is licensed under the MIT license. See [LICENSE.txt](LICENSE.txt).

See [NOTICE.md](NOTICE.md) for upstream attribution and repository artifact
policy.

## macOS Distribution Signing

Build a signed macOS zip with:

```bash
scripts/package_macos.sh
```

By default this uses ad-hoc signing (`SIGN_IDENTITY=-`), which is useful for
local verification but does not identify a trusted developer to other Macs. For
real distribution outside the Mac App Store, install a Developer ID Application
certificate and pass its identity:

```bash
SIGN_IDENTITY="Developer ID Application: Your Name (TEAMID)" \
  scripts/package_macos.sh
```

To submit the signed zip to Apple's notary service, first store notarytool
credentials in Keychain, then pass that profile name:

```bash
xcrun notarytool store-credentials zelda3-notary

SIGN_IDENTITY="Developer ID Application: Your Name (TEAMID)" \
NOTARY_PROFILE=zelda3-notary \
  scripts/package_macos.sh
```

The script writes `dist/zelda3-macos-<arch>/zelda3` and
`dist/zelda3-macos-<arch>.zip`, verifies the code signature, and notarizes the
zip when `NOTARY_PROFILE` is set.
