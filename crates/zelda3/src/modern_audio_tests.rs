use super::*;
use crate::game_output::{AudioEvent, AudioQueueState, AudioRouteState, DspWriteEvent};

fn empty_frame_with_writes(writes: &[DspWriteEvent]) -> AudioEventFrame {
    AudioEventFrame::from_route_and_dsp_writes(AudioRouteState::default(), writes)
}

fn timed_event(sample_offset: i32, timer_cycles: u8, kind: AudioEventKind) -> AudioEvent {
    AudioEvent {
        sample_offset,
        timer_cycles,
        kind,
        parity_dsp: None,
    }
}

#[test]
fn echo_enable_written_after_phase_28_applies_on_the_next_sample() {
    let event = timed_event(
        100,
        30,
        AudioEventKind::GlobalParameter {
            register: 0x4d,
            value: 0xff,
        },
    );

    assert_eq!(dsp_global_application_sample_offset(&event, 0x4d), 101);
}

#[test]
fn voice_four_pitch_write_before_its_latch_updates_the_prior_pipeline_sample() {
    let event = timed_event(
        100,
        0,
        AudioEventKind::VoiceParameter {
            voice: 4,
            parameter: VoiceParameterKind::PitchLow,
            value: 0x34,
        },
    );

    assert_eq!(deferred_voice_sample_offset(&event, 0, false, 0), 99);
}

#[test]
fn pitch_register_read_phases_preserve_the_event_clock_mapping() {
    assert_eq!(
        std::array::from_fn::<_, 8, _>(|voice| { dsp_voice_pitch_low_read_phase(voice as u8) }),
        [21, 0, 3, 6, 9, 12, 15, 18]
    );
}

#[test]
fn voice_three_timer_phase_eight_stays_after_the_raw_latch() {
    let event = timed_event(
        507,
        8,
        AudioEventKind::VoiceParameter {
            voice: 3,
            parameter: VoiceParameterKind::PitchLow,
            value: 143,
        },
    );

    assert_eq!(
        deferred_voice_sample_offset_with_bank_generation(&event, 0, false, 0, 1),
        507
    );
}

#[test]
fn voice_three_timer_phase_ten_stays_after_the_raw_latch() {
    let event = timed_event(
        249,
        10,
        AudioEventKind::VoiceParameter {
            voice: 3,
            parameter: VoiceParameterKind::PitchLow,
            value: 145,
        },
    );

    assert_eq!(
        deferred_voice_sample_offset_with_bank_generation(&event, 0, false, 0, 1),
        249
    );
}

#[test]
fn voice_three_pitch_write_after_raw_phase_six_waits_for_the_next_pipeline_sample() {
    let event = timed_event(
        390,
        23,
        AudioEventKind::VoiceParameter {
            voice: 3,
            parameter: VoiceParameterKind::PitchLow,
            value: 145,
        },
    );

    assert_eq!(deferred_voice_sample_offset(&event, 0, false, 0), 390);
}

#[test]
fn voice_three_timer_phase_eleven_stays_after_the_raw_latch() {
    let event = timed_event(
        244,
        11,
        AudioEventKind::VoiceParameter {
            voice: 3,
            parameter: VoiceParameterKind::PitchLow,
            value: 143,
        },
    );

    assert_eq!(
        deferred_voice_sample_offset_with_bank_generation(&event, 0, false, 0, 1),
        244
    );
}

#[test]
fn voice_three_raw_phase_nine_waits_for_the_next_pipeline_sample() {
    let event = timed_event(
        378,
        9,
        AudioEventKind::VoiceParameter {
            voice: 3,
            parameter: VoiceParameterKind::PitchLow,
            value: 124,
        },
    );

    assert_eq!(deferred_voice_sample_offset(&event, 0, false, 0), 378);
}

#[test]
fn voice_four_pitch_write_on_raw_phase_nine_updates_the_prior_pipeline_sample() {
    let event = timed_event(
        260,
        9,
        AudioEventKind::VoiceParameter {
            voice: 4,
            parameter: VoiceParameterKind::PitchLow,
            value: 213,
        },
    );

    assert_eq!(deferred_voice_sample_offset(&event, 0, false, 0), 259);
}

#[test]
fn voice_four_pitch_write_after_raw_phase_nine_waits_for_the_next_pipeline_sample() {
    let event = timed_event(
        260,
        11,
        AudioEventKind::VoiceParameter {
            voice: 4,
            parameter: VoiceParameterKind::PitchLow,
            value: 192,
        },
    );

    assert_eq!(deferred_voice_sample_offset(&event, 0, false, 0), 260);
}

#[test]
fn voice_four_timer_phase_eleven_stays_after_the_raw_latch() {
    let event = timed_event(
        260,
        11,
        AudioEventKind::VoiceParameter {
            voice: 4,
            parameter: VoiceParameterKind::PitchLow,
            value: 213,
        },
    );

    assert_eq!(
        deferred_voice_sample_offset_with_bank_generation(&event, 0, false, 0, 1),
        260
    );
}

#[test]
fn voice_four_timer_phase_fourteen_stays_after_the_raw_latch() {
    let event = timed_event(
        288,
        14,
        AudioEventKind::VoiceParameter {
            voice: 4,
            parameter: VoiceParameterKind::PitchLow,
            value: 209,
        },
    );

    assert_eq!(
        deferred_voice_sample_offset_with_bank_generation(&event, 0, false, 0, 1),
        288
    );
}

#[test]
fn voice_four_pitch_write_on_phase_twelve_waits_for_the_next_pipeline_sample() {
    let event = timed_event(
        260,
        12,
        AudioEventKind::VoiceParameter {
            voice: 4,
            parameter: VoiceParameterKind::PitchLow,
            value: 192,
        },
    );

    assert_eq!(deferred_voice_sample_offset(&event, 0, false, 0), 260);
}

#[test]
fn voice_four_pitch_write_after_phase_twelve_waits_for_the_next_pipeline_sample() {
    let event = timed_event(
        288,
        14,
        AudioEventKind::VoiceParameter {
            voice: 4,
            parameter: VoiceParameterKind::PitchLow,
            value: 209,
        },
    );

    assert_eq!(deferred_voice_sample_offset(&event, 0, false, 0), 288);
}

#[test]
fn voice_zero_pitch_write_uses_the_wrapped_pipeline_sample() {
    let event = timed_event(
        100,
        8,
        AudioEventKind::VoiceParameter {
            voice: 0,
            parameter: VoiceParameterKind::PitchLow,
            value: 0x34,
        },
    );

    assert_eq!(deferred_voice_sample_offset(&event, 0, false, 0), 100);
}

#[test]
fn bank_upload_generation_does_not_shift_voice_zero_v2_equality() {
    let event = timed_event(
        222,
        21,
        AudioEventKind::VoiceParameter {
            voice: 0,
            parameter: VoiceParameterKind::PitchLow,
            value: 225,
        },
    );

    assert_eq!(deferred_voice_sample_offset(&event, 0, false, 0), 222);
    assert_eq!(
        deferred_voice_sample_offset_with_bank_generation(&event, 0, false, 0, 1),
        222
    );
}

#[test]
fn voice_zero_pitch_write_after_v2_but_before_wrap_waits_one_sample() {
    let event = timed_event(
        401,
        25,
        AudioEventKind::VoiceParameter {
            voice: 0,
            parameter: VoiceParameterKind::PitchLow,
            value: 122,
        },
    );

    assert_eq!(deferred_voice_sample_offset(&event, 0, false, 0), 402);
}

#[test]
fn voice_zero_timer_phase_twenty_four_stays_after_the_raw_latch() {
    let event = timed_event(
        461,
        24,
        AudioEventKind::VoiceParameter {
            voice: 0,
            parameter: VoiceParameterKind::PitchLow,
            value: 114,
        },
    );

    assert_eq!(
        deferred_voice_sample_offset_with_bank_generation(&event, 0, false, 0, 1),
        462
    );
}

#[test]
fn voice_zero_raw_phase_twenty_two_waits_for_the_next_pipeline_sample() {
    let event = timed_event(
        214,
        22,
        AudioEventKind::VoiceParameter {
            voice: 0,
            parameter: VoiceParameterKind::PitchLow,
            value: 80,
        },
    );

    assert_eq!(deferred_voice_sample_offset(&event, 0, false, 0), 215);
}

#[test]
fn voice_one_timer_phase_two_stays_after_the_raw_latch() {
    let event = timed_event(
        207,
        2,
        AudioEventKind::VoiceParameter {
            voice: 1,
            parameter: VoiceParameterKind::PitchLow,
            value: 85,
        },
    );

    assert_eq!(
        deferred_voice_sample_offset_with_bank_generation(&event, 0, false, 0, 1),
        207
    );
}

#[test]
fn voice_one_raw_phase_one_waits_for_the_next_pipeline_sample() {
    let event = timed_event(
        91,
        1,
        AudioEventKind::VoiceParameter {
            voice: 1,
            parameter: VoiceParameterKind::PitchLow,
            value: 94,
        },
    );

    assert_eq!(deferred_voice_sample_offset(&event, 0, false, 0), 91);
}

#[test]
fn voice_one_pitch_write_after_phase_three_waits_for_the_next_pipeline_sample() {
    let event = timed_event(
        197,
        9,
        AudioEventKind::VoiceParameter {
            voice: 1,
            parameter: VoiceParameterKind::PitchLow,
            value: 222,
        },
    );

    assert_eq!(deferred_voice_sample_offset(&event, 0, false, 0), 197);
}

#[test]
fn sample_zero_pitch_write_after_v2_is_deferred_by_the_frame_dispatcher() {
    let mut engine = ModernAudioEngine::default();
    let voice = &mut engine.voices[0];
    voice.active = true;
    voice.sample_backed = true;
    voice.sample_data = (0..32).map(|sample| sample * 100).collect();
    voice.brr_started = true;
    voice.dsp_key_on_timed = true;
    voice.dsp_pitch_configured = true;
    voice.exact_pitch_word = 2017;
    voice.render_pitch_word = 2017;
    voice.amplitude = 2048;
    let mut frame = empty_frame_with_writes(&[]);
    frame.events.push(timed_event(
        0,
        23,
        AudioEventKind::VoiceParameter {
            voice: 0,
            parameter: VoiceParameterKind::PitchLow,
            value: 223,
        },
    ));
    let mut output = [0i16; 4];

    engine.render_frame(&frame, &mut output, 2, 2);

    assert_eq!(&engine.debug_voice_pitch_words()[0][..2], [2017, 2015]);
}

#[test]
fn register_latch_after_the_final_host_sample_is_preserved() {
    let mut engine = ModernAudioEngine::default();
    engine.voices[0].exact_pitch_word = 0x0601;
    let mut frame = empty_frame_with_writes(&[]);
    frame.events.push(timed_event(
        1,
        31,
        AudioEventKind::VoiceParameter {
            voice: 0,
            parameter: VoiceParameterKind::PitchLow,
            value: 3,
        },
    ));
    let mut output = [0i16; 4];

    engine.render_frame(&frame, &mut output, 2, 2);

    assert_eq!(engine.voices[0].exact_pitch_word, 0x0603);
}

#[test]
fn voice_seven_left_volume_write_before_phase_20_updates_the_prior_pipeline_sample() {
    let event = timed_event(
        163,
        1,
        AudioEventKind::VoiceParameter {
            voice: 7,
            parameter: VoiceParameterKind::VolumeLeft,
            value: 75,
        },
    );

    assert_eq!(deferred_voice_sample_offset(&event, 0, false, 0), 162);
}

#[test]
fn voice_zero_right_volume_write_uses_the_wrapped_pipeline_sample() {
    let event = timed_event(
        493,
        9,
        AudioEventKind::VoiceParameter {
            voice: 0,
            parameter: VoiceParameterKind::VolumeRight,
            value: 17,
        },
    );

    assert_eq!(deferred_voice_sample_offset(&event, 0, false, 0), 493);
}

#[test]
fn voice_zero_right_volume_write_on_phase_zero_updates_the_prior_output_slot() {
    let event = timed_event(
        269,
        0,
        AudioEventKind::VoiceParameter {
            voice: 0,
            parameter: VoiceParameterKind::VolumeRight,
            value: 4,
        },
    );

    assert_eq!(deferred_voice_sample_offset(&event, 0, false, 0), 268);
}

#[test]
fn backdated_pitch_write_reconciles_the_cross_frame_brr_cursor() {
    let mut engine = ModernAudioEngine::default();
    let voice = &mut engine.voices[7];
    voice.active = true;
    voice.dsp_key_on_timed = true;
    voice.dsp_pitch_configured = true;
    voice.exact_pitch_word = 6819;
    voice.render_pitch_word = 6819;
    voice.dsp_sample_position = 10_000;
    voice.dsp_pitch_counter = 10_000;

    engine.handle_backdated_voice_parameter(7, VoiceParameterKind::PitchLow, 160);

    assert_eq!(engine.voices[7].exact_pitch_word, 6816);
    assert_eq!(engine.voices[7].dsp_sample_position, 9_997);
    assert_eq!(engine.voices[7].dsp_pitch_counter, 9_997);
}

#[test]
fn backdated_volume_write_reconciles_staged_output_and_echo_input() {
    let mut engine = ModernAudioEngine::default();
    let voice = &mut engine.voices[4];
    voice.last_output_sample = -1_888;
    voice.volume_right = 17;
    voice.stereo_volume_configured = true;
    voice.note_origin = Some(crate::game_output::AudioNoteOrigin::Music);
    voice.echo_send = true;
    engine.music_volume = 96;
    engine.master_volume_right = 96;
    engine.echo_mix_right = 40;
    engine.dsp_output_raw_main_right = 2_348;
    engine.dsp_output_filtered_right = 2_210;
    engine.dsp_output_right = 2_451;
    engine.dsp_output_echo_input_right = 100;
    engine.echo_feedback = 0;
    engine.dsp_flags = 0;
    engine.echo_right = vec![200, 0];
    engine.echo_ring_index = 1;

    engine.handle_backdated_voice_parameter(4, VoiceParameterKind::VolumeRight, 16);

    assert_eq!(engine.voices[4].volume_right, 16);
    assert_eq!(engine.dsp_output_raw_main_right, 2_363);
    assert_eq!(engine.dsp_output_right, 2_462);
    assert_eq!(engine.dsp_output_echo_input_right, 115);
    assert_eq!(engine.echo_right[0], 114);
}

fn single_block_sample_ram(source: u8, header: u8, data: [u8; 8]) -> Vec<u8> {
    let mut ram = vec![0u8; 0x10000];
    let address = 0x5000usize;
    let entry = 0x3c00 + usize::from(source) * 4;
    ram[entry..entry + 2].copy_from_slice(&(address as u16).to_le_bytes());
    ram[entry + 2..entry + 4].copy_from_slice(&(address as u16).to_le_bytes());
    ram[address] = header;
    ram[address + 1..address + 9].copy_from_slice(&data);
    ram
}

#[test]
fn decodes_brr_nibbles_from_the_spc_sample_directory() {
    let ram = single_block_sample_ram(3, 0x01, [0x17; 8]);
    let sample = decode_brr_sample(&ram, 3).expect("valid BRR sample");

    assert_eq!(sample.pcm.len(), 16);
    assert_eq!(&sample.pcm[..4], &[0, 6, 0, 6]);
    assert!(!sample.loops);
}

#[test]
fn source_three_key_on_matches_snes9x_1_63_dsp_samples() {
    let mut engine = ModernAudioEngine::default();
    let voice = &mut engine.voices[7];
    voice.active = true;
    voice.exact_pitch_word = 15_626;
    voice.render_pitch_word = 15_626;
    voice.dsp_pitch_configured = true;
    voice.dsp_envelope_configured = true;
    voice.dsp_adsr1 = 0xfe;
    voice.dsp_adsr2 = 0xf8;
    voice.dsp_gain = 0xb8;
    engine.load_voice_sample(7, 3, 0, None);

    let mut counter = 16_374u16;
    let actual = (0..193)
        .map(|_| {
            let sample = engine.voices[7].next_sample_with_ram_at_counter(None, Some(counter));
            counter = if counter == 0 { 30_719 } else { counter - 1 };
            sample
        })
        .collect::<Vec<_>>();
    assert_eq!(
        &actual[..11],
        &[0, -60, -128, -32, 0, 22, 58, 296, 674, 778, 0]
    );
    assert_eq!(
        &actual[173..193],
        &[
            434, 2168, 7058, 10664, 4874, 0, 0, -992, -3712, -3252, -8216, -11818, -14628,
            -4032, -4034, 0, 0, -324, 3530, 8402,
        ]
    );
}

#[test]
fn semantic_source_three_reaches_dac_on_the_snes9x_sample() {
    let mut engine = ModernAudioEngine::default();
    let mut frame = empty_frame_with_writes(&[]);
    let offset = 360;
    frame.events.extend([
        AudioEvent {
            sample_offset: offset,
            timer_cycles: 0,
            kind: AudioEventKind::SetNoteOrigin {
                voice: 7,
                origin: crate::game_output::AudioNoteOrigin::Sfx,
            },
            parity_dsp: None,
        },
        AudioEvent {
            sample_offset: offset,
            timer_cycles: 0,
            kind: AudioEventKind::SetNoise {
                voice: 7,
                enabled: false,
            },
            parity_dsp: None,
        },
        AudioEvent {
            sample_offset: offset,
            timer_cycles: 0,
            kind: AudioEventKind::SetPan { voice: 7, pan: 0 },
            parity_dsp: None,
        },
        AudioEvent {
            sample_offset: offset,
            timer_cycles: 0,
            kind: AudioEventKind::SetEchoSend {
                voice: 7,
                enabled: false,
            },
            parity_dsp: None,
        },
        AudioEvent {
            sample_offset: offset,
            timer_cycles: 0,
            kind: AudioEventKind::SetEnvelope {
                attack: 14,
                voice: 7,
                decay: 7,
                sustain: 7,
                release: 24,
            },
            parity_dsp: None,
        },
        AudioEvent {
            sample_offset: offset,
            timer_cycles: 0,
            kind: AudioEventKind::SetPitchWord {
                voice: 7,
                pitch_word: 15_626,
            },
            parity_dsp: None,
        },
        AudioEvent {
            sample_offset: offset,
            timer_cycles: 0,
            kind: AudioEventKind::SetStereoVolume {
                voice: 7,
                left: 50,
                right: 50,
            },
            parity_dsp: None,
        },
        AudioEvent {
            sample_offset: offset,
            timer_cycles: 0,
            kind: AudioEventKind::SetDspEnvelope {
                voice: 7,
                adsr1: 0xfe,
                adsr2: 0xf8,
                gain: 0xb8,
            },
            parity_dsp: None,
        },
        AudioEvent {
            sample_offset: offset,
            timer_cycles: 0,
            kind: AudioEventKind::NoteOn {
                voice: 7,
                pitch: 127,
                instrument: 3,
                volume: 50,
            },
            parity_dsp: None,
        },
    ]);
    frame.sequenced = true;
    let mut audio = vec![0i16; 533 * 2];

    engine.render_frame(&frame, &mut audio, 533, 2);

    assert_eq!(&audio[718..722], &[0, 0, 0, 0]);
    assert_eq!(&audio[722..724], &[-18, -18]);
}

#[test]
fn instrument_fifteen_brr_prefix_matches_snes9x_decoder() {
    let sample = decode_brr_bank_sample(0, 15).expect("instrument 15 in title bank");

    assert_eq!(
        &sample.pcm[..24],
        &[
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, -128, -500, -1090, -1610,
            -1922, -2412,
        ]
    );
    assert_eq!(
        snes::apu::dsp_gaussian_interpolate(0, 0, -128, -500, 203),
        -128
    );
}

#[test]
fn native_dsp_block_tracks_requested_533_sample_libretro_frame() {
    let mut engine = ModernAudioEngine::default();
    let mut audio = vec![0i16; 533 * 2];

    engine.render_frame(&empty_frame_with_writes(&[]), &mut audio, 533, 2);

    assert_eq!(engine.debug_voice_samples()[0].len(), 533);

    let mut startup_engine = ModernAudioEngine::default();
    let mut startup_audio = vec![0i16; 457 * 2];
    startup_engine.render_frame(&empty_frame_with_writes(&[]), &mut startup_audio, 457, 2);
    assert_eq!(startup_engine.debug_voice_samples()[0].len(), 457);
}

#[test]
fn raw_dsp_key_on_waits_for_poll_and_runs_hardware_phase_sequence() {
    let mut engine = ModernAudioEngine::default();
    let voice = &mut engine.voices[0];
    voice.note_origin = Some(crate::game_output::AudioNoteOrigin::Music);
    voice.exact_pitch_word = 3822;
    voice.render_pitch_word = 3822;
    voice.dsp_pitch_counter = 0x4567;
    voice.dsp_pitch_configured = true;
    voice.dsp_envelope_configured = true;
    voice.dsp_adsr1 = 0xff;
    voice.dsp_adsr2 = 0xef;
    voice.dsp_gain = 0xb8;
    voice.exact_parameters_pending = true;

    engine.schedule_dsp_key_on(0, 30, 15, 23, 0);
    engine.advance_dsp_key_on_pipelines(None);
    engine.poll_dsp_key_on_register();
    assert!(engine.voices[0].pending_dsp_key_on.is_some());
    assert_eq!(engine.voices[0].dsp_key_on_pipeline, 0);

    engine.advance_dsp_key_on_pipelines(None);
    engine.poll_dsp_key_on_register();
    assert!(engine.voices[0].pending_dsp_key_on.is_none());
    assert_eq!(engine.voices[0].dsp_key_on_pipeline, 5);

    let mut phases = Vec::new();
    for _ in 0..5 {
        engine.advance_dsp_key_on_pipelines(None);
        assert!(engine.voices[0].active);
        assert!(engine.voices[0].render_dsp_key_on_pipeline_sample(Some(0)));
        phases.push(engine.voices[0].dsp_sample_position);
    }
    assert!(engine.voices[0].dsp_key_on_timed);
    assert_eq!(phases, [0, 0x4000, 0x4000, 0x4000, 0]);
    assert_eq!(engine.voices[0].dsp_pitch_counter, 0);
    assert!(engine.voices[0].brr_started);
    assert_eq!(engine.voices[0].dsp_gain_level, 1024);

    let mut outputs = Vec::new();
    for _ in 0..18 {
        outputs.push(engine.voices[0].next_sample_with_ram_at_counter(None, Some(0)));
    }
    let voice = &engine.voices[0];
    let index = (voice.dsp_sample_position >> 12) as isize;
    assert_eq!(voice.dsp_sample_position, 18 * 3822);
    assert_eq!(((voice.dsp_sample_position >> 4) & 0xff) as u8, 203);
    assert_eq!(
        [
            voice.sample_at(index),
            voice.sample_at(index + 1),
            voice.sample_at(index + 2),
            voice.sample_at(index + 3),
        ],
        [0, 0, -128, -500]
    );
    assert_eq!(outputs[17], -16);
}

#[test]
fn raw_dsp_key_off_waits_for_the_every_other_sample_latch() {
    let mut engine = ModernAudioEngine::default();
    let voice = &mut engine.voices[0];
    voice.active = true;
    voice.dsp_key_on_timed = true;
    voice.dsp_envelope_configured = true;
    voice.dsp_envelope_state = 2;
    voice.dsp_adsr1 = 0xff;
    voice.dsp_adsr2 = 0;
    voice.dsp_gain_level = 100;
    voice.dsp_hidden_gain_level = 100;

    engine.schedule_dsp_key_off(0, 0);
    engine.latch_dsp_key_off_register();
    engine.voices[0].next_sample_with_ram_at_counter(None, Some(0));
    assert_eq!(engine.voices[0].dsp_gain_level, 100);

    engine.poll_dsp_key_on_register();
    engine.latch_dsp_key_off_register();
    engine.voices[0].next_sample_with_ram_at_counter(None, Some(0));
    assert_eq!(engine.voices[0].dsp_gain_level, 92);

    engine.poll_dsp_key_on_register();
    engine.latch_dsp_key_off_register();
    engine.voices[0].next_sample_with_ram_at_counter(None, Some(0));
    assert_eq!(engine.voices[0].dsp_gain_level, 84);
}

#[test]
fn phase_31_koff_waits_for_the_next_every_other_register_poll() {
    let mut engine = ModernAudioEngine {
        dsp_even_cycle: true,
        ..ModernAudioEngine::default()
    };
    let voice = &mut engine.voices[0];
    voice.active = true;
    voice.dsp_envelope_configured = true;
    voice.dsp_envelope_state = 2;
    voice.dsp_gain_level = 100;

    engine.schedule_dsp_key_off(0, 31);
    engine.latch_dsp_key_off_register();
    assert_eq!(engine.voices[0].dsp_envelope_state, 2);
    engine.latch_dsp_key_off_register();
    assert_eq!(engine.voices[0].dsp_envelope_state, 2);
    engine.latch_dsp_key_off_register();
    assert_eq!(engine.voices[0].dsp_envelope_state, 4);
}

#[test]
fn phase_31_kon_waits_for_the_next_every_other_register_poll() {
    let mut engine = ModernAudioEngine {
        dsp_even_cycle: true,
        ..ModernAudioEngine::default()
    };
    engine.schedule_dsp_key_on(0, 30, 15, 23, 31);

    engine.poll_dsp_key_on_register();
    assert!(engine.voices[0].pending_dsp_key_on.is_some());
    assert!(engine.voices[0].latched_dsp_key_on.is_none());
    engine.poll_dsp_key_on_register();
    assert!(engine.voices[0].pending_dsp_key_on.is_some());
    engine.poll_dsp_key_on_register();
    assert!(engine.voices[0].pending_dsp_key_on.is_none());
    assert!(engine.voices[0].latched_dsp_key_on.is_some());
    assert_eq!(engine.voices[0].dsp_key_on_pipeline, 5);
}

#[test]
fn phase_31_kon_on_non_poll_sample_is_visible_at_next_poll() {
    let mut engine = ModernAudioEngine {
        dsp_even_cycle: false,
        ..ModernAudioEngine::default()
    };
    engine.schedule_dsp_key_on(0, 30, 15, 23, 31);

    engine.poll_dsp_key_on_register();
    assert!(engine.voices[0].pending_dsp_key_on.is_some());
    engine.poll_dsp_key_on_register();

    assert!(engine.voices[0].pending_dsp_key_on.is_none());
    assert!(engine.voices[0].latched_dsp_key_on.is_some());
    assert_eq!(engine.voices[0].dsp_key_on_pipeline, 5);
}

#[test]
fn semantic_note_off_applies_at_the_snes_dsp_koff_boundary() {
    let event = crate::game_output::AudioEvent {
        sample_offset: 361,
        timer_cycles: 0,
        kind: AudioEventKind::NoteOff { voice: 7 },
        parity_dsp: None,
    };

    assert_eq!(deferred_voice_sample_offset(&event, 0, false, 1), 353);
    let voice_zero_off = crate::game_output::AudioEvent {
        kind: AudioEventKind::NoteOff { voice: 0 },
        ..event.clone()
    };
    assert_eq!(
        deferred_voice_sample_offset(&voice_zero_off, 0, false, 0),
        352
    );
    let voice_one_off = crate::game_output::AudioEvent {
        kind: AudioEventKind::NoteOff { voice: 1 },
        ..event.clone()
    };
    assert_eq!(
        deferred_voice_sample_offset(&voice_one_off, 0, false, 0),
        352
    );
    let repeated_off = crate::game_output::AudioEvent {
        sample_offset: 445,
        ..event.clone()
    };
    assert_eq!(deferred_voice_sample_offset(&repeated_off, 0, true, 1), 439);
    let repeated_voice_zero_off = crate::game_output::AudioEvent {
        kind: AudioEventKind::NoteOff { voice: 0 },
        ..repeated_off.clone()
    };
    assert_eq!(
        deferred_voice_sample_offset(&repeated_voice_zero_off, 0, true, 1),
        437
    );
    let even_phase_repeated_voice_zero_off = crate::game_output::AudioEvent {
        sample_offset: 512,
        ..repeated_voice_zero_off.clone()
    };
    assert_eq!(
        deferred_voice_sample_offset(&even_phase_repeated_voice_zero_off, 0, true, 1),
        503
    );
    let even_frame_start_repeated_voice_zero_off = crate::game_output::AudioEvent {
        sample_offset: 449,
        ..repeated_voice_zero_off.clone()
    };
    assert_eq!(
        deferred_voice_sample_offset(&even_frame_start_repeated_voice_zero_off, 0, true, 0,),
        440
    );

    let retrigger = crate::game_output::AudioEvent {
        sample_offset: 444,
        timer_cycles: 0,
        kind: AudioEventKind::NoteOn {
            voice: 7,
            pitch: 127,
            instrument: 3,
            volume: 50,
        },
        parity_dsp: None,
    };
    assert_eq!(deferred_voice_sample_offset(&retrigger, 10, false, 0), 434);
    let inactive_repeat = crate::game_output::AudioEvent {
        sample_offset: 58,
        ..retrigger.clone()
    };
    assert_eq!(
        deferred_voice_sample_offset(&inactive_repeat, 7, false, 0),
        51
    );

    let mut music_frame =
        AudioEventFrame::from_route_and_dsp_writes(AudioRouteState::default(), &[]);
    music_frame.events = vec![
        crate::game_output::AudioEvent {
            sample_offset: retrigger.sample_offset,
            timer_cycles: 0,
            kind: AudioEventKind::SetNoteOrigin {
                voice: 7,
                origin: crate::game_output::AudioNoteOrigin::Music,
            },
            parity_dsp: None,
        },
        retrigger.clone(),
    ];
    assert_eq!(
        deferred_retrigger_shift(&music_frame, &retrigger, 2, false, None),
        -1
    );
    assert_eq!(
        deferred_retrigger_shift(&music_frame, &music_frame.events[0], 2, false, None),
        -1
    );

    let mut sfx_frame = music_frame;
    sfx_frame.events.remove(0);
    assert_eq!(
        deferred_retrigger_shift(
            &sfx_frame,
            &retrigger,
            2,
            false,
            Some(crate::game_output::AudioNoteOrigin::Music),
        ),
        -1
    );
    assert_eq!(
        deferred_retrigger_shift(&sfx_frame, &retrigger, 2, false, None),
        7
    );
    assert_eq!(
        deferred_retrigger_shift(&sfx_frame, &retrigger, 2, true, None),
        10
    );
}

#[test]
fn music_voice_zero_skips_the_semantic_decoder_delay() {
    let mut engine = ModernAudioEngine::default();
    engine.voices[0].note_origin = Some(crate::game_output::AudioNoteOrigin::Music);
    engine.voices[0].dsp_pitch_configured = true;
    engine.voices[0].exact_pitch_word = 5724;
    engine.voices[0].dsp_envelope_configured = true;

    engine.load_voice_sample(0, 15, 45, None);

    assert_eq!(engine.voices[0].start_delay_samples, 0);

    engine.voices[0].key_on_count = 1;
    engine.load_voice_sample(0, 15, 45, None);
    assert_eq!(engine.voices[0].start_delay_samples, 0);
}

#[test]
fn fast_attack_music_voice_starts_after_the_kon_envelope_preroll() {
    let mut engine = ModernAudioEngine::default();
    let voice = &mut engine.voices[2];
    voice.note_origin = Some(crate::game_output::AudioNoteOrigin::Music);
    voice.dsp_pitch_configured = true;
    voice.exact_pitch_word = 4290;
    voice.dsp_envelope_configured = true;
    voice.dsp_adsr1 = 0xff;
    voice.dsp_adsr2 = 0xef;

    engine.load_voice_sample(2, 15, 34, None);

    assert_eq!(engine.voices[2].dsp_gain_level, 0x7ff);
    assert_eq!(engine.voices[2].dsp_hidden_gain_level, 0x7f7);
    assert_eq!(engine.voices[2].dsp_envelope_state, 2);
}

#[test]
fn dac_staged_voices_use_the_previous_pipeline_sample() {
    let mut engine = ModernAudioEngine::default();
    let voice = &mut engine.voices[1];
    voice.note_origin = Some(crate::game_output::AudioNoteOrigin::Music);
    voice.dsp_pitch_configured = true;
    voice.exact_pitch_word = 6810;
    voice.dsp_envelope_configured = true;
    voice.dsp_adsr1 = 0xff;
    voice.dsp_adsr2 = 0xef;
    engine.load_voice_sample(1, 15, 53, None);
    assert!(!engine.voices[1].mix_uses_previous_sample);
    engine.load_voice_sample(1, 15, 53, None);
    assert!(engine.voices[1].mix_uses_previous_sample);
}

#[test]
fn inactive_voice_flushes_the_final_dac_stage_once() {
    let mut engine = ModernAudioEngine {
        dsp_output_left: 1024,
        dsp_output_right: -1024,
        ..ModernAudioEngine::default()
    };
    let frame = empty_frame_with_writes(&[]);
    let mut tail = [0i16; 2];

    engine.render_frame(&frame, &mut tail, 1, 2);

    assert_eq!(tail, [1024, -1024]);
    assert_eq!(engine.voices[0].last_output_sample, 0);

    let mut after_tail = [0i16; 2];
    engine.render_frame(&frame, &mut after_tail, 1, 2);
    assert_eq!(after_tail, [0, 0]);
}

#[test]
fn dac_staged_voices_observe_the_visible_dsp_counter_phase() {
    assert_eq!(envelope_counter_for_voice(26_769, true), 26_769);
    assert_eq!(envelope_counter_for_voice(26_769, false), 26_770);
    assert_eq!(envelope_counter_for_voice(0, true), 0);
    assert_eq!(envelope_counter_for_voice(30_719, false), 0);
    assert_eq!(dsp_counter_for_current_sample(2_933), 2_932);
    assert_eq!(dsp_counter_for_current_sample(0), 30_719);
}

#[test]
fn looping_checkpoint_decoder_rereads_the_live_directory_entry() {
    const DIRECTORY: usize = 0x3c00;
    let source = 1u8;
    let old_loop = 0x5000usize;
    let new_loop = 0x6000usize;
    let entry = DIRECTORY + usize::from(source) * 4;
    let mut ram = vec![0u8; 0x10000];
    ram[entry + 2..entry + 4].copy_from_slice(&(new_loop as u16).to_le_bytes());
    ram[old_loop] = 0x03;
    ram[old_loop + 1..old_loop + 9].fill(0x11);
    ram[new_loop] = 0x01;
    ram[new_loop + 1..new_loop + 9].fill(0x22);
    let mut decoder = CheckpointBrrDecoder {
        previous_flags: 0x03,
        loop_address: old_loop as u16,
        source,
        ..CheckpointBrrDecoder::default()
    };

    let decoded = decoder.decode_next(&ram).expect("new loop target block");

    assert_eq!(decoder.address, (new_loop + 9) as u16);
    assert_eq!(decoder.loop_address, new_loop as u16);
    assert_ne!(decoded, [0; 16]);
    assert!(decoder.decode_next(&ram).is_none());
}

#[test]
fn sample_bank_generation_change_releases_every_active_voice() {
    let mut engine = ModernAudioEngine::default();
    for voice in [2usize, 6, 7] {
        engine.voices[voice].active = true;
        engine.voices[voice].dsp_envelope_configured = true;
        engine.voices[voice].dsp_envelope_state = 2;
        engine.voices[voice].dsp_gain_level = 2000;
    }
    let frame = AudioEventFrame::from_route_and_dsp_writes(
        AudioRouteState {
            sample_bank_id: 1,
            sample_bank_generation: 1,
            ..AudioRouteState::default()
        },
        &[],
    );

    engine.render_frame(&frame, &mut [], 0, 2);

    assert_eq!(engine.sample_bank_id, 1);
    assert_eq!(engine.sample_bank_generation, 1);
    assert_eq!(engine.echo_mix_left, 0);
    assert_eq!(engine.echo_mix_right, 0);
    for voice in [2usize, 6, 7] {
        assert_eq!(engine.voices[voice].dsp_envelope_state, 4);
        assert!(engine.voices[voice].active);
    }
}

#[test]
fn completed_sample_bank_upload_is_an_idempotent_publication() {
    let mut engine = ModernAudioEngine {
        echo_left: vec![-2; 16],
        echo_right: vec![-4; 16],
        echo_ring_index: 7,
        echo_ram_initialized: true,
        fir_history_left: [-1; 8],
        fir_history_right: [-2; 8],
        echo_mix_left: 13,
        echo_mix_right: 14,
        ..ModernAudioEngine::default()
    };

    engine.complete_sample_bank_upload(1, 7);

    assert_eq!(engine.sample_bank_id, 1);
    assert_eq!(engine.sample_bank_generation, 7);
    assert_eq!(engine.echo_left, vec![-2; 16]);
    assert_eq!(engine.echo_right, vec![-4; 16]);
    assert_eq!(engine.echo_ring_index, 7);
    assert_eq!(engine.fir_history_left, [-1; 8]);
    assert_eq!(engine.fir_history_right, [-2; 8]);

    let already_published = AudioEventFrame::from_route_and_dsp_writes(
        AudioRouteState {
            sample_bank_id: 1,
            sample_bank_generation: 7,
            ..AudioRouteState::default()
        },
        &[],
    );
    engine.render_frame(&already_published, &mut [], 0, 2);

    assert_eq!(engine.echo_mix_left, 13);
    assert_eq!(engine.echo_mix_right, 14);
    assert_eq!(engine.echo_ring_index, 7);
    assert!(engine.echo_ram_initialized);
}

#[test]
fn checkpoint_render_preserves_the_already_mixed_native_prefix() {
    let mut dsp = vec![0u8; 3024];
    let prefix = [101i16, -202, 303, -404];
    for (index, sample) in prefix.into_iter().enumerate() {
        let offset = 884 + index * 2;
        dsp[offset..offset + 2].copy_from_slice(&sample.to_le_bytes());
    }
    dsp[3020..3022].copy_from_slice(&2u16.to_le_bytes());
    let mut engine = ModernAudioEngine::default();
    engine.seed_dsp_checkpoint_state(&vec![0; 0x10000], &dsp);
    let frame = empty_frame_with_writes(&[]);
    let mut output = vec![0i16; DSP_SAMPLES_PER_FRAME * 2];

    engine.render_frame(&frame, &mut output, DSP_SAMPLES_PER_FRAME as i32, 2);

    assert_eq!(&output[..prefix.len()], &prefix);
    assert!(engine.checkpoint_sample_prefix.is_empty());
    assert_eq!(engine.checkpoint_sample_offset, 0);
}

#[test]
fn canonical_bank_decoder_matches_spc_directory_decoder() {
    let source = 3u8;
    let asset = crate::modern_sample_bank::sample(0, source).unwrap();
    let start = 0x5000usize;
    let mut ram = vec![0u8; 0x10000];
    let entry = 0x3c00 + usize::from(source) * 4;
    ram[entry..entry + 2].copy_from_slice(&(start as u16).to_le_bytes());
    ram[entry + 2..entry + 4]
        .copy_from_slice(&((start + asset.loop_offset) as u16).to_le_bytes());
    ram[start..start + asset.brr.len()].copy_from_slice(asset.brr);

    let canonical = decode_brr_bank_sample(0, source).unwrap();
    let legacy = decode_brr_sample(&ram, source).unwrap();

    assert_eq!(canonical.pcm, legacy.pcm);
    assert_eq!(canonical.loop_start, legacy.loop_start);
    assert_eq!(canonical.loops, legacy.loops);
}

#[test]
fn decodes_out_of_line_brr_loop_body_after_first_end_block() {
    let source = 3u8;
    let mut ram = single_block_sample_ram(source, 0x03, [0x17; 8]);
    let first = 0x5000usize;
    let loop_address = first + 9;
    let entry = 0x3c00 + usize::from(source) * 4;
    ram[entry + 2..entry + 4].copy_from_slice(&(loop_address as u16).to_le_bytes());
    ram[loop_address] = 0x03;
    ram[loop_address + 1..loop_address + 9].copy_from_slice(&[0x71; 8]);

    let sample = decode_brr_sample(&ram, source).expect("looping BRR sample");

    assert!(sample.loops);
    assert_eq!(sample.pcm.len(), 48);
    assert_eq!(sample.loop_start, 32);
}

#[test]
fn checkpoint_continuation_preserves_live_brr_filter_history() {
    let source = 3u8;
    let ram = single_block_sample_ram(source, 0x05, [0; 8]);
    let address = 0x5000usize;
    let window = std::array::from_fn(|index| index as i16);

    let (sample, mut decoder) =
        decode_brr_checkpoint_continuation(&ram, source, address, 0, 1000, 500, window)
            .expect("checkpoint continuation");

    assert_eq!(&sample.pcm[..19], &window);
    let block = decoder.decode_next(&ram).expect("next filtered block");
    assert_eq!(block[0], 936);
    assert_eq!(sample.pcm.len(), 19);
    assert!(!sample.loops);

    // Zero history produces a different next block, proving a checkpoint
    // continuation is not interchangeable with the static catalog sample.
    let (_, mut zero_history) =
        decode_brr_checkpoint_continuation(&ram, source, address, 0, 0, 0, window)
            .expect("zero-history continuation");
    let zero_block = zero_history.decode_next(&ram).expect("zero-history block");
    assert_eq!(zero_block[0], 0);
    assert_ne!(zero_block[0], block[0]);
}

#[test]
fn checkpoint_brr_loop_decodes_on_demand_without_growing_pcm_storage() {
    let source = 3u8;
    let ram = single_block_sample_ram(source, 0x07, [0x11; 8]);
    let address = 0x5000usize;
    let window = [0i16; 19];
    let (sample, decoder) =
        decode_brr_checkpoint_continuation(&ram, source, address, 0, 0, 0, window)
            .expect("checkpoint continuation");
    let mut voice = ModernVoice {
        active: true,
        amplitude: 2048,
        sample_data: sample.pcm,
        sample_backed: true,
        dsp_pitch_configured: true,
        exact_pitch_word: 0xffff,
        render_pitch_word: 0xffff,
        dsp_pitch_counter: 1,
        brr_block_start: 3,
        brr_started: true,
        checkpoint_brr_decoder: Some(decoder),
        ..ModernVoice::default()
    };

    for _ in 0..10_000 {
        voice.next_sample_with_ram(Some(&ram));
    }

    assert!(voice.active);
    assert_eq!(voice.sample_data.len(), 19);
    assert_eq!(voice.brr_block_start, 3);
}

#[test]
fn note_on_uses_brr_sample_when_sample_ram_is_available() {
    let ram = single_block_sample_ram(3, 0x83, [0x77; 8]);
    let mut engine = ModernAudioEngine::default();
    let mut frame = empty_frame_with_writes(&[]);
    frame.events.push(AudioEvent {
        sample_offset: 0,
        timer_cycles: 0,
        kind: AudioEventKind::SetPitchWord {
            voice: 0,
            pitch_word: 0x1000,
        },
        parity_dsp: None,
    });
    frame.events.push(AudioEvent {
        sample_offset: 4,
        timer_cycles: 0,
        kind: AudioEventKind::NoteOn {
            voice: 0,
            pitch: 60,
            instrument: 3,
            volume: 127,
        },
        parity_dsp: None,
    });
    let mut audio = [0i16; 1470];

    engine.render_frame_with_sample_ram(&frame, &mut audio, 735, 2, Some(&ram));

    assert!(engine.voices[0].sample_backed);
    assert_eq!(engine.voices[0].sample_data.len(), 32);
    assert_eq!(
        engine.voices[0].sample_step,
        sample_step_for_pitch_word(0x1000, 32_000)
    );
    assert_eq!(&audio[..10], &[0; 10]);
    assert!(audio.iter().any(|sample| *sample != 0));
}

#[test]
fn normal_render_uses_canonical_bank_without_sample_ram() {
    let mut engine = ModernAudioEngine::default();
    engine.select_sample_bank(1);
    let mut frame = empty_frame_with_writes(&[]);
    frame.events.push(AudioEvent {
        sample_offset: 0,
        timer_cycles: 0,
        kind: AudioEventKind::NoteOn {
            voice: 0,
            pitch: 60,
            instrument: 3,
            volume: 127,
        },
        parity_dsp: None,
    });
    let mut audio = [0i16; 1470];

    engine.render_frame(&frame, &mut audio, 735, 2);

    assert_eq!(engine.sample_bank_id(), 1);
    assert!(engine.voices[0].sample_backed);
    assert!(audio.iter().any(|sample| *sample != 0));
}

#[test]
fn zero_dsp_pitch_freezes_the_current_brr_interpolation_position() {
    let mut engine = ModernAudioEngine::default();
    let voice = &mut engine.voices[0];
    voice.active = true;
    voice.sample_backed = true;
    voice.sample_data = (0..32).map(|sample| sample * 100).collect();
    voice.brr_started = true;
    voice.dsp_pitch_configured = true;
    voice.exact_pitch_word = 0x0100;
    voice.render_pitch_word = 0x0100;
    voice.amplitude = 2048;

    let before_zero = voice.next_sample();
    voice.exact_pitch_word = 0;
    voice.render_pitch_word = 0;
    let after_zero = voice.next_sample();

    assert_eq!(after_zero, before_zero);
    assert_eq!(voice.dsp_pitch_counter, 0x0100);
}

#[test]
fn raw_pitch_write_replaces_register_only_pitch_for_inactive_counter() {
    let mut engine = ModernAudioEngine::default();
    let voice = &mut engine.voices[0];
    voice.active = false;
    voice.dsp_pitch_configured = true;
    voice.exact_pitch_word = 0x0100;
    voice.render_pitch_word = 0x0200;
    voice.pitch_register_only = true;
    voice.dsp_pitch_counter = 0;

    engine.handle_voice_parameter(0, VoiceParameterKind::PitchLow, 0xaf);
    engine.handle_voice_parameter(0, VoiceParameterKind::PitchHigh, 0x0d);
    engine.voices[0].advance_inactive_pitch_counter();

    assert!(!engine.voices[0].pitch_register_only);
    assert_eq!(engine.voices[0].render_pitch_word, 0x0daf);
    assert_eq!(engine.voices[0].dsp_pitch_counter, 0x0daf);
}

#[test]
fn non_looping_brr_terminal_header_reaches_the_envelope_after_two_samples() {
    let mut voice = ModernVoice {
        active: true,
        sample_backed: true,
        sample_data: vec![1; 16],
        dsp_pitch_configured: true,
        render_pitch_word: 0,
        dsp_envelope_configured: true,
        dsp_adsr1: 0xff,
        dsp_adsr2: 0xff,
        dsp_envelope_state: 2,
        dsp_gain_level: 1024,
        dsp_key_on_timed: true,
        dsp_terminal_block_start: Some(12),
        ..ModernVoice::default()
    };

    assert_eq!(voice.next_sample(), 0);
    assert!(voice.active);
    assert_eq!(voice.next_sample(), 0);
    assert!(voice.active);
    assert_eq!(voice.next_sample(), 0);
    assert!(!voice.active);
    assert_eq!(voice.dsp_gain_level, 0);
    assert_eq!(voice.dsp_envelope_state, 4);

    voice.dsp_envelope_state = 2;
    voice.begin_release();
    assert_eq!(voice.dsp_envelope_state, 4);
}

#[test]
fn flat_brr_pipeline_silences_after_terminal_header_reaches_envelope_stage() {
    let mut voice = ModernVoice {
        active: true,
        sample_backed: true,
        sample_data: vec![100; 32],
        sample_loops: false,
        dsp_pitch_configured: true,
        exact_pitch_word: 0x1000,
        render_pitch_word: 0x1000,
        dsp_sample_position: 3 << 12,
        dsp_key_on_timed: true,
        dsp_envelope_configured: true,
        dsp_envelope_state: 2,
        dsp_gain_level: 2047,
        dsp_terminal_block_start: Some(16),
        ..ModernVoice::default()
    };

    let _crosses_decoder_boundary = voice.next_sample();
    assert!(voice.active);
    let _decoder_advances_to_end_block = voice.next_sample();
    assert!(voice.active);
    let _terminal_header_reaches_envelope_stage = voice.next_sample();

    assert!(!voice.active);
    assert_eq!(voice.dsp_gain_level, 0);
    assert_eq!(voice.dsp_envelope_state, 4);
}

#[test]
fn renders_nonzero_audio_from_apu_port_event_without_dsp() {
    let mut engine = ModernAudioEngine::default();
    let mut frame = empty_frame_with_writes(&[]);
    frame.events.push(AudioEvent {
        sample_offset: 0,
        timer_cycles: 0,
        kind: AudioEventKind::ApuPorts {
            write: [0x12, 0, 0, 0],
            pending: [0, 0, 0, 0],
            input: [0x12, 0, 0, 0],
            spc_in: [0; 4],
            spc_out: [0; 4],
        },
        parity_dsp: None,
    });
    frame.queue = AudioQueueState {
        input: [0x12, 0, 0, 0],
        ..AudioQueueState::default()
    };
    let mut audio = [0i16; 16];

    let stats = engine.render_frame(&frame, &mut audio, 8, 2);

    assert!(audio.iter().any(|sample| *sample != 0));
    assert_eq!(stats.triggered_voices, 1);
    assert_eq!(stats.ignored_events, 0);
    assert_eq!(stats.active_voices, 1);
    assert_eq!(engine.last_stats(), stats);
}

#[test]
fn sequenced_quiet_frame_does_not_reinterpret_pending_apu_port() {
    let mut engine = ModernAudioEngine::default();
    let route = AudioRouteState {
        queue: AudioQueueState {
            pending: [0, 0, 0, 0x0a],
            ..AudioQueueState::default()
        },
        ..AudioRouteState::default()
    };
    let mut frame = AudioEventFrame::from_route_and_dsp_writes(route, &[]);
    frame.sequenced = true;
    let mut audio = [1i16; 16];

    let stats = engine.render_frame(&frame, &mut audio, 8, 2);

    assert_eq!(audio, [0; 16]);
    assert_eq!(stats.triggered_voices, 0);
    assert_eq!(stats.active_voices, 0);
}

#[test]
fn music_master_fade_does_not_attenuate_sfx_owned_voice() {
    let mut base = ModernAudioEngine::default();
    base.trigger_voice(0, 0x12, 1100);
    base.music_volume = 0x30;
    let mut music = base.clone();
    music.voices[0].note_origin = Some(crate::game_output::AudioNoteOrigin::Music);
    let mut sfx = base;
    sfx.voices[0].note_origin = Some(crate::game_output::AudioNoteOrigin::Sfx);
    let frame = empty_frame_with_writes(&[]);
    let mut music_audio = [0i16; 32];
    let mut sfx_audio = [0i16; 32];

    music.render_frame(&frame, &mut music_audio, 16, 2);
    sfx.render_frame(&frame, &mut sfx_audio, 16, 2);

    let music_peak = music_audio.iter().map(|sample| sample.abs()).max().unwrap();
    let sfx_peak = sfx_audio.iter().map(|sample| sample.abs()).max().unwrap();
    assert!(music_peak > 0);
    assert!(sfx_peak > music_peak);
    assert!(sfx_peak >= music_peak.saturating_mul(2).saturating_sub(2));
}

#[test]
fn key_on_and_key_off_events_control_modern_voices() {
    let mut engine = ModernAudioEngine::default();
    let mut audio = [0i16; 16];
    let key_on = empty_frame_with_writes(&[DspWriteEvent::new(0x4c, 0x03, 0, 0)]);

    let on_stats = engine.render_frame(&key_on, &mut audio, 8, 2);

    assert_eq!(on_stats.triggered_voices, 2);
    assert_eq!(on_stats.active_voices, 2);

    let key_off = empty_frame_with_writes(&[DspWriteEvent::new(0x5c, 0x03, 0, 0)]);
    let off_stats = engine.render_frame(&key_off, &mut audio, 8, 2);

    assert_eq!(off_stats.active_voices, 0);
}

#[test]
fn pitch_slide_advances_over_its_declared_frames_instead_of_jumping() {
    let mut engine = ModernAudioEngine::default();
    let mut frame = empty_frame_with_writes(&[]);
    frame.events.extend([
        AudioEvent {
            sample_offset: 0,
            timer_cycles: 0,
            kind: AudioEventKind::NoteOn {
                voice: 0,
                pitch: 10,
                instrument: 0,
                volume: 80,
            },
            parity_dsp: None,
        },
        AudioEvent {
            sample_offset: 0,
            timer_cycles: 0,
            kind: AudioEventKind::SetDuration {
                voice: 0,
                frames: 4,
            },
            parity_dsp: None,
        },
        AudioEvent {
            sample_offset: 0,
            timer_cycles: 0,
            kind: AudioEventKind::PitchSlide {
                voice: 0,
                target_pitch: 20,
                frames: 2,
            },
            parity_dsp: None,
        },
    ]);
    let start = phase_step_for_code(10);
    let target = phase_step_for_code(20);
    let mut audio = [0i16; 16];

    engine.render_frame(&frame, &mut audio, 8, 2);

    assert!(engine.voices[0].base_phase_step > start);
    assert!(engine.voices[0].base_phase_step < target);

    engine.render_frame(&empty_frame_with_writes(&[]), &mut audio, 8, 2);
    assert_eq!(engine.voices[0].base_phase_step, target);
}

#[test]
fn typed_envelope_attacks_then_releases_instead_of_being_overwritten() {
    let mut engine = ModernAudioEngine::default();
    let mut note_on = empty_frame_with_writes(&[]);
    note_on.events.extend([
        AudioEvent {
            sample_offset: 0,
            timer_cycles: 0,
            kind: AudioEventKind::SetEnvelope {
                voice: 0,
                attack: 4,
                decay: 2,
                sustain: 8,
                release: 2,
            },
            parity_dsp: None,
        },
        AudioEvent {
            sample_offset: 0,
            timer_cycles: 0,
            kind: AudioEventKind::NoteOn {
                voice: 0,
                pitch: 24,
                instrument: 0,
                volume: 100,
            },
            parity_dsp: None,
        },
    ]);
    let mut audio = [0i16; 16];

    engine.render_frame(&note_on, &mut audio, 8, 2);
    let first_attack = engine.voices[0].amplitude;
    engine.render_frame(&empty_frame_with_writes(&[]), &mut audio, 8, 2);
    let second_attack = engine.voices[0].amplitude;

    assert!(first_attack > 0 && first_attack < 1200);
    assert!(second_attack > first_attack && second_attack < 1200);

    let mut note_off = empty_frame_with_writes(&[]);
    note_off.events.push(AudioEvent {
        sample_offset: 0,
        timer_cycles: 0,
        kind: AudioEventKind::NoteOff { voice: 0 },
        parity_dsp: None,
    });
    engine.render_frame(&note_off, &mut audio, 8, 2);
    assert!(engine.voices[0].active);
    assert!(engine.voices[0].amplitude > 0);

    engine.render_frame(&empty_frame_with_writes(&[]), &mut audio, 8, 2);
    assert!(!engine.voices[0].active);
    assert_eq!(engine.voices[0].amplitude, 0);
}

#[test]
fn noise_selection_survives_note_on_and_restores_instrument_waveform() {
    let mut engine = ModernAudioEngine::default();
    let mut noise_note = empty_frame_with_writes(&[]);
    noise_note.events.extend([
        AudioEvent {
            sample_offset: 0,
            timer_cycles: 0,
            kind: AudioEventKind::SetNoise {
                voice: 0,
                enabled: true,
            },
            parity_dsp: None,
        },
        AudioEvent {
            sample_offset: 0,
            timer_cycles: 0,
            kind: AudioEventKind::NoteOn {
                voice: 0,
                pitch: 24,
                instrument: 0,
                volume: 80,
            },
            parity_dsp: None,
        },
    ]);
    let mut audio = [0i16; 16];

    engine.render_frame(&noise_note, &mut audio, 8, 2);
    assert_eq!(engine.voices[0].timbre, 3);

    let mut tonal_note = empty_frame_with_writes(&[]);
    tonal_note.events.extend([
        AudioEvent {
            sample_offset: 0,
            timer_cycles: 0,
            kind: AudioEventKind::SetNoise {
                voice: 0,
                enabled: false,
            },
            parity_dsp: None,
        },
        AudioEvent {
            sample_offset: 0,
            timer_cycles: 0,
            kind: AudioEventKind::NoteOn {
                voice: 0,
                pitch: 24,
                instrument: 1,
                volume: 80,
            },
            parity_dsp: None,
        },
    ]);

    engine.render_frame(&tonal_note, &mut audio, 8, 2);
    assert_eq!(engine.voices[0].timbre, 1);
}

#[test]
fn tonal_instrument_fifteen_does_not_alias_the_noise_waveform() {
    let mut engine = ModernAudioEngine::default();
    let mut frame = empty_frame_with_writes(&[]);
    frame.events.extend([
        AudioEvent {
            sample_offset: 0,
            timer_cycles: 0,
            kind: AudioEventKind::SetNoise {
                voice: 0,
                enabled: false,
            },
            parity_dsp: None,
        },
        AudioEvent {
            sample_offset: 0,
            timer_cycles: 0,
            kind: AudioEventKind::NoteOn {
                voice: 0,
                pitch: 60,
                instrument: 15,
                volume: 80,
            },
            parity_dsp: None,
        },
    ]);
    let mut audio = [0i16; 16];

    engine.render_frame(&frame, &mut audio, 8, 2);

    assert_eq!(engine.voices[0].instrument_timbre, 15);
    assert_eq!(engine.voices[0].timbre, 0);
}

#[test]
fn typed_pan_produces_distinct_stereo_channels() {
    let mut engine = ModernAudioEngine::default();
    let mut frame = empty_frame_with_writes(&[]);
    frame.events.extend([
        AudioEvent {
            sample_offset: 0,
            timer_cycles: 0,
            kind: AudioEventKind::SetPan {
                voice: 0,
                pan: -127,
            },
            parity_dsp: None,
        },
        AudioEvent {
            sample_offset: 0,
            timer_cycles: 0,
            kind: AudioEventKind::NoteOn {
                voice: 0,
                pitch: 24,
                instrument: 0,
                volume: 80,
            },
            parity_dsp: None,
        },
    ]);
    let mut audio = [0i16; 16];

    engine.render_frame(&frame, &mut audio, 8, 2);

    assert!(audio.chunks_exact(2).any(|pair| pair[0] != 0));
    assert!(audio.chunks_exact(2).all(|pair| pair[1] == 0));
}

#[test]
fn typed_echo_send_produces_a_checkpointed_stereo_tail() {
    let mut engine = ModernAudioEngine::default();
    let mut note = empty_frame_with_writes(&[]);
    note.events.extend([
        AudioEvent {
            sample_offset: 0,
            timer_cycles: 0,
            kind: AudioEventKind::GlobalParameter {
                register: 0x6c,
                value: 0,
            },
            parity_dsp: None,
        },
        AudioEvent {
            sample_offset: 0,
            timer_cycles: 0,
            kind: AudioEventKind::GlobalParameter {
                register: 0x2c,
                value: 64,
            },
            parity_dsp: None,
        },
        AudioEvent {
            sample_offset: 0,
            timer_cycles: 0,
            kind: AudioEventKind::GlobalParameter {
                register: 0x3c,
                value: 64,
            },
            parity_dsp: None,
        },
        AudioEvent {
            sample_offset: 0,
            timer_cycles: 0,
            kind: AudioEventKind::GlobalParameter {
                register: 0x0f,
                value: 127,
            },
            parity_dsp: None,
        },
        AudioEvent {
            sample_offset: 0,
            timer_cycles: 0,
            kind: AudioEventKind::SetEchoSend {
                voice: 0,
                enabled: true,
            },
            parity_dsp: None,
        },
        AudioEvent {
            sample_offset: 0,
            timer_cycles: 0,
            kind: AudioEventKind::NoteOn {
                voice: 0,
                pitch: 24,
                instrument: 0,
                volume: 80,
            },
            parity_dsp: None,
        },
    ]);
    let mut first = [0i16; 16];
    engine.render_frame(&note, &mut first, 8, 2);

    let mut stop = empty_frame_with_writes(&[]);
    stop.events.push(AudioEvent {
        sample_offset: 0,
        timer_cycles: 0,
        kind: AudioEventKind::NoteOff { voice: 0 },
        parity_dsp: None,
    });
    let mut tail = [0i16; 16];
    engine.render_frame(&stop, &mut tail, 8, 2);

    assert!(first.iter().any(|sample| *sample != 0));
    assert!(tail.iter().any(|sample| *sample != 0));
    assert!(engine.echo_left.iter().any(|sample| *sample != 0));
    assert!(engine.echo_right.iter().any(|sample| *sample != 0));
}

#[test]
fn timed_raw_dsp_writes_stage_parameters_before_key_on() {
    let writes = [
        DspWriteEvent::new(0x00, 64, 12, 0),
        DspWriteEvent::new(0x01, 64, 12, 0),
        DspWriteEvent::new(0x02, 0x00, 12, 0),
        DspWriteEvent::new(0x03, 0x10, 12, 0),
        DspWriteEvent::new(0x04, 0x00, 12, 0),
        DspWriteEvent::new(0x05, 0x8f, 12, 0),
        DspWriteEvent::new(0x06, 0xe0, 12, 0),
        DspWriteEvent::new(0x07, 0x7f, 12, 0),
        DspWriteEvent::new(0x4c, 0x01, 12, 0),
    ];
    let frame = empty_frame_with_writes(&writes);
    let mut engine = ModernAudioEngine::default();
    let mut output = [0i16; 1068];

    engine.render_frame(&frame, &mut output, 534, 2);

    let voice = engine.voice_debug_states()[0];
    assert!(voice.active);
    assert_eq!(voice.pitch, 0x1000);
    assert_eq!(voice.adsr1, 0x8f);
    assert_eq!(voice.adsr2, 0xe0);
    assert_eq!(voice.gain_config, 0x7f);
    assert!(engine.debug_voice_samples()[0][..12]
        .iter()
        .all(|sample| *sample == 0));
}

#[test]
fn raw_dsp_source_register_survives_key_on_without_a_rewrite() {
    let first_key_on = empty_frame_with_writes(&[
        DspWriteEvent::new(0x04, 15, 12, 0),
        DspWriteEvent::new(0x4c, 0x01, 12, 0),
    ]);
    let repeated_key_on = empty_frame_with_writes(&[DspWriteEvent::new(0x4c, 0x01, 12, 0)]);
    let mut engine = ModernAudioEngine::default();
    let mut output = [0i16; 1068];

    engine.render_frame(&first_key_on, &mut output, 534, 2);
    assert_eq!(engine.voices[0].instrument_timbre, 15);

    engine.render_frame(&repeated_key_on, &mut output, 534, 2);
    assert_eq!(engine.voices[0].instrument_timbre, 15);
}

#[test]
fn fir_result_clears_low_bit_before_echo_volume() {
    let mut engine = ModernAudioEngine {
        echo_left: vec![4],
        echo_right: vec![4],
        echo_delay_samples: 1,
        echo_remaining_samples: 1,
        echo_ram_initialized: true,
        echo_mix_left: 127,
        echo_mix_right: 127,
        dsp_flags: 0x20,
        ..ModernAudioEngine::default()
    };
    engine.fir_coefficients[7] = 127;
    let mut output = [0i16; 4];

    engine.render_frame(&empty_frame_with_writes(&[]), &mut output, 2, 2);

    assert_eq!(output, [0, 0, 1, 1]);
}

#[test]
fn frame_start_echo_volume_write_updates_the_staged_output_sample() {
    let mut engine = ModernAudioEngine {
        echo_left: vec![-2_972],
        echo_right: vec![0],
        echo_delay_samples: 1,
        echo_delay_register_samples: 1,
        echo_remaining_samples: 1,
        echo_ram_initialized: true,
        echo_mix_left: 30,
        echo_mix_right: 0,
        dsp_flags: 0x20,
        ..ModernAudioEngine::default()
    };
    engine.fir_coefficients[7] = 64;

    let mut preroll = vec![0; 533 * 2];
    engine.render_frame(&empty_frame_with_writes(&[]), &mut preroll, 533, 2);

    let frame = empty_frame_with_writes(&[DspWriteEvent::new(0x2c, 31, 0, 2)]);
    let mut audio = vec![0; 533 * 2];
    engine.render_frame(&frame, &mut audio, 533, 2);

    assert_eq!(audio[0], -360);
    assert_eq!(audio[1], 0);
}

#[test]
fn zero_edl_holds_echo_pointer_at_zero() {
    let mut engine = ModernAudioEngine::default();
    let mut output = [0i16; 16];

    engine.render_frame(&empty_frame_with_writes(&[]), &mut output, 8, 2);

    assert_eq!(engine.echo_debug_state().0, 0);
}

#[test]
fn timed_edl_write_enables_the_initial_echo_ring() {
    let mut engine = ModernAudioEngine::default();
    let mut output = [0i16; 2];
    let frame = empty_frame_with_writes(&[DspWriteEvent::new(0x7d, 1, 0, 19)]);

    engine.render_frame(&frame, &mut output, 1, 2);

    assert_eq!(engine.echo_debug_config(), (0xc8, 512, true));
    assert_eq!(engine.echo_debug_state(), (22, 6, 490));
}

#[test]
fn echo_start_change_preserves_overlapping_live_ram() {
    let mut engine = ModernAudioEngine {
        echo_start_page: 0xc8,
        echo_delay_samples: 512,
        echo_delay_register_samples: 512,
        echo_left: vec![0; 512],
        echo_right: vec![0; 512],
        echo_ram_initialized: true,
        ..ModernAudioEngine::default()
    };
    engine.echo_left[337] = -124;
    engine.echo_right[337] = 246;

    engine.handle_global_parameter(0x6d, 0xc0);
    engine.handle_global_parameter(0x7d, 2);
    let mut output = [0i16; 2];
    engine.render_frame(&empty_frame_with_writes(&[]), &mut output, 1, 2);

    assert_eq!(engine.echo_left[849], -124);
    assert_eq!(engine.echo_right[849], 246);
}

#[test]
fn dirty_echo_ram_rebuild_preserves_dsp_cursor_and_fir_phase() {
    let mut engine = ModernAudioEngine {
        echo_start_page: 0xc8,
        echo_delay_samples: 512,
        echo_delay_register_samples: 512,
        echo_left: vec![0; 512],
        echo_right: vec![0; 512],
        echo_ring_index: 499,
        echo_remaining_samples: 13,
        fir_history_index: 3,
        echo_ram_initialized: true,
        ..ModernAudioEngine::default()
    };
    engine.sample_ram_changed();
    let mut output = [0i16; 800];

    engine.render_frame(&empty_frame_with_writes(&[]), &mut output, 400, 2);

    assert_eq!(engine.echo_ring_index, 387);
    assert_eq!(engine.echo_remaining_samples, 125);
    assert_eq!(engine.fir_history_index, 3);
}

#[test]
fn timed_raw_echo_writes_reach_the_modern_dsp_state() {
    let writes = [
        DspWriteEvent::new(0x2c, 0x20, 20, 0),
        DspWriteEvent::new(0x3c, 0x30, 20, 0),
        DspWriteEvent::new(0x0d, 0x40, 20, 0),
        DspWriteEvent::new(0x4d, 0x03, 20, 0),
        DspWriteEvent::new(0x0f, 0x7f, 20, 0),
        DspWriteEvent::new(0x6d, 0x90, 20, 0),
        DspWriteEvent::new(0x7d, 0x02, 20, 0),
    ];
    let frame = empty_frame_with_writes(&writes);
    let mut engine = ModernAudioEngine::default();
    let mut output = [0i16; 1068];

    engine.render_frame(&frame, &mut output, 534, 2);

    assert_eq!(engine.echo_mix_left, 0x20);
    assert_eq!(engine.echo_mix_right, 0x30);
    assert_eq!(engine.echo_feedback, 0x40);
    assert!(engine.voices[0].echo_send);
    assert!(engine.voices[1].echo_send);
    assert_eq!(engine.fir_coefficients[0], 0x7f);
    assert_eq!(engine.echo_start_page, 0x90);
    assert_eq!(engine.echo_delay_samples, 1024);
}
