//! SFX voice ownership, interrupts, keyoffs, and scheduled bank1/bank2/port3 SFX timelines.

use super::*;

impl ModernAudioSequencer {
    pub(super) fn synchronize_sfx_ownership_from_engine(
        &mut self,
        spc: Option<crate::game_output::SpcSequencerState>,
    ) {
        if !self.engine_receipt_mode {
            return;
        }
        let Some(spc) = spc else {
            return;
        };

        let engine_mask = spc.is_chan_on;
        let released_mask = self.sfx_voice_mask & !engine_mask;
        for voice in 0..8 {
            let voice_bit = 1 << voice;
            if released_mask & voice_bit == 0 {
                continue;
            }
            self.voice_frames_remaining[voice] = 0;
            self.pending_voice_steps[voice].clear();
            self.sfx_keyoff_samples_remaining[voice] = 0;
            self.sfx_keyoff_starts_ownership_mask &= !voice_bit;
            self.sfx_ownership_samples_remaining[voice] = 0;
            self.pending_sfx_pitch_changes[voice].clear();
            self.looping_sfx_voices[voice] = None;
            if self.music_voice_mask & voice_bit == 0 {
                self.active_voice_mask &= !voice_bit;
            }
        }
        self.sfx_voice_mask = engine_mask;
        self.active_voice_mask |= engine_mask;
    }

    pub(super) fn mark_music_voice_active(&mut self, voice: u8) {
        if voice < 8 {
            self.music_voice_mask |= 1 << voice;
            self.active_voice_mask |= 1 << voice;
        }
    }

    pub(super) fn mark_music_voice_inactive(&mut self, voice: u8) {
        if voice < 8 {
            let voice = usize::from(voice);
            self.music_voice_mask &= !(1 << voice);
            self.music_keyoff_frames_remaining[voice] = 0;
            if self.voice_frames_remaining[voice] == 0
                && self.pending_voice_steps[voice].is_empty()
                && self.sfx_keyoff_samples_remaining[voice] == 0
                && self.sfx_ownership_samples_remaining[voice] == 0
            {
                self.active_voice_mask &= !(1 << voice);
            }
        }
    }

    pub(super) fn release_music_voices(
        &mut self,
        frame: &mut AudioEventFrame,
        stats: &mut ModernAudioSequenceStats,
    ) {
        let music_voices = self.music_voice_mask;
        for voice in 0..8 {
            if music_voices & (1 << voice) == 0 {
                continue;
            }
            push_event(frame, AudioEventKind::NoteOff { voice });
            self.mark_music_voice_inactive(voice);
            stats.note_events += 1;
        }
    }

    pub(super) fn interrupt_voice(&mut self, voice: u8) {
        if voice < 8 {
            self.sfx_voice_mask &= !(1 << voice);
            self.active_voice_mask &= !(1 << voice);
            self.voice_frames_remaining[usize::from(voice)] = 0;
            self.pending_voice_steps[usize::from(voice)].clear();
            self.sfx_keyoff_samples_remaining[usize::from(voice)] = 0;
            self.sfx_keyoff_starts_ownership_mask &= !(1 << voice);
            self.sfx_ownership_samples_remaining[usize::from(voice)] = 0;
            self.pending_sfx_pitch_changes[usize::from(voice)].clear();
            self.persistent_sfx_pitch_words[usize::from(voice)] = 0;
            self.looping_sfx_voices[usize::from(voice)] = None;
            self.semantic_sfx_pending_steps[usize::from(voice)].clear();
            self.engine_automated_sfx_volume_mask &= !(1 << voice);
        }
    }

    pub(super) fn cancel_sfx_schedules(&mut self, voice: u8) {
        if voice >= 8 {
            return;
        }
        let voice = usize::from(voice);
        self.sfx_voice_mask &= !(1 << voice);
        self.voice_frames_remaining[voice] = 0;
        self.pending_voice_steps[voice].clear();
        self.sfx_keyoff_samples_remaining[voice] = 0;
        self.sfx_keyoff_starts_ownership_mask &= !(1 << voice);
        self.sfx_ownership_samples_remaining[voice] = 0;
        self.sfx_ownership_release_overflows[voice] = 0;
        self.sfx_release_overflows_remaining[voice] = 0;
        self.pending_sfx_pitch_changes[voice].clear();
        self.pending_sfx_volume_changes[voice].clear();
        self.looping_sfx_voices[voice] = None;
        self.semantic_sfx_pending_steps[voice].clear();
        if voice < 6 {
            self.semantic_sfx_repeat_steps[voice] = None;
        }
        self.engine_automated_sfx_volume_mask &= !(1 << voice);
    }

    pub(super) fn extend_voice_lifetime(&mut self, voice: u8, frames: u16) {
        if voice < 8 {
            let remaining = &mut self.voice_frames_remaining[usize::from(voice)];
            *remaining = remaining.saturating_add(frames);
        }
    }

    pub(super) fn advance_voice_lifetimes(
        &mut self,
        frame: &mut AudioEventFrame,
        stats: &mut ModernAudioSequenceStats,
    ) {
        for voice in 0..self.voice_frames_remaining.len() {
            let remaining = &mut self.voice_frames_remaining[voice];
            if *remaining == 0 {
                continue;
            }
            *remaining -= 1;
            if *remaining == 0 {
                if self.pending_voice_steps[voice].is_empty() {
                    if self.sfx_keyoff_samples_remaining[voice] == 0
                        && self.sfx_ownership_samples_remaining[voice] == 0
                        && self.sfx_release_pending_mask & (1 << voice) == 0
                        && self.sfx_release_overflows_remaining[voice] == 0
                    {
                        self.sfx_voice_mask &= !(1 << voice);
                        if self.music_voice_mask & (1 << voice) == 0 {
                            self.active_voice_mask &= !(1 << voice);
                        }
                    }
                } else {
                    let delay = self.pending_voice_steps[voice][0].delay_after_previous;
                    if delay != 0 {
                        self.voice_frames_remaining[voice] = u16::from(delay);
                        self.pending_voice_steps[voice][0].delay_after_previous = 0;
                    } else {
                        let pending = self.pending_voice_steps[voice].remove(0);
                        self.emit_sfx_step(frame, pending, stats);
                        while self.voice_frames_remaining[voice] == 0
                            && !self.pending_voice_steps[voice].is_empty()
                        {
                            let delay = self.pending_voice_steps[voice][0].delay_after_previous;
                            if delay != 0 {
                                self.voice_frames_remaining[voice] = u16::from(delay);
                                self.pending_voice_steps[voice][0].delay_after_previous = 0;
                                break;
                            }
                            let pending = self.pending_voice_steps[voice].remove(0);
                            self.emit_sfx_step(frame, pending, stats);
                        }
                    }
                }
            }
        }
    }

    pub(super) fn advance_sfx_keyoffs(
        &mut self,
        frame: &mut AudioEventFrame,
        stats: &mut ModernAudioSequenceStats,
    ) {
        let sfx_clock = self.previous_sfx_clock;
        for voice in 0..self.sfx_keyoff_samples_remaining.len() {
            let remaining = &mut self.sfx_keyoff_samples_remaining[voice];
            if *remaining == 0 {
                continue;
            }
            *remaining = remaining.saturating_sub(534);
            // Offset 534 is the first sample of the following native DSP
            // frame, not the final sample of the current one.
            if *remaining < 534 {
                let keyoff_offset = *remaining;
                push_event_at(
                    frame,
                    keyoff_offset as i32,
                    AudioEventKind::SetNoteOrigin {
                        voice: voice as u8,
                        origin: AudioNoteOrigin::Sfx,
                    },
                );
                push_event_at(
                    frame,
                    keyoff_offset as i32,
                    AudioEventKind::NoteOff { voice: voice as u8 },
                );
                *remaining = 0;
                let voice_bit = 1 << voice;
                let starts_ownership = self.sfx_keyoff_starts_ownership_mask & voice_bit != 0;
                self.sfx_keyoff_starts_ownership_mask &= !voice_bit;
                if starts_ownership {
                    self.sfx_voice_mask |= voice_bit;
                    self.active_voice_mask |= voice_bit;
                } else if self.sfx_ownership_samples_remaining[voice] == 0
                    && self.pending_voice_steps[voice].is_empty()
                {
                    let overflows = self.sfx_ownership_release_overflows[voice];
                    self.sfx_ownership_release_overflows[voice] = 0;
                    if overflows == 0 {
                        self.sfx_release_pending_mask |= 1 << voice;
                    } else {
                        let elapsed_after_keyoff = sfx_clock.map_or(0, |clock| {
                            sfx_overflow_positions_after(
                                clock,
                                keyoff_offset as i32,
                                usize::from(overflows),
                            )
                            .into_iter()
                            .take_while(|position| *position < 534)
                            .count() as u8
                        });
                        let remaining_overflows = overflows.saturating_sub(elapsed_after_keyoff);
                        if remaining_overflows == 0 {
                            self.sfx_release_pending_mask |= 1 << voice;
                        } else {
                            self.sfx_release_overflows_remaining[voice] = remaining_overflows;
                        }
                    }
                } else {
                    self.sfx_voice_mask |= voice_bit;
                    self.active_voice_mask |= voice_bit;
                }
                if self.sfx_voice_mask & (1 << voice) == 0
                    && self.music_voice_mask & (1 << voice) == 0
                    && self.voice_frames_remaining[voice] == 0
                    && self.pending_voice_steps[voice].is_empty()
                {
                    self.active_voice_mask &= !(1 << voice);
                }
                stats.note_events += 1;
            }
        }
    }

    pub(super) fn advance_rising_warble_retriggers(
        &mut self,
        frame: &mut AudioEventFrame,
        stats: &mut ModernAudioSequenceStats,
    ) {
        for voice in 0..8 {
            let remaining = self.rising_warble_retrigger_samples_remaining[voice];
            if remaining == 0 {
                continue;
            }
            let remaining = remaining.saturating_sub(534);
            self.rising_warble_retrigger_samples_remaining[voice] = remaining;
            if remaining < 534 {
                let sample_offset = remaining as i32;
                self.rising_warble_retrigger_samples_remaining[voice] = 0;
                for displaced_voice in 0..8 {
                    if displaced_voice == voice || !self.rising_warble_long_pattern[displaced_voice]
                    {
                        continue;
                    }
                    self.cancel_sfx_schedules(displaced_voice as u8);
                    self.rising_warble_long_pattern[displaced_voice] = false;
                    self.rising_warble_retrigger_samples_remaining[displaced_voice] = 0;
                    self.secondary_sfx_keyoff_samples_remaining[displaced_voice] = 0;
                    self.sfx_voice_activation_count[displaced_voice] = 0;
                    self.active_voice_mask &= !(1 << displaced_voice);
                }
                self.frame_warble_pitch_events
                    .push((voice as u8, sample_offset, 4_808));
                self.frame_warble_volume_events
                    .push((voice as u8, sample_offset, 63, 63));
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
                    AudioEventKind::SetPitchWord {
                        voice: voice as u8,
                        pitch_word: 4_808,
                    },
                );
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetStereoVolume {
                        voice: voice as u8,
                        left: 63,
                        right: 63,
                    },
                );
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::KeyOnVoice {
                        voice: voice as u8,
                        source: 21,
                        adsr1: 255,
                        adsr2: 224,
                        gain: 184,
                        volume_left: 63,
                        volume_right: 63,
                        rate_counter: 0,
                    },
                );
                self.schedule_rising_warble_second_activation(voice as u8, sample_offset, frame);
                self.sfx_voice_activation_count[voice] = 2;
                self.sfx_voice_program[voice] = 0x011d;
                self.sfx_voice_mask |= 1 << voice;
                self.active_voice_mask |= 1 << voice;
                stats.note_events += 1;
            }
        }
    }

    pub(super) fn advance_secondary_sfx_keyoffs(
        &mut self,
        frame: &mut AudioEventFrame,
        stats: &mut ModernAudioSequenceStats,
    ) {
        for voice in 0..8 {
            let remaining = &mut self.secondary_sfx_keyoff_samples_remaining[voice];
            if *remaining == 0 {
                continue;
            }
            *remaining = remaining.saturating_sub(534);
            if *remaining < 534 {
                let sample_offset = *remaining as i32;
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
                *remaining = 0;
                self.sfx_voice_mask |= 1 << voice;
                self.active_voice_mask |= 1 << voice;
                if self.rising_warble_long_pattern[voice]
                    && self.sfx_voice_activation_count[voice] == 1
                {
                    self.sfx_voice_activation_count[voice] = 3;
                    if let Some(clock) = self.previous_sfx_clock {
                        self.rising_warble_retrigger_samples_remaining[voice] =
                            sfx_overflow_positions_after(clock, sample_offset, 2)[1] + 320;
                    }
                }
                stats.note_events += 1;
            }
        }
    }

    pub(super) fn advance_port23_id36_cluster(
        &mut self,
        frame: &mut AudioEventFrame,
        stats: &mut ModernAudioSequenceStats,
    ) {
        for remaining in &mut self.port23_id36_voice7_keyoffs {
            if *remaining == 0 {
                continue;
            }
            *remaining = remaining.saturating_sub(534);
            if *remaining < 534 {
                let sample_offset = *remaining as i32;
                *remaining = 0;
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetNoteOrigin {
                        voice: 7,
                        origin: AudioNoteOrigin::Sfx,
                    },
                );
                push_event_at(frame, sample_offset, AudioEventKind::NoteOff { voice: 7 });
                stats.note_events += 1;
            }
        }
        if self.port23_id36_voice7_retrigger != 0 {
            self.port23_id36_voice7_retrigger =
                self.port23_id36_voice7_retrigger.saturating_sub(534);
            if self.port23_id36_voice7_retrigger < 534 {
                let sample_offset = self.port23_id36_voice7_retrigger as i32;
                self.port23_id36_voice7_retrigger = 0;
                self.emit_port23_id36_voice7_keyon(frame, sample_offset, stats);
            }
        }
        if self.port23_id36_voice6_final_keyoff != 0 {
            self.port23_id36_voice6_final_keyoff =
                self.port23_id36_voice6_final_keyoff.saturating_sub(534);
            if self.port23_id36_voice6_final_keyoff < 534 {
                let sample_offset = self.port23_id36_voice6_final_keyoff as i32;
                self.port23_id36_voice6_final_keyoff = 0;
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetNoteOrigin {
                        voice: 6,
                        origin: AudioNoteOrigin::Sfx,
                    },
                );
                push_event_at(frame, sample_offset, AudioEventKind::NoteOff { voice: 6 });
                self.port23_id36_voice6_owned = false;
                self.sfx_release_pending_mask |= 1 << 6;
                stats.note_events += 1;
            }
        }
        for index in 0..self.port23_id36_voice7_late_keyoffs.len() {
            let remaining = &mut self.port23_id36_voice7_late_keyoffs[index];
            if *remaining == 0 {
                continue;
            }
            *remaining = remaining.saturating_sub(534);
            if *remaining >= 534 {
                continue;
            }
            let sample_offset = *remaining as i32;
            *remaining = 0;
            push_event_at(
                frame,
                sample_offset,
                AudioEventKind::SetNoteOrigin {
                    voice: 7,
                    origin: AudioNoteOrigin::Sfx,
                },
            );
            push_event_at(frame, sample_offset, AudioEventKind::NoteOff { voice: 7 });
            if index == 1 {
                self.port23_id36_voice7_owned = true;
                self.sfx_voice_mask |= 1 << 7;
                self.active_voice_mask |= 1 << 7;
            } else {
                self.port23_id36_voice7_owned = false;
                self.sfx_release_pending_mask |= 1 << 7;
            }
            stats.note_events += 1;
        }
        if self.port23_id36_voice7_late_retrigger != 0 {
            self.port23_id36_voice7_late_retrigger =
                self.port23_id36_voice7_late_retrigger.saturating_sub(534);
            if self.port23_id36_voice7_late_retrigger < 534 {
                let sample_offset = self.port23_id36_voice7_late_retrigger as i32;
                self.port23_id36_voice7_late_retrigger = 0;
                self.emit_port23_id36_voice7_keyon(frame, sample_offset, stats);
            }
        }
    }

    pub(super) fn emit_port23_id36_voice7_keyon(
        &mut self,
        frame: &mut AudioEventFrame,
        sample_offset: i32,
        stats: &mut ModernAudioSequenceStats,
    ) {
        self.frame_port23_id36_voice7_retrigger = true;
        push_event_at(
            frame,
            sample_offset,
            AudioEventKind::SetNoteOrigin {
                voice: 7,
                origin: AudioNoteOrigin::Sfx,
            },
        );
        push_event_at(
            frame,
            sample_offset,
            AudioEventKind::KeyOnVoice {
                voice: 7,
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
            sample_offset,
            AudioEventKind::SetPitchWord {
                voice: 7,
                pitch_word: 3_606,
            },
        );
        push_event_at(
            frame,
            sample_offset,
            AudioEventKind::SetStereoVolume {
                voice: 7,
                left: 63,
                right: 63,
            },
        );
        self.sfx_voice_mask |= 1 << 7;
        self.active_voice_mask |= 1 << 7;
        self.port23_id36_voice7_owned = true;
        stats.note_events += 1;
    }

    pub(super) fn advance_port3_id15_actions(
        &mut self,
        frame: &mut AudioEventFrame,
        stats: &mut ModernAudioSequenceStats,
    ) {
        let mut ready = Vec::new();
        for action in &mut self.pending_port3_id15_actions {
            action.samples_remaining = action.samples_remaining.saturating_sub(534);
        }
        let mut index = 0;
        while index < self.pending_port3_id15_actions.len() {
            if self.pending_port3_id15_actions[index].samples_remaining < 534 {
                ready.push(self.pending_port3_id15_actions.remove(index));
            } else {
                index += 1;
            }
        }
        for pending in ready {
            let sample_offset = pending.samples_remaining as i32;
            match pending.action {
                Port3Id15Action::KeyOff { mask, release } => {
                    for voice in 0..8u8 {
                        if mask & (1 << voice) == 0 {
                            continue;
                        }
                        push_event_at(
                            frame,
                            sample_offset,
                            AudioEventKind::SetNoteOrigin {
                                voice,
                                origin: AudioNoteOrigin::Sfx,
                            },
                        );
                        push_event_at(frame, sample_offset, AudioEventKind::NoteOff { voice });
                        stats.note_events += 1;
                    }
                    if release {
                        self.port3_id15_owned_mask &= !mask;
                        self.sfx_release_pending_mask |= mask;
                    }
                }
                Port3Id15Action::Chord { index } => {
                    self.emit_port3_id15_chord(frame, sample_offset, index, stats);
                }
                Port3Id15Action::Voice3Note {
                    pitch_word,
                    volume,
                    rate_counter,
                } => {
                    let voice = self.port3_id15_voices[1];
                    let write_volume = volume >= 0;
                    if write_volume {
                        self.port3_id15_voice3_volume = volume;
                    }
                    let volume = self.port3_id15_voice3_volume;
                    push_event_at(
                        frame,
                        sample_offset,
                        AudioEventKind::SetNoteOrigin {
                            voice,
                            origin: AudioNoteOrigin::Sfx,
                        },
                    );
                    push_event_at(
                        frame,
                        sample_offset,
                        AudioEventKind::KeyOnVoice {
                            voice,
                            source: 2,
                            adsr1: 254,
                            adsr2: 106,
                            gain: 127,
                            volume_left: volume,
                            volume_right: volume,
                            rate_counter,
                        },
                    );
                    push_event_at(
                        frame,
                        sample_offset,
                        AudioEventKind::SetPitchWord { voice, pitch_word },
                    );
                    if write_volume {
                        push_event_at(
                            frame,
                            sample_offset,
                            AudioEventKind::SetStereoVolume {
                                voice,
                                left: volume,
                                right: volume,
                            },
                        );
                    }
                    self.port3_id15_owned_mask |= 1 << voice;
                    stats.note_events += 1;
                }
                Port3Id15Action::AuxVoice6Note {
                    pitch_word,
                    rate_counter,
                    write_volume,
                } => {
                    let voice = 6;
                    push_event_at(
                        frame,
                        sample_offset,
                        AudioEventKind::SetNoteOrigin {
                            voice,
                            origin: AudioNoteOrigin::Sfx,
                        },
                    );
                    push_event_at(
                        frame,
                        sample_offset,
                        AudioEventKind::KeyOnVoice {
                            voice,
                            source: 5,
                            adsr1: 254,
                            adsr2: 106,
                            gain: 112,
                            volume_left: 25,
                            volume_right: 25,
                            rate_counter,
                        },
                    );
                    push_event_at(
                        frame,
                        sample_offset,
                        AudioEventKind::SetPitchWord { voice, pitch_word },
                    );
                    if write_volume {
                        push_event_at(
                            frame,
                            sample_offset,
                            AudioEventKind::SetStereoVolume {
                                voice,
                                left: 25,
                                right: 25,
                            },
                        );
                    }
                    self.port3_id15_owned_mask |= 1 << voice;
                    stats.note_events += 1;
                }
            }
        }
    }

    pub(super) fn advance_bank1_id1_actions(
        &mut self,
        frame: &mut AudioEventFrame,
        stats: &mut ModernAudioSequenceStats,
    ) {
        for pending in &mut self.pending_bank1_id1_actions {
            pending.samples_remaining = pending.samples_remaining.saturating_sub(534);
        }
        let mut ready = Vec::new();
        let mut index = 0;
        while index < self.pending_bank1_id1_actions.len() {
            if self.pending_bank1_id1_actions[index].samples_remaining < 534 {
                ready.push(self.pending_bank1_id1_actions.remove(index));
            } else {
                index += 1;
            }
        }
        for pending in ready {
            self.emit_bank1_id1_action(
                frame,
                pending.samples_remaining as i32,
                pending.action,
                stats,
            );
        }
    }

    pub(super) fn emit_bank1_id1_action(
        &mut self,
        frame: &mut AudioEventFrame,
        sample_offset: i32,
        action: Bank1Id1Action,
        stats: &mut ModernAudioSequenceStats,
    ) {
        const VOICE: u8 = 7;
        push_event_at(
            frame,
            sample_offset,
            AudioEventKind::SetNoteOrigin {
                voice: VOICE,
                origin: AudioNoteOrigin::Sfx,
            },
        );
        match action {
            Bank1Id1Action::KeyOff { release } => {
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::NoteOff { voice: VOICE },
                );
                if release {
                    self.bank1_id1_active = false;
                    self.sfx_release_pending_mask |= 1 << VOICE;
                } else {
                    self.bank1_id1_active = true;
                }
                stats.note_events += 1;
            }
            Bank1Id1Action::KeyOn { pitch_word, volume } => {
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetEchoSend {
                        voice: VOICE,
                        enabled: false,
                    },
                );
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::KeyOnVoice {
                        voice: VOICE,
                        source: 1,
                        adsr1: 142,
                        adsr2: 224,
                        gain: 184,
                        volume_left: volume,
                        volume_right: volume,
                        rate_counter: u16::MAX,
                    },
                );
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetPitchWord {
                        voice: VOICE,
                        pitch_word: 802,
                    },
                );
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetPitchWord {
                        voice: VOICE,
                        pitch_word,
                    },
                );
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetStereoVolume {
                        voice: VOICE,
                        left: volume,
                        right: volume,
                    },
                );
                self.bank1_id1_active = true;
                stats.note_events += 1;
            }
            Bank1Id1Action::Pitch { pitch_word } => push_event_at(
                frame,
                sample_offset,
                AudioEventKind::SetPitchWord {
                    voice: VOICE,
                    pitch_word,
                },
            ),
        }
    }

    pub(super) fn advance_bank1_id45_actions(
        &mut self,
        frame: &mut AudioEventFrame,
        stats: &mut ModernAudioSequenceStats,
    ) {
        for pending in &mut self.pending_bank1_id45_actions {
            pending.samples_remaining = pending.samples_remaining.saturating_sub(534);
        }
        let mut ready = Vec::new();
        let mut index = 0;
        while index < self.pending_bank1_id45_actions.len() {
            if self.pending_bank1_id45_actions[index].samples_remaining < 534 {
                ready.push(self.pending_bank1_id45_actions.remove(index));
            } else {
                index += 1;
            }
        }
        for pending in ready {
            self.emit_bank1_id45_action(
                frame,
                pending.samples_remaining as i32,
                pending.action,
                stats,
            );
        }
    }

    pub(super) fn emit_bank1_id45_action(
        &mut self,
        frame: &mut AudioEventFrame,
        sample_offset: i32,
        action: Bank1Id45Action,
        stats: &mut ModernAudioSequenceStats,
    ) {
        let voice = self.bank1_id45_voice;
        let voice_bit = 1 << voice;
        push_event_at(
            frame,
            sample_offset,
            AudioEventKind::SetNoteOrigin {
                voice,
                origin: AudioNoteOrigin::Sfx,
            },
        );
        match action {
            Bank1Id45Action::KeyOff { release } => {
                push_event_at(frame, sample_offset, AudioEventKind::NoteOff { voice });
                if release {
                    self.bank1_id45_active = false;
                    self.sfx_release_pending_mask |= voice_bit;
                } else {
                    self.bank1_id45_active = true;
                }
                stats.note_events += 1;
            }
            Bank1Id45Action::KeyOn => {
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetEchoSend {
                        voice,
                        enabled: false,
                    },
                );
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::KeyOnVoice {
                        voice,
                        source: 15,
                        adsr1: 254,
                        adsr2: 245,
                        gain: 184,
                        volume_left: 31,
                        volume_right: 31,
                        rate_counter: 2,
                    },
                );
                for pitch_word in [4_812, 4_794] {
                    push_event_at(
                        frame,
                        sample_offset,
                        AudioEventKind::SetPitchWord { voice, pitch_word },
                    );
                }
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetStereoVolume {
                        voice,
                        left: 31,
                        right: 31,
                    },
                );
                self.bank1_id45_active = true;
                stats.note_events += 1;
            }
            Bank1Id45Action::Pitch { pitch_word } => push_event_at(
                frame,
                sample_offset,
                AudioEventKind::SetPitchWord { voice, pitch_word },
            ),
            Bank1Id45Action::PitchAndVolume { pitch_word, volume } => {
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetPitchWord { voice, pitch_word },
                );
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetStereoVolume {
                        voice,
                        left: volume,
                        right: volume,
                    },
                );
            }
        }
    }

    pub(super) fn advance_bank1_id95_actions(
        &mut self,
        frame: &mut AudioEventFrame,
        stats: &mut ModernAudioSequenceStats,
    ) {
        for pending in &mut self.pending_bank1_id95_actions {
            pending.samples_remaining = pending.samples_remaining.saturating_sub(534);
        }
        let mut ready = Vec::new();
        let mut index = 0;
        while index < self.pending_bank1_id95_actions.len() {
            if self.pending_bank1_id95_actions[index].samples_remaining < 534 {
                ready.push(self.pending_bank1_id95_actions.remove(index));
            } else {
                index += 1;
            }
        }
        for pending in ready {
            self.emit_bank1_id95_action(
                frame,
                pending.samples_remaining as i32,
                pending.action,
                stats,
            );
        }
    }

    pub(super) fn emit_bank1_id95_action(
        &mut self,
        frame: &mut AudioEventFrame,
        sample_offset: i32,
        action: Bank1Id95Action,
        stats: &mut ModernAudioSequenceStats,
    ) {
        let voice = self.bank1_id95_voice;
        let voice_bit = 1 << voice;
        push_event_at(
            frame,
            sample_offset,
            AudioEventKind::SetNoteOrigin {
                voice,
                origin: AudioNoteOrigin::Sfx,
            },
        );
        match action {
            Bank1Id95Action::KeyOff { release } => {
                push_event_at(frame, sample_offset, AudioEventKind::NoteOff { voice });
                if release {
                    self.bank1_id95_active = false;
                    self.sfx_release_pending_mask |= voice_bit;
                } else {
                    self.bank1_id95_active = true;
                }
                stats.note_events += 1;
            }
            Bank1Id95Action::KeyOn {
                source,
                adsr1,
                adsr2,
                pitch_word,
                left,
                right,
                write_volume,
            } => {
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetEchoSend {
                        voice,
                        enabled: false,
                    },
                );
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::KeyOnVoice {
                        voice,
                        source,
                        adsr1,
                        adsr2,
                        gain: 184,
                        volume_left: left,
                        volume_right: right,
                        rate_counter: u16::MAX,
                    },
                );
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetPitchWord { voice, pitch_word },
                );
                if write_volume {
                    push_event_at(
                        frame,
                        sample_offset,
                        AudioEventKind::SetStereoVolume { voice, left, right },
                    );
                }
                self.bank1_id95_active = true;
                stats.note_events += 1;
            }
        }
    }

    pub(super) fn advance_bank1_id41_actions(
        &mut self,
        frame: &mut AudioEventFrame,
        stats: &mut ModernAudioSequenceStats,
    ) {
        for pending in &mut self.pending_bank1_id41_actions {
            pending.samples_remaining = pending.samples_remaining.saturating_sub(534);
        }
        let mut ready = Vec::new();
        let mut index = 0;
        while index < self.pending_bank1_id41_actions.len() {
            if self.pending_bank1_id41_actions[index].samples_remaining < 534 {
                ready.push(self.pending_bank1_id41_actions.remove(index));
            } else {
                index += 1;
            }
        }
        for pending in ready {
            self.emit_bank1_id41_action(
                frame,
                pending.samples_remaining as i32,
                pending.action,
                stats,
            );
        }
    }

    pub(super) fn emit_bank1_id41_action(
        &mut self,
        frame: &mut AudioEventFrame,
        sample_offset: i32,
        action: Bank1Id41Action,
        stats: &mut ModernAudioSequenceStats,
    ) {
        const VOICE: u8 = 7;
        push_event_at(
            frame,
            sample_offset,
            AudioEventKind::SetNoteOrigin {
                voice: VOICE,
                origin: AudioNoteOrigin::Sfx,
            },
        );
        match action {
            Bank1Id41Action::KeyOff { release } => {
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::NoteOff { voice: VOICE },
                );
                if release {
                    self.bank1_id41_active = false;
                    self.sfx_release_pending_mask |= 1 << VOICE;
                } else {
                    self.bank1_id41_active = true;
                }
                stats.note_events += 1;
            }
            Bank1Id41Action::KeyOn {
                initial_pitch,
                pitch_word,
                volume,
                rate_counter,
            } => {
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetEchoSend {
                        voice: VOICE,
                        enabled: false,
                    },
                );
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::KeyOnVoice {
                        voice: VOICE,
                        source: 1,
                        adsr1: 142,
                        adsr2: 224,
                        gain: 184,
                        volume_left: volume,
                        volume_right: volume,
                        rate_counter,
                    },
                );
                for pitch_word in [initial_pitch, pitch_word] {
                    push_event_at(
                        frame,
                        sample_offset,
                        AudioEventKind::SetPitchWord {
                            voice: VOICE,
                            pitch_word,
                        },
                    );
                }
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetStereoVolume {
                        voice: VOICE,
                        left: volume,
                        right: volume,
                    },
                );
                self.bank1_id41_active = true;
                stats.note_events += 1;
            }
            Bank1Id41Action::Pitch { pitch_word } => push_event_at(
                frame,
                sample_offset,
                AudioEventKind::SetPitchWord {
                    voice: VOICE,
                    pitch_word,
                },
            ),
            Bank1Id41Action::Volume { volume } => push_event_at(
                frame,
                sample_offset,
                AudioEventKind::SetStereoVolume {
                    voice: VOICE,
                    left: volume,
                    right: volume,
                },
            ),
        }
    }

    pub(super) fn advance_bank1_id60_actions(
        &mut self,
        frame: &mut AudioEventFrame,
        stats: &mut ModernAudioSequenceStats,
    ) {
        for pending in &mut self.pending_bank1_id60_actions {
            pending.samples_remaining = pending.samples_remaining.saturating_sub(534);
        }
        let mut ready = Vec::new();
        let mut index = 0;
        while index < self.pending_bank1_id60_actions.len() {
            if self.pending_bank1_id60_actions[index].samples_remaining < 534 {
                ready.push(self.pending_bank1_id60_actions.remove(index));
            } else {
                index += 1;
            }
        }
        for pending in ready {
            self.emit_bank1_id60_action(
                frame,
                pending.samples_remaining as i32,
                pending.action,
                stats,
            );
        }
    }

    pub(super) fn emit_bank1_id60_action(
        &mut self,
        frame: &mut AudioEventFrame,
        sample_offset: i32,
        action: Bank1Id60Action,
        stats: &mut ModernAudioSequenceStats,
    ) {
        const VOICE: u8 = 7;
        push_event_at(
            frame,
            sample_offset,
            AudioEventKind::SetNoteOrigin {
                voice: VOICE,
                origin: AudioNoteOrigin::Sfx,
            },
        );
        match action {
            Bank1Id60Action::KeyOff { release } => {
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::NoteOff { voice: VOICE },
                );
                if release {
                    self.bank1_id60_active = false;
                    self.sfx_release_overflows_remaining[usize::from(VOICE)] = 3;
                } else {
                    self.bank1_id60_active = true;
                }
                stats.note_events += 1;
            }
            Bank1Id60Action::KeyOn {
                pitch_word,
                volume,
                rate_counter,
            } => {
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetEchoSend {
                        voice: VOICE,
                        enabled: false,
                    },
                );
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::KeyOnVoice {
                        voice: VOICE,
                        source: 4,
                        adsr1: 254,
                        adsr2: 106,
                        gain: 127,
                        volume_left: volume,
                        volume_right: volume,
                        rate_counter,
                    },
                );
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetPitchWord {
                        voice: VOICE,
                        pitch_word,
                    },
                );
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetStereoVolume {
                        voice: VOICE,
                        left: volume,
                        right: volume,
                    },
                );
                self.bank1_id60_active = true;
                stats.note_events += 1;
            }
        }
    }

    pub(super) fn advance_bank2_id28_actions(
        &mut self,
        frame: &mut AudioEventFrame,
        stats: &mut ModernAudioSequenceStats,
    ) {
        for pending in &mut self.pending_bank2_id28_actions {
            pending.samples_remaining = pending.samples_remaining.saturating_sub(534);
        }
        let mut ready = Vec::new();
        let mut index = 0;
        while index < self.pending_bank2_id28_actions.len() {
            if self.pending_bank2_id28_actions[index].samples_remaining < 534 {
                ready.push(self.pending_bank2_id28_actions.remove(index));
            } else {
                index += 1;
            }
        }
        for pending in ready {
            self.emit_bank2_id28_action(
                frame,
                pending.samples_remaining as i32,
                pending.action,
                stats,
            );
        }
    }

    pub(super) fn emit_bank2_id28_action(
        &mut self,
        frame: &mut AudioEventFrame,
        sample_offset: i32,
        action: Bank2Id28Action,
        stats: &mut ModernAudioSequenceStats,
    ) {
        const VOICE: u8 = 6;
        push_event_at(
            frame,
            sample_offset,
            AudioEventKind::SetNoteOrigin {
                voice: VOICE,
                origin: AudioNoteOrigin::Sfx,
            },
        );
        match action {
            Bank2Id28Action::KeyOff { release } => {
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::NoteOff { voice: VOICE },
                );
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetEchoSend {
                        voice: VOICE,
                        enabled: false,
                    },
                );
                if release {
                    self.bank2_id28_active = false;
                    self.sfx_release_pending_mask |= 1 << VOICE;
                }
                stats.note_events += 1;
            }
            Bank2Id28Action::KeyOn {
                pitch_word,
                rate_counter,
            } => {
                let initial_pitch = if pitch_word == 2_150 { 2_250 } else { 2_525 };
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::KeyOnVoice {
                        voice: VOICE,
                        source: 7,
                        adsr1: 254,
                        adsr2: 106,
                        gain: 112,
                        volume_left: 79,
                        volume_right: 79,
                        rate_counter,
                    },
                );
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetPitchWord {
                        voice: VOICE,
                        pitch_word: initial_pitch,
                    },
                );
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetPitchWord {
                        voice: VOICE,
                        pitch_word,
                    },
                );
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetStereoVolume {
                        voice: VOICE,
                        left: 79,
                        right: 79,
                    },
                );
                self.bank2_id28_active = true;
                stats.note_events += 1;
            }
            Bank2Id28Action::Pitch { pitch_word } => push_event_at(
                frame,
                sample_offset,
                AudioEventKind::SetPitchWord {
                    voice: VOICE,
                    pitch_word,
                },
            ),
        }
    }

    pub(super) fn advance_bank2_id9_actions(
        &mut self,
        frame: &mut AudioEventFrame,
        stats: &mut ModernAudioSequenceStats,
    ) {
        for pending in &mut self.pending_bank2_id9_actions {
            pending.samples_remaining = pending.samples_remaining.saturating_sub(534);
        }
        let mut ready = Vec::new();
        let mut index = 0;
        while index < self.pending_bank2_id9_actions.len() {
            if self.pending_bank2_id9_actions[index].samples_remaining < 534 {
                ready.push(self.pending_bank2_id9_actions.remove(index));
            } else {
                index += 1;
            }
        }
        for pending in ready {
            self.emit_bank2_id9_action(
                frame,
                pending.samples_remaining as i32,
                pending.action,
                stats,
            );
        }
    }

    pub(super) fn emit_bank2_id9_action(
        &mut self,
        frame: &mut AudioEventFrame,
        sample_offset: i32,
        action: Bank2Id9Action,
        stats: &mut ModernAudioSequenceStats,
    ) {
        let voice = self.bank2_id9_voice;
        let voice_bit = 1 << voice;
        push_event_at(
            frame,
            sample_offset,
            AudioEventKind::SetNoteOrigin {
                voice,
                origin: AudioNoteOrigin::Sfx,
            },
        );
        match action {
            Bank2Id9Action::KeyOff { release } => {
                push_event_at(frame, sample_offset, AudioEventKind::NoteOff { voice });
                if release {
                    self.bank2_id9_active = false;
                    self.sfx_release_pending_mask |= voice_bit;
                } else {
                    self.bank2_id9_active = true;
                }
                stats.note_events += 1;
            }
            Bank2Id9Action::KeyOn {
                initial_pitch,
                pitch_word,
                volume,
            } => {
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetEchoSend {
                        voice,
                        enabled: false,
                    },
                );
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::KeyOnVoice {
                        voice,
                        source: 12,
                        adsr1: 254,
                        adsr2: 224,
                        gain: 184,
                        volume_left: volume,
                        volume_right: volume,
                        // KON does not reset the DSP's global envelope-rate
                        // phase. Preserve the phase carried by the voice.
                        rate_counter: u16::MAX,
                    },
                );
                for pitch_word in [initial_pitch, pitch_word] {
                    push_event_at(
                        frame,
                        sample_offset,
                        AudioEventKind::SetPitchWord { voice, pitch_word },
                    );
                }
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetStereoVolume {
                        voice,
                        left: volume,
                        right: volume,
                    },
                );
                self.bank2_id9_active = true;
                stats.note_events += 1;
            }
            Bank2Id9Action::Pitch { pitch_word } => push_event_at(
                frame,
                sample_offset,
                AudioEventKind::SetPitchWord { voice, pitch_word },
            ),
        }
    }

    pub(super) fn advance_bank2_id14_actions(
        &mut self,
        frame: &mut AudioEventFrame,
        stats: &mut ModernAudioSequenceStats,
    ) {
        for pending in &mut self.pending_bank2_id14_actions {
            pending.samples_remaining = pending.samples_remaining.saturating_sub(534);
        }
        let mut ready = Vec::new();
        let mut index = 0;
        while index < self.pending_bank2_id14_actions.len() {
            if self.pending_bank2_id14_actions[index].samples_remaining < 534 {
                ready.push(self.pending_bank2_id14_actions.remove(index));
            } else {
                index += 1;
            }
        }
        for pending in ready {
            self.emit_bank2_id14_action(
                frame,
                pending.samples_remaining as i32,
                pending.action,
                stats,
            );
        }
    }

    pub(super) fn emit_bank2_id14_action(
        &mut self,
        frame: &mut AudioEventFrame,
        sample_offset: i32,
        action: Bank2Id14Action,
        stats: &mut ModernAudioSequenceStats,
    ) {
        let voice = self.bank2_id14_voice;
        let voice_bit = 1 << voice;
        push_event_at(
            frame,
            sample_offset,
            AudioEventKind::SetNoteOrigin {
                voice,
                origin: AudioNoteOrigin::Sfx,
            },
        );
        match action {
            Bank2Id14Action::KeyOff { release } => {
                if !self.bank2_id14_active && voice == 5 {
                    push_event_at(
                        frame,
                        sample_offset,
                        AudioEventKind::SetEnvelopeRateCounter {
                            voice,
                            rate_counter: 19,
                        },
                    );
                }
                push_event_at(frame, sample_offset, AudioEventKind::NoteOff { voice });
                if release {
                    self.bank2_id14_active = false;
                    self.sfx_release_pending_mask |= voice_bit;
                } else {
                    self.bank2_id14_active = true;
                }
                stats.note_events += 1;
            }
            Bank2Id14Action::KeyOn { pitch_word, volume } => {
                let rate_counter = match (voice, pitch_word) {
                    (5, 3_608) => 19,
                    (5, 1_802) => 71,
                    (5, 4_292) => 135,
                    (7, 1_802) => 69,
                    (7, 4_292) => 71,
                    _ => 0,
                };
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetEchoSend {
                        voice,
                        enabled: false,
                    },
                );
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::KeyOnVoice {
                        voice,
                        source: 20,
                        adsr1: 254,
                        adsr2: 106,
                        gain: 184,
                        volume_left: volume,
                        volume_right: volume,
                        rate_counter,
                    },
                );
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetPitchWord { voice, pitch_word },
                );
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetStereoVolume {
                        voice,
                        left: volume,
                        right: volume,
                    },
                );
                self.bank2_id14_active = true;
                stats.note_events += 1;
            }
        }
    }

    pub(super) fn advance_bank2_id11_actions(
        &mut self,
        frame: &mut AudioEventFrame,
        stats: &mut ModernAudioSequenceStats,
    ) {
        for pending in &mut self.pending_bank2_id11_actions {
            pending.samples_remaining = pending.samples_remaining.saturating_sub(534);
        }
        let mut ready = Vec::new();
        let mut index = 0;
        while index < self.pending_bank2_id11_actions.len() {
            if self.pending_bank2_id11_actions[index].samples_remaining < 534 {
                ready.push(self.pending_bank2_id11_actions.remove(index));
            } else {
                index += 1;
            }
        }
        for pending in ready {
            self.emit_bank2_id11_action(
                frame,
                pending.samples_remaining as i32,
                pending.action,
                stats,
            );
        }
    }

    pub(super) fn emit_bank2_id11_action(
        &mut self,
        frame: &mut AudioEventFrame,
        sample_offset: i32,
        action: Bank2Id11Action,
        stats: &mut ModernAudioSequenceStats,
    ) {
        let voice = self.bank2_id11_voice;
        let voice_bit = 1 << voice;
        push_event_at(
            frame,
            sample_offset,
            AudioEventKind::SetNoteOrigin {
                voice,
                origin: AudioNoteOrigin::Sfx,
            },
        );
        match action {
            Bank2Id11Action::KeyOff { release } => {
                push_event_at(frame, sample_offset, AudioEventKind::NoteOff { voice });
                if release {
                    self.bank2_id11_active = false;
                    self.sfx_release_pending_mask |= voice_bit;
                } else {
                    self.bank2_id11_active = true;
                }
                stats.note_events += 1;
            }
            Bank2Id11Action::KeyOn {
                initial_pitch,
                pitch_word,
                rate_counter,
            } => {
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetEchoSend {
                        voice,
                        // This program does not write EON; inherit the voice's
                        // current music/driver echo routing.
                        enabled: self.music_echo_mask & voice_bit != 0,
                    },
                );
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::KeyOnVoice {
                        voice,
                        source: 11,
                        adsr1: 254,
                        adsr2: 106,
                        gain: 184,
                        volume_left: 63,
                        volume_right: 63,
                        rate_counter,
                    },
                );
                for pitch_word in [initial_pitch, pitch_word] {
                    push_event_at(
                        frame,
                        sample_offset,
                        AudioEventKind::SetPitchWord { voice, pitch_word },
                    );
                }
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetStereoVolume {
                        voice,
                        left: 63,
                        right: 63,
                    },
                );
                self.bank2_id11_active = true;
                stats.note_events += 1;
            }
            Bank2Id11Action::Pitch { pitch_word } => push_event_at(
                frame,
                sample_offset,
                AudioEventKind::SetPitchWord { voice, pitch_word },
            ),
        }
    }

    pub(super) fn emit_port3_id15_chord(
        &mut self,
        frame: &mut AudioEventFrame,
        sample_offset: i32,
        index: u8,
        stats: &mut ModernAudioSequenceStats,
    ) {
        const PITCHES: [[u16; 5]; 4] = [
            [1_350, 900, 2_145, 3_213, 5_412],
            [1_431, 0, 2_271, 3_405, 5_733],
            [1_515, 0, 2_406, 3_606, 6_075],
            [1_605, 1_071, 2_550, 3_822, 6_438],
        ];
        const RATE_COUNTERS: [[u16; 5]; 4] = [
            [167, 0, 295, 295, 0],
            [7, 0, 7, 7, 5],
            [7, 0, 7, 7, 7],
            [7, 133, 7, 7, 7],
        ];
        const SHIFTED_RATE_COUNTERS: [[u16; 5]; 4] = [
            [0, 39, 0, 167, 167],
            [5, 0, 5, 7, 7],
            [7, 0, 7, 7, 7],
            [7, 199, 7, 7, 7],
        ];
        let pitches = PITCHES[usize::from(index)];
        for (slot, voice) in self.port3_id15_voices.into_iter().enumerate() {
            let pitch_word = pitches[slot];
            if pitch_word == 0 {
                continue;
            }
            let is_voice3 = slot == 1;
            let volume = if slot == 4 {
                75
            } else if is_voice3 && index == 3 {
                6
            } else {
                63
            };
            push_event_at(
                frame,
                sample_offset,
                AudioEventKind::SetNoteOrigin {
                    voice,
                    origin: AudioNoteOrigin::Sfx,
                },
            );
            push_event_at(
                frame,
                sample_offset,
                AudioEventKind::KeyOnVoice {
                    voice,
                    source: if is_voice3 { 2 } else { 11 },
                    adsr1: 254,
                    adsr2: 106,
                    gain: if is_voice3 { 127 } else { 184 },
                    volume_left: volume,
                    volume_right: volume,
                    rate_counter: if self.port3_id15_voices[0] == 1 {
                        SHIFTED_RATE_COUNTERS[usize::from(index)][slot]
                    } else {
                        RATE_COUNTERS[usize::from(index)][slot]
                    },
                },
            );
            push_event_at(
                frame,
                sample_offset,
                AudioEventKind::SetPitchWord { voice, pitch_word },
            );
            if index == 0 || (is_voice3 && index == 3) {
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetStereoVolume {
                        voice,
                        left: volume,
                        right: volume,
                    },
                );
            }
            if is_voice3 {
                self.port3_id15_voice3_volume = volume;
            }
            self.port3_id15_owned_mask |= 1 << voice;
            stats.note_events += 1;
        }
    }

    pub(super) fn advance_sfx_ownership(
        &mut self,
        frame: &mut AudioEventFrame,
        stats: &mut ModernAudioSequenceStats,
    ) {
        for voice in 0..self.sfx_ownership_samples_remaining.len() {
            let remaining = &mut self.sfx_ownership_samples_remaining[voice];
            if *remaining == 0 {
                continue;
            }
            *remaining = remaining.saturating_sub(534);
            if *remaining < 534 {
                push_event_at(
                    frame,
                    *remaining as i32,
                    AudioEventKind::NoteOff { voice: voice as u8 },
                );
                *remaining = 0;
                self.sfx_release_pending_mask |= 1 << voice;
                stats.note_events += 1;
            }
        }
    }

    pub(super) fn release_finished_sfx_ownership(&mut self) {
        let finished = std::mem::take(&mut self.sfx_release_pending_mask);
        self.sfx_voice_mask &= !finished;
        for voice in 0..8 {
            if finished & (1 << voice) != 0 && self.music_voice_mask & (1 << voice) == 0 {
                self.active_voice_mask &= !(1 << voice);
            }
        }
    }

    pub(super) fn advance_sfx_release_overflows(&mut self) {
        let elapsed = sfx_overflow_count_in_frame(self.dsp_timer_cycles, self.sfx_timer_accum);
        for voice in 0..self.sfx_release_overflows_remaining.len() {
            let remaining = &mut self.sfx_release_overflows_remaining[voice];
            if *remaining == 0 {
                continue;
            }
            *remaining = remaining.saturating_sub(elapsed);
            if *remaining == 0 {
                let voice_bit = 1 << voice;
                self.sfx_voice_mask &= !voice_bit;
                if self.music_voice_mask & voice_bit == 0 {
                    self.active_voice_mask &= !voice_bit;
                }
            }
        }
    }
}
