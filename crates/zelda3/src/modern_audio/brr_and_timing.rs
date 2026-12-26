//! BRR sample decoding, deferred DSP event offsets, and resampling helpers.

use super::*;


pub(super) struct DecodedBrrSample {
    pub(super) pcm: Vec<i16>,
    pub(super) block_addresses: Vec<usize>,
    pub(super) loop_start: usize,
    pub(super) loops: bool,
    pub(super) terminal_block_start: Option<usize>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(super) struct CheckpointBrrDecoder {
    pub(super) address: u16,
    pub(super) previous_flags: u8,
    pub(super) old: i16,
    pub(super) older: i16,
    pub(super) loop_address: u16,
    #[serde(default)]
    pub(super) source: u8,
}

impl CheckpointBrrDecoder {
    pub(super) fn decode_next(&mut self, ram: &[u8]) -> Option<[i16; 16]> {
        if self.previous_flags & 1 != 0 {
            if self.previous_flags == 1 {
                return None;
            }
            // The SNES DSP refreshes the source directory entry at every BRR
            // loop boundary. Song-bank uploads can replace that entry while a
            // voice is running, so a loop address latched only at KON is stale.
            const DIRECTORY: usize = 0x3c00;
            let entry = DIRECTORY + usize::from(self.source) * 4;
            let loop_bytes = ram.get(entry + 2..entry + 4)?;
            self.loop_address = u16::from_le_bytes([loop_bytes[0], loop_bytes[1]]);
            self.address = self.loop_address;
        }
        let address = usize::from(self.address);
        let block = ram.get(address..address + 9)?;
        let header = block[0];
        self.previous_flags = header & 3;
        self.address = self.address.wrapping_add(9);
        let shift = header >> 4;
        let filter = (header >> 2) & 3;
        let mut output = [0i16; 16];
        for (nibble_index, decoded) in output.iter_mut().enumerate() {
            let byte = block[1 + nibble_index / 2];
            let mut value = i32::from(if nibble_index & 1 == 0 {
                byte >> 4
            } else {
                byte & 0x0f
            });
            if value > 7 {
                value -= 16;
            }
            value = if shift <= 12 {
                (value << shift) >> 1
            } else {
                value & !0x7ff
            };
            let old = i32::from(self.old);
            let older = i32::from(self.older);
            match filter {
                1 => value += (old >> 1) + ((-old) >> 5),
                2 => {
                    let older = older >> 1;
                    value += old - older + (older >> 4) + ((old * -3) >> 6);
                }
                3 => {
                    let older = older >> 1;
                    value += old - older + ((old * -13) >> 7) + ((older * 3) >> 4);
                }
                _ => {}
            }
            value = value.clamp(i16::MIN as i32, i16::MAX as i32);
            *decoded = value.wrapping_mul(2) as i16;
            self.older = self.old;
            self.old = *decoded;
        }
        Some(output)
    }
}

/// Rebuild a sample stream from the DSP's live BRR decoder state.
///
/// A static decode from the directory entry is insufficient after a loop whose
/// filter history differs from the first pass. Keep the 19 samples currently in
/// the hardware window, then decode subsequent blocks using the imported
/// `old`/`older` history and next-block address.
pub(super) fn decode_brr_checkpoint_continuation(
    ram: &[u8],
    source: u8,
    address: usize,
    previous_flags: u8,
    old: i16,
    older: i16,
    window: [i16; 19],
) -> Option<(DecodedBrrSample, CheckpointBrrDecoder)> {
    const DIRECTORY: usize = 0x3c00;
    if ram.len() < 0x10000 {
        return None;
    }
    let entry = DIRECTORY + usize::from(source) * 4;
    let loop_address = usize::from(ram[entry + 2]) | (usize::from(ram[entry + 3]) << 8);
    Some((
        DecodedBrrSample {
            pcm: window.to_vec(),
            block_addresses: vec![address.wrapping_sub(9) & 0xffff],
            loop_start: 0,
            loops: false,
            terminal_block_start: None,
        },
        CheckpointBrrDecoder {
            address: address as u16,
            previous_flags,
            old,
            older,
            loop_address: loop_address as u16,
            source,
        },
    ))
}

pub(super) fn sample_source_bytes(bank_id: u8, ram: Option<&[u8]>, address: usize) -> Option<[u8; 4]> {
    if let Some(ram) = ram {
        return Some(ram.get(address..address + 4)?.try_into().unwrap());
    }
    crate::modern_sample_bank::echo_bytes(bank_id, address)
}

pub(super) fn decode_brr_bank_sample(bank_id: u8, source: u8) -> Option<DecodedBrrSample> {
    let sample = crate::modern_sample_bank::sample(bank_id, source)?;
    decode_brr_asset(sample.brr, sample.loop_offset)
}

pub(super) fn decode_brr_asset(brr: &[u8], loop_offset: usize) -> Option<DecodedBrrSample> {
    const MAX_BLOCKS: usize = 4096;
    if brr.is_empty() || !brr.len().is_multiple_of(9) || !loop_offset.is_multiple_of(9) {
        return None;
    }
    let mut pcm = Vec::new();
    let mut block_addresses = Vec::new();
    let mut address = 0usize;
    let mut loop_states = Vec::new();
    let mut old = 0i32;
    let mut older = 0i32;
    for _ in 0..MAX_BLOCKS {
        if address + 9 > brr.len() {
            return None;
        }
        if address == loop_offset {
            if let Some((_, loop_start)) = loop_states
                .iter()
                .find(|((seen_old, seen_older), _)| *seen_old == old && *seen_older == older)
            {
                if pcm.iter().all(|sample| *sample == 0) {
                    return None;
                }
                return Some(DecodedBrrSample {
                    pcm,
                    block_addresses,
                    loop_start: *loop_start,
                    loops: true,
                    terminal_block_start: None,
                });
            }
            loop_states.push(((old, older), pcm.len()));
        }
        let header = brr[address];
        block_addresses.push(address);
        decode_brr_block(
            &brr[address + 1..address + 9],
            header,
            &mut old,
            &mut older,
            &mut pcm,
        );
        address += 9;
        if header & 1 != 0 {
            let loops = header & 2 != 0;
            if loops && loop_offset + 9 <= brr.len() {
                address = loop_offset;
                continue;
            }
            if pcm.iter().all(|sample| *sample == 0) {
                return None;
            }
            let terminal_block_start = (!loops).then(|| pcm.len().saturating_sub(16));
            return Some(DecodedBrrSample {
                pcm,
                block_addresses,
                loop_start: 0,
                loops,
                terminal_block_start,
            });
        }
    }
    None
}

pub(super) fn decode_brr_block(data: &[u8], header: u8, old: &mut i32, older: &mut i32, pcm: &mut Vec<i16>) {
    let shift = header >> 4;
    let filter = (header >> 2) & 3;
    for nibble_index in 0..16 {
        let byte = data[nibble_index / 2];
        let mut sample = if nibble_index & 1 == 0 {
            i32::from(byte >> 4)
        } else {
            i32::from(byte & 0x0f)
        };
        if sample > 7 {
            sample -= 16;
        }
        sample = if shift <= 12 {
            (sample << shift) >> 1
        } else {
            sample & !0x7ff
        };
        match filter {
            1 => sample += (*old >> 1) + ((-*old) >> 5),
            2 => {
                let older_half = *older >> 1;
                sample += *old - older_half + (older_half >> 4) + ((*old * -3) >> 6);
            }
            3 => {
                let older_half = *older >> 1;
                sample += *old - older_half + ((*old * -13) >> 7) + ((older_half * 3) >> 4);
            }
            _ => {}
        }
        sample = sample.clamp(i16::MIN as i32, i16::MAX as i32);
        let decoded = sample.wrapping_mul(2) as i16;
        *older = *old;
        *old = i32::from(decoded);
        pcm.push(decoded);
    }
}

pub(super) fn decode_brr_sample(ram: &[u8], source: u8) -> Option<DecodedBrrSample> {
    const DIRECTORY: usize = 0x3c00;
    const MAX_BLOCKS: usize = 4096;
    if ram.len() < 0x10000 {
        return None;
    }
    let entry = DIRECTORY + usize::from(source) * 4;
    let start = usize::from(ram[entry]) | (usize::from(ram[entry + 1]) << 8);
    let loop_address = usize::from(ram[entry + 2]) | (usize::from(ram[entry + 3]) << 8);
    if start == 0 || start + 9 > ram.len() {
        return None;
    }

    let mut pcm = Vec::new();
    let mut block_addresses = Vec::new();
    let mut address = start;
    let mut loop_states = Vec::new();
    let mut old = 0i32;
    let mut older = 0i32;
    for _ in 0..MAX_BLOCKS {
        if address + 9 > ram.len() {
            return None;
        }
        if address == loop_address {
            if let Some((_, loop_start)) = loop_states
                .iter()
                .find(|((seen_old, seen_older), _)| *seen_old == old && *seen_older == older)
            {
                if pcm.iter().all(|sample| *sample == 0) {
                    return None;
                }
                return Some(DecodedBrrSample {
                    pcm,
                    block_addresses,
                    loop_start: *loop_start,
                    loops: true,
                    terminal_block_start: None,
                });
            }
            loop_states.push(((old, older), pcm.len()));
        }
        let header = ram[address];
        block_addresses.push(address);
        decode_brr_block(
            &ram[address + 1..address + 9],
            header,
            &mut old,
            &mut older,
            &mut pcm,
        );
        address += 9;
        if header & 1 != 0 {
            let loops = header & 2 != 0;
            if loops && loop_address + 9 <= ram.len() {
                address = loop_address;
                continue;
            }
            if pcm.iter().all(|sample| *sample == 0) {
                return None;
            }
            let terminal_block_start = (!loops).then(|| pcm.len().saturating_sub(16));
            return Some(DecodedBrrSample {
                pcm,
                block_addresses,
                loop_start: 0,
                loops,
                terminal_block_start,
            });
        }
    }
    None
}

pub(super) fn sample_step_for_pitch(pitch: u8, output_rate: usize) -> u64 {
    let semitones = f64::from(pitch) - 60.0;
    let ratio = 2.0f64.powf(semitones / 12.0);
    (ratio * 32_000.0 / output_rate.max(1) as f64 * (1u64 << 32) as f64) as u64
}

pub(super) fn sample_step_for_pitch_word(pitch_word: u16, output_rate: usize) -> u64 {
    let numerator = u128::from(pitch_word) * 32_000 * (1u128 << 32);
    (numerator / (4096 * output_rate.max(1) as u128)) as u64
}

pub(super) fn staged_voice_channel_mix(voice: &ModernVoice, volume: i8, music_volume: u8) -> i32 {
    let mut mixed = (i32::from(voice.last_output_sample) * i32::from(volume)) >> 7;
    if voice.note_origin == Some(crate::game_output::AudioNoteOrigin::Music) {
        mixed = mixed * i32::from(music_volume) / 96;
    }
    mixed
}

pub(super) fn is_deferred_voice_event(kind: &AudioEventKind) -> bool {
    matches!(
        kind,
        AudioEventKind::SetNoteOrigin { .. }
            | AudioEventKind::SetPitchWord { .. }
            | AudioEventKind::SetPitchRegisterWord { .. }
            | AudioEventKind::SetEnvelopeRateCounter { .. }
            | AudioEventKind::VoiceParameter { .. }
            | AudioEventKind::SetStereoVolume { .. }
            | AudioEventKind::SetDspEnvelope { .. }
            | AudioEventKind::SetEchoSend { .. }
            | AudioEventKind::SetNoise { .. }
            | AudioEventKind::SetEnvelope { .. }
            | AudioEventKind::PitchSlide { .. }
            | AudioEventKind::SetPan { .. }
            | AudioEventKind::SetDuration { .. }
            | AudioEventKind::NoteOn { .. }
            | AudioEventKind::DspKeyOn { .. }
            | AudioEventKind::DspKeyOff { .. }
            | AudioEventKind::KeyOnVoice { .. }
            | AudioEventKind::NoteOff { .. }
            | AudioEventKind::VoiceKeyOn { .. }
            | AudioEventKind::VoiceKeyOff { .. }
    )
}

/// Output sample at which a raw DSP register write can first affect the
/// corresponding hardware consumer.
///
/// ESA and EDL are sampled by the echo unit at phase 29, after the current
/// sample's echo read/output. A write through $F3 therefore cannot affect the
/// current output sample; a write after phase 29 also misses that latch.
pub(super) fn dsp_global_application_sample_offset(
    event: &crate::game_output::AudioEvent,
    register: u8,
) -> i32 {
    let output_stage_offset = |read_phase: u8| {
        event.sample_offset.saturating_sub(1) + i32::from(event.timer_cycles > read_phase)
    };
    match register & 0x7f {
        // Left and right final-output multipliers run at phases 26 and 27.
        0x0c | 0x2c => output_stage_offset(26),
        0x1c | 0x3c => output_stage_offset(27),
        // Echo feedback is consumed alongside the left output at phase 26.
        0x0d => output_stage_offset(26),
        // These routing registers feed the internal voice/echo pipeline rather
        // than the staged DAC output.
        0x2d => event.sample_offset + i32::from(event.timer_cycles > 27),
        0x3d | 0x4d | 0x5d => event.sample_offset + i32::from(event.timer_cycles > 28),
        // FIR coefficients are consumed in four groups over phases 22..25.
        register if register & 0x0f == 0x0f => {
            let read_phase = match register >> 4 {
                0 => 22,
                1 | 2 => 23,
                3..=5 => 24,
                _ => 25,
            };
            output_stage_offset(read_phase)
        }
        // Echo address and length are latched at phase 29. The renderer's
        // internal DSP sample precedes the staged DAC sample by one slot.
        0x6d | 0x7d => output_stage_offset(29),
        _ => event.sample_offset,
    }
}

/// Event-clock phase at which V2 reads a voice's low pitch byte.
///
/// Lanes that have not crossed the parity frontier retain the historical
/// wrapped event-clock mapping. Current-core oracle receipts bracket V2 at raw
/// S-DSP phase 21 for voice zero, phase 0 for voice one, phase 6 for voice
/// three, and phase 9 for voice four. Voice one remains in raw S-DSP
/// coordinates across the first
/// upload: the frame-11713 receipt writes pitch low at phase 2, after V2's
/// phase-0 read, and Snes9x does not expose that value until the next sample.
/// The other lanes remain event-clock coordinates until raw-phase receipts
/// establish their epochs.
pub(super) fn dsp_voice_pitch_low_read_phase(voice: u8) -> u8 {
    match voice {
        0 => 21,
        1 => 0,
        3 => 6,
        4 => 9,
        _ => voice.wrapping_mul(3).wrapping_add(21) % 24,
    }
}

pub(super) fn deferred_voice_sample_offset_with_bank_generation(
    event: &crate::game_output::AudioEvent,
    retrigger_shift: i32,
    retriggered_note_off: bool,
    frame_start_counter: u16,
    // Bank uploads do not reset the SPC driver's raw DSP phase. Keep the
    // generation in this boundary API so tests cover that invariant directly.
    _sample_bank_generation: u32,
) -> i32 {
    if let AudioEventKind::VoiceParameter {
        voice, parameter, ..
    } = event.kind
    {
        if voice == 0 && parameter == VoiceParameterKind::VolumeRight && event.timer_cycles == 0 {
            // V5 for voice zero is the first operation after the DSP output
            // boundary. A write on that exact phase is visible in the output
            // slot already being assembled by the wrapped pipeline.
            return event.sample_offset.saturating_sub(1);
        }
        let read_phase = match parameter {
            // V4/V5 multiply the voice output by its left/right registers.
            VoiceParameterKind::VolumeLeft => Some(voice.wrapping_mul(3).wrapping_add(31) & 31),
            VoiceParameterKind::VolumeRight if voice == 0 => {
                // Voice zero's V5 phase wraps past the legacy output boundary.
                // A write after phase zero still reaches that wrapped multiply
                // before the current numbered output sample is committed.
                Some(31)
            }
            VoiceParameterKind::VolumeRight => Some(voice.wrapping_mul(3) & 31),
            // V2/V3a read each voice's low/high pitch bytes in a three-phase
            // pipeline, with voice zero wrapping to phases 21/22.
            VoiceParameterKind::PitchLow => Some(dsp_voice_pitch_low_read_phase(voice)),
            VoiceParameterKind::PitchHigh => {
                Some(dsp_voice_pitch_low_read_phase(voice).wrapping_add(1))
            }
            _ => None,
        };
        if let Some(read_phase) = read_phase {
            let pipeline_sample = if voice == 0 {
                event.sample_offset
            } else {
                event.sample_offset.saturating_sub(1)
            };
            let write_missed_read = event.timer_cycles > read_phase;
            return pipeline_sample + i32::from(write_missed_read);
        }
        event.sample_offset
    } else if let AudioEventKind::NoteOff { voice } = event.kind {
        let voice_zero = i32::from(voice == 0);
        let first_key_phase_lead = i32::from(matches!(voice, 0 | 1));
        let sample_offset = event.sample_offset.saturating_sub(if retriggered_note_off {
            6 + voice_zero * 2
        } else {
            8 + first_key_phase_lead
        });
        let koff_latch_parity = i32::from(frame_start_counter & 1);
        if retriggered_note_off && voice == 0 && sample_offset & 1 != koff_latch_parity {
            sample_offset.saturating_sub(1)
        } else {
            sample_offset
        }
    } else if retrigger_shift != 0 {
        event.sample_offset.saturating_sub(retrigger_shift)
    } else {
        event.sample_offset
    }
}

#[cfg(test)]
pub(super) fn deferred_voice_sample_offset(
    event: &crate::game_output::AudioEvent,
    retrigger_shift: i32,
    retriggered_note_off: bool,
    frame_start_counter: u16,
) -> i32 {
    deferred_voice_sample_offset_with_bank_generation(
        event,
        retrigger_shift,
        retriggered_note_off,
        frame_start_counter,
        0,
    )
}

pub(super) fn envelope_counter_for_voice(global_counter: u16, use_previous_mix_sample: bool) -> u16 {
    if use_previous_mix_sample {
        global_counter
    } else if global_counter == 30_719 {
        0
    } else {
        global_counter + 1
    }
}

pub(super) fn dsp_counter_for_current_sample(counter: u16) -> u16 {
    if counter == 0 {
        30_719
    } else {
        counter - 1
    }
}

pub(super) fn deferred_retrigger_shift(
    frame: &AudioEventFrame,
    event: &crate::game_output::AudioEvent,
    key_on_count: u32,
    active: bool,
    current_origin: Option<crate::game_output::AudioNoteOrigin>,
) -> i32 {
    let Some(voice) = deferred_event_voice(&event.kind) else {
        return 0;
    };
    let has_raw_dsp_key_on = frame.events.iter().any(|candidate| {
        candidate.sample_offset == event.sample_offset
            && matches!(
                candidate.kind,
                AudioEventKind::DspKeyOn { voice: candidate, .. }
                    if usize::from(candidate) == voice
            )
    });
    if has_raw_dsp_key_on {
        return 0;
    }
    let has_key_on = frame.events.iter().any(|candidate| {
        candidate.sample_offset == event.sample_offset
            && matches!(
                candidate.kind,
                AudioEventKind::NoteOn { voice: candidate, .. }
                    | AudioEventKind::KeyOnVoice { voice: candidate, .. }
                    if usize::from(candidate) == voice
            )
    });
    if !has_key_on {
        return 0;
    }
    let has_music_origin = frame.events.iter().any(|candidate| {
        candidate.sample_offset == event.sample_offset
            && matches!(
                candidate.kind,
                AudioEventKind::SetNoteOrigin {
                    voice: candidate,
                    origin: crate::game_output::AudioNoteOrigin::Music,
                } if usize::from(candidate) == voice
            )
    });
    if key_on_count == 0 {
        0
    } else if current_origin == Some(crate::game_output::AudioNoteOrigin::Music) || has_music_origin
    {
        -1
    } else if active {
        10
    } else {
        7
    }
}

pub(super) fn deferred_event_voice(kind: &AudioEventKind) -> Option<usize> {
    match kind {
        AudioEventKind::SetNoteOrigin { voice, .. }
        | AudioEventKind::SetPitchWord { voice, .. }
        | AudioEventKind::SetPitchRegisterWord { voice, .. }
        | AudioEventKind::SetEnvelopeRateCounter { voice, .. }
        | AudioEventKind::VoiceParameter { voice, .. }
        | AudioEventKind::SetStereoVolume { voice, .. }
        | AudioEventKind::SetDspEnvelope { voice, .. }
        | AudioEventKind::SetEchoSend { voice, .. }
        | AudioEventKind::SetNoise { voice, .. }
        | AudioEventKind::SetEnvelope { voice, .. }
        | AudioEventKind::PitchSlide { voice, .. }
        | AudioEventKind::SetPan { voice, .. }
        | AudioEventKind::SetDuration { voice, .. }
        | AudioEventKind::NoteOn { voice, .. }
        | AudioEventKind::DspKeyOn { voice, .. }
        | AudioEventKind::DspKeyOff { voice }
        | AudioEventKind::KeyOnVoice { voice, .. }
        | AudioEventKind::NoteOff { voice } => Some(usize::from(*voice)),
        _ => None,
    }
}

pub(super) fn resample_nearest(
    source: &[i16],
    destination: &mut [i16],
    source_samples: usize,
    destination_samples: usize,
    channels: usize,
) {
    if source_samples == 0 || destination_samples == 0 || channels == 0 {
        return;
    }
    let adder = source_samples as f32 / destination_samples as f32;
    let mut location = 0.0f32;
    for output_index in 0..destination_samples {
        let source_index = (location as usize).min(source_samples - 1);
        for channel in 0..channels {
            let source_offset = source_index * channels + channel;
            let destination_offset = output_index * channels + channel;
            if let (Some(&sample), Some(output)) = (
                source.get(source_offset),
                destination.get_mut(destination_offset),
            ) {
                *output = sample;
            }
        }
        location += adder;
    }
}

pub(super) fn phase_step_for_code(code: u8) -> u32 {
    let note = u32::from(code & 0x3f);
    let freq_hz = 82 + note * 11;
    ((u64::from(freq_hz) << 32) / 44_100) as u32
}

