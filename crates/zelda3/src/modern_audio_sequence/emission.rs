//! Music keyoffs, looping SFX, raw volume/keyoff emission, semantic SFX keyons, and automation.

use super::*;

impl ModernAudioSequencer {
    pub(super) fn advance_music_keyoffs(
        &mut self,
        frame: &mut AudioEventFrame,
        stats: &mut ModernAudioSequenceStats,
    ) {
        for voice in 0..self.music_keyoff_frames_remaining.len() {
            let frames = self.music_keyoff_frames_remaining[voice];
            let sample_offset = self.music_keyoff_sample_offset[voice];
            if frames == 0 && sample_offset == 0 {
                continue;
            }
            let total_samples = u32::from(frames)
                .saturating_mul(MUSIC_NATIVE_FRAME_SAMPLES as u32)
                .saturating_add(u32::from(sample_offset));
            let remaining_samples =
                total_samples.saturating_sub(self.previous_music_window_samples);
            if remaining_samples < self.music_window_samples {
                self.music_keyoff_frames_remaining[voice] = 0;
                self.music_keyoff_sample_offset[voice] = 0;
                push_event_at_with_timer(
                    frame,
                    remaining_samples as i32,
                    self.music_keyoff_phase[voice],
                    AudioEventKind::DspKeyOff { voice: voice as u8 },
                );
                self.music_keyoff_phase[voice] = 0;
                // Keep ownership latched for the track. A KOF and the next
                // music KON can share a DSP sample; clearing this mask after
                // sequencing would lose the following note's later KOF.
                stats.note_events += 1;
            } else {
                self.music_keyoff_frames_remaining[voice] =
                    (remaining_samples / MUSIC_NATIVE_FRAME_SAMPLES as u32) as u16;
                self.music_keyoff_sample_offset[voice] =
                    (remaining_samples % MUSIC_NATIVE_FRAME_SAMPLES as u32) as u16;
            }
        }
    }

    pub(super) fn advance_sfx_pitch_changes(&mut self, frame: &mut AudioEventFrame) {
        for voice in 0..self.pending_sfx_pitch_changes.len() {
            let changes = &mut self.pending_sfx_pitch_changes[voice];
            let mut index = 0;
            while index < changes.len() {
                changes[index].samples_remaining =
                    changes[index].samples_remaining.saturating_sub(534);
                // Offset 534 is the first sample of the following native DSP
                // frame, not the final sample of the current one.
                if changes[index].samples_remaining < 534 {
                    let change = changes.remove(index);
                    if self.rising_warble_long_pattern[voice]
                        && self.sfx_voice_activation_count[voice] == 2
                    {
                        self.frame_warble_pitch_events.push((
                            voice as u8,
                            change.samples_remaining as i32,
                            change.pitch_word,
                        ));
                    }
                    push_event_at(
                        frame,
                        change.samples_remaining as i32,
                        AudioEventKind::SetPitchRegisterWord {
                            voice: voice as u8,
                            pitch_word: change.pitch_word,
                        },
                    );
                } else {
                    index += 1;
                }
            }
        }
    }

    pub(super) fn advance_sfx_volume_changes(&mut self, frame: &mut AudioEventFrame) {
        for voice in 0..self.pending_sfx_volume_changes.len() {
            let changes = &mut self.pending_sfx_volume_changes[voice];
            let mut index = 0;
            while index < changes.len() {
                changes[index].samples_remaining =
                    changes[index].samples_remaining.saturating_sub(534);
                if changes[index].samples_remaining < 534 {
                    let change = changes.remove(index);
                    if self.rising_warble_long_pattern[voice]
                        && self.sfx_voice_activation_count[voice] == 2
                    {
                        self.frame_warble_volume_events.push((
                            voice as u8,
                            change.samples_remaining as i32,
                            change.left,
                            change.right,
                        ));
                    }
                    push_event_at(
                        frame,
                        change.samples_remaining as i32,
                        AudioEventKind::SetStereoVolume {
                            voice: voice as u8,
                            left: change.left,
                            right: change.right,
                        },
                    );
                } else {
                    index += 1;
                }
            }
        }
    }

    pub(super) fn advance_persistent_sfx_pitch_refreshes(&self, frame: &mut AudioEventFrame) {
        let Some(clock) = self.previous_sfx_clock else {
            return;
        };
        let positions = sfx_overflow_positions_after(clock, -1, 3);
        for voice in 0..8 {
            let pitch_word = self.persistent_sfx_pitch_words[voice];
            if pitch_word == 0 || self.sfx_voice_mask & (1 << voice) == 0 {
                continue;
            }
            for &position in positions.iter().take_while(|position| **position < 534) {
                push_event_at(
                    frame,
                    position as i32,
                    AudioEventKind::SetPitchRegisterWord {
                        voice: voice as u8,
                        pitch_word,
                    },
                );
            }
        }
    }

    pub(super) fn advance_looping_sfx(
        &mut self,
        frame: &mut AudioEventFrame,
        stats: &mut ModernAudioSequenceStats,
    ) {
        let Some((timer_cycles, mut sfx_timer_accum)) = self.previous_sfx_clock else {
            return;
        };
        let first_boundary = sfx_first_boundary(timer_cycles);
        let mut sample_offset = u16::from(first_boundary);
        while sample_offset < 534 {
            let sum = u16::from(sfx_timer_accum) + 0x38;
            sfx_timer_accum = sum as u8;
            if sum >= 0x100 {
                let mut retriggers = Vec::new();
                let mut finished_mask = 0u8;
                for voice in 0..self.looping_sfx_voices.len() {
                    let Some(looping) = self.looping_sfx_voices[voice].as_mut() else {
                        continue;
                    };
                    looping.overflows_remaining = looping.overflows_remaining.saturating_sub(1);
                    if looping.overflows_remaining != 0 {
                        continue;
                    }
                    if looping.active {
                        self.pending_sfx_pitch_changes[voice].clear();
                        push_event_at(
                            frame,
                            i32::from(sample_offset),
                            AudioEventKind::NoteOff { voice: voice as u8 },
                        );
                        if looping.retriggers_remaining == 0 {
                            finished_mask |= 1 << voice;
                        } else {
                            looping.active = false;
                            looping.overflows_remaining = looping.gap_overflows;
                        }
                        stats.note_events += 1;
                    } else {
                        let mut exact = looping.exact;
                        if let Some(pitch_word) = looping
                            .staggered_chime
                            .then(|| {
                                staggered_chime_retrigger_pitch(
                                    looping.step.voice,
                                    looping.retrigger_index,
                                )
                            })
                            .flatten()
                        {
                            exact.dsp_pitch = pitch_word;
                        }
                        retriggers.push(PendingSfxStep {
                            step: looping.step,
                            exact: Some(exact),
                            engine_dsp_envelope: None,
                            delay_after_previous: 0,
                            preserve_existing_volume: false,
                            // A loop KON reuses the already-programmed DSP
                            // volume. Parameter writes preserve that behavior
                            // while still making the NoteOn self-describing.
                            volume_via_parameters: !(looping.staggered_chime
                                && looping.step.voice == 2
                                && matches!(looping.retrigger_index, 0 | 3)),
                            refresh_repeat_on_keyon: false,
                            preserve_inactive_pitch_latch: false,
                            engine_keyoff_owned: false,
                        });
                        looping.retriggers_remaining =
                            looping.retriggers_remaining.saturating_sub(1);
                        looping.retrigger_index = looping.retrigger_index.saturating_add(1);
                        looping.active = true;
                        looping.overflows_remaining = if looping.staggered_chime
                            && staggered_chime_retrigger_pitch(
                                looping.step.voice,
                                looping.retrigger_index,
                            )
                            .is_none()
                            && looping.retriggers_remaining == 0
                        {
                            34
                        } else {
                            looping.active_overflows
                        };
                    }
                }
                for pending in retriggers {
                    self.emit_sfx_step_at(frame, pending, i32::from(sample_offset), stats);
                }
                for voice in 0..8 {
                    if finished_mask & (1 << voice) != 0 {
                        self.looping_sfx_voices[voice] = None;
                        self.sfx_release_pending_mask |= 1 << voice;
                    }
                }
            }
            sample_offset += 64;
        }
    }

    pub(super) fn emit_semantic_sfx_echo_changes(
        &mut self,
        spc: Option<crate::game_output::SpcSequencerState>,
        frame: &mut AudioEventFrame,
    ) {
        let Some(spc) = spc else {
            return;
        };
        for event_index in 0..usize::from(spc.sfx_echo_count.min(8)) {
            let mask = spc.sfx_echo_masks[event_index];
            let enabled = spc.sfx_echo_enabled[event_index];
            let sample_offset = i32::from(spc.sfx_echo_offsets[event_index]);
            for voice in 0..8 {
                if mask & (1 << voice) != 0 {
                    push_event_at(
                        frame,
                        sample_offset,
                        AudioEventKind::SetEchoSend {
                            voice: voice as u8,
                            enabled,
                        },
                    );
                }
            }
        }
    }

    pub(super) fn emit_semantic_sfx_pitch_changes(
        &mut self,
        spc: Option<crate::game_output::SpcSequencerState>,
        frame: &mut AudioEventFrame,
    ) {
        let Some(spc) = spc else {
            return;
        };
        for event_index in 0..usize::from(spc.sfx_pitch_count.min(32)) {
            let mask = spc.sfx_pitch_masks[event_index];
            let pitch_word = spc.sfx_pitch_words[event_index];
            let sample_offset = i32::from(spc.sfx_pitch_offsets[event_index]);
            for voice in 0..8 {
                if mask & (1 << voice) != 0 {
                    if self.rising_warble_long_pattern[voice]
                        && self.sfx_voice_activation_count[voice] >= 2
                    {
                        continue;
                    }
                    frame.events.retain(|event| {
                        !(event.sample_offset >= sample_offset
                            && matches!(
                                event.kind,
                                AudioEventKind::SetPitchWord { voice: event_voice, .. }
                                    | AudioEventKind::SetPitchRegisterWord { voice: event_voice, .. }
                                    if usize::from(event_voice) == voice
                            ))
                    });
                    self.pending_sfx_pitch_changes[voice].clear();
                    let has_key_on = frame.events.iter().any(|event| {
                        matches!(
                            event.kind,
                            AudioEventKind::NoteOn {
                                voice: event_voice,
                                ..
                            } | AudioEventKind::KeyOnVoice {
                                voice: event_voice,
                                ..
                            } if usize::from(event_voice) == voice
                        )
                    });
                    push_event_at(
                        frame,
                        sample_offset,
                        AudioEventKind::SetNoteOrigin {
                            voice: voice as u8,
                            origin: AudioNoteOrigin::Sfx,
                        },
                    );
                    push_event_at(
                        frame,
                        sample_offset,
                        if !has_key_on {
                            AudioEventKind::SetPitchRegisterWord {
                                voice: voice as u8,
                                pitch_word,
                            }
                        } else {
                            AudioEventKind::SetPitchWord {
                                voice: voice as u8,
                                pitch_word,
                            }
                        },
                    );
                }
            }
        }
    }

    pub(super) fn emit_semantic_sfx_volume_changes(
        &self,
        spc: Option<crate::game_output::SpcSequencerState>,
        frame: &mut AudioEventFrame,
    ) {
        let Some(spc) = spc else {
            return;
        };
        for event_index in 0..usize::from(spc.sfx_volume_count.min(32)) {
            let semantic_volume_mask = if spc.spc_in[1] == 0x05 {
                u8::MAX
            } else {
                self.engine_automated_sfx_volume_mask | 0x80
            };
            let mask = spc.sfx_volume_masks[event_index] & semantic_volume_mask;
            let sample_offset = i32::from(spc.sfx_volume_offsets[event_index]);
            for voice in 0..8 {
                if mask & (1 << voice) == 0 {
                    continue;
                }
                if self.rising_warble_long_pattern[voice]
                    && self.sfx_voice_activation_count[voice] >= 2
                {
                    continue;
                }
                frame.events.retain(|event| {
                    !(event.sample_offset >= sample_offset
                        && matches!(
                            event.kind,
                            AudioEventKind::SetStereoVolume {
                                voice: event_voice,
                                ..
                            } if usize::from(event_voice) == voice
                        ))
                });
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetStereoVolume {
                        voice: voice as u8,
                        left: spc.sfx_volume_left[event_index],
                        right: spc.sfx_volume_right[event_index],
                    },
                );
            }
        }
    }

    pub(super) fn emit_raw_volume_changes(
        &self,
        spc: Option<crate::game_output::SpcSequencerState>,
        frame: &mut AudioEventFrame,
    ) {
        let Some(spc) = spc else {
            return;
        };
        for index in 0..usize::from(spc.raw_volume_count.min(32)) {
            let mask = spc.raw_volume_masks[index];
            let sample_offset = i32::from(spc.raw_volume_offsets[index]);
            for voice in 0..8 {
                if mask & (1 << voice) == 0 {
                    continue;
                }
                if self.rising_warble_long_pattern[voice]
                    && self.sfx_voice_activation_count[voice] >= 2
                {
                    continue;
                }
                frame.events.retain(|event| {
                    !(event.sample_offset == sample_offset
                        && matches!(
                            event.kind,
                            AudioEventKind::SetStereoVolume {
                                voice: event_voice,
                                ..
                            } if usize::from(event_voice) == voice
                        ))
                });
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetStereoVolume {
                        voice: voice as u8,
                        left: spc.raw_volume_left[index],
                        right: spc.raw_volume_right[index],
                    },
                );
            }
        }
    }

    pub(super) fn emit_raw_envelope_changes(
        &self,
        spc: Option<crate::game_output::SpcSequencerState>,
        frame: &mut AudioEventFrame,
    ) {
        let Some(spc) = spc else {
            return;
        };
        for index in 0..usize::from(spc.raw_envelope_count.min(32)) {
            let parameter = match spc.raw_envelope_registers[index] {
                5 => VoiceParameterKind::Adsr1,
                6 => VoiceParameterKind::Adsr2,
                7 => VoiceParameterKind::Gain,
                _ => continue,
            };
            let mask = spc.raw_envelope_masks[index];
            let sample_offset = i32::from(spc.raw_envelope_offsets[index]);
            for voice in 0..8 {
                if mask & (1 << voice) == 0 {
                    continue;
                }
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::VoiceParameter {
                        voice: voice as u8,
                        parameter,
                        value: spc.raw_envelope_values[index],
                    },
                );
            }
        }
    }

    pub(super) fn emit_raw_pitch_changes(
        &mut self,
        spc: Option<crate::game_output::SpcSequencerState>,
        latch_release_offsets: [Option<i32>; 8],
        frame: &mut AudioEventFrame,
    ) {
        let Some(spc) = spc else {
            return;
        };
        for index in 0..usize::from(spc.raw_pitch_count.min(128)) {
            let (event_mask, pitch_word, raw_offset) = raw_pitch_event(&spc, index);
            let sample_offset = i32::from(raw_offset);
            for (voice, &latch_release_offset) in latch_release_offsets.iter().enumerate() {
                if event_mask & (1 << voice) == 0 {
                    continue;
                }
                if self.rising_warble_long_pattern[voice]
                    && self.sfx_voice_activation_count[voice] >= 2
                {
                    continue;
                }
                frame.events.retain(|event| {
                    !(event.sample_offset >= sample_offset
                        && matches!(
                            event.kind,
                            AudioEventKind::SetPitchWord { voice: event_voice, .. }
                                | AudioEventKind::SetPitchRegisterWord { voice: event_voice, .. }
                                if usize::from(event_voice) == voice
                        ))
                });
                push_event_at(
                    frame,
                    sample_offset,
                    if self.semantic_pitch_latch_mask & (1 << voice) != 0
                        && latch_release_offset
                            .is_none_or(|release_offset| sample_offset <= release_offset)
                    {
                        AudioEventKind::SetPitchRegisterWord {
                            voice: voice as u8,
                            pitch_word,
                        }
                    } else {
                        AudioEventKind::SetPitchWord {
                            voice: voice as u8,
                            pitch_word,
                        }
                    },
                );
            }
        }
    }

    pub(super) fn emit_raw_echo_enable_changes(
        &self,
        spc: Option<crate::game_output::SpcSequencerState>,
        frame: &mut AudioEventFrame,
    ) {
        let Some(spc) = spc else {
            return;
        };
        for index in 0..usize::from(spc.echo_enable_count.min(16)) {
            let sample_offset = i32::from(spc.echo_enable_offsets[index]);
            let mask = spc.echo_enable_values[index];
            for voice in 0..8 {
                frame.events.retain(|event| {
                    !(event.sample_offset >= sample_offset
                        && matches!(
                            event.kind,
                            AudioEventKind::SetEchoSend {
                                voice: event_voice,
                                ..
                            } if usize::from(event_voice) == voice
                        ))
                });
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetEchoSend {
                        voice: voice as u8,
                        enabled: mask & (1 << voice) != 0,
                    },
                );
            }
        }
    }

    pub(super) fn emit_raw_music_keyoffs(
        &mut self,
        spc: Option<crate::game_output::SpcSequencerState>,
        frame: &mut AudioEventFrame,
        stats: &mut ModernAudioSequenceStats,
    ) {
        let Some(spc) = spc else {
            return;
        };
        for index in 0..usize::from(spc.raw_kof_count.min(32)) {
            let mask = spc.raw_kof_masks[index];
            let sample_offset = i32::from(spc.raw_kof_offsets[index]);
            for voice in 0..8 {
                if mask & (1 << voice) == 0 {
                    continue;
                }
                if self.rising_warble_long_pattern[voice]
                    && self.sfx_voice_activation_count[voice] >= 2
                {
                    continue;
                }
                if !frame.events.iter().any(|event| {
                    event.sample_offset == sample_offset
                        && matches!(
                            event.kind,
                            AudioEventKind::NoteOff { voice: event_voice }
                                if usize::from(event_voice) == voice
                        )
                }) {
                    push_event_at(
                        frame,
                        sample_offset,
                        AudioEventKind::NoteOff { voice: voice as u8 },
                    );
                    stats.note_events += 1;
                }
                self.mark_music_voice_inactive(voice as u8);
            }
        }
    }

    pub(super) fn emit_raw_echo_volume_changes(
        &self,
        spc: Option<crate::game_output::SpcSequencerState>,
        frame: &mut AudioEventFrame,
    ) {
        let Some(spc) = spc else {
            return;
        };
        for index in 0..usize::from(spc.echo_volume_count.min(32)) {
            push_event_at(
                frame,
                i32::from(spc.echo_volume_offsets[index]),
                AudioEventKind::GlobalParameter {
                    register: spc.echo_volume_registers[index],
                    value: spc.echo_volume_values[index],
                },
            );
        }
    }

    pub(super) fn emit_raw_global_changes(
        &self,
        spc: Option<crate::game_output::SpcSequencerState>,
        frame: &mut AudioEventFrame,
    ) {
        let Some(spc) = spc else {
            return;
        };
        for index in 0..usize::from(spc.global_count.min(32)) {
            let register = spc.global_registers[index];
            let value = spc.global_values[index];
            let sample_offset = i32::from(spc.global_offsets[index]);
            frame.events.retain(|event| {
                !(event.sample_offset == sample_offset
                    && matches!(
                        event.kind,
                        AudioEventKind::GlobalParameter {
                            register: event_register,
                            ..
                        } if event_register == register
                    ))
            });
            push_event_at(
                frame,
                sample_offset,
                AudioEventKind::GlobalParameter { register, value },
            );
        }
    }

    pub(super) fn emit_port3_allocator_keyoffs(
        &mut self,
        spc: Option<crate::game_output::SpcSequencerState>,
        frame: &mut AudioEventFrame,
        stats: &mut ModernAudioSequenceStats,
    ) {
        let Some(spc) = spc else {
            return;
        };
        for event_index in 0..usize::from(spc.sfx_kof_count.min(8)) {
            let mask = spc.sfx_kof_masks[event_index];
            let sample_offset = i32::from(spc.sfx_kof_offsets[event_index]);
            for voice in 0..8 {
                if mask & (1 << voice) != 0 {
                    frame.events.retain(|event| {
                        !(event.sample_offset > sample_offset
                            && matches!(
                                event.kind,
                                AudioEventKind::SetPitchWord { voice: event_voice, .. }
                                    | AudioEventKind::SetPitchRegisterWord { voice: event_voice, .. }
                                    if usize::from(event_voice) == voice
                            ))
                    });
                    push_event_at(
                        frame,
                        sample_offset,
                        AudioEventKind::SetNoteOrigin {
                            voice: voice as u8,
                            origin: AudioNoteOrigin::Sfx,
                        },
                    );
                    push_event_at(
                        frame,
                        sample_offset,
                        AudioEventKind::NoteOff { voice: voice as u8 },
                    );
                    stats.note_events += 1;
                    self.pending_sfx_pitch_changes[voice].clear();
                    if spc.is_chan_on & (1 << voice) != 0 {
                        self.sfx_voice_mask |= 1 << voice;
                        self.active_voice_mask |= 1 << voice;
                        self.sfx_release_pending_mask &= !(1 << voice);
                        self.sfx_release_overflows_remaining[voice] = 0;
                    }
                }
            }
        }
    }

    pub(super) fn emit_semantic_sfx_keyons(
        &mut self,
        spc: Option<crate::game_output::SpcSequencerState>,
        processed_masks: &mut [u8; 8],
        pitch_latch_release_offsets: &mut [Option<i32>; 8],
        frame: &mut AudioEventFrame,
        stats: &mut ModernAudioSequenceStats,
    ) {
        let Some(spc) = spc else {
            return;
        };
        for (event_index, processed_mask) in processed_masks
            .iter_mut()
            .enumerate()
            .take(usize::from(spc.sfx_kon_count.min(8)))
        {
            let receipt_mask = spc.sfx_kon_owned_masks[event_index];
            let receipt_offset = i32::from(spc.sfx_kon_offsets[event_index]);
            for voice in 0..8 {
                if receipt_mask & *processed_mask & (1 << voice) == 0 {
                    continue;
                }
                let has_semantic_key_on = frame.events.iter().any(|event| {
                    event.sample_offset == receipt_offset
                        && matches!(
                            event.kind,
                            AudioEventKind::KeyOnVoice {
                                voice: event_voice,
                                ..
                            } if usize::from(event_voice) == voice
                        )
                });
                // The pre-sequence receipt already transferred this voice to
                // the engine. `sequence_sfx` may nevertheless have expanded
                // the just-received command and queued catalog pitch changes
                // before this post-sequence cleanup pass. Drop those future
                // synthetic writes as well as the frame-local events below;
                // otherwise they leak into the next frame and retune the
                // engine-owned voice after its KON.
                self.pending_sfx_pitch_changes[voice].clear();
                // A semantic KON already emitted on the pre-sequence pass owns
                // this voice for the remainder of the frame. Discard catalog
                // automation queued later in the same frame without a
                // corresponding engine receipt.
                let ownership_start = (0..event_index)
                    .filter(|&index| spc.sfx_kon_masks[index] & (1 << voice) != 0)
                    .map(|index| i32::from(spc.sfx_kon_offsets[index]) + 1)
                    .max()
                    .unwrap_or(0);
                frame.events.retain(|event| {
                    let conflicting_note_on = event.sample_offset >= ownership_start
                        && (has_semantic_key_on || event.sample_offset != receipt_offset)
                        && matches!(
                            event.kind,
                            AudioEventKind::NoteOn {
                                voice: event_voice,
                                ..
                            } if usize::from(event_voice) == voice
                        );
                    let conflicting_automation = (event.sample_offset > receipt_offset
                        || (has_semantic_key_on && event.sample_offset == receipt_offset)
                        || (event.sample_offset >= ownership_start
                            && event.sample_offset < receipt_offset))
                        && matches!(
                            event.kind,
                            AudioEventKind::SetNoteOrigin { voice: event_voice, .. }
                                | AudioEventKind::SetPitchWord { voice: event_voice, .. }
                                | AudioEventKind::SetPitchRegisterWord { voice: event_voice, .. }
                                | AudioEventKind::SetNoise { voice: event_voice, .. }
                                | AudioEventKind::SetPan { voice: event_voice, .. }
                                | AudioEventKind::SetEchoSend { voice: event_voice, .. }
                                | AudioEventKind::SetEnvelope { voice: event_voice, .. }
                                | AudioEventKind::SetStereoVolume { voice: event_voice, .. }
                                | AudioEventKind::SetDspEnvelope { voice: event_voice, .. }
                                | AudioEventKind::PitchSlide { voice: event_voice, .. }
                                | AudioEventKind::SetDuration { voice: event_voice, .. }
                                if usize::from(event_voice) == voice
                        );
                    !conflicting_note_on && !conflicting_automation
                });
            }
            let mask = spc.sfx_kon_owned_masks[event_index] & !*processed_mask;
            let sample_offset = i32::from(spc.sfx_kon_offsets[event_index]);
            for (voice, pitch_latch_release_offset) in
                pitch_latch_release_offsets.iter_mut().enumerate()
            {
                if mask & (1 << voice) == 0 {
                    continue;
                }
                let receipt_source = spc.sfx_kon_sources[event_index][voice];
                if self.bank1_id95_active
                    && voice == usize::from(self.bank1_id95_voice)
                    && matches!(receipt_source, 1 | 20)
                {
                    *processed_mask |= 1 << voice;
                    continue;
                }
                if spc.sfx_kon_sources[event_index][voice] == 21
                    && frame.events.iter().any(|event| {
                        event.sample_offset == sample_offset
                            && matches!(
                                event.kind,
                                AudioEventKind::KeyOnVoice {
                                    voice: target,
                                    source: 21,
                                    ..
                                } if usize::from(target) != voice
                                    && self.rising_warble_long_pattern[usize::from(target)]
                            )
                    })
                {
                    *processed_mask |= 1 << voice;
                    continue;
                }
                if self.rising_warble_long_pattern[voice]
                    && self.sfx_voice_activation_count[voice] >= 2
                {
                    continue;
                }
                if self.semantic_pitch_latch_mask & (1 << voice) != 0 {
                    *pitch_latch_release_offset = Some(sample_offset);
                }
                let receipt_echo_mask = semantic_echo_mask_at(&spc, sample_offset);
                let receipt_pitch = (0..usize::from(spc.raw_pitch_count.min(128)))
                    .rev()
                    .find(|&index| {
                        let (mask, _, offset) = raw_pitch_event(&spc, index);
                        mask & (1 << voice) != 0 && i32::from(offset) == sample_offset
                    })
                    .map(|index| raw_pitch_event(&spc, index).1)
                    .or_else(|| {
                        (0..usize::from(spc.sfx_pitch_count.min(32)))
                            .rev()
                            .find(|&index| {
                                spc.sfx_pitch_masks[index] & (1 << voice) != 0
                                    && i32::from(spc.sfx_pitch_offsets[index]) == sample_offset
                            })
                            .map(|index| spc.sfx_pitch_words[index])
                    });
                if !self.semantic_sfx_pending_steps[voice].is_empty()
                    || self.semantic_sfx_repeat_steps[voice].is_some()
                {
                    // Loop automation runs before semantic receipts. Replace a
                    // coincident synthetic trigger with the engine-confirmed
                    // pending/repeat definition instead of layering both.
                    frame.events.retain(|event| {
                        !(event.sample_offset >= sample_offset
                            && matches!(
                                    event.kind,
                                    AudioEventKind::NoteOn {
                                        voice: event_voice,
                                        ..
                                    } if usize::from(event_voice) == voice
                            ))
                    });
                }
                let setup_index =
                    (0..usize::from(spc.sfx_setup_count.min(8)))
                        .rev()
                        .find(|&index| {
                            spc.sfx_setup_masks[index] & (1 << voice) != 0
                                && i32::from(spc.sfx_setup_offsets[index]) <= sample_offset
                        });
                let setup_index = setup_index.filter(|&index| {
                    if i32::from(spc.sfx_setup_offsets[index]) < sample_offset {
                        return true;
                    }
                    if frame.events.iter().any(|event| {
                        event.sample_offset < i32::from(spc.sfx_setup_offsets[index])
                            && matches!(
                                event.kind,
                                AudioEventKind::NoteOn {
                                    voice: event_voice,
                                    ..
                                } if usize::from(event_voice) == voice
                            )
                    }) {
                        return true;
                    }
                    let source = spc.sfx_setup_sources[index];
                    let pending_matches =
                        self.semantic_sfx_pending_steps[voice]
                            .iter()
                            .any(|pending| {
                                pending.step.instrument == source
                                    && receipt_pitch.is_none_or(|pitch| {
                                        pending.exact.is_some_and(|exact| exact.dsp_pitch == pitch)
                                    })
                            });
                    let repeat_matches =
                        self.semantic_sfx_repeat_steps[voice].is_some_and(|repeat| {
                            repeat.step.instrument == source
                                && receipt_pitch.is_none_or(|pitch| {
                                    repeat.exact.is_some_and(|exact| exact.dsp_pitch == pitch)
                                })
                        });
                    !pending_matches && !repeat_matches
                });
                if let Some(setup_index) = setup_index {
                    self.pending_sfx_pitch_changes[voice].clear();
                    self.engine_automated_sfx_volume_mask |= 1 << voice;
                    let setup_offset = i32::from(spc.sfx_setup_offsets[setup_index]);
                    let ownership_start = (0..event_index)
                        .filter(|&index| spc.sfx_kon_masks[index] & (1 << voice) != 0)
                        .map(|index| i32::from(spc.sfx_kon_offsets[index]) + 1)
                        .max()
                        .unwrap_or(0);
                    frame.events.retain(|event| {
                        !(event.sample_offset >= ownership_start
                            && matches!(
                                event.kind,
                                AudioEventKind::NoteOn {
                                    voice: event_voice,
                                    ..
                                } if usize::from(event_voice) == voice
                            ))
                    });
                    push_event_at(
                        frame,
                        sample_offset,
                        AudioEventKind::SetNoteOrigin {
                            voice: voice as u8,
                            origin: AudioNoteOrigin::Sfx,
                        },
                    );
                    if let Some(pitch_word) = receipt_pitch {
                        push_event_at(
                            frame,
                            sample_offset,
                            AudioEventKind::SetPitchWord {
                                voice: voice as u8,
                                pitch_word,
                            },
                        );
                    }
                    let setup_volume_index = (0..usize::from(spc.sfx_volume_count.min(32)))
                        .rev()
                        .find(|&index| {
                            spc.sfx_volume_masks[index] & (1 << voice) != 0
                                && i32::from(spc.sfx_volume_offsets[index]) <= sample_offset
                                && i32::from(spc.sfx_volume_offsets[index]) >= setup_offset
                        });
                    if let Some(volume_index) = setup_volume_index {
                        push_event_at(
                            frame,
                            i32::from(spc.sfx_volume_offsets[volume_index]),
                            AudioEventKind::SetStereoVolume {
                                voice: voice as u8,
                                left: spc.sfx_volume_left[volume_index],
                                right: spc.sfx_volume_right[volume_index],
                            },
                        );
                    }
                    push_event_at(
                        frame,
                        sample_offset,
                        receipt_keyon_event(&spc, event_index, voice),
                    );
                    if let Some(mut repeat) = self.semantic_sfx_repeat_steps[voice] {
                        repeat.step.instrument = spc.sfx_setup_sources[setup_index];
                        repeat.step.echo = receipt_echo_mask & (1 << voice) != 0;
                        if let Some(mut exact) = repeat.exact {
                            exact.instrument = spc.sfx_setup_sources[setup_index];
                            exact.adsr1 = spc.sfx_setup_adsr1[setup_index];
                            exact.adsr2 = spc.sfx_setup_adsr2[setup_index];
                            exact.gain = spc.sfx_setup_gain[setup_index];
                            if let Some(pitch_word) = receipt_pitch {
                                exact.dsp_pitch = pitch_word;
                            }
                            exact.echo = repeat.step.echo;
                            if let Some(volume_index) = setup_volume_index {
                                repeat.step.volume = spc.sfx_volume_left[volume_index]
                                    .unsigned_abs()
                                    .max(spc.sfx_volume_right[volume_index].unsigned_abs());
                                exact.volume = repeat.step.volume;
                                exact.volume_left = spc.sfx_volume_left[volume_index];
                                exact.volume_right = spc.sfx_volume_right[volume_index];
                            }
                            repeat.exact = Some(exact);
                        }
                        self.semantic_sfx_repeat_steps[voice] = Some(repeat);
                    }
                    *processed_mask |= 1 << voice;
                    stats.note_events += 1;
                    continue;
                }
                if !self.semantic_sfx_pending_steps[voice].is_empty() {
                    let matching_pending = receipt_pitch.and_then(|receipt_pitch| {
                        self.semantic_sfx_pending_steps[voice]
                            .iter()
                            .position(|pending| {
                                pending
                                    .exact
                                    .is_some_and(|exact| exact.dsp_pitch == receipt_pitch)
                            })
                    });
                    let mut pending = if let Some(index) = matching_pending {
                        self.semantic_sfx_pending_steps[voice].remove(index)
                    } else if receipt_pitch.is_some() {
                        self.semantic_sfx_repeat_steps[voice]
                            .unwrap_or_else(|| self.semantic_sfx_pending_steps[voice].remove(0))
                    } else {
                        self.semantic_sfx_pending_steps[voice].remove(0)
                    };
                    apply_semantic_keyon_state(
                        &mut pending,
                        &spc,
                        voice,
                        event_index,
                        receipt_pitch,
                        receipt_echo_mask,
                        sample_offset,
                    );
                    if pending.refresh_repeat_on_keyon {
                        self.semantic_sfx_repeat_steps[voice] = Some(pending);
                    }
                    pending.engine_keyoff_owned = true;
                    self.emit_sfx_step_at(frame, pending, sample_offset, stats);
                    *processed_mask |= 1 << voice;
                } else if let Some(mut pending) = self.semantic_sfx_repeat_steps[voice] {
                    apply_semantic_keyon_state(
                        &mut pending,
                        &spc,
                        voice,
                        event_index,
                        receipt_pitch,
                        receipt_echo_mask,
                        sample_offset,
                    );
                    pending.engine_keyoff_owned = true;
                    self.emit_sfx_step_at(frame, pending, sample_offset, stats);
                    *processed_mask |= 1 << voice;
                } else {
                    self.pending_sfx_pitch_changes[voice].clear();
                    push_event_at(
                        frame,
                        sample_offset,
                        AudioEventKind::SetNoteOrigin {
                            voice: voice as u8,
                            origin: AudioNoteOrigin::Sfx,
                        },
                    );
                    if let Some(pitch_word) = receipt_pitch {
                        push_event_at(
                            frame,
                            sample_offset,
                            AudioEventKind::SetPitchWord {
                                voice: voice as u8,
                                pitch_word,
                            },
                        );
                    }
                    let (left, right) = semantic_volume_at(&spc, voice, sample_offset)
                        .unwrap_or((spc.voice_volume_left[voice], spc.voice_volume_right[voice]));
                    push_event_at(
                        frame,
                        sample_offset,
                        AudioEventKind::SetStereoVolume {
                            voice: voice as u8,
                            left,
                            right,
                        },
                    );
                    push_event_at(
                        frame,
                        sample_offset,
                        receipt_keyon_event(&spc, event_index, voice),
                    );
                    *processed_mask |= 1 << voice;
                    stats.note_events += 1;
                }
            }
            for voice in 0..8 {
                if receipt_mask & (1 << voice) == 0 {
                    continue;
                }
                push_event_at(
                    frame,
                    receipt_offset,
                    AudioEventKind::SetEchoSend {
                        voice: voice as u8,
                        enabled: semantic_echo_mask_at(&spc, receipt_offset) & (1 << voice) != 0,
                    },
                );
            }
        }
    }

    pub(super) fn emit_engine_music_keyons(
        &mut self,
        spc: Option<crate::game_output::SpcSequencerState>,
        frame: &mut AudioEventFrame,
        stats: &mut ModernAudioSequenceStats,
    ) {
        let Some(spc) = spc else {
            return;
        };
        for index in 0..usize::from(spc.sfx_kon_count.min(8)) {
            let mask = spc.sfx_kon_masks[index] & !spc.sfx_kon_owned_masks[index];
            let sample_offset = i32::from(spc.sfx_kon_offsets[index]);
            for voice in 0..8 {
                if mask & (1 << voice) == 0 {
                    continue;
                }
                if spc.sfx_kon_sources[index][voice] == 21
                    && frame.events.iter().any(|event| {
                        event.sample_offset == sample_offset
                            && matches!(
                                event.kind,
                                AudioEventKind::KeyOnVoice {
                                    voice: target,
                                    source: 21,
                                    ..
                                } if usize::from(target) != voice
                                    && self.rising_warble_long_pattern[usize::from(target)]
                            )
                    })
                {
                    continue;
                }
                frame.events.retain(|event| {
                    !(event.sample_offset == sample_offset
                        && matches!(
                            event.kind,
                            AudioEventKind::NoteOn {
                                voice: event_voice,
                                ..
                            } | AudioEventKind::KeyOnVoice {
                                voice: event_voice,
                                ..
                            } if usize::from(event_voice) == voice
                        ))
                });
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetNoteOrigin {
                        voice: voice as u8,
                        origin: AudioNoteOrigin::Music,
                    },
                );
                push_event_at(
                    frame,
                    sample_offset,
                    receipt_keyon_event(&spc, index, voice),
                );
                self.mark_music_voice_active(voice as u8);
                stats.note_events += 1;
            }
        }
    }

    pub(super) fn reconcile_semantic_sfx_keyoffs(
        &self,
        spc: Option<crate::game_output::SpcSequencerState>,
        frame: &mut AudioEventFrame,
    ) {
        let Some(spc) = spc else {
            return;
        };
        let ambient_reset_owns_keyoffs = spc.spc_out[0] == 0
            && spc.block_count == 0xff
            && frame
                .events
                .iter()
                .any(|event| matches!(event.kind, AudioEventKind::PlaySfx { bank: 0, id: 0x03 }));
        if ambient_reset_owns_keyoffs {
            return;
        }
        for voice in 0..8 {
            // Channel 7 has an independent delayed-keyoff scheduler whose
            // synthetic deadline can conflict with the engine's raw KOF.
            // Allocated voices 0-6 may legitimately receive both music and
            // SFX KOF writes in one frame, so their schedules are left intact.
            let has_sfx_receipt = (0..usize::from(spc.sfx_kof_count.min(8)))
                .any(|index| spc.sfx_kof_masks[index] & (1 << voice) != 0);
            if !has_sfx_receipt {
                continue;
            }
            let mut offsets = (0..usize::from(spc.raw_kof_count.min(32)))
                .filter(|&index| spc.raw_kof_masks[index] & (1 << voice) != 0)
                .map(|index| i32::from(spc.raw_kof_offsets[index]))
                .collect::<Vec<_>>();
            if voice != 7 {
                // Allocated SFX voices can receive KON followed by KOF at the
                // same DSP sample. The receipt passes run KOF before KON, so
                // re-append only these coincident raw KOFs after the semantic
                // key-on to preserve the engine's final write order. Do not
                // broadly adopt raw KOF for voices shared with music.
                offsets.retain(|&offset| {
                    (0..usize::from(spc.sfx_kon_count.min(8))).any(|index| {
                        spc.sfx_kon_masks[index] & (1 << voice) != 0
                            && i32::from(spc.sfx_kon_offsets[index]) == offset
                    })
                });
            }
            if offsets.is_empty() {
                continue;
            }
            if voice != 7 {
                frame.events.retain(|event| {
                    !(offsets.contains(&event.sample_offset)
                        && matches!(
                            event.kind,
                            AudioEventKind::NoteOff { voice: event_voice }
                                if usize::from(event_voice) == voice
                        ))
                });
                for sample_offset in offsets {
                    push_event_at(
                        frame,
                        sample_offset,
                        AudioEventKind::NoteOff { voice: voice as u8 },
                    );
                }
                continue;
            }
            frame.events.retain(|event| {
                !matches!(
                    event.kind,
                    AudioEventKind::NoteOff { voice: event_voice }
                        if usize::from(event_voice) == voice
                            && !offsets.contains(&event.sample_offset)
                )
            });
            for sample_offset in offsets {
                if !frame.events.iter().any(|event| {
                    event.sample_offset == sample_offset
                        && matches!(
                            event.kind,
                            AudioEventKind::NoteOff { voice: event_voice }
                                if usize::from(event_voice) == voice
                        )
                }) {
                    push_event_at(
                        frame,
                        sample_offset,
                        AudioEventKind::NoteOff { voice: voice as u8 },
                    );
                }
            }
        }
        for index in 0..usize::from(spc.sfx_kof_count.min(8)) {
            let offset = i32::from(spc.sfx_kof_offsets[index]);
            let mask = spc.sfx_kof_masks[index];
            for voice in 0..8u8 {
                if mask & (1 << voice) != 0 {
                    mark_frame_note_off_at_as_sfx(frame, voice, offset);
                }
            }
        }
    }

    pub(super) fn schedule_rising_warble_second_activation(
        &mut self,
        voice: u8,
        sample_offset: i32,
        frame: &mut AudioEventFrame,
    ) {
        let Some(clock) = self.previous_sfx_clock else {
            return;
        };
        push_event_at(
            frame,
            sample_offset,
            AudioEventKind::SetPitchWord {
                voice,
                pitch_word: RISING_WARBLE_SECOND_PITCHES[0],
            },
        );
        self.frame_warble_pitch_events.push((
            voice,
            sample_offset,
            RISING_WARBLE_SECOND_PITCHES[0],
        ));
        let positions =
            sfx_overflow_positions_after(clock, sample_offset, RISING_WARBLE_SECOND_PITCHES.len());
        for (&pitch_word, &samples_remaining) in
            RISING_WARBLE_SECOND_PITCHES[1..].iter().zip(&positions)
        {
            if samples_remaining < 534 {
                self.frame_warble_pitch_events
                    .push((voice, samples_remaining as i32, pitch_word));
                push_event_at(
                    frame,
                    samples_remaining as i32,
                    AudioEventKind::SetPitchWord { voice, pitch_word },
                );
            } else {
                self.pending_sfx_pitch_changes[usize::from(voice)].push(PendingSfxPitchChange {
                    // This activation is scheduled before this frame's
                    // pending-change pass. Compensate for that pass so the
                    // absolute APU-clock position is not advanced one frame.
                    samples_remaining: samples_remaining + 534,
                    pitch_word,
                });
            }
        }
        for (&overflow_index, &volume) in [19usize, 27, 35, 43, 51, 59, 67, 75, 83, 91]
            .iter()
            .zip(&[56i8, 50, 44, 37, 31, 25, 18, 12, 6, 3])
        {
            let samples_remaining = positions[overflow_index - 2];
            if samples_remaining < 534 {
                self.frame_warble_volume_events.push((
                    voice,
                    samples_remaining as i32,
                    volume,
                    volume,
                ));
                push_event_at(
                    frame,
                    samples_remaining as i32,
                    AudioEventKind::SetStereoVolume {
                        voice,
                        left: volume,
                        right: volume,
                    },
                );
            } else {
                self.pending_sfx_volume_changes[usize::from(voice)].push(PendingSfxVolumeChange {
                    // See the pitch queue above: the queue is decremented
                    // later in this same native DSP frame.
                    samples_remaining: samples_remaining + 534,
                    left: volume,
                    right: volume,
                });
            }
        }
        self.sfx_keyoff_samples_remaining[usize::from(voice)] =
            positions[RISING_WARBLE_SECOND_PITCHES.len() - 1];
        self.sfx_keyoff_starts_ownership_mask &= !(1 << voice);
    }

    pub(super) fn schedule_port2_id30_automation_from_keyons(&mut self, frame: &mut AudioEventFrame) {
        let Some(clock) = self.previous_sfx_clock else {
            return;
        };
        let activations = frame
            .events
            .iter()
            .filter_map(|event| {
                let voice = match event.kind {
                    AudioEventKind::KeyOnVoice {
                        voice, source: 1, ..
                    }
                    | AudioEventKind::NoteOn {
                        voice,
                        instrument: 1,
                        ..
                    } => voice,
                    _ => return None,
                };
                (self.sfx_voice_program[usize::from(voice)] == 0x011e)
                    .then_some((voice, event.sample_offset))
            })
            .collect::<Vec<_>>();
        for (voice, sample_offset) in activations {
            let voice_index = usize::from(voice);
            let activation = self.sfx_voice_activation_count[voice_index];
            let (pitches, volume_changes): (&[u16], &[(usize, i8)]) = if activation == 0 {
                (&PORT2_ID30_FIRST_PITCHES, &[])
            } else {
                (&PORT2_ID30_SECOND_PITCHES, &PORT2_ID30_SECOND_VOLUMES)
            };
            self.sfx_voice_activation_count[voice_index] = activation.saturating_add(1);
            self.pending_sfx_pitch_changes[voice_index].clear();
            self.pending_sfx_volume_changes[voice_index].clear();
            frame.events.retain(|event| {
                !(event.sample_offset >= sample_offset
                    && matches!(
                        event.kind,
                        AudioEventKind::PitchSlide {
                            voice: event_voice,
                            ..
                        } if event_voice == voice
                    ))
            });
            push_event_at(
                frame,
                sample_offset,
                AudioEventKind::SetPitchWord {
                    voice,
                    pitch_word: pitches[0],
                },
            );
            let positions = sfx_overflow_positions_after(clock, sample_offset, pitches.len() + 1);
            for (&pitch_word, &samples_remaining) in pitches[1..].iter().zip(&positions) {
                if samples_remaining < 534 {
                    push_event_at(
                        frame,
                        samples_remaining as i32,
                        AudioEventKind::SetPitchWord { voice, pitch_word },
                    );
                } else {
                    self.pending_sfx_pitch_changes[voice_index].push(PendingSfxPitchChange {
                        samples_remaining,
                        pitch_word,
                    });
                }
            }
            for &(pitch_index, volume) in volume_changes {
                let samples_remaining = if pitch_index == 0 {
                    sample_offset.max(0) as u32
                } else {
                    positions[pitch_index - 1]
                };
                if samples_remaining < 534 {
                    push_event_at(
                        frame,
                        samples_remaining as i32,
                        AudioEventKind::SetStereoVolume {
                            voice,
                            left: volume,
                            right: volume,
                        },
                    );
                } else {
                    self.pending_sfx_volume_changes[voice_index].push(PendingSfxVolumeChange {
                        samples_remaining,
                        left: volume,
                        right: volume,
                    });
                }
            }
            // The SFX bytecode decrements the note length on the scheduler
            // overflow after the final slide write, then emits KOF on the
            // following overflow.
            self.sfx_keyoff_samples_remaining[voice_index] = positions[pitches.len()];
            self.sfx_keyoff_starts_ownership_mask &= !(1 << voice);
            self.sfx_voice_mask |= 1 << voice;
            self.active_voice_mask |= 1 << voice;
        }
    }

    pub(super) fn reconcile_port23_id36_cluster(
        &mut self,
        frame: &mut AudioEventFrame,
        stats: &mut ModernAudioSequenceStats,
    ) {
        if self.port23_id36_cluster_command {
            let Some(clock) = self.previous_sfx_clock else {
                return;
            };
            self.port23_id36_cluster_active = true;
            let positions = sfx_overflow_positions_after(clock, -1, 107);
            let interrupt_offset = positions[1] as i32;
            frame.events.retain(|event| {
                audio_event_voice(&event.kind).is_none_or(|voice| !(5..=7).contains(&voice))
            });
            for voice in 5..=7u8 {
                push_event_at(
                    frame,
                    interrupt_offset,
                    AudioEventKind::SetNoteOrigin {
                        voice,
                        origin: AudioNoteOrigin::Sfx,
                    },
                );
                push_event_at(frame, interrupt_offset, AudioEventKind::NoteOff { voice });
                self.sfx_voice_mask |= 1 << voice;
                self.active_voice_mask |= 1 << voice;
                stats.note_events += 1;
            }
            self.sfx_voice_program[5] = 0x0224;
            self.sfx_voice_program[6] = 0x0124;
            self.sfx_voice_program[7] = 0x0124;
            self.sfx_keyoff_samples_remaining[4] = positions[23];
            self.sfx_keyoff_starts_ownership_mask |= 1 << 4;
            self.port23_id36_voice7_keyoffs = [positions[50], positions[52]];
            self.port23_id36_voice7_retrigger = positions[55];
            self.port23_id36_voice6_final_keyoff = positions[74];
            self.port23_id36_voice7_late_keyoffs = [positions[77], positions[81], positions[106]];
            self.port23_id36_voice7_late_retrigger = positions[84];
            self.port23_id36_voice6_owned = true;
            self.port23_id36_voice7_owned = true;

            if let Some(mut repeat) = self.semantic_sfx_repeat_steps[7].take() {
                repeat.step.voice = 4;
                if let Some(mut exact) = repeat.exact {
                    exact.voice = 4;
                    repeat.exact = Some(exact);
                }
                self.semantic_sfx_repeat_steps[4] = Some(repeat);
            }
        }
        if !self.port23_id36_cluster_active {
            return;
        }
        let initial_voice7_offset = frame.events.iter().find_map(|event| {
            let is_initial_keyon = matches!(
                event.kind,
                AudioEventKind::KeyOnVoice {
                    voice: 7,
                    source: 16,
                    ..
                } | AudioEventKind::NoteOn {
                    voice: 7,
                    instrument: 16,
                    ..
                }
            );
            if !is_initial_keyon {
                return None;
            }
            frame
                .events
                .iter()
                .any(|pitch| {
                    pitch.sample_offset == event.sample_offset
                        && matches!(
                            pitch.kind,
                            AudioEventKind::SetPitchWord {
                                voice: 7,
                                pitch_word: 1_605,
                            } | AudioEventKind::SetPitchRegisterWord {
                                voice: 7,
                                pitch_word: 1_605,
                            }
                        )
                })
                .then_some(event.sample_offset)
        });
        if let Some(sample_offset) = initial_voice7_offset {
            let corrected_offset = sample_offset + 64;
            for event in &mut frame.events {
                if event.sample_offset == sample_offset && audio_event_voice(&event.kind) == Some(7)
                {
                    event.sample_offset = corrected_offset;
                }
            }
            push_event_at(
                frame,
                corrected_offset,
                AudioEventKind::SetNoteOrigin {
                    voice: 6,
                    origin: AudioNoteOrigin::Sfx,
                },
            );
            push_event_at(
                frame,
                corrected_offset,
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
            push_event_at(
                frame,
                corrected_offset,
                AudioEventKind::SetPitchWord {
                    voice: 6,
                    pitch_word: 801,
                },
            );
            push_event_at(
                frame,
                corrected_offset,
                AudioEventKind::SetStereoVolume {
                    voice: 6,
                    left: 63,
                    right: 63,
                },
            );
            self.sfx_voice_program[6] = 0x0124;
            stats.note_events += 1;
        }
        let delayed_voice = (!self.frame_port23_id36_voice7_retrigger)
            .then(|| {
                frame.events.iter().find_map(|event| {
                    let voice = match event.kind {
                        AudioEventKind::KeyOnVoice {
                            voice, source: 16, ..
                        }
                        | AudioEventKind::NoteOn {
                            voice,
                            instrument: 16,
                            ..
                        } if voice != 4 => voice,
                        _ => return None,
                    };
                    frame
                        .events
                        .iter()
                        .any(|pitch| {
                            pitch.sample_offset == event.sample_offset
                                && matches!(
                                    pitch.kind,
                                    AudioEventKind::SetPitchWord {
                                        voice: pitch_voice,
                                        pitch_word: 3_606,
                                    } | AudioEventKind::SetPitchRegisterWord {
                                        voice: pitch_voice,
                                        pitch_word: 3_606,
                                    } if pitch_voice == voice
                                )
                        })
                        .then_some((voice, event.sample_offset))
                })
            })
            .flatten();
        if let Some((source_voice, sample_offset)) = delayed_voice {
            frame.events.retain(|event| {
                !(event.sample_offset == sample_offset
                    && audio_event_voice(&event.kind) == Some(source_voice))
            });
            push_event_at(
                frame,
                sample_offset,
                AudioEventKind::SetNoteOrigin {
                    voice: 4,
                    origin: AudioNoteOrigin::Sfx,
                },
            );
            push_event_at(
                frame,
                sample_offset,
                AudioEventKind::KeyOnVoice {
                    voice: 4,
                    source: 16,
                    adsr1: 142,
                    adsr2: 224,
                    gain: 184,
                    volume_left: 63,
                    volume_right: 63,
                    // KON preserves the allocated DSP voice's global-rate
                    // phase; resetting it here shifts the attack envelope.
                    rate_counter: u16::MAX,
                },
            );
            push_event_at(
                frame,
                sample_offset,
                AudioEventKind::SetPitchWord {
                    voice: 4,
                    pitch_word: 3_606,
                },
            );
            push_event_at(
                frame,
                sample_offset,
                AudioEventKind::SetStereoVolume {
                    voice: 4,
                    left: 63,
                    right: 63,
                },
            );
            self.sfx_voice_mask &= !(1 << source_voice);
            self.active_voice_mask &= !(1 << source_voice);
            self.sfx_voice_mask |= 1 << 4;
            self.active_voice_mask |= 1 << 4;
            self.sfx_voice_program[4] = 0x0124;
            if let Some(clock) = self.previous_sfx_clock {
                self.sfx_keyoff_samples_remaining[4] =
                    sfx_overflow_positions_after(clock, sample_offset, 22)[21];
                self.sfx_keyoff_starts_ownership_mask &= !(1 << 4);
            }
        }
        if self.frame_port23_id36_voice7_retrigger {
            let incorrect_voices = frame
                .events
                .iter()
                .filter_map(|event| match event.kind {
                    AudioEventKind::KeyOnVoice {
                        voice, source: 16, ..
                    }
                    | AudioEventKind::NoteOn {
                        voice,
                        instrument: 16,
                        ..
                    } if voice != 7 => Some((voice, event.sample_offset)),
                    _ => None,
                })
                .collect::<Vec<_>>();
            frame.events.retain(|event| {
                !incorrect_voices.iter().any(|(voice, offset)| {
                    audio_event_voice(&event.kind) == Some(*voice) && event.sample_offset == *offset
                })
            });
            for (voice, _) in incorrect_voices {
                self.cancel_sfx_schedules(voice);
                self.active_voice_mask &= !(1 << voice);
            }
        }
        for (voice, owned) in [
            (6u8, self.port23_id36_voice6_owned),
            (7u8, self.port23_id36_voice7_owned),
        ] {
            let bit = 1 << voice;
            if owned || self.sfx_release_pending_mask & bit != 0 {
                self.sfx_voice_mask |= bit;
                self.active_voice_mask |= bit;
            } else {
                self.sfx_voice_mask &= !bit;
                self.active_voice_mask &= !bit;
            }
        }
        if !self.port23_id36_voice6_owned
            && !self.port23_id36_voice7_owned
            && self
                .port23_id36_voice7_late_keyoffs
                .iter()
                .all(|timer| *timer == 0)
            && self.port23_id36_voice7_late_retrigger == 0
        {
            self.port23_id36_cluster_active = false;
        }
    }

    pub(super) fn reconcile_port3_id15_command(
        &mut self,
        command: bool,
        frame: &mut AudioEventFrame,
        stats: &mut ModernAudioSequenceStats,
    ) {
        if !command && !self.port3_id15_active {
            return;
        }
        if command {
            let Some(clock) = self.previous_sfx_clock else {
                return;
            };
            let positions = sfx_overflow_positions_after(clock, -1, 165);
            let aux_voice = (self.port3_id15_voices[0] == 1).then_some(6u8);
            let mapped_mask = self
                .port3_id15_voices
                .iter()
                .fold(0u8, |mask, voice| mask | (1 << voice));
            let managed_mask = mapped_mask | aux_voice.map_or(0, |voice| 1 << voice);
            let special_mask = 1 << self.port3_id15_voices[1];
            let chord_mask = mapped_mask & !special_mask;
            let takeover_offset = positions[1] as i32;
            frame.events.retain(|event| {
                audio_event_voice(&event.kind).is_none_or(|voice| {
                    managed_mask & (1 << voice) == 0 || event.sample_offset < takeover_offset
                })
            });
            for voice in self.port3_id15_voices {
                self.cancel_sfx_schedules(voice);
                push_event_at(
                    frame,
                    positions[1] as i32,
                    AudioEventKind::SetNoteOrigin {
                        voice,
                        origin: AudioNoteOrigin::Sfx,
                    },
                );
                push_event_at(
                    frame,
                    positions[1] as i32,
                    AudioEventKind::NoteOff { voice },
                );
                stats.note_events += 1;
            }
            if let Some(voice) = aux_voice {
                self.cancel_sfx_schedules(voice);
                push_event_at(
                    frame,
                    positions[1] as i32,
                    AudioEventKind::SetNoteOrigin {
                        voice,
                        origin: AudioNoteOrigin::Sfx,
                    },
                );
                push_event_at(
                    frame,
                    positions[1] as i32,
                    AudioEventKind::NoteOff { voice },
                );
                stats.note_events += 1;
            }
            self.port3_id15_owned_mask = managed_mask;
            self.port3_id15_active = true;
            self.port3_id15_voice3_volume = 63;
            self.pending_port3_id15_actions.clear();
            let mut actions = vec![
                (4, Port3Id15Action::Chord { index: 0 }),
                (
                    18,
                    Port3Id15Action::KeyOff {
                        mask: chord_mask,
                        release: false,
                    },
                ),
                (20, Port3Id15Action::Chord { index: 1 }),
                (
                    34,
                    Port3Id15Action::KeyOff {
                        mask: chord_mask,
                        release: false,
                    },
                ),
                (36, Port3Id15Action::Chord { index: 2 }),
                (
                    50,
                    Port3Id15Action::KeyOff {
                        mask: mapped_mask,
                        release: false,
                    },
                ),
                (52, Port3Id15Action::Chord { index: 3 }),
                (
                    56,
                    Port3Id15Action::KeyOff {
                        mask: special_mask,
                        release: false,
                    },
                ),
                (
                    58,
                    Port3Id15Action::Voice3Note {
                        pitch_word: 801,
                        volume: -1,
                        rate_counter: 135,
                    },
                ),
                (
                    62,
                    Port3Id15Action::KeyOff {
                        mask: special_mask,
                        release: false,
                    },
                ),
                (
                    64,
                    Port3Id15Action::Voice3Note {
                        pitch_word: 1_071,
                        volume: 12,
                        rate_counter: 199,
                    },
                ),
                (
                    68,
                    Port3Id15Action::KeyOff {
                        mask: special_mask,
                        release: false,
                    },
                ),
                (
                    70,
                    Port3Id15Action::Voice3Note {
                        pitch_word: 801,
                        volume: -1,
                        rate_counter: 135,
                    },
                ),
                (
                    74,
                    Port3Id15Action::KeyOff {
                        mask: special_mask,
                        release: false,
                    },
                ),
                (
                    76,
                    Port3Id15Action::Voice3Note {
                        pitch_word: 1_071,
                        volume: 25,
                        rate_counter: 199,
                    },
                ),
                (
                    80,
                    Port3Id15Action::KeyOff {
                        mask: special_mask,
                        release: false,
                    },
                ),
                (
                    82,
                    Port3Id15Action::Voice3Note {
                        pitch_word: 801,
                        volume: -1,
                        rate_counter: 135,
                    },
                ),
                (
                    86,
                    Port3Id15Action::KeyOff {
                        mask: special_mask,
                        release: false,
                    },
                ),
                (
                    88,
                    Port3Id15Action::Voice3Note {
                        pitch_word: 1_071,
                        volume: 50,
                        rate_counter: 135,
                    },
                ),
                (
                    92,
                    Port3Id15Action::KeyOff {
                        mask: special_mask,
                        release: false,
                    },
                ),
                (
                    94,
                    Port3Id15Action::Voice3Note {
                        pitch_word: 801,
                        volume: -1,
                        rate_counter: 135,
                    },
                ),
                (
                    98,
                    Port3Id15Action::KeyOff {
                        mask: special_mask,
                        release: false,
                    },
                ),
                (
                    100,
                    Port3Id15Action::Voice3Note {
                        pitch_word: 1_071,
                        volume: -1,
                        rate_counter: 135,
                    },
                ),
                (
                    104,
                    Port3Id15Action::KeyOff {
                        mask: special_mask,
                        release: false,
                    },
                ),
                (
                    106,
                    Port3Id15Action::Voice3Note {
                        pitch_word: 801,
                        volume: -1,
                        rate_counter: 199,
                    },
                ),
                (
                    110,
                    Port3Id15Action::KeyOff {
                        mask: special_mask,
                        release: false,
                    },
                ),
                (
                    112,
                    Port3Id15Action::Voice3Note {
                        pitch_word: 1_071,
                        volume: -1,
                        rate_counter: 135,
                    },
                ),
                (
                    116,
                    Port3Id15Action::KeyOff {
                        mask: special_mask,
                        release: false,
                    },
                ),
                (
                    118,
                    Port3Id15Action::Voice3Note {
                        pitch_word: 801,
                        volume: -1,
                        rate_counter: 199,
                    },
                ),
                (
                    146,
                    Port3Id15Action::KeyOff {
                        mask: chord_mask,
                        release: true,
                    },
                ),
                (
                    164,
                    Port3Id15Action::KeyOff {
                        mask: special_mask,
                        release: true,
                    },
                ),
            ];
            if aux_voice.is_some() {
                actions.extend([
                    (
                        4,
                        Port3Id15Action::AuxVoice6Note {
                            pitch_word: 5_412,
                            rate_counter: 199,
                            write_volume: true,
                        },
                    ),
                    (
                        8,
                        Port3Id15Action::KeyOff {
                            mask: 0x40,
                            release: false,
                        },
                    ),
                    (
                        10,
                        Port3Id15Action::AuxVoice6Note {
                            pitch_word: 3_213,
                            rate_counter: 199,
                            write_volume: false,
                        },
                    ),
                    (
                        14,
                        Port3Id15Action::KeyOff {
                            mask: 0x40,
                            release: false,
                        },
                    ),
                    (
                        16,
                        Port3Id15Action::AuxVoice6Note {
                            pitch_word: 3_822,
                            rate_counter: 135,
                            write_volume: false,
                        },
                    ),
                    (
                        20,
                        Port3Id15Action::KeyOff {
                            mask: 0x40,
                            release: false,
                        },
                    ),
                    (
                        22,
                        Port3Id15Action::AuxVoice6Note {
                            pitch_word: 4_545,
                            rate_counter: 199,
                            write_volume: false,
                        },
                    ),
                    (
                        26,
                        Port3Id15Action::KeyOff {
                            mask: 0x40,
                            release: false,
                        },
                    ),
                    (
                        28,
                        Port3Id15Action::AuxVoice6Note {
                            pitch_word: 5_412,
                            rate_counter: 135,
                            write_volume: false,
                        },
                    ),
                    (
                        32,
                        Port3Id15Action::KeyOff {
                            mask: 0x40,
                            release: true,
                        },
                    ),
                ]);
            }
            self.pending_port3_id15_actions
                .extend(actions.into_iter().map(|(overflow_index, action)| {
                    PendingPort3Id15Action {
                        samples_remaining: positions[overflow_index],
                        action,
                    }
                }));
        }
        let managed_mask = self
            .port3_id15_voices
            .iter()
            .fold(0u8, |mask, voice| mask | (1 << voice))
            | u8::from(self.port3_id15_voices[0] == 1) << 6;
        let retained = self.port3_id15_owned_mask | (self.sfx_release_pending_mask & managed_mask);
        self.sfx_voice_mask = (self.sfx_voice_mask & !managed_mask) | retained;
        self.active_voice_mask = (self.active_voice_mask & !managed_mask) | retained;
        if self.port3_id15_owned_mask == 0
            && self.pending_port3_id15_actions.is_empty()
            && self.sfx_release_pending_mask & managed_mask == 0
        {
            self.port3_id15_active = false;
        }
    }

    pub(super) fn reconcile_bank1_id1_command(
        &mut self,
        command: bool,
        frame: &mut AudioEventFrame,
        stats: &mut ModernAudioSequenceStats,
    ) {
        const VOICE: u8 = 7;
        const VOICE_BIT: u8 = 1 << VOICE;
        if command {
            let Some(clock) = self.previous_sfx_clock else {
                return;
            };
            let positions = sfx_overflow_positions_after(clock, -1, 20);
            let first_interrupt = positions[1] as i32;
            frame.events.retain(|event| {
                audio_event_voice(&event.kind) != Some(VOICE)
                    || (event.sample_offset < first_interrupt
                        && matches!(event.kind, AudioEventKind::VoiceParameter { .. }))
            });
            self.cancel_sfx_schedules(VOICE);
            self.pending_bank1_id1_actions.clear();
            self.bank1_id1_active = false;
            let actions = [
                (1, Bank1Id1Action::KeyOff { release: false }),
                (
                    4,
                    Bank1Id1Action::KeyOn {
                        pitch_word: 610,
                        volume: 44,
                    },
                ),
                (5, Bank1Id1Action::Pitch { pitch_word: 462 }),
                (6, Bank1Id1Action::Pitch { pitch_word: 352 }),
                (7, Bank1Id1Action::Pitch { pitch_word: 266 }),
                (
                    8,
                    Bank1Id1Action::KeyOn {
                        pitch_word: 936,
                        volume: 75,
                    },
                ),
                (9, Bank1Id1Action::Pitch { pitch_word: 1_092 }),
                (10, Bank1Id1Action::Pitch { pitch_word: 1_272 }),
                (11, Bank1Id1Action::Pitch { pitch_word: 1_484 }),
                (12, Bank1Id1Action::Pitch { pitch_word: 1_732 }),
                (13, Bank1Id1Action::Pitch { pitch_word: 2_020 }),
                (14, Bank1Id1Action::Pitch { pitch_word: 2_356 }),
                (15, Bank1Id1Action::Pitch { pitch_word: 2_750 }),
                (16, Bank1Id1Action::Pitch { pitch_word: 3_212 }),
                (18, Bank1Id1Action::KeyOff { release: true }),
            ];
            for (overflow_index, action) in actions {
                let samples_remaining = positions[overflow_index];
                if samples_remaining < 534 {
                    self.emit_bank1_id1_action(frame, samples_remaining as i32, action, stats);
                } else {
                    self.pending_bank1_id1_actions.push(PendingBank1Id1Action {
                        samples_remaining,
                        action,
                    });
                }
            }
        }
        if self.bank1_id1_active || self.sfx_release_pending_mask & VOICE_BIT != 0 {
            self.sfx_voice_mask |= VOICE_BIT;
            self.active_voice_mask |= VOICE_BIT;
        }
    }
}
