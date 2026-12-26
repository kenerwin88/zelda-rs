use super::*;
use crate::dialogue_ir::DialogueIrKind;

#[test]
fn bg3_vwf_glyph_runs_track_unaligned_glyphs_and_scroll() {
    let mut state = ZeldaState::new();
    state
        .messaging_text_mut()
        .load_decoded_dialogue(&[0, 1, 2, 0x78, 3]);
    for i in 0..126 {
        state.set_vwf_tile_word_at_byte_offset(i * 2, 0x3980 + i as u16);
    }

    state.record_bg3_vwf_glyph_run(1, 7, 0, 8, 1);
    assert_eq!(
        state.bg3_vwf_glyph_runs(),
        &[Bg3VwfGlyphRun {
            glyph_code: 1,
            origin_tile_number: 0x180,
            x: 7,
            y: 0,
            width: 8,
        }]
    );
    assert_eq!(state.bg3_vwf_glyph_run_dialogue_offsets(), &[1]);
    assert_eq!(
        state.bg3_vwf_glyph_run_dialogue_ir(0).map(|op| op.kind),
        Some(DialogueIrKind::Glyph { code: 1 })
    );
    state.scroll_bg3_vwf_glyph_runs_up_one_pixel();
    assert_eq!(state.bg3_vwf_glyph_runs()[0].y, -1);
    assert_eq!(state.bg3_vwf_glyph_run_dialogue_offsets(), &[1]);

    state.clear_bg3_vwf_glyph_runs();
    assert!(state.bg3_vwf_glyph_runs().is_empty());
    assert!(state.bg3_vwf_glyph_run_dialogue_offsets().is_empty());
}

#[test]
fn dialogue_snapshot_exposes_only_nmi_published_vwf_metadata() {
    let mut state = ZeldaState::new();
    state.set_main_module(14);
    state.set_submodule(2);
    state.set_vwf_tile_word_at_byte_offset(0, 0x0180);
    state.record_bg3_vwf_glyph_run(1, 0, 0, 6, 0);
    state.publish_bg3_vwf_glyph_runs();
    state.record_bg3_vwf_glyph_run(2, 6, 0, 6, 1);

    let before_dma = state.with_display_snapshot(|display| {
        display
            .published_bg3_vwf_glyph_runs()
            .iter()
            .map(|run| run.glyph_code)
            .collect::<Vec<_>>()
    });
    assert_eq!(before_dma, vec![1]);

    state.nmi_upload_bg3_text();
    let after_dma = state.with_display_snapshot(|display| {
        display
            .published_bg3_vwf_glyph_runs()
            .iter()
            .map(|run| run.glyph_code)
            .collect::<Vec<_>>()
    });
    assert_eq!(after_dma, vec![1, 2]);
}









