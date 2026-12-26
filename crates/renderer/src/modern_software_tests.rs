use super::*;
use crate::modern_frame::{
    ModernBgLayer, ModernBlendMode, ModernFrame, ModernIndexSpriteInstance,
    ModernIndexTileInstance, ModernTileInstance,
};
use crate::modern_index_atlas::ModernIndexTile;

/// `layer_window_masks` mirrors the classic `bg_layer.wgsl::layer_window_active`:
/// a windowed layer with W1 enabled and boundary [10,20] masks pixels INSIDE the
/// window; not-windowed or W1-disabled never masks; the W1inv flag inverts.
#[test]
fn layer_window_masks_w1_and_inversion() {
    // 224 scanlines, window 1 = [10, 20] on every row; window 2 = [0,0].
    let scan = vec![[10u8, 20u8, 0u8, 0u8]; 224];
    // BG1 (layer 0), W1 enabled (bit1), no inversion: nibble 0 = 0b0010 = 0x2.
    let windowsel_w1 = 0x0000_0002u32;
    let windowed = 0x01u8; // TMW bit 0 (BG1)

    // Not windowed (TMW bit clear) → never masked, even inside the window.
    assert!(!layer_window_masks(0, windowsel_w1, 0x00, 15, 5, &scan));

    // Windowed + W1en, no inversion: inside [10,20] masked, outside not.
    assert!(layer_window_masks(0, windowsel_w1, windowed, 15, 5, &scan));
    assert!(layer_window_masks(0, windowsel_w1, windowed, 10, 5, &scan)); // left edge inclusive
    assert!(layer_window_masks(0, windowsel_w1, windowed, 20, 5, &scan)); // right edge inclusive
    assert!(!layer_window_masks(0, windowsel_w1, windowed, 9, 5, &scan));
    assert!(!layer_window_masks(0, windowsel_w1, windowed, 21, 5, &scan));

    // W1 enabled but W1inv set (nibble 0 = 0b0011 = 0x3): masking INVERTED.
    let windowsel_w1_inv = 0x0000_0003u32;
    assert!(!layer_window_masks(
        0,
        windowsel_w1_inv,
        windowed,
        15,
        5,
        &scan
    ));
    assert!(layer_window_masks(
        0,
        windowsel_w1_inv,
        windowed,
        9,
        5,
        &scan
    ));

    // W1 region set but neither W1en nor W2en → no masking (flags 0x0).
    assert!(!layer_window_masks(0, 0x0000_0000, windowed, 15, 5, &scan));

    // OBJ (layer 4) uses windowsel >> 16 and TMW bit 4 (0x10).
    let windowsel_obj = 0x0002_0000u32; // OBJ nibble (>>16) = W1en
    assert!(layer_window_masks(4, windowsel_obj, 0x10, 15, 5, &scan));
    assert!(!layer_window_masks(4, windowsel_obj, 0x00, 15, 5, &scan));
}

/// Build a frame with one BG layer (`layer_index`) carrying a single index-1
/// tile at (0,0) whose color resolves to the given 5-bit channel triple.
fn frame_with_single_bg_pixel(
    layer_index: u8,
    c5: [u8; 3],
) -> (ModernFrame, Vec<ModernIndexTile>) {
    let mut indices = [0u8; 64];
    indices[0] = 1; // pixel (0,0)
    let cells = vec![ModernIndexTile {
        id: 0,
        indices,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    }];
    let mut frame = ModernFrame::empty();
    frame.backdrop_color_rgba = [0, 0, 0, 0xff];
    // Use palette `layer_index` so the two layers in the half-add test don't share a slot.
    let pal = layer_index as usize;
    frame.cgram_rgba[pal * 16 + 1] = [c5[0] << 3, c5[1] << 3, c5[2] << 3, 0xff];
    frame.bg_layers[layer_index as usize]
        .index_tiles
        .push(ModernIndexTileInstance {
            cell_id: 0,
            source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
            screen_x: 0,
            screen_y: 0,
            palette: layer_index,
            hflip: false,
            vflip: false,
            priority: false,
        });
    (frame, cells)
}

/// Per-scanline HDMA BG scroll: a layer whose `bg_scroll_scanlines` differs from
/// its base scroll is re-sampled PER OUTPUT ROW. Two adjacent BG1 tiles (A at
/// x0-7, B at x8-15); row 0 carries h-scroll +8 (so it samples 8px right → B),
/// row 1 carries the base scroll (+0 → A). The same scene must therefore render a
/// DIFFERENT pixel at column 0 on the two rows, proving the shift is per-scanline
/// and that uniform rows still match the fast path.
#[test]
fn per_scanline_scroll_shifts_each_row_independently() {
    let mut indices = [0u8; 64];
    for v in indices.iter_mut() {
        *v = 1; // fully opaque 8x8 tile
    }
    let cells = vec![ModernIndexTile {
        id: 0,
        indices,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    }];
    let mut frame = ModernFrame::empty();
    frame.backdrop_color_rgba = [0, 0, 0, 0xff];
    frame.brightness = 15;
    frame.screen_enabled_main = 0x01; // BG1 on main, no color math
                                      // A = red (palette 0), B = green (palette 1).
    frame.cgram_rgba[1] = [20 << 3, 0, 0, 0xff];
    frame.cgram_rgba[16 + 1] = [0, 20 << 3, 0, 0xff];
    let bg1 = &mut frame.bg_layers[0];
    bg1.scroll_x = 0;
    bg1.scroll_y = 0;
    bg1.wrap_w = 256;
    bg1.wrap_h = 256;
    bg1.index_tiles.push(ModernIndexTileInstance {
        cell_id: 0,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 0,
        hflip: false,
        vflip: false,
        priority: false,
    });
    bg1.index_tiles.push(ModernIndexTileInstance {
        cell_id: 0,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 8,
        screen_y: 0,
        palette: 1,
        hflip: false,
        vflip: false,
        priority: false,
    });
    // Per-scanline scroll: row 0 = h+8 (samples B at column 0), all others = base.
    let mut scan = vec![[[0u16; 2]; 4]; usize::from(MODERN_FRAME_HEIGHT)];
    scan[0][0] = [8, 0];
    frame.bg_scroll_scanlines = scan;

    let out = render_modern_frame_full(&frame, &cells, &[]);
    // c5 20, brightness 15 → (20<<3)|(20>>2) = 165.
    let row0 = 0;
    let row1 = 256 * 4;
    assert_eq!(
        &out[row0..row0 + 3],
        &[0, 165, 0],
        "row 0 (+8 h-scroll) samples tile B (green) at column 0"
    );
    assert_eq!(
        &out[row1..row1 + 3],
        &[165, 0, 0],
        "row 1 (base scroll) samples tile A (red) at column 0"
    );
}

#[test]
fn uniform_scroll_wraps_tiles_past_screen_edge() {
    let mut indices = [0u8; 64];
    for v in indices.iter_mut() {
        *v = 1;
    }
    let cells = vec![ModernIndexTile {
        id: 0,
        indices,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    }];
    let mut frame = ModernFrame::empty();
    frame.backdrop_color_rgba = [0, 0, 0, 0xff];
    frame.brightness = 15;
    frame.screen_enabled_main = 0x01;
    frame.cgram_rgba[1] = [20 << 3, 0, 0, 0xff];

    let bg1 = &mut frame.bg_layers[0];
    bg1.scroll_x = 6;
    bg1.scroll_y = 0;
    bg1.wrap_w = 256;
    bg1.wrap_h = 256;
    bg1.index_tiles.push(ModernIndexTileInstance {
        cell_id: 0,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 250,
        screen_y: 0,
        palette: 0,
        hflip: false,
        vflip: false,
        priority: false,
    });

    let out = render_modern_frame_full(&frame, &cells, &[]);
    let left_wrapped = 0;

    assert_eq!(
        &out[left_wrapped..left_wrapped + 3],
        &[165, 0, 0],
        "uniformly scrolled BG tiles that cross the right edge must wrap to the left"
    );
}

/// OBJ-vs-OBJ priority is by OAM INDEX (lowest wins), NOT the priority attribute.
/// A lower-index sprite with a LOWER priority attribute must still win over a
/// higher-index sprite with a HIGHER priority attribute where they overlap.
#[test]
fn obj_vs_obj_priority_is_by_index_not_attribute() {
    let mut indices = [0u8; 64];
    indices[0] = 1; // pixel (0,0) opaque for both
    let cells = vec![ModernIndexTile {
        id: 0,
        indices,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    }];
    let mut frame = ModernFrame::empty();
    frame.backdrop_color_rgba = [0, 0, 0, 0xff];
    // A = palette 4 (red), B = palette 5 (green). Distinct colors.
    frame.cgram_rgba[0x80 + 4 * 16 + 1] = [31 << 3, 0, 0, 0xff];
    frame.cgram_rgba[0x80 + 5 * 16 + 1] = [0, 31 << 3, 0, 0xff];
    let spr = |pal: u8, prio: u8| ModernIndexSpriteInstance {
        cell_id: 0,
        screen_x: 0,
        screen_y: 0,
        palette: pal,
        priority: prio,
        hflip: false,
        vflip: false,
        row_mask: 0xff,
    };
    // A first => lower OAM index, priority attr 0 (lowest). B second => higher
    // index, priority attr 3 (highest). A must win the overlap.
    frame.index_sprites.push(spr(4, 0)); // A
    frame.index_sprites.push(spr(5, 3)); // B
    frame.screen_enabled_main = 0x10; // OBJ on main
    frame.brightness = 15;
    let out = render_modern_frame_full(&frame, &[], &cells);
    assert_eq!(
        &out[0..3],
        &[255, 0, 0],
        "lower-index A (red) wins, not higher-prio B"
    );
}

/// OBJ color-math is gated by palette: OBJ palettes 0-3 use a non-math layer
/// designation (bit 6, never in `math_enabled`) and are NEVER subtracted/added;
/// palettes 4-7 (bit 4) participate. Guards the glow-sprite over-subtract bug.
#[test]
fn obj_color_math_only_applies_to_palettes_4_to_7() {
    let mut indices = [0u8; 64];
    indices[0] = 1;
    let cells = vec![ModernIndexTile {
        id: 0,
        indices,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    }];
    let make = |pal: u8| {
        let mut frame = ModernFrame::empty();
        frame.backdrop_color_rgba = [0, 0, 0, 0xff];
        frame.cgram_rgba[0x80 + pal as usize * 16 + 1] = [20 << 3, 20 << 3, 20 << 3, 0xff];
        frame.index_sprites.push(ModernIndexSpriteInstance {
            cell_id: 0,
            screen_x: 0,
            screen_y: 0,
            palette: pal,
            priority: 0,
            hflip: false,
            vflip: false,
            row_mask: 0xff,
        });
        frame.screen_enabled_main = 0x10; // OBJ on main
        frame.math_enabled = 0x10; // OBJ math layer (bit 4) enabled
        frame.subtract_color = true;
        frame.fixed_color_r = 4;
        frame.fixed_color_g = 4;
        frame.fixed_color_b = 4;
        frame.brightness = 15;
        frame
    };
    // palette 2 (<4): unmathed → 5-bit 20 → (20<<3)|(20>>2) = 165.
    let out_lo = render_modern_frame_full(&make(2), &[], &cells);
    assert_eq!(
        &out_lo[0..3],
        &[165, 165, 165],
        "palette<4 sprite must not be mathed"
    );
    // palette 5 (>=4): subtracted by 4 → 5-bit 16 → (16<<3)|(16>>2) = 132.
    let out_hi = render_modern_frame_full(&make(5), &[], &cells);
    assert_eq!(
        &out_hi[0..3],
        &[132, 132, 132],
        "palette>=4 sprite must be subtracted"
    );
}

#[test]
fn color_math_half_add_matches_formula() {
    // Main BG (layer 0) = (20,20,20); sub BG (layer 1) = (10,10,10).
    let (mut frame, cells) = frame_with_single_bg_pixel(0, [20, 20, 20]);
    let (sub_frame, _) = frame_with_single_bg_pixel(1, [10, 10, 10]);
    // Merge the sub layer's tile + palette into the frame.
    frame.bg_layers[1].index_tiles = sub_frame.bg_layers[1].index_tiles.clone();
    frame.cgram_rgba[16 + 1] = sub_frame.cgram_rgba[16 + 1];

    frame.screen_enabled_main = 0x01; // BG1 on main
    frame.screen_enabled_sub = 0x02; // BG2 on sub
    frame.math_enabled = 0x01; // math on for BG1 (the winning main layer, bit 0)
    frame.add_subscreen = true;
    frame.half_color = true;
    frame.subtract_color = false;
    frame.fixed_color_r = 0;
    frame.fixed_color_g = 0;
    frame.fixed_color_b = 0;
    frame.brightness = 15;

    let out = render_modern_frame_full(&frame, &cells, &[]);
    // r5 = (20 + 10) >> 1 = 15. Brightness 15 → v8 = (15<<3)|(15>>2) = 123,
    // out8 = 123*15/15 = 123. (The classic shader's low-bit fill makes this 123,
    // not the 120 of the task's no-fill paraphrase.)
    assert_eq!(&out[0..4], &[123, 123, 123, 0xff], "half-add pixel (0,0)");
}

#[test]
fn color_math_half_add_matches_snes9x_rgb565_green_rounding() {
    assert_eq!((20 + 21) >> 1, 20);
    assert_eq!(snes9x_rgb565_half_add_green(20, 21), 21);
}

#[test]
fn color_math_adds_subscreen_to_backdrop_main_pixel() {
    // Regression for the BLACK dungeon room: the MAIN pixel is the BACKDROP
    // (no BG/sprite on main → math bit 5), the room BG1 is on the SUB screen,
    // and math_enabled bit 5 + add_subscreen composites the sub room onto the
    // backdrop. Mirrors post_process.wgsl, which encodes backdrop as alpha=5/255
    // and checks `(math_enabled >> 5) & 1`.
    let (mut frame, cells) = frame_with_single_bg_pixel(1, [10, 10, 10]);
    // Backdrop = cgram[0] = (4,4,4) in 5-bit → [32,32,32] rgba.
    frame.backdrop_color_rgba = [4 << 3, 4 << 3, 4 << 3, 0xff];
    frame.screen_enabled_main = 0x00; // nothing on main → backdrop everywhere
    frame.screen_enabled_sub = 0x02; // BG2 (the room) on sub
    frame.math_enabled = 0x20; // bit 5 = backdrop participates in math
    frame.add_subscreen = true;
    frame.half_color = false;
    frame.subtract_color = false;
    frame.fixed_color_r = 0;
    frame.fixed_color_g = 0;
    frame.fixed_color_b = 0;
    frame.brightness = 15;

    let out = render_modern_frame_full(&frame, &cells, &[]);
    // Pixel (0,0): main = backdrop (4), sub = room (10) → 4 + 10 = 14.
    // brightness 15 → v8 = (14<<3)|(14>>2) = 115.
    assert_eq!(
        &out[0..4],
        &[115, 115, 115, 0xff],
        "backdrop main + sub room composited via color math"
    );
    // A pixel with NO sub room pixel stays pure backdrop: 4 → v8 = (4<<3)|(4>>2)=33.
    let nb = 4;
    assert_eq!(
        &out[nb..nb + 4],
        &[33, 33, 33, 0xff],
        "backdrop pixel with no sub stays backdrop"
    );
}

#[test]
fn mode7_scanout_brightness_owns_color_math_generation() {
    let (mut frame, cells) = frame_with_single_bg_pixel(0, [27, 28, 30]);
    frame.screen_enabled_main = 0x01;
    frame.math_enabled = 0x01;
    frame.add_subscreen = false;
    frame.fixed_color_r = 5;
    frame.fixed_color_g = 5;
    frame.fixed_color_b = 5;
    frame.brightness = 0;
    frame.scanout_brightness_override = Some(1);

    let out = render_modern_frame_full(&frame, &cells, &[]);

    assert_eq!(&out[0..4], &[16, 16, 16, 0xff]);
}

#[test]
fn low_brightness_full_add_caps_at_brightness_mapped_white() {
    // Snes9x's `COLOR_ADD_BRIGHTNESS` inputs measured at the world-map
    // transition: main [5,11,6], subscreen [14,22,30], brightness 8.
    let (mut frame, cells) = frame_with_single_bg_pixel(0, [5, 11, 6]);
    let (sub_frame, _) = frame_with_single_bg_pixel(1, [14, 22, 30]);
    frame.bg_layers[1].index_tiles = sub_frame.bg_layers[1].index_tiles.clone();
    frame.cgram_rgba[16 + 1] = sub_frame.cgram_rgba[16 + 1];

    frame.screen_enabled_main = 0x01;
    frame.screen_enabled_sub = 0x02;
    frame.math_enabled = 0x01;
    frame.add_subscreen = true;
    frame.half_color = false;
    frame.subtract_color = false;
    frame.brightness = 8;

    let out = render_modern_frame_full(&frame, &cells, &[]);
    // Scaled operands sum to [10,18,19], while brightness-mapped white is
    // 17. Snes9x therefore emits [10,17,17] before five-bit expansion.
    assert_eq!(&out[0..4], &[82, 140, 140, 0xff]);
}

#[test]
fn brightness_only_scales_channels() {
    let (mut frame, cells) = frame_with_single_bg_pixel(0, [31, 31, 31]);
    frame.screen_enabled_main = 0x01;
    frame.math_enabled = 0; // no math
    frame.brightness = 8;

    let out = render_modern_frame_full(&frame, &cells, &[]);
    // Brightness is quantized in the 5-bit DAC domain before RGB expansion:
    // floor(31*9/16) = 17, and 17 expands to 140.
    assert_eq!(
        &out[0..4],
        &[140, 140, 140, 0xff],
        "brightness-only pixel (0,0)"
    );
}

#[test]
fn disabled_overrides_match_plain_full_render() {
    use crate::modern_hd_overrides::HdOverrideCtx;
    let (mut frame, cells) = frame_with_single_bg_pixel(0, [31, 31, 31]);
    frame.screen_enabled_main = 0x01;
    frame.math_enabled = 0;
    frame.brightness = 8;

    let plain = render_modern_frame_full(&frame, &cells, &[]);
    let disabled = render_modern_frame_full_with_overrides(
        &frame,
        &cells,
        &[],
        &HdOverrideCtx::disabled(),
    );
    assert_eq!(plain, disabled);
}

#[test]
fn no_effect_math_leaves_channel_unchanged_except_brightness() {
    // Math bit set for the winning layer, but fixed=0, half=0, no sub →
    // no_effect_math = true → channel untouched, only brightness applied.
    let (mut frame, cells) = frame_with_single_bg_pixel(0, [20, 20, 20]);
    frame.screen_enabled_main = 0x01;
    frame.screen_enabled_sub = 0; // no sub composite
    frame.math_enabled = 0x01; // math "on" for BG1 but ineffective
    frame.half_color = false;
    frame.add_subscreen = false;
    frame.fixed_color_r = 0;
    frame.fixed_color_g = 0;
    frame.fixed_color_b = 0;
    frame.brightness = 15;

    let out = render_modern_frame_full(&frame, &cells, &[]);
    // Unchanged channel: v8 = (20<<3)|(20>>2) = 165; out8 = 165*15/15 = 165.
    assert_eq!(
        &out[0..4],
        &[165, 165, 165, 0xff],
        "no-effect-math pixel (0,0)"
    );
}

#[test]
fn color_math_gated_off_outside_color_window() {
    // Math WOULD add the fixed color, but prevent_math_mode=1 (follows window)
    // and the color window (x in 10..=20) excludes pixel (0,0) → math is gated
    // OFF there, so the main channel is unchanged (only brightness applies).
    let (mut frame, cells) = frame_with_single_bg_pixel(0, [20, 20, 20]);
    frame.screen_enabled_main = 0x01;
    frame.screen_enabled_sub = 0;
    frame.math_enabled = 0x01; // BG1 participates in math
    frame.add_subscreen = false;
    frame.half_color = false;
    frame.subtract_color = false;
    frame.fixed_color_r = 5; // non-zero → math is "effective" if allowed
    frame.fixed_color_g = 5;
    frame.fixed_color_b = 5;
    frame.brightness = 15;
    // CGWSEL: prevent math OUTSIDE the window (mode 1, follows window).
    frame.prevent_math_mode = 1;
    frame.clip_mode = 0; // never clip
    frame.windowsel_cm = 0x02; // W1 enabled, not inverted
    frame.window_scanlines[0] = [10, 20, 0, 0]; // window covers x 10..=20

    let out = render_modern_frame_full(&frame, &cells, &[]);
    // (0,0) is outside the window → no math → unchanged 20 → v8=165, out=165.
    assert_eq!(
        &out[0..4],
        &[165, 165, 165, 0xff],
        "pixel (0,0) outside color window: math gated off"
    );
    // A pixel inside the window (x=12,y=0) is backdrop here (no tile), but its
    // window membership is exercised via the clip path staying unclipped.
    let inside = 12 * 4;
    assert_eq!(
        &out[inside..inside + 4],
        &[0, 0, 0, 0xff],
        "in-window backdrop pixel still renders (not clipped)"
    );
}

/// Mosaic source-snap: a single BG1 tile carrying a 2-D index gradient
/// (index = sy*8 + sx + 1) with mosaic_size=4 must snap every pixel within a
/// 4×4 block to the block-origin pixel's color, so pixels in the same block are
/// equal and pixels in different blocks differ.
#[test]
fn mosaic_snaps_bg_to_block_origin() {
    // 8×8 cell: distinct palette index per pixel (1..64), so each source pixel
    // resolves to a distinct color.
    let mut indices = [0u8; 64];
    for (k, slot) in indices.iter_mut().enumerate() {
        *slot = (k + 1) as u8;
    }
    let cells = vec![ModernIndexTile {
        id: 0,
        indices,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    }];

    let mut frame = ModernFrame::empty();
    frame.backdrop_color_rgba = [0, 0, 0, 0xff];
    // Distinct color per index (palette 0). Spread k across the channels' UPPER
    // bits so the compositor's `>>3` (8-bit → 5-bit) keeps them distinct.
    for k in 1..=64usize {
        let k = k as u8;
        frame.cgram_rgba[k as usize] =
            [(k & 7) << 5, ((k >> 3) & 7) << 5, ((k >> 6) & 3) << 6, 0xff];
    }
    frame.bg_layers[0]
        .index_tiles
        .push(ModernIndexTileInstance {
            cell_id: 0,
            source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
            screen_x: 0,
            screen_y: 0,
            palette: 0,
            hflip: false,
            vflip: false,
            priority: false,
        });
    frame.screen_enabled_main = 0x01; // BG1 on main
    frame.brightness = 15;
    frame.mosaic_enabled = 0x01; // BG1 mosaiced
    frame.mosaic_size = 4; // 4×4 blocks

    let out = render_modern_frame_full(&frame, &cells, &[]);
    let at = |x: usize, y: usize| {
        let o = (y * 256 + x) * 4;
        [out[o], out[o + 1], out[o + 2]]
    };
    // Block (0,0): origin (0,0). Every pixel in 0..3 × 0..3 equals (0,0).
    assert_eq!(at(2, 1), at(0, 0), "block (0,0) pixel snaps to origin");
    assert_eq!(at(3, 3), at(0, 0), "block (0,0) corner snaps to origin");
    // Block (4,0): origin (4,0).
    assert_eq!(at(6, 3), at(4, 0), "block (4,0) pixel snaps to origin");
    // Block (0,4): origin (0,4).
    assert_eq!(at(1, 6), at(0, 4), "block (0,4) pixel snaps to origin");
    // Different blocks resolve to different colors (snap actually moved color).
    assert_ne!(at(2, 1), at(6, 3), "different blocks differ");
    assert_ne!(at(2, 1), at(1, 6), "different blocks differ");
    // And the snapped pixel is NOT its own un-snapped color (index at (2,1) is
    // 1*8+2+1=11; origin index is 1 → colors differ).
    assert_ne!(
        at(2, 1),
        {
            let c = frame.cgram_rgba[11];
            [
                expand_brightness(i32::from(c[0]), 15),
                expand_brightness(i32::from(c[1]), 15),
                expand_brightness(i32::from(c[2]), 15),
            ]
        },
        "mosaic actually replaced the pixel's own color"
    );
}

#[test]
fn software_sprites_indexed_draw_over_bg_with_obj_cgram() {
    // Sprite cell 0: only pixel (0,0) is index 1; everything else transparent.
    let mut indices = [0u8; 64];
    indices[0] = 1;
    let sprite_cells = vec![ModernIndexTile {
        id: 0,
        indices,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    }];

    let mut frame = ModernFrame::empty();
    frame.backdrop_color_rgba = [0, 0, 0, 0xff];
    // OBJ palette base is 0x80; palette 3, index 1.
    frame.cgram_rgba[0x80 + 3 * 16 + 1] = [200, 10, 20, 0xff];
    frame.index_sprites.push(ModernIndexSpriteInstance {
        cell_id: 0,
        screen_x: 5,
        screen_y: 7,
        palette: 3,
        priority: 0,
        hflip: false,
        vflip: false,
        row_mask: 0xff,
    });

    // BG is empty (no index_tiles) → backdrop only, then sprites composite over.
    let mut out = render_modern_frame_software_indexed(&frame, &[]);
    draw_modern_sprites_indexed(&mut out, &frame, &sprite_cells);

    let px = (7usize * 256 + 5) * 4;
    assert_eq!(&out[px..px + 4], &[200, 10, 20, 0xff], "sprite pixel (5,7)");
    // Neighbour stays backdrop (index 0 transparent).
    let nb = (7usize * 256 + 6) * 4;
    assert_eq!(&out[nb..nb + 4], &[0, 0, 0, 0xff], "neighbour backdrop");
}

#[test]
fn software_sprites_indexed_apply_hflip() {
    // Sprite cell 0: only pixel (7,0) is index 2.
    let mut indices = [0u8; 64];
    indices[7] = 2;
    let sprite_cells = vec![ModernIndexTile {
        id: 0,
        indices,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    }];

    let mut frame = ModernFrame::empty();
    frame.backdrop_color_rgba = [0, 0, 0, 0xff];
    frame.cgram_rgba[0x80 + 3 * 16 + 2] = [9, 99, 199, 0xff];
    frame.index_sprites.push(ModernIndexSpriteInstance {
        cell_id: 0,
        screen_x: 5,
        screen_y: 7,
        palette: 3,
        priority: 0,
        hflip: true,
        vflip: false,
        row_mask: 0xff,
    });

    let mut out = render_modern_frame_software_indexed(&frame, &[]);
    draw_modern_sprites_indexed(&mut out, &frame, &sprite_cells);

    // hflip: source pixel (7,0) lands at screen x = screen_x + 0.
    let px = (7usize * 256 + 5) * 4;
    assert_eq!(
        &out[px..px + 4],
        &[9, 99, 199, 0xff],
        "hflipped pixel at x=5"
    );
}

#[test]
fn software_indexed_renderer_applies_live_cgram() {
    // Synthetic atlas: one cell (id=0) — all indices zero except (0,0)->1 and (1,0)->2.
    let mut indices = [0u8; 64];
    indices[0] = 1; // pixel (0,0): sx=0, sy=0 → indices[sy*8+sx]=indices[0]
    indices[1] = 2; // pixel (1,0): sx=1, sy=0 → indices[sy*8+sx]=indices[1]
    let cells = vec![ModernIndexTile {
        id: 0,
        indices,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    }];

    // Frame: palette P=3 so that the palette offset (not P=0) is exercised.
    let mut frame = ModernFrame::empty();
    frame.backdrop_color_rgba = [0, 0, 0, 0xff];
    frame.cgram_rgba[3 * 16 + 1] = [10, 20, 30, 0xff]; // palette 3, index 1
    frame.cgram_rgba[3 * 16 + 2] = [40, 50, 60, 0xff]; // palette 3, index 2

    let mut layer = ModernBgLayer::new(0);
    layer.enabled_main = true;
    layer.index_tiles.push(ModernIndexTileInstance {
        cell_id: 0,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        screen_x: 0,
        screen_y: 0,
        palette: 3,
        hflip: false,
        vflip: false,
        priority: false,
    });
    frame.bg_layers[0] = layer;

    let rgba = render_modern_frame_software_indexed(&frame, &cells);

    // pixel (0,0): index 1, palette 3 → cgram_rgba[3*16+1]
    let px00 = 0;
    assert_eq!(&rgba[px00..px00 + 4], &[10, 20, 30, 0xff], "pixel (0,0)");
    // pixel (1,0): index 2, palette 3 → cgram_rgba[3*16+2]
    let px10 = 4;
    assert_eq!(&rgba[px10..px10 + 4], &[40, 50, 60, 0xff], "pixel (1,0)");
    // pixel (2,0): index 0 → transparent → backdrop
    let px20 = 2 * 4;
    assert_eq!(
        &rgba[px20..px20 + 4],
        &[0, 0, 0, 0xff],
        "pixel (2,0) should be backdrop"
    );
}

#[test]
fn software_renderer_blits_one_opaque_tile_from_atlas() {
    let mut atlas = vec![0u8; 8 * 8 * 4];
    for px in atlas.chunks_exact_mut(4) {
        px.copy_from_slice(&[10, 20, 30, 0xff]);
    }
    let mut frame = ModernFrame::empty();
    let mut layer = ModernBgLayer::new(0);
    layer.enabled_main = true;
    layer.blend_mode = ModernBlendMode::Opaque;
    layer.tiles.push(ModernTileInstance {
        atlas_id: 0,
        atlas_x_px: 0,
        atlas_y_px: 0,
        atlas_width_px: 8,
        atlas_height_px: 8,
        screen_width_px: 8,
        screen_height_px: 8,
        screen_x: 4,
        screen_y: 5,
        palette: 0,
        priority: 0,
        hflip: false,
        vflip: false,
        transparent_color_zero: false,
    });
    frame.bg_layers[0] = layer;

    let rgba = render_modern_frame_software(&frame, &atlas, 8, 8);
    let offset = ((5usize * 256) + 4usize) * 4;

    assert_eq!(&rgba[offset..offset + 4], &[10, 20, 30, 0xff]);
}

/// A pixel-distinct 8x8 pattern: color depends on BOTH x and y so the test
/// catches scale being ignored, x/y swaps, and mirror mistakes.
fn pattern_8x8(x: usize, y: usize) -> [u8; 4] {
    [(x as u8) * 30 + 5, (y as u8) * 30 + 7, 100, 0xff]
}

#[test]
fn software_renderer_downsamples_scaled_atlas_tile() {
    const SCALE: usize = 4;
    const SRC: usize = 8 * SCALE; // 32
                                  // Build a 32x32 atlas that is a 4x nearest upscale of the 8x8 pattern.
    let mut atlas = vec![0u8; SRC * SRC * 4];
    for ay in 0..SRC {
        for ax in 0..SRC {
            let px = pattern_8x8(ax / SCALE, ay / SCALE);
            let o = (ay * SRC + ax) * 4;
            atlas[o..o + 4].copy_from_slice(&px);
        }
    }

    let mut frame = ModernFrame::empty();
    let mut layer = ModernBgLayer::new(0);
    layer.enabled_main = true;
    layer.blend_mode = ModernBlendMode::Opaque;
    layer.tiles.push(ModernTileInstance {
        atlas_id: 0,
        atlas_x_px: 0,
        atlas_y_px: 0,
        atlas_width_px: SRC as u16,
        atlas_height_px: SRC as u16,
        screen_width_px: 8,
        screen_height_px: 8,
        screen_x: 0,
        screen_y: 0,
        palette: 0,
        priority: 0,
        hflip: false,
        vflip: false,
        transparent_color_zero: false,
    });
    frame.bg_layers[0] = layer;

    let rgba = render_modern_frame_software(&frame, &atlas, SRC as u16, SRC as u16);

    // The 8x8 footprint at screen (0,0) must equal the original 8x8 pattern.
    for y in 0..8usize {
        for x in 0..8usize {
            let o = (y * 256 + x) * 4;
            assert_eq!(
                &rgba[o..o + 4],
                &pattern_8x8(x, y),
                "screen pixel ({x},{y}) should equal downsampled pattern"
            );
        }
    }

    // Pixels just outside the 8x8 footprint must remain backdrop (not 32x32).
    let backdrop = frame.backdrop_color_rgba;
    for &(x, y) in &[(8usize, 0usize), (0, 8), (8, 8), (20, 20)] {
        let o = (y * 256 + x) * 4;
        assert_eq!(&rgba[o..o + 4], &backdrop, "({x},{y}) should be backdrop");
    }
}

/// Smallest full-path fixture with ONE BG index tile (BG1, palette 3, index 1,
/// opaque at screen (0,0)) and ONE index sprite (palette 5, index 1, opaque at
/// screen (50,60)), each cell carrying a distinct real `source_key`. Live palette
/// channels ([16,32,48] BG / [48,16,32] sprite) are each a `2 * c5` value with
/// `c5 < 4` (0..3), so `expand_brightness(c5, 15) == c5*8` exactly (no low-bit
/// fill spills into the zeroed low 3 bits) — halving these channels stays exact
/// through the render's 8-bit -> 5-bit -> 8-bit round trip, not just in raw
/// arithmetic. `screen_enabled_main` carries BG1 (bit0) + OBJ (bit4); no
/// color-math/windows/mosaic, so `render_modern_frame_full`'s only per-pixel
/// transform is that quantize/expand.
type BgAndSpriteFixture = (
    ModernFrame,
    Vec<ModernIndexTile>,
    Vec<ModernIndexTile>,
    (usize, usize, u8),
    (usize, usize, u8),
);

fn tiny_bg_and_sprite_fixture() -> BgAndSpriteFixture {
    let mut frame = ModernFrame::empty();
    frame.backdrop_color_rgba = [0, 0, 0, 0xff];
    frame.screen_enabled_main = 0x11; // BG1 (bit0) + OBJ (bit4)

    // BG: one opaque index-1 pixel at screen (0,0), palette 3.
    let mut bg_indices = [0u8; 64];
    bg_indices[0] = 1; // pixel (0,0)
    let bg_cells = vec![ModernIndexTile {
        id: 0,
        indices: bg_indices,
        source_key: 0x0000_0001_0000_0000,
        hflip: false,
        vflip: false,
    }];
    let bg_cgram_idx = 3 * 16 + 1;
    frame.cgram_rgba[bg_cgram_idx] = [16, 32, 48, 0xff];
    frame.bg_layers[0]
        .index_tiles
        .push(ModernIndexTileInstance {
            cell_id: 0,
            source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
            screen_x: 0,
            screen_y: 0,
            palette: 3,
            hflip: false,
            vflip: false,
            priority: false,
        });
    let bg_probe = (0usize, bg_cgram_idx, 1u8); // screen (0,0) -> byte offset 0

    // Sprite: one opaque index-1 pixel at screen (50,60), palette 5.
    let mut spr_indices = [0u8; 64];
    spr_indices[0] = 1; // pixel (0,0) of the sprite cell
    let sprite_cells = vec![ModernIndexTile {
        id: 0,
        indices: spr_indices,
        source_key: 0x0000_0002_0000_0000,
        hflip: false,
        vflip: false,
    }];
    let spr_cgram_idx = 0x80 + 5 * 16 + 1;
    frame.cgram_rgba[spr_cgram_idx] = [48, 16, 32, 0xff];
    frame.index_sprites.push(ModernIndexSpriteInstance {
        cell_id: 0,
        screen_x: 50,
        screen_y: 60,
        palette: 5,
        priority: 0,
        hflip: false,
        vflip: false,
        row_mask: 0xff,
    });
    let spr_probe = ((60usize * 256 + 50) * 4, spr_cgram_idx, 1u8);

    (frame, bg_cells, sprite_cells, bg_probe, spr_probe)
}

/// End-to-end: a source-keyed HD override authored as the reference palette
/// (detail 1) renders byte-identical to the no-override render for BOTH a BG
/// index tile and an index sprite; an override authored as half the reference
/// recolors the probed BG and sprite pixels to exactly half their live value.
#[test]
fn source_keyed_overrides_recolor_bg_and_sprite() {
    use crate::modern_hd_overrides::{HdCell, HdOverrideCtx, ModernHdOverrides};
    use std::collections::HashMap;

    let (frame, bg_cells, sprite_cells, bg_probe, spr_probe) = tiny_bg_and_sprite_fixture();

    let bg_key = bg_cells[0].source_key;
    let spr_key = sprite_cells[0].source_key;
    assert_ne!(bg_key, crate::modern_hd_overrides::NO_SOURCE_KEY);
    assert_ne!(spr_key, crate::modern_hd_overrides::NO_SOURCE_KEY);

    let plain = render_modern_frame_full(&frame, &bg_cells, &sprite_cells);

    // (a) reference == the frame's live palette, HD art == reference -> detail 1
    // -> byte-identical to the plain (no-override) render.
    let mut ref_pal = [[0u8; 4]; 256];
    for (i, e) in ref_pal.iter_mut().enumerate() {
        *e = frame.cgram_rgba[i];
    }
    let hd_identity = |cgram_idx: usize| {
        let c = ref_pal[cgram_idx];
        HdCell {
            width: 8,
            height: 8,
            rgba: [c[0], c[1], c[2], 0xff].repeat(64),
        }
    };
    let mut by_key = HashMap::new();
    by_key.insert(bg_key, hd_identity(bg_probe.1));
    by_key.insert(spr_key, hd_identity(spr_probe.1));
    let store_identity = ModernHdOverrides::from_parts(by_key, ref_pal);
    let identity = render_modern_frame_full_with_overrides(
        &frame,
        &bg_cells,
        &sprite_cells,
        &HdOverrideCtx::new(&store_identity),
    );
    assert_eq!(
        identity, plain,
        "detail=1 override must match no-override render"
    );

    // (b) HD art = half the reference -> live halved at the probed pixels.
    let hd_half = |cgram_idx: usize| {
        let c = ref_pal[cgram_idx];
        HdCell {
            width: 8,
            height: 8,
            rgba: [c[0] / 2, c[1] / 2, c[2] / 2, 0xff].repeat(64),
        }
    };
    let mut by_key2 = HashMap::new();
    by_key2.insert(bg_key, hd_half(bg_probe.1));
    by_key2.insert(spr_key, hd_half(spr_probe.1));
    let store_half = ModernHdOverrides::from_parts(by_key2, ref_pal);
    let recolored = render_modern_frame_full_with_overrides(
        &frame,
        &bg_cells,
        &sprite_cells,
        &HdOverrideCtx::new(&store_half),
    );

    for probe in [bg_probe, spr_probe] {
        let (off, cgram_idx, _base) = probe;
        let live = ref_pal[cgram_idx];
        let expected = [live[0] / 2, live[1] / 2, live[2] / 2];
        assert_eq!(&recolored[off..off + 3], &expected, "recolor at {off}");
        assert_ne!(
            &recolored[off..off + 3],
            &plain[off..off + 3],
            "must differ from plain"
        );
    }
}

#[test]
fn variant_atlas_software_draws_vwf_glyph_runs_from_source_png_entries() {
    use crate::modern_frame::ModernVwfGlyphRun;
    use crate::modern_variant_atlas::{
        dialogue_text_color_palette_name, dialogue_vwf_variant_key, DialogueVwfGlyphAtlas,
        DialogueVwfGlyphCell, ModernVariantAtlas, VariantAtlasEntry,
        DIALOGUE_TEXT_MAIN_PALETTE,
    };

    fn vwf_entry(code: u16, quadrant: u16, palette: &str, rect: [u32; 4]) -> VariantAtlasEntry {
        VariantAtlasEntry {
            id: format!("dialogue_vwf:kDialogueVwfGlyphs:pack{code}:tile{quadrant}:2bpp"),
            key: dialogue_vwf_variant_key(code, quadrant, palette),
            rect,
            sha1: format!("test:{quadrant}:{palette}"),
            duplicate_of: None,
            dynamic_policy: "stable".to_string(),
            runtime_material: None,
            runtime_colors_per_row: None,
            source_hflip: false,
            source_vflip: false,
        }
    }

    let mut rgba = vec![0u8; 16 * 16 * 4];
    let main_src = (3 * 16 + 2) * 4;
    rgba[main_src..main_src + 4].copy_from_slice(&[248, 248, 248, 255]);
    let color_src = (3 * 16 + 10) * 4;
    rgba[color_src..color_src + 4].copy_from_slice(&[248, 64, 64, 255]);
    let color_palette = dialogue_text_color_palette_name(7);
    let mut entries = (0..4)
        .map(|quadrant| {
            vwf_entry(
                0x41,
                quadrant,
                DIALOGUE_TEXT_MAIN_PALETTE,
                [
                    u32::from(quadrant & 1) * 8,
                    u32::from(quadrant >> 1) * 8,
                    8,
                    8,
                ],
            )
        })
        .collect::<Vec<_>>();
    entries.push(vwf_entry(0x41, 0, &color_palette, [8, 0, 8, 8]));
    let atlas = ModernVariantAtlas {
        width: 16,
        height: 16,
        rgba,
        entries,
        effects: Vec::new(),
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: Some(DialogueVwfGlyphAtlas {
            width: 16,
            height: 16,
            rgba: Vec::new(),
            glyphs: vec![DialogueVwfGlyphCell {
                code: 0x41,
                hex: "41".to_string(),
                width: 8,
                palette: DIALOGUE_TEXT_MAIN_PALETTE.to_string(),
                rect: [0, 0, 16, 16],
                indices: Vec::new(),
            }],
        }),
    };
    let mut frame = ModernFrame::empty();
    frame.bg3_vwf_glyph_runs.push(ModernVwfGlyphRun {
        glyph_code: 0xee,
        screen_x: 40,
        screen_y: 40,
        width: 8,
        dialogue_offset: None,
        dialogue_ir_kind: None,
        dialogue_color: None,
    });
    frame
        .dialogue_layout_vwf_glyph_runs
        .push(ModernVwfGlyphRun {
            glyph_code: 0x41,
            screen_x: 10,
            screen_y: 20,
            width: 8,
            dialogue_offset: Some(0x12),
            dialogue_ir_kind: Some(zelda3_dialogue::DialogueIrKind::Glyph { code: 0x41 }),
            dialogue_color: Some(7),
        });

    let (out, stats) = render_modern_frame_software_variant_atlas(
        &frame,
        &[],
        &[],
        &atlas,
        "unused",
        "unused",
    );

    let dst = ((20 + 3) * 256 + (10 + 2)) * 4;
    assert_eq!(&out[dst..dst + 4], &[248, 64, 64, 255]);
    assert_eq!(stats.stable_preview_draws, 4);
    assert_eq!(stats.stable_draws, 4);
}

#[test]
fn variant_atlas_software_matches_indexed_bg_tile() {
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::{ModernVariantAtlas, VariantAtlasEntry, VariantAtlasKey};

    let mut frame = ModernFrame::empty();
    frame.backdrop_color_rgba = [0, 0, 0, 0xff];
    frame.bg_layers[0].enabled_main = true;
    frame.cgram_rgba[3 * 16 + 1] = [16, 32, 48, 0xff];
    frame.bg_layers[0]
        .index_tiles
        .push(ModernIndexTileInstance {
            cell_id: 0,
            source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
            screen_x: 0,
            screen_y: 0,
            palette: 3,
            hflip: false,
            vflip: false,
            priority: false,
        });
    let mut indices = [0u8; 64];
    indices[0] = 1;
    let cells = vec![ModernIndexTile {
        id: 0,
        indices,
        source_key: modern_source_key(1, 0, 0),
        hflip: false,
        vflip: false,
    }];
    let mut atlas_rgba = vec![0u8; 8 * 8 * 4];
    atlas_rgba[0..4].copy_from_slice(&[16, 32, 48, 0xff]);
    let atlas = ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: atlas_rgba,
        entries: vec![VariantAtlasEntry {
            id: "bg:kBgGfx:pack0:tile0:3bpp:palette_main_spr:row3".to_string(),
            key: VariantAtlasKey {
                source_kind: "bg".to_string(),
                asset: "kBgGfx".to_string(),
                pack: 0,
                tile: 0,
                bpp: 3,
                palette: "palette_main_spr".to_string(),
                palette_row: 3,
            },
            rect: [0, 0, 8, 8],
            sha1: "test".to_string(),
            duplicate_of: None,
            dynamic_policy: "stable".to_string(),
            runtime_material: Some("palette_lut".to_string()),
            runtime_colors_per_row: None,
            source_hflip: false,
            source_vflip: false,
        }],
        effects: Vec::new(),
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };

    let indexed = render_modern_frame_software_indexed(&frame, &cells);
    let (variant, stats) = render_modern_frame_software_variant_atlas(
        &frame,
        &cells,
        &[],
        &atlas,
        "palette_main_spr",
        "palette_main_spr",
    );

    assert_eq!(variant, indexed);
    assert_eq!(stats.stable_draws, 1);
    assert_eq!(stats.fallback_draws, 0);
    assert_eq!(stats.missing_variant_draws, 0);
    assert_eq!(stats.dynamic_palette_draws, 0);
    assert_eq!(stats.stable_preview_draws, 1);
    assert_eq!(stats.stable_effect_draws, 0);
    assert_eq!(stats.dynamic_material_draws, 0);
    assert_eq!(stats.missing_art_draws, 0);
    assert_eq!(stats.unkeyed_fallback_draws, 0);
}

#[test]
fn variant_atlas_software_uses_palette_effect_for_bg_color() {
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::{
        ModernVariantAtlas, TileEffect, VariantAtlasEntry, VariantAtlasKey,
    };

    let mut frame = ModernFrame::empty();
    frame.backdrop_color_rgba = [0, 0, 0, 0xff];
    frame.bg_layers[0].enabled_main = true;
    frame.cgram_rgba[3 * 16 + 2] = [11, 22, 33, 0xff];
    frame.bg_layers[0]
        .index_tiles
        .push(ModernIndexTileInstance {
            cell_id: 0,
            source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
            screen_x: 0,
            screen_y: 0,
            palette: 3,
            hflip: false,
            vflip: false,
            priority: false,
        });
    let mut indices = [0u8; 64];
    indices[0] = 2;
    let cells = vec![ModernIndexTile {
        id: 0,
        indices,
        source_key: modern_source_key(1, 0, 0),
        hflip: false,
        vflip: false,
    }];
    let mut atlas_rgba = vec![0u8; 8 * 8 * 4];
    atlas_rgba[0..4].copy_from_slice(&[200, 1, 1, 0xff]);
    let atlas = ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: atlas_rgba,
        entries: vec![VariantAtlasEntry {
            id: "bg:kBgGfx:pack0:tile0:3bpp".to_string(),
            key: VariantAtlasKey {
                source_kind: "bg".to_string(),
                asset: "kBgGfx".to_string(),
                pack: 0,
                tile: 0,
                bpp: 3,
                palette: "palette_main_spr".to_string(),
                palette_row: 3,
            },
            rect: [0, 0, 8, 8],
            sha1: "test".to_string(),
            duplicate_of: None,
            dynamic_policy: "stable".to_string(),
            runtime_material: Some("palette_lut".to_string()),
            runtime_colors_per_row: None,
            source_hflip: false,
            source_vflip: false,
        }],
        effects: vec![TileEffect {
            id: "palette_main_spr:8color:row3".to_string(),
            palette: "palette_main_spr".to_string(),
            palette_row: 3,
            colors_per_row: 8,
            index_to_rgba: vec![
                [0, 0, 0, 0xff],
                [1, 1, 1, 0xff],
                [11, 22, 33, 0xff],
                [3, 3, 3, 0xff],
                [4, 4, 4, 0xff],
                [5, 5, 5, 0xff],
                [6, 6, 6, 0xff],
                [7, 7, 7, 0xff],
            ],
            dynamic_policy: "stable".to_string(),
        }],
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };

    let (variant, stats) = render_modern_frame_software_variant_atlas(
        &frame,
        &cells,
        &[],
        &atlas,
        "palette_main_spr",
        "palette_main_spr",
    );

    assert_eq!(&variant[0..4], &[11, 22, 33, 0xff]);
    assert_eq!(stats.stable_draws, 0);
    assert_eq!(stats.effect_draws, 1);
    assert_eq!(stats.fallback_draws, 0);
    assert_eq!(stats.stable_preview_draws, 0);
    assert_eq!(stats.stable_effect_draws, 0);
    assert_eq!(stats.dynamic_material_draws, 1);
}

#[test]
fn variant_atlas_software_resolves_art_by_source_and_effect_by_live_palette() {
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::{
        ModernVariantAtlas, TileEffect, VariantAtlasEntry, VariantAtlasKey,
    };

    let mut frame = ModernFrame::empty();
    frame.backdrop_color_rgba = [0, 0, 0, 0xff];
    frame.bg_layers[0].enabled_main = true;
    frame.bg_layers[0]
        .index_tiles
        .push(ModernIndexTileInstance {
            cell_id: 0,
            source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
            screen_x: 0,
            screen_y: 0,
            palette: 3,
            hflip: false,
            vflip: false,
            priority: false,
        });
    let mut indices = [0u8; 64];
    indices[0] = 2;
    let cells = vec![ModernIndexTile {
        id: 0,
        indices,
        source_key: modern_source_key(1, 0, 0),
        hflip: false,
        vflip: false,
    }];
    let mut atlas_rgba = vec![0u8; 8 * 8 * 4];
    atlas_rgba[0..4].copy_from_slice(&[200, 1, 1, 0xff]);
    let atlas = ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: atlas_rgba,
        entries: vec![VariantAtlasEntry {
            id: "bg:kBgGfx:pack0:tile0:3bpp".to_string(),
            key: VariantAtlasKey {
                source_kind: "bg".to_string(),
                asset: "kBgGfx".to_string(),
                pack: 0,
                tile: 0,
                bpp: 3,
                palette: "palette_dung_bg_main".to_string(),
                palette_row: 0,
            },
            rect: [0, 0, 8, 8],
            sha1: "test".to_string(),
            duplicate_of: None,
            dynamic_policy: "stable".to_string(),
            runtime_material: Some("palette_lut".to_string()),
            runtime_colors_per_row: None,
            source_hflip: false,
            source_vflip: false,
        }],
        effects: vec![TileEffect {
            id: "palette_dung_bg_main:8color:row3".to_string(),
            palette: "palette_dung_bg_main".to_string(),
            palette_row: 3,
            colors_per_row: 8,
            index_to_rgba: vec![
                [0, 0, 0, 0xff],
                [1, 1, 1, 0xff],
                [31, 41, 51, 0xff],
                [3, 3, 3, 0xff],
                [4, 4, 4, 0xff],
                [5, 5, 5, 0xff],
                [6, 6, 6, 0xff],
                [7, 7, 7, 0xff],
            ],
            dynamic_policy: "stable".to_string(),
        }],
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };

    let (variant, stats) = render_modern_frame_software_variant_atlas(
        &frame,
        &cells,
        &[],
        &atlas,
        "palette_dung_bg_main",
        "palette_main_spr",
    );

    assert_eq!(&variant[0..4], &[31, 41, 51, 0xff]);
    assert_eq!(stats.stable_draws, 0);
    assert_eq!(stats.effect_draws, 1);
    assert_eq!(stats.fallback_draws, 0);
    assert_eq!(stats.missing_variant_draws, 0);
    assert_eq!(stats.stable_preview_draws, 0);
    assert_eq!(stats.stable_effect_draws, 0);
    assert_eq!(stats.dynamic_material_draws, 1);
    assert_eq!(stats.missing_art_draws, 0);
    assert_eq!(stats.unkeyed_fallback_draws, 0);
}

#[test]
fn variant_atlas_software_counts_unmodeled_material_fallback() {
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::{ModernVariantAtlas, VariantAtlasEntry, VariantAtlasKey};

    let mut frame = ModernFrame::empty();
    frame.backdrop_color_rgba = [0, 0, 0, 0xff];
    frame.bg_layers[0].enabled_main = true;
    frame.cgram_rgba[3 * 16 + 1] = [44, 55, 66, 0xff];
    frame.bg_layers[0]
        .index_tiles
        .push(ModernIndexTileInstance {
            cell_id: 0,
            source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
            screen_x: 0,
            screen_y: 0,
            palette: 3,
            hflip: false,
            vflip: false,
            priority: false,
        });
    let mut indices = [0u8; 64];
    indices[0] = 1;
    let cells = vec![ModernIndexTile {
        id: 0,
        indices,
        source_key: modern_source_key(1, 0, 0),
        hflip: false,
        vflip: false,
    }];
    let atlas = ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: vec![0u8; 8 * 8 * 4],
        entries: vec![VariantAtlasEntry {
            id: "bg:kBgGfx:pack0:tile0:3bpp".to_string(),
            key: VariantAtlasKey {
                source_kind: "bg".to_string(),
                asset: "kBgGfx".to_string(),
                pack: 0,
                tile: 0,
                bpp: 3,
                palette: "palette_dung_bg_main".to_string(),
                palette_row: 0,
            },
            rect: [0, 0, 8, 8],
            sha1: "test".to_string(),
            duplicate_of: None,
            dynamic_policy: "stable".to_string(),
            runtime_material: Some("shader_magic".to_string()),
            runtime_colors_per_row: None,
            source_hflip: false,
            source_vflip: false,
        }],
        effects: Vec::new(),
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };

    let (variant, stats) = render_modern_frame_software_variant_atlas(
        &frame,
        &cells,
        &[],
        &atlas,
        "palette_dung_bg_main",
        "palette_main_spr",
    );

    assert_eq!(&variant[0..4], &[44, 55, 66, 0xff]);
    assert_eq!(stats.stable_draws, 0);
    assert_eq!(stats.fallback_draws, 1);
    assert_eq!(stats.dynamic_palette_draws, 1);
    assert_eq!(stats.stable_preview_draws, 0);
    assert_eq!(stats.stable_effect_draws, 0);
    assert_eq!(stats.dynamic_material_draws, 1);
    assert_eq!(stats.unsupported_material_draws, 1);
    assert_eq!(stats.missing_art_draws, 0);
    assert_eq!(stats.unkeyed_fallback_draws, 0);
}

#[test]
fn variant_atlas_software_uses_palette_effect_for_sprite_color() {
    use crate::modern_source_atlas::modern_source_key;
    use crate::modern_variant_atlas::{
        ModernVariantAtlas, TileEffect, VariantAtlasEntry, VariantAtlasKey,
    };

    let mut frame = ModernFrame::empty();
    frame.backdrop_color_rgba = [0, 0, 0, 0xff];
    frame.cgram_rgba[0x80 + 4 * 16 + 3] = [21, 31, 41, 0xff];
    frame.index_sprites.push(ModernIndexSpriteInstance {
        cell_id: 0,
        screen_x: 0,
        screen_y: 0,
        palette: 4,
        hflip: false,
        vflip: false,
        priority: 0,
        row_mask: 0xff,
    });
    let mut indices = [0u8; 64];
    indices[0] = 3;
    let cells = vec![ModernIndexTile {
        id: 0,
        indices,
        source_key: modern_source_key(2, 0, 0),
        hflip: false,
        vflip: false,
    }];
    let mut atlas_rgba = vec![0u8; 8 * 8 * 4];
    atlas_rgba[0..4].copy_from_slice(&[210, 2, 2, 0xff]);
    let atlas = ModernVariantAtlas {
        width: 8,
        height: 8,
        rgba: atlas_rgba,
        entries: vec![VariantAtlasEntry {
            id: "sprite:kSprGfx:pack0:tile0:3bpp".to_string(),
            key: VariantAtlasKey {
                source_kind: "sprite".to_string(),
                asset: "kSprGfx".to_string(),
                pack: 0,
                tile: 0,
                bpp: 3,
                palette: "palette_main_spr".to_string(),
                palette_row: 4,
            },
            rect: [0, 0, 8, 8],
            sha1: "test".to_string(),
            duplicate_of: None,
            dynamic_policy: "stable".to_string(),
            runtime_material: Some("palette_lut".to_string()),
            runtime_colors_per_row: None,
            source_hflip: false,
            source_vflip: false,
        }],
        effects: vec![TileEffect {
            id: "palette_main_spr:8color:row4".to_string(),
            palette: "palette_main_spr".to_string(),
            palette_row: 4,
            colors_per_row: 8,
            index_to_rgba: vec![
                [0, 0, 0, 0xff],
                [1, 1, 1, 0xff],
                [2, 2, 2, 0xff],
                [21, 31, 41, 0xff],
                [4, 4, 4, 0xff],
                [5, 5, 5, 0xff],
                [6, 6, 6, 0xff],
                [7, 7, 7, 0xff],
            ],
            dynamic_policy: "stable".to_string(),
        }],
        mode7_source_chars: None,
        dialogue_glyph_atlas: None,
        dialogue_vwf_font: None,
        dialogue_vwf_glyph_atlas: None,
    };

    let (variant, stats) = render_modern_frame_software_variant_atlas(
        &frame,
        &[],
        &cells,
        &atlas,
        "palette_dung_bg_main",
        "palette_main_spr",
    );

    assert_eq!(&variant[0..4], &[21, 31, 41, 0xff]);
    assert_eq!(stats.stable_draws, 0);
    assert_eq!(stats.effect_draws, 1);
    assert_eq!(stats.fallback_draws, 0);
    assert_eq!(stats.stable_preview_draws, 0);
    assert_eq!(stats.stable_effect_draws, 0);
    assert_eq!(stats.dynamic_material_draws, 1);
}

/// Regression test for the BG-flip HD-sampling fix: a BG cell baked with
/// `hflip: true` must sample its HD-override art at the UN-FLIPPED source
/// coordinate, not the post-flip screen coordinate. Unlike
/// `source_keyed_overrides_recolor_bg_and_sprite` (which uses SOLID-color HD
/// cells and therefore cannot distinguish a coordinate bug from a passing test),
/// this uses a SPATIALLY-VARYING HD cell — color encodes the sampled `(x,y)` — so
/// a wrong `(lx,ly)` produces a different, detectably-wrong pixel.
///
/// Layout: one BG1 tile at screen (0,0), palette 2, base index 1 (cgram_idx =
/// 2*16+1 = 33). `cell.indices` holds the BAKED (post-hflip) pattern: opaque ONLY
/// at screen-local (0,0) — i.e. the pre-flip SOURCE tile was opaque at column 7,
/// which mirrors to baked column 0 under hflip. `cell.hflip = true`.
///
/// HD art (8x8, unflipped SOURCE orientation) encodes position:
/// `r(x,y) = x*32`, `g(x,y) = y*32`, `b = 128` (constant). The reference palette
/// at cgram_idx 33 is `[224, 128, 128, 0xff]` (R = 7*32, matching HD r at source
/// x=7 exactly), so the CORRECT un-flipped sample (source x=7, y=0) gives:
///   detail_r = 224/224 = 1.0 -> final_r = live_r = 24
///   detail_g = 0/128   = 0.0 -> final_g = 0
///   detail_b = 128/128 = 1.0 -> final_b = live_b = 8
/// All three predicted bytes (24, 0, 8) are `< 32` and multiples of 8, so the
/// render's internal 8->5->8 (c5) quantize/expand round-trips them losslessly
/// (`expand_brightness` at full brightness is the identity for c5 < 4) — the
/// assertion below compares exact final bytes, not an approximation.
///
/// A WRONG sample (the coordinate bug: reading screen coords `(sx,sy)=(0,0)`
/// instead of the un-flipped `(7,0)`) would read `hd_rgb(0,0) = [0,0,128]` ->
/// final_r = 0, NOT 24 — a different, failing result. (Confirmed by temporarily
/// reverting the un-flip at the 3 BG resolve sites: this test then fails,
/// asserting a 0 red byte where 24 is expected.)
#[test]
fn flipped_bg_cell_samples_unflipped_hd_source() {
    use crate::modern_hd_overrides::{HdCell, HdOverrideCtx, ModernHdOverrides};
    use std::collections::HashMap;

    let mut frame = ModernFrame::empty();
    frame.backdrop_color_rgba = [0, 0, 0, 0xff];
    frame.screen_enabled_main = 0x01; // BG1 only

    const CGRAM_IDX: usize = 2 * 16 + 1; // palette=2, index=1
    frame.cgram_rgba[CGRAM_IDX] = [24, 16, 8, 0xff]; // live

    const SOURCE_KEY: u64 = 0x0000_0009_0000_0000;
    let mut indices = [0u8; 64];
    indices[0] = 1; // baked (post-hflip) opaque pixel at screen-local (0,0)
    let bg_cells = vec![ModernIndexTile {
        id: 0,
        indices,
        source_key: SOURCE_KEY,
        hflip: true,
        vflip: false,
    }];
    frame.bg_layers[0]
        .index_tiles
        .push(ModernIndexTileInstance {
            cell_id: 0,
            source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
            screen_x: 0,
            screen_y: 0,
            palette: 2,
            // BG instance flip is always false; the CELL carries the baked flip.
            hflip: false,
            vflip: false,
            priority: false,
        });

    // Spatially-varying HD source art (unflipped orientation): r=x*32, g=y*32, b=128.
    let mut hd_rgba = vec![0u8; 8 * 8 * 4];
    for y in 0..8usize {
        for x in 0..8usize {
            let o = (y * 8 + x) * 4;
            hd_rgba[o] = (x as u8) * 32;
            hd_rgba[o + 1] = (y as u8) * 32;
            hd_rgba[o + 2] = 128;
            hd_rgba[o + 3] = 0xff;
        }
    }
    let hd_cell = HdCell {
        width: 8,
        height: 8,
        rgba: hd_rgba,
    };

    let mut reference = [[0u8; 4]; 256];
    reference[CGRAM_IDX] = [224, 128, 128, 0xff];

    let mut by_key = HashMap::new();
    by_key.insert(SOURCE_KEY, hd_cell);
    let store = ModernHdOverrides::from_parts(by_key, reference);
    let ctx = HdOverrideCtx::new(&store);

    let sprite_cells: Vec<ModernIndexTile> = Vec::new();
    let out = render_modern_frame_full_with_overrides(&frame, &bg_cells, &sprite_cells, &ctx);

    let off = 0usize; // screen (0,0) -> byte offset 0
    assert_eq!(
        &out[off..off + 3],
        &[24, 0, 8],
        "un-flipped HD sample must read source (7,0) (detail_r=1.0 -> final_r=24); \
         a wrong sample at screen/source (0,0) would give final_r=0"
    );
}

#[test]
fn upscale_nearest_block_replicates() {
    // 2×1 source, scale 2 → 4×2 output; each pixel a 2×2 block.
    let src = vec![10, 20, 30, 40, /*px1*/ 50, 60, 70, 80];
    let out = upscale_rgba_nearest(&src, 2, 1, 2);
    assert_eq!(out.len(), 4 * 2 * 4);
    // row 0: px0 px0 px1 px1
    assert_eq!(&out[0..4], &[10, 20, 30, 40]);
    assert_eq!(&out[4..8], &[10, 20, 30, 40]);
    assert_eq!(&out[8..12], &[50, 60, 70, 80]);
    // row 1 mirrors row 0
    let row1 = 4 * 4;
    assert_eq!(&out[row1..row1 + 4], &[10, 20, 30, 40]);
    // scale 1 is identity
    assert_eq!(upscale_rgba_nearest(&src, 2, 1, 1), src);
}

/// Minimal frame for the N× compositor tests: BG1 enabled on main, full brightness,
/// one fully-opaque 8×8 BG1 tile at screen (0,0), palette 0. No mosaic, no
/// per-scanline scroll, no overrides — takes the simple (parameterizable) path.
fn tiny_simple_bg_fixture() -> (ModernFrame, Vec<ModernIndexTile>) {
    let indices = [1u8; 64]; // fully opaque 8×8
    let cells = vec![ModernIndexTile {
        id: 0,
        indices,
        source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
        hflip: false,
        vflip: false,
    }];
    let mut frame = ModernFrame::empty();
    frame.backdrop_color_rgba = [0, 0, 0, 0xff];
    frame.brightness = 15;
    frame.screen_enabled_main = 0x01; // BG1
    frame.cgram_rgba[1] = [20 << 3, 10 << 3, 5 << 3, 0xff];
    frame.bg_layers[0]
        .index_tiles
        .push(ModernIndexTileInstance {
            cell_id: 0,
            source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
            screen_x: 0,
            screen_y: 0,
            palette: 0,
            hflip: false,
            vflip: false,
            priority: false,
        });
    (frame, cells)
}

#[test]
fn composite_scale1_is_identity_and_scale2_block_upscales() {
    // One opaque BG tile (no mosaic, no scanline scroll, no overrides).
    let (frame, bg_cells) = tiny_simple_bg_fixture();
    // Native reference.
    let native = render_modern_frame_full(&frame, &bg_cells, &[]); // 256×224×4
                                                                   // scale=2 via the new entry: every native pixel must equal its 2×2 block.
    let hd = render_modern_frame_full_scaled(
        &frame,
        &bg_cells,
        &[],
        &crate::modern_hd_overrides::HdOverrideCtx::disabled(),
        2,
    );
    assert_eq!(hd.len(), 512 * 448 * 4);
    for ny in 0..224usize {
        for nx in 0..256usize {
            let src = (ny * 256 + nx) * 4;
            for dy in 0..2 {
                for dx in 0..2 {
                    let o = ((ny * 2 + dy) * 512 + (nx * 2 + dx)) * 4;
                    assert_eq!(&hd[o..o + 3], &native[src..src + 3], "block ({nx},{ny})");
                }
            }
        }
    }
}

#[test]
fn scaled_entry_scale1_equals_native() {
    let (frame, bg_cells) = tiny_simple_bg_fixture();
    let native = render_modern_frame_full(&frame, &bg_cells, &[]);
    let via = render_modern_frame_full_scaled(
        &frame,
        &bg_cells,
        &[],
        &crate::modern_hd_overrides::HdOverrideCtx::disabled(),
        1,
    );
    assert_eq!(via, native);
}

#[test]
fn complex_frame_falls_back_to_native_upscaled() {
    // A mosaic-active frame: scale=2 output must equal the native render block-upscaled.
    let (mut frame, bg_cells) = tiny_simple_bg_fixture();
    frame.mosaic_size = 2;
    frame.mosaic_enabled = 0x01; // BG1 mosaic
    frame.screen_enabled_main |= 0x01; // BG1 enabled
    assert!(frame_uses_complex_bg_path(&frame));
    let native = render_modern_frame_full(&frame, &bg_cells, &[]);
    let expected = upscale_rgba_nearest(&native, 256, 224, 2);
    let hd = render_modern_frame_full_scaled(
        &frame,
        &bg_cells,
        &[],
        &crate::modern_hd_overrides::HdOverrideCtx::disabled(),
        2,
    );
    assert_eq!(hd, expected);
}

/// HD overrides must sample SUB-PIXEL at N×: at scale=2, two adjacent output pixels
/// of the SAME native texel (output (0,0) and (1,0) both map to native texel 0)
/// sample ADJACENT HD texels (0 and 1). A spatially-varying 16×16 HD cell (red =
/// column·16) makes those two pixels differ — impossible if the wiring sampled the
/// native texel coordinate instead of the output sub-pixel. Reverting the `(ox,oy)`
/// footprint sampling in `composite_index_tiles_c5` to the native texel (`nsx`) makes
/// this assertion fail (both output pixels collapse to HD texel 0).
#[test]
fn hd_override_samples_subpixel_at_scale2() {
    use crate::modern_hd_overrides::{HdCell, HdOverrideCtx, ModernHdOverrides};
    use std::collections::HashMap;

    const CGRAM_IDX: usize = 1; // palette 0, index 1
    const SOURCE_KEY: u64 = 0x0000_0007_0000_0000;

    let mut frame = ModernFrame::empty();
    frame.backdrop_color_rgba = [0, 0, 0, 0xff];
    frame.brightness = 15;
    frame.screen_enabled_main = 0x01; // BG1
    frame.cgram_rgba[CGRAM_IDX] = [128, 128, 128, 0xff]; // live

    let indices = [1u8; 64]; // fully opaque, base index 1 everywhere
    let bg_cells = vec![ModernIndexTile {
        id: 0,
        indices,
        source_key: SOURCE_KEY,
        hflip: false,
        vflip: false,
    }];
    frame.bg_layers[0]
        .index_tiles
        .push(ModernIndexTileInstance {
            cell_id: 0,
            source_key: crate::modern_hd_overrides::NO_SOURCE_KEY,
            screen_x: 0,
            screen_y: 0,
            palette: 0,
            hflip: false,
            vflip: false,
            priority: false,
        });

    // 16×16 (2×) HD art: red encodes the HD column (x·16), g/b constant 128.
    let mut hd_rgba = vec![0u8; 16 * 16 * 4];
    for y in 0..16usize {
        for x in 0..16usize {
            let o = (y * 16 + x) * 4;
            hd_rgba[o] = (x as u8) * 16;
            hd_rgba[o + 1] = 128;
            hd_rgba[o + 2] = 128;
            hd_rgba[o + 3] = 0xff;
        }
    }
    let hd_cell = HdCell {
        width: 16,
        height: 16,
        rgba: hd_rgba,
    };

    let mut reference = [[0u8; 4]; 256];
    reference[CGRAM_IDX] = [128, 128, 128, 0xff]; // detail baseline == live

    let mut by_key = HashMap::new();
    by_key.insert(SOURCE_KEY, hd_cell);
    let store = ModernHdOverrides::from_parts(by_key, reference);
    let ctx = HdOverrideCtx::new(&store);

    let hd2 = render_modern_frame_full_scaled(&frame, &bg_cells, &[], &ctx, 2);
    // Output (0,0) samples HD texel col 0 (red 0); output (1,0) — SAME native texel
    // 0 but sub-pixel — samples HD texel col 1 (red 16). They must differ in red.
    let p00 = 0usize; // (0,0)
    let p10 = 4usize; // (1,0)
    assert_eq!(hd2[p00], 0, "output (0,0) red from HD texel col 0");
    assert_eq!(
        hd2[p10], 16,
        "output (1,0) red from HD texel col 1 (sub-pixel)"
    );
    assert_ne!(
        hd2[p00], hd2[p10],
        "adjacent output pixels must sample adjacent HD texels"
    );

    // A block-upscale of the scale=1 render CANNOT reproduce the sub-pixel detail:
    // the N× output must differ from a nearest-upscale of the native render.
    let native1 = render_modern_frame_full_scaled(&frame, &bg_cells, &[], &ctx, 1);
    let block = upscale_rgba_nearest(&native1, 256, 224, 2);
    assert_ne!(
        hd2, block,
        "sub-pixel HD sampling must differ from a block upscale"
    );
}
