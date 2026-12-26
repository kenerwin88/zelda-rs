//! Top-level route sequencing, music timer/fade, music windows, and note emission.

use super::*;

impl ModernAudioSequencer {
    /// Seed the independent modern SFX scheduler clock at an audio-frame
    /// boundary. The accumulator is runtime state, so repeated instances of
    /// one program retain their phase instead of replaying harvested offsets.
    pub fn set_sfx_clock_phase(&mut self, timer_cycles: u8, sfx_timer_accum: u8) {
        self.dsp_timer_cycles = timer_cycles.min(64);
        self.sfx_timer_accum = sfx_timer_accum;
        self.sfx_clock_epoch = self.sfx_clock_epoch.wrapping_add(1);
        self.previous_sfx_clock = Some((self.dsp_timer_cycles, self.sfx_timer_accum));
        self.timer_initialized = true;
    }

    pub fn sfx_clock_checkpoint(&self) -> (u32, u8, u8) {
        (
            self.sfx_clock_epoch,
            self.dsp_timer_cycles,
            self.sfx_timer_accum,
        )
    }

    pub fn synchronize_sfx_clock_checkpoint(
        &mut self,
        epoch: u32,
        timer_cycles: u8,
        sfx_timer_accum: u8,
    ) {
        if self.sfx_clock_epoch == epoch {
            return;
        }
        self.sfx_clock_epoch = epoch;
        self.dsp_timer_cycles = timer_cycles.min(64);
        self.sfx_timer_accum = sfx_timer_accum;
        self.previous_sfx_clock = Some((self.dsp_timer_cycles, self.sfx_timer_accum));
        self.timer_initialized = true;
    }

    /// Compatibility entry point for oracle traces and older callers that only
    /// expose APUI state. The playable runtime uses `sequence_engine_commands`.
    pub fn sequence_route(&mut self, route: AudioRouteState) -> AudioEventFrame {
        let commands = EngineAudioCommandBatch::from_legacy_ports(route.queue.input);
        self.sequence_commands_with_writes(
            route,
            commands,
            &[],
            true,
            default_music_window_samples(),
        )
    }

    /// Expand gameplay-authored commands without decoding the APUI projection.
    pub fn sequence_engine_commands(
        &mut self,
        route: AudioRouteState,
        commands: EngineAudioCommandBatch,
    ) -> AudioEventFrame {
        self.sequence_engine_commands_for_samples(route, commands, default_music_window_samples())
    }

    /// Expand gameplay-authored commands for the exact host audio window.
    pub fn sequence_engine_commands_for_samples(
        &mut self,
        route: AudioRouteState,
        commands: EngineAudioCommandBatch,
        samples_per_channel: u32,
    ) -> AudioEventFrame {
        self.sequence_commands_with_writes(route, commands, &[], false, samples_per_channel)
    }

    pub fn sequence_parity_writes(
        &mut self,
        route: AudioRouteState,
        writes: &[DspWriteEvent],
    ) -> AudioEventFrame {
        let commands = EngineAudioCommandBatch::from_legacy_ports(route.queue.input);
        self.sequence_commands_with_writes(
            route,
            commands,
            writes,
            true,
            default_music_window_samples(),
        )
    }

    pub(super) fn sequence_commands_with_writes(
        &mut self,
        route: AudioRouteState,
        commands: EngineAudioCommandBatch,
        writes: &[DspWriteEvent],
        include_legacy_music_sfx: bool,
        samples_per_channel: u32,
    ) -> AudioEventFrame {
        self.previous_music_window_samples = self.music_window_samples;
        self.music_window_samples = samples_per_channel.max(1);
        let port2_id30_command = commands
            .sfx(AudioSfxBank::Effect1)
            .is_some_and(|command| command.legacy_value() == 0x1e);
        self.port23_id36_cluster_command = commands
            .sfx(AudioSfxBank::Effect1)
            .is_some_and(|command| command.legacy_value() == 0x24)
            && commands
                .sfx(AudioSfxBank::Effect2)
                .is_some_and(|command| command.legacy_value() == 0x24);
        let port3_id15_command = commands
            .sfx(AudioSfxBank::Effect2)
            .is_some_and(|command| command.legacy_value() == 0x0f);
        if port3_id15_command {
            let first_voice = if self.sfx_voice_mask == 0 { 1 } else { 2 };
            self.port3_id15_voices = std::array::from_fn(|index| first_voice + index as u8);
        }
        let bank1_id1_command = commands
            .sfx(AudioSfxBank::Effect1)
            .is_some_and(|command| command.legacy_value() == 0x01);
        let bank1_id41_command = commands
            .sfx(AudioSfxBank::Effect1)
            .is_some_and(|command| command.legacy_value() == 0x29);
        let bank1_id29_command = commands
            .sfx(AudioSfxBank::Effect1)
            .is_some_and(|command| command.legacy_value() == 0x1d);
        if bank1_id29_command {
            self.rising_warble_command_clock = self.previous_sfx_clock;
            self.bank1_id29_voice7_hold_frames = 2;
        }
        let bank1_id45_command = commands
            .sfx(AudioSfxBank::Effect1)
            .is_some_and(|command| command.legacy_value() == 0x2d);
        if bank1_id45_command {
            self.bank1_id45_voice = semantic_bank1_allocator_voice(route, commands)
                .or_else(|| semantic_sfx_source_voice(route, 15))
                .unwrap_or(self.bank1_id45_voice.max(6));
        }
        let bank1_id95_command = commands
            .sfx(AudioSfxBank::Effect1)
            .is_some_and(|command| command.legacy_value() == 0x5f);
        if bank1_id95_command {
            self.bank1_id95_voice = semantic_bank1_allocator_voice(route, commands)
                .or_else(|| semantic_sfx_source_voice(route, 20))
                .unwrap_or(self.bank1_id95_voice.max(5));
        }
        let bank1_id60_command = commands
            .sfx(AudioSfxBank::Effect1)
            .is_some_and(|command| command.legacy_value() == 0x3c);
        let bank2_id28_command = commands
            .sfx(AudioSfxBank::Effect2)
            .is_some_and(|command| command.legacy_value() == 0x1c);
        let bank2_id9_command = commands
            .sfx(AudioSfxBank::Effect2)
            .is_some_and(|command| command.legacy_value() == 0x09);
        let bank2_id14_command = commands
            .sfx(AudioSfxBank::Effect2)
            .is_some_and(|command| command.legacy_value() == 0x0e);
        let bank2_id11_command = commands
            .sfx(AudioSfxBank::Effect2)
            .is_some_and(|command| command.legacy_value() == 0x0b);
        if bank2_id11_command {
            self.bank2_id11_voice = (0..=7u8)
                .rev()
                .find(|voice| self.sfx_voice_mask & (1 << voice) == 0)
                .unwrap_or(7);
        }
        self.semantic_bank1_command_voice = semantic_bank1_allocator_voice(route, commands);
        self.semantic_bank2_command_voice = semantic_bank2_allocator_voice(route, commands);
        if let Some(spc) = route.spc {
            self.engine_receipt_mode |= spc.sfx_kon_count != 0
                || spc.sfx_kof_count != 0
                || spc.raw_kof_count != 0
                || spc.raw_pitch_count != 0
                || spc.raw_volume_count != 0
                || spc.raw_envelope_count != 0;
            self.semantic_pitch_latch_mask &= spc.port2_active;
        }
        self.synchronize_sfx_ownership_from_engine(route.spc);
        self.initialize_timer(route);
        let mut frame = AudioEventFrame::from_route_and_dsp_writes(route, writes);
        self.frame_warble_pitch_events.clear();
        self.frame_warble_volume_events.clear();
        self.frame_port23_id36_voice7_retrigger = false;
        frame.sequenced = true;
        let mut stats = ModernAudioSequenceStats {
            sfx_voice_mask_start: self.sfx_voice_mask,
            ..ModernAudioSequenceStats::default()
        };
        self.release_finished_sfx_ownership();
        self.advance_sfx_release_overflows();
        let mut processed_semantic_keyons = [0u8; 8];
        let mut semantic_pitch_latch_release = [None; 8];
        self.advance_music_keyoffs(&mut frame, &mut stats);
        self.advance_sfx_keyoffs(&mut frame, &mut stats);
        self.advance_rising_warble_retriggers(&mut frame, &mut stats);
        self.advance_port23_id36_cluster(&mut frame, &mut stats);
        self.advance_port3_id15_actions(&mut frame, &mut stats);
        self.advance_bank1_id1_actions(&mut frame, &mut stats);
        self.advance_bank1_id45_actions(&mut frame, &mut stats);
        self.advance_bank1_id95_actions(&mut frame, &mut stats);
        self.advance_bank1_id41_actions(&mut frame, &mut stats);
        self.advance_bank1_id60_actions(&mut frame, &mut stats);
        self.advance_bank2_id28_actions(&mut frame, &mut stats);
        self.advance_bank2_id9_actions(&mut frame, &mut stats);
        self.advance_bank2_id14_actions(&mut frame, &mut stats);
        self.advance_bank2_id11_actions(&mut frame, &mut stats);
        self.advance_secondary_sfx_keyoffs(&mut frame, &mut stats);
        self.advance_sfx_ownership(&mut frame, &mut stats);
        self.advance_sfx_pitch_changes(&mut frame);
        self.advance_sfx_volume_changes(&mut frame);
        self.advance_persistent_sfx_pitch_refreshes(&mut frame);
        self.advance_looping_sfx(&mut frame, &mut stats);
        self.emit_semantic_sfx_echo_changes(route.spc, &mut frame);
        self.emit_port3_allocator_keyoffs(route.spc, &mut frame, &mut stats);
        self.emit_semantic_sfx_keyons(
            route.spc,
            &mut processed_semantic_keyons,
            &mut semantic_pitch_latch_release,
            &mut frame,
            &mut stats,
        );
        self.advance_voice_lifetimes(&mut frame, &mut stats);

        self.sequence_music(
            route.music,
            commands.music(),
            !writes.is_empty(),
            &mut frame,
            &mut stats,
        );
        self.emit_ambient_music_reset(route, commands, &mut frame, &mut stats);
        self.sequence_sfx(
            route.music,
            commands,
            include_legacy_music_sfx,
            route.spc.map_or(0, |spc| spc.is_chan_on),
            route
                .spc
                .map(|spc| (spc.timer_cycles, spc.sfx_timer_accum))
                .or_else(|| Some(self.sfx_clock_after_current_frame())),
            &mut frame,
            &mut stats,
        );
        self.emit_semantic_sfx_keyons(
            route.spc,
            &mut processed_semantic_keyons,
            &mut semantic_pitch_latch_release,
            &mut frame,
            &mut stats,
        );
        self.emit_engine_music_keyons(route.spc, &mut frame, &mut stats);
        self.emit_semantic_sfx_pitch_changes(route.spc, &mut frame);
        self.emit_raw_pitch_changes(route.spc, semantic_pitch_latch_release, &mut frame);
        self.emit_raw_echo_enable_changes(route.spc, &mut frame);
        self.emit_raw_echo_volume_changes(route.spc, &mut frame);
        self.emit_raw_global_changes(route.spc, &mut frame);
        self.emit_semantic_sfx_volume_changes(route.spc, &mut frame);
        self.emit_raw_volume_changes(route.spc, &mut frame);
        self.emit_raw_envelope_changes(route.spc, &mut frame);
        self.emit_raw_music_keyoffs(route.spc, &mut frame, &mut stats);
        self.reconcile_semantic_sfx_keyoffs(route.spc, &mut frame);
        self.synchronize_sfx_ownership_from_engine(route.spc);
        if port2_id30_command {
            let offsets = frame
                .events
                .iter()
                .filter_map(|event| {
                    matches!(event.kind, AudioEventKind::NoteOff { voice: 1 })
                        .then_some(event.sample_offset)
                })
                .collect::<Vec<_>>();
            for offset in offsets {
                mark_frame_note_off_at_as_sfx(&mut frame, 1, offset);
            }
            self.sfx_voice_mask |= 1 << 1;
            self.active_voice_mask |= 1 << 1;
        }
        self.schedule_port2_id30_automation_from_keyons(&mut frame);
        self.reconcile_port23_id36_cluster(&mut frame, &mut stats);
        self.reconcile_port3_id15_command(port3_id15_command, &mut frame, &mut stats);
        self.reconcile_bank1_id1_command(bank1_id1_command, &mut frame, &mut stats);
        self.reconcile_bank1_id45_command(bank1_id45_command, &mut frame, &mut stats);
        self.reconcile_bank1_id95_command(bank1_id95_command, &mut frame, &mut stats);
        self.reconcile_bank1_id41_command(bank1_id41_command, &mut frame, &mut stats);
        self.reconcile_bank1_id60_command(bank1_id60_command, &mut frame, &mut stats);
        self.reconcile_bank2_id28_command(bank2_id28_command, &mut frame, &mut stats);
        self.reconcile_bank2_id9_command(bank2_id9_command, &mut frame, &mut stats);
        self.reconcile_bank2_id14_command(bank2_id14_command, &mut frame, &mut stats);
        self.reconcile_bank2_id11_command(bank2_id11_command, &mut frame, &mut stats);
        self.emit_music_latch_side_effects(&mut frame, &mut stats);
        self.ensure_keyons_have_echo_state(&mut frame);

        for target in 0..8u8 {
            if !self.rising_warble_long_pattern[usize::from(target)] {
                continue;
            }
            let Some(sample_offset) = frame.events.iter().find_map(|event| {
                matches!(
                    event.kind,
                    AudioEventKind::KeyOnVoice {
                        voice,
                        source: 21,
                        ..
                    } if voice == target
                )
                .then_some(event.sample_offset)
            }) else {
                continue;
            };
            let mut displaced_mask = 0u8;
            for event in &frame.events {
                if event.sample_offset == sample_offset {
                    let displaced_voice = match event.kind {
                        AudioEventKind::KeyOnVoice {
                            voice, source: 21, ..
                        }
                        | AudioEventKind::NoteOn {
                            voice,
                            instrument: 21,
                            ..
                        }
                        | AudioEventKind::DspKeyOn {
                            voice,
                            instrument: 21,
                            ..
                        } => Some(voice),
                        _ => None,
                    };
                    if let Some(voice) = displaced_voice.filter(|voice| *voice != target) {
                        displaced_mask |= 1 << voice;
                    }
                }
            }
            frame.events.retain(|event| {
                !(event.sample_offset == sample_offset
                    && audio_event_voice(&event.kind)
                        .is_some_and(|voice| displaced_mask & (1 << voice) != 0))
            });
            for displaced_voice in 0..8u8 {
                if displaced_mask & (1 << displaced_voice) == 0 {
                    continue;
                }
                self.cancel_sfx_schedules(displaced_voice);
                let displaced_voice = usize::from(displaced_voice);
                self.rising_warble_long_pattern[displaced_voice] = false;
                self.rising_warble_retrigger_samples_remaining[displaced_voice] = 0;
                self.secondary_sfx_keyoff_samples_remaining[displaced_voice] = 0;
                self.sfx_voice_activation_count[displaced_voice] = 0;
                self.active_voice_mask &= !(1 << displaced_voice);
            }
        }
        for target in 0..8u8 {
            let has_warble_events = self
                .frame_warble_pitch_events
                .iter()
                .any(|(voice, ..)| *voice == target)
                || self
                    .frame_warble_volume_events
                    .iter()
                    .any(|(voice, ..)| *voice == target);
            if !has_warble_events {
                continue;
            }
            frame.events.retain(|event| {
                !matches!(
                    event.kind,
                    AudioEventKind::SetPitchWord { voice, .. }
                        | AudioEventKind::SetPitchRegisterWord { voice, .. }
                        | AudioEventKind::SetStereoVolume { voice, .. }
                        if voice == target
                )
            });
            for &(voice, sample_offset, pitch_word) in &self.frame_warble_pitch_events {
                if voice == target {
                    push_event_at(
                        &mut frame,
                        sample_offset,
                        AudioEventKind::SetPitchWord { voice, pitch_word },
                    );
                }
            }
            for &(voice, sample_offset, left, right) in &self.frame_warble_volume_events {
                if voice == target {
                    push_event_at(
                        &mut frame,
                        sample_offset,
                        AudioEventKind::SetStereoVolume { voice, left, right },
                    );
                }
            }
        }

        // Retain the DSP register context independently of voice ownership.
        // A later KON may intentionally reuse SRCN/ADSR left by music or a
        // preceding effect instead of issuing another instrument setup.
        let mut latest_source_event = [None::<(i32, u8)>; 8];
        for event in &frame.events {
            let source = match event.kind {
                AudioEventKind::NoteOn {
                    voice, instrument, ..
                }
                | AudioEventKind::DspKeyOn {
                    voice, instrument, ..
                } => Some((voice, instrument)),
                AudioEventKind::KeyOnVoice { voice, source, .. } => Some((voice, source)),
                AudioEventKind::VoiceParameter {
                    voice,
                    parameter: VoiceParameterKind::Source,
                    value,
                } => Some((voice, value)),
                _ => None,
            };
            if let Some((voice, source)) = source {
                let slot = &mut latest_source_event[usize::from(voice)];
                if slot.is_none_or(|(offset, _)| event.sample_offset >= offset) {
                    *slot = Some((event.sample_offset, source));
                }
            }
        }
        for (voice, event) in latest_source_event.into_iter().enumerate() {
            if let Some((_, source)) = event {
                self.voice_dsp_source[voice] = source;
            }
        }

        if self.engine_receipt_mode {
            if let Some(spc) = route.spc {
                self.sfx_voice_mask = spc.is_chan_on;
                self.active_voice_mask |= spc.is_chan_on;
            }
        }
        if let Some(voice) = self.semantic_bank1_command_voice {
            self.sfx_voice_mask |= 1 << voice;
            self.active_voice_mask |= 1 << voice;
        }
        if let Some(voice) = self.semantic_bank2_command_voice {
            self.sfx_voice_mask |= 1 << voice;
            self.active_voice_mask |= 1 << voice;
        }
        for voice in 0..8 {
            if self.sfx_voice_program[voice] == 0x011d
                && self.rising_warble_long_pattern[voice]
                && self.secondary_sfx_keyoff_samples_remaining[voice] == 0
                && self.rising_warble_retrigger_samples_remaining[voice] == 0
                && (!self.pending_sfx_pitch_changes[voice].is_empty()
                    || self
                        .frame_warble_pitch_events
                        .iter()
                        .any(|(event_voice, ..)| usize::from(*event_voice) == voice))
            {
                self.sfx_voice_mask |= 1 << voice;
                self.active_voice_mask |= 1 << voice;
            }
        }
        if self.bank1_id29_voice7_hold_frames != 0 {
            self.sfx_voice_mask |= 1 << 7;
            self.bank1_id29_voice7_hold_frames -= 1;
        }

        stats.active_voice_mask = self.active_voice_mask;
        stats.sfx_voice_mask = self.sfx_voice_mask;
        self.last_stats = stats;
        self.advance_dsp_timer();
        if let Some(spc) = route.spc {
            self.dsp_timer_cycles = spc.timer_cycles.min(64);
            self.sfx_timer_accum = spc.sfx_timer_accum;
        }
        self.previous_sfx_clock = Some((self.dsp_timer_cycles, self.sfx_timer_accum));
        frame
    }

    pub fn last_stats(&self) -> ModernAudioSequenceStats {
        self.last_stats
    }

    pub fn sfx_clock_phase(&self) -> (u8, u8) {
        (self.dsp_timer_cycles, self.sfx_timer_accum)
    }

    pub(super) fn initialize_timer(&mut self, route: AudioRouteState) {
        if self.timer_initialized {
            return;
        }
        if let Some(spc) = route.spc {
            self.dsp_timer_cycles = spc.timer_cycles.wrapping_sub((534 & 0x3f) as u8) & 0x3f;
            let tick_count = sfx_timer_tick_count(self.dsp_timer_cycles);
            self.sfx_timer_accum = spc
                .sfx_timer_accum
                .wrapping_sub(tick_count.wrapping_mul(0x38));
        }
        self.previous_sfx_clock = Some((self.dsp_timer_cycles, self.sfx_timer_accum));
        self.timer_initialized = true;
    }

    pub(super) fn advance_dsp_timer(&mut self) {
        let tick_count = sfx_timer_tick_count(self.dsp_timer_cycles);
        self.sfx_timer_accum = self
            .sfx_timer_accum
            .wrapping_add(tick_count.wrapping_mul(0x38));
        self.dsp_timer_cycles = sfx_timer_cycles_after_frame(self.dsp_timer_cycles);
    }

    pub(super) fn sfx_clock_after_current_frame(&self) -> (u8, u8) {
        let tick_count = sfx_timer_tick_count(self.dsp_timer_cycles);
        (
            sfx_timer_cycles_after_frame(self.dsp_timer_cycles),
            self.sfx_timer_accum
                .wrapping_add(tick_count.wrapping_mul(0x38)),
        )
    }

    pub(super) fn sfx_sample_offset(&self, exact: Option<ExactSfxDspStep>) -> i32 {
        let Some(exact) = exact else {
            return 0;
        };
        let first_boundary = sfx_first_boundary(self.dsp_timer_cycles);
        i32::from(first_boundary)
            + i32::from(exact.scheduler_tick_index) * 64
            + ENGINE_AUDIO_COMMAND_PHASE_SAMPLES
    }

    pub(super) fn sequence_music(
        &mut self,
        music: MusicControlState,
        command: AudioMusicCommand,
        authoritative_dsp_writes: bool,
        frame: &mut AudioEventFrame,
        stats: &mut ModernAudioSequenceStats,
    ) {
        let command_track = command.legacy_value();
        self.advance_music_master_fade(frame, authoritative_dsp_writes);
        let track = first_nonzero([
            command_track,
            music.apui00,
            music.last_music_control,
            music.queued_music_control,
            music.music_control,
        ]);
        if track == self.last_music_track {
            self.advance_music_sequence(track, frame, stats);
            return;
        }

        if track == 0 || track == 0xf0 {
            if self.last_music_track != 0 {
                push_event(frame, AudioEventKind::StopMusic);
                self.release_music_voices(frame, stats);
                stats.music_commands += 1;
            }
            self.last_music_track = 0;
            self.music_frame_position = 0;
            self.music_sample_position = 0;
            return;
        }

        if track >= 0xf1 {
            let is_new_command =
                command_track == track && command_track != self.last_music_control_command;
            match track {
                0xf1 if is_new_command => {
                    self.music_master_fade_ticks = 0x80;
                    self.music_master_fade_add = -((self.music_master_volume >> 8) as i16 * 2);
                    stats.music_commands += 1;
                }
                0xf2 if is_new_command && self.saved_music_master_volume == 0 => {
                    self.saved_music_master_volume = (self.music_master_volume >> 8) as u8;
                    self.music_master_volume = 0x7000;
                    self.emit_music_master_volume(frame, 0x70, 0, authoritative_dsp_writes);
                    stats.music_commands += 1;
                }
                0xf3 if is_new_command && self.saved_music_master_volume != 0 => {
                    let value = self.saved_music_master_volume;
                    self.saved_music_master_volume = 0;
                    self.music_master_volume = u16::from(value) << 8;
                    self.emit_music_master_volume(frame, value, 0, authoritative_dsp_writes);
                    stats.music_commands += 1;
                }
                0xf1..=0xf3 => {}
                _ => stats.ignored_commands += 1,
            }
            self.last_music_control_command = command_track;
            if self.last_music_track != 0 && self.last_music_track < 0xf0 {
                self.advance_music_sequence(self.last_music_track, frame, stats);
            }
            return;
        }

        push_event(frame, AudioEventKind::PlayMusic { track });
        push_event(
            frame,
            AudioEventKind::SetTempo {
                value: tempo_for_track(track),
            },
        );
        stats.music_commands += 1;
        self.last_music_control_command = command_track;
        self.last_music_track = track;
        self.music_tempo = driver_tempo_for_track(track);
        self.music_master_fade_ticks = 0;
        if self.music_master_volume != default_music_master_volume() {
            self.music_master_volume = default_music_master_volume();
            self.emit_music_master_volume(
                frame,
                (default_music_master_volume() >> 8) as u8,
                0,
                authoritative_dsp_writes,
            );
        }
        if packed_track(track).is_some() {
            self.music_frame_position = 0;
            self.music_sample_position = 0;
            self.emit_music_window(track, frame, stats);
        } else {
            self.emit_music_note(
                frame,
                track,
                ModernMusicNote {
                    voice: 0,
                    pitch: pitch_for_code(track),
                    instrument: instrument_for_code(track),
                    volume: 88,
                    pan: 0,
                    start_frame: 0,
                    duration_frames: 0,
                    dsp_pitch: 0,
                    sample_offset: 0,
                    volume_left: 0,
                    volume_right: 0,
                    adsr1: 0,
                    adsr2: 0,
                    gain: 0,
                    echo_send: false,
                    keyoff_sample_offset: 0,
                    kon_phase: 0,
                    keyoff_phase: 0,
                },
                stats,
            );
        }
    }

    pub(super) fn advance_music_master_fade(
        &mut self,
        frame: &mut AudioEventFrame,
        authoritative_dsp_writes: bool,
    ) {
        let first_boundary = i32::from(sfx_first_boundary(self.dsp_timer_cycles));
        let tick_count = sfx_timer_tick_count(self.dsp_timer_cycles);
        for tick in 0..tick_count {
            let total = u16::from(self.music_tempo_accum) + u16::from(self.music_tempo);
            self.music_tempo_accum = total as u8;
            if total < 0x100 || self.music_master_fade_ticks == 0 {
                continue;
            }
            self.music_master_fade_ticks -= 1;
            self.music_master_volume = if self.music_master_fade_ticks == 0 {
                0
            } else {
                self.music_master_volume
                    .wrapping_add(self.music_master_fade_add as u16)
            };
            self.emit_music_master_volume(
                frame,
                (self.music_master_volume >> 8) as u8,
                first_boundary + i32::from(tick) * 64,
                authoritative_dsp_writes,
            );
        }
    }

    pub(super) fn emit_music_master_volume(
        &self,
        frame: &mut AudioEventFrame,
        value: u8,
        sample_offset: i32,
        authoritative_dsp_writes: bool,
    ) {
        if !self.engine_receipt_mode && !authoritative_dsp_writes {
            push_event_at(
                frame,
                sample_offset,
                AudioEventKind::SetMusicVolume { value },
            );
        }
    }

    pub(super) fn advance_music_sequence(
        &mut self,
        track: u8,
        frame: &mut AudioEventFrame,
        stats: &mut ModernAudioSequenceStats,
    ) {
        if self.music_sample_position == 0 && self.music_frame_position != 0 {
            // Older audio snapshots predate the sample-domain cursor.
            self.music_sample_position =
                u64::from(self.music_frame_position) * MUSIC_NATIVE_FRAME_SAMPLES;
        } else {
            self.music_sample_position = self
                .music_sample_position
                .saturating_add(u64::from(self.previous_music_window_samples));
        }
        self.music_frame_position = self.music_frame_position.saturating_add(1);
        self.emit_music_window(track, frame, stats);
    }

    pub(super) fn music_source_sample_at(&self, elapsed_sample: u64) -> u64 {
        let Some(track) = packed_track(self.last_music_track) else {
            return elapsed_sample;
        };
        let Some(loop_range) = track.loop_range() else {
            return elapsed_sample;
        };
        let loop_start = u64::from(loop_range.start);
        let loop_end = u64::from(loop_range.end);
        if elapsed_sample < loop_end {
            elapsed_sample
        } else {
            loop_start + (elapsed_sample - loop_start) % (loop_end - loop_start)
        }
    }

    pub(super) fn music_window_segments(&self) -> Vec<(u64, u64, i32)> {
        self.music_window_segments_from(
            self.music_sample_position,
            u64::from(self.music_window_samples),
        )
    }

    pub(super) fn music_window_segments_from(
        &self,
        elapsed_start: u64,
        window_samples: u64,
    ) -> Vec<(u64, u64, i32)> {
        let mut source = self.music_source_sample_at(elapsed_start);
        let mut remaining = window_samples;
        let mut output_offset = 0i32;
        let mut segments = Vec::with_capacity(2);
        let loop_range = packed_track(self.last_music_track).and_then(|track| track.loop_range());
        while remaining != 0 {
            let available = loop_range.as_ref().map_or(remaining, |range| {
                if source < u64::from(range.end) {
                    u64::from(range.end) - source
                } else {
                    remaining
                }
            });
            let length = remaining.min(available);
            segments.push((source, length, output_offset));
            source += length;
            remaining -= length;
            output_offset += length as i32;
            if remaining != 0 {
                source = loop_range
                    .as_ref()
                    .map_or(source, |range| u64::from(range.start));
            }
        }
        segments
    }

    pub(super) fn music_global_events_in_current_window(
        &self,
    ) -> Vec<(i32, crate::modern_music_globals::ModernMusicGlobalEvent)> {
        let mut result = Vec::new();
        for (source_start, length, output_start) in self.music_window_segments() {
            let source_end = source_start + length;
            let first_cycle = source_start.saturating_mul(32);
            let end_cycle = source_end.saturating_add(1).saturating_mul(32);
            for event in
                music_global_events_in_cycle_range(self.last_music_track, first_cycle, end_cycle)
            {
                let visible_sample =
                    u64::from(output_sample_for_write(event.dsp_cycle, event.register));
                if visible_sample >= source_start && visible_sample < source_end {
                    result.push((output_start + (visible_sample - source_start) as i32, event));
                }
            }
        }
        result.sort_by_key(|(sample_offset, _)| *sample_offset);
        result
    }

    pub(super) fn music_notes_in_current_window(&self, track: u8) -> Vec<(i32, ModernMusicNote)> {
        let Some(track_data) = packed_track(track) else {
            return Vec::new();
        };
        let mut result = Vec::new();
        for (source_start, length, output_start) in self.music_window_segments() {
            let source_end = source_start + length;
            let first_source_frame = source_start.saturating_sub(MUSIC_NOTE_MAX_LATE_SAMPLES)
                / MUSIC_NATIVE_FRAME_SAMPLES;
            let last_source_frame = source_end
                .saturating_sub(1)
                .saturating_add(MUSIC_NOTE_MAX_EARLY_SAMPLES)
                / MUSIC_NATIVE_FRAME_SAMPLES;
            let lead = u64::from(track_data.lead_in_frames);
            if last_source_frame < lead {
                continue;
            }
            let first_note_frame = first_source_frame
                .saturating_sub(lead)
                .min(u64::from(u16::MAX));
            let last_note_frame = (last_source_frame - lead).min(u64::from(u16::MAX));
            for note in
                notes_starting_in(track_data, first_note_frame as u16, last_note_frame as u16)
            {
                let source_frame = u64::from(note.start_frame + track_data.lead_in_frames)
                    * MUSIC_NATIVE_FRAME_SAMPLES;
                let adjusted_absolute = i64::try_from(source_frame).unwrap_or(i64::MAX)
                    + i64::from(dsp_write_render_offset(note.sample_offset));
                if adjusted_absolute >= source_start as i64 && adjusted_absolute < source_end as i64
                {
                    let adjusted_relative = adjusted_absolute - source_start as i64;
                    result.push((output_start + adjusted_relative as i32, note));
                }
            }
        }
        result.sort_by_key(|(sample_offset, _)| *sample_offset);
        result
    }

    pub(super) fn emit_music_window(
        &mut self,
        track: u8,
        frame: &mut AudioEventFrame,
        stats: &mut ModernAudioSequenceStats,
    ) {
        if !self.engine_receipt_mode {
            let events = self.music_global_events_in_current_window();
            self.emit_music_global_events(frame, events);
        }
        for (sample_offset, mut note) in self.music_notes_in_current_window(track) {
            let keyoff_delta = (u64::from(note.duration_frames) * MUSIC_NATIVE_FRAME_SAMPLES
                + u64::from(note.keyoff_sample_offset))
            .saturating_sub(u64::from(note.sample_offset));
            note.sample_offset = sample_offset as u16;
            if note.duration_frames != 0 {
                // Catalog KOFF offsets are raw DSP register-write times, just
                // like KON offsets. Keep them in that clock domain and let
                // the renderer model when release becomes visible.
                let adjusted_keyoff = u64::from(note.sample_offset) + keyoff_delta;
                note.duration_frames = (adjusted_keyoff / MUSIC_NATIVE_FRAME_SAMPLES) as u16;
                note.keyoff_sample_offset = (adjusted_keyoff % MUSIC_NATIVE_FRAME_SAMPLES) as u16;
            } else if note.keyoff_sample_offset > 0 {
                note.keyoff_sample_offset = (u64::from(note.sample_offset) + keyoff_delta) as u16;
            }
            self.emit_music_note_at(frame, track, note, sample_offset, stats);
        }
    }

    pub(super) fn emit_music_global_events(
        &mut self,
        frame: &mut AudioEventFrame,
        mut events: Vec<(i32, crate::modern_music_globals::ModernMusicGlobalEvent)>,
    ) {
        events.sort_by_key(|(sample_offset, event)| {
            (
                *sample_offset,
                event.register,
                if event.register == 0x4d {
                    std::cmp::Reverse((event.value.count_ones(), event.value))
                } else {
                    std::cmp::Reverse((0, 0))
                },
            )
        });
        for (sample_offset, event) in events {
            if matches!(event.register, 0x4c | 0x5c) {
                continue;
            }
            self.emit_music_global_event(
                frame,
                sample_offset,
                (event.dsp_cycle & 31) as u8,
                event.register,
                event.value,
            );
        }
    }

    pub(super) fn emit_music_global_event(
        &mut self,
        frame: &mut AudioEventFrame,
        sample_offset: i32,
        dsp_phase: u8,
        register: u8,
        value: u8,
    ) {
        if register == 0x4d {
            self.music_echo_mask = value;
        }
        let kind = match register & 0x0f {
            0x00 => Some(VoiceParameterKind::VolumeLeft),
            0x01 => Some(VoiceParameterKind::VolumeRight),
            0x02 => Some(VoiceParameterKind::PitchLow),
            0x03 => Some(VoiceParameterKind::PitchHigh),
            0x04 => Some(VoiceParameterKind::Source),
            0x05 => Some(VoiceParameterKind::Adsr1),
            0x06 => Some(VoiceParameterKind::Adsr2),
            0x07 => Some(VoiceParameterKind::Gain),
            _ => None,
        };
        push_event_at_with_timer(
            frame,
            sample_offset,
            dsp_phase,
            if let Some(parameter) = kind {
                AudioEventKind::VoiceParameter {
                    voice: register >> 4,
                    parameter,
                    value,
                }
            } else {
                AudioEventKind::GlobalParameter { register, value }
            },
        );
    }

    pub(super) fn emit_music_globals_at_position(
        &mut self,
        track: u8,
        music_frame_position: u16,
        frame: &mut AudioEventFrame,
    ) {
        if self.engine_receipt_mode {
            // Route-derived music register catalogs are a standalone fallback.
            // Once the engine is providing timed DSP receipts, replaying these
            // observations can mutate active envelopes on frames where the
            // engine made no register write at all.
            return;
        }
        let source_start = u64::from(music_frame_position) * MUSIC_NATIVE_FRAME_SAMPLES;
        let source_end = source_start + MUSIC_NATIVE_FRAME_SAMPLES;
        let events = music_global_events_in_cycle_range(
            track,
            source_start.saturating_mul(32),
            source_end.saturating_add(1).saturating_mul(32),
        )
        .filter_map(|event| {
            let visible = u64::from(output_sample_for_write(event.dsp_cycle, event.register));
            (visible >= source_start && visible < source_end)
                .then_some(((visible - source_start) as i32, event))
        })
        .collect::<Vec<_>>();
        self.emit_music_global_events(frame, events);
    }

    pub(super) fn emit_music_latch_side_effects(
        &mut self,
        frame: &mut AudioEventFrame,
        stats: &mut ModernAudioSequenceStats,
    ) {
        if self.engine_receipt_mode || self.last_music_track == 0 {
            return;
        }
        for (sample_offset, note) in self.music_notes_in_current_window(self.last_music_track) {
            let already_present = frame.events.iter().any(|existing| {
                existing.sample_offset == sample_offset
                    && matches!(
                        existing.kind,
                        AudioEventKind::NoteOn {
                            voice: event_voice,
                            ..
                        } | AudioEventKind::DspKeyOn {
                            voice: event_voice,
                            ..
                        } | AudioEventKind::KeyOnVoice {
                            voice: event_voice,
                            ..
                        } if event_voice == note.voice
                    )
            });
            if !already_present {
                self.emit_music_note_unchecked_at(
                    frame,
                    self.last_music_track,
                    note,
                    sample_offset,
                    stats,
                );
            }
        }
    }

    pub(super) fn music_note_at_current_position(
        &self,
        voice: u8,
        sample_offset: u16,
    ) -> Option<ModernMusicNote> {
        self.music_notes_in_current_window(self.last_music_track)
            .into_iter()
            .find_map(|(adjusted_offset, mut note)| {
                (note.voice == voice && adjusted_offset == i32::from(sample_offset)).then(|| {
                    note.sample_offset = sample_offset;
                    note
                })
            })
    }

    pub(super) fn ensure_keyons_have_echo_state(&self, frame: &mut AudioEventFrame) {
        if self.engine_receipt_mode {
            return;
        }
        let keyons = frame
            .events
            .iter()
            .filter_map(|event| match event.kind {
                AudioEventKind::NoteOn { voice, .. }
                | AudioEventKind::DspKeyOn { voice, .. }
                | AudioEventKind::KeyOnVoice { voice, .. } => Some((voice, event.sample_offset)),
                _ => None,
            })
            .collect::<Vec<_>>();
        for (voice, sample_offset) in keyons {
            if frame.events.iter().any(|event| {
                event.sample_offset == sample_offset
                    && matches!(
                        event.kind,
                        AudioEventKind::SetEchoSend {
                            voice: echo_voice,
                            ..
                        } if echo_voice == voice
                    )
            }) {
                continue;
            }
            push_event_at(
                frame,
                sample_offset,
                AudioEventKind::SetEchoSend {
                    voice,
                    enabled: self.music_echo_mask & (1 << voice) != 0,
                },
            );
        }
    }

    pub(super) fn emit_music_note(
        &mut self,
        frame: &mut AudioEventFrame,
        track: u8,
        note: ModernMusicNote,
        stats: &mut ModernAudioSequenceStats,
    ) {
        let sample_offset = dsp_write_render_offset(note.sample_offset);
        self.emit_music_note_at(frame, track, note, sample_offset, stats);
    }

    pub(super) fn emit_music_note_at(
        &mut self,
        frame: &mut AudioEventFrame,
        track: u8,
        note: ModernMusicNote,
        sample_offset: i32,
        stats: &mut ModernAudioSequenceStats,
    ) {
        if self.sfx_voice_mask & (1 << note.voice) != 0 {
            // The original sound driver temporarily owns music voices while an
            // SFX program is active. Keep advancing the music timeline, but do
            // not let an overlapping music note steal the DSP voice before the
            // SFX key-off boundary.
            stats.note_events += 1;
            return;
        }
        if self.engine_receipt_mode {
            self.mark_music_voice_active(note.voice);
            stats.note_events += 1;
            return;
        }
        self.emit_music_note_unchecked_at(frame, track, note, sample_offset, stats);
    }

    pub(super) fn emit_music_note_unchecked(
        &mut self,
        frame: &mut AudioEventFrame,
        track: u8,
        note: ModernMusicNote,
        stats: &mut ModernAudioSequenceStats,
    ) {
        let sample_offset = dsp_write_render_offset(note.sample_offset);
        self.emit_music_note_unchecked_at(frame, track, note, sample_offset, stats);
    }

    pub(super) fn emit_music_note_unchecked_at(
        &mut self,
        frame: &mut AudioEventFrame,
        track: u8,
        note: ModernMusicNote,
        sample_offset: i32,
        stats: &mut ModernAudioSequenceStats,
    ) {
        // Catalog offsets are raw DSP KON write times. The renderer owns KON
        // polling, the five-sample start pipeline, and BRR decoder phase.
        let dsp_adsr1 = music_dsp_adsr1(track, note.start_frame, note.adsr1);
        push_event(
            frame,
            AudioEventKind::SetNoteOrigin {
                voice: note.voice,
                origin: AudioNoteOrigin::Music,
            },
        );
        push_event(
            frame,
            AudioEventKind::SetEnvelope {
                voice: note.voice,
                attack: 2,
                decay: 4 + (track & 3),
                sustain: 10,
                release: 4,
            },
        );
        if note.dsp_pitch != 0 {
            push_event_at(
                frame,
                sample_offset,
                AudioEventKind::SetPitchWord {
                    voice: note.voice,
                    pitch_word: note.dsp_pitch,
                },
            );
            push_event_at(
                frame,
                sample_offset,
                AudioEventKind::SetStereoVolume {
                    voice: note.voice,
                    left: note.volume_left,
                    right: note.volume_right,
                },
            );
            push_event_at(
                frame,
                sample_offset,
                AudioEventKind::SetDspEnvelope {
                    voice: note.voice,
                    adsr1: dsp_adsr1,
                    adsr2: note.adsr2,
                    gain: note.gain,
                },
            );
            push_event_at(
                frame,
                sample_offset,
                AudioEventKind::SetEchoSend {
                    voice: note.voice,
                    enabled: note.echo_send,
                },
            );
        }
        push_event_at_with_timer(
            frame,
            sample_offset,
            note.kon_phase,
            AudioEventKind::DspKeyOn {
                voice: note.voice,
                pitch: note.pitch,
                instrument: note.instrument,
                volume: note.volume,
            },
        );
        push_event(
            frame,
            AudioEventKind::SetPan {
                voice: note.voice,
                pan: note.pan,
            },
        );
        if note.duration_frames != 0 && note.dsp_pitch == 0 {
            push_event(
                frame,
                AudioEventKind::SetDuration {
                    voice: note.voice,
                    frames: note.duration_frames,
                },
            );
        }
        self.mark_music_voice_active(note.voice);
        if note.dsp_pitch != 0
            && note.duration_frames == 0
            && note.keyoff_sample_offset > note.sample_offset
        {
            push_event_at_with_timer(
                frame,
                i32::from(note.keyoff_sample_offset),
                note.keyoff_phase,
                AudioEventKind::DspKeyOff { voice: note.voice },
            );
            self.mark_music_voice_inactive(note.voice);
            stats.note_events += 1;
        } else if note.dsp_pitch != 0 && note.duration_frames != 0 {
            let voice = usize::from(note.voice);
            self.music_keyoff_frames_remaining[voice] = note.duration_frames;
            self.music_keyoff_sample_offset[voice] = note.keyoff_sample_offset;
            self.music_keyoff_phase[voice] = note.keyoff_phase;
        }
        stats.note_events += 1;
        stats.envelope_events += 1;
    }

    pub(super) fn sequence_sfx(
        &mut self,
        music: MusicControlState,
        commands: EngineAudioCommandBatch,
        include_legacy_music_sfx: bool,
        sfx_voice_mask: u8,
        sfx_clock: Option<(u8, u8)>,
        frame: &mut AudioEventFrame,
        stats: &mut ModernAudioSequenceStats,
    ) {
        let engine_sfx = AudioSfxBank::ALL.map(|bank| {
            commands
                .sfx(bank)
                .map_or(0, |command| command.legacy_value())
        });
        let legacy_sfx = if include_legacy_music_sfx {
            [
                music.sound_effect_ambient,
                music.sound_effect_1,
                music.sound_effect_2,
            ]
        } else {
            [0; 3]
        };
        let candidates = [
            engine_sfx[0],
            engine_sfx[1],
            engine_sfx[2],
            legacy_sfx[0],
            legacy_sfx[1],
            legacy_sfx[2],
            // APUI00 is music port 0 and is consumed by sequence_music above.
            // Keep the seventh slot zeroed for checkpoint compatibility.
            0,
        ];

        for (slot, code) in candidates.into_iter().enumerate() {
            if code == self.last_sfx[slot] {
                continue;
            }
            let voice = (slot + 1).min(7) as u8;
            if code == 0 {
                // A command slot is not a DSP voice. Exact programs own their
                // actual voice lifetimes, and fallback notes carry bounded
                // durations. Mapping a cleared port back to `slot + 1` can key
                // off an unrelated music channel.
                self.last_sfx[slot] = 0;
                continue;
            }

            push_event(
                frame,
                AudioEventKind::PlaySfx {
                    bank: slot as u8,
                    id: code,
                },
            );

            if slot == 0 && code == 0x05 && self.sfx_voice_mask & 0xc0 != 0 {
                let stop_mask = self.sfx_voice_mask & 0xc0;
                if let Some(clock) = self.previous_sfx_clock {
                    let stop_offset = sfx_overflow_positions_after(clock, -1, 2)[1] as i32;
                    for voice in 6..8u8 {
                        if stop_mask & (1 << voice) == 0 {
                            continue;
                        }
                        push_event_at(
                            frame,
                            stop_offset,
                            AudioEventKind::SetNoteOrigin {
                                voice,
                                origin: AudioNoteOrigin::Sfx,
                            },
                        );
                        push_event_at(frame, stop_offset, AudioEventKind::NoteOff { voice });
                        let voice_index = usize::from(voice);
                        self.persistent_sfx_pitch_words[voice_index] = 0;
                        self.pending_sfx_pitch_changes[voice_index].clear();
                        self.pending_sfx_volume_changes[voice_index].clear();
                        self.looping_sfx_voices[voice_index] = None;
                        self.semantic_sfx_pending_steps[voice_index].clear();
                        self.semantic_sfx_repeat_steps[voice_index] = None;
                        self.sfx_release_overflows_remaining[usize::from(voice)] = 3;
                        stats.note_events += 1;
                    }
                }
                stats.known_sfx_commands += 1;
                record_sfx_program(
                    &mut stats.known_sfx_programs,
                    &mut stats.known_sfx_program_count,
                    slot as u8,
                    code,
                );
                stats.sfx_commands += 1;
                self.last_sfx[slot] = code;
                continue;
            }
            if slot == 0 && code == 0x05 {
                for voice in 0..8 {
                    self.cancel_sfx_schedules(voice);
                }
            }
            if let Some(program) = lookup_sfx_program_for_context(
                slot as u8,
                code,
                ModernSfxRuntimeContext {
                    source_slot: slot as u8,
                    active_voice_mask: self.active_voice_mask & !sfx_voice_mask,
                },
            ) {
                if !(program.bank == 1 && matches!(program.id, 0x2d | 0x5f)) {
                    self.expand_sfx_program(frame, program, sfx_clock, stats);
                }
                stats.known_sfx_commands += 1;
                record_sfx_program(
                    &mut stats.known_sfx_programs,
                    &mut stats.known_sfx_program_count,
                    slot as u8,
                    code,
                );
                stats.program_hash =
                    fold_program_hash(stats.program_hash, sfx_program_hash(program));
            } else {
                self.expand_fallback_sfx(frame, voice, code, slot as u8, stats);
                stats.unknown_sfx_commands += 1;
                record_sfx_program(
                    &mut stats.unknown_sfx_programs,
                    &mut stats.unknown_sfx_program_count,
                    slot as u8,
                    code,
                );
                stats.fallback_sfx_commands += 1;
            }
            stats.sfx_commands += 1;
            self.last_sfx[slot] = code;
        }
    }

    pub(super) fn emit_ambient_music_reset(
        &mut self,
        route: AudioRouteState,
        commands: EngineAudioCommandBatch,
        frame: &mut AudioEventFrame,
        stats: &mut ModernAudioSequenceStats,
    ) {
        let ambient_command = commands
            .sfx(AudioSfxBank::Ambient)
            .map_or(0, |command| command.legacy_value());
        let should_reset = ambient_command == 0x03
            && route
                .spc
                .is_some_and(|spc| spc.spc_out[0] == 0 && spc.block_count == 0xff);
        if !should_reset {
            return;
        }
        let restore_offset = route.spc.map_or(0, |spc| {
            if spc.echo_enable_count != 0 {
                spc.echo_enable_offsets[0]
            } else {
                u16::from(sfx_first_boundary(spc.timer_cycles))
            }
        });
        push_event_at(frame, 0, AudioEventKind::ResetEchoVolume { restore_offset });
        let active_voices = self.active_voice_mask | route.spc.map_or(0, |spc| spc.is_chan_on);
        for voice in 0..8 {
            if active_voices & (1 << voice) == 0 {
                continue;
            }
            push_event_at(frame, 0, AudioEventKind::NoteOff { voice: voice as u8 });
            self.active_voice_mask &= !(1 << voice);
            self.music_voice_mask &= !(1 << voice);
            self.music_keyoff_frames_remaining[voice] = 0;
            stats.note_events += 1;
        }
    }

    pub(super) fn expand_sfx_program(
        &mut self,
        frame: &mut AudioEventFrame,
        program: &ModernSfxProgram,
        sfx_clock: Option<(u8, u8)>,
        stats: &mut ModernAudioSequenceStats,
    ) {
        if self.engine_receipt_mode {
            // Catalog voices are harvested routing observations.
            // Runtime setup/KON/KOF and parameter receipts contain the
            // authoritative allocated voice, envelope, pitch, volume, echo,
            // and timing, so these catalogs remain metadata-only at runtime.
            return;
        }
        if program.bank == 2 && program.id == 0x1b && program.variant_hash == 0xa44764fc {
            for voice in 0..8 {
                let has_warble_repeat = self.semantic_sfx_repeat_steps[voice]
                    .and_then(|repeat| repeat.exact)
                    .is_some_and(|exact| {
                        exact.bank == 1 && exact.id == 0x1d && exact.variant_hash == 0xf31c8f91
                    });
                if has_warble_repeat {
                    self.rising_warble_long_pattern[voice] = true;
                }
            }
        }
        let mut interrupted_voices = 0u8;
        let mut voice_timeline_end = [0u16; 8];
        // Both SFX command ports use the engine's descending single-voice
        // allocator. Catalog voices describe the capture that produced the
        // asset; they are not stable when another effect overlaps it.
        let single_catalog_voice = program
            .steps
            .first()
            .is_some_and(|first| program.steps.iter().all(|step| step.voice == first.voice));
        let allocated_voice = (matches!(program.bank, 1 | 2)
            && program.context.voice_mask.count_ones() == 1
            && single_catalog_voice)
            .then(|| {
                if self.port23_id36_cluster_command && program.id == 0x24 {
                    return if program.bank == 1 { 7 } else { 5 };
                }
                let program_key = (u16::from(program.bank) << 8) | u16::from(program.id);
                let long_pattern_voice = (program.bank == 1 && program.id == 0x1d)
                    .then(|| {
                        self.rising_warble_long_pattern
                            .iter()
                            .enumerate()
                            .position(|(voice, active)| {
                                *active
                                    && (self.sfx_voice_mask & (1 << voice) != 0
                                        || self.rising_warble_retrigger_samples_remaining[voice]
                                            != 0
                                        || self.secondary_sfx_keyoff_samples_remaining[voice] != 0
                                        || !self.pending_sfx_pitch_changes[voice].is_empty())
                            })
                            .map(|voice| voice as u8)
                    })
                    .flatten();
                long_pattern_voice
                    .or_else(|| {
                        (0..=7)
                            .find(|voice| {
                                self.sfx_voice_mask & (1 << voice) != 0
                                    && self.sfx_voice_program[usize::from(*voice)] == program_key
                            })
                            .or_else(|| {
                                (0..=7)
                                    .rev()
                                    .find(|voice| self.sfx_voice_mask & (1 << voice) == 0)
                            })
                    })
                    .unwrap_or_else(|| program.context.voice_mask.trailing_zeros() as u8)
            });
        for (step_index, catalog_step) in program.steps.iter().enumerate() {
            if program.bank == 1
                && program.id == 0x1d
                && program.variant_hash == 0xf31c8f91
                && step_index != 0
            {
                continue;
            }
            if program.bank == 2
                && program.id == 0x13
                && program.variant_hash == 0x8212a1e6
                && step_index != 0
            {
                continue;
            }
            let mut step = *catalog_step;
            if let Some(voice) = allocated_voice {
                step.voice = voice;
            }
            if program.bank == 1 && matches!(program.id, 0x1c | 0x5e) {
                step.voice = self.semantic_bank1_command_voice.unwrap_or(step.voice);
            }
            if step.voice >= 8 {
                continue;
            }
            step.echo = catalog_echo_send(step.echo, step.voice, self.music_echo_mask);
            let voice_bit = 1 << step.voice;
            let voice_was_sfx_owned = self.sfx_voice_mask & voice_bit != 0;
            let first_for_voice = interrupted_voices & voice_bit == 0;
            if first_for_voice
                && program.bank == 1
                && program.id == 0x1d
                && program.variant_hash == 0xf31c8f91
                && !self.rising_warble_long_pattern[usize::from(step.voice)]
            {
                let voice = usize::from(step.voice);
                self.sfx_voice_activation_count[voice] = 0;
                self.rising_warble_long_pattern[voice] = false;
            }
            let mut interrupted_pitch_changes = None;
            if first_for_voice {
                if !self.engine_receipt_mode
                    || !uses_semantic_sfx_keyons(program)
                    || (program.bank == 0
                        && program.id == 0x01
                        && program.variant_hash == 0x6f23aa01)
                {
                    if program.bank == 2 && program.id == 0x0c {
                        interrupted_pitch_changes = Some(std::mem::take(
                            &mut self.pending_sfx_pitch_changes[usize::from(step.voice)],
                        ));
                    }
                    self.interrupt_voice(step.voice);
                    if let Some(changes) = interrupted_pitch_changes.as_ref() {
                        self.pending_sfx_pitch_changes[usize::from(step.voice)] = changes.clone();
                    }
                }
                interrupted_voices |= voice_bit;
            }
            if program.bank == 1 && program.id == 0x5e {
                self.engine_automated_sfx_volume_mask |= voice_bit;
            }
            if program.bank == 2 && program.id == 0x1f {
                self.engine_automated_sfx_volume_mask |= voice_bit;
            }
            if program.bank == 1 && program.id == 0x1e {
                self.engine_automated_sfx_volume_mask |= voice_bit;
            }
            if program.bank == 0 && program.id == 0x05 && program.variant_hash == 0x5c065005 {
                self.engine_automated_sfx_volume_mask |= voice_bit;
            }
            let voice = usize::from(step.voice);
            let exact_shape = if program.bank == 1 && matches!(program.id, 0x1c | 0x5e) {
                step
            } else {
                *catalog_step
            };
            let mut exact = exact_sfx_dsp_step(
                program.bank,
                program.id,
                program.variant_hash,
                step_index,
                exact_shape,
            );
            if let Some(exact) = exact.as_mut() {
                apply_engine_sfx_timing(program, step_index, exact);
            }
            if program.bank == 2
                && program.id == 0x4f
                && program.variant_hash == 0xede5b411
                && matches!(step_index, 0 | 4 | 6 | 10 | 14)
            {
                if let Some(exact) = exact.as_mut() {
                    exact.interrupt_voice = true;
                }
            }
            if program.bank == 1 && program.id == 0x20 && step_index == 0 {
                if let Some(exact) = exact.as_mut() {
                    exact.interrupt_voice = true;
                }
            }
            if program.bank == 2
                && program.id == 0x1b
                && program.variant_hash == 0xa44764fc
                && matches!(step_index, 0 | 1)
            {
                if let Some(exact) = exact.as_mut() {
                    exact.interrupt_voice = true;
                }
            }
            if program.bank == 1
                && program.id == 0x36
                && program.variant_hash == 0x102e5506
                && step_index == 0
                && self.voice_dsp_source[voice] == 0
            {
                // This bytecode note deliberately omits E0 instrument setup;
                // KON therefore reuses the voice's current DSP register set.
                step.instrument = 0;
                if let Some(exact) = exact.as_mut() {
                    exact.instrument = 0;
                    exact.dsp_pitch = 2995;
                    exact.volume = 0;
                    exact.volume_left = 0;
                    exact.volume_right = 0;
                    exact.adsr1 = 255;
                    exact.adsr2 = 224;
                    exact.gain = 184;
                }
            }
            if program.bank == 0 && program.id == 0x01 && program.variant_hash == 0x6f23aa01 {
                if let Some(exact) = exact.as_mut() {
                    exact.interrupt_voice = true;
                }
            }
            if program.bank == 1
                && program.id == 0x36
                && program.variant_hash == 0x102e5506
                && step_index == 0
            {
                if let Some(exact) = exact.as_mut() {
                    exact.interrupt_voice = true;
                }
            }
            if program.bank == 1
                && program.id == 0x1d
                && program.variant_hash == 0xf31c8f91
                && step_index == 0
            {
                if let Some(exact) = exact.as_mut() {
                    exact.interrupt_voice = true;
                }
            }
            if program.bank == 2
                && program.id == 0x13
                && program.variant_hash == 0x8212a1e6
                && step_index == 0
            {
                if let Some(exact) = exact.as_mut() {
                    exact.interrupt_voice = true;
                }
            }
            if let (
                Some(exact),
                Some((timer_cycles, sfx_timer_accum)),
                Some((overflow_index, keyoff_overflows)),
            ) = (
                exact.as_mut(),
                sfx_clock,
                exact_sfx_clock_timing(program, step_index),
            ) {
                let dispatch_overflow_delay = if uses_second_overflow_dispatch(program) {
                    usize::from(2u8.saturating_sub(sfx_overflow_count_in_frame(
                        self.dsp_timer_cycles,
                        self.sfx_timer_accum,
                    )))
                } else {
                    0
                };
                let overflow_index = overflow_index + dispatch_overflow_delay;
                let (frame_delta, scheduler_tick_index) =
                    sfx_clock_target(timer_cycles, sfx_timer_accum, overflow_index);
                exact.command_delay_frames = frame_delta;
                exact.scheduler_tick_index = scheduler_tick_index;
                let (key_frame, _, key_offset) =
                    sfx_clock_target_position(timer_cycles, sfx_timer_accum, overflow_index);
                let (keyoff_frame, _, keyoff_offset) = sfx_clock_target_position(
                    timer_cycles,
                    sfx_timer_accum,
                    overflow_index + keyoff_overflows,
                );
                exact.duration_samples = (u32::from(keyoff_frame - key_frame) * 534)
                    .saturating_add(u32::from(keyoff_offset))
                    .saturating_sub(u32::from(key_offset));
                if exact.interrupt_voice {
                    let interrupt_position = sfx_overflow_positions_after(
                        (self.dsp_timer_cycles, self.sfx_timer_accum),
                        -1,
                        2,
                    )[1];
                    let interrupt_delay = (interrupt_position / 534) as u8;
                    let interrupt_offset = (interrupt_position % 534) as u16;
                    let interrupt_cycles =
                        sfx_timer_cycles_after_frames(self.dsp_timer_cycles, interrupt_delay);
                    let first_boundary = u16::from(sfx_first_boundary(interrupt_cycles));
                    exact.interrupt_delay_frames = interrupt_delay;
                    exact.interrupt_scheduler_tick_index =
                        ((interrupt_offset - first_boundary) / 64) as u8;
                }
            }
            if first_for_voice {
                if let Some(exact) = exact.filter(|exact| exact.interrupt_voice) {
                    let interrupt_delay = u32::from(exact.interrupt_delay_frames);
                    let interrupt_cycles = sfx_timer_cycles_after_frames(
                        self.dsp_timer_cycles,
                        exact.interrupt_delay_frames,
                    );
                    let interrupt_boundary = sfx_first_boundary(interrupt_cycles);
                    let interrupt_samples = interrupt_delay * 534
                        + u32::from(interrupt_boundary)
                        + u32::from(exact.interrupt_scheduler_tick_index) * 64;
                    if program.bank == 1 && program.id == 0x36 {
                        if let Some(offset) =
                            latest_music_note_offset_before(frame, interrupt_samples as i32)
                        {
                            let already_retriggered = frame.events.iter().any(|event| {
                                event.sample_offset == offset
                                    && matches!(
                                        event.kind,
                                        AudioEventKind::NoteOn { voice, .. }
                                            | AudioEventKind::DspKeyOn { voice, .. }
                                            | AudioEventKind::RetriggerVoice { voice }
                                            | AudioEventKind::KeyOnVoice { voice, .. }
                                            if voice == step.voice
                                    )
                            });
                            if !already_retriggered {
                                if let Some(note) =
                                    self.music_note_at_current_position(step.voice, offset as u16)
                                {
                                    self.emit_music_note_unchecked(
                                        frame,
                                        self.last_music_track,
                                        note,
                                        stats,
                                    );
                                } else {
                                    push_event_at(
                                        frame,
                                        offset,
                                        AudioEventKind::SetNoteOrigin {
                                            voice: step.voice,
                                            origin: AudioNoteOrigin::Music,
                                        },
                                    );
                                    push_event_at(
                                        frame,
                                        offset,
                                        AudioEventKind::RetriggerVoice { voice: step.voice },
                                    );
                                }
                            }
                        }
                    }
                    if !voice_was_sfx_owned {
                        mark_frame_note_offs_for_voice_before_as_music(
                            frame,
                            step.voice,
                            interrupt_samples as i32,
                        );
                    }
                    discard_frame_music_events_for_voice_at_or_after(
                        frame,
                        step.voice,
                        interrupt_samples as i32,
                    );
                    if let Some(changes) = interrupted_pitch_changes.take() {
                        self.pending_sfx_pitch_changes[voice] = changes
                            .into_iter()
                            .filter(|change| change.samples_remaining <= interrupt_samples)
                            .collect();
                    }
                    if interrupt_samples < 534 {
                        if !frame.events.iter().any(|event| {
                            event.sample_offset == interrupt_samples as i32
                                && matches!(
                                    event.kind,
                                    AudioEventKind::SetEchoSend { voice, .. }
                                        if voice == step.voice
                                )
                        }) {
                            push_event_at(
                                frame,
                                interrupt_samples as i32,
                                AudioEventKind::SetEchoSend {
                                    voice: step.voice,
                                    enabled: step.echo,
                                },
                            );
                        }
                        let already_scheduled = frame.events.iter().any(|event| {
                            event.sample_offset == interrupt_samples as i32
                                && matches!(
                                    event.kind,
                                    AudioEventKind::NoteOff { voice } if voice == step.voice
                                )
                        });
                        if !already_scheduled {
                            push_event_at(
                                frame,
                                interrupt_samples as i32,
                                AudioEventKind::SetNoteOrigin {
                                    voice: step.voice,
                                    origin: AudioNoteOrigin::Sfx,
                                },
                            );
                            push_event_at(
                                frame,
                                interrupt_samples as i32,
                                AudioEventKind::NoteOff { voice: step.voice },
                            );
                            stats.note_events += 1;
                        }
                    } else {
                        self.sfx_keyoff_samples_remaining[voice] = interrupt_samples;
                        self.sfx_keyoff_starts_ownership_mask |= voice_bit;
                        if voice_was_sfx_owned {
                            self.sfx_voice_mask |= voice_bit;
                            self.active_voice_mask |= voice_bit;
                        }
                    }
                    if interrupt_samples < 534 {
                        self.mark_voice_active(step.voice);
                    }
                    if exact.ownership_duration_samples != 0 {
                        let command_delay = u32::from(exact.command_delay_frames);
                        let keyon_cycles = sfx_timer_cycles_after_frames(
                            self.dsp_timer_cycles,
                            exact.command_delay_frames,
                        );
                        let keyon_boundary = sfx_first_boundary(keyon_cycles);
                        let keyon_samples = command_delay * 534
                            + u32::from(keyon_boundary)
                            + u32::from(exact.scheduler_tick_index) * 64;
                        self.sfx_ownership_samples_remaining[voice] =
                            keyon_samples + exact.ownership_duration_samples;
                    }
                }
            }
            let start = exact.map_or(voice_timeline_end[voice], |exact| {
                u16::from(exact.command_delay_frames)
            });
            let delay_after_previous = start.saturating_sub(voice_timeline_end[voice]) as u8;
            voice_timeline_end[voice] = start.saturating_add(u16::from(step.duration_frames));
            let mut pending = PendingSfxStep {
                step,
                exact,
                engine_dsp_envelope: None,
                delay_after_previous,
                preserve_existing_volume: false,
                volume_via_parameters: exact.is_some_and(|exact| exact.volume_via_parameters)
                    || (program.bank == 0
                        && program.id == 0x01
                        && program.variant_hash == 0x6f23aa01)
                    || (program.bank == 2
                        && program.id == 0x4f
                        && program.variant_hash == 0xede5b411
                        && matches!(
                            step_index,
                            1..=3
                                | 7..=9
                                | 11..=13
                                | 15..=18
                                | 20
                                | 22
                                | 24..=28
                        )),
                refresh_repeat_on_keyon: program.bank == 0
                    && program.id == 0x05
                    && program.variant_hash == 0x5c065005,
                preserve_inactive_pitch_latch: program.bank == 1 && program.id == 0x1d,
                engine_keyoff_owned: self.engine_receipt_mode
                    && program.bank == 1
                    && program.id == 0x2b
                    && program.variant_hash == 0x4b866332,
            };
            if program.bank == 2
                && program.id == 0x1b
                && program.variant_hash == 0xa44764fc
                && matches!(step_index, 0..=2)
            {
                if let Some(exact) = pending.exact.as_mut() {
                    // The bytecode pattern owns these KOFs; the catalog step
                    // only describes the initial DSP register setup.
                    exact.duration_samples = 0;
                }
            }
            if program.bank == 1
                && program.id == 0x1d
                && program.variant_hash == 0xf31c8f91
                && step_index == 0
            {
                self.semantic_sfx_repeat_steps[voice] = Some(pending);
            }
            if program.bank == 1
                && program.id == 0x36
                && program.variant_hash == 0x102e5506
                && step_index == 0
            {
                self.semantic_sfx_repeat_steps[voice] = Some(pending);
            }
            if program.bank == 0 && program.id == 0x01 && program.variant_hash == 0x6f23aa01 {
                self.semantic_sfx_repeat_steps[voice] = Some(pending);
            }
            if program.bank == 0 && program.id == 0x05 && program.variant_hash == 0x5c065005 {
                self.semantic_sfx_repeat_steps[voice] = Some(pending);
            }
            if let (Some(exact), Some((initial_overflow, active_overflows, gap_overflows))) =
                (exact, looping_sfx_timing(program, step_index))
            {
                self.looping_sfx_voices[voice] = Some(LoopingSfxVoice {
                    step,
                    exact: ExactSfxDspStep {
                        duration_samples: 0,
                        ..exact
                    },
                    overflows_remaining: if program.bank == 2
                        && program.id == 0x1b
                        && program.variant_hash == 0xa44764fc
                    {
                        // These are absolute command-to-first-KOF counts. The
                        // later active notes use `active_overflows` below.
                        if step_index == 1 {
                            30
                        } else {
                            16
                        }
                    } else {
                        initial_overflow + active_overflows
                    },
                    active: true,
                    active_overflows,
                    gap_overflows,
                    retriggers_remaining: looping_sfx_retrigger_count(program, step_index),
                    retrigger_index: 0,
                    staggered_chime: program.bank == 2
                        && program.id == 0x1b
                        && program.variant_hash == 0xa44764fc,
                });
            }
            if program.bank == 2
                && program.id == 0x1b
                && program.variant_hash == 0xa44764fc
                && step_index == 2
            {
                // Voice 2's later notes are generated by the clocked pattern
                // above. Leaving this in the semantic receipt queue lets an
                // unrelated KON consume it early.
                continue;
            }
            if self.engine_receipt_mode && uses_semantic_sfx_keyons(program) {
                let allocator_voice = if program.bank == 2
                    && matches!(
                        program.id,
                        0x04 | 0x08
                            | 0x09
                            | 0x0b
                            | 0x0c
                            | 0x0d
                            | 0x0e
                            | 0x0f
                            | 0x11
                            | 0x14
                            | 0x15
                            | 0x16
                            | 0x17
                            | 0x1c
                            | 0x24
                            | 0x31
                            | 0x44
                            | 0x49
                            | 0x4b
                            | 0x57
                            | 0x5c
                            | 0x89
                            | 0x8b
                            | 0x97
                    ) {
                    self.semantic_bank2_command_voice
                } else if program.bank == 1
                    && (matches!(
                        program.id,
                        0x01 | 0x05
                            | 0x16
                            | 0x17
                            | 0x18
                            | 0x19
                            | 0x1d
                            | 0x20
                            | 0x22
                            | 0x26
                            | 0x29
                            | 0x2a
                            | 0x2d
                            | 0x3c
                            | 0x41
                            | 0x45
                            | 0x56
                            | 0x57
                            | 0x5f
                            | 0x6a
                            | 0x81
                            | 0x85
                            | 0x96
                            | 0x97
                            | 0x9e
                            | 0x9f
                    ) || (program.id == 0x2b && program.variant_hash == 0x4b866332))
                {
                    self.semantic_bank1_command_voice
                } else {
                    None
                };
                if let Some(allocator_voice) = allocator_voice {
                    let target_voice = usize::from(allocator_voice);
                    let mut pending = PendingSfxStep {
                        delay_after_previous: 0,
                        ..pending
                    };
                    pending.step.voice = target_voice as u8;
                    if pending.preserve_inactive_pitch_latch {
                        self.semantic_pitch_latch_mask |= 1 << target_voice;
                    }
                    if first_for_voice {
                        self.semantic_sfx_pending_steps[target_voice].clear();
                    }
                    self.semantic_sfx_pending_steps[target_voice].push(pending);
                } else {
                    if pending.preserve_inactive_pitch_latch {
                        self.semantic_pitch_latch_mask |= 1 << voice;
                    }
                    if first_for_voice {
                        self.semantic_sfx_pending_steps[voice].clear();
                    }
                    self.semantic_sfx_pending_steps[voice].push(PendingSfxStep {
                        delay_after_previous: 0,
                        ..pending
                    });
                }
                continue;
            }
            if first_for_voice && pending.delay_after_previous != 0 {
                self.voice_frames_remaining[voice] = u16::from(pending.delay_after_previous);
                let mut pending = pending;
                pending.delay_after_previous = 0;
                self.pending_voice_steps[voice].push(pending);
            } else if self.voice_frames_remaining[voice] == 0
                && self.pending_voice_steps[voice].is_empty()
            {
                self.emit_sfx_step(frame, pending, stats);
            } else {
                self.pending_voice_steps[voice].push(pending);
            }
        }
    }

    pub(super) fn expand_fallback_sfx(
        &mut self,
        frame: &mut AudioEventFrame,
        voice: u8,
        code: u8,
        slot: u8,
        stats: &mut ModernAudioSequenceStats,
    ) {
        self.interrupt_voice(voice);
        push_event(
            frame,
            AudioEventKind::SetNoteOrigin {
                voice,
                origin: AudioNoteOrigin::Sfx,
            },
        );
        push_event(
            frame,
            AudioEventKind::SetEnvelope {
                voice,
                attack: 1,
                decay: 2 + (code & 7),
                sustain: 8,
                release: 2,
            },
        );
        push_event(
            frame,
            AudioEventKind::NoteOn {
                voice,
                pitch: pitch_for_code(code).saturating_add(slot),
                instrument: instrument_for_code(code),
                volume: 112,
            },
        );
        self.mark_voice_active(voice);
        push_event(frame, AudioEventKind::SetDuration { voice, frames: 6 });
        self.extend_voice_lifetime(voice, 6);
        stats.note_events += 1;
        stats.envelope_events += 1;
    }

    pub(super) fn mark_voice_active(&mut self, voice: u8) {
        if voice < 8 {
            self.sfx_release_pending_mask &= !(1 << voice);
            self.sfx_release_overflows_remaining[usize::from(voice)] = 0;
            self.sfx_keyoff_starts_ownership_mask &= !(1 << voice);
            self.sfx_voice_mask |= 1 << voice;
            self.active_voice_mask |= 1 << voice;
        }
    }
}
