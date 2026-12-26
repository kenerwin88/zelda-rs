use super::*;

#[test]
fn music_global_emission_preserves_pre_cleanup_order_and_dsp_phases() {
    // Frozen by executing the pre-extraction emit_music_window block.
    // Equal keys retain input order; EON prioritizes population then value.
    let events = [
        (9, 31, 0x4d, 1),
        (8, 2, 0x0c, 50),
        (9, 7, 0x4d, 3),
        (9, 5, 0x4c, 255),
        (9, 11, 0x0c, 60),
        (9, 13, 0x0c, 61),
        (9, 15, 0x4d, 5),
        (9, 17, 0x5c, 255),
        (9, 19, 0x4d, 3),
    ]
    .into_iter()
    .map(|(offset, dsp_cycle, register, value)| {
        (
            offset,
            crate::modern_music_globals::ModernMusicGlobalEvent {
                dsp_cycle,
                register,
                value,
                ..Default::default()
            },
        )
    })
    .collect();
    let mut sequencer = ModernAudioSequencer::default();
    let mut frame = AudioEventFrame::from_route_and_dsp_writes(AudioRouteState::default(), &[]);
    frame.events.clear();
    sequencer.emit_music_global_events(&mut frame, events);
    let emitted = frame
        .events
        .iter()
        .map(|event| {
            let AudioEventKind::GlobalParameter { register, value } = event.kind else {
                panic!("unexpected global event: {:?}", event.kind);
            };
            assert!(event.parity_dsp.is_none());
            (event.sample_offset, event.timer_cycles, register, value)
        })
        .collect::<Vec<_>>();
    assert_eq!(
        emitted,
        [
            (8, 2, 0x0c, 50),
            (9, 11, 0x0c, 60),
            (9, 13, 0x0c, 61),
            (9, 15, 0x4d, 5),
            (9, 7, 0x4d, 3),
            (9, 19, 0x4d, 3),
            (9, 31, 0x4d, 1),
        ]
    );
    assert_eq!(sequencer.music_echo_mask, 1);
}

#[test]
fn note_off_origins_preserve_pre_cleanup_boundaries_and_insertion_order() {
    use AudioEventKind::{NoteOff, SetNoteOrigin, SetPitchWord};
    use AudioNoteOrigin::{Music, Sfx};
    // Frozen by executing both original insertion walks. Deliberately
    // unsorted offsets expose accidental sorting or forward-index insertion.
    let mut frame = AudioEventFrame::from_route_and_dsp_writes(AudioRouteState::default(), &[]);
    frame.events.clear();
    for (offset, kind) in [
        (10, NoteOff { voice: 2 }),
        (9, NoteOff { voice: 2 }),
        (9, NoteOff { voice: 1 }),
        (
            8,
            SetPitchWord {
                voice: 2,
                pitch_word: 123,
            },
        ),
        (11, NoteOff { voice: 2 }),
        (9, NoteOff { voice: 2 }),
    ] {
        push_event_at(&mut frame, offset, kind);
    }
    mark_frame_note_offs_for_voice_before_as_music(&mut frame, 2, 10);
    mark_frame_note_off_at_as_sfx(&mut frame, 2, 10);
    let emitted = frame
        .events
        .iter()
        .map(|event| {
            assert_eq!(event.timer_cycles, 0);
            assert!(event.parity_dsp.is_none());
            (event.sample_offset, event.kind.clone())
        })
        .collect::<Vec<_>>();
    assert_eq!(
        emitted,
        [
            (
                10,
                SetNoteOrigin {
                    voice: 2,
                    origin: Sfx
                }
            ),
            (10, NoteOff { voice: 2 }),
            (
                9,
                SetNoteOrigin {
                    voice: 2,
                    origin: Music
                }
            ),
            (9, NoteOff { voice: 2 }),
            (9, NoteOff { voice: 1 }),
            (
                8,
                SetPitchWord {
                    voice: 2,
                    pitch_word: 123
                }
            ),
            (11, NoteOff { voice: 2 }),
            (
                9,
                SetNoteOrigin {
                    voice: 2,
                    origin: Music
                }
            ),
            (9, NoteOff { voice: 2 }),
        ]
    );
}

#[test]
fn music_note_offsets_leave_dsp_pipeline_latency_to_the_renderer() {
    assert_eq!(music_dsp_adsr1(1, 81, 0xff), 0xff);
    assert_eq!(dsp_write_render_offset(0), 0);
    assert_eq!(dsp_write_render_offset(533), 533);
}

#[test]
fn bank1_id1_preserves_music_register_writes_before_first_interrupt() {
    let mut sequencer = ModernAudioSequencer::default();
    let clock = (7, 0x40);
    sequencer.previous_sfx_clock = Some(clock);
    let first_interrupt = sfx_overflow_positions_after(clock, -1, 2)[1] as i32;
    let mut frame = AudioEventFrame::from_route_and_dsp_writes(AudioRouteState::default(), &[]);
    push_event_at(
        &mut frame,
        first_interrupt - 1,
        AudioEventKind::VoiceParameter {
            voice: 7,
            parameter: VoiceParameterKind::PitchLow,
            value: 0x86,
        },
    );
    push_event_at(
        &mut frame,
        first_interrupt + 1,
        AudioEventKind::VoiceParameter {
            voice: 7,
            parameter: VoiceParameterKind::PitchHigh,
            value: 0x16,
        },
    );

    sequencer.reconcile_bank1_id1_command(
        true,
        &mut frame,
        &mut ModernAudioSequenceStats::default(),
    );

    assert!(frame.events.iter().any(|event| {
        event.sample_offset == first_interrupt - 1
            && matches!(
                event.kind,
                AudioEventKind::VoiceParameter {
                    voice: 7,
                    parameter: VoiceParameterKind::PitchLow,
                    value: 0x86,
                }
            )
    }));
    assert!(!frame.events.iter().any(|event| {
        event.sample_offset == first_interrupt + 1 && audio_event_voice(&event.kind) == Some(7)
    }));
    assert!(frame.events.iter().any(|event| {
        event.sample_offset == first_interrupt
            && matches!(event.kind, AudioEventKind::NoteOff { voice: 7 })
    }));
}

#[test]
fn catalog_echo_send_never_invents_a_global_echo_enable_bit() {
    assert!(!catalog_echo_send(true, 7, 0x1f));
    assert!(catalog_echo_send(true, 7, 0x9f));
    assert!(!catalog_echo_send(true, 4, 0));
    assert!(!catalog_echo_send(false, 7, 0xff));
}

#[test]
fn keyon_without_an_echo_event_inherits_the_global_echo_mask() {
    let sequencer = ModernAudioSequencer {
        music_echo_mask: 0x1f,
        ..ModernAudioSequencer::default()
    };
    let mut frame = AudioEventFrame::from_route_and_dsp_writes(AudioRouteState::default(), &[]);
    push_event_at(
        &mut frame,
        164,
        AudioEventKind::KeyOnVoice {
            voice: 6,
            source: 16,
            adsr1: 142,
            adsr2: 224,
            gain: 184,
            volume_left: 63,
            volume_right: 63,
            rate_counter: 0,
        },
    );

    sequencer.ensure_keyons_have_echo_state(&mut frame);

    assert!(frame.events.iter().any(|event| {
        event.sample_offset == 164
            && matches!(
                event.kind,
                AudioEventKind::SetEchoSend {
                    voice: 6,
                    enabled: false,
                }
            )
    }));
}

#[test]
fn sfx_owned_echo_writes_are_absent_from_music_globals() {
    let mut sequencer = ModernAudioSequencer::default();
    let mut frame = AudioEventFrame::from_route_and_dsp_writes(AudioRouteState::default(), &[]);

    sequencer.emit_music_globals_at_position(0x0b, 1000, &mut frame);

    let values = frame
        .events
        .iter()
        .filter_map(|event| match event.kind {
            AudioEventKind::GlobalParameter {
                register: 0x4d,
                value,
            } => Some(value),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert!(values.is_empty());
    assert_eq!(sequencer.music_echo_mask, 0);
}

#[test]
fn absolute_echo_chain_preserves_driver_order_and_timing() {
    let mut sequencer = ModernAudioSequencer::default();
    let mut frame = AudioEventFrame::from_route_and_dsp_writes(AudioRouteState::default(), &[]);

    sequencer.emit_music_globals_at_position(0x03, 2651, &mut frame);

    let values = frame
        .events
        .iter()
        .filter_map(|event| match event.kind {
            AudioEventKind::GlobalParameter {
                register: 0x4d,
                value,
            } => Some((event.sample_offset, value)),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        values,
        vec![(86, 63), (103, 31), (121, 15), (141, 7), (161, 3)]
    );
    assert_eq!(sequencer.music_echo_mask, 3);
}

#[test]
fn bank2_id9_preserves_music_writes_before_its_voice_takeover() {
    let mut sequencer = ModernAudioSequencer {
        previous_sfx_clock: Some((54, 104)),
        ..ModernAudioSequencer::default()
    };
    let mut frame = AudioEventFrame::from_route_and_dsp_writes(AudioRouteState::default(), &[]);
    let takeover_offset = sfx_overflow_positions_after((54, 104), -1, 51)[1] as i32;
    push_event_at(
        &mut frame,
        takeover_offset - 128,
        AudioEventKind::VoiceParameter {
            voice: 5,
            parameter: VoiceParameterKind::PitchLow,
            value: 0x8b,
        },
    );
    push_event_at(
        &mut frame,
        0,
        AudioEventKind::KeyOnVoice {
            voice: 5,
            source: 12,
            adsr1: 0,
            adsr2: 0,
            gain: 0,
            volume_left: 0,
            volume_right: 0,
            rate_counter: 0,
        },
    );

    sequencer.reconcile_bank2_id9_command(
        true,
        &mut frame,
        &mut ModernAudioSequenceStats::default(),
    );

    assert!(frame.events.iter().any(|event| {
        event.sample_offset == takeover_offset - 128
            && matches!(
                event.kind,
                AudioEventKind::VoiceParameter {
                    voice: 5,
                    parameter: VoiceParameterKind::PitchLow,
                    value: 0x8b,
                }
            )
    }));
    assert!(!frame.events.iter().any(|event| {
        event.sample_offset == 0
            && matches!(
                event.kind,
                AudioEventKind::KeyOnVoice {
                    voice: 5,
                    source: 12,
                    ..
                }
            )
    }));
}

#[test]
fn mixed_music_keyon_restores_the_note_before_bank2_id9_takes_it() {
    let mut sequencer = ModernAudioSequencer {
        last_music_track: 0x03,
        music_frame_position: 3255,
        music_sample_position: 3255 * MUSIC_NATIVE_FRAME_SAMPLES,
        ..ModernAudioSequencer::default()
    };
    let mut frame = AudioEventFrame::from_route_and_dsp_writes(AudioRouteState::default(), &[]);
    let mut stats = ModernAudioSequenceStats::default();

    sequencer.emit_music_latch_side_effects(&mut frame, &mut stats);

    assert!(
        frame.events.iter().any(|event| {
            event.sample_offset == 288
                && matches!(
                    event.kind,
                    AudioEventKind::DspKeyOn {
                        voice: 5,
                        instrument: 10,
                        ..
                    }
                )
        }),
        "events={:#?}",
        frame.events
    );
}
use crate::game_output::{AudioQueueState, MusicControlState, SpcSequencerState};

#[test]
fn sfx_clock_reproduces_phase_dependent_program_boundaries() {
    let cases = [
        ((6, 104), [(2, 3), (6, 7), (11, 1), (15, 5)]),
        ((8, 72), [(2, 4), (6, 7), (11, 2), (15, 6)]),
        ((54, 168), [(2, 1), (6, 5), (10, 8), (15, 3)]),
        ((42, 120), [(2, 3), (6, 6), (11, 0), (15, 4)]),
    ];

    for ((timer_cycles, sfx_timer_accum), expected) in cases {
        let actual = std::array::from_fn(|step| {
            sfx_clock_target(timer_cycles, sfx_timer_accum, 3 + step * 8)
        });
        assert_eq!(actual, expected);
    }
}

#[test]
fn zero_phase_waits_until_sample_64_for_its_first_timer_tick() {
    assert_eq!(sfx_first_boundary(0), 64);
    assert_eq!(sfx_timer_tick_count(0), 8);
    assert_eq!(sfx_first_boundary(1), 63);
    assert_eq!(sfx_timer_tick_count(1), 8);
    assert_eq!(sfx_first_boundary(64), 0);
    assert_eq!(sfx_timer_tick_count(64), 9);
    assert_eq!(sfx_timer_cycles_after_frame(42), 64);
    assert_eq!(sfx_timer_cycles_after_frame(64), 22);
}

#[test]
fn route_bank_one_effect_01_uses_observed_two_frame_lead_in() {
    let program = lookup_sfx_program_for_context(
        1,
        0x01,
        ModernSfxRuntimeContext {
            source_slot: 1,
            active_voice_mask: 0x5f,
        },
    )
    .unwrap();
    assert_eq!(program.variant_hash, 0x38d22304);

    let exact = exact_sfx_dsp_step(1, 0x01, program.variant_hash, 0, program.steps[0]).unwrap();
    assert_eq!(exact.command_delay_frames, 2);
    assert_eq!(exact.scheduler_tick_index, 4);
    assert_eq!(exact.volume_left, 44);

    let retrigger =
        exact_sfx_dsp_step(1, 0x01, program.variant_hash, 1, program.steps[1]).unwrap();
    assert_eq!(retrigger.command_delay_frames, 4);
    assert_eq!(retrigger.scheduler_tick_index, 6);
    assert_eq!(retrigger.volume_left, 75);
}

#[test]
fn route_bank_one_effect_2b_uses_observed_scheduler_boundaries() {
    let program = lookup_sfx_program_for_context(
        1,
        0x2b,
        ModernSfxRuntimeContext {
            source_slot: 1,
            active_voice_mask: 0x7f,
        },
    )
    .unwrap();
    assert_eq!(program.variant_hash, 0x78dac40b);

    let first = exact_sfx_dsp_step(1, 0x2b, program.variant_hash, 0, program.steps[0]).unwrap();
    let second =
        exact_sfx_dsp_step(1, 0x2b, program.variant_hash, 1, program.steps[1]).unwrap();
    let third = exact_sfx_dsp_step(1, 0x2b, program.variant_hash, 2, program.steps[2]).unwrap();
    let fourth =
        exact_sfx_dsp_step(1, 0x2b, program.variant_hash, 3, program.steps[3]).unwrap();
    assert_eq!(
        (first.command_delay_frames, first.scheduler_tick_index),
        (2, 3)
    );
    assert_eq!(
        (second.command_delay_frames, second.scheduler_tick_index),
        (6, 7)
    );
    assert_eq!(
        (third.command_delay_frames, third.scheduler_tick_index),
        (11, 1)
    );
    assert_eq!(
        (fourth.command_delay_frames, fourth.scheduler_tick_index),
        (15, 5)
    );
    assert_eq!(
        (
            first.duration_samples,
            second.duration_samples,
            third.duration_samples,
            fourth.duration_samples
        ),
        (1792, 1728, 1792, 1728)
    );
}

#[test]
fn bank_zero_effect_03_waits_for_its_observed_key_on_boundary() {
    let program = lookup_sfx_program_for_context(
        0,
        0x03,
        ModernSfxRuntimeContext {
            source_slot: 0,
            active_voice_mask: 0x24,
        },
    )
    .unwrap();
    assert_eq!(program.variant_hash, 0x83cc46a8);

    for (step_index, expected_pitch) in [(0, 450), (1, 356)] {
        let exact = exact_sfx_dsp_step(
            0,
            0x03,
            program.variant_hash,
            step_index,
            program.steps[step_index],
        )
        .unwrap();
        assert_eq!(
            (exact.command_delay_frames, exact.scheduler_tick_index),
            (2, 4)
        );
        assert_eq!(exact.dsp_pitch, expected_pitch);
    }
}

#[test]
fn bank_zero_effect_03_retriggers_from_persistent_sfx_clock_state() {
    let program = lookup_sfx_program_for_context(
        0,
        0x03,
        ModernSfxRuntimeContext {
            source_slot: 0,
            active_voice_mask: 0x24,
        },
    )
    .unwrap();
    let exact = exact_sfx_dsp_step(0, 0x03, program.variant_hash, 0, program.steps[0]).unwrap();
    let mut sequencer = ModernAudioSequencer {
        previous_sfx_clock: Some((42, 72)),
        ..ModernAudioSequencer::default()
    };
    sequencer.looping_sfx_voices[7] = Some(LoopingSfxVoice {
        step: program.steps[0],
        exact,
        overflows_remaining: 1,
        active: true,
        active_overflows: 193,
        gap_overflows: 2,
        retriggers_remaining: u8::MAX,
        retrigger_index: 0,
        staggered_chime: false,
    });

    let mut frame = AudioEventFrame::from_route_and_dsp_writes(AudioRouteState::default(), &[]);
    let mut stats = ModernAudioSequenceStats::default();
    sequencer.advance_looping_sfx(&mut frame, &mut stats);
    assert!(frame.events.iter().any(|event| {
        event.sample_offset == 214 && matches!(event.kind, AudioEventKind::NoteOff { voice: 7 })
    }));

    sequencer.previous_sfx_clock = Some((0, 8));
    let mut frame = AudioEventFrame::from_route_and_dsp_writes(AudioRouteState::default(), &[]);
    sequencer.advance_looping_sfx(&mut frame, &mut stats);
    assert!(frame.events.iter().any(|event| {
        event.sample_offset == 320
            && matches!(
                event.kind,
                AudioEventKind::NoteOn { voice: 7, .. }
                    | AudioEventKind::KeyOnVoice { voice: 7, .. }
            )
    }));
    let looping = sequencer.looping_sfx_voices[7].unwrap();
    assert!(looping.active);
    assert_eq!(looping.overflows_remaining, 193);
}

#[test]
fn duration_bounded_sfx_voice_expires_from_variant_context() {
    let mut sequencer = ModernAudioSequencer::default();
    let route = AudioRouteState {
        queue: AudioQueueState {
            input: [0, 0xfe, 0, 0],
            ..AudioQueueState::default()
        },
        ..AudioRouteState::default()
    };

    sequencer.sequence_route(route);
    assert_eq!(sequencer.active_voice_mask & (1 << 1), 1 << 1);

    for _ in 0..6 {
        sequencer.sequence_route(route);
    }

    assert_eq!(sequencer.active_voice_mask & (1 << 1), 0);
}

#[test]
fn same_voice_catalog_steps_advance_across_declared_frame_durations() {
    let mut sequencer = ModernAudioSequencer::default();
    let route = AudioRouteState {
        queue: AudioQueueState {
            input: [0, 0, 0, 0x0a],
            ..AudioQueueState::default()
        },
        ..AudioRouteState::default()
    };

    let program = lookup_sfx_program_for_context(
        2,
        0x0a,
        ModernSfxRuntimeContext {
            source_slot: 2,
            active_voice_mask: 0,
        },
    )
    .unwrap();
    assert_eq!(program.variant_hash, 0xdea3d882);
    assert_eq!(
        exact_sfx_dsp_step(2, 0x0a, program.variant_hash, 0, program.steps[0])
            .unwrap()
            .command_delay_frames,
        2
    );

    let command = sequencer.sequence_route(route);
    let lead_in = sequencer.sequence_route(route);
    let first = sequencer.sequence_route(route);
    let inter_step_gap = sequencer.sequence_route(route);
    let second = sequencer.sequence_route(route);
    let after_second = sequencer.sequence_route(route);

    assert!(!command
        .events
        .iter()
        .any(|event| matches!(event.kind, AudioEventKind::NoteOn { voice: 7, .. })));
    assert!(!lead_in
        .events
        .iter()
        .any(|event| matches!(event.kind, AudioEventKind::NoteOn { voice: 7, .. })));

    assert_eq!(
        first
            .events
            .iter()
            .filter(|event| matches!(event.kind, AudioEventKind::NoteOn { voice: 7, .. }))
            .count(),
        1
    );
    assert!(!inter_step_gap
        .events
        .iter()
        .any(|event| matches!(event.kind, AudioEventKind::NoteOn { voice: 7, .. })));
    assert_eq!(
        second
            .events
            .iter()
            .filter(|event| matches!(event.kind, AudioEventKind::NoteOn { voice: 7, .. }))
            .count(),
        1
    );
    assert!(!after_second
        .events
        .iter()
        .any(|event| matches!(event.kind, AudioEventKind::NoteOn { voice: 7, .. })));
}

#[test]
fn catalog_steps_emit_route_derived_stereo_pan() {
    let mut sequencer = ModernAudioSequencer::default();
    let route = AudioRouteState {
        queue: AudioQueueState {
            input: [0, 0x03, 0, 0],
            ..AudioQueueState::default()
        },
        ..AudioRouteState::default()
    };
    sequencer.sequence_route(route);
    sequencer.sequence_route(route);
    let frame = sequencer.sequence_route(route);

    assert!(frame.events.iter().any(|event| matches!(
        event.kind,
        AudioEventKind::SetPan {
            voice: 7,
            pan: -127
        }
    )));
    assert!(frame
        .events
        .iter()
        .any(|event| matches!(event.kind, AudioEventKind::SetPan { voice: 6, pan: 127 })));
}

#[test]
fn sequences_music_track_into_play_and_note_intents() {
    let mut sequencer = ModernAudioSequencer::default();
    let route = AudioRouteState {
        music: MusicControlState {
            music_control: 0x12,
            ..MusicControlState::default()
        },
        ..AudioRouteState::default()
    };
    let frame = sequencer.sequence_route(route);

    assert!(frame
        .events
        .iter()
        .any(|event| matches!(event.kind, AudioEventKind::PlayMusic { track: 0x12 })));
    assert!(!frame
        .events
        .iter()
        .any(|event| matches!(event.kind, AudioEventKind::DspKeyOn { .. })));
    assert_eq!(sequencer.last_stats().music_commands, 1);
    assert_eq!(sequencer.last_stats().note_events, 0);

    for _ in 0..3 {
        let lead_in = sequencer.sequence_route(route);
        assert!(!lead_in
            .events
            .iter()
            .any(|event| matches!(event.kind, AudioEventKind::DspKeyOn { .. })));
    }

    let first_notes = sequencer.sequence_route(route);
    assert_eq!(
        first_notes
            .events
            .iter()
            .filter(|event| matches!(
                event.kind,
                AudioEventKind::DspKeyOn { instrument: 10, .. }
            ))
            .count(),
        2
    );
    assert_eq!(sequencer.last_stats().note_events, 2);
}

#[test]
fn engine_music_cursor_follows_exact_host_audio_windows() {
    let mut sequencer = ModernAudioSequencer::default();
    let route = AudioRouteState {
        music: MusicControlState {
            last_music_control: 0x01,
            ..MusicControlState::default()
        },
        ..AudioRouteState::default()
    };

    sequencer.sequence_engine_commands_for_samples(
        route,
        EngineAudioCommandBatch::from_legacy_ports([0x01, 0, 0, 0]),
        533,
    );
    assert_eq!(sequencer.music_sample_position, 0);

    sequencer.sequence_engine_commands_for_samples(
        route,
        EngineAudioCommandBatch::default(),
        534,
    );
    assert_eq!(sequencer.music_sample_position, 533);

    sequencer.sequence_engine_commands_for_samples(
        route,
        EngineAudioCommandBatch::default(),
        533,
    );
    assert_eq!(sequencer.music_sample_position, 1_067);
}

#[test]
fn queued_track_outlives_stale_music_control_after_live_port_clears() {
    let mut sequencer = ModernAudioSequencer::default();
    sequencer.sequence_route(AudioRouteState {
        queue: AudioQueueState {
            input: [0x14, 0, 0, 0],
            ..AudioQueueState::default()
        },
        music: MusicControlState {
            music_control: 0x10,
            queued_music_control: 0x10,
            last_music_control: 0x14,
            ..MusicControlState::default()
        },
        ..AudioRouteState::default()
    });

    let continued = sequencer.sequence_route(AudioRouteState {
        music: MusicControlState {
            music_control: 0x10,
            queued_music_control: 0x10,
            last_music_control: 0x14,
            ..MusicControlState::default()
        },
        ..AudioRouteState::default()
    });

    assert_eq!(sequencer.last_music_track, 0x14);
    assert!(!continued
        .events
        .iter()
        .any(|event| matches!(event.kind, AudioEventKind::PlayMusic { track: 0x10 })));
}

#[test]
fn transition_command_keeps_advancing_the_active_track() {
    let mut sequencer = ModernAudioSequencer::default();
    sequencer.sequence_route(AudioRouteState {
        queue: AudioQueueState {
            input: [0x01, 0, 0, 0],
            ..AudioQueueState::default()
        },
        ..AudioRouteState::default()
    });
    let before = sequencer.music_frame_position;

    let transition = sequencer.sequence_route(AudioRouteState {
        queue: AudioQueueState {
            input: [0xf1, 0, 0, 0],
            ..AudioQueueState::default()
        },
        ..AudioRouteState::default()
    });

    assert_eq!(sequencer.last_music_track, 0x01);
    assert_eq!(sequencer.music_frame_position, before + 1);
    assert!(!transition
        .events
        .iter()
        .any(|event| matches!(event.kind, AudioEventKind::SetMusicVolume { .. })));
    assert_eq!(sequencer.last_stats().ignored_commands, 0);

    let fading = sequencer.sequence_route(AudioRouteState {
        queue: AudioQueueState {
            input: [0xf1, 0, 0, 0],
            ..AudioQueueState::default()
        },
        ..AudioRouteState::default()
    });
    assert!(fading.events.iter().any(|event| matches!(
        event.kind,
        AudioEventKind::SetMusicVolume { value } if value < 0x60
    )));
    assert_eq!(sequencer.last_stats().ignored_commands, 0);
}

#[test]
fn looping_house_music_keeps_emitting_after_the_capture_frontier() {
    let mut sequencer = ModernAudioSequencer::default();
    sequencer.sequence_route(AudioRouteState {
        queue: AudioQueueState {
            input: [0x03, 0, 0, 0],
            ..AudioQueueState::default()
        },
        ..AudioRouteState::default()
    });

    let mut notes_after_capture = 0usize;
    for frame_index in 1..=7_000 {
        let frame = sequencer.sequence_route(AudioRouteState {
            music: MusicControlState {
                last_music_control: 0x03,
                ..MusicControlState::default()
            },
            ..AudioRouteState::default()
        });
        if frame_index > 5_200 {
            notes_after_capture += frame
                .events
                .iter()
                .filter(|event| matches!(event.kind, AudioEventKind::DspKeyOn { .. }))
                .count();
        }
    }

    assert!(
        notes_after_capture > 0,
        "track 3 must loop instead of becoming permanently silent after its captured events end"
    );
}

#[test]
fn transition_fade_runs_for_the_full_128_music_ticks() {
    let mut sequencer = ModernAudioSequencer::default();
    sequencer.sequence_route(AudioRouteState {
        queue: AudioQueueState {
            input: [0x0b, 0, 0, 0],
            ..AudioQueueState::default()
        },
        ..AudioRouteState::default()
    });
    sequencer.sequence_route(AudioRouteState {
        queue: AudioQueueState {
            input: [0xf1, 0, 0, 0],
            ..AudioQueueState::default()
        },
        ..AudioRouteState::default()
    });

    let mut volume_changes = Vec::new();
    for _ in 0..160 {
        let frame = sequencer.sequence_route(AudioRouteState {
            queue: AudioQueueState {
                input: [0xf1, 0, 0, 0],
                ..AudioQueueState::default()
            },
            ..AudioRouteState::default()
        });
        volume_changes.extend(frame.events.iter().filter_map(|event| match event.kind {
            AudioEventKind::SetMusicVolume { value } => Some(value),
            _ => None,
        }));
    }

    assert_eq!(volume_changes.len(), 0x80);
    assert_eq!(volume_changes.first(), Some(&0x5f));
    assert_eq!(volume_changes.last(), Some(&0));
    assert!(volume_changes.windows(2).all(|pair| pair[1] <= pair[0]));
    assert_eq!(sequencer.music_master_fade_ticks, 0);
    assert_eq!(sequencer.music_master_volume, 0);
}

#[test]
fn receipt_mode_does_not_apply_music_master_fade_twice() {
    let mut sequencer = ModernAudioSequencer {
        engine_receipt_mode: true,
        ..ModernAudioSequencer::default()
    };
    sequencer.sequence_route(AudioRouteState {
        queue: AudioQueueState {
            input: [0x0b, 0, 0, 0],
            ..AudioQueueState::default()
        },
        ..AudioRouteState::default()
    });
    sequencer.sequence_route(AudioRouteState {
        queue: AudioQueueState {
            input: [0xf1, 0, 0, 0],
            ..AudioQueueState::default()
        },
        ..AudioRouteState::default()
    });

    let fading = sequencer.sequence_route(AudioRouteState {
        queue: AudioQueueState {
            input: [0xf1, 0, 0, 0],
            ..AudioQueueState::default()
        },
        ..AudioRouteState::default()
    });

    assert!(sequencer.music_master_fade_ticks < 0x80);
    assert!(!fading
        .events
        .iter()
        .any(|event| matches!(event.kind, AudioEventKind::SetMusicVolume { .. })));
}

#[test]
fn zero_lead_in_track_emits_its_first_notes_on_the_command_frame() {
    let mut sequencer = ModernAudioSequencer::default();
    let frame = sequencer.sequence_route(AudioRouteState {
        queue: AudioQueueState {
            input: [0x07, 0, 0, 0],
            ..AudioQueueState::default()
        },
        music: MusicControlState {
            last_music_control: 0x07,
            ..MusicControlState::default()
        },
        ..AudioRouteState::default()
    });

    assert!(frame.events.iter().any(|event| matches!(
        event.kind,
        AudioEventKind::DspKeyOn { instrument: 0, .. }
            | AudioEventKind::DspKeyOn { instrument: 9, .. }
            | AudioEventKind::DspKeyOn { instrument: 10, .. }
            | AudioEventKind::DspKeyOn { instrument: 22, .. }
    )));
    assert_eq!(sequencer.music_frame_position, 0);
}

#[test]
fn active_track_one_uses_trace_backed_delayed_multi_note_sequence() {
    let mut sequencer = ModernAudioSequencer::default();
    let route = AudioRouteState {
        music: MusicControlState {
            last_music_control: 0x01,
            ..MusicControlState::default()
        },
        ..AudioRouteState::default()
    };

    let start = sequencer.sequence_route(route);
    assert!(start
        .events
        .iter()
        .any(|event| matches!(event.kind, AudioEventKind::PlayMusic { track: 0x01 })));
    assert!(!start
        .events
        .iter()
        .any(|event| matches!(event.kind, AudioEventKind::DspKeyOn { voice: 0, .. })));

    for _ in 0..6 {
        let frame = sequencer.sequence_route(route);
        assert!(!frame
            .events
            .iter()
            .any(|event| matches!(event.kind, AudioEventKind::DspKeyOn { voice: 0, .. })));
    }
    let first_note = sequencer.sequence_route(route);
    assert!(first_note.events.iter().any(|event| matches!(
        event.kind,
        AudioEventKind::DspKeyOn {
            voice: 1,
            pitch: 60,
            ..
        }
    )));

    for _ in 0..5 {
        sequencer.sequence_route(route);
    }
    let second_note = sequencer.sequence_route(route);
    assert!(second_note.events.iter().any(|event| matches!(
        event.kind,
        AudioEventKind::DspKeyOn {
            voice: 0,
            pitch: 53,
            ..
        }
    )));
}

#[test]
fn active_track_0b_starts_trace_backed_stereo_chord_after_lead_in() {
    let mut sequencer = ModernAudioSequencer::default();
    let route = AudioRouteState {
        music: MusicControlState {
            last_music_control: 0x0b,
            ..MusicControlState::default()
        },
        ..AudioRouteState::default()
    };

    let start = sequencer.sequence_route(route);
    assert!(start
        .events
        .iter()
        .any(|event| matches!(event.kind, AudioEventKind::PlayMusic { track: 0x0b })));
    for _ in 0..24 {
        let frame = sequencer.sequence_route(route);
        assert!(!frame
            .events
            .iter()
            .any(|event| matches!(event.kind, AudioEventKind::DspKeyOn { .. })));
    }

    let chord = sequencer.sequence_route(route);
    assert_eq!(
        chord
            .events
            .iter()
            .filter(|event| matches!(event.kind, AudioEventKind::DspKeyOn { .. }))
            .count(),
        2
    );
    assert!(chord.events.iter().any(|event| matches!(
        event.kind,
        AudioEventKind::DspKeyOn {
            voice: 0,
            pitch: 90,
            ..
        }
    )));
    assert!(chord
        .events
        .iter()
        .any(|event| matches!(event.kind, AudioEventKind::SetPan { voice: 0, pan: 127 })));
}

#[test]
fn sequences_sfx_ports_once_until_command_changes() {
    let mut sequencer = ModernAudioSequencer::default();
    let route = AudioRouteState {
        queue: AudioQueueState {
            input: [0, 0x34, 0, 0],
            ..AudioQueueState::default()
        },
        ..AudioRouteState::default()
    };

    let first = sequencer.sequence_route(route);
    let first_stats = sequencer.last_stats();
    let second = sequencer.sequence_route(route);

    assert!(first
        .events
        .iter()
        .any(|event| matches!(event.kind, AudioEventKind::PlaySfx { bank: 0, id: 0x34 })));
    assert!(first
        .events
        .iter()
        .any(|event| matches!(event.kind, AudioEventKind::NoteOn { voice: 1, .. })));
    assert!(first.events.iter().any(|event| matches!(
        event.kind,
        AudioEventKind::PitchSlide {
            voice: 1,
            target_pitch: 38,
            frames: 8
        }
    )));
    assert_eq!(first_stats.known_sfx_commands, 1);
    assert_eq!(first_stats.unknown_sfx_commands, 0);
    assert_eq!(first_stats.known_sfx_program_count, 1);
    assert_eq!(first_stats.known_sfx_programs[0], 0x0034);
    assert_ne!(first_stats.program_hash, 0);
    assert!(!second.events.iter().any(|event| matches!(
        event.kind,
        AudioEventKind::PlaySfx { .. } | AudioEventKind::NoteOn { .. }
    )));
}

#[test]
fn clearing_sfx_port_does_not_key_off_slot_numbered_music_voice() {
    let mut sequencer = ModernAudioSequencer::default();
    sequencer.sequence_route(AudioRouteState {
        queue: AudioQueueState {
            input: [0, 0, 0x01, 0],
            ..AudioQueueState::default()
        },
        ..AudioRouteState::default()
    });

    let cleared = sequencer.sequence_route(AudioRouteState::default());

    assert!(!cleared
        .events
        .iter()
        .any(|event| matches!(event.kind, AudioEventKind::NoteOff { voice: 2 })));
}

#[test]
fn apui00_music_command_is_not_duplicated_as_bank_six_sfx() {
    let mut sequencer = ModernAudioSequencer::default();
    let frame = sequencer.sequence_route(AudioRouteState {
        music: MusicControlState {
            apui00: 1,
            ..MusicControlState::default()
        },
        ..AudioRouteState::default()
    });

    assert!(frame
        .events
        .iter()
        .any(|event| matches!(event.kind, AudioEventKind::PlayMusic { track: 1 })));
    assert!(!frame
        .events
        .iter()
        .any(|event| matches!(event.kind, AudioEventKind::PlaySfx { bank: 6, .. })));
    assert_eq!(sequencer.last_stats().sfx_commands, 0);
}

#[test]
fn semantic_sfx_waits_for_kon_and_emits_route_derived_echo_send() {
    let mut sequencer = ModernAudioSequencer::default();
    let command_route = AudioRouteState {
        queue: AudioQueueState {
            input: [0, 0, 0x01, 0],
            ..AudioQueueState::default()
        },
        spc: Some(SpcSequencerState {
            raw_volume_masks: [0x80; 32],
            raw_volume_count: 1,
            ..SpcSequencerState::default()
        }),
        ..AudioRouteState::default()
    };
    let command = sequencer.sequence_route(command_route);
    assert!(!command.events.iter().any(|event| matches!(
        event.kind,
        AudioEventKind::NoteOn { voice: 7, .. } | AudioEventKind::SetEchoSend { voice: 7, .. }
    )));

    let mut sfx_kon_sources = [[0; 8]; 8];
    sfx_kon_sources[0][7] = 3;
    let receipt = sequencer.sequence_route(AudioRouteState {
        spc: Some(SpcSequencerState {
            is_chan_on: 0x80,
            sfx_kon_masks: [0x80, 0, 0, 0, 0, 0, 0, 0],
            sfx_kon_owned_masks: [0x80, 0, 0, 0, 0, 0, 0, 0],
            sfx_kon_offsets: [123, 0, 0, 0, 0, 0, 0, 0],
            sfx_kon_count: 1,
            sfx_kon_sources,
            sfx_setup_masks: [0x80, 0, 0, 0, 0, 0, 0, 0],
            sfx_setup_sources: [3, 0, 0, 0, 0, 0, 0, 0],
            sfx_setup_offsets: [123, 0, 0, 0, 0, 0, 0, 0],
            sfx_setup_count: 1,
            echo_enable_frame_start: 0,
            ..SpcSequencerState::default()
        }),
        ..AudioRouteState::default()
    });
    assert!(receipt.events.iter().any(|event| matches!(
        event.kind,
        AudioEventKind::SetEchoSend {
            voice: 7,
            enabled: false
        } if event.sample_offset == 123
    )));
    assert!(receipt.events.iter().any(|event| matches!(
        event.kind,
        AudioEventKind::KeyOnVoice { voice: 7, source: 3, .. }
            if event.sample_offset == 123
    )));
}

#[test]
fn engine_receipts_authoritatively_drive_sfx_keyoffs_and_voice_ownership() {
    let mut sequencer = ModernAudioSequencer::default();
    let keyoff = sequencer.sequence_route(AudioRouteState {
        spc: Some(SpcSequencerState {
            is_chan_on: 0x80,
            sfx_kof_masks: [0x80, 0, 0, 0, 0, 0, 0, 0],
            sfx_kof_offsets: [106, 0, 0, 0, 0, 0, 0, 0],
            sfx_kof_count: 1,
            ..SpcSequencerState::default()
        }),
        ..AudioRouteState::default()
    });

    assert!(keyoff.events.iter().any(|event| {
        event.sample_offset == 106 && matches!(event.kind, AudioEventKind::NoteOff { voice: 7 })
    }));
    assert_eq!(sequencer.last_stats().sfx_voice_mask, 0x80);

    sequencer.sequence_route(AudioRouteState {
        spc: Some(SpcSequencerState::default()),
        ..AudioRouteState::default()
    });
    assert_eq!(sequencer.last_stats().sfx_voice_mask, 0);
}

#[test]
fn title_startup_sfx_matches_delayed_keyoff_and_engine_ownership_window() {
    let mut sequencer = ModernAudioSequencer::default();
    let route = AudioRouteState {
        queue: AudioQueueState {
            input: [0, 0, 0, 0x0a],
            ..AudioQueueState::default()
        },
        ..AudioRouteState::default()
    };
    let mut keyoffs = Vec::new();
    let mut ownership = Vec::new();

    for frame_number in 1..=27 {
        let frame = sequencer.sequence_route(route);
        keyoffs.extend(frame.events.iter().filter_map(|event| {
            matches!(event.kind, AudioEventKind::NoteOff { voice: 7 })
                .then_some((frame_number, event.sample_offset))
        }));
        ownership.push(sequencer.last_stats().sfx_voice_mask);
    }

    assert!(keyoffs.contains(&(2, 106)));
    assert!(keyoffs.contains(&(26, 378)), "keyoffs={keyoffs:?}");
    assert_eq!(ownership[0], 0);
    assert!(ownership[1..26].iter().all(|mask| *mask == 0x80));
    assert_eq!(ownership[26], 0);
}

#[test]
fn multi_step_exact_sfx_keeps_dsp_parameters_on_every_keyon() {
    let mut sequencer = ModernAudioSequencer::default();
    let route = AudioRouteState {
        queue: AudioQueueState {
            input: [0, 0, 0x2b, 0],
            ..AudioQueueState::default()
        },
        ..AudioRouteState::default()
    };
    let mut exact_keyons = 0;
    let mut exact_keyoffs = 0;

    for frame_number in 1..=20 {
        let frame = sequencer.sequence_route(route);
        exact_keyoffs += frame
            .events
            .iter()
            .filter(|event| matches!(event.kind, AudioEventKind::NoteOff { voice: 7 }))
            .count();
        for event in frame.events.iter().filter(|event| {
            matches!(
                event.kind,
                AudioEventKind::NoteOn {
                    voice: 7,
                    instrument: 14,
                    ..
                }
            )
        }) {
            assert!(frame.events.iter().any(|candidate| {
                candidate.sample_offset == event.sample_offset
                    && matches!(
                        candidate.kind,
                        AudioEventKind::SetPitchWord {
                            voice: 7,
                            pitch_word: 8414,
                        }
                    )
            }), "frame {frame_number} emitted a catalog SFX key-on without its exact pitch: {:?}", frame.events);
            exact_keyons += 1;
        }
    }

    assert_eq!(exact_keyons, 4);
    assert_eq!(exact_keyoffs, 5);
}

#[test]
fn raw_keyoff_receipts_are_not_truncated_after_eight_writes() {
    let mut raw_kof_masks = [0; 32];
    let mut raw_kof_offsets = [0; 32];
    raw_kof_masks[8] = 0x02;
    raw_kof_offsets[8] = 298;

    let frame = ModernAudioSequencer::default().sequence_route(AudioRouteState {
        spc: Some(SpcSequencerState {
            raw_kof_masks,
            raw_kof_offsets,
            raw_kof_count: 9,
            ..SpcSequencerState::default()
        }),
        ..AudioRouteState::default()
    });

    assert!(frame.events.iter().any(|event| {
        event.sample_offset == 298 && matches!(event.kind, AudioEventKind::NoteOff { voice: 1 })
    }));
}

#[test]
fn raw_envelope_register_receipts_preserve_active_voice_updates() {
    let mut raw_envelope_masks = [0; 32];
    let mut raw_envelope_registers = [0; 32];
    let mut raw_envelope_values = [0; 32];
    let mut raw_envelope_offsets = [0; 32];
    raw_envelope_masks[0] = 0x09;
    raw_envelope_registers[0] = 6;
    raw_envelope_values[0] = 0xe0;
    raw_envelope_offsets[0] = 91;

    let frame = ModernAudioSequencer::default().sequence_route(AudioRouteState {
        spc: Some(SpcSequencerState {
            raw_envelope_masks,
            raw_envelope_registers,
            raw_envelope_values,
            raw_envelope_offsets,
            raw_envelope_count: 1,
            ..SpcSequencerState::default()
        }),
        ..AudioRouteState::default()
    });

    for voice in [0, 3] {
        assert!(frame.events.iter().any(|event| {
            event.sample_offset == 91
                && matches!(
                    event.kind,
                    AudioEventKind::VoiceParameter {
                        voice: event_voice,
                        parameter: VoiceParameterKind::Adsr2,
                        value: 0xe0,
                    } if event_voice == voice
                )
        }));
    }
}

#[test]
fn full_raw_volume_receipt_buffer_is_still_authoritative() {
    let mut raw_volume_masks = [0; 32];
    let mut raw_volume_left = [0; 32];
    let mut raw_volume_right = [0; 32];
    let mut raw_volume_offsets = [0; 32];
    raw_volume_masks[31] = 0x01;
    raw_volume_left[31] = 15;
    raw_volume_right[31] = -2;
    raw_volume_offsets[31] = 524;

    let frame = ModernAudioSequencer::default().sequence_route(AudioRouteState {
        spc: Some(SpcSequencerState {
            raw_volume_masks,
            raw_volume_left,
            raw_volume_right,
            raw_volume_offsets,
            raw_volume_count: 32,
            ..SpcSequencerState::default()
        }),
        ..AudioRouteState::default()
    });

    assert!(frame.events.iter().any(|event| {
        event.sample_offset == 524
            && matches!(
                event.kind,
                AudioEventKind::SetStereoVolume {
                    voice: 0,
                    left: 15,
                    right: -2,
                }
            )
    }));
}

#[test]
fn music_keyon_uses_volume_at_kon_not_end_of_frame_volume() {
    let mut sfx_kon_rate_counters = [[0; 8]; 8];
    sfx_kon_rate_counters[0][7] = 1;
    let mut sfx_kon_volume_left = [[0; 8]; 8];
    let mut sfx_kon_volume_right = [[0; 8]; 8];
    sfx_kon_volume_left[0][7] = 23;
    sfx_kon_volume_right[0][7] = 0;
    let mut raw_volume_masks = [0; 32];
    let mut raw_volume_left = [0; 32];
    let mut raw_volume_right = [0; 32];
    let mut raw_volume_offsets = [0; 32];
    raw_volume_masks[..2].copy_from_slice(&[0x80, 0x80]);
    raw_volume_left[..2].copy_from_slice(&[23, 23]);
    raw_volume_right[..2].copy_from_slice(&[0, 1]);
    raw_volume_offsets[..2].copy_from_slice(&[50, 498]);

    let frame = ModernAudioSequencer::default().sequence_route(AudioRouteState {
        spc: Some(SpcSequencerState {
            sfx_kon_masks: [0x80, 0, 0, 0, 0, 0, 0, 0],
            sfx_kon_offsets: [370, 0, 0, 0, 0, 0, 0, 0],
            sfx_kon_count: 1,
            sfx_kon_rate_counters,
            sfx_kon_volume_left,
            sfx_kon_volume_right,
            raw_volume_masks,
            raw_volume_left,
            raw_volume_right,
            raw_volume_offsets,
            raw_volume_count: 2,
            voice_volume_left: [23; 8],
            voice_volume_right: [1; 8],
            ..SpcSequencerState::default()
        }),
        ..AudioRouteState::default()
    });

    assert!(frame.events.iter().any(|event| {
        event.sample_offset == 370
            && matches!(
                event.kind,
                AudioEventKind::KeyOnVoice {
                    voice: 7,
                    volume_left: 23,
                    volume_right: 0,
                    rate_counter: 1,
                    ..
                }
            )
    }));
}

#[test]
fn engine_receipt_mode_suppresses_route_derived_music_registers() {
    let mut sequencer = ModernAudioSequencer::default();
    let mut fallback =
        AudioEventFrame::from_route_and_dsp_writes(AudioRouteState::default(), &[]);
    sequencer.emit_music_globals_at_position(1, 7, &mut fallback);
    assert!(fallback
        .events
        .iter()
        .any(|event| { matches!(event.kind, AudioEventKind::VoiceParameter { .. }) }));

    sequencer.engine_receipt_mode = true;
    let mut live = AudioEventFrame::from_route_and_dsp_writes(AudioRouteState::default(), &[]);
    sequencer.emit_music_globals_at_position(1, 7, &mut live);
    assert!(!live.events.iter().any(|event| {
        matches!(
            event.kind,
            AudioEventKind::VoiceParameter { .. } | AudioEventKind::GlobalParameter { .. }
        )
    }));
}

#[test]
fn engine_keyons_use_ownership_at_each_write_not_end_of_frame() {
    let mut masks = [0; 8];
    masks[0] = 0x30;
    masks[1] = 0x20;
    let mut owned_masks = [0; 8];
    owned_masks[1] = 0x20;
    let mut offsets = [0; 8];
    offsets[0] = 10;
    offsets[1] = 368;
    let spc = SpcSequencerState {
        is_chan_on: 0xe0,
        sfx_kon_masks: masks,
        sfx_kon_owned_masks: owned_masks,
        sfx_kon_offsets: offsets,
        sfx_kon_count: 2,
        ..SpcSequencerState::default()
    };
    let mut sequencer = ModernAudioSequencer::default();
    let mut frame = AudioEventFrame::from_route_and_dsp_writes(AudioRouteState::default(), &[]);
    let mut stats = ModernAudioSequenceStats::default();

    sequencer.emit_engine_music_keyons(Some(spc), &mut frame, &mut stats);

    for voice in [4, 5] {
        assert!(frame.events.iter().any(|event| {
            event.sample_offset == 10
                && matches!(
                    event.kind,
                    AudioEventKind::KeyOnVoice {
                        voice: event_voice,
                        ..
                    } if event_voice == voice
                )
        }));
    }
    assert!(!frame.events.iter().any(|event| {
        event.sample_offset == 368
            && matches!(event.kind, AudioEventKind::KeyOnVoice { voice: 5, .. })
    }));
}

#[test]
fn retained_music_kon_bits_are_emitted_after_sfx_reconciliation() {
    let mut sequencer = ModernAudioSequencer {
        last_music_track: 3,
        music_frame_position: 600,
        music_sample_position: 600 * MUSIC_NATIVE_FRAME_SAMPLES,
        ..ModernAudioSequencer::default()
    };
    let mut frame = AudioEventFrame::from_route_and_dsp_writes(AudioRouteState::default(), &[]);
    push_event_at(
        &mut frame,
        10,
        AudioEventKind::NoteOn {
            voice: 4,
            pitch: 12,
            instrument: 10,
            volume: 18,
        },
    );

    let mut stats = ModernAudioSequenceStats::default();
    sequencer.emit_music_latch_side_effects(&mut frame, &mut stats);

    assert!(
        frame.events.iter().any(|event| {
            event.sample_offset == 10
                && matches!(event.kind, AudioEventKind::DspKeyOn { voice: 5, .. })
        }),
        "events={:#?}",
        frame.events
    );
    assert!(!frame.events.iter().any(|event| {
        event.sample_offset == 10
            && matches!(event.kind, AudioEventKind::RetriggerVoice { voice: 4 })
    }));
}

#[test]
fn unknown_sfx_uses_fallback_and_reports_coverage_gap() {
    let mut sequencer = ModernAudioSequencer::default();
    let frame = sequencer.sequence_route(AudioRouteState {
        queue: AudioQueueState {
            input: [0, 0xfe, 0, 0],
            ..AudioQueueState::default()
        },
        ..AudioRouteState::default()
    });

    assert!(frame
        .events
        .iter()
        .any(|event| matches!(event.kind, AudioEventKind::NoteOn { voice: 1, .. })));
    assert_eq!(sequencer.last_stats().known_sfx_commands, 0);
    assert_eq!(sequencer.last_stats().unknown_sfx_commands, 1);
    assert_eq!(sequencer.last_stats().unknown_sfx_program_count, 1);
    assert_eq!(sequencer.last_stats().unknown_sfx_programs[0], 0x00fe);
    assert_eq!(sequencer.last_stats().fallback_sfx_commands, 1);
    assert_eq!(sequencer.last_stats().program_hash, 0);
}

#[test]
fn context_only_sfx_is_known_without_inventing_a_fallback_note() {
    let mut sequencer = ModernAudioSequencer::default();
    let frame = sequencer.sequence_route(AudioRouteState {
        queue: AudioQueueState {
            input: [0, 0, 0, 0x83],
            ..AudioQueueState::default()
        },
        ..AudioRouteState::default()
    });

    assert!(frame
        .events
        .iter()
        .any(|event| matches!(event.kind, AudioEventKind::PlaySfx { bank: 2, id: 0x83 })));
    assert!(!frame
        .events
        .iter()
        .any(|event| matches!(event.kind, AudioEventKind::NoteOn { .. })));
    assert_eq!(sequencer.last_stats().known_sfx_commands, 1);
    assert_eq!(sequencer.last_stats().fallback_sfx_commands, 0);
}

#[test]
fn title_sword_sfx_uses_exact_sample_duration_for_keyoff() {
    let program = lookup_sfx_program_for_context(
        1,
        0x2c,
        ModernSfxRuntimeContext {
            source_slot: 1,
            active_voice_mask: 0,
        },
    )
    .unwrap();
    let step_index = program
        .steps
        .iter()
        .position(|step| step.duration_frames == 0)
        .expect("title sword program must include an exact-duration tail");
    let step = program.steps[step_index];
    let exact = exact_sfx_dsp_step(
        program.bank,
        program.id,
        program.variant_hash,
        step_index,
        step,
    )
    .unwrap();
    assert!(exact.duration_samples > 534);

    let mut sequencer = ModernAudioSequencer::default();
    let mut start = AudioEventFrame::from_route_and_dsp_writes(AudioRouteState::default(), &[]);
    let mut stats = ModernAudioSequenceStats::default();
    sequencer.emit_sfx_step_at(
        &mut start,
        PendingSfxStep {
            step,
            exact: Some(exact),
            engine_dsp_envelope: None,
            delay_after_previous: 0,
            preserve_existing_volume: false,
            volume_via_parameters: false,
            refresh_repeat_on_keyon: false,
            preserve_inactive_pitch_latch: false,
            engine_keyoff_owned: false,
        },
        0,
        &mut stats,
    );

    let keyoff_frame = exact.duration_samples / 534;
    for _ in 1..keyoff_frame {
        let mut frame =
            AudioEventFrame::from_route_and_dsp_writes(AudioRouteState::default(), &[]);
        sequencer.advance_sfx_keyoffs(&mut frame, &mut stats);
        assert!(!frame
            .events
            .iter()
            .any(|event| matches!(event.kind, AudioEventKind::NoteOff { voice } if voice == step.voice)));
    }

    let mut keyoff =
        AudioEventFrame::from_route_and_dsp_writes(AudioRouteState::default(), &[]);
    sequencer.advance_sfx_keyoffs(&mut keyoff, &mut stats);
    assert!(keyoff.events.iter().any(|event| {
        event.sample_offset == (exact.duration_samples % 534) as i32
            && matches!(event.kind, AudioEventKind::NoteOff { voice } if voice == step.voice)
    }));
    assert_ne!(sequencer.active_voice_mask & (1 << step.voice), 0);
    sequencer.release_finished_sfx_ownership();
    assert_eq!(sequencer.active_voice_mask & (1 << step.voice), 0);
}

#[test]
fn title_sword_interrupt_disables_echo_at_the_keyoff_boundary() {
    let mut sequencer = ModernAudioSequencer::default();
    sequencer.set_sfx_clock_phase(24, 216);
    let frame = sequencer.sequence_route(AudioRouteState {
        queue: AudioQueueState {
            input: [0, 0, 0x2c, 0],
            ..AudioQueueState::default()
        },
        ..AudioRouteState::default()
    });

    let keyoffs = frame
        .events
        .iter()
        .filter_map(|event| match event.kind {
            AudioEventKind::NoteOff { voice } if event.sample_offset > 0 => {
                Some((voice, event.sample_offset))
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    assert!(!keyoffs.is_empty());
    for (voice, sample_offset) in keyoffs {
        assert!(frame.events.iter().any(|event| {
            event.sample_offset == sample_offset
                && matches!(
                    event.kind,
                    AudioEventKind::SetEchoSend {
                        voice: echo_voice,
                        enabled: false,
                    } if echo_voice == voice
                )
        }));
    }
}

#[test]
fn startup_boot_chime_schedule_is_clock_relative() {
    let mut sequencer = ModernAudioSequencer::default();
    sequencer.set_sfx_clock_phase(0, 200);
    for _ in 0..82 {
        sequencer.sequence_route(AudioRouteState::default());
    }
    let mut keyons = Vec::new();
    let mut keyoffs = Vec::new();
    for frame_index in 82..90 {
        let route = AudioRouteState {
            queue: AudioQueueState {
                input: if frame_index == 82 {
                    [0, 0, 0, 0x0a]
                } else {
                    [0; 4]
                },
                ..AudioQueueState::default()
            },
            ..AudioRouteState::default()
        };
        let frame = sequencer.sequence_route(route);
        for event in frame.events {
            match event.kind {
                AudioEventKind::NoteOn { voice: 7, .. } => {
                    keyons.push((frame_index, event.sample_offset));
                }
                AudioEventKind::NoteOff { voice: 7 } => {
                    keyoffs.push((frame_index, event.sample_offset));
                }
                _ => {}
            }
        }
    }
    assert_eq!(keyons, vec![(84, 360), (86, 444), (89, 58)]);
    assert_eq!(keyoffs, vec![(83, 94), (85, 361), (87, 445)]);
}

#[test]
fn startup_boot_chime_is_silent_until_its_first_scheduled_keyon() {
    let mut sequencer = ModernAudioSequencer::default();
    let mut renderer = crate::modern_audio::ModernAudioEngine::default();
    sequencer.set_sfx_clock_phase(0, 200);
    let mut audio = vec![0i16; 534 * 2];

    for _ in 0..82 {
        let frame = sequencer.sequence_route(AudioRouteState::default());
        renderer.render_frame(&frame, &mut audio, 534, 2);
    }

    for frame_index in 82..=84 {
        let frame = sequencer.sequence_route(AudioRouteState {
            queue: AudioQueueState {
                input: if frame_index == 82 {
                    [0, 0, 0, 0x0a]
                } else {
                    [0; 4]
                },
                ..AudioQueueState::default()
            },
            ..AudioRouteState::default()
        });
        renderer.render_frame(&frame, &mut audio, 534, 2);
        if frame_index < 84 {
            assert!(
                audio.iter().all(|sample| *sample == 0),
                "startup audio leaked before frame 84 at frame {frame_index}"
            );
        } else {
            assert!(audio.iter().any(|sample| *sample != 0));
        }
    }
}
