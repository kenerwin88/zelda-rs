//! ZeldaState runtime tests — dialogue.
//! Split mechanically from the hub file; bodies unchanged.

use super::*;

#[test]
fn dialogue_ir_for_decoded_bytes_uses_runtime_dialogue_flags() {
    let state = ZeldaState::new();

    let ops = state.dialogue_ir_for_decoded_bytes(&[
        0,
        TEXT_COMMAND_START_US + TEXT_CMD_2,
        TEXT_COMMAND_START_US + TEXT_CMD_WAIT,
        3,
    ]);

    assert_eq!(ops[0].kind, DialogueIrKind::Glyph { code: 0 });
    assert_eq!(ops[1].kind, DialogueIrKind::Line { line: 2 });
    assert_eq!(ops[2].kind, DialogueIrKind::Wait { duration: 3 });
}

#[test]
fn current_dialogue_message_id_setter_updates_native_state_and_ram() {
    let mut state = ZeldaState::new();

    state.set_current_dialogue_message_id(0x00c8);

    assert_eq!(state.current_dialogue_message_id(), 0x00c8);
    assert_eq!(read_le_u16(&state.wram_image(), DIALOGUE_MESSAGE_INDEX), 0x00c8);
}

#[test]
fn source_dialogue_ir_uses_authored_message_before_runtime_substitution() {
    let mut data = Vec::new();
    let mut ranges = vec![(0, 0); 96];
    put_test_asset(
        &mut data,
        &mut ranges,
        95,
        dialogue_source_sidecar_asset(&[vec![
            0,
            TEXT_COMMAND_START_US + TEXT_CMD_NAME,
            TEXT_COMMAND_START_US + TEXT_CMD_END_MESSAGE,
        ]]),
    );
    let mut state = ZeldaState::new();
    state.assets = Some(asset_pack_with_named_assets(
        data,
        ranges,
        &[(95, DIALOGUE_SOURCE_SIDECAR_ASSET_NAME)],
    ));
    state.messaging_text_mut().load_decoded_dialogue(&[
        0,
        1,
        TEXT_COMMAND_START_US + TEXT_CMD_END_MESSAGE,
    ]);

    let source_ir = state.current_source_dialogue_ir();
    let rendered_ir = state.current_dialogue_ir();

    assert_eq!(state.current_dialogue_message_id(), 0);
    assert_eq!(source_ir[0].kind, DialogueIrKind::Glyph { code: 0 });
    assert_eq!(source_ir[1].kind, DialogueIrKind::PlayerName);
    assert_eq!(source_ir[2].kind, DialogueIrKind::EndMessage);
    assert_eq!(rendered_ir[0].kind, DialogueIrKind::Glyph { code: 0 });
    assert_eq!(rendered_ir[1].kind, DialogueIrKind::Glyph { code: 1 });
    assert_eq!(rendered_ir[2].kind, DialogueIrKind::EndMessage);
}

#[test]
fn source_dialogue_ir_requires_named_semantic_sidecar_asset() {
    let legacy_dictionary = pack_test_memblk_arrays(&[vec![]]);
    let legacy_messages =
        pack_test_memblk_arrays(&[vec![0, TEXT_COMMAND_START_US + TEXT_CMD_END_MESSAGE]]);
    let legacy_asset = pack_test_memblk_arrays(&[legacy_dictionary, legacy_messages]);
    let mut data = Vec::new();
    let mut ranges = vec![(0, 0); 96];
    put_test_asset(&mut data, &mut ranges, 94, legacy_asset);
    put_test_asset(
        &mut data,
        &mut ranges,
        95,
        dialogue_source_sidecar_asset(&[vec![1, TEXT_COMMAND_START_US + TEXT_CMD_END_MESSAGE]]),
    );
    let mut state = ZeldaState::new();
    state.assets = Some(AssetPack::from_data_ranges(data, ranges));

    let source_ir = state.current_source_dialogue_ir();

    assert!(source_ir.is_empty());
}

#[test]
fn source_dialogue_ir_reads_named_semantic_sidecar_asset() {
    let mut data = Vec::new();
    let mut ranges = vec![(0, 0); 96];
    put_test_asset(
        &mut data,
        &mut ranges,
        95,
        dialogue_source_sidecar_asset(&[vec![1, TEXT_COMMAND_START_US + TEXT_CMD_END_MESSAGE]]),
    );
    let mut state = ZeldaState::new();
    state.assets = Some(asset_pack_with_named_assets(
        data,
        ranges,
        &[(95, DIALOGUE_SOURCE_SIDECAR_ASSET_NAME)],
    ));

    let source_ir = state.current_source_dialogue_ir();

    assert_eq!(source_ir[0].kind, DialogueIrKind::Glyph { code: 1 });
    assert_eq!(source_ir[1].kind, DialogueIrKind::EndMessage);
}

#[test]
fn deserialized_asset_pack_caches_dialogue_semantic_sidecar_after_first_read() {
    let sidecar =
        dialogue_source_sidecar_asset(&[vec![1, TEXT_COMMAND_START_US + TEXT_CMD_END_MESSAGE]]);
    let bytes = test_asset_pack_bytes(&[(DIALOGUE_SOURCE_SIDECAR_ASSET_NAME, sidecar)]);
    let asset_pack = AssetPack::parse(&bytes).unwrap();
    let restored: AssetPack =
        bincode::deserialize(&bincode::serialize(&asset_pack).unwrap()).unwrap();

    assert!(restored.dialogue_source_ir_table.get().is_none());

    let source_ir = restored.source_dialogue_ir_for_message(0).unwrap();

    assert_eq!(source_ir[0].kind, DialogueIrKind::Glyph { code: 1 });
    assert_eq!(source_ir[1].kind, DialogueIrKind::EndMessage);
    assert!(restored.dialogue_source_ir_table.get().is_some());
}

#[test]
fn asset_pack_parse_requires_named_dialogue_semantic_sidecar_when_kdialogue_exists() {
    let err = AssetPack::parse(&test_asset_pack_bytes(&[("kDialogue", vec![0])]))
        .err()
        .unwrap();

    assert!(err.contains("missing required kDialogueSourceSemantic"));
}

#[test]
fn asset_pack_parse_rejects_malformed_named_dialogue_semantic_sidecar() {
    let err = AssetPack::parse(&test_asset_pack_bytes(&[
        ("kDialogue", vec![0]),
        ("kDialogueSourceSemantic", b"not semantic".to_vec()),
    ]))
    .err()
    .unwrap();

    assert!(err.contains("invalid semantic sidecar magic"));
}

#[test]
fn source_render_dialogue_ir_expands_runtime_number_commands() {
    let mut data = Vec::new();
    let mut ranges = vec![(0, 0); 96];
    put_test_asset(
        &mut data,
        &mut ranges,
        95,
        dialogue_source_sidecar_asset(&[vec![
            TEXT_COMMAND_START_US + TEXT_CMD_NUMBER,
            1,
            TEXT_COMMAND_START_US + TEXT_CMD_END_MESSAGE,
        ]]),
    );
    let mut state = ZeldaState::new();
    state.assets = Some(asset_pack_with_named_assets(
        data,
        ranges,
        &[(95, DIALOGUE_SOURCE_SIDECAR_ASSET_NAME)],
    ));
    state
        .game_state
        .messaging
        .dialogue_number
        .set_packed_digits(0x42, 0);

    let source_ir = state.current_source_dialogue_ir();
    let render_ir = state.current_source_render_dialogue_ir();

    assert_eq!(source_ir[0].kind, DialogueIrKind::Number { slot: 1 });
    assert_eq!(render_ir[0].kind, DialogueIrKind::Glyph { code: 0x38 });
    assert_eq!(render_ir[1].kind, DialogueIrKind::EndMessage);
}

#[test]
fn visible_source_render_dialogue_ir_tracks_live_read_position() {
    let mut data = Vec::new();
    let mut ranges = vec![(0, 0); 96];
    put_test_asset(
        &mut data,
        &mut ranges,
        95,
        dialogue_source_sidecar_asset(&[vec![
            TEXT_COMMAND_START_US + TEXT_CMD_COLOR,
            2,
            0,
            1,
            TEXT_COMMAND_START_US + TEXT_CMD_END_MESSAGE,
        ]]),
    );
    let mut state = ZeldaState::new();
    state.assets = Some(asset_pack_with_named_assets(
        data,
        ranges,
        &[(95, DIALOGUE_SOURCE_SIDECAR_ASSET_NAME)],
    ));
    state.messaging_text_mut().load_decoded_dialogue(&[
        0,
        1,
        TEXT_COMMAND_START_US + TEXT_CMD_END_MESSAGE,
    ]);
    state.messaging_state_mut().set_dialogue_msg_read_pos(1);

    let render_ir = state.current_visible_source_render_dialogue_ir();
    let visible_kinds = render_ir.iter().map(|op| &op.kind).collect::<Vec<_>>();

    assert_eq!(
        visible_kinds,
        vec![
            &DialogueIrKind::Color { color: 2 },
            &DialogueIrKind::Glyph { code: 0 },
        ]
    );
    assert_eq!(
        render_ir.iter().map(|op| op.offset).collect::<Vec<_>>(),
        vec![0, 0]
    );
}

