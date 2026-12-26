//! Bank1/bank2 SFX command reconciliation and individual SFX step emission.

use super::*;

impl ModernAudioSequencer {
    pub(super) fn reconcile_bank1_id45_command(
        &mut self,
        command: bool,
        frame: &mut AudioEventFrame,
        stats: &mut ModernAudioSequenceStats,
    ) {
        if command {
            let Some(clock) = self.previous_sfx_clock else {
                return;
            };
            let voice = self.bank1_id45_voice;
            let positions = sfx_overflow_positions_after(clock, -1, 35);
            let cutoff = positions[1] as i32;
            let synthetic_notes = frame
                .events
                .iter()
                .filter_map(|event| {
                    matches!(event.kind, AudioEventKind::NoteOn { instrument: 15, .. })
                        .then(|| {
                            audio_event_voice(&event.kind).map(|voice| (voice, event.sample_offset))
                        })
                        .flatten()
                })
                .collect::<Vec<_>>();
            frame.events.retain(|event| {
                let synthetic = synthetic_notes.iter().any(|&(synthetic_voice, offset)| {
                    audio_event_voice(&event.kind) == Some(synthetic_voice)
                        && event.sample_offset == offset
                });
                !synthetic
                    && (audio_event_voice(&event.kind) != Some(voice)
                        || event.sample_offset <= cutoff)
            });
            for (synthetic_voice, _) in synthetic_notes {
                if synthetic_voice != voice {
                    self.cancel_sfx_schedules(synthetic_voice);
                    self.sfx_voice_mask &= !(1 << synthetic_voice);
                    self.active_voice_mask &= !(1 << synthetic_voice);
                }
            }
            self.cancel_sfx_schedules(voice);
            self.pending_bank1_id45_actions.clear();
            self.bank1_id45_active = false;
            let mut actions = vec![
                (1, Bank1Id45Action::KeyOff { release: false }),
                (4, Bank1Id45Action::KeyOn),
            ];
            actions.extend(
                [
                    4_782, 4_764, 4_746, 4_728, 4_710, 4_692, 4_680, 4_662, 4_644, 4_626, 4_608,
                    4_590, 4_578, 4_560, 4_542,
                ]
                .into_iter()
                .enumerate()
                .map(|(index, pitch_word)| (index + 5, Bank1Id45Action::Pitch { pitch_word })),
            );
            actions.push((
                20,
                Bank1Id45Action::PitchAndVolume {
                    pitch_word: 4_560,
                    volume: 37,
                },
            ));
            actions.extend(
                [
                    4_578, 4_602, 4_620, 4_638, 4_656, 4_674, 4_692, 4_716, 4_734, 4_752, 4_770,
                    4_788, 4_812,
                ]
                .into_iter()
                .enumerate()
                .map(|(index, pitch_word)| (index + 21, Bank1Id45Action::Pitch { pitch_word })),
            );
            actions.push((34, Bank1Id45Action::KeyOff { release: true }));
            for (overflow_index, action) in actions {
                let samples_remaining = positions[overflow_index];
                if samples_remaining < 534 {
                    self.emit_bank1_id45_action(frame, samples_remaining as i32, action, stats);
                } else {
                    self.pending_bank1_id45_actions
                        .push(PendingBank1Id45Action {
                            samples_remaining,
                            action,
                        });
                }
            }
        }
        let voice_bit = 1 << self.bank1_id45_voice;
        if self.bank1_id45_active || self.sfx_release_pending_mask & voice_bit != 0 {
            self.sfx_voice_mask |= voice_bit;
            self.active_voice_mask |= voice_bit;
        }
    }

    pub(super) fn reconcile_bank1_id95_command(
        &mut self,
        command: bool,
        frame: &mut AudioEventFrame,
        stats: &mut ModernAudioSequenceStats,
    ) {
        if command {
            let Some(clock) = self.previous_sfx_clock else {
                return;
            };
            let voice = self.bank1_id95_voice;
            let positions = sfx_overflow_positions_after(clock, -1, 55);
            frame
                .events
                .retain(|event| audio_event_voice(&event.kind) != Some(voice));
            self.cancel_sfx_schedules(voice);
            self.pending_bank1_id95_actions.clear();
            self.bank1_id95_active = false;

            let mut actions = vec![(1, Bank1Id95Action::KeyOff { release: false })];
            let notes = [
                (4, 20, 254, 106, 1_802, 5, 47, true),
                (12, 20, 254, 106, 1_202, 5, 47, false),
                (20, 1, 142, 224, 2_404, 9, 85, true),
                (24, 1, 142, 224, 1_802, 9, 85, false),
                (28, 1, 142, 224, 1_430, 9, 85, false),
                (32, 1, 142, 224, 1_604, 7, 66, true),
                (36, 1, 142, 224, 900, 7, 66, false),
                (40, 1, 142, 224, 1_070, 7, 66, false),
                (44, 1, 142, 224, 1_010, 3, 28, true),
                (48, 1, 142, 224, 674, 3, 28, false),
                (52, 1, 142, 224, 600, 3, 28, false),
            ];
            for (index, source, adsr1, adsr2, pitch_word, left, right, write_volume) in notes {
                actions.push((
                    index,
                    Bank1Id95Action::KeyOn {
                        source,
                        adsr1,
                        adsr2,
                        pitch_word,
                        left,
                        right,
                        write_volume,
                    },
                ));
            }
            for index in [10usize, 18, 22, 26, 30, 34, 38, 42, 46, 50] {
                actions.push((index, Bank1Id95Action::KeyOff { release: false }));
            }
            actions.push((54, Bank1Id95Action::KeyOff { release: true }));
            actions.sort_by_key(|(index, _)| *index);
            for (overflow_index, action) in actions {
                let samples_remaining = positions[overflow_index];
                if samples_remaining < 534 {
                    self.emit_bank1_id95_action(frame, samples_remaining as i32, action, stats);
                } else {
                    self.pending_bank1_id95_actions
                        .push(PendingBank1Id95Action {
                            samples_remaining,
                            action,
                        });
                }
            }
        }
        let voice_bit = 1 << self.bank1_id95_voice;
        if self.bank1_id95_active || self.sfx_release_pending_mask & voice_bit != 0 {
            self.sfx_voice_mask |= voice_bit;
            self.active_voice_mask |= voice_bit;
        }
    }

    pub(super) fn reconcile_bank1_id41_command(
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
            let positions = sfx_overflow_positions_after(clock, -1, 43);
            frame
                .events
                .retain(|event| audio_event_voice(&event.kind) != Some(VOICE));
            self.cancel_sfx_schedules(VOICE);
            self.pending_bank1_id41_actions.clear();
            self.bank1_id41_active = false;
            let mut actions = vec![
                (1, Bank1Id41Action::KeyOff { release: false }),
                (
                    4,
                    Bank1Id41Action::KeyOn {
                        initial_pitch: 3_212,
                        pitch_word: 3_104,
                        volume: 37,
                        rate_counter: 71,
                    },
                ),
                (5, Bank1Id41Action::Pitch { pitch_word: 2_996 }),
                (6, Bank1Id41Action::Pitch { pitch_word: 2_894 }),
                (7, Bank1Id41Action::Pitch { pitch_word: 2_796 }),
                (8, Bank1Id41Action::Pitch { pitch_word: 2_700 }),
                (10, Bank1Id41Action::KeyOff { release: false }),
                (
                    12,
                    Bank1Id41Action::KeyOn {
                        initial_pitch: 2_860,
                        pitch_word: 2_902,
                        volume: 12,
                        rate_counter: 0,
                    },
                ),
            ];
            actions.extend(
                [
                    2_944, 2_988, 3_030, 3_076, 3_120, 3_166, 3_212, 3_098, 2_988, 2_880, 2_780,
                    2_680, 2_586, 2_494, 2_404, 2_494, 2_586, 2_680, 2_780, 2_880, 2_988, 3_098,
                    3_212, 3_404, 3_608, 3_822, 4_050, 4_292,
                ]
                .into_iter()
                .enumerate()
                .map(|(index, pitch_word)| (13 + index, Bank1Id41Action::Pitch { pitch_word })),
            );
            actions.extend([
                (20, Bank1Id41Action::Volume { volume: 34 }),
                (28, Bank1Id41Action::Volume { volume: 6 }),
                (36, Bank1Id41Action::Volume { volume: 22 }),
                (42, Bank1Id41Action::KeyOff { release: true }),
            ]);
            for (overflow_index, action) in actions {
                let samples_remaining = positions[overflow_index];
                if samples_remaining < 534 {
                    self.emit_bank1_id41_action(frame, samples_remaining as i32, action, stats);
                } else {
                    self.pending_bank1_id41_actions
                        .push(PendingBank1Id41Action {
                            samples_remaining,
                            action,
                        });
                }
            }
        }
        if self.bank1_id41_active || self.sfx_release_pending_mask & VOICE_BIT != 0 {
            self.sfx_voice_mask |= VOICE_BIT;
            self.active_voice_mask |= VOICE_BIT;
        }
    }

    pub(super) fn reconcile_bank1_id60_command(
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
            frame
                .events
                .retain(|event| audio_event_voice(&event.kind) != Some(VOICE));
            self.cancel_sfx_schedules(VOICE);
            self.pending_bank1_id60_actions.clear();
            self.bank1_id60_active = false;
            let positions = sfx_overflow_positions_after(clock, -1, 57);
            let actions = [
                (1, Bank1Id60Action::KeyOff { release: false }),
                (
                    4,
                    Bank1Id60Action::KeyOn {
                        pitch_word: 1_350,
                        volume: 69,
                        rate_counter: 0,
                    },
                ),
                (14, Bank1Id60Action::KeyOff { release: false }),
                (
                    16,
                    Bank1Id60Action::KeyOn {
                        pitch_word: 801,
                        volume: 0,
                        rate_counter: 69,
                    },
                ),
                (20, Bank1Id60Action::KeyOff { release: false }),
                (
                    22,
                    Bank1Id60Action::KeyOn {
                        pitch_word: 1_350,
                        volume: 69,
                        rate_counter: 135,
                    },
                ),
                (56, Bank1Id60Action::KeyOff { release: true }),
            ];
            for (overflow_index, action) in actions {
                let samples_remaining = positions[overflow_index];
                if samples_remaining < 534 {
                    self.emit_bank1_id60_action(frame, samples_remaining as i32, action, stats);
                } else {
                    self.pending_bank1_id60_actions
                        .push(PendingBank1Id60Action {
                            samples_remaining,
                            action,
                        });
                }
            }
        }
        if self.bank1_id60_active || self.sfx_release_pending_mask & VOICE_BIT != 0 {
            self.sfx_voice_mask |= VOICE_BIT;
            self.active_voice_mask |= VOICE_BIT;
        }
    }

    pub(super) fn reconcile_bank2_id28_command(
        &mut self,
        command: bool,
        frame: &mut AudioEventFrame,
        stats: &mut ModernAudioSequenceStats,
    ) {
        const VOICE: u8 = 6;
        const VOICE_BIT: u8 = 1 << VOICE;
        if command {
            let Some(clock) = self.previous_sfx_clock else {
                return;
            };
            let positions = sfx_overflow_positions_after(clock, -1, 26);
            frame
                .events
                .retain(|event| audio_event_voice(&event.kind) != Some(VOICE));
            self.cancel_sfx_schedules(VOICE);
            self.pending_bank2_id28_actions.clear();
            self.bank2_id28_active = true;
            let actions = [
                (1, Bank2Id28Action::KeyOff { release: false }),
                (
                    4,
                    Bank2Id28Action::KeyOn {
                        pitch_word: 2_150,
                        rate_counter: 135,
                    },
                ),
                (5, Bank2Id28Action::Pitch { pitch_word: 2_055 }),
                (6, Bank2Id28Action::Pitch { pitch_word: 1_960 }),
                (7, Bank2Id28Action::Pitch { pitch_word: 1_870 }),
                (8, Bank2Id28Action::Pitch { pitch_word: 1_785 }),
                (9, Bank2Id28Action::KeyOff { release: false }),
                (
                    11,
                    Bank2Id28Action::KeyOn {
                        pitch_word: 2_835,
                        rate_counter: 199,
                    },
                ),
                (12, Bank2Id28Action::Pitch { pitch_word: 3_185 }),
                (13, Bank2Id28Action::Pitch { pitch_word: 3_575 }),
                (14, Bank2Id28Action::Pitch { pitch_word: 4_010 }),
                (15, Bank2Id28Action::Pitch { pitch_word: 4_505 }),
                (16, Bank2Id28Action::Pitch { pitch_word: 5_055 }),
                (17, Bank2Id28Action::KeyOff { release: false }),
                (19, Bank2Id28Action::Pitch { pitch_word: 4_635 }),
                (20, Bank2Id28Action::Pitch { pitch_word: 4_250 }),
                (21, Bank2Id28Action::Pitch { pitch_word: 3_900 }),
                (22, Bank2Id28Action::Pitch { pitch_word: 3_575 }),
                (24, Bank2Id28Action::KeyOff { release: true }),
            ];
            for (overflow_index, action) in actions {
                let samples_remaining = positions[overflow_index];
                if samples_remaining < 534 {
                    self.emit_bank2_id28_action(frame, samples_remaining as i32, action, stats);
                } else {
                    self.pending_bank2_id28_actions
                        .push(PendingBank2Id28Action {
                            samples_remaining,
                            action,
                        });
                }
            }
        }
        if self.bank2_id28_active || self.sfx_release_pending_mask & VOICE_BIT != 0 {
            self.sfx_voice_mask |= VOICE_BIT;
            self.active_voice_mask |= VOICE_BIT;
        }
    }

    pub(super) fn reconcile_bank2_id9_command(
        &mut self,
        command: bool,
        frame: &mut AudioEventFrame,
        stats: &mut ModernAudioSequenceStats,
    ) {
        if command {
            let Some(clock) = self.previous_sfx_clock else {
                return;
            };
            let allocated_voice = frame
                .events
                .iter()
                .find_map(|event| match event.kind {
                    AudioEventKind::NoteOn {
                        voice,
                        instrument: 12,
                        ..
                    }
                    | AudioEventKind::KeyOnVoice {
                        voice, source: 12, ..
                    } => Some(voice),
                    _ => None,
                })
                .or_else(|| {
                    frame.events.iter().find_map(|event| match event.kind {
                        AudioEventKind::NoteOff { voice } => Some(voice),
                        _ => None,
                    })
                });
            let Some(voice) = allocated_voice else {
                return;
            };
            self.bank2_id9_voice = voice;
            let positions = sfx_overflow_positions_after(clock, -1, 51);
            let takeover_offset = positions[1] as i32;
            frame.events.retain(|event| {
                audio_event_voice(&event.kind) != Some(voice)
                    || (event.sample_offset < takeover_offset
                        && matches!(event.kind, AudioEventKind::VoiceParameter { .. }))
            });
            self.cancel_sfx_schedules(voice);
            self.pending_bank2_id9_actions.clear();
            self.bank2_id9_active = false;
            let mut actions = vec![
                (1, Bank2Id9Action::KeyOff { release: false }),
                (
                    4,
                    Bank2Id9Action::KeyOn {
                        initial_pitch: 2_022,
                        pitch_word: 1_894,
                        volume: 50,
                    },
                ),
            ];
            actions.extend(
                [
                    1_776, 1_664, 1_560, 1_460, 1_370, 1_282, 1_202, 1_102, 1_010, 926, 850, 780,
                    714, 656, 600, 632, 664, 700, 736, 774, 814, 856, 900, 968, 1_040, 1_118,
                    1_202, 1_292, 1_390, 1_492, 1_604, 1_274, 1_010, 802, 636, 504,
                ]
                .into_iter()
                .enumerate()
                .map(|(index, pitch_word)| (5 + index, Bank2Id9Action::Pitch { pitch_word })),
            );
            actions.extend([
                (42, Bank2Id9Action::KeyOff { release: false }),
                (
                    44,
                    Bank2Id9Action::KeyOn {
                        initial_pitch: 714,
                        pitch_word: 874,
                        volume: 44,
                    },
                ),
                (45, Bank2Id9Action::Pitch { pitch_word: 1_070 }),
                (46, Bank2Id9Action::Pitch { pitch_word: 1_312 }),
                (47, Bank2Id9Action::Pitch { pitch_word: 1_604 }),
                (48, Bank2Id9Action::Pitch { pitch_word: 1_964 }),
                (49, Bank2Id9Action::Pitch { pitch_word: 2_404 }),
                (50, Bank2Id9Action::KeyOff { release: true }),
            ]);
            for (overflow_index, action) in actions {
                let samples_remaining = positions[overflow_index];
                if samples_remaining < 534 {
                    self.emit_bank2_id9_action(frame, samples_remaining as i32, action, stats);
                } else {
                    self.pending_bank2_id9_actions.push(PendingBank2Id9Action {
                        samples_remaining,
                        action,
                    });
                }
            }
        }
        let voice_bit = 1 << self.bank2_id9_voice;
        if self.bank2_id9_active || self.sfx_release_pending_mask & voice_bit != 0 {
            self.sfx_voice_mask |= voice_bit;
            self.active_voice_mask |= voice_bit;
        }
    }

    pub(super) fn reconcile_bank2_id14_command(
        &mut self,
        command: bool,
        frame: &mut AudioEventFrame,
        stats: &mut ModernAudioSequenceStats,
    ) {
        if command {
            let Some(clock) = self.previous_sfx_clock else {
                return;
            };
            let allocated_voice = frame
                .events
                .iter()
                .find_map(|event| match event.kind {
                    AudioEventKind::NoteOn {
                        voice,
                        instrument: 20,
                        ..
                    }
                    | AudioEventKind::KeyOnVoice {
                        voice, source: 20, ..
                    } => Some(voice),
                    _ => None,
                })
                .or_else(|| {
                    frame.events.iter().find_map(|event| match event.kind {
                        AudioEventKind::NoteOff { voice } => Some(voice),
                        _ => None,
                    })
                });
            let Some(voice) = allocated_voice else {
                return;
            };
            self.bank2_id14_voice = voice;
            frame
                .events
                .retain(|event| audio_event_voice(&event.kind) != Some(voice));
            self.cancel_sfx_schedules(voice);
            self.pending_bank2_id14_actions.clear();
            self.bank2_id14_active = false;
            let positions = sfx_overflow_positions_after(clock, -1, 15);
            let actions = [
                (1, Bank2Id14Action::KeyOff { release: false }),
                (
                    4,
                    Bank2Id14Action::KeyOn {
                        pitch_word: 3_608,
                        volume: 50,
                    },
                ),
                (6, Bank2Id14Action::KeyOff { release: false }),
                (
                    8,
                    Bank2Id14Action::KeyOn {
                        pitch_word: 1_802,
                        volume: 6,
                    },
                ),
                (10, Bank2Id14Action::KeyOff { release: false }),
                (
                    12,
                    Bank2Id14Action::KeyOn {
                        pitch_word: 4_292,
                        volume: 56,
                    },
                ),
                (14, Bank2Id14Action::KeyOff { release: true }),
            ];
            for (overflow_index, action) in actions {
                let samples_remaining = positions[overflow_index];
                if samples_remaining < 534 {
                    self.emit_bank2_id14_action(frame, samples_remaining as i32, action, stats);
                } else {
                    self.pending_bank2_id14_actions
                        .push(PendingBank2Id14Action {
                            samples_remaining,
                            action,
                        });
                }
            }
        }
        let voice_bit = 1 << self.bank2_id14_voice;
        if self.bank2_id14_active || self.sfx_release_pending_mask & voice_bit != 0 {
            self.sfx_voice_mask |= voice_bit;
            self.active_voice_mask |= voice_bit;
        }
    }

    pub(super) fn reconcile_bank2_id11_command(
        &mut self,
        command: bool,
        frame: &mut AudioEventFrame,
        stats: &mut ModernAudioSequenceStats,
    ) {
        if command {
            let Some(clock) = self.previous_sfx_clock else {
                return;
            };
            let voice = self.bank2_id11_voice;
            frame
                .events
                .retain(|event| audio_event_voice(&event.kind) != Some(voice));
            self.cancel_sfx_schedules(voice);
            self.pending_bank2_id11_actions.clear();
            self.bank2_id11_active = false;
            let positions = sfx_overflow_positions_after(clock, -1, 19);
            let actions = [
                (1, Bank2Id11Action::KeyOff { release: false }),
                (
                    4,
                    Bank2Id11Action::KeyOn {
                        initial_pitch: 2_703,
                        pitch_word: 2_835,
                        rate_counter: 0,
                    },
                ),
                (5, Bank2Id11Action::Pitch { pitch_word: 2_976 }),
                (6, Bank2Id11Action::Pitch { pitch_word: 3_123 }),
                (7, Bank2Id11Action::Pitch { pitch_word: 3_276 }),
                (8, Bank2Id11Action::Pitch { pitch_word: 3_435 }),
                (9, Bank2Id11Action::Pitch { pitch_word: 3_606 }),
                (10, Bank2Id11Action::KeyOff { release: false }),
                (
                    12,
                    Bank2Id11Action::KeyOn {
                        initial_pitch: 3_213,
                        pitch_word: 3_858,
                        rate_counter: 197,
                    },
                ),
                (13, Bank2Id11Action::Pitch { pitch_word: 4_635 }),
                (14, Bank2Id11Action::Pitch { pitch_word: 5_568 }),
                (15, Bank2Id11Action::Pitch { pitch_word: 6_690 }),
                (16, Bank2Id11Action::Pitch { pitch_word: 8_037 }),
                (17, Bank2Id11Action::Pitch { pitch_word: 9_666 }),
                (18, Bank2Id11Action::KeyOff { release: true }),
            ];
            for (overflow_index, action) in actions {
                let samples_remaining = positions[overflow_index];
                if samples_remaining < 534 {
                    self.emit_bank2_id11_action(frame, samples_remaining as i32, action, stats);
                } else {
                    self.pending_bank2_id11_actions
                        .push(PendingBank2Id11Action {
                            samples_remaining,
                            action,
                        });
                }
            }
        }
        let voice_bit = 1 << self.bank2_id11_voice;
        if self.bank2_id11_active || self.sfx_release_pending_mask & voice_bit != 0 {
            self.sfx_voice_mask |= voice_bit;
            self.active_voice_mask |= voice_bit;
        }
    }

    pub(super) fn emit_sfx_step(
        &mut self,
        frame: &mut AudioEventFrame,
        pending: PendingSfxStep,
        stats: &mut ModernAudioSequenceStats,
    ) {
        let sample_offset = self.sfx_sample_offset(pending.exact);
        self.emit_sfx_step_at(frame, pending, sample_offset, stats);
    }

    pub(super) fn emit_sfx_step_at(
        &mut self,
        frame: &mut AudioEventFrame,
        mut pending: PendingSfxStep,
        sample_offset: i32,
        stats: &mut ModernAudioSequenceStats,
    ) {
        let step = pending.step;
        let is_rising_warble = pending.exact.is_some_and(|exact| {
            exact.bank == 1
                && exact.id == 0x1d
                && exact.variant_hash == 0xf31c8f91
                && exact.step == 0
        });
        let activation_index = self.sfx_voice_activation_count[usize::from(step.voice)];
        if is_rising_warble {
            if let Some(clock) = self.previous_sfx_clock {
                if activation_index == 0 && self.rising_warble_long_pattern[usize::from(step.voice)]
                {
                    self.secondary_sfx_keyoff_samples_remaining[usize::from(step.voice)] =
                        sfx_overflow_positions_after(clock, sample_offset, 58)[57];
                } else if activation_index == 1 {
                    let final_keyoff = sfx_overflow_positions_after(clock, sample_offset, 96)[95];
                    if let Some(exact) = pending.exact.as_mut() {
                        exact.duration_samples =
                            final_keyoff.saturating_sub(sample_offset.max(0) as u32);
                    }
                }
            }
            self.sfx_voice_activation_count[usize::from(step.voice)] =
                activation_index.saturating_add(1);
        }
        push_event_at(
            frame,
            sample_offset,
            AudioEventKind::SetNoteOrigin {
                voice: step.voice,
                origin: AudioNoteOrigin::Sfx,
            },
        );
        push_event_at(
            frame,
            sample_offset,
            AudioEventKind::SetNoise {
                voice: step.voice,
                enabled: matches!(step.waveform, ModernSfxWaveform::Noise),
            },
        );
        push_event_at(
            frame,
            sample_offset,
            AudioEventKind::SetPan {
                voice: step.voice,
                pan: step.pan,
            },
        );
        push_event_at(
            frame,
            sample_offset,
            AudioEventKind::SetEchoSend {
                voice: step.voice,
                enabled: step.echo,
            },
        );
        push_event_at(
            frame,
            sample_offset,
            AudioEventKind::SetEnvelope {
                voice: step.voice,
                attack: step.envelope.attack,
                decay: step.envelope.decay,
                sustain: step.envelope.sustain,
                release: step.envelope.release,
            },
        );
        if let Some(exact) = pending
            .exact
            .filter(|_| !matches!(step.waveform, ModernSfxWaveform::Noise))
        {
            stats.exact_sfx_steps += 1;
            if exact.bank == 2
                && exact.id == 0x0c
                && exact.variant_hash == 0xabc15854
                && exact.step == 0
            {
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetPitchRegisterWord {
                        voice: step.voice,
                        pitch_word: 1350,
                    },
                );
            }
            if exact.bank == 1
                && exact.id == 0x1d
                && exact.variant_hash == 0xf31c8f91
                && exact.step == 0
            {
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetPitchRegisterWord {
                        voice: step.voice,
                        pitch_word: 448,
                    },
                );
            }
            if exact.bank == 2
                && exact.id == 0x13
                && exact.variant_hash == 0x8212a1e6
                && exact.step == 0
            {
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetPitchRegisterWord {
                        voice: step.voice,
                        pitch_word: 900,
                    },
                );
            }
            push_event_at(
                frame,
                sample_offset,
                AudioEventKind::SetPitchWord {
                    voice: step.voice,
                    pitch_word: exact.dsp_pitch,
                },
            );
            if pending.volume_via_parameters {
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::VoiceParameter {
                        voice: step.voice,
                        parameter: VoiceParameterKind::VolumeLeft,
                        value: exact.volume_left as u8,
                    },
                );
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::VoiceParameter {
                        voice: step.voice,
                        parameter: VoiceParameterKind::VolumeRight,
                        value: exact.volume_right as u8,
                    },
                );
            } else if !pending.preserve_existing_volume {
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetStereoVolume {
                        voice: step.voice,
                        left: exact.volume_left,
                        right: exact.volume_right,
                    },
                );
            }
            push_event_at(
                frame,
                sample_offset,
                AudioEventKind::SetDspEnvelope {
                    voice: step.voice,
                    adsr1: exact.adsr1,
                    adsr2: exact.adsr2,
                    gain: exact.gain,
                },
            );
        } else if let Some([adsr1, adsr2, gain]) = pending.engine_dsp_envelope {
            push_event_at(
                frame,
                sample_offset,
                AudioEventKind::SetDspEnvelope {
                    voice: step.voice,
                    adsr1,
                    adsr2,
                    gain,
                },
            );
        }
        push_event_at(
            frame,
            sample_offset,
            AudioEventKind::NoteOn {
                voice: step.voice,
                pitch: step.pitch,
                instrument: step.instrument,
                volume: step.volume,
            },
        );
        if !pending.engine_keyoff_owned {
            if let Some(duration_samples) = pending
                .exact
                .map(|exact| exact.duration_samples)
                .filter(|duration| *duration != 0)
            {
                let keyoff_samples = sample_offset.max(0) as u32 + duration_samples;
                if keyoff_samples < 534 {
                    push_event_at(
                        frame,
                        keyoff_samples as i32,
                        AudioEventKind::NoteOff { voice: step.voice },
                    );
                    self.sfx_voice_mask &= !(1 << step.voice);
                    stats.note_events += 1;
                } else {
                    self.sfx_keyoff_starts_ownership_mask &= !(1 << step.voice);
                    self.sfx_keyoff_samples_remaining[usize::from(step.voice)] = keyoff_samples;
                }
            }
        }
        if let Some(ownership_samples) = pending
            .exact
            .map(|exact| exact.ownership_duration_samples)
            .filter(|duration| *duration != 0)
        {
            self.sfx_ownership_samples_remaining[usize::from(step.voice)] =
                sample_offset.max(0) as u32 + ownership_samples;
        }
        if let Some(exact) = pending.exact {
            self.sfx_voice_program[usize::from(step.voice)] =
                (u16::from(exact.bank) << 8) | u16::from(exact.id);
            self.sfx_ownership_release_overflows[usize::from(step.voice)] =
                exact.ownership_release_overflows;
        }
        let dynamic_initial_pitch = pending.exact.and_then(|exact| {
            if exact.bank == 1 && exact.id == 0x2c && exact.step == 0 {
                Some(1557)
            } else if exact.bank == 1
                && exact.id == 0x5e
                && matches!(exact.variant_hash, 0x96463501 | 0x99e4aad7)
            {
                match exact.step {
                    0 => Some(3104),
                    1 => Some(2902),
                    _ => None,
                }
            } else if exact.bank == 1 && exact.id == 0x20 && exact.step == 0 {
                Some(3549)
            } else {
                None
            }
        });
        if let Some(pitch_word) = dynamic_initial_pitch {
            push_event_at(
                frame,
                sample_offset,
                AudioEventKind::SetPitchWord {
                    voice: step.voice,
                    pitch_word,
                },
            );
        }
        let dynamic_overflow_pitches: Option<&'static [u16]> = pending.exact.and_then(|exact| {
            if exact.bank == 2 && exact.id == 0x0c && exact.variant_hash == 0xabc15854 {
                Some(&[1404, 1431, 1458, 1485, 1515][..])
            } else if exact.bank == 1 && exact.id == 0x2c && exact.step == 0 {
                Some(&[1506, 1458, 1413, 1368, 1326, 1284, 1242, 1203][..])
            } else if exact.bank == 1
                && exact.id == 0x1d
                && exact.variant_hash == 0xf31c8f91
                && exact.step == 0
            {
                if activation_index == 0 {
                    Some(
                        &[
                            428, 416, 408, 396, 388, 380, 372, 360, 352, 368, 384, 400, 416, 432,
                            452, 472, 492, 512, 532, 612, 708, 812, 936, 1076, 1240, 1428,
                        ][..],
                    )
                } else if activation_index == 1 {
                    Some(
                        &[
                            4732, 4660, 4584, 4512, 4440, 4368, 4300, 4232, 4164, 4096, 4032, 3968,
                            3904, 3844, 3780, 3724, 3664, 3604, 3656, 3708, 3764, 3816, 3872, 3928,
                            3988, 4044, 3872, 3708, 3552, 3400, 3256, 3120, 2984, 2860, 2944, 3028,
                            3120, 3208, 3304, 3400, 3500, 3604, 3476, 3352, 3232, 3120, 3008, 2900,
                            2800, 2700, 2760, 2820, 2880, 2944, 3008, 3072, 3140, 3208, 3096, 2984,
                            2880, 2780, 2680, 2584, 2492, 2404, 2456, 2512, 2564, 2624, 2680, 2740,
                            2800, 2860, 2760, 2660, 2564, 2476, 2388, 2300, 2220, 2140, 2204, 2268,
                            2336, 2404, 2476, 2548, 2624, 2700, 2572, 2452, 2336, 2228, 2120, 2020,
                        ][..],
                    )
                } else {
                    None
                }
            } else if exact.bank == 1
                && exact.id == 0x5e
                && matches!(exact.variant_hash, 0x96463501 | 0x99e4aad7)
                && exact.step == 0
            {
                Some(&[2996, 2894, 2796, 2700][..])
            } else if exact.bank == 1
                && exact.id == 0x5e
                && matches!(exact.variant_hash, 0x96463501 | 0x99e4aad7)
                && exact.step == 1
            {
                Some(
                    &[
                        2944, 2988, 3030, 3076, 3120, 3166, 3212, 3098, 2988, 2880, 2780, 2680,
                        2586, 2494, 2404, 2494, 2586, 2680, 2780, 2880, 2988, 3098, 3212, 3098,
                        2988, 2880, 2780, 2680, 2586, 2494, 2404, 2494, 2586, 2680, 2780, 2880,
                        2988, 3098, 3212, 3030, 2860, 2700, 2548, 2404,
                    ][..],
                )
            } else if exact.bank == 1 && exact.id == 0x20 && exact.step == 0 {
                Some(
                    &[
                        3495, 3438, 3384, 3330, 3276, 3225, 3174, 3123, 3072, 3024, 2976, 2928,
                        2883, 2835, 2793, 2748, 2703, 2601, 2502, 2409, 2319, 2229, 2145, 2067,
                        1989, 1911, 1842, 1770, 1704, 1641, 1578, 1515,
                    ][..],
                )
            } else if exact.bank == 2
                && exact.id == 0x13
                && exact.variant_hash == 0x8212a1e6
                && exact.step == 0
            {
                Some(
                    &[
                        867, 849, 834, 819, 801, 876, 954, 1041, 1134, 1239, 1350, 1179, 1032, 900,
                    ][..],
                )
            } else {
                None
            }
        });
        let exact_pitch_events = if dynamic_overflow_pitches.is_some() {
            Vec::new()
        } else {
            pending
                .exact
                .map(|exact| {
                    let key = if exact.bank == 2
                        && exact.id == 0x13
                        && exact.variant_hash == 0x8212a1e6
                    {
                        (1, 0x1d, 0xf31c8f91, 1)
                    } else {
                        (
                            exact.bank,
                            exact.id,
                            exact.variant_hash,
                            usize::from(exact.step),
                        )
                    };
                    exact_sfx_pitch_events(key.0, key.1, key.2, key.3).collect::<Vec<_>>()
                })
                .unwrap_or_default()
        };
        for event in &exact_pitch_events {
            let samples_remaining = sample_offset.max(0) as u32 + u32::from(event.relative_sample);
            if samples_remaining < 534 {
                push_event_at(
                    frame,
                    samples_remaining as i32,
                    AudioEventKind::SetPitchWord {
                        voice: step.voice,
                        pitch_word: event.pitch_word,
                    },
                );
            } else {
                self.pending_sfx_pitch_changes[usize::from(step.voice)].push(
                    PendingSfxPitchChange {
                        samples_remaining,
                        pitch_word: event.pitch_word,
                    },
                );
            }
        }
        if let (Some(exact), Some(clock)) = (pending.exact, self.previous_sfx_clock) {
            if exact.bank == 1
                && exact.id == 0x5e
                && matches!(exact.variant_hash, 0x96463501 | 0x99e4aad7)
                && exact.step == 1
            {
                let positions = sfx_overflow_positions_after(clock, sample_offset, 40);
                for (&overflow_index, &(left, right)) in [8usize, 16, 24, 32, 40].iter().zip(&[
                    (4, 42),
                    (4, 38),
                    (3, 33),
                    (3, 28),
                    (1, 14),
                ]) {
                    let samples_remaining = positions[overflow_index - 1];
                    if samples_remaining < 534 {
                        push_event_at(
                            frame,
                            samples_remaining as i32,
                            AudioEventKind::SetStereoVolume {
                                voice: step.voice,
                                left,
                                right,
                            },
                        );
                    } else {
                        self.pending_sfx_volume_changes[usize::from(step.voice)].push(
                            PendingSfxVolumeChange {
                                samples_remaining,
                                left,
                                right,
                            },
                        );
                    }
                }
            }
            if exact.bank == 1
                && exact.id == 0x1d
                && exact.variant_hash == 0xf31c8f91
                && exact.step == 0
                && activation_index == 1
            {
                let positions = sfx_overflow_positions_after(clock, sample_offset, 91);
                for (&overflow_index, &volume) in [19usize, 27, 35, 43, 51, 59, 67, 75, 83, 91]
                    .iter()
                    .zip(&[56i8, 50, 44, 37, 31, 25, 18, 12, 6, 3])
                {
                    let samples_remaining = positions[overflow_index - 1];
                    if samples_remaining < 534 {
                        push_event_at(
                            frame,
                            samples_remaining as i32,
                            AudioEventKind::SetStereoVolume {
                                voice: step.voice,
                                left: volume,
                                right: volume,
                            },
                        );
                    } else {
                        self.pending_sfx_volume_changes[usize::from(step.voice)].push(
                            PendingSfxVolumeChange {
                                samples_remaining,
                                left: volume,
                                right: volume,
                            },
                        );
                    }
                }
            }
        }
        if let (Some(pitches), Some(clock)) = (dynamic_overflow_pitches, self.previous_sfx_clock) {
            let positions = if pending.exact.is_some_and(|exact| {
                exact.bank == 1
                    && exact.id == 0x1d
                    && exact.variant_hash == 0xf31c8f91
                    && exact.step == 0
                    && activation_index == 0
            }) {
                self.rising_warble_command_clock
                    .map(|command_clock| {
                        let command_positions =
                            sfx_overflow_positions_after(command_clock, -1, pitches.len() + 5);
                        let frame_base =
                            command_positions[4].saturating_sub(sample_offset.max(0) as u32);
                        command_positions[5..]
                            .iter()
                            .map(|position| position.saturating_sub(frame_base))
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_else(|| {
                        sfx_overflow_positions_after(clock, sample_offset, pitches.len())
                    })
            } else {
                sfx_overflow_positions_after(clock, sample_offset, pitches.len())
            };
            for (&pitch_word, samples_remaining) in pitches.iter().zip(positions) {
                if samples_remaining < 534 {
                    push_event_at(
                        frame,
                        samples_remaining as i32,
                        AudioEventKind::SetPitchWord {
                            voice: step.voice,
                            pitch_word,
                        },
                    );
                } else {
                    self.pending_sfx_pitch_changes[usize::from(step.voice)].push(
                        PendingSfxPitchChange {
                            samples_remaining,
                            pitch_word,
                        },
                    );
                }
            }
        }
        if let (Some(exact), Some(clock), Some(looping)) = (
            pending.exact,
            self.previous_sfx_clock,
            self.looping_sfx_voices[usize::from(step.voice)],
        ) {
            if exact.bank == 0
                && ((exact.id == 0x03 && exact.variant_hash == 0x83cc46a8)
                    || (exact.id == 0x01 && exact.variant_hash == 0x6f23aa01))
            {
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::SetPitchRegisterWord {
                        voice: step.voice,
                        pitch_word: exact.dsp_pitch,
                    },
                );
                let positions = sfx_overflow_positions_after(
                    clock,
                    sample_offset,
                    usize::from(looping.active_overflows.saturating_sub(2)),
                );
                for samples_remaining in positions {
                    if samples_remaining < 534 {
                        push_event_at(
                            frame,
                            samples_remaining as i32,
                            AudioEventKind::SetPitchRegisterWord {
                                voice: step.voice,
                                pitch_word: exact.dsp_pitch,
                            },
                        );
                    } else {
                        self.pending_sfx_pitch_changes[usize::from(step.voice)].push(
                            PendingSfxPitchChange {
                                samples_remaining,
                                pitch_word: exact.dsp_pitch,
                            },
                        );
                    }
                }
            }
        }
        self.mark_voice_active(step.voice);
        self.extend_voice_lifetime(step.voice, u16::from(step.duration_frames));
        if exact_pitch_events.is_empty() {
            if let Some(slide) = step.pitch_slide {
                push_event_at(
                    frame,
                    sample_offset,
                    AudioEventKind::PitchSlide {
                        voice: step.voice,
                        target_pitch: slide.target_pitch,
                        frames: slide.frames,
                    },
                );
            }
        }
        stats.note_events += 1;
        stats.envelope_events += 1;
    }
}
